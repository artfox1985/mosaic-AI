# -*- coding: utf-8 -*-
"""Entdeckung: sind Zuege und Runden-Plaene, die das Netz verwirft, besser, als es glaubt? (evaluations/PREREG_route_discovery.md)

Modus `move`: an Haupt-Entscheiden des Nehmens wird der Suchzug F gegen zwei von der Suche nie besuchte Zuege gespielt
(Zr gleichverteilt gezogen, Zb der mit dem besten Netzwert nach dem Zug). Modus `plan`: ab der ersten Entscheidung einer
Runde haelt der Spieler eine fremde Zielspalte die ganze Runde durch (P), gegen normales Weiterspielen (F).
Danach spielt Netz A auf beiden Seiten zu Ende, je Stellung zwei Mischungen, alle Zweige mit derselben. Netz B liest nur.
Ohne Engine-Umbau. Rohzeilen nach <out>.rows.jsonl; derselbe Aufruf setzt dort fort.

  python -X utf8 -u tools/probes/route_discovery.py --mode move --positions 2000 --workers 8 --out evaluations/artifacts/x.json
"""
from __future__ import annotations

import argparse
import json
import multiprocessing as mp
import os
import random
import sys
import time

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
for _p in (ROOT, os.path.join(ROOT, "engine", "py"), os.path.dirname(os.path.abspath(__file__))):
    if _p not in sys.path:
        sys.path.insert(0, _p)

import position_probe_common as pc  # noqa: E402
import tiling_choice_exploration as tce  # noqa: E402

MOVE_TYPES = ("stone", "dome_display")
PLAN_SLACK = 0.15
BIAS_MIN = 0.02
BIAS_REFUTED_BELOW = 0.03
REPEAT_MIN = 0.05
MAX_STEPS = 600
MAX_PER_GAME = 8
KINDS = {"move": ("Zb", "Zr"), "plan": ("P",)}
_W: dict = {}


# ---------------------------------------------------------------- reine Funktionen

def column_targets(player: dict, col: int) -> dict[int, str | None]:
    """Offene Zellen der Spalte: Reihe -> verlangte Farbe (None = Joker, jede Farbe). Ohne Kuppelplatte kein Ziel."""
    out: dict[int, str | None] = {}
    for row in range(6):
        tile = player["dome_grid"][row // 2][col // 2]
        if tile is None:
            continue
        space = tile["spaces"][(row % 2) * 2 + col % 2]
        if space["filled"] is None and not space["locked"]:
            out[row] = space["color"]
    return out


def conforms(action: dict, targets: dict[int, str | None]) -> bool:
    if action["type"] != "stone" or action["row"] not in targets:
        return False
    return targets[action["row"]] in (None, action["color"])


def pick_plan_column(player: dict, children: list[dict], rng: random.Random) -> int | None:
    """Fremde Zielspalte: gleichverteilt aus den baubaren, OHNE die, auf die der Prior am meisten Masse legt."""
    mass = {}
    for col in range(6):
        targets = column_targets(player, col)
        fit = [c for c in children if conforms(c["action"], targets)]
        if len(targets) >= 2 and len({c["action"]["row"] for c in fit}) >= 2:
            mass[col] = sum(c["prior"] for c in fit)
    if len(mass) < 2:
        return None
    own = max(mass, key=lambda c: (mass[c], -c))
    return rng.choice([c for c in sorted(mass) if c != own])


def pick_plan_move(actions: list[dict], values: list[float], targets: dict[int, str | None]) -> int | None:
    """Bester passender Zug nach Netzwert, solange er hoechstens PLAN_SLACK unter dem besten Steinzug liegt."""
    fit = [i for i, a in enumerate(actions) if conforms(a, targets)]
    if not fit:
        return None
    best = max(fit, key=lambda i: (values[i], -i))
    return best if values[best] >= max(values) - PLAN_SLACK else None


def filled_in_column(player: dict, col: int) -> int:
    return sum(1 for row in range(6) if (t := player["dome_grid"][row // 2][col // 2]) is not None
               and t["spaces"][(row % 2) * 2 + col % 2]["filled"] is not None)


def win_diffs(row: dict, kind: str) -> list[float]:
    return [tce.outcome(a) - tce.outcome(f) for a, f in zip(row["margins"][kind], row["margins"]["F"], strict=True)]


def deltas(row: dict, kind: str) -> dict:
    """Differenzen kind minus F, ueber die Mischungen gemittelt; `bias_b` = Ausgang minus Erwartung von Netz B."""
    n = len(row["margins"]["F"])
    win = sum(win_diffs(row, kind)) / n
    pred = {net: sum(a - f for a, f in zip(row[net][kind], row[net]["F"], strict=True)) / n for net in ("wp_a", "wp_b")}
    margin = sum(a - f for a, f in zip(row["margins"][kind], row["margins"]["F"], strict=True)) / n
    return {"win": win, "margin": margin, "bias_b": win - pred["wp_b"], "bias_a": win - pred["wp_a"], "pred_b": pred["wp_b"]}


def repeat_values(row: dict, kind: str) -> list[float]:
    """Gewinnt kind in der einen Mischung gegen F, zaehlt die Differenz der ANDEREN (beide Richtungen, K = 2)."""
    d = win_diffs(row, kind)
    return [d[1 - i] for i in (0, 1) if d[i] > 0]


def summarize(rows: list[dict], kinds: tuple[str, ...]) -> dict:
    out: dict = {"positions": len(rows)}
    for kind in kinds:
        for label, sub in [("all", rows)] + [(f"round_{r}", [x for x in rows if x["round"] == r]) for r in range(1, 5)]:
            block: dict = {"n": len(sub)}
            if len({x["file"] for x in sub}) >= 2:
                ds, files = [deltas(x, kind) for x in sub], [x["file"] for x in sub]
                for key in ds[0]:
                    block[key] = pc.bootstrap_mean([d[key] for d in ds], files)
                rep = [(v, x["file"]) for x in sub for v in repeat_values(x, kind)]
                block["repeat"] = pc.bootstrap_mean([v for v, _ in rep], [f for _, f in rep])
            out.setdefault(kind, {})[label] = block
    return out


def verdict(bias: dict, repeat: dict) -> str:
    """Leseregel par.4 fuer einen Arm."""
    if repeat["mean"] is None:
        return "UNENTSCHIEDEN"
    if bias["mean"] >= BIAS_MIN and bias["ci95"][0] > 0:
        return "BELEGT_BREIT"
    if repeat["mean"] >= REPEAT_MIN and repeat["ci95"][0] > 0:
        return "BELEGT_PERLEN"
    if bias["ci95"][1] < BIAS_REFUTED_BELOW and repeat["ci95"][1] < REPEAT_MIN:
        return "WIDERLEGT"
    return "UNENTSCHIEDEN"


# ---------------------------------------------------------------- Arbeit im Prozess

def init_worker(model_a: str, model_b: str, spec: str, sims: int, pick_sims: int) -> None:
    import mosaic_rust as mr
    _W.update(mr=mr, a=model_a, b=model_b, spec=spec, sims=sims, pick_sims=pick_sims)
    tce._W.update(mr=mr, a=model_a, b=model_b, spec=spec, sims=sims)


def win_probs(states: list[str], model: str, pi: int) -> list[float]:
    """Siegwahrscheinlichkeit von `pi`; der Kopf spricht aus Sicht des Spielers am Zug."""
    heads = _W["mr"].net_heads_states_json_batch(states, model)
    return [(h[1] + 1) / 2 if int(h[0]) == pi else (1 - h[1]) / 2 for h in heads]


def after_states(state_json: str, actions: list[dict]) -> list[str]:
    res = pc.apply_actions(_W["mr"], [state_json] * len(actions), actions, 1)
    if bad := [r["error"] for r in res if "error" in r]:
        raise RuntimeError(bad[0])
    return [json.dumps(r["state"]) for r in res]


def new_game(state_json: str, seed: int):
    game = _W["mr"].PyGame.from_state_json_exact(state_json, seed)
    game.load_net(_W["a"])
    game.load_search_spec(_W["spec"])
    return game


def mixed_state(state_json: str, seed: int) -> str:
    game = _W["mr"].PyGame.from_state_json_exact(state_json, seed)
    game.resample_hidden(seed)
    return game.state_json_exact()


def ai_step(game) -> None:
    if not json.loads(game.ai_step_net_json(_W["sims"], 1.5, False))["applied"]:
        raise RuntimeError(f"kein Zug in Phase {game.phase()}")


def mid_move(game) -> bool:
    """Angefangener Teilzug (Drehung, Mond-Reihenfolge, Rueckgabe): `valid_moves` nennt dort evtl. noch Steinzuege, die nicht legal sind."""
    return bool(json.loads(game.state_json_exact()).get("pending_stage"))


def plan_step(game, pi: int, col: int, stats: dict) -> None:
    """Ein Schritt von `pi` unter dem Plan; ohne passenden Zug spielt das Netz normal."""
    state = json.loads(game.state_json())
    if game.phase() == "tiling":
        exact = game.state_json_exact()
        enum = tce.enumerate_completions(exact, pi)
        if enum["cap_hit"] or enum["budget_exhausted"] or not enum["items"]:
            ai_step(game)
            return
        states = [_W["mr"].state_json_to_exact_json(json.dumps(it["state"]), 0) for it in enum["items"]]
        filled = [filled_in_column(it["state"]["players"][pi], col) for it in enum["items"]]
        top = [i for i, f in enumerate(filled) if f == max(filled)]
        values = win_probs([states[i] for i in top], _W["a"], pi)
        best = top[max(range(len(top)), key=lambda k: (values[k], -k))]
        tce.lay_completion(game, pi, tce.board_key(enum["items"][best]["state"], pi))
        return
    if mid_move(game):
        ai_step(game)
        return
    actions = [{k: v for k, v in m.items() if k != "id"} for m in state["valid_moves"]]
    targets = column_targets(state["players"][pi], col)
    if any(conforms(a, targets) for a in actions):
        actions = [a for a in actions if a["type"] == "stone"]
        after = after_states(game.state_json_exact(), actions)
        i = pick_plan_move(actions, win_probs(after, _W["a"], pi), targets)
        if i is not None:
            a = actions[i]
            game.apply_stone(a["source"], a["color"], a["row"], a["factory_id"], a["moon_order"])
            stats["plan_moves"] += 1
            return
        stats["vetoed"] += 1
    stats["net_moves"] += 1
    ai_step(game)


def play_round(game, pi: int, start_round: int, col: int, held: bool) -> tuple[str, dict]:
    """Bis zum ersten Entscheid der naechsten Runde; liefert den Zustand dort."""
    stats = {"plan_moves": 0, "net_moves": 0, "vetoed": 0}
    for _ in range(MAX_STEPS):
        if game.is_over() or (game.round_number() > start_round and game.phase() == "drafting"):
            state_json = game.state_json_exact()
            stats["column_filled"] = filled_in_column(json.loads(state_json)["players"][pi], col)
            return state_json, stats
        if held and game.current_player() == pi:
            plan_step(game, pi, col, stats)
        else:
            ai_step(game)
    raise RuntimeError("Runde endet nicht")


def run_move(task: dict, report: dict, row: dict) -> dict:
    pi, rng = task["player"], random.Random(task["seed"])
    dropped = [c for c in report["children"] if c["visits"] == 0 and c["action"]["type"] in MOVE_TYPES]
    seen_ids = {c["action_id"] for c in report["children"] if c["visits"] > 0}
    dropped = [c for c in dropped if c["action_id"] not in seen_ids]
    if not dropped:
        return {**row, "skip": "no_dismissed"}
    values = win_probs(after_states(task["state_json"], [c["action"] for c in dropped]), _W["a"], pi)
    best = max(range(len(dropped)), key=lambda i: (values[i], -i))
    picks = {"F": report["chosen"], "Zb": dropped[best]["action"], "Zr": rng.choice(dropped)["action"]}
    order = list(picks)
    after = after_states(task["state_json"], [picks[k] for k in order])
    row["n_actions"], row["n_dismissed"] = report["n_actions"], len(dropped)
    row["action_type"] = {k: picks[k]["type"] for k in order}
    for name, model in (("wp_a", _W["a"]), ("wp_b", _W["b"])):
        row[name] = {k: [w] * 2 for k, w in zip(order, win_probs(after, model, pi), strict=True)}
    row["margins"] = {k: [] for k in order}
    for s in range(2):
        seed = task["seed"] * 1000 + s
        mixed = mixed_state(task["state_json"], seed)
        done: dict[str, float] = {}
        for kind in order:
            key = pc.action_key(picks[kind])
            if key not in done:
                done[key] = tce.play_out(new_game(after_states(mixed, [picks[kind]])[0], seed), pi)
            row["margins"][kind].append(done[key])
    return row


def run_plan(task: dict, report: dict, row: dict) -> dict:
    pi = task["player"]
    player = json.loads(task["state_json"])["players"][pi]
    col = pick_plan_column(player, report["children"], random.Random(task["seed"]))
    if col is None:
        return {**row, "skip": "no_plan"}
    row.update(column=col, column_before=filled_in_column(player, col), margins={"F": [], "P": []},
               wp_a={"F": [], "P": []}, wp_b={"F": [], "P": []}, stats={"F": [], "P": []})
    for s in range(2):
        seed = task["seed"] * 1000 + s
        mixed = mixed_state(task["state_json"], seed)
        for kind in ("F", "P"):
            game = new_game(mixed, seed)
            state_json, stats = play_round(game, pi, task["round"], col, kind == "P")
            row["stats"][kind].append(stats)
            for name, model in (("wp_a", _W["a"]), ("wp_b", _W["b"])):
                row[name][kind].append(win_probs([state_json], model, pi)[0])
            row["margins"][kind].append(tce.play_out(game, pi))
    return row


def run_position(task: dict) -> dict:
    t0 = time.time()
    row = {k: task[k] for k in ("key", "file", "round", "player")}
    report = json.loads(_W["mr"].net_search_root_report_states_json_batch(
        [task["state_json"]], _W["a"], _W["pick_sims"], 1.5, [task["seed"]], _W["spec"], 1)[0])
    if "error" in report:
        raise RuntimeError(report["error"])
    row = (run_move if task["mode"] == "move" else run_plan)(task, report, row)
    row["seconds"] = round(time.time() - t0, 2)
    return row


# ---------------------------------------------------------------- Auswahl und Lauf

def collect_tasks(files: list[str], mode: str, seed: int, limit_files: int | None) -> list[dict]:
    """Haupt-Entscheide (ein Steinzug ist legal) der Runden 1-4, je Partie hoechstens MAX_PER_GAME; `plan`: Rundenbeginn je Spieler."""
    from corpus_io import load_records
    rng = random.Random(seed)
    if limit_files:
        files = rng.sample(files, limit_files)
    tasks = []
    for path in files:
        by_game: dict[str, list] = {}
        seen = set()
        for i, r in enumerate(load_records(path)):
            st = r["state"]
            if not pc.is_drafting_decision(r) or st["round"] > 4 or not any(m["type"] == "stone" for m in st["valid_moves"]):
                continue
            first = (r["game_id"], r["player"], st["round"])
            if mode == "plan" and first in seen:
                continue
            seen.add(first)
            if mode == "move" and len(st["valid_moves"]) <= 16:
                continue
            by_game.setdefault(r["game_id"], []).append((i, r))
        for game_id, cand in by_game.items():
            for i, r in rng.sample(cand, min(MAX_PER_GAME, len(cand))):
                tasks.append({"mode": mode, "key": f"{game_id}|{i}", "file": os.path.basename(path), "round": r["state"]["round"],
                              "player": r["state"]["current_player"], "state_json": pc.union_state_json(r)})
    rng.shuffle(tasks)
    for i, t in enumerate(tasks):
        t["seed"] = seed + i
    return tasks


def main(kinds_by_mode: dict = KINDS, collect=collect_tasks, run=run_position) -> int:
    """`route_chain_discovery.py` nutzt denselben Ablauf mit eigenen Teilen, eigener Auswahl und eigenem Stellungslauf."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--mode", choices=tuple(kinds_by_mode), required=True)
    ap.add_argument("--file-list", default="data/window_entity_g4_val.txt")
    ap.add_argument("--model-a", default="models/alphazero_g4-b01s1_leafeu.onnx")
    ap.add_argument("--model-b", default="models/alphazero_g4-b01s2_leafeu.onnx")
    ap.add_argument("--spec", default="models/g4-b01s1.spec.json")
    ap.add_argument("--sims", type=int, default=100, help="Sims der Fortsetzungen")
    ap.add_argument("--pick-sims", type=int, default=400, help="Sims der Suche, die F bestimmt und Zuege verwirft")
    ap.add_argument("--positions", type=int, default=2000, help="Zielzahl gespielter Stellungen")
    ap.add_argument("--select-seed", type=int, default=20261225)
    ap.add_argument("--limit-files", type=int, default=None)
    ap.add_argument("--workers", type=int, default=8)
    ap.add_argument("--throttled", action="store_true", help="Lauf neben anderer Last (Laufzeit GEBREMST)")
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    pc.guard_env()
    os.environ["MOSAIC_ENTITY_NATIVE"] = "1"
    os.environ["RAYON_NUM_THREADS"] = "1"
    t0 = time.time()
    with open(a.file_list, encoding="utf-8") as f:
        names = [x.strip() for x in f if x.strip() and not x.startswith("#") and "-policy_" in x]
    files = [n if os.path.exists(n) else os.path.join("data", n) for n in names]
    config = {k: v for k, v in vars(a).items() if k not in ("workers", "throttled", "positions")}
    rows_path = a.out + ".rows.jsonl"
    rows: list[dict] = []
    if os.path.exists(rows_path):
        with open(rows_path, encoding="utf-8") as f:
            lines = [json.loads(x) for x in f]
        if lines[0]["config"] != config:
            raise SystemExit(f"{rows_path} stammt aus einer anderen Konfiguration")
        rows = lines[1:]
    else:
        with open(rows_path, "w", encoding="utf-8") as f:
            f.write(json.dumps({"config": config}) + "\n")
    done = {r["key"] for r in rows}
    tasks = [t for t in collect(files, a.mode, a.select_seed, a.limit_files) if t["key"] not in done]
    print(f"{len(files)} Dateien, {len(tasks)} offene Stellungen, {len(done)} schon da ({time.time() - t0:.0f} s)", flush=True)

    def n_played() -> int:
        return sum("margins" in r for r in rows)

    ctx = mp.get_context("spawn")
    with ctx.Pool(a.workers, init_worker, (a.model_a, a.model_b, a.spec, a.sims, a.pick_sims)) as pool, \
            open(rows_path, "a", encoding="utf-8") as f:
        last = time.time()
        # Reihenfolge-treu (`imap`): die Stichprobe haengt nicht davon ab, welche Stellung schnell fertig ist
        for r in pool.imap(run, tasks if n_played() < a.positions else []):
            rows.append(r)
            f.write(json.dumps(r) + "\n")
            f.flush()
            if time.time() - last > 20:
                last = time.time()
                print(f"  {n_played()}/{a.positions} gespielt, {len(rows)} gesehen, {last - t0:.0f} s", flush=True)
            if n_played() >= a.positions:
                pool.terminate()
                break
    played = [r for r in rows if "margins" in r]
    kinds = kinds_by_mode[a.mode]
    summary = summarize(played, kinds)
    skips = {s: sum(r.get("skip") == s for r in rows) for s in sorted({r["skip"] for r in rows if "skip" in r})}
    playouts = sum(len(v) for r in played for v in r["margins"].values())
    result = {"prereg": "evaluations/PREREG_route_discovery.md", "config": config, "seen": len(rows), "skips": skips,
              "summary": summary, "playouts": playouts, "position_seconds_sum": round(sum(r["seconds"] for r in played), 1),
              "verdict": {k: verdict(b["bias_b"], b["repeat"]) for k in kinds if "bias_b" in (b := summary[k]["all"])},
              "laufzeit": {"wanduhr_s": round(time.time() - t0, 1), "cpu_s": None, "threads": a.workers, "gebremst": a.throttled,
                           "s_je_partie": round((time.time() - t0) / max(1, playouts), 3)}}
    with open(a.out, "w", encoding="utf-8") as f:
        json.dump(result, f, indent=1, ensure_ascii=False)
    print(json.dumps({k: result[k] for k in ("seen", "skips", "playouts", "position_seconds_sum", "laufzeit")}), flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
