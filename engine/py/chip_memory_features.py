# -*- coding: utf-8 -*-
"""Ast C: Chip-Gedaechtnis im Netzeingang, Python-Seite.

`evaluations/PREREG_entity_search_generations.md` par.4m. Die Regel steckt
AUSSCHLIESSLICH in der Engine (`engine/src/chip_memory.rs`); dieses Modul holt
den Block aus dem Wheel (`mosaic_rust.chip_memory_values_from_json`) und haelt
den Knopf, der ihn im Python-Encoder einschaltet. Muster:
`supply_demand_features.py` (E4).

Der Knopf `MOSAIC_CHIP_MEMORY_FEATURES` wirkt NUR in Python (Cache-Bau,
Training, Python-Sonden): er hebt `config.INPUT_SIZE` um 30 (888 -> 918, mit E4
936 -> 966, mit Zwischenstufen-Block 1790 -> 1820, 1838 -> 1868) und laesst `neural_net.state_to_tensor` den Block anhaengen. Die
Engine braucht ihn nicht: sie erkennt ein Chip-Modell an seiner Flach-Breite
(`chip_memory.rs::chip_memory_wanted`, exakt 918 / 966 / 1820 / 1868).

Reihenfolge wie die Engine (`pending_stage::flat_blocks`): hinter Basis, E4 und
(falls an) dem Zwischenstufen-Block (`pending_stage_features.py`, 902 Werte), vor
der offenen Rundenabrechnung. Breiten: 918, 966; mit Zwischenstufen-Block 1820,
1868 (Knopf `MOSAIC_PENDING_STAGE_FEATURES`).

Importarm (kein torch, kein neural_net), aus denselben Gruenden wie
`supply_demand_features.py`.
"""
from __future__ import annotations

import json
import os

from pending_stage_features import PENDING_STAGE_VALUES

# Spiegel von `chip_memory.rs::CHIP_MEMORY_VALUES` (2 Bloecke x 15 Chip-Arten).
# `tools/tests/test_chip_memory_features.py` haelt den Spiegel gegen den
# Rust-Quelltext.
CHIP_MEMORY_VALUES = 30
# Basisbreite (`features.rs::INPUT_SIZE`) und E4-Block, Spiegel von
# `supply_demand_features` (dort gegen Rust geprueft).
BASE_WIDTH = 888
SUPPLY_DEMAND_WIDTH = 48
# Die vier Flach-Breiten mit diesem Block, die der Python-Encoder bauen kann (Reihenfolge wie
# `chip_memory.rs::CHIP_MEMORY_WIDTHS`): Basis, Basis + E4, je mit Zwischenstufen-Block.
LEN_BASE_WITH_CHIP_MEMORY = BASE_WIDTH + CHIP_MEMORY_VALUES
LEN_SUPPLY_DEMAND_WITH_CHIP_MEMORY = BASE_WIDTH + SUPPLY_DEMAND_WIDTH + CHIP_MEMORY_VALUES
CHIP_MEMORY_PY_WIDTHS = (LEN_BASE_WITH_CHIP_MEMORY, LEN_SUPPLY_DEMAND_WITH_CHIP_MEMORY,
                         LEN_BASE_WITH_CHIP_MEMORY + PENDING_STAGE_VALUES,
                         LEN_SUPPLY_DEMAND_WITH_CHIP_MEMORY + PENDING_STAGE_VALUES)


def chip_memory_features_active() -> bool:
    """Liest `MOSAIC_CHIP_MEMORY_FEATURES`. Exakt "1", nichts sonst.

    Bei JEDEM Aufruf gelesen, nicht gecacht (Cache-Arbeiter starten als frische
    Prozesse, `feedback_watcher_workers_reimport_config`).
    """
    return os.environ.get("MOSAIC_CHIP_MEMORY_FEATURES") == "1"


def expected_input_size() -> int:
    """Die Breite, die `config.INPUT_SIZE` nach beiden Knoepfen haben MUSS.

    Gemeinsame Rechnung fuer alle Gleichlauf-Pruefungen (E4, Ast C, die
    offene Rundenabrechnung `margin_booked_features` und der Zwischenstufen-Block): jede pruefte sonst nur
    ihren eigenen Knopf und hielte die Breite der anderen fuer einen Fehler.
    """
    from supply_demand_features import supply_demand_features_active
    from margin_booked_features import margin_booked_active, MARGIN_BOOKED_VALUES
    from pending_stage_features import pending_stage_features_active
    width = BASE_WIDTH
    if supply_demand_features_active():
        width += SUPPLY_DEMAND_WIDTH
    if chip_memory_features_active():
        width += CHIP_MEMORY_VALUES
    if pending_stage_features_active():
        width += PENDING_STAGE_VALUES
    if margin_booked_active():
        width += MARGIN_BOOKED_VALUES
    from chip_stage_features import chip_stage_features_active, CHIP_STAGE_VALUES
    if chip_stage_features_active():
        width += CHIP_STAGE_VALUES
    return width


def chip_memory_key() -> bool:
    """Der Knopf fuer BEIDE Cache-Schluessel, mit Gleichlauf-Pruefung.

    Die Breite steht ohnehin im Schluessel (`str(INPUT_SIZE)`), wird aber beim
    IMPORT von `config` gebunden, der Knopf hier zur Aufrufzeit. Laufen beide
    auseinander, truege ein Schluessel mit Chip-Marker Vektoren ohne Block (oder
    umgekehrt): harter Fehler, kein stiller Schluessel.
    """
    active = chip_memory_features_active()
    from config import INPUT_SIZE as _CONFIG_WIDTH, NO_SOLVER_INPUTS, SOLVER_INPUT_VALUES
    # S4-Variante: verglichen wird die Breite DESSELBEN Layouts mit Loeser-Werten.
    INPUT_SIZE = _CONFIG_WIDTH + (SOLVER_INPUT_VALUES if NO_SOLVER_INPUTS else 0)
    expected = expected_input_size()
    if INPUT_SIZE != expected:
        raise RuntimeError(
            "MOSAIC_CHIP_MEMORY_FEATURES=%s, aber config.INPUT_SIZE=%d (erwartet %d). "
            "Knopf VOR dem Prozessstart setzen (config bindet die Breite beim Import) "
            "bzw. den Ast-C-Patch an config.py anwenden."
            % ("1" if active else "aus", INPUT_SIZE, expected)
        )
    return active


def chip_memory_values(data) -> list:
    """Die 30 Werte fuer EIN Zustands-Dict (`serialize::state_to_json`).

    Ein fehlender Export ist ein HARTER Fehler, kein stiller Nullblock (Muster
    E4). Einen Record ohne `hidden_bonus_chip_kinds` (aelter als 3d3e0fcf) lehnt
    das Wheel selbst mit ValueError ab (`chip_memory.rs`, Bau-Eintrag par.4m).
    """
    import mosaic_rust
    if not hasattr(mosaic_rust, "chip_memory_values_from_json"):
        raise RuntimeError(
            "Das installierte Wheel kennt `chip_memory_values_from_json` nicht, der "
            "Chip-Gedaechtnis-Block (MOSAIC_CHIP_MEMORY_FEATURES=1) ist aber verlangt. "
            "Wheel neu bauen und installieren, ein Nullblock waere ein stiller Cache-Unfall."
        )
    values = mosaic_rust.chip_memory_values_from_json(json.dumps(data))
    if len(values) != CHIP_MEMORY_VALUES:
        raise RuntimeError(
            "chip_memory_values_from_json lieferte %d Werte, erwartet %d"
            % (len(values), CHIP_MEMORY_VALUES)
        )
    return list(values)


def append_chip_memory(features: list, data, input_size: int) -> list:
    """Haengt den Block an `features`, wenn `input_size` eine Chip-Breite ist
    (918, 966, 1820 oder 1868, oder dieselben mit der offenen Rundenabrechnung
    dahinter, 920/968/1822/1870: entschieden wird an der Breite OHNE deren 2
    Werte, wie `pending_stage::flat_blocks`); sonst unveraendert zurueck.

    Gemeinsame Schaltstelle fuer beide Python-Bauer, aufgerufen direkt NACH
    `append_pending_stage`. Die Laenge vorher wird GEPRUEFT: sie muss genau
    `input_size - 30` sein (888 bzw. 936 mit E4, mit Zwischenstufen-Block 1790
    bzw. 1838), sonst saesse der Block an
    falscher Stelle.
    """
    from margin_booked_features import width_without_margin_booked
    input_size = width_without_margin_booked(input_size)
    if input_size not in CHIP_MEMORY_PY_WIDTHS:
        return features
    expected = input_size - CHIP_MEMORY_VALUES
    if len(features) != expected:
        raise RuntimeError(
            "Chip-Gedaechtnis-Block verlangt vorher genau %d Werte, geliefert %d -- "
            "der Block saesse an falscher Stelle." % (expected, len(features))
        )
    return list(features) + chip_memory_values(data)
