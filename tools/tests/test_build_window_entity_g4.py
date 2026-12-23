# -*- coding: utf-8 -*-
"""Fensterbauer g4: Reihenfolge ueber einen fortgesetzten Lauf, Ueberhang und Luecke (ohne Korpusdateien)."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import build_window_entity_g4 as bw  # noqa: E402


def _name(stamp: str, game: int) -> str:
    return f"selfplay_g3-b31s1-policy_{stamp}_g{game}.pkl"


class GeneratorScanTest(unittest.TestCase):
    GAMES = {"g3-b31s1-policy": 40}

    def test_resumed_run_keeps_generation_order(self):
        names = [_name("20261221_1343", 10), _name("20261221_0900", 20), _name("20261221_1343", 20), _name("20261221_0900", 10)]
        found, problems, notes = bw.generator_scan(self.GAMES, 10, names)
        self.assertEqual((problems, notes), ([], []))
        self.assertEqual([g for g, _ in found["g3-b31s1-policy"]], [10, 20, 30, 40])
        self.assertEqual([n for _, n in found["g3-b31s1-policy"]],
                         [_name("20261221_0900", 10), _name("20261221_0900", 20), _name("20261221_1343", 10), _name("20261221_1343", 20)])

    def test_surplus_is_left_out_and_reported(self):
        names = [_name("20261221_0900", g) for g in (10, 20, 30, 40, 50)]
        found, problems, notes = bw.generator_scan(self.GAMES, 10, names)
        self.assertEqual(problems, [])
        self.assertEqual(len(found["g3-b31s1-policy"]), 4)
        self.assertIn("_g50.pkl", notes[0])

    def test_missing_file_is_incomplete_and_old_stamps_do_not_count(self):
        names = [_name("20261221_0900", g) for g in (10, 20, 30)] + [_name("20261220_1600", 40)]
        _, problems, _ = bw.generator_scan(self.GAMES, 10, names)
        self.assertEqual(len(problems), 1)


if __name__ == "__main__":
    unittest.main()
