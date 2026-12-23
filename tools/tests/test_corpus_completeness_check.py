# -*- coding: utf-8 -*-
"""Vollstaendigkeitspruefung: abgeschnittene Partie, Inhalts-Dublette unter anderer game_id."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "probes"))

import corpus_completeness_check as cc  # noqa: E402


def _game(gid: str, mark: int, completed: bool = True) -> list[dict]:
    return [{"game_id": gid, "completed": completed, "state": {"round": r, "mark": mark}} for r in (1, 5)]


class CompletenessTest(unittest.TestCase):
    def test_cut_game_is_listed(self):
        res = cc.summarize({"a.pkl": cc.scan_games(_game("g1", 1) + _game("g2", 2, completed=False))})
        self.assertEqual([x[1] for x in res["unvollstaendig"]], ["g2"])
        self.assertEqual(res["dateien_nicht_10_partien"], {"a.pkl": 2})

    def test_replayed_copy_is_found_despite_new_game_id(self):
        res = cc.summarize({"a.pkl": cc.scan_games(_game("g1", 1)), "b.pkl": cc.scan_games(_game("replay", 1) + _game("g3", 3))})
        self.assertEqual(len(res["inhalts_dubletten"]), 1)
        self.assertEqual(res["game_id_in_mehreren_dateien"], [])


if __name__ == "__main__":
    unittest.main()
