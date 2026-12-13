# -*- coding: utf-8 -*-
"""Tests der Metrik-Funktionen der Sonde Zielqualitaet (PREREG_entity_g3_experiment_plan.md par.12a).
Aufruf: python tools/tests/test_single_pass_target_quality_probe.py"""
import math
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "probes"))
import single_pass_target_quality_probe as p  # noqa: E402


class MetricTests(unittest.TestCase):
    def test_spearman_known_values(self):
        self.assertAlmostEqual(p.spearman([1, 2, 3, 4], [10, 20, 30, 40]), 1.0)
        self.assertAlmostEqual(p.spearman([1, 2, 3, 4], [4, 3, 2, 1]), -1.0)
        # Bindungen: mittlere Raenge, Handrechnung: a=[1,2,2,3], b=[1,2,3,4] -> Raenge a [1,2.5,2.5,4]
        self.assertAlmostEqual(p.spearman([1, 2, 2, 3], [1, 2, 3, 4]), 0.9486832980505138, places=9)
        self.assertTrue(math.isnan(p.spearman([1, 1, 1], [1, 2, 3])))
        self.assertTrue(math.isnan(p.spearman([1], [2])))

    def test_kl_zero_for_equal_and_positive_otherwise(self):
        ref = {"a": 50, "b": 30, "c": 20}
        self.assertAlmostEqual(p.kl_ref_arm(ref, dict(ref), alpha=0.0), 0.0)
        self.assertGreater(p.kl_ref_arm(ref, {"a": 10, "b": 10, "c": 80}), 0.0)

    def test_kl_hand_value_and_smoothing(self):
        # ref (0.5, 0.5), arm (1, 0) ohne Glaettung waere unendlich; mit alpha=0.5, k=2:
        # q = ((1+0.5)/(1+1), (0+0.5)/(1+1)) = (0.75, 0.25)
        want = 0.5 * math.log(0.5 / 0.75) + 0.5 * math.log(0.5 / 0.25)
        self.assertAlmostEqual(p.kl_ref_arm({"a": 5, "b": 5}, {"a": 1}, alpha=0.5), want, places=12)

    def test_kl_union_of_keys(self):
        # Arm besucht eine Aktion, die die Referenz nie besucht: p_ref = 0 -> Term entfaellt, kein Fehler
        v = p.kl_ref_arm({"a": 10}, {"a": 5, "z": 5})
        self.assertTrue(math.isfinite(v))

    def test_sibling_spearman_threshold_rules(self):
        ref = {"a": (10, 0.9), "b": (9, 0.5), "c": (8, 0.1), "d": (2, 0.7)}
        arm = {"a": (12, 0.8), "b": (8, 0.4), "c": (9, 0.2), "d": (50, 0.0)}
        # d scheitert an den 8 Besuchen der Referenz; a,b,c gleichgeordnet
        self.assertAlmostEqual(p.sibling_spearman(ref, arm), 1.0)
        # nur zwei qualifizierte Kinder -> NaN
        self.assertTrue(math.isnan(p.sibling_spearman({"a": (10, 1), "b": (10, 0)}, {"a": (10, 1), "b": (10, 0)})))
        # Besuche 7 zaehlen nicht
        arm2 = dict(arm)
        arm2["c"] = (7, 0.2)
        self.assertTrue(math.isnan(p.sibling_spearman(ref, arm2)))

    def test_outcome_and_brier(self):
        self.assertEqual(p.outcome_for_mover(1, 1), 1.0)
        self.assertEqual(p.outcome_for_mover(0, 1), 0.0)
        self.assertEqual(p.outcome_for_mover(None, 0), 0.5)
        self.assertAlmostEqual(p.brier(0.7, 1.0), 0.09)

    def test_bootstrap_mean_games_and_nan(self):
        vals = [1.0, 0.0, float("nan"), 1.0]
        games = ["g1", "g1", "g2", "g3"]
        r = p.bootstrap_mean(vals, games, n_boot=200)
        self.assertEqual((r["n_valid"], r["n_total"], r["n_games"]), (3, 4, 2))
        self.assertAlmostEqual(r["mean"], 2.0 / 3.0)
        self.assertLessEqual(r["lo"], r["mean"] + 1e-9)
        self.assertGreaterEqual(r["hi"], r["mean"] - 1e-9)
        # deterministisch bei gleichem Seed
        self.assertEqual(r, p.bootstrap_mean(vals, games, n_boot=200))
        # konstante Werte: KI ist ein Punkt
        c = p.bootstrap_mean([0.5] * 6, ["a", "a", "b", "b", "c", "c"], n_boot=100)
        self.assertEqual((c["lo"], c["hi"]), (0.5, 0.5))

    def test_position_metrics_pairing(self):
        mk = lambda ch, kids, wp, q: {"chosen": ch, "kids": kids, "root_win_p": wp, "root_q": q}  # noqa: E731
        ref = mk("a", {"a": (30, 0.6), "b": (20, 0.5), "c": (10, 0.4)}, 0.55, 0.50)
        arm = mk("b", {"a": (10, 0.6), "b": (30, 0.5), "c": (9, 0.4)}, 0.60, 0.45)
        m = p.position_metrics(arm, ref)
        self.assertEqual(m["top1"], 0.0)
        self.assertAlmostEqual(m["offset_win_p"], 0.05)
        self.assertAlmostEqual(m["offset_q"], -0.05)
        self.assertAlmostEqual(m["spearman"], 1.0)
        self.assertGreater(m["kl"], 0.0)

    def test_evaluate_runs_on_tiny_input(self):
        def dig(ch, wp):
            return {"chosen": ch, "kids": {"a": (20, 0.6), "b": (10, 0.5), "c": (9, 0.4)}, "root_win_p": wp,
                    "root_q": wp}
        rows = []
        for i in range(6):
            rows.append({"net_seed": 1, "game_id": f"g{i // 2}", "round": 1 + i % 5, "mover": 0, "winner": 0,
                         "arms": {"E400": dig("a", 0.6), "Z400": dig("a", 0.5), "RE": dig("a", 0.55),
                                  "RZ": dig("b", 0.55)}})
        ev = p.evaluate(rows, n_boot=50)
        self.assertEqual(ev["n_positions"], 6)
        self.assertEqual(ev["alle"]["pairs"]["E400_vs_RE"]["top1"]["mean"], 1.0)
        self.assertEqual(ev["alle"]["pairs"]["E400_vs_RZ"]["top1"]["mean"], 0.0)
        self.assertAlmostEqual(ev["alle"]["pairs"]["E400_vs_RE"]["offset_win_p"]["mean"], 0.05)


if __name__ == "__main__":
    unittest.main()
