# -*- coding: utf-8 -*-
"""Kostensonde fuer Arm W2 von Ast W (PREREG_entity_search_knobs.md par.4b, Festlegung 2026-12-13).

W2 vergleicht bei GLEICHER Wanduhr: die Basis bekommt alle Sims-Budgets ihrer Spec mal f. f wird gemessen, nicht
geschaetzt, im Verfahren von E+ (`PREREG_entity_g3_experiment_plan.md` par.12b, Sonde
`tools/probes/two_pass_arm_cost_probe.py`, aus der Stellungsauswahl, Zeitnahme und Budget-Skalierung IMPORTIERT
werden): Wanduhr je Drafting-Suche auf denselben Stellungen (par.12a-Auswahl, `--per-round 120 --per-game 3`, je
Netz-Seed 600), gleicher Such-Seed, gleiches Netz; W1-Spec gegen Basis mal f aus einem Gitter; gewaehlt wird das
kleinste f, bei dem die Basis mindestens so lange braucht wie W1, je Netz-Seed, und fuer beide der groessere Wert.

Gemessen wird ueber den Wurzelbericht (`net_search_root_report_states_json_batch`), der seit Ast W dieselben
Aufrufe in derselben Reihenfolge macht wie die Arena-Suche (`world_check_active`, Mondstapel-Nachsuche,
`world_check_shadow`), die Zusatzwelten also mitbezahlt. Grundmenge Drafting-Entscheide mit >= 2 legalen Aktionen
aus g3-Self-Play-Partien, Einheit s Wanduhr je Suche. Beide Specs mit `tree_reuse` 0 (der Wurzelbericht kennt
keinen gehaltenen Baum), sonst unveraendert.

Aufruf (Lauf nur auf Wort des Nutzers; die W1-Spec entsteht nach W0 mit `world_check_shadow_eval.py spec`):
  python -u tools/probes/world_check_cost_probe.py --w1-spec "models/<kennung>s{seed}.spec.json" \
      --out evaluations/artifacts/world_check_w2_cost.json
"""
from __future__ import annotations

import argparse
import json
import os
import random
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import single_pass_target_quality_probe as sp  # noqa: E402  (Stellungsauswahl)
from two_pass_arm_cost_probe import rnd, scaled_budgets, time_arm  # noqa: E402

PREREG = "PREREG_entity_search_knobs.md par.4b (Ast W, Arm W2 gleiche Wanduhr)"


def timing_spec(spec: dict) -> dict:
    out = dict(spec)
    out["tree_reuse"] = 0
    out["tree_reuse_round5"] = 0
    return out


def base_spec(base: dict, f: float) -> dict:
    """Basis fuer W2: ohne Ast-W-Felder, alle Budgets mal f."""
    clean = {k: v for k, v in base.items() if not k.startswith("world_check")}
    return timing_spec(scaled_budgets(clean, f))


def smallest_f(mean_w1: float, mean_base: dict[float, float]) -> float | None:
    """Kleinstes f mit Wanduhr(Basis mal f) >= Wanduhr(W1); None, wenn das Gitter nicht reicht."""
    return next((f for f in sorted(mean_base) if mean_base[f] >= mean_w1), None)


def interpolated_f(cost_w1: float, cost_base: dict[float, float]) -> float | None:
    """f mit Kosten(Basis mal f) = Kosten(W1), linear zwischen den Gitterpunkten; None ausserhalb des Gitters."""
    points = sorted(cost_base.items())
    for (f0, c0), (f1, c1) in zip(points, points[1:]):
        if c0 <= cost_w1 <= c1:
            return f0 + (f1 - f0) * (cost_w1 - c0) / (c1 - c0) if c1 > c0 else f0
    return None


def cpu_seconds_per_block(mr, positions, model, paths, specs, block: int, label: str) -> dict[str, list[float]]:
    """CPU-Sekunden je Arm und Block, EIN Thread, Arme je Block direkt nacheinander (Reihenfolge wechselt je Block).

    Anlass 2026-12-23: die Wanduhr mit 14 Threads streute bei gleicher Einstellung um Faktor 2 bis 3. Das Laden des
    Netzes je Aufruf (gemessen am leeren Aufruf) wird abgezogen, sonst zoege es alle Verhaeltnisse gegen 1."""
    keys = list(specs)

    def cpu_call(part, key) -> float:
        seeds = [sp.SEARCH_SEED_BASE + p["net_seed"] * 100000 + p["pos_index"] for p in part]
        t0 = time.process_time()
        mr.net_search_root_report_states_json_batch([p["state_json"] for p in part], model, specs[key][1], 1.5, seeds,
                                                    paths[key], 1)
        return time.process_time() - t0

    cpu_call(positions[:1], keys[0])
    load_s = sum(cpu_call([], keys[0]) for _ in range(5)) / 5
    out: dict[str, list[float]] = {k: [] for k in keys}
    for b, start in enumerate(range(0, len(positions), block)):
        shift = b % len(keys)
        for key in keys[shift:] + keys[:shift]:
            out[key].append(cpu_call(positions[start:start + block], key) - load_s)
        print(f"[{label}] Block {b + 1}: " + ", ".join(f"{k} {out[k][-1]:.2f}" for k in keys) + f" CPU-s (Laden {load_s:.2f})",
              flush=True)
    return out


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--w1-spec", required=True, help="Pfadmuster der W1-Spec mit {seed}")
    ap.add_argument("--base-spec", default="models/g2-b90s{seed}.spec.json", help="Pfadmuster der Basis mit {seed}")
    ap.add_argument("--model", default="models/alphazero_g2-b87s{seed}_leafeu.onnx", help="Pfadmuster mit {seed}")
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--corpus", default="g2-b90s{seed}-policy",
                    help="Herkunft der Stellungen: selfplay_<corpus>_*.pkl, mit {seed}")
    ap.add_argument("--spec-dir", default="evaluations/artifacts/world_check_cost_specs")
    ap.add_argument("--net-seeds", default="1,2")
    ap.add_argument("--per-round", type=int, default=120)
    ap.add_argument("--per-game", type=int, default=3)
    ap.add_argument("--smoke", type=int, default=None, help="N Stellungen je Netz-Seed")
    ap.add_argument("--grid", default="1.0,1.1,1.2,1.3,1.4,1.5,1.6,1.8,2.0")
    ap.add_argument("--reps", type=int, default=3)
    ap.add_argument("--threads", type=int, default=14)
    ap.add_argument("--chunk", type=int, default=600)
    ap.add_argument("--nominal-sims", type=int, default=400)
    ap.add_argument("--note-throttled", action="store_true", help="Laufzeit als GEBREMST (Nebenlast) markieren")
    ap.add_argument("--cpu-block", type=int, default=None,
                    help="CPU-Zeit statt Wanduhr: ein Thread, Arme je Block von N Stellungen abwechselnd (robust neben Last)")
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)

    os.environ.setdefault("MOSAIC_ENTITY_NATIVE", "1")
    stray = sorted(k for k in os.environ if k.startswith("MOSAIC_") and k != "MOSAIC_ENTITY_NATIVE")
    if stray:
        raise SystemExit(f"MOSAIC_*-Variablen gesetzt (Specs sollen allein gelten): {stray}")
    import mosaic_rust as mr

    grid = [float(x) for x in args.grid.split(",")]
    t_start, cpu_start = time.time(), time.process_time()
    per_seed, chosen = {}, {}
    for net_seed in [int(x) for x in args.net_seeds.split(",")]:
        positions, stats = sp.select_positions(args.data_dir, net_seed, args.per_round, args.per_game, args.smoke,
                                                corpus=args.corpus)
        for i, p in enumerate(positions):
            p["pos_index"] = i
        model = args.model.format(seed=net_seed)
        with open(args.base_spec.format(seed=net_seed), encoding="utf-8") as fh:
            base = json.load(fh)
        with open(args.w1_spec.format(seed=net_seed), encoding="utf-8") as fh:
            w1 = json.load(fh)
        if w1.get("world_check") != 1:
            raise SystemExit(f"W1-Spec ohne world_check 1: {args.w1_spec.format(seed=net_seed)}")
        os.makedirs(args.spec_dir, exist_ok=True)
        specs = {"W1": (timing_spec(w1), args.nominal_sims)}
        for f in grid:
            specs[f"B{f:.1f}"] = (base_spec(base, f), rnd(args.nominal_sims, f))
        paths = {}
        for key, (spec, _) in specs.items():
            paths[key] = os.path.join(args.spec_dir, f"cost_{key}_s{net_seed}.spec.json")
            with open(paths[key], "w", encoding="utf-8") as fh:
                json.dump(spec, fh, indent=2)
        keys = list(specs)
        if args.cpu_block:
            random.Random(net_seed).shuffle(positions)
            cost = cpu_seconds_per_block(mr, positions, model, paths, specs, args.cpu_block, f"s{net_seed}")
            total = {k: sum(v) for k, v in cost.items()}
            f_seed = interpolated_f(total["W1"], {f: total[f"B{f:.1f}"] for f in grid})
            chosen[f"s{net_seed}"] = f_seed
            per_seed[f"s{net_seed}"] = {
                "n_positions": len(positions), "auswahl": stats, "cpu_s_je_block": {k: [round(x, 3) for x in v] for k, v in cost.items()},
                "cpu_s_je_suche": {k: round(v / len(positions), 5) for k, v in total.items()}, "f_interpoliert": f_seed,
                "model": model.replace("\\", "/")}
            continue
        times = {k: [] for k in keys}
        for rep in range(args.reps):
            for key in (keys if rep % 2 == 0 else list(reversed(keys))):
                dt, _ = time_arm(mr, positions, model, paths[key], specs[key][1], args.threads, args.chunk,
                                 f"s{net_seed} rep{rep + 1} {key}", t_start)
                times[key].append(dt)
        n = len(positions)
        mean = {k: sum(v) / len(v) for k, v in times.items()}
        f_seed = smallest_f(mean["W1"], {f: mean[f"B{f:.1f}"] for f in grid})
        chosen[f"s{net_seed}"] = f_seed
        per_seed[f"s{net_seed}"] = {
            "n_positions": n, "auswahl": stats, "reps": args.reps,
            "wanduhr_s_je_rep": {k: [round(x, 2) for x in v] for k, v in times.items()},
            "s_je_suche": {k: round(v / n, 5) for k, v in mean.items()},
            "verhaeltnis_zu_B1.0": {k: round(v / mean["B1.0"], 4) for k, v in mean.items()} if "B1.0" in mean else None,
            "kleinstes_f": f_seed, "model": model.replace("\\", "/"),
        }
    vals = [v for v in chosen.values() if v is not None]
    f_final = max(vals) if vals and len(vals) == len(chosen) else None
    wall = time.time() - t_start
    artifact = {
        "prereg": PREREG,
        "grundmenge": "Drafting-Entscheide mit >= 2 legalen Aktionen aus selfplay_<args.corpus> (Auswahl select_positions); "
                      + ("Einheit CPU-s je Suche, ein Thread" if args.cpu_block else "Einheit s Wanduhr je Suche"),
        "args": vars(args),
        "regel_f": "f linear interpoliert, CPU-s(Basis mal f) = CPU-s(W1), je Netz-Seed; gewaehlt der groessere Wert" if args.cpu_block else
                   "kleinstes f im Gitter mit Wanduhr(Basis, Budgets mal f) >= Wanduhr(W1), je Netz-Seed; "
                   "gewaehlt der groessere Wert fuer beide Seeds",
        "ergebnis_je_netz_seed": per_seed, "f_je_netz_seed": chosen, "f_gewaehlt": f_final,
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - cpu_start, 1),
                     "threads": 1 if args.cpu_block else args.threads, "s_je_partie": None, "gebremst": bool(args.note_throttled)},
    }
    os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
    with open(args.out, "w", encoding="utf-8") as fh:
        json.dump(artifact, fh, ensure_ascii=False, indent=1)
    print(f"fertig: f je Netz-Seed {chosen}, gewaehlt {f_final}, {wall:.0f} s, Artefakt {args.out}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
