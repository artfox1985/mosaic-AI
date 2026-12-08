# -*- coding: utf-8 -*-
"""Policy-Breite 415 -> 451 (S1 des Netz-Tilings, `evaluations/PREREG_entity_net_tiling.md` par.4i-b, P2).

Zwei Wege muessen den Wechsel `config.NUM_ACTIONS` 415 -> 451 ueberstehen, ohne grosses Modell geprueft:

1. Warmstart (`train.widen_policy_head_rows`): ein 415er-Kopf wird auf 451 Zeilen verbreitert, der
   451er-Modellbau laedt das Ergebnis STRENG, die alten 415 Logits sind exakt die alten, die 36 neuen
   sind 0. Fuer ein- und zweilagigen Policy-Kopf (Mosaic2DNet) und fuer das Tuerme-Netz (Bauform der
   g2-Netze).
2. Export (`export_onnx._export_2d`, `export_towers_onnx.build_towers_model`): die Policy-Breite kommt
   aus dem Checkpoint; ein 415er- und ein 451er-Kopf exportieren, und der ONNX-Ausgang `policy` hat
   die Breite des Checkpoints. Ohne `onnx` faellt Teil 2 mit ImportError (kein stiller Skip).
"""
from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import torch

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "tools"))

import config  # noqa: E402
import neural_net as nn_  # noqa: E402
from entity_towers_net import MosaicEntityTowersNet  # noqa: E402
from train import widen_policy_head_rows  # noqa: E402

OLD, NEW = 415, 451
INPUT = config.INPUT_SIZE  # Margin-Kopf liest m_now aus dem Flachvektor, braucht die echte Breite
C = nn_.NUM_PLANES_CHANNELS
TOWERS_SMALL = dict(input_size=INPUT, hidden_size=16, d_model=8, entity_layers=1, entity_heads=2,
                    value_head_variant="margin", margin_k_min=-5, margin_k_max=5, margin_target="rest",
                    margin_leaf_mode="p")


def _net_2d(num_actions, policy_hidden, seed):
    torch.manual_seed(seed)
    return nn_.Mosaic2DNet(input_size=INPUT, num_actions=num_actions, hidden_size=16,
                           policy_hidden=policy_hidden).eval()


def _net_towers(num_actions, seed):
    torch.manual_seed(seed)
    return MosaicEntityTowersNet(num_actions=num_actions, **TOWERS_SMALL).eval()


def _inputs(b=3, seed=11):
    g = torch.Generator().manual_seed(seed)
    return (torch.rand(b, C, 6, 6, generator=g) < 0.3).float(), torch.rand(b, INPUT, generator=g) * 0.5


class WarmstartWidensPolicyHead(unittest.TestCase):
    def _check(self, old_net, new_net):
        old_state = {k: v.detach().clone() for k, v in old_net.state_dict().items()}
        widened = widen_policy_head_rows(old_state, new_net.state_dict())
        self.assertEqual(len(widened), 1, widened)
        key, ow, nw = widened[0]
        self.assertEqual((ow, nw), (OLD, NEW))
        res = new_net.load_state_dict(old_state, strict=True)   # streng: keine Luecke, kein Rest
        self.assertEqual((list(res.missing_keys), list(res.unexpected_keys)), ([], []))
        new_net.eval()
        planes, flat = _inputs()
        with torch.no_grad():
            p_old = nn_.named_outputs(old_net, old_net(planes, flat))["policy"]
            p_new = nn_.named_outputs(new_net, new_net(planes, flat))["policy"]
        self.assertEqual(p_new.shape[1], NEW)
        self.assertTrue(torch.equal(p_new[:, :OLD], p_old), "alte 415 Logits veraendert")
        self.assertTrue(torch.equal(p_new[:, OLD:], torch.zeros(p_new.shape[0], NEW - OLD)),
                        "neue Zell-Logits nicht 0")
        return key

    def test_single_layer_head(self):
        self.assertEqual(self._check(_net_2d(OLD, 0, 1), _net_2d(NEW, 0, 2)), "policy_head.0.weight")

    def test_two_layer_head(self):
        self.assertEqual(self._check(_net_2d(OLD, 8, 1), _net_2d(NEW, 8, 2)), "policy_head.2.weight")

    def test_towers_net(self):
        self._check(_net_towers(OLD, 3), _net_towers(NEW, 4))

    def test_equal_or_narrower_width_is_left_alone(self):
        same = {k: v.clone() for k, v in _net_2d(NEW, 8, 1).state_dict().items()}
        self.assertEqual(widen_policy_head_rows(same, _net_2d(NEW, 8, 2).state_dict()), [])
        wide = {k: v.clone() for k, v in _net_2d(NEW, 8, 1).state_dict().items()}
        self.assertEqual(widen_policy_head_rows(wide, _net_2d(OLD, 8, 2).state_dict()), [])
        self.assertEqual(wide["policy_head.2.weight"].shape[0], NEW)

    def test_config_is_451(self):
        self.assertEqual(config.NUM_ACTIONS, NEW)


class ExportReadsPolicyWidthFromCheckpoint(unittest.TestCase):
    def _onnx_policy_width(self, path):
        import onnx  # Pflicht: ohne onnx kein Beleg
        graph = onnx.load(str(path)).graph
        out = next(o for o in graph.output if o.name == "policy")
        return out.type.tensor_type.shape.dim[1].dim_value

    def test_2d_export_415_and_451(self):
        import export_onnx
        for width in (OLD, NEW):
            with self.subTest(width=width), tempfile.TemporaryDirectory() as tmp, \
                    mock.patch.object(export_onnx, "MODELS_DIR", Path(tmp)):
                net = _net_2d(width, 8, 5)
                ck = {"model_state": net.state_dict()}
                self.assertEqual(nn_.policy_width_from_state(ck["model_state"]), width)
                out = export_onnx._export_2d(f"t_w{width}", ck, 13)
                self.assertEqual(self._onnx_policy_width(out), width)

    def test_towers_export_builds_415_and_451(self):
        from export_towers_onnx import build_towers_model
        for width in (OLD, NEW):
            with self.subTest(width=width):
                net = _net_towers(width, 6)
                ck = {"model_state": net.state_dict(), "hidden_size": TOWERS_SMALL["hidden_size"],
                      "entity_architecture": "towers"}
                model, _hp = build_towers_model(ck, f"t_towers_w{width}")
                self.assertEqual(model.policy_head[-1].out_features, width)


if __name__ == "__main__":
    unittest.main()
