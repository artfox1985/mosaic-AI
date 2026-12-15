# -*- coding: utf-8 -*-
"""Loeser-Ziel-Kopf (`engine/py/solver_target_head.py`, PREREG_entity_solver_target_head.md par.3).

Geprueft wird:

1. Spaltenschnitt: die 798 (bzw. 796) Netz-Spalten sind genau der S4-Vektor, die 92 Ziel-Spalten
   genau `neural_net.SOLVER_INPUT_INDICES` in dieser Reihenfolge. Gegen den Encoder mit
   `MOSAIC_NO_SOLVER_INPUTS=1` (Zwilling, braucht das installierte Wheel) und gegen die
   Indexliste.
2. `solver_target_head_config_error` und `data_width_error`: jeder Fehlerfall und der Gutfall.
3. Kopf am echten (kleinen) `MosaicEntityNet`: Kopfgewichte und Kendall-s liegen NICHT im
   `state_dict`, der Schluesselsatz ist der eines Modells ohne Kopf, `build_model_from_checkpoint`
   baut aus einem solchen Checkpoint ein 798er-Netz; der globale Zufallsstrom bleibt unberuehrt;
   der Kopfverlust sinkt auf festen Daten; ohne Knopf aendert nichts den Verlust.
"""
from __future__ import annotations

import os
import sys
import unittest
from pathlib import Path

import torch

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(Path(__file__).resolve().parent))

import neural_net  # noqa: E402
import solver_target_head as sth  # noqa: E402
from test_no_solver_inputs import EncoderTwin, KNOB as NO_SOLVER_KNOB, run_py  # noqa: E402


def small_model(width=798):
    torch.manual_seed(3)
    return neural_net.MosaicEntityNet(input_size=width, hidden_size=32, d_model=8, entity_layers=1,
                                      entity_heads=2, opp_points_head=True, value_head_variant="margin",
                                      input_rescale_v1=True)


def batch(n=16, width=890, seed=5):
    g = torch.Generator().manual_seed(seed)
    planes = torch.rand(n, neural_net.NUM_PLANES_CHANNELS, 6, 6, generator=g)
    states = torch.rand(n, width, generator=g)
    # Projektion 0/1 wie im Cache, Schaetzwerte klein
    idx = list(neural_net.SOLVER_INPUT_INDICES)
    states[:, idx[2:]] = (torch.rand(n, 90, generator=g) < 0.1).float()
    states[:, idx[:2]] = torch.rand(n, 2, generator=g) * 0.2
    return planes, states


class SplitColumns(unittest.TestCase):
    def test_split_is_index_complement_and_target_order(self):
        for width in (888, 890, 938):
            keep, target = sth.split_columns(width)
            drop = set(neural_net.SOLVER_INPUT_INDICES)
            self.assertEqual(keep, [i for i in range(width) if i not in drop])
            self.assertEqual(target, list(neural_net.SOLVER_INPUT_INDICES))
            self.assertEqual(len(keep), width - 92)
            self.assertEqual(len(target), 92)

    def test_cut_equals_s4_encoder_vector(self):
        off = run_py(EncoderTwin.CODE)
        on = run_py(EncoderTwin.CODE, **{NO_SOLVER_KNOB: "1"})
        keep, target = sth.split_columns(888)
        n = 0
        for a, b in zip(off, on):
            self.assertEqual([a[i] for i in keep], b)
            self.assertEqual(len(target), 92)
            n += 1
        self.assertGreaterEqual(n, 5)

    def test_cut_batch_returns_s4_columns_and_92_targets(self):
        model = small_model()
        sth.build(model, "cpu")
        _, states = batch()
        cut, tgt = sth.cut_batch(model, states)
        keep, target = sth.split_columns(890)
        self.assertEqual(tuple(cut.shape), (16, 798))
        self.assertTrue(torch.equal(cut, states[:, keep]))
        self.assertEqual(tuple(tgt.shape), (16, 92))
        self.assertTrue(torch.equal(tgt, states[:, target]))


class ConfigErrors(unittest.TestCase):
    def test_off_is_never_an_error(self):
        self.assertIsNone(sth.solver_target_head_config_error(False, towers=True, resume=True,
                                                              no_solver_inputs=True, warmstart_mode="fresh"))

    def test_good_case(self):
        self.assertIsNone(sth.solver_target_head_config_error(True))

    def test_each_bad_case(self):
        for kw in ({"no_solver_inputs": True}, {"towers": True}, {"resume": True},
                   {"warmstart_mode": "fresh"}):
            err = sth.solver_target_head_config_error(True, **kw)
            self.assertIsNotNone(err, kw)
            self.assertIn("MOSAIC_SOLVER_TARGET_HEAD", err)

    def test_data_width(self):
        for w in (888, 890, 938, 920, 968):
            self.assertIsNone(sth.data_width_error(w), w)
        for w in (798, 796, 700, 891):
            self.assertIsNotNone(sth.data_width_error(w), w)

    def test_knob_is_exact_one(self):
        from unittest import mock
        for val, want in (("1", True), ("0", False), ("true", False), ("", False)):
            with mock.patch.dict(os.environ, {sth.KNOB: val}):
                self.assertEqual(sth.solver_target_head_active(), want, val)
        with mock.patch.dict(os.environ, {}, clear=False):
            os.environ.pop(sth.KNOB, None)
            self.assertFalse(sth.solver_target_head_active())

    def test_prepare_datasets_sets_model_width_and_rejects_mismatch(self):
        class D:
            def __init__(self, w):
                self.states = torch.zeros(2, w)
                self.input_size = w
        a, b = D(890), D(890)
        self.assertEqual(sth.prepare_datasets(a, b, None), 798)
        self.assertEqual((a.input_size, b.input_size, a.states.shape[1]), (798, 798, 890))
        with self.assertRaises(SystemExit):
            sth.prepare_datasets(D(890), D(888))
        with self.assertRaises(SystemExit):
            sth.prepare_datasets(D(798))


class HeadOnModel(unittest.TestCase):
    def test_state_dict_has_no_head_keys_and_roundtrips(self):
        plain = small_model()
        model = small_model()
        ctx = sth.build(model, "cpu")
        self.assertEqual(sorted(model.state_dict().keys()), sorted(plain.state_dict().keys()))
        self.assertFalse(any("head" in k and k.startswith(("net.", "solver")) for k in model.state_dict()))
        self.assertNotIn(ctx.head, list(model.modules()))
        ckpt = {"model_state": {k: v.detach().cpu() for k, v in model.state_dict().items()},
                "input_size": 798, "num_actions": neural_net.NUM_ACTIONS, "hidden_size": 32,
                "input_rescale": neural_net.INPUT_RESCALE_V1}
        rebuilt, *_ = _build_from_ckpt(ckpt)
        self.assertEqual(int(rebuilt.input_size), 798)

    def test_global_rng_stream_untouched(self):
        torch.manual_seed(11)
        model = small_model()
        torch.manual_seed(11)
        before = torch.rand(4)
        torch.manual_seed(11)
        sth.build(model, "cpu")
        after = torch.rand(4)
        self.assertTrue(torch.equal(before, after))

    def test_head_loss_decreases_and_off_changes_nothing(self):
        model = small_model()
        planes, states = batch(32)
        # ohne Knopf: Verlust und Batch unveraendert, kein Zugriff aufs Ziel
        cut0, tgt0 = sth.cut_batch(model, states)
        self.assertIs(cut0, states)
        self.assertIsNone(tgt0)
        marker = torch.ones(())
        self.assertIs(sth.add_loss(model, marker, None, marker, 0), marker)
        ctx = sth.build(model, "cpu")
        cut, tgt = sth.cut_batch(model, states)
        opt = torch.optim.Adam(model.parameters(), lr=1e-3)
        self.assertGreater(sth.add_to_optimizer(model, opt), 0)
        self.assertEqual(len(opt.param_groups), 2)

        def head_value():
            with torch.no_grad():
                model(planes, cut)
                l_est, l_proj = sth.head_losses(ctx.head(ctx.features), tgt)
            return float(l_est), float(l_proj)

        est0, proj0 = head_value()
        for step in range(80):
            opt.zero_grad()
            out = model(planes, cut)
            zero = out[0].sum() * 0.0
            sth.add_loss(model, zero, tgt, zero + 1.0, step).backward()
            opt.step()
        self.assertEqual(ctx.n, 80)
        rep = sth.log_epoch(model, 1)
        self.assertEqual(rep["epoch"], 1)
        self.assertEqual(rep["grad_norm_samples"], 1)  # Schritt 0 (GRAD_EVERY = 100)
        self.assertIn("grad_norm_fusion_features", rep)
        self.assertEqual(ctx.n, 0)
        est1, proj1 = head_value()
        self.assertLess(proj1, proj0)
        self.assertLess(est1, est0)

    def test_val_add_and_log(self):
        model = small_model()
        planes, states = batch(8)
        ctx = sth.build(model, "cpu")
        cut, tgt = sth.cut_batch(model, states)
        model.eval()
        model(planes, cut)
        sth.val_add(model, tgt)
        rep = sth.log_epoch(model, 1)
        self.assertEqual(rep["val_rows"], 8)
        self.assertIn("val_estimate_r2", rep)
        self.assertGreater(rep["val_projection_bce_const"], 0.0)


def _build_from_ckpt(ckpt):
    out = neural_net.build_model_from_checkpoint(ckpt)
    return out if isinstance(out, tuple) else (out,)


if __name__ == "__main__":
    unittest.main()
