# -*- coding: utf-8 -*-
"""Linien-Teile im Hauptkopf `engine/py/line_parts.py` (PREREG_entity_line_parts_value_head.md par.3):
Start wie der Bestand, Faltung, Vorab-Pruefung, Ziel im Batch, Verlust, kein Eingriff ohne Knopf."""
import contextlib
import io
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace

import numpy as np
import torch

_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT / "engine" / "py"))

import line_parts as lp  # noqa: E402


def tiny_model(hidden=8):
    torch.manual_seed(3)
    head = torch.nn.Sequential(torch.nn.Linear(5, hidden), torch.nn.ReLU(), torch.nn.Linear(hidden, 2),
                               torch.nn.Identity())
    return SimpleNamespace(value_head=head)


def write_side_file(tmp, rows=6, variance=None):
    path = os.path.join(tmp, "parts.npy")
    np.save(path, np.arange(rows * lp.N_PARTS, dtype=np.int8).reshape(rows, lp.N_PARTS) % 7)
    meta = {"target_variance": variance if variance is not None else [2.0] * lp.N_PARTS, "variance_rows": rows}
    Path(lp.sidecar_path(path)).write_text(json.dumps(meta), encoding="utf-8")
    np.save(lp.round_path(path), np.ones((rows, lp.N_PARTS), dtype=np.int8))
    meta = {"target_variance": [4.0] * lp.N_PARTS, "variance_rows": rows}
    Path(lp.sidecar_path(lp.round_path(path))).write_text(json.dumps(meta), encoding="utf-8")
    return path


class Head(unittest.TestCase):
    def test_attached_head_starts_identical_and_keeps_parameter_names(self):
        model = tiny_model()
        x = torch.randn(4, 5)
        before = model.value_head(x)
        state_before = torch.random.get_rng_state()
        self.assertIsNotNone(lp.attach_line_parts(model, "x.npy"))
        self.assertTrue(torch.equal(torch.random.get_rng_state(), state_before))
        self.assertTrue(torch.equal(model.value_head(x), before))
        keys = sorted(k for k in model.value_head.state_dict() if k.startswith("2."))
        self.assertEqual(keys, ["2.bias", "2.parts_bias", "2.parts_weight", "2.round_bias", "2.round_weight",
                                "2.weight"])

    def test_without_knob_nothing_is_touched(self):
        model = tiny_model()
        layer = model.value_head[2]
        self.assertIsNone(lp.attach_line_parts(model, None))
        self.assertIs(model.value_head[2], layer)
        self.assertEqual(lp.setup_line_parts(model, object(), None), [])
        self.assertEqual(lp.line_parts_manifest_fields(None), {})
        batch = (1, 2, 3)
        self.assertEqual(lp.pop_line_parts(batch, SimpleNamespace(), "cpu"), (batch, None))
        loss = torch.tensor(1.5)
        self.assertIs(lp.add_line_parts_term(loss, model, None, 0.2, None), loss)

    def test_location_is_rest_plus_own_minus_opponent_parts(self):
        model = tiny_model()
        lp.attach_line_parts(model, "x.npy")
        layer = model.value_head[2]
        with torch.no_grad():
            layer.parts_bias[:12] = 1.0     # 12 eigene Linien je +1
            layer.parts_bias[12:] = 0.25    # 12 Gegner-Linien je 0,25 -> -3
        x = torch.randn(3, 5)
        base = torch.nn.functional.linear(model.value_head[1](model.value_head[0](x)), layer.weight, layer.bias)
        out = model.value_head(x)
        self.assertTrue(torch.allclose(out[:, 0], base[:, 0] + 12.0 - 3.0, atol=1e-5))
        self.assertTrue(torch.equal(out[:, 1], base[:, 1]))

    def test_fold_reproduces_the_unfolded_head(self):
        model = tiny_model()
        lp.attach_line_parts(model, "x.npy")
        layer = model.value_head[2]
        with torch.no_grad():
            layer.parts_weight.normal_()
            layer.parts_bias.normal_()
            layer.round_weight.normal_()                 # Runden-Ausgaenge aendern mu nicht
            layer.round_bias.normal_()
        state = {f"value_head.{k}": v for k, v in model.value_head.state_dict().items()}
        folded = lp.fold_line_parts_state(state)
        self.assertNotIn(lp.PARTS_WEIGHT_KEY, folded)
        self.assertNotIn(lp.ROUND_WEIGHT_KEY, folded)
        self.assertIn(lp.PARTS_WEIGHT_KEY, state)            # Original bleibt unberuehrt
        plain = tiny_model()
        plain.value_head.load_state_dict({k.split(".", 1)[1]: v for k, v in folded.items()})
        x = torch.randn(16, 5)
        self.assertLess(float((plain.value_head(x) - model.value_head(x)).abs().max()), 1e-4)

    def test_fold_and_warm_state_leave_plain_states_alone(self):
        state = {"value_head.2.weight": torch.zeros(2, 4), "value_head.2.bias": torch.zeros(2)}
        self.assertIs(lp.fold_line_parts_state(state), state)
        with_parts = {**state, lp.PARTS_WEIGHT_KEY: torch.ones(24, 4), lp.PARTS_BIAS_KEY: torch.ones(24)}
        self.assertIs(lp.line_parts_warm_state(with_parts, "x.npy"), with_parts)
        self.assertNotIn(lp.PARTS_WEIGHT_KEY, lp.line_parts_warm_state(with_parts, None))


class Targets(unittest.TestCase):
    def test_config_error(self):
        with tempfile.TemporaryDirectory() as tmp:
            good = write_side_file(tmp)
            self.assertIsNone(lp.line_parts_config_error(None))
            self.assertIsNone(lp.line_parts_config_error(good, "logistic", 6))
            self.assertIn("logistic", lp.line_parts_config_error(good, None))
            self.assertIn("Zeilen", lp.line_parts_config_error(good, "logistic", 7))
            self.assertIn("fehlt", lp.line_parts_config_error(os.path.join(tmp, "no.npy"), "logistic"))
            os.replace(lp.round_path(good), os.path.join(tmp, "moved.npy"))
            self.assertIn("_round.npy fehlt", lp.line_parts_config_error(good, "logistic"))
            os.replace(os.path.join(tmp, "moved.npy"), lp.round_path(good))
            bad = os.path.join(tmp, "bad.npy")
            np.save(bad, np.zeros((6, 3), dtype=np.int8))
            Path(lp.sidecar_path(bad)).write_text(json.dumps({"target_variance": [1.0] * 24}), encoding="utf-8")
            self.assertIn("erwartet", lp.line_parts_config_error(bad, "logistic"))
            zero = os.path.join(tmp, "zero.npy")
            np.save(zero, np.zeros((6, 24), dtype=np.int8))
            Path(lp.sidecar_path(zero)).write_text(json.dumps({"target_variance": [0.0] * 24}), encoding="utf-8")
            self.assertIn("Varianzen", lp.line_parts_config_error(zero, "logistic"))

    def test_setup_attaches_targets_and_pop_takes_the_last_field(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = write_side_file(tmp, rows=6)
            model = tiny_model()
            dataset = [None] * 6

            class Data(list):
                pass
            dataset = Data(dataset)
            msgs = lp.setup_line_parts(model, dataset, path, "logistic")
            self.assertEqual(len(msgs), 2)
            self.assertEqual(tuple(dataset.line_parts.shape), (6, 48))
            self.assertTrue(torch.allclose(lp.parts_layer(model).inv_var,
                                           torch.cat([torch.full((24,), 0.5), torch.full((24,), 0.25)])))
            batch = ("a", "b", dataset.line_parts[:2])
            rest, target = lp.pop_line_parts(batch, dataset, "cpu")
            self.assertEqual(rest, ("a", "b"))
            self.assertEqual(target.dtype, torch.float32)
            fields = lp.line_parts_manifest_fields(path)
            self.assertEqual(fields["line_parts_sha256"], lp.file_sha256(path))
            self.assertEqual(fields["line_parts_round_sha256"], lp.file_sha256(lp.round_path(path)))
            self.assertNotIn("\\", fields["line_parts"])

    def test_loss_by_hand(self):
        pred = torch.zeros(2, 24)
        target = torch.zeros(2, 24)
        target[0, 0] = 4.0                      # Fehler 16, Varianz 2 -> 8, Mittel ueber 24 Teile -> 1/3
        inv_var = torch.full((24,), 0.5)
        self.assertAlmostEqual(float(lp.line_parts_loss(pred, target, inv_var, torch.tensor([1.0, 1.0]))), 1 / 6)
        self.assertAlmostEqual(float(lp.line_parts_loss(pred, target, inv_var, torch.tensor([1.0, 0.0]))), 1 / 3)

    def test_term_uses_row_weights_and_reaches_the_parts(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = write_side_file(tmp, rows=4)

            class Data(list):
                pass
            dataset = Data([None] * 4)
            model = tiny_model()
            lp.setup_line_parts(model, dataset, path, "logistic")
            model.value_head(torch.randn(4, 5))
            target = dataset.line_parts.float()
            wdl = torch.tensor([1, -1, 0, 1])
            total = lp.add_line_parts_term(torch.tensor(0.0), model, target, 0.2, wdl,
                                           row_weight=torch.tensor([1.0, 1.0, 1.0, 0.0]),
                                           value_subsample=torch.tensor([1.0, 1.0, 0.0, 1.0]))
            # nur Zeile 0 bleibt: Ausgang bekannt, Zeilengewicht 1, in der Stichprobe; beide Ausgaenge
            # stehen bei 0: Teile bis Partieende (Varianz 2) plus Rundenziele 1 (Varianz 4 -> 0,25)
            want = 0.2 * (float((target[0, :24] ** 2 * 0.5).mean()) + 0.25)
            self.assertAlmostEqual(float(total), want, places=5)
            total.backward()
            layer = lp.parts_layer(model)
            self.assertGreater(float(layer.parts_bias.grad.abs().sum()), 0.0)
            self.assertGreater(float(layer.round_bias.grad.abs().sum()), 0.0)

    def test_log_line_every_n_steps(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = write_side_file(tmp, rows=4)

            class Data(list):
                pass
            dataset = Data([None] * 4)
            model = tiny_model()
            lp.setup_line_parts(model, dataset, path, "logistic")
            lp.parts_layer(model).log_state["steps"] = lp.LOG_EVERY - 1
            x = torch.randn(4, 5)
            main = model.value_head(x).sum()
            buf = io.StringIO()
            with contextlib.redirect_stdout(buf):
                lp.add_line_parts_term(main, model, dataset.line_parts.float(), 0.2, torch.ones(4))
            self.assertIn("Gradientennorm", buf.getvalue())


if __name__ == "__main__":
    unittest.main()
