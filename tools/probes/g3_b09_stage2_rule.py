# -*- coding: utf-8 -*-
"""tools/probes/g3_b09_stage2_rule.py -- Stufe-2-Regel von g3-b09 (PREREG_entity_g3_window.md par.15.3).

Liest die Artefakte von tools/checkpoint_val_eval.py (`g3_b09_stage2_rule_s<N>_eval.json`, je Seed alle Epochen-
und Viertelstaende, Referenz = P) und rechnet:
  * Brier R3 bis R5 je Stand, ZEILENGEWICHTET (Summe der Quadratfehler R3+R4+R5 / Summe der Zeilen R3+R4+R5,
    Spalten rb_R3/R4/R5_* aus per_file; Grundmenge: Zeilen mit wdl_outcome >= 0 und value_weights > 0);
  * K = Stand mit kleinstem Wert, P = Epoche mit kleinster policy_val_loss (Manifest epoch_history);
  * gepaarte Differenz P minus K je Zustand, KI 95 aus 1.000 Datei-Ziehungen (dieselben Ziehungen wie das
    Werkzeug: default_rng(seed).integers(0, n_files, (draws, n_files)), Block = Datei).
    Intervall ohne 0 mit Differenz > 0 = P schlechter = Verfall zulasten von P.
Optional Mitlesen: --extra-eval <json> (Bezug, nur Epochenstaende) und --train-eval <json>-Paare, siehe main.

    python -X utf8 -u tools/probes/g3_b09_stage2_rule.py --out evaluations/artifacts/g3_b09_stage2_rule.json

Quellzelle: --cell (Default b09, bitgleiches Verhalten wie vor der Parametrisierung). Fuer den Kopf-Ast auf 52.000
(PREREG_entity_g4_experiment_plan.md par.9) laeuft dieselbe Regel mit --cell b16 (Stufe 2 = g3-b17, Stufe 3 = g3-b18,
Bezug mit freiem Kopf = g3-b06): die Werkzeug-Artefakte heissen dann g3_b16_stage2_rule_s<N>_eval.json (Val, alle
Epochen- und Viertelstaende von g3-b16sN_p, Referenz P), das Ergebnis g3_b16_stage2_rule.json. Das Mitlesen (Luecke Val
minus Train gegen den Bezug) laeuft bei einer anderen Zelle als b09 nur, wenn die Train- und Bezugs-Artefakte
(g3_b16_stage2_rule_train_s<N>.json, g3_b16_stage2_rule_ref_val_s<N>.json) vorhanden sind.
"""
from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from checkpoint_val_eval import PER_FILE_FIELDS  # noqa: E402

IX = {f: i for i, f in enumerate(PER_FILE_FIELDS)}
RS = ("R3", "R4", "R5")


def sums(per_file, names):
    """je Datei (n, sq) ueber R3..R5 summiert, als Arrays."""
    n = np.array([sum(per_file[x][IX[f"rb_{r}_n"]] for r in RS) for x in names], dtype=np.float64)
    sq = np.array([sum(per_file[x][IX[f"rb_{r}_sq_net"]] for r in RS) for x in names], dtype=np.float64)
    return n, sq


def ci95(d):
    d = d[np.isfinite(d)]
    return [float(np.percentile(d, 2.5)), float(np.percentile(d, 97.5))]


def load(path):
    return json.load(open(ROOT / path, encoding="utf-8"))


def label(cp_path):
    return Path(cp_path).stem.split("_p_")[-1]


def analyse_seed(seed, eval_json, manifest_path):
    d = load(eval_json)
    man = load(manifest_path)
    bs = d["bootstrap"]
    cps = d["checkpoints"]
    names = sorted(cps[0]["per_file"])
    rng = np.random.default_rng(bs["seed"])
    idx = rng.integers(0, len(names), size=(bs["draws"], len(names)))
    per = {}
    for c in cps:
        lab = label(c["path"])
        n, sq = sums(c["per_file"], names)
        per[lab] = {"path": c["path"], "n_rows_r3_r5": int(n.sum()), "brier_r3_r5": float(sq.sum() / n.sum()),
                    "brier_all_rounds_trainpy": c["lists"]["all"]["value_val_brier"],
                    "policy_val_loss": c["lists"]["all"]["policy_val_loss"],
                    "n_val_rows": c["lists"]["all"]["n_samples"], "_n": n, "_sq": sq}
    ns = {v["n_rows_r3_r5"] for v in per.values()}
    assert len(ns) == 1, f"Grundmenge ungleich: {ns}"
    # P aus dem Manifest
    hist = man["epoch_history"]
    p_epoch = min(hist, key=lambda e: e["policy_val_loss"])
    P = f"ep{p_epoch['epoch']}"
    # Gegenprobe: policy_val_loss des Werkzeugs je Epoche gegen Manifest
    pol_check = {f"ep{e['epoch']}": {"manifest": e["policy_val_loss"], "tool": per[f"ep{e['epoch']}"]["policy_val_loss"]}
                 for e in hist}
    K = min(per, key=lambda k: per[k]["brier_r3_r5"])
    def draws(lab):
        n, sq = per[lab]["_n"], per[lab]["_sq"]
        return sq[idx].sum(axis=1) / n[idx].sum(axis=1)
    diff_draws = draws(P) - draws(K)
    diff = per[P]["brier_r3_r5"] - per[K]["brier_r3_r5"]
    ci = ci95(diff_draws) if K != P else [0.0, 0.0]
    if K == P:
        verdict = "kein Verfall (K = P)"
    elif ci[0] > 0:
        verdict = "Verfall zulasten von P (KI ohne 0)"
    else:
        verdict = "kein Verfall nachgewiesen (KI enthaelt 0 oder liegt zugunsten von P)"
    # Reihe sortiert nach Stand
    def key(lab):
        if lab.startswith("ep"):
            return (int(lab[2:]), 1.0)
        e, p = lab[1:].split("p")
        return (int(e) - 1 + int(p) / 100.0, 0.0)
    order = sorted(per, key=lambda l: key(l)[0] if not l.startswith("ep") else int(l[2:]))
    series = [{"stand": l, "n_rows_r3_r5": per[l]["n_rows_r3_r5"], "brier_r3_r5": per[l]["brier_r3_r5"],
               "brier_val_all_rounds": per[l]["brier_all_rounds_trainpy"],
               "policy_val_loss": per[l]["policy_val_loss"]} for l in order]
    return {"seed": seed, "eval_artifact": eval_json, "manifest": manifest_path,
            "n_files": len(names), "unit": "Brier = mittlerer quadratischer Fehler je Zustand, P(Sieg) gegen reinen Ausgang",
            "base": "Zeilen R3 bis R5 mit wdl_outcome>=0 und value_weights>0 auf data/window_entity_g3_val.txt (100 Dateien)",
            "n_rows_r3_r5": per[K]["n_rows_r3_r5"],
            "P": P, "P_policy_val_loss": p_epoch["policy_val_loss"], "P_source": f"{manifest_path} epoch_history (kleinste policy_val_loss)",
            "policy_val_loss_check": pol_check,
            "K": K, "K_brier_r3_r5": per[K]["brier_r3_r5"], "P_brier_r3_r5": per[P]["brier_r3_r5"],
            "diff_P_minus_K": diff, "diff_ci95": ci, "bootstrap": bs, "verdict_seed": verdict,
            "series": series, "selfcheck": {c["path"]: c["selfcheck"]["status"] for c in cps},
            "laufzeit_eval": d["laufzeit"], "_per": per, "_names": names}


def epoch_brier(eval_json, arm, seed):
    """Brier je Epoche (ep1..4) eines Arms aus einem Werkzeug-Artefakt: all_rounds und R3-R5, pooled."""
    d = load(eval_json)
    out = {}
    for c in d["checkpoints"]:
        stem = Path(c["path"]).stem
        if not stem.startswith(f"alphazero_{arm}s{seed}_p_ep"):
            continue
        ep = int(stem.rsplit("_ep", 1)[1])
        names = sorted(c["per_file"])
        n, sq = sums(c["per_file"], names)
        na = sum(c["per_file"][x][IX["rb_all_rounds_n"]] for x in names)
        sa = sum(c["per_file"][x][IX["rb_all_rounds_sq_net"]] for x in names)
        out[ep] = {"brier_all_rounds": sa / na, "n_all_rounds": int(na), "brier_r3_r5": float(sq.sum() / n.sum()),
                   "n_r3_r5": int(n.sum())}
    return out, d["laufzeit"]


def gap_block(seed, cell="b09", ref_cell="b01"):
    A = "evaluations/artifacts"
    pre = f"g3_{cell}_stage2_rule"
    own, ref = f"g3-{cell}", f"g3-{ref_cell}"
    res = {}
    for arm in (own, ref):
        if arm == own:
            val, lt_v = epoch_brier(f"{A}/{pre}_s{seed}_eval.json", arm, seed)
        else:
            val, lt_v = epoch_brier(f"{A}/{pre}_ref_val_s{seed}.json", arm, seed)
        tr, lt_t = epoch_brier(f"{A}/{pre}_train_s{seed}.json", arm, seed)
        eps = sorted(val)
        res[arm] = {"val": val, "train": tr,
                    "gap_val_minus_train_all_rounds": {e: val[e]["brier_all_rounds"] - tr[e]["brier_all_rounds"] for e in eps},
                    "gap_val_minus_train_r3_r5": {e: val[e]["brier_r3_r5"] - tr[e]["brier_r3_r5"] for e in eps},
                    "brier_min_epoch_all_rounds": min(eps, key=lambda e: val[e]["brier_all_rounds"]),
                    "brier_min_epoch_r3_r5": min(eps, key=lambda e: val[e]["brier_r3_r5"]),
                    "laufzeit_val_eval": lt_v, "laufzeit_train_eval": lt_t}
    return res


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=None, help="Default evaluations/artifacts/g3_<cell>_stage2_rule.json")
    ap.add_argument("--seeds", nargs="*", type=int, default=[1, 2])
    ap.add_argument("--cell", default="b09", help="Quellzelle der Stufe 1 (b09 = Bestand, b16 = Kopf-Ast auf 52.000)")
    ap.add_argument("--ref-cell", default=None, help="Bezugszelle mit freiem Kopf fuers Mitlesen (Default b01 bei b09, sonst b06)")
    args = ap.parse_args()
    cell = args.cell
    ref_cell = args.ref_cell or ("b01" if cell == "b09" else "b06")
    stages = {"b09": ("g3-b10", "g3-b11"), "b16": ("g3-b17", "g3-b18"), "b21": ("g3-b22", "g3-b23")}
    st2, st3 = stages.get(cell, ("Stufe 2", "Stufe 3"))
    pre = f"g3_{cell}_stage2_rule"
    out_path = args.out or f"evaluations/artifacts/{pre}.json"
    t0 = time.time()
    res = {}
    for s in args.seeds:
        man = sorted((ROOT / "models").glob(f"manifest_train_g3-{cell}s{s}_p_*.json"))[-1].relative_to(ROOT).as_posix()
        r = analyse_seed(s, f"evaluations/artifacts/{pre}_s{s}_eval.json", man)
        r.pop("_per"); r.pop("_names")
        # Mitlesen: bei b09 Pflicht (Bestand), bei anderen Zellen nur mit vorhandenen Train-/Bezugs-Artefakten
        have_gap = cell == "b09" or all((ROOT / f"evaluations/artifacts/{pre}_{k}_s{s}.json").exists()
                                        for k in ("train", "ref_val"))
        if have_gap:
            r["mitlesen_ohne_verdikt"] = {
                "was": "Luecke Val minus Train des Wert-Briers je Epoche (Train = 100 feste Trainingsdateien, "
                       f"evaluations/artifacts/g3_{cell}_train_files_100.txt, Val = 100 Dateien g3-Val-Satz) und Epoche des "
                       f"Brier-Minimums (nur Epochenstaende ep1..4), g3-{cell} gegen den Bezug g3-{ref_cell} gleichen Seeds (freier Kopf)",
                **gap_block(s, cell, ref_cell)}
        res[f"seed{s}"] = r
        print(f"Seed {s}: K {r['K']} ({r['K_brier_r3_r5']:.5f}) P {r['P']} ({r['P_brier_r3_r5']:.5f}) "
              f"diff {r['diff_P_minus_K']:+.5f} KI {r['diff_ci95']} -> {r['verdict_seed']}", flush=True)
    v = [r["verdict_seed"] for r in res.values()]
    if all(x.startswith("Verfall") for x in v):
        overall = f"Verfall (beide Seeds): {st2} laeuft ab K"
    elif all(x.startswith("kein Verfall") for x in v):
        overall = f"kein Verfall nachgewiesen (beide Seeds): Stufe 2 entfaellt, {st3} sitzt auf Stand P"
    else:
        overall = "Seeds uneinig: Nutzer-Entscheid"
    out = {"tool": "tools/probes/g3_b09_stage2_rule.py", "prereg": "PREREG_entity_g3_window.md par.15.3",
           "created": time.strftime("%Y-%m-%dT%H:%M:%S"), "seeds": res, "verdict": overall,
           "laufzeit": {"wanduhr_s": round(time.time() - t0, 1), "cpu_s": round(time.process_time(), 1), "threads": 1,
                        "s_je_partie": None, "note": "Nachrechnung aus Artefakten, keine Partien"}}
    (ROOT / out_path).write_text(json.dumps(out, indent=1, ensure_ascii=False), encoding="utf-8")
    print(overall)


if __name__ == "__main__":
    main()
