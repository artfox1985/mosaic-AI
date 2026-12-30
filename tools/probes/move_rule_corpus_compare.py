# -*- coding: utf-8 -*-
"""Vergleicht zwei Saetze Self-Play-Partien, die sich nur in der Zugwahl unterscheiden (PREREG_selfplay_move_rule.md par.8).

Einheit: Partie-Seite (Kennzahlen) bzw. Partie (Vielfalt). Differenz B minus A mit 95-Prozent-Intervall aus einem Bootstrap ueber
ganze Dateien (je 10 Partien). Der Anteil verschiedener Bretter haengt von der Partienzahl ab; beide Saetze muessen darum gleich gross
sein, und sein Intervall kommt aus halben Stichproben OHNE Zuruecklegen (Mehrfachziehung erzeugte kuenstliche Doppelte).

    python -X utf8 -u tools/probes/move_rule_corpus_compare.py --a data/probe_move_rule/value --b data/probe_move_rule/gumbel --out <json>
"""
from __future__ import annotations

import argparse
import json
import random
import sys
import time
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
for _p in (ROOT, ROOT / "engine" / "py", ROOT / "tools", ROOT / "tools" / "probes"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

from corpus_diversity_watch import flatten, game_stats, summarize  # noqa: E402
from corpus_io import load_records  # noqa: E402
from runtime_block import laufzeit_block  # noqa: E402


def side_metrics(recs: list[dict]) -> list[dict]:
    """Die sechs Standard-Kennzahlen je Seite, aus dem letzten Record der Partie."""
    last = recs[-1]
    state = last["state"]
    floor = defaultdict(int)
    for r in recs:
        for side, p in enumerate(r["state"]["players"]):
            key = (side, r["state"]["round"])
            floor[key] = max(floor[key], len(p.get("floor") or []))
    out = []
    for side, p in enumerate(state["players"]):
        geo = p["score_geo"]
        rows, cols = geo["row_fill"], geo["col_fill"]
        m = {"rows_full": sum(x >= 6 for x in rows), "row_fill": sum(rows) / 6,
             "columns_full": sum(x >= 6 for x in cols), "columns_ge4": sum(x >= 4 for x in cols),
             "columns_ge3": sum(x >= 3 for x in cols), "column_max": max(cols),
             "floor_tiles": sum(v for (s, _r), v in floor.items() if s == side),
             "points": last["scores"][side], "abs_margin": abs(last["scores"][0] - last["scores"][1])}
        for i in state["scoring_tile_ids"]:
            m[f"plate_k{i}"] = p["scoring_tile_points"][i]
        out.append(m)
    return out


def load_arm(folder: Path) -> list[dict]:
    files = []
    for path in sorted(folder.glob("selfplay_*.pkl")):
        games = defaultdict(list)
        for r in load_records(str(path)):
            games[(r["game_id"], r["game_seed"])].append(r)
        games = [g for g in games.values() if g[-1].get("winner") is not None]
        files.append({"sides": [s for g in games for s in side_metrics(g)], "stats": [game_stats(g) for g in games]})
    print(f"{folder}: {len(files)} Dateien, {sum(len(f['stats']) for f in files)} Partien", flush=True)
    return files


def side_means(files: list[dict]) -> dict:
    total, count = defaultdict(float), defaultdict(int)
    for f in files:
        for s in f["sides"]:
            for k, v in s.items():
                total[k] += v
                count[k] += 1
    return {k: total[k] / count[k] for k in total}


def diversity(files: list[dict]) -> dict:
    return flatten(summarize([f["stats"] for f in files]))


def interval(draws: list[float], centre: float, scale: float = 1.0) -> list[float]:
    """Normal-Intervall um den Schaetzer, Streuung aus den Ziehungen."""
    mean = sum(draws) / len(draws)
    sd = (sum((x - mean) ** 2 for x in draws) / (len(draws) - 1)) ** 0.5 * scale
    return [centre - 1.96 * sd, centre + 1.96 * sd]


def compare(a: list[dict], b: list[dict], measure, resample, draws: int, scale: float = 1.0) -> dict:
    ma, mb = measure(a), measure(b)
    rng = random.Random(20261230)
    samples = defaultdict(list)
    for _ in range(draws):
        xa, xb = measure(resample(rng, a)), measure(resample(rng, b))
        for k in ma.keys() & mb.keys() & xa.keys() & xb.keys():
            samples[k].append(xb[k] - xa[k])
    return {k: {"a": ma[k], "b": mb[k], "diff": mb[k] - ma[k], "ci95": interval(samples[k], mb[k] - ma[k], scale)}
            for k in sorted(samples)}


def with_replacement(rng, files):
    return [rng.choice(files) for _ in files]


def half(rng, files):
    return rng.sample(files, len(files) // 2)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--a", required=True, type=Path)
    parser.add_argument("--b", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    if args.out.exists():
        raise SystemExit(f"liegt schon: {args.out}")
    t0, c0 = time.monotonic(), time.process_time()
    a, b = load_arm(args.a), load_arm(args.b)
    if len(a) != len(b) or len(a) < 4:
        raise SystemExit(f"ABBRUCH: {len(a)} gegen {len(b)} Dateien, beide Saetze muessen gleich gross sein (ab 4)")
    # Ziehen ohne Zuruecklegen der halben Menge hat dieselbe Streuung wie der volle Schaetzer (Faktor 1).
    result = {"prereg": "evaluations/PREREG_selfplay_move_rule.md par.8", "a": args.a.as_posix(), "b": args.b.as_posix(),
              "games": [sum(len(f["stats"]) for f in x) for x in (a, b)],
              "sides": compare(a, b, side_means, with_replacement, 1000),
              "diversity": compare(a, b, diversity, half, 200),
              "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=1)}
    for part in ("sides", "diversity"):
        for k, v in result[part].items():
            print(f"{part:9} {k:16} A {v['a']:8.3f}  B {v['b']:8.3f}  Diff {v['diff']:+7.3f} "
                  f"[{v['ci95'][0]:+.3f}; {v['ci95'][1]:+.3f}]", flush=True)
    args.out.write_text(json.dumps(result, indent=1, ensure_ascii=False), encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
