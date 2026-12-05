# -*- coding: utf-8 -*-
"""par.5d (Form-Feld, evaluations/PREREG_entity_shared_base_towers.md): Export-Schalter der
Margin-Momente `value_m1` = E[x] und `value_m2` = E[x^2].

Was hier festgenagelt wird:
  1. Handrechnung: die Momente auf einer kleinen Verteilung (k = -3..3), Rest-Kopf mit
     m_now = -1 (x_k = k + m_now) und Endmargin-Kopf (x_k = k); Randbereiche mit ihrem
     Bereichswert wie bei V_P (Spiegel `engine/src/entity_infer.rs` `margin_moments`).
  2. A1-Rundenbloecke: die Momente kommen aus den Blatt-Logits (dieselben wie `value_p`).
  3. Schalter aus (Default) = Ausgabenamen und Ausgaben unveraendert, kein Feld im state_dict.
  4. Schalter an = Namen `value_m1`, `value_m2` ganz hinten, ONNX-Export traegt sie mit
     denselben Werten (nur mit onnxruntime).
  5. Tuerme-Netz: dieselben Namen am Ende, Werte gegen die Formel.
"""
from __future__ import annotations

import os
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))

import torch  # noqa: E402

LOGITS = [[0.0, 1.0, 2.0, 0.5, -1.0, 0.3, 0.0]]  # k = -3..3


def _net(target="rest", leaf="p", rounds="none", k_min=-3, k_max=3):
    from neural_net import MosaicEntityNet
    from config import INPUT_SIZE
    return MosaicEntityNet(input_size=INPUT_SIZE, d_model=16, entity_layers=1, entity_heads=2,
                           value_head_variant="margin", margin_k_min=k_min, margin_k_max=k_max,
                           margin_target=target, margin_leaf_mode=leaf,
                           margin_round_blocks=rounds).eval()


def _flat_m_now_minus_one(n=1):
    from config import FLAT_EGO_SCORE_INDEX, FLAT_OPP_SCORE_INDEX, INPUT_SIZE
    x = torch.zeros(n, INPUT_SIZE)
    x[:, FLAT_EGO_SCORE_INDEX], x[:, FLAT_OPP_SCORE_INDEX] = 0.10, 0.11  # m_now = -1
    return x


class HandComputation(unittest.TestCase):
    def test_moments_rest_head(self):
        net = _net()
        logits = torch.tensor(LOGITS)
        _, heads = net._margin_value(logits, _flat_m_now_minus_one(), with_moments=True)
        p = torch.softmax(logits, dim=-1)[0].tolist()
        xs = [k - 1 for k in range(-3, 4)]
        m1 = sum(pk * xk for pk, xk in zip(p, xs))
        m2 = sum(pk * xk * xk for pk, xk in zip(p, xs))
        self.assertAlmostEqual(float(heads["value_m1"]), m1, places=5)
        self.assertAlmostEqual(float(heads["value_m2"]), m2, places=5)
        self.assertEqual(tuple(heads["value_m1"].shape), (1, 1))
        self.assertGreaterEqual(m2 - m1 * m1, 0.0)

    def test_moments_end_head_ignores_m_now(self):
        net = _net(target="end")
        logits = torch.tensor(LOGITS)
        _, heads = net._margin_value(logits, _flat_m_now_minus_one(), with_moments=True)
        p = torch.softmax(logits, dim=-1)[0].tolist()
        m1 = sum(pk * k for pk, k in zip(p, range(-3, 4)))
        m2 = sum(pk * k * k for pk, k in zip(p, range(-3, 4)))
        self.assertAlmostEqual(float(heads["value_m1"]), m1, places=5)
        self.assertAlmostEqual(float(heads["value_m2"]), m2, places=5)

    def test_without_flag_no_moment_keys(self):
        _, heads = _net()._margin_value(torch.tensor(LOGITS), _flat_m_now_minus_one())
        self.assertEqual(sorted(heads), ["margin_logits", "value_eu", "value_p"])


class Switch(unittest.TestCase):
    def _inputs(self, net, n=3):
        torch.manual_seed(3)
        planes = torch.rand(n, net.planes_channels, 6, 6)
        flat = torch.rand(n, net.input_size) * 0.2
        return planes, flat

    def test_flag_off_names_and_outputs_unchanged(self):
        from neural_net import Mosaic2DNet
        self.assertFalse(Mosaic2DNet.export_margin_moments)
        for rounds in ("none", "leaf"):
            net = _net(rounds=rounds)
            names = net.output_names()
            self.assertNotIn("value_m1", names)
            self.assertNotIn("value_m2", names)
            self.assertFalse(any("moment" in k for k in net.state_dict()))
            planes, flat = self._inputs(net)
            with torch.no_grad():
                ref = net(planes, flat)
                net.export_margin_moments = True
                on = net(planes, flat)
            self.assertEqual(net.output_names(), names + ["value_m1", "value_m2"])
            self.assertEqual(len(on), len(ref) + 2)
            for n, a, b in zip(names, ref, on):
                self.assertTrue(torch.equal(a, b), (rounds, n))

    def test_flag_on_matches_formula_on_leaf_logits(self):
        from neural_net import named_outputs
        net = _net(rounds="leaf", k_min=-5, k_max=5)
        net.export_margin_moments = True
        planes, flat = self._inputs(net, n=6)
        flat[:, 0] = torch.tensor([1, 2, 3, 4, 5, 3]).float() / 6.0  # Runden 1..5
        with torch.no_grad():
            h = named_outputs(net, net(planes, flat))
        probs = torch.softmax(h["margin_leaf_logits"], dim=-1)
        x = net.margin_k_range.float().view(1, -1) + net.margin_now_from_flat(flat)
        self.assertTrue(torch.allclose(h["value_m1"], (probs * x).sum(-1, keepdim=True), atol=1e-5))
        self.assertTrue(torch.allclose(h["value_m2"], (probs * x * x).sum(-1, keepdim=True), atol=1e-4))
        # Hauptausgang weicht in R1..R4 ab: die Momente lesen wirklich das Blatt.
        probs_main = torch.softmax(h["margin_logits"], dim=-1)
        self.assertFalse(torch.allclose(h["value_m1"], (probs_main * x).sum(-1, keepdim=True), atol=1e-4))

    def test_apply_margin_moments_names_file_and_rejects_non_margin(self):
        from export_onnx import _apply_margin_moments
        net = _net()
        self.assertEqual(_apply_margin_moments(net, "v", False), "v")
        self.assertFalse(net.export_margin_moments)
        self.assertEqual(_apply_margin_moments(net, "v", True), "v_moments")
        self.assertTrue(net.export_margin_moments)
        from neural_net import MosaicEntityNet
        from config import INPUT_SIZE
        wdl = MosaicEntityNet(input_size=INPUT_SIZE, d_model=16, entity_layers=1, entity_heads=2,
                              value_head_variant="wdl")
        with self.assertRaises(SystemExit):
            _apply_margin_moments(wdl, "w", True)

    def test_onnx_export_carries_moments(self):
        try:
            import onnxruntime as ort
        except ImportError:
            self.skipTest("kein onnxruntime")
        import tempfile
        net = _net(rounds="leaf", k_min=-5, k_max=5)
        net.export_margin_moments = True
        names = net.output_names()
        planes, flat = self._inputs(net, n=4)
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "m.onnx")
            dyn = {"planes": {0: "batch"}, "state": {0: "batch"}}
            dyn.update({n: {0: "batch"} for n in names})
            torch.onnx.export(net, (planes[:1], flat[:1]), path, input_names=["planes", "state"],
                              output_names=names, dynamic_axes=dyn, opset_version=13, dynamo=False)
            sess = ort.InferenceSession(path, providers=["CPUExecutionProvider"])
            self.assertEqual([o.name for o in sess.get_outputs()][-2:], ["value_m1", "value_m2"])
            res = dict(zip(names, sess.run(None, {"planes": planes.numpy(), "state": flat.numpy()})))
        with torch.no_grad():
            ref = dict(zip(names, net(planes, flat)))
        for n in ("value_m1", "value_m2", "value_p"):
            self.assertTrue(torch.allclose(torch.from_numpy(res[n]), ref[n], rtol=1e-4, atol=1e-4), n)


class Towers(unittest.TestCase):
    def test_towers_moments(self):
        from entity_towers_net import MosaicEntityTowersNet
        from neural_net import named_outputs
        from config import INPUT_SIZE
        net = MosaicEntityTowersNet(input_size=INPUT_SIZE, d_model=16, entity_layers=1, entity_heads=2,
                                    value_head_variant="margin", margin_k_min=-4, margin_k_max=4,
                                    margin_target="rest").eval()
        names = net.output_names()
        self.assertNotIn("value_m1", names)
        net.export_margin_moments = True
        self.assertEqual(net.output_names(), names + ["value_m1", "value_m2"])
        torch.manual_seed(5)
        planes = torch.rand(3, net.planes_channels, 6, 6)
        flat = torch.rand(3, INPUT_SIZE) * 0.2
        with torch.no_grad():
            h = named_outputs(net, net(planes, flat))
        probs = torch.softmax(h["margin_logits"], dim=-1)
        x = net.margin_k_range.float().view(1, -1) + net.margin_now_from_flat(flat)
        self.assertTrue(torch.allclose(h["value_m1"], (probs * x).sum(-1, keepdim=True), atol=1e-5))
        self.assertTrue(torch.allclose(h["value_m2"], (probs * x * x).sum(-1, keepdim=True), atol=1e-4))


if __name__ == "__main__":
    unittest.main()
