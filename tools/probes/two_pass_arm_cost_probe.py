# -*- coding: utf-8 -*-
"""Kostenmessung der drei Arena-Arme S, Z-d, E+ (PREREG_entity_g3_experiment_plan.md par.12b "Stufe 2: Festlegung").

Zwei Aufgaben in einem Lauf (Wanduhr je Drafting-Suche, gleiche Stellungen, gleicher Such-Seed, gleiches Netz):

1. f fuer E+ : kleinstes f aus dem Gitter, bei dem Einpass mit allen Spec-Budgets mal f mindestens so lange
   braucht wie Z (zwei Paesse, Bestand). Je Netz-Seed; gilt der GROESSERE der beiden fuer beide (dann ist
   E+ auf keinem der Netze rechnerisch schlechter gestellt als Z; ein negatives E+-Ergebnis ist damit robust).
2. Kosten von S (symmetrisch) und Z-d (d = 2) relativ zu Z.

Stellungen: dieselben 1.200 wie par.12a (`single_pass_target_quality_probe.select_positions`, gleicher Seed,
`--per-round 120 --per-game 3`, je Netz-Seed 600). Grundmenge: Drafting-Entscheide mit >= 2 legalen Aktionen aus
g3-Self-Play-Partien (selfplay_g2-b90sN-policy). Einheit der Kosten: Sekunden Wanduhr je Suche
(= Wanduhr des Aufrufs / Stellungen, Parallelitaet `--threads`, jede Suche selbst einfaedig wie in der Arena).
Je Arm `--reps` Wiederholungen (Reihenfolge je Wiederholung abwechselnd vor/zurueck, gegen Drift); die Suche ist
je Seed deterministisch, die Wiederholungen unterscheiden sich nur im Zeitrauschen. Gewertet wird der MITTELWERT.

Spec-Ableitung wie in par.12a (`write_arm_specs`): Kopie von `models/g2-b90sN.spec.json`, `tree_reuse` 0 und
`tree_reuse_round5` 0, `single_pass_other_val` explizit. Budgets mal f: `node_kind_net_sims` (je Knotenart),
`r5_net_sims` und der Parameter `sims` (in dieser Spec nominell, siehe Docstring der 12a-Sonde); gerundet mit
`int(x * f + 0.5)`, mindestens 1. Weitere Sims-Felder (`round_net_sims`, `tiling_search_sims`,
`moon_order_search_sims`) stehen NICHT in der Spec und werden nur skaliert, falls sie dort stuenden.

Zusatzmodus `--emit-specs --f F`: schreibt `models/g2-b104sN`, `g2-b105sN`, `g2-b106sN` (.spec.json) aus
`models/g2-b90sN.spec.json` mit NUR den registrierten Aenderungen (S, Z-d d = 2, E+ Einpass mal F).
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import single_pass_target_quality_probe as sp  # noqa: E402  (Stellungsauswahl, Wurzelbericht-Aufruf)

D_ZD = 2  # par.12b Stufe 2: d gesetzt, nicht gemessen
SIMS_FIELDS_INT = ("r5_net_sims", "round_net_sims", "tiling_search_sims", "moon_order_search_sims")


def rnd(x: float, f: float) -> int:
    """Gerundetes Budget x * f (halb auf, mindestens 1)."""
    return max(1, int(x * f + 0.5))


def scaled_budgets(spec: dict, f: float) -> dict:
    """Kopie von `spec` mit allen Sims-Budgets mal f (siehe Modul-Docstring)."""
    out = dict(spec)
    if "node_kind_net_sims" in out:
        out["node_kind_net_sims"] = {k: rnd(int(v), f) for k, v in out["node_kind_net_sims"].items()}
    for key in SIMS_FIELDS_INT:
        if key in out:
            out[key] = rnd(int(out[key]), f)
    if "round_net_sims" in out and isinstance(out["round_net_sims"], list):
        out["round_net_sims"] = [rnd(int(v), f) for v in out["round_net_sims"]]
    return out


def arm_spec(base: dict, arm: str, f: float = 1.0) -> dict:
    """Spec je Arm. Z: Bestand explizit; S; Zd; E(f): Einpass, Budgets mal f."""
    spec = dict(base)
    spec["tree_reuse"] = 0
    spec["tree_reuse_round5"] = 0
    spec["single_pass_other_val"] = 0
    if arm == "Z":
        pass
    elif arm == "S":
        spec["two_pass_symmetric"] = 1
    elif arm == "Zd":
        spec["two_pass_max_depth"] = D_ZD
    elif arm == "E":
        spec["single_pass_other_val"] = 1
        spec = scaled_budgets(spec, f)
    else:
        raise ValueError(arm)
    return spec


def arm_sims(arm: str, f: float, nominal: int) -> int:
    return rnd(nominal, f) if arm == "E" else nominal


def emit_specs(models_dir: str, f: float) -> None:
    """Die drei registrierten Arm-Specs je Netz-Seed: NUR die registrierten Aenderungen gegen g2-b90sN."""
    for n in (1, 2):
        with open(os.path.join(models_dir, f"g2-b90s{n}.spec.json"), encoding="utf-8") as fh:
            base = json.load(fh)
        arms = {
            104: dict(base, two_pass_symmetric=1),
            105: dict(base, two_pass_max_depth=D_ZD),
            106: dict(scaled_budgets(base, f), single_pass_other_val=1),
        }
        for num, spec in arms.items():
            path = os.path.join(models_dir, f"g2-b{num}s{n}.spec.json")
            with open(path, "w", encoding="utf-8") as fh:
                json.dump(spec, fh, indent=2)
                fh.write("\n")
            print(f"geschrieben: {path}", flush=True)


def time_arm(mr, positions, model, spec_path, sims, threads, chunk, label, t_all):
    """Wanduhr des Arms ueber alle Stellungen; Rueckgabe (Sekunden, digests)."""
    t0 = time.perf_counter()
    reps = []
    for i in range(0, len(positions), chunk):
        part = positions[i:i + chunk]
        seeds = [sp.SEARCH_SEED_BASE + p["net_seed"] * 100000 + p["pos_index"] for p in part]
        res = mr.net_search_root_report_states_json_batch(
            [p["state_json"] for p in part], model, sims, 1.5, seeds, spec_path, threads)
        reps.extend(json.loads(r) for r in res)
    dt = time.perf_counter() - t0
    print(f"[{label}] {dt:.1f} s fuer {len(positions)} Stellungen = {dt / len(positions):.4f} s je Suche "
          f"(gesamt {time.time() - t_all:.0f} s)", flush=True)
    return dt, reps


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--models-dir", default="models")
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--spec-dir", default="evaluations/artifacts/two_pass_arm_cost_specs")
    ap.add_argument("--net-seeds", default="1,2")
    ap.add_argument("--per-round", type=int, default=120)
    ap.add_argument("--per-game", type=int, default=3)
    ap.add_argument("--smoke", type=int, default=None, help="N Stellungen je Netz-Seed (gleichmaessig ueber Runden)")
    ap.add_argument("--grid", default="1.2,1.3,1.4,1.5,1.6,1.7,1.8,1.9,2.0")
    ap.add_argument("--reps", type=int, default=2)
    ap.add_argument("--threads", type=int, default=14)
    ap.add_argument("--chunk", type=int, default=600, help="Stellungen je Aufruf (600 = ein Aufruf je Arm und Seed)")
    ap.add_argument("--nominal-sims", type=int, default=400)
    ap.add_argument("--note-throttled", action="store_true", help="Laufzeit als GEBREMST (Nebenlast) markieren")
    ap.add_argument("--emit-specs", action="store_true")
    ap.add_argument("--f", type=float, default=None, help="nur mit --emit-specs")
    ap.add_argument("--out", default=None)
    args = ap.parse_args()

    if args.emit_specs:
        if args.f is None:
            raise SystemExit("--emit-specs braucht --f")
        emit_specs(args.models_dir, args.f)
        return 0
    if not args.out:
        raise SystemExit("--out fehlt")

    os.environ.setdefault("MOSAIC_ENTITY_NATIVE", "1")
    stray = sorted(k for k in os.environ if k.startswith("MOSAIC_") and k != "MOSAIC_ENTITY_NATIVE")
    if stray:
        raise SystemExit(f"MOSAIC_*-Variablen gesetzt (Specs sollen allein gelten): {stray}")
    import mosaic_rust as mr

    grid = [float(x) for x in args.grid.split(",")]
    arms = [("Z", 1.0), ("E", 1.0)] + [("E", f) for f in grid] + [("S", 1.0), ("Zd", 1.0)]
    t_start = time.time()
    cpu_start = time.process_time()
    per_seed: dict = {}
    chosen: dict = {}
    for net_seed in [int(x) for x in args.net_seeds.split(",")]:
        positions, stats = sp.select_positions(args.data_dir, net_seed, args.per_round, args.per_game, args.smoke)
        for i, p in enumerate(positions):
            p["pos_index"] = i
        model = os.path.join(args.models_dir, f"alphazero_g2-b87s{net_seed}_leafeu.onnx")
        with open(os.path.join(args.models_dir, f"g2-b90s{net_seed}.spec.json"), encoding="utf-8") as fh:
            base = json.load(fh)
        os.makedirs(args.spec_dir, exist_ok=True)
        specs = {}
        for arm, f in arms:
            key = f"{arm}{f:.1f}" if arm == "E" else arm
            path = os.path.join(args.spec_dir, f"cost_{key}_s{net_seed}.spec.json")
            with open(path, "w", encoding="utf-8") as fh:
                json.dump(arm_spec(base, arm, f), fh, indent=2)
            specs[key] = (arm, f, path)
        keys = list(specs)
        # Festkosten eines Aufrufs (Netz laden usw.): Wanduhr einer EINZELNEN Suche mit Z, Obergrenze des Aufschlags
        # je Aufruf (gleich fuer alle Arme; verwischt die Verhaeltnisse, nicht die Reihenfolge)
        t1 = time.perf_counter()
        mr.net_search_root_report_states_json_batch(
            [positions[0]["state_json"]], model, args.nominal_sims, 1.5, [sp.SEARCH_SEED_BASE], specs["Z"][2], 1)
        overhead_s = time.perf_counter() - t1
        print(f"[s{net_seed}] Aufruf mit EINER Stellung (Festkosten plus eine Suche): {overhead_s:.2f} s", flush=True)
        times: dict = {k: [] for k in keys}
        digests: dict = {}
        for rep in range(args.reps):
            order = keys if rep % 2 == 0 else list(reversed(keys))
            for key in order:
                arm, f, path = specs[key]
                dt, res = time_arm(mr, positions, model, path, arm_sims(arm, f, args.nominal_sims), args.threads,
                                   args.chunk, f"s{net_seed} rep{rep + 1} {key}", t_start)
                times[key].append(dt)
                if rep == 0:
                    digests[key] = [sp.digest(r) for r in res]
        n = len(positions)
        mean = {k: sum(v) / len(v) for k, v in times.items()}
        per_search = {k: mean[k] / n for k in keys}
        ratio_to_z = {k: mean[k] / mean["Z"] for k in keys}
        crossing = next((f for (arm, f) in arms if arm == "E" and f >= 1.0 and f in grid
                         and mean[f"E{f:.1f}"] >= mean["Z"]), None)
        z = digests["Z"]

        def agree(k):
            ok = [(a, b) for a, b in zip(digests[k], z) if a and b]
            return {"n": len(ok), "same_chosen_as_Z": (sum(1 for a, b in ok if a["chosen"] == b["chosen"]) / len(ok))
                    if ok else None,
                    "mean_root_win_p_minus_Z": (sum(a["root_win_p"] - b["root_win_p"] for a, b in ok) / len(ok))
                    if ok else None}

        per_seed[f"s{net_seed}"] = {
            "n_positions": n, "auswahl": stats, "reps": args.reps, "einzelaufruf_s": round(overhead_s, 3),
            "wanduhr_s_je_rep": {k: [round(x, 2) for x in v] for k, v in times.items()},
            "wanduhr_s_mittel": {k: round(v, 2) for k, v in mean.items()},
            "s_je_suche": {k: round(v, 5) for k, v in per_search.items()},
            "verhaeltnis_zu_Z": {k: round(v, 4) for k, v in ratio_to_z.items()},
            "kleinstes_f_E_mindestens_Z": crossing,
            "wirkung_gegen_Z": {k: agree(k) for k in keys if k != "Z"},
            "engine_errors": {k: sum(1 for d in digests[k] if d is None) for k in keys},
            "model": model.replace("\\", "/"),
        }
        chosen[f"s{net_seed}"] = crossing
    vals = [v for v in chosen.values() if v is not None]
    f_final = max(vals) if len(vals) == len(chosen) and vals else None
    wall = time.time() - t_start
    artifact = {
        "prereg": "evaluations/PREREG_entity_g3_experiment_plan.md par.12b Stufe 2",
        "grundmenge": "Stellungen = Drafting-Entscheide mit >= 2 legalen Aktionen aus g3-Self-Play-Partien "
                      "(selfplay_g2-b90sN-policy), dieselbe Auswahl wie par.12a; Einheit s Wanduhr je Suche",
        "args": vars(args),
        "regel_f": "kleinstes f im Gitter mit Wanduhr(Einpass, Budgets mal f) >= Wanduhr(Z), je Netz-Seed; "
                   "gewaehlt der groessere der beiden Werte fuer beide Seeds",
        "ergebnis_je_netz_seed": per_seed,
        "f_je_netz_seed": chosen,
        "f_gewaehlt": f_final,
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - cpu_start, 1),
                     "threads": args.threads,
                     "s_je_partie": None, "gebremst": bool(args.note_throttled),
                     "hinweis": "kein Partienlauf; Einheit der Kosten s je Suche. threads = rayon-Fadenzahl des "
                                "Wurzelbericht-Aufrufs (0 = alle Kerne); cpu_s = process_time dieses Prozesses"},
    }
    os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
    with open(args.out, "w", encoding="utf-8") as fh:
        json.dump(artifact, fh, ensure_ascii=False, indent=1)
    print(f"fertig: f je Netz-Seed {chosen}, gewaehlt {f_final}, {wall:.0f} s, Artefakt {args.out}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
