# -*- coding: utf-8 -*-
"""Test der reinen Bausteine von tools/probes/value_head_buildup.py an kleinen, von Hand
nachrechenbaren Brettern."""
import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "probes"))

import value_head_buildup as vb  # noqa: E402


def space(typ="NORMAL", color="rot", filled=None, locked=False):
    return {"type": typ, "color": color, "filled": filled, "locked": locked}


def player(slots, lines=()):
    """slots: {(sr, sc): [4 Felder]}; lines: {reihe: (anzahl, farbe)}."""
    grid = [[{"spaces": slots[(r, c)]} if (r, c) in slots else None for c in range(3)] for r in range(3)]
    lines = dict(lines)
    return {"dome_grid": grid,
            "pattern_lines": [{"tiles": ["x"] * lines.get(i, (0, None))[0], "capacity": i + 1,
                               "color": lines.get(i, (0, None))[1]} for i in range(6)]}


class BoardMeasures(unittest.TestCase):
    def test_single_plate(self):
        # Platte oben links: Feld (0,0) belegt, (0,1) offen rot, (1,0) offen blau, (1,1) Spezial gesperrt.
        plate = [space(filled="rot"), space(color="rot"), space(color="blau"),
                 space("SPECIAL", None, locked=True)]
        p = player({(0, 0): plate}, {1: (1, "blau"), 0: (0, None)})
        m = vb.measures_from_board(*vb.board_from_state_player(p), [(0, 1, None), (1, 2, "blau")])
        self.assertEqual(m, {"connected": 0, "open_h": 1, "open_v": 1, "anchored_lines": 1, "stones": 1})

    def test_anchored_needs_colour_and_neighbour(self):
        plate = [space(filled="rot"), space(color="rot"), space(color="blau"),
                 space("SPECIAL", None, locked=True)]
        board = vb.board_from_state_player(player({(0, 0): plate}))
        # falsche Farbe in Reihe 2: kein Anschluss; volle Reihe zaehlt nicht
        self.assertEqual(vb.measures_from_board(*board, [(0, 1, None), (1, 2, "gelb")])["anchored_lines"], 0)
        self.assertEqual(vb.measures_from_board(*board, [(1, 1, "rot"), (2, 2, "blau")])["anchored_lines"], 0)

    def test_connected_counts_stones_with_neighbour(self):
        # (1,1), (1,2) waagrecht verbunden ueber die Slot-Grenze; (3,4) allein.
        a = [space(), space(), space(), space(filled="rot")]
        b = [space(), space(), space(filled="rot"), space()]
        c = [space(), space(), space(filled="rot"), space()]
        p = player({(0, 0): a, (0, 1): b, (1, 2): c})
        m = vb.measures_from_board(*vb.board_from_state_player(p), [])
        self.assertEqual((m["connected"], m["stones"]), (2, 3))

    def test_difference_from_perspective(self):
        a = [space(filled="rot"), space(filled="rot"), space(), space()]
        state = {"players": [player({(0, 0): a}), player({})]}
        self.assertEqual(vb.measures_from_state(state, 0)["connected"], 2)
        self.assertEqual(vb.measures_from_state(state, 1)["connected"], -2)


class RoundEnds(unittest.TestCase):
    def test_first_tiling_and_next_round(self):
        def rec(rnd, phase, game="g"):
            return {"game_id": game, "state": {"round": rnd, "phase": phase}}
        recs = [rec(1, "drafting"), rec(1, "tiling"), rec(1, "tiling"), rec(2, "drafting"),
                rec(2, "drafting"), rec(2, "tiling"), rec(1, "tiling", "h")]
        self.assertEqual(vb.round_end_records(recs), [(1, 1, 3)])


class Regression(unittest.TestCase):
    def test_slope_recovered_with_controls(self):
        rng = np.random.default_rng(1)
        n = 600
        x, pred, now = rng.normal(size=n), rng.normal(size=n), rng.normal(size=n)
        y = 2.0 * x + 0.5 * pred - 1.0 * now + rng.normal(scale=0.01, size=n)
        rep = vb.slope_report(y, x, pred, now, np.arange(n) // 10, np.zeros(n))
        self.assertAlmostEqual(rep["slope"], 2.0, places=2)
        self.assertEqual(rep["files"], 60)

    def test_composite_has_unit_sd(self):
        rng = np.random.default_rng(2)
        diffs = {m: rng.integers(-3, 4, size=200).astype(float) for m in vb.MEASURES}
        self.assertAlmostEqual(float(vb.composite(diffs, np.zeros(200)).std()), 1.0, places=9)


class Reconstruction(unittest.TestCase):
    def test_order_resolved_by_scoring_text(self):
        # Zeile 0, Slot 0: beide Felder am Ende belegt. Erst (0,1) allein gegen (1,1)? Die Texte
        # erzwingen: Runde 1 Feld in Zeile 1 rechts, Runde 2 Zeile 0 rechts (vertikal), dann links.
        final = np.zeros((6, 6), dtype=bool)
        final[0, 0] = final[0, 1] = final[1, 1] = True
        events = [(1, 1, 0, "alleinstehend"), (2, 0, 0, "2 vertikal"), (3, 0, 0, "2 horizontal")]
        placed = vb.reconstruct_boards(events, final, np.zeros((6, 6), dtype=bool))
        self.assertEqual(placed, [(1, 1, 1), (2, 0, 1), (3, 0, 0)])

    def test_impossible_text_gives_none(self):
        final = np.zeros((6, 6), dtype=bool)
        final[0, 0] = True
        self.assertIsNone(vb.reconstruct_boards([(1, 0, 0, "2 horizontal")], final, np.zeros((6, 6), dtype=bool)))


if __name__ == "__main__":
    unittest.main()
