# -*- coding: utf-8 -*-
"""Gepackte Eingaben (engine/py/coded_states.py): jeder Zugriff liefert die Bitmuster des dichten Tensors."""
import sys
import unittest
from pathlib import Path

import numpy as np
import torch

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "engine" / "py"))

from coded_states import CodedStates, compact_states  # noqa: E402


def _bits(t: torch.Tensor) -> np.ndarray:
    return t.numpy().view(np.uint16)


class CodedStatesTest(unittest.TestCase):
    def setUp(self):
        rng = np.random.default_rng(3)
        self.dense = (rng.integers(-60, 60, size=(500, 7)) / 7).astype(np.float16)
        self.dense[0, 0], self.dense[1, 0], self.dense[2, 1] = -0.0, 0.0, np.nan
        self.coded = compact_states(self.dense, block_rows=64)

    def test_every_access_is_bit_identical(self):
        self.assertIsInstance(self.coded, CodedStates)
        want = torch.from_numpy(self.dense)
        self.assertEqual((len(self.coded), tuple(self.coded.shape), self.coded.dtype), (500, (500, 7), torch.float16))
        for idx in (torch.tensor([499, 0, 3, 3]), 2, slice(10, 90), slice(None)):
            got = self.coded[idx]
            self.assertEqual(got.shape, want[idx].shape)
            np.testing.assert_array_equal(_bits(got), _bits(want[idx]))
        np.testing.assert_array_equal(_bits(self.coded[:, 1]), _bits(want[:, 1].contiguous()))

    def test_too_many_values_stay_dense(self):
        dense = np.arange(600, dtype=np.float16).reshape(300, 2)
        got = compact_states(dense, block_rows=64)
        self.assertTrue(torch.is_tensor(got))
        np.testing.assert_array_equal(got.numpy(), dense)

    def test_other_dtype_stays_dense(self):
        self.assertEqual(compact_states(np.ones((3, 2), np.float32)).dtype, torch.float32)


if __name__ == "__main__":
    unittest.main()
