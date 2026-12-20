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
    CASES = [
        # (Name, Eintraege, n_actions, sharpen, erwartete Rohsumme, erwartete Summe, {Index: Wert})
        # p^2 normiert: 0,5625 / 0,625 = 0,9; 0,0625 / 0,625 = 0,1
        ("sum_and_sharpen", [{"action": {"id": 1}, "prob": 0.75}, {"action": {"id": 2}, "prob": 0.25}],
         5, 2.0, 1.0, 1.0, {1: 0.9, 2: 0.1}),
        # gleiche ID addiert, dann normiert; Rohsumme bleibt unnormiert
        ("raw_sum_reported_unnormalized", [{"action": {"id": 0}, "prob": 0.5}, {"action": {"id": 0}, "prob": 0.2}],
         3, 1.0, 0.7, 1.0, {0: 1.0}),
        ("zero_mass_stays_zero", [{"action": {"id": 0}, "prob": 0.0}], 3, 2.0, 0.0, 0.0, {}),
    ]

    def test_policy_target_per_case(self):
        for name, entries, n, sharpen, raw_exp, sum_exp, values in self.CASES:
            with self.subTest(case=name):
                t, raw = ta.policy_target(entries, _ids, n, sharpen)
                self.assertAlmostEqual(raw, raw_exp)
                self.assertAlmostEqual(float(t.sum()), sum_exp, places=6)
                for idx, val in values.items():
                    self.assertAlmostEqual(float(t[idx]), val, places=6)

    def test_mass_metrics_per_case(self):
        cases = [
            ("entropy_two_equal", ta.entropy_nats([0.5, 0.5, 0.0]), math.log(2)),
            ("entropy_point_mass", ta.entropy_nats([1.0, 0.0]), 0.0),
            ("illegal_mass_some", ta.illegal_mass([0.2, 0.3, 0.5], {0, 2}), 0.3),
            ("illegal_mass_none", ta.illegal_mass([0.2, 0.0, 0.8], {0, 2}), 0.0),
        ]
        for name, got, expected in cases:
            with self.subTest(case=name):
                self.assertAlmostEqual(got, expected, places=9)


class LoaderReplicaTests(unittest.TestCase):
    def test_wdl_outcome_per_case(self):
        cases = [
            ("winner_is_player", {"player": 1, "scores": [3, 5], "winner": 1}, 1.0),
            ("winner_is_other", {"player": 0, "scores": [3, 5], "winner": 1}, 0.0),
            ("incomplete_game", {"player": 0, "scores": [3, 5], "winner": 1, "completed": False}, -1.0),
            ("no_scores_no_winner", {"player": 0}, -1.0),
        ]
        for name, step, expected in cases:
            with self.subTest(case=name):
                self.assertEqual(ta.loader_wdl_outcome(step), expected)

    def test_policy_weight_per_case(self):
        start = _step(policy=[{"action": {"id": 1, "is_start": True}, "prob": 1.0}])
        start_search = _step(policy=[{"action": {"id": 1, "is_start": True}, "prob": 1.0}],
                             start_by_search=True)
        start_search_invalid = _step(policy=[{"action": {"id": 1, "is_start": True}, "prob": 1.0}],
                                     start_by_search=True, policy_target_valid=False)
        cases = [
            # (Name, Step, ignore_ptv, Zusatzargumente, erwartet)
            ("ptv_false_without_ignore", _step(policy_target_valid=False), False, {}, 0.0),
            ("ptv_false_with_ignore", _step(policy_target_valid=False), True, {}, 1.0),
            ("return_order_randomized_masks", _step(return_order_randomized=True), True, {}, 0.0),
            ("fallback_random_action_masks", _step(fallback_random_action=True), True, {}, 0.0),
            ("policy_from_revealed_fronts_masks", _step(policy_from_revealed_fronts=True), True, {}, 0.0),
            ("tiling_phase", _step(phase="tiling"), True, {}, 0.0),
            ("start_without_search", start, True, {}, 0.0),
            ("start_by_search", start_search, True, {}, 1.0),
            ("start_by_search_but_ptv_false", start_search_invalid, True, {}, 0.0),
            ("asym_masked", _step(), True, {"asym_masked": lambda s: True}, 0.0),
            ("no_file_policy_carrier", _step(), True, {"file_policy_carrier": False}, 0.0),
        ]
        for name, step, ignore, kw, expected in cases:
            with self.subTest(case=name):
                self.assertEqual(ta.loader_policy_weight(step, ignore, **kw), expected)


class EngineRuleTests(unittest.TestCase):
    def test_engine_rules_per_case(self):
        """Gewinner, M* und einmaliges Klemmen (`settled_score`)."""
        cases = [
            ("winner_first_higher", ta.engine_winner([10, 8], 1), 0),
            ("winner_second_higher", ta.engine_winner([7, 8], 0), 1),
            ("winner_tie_goes_to_first_player_next_round", ta.engine_winner([8, 8], 1), 1),
            ("m_star_tie_won", ta.expected_m_star([8, 8], 1, 1), 1.0),
            ("m_star_tie_lost", ta.expected_m_star([8, 8], 1, 0), -1.0),
            ("m_star_lead_seen_from_loser", ta.expected_m_star([10, 8], 0, 1), -2.0),
            ("settled_score_subtracts", ta.settled_score(10, -6), 4),
            ("settled_score_clamps_once", ta.settled_score(3, -6), 0),
        ]
        for name, got, expected in cases:
            with self.subTest(case=name):
                self.assertEqual(got, expected)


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

    def test_classifiers_per_case(self):
        """Reine Zuordnungen: Rezeptklasse (laengstes Praefix), Dateiklasse, Knotenart."""
        rc = {"v34-b01-value-deviate": {"value_only": True}, "v34-b01": {"value_only": False}}
        cases = [
            ("recipe_class_longest_prefix",
             ta.match_recipe_class("v34-b01-value-deviate-s400-k12", rc),
             ("v34-b01-value-deviate", {"value_only": True})),
            ("recipe_class_no_match", ta.match_recipe_class("v35-b16-policy", rc), (None, None)),
            ("class_of_selfplay_file",
             ta.class_of("selfplay_g1-b58-value-deviate_20261202_2210_g10.pkl"), "g1-b58-value-deviate"),
            ("class_of_unknown", ta.class_of("other.pkl"), "unknown"),
            ("node_kind_tiling", ta.node_kind_of(_step(phase="tiling")), "tiling"),
            ("node_kind_from_search_sims",
             ta.node_kind_of(_step(search_sims={"node_kind": "main", "budget": 565})), "main"),
            ("node_kind_drafting_without_search", ta.node_kind_of(_step()), "drafting_ohne_suche"),
        ]
        for name, got, expected in cases:
            with self.subTest(case=name):
                self.assertEqual(got, expected)

    def test_deviations_cap_keeps_count(self):
        d = ta.Deviations(cap=2)
        for i in range(5):
            d.add("Z3.x", "f", "datei", 1, i, 0, 1)
        self.assertEqual(len(d.items), 2)
        self.assertEqual(d.counts["Z3.x"], 5)
        self.assertEqual(d.capped(), {"Z3.x": 3})


if __name__ == "__main__":
    unittest.main()
