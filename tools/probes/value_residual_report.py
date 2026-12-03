# -*- coding: utf-8 -*-
"""tools/probes/value_residual_report.py -- Residuen-Report des Wertkopfs (Netz-Audit,
Pruefung (2), evaluations/PREREG_entity_search_generations.md Abschnitt "Pruefkanaele",
Punkt (2)).

WAS: je Zustand der Pruefhaelfte des Tessa-Val-Satzes zwei Fehler des Wertkopfs,

    err_u = E[u] - u(M*)          (Nutzen-Fehler, Einheit u, u(x) = sigmoid(K x) - 0,5)
    err_p = P(Sieg) - Ausgang     (Sieg-Fehler, Ausgang 0/1 = wdl_outcome)

und ihr Mittel je Gruppe, getrennt nach jedem Gruppenmerkmal (Randgruppen, KEIN Kreuzprodukt):
belegte Strafleiste (Ego und Gegner, 0-4), Startspielerstein (Ego / Gegner / keiner),
Runde (1-5), volle Spalten (Ego und Gegner, 0-6), Phase (Sicht-One-Hot), und nur auf
ausdrueckliche Wahl die Anzahl offener Plattenkriterien (siehe unten). Auffaellig ist eine
Gruppe mit mindestens 500 Zustaenden, deren mittlerer Fehler per Datei-Bootstrap (1.000
Ziehungen, Block = Val-Datei) ganz auf einer Seite von 0 liegt.

WIEDERVERWENDET aus tools/probes/booked_paired_ubrier.py (Ladepfad, Grundmenge, Fehlergroessen):
  * Unterprozess je Netz, weil `MOSAIC_MARGIN_NOW_BOOKED` beim Import gelesen wird; die
    Umgebung kommt aus dem Trainings-Manifest (checkpoint_val_eval.resolve_env_and_recipe).
  * Grundmenge: sortierte Val-Dateinamen aus data/window_entity_g1_k12_val.txt,
    round_block_probe.file_halves (default_rng(20261201).permutation, perm[F//2:] =
    Pruefhaelfte); Zeilen mit wdl_outcome >= 0, value_weights > 0, M* endlich, Runde 1-5.
  * E[u] = value_eu - 0,5 des Netzes im A1-Modus "leaf" (Block der Runde in R1-R4,
    Hauptausgang in R5), m_now aus dem VOLLEN Flachvektor (gebucht inkl. Buchungsspalten);
    P(Sieg) = value_p desselben Aufrufs; u_real = round_seam_metric.utility(M*, K).
  * Bootstrap: Perzentil 2,5/97,5 ueber Val-Dateien, Seed 20261201, dieselben Ziehungen fuer
    alle Gruppen.
  Die "replica"-Nebenrechnung von booked_paired_ubrier.py ist NICHT uebernommen (nur ein
  Eichpunkt der A1-Sonde, keine Groesse dieses Reports).

GRUPPENMERKMALE, alle aus dem Flachvektor, den das Netz in diesem Lauf sieht (Indizes des
Basisvektors 0..887; Buchungs-, E4- und Chip-Bloecke haengen HINTEN an,
engine/py/margin_booked_features.py:24-26, die Indizes unten verschieben sie nicht):
  * Runde: Index 0, round_number / 6 (engine/src/features.rs:1299; config.py:184-185);
    gegengeprueft gegen das Cache-Feld `rounds`.
  * Startspielerstein: Spielerblock-Offset 2, `holds_first_player_marker` (features.rs:1409,
    JSON-Pfad :867, Python-Zwilling engine/py/neural_net.py:283); Ego = 88 + 2 = 90,
    Gegner = 140 + 2 = 142 (Spielerblock-Anfang config.py:166-167). Der Stein liegt bis zum
    ersten Mondbereich-Zug an der grossen Fabrik (docs/engine_manual.md Abschnitt 3 und
    "Placement rules"), dann zeigt keines der beiden Bits ihn: Gruppe "keiner".
  * Strafleiste: Spielerblock-Offset 3 + 6 x 6 = 39, len(broken_tiles) / 4
    (features.rs:1420, MAX_BROKEN = 4; 6 Musterreihen je 6 Werte features.rs:1411-1418,
    docs/engine_manual.md Abschnitt 2); Ego 127, Gegner 179.
  * Volle Spalten: Abschnitt 6b `col_fill` (features.rs:1481-1483, scoring.rs:852/877-885),
    Spalte voll bei col_fill = 6 (dieselbe Regel scoring.rs:1523). Abschnitt 6b beginnt
    hinter Abschnitt 5 (2 x 52) und 6 (2 x 9 x 17, features.rs:1443-1470) bei 498; darin
    tile_points (8) und row_fill (6) vor col_fill: Ego 512-517, Gegner 549-554
    (6b je Spieler 37 Werte, features.rs:1472-1498).
  * Phase: Abschnitt 16 P.7 One-Hot ueber die sechs Phasen in SIGHT_PHASE_ORDER
    (features.rs:284-291, 375, 388-390; Indizes 758-763 laut engine/py/neural_net.py:567).
    Gewaehlt statt Index 1 (`phase_id / 3`), weil P.7 die Startsetzung von Drafting trennt
    (features.rs:426-450) und Index 1 Drafting/Startsetzung/Wertung zusammenlegt
    (features.rs:1240-1247).
  * Offene Plattenkriterien: NICHT per Default. Die Prereg definiert "offen" nicht (Regel 0:
    nicht raten). Mit `--open-criteria max_gap` wird eine VORLAEUFIGE Werkzeug-Definition
    gerechnet und im Artefakt so markiert: aktive Platte (Abschnitt 2 One-Hot, Indizes
    27-34, features.rs:1350-1353), auf der der Ego-Stand `tile_points` (6b, Ego 498-505,
    Normierung SCORE_NORM features.rs:26) noch unter dem Plattenmaximum liegt; Maxima aus
    der Plattentabelle docs/engine_manual.md Abschnitt 6 hergeleitet (HERLEITUNG, siehe
    PLATE_MAX_POINTS).

PLAUSIBILITAETSPRUEFUNG der Indizes zur Laufzeit (harter Abbruch bei Verstoss): Runde aus
Index 0 gleich Cache-Feld `rounds`; Strafleiste x 4 ganzzahlig in [0, 4]; Startspielerstein-
Bits binaer und nie beide 1; Spaltenfuellung x 6 ganzzahlig in [0, 6]; Phase hoechstens ein
Bit; genau 3 aktive Platten (engine_manual Abschnitt 6). Eine verschobene Indextabelle faellt
damit auf, statt still falsche Gruppen zu bilden.

Aufruf (GPU, exklusiv wie jede netzgestuetzte Sonde; startet einen Unterprozess):
    python -X utf8 -u tools/probes/value_residual_report.py --net g1-b58
Artefakt: evaluations/artifacts/value_residual_report_<netz>.json
"""
from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import time
from datetime import datetime
from pathlib import Path
from types import SimpleNamespace

import numpy as np

_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "engine" / "py"))
sys.path.insert(0, str(_ROOT / "tools"))
sys.path.insert(0, str(_ROOT / "tools" / "probes"))

PREREG = "PREREG_entity_search_generations.md, Pruefkanaele (Netz-Audit) Punkt (2)"
SEED = 20261201
DRAWS = 1000
MIN_STATES = 500
ROUNDS = (1, 2, 3, 4, 5)
CHECK_FOLD = 1
VAL_LIST = "data/window_entity_g1_k12_val.txt"

# Netze: Checkpoint mit A1-Bloecken, Basis-Manifest (Umgebung), Rezept und Klasse wie in
# booked_paired_ubrier.py SIDES; Spec nur als Beleg im Artefakt (Suchparameter, hier unbenutzt).
NETS = {
    "g1-b58": {"manifest": "models/manifest_train_g1-b56_20261202_200115.json",
               "recipe": "models/entity_margin_booked.recipe.json", "recipe_class": "lam03booked",
               "spec": "models/g1-b58.spec.json", "expected_input_size": 890},
}

# ---------------------------------------------------------------------------
# Indextabelle des Basisvektors (Quellen im Modul-Docstring)
# ---------------------------------------------------------------------------

PLAYER_BLOCK_START = 88          # config.FLAT_EGO_SCORE_INDEX
PLAYER_BLOCK_LEN = 52            # config.FLAT_OPP_SCORE_INDEX - FLAT_EGO_SCORE_INDEX
PATTERN_LINES = 6
MARKER_OFFSET = 2                # score, estimated_score, marker
FLOOR_OFFSET = 3 + PATTERN_LINES * 6
DOME_BLOCK_LEN = 9 * 17          # Abschnitt 6 je Spieler
SCORING_BLOCK_START = PLAYER_BLOCK_START + 2 * PLAYER_BLOCK_LEN + 2 * DOME_BLOCK_LEN  # 498
SCORING_BLOCK_LEN = 37
TILE_POINTS_OFFSET = 0
COL_FILL_OFFSET = 8 + 6          # tile_points, row_fill
ACTIVE_PLATES_START = 27         # Abschnitt 2 hinter 27 Werten Abschnitt 1
SIGHT_START = 755                # Abschnitt 16 (features.rs:372, neural_net.py:563)
PHASE_OFFSET = 3
PHASE_ORDER = ("start_placement", "drafting", "tiling", "scoring", "end", "final")
MIN_INPUT_SIZE = 794             # Abschnitt 16 muss im Vektor stehen
SCORE_NORM = (18.0, 42.0, 20.0, 12.0, 20.0, 22.0, 12.0, 24.0)  # features.rs:26
# HERLEITUNG aus docs/engine_manual.md Abschnitt 6 (Plattentabelle, 6x6-Raster), ungeprueft
# gegen den Code der Plattenwertung: 1: 3 x 6 Reihen; 2: 7 x 6 Spalten; 3: 10 x 2 Diagonalen;
# 4: 2 x 9 Wildfelder (9 Wild-Platten, 9 Slots je Spieler); 5: 20 Randfelder; 6: 3+3+8+8;
# 7: 0 (nur Abzuege); 8: 4 x 6 Reihen.
PLATE_MAX_POINTS = (18, 42, 20, 18, 20, 22, 0, 24)
INT_TOL = 0.15                   # Toleranz der Ganzzahl-Pruefung (Cache-Gleitkomma)

# Sollwerte der Tabelle, an zwei unabhaengigen Stellen festgenagelt
assert PLAYER_BLOCK_START + MARKER_OFFSET == 90
assert PLAYER_BLOCK_START + FLOOR_OFFSET == 127
assert SCORING_BLOCK_START == 498
assert SIGHT_START + PHASE_OFFSET == 758  # neural_net.py:567 "758-763 P.7"


def flat_index_table() -> dict:
    """Alle gelesenen Stellen des Flachvektors, fuer Code und Artefakt."""
    ego, opp = PLAYER_BLOCK_START, PLAYER_BLOCK_START + PLAYER_BLOCK_LEN
    sc_ego, sc_opp = SCORING_BLOCK_START, SCORING_BLOCK_START + SCORING_BLOCK_LEN
    return {
        "round": 0,
        "marker_ego": ego + MARKER_OFFSET, "marker_opp": opp + MARKER_OFFSET,
        "floor_ego": ego + FLOOR_OFFSET, "floor_opp": opp + FLOOR_OFFSET,
        "col_fill_ego": list(range(sc_ego + COL_FILL_OFFSET, sc_ego + COL_FILL_OFFSET + 6)),
        "col_fill_opp": list(range(sc_opp + COL_FILL_OFFSET, sc_opp + COL_FILL_OFFSET + 6)),
        "tile_points_ego": list(range(sc_ego + TILE_POINTS_OFFSET, sc_ego + TILE_POINTS_OFFSET + 8)),
        "active_plates": list(range(ACTIVE_PLATES_START, ACTIVE_PLATES_START + 8)),
        "phase_onehot": list(range(SIGHT_START + PHASE_OFFSET, SIGHT_START + PHASE_OFFSET + 6)),
    }


def flat_columns_needed() -> list:
    """Sortierte Liste aller Flachspalten, die decode_group_features liest."""
    cols = set()
    for v in flat_index_table().values():
        cols.update(v if isinstance(v, list) else [v])
    return sorted(cols)


# ---------------------------------------------------------------------------
# Reine Bausteine (unit-getestet in tools/tests/test_value_residual_report.py)
# ---------------------------------------------------------------------------

def _as_int(x: np.ndarray, scale: float, lo: int, hi: int, name: str, problems: list) -> np.ndarray:
    v = x.astype(np.float64) * scale
    r = np.rint(v)
    bad = (np.abs(v - r) > INT_TOL) | (r < lo) | (r > hi)
    if bad.any():
        problems.append(f"{name}: {int(bad.sum())} Werte nicht ganzzahlig in [{lo}, {hi}] "
                        f"(Beispiel {float(v[bad][0]):.4f})")
    return r.astype(np.int64)


def decode_group_features(flat: np.ndarray, open_criteria: str | None = None) -> tuple[dict, dict]:
    """Gruppenmerkmale je Zeile aus dem Flachvektor [N, W] (W >= MIN_INPUT_SIZE).

    Rueckgabe (merkmale, pruefbericht). merkmale: Name -> int-Array [N]. Kodierung:
    start_marker 0 = keiner, 1 = Ego, 2 = Gegner; phase = Index in PHASE_ORDER, -1 = kein Bit.
    pruefbericht["problems"] ist leer, wenn alle Plausibilitaetspruefungen halten.
    """
    flat = np.asarray(flat)
    if flat.ndim != 2 or flat.shape[1] < MIN_INPUT_SIZE:
        raise ValueError(f"Flachvektor {flat.shape}: erwartet [N, >= {MIN_INPUT_SIZE}]")
    t = flat_index_table()
    problems: list = []
    out = {"round": _as_int(flat[:, t["round"]], 6.0, 0, 6, "round", problems)}
    for side in ("ego", "opp"):
        out[f"floor_{side}"] = _as_int(flat[:, t[f"floor_{side}"]], 4.0, 0, 4, f"floor_{side}", problems)
        cf = np.stack([_as_int(flat[:, c], 6.0, 0, 6, f"col_fill_{side}", problems)
                       for c in t[f"col_fill_{side}"]], axis=1)
        out[f"full_columns_{side}"] = (cf == 6).sum(axis=1).astype(np.int64)
    m_ego = _as_int(flat[:, t["marker_ego"]], 1.0, 0, 1, "marker_ego", problems)
    m_opp = _as_int(flat[:, t["marker_opp"]], 1.0, 0, 1, "marker_opp", problems)
    both = int(((m_ego == 1) & (m_opp == 1)).sum())
    if both:
        problems.append(f"start_marker: {both} Zeilen mit Stein bei BEIDEN Spielern")
    out["start_marker"] = np.where(m_ego == 1, 1, np.where(m_opp == 1, 2, 0)).astype(np.int64)
    ph = np.stack([_as_int(flat[:, c], 1.0, 0, 1, "phase_onehot", problems)
                   for c in t["phase_onehot"]], axis=1)
    n_hot = ph.sum(axis=1)
    if (n_hot > 1).any():
        problems.append(f"phase: {int((n_hot > 1).sum())} Zeilen mit mehr als einem Phasen-Bit")
    out["phase"] = np.where(n_hot == 1, ph.argmax(axis=1), -1).astype(np.int64)
    active = np.stack([_as_int(flat[:, c], 1.0, 0, 1, "active_plates", problems)
                       for c in t["active_plates"]], axis=1)
    n_active = active.sum(axis=1)
    if (n_active != 3).any():
        problems.append(f"active_plates: {int((n_active != 3).sum())} Zeilen ohne genau 3 aktive Platten")
    report = {"problems": problems, "rows": int(flat.shape[0]),
              "rows_without_phase_bit": int((n_hot == 0).sum())}
    if open_criteria == "max_gap":
        pts = np.stack([_as_int(flat[:, c], SCORE_NORM[i], -60, 60, f"tile_points_ego[{i}]", problems)
                        for i, c in enumerate(t["tile_points_ego"])], axis=1)
        below_max = pts < np.asarray(PLATE_MAX_POINTS, dtype=np.int64)[None, :]
        out["open_criteria_ego"] = ((active == 1) & below_max).sum(axis=1).astype(np.int64)
    elif open_criteria is not None:
        raise ValueError(f"unbekannte Definition offener Plattenkriterien: {open_criteria!r}")
    return out, report


def group_label(feature: str, value: int) -> str:
    if feature == "start_marker":
        return {0: "none", 1: "ego", 2: "opp"}[int(value)]
    if feature == "phase":
        return "none" if int(value) < 0 else PHASE_ORDER[int(value)]
    return str(int(value))


def per_file_group_sums(file_idx: np.ndarray, values: np.ndarray, quantities: dict,
                        n_files: int) -> dict:
    """Je Gruppenwert: Zeilenzahl und Summen jeder Groesse je Datei (Listen der Laenge n_files).
    file_idx: Position der Zeile in der Liste der Pruefdateien (0..n_files-1)."""
    file_idx = np.asarray(file_idx, dtype=np.int64)
    values = np.asarray(values)
    out = {}
    for v in np.unique(values):
        s = values == v
        f = file_idx[s]
        rec = {"n": np.bincount(f, minlength=n_files).astype(np.int64).tolist()}
        for q, arr in quantities.items():
            rec[f"sum_{q}"] = np.bincount(f, weights=np.asarray(arr, dtype=np.float64)[s],
                                          minlength=n_files).tolist()
        out[int(v)] = rec
    return out


def bootstrap_draw_indices(n_files: int, draws: int = DRAWS, seed: int = SEED) -> np.ndarray:
    """Ziehungen mit Zuruecklegen ueber die Pruefdateien, [draws, n_files]."""
    return np.random.default_rng(seed).integers(0, n_files, size=(draws, n_files))


def bootstrap_mean(n_per_file, sum_per_file, idx: np.ndarray) -> np.ndarray:
    """Mittel = Summe/Zeilenzahl je Ziehung (Summe ueber die gezogenen Dateien);
    NaN, wo eine Ziehung keine Zeile der Gruppe enthaelt."""
    n = np.asarray(n_per_file, dtype=np.float64)
    s = np.asarray(sum_per_file, dtype=np.float64)
    den = n[idx].sum(axis=1)
    num = s[idx].sum(axis=1)
    with np.errstate(invalid="ignore", divide="ignore"):
        return np.where(den > 0, num / np.where(den > 0, den, 1.0), np.nan)


def assess_error(n_per_file, sum_per_file, idx: np.ndarray, min_states: int = MIN_STATES) -> dict:
    """Punktwert, 95-%-Perzentil-Intervall und Auffaelligkeit des mittleren Fehlers einer Gruppe."""
    n = np.asarray(n_per_file, dtype=np.float64)
    s = np.asarray(sum_per_file, dtype=np.float64)
    n_tot = int(n.sum())
    if n_tot == 0:
        return {"n": 0, "mean": None, "ci95": None, "conspicuous": False}
    d = bootstrap_mean(n, s, idx)
    fin = d[np.isfinite(d)]
    lo, hi = (np.percentile(fin, [2.5, 97.5]) if fin.size else (np.nan, np.nan))
    ci_one_side = bool(fin.size and (lo > 0 or hi < 0))
    all_one_side = bool(fin.size and ((fin > 0).all() or (fin < 0).all()))
    return {"n": n_tot, "n_files_with_rows": int((n > 0).sum()),
            "mean": float(s.sum() / n_tot),
            "ci95": [float(lo), float(hi)],
            "draws_finite": int(fin.size),
            "frac_draws_above_0": float((fin > 0).mean()) if fin.size else None,
            "ci95_one_side_of_0": ci_one_side,
            "all_draws_one_side_of_0": all_one_side,
            "conspicuous": bool(n_tot >= min_states and ci_one_side)}


def assess_groups(parts_by_feature: dict, idx: np.ndarray, min_states: int = MIN_STATES) -> dict:
    """Je Merkmal und Gruppenwert: Fehler-Bewertung fuer err_u und err_p plus Punktmittel der
    Begleitgroessen. parts_by_feature: Merkmal -> {Wert: per_file_group_sums-Eintrag}."""
    res = {}
    for feat, groups in parts_by_feature.items():
        rows = {}
        for value in sorted(groups, key=lambda x: int(x)):
            g = groups[value]
            n = np.asarray(g["n"], dtype=np.float64)
            n_tot = n.sum()
            rec = {"n": int(n_tot)}
            for err in ("err_u", "err_p"):
                rec[err] = assess_error(n, g[f"sum_{err}"], idx, min_states)
            for q in ("eu", "u_real", "p", "outcome", "sq_err_u", "sq_err_p"):
                key = f"sum_{q}"
                if key in g:
                    rec[f"mean_{q}"] = float(np.sum(g[key]) / n_tot) if n_tot else None
            rows[group_label(feat, int(value))] = rec
        res[feat] = rows
    return res


def conspicuous_list(assessed: dict) -> list:
    out = []
    for feat, rows in assessed.items():
        for label, rec in rows.items():
            for err in ("err_u", "err_p"):
                a = rec[err]
                if a.get("conspicuous"):
                    out.append({"feature": feat, "group": label, "error": err, "n": a["n"],
                                "mean": a["mean"], "ci95": a["ci95"]})
    return out


# ---------------------------------------------------------------------------
# Teil 1: Auswertung eines Netzes (Unterprozess, Umgebung aus dem Manifest)
# ---------------------------------------------------------------------------

def eval_net(version: str, part_out: str, device_name: str | None, batch_size: int,
             open_criteria: str | None) -> int:
    t0, c0 = time.monotonic(), time.process_time()
    spec = NETS[version]
    from checkpoint_val_eval import file_row_ranges, resolve_env_and_recipe
    env_report, _, _, manifest = resolve_env_and_recipe(
        SimpleNamespace(train_manifest=str(_ROOT / spec["manifest"]), margin_fields=True))
    from round_block_probe import _files_in_data, file_halves, recipe_settings
    st = recipe_settings(str(_ROOT / spec["recipe"]), spec["recipe_class"], manifest)
    import torch
    import corpus_dataset
    from config import DATA_DIR, MARGIN_UTILITY_K
    from neural_net import build_model_from_checkpoint, named_outputs, unpack_planes_batch
    from round_seam_metric import utility

    device = torch.device(device_name or ("cuda" if torch.cuda.is_available() else "cpu"))
    ckpt = torch.load(_ROOT / "models" / f"alphazero_{version}.pth", map_location="cpu",
                      weights_only=False)
    meta = ckpt.get("round_block_posttrain") or {}
    state = ckpt["model_state"]
    model, _ = build_model_from_checkpoint(ckpt, model_overrides={"margin_round_blocks": "leaf"})
    own = model.state_dict()
    missing = sorted(k for k in own if k not in state)
    unexpected = sorted(k for k in state if k not in own)
    if missing or unexpected:
        raise SystemExit(f"ABBRUCH: Checkpoint deckt das Modell nicht genau ab: fehlend {missing[:5]}, "
                         f"ueberzaehlig {unexpected[:5]}")
    if int(model.input_size) != spec["expected_input_size"]:
        raise SystemExit(f"ABBRUCH: Breite {model.input_size}, erwartet {spec['expected_input_size']}")
    model.to(device).eval()
    print(f"   [{version}] Breite {model.input_size}, Geraet {device.type}, "
          f"Bloecke-Fruehstopp {meta.get('best_epoch_per_block')}", flush=True)

    val_files = _files_in_data(str(_ROOT / VAL_LIST), DATA_DIR)
    wk = corpus_dataset.window_cache_key(str(DATA_DIR), val_files,
                                         value_target_variant=st["value_target_variant"],
                                         encoder="2d", conjunction_head=False,
                                         moon_target_source=st["moon_target_source"])
    val_cache = Path(DATA_DIR) / f".cache_{wk.key}.h5"
    if len(wk.files) != len(val_files) or not val_cache.exists():
        raise SystemExit(f"ABBRUCH: Val-Cache {val_cache.name} fehlt oder Dateien ausgeschlossen")
    dsv = corpus_dataset.MosaicDataset(str(DATA_DIR), files=val_files,
                                       value_target_variant=st["value_target_variant"], encoder="2d",
                                       conjunction_head=False,
                                       moon_target_source=st["moon_target_source"])
    ranges, align_report = file_row_ranges(
        val_files, dsv, {"value_target_variant": st["value_target_variant"], "encoder": "2d"}, DATA_DIR)
    sorted_names = sorted(n for n, _, _ in ranges)
    pos_of = {n: i for i, n in enumerate(sorted_names)}
    nv = len(dsv)
    file_pos = np.empty(nv, dtype=np.int64)
    for n, a, b in ranges:
        file_pos[a:b] = pos_of[n]
    fold_of_file = file_halves(sorted_names, SEED)
    chk_files = np.flatnonzero(fold_of_file == CHECK_FOLD)
    chk_pos_of = {int(p): i for i, p in enumerate(chk_files)}

    vrounds = dsv.rounds.view(-1).long().numpy()
    vout = dsv.wdl_outcome.view(-1).float().numpy().astype(np.float64)
    vm_eff = dsv.margin_eff_final.view(-1).double().numpy()
    vm_now = dsv.margin_now.view(-1).double().numpy()
    vvw = (dsv.value_weights.view(-1).float().numpy() if dsv.value_weights is not None
           else np.ones(nv, dtype=np.float32))
    base = (vout >= 0) & (vvw > 0) & np.isfinite(vm_eff) & (fold_of_file[file_pos] == CHECK_FOLD)
    rows = np.flatnonzero(base & (vrounds >= min(ROUNDS)) & (vrounds <= max(ROUNDS)))

    cols = flat_columns_needed()
    p_leaf = np.empty(rows.size)
    eu_leaf = np.empty(rows.size)
    m_now_flat = np.empty(rows.size)
    flat_cols = np.zeros((rows.size, max(cols) + 1), dtype=np.float32)  # nur `cols` belegt
    t_f = time.monotonic()
    n_b = (rows.size + batch_size - 1) // batch_size
    col_t = torch.as_tensor(cols, dtype=torch.long)
    with torch.no_grad():
        for bi, a in enumerate(range(0, rows.size, batch_size)):
            idx = torch.as_tensor(rows[a:a + batch_size], dtype=torch.long)
            batch = dsv.get_batch(idx)
            planes, states = batch[0], batch[1]
            if dsv.bitpacked:
                planes = unpack_planes_batch(planes)
            planes = planes.to(device).float()
            states = states.to(device).float()
            heads = named_outputs(model, model(planes, states))
            j = slice(a, a + idx.numel())
            p_leaf[j] = heads["value_p"].double().view(-1).cpu().numpy()
            eu_leaf[j] = heads["value_eu"].double().view(-1).cpu().numpy() - 0.5
            m_now_flat[j] = model.margin_now_from_flat(states).double().view(-1).cpu().numpy()
            flat_cols[j][:, cols] = states[:, col_t.to(device)].cpu().numpy()
            if (bi + 1) % 10 == 0 or bi + 1 == n_b:
                print(f"   [{version}] {min(a + batch_size, rows.size):,}/{rows.size:,} Zeilen, "
                      f"{time.monotonic() - t_f:.0f} s", flush=True)

    # Gruppenmerkmale; flat_cols hat die Breite max(cols)+1, decode braucht >= MIN_INPUT_SIZE
    width = max(max(cols) + 1, MIN_INPUT_SIZE)
    if flat_cols.shape[1] < width:
        flat_cols = np.pad(flat_cols, ((0, 0), (0, width - flat_cols.shape[1])))
    feats, decode_report = decode_group_features(flat_cols, open_criteria)
    if decode_report["problems"]:
        raise SystemExit("ABBRUCH: Indextabelle passt nicht zum Flachvektor:\n   "
                         + "\n   ".join(decode_report["problems"]))
    rr = vrounds[rows]
    round_mismatch = int((feats["round"] != rr).sum())
    if round_mismatch:
        raise SystemExit(f"ABBRUCH: Runde aus Index 0 weicht in {round_mismatch} Zeilen vom Cache-Feld ab")

    fp = np.array([chk_pos_of[int(p)] for p in file_pos[rows]], dtype=np.int64)
    u_real = utility(vm_eff[rows], MARGIN_UTILITY_K)
    y = vout[rows]
    err_u = eu_leaf - u_real
    err_p = p_leaf - y
    quantities = {"err_u": err_u, "err_p": err_p, "eu": eu_leaf, "u_real": u_real, "p": p_leaf,
                  "outcome": y, "sq_err_u": err_u ** 2, "sq_err_p": err_p ** 2}
    nf = int(chk_files.size)
    groups = {"all": per_file_group_sums(fp, np.zeros(rows.size, dtype=np.int64), quantities, nf)}
    for name, values in feats.items():
        groups[name] = per_file_group_sums(fp, values, quantities, nf)
    m_now_dev = np.abs(m_now_flat - vm_now[rows])
    part = {
        "version": version, "checkpoint": f"models/alphazero_{version}.pth",
        "posttrain_meta": meta, "train_manifest": spec["manifest"], "spec": spec["spec"],
        "recipe": {"path": spec["recipe"], "class": spec["recipe_class"], **st},
        "input_size": int(model.input_size), "val_cache": f"data/{val_cache.name}", "env": env_report,
        "check_files": [sorted_names[int(p)] for p in chk_files],
        "n_rows": int(rows.size),
        "groups": groups,
        "checks": {"val_alignment": align_report, "decode": decode_report,
                   "round_flat_vs_dataset_mismatch": round_mismatch,
                   "m_now_flat_vs_dataset_max_abs_dev": float(m_now_dev.max()) if rows.size else None,
                   "m_now_flat_vs_dataset_rows_dev": int((m_now_dev > 0).sum())},
        "laufzeit": {"wanduhr_s": round(time.monotonic() - t0, 1),
                     "cpu_s": round(time.process_time() - c0, 1),
                     "threads": torch.get_num_threads(), "device": device.type,
                     "s_je_zeile": (round((time.monotonic() - t0) / rows.size, 6) if rows.size else None)},
    }
    Path(part_out).parent.mkdir(parents=True, exist_ok=True)
    Path(part_out).write_text(json.dumps(part, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"   [{version}] Teil geschrieben ({time.monotonic() - t0:.0f} s)", flush=True)
    return 0


# ---------------------------------------------------------------------------
# Teil 2: Bootstrap, Bewertung, Artefakt (Hauptprozess, nur numpy)
# ---------------------------------------------------------------------------

def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--net", default="g1-b58", choices=sorted(NETS))
    ap.add_argument("--out", default=None,
                    help="Default evaluations/artifacts/value_residual_report_<netz>.json")
    ap.add_argument("--parts-dir", default="evaluations/artifacts/value_residual_report_parts")
    ap.add_argument("--device", default=None, choices=["cuda", "cpu"])
    ap.add_argument("--batch-size", type=int, default=4096)
    ap.add_argument("--open-criteria", default=None, choices=["max_gap"],
                    help="VORLAEUFIGE Definition offener Plattenkriterien (Prereg definiert sie nicht)")
    ap.add_argument("--reuse-part", action="store_true", help="vorhandenen Teil nicht neu rechnen")
    ap.add_argument("--eval-one", default=None, help="intern: Unterprozess fuer ein Netz")
    ap.add_argument("--part-out", default=None)
    args = ap.parse_args()
    if args.eval_one:
        return eval_net(args.eval_one, args.part_out, args.device, args.batch_size, args.open_criteria)

    t0, c0 = time.monotonic(), time.process_time()
    out_path = Path(args.out or f"evaluations/artifacts/value_residual_report_{args.net}.json")
    print(f"== value_residual_report ({PREREG}) Netz {args.net}, Start {datetime.now():%Y-%m-%d %H:%M:%S}",
          flush=True)
    suffix = f"_{args.open_criteria}" if args.open_criteria else ""
    pp = _ROOT / args.parts_dir / f"{args.net}{suffix}.json"
    if not (args.reuse_part and pp.exists()):
        cmd = [sys.executable, "-X", "utf8", "-u", __file__, "--eval-one", args.net, "--part-out", str(pp),
               "--batch-size", str(args.batch_size)]
        if args.device:
            cmd += ["--device", args.device]
        if args.open_criteria:
            cmd += ["--open-criteria", args.open_criteria]
        env = {k: val for k, val in os.environ.items() if not k.startswith("MOSAIC_")}
        rc = subprocess.call(cmd, env=env, cwd=str(_ROOT))
        if rc != 0:
            raise SystemExit(f"ABBRUCH: Auswertung {args.net} mit Code {rc}")
    part = json.load(open(pp, encoding="utf-8"))
    nf = len(part["check_files"])
    if nf != 75:
        raise SystemExit(f"ABBRUCH: {nf} Pruefdateien statt 75")
    idx = bootstrap_draw_indices(nf)
    groups = {f: {int(k): v for k, v in g.items()} for f, g in part["groups"].items()}
    assessed = assess_groups(groups, idx)
    flagged = conspicuous_list({k: v for k, v in assessed.items() if k != "all"})
    overall = assessed["all"]["0"]
    print(f"   alle Zeilen (n {overall['n']:,}): err_u {overall['err_u']['mean']:+.5f} "
          f"{overall['err_u']['ci95']}, err_p {overall['err_p']['mean']:+.5f} {overall['err_p']['ci95']}",
          flush=True)
    for c in flagged:
        print(f"   AUFFAELLIG {c['feature']}={c['group']} {c['error']} (n {c['n']:,}): "
              f"{c['mean']:+.5f} [{c['ci95'][0]:+.5f}, {c['ci95'][1]:+.5f}]", flush=True)
    n_tests = sum(2 for f, rows in assessed.items() if f != "all" for r in rows.values()
                  if r["n"] >= MIN_STATES)
    missing_features = {}
    if not args.open_criteria:
        missing_features["open_criteria"] = (
            "nicht gerechnet: die Prereg definiert 'offenes Plattenkriterium' nicht; eine "
            "vorlaeufige Definition (aktive Platte, Ego-Stand unter dem hergeleiteten Maximum) "
            "steht hinter --open-criteria max_gap und braucht einen Nutzer-Entscheid")
    wall = time.monotonic() - t0
    out = {
        "tool": "tools/probes/value_residual_report.py", "prereg": PREREG,
        "created": datetime.now().isoformat(timespec="seconds"),
        "net": {k: part[k] for k in ("version", "checkpoint", "posttrain_meta", "train_manifest", "spec",
                                     "recipe", "input_size", "val_cache", "env")},
        "n": {"states": part["n_rows"], "files": nf, "tests_with_n_ge_min": n_tests},
        "grundmenge": "Pruefhaelfte des Tessa-Val-Satzes (data/window_entity_g1_k12_val.txt, 75 von 150 "
                      "Dateien, Zuordnung per Seed 20261201 wie tools/probes/round_block_probe.py), Zeilen "
                      "mit wdl_outcome >= 0 UND value_weights > 0 UND M* endlich, Runde 1-5; je Gruppe die "
                      "Zustaende mit diesem Merkmalswert aus Sicht des Spielers am Zug (Ego)",
        "einheit": {"err_u": "E[u] - u(M*) je Zustand, Einheit u in (-0,5; 0,5) mit u(x) = sigmoid(K x) - 0,5, "
                             "K = config.MARGIN_UTILITY_K; Mittel ueber die Zustaende der Gruppe",
                    "err_p": "value_p - Ausgang je Zustand (Ausgang 0/1 aus wdl_outcome), Einheit "
                             "Wahrscheinlichkeit; Mittel ueber die Zustaende der Gruppe",
                    "mean_sq_err_u / mean_sq_err_p": "U-Brier bzw. Brier der Gruppe (Mittel der Quadrate)",
                    "n": "Zustaende (Zeilen des Val-Caches)",
                    "Vorzeichen": "> 0 = Netz zu optimistisch fuer den Spieler am Zug"},
        "definitions": {
            "E[u]": "value_eu - 0,5 im A1-Modus leaf (Block der Runde in R1-R4, Hauptausgang in R5), "
                    "m_now aus dem vollen Flachvektor (inkl. Buchungsspalten); wie booked_paired_ubrier.py",
            "groups": "Randgruppen je Merkmal (kein Kreuzprodukt); Gruppe 'all' = alle Zeilen",
            "ci95": f"Perzentil-Bootstrap 2,5/97,5, Block = Val-Datei der Pruefhaelfte, {DRAWS} Ziehungen, "
                    f"Seed {SEED}, dieselben Ziehungen fuer alle Gruppen; Ziehungen ohne Zeile der Gruppe "
                    "fallen heraus (draws_finite)",
            "conspicuous": f"n >= {MIN_STATES} UND ci95 ganz auf einer Seite von 0 (Lesart der Prereg-"
                           "Formel 'ganz auf einer Seite'; die strengere Lesart 'alle Ziehungen' steht "
                           "daneben als all_draws_one_side_of_0)",
            "multiple_tests": "ohne Korrektur fuer Mehrfachtests; bei tests_with_n_ge_min Tests sind "
                              "etwa 5 Prozent davon zufaellig auffaellig. Ein Gesamt-Bias (Gruppe 'all') "
                              "macht viele Gruppen gleichsinnig auffaellig",
            "flat_index_table": flat_index_table(),
            "features": {
                "round": "Index 0 x 6 (features.rs:1299), gegen Cache-Feld rounds geprueft",
                "floor_ego/opp": "len(broken_tiles) aus Index 127/179 x 4 (features.rs:1420)",
                "start_marker": "holds_first_player_marker Index 90/142 (features.rs:1409); none = "
                                "Stein noch an der grossen Fabrik",
                "full_columns_ego/opp": "Zahl der col_fill = 6, Index 512-517/549-554 x 6 "
                                        "(features.rs:1481, scoring.rs:877-885)",
                "phase": "Abschnitt 16 P.7 One-Hot 758-763 (features.rs:388, neural_net.py:567)",
                "open_criteria_ego": ("VORLAEUFIG: aktive Platte (27-34) mit Ego-tile_points (498-505 x "
                                      "SCORE_NORM) unter PLATE_MAX_POINTS " + str(PLATE_MAX_POINTS)
                                      + " (HERLEITUNG aus engine_manual Abschnitt 6)")
                if args.open_criteria else None},
        },
        "missing_features": missing_features,
        "overall": overall,
        "result": {k: v for k, v in assessed.items() if k != "all"},
        "conspicuous": flagged,
        "checks": part["checks"],
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - c0, 1),
                     "threads": None, "s_je_partie": None,
                     "s_je_zustand": round(wall / part["n_rows"], 6) if part["n_rows"] else None,
                     "teil": part["laufzeit"],
                     "hinweis": "Hauptprozess ohne Unterprozess (cpu_s, threads des Teils unter 'teil'); "
                                "s_je_partie null, weil das Werkzeug keine Partien spielt und die "
                                "Partienzahl der Val-Dateien nicht gezaehlt wird"},
    }
    out_path.parent.mkdir(parents=True, exist_ok=True)
    tmp = Path(str(out_path) + ".tmp")
    tmp.write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    tmp.replace(out_path)
    print(f"Artefakt: {out_path} ({time.monotonic() - t0:.0f} s)", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
