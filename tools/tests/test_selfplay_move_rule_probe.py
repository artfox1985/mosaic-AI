# -*- coding: utf-8 -*-
"""Regeln und Auswertung der Sonde Zugwahl (`tools/probes/selfplay_move_rule_probe.py`), ohne Engine."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "probes"))

import selfplay_move_rule_probe as probe  # noqa: E402


def candidate(name, ln_prior, noise, q, sigma_q, eliminated=False):
    return ({"description": name, "ln_prior": ln_prior, "gumbel_g": noise, "selected_top_m": True},
            {"description": name, "q": q, "sigma_q": sigma_q, "score": noise + ln_prior + sigma_q, "visits": 9,
             "eliminated": eliminated})


def trace(*candidates):
    return {"top_m_selection": [c[0] for c in candidates], "phases": [{"candidates": [c[1] for c in candidates]}]}


class SelfplayMoveRuleTest(unittest.TestCase):
    def test_three_rules_can_disagree(self):
        both = trace(candidate("a", -1.0, 0.0, 0.50, 73.0), candidate("b", -3.0, 0.0, 0.51, 74.5))
        picked = {rule: c["description"] for rule, c in probe.choices(both).items()}
        self.assertEqual(picked, {"value": "b", "arena": "a", "original": "a"})
        noisy = trace(candidate("a", -1.0, 0.0, 0.50, 73.0), candidate("b", -3.0, 2.0, 0.51, 74.5))
        self.assertEqual(probe.choices(noisy)["original"]["description"], "b")

    def test_eliminated_candidates_and_equal_names(self):
        a, b = candidate("a", -1.0, 0.0, 0.5, 73.0), candidate("b", -2.0, 0.0, 0.4, 58.0)
        lost = candidate("c", 0.0, 9.0, 0.9, 131.0, eliminated=True)
        self.assertEqual(probe.choices(trace(a, b, lost))["value"]["description"], "a")
        twin = candidate("a", -4.0, 0.0, 0.6, 88.0)  # gleicher Name, andere Mondreihenfolge
        picked = probe.choices(trace(a, twin))
        self.assertEqual((picked["value"]["ln_prior"], picked["value"]["name"]), (-4.0, "a|-4.0000"))
        self.assertIsNone(probe.choices(None))

    def test_row_counts_agreement_as_zero_gain(self):
        def pick(value, arena, original):
            return {r: {"name": n, "q": 0.6} for r, n in (("value", value), ("arena", arena), ("original", original))}
        row = probe.position_row("g", 1, [pick("a", "a", "b"), pick("a", "a", "a")], [{"a": 0.5, "b": 0.54}, {}])
        self.assertEqual((row["differs_arena"], row["differs_original"]), (0.0, 0.5))
        self.assertAlmostEqual(row["gain_original"], 0.02)
        self.assertAlmostEqual(row["optimism_value"], 0.1)
        self.assertEqual((row["varies_value"], row["varies_original"]), (0.0, 1.0))
        out = probe.summarize([row, dict(row, game="h")], seed=1)
        self.assertAlmostEqual(out["all"]["varies_minus_value_original"]["mean"], 1.0)

    def test_sims_follow_the_generation(self):
        spec = {"node_kind_net_sims": {"main": 565, "rotation": 64}, "r5_net_sims": 400}
        self.assertEqual([probe.generation_sims(spec, r, k) for r, k in ((1, "main"), (4, "rotation"), (5, "rotation"))],
                         [565, 64, 400])


if __name__ == "__main__":
    unittest.main()
