# -*- coding: utf-8 -*-
"""Tests fuer tools/probes/search_decision_regret.py (K8c) ohne Engine und ohne Val-Dateien.

Geprueft: Zuordnung der fuenf K8a-Zugtypen auf Tessas Aktionsliste, Regret gegen `root_child_q`,
Erkennung wiederholter Werte, Ausschluss nicht zuordenbarer Stellungen, Zusammenfassung mit
Partie-Block, Kontrast zweier Artefakte, Rangkorrelation und die Pruefregel.
Stil unittest (pre-commit-Hook laeuft `unittest discover`).
"""
import os
import sys
import unittest

_ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
sys.path.insert(0, os.path.join(_ROOT, "tools", "probes"))

import search_decision_regret as sdr  # noqa: E402

FACTORIES = [{"id": 7}, {"id": 3}, {"id": 9}, {"id": 1}]
DISPLAY = [{"id": 11}, {"id": 4}]


def _stone(source, fid, row=2, color="rot"):
    return {"type": "stone", "source": source, "factory_id": fid, "row": row, "color": color, "moon_order": []}


def _fields(q=(0.6, 0.5, 0.4, 0.4)):
    actions = [{"type": "stone", "factory_index": 1, "color": "rot", "row": 2, "moon_order": ["blau"]},
               {"type": "stone", "factory_index": 5, "color": "rot", "row": -1, "moon_order": []},
               {"type": "choose_dome_slot", "display_index": 1, "slot_row": 0, "slot_col": 2},
               {"type": "dome_stack_peek"}]
    return {"policy": [{"action": a, "prob": 0.25} for a in actions], "root_child_q": list(q),
            "factories": FACTORIES, "dome_display": DISPLAY}


class Mapping(unittest.TestCase):
    def test_stone_sources(self):
        f = lambda d: sdr.decision_to_env_action(d, FACTORIES, DISPLAY)["factory_index"]
        self.assertEqual(f(_stone("LARGE_FACTORY_SUN", None)), 4)
        self.assertEqual(f(_stone("SMALL_FACTORY_MOON", None)), 5)
        self.assertEqual(f(_stone("LARGE_FACTORY_MOON", 9)), 2)
        self.assertEqual(f(_stone("SMALL_FACTORY_SUN", 3)), 1)
        self.assertIsNone(sdr.decision_to_env_action(_stone("SMALL_FACTORY_SUN", 99), FACTORIES, DISPLAY))

    def test_dome_chip_stack(self):
        d = sdr.decision_to_env_action({"type": "dome_display", "tile_id": 4, "slot_row": 0, "slot_col": 2}, FACTORIES, DISPLAY)
        self.assertEqual(d, {"type": "choose_dome_slot", "display_index": 1, "slot_row": 0, "slot_col": 2})
        self.assertEqual(sdr.decision_to_env_action({"type": "bonus_chip", "factory_id": 1}, FACTORIES, DISPLAY),
                         {"type": "bonus_chip", "factory_index": 3})
        self.assertEqual(sdr.decision_to_env_action({"type": "dome_stack", "chosen_id": 2}, FACTORIES, DISPLAY),
                         {"type": "dome_stack_peek"})
        self.assertIsNone(sdr.decision_to_env_action({"type": "moon_top", "color": "rot"}, FACTORIES, DISPLAY))


class Scoring(unittest.TestCase):
    def test_regret_ignores_moon_order_and_flags_best(self):
        s = sdr.score_decision(_stone("SMALL_FACTORY_SUN", 3), _fields())
        self.assertAlmostEqual(s["regret"], 0.0)
        self.assertTrue(s["on_best"])
        self.assertFalse(s["on_repeated_value"])

    def test_regret_of_worse_move_and_repeated_value(self):
        s = sdr.score_decision({"type": "dome_stack_peek"}, _fields())
        self.assertAlmostEqual(s["regret"], 0.2)
        self.assertFalse(s["on_best"])
        self.assertTrue(s["on_repeated_value"])

    def test_missing_q_or_unlisted_move_is_none(self):
        self.assertIsNone(sdr.score_decision(_stone("SMALL_FACTORY_SUN", 3), {**_fields(), "root_child_q": None}))
        self.assertIsNone(sdr.score_decision(_stone("SMALL_FACTORY_SUN", 7), _fields()))

    def test_target_class(self):
        self.assertEqual(sdr.target_class(_stone("X", None, row=-1)), "strafleiste")
        self.assertEqual(sdr.target_class(_stone("X", None, row=2)), "reihe_1_3")
        self.assertEqual(sdr.target_class(_stone("X", None, row=3)), "reihe_4_6")
        self.assertEqual(sdr.target_class({"type": "dome_stack"}), "kuppel")
        self.assertEqual(sdr.target_class({"type": "bonus_chip"}), "chip")


def _row(pos, a, b, a2, game=None, rnd=1):
    return {"pos": pos, "round": rnd, "game_id": game or f"g{pos}", "node_kind": "main",
            "regret": {"a": a, "b": b, "a2": a2}, "on_best": {"a": a == 0, "b": b == 0, "a2": a2 == 0},
            "on_repeated_value": {"a": False, "b": False, "a2": False},
            "target": {"a": "reihe_1_3", "b": "strafleiste", "a2": "reihe_1_3"}}


class Aggregation(unittest.TestCase):
    def test_evaluate_excludes_and_counts(self):
        k8a = [{"pos": 0, "round": 1, "game_id": "g0", "node_kind": "main",
                "decision": {"a": _stone("SMALL_FACTORY_SUN", 3), "b": {"type": "dome_stack_peek"},
                             "a2": _stone("SMALL_FACTORY_SUN", 3)}},
               {"pos": 1, "round": 1, "game_id": "g1", "node_kind": "stack_sub",
                "decision": {"a": _stone("SMALL_FACTORY_SUN", 7), "b": {"type": "dome_stack_peek"},
                             "a2": {"type": "dome_stack_peek"}}},
               {"pos": 2, "round": 2, "game_id": "g2", "node_kind": "main",
                "decision": {"a": {"type": "dome_stack_peek"}, "b": {"type": "dome_stack_peek"},
                             "a2": {"type": "dome_stack_peek"}}}]
        positions = {0: _fields(), 1: _fields(), 2: {**_fields(), "root_child_q": []}}
        rows, excluded = sdr.evaluate_artifact(k8a, positions)
        self.assertEqual([r["pos"] for r in rows], [0])
        self.assertAlmostEqual(rows[0]["regret"]["b"] - rows[0]["regret"]["a"], 0.2)
        self.assertEqual(excluded, {"nicht_in_tessas_liste:stack_sub": 1, "ohne_root_child_q": 1})

    def test_summary_difference_control_and_profile(self):
        rows = [_row(0, 0.0, 0.2, 0.0), _row(1, 0.1, 0.1, 0.3), _row(2, 0.0, 0.4, 0.0, rnd=2)]
        s = sdr.summarize_rows(rows)
        self.assertEqual(s["gesamt"]["n_stellungen"], 3)
        self.assertAlmostEqual(s["gesamt"]["d_b_minus_a"]["mittel"], 0.2)
        self.assertAlmostEqual(s["gesamt"]["kontrolle_a2_minus_a"]["mittel"], 0.2 / 3)
        self.assertAlmostEqual(s["gesamt"]["anteil_bester_zug_a"], 2 / 3)
        self.assertEqual(s["gesamt"]["zugziel_b"], {"strafleiste": 1.0})
        self.assertEqual(s["R2"]["n_stellungen"], 1)
        self.assertIsNotNone(s["gesamt"]["d_b_minus_a"]["z"])

    def test_contrast_pairs_by_position(self):
        first = [_row(0, 0.0, 0.3, 0.0), _row(1, 0.0, 0.1, 0.0), _row(5, 0.0, 0.9, 0.0)]
        second = [_row(0, 0.0, 0.1, 0.0), _row(1, 0.0, 0.1, 0.0)]
        c = sdr.contrast(first, second)
        self.assertEqual(c["n"], 2)
        self.assertAlmostEqual(c["mittel"], 0.1)


class Rule(unittest.TestCase):
    def test_spearman_and_permutation(self):
        self.assertAlmostEqual(sdr.spearman([1, 2, 3, 4], [8, 6, 4, 2]), -1.0)
        self.assertAlmostEqual(sdr.spearman([1, 2, 3, 4], [1, 2, 3, 4]), 1.0)
        self.assertIsNone(sdr.spearman([1, 2], [2, 1]))
        p = sdr.permutation_p_negative([1, 2, 3, 4, 5], [5, 4, 3, 2, 1], n_perm=2000, seed=1)
        self.assertLess(p, 0.05)

    def _artifact(self, d, d_z, c_z=0.5):
        return {"gesamt": {"d_b_minus_a": {"mittel": d, "se": abs(d / d_z) if d_z else None, "z": d_z},
                           "kontrolle_a2_minus_a": {"mittel": 0.001, "se": 0.002, "z": c_z}}}

    def test_rule_passes_only_with_all_three_points(self):
        per = {tag: self._artifact(-0.01 if margin > 0 else 0.01, -2.5 if margin > 0 else 2.5)
               for tag, (margin, _z) in sdr.ARENA_REFERENCE.items()}
        good = sdr.check_rule(per, {"mittel": 0.02, "se": 0.005, "z": 4.0}, n_perm=200)
        self.assertTrue(good["k8c_bestanden"])
        self.assertEqual(good["punkt2_richtung"]["n_entschieden"], 7)
        self.assertEqual(good["punkt2_richtung"]["urteil"], "bestanden")
        self.assertLess(good["punkt4_aufloesung"]["alle"]["spearman"], 0)
        self.assertFalse(sdr.check_rule(per, {"mittel": 0.02, "se": 0.02, "z": 1.0}, n_perm=200)["k8c_bestanden"])
        per["t6_s1"] = self._artifact(-0.01, -2.5)
        one_wrong = sdr.check_rule(per, {"mittel": 0.02, "se": 0.005, "z": 4.0}, n_perm=200)
        self.assertEqual(one_wrong["punkt2_richtung"]["urteil"], "offen")
        self.assertFalse(one_wrong["k8c_bestanden"])

    def test_rule_control_allows_one_exceedance(self):
        per = {tag: self._artifact(-0.01 if margin > 0 else 0.01, 2.5) for tag, (margin, _z) in sdr.ARENA_REFERENCE.items()}
        per["w1_s1"]["gesamt"]["kontrolle_a2_minus_a"]["z"] = 2.4
        self.assertTrue(sdr.check_rule(per, None, n_perm=200)["punkt1_kontrolle"]["erfuellt"])
        per["w1_s2"]["gesamt"]["kontrolle_a2_minus_a"]["z"] = -2.4
        self.assertFalse(sdr.check_rule(per, None, n_perm=200)["punkt1_kontrolle"]["erfuellt"])


if __name__ == "__main__":
    unittest.main()
