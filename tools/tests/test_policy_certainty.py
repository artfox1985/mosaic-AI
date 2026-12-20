"""g4 T4 (engine/py/policy_certainty.py, train.py `--policy-certainty-measure/-alpha`): Policy-Verlust
nach Zielsicherheit gewichten. CPU, Mini-Netz, ohne Daten.

Geprueft: Mass (One-Hot 1, Gleichverteilung 0, n_legal 1 gibt 1); Faktor mit Mittel 1 ueber die
Zeilen mit w > 0, Kappung, Zeilen mit w = 0 unberuehrt, steigt mit der Sicherheit; Konfig-Fehler;
im echten `_train_one_epoch`: Knopf aus (None) ist bitgleich zu einem zweiten Lauf ohne Knopf und
zum Aufbau ohne das Feld, Knopf an mit alpha ~ 0 gleicht dem Bestand (allclose), Knopf an mit
alpha 1 veraendert die Gewichte.

Aufruf: python -X utf8 -m unittest tools.tests.test_policy_certainty
"""
from __future__ import annotations

import dataclasses
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO / "tools"))
sys.path.append(str(REPO / "tools" / "tests"))

import torch  # noqa: E402

from policy_certainty import (CERTAINTY_MEASURES, certainty_config_error,  # noqa: E402
                              certainty_weight_factor, target_entropy_certainty)
from net_test_helpers import EpochRun, states_equal  # noqa: E402


def _targets():
    """4 Zeilen mit 6 legalen Aktionen: One-Hot, scharf, weich, gleichverteilt."""
    t = torch.tensor([[1.0, 0, 0, 0, 0, 0],
                      [0.80, 0.10, 0.05, 0.03, 0.01, 0.01],
                      [0.30, 0.25, 0.20, 0.10, 0.10, 0.05],
                      [1 / 6] * 6])
    return t, torch.ones(4, 6)


class Measure(unittest.TestCase):
    def test_certainty_measure_cases(self):
        t, m = _targets()
        c = target_entropy_certainty(t, m)
        cases = {
            "one_hot_is_1": lambda: self.assertAlmostEqual(float(c[0]), 1.0, places=5),
            "uniform_is_0": lambda: self.assertAlmostEqual(float(c[3]), 0.0, places=5),
            "monotone_in_sharpness": lambda: self.assertTrue(bool(c[0] > c[1] > c[2] > c[3])),
            "single_legal_action_is_certain": lambda: self.assertEqual(float(
                target_entropy_certainty(torch.tensor([[1.0, 0.0, 0.0]]),
                                         torch.tensor([[1.0, 0.0, 0.0]]))[0]), 1.0),
        }
        for name, check in cases.items():
            with self.subTest(case=name):
                check()

    def test_factor_mean_one_on_valid_rows_and_monotone(self):
        t, m = _targets()
        w = torch.tensor([1.0, 1.0, 1.0, 0.0])
        f = certainty_weight_factor(t, m, w, "target_entropy", 1.0)
        self.assertAlmostEqual(float((f * w).sum() / w.sum()), 1.0, places=5)
        self.assertEqual(float(f[3]), 1.0)              # w = 0: Faktor 1
        self.assertTrue(bool(f[0] > f[1] > f[2]))
        self.assertTrue(bool(((f >= 0.0)).all()) and not f.requires_grad)

    def test_factor_edge_cases(self):
        t, m = _targets()
        with self.subTest(case="clamp_bounds_before_normalisation"):
            f = certainty_weight_factor(t, m, torch.ones(4), "target_entropy", 8.0)
            self.assertTrue(float(f.max() / f.min()) <= 16.0 + 1e-4)   # 4,0 / 0,25
        with self.subTest(case="no_valid_rows"):
            f = certainty_weight_factor(t, m, torch.zeros(4), "target_entropy", 1.0)
            self.assertTrue(torch.equal(f, torch.ones(4)))

    def test_config_error(self):
        self.assertIsNone(certainty_config_error(None, None))
        self.assertIsNone(certainty_config_error("target_entropy", 0.5))
        for args in ((None, 0.5), ("nope", 0.5), ("target_entropy", None), ("target_entropy", 0.0),
                     ("target_entropy", -1.0), ("target_entropy", float("nan"))):
            self.assertIsNotNone(certainty_config_error(*args), args)
        self.assertEqual(CERTAINTY_MEASURES, ("target_entropy",))


class InEpoch(EpochRun, unittest.TestCase):
    def _final(self, certainty):
        setup = dataclasses.replace(self._setup(), policy_certainty=certainty)
        net, out = self._run(setup, opt_cls=torch.optim.SGD, lr=0.1)
        return net.state_dict(), out

    def test_knob_off_tiny_alpha_and_alpha_one(self):
        import train
        self.assertIsNone(train.LossSetup.__dataclass_fields__["policy_certainty"].default)
        a, _ = self._final(None)
        with self.subTest(case="knob_off_is_bitwise_existing_behaviour"):
            b = self._run(self._setup(), opt_cls=torch.optim.SGD, lr=0.1)[0].state_dict()
            self.assertTrue(states_equal(a, b, list(a)))
        with self.subTest(case="knob_on_tiny_alpha_matches_existing"):
            b, _ = self._final(("target_entropy", 1e-9))
            for (k, x), y in zip(a.items(), b.values()):
                if x.is_floating_point():
                    self.assertTrue(torch.allclose(x, y, rtol=0, atol=1e-6), k)
        with self.subTest(case="knob_on_changes_weights"):
            b, out = self._final(("target_entropy", 1.0))
            self.assertTrue(torch.isfinite(torch.tensor(out["t_loss"])))
            self.assertFalse(states_equal(a, b, list(a)))


if __name__ == "__main__":
    unittest.main()
