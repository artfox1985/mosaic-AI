# -*- coding: utf-8 -*-
"""Runde 5 exakt: ab welchem Halbzug loesbar, und was verschenkt das Netz dort?

`evaluations/PREREG_r5_exact_endgame.md` par.2. Stellungen aus dem Replay eines Arena-Logs, je Partie rueckwaerts
vom Rundenende. "Exakt" = der iterative Loeser der installierten Engine kehrt unter dem Knotenbudget zurueck (dann
lief jeder Pfad bis zum Rundenende). Verlust = exakter Wert der Stellung minus exakter Wert des Netzzugs, in Punkten
Endmarge aus Sicht des Ziehenden; Chip-Ausgaenge wie `round5.rs::action_outcomes`.

Aufruf:
    python -X utf8 -u tools/probes/r5_exact_endgame_probe.py --games 40 --out evaluations/artifacts/<name>.json
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
import pathlib
import random
import sys
import time

os.environ["MOSAIC_ENTITY_NATIVE"] = "1"

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
for _path in (ROOT, ROOT / "tools", ROOT / "tools" / "probes"):
    if str(_path) not in sys.path:
        sys.path.insert(0, str(_path))

import mosaic_rust  # noqa: E402
import analyze_game_log as agl  # noqa: E402
import arena_forced_floor_share as floor_share  # noqa: E402
import arena_luck_correction as alc  # noqa: E402
from level_player import temp_spec_file  # noqa: E402

DEFAULT_ARTIFACT = ("evaluations/artifacts/"
                    "g4_promotion_t164_p2_g4-b20s2-env00_vs_g3-b31s1_s20261510_fixed200.json")
MODEL = "models/frozen_champions/g4-b20s2/model.onnx"
SPEC = "models/frozen_champions/g4-b20s2/spec.json"
# Traeger fuer den Loeser-Einstieg: er verlangt ein geladenes Netz, wertet es in Runde 5 aber nicht aus.
# Ein kleines Netz laedt je Stellung viermal schneller als das des Champions.
CARRIER_MODEL = "models/alphazero_probe-s3-new.onnx"
C_PUCT = 1.5
NET_SIMS = 400
CROSS_CHECK_MAX_MOVES = 5
TOLERANCE = 1e-6


class Unsolved(Exception):
    """Eine benoetigte Teilstellung liess sich im Budget nicht exakt rechnen."""


class _Recorder:
    """Haelt je Runde-5-Draftingzug den exakten Zustand davor fest."""

    def __init__(self, inner, records):
        self._inner = inner
        self._records = records

    def __getattr__(self, name):
        attr = getattr(self._inner, name)
        if name not in ("apply_stone", "apply_bonus_chip", "apply_pass"):
            return attr

        def wrapper(*args, **kwargs):
            if self._inner.round_number() != 5:
                return attr(*args, **kwargs)
            before = self._inner.state_json_exact()
            result = attr(*args, **kwargs)
            self._records.append(before)
            return result

        return wrapper


def r5_positions(game: dict) -> list[str] | None:
    lines = [line for line in game["log"] if not floor_share.DIAGNOSTIC_LINE.match(line)]
    rep, complete, _attempts, _reach, _divergence = alc.replay_game(dict(game, log=lines))
    return rep.r5_records if complete else None


def install_replayer() -> None:
    """`alc.replay_game` baut seinen Replayer ueber `agl.Replayer`; dort haengt die Aufzeichnung."""
    alc._W.update({"mr": mosaic_rust, "agl": agl})
    base = alc._make_replayer_class(agl)

    class Recording(base):
        def __init__(self, *a, **kw):
            self.r5_records: list[str] = []
            super().__init__(*a, **kw)
            self.g = _Recorder(self.g, self.r5_records)

    agl.Replayer = Recording


def _describes(entry: dict, move: dict) -> bool:
    """Passt der Loeser-Eintrag (nur Beschreibungstext) zum Zug? Fuer rundenbeendende Zuege eindeutig genug."""
    if entry["type"] != move["type"]:
        return False
    if move["type"] == "bonus_chip":
        return entry["description"] == f"Bonuschip F{move['factory_id']}"
    if move["type"] == "pass":
        return True
    target = "Strafleiste" if move["row"] < 0 else f"Reihe {move['row'] + 1}"
    return f"Stein {move['color']} " in entry["description"] and f"→ {target}" in entry["description"]


class Solver:
    def __init__(self, budget: int, solver_spec: str, champion_spec: str):
        self.budget = budget
        self.solver_spec = solver_spec
        self.carrier = CARRIER_MODEL if os.path.exists(CARRIER_MODEL) else MODEL
        self.worker = mosaic_rust.FrozenWorkerEngine(MODEL, champion_spec)
        self.cache: dict[str, float] = {}
        self.nodes = 0

    def analysis(self, state_exact: str) -> dict:
        game = mosaic_rust.PyGame.from_state_json_exact(state_exact, 1)
        game.load_net(self.carrier)
        game.load_search_spec(self.solver_spec)
        out = json.loads(game.ai_debug_net_json(NET_SIMS, C_PUCT))
        if out.get("algorithm") != "alphabeta_round5_iterative":
            raise RuntimeError(f"nicht der Loeser: {out.get('algorithm')}")
        self.nodes += out["node_visits"]
        return out

    def valid_moves(self, state_exact: str) -> list[dict]:
        state = json.loads(mosaic_rust.PyGame.from_state_json_exact(state_exact, 1).state_json())
        moves = state["valid_moves"]
        if not moves and state["phase"] == "drafting":
            # Die Zugliste der Oberflaeche fuehrt "Pass" nicht; der Loeser zaehlt ihn als Zug.
            if not state["can_pass"]:
                raise RuntimeError("Drafting ohne Zug und ohne Pass")
            moves = [{"type": "pass"}]
        return moves

    def value(self, state_exact: str) -> float:
        """Exakter Wert aus Sicht des am Zug befindlichen Spielers."""
        if state_exact in self.cache:
            return self.cache[state_exact]
        moves = self.valid_moves(state_exact)
        if len(moves) == 1:
            # Ein einziger Zug: der Loeser gibt nur den statischen Wert zurueck, also selbst weitergehen.
            result = self.move_value(state_exact, moves[0])
        else:
            out = self.analysis(state_exact)
            if out["node_visits"] >= self.budget:
                raise Unsolved
            result = max(m["ab_value"] for m in out["moves"])
        self.cache[state_exact] = result
        return result

    def apply(self, state_exact: str, move: dict) -> str:
        game = mosaic_rust.PyGame.from_state_json_exact(state_exact, 1)
        kind = move["type"]
        if kind == "stone":
            game.apply_stone(move["source"], move["color"], move["row"], move.get("factory_id"), move.get("moon_order"))
        elif kind == "bonus_chip":
            game.apply_bonus_chip(move["factory_id"])
        elif kind == "pass":
            game.apply_pass()
        else:
            raise RuntimeError(f"unerwarteter Zug in Runde 5: {move}")
        return game.state_json_exact()

    def terminal_value(self, state_exact: str, move: dict) -> float:
        """Wert eines rundenbeendenden Zugs aus dem Loeser selbst, nie durch Ausspielen.

        Der Blattwert legt jede Seite auf Rundenpunkte PLUS Wertungsplatten; das Ausspielen ueber `ai_step_net_json`
        legt nur auf Rundenpunkte und ergibt andere Margen. Beendet ein Zug das Drafting, tun es alle Zuege der
        Stellung, und der Loeser gibt fuer jeden den Blattwert (Erwartung ueber die Chips) ohne Suche zurueck.
        """
        out = self.analysis(state_exact)
        if out["node_visits"] != 0:
            raise RuntimeError("Loeser hat an einer Rundenend-Stellung gesucht")
        values = {entry["ab_value"] for entry in out["moves"] if _describes(entry, move)}
        if len(values) != 1:
            raise RuntimeError(f"Zug nicht eindeutig im Loeser-Ergebnis: {move}")
        return values.pop()

    def chip_worlds(self, state_exact: str, move: dict) -> list[tuple[float, str]]:
        """Welche verdeckten Chips beim Aufdecken dort liegen koennen (Spiegel von `action_outcomes`)."""
        before = json.loads(state_exact)
        after = json.loads(self.apply(state_exact, move))
        hidden = [i for i, f in enumerate(before["factories"]) if f.get("bonus_chip") and not f["chip_revealed"]]
        revealed = [i for i in hidden if after["factories"][i]["chip_revealed"]]
        if not revealed or len(hidden) <= 1:
            return [(1.0, state_exact)]
        worlds = [(1.0, before)]
        for factory in revealed:
            total = len(hidden)
            following = []
            for weight, world in worlds:
                groups: dict[tuple, list] = {}
                for i in hidden:
                    colors = tuple(world["factories"][i]["bonus_chip"]["colors"])
                    groups.setdefault(colors, []).append(i)
                for members in groups.values():
                    variant = json.loads(json.dumps(world))
                    source = members[0]
                    a, b = variant["factories"][factory], variant["factories"][source]
                    a["bonus_chip"], b["bonus_chip"] = b["bonus_chip"], a["bonus_chip"]
                    following.append((weight * len(members) / total, variant))
            worlds = following
            hidden = [i for i in hidden if i != factory]
        return [(w, json.dumps(world)) for w, world in worlds]

    def move_value(self, state_exact: str, move: dict) -> float:
        """Exakter Erwartungswert eines Zugs aus Sicht des Ziehenden."""
        mover = json.loads(state_exact)["current_player"]
        if json.loads(self.apply(state_exact, move))["phase"] != "drafting":
            return self.terminal_value(state_exact, move)
        total = 0.0
        for weight, world in self.chip_worlds(state_exact, move):
            child = self.apply(world, move)
            sign = 1.0 if json.loads(child)["current_player"] == mover else -1.0
            total += weight * sign * self.value(child)
        return total

    def net_move(self, state_exact: str, seed: int) -> dict:
        return json.loads(self.worker.choose(state_exact, NET_SIMS, C_PUCT, seed))["action"]


def measure_game(solver: Solver, records: list[str], game_index: int) -> list[dict]:
    rows = []
    misses = 0
    for index in range(len(records) - 1, -1, -1):
        state_exact = records[index]
        moves = solver.valid_moves(state_exact)
        if len(moves) < 2:
            continue
        row = {"game": game_index, "remaining": len(records) - index, "moves": len(moves),
               "player": json.loads(state_exact)["current_player"]}
        solver.cache.clear()
        solver.nodes = 0
        started = time.time()
        try:
            out = solver.analysis(state_exact)
            row["root_nodes"] = out["node_visits"]
            if out["node_visits"] >= solver.budget:
                raise Unsolved
            best = max(m["ab_value"] for m in out["moves"])
            chosen = solver.net_move(state_exact, 1000 * game_index + index)
            net = solver.move_value(state_exact, chosen)
            row.update(solved=True, best=best, net=net, loss=best - net, net_type=chosen["type"])
            if len(moves) <= CROSS_CHECK_MAX_MOVES:
                row["cross_check_gap"] = best - max(solver.move_value(state_exact, m) for m in moves)
            misses = 0
        except Unsolved:
            row["solved"] = False
            misses += 1
        row["seconds"] = round(time.time() - started, 2)
        row["total_nodes"] = solver.nodes
        rows.append(row)
        if misses >= 2:
            break
    return rows


def remeasure_game(solver: Solver, records: list[str], rows: list[dict], game_index: int) -> list[dict]:
    """Nur die Netzzuege neu (andere Netz-Spec); exakter Stellungswert `best` kommt aus dem frueheren Lauf."""
    result = []
    for old in rows:
        index = len(records) - old["remaining"]
        state_exact = records[index]
        solver.cache.clear()
        solver.nodes = 0
        row = {key: old[key] for key in ("game", "remaining", "moves", "player", "best")}
        started = time.time()
        chosen = solver.net_move(state_exact, 1000 * game_index + index)
        row["net_seconds"] = round(time.time() - started, 3)
        try:
            net = solver.move_value(state_exact, chosen)
            row.update(solved=True, net=net, loss=old["best"] - net, net_type=chosen["type"])
        except Unsolved:
            row["solved"] = False
        row["seconds"] = round(time.time() - started, 2)
        row["total_nodes"] = solver.nodes
        result.append(row)
    return result


def extension_sha256() -> str:
    """Hash der geladenen Engine-Erweiterung: die Versionsnummer allein unterscheidet zwei Wheels nicht."""
    built = sorted(pathlib.Path(mosaic_rust.__file__).parent.glob("mosaic_rust*.pyd"))
    return hashlib.sha256(built[0].read_bytes()).hexdigest() if built else ""


def lower_priority() -> None:
    """Neben anderer Last: unter normaler Prioritaet (Windows)."""
    if os.name == "nt":
        import ctypes
        kernel = ctypes.windll.kernel32
        kernel.GetCurrentProcess.restype = ctypes.c_void_p
        kernel.SetPriorityClass.argtypes = [ctypes.c_void_p, ctypes.c_uint32]
        kernel.SetPriorityClass(kernel.GetCurrentProcess(), 0x00004000)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--artifact", default=DEFAULT_ARTIFACT)
    parser.add_argument("--games", type=int, default=40)
    parser.add_argument("--skip-games", type=int, default=0)
    parser.add_argument("--budget", type=int, default=500_000)
    parser.add_argument("--seed", type=int, default=20261228)
    parser.add_argument("--out", required=True)
    parser.add_argument("--load-note", default=None,
                        help="Nebenlast beschreiben: markiert die Laufzeiten als gebremst und senkt die Prioritaet")
    parser.add_argument("--net-spec", default=SPEC, help="Spec der Netzsuche, deren Zug bewertet wird")
    parser.add_argument("--reuse", default=None,
                        help="Artefakt eines frueheren Laufs: nur die Netzzuege seiner geloesten Stellungen neu")
    args = parser.parse_args()
    if args.load_note:
        lower_priority()
    install_replayer()

    with open(args.artifact, encoding="utf-8") as handle:
        games = json.load(handle)["games"]
    order = list(range(len(games)))
    random.Random(args.seed).shuffle(order)
    selected = order[args.skip_games:args.skip_games + args.games]

    with open(SPEC, encoding="utf-8") as handle:
        champion = json.load(handle)
    solver_side = dict(champion, r5_net_solver=1, r5_solver_iterative=1, r5_solver_node_budget=args.budget)
    solver_side.pop("r5_net_sims", None)

    with open(args.net_spec, encoding="utf-8") as handle:
        net_side = json.load(handle)
    reused: dict[int, list[dict]] = {}
    if args.reuse:
        with open(args.reuse, encoding="utf-8") as handle:
            for row in json.load(handle)["positions"]:
                if row["solved"]:
                    reused.setdefault(row["game"], []).append(row)

    wall, cpu = time.time(), time.process_time()
    rows: list[dict] = []
    skipped = []
    with temp_spec_file(solver_side) as solver_spec, temp_spec_file(net_side) as champion_spec:
        solver = Solver(args.budget, solver_spec, champion_spec)
        for done, game_index in enumerate(selected, 1):
            records = r5_positions(games[game_index])
            if records is None:
                skipped.append(game_index)
                continue
            new = (remeasure_game(solver, records, reused.get(game_index, []), game_index) if args.reuse
                   else measure_game(solver, records, game_index))
            rows.extend(new)
            solved = [r for r in new if r.get("solved")]
            print(f"Partie {done}/{len(selected)} (#{game_index}): {len(records)} Zuege, {len(solved)} exakt, "
                  f"ab {max((r['remaining'] for r in solved), default=0)} offenen, "
                  f"Verlust {sum(r['loss'] for r in solved):.2f} Pkt, {time.time() - wall:.0f} s", flush=True)
            result = {"prereg": "evaluations/PREREG_r5_exact_endgame.md", "artifact": args.artifact,
                      "model": MODEL, "spec": SPEC, "net_spec": args.net_spec, "reused": args.reuse,
"carrier_model": solver.carrier, "wheel": mosaic_rust.version(),
                      "extension_sha256": extension_sha256(), "budget": args.budget,
                      "seed": args.seed, "net_sims": NET_SIMS, "games_done": done, "games_skipped": skipped,
                      "laufzeit": {"wanduhr_s": round(time.time() - wall, 1),
                                   "cpu_s": round(time.process_time() - cpu, 1), "threads": 1,
                                   "s_je_partie": round((time.time() - wall) / done, 1),
                                   "gebremst": args.load_note},
                      "positions": rows}
            with open(args.out, "w", encoding="utf-8") as handle:
                json.dump(result, handle, indent=1)
    print("fertig", flush=True)


if __name__ == "__main__":
    main()
