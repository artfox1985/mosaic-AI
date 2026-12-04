# -*- coding: utf-8 -*-
"""tools/probes/dose_curve_pairs.py -- gepaarte Vergleiche der g2-Dosispruefung aus EINEM Artefakt von
tools/checkpoint_val_eval.py (PREREG_entity_g2_dose_curve.md par.7b, Auswertung auf dem Tessa-Val-Satz).

Liest je Checkpoint die Summen je Datei (`per_file`, Spalten `checkpoint_val_eval.PER_FILE_FIELDS`) und rechnet
fuer frei waehlbare Paare (Referenz, Kandidat) die Differenz Referenz minus Kandidat, also positiv = Kandidat
besser, fuer Policy-Val (Kreuzentropie je Policy-Zeile, gepoolt Summe/Summe) und Brier gegen den reinen Ausgang je
Rundenmenge (R1..R5, R1-4, all_rounds). KI: Datei-Bootstrap mit denselben Ziehungen fuer beide Seiten (gepaart),
Perzentil 95 %. Nichts wird neu gerechnet, das Werkzeug liest nur das Artefakt.

Aufruf:
    python -X utf8 tools/probes/dose_curve_pairs.py --artifact evaluations/artifacts/dose_curve_g2_tessa_eval.json \
        --pairs g2-b01s1_p_ep2:g2-b19s1_p_ep2 ... --out evaluations/artifacts/dose_curve_g2_tessa_pairs.json
"""
import argparse
import json
import sys
import time
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from checkpoint_val_eval import PER_FILE_FIELDS, ROUND_SETS  # noqa: E402

DRAWS = 1000
SEED = 20261203
RESULTS_KEY = "checkpoints"
CHECK_HALF_SEED = 20261201  # tools/probes/round_block_probe.py, Haelften wie par.4l


def stem(path: str) -> str:
    name = Path(path).name
    return name[len("alphazero_"):-len(".pth")] if name.startswith("alphazero_") else name


def ratio_draws(pf, names, idx, num_field, den_field):
    i_num, i_den = PER_FILE_FIELDS.index(num_field), PER_FILE_FIELDS.index(den_field)
    num = np.array([pf[n][i_num] for n in names], dtype=np.float64)
    den = np.array([pf[n][i_den] for n in names], dtype=np.float64)
    point = num.sum() / den.sum() if den.sum() > 0 else float("nan")
    s_num, s_den = num[idx].sum(axis=1), den[idx].sum(axis=1)
    with np.errstate(divide="ignore", invalid="ignore"):
        return point, np.where(s_den > 0, s_num / s_den, np.nan)


def ci(d):
    d = d[np.isfinite(d)]
    return [float(np.percentile(d, 2.5)), float(np.percentile(d, 97.5))] if d.size else None


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--artifact", nargs="+", required=True,
                    help="ein Artefakt oder mehrere auf derselben Val-Liste (je eigene Umgebung, etwa g2-b14 mit "
                         "Chip-Eingang gegen g2-b29 ohne: ein Lauf von checkpoint_val_eval kennt nur EINE Umgebung)")
    ap.add_argument("--pairs", nargs="+", required=True, help="referenz:kandidat (Stamm ohne alphazero_/.pth)")
    ap.add_argument("--out", required=True)
    ap.add_argument("--check-half", action="store_true",
                    help="nur die Pruefhaelfte der Val-Dateien (wie round_block_probe: sortierte Namen, "
                         "default_rng(20261201).permutation, Positionen perm[F//2:])")
    args = ap.parse_args()
    t0, c0 = time.time(), time.process_time()
    by = {}
    for a in args.artifact:
        for r in json.load(open(a, encoding="utf-8"))[RESULTS_KEY]:
            if stem(r["path"]) in by:
                raise SystemExit(f"ABBRUCH: {stem(r['path'])} steht in mehr als einem Artefakt")
            by[stem(r["path"])] = r
    names = sorted(next(iter(by.values()))["per_file"].keys())
    if any(sorted(r["per_file"].keys()) != names for r in by.values()):
        raise SystemExit("ABBRUCH: die Artefakte rechnen auf verschiedenen Val-Dateien")
    multi = len(args.artifact) > 1
    if args.check_half:
        perm = np.random.default_rng(CHECK_HALF_SEED).permutation(len(names))
        names = sorted(names[i] for i in perm[len(names) // 2:])
    idx = np.random.default_rng(SEED).integers(0, len(names), size=(DRAWS, len(names)))
    metrics = [("policy_val", "policy_ce_w_sum", "policy_w_sum")] + \
              [(f"brier_{rs}", f"rb_{rs}_sq_net", f"rb_{rs}_n") for rs, _ in ROUND_SETS]
    out = {"artifact": args.artifact[0] if len(args.artifact) == 1 else args.artifact, "files": len(names), "check_half": bool(args.check_half), "draws": DRAWS, "seed": SEED,
           "convention": "diff = Referenz minus Kandidat, positiv = Kandidat besser; Einheit Policy-Val "
                         "Kreuzentropie je Policy-Zeile, Brier je Zustand gegen den reinen Ausgang",
           "levels": {}, "pairs": []}
    for k, r in by.items():
        pf = r["per_file"]
        out["levels"][k] = {m: ratio_draws(pf, names, idx, a, b)[0] for m, a, b in metrics}
    for p in args.pairs:
        ref, cand = p.split(":")
        if ref not in by or cand not in by:
            raise SystemExit(f"ABBRUCH: {p} nicht im Artefakt ({sorted(by)})")
        pr, pc = by[ref]["per_file"], by[cand]["per_file"]
        row = {"reference": ref, "candidate": cand}
        for m, a, b in metrics:
            if m.startswith("brier_") or multi:
                i_b = PER_FILE_FIELDS.index(b)
                if any(pr[n][i_b] != pc[n][i_b] for n in names):
                    raise SystemExit(f"ABBRUCH: Grundmenge {m} ungleich in {p}")
            vr, dr = ratio_draws(pr, names, idx, a, b)
            vc, dc = ratio_draws(pc, names, idx, a, b)
            c = ci(dr - dc)
            row[m] = {"diff": vr - vc, "ci95": c,
                      "significant": None if c is None else bool(c[0] > 0 or c[1] < 0)}
        out["pairs"].append(row)
        print(f"{ref} -> {cand}: " + "  ".join(
            f"{m} {row[m]['diff']:+.5f} [{row[m]['ci95'][0]:+.5f}; {row[m]['ci95'][1]:+.5f}]"
            for m in ("policy_val", "brier_R3", "brier_R4", "brier_R5", "brier_all_rounds")), flush=True)
    out["laufzeit"] = {"wanduhr_s": round(time.time() - t0, 2), "cpu_s": round(time.process_time() - c0, 2),
                       "threads": 1, "s_je_partie": None}
    json.dump(out, open(args.out, "w", encoding="utf-8"), indent=1)
    print(f"geschrieben: {args.out}")


if __name__ == "__main__":
    main()
