# -*- coding: utf-8 -*-
"""Tests fuer tools/probes/search_prior_divergence_map.py an Handbeispielen.

Kein Netz, kein Cache: nur die reinen Bausteine (Index-Rekonstruktion samt Abnahme an der
Weg-C-Stelle, Weg-C-Ziehgewicht, Kandidatenzahl, Anreicherung, KL-Momente, Massenanteil,
gewichtete AUC). PREREG_search_prior_divergence_map.md par.5.

Stil unittest (pre-commit-Hook laeuft `unittest discover`).
"""
import math
import os
import sys
import unittest

import numpy as np

_ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
sys.path.insert(0, os.path.join(_ROOT, "tools", "probes"))

import search_prior_divergence_map as m  # noqa: E402


def _rec(gid, rnd, phase="drafting", **extra):
    r = {"game_id": gid, "state": {"phase": phase, "round": rnd}}
    r.update(extra)
    return r


class AnnotateGamesTest(unittest.TestCase):
    def test_index_resets_per_round_and_skips_start(self):
        # Startsetzung der Handregel-Seite: Phase "drafting", KEIN start_by_search, nur
        # `is_start` an der Policy-Aktion (Befund Probe-Chunk 2026-12-22, par.5)
        hand_start = _rec("a", 1, policy=[{"action": {"type": "dome", "is_start": True}, "prob": 1.0}])
        recs = [_rec("a", 1, start_by_search=True), hand_start,
                _rec("a", 1), _rec("a", 1), _rec("a", 2),
                _rec("a", 2, deviation={"source": "wegc", "rel": 0, "round": 2, "index": 2, "move": 4}),
                _rec("a", 3, phase="scoring")]
        ann, counts = m.annotate_games(recs)
        self.assertIsNone(ann[0])
        self.assertIsNone(ann[1])
        self.assertEqual([ann[i]["index"] for i in (2, 3, 4, 5)], [1, 2, 1, 2])
        self.assertEqual([ann[i]["move"] for i in (2, 3, 4, 5)], [1, 2, 3, 4])
        self.assertTrue(ann[5]["wegc_site"])
        self.assertEqual(counts["wegc_site_index_ok"], 1)
        self.assertNotIn("wegc_site_index_mismatch", counts)
        self.assertIsNone(ann[6])

    def test_dice_place_does_not_advance_index(self):
        recs = [_rec("a", 1), _rec("a", 1, dice_trigger=True), _rec("a", 1, dice_place=True),
                _rec("a", 1, deviation={"source": "wegc", "rel": 0, "round": 1, "index": 3, "move": 3})]
        ann, counts = m.annotate_games(recs)
        self.assertIsNone(ann[2])
        self.assertEqual(ann[3]["index"], 3)
        self.assertEqual(counts["dice_place_records"], 1)
        self.assertEqual(counts["wegc_site_index_ok"], 1)

    def test_mismatch_and_excursion_games(self):
        recs = [_rec("a", 1, deviation={"source": "wegc", "rel": 0, "round": 1, "index": 3, "move": 1}),
                _rec("x", 1, excursion_branch={"main_game_id": "a"}),
                _rec("b", 1, excursion_branch_site=True)]
        ann, counts = m.annotate_games(recs)
        self.assertEqual(counts["wegc_site_index_mismatch"], 1)
        self.assertIsNone(ann[1])
        self.assertEqual(counts["excursion_records"], 1)
        self.assertTrue(ann[2]["branch_site"])
        self.assertNotEqual(ann[0]["game"], ann[2]["game"])


class WeightsTest(unittest.TestCase):
    def test_wegc_draw_weight_sums_to_one(self):
        total = sum(m.wegc_draw_weight(r, i) for r in range(1, 6) for i in range(1, 400))
        self.assertAlmostEqual(total, 1.0, places=9)
        self.assertEqual(m.wegc_draw_weight(5, 1), 0.0)
        lam = m.DEVIATE_DECAY[0]
        mass = m.DEVIATE_ROUND_MASS[0] / sum(m.DEVIATE_ROUND_MASS)
        self.assertAlmostEqual(m.wegc_draw_weight(1, 1), mass * (1 - math.exp(-lam)))

    def test_candidates(self):
        self.assertEqual(m.deviation_candidates(2), 1)
        self.assertEqual(m.deviation_candidates(4), 3)
        self.assertEqual(m.deviation_candidates(30), 6)


class StatsTest(unittest.TestCase):
    def test_boot_ratio_point(self):
        num, num_n = np.array([2.0, 4.0]), np.array([1.0, 1.0])
        den, den_n = np.array([3.0, 3.0]), np.array([3.0, 3.0])
        draws = np.array([[0, 1], [1, 1]])
        r = m.boot_ratio(num, num_n, den, den_n, draws)
        self.assertAlmostEqual(r["value"], 3.0)
        self.assertEqual(r["n_draws_valid"], 2)

    def test_kl_moment_ratio(self):
        kl = np.array([1.0, 3.0])
        s1, s2, n = kl, kl ** 2, np.ones(2)
        r = m.kl_moment_ratio(s1, s2, n, np.array([[0, 1]]))
        self.assertAlmostEqual(r["value"], (10 / 2) / (2 ** 2))

    def test_top_share(self):
        kl = np.array([6.0, 3.0, 1.0, 0.0])
        self.assertAlmostEqual(m.top_share_weighted(kl, np.ones(4), 0.25), 0.6)
        self.assertAlmostEqual(m.top_share_weighted(kl, np.ones(4), 0.50), 0.9)
        # Gewichte 2,1,1,0: Gesamtmasse 2*6+3+1 = 16, obere 25 % = 1 Gewichtseinheit der 6
        self.assertAlmostEqual(m.top_share_weighted(kl, np.array([2.0, 1, 1, 0]), 0.25), 6.0 / 16.0)

    def test_gini_extremes(self):
        self.assertAlmostEqual(m.gini(np.ones(10)), 0.0)
        self.assertAlmostEqual(m.gini(np.array([0, 0, 0, 1.0])), 0.75)

    def test_weighted_auc(self):
        score = np.array([0.1, 0.4, 0.4, 0.8])
        label = np.array([0.0, 1.0, 0.0, 1.0])
        uniq, grp = np.unique(score, return_inverse=True)
        # Paare (pos, neg): (0.4,0.1)=1, (0.4,0.4)=0.5, (0.8,0.1)=1, (0.8,0.4)=1 -> 3.5/4
        self.assertAlmostEqual(m.weighted_auc(grp, len(uniq), label, np.ones(4)), 3.5 / 4)
        w = np.array([1.0, 1.0, 0.0, 1.0])
        self.assertAlmostEqual(m.weighted_auc(grp, len(uniq), label, w), 1.0)

    def test_logistic_separates(self):
        x = np.column_stack([np.ones(200), np.linspace(-3, 3, 200)])
        y = (x[:, 1] > 0).astype(float)
        beta = m.fit_logistic(x, y, l2=1.0)
        self.assertGreater(beta[1], 0)


if __name__ == "__main__":
    unittest.main()
