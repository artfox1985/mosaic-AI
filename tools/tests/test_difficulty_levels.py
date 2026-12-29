"""Waechter fuer die Schwierigkeitsstufen (`difficulty_levels.py`, PREREG_difficulty_levels.md par.22): Tabelle,
Spec je Stufe, und dass jede Stufe im Server mit ihrem Netz, ihrer Spec und ihrer Suchmenge startet und zieht."""
import dataclasses
import json
import os
import sys
import tempfile
import unittest
from pathlib import Path

BASE_DIR = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(BASE_DIR))

_TMP = tempfile.mkdtemp(prefix="mosaic_levels_test_")
os.environ["MOSAIC_PROFILES_PATH"] = str(Path(_TMP) / "profiles.json")
import player_profiles  # noqa: E402

# Beide Pfade direkt umbiegen, Grund in test_server_edge_cases.py.
player_profiles.PROFILES_PATH = Path(_TMP) / "profiles.json"
player_profiles.BAK_PATH = player_profiles.PROFILES_PATH.with_name("profiles.json.bak")

import champion_gui_spec as cgs  # noqa: E402
import difficulty_levels as dl  # noqa: E402

try:
    import server  # noqa: E402
except Exception:  # pragma: no cover -- ohne Flask/Wheel kein Server
    server = None

MODELS = BASE_DIR / "models"
CHAMPION = "g4-b20s2_leafeu"
HAVE_SPECS = all(cgs.find_champion_spec(MODELS, n) for n in (CHAMPION, dl.TESSA))


class TableTest(unittest.TestCase):
    def test_six_levels_in_rising_strength(self):
        self.assertEqual([lv.id for lv in dl.LEVELS], [1, 2, 3, 4, 5, 6])
        self.assertEqual(sorted(lv.elo for lv in dl.LEVELS), [lv.elo for lv in dl.LEVELS])
        self.assertEqual(len({lv.name for lv in dl.LEVELS}), 6)
        self.assertIn(dl.DEFAULT_LEVEL, [lv.id for lv in dl.LEVELS])

    def test_payload_names_wins_against_level_below(self):
        rows = dl.levels_payload()["levels"]
        self.assertIsNone(rows[0]["wins_of_ten"])
        self.assertEqual([r["wins_of_ten"] for r in rows[1:]], [7, 9, 8, 8, 8])

    def test_tessa_net_comes_from_the_frozen_package(self):
        # models/alphazero_v35-b16.onnx heisst gleich und ist ein ANDERES Netz (Fund 2026-12-27).
        with tempfile.TemporaryDirectory() as d:
            models = Path(d)
            (models / f"alphazero_{dl.TESSA}.onnx").write_bytes(b"other")
            with self.assertRaises(ValueError):
                dl.level_net_path(dl.get_level(4), models, None)
            frozen = models / "frozen_champions" / dl.TESSA / "model.onnx"
            frozen.parent.mkdir(parents=True)
            frozen.write_bytes(b"measured")
            for level_id in (2, 4):
                self.assertEqual(dl.level_net_path(dl.get_level(level_id), models, None), frozen)

    def test_unknown_level_is_an_error(self):
        for bad in (0, 7, "3", True, None, 2.0):
            with self.assertRaises(ValueError):
                dl.get_level(bad)

    def test_master_differs_from_the_measured_spec_only_in_st(self):
        """Die Elo der Stufe Meister gilt der eingefrorenen Spec; erlaubt ist nur der Unterschied aus par.27."""
        champion = (MODELS / "champion.txt").read_text(encoding="utf-8").strip()
        played = json.loads((MODELS / f"{champion}.spec.json").read_text(encoding="utf-8"))
        node = dl.get_level(6).ladder[0].removesuffix("-env00")
        measured = json.loads((MODELS / "frozen_champions" / node / "spec.json").read_text(encoding="utf-8"))
        differing = {k for k in played.keys() | measured.keys() if played.get(k) != measured.get(k)}
        self.assertEqual(differing, {*dl.TILING_LEAF_FIELDS, "round5_tiling_enumeration"})

    def test_rating_is_estimated_without_direct_edge(self):
        opponent = object.__new__(dl.LevelOpponent)
        found = lambda name, sims: (1234.0, False, f"{name}@{sims}")  # noqa: E731
        opponent.level, opponent.model = dl.get_level(6), CHAMPION
        self.assertEqual(opponent.rating_anchor(found), (1234.0, False, "g4-b20s2-env00@400"))
        opponent.model = "g9-b01"  # neuer Champion: die alten Kanten gelten nicht mehr
        self.assertTrue(opponent.rating_anchor(found)[1])
        opponent.level, opponent.model = dl.get_level(5), CHAMPION
        self.assertEqual(opponent.rating_anchor(found), (1234.0, False, "g4-b20s2-env00@25"))
        opponent.level = dataclasses.replace(opponent.level, ladder=None)  # Stufe ohne Kante
        self.assertEqual(opponent.rating_anchor(found)[:2], (1927.0, True))


@unittest.skipUnless(HAVE_SPECS, "Specs nicht im Arbeitsbaum")
class SpecTest(unittest.TestCase):
    def spec(self, level_id):
        return dl.level_spec(dl.get_level(level_id), MODELS, CHAMPION)

    def test_tessa_keeps_engine_default_against_champion_environment(self):
        for level_id in (2, 4):
            spec = self.spec(level_id)
            self.assertEqual(spec["floor_shaping_w"], 0.3)
            self.assertEqual(spec["envelope_search_c"], 1.0)

    def test_tiling_fields_read_from_environment_agree(self):
        # `py.rs::ai_tiling_step` liest diese Felder aus der Umgebung (Champion-Spec), nicht aus der Spec der Stufe.
        for level_id in (2, 3, 4, 5, 6):
            for field in ("net_tiling_tiebreak", "return_order_mode"):
                self.assertEqual(self.spec(level_id).get(field), self.spec(6).get(field), (level_id, field))

    def test_nosearch_levels_and_only_they_play_the_prior(self):
        self.assertEqual([i for i in range(2, 7) if self.spec(i).get("prior_only_rounds")], [2, 3])

    def test_few_sims_budgets_match_the_measured_arena(self):
        spec = self.spec(5)
        self.assertEqual(spec["node_kind_net_sims"],
                         {"main": 35, "rotation": 4, "moon_order": 6, "stack_sub": 12, "slot_only": 25})
        self.assertEqual(spec["r5_net_sims"], 25)
        self.assertNotIn("tiling_leaf_enumeration", spec)

    def test_missing_engine_default_is_an_error(self):
        with self.assertRaises(ValueError):
            dl.isolate_from_environment({}, {"special_unlock_w": 1.0})


@unittest.skipIf(server is None or getattr(server, "_mr", None) is None, "server.py oder mosaic_rust fehlt")
class ServerLevelTest(unittest.TestCase):
    def setUp(self):
        server.LOG_DIR = Path(tempfile.mkdtemp(prefix="log_", dir=_TMP))
        self.client = server.app.test_client()

    def post(self, url, body=None):
        return self.client.post(url, json=body or {}).get_json()

    def start(self, level):
        return self.post("/api/new_game", {"names": ["A", "B"], "seed": 11, "first_player": 1, "ai_enabled": True, "level": level})

    def test_levels_endpoint_is_the_table(self):
        self.assertEqual(len(self.client.get("/api/levels").get_json()["levels"]), len(dl.LEVELS))

    def test_bad_level_leaves_running_game_untouched(self):
        self.assertTrue(self.start(1)["ok"])
        before = server._rust
        self.assertFalse(self.start(9)["ok"])
        self.assertIs(server._rust, before)

    def test_missing_net_is_an_error_not_a_heuristic(self):
        original, server._champion_onnx_path = server._champion_onnx_path, lambda name: None
        try:
            r = self.start(3)
        finally:
            server._champion_onnx_path = original
        self.assertFalse(r["ok"])
        self.assertIn("Netz", r["error"])

    def test_every_level_starts_and_moves_with_its_opponent(self):
        for level in dl.LEVELS:
            model = dl.model_name(level, server._CHAMPION_MODEL)
            try:
                dl.level_net_path(level, MODELS, server._champion_onnx_path(server._CHAMPION_MODEL))
            except ValueError as e:
                self.skipTest(str(e))
            r = self.start(level.id)
            self.assertTrue(r["ok"], (level.name, r))
            self.assertEqual((r["ai_model"], r["level"]), (model or "heuristic", level.id))
            while not server._rust.both_start_placed():
                player = server._rust_state()["valid_moves"][0]["player"]
                if player == 1:
                    self.assertTrue(self.post("/api/ai/start_tile")["ok"], level.name)
                else:
                    server._rust.ai_start_tile_json(0)
            self.assertEqual(server._rust.current_player(), 1)
            before = server._rust.log_len()
            r = self.post("/api/ai/move")
            self.assertTrue(r["ok"], (level.name, r))
            self.assertGreater(server._rust.log_len(), before)

    def test_every_game_runs_in_the_live_engine(self):
        for level in dl.LEVELS:
            if self.start(level.id)["ok"]:
                self.assertIsInstance(server._rust, server._mr.PyGame, level.name)

    def test_debugger_explains_the_move_that_was_played(self):
        if not self.start(5)["ok"]:
            self.skipTest("Netz der Stufe fehlt")
        for player in (0, 1):  # Startspieler ist 1, der andere legt zuerst
            server._rust.ai_start_tile_json(player)
        self.assertTrue(self.post("/api/ai/move")["ok"])
        played = [line for line in server._rust.log_since(0) if line.startswith("#a ")][-1]
        entry = self.client.get("/api/ai/debug_history/0").get_json()["entry"]
        self.assertNotIn("decision", entry)
        chosen = [m for m in entry["moves"] if m.get("chosen")]
        self.assertEqual(len(chosen), 1)
        action, logged = chosen[0]["action"], json.loads(played[3:])["a"]
        shared = [k for k in ("color", "row", "factory_id", "slot_row", "slot_col") if k in action and k in logged]
        self.assertTrue(shared, (action, logged))
        self.assertEqual({k: action[k] for k in shared}, {k: logged[k] for k in shared})
        self.assertTrue(self.client.get("/api/ai/debug").get_json()["ok"])
        self.assertGreater(self.client.get("/api/ai/last_log").get_json()["lines"], 5)
        self.assertFalse(self.client.get("/api/ai/debug_history/99").get_json()["ok"])

    def test_games_can_be_resumed_from_their_log(self):
        """Die Zuege der Stufen fuehrt die Partie selbst aus: das Log muss sie genau genug nennen."""
        for level in (1, 3, 5):
            with self.subTest(level=level):
                self.resume(level)

    def resume(self, level):
        if not self.start(level)["ok"]:
            self.skipTest("Gegner der Stufe fehlt")
        while not server._rust.both_start_placed():
            if server._rust_state()["valid_moves"][0]["player"] == 1:
                self.assertTrue(self.post("/api/ai/start_tile")["ok"])
            else:
                server._rust.ai_start_tile_json(0)
        while server._rust.round_number() < 3:
            if server._rust.current_player() == 1:
                r = self.post("/api/ai/move")
                self.assertTrue(r["ok"], r)
            else:
                server._rust.ai_step_json(20, False)
        server._flush_game_log()
        if level == 1:
            self.assertIn("hoert auf zu ziehen", Path(server._game_log_path).read_text(encoding="utf-8"))
        played = json.loads(server._rust.state_json_exact())["players"]
        r = self.post("/api/debug/replay_log", {"log": Path(server._game_log_path).name})
        self.assertTrue(r["ok"], r)
        self.assertEqual(json.loads(server._rust.state_json_exact())["players"], played)


if __name__ == "__main__":
    unittest.main()
