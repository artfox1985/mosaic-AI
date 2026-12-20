# -*- coding: utf-8 -*-
"""Duenne Policy-Ziele (engine/py/sparse_policies.py): Zugriff bitgleich zum dichten Tensor."""
import os
import sys
import unittest
from pathlib import Path

import numpy as np
import torch

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "engine" / "py"))

from sparse_policies import SparsePolicies, compact_policies  # noqa: E402


def _dense(n=1000, a=415, seed=0):
    rng = np.random.default_rng(seed)
    x = np.zeros((n, a), dtype=np.float16)
    for i in range(n):
        k = int(rng.integers(0, 12))  # auch leere Zeilen
        cols = rng.choice(a, size=k, replace=False)
        v = rng.random(k).astype(np.float16)
        x[i, cols] = v
    x[5, :] = 0
    x[7, 414] = np.float16(1.0)
    return x


class SparsePoliciesTest(unittest.TestCase):
    def setUp(self):
        self.x = _dense()
        self.t = torch.from_numpy(self.x)
        self.sp = SparsePolicies.from_dense_source(self.x, block_rows=97)

    def test_roundtrip_bitidentical(self):
        with self.subTest(case="full_roundtrip_bitidentical"):
            d = self.sp.to_dense()
            self.assertEqual(d.dtype, self.t.dtype)
            self.assertTrue(torch.equal(d, self.t))
        with self.subTest(case="shape_len_and_size"):
            self.assertEqual(self.sp.shape, self.t.shape)
            self.assertEqual(len(self.sp), 1000)
            self.assertLess(self.sp.nbytes(), self.x.nbytes // 10)
        with self.subTest(case="source_kinds"):
            sp_t = SparsePolicies.from_dense_source(self.t, block_rows=128)
            self.assertTrue(torch.equal(sp_t.to_dense(), self.t))
        with self.subTest(case="float32_values_kept"):
            x32 = self.x.astype(np.float32)
            sp = SparsePolicies.from_dense_source(x32)
            self.assertEqual(sp.dtype, torch.float32)
            self.assertTrue(torch.equal(sp.to_dense(), torch.from_numpy(x32)))

    def test_indexing_matches_dense(self):
        with self.subTest(case="single_rows"):
            for i in (0, 5, 7, 999, -1):
                r = self.sp[i]
                self.assertEqual(tuple(r.shape), (415,))
                self.assertTrue(torch.equal(r, self.t[i]))
            self.assertTrue(torch.equal(self.sp[torch.tensor(7)], self.t[7]))
        with self.subTest(case="batch_indexing_with_repeats"):
            idx = torch.tensor([3, 5, 3, 999, 0, 7, 7])
            self.assertTrue(torch.equal(self.sp[idx], self.t[idx]))
            self.assertTrue(torch.equal(self.sp[[1, 2]], self.t[[1, 2]]))
            self.assertTrue(torch.equal(self.sp[np.array([4, 8])], self.t[[4, 8]]))

    def test_dense_switch(self):
        old = os.environ.get("MOSAIC_POLICIES_DENSE")
        try:
            os.environ["MOSAIC_POLICIES_DENSE"] = "1"
            out = compact_policies(self.x)
            self.assertTrue(torch.is_tensor(out))
            self.assertTrue(torch.equal(out, self.t))
        finally:
            if old is None:
                os.environ.pop("MOSAIC_POLICIES_DENSE", None)
            else:
                os.environ["MOSAIC_POLICIES_DENSE"] = old
        self.assertIsInstance(compact_policies(self.x), SparsePolicies)


if __name__ == "__main__":
    unittest.main()
