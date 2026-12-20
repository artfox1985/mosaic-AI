# -*- coding: utf-8 -*-
"""Offene Rundenabrechnung in den verbuchten Stand, Python-Seite.

`evaluations/PREREG_entity_search_generations.md` par.6c, Absatz "Bau vor dem
g2-Training: offene Rundenabrechnung in den verbuchten Stand". Die Regel steckt
AUSSCHLIESSLICH in der Engine (`engine/src/margin_booked.rs`: Strafleiste,
Startspielerstein, Fliesen sicher unplatzierbarer Reihen, OHNE Klemmung gegen
den angezeigten Stand (Nutzer-Entscheid 2026-12-02), Phasenregel); dieses Modul holt die Werte aus dem Wheel und
haelt den Knopf. Muster: `chip_memory_features.py` (Ast C).

Der Knopf `MOSAIC_MARGIN_NOW_BOOKED` wirkt NUR in Python (Cache-Bau, Training,
Python-Sonden), und zwar zweifach:

1. `config.INPUT_SIZE` +2, `neural_net.state_to_tensor` haengt `[d_ego/100,
   d_opp/100]` GANZ HINTEN an (hinter Basis, E4 und Chip-Gedaechtnis; Ego =
   `current_player` wie der Spielerblock).
2. Das Cache-Feld `margin_now` (`corpus_dataset.margin_now_of_step`, nur unter
   `MOSAIC_CACHE_MARGIN_DIST=1`) traegt m_now MIT Buchung.

Das Modell liest m_now im Graphen an seiner Flach-Breite
(`Mosaic2DNet.margin_now_from_flat`, [`MARGIN_BOOKED_WIDTHS`]), die Engine
ebenso (`margin_booked.rs::margin_booked_wanted`, `entity_infer.rs`).

Reihenfolge der Bloecke, festgelegt (Engine `pending_stage::flat_blocks`):
Basis 888, E4 48, Zwischenstufen-Block 299 (`pending_stage_features.py`),
Chip-Gedaechtnis 30, offene Rundenabrechnung 2. Python-Breiten: 890, 938, 920, 968,
mit Zwischenstufen-Block 1189, 1237, 1219, 1267.

Importarm (kein torch, kein neural_net), aus denselben Gruenden wie
`chip_memory_features.py`.
"""
from __future__ import annotations

import json
import os

from pending_stage_features import PENDING_STAGE_VALUES

# Spiegel von `margin_booked.rs::MARGIN_BOOKED_VALUES` und `MARGIN_BOOKED_SCALE`;
# `tools/tests/test_margin_booked_features.py` haelt sie gegen den Rust-Quelltext.
MARGIN_BOOKED_VALUES = 2
MARGIN_BOOKED_SCALE = 100.0
# Breiten ohne diesen Block, in der Reihenfolge von `margin_booked.rs::MARGIN_BOOKED_WIDTHS`
# (Basis, E4, Chip-Gedaechtnis, beides; danach dieselben mit Zwischenstufen-Block, Spiegel von
# `chip_memory_features` und `pending_stage_features`).
_WIDTHS_WITHOUT_BOOKING_NO_PENDING = (888, 936, 918, 966)
_WIDTHS_WITHOUT_BOOKING_PENDING = tuple(w + PENDING_STAGE_VALUES for w in (888, 936, 888 + 30, 936 + 30))
# Die vier Breiten mit diesem Block OHNE Zwischenstufen-Block (Bestand).
_PY_WIDTHS_NO_PENDING = tuple(w + MARGIN_BOOKED_VALUES for w in _WIDTHS_WITHOUT_BOOKING_NO_PENDING)
# Alle acht Flach-Breiten mit diesem Block, die der Python-Encoder bauen kann (seit dem
# Zwischenstufen-Block alle der Engine: `margin_booked.rs::MARGIN_BOOKED_WIDTHS`, gleiche
# Reihenfolge); die Auslese im Modell erkennt wie `entity_infer.rs::margin_now_from_flat`.
MARGIN_BOOKED_PY_WIDTHS = _PY_WIDTHS_NO_PENDING + tuple(
    w + MARGIN_BOOKED_VALUES for w in _WIDTHS_WITHOUT_BOOKING_PENDING)
MARGIN_BOOKED_WIDTHS = MARGIN_BOOKED_PY_WIDTHS
# S4-Eingangsvariante (`config.NO_SOLVER_INPUTS`): dieselben vier Bestands-Breiten, je um die 92
# Loeser-Werte kuerzer (Spiegel `config.SOLVER_INPUT_VALUES`, im Test dagegen gehalten). Mit dem
# Zwischenstufen-Block gibt es die Variante nicht (`pending_stage_features.pending_stage_config_error`).
_SOLVER_INPUT_VALUES = 92
MARGIN_BOOKED_WIDTHS_NO_SOLVER = tuple(w - _SOLVER_INPUT_VALUES for w in _PY_WIDTHS_NO_PENDING)


def is_margin_booked_width(width: int) -> bool:
    """Traegt ein Modell dieser Flach-Breite die offene Rundenabrechnung? Bestandsbreiten
    (`MARGIN_BOOKED_WIDTHS`, acht) und die vier Breiten der Variante ohne Loeser-Werte."""
    return width in MARGIN_BOOKED_WIDTHS or width in MARGIN_BOOKED_WIDTHS_NO_SOLVER


def margin_booked_active() -> bool:
    """Liest `MOSAIC_MARGIN_NOW_BOOKED`. Exakt "1", nichts sonst.

    Bei JEDEM Aufruf gelesen, nicht gecacht (Cache-Arbeiter starten als frische
    Prozesse, `feedback_watcher_workers_reimport_config`).
    """
    return os.environ.get("MOSAIC_MARGIN_NOW_BOOKED") == "1"


def width_without_margin_booked(width: int) -> int:
    """Flach-Breite ohne diesen Block: an einer Buchungs-Breite 2 weniger, sonst
    unveraendert. Fuer die Schaltstellen der weiter vorne liegenden Bloecke
    (`chip_memory_features.append_chip_memory`), die an der Restbreite entscheiden
    wie die Engine (`pending_stage::flat_blocks`)."""
    return width - MARGIN_BOOKED_VALUES if is_margin_booked_width(width) else width


def margin_booked_key() -> bool:
    """Der Knopf fuer BEIDE Cache-Schluessel, mit Gleichlauf-Pruefung.

    Muster `chip_memory_features.chip_memory_key`: die Breite wird beim IMPORT von
    `config` gebunden, der Knopf hier zur Aufrufzeit. Laufen beide auseinander,
    truege ein Schluessel mit Buchungs-Marker Vektoren ohne Block (oder
    umgekehrt): harter Fehler, kein stiller Schluessel.
    """
    active = margin_booked_active()
    from config import INPUT_SIZE as _CONFIG_WIDTH, NO_SOLVER_INPUTS, SOLVER_INPUT_VALUES
    # S4-Variante: verglichen wird die Breite DESSELBEN Layouts mit Loeser-Werten.
    INPUT_SIZE = _CONFIG_WIDTH + (SOLVER_INPUT_VALUES if NO_SOLVER_INPUTS else 0)
    from chip_memory_features import expected_input_size
    expected = expected_input_size()
    if INPUT_SIZE != expected:
        raise RuntimeError(
            "MOSAIC_MARGIN_NOW_BOOKED=%s, aber config.INPUT_SIZE=%d (erwartet %d). "
            "Knopf VOR dem Prozessstart setzen (config bindet die Breite beim Import)."
            % ("1" if active else "aus", INPUT_SIZE, expected)
        )
    return active


def _wheel(name: str):
    import mosaic_rust
    if not hasattr(mosaic_rust, name):
        raise RuntimeError(
            "Das installierte Wheel kennt `%s` nicht, die offene Rundenabrechnung "
            "(MOSAIC_MARGIN_NOW_BOOKED=1) ist aber verlangt. Wheel neu bauen und "
            "installieren, ein Nullblock waere ein stiller Cache-Unfall." % name
        )
    return getattr(mosaic_rust, name)


def margin_booked_values(data) -> list:
    """Die 2 Werte `[d_ego/100, d_opp/100]` fuer EIN Zustands-Dict
    (`serialize::state_to_json`), aus dem Wheel. Fehlender Export: harter Fehler."""
    values = _wheel("margin_booked_values_from_json")(json.dumps(data))
    if len(values) != MARGIN_BOOKED_VALUES:
        raise RuntimeError(
            "margin_booked_values_from_json lieferte %d Werte, erwartet %d"
            % (len(values), MARGIN_BOOKED_VALUES)
        )
    return list(values)


def pending_settlement_deductions(data) -> list:
    """Gebuchte Abzuege `[d_0, d_1]` NACH SPIELERINDEX (je <= 0, ganze Punkte)
    fuer EIN Zustands-Dict, aus dem Wheel (`margin_booked.rs`
    `pending_settlement_deductions_from_json`)."""
    d = _wheel("pending_settlement_deductions_from_json")(json.dumps(data))
    if len(d) != 2:
        raise RuntimeError("pending_settlement_deductions_from_json lieferte %d Werte, erwartet 2" % len(d))
    return [int(d[0]), int(d[1])]


def append_margin_booked(features: list, data, input_size: int) -> list:
    """Haengt den Block an `features`, wenn `input_size` eine Buchungs-Breite ist
    (890/938/920/968, mit Zwischenstufen-Block 1189/1237/1219/1267); sonst unveraendert zurueck.

    Gemeinsame Schaltstelle fuer beide Python-Bauer, aufgerufen direkt NACH
    `append_chip_memory`. Die Laenge vorher wird GEPRUEFT (`input_size - 2`),
    sonst saesse der Block an falscher Stelle.
    """
    if input_size not in MARGIN_BOOKED_PY_WIDTHS:
        return features
    expected = input_size - MARGIN_BOOKED_VALUES
    if len(features) != expected:
        raise RuntimeError(
            "Buchungs-Block verlangt vorher genau %d Werte, geliefert %d -- "
            "der Block saesse an falscher Stelle." % (expected, len(features))
        )
    return list(features) + margin_booked_values(data)
