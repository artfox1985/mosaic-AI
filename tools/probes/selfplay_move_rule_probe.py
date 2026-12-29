# -*- coding: utf-8 -*-
"""Zugwahl im Self-Play: wie oft waehlen drei Regeln nach DERSELBEN Suche verschiedene Zuege, und welcher ist besser?

`evaluations/PREREG_selfplay_move_rule.md`. Regeln unter den zwei Finalisten des Halbierens:

- `value`:    hoechster Suchwert (Bestand der Erzeugung, `tau_tiebreak_q` 2)
- `arena`:    ln(Prior) + sigma(Suchwert) (Arena und GUI)
- `original`: Gumbel-Zufall + ln(Prior) + sigma(Suchwert) (Gumbel AlphaZero)

Je Stellung zwei Suchen mit verschiedenem Zufall. Sind sich die Regeln uneinig, bewertet eine tiefere Suche die
Folgestellung jedes gewaehlten Zugs. Braucht `net_search_state_json_trace(..., root_noise=True)` im Wheel.

Aufruf:
    python -X utf8 -u tools/probes/selfplay_move_rule_probe.py --out evaluations/artifacts/selfplay_move_rule.json
        [--per-round 400] [--judge-factor 4] [--workers 6] [--seed 20261230]
"""
from __future__ import annotations

import argparse
import collections
import importlib.metadata
import json
import multiprocessing
import os
import pathlib
import random
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[2]
for _path in (ROOT, ROOT / "engine" / "py", ROOT / "tools", ROOT / "tools" / "probes"):
    if str(_path) not in sys.path:
        sys.path.insert(0, str(_path))

from chip_world_flip_probe import bootstrap  # noqa: E402

VAL_LIST = "data/window_entity_g4_val.txt"
MODEL = "models/alphazero_g4-b20s2_moments_leafeu.onnx"
SPEC = "models/g5_generation.spec.json"
RULES = ("value", "arena", "original")
CHALLENGERS = ("arena", "original")
_W: dict = {}


# ---------------------------------------------------------------- Regeln und Auswertung (ohne Engine testbar)

def choices(trace: dict) -> dict | None:
    """Je Regel der gewaehlte Finalist der letzten Halbierung; None ohne Halbierung.

    Zuege, die sich nur in der Mondreihenfolge unterscheiden, tragen denselben Namen. Die Zuordnung zwischen Auswahl
    und Halbierung laeuft darum ueber Name plus Gumbel-Zufall + ln(Prior) (= `score` - `sigma_q`), die Kennung ueber
    zwei Suchen hinweg (`name`) ueber Name plus ln(Prior), der nicht am Suchzufall haengt.
    """
    if not trace or not trace.get("phases"):
        return None
    drawn = [c for c in trace["top_m_selection"] if c["selected_top_m"]]
    finalists = []
    for c in trace["phases"][-1]["candidates"]:
        if c["eliminated"]:
            continue
        base = c["score"] - c["sigma_q"]
        match = min((d for d in drawn if d["description"] == c["description"]),
                    key=lambda d: abs(d["gumbel_g"] + d["ln_prior"] - base))
        if abs(match["gumbel_g"] + match["ln_prior"] - base) > 1e-6:
            raise ValueError(f"Finalist ohne Gegenstueck in der Auswahl: {c['description']}")
        finalists.append(dict(c, ln_prior=match["ln_prior"], name=f"{c['description']}|{match['ln_prior']:.4f}"))
    if len(finalists) < 2 or any(c["visits"] == 0 for c in finalists):
        return None
    return {"value": max(finalists, key=lambda c: c["q"]),
            "arena": max(finalists, key=lambda c: c["ln_prior"] + c["sigma_q"]),
            "original": max(finalists, key=lambda c: c["score"])}


def generation_sims(spec: dict, round_no: int, node_kind: str) -> int:
    """Simulationen der Erzeugung fuer diesen Entscheid (`sim_budget.rs::round_adjusted_base_sims`).

    Der Diagnose-Einstieg der Engine rechnet mit der uebergebenen Zahl und liest die Werte je Knotenart nicht.
    """
    return spec["r5_net_sims"] if round_no == 5 else spec["node_kind_net_sims"][node_kind]


def position_row(game: str, round_no: int, picks: list[dict], judged: list[dict]) -> dict:
    """`picks`: je Suche {Regel: {"name", "q"}}; `judged`: je Suche {Zugname: tiefer Wert} oder {}."""
    row = {"game": game, "round": round_no, "searches": len(picks)}
    for rule in CHALLENGERS:
        row[f"differs_{rule}"] = sum(p[rule]["name"] != p["value"]["name"] for p in picks) / len(picks)
        gains = []
        for p, deep in zip(picks, judged):
            a, b = p[rule]["name"], p["value"]["name"]
            if a == b:
                gains.append(0.0)
            elif a in deep and b in deep:
                gains.append(deep[a] - deep[b])
        row[f"gain_{rule}"] = sum(gains) / len(gains) if gains else None
        row[f"unjudged_{rule}"] = len(picks) - len(gains)
    for rule in RULES:
        errors = [p[rule]["q"] - deep[p[rule]["name"]] for p, deep in zip(picks, judged) if p[rule]["name"] in deep]
        row[f"optimism_{rule}"] = sum(errors) / len(errors) if errors else None
        row[f"varies_{rule}"] = float(len({p[rule]["name"] for p in picks}) > 1) if len(picks) > 1 else None
    return row


def summarize(rows: list[dict], seed: int) -> dict:
    names = [f"{kind}_{rule}" for kind in ("differs", "gain") for rule in CHALLENGERS]
    names += [f"{kind}_{rule}" for kind in ("optimism", "varies") for rule in RULES]
    out = {}
    groups = [("all", rows)] + [(f"r{r}", [x for x in rows if x["round"] == r]) for r in range(1, 6)]
    groups += [(f"kind_{k}", [x for x in rows if x.get("kind") == k]) for k in sorted({x["kind"] for x in rows if "kind" in x})]
    for label, subset in groups:
        out[label] = {name: bootstrap(subset, lambda x, n=name: x[n], seed) for name in names}
        out[label]["unjudged"] = {rule: sum(x[f"unjudged_{rule}"] for x in subset) for rule in CHALLENGERS}
        for rule in CHALLENGERS:
            out[label][f"varies_minus_value_{rule}"] = bootstrap(
                subset, lambda x, r=rule: None if x["varies_value"] is None else x[f"varies_{r}"] - x["varies_value"], seed)
    return out


# ---------------------------------------------------------------- Stellungen und Suchen

def worker_init(config: dict) -> None:
    os.environ["MOSAIC_ENTITY_NATIVE"] = "1"
    os.chdir(ROOT)
    import mosaic_rust
    _W.update(config, mr=mosaic_rust)


def deep_value(successor: str, mover: int, seed: int) -> float | None:
    """Wert der Folgestellung fuer `mover` nach der tieferen Suche; None, wenn dort nicht mehr gedraftet wird."""
    result = json.loads(_W["mr"].net_search_state_json_trace(successor, MODEL, _W["judge_sims"], 1.5, seed, SPEC))
    if result.get("root_value") is None:
        return None
    # `current_player` der Analyse ist der Spieler, aus dessen Sicht die Wurzel zaehlt.
    return result["root_value"] if result["current_player"] == mover else 1.0 - result["root_value"]


def run_position(task: tuple) -> dict:
    index, game, round_no, node_kind, state = task
    started = time.process_time()
    sims = generation_sims(_W["spec"], round_no, node_kind)
    picks, judged, skipped = [], [], collections.Counter()
    for repeat in range(2):
        seed = _W["seed"] + 10 * index + repeat
        result = json.loads(_W["mr"].net_search_state_json_trace(state, MODEL, sims, 1.5, seed, SPEC, True))
        chosen = choices(result.get("gumbel_trace"))
        if chosen is None:
            skipped["ohne auswertbare Finalisten"] += 1
            continue
        picks.append({rule: {"name": c["name"], "q": c["q"]} for rule, c in chosen.items()})
        distinct = {c["name"]: c for c in chosen.values()}
        deep = {}
        if len(distinct) > 1:
            for name, c in distinct.items():
                value = deep_value(c["successor_state_json"], c["mover"], _W["seed"] + 10 * index + 5)
                if value is not None:
                    deep[name] = value
        judged.append(deep)
    row = dict(position_row(game, round_no, picks, judged), kind=node_kind) if picks else None
    return {"row": row, "skipped": dict(skipped), "cpu_s": time.process_time() - started}


def load_tasks(per_round: int, seed: int) -> list[tuple]:
    """Je Runde `per_round` Drafting-Entscheide mit mehr als einem Zug, hoechstens einer je Partie und Runde."""
    from corpus_io import load_records
    from position_probe_common import is_drafting_decision, union_state_json

    names = [line.strip() for line in (ROOT / VAL_LIST).read_text(encoding="utf-8").splitlines()]
    names = [n for n in names if n and not n.startswith("#")]
    rng = random.Random(seed)
    rng.shuffle(names)
    found: dict[int, list] = {r: [] for r in range(1, 6)}
    for name in names:
        groups = collections.defaultdict(list)
        for rec in load_records(ROOT / "data" / name):
            if is_drafting_decision(rec) and len(rec["policy"]) > 1 and rec.get("search_sims"):
                groups[(rec["game_id"], rec["state"]["round"])].append(rec)
        for (game, round_no), records in sorted(groups.items()):
            if len(found[round_no]) < per_round:
                rec = rng.choice(records)
                found[round_no].append((f"{name}#{game}", round_no, rec["search_sims"]["node_kind"], union_state_json(rec)))
        if all(len(v) >= per_round for v in found.values()):
            break
    return [(i, *item) for i, item in enumerate(x for r in sorted(found) for x in found[r])]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--per-round", type=int, default=400)
    parser.add_argument("--judge-factor", type=int, default=4)
    parser.add_argument("--workers", type=int, default=6)
    parser.add_argument("--seed", type=int, default=20261230)
    parser.add_argument("--out", required=True)
    args = parser.parse_args()
    if os.path.exists(args.out):
        raise SystemExit(f"{args.out} liegt schon, nicht ueberschreiben")

    started = time.time()
    tasks = load_tasks(args.per_round, args.seed)
    print(f"{len(tasks)} Stellungen geladen, {time.time() - started:.0f} s", flush=True)
    spec = json.loads((ROOT / SPEC).read_text(encoding="utf-8"))
    judge_sims = args.judge_factor * spec["node_kind_net_sims"]["main"]
    rows, skipped, cpu = [], collections.Counter(), 0.0
    with multiprocessing.get_context("spawn").Pool(
            args.workers, worker_init, ({"seed": args.seed, "spec": spec, "judge_sims": judge_sims},)) as pool:
        for i, res in enumerate(pool.imap_unordered(run_position, tasks), 1):
            if res["row"]:
                rows.append(res["row"])
            skipped.update(res["skipped"])
            cpu += res["cpu_s"]
            if i % 50 == 0 or i == len(tasks):
                print(f"Stellung {i}/{len(tasks)}, {time.time() - started:.0f} s", flush=True)
    rows.sort(key=lambda r: (r["round"], r["game"]))
    wall = time.time() - started
    result = {"probe": "selfplay_move_rule_probe", "prereg": "evaluations/PREREG_selfplay_move_rule.md",
              "config": {"model": MODEL, "spec": SPEC, "val_list": VAL_LIST, "per_round": args.per_round,
                         "judge_factor": args.judge_factor, "judge_sims": judge_sims, "seed": args.seed},
              "mosaic_rust_version": importlib.metadata.version("mosaic_rust"), "skipped": dict(skipped),
              "summary": summarize(rows, args.seed), "rows": rows,
              "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(cpu, 1), "threads": args.workers,
                           "s_je_partie": None, "s_je_stellung": round(wall / max(1, len(tasks)), 3)}}
    with open(args.out, "w", encoding="utf-8", newline="\n") as handle:
        json.dump(result, handle, indent=1, ensure_ascii=False)
    print("uebersprungen:", dict(skipped))
    for name, value in result["summary"]["all"].items():
        print(f"{name}: {value}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
