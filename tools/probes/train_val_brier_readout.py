# -*- coding: utf-8 -*-
"""tools/probes/train_val_brier_readout.py -- Auswertung des Train/Val-Brier-Tests nach der Leseregel in
`evaluations/PREREG_entity_g2_lambda_sweep.md` par.5, Absatz "Train/Val-Brier-Test nach dem Sweep".

Liest die Artefakte von `tools/checkpoint_val_eval.py`, die `tools/chains/entity_g2_train_val_brier.ps1` schreibt
(`train_val_brier_<arm>s<seed>_<val|train>.json`, je 8 Epochen-Checkpoints), und rechnet nichts am Netz neu.

Groessen (Einheit: mittlerer quadratischer Fehler je Zustand, P(Sieg) gegen den reinen Ausgang; Grundmenge: Zeilen
mit wdl_outcome >= 0 und value_weights > 0 der je 40 Dateien, Spalten `rb_<Rundenmenge>_*` aus `per_file`):
  * Train-Brier und Val-Brier je Arm, Seed, Epoche und Rundenmenge, 95-%-KI per Datei-Bootstrap je Menge;
  * Luecke = Val minus Train. Die zwei Mengen sind verschiedene Dateien, also unabhaengig gezogen (zwei
    Ziehungsfelder); innerhalb einer Menge nutzen alle Checkpoints dieselben Ziehungen (gepaart);
  * Differenz letzte minus erste Epoche je Menge (gepaart) und fuer die Luecke.

Leseregel, wie registriert, an der Rundenmenge all_rounds:
  1. "Auswendiglernen auf Partie-Ebene" bei lambda 1,0 (g2-b27): gestuetzt, wenn in beiden Seeds der Train-Brier von
     der ersten zur letzten Epoche faellt (KI der Differenz ganz unter 0), waehrend der Val-Brier steigt; widerlegt,
     wenn der Train-Brier mit dem Val-Brier steigt. Festlegung beim Bau, vor dem Lauf: "steigt" heisst Punktschaetzer
     der Differenz > 0 (das KI steht daneben); alles andere ist "nicht entschieden".
  2. Waechst die Luecke an der letzten Epoche in beiden Seeds streng monoton mit lambda, gilt "Beimischung des
     Suchwerts wirkt als Regularisierung" als gestuetzt; sonst nicht.

Pruefungen (eine rote ergibt Exit 3, das Artefakt wird trotzdem geschrieben):
  * jeder Checkpoint traegt Version und Epoche, die sein Dateiname behauptet;
  * die Dateien jedes Artefakts sind genau die der Liste aus `train_val_brier_file_sets.json`;
  * die Grundmenge je Datei ist ueber alle Checkpoints einer Menge gleich;
  * Val-Brier (train.py-gleich, `lists.all.value_val_brier`) gegen `epoch_history.value_val_brier` des Laufs:
    das ist der Beleg, dass die Val-Liste der Val-Split des Laufs ist und die Umgebung stimmt;
  * das Trainings-Manifest jedes Laufs traegt die Umgebung der Auswertung und denselben Split.

    python -X utf8 -u tools/probes/train_val_brier_readout.py --out evaluations/artifacts/train_val_brier_readout.json
"""
from __future__ import annotations

import argparse
import glob
import json
import sys
import time
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
# lambda -> Arm (lambda = Gewicht des Ausgangs; 0,3 ist g2-b25)
ARMS = [(0.15, "g2-b08"), (0.3, "g2-b25"), (0.5, "g2-b17"), (0.7, "g2-b18"), (1.0, "g2-b27")]
PURE_OUTCOME_ARM = "g2-b27"
ROUND_KEYS = ["R1", "R2", "R3", "R4", "R5", "R1-4", "all_rounds"]
DECISION_KEY = "all_rounds"
SETS = ("val", "train")
DRAWS = 1000
BOOT_SEED = {"val": 20261204, "train": 20261205}
SELFCHECK_TOL = 1e-4
SPLIT_KEYS = ("file_list", "val_frac", "val_pool", "train_file_limit", "extra_data_dir")


def ci95(d: np.ndarray) -> list[float] | None:
    d = d[np.isfinite(d)]
    return [float(np.percentile(d, 2.5)), float(np.percentile(d, 97.5))] if d.size else None


def side(ci: list[float] | None) -> str:
    """Lage des KI zur Null: 'below', 'above' oder 'contains_zero'."""
    if ci is None:
        return "none"
    return "below" if ci[1] < 0 else ("above" if ci[0] > 0 else "contains_zero")


def newest_manifest(models_dir: Path, name: str) -> Path | None:
    found = glob.glob(str(models_dir / f"manifest_train_{name}_p_*.json"))
    return Path(max(found, key=lambda p: Path(p).stat().st_mtime)) if found else None


class SetEval:
    """Ein Artefakt von checkpoint_val_eval: je Epoche Zaehler und Nenner je Datei und Rundenmenge."""

    def __init__(self, path: Path, name: str, epochs: list[int]):
        doc = json.loads(path.read_text(encoding="utf-8"))
        fields = doc["per_file_fields"]
        self.path, self.problems = path, []
        self.laufzeit = doc.get("laufzeit") or {}
        self.val_cache = doc.get("val_cache") or {}
        self.env = (doc.get("env_report") or {}).get("target") or {}
        by_stem = {Path(r["path"]).stem: r for r in doc["checkpoints"]}
        self.names = None
        self.num, self.den, self.train_py_brier = {}, {}, {}
        for e in epochs:
            stem = f"alphazero_{name}_p_ep{e}"
            r = by_stem.get(stem)
            if r is None:
                self.problems.append(f"{path.name}: {stem} fehlt")
                continue
            meta = r.get("meta") or {}
            if meta.get("version") != f"{name}_p" or meta.get("epochs") != e:
                self.problems.append(f"{path.name}: {stem} traegt version {meta.get('version')!r}, "
                                     f"epochs {meta.get('epochs')!r}")
            pf = r["per_file"]
            names = sorted(pf)
            if self.names is None:
                self.names = names
            elif names != self.names:
                self.problems.append(f"{path.name}: {stem} rechnet auf anderen Dateien")
                continue
            for rs in ROUND_KEYS:
                i_n, i_sq = fields.index(f"rb_{rs}_n"), fields.index(f"rb_{rs}_sq_net")
                self.den[(e, rs)] = np.array([pf[n][i_n] for n in names], dtype=np.float64)
                self.num[(e, rs)] = np.array([pf[n][i_sq] for n in names], dtype=np.float64)
            self.train_py_brier[e] = ((r.get("lists") or {}).get("all") or {}).get("value_val_brier")
        first = epochs[0]
        for e in epochs:
            for rs in ROUND_KEYS:
                if (e, rs) in self.den and (first, rs) in self.den and \
                        not np.array_equal(self.den[(e, rs)], self.den[(first, rs)]):
                    self.problems.append(f"{path.name}: Grundmenge {rs} Epoche {e} != Epoche {first}")

    def level(self, e: int, rs: str) -> float:
        d = self.den[(e, rs)].sum()
        return float(self.num[(e, rs)].sum() / d) if d > 0 else float("nan")

    def draws(self, e: int, rs: str, idx: np.ndarray) -> np.ndarray:
        s_num, s_den = self.num[(e, rs)][idx].sum(axis=1), self.den[(e, rs)][idx].sum(axis=1)
        with np.errstate(divide="ignore", invalid="ignore"):
            return np.where(s_den > 0, s_num / s_den, np.nan)

    def rows(self, rs: str, e: int) -> int:
        return int(round(self.den[(e, rs)].sum()))


def evaluate_run(lam: float, arm: str, seed: int, epochs: list[int], art_dir: Path, models_dir: Path,
                 file_sets: dict, env_target: dict) -> dict:
    name = f"{arm}s{seed}"
    row = {"lambda": lam, "arm": name, "problems": []}
    paths = {s: art_dir / f"train_val_brier_{name}_{s}.json" for s in SETS}
    absent = [p.name for p in paths.values() if not p.exists()]
    if absent:
        row["missing"] = f"Artefakt fehlt: {', '.join(absent)}"
        return row
    ev = {s: SetEval(paths[s], name, epochs) for s in SETS}
    for s in SETS:
        row["problems"] += ev[s].problems
        want = sorted(file_sets["lists"][s]["files"])
        if ev[s].names != want:
            row["problems"].append(f"{paths[s].name}: Dateien != Liste {file_sets['lists'][s]['path']}")
        if ev[s].env != env_target:
            row["problems"].append(f"{paths[s].name}: Umgebung der Auswertung != Umgebungsdatei")
    if any(len(ev[s].num) != len(epochs) * len(ROUND_KEYS) for s in SETS):
        row["missing"] = "Epochen unvollstaendig"
        return row
    idx = {s: np.random.default_rng(BOOT_SEED[s]).integers(0, len(ev[s].names), size=(DRAWS, len(ev[s].names)))
           for s in SETS}
    e_first, e_last = epochs[0], epochs[-1]

    # Manifest des Laufs: Umgebung, Split, Val-Brier je Epoche
    man = newest_manifest(models_dir, name)
    selfcheck = {"status": "not_applicable", "reason": "kein Trainings-Manifest"}
    if man is not None:
        doc = json.loads(man.read_text(encoding="utf-8"))
        row["manifest"] = man.name
        row["lambda_in_manifest"] = (doc.get("cli_args") or {}).get("value_target_lambda_by_round")
        if row["lambda_in_manifest"] is not None and any(abs(float(x) - lam) > 1e-9 for x in row["lambda_in_manifest"]):
            row["problems"].append(f"{man.name}: lambda {row['lambda_in_manifest']} != erwartet {lam}")
        if (doc.get("mosaic_env") or {}) != env_target:
            row["problems"].append(f"{man.name}: mosaic_env != Umgebung der Auswertung")
        ref = file_sets.get("manifests_checked") or []
        if ref:
            cli = doc.get("cli_args") or {}
            diff = [k for k in SPLIT_KEYS if cli.get(k) != ref[0].get(k)]
            if diff:
                row["problems"].append(f"{man.name}: Split-Felder {diff} != Manifest der Dateimengen")
        hist = {int(h["epoch"]): h.get("value_val_brier") for h in doc.get("epoch_history") or []}
        diffs = {e: (None if hist.get(e) is None or ev["val"].train_py_brier.get(e) is None
                     else abs(float(hist[e]) - float(ev["val"].train_py_brier[e]))) for e in epochs}
        known = [d for d in diffs.values() if d is not None]
        ok = len(known) == len(epochs) and max(known) <= SELFCHECK_TOL
        selfcheck = {"status": "PASS" if ok else "FAIL", "tolerance": SELFCHECK_TOL,
                     "max_abs_diff": max(known) if known else None, "epochs_compared": len(known),
                     "what": "lists.all.value_val_brier der Val-Menge gegen epoch_history.value_val_brier"}
        if not ok:
            row["problems"].append(f"{name}: Val-Brier weicht von epoch_history ab (max {selfcheck['max_abs_diff']}, "
                                   f"{len(known)} von {len(epochs)} Epochen verglichen)")
    else:
        row["problems"].append(f"{name}: kein Trainings-Manifest")
    row["val_brier_vs_epoch_history"] = selfcheck
    row["n_files"] = {s: len(ev[s].names) for s in SETS}
    row["n_rows"] = {s: {rs: ev[s].rows(rs, e_first) for rs in ROUND_KEYS} for s in SETS}
    row["val_cache"] = {s: ev[s].val_cache.get("window_key") for s in SETS}
    row["eval_wall_s"] = {s: ev[s].laufzeit.get("wanduhr_s") for s in SETS}
    row["eval_data_build_s"] = {s: ev[s].laufzeit.get("datenaufbau_s") for s in SETS}
    row["eval_threads"] = {s: ev[s].laufzeit.get("threads") for s in SETS}

    per_epoch = []
    for e in epochs:
        cell = {"epoch": e}
        for rs in ROUND_KEYS:
            dv, dt = ev["val"].draws(e, rs, idx["val"]), ev["train"].draws(e, rs, idx["train"])
            cell[rs] = {"train": ev["train"].level(e, rs), "train_ci95": ci95(dt),
                        "val": ev["val"].level(e, rs), "val_ci95": ci95(dv),
                        "gap": ev["val"].level(e, rs) - ev["train"].level(e, rs), "gap_ci95": ci95(dv - dt)}
        per_epoch.append(cell)
    row["epochs"] = per_epoch

    change = {}
    for rs in ROUND_KEYS:
        d = {}
        for s in SETS:
            d[s] = {"diff": ev[s].level(e_last, rs) - ev[s].level(e_first, rs),
                    "ci95": ci95(ev[s].draws(e_last, rs, idx[s]) - ev[s].draws(e_first, rs, idx[s]))}
            d[s]["ci_side"] = side(d[s]["ci95"])
        g = ((ev["val"].draws(e_last, rs, idx["val"]) - ev["train"].draws(e_last, rs, idx["train"]))
             - (ev["val"].draws(e_first, rs, idx["val"]) - ev["train"].draws(e_first, rs, idx["train"])))
        d["gap"] = {"diff": d["val"]["diff"] - d["train"]["diff"], "ci95": ci95(g), "ci_side": side(ci95(g))}
        change[rs] = d
    row["change_last_minus_first"] = {"epoch_first": e_first, "epoch_last": e_last, **change}
    row["gap_last_epoch"] = {rs: per_epoch[-1][rs]["gap"] for rs in ROUND_KEYS}
    row["gap_last_epoch_ci95"] = {rs: per_epoch[-1][rs]["gap_ci95"] for rs in ROUND_KEYS}
    return row


def memorisation_verdict(rows: list[dict], seeds: list[int]) -> dict:
    """Lesung 1 an lambda 1,0, Rundenmenge DECISION_KEY, je Seed und gesamt."""
    per_seed = {}
    for seed in seeds:
        r = next((x for x in rows if x["arm"] == f"{PURE_OUTCOME_ARM}s{seed}"), None)
        if r is None or "missing" in r:
            per_seed[f"s{seed}"] = {"missing": True}
            continue
        c = r["change_last_minus_first"][DECISION_KEY]
        train_falls = c["train"]["ci_side"] == "below"
        per_seed[f"s{seed}"] = {
            "train_diff": c["train"]["diff"], "train_ci95": c["train"]["ci95"],
            "val_diff": c["val"]["diff"], "val_ci95": c["val"]["ci95"],
            "train_falls_ci_below_zero": train_falls, "val_rises": c["val"]["diff"] > 0,
            "val_rise_ci_above_zero": c["val"]["ci_side"] == "above", "train_rises": c["train"]["diff"] > 0,
            "supports": train_falls and c["val"]["diff"] > 0,
            "refutes": c["train"]["diff"] > 0 and c["val"]["diff"] > 0}
    if any(v.get("missing") for v in per_seed.values()):
        verdict = "nicht lesbar: Seed fehlt"
    elif all(v["supports"] for v in per_seed.values()):
        verdict = "gestuetzt: Train-Brier faellt (KI ganz unter 0), Val-Brier steigt, in beiden Seeds"
    elif all(v["refutes"] for v in per_seed.values()):
        verdict = "widerlegt: Train-Brier steigt mit dem Val-Brier, in beiden Seeds"
    else:
        verdict = "nicht entschieden: weder die eine noch die andere Bedingung gilt in beiden Seeds"
    return {"arm": PURE_OUTCOME_ARM, "lambda": 1.0, "round_set": DECISION_KEY, "per_seed": per_seed,
            "verdict": verdict}


def regularisation_verdict(rows: list[dict], seeds: list[int]) -> dict:
    """Lesung 2: Luecke an der letzten Epoche ueber lambda, je Seed, Rundenmenge DECISION_KEY."""
    per_seed = {}
    for seed in seeds:
        seq = sorted((r for r in rows if r["arm"].endswith(f"s{seed}") and "missing" not in r),
                     key=lambda r: r["lambda"])
        gaps = [r["gap_last_epoch"][DECISION_KEY] for r in seq]
        complete = len(seq) == len(ARMS)
        per_seed[f"s{seed}"] = {
            "lambdas": [r["lambda"] for r in seq], "gaps": gaps,
            "gaps_ci95": [r["gap_last_epoch_ci95"][DECISION_KEY] for r in seq], "complete": complete,
            "monotone_rising": complete and all(a < b for a, b in zip(gaps, gaps[1:]))}
    if not all(v["complete"] for v in per_seed.values()):
        verdict = "nicht lesbar: Punkte fehlen"
    elif all(v["monotone_rising"] for v in per_seed.values()):
        verdict = "gestuetzt: Luecke waechst in beiden Seeds streng monoton mit lambda"
    else:
        verdict = "nicht gestuetzt: Luecke nicht in beiden Seeds monoton in lambda"
    return {"round_set": DECISION_KEY, "per_seed": per_seed, "verdict": verdict}


def print_table(rows: list[dict]) -> None:
    for r in rows:
        if "missing" in r:
            print(f"  {r['arm']} (lambda {r['lambda']}): {r['missing']}", flush=True)
            continue
        print(f"  {r['arm']} (lambda {r['lambda']}), {DECISION_KEY}, Zeilen Train {r['n_rows']['train'][DECISION_KEY]:,} "
              f"/ Val {r['n_rows']['val'][DECISION_KEY]:,}:", flush=True)
        for cell in r["epochs"]:
            c = cell[DECISION_KEY]
            print(f"    Ep {cell['epoch']}: Train {c['train']:.5f} [{c['train_ci95'][0]:.5f}; {c['train_ci95'][1]:.5f}]  "
                  f"Val {c['val']:.5f} [{c['val_ci95'][0]:.5f}; {c['val_ci95'][1]:.5f}]  "
                  f"Luecke {c['gap']:+.5f} [{c['gap_ci95'][0]:+.5f}; {c['gap_ci95'][1]:+.5f}]", flush=True)
        ch = r["change_last_minus_first"]
        c = ch[DECISION_KEY]
        print(f"    Ep {ch['epoch_last']} minus Ep {ch['epoch_first']}: "
              + "  ".join(f"{k} {c[k]['diff']:+.5f} [{c[k]['ci95'][0]:+.5f}; {c[k]['ci95'][1]:+.5f}]"
                          for k in ("train", "val", "gap"))
              + f"  Val-Brier gegen epoch_history: {r['val_brier_vs_epoch_history']['status']}", flush=True)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--seeds", type=int, nargs="+", default=[1, 2])
    ap.add_argument("--epochs", type=int, nargs="+", default=list(range(1, 9)))
    ap.add_argument("--artifact-dir", default="evaluations/artifacts")
    ap.add_argument("--models-dir", default="models")
    ap.add_argument("--file-sets", default="evaluations/artifacts/train_val_brier_file_sets.json")
    ap.add_argument("--env-file", default="tools/chains/entity_g2_train_val_brier_env.json")
    ap.add_argument("--chain-wall-s", type=float, default=None, help="Wanduhr der Kette bis zum Aufruf")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    t0, c0 = time.time(), time.process_time()
    epochs = sorted(args.epochs)
    file_sets = json.loads((ROOT / args.file_sets).read_text(encoding="utf-8"))
    env_target = json.loads((ROOT / args.env_file).read_text(encoding="utf-8"))["mosaic_env"]
    rows = []
    for seed in args.seeds:
        for lam, arm in ARMS:
            rows.append(evaluate_run(lam, arm, seed, epochs, ROOT / args.artifact_dir, ROOT / args.models_dir,
                                     file_sets, env_target))
            print(f"  gelesen {len(rows)}/{len(args.seeds) * len(ARMS)}: {rows[-1]['arm']}", flush=True)
    print_table(rows)
    problems = [p for r in rows for p in r["problems"]]
    missing = [r["arm"] for r in rows if "missing" in r]
    mem = memorisation_verdict(rows, args.seeds)
    reg = regularisation_verdict(rows, args.seeds)
    walls = [w for r in rows for w in (r.get("eval_wall_s") or {}).values() if w is not None]
    n_evals = sum(r["n_files"][s] * len(epochs) for r in rows if "missing" not in r for s in SETS)
    out = {
        "tool": "tools/probes/train_val_brier_readout.py",
        "rule": "PREREG_entity_g2_lambda_sweep.md par.5, Train/Val-Brier-Test nach dem Sweep (Leseregel)",
        "grundmenge": "Zustaende mit bekanntem Ausgang (wdl_outcome >= 0) und value_weights > 0 in je 40 Dateien "
                      "der Klasse selfplay_g1-b58-policy_*: Val-Split der Laeufe und 40 fest gezogene "
                      "Trainingsdateien; Zeilenzahlen je Arm unter n_rows",
        "einheit": "Brier = mittlerer quadratischer Fehler je Zustand, P(Sieg) des Hauptkopfs gegen den reinen "
                   "Ausgang; Luecke = Val minus Train; Differenzen = letzte minus erste Epoche",
        "bootstrap": {"unit": "Datei", "draws": DRAWS, "seeds": BOOT_SEED, "ci": "Perzentil 2,5/97,5",
                      "pairing": "innerhalb einer Menge dieselben Ziehungen fuer alle Checkpoints; Val und Train "
                                 "unabhaengig gezogen (verschiedene Dateien)"},
        "operationalisation": "an all_rounds; 'faellt' = KI der Differenz ganz unter 0 (registriert), 'steigt' = "
                              "Punktschaetzer > 0 (Festlegung beim Bau, vor dem Lauf; KI daneben); 'monoton' = "
                              "streng steigend ueber lambda 0,15 / 0,3 / 0,5 / 0,7 / 1,0",
        "file_sets": {"artifact": args.file_sets, "val": file_sets["lists"]["val"]["path"],
                      "train": file_sets["lists"]["train"]["path"],
                      "val_equals_reference_list": file_sets["checks"]["val_equals_reference_list"]},
        "env_file": args.env_file, "seeds": args.seeds, "epochs": epochs,
        "runs": rows,
        "memorisation": mem, "regularisation": reg,
        "checks": {"problems": problems, "missing": missing,
                   "status": "FAIL" if problems else ("INCOMPLETE" if missing else "PASS")},
        "standard_metrics": "Die sechs Standard-Kennzahlen (Reihen, Spalten, Strafleiste, Plattenpunkte, Punkte, "
                            "Margin) entfallen: die Messung spielt keine Partie, sie wertet Wertvorhersagen auf "
                            "gespeicherten Zustaenden aus.",
        "laufzeit": {"wanduhr_s": round(time.time() - t0, 2), "cpu_s": round(time.process_time() - c0, 2),
                     "threads": 1, "s_je_partie": None,
                     "hinweis": "wanduhr_s/cpu_s nur dieser Auswertung; die Netzauswertung steht daneben",
                     "netzauswertung_wanduhr_s_summe": round(sum(walls), 1) if walls else None,
                     "netzauswertung_laeufe": len(walls),
                     "netzauswertung_threads": sorted({t for r in rows for t in (r.get("eval_threads") or {}).values()
                                                       if t is not None}),
                     "netzauswertung_s_je_datei": round(sum(walls) / n_evals, 4) if walls and n_evals else None,
                     "netzauswertung_einheit": "Wanduhr je (Datei x Checkpoint), Geraet und Threads in den "
                                               "Einzelartefakten",
                     "cache_bau_train_s": [r["eval_data_build_s"]["train"] for r in rows if "missing" not in r],
                     "kette_wanduhr_s": args.chain_wall_s},
    }
    (ROOT / args.out).parent.mkdir(parents=True, exist_ok=True)
    (ROOT / args.out).write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"Lesung 1 (Auswendiglernen, lambda 1,0): {mem['verdict']}", flush=True)
    print(f"Lesung 2 (Luecke ueber lambda): {reg['verdict']}", flush=True)
    for p in problems:
        print(f"PRUEFUNG ROT: {p}", flush=True)
    for m in missing:
        print(f"FEHLT: {m}", flush=True)
    print(f"Pruefungen {out['checks']['status']}; Artefakt {args.out}", flush=True)
    return 3 if problems else (2 if missing else 0)


if __name__ == "__main__":
    sys.exit(main())
