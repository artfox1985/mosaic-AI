"""Tests der S0-Vergleichssonde (tools/probes/tiling_choice_compare.py), ohne Wheel."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "probes"))

import tiling_choice_compare as probe  # noqa: E402


def _rec(game, player, rnd, phase="tiling", scores=(60, 50)):
    return {"game_id": game, "player": player, "state": {"phase": phase, "round": rnd},
            "scores": list(scores), "policy": [{"action": {"type": "tiling", "pattern_row": 1}, "prob": 1.0}]}


def _net(step, points, rows, cells, chips_before=2, chips_after=2, holds=False, same_solver=True):
    return {"first_step": step, "empty": False, "points": points, "chips_before": chips_before,
            "chips_after": chips_after, "holds_usable_chips": holds, "placed_cells": cells,
            "rows_tiled": rows, "solver_first_step": "S", "same_as_solver_first_step": same_solver}


def _row(rnd, a, b, same, margin=5, **kw):
    r = {"round": rnd, "player": 0, "completions": 7, "budget_exhausted": False, "cap_hit": False,
         "empty": False, "solver": "S", "nets": [a, b],
         "same_completion": [[True, same], [same, True]], "margin": margin}
    r.update(kw)
    return r


class SelectionTest(unittest.TestCase):
    def test_only_first_tiling_record_per_game_player_round_of_rounds_1_to_4(self):
        recs = [
            _rec("g", 0, 1, phase="drafting"),
            _rec("g", 0, 1), _rec("g", 0, 1),      # zweiter = Neuplanung, entfaellt
            _rec("g", 1, 1),                        # anderer Spieler
            _rec("g", 0, 2),                        # andere Runde
            _rec("g", 0, 5),                        # Runde 5 gehoert nicht dazu
            _rec("h", 0, 1),                        # andere Partie
        ]
        got = list(probe.select_tiling_starts(recs))
        keys = [(r["game_id"], r["player"], r["state"]["round"]) for r in got]
        self.assertEqual(keys, [("g", 0, 1), ("g", 1, 1), ("g", 0, 2), ("h", 0, 1)])

    def test_seen_set_spans_calls(self):
        seen = set()
        a = list(probe.select_tiling_starts([_rec("g", 0, 3)], seen))
        b = list(probe.select_tiling_starts([_rec("g", 0, 3)], seen))
        self.assertEqual((len(a), len(b)), (1, 0))

    def test_final_margin_and_played_action(self):
        r = _rec("g", 1, 2, scores=(60, 70))
        self.assertEqual(probe.final_margin(r), 10)
        self.assertEqual(probe.final_margin({"player": 0}), None)
        self.assertEqual(probe.played_first_action(r)["pattern_row"], 1)

    def test_collect_batches_and_limits(self):
        calls = []

        def compare(states):
            calls.append(len(states))
            return [{"round": s["round"]} for s in map(__import__("json").loads, states)]

        import tempfile
        import pickle
        recs = [_rec("g%d" % i, 0, 1) for i in range(5)]
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "x.pkl"
            with open(p, "wb") as f:
                pickle.dump(recs, f)
            orig = probe.load_records
            probe.load_records = lambda path: recs
            try:
                got = probe.collect([p], compare, batch=2, max_states=4, log=lambda *a, **k: None)
            finally:
                probe.load_records = orig
        self.assertEqual(len(got["rows"]), 4)
        self.assertEqual(calls, [2, 2])
        self.assertEqual(got["rows"][0]["margin"], 10)


class SummarizeTest(unittest.TestCase):
    def test_difference_kinds(self):
        a = _net("A", 3, [0], [[0, 0, 0]])
        self.assertEqual(probe.difference_kind(a, _net("B", 3, [1], [[0, 0, 0]])), "andere_reihen")
        self.assertEqual(probe.difference_kind(a, _net("B", 3, [0], [[0, 0, 1]])), "gleiche_reihen_andere_zellen")
        self.assertEqual(probe.difference_kind(a, _net("B", 3, [0], [[0, 0, 0]], chips_after=1)), "nur_chips")
        self.assertEqual(probe.difference_kind(a, _net("B", 3, [0], [[0, 0, 0]])), "sonstiges")

    def test_summarize_by_round_and_total(self):
        rows = [
            # Runde 1: gleich
            _row(1, _net("A", 4, [0], [[0, 0, 0]]), _net("A", 4, [0], [[0, 0, 0]]), True, margin=10),
            # Runde 1: ungleich, andere Reihen, Netz2 +2 Punkte, Netz2 haelt Chips
            _row(1, _net("A", 4, [0], [[0, 0, 0]], same_solver=False),
                 _net("B", 6, [1], [[0, 1, 0]], chips_after=1, holds=True), False, margin=-4),
            # Runde 2: ungleich, nur Chips, Netz2 -1
            _row(2, _net("A", 5, [2], [[1, 0, 0]], chips_after=2),
                 _net("B", 4, [2], [[1, 0, 0]], chips_after=0), False, margin=2),
        ]
        s = probe.summarize(rows, ("x", "y"))
        g = s["gesamt"]
        self.assertEqual(g["stellungen"]["wert"], 3)
        self.assertAlmostEqual(g["gleicher_abschluss"]["wert"], 1 / 3)
        self.assertEqual(g["gleicher_abschluss"]["n"], 3)
        self.assertAlmostEqual(g["gleicher_erster_schritt"]["wert"], 1 / 3)
        self.assertAlmostEqual(g["ungleich_punktdifferenz"]["wert"], 0.5)   # (+2, -1) / 2
        self.assertEqual(g["ungleich_punktdifferenz"]["n"], 2)
        v = g["ungleich_punktdifferenz_verteilung"]
        self.assertEqual((v["netz2_mehr"]["wert"], v["netz2_weniger"]["wert"], v["gleich"]["wert"]), (1, 1, 0))
        w = g["ungleich_worin"]
        self.assertEqual((w["andere_reihen"]["wert"], w["nur_chips"]["wert"]), (0.5, 0.5))
        self.assertAlmostEqual(g["netz_x"]["abweichung_vom_loeser"]["wert"], 1 / 3)
        self.assertAlmostEqual(g["netz_y"]["holds_usable_chips"]["wert"], 1 / 3)
        self.assertAlmostEqual(g["netz_y"]["chips_eingesetzt"]["wert"], (1 + 2) / 3)   # (2-2)+(2-1)+(2-0) = 3 -> 1,0
        m = g["beschreibung_margin_nach_gleichheit"]
        self.assertEqual(m["gleicher_abschluss"]["wert"], 10)
        self.assertEqual(m["ungleicher_abschluss"]["wert"], -1)
        r1 = s["runde_1"]
        self.assertEqual(r1["stellungen"]["wert"], 2)
        self.assertEqual(r1["gleicher_abschluss"]["wert"], 0.5)
        self.assertEqual(s["runde_3"]["stellungen"]["wert"], 0)

    def test_empty_enumeration_is_excluded_from_net_metrics(self):
        empty = {"round": 1, "player": 0, "completions": 0, "budget_exhausted": False, "cap_hit": False,
                 "empty": True, "solver": "S", "same_completion": [[True, True], [True, True]],
                 "nets": [{"first_step": None, "empty": True}, {"first_step": None, "empty": True}],
                 "margin": 3}
        s = probe.summarize([empty], ("x", "y"))["gesamt"]
        self.assertEqual(s["stellungen"]["wert"], 1)
        self.assertEqual(s["aufzaehlung_leer"]["wert"], 1.0)
        self.assertEqual(s["gleicher_abschluss"]["n"], 0)
        self.assertIsNone(s["gleicher_abschluss"]["wert"])


if __name__ == "__main__":
    unittest.main()
