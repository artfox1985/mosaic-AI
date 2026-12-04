# -*- coding: utf-8 -*-
"""Byte-Pruefung `--board-calls` in tools/paired_gating.py (2026-12-04).

Spielt DIESELBE Paarung (gleiche Modelle, Specs, Sims, Seed) einmal mit
`board_calls="sequential"` und einmal mit `board_calls="parallel"`, beide mit
`log_games` und fester Laenge, und vergleicht die Partie-Records (Feld `games`
des Gating-Ergebnisses: Rust-Record samt `log` plus die Zuordnungsfelder
`pair_index`, `orientation`, `block_seed`, `board0_name`, `side_names`) Feld fuer
Feld. Ausgenommen sind nur Zeit- und Laufzeitfelder (`is_time_key`).
Zusaetzlich verglichen: die Wertungsfelder des Gating-Ergebnisses (Siege,
Paar-Klassen, LLR, Punkte, Blockzeilen ohne `duration_s`).

Ausgabe: GLEICH oder die erste Abweichung (Partie, Feld, bei `log` die erste
abweichende Zeile), dazu beide `laufzeit`-Bloecke und das Verhaeltnis
cpu_s / wanduhr_s je Betriebsart.

Das ist ein Messlauf (CPU-Volllast): nur exklusiv starten
(/mosaic-measurement-run). Ein Block = 5 Paare = 10 Partien je Betriebsart.

  python -u tools/probes/paired_gating_board_calls_bytecheck.py \\
      --model-a models/<a>.onnx --model-b models/<b>.onnx \\
      --spec-a models/<a>.spec.json --spec-b models/<b>.spec.json \\
      --sims 400 --threads 14 --seed 20261204

Der Trend-Log (`append_run`) wird abgeklemmt, keine Champion-Uebernahme, kein
Zwischenstand: der Lauf hinterlaesst nur sein eigenes Artefakt.
"""
from __future__ import annotations

import argparse
import json
import re
import sys
import time
from pathlib import Path

TOOLS = Path(__file__).resolve().parents[1]
BASE_DIR = TOOLS.parent
sys.path.insert(0, str(TOOLS))

try:
    sys.stdout.reconfigure(encoding="utf-8")
except Exception:
    pass

import paired_gating as pg  # noqa: E402
from runtime_block import laufzeit_block  # noqa: E402

# Zeit-/Laufzeitfelder: Name enthaelt eines dieser Woerter als Wortteil
# zwischen Unterstrichen. Die Arena-Records tragen nach dem Stand von
# engine/src/self_play.rs keine solchen Felder (ungeprueft fuer jede
# Record-Variante); die Ausnahme steht hier fuer den Fall, dass eines dazukommt,
# und jedes tatsaechlich ausgenommene Feld wird im Artefakt genannt.
TIME_KEY_RE = re.compile(r"(^|_)(time|wall|elapsed|sec|secs|ms|duration|laufzeit|wanduhr)(_|$)")

# Wertungsfelder des Gating-Ergebnisses, die in beiden Betriebsarten gleich
# sein muessen (alles, was aus den Partien folgt).
RESULT_KEYS = ("done_pairs", "n_games_total", "a_wins_total", "b_wins_total",
               "pair_a_sweeps_b", "pair_b_sweeps_c", "pair_splits", "sprt_llr",
               "report_mcnemar_p", "mean_pair_diff", "ci95", "avg_score_a", "avg_score_b",
               "per_pair_scores", "avg_floor_a", "avg_floor_b", "zerozero_anteil",
               "sprt_first_crossing", "sprt_decision_at_end")


def is_time_key(key: str) -> bool:
    return bool(TIME_KEY_RE.search(key))


def first_difference(a, b, path: str, excluded: set):
    """Erste Abweichung zwischen zwei JSON-Werten als dict, sonst None.
    Zeitfelder (is_time_key) werden in dicts uebersprungen und in `excluded`
    gesammelt."""
    if isinstance(a, dict) and isinstance(b, dict):
        keys = sorted(set(a) | set(b))
        for k in keys:
            if is_time_key(k):
                excluded.add(k)
                continue
            if k not in a or k not in b:
                return {"path": f"{path}.{k}", "sequential": a.get(k, "<fehlt>"),
                        "parallel": b.get(k, "<fehlt>")}
            d = first_difference(a[k], b[k], f"{path}.{k}", excluded)
            if d is not None:
                return d
        return None
    if isinstance(a, list) and isinstance(b, list):
        for i, (x, y) in enumerate(zip(a, b)):
            d = first_difference(x, y, f"{path}[{i}]", excluded)
            if d is not None:
                return d
        if len(a) != len(b):
            return {"path": f"{path} (Laenge)", "sequential": len(a), "parallel": len(b)}
        return None
    if a != b or type(a) is not type(b):
        return {"path": path, "sequential": a, "parallel": b}
    return None


def run_mode(mode: str, args) -> dict:
    print(f"[{mode}] Start: {args.pairs} Paare = {2 * args.pairs} Partien, "
          f"threads={args.threads}", flush=True)
    t0 = time.monotonic()
    original_append_run = pg.append_run
    pg.append_run = lambda **_: None   # kein Eintrag in evaluations/arena_trends.csv
    try:
        result = pg.run_paired_gating(
            args.model_a, args.model_b, name_a=args.name_a, name_b=args.name_b,
            sims_a=args.sims_a, sims_b=args.sims_b, c_puct_a=args.c_puct_a,
            c_puct_b=args.c_puct_b, block_size=args.pairs, max_pairs=args.pairs,
            base_seed=args.seed, threads=args.threads, promote_winner=False,
            spec_a=args.spec_a, spec_b=args.spec_b, log_games=True,
            partial_path=None, resume=False, fixed_length=True, board_calls=mode,
        )
    finally:
        pg.append_run = original_append_run
    print(f"[{mode}] fertig nach {time.monotonic() - t0:.1f} s", flush=True)
    return result


def cpu_per_wall(runtime: dict):
    wall, cpu = runtime.get("wanduhr_s"), runtime.get("cpu_s")
    return round(cpu / wall, 2) if wall and cpu is not None else None


def main(argv=None) -> int:
    p = argparse.ArgumentParser(description="Byte-Pruefung paired_gating --board-calls")
    p.add_argument("--model-a", required=True)
    p.add_argument("--model-b", required=True)
    p.add_argument("--name-a", default=None)
    p.add_argument("--name-b", default=None)
    p.add_argument("--spec-a", default=None)
    p.add_argument("--spec-b", default=None)
    p.add_argument("--sims", type=int, default=None, help="Setzt sims-a UND sims-b gleich")
    p.add_argument("--sims-a", type=int, default=pg.DEFAULT_SIMS)
    p.add_argument("--sims-b", type=int, default=pg.DEFAULT_SIMS)
    p.add_argument("--c-puct-a", type=float, default=pg.DEFAULT_C_PUCT)
    p.add_argument("--c-puct-b", type=float, default=pg.DEFAULT_C_PUCT)
    p.add_argument("--threads", type=int, default=14)
    p.add_argument("--seed", type=int, required=True)
    p.add_argument("--pairs", type=int, default=pg.BLOCK_SIZE,
                   help="Paare (= ein Block), Default die Blockgroesse 5")
    p.add_argument("--out", default=None,
                   help="Ziel-JSON (Default: evaluations/paired_gating_board_calls_bytecheck.json)")
    args = p.parse_args(argv)
    if args.sims is not None:
        args.sims_a = args.sims_b = args.sims
    pg.split_board_threads(args.threads)   # ValueError vor jedem Spiel
    out_path = Path(args.out) if args.out else (
        BASE_DIR / "evaluations" / "paired_gating_board_calls_bytecheck.json")

    t_wall0, t_cpu0 = time.monotonic(), time.process_time()
    results = {mode: run_mode(mode, args) for mode in ("sequential", "parallel")}
    seq, par = results["sequential"], results["parallel"]

    excluded: set = set()
    games_seq, games_par = seq.get("games") or [], par.get("games") or []
    diff = first_difference(games_seq, games_par, "games", excluded)
    if diff is not None:
        m = re.match(r"games\[(\d+)\]", diff["path"])
        if m:
            g = games_seq[int(m.group(1))]
            diff["game"] = {k: g.get(k) for k in ("pair_index", "orientation", "block_seed",
                                                  "game_seed")}
    if diff is None:
        diff = first_difference({k: seq.get(k) for k in RESULT_KEYS},
                                {k: par.get(k) for k in RESULT_KEYS}, "result", excluded)
    if diff is None:
        strip = lambda blocks: [{k: v for k, v in b.items() if k != "duration_s"}
                                for b in blocks]
        diff = first_difference(strip(seq.get("blocks") or []), strip(par.get("blocks") or []),
                                "blocks", excluded)

    verdict = "GLEICH" if diff is None and games_seq else "ABWEICHUNG"
    if not games_seq:
        diff = diff or {"path": "games", "sequential": "<leer>", "parallel": len(games_par)}

    lz_seq, lz_par = seq.get("laufzeit") or {}, par.get("laufzeit") or {}
    report = {
        "verdict": verdict,
        "first_difference": diff,
        "n_games_compared": min(len(games_seq), len(games_par)),
        "excluded_time_keys": sorted(excluded),
        "config": {"model_a": args.model_a, "model_b": args.model_b,
                   "spec_a": args.spec_a, "spec_b": args.spec_b,
                   "sims_a": args.sims_a, "sims_b": args.sims_b,
                   "c_puct_a": args.c_puct_a, "c_puct_b": args.c_puct_b,
                   "threads": args.threads, "threads_per_call_parallel":
                       list(pg.split_board_threads(args.threads)),
                   "seed": args.seed, "pairs": args.pairs},
        "laufzeit_by_mode": {
            "sequential": {**lz_seq, "cpu_per_wall": cpu_per_wall(lz_seq)},
            "parallel": {**lz_par, "cpu_per_wall": cpu_per_wall(lz_par)},
        },
        "wall_ratio_parallel_to_sequential": (
            round(lz_par["wanduhr_s"] / lz_seq["wanduhr_s"], 3)
            if lz_seq.get("wanduhr_s") and lz_par.get("wanduhr_s") is not None else None),
        "mosaic_env": seq.get("mosaic_env"),
        "laufzeit": laufzeit_block(t_wall0, cpu_start=t_cpu0, threads=args.threads,
                                   n_games=len(games_seq) + len(games_par)),
    }
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(report, indent=2, ensure_ascii=False), encoding="utf-8")

    print("-" * 60, flush=True)
    print(f"ERGEBNIS: {verdict} ({report['n_games_compared']} Partien verglichen, "
          f"ausgenommene Zeitfelder: {report['excluded_time_keys'] or 'keine'})", flush=True)
    if diff is not None:
        print(f"  erste Abweichung: {json.dumps(diff, ensure_ascii=False)[:2000]}", flush=True)
    for mode in ("sequential", "parallel"):
        lz = report["laufzeit_by_mode"][mode]
        print(f"  {mode:>10}: wanduhr {lz.get('wanduhr_s')} s, cpu {lz.get('cpu_s')} s, "
              f"cpu/wanduhr {lz.get('cpu_per_wall')}, s_je_partie {lz.get('s_je_partie')}",
              flush=True)
    print(f"Artefakt: {out_path}", flush=True)
    return 0 if verdict == "GLEICH" else 1


if __name__ == "__main__":
    raise SystemExit(main())
