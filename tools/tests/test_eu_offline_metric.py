# -*- coding: utf-8 -*-
"""Offline-Metrik fuer E[u] (evaluations/PREREG_entity_value_target.md par.4l,
`tools/eu_offline_metric.py`).

Festgenagelt:
  1. u(x) = sigmoid(0,25 x) - 0,5: Werte, Symmetrie, Grenzen.
  2. U-Brier mit Stufen-u (+-0,5 nach Vorzeichen) ist exakt der Brier von V_P gegen den
     Ausgang (Herleitung par.4l).
  3. PAV: Ergebnis nicht fallend, Mittelwert erhalten, isotone Daten unveraendert.
  4. E[u] aus einer Punktmasse = u am Punkt (Rest: u(m_now + k), End: u(k)).
  5. RPS einer Punktmasse am Ziel = 0; Zielbereich wie margin_dist.margin_target_bins.
"""
from __future__ import annotations

import math
import sys
import unittest
from pathlib import Path

import numpy as np

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "tools"))
sys.path.insert(0, str(REPO / "engine" / "py"))

import eu_offline_metric as m  # noqa: E402


class UtilityTest(unittest.TestCase):
    def test_values(self):
        self.assertAlmostEqual(m.utility_k(), 0.25)
        self.assertAlmostEqual(float(m.utility(0.0)), 0.0)
        self.assertAlmostEqual(float(m.utility(4.0)), 1.0 / (1.0 + math.exp(-1.0)) - 0.5)
        self.assertAlmostEqual(float(m.utility(-4.0)), -float(m.utility(4.0)))
        self.assertLess(float(m.utility(1000.0)), 0.5 + 1e-12)
        self.assertGreater(float(m.utility(1000.0)), 0.5 - 1e-9)


class UBrierStepTest(unittest.TestCase):
    def test_step_u_equals_brier(self):
        rng = np.random.default_rng(0)
        n = 5000
        p = rng.uniform(0, 1, n)
        outcome = (rng.uniform(0, 1, n) < p).astype(float)
        # Stufen-u: u_real = +-0,5 nach Ausgang; E[u_step] = P(Sieg)*0,5 - (1-P)*0,5 = p - 0,5
        u_real = outcome - 0.5
        eu_step = p - 0.5
        brier = float(np.mean((p - outcome) ** 2))
        self.assertAlmostEqual(m.u_brier(eu_step, u_real), brier, places=12)

    def test_step_from_distribution(self):
        # Verteilung ueber x, Stufen-u -> E[u] = V_P - 0,5 mit V_P = P(x>0) (+0,5 P(x=0))
        ks = np.arange(-3, 4)
        dist = np.array([[0.1, 0.1, 0.2, 0.0, 0.3, 0.2, 0.1]])
        step = np.where(ks > 0, 0.5, np.where(ks < 0, -0.5, 0.0))
        eu = float((dist * step).sum())
        vp = float(dist[0, ks > 0].sum())
        self.assertAlmostEqual(eu, vp - 0.5)


class PavTest(unittest.TestCase):
    def test_monotone_and_mean(self):
        rng = np.random.default_rng(1)
        x = rng.uniform(0, 1, 3000)
        y = np.sin(6 * x) + rng.normal(0, 0.5, x.size)
        ux, fit = m.pav_fit(x, y)
        self.assertTrue(np.all(np.diff(fit) >= -1e-12))
        self.assertTrue(np.all(np.diff(ux) > 0))
        pred = m.pav_predict((ux, fit), x)
        self.assertAlmostEqual(float(pred.mean()), float(y.mean()), places=9)
        grid = m.pav_predict((ux, fit), np.linspace(-1, 2, 500))
        self.assertTrue(np.all(np.diff(grid) >= -1e-12))

    def test_isotone_data_unchanged(self):
        x = np.array([0.1, 0.2, 0.3, 0.4])
        y = np.array([-0.3, -0.1, 0.2, 0.4])
        _, fit = m.pav_fit(x, y)
        np.testing.assert_allclose(fit, y)

    def test_violation_pooled(self):
        x = np.array([1.0, 2.0, 3.0])
        y = np.array([0.0, 1.0, 0.0])
        _, fit = m.pav_fit(x, y)
        np.testing.assert_allclose(fit, [0.0, 0.5, 0.5])

    def test_ties_in_x(self):
        x = np.array([1.0, 1.0, 2.0, 2.0])
        y = np.array([1.0, 0.0, 0.0, 0.0])
        ux, fit = m.pav_fit(x, y)
        np.testing.assert_allclose(ux, [1.0, 2.0])
        np.testing.assert_allclose(fit, [0.25, 0.25])

    def test_crossfit_uses_other_half(self):
        rng = np.random.default_rng(2)
        x = rng.uniform(0, 1, 4000)
        y = x - 0.5
        rounds = np.repeat([1, 2, 3, 4, 5], 800)
        fold = np.tile([0, 1], 2000)
        pred = m.crossfit_isotonic(x, y, rounds, fold)
        self.assertTrue(np.all(np.isfinite(pred)))
        # Fit nur auf der anderen Haelfte: an den Raendern geklemmt, sonst interpoliert
        self.assertLess(float(np.mean(np.abs(pred - y))), 0.005)
        self.assertLess(float(np.max(np.abs(pred - y))), 0.05)


class PointMassTest(unittest.TestCase):
    def test_eu_point_mass_rest_and_end(self):
        ks = np.arange(-55, 56)
        dist = np.zeros((2, ks.size))
        dist[0, 55 + 7] = 1.0   # k = 7
        dist[1, 55 - 3] = 1.0   # k = -3
        m_now = np.array([-2.0, 10.0])
        rest = m.eu_from_dist(dist, ks, m_now, residual=True)
        end = m.eu_from_dist(dist, ks, m_now, residual=False)
        np.testing.assert_allclose(rest, m.utility(np.array([5.0, 7.0])))
        np.testing.assert_allclose(end, m.utility(np.array([7.0, -3.0])))

    def test_rps_point_mass_zero_and_target_bin(self):
        ks = np.arange(-55, 56)
        m_eff = np.array([12.0, -1.0, 80.0])
        m_now = np.array([5.0, 0.0, 0.0])
        t = m.target_bin(m_eff, m_now, -55, 55, residual=True)
        np.testing.assert_array_equal(t, [55 + 7, 55 - 1, 110])
        dist = np.zeros((3, ks.size))
        dist[np.arange(3), t] = 1.0
        np.testing.assert_allclose(m.rps_rows(dist, t), 0.0)
        # eine Bereichsbreite daneben -> RPS = 1
        dist2 = np.zeros((1, ks.size))
        dist2[0, t[0] + 1] = 1.0
        np.testing.assert_allclose(m.rps_rows(dist2, t[:1]), 1.0)

    def test_target_bin_matches_training(self):
        import torch
        from margin_dist import margin_target_bins
        m_eff = np.array([3.0, -1.0, 1.0, 60.0, -70.0, 2.0], dtype=np.float32)
        m_now = np.array([0.0, 4.0, -6.0, 0.0, 0.0, 2.0], dtype=np.float32)
        for resid in (True, False):
            idx, _ = margin_target_bins(torch.from_numpy(m_eff), torch.from_numpy(m_now),
                                        torch.ones(6), -55, 55, resid)
            np.testing.assert_array_equal(m.target_bin(m_eff, m_now, -55, 55, resid),
                                          idx.numpy())


if __name__ == "__main__":
    unittest.main()
