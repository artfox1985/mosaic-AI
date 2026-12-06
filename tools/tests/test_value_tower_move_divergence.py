# -*- coding: utf-8 -*-
"""Tests fuer tools/probes/value_tower_move_divergence.py ohne Engine.

Geprueft: Stichproben-Regel (Ausschluesse, gleich viele je Runde, Deckel je Partie und Runde,
Determinismus), Seed-Ableitung, Zugvergleich (moon_order), Anteil und Mittel mit Partie-Block-SE,
Nachbildung der Sims je Knotenart. Stil unittest (pre-commit-Hook laeuft `unittest discover`).
"""
import math
import os
import sys
import unittest

_ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
sys.path.insert(0, os.path.join(_ROOT, "tools", "probes"))

import value_tower_move_divergence as vt  # noqa: E402


def _rec(phase="drafting", rnd=2, types=("stone", "stone"), gid="g1"):
    return {"state": {"phase": phase, "round": rnd}, "game_id": gid,
            "valid_actions": [{"type": t} for t in types]}


def _cands(n_games=30, per_game_round=3):
    out = []
    for g in range(n_games):
        for r in vt.ROUNDS:
            for j in range(per_game_round):
                out.append({"file": f"f{g % 4}.pkl", "idx": g * 100 + r * 10 + j,
                            "game_id": f"game{g}", "round": r})
    return out


class TestCandidate(unittest.TestCase):
    def test_rules(self):
        self.assertTrue(vt.is_candidate(_rec())[0])
        self.assertEqual(vt.is_candidate(_rec(phase="tiling"))[1], "keine_drafting_phase")
        self.assertEqual(vt.is_candidate(_rec(types=("stone",)))[1], "hoechstens_eine_legale_aktion")
        self.assertEqual(vt.is_candidate(_rec(types=("choose_dome_rotation",) * 4))[1], "rotationsstufe")
        self.assertEqual(vt.is_candidate(_rec(gid=""))[1], "ohne_game_id")
        self.assertTrue(vt.is_candidate(_rec(types=("choose_moon_top",) * 3))[0])


class TestSample(unittest.TestCase):
    def test_equal_per_round_and_cap(self):
        s = vt.draw_sample(_cands(), per_round=20, max_per_game_round=1, sample_seed=7)
        self.assertEqual(len(s), 100)
        for r in vt.ROUNDS:
            sub = [c for c in s if c["round"] == r]
            self.assertEqual(len(sub), 20)
            self.assertEqual(len({c["game_id"] for c in sub}), 20)  # Deckel 1 je Partie und Runde

    def test_cap_two(self):
        s = vt.draw_sample(_cands(), per_round=20, max_per_game_round=2, sample_seed=7)
        for r in vt.ROUNDS:
            sub = [c for c in s if c["round"] == r]
            counts = {}
            for c in sub:
                counts[c["game_id"]] = counts.get(c["game_id"], 0) + 1
            self.assertLessEqual(max(counts.values()), 2)

    def test_deterministic_and_seed_sensitive(self):
        a = vt.draw_sample(_cands(), 10, 1, 3)
        b = vt.draw_sample(list(reversed(_cands())), 10, 1, 3)
        c = vt.draw_sample(_cands(), 10, 1, 4)
        key = lambda xs: [(x["file"], x["idx"]) for x in xs]  # noqa: E731
        self.assertEqual(key(a), key(b))  # Eingabereihenfolge egal
        self.assertNotEqual(key(a), key(c))

    def test_insufficient(self):
        with self.assertRaises(ValueError):
            vt.draw_sample(_cands(n_games=5), per_round=10, max_per_game_round=1, sample_seed=1)


class TestSeedsAndActions(unittest.TestCase):
    def test_derive_seed(self):
        s1 = vt.derive_seed(1, "f#3", "search1")
        self.assertEqual(s1, vt.derive_seed(1, "f#3", "search1"))
        self.assertNotEqual(s1, vt.derive_seed(1, "f#3", "search2"))
        self.assertTrue(0 <= s1 < 2 ** 64)

    def test_compare(self):
        a = {"type": "stone", "color": "blau", "row": 2, "moon_order": ["gelb", "rot"]}
        b = dict(a, moon_order=["rot", "gelb"])
        c = dict(a, row=3)
        self.assertEqual(vt.compare_actions(a, dict(a)), {"differ": False, "moon_order_only": False})
        self.assertEqual(vt.compare_actions(a, b), {"differ": True, "moon_order_only": True})
        self.assertEqual(vt.compare_actions(a, c), {"differ": True, "moon_order_only": False})


class TestBlockStats(unittest.TestCase):
    def test_fraction_independent_blocks(self):
        flags = [True, False, False, True]
        blocks = ["a", "b", "c", "d"]
        r = vt.block_fraction(flags, blocks)
        self.assertEqual((r["n"], r["k"], r["n_bloecke"]), (4, 2, 4))
        self.assertAlmostEqual(r["anteil"], 0.5)
        # Ein Element je Block: SE = sqrt(G/(G-1) * sum (k - p)^2) / N = sqrt(4/3 * 1) / 4
        self.assertAlmostEqual(r["se"], math.sqrt(4 / 3) / 4)

    def test_fraction_clustered(self):
        # zwei Bloecke, je zwei gleiche Werte: Cluster-SE groesser als naive
        r = vt.block_fraction([True, True, False, False], ["a", "a", "b", "b"])
        self.assertAlmostEqual(r["anteil"], 0.5)
        self.assertAlmostEqual(r["se"], math.sqrt(2 * (1 + 1)) / 4)

    def test_mean(self):
        r = vt.block_mean([0.1, 0.3, None], ["a", "b", "c"])
        self.assertEqual(r["n"], 2)
        self.assertAlmostEqual(r["mittel"], 0.2)
        self.assertEqual(vt.block_fraction([], [])["anteil"], None)


class TestSimsFor(unittest.TestCase):
    SPEC = {"node_kind_net_sims": {"main": 565, "rotation": 64, "moon_order": 96,
                                   "stack_sub": 200, "slot_only": 400},
            "r5_net_sims": 400, "r5_net_solver": 0}

    def test_kinds(self):
        self.assertEqual(vt.sims_for({"round": 2, "node_kind": "main"}, self.SPEC, 400), 565)
        self.assertEqual(vt.sims_for({"round": 4, "node_kind": "moon_order"}, self.SPEC, 400), 96)
        self.assertEqual(vt.sims_for({"round": 5, "node_kind": "main"}, self.SPEC, 300), 400)
        self.assertEqual(vt.sims_for({"round": 1, "node_kind": "main"}, {}, 300), 300)
        self.assertEqual(vt.sims_for({"round": 5, "node_kind": "main"},
                                     dict(self.SPEC, r5_net_solver=1), 300), 300)


class TestSummarize(unittest.TestCase):
    def test_cells(self):
        rows = []
        for i in range(10):
            rnd = 1 + i % 5
            rows.append({"round": rnd, "game_id": f"g{i}",
                         "decision": {"ab": {"differ": i < 4, "moon_order_only": i == 0},
                                      "aa": {"differ": i == 9, "moon_order_only": False}},
                         "batch": {"rv_a": 0.5, "rv_b": 0.6, "rv_a2": 0.5, "ab_differ": True, "aa_differ": False}})
        s = vt.summarize(rows)
        self.assertEqual(s["gesamt"]["n_stellungen"], 10)
        self.assertAlmostEqual(s["gesamt"]["k8a_a_gegen_b"]["anteil"], 0.4)
        self.assertEqual(s["gesamt"]["k8a_a_gegen_b_nur_mondreihenfolge"], 1)
        self.assertAlmostEqual(s["gesamt"]["rauschboden_a_gegen_a"]["anteil"], 0.1)
        self.assertAlmostEqual(s["R1"]["root_value_abs_diff_a_gegen_b"]["mittel"], 0.1)
        self.assertEqual(s["R1"]["n_stellungen"], 2)


if __name__ == "__main__":
    unittest.main()
