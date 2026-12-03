# -*- coding: utf-8 -*-
"""Tests fuer die reine Logik von tools/probes/target_audit.py (synthetische Policy-Vektoren und
Records; kein Wheel, kein Lader, keine Korpusdatei).

Stil unittest (pre-commit-Hook laeuft `unittest discover`).
"""
import math
import os
import sys
import unittest

_ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
sys.path.insert(0, os.path.join(_ROOT, "tools", "probes"))

import target_audit as ta  # noqa: E402


def _ids(action):
    return int(action["id"])


def _step(phase="drafting", **extra):
    rec = {"state": {"phase": phase, "round": 2, "current_player": 0}, "player": 0,
           "policy": [{"action": {"id": 3, "type": "stone"}, "prob": 1.0}]}
    rec.update(extra)
    return rec


class PolicyTargetTests(unittest.TestCase):
    def test_sum_and_sharpen(self):
        t, raw = ta.policy_target([{"action": {"id": 1}, "prob": 0.75}, {"action": {"id": 2}, "prob": 0.25}],
                                  _ids, 5, 2.0)
        self.assertAlmostEqual(raw, 1.0)
        self.assertAlmostEqual(float(t.sum()), 1.0, places=6)
        # p^2 normiert: 0,5625 / 0,625 = 0,9; 0,0625 / 0,625 = 0,1
        self.assertAlmostEqual(float(t[1]), 0.9, places=6)
        self.assertAlmostEqual(float(t[2]), 0.1, places=6)

    def test_raw_sum_reported_unnormalized(self):
        t, raw = ta.policy_target([{"action": {"id": 0}, "prob": 0.5}, {"action": {"id": 0}, "prob": 0.2}],
                                  _ids, 3, 1.0)
        self.assertAlmostEqual(raw, 0.7)
        self.assertAlmostEqual(float(t[0]), 1.0, places=6)   # gleiche ID addiert, dann normiert

    def test_zero_mass_stays_zero(self):
        t, raw = ta.policy_target([{"action": {"id": 0}, "prob": 0.0}], _ids, 3, 2.0)
        self.assertEqual(float(t.sum()), 0.0)
        self.assertEqual(raw, 0.0)

    def test_entropy(self):
        self.assertAlmostEqual(ta.entropy_nats([0.5, 0.5, 0.0]), math.log(2), places=9)
        self.assertEqual(ta.entropy_nats([1.0, 0.0]), 0.0)

    def test_illegal_mass(self):
        self.assertAlmostEqual(ta.illegal_mass([0.2, 0.3, 0.5], {0, 2}), 0.3)
        self.assertEqual(ta.illegal_mass([0.2, 0.0, 0.8], {0, 2}), 0.0)


class LoaderReplicaTests(unittest.TestCase):
    def test_wdl_outcome(self):
        self.assertEqual(ta.loader_wdl_outcome({"player": 1, "scores": [3, 5], "winner": 1}), 1.0)
        self.assertEqual(ta.loader_wdl_outcome({"player": 0, "scores": [3, 5], "winner": 1}), 0.0)
        self.assertEqual(ta.loader_wdl_outcome({"player": 0, "scores": [3, 5], "winner": 1, "completed": False}), -1.0)
        self.assertEqual(ta.loader_wdl_outcome({"player": 0}), -1.0)

    def test_policy_weight_ptv_and_ignore(self):
        s = _step(policy_target_valid=False)
        self.assertEqual(ta.loader_policy_weight(s, ignore_ptv=False), 0.0)
        self.assertEqual(ta.loader_policy_weight(s, ignore_ptv=True), 1.0)

    def test_policy_weight_masks_without_ignore_exception(self):
        for field in ("return_order_randomized", "fallback_random_action", "policy_from_revealed_fronts"):
            self.assertEqual(ta.loader_policy_weight(_step(**{field: True}), ignore_ptv=True), 0.0, field)

    def test_policy_weight_tiling_and_start(self):
        self.assertEqual(ta.loader_policy_weight(_step(phase="tiling"), ignore_ptv=True), 0.0)
        start = _step(policy=[{"action": {"id": 1, "is_start": True}, "prob": 1.0}])
        self.assertEqual(ta.loader_policy_weight(start, ignore_ptv=True), 0.0)
        start["start_by_search"] = True
        self.assertEqual(ta.loader_policy_weight(start, ignore_ptv=True), 1.0)
        start["policy_target_valid"] = False
        self.assertEqual(ta.loader_policy_weight(start, ignore_ptv=True), 0.0)

    def test_policy_weight_asym_and_carrier(self):
        self.assertEqual(ta.loader_policy_weight(_step(), True, asym_masked=lambda s: True), 0.0)
        self.assertEqual(ta.loader_policy_weight(_step(), True, file_policy_carrier=False), 0.0)


class EngineRuleTests(unittest.TestCase):
    def test_winner_and_m_star(self):
        self.assertEqual(ta.engine_winner([10, 8], 1), 0)
        self.assertEqual(ta.engine_winner([7, 8], 0), 1)
        self.assertEqual(ta.engine_winner([8, 8], 1), 1)
        self.assertEqual(ta.expected_m_star([8, 8], 1, 1), 1.0)
        self.assertEqual(ta.expected_m_star([8, 8], 1, 0), -1.0)
        self.assertEqual(ta.expected_m_star([10, 8], 0, 1), -2.0)

    def test_settled_score_clamps_once(self):
        self.assertEqual(ta.settled_score(10, -6), 4)
        self.assertEqual(ta.settled_score(3, -6), 0)


class SamplingAndRecipeTests(unittest.TestCase):
    def test_group_games_detects_scatter(self):
        recs = [{"game_id": 1}, {"game_id": 1}, {"game_id": 2}, {"game_id": 1}]
        games, order, broken = ta.group_games(recs)
        self.assertEqual(order, [1, 2])
        self.assertEqual(len(games[1]), 3)
        self.assertEqual(broken, {1})

    def test_sample_games_is_seeded_and_capped(self):
        data = {f"f{i}": [{"game_id": g} for g in range(5) for _ in range(3)] for i in range(10)}
        a = ta.sample_games(sorted(data), 7, 2, 11, lambda b: data[b])
        b = ta.sample_games(sorted(data), 7, 2, 11, lambda b: data[b])
        self.assertEqual([(x[0], x[1]) for x in a], [(x[0], x[1]) for x in b])
        self.assertEqual(len(a), 7)
        per_file = {}
        for f, *_ in a:
            per_file[f] = per_file.get(f, 0) + 1
        self.assertTrue(all(v <= 2 for v in per_file.values()))

    def test_match_recipe_class_longest_prefix(self):
        rc = {"v34-b01-value-deviate": {"value_only": True}, "v34-b01": {"value_only": False}}
        v, info = ta.match_recipe_class("v34-b01-value-deviate-s400-k12", rc)
        self.assertEqual(v, "v34-b01-value-deviate")
        self.assertTrue(info["value_only"])
        self.assertEqual(ta.match_recipe_class("v35-b16-policy", rc), (None, None))

    def test_class_of_and_file_list(self):
        self.assertEqual(ta.class_of("selfplay_g1-b58-value-deviate_20261202_2210_g10.pkl"), "g1-b58-value-deviate")
        self.assertEqual(ta.class_of("other.pkl"), "unknown")

    def test_node_kind(self):
        self.assertEqual(ta.node_kind_of(_step(phase="tiling")), "tiling")
        self.assertEqual(ta.node_kind_of(_step(search_sims={"node_kind": "main", "budget": 565})), "main")
        self.assertEqual(ta.node_kind_of(_step()), "drafting_ohne_suche")

    def test_deviations_cap_keeps_count(self):
        d = ta.Deviations(cap=2)
        for i in range(5):
            d.add("Z3.x", "f", "datei", 1, i, 0, 1)
        self.assertEqual(len(d.items), 2)
        self.assertEqual(d.counts["Z3.x"], 5)
        self.assertEqual(d.capped(), {"Z3.x": 3})


if __name__ == "__main__":
    unittest.main()
