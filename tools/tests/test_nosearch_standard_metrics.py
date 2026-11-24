"""tools/ppo/nosearch_standard_metrics.py: Zeilen-Mapping und Log-Auslese an einer kuenstlichen Partie.

Das Spalten-Mapping und die Rekonstruktion sind Bestand (column_build_structural_probe.py); hier
nur, was das Werkzeug selbst dazubaut: Zeile = 2*sr + si//2, Zugziele, Ueberlauf, Tiling je Runde.
"""
import os
import sys
import unittest

_ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
sys.path.insert(0, os.path.join(_ROOT, "tools", "ppo"))

import nosearch_standard_metrics as nsm  # noqa: E402


class RowFillTest(unittest.TestCase):
    def test_mapping(self):
        # Slot (1, 2): Space 0/1 -> Zeile 2, Space 2/3 -> Zeile 3.
        cells = {(1, 2, 0), (1, 2, 1), (1, 2, 2), (0, 0, 3)}
        self.assertEqual(nsm.row_fill(cells), [0, 1, 2, 1, 0, 0])


class SideMetricsTest(unittest.TestCase):
    def test_log_counts(self):
        log = [
            "[R1] ☀️ P1: 2× Rot von F1 → Reihe 2 [2/2]",
            "[R1] ☀️ P1: 3× Blau von F2 → Reihe 1 [1/1] (+2 Strafleiste)",
            "[R1] ☀️ P1: 1× Gelb von GF → Strafleiste",
            "[R1] ☀️ P2: 1× Gelb von GF → Reihe 3 [1/3]",
            "[R4] 🎯 P1: +5 Pkt (Reihe 2 → Kuppel 0/0 - 5 Felder)",
            "[R5] 🎯 P1: +3 Pkt (Reihe 1 → Kuppel 0/1 - 3 Felder)",
            "[R5] 🏆 P1: Endwertung 4 Pkt → Gesamt: 40 Pkt",
            "[R5]    ⬜ Äußere Felder: 4 Pkt",
            "[R5] 🏆 P2: Endwertung 0 Pkt → Gesamt: 30 Pkt",
        ]
        game = {"names": ["P1", "P2"], "game_seed": 1, "scores": [40, 30], "winner": 0,
                "total_floor": [3, 0], "log": log}
        rec, crit = nsm.side_metrics(game, 0, {})
        self.assertEqual(rec["takes_reihe_2"], 1)
        self.assertEqual(rec["takes_reihe_1"], 1)
        self.assertEqual(rec["takes_strafleiste"], 1)
        self.assertEqual(rec["overflow_events"], 2)
        self.assertEqual(rec["overflow_stones"], 3)
        self.assertEqual(rec["tiling_points_r4"], 5)
        self.assertEqual(rec["tiling_points_r45"], 8)
        self.assertEqual(rec["margin"], 10)
        self.assertEqual(rec["floor_penalty"], 3)
        self.assertEqual(crit, {"Äußere Felder": 4})


if __name__ == "__main__":
    unittest.main()
