# -*- coding: utf-8 -*-
"""Spielt eine Schwierigkeitsstufe im Server denselben Gegner wie in der Arena? (PREREG_difficulty_levels.md par.22)

    python -X utf8 tools/probes/level_server_fidelity.py --mode server --level 4 --out a.json
    python -X utf8 tools/probes/level_server_fidelity.py --mode clean  --level 4 --out b.json    # Dateien vergleichen

`server` spielt ueber die HTTP-Endpunkte (Umgebung des Champions gesetzt), `clean` in einem Prozess ohne MOSAIC_*-Knoepfe mit
den Spec-DATEIEN der Arenen, unabhaengig von `difficulty_levels.py`. Der Sitz des Menschen spielt die Heuristik. Die Ausgabe
traegt je Schritt den Hash des vollstaendigen Zustands. `control` laesst im Server `isolate_from_environment` weg: bei
Stufe 4 muss das abweichen, sonst misst der Vergleich nichts. Eigene Profil- und Logdateien, die echten bleiben unberuehrt.
"""
import argparse
import hashlib
import json
import os
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
os.chdir(ROOT)
sys.path.insert(0, str(ROOT))
sys.stdout.reconfigure(encoding="utf-8")

ARENA = "evaluations/artifacts/level_nosearch_specs/"
TESSA = "models/frozen_champions/v35-b16/"
SUMSI_NET = "models/alphazero_g4-b20s2_leafeu.onnx"
REFERENCE = {  # Stufe -> (Netz, Spec-Datei, Suchmenge)
    2: (TESSA + "model.onnx", ARENA + "v35-b16_nosearch.spec.json", 0),
    3: (SUMSI_NET, ARENA + "g4-b20s2-env00_nosearch.spec.json", 0),
    4: (TESSA + "model.onnx", TESSA + "spec.json", 400),
    5: (SUMSI_NET, ARENA + "g4-b19s1-env00_sims25.spec.json", 25),
    6: (SUMSI_NET, "models/g4-b20s2_leafeu.spec.json", 400),
}


def server_side(level, seed, control):
    tmp = Path(tempfile.mkdtemp(prefix="level_fidelity_"))
    os.environ["MOSAIC_PROFILES_PATH"] = str(tmp / "profiles.json")
    import difficulty_levels
    import server
    server.LOG_DIR = tmp
    if control:
        difficulty_levels.isolate_from_environment = lambda spec, champion_spec: dict(spec)
    client = server.app.test_client()
    r = client.post("/api/new_game", json={"names": ["A", "B"], "seed": seed, "first_player": 0, "ai_enabled": True,
                                           "level": level}).get_json()
    assert r["ok"], r
    return (server._rust, lambda: client.post("/api/ai/start_tile").get_json()["ok"],
            lambda: client.post("/api/ai/move").get_json()["ok"])


def clean_side(level, seed):
    knobs = [k for k in os.environ if k.startswith("MOSAIC_")]
    assert not knobs, f"Umgebung nicht sauber: {knobs}"
    os.environ["MOSAIC_ENTITY_NATIVE"] = "1"  # wie die Arenen
    import champion_gui_spec as cgs
    import level_player
    import mosaic_rust as mr
    game = mr.PyGame(("A", "B"), first_player=0, seed=seed)
    game.set_stack_stop_node(0, True)  # wie `new_game` fuer den Menschen-Sitz
    game.set_stack_stop_node(1, False)
    if level == 1:
        return game, lambda: bool(game.ai_start_tile_json(1)), lambda: json.loads(game.ai_step_json(150, True))["applied"]
    net, spec_file, sims = REFERENCE[level]
    spec = json.loads(Path(spec_file).read_text(encoding="utf-8"))
    game.load_net(net)
    game.load_search_spec(spec_file)
    player = level_player.LevelPlayer(mr, net, spec_file, sims or 400, game.seed())

    def move():
        if game.phase() == "drafting" and sims == 0:
            return bool(player.step(game))
        budget = cgs.arena_sims(json.loads(game.state_json()), spec, sims or 400)
        return json.loads(game.ai_step_net_json(budget, 1.5, True))["applied"]
    return game, lambda: bool(player.place_start_tile(game, 1)), move


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--mode", choices=("server", "clean", "control"), required=True)
    ap.add_argument("--level", type=int, choices=range(1, 7), required=True)
    ap.add_argument("--seed", type=int, default=None, help="Default 4242 + Stufe")
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    seed = 4242 + a.level if a.seed is None else a.seed
    t0 = time.time()
    game, start, move = clean_side(a.level, seed) if a.mode == "clean" else server_side(a.level, seed, a.mode == "control")
    import mosaic_rust as mr
    human = mr.FrozenWorkerEngine(None, None, True)
    trace, drafting = [], []

    def snap():
        state = json.dumps(json.loads(game.state_json_exact()), sort_keys=True)
        trace.append([game.phase(), game.current_player(), hashlib.sha256(state.encode()).hexdigest()])

    while not game.both_start_placed():
        if json.loads(game.state_json())["valid_moves"][0]["player"] == 1:
            assert start()
        else:
            p = json.loads(human.start_placement(game.state_json_exact(), 0, seed, 1))
            game.apply_start_tile(0, p["tile_id"], p["row"], p["col"], p["rot"])
        snap()
    while game.phase() in ("drafting", "tiling"):
        if game.current_player() == 1:
            t, phase = time.time(), game.phase()
            assert move()
            if phase == "drafting":
                drafting.append(time.time() - t)
        else:
            assert json.loads(game.ai_step_json(20, False))["applied"]
        snap()
    Path(a.out).write_text(json.dumps(trace), encoding="utf-8")
    print(f"{a.mode} Stufe {a.level}: {len(trace)} Schritte, {len(drafting)} KI-Drafting-Zuege, "
          f"{sum(drafting) / len(drafting):.3f} s je Zug (max {max(drafting):.2f}), Stand {game.scores()}, "
          f"{time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    main()
