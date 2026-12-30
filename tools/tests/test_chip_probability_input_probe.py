# -*- coding: utf-8 -*-
import pathlib
import sys
import unittest

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "probes"))

import chip_probability_input_probe as probe  # noqa: E402


def state():
    kinds = [0] * 15
    kinds[probe.kind_index(["rot"])] = 2
    kinds[probe.kind_index(["blau", "rot"])] = 1
    return {"factories": [{"id": 1, "bonus_chip": {"id": 7, "colors": ["gelb"]}, "chip_revealed": True},
                          {"id": 2, "bonus_chip": {"id": 1, "colors": ["rot"]}, "chip_revealed": False}],
            "bonus_chip_pool_order_exact": [2, 3], "hidden_bonus_chip_kinds": kinds}


COLORS_OF = {1: ["rot"], 2: ["rot"], 3: ["blau", "rot"], 7: ["gelb"]}


class ChipProbabilityInputProbeTest(unittest.TestCase):
    def test_kind_index_matches_the_engine_order(self):
        self.assertEqual([probe.kind_index([c]) for c in probe.COLORS], [0, 1, 2, 3, 4])
        self.assertEqual(probe.kind_index(["blau", "gelb"]), 5)
        self.assertEqual(probe.kind_index(["türkis", "rot"]), 13)
        self.assertEqual(probe.kind_index(["schwarz", "türkis"]), 14)

    def test_variants_keep_the_set_of_chips(self):
        before = state()
        out = probe.variants(before, 0, COLORS_OF)
        self.assertEqual([(n, first) for _, n, first in out], [(1, True), (2, False), (1, False)])
        for s, _, _ in out:
            ids = [f["bonus_chip"]["id"] for f in s["factories"]] + s["bonus_chip_pool_order_exact"]
            self.assertEqual(sorted(ids), [1, 2, 3, 7])
            hidden = [0] * 15
            for cid in s["bonus_chip_pool_order_exact"] + [s["factories"][1]["bonus_chip"]["id"]]:
                hidden[probe.kind_index(COLORS_OF[cid])] += 1
            self.assertEqual(hidden, s["hidden_bonus_chip_kinds"])
        self.assertEqual(before, state())

    def test_distances(self):
        w = np.array([0.5, 0.5])
        d = probe.distances(w, np.array([0.0, 1.0]), 0.6, np.array([[1.0, 0.0], [0.0, 1.0]]), np.array([0.5, 0.5]))
        self.assertAlmostEqual(d["value_soft"], 0.1)
        self.assertAlmostEqual(d["value_guess"], 0.5)
        self.assertAlmostEqual(d["policy_soft"], 0.0)
        self.assertAlmostEqual(d["policy_guess"], 0.5)

    def test_verdict_needs_every_arm(self):
        good, bad = {"ci95": [0.1, 0.2]}, {"ci95": [0.1, 0.5]}
        fine = {"value_ratio": good, "policy_ratio": good}
        self.assertEqual(probe.verdict({"open": fine, "hand": fine}), "Eingang reicht ohne Training")
        self.assertEqual(probe.verdict({"open": fine, "hand": {"value_ratio": good, "policy_ratio": bad}}), "Training noetig")


if __name__ == "__main__":
    unittest.main()
