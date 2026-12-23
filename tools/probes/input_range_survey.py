# -*- coding: utf-8 -*-
"""Wertebereich JEDES Netzeingangs: Flachvektor-Spalten und Ebenen-Kanaele.

Zweck
-----
Zeigen, welche Eingaenge schlecht skaliert sind. Anlass: die Punktestaende gehen
als score/100 ins Netz, die Buchungs-Eingaenge (margin_booked.rs) liegen typisch
bei -0,02, die meisten anderen Spalten bei 0,1 bis 1. Die erste Schicht des
Flachzweigs ist Linear -> BatchNorm1d -> ReLU (`engine/py/neural_net.py`,
`Mosaic2DNet.flat_branch`; `MosaicEntityNet` erbt ihn). Eine Spalte mit viel
kleinerer oder groesserer Skala wird darum langsamer bzw. dominanter gelernt.
Die Ebenen gehen ungeteilt als `uint8 -> float` ins Netz (train.py,
`unpack_planes_batch` dann `.float()`), die Kanaele 77/78 also mit Rohwerten
1..6 bzw. 0..3.

Grundmenge
----------
Reproduzierbare Zufallsstichprobe von Zeilen (Zustaenden) aus EINEM HDF5-
Trainings-Cache (Monolith, `corpus_dataset.py`), ohne Zuruecklegen, `--rows`
Zeilen (Default 200000; hat der Cache weniger, alle), gezogen mit `--seed`.
Flachvektor: Datensatz `states` [N, Breite]; Ebenen: `planes_packed`
[N, 419] (bitgepackt) oder `planes` [N, 79, 6, 6]. Je Ebenen-Kanal zaehlen
alle 36 Zellen jeder Stichprobenzeile (n = Zeilen x 36).

Einheit
-------
Rohwert des Netzeingangs NACH der Normierung, so wie er im Cache steht und so
ins Netz geht (Flachvektor im Cache meist float16, siehe `MOSAIC_CACHE_F32`;
gerechnet wird in float64). Keine weitere Umrechnung.

Die Spaltenzuordnung (`flat_column_map`) ist durch LESEN des Encoders
hergeleitet (Fundstellen an jedem Abschnitt), nicht aus dem Cache erraten.

Aufruf
------
  python -X utf8 -u tools/probes/input_range_survey.py \\
      --cache data/.cache_<schluessel>.h5 \\
      --out evaluations/artifacts/input_range_survey_g1.json

Ein relativer `--cache`-Pfad wird erst gegen das Arbeitsverzeichnis, dann
gegen die Projektwurzel, dann gegen `config.DATA_DIR` aufgeloest.
"""
from __future__ import annotations

import argparse
import json
import math
import sys
import time
from collections import Counter
from pathlib import Path

import numpy as np

_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "tools"))
sys.path.insert(0, str(_ROOT / "engine" / "py"))

# ── Schwellen der Kennzeichnung: SETZUNGEN, nicht gemessen ─────────────────────
# Sie entscheiden nur, welche Spalte ein Flag bekommt; die Rohgroessen stehen
# unabhaengig davon im Artefakt.
SMALL_SPREAD = 0.1        # "klein": p99 - p1 < 0,1 (nur nicht-binaere, nicht-konstante Spalten)
LARGE_ABS_MAX = 3.0       # "gross": max |Wert| > 3 ...
LARGE_STD = 1.5           # ... oder Std > 1,5
ROUND_STD_RATIO = 5.0     # "rundenschwankend": groesste / kleinste Std je Runde > 5
MIN_ROUND_ROWS = 1000     # Runden mit weniger Stichprobenzeilen zaehlen fuer die Rundenschwankung nicht
TOP_N_CONSOLE = 15        # je Richtung in der Konsolen-Tabelle (2 x 15 = 30 Zeilen)
COLUMN_BLOCK = 64         # Flachspalten je Rechenblock (Speicher: Zeilen x 64 x 8 Byte)
QUANTILES = (0.01, 0.5, 0.99)

# ── Bauform des Flachvektors (alle Breiten aus dem Code gelesen) ───────────────
BASE_WIDTH = 888            # features.rs:18 INPUT_SIZE
SUPPLY_DEMAND_VALUES = 48   # supply_demand.rs:100 (2 x 6 x 4), Offset 888 (supply_demand.rs:110)
CHIP_MEMORY_VALUES = 30     # chip_memory.rs:83 (2 x 15 Chip-Arten)
PENDING_STAGE_VALUES = 299  # pending_stage.rs (Test gegen engine/py/pending_stage_features.py)
MARGIN_BOOKED_VALUES = 2    # margin_booked.rs:116
# Reihenfolge der Anhaenge: Basis, E4, Chip-Gedaechtnis, Buchung
# (neural_net.py:162-168 state_to_tensor_rust; chip_memory.rs:48, margin_booked.rs:87).

# ── Bauform der Ebenen (aus dem Code gelesen) ──────────────────────────────────
NUM_PLANES_CHANNELS = 79           # features.rs:1697, neural_net.py:819
NUM_BINARY_PLANES_CHANNELS = 77    # neural_net.py:835
PLANES_BINARY_BITS = NUM_BINARY_PLANES_CHANNELS * 36            # neural_net.py:1624
PLANES_PACKED_BINARY_BYTES = (PLANES_BINARY_BITS + 7) // 8      # neural_net.py:1625
PLANES_RAW_VALUE_BYTES = (NUM_PLANES_CHANNELS - NUM_BINARY_PLANES_CHANNELS) * 36  # neural_net.py:1626
PLANES_PACKED_ROW_BYTES = PLANES_PACKED_BINARY_BYTES + PLANES_RAW_VALUE_BYTES     # neural_net.py:1627

COLORS = ("blau", "gelb", "rot", "schwarz", "tuerkis")  # TileColor::NORMAL, tile.rs:17-23
SCORE_NORM = (18.0, 42.0, 20.0, 12.0, 20.0, 22.0, 12.0, 24.0)  # features.rs:26
PLAYERS = ("ego", "gegner")  # Spieler am Zug zuerst (features.rs:1400)


def _fmt_norm(x: float) -> str:
    return f"/{x:g}"


def _base_columns() -> list[tuple[str, str, str]]:
    """Die 888 Spalten des Basisvertrags als (Abschnitt, Kurzname, Normierung).

    Quelle: `features.rs::state_to_features_direct` (features.rs:1295-1666),
    Abschnitte 15-18 ueber die push_*-Funktionen (features.rs:149, 383, 613, 702).
    """
    cols: list[tuple[str, str, str]] = []

    def add(section: str, name: str, norm: str) -> None:
        cols.append((section, name, norm))

    def mark(expected: int, what: str) -> None:
        assert len(cols) == expected, f"Spaltenzuordnung: nach {what} {len(cols)} statt {expected}"

    # 1. Globale Infos, features.rs:1298-1348
    s = "01 Globale Infos"
    add(s, "round", "/6")
    add(s, "phase", "phase_id/3 (0 drafting/start/scoring, 1 tiling, 2 end, 3 final)")
    add(s, "bag_count", "/65")
    for c in COLORS:
        add(s, f"supply_bag_tower_{c}", "/13")
    for t in range(18):
        add(s, f"dome_pool_mask_{t}", "0/1")
    add(s, "dome_wild_remaining_frac", "Anteil wild/gesamt (0,5 bei leerem Stapel)")
    mark(27, "Abschnitt 1")

    # 2. Wertungsplatten one-hot, features.rs:1350-1353
    s = "02 Wertungsplatten"
    for i in range(8):
        add(s, f"scoring_tile_{i}", "0/1")

    # 3. Kleine Manufakturen (4, state.rs:16), features.rs:1355-1382
    s = "03 Kleine Manufakturen"
    for k in range(4):
        for c in COLORS:
            add(s, f"f{k}_sun_{c}", "/5")
        add(s, f"f{k}_has_chip", "0/1")
        add(s, f"f{k}_chip_revealed", "0/1")
        for c in COLORS:
            add(s, f"f{k}_chip_color_{c}", "0/1")

    # 4. Grosse Manufaktur, features.rs:1384-1394
    s = "04 Grosse Manufaktur"
    for c in COLORS:
        add(s, f"lf_sun_{c}", "/10")
    mark(88, "Abschnitt 4 (config.FLAT_EGO_SCORE_INDEX = 88)")

    # 5. Spielerblock 52 je Spieler, features.rs:1403-1441
    s = "05 Spielerblock"
    for p in PLAYERS:
        add(s, f"{p}_score", "/100")
        add(s, f"{p}_estimated_round_points", "/100 (Rundenloeser minus Stand)")
        add(s, f"{p}_first_player_marker", "0/1")
        for r in range(6):
            add(s, f"{p}_row{r}_fill", "Fliesen/Kapazitaet")
            for c in COLORS:
                add(s, f"{p}_row{r}_color_{c}", "one-hot")
        add(s, f"{p}_floor_count", "/4")
        add(s, f"{p}_tokens_used", "/2")
        add(s, f"{p}_chips_used_this_round", "/2")
        for c in COLORS:
            add(s, f"{p}_chip_color_count_{c}", "/4")
        for r in range(1, 6):
            add(s, f"{p}_chippable_row{r}", "0/1")
    mark(192, "Abschnitt 5")

    # 6. Kuppelzustand 9 Slots x 17 je Spieler, features.rs:1443-1470
    s = "06 Kuppelzustand"
    for p in PLAYERS:
        for sr in range(3):
            for sc in range(3):
                add(s, f"{p}_slot{sr}{sc}_exists", "0/1")
                for si in range(4):
                    pre = f"{p}_slot{sr}{sc}_sp{si}"
                    add(s, f"{pre}_filled", "filled_id/6 (0 leer, 1..5 Farbe, 6 special)")
                    add(s, f"{pre}_required_color", "color_id/5 (0 keine, 1..5)")
                    add(s, f"{pre}_type", "0 normal / 0,5 wild / 1 special")
                    add(s, f"{pre}_locked", "0/1")
    mark(498, "Abschnitt 6")

    # 6b. Endwertungs-Features 37 je Spieler, features.rs:1472-1498 (Felder scoring.rs:848-861)
    s = "06b Endwertung"
    for p in PLAYERS:
        for i in range(8):
            add(s, f"{p}_tile_points_{i}", _fmt_norm(SCORE_NORM[i]))
        for i in range(6):
            add(s, f"{p}_row_fill_{i}", "/6")
        for i in range(6):
            add(s, f"{p}_col_fill_{i}", "/6")
        for i in range(2):
            add(s, f"{p}_diag_fill_{i}", "/6")
        for i in range(6):
            add(s, f"{p}_row_colors_{i}", "/5")
        add(s, f"{p}_border_fill", "/20")
        for i in range(4):
            add(s, f"{p}_corner_fill_{i}", "/4")
        add(s, f"{p}_wild_filled", "/8")
        add(s, f"{p}_wild_total", "/8")
        add(s, f"{p}_special_empty", "/8")
        add(s, f"{p}_special_total", "/8")
    mark(572, "Abschnitt 6b")

    # 6c. Linien-Geometrie 23 je Spieler, features.rs:1500-1516 (Felder scoring.rs:949-958)
    s = "06c Linien-Geometrie"
    for p in PLAYERS:
        for ln in range(2, 7):
            add(s, f"{p}_h_runs_len{ln}", "/6")
        for ln in range(2, 7):
            add(s, f"{p}_v_runs_len{ln}", "/6")
        add(s, f"{p}_cluster_sq", "/150")
        for i in range(6):
            add(s, f"{p}_row_potential_{i}", "/12")
        for i in range(6):
            add(s, f"{p}_col_potential_{i}", "/12")
    mark(618, "Abschnitt 6c")

    # 7. Mondseite kleine Fabriken 4 x 15, features.rs:1519-1536 (Position 0 = oben)
    s = "07 Mondseite"
    for k in range(4):
        for pos in range(3):
            for c in COLORS:
                add(s, f"f{k}_moon_pos{pos}_{c}", "one-hot")

    # 8. Mond-Pool grosse Fabrik, features.rs:1538-1548
    s = "08 Mond-Pool"
    for c in COLORS:
        add(s, f"lf_moon_pool_{c}", "/10")

    # 9. Kuppel-Auslage 3 x 4 x 2, features.rs:1550-1567
    s = "09 Kuppel-Auslage"
    for slot in range(3):
        for si in range(4):
            add(s, f"disp{slot}_sp{si}_filled", "0/1")
            add(s, f"disp{slot}_sp{si}_required_color", "color_id/5")

    # 10. Kuppel-Stapel, features.rs:1569-1570
    add("10 Kuppel-Stapel", "dome_pool_len", "/20")

    # 11. Erreichbare Spaltenfuellung, features.rs:1572-1584
    for c in range(6):
        add("11 Erreichbare Spaltenfuellung", f"col_f_max_{c}", "/6")
    mark(714, "Abschnitt 11 (features.rs:19)")

    # 12. Plattentyp-Sicht, features.rs:1586-1609
    s = "12 Plattentyp-Sicht"
    add(s, "stack_top_is_special", "0/1")
    add(s, "stack_top_is_wild", "0/1")
    for slot in range(3):
        add(s, f"disp{slot}_has_special", "0/1")
        add(s, f"disp{slot}_has_wild", "0/1")

    # 13. Strafleisten-Farben, features.rs:1611-1630
    s = "13 Strafleisten-Farben"
    for p in PLAYERS:
        for c in COLORS:
            add(s, f"{p}_floor_{c}", "/4")

    # 14. Phantom-Anteil je Musterreihe, features.rs:1631-1643
    s = "14 Phantom-Anteile"
    for p in PLAYERS:
        for r in range(6):
            add(s, f"{p}_row{r}_phantom_frac", "Phantome/Kapazitaet")
    mark(744, "Abschnitt 14 (features.rs:19)")

    # 15. Kuppelstapel-Wissen, features.rs:132-162
    s = "15 Kuppelstapel-Wissen"
    add(s, "unknown_prefix_len", "/18")
    add(s, "own_blocks_len", "/18")
    add(s, "own_blocks_special", "/9")
    add(s, "own_blocks_wild", "/9")
    for i in range(4):
        add(s, f"own_top_block_type_pos{i}", "+1 special / -1 wild / 0 fehlt")
    add(s, "foreign_blocks_len", "/18")
    add(s, "foreign_blocks_special", "/9")
    add(s, "foreign_blocks_wild", "/9")
    mark(755, "Abschnitt 15")

    # 16. Sicht-Anbau, features.rs:370-406
    s = "16 Sicht-Anbau"
    add(s, "draw_series_len", "/18")
    add(s, "draw_series_wild", "/18")
    add(s, "draw_series_special", "/18")
    for ph in ("start_placement", "drafting", "tiling", "scoring", "end", "final"):
        add(s, f"phase_{ph}", "one-hot")
    for c in COLORS:
        add(s, f"tower_{c}", "/13")
    for p in PLAYERS:
        add(s, f"{p}_bonus_chips_held", "/10")
    for t in range(18):
        add(s, f"known_design_{t}", "0/1")
    add(s, "first_own_block_depth", "/18")
    add(s, "own_block_count", "/6")
    for p in PLAYERS:
        add(s, f"{p}_tiled_max_row", "(x+1)/6")
    add(s, "current_is_first_next_round", "0/1")
    mark(794, "Abschnitt 16")

    # 17. Tiling-Projektion, features.rs:607-622; Zellreihenfolge tiling_solver.rs:656
    s = "17 Tiling-Projektion"
    for p in PLAYERS:
        for sr in range(3):
            for sc in range(3):
                for si in range(4):
                    add(s, f"{p}_newly_filled_s{sr}{sc}_sp{si}", "0/1")
        for sr in range(3):
            for sc in range(3):
                add(s, f"{p}_newly_completed_s{sr}{sc}", "0/1")
    mark(884, "Abschnitt 17")

    # 18. Geordnete eigene Designs, features.rs:685-709
    for i in range(4):
        add("18 Geordnete eigene Designs", f"own_top_block_design_pos{i}", "tile_id/17 (0 auch fuer 'fehlt')")
    mark(BASE_WIDTH, "Abschnitt 18")
    return cols


def _supply_demand_columns() -> list[tuple[str, str, str]]:
    """E4, supply_demand.rs:235-262: je Spieler Block A, B, C, D zu je 6 Reihen."""
    cols = []
    s = "E4 Angebot-Bedarf"
    for p in PLAYERS:
        for r in range(6):
            cols.append((s, f"{p}_row{r}_max_no_overflow", "/Kapazitaet der Reihe"))
        for r in range(6):
            cols.append((s, f"{p}_row{r}_fill_exact", "0/1"))
        for r in range(6):
            cols.append((s, f"{p}_row{r}_fill_possible", "0/1"))
        for r in range(6):
            cols.append((s, f"{p}_row{r}_min_overflow", "min(x,4)/4"))
    assert len(cols) == SUPPLY_DEMAND_VALUES
    return cols


def _chip_kind_names() -> list[str]:
    """Chip-Arten 0..14, features.rs:2293-2320: 5 Einzelfarben, dann die Paare
    (a, b), a < b, lexikographisch."""
    names = list(COLORS)
    for a in range(5):
        for b in range(a + 1, 5):
            names.append(f"{COLORS[a]}+{COLORS[b]}")
    assert len(names) == 15
    return names


def _chip_memory_columns() -> list[tuple[str, str, str]]:
    """Ast C, chip_memory.rs:6-18: 15 verdeckte, dann 15 ausgegebene Chip-Arten."""
    norm = "/Zahl der Art im vollen Vorrat (Art ausserhalb des Vorrats immer 0)"
    kinds = _chip_kind_names()
    cols = [("C Chip-Gedaechtnis", f"hidden_chip_{k}", norm) for k in kinds]
    cols += [("C Chip-Gedaechtnis", f"spent_chip_{k}", norm) for k in kinds]
    assert len(cols) == CHIP_MEMORY_VALUES
    return cols


def _margin_booked_columns() -> list[tuple[str, str, str]]:
    """par.6c, margin_booked.rs:87-89: [d_ego/100, d_opp/100], Werte in [-0,12, 0]."""
    return [("B Buchung", "ego_booked_deduction", "/100"),
            ("B Buchung", "gegner_booked_deduction", "/100")]


def _pending_stage_columns() -> list[tuple[str, str, str]]:
    """g4, pending_stage.rs Modulkopf "Layout": 299 Werte, ausserhalb einer offenen Stufe alle 0."""
    s = "Z Zwischenstufe"
    cells = [f"sp{c}_{k}" for c in range(4) for k in (*COLORS, "wild", "spezial")]
    cols = [(s, f"flag_{n}", "0/1") for n in ("stapelwahl", "rotation_auslage", "rotation_stapel", "rueckgabe", "mond")]
    cols += [(s, f"platte_{c}", "0/1") for c in cells]
    cols += [(s, f"slot{r}{c}", "0/1") for r in range(3) for c in range(3)]
    cols += [(s, f"rest{k}_{c}", "0/1") for k in range(3) for c in cells]
    cols += [(s, "rest_laenge", "/18")]
    cols += [(s, f"mond_fabrik{f}", "0/1") for f in range(1, 5)]
    cols += [(s, f"mond_rest_{c}", "/4") for c in COLORS]
    cols += [(s, f"mond_gewaehlt{k}_{c}", "0/1") for k in range(3) for c in COLORS]
    cols += [(s, f"gezogen{k}_{c}", "0/1") for k in range(4) for c in cells]
    cols += [(s, f"gezogen_maske{t}", "0/1") for t in range(18)]
    cols += [(s, f"bekannt_gezogen_maske{t}", "0/1") for t in range(18)]
    assert len(cols) == PENDING_STAGE_VALUES, len(cols)
    return cols


def solver_free_column_map(width: int) -> tuple[list[tuple[str, str, str]], list[str]]:
    """Breite OHNE die 92 Loeser-Werte: Spalten der Bestandsbreite, dann dieselben Stellen gestrichen wie der Encoder
    (`neural_net.drop_solver_values`). Ohne das hiesse jede Spalte hinter der ersten gestrichenen falsch."""
    from neural_net import SOLVER_INPUT_VALUES, drop_solver_values
    cols, notes = flat_column_map(width + SOLVER_INPUT_VALUES)
    return drop_solver_values(cols), notes + [f"Breite {width} ohne Loeser-Werte, Spaltennamen aus {width + SOLVER_INPUT_VALUES}"]


def flat_column_map(width: int) -> tuple[list[tuple[str, str, str]], list[str]]:
    """Spaltenliste [(Abschnitt, Kurzname, Normierung)] fuer eine Flach-Breite.

    Unterstuetzt: 888 + {0, 48 (E4)} + {0, 299 (Zwischenstufe)} + {0, 30 (Chip)} + {0, 2 (Buchung)}, dazu dieselben
    Breiten ohne die 92 Loeser-Werte (`solver_free_column_map`; g3-b31 828, g4 1127). Jede andere Breite bekommt den
    Basisvertrag und dahinter "unklar"-Spalten, statt zu raten. Zweiter Rueckgabewert: Hinweise dazu.
    """
    from neural_net import is_solver_free_width
    if is_solver_free_width(width):
        return solver_free_column_map(width)
    cols = _base_columns()
    notes: list[str] = []
    extra = width - BASE_WIDTH
    combo = None
    for e4 in (0, 1):
        for pending in (0, 1):
            for chip in (0, 1):
                for booked in (0, 1):
                    if (e4 * SUPPLY_DEMAND_VALUES + pending * PENDING_STAGE_VALUES + chip * CHIP_MEMORY_VALUES
                            + booked * MARGIN_BOOKED_VALUES) == extra:
                        combo = (e4, pending, chip, booked)
    if combo is None:
        if width < BASE_WIDTH:
            raise ValueError(f"Breite {width} < Basisvertrag {BASE_WIDTH}: nicht zuordenbar")
        notes.append(f"Breite {width} ist keine bekannte Kombination; Spalten ab {BASE_WIDTH} als 'unklar'")
        cols += [("?? unklar", f"col_{i}", "unklar") for i in range(BASE_WIDTH, width)]
    else:
        e4, pending, chip, booked = combo
        if e4:
            cols += _supply_demand_columns()
        if pending:
            cols += _pending_stage_columns()
        if chip:
            cols += _chip_memory_columns()
        if booked:
            cols += _margin_booked_columns()
    assert len(cols) == width, f"Spaltenzuordnung {len(cols)} != Breite {width}"
    # Kreuzpruefung gegen config.py:166-167/184 (dieselben Stellen liest der Margin-Kopf).
    assert cols[0][1] == "round"
    assert cols[88][1] == "ego_score" and cols[88 + 52][1] == "gegner_score"
    return cols, notes


def plane_channel_map() -> list[tuple[str, str, str]]:
    """79 Kanaele, features.rs:1680-1690 (Aufteilung) und 1769-1797 (Bretter)."""
    cols: list[tuple[str, str, str]] = []
    for p in PLAYERS:
        s = f"Brett {p}"
        cols.append((s, f"{p}_slot_exists", "0/1"))
        for c in COLORS:
            cols.append((s, f"{p}_placed_{c}", "0/1"))
        cols.append((s, f"{p}_placed_special", "0/1"))
        for c in COLORS:
            cols.append((s, f"{p}_required_{c}", "0/1"))
        for t in ("normal", "wild", "special"):
            cols.append((s, f"{p}_type_{t}", "0/1"))
        cols.append((s, f"{p}_locked", "0/1"))
    s = "Geometrie roh"
    cols += [(s, f"row_mask_{i}", "0/1") for i in range(6)]
    cols += [(s, f"col_mask_{i}", "0/1") for i in range(6)]
    cols += [(s, "diag_main", "0/1"), (s, "diag_anti", "0/1"), (s, "border", "0/1")]
    cols += [(s, f"corner_{i}", "0/1") for i in range(4)]
    s = "Geometrie gegatet"
    cols += [(s, f"row_at_tile0_{i}", "0/1") for i in range(6)]
    cols += [(s, f"row_at_tile7_{i}", "0/1") for i in range(6)]
    cols += [(s, f"col_at_tile1_{i}", "0/1") for i in range(6)]
    cols += [(s, f"diag_at_tile2_{i}", "0/1") for i in range(2)]
    cols += [(s, "border_at_tile4", "0/1")]
    cols += [(s, f"corner_at_tile5_{i}", "0/1") for i in range(4)]
    cols.append(("Erreichbarkeit", "cell_reachable", "0/1"))
    cols.append(("Spezialfeld", "special_yield", "roh 0 und 1..6, ungeteilt"))
    cols.append(("Spezialfeld", "special_unlock_distance", "roh 0..3, ungeteilt"))
    assert len(cols) == NUM_PLANES_CHANNELS
    assert cols[76][1] == "cell_reachable"  # features.rs:1702 REACHABILITY_CHANNEL
    return cols


# ── Statistik ──────────────────────────────────────────────────────────────────

def _quantiles(x: np.ndarray) -> np.ndarray:
    """Quantile entlang Achse 0, Methode 'inverted_cdf' (ein tatsaechlich
    vorkommender Wert, gleiche Konvention wie die Histogramm-Quantile der Ebenen)."""
    try:
        return np.quantile(x, QUANTILES, axis=0, method="inverted_cdf")
    except TypeError:  # aelteres NumPy ohne `method`
        return np.quantile(x, QUANTILES, axis=0, interpolation="lower")


def _finite(v) -> float | None:
    v = float(v)
    return None if math.isnan(v) or math.isinf(v) else v


def _flags(mn: float, mx: float, std: float, p1: float, p99: float, binary: bool) -> list[str]:
    out = []
    if std == 0.0:
        out.append("konstant")
    if binary:
        out.append("binaer")
    if (not binary) and std > 0.0 and (p99 - p1) < SMALL_SPREAD:
        out.append("klein")
    if max(abs(mn), abs(mx)) > LARGE_ABS_MAX or std > LARGE_STD:
        out.append("gross")
    return out


def flat_stats(sample: np.ndarray, rounds: np.ndarray | None,
               cols: list[tuple[str, str, str]]) -> list[dict]:
    n, width = sample.shape
    round_values = []
    if rounds is not None:
        cnt = Counter(int(r) for r in rounds)
        round_values = sorted(r for r, c in cnt.items() if c >= MIN_ROUND_ROWS)
    out: list[dict] = []
    for j0 in range(0, width, COLUMN_BLOCK):
        j1 = min(width, j0 + COLUMN_BLOCK)
        x = sample[:, j0:j1].astype(np.float64)
        mn, mx = x.min(axis=0), x.max(axis=0)
        mean, std = x.mean(axis=0), x.std(axis=0)
        q = _quantiles(x)
        nz = (x != 0).mean(axis=0)
        neg = (x < 0).mean(axis=0)
        binary = np.all((x == 0) | (x == 1), axis=0)
        per_round = {}
        for r in round_values:
            m = rounds == r
            per_round[r] = x[m].std(axis=0)
        for k in range(j1 - j0):
            j = j0 + k
            sec, name, norm = cols[j]
            p1, p50, p99 = float(q[0, k]), float(q[1, k]), float(q[2, k])
            rec = {
                "index": j, "abschnitt": sec, "name": name, "normierung": norm, "n": int(n),
                "min": _finite(mn[k]), "max": _finite(mx[k]), "mittel": _finite(mean[k]),
                "std": _finite(std[k]), "p1": _finite(p1), "p50": _finite(p50), "p99": _finite(p99),
                "spannweite_p1_p99": _finite(p99 - p1),
                "anteil_ungleich_null": _finite(nz[k]), "anteil_negativ": _finite(neg[k]),
            }
            flags = _flags(float(mn[k]), float(mx[k]), float(std[k]), p1, p99, bool(binary[k]))
            if per_round:
                stds = {str(r): _finite(v[k]) for r, v in per_round.items()}
                rec["std_je_runde"] = stds
                pos = [v for v in stds.values() if v is not None and v > 0]
                ratio = (max(pos) / min(pos)) if len(pos) >= 2 else None
                rec["std_verhaeltnis_runden"] = _finite(ratio) if ratio is not None else None
                if ratio is not None and ratio > ROUND_STD_RATIO:
                    flags.append("rundenschwankend")
            rec["flags"] = flags
            out.append(rec)
    return out


def plane_stats(hist: np.ndarray, cols: list[tuple[str, str, str]]) -> list[dict]:
    """Je Kanal aus dem Werte-Histogramm (uint8, 256 Klassen): exakt, ohne Stichprobenspeicher."""
    values = np.arange(256, dtype=np.float64)
    out = []
    for ch in range(hist.shape[0]):
        h = hist[ch].astype(np.float64)
        n = h.sum()
        sec, name, norm = cols[ch]
        if n == 0:
            out.append({"index": ch, "abschnitt": sec, "name": name, "normierung": norm, "n": 0, "flags": []})
            continue
        present = np.nonzero(h)[0]
        mn, mx = float(present[0]), float(present[-1])
        mean = float((h * values).sum() / n)
        std = float(math.sqrt(max(0.0, (h * (values - mean) ** 2).sum() / n)))
        cum = np.cumsum(h)
        qs = [float(np.searchsorted(cum, q * n, side="left")) for q in QUANTILES]
        p1, p50, p99 = qs
        binary = bool(set(present.tolist()) <= {0, 1})
        rec = {
            "index": ch, "abschnitt": sec, "name": name, "normierung": norm, "n": int(n),
            "min": mn, "max": mx, "mittel": mean, "std": std, "p1": p1, "p50": p50, "p99": p99,
            "spannweite_p1_p99": p99 - p1,
            "anteil_ungleich_null": float(1.0 - h[0] / n), "anteil_negativ": 0.0,
            "werte_histogramm": {str(int(v)): int(h[v]) for v in present},
        }
        rec["flags"] = _flags(mn, mx, std, p1, p99, binary)
        out.append(rec)
    return out


def section_summary(recs: list[dict]) -> dict:
    by: dict[str, list[dict]] = {}
    for r in recs:
        by.setdefault(r["abschnitt"], []).append(r)
    out: dict[str, dict] = {}
    for sec, rs in by.items():
        rs = [r for r in rs if r.get("n")]
        if not rs:
            continue
        stds = [r["std"] for r in rs if r["std"] is not None]
        spans = [r["spannweite_p1_p99"] for r in rs if r["spannweite_p1_p99"] is not None]
        flags = Counter(f for r in rs for f in r["flags"])
        out[sec] = {
            "n_spalten": len(rs),
            "median_std": float(np.median(stds)) if stds else None,
            "min_std": min(stds) if stds else None, "max_std": max(stds) if stds else None,
            "min_spannweite_p1_p99": min(spans) if spans else None,
            "max_spannweite_p1_p99": max(spans) if spans else None,
            "min_wert": min(r["min"] for r in rs), "max_wert": max(r["max"] for r in rs),
            "flags": dict(flags),
        }
    return out


def notable(recs: list[dict], top_n: int) -> tuple[list[dict], list[dict]]:
    """Kleinste und groesste Spannweite p99-p1 unter den nicht-konstanten,
    nicht-binaeren Spalten (binaere haben per Bau 0 oder 1)."""
    cand = [r for r in recs if r.get("n") and "konstant" not in r["flags"] and "binaer" not in r["flags"]]
    by_small = sorted(cand, key=lambda r: (r["spannweite_p1_p99"], r["std"]))[:top_n]
    by_large = sorted(cand, key=lambda r: (-r["spannweite_p1_p99"], -r["std"]))[:top_n]
    keep = ("index", "abschnitt", "name", "normierung", "min", "max", "std", "p1", "p99",
            "spannweite_p1_p99", "anteil_ungleich_null", "flags")
    return ([{k: r[k] for k in keep} for r in by_small], [{k: r[k] for k in keep} for r in by_large])


# ── Daten lesen ────────────────────────────────────────────────────────────────

def resolve_cache(path_str: str) -> Path:
    p = Path(path_str)
    if p.is_absolute() and p.exists():
        return p
    for base in (Path.cwd(), _ROOT):
        if (base / p).exists():
            return (base / p).resolve()
    import config  # nur hier: config.py importiert nur os/sys/pathlib
    q = Path(config.DATA_DIR) / p
    if q.exists():
        return q.resolve()
    q = Path(config.DATA_DIR) / p.name
    if q.exists():
        return q.resolve()
    raise FileNotFoundError(f"Cache nicht gefunden: {path_str}")


def display_path(p: Path) -> str:
    """Pfad fuers Artefakt ohne Rechnerstruktur: relativ zur Projektwurzel, sonst nur der Name."""
    try:
        return p.resolve().relative_to(_ROOT).as_posix()
    except ValueError:
        return p.name


def unpack_planes(packed: np.ndarray) -> np.ndarray:
    """[k, 419] uint8 -> [k, 79, 36] uint8; Umkehr von corpus_dataset.py::_pack_planes,
    gleiche Rechnung wie neural_net.py::unpack_planes_batch (1630-1649), ohne torch."""
    bits = np.unpackbits(packed[:, :PLANES_PACKED_BINARY_BYTES], axis=-1, count=PLANES_BINARY_BITS)
    flat = np.concatenate([bits, packed[:, PLANES_PACKED_BINARY_BYTES:]], axis=-1)
    return flat.reshape(len(packed), NUM_PLANES_CHANNELS, 36)


def read_sample(hf, idx: np.ndarray, chunk_rows: int):
    """Liest die Stichprobenzeilen `idx` (sortiert) scheibenweise.

    Rueckgabe: (Flach-Stichprobe im Cache-Datentyp, Runden oder None,
    Ebenen-Histogramm [79, 256] oder None, Ebenen-Datensatzname oder None)."""
    states = hf["states"]
    n_total, width = states.shape
    sample = np.empty((len(idx), width), dtype=states.dtype)
    rounds_ds = hf["rounds"] if "rounds" in hf else None
    rounds = np.empty(len(idx), dtype=np.int16) if rounds_ds is not None else None
    if "planes_packed" in hf:
        planes_key = "planes_packed"
        pds = hf[planes_key]
        assert pds.shape[1:] == (PLANES_PACKED_ROW_BYTES,), (
            f"planes_packed hat Zeilenbreite {pds.shape[1:]}, erwartet {PLANES_PACKED_ROW_BYTES} "
            "(Grenzkonstanten neural_net.py:1624-1627 haben sich bewegt?)")
        orig = tuple(int(v) for v in pds.attrs.get("orig_shape", (NUM_PLANES_CHANNELS, 6, 6)))
        assert orig == (NUM_PLANES_CHANNELS, 6, 6), f"planes orig_shape {orig}"
    elif "planes" in hf:
        planes_key = "planes"
        pds = hf[planes_key]
        assert pds.shape[1:] == (NUM_PLANES_CHANNELS, 6, 6), f"planes-Form {pds.shape}"
    else:
        planes_key, pds = None, None
    hist = np.zeros((NUM_PLANES_CHANNELS, 256), dtype=np.int64) if pds is not None else None
    ch_offset = (np.arange(NUM_PLANES_CHANNELS, dtype=np.int64) * 256)[None, :, None]

    pos = 0
    n_slabs = (n_total + chunk_rows - 1) // chunk_rows
    t0 = time.monotonic()
    for s_i, a in enumerate(range(0, n_total, chunk_rows)):
        b = min(n_total, a + chunk_rows)
        lo, hi = np.searchsorted(idx, a, side="left"), np.searchsorted(idx, b, side="left")
        if hi > lo:
            local = idx[lo:hi]
            ra, rb = int(local[0]), int(local[-1]) + 1  # nur der benoetigte Teil der Scheibe
            sel = local - ra
            sample[pos:pos + len(sel)] = states[ra:rb][sel]
            if rounds is not None:
                rounds[pos:pos + len(sel)] = rounds_ds[ra:rb][sel]
            if pds is not None:
                raw = pds[ra:rb][sel]
                pl = unpack_planes(raw) if planes_key == "planes_packed" else raw.reshape(len(sel), NUM_PLANES_CHANNELS, 36)
                codes = pl.astype(np.int64) + ch_offset
                hist += np.bincount(codes.ravel(), minlength=NUM_PLANES_CHANNELS * 256).reshape(NUM_PLANES_CHANNELS, 256)
            pos += len(sel)
        el = time.monotonic() - t0
        print(f"  Scheibe {s_i + 1}/{n_slabs}: Zeilen {a}-{b} von {n_total}, "
              f"Stichprobe {pos}/{len(idx)}, {el:.1f} s", flush=True)
    assert pos == len(idx), f"Stichprobe unvollstaendig: {pos} von {len(idx)}"
    return sample, rounds, hist, planes_key


# ── Konsole ────────────────────────────────────────────────────────────────────

def print_table(title: str, rows: list[dict]) -> None:
    print(f"\n{title}", flush=True)
    print(f"  {'idx':>4}  {'Abschnitt':<28} {'Name':<38} {'p1':>9} {'p99':>9} {'std':>9} {'!=0':>6}  Flags")
    for r in rows:
        print(f"  {r['index']:>4}  {r['abschnitt'][:28]:<28} {r['name'][:38]:<38} "
              f"{r['p1']:>9.4f} {r['p99']:>9.4f} {r['std']:>9.4f} {r['anteil_ungleich_null']:>6.3f}  "
              f"{','.join(r['flags'])}", flush=True)


def main() -> int:
    ap = argparse.ArgumentParser(description="Wertebereich je Netzeingang (Flachvektor und Ebenen) aus einem HDF5-Cache")
    ap.add_argument("--cache", required=True, help="HDF5-Trainings-Cache (Monolith), z.B. data/.cache_<schluessel>.h5")
    ap.add_argument("--out", required=True, help="JSON-Artefakt, z.B. evaluations/artifacts/input_range_survey_g1.json")
    ap.add_argument("--rows", type=int, default=200000, help="Stichprobenzeilen (Default 200000)")
    ap.add_argument("--seed", type=int, default=0, help="Seed der Stichprobe (Default 0)")
    ap.add_argument("--chunk-rows", type=int, default=50000, help="Zeilen je gelesener Scheibe (Speicher)")
    args = ap.parse_args()

    from runtime_block import laufzeit_block  # noqa: E402
    import h5py  # erst hier: nur fuer den Lauf, nicht fuer die Spaltenzuordnung

    t0, c0 = time.monotonic(), time.process_time()
    cache = resolve_cache(args.cache)
    print(f"Cache: {display_path(cache)}", flush=True)
    with h5py.File(cache, "r") as hf:
        n_total, width = hf["states"].shape
        cols, notes = flat_column_map(int(width))
        for n_ in notes:
            print(f"HINWEIS: {n_}", flush=True)
        n_rows = min(args.rows, n_total)
        rng = np.random.default_rng(args.seed)
        idx = np.sort(rng.choice(n_total, size=n_rows, replace=False)).astype(np.int64)
        print(f"Zeilen im Cache {n_total}, Flach-Breite {width}, Stichprobe {n_rows} (Seed {args.seed}), "
              f"states-Datentyp {hf['states'].dtype}", flush=True)
        attrs = {k: str(v) for k, v in hf.attrs.items()}
        states_dtype = str(hf["states"].dtype)
        sample, rounds, hist, planes_key = read_sample(hf, idx, args.chunk_rows)

    print("Rechne Flachspalten ...", flush=True)
    flat = flat_stats(sample, rounds, cols)
    del sample
    planes = None
    if hist is not None:
        print("Rechne Ebenen-Kanaele ...", flush=True)
        planes = plane_stats(hist, plane_channel_map())

    small, large = notable(flat, TOP_N_CONSOLE)
    unclear = [{"index": r["index"], "name": r["name"]} for r in flat if r["normierung"] == "unklar"]
    flag_counts = Counter(f for r in flat for f in r["flags"])

    artifact = {
        "sonde": "tools/probes/input_range_survey.py",
        "cache": display_path(cache),
        "cache_attribute": attrs,
        "grundmenge": {
            "beschreibung": ("Zufallsstichprobe von Zeilen (Zustaenden) ohne Zuruecklegen aus dem Cache; "
                             "Ebenen-Kanaele ueber alle 36 Zellen jeder Stichprobenzeile"),
            "zeilen_im_cache": int(n_total), "zeilen_stichprobe": int(n_rows), "seed": args.seed,
            "flach_datensatz": "states", "flach_datentyp": states_dtype, "flach_breite": int(width),
            "ebenen_datensatz": planes_key,
            "n_je_ebenen_kanal": int(n_rows) * 36 if planes_key else None,
            "runden_datensatz": "rounds" if rounds is not None else None,
        },
        "einheit": ("Rohwert des Netzeingangs nach der Normierung, wie im Cache gespeichert und ans Netz "
                    "gegeben (Flachvektor ggf. float16; Ebenen uint8 -> float ohne Teilung)"),
        "schwellen": {
            "hinweis": "Setzungen, nicht gemessen",
            "klein_spannweite_p1_p99_unter": SMALL_SPREAD, "gross_abs_max_ueber": LARGE_ABS_MAX,
            "gross_std_ueber": LARGE_STD, "rundenschwankend_std_verhaeltnis_ueber": ROUND_STD_RATIO,
            "min_zeilen_je_runde": MIN_ROUND_ROWS,
            "quantil_methode": "inverted_cdf (vorkommender Wert)",
        },
        "flags_gesamt": dict(flag_counts),
        "unklar": unclear,
        "zuordnung_hinweise": notes,
        "flach_abschnitte": section_summary(flat),
        "ebenen_abschnitte": section_summary(planes) if planes else None,
        "auffaellig": {"kleinste_spannweite": small, "groesste_spannweite": large},
        "flach_spalten": flat,
        "ebenen_kanaele": planes,
    }
    artifact["laufzeit"] = laufzeit_block(t0, cpu_start=c0, threads=1, n_games=None,
                                          n_units=int(n_rows), unit="zeile")

    out = Path(args.out)
    if not out.is_absolute():
        out = _ROOT / out
    out.parent.mkdir(parents=True, exist_ok=True)
    with open(out, "w", encoding="utf-8") as fh:
        json.dump(artifact, fh, ensure_ascii=False, indent=1)

    print_table(f"Kleinste Spannweite p99-p1 (nicht konstant, nicht binaer), {len(small)} Spalten", small)
    print_table(f"Groesste Spannweite p99-p1 (nicht konstant, nicht binaer), {len(large)} Spalten", large)
    print(f"\nFlags gesamt (Flach): {dict(flag_counts)}", flush=True)
    if planes:
        odd = [p for p in planes if "binaer" not in p["flags"]]
        print("Nicht-binaere Ebenen-Kanaele: "
              + ", ".join(f"{p['index']} {p['name']} [{p['min']:g}..{p['max']:g}] std {p['std']:.3f}" for p in odd),
              flush=True)
    if unclear:
        print(f"UNKLAR zugeordnet: {len(unclear)} Spalten (ab Index {unclear[0]['index']})", flush=True)
    print(f"Artefakt: {display_path(out)}  ({artifact['laufzeit']['wanduhr_s']} s)", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
