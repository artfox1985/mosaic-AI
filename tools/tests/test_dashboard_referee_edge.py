"""Tests fuer tools/dashboard_referee_edge.py: Referee-Kanten gegen die eingefrorene Tessa im Dashboard."""
from __future__ import annotations

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import dashboard_referee_edge as dre  # noqa: E402
import generate_dashboard as gd  # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "probes"))
import referee_arena_summary as ras  # noqa: E402


def write_summary(art: Path, model: str, seed_no: int, seed: str, mean: float, round_diff: float) -> None:
    rows = [{"metric": m, "round": r, "n_boards_per_side": 400, "mean_a": 10.0 + round_diff, "mean_b": 10.0,
             "diff_a_minus_b": round_diff, "se": 0.5, "n_blocks": 40, "z": None}
            for m in ("net", "tiling_points", "special_points", "penalty") for r in range(1, 6)]
    doc = {"side_a": "EngineA", "side_b": "v35-b16_brierbest", "n_games": 400,
           "paired": {"mean": mean, "se": 1.0, "blocks": 40},
           "kennzahlen": {"EngineA": {"volle_spalten": 1.5, "max_hoehe": 6.0, "punkte": 60.0, "margin": mean},
                          "v35-b16_brierbest": {"volle_spalten": 1.0, "max_hoehe": 5.0, "punkte": 50.0,
                                                "margin": -mean}},
           "plate_points_mean": {"EngineA": {"Eckplatten": 11.0, "gesamt": 9.0},
                                 "v35-b16_brierbest": {"Eckplatten": 10.0, "gesamt": 8.0}},
           "rounds": {"rows": rows}}
    name = f"x_{model}s{seed_no}_vs_v35-b16_frozen_s{seed}_summary.json"
    (art / name).write_text(json.dumps(doc), encoding="utf-8")


class RefereeEdgeTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.art = Path(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()

    def test_pools_newest_model_in_dashboard_shape(self):
        write_summary(self.art, "g3-b18", 1, "1", 3.0, 0.1)
        write_summary(self.art, "g3-b30", 1, "1", 16.0, 1.0)
        write_summary(self.art, "g3-b30", 2, "2", 18.0, 3.0)
        edge = dre.find_referee_edge(self.art)
        self.assertEqual(edge["model"], "g3-b30")
        pc = dre.pool_referee_edge(edge)
        self.assertAlmostEqual(pc["margin"]["mean"], 17.0)
        self.assertEqual(pc["margin"]["n"], 800)
        self.assertAlmostEqual(pc["rounds"]["net"][4]["diff"], 2.0)
        self.assertAlmostEqual(pc["cols"]["entity"]["spalten_max_hoehe"], 6.0)
        self.assertAlmostEqual(pc["criteria"]["tessa"]["Eckplatten"], 10.0)
        self.assertNotIn("gesamt", pc["criteria"]["entity"])
        self.assertIn("v35-b16_frozen", pc["opponent"])

    def test_preference_by_model_rank(self):
        write_summary(self.art, "g3-b30", 1, "1", 16.0, 1.0)
        edge = dre.find_referee_edge(self.art)
        self.assertTrue(dre.prefer_referee("g3-b18", edge))
        self.assertTrue(dre.prefer_referee(None, edge))
        self.assertFalse(dre.prefer_referee("g4-b01", edge))
        self.assertFalse(dre.prefer_referee("g3-b18", None))

    def test_render_names_frozen_opponent(self):
        write_summary(self.art, "g3-b30", 1, "1", 16.0, 1.0)
        pc = dre.pool_referee_edge(dre.find_referee_edge(self.art))
        page = gd.render_compare(pc, {}, set())
        self.assertIn("minus eingefrorene Tessa (v35-b16_frozen)", page)
        self.assertIn("400 Partien", page)
        self.assertNotIn("\u2014", page)
        # Margin ist schon Entity minus Gegner: Differenzspalte = Margin, nicht doppelt
        margin_row = page.split("6 Margin zum Gegner")[1].split("</tr>")[0]
        self.assertIn("+16.00", margin_row)
        self.assertNotIn("+32.00", margin_row)


class FloorFromLogTest(unittest.TestCase):
    def test_slots_plus_unplaceable_row_match_round_penalty(self):
        log = [
            "[R1] ❖ B: Startspielerstein genommen (−2 Pkt am Rundenende → aktuell 5 Pkt)",
            "[R1] ⚠️  B: 1× auf Strafleiste (Slots 1–1, -1 Pkt Strafe)",
            "[R1] ⚠️  B: Musterreihe 5 (schwarz) nicht platzierbar → 1× Strafleiste",
            "[R1] B: Strafe -5 Pkt → 3 Gesamt",
            "[R2] ⚠️  A: 2× auf Strafleiste (Slots 1–2, -3 Pkt Strafe)",
            "[R2] ⚠️  A: 3× auf Strafleiste (Slots 3–4, -7 Pkt Strafe)",
            "[R2] A: Strafe -10 Pkt → 0 Gesamt",
        ]
        stones, mismatches = ras.floor_from_log(log, ["A", "B"])
        self.assertEqual(stones[1][0], 2)
        self.assertEqual(stones[0][1], 4)
        self.assertEqual(mismatches, 0)

    def test_missing_stone_is_reported(self):
        log = ["[R3] A: Strafe -3 Pkt → 0 Gesamt"]
        _, mismatches = ras.floor_from_log(log, ["A", "B"])
        self.assertEqual(mismatches, 1)


if __name__ == "__main__":
    unittest.main()
