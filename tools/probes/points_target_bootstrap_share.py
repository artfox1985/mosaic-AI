# -*- coding: utf-8 -*-
"""Wie viel vom Ziel des Kopfs `points` ist der Rundenend-Bootstrap `bootstrap_value`?

Nur lesend, rechnet auf einem fertigen Fenster-Cache (keine Partiedateien noetig).
Umkehrung der Mischformel aus `engine/py/corpus_build.py` bei TD_LAMBDA 0,5 und nativem
Bootstrap ([0,1]) an vollstaendigen Partien:

    bv    = 2 * values_wdl - wdl_outcome
    rein  = 2 * points_forecast - (2 * bv - 1)      (Runde 1 bis 4; Runde 5 traegt keinen Bootstrap)

Aufruf: python tools/probes/points_target_bootstrap_share.py --cache data/.cache_g4_nost.h5 --out <json>
(PREREG_bootstrap_value_removal.md par.3)
"""
import argparse
import json
import os
import time

import h5py
import numpy as np

FIELDS = ("points_forecast", "values_wdl", "wdl_outcome", "rounds", "root_q_mask")


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--cache", required=True)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    t0, c0 = time.time(), time.process_time()
    with h5py.File(args.cache, "r") as h:
        env = str(h.attrs.get("mosaic_env_fingerprint", ""))
        key = str(h.attrs.get("mosaic_cache_key", ""))
        col = {k: h[k][...].ravel() for k in FIELDS}
    if "MOSAIC_TD_LAMBDA" in env or "MOSAIC_BOOTSTRAP" in env:
        raise SystemExit("ABBRUCH: Cache mit abweichendem Bootstrap-Knopf, die Umkehrformel gilt nur fuer 0,5.")
    known = col["wdl_outcome"] >= 0
    target, rounds = col["points_forecast"], col["rounds"]
    boot = 2 * col["values_wdl"] - col["wdl_outcome"]
    early = known & (rounds < 5)
    outside = float(((boot < -1e-5) | (boot > 1 + 1e-5))[early].mean())
    if outside > 0:
        raise SystemExit(f"ABBRUCH: {outside:.4%} der Bootstrap-Werte ausserhalb [0,1], Formel passt nicht.")
    by_round = {}
    for r in range(1, 6):
        m = known & (rounds == r)
        row = {"n": int(m.sum()), "std_with": float(target[m].std()), "mean_with": float(target[m].mean())}
        if r < 5:
            win = 2 * boot[m] - 1
            pure = 2 * target[m] - win
            row.update(std_without=float(pure.std()), mean_without=float(pure.mean()),
                       corr_target_bootstrap=float(np.corrcoef(target[m], win)[0, 1]),
                       corr_pure_bootstrap=float(np.corrcoef(pure, win)[0, 1]))
        by_round[str(r)] = row
        print(f"R{r} {row}", flush=True)
    out = {"cache": os.path.basename(args.cache), "cache_key": key, "rows": int(len(target)),
           "rows_with_outcome": int(known.sum()), "share_rounds_1_to_4": float((rounds < 5).mean()),
           "share_root_q_rounds_1_to_4": float(col["root_q_mask"][rounds < 5].mean()),
           "unit": "Zielwert des Kopfs points, tanh-Skala, je Zustand", "by_round": by_round,
           "laufzeit": {"wanduhr_s": round(time.time() - t0, 1), "cpu_s": round(time.process_time() - c0, 1),
                        "threads": 1, "s_je_partie": None}}
    with open(args.out, "w", encoding="utf-8") as f:
        json.dump(out, f, indent=1, ensure_ascii=False)


if __name__ == "__main__":
    main()
