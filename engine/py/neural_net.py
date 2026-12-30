import os
import glob
from corpus_io import load_records_fh as _load_records_fh

# Traeger-A/B (PREREG_v22_window.md par.4): mit "1" sieht der Policy-Kopf
# auch die Records mit policy_target_valid=false. Einmal beim Import
# gelesen, damit derselbe Prozess nicht auf halber Strecke die Semantik
# wechselt -- der Wert geht in den Cache-Schluessel ein.
_IGNORE_PTV = os.environ.get("MOSAIC_IGNORE_POLICY_TARGET_VALID") == "1"
import re
import json
import math
import pickle
import statistics
import numpy as np
import torch
import torch.nn as nn
from torch.utils.data import Dataset
# Der Datei-Cache-Schluessel (Hebel 4) liegt in einem EIGENEN Modul: er ist
# ein abgeschlossener Vertrag, und `neural_net.py` steht laut Groessen-
# Ratsche (tools/check_conventions.py Regel 1) ohnehin ueber der Schwelle.
# Re-Export, damit Aufrufer weiter `neural_net.per_file_cache_key` sehen.
from file_cache_key import per_file_cache_key  # noqa: F401
from file_cache_key import td_lambda_from_env as _td_lambda_from_env
# g4 (PREREG_entity_input_sight_gaps.md par.7a): Zwischenstufen-Block, 299 Werte, hinter der Basis,
# VOR dem Chip-Gedaechtnis (Reihenfolge `pending_stage::flat_blocks`). Regel in engine/src/pending_stage.rs.
from pending_stage_features import append_pending_stage, width_without_pending_stage, PENDING_STAGE_VALUES
# Ast C (par.4m): Chip-Gedaechtnis, direkt nach der Basis bzw. dem Zwischenstufen-Block (Reihenfolge der
# Engine, features.rs). Regel in engine/src/chip_memory.rs.
from chip_memory_features import append_chip_memory, CHIP_MEMORY_PY_WIDTHS
# Offene Rundenabrechnung (par.6c): 2 Werte GANZ HINTEN, hinter dem Chip-Gedaechtnis.
# Regel in engine/src/margin_booked.rs.
# S3 (par.4i-h-7): Eingangsblock offene Chip-Stufe, 36 Werte GANZ HINTEN. Regel in engine/src/chip_stage.rs.
from chip_stage_features import append_chip_stage, width_without_chip_stage, CHIP_STAGE_PY_WIDTHS
from margin_booked_features import (append_margin_booked, MARGIN_BOOKED_PY_WIDTHS,
                                    MARGIN_BOOKED_WIDTHS, MARGIN_BOOKED_VALUES, is_margin_booked_width)
# Schritt B des Netz-Tilings (par.4i-h-8): Reihen-Info auf dem Zell-Token, Baustein ohne neural_net-Import.
import shared_items as shx  # gemeinsame Gewichte je Sorte (g4-b25)
from entity_row_info import ROW_INFO_CHANNELS, ROW_INFO_MARKER_KEY, RowInfoLayer, is_row_info_state
from retired_towers import retired_towers_checkpoint_error  # E3 (2026-12-20): Tuerme-Netz zurueckgebaut
from line_parts import fold_line_parts_state  # g4-b19: Linien-Teile beim Laden in den Bestandskopf falten
from feature_formula import formula_kwargs  # Formel 2 (par.4i-h-11)
from config import (INPUT_SIZE, NO_SOLVER_INPUTS, SOLVER_INPUT_VALUES, NUM_ACTIONS, HIDDEN_SIZE,
                    POINTS_DIST_BINS, FLAT_EGO_SCORE_INDEX, FLAT_OPP_SCORE_INDEX, FLAT_OPP_SCORE_INDEX_LEGACY,
                    FLAT_SCORE_SCALE, MARGIN_K_MIN, MARGIN_K_MAX, MARGIN_UTILITY_K,
                    FLAT_ROUND_INDEX, FLAT_ROUND_SCALE, MARGIN_ROUND_BLOCKS)


COLOR_MAP = {"blau": 0, "gelb": 1, "rot": 2, "schwarz": 3, "türkis": 4, None: -1, "special": 5}
# Die Merkmale baut ausschliesslich Rust (`features.rs`); hier stehen nur die Breiten, aus denen
# `SOLVER_INPUT_INDICES` folgt. Vektorlaenge MIT Abschnitt 16 (Sicht-Anbau, `features.rs::SIGHT_VALUES`).
LEN_WITH_SIGHT_APPENDIX = 794
# Abschnitt 17 (Tiling-Projektion): 2 x (36 Zellen + 9 Slots), Spiegel von
# `features.rs::TILING_PROJECTION_VALUES`.
TILING_PROJECTION_VALUES = 2 * (36 + 9)
LEN_WITH_TILING_PROJECTION = LEN_WITH_SIGHT_APPENDIX + TILING_PROJECTION_VALUES


# S4-Eingangsvariante (`MOSAIC_NO_SOLVER_INPUTS=1`, PREREG_entity_net_tiling.md par.4i-f):
# Stellen der Loeser-Werte im Vektor MIT ihnen (Spiegel von
# `features.rs::solver_value_indices` im Test): `estimated_score` je Spieler
# (Spielerblock ab 88, Offset 1, Block 52 lang) und die 90 Werte der
# Tiling-Projektion ab 794. Die Block-Schaltstellen entscheiden an der Bestandsbreite
# (`_legacy_size()`), die Loeser-Werte fallen am Ende weg.
SOLVER_INPUT_INDICES = (89, 88 + 52 + 1) + tuple(range(LEN_WITH_SIGHT_APPENDIX, LEN_WITH_TILING_PROJECTION))
assert len(SOLVER_INPUT_INDICES) == SOLVER_INPUT_VALUES


def is_solver_free_width(width: int) -> bool:
    """Python-Spiegel von `features.rs::solver_free_legacy_width`: ist `width` die Flach-Breite eines
    Modells OHNE Loeser-Werte (Basis 888 oder mit Zwischenstufen-Block 1187, je mit/ohne
    Chip-Gedaechtnis und Buchung)?"""
    legacy = int(width) + SOLVER_INPUT_VALUES
    bases = (888, 888 + PENDING_STAGE_VALUES)
    return any(legacy == base + t + b for base in bases for t in (0, 30) for b in (0, 2))


def _legacy_size() -> int:
    """Breite DESSELBEN Layouts mit den Loeser-Werten. Zur Aufrufzeit aus dem Modul-`INPUT_SIZE`
    gerechnet (nicht gebunden), damit Tests, die `INPUT_SIZE` patchen, die Schaltstellen steuern."""
    return INPUT_SIZE + (SOLVER_INPUT_VALUES if NO_SOLVER_INPUTS else 0)


def drop_solver_values(vec):
    """Streicht die Loeser-Werte aus einem Vektor in Bestandsbreite (Liste oder 1D-Tensor)."""
    drop = set(SOLVER_INPUT_INDICES)
    if isinstance(vec, torch.Tensor):
        keep = [i for i in range(vec.shape[0]) if i not in drop]
        return vec[keep]
    return [x for i, x in enumerate(vec) if i not in drop]


def state_to_tensor(data):
    """Flacher Merkmalsvektor aus dem Serializer-Dict, gebaut vom Rust-Bauer
    (`features::state_to_features`).

    EINE Wahrheit: derselbe Code, den die Engine im Spielpfad benutzt. Der
    Umweg ueber JSON ist der Preis dafuer; die Werte sind f32 auf beiden
    Seiten, die Umwandlung f32 -> Python-float -> f32 ist verlustfrei.
    """
    import mosaic_rust
    _v = mosaic_rust.state_features_from_json(json.dumps(data), **formula_kwargs())  # Formel 2: formula=2, sonst unveraendert
    _w0 = width_without_chip_stage(_legacy_size())  # S3: davorliegende Bloecke entscheiden an der Restbreite
    # g4: Zwischenstufen-Block (299) hinter der Basis, vor dem Chip-Gedaechtnis; sonst ein No-Op.
    _v = append_pending_stage(_v, data, _w0)
    # Ast C (par.4m): bei einer Chip-Breite (MOSAIC_CHIP_MEMORY_FEATURES=1) die 30
    # Werte des Chip-Gedaechtnisses dahinter, wie features.rs fuer diese Modelle.
    _v = append_chip_memory(_v, data, _w0)
    # par.6c: bei einer Buchungs-Breite (MOSAIC_MARGIN_NOW_BOOKED=1) die 2 Werte
    # der offenen Rundenabrechnung ganz hinten, wie features.rs fuer diese Breiten.
    _v = append_margin_booked(_v, data, _w0)
    _v = append_chip_stage(_v, data, _legacy_size())  # S3: ganz hinten (nicht mit Buchung kombinierbar)
    # SCHARFSCHALTUNG: liefert
    # das Wheel mehr Werte als `config.INPUT_SIZE` deklariert, wird auf die
    # deklarierte Breite GEKUERZT -- nie aufgefuellt. Das ist genau, was
    # `net.rs::build_inputs` im Spielpfad tut (Flat-Zweig Z.425,
    # PlanesPlusFlat ueber `split_planes_flat_batch_src` Z.982).
    #
    # Warum das hier stehen MUSS: `file_cache_key.py` bildet den
    # Block-Schluessel zur LAUFZEIT aus `INPUT_SIZE`. Ein Wheel, das schon
    # Abschnitt 16 kann, waehrend die Konfiguration noch 755 sagt, wuerde
    # sonst 794er-Vektoren unter dem 755er-Schluessel ablegen -- die
    # Umkehrung des Unfalls vom 2026-09-11 (24 Bloecke 755 unter
    # 744-Schluessel) und genauso still.
    if len(_v) > _legacy_size():
        _v = _v[:_legacy_size()]
    if NO_SOLVER_INPUTS:
        # Das Wheel liefert den Bestandsvektor (inkl. Loeser-Werte); die Variante streicht sie.
        _v = drop_solver_values(list(_v))
    return torch.tensor(_v, dtype=torch.float32)


def state_to_planes(data) -> torch.Tensor:
    """Planes [C,6,6] aus dem Serializer-Dict, gebaut vom Rust-Bauer
    (`features::state_to_planes_direct`), Gegenstueck zu `state_to_tensor`.

    Anders als beim Flachvektor gibt es in Rust keinen JSON-Pfad fuer die
    Planes: der Export rekonstruiert den Zustand ueber `json_to_state` und
    ruft dann den Direktpfad.
    """
    import mosaic_rust
    flat, shape = mosaic_rust.state_planes_from_json(json.dumps(data), **formula_kwargs())
    return torch.tensor(flat, dtype=torch.float32).reshape(*shape)


# Kanalzahl-Buchhaltung (siehe archive/design_2d_encoder.md Abschnitt 3/4):
#   Belegung je Spieler: 16 (1 slot_exists + 5 placed_color + 1 placed_special
#                            + 5 required_color + 3 type + 1 locked)
#   -> 32 für beide Spieler (ego zuerst, dann Gegner -- state_to_tensor-Konvention)
#   Geometrie roh:     19 (6 Zeilen + 6 Spalten + 2 Diagonalen + 1 Rand + 4 Ecken)
#   Geometrie gegatet: 25 (6 Zeilen@Tile0 + 6 Zeilen@Tile7 + 6 Spalten@Tile1
#                          + 2 Diagonalen@Tile2 + 1 Rand@Tile4 + 4 Ecken@Tile5)
#   Erreichbarkeit:     1 (Kanal 76, ziehender Spieler)
#   Spezialfeld:        2 (Kanal 77 Ertrag 1..6, Kanal 78 Abstand 0..3,
#                          PREREG_special_tile_yield.md par.4a)
NUM_PLANES_CHANNELS = 2 * 16 + 19 + 25 + 1 + 2  # = 79

# Wieviele der Kanaele STRIKT BINAER (0/1) sind -- die Grenze, an der das
# Bitpacking des Korpus-Caches endet.
#
# WARUM DAS EINE EIGENE ZAHL BRAUCHT: `corpus_dataset.py::_pack_bits` schiebt
# die planes durch `np.packbits`, und das interpretiert JEDEN Wert != 0 als
# gesetztes Bit. Die zwei Spezialfeld-Kanaele tragen 1..6 bzw. 0..3 -- ohne
# diese Grenze waeren sie im Cache stillschweigend auf 0/1 plattgedrueckt,
# ohne Fehlermeldung, und das Netz haette "irgendein Spezialfeld" statt
# "Ertrag 6, noch zwei Felder offen" gelernt. Die nicht-binaeren Kanaele
# werden deshalb ROH (uint8) hinter den gepackten Block gehaengt, siehe
# `unpack_planes_batch` unten und `corpus_dataset.py::_pack_planes`.
#
# Regel fuer kuenftige Kanaele: binaere Ebenen kommen VOR diese Grenze,
# wertetragende dahinter -- sonst bricht die Zerlegung.
NUM_BINARY_PLANES_CHANNELS = 2 * 16 + 19 + 25 + 1  # = 77

# Kanaele des Spezialfelds (Spiegel: `features.rs` `SPECIAL_YIELD_CHANNEL`,
# `SPECIAL_UNLOCK_DISTANCE_CHANNEL`).
SPECIAL_YIELD_CHANNEL = NUM_BINARY_PLANES_CHANNELS          # = 77
SPECIAL_UNLOCK_DISTANCE_CHANNEL = NUM_BINARY_PLANES_CHANNELS + 1  # = 78

# g2-b13 Weg B, Skalierung im Netz-Graphen. Spiegel von `engine/src/input_rescale.rs`
# (Konstanten, Metadaten-Schluessel und -Werte); beide Seiten muessen gleich rechnen.
INPUT_RESCALE_META_KEY = "mosaic.input_rescale"
INPUT_RESCALE_V1 = "v1"
INPUT_RESCALE_NONE = "none"
INPUT_RESCALE_VALUES = (INPUT_RESCALE_NONE, INPUT_RESCALE_V1)
# Buffer-Name im state_dict, an dem ein v1-Checkpoint erkannt wird.
INPUT_RESCALE_MARKER_KEY = "input_rescale_v1_marker"
BOOKED_RESCALE_FACTOR_V1 = 100.0 / 12.0
SPECIAL_YIELD_SCALE_V1 = 6.0
SPECIAL_UNLOCK_DISTANCE_SCALE_V1 = 3.0


MAX_PENDING_STACK_TILES = 4  # muss zu features.rs::MAX_PENDING_STACK_TILES passen
# Deckel der Rueckgabe-Kandidaten (R3) -- muss zu
# `self_play.rs::RETURN_ORDER_MAX_PERMUTED` passen.
RETURN_ORDER_MAX_PERMUTED = 3

# Sentinel-ID fuer einen Aktionstyp ohne eigenen Zweig -- muss zu
# `features.rs::UNKNOWN_ACTION_ID` passen. Bewusst NICHT 405
# (`dome_stack_peek`): siehe Kommentar dort. Wird von `action_to_id` NICHT
# zurueckgegeben (der unbekannte Typ ist hier ein harter Fehler), sondern nur
# von Werkzeugen gebraucht, die den Wert kennen muessen.
UNKNOWN_ACTION_ID = 2

# Alle Aktionstypen, die die Engine im agent_env-Schema erzeugt -- Spiegel von
# `features.rs::KNOWN_ACTION_TYPES`, gleiche Reihenfolge. Der Test
# `tools/tests/test_action_id_mirror.py` haelt beide Tabellen gegeneinander.
KNOWN_ACTION_TYPES = (
    "pass",
    "end_tiling",
    "stone",
    "tiling",
    "dome",
    "choose_dome_slot",
    "choose_draw_stack_slot",
    "choose_dome_rotation",
    "use_chips",
    "bonus_chip",
    "dome_stack_peek",
    # Weg A / R3, 2026-09-18 (PREREG_moon_stack_order.md par.12.6,
    # PREREG_dome_return_order.md par.12.7).
    "choose_moon_top",
    "choose_return_first",
    # K2, 2026-11-30 (PREREG_entity_search_generations.md par.3).
    "dome_stack_stop",
)


class UnknownActionTypeError(ValueError):
    """Ein Aktionstyp ohne Zweig in `action_to_id` -- siehe dortige Doku."""


def action_to_id(action: dict) -> int:
    """Python-Mirror von `features.rs::action_to_id` -- MUSS bei jeder Änderung
    dort synchron gehalten werden (kein automatischer Abgleich, siehe Vorfall
    2026-07-19: `dome`/`dome_stack` kollabierten Slot+Rotation NICHT mehr in
    die ID, der Python-Mirror war noch auf dem alten 108/36-ID-Schema).

    WAECHTER (2026-09-12): ein unbekannter Typ ist ein harter Fehler
    (`UnknownActionTypeError`), KEIN stiller Rückfall auf 405 mehr. Der alte
    Rückfall legte jeden unbekannten Typ auf die ID von `dome_stack_peek` --
    eine echte Aktion, deren Policy-Ziel dadurch fremde Masse bekam. Genau das
    ist mit `"dome"` (Startsetzung) wochenlang passiert und von keiner Arena
    zu sehen gewesen: der Defekt ist symmetrisch (beide Seiten lesen dieselbe
    Tabelle) und Start-Records tragen im Training Policy-Gewicht 0.

    WARUM HIER HART (anders als im Rust-Release-Pfad, der einmalig warnt): der
    einzige Aufrufer ist `corpus_dataset.py` (Zeilen 1125/1314/1326/1332),
    also der Datensatz-BAU vor dem Training -- ein Abbruch dort kostet
    Sekunden und keine laufende Partie, während ein stiller Fehler ein
    komplettes Trainingsziel verdirbt. Trifft es einen Alt-Korpus mit einem
    Typ aus einem früheren Aktionsschema, ist das die richtige Meldung: dessen
    Policy-Ziele wären sonst still falsch.
    """
    t = action.get("type", "")
    if t == "pass":       return 0
    if t == "end_tiling": return 1

    if t == "stone":
        # factory_index: 0-3=kleine Fabriken, 4=GF, 5=Mondaktion
        # color: 0-4, row: -1..6 → 0..7
        c_id  = max(0, COLOR_MAP.get(action.get("color"), 0))
        r_id  = action.get("row", 0) + 1           # -1..6 → 0..7
        f_idx = action.get("factory_index", 0)     # 0-5
        return min(10 + (c_id * 48) + (r_id * 6) + f_idx, 273)
        # max: 10 + (4*48) + (7*6) + 5 = 10 + 192 + 42 + 5 = 249 ✅ < 274

    if t == "tiling":
        pr = action.get("pattern_row", 0)
        sr = action.get("slot_row", 0)
        sc = action.get("slot_col", 0)
        return 274 + (pr * 9) + (sr * 3) + sc      # 274–327

    if t in ("dome", "choose_dome_slot"):
        # Baustein B: Kachel (Auslage-Index 0-2) + Slot ZUSAMMEN, Rotation ist
        # eine separate Stufe-2-Aktion (choose_dome_rotation) -- ersetzt das
        # frühere kollabierte "dome"-Schema (dome_slot_head/dome_rotation_head).
        #
        # "dome" = Startsetzung der Kuppelplatte (self_play.rs:1480/1533,
        # Record-Feld `is_start: true`): dieselbe Entscheidung, nur eine
        # historisch andere Record-Form -- deshalb dieselbe ID-Bildung. Die
        # vier Rotationen derselben (Platte, Slot) fallen dabei zusammen und
        # ihre Masse addiert sich (`t_policy[id] += prob`, corpus_dataset.py);
        # das ist gewollt, siehe docs/architecture_reference.md, Abschnitt "Wo
        # der Code Information ABSICHTLICH vernichtet". Das Training führt
        # diese Records mit Policy-Gewicht 0, solange sie kein `start_by_search`
        # tragen (corpus_dataset.py) -- genau dieses Gewicht 0 hat den früheren
        # Rückfall auf 405 wochenlang unsichtbar gemacht.
        d_idx = action.get("display_index", 0)
        sr = action.get("slot_row", 0)
        sc = action.get("slot_col", 0)
        return 328 + (d_idx * 9) + (sr * 3) + sc  # 328-354

    if t == "choose_draw_stack_slot":
        # `pending_index`: Position der gewaehlten Platte in der deduplizierten
        # Pending-Liste (self_play.rs::action_to_env_dict), gedeckelt statt
        # Kachel-kodiert. + Slot zusammen, Rotation separat (siehe oben).
        p_idx = min(action.get("pending_index", 0), MAX_PENDING_STACK_TILES - 1)
        sr = action.get("slot_row", 0)
        sc = action.get("slot_col", 0)
        return 355 + (p_idx * 9) + (sr * 3) + sc  # 355-390

    if t == "choose_dome_rotation":
        # EINE gemeinsame ID-Familie fuer beide Pfade (Display/Stapel).
        rot_idx = max(0, min(3, action.get("rotation", 0) // 90))
        return 391 + rot_idx  # 391-394

    if t == "use_chips":
        return 395 + action.get("pattern_row", 0)  # 395-400

    if t == "bonus_chip":
        return 401 + action.get("factory_index", 0)  # 401-404

    if t == "dome_stack_peek":
        return 405

    if t == "dome_stack_stop":
        # K2: "aufhoeren zu ziehen" (Engine-Zug StopDrawStack), parameterlos.
        return 414

    if t == "choose_moon_top":
        # Weg A: fuenf IDs, eine je Farbe, Reihenfolge wie COLOR_MAP
        # (= `TileColor::NORMAL`). EINE Familie fuer ALLE Stufen des Knotens.
        c_id = max(0, COLOR_MAP.get(action.get("color"), 0))
        return 406 + c_id  # 406-410

    if t == "choose_return_first":
        # R3: drei IDs nach ZIEH-POSITION, Deckel = RETURN_ORDER_MAX_PERMUTED
        # (self_play.rs), derselbe wie bei Modus 1.
        return 411 + max(0, min(RETURN_ORDER_MAX_PERMUTED - 1, action.get("draw_index", 0)))  # 411-413

    # Kein stiller Rückfall mehr (früher `return 405`, also die ID von
    # `dome_stack_peek`): jeder von der Engine erzeugte Typ hat oben einen
    # Zweig, alles andere ist ein Defekt.
    raise UnknownActionTypeError(
        f"action_to_id: Aktionstyp {t!r} hat keinen Zweig. Bekannt sind "
        f"{list(KNOWN_ACTION_TYPES)}. Ein stiller Rückfall auf eine fremde ID "
        "(früher 405 = dome_stack_peek) verdirbt Policy-Ziel und Maske, ohne "
        "dass eine Arena es sehen könnte -- siehe features.rs::action_to_id."
    )


# S1 des Netz-Tilings (PREREG_entity_net_tiling.md par.4i-b): die 36 Zellen des
# 6x6-Kuppelrasters als Zell-IDs HINTER dem 415er-Raum (additiv, NUM_ACTIONS 451).
# Python-Spiegel von `features.rs::TILING_CELL_ACTION_ID_BASE`/`_COUNT` und
# `tiling_cell_action_id`; Spiegeltest tools/tests/test_tiling_cell_policy.py.
TILING_CELL_ACTION_ID_BASE = 415
TILING_CELL_ACTION_COUNT = 36


def tiling_cell_action_id(slot_row: int, slot_col: int, space_index: int) -> int:
    """Zell-ID einer Tiling-Platzierung: `415 + row6 * 6 + col6` mit
    `row6 = slot_row * 2 + space_index // 2`, `col6 = slot_col * 2 + space_index % 2`.

    Spiegel von `features.rs::tiling_cell_action_id` (Klemmung auf 0..5 wie dort,
    eine legale Aktion erreicht sie nie). WARUM NEBEN `action_to_id` und nicht
    darin: die alte Tiling-ID 274..327 kennt `space_index` nicht und steht in den
    Masken aller Bestandskorpora; sie bleibt unveraendert. Die Zell-ID ist eine
    ZWEITE Abbildung derselben Aktion, nur fuer das S1-Policy-Ziel
    (`corpus_dataset.tiling_cell_policy_target`)."""
    row6 = min(int(slot_row) * 2 + int(space_index) // 2, 5)
    col6 = min(int(slot_col) * 2 + int(space_index) % 2, 5)
    return TILING_CELL_ACTION_ID_BASE + row6 * 6 + col6


def tiling_cell_action_id_of(action: dict) -> int | None:
    """Zell-ID einer Record-Aktion vom Typ "tiling", sonst None.

    None auch, wenn `space_index` fehlt: ohne ihn ist die Zelle nicht bestimmt
    (die beiden Spaces einer Platte waeren dieselbe Zelle), und ein geratener
    Wert waere ein falsches Ziel. Die Engine schreibt das Feld in jeder
    Tiling-Aktion (`self_play.rs::tiling_env_actions` und der gewaehlte Schritt
    in `tiling_step_with_variant`)."""
    if action.get("type") != "tiling" or action.get("space_index") is None:
        return None
    return tiling_cell_action_id(action.get("slot_row", 0), action.get("slot_col", 0),
                                 action["space_index"])

# --- 2. DATENSATZ & NETZWERK ---

# Value-Target = das TATSÄCHLICHE ENDERGEBNIS der ganzen Partie (inkl.
# Wertungsplatten), als Ziel für JEDEN Schritt der Partie — klassisches
# AlphaZero-Prinzip (delayed reward): der Zielwert für einen Runde-1-Zustand
# ist derselbe wie für den letzten Zug, nämlich wie das Spiel am Ende wirklich
# ausging.
#
# Bewusst NICHT die pro-Runde projizierte Größe (own.score + estimated_score)
# als dichtes Zwischensignal — das wurde probiert und verworfen: die
# Heuristik maximiert bereits gierig die Rundenpunkte, hat aber keine
# Weitsicht (kein strategischer Board-Aufbau, keine Wertungsplatten). Ein
# Rundenprojektions-Ziel hätte dem Netz denselben gierigen Rundenoptimum-Bias
# beigebracht — Runde 1/2 bewusst suboptimal spielen, um in Runde 3/4 durch
# strategischen Aufbau viel mehr zu holen, wäre dann NICHT belohnt worden
# (der Zielwert für Runde-1-Zustände hätte Runde 3/4 gar nicht gesehen).
# Das reine Partie-Endergebnis als Ziel lernt automatisch, dass ein
# scheinbar suboptimaler früher Zustand gut ist, WENN er zuverlässig zu einem
# starken Endergebnis führt.
#
# own_total = step["scores"][eigener Spieler]  (bereits inkl. Wertungsplatten,
#             von apply_end_scoring() in Rust eingerechnet)
# opp_total = step["scores"][Gegner]
# value = tanh(own_total/VALUE_SCALE)
# (Schema 20, Nutzer-Entscheid 2026-08-10: der frueher abgezogene
#  VALUE_OPP_EPSILON·tanh(opp_total/VALUE_SCALE)-Term ist ENTFALLEN. Begruendung
#  in evaluations/PREREG_points_head_epsilon.md -- kurz: der Term war im
#  Suchpfad nur ueber `opp_aware_points_utility` rueckgewinnbar, und der liegt
#  hinter dem `w == 0.0`-Kurzschluss, ist also toter Code.)
#
# Getrennt gesättigt statt Differenzbildung VOR dem tanh (wie zuvor
# `own − 0.5·opp`, dann erst tanh): eine Differenz sättigt bei großem Abstand
# für BEIDE Terme gemeinsam — das Netz verliert dann jede Fähigkeit, zwischen
# "gut" und "noch besser" bzw. "schlecht" und "noch schlechter" zu
# unterscheiden, obwohl Priorität 1 (maximale eigene Punktzahl) in jeder
# Stellung weiterhin gilt. Genau das Problem, das `mcts.rs::evaluate()` schon
# durch rein absolute Pro-Spieler-Bewertung behoben hat — konsistent dazu
# bekommt jetzt auch das Value-Head-Ziel einen eigenen, unabhängig sättigenden
# own-Term (volle Differenzierung über den ganzen Bereich).
# HISTORISCH (bis Schema 19): ein Gegner-Term bildete Priorität 2 ("wenn
# möglich dem Gegner schaden") additiv NACH der Sättigung ab und konnte den
# Gesamtwert um max. ±VALUE_OPP_EPSILON verschieben. Ab Schema 20 ENTFALLEN --
# Priorität 2 gehört, wenn überhaupt, in einen eigenen Kopf mit eigenem
# Gewicht, nicht als Verunreinigung in ein Eigenpunkte-Ziel.
# VALUE_SCALE-Kalibrierung: NICHT aus aktuellen Spieldaten abgeleitet (Heuristik
# und Netz spielen beide noch schwach — jede aus dieser Verteilung abgeleitete
# Skala würde nur die aktuelle Schwäche festschreiben, nicht das echte
# Punktepotenzial des Spiels). Stattdessen an einem groben menschlichen
# Referenzwert kalibriert: ab ~100 Punkten gilt ein Ergebnis als sehr gut.
# VALUE_SCALE=50 legt den tanh-Arg bei own_total=100 auf 2.0 (tanh(2.0)≈0.96)
# — informativ, aber noch nicht voll gesättigt, sodass auch darüber hinaus
# noch Differenzierung möglich bleibt. Deutlich gröber als eine "saubere"
# Herleitung, aber begründeter als eine an aktueller Schwäche kalibrierte Zahl.
# VALUE_SCHEMA_VERSION erzwingt einen Cache-Rebuild bei Änderungen an dieser Formel.
#
# Zwei getrennte Ziele, zwei Köpfe (Value-Head zurückgeholt, siehe
# evaluations/stage2_investigation.md fuer die Historie). KORREKTUR ggue.
# frueheren Kommentarstand hier: `values` ist NICHT tot in der Suche --
# net_mcts.rs::make_node liest bei ACTIVE_LEAF=Net (aktueller Standard)
# ausschliesslich `value_to_win_prob(value)` fuer den PUCT-Blattwert, `points`
# wird dort explizit verworfen (Kommentar "reines Trainings-Zusatzsignal, hier
# nie gebraucht"). D.h. `values` treibt die Suche, `points_forecast` ist reines
# Trunk-Zusatzsignal ohne Sucheinfluss -- umgekehrt zu dem, was man aus dem
# Namen "Aux-Head" vermuten wuerde.
#   - `values`     : reines Sieg/Niederlage-Ziel (+1/-1, wer hat GEWONNEN),
#                    der klassische AlphaZero-Value-Head. Einfacher/robuster
#                    als ein Punktestand-Regressionsziel (siehe
#                    feedback_value_head_capacity.md: die alte reine
#                    Punktestand-Variante blieb bei Val-R² 0.27-0.34 haengen,
#                    vermutlich irreduzibles Ziel-Rauschen).
#   - `points_forecast`: die alte Punktestand-Formel als separater Aux-Head
#                    (tanh(eigen/SCALE) - EPSILON*tanh(gegner/SCALE)) -- liefert
#                    dem Trunk ein feineres, kontinuierliches Zusatzsignal
#                    ohne dass die SUCHE je darauf zugreift.
#                    Ab Version 11: wo vorhanden, nutzt `points_forecast`
#                    das gemittelte Rundenübergangs-Sampling
#                    (`round_transition_value`) statt der einzelnen,
#                    verrauschten Partie-Endpunktzahl (siehe
#                    round_transition.rs -- Versuch, das dokumentierte
#                    Val-R²-Plateau ueber ein rauschaermeres Ziel
#                    anzugehen). Half beim points_forecast-Head (Val-R²
#                    0.27->0.34, v8->v8b).
#                    Ab Version 12: `round_transition_value` (wo vorhanden)
#                    ersetzt jetzt AUCH `values` selbst, nicht nur
#                    `points_forecast` -- v8/v8b zeigten trotz gesenktem
#                    VALUE_WEIGHT weiterhin Val-R²<0 fuer `values` (den Head,
#                    der tatsaechlich die Suche treibt), waehrend
#                    `points_forecast` mit derselben Rauschreduktion bereits
#                    auf Val-R²=0.34 kam. Gleiche Ursache: das reine
#                    Partie-Endergebnis haengt fuer fruehe Zustaende von noch
#                    ungezogenen Fabrik-Neubefuellungen ab (siehe oben), das
#                    trifft `values` genauso wie `points_forecast`.
#                    Ab Version 13 (2026-07-19): Kalibrierungs-Diagnose auf
#                    v8e zeigte corr(val_true, pts_true) nur 0.49 (die beiden
#                    ZIELE selbst stimmen nur maessig ueberein -- points_forecast
#                    gewichtet own_total stark, values ist reines Sieg/
#                    Niederlage), UND beide Koepfe fitten die (ueberwiegend
#                    gesehenen) Trainingsdaten aehnlich gut (corr(pred,true)
#                    ~0.68-0.69) -- das Problem ist also eine echte
#                    Generalisierungsluecke, kein grundsaetzlich ungelernbares
#                    Ziel. Hypothese: das HARTE ±1-Ziel (Fallback ohne rtv)
#                    ist "schaerfer" als das weiche, kontinuierliche
#                    points_forecast-Ziel und treibt den gemeinsamen Trunk
#                    staerker Richtung Overfitting (v8e: Val-R² startet bei
#                    Epoche 1 positiv (+0.135), zerfaellt danach monoton --
#                    klassisches Overfitting-Muster). Fallback (ohne rtv)
#                    daher von hartem sign(own_total-opp_total) auf ein
#                    weiches, SYMMETRISCHES Margin-Ziel umgestellt:
#                    tanh((own_total-opp_total)/VALUE_SCALE) -- selbe
#                    zugrundeliegende Information wie zuvor, nur nicht mehr
#                    an den Raendern gesaettigt/binarisiert. `rtv` bleibt
#                    unveraendert bevorzugt, wo vorhanden.
# Ab Version 14 (Fund 7, externe Bugfix-Review Bugfixes.txt Abschnitt C):
#                    `scores` klemmt regelkonform bei 0 (PlayerBoard::apply_score)
#                    -- das verwischt im Fallback-Zweig (kein rtv) "schlecht"
#                    (0) und "desastroes" (eigentlich weit im Minus) zum
#                    selben Label. own_total/opp_total nutzen daher jetzt
#                    `scores_unclamped` (nie geklemmt, self_play.rs), mit
#                    Fallback auf `scores` falls das Feld in aelteren Daten
#                    fehlt (gleiches Graceful-Degradation-Muster wie
#                    policy_weights/points_forecast oben). `rtv`-Zweig bleibt
#                    unveraendert (eigene, bereits ungeklemmte Quelle).
# Ab Version 15 (Punkt 6, evaluations/value head tests.txt): TD-Bootstrap-
#                    Blend. Der Noise-Floor-Test (STATUS.md, 2026-07-20/21,
#                    bias-korrigiert) zeigt fuer Runde 1 einen praktisch
#                    nicht von Null unterscheidbaren Deckel fuers
#                    Endergebnis-Ziel (auch `rtv` zielt darauf, nur variance-
#                    reduziert -- gleiche niedrige Decke). `bootstrap_value`
#                    (self_play.rs::bootstrap_value_after_rounds, NUR
#                    BOOTSTRAP_HORIZON_ROUNDS Runden vorausgeschaut statt bis
#                    zum echten Spielende) zielt auf eine NAEHERE, laut der
#                    Runde-fuer-Runde-R²-Tabelle deutlich hoehere Decke.
#                    Wo vorhanden, wird es TD(lambda)-artig mit dem
#                    bisherigen Ziel gemischt (TD_LAMBDA, siehe unten) --
#                    ERSETZT `val`/`points_val` NICHT vollstaendig wie `rtv`,
#                    sondern mischt hinein. Erster, ungetesteter Wert.
# Ab Version 16 (Task #34, STATUS.md "Sieg/Niederlage-Ziel wiederherstellen"
#                    /"ZUSAMMENFUEHRUNG ... WDL ist NICHT hinfaellig"): die
#                    v13-Umstellung (siehe Version-13-Absatz oben) hat den
#                    Value-Kopf faktisch zu einem zweiten Punkte-Kopf gemacht
#                    (`corr(val_true, pts_true)` nur 0.49 vor Schema 13, seither
#                    beide Koepfe auf derselben tanh-Punkte-Marge) -- die
#                    beabsichtigte Kopf-TRENNUNG (Sieg/Niederlage vs.
#                    Punktestand) war seit Version 13 aufgehoben. Zwei neue,
#                    rein ADDITIVE Cache-Felder (aendern `values`/
#                    `points_forecast` NICHT):
#                      - `values_wdl`  : GEWINNWAHRSCHEINLICHKEIT in [0,1].
#                        Hartes Ziel `y = 1.0 falls winner==player sonst 0.0`,
#                        wo vorhanden TD(lambda)-geblendet mit `bootstrap_value`
#                        -- EXAKT dieselbe Blend-Formel/dasselbe TD_LAMBDA wie
#                        beim bisherigen Ziel oben, ABER `bootstrap_value`
#                        liegt bereits als [0,1]-Wahrscheinlichkeit vor und wird
#                        hier NICHT wie beim tanh-Ziel per `*2-1` auf [-1,1]
#                        remappt -- direkt als Wahrscheinlichkeit geblendet.
#                        Macht den TD-Blend semantisch kohaerent (STATUS.md
#                        "Bonus-Befund": beide Anteile jetzt auf derselben
#                        Skala, anders als beim tanh-Ziel, das eine
#                        Punkte-Marge mit einer Gewinnwahrscheinlichkeit
#                        mischt). Der rtv-Zweig bleibt unangetastet/deaktiviert
#                        (`nortv` ist Standard) -- `values_wdl` ignoriert ihn
#                        komplett, unabhaengig von `value_target_variant`.
#                      - `wdl_outcome` : der ROHE, UNGEBLENDETE tatsaechliche
#                        Spielausgang (0.0/1.0, -1.0 = unbekannt bei
#                        unvollstaendigen Partien) -- NICHT das Trainingsziel,
#                        sondern die Referenz fuer eine ARM-uebergreifend
#                        vergleichbare Kalibrierungskennzahl (Brier-Score,
#                        siehe train.py) -- `values`/`values_wdl` sind beide
#                        TD-geblendet und damit dafuer ungeeignet.
#                    Modellseitig (siehe `MosaicNet`/`Mosaic2DNet`,
#                    `--value-head wdl` in train.py): der Value-Kopf bekommt
#                    intern 2 Logits + Softmax -> P(Sieg), `forward()` gibt an
#                    der BESTEHENDEN Position weiterhin einen Skalar zurueck,
#                    naemlich `2*P(Sieg)-1` -- exakt dieselbe [-1,1]-Skala/
#                    Position wie der alte Tanh-Kopf. Dadurch gilt
#                    `net_mcts.rs::value_to_win_prob(2*P(Sieg)-1) == P(Sieg)`
#                    EXAKT (geprueft: `value_to_win_prob(v) = (v+1)/2`) -- KEINE
#                    Rust-Aenderung noetig, jeder bestehende ONNX-Konsument
#                    funktioniert unveraendert. Default bleibt der Tanh-Kopf
#                    (`--value-head tanh`) -- byte-identisches
#                    Bestandsverhalten, wenn das Flag nicht gesetzt ist.
# Schema 17 (2026-08-06, v20-Kampagne): `values_wdl` wird fuer Dateien von
# ALT-Generatoren (tanh-Kopf, gestauchte Marge als "Wahrscheinlichkeit")
# bereits beim Cache-Bau Platt-ENTSTAUCHT geblendet (Konstanten unten,
# v19_2d_best-Fit aus value_calibration_fit.json "full"); Dateien von
# WDL-Generatoren blenden den nativen [0,1]-Bootstrap roh. ACHTUNG, seit
# 2026-08-27 ist die Fallunterscheidung UMGEKEHRT gebaut: roh ist der
# Default, entstaucht wird nur `LEGACY_STRETCHED_PREFIXES` (Begruendung
# an der Konstante unten).
# train.py's `--wdl-bootstrap-destretch` ist damit fuer Schema>=17-Caches
# UEBERFLUESSIG und darf NICHT zusaetzlich gesetzt werden (doppelte
# Streckung); der Flag bleibt nur fuer Alt-Experimente auf Schema-16.
# Schema 18 (2026-08-07, PREREG_plate_intervention.md): additive Felder
# `endgame_margin`/`endgame_mask` (ENDGAME_CACHE_FIELDS unten) -- exakter
# R5-Minimax-Wurzelwert aus den Records (root_q der R5-Drafting-Schritte,
# [0,1]-tanh-Normierung, net_mcts.rs-R5-Zweig). Labels sind GRATIS (kein
# Solver-Lauf beim Cache-Bau); Zustaende ohne root_q bzw. ausserhalb der
# R5-Drafting-Zone tragen Maske 0 (v16/v17-Dateien komplett).
# Schema 19 (2026-08-08, Task #35b, "Ranking-Loss auf Geschwister-Q"):
# additive Felder `ranking_action_ids`/`ranking_child_q`/`ranking_mask`
# (RANKING_CACHE_FIELDS unten) -- Top-K Geschwister-(Aktion,Q)-Paare fuer
# den paarweisen Policy-Ranking-Loss in train.py (`--ranking-loss-weight`,
# Default 0.0 = AUS). Quelle ist das additive `root_child_q`-JSON-Feld
# (Engine-Teil von Task #35, self_play.rs/net_mcts.rs, seit Commit-Historie
# Default AN) -- NUR vorhanden bei echter Mehr-Aktionen-Suche, GLEICHE
# Reihenfolge/Laenge wie `step["policy"]` (self_play.rs-Vertrag). Labels
# sind GRATIS wie bei Schema 18 (kein zusaetzlicher Solver-/Suchlauf beim
# Cache-Bau). v16/v17/Ein-Aktion-Zuege und Zuege mit `pol_w==0` (Tiling/
# Start-Schritte ODER `policy_target_valid=False`, siehe pol_w-Kommentar im
# Baucode unten) tragen Maske 0.
VALUE_SCHEMA_VERSION = 20
# Namenskonvention: Dateien heissen nach dem GENERATOR (v19-Aera-Modell
# t34_wdldestretch_brierbest -> "v19wdl"), NICHT nach der Ziel-Generation
# (Koordinator-Fehler #2 mit dieser Konvention, vom Nutzer 2026-08-06
# gefangen -- BEVOR falsch entstaucht wurde).
#
# SEMANTIK-UMKEHR (2026-08-27, PREREG_heuristic_v2_long_rows.md par.3b.3
# "Nachtrag Stufe 0" Punkt 3): bis hierher war die Entstauchung der DEFAULT
# und eine ALLOWLISTE (`WDL_GENERATOR_PREFIXES` = v19wdl/v20wdl) nahm die
# nativen WDL-Generatoren davon aus. Der hv2-Fund zeigt den Preis dieser
# Bauform: `selfplay_hv2_*` stammt vom v21-Label-Netz, traegt also einen
# NATIVEN [0,1]-Bootstrap -- weil sein Praefix in der Allowliste fehlte,
# lief er trotzdem durch die Platt-Streckung (Logit mal B=1,9269) und das
# v22-Ziel haette einen verzerrten Bootstrap-Anteil bekommen.
#
# Jetzt gilt: **nativ ist der DEFAULT**, entstaucht wird nur noch, wer in
# dieser BLOCKLISTE steht. Warum Blockliste statt Allowliste -- die
# Fehlerrichtung dreht sich um:
#   * Neue Generatoren kommen laufend dazu. Ein vergessener Eintrag in der
#     Allowliste war ein STILLER Ziel-Fehler (genau der hv2-Fall); ein
#     vergessener Eintrag in der Blockliste kann es nicht mehr sein, denn
#     jeder neue Generator hat einen nativen WDL-Kopf.
#   * Die Blockliste ist ABGESCHLOSSEN: sie zaehlt die tanh-Aera auf, und
#     die waechst nicht mehr. Alt-Korpora kommen per stehender Regel
#     (Zwei-Klassen-Fenster, MEMORY "Replay window strategy") NIE wieder
#     ins Training -- die Liste ist damit reine Alt-Mechanik, kein
#     Pflegeposten.
# Aufgenommen sind alle Praefixe der tanh-Aera, die im Repo je vorkamen
# (Inventur 2026-08-27 ueber archive/history.md + das v20-Traeger-Manifest):
# v10b, v12, v16, v17, v18. Ab `selfplay_v19wdl*` ist der Kopf nativ.
LEGACY_STRETCHED_PREFIXES = (
    "selfplay_v10b", "selfplay_v12", "selfplay_v16", "selfplay_v17", "selfplay_v18",
)
# EIGENE Konstante, bewusst NICHT `LEGACY_STRETCHED_PREFIXES`: der
# v20-Rueckwaerts-Pfad in `_is_policy_carrier` (Manifest OHNE das Feld
# `carrier_prefixes`) benutzt denselben Praefix-Test als Traeger-Kurzschluss.
# Dessen Ergebnis muss bit-identisch bleiben, waehrend die Entstauchungs-Frage
# darueber die Seite gewechselt hat -- eine gemeinsame Konstante haette den
# Kurzschluss mit umgedreht und still ALLE Dateien zu Policy-Traegern gemacht.
# EINGEFROREN auf den Stand vom 2026-08-06; hier kommt nichts mehr dazu.
V20_CARRIER_SHORTCUT_PREFIXES = ("selfplay_v19wdl", "selfplay_v20wdl")
DESTRETCH_A = 0.0051
DESTRETCH_B = 1.9269








VALUE_OPP_EPSILON = 0.0  # inert seit Schema 20, siehe Kommentar oben
VALUE_SCALE = 50.0
# Mischgewicht fuer `bootstrap_value` (Punkt 6) -- 0.0 = nur bisheriges Ziel
# (Endergebnis bzw. rtv-Override), 1.0 = nur der kurze Bootstrap-Horizont.
# 0.5 als erster, ungetesteter Startwert (gleichgewichtiger Blend) -- noch
# keine Arena-/R²-Validierung, bei Bedarf anpassen.
# Seit 2026-10-08 Knopf `MOSAIC_TD_LAMBDA` (PREREG_v35_window.md par.19.4, Arm
# v35-b14), einmal beim Import gelesen; ungesetzt 0.5 wie bisher (Pruefung
# und Marker: file_cache_key.td_lambda_from_env / td_lambda_marker).
TD_LAMBDA = _td_lambda_from_env()

# λ-Misch-Value-Target-Experiment (Willemsen et al. 2021, "soft-Z" --
# Varianzreduktion des HAUPT-Value-Targets durch Mischen mit dem
# Root-Suchwert). Seit Commit 2718b9a tragen Self-Play-Records optional das
# Feld "root_q" ([0,1]-Skala, wie `rtv`) -- der aggregierte Root-Q-Wert der
# waehrend des Zugs tatsaechlich durchgefuehrten Suche (net_mcts.rs /
# self_play.rs), NUR vorhanden bei echter Mehr-Aktionen-Suche (fehlt beim
# Ein-Aktion-Kurzschluss und bei aelteren Dateien ohne dieses Feld, z.B.
# v16/v17). ABGRENZUNG zu `rtv`/`bootstrap_value` oben: jene ERSETZEN das
# Value-Target VOR dem Caching (Teil der `val`/`points_val`-Formel, daher im
# `VALUE_SCHEMA_VERSION`/Cache-Key gebunden) -- `root_q` wird dagegen NUR
# roh (remapped auf [-1,1] wie `rtv`, `*2.0-1.0`) + eine Praesenz-Maske in
# den Cache geschrieben, OHNE `values`/`points_forecast` zu veraendern. Der
# eigentliche λ-Mix (`target = λ·z + (1-λ)·root_q`) passiert ERST in
# `train.py` (Flag `--value-target-lambda`, `apply_value_target_lambda()`
# unten) -- so kann derselbe HDF5-Cache fuer beliebig viele λ-Werte im Sweep
# wiederverwendet werden, statt fuer jeden λ-Arm neu gebaut werden zu
# muessen (waere bei ~1,3 Mio. Samples/Sweep-Arm unnoetig teuer).
#
# CACHE-VERSIONIERUNG (bewusste Entscheidung, WEICHT vom `rounds`/`ownership`-
# Praezedenzfall ab): `root_q`/`root_q_mask` haengen NICHT im `cache_key`
# (kein neuer Suffix-Marker wie "+rounds_v1"). Grund: ein Marker wuerde jeden
# BESTEHENDEN Cache (auch fuer Dateien OHNE root_q, z.B. reine v16/v17-Korpora)
# einmalig zwingend neu bauen -- unnoetig teuer, wenn root_q dort ohnehin nur
# ueberall Maske=0 waere. Stattdessen rein additiv wie `policy_weights`/
# `points_forecast`: ein Alt-Cache OHNE 'root_q'-Dataset laedt weiterhin
# unveraendert (Fallback unten: Wert 0.0, Maske komplett 0 -- identisch zu
# `value_target_lambda=1.0`, dem Standardverhalten). Ein FRISCH gebauter
# Cache (neue Dateiliste, kein bestehender Treffer) enthaelt automatisch die
# echten root_q-Werte der zugrundeliegenden Dateien, weil der Baucode unten
# geaendert wurde -- ohne dass sich am `values`/`points_forecast`-Inhalt
# selbst irgendetwas aendert (der λ-Mix ist eine reine train.py-Nachbearbeitung).
ROOT_Q_CACHE_FIELDS = ("root_q", "root_q_mask")

# Task #28 (evaluations/PREREG_task28_aggression.md, "Minimal-invasiver
# Zuschnitt" Punkt 2): reine GEGNER-Punkteprognose als additives Aux-Ziel,
# NEBEN `points_forecast` (das bleibt unveraendert, epsilon-Ziel fuer den
# eigenen Punkte-Kopf). Genau wie `root_q` NICHT im `cache_key` -- ein
# Alt-Cache ohne dieses Dataset laedt unveraendert weiter, Fallback unten ist
# Wert 0.0 + Maske 0.0 (der opp-Loss in train.py wird dann fuer diese Samples
# einfach maskiert, kein erfundener Zielwert). Wird mit EXAKT derselben
# Blending-Struktur wie der own-seitige Term INNERHALB von `points_val`
# konstruiert (Basis tanh(opp_total/VALUE_SCALE), rtv-Zweig opp_rtv,
# TD-Bootstrap-Blend mit opp_bootstrap) -- NUR dadurch gilt die algebraische
# Rueckgewinnung `own_pts = points_pred + VALUE_OPP_EPSILON*opp_pred` exakt
# galt -- ab Schema 20 ist sie GEGENSTANDSLOS, weil `points_forecast` rein own
# ist (VALUE_OPP_EPSILON = 0). Die Spiegelung der Blending-Struktur bleibt
# trotzdem richtig: sie macht `opp_points_forecast` mit `points_forecast`
# vergleichbar.
OPP_POINTS_CACHE_FIELDS = ("opp_points_forecast", "opp_points_mask")

# Task #34 (STATUS.md "Sieg/Niederlage-Ziel wiederherstellen"): additive
# Cache-Felder fuers WDL-Ziel (siehe VALUE_SCHEMA_VERSION=16-Kommentar oben
# fuer die Herleitung) -- immer mitgebaut, unabhaengig davon, ob ein Lauf
# `--value-head wdl` nutzt (analog zu `points_forecast`, das auch immer
# gebaut wird, egal ob POINTS_WEIGHT>0).
WDL_CACHE_FIELDS = ("values_wdl", "wdl_outcome")

# K7 (PREREG_entity_search_generations.md par.6, 2026-11-30): Cache-Felder der
# entfernten Koepfe -- `ownership` (Task #9, samt Konjunktionen) und
# `endgame_margin`/`endgame_mask` (Schema 18). Neue Bloecke tragen sie nicht
# mehr, Alt-Bloecke und Alt-Monolithen schon; gelesen werden sie nirgends.
# Die Cache-SCHLUESSEL bleiben bewusst unveraendert (sonst waere jeder
# vorhandene Block entwertet): das Material nennt weiter `own_v1`, beschreibt
# damit aber nur noch ein Feld, das kein Leser braucht. Der Zusammenfueger
# (`tools/build_cache_parallel.py::merge`) laesst diese Felder weg, damit Alt-
# und Neubloecke unter demselben Schluessel zusammen passen.
RETIRED_CACHE_FIELDS = ("ownership", "endgame_margin", "endgame_mask")

# Schema 19 (Task #35b, "Ranking-Loss auf Geschwister-Q", Research-Report
# Idee 7.1): additive Cache-Felder fuer den paarweisen Policy-Ranking-Loss
# in train.py (`--ranking-loss-weight`, Default 0.0 = AUS -> Feld existiert,
# wird aber nirgends gelesen, gleiches "immer mitgebaut"-Muster wie
# WDL_CACHE_FIELDS).
#
# FELD-DESIGN (Cache-Feld-Entscheidung, siehe Baucode unten fuer die
# Extraktion): `root_child_q` (JSON, engine-seitig) ist ein Roh-Array je
# Zug MIT VARIABLER LAENGE -- Korpus-Stichprobe (v19wdlann, 2026-08-08)
# zeigt 2 bis >300 Geschwister je Drafting-Entscheidung (frueher/breiter
# Zug = mehr Kandidaten). Ein festes Padding auf die ROHE Maximallaenge
# waere extrem RAM-ineffizient (>300 Slots fuer die grosse Mehrheit
# leer) -- stattdessen RANKING_TOPK=8 Paare je Zustand:
#   - `ranking_action_ids` : int16, Shape (N, RANKING_TOPK), Sentinel -1
#                            fuer nicht belegte Slots (Alt-Cache-Faellback/
#                            <8 Geschwister). int16 reicht komfortabel
#                            (NUM_ACTIONS=406 << 32767).
#   - `ranking_child_q`    : float16, Shape (N, RANKING_TOPK), [0,1]-Skala
#                            wie `root_q` (KEIN Remap auf [-1,1] -- die
#                            Ranking-Paarbildung in train.py braucht nur
#                            Differenzen/Vorzeichen, die Skala ist egal;
#                            float16 spart Speicher, Quantisierungsfehler
#                            ~4e-4 relativ ist fuer den |dq|>Margin-Filter
#                            irrelevant, gleiche Kompromiss-Klasse wie
#                            `states`/`policies` oben).
#   - `ranking_mask`       : float32, Shape (N,), 1.0 = Sample nutzbar
#                            (>=2 Geschwister vorhanden UND `pol_w>0` --
#                            deckt Tiling/Start-Schritte UND
#                            `policy_target_valid=False` ab, siehe
#                            pol_w-Kommentar im Baucode), sonst 0.0.
# AUSWAHL der 8 Paare bei >8 Geschwistern: die `RANKING_TOPK` Eintraege mit
# der GROESSTEN Abweichung vom Median-Q (`_ranking_topk_pairs` unten) --
# NICHT die ersten 8 in `root_child_q`-Reihenfolge (das ist die interne
# Sucheihenfolge, trägt keine Rang-Bedeutung). Die informativsten Paare
# fuer einen paarweisen Ranking-Loss sind die mit dem GROESSTEN Q-Abstand
# (klar unterscheidbare "besser/schlechter"-Paare, siehe |dq|>Margin-Filter
# in train.py) -- eine willkuerliche Erst-8-Auswahl wuerde bei hoher
# Verzweigung ueberwiegend nahezu identische Q-Werte treffen (kein Signal).
#
# SPEICHERBUDGET je Zustand (additiv, Bitpacking-Aera, siehe
# PREREG_v21_window.md "~2,6 KB/Zustand"): 8*int16 (16 B) + 8*float16
# (16 B) + 1*float32 (4 B) = 36 Byte/Zustand -- << 2% des bestehenden
# Gesamtbudgets, kein RAM-Vorbehalt.
#
# CACHE-VERSIONIERUNG: wie das (entfernte) Schema-18-Feld ueber den
# VALUE_SCHEMA_VERSION=19-Bump erzwungen (kein separater Cache-Key-Suffix
# noetig) -- jeder Cache mit passendem Key wurde vom neuen Baucode
# geschrieben, der defensive Alt-Cache-Fallback unten (Maske komplett 0,
# IDs -1, Q 0.0) kann daher nur ueber den `.pt`-Legacy-Migrationspfad
# erreicht werden, gleiches Muster wie bei `values_wdl`/`endgame_margin`.
RANKING_TOPK = 8
RANKING_CACHE_FIELDS = ("ranking_action_ids", "ranking_child_q", "ranking_mask")



# Task #34: welcher Value-Kopf/welches Value-Ziel aktiv ist -- siehe
# `--value-head` in train.py. "tanh" (Standard) ist das BESTANDSVERHALTEN
# (Skalar-Regressionskopf auf `values`, MSE); "wdl" ist der neue
# 2-Logit-Softmax-Klassifikationskopf auf `values_wdl`, Kreuzentropie mit
# weichen Labels (siehe `MosaicNet`/`Mosaic2DNet`).
# "margin" (Ast M, PREREG_entity_search_generations.md par.4j): Verteilung der
# Endmargin bzw. ihres offenen Rests ueber ganze Punkte, Kreuzentropie; `value`
# bleibt 2*P(Sieg)-1, gelesen aus der Verteilung (siehe `Mosaic2DNet.forward`).
VALUE_HEAD_VARIANTS = ("tanh", "wdl", "margin")
# Ast M: Zielgroesse des Margin-Kopfs. "rest" = offener Rest M* - m_now (m_now =
# verbuchte Differenz der angezeigten Punktestaende, im Graphen aus dem
# Flachvektor), "end" = Endmargin M* selbst (Kontrollarm in M1).
MARGIN_TARGETS = ("rest", "end")
# Ast M: welcher Blattwert unter dem Namen `value` ausgegeben wird. "p" =
# P(x > 0) + 0,5 P(x = 0), "eu" = 0,5 + E[u(x)] (par.4j "Option E[u]").
MARGIN_LEAF_MODES = ("p", "eu")
# Feste Arme A1/A2 (PREREG_entity_value_target.md par.4k): vier vom Rumpf abgekoppelte
# Ausgabebloecke des Margin-Kopfs fuer R1..R4. "none" = Bestand (keine Bloecke, state_dict
# und Ausgaenge unveraendert); "leaf" (A1) = die Suche liest in R1..R4 den Block der Runde,
# in R5 den Hauptausgang; "feed" (A2) = der Hauptausgang bekommt die vier
# Rundenverteilungen als Eingabe, die Suche liest ueberall den Hauptausgang. Index in
# dieser Liste = Puffer `margin_round_mode` (nur bei != "none" vorhanden).
MARGIN_ROUND_BLOCK_MODES = ("none", "leaf", "feed")

# rtv-Ablation Phase 1 (Task #84, 2026-07-24): Trainings-Varianten, die den
# `round_transition_value`-Override beim Target-Bau ignorieren -- OHNE neues
# Self-Play, rein um zu testen, ob `rtv` (81% der Self-Play-Kosten, siehe
# #80/#81) im Value-Target ueberhaupt Staerke beitraegt.
#   "default"  : Bestandsverhalten, byte-identisch zu vor Task #84 (rtv wird
#                wie gehabt bevorzugt, wo vorhanden).
#   "nortv"    : rtv-Override komplett deaktiviert -- Value-Target faellt fuer
#                ALLE Schritte auf die tanh-Margin-Formel (own_total/opp_total)
#                zurueck, der TD-Bootstrap-Blend (Punkt 6) bleibt unveraendert
#                oben drauf.
#   "nortv_r1" : rtv-Override NUR fuer Runde-1-Zustaende deaktiviert (Teil-
#                ersparnis -- Runde 1 ist der teuerste rtv-Fall, siehe #80),
#                Runden 2-5 verhalten sich wie "default". Rundenzuordnung je
#                Record: `step["state"]["round"]`, dieselbe Quelle wie
#                `tools/offline_diagnosis.py::load_val_samples`.
VALUE_TARGET_VARIANTS = ("default", "nortv", "nortv_r1")


# ENTPACK-STRATEGIE (Micro-Benchmark 2026-08-07, synthetisch, Batch=256,
# 200 Batches, 1 Thread -- echte Trainings-/Self-Play-Prozesse liefen
# parallel, Messung daher CPU-gedrosselt und konservativ):
#   baseline (heute, kein Packing, direkter uint8-Read):        ~0,72-0,86 s
#   (a) Entpacken PRO SAMPLE in __getitem__ (np.unpackbits/Sample):
#                                                                 ~1,48-1,82 s  (+70-110%)
#   (b1) Entpacken PRO BATCH, torch-Bit-Shift (nach Stack):      ~1,18-1,33 s  (+40-60%)
#   (b2) Entpacken PRO BATCH, EIN np.unpackbits-Aufruf auf den
#        gesamten Batch (NOCH VOR dem Device-Move):              ~0,48-0,52 s  (SCHNELLER als baseline!)
# Variante (a) verliert klar (256 einzelne Python/NumPy-Aufrufe je Batch).
# Variante (b2) gewinnt sogar gegen die heutige Baseline: das Stapeln vieler
# KLEINER gepackter Tensoren im DataLoader-`default_collate` (342/51 B je
# Sample) ist guenstiger als das Stapeln vieler GROSSER entpackter Tensoren
# (2.736/406 B je Sample), und EIN vektorisierter `np.unpackbits`-Aufruf ueber
# den ganzen Batch schlaegt den Mehraufwand des Entpackens. GEWAEHLTE
# VARIANTE: (b2) -- Entpacken einmal pro Batch in train.py, NOCH VOR dem
# `.to(device)`-Move (siehe `unpack_planes_batch`/`unpack_masks_batch` unten,
# Aufrufstellen in train.py). Ergebnis: 0% messbarer Overhead (eher ein
# kleiner Gewinn) statt der geforderten "hoechstens ~1-2%".
# Byte-Grenzen der gepackten Planes-Zeile (siehe NUM_BINARY_PLANES_CHANNELS):
#   [0 .. PLANES_PACKED_BINARY_BYTES)  = die 77 binaeren Kanaele, bitgepackt
#   [PLANES_PACKED_BINARY_BYTES .. )   = die wertetragenden Kanaele, ROH uint8
PLANES_BINARY_BITS = NUM_BINARY_PLANES_CHANNELS * 36          # 2772
PLANES_PACKED_BINARY_BYTES = (PLANES_BINARY_BITS + 7) // 8    # 347
PLANES_RAW_VALUE_BYTES = (NUM_PLANES_CHANNELS - NUM_BINARY_PLANES_CHANNELS) * 36  # 72
PLANES_PACKED_ROW_BYTES = PLANES_PACKED_BINARY_BYTES + PLANES_RAW_VALUE_BYTES     # 419


def unpack_planes_batch(packed: torch.Tensor) -> torch.Tensor:
    """Entpackt einen KOMPLETTEN Batch gepackter planes IN EINEM
    vektorisierten `np.unpackbits`-Aufruf (gewaehlte Variante b2, siehe
    Benchmark-Kommentar oben) -- NICHT pro Sample. `packed`:
    [B,PLANES_PACKED_ROW_BYTES] uint8 (CPU, NOCH VOR dem `.to(device)`-Move,
    siehe train.py) -> [B,NUM_PLANES_CHANNELS,6,6] uint8.

    ZWEITEILIG seit den Spezialfeld-Kanaelen: die ersten
    `NUM_BINARY_PLANES_CHANNELS` Kanaele sind bitgepackt (0/1), die restlichen
    tragen Werte > 1 und liegen ROH dahinter. Umkehrfunktion zu
    `corpus_dataset.py::_pack_planes` -- beide Seiten muessen dieselbe Grenze
    benutzen, sonst verschiebt sich der gesamte Kanalblock."""
    n = packed.shape[0]
    raw = packed.numpy()
    bits = np.unpackbits(raw[:, :PLANES_PACKED_BINARY_BYTES], axis=-1, count=PLANES_BINARY_BITS)
    if PLANES_RAW_VALUE_BYTES:
        flat = np.concatenate([bits, raw[:, PLANES_PACKED_BINARY_BYTES:]], axis=-1)
    else:
        flat = bits
    return torch.from_numpy(flat.reshape(n, NUM_PLANES_CHANNELS, 6, 6))


def unpack_masks_batch(packed: torch.Tensor) -> torch.Tensor:
    """Analog zu `unpack_planes_batch` fuer masks: [B,51] uint8 (CPU) ->
    [B,NUM_ACTIONS] uint8 (0/1)."""
    flat = np.unpackbits(packed.numpy(), axis=-1, count=NUM_ACTIONS)
    return torch.from_numpy(flat)






def points_dist_bins_from_state(state: dict) -> int:
    """Task #12: Bin-Zahl des Punkte-Kopfs AUS DEM CHECKPOINT ableiten.

    Der Verteilungs-Kopf (POINTS_DIST_BINS>0) hat eine andere Ausgabebreite als
    der Skalar-Kopf. Wer einen Checkpoint laedt, ohne das zu wissen, baut das
    falsche Modell und scheitert an einem Shape-Mismatch. Statt sich auf ein
    gespeichertes Feld zu verlassen (alte Checkpoints haben es nicht), wird die
    Zahl aus der Gewichtsform gelesen -- das funktioniert fuer JEDEN Checkpoint,
    auch rueckwirkend.

    Rueckgabe: 0 = Skalar-Kopf (Bestandsverhalten), sonst die Bin-Zahl.
    """
    w = state.get("points_head.2.weight")
    if w is None:
        return 0
    n = int(w.shape[0])
    return 0 if n <= 1 else n


RETIRED_HEAD_PREFIXES = ("ownership_head.", "endgame_head.", "moon_order_head.")
"""K7 (PREREG_entity_search_generations.md par.6, 2026-11-30): Koepfe, die es
nicht mehr gibt -- `ownership` (flach, 2D-Ablesung, Konjunktions-Erweiterung),
`endgame` und der Mondkopf `moon_order_head` (2026-12-28). Alt-Checkpoints (Tessa,
v34-b01, v35-b16, Entity-Stufe 1) tragen ihre Gewichte; `drop_retired_head_keys` laesst sie beim Laden mit Hinweis weg."""


def drop_retired_head_keys(state: dict, label: str = "") -> dict:
    """Gibt `state` ohne die Schluessel der stillgelegten Koepfe zurueck
    (`RETIRED_HEAD_PREFIXES`) und meldet, wie viele weggefallen sind. Das
    Original bleibt unveraendert (neues Dict)."""
    dropped = [k for k in state if k.startswith(RETIRED_HEAD_PREFIXES)]
    if not dropped:
        return state
    heads = sorted({k.split(".", 1)[0] for k in dropped})
    where = f" ({label})" if label else ""
    print(f"   Hinweis{where}: stillgelegte Koepfe {', '.join(heads)} im Checkpoint "
          f"({len(dropped)} Tensoren) -- beim Laden ignoriert (K7).")
    return {k: v for k, v in state.items() if k not in set(dropped)}


def opp_points_head_present(state: dict) -> bool:
    """Task #28 (PREREG_task28_aggression.md): ob ein Checkpoint den additiven
    `opp_points_head` (reine Gegner-Punkteprognose) traegt -- AUS DEM
    STATE_DICT abgeleitet, dasselbe Muster wie `points_dist_bins_from_state`/
    `encoder_from_state_dict`. Alt-Checkpoints ohne den Kopf liefern False und
    bleiben dadurch OHNE ihn ladbar/exportierbar (Additiv-Regel: kein
    zufallsinitialisierter Kopf wird stillschweigend an ein Alt-Modell
    angehaengt)."""
    return "opp_points_head.0.weight" in state


def value_head_variant_from_state(state: dict) -> str:
    """Task #34: 'tanh' (Skalar-Regressionskopf, Bestandsverhalten) oder
    'wdl' (2-Logit-Softmax-Klassifikationskopf) AUS DEM CHECKPOINT ableiten --
    dasselbe Muster wie `points_dist_bins_from_state`/`opp_points_head_present`.
    `value_head.2.weight` ist bei 'tanh' der letzte Linear-Layer VOR `Tanh()`
    (Ausgabebreite 1); bei 'wdl' ist es der letzte Linear-Layer des Kopfes
    (Ausgabebreite 2, rohe Logits -- Softmax passiert erst in `forward`, siehe
    dortigen Kommentar). Alt-Checkpoints (kein solcher Key, oder Breite 1)
    liefern 'tanh' und bleiben dadurch unveraendert ladbar/exportierbar."""
    # Ast M: der Margin-Kopf traegt seine Bereiche als Puffer (`margin_k_range`).
    if "margin_k_range" in state:
        return "margin"
    w = state.get("value_head.2.weight")
    if w is None:
        return "tanh"
    return "wdl" if int(w.shape[0]) == 2 else "tanh"


# g3-b09 (PREREG_entity_g3_window.md par.15): parametrischer Wert-HAUPTkopf am GEMEINSAMEN Netz
# (Formen wie g2-b51 am zurueckgebauten Tuerme-Netz; Klasse `ParametricMarginLogits` in parametric_margin.py).
# Code der Form im Puffer `value_head.3.param_mode` (1 = logistic, 2 = logistic2).
VALUE_HEAD_PARAM_MODES = ("logistic", "logistic2")
VALUE_HEAD_PARAM_KEY = "value_head.3.param_mode"
# Praefixe des Hauptausgangs, die beim warmen Start mit parametrischem Kopf NEU beginnen:
# die Ausgabeschicht `value_head.2` (P statt K Ausgaenge) und der Formpuffer `value_head.3`.
VALUE_HEAD_PARAM_FRESH_PREFIXES = ("value_head.2.", "value_head.3.")


def value_head_param_from_state(state: dict):
    """Form des parametrischen Wert-Hauptkopfs AUS DEN GEWICHTEN: None = freier Kopf (Bestand),
    sonst "logistic" / "logistic2" aus dem Puffer `value_head.3.param_mode`. Absichtlich NICHT in
    `checkpoint_model_kwargs`: Aufrufer reichen beide Kwarg-Quellen nebeneinander durch
    (`build_model_from_checkpoint` setzt `value_head_param_kwargs_from_state` selbst), ein
    doppeltes `value_head_param` brache dort ab."""
    if VALUE_HEAD_PARAM_KEY not in state:
        return None
    code = int(state[VALUE_HEAD_PARAM_KEY])
    if not 1 <= code <= len(VALUE_HEAD_PARAM_MODES):
        raise ValueError(f"{VALUE_HEAD_PARAM_KEY}={code} unbekannt")
    return VALUE_HEAD_PARAM_MODES[code - 1]


def value_head_param_kwargs_from_state(state: dict) -> dict:
    """`{"value_head_param": mode}` bei parametrischem Hauptkopf, sonst leer (Bestands-Checkpoints
    bekommen dieselben kwargs wie bisher)."""
    mode = value_head_param_from_state(state)
    return {} if mode is None else {"value_head_param": mode}


def state_for_param_head_warm(state: dict, model_state: dict, mode: str) -> tuple:
    """g3-b09: Start-Zustand fuer ein Modell MIT parametrischem Hauptkopf `mode`. Rueckgabe
    (neues Dict, Liste der Modell-Schluessel, die bewusst neu starten); das Original bleibt
    unberuehrt.

    * Start-Checkpoint mit FREIEM Margin-Kopf (K Ausgaenge): `value_head.2.*` und `value_head.3.*`
      fallen heraus, alles andere (auch die versteckte Schicht `value_head.0`) bleibt warm.
    * Start-Checkpoint mit parametrischem Kopf: muss dieselbe Form tragen (Fortsetzung, z.B.
      g3-b10 ab g3-b09), nichts faellt heraus, keine Schluessel sind neu.
    Streng (ValueError): Modell ohne parametrischen Kopf, anderes K, nicht formgleiche versteckte
    Schicht, andere Form im Checkpoint."""
    if model_state.get(VALUE_HEAD_PARAM_KEY) is None:
        raise ValueError("state_for_param_head_warm: das Modell traegt keinen parametrischen Kopf")
    model_mode = VALUE_HEAD_PARAM_MODES[int(model_state[VALUE_HEAD_PARAM_KEY]) - 1]
    if model_mode != mode:
        raise ValueError(f"state_for_param_head_warm: Modell hat Form {model_mode!r}, verlangt {mode!r}")
    loaded_mode = value_head_param_from_state(state)
    if loaded_mode is not None:
        if loaded_mode != mode:
            raise ValueError(f"der Start-Checkpoint traegt die Kopfform {loaded_mode!r}, das Modell "
                             f"{mode!r} (eine andere Form ueberschriebe die des Modells)")
        return dict(state), []
    if "margin_k_range" not in model_state:
        raise ValueError("state_for_param_head_warm: das Modell hat keinen Margin-Kopf")
    k_bins = int(model_state["margin_k_range"].numel())
    hidden = int(model_state["value_head.0.weight"].shape[0])
    out_w = state.get("value_head.2.weight")
    if out_w is None or tuple(out_w.shape) != (k_bins, hidden):
        got = None if out_w is None else tuple(out_w.shape)
        raise ValueError(f"der Start-Checkpoint traegt keinen freien Margin-Kopf mit {k_bins} Bereichen "
                         f"(value_head.2.weight {got}, erwartet {(k_bins, hidden)})")
    for k in ("value_head.0.weight", "value_head.0.bias"):
        if k not in state or tuple(state[k].shape) != tuple(model_state[k].shape):
            got = None if k not in state else tuple(state[k].shape)
            raise ValueError(f"versteckte Schicht des Wertkopfs nicht formgleich: {k} im Start-Checkpoint "
                             f"{got}, im Modell {tuple(model_state[k].shape)}")
    fresh = sorted(k for k in model_state if k.startswith(VALUE_HEAD_PARAM_FRESH_PREFIXES))
    out = {k: v for k, v in state.items() if not k.startswith(VALUE_HEAD_PARAM_FRESH_PREFIXES)}
    return out, fresh


def margin_head_kwargs_from_state(state: dict) -> dict:
    """Ast M: Konstruktorargumente des Margin-Kopfs AUS DEM CHECKPOINT (Puffer
    `margin_k_range`, `margin_residual`, `margin_leaf_mode`). Leer fuer jeden
    anderen Kopf, damit Bestands-Checkpoints dieselben kwargs bekommen wie bisher."""
    if "margin_k_range" not in state:
        return {}
    ks = state["margin_k_range"]
    kw = {"margin_k_min": int(ks[0]), "margin_k_max": int(ks[-1]),
          "margin_target": "rest" if bool(int(state["margin_residual"])) else "end",
          "margin_leaf_mode": MARGIN_LEAF_MODES[int(state["margin_leaf_mode"])]}
    # A1/A2 (par.4k): nur Checkpoints MIT Rundenbloecken tragen den Puffer; alle anderen
    # bekommen dieselben kwargs wie vor dem Einbau.
    if "margin_round_mode" in state:
        kw["margin_round_blocks"] = MARGIN_ROUND_BLOCK_MODES[int(state["margin_round_mode"])]
    return kw


def encoder_from_state_dict(state: dict) -> str:
    """Task #11 Phase 2 (M2.1): 'flat' oder '2d' AUS DEM CHECKPOINT ableiten --
    dasselbe Muster wie `points_dist_bins_from_state`. Ein 2D-Checkpoint
    (`Mosaic2DNet`) hat einen `conv.0.weight`-Key (Conv-Zweig), ein
    Flach-Checkpoint (`MosaicNet`) nicht. Funktioniert rückwirkend für JEDEN
    Checkpoint, kein zusätzliches Manifest-Feld nötig -- das optionale
    `encoder`-Feld im `.pth`-Dict (siehe `train.py`) ist nur ein
    Bequemlichkeits-/Dokumentationswert, keine Voraussetzung."""
    # Entity-Netze (`MosaicEntityNet`, Token-Trunk statt Conv) haben dieselben Eingaenge wie
    # das 2D-Netz und gelten fuer alle Daten- und Werkzeugpfade als "2d"; welche Klasse gebaut
    # wird, entscheidet `is_entity_state_dict`.
    return "2d" if ("conv.0.weight" in state or "conv.embed.weight" in state) else "flat"


class Mosaic2DNet(nn.Module):
    """2D-Encoder-Skelett (Task #11, Phase 1) -- Conv-Zweig auf
    `state_to_planes` [C,6,6] + Flach-Zweig auf `state_to_tensor` [input_size],
    späte Fusion, dann die Koepfe. Siehe archive/design_2d_encoder.md
    Abschnitt 5 für die Architektur-Begründung.

    KOEPFE (K7, PREREG_entity_search_generations.md par.6, 2026-11-30): policy,
    value, points, optional opp_points. Die
    Ausgabereihenfolge nennt `output_names()`; `forward` liefert das Tupel in
    genau dieser Reihenfolge, `named_outputs` macht daraus ein Dict. Die Engine
    liest die Ausgaenge per NAME (`net.rs::detect_core_outputs`). Der flache
    Vorgaenger `MosaicNet`, die Ownership-Koepfe (flach, 2D, Konjunktionen) und
    der Endgame- und der Mondkopf sind entfernt (`RETIRED_HEAD_PREFIXES`).

    `x_flat` ist ABSICHTLICH optional (Default `None` -> Nullen): für den
    reinen Rust-Lade-/Eval-Beweis exportiert `torch.onnx.export` das Modell
    mit NUR `x_planes` als Graph-Input (Rang 4 `[batch,C,6,6]`) -- passend zu
    `Net::load_auto`s Rang-basierter Layout-Erkennung (Teil A), die für Phase
    1 bewusst EIN Input pro Modell voraussetzt (siehe design_2d_encoder.md
    Abschnitt 6, offene Frage 3: ein echter Zwei-Input-Export ist eine
    mögliche spätere Erweiterung, kein Phase-1-Ziel). Für ein künftiges
    Training (Phase 2) wird `x_flat` regulär mitgegeben.
    """

    def __init__(self, input_size, num_actions=NUM_ACTIONS, hidden_size=HIDDEN_SIZE,
                 policy_hidden=256, value_hidden=64, points_dist_bins=POINTS_DIST_BINS,
                 planes_channels=NUM_PLANES_CHANNELS, conv_channels=48, conv_layers=2,
                 opp_points_head=False,
                 value_head_variant="tanh",
                 margin_k_min=MARGIN_K_MIN, margin_k_max=MARGIN_K_MAX,
                 margin_target="rest", margin_leaf_mode="p", margin_round_blocks="none",
                 input_rescale_v1=False, value_head_param=None):
        super().__init__()
        if value_head_variant not in VALUE_HEAD_VARIANTS:
            raise ValueError(
                f"Unbekannter value_head_variant={value_head_variant!r} -- "
                f"erlaubt: {VALUE_HEAD_VARIANTS}"
            )
        if margin_round_blocks not in MARGIN_ROUND_BLOCK_MODES:
            raise ValueError(f"margin_round_blocks={margin_round_blocks!r}, "
                             f"erlaubt: {MARGIN_ROUND_BLOCK_MODES}")
        if margin_round_blocks != "none" and value_head_variant != "margin":
            raise ValueError("margin_round_blocks gilt nur mit value_head_variant='margin'")
        # g3-b09: parametrischer Hauptkopf nur mit dem Margin-Kopf und nicht mit "feed" (dessen
        # Eingang ist um die Rundenverteilungen breiter, die Form ist dort nicht gemessen).
        if value_head_param is not None:
            if value_head_param not in VALUE_HEAD_PARAM_MODES:
                raise ValueError(f"value_head_param={value_head_param!r}, erlaubt None oder "
                                 f"{VALUE_HEAD_PARAM_MODES}")
            if value_head_variant != "margin":
                raise ValueError("value_head_param gilt nur mit value_head_variant='margin'")
            if margin_round_blocks == "feed":
                raise ValueError("value_head_param ist mit margin_round_blocks='feed' nicht vorgesehen")
        self.value_head_param = value_head_param
        self.margin_round_blocks = margin_round_blocks
        if value_head_variant == "margin":
            if margin_target not in MARGIN_TARGETS:
                raise ValueError(f"margin_target={margin_target!r}, erlaubt: {MARGIN_TARGETS}")
            if margin_leaf_mode not in MARGIN_LEAF_MODES:
                raise ValueError(f"margin_leaf_mode={margin_leaf_mode!r}, erlaubt: {MARGIN_LEAF_MODES}")
            if not (int(margin_k_min) < 0 < int(margin_k_max)):
                raise ValueError(f"Margin-Bereiche {margin_k_min}..{margin_k_max} muessen 0 umschliessen")
        self.input_size = input_size
        self.planes_channels = planes_channels

        # Conv-Zweig: 2-3 Lagen 3x3, 32-64 Kanäle (Vorschlag, siehe
        # design_2d_encoder.md Abschnitt 5) -- BatchNorm+ReLU analog zum
        # bestehenden `MosaicNet.body`. `padding=1` erhält die 6x6-Form über
        # alle Lagen (keine Downsample-Notwendigkeit bei so kleinem Brett).
        conv = []
        in_c = planes_channels
        for _ in range(conv_layers):
            conv += [
                nn.Conv2d(in_c, conv_channels, kernel_size=3, padding=1),
                nn.BatchNorm2d(conv_channels),
                nn.ReLU(),
            ]
            in_c = conv_channels
        self.conv = nn.Sequential(*conv)
        conv_flat_size = conv_channels * 6 * 6

        # Flach-Zweig: kleine Vorverarbeitung des nicht-räumlichen Rests
        # (Fabriken/Beutel/Chips/Scores/Musterreihen -- `state_to_tensor`
        # bleibt UNVERÄNDERT als Eingabequelle) auf eine feste Breite, bevor
        # beide Zweige fusioniert werden.
        self.flat_branch = nn.Sequential(
            nn.Linear(input_size, hidden_size),
            nn.BatchNorm1d(hidden_size),
            nn.ReLU(),
        )

        self.fusion = nn.Sequential(
            nn.Linear(conv_flat_size + hidden_size, hidden_size),
            nn.BatchNorm1d(hidden_size),
            nn.ReLU(),
            nn.Linear(hidden_size, hidden_size),
            nn.ReLU(),
        )

        # Köpfe (Klassendoku): Deklarationsreihenfolge = Bestand (dieselbe
        # Initialisierungsreihenfolge).
        if policy_hidden and policy_hidden > 0:
            self.policy_head = nn.Sequential(
                nn.Linear(hidden_size, policy_hidden),
                nn.ReLU(),
                nn.Linear(policy_hidden, num_actions),
            )
        else:
            self.policy_head = nn.Sequential(nn.Linear(hidden_size, num_actions))

        # Task #34: "tanh" = Skalar-Regressionskopf, Ausgabe in [-1,1]; "wdl" =
        # zwei rohe Logits, `forward` gibt an derselben Stelle `2*P(Sieg)-1` aus
        # (`net_mcts.rs::value_to_win_prob` liest das unveraendert).
        self.value_head_variant = value_head_variant
        if self.value_head_variant == "wdl":
            self.value_head = nn.Sequential(
                nn.Linear(hidden_size, value_hidden),
                nn.ReLU(),
                nn.Linear(value_hidden, 2),
            )
        elif self.value_head_variant == "margin":
            # Ast M (par.4j): ein Logit je ganzem Punkt k in [k_min, k_max], Raender
            # offen. Die Puffer machen den Checkpoint selbstbeschreibend
            # (`margin_head_kwargs_from_state`): Bereiche, Zielgroesse (Rest oder
            # Endmargin) und welcher Blattwert unter `value` ausgegeben wird.
            ks = torch.arange(int(margin_k_min), int(margin_k_max) + 1, dtype=torch.float32)
            # A2 (par.4k): der Hauptausgang liest neben den Rumpf-Features die vier
            # Rundenverteilungen (je K Bereiche, abgekoppelt), daher breiterer Eingang.
            value_in = hidden_size + (MARGIN_ROUND_BLOCKS * int(ks.numel())
                                      if margin_round_blocks == "feed" else 0)
            self.value_head = nn.Sequential(
                nn.Linear(value_in, value_hidden),
                nn.ReLU(),
                nn.Linear(value_hidden, int(ks.numel())),
            )
            self.register_buffer("margin_k_range", ks)
            self.register_buffer("margin_residual",
                                 torch.tensor(1 if margin_target == "rest" else 0, dtype=torch.long))
            self.register_buffer("margin_leaf_mode",
                                 torch.tensor(MARGIN_LEAF_MODES.index(margin_leaf_mode), dtype=torch.long))
            if value_head_param is not None:
                self._apply_value_head_param(value_head_param)
        else:
            self.value_head = nn.Sequential(
                nn.Linear(hidden_size, value_hidden),
                nn.ReLU(),
                nn.Linear(value_hidden, 1),
                nn.Tanh(),
            )

        self.points_dist_bins = int(points_dist_bins)
        if self.points_dist_bins > 0:
            self.points_head = nn.Sequential(
                nn.Linear(hidden_size, value_hidden),
                nn.ReLU(),
                nn.Linear(value_hidden, self.points_dist_bins),
            )
            edges = torch.linspace(-1.0, 1.0, self.points_dist_bins + 1)
            self.register_buffer("points_bin_edges", edges)
            self.register_buffer("points_bin_centers", (edges[:-1] + edges[1:]) / 2)
        else:
            self.points_head = nn.Sequential(
                nn.Linear(hidden_size, value_hidden),
                nn.ReLU(),
                nn.Linear(value_hidden, 1),
                nn.Tanh(),
            )

        # opp_points_head (Task #28): reine GEGNER-Punkteprognose, additiv,
        # standardmaessig AUS, Architektur wie der skalare `points_head`.
        self.has_opp_points_head = bool(opp_points_head)
        if self.has_opp_points_head:
            self.opp_points_head = nn.Sequential(
                nn.Linear(hidden_size, value_hidden),
                nn.ReLU(),
                nn.Linear(value_hidden, 1),
                nn.Tanh(),
            )

        # Feste Arme A1/A2 (PREREG_entity_value_target.md par.4k): vier Ausgabebloecke des
        # Margin-Kopfs fuer R1..R4, gerechnet auf den vom Rumpf ABGEKOPPELTEN Features
        # (`shared.detach()` in `forward`). Bauform je Block wie der Hauptausgang
        # (Linear hidden -> value_hidden, ReLU, Linear -> K): klein (je Block ~40k
        # Parameter bei 512/64/111) und ohne neue Breiten-Entscheidung. EIGENER
        # Parametersatz je Block statt eines geteilten Blocks mit Rundenauswahl: Block r
        # soll nur aus Zeilen der Runde r lernen (Nutzer: "jeder nur trainiert auf Runde
        # 1, 2, 3 oder 4"); eine geteilte Zwischenschicht koppelte die Runden wieder, und
        # genau diese Kopplung hat in par.10.31 die Schaerfe von R4/R5 in die fruehen
        # Runden getragen. Angelegt ZULETZT, damit alle anderen Module dieselbe
        # Initialisierung bekommen wie ohne Bloecke (bei "leaf" ist damit der Start von
        # Rumpf und Hauptausgang gleich dem Basislauf desselben Seeds). `MosaicEntityNet`
        # ersetzt den Raum-Zweig erst NACH diesem Konstruktor und legt die Bloecke darum
        # selbst danach an (`_defer_round_blocks`).
        self._round_block_dims = (hidden_size, value_hidden)
        if not self._defer_round_blocks:
            self._add_round_blocks()

        # g2-b13 Weg B (`engine/src/input_rescale.rs`): Skalierung IM GRAPHEN. Der
        # Marker steht im state_dict, damit strenges Laden eine Mischung der Fassungen
        # ablehnt; die beiden Teiler-/Faktorvektoren sind NICHT persistent (Konstanten
        # des Graphen, kein Checkpoint-Inhalt). Registriert ohne Zufallszug, die
        # Initialisierung aller Module bleibt gleich der ohne Flag.
        self.input_rescale_v1 = bool(input_rescale_v1)
        if self.input_rescale_v1:
            if int(planes_channels) <= SPECIAL_UNLOCK_DISTANCE_CHANNEL:
                raise ValueError(f"input_rescale_v1 braucht die Kanaele {SPECIAL_YIELD_CHANNEL}/"
                                 f"{SPECIAL_UNLOCK_DISTANCE_CHANNEL}, Netz hat {planes_channels}")
            self.register_buffer(INPUT_RESCALE_MARKER_KEY, torch.ones(1))
            # Teiler je Kanal (1.0 = unveraendert, Division durch 1 ist exakt), wie
            # `rescale_entity_tokens`: Kanal 77 / 6, Kanal 78 / 3.
            div = torch.ones(1, int(planes_channels), 1, 1)
            div[0, SPECIAL_YIELD_CHANNEL] = SPECIAL_YIELD_SCALE_V1
            div[0, SPECIAL_UNLOCK_DISTANCE_CHANNEL] = SPECIAL_UNLOCK_DISTANCE_SCALE_V1
            self.register_buffer("_planes_rescale_div", div, persistent=False)
            # Faktor je Flachstelle, nur an Buchungs-Breiten (`margin_booked_wanted`,
            # exakte Breite): die zwei letzten Werte mal 100/12.
            if is_margin_booked_width(int(input_size)):
                mul = torch.ones(1, int(input_size))
                mul[0, int(input_size) - MARGIN_BOOKED_VALUES:] = BOOKED_RESCALE_FACTOR_V1
                self.register_buffer("_flat_rescale_mul", mul, persistent=False)
            else:
                self._flat_rescale_mul = None

    # Unterklassen, die nach `Mosaic2DNet.__init__` noch Module anlegen, setzen das und
    # rufen `_add_round_blocks()` am Ende ihres eigenen Konstruktors.
    _defer_round_blocks = False

    # par.5d (Form-Feld, PREREG_entity_shared_base_towers.md): Export-Schalter fuer die zwei
    # Margin-Momente `value_m1` = E[x] und `value_m2` = E[x^2] (x = Endmargin in Punkten aus
    # Sicht des Ziehenden, dieselbe Verteilung und x-Achse wie `value_p`). Klassenattribut,
    # kein Puffer: steht nicht im state_dict; nur der Export setzt es je Instanz auf True.
    # Aus (Default) = Ausgaenge, Graph und Training bitgleich zum Stand vor dem Schalter.
    export_margin_moments = False

    def _apply_value_head_param(self, mode: str):
        """g3-b09: macht aus dem freien Hauptausgang (Linear, ReLU, Linear -> K) den parametrischen
        (Linear, ReLU, Linear -> P, `ParametricMarginLogits`); Start Lage 0, Skala aus PARAM_START_SD
        fuer jede Eingabe (letzte Schicht Gewicht 0, Bias auf den Startwert). Die versteckte Schicht
        bleibt DIESELBE (gleiche Anfangsgewichte wie ohne den Knopf), und die neue letzte Schicht
        entsteht mit abgezweigtem Zufallsgenerator, sodass der globale Zustand danach dem des
        freien Baus gleicht; bei gleichem Seed bleibt Batch-Reihenfolge und Rest-Init identisch
        zum Lauf ohne den Knopf (Paarung g3-b09 gegen g3-b01)."""
        import math
        from parametric_margin import (PARAM_SCALE_MIN, PARAM_START_SD, ParametricMarginLogits,
                                       _inv_softplus)
        ks = self.margin_k_range
        logits = ParametricMarginLogits(int(ks[0]), int(ks[-1]), mode)
        first = self.value_head[0]
        with torch.random.fork_rng(devices=[]):
            last = nn.Linear(int(first.out_features), logits.n_params)
        s0 = PARAM_START_SD * math.sqrt(3.0) / math.pi
        with torch.no_grad():
            last.weight.zero_()
            last.bias.zero_()
            last.bias[1:] = _inv_softplus(s0 - PARAM_SCALE_MIN)
        self.value_head = nn.Sequential(first, nn.ReLU(), last, logits)

    def _add_round_blocks(self):
        """A1/A2 (par.4k): die vier Rundenbloecke und der Puffer `margin_round_mode`; bei
        "none" nichts (state_dict und Initialisierungsfolge wie vor dem Einbau)."""
        if self.margin_round_blocks == "none":
            return
        hidden_size, value_hidden = self._round_block_dims
        k_bins = int(self.margin_k_range.numel())
        self.margin_round_heads = nn.ModuleList([
            nn.Sequential(nn.Linear(hidden_size, value_hidden), nn.ReLU(),
                          nn.Linear(value_hidden, k_bins))
            for _ in range(MARGIN_ROUND_BLOCKS)])
        self.register_buffer("margin_round_mode", torch.tensor(
            MARGIN_ROUND_BLOCK_MODES.index(self.margin_round_blocks), dtype=torch.long))

    def output_names(self) -> list[str]:
        """ONNX-/Tupel-Reihenfolge der Ausgaenge (K7). Einzige Quelle fuer
        `forward`, `named_outputs` und `export_onnx.py`."""
        names = ["policy", "value"]
        names.append("points")
        if self.points_dist_bins > 0:
            names.append("points_dist")
        if self.value_head_variant == "wdl":
            names.append("value_wdl_logits")
        if self.value_head_variant == "margin":
            names += ["margin_logits", "value_p", "value_eu"]
        if self.has_opp_points_head:
            names.append("opp_points")
        # A1/A2 (par.4k): Zusatzausgaenge ADDITIV hinten, bestehende Namen und ihre
        # Reihenfolge bleiben (K7: die Engine liest nach Namen).
        #   margin_round_logits [B, 4, K]: Logits der Bloecke R1..R4 (beide Arme).
        #   A1 zusaetzlich: margin_leaf_logits [B, K] = die Logits, die `value`/`value_p`/
        #   `value_eu` lesen (Block der Runde in R1..R4, Hauptausgang sonst), und
        #   value_p_main/value_eu_main = V_P/V_EU des Hauptausgangs zur Kontrolle.
        if self.margin_round_blocks != "none":
            names.append("margin_round_logits")
        if self.margin_round_blocks == "leaf":
            names += ["margin_leaf_logits", "value_p_main", "value_eu_main"]
        # par.5d: die zwei Momente ganz hinten, nur mit Schalter und nur beim Margin-Kopf
        # (die Engine liest sie per exaktem Namen und nur zusammen mit `value_p`).
        if self.export_margin_moments and self.value_head_variant == "margin":
            names += ["value_m1", "value_m2"]
        return names

    def analyze_capacity(self, x_planes, x_flat):
        """Netzauslastung (Dead-Ratio, Aktiv-Rate, effektiver Rang), fuer den 2D-Encoder
        (2026-09-06; bis dahin sprang train.py Schritt 5b bei jedem 2D-Netz
        mit "Auslastungsanalyse uebersprungen" ueber, also seit v19 fuer jeden
        Champion). Je ReLU-Schicht: Dead-Ratio (Einheit fuer ALLE Samples 0),
        Aktiv-Rate und effektiver Rang der zentrierten Aktivierungen. Im
        Conv-Zweig ist die Einheit der KANAL (ueber Samples und die 36 Zellen),
        der Rang wird auf [B, C*36] gerechnet. Schluessel: conv1.., flat,
        fusion1, fusion2."""
        self.eval()
        acts = []
        with torch.no_grad():
            h = x_planes
            k = 0
            for layer in self.conv:
                h = layer(h)
                if isinstance(layer, nn.ReLU):
                    k += 1
                    acts.append((f"conv{k}", h))
            c = h.flatten(1)
            f = x_flat
            for layer in self.flat_branch:
                f = layer(f)
                if isinstance(layer, nn.ReLU):
                    acts.append(("flat", f))
            z = torch.cat([c, f], dim=1)
            k = 0
            for layer in self.fusion:
                z = layer(z)
                if isinstance(layer, nn.ReLU):
                    k += 1
                    acts.append((f"fusion{k}", z))
        results = {}
        for name, a in acts:
            if a.dim() == 4:  # [B, C, 6, 6]: Einheit = Kanal
                per_unit_active = (a > 1e-6).flatten(2).any(dim=2).any(dim=0)
                n_units = a.shape[1]
                a2 = a.flatten(1)
            else:
                per_unit_active = (a > 1e-6).any(dim=0)
                n_units = a.shape[1]
                a2 = a
            dead = int((~per_unit_active).sum().item())
            active_rate = (a > 1e-6).float().mean().item()
            a_centered = (a2 - a2.mean(dim=0, keepdim=True)).float()
            try:
                sv = torch.linalg.svdvals(a_centered)
                sv = sv[sv > 1e-10]
                if len(sv) > 0:
                    pr = sv / sv.sum()
                    eff_rank = torch.exp(-(pr * torch.log(pr)).sum()).item()
                else:
                    eff_rank = 0.0
            except Exception:
                eff_rank = float("nan")
            rank_base = min(a2.shape[0], a2.shape[1])
            results[name] = {
                "n_neurons": n_units, "dead": dead, "dead_ratio": dead / n_units if n_units else 0.0,
                "active_rate": active_rate, "eff_rank": eff_rank,
                "rank_pct": eff_rank / rank_base if rank_base else 0.0,
                "rank_base": rank_base,
            }
        return results

    def forward(self, x_planes, x_flat=None):
        if x_flat is None:
            x_flat = torch.zeros(
                x_planes.shape[0], self.input_size, dtype=x_planes.dtype, device=x_planes.device
            )
        elif not torch.jit.is_tracing() and x_flat.shape[-1] > self.input_size:
            # Beim ONNX-Export (Tracing) ist die Breite ein Tensor; der Vergleich loeste die
            # TracerWarning "Converting a tensor to a Python boolean" aus. Der Export fuettert
            # immer genau `input_size`, der Zweig ist dort stets False: der Graph bleibt gleich.
            # Additive Eingabe-Regel wie in der Engine (`net.rs::split_planes_flat_batch_src`
            # schneidet den Flachteil auf die MODELL-Breite): ein aelteres Netz bekommt von
            # einem breiteren Encoder nur seine ersten `input_size` Werte. Ohne diesen
            # Schnitt scheiterte `tools/platt_fit.py` am 2026-09-18 an "1x888 and 884x512"
            # (config.INPUT_SIZE 888, Champion b09 mit 884).
            x_flat = x_flat[..., : self.input_size]
        # g2-b13 (`input_rescale.rs`): Trunk und Flach-Zweig lesen skalierte KOPIEN,
        # NACH dem Schnitt auf Modellbreite; m_now und Runde (`_margin_value`,
        # `round_from_flat`) lesen unten weiter das ROHE `x_flat`.
        x_planes_in, x_flat_in = self.rescale_inputs(x_planes, x_flat)
        c, flat_values, items = self._trunk(x_planes_in, x_flat_in)
        f = self.flat_branch(flat_values)
        shared = self.fusion(torch.cat([c, f], dim=1))

        pts_out = self.points_head(shared)
        pts_logits = None
        if self.points_dist_bins > 0:
            pts_logits = pts_out
            probs = torch.softmax(pts_logits, dim=-1)
            pts_out = (probs * self.points_bin_centers).sum(dim=-1, keepdim=True)

        # Task #34: "wdl" -> Softmax -> P(Sieg), an derselben Position/Skala
        # wie der Tanh-Kopf als `2*P(Sieg)-1`; die rohen Logits gehen zusaetzlich
        # raus (`value_wdl_logits`), fuer die Kreuzentropie in train.py.
        # A1/A2 (par.4k): Rundenbloecke auf den abgekoppelten Rumpf-Features; kein
        # Gradient aus den Bloecken in den Rumpf.
        round_logits = None
        if self.margin_round_blocks != "none":
            shared_d = shared.detach()
            round_logits = torch.stack([blk(shared_d) for blk in self.margin_round_heads], dim=1)
        if self.margin_round_blocks == "feed":
            # A2: die vier Rundenverteilungen als weitere Eingabe des Hauptausgangs,
            # abgekoppelt (kein Gradient vom Hauptausgang zurueck in die Bloecke).
            feed = torch.softmax(round_logits.detach(), dim=-1).flatten(1)
            value_raw = self.value_head(torch.cat([shared, feed], dim=1))
        else:
            value_raw = self.value_head(shared)
        value_wdl_logits = None
        margin_heads = None
        if self.value_head_variant == "wdl":
            value_wdl_logits = value_raw
            p_win = torch.softmax(value_wdl_logits, dim=-1)[:, 1:2]
            value_out = 2.0 * p_win - 1.0
        elif self.value_head_variant == "margin" and self.margin_round_blocks == "leaf":
            # A1: `value`/`value_p`/`value_eu` lesen den Block der Runde (R1..R4) bzw. den
            # Hauptausgang (sonst); `margin_logits` bleibt der Hauptausgang (sein
            # Trainingsziel), der Hauptausgang steht zusaetzlich als *_main im Netz.
            leaf_logits = self.margin_leaf_logits(value_raw, round_logits, x_flat)
            # par.5d: Momente aus den Blatt-Logits (dieselben wie `value_p`), nicht vom Hauptausgang.
            value_out, margin_heads = self._margin_value(leaf_logits, x_flat,
                                                         with_moments=self.export_margin_moments)
            _, main_heads = self._margin_value(value_raw, x_flat)
            margin_heads.update({"margin_logits": value_raw, "margin_leaf_logits": leaf_logits,
                                 "value_p_main": main_heads["value_p"],
                                 "value_eu_main": main_heads["value_eu"]})
        elif self.value_head_variant == "margin":
            value_out, margin_heads = self._margin_value(value_raw, x_flat,
                                                         with_moments=self.export_margin_moments)
        else:
            value_out = value_raw

        # Reihenfolge = `output_names()` = ONNX-Ausgabereihenfolge.
        heads = {"policy": self._policy(shared, items), "value": value_out, "points": pts_out}
        if pts_logits is not None:
            heads["points_dist"] = pts_logits
        if value_wdl_logits is not None:
            heads["value_wdl_logits"] = value_wdl_logits
        if margin_heads is not None:
            heads.update(margin_heads)
        if self.has_opp_points_head:
            heads["opp_points"] = self.opp_points_head(shared)
        if round_logits is not None:
            heads["margin_round_logits"] = round_logits
        return tuple(heads[n] for n in self.output_names())

    def _trunk(self, x_planes, x_flat):
        """(Raum-Merkmale fuer die Fusion, Eingang des Flach-Zweigs, Dinge fuer `_policy`); ohne Dinge der ganze Flachvektor."""
        return self._spatial(x_planes, x_flat).flatten(1), x_flat, None

    def _policy(self, shared, items):
        return self.policy_head(shared)

    def _spatial(self, x_planes, x_flat):
        """Raum-Zweig auf den (skalierten) Eingaben. Hier nur `conv(x_planes)`; das Entity-Netz mit
        Reihen-Info ueberschreibt es (der Trunk braucht dort auch den Flachvektor)."""
        return self.conv(x_planes)

    def rescale_inputs(self, x_planes, x_flat):
        """g2-b13 Weg B: die Eingaben, die Trunk und Flach-Zweig sehen. Ohne Flag
        unveraendert (dieselben Tensoren, Graph wie Bestand); mit Flag neue Tensoren:
        Kanal 77 / 6, Kanal 78 / 3, an Buchungs-Breiten die zwei letzten Flachwerte
        mal 100/12 (Spiegel: `engine/src/input_rescale.rs` `rescale_entity_tokens`,
        `rescale_entity_flat`). Die Eingabetensoren bleiben unberuehrt."""
        if not self.input_rescale_v1:
            return x_planes, x_flat
        x_planes = x_planes / self._planes_rescale_div.to(x_planes.dtype)
        if self._flat_rescale_mul is not None:
            x_flat = x_flat * self._flat_rescale_mul.to(x_flat.dtype)
        return x_planes, x_flat

    def round_from_flat(self, x_flat):
        """A1/A2 (par.4k): Runde des Zustands aus dem Flachvektor (`config.FLAT_ROUND_INDEX`,
        Skala `FLAT_ROUND_SCALE`), gerundet wie `margin_now_from_flat` (fp16-Cache).
        Ergebnis [B, 1] float; ohne Flachvektor (Nullen) 0, also "keine Runde 1..4"."""
        return torch.round(x_flat[:, FLAT_ROUND_INDEX:FLAT_ROUND_INDEX + 1] * FLAT_ROUND_SCALE)

    def margin_leaf_logits(self, main_logits, round_logits, x_flat):
        """A1 (par.4k): die Logits, die die Suche liest -- Block r in Runde r = 1..4, sonst
        (R5, oder Runde nicht lesbar) der Hauptausgang. Auswahl per `where`, damit der
        ONNX-Graph sie ohne Gather traegt."""
        r = self.round_from_flat(x_flat).to(main_logits.dtype)
        out = main_logits
        for i in range(MARGIN_ROUND_BLOCKS):
            out = torch.where(r == float(i + 1), round_logits[:, i, :], out)
        return out

    def margin_round_values(self, round_logits, x_flat):
        """A1/A2 (par.4k): V_P und V_EU jedes Blocks, je [B, 4] (Formel `_margin_value`
        mit dem m_now der Zeile). Fuer die Auswertung der Bloecke selbst je Runde."""
        probs = torch.softmax(round_logits, dim=-1)                       # [B, 4, K]
        ks = self.margin_k_range.to(probs.dtype).view(1, 1, -1)
        m_now = self.margin_now_from_flat(x_flat).to(probs.dtype).view(-1, 1, 1)
        x = ks + m_now * self.margin_residual.to(probs.dtype)
        win = (x > 0).to(probs.dtype) + 0.5 * (x == 0).to(probs.dtype)
        v_p = (probs * win).sum(dim=-1)
        v_eu = (probs * torch.sigmoid(MARGIN_UTILITY_K * x)).sum(dim=-1)
        return v_p, v_eu

    def margin_now_from_flat(self, x_flat):
        """Ast M: verbuchte Margin m_now = Punktestand Ego minus Gegner, aus dem
        Flachvektor (Stellen `config.FLAT_EGO_SCORE_INDEX`/`FLAT_OPP_SCORE_INDEX`,
        Skala `FLAT_SCORE_SCALE`). Gerundet, weil der Punktestand ganzzahlig ist und
        der Cache den Flachvektor als fp16 haelt (score/100 traegt dort bis ~2,0 eine
        Aufloesung unter 0,01). Ergebnis [B, 1].

        par.6c: hat das Modell eine Buchungs-Breite (`self.input_size` in
        `margin_booked_features.MARGIN_BOOKED_WIDTHS`), kommt die offene
        Rundenabrechnung dazu: die beiden LETZTEN Flachwerte `[d_ego/100, d_opp/100]`,
        je fuer sich gerundet (`engine/src/entity_infer.rs` `margin_now_from_flat`
        rechnet genauso). Die Entscheidung faellt an der Modellbreite (Python-int),
        der ONNX-Graph traegt nur den gewaehlten Zweig."""
        # S4-Variante (Modellbreite OHNE Loeser-Werte): der Gegner-Block beginnt eine Stelle frueher,
        # entschieden an der Modellbreite (wie die Engine), nicht am Knopf des laufenden Prozesses.
        opp_index = (FLAT_OPP_SCORE_INDEX_LEGACY - 1 if is_solver_free_width(int(self.input_size))
                     else FLAT_OPP_SCORE_INDEX_LEGACY)
        ego = torch.round(x_flat[:, FLAT_EGO_SCORE_INDEX:FLAT_EGO_SCORE_INDEX + 1] * FLAT_SCORE_SCALE)
        opp = torch.round(x_flat[:, opp_index:opp_index + 1] * FLAT_SCORE_SCALE)
        if is_margin_booked_width(int(self.input_size)):
            off = int(self.input_size) - MARGIN_BOOKED_VALUES
            ego = ego + torch.round(x_flat[:, off:off + 1] * FLAT_SCORE_SCALE)
            opp = opp + torch.round(x_flat[:, off + 1:off + 2] * FLAT_SCORE_SCALE)
        return ego - opp

    def _margin_value(self, logits, x_flat, with_moments=False):
        """Ast M (par.4j): aus den Logits je Bereich k die Siegwahrscheinlichkeit.

        x_k = m_now + k (Rest-Kopf) bzw. x_k = k (Endmargin-Kopf);
        V_P = Summe p_k (1[x_k > 0] + 0,5 1[x_k = 0]),
        V_EU = Summe p_k sigmoid(MARGIN_UTILITY_K x_k) = 0,5 + E[u(x)].
        `value` = 2 V - 1 mit V nach `margin_leaf_mode`, dieselbe Skala wie der
        WDL-Kopf (`(v+1)/2` liest P(Sieg)).

        par.5d (Form-Feld): mit `with_moments` zusaetzlich `value_m1` = Summe p_k x_k und
        `value_m2` = Summe p_k x_k^2, [B, 1], auf DENSELBEN p_k und x_k. Die Randbereiche
        zaehlen mit ihrem Bereichswert k wie bei V_P (Spiegel `engine/src/entity_infer.rs`
        `margin_moments`). Ohne den Schalter entsteht kein zusaetzlicher Rechenschritt."""
        probs = torch.softmax(logits, dim=-1)
        ks = self.margin_k_range.to(probs.dtype).view(1, -1)
        m_now = self.margin_now_from_flat(x_flat).to(probs.dtype)
        x = ks + m_now * self.margin_residual.to(probs.dtype)
        win = (x > 0).to(probs.dtype) + 0.5 * (x == 0).to(probs.dtype)
        v_p = (probs * win).sum(dim=-1, keepdim=True)
        v_eu = (probs * torch.sigmoid(MARGIN_UTILITY_K * x)).sum(dim=-1, keepdim=True)
        v = torch.where(self.margin_leaf_mode == 0, v_p, v_eu)
        heads = {"margin_logits": logits, "value_p": v_p, "value_eu": v_eu}
        if with_moments:
            heads["value_m1"] = (probs * x).sum(dim=-1, keepdim=True)
            heads["value_m2"] = (probs * x * x).sum(dim=-1, keepdim=True)
        return 2.0 * v - 1.0, heads


def named_outputs(model, out) -> dict:
    """K7: das Ausgabetupel von `model(...)` als Dict nach `output_names()`.
    Fehlende Koepfe (z.B. `points_dist`) fehlen im Dict; Aufrufer
    nehmen `.get(...)`."""
    names = model.output_names()
    if len(names) != len(out):
        raise ValueError(f"Ausgabetupel hat {len(out)} Eintraege, output_names() nennt {names}")
    return dict(zip(names, out))


class _EntityAttention(nn.Module):
    """Mehrkopf-Attention aus Grundoperationen (Linear, MatMul, Softmax), damit der ONNX-Export
    keine fusionierten Torch-Operatoren enthaelt (PREREG_entity_attention_architecture.md
    par.7a/7b: diese Form laedt unter tract 0.21 und 0.23)."""

    def __init__(self, d_model: int, heads: int):
        super().__init__()
        if d_model % heads != 0:
            raise ValueError(f"d_model={d_model} nicht durch heads={heads} teilbar")
        self.heads, self.dk = heads, d_model // heads
        self.qkv = nn.Linear(d_model, 3 * d_model)
        self.out = nn.Linear(d_model, d_model)

    def forward(self, x, hide=None):
        """`hide` [B, 1, 1, T]: 0 = sichtbar, stark negativ = von keinem Token gelesen (leere Plaetze, shared_items.py)."""
        b, t, d = x.shape
        q, k, v = self.qkv(x).chunk(3, dim=-1)
        q = q.reshape(b, t, self.heads, self.dk).transpose(1, 2)
        k = k.reshape(b, t, self.heads, self.dk).transpose(1, 2)
        v = v.reshape(b, t, self.heads, self.dk).transpose(1, 2)
        scores = torch.matmul(q, k.transpose(-2, -1))
        if hide is not None:   # vor der Skala: der Rechenkern liest sie als Faktor direkt vor dem Softmax
            scores = scores + hide
        att = torch.softmax(scores * (self.dk ** -0.5), dim=-1)
        y = torch.matmul(att, v).transpose(1, 2).reshape(b, t, d)
        return self.out(y)


class _EntityBlock(nn.Module):
    """Pre-LN-Encoder-Block: x + Attn(LN(x)), dann x + FFN(LN(x))."""

    def __init__(self, d_model: int, heads: int, ffn_mult: int = 2):
        super().__init__()
        self.norm1 = nn.LayerNorm(d_model)
        self.attn = _EntityAttention(d_model, heads)
        self.norm2 = nn.LayerNorm(d_model)
        self.ffn = nn.Sequential(nn.Linear(d_model, ffn_mult * d_model), nn.ReLU(),
                                 nn.Linear(ffn_mult * d_model, d_model))

    def forward(self, x, hide=None):
        x = x + self.attn(self.norm1(x), hide)
        return x + self.ffn(self.norm2(x))


class EntityCellTrunk(nn.Module):
    """Token-Trunk ueber die 36 Zellen des 6x6-Rasters (PREREG_entity_attention_architecture.md,
    Arm `fs_entity`, Zell-Variante aus den Planes).

    Eingang: `x_planes` [B, C, 6, 6], dieselben Ebenen wie beim 2D-Netz (je Zelle beide Bretter,
    Geometrie-Masken, Erreichbarkeit, Spezialfeld). Jede Zelle wird ein Token mit C Merkmalen,
    linear auf `d_model` eingebettet, plus eine gelernte Positions-Einbettung je Zelle (die
    Wertungsgeometrie haengt an der Position). Danach `layers` Pre-LN-Bloecke und eine LayerNorm.
    Ausgang: [B, 36, d_model]; `Mosaic2DNet.forward` flacht ihn ab wie den Conv-Ausgang.

    `heads` liegt als Puffer im state_dict, damit ein Checkpoint seine Bauform vollstaendig
    traegt (`build_model_from_checkpoint` leitet d_model, Schichten und Koepfe daraus ab)."""

    def __init__(self, planes_channels: int, d_model: int = 64, layers: int = 2, heads: int = 4,
                 row_info_width: int | None = None):
        super().__init__()
        # Schritt B (par.4i-h-8): `row_info_width` = Flachbreite -> die Planes bekommen 16 berechnete
        # Reihen-Kanaele angehaengt, `embed` hat C+16 Eingaenge; `in_channels` bleibt C (Zahl der
        # Eingabe-Kanaele, die Aufrufer fuettern). None = Bestand, nichts aendert sich.
        self.in_channels = planes_channels
        self.d_model = d_model
        self.row_info = RowInfoLayer(row_info_width) if row_info_width is not None else None
        self.embed = nn.Linear(planes_channels + (ROW_INFO_CHANNELS if row_info_width is not None else 0), d_model)
        self.pos = nn.Parameter(torch.zeros(1, 36, d_model))
        nn.init.normal_(self.pos, std=0.02)
        self.blocks = nn.ModuleList([_EntityBlock(d_model, heads) for _ in range(layers)])
        self.norm = nn.LayerNorm(d_model)
        self.register_buffer("heads", torch.tensor(heads, dtype=torch.long))

    def forward(self, x_planes, x_flat=None, extra_tokens=None, hide=None):
        b = x_planes.shape[0]
        x = x_planes.reshape(b, self.in_channels, 36).transpose(1, 2)
        if self.row_info is not None:
            if x_flat is None:
                raise ValueError("EntityCellTrunk mit Reihen-Info braucht den Flachvektor (x_flat)")
            x = torch.cat([x, self.row_info(x_flat, x_planes).to(x.dtype)], dim=-1)   # Token [B,36,C+16]
        x = self.embed(x) + self.pos
        if extra_tokens is not None:   # weitere Tokens ohne Platzkennung (shared_items.py), Ausgang [B, 36 + n, d]
            x = torch.cat([x, extra_tokens], dim=1)
        for blk in self.blocks:
            x = blk(x, hide)
        return self.norm(x)


class MosaicEntityNet(Mosaic2DNet):
    """Entity-Netz (PREREG_entity_attention_architecture.md, Arm `fs_entity`): identisch zu
    `Mosaic2DNet` bis auf den Raum-Zweig, statt Conv ein Attention-Trunk ueber die 36 Zellen.

    Gleiche Eingaenge (`x_planes`, `x_flat`), gleiche Koepfe und Ausgabereihenfolge, gleiche
    ONNX-Eingangsnamen beim Export. Damit laedt `net.rs` das Netz ueber das bestehende Layout
    `PlanesPlusFlat`, und Datensatz, Cache und Rust-Merkmale bleiben unveraendert.
    ADDITIV: ersetzt `Mosaic2DNet` nicht."""

    def __init__(self, input_size, num_actions=NUM_ACTIONS, hidden_size=HIDDEN_SIZE,
                 d_model=48, entity_layers=2, entity_heads=4,
                 planes_channels=NUM_PLANES_CHANNELS, entity_row_info=False, shared_items=False, **kwargs):
        # Der Fusions-Eingang des Elternteils ist conv_channels * 36; mit
        # conv_channels = d_model passt er genau auf den abgeflachten Token-Ausgang.
        super().__init__(input_size, num_actions=num_actions, hidden_size=hidden_size,
                         planes_channels=planes_channels, conv_channels=d_model, conv_layers=1,
                         **kwargs)
        self.entity_row_info = bool(entity_row_info)
        self.conv = EntityCellTrunk(planes_channels, d_model, entity_layers, entity_heads,
                                    row_info_width=int(input_size) if entity_row_info else None)
        if self.entity_row_info:
            # Puffer ohne Zufallszug: macht den Checkpoint selbstbeschreibend (Muster INPUT_RESCALE_MARKER_KEY).
            self.register_buffer(ROW_INFO_MARKER_KEY, torch.ones(1))
        # A1/A2 (par.4k): Rundenbloecke erst nach dem Token-Trunk, damit alle anderen
        # Module bei gleichem Seed so initialisiert werden wie ohne Bloecke.
        self._add_round_blocks()
        self.shared_items = None
        if shared_items:
            shx.install_shared_items(self)

    _defer_round_blocks = True

    def _trunk(self, x_planes, x_flat):
        if self.shared_items is None:
            return super()._trunk(x_planes, x_flat)
        tokens, present = self.shared_items.tokens(x_flat)
        out = self.conv(x_planes, x_flat, extra_tokens=tokens, hide=self.shared_items.hide(present))
        items = shx.split_groups(out[:, 36:] * present.unsqueeze(-1))
        return out[:, :36].flatten(1), self.shared_items.flat_values(x_flat, items), items

    def _policy(self, shared, items):
        if self.shared_items is None:
            return self.policy_head(shared)
        hidden, act, rest = self.policy_head
        context = act(hidden(shared))
        return self.shared_items.moves(context, rest(context), items)

    def _spatial(self, x_planes, x_flat):
        """Token-Trunk; mit Reihen-Info liest er zusaetzlich den Flachvektor (par.4i-h-8)."""
        if self.entity_row_info:
            return self.conv(x_planes, x_flat)
        return self.conv(x_planes)

    def analyze_capacity(self, x_planes, x_flat):
        """Auslastung wie beim Elternteil, ohne Conv-Ebenen: Flach-Zweig und Fusion."""
        self.eval()
        acts = []
        with torch.no_grad():
            c, f, _ = self._trunk(x_planes, x_flat)
            for layer in self.flat_branch:
                f = layer(f)
                if isinstance(layer, nn.ReLU):
                    acts.append(("flat", f))
            z = torch.cat([c, f], dim=1)
            k = 0
            for layer in self.fusion:
                z = layer(z)
                if isinstance(layer, nn.ReLU):
                    k += 1
                    acts.append((f"fusion{k}", z))
        results = {}
        for name, a in acts:
            per_unit_active = (a > 1e-6).any(dim=0)
            n_units = a.shape[1]
            dead = int((~per_unit_active).sum().item())
            results[name] = {"n_neurons": n_units, "dead": dead,
                             "dead_ratio": dead / n_units if n_units else 0.0,
                             "active_rate": (a > 1e-6).float().mean().item()}
        return results


def is_entity_state_dict(state: dict) -> bool:
    """True fuer Checkpoints von `MosaicEntityNet` (Token-Trunk statt Conv)."""
    return "conv.embed.weight" in state


def entity_hparams_from_state(state: dict) -> dict:
    """Bauform eines Entity-Checkpoints aus seinen Gewichten: d_model, Schichten, Koepfe,
    Planes-Kanaele."""
    w = state["conv.embed.weight"]
    layers = len({k.split(".")[2] for k in state if k.startswith("conv.blocks.")})
    hp = {"d_model": int(w.shape[0]), "planes_channels": int(w.shape[1]),
          "entity_layers": layers, "entity_heads": int(state["conv.heads"])}
    if is_row_info_state(state):
        # Schritt B: `embed` hat C+16 Eingaenge, `planes_channels` zaehlt die Eingabe-Kanaele ohne die 16.
        hp["planes_channels"] -= ROW_INFO_CHANNELS
        hp["entity_row_info"] = True
    if shx.is_shared_items_state(state):
        hp["shared_items"] = True
    return hp


def checkpoint_model_kwargs(state: dict) -> dict:
    """K7: die Kopf-Konstruktorargumente eines 2D-/Entity-Checkpoints AUS DEM
    STATE_DICT (Muster `points_dist_bins_from_state`). Gemeinsam fuer
    `build_model_from_checkpoint` und `export_onnx.py`, damit beide dasselbe
    Modell bauen."""
    return dict(points_dist_bins=points_dist_bins_from_state(state),
                opp_points_head=opp_points_head_present(state),
                value_head_variant=value_head_variant_from_state(state),
                input_rescale_v1=input_rescale_from_state(state) == INPUT_RESCALE_V1,
                **margin_head_kwargs_from_state(state))


def input_rescale_from_state(state: dict) -> str:
    """g2-b13: Eingangsfassung eines state_dict, "v1" mit Marker-Buffer, sonst "none"."""
    return INPUT_RESCALE_V1 if INPUT_RESCALE_MARKER_KEY in state else INPUT_RESCALE_NONE


def input_rescale_from_checkpoint(ckpt: dict) -> str:
    """g2-b13: Eingangsfassung eines Checkpoint-Dicts. Feld "input_rescale" (fehlt =
    "none", Bestand) und Marker im state_dict muessen uebereinstimmen; ein Widerspruch
    oder ein unbekannter Wert ist ein Fehler (nie still Bestand, wie
    `input_rescale.rs` `scaling_from_metadata`)."""
    field = ckpt.get("input_rescale", INPUT_RESCALE_NONE)
    if field not in INPUT_RESCALE_VALUES:
        raise ValueError(f"Checkpoint-Feld input_rescale={field!r} unbekannt "
                         f"(erwartet {INPUT_RESCALE_VALUES})")
    from_state = input_rescale_from_state(ckpt["model_state"])
    if field != from_state:
        raise ValueError(f"Checkpoint widerspruechlich: Feld input_rescale={field!r}, "
                         f"state_dict sagt {from_state!r} (Marker {INPUT_RESCALE_MARKER_KEY})")
    return field


def policy_width_from_state(state: dict) -> int:
    """Policy-Breite (Zahl der Ausgangszeilen der letzten Policy-Schicht) eines
    state_dict: `policy_head.2.weight` bei zweilagigem Kopf, sonst
    `policy_head.0.weight`. Gemeinsame Lesestelle fuer `build_model_from_checkpoint`
    und die ONNX-Exporte (export_onnx.py,
    tools/export_actor_critic_onnx.py), damit Checkpoints mit schmalerem Kopf als
    `config.NUM_ACTIONS` (415er-Netze nach dem Wechsel auf 451, S1 des
    Netz-Tilings) exportierbar bleiben."""
    if shx.is_shared_items_state(state):
        return shx.N_ACTIONS
    pk = "policy_head.2.weight" if "policy_head.2.weight" in state else "policy_head.0.weight"
    return int(state[pk].shape[0])


def flat_width_from_state(state: dict) -> int:
    """Breite des Flachvektors, den der Checkpoint erwartet (Gegenstueck zu `policy_width_from_state`)."""
    return shx.FLAT_WIDTH if shx.is_shared_items_state(state) else int(state["flat_branch.0.weight"].shape[1])


def build_model_from_checkpoint(ckpt: dict, input_size: int | None = None, num_actions: int | None = None,
                                hidden_override: int | None = None, model_overrides: dict | None = None):
    """Baut ein `Mosaic2DNet` bzw. `MosaicEntityNet` passend zu `ckpt` (ein
    bereits geladenes `.pth`-Dict) und lädt die Gewichte -- gemeinsame Stelle
    für die Auswertungswerkzeuge. Bauform und Koepfe kommen aus dem
    `state_dict` (`checkpoint_model_kwargs`), nicht aus Manifest-Feldern.

    K7 (2026-11-30): Flach-Checkpoints (`MosaicNet`) sind nicht mehr baubar
    (ValueError); Gewichte stillgelegter Koepfe (ownership, endgame) werden mit
    Hinweis ignoriert (`drop_retired_head_keys`); der Mondkopf wird gebaut,
    wenn der Checkpoint ihn traegt.

    `model_overrides` (Default None = Bestand): Konstruktorargumente, die die aus dem
    state_dict abgeleiteten ersetzen, z.B. `{"margin_round_blocks": "leaf"}` fuer die
    A1-Sonde (tools/probes/round_block_probe.py, PREREG_entity_value_target.md par.4k):
    Rumpf und Koepfe aus dem Checkpoint, die Bloecke neu in der Bauform des Baus.
    Teile, die der Checkpoint nicht traegt, behalten ihre Zufalls-Initialisierung
    (strict=False); der Aufrufer prueft die fehlenden Schluessel.

    Gibt `(model, encoder)` zurück, `encoder` ist immer "2d". Das Modell wird
    NICHT automatisch in `.eval()`-Modus versetzt -- das bleibt beim Aufrufer."""
    state = ckpt["model_state"]
    # E3 (2026-12-20): ein Tuerme-Checkpoint (Marker `towers_marker`) waere still als gemeinsames Netz
    # gebaut worden (falsche Fusion) -- harter Abbruch mit Hinweis, vor jeder weiteren Ableitung.
    _towers_err = retired_towers_checkpoint_error(state)
    if _towers_err is not None:
        raise ValueError(_towers_err)
    encoder = encoder_from_state_dict(state)
    if encoder != "2d":
        raise ValueError("Flach-Checkpoint (MosaicNet) -- der flache Encoder ist seit K7 "
                         "(2026-11-30) entfernt, nur 2D- und Entity-Checkpoints sind ladbar.")
    # g2-b13: Feld und Marker muessen passen; die Fassung selbst kommt ueber
    # `checkpoint_model_kwargs` aus dem Marker im state_dict.
    input_rescale_from_checkpoint(ckpt)
    state = fold_line_parts_state(drop_retired_head_keys(state))
    hs = hidden_override if hidden_override is not None else ckpt.get("hidden_size", HIDDEN_SIZE)
    # Policy-Breite AUS DEM CHECKPOINT, nicht aus `config.NUM_ACTIONS` (gleiches
    # Muster wie `in_size`/`pc`): seit dem Kontraktwechsel 406 -> 414 (Weg A + R3,
    # 2026-09-18) traegt jeder Alt-Checkpoint einen schmaleren Kopf; die Engine
    # liest die Breite ohnehin aus dem ONNX (`net.rs::policy_width`). Wer eine
    # ANDERE Breite will (z.B. die Warmstart-Polsterung in train.py), uebergibt
    # `num_actions` explizit.
    if num_actions is None:
        num_actions = policy_width_from_state(state)
    in_size = input_size if input_size is not None else flat_width_from_state(state)
    ph = state["policy_head.0.bias"].shape[0] if "policy_head.2.weight" in state else 0
    kw = checkpoint_model_kwargs(state)
    # g3-b09: parametrischer Hauptkopf aus dem Formpuffer; Bestands-Checkpoints: leer.
    kw.update(value_head_param_kwargs_from_state(state))
    if model_overrides:
        kw.update(model_overrides)
    if is_entity_state_dict(state):
        model = MosaicEntityNet(input_size=in_size, num_actions=num_actions, hidden_size=hs,
                                policy_hidden=ph, **kw, **entity_hparams_from_state(state))
        # Formel 2 (par.4i-h-11): Marker-Puffer VOR dem Laden anlegen, sonst fiele er bei strict=False
        # still weg und ein Folge-Checkpoint (z.B. Rundenbloecke) exportierte ohne mosaic.feature_formula.
        import feature_formula as _ff
        _ff.apply_marker_from_state(model, state)
        model.load_state_dict(state, strict=False)
        return model, encoder
    # Kanalzahl AUS DEM CHECKPOINT, nicht aus der globalen Konstante: nach
    # jedem Kanal-Zuwachs waere sonst ein Alt-Checkpoint unladbar (gefunden
    # 2026-08-27 beim Schritt 77 -> 79).
    pc = state["conv.0.weight"].shape[1]
    model = Mosaic2DNet(input_size=in_size, num_actions=num_actions, hidden_size=hs,
                        planes_channels=pc, policy_hidden=ph, **kw)
    model.load_state_dict(state, strict=False)
    return model, encoder


def model_input_widths(model, encoder: str) -> tuple[int, int | None]:
    """Die Eingangsbreiten, die DIESES Modell deklariert: (flach, Planes-Kanaele).

    Quelle ist das gebaute Modell, nicht `config.INPUT_SIZE` -- der Flachvektor
    waechst (714 -> 744 -> 755 -> 794), ein Alt-Checkpoint deklariert eine
    kleinere Breite und bleibt trotzdem benutzbar. Gegenstueck zu
    `crop_features_to_model`."""
    if encoder != "2d":
        raise ValueError("encoder 'flat': der flache Encoder ist seit K7 (2026-11-30) entfernt.")
    pc = model.conv.in_channels if isinstance(model.conv, EntityCellTrunk) else model.conv[0].in_channels
    return int(model.input_size), int(pc)


# Blockgrenzen der Flach-Breiten JENSEITS der Basis 888, die der Python-Encoder
# baut: Chip-Gedaechtnis (chip_memory_features, Ast C par.4m) und der
# Zwischenstufen-Block davor, in der Reihenfolge der Engine. Ein Vorderschnitt
# ist nur an einer dieser Grenzen ein gueltiger Vektor eines anderen Modells.
_FLAT_BLOCK_BOUNDARIES = {
    888: (888,),
    CHIP_MEMORY_PY_WIDTHS[0]: (888, CHIP_MEMORY_PY_WIDTHS[0]),
}
# g4: Zwischenstufen-Block (299) VOR dem Chip-Gedaechtnis: Basis, Block, [Chip-Gedaechtnis].
_FLAT_BLOCK_BOUNDARIES[888 + PENDING_STAGE_VALUES] = (888, 888 + PENDING_STAGE_VALUES)
_FLAT_BLOCK_BOUNDARIES[CHIP_MEMORY_PY_WIDTHS[1]] = (888, 888 + PENDING_STAGE_VALUES, CHIP_MEMORY_PY_WIDTHS[1])
# Offene Rundenabrechnung (par.6c): jede Breite oben plus 2, die Grenzen der Breite
# ohne Buchung bleiben gueltige Schnitte (920 -> 918 ist Basis + Chip-Gedaechtnis).
for _w_booked in MARGIN_BOOKED_PY_WIDTHS:
    _FLAT_BLOCK_BOUNDARIES[_w_booked] = (
        _FLAT_BLOCK_BOUNDARIES[_w_booked - MARGIN_BOOKED_VALUES] + (_w_booked,))
del _w_booked
# S3 (par.4i-h-7): Breiten mit Chip-Stufen-Block; die Grenzen der Breite ohne Block bleiben gueltige Schnitte.
for _w_stage in CHIP_STAGE_PY_WIDTHS:
    _FLAT_BLOCK_BOUNDARIES[_w_stage] = _FLAT_BLOCK_BOUNDARIES[width_without_chip_stage(_w_stage)] + (_w_stage,)
del _w_stage


# S4-Variante: dieselben Blockgrenzen, jeweils um die Loeser-Werte kuerzer. Eine Breite OHNE
# Loeser-Werte und eine MIT ihnen sind nie gegenseitig ein gueltiger Vorderschnitt.
_SOLVER_FREE_BLOCK_BOUNDARIES = {
    w - SOLVER_INPUT_VALUES: tuple(b - SOLVER_INPUT_VALUES for b in bs)
    for w, bs in _FLAT_BLOCK_BOUNDARIES.items()
}


def _check_flat_crop_keeps_blocks(delivered: int, model_width: int) -> None:
    """Lehnt einen Vorderschnitt ab, der einen Anhang-Block anschneidet oder
    einen FALSCHEN Block liefern wuerde (Koordinator-Entscheid Ast C, 2026-12-02).

    Erlaubt: Modellbreite <= 888 (Alt-Modelle sehen ihren alten Basis-Praefix,
    wie bisher), Modellbreite == gelieferte Breite, oder Modellbreite liegt auf
    einer Blockgrenze der gelieferten Breite (1187 aus 1217: Basis + Zwischenstufen-
    Block, richtig). Abgelehnt, Beispiel: ein 918er-Netz aus 1217 bekaeme Basis + 30
    Werte des Zwischenstufen-Blocks statt des Chip-Blocks -- still falsch, darum
    harter Fehler.
    """
    if model_width == delivered:
        return
    if model_width in _SOLVER_FREE_BLOCK_BOUNDARIES or delivered in _SOLVER_FREE_BLOCK_BOUNDARIES:
        # Variante ohne Loeser-Werte: nur Schnitte INNERHALB derselben Variante.
        sf = _SOLVER_FREE_BLOCK_BOUNDARIES.get(delivered)
        if sf is None or model_width not in sf:
            raise RuntimeError(
                f"Modell verlangt {model_width} Flachwerte, geliefert werden {delivered} "
                f"(config.INPUT_SIZE={INPUT_SIZE}, MOSAIC_NO_SOLVER_INPUTS="
                f"{'1' if NO_SOLVER_INPUTS else 'aus'}): Breiten MIT und OHNE Loeser-Werte "
                f"sind nie gegenseitig ein gueltiger Vorderschnitt. Knopf passend zum Modell setzen."
            )
        return
    if model_width <= 888:
        return
    boundaries = _FLAT_BLOCK_BOUNDARIES.get(delivered)
    if boundaries is None or model_width not in boundaries:
        raise RuntimeError(
            f"Modell verlangt {model_width} Flachwerte, geliefert werden {delivered} "
            f"(config.INPUT_SIZE={INPUT_SIZE}). Ein Vorderschnitt auf {model_width} "
            f"schnitte einen Anhang-Block (Zwischenstufen-Block / Chip-Gedaechtnis / Rundenabrechnung) an oder "
            f"lieferte den falschen Block. Knoepfe "
            f"MOSAIC_PENDING_STAGE_FEATURES / MOSAIC_CHIP_MEMORY_FEATURES / MOSAIC_MARGIN_NOW_BOOKED "
            f"passend zum Modell setzen."
        )


def crop_features_to_model(model, encoder: str, flats, planes=None):
    """Kuerzt einen HEUTE gebauten Merkmals-/Planes-Batch auf die Breite, die
    `model` deklariert -- und fuellt NIE auf.

    Genau das tut der Spielpfad: `engine/src/net.rs:425` schneidet den
    Flachvektor auf die Modellbreite, `net.rs:989` die Planes je Kanal. Erlaubt
    ist es, weil der Vektor ADDITIV waechst -- Abschnitt 15 haengt hinter Index
    743, Abschnitt 16 hinter 754 (`engine/src/features.rs:2273` / `:2308`,
    Abschnitte 15/16). Ein Alt-Modell
    sieht dadurch exakt seinen alten Vektor.

    Verlangt das Modell MEHR als geliefert wird, ist das ein harter Fehler:
    Nullen waeren eine erfundene Sicht, kein fehlendes Merkmal.

    Angelegt 2026-09-16, nachdem derselbe Zuschnitt in
    `tools/offline_diagnosis.py` und `tools/oracle_metrics.py` einzeln
    nachgebaut werden musste und in drei Sonden ganz fehlte
    (PREREG_v29_window.md par.9)."""
    flat_in, planes_c = model_input_widths(model, encoder)
    if flat_in > flats.shape[1]:
        raise RuntimeError(
            f"Modell verlangt {flat_in} Merkmale, geliefert werden {int(flats.shape[1])} "
            f"(config.INPUT_SIZE={INPUT_SIZE}). Aufgefuellt wird NIE -- Wheel neu bauen "
            f"bzw. config.INPUT_SIZE nachziehen."
        )
    _check_flat_crop_keeps_blocks(int(flats.shape[1]), flat_in)
    flats = flats[:, :flat_in]
    if encoder != "2d" or planes is None:
        return flats, planes
    if planes_c > planes.shape[1]:
        raise RuntimeError(
            f"Modell verlangt {planes_c} Planes-Kanaele, geliefert werden {int(planes.shape[1])}."
        )
    return flats, planes[:, :planes_c]
