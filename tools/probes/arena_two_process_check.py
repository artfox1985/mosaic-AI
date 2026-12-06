# -*- coding: utf-8 -*-
"""Zwei Paar-Arenen als zwei PROZESSE: stoeren sie sich wie zwei Brett-Aufrufe in einem Prozess?

Anlass (evaluations/PREREG_arena_concurrent_board_calls.md par.2): zwei gleichzeitige
Brett-Aufrufe in EINEM Prozess (`--board-calls parallel`) sind mit nativer Inferenz 1,20-
bis 1,50-mal langsamer als nacheinander. Ungemessen war, ob dasselbe fuer zwei getrennte
Prozesse gilt (je ein eigener Interpreter, eigener rayon-Pool, eigene Netze). Traegt das,
koennen die zwei Seeds einer festen Arena gleichzeitig laufen.

Ablauf, je Auftrag (`--job`) ein Block = `--pairs` Paare mit `board_calls="sequential"`:
  1. allein:        Auftrag 1, danach Auftrag 2 (je ein Kindprozess)
  2. gleichzeitig:  beide Kindprozesse zugleich
Verglichen werden die Partie-Records je Auftrag zwischen "allein" und "gleichzeitig"
(Feld fuer Feld, ohne Zeitfelder; Vergleich aus paired_gating_board_calls_bytecheck.py)
und die Wanduhr: Summe der zwei Einzellaeufe gegen die Wanduhr des gleichzeitigen Laufs.

Das ist ein Messlauf (CPU-Volllast). Start ohne Pipe:

  python -u tools/probes/arena_two_process_check.py \\
      --job models/<a1>.onnx,models/<b1>.onnx,models/<s1>.spec.json,models/<s1>.spec.json \\
      --job models/<a2>.onnx,models/<b2>.onnx,models/<s2>.spec.json,models/<s2>.spec.json \\
      --sims 400 --threads 7 --seed 20263101 --out evaluations/artifacts/<name>.json

Die Inferenz folgt der Umgebung (`MOSAIC_ENTITY_NATIVE`), sie wird im Artefakt vermerkt.
Kein Eintrag im Trend-Log, keine Champion-Uebernahme.
"""
from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

TOOLS = Path(__file__).resolve().parents[1]
BASE_DIR = TOOLS.parent
sys.path.insert(0, str(TOOLS))
sys.path.insert(0, str(Path(__file__).resolve().parent))

try:
    sys.stdout.reconfigure(encoding="utf-8")
except Exception:
    pass


def run_worker(args) -> int:
    """Ein Block einer Paarung in diesem Prozess; Ergebnis als JSON nach --worker-out."""
    import paired_gating as pg

    model_a, model_b, spec_a, spec_b = args.job[0].split(",")
    pg.append_run = lambda **_: None   # kein Eintrag in evaluations/arena_trends.csv
    t_wall0, t_cpu0 = time.monotonic(), time.process_time()
    result = pg.run_paired_gating(
        model_a, model_b, name_a=None, name_b=None, sims_a=args.sims, sims_b=args.sims,
        c_puct_a=args.c_puct, c_puct_b=args.c_puct, block_size=args.pairs,
        max_pairs=args.pairs, base_seed=args.seed, threads=args.threads,
        promote_winner=False, spec_a=spec_a, spec_b=spec_b, log_games=True,
        partial_path=None, resume=False, fixed_length=True, board_calls="sequential",
    )
    payload = {
        "games": result.get("games") or [],
        "per_pair_scores": result.get("per_pair_scores"),
        "laufzeit_arena": result.get("laufzeit"),
        "worker_wall_s": round(time.monotonic() - t_wall0, 1),
        "worker_process_cpu_s": round(time.process_time() - t_cpu0, 1),
    }
    Path(args.worker_out).write_text(json.dumps(payload), encoding="utf-8")
    return 0


def spawn(job: str, out_path: Path, args) -> subprocess.Popen:
    cmd = [sys.executable, "-X", "utf8", "-u", str(Path(__file__).resolve()),
           "--worker", "--worker-out", str(out_path), "--job", job,
           "--sims", str(args.sims), "--c-puct", str(args.c_puct),
           "--threads", str(args.threads), "--seed", str(args.seed),
           "--pairs", str(args.pairs)]
    return subprocess.Popen(cmd, cwd=str(BASE_DIR))


def load(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def main(argv=None) -> int:
    p = argparse.ArgumentParser(description="Zwei Paar-Arenen als zwei Prozesse")
    p.add_argument("--job", action="append", required=True,
                   help="model_a,model_b,spec_a,spec_b (zweimal angeben)")
    p.add_argument("--sims", type=int, default=400)
    p.add_argument("--c-puct", type=float, default=1.5)
    p.add_argument("--threads", type=int, default=7, help="Threads JE Prozess")
    p.add_argument("--seed", type=int, required=True)
    p.add_argument("--pairs", type=int, default=5)
    p.add_argument("--nebenlast", default="", help="Freitext: was lief daneben")
    p.add_argument("--out", default=None)
    p.add_argument("--worker", action="store_true")
    p.add_argument("--worker-out", default=None)
    args = p.parse_args(argv)
    if args.worker:
        return run_worker(args)
    if len(args.job) != 2:
        p.error("genau zwei --job angeben")

    from paired_gating_board_calls_bytecheck import first_difference
    from runtime_block import laufzeit_block

    t_wall0, t_cpu0 = time.monotonic(), time.process_time()
    tmp = Path(tempfile.mkdtemp(prefix="two_proc_", dir=str(BASE_DIR / "evaluations" / "artifacts")))
    solo, solo_wall = [], []
    for i, job in enumerate(args.job):
        out = tmp / f"solo_{i}.json"
        print(f"[allein] Auftrag {i + 1} startet", flush=True)
        t0 = time.monotonic()
        rc = spawn(job, out, args).wait()
        if rc != 0:
            print(f"Auftrag {i + 1} allein fehlgeschlagen ({rc})", flush=True)
            return 1
        solo_wall.append(round(time.monotonic() - t0, 1))
        solo.append(load(out))
        print(f"[allein] Auftrag {i + 1} fertig nach {solo_wall[-1]} s", flush=True)

    print("[gleichzeitig] beide Auftraege starten", flush=True)
    t0 = time.monotonic()
    outs = [tmp / f"both_{i}.json" for i in range(2)]
    procs = [spawn(job, out, args) for job, out in zip(args.job, outs)]
    codes = [pr.wait() for pr in procs]
    both_wall = round(time.monotonic() - t0, 1)
    if any(codes):
        print(f"gleichzeitiger Lauf fehlgeschlagen ({codes})", flush=True)
        return 1
    both = [load(o) for o in outs]
    print(f"[gleichzeitig] fertig nach {both_wall} s", flush=True)

    excluded: set = set()
    diffs = [first_difference(s["games"], b["games"], f"job{i}.games", excluded)
             for i, (s, b) in enumerate(zip(solo, both))]
    n_games = [min(len(s["games"]), len(b["games"])) for s, b in zip(solo, both)]
    verdict = "GLEICH" if all(d is None for d in diffs) and all(n_games) else "ABWEICHUNG"
    solo_sum = round(sum(solo_wall), 1)
    n_total = sum(len(s["games"]) for s in solo)
    report = {
        "prereg": "evaluations/PREREG_arena_concurrent_board_calls.md",
        "werkzeug": "tools/probes/arena_two_process_check.py",
        "verdict_partien": verdict,
        "first_difference": diffs,
        "n_games_compared": n_games,
        "excluded_time_keys": sorted(excluded),
        "config": {"jobs": args.job, "sims": args.sims, "c_puct": args.c_puct,
                   "threads_per_process": args.threads, "seed": args.seed,
                   "pairs": args.pairs, "board_calls": "sequential",
                   "MOSAIC_ENTITY_NATIVE": os.environ.get("MOSAIC_ENTITY_NATIVE")},
        "allein": {"wanduhr_s_je_auftrag": solo_wall, "wanduhr_s_summe": solo_sum,
                   "arena_laufzeit": [s["laufzeit_arena"] for s in solo],
                   "prozess_cpu_s": [s["worker_process_cpu_s"] for s in solo],
                   "einheit": "Sekunden Wanduhr des Kindprozesses samt Start und Netz-Laden"},
        "gleichzeitig": {"wanduhr_s": both_wall,
                         "arena_laufzeit": [b["laufzeit_arena"] for b in both],
                         "prozess_cpu_s": [b["worker_process_cpu_s"] for b in both]},
        "verhaeltnis_gleichzeitig_zu_summe_allein": round(both_wall / solo_sum, 3) if solo_sum else None,
        "s_je_partie": {"allein": round(solo_sum / n_total, 2) if n_total else None,
                        "gleichzeitig": round(both_wall / n_total, 2) if n_total else None,
                        "n_partien": n_total},
        "nebenlast": args.nebenlast,
        "laufzeit": laufzeit_block(t_wall0, cpu_start=t_cpu0, threads=args.threads,
                                   n_games=n_total * 2),
    }
    # Erst das Artefakt, dann aufraeumen: ein gesperrtes Verzeichnis (Dateisynchronisation)
    # darf das Ergebnis nicht kosten. Beim ersten Lauf am 2026-12-06 ist genau das passiert.
    out_path = Path(args.out) if args.out else (
        BASE_DIR / "evaluations" / "artifacts" / "arena_two_process_check.json")
    out_path.write_text(json.dumps(report, indent=1, ensure_ascii=False), encoding="utf-8")
    try:
        for f in list(tmp.iterdir()):
            f.unlink()
        tmp.rmdir()
    except OSError as exc:
        print(f"Hinweis: Zwischenverzeichnis {tmp.name} nicht entfernt ({exc})", flush=True)
    print(f"Partien: {verdict}; allein {solo_wall} = {solo_sum} s, gleichzeitig {both_wall} s, "
          f"Verhaeltnis {report['verhaeltnis_gleichzeitig_zu_summe_allein']}", flush=True)
    print(f"Artefakt: {out_path}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
