# -*- coding: utf-8 -*-
"""Test der reinen Bausteine von tools/probes/line_completion_probe.py an von Hand nachrechenbaren
Faellen."""
import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "probes"))

import line_completion_probe as lp  # noqa: E402


def board(cells):
    b = np.zeros((6, 6), dtype=bool)
    for r, c in cells:
        b[r, c] = True
    return b


def player_state(col_fill, row_fill, score=5):
    return {"score": score, "score_geo": {"col_fill": col_fill, "row_fill": row_fill},
            "dome_grid": [[None] * 3 for _ in range(3)]}


def record(rnd, player, cols0, cols1=None):
    zero = [0] * 6
    return {"player": player, "state": {"round": rnd, "players": [player_state(cols0, zero),
                                                                  player_state(cols1 or zero, zero)]}}


class PlacementPoints(unittest.TestCase):
    def test_lone_stone_is_one_point_outside_lines(self):
        pts = lp.placement_points(board([]), board([(2, 3)]), board([]))
        self.assertEqual((pts["lone"], int(pts["row"].sum()), int(pts["col"].sum())), (1, 0, 0))

    def test_runs_go_to_row_and_column(self):
        # (1,1) liegt; neu (1,2) -> 2 waagrecht in Zeile 1; neu (2,2) -> 2 senkrecht in Spalte 2.
        pts = lp.placement_points(board([(1, 1)]), board([(1, 1), (1, 2), (2, 2)]), board([]))
        self.assertEqual(pts["row"].tolist(), [0, 2, 0, 0, 0, 0])
        self.assertEqual(pts["col"].tolist(), [0, 0, 2, 0, 0, 0])
        self.assertEqual(pts["lone"], 0)

    def test_top_down_order_decides_points(self):
        # zwei neue Steine uebereinander: der obere liegt zuerst allein (1), der untere zaehlt 2 senkrecht.
        pts = lp.placement_points(board([]), board([(0, 0), (1, 0)]), board([]))
        self.assertEqual((pts["lone"], pts["col"].tolist()[0]), (1, 2))

    def test_special_pays_its_row_and_counts_for_later_stones(self):
        # Platte oben links: (0,0), (0,1) liegen, neu (1,0) schliesst sie; Spezialfeld (1,1) zahlt Zeile 2.
        # Danach neu (2,1): senkrecht (0,1)-(1,1)-(2,1) = 3 in Spalte 1; (1,0) zaehlt 2 senkrecht in Spalte 0.
        special = board([(1, 1)])
        before = board([(0, 0), (0, 1)])
        after = board([(0, 0), (0, 1), (1, 0), (1, 1), (2, 1)])
        pts = lp.placement_points(before, after, special)
        self.assertEqual(pts["special"], 2)
        self.assertEqual(pts["col"].tolist(), [2, 3, 0, 0, 0, 0])
        self.assertEqual(pts["unplaced_special"], 0)


class Labels(unittest.TestCase):
    def test_final_and_next_round_boards(self):
        recs = [record(1, 0, [1, 0, 0, 0, 0, 0]), record(2, 1, [2, 0, 0, 0, 0, 0]),
                record(3, 0, [6, 0, 0, 0, 0, 0]), record(4, 0, [6, 6, 0, 0, 0, 0])]
        cur, fin, nxt = lp.game_labels(recs)
        self.assertEqual(cur[0, 0], 1)
        self.assertEqual(fin[0, :2].tolist(), [6, 6])        # Endbrett = letzter Record
        self.assertEqual(nxt[0, :2].tolist(), [6, 0])        # Ende Runde 2 = erster Record der Runde 3
        self.assertEqual(nxt[2, :2].tolist(), [6, 6])        # Runde 3: Runde 5 fehlt, also Endbrett
        self.assertEqual(cur[1, 12], 2)                      # Sicht Spieler 1: Spieler 0 ist der Gegner


class Measures(unittest.TestCase):
    def test_table_is_smoothed_frequency(self):
        rounds = np.array([1, 1, 1])
        cur = np.zeros((3, 24), dtype=np.int64)
        y = np.zeros((3, 24))
        y[:2, 0] = 1
        table = lp.fit_table(lp.table_keys(rounds, cur), y, np.ones((3, 24), dtype=bool))
        # Zelle Runde 1, Block 0, Fuellstand 0: 18 Beobachtungen (3 Zustaende x 6 Linien), 2 Treffer
        self.assertAlmostEqual(table[0], 3.0 / 20.0)

    def test_auc(self):
        self.assertAlmostEqual(lp.auc(np.array([0.1, 0.4, 0.35, 0.8]), np.array([0, 0, 1, 1])), 0.75)
        self.assertAlmostEqual(lp.auc(np.array([0.5, 0.5]), np.array([0, 1])), 0.5)

    def test_read_rule(self):
        g = lambda gain, lo: {"gain": gain, "ci95": [lo, gain + 1]}
        self.assertEqual(lp.read_rule(g(0.10, 0.05), g(0.11, 0.06)), "Rumpf kennt es")
        self.assertEqual(lp.read_rule(g(0.10, 0.05), g(0.20, 0.15)), "im Rumpf, aber nicht linear lesbar")
        self.assertEqual(lp.read_rule(g(0.00, -0.01), g(0.00, -0.01)), "Rumpf kennt es nicht")


if __name__ == "__main__":
    unittest.main()
