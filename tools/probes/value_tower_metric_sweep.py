# -*- coding: utf-8 -*-
"""Sichtung: viele Kennzahlen des Wert-Turms ueber alle vorhandenen Tuerme-Staende
(evaluations/PREREG_entity_value_metric_validation.md par.7).

Eingabe: Dumps von `tools/checkpoint_val_eval.py --dump-predictions` auf dem Tessa-Val-Satz, Name
`alphazero_<familie>s<seed>[_p1|_p2row]_ep<N>.npz`. Je Dump und Runde R1-R5, Grundmenge Zeilen mit
mask_vw > 0 (Verteilungs-Kennzahlen: zusaetzlich endliches M* und margin_nll), Einheit Val-Zeile,
NUR Punktwerte (kein Bootstrap; Unterschiede sind hier Hinweise, keine Befunde):

  brier        (p_win - Ausgang)^2                          kleiner besser
  ubrier       (E[u] - u(M*))^2, E[u] = value_eu - 0,5       kleiner besser
  nll          -log p am Zielbereich                         kleiner besser
  crps         CRPS der Margin-Verteilung, Punkte            kleiner besser
  mae_mean     |M* - E[x]|, Punkte                           kleiner besser
  rmse_mean    Wurzel aus dem Mittel von (M* - E[x])^2       kleiner besser
  auc_p/auc_eu Trennschaerfe Sieg gegen Niederlage           groesser besser
  slope_p      OLS Ausgang auf p_win                         1 = kalibriert
  slope_eu     OLS u(M*) auf E[u]                            1 = kalibriert
  spread_ratio mittlere Netz-Varianz / mittleres (M* - E[x])^2   1 = Breite passt
  cov50/cov90  Anteil der Zeilen, deren PIT-Wert im mittleren 50- / 90-Prozent-Band liegt
               (PIT = F(k*-1) + 0,5 p(k*));                  0,50 / 0,90 = Breite passt
  net_std      mittlere Standardabweichung der Netz-Verteilung, Punkte (beschreibend)
  sharp_p      Standardabweichung von p_win (beschreibend)

Auswertung ueber die Staende, je Seed und Runde:
  * `spearman_vs_brier`: Rangkorrelation jeder Kennzahl mit dem Brier-Wert ueber alle Staende des
    Seeds (Vorzeichen so gedreht, dass +1 "ordnet wie der Brier" heisst; nur fuer Kennzahlen mit
    Richtung).
  * `best_epoch`: je Familie die Epoche, die jede Kennzahl als beste waehlt (bei slope / spread /
    cov: geringster Abstand zum Sollwert).
  * `discordant_pairs`: Paare von Staenden desselben Seeds, die der Brier-Wert um mindestens
    `--min-brier-gap` trennt und die eine Kennzahl andersherum ordnet (Kandidaten fuer eine
    gepaarte Nachpruefung mit value_tower_metrics.py und fuer Wert-Tausch-Arenen).

Aufruf:
    python -X utf8 -u tools/probes/value_tower_metric_sweep.py --dumps <verzeichnis> \\
        --out evaluations/artifacts/value_tower_metric_sweep.json
"""
import argparse
import json
import re
import sys
import time
from datetime import datetime
from pathlib import Path

import numpy as np

_ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(_ROOT / "tools"))
sys.path.insert(0, str(_ROOT / "tools" / "probes"))

from round_seam_metric import utility  # noqa: E402
from value_tower_metrics import AUC_BINS, CHUNK, FIELDS, ROUNDS, auc_from_hist  # noqa: E402

STEM = re.compile(r"^alphazero_(g2-b\d+[a-d]?)s(\d)(_p1|_p2row)?_ep(\d+)$")
LOWER = ("brier", "ubrier", "nll", "crps", "mae_mean", "rmse_mean")
HIGHER = ("auc_p", "auc_eu")
TARGETED = {"slope_p": 1.0, "slope_eu": 1.0, "spread_ratio": 1.0, "cov50": 0.5, "cov90": 0.9}
DESCRIPTIVE = ("net_std", "sharp_p")
ALL = LOWER + HIGHER + tuple(TARGETED) + DESCRIPTIVE


def badness(metric, value):
    """Kleiner = besser, fuer alle Kennzahlen mit Richtung."""
    if metric in LOWER:
        return value
    if metric in HIGHER:
        return -value
    return abs(value - TARGETED[metric])


def ols_slope(x, y):
    xc = x - x.mean()
    den = float((xc * xc).sum())
    return float((xc * (y - y.mean())).sum() / den) if den > 0 else float("nan")


def auc(values, win, loss):
    def hist(mask):
        b = np.clip((values[mask] * AUC_BINS).astype(np.int64), 0, AUC_BINS - 1)
        return np.bincount(b, minlength=AUC_BINS).astype(np.float64)
    return float(auc_from_hist(hist(win), hist(loss)))


def metrics_of_dump(path: Path):
    with np.load(path, allow_pickle=False) as z:
        missing = [k for k in FIELDS if k not in z]
        if missing:
            raise SystemExit(f"{path.name}: Felder fehlen {missing}")
        d = {k: z[k] for k in FIELDS}
    keep = np.asarray(d["mask_vw"]) > 0
    rounds = np.asarray(d["round"])
    p = np.asarray(d["p_win"], dtype=np.float64)
    y = np.asarray(d["outcome"], dtype=np.float64)
    eu = np.asarray(d["value_eu"], dtype=np.float64)
    nll = np.asarray(d["margin_nll"], dtype=np.float64)
    ks = np.asarray(d["margin_k_range"], dtype=np.float64)
    m_star = np.asarray(d["margin_eff_final"], dtype=np.float64)
    shift = (np.round(np.asarray(d["margin_now"], dtype=np.float64))
             if str(d["margin_target"]) == "rest" else np.zeros_like(m_star))
    has_dist = np.isfinite(m_star) & np.isfinite(nll)
    target = np.where(has_dist, m_star - shift, 0.0)
    target_bin = np.clip(np.round(target) - ks[0], 0, ks.size - 1).astype(np.int64)
    n = p.shape[0]
    mean, var, crps, pit = (np.empty(n) for _ in range(4))
    k_idx = np.arange(ks.size)
    for a in range(0, n, CHUNK):
        q = d["margin_dist"][a:a + CHUNK].astype(np.float64)
        q /= q.sum(axis=1, keepdims=True)
        m1 = q @ ks
        mean[a:a + CHUNK] = m1
        var[a:a + CHUNK] = np.clip(q @ (ks * ks) - m1 * m1, 0.0, None)
        cdf = np.cumsum(q, axis=1)
        tb = target_bin[a:a + CHUNK]
        step = (k_idx[None, :] >= tb[:, None]).astype(np.float64)
        crps[a:a + CHUNK] = ((cdf - step) ** 2).sum(axis=1)
        rows = np.arange(q.shape[0])
        pit[a:a + CHUNK] = cdf[rows, tb] - 0.5 * q[rows, tb]
    err = target - mean
    u_real = utility(np.where(np.isfinite(m_star), m_star, 0.0))
    out = {}
    for r in ROUNDS:
        s = keep & (rounds == r)
        sd = s & has_dist
        se = sd & np.isfinite(eu)
        win, loss = s & (y > 0.5), s & (y < 0.5)
        mse = float(np.mean(err[sd] ** 2))
        out[f"R{r}"] = {
            "n_rows": int(s.sum()), "n_rows_dist": int(sd.sum()),
            "brier": float(np.mean((p[s] - y[s]) ** 2)),
            "ubrier": float(np.mean((eu[se] - 0.5 - u_real[se]) ** 2)),
            "nll": float(nll[sd].mean()), "crps": float(crps[sd].mean()),
            "mae_mean": float(np.abs(err[sd]).mean()), "rmse_mean": float(np.sqrt(mse)),
            "auc_p": auc(p, win, loss),
            "auc_eu": auc(eu, win & np.isfinite(eu), loss & np.isfinite(eu)),
            "slope_p": ols_slope(p[s], y[s]), "slope_eu": ols_slope(eu[se] - 0.5, u_real[se]),
            "spread_ratio": float(var[sd].mean() / mse),
            "cov50": float(np.mean((pit[sd] > 0.25) & (pit[sd] < 0.75))),
            "cov90": float(np.mean((pit[sd] > 0.05) & (pit[sd] < 0.95))),
            "net_std": float(np.sqrt(var[sd]).mean()), "sharp_p": float(p[s].std())}
    return out


def spearman(a, b):
    ra, rb = np.argsort(np.argsort(a)), np.argsort(np.argsort(b))
    return float(np.corrcoef(ra, rb)[0, 1]) if len(a) > 2 else float("nan")


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--dumps", required=True, nargs="+", help="Verzeichnisse mit <stem>.npz")
    ap.add_argument("--min-brier-gap", type=float, default=0.002)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    t0 = time.time()
    files = {}
    for folder in args.dumps:
        for f in sorted(Path(folder).glob("*.npz")):
            if STEM.match(f.stem):
                files.setdefault(f.stem, f)
    if not files:
        raise SystemExit(f"keine passenden Dumps in {args.dumps}")
    per_dump, meta = {}, {}
    for i, (stem, f) in enumerate(sorted(files.items()), 1):
        fam, seed, suffix, epoch = STEM.match(stem).groups()
        meta[stem] = {"family": fam + (suffix or ""), "seed": int(seed), "epoch": int(epoch)}
        per_dump[stem] = metrics_of_dump(f)
        print(f"[{i}/{len(files)}] {stem}  ({time.time() - t0:.0f} s)", flush=True)

    directed = LOWER + HIGHER + tuple(TARGETED)
    analysis = {}
    for seed in sorted({m["seed"] for m in meta.values()}):
        stems = [s for s in sorted(per_dump) if meta[s]["seed"] == seed]
        res = {}
        for r in ROUNDS:
            key = f"R{r}"
            bad = {m: np.array([badness(m, per_dump[s][key][m]) for s in stems]) for m in directed}
            rho = {m: spearman(bad[m], bad["brier"]) for m in directed if m != "brier"}
            best = {}
            for fam in sorted({meta[s]["family"] for s in stems}):
                idx = [j for j, s in enumerate(stems) if meta[s]["family"] == fam]
                best[fam] = {m: meta[stems[idx[int(np.argmin(bad[m][idx]))]]]["epoch"]
                             for m in directed}
            disc = {m: 0 for m in directed if m != "brier"}
            examples = {m: [] for m in disc}
            n_pairs = 0
            for a in range(len(stems)):
                for b in range(a + 1, len(stems)):
                    gap = bad["brier"][a] - bad["brier"][b]
                    if abs(gap) < args.min_brier_gap:
                        continue
                    n_pairs += 1
                    for m in disc:
                        if (bad[m][a] - bad[m][b]) * gap < 0:
                            disc[m] += 1
                            if len(examples[m]) < 5:
                                examples[m].append([stems[a], stems[b], float(gap)])
            res[key] = {"n_states": len(stems), "spearman_vs_brier": rho, "best_epoch": best,
                        "n_pairs_brier_separated": n_pairs, "discordant_pairs": disc,
                        "discordant_examples": examples}
            print(f"Seed {seed} {key}: n={len(stems)}  rho gegen Brier  " + "  ".join(
                f"{m} {rho[m]:+.2f}" for m in rho), flush=True)
            print(f"   gegenlaeufig von {n_pairs} Paaren (Brier-Abstand >= {args.min_brier_gap}): "
                  + "  ".join(f"{m} {disc[m]}" for m in disc), flush=True)
        analysis[f"seed{seed}"] = res

    wall = time.time() - t0
    out = {"tool": "tools/probes/value_tower_metric_sweep.py",
           "prereg": "PREREG_entity_value_metric_validation.md par.7",
           "created": datetime.now().isoformat(timespec="seconds"),
           "args": {"dumps": [Path(x).name for x in args.dumps],
                    "min_brier_gap": args.min_brier_gap},
           "units": {"population": "Val-Zeilen mit mask_vw > 0, je Runde; Punktwerte ohne Bootstrap",
                     "spearman_vs_brier": "Rangkorrelation ueber die Staende eines Seeds, +1 = ordnet wie der Brier",
                     "discordant_pairs": "Paare von Staenden, Brier-Abstand >= min_brier_gap, Kennzahl ordnet andersherum"},
           "meta": meta, "dumps": per_dump, "analysis": analysis,
           "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time(), 1),
                        "threads": 1, "s_je_partie": None}}
    Path(args.out).write_text(json.dumps(out, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"Artefakt: {args.out}  ({wall:.1f} s Wanduhr)", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
