# -*- coding: utf-8 -*-
"""Gegner der Stufe 1: der eingefrorene Elo-Anker, Zug fuer Zug abgefragt.

Nutzer-Entscheid 2026-12-28 (`PREREG_difficulty_levels.md` par.25). Die lebende Heuristik wird weiterentwickelt und spielt
laengst anders als der Anker, an dem die 1000 der Leiter haengen. Das Wheel des Ankers ist aelter als der Server und
kann eine Partie nicht fuehren. Darum laeuft die Partie in der lebenden Engine, und der Anker bekommt nur die Stellung
und nennt seinen Zug: derselbe Aufbau wie in den Messungen (`tools/frozen_referee_match.py` mit
`tools/frozen_champion_worker.py`), dieselbe Suchmenge, dasselbe `C_PUCT`.

Einen Stapelzug entscheidet der Anker nur im Ansatz ("vom Stapel ziehen"); wie oft gezogen, welche Platte wohin gelegt
wird, rechnet in den Messungen die lebende Engine (`RefereeGame.drafting_apply_external`). So auch hier.
"""
from __future__ import annotations

import json
from pathlib import Path

import play_engine
from level_player import LevelPlayer, play_parts, temp_spec_file

ANCHOR = "hv1_anchor_seg2"
C_PUCT = 0.3


class AnchorPlayer(LevelPlayer):
    def __init__(self, live, models_dir: Path, sims: int, seed: int):
        engine, spec = play_engine.heuristic_engine(ANCHOR, models_dir)
        self._mr = live
        self.sims = sims
        self._seed = seed
        self._decisions = 0
        with temp_spec_file(spec) as path:
            self._worker = engine.FrozenWorkerEngine(None, path, True)

    def _start_placement(self, game, player: int) -> dict:
        # Das alte Wheel kennt keine Suchmenge fuer die Startsetzung.
        return json.loads(self._worker.start_placement(game.state_json_exact(), player, game.seed()))

    def next_seed(self) -> int:
        self._decisions += 1
        return self._seed + self._decisions

    # ── Drafting ────────────────────────────────────────────────────────────
    def decide(self, game) -> tuple[list[dict], dict]:
        """Teilentscheide des Zugs und der Folgezustand der Kopie; ein Stapelzug steht als EIN Teilzug `dome_stack_peek`."""
        state = json.loads(game.state_json_exact())
        state["extended_action_nodes_exact"] = [False, False]
        state["stack_stop_node_exact"] = [False, False]
        parts = []
        while True:
            text = json.dumps(state)
            action = json.loads(self._worker.choose(text, self.sims, C_PUCT, self.next_seed()))["action"]
            out = json.loads(self._mr.apply_action_states_json_batch([text], [json.dumps(action)], 1)[0])
            if "error" in out:
                raise RuntimeError(f"Teilzug {action} nicht anwendbar: {out['error']}")
            parts.append(action)
            state = out["state"]
            if not any((state.get("pending_stage") or {}).values()):
                return parts, state

    def step(self, game) -> dict:
        """Ein Zug der Partie im Drafting, Rueckgabe wie `LevelPlayer.step`."""
        before = json.loads(game.state_json_exact())
        parts, after = self.decide(game)
        if parts[0]["type"] == "dome_stack_peek":
            game.set_stack_stop_node(before["current_player"], False)
            draws, move = _stack_choice(self._mr, {**before, "stack_stop_node_exact": [False, False]}, after)
            _draw_and_choose(game, draws, move["chosen_id"], (move["slot_row"], move["slot_col"]), move["rotation"])
            return move
        return play_parts(game, before, parts)

    # ── Tiling ──────────────────────────────────────────────────────────────
    def tiling_step(self, game) -> dict:
        player = game.current_player()
        step = json.loads(self._worker.tiling(game.state_json_exact()))
        kind = step["type"]
        if kind == "place":
            game.apply_tiling(player, step["pattern_row"], step["slot_row"], step["slot_col"], step["space_index"])
            return {**step, "type": "tiling"}
        if kind == "chips":
            game.apply_tiling_chips_with(player, step["row"], step["chips"])
            return {"type": "use_chips", "pattern_row": step["row"]}
        if kind == "end":
            game.end_tiling(player)
            return {"type": "end_tiling"}
        raise RuntimeError(f"Unbekannter Tiling-Schritt des Ankers: {step}")


def _slots(player: dict) -> dict:
    return {(r, c): slot["id"] for r, row in enumerate(player["dome_grid"]) for c, slot in enumerate(row) if slot}


def _position(state_json: str) -> dict:
    """Stellung ohne Log und ohne das Tor des Stapelzugs (die Partie und die Kopie setzen es verschieden)."""
    ignored = ("log", "log_exact", "scoring_confirmed", "stack_stop_node_exact", "extended_action_nodes_exact")
    return {k: v for k, v in json.loads(state_json).items() if k not in ignored}


def _stack_choice(live, before: dict, after: dict) -> tuple[int, dict]:
    """(Zahl der gezogenen Platten, Wahl), die von `before` genau zu `after` fuehrt. Der Folgezustand nennt Platte und Feld;
    Drehung und Zahl der Ziehungen findet das Nachspielen auf Kopien."""
    player = before["current_player"]
    old, new = _slots(before["players"][player]), _slots(after["players"][player])
    (slot,) = new.keys() - old.keys()
    target, start = _position(json.dumps(after)), json.dumps(before)
    for draws in range(1, before["dome_stack_count"] + 1):
        for rotation in (0, 90, 180, 270):
            copy = live.PyGame.from_state_json_exact(start, 0)
            choice = _draw_and_choose(copy, draws, new[slot], slot, rotation)
            if choice is not None and _position(copy.state_json_exact()) == target:
                return draws, choice
    raise RuntimeError(f"Stapelzug des Ankers nicht nachspielbar: Platte {new[slot]} auf {slot}")


def _draw_and_choose(game, draws: int, tile_id: int, slot: tuple[int, int], rotation: int) -> dict | None:
    """None, wenn die Platte nach `draws` Ziehungen noch nicht dabei ist (nur auf Kopien moeglich)."""
    for _ in range(draws):
        game.apply_dome_stack_peek()
    drawn = [t["id"] for t in json.loads(game.state_json_exact())["pending_stack_draw"]]
    if tile_id not in drawn:
        return None
    rest = [i for i in drawn if i != tile_id]
    game.apply_dome_stack_choose(tile_id, slot[0], slot[1], rotation, rest)
    return {"type": "dome_stack", "chosen_id": tile_id, "slot_row": slot[0], "slot_col": slot[1], "rotation": rotation,
            "return_order": rest}
