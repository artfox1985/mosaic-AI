# -*- coding: utf-8 -*-
"""Auswertung der Tiefen-Gegenprobe zum Zufallsknoten (`tools/probes/chip_chance_depth_probe.py`), ohne Suche."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT), str(ROOT / "tools"), str(ROOT / "tools" / "probes")]

try:
    import chip_chance_depth_probe as probe
except ImportError:  # pragma: no cover
    probe = None


def row(game, choices, off, on):
    values = {"off": off, "on_same_sims": on, "on_same_depth": off}
    return {"game": game, "round": 1, "reveal_now": False, "choice_kind": "stone", "factor": 2,
            "repeats": [{"choice": dict(zip(probe.ARMS, choices)), "values": {"judge_off": values, "judge_on": values}}]}


@unittest.skipIf(probe is None, "mosaic_rust fehlt")
class ChipChanceDepth(unittest.TestCase):
    def test_smallest_step_that_reaches_the_depth(self):
        self.assertEqual(probe.matched_factor(3.0, {4: 3.4, 1: 2.0, 2: 3.0}), 2)
        self.assertIsNone(probe.matched_factor(5.0, {1: 2.0, 2: 3.0}))

    def test_round_factor_interpolates_between_steps(self):
        r = probe.round_factor([3.0, 3.0], {1: [2.0, 2.0], 4: [4.0, 4.0]})
        self.assertEqual((r["factor"], r["ladder_too_short"]), (2, False))
        self.assertAlmostEqual(r["depth_on_matched"], 3.0)
        self.assertTrue(probe.round_factor([9.0], {1: [2.0], 4: [4.0]})["ladder_too_short"])

    def test_loss_is_value_without_node_minus_value_with_node(self):
        rows = [row(0, "aba", 0.6, 0.5), row(1, "aaa", 0.0, 0.0)]
        s = probe.summarize(rows, 1)["all"]
        self.assertAlmostEqual(s["on_same_sims"]["loss_judge_off"]["mean"], 0.05)
        self.assertEqual(s["on_same_sims"]["other_move_share"], 0.5)
        self.assertEqual(s["on_same_depth"]["loss_judge_on"]["mean"], 0.0)

    def test_no_spec_without_a_factor_for_every_round(self):
        good = {f"r{n}": {"ladder_too_short": False} for n in range(1, 6)}
        self.assertIsNone(probe.spec_problem(good))
        self.assertIn("r3", probe.spec_problem({k: v for k, v in good.items() if k != "r3"}))
        self.assertIn("r2", probe.spec_problem({**good, "r2": {"ladder_too_short": True}}))

    def test_unrated_position_is_left_out(self):
        self.assertEqual(probe.regret_rows([row(0, "aba", None, 0.5)], "on_same_sims", "judge_off"), [])


if __name__ == "__main__":
    unittest.main()
