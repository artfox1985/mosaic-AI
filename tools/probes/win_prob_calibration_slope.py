# -*- coding: utf-8 -*-
"""Kalibrierungs-Steigung des Wertkopfs je Runde aus Dumps von
`tools/checkpoint_val_eval.py --dump-predictions` (Pflicht-Kennzahl in
evaluations/PREREG_entity_shared_base_towers.md par.5d).

Je Dump und Runde R1-R5, Grundmenge Zeilen mit mask_vw > 0, Einheit Val-Zeile:
  * `side_slope`: OLS-Steigung Ausgang (0/1) auf P(Sieg) (`p_win`), dimensionslos;
    1 = kalibriert, < 1 = zu scharf (ueberzuversichtlich), > 1 = zu flach.
  * `eu_slope`: OLS-Steigung u_real = u(M*) auf E[u] (`value_eu` - 0,5), nur wenn der Dump
    `margin_eff_final` traegt (Val-Cache mit MOSAIC_CACHE_MARGIN_DIST=1).
  * Brier (p_win - Ausgang)^2 als Gegenprobe zum Artefakt von checkpoint_val_eval.py.
CI: Perzentil-Bootstrap mit der Val-Datei als Block (Bausteine aus
tools/round_seam_metric.py), dieselben Ziehungen fuer alle Dumps. Mit `--reference <stem>`
zusaetzlich die gepaarte Differenz Dump minus Bezug je Kennzahl.

Aufruf:
    python -X utf8 -u tools/probes/win_prob_calibration_slope.py --dumps <verzeichnis> \\
        --pairs alphazero_a_ep1:alphazero_ref_ep1 --out evaluations/artifacts/x.json
"""
import argparse
import json
import sys
import time
from datetime import datetime
from pathlib import Path

import numpy as np

_ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(_ROOT / "tools"))

from round_seam_metric import (bootstrap_index, boot_moments, ci95, diff_summary,  # noqa: E402
                               file_positions, moment_sums, ols_from_moments, utility)

ROUNDS = (1, 2, 3, 4, 5)


def round_stats(d, idx):
    """Punktwerte und Ziehungen je Runde fuer einen Dump."""
    file_pos, names = file_positions(d)
    n_files = len(names)
    keep = np.asarray(d["mask_vw"]) > 0
    rounds = np.asarray(d["round"])
    p = np.asarray(d["p_win"], dtype=np.float64)
    y = np.asarray(d["outcome"], dtype=np.float64)
    has_eu = "margin_eff_final" in d and "value_eu" in d
    if has_eu:
        m_eff = np.asarray(d["margin_eff_final"], dtype=np.float64)
        eu = np.asarray(d["value_eu"], dtype=np.float64) - 0.5
        has_eu = bool(np.isfinite(m_eff[keep]).all() and np.isfinite(eu[keep]).all())
    out, draws = {}, {}
    for r in ROUNDS:
        s = keep & (rounds == r)
        fp = file_pos[s]
        ones = np.bincount(fp, minlength=n_files).astype(np.float64)
        sq = np.bincount(fp, weights=(p[s] - y[s]) ** 2, minlength=n_files)
        mom = moment_sums(p[s], y[s], fp, n_files)
        slope, icpt = ols_from_moments(mom.sum(axis=1))
        d_slope, _ = ols_from_moments(boot_moments(mom, idx))
        with np.errstate(divide="ignore", invalid="ignore"):
            d_brier = sq[idx].sum(axis=1) / ones[idx].sum(axis=1)
        res = {"n_rows": int(s.sum()), "brier": float(sq.sum() / ones.sum()),
               "brier_ci95": ci95(d_brier), "side_slope": float(slope),
               "side_intercept": float(icpt), "side_slope_ci95": ci95(d_slope),
               "p_win_std": float(p[s].std())}
        dr = {"brier": d_brier, "side_slope": d_slope}
        point = {"brier": res["brier"], "side_slope": float(slope)}
        if has_eu:
            mom_u = moment_sums(eu[s], utility(m_eff[s]), fp, n_files)
            slope_u, _ = ols_from_moments(mom_u.sum(axis=1))
            dr["eu_slope"], _ = ols_from_moments(boot_moments(mom_u, idx))
            res["eu_slope"] = float(slope_u)
            res["eu_slope_ci95"] = ci95(dr["eu_slope"])
            point["eu_slope"] = float(slope_u)
        out[f"R{r}"] = res
        draws[f"R{r}"] = (point, dr)
    return out, draws, n_files


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--dumps", required=True, help="Verzeichnis mit <stem>.npz")
    ap.add_argument("--pairs", nargs="*", default=[],
                    help="<stem>:<bezug-stem> fuer die gepaarte Differenz (Dump minus Bezug)")
    ap.add_argument("--draws", type=int, default=1000)
    ap.add_argument("--seed", type=int, default=20261004)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    t0 = time.time()
    files = sorted(Path(args.dumps).glob("*.npz"))
    if not files:
        raise SystemExit(f"keine Dumps in {args.dumps}")
    per_dump, all_draws, idx, n_files = {}, {}, None, None
    for i, f in enumerate(files, 1):
        with np.load(f, allow_pickle=False) as z:
            d = {k: z[k] for k in ("p_win", "outcome", "round", "mask_vw", "file_index",
                                   "file_names", "margin_eff_final", "value_eu") if k in z}
        nf = len(d["file_names"])
        if idx is None:
            n_files, idx = nf, bootstrap_index(nf, args.draws, args.seed)
        elif nf != n_files:
            raise SystemExit(f"{f.name}: {nf} Val-Dateien, erwartet {n_files}")
        per_dump[f.stem], all_draws[f.stem], _ = round_stats(d, idx)
        line = "  ".join(f"R{r} {per_dump[f.stem][f'R{r}']['side_slope']:.3f}" for r in ROUNDS)
        print(f"[{i}/{len(files)}] {f.stem}: Seiten-Steigung {line}  ({time.time() - t0:.0f} s)",
              flush=True)

    pairs = {}
    for spec in args.pairs:
        a, b = spec.split(":")
        if a not in all_draws or b not in all_draws:
            raise SystemExit(f"Paar {spec}: Dump fehlt")
        res = {}
        for r in ROUNDS:
            (pa, da), (pb, db) = all_draws[a][f"R{r}"], all_draws[b][f"R{r}"]
            res[f"R{r}"] = {m: diff_summary(pa[m] - pb[m], da[m] - db[m])
                            for m in pa if m in pb}
        pairs[spec] = res
        line = "  ".join(f"R{r} {res[f'R{r}']['side_slope']['diff']:+.3f}"
                         f"{'*' if res[f'R{r}']['side_slope']['sig_pos'] or res[f'R{r}']['side_slope']['sig_neg'] else ''}"
                         for r in ROUNDS)
        print(f"Paar {a} minus {b}: Seiten-Steigung {line}", flush=True)

    wall = time.time() - t0
    out = {"tool": "tools/probes/win_prob_calibration_slope.py",
           "prereg": "PREREG_entity_shared_base_towers.md par.5d",
           "created": datetime.now().isoformat(timespec="seconds"),
           "args": {"pairs": args.pairs, "draws": args.draws, "seed": args.seed},
           "n_val_files": n_files,
           "units": {"population": "Val-Zeilen mit mask_vw > 0, je Runde",
                     "side_slope": "OLS Ausgang (0/1) auf p_win, dimensionslos; < 1 = zu scharf",
                     "eu_slope": "OLS u(M*) auf E[u], dimensionslos; < 1 = zu scharf",
                     "brier": "(p_win - Ausgang)^2 je Zeile",
                     "ci": "Perzentil 2,5/97,5, Block = Val-Datei",
                     "pairs": "erster Dump minus zweiter; sig_pos/sig_neg = CI ganz ueber/unter 0"},
           "dumps": per_dump, "pairs": pairs,
           "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time(), 1),
                        "threads": 1, "s_je_partie": None}}
    Path(args.out).write_text(json.dumps(out, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"Artefakt: {args.out}  ({wall:.1f} s Wanduhr)", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
