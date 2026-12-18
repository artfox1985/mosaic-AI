# -*- coding: utf-8 -*-
"""Sonde: rechnet die Loeser-Vorschau mitten im Drafting mit der Reihen-Sperre der Vorrunde?

Frage (`evaluations/PREREG_entity_net_tiling.md` par.4i-h-9 Punkt 7): `tiled_max_row` wird nur
beim Uebergang Drafting -> Tiling auf -1 gesetzt (`engine/src/game.rs`, `check_phase_transition`)
und steht im Drafting der Folgerunde noch auf dem Stand des letzten Tilings. `chippable_rows`
(`engine/src/tiling_solver.rs`) sperrt damit Reihen fuer Chips, die am echten Rundenende wieder
frei sind. Betroffen waeren `estimated_score` (2 Werte) und die Tiling-Projektion (90 Werte).

Messung je Drafting-Zustand der Val-Dateien:
* Vorschau "wie sie ist": Zustand durch die Engine (`state_json_to_exact_json`,
  `tiling_projection_values_from_json`), `tiled_max_row` aus dem Record.
* Vorschau "zurueckgesetzt": derselbe Zustand, `tiled_max_row` beider Spieler auf -1.
Gezaehlt wird, wie oft sich die beiden unterscheiden und um wie viel.

Gerechnet wird nur an EXPONIERTEN Zustaenden (mindestens ein Spieler mit Sperre > -1 UND Chips);
an jedem `--control-every`-ten nicht exponierten Zustand laeuft dieselbe Rechnung als Kontrolle
(Erwartung: keine Abweichung, weil `chippable_rows` ohne Chips sofort leer zurueckkehrt).

Aufruf (ohne Pipe, Fortschritt je Datei):
    python -X utf8 -u tools/probes/stale_tiling_lock_in_solver_preview.py
"""
from __future__ import annotations

import argparse
import copy
import json
import os
import pathlib
import sys
import time
from collections import Counter, defaultdict

_ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "tools"))
sys.path.insert(0, str(_ROOT / "engine" / "py"))
import mosaic_rust  # noqa: E402

from corpus_io import load_records  # noqa: E402

PROJECTION_PER_PLAYER = 45  # 36 Zellen + 9 Slots je Spieler, Reihenfolge: am Zug, dann Gegner


def read_file_list(path: str) -> list[str]:
    with open(path, encoding="utf-8") as f:
        return [ln.strip() for ln in f if ln.strip() and not ln.startswith("#")]


def preview(state: dict) -> tuple[list[int], list[float]]:
    """(`estimated_score` je Spieler-Index, 90 Projektionswerte) ueber die Engine."""
    raw = json.dumps(state)
    exact = json.loads(mosaic_rust.state_json_to_exact_json(raw, 0))
    est = [int(p["estimated_score"]) for p in exact["players"]]
    proj = list(mosaic_rust.tiling_projection_values_from_json(raw))
    return est, proj


def rows_behind_lock(player: dict) -> int:
    """Angefangene, nicht volle Musterreihen oberhalb der Sperre (Index < `tiled_max_row`)."""
    lock = int(player.get("tiled_max_row", -1))
    n = 0
    for row in player["pattern_lines"]:
        tiles = len(row["tiles"])
        if 0 < tiles < int(row["capacity"]) and int(row["index"]) < lock:
            n += 1
    return n


def exposed(state: dict) -> bool:
    return any(int(p.get("tiled_max_row", -1)) > -1 and p.get("bonus_chips") for p in state["players"])


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--file-list", default="data/window_entity_g3_val.txt")
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--max-files", type=int, default=0, help="0 = alle Dateien der Liste")
    ap.add_argument("--control-every", type=int, default=20)
    ap.add_argument("--runtime-note", default="",
                    help="Lastbedingung des Laufs, z.B. 'GEBREMST: GPU-Training daneben'")
    ap.add_argument("--out", default="evaluations/artifacts/stale_tiling_lock_in_solver_preview.json")
    args = ap.parse_args()

    t0 = time.perf_counter()
    c0 = time.process_time()
    files = read_file_list(args.file_list)
    if args.max_files > 0:
        files = files[: args.max_files]

    per_round: dict[int, Counter] = defaultdict(Counter)
    est_delta = Counter()  # Punkte "zurueckgesetzt" minus "wie sie ist", je Spieler-Zustand mit Abweichung
    cells_delta = Counter()  # Zahl abweichender Projektionswerte je Zustand mit Abweichung
    control = Counter()
    stored_mismatch = 0
    examples: list[dict] = []
    not_exposed_seen = 0

    for fi, name in enumerate(files):
        records = load_records(os.path.join(args.data_dir, name))
        for rec in records:
            state = rec["state"]
            if state.get("phase") != "drafting":
                continue
            rnd = int(state["round"])
            c = per_round[rnd]
            c["states"] += 1
            if any(int(p.get("tiled_max_row", -1)) > -1 for p in state["players"]):
                c["states_with_lock"] += 1
            is_exposed = exposed(state)
            if not is_exposed:
                not_exposed_seen += 1
                if not_exposed_seen % args.control_every != 0:
                    continue
            reset = copy.deepcopy(state)
            for p in reset["players"]:
                p["tiled_max_row"] = -1
            est_a, proj_a = preview(state)
            est_b, proj_b = preview(reset)
            diff_est = [b - a for a, b in zip(est_a, est_b)]
            diff_cells = sum(1 for a, b in zip(proj_a, proj_b) if a != b)
            if not is_exposed:
                control["states"] += 1
                control["states_differ"] += int(any(diff_est) or diff_cells > 0)
                continue
            stored = [int(p["estimated_score"]) for p in state["players"]]
            stored_mismatch += int(stored != est_a)
            c["exposed"] += 1
            if any(rows_behind_lock(p) > 0 and p.get("bonus_chips") for p in state["players"]):
                c["exposed_with_row_behind_lock"] += 1
            if any(diff_est):
                c["est_differs"] += 1
            if diff_cells > 0:
                c["projection_differs"] += 1
                cells_delta[diff_cells] += 1
            # Eigene Projektion = die 45 Werte des Spielers am Zug (Kennzahl von Schritt A).
            if any(a != b for a, b in zip(proj_a[:PROJECTION_PER_PLAYER], proj_b[:PROJECTION_PER_PLAYER])):
                c["own_projection_differs"] += 1
            if any(diff_est) or diff_cells > 0:
                c["any_differs"] += 1
                for d in diff_est:
                    if d != 0:
                        est_delta[d] += 1
                if len(examples) < 5:
                    examples.append({
                        "file": name,
                        "game_id": rec.get("game_id"),
                        "round": rnd,
                        "tiled_max_row": [int(p.get("tiled_max_row", -1)) for p in state["players"]],
                        "chips": [len(p.get("bonus_chips") or []) for p in state["players"]],
                        "estimated_score_as_is": est_a,
                        "estimated_score_reset": est_b,
                        "projection_values_differing": diff_cells,
                    })
        done = sum(c["states"] for c in per_round.values())
        hit = sum(c["any_differs"] for c in per_round.values())
        print(f"[{fi + 1}/{len(files)}] {name}: Drafting-Zustaende {done}, abweichend {hit}, "
              f"{time.perf_counter() - t0:.0f} s", flush=True)

    total = Counter()
    for c in per_round.values():
        total.update(c)
    wall = time.perf_counter() - t0
    out = {
        "frage": "Loeser-Vorschau im Drafting mit stehengebliebenem tiled_max_row gegen zurueckgesetzt (-1)",
        "grundmenge": "Drafting-Records der Dateiliste, Einheit Zustand (ein Record)",
        "file_list": args.file_list,
        "files": len(files),
        "control_every": args.control_every,
        "total": dict(total),
        "per_round": {str(r): dict(per_round[r]) for r in sorted(per_round)},
        "estimated_score_delta_points": {str(k): v for k, v in sorted(est_delta.items())},
        "projection_values_differing_hist": {str(k): v for k, v in sorted(cells_delta.items())},
        "control_not_exposed": dict(control),
        "stored_vs_recomputed_mismatch": stored_mismatch,
        "examples": examples,
        "laufzeit": {
            "wanduhr_s": round(wall, 1),
            "cpu_s": round(time.process_time() - c0, 1),
            "threads": 1,
            "s_je_partie": None,
            "s_je_zustand": round(wall / max(1, total["states"]), 5),
            "hinweis": args.runtime_note,
        },
    }
    pathlib.Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    with open(args.out, "w", encoding="utf-8") as f:
        json.dump(out, f, ensure_ascii=False, indent=2)
    print(json.dumps({k: out[k] for k in ("total", "per_round", "estimated_score_delta_points",
                                             "control_not_exposed", "stored_vs_recomputed_mismatch",
                                             "laufzeit")}, ensure_ascii=False, indent=1), flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
