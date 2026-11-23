# -*- coding: utf-8 -*-
"""tools/probes/chip_allocation_probe.py -- wie oft kostet die GIERIGE Chip-Allokation etwas?

ACHTUNG (2026-11-24): gilt nur fuer den BatchEnv-Stand VOR dem Chip-Umbau (Commit "BatchEnv:
Chip-Aufteilung als Policy-Entscheidung"). Seitdem oeffnet ID 395 + Reihe nur eine Zwischenstufe,
die Chips werden einzeln gewaehlt (IDs 226-241); diese Sonde misst in der neuen Umgebung Unsinn.
Ihr Ergebnis bleibt als Messung des alten Stands gueltig (PREREG_ppo_entity_training.md par.8a).

Frage: In BatchEnv (engine/src/batch_env.rs) ist "Reihe mit Bonus-Chips komplettieren" EINE
Policy-Entscheidung je Musterreihe (`Choice::TilingChips`, ID 395 + Reihe); WELCHE Chips verbraucht
werden, entscheidet die Engine gierig (game.rs `TilingMove::UseChips` -> round_end.rs
`apply_bonus_chips_to_row` -> `greedy_chip_alloc`). Der Tiling-Loeser waehlt im echten Zug exakt
unter allen Allokationen (tiling_solver.rs `legal_steps(exact=true)` -> `chip_allocations`).
Gegenfall: Test `greedy_chip_alloc_tradeoff_in_contention` (1 statt 3 Punkte).

Reine MESSUNG, keine Engine-Aenderung. Die Allokationsregeln sind hier in Python gespiegelt
(`greedy_alloc`, `chip_allocations`, beide 1:1 nach round_end.rs), weil kein Binding sie fuer einen
BatchEnv-/Korpus-Zustand liefert (`PyGame.chip_allocations_json` braucht ein PyGame). Der Spiegel
wird im Lauf zweifach geprueft: (a) die Engine-Testfaelle (Selbsttest beim Start), (b) jedes Mal,
wenn die Policy in BatchEnv eine TilingChips-ID waehlt, wird der vorhergesagte gierige Rest gegen
den tatsaechlichen Engine-Zustand danach verglichen.

Wertmass: `tiling_candidates_json(state, p, k=1)` (lib.rs, `top_k_tilings`, EXAKTE Allokationen,
Knotenbudget 2000) liefert die maximalen Tiling-Punkte eines Zustands. Je Reihe r:
    V_a = top1(S nach Allokation a), V_g = top1(S nach gieriger Allokation)
    Verlust_lokal = max_a V_a - V_g        (exakte Fortsetzung, nur DIESE Chip-Wahl gierig)
Je Zustand zusaetzlich:
    Verlust_gesamt = top1(S) - G(S),  G(S) = estimated_score - Strafen
                     (= solve_max_tiling_points, gierige Chips UEBERALL, tiling_solver.rs:306/512)
Einheit beider: Tiling-Punkte des Loesers (Platzierungs- und Spezialpunkte der laufenden Runde).

    python -u tools/probes/chip_allocation_probe.py --games 200 --corpus-files 40 \
        --out evaluations/artifacts/chip_allocation_probe_20261123.json
"""
from __future__ import annotations

import argparse
import gzip
import json
import pathlib
import pickle
import sys
import time
from collections import defaultdict
from itertools import combinations

ROOT = pathlib.Path(__file__).resolve().parents[2]
for _p in (ROOT, ROOT / "engine" / "py", ROOT / "tools", ROOT / "tools" / "ppo"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

import numpy as np  # noqa: E402

CHIP_ALLOC_CAP = 14                 # round_end.rs:496
BROKEN_PENALTIES = [-1, -2, -3, -4]  # board.rs:213
MARKER_PENALTY = -2                 # board.rs:226
USE_CHIPS_BASE = 395                # batch_env_api.USE_CHIPS_ID_RANGE


# ── Spiegel der Allokationsregeln (round_end.rs:509-608) ─────────────────────

def greedy_alloc(chips, color, missing):
    """round_end.rs `greedy_chip_indices`: je fehlendem Feld 2 farbgleiche (die ersten zwei im
    Pool), sonst die ersten 3 beliebigen. Rueckgabe: ORIGINAL-Indizes oder None."""
    pool = list(range(len(chips)))
    consumed = []
    for _ in range(missing):
        same = [i for i in pool if color in chips[i]]
        if len(same) >= 2:
            a, b = same[0], same[1]
            consumed += [a, b]
            pool = [i for i in pool if i not in (a, b)]
        elif len(pool) >= 3:
            three = pool[:3]
            consumed += three
            pool = [i for i in pool if i not in three]
        else:
            return None
    return consumed


def chips_complete(s, cb, missing):
    """round_end.rs:536."""
    if missing == 0 or s < 2 * missing or s > 3 * missing:
        return False
    return cb >= 2 * (3 * missing - s)


def chip_sig(chip):
    return tuple(sorted(chip))


def chip_allocations(chips, color, missing):
    """round_end.rs `chip_allocations`: distinkte Index-Mengen, dedupliziert nach der sortierten
    Liste der Farb-Signaturen der VERBRAUCHTEN Chips; ueber dem Cap nur die gierige."""
    if missing == 0:
        return []
    n = len(chips)
    if n > CHIP_ALLOC_CAP:
        g = greedy_alloc(chips, color, missing)
        return [g] if g is not None else []
    seen, out = set(), []
    for s in range(2 * missing, min(3 * missing, n) + 1):
        for subset in combinations(range(n), s):
            cb = sum(1 for i in subset if color in chips[i])
            if not chips_complete(s, cb, missing):
                continue
            sig = tuple(sorted(chip_sig(chips[i]) for i in subset))
            if sig not in seen:
                seen.add(sig)
                out.append(list(subset))
    return out


def rest_sig(chips, idx):
    used = set(idx)
    return tuple(sorted(chip_sig(c) for i, c in enumerate(chips) if i not in used))


def joint_max(chips, rows):
    """Hoechste Zahl der Reihen aus `rows` [(color, missing)], die mit `chips` GEMEINSAM per Chips
    komplettierbar sind (exakte Suche; Reihenfolge-/Top-down-Sperren ignoriert)."""
    best = 0
    for j, (color, missing) in enumerate(rows):
        rest_rows = rows[:j] + rows[j + 1:]
        for a in chip_allocations(chips, color, missing):
            used = set(a)
            rest = [c for i, c in enumerate(chips) if i not in used]
            best = max(best, 1 + joint_max(rest, rest_rows))
            if best == len(rows):
                return best
    return best


def selftest():
    # tiling_solver.rs:2165 (greedy_chip_alloc_tradeoff_in_contention)
    chips = [{"blau", "rot"}, {"blau", "rot"}, {"blau"}, {"rot"}]
    g = greedy_alloc(chips, "rot", 1)
    assert g == [0, 1], g
    allocs = chip_allocations(chips, "rot", 1)
    sigs = {rest_sig(chips, a) for a in allocs}
    assert len(sigs) == len(allocs)
    rows_other = [("blau", 1)]
    after_g = joint_max([c for i, c in enumerate(chips) if i not in g], rows_other)
    best = max(joint_max([c for i, c in enumerate(chips) if i not in set(a)], rows_other) for a in allocs)
    assert (after_g, best) == (0, 1), (after_g, best)
    # tiling_solver.rs:2186 (chip_allocations_offers_distinct_choices)
    chips2 = [{"blau", "rot"}, {"rot"}, {"rot"}]
    assert len(chip_allocations(chips2, "rot", 1)) >= 2


# ── Zustands-Werkzeuge ───────────────────────────────────────────────────────

def player_chips(st, pi):
    return [set(c["colors"]) for c in st["players"][pi]["bonus_chips"]]


def row_need(st, pi, r):
    row = st["players"][pi]["pattern_lines"][r]
    return row["color"], row["capacity"] - len(row["tiles"])


def apply_alloc(st, pi, r, idx):
    """JSON-Spiegel von round_end.rs `apply_bonus_chips_with` (:635): Chips entfernen, fehlende
    Felder mit der Reihenfarbe auffuellen, phantom_count erhoehen."""
    s2 = json.loads(json.dumps(st))
    p = s2["players"][pi]
    color, missing = row_need(st, pi, r)
    used = set(idx)
    p["bonus_chips"] = [c for i, c in enumerate(p["bonus_chips"]) if i not in used]
    if "unused_chip_count" in p:
        p["unused_chip_count"] = len(p["bonus_chips"])
    line = p["pattern_lines"][r]
    line["tiles"] = list(line["tiles"]) + [color] * missing
    line["phantom_count"] = int(line.get("phantom_count", 0)) + missing
    return s2


class Solver:
    def __init__(self, mr):
        self.mr = mr
        self.calls = 0
        self.t = 0.0

    def top1(self, st, pi):
        t = time.monotonic()
        out = json.loads(self.mr.tiling_candidates_json(json.dumps(st), pi, 1, 0))
        self.calls += 1
        self.t += time.monotonic() - t
        return out[0]["points"] if out else 0

    def greedy_points(self, st, pi, fresh):
        """G(S) = estimated_score - Strafen (tiling_solver.rs:512 compute_plain, greedy)."""
        if fresh:
            t = time.monotonic()
            st = json.loads(self.mr.state_json_to_exact_json(json.dumps(st), 0))
            self.calls += 1
            self.t += time.monotonic() - t
        p = st["players"][pi]
        pen = sum(BROKEN_PENALTIES[:min(len(p["floor"]), 4)]) + (MARKER_PENALTY if p["marker"] else 0)
        return p["estimated_score"] - pen


def analyze_state(st, pi, rows, solver, fresh_est):
    chips = player_chips(st, pi)
    needs = {r: row_need(st, pi, r) for r in rows}
    v_state = solver.top1(st, pi)
    g_state = solver.greedy_points(st, pi, fresh_est)
    row_recs = []
    for r in rows:
        color, missing = needs[r]
        allocs = chip_allocations(chips, color, missing)
        g = greedy_alloc(chips, color, missing)
        others = [needs[j] for j in rows if j != r]
        rests = {rest_sig(chips, a) for a in allocs}
        rec = {"row": r, "missing": missing, "n_chips": len(chips), "n_alloc": len(allocs),
               "n_rest_distinct": len(rests), "greedy_ok": g is not None,
               "n_other_chippable_now": len(others)}
        if g is None or not allocs:
            rec["error"] = "keine Allokation im Spiegel"
            row_recs.append(rec)
            continue
        rec["greedy_rest_in_allocs"] = rest_sig(chips, g) in rests

        def joint_after(idx):
            used = set(idx)
            return joint_max([c for i, c in enumerate(chips) if i not in used], others)

        ja = [joint_after(a) for a in allocs]
        rec["joint_other_after_greedy"] = joint_after(g)
        rec["joint_other_after_best"] = max(ja)
        rec["joint_other_now"] = joint_max(chips, others)
        rec["struct_worse"] = rec["joint_other_after_greedy"] < rec["joint_other_after_best"]
        vg = solver.top1(apply_alloc(st, pi, r, g), pi)
        if len(rests) >= 2:
            va = [solver.top1(apply_alloc(st, pi, r, a), pi) for a in allocs]
            rec["v_best"] = max(va)
        else:
            rec["v_best"] = vg
        rec["v_greedy"] = vg
        rec["loss_local"] = rec["v_best"] - vg
        # Abstand zum Zustandsoptimum, wenn JETZT diese Reihe gierig komplettiert wird
        rec["gap_to_state_opt_greedy"] = v_state - vg
        rec["gap_to_state_opt_best"] = v_state - rec["v_best"]
        row_recs.append(rec)
    return {"v_exact": v_state, "g_greedy": g_state, "loss_total": v_state - g_state, "rows": row_recs}


# ── Quelle 1: BatchEnv mit dem Netz ──────────────────────────────────────────

def run_batchenv(args, label, t_draft, solver, mr, log):
    import torch
    import batch_env_api as api
    import ppo_math as pm
    from nosearch_match import load_net, choose

    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    gen = torch.Generator(device=device)
    gen.manual_seed(args.seed + (1 if t_draft > 0 else 0))
    model, flat_in, planes_c = load_net(args.model, device)
    n = args.games
    env = mr.BatchEnv(n, planes_channels=planes_c, flat_width=flat_in, threads=args.threads)
    api.check_phase_codes(env)
    seeds = [args.seed * 1000 + i for i in range(n)]
    env.reset(seeds, [s % 2 for s in seeds])
    na = env.num_actions
    states, pred_checks = [], {"checked": 0, "mismatch": 0, "examples": []}
    pending = {}   # Spiel -> (pi, row, vorhergesagte Rest-IDs, vorhergesagte Reihe)
    chosen_chip_rows = 0
    step_i = 0
    t0 = time.monotonic()
    while True:
        ob = api.observe(env)
        live = ~ob.done
        # gierige Vorhersage aus dem letzten Schritt pruefen
        for gi, (pi, r, rest_ids, tiles_len) in list(pending.items()):
            st = json.loads(env.state_json_exact(gi))
            p = st["players"][pi]
            ids = [c["id"] for c in p["bonus_chips"]]
            # Nur die Chip-IDs: die Reihe selbst kann ein erzwungener Folgeschritt (skip_forced)
            # schon gelegt und geleert haben.
            ok = ids == rest_ids
            pred_checks["checked"] += 1
            if not ok:
                pred_checks["mismatch"] += 1
                if len(pred_checks["examples"]) < 5:
                    pred_checks["examples"].append({"game": gi, "pred": rest_ids, "got": ids})
        pending.clear()
        if not live.any():
            break
        actions = np.full(n, -1, dtype=np.int64)
        is_tiling = ob.phase == api.PHASE_TILING
        with torch.no_grad():
            for part, temp in ((live & is_tiling, 0.0), (live & ~is_tiling, t_draft)):
                idx = np.nonzero(part)[0]
                if idx.size:
                    actions[idx] = choose(model, ob, idx, na, device, temp, gen, flat_in)
        chip_mask = ob.mask[:, USE_CHIPS_BASE:USE_CHIPS_BASE + 6]
        for gi in np.nonzero(live & is_tiling & chip_mask.any(axis=1))[0]:
            gi = int(gi)
            pi = int(ob.to_move[gi])
            rows = [int(r) for r in np.nonzero(chip_mask[gi])[0]]
            st = json.loads(env.state_json_exact(gi))
            rec = analyze_state(st, pi, rows, solver, fresh_est=False)
            a = int(actions[gi])
            chose = (a - USE_CHIPS_BASE) if USE_CHIPS_BASE <= a < USE_CHIPS_BASE + 6 else None
            rec.update({"source": label, "game": gi, "round": int(ob.round[gi]), "player": pi,
                        "policy_chip_row": chose})
            states.append(rec)
            if chose is not None:
                chosen_chip_rows += 1
                chips = player_chips(st, pi)
                color, missing = row_need(st, pi, chose)
                g = greedy_alloc(chips, color, missing)
                used = set(g or [])
                rest_ids = [c["id"] for i, c in enumerate(st["players"][pi]["bonus_chips"]) if i not in used]
                cap = st["players"][pi]["pattern_lines"][chose]["capacity"]
                pending[gi] = (pi, chose, rest_ids, cap)
        api.step(env, actions)
        step_i += 1
        if step_i % 25 == 0:
            log(f"[{label}] Schritt {step_i}, lebend {int(live.sum())}/{n}, Chip-Zustaende {len(states)}, "
                f"Loeser-Aufrufe {solver.calls} ({solver.t:.0f} s), {time.monotonic() - t0:.0f} s")
    errs = [e for e in env.errors() if e]
    if errs:
        raise SystemExit(f"Umgebungsfehler: {errs[:3]}")
    scores = np.asarray(env.scores(), dtype=np.int64).reshape(n, 2)
    meta = {"games": n, "seeds_base": args.seed * 1000, "drafting_temperature": t_draft,
            "tiling_temperature": 0.0, "flat_width": flat_in, "planes": planes_c,
            "policy_chip_choices": chosen_chip_rows, "greedy_mirror_check": pred_checks,
            "truncated": int(np.asarray(env.truncated()).sum()),
            "points_mean_per_seat": float(scores.mean()),
            "abs_margin_mean": float(np.abs(scores[:, 0] - scores[:, 1]).mean())}
    return states, meta


# ── Quelle 2: Tessa-Korpus ───────────────────────────────────────────────────

def run_corpus(args, solver, log):
    if str(ROOT) not in sys.path:
        sys.path.insert(0, str(ROOT))  # absoluter Anker fuer corpus_io (Repo-Wurzel)
    from corpus_io import load_records
    files = sorted(ROOT.glob("data/selfplay_v35-b16-policy-s400_*.pkl"))[:args.corpus_files]
    states, n_tiling = [], 0
    t0 = time.monotonic()
    for fi, f in enumerate(files):
        for x in load_records(f):
            st = x["state"]
            if st["phase"] != "tiling":
                continue
            n_tiling += 1
            pi = int(x["player"])
            rows = sorted({int(e["ri"]) for e in st.get("chippable_tiling_rows", []) if int(e["pi"]) == pi})
            if not rows:
                continue
            rec = analyze_state(st, pi, rows, solver, fresh_est=True)
            rec.update({"source": "corpus_tessa", "game": f"{f.name}:{x['game_id']}",
                        "round": int(st["round"]), "player": pi})
            states.append(rec)
        log(f"[korpus] Datei {fi + 1}/{len(files)}, Tiling-Records {n_tiling}, Chip-Zustaende {len(states)}, "
            f"{time.monotonic() - t0:.0f} s")
    return states, {"files": [f.name for f in files], "tiling_records": n_tiling}


# ── Auswertung ───────────────────────────────────────────────────────────────

def summarize(states):
    def share(k, n):
        return {"k": k, "n": n, "share": (k / n) if n else None}

    rows = [r for s in states for r in s["rows"] if "error" not in r]
    errs = sum(1 for s in states for r in s["rows"] if "error" in r)
    games = {s["game"] for s in states}
    phases = defaultdict(list)
    for s in states:
        phases[(s["game"], s["round"], s["player"])].append(s)
    first = [v[0] for v in phases.values()]
    real_rows = [r for r in rows if r["n_rest_distinct"] >= 2]
    lt = [s["loss_total"] for s in states]
    ll = [r["loss_local"] for r in rows]
    out = {
        "n_states": len(states), "n_games": len(games), "n_phases": len(phases), "n_rows": len(rows),
        "rows_mirror_errors": errs,
        "rows_real_choice": share(len(real_rows), len(rows)),
        "states_real_choice": share(sum(any(r.get("n_rest_distinct", 0) >= 2 for r in s["rows"]) for s in states), len(states)),
        "n_alloc_mean": float(np.mean([r["n_alloc"] for r in rows])) if rows else None,
        "n_alloc_max": max((r["n_alloc"] for r in rows), default=None),
        "n_chips_mean": float(np.mean([r["n_chips"] for r in rows])) if rows else None,
        "rows_struct_worse": share(sum(r["struct_worse"] for r in rows), len(rows)),
        "rows_greedy_rest_not_in_dedup": sum(not r["greedy_rest_in_allocs"] for r in rows),
        "rows_loss_local_pos": share(sum(x > 0 for x in ll), len(ll)),
        "rows_loss_local_neg": sum(x < 0 for x in ll),
        "loss_local_mean_per_row": float(np.mean(ll)) if ll else None,
        "loss_local_mean_given_pos": float(np.mean([x for x in ll if x > 0])) if any(x > 0 for x in ll) else None,
        "loss_local_max": max(ll, default=None),
        "states_loss_total_pos": share(sum(x > 0 for x in lt), len(lt)),
        "states_loss_total_neg": sum(x < 0 for x in lt),
        "loss_total_mean_per_state": float(np.mean(lt)) if lt else None,
        "loss_total_mean_given_pos": float(np.mean([x for x in lt if x > 0])) if any(x > 0 for x in lt) else None,
        "phases_first_state_loss_total_pos": share(sum(s["loss_total"] > 0 for s in first), len(first)),
        "loss_total_mean_per_phase_first_state": float(np.mean([s["loss_total"] for s in first])) if first else None,
        "phases_first_state_struct_worse": share(sum(any(r.get("struct_worse") for r in s["rows"]) for s in first), len(first)),
    }
    if states and "policy_chip_row" in states[0]:
        chosen = [s for s in states if s["policy_chip_row"] is not None]
        out["states_policy_chose_chips"] = share(len(chosen), len(states))
        cr = [r for s in chosen for r in s["rows"] if r["row"] == s["policy_chip_row"] and "error" not in r]
        out["chosen_rows_loss_local_pos"] = share(sum(r["loss_local"] > 0 for r in cr), len(cr))
        out["chosen_rows_loss_local_sum"] = int(sum(r["loss_local"] for r in cr))
        out["chosen_rows_loss_local_mean"] = float(np.mean([r["loss_local"] for r in cr])) if cr else None
        # Haette ein ANDERER Reihen-Entscheid (gierig) die lokale Einbusse vermieden?
        lp = [s for s in chosen for r in s["rows"] if r["row"] == s["policy_chip_row"] and r.get("loss_local", 0) > 0]
        out["chosen_loss_pos_but_other_row_greedy_reaches_opt"] = sum(
            any(r.get("gap_to_state_opt_greedy", 1) <= 0 for r in s["rows"]) for s in lp)
    pos = [r for r in rows if r["loss_local"] > 0]
    out["loss_pos_rows_v_best_eq_state_opt"] = share(sum(r["gap_to_state_opt_best"] <= 0 for r in pos), len(pos))
    return out


def main(argv=None) -> int:
    import mosaic_rust as mr
    from runtime_block import laufzeit_block

    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--model", default="models/alphazero_entity-g1-pv.pth")
    ap.add_argument("--games", type=int, default=200, help="Partien je BatchEnv-Konfiguration")
    ap.add_argument("--corpus-files", type=int, default=40, help="Korpus-Dateien (je 10 Partien)")
    ap.add_argument("--seed", type=int, default=20261123)
    ap.add_argument("--draft-temps", default="0,0.4")
    ap.add_argument("--threads", type=int, default=0)
    ap.add_argument("--keep-states", action="store_true", help="alle Zustands-Records ins Artefakt")
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)

    selftest()
    print("[selbsttest] Allokations-Spiegel gegen die Engine-Testfaelle: OK", flush=True)
    t0, c0 = time.monotonic(), time.process_time()
    log = lambda m: print(m, flush=True)  # noqa: E731
    solver = Solver(mr)
    result = {"tool": "chip_allocation_probe", "model": args.model, "sources": {}, "summary": {},
              "units": {"loss_local": "Tiling-Punkte des Loesers je Reihen-Entscheidung "
                                      "(max_a top1(S_a) - top1(S_greedy))",
                        "loss_total": "Tiling-Punkte des Loesers je Zustand (top1(S) exakt - "
                                      "solve_max_tiling_points(S) gierig)",
                        "joint_other_*": "Zahl anderer, jetzt per Chips komplettierbarer Reihen, die "
                                         "mit dem Chip-Rest GEMEINSAM komplettierbar bleiben"}}
    all_states = []
    games_total = 0
    for t in [float(x) for x in args.draft_temps.split(",") if x.strip()]:
        if args.games <= 0:
            break
        label = f"batchenv_draft_t{t:g}"
        st, meta = run_batchenv(args, label, t, solver, mr, log)
        result["sources"][label] = meta
        result["summary"][label] = summarize(st)
        all_states += st
        games_total += args.games
        log(f"[{label}] fertig: {json.dumps(result['summary'][label], ensure_ascii=False)}")
    if args.corpus_files > 0:
        st, meta = run_corpus(args, solver, log)
        result["sources"]["corpus_tessa"] = meta
        result["summary"]["corpus_tessa"] = summarize(st)
        all_states += st
        log(f"[corpus_tessa] fertig: {json.dumps(result['summary']['corpus_tessa'], ensure_ascii=False)}")
    worst = sorted(all_states, key=lambda s: -s["loss_total"])[:10]
    result["worst_states"] = [{k: v for k, v in s.items()} for s in worst]
    if args.keep_states:
        result["states"] = all_states
    result["solver"] = {"calls": solver.calls, "s": solver.t}
    result["standard_metrics_note"] = (
        "Strukturelle Sonde je Tiling-Zustand, kein Armvergleich: Reihen-/Spalten-/Strafleisten-"
        "auslastung und Plattenpunkte je Kriterium sind fuer die Frage (Chip-Allokation) nicht "
        "aussagekraeftig und werden nicht erhoben; Punkte und |Margin| der BatchEnv-Partien stehen "
        "unter sources.*")
    result["laufzeit"] = laufzeit_block(t0, cpu_start=c0, threads=args.threads,
                                        n_games=games_total or None,
                                        **({} if games_total else {"n_units": len(all_states), "unit": "zustand"}))
    out = ROOT / args.out
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, indent=1, ensure_ascii=False), encoding="utf-8")
    log(f"Artefakt {out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
