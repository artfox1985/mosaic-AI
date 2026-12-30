# -*- coding: utf-8 -*-
"""Zufallsknoten fuer Bonusplaettchen: warum verliert er (`PREREG_bonus_chip_chance_node.md` par.4e)?

Je Stellung mit mindestens einem aufdeckenden und einem gewoehnlichen Steinzug: Vorsprung des besten aufdeckenden Zugs vor dem
besten gewoehnlichen im Suchwert, mit und ohne Zufallsknoten, bei normaler und vielfacher Suche. Ohne Knoten wird ueber
mehrere geratene Verteilungen gemittelt. Trennt einen Baufehler (Abstand bleibt bei viel Suche) von knappem Budget (er schwindet).

Aufruf: python -X utf8 -u tools/probes/chip_chance_bias_probe.py --out evaluations/artifacts/chip_chance_bias_probe.json
"""
from __future__ import annotations

import argparse
import json
import multiprocessing
import pathlib
import random
import statistics
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[2]
for _path in (ROOT, ROOT / "tools", ROOT / "tools" / "probes"):
    if str(_path) not in sys.path:
        sys.path.insert(0, str(_path))

import chip_world_flip_probe as flip  # noqa: E402
import floor_choice_twin_probe as twin  # noqa: E402

SPECS = {"off": "models/g4-b20s2_leafeu.spec.json", "on": "models/g4-b20_chip1.spec.json"}


def reveals(state: dict, action: dict) -> bool:
    """Deckt der Steinzug ein Plaettchen auf? Von der Sonnenseite leert er eine Fabrik, wenn dort nur diese Farbe liegt; der
    Mondzug (Nummer 5, sonst `None`) nimmt je Stapel nur den obersten Stein."""
    source = action.get("factory_index")
    for index, factory in enumerate(state["factories"]):
        if not factory.get("bonus_chip") or factory["chip_revealed"]:
            continue
        sun, moon, color = factory["sun"], factory["moon"], action["color"]
        if source == index and sun and not moon and all(t == color for t in sun):
            return True
        if source in (None, 5) and moon and not sun and all(stack == [color] for stack in moon):
            return True
    return False


def run_position(task: tuple) -> dict:
    position, arm, factor, seed = task
    twin._W["spec"] = str(ROOT / SPECS[arm])
    twin._W["sims"] = 400
    game = twin.new_game(position["state"], seed)
    state = json.loads(position["state"])
    sims = twin.cgs.arena_sims(json.loads(game.state_json()), twin._W["spec_data"], 400) * factor
    moves = json.loads(game.ai_step_net_json(sims, 1.5, False))["debug"].get("moves") or []
    best: dict = {}
    chosen_reveals = None
    for move in moves:
        action = move.get("action") or {}
        is_reveal = action.get("type") == "stone" and reveals(state, action)
        if move.get("chosen"):
            chosen_reveals = is_reveal
        n, q = move.get("mcts_visits") or 0, move.get("mcts_q")
        if n and q is not None:
            name = "reveal" if is_reveal else "plain"
            if name not in best or n > best[name][0]:
                best[name] = (n, q)
    return {"game": position["game"], "round": position["round"], "pick": position["pick"], "arm": arm, "factor": factor,
            "seed": seed, "chosen_reveals": chosen_reveals, "best": best}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--games", type=int, default=16)
    parser.add_argument("--per-round", type=int, default=6)
    parser.add_argument("--positions", type=int, default=60)
    parser.add_argument("--seeds", type=int, default=6)
    parser.add_argument("--deep", type=int, default=8)
    parser.add_argument("--deep-seeds", type=int, default=2)
    parser.add_argument("--workers", type=int, default=10)
    parser.add_argument("--seed", type=int, default=20261231)
    parser.add_argument("--out", required=True)
    args = parser.parse_args()
    config = {"model": str(ROOT / "models/alphazero_g4-b20s2_leafeu.onnx"), "spec": str(ROOT / SPECS["off"]), "sims": 400,
              "c_puct": 1.5, "seed": args.seed, "worlds": 0, "per_round": args.per_round}
    started = time.time()
    rows = []
    with multiprocessing.get_context("spawn").Pool(args.workers, flip.worker_init, (config,)) as pool:
        positions = []
        for res in pool.imap_unordered(flip.collect_game, [(g, args.seed + g) for g in range(args.games)]):
            positions += res["positions"]
        usable = []
        for p in positions:
            state = json.loads(p["state"])
            stones = [m for m in state["valid_moves"] if m["type"] == "stone"]
            index = {"SMALL_FACTORY_MOON": 5}
            kinds = {reveals(state, {"color": m["color"], "factory_index": index.get(m["source"], (m["factory_id"] or 5) - 1)})
                     for m in stones if m["source"].startswith("SMALL")}
            if True in kinds and len(state["valid_moves"]) > 3:
                usable.append(p)
        print(f"{len(positions)} Stellungen, {len(usable)} brauchbar, {time.time() - started:.0f} s", flush=True)
        usable.sort(key=lambda p: (p["game"], p["round"], p["pick"]))
        random.Random(args.seed).shuffle(usable)
        tasks = [(p, arm, f, 1000 + k) for p in usable[:args.positions] for arm in SPECS
                 for f, n in ((1, args.seeds), (args.deep, args.deep_seeds)) for k in range(n)]
        for i, row in enumerate(pool.imap_unordered(run_position, tasks, chunksize=2), 1):
            rows.append(row)
            if i % 100 == 0 or i == len(tasks):
                print(f"Suche {i}/{len(tasks)}, {time.time() - started:.0f} s", flush=True)
    summary = {}
    for f in (1, args.deep):
        per = {}
        for r in rows:
            if r["factor"] == f:
                key = (r["game"], r["round"], r["pick"])
                per.setdefault(key, {"on": [], "off": [], "c_on": [], "c_off": []})
                per[key]["c_" + r["arm"]].append(float(bool(r["chosen_reveals"])))
                if len(r["best"]) == 2:
                    per[key][r["arm"]].append((r["best"]["reveal"][1], r["best"]["plain"][1]))
        both = [v for v in per.values() if v["on"] and v["off"]]
        entry = {"positions": len(both)}
        for name, pick in (("q_reveal", lambda x: x[0]), ("q_plain", lambda x: x[1]), ("lead", lambda x: x[0] - x[1])):
            diff = [statistics.fmean(map(pick, v["on"])) - statistics.fmean(map(pick, v["off"])) for v in both]
            entry[name + "_on_minus_off"] = [statistics.fmean(diff), statistics.stdev(diff) / len(diff) ** 0.5] if len(diff) > 1 else None
        for arm in SPECS:
            entry["reveal_played_" + arm] = statistics.fmean(statistics.fmean(v["c_" + arm]) for v in per.values())
        summary[f"x{f}"] = entry
        print(f"x{f}", json.dumps(entry), flush=True)
    wall = time.time() - started
    with open(args.out, "w", encoding="utf-8", newline="\n") as handle:
        json.dump({"probe": "chip_chance_bias_probe", "args": vars(args), "specs": SPECS, "summary": summary, "rows": rows,
                   "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": None, "threads": args.workers, "s_je_partie": None}}, handle, indent=1)
    return 0


if __name__ == "__main__":
    sys.exit(main())
