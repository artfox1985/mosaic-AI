# -*- coding: utf-8 -*-
"""DAgger Variante A (engine/py/dagger_freeze.py, PREREG_entity_net_tiling.md par.4i-h-4 Punkt 3a).

Belegt an einem kleinen Netz mit BatchNorm: Konfigpruefung, Namensgrenze am Punkt, eingefrorene
Parameter UND Laufstatistik bleiben unveraendert (auch nach model.train()), trainierbare ver-
aendern sich, AdamW-Weight-Decay laesst Gradientenlose in Ruhe, Option None aendert nichts, und
train.py ruft nichts ohne die Option auf.
"""
from __future__ import annotations

import copy
import pickle
import sys
import unittest
from pathlib import Path

import torch
from torch import nn

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(Path(__file__).resolve().parent))

from dagger_freeze import apply_trainable_groups, trainable_groups_config_error  # noqa: E402
from source_parser import module_literal, parser_from_main_block  # noqa: E402


class Tiny(nn.Module):
    def __init__(self):
        super().__init__()
        self.conv = nn.Sequential(nn.Linear(6, 8), nn.BatchNorm1d(8))
        self.fusion = nn.Sequential(nn.Linear(8, 8), nn.BatchNorm1d(8), nn.ReLU(), nn.Linear(8, 8))
        self.fusionx = nn.Linear(8, 8)  # darf von "fusion" NICHT getroffen werden
        self.policy_head = nn.Linear(8, 3)

    def forward(self, x):
        return self.policy_head(self.fusionx(self.fusion(self.conv(x))))


def _snapshot(model):
    return {k: v.detach().clone() for k, v in model.state_dict().items()}


def _train_steps(model, opt, steps=5):
    torch.manual_seed(0)
    for _ in range(steps):
        model.train()  # wie train.py nach jeder Validierung
        x = torch.randn(16, 6)
        loss = model(x).pow(2).mean()
        opt.zero_grad()
        loss.backward()
        opt.step()


class ConfigError(unittest.TestCase):
    def test_none_and_valid(self):
        self.assertIsNone(trainable_groups_config_error(None))
        self.assertIsNone(trainable_groups_config_error("flat_branch,fusion"))
        self.assertIsNone(trainable_groups_config_error("fusion.0"))

    def test_invalid(self):
        for bad in ("", "  ", "a,,b", "a b", "a,a", "a/b", ",x", 5):
            self.assertIsNotNone(trainable_groups_config_error(bad), bad)


class Apply(unittest.TestCase):
    def test_prefix_boundary_and_summary(self):
        m = Tiny()
        total = sum(p.numel() for p in m.parameters())
        s = apply_trainable_groups(m, "fusion,policy_head")
        self.assertFalse(m.fusionx.weight.requires_grad)  # "fusion" trifft "fusionx" nicht
        self.assertTrue(m.fusion[0].weight.requires_grad)
        self.assertTrue(m.fusion[1].weight.requires_grad)
        self.assertFalse(m.conv[0].weight.requires_grad)
        self.assertEqual(s["trainable_params"] + s["frozen_params"], total)
        self.assertEqual(s["groups"]["fusion"], sum(p.numel() for p in m.fusion.parameters()))
        self.assertEqual(s["groups"]["policy_head"], 8 * 3 + 3)
        self.assertEqual(s["frozen_batchnorm"], ["conv.1"])

    def test_dotted_prefix(self):
        m = Tiny()
        s = apply_trainable_groups(m, "fusion.0")
        self.assertEqual(s["trainable_params"], 8 * 8 + 8)

    def test_errors(self):
        with self.assertRaises(ValueError):
            apply_trainable_groups(Tiny(), "nope")
        with self.assertRaises(ValueError):
            apply_trainable_groups(Tiny(), "conv,nope")
        with self.assertRaises(ValueError):
            apply_trainable_groups(Tiny(), "conv,fusion,fusionx,policy_head")  # friert nichts ein
        with self.assertRaises(ValueError):
            apply_trainable_groups(Tiny(), "")

    def test_frozen_params_and_running_stats_unchanged(self):
        torch.manual_seed(1)
        m = Tiny()
        apply_trainable_groups(m, "fusion,policy_head")
        before = _snapshot(m)
        # wie train.py: ALLE Parameter im Optimierer, AdamW mit Weight Decay
        opt = torch.optim.AdamW(list(m.parameters()), lr=1e-2, weight_decay=0.1)
        _train_steps(m, opt)
        after = _snapshot(m)
        for k in before:
            same = torch.equal(before[k], after[k])
            if k.startswith(("conv.", "fusionx.")):
                self.assertTrue(same, f"eingefroren, aber veraendert: {k}")  # inkl. running_mean/var
            else:
                if k.endswith("num_batches_tracked") or k.startswith("conv."):
                    continue
                self.assertFalse(same, f"trainierbar, aber unveraendert: {k}")
        self.assertEqual(int(after["conv.1.num_batches_tracked"]), 0)

    def test_hook_survives_train_calls_and_copy(self):
        m = Tiny()
        apply_trainable_groups(m, "fusion,policy_head")
        m2 = copy.deepcopy(m)
        pickle.dumps(m2)
        for mm in (m, m2):
            mm.train()
            self.assertTrue(mm.conv[1].training)  # Flag nach train() wieder an ...
            rm = mm.conv[1].running_mean.clone()
            mm(torch.randn(4, 6))
            self.assertFalse(mm.conv[1].training)  # ... der Hook setzt es vor dem Lauf zurueck
            self.assertTrue(torch.equal(rm, mm.conv[1].running_mean))
            self.assertTrue(mm.fusion[1].training)  # trainierbares BatchNorm bleibt im Trainingsmodus

    def test_adamw_weight_decay_skips_frozen(self):
        p_frozen = nn.Parameter(torch.ones(3), requires_grad=False)
        p_train = nn.Parameter(torch.ones(3))
        opt = torch.optim.AdamW([p_frozen, p_train], lr=0.1, weight_decay=0.5)
        (p_train.sum()).backward()
        opt.step()
        self.assertTrue(torch.equal(p_frozen, torch.ones(3)))
        self.assertFalse(torch.equal(p_train, torch.ones(3)))
        self.assertNotIn(p_frozen, opt.state)

    def test_none_changes_nothing(self):
        # Ohne Option wird nichts angefasst: gleiche Gewichte nach identischem Training.
        torch.manual_seed(2)
        a = Tiny()
        b = copy.deepcopy(a)
        for m in (a, b):
            _train_steps(m, torch.optim.Adam(list(m.parameters()), lr=1e-2))
        for k, v in a.state_dict().items():
            self.assertTrue(torch.equal(v, b.state_dict()[k]), k)
        self.assertTrue(all(p.requires_grad for p in a.parameters()))
        self.assertEqual(len(a.conv[1]._forward_pre_hooks), 0)


class TrainPyWiring(unittest.TestCase):
    def test_option_default_none_and_guarded_call(self):
        parser = parser_from_main_block(REPO / "train.py", extra_names={
            "VALUE_HEAD_VARIANTS": module_literal(REPO / "engine" / "py" / "neural_net.py",
                                                  "VALUE_HEAD_VARIANTS")})
        self.assertIsNone(parser.parse_args(["--name", "x"]).trainable_groups)
        self.assertEqual(parser.parse_args(["--name", "x", "--trainable-groups", "flat_branch,fusion"]).trainable_groups,
                         "flat_branch,fusion")
        src = (REPO / "train.py").read_text(encoding="utf-8")
        self.assertEqual(src.count("apply_trainable_groups("), 1)
        self.assertIn("if trainable_groups is not None:\n        _freeze_summary = apply_trainable_groups(",
                      src.replace("\r\n", "\n"))


if __name__ == "__main__":
    unittest.main()
