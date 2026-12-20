# -*- coding: utf-8 -*-
"""Vorab-Holen von Trainings-Batches in einem Hintergrund-Thread (train.py --prefetch-batches).

WARUM: `_train_one_epoch` (train.py) holt jeden Batch im Hauptthread (`DataLoader` ohne
`num_workers`, train.py: `DataLoader(_BatchView(dataset), batch_size=None, ...)`), entpackt planes
und masks dort mit numpy und synchronisiert am Ende jedes Schritts ueber `loss.item()`. Damit
laufen Batch-Bau (corpus_dataset.MosaicDataset.get_batch: Fancy-Indexing je Feld, Verdichtung der
duennen Policy-Ziele, pin_memory) und GPU-Schritt strikt NACHEINANDER. Dieser Baustein baut den
naechsten Batch, waehrend die GPU den laufenden rechnet.

BITGLEICHHEIT (Begruendung am Code; der Paritaetstest wurde im Test-Review 2026-12-19 entfernt):
- Der Iterator wird im HAUPTthread an derselben Stelle angelegt wie im Bestand (`iter(dataloader)`
  beim ersten `next` des Generators, also am Epochenanfang), und der ERSTE Batch wird ebenfalls im
  Hauptthread geholt. `RandomSampler` zieht seinen Seed aus dem globalen torch-RNG beim ersten
  `next` und erzeugt dann die ganze Permutation mit eigenem Generator; danach beruehrt der Lader den
  globalen RNG nicht mehr. Die Folge der RNG-Zuege ist damit dieselbe wie im Bestand.
- Die Batches sind dieselben Objekte aus demselben Lader in derselben Reihenfolge (FIFO-Queue).
- Optionales Entpacken (`unpack_bitpacked=True`) ruft dieselben Funktionen auf wie train.py
  (`neural_net.unpack_planes_batch` / `unpack_masks_batch`); `pin_memory()` kopiert nur.

NEBENLAEUFIGKEIT: der Hintergrund-Thread liest das Dataset nur. Felder, die train.py zwischen
Epochen ersetzt (`value_subsample_w`, M1c), sind sicher, weil der Generator am Epochenende den
Thread beendet und joint, bevor die naechste Epoche das Feld neu setzt.
"""
from __future__ import annotations

import queue
import threading

import torch

# Positionen im 2D-Batch-Tupel (corpus_dataset.MosaicDataset.__getitem__/get_batch mit
# encoder="2d": planes vorangestellt, dann states, policies, values, masks, ...).
PLANES_POS = 0
MASKS_POS = 4

_END = object()


class _WorkerFailure:
    def __init__(self, exc: BaseException):
        self.exc = exc


def _unpack_batch(batch, pin: bool):
    """planes und masks einmal entpacken (dieselben Funktionen wie train.py), optional pinnen."""
    from neural_net import (PLANES_PACKED_ROW_BYTES, unpack_masks_batch,
                            unpack_planes_batch)
    if not isinstance(batch, (tuple, list)) or len(batch) <= MASKS_POS:
        raise TypeError(f"Batch-Tupel erwartet (mindestens {MASKS_POS + 1} Felder), "
                        f"erhalten: {type(batch).__name__}")
    planes, masks = batch[PLANES_POS], batch[MASKS_POS]
    if planes.dtype != torch.uint8 or planes.dim() != 2 or planes.shape[1] != PLANES_PACKED_ROW_BYTES:
        raise ValueError(f"planes gepackt [B,{PLANES_PACKED_ROW_BYTES}] uint8 erwartet, erhalten "
                         f"{tuple(planes.shape)} {planes.dtype} (Cache nicht bitgepackt?)")
    if masks.dtype != torch.uint8 or masks.dim() != 2:
        raise ValueError(f"masks gepackt [B,n] uint8 erwartet, erhalten {tuple(masks.shape)} {masks.dtype}")
    out = list(batch)
    out[PLANES_POS] = unpack_planes_batch(planes)
    out[MASKS_POS] = unpack_masks_batch(masks)
    if pin:
        out[PLANES_POS] = out[PLANES_POS].pin_memory()
        out[MASKS_POS] = out[MASKS_POS].pin_memory()
    return tuple(out)


def prefetch_batches(dataloader, depth: int, unpack_bitpacked: bool = False, pin: bool = False,
                     worker_threads: int | None = None):
    """Generator ueber die Batches von `dataloader`, `depth` Batches im Voraus gebaut.

    unpack_bitpacked: planes (Position 0) und masks (Position 4) schon im Hintergrund entpacken;
        der Aufrufer darf sie dann NICHT noch einmal entpacken (train.py prueft das ueber den
        Schalter, mit dem er diesen Generator baut).
    pin: die entpackten Tensoren pinnen (nur mit CUDA sinnvoll; die uebrigen Felder pinnt der
        DataLoader selbst, wenn er mit pin_memory gebaut ist).
    worker_threads: falls gesetzt, `torch.set_num_threads` auch im Hintergrund-Thread (der
        Intra-Op-Pool kann je Thread initialisiert werden; ungeprueft, ob der Wert aus dem
        Hauptthread uebernommen wird, darum hier ausdruecklich).
    """
    if not isinstance(depth, int) or depth < 1:
        raise ValueError(f"depth muss eine ganze Zahl >= 1 sein, erhalten {depth!r}")
    if worker_threads is not None and (not isinstance(worker_threads, int) or worker_threads < 1):
        raise ValueError(f"worker_threads muss None oder >= 1 sein, erhalten {worker_threads!r}")

    def prepare(b):
        return _unpack_batch(b, pin) if unpack_bitpacked else b

    # Hauptthread: Iterator und erster Batch an derselben Stelle wie im Bestand (siehe Modulkopf).
    it = iter(dataloader)
    try:
        first = next(it)
    except StopIteration:
        return

    q: queue.Queue = queue.Queue(maxsize=depth)
    stop = threading.Event()

    def put(item) -> bool:
        while not stop.is_set():
            try:
                q.put(item, timeout=0.1)
                return True
            except queue.Full:
                continue
        return False

    def worker():
        try:
            if worker_threads is not None:
                torch.set_num_threads(worker_threads)
            for b in it:
                if stop.is_set():
                    return
                if not put(prepare(b)):
                    return
        except BaseException as exc:  # noqa: BLE001 -- wird im Hauptthread neu geworfen
            put(_WorkerFailure(exc))
            return
        put(_END)

    thread = threading.Thread(target=worker, name="batch-prefetch", daemon=True)
    thread.start()
    try:
        yield prepare(first)
        while True:
            item = q.get()
            if item is _END:
                break
            if isinstance(item, _WorkerFailure):
                raise RuntimeError("Fehler im Prefetch-Thread") from item.exc
            yield item
    finally:
        stop.set()
        # Queue leeren, damit ein blockierter put() sofort zurueckkehrt.
        try:
            while True:
                q.get_nowait()
        except queue.Empty:
            pass
        thread.join()
