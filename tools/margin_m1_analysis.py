# -*- coding: utf-8 -*-
"""tools/margin_m1_analysis.py -- Auswertung von Ast M, Stufe M1
(evaluations/PREREG_entity_search_generations.md par.4j "M1-Regel", Ergebnis par.10.22).

Liest EIN Artefakt von `tools/checkpoint_val_eval.py` (alle Checkpoints auf demselben
Tessa-Val-Satz, Block `per_file` mit den Spalten `rb_<runde>_*`) und optional das
Verzeichnis von `--dump-predictions` (Kalibrierung).

Gruppen (Checkpoint-Namen):
  * Arme: `alphazero_entity-margin<rest|end>-s<SEED>_ep<EPOCHE>.pth`, Seeds gepoolt;
  * Referenz g1: `--reference-g1` (Default `alphazero_entity-g1k_brierbest.pth`), ein
    Checkpoint, gilt fuer beide Epochen;
  * Vergleich Arm A aus par.4e: `alphazero_entity-lamA-s<SEED>_ep<EPOCHE>.pth`, Seeds gepoolt,
    gleiche Epoche (nicht Teil der Regel).

Brier je Runde = Summe der Quadratfehler / Summe der Zeilen (Grundmenge Zeilen mit
wdl_outcome >= 0 und value_weights > 0, Einheit mittlerer quadratischer Fehler je
Zustand, gegen den reinen Ausgang). Differenz Arm minus Referenz, Perzentil-Bootstrap
mit der Val-DATEI als Block (dieselben Ziehungen fuer alle Vergleiche).

Kalibrierung (aus den Dumps, Grundmenge wie oben): Platt-Anpassung
P(Sieg) = sigmoid(a * logit(p) + b) per Maximum-Likelihood (a = 1, b = 0 = kalibriert),
Zuverlaessigkeit in 10 gleich breiten Klassen von p (n, mittleres p, Siegquote), ECE.

Aufruf:
    python -X utf8 tools/margin_m1_analysis.py \\
        --artifact evaluations/artifacts/entity_margin_m1_eval.json \\
        --dumps evaluations/artifacts/entity_margin_m1_preds \\
        --out evaluations/artifacts/entity_margin_m1_analysis.json
"""
import argparse
import json
import re
import time
from datetime import datetime
from pathlib import Path

import numpy as np

ROUNDS = ["R1", "R2", "R3", "R4", "R5"]
RULE_BETTER_ROUNDS = ["R3", "R4", "R5"]
# M1b (mixflat, mixE) und M1c (sub4, sub16) sind weitere Arme derselben Form; sie werden zusaetzlich
# gegen den M1-Rest-Arm derselben Epoche verglichen (par.4j, M1b-/M1c-Regel).
ARM_RE = re.compile(r"alphazero_entity-margin(rest|end|mixflat|mixE|sub4|sub16|mixsub4|mixqr|selfregheads|selfregrounds|rblocksleaf|rblocksfeed|vw005|vw01|vw05|vw10|lam03|lam07)-s(\d+)_ep(\d+)\.pth$")
A_RE = re.compile(r"alphazero_entity-lamA-s(\d+)_ep(\d+)\.pth$")


def ci95(d):
    d = d[np.isfinite(d)]
    return [float(np.percentile(d, 2.5)), float(np.percentile(d, 97.5))] if d.size else None


def platt_fit(p, y, iters=50):
    """(a, b) per Newton auf der logistischen Log-Likelihood mit x = logit(p)."""
    p = np.clip(p, 1e-6, 1 - 1e-6)
    x = np.log(p / (1 - p))
    a, b = 1.0, 0.0
    for _ in range(iters):
        z = np.clip(a * x + b, -30, 30)
        q = 1.0 / (1.0 + np.exp(-z))
        g = np.array([np.sum((y - q) * x), np.sum(y - q)])
        w = q * (1 - q)
        h = np.array([[np.sum(w * x * x), np.sum(w * x)], [np.sum(w * x), np.sum(w)]])
        step = np.linalg.solve(h, g)
        a, b = a + step[0], b + step[1]
        if np.max(np.abs(step)) < 1e-9:
            break
    return float(a), float(b)


def reliability(p, y, bins=10):
    edges = np.linspace(0, 1, bins + 1)
    k = np.clip(np.digitize(p, edges[1:-1]), 0, bins - 1)
    rows, ece = [], 0.0
    for i in range(bins):
        s = k == i
        n = int(s.sum())
        if n == 0:
            rows.append({"class": i, "n": 0})
            continue
        mp, my = float(p[s].mean()), float(y[s].mean())
        ece += n * abs(mp - my)
        rows.append({"class": i, "n": n, "mean_p": mp, "win_rate": my})
    return rows, float(ece / max(1, len(p)))


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--artifact", required=True)
    ap.add_argument("--dumps", default=None)
    ap.add_argument("--out", required=True)
    ap.add_argument("--reference-g1", default="alphazero_entity-g1k_brierbest.pth")
    ap.add_argument("--draws", type=int, default=1000)
    ap.add_argument("--seed", type=int, default=20261201)
    args = ap.parse_args()
    t0, c0 = time.time(), time.process_time()

    art = json.load(open(args.artifact, encoding="utf-8"))
    fields = art["per_file_fields"]
    groups, stems = {}, {}
    g1 = None
    for e in art["checkpoints"]:
        path = e["path"].replace("\\", "/")
        m, ma = ARM_RE.search(path), A_RE.search(path)
        if m:
            key = (m.group(1), int(m.group(3)))
        elif ma:
            key = ("A", int(ma.group(2)))
        elif path.endswith(args.reference_g1):
            g1 = e["per_file"]
            stems["g1"] = [Path(path).stem]
            continue
        else:
            continue
        groups.setdefault(key, []).append(e["per_file"])
        stems.setdefault(key, []).append(Path(path).stem)
    if g1 is None:
        raise SystemExit(f"ABBRUCH: Referenz {args.reference_g1} fehlt im Artefakt")
    names = sorted(g1.keys())
    rng = np.random.default_rng(args.seed)
    idx = rng.integers(0, len(names), size=(args.draws, len(names)))

    def sums(pfs, rs):
        i_n, i_sq = fields.index(f"rb_{rs}_n"), fields.index(f"rb_{rs}_sq_net")
        n, sq = np.zeros(len(names)), np.zeros(len(names))
        for pf in pfs:
            n += np.array([pf[x][i_n] for x in names])
            sq += np.array([pf[x][i_sq] for x in names])
        return n, sq

    def compare(pfs_x, pfs_r, rs):
        n_x, sq_x = sums(pfs_x, rs)
        n_r, sq_r = sums(pfs_r, rs)
        d = (sq_x[idx].sum(1) / n_x[idx].sum(1)) - (sq_r[idx].sum(1) / n_r[idx].sum(1))
        ci = ci95(d)
        return {"diff": float(sq_x.sum() / n_x.sum() - sq_r.sum() / n_r.sum()), "ci95": ci,
                "sig_better": bool(ci and ci[1] < 0), "sig_worse": bool(ci and ci[0] > 0)}

    table = {}
    for (arm, ep), pfs in sorted(groups.items()):
        row = {"checkpoints": sorted(stems[(arm, ep)]), "rounds": {}}
        for rs in ROUNDS:
            n_x, sq_x = sums(pfs, rs)
            r = {"n_rows_pooled": int(n_x.sum()), "brier": float(sq_x.sum() / n_x.sum()),
                 "vs_g1": compare(pfs, [g1], rs)}
            if arm != "A" and ("A", ep) in groups:
                r["vs_A_same_epoch"] = compare(pfs, groups[("A", ep)], rs)
            if arm not in ("A", "rest", "end") and ("rest", ep) in groups:
                r["vs_rest_same_epoch"] = compare(pfs, groups[("rest", ep)], rs)
            row["rounds"][rs] = r
        table.setdefault(f"ep{ep}", {})[arm] = row
    g1_row = {}
    for rs in ROUNDS:
        n_g, sq_g = sums([g1], rs)
        g1_row[rs] = {"n_rows": int(n_g.sum()), "brier": float(sq_g.sum() / n_g.sum())}

    # M1-Regel (par.4j), je Epoche fuer den Rest-Arm gegen g1
    verdict_eps = {}
    for ep_key, arms in table.items():
        if "rest" not in arms:
            continue
        rr = arms["rest"]["rounds"]
        any_worse = any(rr[r]["vs_g1"]["sig_worse"] for r in ROUNDS)
        better = any(rr[r]["vs_g1"]["sig_better"] for r in RULE_BETTER_ROUNDS)
        none_sig = not any(rr[r]["vs_g1"]["sig_worse"] or rr[r]["vs_g1"]["sig_better"]
                           for r in ROUNDS)
        verdict_eps[ep_key] = {"any_round_worse": any_worse, "better_in_R3_5": better,
                               "all_indistinguishable": none_sig,
                               "passes": (not any_worse) and (better or none_sig)}
    # M1-Regel fuer JEDEN Arm gegen g1, und die M1b-/M1c-Vergleichsregel gegen den Rest-Arm
    # derselben Epoche: keine Runde signifikant schlechter, mindestens eine signifikant besser.
    rule_all_arms = {}
    for ep_key, arms in table.items():
        for arm, row in arms.items():
            rr = row["rounds"]
            worse = any(rr[r]["vs_g1"]["sig_worse"] for r in ROUNDS)
            better = any(rr[r]["vs_g1"]["sig_better"] for r in RULE_BETTER_ROUNDS)
            none_sig = not any(rr[r]["vs_g1"]["sig_worse"] or rr[r]["vs_g1"]["sig_better"]
                               for r in ROUNDS)
            e = {"m1_rule_vs_g1": (not worse) and (better or none_sig)}
            if all("vs_rest_same_epoch" in rr[r] for r in ROUNDS):
                w2 = [r for r in ROUNDS if rr[r]["vs_rest_same_epoch"]["sig_worse"]]
                b2 = [r for r in ROUNDS if rr[r]["vs_rest_same_epoch"]["sig_better"]]
                e.update({"vs_rest_worse_rounds": w2, "vs_rest_better_rounds": b2,
                          "vs_rest_rule": (not w2) and bool(b2)})
            rule_all_arms[f"{arm}_{ep_key}"] = e
    passed = [k for k, v in verdict_eps.items() if v["passes"]]
    if not verdict_eps:
        verdict = "keine Rest-Checkpoints"
    elif not passed:
        verdict = "nicht bestanden"
    elif any(verdict_eps[k]["better_in_R3_5"] for k in passed):
        verdict = "bestanden (besser in R3-R5)"
    else:
        verdict = "bestanden (nicht unterscheidbar, M3 entscheidet)"

    calib = None
    if args.dumps:
        calib = {}
        dump_groups = dict(stems)
        for key, sts in sorted(dump_groups.items(), key=lambda kv: str(kv[0])):
            ps, ys, rs_ = [], [], []
            for st in sts:
                f = Path(args.dumps) / f"{st}.npz"
                if not f.exists():
                    raise SystemExit(f"ABBRUCH: Dump fehlt: {f}")
                z = np.load(f)
                m = z["mask_vw"] > 0
                ps.append(z["p_win"][m].astype(np.float64))
                ys.append(z["outcome"][m].astype(np.float64))
                rs_.append(z["round"][m].astype(int))
            p, y, rr = np.concatenate(ps), np.concatenate(ys), np.concatenate(rs_)
            a, b = platt_fit(p, y)
            rel, ece = reliability(p, y)
            per_round = {}
            for r in range(1, 6):
                s = rr == r
                if s.any():
                    ar, br = platt_fit(p[s], y[s])
                    per_round[f"R{r}"] = {"n": int(s.sum()), "platt_a": ar, "platt_b": br}
            label = key if isinstance(key, str) else f"{key[0]}_ep{key[1]}"
            calib[label] = {"checkpoints": sts, "n": int(p.size), "platt_a": a, "platt_b": b,
                            "ece": ece, "reliability": rel, "per_round_platt": per_round}

    wall = time.time() - t0
    out = {"tool": "tools/margin_m1_analysis.py",
           "prereg": "PREREG_entity_search_generations.md par.4j (M1-Regel), par.10.22",
           "created": datetime.now().isoformat(timespec="seconds"),
           "artifact": args.artifact.replace("\\", "/"), "val_files": len(names),
           "definitions": {
               "brier": "Wert `value` (Margin-Arme: V_P) gegen den reinen Ausgang wdl_outcome, "
                        "Grundmenge Zeilen mit wdl_outcome>=0 und value_weights>0 der Runde, "
                        "Seeds gepoolt (Summe Quadratfehler / Summe Zeilen); Einheit mittlerer "
                        "quadratischer Fehler je Zustand",
               "diff": "Arm minus Referenz (negativ = Arm besser)",
               "ci95": "Perzentil-Bootstrap 2.5/97.5, Block = Val-Datei, dieselben Ziehungen fuer "
                       "alle Vergleiche",
               "m1_rule": "je Epoche Rest-Arm gegen g1: keine Runde R1-R5 mit CI ganz ueber 0 und "
                          "(mindestens eine von R3-R5 mit CI ganz unter 0 ODER alle CIs mit 0); "
                          "bestanden, wenn in mindestens einer Epoche erfuellt",
               "platt": "P = sigmoid(a logit(p) + b), ML; a=1, b=0 kalibriert; a<1 ueberkonfident",
               "reliability": "10 gleich breite Klassen von p; ECE = Summe n|mean_p - win_rate| / N"},
           "bootstrap": {"draws": args.draws, "seed": args.seed, "unit": "file"},
           "g1": g1_row, "table": table, "m1_rule_per_epoch": verdict_eps, "m1_verdict": verdict,
           "rule_all_arms": rule_all_arms,
           "calibration": calib,
           "laufzeit": {"wanduhr_s": round(wall, 2), "cpu_s": round(time.process_time() - c0, 2),
                        "threads": 1, "s_je_partie": None,
                        "einheit": "Nachrechnung auf Artefakt-Summen und Dumps"}}
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")

    print("g1: " + " | ".join(f"{rs} {g1_row[rs]['brier']:.5f}" for rs in ROUNDS), flush=True)
    for ep_key, arms in table.items():
        print(f"== {ep_key}", flush=True)
        for arm, row in arms.items():
            cells = []
            for rs in ROUNDS:
                r = row["rounds"][rs]
                c = r["vs_g1"]
                cells.append(f"{rs} {r['brier']:.5f} ({c['diff']:+.5f} [{c['ci95'][0]:+.5f},"
                             f"{c['ci95'][1]:+.5f}])")
            print(f"   {arm}: " + " | ".join(cells), flush=True)
    for ep_key, arms in table.items():
        for arm, row in arms.items():
            if "vs_rest_same_epoch" not in row["rounds"]["R1"]:
                continue
            cells = []
            for rs in ROUNDS:
                c = row["rounds"][rs]["vs_rest_same_epoch"]
                cells.append(f"{rs} {c['diff']:+.5f} [{c['ci95'][0]:+.5f},{c['ci95'][1]:+.5f}]")
            print(f"   {arm} {ep_key} vs rest: " + " | ".join(cells), flush=True)
    print(f"Regel je Arm: {rule_all_arms}", flush=True)
    print(f"M1-Regel je Epoche: {verdict_eps}", flush=True)
    print(f"M1-Verdikt: {verdict}", flush=True)
    if calib:
        for k, v in calib.items():
            print(f"   Kalibrierung {k}: a {v['platt_a']:.3f} b {v['platt_b']:+.3f} ECE {v['ece']:.4f}",
                  flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
