# -*- coding: utf-8 -*-
"""g3 Plan T, Faktoren C und E (evaluations/PREREG_entity_g3_experiment_plan.md par.3, par.10.4).

Faktor E, `--weight-decay` (train.py `build_weight_decay_optimizer`):
  1. Default 0 = Bestand: der Adam-Aufbau steht unveraendert im Quelltext, der Knopf wirkt nur > 0.
  2. > 0: AdamW, Wert in JEDER Netz-Gruppe, Hilfsgruppe (Verlustgewichte / E2-Skala) bei 0.
  3. Vorab-Pruefung `weight_decay_error`.

Faktor C, `--margin-form-search-mu` (engine/py/search_margin_form.py, margin_dist.teacher_form_target):
  4. Glocke summiert zu 1, Mittel am richtigen Bereich, Varianz-Untergrenze (kein NaN bei 0).
  5. Rest-Kopf verschiebt um m_now; Zeilen ohne Momente (NaN) haben Verweis -1 und Nullzeile.
  6. Mischung mu * One-hot + (1 - mu) * Glocke (auf die Seite beschnitten, renormiert); mu 1 = hart;
     Zeile ohne Momente = hart (Bestand).
  7. Vorab-Pruefung `margin_form_search_error`.
  8. Cache-Knopf `MOSAIC_CACHE_ROOT_MARGIN_MOMENTS` steht in BEIDEN Schluesseln, aus = Bestand.
"""
from __future__ import annotations

import hashlib
import math
import os
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
for _p in (str(REPO), str(REPO / "engine" / "py")):
    if _p not in sys.path:
        sys.path.insert(0, _p)

import torch  # noqa: E402

from margin_dist import margin_side_positive, margin_target_bins, teacher_form_target  # noqa: E402
from margin_form_teacher import form_teacher_for_batch  # noqa: E402
from search_margin_form import (VAR_FLOOR, SearchBellTable, attach_search_form,  # noqa: E402
                                bell_probs)

K_MIN, K_MAX = -10, 10
K = K_MAX - K_MIN + 1
KNOB = "MOSAIC_CACHE_ROOT_MARGIN_MOMENTS"


# ---------------------------------------------------------------- Faktor E
class WeightDecay(unittest.TestCase):
    def setUp(self):
        import train
        self.train = train
        self.net = torch.nn.Linear(3, 2)
        self.aux = torch.nn.Parameter(torch.zeros(2))
        self.extra = [{"params": [torch.nn.Parameter(torch.zeros(1))], "lr": 0.5}]

    def test_default_keeps_the_adam_branches_in_the_source(self):
        text = (REPO / "train.py").read_text(encoding="utf-8")
        for snippet in ("optimizer = optim.Adam(_opt_params, lr=effective_lr)",
                        'optimizer = optim.Adam([{"params": _opt_params}] + _extra_groups, lr=effective_lr)',
                        '{"params": loss_weights.parameters(), "weight_decay": 0.0}]',
                        "    if float(weight_decay) > 0.0:\n"):
            self.assertIn(snippet, text.replace("\r\n", "\n"))
        self.assertIn('weight_decay=0.0, margin_form_search_mu=None', text.replace("\r\n", "\n"))

    def test_on_builds_adamw_with_value_in_net_groups_and_zero_in_aux(self):
        opt = self.train.build_weight_decay_optimizer(
            list(self.net.parameters()), self.extra, 1e-3, 1e-4, [self.aux])
        self.assertIsInstance(opt, torch.optim.AdamW)
        wds = [g["weight_decay"] for g in opt.param_groups]
        self.assertEqual(wds, [1e-4, 0.0, 1e-4])
        self.assertEqual(opt.param_groups[2]["lr"], 0.5)  # Zusatzgruppe behaelt eigene LR

    def test_on_without_aux_group(self):
        opt = self.train.build_weight_decay_optimizer(list(self.net.parameters()), [], 1e-3, 1e-4)
        self.assertEqual([g["weight_decay"] for g in opt.param_groups], [1e-4])

    def test_decay_is_decoupled_from_the_gradient(self):
        # AdamW: p <- p * (1 - lr * wd) ohne Gradientenbeitrag; bei Gradient 0 schrumpft das Gewicht
        # genau um diesen Faktor, die Hilfsgruppe bleibt stehen.
        w = torch.nn.Parameter(torch.ones(1))
        a = torch.nn.Parameter(torch.ones(1))
        opt = self.train.build_weight_decay_optimizer([w], [], 0.1, 0.5, [a])
        w.grad = torch.zeros(1)
        a.grad = torch.zeros(1)
        opt.step()
        self.assertAlmostEqual(float(w), 1.0 - 0.1 * 0.5, places=6)
        self.assertAlmostEqual(float(a), 1.0, places=6)

    def test_error_check(self):
        e = self.train.weight_decay_error
        self.assertIsNone(e(0.0))
        self.assertIsNone(e(1e-4))
        self.assertIsNone(e(0))
        for bad in (-1e-4, float("nan"), float("inf"), "a", True, None):
            self.assertIsNotNone(e(bad), bad)


# ---------------------------------------------------------------- Faktor C
class Bell(unittest.TestCase):
    def test_sums_to_one_and_peaks_at_the_mean_bin(self):
        mean = torch.tensor([0.0, 3.2, -7.0, 40.0, -40.0], dtype=torch.float64)
        var = torch.tensor([4.0, 9.0, 1.0, 25.0, 25.0], dtype=torch.float64)
        q = bell_probs(mean, var, K_MIN, K_MAX)
        self.assertEqual(tuple(q.shape), (5, K))
        torch.testing.assert_close(q.sum(dim=1), torch.ones(5, dtype=torch.float64))
        self.assertEqual(int(q[0].argmax()), 0 - K_MIN)
        self.assertEqual(int(q[1].argmax()), 3 - K_MIN)
        self.assertEqual(int(q[2].argmax()), -7 - K_MIN)
        # Mittel weit ausserhalb: die offenen Raender sammeln die Masse.
        self.assertEqual(int(q[3].argmax()), K - 1)
        self.assertEqual(int(q[4].argmax()), 0)

    def test_variance_floor_gives_no_nan_and_one_bin_wide_bell(self):
        q = bell_probs(torch.tensor([2.0, 2.0, 2.0]), torch.tensor([0.0, -1.0, VAR_FLOOR]),
                       K_MIN, K_MAX)
        self.assertTrue(bool(torch.isfinite(q).all()))
        torch.testing.assert_close(q[0], q[2])  # Varianz 0 und negativ = Untergrenze
        torch.testing.assert_close(q[1], q[2])
        self.assertLess(float(q[0].max()), 1.0)  # kein One-hot
        # sigma 0,5 auf einer Bereichsmitte: Masse im Mittenbereich = P(|z| < 1) = 0,6827
        self.assertAlmostEqual(float(q[0][2 - K_MIN]), 0.6827, places=3)

    def test_mean_moves_with_the_mean_not_with_the_variance_scale(self):
        a = bell_probs(torch.tensor([1.0]), torch.tensor([16.0]), K_MIN, K_MAX)
        b = bell_probs(torch.tensor([2.0]), torch.tensor([16.0]), K_MIN, K_MAX)
        self.assertEqual(int(a.argmax()) + 1, int(b.argmax()))


class _FakeDataset:
    def __init__(self, mean, sq, m_now):
        self.root_margin_mean = torch.tensor(mean, dtype=torch.float64)
        self.root_margin_sq_mean = torch.tensor(sq, dtype=torch.float64)
        self.margin_now = torch.tensor(m_now, dtype=torch.float32)
        self.margin_form_teacher_ref = None


class SearchTable(unittest.TestCase):
    def test_residual_shifts_by_rounded_margin_now(self):
        ds = _FakeDataset([5.0], [25.0 + 4.0], [3.0])
        table, frac = attach_search_form(ds, K_MIN, K_MAX, residual=True)
        self.assertEqual(frac, 1.0)
        row = table[torch.tensor([0])]
        want = bell_probs(torch.tensor([2.0]), torch.tensor([4.0]), K_MIN, K_MAX).float()
        torch.testing.assert_close(row, want)
        # Endmargin-Kopf: keine Verschiebung.
        t2, _ = attach_search_form(ds, K_MIN, K_MAX, residual=False)
        torch.testing.assert_close(
            t2[torch.tensor([0])],
            bell_probs(torch.tensor([5.0]), torch.tensor([4.0]), K_MIN, K_MAX).float())

    def test_missing_moments_have_no_reference_and_zero_row(self):
        nan = float("nan")
        ds = _FakeDataset([1.0, nan, 2.0], [5.0, nan, nan], [0.0, 0.0, 0.0])
        table, frac = attach_search_form(ds, K_MIN, K_MAX, residual=True)
        self.assertAlmostEqual(frac, 1 / 3)
        self.assertEqual(ds.margin_form_teacher_ref[:, 0].tolist(), [0, -1, -1])
        self.assertEqual(float(table[torch.tensor([1])].abs().sum()), 0.0)
        self.assertEqual(table.shape, (3, K))

    def test_field_missing_is_an_error(self):
        ds = _FakeDataset([1.0], [2.0], [0.0])
        ds.root_margin_mean = None
        with self.assertRaises(ValueError):
            attach_search_form(ds, K_MIN, K_MAX, residual=True)

    def test_mix_is_mu_onehot_plus_one_minus_mu_bell_on_the_realised_side(self):
        # Rest-Kopf, m_now = 0: Zielbereich = round(M*); M* = +4, Suche sagt Mittel +3, Varianz 4.
        m_star = torch.tensor([4.0, 4.0])
        m_now = torch.tensor([0.0, 0.0])
        wdl = torch.tensor([1.0, 1.0])
        idx, valid = margin_target_bins(m_star, m_now, wdl, K_MIN, K_MAX, True)
        pos = margin_side_positive(m_now, K_MIN, K_MAX, True, 2, "cpu")
        side = torch.where(pos.gather(1, idx.view(-1, 1)).view(-1, 1), pos, ~pos)
        ds = _FakeDataset([3.0, float("nan")], [13.0, float("nan")], [0.0, 0.0])
        table, _ = attach_search_form(ds, K_MIN, K_MAX, residual=True)
        probs, mu, ok = form_teacher_for_batch(table, ds.margin_form_teacher_ref, 0.3, "cpu",
                                               k_min=K_MIN)
        q = teacher_form_target(idx, side, probs, mu, ok)
        torch.testing.assert_close(q.sum(dim=1), torch.ones(2, dtype=torch.float64))
        # Zeile 0: Mischung
        bell = bell_probs(torch.tensor([3.0]), torch.tensor([4.0]), K_MIN, K_MAX)[0]
        bell = torch.where(side[0], bell, torch.zeros_like(bell))
        bell = bell / bell.sum()
        onehot = torch.nn.functional.one_hot(idx[0], K).double()
        torch.testing.assert_close(q[0], 0.3 * onehot + 0.7 * bell, atol=2e-3, rtol=0)
        self.assertEqual(float(q[0][side[0].logical_not()].sum()), 0.0)  # keine Masse ueber die Seite
        # Zeile 1: ohne Momente = hartes Ziel (Bestand)
        torch.testing.assert_close(q[1], torch.nn.functional.one_hot(idx[1], K).double())
        # mu = 1: reines Partie-Ende, auch mit Momenten
        probs1, mu1, ok1 = form_teacher_for_batch(table, ds.margin_form_teacher_ref, 1.0, "cpu",
                                                  k_min=K_MIN)
        q1 = teacher_form_target(idx, side, probs1, mu1, ok1)
        torch.testing.assert_close(q1, torch.nn.functional.one_hot(idx, K).double())


class SearchError(unittest.TestCase):
    def setUp(self):
        import train
        self.f = train.margin_form_search_error

    def test_unset_is_none(self):
        self.assertIsNone(self.f(None, None, None, "tanh", None, False))

    def test_valid(self):
        self.assertIsNone(self.f(0.3, None, None, "margin", [0.3] * 5, True))
        self.assertIsNone(self.f(0, None, None, "margin", [0.3] * 5, True))

    def test_each_precondition(self):
        for args in ((1.5, None, None, "margin", [0.3] * 5, True),
                     (-0.1, None, None, "margin", [0.3] * 5, True),
                     (True, None, None, "margin", [0.3] * 5, True),
                     (0.3, None, None, "tanh", [0.3] * 5, True),
                     (0.3, None, None, "margin", None, True),
                     (0.3, "g2-b25", None, "margin", [0.3] * 5, True),
                     (0.3, None, (1.0,) * 5, "margin", [0.3] * 5, True),
                     (0.3, None, None, "margin", [0.3] * 5, False)):
            self.assertIsNotNone(self.f(*args), args)


class CacheKeys(unittest.TestCase):
    def setUp(self):
        self._saved = os.environ.pop(KNOB, None)

    def tearDown(self):
        os.environ.pop(KNOB, None)
        if self._saved is not None:
            os.environ[KNOB] = self._saved

    def _block_material(self):
        import file_cache_key
        captured = []
        real = hashlib.md5

        def spy(data=b"", *a, **kw):
            captured.append(data)
            return real(data, *a, **kw)

        hashlib.md5 = spy
        try:
            key = file_cache_key.per_file_cache_key(
                "selfplay_test-a_0001.pkl", file_size=1234, value_target_variant="nortv",
                encoder="2d", conjunction_head=False, bootstrap_native=True)
        finally:
            hashlib.md5 = real
        return key, captured[-1]

    def test_knob_in_both_keys_and_off_is_legacy(self):
        import corpus_dataset
        files = ["data/selfplay_test-a_0001.pkl", "data/selfplay_test-b_0001.pkl"]
        win_off = corpus_dataset.window_cache_key("data", files)
        blk_off, mat_off = self._block_material()
        self.assertNotIn("rootmarginmoments", win_off.material)
        self.assertNotIn(b"rootmarginmoments", mat_off)
        os.environ[KNOB] = "1"
        win_on = corpus_dataset.window_cache_key("data", files)
        blk_on, mat_on = self._block_material()
        self.assertIn("+rootmarginmoments_v1", win_on.material)
        self.assertIn(b"|rootmarginmoments_v1", mat_on)
        self.assertNotEqual(win_off.key, win_on.key)
        self.assertNotEqual(blk_off, blk_on)
        # nur "1" schaltet
        os.environ[KNOB] = "0"
        self.assertEqual(corpus_dataset.window_cache_key("data", files).key, win_off.key)


if __name__ == "__main__":
    unittest.main()
