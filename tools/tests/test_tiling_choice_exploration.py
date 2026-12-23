# -*- coding: utf-8 -*-
"""Reine Funktionen von tools/probes/tiling_choice_exploration.py (evaluations/PREREG_tiling_choice_exploration.md)."""
import os
import random
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "probes"))
import tiling_choice_exploration as tce  # noqa: E402


class TilingChoiceExplorationTest(unittest.TestCase):
    def test_parse_step(self):
        self.assertEqual(tce.parse_step("Place(TilingAction { pattern_row: 1, slot_row: 0, slot_col: 2, space_index: 3 })"),
                         ("place", 1, 0, 2, 3))
        self.assertEqual(tce.parse_step("Chips { row: 4, chips: [0, 2] }"), ("chips", 4, [0, 2]))
        self.assertEqual(tce.parse_step("End"), ("end",))
        with self.assertRaises(ValueError):
            tce.parse_step("Place(?)")

    def test_pick_completions(self):
        rng = random.Random(1)
        self.assertEqual(tce.pick_completions([0.50, 0.60, 0.59, 0.20], rng), {"F": 1, "T": 2, "R": 0})
        self.assertEqual(tce.pick_completions([0.6, 0.6], rng), {"F": 0, "T": 1})  # Gleichstand: der zuerst gefundene
        self.assertEqual(tce.pick_completions([0.9, 0.1], rng), {"F": 0})

    def test_bias_sign_and_source(self):
        """R spielt gleich gut wie F, Netz B erwartete -0,10: D ist +0,10, unabhaengig vom waehlenden Netz A."""
        row = {"margins": {"F": [5, -5], "R": [3, -1]}, "wp_a": {"F": 0.7, "R": 0.6}, "wp_b": {"F": 0.6, "R": 0.5}}
        d = tce.position_deltas(row, "R")
        self.assertAlmostEqual(d["win"], 0.0)
        self.assertAlmostEqual(d["margin"], 1.0)
        self.assertAlmostEqual(d["bias_b"], 0.1)
        row["wp_a"]["F"] = 0.9
        self.assertAlmostEqual(tce.position_deltas(row, "R")["bias_b"], 0.1)
        self.assertIsNone(tce.position_deltas(row, "T"))

    def test_verdict(self):
        self.assertEqual(tce.verdict((0.025, 0.005, 0.045), -1.0), "BELEGT")
        self.assertEqual(tce.verdict((0.0, -0.02, 0.02), 0.1), "BELEGT")
        self.assertEqual(tce.verdict((0.005, -0.015, 0.025), -1.0), "WIDERLEGT")
        self.assertEqual(tce.verdict((0.015, 0.001, 0.029), -1.0), "WIDERLEGT")
        self.assertEqual(tce.verdict((0.02, -0.01, 0.05), -1.0), "UNENTSCHIEDEN")


if __name__ == "__main__":
    unittest.main()
