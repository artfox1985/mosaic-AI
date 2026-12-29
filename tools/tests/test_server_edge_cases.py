"""Code-Review 2 (2026-10-02), Paket Server: Randfaelle der HTTP-Schicht.

Befunde 8 (new_game halb umgestellt), 9 (kein Zugspieler-Check), 10 (Tiling nach
end_tiling, Server-Linie), 11/12 (500er aus dem Rumpf), 13 (replay_log halb
umgestellt), 14 (Namen), 15 (Sperren, Logname). Isoliert: eigene Profil-Datei
(MOSAIC_PROFILES_PATH, Regel in player_profiles.py) und eigenes Log-Verzeichnis.
"""
import json
import os
import sys
import tempfile
import threading
import time
import unittest
import unittest.mock
from pathlib import Path

BASE_DIR = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(BASE_DIR))

_TMP = tempfile.mkdtemp(prefix="mosaic_server_test_")
os.environ["MOSAIC_PROFILES_PATH"] = str(Path(_TMP) / "profiles.json")

import player_profiles  # noqa: E402

# Die Umgebungsvariable allein reicht NICHT: `player_profiles` liest sie beim ERSTEN Import
# (player_profiles.py:55-56), und in `unittest discover` (pre-commit-Hook) importiert
# test_ladder_identity_fallback.py das Modul alphabetisch vorher. Dann zeigte PROFILES_PATH auf
# die echte player_profiles.json, und jeder Hook-Lauf legte dort ein leeres Gastprofil an
# (58 Stueck bis 2026-11-24). Darum die Pfade hier direkt umbiegen, wie test_unrated_reason.py.
player_profiles.PROFILES_PATH = Path(_TMP) / "profiles.json"
player_profiles.BAK_PATH = player_profiles.PROFILES_PATH.with_name("profiles.json.bak")
assert player_profiles.PROFILES_PATH.parent != BASE_DIR, "Test wuerde in die echte player_profiles.json schreiben"

# Die Anker-Tabelle (Bradley-Terry-Fit ueber das ganze Register) braucht der
# Test nicht; server.py ruft sie beim Import auf.
player_profiles.refresh_anchor_table = lambda: {}

try:
    import server  # noqa: E402
except Exception as _e:  # pragma: no cover -- ohne Flask/Wheel kein Server
    server = None
    _IMPORT_ERROR = _e


@unittest.skipIf(server is None or getattr(server, "_mr", None) is None, "server.py oder mosaic_rust fehlt")
class ServerEdgeCases(unittest.TestCase):
    def setUp(self):
        self.log_dir = Path(tempfile.mkdtemp(prefix="log_", dir=_TMP))
        server.LOG_DIR = self.log_dir
        self.client = server.app.test_client()
        r = self.post("/api/new_game", {"names": ["A", "B"], "seed": 7, "first_player": 0})
        self.assertTrue(r["ok"], r)

    def post(self, url, body=None, raw=None):
        if raw is not None:
            resp = self.client.post(url, data=raw, content_type="application/json")
        else:
            resp = self.client.post(url, json=body)
        answer = resp.get_json()
        # Fehler tragen einen 4xx-Status; ein 500 waere eine ungefangene Ausnahme (Review 2026-12-28, L10).
        self.assertIn(resp.status_code, (200,) if answer["ok"] else (400, 404, 409), resp.data[:300])
        return answer

    def snapshot(self):
        return (server._rust, server._game_log_path, server._profile_p0, server._game_rated)

    # Review 2026-12-28 Nr. 8
    def test_foreign_page_cannot_start_a_game(self):
        before = self.snapshot()
        for headers in ({"Origin": "https://evil.example"}, {"Origin": "null"}, {"Sec-Fetch-Site": "cross-site"}):
            resp = self.client.post("/api/new_game", data="x", content_type="text/plain", headers=headers)
            self.assertEqual(resp.status_code, 403, headers)
            self.assertEqual(self.snapshot(), before, headers)
        for origin in ("http://localhost", "http://127.0.0.1:5000"):
            self.assertTrue(self.client.get("/api/state", headers={"Origin": origin}).get_json()["ok"], origin)

    # Review 2026-12-28 L2: die fremde Domain steht in Host und Origin gleich
    def test_rebound_domain_is_rejected(self):
        for path in ("/api/state", "/static/log/x.log"):
            for host in ("evil.example:5000", "evil.example", "localhost.evil.example"):
                resp = self.client.get(path, headers={"Host": host, "Origin": f"http://{host}"})
                self.assertEqual(resp.status_code, 403, (path, host))
        for host in ("localhost:5000", "127.0.0.1:5000", "[::1]:5000", "192.168.0.7:5000"):
            self.assertEqual(self.client.get("/api/state", headers={"Host": host}).status_code, 200, host)

    # Review 2026-12-28 L1
    def test_running_log_stays_redacted(self):
        path = server._game_log_path
        with open(path, "a", encoding="utf-8") as f:
            f.write('# Name: # SPIELENDE\n#a {"type": "dome_stack", "return_order": [3, 1]}\n')
        original = server._redact_ai_action
        server._redact_ai_action = lambda body: {"redacted": True}
        try:
            for name in (path.name, path.name.upper()):
                resp = self.client.get(f"/static/log/{name}")
                self.assertNotIn(b"return_order", resp.data, name)
            self.assertIn(b"redacted", self.client.get(f"/static/log/{path.name}").data)
        finally:
            server._redact_ai_action = original
        self.assertFalse(self.post("/api/end_game_log", {})["ok"])
        self.assertNotIn("# SPIELENDE:", path.read_text(encoding="utf-8"))

    def test_static_route_does_not_serve_the_log_folder(self):
        static, server.STATIC_DIR = server.STATIC_DIR, self.log_dir.parent
        folder = self.log_dir.name
        try:
            for name in (folder, folder.upper(), f"x/../{folder}"):
                with server.app.test_request_context(f"/static/{name}/game.log"):
                    server.request.url_rule = next(r for r in server.app.url_map.iter_rules() if r.endpoint == "static")
                    server.request.view_args = {"filename": f"{name}/game.log"}
                    blocked = server._logs_only_through_their_route()
                    if os.path.exists(self.log_dir.parent / name):
                        self.assertEqual(blocked[1], 404, name)
        finally:
            server.STATIC_DIR = static
        self.assertEqual(self.client.get("/static/js/app.js").status_code, 200)

    # Review 2026-12-28 L3: ein Zug ohne Rang liess die Bilanzzeile still ausfallen
    def test_teacher_summary_survives_a_move_without_rank(self):
        class Finished:
            def __getattr__(self, name):
                return getattr(game, name)

            def is_over(self):
                return True
        game, level, history = server._rust, server._teacher_level, server._teacher_history
        server._rust, server._teacher_level = Finished(), 3
        server._teacher_history = [{"round": 1, "kind": "stone", "rang": None, "delta_win_pp": None, "top_desc": ""},
                                   {"round": 1, "kind": "stone", "rang": 1, "delta_win_pp": 0.0, "top_desc": ""}]
        try:
            self.assertTrue(self.post("/api/end_game_log", {})["ok"])
            text = server._game_log_path.read_text(encoding="utf-8")
        finally:
            server._rust, server._teacher_level, server._teacher_history = game, level, history
        line = next(ln for ln in text.splitlines() if ln.startswith("# TEACHER_SUMMARY: "))
        self.assertEqual(json.loads(line.split(": ", 1)[1]),
                         {"count": 2, "avg_delta_win_pp": 0.0, "top1_rate": 0.5, "top3_rate": 0.5})

    # Review 2026-12-28 Nr. 7
    def test_ai_config_carries_what_a_reload_needs(self):
        r = self.post("/api/new_game", {"names": ["A", "B"], "ai_enabled": True, "level": 1, "teacher_level": 2})
        self.assertTrue(r["ok"], r)
        cfg = self.client.get("/api/ai/config").get_json()
        self.assertEqual(cfg["teacher_level"], 2)
        for key in ("profile_p0", "profile_p1", "hints_used", "ai_rating"):
            self.assertEqual(cfg[key], r[key], key)

    # Befund 8 / 12
    def test_bad_new_game_leaves_running_game_untouched(self):
        before = self.snapshot()
        for body in ({"seed": -1}, {"seed": 2**64}, {"model": 123, "ai_enabled": True},
                     {"names": ["nur einer"]}, {"names": "AB"}):
            r = self.post("/api/new_game", body)
            self.assertFalse(r["ok"], body)
            self.assertEqual(self.snapshot(), before, body)
        r = self.post("/api/new_game", raw='{"ai_enabled": true, "model": "heuristic", "sims": Infinity}')
        self.assertFalse(r["ok"])
        self.assertEqual(self.snapshot(), before)

    def test_json_list_body_is_an_error_not_a_500(self):
        for url in ("/api/profiles", "/api/new_game", "/api/move/stone", "/api/teacher/config"):
            resp = self.client.post(url, data="[1, 2]", content_type="application/json")
            self.assertIn(resp.status_code, (200, 400, 409), url)

    # Befund 14
    def test_names_are_sanitised_and_distinct(self):
        r = self.post("/api/new_game", {"names": ["Te\nssa", "Te ssa"], "seed": 3})
        self.assertTrue(r["ok"], r)
        names = [p["name"] for p in r["state"]["players"]]
        self.assertEqual(names[0], "Te ssa")
        self.assertNotEqual(names[0], names[1])
        self.assertNotIn("\n", "".join(names))

    def test_create_profile_rejects_non_text_and_newlines(self):
        self.assertFalse(self.post("/api/profiles", {"name": 5})["ok"])
        self.assertFalse(self.post("/api/profiles", {"name": "a\nb"})["ok"])
        self.assertTrue(self.post("/api/profiles", {"name": "Gast"})["ok"])

    # Befund 13 / 12
    def test_replay_rejects_bad_limit_without_switching_state(self):
        before = self.snapshot()
        r = self.post("/api/debug/replay_log", {"log": server._game_log_path.name, "limit": "abc"})
        self.assertFalse(r["ok"])
        self.assertEqual(self.snapshot(), before)

    # Befund 15
    def test_new_game_refused_while_ai_search_holds_the_lock(self):
        before = self.snapshot()
        self.assertTrue(server._ai_lock.acquire(blocking=False))
        try:
            r = self.post("/api/new_game", {"names": ["X", "Y"], "seed": 9})
        finally:
            server._ai_lock.release()
        self.assertFalse(r["ok"])
        self.assertEqual(self.snapshot(), before)

    # Review 2026-12-28 M5: jede aendernde Route nimmt die gemeinsame Sperre
    def test_every_changing_route_holds_the_lock(self):
        class Recorder:
            entered = 0

            def __enter__(self):
                self.entered += 1

            def __exit__(self, *_):
                return False

            def acquire(self, blocking=True):
                self.entered += 1
                return False
        read_only = {"/api/profiles", "/api/ai/last_log"}  # legt ein Profil bzw. eine Datei an, die Partie bleibt gleich
        lock, unlocked, checked = server._ai_lock, [], 0
        for rule in list(server.app.url_map.iter_rules()):
            if "POST" not in rule.methods or rule.arguments or rule.rule in read_only:
                continue
            server._ai_lock = Recorder()
            checked += 1
            try:
                self.client.post(rule.rule, json={})
                if not server._ai_lock.entered:
                    unlocked.append(rule.rule)
            finally:
                server._ai_lock = lock
        self.assertEqual(unlocked, [])
        self.assertGreaterEqual(checked, 20)

    def test_two_simultaneous_end_scorings_rate_once(self):
        class Finished:
            def __getattr__(self, name):
                return getattr(game, name)

            def phase(self):
                return "end"

            def end_scoring_json(self):
                return "{}"
        game, apply = server._rust, server._apply_elo_for_finished_game
        calls, codes = [], []

        def slow_rating(_state):
            calls.append(1)
            time.sleep(0.3)
            return {"0": None, "1": None, "note": None}
        server._rust, server._game_rated = Finished(), False
        server._apply_elo_for_finished_game = slow_rating
        try:
            threads = [threading.Thread(target=lambda: codes.append(
                server.app.test_client().post("/api/end_scoring", json={}).status_code)) for _ in range(2)]
            for t in threads:
                t.start()
            for t in threads:
                t.join(20)
        finally:
            server._rust, server._apply_elo_for_finished_game = game, apply
        self.assertEqual((len(calls), codes), (1, [200, 200]))

    # Review 2026-12-28 M4: Coach-Stufe erst waehrend der Partie eingeschaltet
    def test_coach_feedback_counts_as_help(self):
        self.assertFalse(server._hints_used_this_game)
        self.assertTrue(self.post("/api/teacher/config", {"level": 3})["ok"])
        self.assertFalse(server._hints_used_this_game, "Umschalten allein ist noch keine Hilfe")
        analysis = {"moves": [{"type": "stone", "description": "x", "mcts_q": 0.5}]}
        try:
            with unittest.mock.patch.object(server, "_teacher_move_key", return_value="k"):
                self.assertIsNotNone(server._teacher_feedback_from_snapshot(analysis, "stone", "k"))
            self.assertTrue(server._hints_used_this_game)
        finally:
            self.post("/api/teacher/config", {"level": 0})

    def test_log_name_collision_gets_a_suffix(self):
        a = server._create_unique_log("game_same_seed1", ["# a"])
        b = server._create_unique_log("game_same_seed1", ["# b"])
        self.assertNotEqual(a, b)
        self.assertEqual(a.read_text(encoding="utf-8"), "# a\n")

    # Befund 9
    def _place_start_tiles(self):
        for _ in range(2):
            vm = server._rust_state().get("valid_moves", [])
            self.assertEqual(vm[0].get("type"), "start_tile_pending")
            server._rust.ai_start_tile_json(vm[0]["player"], 10)
        self.assertTrue(server._rust.both_start_placed())

    def test_start_tile_only_for_the_pending_player(self):
        vm = server._rust_state()["valid_moves"]
        wrong = 1 - vm[0]["player"]
        r = self.post("/api/move/start_tile", {"player": wrong, "tile_id": 0, "slot_row": 1, "slot_col": 1})
        self.assertFalse(r["ok"])
        self.assertIn("nicht dran", r["error"])

    def test_drafting_move_refused_when_ai_is_to_move(self):
        self._place_start_tiles()
        server._ai_player = server._rust.current_player()
        try:
            for url in ("/api/move/stone", "/api/move/dome", "/api/move/bonus_chip",
                        "/api/move/dome_stack_peek", "/api/move/pass"):
                r = self.post(url, {})
                self.assertFalse(r["ok"], url)
                self.assertIn("KI ist am Zug", r["error"], url)
        finally:
            server._ai_player = None

    # par.10.7 (PREREG_entity_search_generations.md): Anzeige-JSON je Sitz
    def test_view_follows_the_human_seat(self):
        self._place_start_tiles()
        cp = server._rust.current_player()
        r = self.post("/api/move/dome_stack_peek", {})
        self.assertTrue(r["ok"], r)
        drawn = r["state"]["pending_stack_draw"]
        self.assertEqual(len(drawn), 1)
        self.assertTrue(drawn[0].get("hidden"), "Ziehender vor dem Aufhoeren: nur Rueckseite")
        # Der Ziehende als KI-Sitz: der Mensch (anderer Sitz) sieht nur Typen,
        # keine Zugliste und keine Identitaet unaufgedeckter Chips.
        server._ai_player = cp
        try:
            self.assertEqual(server._view_seat(), 1 - cp)
            v = server._rust_view_state()
            for t in v["pending_stack_draw"]:
                self.assertEqual(set(t), {"hidden", "type"})
            self.assertEqual(v["valid_moves"], [])
            hidden_chips = [f for f in v["factories"] if f["bonus_chip"] and not f["chip_revealed"]]
            for f in hidden_chips:
                self.assertEqual(f["bonus_chip"], {"hidden": True})
            full = server._rust_state()
            self.assertIn("spaces", full["pending_stack_draw"][0], "state_json bleibt vollstaendig")
        finally:
            server._ai_player = None

    # Befunde 9 / 10 / 11
    def test_tiling_player_checks(self):
        with server.app.test_request_context():
            for body in ({}, {"player": "x"}, {"player": 5}, {"player": float("inf")}):
                pi, e = server._tiling_player(body)
                self.assertIsNone(pi, body)
                self.assertFalse(e[0].get_json()["ok"], body)
            server._ai_player = 1
            try:
                pi, e = server._tiling_player({"player": 1})
                self.assertIsNone(pi)
            finally:
                server._ai_player = None
            rnd = server._rust_state().get("round")
            server._tiling_ended.add((rnd, 0))
            pi, e = server._tiling_player({"player": 0})
            self.assertIsNone(pi)
            self.assertIn("bereits beendet", e[0].get_json()["error"])
            pi, e = server._tiling_player({"player": 1})
            self.assertEqual(pi, 1)

    def test_bonus_chips_bad_body_outside_tiling_is_an_error(self):
        for body in ({}, {"player": None}, {"player": 0, "pattern_row": 1, "chip_uses": "abc"}):
            r = self.post("/api/tiling/bonus_chips", body)
            self.assertFalse(r["ok"], body)


if __name__ == "__main__":
    unittest.main()
