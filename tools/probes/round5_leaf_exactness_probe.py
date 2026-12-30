# -*- coding: utf-8 -*-
"""Runde 5, Ende des Draftings: wie weit liegt der Netzwert vom ausgerechneten Endstand weg?

`evaluations/PREREG_round5_leaf_exactness.md`. Je Partie spielt der Prior des Champions ab der ersten Stellung der
Runde 5 mehrfach bis zum Ende des Draftings (gezogen, ohne Suche). An jeder Endstelle stehen gegenueber:

- Netzwert wie im Suchblatt des Champions: Ausgang `value` aus beiden Perspektiven, gemittelt (`two_pass_symmetric`);
- Endstand, beide Bretter per Aufzaehlung (zehnfacher Deckel) fertig gelegt, samt Strafen und Endwertung wie im Spiel
  (`tiling_enumeration.rs::completion_final_score`), auf dieselbe Skala gebracht:
  sigmoid(MARGIN_UTILITY_K * Marge), Gleichstand = +-1 fuer den Halter des Startspielersteins.

Dazu der Blattwert des Runde-5-Loesers gegen diesen Endstand (ihm fehlt die Strafe fuer Reihen, die erst durch das Legen
ihren Platz verlieren) und was der normale Deckel der Aufzaehlung gegen den zehnfachen kostet, je Seite.

Aufruf:
    python -X utf8 -u tools/probes/round5_leaf_exactness_probe.py --out evaluations/artifacts/round5_leaf_exactness.json
        [--games 300] [--playouts 4] [--workers 6] [--seed 20261230]
"""
from __future__ import annotations

import argparse
import collections
import importlib.metadata
import itertools
import json
import math
import multiprocessing
import os
import pathlib
import random
import statistics
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[2]
for _path in (ROOT, ROOT / "engine" / "py", ROOT / "tools", ROOT / "tools" / "probes"):
    if str(_path) not in sys.path:
        sys.path.insert(0, str(_path))

from chip_world_flip_probe import bootstrap  # noqa: E402
from config import MARGIN_UTILITY_K  # noqa: E402

VAL_LIST = "data/window_entity_g4_val.txt"
MODEL = "models/frozen_champions/g4-b20s2/model.onnx"
SPEC = "models/frozen_champions/g4-b20s2/spec.json"
SOLVER_BUDGET = 200_000
MAX_STEPS = 80
BROKEN_PENALTIES = (-1, -2, -3, -4)  # board.rs
MARKER_PENALTY = -2  # board.rs, FIRST_PLAYER_MARKER_PENALTY
_W: dict = {}


# ---------------------------------------------------------------- Auswertung (ohne Engine testbar)

def utility(margin: float, holds_tiebreak: bool) -> float:
    """Endstand auf der Skala des Suchwerts, Gleichstand nach der Konvention des Wertziels (+-1)."""
    if margin == 0:
        margin = 1.0 if holds_tiebreak else -1.0
    return 1.0 / (1.0 + math.exp(-MARGIN_UTILITY_K * margin))


def standing(player: dict) -> int:
    """Punktestand samt schon feststehender Strafleiste, vor dem Legen."""
    return player["score"] + sum(BROKEN_PENALTIES[:len(player["floor"])]) + (MARKER_PENALTY if player["marker"] else 0)


def symmetric_value(own: float, other: float) -> float:
    """Zwei Netzausgaenge in [-1, 1] (eigene Sicht, Sicht des Gegners) zu einem Wert in [0, 1]."""
    return 0.5 * ((own + 1.0) / 2.0 + 1.0 - (other + 1.0) / 2.0)


def pair_rows(leaves: list[dict]) -> list[dict]:
    """Je zwei Endstellen DERSELBEN Partie mit verschiedenem Endstand: ordnet das Netz sie richtig, und was kostet es?"""
    by_game = collections.defaultdict(list)
    for leaf in leaves:
        by_game[leaf["game"]].append(leaf)
    out = []
    for game, group in by_game.items():
        for a, b in itertools.combinations(group, 2):
            gap = a["exact"] - b["exact"]
            if gap == 0:
                continue
            wrong = (a["net"] - b["net"]) * gap <= 0
            out.append({"game": game, "wrong": float(wrong), "cost": abs(gap) if wrong else 0.0,
                        "cost_points": abs(a["margin"] - b["margin"]) if wrong else 0.0})
    return out


def summarize(leaves: list[dict], seed: int) -> dict:
    pairs = pair_rows(leaves)
    leaf_stats = {
        "bias": lambda r: r["net"] - r["exact"],
        "abs_error": lambda r: abs(r["net"] - r["exact"]),
        "wrong_winner": lambda r: float((r["net"] > 0.5) != (r["exact"] > 0.5)),
        "solver_error_points": lambda r: abs(r["solver_margin"] - r["margin"]),
        "solver_error_utility": lambda r: r["solver_error_utility"],
        "solver_wrong": lambda r: float(r["solver_margin"] != r["margin"]),
        "budget_gap_points": lambda r: float(sum(r["budget_gap"])),
        "budget_hit": lambda r: float(any(r["budget_hit"])),
    }
    out = {name: bootstrap(leaves, fn, seed) for name, fn in leaf_stats.items()}
    for name in ("wrong", "cost", "cost_points"):
        out[f"pair_{name}"] = bootstrap(pairs, lambda r, n=name: r[n], seed)
    errors = sorted(abs(r["net"] - r["exact"]) for r in leaves)
    if errors:
        out["abs_error_median"] = statistics.median(errors)
        out["abs_error_p90"] = errors[int(0.9 * (len(errors) - 1))]
    return out


# ---------------------------------------------------------------- Stellungen

def first_round5_positions(records: list[dict]) -> list[dict]:
    """Je Partie der erste Drafting-Record der Runde 5."""
    seen, out = set(), []
    for rec in records:
        state = rec.get("state") or {}
        if state.get("round") == 5 and state.get("phase") == "drafting" and rec["game_id"] not in seen:
            seen.add(rec["game_id"])
            out.append(rec)
    return out


def worker_init(config: dict) -> None:
    os.environ["MOSAIC_ENTITY_NATIVE"] = "1"
    os.chdir(ROOT)  # die Sonde des Loesers nennt ihre Netze relativ zum Projekt
    import mosaic_rust
    import r5_exact_endgame_probe as endgame

    _W.update(config, mr=mosaic_rust, solver=endgame.Solver(SOLVER_BUDGET, config["solver_spec"], SPEC))


def playout(state: str, rng: random.Random) -> tuple[str, dict, str] | None:
    """Prior-gezogene Zuege bis zum Ende des Draftings: (Stellung davor, letzter Zug, Endstelle)."""
    mr = _W["mr"]
    for _ in range(MAX_STEPS):
        glance = json.loads(mr.net_glance_states_json_batch([state], MODEL, [0], SPEC, 1)[0])
        if "error" in glance:
            raise RuntimeError(glance["error"])
        actions = glance["actions"]
        action = rng.choices(actions, weights=[max(a["prior"] or 0.0, 1e-9) for a in actions])[0]["action"]
        result = json.loads(mr.apply_action_states_json_batch([state], [json.dumps(action)], 1)[0])
        if "error" in result:
            raise RuntimeError(result["error"])
        after = result["state"] if isinstance(result["state"], str) else json.dumps(result["state"])
        if json.loads(after)["phase"] != "drafting":
            return state, action, after
        state = after
    return None


def net_value(leaf: str) -> float:
    """Suchwert der Endstelle aus Sicht von `current_player`."""
    parsed = json.loads(leaf)
    flipped = json.dumps(dict(parsed, current_player=1 - parsed["current_player"]))
    own, other = _W["mr"].net_heads_states_json_batch([leaf, flipped], MODEL)
    return symmetric_value(own[1], other[1])


def run_game(task: tuple) -> dict:
    game, state = task
    started = time.process_time()
    rng = random.Random(f"{_W['seed']}-{game}")
    leaves, skipped, seen = [], collections.Counter(), set()
    for _ in range(_W["playouts"]):
        end = playout(state, rng)
        if end is None:
            skipped["kein Ende"] += 1
            continue
        before, action, leaf = end
        parsed = json.loads(leaf)
        key = json.dumps([parsed["players"], parsed["first_player_next_round"]], sort_keys=True)
        if key in seen:
            skipped["doppelt"] += 1
            continue
        seen.add(key)
        if parsed["phase"] != "tiling" or parsed["round"] != 5:
            raise RuntimeError(f"unerwartete Endstelle: {parsed['phase']}, Runde {parsed['round']}")
        try:
            mover_solver_margin = _W["solver"].terminal_value(before, action)
        except RuntimeError as error:
            if "nicht eindeutig" not in str(error):
                raise
            skipped["Zug nicht eindeutig"] += 1
            continue
        # Alles aus Sicht von Spieler 0, damit Endstellen einer Partie vergleichbar sind.
        solver_margin = mover_solver_margin if json.loads(before)["current_player"] == 0 else -mover_solver_margin
        net = net_value(leaf)
        net = net if parsed["current_player"] == 0 else 1.0 - net
        tiebreak = parsed["first_player_next_round"] == 0
        checks = [json.loads(_W["mr"].round5_enumeration_compare_from_json(leaf, p, 10)) for p in (0, 1)]
        if any(c["enumeration_big"]["final_score"] is None for c in checks):
            skipped["Aufzaehlung leer"] += 1
            continue
        scores = [standing(parsed["players"][p]) + checks[p]["enumeration_big"]["final_score"] for p in (0, 1)]
        skipped["Stand unter 0"] += int(min(scores) < 0)  # nur gezaehlt: das Spiel klemmt bei 0, die Marge hier nicht
        margin = float(scores[0] - scores[1])
        exact = utility(margin, tiebreak)
        leaves.append({"game": game, "margin": margin, "exact": exact, "net": net, "solver_margin": solver_margin,
                       "solver_error_utility": abs(utility(solver_margin, tiebreak) - exact),
                       "budget_gap": [c["gap_big_vs_enumeration"] or 0 for c in checks],
                       "budget_hit": [not c["enumeration"]["complete"] for c in checks],
                       "big_incomplete": [not c["enumeration_big"]["complete"] for c in checks]})
    return {"leaves": leaves, "skipped": dict(skipped), "cpu_s": time.process_time() - started}


def solver_spec() -> dict:
    """Champion-Spec, Runde 5 aber beim Loeser (wie `r5_exact_endgame_probe.py`)."""
    spec = json.loads((ROOT / SPEC).read_text(encoding="utf-8"))
    spec.pop("r5_net_sims", None)
    return dict(spec, r5_net_solver=1, r5_solver_iterative=1, r5_solver_node_budget=SOLVER_BUDGET)


def load_tasks(games: int, seed: int) -> list[tuple]:
    from corpus_io import load_records
    from position_probe_common import union_state_json

    names = [line.strip() for line in (ROOT / VAL_LIST).read_text(encoding="utf-8").splitlines()]
    names = [n for n in names if n and not n.startswith("#")]
    random.Random(seed).shuffle(names)
    tasks = []
    for name in names:
        for rec in first_round5_positions(load_records(ROOT / "data" / name)):
            tasks.append((f"{name}#{rec['game_id']}", union_state_json(rec)))
        if len(tasks) >= games:
            break
    return tasks[:games]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--games", type=int, default=300)
    parser.add_argument("--playouts", type=int, default=4)
    parser.add_argument("--workers", type=int, default=6)
    parser.add_argument("--seed", type=int, default=20261230)
    parser.add_argument("--out", required=True)
    args = parser.parse_args()
    if os.path.exists(args.out):
        raise SystemExit(f"{args.out} liegt schon, nicht ueberschreiben")
    config = {"seed": args.seed, "playouts": args.playouts}
    started = time.time()
    tasks = load_tasks(args.games, args.seed)
    print(f"{len(tasks)} Partien geladen, {time.time() - started:.0f} s", flush=True)
    leaves, skipped, cpu = [], collections.Counter(), 0.0
    from level_player import temp_spec_file
    with temp_spec_file(solver_spec()) as spec_path, multiprocessing.get_context("spawn").Pool(
            args.workers, worker_init, (dict(config, solver_spec=spec_path),)) as pool:
        for i, res in enumerate(pool.imap_unordered(run_game, tasks), 1):
            leaves += res["leaves"]
            skipped.update(res["skipped"])
            cpu += res["cpu_s"]
            if i % 10 == 0 or i == len(tasks):
                print(f"Partie {i}/{len(tasks)}, {len(leaves)} Endstellen, {time.time() - started:.0f} s", flush=True)
    leaves.sort(key=lambda r: (r["game"], r["margin"], r["net"]))
    wall = time.time() - started
    result = {"probe": "round5_leaf_exactness_probe", "prereg": "evaluations/PREREG_round5_leaf_exactness.md",
              "config": dict(config, games=len(tasks), model=MODEL, spec=SPEC, val_list=VAL_LIST,
                             utility_k=MARGIN_UTILITY_K),
              "mosaic_rust_version": importlib.metadata.version("mosaic_rust"), "skipped": dict(skipped),
              "summary": summarize(leaves, args.seed), "leaves": leaves,
              "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(cpu, 1), "threads": args.workers,
                           "s_je_partie": round(wall / max(1, len(tasks)), 2)}}
    with open(args.out, "w", encoding="utf-8", newline="\n") as handle:
        json.dump(result, handle, indent=1, ensure_ascii=False)
    print("uebersprungen:", dict(skipped))
    for name, value in result["summary"].items():
        print(f"{name}: {value}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
