# -*- coding: utf-8 -*-
"""Warmstart-Verbreiterung der ersten Flach-Schicht (`train.widen_flat_input_weight`).

Anlass 2026-12-03 (Paket g2-b14): g1-b58 hat Eingang 890 = 888 + Buchungs-Block, g2-b14 920 = 888 + 30
Chip-Werte + Buchungs-Block. Hinten angehaengte Nullspalten haetten die Buchungs-Gewichte auf die ersten zwei
Chip-Werte gelegt. Geprueft wird: die alten Spalten landen an den Stellen ihrer Werte im neuen Vektor, die neuen
Spalten sind null, und das verbreiterte Netz rechnet auf dem neuen Vektor genau das alte Ergebnis.
"""
from __future__ import annotations

import sys
import unittest
from pathlib import Path

import torch

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO))

from train import widen_flat_input_weight  # noqa: E402


class WidenFlatInputWeightTest(unittest.TestCase):
    def test_booked_block_stays_at_the_end(self):
        torch.manual_seed(0)
        old = torch.randn(5, 890)
        new, at = widen_flat_input_weight(old, 920)
        self.assertEqual(at, 888)
        self.assertEqual(tuple(new.shape), (5, 920))
        self.assertTrue(torch.equal(new[:, :888], old[:, :888]))
        self.assertTrue(torch.equal(new[:, 888:918], torch.zeros(5, 30)))
        self.assertTrue(torch.equal(new[:, 918:920], old[:, 888:890]))
        # gleiche Ausgabe: alter Vektor (Basis + Buchung) gegen neuen (Basis + Chips + Buchung)
        base, chips, booked = torch.randn(3, 888), torch.rand(3, 30), torch.randn(3, 2)
        y_old = torch.cat([base, booked], 1) @ old.T
        y_new = torch.cat([base, chips, booked], 1) @ new.T
        self.assertTrue(torch.allclose(y_old, y_new, atol=1e-5))

    def test_without_booked_block_appends(self):
        old = torch.randn(4, 888)
        new, at = widen_flat_input_weight(old, 918)
        self.assertEqual(at, 888)
        self.assertTrue(torch.equal(new[:, :888], old))
        self.assertTrue(torch.equal(new[:, 888:], torch.zeros(4, 30)))

    def test_switching_the_booked_block_is_refused(self):
        with self.assertRaises(SystemExit):
            widen_flat_input_weight(torch.randn(2, 888), 920)


if __name__ == "__main__":
    unittest.main()
