# -*- coding: utf-8 -*-
"""Zwillings-Ausspielung: war ein gewaehlter Strafzug in Runde 5 schlechter als der straffreie Zug?

`tools/probes/arena_forced_floor_share.py` zaehlt, wie oft ein Zug mit Strafleisten-Kosten (oder die
Nahme des Startspielersteins) vermeidbar war, sagt aber nichts ueber den Wert. Hier wird je solcher
Stellung der gespielte Zug (Arm A) gegen eine billigere Alternative (Arm B) bis zum Partieende
ausgespielt. In Runde 5 ist das Rundenende das Partieende, die Endpunkte sind also exakt.

Ablauf je Stellung:
- Stellung aus dem Replay des Arena-Logs (exakter Zustand VOR dem Steinzug).
- Alternative: EINE Netz-Suche (Modell und Spec der Arena) auf einer Kopie mit neu gezogenen verdeckten
  Chips; unter den Kandidaten der hoechste Suchwert Q (`--rank q`) oder die meisten Besuche, dann Q
  (`--rank visits`). Q gilt nur fuer Kandidaten mit Besuchen; hat keiner Besuche, entscheidet der Prior.
  Hat die Alternative eine Stapel-Reihenfolge zu waehlen, entscheidet je Variante eine Suche des danach
  Ziehenden (`choose_stack_order`).
- Auswertung: Mittel je Stellung, Standardfehler ueber Partie-Paare (gleicher `game_seed`).
- Welten k = 0..K-1: je Welt ein Seed aus (Basis-Seed, game_seed, Partie- und Zugindex, k), beide Arme mit DEMSELBEN
  Seed und derselben verdeckten Welt. Beide Spieler spielen mit Modell und Spec bis `is_over()`.

Verdeckte Information: `PyGame.resample_hidden` mischt nur Beutel, Chip-Pool und Stapel-Praefix, NICHT die
unaufgedeckten Chips auf den Fabriken (das ist in Runde 5 gerade die offene Frage). Darum werden hier
unaufgedeckte Fabrik-Chips und Pool im exakten Zustands-JSON gemeinsam neu verteilt (dieselbe Aufteilung
wie `net_mcts/determinize.rs`), danach zusaetzlich `resample_hidden`.

Der Runde-5-Lauf (Artefakt `floor_choice_twin_probe_g4_champion_r5.json`) lief noch OHNE diese
Reihenfolge-Wahl: dort spielte Arm B die erste Variante.

Aufruf:
    python -X utf8 -u tools/probes/floor_choice_twin_probe.py --artifact <arena.json> [--artifact ...]
        --focus-side g4-b20s2-env00 [--model <pfad>] [--spec <pfad>] [--rounds 5] [--worlds 2]
        [--workers 4] [--limit-positions N] [--seed 20261228] [--out ergebnis.json] [--count-only]
"""
from __future__ import annotations

import argparse
import importlib.metadata
import itertools
import json
import multiprocessing
import os
import pathlib
import random
import statistics
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
for _path in (ROOT, ROOT / "tools", ROOT / "tools" / "probes"):
    if str(_path) not in sys.path:
        sys.path.insert(0, str(_path))

import arena_forced_floor_share as floor_share  # noqa: E402
import champion_gui_spec as cgs  # noqa: E402

DEFAULT_MODEL = "models/frozen_champions/g4-b20s2/model.onnx"
DEFAULT_SPEC = "models/frozen_champions/g4-b20s2/spec.json"
MAX_STEPS = 400
CLASS_NAMES = ("floor", "floor_direct", "floor_overflow", "start_stone")

_W: dict = {}


# ---------------------------------------------------------------- Replay und Stellungen

def move_key(move: dict) -> tuple:
    """Nahme ohne Mond-Reihenfolge."""
    return (move["source"], move.get("factory_id"), move["color"], move["row"])


def search_key(move: dict, state: dict) -> tuple:
    """Nahme im Schema der Analyse (`self_play/action_dict.rs::factory_index`): (Fabrikindex, Farbe, Reihe)."""
    source = move["source"]
    factory_id = move.get("factory_id")
    position = next((i for i, f in enumerate(state["factories"]) if f["id"] == factory_id), 0)
    if source == "LARGE_FACTORY_SUN":
        index = 4
    elif source.endswith("MOON"):
        index = 5 if factory_id is None else position
    else:
        index = 0 if factory_id is None else position
    return (index, move["color"], move["row"])


def outcome_of(move: dict, pre_exact: str, player: int, floor_before: int, marker_before: bool) -> tuple[int, bool]:
    """(Leistenkosten, nimmt Startspielerstein) eines Steinzugs auf einer Kopie."""
    clone = _W["mr"].PyGame.from_state_json_exact(pre_exact, 0)
    clone.apply_stone(move["source"], move["color"], move["row"], move.get("factory_id"), move.get("moon_order"))
    after = json.loads(clone.state_json())["players"][player]
    cost = floor_share.floor_cost(len(after["floor"])) - floor_share.floor_cost(floor_before)
    return cost, bool(after["marker"]) and not marker_before


def classify_position(pre: dict, pre_exact: str, post: dict, played: dict) -> dict | None:
    """Klasse und Alternativ-Kandidaten eines gespielten Steinzugs; None, wenn er keine Frage aufwirft."""
    player = pre["current_player"]
    before, after = pre["players"][player], post["players"][player]
    cost = floor_share.floor_cost(len(after["floor"])) - floor_share.floor_cost(len(before["floor"]))
    took_stone = bool(after["marker"]) and not bool(before["marker"])
    if cost <= 0 and not took_stone:
        return None
    options = []
    seen = set()
    for move in pre["valid_moves"]:
        if move["type"] != "stone" or move_key(move) in seen:
            continue
        seen.add(move_key(move))
        move_cost, move_stone = outcome_of(move, pre_exact, player, len(before["floor"]), bool(before["marker"]))
        options.append((move, move_cost, move_stone))
    min_cost = min(c for _, c, _ in options)
    floor_case = cost > 0 and min_cost < cost
    stone_options = [o for o in options if took_stone and not o[2] and o[1] <= cost]
    if floor_case:
        chosen_options = [o for o in options if o[1] == min_cost and (took_stone or not o[2])]
        if not chosen_options:
            return {"dropped": "floor_without_stone_free_candidate"}
        label = "floor"
    elif stone_options:
        chosen_options = stone_options
        label = "start_stone"
    else:
        return None
    return {
        "class": label, "direct": played["row"] < 0, "also_start_stone": floor_case and bool(stone_options),
        "played_cost": cost, "played_takes_stone": took_stone,
        "candidates": [dict(move=m, cost=c, takes_stone=s, key=search_key(m, pre)) for m, c, s in chosen_options],
    }


class _StoneRecorder:
    """Duenne Huelle um die Partie des Replayers: haelt je Steinzug Zustand davor, Argumente und Logzeilen fest."""

    def __init__(self, inner, owner):
        self._inner = inner
        self._owner = owner

    def __getattr__(self, name):
        attr = getattr(self._inner, name)
        if name != "apply_stone":
            return attr

        def wrapper(source, color, row, factory_id=None, moon_order=None):
            focus = _W["focus_player"]
            if self._inner.current_player() != focus or self._inner.round_number() not in _W["rounds"]:
                return attr(source, color, row, factory_id, moon_order)
            pre_exact = self._inner.state_json_exact()
            pre = json.loads(self._inner.state_json())
            mark = self._inner.log_len()
            result = attr(source, color, row, factory_id, moon_order)
            self._owner.stone_records.append({
                "pre": pre, "pre_exact": pre_exact, "post": json.loads(self._inner.state_json()),
                "played": {"source": source, "color": color, "row": row, "factory_id": factory_id,
                           "moon_order": moon_order},
                "log_lines": self._inner.log_since(mark),
            })
            return result

        return wrapper


def worker_init(config: dict):
    os.environ["MOSAIC_ENTITY_NATIVE"] = "1"
    import mosaic_rust  # noqa: WPS433 -- erst nach dem Env-Knopf laden
    import analyze_game_log as agl
    import arena_luck_correction as alc

    base = alc._make_replayer_class(agl)

    class TwinReplayer(base):
        def __init__(self, *a, **kw):
            self.stone_records: list[dict] = []
            super().__init__(*a, **kw)
            self.g = _StoneRecorder(self.g, self)

    agl.Replayer = TwinReplayer
    alc._W.update({"mr": mosaic_rust, "agl": agl})
    _W.update(config)
    _W.update(mr=mosaic_rust, alc=alc, chip_catalog={})
    with open(config["spec"], encoding="utf-8") as handle:
        _W["spec_data"] = json.load(handle)


def _log_confirmed(replayed: list[str], logged: list[str]) -> bool:
    """Stehen die Textzeilen des nachgespielten Zugs woertlich im Log? (`#a`-Zeilen fehlen in Arena-Logs.)"""
    text = [line for line in replayed if not line.startswith("#a ")]
    return bool(text) and all(line in logged for line in text)


def collect_game(task: tuple) -> dict:
    artifact, index, game = task
    cpu_started = time.process_time()
    _W["focus_player"] = game["side_names"].index(_W["focus_side"])
    lines = [line for line in game["log"] if not floor_share.DIAGNOSTIC_LINE.match(line)]
    rep, complete, _attempts, _reach, divergence = _W["alc"].replay_game(dict(game, log=lines))
    result = {"artifact": artifact, "index": index, "complete": complete, "positions": [], "dropped": {},
              "game_seed": game.get("game_seed", 0),
              "divergence": None if complete else str(divergence)[:200]}
    if complete:
        for move_index, record in enumerate(rep.stone_records):
            info = classify_position(record["pre"], record["pre_exact"], record["post"], record["played"])
            if info is None:
                continue
            if "dropped" in info:
                result["dropped"][info["dropped"]] = result["dropped"].get(info["dropped"], 0) + 1
                continue
            info.update(artifact=artifact, game_index=index, game_seed=game.get("game_seed", 0),
                        move_index=move_index, round=record["pre"]["round"], player=_W["focus_player"],
                        pre_exact=record["pre_exact"], played=record["played"],
                        log_lines=record["log_lines"],
                        log_confirmed=_log_confirmed(record["log_lines"], game["log"]))
            result["positions"].append(info)
    result["cpu_s"] = time.process_time() - cpu_started
    return result


# ---------------------------------------------------------------- Welten und Ausspielen

def world_seed(base: int, position: dict, k: int) -> int:
    """Seed je (Partie, Zug, Welt). Der Partie-Index geht mit ein, weil gespiegelte Partien den `game_seed` teilen."""
    slot = position["game_index"] * 1000 + position["move_index"]
    return _W["alc"].sample_seed(base, int(position["game_seed"]), slot, k & 0xFFFFFFFFFFFFFFFF)


def chip_colors(chip_ids: list[int]) -> list[dict]:
    """Chips zu IDs; die Farben je ID stammen aus frischen Partien (deren Fabriken tragen Chips)."""
    catalog = _W["chip_catalog"]
    seed = 0
    while any(i not in catalog for i in chip_ids):
        if seed >= 2000:
            raise RuntimeError("Chip-Katalog unvollstaendig")
        fresh = json.loads(_W["mr"].PyGame(("a", "b"), 0, seed).state_json_exact())
        for factory in fresh["factories"]:
            if factory.get("bonus_chip"):
                catalog[factory["bonus_chip"]["id"]] = factory["bonus_chip"]
        seed += 1
    return [catalog[i] for i in chip_ids]


def draw_world(pre_exact: str, seed: int) -> tuple[str, dict]:
    """Exakter Zustand mit neu gezogener verdeckter Welt, dazu die Groessen der gemischten Menge."""
    state = json.loads(pre_exact)
    pool_ids = state["bonus_chip_pool_order_exact"]
    hidden_factories = [f for f in state["factories"] if f.get("bonus_chip") and not f["chip_revealed"]]
    hidden = chip_colors(pool_ids) + [f["bonus_chip"] for f in hidden_factories]
    random.Random(seed).shuffle(hidden)
    state["bonus_chip_pool_order_exact"] = [c["id"] for c in hidden[:len(pool_ids)]]
    for factory, chip in zip(hidden_factories, hidden[len(pool_ids):], strict=True):
        factory["bonus_chip"] = chip
    game = _W["mr"].PyGame.from_state_json_exact(json.dumps(state), seed)
    game.resample_hidden(seed)
    drawn = [f["bonus_chip"]["id"] for f in json.loads(game.state_json_exact())["factories"]
             if f.get("bonus_chip") and not f["chip_revealed"]]
    return game.state_json_exact(), {"hidden_factory_chips": len(hidden_factories), "pool_chips": len(pool_ids),
                                     "hidden_chip_ids": drawn}


def new_game(state_exact: str, seed: int):
    game = _W["mr"].PyGame.from_state_json_exact(state_exact, seed)
    game.load_net(_W["model"])
    game.load_search_spec(_W["spec"])
    return game


def search_step(game) -> dict:
    """Ein Zug des Champions (Drafting: Suche mit den Arena-Sims; Tiling: Loeser des Netzpfads)."""
    sims = _W["sims"]
    if game.phase() == "drafting":
        sims = cgs.arena_sims(json.loads(game.state_json()), _W["spec_data"], _W["sims"])
    result = json.loads(game.ai_step_net_json(sims, _W["c_puct"], False))
    if not result.get("applied"):
        raise RuntimeError(f"kein Zug in Phase {game.phase()}: {result.get('reason')}")
    return result


def choose_alternative(position: dict) -> dict:
    """Eine Suche auf der Stellung davor; Rang der Kandidaten: (besucht, Q, Besuche, Prior)."""
    seed = world_seed(_W["seed"], position, -1)
    state_exact, _ = draw_world(position["pre_exact"], seed)
    analysis = search_step(new_game(state_exact, seed))["debug"]
    stats: dict = {}
    for move in analysis.get("moves") or []:
        action = move.get("action") or {}
        if action.get("type") != "stone":
            continue
        key = (action["factory_index"], action["color"], action["row"])
        entry = {"visits": move.get("mcts_visits") or 0, "q": move.get("mcts_q"),
                 "prior": move.get("net_prob") or 0.0, "chosen_by_search": bool(move.get("chosen"))}
        if key not in stats or entry["visits"] > stats[key]["visits"]:
            stats[key] = entry
    empty = {"visits": 0, "q": None, "prior": 0.0, "chosen_by_search": False}

    def rank(candidate: dict) -> tuple:
        s = stats.get(candidate["key"], empty)
        visited = s["visits"] > 0 and s["q"] is not None
        if _W["rank"] == "visits":   # Rang der Suche selbst: wer am laengsten im Rennen blieb, dann Q
            return (s["visits"], s["q"] if visited else 0.0, s["prior"])
        return (visited, s["q"] if visited else 0.0, s["visits"], s["prior"])

    best = max(position["candidates"], key=rank)
    # `valid_moves` nennt je Nahme nur EINE Stapel-Reihenfolge; die uebrigen sind ihre Umordnungen
    orders = sorted(set(itertools.permutations(best["move"].get("moon_order") or [])))
    order_info = {"order_variants": len(orders), "order_basis": "single"}
    if len(orders) > 1:
        variants = [dict(best["move"], moon_order=list(order)) for order in orders]
        best = dict(best, move=choose_stack_order(state_exact, seed, variants, position["player"], order_info))
    best_stats = dict(stats.get(best["key"], empty))
    if best_stats["visits"] == 0:
        best_stats["q"] = None
    basis = "q" if best_stats["q"] is not None else ("prior" if best_stats["prior"] > 0 else "order")
    played = stats.get(search_key(position["played"], json.loads(position["pre_exact"])), empty)
    return {"alternative": best, "alternative_search": best_stats, "played_search": dict(played), "basis": basis,
            **order_info}


def choose_stack_order(state_exact: str, seed: int, variants: list[dict], player: int, info: dict) -> dict:
    """Stapel-Reihenfolge der Alternative: je Variante eine Suche des danach Ziehenden, gewaehlt wird die fuer
    den Nehmenden beste (kleinster Suchwert des Gegners). Der gespielte Zug traegt die Reihenfolge, die die
    Suche in der Partie gewaehlt hat; ohne diesen Schritt bekaeme die Alternative nur die erste Variante."""
    scored = []
    for variant in variants:
        game = new_game(state_exact, seed)
        game.apply_stone(variant["source"], variant["color"], variant["row"], variant.get("factory_id"),
                         variant.get("moon_order"))
        if game.is_over() or game.phase() != "drafting":
            continue
        mover = game.current_player()
        moves = search_step(game)["debug"].get("moves") or []
        chosen = next((m for m in moves if m.get("chosen") and m.get("mcts_q") is not None), None)
        if chosen is None:
            continue
        scored.append((chosen["mcts_q"] if mover == player else -chosen["mcts_q"], len(scored), variant))
    if len(scored) < len(variants):
        info["order_basis"] = "first"
        return variants[0]
    info["order_basis"] = "search"
    return max(scored)[2]


def play_out(state_exact: str, seed: int, move: dict, player: int) -> dict:
    started = time.time()
    game = new_game(state_exact, seed)
    game.apply_stone(move["source"], move["color"], move["row"], move.get("factory_id"), move.get("moon_order"))
    steps = 0
    while not game.is_over():
        search_step(game)
        steps += 1
        if steps > MAX_STEPS:
            raise RuntimeError("Partie endet nicht")
    if game.phase() == "end":
        game.end_scoring_json()
    scores = game.scores()
    return {"own": scores[player], "opp": scores[1 - player], "margin": scores[player] - scores[1 - player],
            "steps": steps, "seconds": time.time() - started}


def run_position(position: dict) -> dict:
    cpu_started = time.process_time()
    out = {k: position[k] for k in ("artifact", "game_index", "game_seed", "move_index", "round", "class", "direct",
                                    "also_start_stone", "played_cost", "played_takes_stone", "played", "log_lines",
                                    "log_confirmed")}
    out["candidates"] = len(position["candidates"])
    try:
        started = time.time()
        choice = choose_alternative(position)
        out["selection_seconds"] = round(time.time() - started, 3)
        alternative = choice["alternative"]
        out.update(alternative=alternative["move"], alternative_cost=alternative["cost"],
                   alternative_takes_stone=alternative["takes_stone"], basis=choice["basis"],
                   alternative_search=choice["alternative_search"], played_search=choice["played_search"],
                   order_variants=choice["order_variants"], order_basis=choice["order_basis"], worlds=[])
        for k in range(_W["worlds"]):
            seed = world_seed(_W["seed"], position, k)
            state_exact, hidden = draw_world(position["pre_exact"], seed)
            arm_a = play_out(state_exact, seed, position["played"], position["player"])
            arm_b = play_out(state_exact, seed, alternative["move"], position["player"])
            out["worlds"].append({"k": k, "seed": seed, **hidden, "a": arm_a, "b": arm_b})
        for name in ("margin", "own", "opp"):
            out[f"diff_{name}"] = statistics.fmean(w["a"][name] - w["b"][name] for w in out["worlds"])
    except Exception as exc:  # noqa: BLE001 -- Stellung faellt aus, der Lauf geht weiter
        out["error"] = f"{type(exc).__name__}: {exc}"
    out["cpu_s"] = time.process_time() - cpu_started
    return out


# ---------------------------------------------------------------- Auswertung

def in_class(row: dict, name: str) -> bool:
    if "_r" in name and name.rsplit("_r", 1)[1].isdigit():
        base, round_number = name.rsplit("_r", 1)
        return row["round"] == int(round_number) and in_class(row, base)
    if name in ("floor_sun", "floor_moon"):
        from_moon = row["played"]["source"].endswith("MOON")
        return row["class"] == "floor" and from_moon == (name == "floor_moon")
    if name == "floor_direct":
        return row["class"] == "floor" and row["direct"]
    if name == "floor_overflow":
        return row["class"] == "floor" and not row["direct"]
    return row["class"] == name


def cluster_ratio(totals: list[float], counts: list[int]) -> dict:
    """Mittel je Stellung ueber alle Paare (Summe / Zahl), SE aus den Paar-Resten (Verhaeltnisschaetzer)."""
    positions = sum(counts)
    mean = sum(totals) / positions
    clusters = len(totals)
    se = None
    if clusters > 1:
        residual_sq = sum((t - mean * n) ** 2 for t, n in zip(totals, counts))
        se = (clusters / (clusters - 1) * residual_sq) ** 0.5 / positions
    return {"mean": mean, "se": se, "z": mean / se if se else None}


def class_names(rows: list[dict]) -> list[str]:
    names = list(CLASS_NAMES) + ["floor_sun", "floor_moon"]
    rounds = sorted({r["round"] for r in rows})
    if len(rounds) > 1:
        names += [f"{base}_r{r}" for base in ("floor", "start_stone") for r in rounds]
    return names


def summarize(rows: list[dict], boards: int, pairs: list[tuple]) -> dict:
    """Je Klasse das Mittel je Stellung; Einheit der SE ist das PARTIE-PAAR (`game_seed`): die zwei Partien
    eines Paars teilen Ziehung und Auslage, ihre Stellungen sind nicht unabhaengig. Paare ohne Stellung der
    Klasse zaehlen mit Summe 0 mit."""
    out = {}
    for name in class_names(rows):
        subset = [r for r in rows if "error" not in r and in_class(r, name)]
        entry = {"positions": len(subset), "positions_per_board": len(subset) / boards if boards else None,
                 "games": len({(r["artifact"], r["game_index"]) for r in subset}), "pairs": len(pairs)}
        if subset:
            by_pair: dict = {pair: [] for pair in pairs}
            for r in subset:
                by_pair[(r["artifact"], r["game_seed"])].append(r)
            counts = [len(group) for group in by_pair.values()]
            for field in ("diff_margin", "diff_own", "diff_opp"):
                totals = [sum(r[field] for r in group) for group in by_pair.values()]
                entry[field] = cluster_ratio(totals, counts)
            margin = entry["diff_margin"]
            entry["margin_per_board"] = margin["mean"] * entry["positions_per_board"] if boards else None
            entry["margin_per_board_se"] = (margin["se"] * entry["positions_per_board"]
                                            if boards and margin["se"] is not None else None)
            entry["played_cost_mean"] = statistics.fmean(r["played_cost"] for r in subset)
            entry["share_diff_negative"] = sum(r["diff_margin"] < 0 for r in subset) / len(subset)
            entry["share_diff_positive"] = sum(r["diff_margin"] > 0 for r in subset) / len(subset)
            entry["share_basis_q"] = sum(r["basis"] == "q" for r in subset) / len(subset)
            entry["alternative_visits_mean"] = statistics.fmean(r["alternative_search"]["visits"] for r in subset)
            entry["share_order_choice"] = sum(r.get("order_variants", 1) > 1 for r in subset) / len(subset)
        out[name] = entry
    return out


def print_summary(title: str, boards: int, summary: dict):
    print(f"\n== {title}: {boards} Bretter der Fokus-Seite (diff = gespielt minus Alternative)")
    for name, e in summary.items():
        if not e["positions"]:
            print(f"  {name:15s} keine Stellung")
            continue
        m, own, opp = e["diff_margin"], e["diff_own"], e["diff_opp"]
        spread = f"SE {m['se']:.2f}, z {m['z']:.2f}" if m["z"] is not None else "SE nicht bestimmbar"
        print(f"  {name:15s} {e['positions']} Stellungen in {e['games']} Partien ({e['positions_per_board']:.3f} je Brett): "
              f"Margin {m['mean']:+.2f} ({spread}), je Brett {e['margin_per_board']:+.3f}, "
              f"eigene {own['mean']:+.2f}, Gegner {opp['mean']:+.2f}, "
              f"Kosten {e['played_cost_mean']:.2f}, Anteil diff<0 {e['share_diff_negative']:.0%}, "
              f"diff>0 {e['share_diff_positive']:.0%}, Wahl ueber Q {e['share_basis_q']:.0%}")


def relative(path: str) -> str:
    try:
        return pathlib.Path(path).resolve().relative_to(ROOT).as_posix()
    except ValueError:
        return pathlib.Path(path).name


TIMING_KEYS = ("seconds", "cpu_s", "selection_seconds")


def without_timing(value):
    """Zeile ohne Zeitfelder: der Rest muss auf jeder Maschine gleich herauskommen."""
    if isinstance(value, dict):
        return {k: without_timing(v) for k, v in value.items() if k not in TIMING_KEYS}
    if isinstance(value, list):
        return [without_timing(v) for v in value]
    return value


def compare_with_reference(rows: list[dict], reference_path: str) -> int:
    """Vergleicht die Zeilen dieses Laufs mit einem Zeilenprotokoll; Rueckgabe = Zahl der Abweichungen."""
    position = lambda r: (r["artifact"], r["game_index"], r["move_index"])
    with open(reference_path, encoding="utf-8") as handle:
        reference = {position(r): r for r in (json.loads(line) for line in handle if line.strip())}
    own = {position(r): r for r in rows}
    mismatches = 0
    for key in sorted(set(reference) | set(own)):
        if key not in reference or key not in own:
            mismatches += 1
            print(f"  ROT {key}: fehlt {'in der Referenz' if key not in reference else 'in diesem Lauf'}", flush=True)
            continue
        ours, theirs = without_timing(own[key]), without_timing(reference[key])
        fields = sorted(k for k in set(ours) | set(theirs) if ours.get(k) != theirs.get(k))
        if fields:
            mismatches += 1
            print(f"  ROT {key}: Felder {fields}", flush=True)
    verdict = "GRUEN" if mismatches == 0 else "ROT"
    print(f"Vergleich mit der Referenz: {verdict}, {len(own)} Zeilen, {len(reference)} in der Referenz, "
          f"{mismatches} Abweichungen", flush=True)
    return mismatches


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--artifact", action="append", required=True)
    parser.add_argument("--focus-side", required=True)
    parser.add_argument("--model", default=str(ROOT / DEFAULT_MODEL))
    parser.add_argument("--spec", default=str(ROOT / DEFAULT_SPEC))
    parser.add_argument("--rounds", default="5", help="Runden, mit Komma getrennt")
    parser.add_argument("--worlds", type=int, default=2)
    parser.add_argument("--workers", type=int, default=4)
    parser.add_argument("--sims", type=int, default=400, help="Basis-Sims wie in der Arena (sims_a)")
    parser.add_argument("--c-puct", type=float, default=1.5)
    parser.add_argument("--limit-positions", type=int, default=None, help="nur die ersten N Stellungen je Artefakt")
    parser.add_argument("--seed", type=int, default=20261228)
    parser.add_argument("--count-only", action="store_true", help="nur nachspielen und Stellungen zaehlen")
    parser.add_argument("--rank", choices=("q", "visits"), default="q",
                        help="Rang der Kandidaten: hoechstes Q (Runde-5-Lauf) oder meiste Besuche, dann Q")
    parser.add_argument("--resume", action="store_true", help="Zeilenprotokoll <out>.rows.jsonl uebernehmen")
    parser.add_argument("--print-positions", action="store_true", help="jede Stellung als JSON-Zeile ausgeben")
    parser.add_argument("--check-against", help="Zeilenprotokoll einer anderen Maschine; Abweichung = Exit-Code 1")
    parser.add_argument("--out")
    args = parser.parse_args()

    os.environ["MOSAIC_ENTITY_NATIVE"] = "1"
    os.environ["RAYON_NUM_THREADS"] = "1"
    started = time.time()
    rounds = sorted({int(x) for x in args.rounds.split(",")})
    config = {"focus_side": args.focus_side, "model": str(pathlib.Path(args.model).resolve()),
              "spec": str(pathlib.Path(args.spec).resolve()), "rounds": rounds, "worlds": args.worlds,
              "sims": args.sims, "c_puct": args.c_puct, "seed": args.seed, "rank": args.rank}
    arenas = []
    worker_cpu = 0.0
    resumed: list[dict] = []
    rows_log = None
    if args.out and not args.count_only:
        rows_path = args.out + ".rows.jsonl"
        if args.resume and os.path.exists(rows_path):
            with open(rows_path, encoding="utf-8") as handle:
                resumed = [json.loads(line) for line in handle if line.strip()]
            resumed = [r for r in resumed if "error" not in r]
            worker_cpu += sum(r["cpu_s"] for r in resumed)
        rows_log = open(rows_path, "a" if args.resume else "w", encoding="utf-8")
    context = multiprocessing.get_context("spawn")
    with context.Pool(args.workers, initializer=worker_init, initargs=(config,)) as pool:
        for path in args.artifact:
            with open(path, encoding="utf-8") as handle:
                games = json.load(handle)["games"]
            name = os.path.basename(path)
            tasks = [(name, i, g) for i, g in enumerate(games) if args.focus_side in g["side_names"]]
            if not tasks:
                raise SystemExit(f"{name}: keine Partie mit Seite {args.focus_side}")
            print(f"# {name}: {len(tasks)} Partien, Fokus {args.focus_side}", flush=True)
            positions: list[dict] = []
            pairs: set = set()
            dropped: dict = {}
            boards = replayed = 0
            # mit Grenze partienweise in Reihenfolge, damit nur so viel nachgespielt wird wie noetig
            batch = args.workers if args.limit_positions else len(tasks)
            for offset in range(0, len(tasks), batch):
                for result in pool.imap(collect_game, tasks[offset:offset + batch]):
                    replayed += 1
                    boards += result["complete"]
                    if result["complete"]:
                        pairs.add((name, result["game_seed"]))
                    worker_cpu += result["cpu_s"]
                    positions.extend(result["positions"])
                    for key, count in result["dropped"].items():
                        dropped[key] = dropped.get(key, 0) + count
                    if replayed % 50 == 0 or replayed == len(tasks):
                        print(f"  {replayed}/{len(tasks)} Partien nachgespielt, {len(positions)} Stellungen, "
                              f"{time.time() - started:.0f} s", flush=True)
                if args.limit_positions and len(positions) >= args.limit_positions:
                    break
            if args.limit_positions:
                positions = positions[:args.limit_positions]
            counts = {n: sum(in_class(p, n) for p in positions) for n in CLASS_NAMES}
            print(f"  {boards} von {replayed} Partien vollstaendig; Stellungen {counts}, verworfen {dropped}; "
                  f"{time.time() - started:.0f} s", flush=True)
            if args.count_only:
                continue
            rows: list[dict] = [r for r in resumed if r["artifact"] == name]
            finished = {(r["game_index"], r["move_index"]) for r in rows}
            todo = [p for p in positions if (p["game_index"], p["move_index"]) not in finished]
            random.Random(args.seed).shuffle(todo)   # jeder Anfang des Laufs ist eine Zufallsstichprobe
            if rows:
                print(f"  {len(rows)} Stellungen aus dem Zeilenprotokoll uebernommen, {len(todo)} offen", flush=True)
            step = 1 if len(positions) <= 20 else 10
            for done, row in enumerate(pool.imap_unordered(run_position, todo, chunksize=1), len(rows) + 1):
                rows.append(row)
                worker_cpu += row["cpu_s"]
                if rows_log:
                    rows_log.write(json.dumps(row, ensure_ascii=False) + "\n")
                    rows_log.flush()
                if "error" in row:
                    print(f"  FEHLER Partie {row['game_index']} Zug {row['move_index']}: {row['error']}", flush=True)
                if done % step == 0 or done == len(positions):
                    print(f"  {done}/{len(positions)} Stellungen ausgespielt, {time.time() - started:.0f} s", flush=True)
            rows.sort(key=lambda r: (r["game_index"], r["move_index"]))
            if args.print_positions:   # Rauchtest: jede Stellung zum Nachpruefen ausschreiben
                for row in rows:
                    print("  " + json.dumps({k: v for k, v in row.items() if k != "cpu_s"}, ensure_ascii=False), flush=True)
            arenas.append({"artifact": name, "boards": boards, "games_replayed": replayed, "dropped": dropped,
                           "pairs": sorted(pairs), "summary": summarize(rows, boards, sorted(pairs)),
                           "positions": rows})

    if rows_log:
        rows_log.close()
    if args.count_only:
        print(f"\nnur gezaehlt, {time.time() - started:.0f} s", flush=True)
        return 0

    all_rows = [r for a in arenas for r in a["positions"]]
    total_boards = sum(a["boards"] for a in arenas)
    pooled = summarize(all_rows, total_boards, [tuple(pair) for a in arenas for pair in a["pairs"]])
    for arena in arenas:
        print_summary(arena["artifact"], arena["boards"], arena["summary"])
    if len(arenas) > 1:
        print_summary("gepoolt", total_boards, pooled)

    playouts = [w[arm] for r in all_rows for w in r.get("worlds", []) for arm in ("a", "b")]
    selections = [r["selection_seconds"] for r in all_rows if "selection_seconds" in r]
    per_playout = statistics.fmean(p["seconds"] for p in playouts) if playouts else None
    try:
        version = importlib.metadata.version("mosaic_rust")
    except importlib.metadata.PackageNotFoundError:
        version = None
    wall = time.time() - started
    output = {
        "probe": "floor_choice_twin_probe",
        "config": dict(config, model=relative(args.model), spec=relative(args.spec)),
        "mosaic_rust_version": version,
        "mosaic_env": {k: v for k, v in os.environ.items() if k.startswith("MOSAIC_")},
        "arenas": arenas, "pooled": pooled, "errors": sum("error" in r for r in all_rows),
        "resumed_rows": len(resumed),   # > 0: Wanduhr unten zaehlt nur den letzten Abschnitt
        "playouts": len(playouts),
        "selection_seconds_mean": statistics.fmean(selections) if selections else None,
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(worker_cpu, 1), "threads": args.workers,
                     "s_je_partie": round(per_playout, 3) if per_playout is not None else None},
    }
    print(f"\nLaufzeit {wall:.0f} s Wanduhr, {args.workers} Prozesse, {len(playouts)} Ausspielungen"
          + (f" zu {per_playout:.2f} s" if playouts else "")
          + (f", Auswahl-Suche {output['selection_seconds_mean']:.2f} s" if selections else ""), flush=True)
    if args.out:
        with open(args.out, "w", encoding="utf-8") as handle:
            json.dump(output, handle, indent=1, ensure_ascii=False)
        print(f"geschrieben: {relative(args.out)}", flush=True)
    if args.check_against and compare_with_reference(all_rows, args.check_against):
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
