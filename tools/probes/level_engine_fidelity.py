# -*- coding: utf-8 -*-
"""Spielt eine Stufe in der lebenden Engine dieselbe Partie wie frueher ganz in der eingefrorenen? (PREREG_difficulty_levels.md par.26)

    python -X utf8 tools/probes/level_engine_fidelity.py --level 4 --seed 77

Arm `server`: Partie ueber die HTTP-Endpunkte, die lebende Engine fuehrt, die des Netzes nennt die Zuege. Arm `frozen`: die ganze
Partie in der Engine des Netzes, KI-Zuege ueber `PyGame.ai_step_net_json` bzw. `LevelPlayer` (Stand vor dem Umbau). Beide
Arme laufen nacheinander in eigenen Prozessen. Auf Sitz 0 spielt der Champion ohne Suche als Ersatz fuer den Menschen. Verglichen
wird die Stellung nach jedem vollstaendigen Zug, ohne Log und ohne die Schalter der Teilzuege. Danach stellt der Server die
Partie aus ihrem Log wieder her (`resume_ok`). Exit 1 bei jeder Abweichung. Eigene Profil- und Logdateien.
"""
from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
os.chdir(ROOT)
sys.path.insert(0, str(ROOT))
sys.stdout.reconfigure(encoding="utf-8")
AI, HUMAN = 1, 0
IGNORED = ("log", "log_exact", "scoring_confirmed", "stack_stop_node_exact", "extended_action_nodes_exact")


def position(game) -> dict:
    return {k: v for k, v in json.loads(game.state_json_exact()).items() if k not in IGNORED}


def play(arm: str, level_id: int, seed: int, tmp: Path) -> dict:
    os.environ["MOSAIC_PROFILES_PATH"] = str(tmp / "profiles.json")
    import champion_gui_spec as cgs
    import difficulty_levels as dl
    import play_engine
    import server  # setzt die Umgebung des Champions, in beiden Armen gleich
    from level_player import C_PUCT, LevelPlayer, temp_spec_file
    server.LOG_DIR = tmp
    live, models, champion = server._mr, server.MODELS_DIR, server._CHAMPION_MODEL
    champion_net = server._champion_onnx_path(champion)
    level = dl.get_level(level_id)
    client = server.app.test_client()

    def post(url, body=None):
        r = client.post(url, json=body or {}).get_json()
        assert r["ok"], (url, r)
        return r

    def new_player(level, module, spec, sims):
        with temp_spec_file(spec) as path:
            engine = play_engine.engine_for(dl.model_name(level, champion), models, live)
            return LevelPlayer(engine, dl.level_net_path(level, models, champion_net), path, sims, seed, module)

    if arm == "server":
        post("/api/new_game", {"names": ["A", "B"], "seed": seed, "first_player": 0, "ai_enabled": True, "level": level_id})
        game, module = server._rust, live
        start, move = (lambda: post("/api/ai/start_tile")), (lambda: post("/api/ai/move"))
    else:
        module = play_engine.engine_for(dl.model_name(level, champion), models, live)
        spec = dl.level_spec(level, models, champion)
        game = module.PyGame(("A", "B"), first_player=0, seed=seed)
        game.load_net(str(dl.level_net_path(level, models, champion_net)))
        with temp_spec_file(spec) as path:
            game.load_search_spec(path)
        player = new_player(level, module, spec, level.sims or dl.FULL_SIMS)

        def start():
            player.place_start_tile(game, AI)

        def move():
            if game.phase() == "drafting" and level.sims == 0:
                player.step(game)
                return
            sims = cgs.arena_sims(json.loads(game.state_json()), spec, level.sims or dl.FULL_SIMS)
            assert json.loads(game.ai_step_net_json(sims, C_PUCT, True))["applied"]

    third = dl.get_level(3)
    human = new_player(third, module, dl.level_spec(third, models, champion), dl.FULL_SIMS)
    human._seed = seed + 10**6
    start()  # Nicht-Startspieler zuerst
    human.place_start_tile(game, HUMAN)
    positions, seconds = [position(game)], []
    while not game.is_over():
        phase = game.phase()
        if game.current_player() == AI:
            t = time.time()
            move()
            if phase == "drafting":
                seconds.append(time.time() - t)
        elif phase == "drafting":
            human.step(game)
        else:
            human.tiling_step(game)
        now = position(game)
        if not any((now.get("pending_stage") or {}).values()):
            positions.append(now)
    out = {"positions": positions, "scores": game.scores(), "ai_drafting_s": sum(seconds)}
    if arm == "server":
        history = client.get("/api/ai/debug_history").get_json()["history"]
        out["debug_searches"] = sum(1 for h in history if "decision" in h)
        server._flush_game_log()
        post("/api/debug/replay_log", {"log": server._game_log_path.name})
        resumed = position(server._rust)
        # Wer nach Partieende "am Zug" steht, haengt nur davon ab, wer zuletzt das Legen beendet hat.
        out["resume_fields"] = [k for k in resumed if resumed[k] != positions[-1].get(k) and k != "current_player"]
        out["resume_ok"] = not out["resume_fields"]
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--level", type=int, choices=range(2, 7), required=True)
    ap.add_argument("--seed", type=int, default=77)
    ap.add_argument("--arm", choices=("server", "frozen"), help="intern: nur diesen Arm spielen")
    ap.add_argument("--dir", help="intern: Ordner der Zwischenergebnisse")
    a = ap.parse_args()
    if a.arm:
        result = play(a.arm, a.level, a.seed, Path(a.dir))
        Path(a.dir, f"{a.arm}.json").write_text(json.dumps(result), encoding="utf-8")
        return 0
    with tempfile.TemporaryDirectory(prefix="level_engine_") as d:
        arms = {}
        for arm in ("frozen", "server"):
            subprocess.run([sys.executable, "-X", "utf8", __file__, "--level", str(a.level), "--seed", str(a.seed), "--arm", arm,
                            "--dir", d], check=True, stdout=subprocess.DEVNULL)
            arms[arm] = json.loads(Path(d, f"{arm}.json").read_text(encoding="utf-8"))
    old, new = arms["frozen"], arms["server"]
    first = next((i for i, (x, y) in enumerate(zip(old["positions"], new["positions"])) if x != y), None)
    same = first is None and len(old["positions"]) == len(new["positions"])
    print(json.dumps({"level": a.level, "seed": a.seed, "positions": len(new["positions"]), "same": same, "first_difference": first,
                      "scores": new["scores"], "resume_ok": new["resume_ok"], "resume_fields": new["resume_fields"], "debug_searches": new["debug_searches"],
                      "ai_drafting_s": {k: round(v["ai_drafting_s"], 1) for k, v in arms.items()}}), flush=True)
    if first is not None:
        x, y = old["positions"][first], new["positions"][first]
        print("  abweichende Felder:", [k for k in x if x[k] != y.get(k)], flush=True)
    return 0 if same and new["resume_ok"] else 1


if __name__ == "__main__":
    sys.exit(main())
