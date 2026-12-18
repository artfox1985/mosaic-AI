# -*- coding: utf-8 -*-
"""S3 des Netz-Tilings: Eingangsblock "offene Chip-Stufe", Python-Seite
(`evaluations/PREREG_entity_net_tiling.md` par.4i-h-7, BAU-STAND S3).

Die Regel steht in `engine/src/chip_stage.rs` (Layout dort); dieses Modul ist der
reine Python-Spiegel (ohne Wheel-Export, ein Zaehlen der Hand-Chips ist keine
Spielregel) und der Knopf `MOSAIC_CHIP_STAGE_FEATURES`. Paritaet: dasselbe
Beispiel als Literal im Rust-Test `chip_stage::tests::pinned_vector_for_python_mirror`
und im Python-Test `tools/tests/test_chip_stage_features.py`.

Block (36 Werte, GANZ HINTEN): 0-5 gewaehlte Reihe (One-hot), 6-20 bisher genommene
Chip-Arten, 21-35 Chip-Arten der Hand des Entscheiders, Zaehler je / 2.

Knopf (nur "1"): hebt `config.INPUT_SIZE` um 36 (888 -> 924, mit E4 936 -> 972, mit
Chip-Gedaechtnis 918 -> 954, beides 966 -> 1002; Muster `chip_memory_features`).
NICHT kombinierbar mit `MOSAIC_MARGIN_NOW_BOOKED` (`chip_stage_config_error`): die
Buchungsspalten werden an der Modellbreite gelesen (`entity_infer.rs`,
`input_rescale.rs`). Ohne Stufe (`stage=None`) kodiert der Block nur die Hand; die
Teilschritt-Zeilen des Lernziels (`chip_policy_target.chip_substep_rows`) setzen die
Stufe.

Importarm (kein torch, kein neural_net).
"""
from __future__ import annotations

import os

from chip_policy_target import chip_kind_of_colors

# Spiegel von `chip_stage.rs`.
CHIP_STAGE_ROWS = 6
CHIP_KINDS = 15
CHIP_STAGE_VALUES = CHIP_STAGE_ROWS + 2 * CHIP_KINDS     # 36
ROW_OFFSET = 0
TAKEN_OFFSET = CHIP_STAGE_ROWS                           # 6
HAND_OFFSET = CHIP_STAGE_ROWS + CHIP_KINDS               # 21
KIND_NORM = 2.0
# Python-baubare Basisbreiten (888, E4, Chip-Gedaechtnis, beides) plus Block.
_BASES = (888, 888 + 48, 888 + 30, 888 + 48 + 30)
CHIP_STAGE_PY_WIDTHS = tuple(b + CHIP_STAGE_VALUES for b in _BASES)
KNOB = "MOSAIC_CHIP_STAGE_FEATURES"


def chip_stage_features_active() -> bool:
    """Liest `MOSAIC_CHIP_STAGE_FEATURES`. Exakt "1", nichts sonst; bei jedem Aufruf gelesen."""
    return os.environ.get(KNOB) == "1"


def is_chip_stage_width(width: int) -> bool:
    return width in CHIP_STAGE_PY_WIDTHS


def width_without_chip_stage(width: int) -> int:
    """Flach-Breite ohne diesen Block (die davorliegenden Bloecke entscheiden an der Restbreite)."""
    return width - CHIP_STAGE_VALUES if is_chip_stage_width(width) else width


def chip_stage_config_error() -> str | None:
    """Vorab-Pruefung fuer die Ausfuehrungsdatei: der Knopf ist mit der offenen
    Rundenabrechnung nicht kombinierbar."""
    if chip_stage_features_active() and os.environ.get("MOSAIC_MARGIN_NOW_BOOKED") == "1":
        return (f"{KNOB}=1 und MOSAIC_MARGIN_NOW_BOOKED=1 sind nicht kombinierbar "
                "(die Buchungsspalten werden an der Modellbreite gelesen).")
    return None


def chip_stage_key() -> bool:
    """Der Knopf fuer BEIDE Cache-Schluessel, mit Gleichlauf-Pruefung (Muster
    `chip_memory_features.chip_memory_key`): Knopf und `config.INPUT_SIZE` muessen
    zusammenpassen, sonst harter Fehler statt eines stillen Schluessels."""
    active = chip_stage_features_active()
    err = chip_stage_config_error()
    if err is not None:
        raise RuntimeError(err)
    from config import INPUT_SIZE as _CONFIG_WIDTH, NO_SOLVER_INPUTS, SOLVER_INPUT_VALUES
    width = _CONFIG_WIDTH + (SOLVER_INPUT_VALUES if NO_SOLVER_INPUTS else 0)
    from chip_memory_features import expected_input_size
    expected = expected_input_size()
    if width != expected:
        raise RuntimeError(
            "MOSAIC_CHIP_STAGE_FEATURES=%s, aber config.INPUT_SIZE=%d (erwartet %d). "
            "Knopf VOR dem Prozessstart setzen (config bindet die Breite beim Import)."
            % ("1" if active else "aus", width, expected))
    return active


def chip_stage_values(data, stage=None) -> list:
    """Die 36 Werte fuer EIN Zustands-Dict (`serialize::state_to_json`). `stage`:
    None (nur Hand des Spielers am Zug) oder `(pi, row, taken_kinds)`."""
    out = [0.0] * CHIP_STAGE_VALUES
    players = data.get("players") or []
    pi = int(data.get("current_player", 0)) if stage is None else int(stage[0])
    pi = max(0, min(pi, len(players) - 1))
    for chip in (players[pi].get("bonus_chips") or []) if players else []:
        k = chip_kind_of_colors(chip.get("colors") or [])
        if k is not None:
            out[HAND_OFFSET + k] += 1.0 / KIND_NORM
    if stage is not None:
        _, row, taken = stage
        if 0 <= int(row) < CHIP_STAGE_ROWS:
            out[ROW_OFFSET + int(row)] = 1.0
        for k in taken:
            if 0 <= int(k) < CHIP_KINDS:
                out[TAKEN_OFFSET + int(k)] += 1.0 / KIND_NORM
    return out


def append_chip_stage(features: list, data, input_size: int) -> list:
    """Haengt den Block (ohne Stufe) an `features`, wenn `input_size` eine
    Chip-Stufen-Breite ist; sonst unveraendert zurueck. Die Laenge vorher wird
    GEPRUEFT (`input_size - 36`)."""
    if not is_chip_stage_width(input_size):
        return features
    expected = input_size - CHIP_STAGE_VALUES
    if len(features) != expected:
        raise RuntimeError(
            "Chip-Stufen-Block verlangt vorher genau %d Werte, geliefert %d -- "
            "der Block saesse an falscher Stelle." % (expected, len(features)))
    return list(features) + chip_stage_values(data)
