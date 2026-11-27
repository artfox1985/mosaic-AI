# -*- coding: utf-8 -*-
"""Tests fuer tools/ppo/rollout_teacher.py (PREREG_coupled_sibling_rollouts.md par.3 R2)."""
import os
import sys
import unittest

import numpy as np

_ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(_ROOT, "tools", "ppo"))

import rollout_teacher as rt  # noqa: E402


class SelectTeacherTest(unittest.TestCase):
    def test_policy_move_best_is_no_disagreement(self):
        v = np.array([[10, 12, 11, 13], [0, 1, 0, 1], [5, 5, 6, 4]], dtype=float)
        best, dis, sep = rt.select_teacher(v)
        self.assertEqual((best, dis), (0, False))
        self.assertTrue(sep)

    def test_tie_with_policy_move_counts_as_policy(self):
        v = np.array([[3, 5], [5, 3], [0, 0]], dtype=float)
        self.assertEqual(rt.select_teacher(v)[:2], (0, False))

    def test_separable_disagreement(self):
        v = np.array([[0, 1, 0, 1], [20, 21, 19, 20], [2, 2, 3, 2]], dtype=float)
        self.assertEqual(rt.select_teacher(v), (1, True, True))

    def test_noisy_disagreement_not_separable(self):
        v = np.array([[0, 30, -30, 0], [10, -20, 25, 5], [-40, -40, -40, -40]], dtype=float)
        best, dis, sep = rt.select_teacher(v)
        self.assertEqual((best, dis, sep), (1, True, False))

    def test_world_seed_differs(self):
        self.assertNotEqual(rt.world_seed(1, 2, 3, 0), rt.world_seed(1, 2, 3, 1))
        self.assertEqual(rt.world_seed(1, 2, 3, 0), rt.world_seed(1, 2, 3, 0))


if __name__ == "__main__":
    unittest.main()
