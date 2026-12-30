# -*- coding: utf-8 -*-
"""Auswertung der Sonde Runde-5-Endstelle (`tools/probes/round5_leaf_exactness_probe.py`), ohne Engine."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "probes"))

import round5_leaf_exactness_probe as probe  # noqa: E402


def leaf(game, margin, net, solver_off=0, gap=(0, 0)):
    return {"game": game, "margin": margin, "exact": probe.utility(margin, True), "net": net,
            "solver_margin": margin + solver_off, "solver_error_utility": 0.0, "budget_gap": list(gap),
            "budget_hit": [False, gap[1] > 0]}


class Round5LeafExactnessTest(unittest.TestCase):
    def test_utility_is_antisymmetric_and_breaks_ties(self):
        self.assertAlmostEqual(probe.utility(7, True) + probe.utility(-7, False), 1.0)
        self.assertGreater(probe.utility(0, True), 0.5)
        self.assertAlmostEqual(probe.utility(0, True) + probe.utility(0, False), 1.0)

    def test_standing_counts_floor_and_marker(self):
        self.assertEqual(probe.standing({"score": 20, "floor": ["rot", "blau"], "marker": True}), 15)
        self.assertEqual(probe.standing({"score": 20, "floor": [], "marker": False}), 20)

    def test_symmetric_value_uses_both_views(self):
        self.assertAlmostEqual(probe.symmetric_value(0.6, -0.6), 0.8)
        self.assertAlmostEqual(probe.symmetric_value(0.5, 0.5), 0.5)

    def test_pairs_stay_within_a_game_and_skip_equal_results(self):
        leaves = [leaf("a", 5, 0.4), leaf("a", 1, 0.6), leaf("a", 1, 0.9), leaf("b", 20, 0.1)]
        pairs = probe.pair_rows(leaves)
        self.assertEqual([p["wrong"] for p in pairs], [1.0, 1.0])
        self.assertEqual([p["cost_points"] for p in pairs], [4, 4])

    def test_summary_reports_errors_and_solver_limit(self):
        out = probe.summarize([leaf("a", 5, 0.4), leaf("a", -5, 0.2, solver_off=-3, gap=(0, 2)), leaf("b", 3, 0.9)], seed=1)
        self.assertAlmostEqual(out["wrong_winner"]["mean"], 1 / 3)
        self.assertAlmostEqual(out["solver_error_points"]["mean"], 1.0)
        self.assertAlmostEqual(out["solver_wrong"]["mean"], 1 / 3)
        self.assertAlmostEqual(out["budget_gap_points"]["mean"], 2 / 3)
        self.assertEqual(out["pair_wrong"]["mean"], 0.0)

    def test_first_round5_position_once_per_game(self):
        def rec(game, rnd, phase):
            return {"game_id": game, "state": {"round": rnd, "phase": phase}}
        found = probe.first_round5_positions([rec(1, 4, "drafting"), rec(1, 5, "drafting"), rec(1, 5, "drafting"),
                                              rec(2, 5, "tiling"), rec(2, 5, "drafting")])
        self.assertEqual([r["game_id"] for r in found], [1, 2])


if __name__ == "__main__":
    unittest.main()
