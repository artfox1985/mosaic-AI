# -*- coding: utf-8 -*-
"""Rauschboden der Suchziele (PREREG_entity_g3_window.md par.13.4, Sims-Messung Teil a / c).

Drei Laeufe mit GLEICHEN Seeds und gleichem Zugverlauf: Schueler allein (Smoke-Arm B), Schueler mit Lehrer @N
und mit Lehrer @2N (DAgger-Pfad). Je Drafting-Stellung mit mehr als einer legalen Aktion und ohne Weg-C-
Abweichung an dieser Stelle (`deviation.rel` != 0):

* Zugboden K8a: Anteil gespielter Zug des Schuelers != Lehrerzug @N (gleiches Netz, gleiche Spec, gleiche Sims,
  nur anderer Such-Seed), gegen Anteil Lehrerzug @N != Lehrerzug @2N.
* Zielboden: KL(Suchpolicy Schueler || Suchpolicy Lehrer @N) und KL(Lehrer @N || Lehrer @2N), in nats, je
  Aktions-Schluessel geglaettet (eps 1e-6 wie net_search_divergence).

Zuordnung der Stellungen: Partie-Schluessel `_c<chunk>_g<idx>` der game_id und Rang des Drafting-Records in der
Partie; zusaetzlich muss der Zustand gleich sein (sonst Abbruch). CI: Datei-Bootstrap (1000 Ziehungen, Seed
20261201, Block = Datei des Lehrerlaufs N).

Grundmenge, n, Einheit stehen im Artefakt. Aufruf:
  python -X utf8 -u tools/probes/g3_target_noise_floor.py --student g2-b90s1-smoke1pass \\
      --low g2-b90s1-sims-tN --high g2-b90s1-sims-t2N --out evaluations/artifacts/g3_target_noise_floor.json
"""
from __future__ import annotations

import argparse
import glob
import json
import math
import re
import sys
import time
from collections import defaultdict
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "engine" / "py"))
from corpus_io import load_records  # noqa: E402

EPS = 1e-6


def akey(a) -> str:
    return json.dumps(a, sort_keys=True, ensure_ascii=False)


def game_key(gid: str) -> str:
    m = re.search(r"_c(\d+)_g(\d+)$", gid)
    if not m:
        raise SystemExit(f"ABBRUCH: game_id ohne _c<chunk>_g<idx>: {gid}")
    return f"c{m.group(1)}_g{m.group(2)}"


def load_run(version: str):
    files = sorted(glob.glob(str(ROOT / "data" / f"selfplay_{version}_*.pkl")))
    if not files:
        raise SystemExit(f"ABBRUCH: keine Dateien fuer {version}")
    out = {}
    for fi, f in enumerate(files):
        rank = defaultdict(int)
        for rec in load_records(f):
            if rec.get("policy") is None or rec.get("root_q") is None:
                continue
            gk = game_key(rec["game_id"])
            key = (gk, rank[gk])
            rank[gk] += 1
            out[key] = (Path(f).name, rec)
        print(f"  [{version}] {fi + 1}/{len(files)} {Path(f).name}", flush=True)
    return out


def policy_map(rec) -> dict:
    return {akey(e["action"]): float(e["prob"]) for e in rec["policy"]}


def kl(p: dict, q: dict) -> float:
    keys = set(p) | set(q)
    k = len(keys)
    tot = 0.0
    for a in keys:
        pa = (p.get(a, 0.0) + EPS) / (1 + EPS * k)
        qa = (q.get(a, 0.0) + EPS) / (1 + EPS * k)
        tot += pa * math.log(pa / qa)
    return tot


def boot(vals_by_file: dict, draws=1000, seed=20261201):
    files = sorted(vals_by_file)
    rng = np.random.default_rng(seed)
    sums = np.array([np.sum(vals_by_file[f]) for f in files])
    cnts = np.array([len(vals_by_file[f]) for f in files])
    est = []
    for _ in range(draws):
        idx = rng.integers(0, len(files), len(files))
        c = cnts[idx].sum()
        if c:
            est.append(sums[idx].sum() / c)
    return [float(np.percentile(est, 2.5)), float(np.percentile(est, 97.5))]


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--student", required=True)
    ap.add_argument("--low", required=True)
    ap.add_argument("--high", required=True)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    t0, c0 = time.monotonic(), time.process_time()
    S, L, H = load_run(args.student), load_run(args.low), load_run(args.high)
    cells = defaultdict(lambda: defaultdict(lambda: defaultdict(list)))
    n_dev = n_skip = 0
    for key, (fname, lr) in L.items():
        if key not in S or key not in H:
            n_skip += 1
            continue
        sr, hr = S[key][1], H[key][1]
        if not (sr["state"] == lr["state"] == hr["state"]):
            raise SystemExit(f"ABBRUCH: Zustand verschieden bei {key}")
        if lr.get("label_source") != "teacher" or hr.get("label_source") != "teacher":
            continue
        if len(lr.get("valid_actions") or []) <= 1:
            continue
        if (lr.get("deviation") or {}).get("rel") == 0:
            n_dev += 1
            continue
        rd = f"R{lr['state'].get('round')}"
        sp, lp, hp = policy_map(sr), policy_map(lr), policy_map(hr)
        for cell in (rd, "all"):
            c = cells[cell]
            c["move_student_vs_N"][fname].append(float(akey(lr["played_action"]) != akey(lr["teacher_action"])))
            c["move_N_vs_2N"][fname].append(float(akey(lr["teacher_action"]) != akey(hr["teacher_action"])))
            c["kl_student_vs_N"][fname].append(kl(sp, lp))
            c["kl_N_vs_2N"][fname].append(kl(lp, hp))
    res = {}
    for cell, ms in sorted(cells.items()):
        res[cell] = {}
        for m, byf in ms.items():
            v = [x for f in byf.values() for x in f]
            res[cell][m] = {"n": len(v), "mean": float(np.mean(v)), "ci95": boot(byf)}
        print(cell, {m: round(res[cell][m]["mean"], 4) for m in res[cell]}, "n", res[cell]["kl_N_vs_2N"]["n"], flush=True)
    wall, cpu = time.monotonic() - t0, time.process_time() - c0
    art = {
        "tool": "tools/probes/g3_target_noise_floor.py", "prereg": "PREREG_entity_g3_window.md par.13.4",
        "args": vars(args),
        "grundmenge": "Drafting-Records mit Suche, Lehrer-Label in N und 2N, mehr als eine legale Aktion, nicht die "
                      "Weg-C-Abweichstelle (deviation.rel != 0); Zustand in allen drei Laeufen gleich",
        "einheit": "Anteil je Stellung (move_*) bzw. nats je Stellung (kl_*)",
        "n_excluded_deviation_site": n_dev, "n_unmatched": n_skip, "results": res,
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(cpu, 1), "threads": 1, "s_je_partie": None},
    }
    Path(args.out).write_text(json.dumps(art, indent=1, ensure_ascii=False), encoding="utf-8")
    print("->", args.out)
    return 0


if __name__ == "__main__":
    sys.exit(main())
