# -*- coding: utf-8 -*-
"""F4: sind nicht gewaehlte Tiling-Abschluesse besser, als das Netz glaubt? (evaluations/PREREG_tiling_choice_exploration.md)

An Tiling-Beginnen der Runden 1-4 werden Favorit F, Beinahe-Gleicher T und ein Zufalls-Abschluss R von Netz A gelegt und die
Partie mit Netz A auf beiden Seiten zu Ende gespielt (gleiche verdeckte Mischung je Seed). Netz B liest nur den erwarteten Abstand.
Ohne Engine-Umbau: `PyGame.from_state_json_exact`, `resample_hidden`, `apply_tiling*`, `ai_step_net_json`.
Rohzeilen gehen je Stellung nach <out>.rows.jsonl; ein zweiter Aufruf mit demselben --out setzt dort fort.

  python -X utf8 -u tools/probes/tiling_choice_exploration.py --positions 2500 --workers 10 \\
      --out evaluations/artifacts/tiling_choice_exploration_g4-b01.json
"""
from __future__ import annotations

import argparse
import json
import multiprocessing as mp
import os
import random
import re
import sys
import time

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
for _p in (ROOT, os.path.join(ROOT, "engine", "py"), os.path.dirname(os.path.abspath(__file__))):
    if _p not in sys.path:
        sys.path.insert(0, _p)

import position_probe_common as pc  # noqa: E402

TIE_GAP = 0.02
MAX_GAP = 0.15
BIAS_MIN = 0.02
BIAS_REFUTED_BELOW = 0.03
MAX_STEPS = 600
PLACE_RE = re.compile(r"Place\(TilingAction \{ pattern_row: (\d+), slot_row: (\d+), slot_col: (\d+), space_index: (\d+) \}\)")
CHIPS_RE = re.compile(r"Chips \{ row: (\d+), chips: \[([\d, ]*)\] \}")
_W: dict = {}


# ---------------------------------------------------------------- reine Funktionen

def parse_step(text: str) -> tuple:
    """Debug-Text eines `TilingStep` -> ("place", reihe, sr, sc, si) | ("chips", reihe, [idx]) | ("end",)."""
    if m := PLACE_RE.fullmatch(text):
        return ("place", *map(int, m.groups()))
    if m := CHIPS_RE.fullmatch(text):
        return ("chips", int(m.group(1)), [int(x) for x in m.group(2).split(",") if x.strip()])
    if text == "End":
        return ("end",)
    raise ValueError(f"unbekannter TilingStep: {text!r}")


def board_key(state: dict, pi: int) -> str:
    """Identitaet eines Abschlusses: Gitter, Musterreihen, Chips (ohne Reihenfolge), Punkte."""
    p = state["players"][pi]
    chips = sorted(json.dumps(c.get("colors") if isinstance(c, dict) else c, sort_keys=True) for c in p["bonus_chips"])
    return json.dumps([p["dome_grid"], p["pattern_lines"], chips, p["score"]], sort_keys=True)


def pick_completions(win_p: list[float], rng: random.Random) -> dict[str, int]:
    """Indizes der Abschluesse F, T, R (par.2); T und R fehlen, wenn es keinen passenden gibt."""
    fav = max(range(len(win_p)), key=lambda i: (win_p[i], -i))  # Gleichstand: der zuerst gefundene, wie S0
    rest = sorted((i for i in range(len(win_p)) if i != fav), key=lambda i: (-win_p[i], i))
    out = {"F": fav}
    if rest and win_p[fav] - win_p[rest[0]] < TIE_GAP:
        out["T"] = rest[0]
    mid = [i for i in rest if TIE_GAP <= win_p[fav] - win_p[i] <= MAX_GAP]
    if mid:
        out["R"] = rng.choice(mid)
    return out


def outcome(margin: float) -> float:
    return 1.0 if margin > 0 else 0.0 if margin < 0 else 0.5


def position_deltas(row: dict, kind: str) -> dict | None:
    """Differenzen `kind` minus F einer Stellung, gemittelt ueber die Seeds; None, wenn es `kind` nicht gibt."""
    if kind not in row["margins"]:
        return None
    other, fav = row["margins"][kind], row["margins"]["F"]
    n = len(fav)
    win = sum(outcome(a) - outcome(f) for a, f in zip(other, fav, strict=True)) / n
    return {"win": win, "margin": sum(a - f for a, f in zip(other, fav, strict=True)) / n,
            "bias_b": win - (row["wp_b"][kind] - row["wp_b"]["F"]), "bias_a": win - (row["wp_a"][kind] - row["wp_a"]["F"]),
            "pred_a": row["wp_a"][kind] - row["wp_a"]["F"], "pred_b": row["wp_b"][kind] - row["wp_b"]["F"]}


def summarize(rows: list[dict]) -> dict:
    out: dict = {"positions": len(rows)}
    for kind in ("T", "R"):
        for label, sub in [("all", rows)] + [(f"round_{r}", [x for x in rows if x["round"] == r]) for r in range(1, 5)]:
            pairs = [(d, x["file"]) for x in sub if (d := position_deltas(x, kind)) is not None]
            block = {"n": len(pairs)}
            if len({f for _, f in pairs}) >= 2:
                for key in ("win", "margin", "bias_b", "bias_a", "pred_a", "pred_b"):
                    block[key] = pc.bootstrap_mean([d[key] for d, _ in pairs], [f for _, f in pairs])
            out.setdefault(kind, {})[label] = block
    return out


def verdict(bias: tuple[float, float, float], tie_margin_low: float) -> str:
    """Leseregel par.5; `bias` = (Mittel, untere, obere CI-Grenze) von D."""
    mean, low, high = bias
    if (mean >= BIAS_MIN and low > 0) or tie_margin_low > 0:
        return "BELEGT"
    return "WIDERLEGT" if high < BIAS_REFUTED_BELOW else "UNENTSCHIEDEN"


# ---------------------------------------------------------------- Arbeit im Prozess

def init_worker(model_a: str, model_b: str, spec: str, sims: int, k_seeds: int) -> None:
    import mosaic_rust as mr
    _W.update(mr=mr, a=model_a, b=model_b, spec=spec, sims=sims, k=k_seeds)


def enumerate_completions(state_json: str, pi: int) -> dict:
    return json.loads(_W["mr"].tiling_completion_states_json(state_json, pi, None))


def lay_completion(game, pi: int, target: str) -> None:
    """Legt schrittweise genau den Abschluss `target` und beendet das Tiling von `pi`."""
    for _ in range(40):
        state_json = game.state_json_exact()
        if board_key(json.loads(state_json), pi) == target:
            game.end_tiling(pi)
            return
        items = [it for it in enumerate_completions(state_json, pi)["items"] if board_key(it["state"], pi) == target]
        if not items:
            raise RuntimeError("Ziel-Abschluss nicht mehr erreichbar")
        step = parse_step(items[0]["first_step"])
        if step[0] == "place":
            game.apply_tiling(pi, *step[1:])
        elif step[0] == "chips":
            game.apply_tiling_chips_with(pi, step[1], step[2])
        else:
            raise RuntimeError("End vor dem Ziel-Abschluss")
    raise RuntimeError("Abschluss nach 40 Schritten nicht erreicht")


def play_out(game, pi: int) -> float:
    for _ in range(MAX_STEPS):
        if game.is_over():
            game.end_scoring_json()
            s = game.scores()
            return float(s[pi] - s[1 - pi])
        if not json.loads(game.ai_step_net_json(_W["sims"], 1.5, False))["applied"]:
            raise RuntimeError(f"kein Zug in Phase {game.phase()}")
    raise RuntimeError("Partie endet nicht")


def run_position(task: dict) -> dict:
    t0, mr, pi = time.time(), _W["mr"], task["player"]
    base = {k: task[k] for k in ("key", "file", "round", "player")}
    enum = enumerate_completions(task["state_json"], pi)
    if enum["cap_hit"] or enum["budget_exhausted"] or enum["completions"] < 2:
        return {**base, "skip": "single" if enum["completions"] < 2 else "budget"}
    exact = [mr.state_json_to_exact_json(json.dumps(it["state"]), 0) for it in enum["items"]]
    win_a = [(h[1] + 1) / 2 for h in mr.net_heads_states_json_batch(exact, _W["a"])]
    picks = pick_completions(win_a, random.Random(task["seed"]))
    if len(picks) < 2:
        return {**base, "skip": "no_alternative"}
    order = list(picks)
    win_b = [(h[1] + 1) / 2 for h in mr.net_heads_states_json_batch([exact[picks[k]] for k in order], _W["b"])]
    row = {**base, "completions": enum["completions"], "wp_a": {k: win_a[picks[k]] for k in order},
           "wp_b": dict(zip(order, win_b, strict=True)), "margins": {k: [] for k in order}}
    for s in range(_W["k"]):
        seed = task["seed"] * 1000 + s
        for kind in order:
            game = mr.PyGame.from_state_json_exact(task["state_json"], seed)
            game.resample_hidden(seed)
            game.load_net(_W["a"])
            game.load_search_spec(_W["spec"])
            lay_completion(game, pi, board_key(enum["items"][picks[kind]]["state"], pi))
            row["margins"][kind].append(play_out(game, pi))
    row["seconds"] = round(time.time() - t0, 2)
    return row


# ---------------------------------------------------------------- Auswahl und Lauf

def collect_tasks(files: list[str], seed: int, limit_files: int | None) -> list[dict]:
    """Alle Tiling-Beginne der Runden 1-4, gemischt mit festem Seed (reihum abgearbeitet, bis das Ziel erreicht ist)."""
    from corpus_io import load_records
    rng = random.Random(seed)
    if limit_files:
        files = rng.sample(files, limit_files)
    tasks, seen = [], set()
    for path in files:
        for r in load_records(path):
            st = r["state"]
            if st.get("phase") != "tiling" or st["round"] > 4:
                continue
            key = f"{r['game_id']}|{r['player']}|{st['round']}"
            if key in seen:
                continue
            seen.add(key)
            tasks.append({"key": key, "file": os.path.basename(path), "round": st["round"], "player": r["player"],
                          "state_json": pc.union_state_json(r)})
    rng.shuffle(tasks)
    for i, t in enumerate(tasks):
        t["seed"] = seed + i
    return tasks


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--file-list", default="data/window_entity_g4_val.txt")
    ap.add_argument("--model-a", default="models/alphazero_g4-b01s1_leafeu.onnx")
    ap.add_argument("--model-b", default="models/alphazero_g4-b01s2_leafeu.onnx")
    ap.add_argument("--spec", default="models/g4-b01s1.spec.json")
    ap.add_argument("--sims", type=int, default=100)
    ap.add_argument("--playout-seeds", type=int, default=1)
    ap.add_argument("--positions", type=int, default=2500, help="Zielzahl Stellungen MIT Abschluss R")
    ap.add_argument("--select-seed", type=int, default=20261223)
    ap.add_argument("--limit-files", type=int, default=None)
    ap.add_argument("--workers", type=int, default=10)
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
    tasks = [t for t in collect_tasks(files, a.select_seed, a.limit_files) if t["key"] not in done]
    print(f"{len(files)} Dateien, {len(tasks)} offene Stellungen, {len(done)} schon da ({time.time() - t0:.0f} s)", flush=True)

    def with_r() -> int:
        return sum("R" in r.get("margins", {}) for r in rows)

    ctx = mp.get_context("spawn")
    with ctx.Pool(a.workers, init_worker, (a.model_a, a.model_b, a.spec, a.sims, a.playout_seeds)) as pool, \
            open(rows_path, "a", encoding="utf-8") as f:
        last = time.time()
        # Reihenfolge-treu (`imap`): die Stichprobe haengt nicht davon ab, welche Stellung schnell fertig ist
        for r in pool.imap(run_position, tasks if with_r() < a.positions else []):
            rows.append(r)
            f.write(json.dumps(r) + "\n")
            f.flush()
            if time.time() - last > 20:
                last = time.time()
                print(f"  {with_r()}/{a.positions} Stellungen mit R, {len(rows)} gesehen, {last - t0:.0f} s", flush=True)
            if with_r() >= a.positions:
                pool.terminate()
                break
    played = [r for r in rows if "margins" in r]
    summary = summarize(played)
    d, tie = summary["R"]["all"].get("bias_b"), summary["T"]["all"].get("margin")
    skips = {s: sum(r.get("skip") == s for r in rows) for s in ("single", "budget", "no_alternative")}
    playouts = sum(len(v) for r in played for v in r["margins"].values())
    result = {"prereg": "evaluations/PREREG_tiling_choice_exploration.md", "config": config, "seen": len(rows), "skips": skips,
              "summary": summary, "playouts": playouts, "position_seconds_sum": round(sum(r["seconds"] for r in played), 1),
              "verdict": verdict((d["mean"], *d["ci95"]), tie["ci95"][0]) if d and tie else None,
              "laufzeit": {"wanduhr_s": round(time.time() - t0, 1), "cpu_s": None, "threads": a.workers, "gebremst": a.throttled,
                           "s_je_partie": round((time.time() - t0) / max(1, playouts), 3)}}
    with open(a.out, "w", encoding="utf-8") as f:
        json.dump(result, f, indent=1, ensure_ascii=False)
    print(json.dumps({k: result[k] for k in ("seen", "skips", "playouts", "position_seconds_sum", "laufzeit")}), flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
