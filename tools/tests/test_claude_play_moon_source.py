# -*- coding: utf-8 -*-
"""K11 (PREREG_entity_search_generations.md par.3, Nachtrag Regel-Abgleich).

Aktion C nimmt die obersten Steine der Farbe aus ALLEN Mondbereichen zugleich. Ein Mondzug aus
einer einzelnen Quelle (`gm` = Mondpool der grossen Fabrik, `m1`-`m4` = ein kleiner Mondstapel)
darf von `tools/claude_play.py` nicht an die Engine geschickt werden; `m` (global) schon.
"""
import json
import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
import claude_play as cp  # noqa: E402


class FakeGame:
    """Gerade genug Partie fuer `apply_move`: keine legalen Zuege, Aufrufe werden gesammelt."""

    def __init__(self):
        self.calls = []

    def state_json(self):
        return json.dumps({"valid_moves": []})

    def apply_stone(self, *args):
        self.calls.append(args)


class MoonSourceTest(unittest.TestCase):
    def test_single_source_moon_moves_are_rejected(self):
        for src in ("gm", "m1", "m4"):
            g = FakeGame()
            with self.assertRaises(SystemExit, msg=src):
                cp.apply_move(g, {"me": 0}, f"s {src} rot 2 mond:blau")
            self.assertEqual(g.calls, [], f"{src}: nichts an die Engine geschickt")

    def test_global_moon_move_is_sent_as_action_c(self):
        g = FakeGame()
        cp.apply_move(g, {"me": 0}, "s m rot 2 mond:blau")
        self.assertEqual(len(g.calls), 1)
        source, color, row, factory_id, _moon = g.calls[0]
        self.assertEqual((source, row, factory_id), ("SMALL_FACTORY_MOON", 2, None))
        self.assertEqual(color, cp.parse_color("rot"))


if __name__ == "__main__":
    unittest.main()
