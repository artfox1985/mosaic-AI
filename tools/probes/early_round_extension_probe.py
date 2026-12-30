# -*- coding: utf-8 -*-
"""Vierfache Suche in Runde 1 und 2: zeigt der Vorsprung nach der normalen Suche an, dass der Aufschlag nichts aendert?

`evaluations/PREREG_adaptive_sims.md` par.7b. Je Stellung zwei normale und zwei vierfache Suchen mit verschiedenem
Zufall, Zugwahl wie in der Erzeugung (hoechster Suchwert der Finalisten). Weichen die Zuege ab, bewertet eine tiefere
Suche die Folgestellungen. Stellungen, Zugregel und Richter kommen aus `selfplay_move_rule_probe.py`.

Aufruf:
    python -X utf8 -u tools/probes/early_round_extension_probe.py --out evaluations/artifacts/early_round_extension.json
        [--per-round 400] [--workers 10] [--seed 20261231]
"""
from __future__ import annotations

import argparse
import collections
import hashlib
import importlib.util
import json
import math
import multiprocessing
import os
import pathlib
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[2]
for _path in (ROOT, ROOT / "engine" / "py", ROOT / "tools", ROOT / "tools" / "probes"):
    if str(_path) not in sys.path:
        sys.path.insert(0, str(_path))

import selfplay_move_rule_probe as base  # noqa: E402
from chip_world_flip_probe import bootstrap  # noqa: E402

FACTOR = 4
STOP_SHARES = (0.3, 0.4, 0.5, 0.6, 0.7, 0.8)
SIGNALS = ("q_lead", "score_lead")
C_VISIT = 50.0  # engine/src/net_mcts/gumbel.rs GUMBEL_C_VISIT, c_scale 1


# ---------------------------------------------------------------- Auswertung (ohne Engine testbar)

def policy_target(trace: dict) -> dict:
    """Nachbildung des Lernziels: softmax(ln(Prior) + (50 + max_N) * Q), unbesuchte Zuege mit dem Mittelwert.

    Der rohe Netzwert der Wurzel fehlt in der Spur und damit im Mittelwert (Gewicht 1 von rund 500 Besuchen).
    """
    last: dict = {}
    for phase in trace["phases"]:
        for c in phase["candidates"]:
            last[(c["description"], round(c["score"] - c["sigma_q"], 6))] = c
    rows, visited = [], []
    for d in trace["top_m_selection"]:
        c = last.get((d["description"], round(d["gumbel_g"] + d["ln_prior"], 6)))
        q = c["q"] if c and c["visits"] else None
        rows.append((f"{d['description']}|{d['ln_prior']:.4f}", d["ln_prior"], q))
        if q is not None:
            visited.append((math.exp(d["ln_prior"]), q, c["visits"]))
    weight = sum(p for p, _, _ in visited)
    mean = sum(p * q for p, q, _ in visited) / weight
    scale = C_VISIT + max(n for _, _, n in visited)
    logits = [lp + scale * (mean if q is None else q) for _, lp, q in rows]
    top = max(logits)
    total = sum(math.exp(x - top) for x in logits)
    out: dict = collections.defaultdict(float)
    for (name, _, _), x in zip(rows, logits):
        out[name] += math.exp(x - top) / total
    return dict(out)


def total_variation(a: dict, b: dict) -> float:
    return 0.5 * sum(abs(a.get(k, 0.0) - b.get(k, 0.0)) for k in set(a) | set(b))


def leads(trace: dict, chosen: dict) -> dict:
    """Vorsprung des gewaehlten Finalisten vor dem anderen: im Suchwert und in ln(Prior) + sigma(Suchwert)."""
    pick = chosen["value"]
    finalists = [c for c in trace["phases"][-1]["candidates"] if not c["eliminated"]]
    others = [c for c in finalists if abs(c["score"] - pick["score"]) > 1e-12 or c["description"] != pick["description"]]
    if not others:
        return {"q_lead": 0.0, "score_lead": 0.0}
    prior = {(d["description"], round(d["gumbel_g"] + d["ln_prior"], 6)): d["ln_prior"] for d in trace["top_m_selection"]}
    arena = [prior[(c["description"], round(c["score"] - c["sigma_q"], 6))] + c["sigma_q"] for c in others]
    return {"q_lead": pick["q"] - max(c["q"] for c in others), "score_lead": pick["ln_prior"] + pick["sigma_q"] - max(arena)}


def stop_report(rows: list[dict], signal: str, threshold: float, seed: int) -> dict:
    """Wer nach der normalen Suche mit `signal` >= `threshold` aufhoert: Anteil, Verlust, gesparte Rechenzeit."""
    pairs = [dict(p, game=r["game"], sims=r["sims"]) for r in rows for p in r["pairs"]]
    stop = [p for p in pairs if p[signal] >= threshold]
    share = sum(p["sims"] for p in stop) / sum(p["sims"] for p in pairs)
    return {"threshold": threshold, "stop_share": len(stop) / len(pairs), "stop_share_by_sims": share,
            "same_move_when_stopped": bootstrap(stop, lambda p: p["same"], seed),
            "loss_per_decision": bootstrap(pairs, lambda p: None if p["gain"] is None else p["gain"] * (p[signal] >= threshold), seed),
            "target_distance_when_stopped": bootstrap(stop, lambda p: p["tv"], seed),
            "saved_if_continued": share * (FACTOR - 1) / FACTOR,
            "saved_if_restarted": share * (FACTOR - 1) / FACTOR - (1 - share) / FACTOR}


def summarize(rows: list[dict], seed: int) -> dict:
    """Schwelle aus der ersten Haelfte der Partien, Bericht nur auf der zweiten."""
    games = sorted({r["game"] for r in rows})
    first = set(games[::2])
    tune, test = [r for r in rows if r["game"] in first], [r for r in rows if r["game"] not in first]
    out: dict = {"positions": len(rows), "games": len(games)}
    for label, subset in [("all", rows)] + [(f"r{n}", [r for r in rows if r["round"] == n]) for n in (1, 2)]:
        pairs = [dict(p, game=r["game"]) for r in subset for p in r["pairs"]]
        out[label] = {"same_normal_quad": bootstrap(pairs, lambda p: p["same"], seed),
                      "gain_quad": bootstrap(pairs, lambda p: p["gain"], seed),
                      "target_distance": bootstrap(pairs, lambda p: p["tv"], seed),
                      "unjudged": sum(p["gain"] is None for p in pairs),
                      "same_quad_quad": bootstrap(subset, lambda r: r["same_quad_quad"], seed),
                      "same_normal_normal": bootstrap(subset, lambda r: r["same_normal_normal"], seed),
                      "target_distance_quad_quad": bootstrap(subset, lambda r: r["tv_quad_quad"], seed)}
    out["gain_quad_test_half"] = bootstrap([dict(p, game=r["game"]) for r in test for p in r["pairs"]], lambda p: p["gain"], seed)
    for signal in SIGNALS:
        values = sorted((p[signal] for r in tune for p in r["pairs"]), reverse=True)
        out[signal] = {f"{s:.1f}": stop_report(test, signal, values[min(len(values) - 1, int(s * len(values)))], seed) for s in STOP_SHARES}
    return out


# ---------------------------------------------------------------- Suchen

def run_position(task: tuple) -> dict:
    index, game, round_no, node_kind, state = task
    started, w = time.process_time(), base._W
    sims = base.generation_sims(w["spec"], round_no, node_kind)
    found = []
    for k, factor in enumerate((1, 1, FACTOR, FACTOR)):
        seed = w["seed"] + 10 * index + k
        trace = json.loads(w["mr"].net_search_state_json_trace(state, base.MODEL, sims * factor, 1.5, seed, base.SPEC, True)).get("gumbel_trace")
        chosen = base.choices(trace)
        if chosen is None:
            return {"row": None, "cpu_s": time.process_time() - started}
        found.append({"pick": chosen["value"], "target": policy_target(trace), **leads(trace, chosen)})
    distinct = {f["pick"]["name"]: f["pick"] for f in found}
    deep = {}
    if len(distinct) > 1:
        for name, c in distinct.items():
            deep[name] = base.deep_value(c["successor_state_json"], c["mover"], w["seed"] + 10 * index + 5)
    names = [f["pick"]["name"] for f in found]
    pairs = []
    for i in (0, 1):
        n, q = found[i], found[i + 2]
        a, b = names[i], names[i + 2]
        gain = 0.0 if a == b else (None if deep[a] is None or deep[b] is None else deep[b] - deep[a])
        pairs.append({"same": float(a == b), "gain": gain, "tv": total_variation(n["target"], q["target"]), **{s: n[s] for s in SIGNALS}})
    row = {"game": game, "round": round_no, "kind": node_kind, "sims": sims, "pairs": pairs,
           "same_normal_normal": float(names[0] == names[1]), "same_quad_quad": float(names[2] == names[3]),
           "tv_quad_quad": total_variation(found[2]["target"], found[3]["target"])}
    return {"row": row, "cpu_s": time.process_time() - started}


def engine_sha256() -> str:
    """Fingerabdruck der Engine im Suchpfad (Paketordner), ohne sie zu laden."""
    folder = pathlib.Path(importlib.util.find_spec("mosaic_rust").origin).parent
    return hashlib.sha256(next(folder.glob("*.pyd")).read_bytes()).hexdigest()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--per-round", type=int, default=400)
    parser.add_argument("--workers", type=int, default=10)
    parser.add_argument("--seed", type=int, default=20261231)
    parser.add_argument("--out", required=True)
    args = parser.parse_args()
    if os.path.exists(args.out):
        raise SystemExit(f"{args.out} liegt schon, nicht ueberschreiben")
    started = time.time()
    tasks = [t for t in base.load_tasks(args.per_round, args.seed) if t[2] in (1, 2)]
    print(f"{len(tasks)} Stellungen geladen, {time.time() - started:.0f} s", flush=True)
    spec = json.loads((ROOT / base.SPEC).read_text(encoding="utf-8"))
    judge_sims = FACTOR * spec["node_kind_net_sims"]["main"]
    rows, cpu = [], 0.0
    config = {"seed": args.seed, "spec": spec, "judge_sims": judge_sims}
    with multiprocessing.get_context("spawn").Pool(args.workers, base.worker_init, (config,)) as pool:
        for i, res in enumerate(pool.imap_unordered(run_position, tasks), 1):
            cpu += res["cpu_s"]
            if res["row"]:
                rows.append(res["row"])
            if i % 20 == 0 or i == len(tasks):
                print(f"Stellung {i}/{len(tasks)}, {time.time() - started:.0f} s", flush=True)
    rows.sort(key=lambda r: (r["round"], r["game"]))
    wall = time.time() - started
    result = {"probe": "early_round_extension_probe", "prereg": "evaluations/PREREG_adaptive_sims.md par.7b",
              "config": {"model": base.MODEL, "spec": base.SPEC, "val_list": base.VAL_LIST, "per_round": args.per_round,
                         "factor": FACTOR, "judge_sims": judge_sims, "seed": args.seed, "engine_sha256": engine_sha256()},
              "skipped": len(tasks) - len(rows), "summary": summarize(rows, args.seed), "rows": rows,
              "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(cpu, 1), "threads": args.workers,
                           "s_je_partie": None, "s_je_stellung": round(wall / max(1, len(tasks)), 3)}}
    with open(args.out, "w", encoding="utf-8", newline="\n") as handle:
        json.dump(result, handle, indent=1, ensure_ascii=False)
    print(json.dumps(result["summary"], indent=1, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
