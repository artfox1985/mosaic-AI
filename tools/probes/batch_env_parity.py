# -*- coding: utf-8 -*-
"""Abnahme P0 (a) und (b) der gebuendelten Umgebung (evaluations/PREREG_ppo_entity_training.md par.5).

(a) Paritaet Zug fuer Zug: dieselben Seeds und dieselben Aktionen ergeben in `mosaic_rust.BatchEnv`
    und in `mosaic_rust.PyGame` denselben Zustand. Verglichen wird `state_json_exact()` beider Seiten
    (ohne die Log-Felder: PyGame schreibt zusaetzlich `#a`-Zeilen, py.rs:904-910) an JEDER Stelle,
    an der beide Seiten denselben Zug abgeschlossen haben.
(b) Legalitaetsmaske gleich der Engine-Zugliste: an denselben Stellen
    * Drafting: Menge der Masken-IDs == Menge der `id` in `PyGame.state_json()["valid_moves"]`
      (serialize.rs:607-735, eigener Erzeugerpfad ueber generate_*/validate_*); leere Zugliste
      == Maske {0} (Pass als Rueckfall von game::drafting_actions).
    * Tiling: Reihen der Platzierungs-IDs == `valid_tiling_rows` des Spielers, Reihen der Chip-IDs
      == `chippable_tiling_rows`, Zahl der Platzierungs-Entscheidungen == `pending_tiling_count`,
      `end_tiling` genau dann legal, wenn keine Platzierung offen ist; jede Platzierung hat eine
      eigene ID (Zellen-ID `features.rs::tiling_cell_action_id`, keine Kollision).
    * Startsetzung: `valid_moves` nennt denselben setzenden Spieler.
    * Jede legale Entscheidung: Python-Spiegel `neural_net.action_to_id(env)` == Engine-ID;
      Tiling-Platzierungen gegen `batch_env_api.tiling_cell_action_id` (Musterreihe, Zielzelle 6x6);
      Stapelplatten-Wahlen gegen `batch_env_api.draw_stack_slot_action_id` (pending_index ohne Deckel,
      `features.rs::draw_stack_slot_action_id`), pending_index unabhaengig aus PyGames
      `pending_stack_draw` nachgerechnet; die `dome_stack_choose`-Eintraege von `valid_moves` werden fuer
      den Mengenvergleich ebenso umgerechnet (PyGame selbst rechnet `action_to_id` mit Deckel).
    * Stapelzug in zwei Stufen (nur BatchEnv, engine/src/batch_env.rs Modulkopf): PyGame kennt nur die
      zusammengelegte Wahl. Im Zieh-Zustand ersetzt "stop" (`batch_env_api.DRAW_STACK_STOP_ACTION_ID`)
      fuer den Mengenvergleich alle `dome_stack_choose`-Eintraege von `valid_moves`; nach "stop" gelten
      NUR diese Eintraege (ohne Peek). "stop" wird nicht an PyGame gegeben; der Zustand danach muss
      gleich dem davor sein und wird verglichen.
    * Chip-Vollendung in Stufen (nur BatchEnv): nach der Reihenwahl (ID 395 + Reihe) waehlt die Policy
      die Chips EINZELN (`batch_env_api.chip_pick_action_id`, Abschluss `CHIP_FINISH_ACTION_ID`); PyGame
      kennt nur die gierige Komplettierung (`apply_tiling_chips`) und die explizite
      (`apply_tiling_chips_with`). Die Reihenwahl und die Einzelwahlen werden gepuffert; der Eintrag, mit
      dem BatchEnv die Allokation anwendet (`applied_chips`), geht an PyGame: gleich der gierigen ->
      `apply_tiling_chips`, sonst `apply_tiling_chips_with` mit denselben Hand-Indizes. Masken-Pruefung in
      der Stufe: nur Chip-IDs, Python-Spiegel der Chip-Art aus den Farben, und direkt nach der
      Reihenwahl ist die Menge der waehlbaren Chip-Arten gleich der Vereinigung der Arten aller
      Allokationen aus PyGames `chip_allocations_json` (unabhaengiger Erzeugerpfad
      `round_end::chip_allocations`). Gezaehlt werden angewandte gierige und nicht-gierige Allokationen;
      GRUEN verlangt mindestens eine nicht-gierige.

GRANULARITAET: `PyGame` kennt weder Mond- noch Rueckgabeknoten (die setzt nur die Spielschleife,
self_play.rs:6043-6047) und legt Kuppel, Stapelwahl und Startsetzung in EINEM Aufruf samt Rotation.
Darum laeuft (a)/(b) mit `extended_nodes=False, skip_forced=False`; zweistufige Zuege
(Slot -> Rotation) werden gepuffert und erst nach der Rotation an PyGame gegeben, verglichen wird
nur dazwischen nicht. Teil (c-smoke) faehrt zusaetzlich Partien MIT erweiterten Knoten bis zum Ende
(kein PyGame-Gegenstueck) und zaehlt Abbrueche.

Zufallspolitik: gleichverteilt ueber die legalen IDs, eigener RNG je Partie (Seed fest).

Aufruf (NICHT gestartet; Laufzeit ungemessen):
    python -u tools/probes/batch_env_parity.py --games 100 --out evaluations/artifacts/batch_env_parity.json
"""
from __future__ import annotations

import argparse
import json
import pathlib
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[2]
for _p in (ROOT, ROOT / "engine" / "py", ROOT / "tools", ROOT / "tools" / "ppo"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

import numpy as np  # noqa: E402

import batch_env_api as api  # noqa: E402
import mosaic_rust  # noqa: E402
from runtime_block import laufzeit_block  # noqa: E402  konvention-ok: Pflichtblock-Helfer

NAMES = ("P1", "P2")  # wie GameSlot::new in batch_env.rs


def strip_logs(state: dict) -> dict:
    return {k: v for k, v in state.items() if not k.startswith("log")}


def first_diff(a, b, path="$"):
    """Erster abweichender Pfad zweier JSON-Werte, None bei Gleichheit."""
    if type(a) is not type(b):
        return f"{path}: Typ {type(a).__name__} != {type(b).__name__}"
    if isinstance(a, dict):
        for k in sorted(set(a) | set(b)):
            if k not in a or k not in b:
                return f"{path}.{k}: nur auf einer Seite"
            d = first_diff(a[k], b[k], f"{path}.{k}")
            if d:
                return d
        return None
    if isinstance(a, list):
        if len(a) != len(b):
            return f"{path}: Laenge {len(a)} != {len(b)}"
        for i, (x, y) in enumerate(zip(a, b)):
            d = first_diff(x, y, f"{path}[{i}]")
            if d:
                return d
        return None
    return None if a == b else f"{path}: {a!r} != {b!r}"


def apply_to_pygame(pg, entry: dict, buffer: dict | None):
    """Eine BatchEnv-Entscheidung an PyGame geben. Rueckgabe: neuer Puffer (None = Zug abgeschlossen)."""
    kind = entry["kind"]
    if kind == "start_slot":
        return entry
    if kind == "start_rotation":
        pg.apply_start_tile(entry["player"], entry["tile_id"], entry["slot_row"], entry["slot_col"],
                            entry["rotation"])
        return None
    if kind == "stone":
        pg.apply_stone(entry["source"], entry["color"], entry["row"], entry["factory_id"], entry["moon_order"])
        return None
    if kind in ("dome_slot", "stack_slot"):
        return entry
    if kind == "dome_rotation":
        if buffer is None:
            raise RuntimeError("Rotation ohne gepufferten Slot")
        if buffer["kind"] == "dome_slot":
            pg.apply_dome(buffer["tile_id"], buffer["slot_row"], buffer["slot_col"], entry["rotation"])
        else:
            pg.apply_dome_stack_choose(buffer["chosen_id"], buffer["slot_row"], buffer["slot_col"],
                                       entry["rotation"], buffer["return_order"])
        return None
    if kind == "stack_peek":
        pg.apply_dome_stack_peek()
        return None
    if kind == "stack_stop":
        # Nur BatchEnv: "aufhoeren zu ziehen" aendert den Zustand nicht; PyGames Wahl folgt erst mit
        # dem naechsten Eintrag (stack_slot -> dome_rotation).
        return None
    if kind == "bonus_chip":
        pg.apply_bonus_chip(entry["factory_id"])
        return None
    if kind == "pass":
        pg.apply_pass()
        return None
    if kind == "tiling":
        pg.apply_tiling(entry["player"], entry["pattern_row"], entry["slot_row"], entry["slot_col"],
                        entry["space_index"])
        return None
    if kind == "use_chips":
        # Nur Stufe 1 (Reihenwahl); PyGame bekommt die Allokation erst mit `applied_chips`.
        return entry
    if kind in ("chip_pick", "chip_finish"):
        if buffer is None or buffer["kind"] != "use_chips":
            raise RuntimeError("Chip-Einzelwahl ohne gepufferte Reihenwahl")
        ac = entry.get("applied_chips")
        if ac is None:
            return buffer
        if ac["pattern_row"] != buffer["pattern_row"]:
            raise RuntimeError(f"Allokation fuer Reihe {ac['pattern_row']}, gewaehlt war {buffer['pattern_row']}")
        if ac["greedy"]:
            pg.apply_tiling_chips(entry["player"], ac["pattern_row"])
        else:
            pg.apply_tiling_chips_with(entry["player"], ac["pattern_row"], list(ac["indices"]))
        return None
    if kind == "end_tiling":
        pg.end_tiling(entry["player"])
        return None
    raise RuntimeError(f"Entscheidungsart {kind!r} hat kein PyGame-Gegenstueck (extended_nodes aus?)")


def check_mask(env_legal: list, mask_ids: set, py_state: dict, pg, phase: int, to_move: int, action_to_id) -> list:
    """Teil (b) an einer ausgerichteten Stelle; Rueckgabe: Liste der Abweichungen (Text)."""
    problems = []
    for e in env_legal:
        if e["kind"] == "tiling":
            # Tiling-Platzierung: Zellen-ID (features.rs::tiling_cell_action_id), nicht action_to_id.
            row6 = e["slot_row"] * 2 + e["space_index"] // 2
            col6 = e["slot_col"] * 2 + e["space_index"] % 2
            if (row6, col6) != (e["row6"], e["col6"]):
                problems.append(f"Zielzelle ({e['row6']},{e['col6']}) != aus Slot/Feld ({row6},{col6}) fuer {e}")
            mirror = api.tiling_cell_action_id(e["pattern_row"], row6, col6)
        elif e["kind"] == "stack_stop":
            mirror = api.DRAW_STACK_STOP_ACTION_ID
        elif e["kind"] == "stack_slot":
            # Stapelplatten-Wahl: ID ohne Deckel (features.rs::draw_stack_slot_action_id), nicht action_to_id.
            pending_ids = [t["id"] for t in py_state.get("pending_stack_draw", [])]
            p_idx = api.draw_stack_pending_index(pending_ids, e["chosen_id"])
            if p_idx != e["env"]["pending_index"]:
                problems.append(f"pending_index {e['env']['pending_index']} != aus PyGame {p_idx} fuer {e}")
            mirror = api.draw_stack_slot_action_id(p_idx, e["slot_row"], e["slot_col"])
        else:
            mirror = action_to_id(e["env"])
        if mirror != e["id"]:
            problems.append(f"Python-Spiegel {mirror} != Engine-ID {e['id']} fuer {e['env']}")
    if phase == api.PHASE_START_SLOT:
        vm = py_state.get("valid_moves", [])
        if not (len(vm) == 1 and vm[0].get("type") == "start_tile_pending" and vm[0].get("player") == to_move):
            problems.append(f"Startsetzung: valid_moves {vm} passt nicht zu Spieler {to_move}")
    elif phase == api.PHASE_DRAFTING:
        pending_ids = [t["id"] for t in py_state.get("pending_stack_draw", [])]
        py_ids, py_choose = set(), set()
        for m in py_state.get("valid_moves", []):
            if m.get("type") == "dome_stack_choose":
                py_choose.add(api.draw_stack_slot_action_id(api.draw_stack_pending_index(pending_ids, m["chosen_id"]),
                                                            m["slot_row"], m["slot_col"]))
            elif "id" in m:
                py_ids.add(m["id"])
        # Stapelzug in zwei Stufen: nach "stop" (BatchEnv bietet Stapelwahlen an) nur die Wahlen; davor
        # ersetzt "stop" die Wahlen.
        env_kinds = {e["kind"] for e in env_legal}
        if py_choose:
            if "stack_slot" in env_kinds:
                py_ids = py_choose
            else:
                py_ids.add(api.DRAW_STACK_STOP_ACTION_ID)
        if "stack_stop" in env_kinds and not py_choose:
            problems.append("stop legal, aber PyGame bietet keine Stapelwahl an")
        stack_ids = [e["id"] for e in env_legal if e["kind"] == "stack_slot"]
        if len(set(stack_ids)) != len(stack_ids):
            problems.append(f"Stapel-Slot-ID-Kollision: {len(stack_ids)} Wahlen auf {len(set(stack_ids))} IDs")
        if not py_ids:
            py_ids = {0}
        if py_ids != mask_ids:
            problems.append(f"Drafting: Maske-PyGame {sorted(mask_ids - py_ids)}, PyGame-Maske {sorted(py_ids - mask_ids)}")
    elif phase == api.PHASE_TILING:
        place_ids = [e["id"] for e in env_legal if e["kind"] == "tiling"]
        place_rows = {api.tiling_cell_from_action_id(i)[0] for i in mask_ids if i in api.TILING_CELL_ID_RANGE}
        chip_rows = {i - 395 for i in mask_ids if i in api.USE_CHIPS_ID_RANGE}
        if len(set(place_ids)) != len(place_ids):
            problems.append(f"Tiling-ID-Kollision: {len(place_ids)} Platzierungen auf {len(set(place_ids))} IDs")
        if len(mask_ids) != len(env_legal):
            problems.append(f"Tiling: {len(env_legal)} Entscheidungen auf {len(mask_ids)} Masken-IDs")
        py_place = {r["ri"] for r in py_state.get("valid_tiling_rows", []) if r["pi"] == to_move and r.get("placeable")}
        py_chip = {r["ri"] for r in py_state.get("chippable_tiling_rows", []) if r["pi"] == to_move}
        n_place_env = sum(1 for e in env_legal if e["kind"] == "tiling")
        n_place_py = pg.pending_tiling_count(to_move)
        if place_rows != py_place:
            problems.append(f"Tiling-Reihen {sorted(place_rows)} != {sorted(py_place)}")
        if chip_rows != py_chip:
            problems.append(f"Chip-Reihen {sorted(chip_rows)} != {sorted(py_chip)}")
        if n_place_env != n_place_py:
            problems.append(f"Platzierungen {n_place_env} != pending_tiling_count {n_place_py}")
        if (api.END_TILING_ID in mask_ids) != (n_place_py == 0):
            problems.append(f"end_tiling legal={api.END_TILING_ID in mask_ids}, offene Platzierungen {n_place_py}")
    return problems


def check_chip_stage(env_legal: list, mask_ids: set, py_state: dict, pg, to_move: int, buffer: dict,
                     first_pick: bool) -> list:
    """Masken-Pruefung in der Chip-Zwischenstufe (nach der Reihenwahl, Allokation noch offen)."""
    problems = []
    for e in env_legal:
        if e["kind"] == "chip_pick":
            mirror = api.chip_pick_action_id(api.bonus_chip_kind(e["colors"]))
            if e["chip_kind"] != api.chip_kind_from_action_id(e["id"]):
                problems.append(f"chip_kind {e['chip_kind']} != aus ID {e['id']}")
        elif e["kind"] == "chip_finish":
            mirror = api.CHIP_FINISH_ACTION_ID
        else:
            problems.append(f"in der Chip-Stufe legal: {e['kind']}")
            continue
        if mirror != e["id"]:
            problems.append(f"Python-Spiegel {mirror} != Engine-ID {e['id']} fuer {e}")
        if e.get("pattern_row") != buffer["pattern_row"]:
            problems.append(f"Zielreihe {e.get('pattern_row')} != gewaehlt {buffer['pattern_row']}")
    if len(mask_ids) != len(env_legal):
        problems.append(f"Chip-Stufe: {len(env_legal)} Entscheidungen auf {len(mask_ids)} Masken-IDs")
    if first_pick:
        # Direkt nach der Reihenwahl: waehlbare Arten == Arten aller Allokationen (PyGame-Pfad).
        hand = py_state["players"][to_move]["bonus_chips"]
        allocs = json.loads(pg.chip_allocations_json(to_move, buffer["pattern_row"]))
        want = {api.chip_pick_action_id(api.bonus_chip_kind(hand[i]["colors"])) for a in allocs for i in a}
        got = {e["id"] for e in env_legal if e["kind"] == "chip_pick"}
        if not allocs:
            problems.append(f"Reihe {buffer['pattern_row']} gewaehlt, aber PyGame kennt keine Allokation")
        if got != want:
            problems.append(f"erste Chip-Wahl {sorted(got)} != Arten der Allokationen {sorted(want)}")
    return problems


def run_parity(n_games: int, seed_base: int, threads: int, progress_every: int) -> dict:
    import neural_net  # Python-Spiegel von features.rs::action_to_id (neural_net.py:991)

    env = mosaic_rust.BatchEnv(n_games, skip_forced=False, extended_nodes=False, start_by_policy=True,
                               record_applied=True, threads=threads)
    api.check_phase_codes(env)
    seeds = [seed_base + i for i in range(n_games)]
    firsts = [i % 2 for i in range(n_games)]
    env.reset(seeds, firsts)
    pgs = [mosaic_rust.PyGame(NAMES, firsts[i], seeds[i]) for i in range(n_games)]
    rngs = [np.random.default_rng(s ^ 0xA5A5) for s in seeds]
    buffers: list = [None] * n_games
    broken = [False] * n_games
    state_mismatch, mask_mismatch = [], []
    n_state_cmp = n_mask_cmp = 0
    n_actions_total = 0
    n_stack_stops = 0  # angewandte "stop" (Zustand danach gegen PyGame verglichen)
    n_chip_greedy = n_chip_non_greedy = 0  # an PyGame gegebene Allokationen
    n_chip_stage_checks = 0  # Masken-Pruefungen in der Chip-Stufe
    first_pick = [False] * n_games  # Chip-Stufe direkt nach der Reihenwahl

    def compare_states(i: int, where: str) -> bool:
        nonlocal n_state_cmp
        a = strip_logs(json.loads(env.state_json_exact(i)))
        b = strip_logs(json.loads(pgs[i].state_json_exact()))
        n_state_cmp += 1
        d = first_diff(a, b)
        if d:
            state_mismatch.append({"game": i, "seed": seeds[i], "where": where, "diff": d})
            broken[i] = True
            return False
        return True

    for i in range(n_games):
        compare_states(i, "start")

    step_no = 0
    while True:
        ob = api.observe(env)
        live = ~ob.done
        if not live.any():
            break
        actions = np.full(n_games, -1, dtype=np.int64)
        for i in np.nonzero(live)[0]:
            mask_ids = set(np.flatnonzero(ob.mask[i]).tolist())
            buf = buffers[i]
            if buf is not None and not broken[i] and buf["kind"] == "use_chips":
                py_state = json.loads(pgs[i].state_json_exact())
                legal = json.loads(env.legal_actions_json(int(i)))
                probs = check_chip_stage(legal, mask_ids, py_state, pgs[i], int(ob.to_move[i]), buf, first_pick[i])
                n_chip_stage_checks += 1
                if probs:
                    mask_mismatch.append({"game": int(i), "seed": seeds[i], "step": step_no,
                                          "phase": int(ob.phase[i]), "problems": probs})
            if buffers[i] is None and not broken[i]:
                py_state = json.loads(pgs[i].state_json_exact())
                legal = json.loads(env.legal_actions_json(int(i)))
                probs = check_mask(legal, mask_ids, py_state, pgs[i], int(ob.phase[i]), int(ob.to_move[i]),
                                   neural_net.action_to_id)
                n_mask_cmp += 1
                if probs:
                    mask_mismatch.append({"game": int(i), "seed": seeds[i], "step": step_no,
                                          "phase": int(ob.phase[i]), "problems": probs})
            ids = sorted(mask_ids)
            actions[i] = ids[int(rngs[i].integers(0, len(ids)))]
        _rewards, _done, finished = api.step(env, actions)
        n_actions_total += int(live.sum())
        for i in np.nonzero(live)[0]:
            if broken[i]:
                continue
            applied = json.loads(env.last_applied_json(int(i)))
            if len(applied) != 1:
                state_mismatch.append({"game": int(i), "seed": seeds[i], "where": f"step {step_no}",
                                       "diff": f"{len(applied)} angewandte Entscheidungen statt 1"})
                broken[i] = True
                continue
            if applied[0]["kind"] == "stack_stop":
                n_stack_stops += 1
            first_pick[i] = applied[0]["kind"] == "use_chips"
            if "applied_chips" in applied[0]:
                if applied[0]["applied_chips"]["greedy"]:
                    n_chip_greedy += 1
                else:
                    n_chip_non_greedy += 1
            try:
                buffers[i] = apply_to_pygame(pgs[i], applied[0], buffers[i])
            except Exception as e:  # PyGame lehnt den Zug ab: Paritaetsbruch, kein Absturz
                state_mismatch.append({"game": int(i), "seed": seeds[i], "where": f"step {step_no}",
                                       "diff": f"PyGame lehnt {applied[0]} ab: {e}"})
                broken[i] = True
                continue
            if finished[i]:
                if pgs[i].phase() == "end":
                    pgs[i].end_scoring_json()
                compare_states(int(i), f"Ende nach step {step_no}")
            elif buffers[i] is None:
                compare_states(int(i), f"step {step_no}")
        step_no += 1
        if progress_every and step_no % progress_every == 0:
            print(f"  Paritaet Schritt {step_no}: {int(live.sum())} Partien laufen, "
                  f"{n_state_cmp} Zustandsvergleiche, {len(state_mismatch)} Abweichungen", flush=True)

    truncated = env.truncated()
    errors = [e for e in env.errors() if e]
    return {
        "games": n_games, "seed_base": seed_base,
        "actions_total": n_actions_total, "stack_stops_applied": n_stack_stops,
        "chip_allocations_greedy_applied": n_chip_greedy,
        "chip_allocations_non_greedy_applied": n_chip_non_greedy,
        "chip_stage_mask_checks": n_chip_stage_checks,
        "state_comparisons": n_state_cmp, "state_mismatches": len(state_mismatch),
        "state_mismatch_examples": state_mismatch[:20],
        "mask_comparisons": n_mask_cmp, "mask_mismatches": len(mask_mismatch),
        "mask_mismatch_examples": mask_mismatch[:20],
        "games_broken": int(sum(broken)), "games_truncated": int(sum(truncated)),
        "engine_errors": errors[:20],
        "stats": json.loads(env.stats_json()),
    }


def run_extended_smoke(n_games: int, seed_base: int, threads: int) -> dict:
    env = mosaic_rust.BatchEnv(n_games, skip_forced=True, extended_nodes=True, start_by_policy=True,
                               threads=threads)
    env.reset([seed_base + i for i in range(n_games)], [i % 2 for i in range(n_games)])
    rng = np.random.default_rng(seed_base)
    steps = 0
    while True:
        ob = api.observe(env)
        if ob.done.all():
            break
        api.step(env, api.random_legal_actions(ob.mask, rng))
        steps += 1
    stats = json.loads(env.stats_json())
    return {
        "games": n_games, "seed_base": seed_base, "batch_steps": steps,
        "truncated": int(sum(env.truncated())),
        "engine_errors": [e for e in env.errors() if e][:20],
        "decisions_mean": float(np.mean(stats["decisions"])),
        "forced_mean": float(np.mean(stats["forced"])),
        "id_collisions_total": int(np.sum(stats["id_collisions"])),
        "tiling_id_collisions_total": int(np.sum(stats["tiling_id_collisions"])),
        "stack_slot_id_collisions_total": int(np.sum(stats["stack_slot_id_collisions"])),
        "stack_slot_states_by_drawn": np.sum(np.asarray(stats["stack_slot_states_by_drawn"]), axis=0).tolist(),
        "stack_draws": int(np.sum(stats["stack_draws"])),
        "stack_draws_own_block": int(np.sum(stats["stack_draws_own_block"])),
        "stack_draws_foreign_block": int(np.sum(stats["stack_draws_foreign_block"])),
        "chip_picks": int(np.sum(stats["chip_picks"])),
        "chip_finishes": int(np.sum(stats["chip_finishes"])),
        "chip_allocations_applied": int(np.sum(stats["chip_allocations_applied"])),
        "chip_allocations_non_greedy": int(np.sum(stats["chip_allocations_non_greedy"])),
        "winners": {"seat0": int(sum(1 for w in env.winners() if w == 0)),
                    "seat1": int(sum(1 for w in env.winners() if w == 1))},
    }


def main() -> int:
    ap = argparse.ArgumentParser(description="BatchEnv gegen PyGame: Abnahme P0 (a)/(b)")
    ap.add_argument("--games", type=int, default=100)
    ap.add_argument("--seed-base", type=int, default=20261123)
    ap.add_argument("--smoke-games", type=int, default=100, help="Partien mit erweiterten Knoten (0 = aus)")
    ap.add_argument("--threads", type=int, default=0, help="rayon-Threads der Umgebung, 0 = alle")
    ap.add_argument("--progress-every", type=int, default=50)
    ap.add_argument("--out", default="evaluations/artifacts/batch_env_parity.json")
    args = ap.parse_args()

    t0, c0 = time.monotonic(), time.process_time()
    print(f"Paritaet: {args.games} Partien ab Seed {args.seed_base}", flush=True)
    parity = run_parity(args.games, args.seed_base, args.threads, args.progress_every)
    print(f"  Zustaende: {parity['state_comparisons']} verglichen, {parity['state_mismatches']} abweichend; "
          f"Masken: {parity['mask_comparisons']} verglichen, {parity['mask_mismatches']} abweichend; "
          f"Chip-Allokationen gierig {parity['chip_allocations_greedy_applied']}, "
          f"nicht gierig {parity['chip_allocations_non_greedy_applied']}", flush=True)
    smoke = None
    if args.smoke_games:
        print(f"Erweiterte Knoten: {args.smoke_games} Partien", flush=True)
        smoke = run_extended_smoke(args.smoke_games, args.seed_base + 1_000_000, args.threads)
        print(f"  abgeschnitten {smoke['truncated']}, Entscheide je Partie {smoke['decisions_mean']:.1f}", flush=True)
    ok = (parity["state_mismatches"] == 0 and parity["mask_mismatches"] == 0
          and parity["games_truncated"] == 0 and parity["stack_stops_applied"] > 0 and (smoke is None or smoke["truncated"] == 0)
          and parity["chip_allocations_non_greedy_applied"] > 0 and parity["chip_stage_mask_checks"] > 0
          and int(np.sum(parity["stats"]["tiling_id_collisions"])) == 0
          and int(np.sum(parity["stats"]["stack_slot_id_collisions"])) == 0
          and (smoke is None or smoke["stack_slot_id_collisions_total"] == 0))
    n_games_total = args.games + (args.smoke_games or 0)
    result = {
        "tool": "batch_env_parity",
        "prereg": "evaluations/PREREG_ppo_entity_training.md par.5 P0 (a)/(b)",
        "verdict": "GRUEN" if ok else "ROT",
        "parity": parity,
        "extended_smoke": smoke,
        "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=args.threads, n_games=n_games_total),
    }
    out = pathlib.Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"Verdikt {result['verdict']}, Artefakt {out}", flush=True)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
