# -*- coding: utf-8 -*-
"""Altbestand des g5-Fensters: Reihenfolge, Val-Ausschluss, fehlende Dateien (ohne Korpusdateien)."""
import sys
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import build_window_entity_g5 as bw  # noqa: E402


def _name(cls: str, stamp: str, game: int) -> str:
    return f"selfplay_{cls}_{stamp}_g{game}.pkl"


class SelectLegacyTest(unittest.TestCase):
    G2 = "g2-b90s1-policy"

    def setUp(self):
        patcher = mock.patch.object(bw, "LEGACY_GAMES", {bw.G3_CLASS: 20, self.G2: 10})
        patcher.start()
        self.addCleanup(patcher.stop)
        self.g3 = [_name(bw.G3_CLASS, "20261223_0900", 10), _name(bw.G3_CLASS, "20261223_0342", 100),
                   _name(bw.G3_CLASS, "20261223_0342", 20)]
        self.g2 = [_name(self.G2, "20261212_1201", 20), _name(self.G2, "20261212_1201", 10)]

    def test_stamp_then_game_order_and_g4_order(self):
        self.assertEqual(bw.select_legacy(self.g3 + self.g2, self.g2, set()), [self.g3[2], self.g3[1], self.g2[0]])

    def test_val_files_are_skipped(self):
        got = bw.select_legacy(self.g3 + self.g2, self.g2, {self.g3[2], self.g2[0]})
        self.assertEqual(got, [self.g3[1], self.g3[0], self.g2[1]])

    def test_too_few_or_missing_files_stop(self):
        with self.assertRaises(SystemExit):
            bw.select_legacy(self.g3[:1] + self.g2, self.g2, set())
        with self.assertRaises(SystemExit):
            bw.select_legacy(self.g3, self.g2, set())


if __name__ == "__main__":
    unittest.main()
