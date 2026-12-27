# -*- coding: utf-8 -*-
"""Spielt die Stufe 1 (`anchor_player.py`) dieselben Zuege wie der Anker im Messaufbau?

Der Messaufbau (`tools/frozen_referee_match.py`: Referee der lebenden Engine, Anker im eigenen Prozess mit eigenem Wheel)
spielt die Partie. An JEDEM Entscheid des Ankers bekommt `AnchorPlayer` dieselbe Stellung mit demselben Such-Seed in einer
Kopie der Partie; danach muessen beide Stellungen gleich sein. Der eigene Prozess laeuft ohne `MOSAIC_*`-Variablen, dieser hier
mit denen, die der Server fuer den Champion setzt.

    python -X utf8 tools/probes/anchor_player_fidelity.py --games 10
"""
from __future__ import annotations

import argparse
import json
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT), str(ROOT / "tools")]

import mosaic_rust as mr  # noqa: E402

import anchor_player as ap  # noqa: E402
import champion_gui_spec as cgs  # noqa: E402
import frozen_referee_match as frm  # noqa: E402
from spec_env import apply_spec_env  # noqa: E402

SIMS = 150
AFTER_REFILL = ("bag", "tower", "factories", "bonus_chip", "hidden_bonus", "dome", "large_factory", "moon_top", "valid_", "can_pass")


def position(state_json: str, refilled: bool) -> dict:
    """Beim Rundenwechsel zieht die Partie Zufall aus ihrem eigenen Strom: dann zaehlt, was die Spieler haben."""
    out = ap._position(state_json)
    if refilled:  # beide Felder rechnet die Engine aus der neuen Auslage
        out["players"] = [{k: v for k, v in p.items() if k not in ("cell_reachable_mask", "col_f_max")} for p in out["players"]]
    return {k: v for k, v in out.items() if not (refilled and k.startswith(AFTER_REFILL))}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--games", type=int, default=10)
    parser.add_argument("--first", type=int, default=0, help="Nummer der ersten Partie (zum Aufteilen auf Prozesse)")
    parser.add_argument("--seed", type=int, default=20264801)
    args = parser.parse_args()
    models = ROOT / "models"
    artifact = models / "frozen_heuristics" / ap.ANCHOR
    spec = str(artifact / "spec.json")
    worker = frm.WorkerProc(artifact / "venv" / "Scripts" / "python.exe", ROOT / "tools" / "frozen_champion_worker.py",
                            artifact, SIMS, ap.C_PUCT)
    champion = (models / "champion.txt").read_text(encoding="utf-8").strip()
    champion_spec = json.loads(cgs.find_champion_spec(models, champion).read_text(encoding="utf-8"))
    apply_spec_env(champion_spec, respect_existing=True)
    cgs.apply_entity_runtime_env(champion_spec)

    kinds, wrong = Counter(), 0
    for game_no in range(args.first, args.first + args.games):
        seed, side = args.seed + game_no, game_no % 2
        rg = mr.RefereeGame(("A", "B"), game_no // 2 % 2, seed, None)
        player = ap.AnchorPlayer(mr, models, SIMS, seed)
        while (status := rg.advance_to_decision(None, None, [side], None, None, SIMS)) != "game_over":
            if status == "stuck":
                raise RuntimeError("Referee steckt fest")
            before = rg.state_json()
            if status == "drafting" and rg.current_player() != side:
                choice = json.loads(mr.heuristic_arena_choice_state_json(before, SIMS, 0.3, rg.pending_search_seed(), spec))
                rg.drafting_apply_external(json.dumps(choice["action"]))
                continue
            copy = mr.PyGame.from_state_json_exact(before, seed)
            if status == "start_placement":
                placement = worker.ask_start_placement(before, side, seed)
                rg.start_placement_apply_external(json.dumps(placement))
                player.place_start_tile(copy, side)
                kind = status
            elif status == "tiling":
                rg.tiling_apply_external(json.dumps(worker.ask_tiling(before)))
                kind = player.tiling_step(copy)["type"]
            else:
                # Ein Zug kann aus mehreren Entscheiden bestehen; jeder hat im Messaufbau seinen eigenen Seed.
                round_no, seeds = rg.round_number(), []
                while True:
                    seeds.append(rg.pending_search_seed())
                    action, _ = worker.ask(rg.state_json(), seeds[-1])
                    rg.drafting_apply_external(json.dumps(action))
                    if not any((json.loads(rg.state_json()).get("pending_stage") or {}).values()):
                        break
                queue = iter(seeds)
                player.next_seed = lambda: next(queue)
                kind = player.step(copy)["type"]
                assert next(queue, None) is None and rg.round_number() == round_no
            kinds[kind] += 1
            refilled = json.loads(rg.state_json())["round"] != json.loads(before)["round"]
            if position(copy.state_json_exact(), refilled) != position(rg.state_json(), refilled):
                a, b = position(copy.state_json_exact(), refilled), position(rg.state_json(), refilled)
                fields = [f"{k}[{i}].{f}" for k in ("players",) for i in (0, 1) for f in a[k][i] if a[k][i][f] != b[k][i][f]]
                print("ABWEICHUNG", seed, kind, "Runde", rg.round_number(), [k for k in a if a[k] != b.get(k)], fields, flush=True)
                wrong += 1
        print(f"Partie {game_no + 1}: Stand {rg.scores()}, Entscheide bisher {sum(kinds.values())}, Abweichungen {wrong}", flush=True)
    worker.close()
    print(dict(kinds))
    return 1 if wrong else 0


if __name__ == "__main__":
    raise SystemExit(main())
