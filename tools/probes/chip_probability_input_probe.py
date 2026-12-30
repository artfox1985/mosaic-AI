# -*- coding: utf-8 -*-
"""Versteht das Netz Wahrscheinlichkeiten statt einer Plaettchenfarbe? (`evaluations/PREREG_bonus_chip_luck_correction.md` par.5)

Je Stellung mit einem offenen Bonusplaettchen wird dessen Farbsatz durch jeden ersetzt, der dort nach dem Wissen vor dem
Aufdecken haette liegen koennen (Tausch mit einem verdeckten Plaettchen, die Menge bleibt gleich). Der nach Haeufigkeit
gewichtete Durchschnitt der EINGAENGE ist der Eingang mit Wahrscheinlichkeiten. Verglichen wird, nur Netz ohne Suche:

- `soft`:  Abstand der Antwort auf diesen Eingang vom gewichteten Durchschnitt der Einzelantworten,
- `guess`: mittlerer Abstand der Einzelantworten von demselben Durchschnitt, also der Fehler einer geratenen Farbe.

Zwei Arme: `open` (Plaettchen liegt offen) und `hand` (der Ziehende hat es eben genommen). Gegenprobe: der Wert der
unveraenderten Stellung muss dem Einzelblick der Engine gleichen, sonst Ende mit Code 1.

Aufruf:
    python -X utf8 -u tools/probes/chip_probability_input_probe.py --out evaluations/artifacts/chip_probability_input_probe.json
        [--per-round 100] [--threads 10] [--seed 20261231]
"""
from __future__ import annotations

import argparse
import collections
import copy
import importlib.metadata
import json
import os
import pathlib
import sys
import time

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
for _path in (ROOT, ROOT / "engine" / "py", ROOT / "tools", ROOT / "tools" / "probes"):
    if str(_path) not in sys.path:
        sys.path.insert(0, str(_path))

from factory_permutation_probe import ratio_ci  # noqa: E402

MODELS = ("models/alphazero_g4-b20s2_leafeu.onnx", "models/alphazero_g4-b20s1_leafeu.onnx")
SPEC = "models/g4-b20_r5exact0.spec.json"
RECIPE = "models/entity_g4_train_late.recipe.json"
FEATURE_ENV = ("MOSAIC_FEATURES_FROM_RUST", "MOSAIC_MARGIN_NOW_BOOKED", "MOSAIC_CHIP_MEMORY_FEATURES", "MOSAIC_NO_SOLVER_INPUTS",
               "MOSAIC_FEATURE_FORMULA", "MOSAIC_PENDING_STAGE_FEATURES")
COLORS = ("blau", "gelb", "rot", "schwarz", "türkis")  # TileColor::NORMAL, Reihenfolge der Chip-Arten in features.rs
THRESHOLD = 1 / 3
CONTROL_TOLERANCE = 1e-3
ARMS = ("open", "hand")


# ---------------------------------------------------------------- Farbsaetze und Abstaende (ohne Engine testbar)

def kind_index(colors: list[str]) -> int:
    """Spiegel von `features.rs::bonus_chip_kind_from_sig`."""
    pos = sorted(COLORS.index(c) for c in set(colors))
    if len(pos) == 1:
        return pos[0]
    a, b = pos
    return 5 + sum(4 - i for i in range(a)) + (b - a - 1)


def variants(state: dict, factory: int, colors_of: dict[int, list[str]]) -> list[tuple[dict, int, bool]]:
    """`(Zustand, Anzahl, ist die Ausgangsstellung)` je moeglichem Farbsatz in `factory`, durch Tausch mit einem Verdeckten."""
    chip = state["factories"][factory]["bonus_chip"]
    here = kind_index(chip["colors"])
    pool = state["bonus_chip_pool_order_exact"]
    hidden = [("pool", i, cid, colors_of[cid]) for i, cid in enumerate(pool)]
    hidden += [("factory", i, f["bonus_chip"]["id"], f["bonus_chip"]["colors"]) for i, f in enumerate(state["factories"])
               if f.get("bonus_chip") and not f["chip_revealed"]]
    groups = collections.defaultdict(list)
    for item in hidden:
        groups[kind_index(item[3])].append(item)
    out = [(state, 1 + len(groups.pop(here, [])), True)]
    for kind, items in sorted(groups.items()):
        place, i, cid, colors = items[0]
        new = copy.deepcopy(state)
        new["factories"][factory]["bonus_chip"] = {**chip, "id": cid, "colors": list(colors)}
        if place == "pool":
            new["bonus_chip_pool_order_exact"][i] = chip["id"]
        else:
            new["factories"][i]["bonus_chip"] = dict(chip)
        new["hidden_bonus_chip_kinds"][here] += 1
        new["hidden_bonus_chip_kinds"][kind] -= 1
        out.append((new, len(items), False))
    return out


def masked_softmax(logits: np.ndarray, legal: list[int]) -> np.ndarray:
    x = np.asarray(logits, np.float64)[..., legal]
    x = np.exp(x - x.max(axis=-1, keepdims=True))
    return x / x.sum(axis=-1, keepdims=True)


def distances(weights: np.ndarray, values: np.ndarray, soft_value: float, policies: np.ndarray, soft_policy: np.ndarray) -> dict:
    """Policy-Abstand: Gesamtvariation, 0 bis 1."""
    mean_v, mean_p = float(weights @ values), weights @ policies
    return {"value_soft": abs(soft_value - mean_v), "value_guess": float(weights @ np.abs(values - mean_v)),
            "policy_soft": float(0.5 * np.abs(soft_policy - mean_p).sum()),
            "policy_guess": float(weights @ (0.5 * np.abs(policies - mean_p).sum(axis=1)))}


def summarize(rows: list[dict], seed: int) -> dict:
    out = {"n": len(rows), "games": len({r["game"] for r in rows})}
    out.update({f: sum(r[f] for r in rows) / len(rows) for f in ("value_soft", "value_guess", "policy_soft", "policy_guess")})
    out["value_ratio"] = ratio_ci(rows, "value_soft", "value_guess", seed)
    out["policy_ratio"] = ratio_ci(rows, "policy_soft", "policy_guess", seed)
    return out


def verdict(per_arm: dict) -> str:
    fine = all(s[k]["ci95"][1] < THRESHOLD for s in per_arm.values() for k in ("value_ratio", "policy_ratio"))
    return "Eingang reicht ohne Training" if fine else "Training noetig"


# ---------------------------------------------------------------- Lauf

def chip_catalog(mr) -> dict[int, list[str]]:
    """Farben je Plaettchen-ID aus frischen Partien (deren Fabriken tragen Plaettchen)."""
    out: dict[int, list[str]] = {}
    for seed in range(2000):
        for f in json.loads(mr.PyGame(("a", "b"), 0, seed).state_json_exact())["factories"]:
            if f.get("bonus_chip"):
                out[f["bonus_chip"]["id"]] = f["bonus_chip"]["colors"]
        if len(out) == 20:
            return out
    raise RuntimeError("Plaettchen-Katalog unvollstaendig")


def select_positions(per_round: int, seed: int, colors_of: dict) -> list[dict]:
    from selfplay_move_rule_probe import load_tasks

    found, out = collections.Counter(), []
    for _, game, round_no, _kind, text in load_tasks(5 * per_round, seed):
        state = json.loads(text)
        shown = [i for i, f in enumerate(state["factories"]) if f.get("bonus_chip") and f["chip_revealed"]]
        if found[round_no] >= per_round or not shown:
            continue
        found[round_no] += 1
        out.append({"game": game, "round": round_no, "factory": shown[0], "variants": variants(state, shown[0], colors_of)})
    return out


def taken(mr, items: list[tuple[dict, int, bool]], factory: int, threads: int) -> list[tuple[dict, int, bool]] | None:
    """Dieselben Zustaende, nachdem der Ziehende das Plaettchen genommen hat; `None`, wenn er es nicht darf."""
    action = json.dumps({"type": "bonus_chip", "factory_id": items[0][0]["factories"][factory]["id"]})
    done = [json.loads(s) for s in mr.apply_action_states_json_batch([json.dumps(s) for s, _, _ in items],
                                                                     [action] * len(items), threads)]
    if any("error" in d or d["phase"] != "Drafting" for d in done):
        return None
    return [(d["state"], n, first) for d, (_, n, first) in zip(done, items, strict=True)]


def network_row(items: list, legal: list[int], sessions: list, base: dict) -> list[dict]:
    from neural_net import state_to_planes, state_to_tensor

    weights = np.array([n for _, n, _ in items], np.float64)
    weights /= weights.sum()
    planes = np.stack([state_to_planes(s).numpy() for s, _, _ in items])
    flat = np.stack([state_to_tensor(s).numpy() for s, _, _ in items])
    soft = [np.tensordot(weights, x, axes=1)[None].astype(np.float32) for x in (planes, flat)]
    out = []
    for model, sess in sessions:
        policy, value, win_p = sess.run(["policy", "value_eu", "value_p"],
                                        {"planes": np.concatenate([planes, soft[0]]), "state": np.concatenate([flat, soft[1]])})
        probs = masked_softmax(policy, legal)
        out.append({**base, "model": model, "kinds": len(items), "win_p": float(win_p[0, 0]),
                    **distances(weights, value[:-1, 0].astype(np.float64), float(value[-1, 0]), probs[:-1], probs[-1])})
    return out


def engine_view(mr, jobs: list[dict], model: str, threads: int) -> list[dict]:
    """Einzelblick der Engine auf die Ausgangsstellung je Auftrag: Netzwert (Gegenprobe) und IDs der gueltigen Zuege."""
    texts = [json.dumps(j["items"][0][0]) for j in jobs]
    glances = [json.loads(g) for g in mr.net_glance_states_json_batch(texts, model, [1] * len(texts), SPEC, threads)]
    return [{"win_p": g["win_p"], "legal": sorted({int(a["action_id"]) for a in g["actions"]})} for g in glances]


def build_jobs(mr, positions: list[dict], threads: int) -> list[dict]:
    jobs = []
    for p in positions:
        base = {"game": p["game"], "round": p["round"]}
        jobs.append({"items": p["variants"], "base": {**base, "arm": "open"}})
        in_hand = taken(mr, p["variants"], p["factory"], threads)
        if in_hand:
            jobs.append({"items": in_hand, "base": {**base, "arm": "hand"}})
    return jobs


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--per-round", type=int, default=100)
    ap.add_argument("--threads", type=int, default=10)
    ap.add_argument("--seed", type=int, default=20261231)
    args = ap.parse_args()

    from position_probe_common import guard_env, runtime_block
    guard_env()
    recipe_env = json.loads((ROOT / RECIPE).read_text(encoding="utf-8"))["env"]
    os.environ.update({k: recipe_env[k] for k in FEATURE_ENV})  # vor dem ersten Import von config
    import mosaic_rust as mr
    import onnxruntime as ort

    started, cpu_started = time.time(), time.process_time()
    options = ort.SessionOptions()
    options.intra_op_num_threads = args.threads
    sessions = [(m, ort.InferenceSession(str(ROOT / m), options, providers=["CPUExecutionProvider"])) for m in MODELS]
    positions = select_positions(args.per_round, args.seed, chip_catalog(mr))
    positions = [p for p in positions if len(p["variants"]) > 1]
    print(f"{len(positions)} Stellungen geladen, {time.time() - started:.0f} s", flush=True)
    jobs = build_jobs(mr, positions, args.threads)
    views = {m: engine_view(mr, jobs, m, args.threads) for m in MODELS}
    rows: list[dict] = []
    for i, job in enumerate(jobs):
        rows += network_row(job["items"], views[MODELS[0]][i]["legal"], sessions, job["base"])
        if (i + 1) % 100 == 0 or i + 1 == len(jobs):
            print(f"Vergleich {i + 1}/{len(jobs)}, {time.time() - started:.0f} s", flush=True)

    worst = max(abs(row["win_p"] - view["win_p"]) for m in MODELS
                for row, view in zip([r for r in rows if r["model"] == m], views[m], strict=True))
    if worst > CONTROL_TOLERANCE:
        print(f"GEGENPROBE ROT: Netzwert weicht bis {worst:.5f} vom Einzelblick ab", flush=True)
        return 1
    print(f"GEGENPROBE GRUEN: groesste Abweichung {worst:.6f}", flush=True)
    per_arm = {arm: summarize([r for r in rows if r["arm"] == arm], args.seed) for arm in ARMS}
    split = {f"{arm}_r{n}": summarize(part, args.seed) for arm in ARMS for n in range(1, 6)
             if (part := [r for r in rows if r["arm"] == arm and r["round"] == n])}
    result = {"prereg": "PREREG_bonus_chip_luck_correction.md par.5", "models": MODELS, "threshold": THRESHOLD, "seed": args.seed,
              "engine": importlib.metadata.version("mosaic_rust"), "control_max_abs": worst, "verdict": verdict(per_arm),
              "summary": {**per_arm, **split}, "rows": rows,
              "laufzeit": runtime_block(started, cpu_started, args.threads, len(positions), "stellung", False)}
    out = pathlib.Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, indent=1), encoding="utf-8")
    print(json.dumps(per_arm, indent=1), flush=True)
    print(result["verdict"], flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
