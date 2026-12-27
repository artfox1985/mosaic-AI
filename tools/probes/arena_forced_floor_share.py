# -*- coding: utf-8 -*-
"""Zwangsanteil der Strafleisten-Steine in einer geloggten Arena.

Frage (Lagebericht g4, Posten "Strafen am Rundenende"): wie viel der Strafleisten-Kosten aus
Steinzuegen war am Zug vermeidbar? Jede Partie wird aus ihrem Log nachgespielt
(`tools/arena_luck_correction.py::replay_game`, Replayer auf `PyGame` mit `game_seed`). Vor jedem
Steinzug wird die Stellung festgehalten; legt der gespielte Zug Steine auf die Strafleiste oder nimmt er
den Startspielerstein, wird JEDER erlaubte Steinzug auf einer Kopie der Stellung ausgefuehrt und seine
Strafleisten-Kosten gelesen.

Kosten eines Zugs = Zuwachs der Leistenstrafe (1, 3, 6, 10 Punkte bei 1 bis 4 belegten Feldern,
docs/engine_manual.md "Round-End Settlement"); Steine jenseits des vierten Felds kosten nichts.

Klassen je Zug mit Kosten:
- forced:          kein erlaubter Steinzug kostet weniger, und kein anderer Zug (Platte, Chip) ist erlaubt
- only_other_move: kein Steinzug kostet weniger, aber eine Platte oder ein Chip waere erlaubt gewesen
- cheaper_exists:  ein Steinzug mit weniger, aber nicht null Kosten war erlaubt
- free_exists:     ein Steinzug ganz ohne Kosten war erlaubt

Spalten der Ausgabe je Brett: Zuege, Kosten in Punkten, Anteil an den Kosten, vermeidbare Kosten, davon
Kosten aus Zuegen direkt auf die Strafleiste und aus Ueberlauf eines Reihenzugs, Anteil der Zuege unter
den letzten zwei eigenen Steinzuegen der Runde, Anteil aus dem Mondbereich.

GRENZE DER LESUNG: das ist EIN Halbzug Vorausschau. "Vermeidbar" heisst nicht "Fehler": ein Ueberlauf
macht immer eine Reihe voll, und ein straffreier Zug kann spaeter mehr kosten. Die Summe
(gespielte Kosten minus billigster Steinzug) ist darum eine OBERGRENZE des am Zug Vermeidbaren.

Aufruf:
    python -X utf8 -u tools/probes/arena_forced_floor_share.py --artifact <arena.json> [--artifact ...]
        [--workers 4] [--limit N] [--out ergebnis.json]
"""
from __future__ import annotations

import argparse
import json
import multiprocessing
import os
import pathlib
import re
import statistics
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

FLOOR_COST = (0, 1, 3, 6, 10)
START_STONE_COST = 2
CLASSES = ("forced", "only_other_move", "cheaper_exists", "free_exists")
# Diagnosezeilen der Suche im Partie-Log (z.B. "[R5] [node_sims] p0 cfg ...", "[R5] [tiling_s0] ..."): keine Zuege.
DIAGNOSTIC_LINE = re.compile(r"^\[R\d+\] \[[a-z0-9_]+\] ")

_W: dict = {}


def floor_cost(tile_count: int) -> int:
    return FLOOR_COST[min(tile_count, 4)]


class _FloorProbeGame:
    """Duenne Huelle um die Partie des Replayers: schreibt je Steinzug einen Datensatz."""

    def __init__(self, inner, owner):
        self._inner = inner
        self._owner = owner

    def __getattr__(self, name):
        attr = getattr(self._inner, name)
        if name != "apply_stone":
            return attr

        def wrapper(source, color, row, factory_id=None, moon_order=None):
            pre = json.loads(self._inner.state_json())
            pre_exact = self._inner.state_json_exact()
            result = attr(source, color, row, factory_id, moon_order)
            post = json.loads(self._inner.state_json())
            self._owner.stone_records.append(build_stone_record(pre, pre_exact, post, source, row))
            return result

        return wrapper


def build_stone_record(pre: dict, pre_exact: str, post: dict, source: str, row: int) -> dict:
    player = pre["current_player"]
    before, after = pre["players"][player], post["players"][player]
    tiles_before, tiles_after = len(before["floor"]), len(after["floor"])
    cost = floor_cost(tiles_after) - floor_cost(tiles_before)
    took_start_stone = bool(after["marker"]) and not bool(before["marker"])
    record = {"round": pre["round"], "player": player, "moon": "MOON" in source, "direct": row < 0,
              "floor_tiles": tiles_after - tiles_before, "cost": cost, "start_stone": took_start_stone}
    if cost == 0 and not took_start_stone:
        return record

    mosaic_rust = _W["mr"]
    seen = set()
    alternatives = []
    for move in pre["valid_moves"]:
        if move["type"] != "stone":
            continue
        key = (move["source"], move.get("factory_id"), move["color"], move["row"])
        if key in seen:      # dieselbe Nahme mit anderer Mond-Reihenfolge: gleiche Strafleiste
            continue
        seen.add(key)
        clone = mosaic_rust.PyGame.from_state_json_exact(pre_exact, 0)
        clone.apply_stone(move["source"], move["color"], move["row"], move.get("factory_id"), move.get("moon_order"))
        result = json.loads(clone.state_json())["players"][player]
        alternatives.append((floor_cost(len(result["floor"])) - floor_cost(tiles_before),
                             bool(result["marker"]) and not bool(before["marker"])))
    other_types = sorted({move["type"] for move in pre["valid_moves"]} - {"stone"})
    record["alternatives"] = len(alternatives)
    record["min_cost"] = min(c for c, _ in alternatives)
    record["other_moves"] = other_types
    # Startspielerstein: gab es einen Steinzug OHNE ihn, der die Leiste nicht staerker belastet?
    record["start_stone_avoidable"] = took_start_stone and any(not s and c <= cost for c, s in alternatives)
    if cost > 0:
        if record["min_cost"] == 0:
            record["class"] = "free_exists"
        elif record["min_cost"] < cost:
            record["class"] = "cheaper_exists"
        elif other_types:
            record["class"] = "only_other_move"
        else:
            record["class"] = "forced"
    return record


def _worker_init():
    os.environ.setdefault("MOSAIC_ENTITY_NATIVE", "1")
    import mosaic_rust  # noqa: WPS433 -- erst nach dem Env-Knopf laden
    import analyze_game_log as agl
    import arena_luck_correction as alc

    base = alc._make_replayer_class(agl)

    class FloorProbeReplayer(base):
        def __init__(self, *a, **kw):
            self.stone_records: list[dict] = []
            super().__init__(*a, **kw)
            self.g = _FloorProbeGame(self.g, self)

    agl.Replayer = FloorProbeReplayer
    alc._W.update({"mr": mosaic_rust, "agl": agl})
    _W.update({"mr": mosaic_rust, "alc": alc})


def _replay_one(task):
    index, game = task
    cpu_started = time.process_time()
    game = dict(game, log=[line for line in game["log"] if not DIAGNOSTIC_LINE.match(line)])
    rep, complete, attempts, reach, divergence = _W["alc"].replay_game(game)
    records = list(rep.stone_records)
    # letzte zwei eigene Steinzuege je Runde markieren
    by_round: dict = {}
    for i, r in enumerate(records):
        by_round.setdefault((r["round"], r["player"]), []).append(i)
    for idxs in by_round.values():
        for i in idxs[-2:]:
            records[i]["last_two"] = True
    return {"index": index, "complete": complete, "attempts": attempts, "cpu_s": time.process_time() - cpu_started,
            "side_names": game["side_names"], "records": records, "total_floor": game.get("total_floor"),
            "divergence": None if complete else str(divergence)[:200]}


def summarize(results: list[dict], side: str) -> dict:
    """Kennwerte einer Seite. Grundmenge: Bretter dieser Seite in vollstaendig nachgespielten Partien."""
    boards = 0
    cost_per_board = []
    excess_per_board = []
    logged_floor_points = []   # `total_floor` des Artefakts: Leistenpunkte der Partie ohne Startspielerstein
    totals = {c: {"moves": 0, "cost": 0, "excess": 0, "direct": 0, "direct_cost": 0, "last_two": 0, "moon": 0}
              for c in CLASSES}
    by_round = {r: {"cost": 0, "excess": 0} for r in range(1, 6)}
    stone = {"taken": 0, "avoidable": 0}
    stone_by_round = {r: [0, 0] for r in range(1, 6)}
    stone_moves = 0
    for res in results:
        if not res["complete"]:
            continue
        player = res["side_names"].index(side)
        boards += 1
        cost = excess = 0
        for r in res["records"]:
            if r["player"] != player:
                continue
            stone_moves += 1
            if r["start_stone"]:
                stone["taken"] += 1
                stone["avoidable"] += bool(r.get("start_stone_avoidable"))
                stone_by_round[r["round"]][0] += 1
                stone_by_round[r["round"]][1] += bool(r.get("start_stone_avoidable"))
            if r["cost"] <= 0:
                continue
            t = totals[r["class"]]
            e = r["cost"] - r["min_cost"]
            t["moves"] += 1
            t["cost"] += r["cost"]
            t["excess"] += e
            t["direct"] += r["direct"]
            t["direct_cost"] += r["cost"] if r["direct"] else 0
            t["last_two"] += bool(r.get("last_two"))
            t["moon"] += r["moon"]
            by_round[r["round"]]["cost"] += r["cost"]
            by_round[r["round"]]["excess"] += e
            cost += r["cost"]
            excess += e
        cost_per_board.append(cost)
        if res.get("total_floor"):
            logged_floor_points.append(res["total_floor"][player])
        excess_per_board.append(excess)

    def mean_se(values):
        if len(values) < 2:
            return (values[0] if values else float("nan")), float("nan")
        return statistics.fmean(values), statistics.stdev(values) / len(values) ** 0.5

    return {
        "side": side, "boards": boards, "stone_moves_per_board": stone_moves / boards if boards else None,
        "cost_per_board": mean_se(cost_per_board), "excess_per_board": mean_se(excess_per_board),
        "logged_floor_points_per_board": statistics.fmean(logged_floor_points) if logged_floor_points else None,
        "classes": {c: {k: v / boards for k, v in t.items()} for c, t in totals.items()} if boards else {},
        "by_round": {r: {k: v / boards for k, v in d.items()} for r, d in by_round.items()} if boards else {},
        "start_stone_per_board": {k: v / boards for k, v in stone.items()} if boards else {},
        "start_stone_by_round": {r: {"taken": a / boards, "avoidable": b / boards} for r, (a, b) in stone_by_round.items()}
        if boards else {},
    }


def print_summary(s: dict):
    print(f"\n== {s['side']}: {s['boards']} Bretter, {s['stone_moves_per_board']:.1f} Steinzuege je Brett")
    cost, cost_se = s["cost_per_board"]
    excess, excess_se = s["excess_per_board"]
    print(f"  Leistenkosten aus Steinzuegen je Brett: {cost:.2f} (SE {cost_se:.2f}) Punkte")
    print(f"  davon am Zug vermeidbar (Obergrenze, ein Halbzug): {excess:.2f} (SE {excess_se:.2f}) Punkte "
          f"= {excess / cost:.0%}" if cost else "")
    logged = s["logged_floor_points_per_board"]
    if logged is not None:
        print(f"  Leistenpunkte laut Artefakt (total_floor): {logged:.2f}; Rest ausserhalb der Steinzuege {logged - cost:.2f}")
    print(f"  {'Klasse':16s} {'Zuege':>6s} {'Kosten':>7s} {'Anteil':>7s} {'vermeidb.':>9s} {'dav. direkt':>11s} {'Ueberlauf':>9s} {'letzte 2':>8s} {'Mond':>6s}")
    for c in CLASSES:
        t = s["classes"][c]
        share = t["cost"] / cost if cost else float("nan")
        frac = (lambda k: t[k] / t["moves"] if t["moves"] else float("nan"))
        print(f"  {c:16s} {t['moves']:6.2f} {t['cost']:7.2f} {share:7.0%} {t['excess']:9.2f} "
              f"{t['direct_cost']:11.2f} {t['cost'] - t['direct_cost']:9.2f} {frac('last_two'):8.0%} {frac('moon'):6.0%}")
    print("  je Runde Kosten / vermeidbar: "
          + "  ".join(f"R{r} {d['cost']:.2f}/{d['excess']:.2f}" for r, d in s["by_round"].items()))
    st = s["start_stone_per_board"]
    print(f"  Startspielerstein je Brett genommen {st['taken']:.2f}, davon im selben Zug vermeidbar {st['avoidable']:.2f}; je Runde "
          + "  ".join(f"R{r} {d['taken']:.2f}/{d['avoidable']:.2f}" for r, d in s["start_stone_by_round"].items()))


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--artifact", action="append", required=True)
    parser.add_argument("--workers", type=int, default=4)
    parser.add_argument("--limit", type=int, default=None, help="nur die ersten N Partien je Artefakt")
    parser.add_argument("--out")
    args = parser.parse_args()
    started_wall = time.time()
    worker_cpu = 0.0
    output = {"probe": "arena_forced_floor_share", "arenas": []}
    for path in args.artifact:
        data = json.load(open(path, encoding="utf-8"))
        games = data["games"][: args.limit] if args.limit else data["games"]
        sides = games[0]["side_names"]
        print(f"# {os.path.basename(path)}: {len(games)} Partien, Seiten {sides}", flush=True)
        results = []
        ctx = multiprocessing.get_context("spawn")
        with ctx.Pool(args.workers, initializer=_worker_init) as pool:
            for done, res in enumerate(pool.imap_unordered(_replay_one, list(enumerate(games)), chunksize=2), 1):
                results.append(res)
                if done % 25 == 0 or done == len(games):
                    complete = sum(r["complete"] for r in results)
                    print(f"  {done}/{len(games)} Partien nachgespielt, {complete} vollstaendig, "
                          f"{time.time() - started_wall:.0f} s", flush=True)
        results.sort(key=lambda r: r["index"])
        worker_cpu += sum(r["cpu_s"] for r in results)
        complete = sum(r["complete"] for r in results)
        print(f"  vollstaendig nachgespielt: {complete} von {len(results)} Partien "
              f"(unvollstaendige zaehlen nicht mit)")
        summaries = [summarize(results, side) for side in sides]
        for s in summaries:
            if s["boards"]:
                print_summary(s)
        output["arenas"].append({"artifact": os.path.basename(path), "games": len(results), "complete": complete,
                                 "sides": summaries,
                                 "incomplete": [{"index": r["index"], "divergence": r["divergence"]}
                                                for r in results if not r["complete"]][:20]})
    wall = time.time() - started_wall
    total_games = sum(a["games"] for a in output["arenas"])
    output["laufzeit"] = {"wanduhr_s": round(wall, 1), "cpu_s": round(worker_cpu, 1),
                          "threads": args.workers, "s_je_partie": round(wall / total_games, 3) if total_games else None}
    print(f"\nLaufzeit {wall:.0f} s Wanduhr, {args.workers} Prozesse, {output['laufzeit']['s_je_partie']} s je Partie")
    if args.out:
        with open(args.out, "w", encoding="utf-8") as handle:
            json.dump(output, handle, indent=1, ensure_ascii=False)
        print(f"geschrieben: {args.out}")


if __name__ == "__main__":
    main()
