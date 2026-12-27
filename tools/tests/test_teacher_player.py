# -*- coding: utf-8 -*-
"""Der Lehrer ist immer der Meister mit doppelter Suche, unabhaengig vom Gegner der Partie (teacher_player.py)."""
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path

BASE_DIR = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(BASE_DIR))
_TMP = tempfile.mkdtemp(prefix="mosaic_teacher_test_")
os.environ["MOSAIC_PROFILES_PATH"] = str(Path(_TMP) / "profiles.json")

import player_profiles  # noqa: E402

# Pfade direkt umbiegen: das Modul kann laengst importiert sein (s. test_server_edge_cases.py).
player_profiles.PROFILES_PATH = Path(_TMP) / "profiles.json"
player_profiles.BAK_PATH = player_profiles.PROFILES_PATH.with_name("profiles.json.bak")
player_profiles.refresh_anchor_table = lambda: {}

import teacher_player as tp  # noqa: E402

try:
    import server  # noqa: E402
except Exception:
    server = None

SPEC = {"node_kind_net_sims": {"main": 565, "rotation": 64}, "r5_net_solver": 0, "r5_net_sims": 300}


class TeacherSimsTest(unittest.TestCase):
    def test_every_budget_is_doubled(self):
        main = {"phase": "drafting", "round": 2, "valid_moves": [{"type": "stone"}]}
        rotation = {**main, "pending_stage": {"dome_choice": {"x": 1}}}
        self.assertEqual(tp.teacher_sims(main, SPEC), 1130)
        self.assertEqual(tp.teacher_sims(rotation, SPEC), 128)
        self.assertEqual(tp.teacher_sims({**main, "round": 5}, SPEC), 600)

    def test_teacher_is_the_strongest_level(self):
        self.assertEqual(tp.MASTER.elo, max(lv.elo for lv in tp.levels.LEVELS))
        self.assertEqual(tp.MASTER.model, tp.levels.CHAMPION)

    def test_unexamined_move_is_rated_from_the_position_after_it(self):
        analysis = {"num_actions": 200, "moves": [{"mcts_q": 0.6}, {"mcts_q": 0.4}]}
        after = {"current_player": 1, "moves": [{"mcts_q": 0.7}, {"mcts_q": 0.1}]}
        self.assertEqual(tp.unexamined_feedback(analysis, after, 0), {"rang": None, "delta_win_pp": 30.0})
        self.assertEqual(tp.unexamined_feedback(analysis, after, 1), {"rang": None, "delta_win_pp": 0.0})
        self.assertEqual(tp.unexamined_feedback(analysis, None, 0), {"rang": None, "delta_win_pp": None})
        self.assertIsNone(tp.unexamined_feedback({**analysis, "num_actions": 2}, after, 0))

    def test_summary_counts_unexamined_moves(self):
        row = {"round": 1, "kind": "stone", "top_desc": "x"}
        out = tp.summary([{**row, "rang": 1, "delta_win_pp": 0.0}, {**row, "rang": None, "delta_win_pp": 20.0},
                          {**row, "rang": None, "delta_win_pp": None}])
        self.assertEqual((out["count"], out["avg_delta_win_pp"], out["top1_rate"]), (3, 10.0, 0.333))
        self.assertEqual([w["delta_win_pp"] for w in out["worst"]], [20.0, 0.0])
        self.assertEqual(tp.summary([])["avg_delta_win_pp"], None)


@unittest.skipIf(server is None or getattr(server, "_mr", None) is None, "server.py oder mosaic_rust fehlt")
class ServerTeacherTest(unittest.TestCase):
    def setUp(self):
        server.LOG_DIR = Path(tempfile.mkdtemp(prefix="log_", dir=_TMP))
        self.client = server.app.test_client()

    def post(self, url, body=None):
        return self.client.post(url, json=body or {}).get_json()

    def hint(self, level):
        r = self.post("/api/new_game", {"names": ["A", "B"], "seed": 11, "first_player": 0, "ai_enabled": True,
                                        "level": level, "teacher_level": 2})
        self.assertTrue(r["ok"], r)
        # Dieselbe Stellung fuer jeden Gegner: feste Startsetzung statt der des Gegners.
        while not server._rust.both_start_placed():
            st = server._rust_state()
            server._rust.apply_start_tile(st["valid_moves"][0]["player"], st["dome_display"][0]["id"], 0, 0, 0)
        config, state = server._rust.search_config_json(), server._rust.state_json_exact()
        r = self.client.get("/api/ai/hint").get_json()
        self.assertEqual((server._rust.search_config_json(), server._rust.state_json_exact()), (config, state))
        return r

    def test_same_hint_against_every_opponent(self):
        if server._champion_onnx_path(server._CHAMPION_MODEL) is None:
            self.skipTest("Champion-Netz fehlt")
        hints = [self.hint(level) for level in (1, 2, 6)]  # Heuristik, Tessa, Meister
        self.assertTrue(hints[0]["ok"], hints[0])
        self.assertEqual(hints[0]["candidates"], hints[2]["candidates"])
        self.assertEqual(hints[1]["candidates"], hints[2]["candidates"])

    def test_every_kind_of_move_gets_feedback(self):
        if server._champion_onnx_path(server._CHAMPION_MODEL) is None:
            self.skipTest("Champion-Netz fehlt")
        self.hint(1)
        server._teacher_level, server._teacher_cache = 3, {"key": None, "analysis": None}
        known = {server._teacher_move_key(m["type"], m["description"])
                 for m in server._teacher_cached_or_fresh_analysis()["moves"]}
        # Ein Steinzug auf die Strafleiste, den der Lehrer nicht untersucht hat.
        move = next(m for m in server._rust_state()["valid_moves"] if m["type"] == "stone" and m["row"] == -1
                    and server._teacher_played_key("stone", color=m["color"], factory_id=m["factory_id"], row=-1,
                                                   source=m["source"]) not in known)
        fb = self.post("/api/move/stone", move)["teacher_feedback"]
        self.assertIsNone(fb["rang"])
        self.assertGreater(fb["delta_win_pp"], 0)
        self.assertEqual(self.client.get("/api/teacher/summary").get_json()["count"], 1)

    def test_missing_net_is_an_error_not_a_weaker_teacher(self):
        original, server._champion_onnx_path = server._champion_onnx_path, lambda name: None
        try:
            r = self.hint(1)
        finally:
            server._champion_onnx_path = original
        self.assertFalse(r["ok"])


if __name__ == "__main__":
    unittest.main()
