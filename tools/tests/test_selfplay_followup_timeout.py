# -*- coding: utf-8 -*-
"""Not-Deckel des Chunks waechst mit Folgepartien im selben Faden (Blatt-Stichprobe, Ausflug).

Anlass: der Einpass-Ausflugs-Chunk (50 Haupt- plus 50 Ausflugspartien) riss den 450-s-Deckel
(PREREG_entity_g4_experiment_plan.md par.11d Nr. 9). Ohne beide Knoepfe bleibt der Deckel bitgleich.
"""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
from selfplay_worker import MAX_CHUNK_TIMEOUT_SECS, _scale_timeout_for_followups  # noqa: E402


class FollowupTimeoutTest(unittest.TestCase):
    def test_default_unchanged(self):
        self.assertEqual(_scale_timeout_for_followups(MAX_CHUNK_TIMEOUT_SECS, 0, 0.0), MAX_CHUNK_TIMEOUT_SECS)

    def test_excursion_doubles_at_prob_one(self):
        self.assertEqual(_scale_timeout_for_followups(450, 0, 1.0), 900)

    def test_excursion_partial_prob_rounds_to_int(self):
        out = _scale_timeout_for_followups(450, 0, 0.25)
        self.assertIsInstance(out, int)
        self.assertEqual(out, 562)

    def test_leaf_sample_unchanged_form(self):
        self.assertEqual(_scale_timeout_for_followups(450, 2, 0.0), 1350)


if __name__ == "__main__":
    unittest.main()
