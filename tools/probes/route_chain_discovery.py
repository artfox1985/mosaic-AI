# -*- coding: utf-8 -*-
"""Entdeckung, Teile `chain` und `replay`: lohnen sich ganze Zugketten, die das Netz nicht spielt? (evaluations/PREREG_route_discovery.md)

`chain`: an einem Entscheid werden CHAINS Ketten aus CHAIN_LEN eigenen Zuegen ausgewuerfelt (Prior bleibt aussen vor), billig bis zum
Rundenende gespielt und vom Netz bewertet. Die beste (Cb) und eine zufaellige (Cr) treten mit NEUEN Mischungen gegen F an.
`replay`: aus vorhandenen Partien (eigene Linie, Tessa) werden die Runden genommen, in denen ein Spieler laut Netz am meisten gewann;
seine Steinzuege (K) werden an derselben Stellung mit neuen Mischungen nachgespielt, gegen normales Spiel (F).
Ablauf, Fortsetzen und Auswertung kommen aus `route_discovery.main`.

  python -X utf8 -u tools/probes/route_chain_discovery.py --mode chain --positions 1500 --workers 8 --out evaluations/artifacts/x.json
"""
from __future__ import annotations

import glob
import json
import os
import random
import sys
import time
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, str(Path(__file__).resolve().parents[2]))  # corpus_io, unabhaengig vom Startordner

import position_probe_common as pc  # noqa: E402
import route_discovery as rd  # noqa: E402
import tiling_choice_exploration as tce  # noqa: E402
from foreign_position_baseline import is_sub_node  # noqa: E402

CHAINS = 16
CHAIN_LEN = 3
SCREEN_SIMS = 30
VALUE_SLACK = 0.15
REPLAY_TOP = 0.2
REPLAY_MIN_STONES = 3
FOREIGN_GLOB = "data/selfplay_v35-b16-policy-s400-k12_*.pkl"
SWITCHES = {"extended_action_nodes_exact": [True, True], "stack_stop_node_exact": [True, True]}
KINDS = {"chain": ("Cb", "Cr"), "replay": ("K",)}
_FILE: dict = {}


# ---------------------------------------------------------------- reine Funktionen

def candidate_moves(valid_moves: list[dict]) -> list[dict]:
    """Stein- und Plattenzuege im Engine-Schema; Plattenzuege ohne Drehung (die waehlt danach das Netz) und nur einmal."""
    out, seen = [], set()
    for m in valid_moves:
        if m["type"] not in rd.MOVE_TYPES:
            continue
        a = {k: v for k, v in m.items() if k not in ("id", "id_rotation", "rotation")}
        if (key := pc.action_key(a)) not in seen:
            seen.add(key)
            out.append(a)
    return out


def draw_move(values: list[float], rng: random.Random) -> int:
    """Gleichverteilt aus allen Zuegen, die hoechstens VALUE_SLACK Siegchance unter dem besten liegen."""
    best = max(values)
    return rng.choice([i for i, v in enumerate(values) if v >= best - VALUE_SLACK])


def public_board(state: dict) -> str:
    return json.dumps([[p["pattern_lines"], p["floor"]] for p in state["players"]] + [state["factories"], state["large_factory"]],
                      sort_keys=True)


def top_share(items: list[dict], share: float) -> list[dict]:
    ranked = sorted(items, key=lambda t: (-t["gain"], t["key"]))
    return ranked[:max(1, round(len(ranked) * share))] if ranked else []


def interleave(groups: list[list[dict]]) -> list[dict]:
    """Abwechselnd aus jeder Quelle, bis die kleinste leer ist; danach der Rest."""
    out = []
    for i in range(max(map(len, groups), default=0)):
        out.extend(g[i] for g in groups if i < len(g))
    return out


# ---------------------------------------------------------------- Runde mit vorgegebener Kette

def play_move(game, action: dict, seed: int):
    if action["type"] == "stone":
        game.apply_stone(action["source"], action["color"], action["row"], action["factory_id"], action["moon_order"])
        return game
    game = rd.new_game(rd.after_states(game.state_json_exact(), [action])[0], seed)
    rd.ai_step(game)  # die offene Drehung waehlt das Netz; dort nennt `valid_moves` weiter Steinzuege, legal sind nur Drehungen
    return game


def play_round(game, pi: int, start_round: int, seed: int, choose=None):
    """Bis zum ersten Entscheid der naechsten Runde. `choose(state, legal, game)` liefert an den eigenen Haupt-Entscheiden
    (Steinzug legal) den Zug oder None (das Netz spielt)."""
    for _ in range(rd.MAX_STEPS):
        if game.is_over() or (game.round_number() > start_round and game.phase() == "drafting"):
            return game
        if choose is not None and game.phase() == "drafting" and game.current_player() == pi and not rd.mid_move(game):
            legal = candidate_moves(json.loads(game.state_json())["valid_moves"])
            if any(a["type"] == "stone" for a in legal) and (action := choose(legal, game)) is not None:
                game = play_move(game, action, seed)
                continue
        rd.ai_step(game)
    raise RuntimeError("Runde endet nicht")


def same_intent(action: dict, legal: list[dict]) -> list[dict]:
    """Legale Steinzuege mit derselben Farbe in dieselbe Reihe, nur aus anderer Quelle."""
    if action["type"] != "stone":
        return []
    return [a for a in legal if a["type"] == "stone" and (a["color"], a["row"]) == (action["color"], action["row"])]


def follower(chain: list[dict | None], stats: dict, rate):
    """Spielt die Kette Entscheid fuer Entscheid. Ist ein Zug nicht mehr legal, weil der Gegner anders spielte, gilt seine Absicht
    (`rate(game, zuege)` waehlt unter mehreren); gibt es auch die nicht mehr, oder steht dort None, spielt das Netz."""
    queue = list(chain)

    def choose(legal, game):
        action = queue.pop(0) if queue else None
        if action is None:
            return None
        if action in legal:
            stats["followed"] += 1
            return action
        options = same_intent(action, legal)
        stats["adapted" if options else "broken"] += 1
        return options[rate(game, options)] if options else None
    return choose


def best_by_value(pi: int):
    def rate(game, options):
        values = rd.win_probs(rd.after_states(game.state_json_exact(), options), rd._W["a"], pi)
        return max(range(len(options)), key=lambda i: (values[i], -i))
    return rate


def sampler(pi: int, rng: random.Random, chain: list):
    def choose(legal, game):
        if len(chain) >= CHAIN_LEN:
            return None
        values = rd.win_probs(rd.after_states(game.state_json_exact(), legal), rd._W["a"], pi)
        chain.append(legal[draw_move(values, rng)])
        return chain[-1]
    return choose


def verify(task: dict, row: dict, arms: dict[str, list]) -> dict:
    """F und jede Kette mit zwei neuen Mischungen: Netzwert am Beginn der naechsten Runde, dann Partieausgang."""
    pi, kinds = task["player"], ["F", *arms]
    row.update({name: {k: [] for k in kinds} for name in ("margins", "wp_a", "wp_b")}, stats={k: [] for k in arms})
    for s in range(2):
        seed = task["seed"] * 1000 + s
        mixed = rd.mixed_state(task["state_json"], seed)
        for kind in kinds:
            stats = {"followed": 0, "adapted": 0, "broken": 0}
            game = play_round(rd.new_game(mixed, seed), pi, task["round"], seed, follower(arms[kind], stats, best_by_value(pi)) if kind != "F" else None)
            if kind != "F":
                row["stats"][kind].append(stats)
            state_json = game.state_json_exact()
            for name, model in (("wp_a", rd._W["a"]), ("wp_b", rd._W["b"])):
                row[name][kind].append(rd.win_probs([state_json], model, pi)[0])
            row["margins"][kind].append(tce.play_out(game, pi))
    return row


def run_chain(task: dict, row: dict) -> dict:
    pi, seed = task["player"], task["seed"] * 1000 + 9  # eigene Mischung der Vorauswahl, nie in `verify`
    mixed = rd.mixed_state(task["state_json"], seed)
    chains, values = [], []
    full_sims, rd._W["sims"] = rd._W["sims"], SCREEN_SIMS
    try:
        for c in range(CHAINS):
            chain: list[dict] = []
            game = play_round(rd.new_game(mixed, seed), pi, task["round"], seed, sampler(pi, random.Random(seed * 100 + c), chain))
            chains.append(chain)
            values.append(rd.win_probs([game.state_json_exact()], rd._W["a"], pi)[0])
    finally:
        rd._W["sims"] = full_sims
    if min(map(len, chains)) < 2:
        return {**row, "skip": "chain_too_short"}
    best = max(range(CHAINS), key=lambda i: (values[i], -i))
    row.update(screen_best=values[best], screen_mean=sum(values) / CHAINS, chain_types=[a["type"] for a in chains[best]])
    return verify(task, row, {"Cb": chains[best], "Cr": random.Random(seed).choice(chains)})


# ---------------------------------------------------------------- Ketten aus vorhandenen Partien

def exact_state_json(rec: dict, seed: int) -> str:
    """Eigene Linie traegt die exakten Felder; Tessa-Records gehen ueber die Bruecke (verdeckte Ordnung neu gezogen)."""
    if "state_exact_fields" in rec:
        return pc.union_state_json(rec)
    state = json.loads(rd._W["mr"].state_json_to_exact_json(json.dumps(rec["state"]), seed))
    # Die Bruecke kennt nur can_place_dome und setzt den Plattenzaehler dann auf 0 (serialize.rs, Kategorie 3); jede Platte
    # verbraucht ein Spielerplaettchen, also steht die richtige Zahl in tokens_used.
    placed = {"dome_tiles_placed_this_round_exact": [p["tokens_used"] for p in state["players"]]}
    return json.dumps({**state, **SWITCHES, **placed})


def is_main(rec: dict) -> bool:
    """Voller Entscheid mit legalem Steinzug, kein angefangener Teilzug (dort nennt `valid_moves` trotzdem Steinzuege)."""
    return pc.is_drafting_decision(rec) and not is_sub_node(rec) and any(m["type"] == "stone" for m in rec["state"]["valid_moves"])


def read_games(path: str) -> dict[str, list[dict]]:
    """Hauptpartien einer Datei; die letzte gelesene Datei bleibt im Prozess."""
    if _FILE.get("path") != path:
        from corpus_io import load_records
        games: dict[str, list] = {}
        for r in load_records(path):
            if "excursion_branch" not in r:
                games.setdefault(r["game_id"], []).append(r)
        _FILE.update(path=path, games=games)
    return _FILE["games"]


def recorded_chain(recs: list[dict], pi: int, rnd: int, seed: int) -> list[dict | None]:
    """Je eigenem Haupt-Entscheid der Runde der gespielte Steinzug, gefunden ueber den Folgezustand; andere Zuege: None."""
    chain: list[dict | None] = []
    for rec, nxt in zip(recs, recs[1:]):
        st = rec["state"]
        if st["round"] != rnd or not is_main(rec) or st["current_player"] != pi:
            continue
        if nxt["state"]["phase"] != "drafting" or nxt["state"]["round"] != rnd:
            break  # letzter Zug der Runde: der Folgezustand liegt hinter dem Legen
        stones = [a for a in candidate_moves(st["valid_moves"]) if a["type"] == "stone"]
        target = public_board(nxt["state"])
        after = rd.after_states(exact_state_json(rec, seed), stones)
        hits = [a for a, s in zip(stones, after, strict=True) if public_board(json.loads(s)) == target]
        chain.append(hits[0] if len(hits) == 1 else None)
    return chain


def run_replay(task: dict, row: dict) -> dict:
    row.update(source=task["source"], gain=task["gain"])
    recs = read_games(task["path"])[task["game_id"]]
    chain = recorded_chain(recs, task["player"], task["round"], task["seed"])
    if sum(a is not None for a in chain) < REPLAY_MIN_STONES:
        return {**row, "skip": "chain_too_short"}
    return verify(task, row, {"K": chain})


def round_spans(path: str, source: str, seed: int) -> list[dict]:
    """Je Partie, Runde 1-4 und Spieler: erster Haupt-Entscheid und Gewinn an Siegchance (Netz A) bis zum Beginn der naechsten Runde."""
    spans, states = [], []
    for game_id, recs in read_games(path).items():
        mains = [r for r in recs if is_main(r)]
        for rnd in range(1, 5):
            later = next((r for r in mains if r["state"]["round"] == rnd + 1), None)
            for pi in (0, 1):
                first = next((r for r in mains if r["state"]["round"] == rnd and r["state"]["current_player"] == pi), None)
                if first is None or later is None:
                    continue
                states += [(exact_state_json(first, seed), pi), (exact_state_json(later, seed), pi)]
                spans.append({"mode": "replay", "key": f"{game_id}|{rnd}|{pi}", "file": os.path.basename(path), "path": path,
                              "source": source, "game_id": game_id, "round": rnd, "player": pi, "state_json": states[-2][0]})
    values = {}
    for pi in (0, 1):
        idx = [i for i, (_, p) in enumerate(states) if p == pi]
        values.update(zip(idx, rd.win_probs([states[i][0] for i in idx], rd._W["a"], pi), strict=True))
    for i, span in enumerate(spans):
        span["gain"] = values[2 * i + 1] - values[2 * i]
    return spans


def collect_replay(files: list[str], seed: int, limit_files: int | None) -> list[dict]:
    import mosaic_rust as mr
    model = sys.argv[sys.argv.index("--model-a") + 1] if "--model-a" in sys.argv else "models/alphazero_g4-b01s1_leafeu.onnx"
    rd._W.update(mr=mr, a=model)
    rng, groups, last = random.Random(seed), [], time.time()
    for source, paths in (("own", files), ("tessa", sorted(p.replace("\\", "/") for p in glob.glob(FOREIGN_GLOB)))):
        if not paths:
            raise SystemExit(f"keine Partien der Quelle {source}")
        spans = []
        for n, path in enumerate(rng.sample(paths, limit_files) if limit_files else paths):
            spans += round_spans(path, source, seed)
            if time.time() - last > 20:
                last = time.time()
                print(f"  Auswahl {source}: {n + 1}/{len(paths)} Dateien", flush=True)
        group = top_share(spans, REPLAY_TOP)
        rng.shuffle(group)
        groups.append(group)
        print(f"  Quelle {source}: {len(spans)} Runden, {len(group)} ausgewaehlt", flush=True)
    tasks = interleave(groups)
    for i, t in enumerate(tasks):
        t["seed"] = seed + i
    return tasks


def collect_chain(files: list[str], seed: int, limit_files: int | None) -> list[dict]:
    """Volle Entscheide der Runden 1-4 mit mehr als 16 legalen Zuegen, je Partie hoechstens `rd.MAX_PER_GAME`."""
    rng, tasks = random.Random(seed), []
    for path in rng.sample(files, limit_files) if limit_files else files:
        for game_id, recs in read_games(path).items():
            cand = [(i, r) for i, r in enumerate(recs)
                    if is_main(r) and r["state"]["round"] <= 4 and len(r["state"]["valid_moves"]) > 16]
            for i, r in rng.sample(cand, min(rd.MAX_PER_GAME, len(cand))):
                tasks.append({"mode": "chain", "key": f"{game_id}|{i}", "file": os.path.basename(path), "round": r["state"]["round"],
                              "player": r["state"]["current_player"], "state_json": pc.union_state_json(r)})
    rng.shuffle(tasks)
    for i, t in enumerate(tasks):
        t["seed"] = seed + i
    return tasks


def collect(files: list[str], mode: str, seed: int, limit_files: int | None) -> list[dict]:
    if mode == "replay":
        return collect_replay(files, seed, limit_files)
    return collect_chain(files, seed, limit_files)


def run(task: dict) -> dict:
    t0 = time.time()
    row = {k: task[k] for k in ("key", "file", "round", "player")}
    row = (run_chain if task["mode"] == "chain" else run_replay)(task, row)
    row["seconds"] = round(time.time() - t0, 2)
    return row


if __name__ == "__main__":
    raise SystemExit(rd.main(KINDS, collect, run))
