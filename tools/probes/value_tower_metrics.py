# -*- coding: utf-8 -*-
"""Kandidaten-Kennzahlen des Wert-Turms je Runde aus Dumps von
`tools/checkpoint_val_eval.py --dump-predictions`
(evaluations/PREREG_entity_value_metric_validation.md par.4, K1, K4, K5, K6).

Je Dump und Runde R1-R5, Grundmenge Zeilen mit mask_vw > 0, Einheit Val-Zeile:
  * `brier` (K1): Mittel von (p_win - Ausgang)^2.
  * `nll` (K4): Mittel von `margin_nll` (-log p am Zielbereich), nur endliche Zeilen.
  * `crps` (K5): Mittel der Summe ueber die Bereiche von (F_k - 1[k >= k*])^2, in Punkten
    (Bereichsbreite 1). F = kumulierte `margin_dist` (float16 im Dump, je Zeile renormiert),
    k* = Zielbereich: M* - gerundetes m_now beim Rest-Kopf, M* beim Endmargin-Kopf, auf den
    Bereich geklemmt. Kleiner ist besser; anders als `nll` zaehlt der Abstand zum Ziel.
  * `auc_p`, `auc_eu` (K6): Anteil der Paare (gewonnene Zeile, verlorene Zeile) derselben Runde,
    in denen die gewonnene den hoeheren Wert hat (Gleichstand der Werte zaehlt halb), fuer
    `p_win` und `value_eu`. Zeilen mit Ausgang genau 0,5 bleiben aussen vor. Gerechnet ueber
    Histogramme mit AUC_BINS Bereichen auf [0, 1]; haengt nur von der Ordnung ab, nicht vom Betrag.
CI: Perzentil-Bootstrap mit der Val-Datei als Block (tools/round_seam_metric.py), dieselben
Ziehungen fuer alle Dumps. `--pairs a:b` gibt die gepaarte Differenz a minus b je Kennzahl.

Aufruf:
    python -X utf8 -u tools/probes/value_tower_metrics.py --dumps <verzeichnis> \\
        --pairs alphazero_b_ep8:alphazero_a_ep1 --out evaluations/artifacts/x.json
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

from round_seam_metric import bootstrap_index, ci95, diff_summary, file_positions  # noqa: E402

ROUNDS = (1, 2, 3, 4, 5)
AUC_BINS = 4096
CHUNK = 20000
METRICS = ("brier", "nll", "crps", "auc_p", "auc_eu")
FIELDS = ("p_win", "outcome", "round", "mask_vw", "file_index", "file_names", "margin_eff_final",
          "margin_now", "value_eu", "margin_nll", "margin_dist", "margin_k_range", "margin_target")


def crps_rows(dist, target_bin):
    """CRPS je Zeile in Bereichsbreiten; `target_bin` = Index des Zielbereichs."""
    out = np.empty(dist.shape[0])
    k_idx = np.arange(dist.shape[1])
    for a in range(0, dist.shape[0], CHUNK):
        p = dist[a:a + CHUNK].astype(np.float64)
        p /= p.sum(axis=1, keepdims=True)
        step = (k_idx[None, :] >= target_bin[a:a + CHUNK, None]).astype(np.float64)
        out[a:a + CHUNK] = ((np.cumsum(p, axis=1) - step) ** 2).sum(axis=1)
    return out


def auc_from_hist(h_win, h_loss):
    """AUC aus Histogrammen [..., bins]: P(Wert Sieg > Wert Niederlage) + 0,5 P(gleich)."""
    below = np.cumsum(h_loss, axis=-1) - h_loss
    num = (h_win * (below + 0.5 * h_loss)).sum(axis=-1)
    with np.errstate(divide="ignore", invalid="ignore"):
        return num / (h_win.sum(axis=-1) * h_loss.sum(axis=-1))


def file_hist(values, file_pos, n_files):
    bins = np.clip((values * AUC_BINS).astype(np.int64), 0, AUC_BINS - 1)
    return np.bincount(file_pos * AUC_BINS + bins,
                       minlength=n_files * AUC_BINS).reshape(n_files, AUC_BINS).astype(np.float64)


def ratio(sums, counts, idx):
    with np.errstate(divide="ignore", invalid="ignore"):
        return float(sums.sum() / counts.sum()), sums[idx].sum(axis=1) / counts[idx].sum(axis=1)


def round_stats(d, idx):
    file_pos, names = file_positions(d)
    n_files = len(names)
    keep = np.asarray(d["mask_vw"]) > 0
    rounds = np.asarray(d["round"])
    p = np.asarray(d["p_win"], dtype=np.float64)
    y = np.asarray(d["outcome"], dtype=np.float64)
    eu = np.asarray(d["value_eu"], dtype=np.float64)
    nll = np.asarray(d["margin_nll"], dtype=np.float64)
    ks = np.asarray(d["margin_k_range"], dtype=np.float64)
    m_star = np.asarray(d["margin_eff_final"], dtype=np.float64)
    target = m_star - (np.round(np.asarray(d["margin_now"], dtype=np.float64))
                       if str(d["margin_target"]) == "rest" else 0.0)
    has_dist = np.isfinite(target) & np.isfinite(nll)
    target_bin = np.clip(np.round(np.where(has_dist, target, 0.0)) - ks[0], 0, ks.size - 1)
    crps = crps_rows(d["margin_dist"], target_bin.astype(np.int64))
    out, draws = {}, {}
    for r in ROUNDS:
        s = keep & (rounds == r)
        sd = s & has_dist
        point, dr = {}, {}
        ones = np.bincount(file_pos[s], minlength=n_files).astype(np.float64)
        ones_d = np.bincount(file_pos[sd], minlength=n_files).astype(np.float64)
        point["brier"], dr["brier"] = ratio(
            np.bincount(file_pos[s], weights=(p[s] - y[s]) ** 2, minlength=n_files), ones, idx)
        point["nll"], dr["nll"] = ratio(
            np.bincount(file_pos[sd], weights=nll[sd], minlength=n_files), ones_d, idx)
        point["crps"], dr["crps"] = ratio(
            np.bincount(file_pos[sd], weights=crps[sd], minlength=n_files), ones_d, idx)
        win, loss = s & (y > 0.5), s & (y < 0.5)
        for name, v in (("auc_p", p), ("auc_eu", eu)):
            ok_w, ok_l = win & np.isfinite(v), loss & np.isfinite(v)
            hw = file_hist(v[ok_w], file_pos[ok_w], n_files)
            hl = file_hist(v[ok_l], file_pos[ok_l], n_files)
            point[name] = float(auc_from_hist(hw.sum(axis=0), hl.sum(axis=0)))
            dr[name] = np.array([auc_from_hist(hw[i].sum(axis=0), hl[i].sum(axis=0)) for i in idx])
        res = {"n_rows": int(s.sum()), "n_rows_dist": int(sd.sum())}
        for m in METRICS:
            res[m] = point[m]
            res[f"{m}_ci95"] = ci95(dr[m])
        out[f"R{r}"] = res
        draws[f"R{r}"] = (point, dr)
    return out, draws, n_files


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--dumps", required=True, help="Verzeichnis mit <stem>.npz")
    ap.add_argument("--stems", nargs="*", default=None, help="nur diese Dumps (Default: alle)")
    ap.add_argument("--pairs", nargs="*", default=[],
                    help="<stem>:<bezug-stem> fuer die gepaarte Differenz (Dump minus Bezug)")
    ap.add_argument("--draws", type=int, default=1000)
    ap.add_argument("--seed", type=int, default=20261004)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    t0 = time.time()
    files = sorted(Path(args.dumps).glob("*.npz"))
    if args.stems:
        files = [f for f in files if f.stem in set(args.stems)]
    if not files:
        raise SystemExit(f"keine Dumps in {args.dumps}")
    per_dump, all_draws, idx, n_files = {}, {}, None, None
    for i, f in enumerate(files, 1):
        with np.load(f, allow_pickle=False) as z:
            missing = [k for k in FIELDS if k not in z]
            if missing:
                raise SystemExit(f"{f.name}: Felder fehlen {missing}")
            d = {k: z[k] for k in FIELDS}
        nf = len(d["file_names"])
        if idx is None:
            n_files, idx = nf, bootstrap_index(nf, args.draws, args.seed)
        elif nf != n_files:
            raise SystemExit(f"{f.name}: {nf} Val-Dateien, erwartet {n_files}")
        per_dump[f.stem], all_draws[f.stem], _ = round_stats(d, idx)
        line = "  ".join(f"R{r} {per_dump[f.stem][f'R{r}']['crps']:.3f}/"
                         f"{per_dump[f.stem][f'R{r}']['auc_eu']:.4f}" for r in ROUNDS)
        print(f"[{i}/{len(files)}] {f.stem}: CRPS/AUC(eu) {line}  ({time.time() - t0:.0f} s)",
              flush=True)

    pairs = {}
    for spec in args.pairs:
        a, b = spec.split(":")
        if a not in all_draws or b not in all_draws:
            raise SystemExit(f"Paar {spec}: Dump fehlt")
        res = {}
        for r in ROUNDS:
            (pa, da), (pb, db) = all_draws[a][f"R{r}"], all_draws[b][f"R{r}"]
            res[f"R{r}"] = {m: diff_summary(pa[m] - pb[m], da[m] - db[m]) for m in METRICS}
        pairs[spec] = res
        for m in METRICS:
            line = "  ".join(
                f"R{r} {res[f'R{r}'][m]['diff']:+.4f}"
                f"{'*' if res[f'R{r}'][m]['sig_pos'] or res[f'R{r}'][m]['sig_neg'] else ''}"
                for r in ROUNDS)
            print(f"Paar {a} minus {b}: {m:7s} {line}", flush=True)

    wall = time.time() - t0
    out = {"tool": "tools/probes/value_tower_metrics.py",
           "prereg": "PREREG_entity_value_metric_validation.md par.4",
           "created": datetime.now().isoformat(timespec="seconds"),
           "args": {"pairs": args.pairs, "draws": args.draws, "seed": args.seed,
                    "auc_bins": AUC_BINS},
           "n_val_files": n_files,
           "units": {"population": "Val-Zeilen mit mask_vw > 0, je Runde",
                     "brier": "(p_win - Ausgang)^2 je Zeile",
                     "nll": "-log p am Zielbereich je Zeile",
                     "crps": "Punkte je Zeile (Bereichsbreite 1)",
                     "auc_p / auc_eu": "Anteil richtig geordneter Paare Sieg/Niederlage, 0,5 = Zufall",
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
