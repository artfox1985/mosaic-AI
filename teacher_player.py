# -*- coding: utf-8 -*-
"""Lehrer der GUI: Tipps und Rueckmeldung kommen IMMER vom Meister, mit doppelter Suche.

Nutzer-Anweisung 2026-12-27: "der lehrer fuer die tipps sollte immer meister sein mit der doppelten sims anzahl vom
aktuellen champ". Vorher rechnete der Lehrer mit dem Netz des GEGNERS dieser Partie: gegen Tessa tippte Tessa, gegen den
Einsteiger die Heuristik.

Verdoppelt wird jedes Suchbudget des Champions einzeln (Knotenart in Runde 1 bis 4, eigenes Budget in Runde 5), nicht
eine Pauschalzahl: so bleibt das Verhaeltnis der Budgets das des gemessenen Spielers. Name, Netz und Spec kommen aus
`models/champion.txt`; nach einer Promotion wechselt der Lehrer von selbst mit.

Gerechnet wird auf einer KOPIE der Stellung (`state_json_exact`): Netz und Spec des Gegners in der laufenden Partie
bleiben unberuehrt.
"""
from __future__ import annotations

import json
from pathlib import Path

import champion_gui_spec as cgs
import difficulty_levels as levels
from level_player import C_PUCT, temp_spec_file

SEARCH_FACTOR = 2
MASTER = levels.LEVELS[-1]


def teacher_sims(state: dict, spec: dict) -> int:
    """Suchmenge des Lehrers fuer den anstehenden Entscheid."""
    return SEARCH_FACTOR * cgs.arena_sims(state, spec, MASTER.sims)


def analyse(engine_module, game, models_dir: Path, champion: str, champion_path: Path | None) -> dict:
    """Analyse der aktuellen Stellung im Schema von `PyGame.ai_debug_net_json`. Fehlt Netz oder Spec: ValueError, kein
    stiller Ersatz durch einen schwaecheren Lehrer."""
    net_path = levels.level_net_path(MASTER, models_dir, champion_path)
    spec = levels.level_spec(MASTER, models_dir, champion)
    copy = engine_module.PyGame.from_state_json_exact(game.state_json_exact(), game.seed())
    copy.load_net(str(net_path))
    with temp_spec_file(spec) as path:
        copy.load_search_spec(path)
    return json.loads(copy.ai_debug_net_json(teacher_sims(json.loads(copy.state_json()), spec), C_PUCT))
