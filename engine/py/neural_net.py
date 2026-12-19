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
# E4-Arm: gemeinsame Schaltstelle fuer beide Bauer (Rust und Zwilling), damit sie
# nicht auseinanderlaufen. Die Regel selbst steckt in engine/src/supply_demand.rs.
from supply_demand_features import append_supply_demand
# Ast C (par.4m): Chip-Gedaechtnis, GANZ HINTEN, direkt nach E4 (Reihenfolge der
# Engine, features.rs). Regel in engine/src/chip_memory.rs.
from chip_memory_features import append_chip_memory, CHIP_MEMORY_PY_WIDTHS
# Offene Rundenabrechnung (par.6c): 2 Werte GANZ HINTEN, hinter dem Chip-Gedaechtnis.
# Regel in engine/src/margin_booked.rs.
# S3 (par.4i-h-7): Eingangsblock offene Chip-Stufe, 36 Werte GANZ HINTEN. Regel in engine/src/chip_stage.rs.
from chip_stage_features import append_chip_stage, width_without_chip_stage, CHIP_STAGE_PY_WIDTHS
from margin_booked_features import (append_margin_booked, MARGIN_BOOKED_PY_WIDTHS,
                                    MARGIN_BOOKED_WIDTHS, MARGIN_BOOKED_VALUES, is_margin_booked_width)
# Schritt B des Netz-Tilings (par.4i-h-8): Reihen-Info auf dem Zell-Token, Baustein ohne neural_net-Import.
from entity_row_info import ROW_INFO_CHANNELS, ROW_INFO_MARKER_KEY, RowInfoLayer, is_row_info_state
from feature_formula import check_python_twin_allowed, formula_kwargs  # Formel 2 (par.4i-h-11)
# Re-Export fuer `file_cache_key.per_file_cache_key` (liest sie als `_nn.*`):
# Material des Block-Schluessels, seit K7 unveraendert.
from reach_target import (REACH_K1_MIN_ROUND, REACH_BUF_CAP,  # noqa: F401
                          reach_target_k1_active, reach_buffer_mode)
from config import (INPUT_SIZE, NO_SOLVER_INPUTS, SOLVER_INPUT_VALUES, NUM_ACTIONS, HIDDEN_SIZE,
                    POINTS_DIST_BINS, FLAT_EGO_SCORE_INDEX, FLAT_OPP_SCORE_INDEX, FLAT_OPP_SCORE_INDEX_LEGACY,
                    FLAT_SCORE_SCALE, MARGIN_K_MIN, MARGIN_K_MAX, MARGIN_UTILITY_K,
                    FLAT_ROUND_INDEX, FLAT_ROUND_SCALE, MARGIN_ROUND_BLOCKS)


def _special_planes_off() -> bool:
    """Ablations-Schalter der Spezialfeld-Kanaele 77/78 (v29-b02).

    Spiegelbild von `engine/src/features.rs::special_planes_off`. Wird bei
    JEDEM Aufruf gelesen (nicht gecacht): der Cache-Bau startet Arbeiter als
    frische Prozesse, und ein gecachter Wert aus dem Elternprozess koennte je
    nach Startreihenfolge falsch sein. Der Schalter steht ausserdem IM
    Cache-Schluessel (`file_cache_key.py`), damit Bloecke mit und ohne
    Kanaele sich nicht gegenseitig ueberschreiben -- ohne das haette b02
    stillschweigend denselben Eingang wie b01.
    """
    import os
    v = os.environ.get("MOSAIC_SPECIAL_PLANES_OFF", "")
    return bool(v) and v != "0"

COLOR_MAP = {"blau": 0, "gelb": 1, "rot": 2, "schwarz": 3, "türkis": 4, None: -1, "special": 5}
PHASE_MAP = {"drafting": 0, "tiling": 1, "end": 2, "final": 3}

# Platzierte-Farbe-ID je Dome-Feld: 0=leer, 1-5=Farbe, 6=Special.
FILLED_ID_MAP = {None: 0, "blau": 1, "gelb": 2, "rot": 3, "schwarz": 4, "türkis": 5, "special": 6}
# Normalisierung der aktuellen Punkte je der 8 Wertungsplatten (grobe Skalen).
SCORE_NORM = [18.0, 42.0, 20.0, 12.0, 20.0, 22.0, 12.0, 24.0]

# Normierung des Kuppelstapel-Wissens (Abschnitt 15). Spiegel von
# `dome.rs::NUM_DOME_TILE_DESIGNS` (18 Platten insgesamt) und
# `dome.rs::NUM_SPECIAL_DOME_TILES` (9 Spezial, 9 Wild); dort steht ein Test,
# der die Zahlen gegen den Katalog haelt.
DOME_TILE_COUNT = 18.0
DOME_SPECIAL_TILE_COUNT = 9.0

# Normierung des Sicht-Anbaus (Abschnitt 16, Sicht-Arm v29-b03). Spiegel von
# `features.rs::SIGHT_*`; die Zahlen stehen in
# `PREREG_stack_top_feature.md` par.15 Nachtrag 02:35.
# Die sechs Phasen des Spiels (`state.rs::Phase`), in genau dieser Reihenfolge.
PHASE_ORDER = ("start_placement", "drafting", "tiling", "scoring", "end", "final")
# Vektorlaenge MIT Abschnitt 16 (= `features.rs::INPUT_SIZE`, sobald das Wheel
# von Abschnitt 16 installiert ist). Spiegel von `features.rs::SIGHT_VALUES`:
# 755 + 39.
LEN_WITH_SIGHT_APPENDIX = 794
# Vektorlaenge MIT Abschnitt 17 (Tiling-Projektion, Variante C, Arm v29-b07;
# = `features.rs::INPUT_SIZE`, sobald das Wheel von Abschnitt 17 installiert
# ist). 794 + 90, mit `TILING_PROJECTION_VALUES` = 2 x (36 Zellen + 9 Slots) --
# Spiegel von `features.rs::TILING_PROJECTION_VALUES`
# (PREREG_round_transition_search_sampling.md par.18).
TILING_PROJECTION_VALUES = 2 * (36 + 9)
LEN_WITH_TILING_PROJECTION = LEN_WITH_SIGHT_APPENDIX + TILING_PROJECTION_VALUES
# Vektorlaenge MIT Abschnitt 18 (geordnete eigene Designs, R2/Merkmal P.16;
# PREREG_dome_return_order.md par.12.6). 884 + 4, Spiegel von
# `features.rs::ORDERED_DESIGN_VALUES` (= DOME_POOL_TOP_TYPES, dieselben vier
# Positionen wie die Typfolge aus Abschnitt 15).
ORDERED_DESIGN_VALUES = 4
LEN_WITH_ORDERED_DESIGNS = LEN_WITH_TILING_PROJECTION + ORDERED_DESIGN_VALUES
# Normierung der Design-Nummer in Abschnitt 18: `tile_id / 17` (Prereg
# wortgleich; 17 = groesste tile_id bei 18 Designs). Spiegel von
# `features.rs::ORDERED_DESIGN_NORM`.
ORDERED_DESIGN_NORM = 17.0
# Hoechststand einer Farbe im Turm (`tower.rs`); die Prereg normiert /13.
TOWER_COLOR_NORM = 13.0
# Obergrenze fuer den BESTAND gehaltener Bonuschips: `BONUS_CHIPS_PER_ROUND`
# (2, board.rs:240) mal fuenf Runden. Eingesetzte Chips werden entfernt
# (round_end.rs:649), das Feld zaehlt also den Bestand, nicht alle je
# erhaltenen. Die Prereg par.15 hatte /4 angesetzt; unbelegt und am
# 2026-09-13 korrigiert. Spiegel von `features.rs::SIGHT_BONUS_CHIP_NORM`.
BONUS_CHIP_NORM = 10.0
# Zahl der Musterreihen (`tiled_max_row` laeuft -1..5, normiert (x+1)/6).
PATTERN_LINE_COUNT = 6.0
# Obergrenze fuer die Zahl eigener Bloecke im Kuppelstapel (Prereg: /6).
OWN_BLOCK_COUNT_NORM = 6.0
# Zahl der einzeln kodierten Positionen des obersten eigenen Blocks
# (= `features.rs::DOME_POOL_TOP_TYPES`).
DOME_POOL_TOP_TYPES = 4

# Teil A der Rust-Datenschicht (PREREG_rust_data_layer.md par.2): mit "1"
# beziehen `state_to_tensor` und `state_to_planes` ihre Werte aus dem
# Rust-Bauer statt aus dem Python-Zwilling. DEFAULT AUS, bis das
# Bit-Identitaets-Tor (tools/probes/feature_parity_rust_python.py) bestanden
# ist. Einmal beim Import gelesen, damit derselbe Prozess nicht auf halber
# Strecke den Bauer wechselt.
#
# Der Schalter gehoert AUSDRUECKLICH NICHT in den Cache-Schluessel
# (engine/py/file_cache_key.py): sind beide Fassungen bit-identisch, MUSS
# derselbe Schluessel herauskommen, sonst waeren alle bestehenden Caches
# wertlos (par.2, "Hartes Tor", Punkt 3).
_FEATURES_FROM_RUST = os.environ.get("MOSAIC_FEATURES_FROM_RUST") == "1"


# S4-Eingangsvariante (`MOSAIC_NO_SOLVER_INPUTS=1`, PREREG_entity_net_tiling.md par.4i-f):
# Stellen der Loeser-Werte im Vektor MIT ihnen (Spiegel von
# `features.rs::solver_value_indices` im Test): `estimated_score` je Spieler
# (Spielerblock ab 88, Offset 1, Block 52 lang) und die 90 Werte der
# Tiling-Projektion ab 794. Der Encoder baut den Vektor in der Bestandsbreite
# (`_legacy_size()`: alle Block-Schaltstellen entscheiden daran) und laesst
# diese Stellen am Ende weg. Die Loeser-Werte werden dabei GAR NICHT gerechnet.
SOLVER_INPUT_INDICES = (89, 88 + 52 + 1) + tuple(range(LEN_WITH_SIGHT_APPENDIX, LEN_WITH_TILING_PROJECTION))
assert len(SOLVER_INPUT_INDICES) == SOLVER_INPUT_VALUES


def is_solver_free_width(width: int) -> bool:
    """Python-Spiegel von `features.rs::solver_free_legacy_width`: ist `width` die Flach-Breite eines
    Modells OHNE Loeser-Werte (Basis 888 oder E4 936, je mit/ohne Chip-Gedaechtnis und Buchung)?"""
    legacy = int(width) + SOLVER_INPUT_VALUES
    return any(legacy == base + t + b for base in (888, 936) for t in (0, 30) for b in (0, 2))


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


def _padn(lst, n):
    """Liste auf genau n Einträge bringen (0-gepolstert) — robust gegen alte Daten."""
    lst = list(lst or [])
    return (lst + [0] * n)[:n]

def state_to_tensor(data):
    """Flacher Merkmalsvektor aus dem Serializer-Dict.

    Weiche zwischen dem Python-Zwilling und dem Rust-Bauer
    (`MOSAIC_FEATURES_FROM_RUST=1`, PREREG_rust_data_layer.md par.2 Teil A).
    Beide Fassungen bleiben aufrufbar, damit das Paritaets-Werkzeug sie
    GEGENEINANDER rechnen kann, ohne den Schalter zu setzen.
    """
    if _FEATURES_FROM_RUST:
        return state_to_tensor_rust(data)
    check_python_twin_allowed()
    return state_to_tensor_python(data)


def state_to_tensor_rust(data):
    """Flacher Merkmalsvektor aus dem Rust-Bauer (`features::state_to_features`).

    EINE Wahrheit: derselbe Code, den die Engine im Spielpfad benutzt. Der
    Umweg ueber JSON ist der Preis dafuer; die Werte sind f32 auf beiden
    Seiten, die Umwandlung f32 -> Python-float -> f32 ist verlustfrei.
    """
    import mosaic_rust
    _v = mosaic_rust.state_features_from_json(json.dumps(data), **formula_kwargs())  # Formel 2: formula=2, sonst unveraendert
    # E4-Arm: bei INPUT_SIZE 936 (MOSAIC_SUPPLY_DEMAND_FEATURES=1) die 48 Werte des
    # Angebots-Bedarfs-Blocks anhaengen -- derselbe Export, den der Zwilling ruft,
    # und bitgleich zu dem, was die Suche fuer ein 936er-Modell anhaengt
    # (features.rs::features_for_layout). Bei 888 ein No-Op ohne Wheel-Aufruf.
    _w0 = width_without_chip_stage(_legacy_size())  # S3: davorliegende Bloecke entscheiden an der Restbreite
    _v = append_supply_demand(_v, data, _w0)
    # Ast C (par.4m): bei INPUT_SIZE 918/966 (MOSAIC_CHIP_MEMORY_FEATURES=1) die 30
    # Werte des Chip-Gedaechtnisses dahinter, wie features.rs fuer 918/966er-Modelle.
    _v = append_chip_memory(_v, data, _w0)
    # par.6c: bei INPUT_SIZE 890/938/920/968 (MOSAIC_MARGIN_NOW_BOOKED=1) die 2 Werte
    # der offenen Rundenabrechnung ganz hinten, wie features.rs fuer diese Breiten.
    _v = append_margin_booked(_v, data, _w0)
    _v = append_chip_stage(_v, data, _legacy_size())  # S3: ganz hinten (nicht mit Buchung kombinierbar)
    # SCHARFSCHALTUNG, dieselbe Schaltstelle wie im Python-Zwilling: liefert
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


def state_to_planes_rust(data):
    """Planes [C,6,6] aus dem Rust-Bauer (`features::state_to_planes_direct`).

    Anders als beim Flachvektor gibt es in Rust keinen JSON-Pfad fuer die
    Planes: der Export rekonstruiert den Zustand ueber `json_to_state` und
    ruft dann den Direktpfad -- genau die Route, die `examples/planes_parity.rs`
    seit Task #11 Phase 2 fuer den Vergleich gegen Python benutzt.
    """
    import mosaic_rust
    flat, shape = mosaic_rust.state_planes_from_json(json.dumps(data), **formula_kwargs())
    return torch.tensor(flat, dtype=torch.float32).reshape(*shape)


def state_to_tensor_python(data):
    """Flacher Merkmalsvektor (Python-Zwilling); mit `MOSAIC_NO_SOLVER_INPUTS=1`
    ohne die Loeser-Werte (`drop_solver_values`)."""
    full = _state_to_tensor_python_full(data)
    return drop_solver_values(full) if NO_SOLVER_INPUTS else full


def _state_to_tensor_python_full(data):
    """Macht aus deinem Serializer-Dict ein flaches Zahlen-Array für PyTorch.

    Baut in `_legacy_size()`; mit dem Knopf stehen an den Stellen der
    Loeser-Werte Nullen als Platzhalter (kein Loeseraufruf), die der Wrapper
    streicht."""
    features = []
    
    # 1. Globale Infos
    features.append(data.get("round", 0) / 6.0)
    features.append(PHASE_MAP.get(data.get("phase", "drafting"), 0) / 3.0)
    # Beutel-Restbestand (max. 65 Fliesen zu Spielbeginn) — Signal, wie knapp
    # Farben werden könnten.
    features.append(data.get("bag_count", 0) / 65.0)
    # Beutel+Turm je Farbe (was insgesamt noch "im Umlauf" ist) -- ergänzt das
    # bisher ungenutzte Gesamt-bag_count um eine Farbaufschlüsselung. Der
    # Beutel ist für die KI nicht direkt sichtbar, seine Zusammensetzung ist
    # aber deterministisch aus dem Rest rückrechenbar (feste Gesamtzahl je
    # Farbe minus alles sichtbar Platzierte) -- direktes Auslesen liefert
    # dieselbe Zahl, nur günstiger. /13 = TILES_PER_COLOR.
    bag_colors = data.get("bag_colors", [0] * 5)
    tower_colors = data.get("tower_colors", [0] * 5)
    for i in range(5):
        bc = bag_colors[i] if i < len(bag_colors) else 0
        tc = tower_colors[i] if i < len(tower_colors) else 0
        features.append((bc + tc) / 13.0)
    # Kuppelstapel-Maske (18, tile_id-Reihenfolge): 1, falls das Design noch
    # verdeckt im Stapel liegt -- welche Designs schon verbraucht/ausgelegt
    # sind, verrät dem Netz, was noch "lauert".
    dome_mask = data.get("dome_pool_mask", [0] * 18)
    for i in range(18):
        features.append(float(dome_mask[i]) if i < len(dome_mask) else 0.0)
    # Wild-Anteil der noch verdeckten Stapelplatten -- explizites Aggregat
    # ergänzend zur rohen Maske oben (siehe Rust serialize.rs
    # `dome_wild_remaining_frac` für die Begründung). 0.5 = neutral, falls
    # das Feld fehlt (alte JSON-Snapshots ohne dieses Feld).
    features.append(float(data.get("dome_wild_remaining_frac", 0.5)))

    # 2. Wertungsplatten (Welche 3 von 8 sind aktiv?)
    scoring_ids = data.get("scoring_tile_ids", [])
    features.extend([1.0 if i in scoring_ids else 0.0 for i in range(8)])
    
    # 3. Kleine Manufakturen (Steine zählen + BONUS CHIPS)
    for f in data.get("factories", []):
        counts = [0] * 5
        for c_str in f.get("sun", []):
            if c_str in COLOR_MAP and COLOR_MAP[c_str] != -1:
                counts[COLOR_MAP[c_str]] += 1
        features.extend([c / 5.0 for c in counts])
        
        # Hat die Fabrik einen Bonus-Chip + ist er bereits aufgedeckt?
        has_chip = 1.0 if f.get("bonus_chip") is not None else 0.0
        features.append(has_chip)
        chip_revealed = 1.0 if f.get("chip_revealed", False) else 0.0
        features.append(chip_revealed)

        # Farben des Bonus-Chips (5-dim Maske) — NUR wenn aufgedeckt (sonst
        # wäre das versteckte Information, die kein Spieler kennt). Zeigt dem
        # Netz, ob der Chip 1- oder 2-farbig (= flexibler einsetzbar) ist.
        chip_colors_mask = [0.0] * 5
        if chip_revealed:
            bc = f.get("bonus_chip") or {}
            for c_name in bc.get("colors", []):
                c_id = COLOR_MAP.get(c_name, -1)
                if 0 <= c_id < 5:
                    chip_colors_mask[c_id] = 1.0
        features.extend(chip_colors_mask)

    # 4. Große Manufaktur
    lf = data.get("large_factory", {})
    lf_sun = [0] * 5
    for c_str in lf.get("sun", []):
        if c_str in COLOR_MAP and COLOR_MAP[c_str] != -1:
            lf_sun[COLOR_MAP[c_str]] += 1
    features.extend([c / 10.0 for c in lf_sun])
    
    # 5. Spieler (Ego-Perspektive)
    curr_pi = data.get("current_player", 0)
    enemy_pi = 1 - curr_pi
    players = data.get("players", [])
    
    if len(players) == 2:
        me = players[curr_pi]
        enemy = players[enemy_pi]
        
        for p in [me, enemy]:
            features.append(p.get("score", 0) / 100.0)
            features.append(0.0 if NO_SOLVER_INPUTS else p.get("estimated_score", 0) / 100.0)
            features.append(1.0 if p.get("marker", False) else 0.0)

            # Musterreihen
            for row in p.get("pattern_lines", []):
                capacity = row.get("capacity", 1)
                features.append(len(row.get("tiles", [])) / capacity)
                color_id = COLOR_MAP.get(row.get("color"), -1)
                features.extend([1.0 if i == color_id else 0.0 for i in range(5)])
                
            # Straffläche
            features.append(len(p.get("floor", [])) / 4.0)   # MAX_BROKEN=4 (nicht 7)

            # Spielerplättchen (wie viele bereits genutzt: 0/1/2)
            features.append(p.get("tokens_used", 0) / 2.0)

            # Bonusplättchen diese Runde bereits genommen (0/1/2)
            features.append(p.get("chips_taken", 0) / 2.0)

            # Bonus-Chips: welche Farben sind verfügbar (5-dim Count-Vektor)
            chip_color_counts = [0.0] * 5
            for chip in p.get("bonus_chips", []):
                for c_name in chip.get("colors", []):
                    c_id = COLOR_MAP.get(c_name, -1)
                    if 0 <= c_id < 5:
                        chip_color_counts[c_id] += 1.0
            features.extend([c / 4.0 for c in chip_color_counts])  # max 2 chips × 2 farben = 4

            # Chip-Abschließbarkeit pro Musterreihe (Reihen 2-6 = Indizes 1-5).
            # Reihe 1 (Index 0) ausgenommen: sie hat nur 1 Feld, Chip-Mehrfeld-
            # Logik irrelevant. Ein Flag je Reihe, ob sie sich per Bonuschips
            # abschließen lässt (2 gleiche ODER 3 beliebige je fehlendem Feld;
            # deckt auch Mehrfeld-Füllung ab). Quelle: chippable_tiling_rows,
            # bereits in der Engine via can_complete_row_with_chips berechnet.
            pi_real = curr_pi if p is me else enemy_pi
            chippable_rows = {
                entry.get("ri")
                for entry in data.get("chippable_tiling_rows", [])
                if entry.get("pi") == pi_real
            }
            for ri in range(1, 6):   # Reihen-Index 1..5 (Reihe 2..6)
                features.append(1.0 if ri in chippable_rows else 0.0)
            
        # 6. Kuppelzustand (pro Spieler: 9 Slots × 17 Features = 153 Features × 2 = 306)
        COLOR_ID_MAP = {"blau": 1, "gelb": 2, "rot": 3, "schwarz": 4, "türkis": 5}
        TYPE_MAP     = {"NORMAL": 0.0, "WILD": 0.5, "SPECIAL": 1.0}

        for p in [me, enemy]:
            dome = p.get("dome_grid", [])
            for sr in range(3):
                for sc in range(3):
                    row = dome[sr] if sr < len(dome) else []
                    slot = row[sc] if sc < len(row) else None

                    if slot is None:
                        # Slot leer — 17 Nullen
                        features.extend([0.0] * 17)
                    else:
                        features.append(1.0)  # slot existiert
                        for space in slot.get("spaces", [{}, {}, {}, {}]):
                            # placed-color id: 0=leer, 1-5=Farbe, 6=special
                            # (behält belegt/leer UND die platzierte Farbe)
                            filled = space.get("filled")
                            features.append(FILLED_ID_MAP.get(filled, 0) / 6.0)
                            # required_color normalisiert (0=kein, 1-5=farbe)
                            req = space.get("color")
                            features.append(COLOR_ID_MAP.get(req, 0) / 5.0)
                            # space type: NORMAL=0.0, WILD=0.5, SPECIAL=1.0
                            sp_type = space.get("type", "NORMAL")
                            features.append(TYPE_MAP.get(sp_type, 0.0))
                            # locked: nur relevant für SPECIAL (0=offen, 1=gesperrt)
                            locked = space.get("locked", False)
                            features.append(1.0 if locked else 0.0)

        # 6b. Berechnete Endwertungs-/Geometrie-Features (pro Spieler, 37 je Spieler)
        # Damit das Netz lernt, WIE Endpunkte entstehen (Quelle: Rust
        # scoring::player_scoring_features). Endkriterien sind harte geometrische
        # Prädikate, die ein flaches MLP aus der Roh-Kodierung kaum lernt.
        for p in [me, enemy]:
            pts = _padn(p.get("scoring_tile_points"), 8)
            for i in range(8):
                features.append(pts[i] / SCORE_NORM[i])
            geo = p.get("score_geo", {})
            features.extend(v / 6.0 for v in _padn(geo.get("row_fill"), 6))
            features.extend(v / 6.0 for v in _padn(geo.get("col_fill"), 6))
            features.extend(v / 6.0 for v in _padn(geo.get("diag_fill"), 2))
            features.extend(v / 5.0 for v in _padn(geo.get("row_colors"), 6))
            features.append(geo.get("border_fill", 0) / 20.0)
            features.extend(v / 4.0 for v in _padn(geo.get("corner_fill"), 4))
            features.append(geo.get("wild_filled", 0) / 8.0)
            features.append(geo.get("wild_total", 0) / 8.0)
            features.append(geo.get("special_empty", 0) / 8.0)
            features.append(geo.get("special_total", 0) / 8.0)

        # 6c. Linien-Geometrie (offensives Linien-Bauen, 23 je Spieler).
        # Punkte = zusammenhängende orthogonale Läufe → diese Struktur explizit
        # machen, damit das flache MLP Linien-Strategie repräsentieren kann
        # (Quelle: Rust scoring::player_line_features).
        for p in [me, enemy]:
            lg = p.get("line_geo", {})
            features.extend(v / 6.0 for v in _padn(lg.get("h_hist"), 5))   # Läufe len 2-6
            features.extend(v / 6.0 for v in _padn(lg.get("v_hist"), 5))
            features.append(lg.get("cluster_sq", 0) / 150.0)               # Σ länge²
            features.extend(v / 12.0 for v in _padn(lg.get("row_potential"), 6))
            features.extend(v / 12.0 for v in _padn(lg.get("col_potential"), 6))

    # 7. Mondseite kleine Fabriken (pro Fabrik: 3 Positionen × 5 Farben = 15 Features)
    # Position 0 = oben (abholbar), Position 1 = darunter, Position 2 = ganz unten
    for f in data.get("factories", []):
        moon_features = [0.0] * 15
        stacks = f.get("moon", [])
        if stacks:
            stack = stacks[0]  # max 1 Stapel pro kleiner Fabrik
            for pos, stone in enumerate(reversed(stack)):
                if pos >= 3:
                    break
                c_id = COLOR_MAP.get(stone, -1)
                if c_id >= 0:
                    moon_features[pos * 5 + c_id] = 1.0
        features.extend(moon_features)

    # 8. GF Moon-Pool (flach — Farb-Counts, keine Reihenfolge relevant)
    pool = data.get("large_factory", {}).get("moon", [])
    pool_counts = [0] * 5
    for c_str in pool:
        c_id = COLOR_MAP.get(c_str, -1)
        if c_id >= 0:
            pool_counts[c_id] += 1
    features.extend([c / 10.0 for c in pool_counts])

    # 9. Kuppel-Display (max 3 Platten × 4 Spaces × 2 Features = 24)
    # Pro Space: is_filled (1) + required_color normalisiert (1)
    DOME_COLOR_MAP = {"blau": 1, "gelb": 2, "rot": 3, "schwarz": 4, "türkis": 5}
    dome_display = data.get("dome_display", [])
    for slot_idx in range(3):
        if slot_idx < len(dome_display):
            plate = dome_display[slot_idx]
            spaces = plate.get("spaces", []) if plate else []
            for space_idx in range(4):
                if space_idx < len(spaces):
                    space = spaces[space_idx]
                    filled = space.get("filled")
                    features.append(1.0 if filled is not None else 0.0)
                    req = space.get("color")
                    features.append(DOME_COLOR_MAP.get(req, 0) / 5.0)
                else:
                    features.extend([0.0, 0.0])
        else:
            features.extend([0.0] * 8)  # leerer Slot: 4 Spaces × 2 Features

    # 10. Kuppel-Stapel (Anzahl verbleibende Platten)
    features.append(data.get("dome_stack_count", 0) / 20.0)

    # 11. Erreichbare Spaltenfuellung des ziehenden Spielers (6) -- ans Ende
    # des flachen Blocks, spiegelbildlich zu features.rs Abschnitt 11.
    # GELESEN, nicht gerechnet: die Formel steht einmal in
    # plate_builder::achievable_column_fill und wird in
    # serialize::serialize_player ausgewertet. 0.0 als Rueckfall fuer alte
    # Schnappschuesse ohne das Feld (gleiches Muster wie
    # dome_wild_remaining_frac).
    _pi = data.get("current_player", 0)
    _spieler = data.get("players", [])
    _f_max = (_spieler[_pi].get("col_f_max", []) if _pi < len(_spieler) else [])
    for _c in range(6):
        features.append(float(_f_max[_c]) / 6.0 if _c < len(_f_max) else 0.0)

    # 12. Plattentyp-Sicht (PREREG_stack_top_feature.md par.6/par.10, v24-b04,
    # 2026-09-05), spiegelbildlich zu features.rs Abschnitt 12: acht Werte ANS
    # ENDE, Indizes 0..713 unveraendert. [top_is_special, top_is_wild] aus
    # `dome_stack_top_type` (offen sichtbare Rueckseite der obersten
    # Stapelplatte; leer oder altes JSON ohne Feld: 0/0), dann je Auslage-Slot
    # [has_special, has_wild] aus den `type`-Feldern der Platte (die
    # Farbkodierung in Abschnitt 9 kann WILD und SPECIAL nicht trennen).
    _top = data.get("dome_stack_top_type")
    features.append(1.0 if _top == "special" else 0.0)
    features.append(1.0 if _top == "wild" else 0.0)
    for _slot_idx in range(3):
        _has_special = 0.0
        _has_wild = 0.0
        if _slot_idx < len(dome_display) and dome_display[_slot_idx]:
            for _sp in dome_display[_slot_idx].get("spaces", []) or []:
                _t = _sp.get("type")
                if _t == "SPECIAL":
                    _has_special = 1.0
                elif _t == "WILD":
                    _has_wild = 1.0
        features.append(_has_special)
        features.append(_has_wild)

    # 13. Strafleisten-Farben (Nutzer 2026-09-05): je Spieler in Zugreihenfolge
    # (Spieler am Zug zuerst, wie Abschnitt 5) fuenf Farbzaehler der Strafleiste
    # /4 -- diese Fliesen wandern am Rundenende in den Turm und fehlen bis dahin
    # im Beutel+Turm-Zaehler.
    # 14. Phantom-Anteil je Musterreihe (Nutzer 2026-09-05): phantom_count /
    # capacity fuer die sechs Reihen je Spieler in Zugreihenfolge; Phantome
    # zaehlen im Fuellgrad (Abschnitt 5) mit, kehren aber nicht in den Turm
    # zurueck (round_end.rs).
    _cur = min(int(data.get("current_player", 0)), 1)
    _order = [_cur, 1 - _cur]
    for _pi in _order:
        _counts = [0.0] * 5
        _pl = _spieler[_pi] if _pi < len(_spieler) else {}
        for _t in _pl.get("floor", []) or []:
            _cid = COLOR_ID_MAP.get(_t, 0) - 1
            if 0 <= _cid < 5:
                _counts[_cid] += 1.0
        features.extend(c / 4.0 for c in _counts)
    for _pi in _order:
        _pl = _spieler[_pi] if _pi < len(_spieler) else {}
        _rows = _pl.get("pattern_lines", []) or []
        for _r in range(6):
            if _r < len(_rows):
                _cap = max(float(_rows[_r].get("capacity", 1) or 1), 1.0)
                features.append(float(_rows[_r].get("phantom_count", 0) or 0) / _cap)
            else:
                features.append(0.0)

    # 15. Kuppelstapel-Wissen (Variante B, PREREG_dome_stack_information_sets.md
    # par.7/par.15f, PREREG_v28_window.md par.6), spiegelbildlich zu features.rs
    # Abschnitt 15: elf Werte ANS ENDE, Indizes 0..743 unveraendert. Quelle ist
    # das Record-Feld `dome_pool_view` (serialize.rs, Sicht des Spielers am Zug).
    # FEHLT das Feld -- Alt-Records v25 bis v27 --, sind alle elf 0: der
    # Alt-Record sieht das Merkmal ausgeschaltet, nicht eine erfundene Sicht.
    #   744    Laenge des unbekannten Praefix          / 18
    #   745    Laenge aller EIGENEN Bloecke            / 18
    #   746    Spezial-Zaehler der eigenen Bloecke     / 9
    #   747    Wild-Zaehler der eigenen Bloecke        / 9
    #   748-751 Typ der obersten 4 Positionen des OBERSTEN eigenen Blocks
    #           (+1 Spezial, -1 Wild, 0 = keine Position)
    #   752    Laenge aller FREMDEN Bloecke            / 18
    #   753    Spezial-Zaehler der fremden Bloecke     / 9
    #   754    Wild-Zaehler der fremden Bloecke        / 9
    # 18 = NUM_DOME_TILE_DESIGNS, 9 = NUM_SPECIAL_DOME_TILES (dome.rs).
    _view = data.get("dome_pool_view")
    if not isinstance(_view, dict):
        _view = {}
    features.append(float(_view.get("unknown_prefix", 0) or 0) / DOME_TILE_COUNT)
    _own_len = _own_special = _own_wild = 0.0
    _foreign_len = _foreign_special = _foreign_wild = 0.0
    _top_types = [0.0] * DOME_POOL_TOP_TYPES
    _own_seen = False
    for _b in _view.get("blocks", []) or []:
        _len = float(_b.get("len", 0) or 0)
        _special = float(_b.get("special", 0) or 0)
        _wild = float(_b.get("wild", 0) or 0)
        if _b.get("own"):
            _own_len += _len
            _own_special += _special
            _own_wild += _wild
            if not _own_seen:
                _own_seen = True
                _types = _b.get("types") or []
                for _i in range(DOME_POOL_TOP_TYPES):
                    _t = _types[_i] if _i < len(_types) else None
                    _top_types[_i] = 1.0 if _t == "special" else (-1.0 if _t == "wild" else 0.0)
        else:
            _foreign_len += _len
            _foreign_special += _special
            _foreign_wild += _wild
    features.append(_own_len / DOME_TILE_COUNT)
    features.append(_own_special / DOME_SPECIAL_TILE_COUNT)
    features.append(_own_wild / DOME_SPECIAL_TILE_COUNT)
    features.extend(_top_types)
    features.append(_foreign_len / DOME_TILE_COUNT)
    features.append(_foreign_special / DOME_SPECIAL_TILE_COUNT)
    features.append(_foreign_wild / DOME_SPECIAL_TILE_COUNT)

    # SCHARFSCHALTUNG: Abschnitt 16 haengt an `config.INPUT_SIZE` -- derselben
    # Stelle, aus der `file_cache_key.py` den Blockschluessel bildet. Steht dort
    # noch 755 (installiertes Wheel ohne Abschnitt 16), liefert der Zwilling den
    # alten Vektor und kann keine 755er-Bloecke unter einem 794er-Schluessel
    # erzeugen (Unfall vom 2026-09-11). Der Wheel-Bau setzt beides in EINEM Zug.
    if _legacy_size() < LEN_WITH_SIGHT_APPENDIX:
        return torch.tensor(features, dtype=torch.float32)

    # 16. Sicht-Anbau (Sicht-Arm v29-b03, PREREG_stack_top_feature.md par.13/15,
    # PREREG_v29_window.md par.6c), spiegelbildlich zu features.rs Abschnitt 16:
    # 39 Werte ANS ENDE, Indizes 0..754 unveraendert. Alle Quellen sind
    # Record-Felder; fehlt eines -- Alt-Records --, bleibt der zugehoerige Wert
    # 0, dieselbe Toleranz wie in Abschnitt 15 (Merkmal aus, keine erfundene
    # Sicht). Kriterium des Arms ist SICHTGLEICHHEIT, nicht Elo (par.1).
    #   755-757 P.3 Ziehserie: Zahl gezogener Platten /18, davon Wild /18,
    #           davon Spezial /18. Die 18 Design-Bits der Ziehserie bleiben
    #           DRAUSSEN (par.16: die Vorderseiten sind erst nach dem Aufhoeren
    #           bekannt), deshalb INPUT_SIZE 794 und nicht 812.
    #   758-763 P.7 Phase als One-Hot ueber die sechs Phasen (PHASE_ORDER)
    #   764-768 P.9 Turm je Farbe /13
    #   769-770 P.11 gehaltene Bonuschips /10, Spieler am Zug zuerst
    #   771-788 P.12 18 Bits: Design liegt in einem EIGENEN Block (Quelle
    #           `dome_pool_view.blocks[].designs`, sortierte Multimenge, steht
    #           nur am eigenen Block). Regel: gezogen wird mit der Rueckseite
    #           nach oben, erst wer aufhoert, dreht seine Platten um -- fremde
    #           Designs hat der Betrachter nie gesehen.
    #   789-790 P.13 Tiefe des ersten eigenen Blocks /18, Zahl eigener Bloecke /6
    #   791-792 P.14 (tiled_max_row + 1)/6, Spieler am Zug zuerst
    #   793     P.15 Startspieler der naechsten Runde ist der Spieler am Zug

    # P.3 -- Ziehserie. `pending_stack_draw` traegt die bereits gezogenen
    # Platten als Objekte; `bonus > 0` ist der Spezial-Typ (dome.rs:
    # `is_special_type`).
    _draw = data.get("pending_stack_draw") or []
    if not isinstance(_draw, list):
        _draw = []
    _drawn_special = sum(1 for _t in _draw if float((_t or {}).get("bonus", 0) or 0) > 0)
    features.append(len(_draw) / DOME_TILE_COUNT)
    features.append((len(_draw) - _drawn_special) / DOME_TILE_COUNT)
    features.append(_drawn_special / DOME_TILE_COUNT)

    # P.7 -- Phase als One-Hot. Ein unbekannter String laesst alle sechs auf 0.
    #
    # KORREKTUR 2026-09-14, Zwilling zu features.rs: waehrend der Startsetzung steht
    # `phase` auf "drafting" (Phase::StartPlacement wird in der Engine nie
    # zugewiesen). Der Sichtpunkt wird deshalb aus `players[i].start_placed`
    # abgeleitet -- solange das bei irgendeinem Spieler False ist, steht eine
    # Startsetzung aus. Fehlt das Feld (Alt-Snappschuesse), bleibt alles wie bisher.
    _phase = data.get("phase")
    _players = data.get("players") or []
    if isinstance(_players, list) and any(
        isinstance(_p, dict) and _p.get("start_placed") is False for _p in _players
    ):
        _phase = "start_placement"
    for _name in PHASE_ORDER:
        features.append(1.0 if _phase == _name else 0.0)

    # P.9 -- Turm je Farbe.
    _tower = data.get("tower_colors") or []
    if not isinstance(_tower, list):
        _tower = []
    for _i in range(5):
        _v = _tower[_i] if _i < len(_tower) else 0
        features.append(float(_v or 0) / TOWER_COLOR_NORM)

    # Spieler am Zug zuerst, dann der Gegner -- dieselbe Reihenfolge wie in
    # allen spielerbezogenen Abschnitten davor (features.rs: `order`).
    _players = data.get("players") or []
    _curr = int(data.get("current_player", 0) or 0)
    _order = [_curr, 1 - _curr] if len(_players) == 2 else list(range(len(_players)))

    # P.11 -- gehaltene Bonuschips je Spieler.
    for _pi in _order:
        _p = _players[_pi] if _pi < len(_players) else {}
        features.append(float((_p or {}).get("unused_chip_count", 0) or 0) / BONUS_CHIP_NORM)

    # P.12 -- Design liegt in einem EIGENEN Block. Quelle ist das additive
    # Feld `designs` (serialize.rs), das nur am eigenen Block steht: die
    # Vorderseite sieht allein, wer aufgehoert hat zu ziehen. Alt-Records ohne
    # das Feld lassen alle 18 Bits auf 0.
    _known = [0.0] * int(DOME_TILE_COUNT)
    for _b in _view.get("blocks", []) or []:
        if not _b.get("own"):
            continue
        for _d in (_b.get("designs") or []):
            _di = int(_d)
            if 0 <= _di < len(_known):
                _known[_di] = 1.0
    features.extend(_known)

    # P.13 -- Blockstruktur: Tiefe des ersten eigenen Blocks (Zahl der Platten
    # VOR ihm in den bekannten Bloecken) und Zahl eigener Bloecke.
    _depth_first_own = 0.0
    _own_blocks = 0
    _seen_own = False
    # Die Tiefe zaehlt AB DEM STAPELANFANG, also einschliesslich des unbekannten
    # Praefix -- so wie features.rs es tut. Bei 0 zu beginnen waere die Tiefe
    # innerhalb der bekannten Bloecke und wich am 2026-09-14 im Paritaetstor ab
    # (Index 789, Rust 7/18 gegen Python 0).
    _running = float(_view.get("unknown_prefix", 0) or 0)
    for _b in _view.get("blocks", []) or []:
        if _b.get("own"):
            _own_blocks += 1
            if not _seen_own:
                _seen_own = True
                _depth_first_own = _running
        _running += float(_b.get("len", 0) or 0)
    features.append(_depth_first_own / DOME_TILE_COUNT)
    features.append(_own_blocks / OWN_BLOCK_COUNT_NORM)

    # P.14 -- Sperrstand der Musterreihen. `tiled_max_row` laeuft -1 (nichts
    # belegt) bis 5; nach einer tieferen Reihe sind alle darueber fuer den Rest
    # der Phase gesperrt (docs/engine_manual.md Z.131-134).
    for _pi in _order:
        _p = _players[_pi] if _pi < len(_players) else {}
        _tmr = (_p or {}).get("tiled_max_row")
        _tmr = -1 if _tmr is None else int(_tmr)
        features.append((_tmr + 1) / PATTERN_LINE_COUNT)

    # P.15 -- ist der Spieler am Zug auch Startspieler der naechsten Runde?
    _fpn = data.get("first_player_next_round")
    features.append(1.0 if (_fpn is not None and int(_fpn) == _curr) else 0.0)

    # SCHARFSCHALTUNG Abschnitt 17, dieselbe Schaltstelle wie oben: solange
    # `config.INPUT_SIZE` unter 884 steht, endet der Vektor hier.
    if _legacy_size() < LEN_WITH_TILING_PROJECTION:
        return torch.tensor(features, dtype=torch.float32)

    # 17. Tiling-Projektion (Variante C, Arm v29-b07,
    # PREREG_round_transition_search_sampling.md par.18): 90 Werte ANS ENDE,
    # Indizes 0..793 unveraendert. Je Spieler in Zugreihenfolge 36 Zellen "wird
    # im Tiling DIESER Runde neu gefuellt" plus 9 Slots "wird in dieser Runde
    # vollendet".
    #
    # DIESER EINE BLOCK IST KEIN PYTHON-ZWILLING (par.18.3 Punkt 4): er braucht
    # den exakten Tiling-Loeser der Engine. Ein Nachbau hier waere eine ZWEITE
    # Wahrheitsquelle fuer eine Spielregel -- genau das, was CLAUDE.md
    # ("Spielregeln: in den Code schauen, nie ableiten") und die Lehre aus den
    # symmetrischen Defekten verbieten. Gerufen wird dieselbe Funktion, die der
    # Rust-Pfad nutzt; die 90 Werte sind damit bitgleich per Konstruktion.
    #
    # Ein fehlendes oder zu altes Wheel ist ein HARTER Fehler und KEIN stiller
    # Nullblock: ein Nullblock unter dem 884er-Cache-Schluessel waere die
    # Umkehrung des Unfalls vom 2026-09-11 und genauso unsichtbar.
    features.extend([0.0] * TILING_PROJECTION_VALUES if NO_SOLVER_INPUTS else _tiling_projection_values(data))

    # SCHARFSCHALTUNG Abschnitt 18, dieselbe Schaltstelle wie oben: solange
    # `config.INPUT_SIZE` unter 888 steht, endet der Vektor hier.
    if _legacy_size() < LEN_WITH_ORDERED_DESIGNS:
        return torch.tensor(features, dtype=torch.float32)

    # 18. Geordnete eigene Designs (R2 / Merkmal P.16,
    # PREREG_dome_return_order.md par.12.6), spiegelbildlich zu features.rs
    # Abschnitt 18: vier Werte ANS ENDE, Indizes 0..883 unveraendert.
    # Design-Nummer der Positionen 0..3 des OBERSTEN EIGENEN Rueckgabeblocks als
    # `tile_id / 17`; `0`, wenn die Position fehlt oder das Feld nicht da ist
    # (Alt-Records bis v29 lesen sich als "Merkmal aus").
    #
    # Quelle ist `dome_pool_view.blocks[].designs_ordered` -- dieselbe Menge wie
    # das sortierte `designs` (P.12, Indizes 771-788), aber in
    # Stapelreihenfolge. Nur der eigene Block traegt das Feld; fremde Bloecke
    # haben `null` (die Vorderseite eines fremden Blocks hat der Betrachter nie
    # gesehen, erst recht nicht ihre Reihenfolge).
    _ordered = [0.0] * ORDERED_DESIGN_VALUES
    for _b in _view.get("blocks", []) or []:
        if not _b.get("own"):
            continue
        _ids = _b.get("designs_ordered") or []
        if isinstance(_ids, list):
            for _i in range(ORDERED_DESIGN_VALUES):
                if _i < len(_ids) and _ids[_i] is not None:
                    _ordered[_i] = float(int(_ids[_i])) / ORDERED_DESIGN_NORM
        break  # nur der OBERSTE eigene Block, wie features.rs
    features.extend(_ordered)

    # E4-Arm (Angebots-Bedarfs-Block, 48 Werte ANS ENDE, Indizes 0..887 unveraendert):
    # wie Abschnitt 17 KEIN Python-Nachbau -- die Zugfolge (Steinzahl, Reihe,
    # Ueberlauf) ist eine Spielregel und kommt aus dem Wheel
    # (`supply_demand_values_from_json`). Bei INPUT_SIZE 888 ein No-Op.
    _w0 = width_without_chip_stage(_legacy_size())  # S3: davorliegende Bloecke entscheiden an der Restbreite
    features = append_supply_demand(features, data, _w0)
    # Ast C (par.4m): Chip-Gedaechtnis aus dem Wheel (`chip_memory_values_from_json`),
    # 30 Werte hinter Basis und E4. Ausserhalb von 918/966 ein No-Op.
    features = append_chip_memory(features, data, _w0)
    # par.6c: offene Rundenabrechnung aus dem Wheel (`margin_booked_values_from_json`),
    # 2 Werte ganz hinten. Ausserhalb von 890/938/920/968 ein No-Op.
    features = append_margin_booked(features, data, _w0)
    features = append_chip_stage(features, data, _legacy_size())  # S3: ganz hinten

    return torch.tensor(features, dtype=torch.float32)


def _tiling_projection_values(data):
    """Die 90 Werte von Abschnitt 17 aus dem Wheel (siehe Begruendung oben).

    Spiegelt `features.rs::tiling_projection_from_json`: derselbe Loeser, dieselbe
    Reihenfolge, dieselbe Nulltoleranz fuer Alt-Snapshots (die faellt in Rust,
    nicht hier -- hier ist ein FEHLENDER Export der harte Fehler).
    """
    import mosaic_rust
    if not hasattr(mosaic_rust, "tiling_projection_values_from_json"):
        raise RuntimeError(
            "Das installierte Wheel kennt `tiling_projection_values_from_json` nicht, "
            "config.INPUT_SIZE steht aber schon auf >= %d (Abschnitt 17, Arm v29-b07). "
            "Wheel neu bauen und installieren -- ein Nullblock waere ein stiller "
            "Cache-Unfall." % LEN_WITH_TILING_PROJECTION
        )
    _v = mosaic_rust.tiling_projection_values_from_json(json.dumps(data))
    if len(_v) != TILING_PROJECTION_VALUES:
        raise RuntimeError(
            "tiling_projection_values_from_json lieferte %d Werte, erwartet %d"
            % (len(_v), TILING_PROJECTION_VALUES)
        )
    return _v


# --- 2D-Encoder-Skelett (Task #11, Phase 1) --------------------------------
# `state_to_planes` ist der 2D-Zweig NEBEN `state_to_tensor` (das oben
# UNVERAENDERT bleibt) -- additiv, siehe archive/design_2d_encoder.md für die
# vollständige Begründung der Kanal-Aufteilung und des Geometrie-Gatings.
# Kein Training/HDF5-Cache-Bau in Phase 1 (Stopp-Linie) -- reines
# Format-Skelett, per Selbsttest (siehe tools/) gegen echte Zustände geprüft.

# Dieselben 5 Farben wie COLOR_MAP oben, aber als geordnete Liste (Index =
# Kanal-Offset in state_to_planes, siehe _board_channels).
DOME_COLORS_5 = ["blau", "gelb", "rot", "schwarz", "türkis"]
_SPACE_TYPE_IDX = {"NORMAL": 0, "WILD": 1, "SPECIAL": 2}

# Slot-Koordinaten (sr, sc) der 4 Eckplatten -- siehe
# scoring.rs::score_corner_tiles: (0,0)/(0,2) zählen 3 Pkt, (2,0)/(2,2)
# zählen 8 Pkt (asymmetrisch je Ecke) -- daher 4 EINZELNE Masken statt einer
# gemeinsamen (design_2d_encoder.md Abschnitt 4).
_CORNER_SLOTS = [(0, 0), (0, 2), (2, 0), (2, 2)]


def _build_geometry_masks() -> dict:
    """Konstante 6x6-Positions-Masken der Wertungsgeometrie (Zeilen/Spalten/
    Diagonalen/Rand/Ecken) -- unabhängig vom Spielzustand, einmal berechnet.
    Quelle der Geometrie: engine/src/scoring.rs (build_grid/score_*), siehe
    archive/design_2d_encoder.md Abschnitt 2+4."""
    row = torch.zeros(6, 6, 6)
    col = torch.zeros(6, 6, 6)
    for i in range(6):
        row[i, i, :] = 1.0
        col[i, :, i] = 1.0
    diag = torch.zeros(2, 6, 6)
    for i in range(6):
        diag[0, i, i] = 1.0       # Hauptdiagonale
        diag[1, i, 5 - i] = 1.0   # Nebendiagonale
    border = torch.zeros(1, 6, 6)
    for r in range(6):
        for c in range(6):
            if r in (0, 5) or c in (0, 5):
                border[0, r, c] = 1.0
    corner = torch.zeros(4, 6, 6)
    for k, (sr, sc) in enumerate(_CORNER_SLOTS):
        corner[k, sr * 2:sr * 2 + 2, sc * 2:sc * 2 + 2] = 1.0
    return {"row": row, "col": col, "diag": diag, "border": border, "corner": corner}


_GEOM = _build_geometry_masks()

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


def _board_channels(dome_grid) -> torch.Tensor:
    """16 Kanäle für EIN Spielerbrett (6x6) -- siehe Tabelle in
    archive/design_2d_encoder.md Abschnitt 3. `dome_grid`: 3x3-Liste von Slots
    (oder None), jeder Slot ein Dict mit `spaces` (Liste von 4 Space-Dicts,
    Reihenfolge TL,TR,BL,BR -- identisch zu scoring.rs::build_grid)."""
    ch = torch.zeros(16, 6, 6)
    for sr in range(3):
        row = dome_grid[sr] if sr < len(dome_grid) else []
        for sc in range(3):
            slot = row[sc] if sc < len(row) else None
            if slot is None:
                continue
            spaces = slot.get("spaces", [{}, {}, {}, {}])
            for si in range(4):
                sp = spaces[si] if si < len(spaces) else {}
                r = sr * 2 + si // 2
                c = sc * 2 + si % 2
                ch[0, r, c] = 1.0  # Slot vorhanden
                filled = sp.get("filled")
                if filled in DOME_COLORS_5:
                    ch[1 + DOME_COLORS_5.index(filled), r, c] = 1.0
                elif filled == "special":
                    ch[6, r, c] = 1.0
                req = sp.get("color")
                if req in DOME_COLORS_5:
                    ch[7 + DOME_COLORS_5.index(req), r, c] = 1.0
                sp_type = sp.get("type", "NORMAL")
                ch[12 + _SPACE_TYPE_IDX.get(sp_type, 0), r, c] = 1.0
                if sp.get("locked", False):
                    ch[15, r, c] = 1.0
    return ch


def state_to_planes(data) -> torch.Tensor:
    """Planes [C,6,6] aus dem Serializer-Dict.

    Weiche zwischen dem Python-Zwilling und dem Rust-Bauer
    (`MOSAIC_FEATURES_FROM_RUST=1`, PREREG_rust_data_layer.md par.2 Teil A),
    Gegenstueck zu `state_to_tensor`."""
    if _FEATURES_FROM_RUST:
        return state_to_planes_rust(data)
    check_python_twin_allowed()
    return state_to_planes_python(data)


def state_to_planes_python(data) -> torch.Tensor:
    """2D-Gegenstück zu `state_to_tensor` (Task #11 Phase 1) -- Format
    [C,6,6], C=NUM_PLANES_CHANNELS=79. ADDITIV: `state_to_tensor` bleibt
    unverändert, dies ist ein PARALLELER Zweig für den geplanten
    Conv-Encoder (siehe archive/design_2d_encoder.md). Ego-Perspektive wie
    überall sonst: erst der Spieler am Zug, dann der Gegner."""
    curr_pi = data.get("current_player", 0)
    enemy_pi = 1 - curr_pi
    players = data.get("players", [])
    if len(players) != 2:
        return torch.zeros(NUM_PLANES_CHANNELS, 6, 6)

    me_grid = players[curr_pi].get("dome_grid", [])
    enemy_grid = players[enemy_pi].get("dome_grid", [])
    board = torch.cat([_board_channels(me_grid), _board_channels(enemy_grid)], dim=0)  # [32,6,6]

    scoring_ids = set(data.get("scoring_tile_ids", []))

    def gate(tid: int) -> float:
        return 1.0 if tid in scoring_ids else 0.0

    raw_geom = torch.cat(
        [_GEOM["row"], _GEOM["col"], _GEOM["diag"], _GEOM["border"], _GEOM["corner"]], dim=0
    )  # [19,6,6]

    gated = torch.cat([
        _GEOM["row"] * gate(0),
        _GEOM["row"] * gate(7),
        _GEOM["col"] * gate(1),
        _GEOM["diag"] * gate(2),
        _GEOM["border"] * gate(4),
        _GEOM["corner"] * gate(5),
    ], dim=0)  # [25,6,6]

    # Kanal 76: Erreichbarkeit je Zelle fuer den ziehenden Spieler,
    # spiegelbildlich zu features.rs. GELESEN aus `cell_reachable_mask`
    # (Bit r*6+c), nicht gerechnet -- die Formel steht einmal in
    # column_build::cell_is_completable und wird in serialize_player
    # ausgewertet. Fehlt das Feld (alte Schnappschuesse), bleibt die Ebene 0.
    _mask = int(players[curr_pi].get("cell_reachable_mask", 0))
    _reach = torch.zeros(1, 6, 6)
    for _r in range(6):
        for _c in range(6):
            if _mask >> (_r * 6 + _c) & 1:
                _reach[0, _r, _c] = 1.0

    # Kanaele 77/78 (PREREG_special_tile_yield.md par.4a), NUR ziehender
    # Spieler, spiegelbildlich zu `features.rs::write_special_tile_channels_direct`:
    #   [0] ausstehender Ertrag  = pattern_row + 1 = r + 1 (1..6) auf einem
    #       noch UNGEFUELLTEN SPECIAL-Feld (Punktformel round_end.rs:361-362),
    #   [1] Abstand zur Ausloesung = Zahl der noch ungefuellten
    #       Nicht-SPECIAL-Felder desselben Slots (0..3; WILD zaehlt als
    #       Nicht-SPECIAL, Freischaltbedingung dome.rs::try_unlock_special).
    # Alles Uebrige 0; ein Ertrag > 0 unterscheidet "Abstand 0" von
    # "kein Spezialfeld". GERECHNET aus `dome_grid`, nicht aus einem neuen
    # serialisierten Feld gelesen -- so wirken die Kanaele rueckwirkend auf
    # dem gesamten Bestandskorpus. KEINE Normalisierung: die Skalierung
    # lernt das Netz.
    # Ablations-Schalter MOSAIC_SPECIAL_PLANES_OFF (PREREG_special_tile_yield.md
    # par.6 P1, Arm v29-b02): laesst beide Kanaele auf Null. Default AUS =
    # bit-identisches Bestandsverhalten. Spiegelbild zu
    # `features.rs::special_planes_off` -- die beiden Pfade MUESSEN denselben
    # Schalter lesen, sonst weichen Rust- und Python-Encoder voneinander ab und
    # der Paritaetstest faellt (genau dafuer gibt es ihn).
    _special = torch.zeros(2, 6, 6)
    if _special_planes_off():
        _sr_range = range(0)   # Schleife faellt aus, Kanaele bleiben Null
    else:
        _sr_range = range(3)
    for _sr in _sr_range:
        _row = me_grid[_sr] if _sr < len(me_grid) else []
        for _sc in range(3):
            _slot = _row[_sc] if _sc < len(_row) else None
            if _slot is None:
                continue
            _spaces = _slot.get("spaces", [{}, {}, {}, {}])
            _open_others = sum(
                1 for _sp in _spaces
                if _sp.get("type", "NORMAL") != "SPECIAL" and _sp.get("filled") is None
            )
            for _si in range(4):
                _sp = _spaces[_si] if _si < len(_spaces) else {}
                if _sp.get("type", "NORMAL") != "SPECIAL" or _sp.get("filled") is not None:
                    continue
                _r = _sr * 2 + _si // 2
                _c = _sc * 2 + _si % 2
                _special[0, _r, _c] = float(_r + 1)
                _special[1, _r, _c] = float(_open_others)

    return torch.cat([board, raw_geom, gated, _reach, _special], dim=0)  # [79,6,6]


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

# Policy-Ziel-Schärfung (Experiment, 2026-07-19): die rohen MCTS-Visit-Anteile
# (`step["policy"]`s `prob`-Werte, Heuristik-Selfplay) sind selbst oft recht
# flach (Stone-only-Diagnose: Ø Max-Prob nur 0.503, 41.7% "sehr flach") --
# das gemessene Policy-Top-1 des trainierten Netzes (61.8%) liegt nah an
# dieser Ziel-eigenen Unschärfe, nicht klar darunter (siehe
# project_v8d_value_head_root_cause-Memory). Exponent >1 schärft die
# Ziel-Verteilung vor dem Training nach (p → p^k, renormiert), OHNE neues
# Self-Play zu brauchen -- reiner Trainings-Loss-Hebel auf dem bestehenden
# Korpus. 1.0 = unveraendert (bisheriges Verhalten).
POLICY_TARGET_SHARPEN_EXPONENT = 2.0


def _dome_grids_from_dome(dome_grid):
    """(filled, colors) als je 6x6-Raster fuer EIN Spielerbrett.

    Positionsabbildung EXAKT wie `scoring.rs::build_grid` (Zeile 271):
    `grid[sr*2 + si//2][sc*2 + si%2]` -- die Kuppelplaettchen sind 2x2
    (`dome.rs`), 3x3 Slots x 4 Spaces = das 6x6-Gitter.

    `filled[r][c]`  = True, wenn das Feld belegt ist (Farbe ODER Spezialstein).
    `colors[r][c]`  = Farbstring, oder None bei leer/Spezialstein -- genau die
                      Regel aus `scoring.rs::row_unique_colors` (Zeile 302),
                      die `placed_special` ueberspringt und nur `placed_color`
                      zaehlt.
    """
    filled = [[False] * 6 for _ in range(6)]
    colors: list[list[str | None]] = [[None] * 6 for _ in range(6)]
    for sr in range(3):
        row = dome_grid[sr] if sr < len(dome_grid) else []
        for sc in range(3):
            slot = row[sc] if sc < len(row) else None
            if not slot:
                continue
            for si, sp in enumerate(slot.get("spaces", [])[:4]):
                val = sp.get("filled")
                if val is None:
                    continue
                r, c = sr * 2 + si // 2, sc * 2 + si % 2
                filled[r][c] = True
                if val != "special":
                    colors[r][c] = val
    return filled, colors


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


RETIRED_HEAD_PREFIXES = ("ownership_head.", "endgame_head.")
"""K7 (PREREG_entity_search_generations.md par.6, 2026-11-30): Koepfe, die es
nicht mehr gibt -- `ownership` (flach, 2D-Ablesung, Konjunktions-Erweiterung)
und `endgame`. Alt-Checkpoints (Tessa, v34-b01, Entity-Stufe 1) tragen ihre
Gewichte; `drop_retired_head_keys` laesst sie beim Laden mit Hinweis weg."""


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


def moon_head_present(state: dict) -> bool:
    """K7: traegt der Checkpoint den Mondkopf (`moon_order_head`)? Alt-
    Checkpoints ja, neue Netze per Default nein."""
    return "moon_order_head.0.weight" in state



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
# (Formen wie g2-b51 an den Tuermen; Klasse `ParametricMarginLogits` in entity_towers_net.py).
# Code der Form im Puffer `value_head.3.param_mode` (1 = logistic, 2 = logistic2).
VALUE_HEAD_PARAM_MODES = ("logistic", "logistic2")
VALUE_HEAD_PARAM_KEY = "value_head.3.param_mode"
# Praefixe des Hauptausgangs, die beim warmen Start mit parametrischem Kopf NEU beginnen:
# die Ausgabeschicht `value_head.2` (P statt K Ausgaenge) und der Formpuffer `value_head.3`.
VALUE_HEAD_PARAM_FRESH_PREFIXES = ("value_head.2.", "value_head.3.")


def value_head_param_from_state(state: dict):
    """Form des parametrischen Wert-Hauptkopfs AUS DEN GEWICHTEN: None = freier Kopf (Bestand),
    sonst "logistic" / "logistic2" aus dem Puffer `value_head.3.param_mode`. Absichtlich NICHT in
    `checkpoint_model_kwargs`: die Tuerme-Exporte (tools/export_towers_onnx.py) reichen beide
    Kwarg-Quellen nebeneinander durch, ein doppeltes `value_head_param` brache dort ab."""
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
    value, points, optional opp_points; `moon` nur mit `moon_head=True` (Alt-
    Checkpoints, `moon_head_present`), neue Netze per Default ohne. Die
    Ausgabereihenfolge nennt `output_names()`; `forward` liefert das Tupel in
    genau dieser Reihenfolge, `named_outputs` macht daraus ein Dict. Die Engine
    liest die Ausgaenge per NAME (`net.rs::detect_core_outputs`). Der flache
    Vorgaenger `MosaicNet`, die Ownership-Koepfe (flach, 2D, Konjunktionen) und
    der Endgame-Kopf sind entfernt (`RETIRED_HEAD_PREFIXES`).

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
                 opp_points_head=False, moon_head=False,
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

        # Köpfe (Klassendoku): Deklarationsreihenfolge = Bestand, damit Alt-
        # Checkpoints mit Mondkopf in derselben Initialisierungsreihenfolge
        # gebaut werden.
        if policy_hidden and policy_hidden > 0:
            self.policy_head = nn.Sequential(
                nn.Linear(hidden_size, policy_hidden),
                nn.ReLU(),
                nn.Linear(policy_hidden, num_actions),
            )
        else:
            self.policy_head = nn.Sequential(nn.Linear(hidden_size, num_actions))

        # Mondkopf: 5 Logits (eine je Farbe, Plackett-Luce). K7: nur noch auf
        # Wunsch (`moon_head=True`), fuer Alt-Checkpoints; bei 414er-Netzen
        # entscheidet in der Suche der Mondknoten.
        self.has_moon_head = bool(moon_head)
        if self.has_moon_head:
            self.moon_order_head = nn.Sequential(
                nn.Linear(hidden_size, 32),
                nn.ReLU(),
                nn.Linear(32, 5),
            )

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
        fuer jede Eingabe (letzte Schicht Gewicht 0, Bias auf den Startwert), numerisch wie
        `MosaicEntityTowersNet._rebuild_value_head_param`. Unterschied: die versteckte Schicht
        bleibt DIESELBE (gleiche Anfangsgewichte wie ohne den Knopf), und die neue letzte Schicht
        entsteht mit abgezweigtem Zufallsgenerator, sodass der globale Zustand danach dem des
        freien Baus gleicht; bei gleichem Seed bleibt Batch-Reihenfolge und Rest-Init identisch
        zum Lauf ohne den Knopf (Paarung g3-b09 gegen g3-b01)."""
        import math
        from entity_towers_net import (PARAM_SCALE_MIN, PARAM_START_SD, ParametricMarginLogits,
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
        if self.has_moon_head:
            names.append("moon")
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
        c = self._spatial(x_planes_in, x_flat_in).flatten(1)
        f = self.flat_branch(x_flat_in)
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
        heads = {"policy": self.policy_head(shared), "value": value_out, "points": pts_out}
        if self.has_moon_head:
            heads["moon"] = self.moon_order_head(shared)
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
    Fehlende Koepfe (z.B. `moon` bei neuen Netzen) fehlen im Dict; Aufrufer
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

    def forward(self, x):
        b, t, d = x.shape
        q, k, v = self.qkv(x).chunk(3, dim=-1)
        q = q.reshape(b, t, self.heads, self.dk).transpose(1, 2)
        k = k.reshape(b, t, self.heads, self.dk).transpose(1, 2)
        v = v.reshape(b, t, self.heads, self.dk).transpose(1, 2)
        att = torch.softmax(torch.matmul(q, k.transpose(-2, -1)) * (self.dk ** -0.5), dim=-1)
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

    def forward(self, x):
        x = x + self.attn(self.norm1(x))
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

    def forward(self, x_planes, x_flat=None):
        b = x_planes.shape[0]
        x = x_planes.reshape(b, self.in_channels, 36).transpose(1, 2)
        if self.row_info is not None:
            if x_flat is None:
                raise ValueError("EntityCellTrunk mit Reihen-Info braucht den Flachvektor (x_flat)")
            x = torch.cat([x, self.row_info(x_flat, x_planes).to(x.dtype)], dim=-1)   # Token [B,36,C+16]
        x = self.embed(x) + self.pos
        for blk in self.blocks:
            x = blk(x)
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
                 planes_channels=NUM_PLANES_CHANNELS, entity_row_info=False, **kwargs):
        # Schritt B (par.4i-h-8): Reihen-Info nur am gemeinsamen Netz (die Tuerme setzen
        # `_row_info_supported` auf False).
        if entity_row_info and not self._row_info_supported:
            raise ValueError(f"{type(self).__name__}: entity_row_info ist mit dieser Bauform (Tuerme) nicht "
                             f"vorgesehen")
        # Der Fusions-Eingang des Elternteils ist conv_channels * 36; mit
        # conv_channels = d_model passt er genau auf den abgeflachten Token-Ausgang.
        super().__init__(input_size, num_actions=num_actions, hidden_size=hidden_size,
                         planes_channels=planes_channels, conv_channels=d_model, conv_layers=1,
                         **kwargs)
        self.entity_row_info = bool(entity_row_info)
        self.conv = EntityCellTrunk(planes_channels, d_model, entity_layers, entity_heads,
                                    row_info_width=int(input_size) if entity_row_info else None)
        if self.entity_row_info:
            # Puffer ohne Zufallszug: macht den Checkpoint selbstbeschreibend (Muster TOWERS_MARKER_KEY).
            self.register_buffer(ROW_INFO_MARKER_KEY, torch.ones(1))
        # A1/A2 (par.4k): Rundenbloecke erst nach dem Token-Trunk, damit alle anderen
        # Module bei gleichem Seed so initialisiert werden wie ohne Bloecke.
        self._add_round_blocks()

    _defer_round_blocks = True
    _row_info_supported = True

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
            c = self._spatial(x_planes, x_flat).flatten(1)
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


# g2-b35 (evaluations/PREREG_entity_shared_base_towers.md par.3): Entity-Netz mit geteilter
# Basis und zwei Tuermen, Klasse `entity_towers_net.MosaicEntityTowersNet`. Der Marker-Puffer
# macht den Checkpoint selbstbeschreibend (Muster `INPUT_RESCALE_MARKER_KEY`); das
# Checkpoint-Feld `entity_architecture` ist Dokumentation und muss zum Marker passen.
ENTITY_ARCHITECTURE_JOINT = "joint"
ENTITY_ARCHITECTURE_TOWERS = "towers"
ENTITY_ARCHITECTURES = (ENTITY_ARCHITECTURE_JOINT, ENTITY_ARCHITECTURE_TOWERS)
TOWERS_MARKER_KEY = "towers_marker"


def is_towers_state_dict(state: dict) -> bool:
    """True fuer Checkpoints von `MosaicEntityTowersNet` (g2-b35). Solche Checkpoints sind
    zugleich Entity-Checkpoints (`is_entity_state_dict`); wer sie als `MosaicEntityNet` baute,
    bekaeme still die Policy-Fusion als Wert-Rumpf. Darum fragt `build_model_from_checkpoint`
    diesen Marker ZUERST."""
    return TOWERS_MARKER_KEY in state


def entity_architecture_from_checkpoint(ckpt: dict) -> str:
    """Bauform eines Checkpoint-Dicts: Feld "entity_architecture" (fehlt = "joint", Bestand)
    gegen den Marker im state_dict. Widerspruch oder unbekannter Wert -> ValueError (Muster
    `input_rescale_from_checkpoint`)."""
    from_state = (ENTITY_ARCHITECTURE_TOWERS if is_towers_state_dict(ckpt["model_state"])
                  else ENTITY_ARCHITECTURE_JOINT)
    field = ckpt.get("entity_architecture", from_state)
    if field not in ENTITY_ARCHITECTURES:
        raise ValueError(f"Checkpoint-Feld entity_architecture={field!r} unbekannt "
                         f"(erwartet {ENTITY_ARCHITECTURES})")
    if field != from_state:
        raise ValueError(f"Checkpoint widerspruechlich: Feld entity_architecture={field!r}, "
                         f"state_dict sagt {from_state!r} (Marker {TOWERS_MARKER_KEY})")
    return field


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
    return hp


def checkpoint_model_kwargs(state: dict) -> dict:
    """K7: die Kopf-Konstruktorargumente eines 2D-/Entity-Checkpoints AUS DEM
    STATE_DICT (Muster `points_dist_bins_from_state`). Gemeinsam fuer
    `build_model_from_checkpoint` und `export_onnx.py`, damit beide dasselbe
    Modell bauen."""
    return dict(points_dist_bins=points_dist_bins_from_state(state),
                opp_points_head=opp_points_head_present(state),
                moon_head=moon_head_present(state),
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
    und die ONNX-Exporte (export_onnx.py, tools/export_towers_onnx.py,
    tools/export_actor_critic_onnx.py), damit Checkpoints mit schmalerem Kopf als
    `config.NUM_ACTIONS` (415er-Netze nach dem Wechsel auf 451, S1 des
    Netz-Tilings) exportierbar bleiben."""
    pk = "policy_head.2.weight" if "policy_head.2.weight" in state else "policy_head.0.weight"
    return int(state[pk].shape[0])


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
    encoder = encoder_from_state_dict(state)
    if encoder != "2d":
        raise ValueError("Flach-Checkpoint (MosaicNet) -- der flache Encoder ist seit K7 "
                         "(2026-11-30) entfernt, nur 2D- und Entity-Checkpoints sind ladbar.")
    # g2-b13: Feld und Marker muessen passen; die Fassung selbst kommt ueber
    # `checkpoint_model_kwargs` aus dem Marker im state_dict.
    input_rescale_from_checkpoint(ckpt)
    state = drop_retired_head_keys(state)
    hs = hidden_override if hidden_override is not None else ckpt.get("hidden_size", HIDDEN_SIZE)
    # Policy-Breite AUS DEM CHECKPOINT, nicht aus `config.NUM_ACTIONS` (gleiches
    # Muster wie `in_size`/`pc`): seit dem Kontraktwechsel 406 -> 414 (Weg A + R3,
    # 2026-09-18) traegt jeder Alt-Checkpoint einen schmaleren Kopf; die Engine
    # liest die Breite ohnehin aus dem ONNX (`net.rs::policy_width`). Wer eine
    # ANDERE Breite will (z.B. die Warmstart-Polsterung in train.py), uebergibt
    # `num_actions` explizit.
    if num_actions is None:
        num_actions = policy_width_from_state(state)
    in_size = input_size if input_size is not None else state["flat_branch.0.weight"].shape[1]
    ph = state["policy_head.0.bias"].shape[0] if "policy_head.2.weight" in state else 0
    kw = checkpoint_model_kwargs(state)
    # g3-b09: parametrischer Hauptkopf aus dem Formpuffer; Bestands-Checkpoints: leer.
    kw.update(value_head_param_kwargs_from_state(state))
    if model_overrides:
        kw.update(model_overrides)
    # g2-b35: Tuerme VOR dem Entity-Zweig (ein Tuerme-Checkpoint ist auch ein Entity-Checkpoint).
    if entity_architecture_from_checkpoint(ckpt) == ENTITY_ARCHITECTURE_TOWERS:
        from entity_towers_net import (MosaicEntityTowersNet, towers_model_kwargs_from_state,
                                       towers_value_head_hidden_from_state,
                                       towers_value_width_from_checkpoint)
        # g2-b45/g2-b51 (par.5c/par.5e): eigener Rumpf-Block bzw. parametrischer Wertkopf aus den
        # Gewichten; fuer Bestands-Checkpoints leer (gleicher Aufruf wie vorher).
        for _k, _v in towers_model_kwargs_from_state(state).items():
            kw.setdefault(_k, _v)
        # par.5b: Breite der Wert-Fusion aus dem Checkpoint (Gewichte gegen Feld), nicht geraten.
        kw.setdefault("value_width", towers_value_width_from_checkpoint(ckpt))
        # g2-b11: versteckte Breite des Wert-Hauptkopfs aus den Gewichten (Bestand 64 = value_hidden,
        # dann baut der Konstruktor nichts neu).
        kw.setdefault("value_head_hidden", towers_value_head_hidden_from_state(state))
        model = MosaicEntityTowersNet(input_size=in_size, num_actions=num_actions, hidden_size=hs,
                                      policy_hidden=ph, **kw, **entity_hparams_from_state(state))
        model.load_state_dict(state, strict=False)
        return model, encoder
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
    return int(model.flat_branch[0].in_features), int(pc)


# Blockgrenzen der Flach-Breiten JENSEITS der Basis 888, die der Python-Encoder
# baut: E4 (supply_demand_features) und Chip-Gedaechtnis (chip_memory_features,
# Ast C par.4m), in der Reihenfolge der Engine. Ein Vorderschnitt ist nur an
# einer dieser Grenzen ein gueltiger Vektor eines anderen Modells.
_FLAT_BLOCK_BOUNDARIES = {
    888: (888,),
    936: (888, 936),
    CHIP_MEMORY_PY_WIDTHS[0]: (888, CHIP_MEMORY_PY_WIDTHS[0]),
    CHIP_MEMORY_PY_WIDTHS[1]: (888, 936, CHIP_MEMORY_PY_WIDTHS[1]),
}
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
    einer Blockgrenze der gelieferten Breite (936 aus 966: Basis + E4, richtig).
    Abgelehnt, Beispiel: ein 918er-Netz aus 966 bekaeme Basis + 30 E4-Werte statt
    des Chip-Blocks -- still falsch, darum harter Fehler.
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
            f"schnitte einen Anhang-Block (E4 / Chip-Gedaechtnis / Rundenabrechnung) an oder "
            f"lieferte den falschen Block. Knoepfe MOSAIC_SUPPLY_DEMAND_FEATURES / "
            f"MOSAIC_CHIP_MEMORY_FEATURES / MOSAIC_MARGIN_NOW_BOOKED passend zum Modell setzen."
        )


def crop_features_to_model(model, encoder: str, flats, planes=None):
    """Kuerzt einen HEUTE gebauten Merkmals-/Planes-Batch auf die Breite, die
    `model` deklariert -- und fuellt NIE auf.

    Genau das tut der Spielpfad: `engine/src/net.rs:425` schneidet den
    Flachvektor auf die Modellbreite, `net.rs:989` die Planes je Kanal. Erlaubt
    ist es, weil der Vektor ADDITIV waechst -- Abschnitt 15 haengt hinter Index
    743, Abschnitt 16 hinter 754 (`engine/src/features.rs:2273` / `:2308`,
    Python-Zwilling `state_to_tensor_python` Abschnitte 15/16). Ein Alt-Modell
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
