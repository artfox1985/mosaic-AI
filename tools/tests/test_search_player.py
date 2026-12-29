"""Waechter fuer `search_player.py`: der Zufall je Entscheid ist der der Engine, auch auf einer frischen Kopie."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))

import search_player as sp  # noqa: E402


class SeedTest(unittest.TestCase):
    def test_copy_draws_the_randomness_of_the_decision(self):
        for game_seed in (0, 77, 999_999, 2**63 - 1):
            for decision in (1, 2, 5, 90):
                copy = sp.copy_seed(game_seed, decision)
                self.assertTrue(0 <= copy < 2**64)
                self.assertEqual(sp.derive_search_seed(copy, 1), sp.derive_search_seed(game_seed, decision))

    def test_first_decision_needs_no_other_seed(self):
        self.assertEqual(sp.copy_seed(77, 1), 77)


if __name__ == "__main__":
    unittest.main()
