"""Folgearme am Wert-Turm (evaluations/PREREG_entity_shared_base_towers.md par.5c, par.5d, par.5e):
g2-b42, g2-b43, g2-b44, g2-b45, g2-b46, g2-b49, g2-b51, g2-b65. Mini-Netz, CPU, ohne Daten, ohne Training
ueber mehr als einen Mini-Batch.

Geprueft je Knopf: Default = Bestand (bitgleich), Ausgabeformen, eingefrorene Parameter ohne
Gradient, Pruefungen vor dem Datenaufbau (train.py), Rezepte gegen den echten Parser, Hilfen der
Kette (Einfrier-Epoche, Namen der Zwischenstaende).

Aufruf: python -X utf8 -m unittest tools.tests.test_towers_value_arms
"""
from __future__ import annotations

import math
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO / "tools"))
sys.path.append(str(REPO / "tools" / "tests"))

import torch  # noqa: E402

import test_towers_followup_arms as fa  # noqa: E402
from neural_net import build_model_from_checkpoint, named_outputs  # noqa: E402
from entity_towers_net import (POLICY_TOWER_PREFIXES, VALUE_TOWER_PREFIXES,  # noqa: E402
                               MosaicEntityTowersNet, ParametricMarginLogits, PARAM_START_SD,
                               towers_model_kwargs_from_state, towers_state_with_value_block_copy,
                               towers_state_without_value_tower)
import margin_dist  # noqa: E402
import margin_form_teacher as mft  # noqa: E402

SMALL = fa.SMALL
K = SMALL["margin_k_max"] - SMALL["margin_k_min"] + 1
S1 = ("conv.", "flat_branch.")


def _net(seed=7, **kw):
    return fa._net(seed=seed, **kw)


def _value_loss(net, planes, flat):
    """Ein Verlust, der nur am Margin-Ausgang haengt (Kreuzentropie gegen Bereich 0)."""
    lg = named_outputs(net, net(planes, flat))["margin_logits"]
    return (lg.logsumexp(-1) - lg[:, 0]).sum()


def _grads(net):
    return {n: (None if p.grad is None else p.grad.detach().clone()) for n, p in net.named_parameters()}


# ------------------------------------------------------------------ Defaults
class DefaultsAreExisting(unittest.TestCase):
    def test_new_kwargs_default_build_bit_identical(self):
        a, b = _net(), _net(value_block=False, value_head_param=None)
        sa, sb = a.state_dict(), b.state_dict()
        self.assertEqual(list(sa), list(sb))
        self.assertTrue(fa._states_equal(sa, sb))
        self.assertIsNone(a.value_base_grad_scale)
        self.assertFalse(a.has_value_block)
        planes, flat = fa._inputs(a)
        a.eval(), b.eval()
        with torch.no_grad():
            for x, y in zip(a(planes, flat), b(planes, flat)):
                self.assertTrue(torch.equal(x, y))

    def test_kwargs_from_existing_state_empty(self):
        self.assertEqual(towers_model_kwargs_from_state(_net().state_dict()), {})

    def test_default_value_tower_gets_no_base_gradient(self):
        net = _net().train()
        planes, flat = fa._inputs(net)
        _value_loss(net, planes, flat).backward()
        g = _grads(net)
        self.assertTrue(all(g[n] is None or not g[n].any() for n in g if n.startswith(S1)))

    def test_default_freeze_unchanged(self):
        net = _net()
        n_train, n_frozen = net.freeze_base_and_policy()
        self.assertTrue(all(not p.requires_grad for n, p in net.named_parameters()
                            if not n.startswith(VALUE_TOWER_PREFIXES)))
        self.assertTrue(all(p.requires_grad for n, p in net.named_parameters()
                            if n.startswith(VALUE_TOWER_PREFIXES)))
        self.assertGreater(n_train, 0)
        self.assertGreater(n_frozen, 0)


# ------------------------------------------------------------------ g2-b44 / g2-b46
class ValueBaseGradScale(unittest.TestCase):
    def _grad_s1(self, scale):
        net = _net().train()
        net.value_base_grad_scale = scale
        planes, flat = fa._inputs(net)
        _value_loss(net, planes, flat).backward()
        return {n: p.grad.detach().clone() for n, p in net.named_parameters()
                if n.startswith(S1) and p.grad is not None}

    def test_forward_unchanged(self):
        a, b = _net().eval(), _net().eval()
        b.value_base_grad_scale = 0.1
        planes, flat = fa._inputs(a)
        with torch.no_grad():
            for x, y in zip(a(planes, flat), b(planes, flat)):
                self.assertTrue(torch.equal(x, y))

    def test_gradient_scaled(self):
        g1, g01 = self._grad_s1(1.0), self._grad_s1(0.1)
        self.assertTrue(g1)
        self.assertEqual(set(g1), set(g01))
        # atol relativ zur groessten Gradientenkomponente: Parameter mit nahezu verschwindendem
        # Gradienten (flat_branch.0.bias, |g| ~ 1e-7) tragen float32-Rundungsrauschen ~ 2e-8; mit
        # festem atol 1e-8 hing das Ergebnis an der Zufallsinitialisierung (rot ab Policy-Breite
        # 451, die den Zufallsstrom des Seeds verschiebt; gruen bei 415).
        atol = 1e-6 * max(float(g.abs().max()) for g in g1.values())
        for n in g1:
            self.assertTrue(torch.allclose(g01[n], 0.1 * g1[n], rtol=1e-4, atol=atol), n)
        self.assertTrue(any(g1[n].abs().sum() > 0 for n in g1))

    def test_phase2_trainable_base_freezes_policy_and_heads(self):
        net = _net()
        net.value_base_grad_scale = 0.01
        n_train, n_frozen = net.freeze_base_and_policy(freeze_base=False)
        for n, p in net.named_parameters():
            if n.startswith(POLICY_TOWER_PREFIXES + ("points_head.",)):
                self.assertFalse(p.requires_grad, n)
            elif n.startswith(S1 + VALUE_TOWER_PREFIXES):
                self.assertTrue(p.requires_grad, n)
        net.train()
        frozen = net.frozen_modules()
        self.assertTrue(frozen)
        self.assertTrue(all(not m.training for m in frozen))
        self.assertTrue(net.flat_branch.training)
        planes, flat = fa._inputs(net)
        _value_loss(net, planes, flat).backward()
        g = _grads(net)
        self.assertTrue(all(g[n] is None for n in g if n.startswith(POLICY_TOWER_PREFIXES)))
        self.assertTrue(any(g[n] is not None and g[n].abs().sum() > 0 for n in g if n.startswith(S1)))

    def test_freeze_value_tower(self):
        net = _net()
        net.value_base_grad_scale = 1.0
        n_train, n_frozen = net.freeze_value_tower()
        self.assertGreater(n_frozen, 0)
        self.assertTrue(all(not p.requires_grad for n, p in net.named_parameters()
                            if n.startswith(VALUE_TOWER_PREFIXES)))
        net.train()
        self.assertFalse(net.value_fusion.training)
        self.assertTrue(net.fusion.training)
        planes, flat = fa._inputs(net)
        _value_loss(net, planes, flat).backward()
        g = _grads(net)
        self.assertTrue(all(g[n] is None for n in g if n.startswith(VALUE_TOWER_PREFIXES)))
        # Stufe a: der Wert-Gradient laeuft durch den festen Turm in die Basis.
        self.assertTrue(any(g[n] is not None and g[n].abs().sum() > 0 for n in g if n.startswith(S1)))


# ------------------------------------------------------------------ g2-b45
class ValueBlock(unittest.TestCase):
    def test_copy_from_state_is_identical_to_base_net(self):
        base = _net()
        state = towers_state_with_value_block_copy(base.state_dict())
        torch.manual_seed(99)
        net = MosaicEntityTowersNet(**dict(SMALL, value_block=True))
        net.load_state_dict(state, strict=True)
        base.eval(), net.eval()
        planes, flat = fa._inputs(base)
        with torch.no_grad():
            for x, y in zip(base(planes, flat), net(planes, flat)):
                self.assertTrue(torch.allclose(x, y, atol=1e-6))
        self.assertEqual(towers_model_kwargs_from_state(state), {"value_block": True})
        # Ein Zustand, der den Block schon traegt, bleibt unveraendert.
        state2 = towers_state_with_value_block_copy(state)
        self.assertTrue(fa._states_equal(state, state2))

    def test_other_modules_paired_with_default_build(self):
        a, b = _net().state_dict(), _net(value_block=True).state_dict()
        self.assertTrue(fa._states_equal(a, b, list(a)))
        self.assertTrue(any(k.startswith("value_conv_block.") for k in b))

    def test_phase2_trains_block_not_base(self):
        net = _net(value_block=True)
        net.freeze_base_and_policy()
        self.assertTrue(all(p.requires_grad for n, p in net.named_parameters()
                            if n.startswith(("value_conv_block.", "value_conv_norm."))))
        net.train()
        planes, flat = fa._inputs(net)
        _value_loss(net, planes, flat).backward()
        g = _grads(net)
        self.assertTrue(all(g[n] is None for n in g if n.startswith(S1 + POLICY_TOWER_PREFIXES)))
        self.assertTrue(any(g[n] is not None and g[n].abs().sum() > 0
                            for n in g if n.startswith("value_conv_block.")))

    def test_cold_drop_then_copy(self):
        state = towers_state_with_value_block_copy(towers_state_without_value_tower(
            _net(value_block=True).state_dict()))
        self.assertTrue(any(k.startswith("value_conv_block.") for k in state))
        self.assertFalse(any(k.startswith("value_fusion.") for k in state))

    def test_export_writes_value_block_metadata_only_with_block(self):
        """tools/export_towers_onnx.py: Kennung `mosaic.value_block` = "1" genau bei Netzen mit
        Wert-Block (native Inferenz verlangt Kennung und Initializer zusammen); Bestand ohne
        Eintrag. Baut das Modell ueber `build_towers_model` wie der echte Export."""
        import tempfile
        import onnx
        from export_towers_onnx import (VALUE_BLOCK_META_KEY, VALUE_BLOCK_META_VALUE, TowersExportWrapper,
                                        build_towers_model, write_value_block_metadata)
        for with_block in (True, False):
            model, _hp = build_towers_model(fa._ckpt(_net(value_block=with_block).eval()), "test_b45")
            self.assertEqual(model.has_value_block, with_block)
            w = TowersExportWrapper(model).eval()
            planes, flat = fa._inputs(model, b=2)
            with tempfile.TemporaryDirectory() as d:
                path = Path(d) / "t.onnx"
                torch.onnx.export(w, (planes, flat), str(path), input_names=["planes", "state"],
                                  output_names=w.output_names(), opset_version=13, dynamo=False)
                self.assertEqual(write_value_block_metadata(path, model), with_block)
                proto = onnx.load(str(path))
            meta = {p.key: p.value for p in proto.metadata_props}
            # torch legt identische Initializer zusammen (hier: Block = Kopie des letzten Rumpf-Blocks)
            # und gibt die uebrigen Namen ueber Identity-Knoten aus; die native Inferenz liest beide
            # (entity_infer.rs `from_proto_with_scope`, Aliase).
            names = [t.name for t in proto.graph.initializer]
            names += [o for n in proto.graph.node if n.op_type == "Identity" for o in n.output]
            inits = [n for n in names if n.startswith("towers.value_conv_")]
            if with_block:
                self.assertEqual(meta.get(VALUE_BLOCK_META_KEY), VALUE_BLOCK_META_VALUE)
                self.assertTrue(inits)
            else:
                self.assertNotIn(VALUE_BLOCK_META_KEY, meta)
                self.assertFalse(inits)

    def test_a1_probe_loads_value_block(self):
        """tools/probes/round_block_probe.py (A1): ein Stand mit Wert-Block wird mit Block gebaut,
        seine Gewichte kommen aus dem Checkpoint, nur die Rundenbloecke sind neu, und die Sonde
        liest den Ausgang der Wert-Fusion hinter dem Block."""
        if str(REPO / "tools" / "probes") not in sys.path:
            sys.path.insert(0, str(REPO / "tools" / "probes"))
        from round_block_probe import build_probe_model, forward_features
        net = _net(value_block=True).eval()
        state = net.state_dict()
        model, report = build_probe_model(fa._ckpt(net), seed=1)
        self.assertTrue(model.has_value_block)
        own = model.state_dict()
        for k in state:
            if k.startswith(("value_conv_block.", "value_conv_norm.")):
                self.assertTrue(torch.equal(own[k], state[k]), k)
        self.assertTrue(all(k.startswith("margin_round_heads.") or k == "margin_round_mode"
                            for k in report["missing_keys"]), report["missing_keys"])
        planes, flat = fa._inputs(model, b=3)
        with torch.no_grad():
            shared, _ = forward_features(model, planes, flat)
            p_in, f_in = model.rescale_inputs(planes, flat)
            want = model.value_fusion(model._base_and_value_input(p_in, f_in)[1])
        self.assertTrue(torch.equal(shared, want))

    def test_checkpoint_round_trip(self):
        net = _net(value_block=True).eval()
        model, _ = build_model_from_checkpoint(fa._ckpt(net))
        model.eval()
        self.assertTrue(model.has_value_block)
        planes, flat = fa._inputs(net)
        with torch.no_grad():
            for x, y in zip(net(planes, flat), model(planes, flat)):
                self.assertTrue(torch.equal(x, y))


# ------------------------------------------------------------------ g2-b51
class ParametricHead(unittest.TestCase):
    def test_shape_and_sum(self):
        for mode in ("logistic", "logistic2"):
            net = _net(value_head_param=mode).eval()
            planes, flat = fa._inputs(net)
            with torch.no_grad():
                lg = named_outputs(net, net(planes, flat))["margin_logits"]
            self.assertEqual(tuple(lg.shape), (planes.shape[0], K), mode)
            self.assertTrue(torch.allclose(lg.exp().sum(-1), torch.ones(planes.shape[0]), atol=1e-5), mode)

    def test_start_location_zero_symmetric(self):
        net = _net(value_head_param="logistic").eval()
        planes, flat = fa._inputs(net)
        with torch.no_grad():
            p = named_outputs(net, net(planes, flat))["margin_logits"].exp()
        self.assertTrue(torch.allclose(p, p.flip(-1), atol=1e-6))
        s0 = PARAM_START_SD * math.sqrt(3.0) / math.pi
        self.assertAlmostEqual(s0, 11.47, places=2)

    def test_open_edges_and_finite_gradient(self):
        for mode, extra in (("logistic", []), ("logistic2", [0.0])):
            head = ParametricMarginLogits(-55, 55, mode)
            for mu, raw_s in ((0.0, -30.0), (0.0, 40.0), (200.0, 0.0), (-200.0, 0.0), (0.3, -5.0)):
                params = torch.tensor([[mu, raw_s] + [raw_s + e for e in extra]], requires_grad=True)
                lg = head(params)
                self.assertTrue(torch.isfinite(lg).all(), (mode, mu, raw_s))
                self.assertAlmostEqual(float(lg.detach().exp().sum()), 1.0, places=4)
                lg[0, 10].backward()
                self.assertTrue(torch.isfinite(params.grad).all(), (mode, mu, raw_s))
            # Lage weit jenseits des Rands: die Masse sammelt sich im Randbereich.
            p = head(torch.tensor([[200.0, 0.0] + extra])).exp()
            self.assertGreater(float(p[0, -1]), 0.99)

    def test_two_piece_with_equal_scales_equals_logistic(self):
        h1, h2 = ParametricMarginLogits(-55, 55, "logistic"), ParametricMarginLogits(-55, 55, "logistic2")
        params = torch.tensor([[3.7, 1.2], [-20.0, 3.0]])
        p3 = torch.cat([params, params[:, 1:2]], dim=1)
        self.assertTrue(torch.allclose(h1(params).exp(), h2(p3).exp(), atol=1e-6))

    def test_skew(self):
        h2 = ParametricMarginLogits(-55, 55, "logistic2")
        p = h2(torch.tensor([[0.0, 0.5, 3.0]])).exp()[0]
        c = torch.arange(-55, 56, dtype=torch.float32)
        self.assertGreater(float((p * c).sum()), 0.0)  # rechte Skala groesser: Masse nach rechts

    def test_rest_of_net_paired_and_round_trip(self):
        a = _net().state_dict()
        for mode in ("logistic", "logistic2"):
            net = _net(value_head_param=mode)
            s = net.state_dict()
            same = [k for k in a if not k.startswith("value_head.")]
            self.assertTrue(fa._states_equal(a, s, same), mode)
            self.assertEqual(towers_model_kwargs_from_state(s), {"value_head_param": mode})
            net.eval()
            model, _ = build_model_from_checkpoint(fa._ckpt(net))
            model.eval()
            planes, flat = fa._inputs(net)
            with torch.no_grad():
                for x, y in zip(net(planes, flat), model(planes, flat)):
                    self.assertTrue(torch.equal(x, y), mode)

    def test_onnx_export_parity_onnxruntime(self):
        """Export-Paritaet ueber onnxruntime (NICHT tract; die tract-Paritaet braucht die Engine,
        tools/probes/towers_parity.py, hier nicht gelaufen). Gilt fuer g2-b51 und g2-b45."""
        try:
            import onnxruntime as ort
        except ImportError:
            self.skipTest("onnxruntime nicht installiert")
        import tempfile
        from export_towers_onnx import TowersExportWrapper
        for kw in ({"value_head_param": "logistic"}, {"value_head_param": "logistic2"}, {"value_block": True}):
            net = _net(**kw).eval()
            w = TowersExportWrapper(net).eval()
            planes, flat = fa._inputs(net, b=3)
            names = w.output_names()
            with tempfile.TemporaryDirectory() as d:
                path = str(Path(d) / "t.onnx")
                torch.onnx.export(w, (planes, flat), path, input_names=["planes", "state"],
                                  output_names=names, opset_version=13, dynamo=False,
                                  dynamic_axes={"planes": {0: "b"}, "state": {0: "b"}})
                sess = ort.InferenceSession(path, providers=["CPUExecutionProvider"])
                got = sess.run(None, {"planes": planes.numpy(), "state": flat.numpy()})
            with torch.no_grad():
                want = w(planes, flat)
            for n, g, t in zip(names, got, want):
                self.assertTrue(torch.allclose(torch.from_numpy(g), t, atol=1e-4), (kw, n))

    def test_rejects_unknown_and_non_margin(self):
        with self.assertRaises(ValueError):
            _net(value_head_param="gauss")
        with self.assertRaises(ValueError):
            MosaicEntityTowersNet(**dict(SMALL, value_head_variant="wdl", value_head_param="logistic"))


# ------------------------------------------------------------------ g2-b49
class TeacherForm(unittest.TestCase):
    def test_target_mu_one_is_hard_and_mu_zero_is_cropped_teacher(self):
        idx = torch.tensor([2, 7])
        side = torch.zeros(2, K, dtype=torch.bool)
        side[0, :5] = True
        side[1, 6:] = True
        t = torch.rand(2, K)
        hard = torch.nn.functional.one_hot(idx, K).double()
        q1 = margin_dist.teacher_form_target(idx, side, t, torch.ones(2), torch.ones(2, dtype=torch.bool))
        self.assertTrue(torch.equal(q1, hard))
        q0 = margin_dist.teacher_form_target(idx, side, t, torch.zeros(2), torch.ones(2, dtype=torch.bool))
        self.assertTrue(torch.allclose(q0.sum(-1), torch.ones(2, dtype=torch.float64)))
        self.assertTrue(bool((q0[~side] == 0).all()))
        qi = margin_dist.teacher_form_target(idx, side, t, torch.zeros(2), torch.zeros(2, dtype=torch.bool))
        self.assertTrue(torch.equal(qi, hard))

    def test_shift(self):
        p = torch.zeros(1, K)
        p[0, 3] = 0.6
        p[0, K - 1] = 0.4
        out = margin_dist.shift_teacher_probs(p, torch.tensor([2]))
        self.assertAlmostEqual(float(out[0, 5]), 0.6, places=6)
        self.assertAlmostEqual(float(out[0, K - 1]), 0.4, places=6)
        self.assertTrue(torch.equal(margin_dist.shift_teacher_probs(p, torch.tensor([0])), p))
        down = margin_dist.shift_teacher_probs(p, torch.tensor([-5]))
        self.assertAlmostEqual(float(down[0, 0]), 0.6, places=6)       # 3 - 5 kappt am unteren Rand
        self.assertAlmostEqual(float(down[0, K - 6]), 0.4, places=6)
        self.assertAlmostEqual(float(down.sum()), 1.0, places=6)

    def test_decomposed_ce_mu_one_equals_hard(self):
        g = torch.Generator().manual_seed(3)
        n = 12
        logits = torch.randn(n, K, generator=g)
        m_star = torch.randint(-6, 7, (n,), generator=g).float()
        m_now = torch.randint(-3, 4, (n,), generator=g).float()
        wdl = (m_star > 0).float()
        mix = torch.stack([torch.full((n,), 0.3), torch.rand(n, generator=g)], 1)
        k0, k1 = SMALL["margin_k_min"], SMALL["margin_k_max"]
        base, _ = margin_dist.margin_dist_loss(logits, m_star, m_now, wdl, k0, k1, True, side_mix=mix)
        teach = (torch.rand(n, K, generator=g), torch.ones(n), torch.ones(n, dtype=torch.bool))
        same, _ = margin_dist.margin_dist_loss(logits, m_star, m_now, wdl, k0, k1, True, side_mix=mix,
                                               form_teacher=teach)
        self.assertAlmostEqual(float(base), float(same), places=5)
        teach0 = (teach[0], torch.zeros(n), teach[2])
        other, _ = margin_dist.margin_dist_loss(logits, m_star, m_now, wdl, k0, k1, True, side_mix=mix,
                                                form_teacher=teach0)
        self.assertNotAlmostEqual(float(base), float(other), places=4)
        with self.assertRaises(ValueError):
            margin_dist.margin_dist_loss(logits, m_star, m_now, wdl, k0, k1, True, form_teacher=teach)

    # ---- par.5b (PREREG_entity_g2_window.md, ENTSCHEID 2026-12-08): --margin-form-teacher-scope
    def _scope_data(self, n=12, seed=5):
        g = torch.Generator().manual_seed(seed)
        logits = torch.randn(n, K, generator=g, dtype=torch.float64)
        m_star = torch.randint(-6, 7, (n,), generator=g).double()
        m_star = torch.where(m_star == 0, torch.ones_like(m_star), m_star)
        m_now = torch.randint(-3, 4, (n,), generator=g).double()
        wdl = (m_star > 0).double()
        mix = torch.stack([torch.rand(n, generator=g, dtype=torch.float64),
                           torch.rand(n, generator=g, dtype=torch.float64)], 1)
        t = torch.softmax(torch.randn(n, K, generator=g, dtype=torch.float64) * 2.0, -1)
        k0, k1 = SMALL["margin_k_min"], SMALL["margin_k_max"]
        idx, _ = margin_dist.margin_target_bins(m_star, m_now, wdl, k0, k1, True)
        return logits, m_star, m_now, wdl, mix, t, idx, k0, k1

    def _ce(self, logits, idx, m_now, mix, k0, k1, teach=None, **kw):
        return margin_dist.margin_dist_decomposed_ce(logits, idx, m_now, k0, k1, True, mix,
                                                     form_teacher=teach, **kw)

    def test_scope_form_is_bit_identical_to_existing(self):
        logits, m_star, m_now, wdl, mix, t, idx, k0, k1 = self._scope_data()
        n = logits.shape[0]
        teach = (t, torch.full((n,), 0.3), torch.ones(n, dtype=torch.bool))
        old = self._ce(logits, idx, m_now, mix, k0, k1, teach)
        new = self._ce(logits, idx, m_now, mix, k0, k1, teach, form_teacher_scope="form")
        self.assertTrue(torch.equal(old, new))
        # Ohne Lehrer aendert der Schalter ebenfalls nichts.
        self.assertTrue(torch.equal(self._ce(logits, idx, m_now, mix, k0, k1),
                                    self._ce(logits, idx, m_now, mix, k0, k1,
                                             form_teacher_scope="full")))
        with self.assertRaises(ValueError):
            self._ce(logits, idx, m_now, mix, k0, k1, teach, form_teacher_scope="side")

    def test_scope_full_mu_one_equals_existing_without_teacher(self):
        logits, m_star, m_now, wdl, mix, t, idx, k0, k1 = self._scope_data()
        n = logits.shape[0]
        teach = (t, torch.ones(n), torch.ones(n, dtype=torch.bool))
        base = self._ce(logits, idx, m_now, mix, k0, k1)
        full = self._ce(logits, idx, m_now, mix, k0, k1, teach, form_teacher_scope="full")
        self.assertTrue(torch.equal(base, full))
        # Skalares mu wie in einer Zeile mit Rundfunk.
        full_s = self._ce(logits, idx, m_now, mix, k0, k1, (t, torch.ones(1), teach[2]),
                          form_teacher_scope="full")
        self.assertTrue(torch.equal(base, full_s))
        # Auf Verlust-Ebene (Hauptausgang, je Runde, Bloecke) ebenso.
        l_base, _ = margin_dist.margin_dist_loss(logits, m_star, m_now, wdl, k0, k1, True, side_mix=mix)
        l_full, _ = margin_dist.margin_dist_loss(logits, m_star, m_now, wdl, k0, k1, True, side_mix=mix,
                                                 form_teacher=teach, form_teacher_scope="full")
        self.assertTrue(torch.equal(l_base, l_full))
        rounds = torch.arange(n) % 5 + 1
        blk = logits.unsqueeze(1).expand(n, 4, K)
        b0, w0 = margin_dist.margin_round_block_loss(blk, m_star, m_now, wdl, k0, k1, True, rounds,
                                                     side_mix=mix)
        b1, w1 = margin_dist.margin_round_block_loss(blk, m_star, m_now, wdl, k0, k1, True, rounds,
                                                     side_mix=mix, form_teacher=teach,
                                                     form_teacher_scope="full")
        self.assertTrue(torch.equal(b0, b1))
        self.assertTrue(torch.equal(w0, w1))

    def test_scope_full_mu_zero_student_equal_teacher_has_zero_grad_and_ignores_outcome(self):
        logits, m_star, m_now, wdl, mix, t, idx, k0, k1 = self._scope_data()
        n = logits.shape[0]
        teach = (t, torch.zeros(n), torch.ones(n, dtype=torch.bool))
        student = t.log().clone().requires_grad_(True)  # softmax(student) = T
        loss = self._ce(student, idx, m_now, mix, k0, k1, teach, form_teacher_scope="full")
        loss.sum().backward()
        self.assertLess(float(student.grad.abs().max()), 1e-12)
        # Wert = Entropie von T, unabhaengig von side_mix und vom Partie-Ergebnis.
        ent = -(t * t.log()).sum(-1)
        self.assertTrue(torch.allclose(loss.detach(), ent, atol=1e-12))
        mix2 = torch.stack([1.0 - mix[:, 0], 1.0 - mix[:, 1]], 1)
        idx2 = (K - 1) - idx  # anderes Ergebnis, andere Seite
        other = self._ce(t.log(), idx2, m_now, mix2, k0, k1, teach, form_teacher_scope="full")
        self.assertTrue(torch.equal(loss.detach(), other))
        # Ausgang: Bloecke mit denselben Logits ergeben dieselben Zeilenverluste wie der Hauptausgang.
        rounds = torch.arange(n) % 4 + 1
        blk = t.log().unsqueeze(1).expand(n, 4, K)
        b, w = margin_dist.margin_round_block_loss(blk, m_star, m_now, wdl, k0, k1, True, rounds,
                                                   side_mix=mix, form_teacher=teach,
                                                   form_teacher_scope="full")
        m, mw = margin_dist.margin_dist_loss_by_round(t.log(), m_star, m_now, wdl, k0, k1, True, rounds,
                                                      side_mix=mix2, num_rounds=4, form_teacher=teach,
                                                      form_teacher_scope="full")
        self.assertTrue(torch.allclose(b, m, atol=1e-12))
        self.assertTrue(torch.equal(w, mw))

    def test_scope_full_moves_side_mass_toward_teacher_form_does_not(self):
        """Lehrer mit 70 % Masse auf der NICHT eingetretenen Seite; mu = 0, lambda = 1."""
        k0, k1 = SMALL["margin_k_min"], SMALL["margin_k_max"]
        m_star, m_now, wdl = torch.tensor([3.0]), torch.tensor([0.0]), torch.tensor([1.0])
        idx, _ = margin_dist.margin_target_bins(m_star, m_now, wdl, k0, k1, False)
        pos = margin_dist.margin_side_positive(m_now, k0, k1, False, 1, "cpu", torch.float64)[0]
        t = torch.zeros(1, K, dtype=torch.float64)
        t[0, ~pos] = 0.7 / float((~pos).sum())
        t[0, pos] = 0.3 / float(pos.sum())
        mix = torch.tensor([[1.0, 0.5]], dtype=torch.float64)
        teach = (t, torch.zeros(1), torch.ones(1, dtype=torch.bool))

        def neg_mass_after_step(scope):
            lg = torch.zeros(1, K, dtype=torch.float64, requires_grad=True)
            loss = margin_dist.margin_dist_decomposed_ce(lg, idx, m_now, k0, k1, False, mix,
                                                         form_teacher=teach, form_teacher_scope=scope)
            loss.sum().backward()
            with torch.no_grad():
                before = float(torch.softmax(lg, -1)[0, ~pos].sum())
                after = float(torch.softmax(lg - 0.5 * lg.grad, -1)[0, ~pos].sum())
            return before, after

        b_full, a_full = neg_mass_after_step("full")
        b_form, a_form = neg_mass_after_step("form")
        self.assertGreater(a_full, b_full)   # Richtung Lehrer (0,7 auf der Verlustseite)
        self.assertLess(a_form, b_form)      # Bestand: Seite folgt dem Ergebnis, nicht dem Lehrer

    def test_scope_full_invalid_rows_get_existing_loss(self):
        logits, m_star, m_now, wdl, mix, t, idx, k0, k1 = self._scope_data()
        n = logits.shape[0]
        valid = torch.arange(n) % 3 != 0
        teach = (t, torch.full((n,), 0.25), valid)
        base = self._ce(logits, idx, m_now, mix, k0, k1)
        full = self._ce(logits, idx, m_now, mix, k0, k1, teach, form_teacher_scope="full")
        self.assertTrue(torch.equal(full[~valid], base[~valid]))
        self.assertFalse(torch.allclose(full[valid], base[valid]))
        ce_t = -(t * torch.log_softmax(logits, -1)).sum(-1)
        want = 0.25 * base + 0.75 * ce_t
        self.assertTrue(torch.allclose(full[valid], want[valid], atol=1e-12))
        # T = 0 in einer gueltigen Zeile: Lehrer-Term exakt 0.
        t0 = t.clone()
        t0[1] = 0.0
        z = self._ce(logits, idx, m_now, mix, k0, k1, (t0, torch.zeros(n), torch.ones(n, dtype=torch.bool)),
                     form_teacher_scope="full")
        self.assertEqual(float(z[1]), 0.0)

    def test_next_round_rows(self):
        g = torch.tensor([0, 0, 0, 0, 1, 1, 1, 2])
        r = torch.tensor([1, 1, 2, 4, 1, 2, 2, 5])
        self.assertEqual(mft.next_round_rows(g, r).tolist(), [2, 2, -1, -1, 5, -1, -1, -1])
        with self.assertRaises(ValueError):
            mft.next_round_rows(torch.tensor([0, 0]), torch.tensor([2, 1]))

    def test_reference_and_batch(self):
        class _Ds:
            rounds = torch.tensor([1, 1, 2, 2, 3, 1, 2])
            margin_eff_final = torch.tensor([5., 5., 5., 5., 5., -3., -3.])
            margin_now = torch.tensor([0., 1., 2., 3., 6., 0., -2.])
            game_index = torch.tensor([0, 0, 0, 0, 0, 1, 1])
        ds = _Ds()
        rows, ref = mft.teacher_reference(ds, "next_round")
        self.assertEqual(rows.tolist(), [2, 4, 6])
        self.assertEqual(ref[:, 0].tolist(), [0, 0, 1, 1, -1, 2, -1])
        self.assertEqual(ref[:, 1].tolist(), [2, 1, 4, 3, 0, -2, 0])
        rows_s, ref_s = mft.teacher_reference(ds, "same")
        self.assertEqual(rows_s.tolist(), list(range(7)))
        table = torch.rand(3, K).half()
        probs, mu, valid = mft.form_teacher_for_batch(table, ref, 0.5, "cpu")
        self.assertEqual(tuple(probs.shape), (7, K))
        self.assertEqual(valid.tolist(), [True, True, True, True, False, True, False])
        self.assertTrue(torch.allclose(probs[0], margin_dist.shift_teacher_probs(table[0:1].float(),
                                                                                 torch.tensor([2]))[0]))
        self.assertTrue(bool((probs[4] == 0).all()))
        self.assertTrue(torch.equal(mu, torch.full((7,), 0.5)))

    def test_next_round_player_switch(self):
        """Perspektive am Rundenwechsel: M* und m_now stehen aus Sicht des Spielers am Zug. Sagt
        der Lehrer am Folgezustand j den WAHREN Rest (M*_j - m_now_j) voraus, muss der
        transportierte Rest an jeder Zeile i der wahre Rest M*_i - m_now_i sein, auch wenn an j
        der andere Spieler am Zug ist."""
        class _Ds:
            # Partie 0: Spieler 0, 1, 0 | 1, 0 | 1 (Runde 2 und 3 beginnt Spieler 1), Endmargin
            # Spieler 0 = +4; verbuchter Stand aus Sicht von Spieler 0: 0, 0, 1 | 2, 2 | 3.
            # Partie 1: Spieler 0, 1 | 0, Endmargin Spieler 0 = -3; Stand 0, 0 | -1.
            rounds = torch.tensor([1, 1, 1, 2, 2, 3, 1, 1, 2])
            margin_eff_final = torch.tensor([4., -4., 4., -4., 4., -4., -3., 3., -3.])
            margin_now = torch.tensor([0., 0., 1., -2., 2., -3., 0., 0., -1.])
            game_index = torch.tensor([0, 0, 0, 0, 0, 0, 1, 1, 1])
        ds = _Ds()
        k0 = SMALL["margin_k_min"]
        true_rest = (ds.margin_eff_final - ds.margin_now).long()
        rows, ref = mft.teacher_reference(ds, "next_round")
        self.assertEqual(rows.tolist(), [3, 5, 8])
        table = torch.nn.functional.one_hot(true_rest[rows] - k0, K).half()
        probs, _, valid = mft.form_teacher_for_batch(table, ref, 0.5, "cpu", k_min=k0)
        self.assertEqual(valid.tolist(), [True, True, True, True, True, False, True, True, False])
        for i in range(9):
            if not bool(valid[i]):
                continue
            want = torch.nn.functional.one_hot(true_rest[i] - k0, K).float()
            self.assertTrue(torch.equal(probs[i], want), (i, probs[i].argmax().item() + k0,
                                                          int(true_rest[i])))

    def test_shift_with_sign(self):
        k0 = SMALL["margin_k_min"]
        p = torch.zeros(2, K)
        p[:, 1 - k0] = 0.7        # Wert +1
        p[:, 4 - k0] = 0.3        # Wert +4
        same = margin_dist.shift_teacher_probs(p, torch.tensor([2, 2]))
        self.assertTrue(torch.equal(margin_dist.shift_teacher_probs(p, torch.tensor([2, 2]),
                                                                    sign=torch.tensor([1, 1]), k_min=k0), same))
        flip = margin_dist.shift_teacher_probs(p, torch.tensor([2, 0]), sign=torch.tensor([-1, -1]), k_min=k0)
        self.assertAlmostEqual(float(flip[0, 1 - k0]), 0.7, places=6)   # -1 + 2
        self.assertAlmostEqual(float(flip[0, -2 - k0]), 0.3, places=6)  # -4 + 2
        self.assertAlmostEqual(float(flip[1, -1 - k0]), 0.7, places=6)
        self.assertAlmostEqual(float(flip[1, -4 - k0]), 0.3, places=6)
        with self.assertRaises(ValueError):
            margin_dist.shift_teacher_probs(p, torch.tensor([0, 0]), sign=torch.tensor([1, 1]))
        with self.assertRaises(ValueError):
            margin_dist.shift_teacher_probs(p, torch.tensor([0, 0]), sign=torch.tensor([0, 1]), k_min=k0)

    def test_stored_table_roundtrip_and_guards(self):
        """Gespeichertes Feld: erster Lauf rechnet und legt ab, zweiter liest (ohne Lehrer-Rechnung),
        anderer Schluessel = andere Datei, verdorbene Datei = harter Fehler, ohne store keine Datei."""
        import os
        import tempfile

        class _Ds:
            rounds = torch.tensor([1, 1, 2, 2, 3])
            margin_eff_final = torch.tensor([3., -3., 3., -3., 3.])
            margin_now = torch.tensor([0., 0., 1., -1., 2.])
            game_index = torch.tensor([0, 0, 0, 0, 0])
            window_cache_key_full = "f" * 32

        calls = []

        def fake_probs(teacher, dataset, rows, device, batch_size=4096, progress_every=0, output="main"):
            calls.append(rows.clone())
            return (torch.arange(rows.numel() * K, dtype=torch.float32).view(-1, K) / 100.0).half()

        orig = mft.teacher_probs_for_rows
        mft.teacher_probs_for_rows = fake_probs
        try:
            with tempfile.TemporaryDirectory() as d:
                ds = _Ds()
                ds.cache_path_h5 = os.path.join(d, ".cache_abc.h5")
                store = {"teacher_sha256": "0" * 64, "k_min": SMALL["margin_k_min"],
                         "k_max": SMALL["margin_k_max"], "residual": True}
                t1, frac1, info1 = mft.attach_teacher_form(ds, None, "next_round", "cpu", store=store)
                self.assertEqual(info1["status"], "gerechnet und gespeichert")
                self.assertTrue(os.path.basename(info1["path"]).startswith(".teacher_form_"))
                self.assertEqual(os.path.dirname(info1["path"]), os.path.abspath(d))
                ref1 = ds.margin_form_teacher_ref.clone()
                t2, frac2, info2 = mft.attach_teacher_form(ds, None, "next_round", "cpu", store=store)
                self.assertEqual(info2["status"], "geladen")
                self.assertEqual(len(calls), 1)
                self.assertTrue(torch.equal(t1, t2))
                self.assertTrue(torch.equal(ref1, ds.margin_form_teacher_ref))
                self.assertEqual(frac1, frac2)
                # Anderer Lehrer -> anderer Schluessel, eigene Datei.
                _, _, info3 = mft.attach_teacher_form(ds, None, "next_round", "cpu",
                                                      store=dict(store, teacher_sha256="1" * 64))
                self.assertNotEqual(info3["path"], info1["path"])
                self.assertEqual(len(calls), 2)
                # Verdorbene Datei unter dem richtigen Namen: harter Fehler, kein Ueberschreiben.
                bad = torch.load(info1["path"], weights_only=True)
                bad["rows"] = bad["rows"] + 1
                torch.save(bad, info1["path"])
                with self.assertRaises(ValueError):
                    mft.attach_teacher_form(ds, None, "next_round", "cpu", store=store)
                # Ohne store: keine neue Datei.
                before = sorted(os.listdir(d))
                mft.attach_teacher_form(ds, None, "same", "cpu")
                self.assertEqual(sorted(os.listdir(d)), before)
                # Ohne Fenster-Schluessel mit store: Fehler.
                ds2 = _Ds()
                ds2.window_cache_key_full = None
                ds2.cache_path_h5 = ds.cache_path_h5
                with self.assertRaises(ValueError):
                    mft.attach_teacher_form(ds2, None, "next_round", "cpu", store=store)
        finally:
            mft.teacher_probs_for_rows = orig

    def test_table_material_depends_on_every_field(self):
        base = dict(window_key_full="a" * 32, n_rows=10, teacher_sha256="b" * 64, source="next_round",
                    k_min=-55, k_max=55, residual=True, env_fingerprint="MOSAIC_X=1",
                    teacher_output="main")
        d0 = mft.teacher_table_digest(mft.teacher_table_material(**base))
        for key, other in (("window_key_full", "c" * 32), ("n_rows", 11), ("teacher_sha256", "d" * 64),
                           ("source", "same"), ("k_min", -54), ("k_max", 54), ("residual", False),
                           ("env_fingerprint", ""), ("teacher_output", "round_blocks")):
            d1 = mft.teacher_table_digest(mft.teacher_table_material(**dict(base, **{key: other})))
            self.assertNotEqual(d0, d1, key)

    def _round_dataset(self, net):
        """Datensatz-Attrappe mit get_batch: je Zeile Runde 1..5 im Flachvektor."""
        from config import FLAT_ROUND_INDEX, FLAT_ROUND_SCALE
        planes, flat = fa._inputs(net, b=10, seed=5)
        flat = flat.clone()
        rounds = torch.tensor([1, 2, 3, 4, 5, 1, 2, 3, 4, 5])
        flat[:, FLAT_ROUND_INDEX] = rounds.float() / FLAT_ROUND_SCALE

        class _Ds:
            bitpacked = False

            def get_batch(self, idx):
                return planes[idx], flat[idx]
        return _Ds(), planes, flat, rounds

    def _a1_teacher(self):
        """Lehrer mit A1-Bloecken, Haupt- und Blockkoepfe absichtlich verschieden."""
        net = _net(seed=9, margin_round_blocks="leaf")
        g = torch.Generator().manual_seed(41)
        with torch.no_grad():
            for i, blk in enumerate(net.margin_round_heads):
                for p in blk.parameters():
                    p.add_(torch.randn(p.shape, generator=g) * (0.5 + i))
        return net.eval()

    def test_output_main_is_margin_logits_and_round_blocks_is_block_of_row_round(self):
        net = self._a1_teacher()
        ds, planes, flat, rounds = self._round_dataset(net)
        rows = torch.arange(10)
        with torch.no_grad():
            heads = named_outputs(net, net(planes, flat))
        main = mft.teacher_probs_for_rows(net, ds, rows, "cpu", batch_size=4)
        dflt = mft.teacher_probs_for_rows(net, ds, rows, "cpu", batch_size=4, output="main")
        self.assertTrue(torch.equal(main, dflt))
        self.assertTrue(torch.equal(main, torch.softmax(heads["margin_logits"].float(), -1).half()))
        blk = mft.teacher_probs_for_rows(net, ds, rows, "cpu", batch_size=4, output="round_blocks")
        rl = torch.softmax(heads["margin_round_logits"].float(), -1).half()
        for i in range(10):
            r = int(rounds[i])
            want = main[i] if r == 5 else rl[i, r - 1]
            self.assertTrue(torch.equal(blk[i], want), (i, r))
            if r < 5:
                self.assertFalse(torch.allclose(blk[i].float(), main[i].float(), atol=1e-3), (i, r))
                other = rl[i, r % 4]  # Block einer anderen Runde
                self.assertFalse(torch.allclose(blk[i].float(), other.float(), atol=1e-3), (i, r))

    def test_round_blocks_without_blocks_aborts(self):
        net = _net().eval()
        self.assertIsNone(mft.check_teacher_output(net, "main"))
        self.assertIsNotNone(mft.check_teacher_output(net, "round_blocks"))
        self.assertIsNotNone(mft.check_teacher_output(net, "leaf"))
        self.assertIsNone(mft.check_teacher_output(self._a1_teacher(), "round_blocks"))
        ds, *_ = self._round_dataset(net)
        with self.assertRaises(ValueError):
            mft.teacher_probs_for_rows(net, ds, torch.arange(3), "cpu", output="round_blocks")
        with self.assertRaises(ValueError):
            mft.attach_teacher_form(ds, net, "same", "cpu", output="bogus")

    def test_teacher_compatibility(self):
        net = _net()
        self.assertIsNone(mft.check_teacher_compatible(net, SMALL["margin_k_min"], SMALL["margin_k_max"], True))
        self.assertIsNotNone(mft.check_teacher_compatible(net, -55, 55, True))
        self.assertIsNotNone(mft.check_teacher_compatible(net, SMALL["margin_k_min"], SMALL["margin_k_max"], False))


# ------------------------------------------------------------------ train.py
class TrainLoop(fa._EpochRun, unittest.TestCase):
    """Ein `_train_one_epoch`-Durchgang mit dem Lehrer-Feld im Batch und dem Schritt-Haken."""

    def _setup_mix(self, teacher=None):
        import train
        return train.LossSetup(
            destretch_a=0.0051, destretch_b=1.9269, wdl_bootstrap_destretch=False,
            wdl_hard_only=False, wdl_label_smooth=0.0, ranking_loss_weight=0.0,
            exclude_round5=False, value_weight=0.2, points_weight=0.5,
            moon_loss_weight=1.0, surprise_alpha=0.0, surprise_confidence_min=0.0,
            mse_loss=torch.nn.MSELoss(), margin_dist=(self.K_MIN, self.K_MAX, True),
            margin_form_teacher=teacher)

    def _epoch(self, setup, with_ref, steps=None):
        import train
        net = _net(seed=11).train()
        opt = torch.optim.SGD(net.parameters(), lr=0.0)
        batch = self._batch(1, side_mix=True)
        ds = self._dataset(side_mix=True)
        if with_ref:
            b = batch[0].shape[0]
            batch = batch + (torch.stack([torch.arange(b), torch.zeros(b, dtype=torch.long)], 1),)
            ds.margin_form_teacher_ref = torch.zeros(1)
        else:
            ds.margin_form_teacher_ref = None
        cb = None if steps is None else steps.append
        return train._train_one_epoch(net, [batch, batch], ds, opt, "cpu", "2d", 2, 0, setup, after_step=cb)

    def test_teacher_mu_one_equals_hard_and_field_is_stripped(self):
        base = self._epoch(self._setup_mix(), with_ref=False)
        table = torch.rand(self.B, self.K_MAX - self.K_MIN + 1).half()
        same = self._epoch(self._setup_mix(teacher=(table, 1.0)), with_ref=True)
        self.assertAlmostEqual(base["t_vloss"], same["t_vloss"], places=4)
        self.assertEqual(base["t_ploss"], same["t_ploss"])
        mixed = self._epoch(self._setup_mix(teacher=(table, 0.0)), with_ref=True)
        self.assertNotAlmostEqual(base["t_vloss"], mixed["t_vloss"], places=3)

    def test_teacher_scope_full_reaches_loss(self):
        """par.5b: der Geltungsbereich aus LossSetup kommt im Trainingsverlust an
        (full, mu = 1 = Bestand ohne Lehrer; full, mu = 0 != form, mu = 0)."""
        import dataclasses
        base = self._epoch(self._setup_mix(), with_ref=False)
        table = torch.rand(self.B, self.K_MAX - self.K_MIN + 1).half()
        full1 = self._epoch(dataclasses.replace(self._setup_mix(teacher=(table, 1.0)),
                                                margin_form_teacher_scope="full"), with_ref=True)
        self.assertAlmostEqual(base["t_vloss"], full1["t_vloss"], places=4)
        form0 = self._epoch(self._setup_mix(teacher=(table, 0.0)), with_ref=True)
        full0 = self._epoch(dataclasses.replace(self._setup_mix(teacher=(table, 0.0)),
                                                margin_form_teacher_scope="full"), with_ref=True)
        self.assertNotAlmostEqual(form0["t_vloss"], full0["t_vloss"], places=3)

    def test_after_step_called_per_batch(self):
        steps = []
        self._epoch(self._setup_mix(), with_ref=False, steps=steps)
        self.assertEqual(steps, [1, 2])

    def test_model_inputs_strip_teacher_field(self):
        import train
        batch = self._batch(1, side_mix=True)
        b = batch[0].shape[0]
        ds = self._dataset(side_mix=True)
        ds.margin_form_teacher_ref = torch.zeros(1)
        withref = batch + (torch.zeros(b, 2, dtype=torch.long),)
        planes, states = train._model_inputs_from_batch(withref, ds, "cpu", "2d", self._setup_mix())
        self.assertTrue(torch.equal(planes, batch[0].float()))
        self.assertTrue(torch.equal(states, batch[1].float()))


class TrainChecks(unittest.TestCase):
    def test_towers_config_error(self):
        ce = fa._config_error
        self.assertIsNone(ce())
        self.assertIsNone(ce(towers_value_base_grad_scale=0.1))
        self.assertIsNone(ce(towers_value_base_grad_scale=1.0))
        for bad in (0.0, 1.5, -0.1, True, "0.1"):
            self.assertIsNotNone(ce(towers_value_base_grad_scale=bad), bad)
        self.assertIsNotNone(ce(towers_freeze_value_tower=True))           # Phase 2
        p1 = dict(towers_phase=1, policy_weight=1.0, points_weight=0.5, load_version="g1-b58")
        self.assertIsNone(ce(towers_freeze_value_tower=True, **p1))
        self.assertIsNone(ce(towers_value_block=True))
        self.assertIsNotNone(ce(towers_value_head_param="logistic"))       # ohne cold
        self.assertIsNone(ce(towers_value_head_param="logistic", towers_value_init="cold"))
        self.assertIsNotNone(ce(towers_value_head_param="gauss", towers_value_init="cold"))
        # g2-b46 Abschnitt A: cold in Phase 1 nur mit Wertgewicht > 0.
        self.assertIsNone(ce(towers_value_init="cold", value_weight=0.2, **p1))
        self.assertIsNotNone(ce(towers_value_init="cold", value_weight=0.0, **p1))
        for kw in ({"towers_value_base_grad_scale": 0.1}, {"towers_freeze_value_tower": True},
                   {"towers_value_block": True}, {"towers_value_head_param": "logistic"}):
            self.assertIsNotNone(ce(entity_architecture="joint", towers_phase=None, **kw), kw)

    def test_base_lr_scale_config_error(self):
        """g2-b44 (Bauform GEAENDERT 2026-12-06): nur Phase 2 mit lernender Basis, f in (0, 1]."""
        ce = fa._config_error
        self.assertIsNone(ce(towers_value_base_lr_scale=None))
        self.assertIsNone(ce(towers_value_base_grad_scale=1.0, towers_value_base_lr_scale=0.1))
        self.assertIsNone(ce(towers_value_base_grad_scale=1.0, towers_value_base_lr_scale=1.0))
        for bad in (0.0, 1.5, -0.1, True, "0.1"):
            self.assertIsNotNone(ce(towers_value_base_grad_scale=1.0, towers_value_base_lr_scale=bad), bad)
        self.assertIsNotNone(ce(towers_value_base_lr_scale=0.1))          # Basis eingefroren
        p1 = dict(towers_phase=1, policy_weight=1.0, points_weight=0.5, load_version="g1-b58")
        self.assertIsNotNone(ce(towers_value_base_grad_scale=1.0, towers_value_base_lr_scale=0.1, **p1))
        self.assertIsNotNone(ce(entity_architecture="joint", towers_phase=None, towers_value_base_lr_scale=0.1))

    def test_teacher_error(self):
        import train
        lam = "0.3,0.3,0.3,0.3,0.3"
        e = train.margin_form_teacher_error
        self.assertIsNone(e(None, None, "same", "margin", None, None))
        self.assertIsNotNone(e(None, 0.5, "same", "margin", lam, None))
        self.assertIsNotNone(e(None, None, "next_round", "margin", lam, None))
        self.assertIsNone(e("g2-b25s1_p_ep2", 0.5, "same", "margin", lam, None))
        self.assertIsNone(e("g2-b25s1_p_ep2", 0.0, "next_round", "margin", lam, None))
        self.assertIsNotNone(e("g2-b25s1_p_ep2", None, "same", "margin", lam, None))
        self.assertIsNotNone(e("g2-b25s1_p_ep2", 1.5, "same", "margin", lam, None))
        # Lehrer-Ausgang: Default main; round_blocks nur mit Lehrer; unbekannt = Fehler.
        self.assertIsNone(e("g2-b25s1_p_ep2", 0.5, "next_round", "margin", lam, None, "round_blocks"))
        self.assertIsNotNone(e(None, None, "same", "margin", None, None, "round_blocks"))
        self.assertIsNotNone(e("g2-b25s1_p_ep2", 0.5, "same", "margin", lam, None, "leaf"))
        self.assertIsNotNone(e("g2-b25s1_p_ep2", 0.5, "same", "wdl", lam, None))
        self.assertIsNotNone(e("g2-b25s1_p_ep2", 0.5, "same", "margin", None, None))
        self.assertIsNotNone(e("g2-b25s1_p_ep2", 0.5, "same", "margin", lam, (1.0,) * 5))
        self.assertIsNotNone(e("g2-b25s1_p_ep2", 0.5, "other", "margin", lam, None))

    def test_teacher_scope_error(self):
        """par.5b (ENTSCHEID 2026-12-08): --margin-form-teacher-scope full nur mit Lehrer."""
        import train
        lam = "0.3,0.3,0.3,0.3,0.3"
        e = train.margin_form_teacher_error
        self.assertIsNone(e(None, None, "same", "margin", None, None, "main", "form"))
        self.assertIsNotNone(e(None, None, "same", "margin", lam, None, "main", "full"))
        self.assertIsNone(e("g2-b25s1_p_ep2", 0.0, "same", "margin", lam, None, "main", "full"))
        self.assertIsNone(e("g2-b25s1_p_ep2", 0.5, "same", "margin", lam, None, "round_blocks", "full"))
        self.assertIsNone(e("g2-b25s1_p_ep2", 0.5, "same", "margin", lam, None, "main", "form"))
        self.assertIsNotNone(e("g2-b25s1_p_ep2", 0.5, "same", "margin", lam, None, "main", "side"))
        self.assertEqual(train.LossSetup.__dataclass_fields__["margin_form_teacher_scope"].default, "form")

    def test_teacher_scope_parser(self):
        import train
        src = (REPO / "train.py").read_text(encoding="utf-8")
        self.assertIn('"--margin-form-teacher-scope", dest="margin_form_teacher_scope"', src)
        self.assertIn('default="form", choices=["form", "full"]', src)
        self.assertIn('margin_form_teacher_scope="form"', src)
        self.assertTrue(hasattr(train, "train"))

    def test_first_epoch_snapshots(self):
        import train
        self.assertIsNone(train.first_epoch_snapshots_error(None))
        self.assertIsNone(train.first_epoch_snapshots_error("0.25,0.5,0.75"))
        for bad in ("0.5,0.25", "0,0.5", "0.5,1.0", "", "x", "0.5,0.5"):
            self.assertIsNotNone(train.first_epoch_snapshots_error(bad), bad)
        self.assertEqual(train.parse_first_epoch_snapshots("0.25,0.5,0.75"), [0.25, 0.5, 0.75])
        self.assertEqual(train.first_epoch_snapshot_steps([0.25, 0.5, 0.75], 19203),
                         {4801: 0.25, 9602: 0.5, 14402: 0.75})
        self.assertEqual(train.first_epoch_snapshot_steps([0.25, 0.5, 0.75], 2), {1: 0.25})
        name = train.first_epoch_snapshot_name("g2-b42as1", 0.25)
        self.assertEqual(name, "alphazero_g2-b42as1_e1p25.pth")
        self.assertNotIn("_ep", name)

    def test_epoch_snapshots(self):
        """g2-b81 bis g2-b85, Bau (a): --epoch-snapshots in jeder Epoche."""
        import train
        e = train.epoch_snapshots_error
        self.assertIsNone(e(None))
        self.assertIsNone(e(None, "0.25,0.5"))              # Bestandsschalter allein: kein Fehler hier
        self.assertIsNone(e("0.25,0.5,0.75"))
        self.assertIsNone(e([0.5]))
        for bad in ("0.5,0.25", "0,0.5", "0.5,1.0", "", "x", "0.5,0.5", "0.251,0.254"):
            msg = e(bad)
            self.assertIsNotNone(msg, bad)
            self.assertIn("--epoch-snapshots", msg, bad)
        both = e("0.25,0.5", "0.25,0.5")
        self.assertIsNotNone(both)
        self.assertIn("--first-epoch-snapshots", both)
        # Namen: Epoche 1 gleich dem Bestand, sonst _e<E>p<NN>, nie _ep<E>.
        for f in (0.25, 0.5, 0.75, 0.05):
            self.assertEqual(train.epoch_snapshot_name("g2-b81s1", 1, f),
                             train.first_epoch_snapshot_name("g2-b81s1", f))
        self.assertEqual(train.epoch_snapshot_name("g2-b81s1", 2, 0.25), "alphazero_g2-b81s1_e2p25.pth")
        self.assertEqual(train.epoch_snapshot_name("g2-b81s1", 12, 0.5), "alphazero_g2-b81s1_e12p50.pth")
        self.assertNotIn("_ep", train.epoch_snapshot_name("g2-b81s1", 3, 0.75))
        # Epochen dieses Segments: ohne Resume alle, nach Resume ab der ersten nicht fertigen.
        self.assertEqual(train.epoch_snapshot_epochs(3), [1, 2, 3])
        self.assertEqual(train.epoch_snapshot_epochs(8, 2), [3, 4, 5, 6, 7, 8])
        self.assertEqual(train.epoch_snapshot_epochs(3, 3), [])
        # Schritte: je Epoche dieselben (n_batches ist je Epoche gleich), wie beim Bestand.
        self.assertEqual(train.first_epoch_snapshot_steps(train.parse_first_epoch_snapshots("0.25,0.5,0.75"),
                                                          19203),
                         {4801: 0.25, 9602: 0.5, 14402: 0.75})

    def test_epoch_snapshots_parser_and_train_signature(self):
        """Der Schalter steht im Parser (also auch im Rezept setzbar) und in train()."""
        import inspect
        import test_train_recipe as trr
        import train
        ns = trr.fresh_parser().parse_args(["--name", "x"])
        self.assertIsNone(ns.epoch_snapshots)
        self.assertIsNone(ns.first_epoch_snapshots)
        ns = trr.fresh_parser().parse_args(["--name", "x", "--epoch-snapshots", "0.25,0.5"])
        self.assertEqual(ns.epoch_snapshots, "0.25,0.5")
        self.assertIsNone(inspect.signature(train.train).parameters["epoch_snapshots"].default)
        # Ueber die Rezeptdatei: Schluessel = dest, Wert wie auf der Kommandozeile.
        import json
        import tempfile
        from tools.recipe_config import apply_to_parser
        recipe = json.loads(json.dumps(trr.ARM_RECIPE))
        recipe["classes"]["b03"]["epoch_snapshots"] = "0.25,0.5,0.75"
        with tempfile.TemporaryDirectory() as d:
            path = trr.write_recipe(Path(d), recipe)
            ns, overrides = apply_to_parser(trr.fresh_parser(), ["--recipe", str(path), "--class", "b03"],
                                            str(path), "b03", tool="train")
        self.assertEqual(overrides, {})
        self.assertEqual(ns.epoch_snapshots, "0.25,0.5,0.75")


# ------------------------------------------------------- g2-b82/g2-b83 Stufe 2, Bau (b)
class LrScheduleStartEpoch(unittest.TestCase):
    """--lr-schedule-start-epoch (PREREG_entity_g2_window.md par.5b, Bau (b))."""
    LRS = (5e-06, 5e-06, 5e-07)        # drei Gruppen, eine mit eigener LR (Muster g2-b44)

    def _optimizer(self):
        params = [torch.nn.Parameter(torch.zeros(2)) for _ in self.LRS]
        return torch.optim.Adam([{"params": [p], "lr": lr} for p, lr in zip(params, self.LRS)],
                                lr=self.LRS[0])

    def _lr_sequence(self, make_scheduler, epochs):
        """LR je Epoche und Gruppe; je Epoche ein optimizer.step(), dann scheduler.step(),
        wie die Trainingsschleife. Liefert auch die aufgefangenen Warnungen."""
        import warnings
        opt = self._optimizer()
        with warnings.catch_warnings(record=True) as caught:
            warnings.simplefilter("always")
            sched = make_scheduler(opt)
            seq = []
            for _ in range(epochs):
                seq.append([g["lr"] for g in opt.param_groups])
                for p in opt.param_groups:
                    p["params"][0].grad = torch.ones(2)
                opt.step()
                sched.step()
        return seq, [str(w.message) for w in caught]

    def test_error(self):
        import train
        e = train.lr_schedule_start_epoch_error
        self.assertIsNone(e(0, "none", None, 15, False))           # Bestand, alles andere egal
        self.assertIsNone(e(0, "cosine", None, 15, True))
        self.assertIsNone(e(2, "cosine", 8, 6, False))
        self.assertIsNone(e(2, "cosine", 8, 5, False))
        self.assertIsNone(e(1.5, "cosine", 8, 6, False))          # g3-b10: Bruchteil erlaubt (floor 1 + 6 <= 8)
        self.assertIsNotNone(e(1.5, "cosine", 8, 8, False))       # floor 1 + 8 > 8
        self.assertIsNone(e(2, "cosine", 8, 6, True))             # mit --resume: seit 2026-12-09 erlaubt
        self.assertIsNotNone(e(2, "cosine", 8, 7, True))          # die uebrigen Schranken gelten weiter
        for args in ((-1, "cosine", 8, 6, False),                 # K < 0
                     (2, "none", 8, 6, False), (2, "plateau", 8, 6, False),
                     (2, "cosine", None, 6, False),               # Horizont nicht ausdruecklich
                     (2, "cosine", 8, 7, False),                  # K + epochs > T_max
                     (True, "cosine", 8, 6, False), (float("nan"), "cosine", 8, 6, False),
                     ("2", "cosine", 8, 6, False)):
            msg = e(*args)
            self.assertIsNotNone(msg, args)
            self.assertIn("--lr-schedule-start-epoch", msg, args)

    def test_resume_continues_offset_plan(self):
        """K = 2, T_max = 8: nach 3 Epochen unterbrochen, Optimierer- und Scheduler-Zustand
        gespeichert, mit demselben K neu gebaut und geladen (Reihenfolge wie in train():
        erst bauen, dann optimizer.load_state_dict, dann lr_scheduler.load_state_dict). Die
        restlichen 3 Epochen haben dieselben Lernraten wie der ununterbrochene versetzte Lauf."""
        import copy
        import train

        def run(opt, sched, epochs):
            seq = []
            for _ in range(epochs):
                seq.append([g["lr"] for g in opt.param_groups])
                for group in opt.param_groups:
                    group["params"][0].grad = torch.ones(2)
                opt.step()
                sched.step()
            return seq

        full, _ = self._lr_sequence(lambda o: train.build_cosine_scheduler(o, 8, 2), 6)
        opt_a = self._optimizer()
        sched_a = train.build_cosine_scheduler(opt_a, 8, 2)
        head = run(opt_a, sched_a, 3)
        opt_state = copy.deepcopy(opt_a.state_dict())
        sched_state = copy.deepcopy(sched_a.state_dict())

        opt_b = self._optimizer()
        sched_b = train.build_cosine_scheduler(opt_b, 8, 2)
        opt_b.load_state_dict(opt_state)
        sched_b.load_state_dict(sched_state)
        tail = run(opt_b, sched_b, 3)

        self.assertEqual(head, full[:3])
        for i, (row_tail, row_full) in enumerate(zip(tail, full[3:])):
            for g, (lr_tail, lr_full) in enumerate(zip(row_tail, row_full)):
                self.assertLessEqual(abs(lr_tail - lr_full), 1e-12 * abs(lr_full), (i, g, lr_tail, lr_full))
        self.assertEqual([g["initial_lr"] for g in opt_b.param_groups], list(self.LRS))

    def test_offset_matches_continuous_run(self):
        """K = 2, T_max = 8, 6 Epochen = Epochen 3..8 eines durchgehenden Laufs, in jeder
        Gruppe, und = geschlossene Form; keine PyTorch-Warnung."""
        import train
        cont, w_cont = self._lr_sequence(
            lambda o: torch.optim.lr_scheduler.CosineAnnealingLR(o, T_max=8), 8)
        off, w_off = self._lr_sequence(lambda o: train.build_cosine_scheduler(o, 8, 2), 6)
        self.assertEqual(w_off, [])
        self.assertEqual(w_cont, [])
        self.assertEqual(len(off), 6)
        for i, (row_off, row_cont) in enumerate(zip(off, cont[2:])):
            for g, (a, b, lr0) in enumerate(zip(row_off, row_cont, self.LRS)):
                closed = lr0 * (1 + math.cos(math.pi * (2 + i) / 8)) / 2
                self.assertLessEqual(abs(a - b), 1e-12 * abs(b), (i, g, a, b))
                self.assertLessEqual(abs(a - closed), 1e-12 * closed, (i, g, a, closed))
        # Erste Epoche ausdruecklich: lr0 * (1 + cos(pi * 2 / 8)) / 2.
        self.assertAlmostEqual(off[0][0] / self.LRS[0], (1 + math.cos(math.pi / 4)) / 2, places=14)
        self.assertAlmostEqual(train.cosine_lr_factor(2, 8), (1 + math.cos(math.pi / 4)) / 2, places=15)

    def test_zero_is_existing_scheduler(self):
        """K = 0: dieselbe Klasse, dieselbe Folge (bitgleich), derselbe Zustand."""
        import train
        cont, _ = self._lr_sequence(
            lambda o: torch.optim.lr_scheduler.CosineAnnealingLR(o, T_max=8), 8)
        zero, w = self._lr_sequence(lambda o: train.build_cosine_scheduler(o, 8, 0), 8)
        self.assertEqual(zero, cont)
        self.assertEqual(w, [])
        a = train.build_cosine_scheduler(self._optimizer(), 8, 0)
        b = torch.optim.lr_scheduler.CosineAnnealingLR(self._optimizer(), T_max=8)
        self.assertIs(type(a), type(b))
        self.assertEqual(a.state_dict(), b.state_dict())

    def test_parser_recipe_and_signature(self):
        import inspect
        import json
        import tempfile
        import test_train_recipe as trr
        import train
        from tools.recipe_config import apply_to_parser
        self.assertEqual(trr.fresh_parser().parse_args(["--name", "x"]).lr_schedule_start_epoch, 0)
        ns = trr.fresh_parser().parse_args(["--name", "x", "--lr-schedule-start-epoch", "2"])
        self.assertEqual(ns.lr_schedule_start_epoch, 2)
        self.assertEqual(inspect.signature(train.train).parameters["lr_schedule_start_epoch"].default, 0)
        recipe = json.loads(json.dumps(trr.ARM_RECIPE))
        recipe["classes"]["b03"]["lr_schedule_start_epoch"] = 2
        with tempfile.TemporaryDirectory() as d:
            path = trr.write_recipe(Path(d), recipe)
            ns, overrides = apply_to_parser(trr.fresh_parser(), ["--recipe", str(path), "--class", "b03"],
                                            str(path), "b03", tool="train")
        self.assertEqual(overrides, {})
        self.assertEqual(ns.lr_schedule_start_epoch, 2)


# ------------------------------------------------------------------ g2-b44 Parametergruppen
class BaseLrGroups(unittest.TestCase):
    LR = 5e-06

    def _trainable(self, freeze_base):
        net = _net()
        net.value_base_grad_scale = None if freeze_base else 1.0
        net.freeze_base_and_policy(freeze_base=freeze_base)
        return net, [p for p in net.parameters() if p.requires_grad]

    def test_default_unchanged(self):
        import train
        for fb in (True, False):
            net, params = self._trainable(fb)
            main, extra = train.towers_base_lr_groups(net, params, self.LR, None)
            self.assertEqual(extra, [])
            self.assertEqual([id(p) for p in main], [id(p) for p in params])

    def test_groups_and_lrs_follow_same_cosine(self):
        import train
        net, params = self._trainable(False)
        names = {id(p): n for n, p in net.named_parameters()}
        for f in (0.1, 0.01):
            main, extra = train.towers_base_lr_groups(net, params, self.LR, f)
            self.assertEqual(len(extra), 1)
            base = extra[0]["params"]
            self.assertAlmostEqual(extra[0]["lr"], self.LR * f, places=15)
            self.assertEqual(len(main) + len(base), len(params))
            self.assertTrue(base and all(names[id(p)].startswith(("conv.", "flat_branch.")) for p in base))
            self.assertTrue(main and all(names[id(p)].startswith(VALUE_TOWER_PREFIXES) for p in main))
            opt = torch.optim.Adam([{"params": main}] + extra, lr=self.LR)
            self.assertEqual([g["lr"] for g in opt.param_groups], [self.LR, self.LR * f])
            sched = torch.optim.lr_scheduler.CosineAnnealingLR(opt, T_max=12)
            for _ in range(5):
                opt.step()
                sched.step()
                lr0, lr1 = (g["lr"] for g in opt.param_groups)
                self.assertAlmostEqual(lr1 / lr0, f, places=9)
            self.assertAlmostEqual(lr0, self.LR * (1 + math.cos(math.pi * 5 / 12)) / 2, places=15)

    def test_frozen_base_rejected(self):
        import train
        net, params = self._trainable(True)
        with self.assertRaises(ValueError):
            train.towers_base_lr_groups(net, params, self.LR, 0.1)


# ------------------------------------------------------------------ Rezepte und Kette
class Recipes(unittest.TestCase):
    B35 = REPO / "models" / "entity_g2_b35.recipe.json"
    META = {"name", "recipe", "recipe_class"}

    def _parse(self, path, cls, name="x"):
        import test_train_recipe as trr
        from tools.recipe_config import apply_to_parser
        argv = ["--recipe", str(path), "--class", cls, "--name", name, "--seed", "1"]
        ns, overrides = apply_to_parser(trr.fresh_parser(), argv, str(path), cls, tool="train")
        self.assertEqual(overrides, {})
        return vars(ns)

    def test_phase2_classes_change_exactly_their_point(self):
        snaps = {"first_epoch_snapshots": "0.25,0.5,0.75"}
        cases = (("b42", "phase2_b42a", dict(lr=1.5e-05, **snaps)),
                 ("b42", "phase2_b42b", dict(lr=5e-06, **snaps)),
                 ("b43", "phase2_b43", {}),
                 ("b44", "phase2_b44a", {"towers_value_base_grad_scale": 1.0, "towers_value_base_lr_scale": 0.1,
                                         "lr": 1.5e-05}),
                 ("b44", "phase2_b44b", {"towers_value_base_grad_scale": 1.0, "towers_value_base_lr_scale": 0.01,
                                         "lr": 1.5e-05}),
                 ("b45", "phase2_b45", {"towers_value_block": True, "lr": 1.5e-05}),
                 ("b49", "phase2_b49a", {}),  # Quelle 'same' ist der Default
                 ("b49", "phase2_b49b", {"margin_form_teacher_source": "next_round"}),
                 ("b51", "phase2_b51a", {"towers_value_head_param": "logistic"}),
                 ("b51", "phase2_b51b", {"towers_value_head_param": "logistic2"}),
                 ("b52", "phase2_b52", {"margin_form_sigma_by_round": "5.10,4.91,4.51,3.73,2.35"}),
                 ("b65", "phase2_b65", {"lr": 1.5e-05}))
        # g2-b44 und sein Bezug g2-b65 sitzen seit 2026-12-07 auf der Urform (Wert-Fusion 512 warm, Klasse
        # phase2_row) mit Lernrate 1,5e-05, alle anderen Arme auf der Grundform 128 kalt (phase2_w128).
        base_class = {"phase2_b44a": "phase2_row", "phase2_b44b": "phase2_row", "phase2_b65": "phase2_row",
                      "phase2_b45": "phase2_row"}  # g2-b45 seit 2026-12-08 ebenfalls auf der Urform
        for arm, cls, want in cases:
            ref = self._parse(self.B35, base_class.get(cls, "phase2_w128"))
            ns = self._parse(REPO / "models" / f"entity_g2_{arm}.recipe.json", cls)
            diff = {k for k in ref if ref[k] != ns[k]} - self.META
            self.assertEqual(diff, set(want), cls)
            for k, v in want.items():
                self.assertEqual(ns[k], v, (cls, k))

    def test_b46_classes(self):
        path = REPO / "models" / "entity_g2_b46.recipe.json"
        a = self._parse(path, "phase_a")
        self.assertEqual((a["towers_phase"], a["load"], a["epochs"], a["value_weight"], a["towers_value_width"],
                          a["towers_value_init"], a["towers_value_base_grad_scale"], a["select_by_brier"]),
                         (1, "g1-b58", 3, None, 128, "cold", 1.0, True))
        ba, bb = self._parse(path, "phase_b_a"), self._parse(path, "phase_b_b")
        self.assertTrue(ba["towers_freeze_value_tower"] and bb["towers_freeze_value_tower"])
        self.assertEqual((ba["value_weight"], ba["towers_value_base_grad_scale"]), (None, 1.0))
        self.assertEqual((bb["value_weight"], bb["towers_value_base_grad_scale"]), (0.0, None))
        self.assertIsNone(ba["load"])
        diff = {k for k in ba if ba[k] != bb[k]} - self.META
        self.assertEqual(diff, {"value_weight", "towers_value_base_grad_scale"})

    def test_env_and_common_equal_b35(self):
        import json
        b35 = json.loads(self.B35.read_text(encoding="utf-8"))
        for arm in ("b42", "b43", "b44", "b45", "b46", "b49", "b51", "b52", "b65"):
            r = json.loads((REPO / "models" / f"entity_g2_{arm}.recipe.json").read_text(encoding="utf-8"))
            self.assertEqual(r["env"], b35["env"], arm)
            self.assertEqual(r["common"], b35["common"], arm)

    def test_b52_equals_b47d(self):
        """g2-b52 (par.5e): Knoepfe exakt wie g2-b47 Stufe d; die Lernrate kommt von der Kette."""
        a = self._parse(self.B35, "phase2_b47d")
        b = self._parse(REPO / "models" / "entity_g2_b52.recipe.json", "phase2_b52")
        self.assertEqual({k for k in a if a[k] != b[k]} - self.META, set())

    def test_original_form_arms_lr_and_warm_512(self):
        """g2-b65 und g2-b44 (par.5c 'LERNRATE ENTSCHIEDEN'): Lernrate fest im Rezept = Stufe a von g2-b42,
        Cosine-Plan wie dort (lr_t_max 12 aus common), keine Breiten- und keine Start-Angabe (also die Breite
        des geladenen Stands, 512, und Start 'copy' = warm). g2-b44 minus g2-b65 = nur die offene Basis."""
        b42a = self._parse(REPO / "models" / "entity_g2_b42.recipe.json", "phase2_b42a")
        b65 = self._parse(REPO / "models" / "entity_g2_b65.recipe.json", "phase2_b65")
        for arm, cls in (("b65", "phase2_b65"), ("b44", "phase2_b44a"), ("b44", "phase2_b44b")):
            ns = self._parse(REPO / "models" / f"entity_g2_{arm}.recipe.json", cls)
            self.assertEqual(ns["lr"], 1.5e-05, cls)
            self.assertEqual(ns["lr"], b42a["lr"], cls)
            self.assertEqual((ns["lr_schedule"], ns["lr_t_max"], ns["epochs"]),
                             (b42a["lr_schedule"], b42a["lr_t_max"], b42a["epochs"]), cls)
            self.assertEqual((ns["lr_schedule"], ns["lr_t_max"], ns["epochs"]), ("cosine", 12, 8), cls)
            self.assertEqual((ns["towers_value_width"], ns["towers_value_init"]), (None, "copy"), cls)
            self.assertIsNone(ns["first_epoch_snapshots"], cls)
            diff = {k for k in b65 if b65[k] != ns[k]} - self.META
            want = set() if arm == "b65" else {"towers_value_base_grad_scale", "towers_value_base_lr_scale"}
            self.assertEqual(diff, want, cls)
        self.assertIsNone(b65["towers_value_base_grad_scale"])     # Basis eingefroren

    def test_lr_from_chain_overrides_recipe_and_is_recorded(self):
        """-LrStage gibt --lr an train.py; der Wert gewinnt gegen common.lr und steht in den overrides
        (Manifest-Block recipe.overrides) sowie in cli_args.lr."""
        import json
        import test_train_recipe as trr
        from tools.recipe_config import apply_to_parser
        b42 = json.loads((REPO / "models" / "entity_g2_b42.recipe.json").read_text(encoding="utf-8"))
        for arm, cls in (("b51", "phase2_b51a"), ("b52", "phase2_b52")):
            path = str(REPO / "models" / f"entity_g2_{arm}.recipe.json")
            for stage, want in (("a", 1.5e-05), ("b", 5e-06)):
                self.assertEqual(b42["classes"][f"phase2_b42{stage}"]["lr"], want)
                argv = ["--recipe", path, "--class", cls, "--name", "x", "--seed", "1", "--lr", repr(want).upper()]
                ns, ov = apply_to_parser(trr.fresh_parser(), argv, path, cls, tool="train")
                self.assertEqual(ns.lr, want)
                self.assertEqual(ov["lr"]["cli"], want)
                self.assertEqual((ns.lr_schedule, ns.lr_t_max, ns.epochs), ("cosine", 12, 8))

    def test_chain_and_files_have_no_em_dash_or_user_path(self):
        files = [REPO / "tools" / "chains" / "entity_g2_value_arms.ps1", REPO / "tools" / "towers_freeze_epoch.py",
                 REPO / "engine" / "py" / "margin_form_teacher.py"]
        files += [REPO / "models" / f"entity_g2_{a}.recipe.json" for a in ("b42", "b43", "b44", "b45", "b46",
                                                                         "b49", "b51", "b52", "b65")]
        for f in files:
            if not f.exists():  # Kette beim Wechsel g2 -> g3 geloescht (Commit 3e87761b)
                continue
            text = f.read_text(encoding="utf-8")
            self.assertNotIn(chr(0x2014), text, f.name)
            self.assertNotIn("OneDrive", text, f.name)


@unittest.skipUnless((REPO / "tools" / "chains" / "entity_g2_value_arms.ps1").exists(),
                     "Kette beim Wechsel g2 -> g3 geloescht (Commit 3e87761b)")
class ChainDryRun(unittest.TestCase):
    """Trockenlauf der Kette (-DryRun): nur Befehle drucken, nichts starten."""
    CHAIN = REPO / "tools" / "chains" / "entity_g2_value_arms.ps1"

    def _run(self, *args):
        import shutil
        import subprocess
        exe = shutil.which("pwsh") or shutil.which("powershell")
        if exe is None:
            self.skipTest("keine PowerShell")
        r = subprocess.run([exe, "-NoProfile", "-File", str(self.CHAIN), *args, "-DryRun"], cwd=str(REPO),
                           capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=120)
        return r.returncode, r.stdout + r.stderr

    def test_lr_stage_arms(self):
        for arm, stage, lr, recipe, name in (("b51a", "a", "1.5E-05", "b51", "g2-b51as1"),
                                             ("b51b", "b", "5E-06", "b51", "g2-b51bs1"),
                                             ("b52", "a", "1.5E-05", "b52", "g2-b52s1"),
                                             ("b52", "b", "5E-06", "b52", "g2-b52s1")):
            if Path(REPO / "models" / f"alphazero_{name}.pth").exists():
                continue  # Ergebnis liegt schon: die Kette bricht absichtlich ab
            code, out = self._run("-Arm", arm, "-LrStage", stage, "-Seeds", "1", "-Step", "train")
            self.assertEqual(code, 0, out)
            line = [x for x in out.splitlines() if x.startswith("DRYRUN python -X utf8 -u train.py")]
            self.assertEqual(len(line), 1, out)
            self.assertIn(f"--recipe models/entity_g2_{recipe}.recipe.json", line[0])
            self.assertIn(f"--name {name} --seed 1 --load g2-b35s1_p1_ep8 --lr {lr}", line[0])

    def test_original_form_arms(self):
        """b65, b44a, b44b: ein Trainingsbefehl je Seed, Lernrate aus dem Rezept (kein --lr, keine Breiten-
        oder Start-Angabe auf der Kommandozeile), -LrStage verboten."""
        for arm, recipe, cls in (("b65", "b65", "phase2_b65"), ("b44a", "b44", "phase2_b44a"),
                                 ("b44b", "b44", "phase2_b44b")):
            if any(Path(REPO / "models" / f"alphazero_g2-{arm}s{s}.pth").exists() for s in (1, 2)):
                continue  # Ergebnis liegt schon: die Kette bricht absichtlich ab
            code, out = self._run("-Arm", arm, "-Step", "train")
            self.assertEqual(code, 0, out)
            lines = [x for x in out.splitlines() if x.startswith("DRYRUN python -X utf8 -u train.py")]
            self.assertEqual(len(lines), 2, out)
            for seed, line in zip((1, 2), lines):
                self.assertTrue(line.endswith(
                    f"--recipe models/entity_g2_{recipe}.recipe.json --class {cls} --name g2-{arm}s{seed} "
                    f"--seed {seed} --load g2-b35s{seed}_p1_ep8"), line)
            code, out = self._run("-Arm", arm, "-LrStage", "a", "-Seeds", "1", "-Step", "train")
            self.assertNotEqual(code, 0, arm)
            self.assertIn("-LrStage gilt nur", out)

    def test_lr_stage_required_and_exclusive(self):
        for arm in ("b51a", "b51b", "b52"):
            code, out = self._run("-Arm", arm, "-Seeds", "1", "-Step", "train")
            self.assertNotEqual(code, 0, arm)
            self.assertIn("-LrStage a|b ist Pflicht", out)
        code, out = self._run("-Arm", "b42a", "-LrStage", "a", "-Seeds", "1", "-Step", "train")
        self.assertNotEqual(code, 0)
        self.assertIn("-LrStage gilt nur", out)


class FreezeEpoch(unittest.TestCase):
    def test_min_mean_brier(self):
        import towers_freeze_epoch as tfe

        def entry(path, b3, b4, b5):
            return {"path": path, "round_brier": {"all": {"R3": {"brier_net": b3}, "R4": {"brier_net": b4},
                                                          "R5": {"brier_net": b5}}}}
        art = {"checkpoints": [entry("models/alphazero_g2-b25s1_p_ep2.pth", 0.1, 0.1, 0.1),
                               entry("models/alphazero_g2-b46s1_a_e1p25.pth", 0.1, 0.1, 0.1),
                               entry("models/alphazero_g2-b46s1_a_ep1.pth", 0.5, 0.25, 0.125),
                               entry("models/alphazero_g2-b46s1_a_ep2.pth", 0.25, 0.25, 0.125),
                               entry("models/alphazero_g2-b46s1_a_ep3.pth", 0.375, 0.125, 0.125)]}
        e, rows = tfe.freeze_epoch(art, "g2-b46s1_a")
        self.assertEqual(e, 2)  # Gleichstand 2 gegen 3 (Summe 0,625 exakt): die fruehere
        self.assertEqual([r[0] for r in rows], [1, 2, 3])
        with self.assertRaises(ValueError):
            tfe.freeze_epoch(art, "g2-b46s2_a")


if __name__ == "__main__":
    unittest.main()
