# -*- coding: utf-8 -*-
"""Auswertung der Sonde `excursion_contrast_robustness.py`, ohne Engine und ohne Netz."""
import os
import sys
import tempfile
import unittest

import numpy as np

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.join(ROOT, "tools", "probes"))
import excursion_contrast_robustness as ecr  # noqa: E402


def make_rows(stage, offset, n=60):
    return [{"file": f"{stage}{i // 6}", "stage": stage, "value_brier": 0.01 + offset, "policy_kl": 0.5,
             "move_agree": 1.0} for i in range(n)]


class ExcursionContrastTest(unittest.TestCase):
    def test_surcharge_sign_negative_when_with_arm_is_more_robust(self):
        rows = {s: {"with": {"F0": make_rows("F0", 0.0), "F1": make_rows("F1", 0.001)},
                    "without": {"F0": make_rows("F0", 0.0), "F1": make_rows("F1", 0.004)}} for s in (1, 2)}
        res = ecr.evaluate(rows)["value_brier"]
        for key in ("1", "2", "pooled"):
            self.assertAlmostEqual(res[key]["F1"]["surcharge_diff"]["mean"], -0.003)
            self.assertLess(res[key]["F1"]["surcharge_diff"]["ci95"][1], 0)
        self.assertAlmostEqual(res["1"]["F0"]["with_minus_without"]["mean"], 0.0)

    def test_nan_positions_are_dropped(self):
        draws = ecr.bootstrap_draws([1.0, float("nan"), 1.0], ["a", "a", "b"], np.random.default_rng(0), 50)
        self.assertTrue(np.allclose(draws, 1.0))

    def test_stage_files_exclude_training_window(self):
        with tempfile.TemporaryDirectory() as tmp:
            names = ["selfplay_g2-b90s1-policy_1.pkl", "selfplay_g2-b90s2-policy_2.pkl"]
            for n in names:
                open(os.path.join(tmp, n), "w").close()
            val = {"selfplay_g3-b31s1-policy_9.pkl", "selfplay_g3-b31s1-excursion_9.pkl"}
            files = ecr.stage_files(tmp, {names[0]}, val)
        self.assertEqual([os.path.basename(f) for f in files["F1"]], [names[1]])
        self.assertEqual([os.path.basename(f) for f in files["F0"]], ["selfplay_g3-b31s1-policy_9.pkl"])


if __name__ == "__main__":
    unittest.main()
