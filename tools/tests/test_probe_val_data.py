# -*- coding: utf-8 -*-
"""Reine Rechenfunktionen der Sondenhilfen `tools/probes/probe_val_data.py` (aus der Treue-Sonde des
zurueckgebauten Arms D3, E7 2026-12-21): keine Daten, keine Last.

Aufruf: python -X utf8 -m unittest tools.tests.test_probe_val_data
"""
from __future__ import annotations

import importlib.util
import unittest
from pathlib import Path

import torch

REPO = Path(__file__).resolve().parents[2]
NA = 12


class HeadComparison(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        spec = importlib.util.spec_from_file_location("pvd", REPO / "tools" / "probes" / "probe_val_data.py")
        cls.p = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cls.p)

    def test_head_comparison_identical_nets(self):
        g = torch.Generator().manual_seed(3)
        pol = torch.randn(10, NA, generator=g)
        masks = torch.ones(10, NA)
        v = torch.randn(10, 1, generator=g)
        s = self.p.finish_head_sums(self.p.head_comparison({"policy": pol, "value": v}, {"policy": pol, "value": v},
                                                           masks, torch.ones(10)))
        self.assertEqual(s["top1_uebereinstimmung"], 1.0)
        self.assertAlmostEqual(s["policy_kl_mittel"], 0.0, places=12)
        self.assertEqual(s["wert_abstand_rms"], 0.0)

    def test_add_sums_is_additive(self):
        a = {"rows": 2, "dv_abs": 1.0}
        b = {"rows": 3, "dv_abs": 0.5}
        self.assertEqual(self.p.add_sums(None, a), a)
        self.assertEqual(self.p.add_sums(a, b), {"rows": 5, "dv_abs": 1.5})


if __name__ == "__main__":
    unittest.main()
