"""Wer beginnt in den Partien des Referees gegen eingefrorene Artefakte (`frozen_referee_match.seating`)."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from frozen_referee_match import seating


class SeatingTest(unittest.TestCase):
    def test_paired_rule_lets_each_side_start_once_per_pair(self):
        for pair in range(20):
            first, second = seating(2 * pair, "paired"), seating(2 * pair + 1, "paired")
            self.assertNotEqual(first[1], second[1])
            self.assertEqual({f == b for f, b in (first, second)}, {True, False})
        self.assertEqual({seating(2 * pair, "paired")[0] for pair in range(2)}, {0, 1})

    def test_side_a_rule_keeps_the_old_order(self):
        self.assertEqual([seating(i, "side_a") for i in range(4)], [(0, 0), (1, 1), (0, 0), (1, 1)])


if __name__ == "__main__":
    unittest.main()
