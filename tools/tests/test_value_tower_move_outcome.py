# -*- coding: utf-8 -*-
"""Tests fuer tools/probes/value_tower_move_outcome.py (K8b) ohne Engine.

Geprueft: Auswahl der abweichenden Stellungen, gemeinsame Seeds je Stellung, Margin aus Sicht des
Ziehenden (geklemmt und ungeklemmt), Spalten-/Reihen-Kennzahlen, gepaarte Differenz d mit
Ausschluss fehlerhafter oder abgebrochener Paare, Zusammenfassung je Runde mit Stellungs-Block-SE.
Stil unittest (pre-commit-Hook laeuft `unittest discover`).
"""
import math
import os
import sys
import unittest

_ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
sys.path.insert(0, os.path.join(_ROOT, "tools", "probes"))

import value_tower_move_outcome as vo  # noqa: E402


def _k8a_row(pos, ab, aa, rnd=1):
    return {"pos": pos, "round": rnd, "file": "f.pkl", "idx": pos, "game_id": f"g{pos}",
            "decision": {"ab": {"differ": ab}, "aa": {"differ": aa}}}


def _sp(scores, unclamped=None, winner=0, completed=True, col=(6, 4, 3, 0, 0, 0), row=(6, 6, 1, 0, 0, 0)):
    return {"scores": list(scores), "scores_unclamped": list(unclamped or scores), "winner": winner,
            "completed": completed, "total_floor": [3, 5], "steps": 50,
            "score_geo": [{"row_fill": list(row), "col_fill": list(col)}, {"row_fill": [0] * 6, "col_fill": [0] * 6}]}


class SelectionAndSeeds(unittest.TestCase):
    def test_select_only_differing_sorted_and_limited(self):
        rows = [_k8a_row(3, True, False), _k8a_row(1, True, True), _k8a_row(2, False, True)]
        self.assertEqual([r["pos"] for r in vo.select_positions(rows, "ab")], [1, 3])
        self.assertEqual([r["pos"] for r in vo.select_positions(rows, "aa")], [1, 2])
        self.assertEqual([r["pos"] for r in vo.select_positions(rows, "ab", 1)], [1])

    def test_seeds_shared_deterministic_and_distinct(self):
        s1 = vo.playout_seeds(7, "f.pkl:3", 4)
        self.assertEqual(s1, vo.playout_seeds(7, "f.pkl:3", 4))
        self.assertEqual(len(set(s1)), 4)
        self.assertNotEqual(s1, vo.playout_seeds(7, "f.pkl:4", 4))
        self.assertTrue(all(0 <= s < 2 ** 64 for s in s1))


class Playouts(unittest.TestCase):
    def test_margin_from_mover_view(self):
        sp = _sp((30, 20), unclamped=(30, -4))
        self.assertEqual(vo.margin(sp, 0), 10.0)
        self.assertEqual(vo.margin(sp, 1), -10.0)
        self.assertEqual(vo.margin(sp, 1, "scores_unclamped"), -34.0)

    def test_compact_playout_geometry_and_plates(self):
        c = vo.compact_playout(_sp((30, 20)), 0, {"platten": 7, "je_kriterium": {"Eckplatten": 3}})
        self.assertEqual(c["volle_spalten"], 1)
        self.assertEqual(c["max_hoehe"], 6)
        self.assertEqual((c["spalten_ge3"], c["spalten_ge4"]), (3, 2))
        self.assertEqual(c["volle_reihen"], 2)
        self.assertAlmostEqual(c["mittlere_reihenfuellung"], 13 / 6)
        self.assertEqual((c["boden"], c["sieg"], c["punkte"]), (3, 1, 30.0))
        self.assertEqual(c["je_kriterium"], {"Eckplatten": 3})
        self.assertEqual(vo.compact_playout({"error": "x"}, 0, None), {"error": "x"})

    def test_position_row_pairs_by_seed_and_drops_bad_pairs(self):
        a = [vo.compact_playout(_sp(s), 0, None) for s in ((30, 20), (25, 25), (40, 10))]
        b = [vo.compact_playout(_sp(s), 0, None) for s in ((20, 20), (30, 20), (10, 10))]
        b[2] = vo.compact_playout(_sp((10, 10), completed=False), 0, None)
        row = vo.position_row({"pos": 5, "round": 2}, "ab", a, b)
        self.assertEqual(row["n_paare"], 2)
        self.assertEqual(row["n_fehler_oder_abbruch"], 1)
        # (10 - 0) und (0 - 10): Mittel 0
        self.assertAlmostEqual(row["d"], 0.0)
        empty = vo.position_row({"pos": 6, "round": 2}, "ab", [{"error": "e"}], [{"error": "e"}])
        self.assertIsNone(empty["d"])


class Summary(unittest.TestCase):
    def test_summary_mean_and_se_with_position_blocks(self):
        rows = []
        for i, d in enumerate((1.0, 3.0, -1.0, 5.0)):
            arm = [vo.compact_playout(_sp((20 + d, 20)), 0, None)]
            rows.append({"pos": i, "round": 1 + (i % 2), "d": d, "d_unclamped": d, "arm1": arm, "arm2": arm})
        s = vo.summarize(rows)
        g = s["gesamt"]
        self.assertEqual(g["n_stellungen"], 4)
        self.assertAlmostEqual(g["d"]["mittel"], 2.0)
        sd = math.sqrt(sum((x - 2.0) ** 2 for x in (1, 3, -1, 5)) / 3)
        self.assertAlmostEqual(g["d"]["se"], sd / 2)
        self.assertAlmostEqual(g["z"], 2.0 / (sd / 2))
        self.assertEqual(s["R1"]["n_stellungen"], 2)
        self.assertEqual(s["R5"]["n_stellungen"], 0)
        self.assertIsNone(s["R5"]["z"])
        self.assertEqual(g["arm1"]["n_ausspiele"], 4)


if __name__ == "__main__":
    unittest.main()
