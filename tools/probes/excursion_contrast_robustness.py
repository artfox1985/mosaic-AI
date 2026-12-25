# -*- coding: utf-8 -*-
"""Sonde Vielfalt im Ausflug-Kontrast g4-b15 (mit) gegen g4-b16 (ohne): PREREG_entity_g4_experiment_plan.md par.12i.

Frage: waechst der Fehler des Netzes auf fremden Stellungen langsamer, wenn es mit Ausfluegen trainiert ist?
Baut auf `foreign_position_baseline.py` auf (gleiche Auswahl, Referenz, Fehlermasse); neu sind die vier Arme an
DENSELBEN Stellungen und die gepaarte Differenz.

Stufen, nur Dateien ausserhalb der Trainingsliste (`--window`):
  F0  Policy-Dateien des g4-Val-Satzes, nur Records vor der Abweichung (eigene Verteilung)
  F1  g2-b90-Dateien, die nicht im Fenster liegen
  F3  Tessa v35-b16, ueber die Bruecke (nur Vollknoten)
F2 (g1-b58-g3) entfaellt: alle 400 Dateien liegen im Fenster.
Referenz: g3-b31s1 mit `--ref-factor`-fachen Budgets, eine Suche je Stellung fuer alle vier Arme.
Ausgabe je Seed und Stufe: Fehler je Arm, Differenz mit minus ohne (gepaart), Aufschlag-Differenz
(Differenz in X minus Differenz in F0); CI Datei-Bootstrap, gepoolt ueber die Seeds je Stellung gemittelt.
"""
from __future__ import annotations

import argparse
import glob
import json
import os
import sys
import time

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import foreign_position_baseline as fpb  # noqa: E402
import position_probe_common as pc  # noqa: E402

STAGES = {"F0": "exact", "F1": "exact", "F3": "bridge"}
ARMS = {"with": "g4-b15", "without": "g4-b16"}
SEEDS = (1, 2)
# hoechstens so viele Stellungen je Partie: F0 hat nur 57 Dateien zu 10 Partien
PER_GAME = {"F0": 4, "F1": 2, "F3": 2}
BOOT_SEED = 20261225


def read_names(path: str) -> set[str]:
    with open(path, encoding="utf-8") as fh:
        return {os.path.basename(l.strip()) for l in fh if l.strip() and not l.startswith("#")}


def stage_files(data_dir: str, window: set[str], val: set[str]) -> dict[str, list[str]]:
    def names(pattern: str) -> list[str]:
        return sorted(os.path.basename(f) for f in glob.glob(os.path.join(data_dir, pattern)))
    picked = {
        "F0": [n for n in sorted(val) if n.startswith(("selfplay_g3-b31s1-policy_", "selfplay_g3-b31s2-policy_"))],
        "F1": [n for n in names("selfplay_g2-b90s*.pkl") if n not in window],
        "F3": [n for n in names("selfplay_v35-b16-policy-s400-k12_*.pkl") if n not in window],
    }
    return {k: [os.path.join(data_dir, n) for n in v] for k, v in picked.items()}


def paired_values(rows_with: list[dict], rows_without: list[dict], metric: str) -> list[float]:
    """Mit minus ohne je Stellung; NaN, sobald eine Seite fehlt."""
    return [float(a[metric]) - float(b[metric]) for a, b in zip(rows_with, rows_without, strict=True)]


def bootstrap_draws(values: list[float], files: list[str], rng: np.random.Generator, n_boot: int) -> np.ndarray:
    vals = np.asarray(values, dtype=float)
    keep = ~np.isnan(vals)
    _, inv = np.unique(np.asarray(files)[keep], return_inverse=True)
    sums = np.bincount(inv, weights=vals[keep])
    counts = np.bincount(inv).astype(float)
    idx = rng.integers(0, len(sums), (n_boot, len(sums)))
    return sums[idx].sum(axis=1) / counts[idx].sum(axis=1)


def surcharge_diff(foreign: list[float], foreign_files: list[str], own: list[float], own_files: list[str],
                   n_boot: int = 10_000, seed: int = BOOT_SEED) -> dict:
    """Aufschlag(mit) minus Aufschlag(ohne) = Differenz in X minus Differenz in F0; Stufen unabhaengig gezogen."""
    rng = np.random.default_rng(seed)
    d = bootstrap_draws(foreign, foreign_files, rng, n_boot) - bootstrap_draws(own, own_files, rng, n_boot)
    return {"mean": float(np.nanmean(foreign) - np.nanmean(own)),
            "ci95": [float(np.percentile(d, 2.5)), float(np.percentile(d, 97.5))]}


def evaluate(rows: dict) -> dict:
    """rows[seed][arm][stage] = Zeilen aus `stage_metrics`, je Stufe in gleicher Stellungsreihenfolge."""
    out: dict = {}
    seeds = list(rows)
    stages = list(rows[seeds[0]]["with"])
    for metric in fpb.METRICS:
        diffs: dict = {}
        for s in seeds:
            for st in stages:
                diffs[(s, st)] = paired_values(rows[s]["with"][st], rows[s]["without"][st], metric)
        for st in stages:
            diffs[("pooled", st)] = list(np.mean([diffs[(s, st)] for s in seeds], axis=0))
        res: dict = {}
        for key in [*seeds, "pooled"]:
            res[str(key)] = {}
            for st in stages:
                files = [r["file"] for r in rows[seeds[0]]["with"][st]]
                entry = {"with_minus_without": pc.bootstrap_mean(diffs[(key, st)], files)}
                if key != "pooled":
                    entry["with"] = pc.bootstrap_mean([r[metric] for r in rows[key]["with"][st]], files)
                    entry["without"] = pc.bootstrap_mean([r[metric] for r in rows[key]["without"][st]], files)
                if st != "F0" and "F0" in stages:
                    own_files = [r["file"] for r in rows[seeds[0]]["with"]["F0"]]
                    entry["surcharge_diff"] = surcharge_diff(diffs[(key, st)], files, diffs[(key, "F0")], own_files)
                res[str(key)][st] = entry
        out[metric] = res
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--window", default="data/window_entity_g4_52k.txt")
    ap.add_argument("--val-list", default="data/window_entity_g4_val.txt")
    ap.add_argument("--ref-model", default="models/alphazero_g3-b31s1_moments_leafeu.onnx")
    ap.add_argument("--spec", default="evaluations/artifacts/g3_b31st_specs/p2_g3-b31s1_S.spec.json")
    ap.add_argument("--spec-dir", default="evaluations/artifacts/excursion_contrast_specs")
    ap.add_argument("--per-stage", type=int, default=2000)
    ap.add_argument("--ref-factor", type=int, default=16)
    ap.add_argument("--sims", type=int, default=400)
    ap.add_argument("--threads", type=int, default=0, help="0 = alle Kerne")
    ap.add_argument("--chunk", type=int, default=50)
    ap.add_argument("--note-throttled", action="store_true", help="Laufzeit als GEBREMST markieren")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    pc.guard_env()
    import mosaic_rust as mr
    t_start, cpu_start = time.time(), time.process_time()
    specs = pc.derive_specs(args.spec, args.spec_dir, "S", args.ref_factor)
    models = {s: {a: f"models/alphazero_{n}s{s}_leafeu.onnx" for a, n in ARMS.items()} for s in SEEDS}
    for path in [args.ref_model, *(m for v in models.values() for m in v.values())]:
        if not os.path.exists(path):
            raise SystemExit(f"ABBRUCH: fehlt {path}")
    files = stage_files(args.data_dir, read_names(args.window), read_names(args.val_list))

    rows: dict = {s: {a: {} for a in ARMS} for s in SEEDS}
    selection, wall = {}, {}
    for si, (stage, mode) in enumerate(STAGES.items()):
        if not files[stage]:
            raise SystemExit(f"ABBRUCH: Stufe {stage} ohne Dateien")
        t0 = time.time()
        pos, selection[stage] = fpb.select_stage(files[stage], stage, mode, args.per_stage, PER_GAME[stage],
                                                 fpb.SELECT_SEED + si)
        selection[stage]["files_available"] = len(files[stage])
        if mode == "bridge":
            selection[stage]["bridge_errors"] = fpb.bridge(mr, pos, fpb.BRIDGE_SEED_BASE)
            pos = [p for p in pos if p["state_json"]]
        states = [p["state_json"] for p in pos]
        n = len(states)
        ref = pc.run_reports(mr, states, args.ref_model, specs["ref"], args.sims * args.ref_factor,
                             [fpb.REF_SEED_BASE + i for i in range(n)], args.threads, args.chunk,
                             f"{stage} Referenz", t_start)
        for s in SEEDS:
            for a in ARMS:
                label = f"{stage} {ARMS[a]}s{s}"
                glance = pc.run_glance(mr, states, models[s][a], specs["arm"],
                                       [fpb.GLANCE_SEED_BASE + i for i in range(n)], args.threads, args.chunk,
                                       f"{label} Einzelblick", t_start)
                arm = pc.run_reports(mr, states, models[s][a], specs["arm"], args.sims,
                                     [fpb.ARM_SEED_BASE + i for i in range(n)], args.threads, args.chunk,
                                     f"{label} Suche", t_start)
                rows[s][a][stage] = fpb.stage_metrics(pos, ref, glance, arm)
        wall[stage] = {"wanduhr_s": round(time.time() - t0, 1), "n": n}

    n_pos = sum(v["n"] for v in wall.values())
    artifact = {
        "prereg": "evaluations/PREREG_entity_g4_experiment_plan.md par.12i",
        "grundmenge": "Drafting-Stellungen mit >= 2 legalen Aktionen aus Dateien ausserhalb des Trainings; Einheit "
                      "Wert je Stellung, Bootstrap ueber Dateien der Herkunft",
        "einheiten": {"value_brier": "Brier, (Netz - Referenz)^2, Siegwahrscheinlichkeit 0..1",
                      "policy_kl": "KL nats, Ref-Besuche || Netz-Prior", "move_agree": "Anteil 0..1"},
        "args": vars(args), "modelle": models, "specs": specs, "auswahl": selection, "je_partie": PER_GAME,
        "ergebnis": evaluate(rows),
        "fehler_je_stufe": {f"{ARMS[a]}s{s}": {k: sum("error" in r for r in v) for k, v in st.items()}
                            for s, arms in rows.items() for a, st in arms.items()},
        "zeilen": {f"{ARMS[a]}s{s}": st for s, arms in rows.items() for a, st in arms.items()},
        "laufzeit_je_stufe": wall,
        "laufzeit": pc.runtime_block(t_start, cpu_start, args.threads, n_pos, "stellung", args.note_throttled),
    }
    with open(args.out, "w", encoding="utf-8") as fh:
        json.dump(artifact, fh, ensure_ascii=False, indent=1)
    print(f"fertig: {n_pos} Stellungen, {artifact['laufzeit']['wanduhr_s']} s, Artefakt {args.out}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
