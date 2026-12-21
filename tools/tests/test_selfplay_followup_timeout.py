# -*- coding: utf-8 -*-
"""Not-Deckel des Chunks: Formel ohne feste Klammer, waechst mit Folgepartien (Blatt-Stichprobe, Ausflug).

Anlass: die feste 450-s-Klammer beendete Chunks mit Fortschritt (PREREG_entity_g4_experiment_plan.md par.7 Nr. 13);
vorher riss der Einpass-Ausflugs-Chunk sie (par.11d Nr. 9). Ohne beide Folgepartie-Knoepfe bleibt der Deckel gleich.
"""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2]))
import selfplay_worker  # noqa: E402
from selfplay_worker import (MIN_CHUNK_TIMEOUT_SECS, _chunk_timeout_secs,  # noqa: E402
                             _scale_timeout_for_followups)


class ChunkTimeoutTest(unittest.TestCase):
    def test_no_fixed_upper_clamp(self):
        # 50 Partien, 10 Threads, 565 Sims, Netzpfad: 5 Wellen x 169 s x 5 = 4.225 s, nicht 450 s.
        self.assertEqual(_chunk_timeout_secs(50, 10, 565, False), 4225)
        self.assertFalse(hasattr(selfplay_worker, "MAX_CHUNK_TIMEOUT_SECS"))

    def test_lower_bound_kept(self):
        # Kleinste Partie-Grenze 30 s mal Faktor 5 = 150 s, ueber der Untergrenze.
        self.assertEqual(_chunk_timeout_secs(1, 10, 10, False), 150)
        self.assertGreaterEqual(_chunk_timeout_secs(1, 10, 10, False), MIN_CHUNK_TIMEOUT_SECS)

    def test_scales_with_chunk_size(self):
        self.assertEqual(_chunk_timeout_secs(25, 10, 565, False), 3 * 169 * 5)


class FollowupTimeoutTest(unittest.TestCase):
    def test_default_unchanged(self):
        self.assertEqual(_scale_timeout_for_followups(4225, 0, 0.0), 4225)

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
