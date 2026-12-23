# -*- coding: utf-8 -*-
"""Tests fuer tools/probes/world_check_shadow_eval.py (Ast W, W0) ohne Engine.

Geprueft: Lesen der Logzeile `[world_check]` (Format aus net_mcts.rs `format_world_check_line`,
mit Rundenpraefix), Zaehler-Abgleich, nur Schatten-Seiten zaehlen, Kipprate je Knotenart,
Ausschluss der Knotenarten unter 5 Prozent, Schwellenregel (groesstes Delta q mit Kipprate
darunter >= 5 Prozent bei Mindestzahl), abgeleitete Spec. Stil unittest.
"""
import os
import sys
import unittest

_ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
sys.path.insert(0, os.path.join(_ROOT, "tools", "probes"))

import world_check_shadow_eval as we  # noqa: E402

# Wortgleich mit der Erwartung im Rust-Test `world_check_off_and_shadow_keep_the_move...`.
RUST_LINE = ("[world_check] p0 mode=2 n=1 fired=1 flipped=1 xsims=24 r2.main:0.01235:1:1 "
             "| p1 mode=0 n=0 fired=0 flipped=0 xsims=0")


def _e(dq, flipped, kind="main", rnd=1):
    return {"round": rnd, "kind": kind, "delta_q": dq, "fired": True, "flipped": flipped}


class Parsing(unittest.TestCase):
    def test_rust_line_with_round_prefix(self):
        sides = we.parse_line("[R5] " + RUST_LINE)
        self.assertEqual(sides[0]["mode"], 2)
        self.assertEqual(sides[0]["entries"], [_e(0.01235, True, "main", 2)])
        self.assertEqual((sides[1]["mode"], sides[1]["entries"]), (0, []))
        self.assertIsNone(we.parse_line("[R1] [node_sims] p0 base | p1 base"))

    def test_counter_mismatch_is_an_error(self):
        bad = RUST_LINE.replace("flipped=1 xsims=24", "flipped=0 xsims=24")
        with self.assertRaises(ValueError):
            we.parse_line(bad)

    def test_only_shadow_sides_count(self):
        both = RUST_LINE.replace("p1 mode=0 n=0 fired=0 flipped=0 xsims=0",
                                 "p1 mode=1 n=1 fired=0 flipped=0 xsims=0 r3.stack_sub:0.20000:0:0")
        games = [{"log": ["x", both]}, {"log": ["ohne Zeile"]}]
        entries, stats = we.shadow_entries(games)
        self.assertEqual(len(entries), 1)
        self.assertEqual(stats, {"partien": 2, "ohne_zeile": 1, "schatten_seiten": 1, "xsims": 24})


class Rules(unittest.TestCase):
    def test_kinds_below_five_percent_drop_out(self):
        entries = [_e(0.1, i < 2, "main") for i in range(20)] + [_e(0.1, False, "moon_order") for _ in range(30)]
        self.assertEqual(we.kept_kinds(entries), ["main"])

    def test_threshold_largest_x_with_rate_below_at_least_five_percent(self):
        # Delta q 0,001..0,100; gekippt nur bei den 10 kleinsten. Kipprate unter x = 10/(Index).
        entries = [_e((i + 1) / 1000, i < 10) for i in range(100)]
        thr = we.threshold(entries, ["main"], 0.05, 10)
        # 10 / n >= 0,05 -> n <= 200; alle 100 tragen -> x = groesster Kandidat 0,100 (n = 99 darunter).
        self.assertAlmostEqual(thr["x"], 0.1)
        self.assertEqual(thr["n_unter_x"], 99)
        entries2 = [_e((i + 1) / 1000, i < 3) for i in range(100)]
        thr2 = we.threshold(entries2, ["main"], 0.05, 10)
        # 3 / n >= 0,05 -> n <= 60 -> x = Wert an Index 60 = 0,061.
        self.assertAlmostEqual(thr2["x"], 0.061)
        self.assertEqual(thr2["n_unter_x"], 60)
        self.assertAlmostEqual(thr2["anteil_ausgeloest"], 0.6)
        none = we.threshold([_e(0.01 * (i + 1), False) for i in range(50)], ["main"], 0.05, 10)
        self.assertIsNone(none["x"])

    def test_threshold_local_stops_at_first_class_below_rate(self):
        # Zehn Klassen a 10: fuenf mit Kipprate 0,2, dann fuenf mit 0; kumuliert bliebe die Rate ueber 5 Prozent.
        entries = [_e(0.001 * (i + 1), i < 50 and i % 5 == 0) for i in range(100)]
        thr = we.threshold_local(entries, ["main"], 0.05, 10)
        self.assertAlmostEqual(thr["x"], 0.051)
        self.assertEqual((thr["n_unter_x"], thr["anteil_kippfaelle_erfasst"]), (50, 1.0))
        self.assertGreater(we.threshold(entries, ["main"], 0.05, 10)["x"], 0.09)
        self.assertIsNone(we.threshold_local([_e(0.01 * i, False) for i in range(50)], ["main"], 0.05, 10)["x"])
        self.assertIsNone(we.threshold_local([_e(0.01 * i, True) for i in range(50)], ["main"], 0.05, 10)["x"])

    def test_threshold_respects_min_n_and_ties(self):
        entries = [_e(0.01, True)] * 5 + [_e(0.02, False)] * 5
        self.assertIsNone(we.threshold(entries, ["main"], 0.05, 6)["x"])
        thr = we.threshold(entries, ["main"], 0.05, 5)
        self.assertEqual((thr["x"], thr["n_unter_x"]), (0.02, 5))

    def test_derive_spec(self):
        base = {"sims": 1, "world_check": 2}
        self.assertEqual(we.derive_spec(base, 2), {"sims": 1, "world_check": 2})
        s1 = we.derive_spec(base, 1, 0.03, ["main"])
        self.assertEqual(s1["world_check_delta_q"], 0.03)
        self.assertEqual(s1["world_check_node_kinds"], ["main"])
        with self.assertRaises(ValueError):
            we.derive_spec(base, 1, None)


class CostProbe(unittest.TestCase):
    """Reine Bausteine der W2-Kostensonde (tools/probes/world_check_cost_probe.py)."""

    def test_smallest_f_and_base_spec(self):
        import world_check_cost_probe as wc
        self.assertEqual(wc.smallest_f(1.0, {1.4: 1.3, 1.0: 0.8, 1.2: 1.0}), 1.2)
        self.assertIsNone(wc.smallest_f(2.0, {1.0: 1.0}))
        self.assertAlmostEqual(wc.interpolated_f(1.5, {1.0: 1.0, 1.8: 2.0, 1.4: 1.4}), 1.4 + 0.4 / 6)
        self.assertIsNone(wc.interpolated_f(3.0, {1.0: 1.0, 1.4: 1.4}))
        b = wc.base_spec({"node_kind_net_sims": {"main": 565}, "r5_net_sims": 400, "world_check": 1,
                          "world_check_delta_q": 0.02}, 1.5)
        self.assertEqual(b, {"node_kind_net_sims": {"main": 848}, "r5_net_sims": 600,
                             "tree_reuse": 0, "tree_reuse_round5": 0})


if __name__ == "__main__":
    unittest.main()
