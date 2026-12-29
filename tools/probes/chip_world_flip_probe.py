# -*- coding: utf-8 -*-
"""Vorpruefung Zufallsknoten fuer Bonusplaettchen: aendert die gezogene Plaettchen-Welt den Zug des Champions?

Die Suche zieht je Zugsuche EINE Verteilung der verdeckten Plaettchen und rechnet damit, als waere sie bekannt
(`engine/src/net_mcts/determinize.rs`). Hier wird dieselbe Stellung mehrfach durchsucht
(`evaluations/PREREG_bonus_chip_chance_node_precheck.md`):

- Arm `chip`: gleicher Such-Seed, nur die verdeckten Plaettchen sind anders verteilt. Die Wurzel mischt mit derselben
  Zufallsfolge, aus anderer Eingangsreihenfolge wird eine andere Plaettchen-Welt; Stapel und Wurzelrauschen bleiben gleich.
- Arm `seed`: gleiche Stellung, anderer Such-Seed (Stapel, Plaettchen und Rauschen zusammen). Vergleichsmassstab.
- Gegenproben: dieselbe Suche zweimal; Stellungen ohne verdecktes Plaettchen auf den Fabriken, nur der Vorrat gemischt.
  Beide muessen 0 Zugwechsel ergeben, sonst Ende mit Code 1.

Aufruf:
    python -X utf8 -u tools/probes/chip_world_flip_probe.py --out evaluations/artifacts/chip_world_flip_probe.json
        [--games 40] [--per-round 2] [--worlds 8] [--workers 6] [--seed 20261229]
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
import statistics
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[2]
for _path in (ROOT, ROOT / "tools", ROOT / "tools" / "probes"):
    if str(_path) not in sys.path:
        sys.path.insert(0, str(_path))

import floor_choice_twin_probe as twin  # noqa: E402

ARMS = ("chip", "seed")
MAX_STEPS = 400


# ---------------------------------------------------------------- Auswertung (ohne Engine testbar)

def modal(choices: list[str]) -> str:
    """Haeufigster Zug, bei Gleichstand der zuerst genannte."""
    return collections.Counter(choices).most_common(1)[0][0]


def arm_result(searches: list[dict]) -> dict:
    """`searches[0]` ist die Referenz. Kosten: jeder Zug gegen den haeufigsten Zug der UEBRIGEN Suchen, bewertet nur in
    diesen uebrigen Suchen und nur, wo beide Zuege Besuche haben. Einheit Gewinnerwartung [0, 1]."""
    choices = [s["choice"] for s in searches]
    costs, unrated = [], 0
    for w, choice in enumerate(choices):
        others = [s for v, s in enumerate(searches) if v != w]
        best = modal([s["choice"] for s in others])
        if best == choice:
            costs.append(0.0)
            continue
        gaps = [s["q"][best] - s["q"][choice] for s in others if best in s["q"] and choice in s["q"]]
        if gaps:
            costs.append(statistics.fmean(gaps))
        else:
            unrated += 1
    return {"flip_share": statistics.fmean(c != choices[0] for c in choices[1:]), "distinct": len(set(choices)),
            "cost": statistics.fmean(costs) if costs else None, "unrated": unrated}


def bootstrap(rows: list[dict], value, seed: int, draws: int = 2000) -> dict:
    """Mittel je Stellung, 95-%-Intervall ueber PARTIEN (Stellungen einer Partie sind nicht unabhaengig)."""
    by_game: dict = collections.defaultdict(list)
    for row in rows:
        v = value(row)
        if v is not None:
            by_game[row["game"]].append(v)
    groups = list(by_game.values())
    if not groups:
        return {"n": 0, "games": 0, "mean": None, "ci95": None}
    rng = random.Random(seed)
    means = sorted(statistics.fmean(v for g in rng.choices(groups, k=len(groups)) for v in g) for _ in range(draws))
    return {"n": sum(map(len, groups)), "games": len(groups), "mean": statistics.fmean(v for g in groups for v in g),
            "ci95": [means[int(0.025 * draws)], means[int(0.975 * draws) - 1]]}


def summarize(rows: list[dict], seed: int) -> dict:
    out = {}
    for label, subset in [("all", rows)] + [(f"r{r}", [x for x in rows if x["round"] == r]) for r in range(1, 6)]:
        out[label] = {arm: {"flip_share": bootstrap(subset, lambda r, a=arm: r[a]["flip_share"], seed),
                            "cost": bootstrap(subset, lambda r, a=arm: r[a]["cost"], seed),
                            "unrated_searches": sum(r[arm]["unrated"] for r in subset)} for arm in ARMS}
    return out


# ---------------------------------------------------------------- Stellungen und Suchen

def permute_chips(state_exact: str, seed: int) -> str:
    """Nur die verdeckten Plaettchen neu verteilt: Vorrat und unaufgedeckte Fabrik-Plaettchen gemeinsam gemischt, wie an der
    Suchwurzel. Beutel und Kuppelstapel bleiben, anders als bei `twin.draw_world`."""
    state = json.loads(state_exact)
    pool = state["bonus_chip_pool_order_exact"]
    factories = hidden_factories(state)
    chips = twin.chip_colors(pool) + [f["bonus_chip"] for f in factories]
    random.Random(seed).shuffle(chips)
    state["bonus_chip_pool_order_exact"] = [c["id"] for c in chips[:len(pool)]]
    for factory, chip in zip(factories, chips[len(pool):], strict=True):
        factory["bonus_chip"] = chip
    return json.dumps(state)


def hidden_factories(state: dict) -> list[dict]:
    return [f for f in state["factories"] if f.get("bonus_chip") and not f["chip_revealed"]]


def search(state_exact: str, seed: int) -> dict:
    """Gewaehlter Zug und Suchwerte besuchter Zuege; Mondstapel-Varianten einer Nahme zaehlen als ein Zug."""
    moves = twin.search_step(twin.new_game(state_exact, seed))["debug"].get("moves") or []
    q, visits, choice = {}, {}, None
    for move in moves:
        key = json.dumps({k: v for k, v in move["action"].items() if k != "moon_order"}, sort_keys=True)
        n = move.get("mcts_visits") or 0
        if n > visits.get(key, 0) and move.get("mcts_q") is not None:
            visits[key], q[key] = n, move["mcts_q"]
        if move.get("chosen"):
            choice = key
    if choice is None:
        raise RuntimeError("Suche nennt keinen gewaehlten Zug")
    return {"choice": choice, "q": q}


def collect_game(task: tuple) -> dict:
    """Eine Partie Champion gegen Champion; je Runde eine Zufallsauswahl der Drafting-Entscheide."""
    game_index, seed = task
    from level_player import LevelPlayer
    game = twin._W["mr"].PyGame(("a", "b"), first_player=game_index % 2, seed=seed)
    game.load_net(twin._W["model"])
    game.load_search_spec(twin._W["spec"])
    starter = LevelPlayer(twin._W["mr"], twin._W["model"], twin._W["spec"], twin._W["sims"], seed)
    for player in (1 - game_index % 2, game_index % 2):
        starter.place_start_tile(game, player)
    seen: dict = collections.defaultdict(list)
    steps = 0
    while not game.is_over():
        if game.phase() == "drafting" and len(json.loads(game.state_json())["valid_moves"]) > 1:
            text = game.state_json_exact()
            seen[(game.round_number(), bool(hidden_factories(json.loads(text))))].append(text)
        twin.search_step(game)
        steps += 1
        if steps > MAX_STEPS:
            raise RuntimeError("Partie endet nicht")
    rng = random.Random(seed)
    positions, controls = [], []
    for (round_number, has_hidden), texts in sorted(seen.items()):
        picked = rng.sample(texts, min(len(texts), twin._W["per_round"] if has_hidden else 1))
        for i, text in enumerate(picked):
            (positions if has_hidden else controls).append(
                {"game": game_index, "round": round_number, "pick": i, "state": text})
    return {"positions": positions, "controls": controls[:1], "decisions": {
        "with_hidden": sum(len(v) for k, v in seen.items() if k[1]), "without": sum(len(v) for k, v in seen.items() if not k[1])}}


def run_position(task: tuple) -> dict:
    kind, position = task
    started = time.process_time()
    text = position["state"]
    base = random.Random(f"{twin._W['seed']}-{position['game']}-{position['round']}-{position['pick']}").getrandbits(62)
    row = {k: position[k] for k in ("game", "round", "pick")}
    row["kind"], row["hidden"] = kind, len(hidden_factories(json.loads(text)))
    reference = search(text, base)
    worlds = range(1, twin._W["worlds"] + 1)
    row["chip"] = arm_result([reference] + [search(permute_chips(text, base + k), base) for k in worlds])
    if kind == "main":
        row["repeat_equal"] = search(text, base) == reference
        row["seed"] = arm_result([reference] + [search(text, base + k) for k in worlds])
    row["cpu_s"] = time.process_time() - started
    return row


def worker_init(config: dict) -> None:
    os.environ["MOSAIC_ENTITY_NATIVE"] = "1"
    import mosaic_rust
    twin._W.update(config)
    twin._W.update(mr=mosaic_rust, chip_catalog={})
    with open(config["spec"], encoding="utf-8") as handle:
        twin._W["spec_data"] = json.load(handle)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--games", type=int, default=40)
    parser.add_argument("--per-round", type=int, default=2)
    parser.add_argument("--worlds", type=int, default=8)
    parser.add_argument("--workers", type=int, default=6)
    parser.add_argument("--sims", type=int, default=400)
    parser.add_argument("--seed", type=int, default=20261229)
    parser.add_argument("--out", required=True)
    args = parser.parse_args()
    if os.path.exists(args.out):
        raise SystemExit(f"{args.out} liegt schon, nicht ueberschreiben")
    config = {"model": str(ROOT / twin.DEFAULT_MODEL), "spec": str(ROOT / twin.DEFAULT_SPEC), "sims": args.sims,
              "c_puct": 1.5, "seed": args.seed, "worlds": args.worlds, "per_round": args.per_round}
    started = time.time()
    rows, decisions = [], collections.Counter()
    with multiprocessing.get_context("spawn").Pool(args.workers, worker_init, (config,)) as pool:
        tasks = []
        for i, res in enumerate(pool.imap_unordered(collect_game, [(g, args.seed + g) for g in range(args.games)]), 1):
            tasks += [("main", p) for p in res["positions"]] + [("control", p) for p in res["controls"]]
            decisions.update(res["decisions"])
            print(f"Partie {i}/{args.games}, {time.time() - started:.0f} s", flush=True)
        tasks.sort(key=lambda t: (t[0], t[1]["game"], t[1]["round"], t[1]["pick"]))
        for i, row in enumerate(pool.imap_unordered(run_position, tasks), 1):
            rows.append(row)
            if i % 10 == 0 or i == len(tasks):
                print(f"Stellung {i}/{len(tasks)}, {time.time() - started:.0f} s", flush=True)
    rows.sort(key=lambda r: (r["kind"], r["game"], r["round"], r["pick"]))
    main_rows = [r for r in rows if r["kind"] == "main"]
    controls = [r for r in rows if r["kind"] == "control"]
    checks = {"repeat_unequal": sum(not r["repeat_equal"] for r in main_rows), "repeat_n": len(main_rows),
              "pool_only_flips": sum(r["chip"]["distinct"] > 1 for r in controls), "pool_only_n": len(controls)}
    wall = time.time() - started
    result = {"probe": "chip_world_flip_probe",
              "config": dict(config, model=twin.DEFAULT_MODEL, spec=twin.DEFAULT_SPEC, games=args.games),
              "mosaic_rust_version": importlib.metadata.version("mosaic_rust"), "decisions": dict(decisions),
              "checks": checks, "summary": summarize(main_rows, args.seed), "rows": rows,
              "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(sum(r["cpu_s"] for r in rows), 1),
                           "threads": args.workers, "s_je_partie": None,
                           "s_je_stellung": round(wall / max(1, len(rows)), 2)}}
    with open(args.out, "w", encoding="utf-8", newline="\n") as handle:
        json.dump(result, handle, indent=1, ensure_ascii=False)
    print("Gegenproben:", checks)
    for label, arms in result["summary"].items():
        for arm, e in arms.items():
            if e["flip_share"]["n"]:
                print(f"{label:4s} {arm:5s} n={e['flip_share']['n']} Stellungen aus {e['flip_share']['games']} Partien: "
                      f"Zugwechsel {e['flip_share']['mean']:.1%} {e['flip_share']['ci95']}, "
                      f"Kosten {e['cost']['mean']} {e['cost']['ci95']}")
    return 1 if checks["repeat_unequal"] or checks["pool_only_flips"] else 0


if __name__ == "__main__":
    sys.exit(main())
