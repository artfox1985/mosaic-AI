# -*- coding: utf-8 -*-
"""MOSAIC_VAL_POOL gegen val_frac (`engine/py/val_pool.py`, Review 2026-12-28, L5)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT), str(ROOT / "engine" / "py")]

from tools.set_recipe_val_pool import pool_regex  # noqa: E402
from val_pool import val_pool_error  # noqa: E402


class ValPool(unittest.TestCase):
    def test_exact_list_must_match_the_split(self):
        exact = pool_regex(["a.pkl", "b.pkl", "c.pkl"])
        self.assertIsNone(val_pool_error(exact, 3, 3, 0.1))
        self.assertIn("1 Val-Dateien gingen ins Training", val_pool_error(exact, 3, 2, 0.1))

    def test_wide_regex_names_candidates(self):
        self.assertIsNone(val_pool_error("^selfplay_g1-", 500, 40, 0.1))
        self.assertIn("trifft nur 30", val_pool_error("^selfplay_g1-", 30, 40, 0.1))


if __name__ == "__main__":
    unittest.main()
