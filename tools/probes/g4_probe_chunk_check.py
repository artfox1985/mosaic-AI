# -*- coding: utf-8 -*-
"""Pruefung des Probe-Chunks vor der g4-Erzeugung (PREREG_entity_g4_experiment_plan.md par.11d Nr. 6).

Baut auf `g2_probe_chunk_check.check_records` auf (Such-, Tiling- und Zustandsfelder) und zaehlt dazu die
Pflicht-Felder, die seit g3 im Record stehen muessen (`PREREG_entity_g3_window.md` par.13.1):
`state_exact_fields`, `game_seed`, `search_seed`, `deviation`, `excursion_branch`, `excursion_branch_site`,
`root_margin_mean` / `root_margin_sq_mean` (nur mit dem Momente-Export, `PREREG_entity_g3_window.md` Nr. 1
PFLICHT (2)), dazu je Momente-Record die Varianzprobe `root_margin_sq_mean >= root_margin_mean^2`.

Je Partie (letzter Record der Partie): eigene Punkte beider Seiten (`scores`) und Margin |s0 - s1|; das sind
die Kennzahlen 5 und 6 des Messberichts. Kennzahlen 1 bis 4 (Reihen, Spalten, Strafleiste, Platten) braucht
ein Probe-Chunk nicht: er prueft Felder und Kosten, nicht Spielweise; die Abnahme des Korpus berichtet sie.

Kosten je Partie und Knopf-Stand aus den Lauf-Manifesten (`laufzeit`, `engine_config`, Spec-Pfad).

Grundmenge: alle Records der Probe-Dateien je Klasse; Einheit Anzahl bzw. Anteil der Records, Punkte je
Partie.

Aufruf:
  python -X utf8 -u tools/probes/g4_probe_chunk_check.py --data-dir data/probe_g4_chunk \\
      --out evaluations/artifacts/g4_probe_chunk_check.json
"""
from __future__ import annotations

import argparse
import glob
import json
import os
import sys
import time
from collections import Counter, defaultdict
from pathlib import Path

_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "tools"))
sys.path.insert(0, str(_ROOT / "tools" / "probes"))

from g2_probe_chunk_check import check_records, class_of, load_records  # noqa: E402

G3_FIELDS = ("state_exact_fields", "game_seed", "search_seed", "deviation", "excursion_branch",
             "excursion_branch_site", "root_margin_mean", "root_margin_sq_mean")
ENGINE_KEYS = ("two_pass_symmetric", "single_pass_other_val", "tiling_leaf_enumeration", "tiling_leaf_round5",
               "tau_tiebreak_q", "excursion_kl_weight", "dome_dice", "feature_formula")


def extra_counts(records: list[dict]) -> dict:
    c = Counter()
    var_bad = 0
    last_by_game = {}
    for r in records:
        for f in G3_FIELDS:
            if f in r:
                c[f] += 1
        m, sq = r.get("root_margin_mean"), r.get("root_margin_sq_mean")
        if m is not None and sq is not None:
            c["moments_pair"] += 1
            if float(sq) + 1e-6 * max(1.0, abs(float(sq))) < float(m) ** 2:
                var_bad += 1
        last_by_game[r.get("game_id")] = r
    c["moments_variance_negative"] = var_bad
    own, margin = [], []
    for r in last_by_game.values():
        s = r.get("scores")
        if isinstance(s, (list, tuple)) and len(s) == 2:
            own.extend([float(s[0]), float(s[1])])
            margin.append(abs(float(s[0]) - float(s[1])))
    mean = lambda xs: (sum(xs) / len(xs)) if xs else None  # noqa: E731
    return {"counts": dict(c),
            "scores": {"games": len(margin), "own_points_mean": mean(own), "abs_margin_mean": mean(margin)}}


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--data-dir", required=True)
    ap.add_argument("--out", required=True)
    a = ap.parse_args(argv)
    t0, c0 = time.monotonic(), time.process_time()
    files = sorted(glob.glob(os.path.join(a.data_dir, "selfplay_*.pkl")))
    if not files:
        raise SystemExit(f"ABBRUCH: keine Dateien in {a.data_dir}")
    per_class = defaultdict(list)
    for f in files:
        per_class[class_of(f)].append(f)
    out_classes = {}
    for i, (cls, fl) in enumerate(sorted(per_class.items()), 1):
        recs = []
        for f in fl:
            recs.extend(load_records(f))
        res = check_records(recs)
        res["g3_fields"] = extra_counts(recs)
        res["files"] = len(fl)
        res["games"] = len({r.get("game_id") for r in recs})
        out_classes[cls] = res
        cnt, ex = res["counts"], res["g3_fields"]["counts"]
        sr = cnt.get("search_records", 0)
        print(f"[{i}/{len(per_class)}] {cls}: {len(fl)} Dateien, {res['games']} Partien, "
              f"{cnt.get('records', 0)} Records, Such-Records {sr}", flush=True)
        print("   " + ", ".join(f"{f} {ex.get(f, 0)}" for f in G3_FIELDS)
              + f"; Varianz negativ {ex.get('moments_variance_negative', 0)} / {ex.get('moments_pair', 0)}", flush=True)
        print(f"   tiling_choice {cnt.get('tiling_choice', 0)} (s0 {cnt.get('tiling_chooser_s0', 0)}, solver "
              f"{cnt.get('tiling_chooser_solver', 0)}); hidden_bonus_chip_kinds "
              f"{cnt.get('state.hidden_bonus_chip_kinds', 0)}, spent_bonus_chips "
              f"{cnt.get('state.players.spent_bonus_chips', 0)}; dome_dice_side {cnt.get('dome_dice_side', 0)}; "
              f"Punkte je Seite {res['g3_fields']['scores']['own_points_mean']}, "
              f"|Margin| {res['g3_fields']['scores']['abs_margin_mean']}", flush=True)
    manifests = {}
    for m in sorted(glob.glob(os.path.join(a.data_dir, "manifest_*.json"))):
        d = json.loads(Path(m).read_text(encoding="utf-8"))
        lz = d.get("laufzeit") or {}
        ec = d.get("engine_config") or {}
        cli = d.get("cli_args") or {}
        manifests[os.path.basename(m)] = {
            "laufzeit": lz, "chunk": cli.get("chunk"), "threads": cli.get("threads"),
            "spec": cli.get("spec"), "model": cli.get("model"),
            "engine_config": {k: ec.get(k) for k in ENGINE_KEYS if k in ec},
            "recipe_check": ((d.get("recipe") or {}).get("engine_config_check") or {}).get("deviations"),
        }
        print(f"   Manifest {os.path.basename(m)}: s_je_partie {lz.get('s_je_partie')}, wanduhr_s "
              f"{lz.get('wanduhr_s')}, threads {lz.get('threads')}, engine {manifests[os.path.basename(m)]['engine_config']}",
              flush=True)
    from runtime_block import laufzeit_block
    res = {"tool": "tools/probes/g4_probe_chunk_check.py",
           "prereg": "PREREG_entity_g4_experiment_plan.md par.11d Nr. 6; Pflicht-Felder PREREG_entity_g3_window.md par.13.1",
           "data_dir": a.data_dir, "classes": out_classes, "manifests": manifests,
           "grundmenge": "alle Records der Probe-Dateien je Klasse; Punkte je Partie (letzter Record)",
           "einheit": "Anzahl Records; Punkte; Kosten aus den Lauf-Manifesten (s je Partie)",
           "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=1, n_games=None)}
    Path(a.out).parent.mkdir(parents=True, exist_ok=True)
    Path(a.out).write_text(json.dumps(res, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"-> {a.out}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
