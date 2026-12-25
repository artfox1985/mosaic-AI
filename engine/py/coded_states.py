# -*- coding: utf-8 -*-
"""Verlustfrei gepackte Eingaben (`states`) im Arbeitsspeicher: ein Byte je Wert statt zwei.

Anlass (2026-12-25, `evaluations/PREREG_entity_g4_experiment_plan.md` par.12h): das Fenster von g4-b08 (11,7 Mio Zeilen zu
1.127 Eingaben, float16) belegt allein 26,4 GB; das Training lagerte aus. Jede Spalte nimmt nur wenige verschiedene
Werte an, also genuegen ein Code je Wert und eine Tabelle je Spalte.

VERLUSTFREI: verglichen und zurueckgegeben werden die BITMUSTER (float16 als uint16), nicht die Zahlen; -0.0, NaN und
Rundungen bleiben erhalten. Hat eine Spalte mehr als 256 verschiedene Muster oder ist die Quelle nicht float16, bleibt es
beim dichten Tensor wie bisher. Die Datei auf der Platte aendert sich nicht.
"""
from __future__ import annotations

from concurrent.futures import ThreadPoolExecutor

import numpy as np
import torch

BLOCK_ROWS = 65536
MAX_CODES = 256
PACK_THREADS = 6
_N_PATTERNS = 65536


class CodedStates:
    """Gepacktes [N, F]-Feld; Zugriff liefert dichte float16-Zeilen wie ein Tensor."""

    def __init__(self, codes: torch.Tensor, table: torch.Tensor):
        if codes.dtype != torch.uint8 or table.shape != (codes.shape[1], MAX_CODES):
            raise ValueError("codes [N, F] uint8 und Tabelle [F, 256] erwartet")
        self.codes = codes
        self.table = table
        self.shape = codes.shape
        self.dtype = table.dtype
        self._offsets = torch.arange(codes.shape[1], dtype=torch.int32) * MAX_CODES

    def __len__(self) -> int:
        return int(self.shape[0])

    def nbytes(self) -> int:
        return self.codes.numel() + self.table.numel() * self.table.element_size()

    def _decode(self, codes: torch.Tensor) -> torch.Tensor:
        flat = (codes.to(torch.int32) + self._offsets).reshape(-1)
        return torch.index_select(self.table.reshape(-1), 0, flat).reshape(codes.shape)

    def __getitem__(self, idx):
        if isinstance(idx, tuple):
            rows, col = idx
            if not isinstance(col, (int, np.integer)):
                raise TypeError("nur [Zeilen] oder [Zeilen, eine Spalte]")
            return self.table[int(col)][self.codes[rows, int(col)].long()]
        return self._decode(self.codes[idx])


def _source_blocks(source, block_rows: int):
    chunks = getattr(source, "chunks", None)
    if chunks:  # h5py: Blockgrenzen auf Chunk-Grenzen, jeder Chunk wird einmal entpackt
        block_rows = int(chunks[0]) * max(1, block_rows // int(chunks[0]))
    for start in range(0, int(source.shape[0]), block_rows):
        yield start, np.asarray(source[start:start + block_rows])


def compact_states(source, block_rows: int = BLOCK_ROWS):
    """`CodedStates` aus einer float16-Quelle (h5py-Datensatz oder Array); sonst der dichte Tensor wie bisher."""
    if source.dtype != np.float16 or len(source.shape) != 2 or 0 in source.shape:
        return torch.from_numpy(np.asarray(source[:]))
    n, width = int(source.shape[0]), int(source.shape[1])
    code_of = np.full((width, _N_PATTERNS), -1, dtype=np.int16)
    table = np.zeros((width, MAX_CODES), dtype=np.uint16)
    used = [0] * width
    codes = np.empty((n, width), dtype=np.uint8)

    def pack_column(col: int, values: np.ndarray, out: np.ndarray) -> bool:
        """Eine Spalte eines Blocks; False, wenn die Codes nicht reichen. Spalten sind voneinander unabhaengig."""
        got = code_of[col].take(values)
        if got.min() < 0:
            fresh = np.unique(values[got < 0])
            if used[col] + len(fresh) > MAX_CODES:
                return False
            new_codes = np.arange(used[col], used[col] + len(fresh))
            code_of[col, fresh] = new_codes
            table[col, new_codes] = fresh
            used[col] += len(fresh)
            got = code_of[col].take(values)
        out[:] = got
        return True

    with ThreadPoolExecutor(PACK_THREADS) as pool:
        for start, block in _source_blocks(source, block_rows):
            columns = np.ascontiguousarray(block.view(np.uint16).T)  # spaltenweise: eine Tabelle bleibt im CPU-Cache
            packed = np.empty(columns.shape, dtype=np.uint8)
            fits = list(pool.map(lambda c: pack_column(c, columns[c], packed[c]), range(width), chunksize=32))
            if not all(fits):
                print(f"   states: Spalte {fits.index(False)} hat mehr als {MAX_CODES} Werte, bleibt dicht (float16)", flush=True)
                del codes
                return torch.from_numpy(np.asarray(source[:]))
            codes[start:start + block.shape[0]] = packed.T
    return CodedStates(torch.from_numpy(codes), torch.from_numpy(table.view(np.float16)))
