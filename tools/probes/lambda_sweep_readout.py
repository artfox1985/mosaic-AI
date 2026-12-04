# -*- coding: utf-8 -*-
"""tools/probes/lambda_sweep_readout.py -- Diagnose des lambda-Sweeps ohne Maske nach der Leseregel in
`evaluations/PREREG_entity_g2_lambda_sweep.md` par.1, Absatz "Umstellung des Sweeps und Punkt 1,0".

Zwei Lesungen, beide Diagnose (der Arena-Stand kommt aus `tools/select_arena_epoch.py`, nicht von hier):

1. Kopplung ueber die Suche: je Arm und Seed aus `epoch_history` (g2-Val-Split, 40 Dateien) die Epoche des
   Brier-Minimums, die Epoche des Policy-Minimums und der Brier-Anstieg vom Minimum bis zur Policy-Epoche. Gestuetzt,
   wenn der Anstieg in beiden Seeds monoton mit lambda faellt; widerlegt, wenn er bei 1,0 nicht kleiner ist als bei 0,3.
   `value_val_brier` rechnet gegen den rohen Ausgang (`train.py`, Block "Brier-Score von P(Sieg)"), nicht gegen
   die lambda-Mischung; die Lesung ist also zwischen lambda-Punkten vergleichbar.
2. Beimischung noetig: lambda 1,0 an seinem eigenen Brier-Minimum gegen jeden Punkt darunter an dessen Brier-Minimum,
   Brier je Runde auf dem Tessa-Val-Satz gegen den reinen Ausgang, gepaart mit Datei-Bootstrap
   (`dose_curve_pairs.py` ueber die Val-Artefakte der Auswahlregel). Belegt, wenn 1,0 in mindestens einer der Runden
   3-5 in beiden Seeds signifikant schlechter ist als der beste Punkt darunter. g2-b25 (0,3) ist in den Artefakten
   nur an Epoche 2 ausgewertet (Bezugspunkt der Auswahlregel); weicht sein Brier-Minimum davon ab, steht das im
   Artefakt.

3. Rundentabelle (Nutzer 2026-12-04: Runde 1 ist staerker vom Partieausgang verzerrt als Runde 5, die gepoolte
   Lesung verdeckt das): Brier je Runde R1-R5 gegen den reinen Ausgang auf dem Tessa-Val-Satz fuer JEDE Epoche jedes
   lambda-Punkts, dazu je Runde der Brier des Suchwerts und der Konstanten, und gepaart (Datei-Bootstrap) jeder
   Punkt gegen lambda 0,3 an DERSELBEN Epoche. Quelle: die Val-Artefakte der Auswahlregel plus
   `lambda_sweep_b25s<seed>_epochs_val_eval.json` (alle acht Epochen von g2-b25, von der Kette erzeugt). Die Policy
   gibt `checkpoint_val_eval.py` nur gepoolt aus, nicht je Runde; sie steht deshalb je Epoche, nicht je Runde.

    python -X utf8 -u tools/probes/lambda_sweep_readout.py --out evaluations/artifacts/lambda_sweep_readout.json
    python -X utf8 -u tools/probes/lambda_sweep_readout.py --history-only --out ...   (ohne Val-Artefakte)
"""
from __future__ import annotations

import argparse
import glob
import json
import re
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# lambda -> Arm; 0,3 ist der Bezugspunkt g2-b25
ARMS = [(0.15, "g2-b08"), (0.3, "g2-b25"), (0.5, "g2-b17"), (0.7, "g2-b18"), (1.0, "g2-b27")]
REFERENCE_ARM, REFERENCE_EPOCH, PURE_OUTCOME_ARM = "g2-b25", 2, "g2-b27"
ROUNDS_THAT_DECIDE = ("brier_R3", "brier_R4", "brier_R5")
ROUNDS = ("R1", "R2", "R3", "R4", "R5")
STEM_RE = re.compile(r"alphazero_(g2-b\d+)s(\d+)_p_ep(\d+)$")


def merge_val_artifacts(paths: list[str], merged_path: str) -> dict:
    """Mehrere Val-Artefakte zu einem, jeder Checkpoint-Stamm einmal (erster Fund). Der Bezugspunkt g2-b25 Epoche 2
    steht im Val-Artefakt JEDES Arms, und `dose_curve_pairs.py` bricht bei doppelten Staemmen ab."""
    merged, seen = None, set()
    for a in paths:
        doc = json.loads((ROOT / a).read_text(encoding="utf-8"))
        fresh = [r for r in doc["checkpoints"] if Path(r["path"]).name not in seen]
        seen.update(Path(r["path"]).name for r in fresh)
        if merged is None:
            merged = dict(doc, checkpoints=fresh, merged_from=[a])
        else:
            merged["checkpoints"] += fresh
            merged["merged_from"].append(a)
    (ROOT / merged_path).write_text(json.dumps(merged, ensure_ascii=False), encoding="utf-8")
    return merged


def newest_manifest(name: str) -> Path | None:
    found = glob.glob(str(ROOT / "models" / f"manifest_train_{name}_p_*.json"))
    return Path(max(found, key=lambda p: Path(p).stat().st_mtime)) if found else None


def coupling_row(lam: float, arm: str, seed: int) -> dict:
    name = f"{arm}s{seed}"
    man = newest_manifest(name)
    if man is None:
        return {"lambda": lam, "arm": name, "missing": "kein Trainings-Manifest"}
    doc = json.loads(man.read_text(encoding="utf-8"))
    eh = doc.get("epoch_history") or []
    if not eh:
        return {"lambda": lam, "arm": name, "manifest": man.name, "missing": "keine epoch_history"}
    brier_min = min(eh, key=lambda e: float(e["value_val_brier"]))
    policy_min = min(eh, key=lambda e: float(e["policy_val_loss"]))
    return {"lambda": lam, "arm": name, "manifest": man.name, "epochs": len(eh),
            "lambda_in_manifest": doc.get("cli_args", {}).get("value_target_lambda_by_round"),
            "brier_min_epoch": int(brier_min["epoch"]), "brier_min": float(brier_min["value_val_brier"]),
            "policy_min_epoch": int(policy_min["epoch"]), "policy_min": float(policy_min["policy_val_loss"]),
            "brier_at_policy_epoch": float(policy_min["value_val_brier"]),
            "brier_rise_to_policy_epoch": float(policy_min["value_val_brier"]) - float(brier_min["value_val_brier"])}


def coupling_verdict(rows: list[dict]) -> dict:
    """Je Seed: faellt der Anstieg monoton mit lambda, und ist er bei 1,0 kleiner als bei 0,3?"""
    out = {}
    for seed in sorted({r["arm"][-1] for r in rows}):
        seq = sorted((r for r in rows if r["arm"].endswith(f"s{seed}") and "missing" not in r), key=lambda r: r["lambda"])
        rises = [r["brier_rise_to_policy_epoch"] for r in seq]
        by_lam = {r["lambda"]: r["brier_rise_to_policy_epoch"] for r in seq}
        out[f"s{seed}"] = {
            "lambdas": [r["lambda"] for r in seq], "rises": rises, "complete": len(seq) == len(ARMS),
            "monotone_falling": all(a >= b for a, b in zip(rises, rises[1:])) and len(seq) == len(ARMS),
            "rise_at_1_0_below_0_3": (by_lam[1.0] < by_lam[0.3]) if 1.0 in by_lam and 0.3 in by_lam else None}
    return out


def admixture_pairs(rows: list[dict], art_dir: Path, seed: int, out_stem: str) -> dict:
    by_arm = {r["arm"][:-2]: r for r in rows if r["arm"].endswith(f"s{seed}") and "missing" not in r}
    if PURE_OUTCOME_ARM not in by_arm:
        return {"missing": f"{PURE_OUTCOME_ARM}s{seed} ohne Manifest"}
    pure_stem = f"{PURE_OUTCOME_ARM}s{seed}_p_ep{by_arm[PURE_OUTCOME_ARM]['brier_min_epoch']}"
    arts, pairs, notes = set(), [], []
    pure_art = art_dir / f"arena_epoch_{PURE_OUTCOME_ARM}s{seed}_val_eval.json"
    for _, arm in ARMS:
        if arm == PURE_OUTCOME_ARM or arm not in by_arm:
            continue
        if arm == REFERENCE_ARM:  # nur an der Epoche der Auswahlregel ausgewertet, liegt im Artefakt des 1,0-Arms
            if by_arm[arm]["brier_min_epoch"] != REFERENCE_EPOCH:
                notes.append(f"{arm}s{seed}: Brier-Minimum Epoche {by_arm[arm]['brier_min_epoch']}, "
                             f"gepaart wird Epoche {REFERENCE_EPOCH} (nur diese ist ausgewertet)")
            stem = f"{arm}s{seed}_p_ep{REFERENCE_EPOCH}"
        else:
            art = art_dir / f"arena_epoch_{arm}s{seed}_val_eval.json"
            if not art.exists():
                notes.append(f"fehlt {art.name}")
                continue
            arts.add(str(art.relative_to(ROOT)))
            stem = f"{arm}s{seed}_p_ep{by_arm[arm]['brier_min_epoch']}"
        pairs.append(f"{stem}:{pure_stem}")
    if not pure_art.exists() or not pairs:
        return {"missing": f"fehlt {pure_art.name} oder keine Paare", "notes": notes}
    merged_path = str((art_dir / f"{out_stem}_admixture_val_eval_s{seed}.json").relative_to(ROOT))
    merge_val_artifacts([str(pure_art.relative_to(ROOT)), *sorted(arts)], merged_path)
    pairs_out = str((art_dir / f"{out_stem}_admixture_pairs_s{seed}.json").relative_to(ROOT))
    cmd = [sys.executable, "-X", "utf8", "tools/probes/dose_curve_pairs.py", "--artifact", merged_path,
           "--pairs", *pairs, "--out", pairs_out]
    print("  $ " + " ".join(cmd), flush=True)
    if subprocess.run(cmd, cwd=ROOT).returncode != 0:
        return {"missing": "dose_curve_pairs fehlgeschlagen", "notes": notes}
    table = []
    for p in json.loads((ROOT / pairs_out).read_text(encoding="utf-8"))["pairs"]:
        # diff = Referenz (Punkt darunter) minus Kandidat (1,0); negativ = 1,0 besser. 1,0 schlechter = KI ganz unter 0.
        worse = [m for m in ROUNDS_THAT_DECIDE if p[m]["ci95"] is not None and p[m]["ci95"][1] < 0]
        table.append({"reference": p.get("reference"), "candidate": p["candidate"], "pure_outcome_worse_in": worse,
                      "brier_diff_ref_minus_pure": {m: {"diff": p[m]["diff"], "ci95": p[m]["ci95"]} for m in ROUNDS_THAT_DECIDE}})
    return {"pure_outcome": pure_stem, "pairs_artifact": pairs_out, "pairs": table, "notes": notes}


def round_table(art_dir: Path, seed: int, out_stem: str) -> dict:
    """Brier je Runde, Epoche und lambda-Punkt (Tessa-Val, Liste "all"), plus Paare gegen lambda 0,3 an derselben Epoche."""
    sources = [art_dir / f"arena_epoch_{arm}s{seed}_val_eval.json" for _, arm in ARMS if arm != REFERENCE_ARM]
    sources.append(art_dir / f"lambda_sweep_{REFERENCE_ARM}s{seed}_epochs_val_eval.json")
    notes = [f"fehlt {p.name}" for p in sources if not p.exists()]
    present = [str(p.relative_to(ROOT)) for p in sources if p.exists()]
    if not present:
        return {"missing": "kein Val-Artefakt", "notes": notes}
    merged_path = str((art_dir / f"{out_stem}_rounds_val_eval_s{seed}.json").relative_to(ROOT))
    merged = merge_val_artifacts(present, merged_path)
    lam_of = {arm: lam for lam, arm in ARMS}
    cells, baselines, n_files = {}, None, None
    for r in merged["checkpoints"]:
        m = STEM_RE.match(Path(r["path"]).stem)
        if not m or int(m.group(2)) != seed or m.group(1) not in lam_of or "round_brier" not in r:
            continue
        arm, epoch = m.group(1), int(m.group(3))
        rb, lst = r["round_brier"]["all"], r["lists"]["all"]
        cells.setdefault(arm, {})[epoch] = {
            "policy_val_loss_pooled": lst["policy_val_loss_pooled"],
            **{rs: {"brier": rb[rs]["brier_net"], "ci95": rb[rs]["brier_net_ci95"], "n": rb[rs]["n"]} for rs in ROUNDS}}
        if baselines is None:  # Suchwert und Konstante haengen nur an den Val-Zeilen, nicht am Checkpoint
            rq = r["root_q_compare"]["all"]
            baselines = {rs: {"brier_root_q": rq[rs]["brier_root_q"], "brier_const": rq[rs]["brier_const"],
                              "n": rq[rs]["n"]} for rs in ROUNDS}
            n_files = lst["n_files"]
    ref = cells.get(REFERENCE_ARM, {})
    pairs = [f"{REFERENCE_ARM}s{seed}_p_ep{ep}:{arm}s{seed}_p_ep{ep}"
             for arm, by_ep in sorted(cells.items()) if arm != REFERENCE_ARM for ep in sorted(by_ep) if ep in ref]
    paired = {}
    if pairs:
        pairs_out = str((art_dir / f"{out_stem}_rounds_pairs_s{seed}.json").relative_to(ROOT))
        cmd = [sys.executable, "-X", "utf8", "tools/probes/dose_curve_pairs.py", "--artifact", merged_path,
               "--pairs", *pairs, "--out", pairs_out]
        print(f"  $ dose_curve_pairs.py: {len(pairs)} Paare gegen lambda 0,3 an derselben Epoche (s{seed})", flush=True)
        if subprocess.run(cmd, cwd=ROOT).returncode != 0:
            notes.append("dose_curve_pairs fehlgeschlagen, Rundentabelle ohne Paare")
        else:
            for p in json.loads((ROOT / pairs_out).read_text(encoding="utf-8"))["pairs"]:
                m = STEM_RE.match("alphazero_" + p["candidate"])
                # diff = lambda 0,3 minus Punkt; positiv = der Punkt ist besser als 0,3
                paired.setdefault(m.group(1), {})[int(m.group(3))] = {
                    rs: {"diff_ref_minus_point": p[f"brier_{rs}"]["diff"], "ci95": p[f"brier_{rs}"]["ci95"]} for rs in ROUNDS}
    else:
        notes.append("keine Paare: g2-b25 nicht an den Epochen der Sweep-Punkte ausgewertet")
    for rs in ROUNDS:
        b = (baselines or {}).get(rs, {})
        print(f"  s{seed} {rs}: Brier je Epoche (Suchwert {b.get('brier_root_q')}, Konstante {b.get('brier_const')}, "
              f"n {b.get('n')}); * = gegen 0,3 an derselben Epoche KI ganz auf einer Seite", flush=True)
        for lam, arm in ARMS:
            if arm not in cells:
                continue
            row = []
            for ep in sorted(cells[arm]):
                ci = ((paired.get(arm, {}).get(ep) or {}).get(rs) or {}).get("ci95")
                row.append(f"{cells[arm][ep][rs]['brier']:.4f}" + ("*" if ci and (ci[0] > 0 or ci[1] < 0) else " "))
            print(f"    lambda {lam:<4} {arm}: " + " ".join(row), flush=True)
    return {"grundmenge": f"Tessa-Val-Satz, Liste all, {n_files} Dateien; Paare mit Datei-Bootstrap",
            "einheit": "Brier je Zustand gegen den reinen Ausgang, je Runde des Zustands",
            "lambda_by_arm": {arm: lam for lam, arm in ARMS}, "baselines_by_round": baselines,
            "brier_by_arm_epoch_round": cells, "paired_vs_reference_same_epoch": paired,
            "merged_artifact": merged_path, "notes": notes}


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--seeds", type=int, nargs="+", default=[1, 2])
    ap.add_argument("--artifact-dir", default="evaluations/artifacts")
    ap.add_argument("--history-only", action="store_true", help="nur Lesung 1, keine Paare")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    t0, c0 = time.time(), time.process_time()
    rows = [coupling_row(lam, arm, seed) for seed in args.seeds for lam, arm in ARMS]
    for r in rows:
        if "missing" in r:
            print(f"  {r['arm']} (lambda {r['lambda']}): {r['missing']}", flush=True)
        else:
            print(f"  {r['arm']} (lambda {r['lambda']}): Brier-Min Ep {r['brier_min_epoch']} {r['brier_min']:.5f}, "
                  f"Policy-Min Ep {r['policy_min_epoch']} {r['policy_min']:.4f}, "
                  f"Anstieg {r['brier_rise_to_policy_epoch']:+.5f}", flush=True)
    out = {"rule": "PREREG_entity_g2_lambda_sweep.md par.1, Umstellung des Sweeps und Punkt 1,0 (Leseregel)",
           "grundmenge": "epoch_history: Val-Split der eigenen Partien (40 Dateien); Paare: Tessa-Val-Satz, Datei-Bootstrap",
           "einheit": "Brier je Zustand; Anstieg = Brier an der Policy-Epoche minus Brier-Minimum",
           "coupling": rows, "coupling_verdict": coupling_verdict(rows)}
    if not args.history_only:
        out["admixture"] = {f"s{s}": admixture_pairs(rows, ROOT / args.artifact_dir, s, Path(args.out).stem)
                            for s in args.seeds}
        out["rounds"] = {f"s{s}": round_table(ROOT / args.artifact_dir, s, Path(args.out).stem) for s in args.seeds}
    out["laufzeit"] = {"wanduhr_s": round(time.time() - t0, 1), "cpu_s": round(time.process_time() - c0, 1),
                       "threads": 1, "s_je_partie": None}
    Path(ROOT / args.out).write_text(json.dumps(out, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"Artefakt {args.out}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
