"""Waechter fuer Code-Review 2026-10-02 Befund 20: `tools/arena.py` wertet keine
abgebrochene Partie (`completed: false`), sondern bricht den Lauf laut ab.
"""

import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))

import arena  # noqa: E402


class RejectIncompleteGames(unittest.TestCase):
    def test_only_explicit_false_aborts_the_run(self):
        done = {"scores": [10, 8], "completed": True}
        unmarked = {"scores": [10, 8]}  # altes Wheel ohne Feld: hier nicht gezaehlt
        aborted = {"scores": [3, 1], "completed": False, "abort_reason": "step_limit", "steps": 40}
        arena.reject_incomplete_games([done, unmarked], first_game_index=10, chunk_seed=7)
        with self.assertRaises(RuntimeError) as ctx:
            arena.reject_incomplete_games([done, aborted], first_game_index=10, chunk_seed=7)
        self.assertIn("step_limit", str(ctx.exception))
        self.assertIn("'game_index': 11", str(ctx.exception))


if __name__ == "__main__":
    unittest.main()
