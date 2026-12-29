# -*- coding: utf-8 -*-
"""Netz-Gegner einer Schwierigkeitsstufe: Startsetzung und Spiel OHNE Suche auf dem Arena-Weg.

Anlass (`PREREG_difficulty_levels.md` par.18): zwei Stufen spielen den wahrscheinlichsten Zug ihres Netzes, Spec-Feld
`prior_only_rounds`. Dieses Feld liest nur `net_search_drafting_action` (Arena), nicht der GUI-Einstieg
`PyGame.ai_step_net_json`; eine Suchmenge von 0 oder 1 dort ist KEIN Ersatz (0 findet keinen Zug, 1 waehlt einen
beliebigen von vier Kandidaten, gemessen 2026-12-27, Prereg par.22).

Darum entscheidet hier `mosaic_rust.FrozenWorkerEngine`, derselbe Einstieg wie im Referee der Arenen, auf einer KOPIE der
Stellung. Er entscheidet Teilzug fuer Teilzug (Platte, Drehung, Mondstapel, Rueckgabe); die Partie fuehrt das Ergebnis
als EINEN Zug ueber dieselben `apply_*`-Funktionen aus wie einen Menschenzug. Zustand, Zufallsfolge und Log der Partie
bleiben damit in der Engine.

Netz und Suche rechnen in der Engine des Netzes (`play_engine.py`), die Partie laeuft in der lebenden (par.26). Startsetzung
und Legen laufen fuer ALLE Netz-Stufen hier, Drafting mit Suche in `search_player.py`. `PyGame.ai_start_tile_json` taugt fuer
die Startsetzung nicht: es liest seine Konfiguration aus der Umgebung, dort steht die Spec des Champions, nicht die von Tessa.
"""
from __future__ import annotations

import json
import os
import tempfile
from contextlib import contextmanager
from pathlib import Path

C_PUCT = 1.5


@contextmanager
def temp_spec_file(spec: dict):
    """Die Engine liest Specs nur aus Dateien; die Datei lebt so lange wie der `with`-Block."""
    fd, name = tempfile.mkstemp(prefix="mosaic_level_", suffix=".spec.json")
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as f:
            json.dump(spec, f)
        yield name
    finally:
        os.unlink(name)


class LevelPlayer:
    """Haelt Netz und Spec einer Stufe fuer eine Partie. "Ohne Suche" steht in der Spec (`prior_only_rounds`).
    `engine_module` nennt die Zuege, `live` ist die Engine der Partie (ohne Angabe dieselbe)."""

    def __init__(self, engine_module, model_path: Path, spec_path: str, sims: int, seed: int, live=None):
        self._mr = live or engine_module
        self.sims = sims
        self._seed = seed
        self._decisions = 0
        self._worker = engine_module.FrozenWorkerEngine(str(model_path), str(spec_path))

    # ── Startsetzung ────────────────────────────────────────────────────────
    def place_start_tile(self, game, player: int) -> dict:
        p = self._start_placement(game, player)
        game.apply_start_tile(player, p["tile_id"], p["row"], p["col"], p["rot"])
        return {"type": "dome", "tile_id": p["tile_id"], "slot_row": p["row"], "slot_col": p["col"],
                "rotation": p["rot"], "is_start": True,
                "description": f"Startkachel #{p['tile_id']} → ({p['row']},{p['col']}) {p['rot']}°"}

    def _start_placement(self, game, player: int) -> dict:
        return json.loads(self._worker.start_placement(game.state_json_exact(), player, game.seed(), self.sims))

    # ── Drafting ────────────────────────────────────────────────────────────
    def _set_gates(self, state: dict, seat: int) -> None:
        """Teilzuege als eigene Entscheide: nur fuer den Spieler am Zug."""
        gates = [i == seat for i in (0, 1)]
        state["extended_action_nodes_exact"] = gates
        state["stack_stop_node_exact"] = gates

    def _choose(self, state_text: str) -> dict:
        self._decisions += 1
        return json.loads(self._worker.choose(state_text, self.sims, C_PUCT, self._seed + self._decisions))["action"]

    def decide(self, game) -> tuple[list[dict], dict]:
        """Teilentscheide des anstehenden Zugs und der Folgezustand der Kopie."""
        state = json.loads(game.state_json_exact())
        self._set_gates(state, game.current_player())
        parts = []
        while True:
            text = json.dumps(state)
            action = self._choose(text)
            out = json.loads(self._mr.apply_action_states_json_batch([text], [json.dumps(action)], 1)[0])
            if "error" in out:
                raise RuntimeError(f"Teilzug {action} nicht anwendbar: {out['error']}")
            parts.append(action)
            state = out["state"]
            # Offene Drehung, Mondstapel- oder Rueckgabewahl gehoert noch zu diesem Zug.
            if not any((state.get("pending_stage") or {}).values()):
                return parts, state

    def step(self, game) -> dict:
        """Spielt einen Zug der Partie und gibt ihn im Schema von `ai_step_net_json` (`action.move`) zurueck."""
        before = json.loads(game.state_json_exact())
        if not before.get("pending_stack_draw"):  # mitten im Stapelzug laesst die Engine das Tor nicht umschalten
            game.set_stack_stop_node(game.current_player(), True)
        parts, _ = self.decide(game)
        return play_parts(game, before, parts)

    # ── Tiling ──────────────────────────────────────────────────────────────
    def tiling_step(self, game) -> dict:
        """Ein Schritt des Legens, Rueckgabe wie `action.move` von `ai_step_net_json`."""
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
        raise RuntimeError(f"Unbekannter Schritt beim Legen: {step}")


def play_parts(game, before: dict, parts: list[dict]) -> dict:
    """Fuehrt die Teilentscheide als EINEN Zug der Partie aus; `before` ist die Stellung davor."""
    move = dict(parts[0])
    kind = move["type"]
    rotation = next((p["rotation"] for p in parts if p["type"] == "dome_rotation"), 0)
    if kind == "stone":
        move["moon_order"] = _moon_order(move["moon_order"], [p["color"] for p in parts if p["type"] == "moon_top"])
        game.apply_stone(move["source"], move["color"], move["row"], move["factory_id"], move["moon_order"])
    elif kind == "dome_display":
        move["rotation"] = rotation
        game.apply_dome(move["tile_id"], move["slot_row"], move["slot_col"], rotation)
    elif kind == "dome_stack_peek":
        game.apply_dome_stack_peek()
    elif kind == "dome_stack_stop":
        game.apply_dome_stack_stop()
    elif kind == "dome_stack":
        move["rotation"] = rotation
        first = next((p["draw_index"] for p in parts if p["type"] == "return_first"), None)
        if first is not None:
            move["return_order"] = _return_order(before, move["chosen_id"], first)
        game.apply_dome_stack_choose(move["chosen_id"], move["slot_row"], move["slot_col"], rotation,
                                     move["return_order"])
    elif kind == "bonus_chip":
        game.apply_bonus_chip(move["factory_id"])
    elif kind == "pass":
        game.apply_pass()
    else:
        raise RuntimeError(f"Unbekannter Zug ohne Suche: {move}")
    return move


def _moon_order(rest: list[str], top_down: list[str]) -> list[str]:
    """Reststeine von unten nach oben: `top_down` nennt die gewaehlten von oben (`PendingMoonOrder`)."""
    bottom = list(rest)
    for color in top_down:
        bottom.remove(color)
    return bottom + top_down[::-1]


def _return_order(state: dict, chosen_id: int, first: int) -> list[int]:
    """Rueckgabe wie `Action::ChooseReturnFirst`: gewaehlte Platte zuerst, der Rest in Ziehreihenfolge."""
    ids = [t["tile_id"] if "tile_id" in t else t["id"] for t in state["pending_stack_draw"]]
    ids.remove(chosen_id)
    return [ids[first]] + [t for i, t in enumerate(ids) if i != first]
