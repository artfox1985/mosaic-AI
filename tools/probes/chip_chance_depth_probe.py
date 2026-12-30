# -*- coding: utf-8 -*-
"""Zufallsknoten fuer Bonusplaettchen bei GLEICHER Suchtiefe: Rechenbudget oder Baufehler (`PREREG_bonus_chip_chance_node.md` par.5)?

Alle Drafting-Entscheide ganzer Partien, je Runde eine Zufallsauswahl. Je Stellung:

1. Tiefe ohne Knoten bei normaler Suche; Tiefe mit Knoten auf einer Leiter vielfacher Suche. Tiefe = `mean_depth` der Analyse: Zuege
   voraus im Mittel der Simulationen, ein Zufallsknoten zaehlt nicht mit. Der angeglichene Faktor ist die erste Stufe, die
   mindestens so tief kommt wie die Suche ohne Knoten.
2. Zugwahl dreimal: ohne Knoten, mit Knoten bei gleich vielen Simulationen, mit Knoten bei gleicher Tiefe. Je Wiederholung sind die
   verdeckten Plaettchen neu verteilt, fuer alle drei gleich; keine der Suchen kennt die Verteilung.
3. Waehlen sie verschieden, bewertet dieselbe tiefere Suche die Stellungen NACH den Zuegen, einmal ohne und einmal mit Knoten.

Mit `--spec-out` schreibt der Lauf die Spec fuer die Arena bei gleicher Tiefe: die Spec mit Knoten plus `chip_chance_sims_factor`, je Runde
der gemessene Faktor.

Kontrolle: ohne verdecktes Plaettchen muessen Suche mit und ohne Knoten bitgleich sein, sonst Ende mit Code 1.

Aufruf: python -X utf8 -u tools/probes/chip_chance_depth_probe.py --out evaluations/artifacts/chip_chance_depth_probe.json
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

import chip_chance_bias_probe as bias  # noqa: E402
import chip_world_flip_probe as flip  # noqa: E402
import floor_choice_twin_probe as twin  # noqa: E402

LADDER = (1, 2, 3, 4, 6, 8, 12, 16)
ARMS = ("off", "on_same_sims", "on_same_depth")


# ---------------------------------------------------------------- Auswertung (ohne Engine testbar)

def matched_factor(depth_off: float, depth_on: dict[int, float]) -> int | None:
    """Kleinste Stufe, die mindestens so tief sucht wie ohne Knoten; `None`, wenn die Leiter nicht reicht."""
    return next((f for f in sorted(depth_on) if depth_on[f] >= depth_off), None)


def round_factor(depths_off: list[float], depths_on: dict[int, list[float]]) -> dict:
    """Ganzzahliger Faktor einer Runde fuer die Arena: der, dessen MITTLERE Tiefe der Suche ohne Knoten am naechsten kommt.
    Zwischen den Leiterstufen linear im Logarithmus des Faktors."""
    import math
    goal = statistics.fmean(depths_off)
    steps = sorted((f, statistics.fmean(v)) for f, v in depths_on.items())

    def depth_at(k: int) -> float:
        for (f0, d0), (f1, d1) in zip(steps, steps[1:]):
            if f0 <= k <= f1:
                return d0 + (d1 - d0) * math.log(k / f0) / math.log(f1 / f0)
        return steps[-1][1]

    best = min(range(steps[0][0], steps[-1][0] + 1), key=lambda k: abs(depth_at(k) - goal))
    return {"n": len(depths_off), "depth_off": goal, "depth_on_x1": steps[0][1], "factor": best, "depth_on_matched": depth_at(best),
            "ladder_too_short": steps[-1][1] < goal}


def spec_problem(factors: dict) -> str | None:
    """Warum sich aus den Rundenfaktoren keine Arena-Spec bauen laesst; `None` = geht."""
    missing = [f"r{n}" for n in range(1, 6) if f"r{n}" not in factors]
    short = [name for name, r in factors.items() if r["ladder_too_short"]]
    return f"keine Stellungen in {missing}" if missing else f"Leiter zu kurz in {short}" if short else None


def regret_rows(rows: list[dict], arm: str, judge: str) -> list[dict]:
    """Wert des Zugs ohne Knoten minus Wert des Zugs von `arm`, Mittel je Stellung; gleicher Zug = 0."""
    out = []
    for row in rows:
        values = [r["values"][judge]["off"] - r["values"][judge][arm] for r in row["repeats"]
                  if r["values"][judge].get("off") is not None and r["values"][judge].get(arm) is not None]
        if values:
            out.append({"game": row["game"], "value": statistics.fmean(values)})
    return out


def summarize(rows: list[dict], seed: int) -> dict:
    groups = {"all": rows, "reveal_possible_now": [r for r in rows if r["reveal_now"]],
              "no_reveal_now": [r for r in rows if not r["reveal_now"]]}
    groups.update({f"r{n}": [r for r in rows if r["round"] == n] for n in range(1, 6)})
    for kind in sorted({r["choice_kind"] for r in rows}):
        groups[f"kind_{kind}"] = [r for r in rows if r["choice_kind"] == kind]
    out = {}
    for name, part in groups.items():
        if not part:
            continue
        entry = {"positions": len(part), "ladder_too_short": sum(r["factor"] is None for r in part)}
        for arm in ARMS[1:]:
            entry[arm] = {"other_move_share": statistics.fmean(q["choice"][arm] != q["choice"]["off"] for r in part for q in r["repeats"])}
            for judge in ("judge_off", "judge_on"):
                entry[arm]["loss_" + judge] = flip.bootstrap(regret_rows(part, arm, judge), lambda r: r["value"], seed)
        out[name] = entry
    return out


# ---------------------------------------------------------------- Suchen

def search(state_exact: str, seed: int, arm: str, factor: int) -> dict:
    """Eine Suche samt gespieltem Zug: Tiefe, Zug, Stellung danach, Suchwert des Zugs aus Sicht des Ziehenden."""
    twin._W["spec"] = str(ROOT / bias.SPECS[arm])
    game = twin.new_game(state_exact, seed)
    before = json.loads(game.state_json())
    sims = twin.cgs.arena_sims(before, twin._W["spec_data"], twin._W["sims"]) * factor
    result = json.loads(game.ai_step_net_json(sims, 1.5, False))
    debug = result["debug"]
    chosen = next(m for m in debug["moves"] if m.get("chosen"))
    return {"depth": debug["mean_depth"], "choice": json.dumps(chosen["action"], sort_keys=True), "kind": chosen["action"]["type"],
            "q": chosen["mcts_q"], "mover": before["current_player"], "game": game,
            "table": [(m["action_id"], m["mcts_visits"], m["mcts_q"]) for m in debug["moves"]]}


def judge(after, mover: int, seed: int, arm: str) -> float | None:
    """Suchwert der Stellung nach dem Zug, aus Sicht von `mover`; `None`, wenn das Drafting der Runde zu Ende ist."""
    if after.is_over() or after.phase() != "drafting":
        return None
    r = search(after.state_json_exact(), seed, arm, twin._W["judge_factor"])
    return r["q"] if r["mover"] == mover else 1.0 - r["q"]


def run_position(task: tuple) -> dict:
    kind, p = task
    text = p["state"]
    base = random.Random(f"{twin._W['seed']}-{p['game']}-{p['round']}-{p['pick']}").getrandbits(60)
    row = {"kind": kind, **{k: p[k] for k in ("game", "round", "pick")}}
    first = search(text, base, "off", 1)
    if kind == "control":
        other = search(text, base, "on", 1)
        row["equal"] = (first["table"], first["choice"], first["depth"]) == (other["table"], other["choice"], other["depth"])
        return row
    row["choice_kind"] = first["kind"]
    state = json.loads(text)
    index = {"SMALL_FACTORY_MOON": 5}
    row["reveal_now"] = any(
        bias.reveals(state, {"color": m["color"], "factory_index": index.get(m["source"], (m["factory_id"] or 5) - 1)})
        for m in state["valid_moves"] if m["type"] == "stone" and m["source"].startswith("SMALL"))
    row["depth_off"] = first["depth"]
    row["depth_on"] = {f: search(text, base, "on", f)["depth"] for f in LADDER}
    row["factor"] = matched_factor(row["depth_off"], row["depth_on"])
    factors = {"off": 1, "on_same_sims": 1, "on_same_depth": row["factor"] or LADDER[-1]}
    row["repeats"] = []
    for k in range(twin._W["seeds"]):
        world, seed = flip.permute_chips(text, base + k), base + 1000 + k
        runs = {arm: search(world, seed, "off" if arm == "off" else "on", f) for arm, f in factors.items()}
        choice = {arm: r["choice"] for arm, r in runs.items()}
        values: dict = {"judge_off": {}, "judge_on": {}}
        by_choice: dict = {}
        for arm, r in runs.items():
            if len(set(choice.values())) == 1:  # alle einig: Unterschied 0, keine Bewertung noetig
                for table in values.values():
                    table[arm] = 0.0
                continue
            if r["choice"] not in by_choice:
                by_choice[r["choice"]] = [judge(r["game"], r["mover"], seed + 77, a) for a in ("off", "on")]
            values["judge_off"][arm], values["judge_on"][arm] = by_choice[r["choice"]]
        row["repeats"].append({"choice": choice, "depth": {a: r["depth"] for a, r in runs.items()}, "values": values})
    return row


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--model", default="models/alphazero_g4-b20s2_leafeu.onnx")
    parser.add_argument("--games", type=int, default=30)
    parser.add_argument("--per-round", type=int, default=2)
    parser.add_argument("--seeds", type=int, default=4, help="Wiederholungen der Zugwahl je Stellung")
    parser.add_argument("--judge-factor", type=int, default=4)
    parser.add_argument("--workers", type=int, default=10)
    parser.add_argument("--seed", type=int, default=20261232)
    parser.add_argument("--spec-out", help="Spec der Seite mit Knoten bei gleicher Tiefe")
    parser.add_argument("--out", required=True)
    args = parser.parse_args()
    for path in filter(None, (args.out, args.spec_out)):
        if pathlib.Path(path).exists():
            raise SystemExit(f"{path} liegt schon, nicht ueberschreiben")
    config = {"model": str(ROOT / args.model), "spec": str(ROOT / bias.SPECS["off"]), "sims": 400, "c_puct": 1.5, "seed": args.seed,
              "worlds": 0, "per_round": args.per_round, "seeds": args.seeds, "judge_factor": args.judge_factor}
    started = time.time()
    with multiprocessing.get_context("spawn").Pool(args.workers, flip.worker_init, (config,)) as pool:
        tasks = []
        for i, res in enumerate(pool.imap_unordered(flip.collect_game, [(g, args.seed + g) for g in range(args.games)]), 1):
            tasks += [("control", p) for p in res["controls"]] + [("main", p) for p in res["positions"]]
            print(f"Partie {i}/{args.games}, {time.time() - started:.0f} s", flush=True)
        tasks.sort(key=lambda t: (t[0], t[1]["game"], t[1]["round"], t[1]["pick"]))
        rows = []
        for i, row in enumerate(pool.imap_unordered(run_position, tasks), 1):
            rows.append(row)
            if row["kind"] == "control" and not row["equal"]:
                pool.terminate()
                print(f"KONTROLLE ROT: ohne verdecktes Plaettchen verschieden, Partie {row['game']} Runde {row['round']}", flush=True)
                return 1
            if i % 10 == 0 or i == len(tasks):
                print(f"Stellung {i}/{len(tasks)}, {time.time() - started:.0f} s", flush=True)
    rows.sort(key=lambda r: (r["kind"], r["game"], r["round"], r["pick"]))
    main_rows = [r for r in rows if r["kind"] == "main"]
    factors = {}
    for n in range(1, 6):
        part = [r for r in main_rows if r["round"] == n]
        if part:
            factors[f"r{n}"] = round_factor([r["depth_off"] for r in part], {f: [r["depth_on"][f] for r in part] for f in LADDER})
    summary = summarize(main_rows, args.seed)
    for name, entry in [(f"Faktor {n}", r) for n, r in factors.items()] + list(summary.items()):
        print(name, json.dumps(entry), flush=True)
    print(f"KONTROLLE GRUEN: {len(rows) - len(main_rows)} Stellungen", flush=True)
    wall = time.time() - started
    with open(args.out, "w", encoding="utf-8", newline="\n") as handle:
        json.dump({"probe": "chip_chance_depth_probe", "args": vars(args), "specs": bias.SPECS, "round_factors": factors,
                   "summary": summary, "rows": rows,
                   "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": None, "threads": args.workers, "s_je_partie": None}}, handle, indent=1)
    if args.spec_out:
        problem = spec_problem(factors)
        if problem:
            print(f"KEINE SPEC: {problem}", flush=True)
            return 2
        spec = json.loads((ROOT / bias.SPECS["on"]).read_text(encoding="utf-8"))
        spec["chip_chance_sims_factor"] = [factors[f"r{n}"]["factor"] for n in range(1, 6)]
        pathlib.Path(args.spec_out).parent.mkdir(parents=True, exist_ok=True)
        pathlib.Path(args.spec_out).write_text(json.dumps(spec, indent=2) + "\n", encoding="utf-8", newline="\n")
        print(f"Spec: {args.spec_out}, Faktoren {spec['chip_chance_sims_factor']}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
