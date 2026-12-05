# -*- coding: utf-8 -*-
"""g2-b47 (evaluations/PREREG_entity_shared_base_towers.md par.5d): weiches Form-Ziel des
Margin-Verteilungskopfs (engine/py/margin_dist.py `soft_form_target`, Parameter `form_sigma`;
train.py `--margin-form-sigma`, `--margin-form-sigma-by-round`).

Was hier festgenagelt wird:
  1. `form_sigma=None` ist der Bestandspfad, bitgleich (Rest- und Endmargin-Kopf).
  2. sigma -> 0 ergibt das harte Ziel (bis 1e-6); sigma <= 0 ergibt es exakt, auch in einer
     gemischten Batch.
  3. `soft_form_target`: Zeilensumme 1, keine Masse auf der Gegenseite, Maximum am Zielbereich,
     offene Raender, einseitig abgeschnitten an der Sieg-Grenze.
  4. Gradient endlich, auch bei Zeilen, deren Raster nur eine Seite hat.
  5. Verlust je Runde und Rundenbloecke reichen sigma durch.
  6. ValueError ohne `side_mix`.
  7. train.py: Breite je Zeile aus der Runde, Verdrahtung im Trainings- und Val-Durchgang,
     Vorab-Pruefungen der zwei Knoepfe.
"""
from __future__ import annotations

import dataclasses
import os
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(Path(__file__).resolve().parent))

import torch  # noqa: E402

from margin_dist import (margin_dist_decomposed_ce, margin_dist_loss,  # noqa: E402
                         margin_dist_loss_by_round, margin_round_block_loss,
                         margin_side_positive, margin_target_bins, soft_form_target)

ENV = "MOSAIC_CACHE_MARGIN_DIST"
K_MIN, K_MAX = -10, 10
K = K_MAX - K_MIN + 1


class _Env:
    def __init__(self, name, value):
        self.name, self.value, self.old = name, value, None

    def __enter__(self):
        self.old = os.environ.get(self.name)
        if self.value is None:
            os.environ.pop(self.name, None)
        else:
            os.environ[self.name] = self.value
        return self

    def __exit__(self, *exc):
        if self.old is None:
            os.environ.pop(self.name, None)
        else:
            os.environ[self.name] = self.old


def _data(n=64, seed=0, residual=True, far_rows=0):
    """Synthetische Batch: Logits, M*, m_now, Ausgang, side_mix, Runden. `far_rows` Zeilen am
    Ende haben |m_now| jenseits des Rasters (Rest-Kopf: nur EINE Seite im Raster)."""
    g = torch.Generator().manual_seed(seed)
    logits = torch.randn(n, K, generator=g) * 2.0
    m_star = torch.randint(-18, 19, (n,), generator=g).float()
    m_star = torch.where(m_star == 0, torch.ones_like(m_star), m_star)
    m_now = torch.randint(-8, 9, (n,), generator=g).float()
    if far_rows:
        m_now[-far_rows:] = torch.tensor([40.0, -40.0] * far_rows)[:far_rows]
    out = (m_star > 0).float()
    out[::11] = -1.0  # unbekannter Ausgang, maskiert
    lam = torch.full((n,), 0.3)
    lam[::3] = 1.0  # Zeilen ohne root_q
    side_mix = torch.stack([lam, torch.rand(n, generator=g)], dim=1)
    rounds = torch.arange(n) % 5 + 1
    rw = torch.rand(n, generator=g) + 0.5
    return logits, m_star, m_now, out, side_mix, rounds, rw


class NoneIsUnchanged(unittest.TestCase):
    def test_none_bit_identical_rest_and_end(self):
        for residual in (True, False):
            lo, ms, mn, out, mix, rounds, rw = _data(seed=1, residual=residual)
            a, wa = margin_dist_loss(lo, ms, mn, out, K_MIN, K_MAX, residual, rw, side_mix=mix)
            b, wb = margin_dist_loss(lo, ms, mn, out, K_MIN, K_MAX, residual, rw, side_mix=mix,
                                     form_sigma=None)
            self.assertTrue(torch.equal(a, b), residual)
            self.assertEqual(wa, wb)
            # Auch ohne side_mix (M1-Pfad) unveraendert.
            c, _ = margin_dist_loss(lo, ms, mn, out, K_MIN, K_MAX, residual, rw)
            d, _ = margin_dist_loss(lo, ms, mn, out, K_MIN, K_MAX, residual, rw, form_sigma=None)
            self.assertTrue(torch.equal(c, d), residual)
            lr_a, wr_a = margin_dist_loss_by_round(lo, ms, mn, out, K_MIN, K_MAX, residual, rounds,
                                                   rw, side_mix=mix)
            lr_b, wr_b = margin_dist_loss_by_round(lo, ms, mn, out, K_MIN, K_MAX, residual, rounds,
                                                   rw, side_mix=mix, form_sigma=None)
            self.assertTrue(torch.equal(lr_a, lr_b) and torch.equal(wr_a, wr_b), residual)


class HardLimit(unittest.TestCase):
    def _ce(self, residual, sigma, seed=2):
        lo, ms, mn, out, mix, _, _ = _data(seed=seed, residual=residual, far_rows=4)
        idx, _ = margin_target_bins(ms, mn, out, K_MIN, K_MAX, residual)
        hard = margin_dist_decomposed_ce(lo, idx, mn, K_MIN, K_MAX, residual, mix)
        soft = margin_dist_decomposed_ce(lo, idx, mn, K_MIN, K_MAX, residual, mix,
                                         form_sigma=sigma(lo.shape[0]))
        return hard, soft

    def test_tiny_sigma_is_hard_to_1e6(self):
        for residual in (True, False):
            hard, soft = self._ce(residual, lambda n: torch.full((n,), 1e-3))
            self.assertLess(float((hard - soft).abs().max()), 1e-6, residual)

    def test_nonpositive_sigma_is_exactly_hard(self):
        for residual in (True, False):
            for val in (0.0, -1.0):
                hard, soft = self._ce(residual, lambda n, v=val: torch.full((n,), v))
                self.assertTrue(torch.equal(hard, soft), (residual, val))

    def test_mixed_batch_hard_rows_exact(self):
        """Gemischte Batch: Zeilen mit sigma 0 exakt hart, Zeilen mit sigma 3 weich (anders)."""
        sig = lambda n: torch.where(torch.arange(n) % 2 == 0, torch.zeros(n), torch.full((n,), 3.0))
        hard, soft = self._ce(True, sig)
        even = torch.arange(hard.shape[0]) % 2 == 0
        self.assertTrue(torch.equal(hard[even], soft[even]))
        self.assertGreater(float((hard[~even] - soft[~even]).abs().max()), 1e-3)


class SoftTarget(unittest.TestCase):
    @staticmethod
    def _raw(idx, sigma, k=K):
        """Handrechnung der rohen Glocke mit offenen Raendern (float64)."""
        from math import erf, inf, sqrt
        phi = lambda z: 0.5 * (1.0 + erf(z / sqrt(2.0))) if abs(z) != inf else (1.0 if z > 0 else 0.0)
        raw = []
        for j in range(k):
            lo = -inf if j == 0 else (j - 0.5 - idx) / sigma
            hi = inf if j == k - 1 else (j + 0.5 - idx) / sigma
            raw.append(phi(hi) - phi(lo))
        return torch.tensor(raw, dtype=torch.float64)

    def test_rows_sum_to_one_no_mass_on_other_side_peak_at_target(self):
        lo, ms, mn, out, _, _, _ = _data(n=200, seed=3)
        out = out.clamp(min=0.0)
        idx, _ = margin_target_bins(ms, mn, out, K_MIN, K_MAX, True)
        pos = margin_side_positive(mn, K_MIN, K_MAX, True, idx.numel(), "cpu")
        y = pos.gather(1, idx.view(-1, 1)).view(-1)
        side = torch.where(y.view(-1, 1), pos, ~pos)
        for s in (0.5, 1.0, 3.0, 5.1):
            q = soft_form_target(idx, side, torch.full((idx.numel(),), s))
            self.assertFalse(q.requires_grad)
            self.assertTrue(torch.allclose(q.sum(dim=1), torch.ones(idx.numel(), dtype=q.dtype),
                                           atol=1e-12), s)
            self.assertEqual(float(q[~side].abs().max()), 0.0, s)
            # Maximum am Zielbereich, wo kein offener Rand im Bereich der Glocke liegt (Abstand
            # zum Rand >= 4 sigma) oder das Ziel selbst am Rand liegt. Dazwischen sammelt der
            # offene Randbereich den Schwanz (test_open_edge_collects_tail).
            far = (idx >= int(4 * s) + 1) & (idx <= K - 2 - int(4 * s))
            at_edge = (idx == 0) | (idx == K - 1)
            sel = far | at_edge
            self.assertGreater(int(sel.sum()), 20, s)
            self.assertTrue(torch.equal(q.argmax(dim=1)[sel], idx[sel]), s)

    def test_open_edge_collects_tail(self):
        """Offene Raender: der Randbereich traegt die ganze Masse jenseits seiner Innenkante.
        Liegt das Ziel nahe (nicht am) Rand, kann er darum MEHR tragen als der Zielbereich
        (Ziel 1, sigma 3: Phi(-0,5/3) = 0,434 gegen 0,132); so gebaut, wie die Zielbereiche
        selbst offen sind (`margin_target_bins` kappt am Rand)."""
        from math import erf, sqrt
        full = torch.ones(1, K, dtype=torch.bool)
        q = soft_form_target(torch.tensor([1]), full, torch.tensor([3.0]))[0]
        want0 = 0.5 * (1.0 + erf((-0.5 / 3.0) / sqrt(2.0)))
        self.assertAlmostEqual(float(q[0]), want0, places=12)
        self.assertGreater(float(q[0]), float(q[1]))

    def test_open_edges(self):
        """Ziel am Rand, volle Seite: rohe Summe ist 1, der Randbereich traegt Phi(0,5/sigma)."""
        from math import erf, sqrt
        full = torch.ones(2, K, dtype=torch.bool)
        idx = torch.tensor([0, K - 1])
        for s in (1.0, 3.0):
            q = soft_form_target(idx, full, torch.full((2,), s))
            want0 = 0.5 * (1.0 + erf((0.5 / s) / sqrt(2.0)))
            self.assertAlmostEqual(float(q[0, 0]), want0, places=12)
            self.assertAlmostEqual(float(q[1, -1]), want0, places=12)
            self.assertTrue(torch.allclose(q[0], self._raw(0, s), atol=1e-12))
            self.assertTrue(torch.allclose(q[1], self._raw(K - 1, s), atol=1e-12))
            # Spiegelbild: Ziel unten gleich Ziel oben, umgedreht.
            self.assertTrue(torch.allclose(q[0], q[1].flip(0), atol=1e-12))

    def test_interior_symmetric_and_matches_hand_rule(self):
        full = torch.ones(1, K, dtype=torch.bool)
        c = K // 2
        q = soft_form_target(torch.tensor([c]), full, torch.tensor([2.0]))[0]
        for d in range(1, c):
            self.assertAlmostEqual(float(q[c + d]), float(q[c - d]), places=12)
        self.assertTrue(torch.allclose(q, self._raw(c, 2.0), atol=1e-12))

    def test_cut_at_win_boundary(self):
        """Ziel direkt an der Sieg-Grenze (erster Bereich der Siegseite): nur rechts Masse,
        renormiert = rohe Glocke / ihre Masse auf der Seite."""
        b = 12  # Bereiche b..K-1 sind die Siegseite
        side = torch.zeros(1, K, dtype=torch.bool)
        side[0, b:] = True
        q = soft_form_target(torch.tensor([b]), side, torch.tensor([3.0]))[0]
        raw = self._raw(b, 3.0)
        want = torch.where(side[0], raw, torch.zeros_like(raw))
        want = want / want.sum()
        self.assertTrue(torch.allclose(q, want, atol=1e-12))
        self.assertEqual(float(q[:b].abs().max()), 0.0)
        self.assertGreater(float(q[b]), float(q[b + 1]))
        # Gegenseite: Ziel direkt links der Grenze, nur links Masse.
        q2 = soft_form_target(torch.tensor([b - 1]), ~side, torch.tensor([3.0]))[0]
        self.assertEqual(float(q2[b:].abs().max()), 0.0)
        self.assertTrue(torch.allclose(q2.sum(), torch.tensor(1.0, dtype=q2.dtype)))

    def test_nonpositive_sigma_one_hot(self):
        full = torch.ones(3, K, dtype=torch.bool)
        idx = torch.tensor([0, 7, K - 1])
        q = soft_form_target(idx, full, torch.tensor([0.0, -2.0, 0.0]))
        self.assertTrue(torch.equal(q, torch.nn.functional.one_hot(idx, K).to(q.dtype)))


class Gradient(unittest.TestCase):
    def test_gradient_finite_with_one_sided_rows(self):
        for residual in (True, False):
            lo, ms, mn, out, mix, _, rw = _data(seed=4, residual=residual, far_rows=6)
            lo = (lo * 30.0).requires_grad_(True)  # auch extreme Logits
            loss, _ = margin_dist_loss(lo, ms, mn, out, K_MIN, K_MAX, residual, rw, side_mix=mix,
                                       form_sigma=torch.full((lo.shape[0],), 3.0))
            loss.backward()
            self.assertTrue(bool(torch.isfinite(loss)), residual)
            self.assertTrue(bool(torch.isfinite(lo.grad).all()), residual)
            if residual:
                # Die Zeilen jenseits des Rasters haben wirklich nur eine Seite.
                pos = margin_side_positive(mn, K_MIN, K_MAX, True, lo.shape[0], "cpu")
                one_sided = ~(pos.any(dim=1) & (~pos).any(dim=1))
                self.assertEqual(int(one_sided.sum()), 6)


class RoundsPassThrough(unittest.TestCase):
    def test_by_round_sums_to_total(self):
        lo, ms, mn, out, mix, rounds, rw = _data(n=100, seed=5)
        sig = torch.tensor([2.04, 1.96, 1.80, 1.49, 0.94])[rounds - 1]
        total, _ = margin_dist_loss(lo, ms, mn, out, K_MIN, K_MAX, True, rw, side_mix=mix,
                                    form_sigma=sig)
        l_r, w_r = margin_dist_loss_by_round(lo, ms, mn, out, K_MIN, K_MAX, True, rounds, rw,
                                             side_mix=mix, form_sigma=sig)
        self.assertAlmostEqual(float((l_r * w_r).sum() / w_r.sum()), float(total), places=5)
        hard_total, _ = margin_dist_loss(lo, ms, mn, out, K_MIN, K_MAX, True, rw, side_mix=mix)
        self.assertGreater(abs(float(total) - float(hard_total)), 1e-3)

    def test_round_blocks_pass_sigma(self):
        lo, ms, mn, out, mix, rounds, rw = _data(n=100, seed=6)
        g = torch.Generator().manual_seed(7)
        nb = 4
        round_logits = torch.randn(lo.shape[0], nb, K, generator=g)
        sig = torch.tensor([5.10, 4.91, 4.51, 3.73, 2.35])[rounds - 1]
        l_b, w_b = margin_round_block_loss(round_logits, ms, mn, out, K_MIN, K_MAX, True, rounds,
                                           rw, side_mix=mix, form_sigma=sig)
        l_hard, _ = margin_round_block_loss(round_logits, ms, mn, out, K_MIN, K_MAX, True, rounds,
                                            rw, side_mix=mix)
        for b in range(nb):
            sel = rounds == b + 1
            want, w = margin_dist_loss(round_logits[sel, b], ms[sel], mn[sel], out[sel], K_MIN,
                                       K_MAX, True, rw[sel], side_mix=mix[sel], form_sigma=sig[sel])
            self.assertAlmostEqual(float(l_b[b]), float(want), places=5)
            self.assertAlmostEqual(float(w_b[b]), w, places=4)
            self.assertGreater(abs(float(l_b[b]) - float(l_hard[b])), 1e-4)


class NeedsSideMix(unittest.TestCase):
    def test_value_error_without_side_mix(self):
        lo, ms, mn, out, _, rounds, rw = _data(seed=8)
        sig = torch.full((lo.shape[0],), 1.0)
        with self.assertRaises(ValueError):
            margin_dist_loss(lo, ms, mn, out, K_MIN, K_MAX, True, rw, form_sigma=sig)
        with self.assertRaises(ValueError):
            margin_dist_loss_by_round(lo, ms, mn, out, K_MIN, K_MAX, True, rounds, rw,
                                      form_sigma=sig)
        with self.assertRaises(ValueError):
            margin_round_block_loss(torch.randn(lo.shape[0], 4, K), ms, mn, out, K_MIN, K_MAX,
                                    True, rounds, rw, form_sigma=sig)


class TrainWiring(unittest.TestCase):
    """train.py: Breite je Zeile, Verdrahtung in beiden Durchgaengen, Vorab-Pruefungen."""

    def test_sigma_rows_from_rounds(self):
        import train
        lw = test_margin_dist_head.LossWeighting()
        setup = lw._setup()
        self.assertIsNone(setup.margin_form_sigma_by_round)
        self.assertIsNone(train._margin_form_sigma_rows(setup, torch.tensor([1, 2]), "cpu"))
        setup = dataclasses.replace(setup, margin_form_sigma_by_round=(2.04, 1.96, 1.80, 1.49, 0.94))
        got = train._margin_form_sigma_rows(setup, torch.tensor([5, 1, 3, 2, 4]), "cpu")
        self.assertTrue(torch.allclose(got, torch.tensor([0.94, 2.04, 1.80, 1.96, 1.49])))

    def _epoch(self, sigma_rounds):
        import train
        lw = test_margin_dist_head.LossWeighting()
        batches = [lw._batch(seed=s, side_mix=True) for s in range(3)]
        ds = lw._dataset(side_mix=True)
        setup = dataclasses.replace(lw._setup(), margin_form_sigma_by_round=sigma_rounds)
        torch.manual_seed(11)
        net = test_margin_dist_head._margin_net(k_min=lw.K_MIN, k_max=lw.K_MAX).train()
        opt = torch.optim.SGD(net.parameters(), lr=0.0)  # lr 0: Netz bleibt, nur der Verlust zaehlt
        out = train._train_one_epoch(net, batches, ds, opt, "cpu", "2d", len(batches), 0, setup)
        val = train._validate_one_epoch(net.eval(), batches, ds, "cpu", "2d", setup)
        return out["t_vloss"], val["epoch_val_vloss"]

    def test_train_and_val_pass_sigma(self):
        t_none, v_none = self._epoch(None)
        t_tiny, v_tiny = self._epoch((1e-4,) * 5)
        t_soft, v_soft = self._epoch((3.0, 3.0, 2.0, 2.0, 1.0))
        self.assertAlmostEqual(float(t_tiny), float(t_none), places=5)
        self.assertAlmostEqual(float(v_tiny), float(v_none), places=5)
        self.assertGreater(abs(float(t_soft) - float(t_none)), 1e-3)
        self.assertGreater(abs(float(v_soft) - float(v_none)), 1e-3)

    def test_train_aborts_on_invalid_form_sigma(self):
        """Abbruch VOR dem Datenaufbau."""
        import train
        name = "zz-unittest-form-sigma-never-written"
        lam = "0.3,0.3,0.3,0.3,0.3"
        cases = [
            (dict(value_head="margin", value_target_lambda_by_round=lam, margin_form_sigma=1.0,
                  margin_form_sigma_by_round="1,1,1,1,1"), "schliessen sich aus"),
            (dict(value_head="tanh", value_target_lambda_by_round=lam, margin_form_sigma=1.0),
             "gilt nur"),
            (dict(value_head="margin", margin_form_sigma=1.0), "--value-target-lambda-by-round"),
            (dict(value_head="margin", margin_form_sigma_by_round="1,1,1,1,1"),
             "--value-target-lambda-by-round"),
            (dict(value_head="margin", value_target_lambda_by_round=lam, margin_form_sigma=0.0),
             "> 0"),
            (dict(value_head="margin", value_target_lambda_by_round=lam,
                  margin_form_sigma_by_round="1,1,1,1"), "5 endliche Werte"),
            (dict(value_head="margin", value_target_lambda_by_round=lam,
                  margin_form_sigma_by_round="1,1,0,1,1"), "5 endliche Werte"),
            (dict(value_head="margin", value_target_lambda_by_round=lam,
                  margin_form_sigma_by_round="1,a,1,1,1"), "Zahlenliste"),
        ]
        for kw, needle in cases:
            env = "1" if kw["value_head"] == "margin" else None
            with _Env(ENV, env), self.assertRaises(SystemExit) as cm:
                train.train(name, input_epoch=1, **kw)
            self.assertIn(needle, str(cm.exception), kw)


import test_margin_dist_head  # noqa: E402  (Hilfen: Mini-Netz und Batches; Modul, nicht Klassen)


if __name__ == "__main__":
    unittest.main()
