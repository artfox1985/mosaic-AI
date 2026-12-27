# -*- coding: utf-8 -*-
"""Tutorial-Spiel (guided_game.py): feste Vorgaben, Betriebsart je Runde, unterscheidbare Zuege, normale Partien frei."""
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path

BASE_DIR = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(BASE_DIR))
_TMP = tempfile.mkdtemp(prefix="mosaic_guided_test_")
os.environ["MOSAIC_PROFILES_PATH"] = str(Path(_TMP) / "profiles.json")

import player_profiles  # noqa: E402

# Pfade direkt umbiegen: das Modul kann laengst importiert sein (s. test_server_edge_cases.py).
player_profiles.PROFILES_PATH = Path(_TMP) / "profiles.json"
player_profiles.BAK_PATH = player_profiles.PROFILES_PATH.with_name("profiles.json.bak")
player_profiles.refresh_anchor_table = lambda: {}

import guided_game as gg  # noqa: E402

try:
    import server  # noqa: E402
except Exception:
    server = None


class FakeGame:
    def __init__(self, **state):
        self.state = {"phase": "drafting", "round": 1, "current_player": 0, "valid_moves": [],
                      "pending_stack_draw": [], "can_pass": False, **state}

    def state_json(self):
        return json.dumps(self.state)

    def both_start_placed(self):
        return True


class FakeGuide:
    def __init__(self, game):
        self.game = game

    def step(self):
        return {"move": {"type": "end"}, "why": [], "lessons": []}


class GuidedModuleTest(unittest.TestCase):
    def mode(self, tiling_done=False, **state):
        game = FakeGame(**state)
        session = gg.GuidedGame()
        session.switch(FakeGuide(game))
        return session.next_step(game, tiling_done, lambda: {"ok": True, "candidates": []})["mode"]

    def test_mode_per_round(self):
        self.assertEqual([self.mode(round=r) for r in range(1, 6)], ["step", "step", "choice", "choice", "free"])
        self.assertEqual([self.mode(round=r, phase="tiling") for r in range(1, 6)],
                         ["step", "step", "suggest", "suggest", "free"])
        self.assertEqual(self.mode(round=3, pending_stack_draw=[{"id": 1}]), "suggest")

    def test_waits_for_the_opponent(self):
        self.assertEqual(self.mode(current_player=1), "wait")
        self.assertEqual(self.mode(phase="tiling", tiling_done=True), "wait")
        self.assertEqual(self.mode(phase="end"), "wait")

    def test_another_game_ends_the_guidance(self):
        session = gg.GuidedGame()
        session.switch(FakeGuide(FakeGame()))
        self.assertFalse(session.status(FakeGame(), "x.log")["active"])
        self.assertFalse(session.next_step(FakeGame(), False, dict)["ok"])

    def test_normal_request_is_untouched(self):
        for body in ({}, {"names": ["A", "B"], "seed": 5}, {"guided": False}, {"guided": "ja"}):
            self.assertEqual(gg.prepare_request(dict(body)), body)

    def test_choice_never_repeats_a_move(self):
        ranked = [{"description": "a", "mcts_q": 0.9}, {"description": "a", "mcts_q": 0.8},
                  {"description": "b", "mcts_q": 0.7}, {"description": "c", "mcts_q": 0.6},
                  {"description": "d", "mcts_q": 0.5}, {"description": "e", "mcts_q": None}]
        self.assertEqual(gg.distinct_moves(ranked), [ranked[0], ranked[2], ranked[3]])
        self.assertEqual(gg.distinct_moves(ranked[-1:]), ranked[-1:])


@unittest.skipIf(server is None or getattr(server, "_mr", None) is None, "server.py oder mosaic_rust fehlt")
class GuidedServerTest(unittest.TestCase):
    def setUp(self):
        server.LOG_DIR = Path(tempfile.mkdtemp(prefix="log_", dir=_TMP))
        self.client = server.app.test_client()

    def post(self, url, body):
        return self.client.post(url, json=body).get_json()

    def get(self, url):
        return self.client.get(url).get_json()

    def start(self):
        if server._champion_onnx_path(server._CHAMPION_MODEL) is None:
            self.skipTest("Champion-Netz fehlt")
        # Fremde Angaben im Aufruf zaehlen nicht: die Aufstellung ist immer dieselbe.
        r = self.post("/api/new_game", {"guided": True, "names": ["Neu", ""], "seed": 99, "level": 6})
        self.assertTrue(r["ok"], r)
        return r

    def test_fixed_setup_and_never_rated(self):
        r = self.start()
        self.assertEqual((r["seed"], r["ai_player"]), (gg.SEED, 1))
        self.assertEqual(sorted(r["state"]["scoring_tile_ids"]), sorted(gg.SCORING))
        self.assertIsNone(server._profile_p0)
        self.assertTrue(server._hints_used_this_game)
        self.assertTrue(self.get("/api/guided/status")["active"])

    def test_step_is_legal_and_leaves_the_game_alone(self):
        self.start()
        display = server._rust_state()["dome_display"]
        server._rust.apply_start_tile(1, display[0]["id"], 0, 0, 0)
        before = server._rust.state_json_exact()
        step = self.get("/api/guided/step")
        self.assertEqual(server._rust.state_json_exact(), before)
        self.assertEqual((step["mode"], step["move"]["type"]), ("step", "start_tile"), step)
        self.assertTrue(step["why"] and step["lessons"])
        m = step["move"]
        server._rust.apply_start_tile(0, m["tile_id"], m["slot_row"], m["slot_col"], m["rotation"])
        self.assertTrue(server._rust.both_start_placed())

    def test_normal_game_switches_the_guidance_off(self):
        self.start()
        r = self.post("/api/new_game", {"names": ["A", "B"], "seed": 3, "ai_enabled": True, "level": 1})
        self.assertTrue(r["ok"], r)
        self.assertEqual(r["seed"], 3)
        self.assertFalse(server._hints_used_this_game)
        self.assertFalse(self.get("/api/guided/status")["active"])
        self.assertFalse(self.get("/api/guided/step")["ok"])


if __name__ == "__main__":
    unittest.main()
