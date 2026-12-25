# -*- coding: utf-8 -*-
"""Reine Funktionen von tools/probes/route_discovery.py (evaluations/PREREG_route_discovery.md)."""
import os
import random
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "probes"))
import route_discovery as rd  # noqa: E402


def space(color, filled=None, locked=False):
    return {"color": color, "filled": filled, "locked": locked}


def player():
    """Eine Platte oben links (Reihen 0/1, Spalten 0/1), eine oben Mitte (Spalten 2/3)."""
    left = {"spaces": [space("rot"), space("blau"), space(None), space("gelb", "gelb")]}
    mid = {"spaces": [space("blau"), space("rot"), space("gelb"), space("rot", locked=True)]}
    return {"dome_grid": [[left, mid, None], [None] * 3, [None] * 3]}


def stone(color, row, prior=0.1):
    return {"action": {"type": "stone", "color": color, "row": row}, "prior": prior}


class RouteDiscoveryTest(unittest.TestCase):
    def test_column_targets(self):
        self.assertEqual(rd.column_targets(player(), 0), {0: "rot", 1: None})
        self.assertEqual(rd.column_targets(player(), 1), {0: "blau"})
        self.assertEqual(rd.column_targets(player(), 3), {0: "rot"})
        self.assertEqual(rd.column_targets(player(), 5), {})
        self.assertEqual(rd.filled_in_column(player(), 1), 1)

    def test_conforms(self):
        t = {0: "rot", 1: None}
        self.assertTrue(rd.conforms({"type": "stone", "color": "rot", "row": 0}, t))
        self.assertTrue(rd.conforms({"type": "stone", "color": "blau", "row": 1}, t))
        self.assertFalse(rd.conforms({"type": "stone", "color": "blau", "row": 0}, t))
        self.assertFalse(rd.conforms({"type": "stone", "color": "rot", "row": -1}, t))
        self.assertFalse(rd.conforms({"type": "dome_display"}, t))

    def test_plan_column_is_not_the_nets_own(self):
        kids = [stone("rot", 0, 0.5), stone("gelb", 1, 0.3), stone("blau", 0, 0.01)]
        self.assertEqual(rd.pick_plan_column(player(), kids, random.Random(1)), 2)  # Spalte 0 traegt mehr Prior
        self.assertIsNone(rd.pick_plan_column(player(), kids[:1], random.Random(1)))

    def test_plan_move_veto(self):
        acts = [{"type": "stone", "color": "blau", "row": 3}, {"type": "stone", "color": "rot", "row": 0}]
        self.assertEqual(rd.pick_plan_move(acts, [0.6, 0.5], {0: "rot"}), 1)
        self.assertIsNone(rd.pick_plan_move(acts, [0.6, 0.4], {0: "rot"}))
        self.assertIsNone(rd.pick_plan_move(acts, [0.6, 0.5], {}))

    def test_deltas_and_repeat(self):
        row = {"margins": {"F": [-5, 5], "P": [3, 4]}, "wp_a": {"F": [.5, .5], "P": [.5, .5]},
               "wp_b": {"F": [.6, .6], "P": [.5, .3]}}
        d = rd.deltas(row, "P")
        self.assertAlmostEqual(d["win"], 0.5)
        self.assertAlmostEqual(d["margin"], 3.5)
        self.assertAlmostEqual(d["bias_b"], 0.7)
        self.assertEqual(rd.repeat_values(row, "P"), [0.0])  # nur Mischung 0 gewonnen, gelesen wird Mischung 1

    def test_verdict(self):
        def b(m, lo, hi):
            return {"mean": m, "ci95": [lo, hi]}
        self.assertEqual(rd.verdict(b(.03, .01, .05), b(-.1, -.2, 0)), "BELEGT_BREIT")
        self.assertEqual(rd.verdict(b(-.03, -.05, -.01), b(.08, .02, .14)), "BELEGT_PERLEN")
        self.assertEqual(rd.verdict(b(-.01, -.03, .01), b(-.05, -.1, .0)), "WIDERLEGT")
        self.assertEqual(rd.verdict(b(-.01, -.03, .01), b(.03, -.02, .08)), "UNENTSCHIEDEN")


if __name__ == "__main__":
    unittest.main()
