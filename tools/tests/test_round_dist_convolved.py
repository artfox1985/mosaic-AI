# -*- coding: utf-8 -*-
"""g2-b87, Zielquelle `d` (evaluations/PREREG_entity_round_result_heads.md par.11;
tools/round_block_forms.py Punkt 4, tools/probes/round_block_probe.py --block-target round_margin /
round_dist_convolved). Mini-Netze, CPU, synthetische Zeilen, keine Daten.

Festgenagelt wird:
  1. Faltung gegen Handrechnung (mit und ohne Randklemmung, Summe 1), Erwartungswert der Faltung =
     Summe der Erwartungswerte (ohne Klemmung).
  2. Perspektive: Spiegelung am Spielerwechsel; mit einer Stufe-1-Verteilung, die ganz auf dem
     beobachteten Rundenrest liegt, ist das Faltungsziel GLEICH der Quelle von teacher_next_round
     (Verschiebung plus Spiegelung, `shift_teacher_probs`).
  3. Stufe 1: Klemmung des Ziels, Umbau der Bloecke (Formen, erste Schicht, globaler RNG),
     Verlust = schlichte Kreuzentropie je Block, Sonden-Epoche = dieser Verlust, Checkpoint ohne
     `model_state` mit Basis-Pruefung.
  4. Stufe 2: Sonden-Epoche = `margin_round_block_loss(form_teacher=Faltung)`.
  5. Bestand unveraendert: Default-Datensatz der Blockform, Zielauswahl der alten Schalter,
     `shift_teacher_probs` an einer Handrechnung.

Aufruf: python -X utf8 -m unittest tools.tests.test_round_dist_convolved
"""
from __future__ import annotations

import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO / "tools"))
sys.path.insert(0, str(REPO / "tools" / "probes"))
sys.path.append(str(REPO / "tools" / "tests"))

import torch  # noqa: E402
import torch.nn.functional as F  # noqa: E402

import round_block_forms as rbf  # noqa: E402
import round_block_probe as rbp  # noqa: E402
import test_round_block_probe as trp  # noqa: E402
from margin_dist import margin_round_block_loss, shift_teacher_probs  # noqa: E402

K_MIN, K_MAX = trp.K_MIN, trp.K_MAX
K = K_MAX - K_MIN + 1
BOUND = 3


class Convolution(unittest.TestCase):
    def test_convolution(self):
        with self.subTest(case="hand_example_without_clamp"):
            # X: -1/0/+1 mit 0,2/0,5/0,3; Y auf -2..2: 0/0,1/0,6/0,3/0.
            pr = torch.tensor([[0.2, 0.5, 0.3]], dtype=torch.float64)
            py = torch.tensor([[0.0, 0.1, 0.6, 0.3, 0.0]], dtype=torch.float64)
            got = rbf.convolve_round_with_rest(pr, 1, py, -2, 2)
            want = torch.tensor([[0.02, 0.17, 0.39, 0.33, 0.09]], dtype=torch.float64)
            self.assertTrue(torch.allclose(got, want, atol=1e-12), got)
            self.assertAlmostEqual(float(got.sum()), 1.0, places=12)
        with self.subTest(case="hand_example_with_clamp"):
            # Y auf den Raendern -2 und +2: Summen -3 und +3 fallen in die Randbereiche.
            pr = torch.tensor([[0.2, 0.5, 0.3]], dtype=torch.float64)
            py = torch.tensor([[0.5, 0.0, 0.0, 0.0, 0.5]], dtype=torch.float64)
            got = rbf.convolve_round_with_rest(pr, 1, py, -2, 2)
            want = torch.tensor([[0.35, 0.15, 0.0, 0.10, 0.40]], dtype=torch.float64)
            self.assertTrue(torch.allclose(got, want, atol=1e-12), got)
            self.assertAlmostEqual(float(got.sum()), 1.0, places=12)
        with self.subTest(case="mean_is_sum_of_means_without_clamp"):
            g = torch.Generator().manual_seed(4)
            n, b, k_min, k_max = 6, 3, -20, 20
            pr = torch.softmax(torch.randn(n, 2 * b + 1, generator=g), dim=-1)
            py = torch.zeros(n, k_max - k_min + 1)
            inner = torch.softmax(torch.randn(n, 21, generator=g), dim=-1)  # Werte -10..10
            py[:, 10:31] = inner
            got = rbf.convolve_round_with_rest(pr, b, py, k_min, k_max)
            vx = torch.arange(-b, b + 1, dtype=torch.float64)
            vy = torch.arange(k_min, k_max + 1, dtype=torch.float64)
            ex = (pr.double() * vx).sum(1)
            ey = (py.double() * vy).sum(1)
            ez = (got * vy).sum(1)
            self.assertTrue(torch.allclose(ez, ex + ey, atol=1e-10))
            self.assertTrue(torch.allclose(got.sum(1), torch.ones(n, dtype=torch.float64), atol=1e-12))
        with self.subTest(case="shape_checks"):
            with self.assertRaises(ValueError):
                rbf.convolve_round_with_rest(torch.ones(2, 5) / 5, 1, torch.ones(2, 5) / 5, -2, 2)
            with self.assertRaises(ValueError):
                rbf.convolve_round_with_rest(torch.ones(2, 3) / 3, 1, torch.ones(2, 4) / 4, -2, 2)


class Perspective(unittest.TestCase):
    def test_perspective(self):
        with self.subTest(case="mirror_then_shift_by_round_rest"):
            # Lehrer aus Sicht des anderen Spielers: Werte -1/0/+1 mit 0,1/0,6/0,3 -> gespiegelt
            # 0,3/0,6/0,1; Rundenrest sicher +1 -> um eins nach oben.
            t = torch.tensor([[0.0, 0.1, 0.6, 0.3, 0.0]])
            pr = torch.tensor([[0.0, 0.0, 1.0]])
            got = rbf.round_dist_convolved_target(pr, 1, t, torch.tensor([-1]), -2, 2)
            want = torch.tensor([[0.0, 0.0, 0.3, 0.6, 0.1]], dtype=torch.float64)
            self.assertTrue(torch.allclose(got, want, atol=1e-12), got)
            same = rbf.round_dist_convolved_target(pr, 1, t, torch.tensor([1]), -2, 2)
            want_same = torch.tensor([[0.0, 0.0, 0.1, 0.6, 0.3]], dtype=torch.float64)
            self.assertTrue(torch.allclose(same, want_same, atol=1e-12), same)
        with self.subTest(case="delta_round_dist_equals_teacher_next_round_source"):
            # Stufe 1 ganz auf dem beobachteten Rundenrest = Verschiebung und Spiegelung des Bestands.
            g = torch.Generator().manual_seed(11)
            n, b = 40, BOUND
            t = torch.softmax(torch.randn(n, K, generator=g), dim=-1)
            shift = torch.randint(-b, b + 1, (n,), generator=g)
            sign = torch.where(torch.rand(n, generator=g) < 0.5, -1, 1).long()
            pr = F.one_hot(shift + b, 2 * b + 1).float()
            got = rbf.round_dist_convolved_target(pr, b, t, sign, K_MIN, K_MAX)
            want = shift_teacher_probs(t, shift, sign=sign, k_min=K_MIN).double()
            self.assertTrue(torch.allclose(got, want, atol=1e-6))


class StageOne(unittest.TestCase):
    def test_targets_clamped_and_masked(self):
        idx, ok = rbf.round_margin_targets(torch.tensor([-9, -3, 0, 2, 7, 5]),
                                           torch.tensor([True, True, True, True, True, False]), 3)
        self.assertEqual(idx.tolist(), [0, 0, 3, 5, 6, 0])
        self.assertEqual(ok.tolist(), [True, True, True, True, True, False])
        for bad in (0, -1, 2.5, True):
            with self.assertRaises(ValueError):
                rbf.check_round_margin_bound(bad)

    def test_reshape_blocks(self):
        ckpt, net = trp._base_ckpt()
        model, _ = rbp.build_probe_model(ckpt, seed=3)
        ref, _ = rbp.build_probe_model(ckpt, seed=3)
        torch.manual_seed(99)
        before = torch.get_rng_state()
        rbf.make_round_blocks_round_margin(model, BOUND, seed=3)
        self.assertTrue(torch.equal(before, torch.get_rng_state()))
        self.assertEqual(model.round_margin_bound, BOUND)
        for blk, rblk in zip(model.margin_round_heads, ref.margin_round_heads):
            self.assertEqual(blk[2].out_features, 2 * BOUND + 1)
            self.assertTrue(torch.equal(blk[0].weight, rblk[0].weight))
        # deterministisch je Seed
        again, _ = rbp.build_probe_model(ckpt, seed=3)
        rbf.make_round_blocks_round_margin(again, BOUND, seed=3)
        for a, c in zip(model.margin_round_heads, again.margin_round_heads):
            self.assertTrue(torch.equal(a[2].weight, c[2].weight))
        with self.assertRaises(ValueError):
            rbf.make_round_blocks_round_margin(model, BOUND, seed=3)

    def test_loss_is_plain_ce_per_block(self):
        g = torch.Generator().manual_seed(2)
        n = 30
        logits = torch.randn(n, 4, 2 * BOUND + 1, generator=g)
        rounds = torch.randint(1, 6, (n,), generator=g)
        idx = torch.randint(0, 2 * BOUND + 1, (n,), generator=g)
        valid = torch.rand(n, generator=g) < 0.8
        rw = torch.rand(n, generator=g)
        l_b, w_b = rbf.round_margin_block_loss(logits, idx, valid, rounds, rw=rw)
        for b in range(4):
            s = (rounds == b + 1)
            w = valid.float() * rw * s.float()
            ce = F.cross_entropy(logits[:, b], idx, reduction="none")
            self.assertAlmostEqual(float(w_b[b]), float(w.sum()), places=5)
            if float(w.sum()) > 0:
                self.assertAlmostEqual(float(l_b[b]), float((ce * w).sum() / w.sum()), places=5)

    def test_epoch_is_round_margin_loss_and_only_blocks_change(self):
        ckpt, net = trp._base_ckpt()
        data = trp._rows(net, n=128)
        model, _ = rbp.build_probe_model(ckpt, seed=5)
        ref, _ = rbp.build_probe_model(ckpt, seed=5)
        cache, keep = trp._cache(model, *data)
        rbf.make_round_blocks_round_margin(model, BOUND, seed=5)
        rbf.make_round_blocks_round_margin(ref, BOUND, seed=5)
        g = torch.Generator().manual_seed(8)
        c = keep.numel()
        shift = torch.randint(-5, 6, (c,), generator=g)
        has = torch.rand(c, generator=g) < 0.9
        idx, ok = rbf.round_margin_targets(shift, has, BOUND)
        cache["block_round_margin"] = {"idx": idx, "valid": ok}
        rw = torch.ones(c)
        rw[::3] = 0.0
        before = {n: p.detach().clone() for n, p in model.named_parameters()}
        opt = torch.optim.SGD(rbp.block_parameters(model), lr=1.0)
        n = data[2].numel()
        rbp.train_blocks_epoch(model, opt, cache, rw, n, n, torch.Generator().manual_seed(0),
                               torch.device("cpu"), 0.2)
        ropt = torch.optim.SGD(rbp.block_parameters(ref), lr=1.0)
        rl = rbp.round_logits_of(ref, cache["feats"].float())
        l_b, _ = rbf.round_margin_block_loss(rl, idx, ok, cache["rounds"], rw=rw)
        (0.2 * l_b.sum()).backward()
        ropt.step()
        for (name, p), q in zip(model.margin_round_heads.named_parameters(),
                                ref.margin_round_heads.parameters()):
            self.assertTrue(torch.allclose(p, q, atol=1e-6), name)
        for name, p in model.named_parameters():
            changed = not torch.equal(before[name], p.detach())
            self.assertEqual(changed, name.startswith(rbp.BLOCK_PREFIX), name)

    def test_checkpoint_round_trip_and_guards(self):
        ckpt, net = trp._base_ckpt()
        model, _ = rbp.build_probe_model(ckpt, seed=5)
        rbf.make_round_blocks_round_margin(model, BOUND, seed=5)
        hidden = int(model._round_block_dims[0])
        s1 = rbf.round_margin_checkpoint(rbf.round_margin_blocks_state(model), BOUND, "models/base.pth",
                                         "a" * 64, hidden, {"version": "g2-b87s1_r"})
        self.assertNotIn("model_state", s1)
        self.assertFalse(s1["playable"])
        self.assertEqual(s1["n_classes"], 2 * BOUND + 1)
        heads, b = rbf.load_round_margin_blocks(s1, "a" * 64, hidden)
        self.assertEqual(b, BOUND)
        x = torch.randn(5, hidden)
        r = torch.tensor([1, 2, 3, 4, 2])
        with torch.no_grad():
            p1 = rbf.round_margin_probs(heads, x, r)
            p2 = rbf.round_margin_probs(model.margin_round_heads, x, r)
        self.assertTrue(torch.allclose(p1, p2, atol=1e-6))
        self.assertTrue(torch.allclose(p1.sum(1), torch.ones(5), atol=1e-6))
        self.assertTrue(all(not p.requires_grad for p in heads.parameters()))
        with self.assertRaises(ValueError):  # andere Basis
            rbf.load_round_margin_blocks(s1, "b" * 64, hidden)
        with self.assertRaises(ValueError):  # andere Breite
            rbf.load_round_margin_blocks(s1, "a" * 64, hidden + 1)
        with self.assertRaises(ValueError):  # spielbarer Checkpoint ist keine Stufe 1
            rbf.load_round_margin_blocks(ckpt, "a" * 64, hidden)

    def test_metrics(self):
        # Treffer 0,94, sonst 0,01 (Summe 1): E[X] = 0,94 v + 0,01 (0 - v) = 0,93 v.
        probs = F.one_hot(torch.tensor([3, 4, 2]), 7).double() * 0.93 + 0.01
        m = rbf.round_margin_metrics(probs, torch.tensor([3, 4, 2]), 3)
        self.assertEqual(m["n_rows"], 3)
        self.assertAlmostEqual(m["mean_target"], 0.0)
        self.assertAlmostEqual(m["slope_target_on_pred"], 1.0 / 0.93, places=6)
        self.assertAlmostEqual(m["ce"], -float(torch.log(torch.tensor(0.94, dtype=torch.float64))), places=9)
        self.assertAlmostEqual(m["frac_target_at_edge"], 0.0)


def _stage2_setup(loss_form, mu=0.0):
    """Mini-Sonde fuer Stufe 2: Stufe-1-Bloecke (eigener Seed), Schueler und Referenz gleichen
    Starts, Cache mit Eintrag "block_round_dist" (zufaellige Lehrer-Tabelle in float16 wie im
    Bestand, Zeilen mit und ohne Quelle, beide Vorzeichen), eine SGD-Epoche ueber alle Zeilen.
    Rueckgabe (Modell nach der Epoche, Referenz vor der Epoche, Cache, rw, Q von Hand, gueltig)."""
    ckpt, net = trp._base_ckpt()
    data = trp._rows(net, n=128)
    s1_model, _ = rbp.build_probe_model(ckpt, seed=21)
    rbf.make_round_blocks_round_margin(s1_model, BOUND, seed=21)
    hidden = int(s1_model._round_block_dims[0])
    s1 = rbf.round_margin_checkpoint(rbf.round_margin_blocks_state(s1_model), BOUND, "b", "c" * 64,
                                     hidden, {})
    heads, b = rbf.load_round_margin_blocks(s1, "c" * 64, hidden)
    model, _ = rbp.build_probe_model(ckpt, seed=5)
    ref, _ = rbp.build_probe_model(ckpt, seed=5)
    cache, keep = trp._cache(model, *data)
    g = torch.Generator().manual_seed(31)
    c, m = keep.numel(), 9
    table = torch.softmax(torch.randn(m, K, generator=g), dim=-1).half()
    pos = torch.randint(-1, m, (c,), generator=g)
    shift = torch.randint(-3, 4, (c,), generator=g)
    sign = torch.where(torch.rand(c, generator=g) < 0.5, -1, 1).long()
    refs = torch.stack([pos, shift, sign], dim=1)
    cache["block_round_dist"] = rbf.block_round_dist_cache_entry(table, refs, mu, K_MIN, K_MAX, heads, b,
                                                                 loss_form=loss_form)
    rw = torch.ones(c)
    rw[::3] = 0.0
    opt = torch.optim.SGD(rbp.block_parameters(model), lr=1.0)
    n = data[2].numel()
    rbp.train_blocks_epoch(model, opt, cache, rw, n, n, torch.Generator().manual_seed(0),
                           torch.device("cpu"), 0.2)
    # Q von Hand: Lehrer gespiegelt (ohne Verschiebung), mit Stufe 1 gefaltet.
    feats = cache["feats"].float()
    with torch.no_grad():
        pr = rbf.round_margin_probs(heads, feats, cache["rounds"])
    t = table[pos.clamp(min=0)].float()
    t = torch.where((pos >= 0).view(-1, 1), t, torch.zeros_like(t))
    t = shift_teacher_probs(t, torch.zeros_like(sign), sign=sign, k_min=K_MIN)
    q = rbf.convolve_round_with_rest(pr, b, t, K_MIN, K_MAX).float()
    return model, ref, cache, rw, q, pos >= 0


def _assert_same_blocks(tc, model, ref):
    for (name, p), r in zip(model.margin_round_heads.named_parameters(),
                            ref.margin_round_heads.parameters()):
        tc.assertTrue(torch.allclose(p, r, atol=1e-6), name)


class StageTwoFull(unittest.TestCase):
    """g2-b87: volle Kreuzentropie ueber alle Bereiche gegen Q."""

    def test_full_loss_hand_example(self):
        logits = torch.tensor([[[0.0, 1.0, 2.0]]])          # ein Block, K = 3
        q = torch.tensor([[0.2, 0.3, 0.5]])
        l_b, w_b = rbf.round_dist_full_block_loss(logits, q, torch.tensor([True]), torch.tensor([1]),
                                                  rw=torch.tensor([2.0]))
        logz = torch.logsumexp(torch.tensor([0.0, 1.0, 2.0]), 0)
        want = -(0.2 * (0.0 - logz) + 0.3 * (1.0 - logz) + 0.5 * (2.0 - logz))
        self.assertAlmostEqual(float(l_b[0]), float(want), places=6)
        self.assertAlmostEqual(float(w_b[0]), 2.0, places=6)
        # Zeile ohne Quelle und Zeile anderer Runde tragen nichts bei
        logits2 = torch.zeros(3, 2, 3)
        l2, w2 = rbf.round_dist_full_block_loss(logits2, torch.full((3, 3), 1 / 3),
                                                torch.tensor([True, False, True]),
                                                torch.tensor([1, 1, 5]))
        self.assertEqual(w2.tolist(), [1.0, 0.0])
        self.assertAlmostEqual(float(l2[0]), float(torch.log(torch.tensor(3.0))), places=6)

    def test_gradient_goes_to_q_full_but_not_side_clipped(self):
        # Raster -2..2, m_now 0: Bereiche -2, -1, 0 Verlustseite, +1, +2 Siegseite. Eingetreten:
        # Sieg (M* = +1). Q hat 70 % der Masse auf der NICHT eingetretenen Seite.
        from margin_dist import margin_dist_decomposed_ce
        k_min, k_max = -2, 2
        q = torch.tensor([[0.35, 0.35, 0.0, 0.2, 0.1]])
        # Voller Verlust: Minimum bei softmax = Q -> Gradient dort 0, von dort weg nicht 0.
        lq_full = torch.log(q + 1e-12)
        logits = lq_full.clone().requires_grad_(True)
        l, _ = rbf.round_dist_full_block_loss(logits.view(1, 1, 5), q, torch.tensor([True]),
                                              torch.tensor([1]))
        l.sum().backward()
        self.assertLess(float(logits.grad.abs().max()), 1e-5)
        # Gradient des vollen Verlusts = softmax - Q (zeigt zu Q)
        start = torch.zeros(1, 5, requires_grad=True)
        l, _ = rbf.round_dist_full_block_loss(start.view(1, 1, 5), q, torch.tensor([True]),
                                              torch.tensor([1]))
        l.sum().backward()
        self.assertTrue(torch.allclose(start.grad, torch.softmax(torch.zeros(1, 5), -1) - q, atol=1e-6))
        # Beschnittene Variante bei mu 0, lambda 1 (Seite hart): an softmax = Q ist ihr Gradient
        # NICHT 0; sie schiebt die Masse auf die eingetretene Seite.
        logits_c = lq_full.clone().requires_grad_(True)
        idx = torch.tensor([3])                              # Zielbereich +1
        side_mix = torch.tensor([[1.0, 0.5]])
        ce = margin_dist_decomposed_ce(logits_c, idx, torch.zeros(1), k_min, k_max, True, side_mix,
                                       form_teacher=(q, torch.zeros(1), torch.tensor([True])))
        ce.sum().backward()
        self.assertGreater(float(logits_c.grad.abs().max()), 0.1)
        win_side = torch.tensor([False, False, False, True, True])
        # Abstieg erhoeht die Siegseite: Gradient dort negativ in Summe
        self.assertLess(float(logits_c.grad[0, win_side].sum()), 0.0)
        # Und die Verteilung, auf die die beschnittene Variante zielt, ist Q auf der Siegseite
        p_after = torch.softmax(lq_full - 5.0 * logits_c.grad, -1)
        self.assertGreater(float(p_after[0, win_side].sum()), float(q[0, win_side].sum()))

    def test_epoch_is_full_loss_by_hand(self):
        model, ref, cache, rw, q, valid = _stage2_setup(rbf.LOSS_FORM_FULL)
        ropt = torch.optim.SGD(rbp.block_parameters(ref), lr=1.0)
        rl = rbp.round_logits_of(ref, cache["feats"].float())
        logp = torch.log_softmax(rl[torch.arange(rl.shape[0]), (cache["rounds"] - 1).clamp(0, 3)], -1)
        ce = -(q * logp).sum(1)
        w = valid.float() * rw
        loss = 0.0
        for blk in range(4):
            s = (cache["rounds"] == blk + 1).float() * w
            if float(s.sum()) > 0:
                loss = loss + (ce * s).sum() / s.sum()
        (0.2 * loss).backward()
        ropt.step()
        _assert_same_blocks(self, model, ref)
        self.assertTrue(torch.allclose(q[valid].sum(1), torch.ones(int(valid.sum())), atol=5e-3))

    def test_mu_rules(self):
        self.assertEqual(rbf.check_stage2_mu(None, rbf.LOSS_FORM_FULL), 0.0)
        self.assertEqual(rbf.check_stage2_mu(0, rbf.LOSS_FORM_FULL), 0.0)
        with self.assertRaises(ValueError):
            rbf.check_stage2_mu(0.5, rbf.LOSS_FORM_FULL)
        with self.assertRaises(ValueError):
            rbf.check_stage2_mu(None, rbf.LOSS_FORM_SIDE_CLIPPED)
        self.assertEqual(rbf.check_stage2_mu(0.3, rbf.LOSS_FORM_SIDE_CLIPPED), 0.3)
        self.assertEqual(rbf.STAGE2_TARGET_LOSS_FORM["round_dist_convolved"], "full_distribution")
        self.assertEqual(rbf.STAGE2_TARGET_LOSS_FORM["round_dist_convolved_side_clipped"], "side_clipped")


class StageTwo(unittest.TestCase):
    """Vergleichsvariante `round_dist_convolved_side_clipped`."""

    def test_epoch_is_form_teacher_loss_with_convolution(self):
        model, ref, cache, rw, q, valid = _stage2_setup(rbf.LOSS_FORM_SIDE_CLIPPED, mu=0.0)
        c = q.shape[0]
        ropt = torch.optim.SGD(rbp.block_parameters(ref), lr=1.0)
        rl = rbp.round_logits_of(ref, cache["feats"].float())
        l_r, _ = margin_round_block_loss(rl, cache["m_eff"], cache["m_now"], cache["outcome"], K_MIN,
                                         K_MAX, True, cache["rounds"], rw=rw, side_mix=cache["side_mix"],
                                         form_teacher=(q, torch.zeros(c), valid))
        (0.2 * l_r.sum()).backward()
        ropt.step()
        _assert_same_blocks(self, model, ref)

    def test_exclusive_with_other_targets(self):
        ckpt, net = trp._base_ckpt()
        data = trp._rows(net, n=64)
        model, _ = rbp.build_probe_model(ckpt, seed=5)
        cache, keep = trp._cache(model, *data)
        c = keep.numel()
        cache["block_round_margin"] = {"idx": torch.zeros(c, dtype=torch.long),
                                       "valid": torch.ones(c, dtype=torch.bool)}
        cache["block_form_sigma"] = torch.ones(c)
        opt = torch.optim.SGD(rbp.block_parameters(model), lr=1.0)
        with self.assertRaises(ValueError):
            rbp.train_blocks_epoch(model, opt, cache, torch.ones(c), 64, 64,
                                   torch.Generator().manual_seed(0), torch.device("cpu"), 0.2)


class ExistingUnchanged(unittest.TestCase):
    def test_existing_unchanged(self):
        with self.subTest(case="existing_choices_and_default_record"):
            self.assertEqual(rbf.BLOCK_TARGET_CHOICES[:3], ("hard", "soft_form", "teacher_next_round"))
            rec = rbp.block_form_record()
            self.assertEqual(set(rec), {"block_head", "block_target", "block_form_sigma_by_round",
                                        "block_form_sigma_source", "target", "tool"})
            self.assertNotIn("playable", rec)
        with self.subTest(case="shift_teacher_probs_hand_example"):
            # Bestandsquelle von teacher_next_round: Werte -2..2, Lehrer 0/0,1/0,6/0,3/0.
            t = torch.tensor([[0.0, 0.1, 0.6, 0.3, 0.0]])
            up = shift_teacher_probs(t, torch.tensor([1]))
            self.assertTrue(torch.allclose(up, torch.tensor([[0.0, 0.0, 0.1, 0.6, 0.3]])))
            mir = shift_teacher_probs(t, torch.tensor([1]), sign=torch.tensor([-1]), k_min=-2)
            self.assertTrue(torch.allclose(mir, torch.tensor([[0.0, 0.0, 0.3, 0.6, 0.1]])))
            edge = shift_teacher_probs(t, torch.tensor([2]))
            self.assertTrue(torch.allclose(edge, torch.tensor([[0.0, 0.0, 0.0, 0.1, 0.9]])))


if __name__ == "__main__":
    unittest.main()
