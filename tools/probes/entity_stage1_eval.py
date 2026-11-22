"""Auswertung Stufe 1 der Entity-Prereg (evaluations/PREREG_entity_attention_architecture.md par.6.2).

Liest je Arm und Seed das juengste Trainings-Manifest
(models/manifest_train_entity-s1-<arm>-seed<s>_*.json), nimmt je Metrik ihren EIGENEN besten
Checkpoint ueber die Epochen (Einheit seit dem Nutzer-Entscheid 2026-11-22) und bildet je Seed die
gepaarte Differenz fs_entity - fs_2d. Grundmenge: Val-Split des Fensters, gleich in allen Laeufen;
Einheit: mittlerer Verlust je Sample. Dazu der exakte zweiseitige Vorzeichentest.

Regel par.6.2: STOP, wenn fs_entity in Value-Brier UND Policy-Kreuzentropie im gepaarten Mittel
schlechter ist (Richtung, unabhaengig von Signifikanz); sonst GO zur Arena.

Aufruf: python -X utf8 tools/probes/entity_stage1_eval.py [--seeds 1-6] [--out pfad.json]
"""
import argparse
import glob
import json
import math
import time

METRICS = {
    "value_brier": "value_val_brier",
    "policy_ce": "policy_val_loss",
    "points_mse": "points_val_loss",
}
ARMS = ("fs_2d", "fs_entity")


def best_per_metric(manifest_path):
    with open(manifest_path, encoding="utf-8") as fh:
        man = json.load(fh)
    hist = man.get("epoch_history") or []
    if len(hist) < man.get("laufzeit", {}).get("epochen", 12):
        raise SystemExit(f"{manifest_path}: nur {len(hist)} Epochen im Verlauf, Lauf unvollstaendig")
    out = {}
    for name, field in METRICS.items():
        row = min(hist, key=lambda r: r[field])
        out[name] = {"value": row[field], "epoch": row["epoch"]}
    out["wanduhr_s"] = man.get("laufzeit", {}).get("wanduhr_s")
    out["manifest"] = manifest_path.replace("\\", "/")
    return out


def sign_test_two_sided(n_neg, n):
    k = min(n_neg, n - n_neg)
    p = sum(math.comb(n, i) for i in range(k + 1)) / 2 ** n
    return min(1.0, 2 * p)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--seeds", default="1-6")
    ap.add_argument("--out", default=None)
    args = ap.parse_args()
    t0, c0 = time.time(), time.process_time()
    lo, hi = (int(x) for x in args.seeds.split("-"))
    seeds = list(range(lo, hi + 1))
    runs = {}
    for s in seeds:
        for arm in ARMS:
            files = sorted(glob.glob(f"models/manifest_train_entity-s1-{arm}-seed{s}_*.json"))
            if not files:
                raise SystemExit(f"kein Manifest fuer {arm} seed {s}")
            runs[(arm, s)] = best_per_metric(files[-1])
    result = {"seeds": seeds, "per_seed": [], "summary": {}}
    for s in seeds:
        row = {"seed": s}
        for name in METRICS:
            a, b = runs[("fs_2d", s)][name], runs[("fs_entity", s)][name]
            row[name] = {"fs_2d": a, "fs_entity": b, "diff": b["value"] - a["value"]}
        row["wanduhr_s"] = {arm: runs[(arm, s)]["wanduhr_s"] for arm in ARMS}
        row["manifests"] = {arm: runs[(arm, s)]["manifest"] for arm in ARMS}
        result["per_seed"].append(row)
    n = len(seeds)
    for name in METRICS:
        diffs = [r[name]["diff"] for r in result["per_seed"]]
        mean = sum(diffs) / n
        sd = math.sqrt(sum((d - mean) ** 2 for d in diffs) / (n - 1)) if n > 1 else float("nan")
        n_neg = sum(d < 0 for d in diffs)
        result["summary"][name] = {
            "mean_diff": mean, "sd_diff": sd, "n": n,
            "entity_better": n_neg, "sign_test_p_two_sided": sign_test_two_sided(n_neg, n),
        }
    worse_both = (result["summary"]["value_brier"]["mean_diff"] > 0
                  and result["summary"]["policy_ce"]["mean_diff"] > 0)
    result["verdict_par_6_2"] = "STOP" if worse_both else "GO zur Arena"
    result["laufzeit"] = {"wanduhr_s": round(time.time() - t0, 3),
                          "cpu_s": round(time.process_time() - c0, 3),
                          "threads": 1, "s_je_partie": None}
    for name, sm in result["summary"].items():
        print(f"{name:12s} mittlere Diff {sm['mean_diff']:+.5f} (sd {sm['sd_diff']:.5f}), "
              f"Entity besser {sm['entity_better']}/{n}, Vorzeichentest p = {sm['sign_test_p_two_sided']:.4f}",
              flush=True)
    print(f"Verdikt par.6.2: {result['verdict_par_6_2']}", flush=True)
    if args.out:
        with open(args.out, "w", encoding="utf-8") as fh:
            json.dump(result, fh, indent=2, ensure_ascii=False)
        print(f"Artefakt: {args.out}", flush=True)


if __name__ == "__main__":
    main()
