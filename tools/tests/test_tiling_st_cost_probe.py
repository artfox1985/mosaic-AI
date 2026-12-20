"""Tests des ST-Kostenlesers (tools/probes/tiling_st_cost_from_arena.py): Zeilenformat gegen den Rust-Test
`tiling_leaf_line_format` (net_mcts.rs) und die Summen je Seite."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "probes"))

import tiling_st_cost_from_arena as probe  # noqa: E402

# Dieselbe Zeile wie der Rust-Test `tiling_leaf_line_format`.
LINE = ("[tiling_st] p0 st=0 | p1 st=1 r1:3,120,17,9,41,1,2,0,4,5,12 r2:0,0,0,0,0,0,0,0,0,0,0 "
        "r3:0,0,0,0,0,0,0,0,0,0,0 r4:0,0,0,0,0,0,0,0,0,0,0")


class TilingStCostProbe(unittest.TestCase):
    def test_line_parsing_and_round5_cell(self):
        with self.subTest(case="parse_line"):
            seats = probe.parse_line(LINE)
            self.assertEqual([s["st"] for s in seats], [False, True])
            self.assertEqual(seats[0]["rounds"], {})
            r1 = seats[1]["rounds"][1]
            self.assertEqual((r1["searches"], r1["sims"], r1["arrivals"], r1["nodes"], r1["completions"]), (3, 120, 17, 9, 41))
            self.assertEqual((r1["fallback_empty"], r1["fallback_budget"], r1["fallback_eval"], r1["argmax_differs"]), (1, 2, 0, 4))
            self.assertEqual((r1["enum_ms"], r1["eval_ms"]), (5, 12))
        with self.subTest(case="round5_cell_is_parsed_and_kept_out_of_the_r1_r4_sum"):
            line = LINE + " r5:2,80,10,6,6,0,0,0,0,30,4,1,3"
            seats = probe.parse_line(line)
            r5 = seats[1]["rounds"][5]
            self.assertEqual((r5["nodes"], r5["completions"], r5["truncated"], r5["escalations"]), (6, 6, 1, 3))
            res = probe.aggregate({"games": [{"side_names": ["base", "st"], "log": [line]}]})
            s = res["sides"]["st"]
            self.assertEqual((s["sims"], s["completions"]), (120, 41))
            self.assertEqual((s["round5"]["sims"], s["round5"]["truncated"]), (80, 1))
        with self.subTest(case="bad_line_is_rejected"):
            with self.assertRaises(ValueError):
                probe.parse_line("[tiling_st] p0 st=1 r1:1,2 | p1 st=0")

    def test_aggregate_sums_per_side_and_ignores_the_baseline_side(self):
        art = {"games": [{"side_names": ["base", "st"], "log": ["x", LINE]}] * 2 + [{"side_names": ["base", "st"], "log": []}],
               "laufzeit": {"wanduhr_s": 10.0, "s_je_partie": 3.3, "threads": 14}}
        res = probe.aggregate(art)
        self.assertEqual((res["games_total"], res["games_without_line"]), (3, 1))
        self.assertEqual(list(res["sides"]), ["st"])
        s = res["sides"]["st"]
        self.assertEqual((s["games"], s["sims"], s["arrivals"], s["nodes"], s["completions"]), (2, 240, 34, 18, 82))
        self.assertAlmostEqual(s["arrival_share"], 34 / 240)
        self.assertAlmostEqual(s["completions_per_node"], 82 / 18)
        self.assertEqual(s["fallbacks"], 6)


if __name__ == "__main__":
    unittest.main()
