# -*- coding: utf-8 -*-
"""Auswertung von `tools/probes/early_round_extension_probe.py`, ohne Engine."""
import math
import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "probes"))
import early_round_extension_probe as probe  # noqa: E402


def candidate(name, g, prior, q, visits, eliminated=False):
    sigma = (50 + 100) * q
    return {"description": name, "q": q, "visits": visits, "sigma_q": sigma,
            "score": g + math.log(prior) + sigma, "eliminated": eliminated}


def trace():
    drawn = [("a", 0.3, 0.5), ("b", -0.2, 0.3), ("c", 0.0, 0.2)]
    return {"top_m_selection": [{"description": n, "gumbel_g": g, "ln_prior": math.log(p), "selected_top_m": n != "c"} for n, g, p in drawn],
            "phases": [{"candidates": [candidate("a", 0.3, 0.5, 0.60, 100), candidate("b", -0.2, 0.3, 0.58, 100)]}]}


class EarlyRoundExtension(unittest.TestCase):
    def test_leads_compare_the_pick_with_the_other_finalist(self):
        t = trace()
        chosen = {"value": dict(t["phases"][0]["candidates"][0], ln_prior=math.log(0.5))}
        lead = probe.leads(t, chosen)
        self.assertAlmostEqual(lead["q_lead"], 0.02)
        self.assertAlmostEqual(lead["score_lead"], math.log(0.5 / 0.3) + 150 * 0.02)

    def test_target_sums_to_one_and_unvisited_move_gets_the_mean_value(self):
        target = probe.policy_target(trace())
        self.assertAlmostEqual(sum(target.values()), 1.0)
        mean = (0.5 * 0.60 + 0.3 * 0.58) / 0.8
        a, c = (next(v for k, v in target.items() if k.startswith(n + "|")) for n in "ac")
        self.assertAlmostEqual(math.log(a / c), math.log(0.5 / 0.2) + 150 * (0.60 - mean))

    def test_stop_report_counts_loss_only_where_the_search_would_stop(self):
        pair = {"same": 0.0, "tv": 0.1, "score_lead": 0.0}
        rows = [{"game": str(i), "sims": 100, "pairs": [dict(pair, q_lead=lead, gain=gain)]} for i, (lead, gain) in enumerate([(0.1, 0.02), (0.0, 0.5)])]
        r = probe.stop_report(rows, "q_lead", 0.05, 1)
        self.assertAlmostEqual(r["stop_share"], 0.5)
        self.assertAlmostEqual(r["loss_per_decision"]["mean"], 0.01)
        self.assertAlmostEqual(r["saved_if_continued"], 0.375)
        self.assertAlmostEqual(r["saved_if_restarted"], 0.25)


if __name__ == "__main__":
    unittest.main()
