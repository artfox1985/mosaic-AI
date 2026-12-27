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


def value_after_move(analysis: dict | None, mover: int) -> float | None:
    """Gewinnchance (0 bis 1) von `mover` nach seinem Zug, aus der Analyse der FOLGESTELLUNG.

    Fuer Zuege, die der Lehrer nicht untersucht hat: die Suche nimmt hoechstens 16 Kandidaten, erlaubt sind oft ueber
    200. Gleiche Skala wie `mcts_q` der Kandidaten: an 16 letztplatzierten bzw. mittleren Kandidaten aus zwei
    Probepartien (Runde 1 bis 3) wich dieser Weg um hoechstens 0,03 von ihrem Suchwert ab (2026-12-27)."""
    moves = (analysis or {}).get("moves") or []
    if not moves:
        return None
    best = max(m.get("mcts_q") or 0.0 for m in moves)
    return best if analysis["current_player"] == mover else 1.0 - best


def unexamined_feedback(analysis: dict, after: dict | None, mover: int) -> dict | None:
    """Rueckmeldung zu einem Zug ausserhalb der Kandidaten: `rang` gibt es nicht, `delta_win_pp` ist None, wenn die
    Folgestellung keinen Entscheid mehr hat (`after` None). None, wenn die Suche ohnehin ALLE Zuege untersucht hat:
    dann liegt der Fehltreffer an der Zuordnung, nicht am Zug."""
    moves = analysis["moves"]
    if (analysis.get("num_actions") or 0) <= len(moves):
        return None
    value = value_after_move(after, mover)
    top = max(m.get("mcts_q") or 0.0 for m in moves)
    return {"rang": None, "delta_win_pp": None if value is None else round(max(0.0, top - value) * 100.0, 1)}


def summary(history: list[dict]) -> dict:
    """Endbilanz. Zuege ohne `rang` zaehlen als nicht getroffen, Zuege ohne `delta_win_pp` fehlen nur im Schnitt."""
    rated = [h for h in history if h["delta_win_pp"] is not None]
    n = len(history)
    share = lambda limit: round(sum(1 for h in history if h["rang"] is not None and h["rang"] <= limit) / n, 3) if n else None
    worst = sorted(rated, key=lambda h: -h["delta_win_pp"])[:3]
    return {
        "count": n,
        "avg_delta_win_pp": round(sum(h["delta_win_pp"] for h in rated) / len(rated), 1) if rated else None,
        "top1_rate": share(1),
        "top3_rate": share(3),
        "worst": [{k: h[k] for k in ("round", "kind", "rang", "delta_win_pp", "top_desc")} for h in worst],
    }
