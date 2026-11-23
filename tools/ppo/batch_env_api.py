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
USE_CHIPS_ID_RANGE = range(395, 401)    # 395 + pattern_row
END_TILING_ID = 1


def tiling_cell_action_id(pattern_row: int, row6: int, col6: int) -> int:
    """Python-Spiegel von `features.rs::tiling_cell_action_id` (nur Tiling-Phase von BatchEnv)."""
    return 10 + pattern_row * 36 + row6 * 6 + col6


def tiling_cell_from_action_id(action_id: int) -> tuple[int, int, int]:
    """Umkehrung: (pattern_row, row6, col6). Nur fuer IDs aus TILING_CELL_ID_RANGE in der Tiling-Phase."""
    k = action_id - 10
    return k // 36, (k % 36) // 6, k % 6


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
