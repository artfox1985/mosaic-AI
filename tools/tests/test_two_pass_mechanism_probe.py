"""Tests der Sonde tools/probes/two_pass_mechanism_probe.py (reine Funktionen, synthetische Daten; unittest)."""
import sys
import unittest
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "probes"))

import two_pass_mechanism_probe as tp  # noqa: E402


class GapTests(unittest.TestCase):
    def test_gap_leaf_is_sum_minus_one(self):
        self.assertAlmostEqual(tp.gap_leaf([0.6, 0.55]), 0.15)
        self.assertAlmostEqual(tp.gap_leaf([0.5, 0.5]), 0.0)

    def test_gap_raw_from_value_outputs(self):
        # value = 2 V - 1: V_m = 0,6 -> 0,2; V_o = 0,55 -> 0,1; Spalt = 0,15 = (0,2 + 0,1) / 2
        self.assertAlmostEqual(tp.gap_raw(0.2, 0.1), 0.15)
        self.assertTrue(np.isnan(tp.gap_raw(None, 0.1)))


class RankTests(unittest.TestCase):
    def test_kendall_identical_and_reversed(self):
        a = [1.0, 2.0, 3.0, 4.0]
        self.assertAlmostEqual(tp.kendall_tau_b(a, a), 1.0)
        self.assertAlmostEqual(tp.kendall_tau_b(a, a[::-1]), -1.0)

    def test_kendall_ties_and_degenerate(self):
        self.assertTrue(np.isnan(tp.kendall_tau_b([1.0, 1.0, 1.0], [1.0, 2.0, 3.0])))
        self.assertTrue(np.isnan(tp.kendall_tau_b([1.0], [1.0])))
        # Handrechnung: a = [1,1,2], b = [1,2,3]: Paare (0,1) a gebunden, (0,2) und (1,2) konkordant:
        # tau_b = 2 / sqrt(2 * 3)
        self.assertAlmostEqual(tp.kendall_tau_b([1, 1, 2], [1, 2, 3]), 2 / np.sqrt(6))

    def test_constant_shift_changes_no_rank(self):
        rng = np.random.default_rng(1)
        v1 = rng.normal(size=12)
        rs = tp.rank_summary(v1, v1 + 0.07)
        self.assertAlmostEqual(rs["tau"], 1.0)
        self.assertEqual(rs["top_differs"], 0.0)
        self.assertAlmostEqual(rs["regret_two"], 0.0)

    def test_top_differs_and_regret(self):
        rs = tp.rank_summary([0.5, 0.6, 0.4], [0.7, 0.6, 0.4])
        self.assertEqual(rs["top_differs"], 1.0)
        self.assertAlmostEqual(rs["regret_two"], 0.1)   # Einpass-Zug (Index 1) verliert 0,1 im Zwei-Pass-Wert
        self.assertAlmostEqual(rs["regret_one"], 0.1)


class BootstrapTests(unittest.TestCase):
    def test_boot_mean_point_and_determinism(self):
        games = ["a", "a", "b", "c"]
        v = [1.0, 3.0, 5.0, 7.0]
        r1 = tp.boot_mean(games, v)
        r2 = tp.boot_mean(games, v)
        self.assertEqual(r1, r2)
        self.assertAlmostEqual(r1["value"], 4.0)
        self.assertEqual(r1["n_games"], 3)
        self.assertLessEqual(r1["lo"], r1["value"])
        self.assertGreaterEqual(r1["hi"], r1["value"])

    def test_boot_mean_drops_nan(self):
        r = tp.boot_mean(["a", "b", "c"], [1.0, float("nan"), 3.0])
        self.assertEqual(r["n"], 2)
        self.assertAlmostEqual(r["value"], 2.0)

    def test_boot_corr_matches_numpy(self):
        rng = np.random.default_rng(2)
        x = rng.normal(size=400)
        y = 0.5 * x + rng.normal(size=400)
        games = [str(i // 4) for i in range(400)]
        r = tp.boot_corr(games, x, y)
        self.assertAlmostEqual(r["value"], float(np.corrcoef(x, y)[0, 1]), places=9)
        self.assertLess(r["lo"], r["value"])
        self.assertGreater(r["hi"], r["value"])

    def test_boot_r2_matches_lstsq(self):
        rng = np.random.default_rng(3)
        X = rng.normal(size=(300, 3))
        y = X @ np.array([1.0, -0.5, 0.0]) + rng.normal(scale=0.5, size=300)
        games = [str(i // 3) for i in range(300)]
        r = tp.boot_r2(games, X, y)
        Z = np.concatenate([np.ones((300, 1)), X], axis=1)
        beta = np.linalg.lstsq(Z, y, rcond=None)[0]
        r2 = 1 - ((y - Z @ beta) ** 2).sum() / ((y - y.mean()) ** 2).sum()
        self.assertAlmostEqual(r["value"], float(r2), places=9)

    def test_ratio_stat_for_variance_share(self):
        r = tp.boot_stat(["a", "b"], np.array([[1.0, 4.0], [1.0, 4.0]]), lambda s: s[:, 0] / s[:, 1])
        self.assertAlmostEqual(r["value"], 0.25)


class FeatureTests(unittest.TestCase):
    def test_feature_vector_perspective(self):
        feat = {"cp": 1, "marker_available": True, "tiles_left": 17,
                "mover": {"holds_marker": False, "floor_tiles": 2, "score": 10, "lines_nonempty": 3, "lines_complete": 1},
                "other": {"holds_marker": True, "floor_tiles": 0, "score": 4, "lines_nonempty": 2, "lines_complete": 0}}
        v = tp.feature_vector(feat, root_player=1)
        self.assertEqual(len(v), len(tp.FEATURES))
        self.assertEqual(v[tp.FEATURES.index("score_diff")], 6.0)
        self.assertEqual(v[tp.FEATURES.index("other_holds_marker")], 1.0)
        self.assertEqual(v[tp.FEATURES.index("cp_is_root_player")], 1.0)
        self.assertEqual(tp.feature_vector(feat, root_player=0)[-1], 0.0)


if __name__ == "__main__":
    unittest.main()
