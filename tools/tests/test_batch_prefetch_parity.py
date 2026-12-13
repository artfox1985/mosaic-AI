# -*- coding: utf-8 -*-
"""Paritaet des Prefetch-Laders (engine/py/batch_prefetch.py, train.py --prefetch-batches) gegen den
Bestandspfad: gleiche Batches, gleiche Reihenfolge, gleiche Werte und Dtypes, gleicher globaler
RNG-Zustand nach der Epoche; dazu --loader-threads (Thread-Zahl aendert get_batch nicht).

Synthetisch: ein `MosaicDataset` ohne Datei (per `__new__`, Felder in den Formen des Caches:
planes und masks bitgepackt, Policies duenn), damit der ECHTE `get_batch` laeuft. Der Lader ist
genau so gebaut wie in train.py (`--fast-loader`: BatchSampler(RandomSampler), batch_size=None).
Kein h5, kein Wheel, keine GPU (pin=False). Die Gegenprobe auf echtem Cache und im vollen
Trainingslauf steht im Messplan (Bericht des Lader-Umbaus, 2026-12-03).

Aufruf: python -X utf8 -m pytest tools/tests/test_batch_prefetch_parity.py -q
"""
import sys
import threading
import unittest
from pathlib import Path

import numpy as np
import torch
from torch.utils.data import BatchSampler, DataLoader, RandomSampler

_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "engine" / "py"))

from batch_prefetch import MASKS_POS, PLANES_POS, prefetch_batches  # noqa: E402
from corpus_dataset import MosaicDataset  # noqa: E402
from neural_net import (PLANES_PACKED_ROW_BYTES, unpack_masks_batch,  # noqa: E402
                        unpack_planes_batch)
from sparse_policies import SparsePolicies  # noqa: E402
from config import NUM_ACTIONS  # noqa: E402

N_ROWS = 1031          # bewusst kein Vielfaches der Batchgroesse (drop_last greift)
BATCH = 64
STATE_WIDTH = 37       # Breite ist fuer den Lader egal; klein haelt den Test schnell


def _fake_dataset(seed=0, n=N_ROWS):
    """MosaicDataset ohne Datei, Felder in Cache-Formen (corpus_dataset.get_batch liest nur Attribute)."""
    g = torch.Generator().manual_seed(seed)
    rng = np.random.default_rng(seed)
    ds = MosaicDataset.__new__(MosaicDataset)
    ds.encoder = "2d"
    ds.bitpacked = True
    ds._planes_eager_tensor = torch.randint(0, 256, (n, PLANES_PACKED_ROW_BYTES), dtype=torch.uint8, generator=g)
    ds.states = torch.randn(n, STATE_WIDTH, generator=g).to(torch.float16)
    dense = np.zeros((n, NUM_ACTIONS), dtype=np.float16)
    for i in range(n):
        k = int(rng.integers(0, 6))
        dense[i, rng.choice(NUM_ACTIONS, size=k, replace=False)] = rng.random(k).astype(np.float16)
    ds.policies = SparsePolicies.from_dense_source(dense, block_rows=257)
    ds.values = torch.randn(n, 1, generator=g)
    ds.masks = torch.randint(0, 256, (n, (NUM_ACTIONS + 7) // 8), dtype=torch.uint8, generator=g)
    ds.moon_order_targets = torch.randint(-1, 3, (n, 3), generator=g)
    ds.policy_weights = torch.randint(0, 2, (n,), generator=g).float()
    ds.points_forecast = torch.randn(n, 1, generator=g)
    ds.rounds = torch.randint(1, 6, (n,), generator=g)
    ds.opp_points_forecast = torch.randn(n, 1, generator=g)
    ds.opp_points_mask = torch.randint(0, 2, (n,), generator=g).float()
    ds.values_wdl = torch.rand(n, 1, generator=g)
    ds.wdl_outcome = torch.randint(-1, 2, (n, 1), generator=g).float()
    ds.ranking_action_ids = torch.randint(0, NUM_ACTIONS, (n, 4), generator=g).to(torch.int16)
    ds.ranking_child_q = torch.randn(n, 4, generator=g).to(torch.float16)
    ds.ranking_mask = torch.randint(0, 2, (n, 4), dtype=torch.uint8, generator=g)
    # Felder des g2-Rezepts (Ast M, M1b, M1c, par.5d) mit angehaengt, damit die Tupel-Form stimmt.
    ds.final_margin = None
    ds.margin_eff_final = torch.randn(n, generator=g)
    ds.margin_now = torch.randn(n, generator=g)
    ds.margin_side_mix = torch.rand(n, 2, generator=g)
    ds.value_subsample_w = torch.randint(0, 2, (n,), generator=g).float()
    ds.value_weights = torch.randint(0, 2, (n,), generator=g).float()
    return ds


class _BatchView(torch.utils.data.Dataset):
    """Wie train.py (`--fast-loader`)."""

    def __init__(self, ds):
        self.ds = ds

    def __len__(self):
        return len(self.ds)

    def __getitem__(self, indices):
        return self.ds.get_batch(indices)


def _loader(ds):
    return DataLoader(_BatchView(ds), batch_size=None,
                      sampler=BatchSampler(RandomSampler(ds), BATCH, drop_last=True), pin_memory=False)


def _reference_epoch(loader):
    """Bestandspfad: Batch im Hauptthread, Entpacken wie train.py::_train_one_epoch."""
    out = []
    for b in loader:
        b = list(b)
        b[PLANES_POS] = unpack_planes_batch(b[PLANES_POS])
        b[MASKS_POS] = unpack_masks_batch(b[MASKS_POS])
        out.append(tuple(b))
    return out


class BatchPrefetchParity(unittest.TestCase):
    def assertSameBatches(self, ref, new):
        self.assertEqual(len(ref), len(new))
        self.assertEqual(len(ref), N_ROWS // BATCH)
        for i, (a, b) in enumerate(zip(ref, new)):
            self.assertEqual(len(a), len(b), f"Batch {i}: Tupel-Laenge")
            for j, (x, y) in enumerate(zip(a, b)):
                self.assertEqual(x.dtype, y.dtype, f"Batch {i} Feld {j}: dtype")
                self.assertEqual(tuple(x.shape), tuple(y.shape), f"Batch {i} Feld {j}: Form")
                self.assertTrue(torch.equal(x, y), f"Batch {i} Feld {j}: Werte")

    def _run_both(self, depth, epochs=1, worker_threads=None):
        ds = _fake_dataset()
        torch.manual_seed(4242)
        ref = []
        for e in range(epochs):
            ds.value_subsample_w = (torch.arange(len(ds)) % (e + 2) == 0).float()  # wie M1c je Epoche
            ref.append(_reference_epoch(_loader(ds)))
        rng_ref = torch.get_rng_state()
        torch.manual_seed(4242)
        new = []
        for e in range(epochs):
            ds.value_subsample_w = (torch.arange(len(ds)) % (e + 2) == 0).float()
            new.append(list(prefetch_batches(_loader(ds), depth, unpack_bitpacked=True, pin=False,
                                             worker_threads=worker_threads)))
        rng_new = torch.get_rng_state()
        return ref, new, rng_ref, rng_new

    def test_same_batches_and_rng_state(self):
        for depth in (1, 2, 8):
            with self.subTest(depth=depth):
                ref, new, rng_ref, rng_new = self._run_both(depth)
                self.assertSameBatches(ref[0], new[0])
                self.assertTrue(torch.equal(rng_ref, rng_new), "globaler RNG nach der Epoche verschieden")

    def test_two_epochs_with_field_replaced_between(self):
        ref, new, rng_ref, rng_new = self._run_both(3, epochs=2, worker_threads=1)
        self.assertSameBatches(ref[0], new[0])
        self.assertSameBatches(ref[1], new[1])
        self.assertTrue(torch.equal(rng_ref, rng_new))

    def test_without_unpack_batches_are_unchanged(self):
        ds = _fake_dataset(seed=1)
        torch.manual_seed(7)
        ref = list(_loader(ds))
        torch.manual_seed(7)
        new = list(prefetch_batches(_loader(ds), 2, unpack_bitpacked=False))
        self.assertSameBatches(ref, new)

    def test_loader_threads_do_not_change_get_batch(self):
        ds = _fake_dataset(seed=2)
        idx = torch.randperm(len(ds), generator=torch.Generator().manual_seed(3))[:BATCH * 4]
        before = torch.get_num_threads()
        try:
            a = ds.get_batch(idx)
            torch.set_num_threads(1)
            b = ds.get_batch(idx)
        finally:
            torch.set_num_threads(before)
        for x, y in zip(a, b):
            self.assertEqual(x.dtype, y.dtype)
            self.assertTrue(torch.equal(x, y))

    def test_worker_error_is_raised_in_main_thread(self):
        class Boom(_BatchView):
            calls = 0

            def __getitem__(self, indices):
                Boom.calls += 1
                if Boom.calls == 4:
                    raise KeyError("absichtlich")
                return super().__getitem__(indices)

        ds = _fake_dataset(seed=3)
        loader = DataLoader(Boom(ds), batch_size=None,
                            sampler=BatchSampler(RandomSampler(ds), BATCH, drop_last=True))
        with self.assertRaises(RuntimeError) as ctx:
            list(prefetch_batches(loader, 2, unpack_bitpacked=True))
        self.assertIsInstance(ctx.exception.__cause__, KeyError)
        self.assertFalse(any(t.name == "batch-prefetch" and t.is_alive() for t in threading.enumerate()))

    def test_early_stop_joins_the_thread(self):
        gen = prefetch_batches(_loader(_fake_dataset(seed=4)), 2, unpack_bitpacked=True)
        next(gen)
        next(gen)
        gen.close()
        self.assertFalse(any(t.name == "batch-prefetch" and t.is_alive() for t in threading.enumerate()))

    def test_rejects_bad_arguments(self):
        loader = _loader(_fake_dataset(seed=5))
        for bad in (0, -1, 1.5, None):
            with self.assertRaises(ValueError):
                next(prefetch_batches(loader, bad))
        with self.assertRaises(ValueError):
            next(prefetch_batches(loader, 2, worker_threads=0))

    def test_rejects_unpacked_planes(self):
        ds = _fake_dataset(seed=6)
        ds._planes_eager_tensor = unpack_planes_batch(ds._planes_eager_tensor)  # schon entpackt
        with self.assertRaises(ValueError):
            next(prefetch_batches(_loader(ds), 2, unpack_bitpacked=True))

    def test_train_skips_unpacking_only_behind_the_switch(self):
        """train.py entpackt im Rumpf genau dann NICHT, wenn der Prefetch-Thread es getan hat."""
        text = (_ROOT / "train.py").read_text(encoding="utf-8")
        tr = text[text.index("def _train_one_epoch("):text.index("def _validate_one_epoch(")]
        # Das Entpacken selbst steht seit dem Auslagern in train_losses.prepare_base_batch.
        losses = (_ROOT / "engine" / "py" / "train_losses.py").read_text(encoding="utf-8")
        self.assertIn("if dataset.bitpacked and not pre_unpacked:\n            planes = unpack_planes_batch(planes)", losses)
        self.assertIn("if dataset.bitpacked and not pre_unpacked:\n        masks = unpack_masks_batch(masks)", losses)
        self.assertIn("_pre_unpacked)\n", tr)
        self.assertEqual(tr.count("_pre_unpacked = bool(dataset.bitpacked) and encoder == \"2d\""), 1)


if __name__ == "__main__":
    unittest.main()
