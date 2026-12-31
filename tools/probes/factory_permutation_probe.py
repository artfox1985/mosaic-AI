# -*- coding: utf-8 -*-
"""Reagiert das Netz auf die Nummer der kleinen Fabriken oder auf die Reihenfolge der offenen Kuppelplatten?
(`evaluations/PREREG_factory_permutation_augmentation.md` par.4, `evaluations/PREREG_shared_factory_weights.md` par.6)

Je Stellung alle 24 Nummerierungen der vier kleinen Fabriken (`--items display`: alle 6 Reihenfolgen der drei offenen
Kuppelplatten), nur das Netz, keine Suche. Gemessen wird, wie weit Wert und
Zug-Empfehlung zwischen zwei Nummerierungen DERSELBEN Stellung auseinanderliegen; Vergleichsmass ist der Abstand
zwischen den beiden Trainings-Seeds bei gleicher Nummerierung.

Aufruf:
    python -X utf8 -u tools/probes/factory_permutation_probe.py --out evaluations/artifacts/factory_permutation_probe.json
        [--items factories|display] [--models <netz>,<anderer Seed>] [--per-round 100] [--threads 10] [--seed 20261230]
"""
from __future__ import annotations

import argparse
import collections
import importlib.metadata
import itertools
import json
import pathlib
import random
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[2]
for _path in (ROOT, ROOT / "engine" / "py", ROOT / "tools", ROOT / "tools" / "probes"):
    if str(_path) not in sys.path:
        sys.path.insert(0, str(_path))

MODELS = ("models/alphazero_g4-b20s2_moments_leafeu.onnx", "models/alphazero_g4-b20s1_moments_leafeu.onnx")
SPEC = "models/g4-b20s2_leafeu.spec.json"
PERMUTATIONS = tuple(itertools.permutations(range(4)))
DISPLAY_ORDERS = tuple(itertools.permutations(range(3)))
SMALL_FACTORY_IDS = (1, 2, 3, 4)
THRESHOLD = 0.1
CHUNK_POSITIONS = 25


# ---------------------------------------------------------------- Nummerierung und Abstaende (ohne Engine testbar)

def visible_content(factory: dict) -> str:
    """Was ein Spieler an der Fabrik sieht: ohne Nummer, ein verdecktes Plaettchen nur als vorhanden."""
    seen = {k: v for k, v in factory.items() if k != "id"}
    if not seen.get("chip_revealed"):
        seen["bonus_chip"] = seen.get("bonus_chip") is not None
    return json.dumps(seen, sort_keys=True)


def renumber(state: dict, order: tuple[int, ...]) -> dict:
    """Dieselbe Stellung; auf Platz k liegt der Inhalt der alten Fabrik `order[k]` (0-basiert)."""
    factories = [dict(state["factories"][old], id=k + 1) for k, old in enumerate(order)]
    out = dict(state, factories=factories)
    pending = state.get("pending_moon_order_exact")
    if pending:
        out["pending_moon_order_exact"] = dict(pending, factory_id=order.index(pending["factory_id"] - 1) + 1)
    stage = state.get("pending_stage")   # Feld der Partiedaten, vom Python-Encoder gelesen
    if stage and stage.get("moon_order"):
        moon = stage["moon_order"]
        out["pending_stage"] = dict(stage, moon_order=dict(moon, factory_id=order.index(moon["factory_id"] - 1) + 1))
    return out


def reorder_display(state: dict, order: tuple[int, ...]) -> dict:
    """Dieselbe Stellung mit anders gereihter Auslage; Zuege nennen die Platte (`tile_id`), nicht ihren Platz."""
    return dict(state, dome_display=[state["dome_display"][old] for old in order])


# Je Sorte: umordnen, alle Reihenfolgen, taugt die Stellung (unterscheiden sich die Dinge ueberhaupt)?
ITEMS = {
    "factories": (renumber, PERMUTATIONS, lambda s: len({visible_content(f) for f in s["factories"]}) > 1),
    "display": (reorder_display, DISPLAY_ORDERS, lambda s: len(s.get("dome_display") or []) == 3),
}


def policy_by_content(actions: list[dict], factories: list[dict]) -> dict[str, float]:
    """Prior je Zug, Fabriknummer durch den sichtbaren Inhalt ersetzt; gleich aussehende Fabriken fallen zusammen."""
    out: dict[str, float] = collections.defaultdict(float)
    for entry in actions:
        action = dict(entry["action"])
        if action.get("factory_id") in SMALL_FACTORY_IDS:
            action["factory_id"] = visible_content(factories[action["factory_id"] - 1])
        out[json.dumps(action, sort_keys=True)] += float(entry["prior"])
    return dict(out)


def total_variation(p: dict[str, float], q: dict[str, float]) -> float:
    if p.keys() != q.keys():
        raise ValueError("Zuglisten zweier Nummerierungen verschieden")
    return 0.5 * sum(abs(p[k] - q[k]) for k in p)


def mean_pairwise(items: list, distance) -> float:
    pairs = list(itertools.combinations(items, 2))
    return sum(distance(a, b) for a, b in pairs) / len(pairs)


def position_row(meta: dict, values: list[list[float]], policies: list[list[dict]]) -> dict:
    """`values[m][k]`, `policies[m][k]`: Netz m (0 = Champion, 1 = anderer Seed), Nummerierung k (0 = Original)."""
    best = [max(p, key=p.get) for p in policies[0]]
    return dict(
        meta,
        value_numbering=mean_pairwise(values[0], lambda a, b: abs(a - b)),
        value_range=max(values[0]) - min(values[0]),
        value_seed=sum(abs(a - b) for a, b in zip(*values)) / len(values[0]),
        policy_numbering=mean_pairwise(policies[0], total_variation),
        policy_seed=sum(total_variation(a, b) for a, b in zip(*policies)) / len(policies[0]),
        best_changes=float(len(set(best)) > 1),
    )


def mean_ratio(rows: list[dict], top: str, bottom: str) -> float:
    return sum(r[top] for r in rows) / sum(r[bottom] for r in rows)


def ratio_ci(rows: list[dict], top: str, bottom: str, seed: int, n_boot: int = 2000) -> dict:
    """Verhaeltnis der Mittel mit 95-%-Intervall, gezogen ueber Partien."""
    games = collections.defaultdict(list)
    for r in rows:
        games[r["game"]].append(r)
    groups, rng = list(games.values()), random.Random(seed)
    draws = sorted(mean_ratio([r for g in rng.choices(groups, k=len(groups)) for r in g], top, bottom)
                   for _ in range(n_boot))
    return {"ratio": mean_ratio(rows, top, bottom), "ci95": [draws[int(0.025 * n_boot)], draws[int(0.975 * n_boot) - 1]]}


def summarize(rows: list[dict], seed: int) -> dict:
    fields = ("value_numbering", "value_range", "value_seed", "policy_numbering", "policy_seed", "best_changes")
    out = {"n": len(rows), "games": len({r["game"] for r in rows})}
    out.update({f: sum(r[f] for r in rows) / len(rows) for f in fields})
    out["value_ratio"] = ratio_ci(rows, "value_numbering", "value_seed", seed)
    out["policy_ratio"] = ratio_ci(rows, "policy_numbering", "policy_seed", seed)
    return out


def verdict(total: dict) -> str:
    learned = all(total[k]["ci95"][1] < THRESHOLD for k in ("value_ratio", "policy_ratio"))
    return "gelernt, kein Training" if learned else "nicht gelernt, weiter zu par.5"


# ---------------------------------------------------------------- Lauf

def select_positions(per_round: int, seed: int, usable) -> list[dict]:
    """Je Runde bis zu `per_round` Entscheide des Val-Fensters, in denen `usable` gilt (siehe `ITEMS`)."""
    from selfplay_move_rule_probe import load_tasks

    found = collections.Counter()
    out = []
    for _, game, round_no, kind, text in load_tasks(4 * per_round, seed):
        state = json.loads(text)
        if found[round_no] < per_round and usable(state):
            found[round_no] += 1
            out.append({"game": game, "round": round_no, "kind": kind, "state": state})
    return out


def run_chunk(mr, positions: list[dict], threads: int, models: tuple[str, ...], items: str) -> list[dict]:
    from position_probe_common import glance_actions

    rearrange, orders, _ = ITEMS[items]
    variants = [rearrange(p["state"], order) for p in positions for order in orders]
    texts = [json.dumps(v) for v in variants]
    per_model = []
    for model in models:
        glances = [json.loads(g) for g in mr.net_glance_states_json_batch(texts, model, [1] * len(texts), SPEC, threads)]
        parsed = []
        for variant, glance in zip(variants, glances):
            actions = glance_actions(glance)
            if actions is None:
                raise RuntimeError(f"Einzelblick unvollstaendig: {glance.get('error', 'Prior fehlt')}")
            parsed.append((glance["win_p"], policy_by_content(actions, variant["factories"])))
        per_model.append(parsed)
    rows, width = [], len(orders)
    for i, p in enumerate(positions):
        parts = [parsed[i * width:(i + 1) * width] for parsed in per_model]
        rows.append(position_row({k: p[k] for k in ("game", "round", "kind")},
                                 [[v for v, _ in part] for part in parts], [[q for _, q in part] for part in parts]))
    return rows


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--per-round", type=int, default=100)
    ap.add_argument("--threads", type=int, default=10)
    ap.add_argument("--seed", type=int, default=20261230)
    ap.add_argument("--items", choices=("factories", "display"), default="factories")
    ap.add_argument("--models", default=",".join(MODELS), help="zwei Netze: das gepruefte und sein anderer Seed")
    args = ap.parse_args()
    models = tuple(args.models.split(","))
    if len(models) != 2:
        ap.error("--models braucht genau zwei Netze")

    from position_probe_common import guard_env, runtime_block
    guard_env()
    import mosaic_rust as mr

    started, cpu_started = time.time(), time.process_time()
    positions = select_positions(args.per_round, args.seed, ITEMS[args.items][2])
    print(f"{len(positions)} Stellungen geladen, {time.time() - started:.0f} s", flush=True)
    rows: list[dict] = []
    for i in range(0, len(positions), CHUNK_POSITIONS):
        rows += run_chunk(mr, positions[i:i + CHUNK_POSITIONS], args.threads, models, args.items)
        print(f"Stellung {len(rows)}/{len(positions)}, {time.time() - started:.0f} s", flush=True)

    summary = {"all": summarize(rows, args.seed)}
    for key in ("round", "kind"):
        for value in sorted({r[key] for r in rows}):
            summary[f"{key}_{value}"] = summarize([r for r in rows if r[key] == value], args.seed)
    result = {"prereg": "PREREG_factory_permutation_augmentation.md par.4", "models": models, "items": args.items, "spec": SPEC,
              "threshold": THRESHOLD, "seed": args.seed, "engine": importlib.metadata.version("mosaic_rust"),
              "verdict": verdict(summary["all"]), "summary": summary, "rows": rows,
              "laufzeit": runtime_block(started, cpu_started, args.threads, len(rows), "stellung", False)}
    out = pathlib.Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, indent=1), encoding="utf-8")
    print(json.dumps(summary["all"], indent=1), flush=True)
    print(result["verdict"], flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
