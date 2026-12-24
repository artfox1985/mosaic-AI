# -*- coding: utf-8 -*-
"""`tools/build_line_parts.py` (PREREG_entity_line_parts_value_head.md par.3): Ziele je Datei ueber
mehrere Partien, Abnahme gegen den Punktestand, Mittel und Varianz nur ueber Wertzeilen."""
import sys
import unittest
from pathlib import Path

import numpy as np

_ROOT = Path(__file__).resolve().parents[2]
for _p in (_ROOT / "tools", _ROOT / "tools" / "probes", _ROOT / "engine" / "py"):
    sys.path.insert(0, str(_p))

import build_line_parts as blp  # noqa: E402


def grid(cells):
    g = [[{"spaces": [{"filled": None, "type": "NORMAL"} for _ in range(4)]} for _ in range(3)] for _ in range(3)]
    for r, c in cells:
        g[r // 2][c // 2]["spaces"][(r % 2) * 2 + c % 2]["filled"] = "rot"
    return g


def record(game, player, cells0, score0, final=(0, 0), rnd=1):
    return {"game_id": game, "player": player, "scores": list(final),
            "state": {"round": rnd, "players": [{"dome_grid": grid(cells0), "score": score0},
                                              {"dome_grid": grid([]), "score": 5}]}}


class FileTargets(unittest.TestCase):
    def test_two_interleaved_games_and_booked_points(self):
        # Partie a: (0,0) Einzelstein +1, dann (1,0) senkrechter Lauf +2. Partie b: nichts.
        recs = [record("a", 0, [], 5, (8, 5)), record("b", 0, [], 5, (5, 5)),
                record("a", 1, [(0, 0)], 6, (8, 5)), record("a", 0, [(0, 0), (1, 0)], 8, (8, 5)),
                record("b", 1, [], 5, (5, 5))]
        targets, in_round, mismatch = blp.file_targets(recs)
        self.assertEqual(mismatch, 0)
        self.assertTrue(np.array_equal(targets, in_round))             # alles in Runde 1
        self.assertEqual(targets[:, 0].tolist(), [2, 0, 0, 0, 0])      # eigene Spalte 0, Sicht Spieler 0
        self.assertEqual(int(targets[2, 12]), 2)                        # Gegner-Spalte 0, Sicht Spieler 1
        self.assertEqual(int(targets[[1, 4]].sum()), 0)

    def test_wrong_booking_is_counted(self):
        recs = [record("a", 0, [], 5, (9, 5)), record("a", 0, [(0, 0)], 9, (9, 5))]   # +4 statt +1
        self.assertEqual(blp.file_targets(recs)[2], 1)

    def test_round_targets_stop_at_the_round_end(self):
        # Runde 1: (1,0) an (0,0), Lauf +2. Runde 2: (2,0), Lauf +3. Kein Legeschritt ueber die Rundengrenze
        # (das zaehlt die Abnahme als Abweichung, in den Daten kommt es nicht vor).
        one, two, three = [(0, 0)], [(0, 0), (1, 0)], [(0, 0), (1, 0), (2, 0)]
        recs = [record("a", 0, one, 6, (11, 5), rnd=1), record("a", 0, two, 8, (11, 5), rnd=1),
                record("a", 0, two, 8, (11, 5), rnd=2), record("a", 1, three, 11, (11, 5), rnd=2)]
        game, in_round, mismatch = blp.file_targets(recs)
        self.assertEqual(mismatch, 0)
        self.assertEqual(game[:, 0].tolist(), [5, 3, 3, 0])
        self.assertEqual(in_round[:, 0].tolist(), [2, 0, 3, 0])
        self.assertEqual(int(in_round[3, 12]), 0)
        self.assertTrue((in_round <= game).all())

    def test_stats_use_value_rows_only(self):
        t = np.zeros((4, 24), dtype=np.int16)
        t[:, 0] = [0, 2, 4, 100]
        s = blp.target_stats(t, np.array([True, True, True, False]))
        self.assertEqual(s["variance_rows"], 3)
        self.assertAlmostEqual(s["target_mean"][0], 2.0)
        self.assertAlmostEqual(s["target_variance"][0], 8 / 3)


if __name__ == "__main__":
    unittest.main()
