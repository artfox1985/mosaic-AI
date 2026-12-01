# -*- coding: utf-8 -*-
"""M1c-Vorpruefung (evaluations/PREREG_entity_value_target.md par.4j, "M1c"): Zahl der Partien und
Zustaende je Partie im g1-Fenster, als Grundlage fuer q = 1/4 und q = 1/16.

Zwei Quellen, im Artefakt getrennt ausgewiesen:
  * --source cache (Default, leicht): Monolith `data/.cache_d4872bcafb95.h5` (Trainingsanteil des
    g1-Fensters, 1.850 Dateien), Partien aus der Zeilenreihenfolge rekonstruiert, GENAU wie das
    Training sie sieht (`margin_dist.reconstruct_game_index`). Liest nur `rounds`,
    `margin_eff_final`, `wdl_outcome`, `value_weights`.
  * --source raw: Rohdateien der Trainingsliste, echte `game_id` je Record (schwerer: alle
    Dateien werden entpickelt). Kontrolle der Rekonstruktion auf derselben Grundmenge.

Kennzahlen: n Partien; Zustaende je Partie (Median, P5, P95, Min, Max, Mittel) fuer alle Zeilen
und fuer die Zeilen, die der Margin-Wertverlust ueberhaupt sehen kann (bekannter Ausgang,
endliches M*, Wertgewicht > 0); daraus q * n je Partie fuer q = 1/4 und 1/16 (Median, Anteil
der Partien mit q * n < 1). Grundmenge und Einheit stehen im Artefakt.

Aufruf (aus dem Projektordner):
  python -X utf8 -u tools/probes/states_per_game_probe.py \
      --out evaluations/artifacts/entity_states_per_game_g1.json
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

QS = {"sub4": 0.25, "sub16": 0.0625}


def dist(sizes: np.ndarray) -> dict:
    if sizes.size == 0:
        return {"n_games": 0}
    return {"n_games": int(sizes.size),
            "median": float(np.median(sizes)), "p5": float(np.percentile(sizes, 5)),
            "p95": float(np.percentile(sizes, 95)), "min": int(sizes.min()),
            "max": int(sizes.max()), "mean": round(float(sizes.mean()), 3),
            "n_states": int(sizes.sum())}


def q_view(sizes: np.ndarray) -> dict:
    out = {}
    for name, q in QS.items():
        qn = q * sizes
        out[name] = {"q": q, "median_q_times_n": float(np.median(qn)) if qn.size else None,
                     "share_games_q_times_n_below_1": float((qn < 1).mean()) if qn.size else None,
                     "expected_counted_states": round(float(qn.sum()), 1)}
    return out


def sizes_of(game_index: np.ndarray, keep: np.ndarray | None = None) -> np.ndarray:
    """Zeilen je Partie; mit `keep` nur gezaehlte Zeilen, Partien ohne solche fallen weg."""
    if game_index.size == 0:
        return np.zeros(0, dtype=np.int64)
    w = None if keep is None else keep.astype(np.int64)
    s = np.bincount(game_index, weights=w).astype(np.int64)
    return s[s > 0]


def from_cache(path: Path, t0: float) -> tuple[dict, int]:
    import h5py
    from margin_dist import reconstruct_game_index
    with h5py.File(path, "r") as hf:
        print(f"lese {path.name} ...", flush=True)
        rounds = hf["rounds"][:].astype(np.int64)
        mstar = hf["margin_eff_final"][:].astype(np.float64)
        outcome = hf["wdl_outcome"][:].reshape(-1).astype(np.float64)
        vw = hf["value_weights"][:].astype(np.float64) if "value_weights" in hf else None
        meta = {k: str(v) for k, v in hf.attrs.items()
                if k in ("mosaic_cache_key", "mosaic_files_n", "mosaic_files_first", "mosaic_files_last")}
    print(f"  {rounds.size:,} Zeilen gelesen, {time.time() - t0:.1f}s; rekonstruiere Partien ...", flush=True)
    gi = reconstruct_game_index(torch.from_numpy(rounds), torch.from_numpy(mstar)).numpy()
    usable = np.isfinite(mstar) & (outcome >= 0)
    if vw is not None:
        usable &= vw > 0
    all_s, use_s = sizes_of(gi), sizes_of(gi, usable)
    res = {"source": "cache", "cache": path.name, "cache_attrs": meta,
           "partition": "rekonstruiert aus Zeilenreihenfolge (margin_dist.reconstruct_game_index)",
           "n_rows": int(rounds.size),
           "states_per_game_all_rows": dist(all_s),
           "states_per_game_value_loss_rows": dist(use_s),
           "value_loss_rows_definition": "endliches M*, wdl_outcome >= 0"
                                         + (", value_weights > 0" if vw is not None else ""),
           "q_view_value_loss_rows": q_view(use_s)}
    return res, int(all_s.size)


def from_raw(file_list: Path, data_dir: Path, recipe: Path, t0: float) -> tuple[dict, int]:
    from corpus_io import load_records_fh
    from corpus_dataset import effective_margin_of_step
    excl = os.environ.get("MOSAIC_DATA_EXCLUDE") or json.loads(
        recipe.read_text(encoding="utf-8")).get("env", {}).get("MOSAIC_DATA_EXCLUDE")
    names = [ln.strip() for ln in file_list.read_text(encoding="utf-8").splitlines() if ln.strip()]
    kept = sorted(n for n in names if not (excl and re.search(excl, os.path.basename(n))))
    all_sizes, use_sizes = [], []
    for fi, name in enumerate(kept):
        with open(data_dir / name, "rb") as fh:
            recs = load_records_fh(fh)
        per: dict = {}
        for step in recs:
            g = per.setdefault(step.get("game_id"), [0, 0])
            g[0] += 1
            m = effective_margin_of_step(step)
            g[1] += int(np.isfinite(m))  # Ausgang bekannt (Wertgewicht hier nicht nachgebaut)
        for n_all, n_use in per.values():
            all_sizes.append(n_all)
            if n_use:
                use_sizes.append(n_use)
        if (fi + 1) % 50 == 0 or fi + 1 == len(kept):
            print(f"  [{fi + 1}/{len(kept)}] Partien {len(all_sizes):,}, {time.time() - t0:.0f}s", flush=True)
    all_s, use_s = np.asarray(all_sizes), np.asarray(use_sizes)
    res = {"source": "raw", "file_list": str(file_list.relative_to(REPO)) if file_list.is_absolute()
           else str(file_list), "mosaic_data_exclude": excl,
           "n_files_listed": len(names), "n_files_read": len(kept),
           "partition": "echte game_id je Datei",
           "states_per_game_all_rows": dist(all_s),
           "states_per_game_value_loss_rows": dist(use_s),
           "value_loss_rows_definition": "endliches M* (Ausgang bekannt); value_weights NICHT "
                                         "nachgebaut (nur im Cache)",
           "q_view_value_loss_rows": q_view(use_s)}
    return res, int(all_s.size)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--source", choices=["cache", "raw"], default="cache")
    ap.add_argument("--cache", default=str(REPO / "data" / ".cache_d4872bcafb95.h5"))
    ap.add_argument("--file-list", default=str(REPO / "data" / "window_entity_g1_k12_train.txt"))
    ap.add_argument("--data-dir", default=str(REPO / "data"))
    ap.add_argument("--recipe", default=str(REPO / "models" / "entity_margin_m1.recipe.json"))
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    torch.set_num_threads(1)
    t0, c0 = time.time(), time.process_time()
    if a.source == "cache":
        res, n_games = from_cache(Path(a.cache), t0)
    else:
        res, n_games = from_raw(Path(a.file_list), Path(a.data_dir), Path(a.recipe), t0)
    res = {"prereg": "PREREG_entity_value_target.md par.4j, M1c (Zustaende je Partie im g1-Fenster)",
           "grundmenge": "Trainingsanteil des g1-Fensters (data/window_entity_g1_k12_train.txt, "
                         "Monolith d4872bcafb95), alle Zeilen bzw. die fuer den Margin-Wertverlust "
                         "gueltigen Zeilen",
           "einheit": "Zustaende (Cache-Zeilen = Records) je Partie; q * n = erwartete gezaehlte "
                      "Zustaende je Partie und Epoche",
           **res}
    wall, cpu = time.time() - t0, time.process_time() - c0
    res["laufzeit"] = {"wanduhr_s": round(wall, 2), "cpu_s": round(cpu, 2), "threads": 1,
                       "s_je_partie": round(wall / max(1, n_games), 6)}
    out = Path(a.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(res, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    d = res["states_per_game_value_loss_rows"]
    print(f"Partien {d.get('n_games')}, Zustaende je Partie Median {d.get('median')} "
          f"P5 {d.get('p5')} P95 {d.get('p95')}; q-Sicht {res['q_view_value_loss_rows']} -> {out}",
          flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
