# -*- coding: utf-8 -*-
"""Netz-Gegner einer Schwierigkeitsstufe MIT Suche: die eigene Engine des Netzes nennt den Zug, die lebende fuehrt ihn aus.

Anlass (`PREREG_difficulty_levels.md` par.26): die Stufen spielten ganz in der eingefrorenen Engine ihres Netzes und bekamen
Korrekturen an den Spielregeln nicht. Jetzt laeuft jede Partie in der lebenden Engine.

Der Zug kommt aus `FrozenWorkerEngine.choose`, mit demselben Zufall je Entscheid wie vorher `PyGame.ai_step_net_json`.
Analyse und Such-Log fuer den Debugger nennt `choose` nicht. `explain` rechnet sie auf Abruf nach, auf einer Kopie der Stellung;
bei jedem Zug waere das zu teuer, weil jede Kopie das Netz neu laedt.
"""
from __future__ import annotations

import json
from pathlib import Path

import champion_gui_spec as cgs
from level_player import C_PUCT, LevelPlayer, temp_spec_file

_MASK = (1 << 64) - 1
_GAMMA = 0x9E3779B97F4A7C15
_MUL_A, _MUL_B = 0xBF58476D1CE4E5B9, 0x94D049BB133111EB


def _mix(z: int) -> int:
    """Mischschritt von `engine/src/seed_streams.rs::derive_search_seed` (SplitMix64)."""
    z = ((z ^ (z >> 30)) * _MUL_A) & _MASK
    z = ((z ^ (z >> 27)) * _MUL_B) & _MASK
    return z ^ (z >> 31)


def _undo_shift(z: int, shift: int) -> int:
    out = z
    for _ in range(64 // shift):
        out = z ^ (out >> shift)
    return out


def _unmix(z: int) -> int:
    z = _undo_shift(z, 31)
    z = _undo_shift((z * pow(_MUL_B, -1, 1 << 64)) & _MASK, 27)
    return _undo_shift((z * pow(_MUL_A, -1, 1 << 64)) & _MASK, 30)


def derive_search_seed(game_seed: int, index: int) -> int:
    """Nachbau von `seed_streams.rs::derive_search_seed`: Zufall je Entscheid wie in `ai_step_net_json`."""
    return _mix((_mix((game_seed + _GAMMA) & _MASK) + index + _GAMMA) & _MASK)


def copy_seed(game_seed: int, decision: int) -> int:
    """Partie-Seed fuer eine frische Kopie, deren ERSTER Entscheid denselben Zufall zieht wie Entscheid Nr. `decision` einer
    durchgehenden Partie. Eine Kopie zaehlt ihre Entscheide wieder ab 1; der Zaehler laesst sich nicht setzen."""
    return (_unmix((_mix((game_seed + _GAMMA) & _MASK) + decision - 1) & _MASK) - _GAMMA) & _MASK


class SearchPlayer(LevelPlayer):
    """Haelt Netz und Spec einer Stufe mit Suche fuer eine Partie."""

    def __init__(self, engine_module, live, model_path: Path, spec: dict, sims: int, seed: int):
        with temp_spec_file(spec) as path:
            super().__init__(engine_module, model_path, path, sims, seed, live)
        self._engine = engine_module
        self._model_path = str(model_path)
        self._spec = spec
        self.positions: dict[int, str] = {}  # Nummer des Entscheids -> Stellung davor

    def _set_gates(self, state: dict, seat: int) -> None:
        """Wie `ai_step_net_json`: nur der Sitz der KI wird umgestellt. Der Schalter des Menschen bleibt, wie die Partie ihn
        fuehrt, denn die Suche rechnet mit seinen Antworten."""
        state["extended_action_nodes_exact"][seat] = True
        state["stack_stop_node_exact"][seat] = True

    def _choose(self, state_text: str) -> dict:
        self._decisions += 1
        self.positions[self._decisions] = state_text
        seed = derive_search_seed(self._seed, self._decisions)
        return json.loads(self._worker.choose(state_text, self.sims, C_PUCT, seed))["action"]

    def _copy(self, state_text: str, seed: int):
        copy = self._engine.PyGame.from_state_json_exact(state_text, seed)
        copy.load_net(self._model_path)
        with temp_spec_file(self._spec) as path:
            copy.load_search_spec(path)
        return copy

    def _budget(self, copy) -> int:
        return cgs.arena_sims(json.loads(copy.state_json()), self._spec, self.sims)

    def explain(self, decision: int) -> dict:
        """Entscheid Nr. `decision` nachgerechnet, im Schema von `ai_step_net_json` (`action`, `debug`, `log_text`)."""
        copy = self._copy(self.positions[decision], copy_seed(self._seed, decision))
        return json.loads(copy.ai_step_net_json(self._budget(copy), C_PUCT, True))

    def analyse(self, game, ai_seat: int | None) -> dict:
        """Analyse der Stellung fuer den Debugger, ohne Zug (Schema `PyGame.ai_debug_net_json`)."""
        state = json.loads(game.state_json_exact())
        if ai_seat is not None:  # die KI entscheidet Teilzuege einzeln; die Partie merkt sich das nicht
            self._set_gates(state, ai_seat)
        copy = self._copy(json.dumps(state), self._seed)
        return json.loads(copy.ai_debug_net_json(self._budget(copy), C_PUCT))
