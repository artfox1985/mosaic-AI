# -*- coding: utf-8 -*-
"""Duenne Huelle um `mosaic_rust.BatchEnv` (engine/src/batch_env.rs).

Die Engine liefert die grossen Puffer als Bytes (little-endian f32 bzw. u8), damit kein
Python-Listenumweg entsteht und keine neue Rust-Abhaengigkeit (numpy-Crate) noetig ist;
hier werden sie mit `np.frombuffer` ohne Kopie zu Arrays.

Phasen-Codes: Spiegel von `PHASE_*` in batch_env.rs; `check_phase_codes` vergleicht beim
Start gegen `BatchEnv.phase_codes()`, damit eine Drift laut statt still ist.
"""
from __future__ import annotations

from dataclasses import dataclass

import numpy as np

PHASE_START_SLOT = 0
PHASE_START_ROTATION = 1
PHASE_DRAFTING = 2
PHASE_TILING = 3
PHASE_DONE = 4

PHASE_CODES = {
    "start_slot": PHASE_START_SLOT,
    "start_rotation": PHASE_START_ROTATION,
    "drafting": PHASE_DRAFTING,
    "tiling": PHASE_TILING,
    "done": PHASE_DONE,
}

PLANE_H = 6
PLANE_W = 6

# Aktions-ID-Bereiche der Tiling-Phase in BatchEnv, nur fuer Auswertungen.
# Platzierungen: NICHT `features.rs::action_to_id` (274 + pattern_row*9 + slot_row*3 + slot_col,
# ohne space_index, kollidierte), sondern `features.rs::tiling_cell_action_id`, phasenueberladen
# in den Stein-Bereich (in der Tiling-Phase nie legal).
TILING_CELL_ID_RANGE = range(10, 226)   # 10 + pattern_row*36 + row6*6 + col6
USE_CHIPS_ID_RANGE = range(395, 401)    # 395 + pattern_row (Stufe 1: Reihe waehlen)
END_TILING_ID = 1

# Chip-Zwischenstufe nach der Reihenwahl (nur BatchEnv): die Policy waehlt die Chips EINZELN statt der
# gierigen Engine-Allokation. Spiegel von `features.rs::chip_pick_action_id` / `CHIP_FINISH_ACTION_ID`,
# phasenueberladen in den Stein-Bereich direkt hinter den Tiling-Zellen. Chip-Art = Farbsignatur:
# Einzelfarbe c -> Index in TileColor::NORMAL (blau, gelb, rot, schwarz, tuerkis), Paar (a<b) -> 5 + Rang
# in (0,1), (0,2), ..., (3,4). In der Stufe sind NUR diese IDs legal; "Abschluss" nur, wenn die Auswahl
# gueltig ist und noch erweitert werden duerfte (sonst wendet die Umgebung sie sofort an).
CHIP_COLORS = ("blau", "gelb", "rot", "schwarz", "türkis")   # TileColor::value() (tile.rs)
BONUS_CHIP_KINDS = 15
CHIP_PICK_ACTION_ID_BASE = 226
CHIP_PICK_ID_RANGE = range(CHIP_PICK_ACTION_ID_BASE, CHIP_PICK_ACTION_ID_BASE + BONUS_CHIP_KINDS)   # 226..240
CHIP_FINISH_ACTION_ID = CHIP_PICK_ACTION_ID_BASE + BONUS_CHIP_KINDS   # 241


def bonus_chip_kind(colors) -> int:
    """Chip-Art (0..14) aus den Farbnamen eines Chips (Spiegel von `features.rs::bonus_chip_kind_from_sig`)."""
    pos = sorted({CHIP_COLORS.index(c) for c in colors})
    if len(pos) == 1:
        return pos[0]
    if len(pos) == 2:
        a, b = pos
        return 5 + sum(4 - i for i in range(a)) + (b - a - 1)
    raise ValueError(f"keine Chip-Art fuer {colors!r}")


def chip_pick_action_id(kind: int) -> int:
    """Python-Spiegel von `features.rs::chip_pick_action_id` (nur Chip-Stufe in BatchEnv)."""
    if not 0 <= kind < BONUS_CHIP_KINDS:
        raise ValueError(f"Chip-Art {kind}")
    return CHIP_PICK_ACTION_ID_BASE + kind


def chip_kind_from_action_id(action_id: int) -> int:
    """Umkehrung: Chip-Art. Nur fuer IDs aus CHIP_PICK_ID_RANGE in der Chip-Stufe."""
    return action_id - CHIP_PICK_ACTION_ID_BASE


def tiling_cell_action_id(pattern_row: int, row6: int, col6: int) -> int:
    """Python-Spiegel von `features.rs::tiling_cell_action_id` (nur Tiling-Phase von BatchEnv)."""
    return 10 + pattern_row * 36 + row6 * 6 + col6


def tiling_cell_from_action_id(action_id: int) -> tuple[int, int, int]:
    """Umkehrung: (pattern_row, row6, col6). Nur fuer IDs aus TILING_CELL_ID_RANGE in der Tiling-Phase."""
    k = action_id - 10
    return k // 36, (k % 36) // 6, k % 6


# Stapelplatten-Wahl in BatchEnv (Drafting, solange ein Stapelzug laeuft): NICHT
# `features.rs::action_to_id` (355 + min(pending_index, 3)*9 + slot_row*3 + slot_col, ab 5 gezogenen
# Platten kollidierten die Platten ab Index 3), sondern `features.rs::draw_stack_slot_action_id`,
# phasenueberladen in den Stein-Bereich (waehrend eines Stapelzugs ist kein Stein-Zug legal).
# pending_index = Position der Platte in der nach tile_id sortierten, deduplizierten Liste der
# gezogenen Platten; Obergrenze 18 = alle Kuppelplatten (im Spiel hoechstens 13).
DRAW_STACK_SLOT_MAX_TILES = 18
DRAW_STACK_SLOT_ID_RANGE = range(10, 10 + DRAW_STACK_SLOT_MAX_TILES * 9)   # 10..171


def draw_stack_slot_action_id(pending_index: int, slot_row: int, slot_col: int) -> int:
    """Python-Spiegel von `features.rs::draw_stack_slot_action_id` (nur Stapelzug in BatchEnv)."""
    return 10 + pending_index * 9 + slot_row * 3 + slot_col


def draw_stack_slot_from_action_id(action_id: int) -> tuple[int, int, int]:
    """Umkehrung: (pending_index, slot_row, slot_col). Nur fuer IDs aus DRAW_STACK_SLOT_ID_RANGE im Stapelzug."""
    k = action_id - 10
    return k // 9, (k % 9) // 3, k % 3


# "aufhoeren zu ziehen" im Stapelzug (nur BatchEnv, kein Engine-Zug): Spiegel von
# `features.rs::DRAW_STACK_STOP_ACTION_ID`, die erste ID hinter dem Stapel-Slot-Raum. Im Zieh-Zustand
# sind nur Peek (405) und diese ID legal, danach nur die Stapel-Slot-IDs; erst nach ihr zeigt der
# Zwischenstufen-Block die Vorderseiten der gezogenen Platten (engine/src/pending_stage.rs); vorher
# nur die aus dem EIGENEN Rueckgabeblock gezogenen (bekannt, eigener Bereich ab Blockindex 516).
DRAW_STACK_STOP_ACTION_ID = 10 + DRAW_STACK_SLOT_MAX_TILES * 9   # 172
DRAW_STACK_PEEK_ACTION_ID = 405


def draw_stack_pending_index(pending_tile_ids, chosen_id: int) -> int:
    """pending_index einer Wahl aus den tile_ids der gezogenen Platten (Spiegel von
    batch_env.rs::draw_stack_pending_index / self_play.rs::action_to_env_dict)."""
    return sorted(set(pending_tile_ids)).index(chosen_id)


@dataclass
class Observation:
    planes: np.ndarray   # [n, C, 6, 6] float32
    flat: np.ndarray     # [n, F] float32
    mask: np.ndarray     # [n, A] bool
    to_move: np.ndarray  # [n] int64, -1 nach Partieende
    phase: np.ndarray    # [n] int64, PHASE_*
    round: np.ndarray    # [n] int64
    done: np.ndarray     # [n] bool


def check_phase_codes(env) -> None:
    got = dict(env.phase_codes())
    if got != PHASE_CODES:
        raise RuntimeError(f"Phasen-Codes der Engine {got} != Python-Spiegel {PHASE_CODES}")


def observe(env) -> Observation:
    planes_b, flat_b, mask_b, to_move, phase, rnd, done = env.observe()
    n = env.num_games
    planes = np.frombuffer(planes_b, dtype="<f4").reshape(n, env.planes_channels, PLANE_H, PLANE_W)
    flat = np.frombuffer(flat_b, dtype="<f4").reshape(n, env.flat_width)
    mask = np.frombuffer(mask_b, dtype=np.uint8).reshape(n, env.num_actions).astype(bool)
    return Observation(planes=planes, flat=flat, mask=mask,
                       to_move=np.asarray(to_move, dtype=np.int64),
                       phase=np.asarray(phase, dtype=np.int64),
                       round=np.asarray(rnd, dtype=np.int64),
                       done=np.asarray(done, dtype=bool))


def step(env, actions: np.ndarray):
    """`actions`: [n] int, -1 fuer beendete Partien. Rueckgabe (rewards [n,2], done [n], just_finished [n])."""
    rewards, done, finished = env.step([int(a) for a in actions])
    return (np.asarray(rewards, dtype=np.float32).reshape(-1, 2),
            np.asarray(done, dtype=bool), np.asarray(finished, dtype=bool))


def random_legal_actions(mask: np.ndarray, rng: np.random.Generator) -> np.ndarray:
    """Gleichverteilt unter den legalen IDs je Zeile; -1 fuer Zeilen ohne legale ID."""
    noise = rng.random(mask.shape) * mask
    out = noise.argmax(axis=1).astype(np.int64)
    out[~mask.any(axis=1)] = -1
    return out
