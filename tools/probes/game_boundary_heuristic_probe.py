# -*- coding: utf-8 -*-
"""M1c-Vorpruefung (evaluations/PREREG_entity_value_target.md par.4j, "M1c"): taugt die
Partie-Rekonstruktion aus der Zeilenreihenfolge (`margin_dist.reconstruct_game_index`)?

Der Cache traegt keine `game_id`. Diese Sonde liest die ROHDATEIEN einer Dateiliste (je Record
die echte `game_id`), baut daraus dieselben Zeilen wie der Cache-Bau (eine Zeile je Record, in
sortierter Dateireihenfolge, je Datei in Record-Reihenfolge; Runde = `state.round`, M* =
`corpus_dataset.effective_margin_of_step`) und vergleicht die Grenzen der Heuristik mit den
echten Partiegrenzen.

Kennzahlen (Grundmenge: alle Records der Dateiliste nach dem Dateifilter MOSAIC_DATA_EXCLUDE,
Einheit Partiegrenzen bzw. Partien):
  * echte Grenzen (game_id- oder Dateiwechsel), erkannte, korrekt erkannte (TP),
    verpasste (FN = verschmolzene Partien), falsche (FP = gespaltene Stellen);
  * Partien mit mindestens einer falschen Grenze (gespaltene Partien);
  * Zusammenhang: game_ids, die innerhalb einer Datei in mehr als einem Block stehen
    (dann waere die Grundannahme "Partien liegen zusammenhaengend" verletzt);
  * optional (--cache): Abgleich der rekonstruierten Zeilen (Runde, M*) mit einem
    vorhandenen Cache derselben Dateiliste, Zeile fuer Zeile. Gleichheit belegt, dass der
    Cache die Zeilen in genau dieser Reihenfolge ablegt.

Aufruf (aus dem Projektordner):
  python -X utf8 -u tools/probes/game_boundary_heuristic_probe.py \
      --file-list data/window_entity_g1_k12_val.txt --cache data/.cache_838a7663841f.h5 \
      --out evaluations/artifacts/game_boundary_heuristic_val.json
"""
from __future__ import annotations

import argparse
import json
import os
import re
import sys
import time
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))

import numpy as np  # noqa: E402
import torch  # noqa: E402


def exclude_regex(recipe_path: Path) -> str | None:
    """Dateifilter wie im Cache-Bau: MOSAIC_DATA_EXCLUDE aus der Umgebung, sonst aus dem
    env-Block des Rezepts (dort stand er beim Bau des Margin-Caches)."""
    env = os.environ.get("MOSAIC_DATA_EXCLUDE")
    if env:
        return env
    if recipe_path.exists():
        return json.loads(recipe_path.read_text(encoding="utf-8")).get("env", {}).get(
            "MOSAIC_DATA_EXCLUDE")
    return None


def read_file_list(path: Path) -> list[str]:
    return [ln.strip() for ln in path.read_text(encoding="utf-8").splitlines()
            if ln.strip() and not ln.lstrip().startswith("#")]


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--file-list", required=True)
    ap.add_argument("--data-dir", default=str(REPO / "data"))
    ap.add_argument("--cache", default=None, help="optional: Cache derselben Liste zum Zeilenabgleich")
    ap.add_argument("--recipe", default=str(REPO / "models" / "entity_margin_m1.recipe.json"))
    ap.add_argument("--out", required=True)
    a = ap.parse_args()

    torch.set_num_threads(1)
    t0, c0 = time.time(), time.process_time()
    from corpus_io import load_records_fh
    from corpus_dataset import effective_margin_of_step
    from margin_dist import reconstruct_game_index

    names = read_file_list(Path(a.file_list))
    excl = exclude_regex(Path(a.recipe))
    kept = [n for n in names if not (excl and re.search(excl, os.path.basename(n)))]
    # Reihenfolge wie im Cache-Bau: train.py sortiert die (absoluten) Pfade, der Blockbau
    # haengt in sortierter Dateireihenfolge an; innerhalb desselben Ordners ist das die
    # Sortierung der Namen.
    kept = sorted(kept)
    print(f"Dateien: {len(names)} gelistet, {len(names) - len(kept)} durch MOSAIC_DATA_EXCLUDE "
          f"gefiltert, {len(kept)} gelesen", flush=True)

    rounds, mstar, true_new = [], [], []
    noncontig_ids, files_noncontig, missing_game_id = 0, 0, 0
    n_true_games = 0
    file_starts = []
    for fi, name in enumerate(kept):
        file_starts.append(len(rounds))
        with open(Path(a.data_dir) / name, "rb") as fh:
            recs = load_records_fh(fh)
        prev_gid = object()
        seen_closed: set = set()
        file_noncontig = 0
        for ri, step in enumerate(recs):
            gid = step.get("game_id")
            if gid is None:
                missing_game_id += 1
            rounds.append(int(step["state"].get("round", 0)))
            mstar.append(effective_margin_of_step(step))
            is_new = ri == 0 or gid != prev_gid
            true_new.append(is_new)
            if is_new:
                n_true_games += 1
                if gid in seen_closed:
                    file_noncontig += 1
                if ri > 0:
                    seen_closed.add(prev_gid)
            prev_gid = gid
        noncontig_ids += file_noncontig
        files_noncontig += int(file_noncontig > 0)
        if (fi + 1) % 10 == 0 or fi + 1 == len(kept):
            print(f"  [{fi + 1}/{len(kept)}] Zeilen {len(rounds):,}, echte Partien {n_true_games:,}, "
                  f"{time.time() - t0:.0f}s", flush=True)

    r_t = torch.tensor(rounds)
    m_t = torch.tensor(mstar, dtype=torch.float64)
    gi = reconstruct_game_index(r_t, m_t).numpy()
    pred_new = np.r_[True, gi[1:] != gi[:-1]] if gi.size else np.zeros(0, dtype=bool)
    true_new_a = np.asarray(true_new, dtype=bool)
    # Die erste Zeile ist keine Grenze, sondern der Anfang.
    tb, pb = true_new_a[1:], pred_new[1:]
    tp, fn, fp = int((tb & pb).sum()), int((tb & ~pb).sum()), int((~tb & pb).sum())
    true_gid = np.cumsum(true_new_a) - 1
    split_games = int(np.unique(true_gid[1:][~tb & pb]).size)
    # Dateigrenzen getrennt: verpasste Grenzen, die zugleich Dateiwechsel sind.
    fs = np.zeros(len(rounds), dtype=bool)
    fs[np.asarray(file_starts[1:], dtype=np.int64)] = True
    fn_at_file_start = int((fs[1:] & ~pb).sum())
    result = {
        "prereg": "PREREG_entity_value_target.md par.4j, M1c (Vorpruefung der Partie-Rekonstruktion)",
        "file_list": os.path.relpath(a.file_list, REPO) if os.path.isabs(a.file_list) else a.file_list,
        "grundmenge": "alle Records der Dateiliste nach MOSAIC_DATA_EXCLUDE, eine Zeile je Record "
                      "wie im Cache-Bau, sortierte Dateireihenfolge",
        "einheit": "Partiegrenzen (Zeilenuebergaenge) bzw. Partien (game_id je Datei)",
        "mosaic_data_exclude": excl,
        "n_files_listed": len(names), "n_files_read": len(kept),
        "n_rows": len(rounds),
        "n_games_true": n_true_games,
        "n_games_reconstructed": int(gi[-1]) + 1 if gi.size else 0,
        "boundaries_true": int(tb.sum()), "boundaries_reconstructed": int(pb.sum()),
        "boundaries_correct_tp": tp,
        "boundaries_missed_fn_merged_games": fn,
        "boundaries_missed_at_file_start": fn_at_file_start,
        "boundaries_false_fp": fp,
        "games_split": split_games,
        "recall": tp / max(1, int(tb.sum())),
        "precision": tp / max(1, int(pb.sum())),
        "records_without_game_id": missing_game_id,
        "game_ids_noncontiguous_within_file": noncontig_ids,
        "files_with_noncontiguous_games": files_noncontig,
    }
    if a.cache:
        import h5py
        with h5py.File(a.cache, "r") as hf:
            c_r = hf["rounds"][:].astype(np.int64)
            c_m = hf["margin_eff_final"][:].astype(np.float64)
        same_len = c_r.size == len(rounds)
        cmp = {"cache": os.path.basename(a.cache), "rows_cache": int(c_r.size),
               "rows_probe": len(rounds), "same_length": bool(same_len)}
        if same_len:
            mp = m_t.numpy()
            r_eq = c_r == r_t.numpy()
            m_eq = (c_m == mp) | (np.isnan(c_m) & np.isnan(mp))
            cmp["rows_round_mismatch"] = int((~r_eq).sum())
            cmp["rows_margin_mismatch"] = int((~m_eq).sum())
            cmp["identical_order"] = bool(r_eq.all() and m_eq.all())
            gi_c = reconstruct_game_index(torch.from_numpy(c_r), torch.from_numpy(c_m)).numpy()
            cmp["reconstruction_identical_on_cache"] = bool(np.array_equal(gi_c, gi))
        result["cache_comparison"] = cmp
        print(f"Cache-Abgleich: {cmp}", flush=True)
    wall, cpu = time.time() - t0, time.process_time() - c0
    result["laufzeit"] = {"wanduhr_s": round(wall, 2), "cpu_s": round(cpu, 2), "threads": 1,
                          "s_je_partie": round(wall / max(1, n_true_games), 5)}
    out = Path(a.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"Grenzen: echt {result['boundaries_true']}, erkannt {result['boundaries_reconstructed']}, "
          f"korrekt {tp}, verpasst {fn}, falsch {fp}; Recall {result['recall']:.5f}, "
          f"Precision {result['precision']:.5f}; nicht zusammenhaengende game_ids "
          f"{noncontig_ids} -> {out}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
