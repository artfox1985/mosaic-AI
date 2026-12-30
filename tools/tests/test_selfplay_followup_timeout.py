# -*- coding: utf-8 -*-
"""Not-Deckel des Chunks: Formel ohne feste Klammer, waechst mit Folgepartien (Blatt-Stichprobe).

Anlass: die feste 450-s-Klammer beendete Chunks mit Fortschritt (PREREG_entity_g4_experiment_plan.md par.7 Nr. 13);
Ohne den Folgepartie-Knopf bleibt der Deckel gleich.
"""
import sys
import unittest
from unittest import mock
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

    def test_threads_beyond_cores_do_not_shorten(self):
        # Grafikkarte: 250 Partien gleichzeitig teilen sich die Kerne. Mit 2 Wellen waeren es 1.200 s gewesen, ein
        # gesunder Chunk braucht rund 1.200 s.
        with mock.patch.object(selfplay_worker.os, "cpu_count", return_value=12):
            self.assertEqual(_chunk_timeout_secs(500, 250, 400, False), 42 * 120 * 5)
            self.assertEqual(_chunk_timeout_secs(500, 10, 400, False), 50 * 120 * 5)

    def test_scales_with_chunk_size(self):
        self.assertEqual(_chunk_timeout_secs(25, 10, 565, False), 3 * 169 * 5)


class FollowupTimeoutTest(unittest.TestCase):
    def test_default_unchanged(self):
        self.assertEqual(_scale_timeout_for_followups(4225, 0), 4225)

    def test_leaf_sample_unchanged_form(self):
        self.assertEqual(_scale_timeout_for_followups(450, 2), 1350)


if __name__ == "__main__":
    unittest.main()
