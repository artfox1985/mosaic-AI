# -*- coding: utf-8 -*-
"""Bedingte Streuung der Endmargin je Runde (sigma_r) aus Dumps von
`tools/checkpoint_val_eval.py --dump-predictions`
(evaluations/PREREG_entity_shared_base_towers.md par.5d, g2-b47 Stufen `c` / `d`).

Je Dump und Runde R1-R5, Grundmenge Zeilen mit mask_vw > 0 und endlichem M*, Einheit Punkte:
  * `sigma`: Wurzel aus dem mittleren quadratischen Abstand der echten Endmargin M*
    (`margin_eff_final`) vom Verteilungsmittel E[x] des Netzes. x_k = m_now + k beim
    Rest-Kopf (m_now gerundet wie im Netz), x_k = k beim Endmargin-Kopf; p_k aus
    `margin_dist` (float16 im Dump, je Zeile renormiert).
  * `net_std`: mittlere Standardabweichung der Netz-Verteilung selbst (gelernte Streuung).
  * `bias`: Mittel von M* - E[x].
Ausgabe zusaetzlich das Mittel von `sigma` ueber alle Dumps (die Seeds).

Aufruf:
    python -X utf8 -u tools/probes/margin_round_spread.py --dumps <verzeichnis> --out <json>
"""
import argparse
import json
import sys
import time
from datetime import datetime
from pathlib import Path

import numpy as np

ROUNDS = (1, 2, 3, 4, 5)
CHUNK = 20000


def spread_of_dump(path: Path):
    with np.load(path, allow_pickle=False) as z:
        k_range = z["margin_k_range"]
        residual = str(z["margin_target"]) == "rest"
        keep = (z["mask_vw"] > 0) & np.isfinite(z["margin_eff_final"])
        rounds = z["round"]
        m_star = z["margin_eff_final"].astype(np.float64)
        m_now = np.round(z["margin_now"].astype(np.float64))
        dist = z["margin_dist"]
    ks = np.asarray(k_range, dtype=np.float64)  # Bereichsmitten k_min..k_max
    if dist.shape[1] != ks.size:
        raise SystemExit(f"{path.name}: {dist.shape[1]} Bereiche, {ks.size} Bereichsmitten")
    mean = np.empty(dist.shape[0])
    var = np.empty(dist.shape[0])
    for a in range(0, dist.shape[0], CHUNK):
        p = dist[a:a + CHUNK].astype(np.float64)
        p /= p.sum(axis=1, keepdims=True)
        m1 = p @ ks
        mean[a:a + CHUNK] = m1
        var[a:a + CHUNK] = p @ (ks * ks) - m1 * m1
    if residual:
        mean = mean + m_now
    out = {}
    for r in ROUNDS:
        s = keep & (rounds == r)
        err = m_star[s] - mean[s]
        out[f"R{r}"] = {"n_rows": int(s.sum()), "sigma": float(np.sqrt(np.mean(err ** 2))),
                        "bias": float(err.mean()),
                        "net_std": float(np.sqrt(np.clip(var[s], 0.0, None)).mean()),
                        "m_star_std": float(m_star[s].std())}
    return out, ("rest" if residual else "end")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--dumps", required=True, help="Verzeichnis mit <stem>.npz")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    t0 = time.time()
    files = sorted(Path(args.dumps).glob("*.npz"))
    if not files:
        raise SystemExit(f"keine Dumps in {args.dumps}")
    per_dump, targets = {}, {}
    for i, f in enumerate(files, 1):
        per_dump[f.stem], targets[f.stem] = spread_of_dump(f)
        line = "  ".join(f"R{r} {per_dump[f.stem][f'R{r}']['sigma']:.2f}" for r in ROUNDS)
        print(f"[{i}/{len(files)}] {f.stem} ({targets[f.stem]}): sigma {line}  "
              f"({time.time() - t0:.0f} s)", flush=True)
    mean_sigma = {f"R{r}": float(np.mean([d[f"R{r}"]["sigma"] for d in per_dump.values()]))
                  for r in ROUNDS}
    print("Mittel ueber die Dumps: " + "  ".join(f"R{r} {mean_sigma[f'R{r}']:.2f}"
                                                  for r in ROUNDS), flush=True)
    wall = time.time() - t0
    out = {"tool": "tools/probes/margin_round_spread.py",
           "prereg": "PREREG_entity_shared_base_towers.md par.5d (g2-b47 c/d)",
           "created": datetime.now().isoformat(timespec="seconds"),
           "units": {"population": "Val-Zeilen mit mask_vw > 0 und endlichem M*, je Runde",
                     "sigma": "Punkte; Wurzel aus dem Mittel von (M* - E[x])^2",
                     "net_std": "Punkte; Mittel der Standardabweichung der Netz-Verteilung",
                     "bias": "Punkte; Mittel von M* - E[x]",
                     "m_star_std": "Punkte; unbedingte Streuung von M* in der Runde"},
           "margin_target": targets, "dumps": per_dump, "sigma_mean_over_dumps": mean_sigma,
           "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time(), 1),
                        "threads": 1, "s_je_partie": None}}
    Path(args.out).write_text(json.dumps(out, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"Artefakt: {args.out}  ({wall:.1f} s Wanduhr)", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
