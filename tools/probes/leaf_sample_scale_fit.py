# -*- coding: utf-8 -*-
"""Fit der Blattwert-Skala auf Suchblaettern (evaluations/PREREG_entity_value_metric_validation.md par.7f,
Stufe 2). NUR Messinstrument: schreibt ein Artefakt, nie eine Spec.

Eingabe: die Blatt-Records der Blatt-Stichprobe (`self_play.py --leaf-sample-k k`, Dateien
`data/leafsample/leafsample_<version>_*.pkl`, ein Record je Blatt, gebaut in `engine/src/self_play.rs`
`leaf_sample_record`). Gefittet wird auf dem GESPEICHERTEN Suchwert `value_eu` (= 0,5 + E[u] des rohen
Netzwerts, den die Suche am Knoten gelesen hat, aus Sicht des Spielers am Zug am Blatt), nicht auf einer
Neuberechnung.

  * Grundmenge: Blatt-Records mit `completed` true und endlichem M* und `value_eu`; M* =
    `corpus_dataset.effective_margin_of_step` (geklemmte `scores`, Spieler = `player` = am Blatt am Zug,
    Gleichstand +-1 nach `winner`). Records mit `completed` false (Ausspielen abgebrochen oder Knotenart
    nicht fortsetzbar, `skip_reason`) sind ausgeschlossen; ihr Anteil wird je Knotenart berichtet
    (par.7f Grenze (b)).
  * Einheit: Blatt. Block: Quellpartie (`source_game_id`); alle Blaetter einer Partie sind korreliert.
  * Haelften: Quellpartien nach `source_game_id` sortiert, gerade Position = A (Fit), ungerade = B
    (Pruefung). Deterministisch, kein Zufall.
  * Je Runde des Blatts (`leaf_round`): s_r = OLS-Steigung von u(M*) auf E[u] = value_eu - 0,5 auf A (mit
    Achsenabschnitt, Bauform `tools/probes/leaf_value_round_scale_fit.py`); auf B Steigung vorher und
    nachher (vorher / s_r) und quadratischer Fehler vorher und nachher. Mindestens `--min-per-half`
    (Default 100, par.7f) Blaetter je Runde und Haelfte, sonst KEIN Faktor fuer diese Runde (Eintrag
    `factor` null mit Grund, kein Abbruch).
  * Zusaetzlich BERICHTET (par.7f, keine Schichtung): derselbe Fit je Tiefenklasse (1, 2, 3-4, 5+; Tiefe =
    Baumkanten inkl. Teilstufen und Zufallsknoten) und je Knotenart (`node_kind`), jeweils ueber beide
    Haelften, mit Bootstrap-CI der Steigung ueber Quellpartien.
  * Bootstrap: Quellpartie als Block, Ziehungen und Seed wie `tools/round_seam_metric.py`
    (`bootstrap_index`, 1000 Ziehungen, Seed 20261201). Jeder Fit traegt CI von Steigung UND
    Achsenabschnitt.
  * Zweiter Blattwert (`other_side`, PREREG_entity_leaf_value_calibration.md par.6.3): je Runde auf
    den Blaettern der Fit-Grundmenge mit `other_value_source` "flipped_pass" (geflippter Pass der Suche,
    `other_value_eu` aus Sicht des Spielers NICHT am Zug): n, Mittel von value_eu - 0,5 und
    other_value_eu - 0,5, Mittel der Summe value_eu + other_value_eu - 1 mit Bootstrap-CI,
    Korrelation, OLS u(M* aus Sicht des anderen) auf other_value_eu - 0,5 mit CI beider Koeffizienten.
    Dateien ohne die Felder laufen weiter; `other_side` ist dann null mit Grund.

Aufruf:
    python -X utf8 -u tools/probes/leaf_sample_scale_fit.py \\
        --pattern "leafsample_g2-b28s1_*.pkl" --out evaluations/artifacts/leaf_sample_scale_fit_<name>.json
"""
import argparse
import glob
import json
import os
import sys
import time
from collections import Counter
from datetime import datetime
from pathlib import Path

import numpy as np

_ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "tools"))
sys.path.insert(0, str(_ROOT / "engine" / "py"))

from corpus_io import load_records  # noqa: E402
from corpus_dataset import effective_margin_of_step  # noqa: E402
from round_seam_metric import (boot_moments, bootstrap_index, ci95, mean_from_sums,  # noqa: E402
                               moment_sums, ols_from_moments, utility)

ROUNDS = (1, 2, 3, 4, 5)
DEPTH_CLASSES = (("1", 1, 1), ("2", 2, 2), ("3-4", 3, 4), ("5+", 5, 10**9))


def ols(x, y):
    """(Steigung, Achsenabschnitt) von y auf x; NaN bei konstantem x oder leerer Menge."""
    if x.size == 0:
        return float("nan"), float("nan")
    xm, ym = float(x.mean()), float(y.mean())
    xc = x - xm
    den = float((xc * xc).sum())
    if den <= 0:
        return float("nan"), float("nan")
    slope = float((xc * (y - ym)).sum() / den)
    return slope, ym - slope * xm


def _f(v):
    """JSON-taugliche Zahl (NaN -> None)."""
    return None if v is None or not np.isfinite(v) else float(v)


def load_leaves(files):
    """Alle Blatt-Records der Dateien; bricht ab, wenn ein Record kein Blatt-Record ist."""
    recs = []
    for i, f in enumerate(files):
        part = load_records(f)
        bad = [r for r in part if not (isinstance(r, dict) and r.get("leaf_sample"))]
        if bad:
            raise SystemExit(f"{os.path.basename(f)}: {len(bad)} Records ohne leaf_sample-Feld "
                             "(keine Blatt-Stichprobe?)")
        recs.extend(part)
        print(f"  [{i + 1}/{len(files)}] {os.path.basename(f)}: {len(part)} Blaetter", flush=True)
    return recs


def slope_with_ci(x, y, block, n_blocks, idx):
    """OLS-Steigung und Achsenabschnitt ueber die ganze Menge plus Bootstrap-CI beider mit
    Quellpartie als Block."""
    if x.size < 2:
        return {"n_leaves": int(x.size), "slope": None, "intercept": None, "slope_ci95": None,
                "intercept_ci95": None}
    m = moment_sums(x, y, block, n_blocks)
    slope, icpt = ols_from_moments(m.sum(axis=1))
    bs, bi = ols_from_moments(boot_moments(m, idx))
    return {"n_leaves": int(x.size), "n_source_games": int(np.unique(block).size),
            "slope": _f(slope), "intercept": _f(icpt), "slope_ci95": ci95(bs), "intercept_ci95": ci95(bi)}


def mean_with_ci(v, block, n_blocks, idx):
    """Mittel von v plus Bootstrap-CI mit Quellpartie als Block (Summen je Partie)."""
    if v.size == 0:
        return {"mean": None, "ci95": None}
    m = moment_sums(np.zeros_like(v), v, block, n_blocks)
    bm = mean_from_sums(boot_moments(m, idx))
    return {"mean": _f(float(v.mean())), "ci95": ci95(bm)}


def other_side_entry(xm, xo, y_other, block, n_blocks, idx):
    """Zweiter Blattwert (PREREG_entity_leaf_value_calibration.md par.6.3) auf einer Grundmenge:
    xm = value_eu - 0,5 (Spieler am Zug), xo = other_value_eu - 0,5 (Spieler NICHT am Zug),
    y_other = u(M*) aus Sicht des Spielers NICHT am Zug."""
    n = int(xm.size)
    if n == 0:
        return {"n_leaves": 0, "no_value_reason": "keine Blaetter mit other_value_source flipped_pass"}
    corr = None
    if n >= 3 and np.std(xm) > 0 and np.std(xo) > 0:
        corr = _f(float(np.corrcoef(xm, xo)[0, 1]))
    return {"n_leaves": n, "n_source_games": int(np.unique(block).size),
            "mean_mover_eu_minus_half": _f(float(xm.mean())),
            "mean_other_eu_minus_half": _f(float(xo.mean())),
            "mean_sum_minus_one": mean_with_ci(xm + xo, block, n_blocks, idx),
            "corr_mover_other": corr,
            "fit_u_mstar_other_on_other_eu": slope_with_ci(xo, y_other, block, n_blocks, idx)}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--data-dir", default=str(_ROOT / "data" / "leafsample"))
    ap.add_argument("--pattern", required=True, help="Dateimuster in --data-dir, z.B. 'leafsample_g2-b28s1_*.pkl'")
    ap.add_argument("--min-per-half", type=int, default=100, help="Mindestzahl Blaetter je Runde und Haelfte (par.7f)")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    if not os.path.basename(args.pattern).startswith("leafsample_"):
        raise SystemExit("--pattern muss mit 'leafsample_' beginnen (Blatt-Stichprobe, kein Korpus)")
    t0, c0 = time.time(), time.process_time()
    files = sorted(glob.glob(os.path.join(args.data_dir, args.pattern)))
    if not files:
        raise SystemExit(f"keine Datei zu {args.pattern} in {args.data_dir}")
    print(f"=== {datetime.now():%H:%M:%S} {len(files)} Dateien", flush=True)
    recs = load_leaves(files)

    # Anteil nicht ausgespielter Blaetter je Knotenart (par.7f Grenze (b)), VOR jedem Filter.
    kinds_all = Counter(str(r.get("node_kind")) for r in recs)
    kinds_skip = Counter(str(r.get("node_kind")) for r in recs if r.get("completed") is not True)
    reasons = Counter(str(r.get("skip_reason")) for r in recs if r.get("completed") is not True)
    skip_by_kind = {k: {"n_leaves": n, "n_not_completed": kinds_skip.get(k, 0),
                        "share_not_completed": kinds_skip.get(k, 0) / n} for k, n in sorted(kinds_all.items())}

    m_star = np.array([effective_margin_of_step(r) if r.get("completed") is True else np.nan for r in recs],
                      dtype=np.float64)
    eu = np.array([np.nan if r.get("value_eu") is None else float(r["value_eu"]) for r in recs], dtype=np.float64)
    keep = np.isfinite(m_star) & np.isfinite(eu)
    rounds = np.array([int(r.get("leaf_round") or 0) for r in recs])
    depth = np.array([int(r.get("depth") or 0) for r in recs])
    node_kind = np.array([str(r.get("node_kind")) for r in recs])
    games = sorted({str(r["source_game_id"]) for r in recs})
    game_pos = {g: i for i, g in enumerate(games)}
    block = np.array([game_pos[str(r["source_game_id"])] for r in recs], dtype=np.int64)
    half_a = (block % 2) == 0
    n_blocks = len(games)
    idx = bootstrap_index(n_blocks)

    x_all = eu - 0.5
    y_all = utility(np.where(np.isfinite(m_star), m_star, 0.0))

    per_round = {}
    for r in ROUNDS:
        s_all = keep & (rounds == r)
        a, b = s_all & half_a, s_all & ~half_a
        entry = {"n_leaves_fit_a": int(a.sum()), "n_leaves_check_b": int(b.sum()),
                 "n_games_fit_a": int(np.unique(block[a]).size), "n_games_check_b": int(np.unique(block[b]).size),
                 "all_leaves": slope_with_ci(x_all[s_all], y_all[s_all], block[s_all], n_blocks, idx)}
        if a.sum() < args.min_per_half or b.sum() < args.min_per_half:
            entry["factor"] = None
            entry["no_factor_reason"] = f"weniger als {args.min_per_half} Blaetter in einer Haelfte"
            per_round[f"R{r}"] = entry
            print(f"    R{r}: kein Faktor (A {int(a.sum())}, B {int(b.sum())})", flush=True)
            continue
        slope_a, icpt_a = ols(x_all[a], y_all[a])
        slope_b, icpt_b = ols(x_all[b], y_all[b])
        xb, yb = x_all[b], y_all[b]
        scaled = slope_a * xb if np.isfinite(slope_a) else xb * np.nan
        entry.update({
            "factor": _f(slope_a), "intercept_fit_a": _f(icpt_a),
            "half_spread_abs": _f(abs(slope_a - slope_b)),
            "check_b": {
                "slope_before": _f(slope_b),
                "slope_after": _f(slope_b / slope_a) if np.isfinite(slope_a) and slope_a != 0 else None,
                "intercept_before": _f(icpt_b),
                "sq_err_before": _f(np.mean((xb - yb) ** 2)),
                "sq_err_after": _f(np.mean((scaled - yb) ** 2)),
            },
        })
        per_round[f"R{r}"] = entry
        c = entry["check_b"]
        print(f"    R{r}: s = {slope_a:.4f} (A {int(a.sum())}, B {int(b.sum())})  B: Steigung "
              f"{c['slope_before']} -> {c['slope_after']}, quadr. Fehler {c['sq_err_before']} -> "
              f"{c['sq_err_after']}", flush=True)

    per_depth = {}
    for name, lo, hi in DEPTH_CLASSES:
        s = keep & (depth >= lo) & (depth <= hi)
        per_depth[name] = {"pooled": slope_with_ci(x_all[s], y_all[s], block[s], n_blocks, idx),
                           "by_round": {f"R{r}": slope_with_ci(x_all[s & (rounds == r)], y_all[s & (rounds == r)],
                                                               block[s & (rounds == r)], n_blocks, idx)
                                        for r in ROUNDS}}
    per_kind = {}
    for k in sorted(set(node_kind[keep].tolist())):
        s = keep & (node_kind == k)
        per_kind[k] = slope_with_ci(x_all[s], y_all[s], block[s], n_blocks, idx)

    # Zweiter Blattwert (PREREG_entity_leaf_value_calibration.md par.6.3). Grundmenge je Runde:
    # Blaetter der Fit-Grundmenge (`keep`) mit other_value_source "flipped_pass" und endlichem
    # other_value_eu. "one_minus_mover" ist per Konstruktion Nullsumme und nur gezaehlt. M* aus Sicht
    # des Spielers NICHT am Zug: effective_margin_of_step mit player = 1 - player, direkt gerechnet
    # (u ist ungerade, u(-x) = -u(x), tools/eu_offline_metric.py `utility`; beim Gleichstand traegt
    # der Record +-1 nach `winner`, also ist auch dort M*_other = -M* bei winner in {0, 1}).
    has_other_fields = any("other_value_source" in r for r in recs)
    source = np.array([str(r.get("other_value_source")) for r in recs])
    o_eu = np.array([np.nan if r.get("other_value_eu") is None else float(r["other_value_eu"]) for r in recs],
                    dtype=np.float64)
    m_star_other = np.array([effective_margin_of_step({**r, "player": 1 - int(r["player"])})
                             if r.get("completed") is True else np.nan for r in recs], dtype=np.float64)
    keep2 = keep & (source == "flipped_pass") & np.isfinite(o_eu) & np.isfinite(m_star_other)
    xo_all = o_eu - 0.5
    yo_all = utility(np.where(np.isfinite(m_star_other), m_star_other, 0.0))
    if has_other_fields:
        other_side = {
            "source_counts_fit_set": dict(sorted(Counter(source[keep].tolist()).items())),
            "pooled": other_side_entry(x_all[keep2], xo_all[keep2], yo_all[keep2], block[keep2], n_blocks, idx),
            "rounds": {f"R{r}": other_side_entry(x_all[keep2 & (rounds == r)], xo_all[keep2 & (rounds == r)],
                                                 yo_all[keep2 & (rounds == r)], block[keep2 & (rounds == r)],
                                                 n_blocks, idx)
                       for r in ROUNDS},
        }
        for r in ROUNDS:
            e = other_side["rounds"][f"R{r}"]
            if e["n_leaves"]:
                s = e["mean_sum_minus_one"]
                f = e["fit_u_mstar_other_on_other_eu"]
                print(f"    R{r} anderer Spieler: n={e['n_leaves']} Summe-1 {s['mean']} {s['ci95']}  "
                      f"corr {e['corr_mover_other']}  Steigung {f['slope']} {f['slope_ci95']}", flush=True)
    else:
        other_side = {"pooled": None, "rounds": {f"R{r}": None for r in ROUNDS},
                      "no_value_reason": "Records ohne other_value_source (Blatt-Stichprobe vor dem Zusatzfeld "
                                         "other_raw_value / other_value_eu gebaut)"}

    n_games_src = len(games)
    out = {
        "tool": "tools/probes/leaf_sample_scale_fit.py",
        "prereg": "evaluations/PREREG_entity_value_metric_validation.md par.7f (Stufe 2)",
        "created": datetime.now().isoformat(timespec="seconds"),
        "args": {"data_dir": args.data_dir, "pattern": args.pattern, "min_per_half": args.min_per_half},
        "files": [os.path.basename(f) for f in files],
        "units": {
            "grundmenge": "Blatt-Records mit completed true, endlichem M* und value_eu",
            "einheit": "Blatt; Block = Quellpartie (source_game_id)",
            "haelften": "Quellpartien nach source_game_id sortiert, gerade Position = A (Fit), ungerade = B",
            "factor": "OLS-Steigung u(M*) auf E[u] = value_eu - 0,5 auf Haelfte A, je Runde des Blatts",
            "m_star": "corpus_dataset.effective_margin_of_step, Sicht des Spielers am Zug am Blatt",
            "bootstrap": "1000 Ziehungen ueber Quellpartien, Seed 20261201 (round_seam_metric.bootstrap_index)",
            "other_side": "Grundmenge Fit-Grundmenge mit other_value_source flipped_pass; Einheit Blatt; "
                          "mover = value_eu - 0,5, other = other_value_eu - 0,5 (Sicht des Spielers NICHT am "
                          "Zug), Summe = value_eu + other_value_eu - 1; Fit u(M* aus Sicht des anderen) auf other",
        },
        "counts": {"n_leaves_total": len(recs), "n_leaves_fit_set": int(keep.sum()),
                   "n_source_games": n_games_src,
                   "skip_reasons": dict(sorted(reasons.items()))},
        "not_completed_by_node_kind": skip_by_kind,
        "rounds": per_round,
        "by_depth_class": per_depth,
        "by_node_kind": per_kind,
        "other_side": other_side,
        "laufzeit": {"wanduhr_s": round(time.time() - t0, 1), "cpu_s": round(time.process_time() - c0, 1),
                     "threads": 1, "s_je_partie": None},
    }
    Path(args.out).write_text(json.dumps(out, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"=== geschrieben: {args.out} ({out['laufzeit']['wanduhr_s']} s)", flush=True)
    print("    Tiefenklassen (alle Runden): " + ", ".join(
        f"{k}: n={v['pooled']['n_leaves']} s={v['pooled']['slope']}" for k, v in per_depth.items()), flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
