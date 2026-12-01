# -*- coding: utf-8 -*-
"""tools/lambda_by_round_analysis.py -- Auswertung der Analyse lambda je Runde
(evaluations/PREREG_entity_search_generations.md par.4e).

Liest EIN Artefakt von `tools/checkpoint_val_eval.py` (alle Arm-Checkpoints auf demselben
Val-Satz) und rechnet je Arm, Epoche und Runde den Brier gegen den reinen Partieausgang,
Seeds gepoolt (Summe der Quadratfehler / Summe der Zeilen, Spalten `rb_<runde>_*` in
`per_file`), dazu die gepaarte Differenz Arm X minus Arm A mit Datei-Bootstrap (dieselben
Ziehungen fuer alle Arme) und das Verdikt nach der vorregistrierten Regel.

Checkpoint-Namen: `alphazero_entity-lam<ARM>-s<SEED>_ep<EPOCHE>.pth`.
Rechnet nur auf den Summen im Artefakt (kein Netz, keine Daten); Sekundenbruchteile.

Aufruf:
    python -X utf8 tools/lambda_by_round_analysis.py \\
        --artifact evaluations/artifacts/entity_lambda_by_round_eval.json \\
        --out evaluations/artifacts/entity_lambda_by_round_analysis.json
"""
import argparse
import json
import re
import time
from datetime import datetime
from pathlib import Path

import numpy as np

ROUNDS = ["R1", "R2", "R3", "R4", "R5"]
RULE_ROUNDS = ["R2", "R3", "R4"]
NAME_RE = re.compile(r"alphazero_entity-lam([A-Z])-s(\d+)_ep(\d+)\.pth$")


def ci95(d):
    d = d[np.isfinite(d)]
    return [float(np.percentile(d, 2.5)), float(np.percentile(d, 97.5))] if d.size else None


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--artifact", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--reference-arm", default="A")
    ap.add_argument("--draws", type=int, default=1000)
    ap.add_argument("--seed", type=int, default=20261201)
    args = ap.parse_args()
    t0, c0 = time.time(), time.process_time()

    art = json.load(open(args.artifact, encoding="utf-8"))
    fields = art["per_file_fields"]
    groups = {}  # (arm, epoch) -> list of per_file dicts (one per seed)
    seeds = {}
    for e in art["checkpoints"]:
        m = NAME_RE.search(e["path"].replace("\\", "/"))
        if not m:
            continue
        arm, seed, ep = m.group(1), int(m.group(2)), int(m.group(3))
        groups.setdefault((arm, ep), []).append(e["per_file"])
        seeds.setdefault((arm, ep), []).append(seed)
    if not groups:
        raise SystemExit("ABBRUCH: keine Arm-Checkpoints im Artefakt")
    names = sorted(next(iter(groups.values()))[0].keys())
    rng = np.random.default_rng(args.seed)
    idx = rng.integers(0, len(names), size=(args.draws, len(names)))

    def sums(pfs, rs):
        i_n, i_sq = fields.index(f"rb_{rs}_n"), fields.index(f"rb_{rs}_sq_net")
        n = np.zeros(len(names))
        sq = np.zeros(len(names))
        for pf in pfs:
            n += np.array([pf[x][i_n] for x in names])
            sq += np.array([pf[x][i_sq] for x in names])
        return n, sq

    arms = sorted({a for a, _ in groups})
    epochs = sorted({ep for _, ep in groups})
    ref = args.reference_arm
    table = {}
    for ep in epochs:
        if (ref, ep) not in groups:
            raise SystemExit(f"ABBRUCH: Referenz-Arm {ref} fehlt in Epoche {ep}")
        for arm in arms:
            if (arm, ep) not in groups:
                continue
            row = {"seeds": sorted(seeds[(arm, ep)]), "rounds": {}}
            for rs in ROUNDS:
                n_x, sq_x = sums(groups[(arm, ep)], rs)
                n_a, sq_a = sums(groups[(ref, ep)], rs)
                b_x = sq_x.sum() / n_x.sum()
                b_a = sq_a.sum() / n_a.sum()
                r = {"n_rows_pooled": int(n_x.sum()), "brier": float(b_x)}
                if arm != ref:
                    if len(groups[(arm, ep)]) != len(groups[(ref, ep)]):
                        raise SystemExit(f"ABBRUCH: Seedzahl {arm} != {ref} in Epoche {ep}")
                    d = (sq_x[idx].sum(1) / n_x[idx].sum(1)) - (sq_a[idx].sum(1) / n_a[idx].sum(1))
                    ci = ci95(d)
                    r.update({"diff_vs_ref": float(b_x - b_a), "diff_ci95": ci,
                              "sig_better": bool(ci and ci[1] < 0),
                              "sig_worse": bool(ci and ci[0] > 0)})
                row["rounds"][rs] = r
            table.setdefault(f"ep{ep}", {})[arm] = row

    verdicts = {}
    for arm in arms:
        if arm == ref:
            continue
        per_ep = {}
        for ep in epochs:
            row = table[f"ep{ep}"].get(arm)
            if row is None:
                continue
            rr = row["rounds"]
            n_better = sum(rr[r]["sig_better"] for r in RULE_ROUNDS)
            n_worse_rule = sum(rr[r]["sig_worse"] for r in RULE_ROUNDS)
            any_worse = any(rr[r]["sig_worse"] for r in ROUNDS)
            per_ep[ep] = {"better_rule": n_better >= 2 and not any_worse,
                          "any_round_worse": any_worse, "worse_rule": n_worse_rule >= 2,
                          "n_sig_better_R2_4": n_better, "n_sig_worse_R2_4": n_worse_rule}
        better = any(v["better_rule"] and all(not w["any_round_worse"]
                                              for e2, w in per_ep.items() if e2 != e)
                     for e, v in per_ep.items())
        worse = any(v["worse_rule"] for v in per_ep.values())
        verdicts[arm] = {"per_epoch": per_ep,
                         "verdict": "besser" if better else ("schlechter" if worse
                                                             else "nicht unterscheidbar")}

    wall = time.time() - t0
    out = {"tool": "tools/lambda_by_round_analysis.py",
           "prereg": "PREREG_entity_search_generations.md par.4e",
           "created": datetime.now().isoformat(timespec="seconds"),
           "artifact": args.artifact.replace("\\", "/"), "reference_arm": ref,
           "val_files": len(names),
           "definitions": {
               "brier": "Wertkopf gegen reinen Ausgang wdl_outcome, Grundmenge alle Zeilen mit "
                        "wdl_outcome>=0 und value_weights>0 der Runde, Seeds gepoolt "
                        "(Summe Quadratfehler / Summe Zeilen); Einheit mittlerer quadratischer "
                        "Fehler je Zustand",
               "n_rows_pooled": "Zeilen der Runde mal Seedzahl",
               "diff_vs_ref": "Arm minus Referenz-Arm (negativ = Arm besser)",
               "diff_ci95": "Perzentil-Bootstrap 2.5/97.5, Block = Val-Datei, dieselben Ziehungen "
                            "fuer alle Arme und Epochen",
               "rule": "besser in einer Epoche: CI ganz unter 0 in >=2 von R2-R4 und keine "
                       "Runde R1-R5 ganz ueber 0; Verdikt besser, wenn in einer Epoche erfuellt "
                       "und in der anderen keine Runde signifikant schlechter; schlechter, wenn "
                       "in einer Epoche >=2 von R2-R4 signifikant schlechter"},
           "bootstrap": {"draws": args.draws, "seed": args.seed, "unit": "file"},
           "table": table, "verdicts": verdicts,
           "laufzeit": {"wanduhr_s": round(wall, 2), "cpu_s": round(time.process_time() - c0, 2),
                        "threads": 1, "s_je_partie": None,
                        "einheit": "reine Nachrechnung auf Artefakt-Summen"}}
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")

    for ep in epochs:
        print(f"== Epoche {ep} (Brier je Runde; diff zu {ref} [CI95])", flush=True)
        for arm, row in table[f"ep{ep}"].items():
            cells = []
            for rs in ROUNDS:
                r = row["rounds"][rs]
                s = f"{rs} {r['brier']:.5f}"
                if "diff_vs_ref" in r:
                    s += f" ({r['diff_vs_ref']:+.5f} [{r['diff_ci95'][0]:+.5f},{r['diff_ci95'][1]:+.5f}])"
                cells.append(s)
            print(f"   {arm} seeds {row['seeds']}: " + " | ".join(cells), flush=True)
    for arm, v in verdicts.items():
        print(f"   Verdikt {arm}: {v['verdict']}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
