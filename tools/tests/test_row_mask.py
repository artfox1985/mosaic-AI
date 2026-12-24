# -*- coding: utf-8 -*-
"""Zeilenmaske `engine/py/row_mask.py` (PREREG_entity_deviation_excursion_benefit.md par.10.6):
Vorab-Pruefung, Falten in Policy- und Wertgewicht, ohne Maske bitgleiches Training."""
from __future__ import annotations

import os
import sys
import tempfile
import types
import unittest

import numpy as np
import torch

_ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
sys.path.insert(0, os.path.join(_ROOT, "engine", "py"))
sys.path.insert(0, _ROOT)

import row_mask as rm  # noqa: E402
import train_losses as tl  # noqa: E402

N, A = 8, 5


class FakeDataset:
    def __init__(self, value_weights=True):
        g = torch.Generator().manual_seed(1)
        self.x = torch.rand(N, 4, generator=g)
        self.targets_p = torch.softmax(torch.rand(N, A, generator=g), dim=1)
        self.targets_v = torch.rand(N, 1, generator=g)
        self.policy_weights = torch.tensor([1.0, 1, 0, 1, 1, 1, 0, 1])
        self.value_weights = torch.tensor([1.0, 1, 1, 0, 1, 1, 1, 1]) if value_weights else None
        self.moon_order_targets = torch.zeros(N, 5)

    def __len__(self):
        return N


def _save(tmp, values, name="m.npy"):
    p = os.path.join(tmp, name)
    np.save(p, np.asarray(values))
    return p


def _losses(ds, rows, pred_p, pred_v):
    """Policy- und Wertverlust ueber die echten Bausteine des Trainings."""
    setup = types.SimpleNamespace(exclude_round5=False, mse_loss=torch.nn.MSELoss())
    masks = torch.ones(len(rows), A)
    rounds = torch.ones(len(rows), dtype=torch.int8)
    p_loss, rw = tl.policy_loss(pred_p[rows], masks, ds.targets_p[rows], ds.policy_weights[rows],
                                rounds, setup, "cpu")
    value_w = None if ds.value_weights is None else ds.value_weights[rows]
    rw = tl.fold_value_weight(rw, value_w, "cpu")
    rw2, denom = tl.row_weight_columns(rw)
    v_loss = tl.plain_value_loss(setup, pred_v[rows], None, ds.targets_v[rows], None, rw, rw2, denom)
    return p_loss, v_loss


class ConfigErrorTests(unittest.TestCase):
    def test_checks(self):
        with tempfile.TemporaryDirectory() as tmp:
            good = _save(tmp, np.array([1, 0, 1], np.uint8), "good.npy")
            self.assertIsNone(rm.row_mask_config_error(None, 3))
            self.assertIsNone(rm.row_mask_config_error(good, 3))
            self.assertIsNone(rm.row_mask_config_error(good))
            self.assertIn("fehlt", rm.row_mask_config_error(os.path.join(tmp, "no.npy"), 3))
            self.assertIn("Laenge", rm.row_mask_config_error(good, 4))
            self.assertIn("0 und 1", rm.row_mask_config_error(_save(tmp, [1, 0, 2], "a.npy"), 3))
            self.assertIn("wirkungslos", rm.row_mask_config_error(_save(tmp, [1, 1, 1], "b.npy"), 3))
            self.assertIn("nur Nullen", rm.row_mask_config_error(_save(tmp, [0, 0, 0], "c.npy"), 3))
            self.assertIn("Dimension", rm.row_mask_config_error(_save(tmp, [[1, 0]], "d.npy"), 2))

    def test_manifest_fields(self):
        self.assertEqual(rm.row_mask_manifest_fields(None), {})
        with tempfile.TemporaryDirectory() as tmp:
            p = _save(tmp, np.array([1, 0], np.uint8))
            fields = rm.row_mask_manifest_fields(p)
            self.assertEqual(fields["row_mask_sha256"], rm.file_sha256(p))
            self.assertNotIn("\\", fields["row_mask"])


class ApplyTests(unittest.TestCase):
    MASK = [1, 0, 1, 1, 0, 1, 1, 1]

    def test_masked_row_leaves_policy_and_value_loss(self):
        g = torch.Generator().manual_seed(2)
        pred_p, pred_v = torch.rand(N, A, generator=g), torch.rand(N, 1, generator=g)
        kept = [i for i, m in enumerate(self.MASK) if m]
        for has_value_w in (True, False):
            with self.subTest(value_weights=has_value_w), tempfile.TemporaryDirectory() as tmp:
                plain, masked = FakeDataset(has_value_w), FakeDataset(has_value_w)
                msg = rm.apply_row_mask(masked, _save(tmp, np.array(self.MASK, np.uint8)))
                self.assertIn("2 von 8", msg)
                full = _losses(masked, list(range(N)), pred_p, pred_v)
                reference = _losses(plain, kept, pred_p, pred_v)
                torch.testing.assert_close(full[0], reference[0])
                torch.testing.assert_close(full[1], reference[1])
                self.assertTrue((masked.moon_order_targets[1] == -1).all())
                self.assertTrue((masked.moon_order_targets[0] == 0).all())
                # Wertgewicht der Wuerfelphase (Zeile 3 = 0) bleibt erhalten.
                if has_value_w:
                    self.assertEqual(float(masked.value_weights[3]), 0.0)

    def test_wrong_length_raises(self):
        with tempfile.TemporaryDirectory() as tmp:
            ds = FakeDataset()
            with self.assertRaises(ValueError):
                rm.apply_row_mask(ds, _save(tmp, np.array([1, 0], np.uint8)))

    def test_without_mask_bit_identical_weights(self):
        def train(path_or_skip):
            torch.manual_seed(3)
            ds = FakeDataset()
            if path_or_skip != "skip":
                self.assertIsNone(rm.apply_row_mask(ds, path_or_skip))
            net_p, net_v = torch.nn.Linear(4, A), torch.nn.Linear(4, 1)
            opt = torch.optim.SGD(list(net_p.parameters()) + list(net_v.parameters()), lr=0.1)
            for start in range(0, N, 4):
                opt.zero_grad()
                p_loss, v_loss = _losses(ds, list(range(start, start + 4)), net_p(ds.x), net_v(ds.x))
                (p_loss + v_loss).backward()
                opt.step()
            return torch.cat([t.detach().reshape(-1) for n in (net_p, net_v) for t in n.parameters()])

        base = train("skip")
        for empty in (None, ""):
            self.assertTrue(torch.equal(base, train(empty)))


class BlockProbeMaskTests(unittest.TestCase):
    """Die Block-Sonde nimmt die Maske aus dem Manifest des Rumpfs; Rezept und Manifest muessen sich einig sein."""

    ARGS = {"value_target_lambda_by_round": "0.3,0.3,0.3,0.3,0.3", "margin_value_subsample_q": 0.25, "lr": 5e-05,
            "lr_t_max": 12, "value_target_variant": "nortv", "margin_target": "rest", "epochs": 4}

    def _settings(self, recipe_mask, manifest_mask):
        import json
        sys.path.insert(0, os.path.join(_ROOT, "tools", "probes"))
        sys.path.insert(0, os.path.join(_ROOT, "tools"))
        from round_block_probe import recipe_settings
        with tempfile.TemporaryDirectory() as tmp:
            path = os.path.join(tmp, "r.json")
            cls = {"description": "x", **({"row_mask": recipe_mask} if recipe_mask else {})}
            with open(path, "w", encoding="utf-8") as f:
                json.dump({"recipe_version": 1, "tool": "train", "description": "x", "common": self.ARGS,
                           "env": {}, "classes": {"c": cls}}, f)
            cli = {"row_mask": manifest_mask, "row_mask_sha256": "ab"} if manifest_mask else {}
            return recipe_settings(path, "c", {"cli_args": cli})

    def test_mask_comes_from_manifest(self):
        st = self._settings("data/m.npy", "data/m.npy")
        self.assertEqual((st["row_mask"], st["row_mask_sha256"]), ("data/m.npy", "ab"))
        self.assertNotIn("row_mask", self._settings(None, None))

    def test_disagreement_aborts(self):
        for pair in (("data/m.npy", None), (None, "data/m.npy"), ("data/a.npy", "data/b.npy")):
            with self.assertRaises(SystemExit):
                self._settings(*pair)


if __name__ == "__main__":
    unittest.main()
