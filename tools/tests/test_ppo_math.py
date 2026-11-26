"""Rechenbausteine der PPO-Schleife (tools/ppo/ppo_math.py), ohne Engine.

Jeder Fall ist von Hand nachgerechnet; die Zahlen stehen im Test, damit ein Fehler in der
Formel nicht still mit einem ebenso falschen Erwartungswert uebereinstimmt.
"""
import math
import os
import sys
import unittest

import numpy as np
import torch

_ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
sys.path.insert(0, os.path.join(_ROOT, "tools", "ppo"))

import ppo_math as pm  # noqa: E402


class GaeTest(unittest.TestCase):
    def test_terminal_reward_hand_example(self):
        # values 0.5, 0.2, -0.1; Ausgang +1 nach der letzten Entscheidung; gamma 1, lambda 0.5.
        # delta = [0.2-0.5, -0.1-0.2, 1-(-0.1)] = [-0.3, -0.3, 1.1]
        # A2 = 1.1; A1 = -0.3 + 0.5*1.1 = 0.25; A0 = -0.3 + 0.5*0.25 = -0.175
        adv, ret = pm.terminal_trajectory_gae(np.array([0.5, 0.2, -0.1]), 1.0, 1.0, 0.5)
        np.testing.assert_allclose(adv, [-0.175, 0.25, 1.1], atol=1e-12)
        np.testing.assert_allclose(ret, [0.325, 0.45, 1.0], atol=1e-12)

    def test_lambda_one_gives_monte_carlo_return(self):
        # lambda 1, gamma 1: Return jeder Entscheidung = Ausgang.
        _adv, ret = pm.terminal_trajectory_gae(np.array([0.3, -0.4, 0.9, 0.0]), -1.0, 1.0, 1.0)
        np.testing.assert_allclose(ret, [-1.0, -1.0, -1.0, -1.0], atol=1e-12)

    def test_lambda_zero_is_one_step_td(self):
        adv, _ret = pm.terminal_trajectory_gae(np.array([0.1, 0.6]), 1.0, 1.0, 0.0)
        np.testing.assert_allclose(adv, [0.6 - 0.1, 1.0 - 0.6], atol=1e-12)

    def test_gamma_discount(self):
        # gamma 0.5, lambda 1, eine Entscheidung vor dem Ende: delta0 = 0 + 0.5*V1 - V0.
        adv, _ret = pm.compute_gae(np.array([0.0, 1.0]), np.array([0.2, 0.4]), 0.0, 0.5, 1.0)
        # A1 = 1 - 0.4 = 0.6; A0 = (0.5*0.4 - 0.2) + 0.5*0.6 = 0.3
        np.testing.assert_allclose(adv, [0.3, 0.6], atol=1e-12)

    def test_cut_stops_trace_before_excursion(self):
        # Ausflug an Entscheidung 1: Entscheidung 0 stuetzt sich auf V1, nicht auf den Ausgang -5.
        rew, val = np.array([0.0, 0.0, -5.0]), np.array([0.1, 0.4, 0.2])
        cut = np.array([False, True, False])
        adv, ret = pm.compute_gae(rew, val, 0.0, 1.0, 1.0, cut)
        np.testing.assert_allclose(ret, [0.4, -5.0, -5.0], atol=1e-12)
        adv_full, _ = pm.compute_gae(rew, val, 0.0, 1.0, 1.0)
        np.testing.assert_allclose(adv[1:], adv_full[1:], atol=1e-12)
        # Ausflug an Entscheidung 0 schneidet nichts (es gibt kein Davor).
        adv0, _ = pm.compute_gae(rew, val, 0.0, 1.0, 1.0, np.array([True, False, False]))
        np.testing.assert_allclose(adv0, adv_full, atol=1e-12)


class MaskedDistributionTest(unittest.TestCase):
    def test_uniform_over_legal_ids(self):
        logits = torch.zeros(1, 5)
        mask = torch.tensor([[True, False, True, True, False]])
        logp = pm.masked_log_probs(logits, mask)
        p = logp.exp()[0]
        np.testing.assert_allclose(p.numpy(), [1 / 3, 0, 1 / 3, 1 / 3, 0], atol=1e-6)
        self.assertAlmostEqual(pm.masked_entropy(logp, mask).item(), math.log(3), places=5)

    def test_kl_zero_for_identical_and_known_value(self):
        mask = torch.tensor([[True, True, False]])
        a = pm.masked_log_probs(torch.tensor([[0.0, 0.0, 5.0]]), mask)   # 0.5 / 0.5
        b = pm.masked_log_probs(torch.tensor([[math.log(3.0), 0.0, 0.0]]), mask)  # 0.75 / 0.25
        self.assertAlmostEqual(pm.masked_kl(a, a, mask).item(), 0.0, places=6)
        # KL(a||b) = 0.5 ln(0.5/0.75) + 0.5 ln(0.5/0.25)
        expected = 0.5 * math.log(0.5 / 0.75) + 0.5 * math.log(2.0)
        self.assertAlmostEqual(pm.masked_kl(a, b, mask).item(), expected, places=5)
        self.assertAlmostEqual(pm.anchor_kl(b, a, mask, "ref_to_policy").item(), expected, places=5)
        self.assertAlmostEqual(pm.anchor_kl(a, b, mask, "policy_to_ref").item(), expected, places=5)

    def test_temperature(self):
        mask = torch.tensor([[True, True]])
        logp = pm.masked_log_probs(torch.tensor([[2.0, 0.0]]), mask, temperature=2.0)
        # Logits/2 = [1, 0] -> p0 = e / (e + 1)
        self.assertAlmostEqual(logp.exp()[0, 0].item(), math.e / (math.e + 1), places=5)

    def test_temperature_per_row(self):
        # Je Zeile eigene Temperatur (Phase): Zeile 0 wie oben mit T 2, Zeile 1 mit T 1.
        mask = torch.tensor([[True, True], [True, True]])
        logits = torch.tensor([[2.0, 0.0], [2.0, 0.0]])
        logp = pm.masked_log_probs(logits, mask, temperature=torch.tensor([2.0, 1.0]))
        self.assertAlmostEqual(logp.exp()[0, 0].item(), math.e / (math.e + 1), places=5)
        self.assertAlmostEqual(logp.exp()[1, 0].item(), math.e ** 2 / (math.e ** 2 + 1), places=5)


class PolicyLossTest(unittest.TestCase):
    def test_ratio_one_gives_minus_mean_advantage(self):
        lp = torch.log(torch.tensor([0.2, 0.5]))
        adv = torch.tensor([1.0, -2.0])
        loss, diag = pm.clipped_policy_loss(lp, lp, adv, 0.2)
        self.assertAlmostEqual(loss.item(), 0.5, places=6)  # -(1 - 2)/2
        self.assertEqual(diag["clipfrac"], 0.0)
        self.assertAlmostEqual(diag["approx_kl"], 0.0, places=7)

    def test_clipping_positive_advantage(self):
        # Verhaeltnis 2, Vorteil +1: min(2*1, 1.2*1) = 1.2 -> Verlust -1.2
        loss, diag = pm.clipped_policy_loss(torch.log(torch.tensor([0.4])), torch.log(torch.tensor([0.2])),
                                            torch.tensor([1.0]), 0.2)
        self.assertAlmostEqual(loss.item(), -1.2, places=5)
        self.assertEqual(diag["clipfrac"], 1.0)


class ValueLossTest(unittest.TestCase):
    def test_wdl_soft_cross_entropy(self):
        # Logits [0, 0] -> p = 0.5/0.5; Return 0 -> Ziel 0.5/0.5 -> Verlust ln 2
        loss = pm.wdl_value_loss(torch.zeros(1, 2), torch.tensor([0.0]))
        self.assertAlmostEqual(loss.item(), math.log(2.0), places=6)
        # Return +1 -> Ziel (0, 1); Logits [0, ln 3] -> p_sieg 0.75 -> Verlust -ln 0.75
        loss = pm.wdl_value_loss(torch.tensor([[0.0, math.log(3.0)]]), torch.tensor([1.0]))
        self.assertAlmostEqual(loss.item(), -math.log(0.75), places=5)


class KlScheduleTest(unittest.TestCase):
    def test_linear(self):
        self.assertAlmostEqual(pm.kl_weight(0, "linear", 0.1, 0.0, 50, 0), 0.1)
        self.assertAlmostEqual(pm.kl_weight(25, "linear", 0.1, 0.0, 50, 0), 0.05)
        self.assertAlmostEqual(pm.kl_weight(80, "linear", 0.1, 0.0, 50, 0), 0.0)

    def test_exponential(self):
        self.assertAlmostEqual(pm.kl_weight(20, "exponential", 0.2, 0.0, 0, 20.0), 0.1)
        self.assertAlmostEqual(pm.kl_weight(40, "exponential", 0.2, 0.04, 0, 20.0), 0.04 + 0.16 * 0.25)

    def test_constant_and_unknown(self):
        self.assertEqual(pm.kl_weight(999, "constant", 0.3, 0.0, 1, 1.0), 0.3)
        with self.assertRaises(ValueError):
            pm.kl_weight(0, "cosine", 0.1, 0.0, 1, 1.0)


if __name__ == "__main__":
    unittest.main()
