# -*- coding: utf-8 -*-
"""Vorpruefung zu g4 T4 (PREREG_entity_g4_experiment_plan.md par.7 Nr. 7): trifft das Gewicht der
Zielsicherheit (`engine/py/policy_certainty.py`, Mass `target_entropy`) die Stellungen, an denen zwei
Suchen desselben Netzes sich widersprechen?

Daten: die drei Laeufe der Rauschboden-Sonde (`tools/probes/g3_target_noise_floor.py`, dieselbe
Zuordnung und Grundmenge, von dort importiert). Je Stellung:

* c = 1 - H(Ziel Schueler) / ln(n_legal), n_legal = Zahl der `valid_actions` (Formel der Bauform);
* Rauschen (a) Zug Schueler != Lehrerzug N, (b) KL(Ziel Schueler || Ziel Lehrer N) in nats.

Berichtet: Spearman gepoolt und je Runde, (a) und (b) je Fuenftel von c, und das gewichtete Mittel
unter dem Gewicht der Bauform (raw = (c / Mittel c) ** alpha, Kappung [0,25; 4,0], Mittel 1) gegen
das ungewichtete. Das Gewicht wird hier ueber die ganze Grundmenge normiert, im Training je Batch.

Aufruf:
  python -X utf8 -u tools/probes/policy_certainty_noise_precheck.py --student g2-b90s1-smoke1pass \\
      --low g2-b90s1-sims-tN --high g2-b90s1-sims-t2N \\
      --out evaluations/artifacts/policy_certainty_noise_precheck.json
"""
from __future__ import annotations

import argparse
import json
import math
import sys
import time
from collections import defaultdict
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
from g3_target_noise_floor import akey, kl, load_run, policy_map  # noqa: E402

CLAMP_LOW, CLAMP_HIGH = 0.25, 4.0  # wie engine/py/policy_certainty.py
ALPHAS = (0.5, 1.0, 2.0)


def certainty(p: dict, n_legal: int) -> float:
    if n_legal <= 1:
        return 1.0
    h = -sum(v * math.log(v) for v in p.values() if v > 0.0)
    return 1.0 - h / math.log(n_legal)


def weights(c: np.ndarray, alpha: float) -> np.ndarray:
    raw = np.clip((c / c.mean()) ** alpha, CLAMP_LOW, CLAMP_HIGH)
    return raw / raw.mean()


def rank(x: np.ndarray) -> np.ndarray:
    order = np.argsort(x, kind="mergesort")
    r = np.empty(len(x))
    r[order] = np.arange(len(x))
    # Mittelrang fuer Bindungen
    xs = x[order]
    i = 0
    while i < len(xs):
        j = i
        while j + 1 < len(xs) and xs[j + 1] == xs[i]:
            j += 1
        r[order[i:j + 1]] = (i + j) / 2.0
        i = j + 1
    return r


def spearman(x: np.ndarray, y: np.ndarray) -> float:
    rx, ry = rank(x), rank(y)
    if rx.std() == 0 or ry.std() == 0:
        return float("nan")
    return float(np.corrcoef(rx, ry)[0, 1])


def summarize(c, move, klv) -> dict:
    out = {"n": int(len(c)), "c_mean": float(c.mean()),
           "move_mismatch": float(move.mean()), "kl": float(klv.mean()),
           "spearman_c_move": spearman(c, move), "spearman_c_kl": spearman(c, klv)}
    edges = np.quantile(c, [0.2, 0.4, 0.6, 0.8])
    q = np.searchsorted(edges, c, side="right")
    out["quintiles_low_to_high_c"] = [
        {"n": int((q == k).sum()), "c_mean": float(c[q == k].mean()),
         "move_mismatch": float(move[q == k].mean()), "kl": float(klv[q == k].mean())}
        for k in range(5) if (q == k).any()]
    out["weighted"] = {}
    for a in ALPHAS:
        w = weights(c, a)
        wm, wk = float((w * move).mean()), float((w * klv).mean())
        out["weighted"][str(a)] = {
            "move_mismatch": wm, "kl": wk,
            "move_rel_change": wm / out["move_mismatch"] - 1.0 if out["move_mismatch"] else None,
            "kl_rel_change": wk / out["kl"] - 1.0 if out["kl"] else None,
            "share_clamped": float(((w * 0 + np.clip((c / c.mean()) ** a, CLAMP_LOW, CLAMP_HIGH))
                                    != (c / c.mean()) ** a).mean())}
    return out


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--student", required=True)
    ap.add_argument("--low", required=True)
    ap.add_argument("--high", required=True)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    t0, c0 = time.monotonic(), time.process_time()
    S, L, H = load_run(args.student), load_run(args.low), load_run(args.high)
    cells = defaultdict(lambda: {"c": [], "move": [], "kl": []})
    n_dev = n_skip = 0
    for key, (_fname, lr) in L.items():
        if key not in S or key not in H:
            n_skip += 1
            continue
        sr, hr = S[key][1], H[key][1]
        if not (sr["state"] == lr["state"] == hr["state"]):
            raise SystemExit(f"ABBRUCH: Zustand verschieden bei {key}")
        if lr.get("label_source") != "teacher" or hr.get("label_source") != "teacher":
            continue
        n_legal = len(lr.get("valid_actions") or [])
        if n_legal <= 1:
            continue
        if (lr.get("deviation") or {}).get("rel") == 0:
            n_dev += 1
            continue
        sp, lp = policy_map(sr), policy_map(lr)
        row = (certainty(sp, n_legal),
               float(akey(lr["played_action"]) != akey(lr["teacher_action"])), kl(sp, lp))
        for cell in (f"R{lr['state'].get('round')}", "all"):
            for name, v in zip(("c", "move", "kl"), row):
                cells[cell][name].append(v)
    res = {}
    for cell, d in sorted(cells.items()):
        res[cell] = summarize(np.array(d["c"]), np.array(d["move"]), np.array(d["kl"]))
        r = res[cell]
        print(cell, "n", r["n"], "c", round(r["c_mean"], 3), "Zug", round(r["move_mismatch"], 4),
              "rho(c,Zug)", round(r["spearman_c_move"], 3), "rho(c,KL)", round(r["spearman_c_kl"], 3),
              "alpha1 Zug rel", round(r["weighted"]["1.0"]["move_rel_change"], 4),
              "KL rel", round(r["weighted"]["1.0"]["kl_rel_change"], 4), flush=True)
    wall, cpu = time.monotonic() - t0, time.process_time() - c0
    art = {
        "tool": "tools/probes/policy_certainty_noise_precheck.py",
        "prereg": "PREREG_entity_g4_experiment_plan.md par.7 Nr. 7",
        "args": vars(args),
        "grundmenge": "wie g3_target_noise_floor: Drafting-Records mit Suche, Lehrer-Label in N und 2N, mehr als "
                      "eine legale Aktion, nicht die Weg-C-Abweichstelle; Zustand in allen drei Laeufen gleich",
        "einheit": "je Stellung: c in [0, 1], move_mismatch Anteil, kl nats; rel_change = gewichtet / "
                   "ungewichtet - 1",
        "n_excluded_deviation_site": n_dev, "n_unmatched": n_skip, "alphas": list(ALPHAS),
        "clamp": [CLAMP_LOW, CLAMP_HIGH], "results": res,
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(cpu, 1), "threads": 1, "s_je_partie": None,
                     "hinweis": "GEBREMST, lief neben dem Training g3-b31"},
    }
    Path(args.out).write_text(json.dumps(art, indent=1, ensure_ascii=False), encoding="utf-8")
    print("->", args.out)
    return 0


if __name__ == "__main__":
    sys.exit(main())
