# -*- coding: utf-8 -*-
"""Duenne Policy-Ziele im Arbeitsspeicher (Fahrplan PREREG_entity_search_generations.md par.6c,
Fenster PREREG_entity_g2_window.md par.8 Nr. 2).

WARUM: der Trainings-Cache speichert je Zeile alle 415 Policy-Eintraege dicht (float16), auch fuer
Zeilen, deren Policy-Ziel maskiert ist. Gemessen am g1-Fenster (`data/.cache_d4872bcafb95.h5`, erste
200.000 Zeilen): im Mittel 2,86 Eintraege ungleich 0 je Zeile (Median 2, P99 15, Maximum 67); dicht
belegt das Feld 3,00 GB fuer 3.609.480 Zeilen. Duenn (Index int16, Wert im Original-Dtype, Zeilen-
Offsets int64) sind es rund 20 Byte je Zeile (HERLEITUNG aus der Dichte).

WAS: `SparsePolicies` haelt die Eintraege ungleich 0 in CSR-Form und gibt bei Indexzugriff die
DICHTEN Zeilen zurueck, bitgleich zum dichten Tensor (gleiche Werte, gleicher Dtype, gleiche Form).
Die Datei auf der Platte bleibt unveraendert; nur die Darstellung im RAM aendert sich. Konsumenten
holen Zeilen ueber `[int]` oder `[LongTensor]` (corpus_dataset.MosaicDataset.__getitem__/get_batch).

`MOSAIC_POLICIES_DENSE=1` schaltet auf die dichte Darstellung zurueck (Gegenprobe, Notausgang).
"""
from __future__ import annotations

import os

import numpy as np
import torch

# Zeilen je Lese-Block beim Umwandeln aus HDF5/Numpy: haelt den dichten Zwischenspeicher klein
# (65.536 x 415 x 2 Byte = 54 MB bei float16).
CONVERT_BLOCK_ROWS = 65536


def dense_policies_requested() -> bool:
    return os.environ.get("MOSAIC_POLICIES_DENSE") == "1"


class SparsePolicies:
    """CSR-Darstellung eines [N, A]-Policy-Felds; Zugriff liefert dichte Zeilen."""

    def __init__(self, indptr: torch.Tensor, indices: torch.Tensor, values: torch.Tensor,
                 n_actions: int):
        if indptr.dtype != torch.int64 or indices.dtype != torch.int16:
            raise TypeError("indptr int64, indices int16 erwartet")
        if indices.numel() != values.numel() or int(indptr[-1]) != indices.numel():
            raise ValueError("indptr, indices und values passen nicht zusammen")
        self.indptr = indptr
        self.indices = indices
        self.values = values
        self.n_actions = int(n_actions)
        self.shape = torch.Size((indptr.numel() - 1, self.n_actions))
        self.dtype = values.dtype

    # --- Bau -------------------------------------------------------------
    @classmethod
    def from_dense_source(cls, source, block_rows: int = CONVERT_BLOCK_ROWS) -> "SparsePolicies":
        """Aus einer dichten [N, A]-Quelle (h5py-Datensatz, np.ndarray oder Tensor), blockweise."""
        n, a = int(source.shape[0]), int(source.shape[1])
        if a > np.iinfo(np.int16).max:
            raise ValueError(f"{a} Aktionen passen nicht in int16")
        chunks = getattr(source, "chunks", None)
        if chunks:  # h5py: Blockgrenzen auf Chunk-Grenzen legen, jeder Chunk wird einmal entpackt
            block_rows = int(chunks[0]) * max(1, block_rows // int(chunks[0]))
        counts = np.zeros(n, dtype=np.int64)
        idx_parts, val_parts = [], []
        for start in range(0, n, block_rows):
            blk = source[start:start + block_rows]
            if torch.is_tensor(blk):
                blk = blk.numpy()
            blk = np.asarray(blk)
            rows, cols = np.nonzero(blk)
            counts[start:start + blk.shape[0]] = np.bincount(rows, minlength=blk.shape[0])
            idx_parts.append(cols.astype(np.int16))
            val_parts.append(blk[rows, cols])
        indptr = np.zeros(n + 1, dtype=np.int64)
        np.cumsum(counts, out=indptr[1:])
        indices = np.concatenate(idx_parts) if idx_parts else np.zeros(0, np.int16)
        values = np.concatenate(val_parts) if val_parts else np.zeros(0, np.float16)
        return cls(torch.from_numpy(indptr), torch.from_numpy(indices),
                   torch.from_numpy(np.ascontiguousarray(values)), a)

    # --- Zugriff ---------------------------------------------------------
    def __len__(self) -> int:
        return self.shape[0]

    def nbytes(self) -> int:
        return (self.indptr.numel() * 8 + self.indices.numel() * 2
                + self.values.numel() * self.values.element_size())

    def _rows_dense(self, rows: torch.Tensor) -> torch.Tensor:
        rows = rows.view(-1).long()
        starts = self.indptr[rows]
        lens = self.indptr[rows + 1] - starts
        out = torch.zeros((rows.numel(), self.n_actions), dtype=self.dtype)
        total = int(lens.sum())
        if total:
            row_of = torch.repeat_interleave(torch.arange(rows.numel()), lens)
            # Position jedes Eintrags innerhalb seiner Zeile
            offs = torch.arange(total) - torch.repeat_interleave(torch.cumsum(lens, 0) - lens, lens)
            src = torch.repeat_interleave(starts, lens) + offs
            out[row_of, self.indices[src].long()] = self.values[src]
        return out

    def __getitem__(self, idx):
        if isinstance(idx, (int, np.integer)) or (torch.is_tensor(idx) and idx.dim() == 0):
            i = int(idx)
            if i < 0:
                i += self.shape[0]
            return self._rows_dense(torch.tensor([i]))[0]
        if isinstance(idx, slice):
            return self._rows_dense(torch.arange(self.shape[0])[idx])
        return self._rows_dense(torch.as_tensor(idx, dtype=torch.long))

    def to_dense(self) -> torch.Tensor:
        return self._rows_dense(torch.arange(self.shape[0]))

    def numpy(self) -> np.ndarray:
        """Dichtes Array (fuer das Schreiben des Caches); belegt kurzzeitig den vollen Speicher."""
        return self.to_dense().numpy()


def compact_policies(source):
    """Duenne Darstellung, ausser `MOSAIC_POLICIES_DENSE=1`; dann dichter Tensor wie bisher."""
    if dense_policies_requested():
        if torch.is_tensor(source):
            return source
        return torch.from_numpy(np.asarray(source[:]))
    return SparsePolicies.from_dense_source(source)
