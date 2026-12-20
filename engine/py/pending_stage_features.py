# -*- coding: utf-8 -*-
"""g4: Eingangsblock "pending stage" (Zwischenstufen-Block, 299 Werte), Python-Seite.

`evaluations/PREREG_entity_input_sight_gaps.md` par.7a (fester Eingang aller
g4-Netze). Die Regel steckt AUSSCHLIESSLICH in der Engine
(`engine/src/pending_stage.rs`, Modulkopf und `flat_blocks`); dieses Modul holt
den Block aus dem Wheel (`mosaic_rust.pending_stage_values_from_json`) und haelt
den Knopf, der ihn im Python-Encoder einschaltet. Muster:
`chip_memory_features.py` (Ast C).

Der Knopf `MOSAIC_PENDING_STAGE_FEATURES` wirkt NUR in Python (Cache-Bau,
Training, Python-Sonden): er hebt `config.INPUT_SIZE` um 299 und laesst
`neural_net.state_to_tensor` den Block anhaengen. Die Engine braucht ihn nicht:
sie erkennt den Block an der Flach-Breite (`pending_stage::pending_stage_wanted`,
Restbreite exakt 1187 oder 1235).

Reihenfolge (Engine `pending_stage::flat_blocks` / `features::append_flat_blocks`):
Basis 888, E4 48 (optional), DIESER BLOCK 299, Chip-Gedaechtnis 30 (optional),
offene Rundenabrechnung 2 (optional). Der Block sitzt also VOR Chip-Gedaechtnis
und Buchung, nicht hinten. Breiten: 1187, 1235; mit Chip-Gedaechtnis 1217, 1265;
je mit Buchung +2: 1189, 1237, 1219, 1267.

Ausserhalb einer offenen Zwischenstufe sind alle 299 Werte 0. Die Stapel-Stufe
(gezogene Platten nach dem Aufhoeren, bekannte gezogene Platten davor) leitet der
Wheel-Export aus den Record-Feldern `stack_draw_stopped`, `stack_faces_hidden` und
`pending_stack_draw_known` ab (`pending_stage.rs` `pending_stage_values_from_json`).

Importarm (kein torch, kein neural_net), aus denselben Gruenden wie
`chip_memory_features.py`.
"""
from __future__ import annotations

import json
import os

KNOB = "MOSAIC_PENDING_STAGE_FEATURES"
# Spiegel von `pending_stage.rs::PENDING_STAGE_VALUES`;
# `tools/tests/test_pending_stage_features.py` haelt ihn gegen den Rust-Quelltext.
PENDING_STAGE_VALUES = 299
# Restbreiten (ohne Chip-Gedaechtnis und Buchung), an denen die Engine den Block
# verlangt: Basis + Block, Basis + E4 + Block (Spiegel von
# `PENDING_STAGE_ONLY_INPUT_SIZE` / `PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE`).
PENDING_STAGE_REST_WIDTHS = (888 + PENDING_STAGE_VALUES, 888 + 48 + PENDING_STAGE_VALUES)
# Chip-Gedaechtnis (30) und Buchung (2) hinter dem Block, Spiegel von
# `chip_memory_features.CHIP_MEMORY_VALUES` / `margin_booked_features.MARGIN_BOOKED_VALUES`
# (dort gegen Rust gehalten; der Test hier haelt sie gegen diese Spiegel).
_TAILS = (0, 30, 2, 32)
# Alle acht Flach-Breiten mit diesem Block, die der Python-Encoder baut.
PENDING_STAGE_PY_WIDTHS = tuple(sorted(r + t for r in PENDING_STAGE_REST_WIDTHS for t in _TAILS))


def pending_stage_features_active() -> bool:
    """Liest `MOSAIC_PENDING_STAGE_FEATURES`. Exakt "1", nichts sonst.

    Bei JEDEM Aufruf gelesen, nicht gecacht (Cache-Arbeiter starten als frische
    Prozesse, `feedback_watcher_workers_reimport_config`).
    """
    return os.environ.get(KNOB) == "1"


def is_pending_stage_width(width: int) -> bool:
    """Traegt eine Flach-Breite den Zwischenstufen-Block?"""
    return width in PENDING_STAGE_PY_WIDTHS


def width_without_pending_stage(width: int) -> int:
    """Flach-Breite ohne diesen Block: an einer Block-Breite 299 weniger, sonst
    unveraendert. Die davorliegenden Bloecke (E4) entscheiden an dieser Breite
    wie die Engine (`pending_stage::flat_blocks`, Restbreite)."""
    return width - PENDING_STAGE_VALUES if is_pending_stage_width(width) else width


def pending_stage_config_error() -> str | None:
    """Vorab-Pruefung fuer die Ausfuehrungsdatei: Kombinationen, fuer die der
    Python-Encoder keine Breite baut.

    * `MOSAIC_NO_SOLVER_INPUTS`: `features.rs::solver_free_legacy_width` kennt die
      Variante ohne Loeser-Werte nur an `SOLVER_FREE_BASE_WIDTHS` = [888, 936]
      (je mit/ohne Chip-Gedaechtnis und Buchung); eine Breite mit dem Block
      fiele dort laut durch.
    * `MOSAIC_CHIP_STAGE_FEATURES`: `chip_stage_base_width` wuerde die Breite
      (Block + 36) erkennen, aber der PYTHON-Encoder kennt sie nicht
      (`chip_stage_features.CHIP_STAGE_PY_WIDTHS` hat nur die 888-Basen); die
      Kombination ist nicht gebaut.
    """
    if not pending_stage_features_active():
        return None
    if os.environ.get("MOSAIC_NO_SOLVER_INPUTS") == "1":
        return (f"{KNOB}=1 und MOSAIC_NO_SOLVER_INPUTS=1 sind nicht kombinierbar "
                "(features.rs::solver_free_legacy_width kennt keine Breite mit dem Zwischenstufen-Block).")
    if os.environ.get("MOSAIC_CHIP_STAGE_FEATURES") == "1":
        return (f"{KNOB}=1 und MOSAIC_CHIP_STAGE_FEATURES=1 sind nicht kombinierbar "
                "(der Python-Encoder baut den Chip-Stufen-Block nur hinter den 888er-Basen).")
    return None


def pending_stage_key() -> bool:
    """Der Knopf fuer BEIDE Cache-Schluessel, mit Gleichlauf-Pruefung.

    Muster `chip_memory_features.chip_memory_key`: die Breite wird beim IMPORT von
    `config` gebunden, der Knopf hier zur Aufrufzeit. Laufen beide auseinander,
    truege ein Schluessel mit Marker Vektoren ohne Block (oder umgekehrt): harter
    Fehler, kein stiller Schluessel. Eine nicht kombinierbare Knopfpaarung bricht
    ebenfalls hart ab (`pending_stage_config_error`).
    """
    active = pending_stage_features_active()
    err = pending_stage_config_error()
    if err is not None:
        raise RuntimeError(err)
    from config import INPUT_SIZE as _CONFIG_WIDTH, NO_SOLVER_INPUTS, SOLVER_INPUT_VALUES
    width = _CONFIG_WIDTH + (SOLVER_INPUT_VALUES if NO_SOLVER_INPUTS else 0)
    from chip_memory_features import expected_input_size
    expected = expected_input_size()
    if width != expected:
        raise RuntimeError(
            "%s=%s, aber config.INPUT_SIZE=%d (erwartet %d). "
            "Knopf VOR dem Prozessstart setzen (config bindet die Breite beim Import)."
            % (KNOB, "1" if active else "aus", width, expected)
        )
    return active


def pending_stage_values(data) -> list:
    """Die 299 Werte fuer EIN Zustands-Dict (`serialize::state_to_json`), aus dem
    Wheel. Ein fehlender Export ist ein HARTER Fehler, kein stiller Nullblock
    (Muster E4 / Ast C): ein Nullblock unter dem Cache-Schluessel waere ein
    stiller Cache-Unfall."""
    import mosaic_rust
    if not hasattr(mosaic_rust, "pending_stage_values_from_json"):
        raise RuntimeError(
            "Das installierte Wheel kennt `pending_stage_values_from_json` nicht, der "
            "Zwischenstufen-Block (MOSAIC_PENDING_STAGE_FEATURES=1) ist aber verlangt. "
            "Wheel neu bauen und installieren, ein Nullblock waere ein stiller Cache-Unfall."
        )
    values = mosaic_rust.pending_stage_values_from_json(json.dumps(data))
    if len(values) != PENDING_STAGE_VALUES:
        raise RuntimeError(
            "pending_stage_values_from_json lieferte %d Werte, erwartet %d"
            % (len(values), PENDING_STAGE_VALUES)
        )
    return list(values)


def append_pending_stage(features: list, data, input_size: int) -> list:
    """Haengt den Block an `features`, wenn `input_size` eine Block-Breite ist
    (1187/1235, mit Chip-Gedaechtnis 1217/1265, je mit Buchung 1189/1237/1219/1267);
    sonst unveraendert zurueck.

    Gemeinsame Schaltstelle fuer beide Python-Bauer, aufgerufen direkt NACH
    `append_supply_demand` und VOR `append_chip_memory`. Entschieden wird an der
    Restbreite OHNE Buchung und OHNE Chip-Gedaechtnis (1187 oder 1235), wie
    `pending_stage::flat_blocks`. Die Laenge vorher wird GEPRUEFT: sie muss
    genau `Restbreite - 299` sein (888 bzw. 936 mit E4), sonst saesse der Block
    an falscher Stelle.
    """
    if not is_pending_stage_width(input_size):
        return features
    rest = next(r for r in PENDING_STAGE_REST_WIDTHS if input_size - r in _TAILS)
    expected = rest - PENDING_STAGE_VALUES
    if len(features) != expected:
        raise RuntimeError(
            "Zwischenstufen-Block verlangt vorher genau %d Werte, geliefert %d -- "
            "der Block saesse an falscher Stelle." % (expected, len(features))
        )
    return list(features) + pending_stage_values(data)


def pending_stage_gained(old_width: int, new_width: int) -> bool:
    """Bekommt der Warmstart den Block neu (alte Breite ohne, neue mit)?"""
    return is_pending_stage_width(new_width) and not is_pending_stage_width(old_width)


def widen_with_pending_stage(old_weight, new_width: int, widen_rest):
    """Warmstart der ersten Flach-Schicht, wenn der Zwischenstufen-Block NEU ist
    (z.B. 920 -> 1219). Gibt (Gewicht, Einfuegestelle) zurueck.

    Der Block sitzt hinter Basis und E4 (888 bzw. 936) und VOR Chip-Gedaechtnis und
    Buchung. Darum: erst die alte Breite mit `widen_rest` (die bisherige Logik,
    `train.widen_flat_input_weight`) auf die Breite der neuen OHNE Block bringen,
    dann die 299 Nullspalten an der Blockstelle einfuegen. Die alten Spalten
    wandern dadurch mit ihren Werten (Chip-Gedaechtnis und Buchung stehen danach
    ab Spalte 1187 bzw. 1235). Ein alter Eingang MIT Block, der anders gebaut ist
    (E4 neu), bricht ab: dort liefe die Verbreiterung an falscher Stelle."""
    import torch
    rest_width = width_without_pending_stage(new_width)
    # E4 steht in der Restbreite, wenn sie nach Abzug von Buchung und Chip-Gedaechtnis 936 ist.
    base = rest_width - _tail_of(rest_width)
    e4 = base == 888 + 48
    at = 888 + (48 if e4 else 0)
    if old_weight.shape[1] > rest_width:
        raise SystemExit(f"ABBRUCH: Warmstart {old_weight.shape[1]} -> {new_width}: der alte Eingang ist "
                         "breiter als der neue ohne Zwischenstufen-Block")
    old_e4 = (old_weight.shape[1] - _tail_of(old_weight.shape[1])) == 888 + 48
    if old_e4 != e4:
        raise SystemExit(f"ABBRUCH: Warmstart {old_weight.shape[1]} -> {new_width} wechselt den E4-Block "
                         "zusammen mit dem Zwischenstufen-Block; additive Verbreiterung ist dafuer nicht gebaut")
    w, _ = widen_rest(old_weight, rest_width)
    pad = torch.zeros(w.shape[0], PENDING_STAGE_VALUES, dtype=w.dtype, device=w.device)
    return torch.cat([w[:, :at], pad, w[:, at:]], dim=1), at


def _tail_of(width: int) -> int:
    """Summe der hinten liegenden Bloecke (Chip-Gedaechtnis 30, Buchung 2) einer Bestandsbreite
    OHNE Zwischenstufen-Block: 0, 2, 30 oder 32 (Basis 888 bzw. E4 936)."""
    for base in (888, 888 + 48):
        if width - base in _TAILS:
            return width - base
    return 0
