# -*- coding: utf-8 -*-
"""Test der reinen Bausteine von tools/probes/line_points_probe.py an von Hand nachrechenbaren Faellen."""
import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "probes"))

import line_points_probe as pp  # noqa: E402


def grid(cells):
    """dome_grid 3x3 mit allen Platten, gefuellt an den Rasterfeldern `cells`."""
    g = [[{"spaces": [{"filled": None, "type": "NORMAL"} for _ in range(4)]} for _ in range(3)] for _ in range(3)]
    for r, c in cells:
        g[r // 2][c // 2]["spaces"][(r % 2) * 2 + c % 2]["filled"] = "rot"
    return g


def record(player, cells0, cells1=()):
    return {"player": player, "state": {"round": 1, "players": [{"dome_grid": grid(cells0)},
                                                                {"dome_grid": grid(cells1)}]}}


class FuturePoints(unittest.TestCase):
    def test_vertical_run_counts_for_column_from_both_views(self):
        # Spieler 0 legt (0,0): Einzelstein, keine Linienpunkte. Dann (1,0): senkrechter Lauf 2 -> Spalte 0.
        recs = [record(0, []), record(1, [(0, 0)]), record(0, [(0, 0), (1, 0)])]
        f = pp.future_line_points(recs)
        self.assertEqual(f[:, 0].tolist(), [2, 0, 0])        # eigene Spalte 0 aus Sicht Spieler 0
        self.assertEqual(f[1, 12], 2)                        # Gegner-Spalte 0 aus Sicht Spieler 1
        self.assertEqual(int(f.sum()), 4)

    def test_horizontal_run_counts_for_row(self):
        recs = [record(0, [(2, 1)]), record(0, [(2, 1), (2, 2)]), record(0, [(2, 1), (2, 2), (2, 3)])]
        f = pp.future_line_points(recs)
        self.assertEqual(f[:, 6 + 2].tolist(), [5, 3, 0])    # Zeile 2: Lauf 2, dann Lauf 3


class Tables(unittest.TestCase):
    def test_keys_are_distinct_per_round_line_and_fill(self):
        rounds = np.array([1, 4])
        cur = np.zeros((2, 24), dtype=np.int64)
        cur[1] = 6
        for by_line, size in ((False, 112), (True, 672)):
            k = pp.line_keys(rounds, cur, by_line)
            self.assertEqual((int(k.min()), int(k.max())), (0, size - 1))
        self.assertEqual(len(np.unique(pp.line_keys(rounds, cur, True))), 48)

    def test_mean_table_and_empty_cell(self):
        keys = np.array([[0, 0], [1, 1]])
        t = pp.fit_mean_table(keys, np.array([[2.0, 4.0], [10.0, 10.0]]), 3)
        self.assertEqual(t.tolist(), [3.0, 10.0, 6.5])

    def test_rate_table_uses_mask(self):
        keys = np.array([[0, 0, 0]])
        t = pp.fit_rate_table(keys, np.array([[1.0, 1.0, 0.0]]), np.array([[True, False, True]]), 1)
        self.assertAlmostEqual(float(t[0]), 2 / 4)


if __name__ == "__main__":
    unittest.main()
