# -*- coding: utf-8 -*-
"""tools/select_arena_epoch.py -- Arena-Stand eines Arms nach der Auswahlregel in
`evaluations/PREREG_entity_g2_window.md` par.5b ("Auswahlregel des Arena-Stands": eine Groesse besser, die andere
gleich; Nutzer 2026-12-03, fuer b13/b14 uebernommen am selben Tag).

Regel, wie dort registriert:
1. Kandidaten: alle Epochen-Checkpoints `models/alphazero_<arm>_p_epE.pth` (Hauptkopf, vor A1).
2. Wert bleibt gleich: Brier je Runde gegen den reinen Ausgang, gepaart Kandidat gegen Bezugspunkt mit
   Datei-Bootstrap (`tools/probes/dose_curve_pairs.py`, 1.000 Ziehungen, alle Dateien der Val-Liste). Eine Epoche
   besteht, wenn in keiner der Runden 3-5 das 95-%-KI ganz auf der Seite "Kandidat schlechter" liegt.
3. Policy darf gewinnen: unter den bestehenden Epochen die mit der kleinsten `policy_val_loss` der `epoch_history`.
4. Besteht keine Epoche, hat der Arm keinen Arena-Stand (Exit 3); liegt die gewaehlte Epoche bei der Policy nicht
   unter dem Bezugspunkt, ebenfalls nicht (Exit 4, "nichts gewonnen"). Beides wird berichtet, nicht umgangen.

Die Val-Auswertung laeuft ueber `tools/checkpoint_val_eval.py`. Kandidat und Bezugspunkt bekommen je eine eigene
Umgebung (`--candidate-env`, `--reference-env`, Manifeste); sind beide gleich, rechnet EIN Lauf alles. Verschiedene
Umgebungen braucht g2-b14 (Chip-Eingang 920) gegen g2-b29 (890): ein Lauf kennt nur eine Umgebung.

    python -X utf8 -u tools/select_arena_epoch.py --arm g2-b13s1 --reference-arm g2-b01s1 \
        --val-list data/window_entity_g1_k12_val.txt --candidate-env tools/chains/entity_g2_tessa_val_eval_env.json \
        --out evaluations/artifacts/arena_epoch_g2-b13s1.json

Bezugspunkt ohne `--reference-epoch`: die Brier-beste Epoche seiner `epoch_history` (so ist der Bezugspunkt fuer
g2-b25 gegen g2-b01 registriert). Ausgabe: JSON-Artefakt mit Tabelle je Epoche, gewaehlter Epoche und Verdikt; die
letzte Zeile auf stdout ist `ARENA_EPOCH=<E>` (bei Exit 0 und 4) fuer die Ketten.
"""
from __future__ import annotations

import argparse
import glob
import json
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ROUNDS_THAT_DECIDE = ("brier_R3", "brier_R4", "brier_R5")
REPORTED = ("brier_R1", "brier_R2", "brier_R3", "brier_R4", "brier_R5", "brier_all_rounds")


def newest_manifest(arm: str) -> Path:
    found = sorted(glob.glob(str(ROOT / "models" / f"manifest_train_{arm}_p_*.json")))
    if not found:
        raise SystemExit(f"ABBRUCH: kein Trainings-Manifest models/manifest_train_{arm}_p_*.json")
    return Path(max(found, key=lambda p: Path(p).stat().st_mtime))


def epoch_history(manifest: Path) -> list[dict]:
    eh = json.loads(manifest.read_text(encoding="utf-8")).get("epoch_history") or []
    if not eh:
        raise SystemExit(f"ABBRUCH: {manifest.name} ohne epoch_history")
    return eh


def checkpoint(arm: str, epoch: int) -> str:
    rel = f"models/alphazero_{arm}_p_ep{epoch}.pth"
    if not (ROOT / rel).exists():
        raise SystemExit(f"ABBRUCH: fehlt {rel}")
    return rel


def run(cmd: list[str]) -> None:
    print("  $ " + " ".join(cmd), flush=True)
    if subprocess.run(cmd, cwd=ROOT).returncode != 0:
        raise SystemExit(f"ABBRUCH: {cmd[3]} fehlgeschlagen")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--arm", required=True, help="Kandidat ohne _p, etwa g2-b14s1")
    ap.add_argument("--reference-arm", required=True, help="Bezugspunkt ohne _p, etwa g2-b29s1")
    ap.add_argument("--reference-epoch", type=int, default=0, help="0 = Brier-beste Epoche des Bezugspunkts")
    ap.add_argument("--val-list", required=True)
    ap.add_argument("--candidate-env", default=None, help="Manifest fuer die Umgebung (Default: Trainings-Manifest)")
    ap.add_argument("--reference-env", default=None, help="Default: wie --candidate-env, sonst Trainings-Manifest")
    ap.add_argument("--allow-build", action="store_true")
    ap.add_argument("--device", default="cuda")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    t0, c0 = time.time(), time.process_time()

    cand_man = newest_manifest(args.arm)
    ref_man = newest_manifest(args.reference_arm)
    cand_eh = epoch_history(cand_man)
    ref_eh = epoch_history(ref_man)
    ref_epoch = args.reference_epoch or int(min(ref_eh, key=lambda e: float(e["value_val_brier"]))["epoch"])
    ref_row = next((e for e in ref_eh if int(e["epoch"]) == ref_epoch), None)
    if ref_row is None:
        raise SystemExit(f"ABBRUCH: Epoche {ref_epoch} fehlt in {ref_man.name}")
    ref_ckpt = checkpoint(args.reference_arm, ref_epoch)
    cand = [(int(e["epoch"]), float(e["policy_val_loss"]), checkpoint(args.arm, int(e["epoch"]))) for e in cand_eh]
    cand_env = args.candidate_env or str(cand_man.relative_to(ROOT))
    ref_env = args.reference_env or (args.candidate_env if args.candidate_env else str(ref_man.relative_to(ROOT)))
    print(f"Kandidat {args.arm}: {len(cand)} Epochen ({cand_man.name}); Bezugspunkt {ref_ckpt} "
          f"(policy_val {float(ref_row['policy_val_loss']):.4f}); Val {args.val_list}", flush=True)

    stem = Path(args.out).stem
    art_dir = Path(args.out).parent
    extra = (["--allow-build"] if args.allow_build else []) + ["--device", args.device]
    evals = []
    if cand_env == ref_env:
        e = str(art_dir / f"{stem}_val_eval.json")
        run([sys.executable, "-X", "utf8", "tools/checkpoint_val_eval.py", "--checkpoints", ref_ckpt,
             *[c for _, _, c in cand if c != ref_ckpt], "--val-list", args.val_list, "--train-manifest", cand_env, *extra, "--out", e])
        evals.append(e)
    else:
        for tag, env, ckpts in (("ref", ref_env, [ref_ckpt]), ("cand", cand_env, [c for _, _, c in cand])):
            e = str(art_dir / f"{stem}_val_eval_{tag}.json")
            run([sys.executable, "-X", "utf8", "tools/checkpoint_val_eval.py", "--checkpoints", *ckpts,
                 "--val-list", args.val_list, "--train-manifest", env, *extra, "--out", e])
            evals.append(e)
    pairs_out = str(art_dir / f"{stem}_pairs.json")
    ref_stem = f"{args.reference_arm}_p_ep{ref_epoch}"
    run([sys.executable, "-X", "utf8", "tools/probes/dose_curve_pairs.py", "--artifact", *evals,
         "--pairs", *[f"{ref_stem}:{args.arm}_p_ep{ep}" for ep, _, _ in cand], "--out", pairs_out])
    pairs = {p["candidate"]: p for p in json.loads(Path(ROOT / pairs_out).read_text(encoding="utf-8"))["pairs"]}

    table = []
    for ep, pol, _ in cand:
        p = pairs[f"{args.arm}_p_ep{ep}"]
        # dose_curve_pairs: diff = Referenz minus Kandidat, positiv = Kandidat besser. Schlechter = KI ganz unter 0.
        worse = [m for m in ROUNDS_THAT_DECIDE if p[m]["ci95"] is not None and p[m]["ci95"][1] < 0]
        table.append({"epoch": ep, "policy_val_loss": pol, "passes": not worse, "worse_in": worse,
                      "brier_diff_ref_minus_cand": {m: {"diff": p[m]["diff"], "ci95": p[m]["ci95"]} for m in REPORTED}})
        print(f"  Epoche {ep}: policy_val {pol:.4f}  " + "  ".join(
            f"{m[6:]} {p[m]['diff']:+.4f} [{p[m]['ci95'][0]:+.4f}; {p[m]['ci95'][1]:+.4f}]" for m in ROUNDS_THAT_DECIDE)
            + ("  besteht" if not worse else f"  FAELLT ({', '.join(worse)})"), flush=True)
    passing = [r for r in table if r["passes"]]
    ref_pol = float(ref_row["policy_val_loss"])
    if not passing:
        verdict, code, chosen = "kein Arena-Stand: keine Epoche haelt den Wert", 3, None
    else:
        chosen = min(passing, key=lambda r: r["policy_val_loss"])
        if chosen["policy_val_loss"] < ref_pol:
            verdict, code = "Arena-Stand gewaehlt", 0
        else:
            verdict, code = "nichts gewonnen: Policy der gewaehlten Epoche nicht unter dem Bezugspunkt", 4
    out = {"rule": "PREREG_entity_g2_window.md par.5b, Auswahlregel des Arena-Stands",
           "arm": args.arm, "candidate_manifest": cand_man.name, "candidate_env": cand_env,
           "reference": {"arm": args.reference_arm, "epoch": ref_epoch, "checkpoint": ref_ckpt,
                         "policy_val_loss": ref_pol, "manifest": ref_man.name, "env": ref_env},
           "val_list": args.val_list, "grundmenge": "alle Dateien der Val-Liste, Datei-Bootstrap 1.000 Ziehungen",
           "einheit": "Brier je Zustand gegen den reinen Ausgang; policy_val_loss aus epoch_history (eigener Val-Split)",
           "epochs": table, "chosen_epoch": None if chosen is None else chosen["epoch"], "verdict": verdict,
           "artifacts": {"val_eval": evals, "pairs": pairs_out},
           "laufzeit": {"wanduhr_s": round(time.time() - t0, 1), "cpu_s": round(time.process_time() - c0, 1),
                        "threads": None, "s_je_partie": None,
                        "hinweis": "cpu_s nur dieses Prozesses; die Auswertung laeuft in Unterprozessen"}}
    Path(ROOT / args.out).write_text(json.dumps(out, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"Verdikt: {verdict}; Artefakt {args.out}", flush=True)
    if chosen is not None:
        print(f"ARENA_EPOCH={chosen['epoch']}", flush=True)
    return code


if __name__ == "__main__":
    sys.exit(main())
