# -*- coding: utf-8 -*-
"""lambda je Runde (PREREG_entity_search_generations.md par.4e).

Prueft `MosaicDataset.apply_value_target_lambda_by_round` an einem kuenstlichen
Datensatz ohne Cache und ohne Korpus:

* fuenfmal derselbe Wert ist bitgleich zum skalaren Zweig (WDL und tanh);
* je Runde wird mit dem lambda DIESER Runde gemischt, nur wo root_q_mask 1 ist;
* Zeilen ohne root_q bleiben unveraendert;
* falsche Laenge, Werte ausserhalb [0,1] und Runden ausserhalb 1..5 brechen ab;
* `train.parse_lambda_by_round`: None bleibt None (Bestand), Text wird gelesen.
"""
from __future__ import annotations

import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))

import torch  # noqa: E402

from corpus_dataset import MosaicDataset  # noqa: E402


def make_dataset(seed=0, n=200):
    g = torch.Generator().manual_seed(seed)
    ds = MosaicDataset.__new__(MosaicDataset)
    ds.rounds = torch.randint(1, 6, (n,), generator=g).to(torch.int8)
    ds.root_q = torch.rand(n, generator=g) * 2.0 - 1.0
    ds.root_q_mask = (torch.rand(n, generator=g) < 0.7).float()
    ds.values_wdl = torch.rand(n, 1, generator=g)
    ds.values = torch.rand(n, 1, generator=g) * 2.0 - 1.0
    return ds


class LambdaByRound(unittest.TestCase):
    def test_constant_profile_equals_scalar_bitwise(self):
        for lam in (0.0, 0.3, 0.7, 1.0):
            for wdl in (True, False):
                a, b = make_dataset(1), make_dataset(1)
                fa = a.apply_value_target_lambda(lam, wdl=wdl)
                fb = b.apply_value_target_lambda_by_round([lam] * 5, wdl=wdl)
                self.assertEqual(fa, fb)
                self.assertTrue(torch.equal(a.values_wdl, b.values_wdl), (lam, wdl))
                self.assertTrue(torch.equal(a.values, b.values), (lam, wdl))

    def test_per_round_mixing(self):
        lams = [0.3, 0.4, 0.6, 0.8, 0.9]
        ds, ref = make_dataset(2), make_dataset(2)
        ds.apply_value_target_lambda_by_round(lams, wdl=True)
        p_root = (ref.root_q + 1.0) / 2.0
        for i in range(len(ref.rounds)):
            r = int(ref.rounds[i])
            v0 = float(ref.values_wdl[i, 0])
            got = float(ds.values_wdl[i, 0])
            if ref.root_q_mask[i] > 0:
                want = lams[r - 1] * v0 + (1.0 - lams[r - 1]) * float(p_root[i])
                self.assertAlmostEqual(got, want, places=6)
            else:
                self.assertEqual(got, v0)
        self.assertTrue(torch.equal(ds.values, ref.values), "tanh-Feld im WDL-Zweig unberuehrt")

    def test_rejects_bad_input(self):
        ds = make_dataset(3)
        with self.assertRaises(ValueError):
            ds.apply_value_target_lambda_by_round([0.5] * 4, wdl=True)
        with self.assertRaises(ValueError):
            ds.apply_value_target_lambda_by_round([0.5, 0.5, 1.2, 0.5, 0.5], wdl=True)
        ds.rounds[0] = 0
        with self.assertRaises(ValueError):
            ds.apply_value_target_lambda_by_round([0.5] * 5, wdl=True)

    def test_train_parser(self):
        import train
        self.assertIsNone(train.parse_lambda_by_round(None))
        self.assertEqual(train.parse_lambda_by_round("0.3,0.4,0.6,0.8,0.9"),
                         [0.3, 0.4, 0.6, 0.8, 0.9])
        with self.assertRaises(SystemExit):
            train.parse_lambda_by_round("0.3,0.4")
        with self.assertRaises(SystemExit):
            train.parse_lambda_by_round("0.3,0.4,x,0.8,0.9")


if __name__ == "__main__":
    unittest.main()
