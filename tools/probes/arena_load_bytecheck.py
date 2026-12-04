# -*- coding: utf-8 -*-
"""Byte-Pruefung einer Arena gegen ihr eigenes Artefakt unter anderer Lastlage (2026-12-04).

Frage: verfaelscht CPU-Nebenlast die Partien einer gepaarten Arena noch, oder kostet sie nur
Laufzeit? (`CLAUDE.md`, "Messungen laufen EXKLUSIV"; Anlass der Regel: `docs/pitfalls.md`,
"CPU-Nebenlast verstuemmelt Arena-Partien", 2026-08-20.)

Spielt die ersten `--pairs` Paare einer schon gelaufenen Arena noch einmal (gleiche Modelle,
Specs, Sims, Seed, Blockgroesse, Betriebsart der Brett-Aufrufe) und vergleicht die
Partie-Records Feld fuer Feld mit den ersten 2 x `--pairs` Records des Referenz-Artefakts.
Die Lastlage des Wiederholungslaufs steht in `--load-label` (z.B. "exklusiv" oder
"neben cargo build") und wandert ins Artefakt; das Skript erzeugt selbst keine Nebenlast.

Vergleich und Zeitfeld-Ausnahme: `paired_gating_board_calls_bytecheck.first_difference`.

  python -X utf8 -u tools/probes/arena_load_bytecheck.py --reference <arena.json> \\
      --model-a models/<a>.onnx --model-b models/<b>.onnx --name-a <a> --name-b <b> \\
      --spec-a models/<a>.spec.json --spec-b models/<b>.spec.json --sims 400 --c-puct 1.5 \\
      --seed <seed> --threads 14 --board-calls parallel --pairs 10 \\
      --load-label exklusiv --out evaluations/artifacts/arena_load_bytecheck_<label>.json

Messlauf (CPU-Volllast). Kein Eintrag im Trend-Log, keine Champion-Uebernahme.
"""
from __future__ import annotations

import argparse
import json
import re
import sys
import time
from pathlib import Path

TOOLS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOLS))
sys.path.insert(0, str(TOOLS / "probes"))

try:
    sys.stdout.reconfigure(encoding="utf-8")
except Exception:
    pass

import paired_gating as pg  # noqa: E402
from paired_gating_board_calls_bytecheck import first_difference  # noqa: E402
from runtime_block import laufzeit_block  # noqa: E402


def main(argv=None) -> int:
    p = argparse.ArgumentParser(description="Byte-Pruefung einer Arena unter anderer Lastlage")
    p.add_argument("--reference", required=True, help="Artefakt der schon gelaufenen Arena")
    p.add_argument("--model-a", required=True)
    p.add_argument("--model-b", required=True)
    p.add_argument("--name-a", required=True)
    p.add_argument("--name-b", required=True)
    p.add_argument("--spec-a", required=True)
    p.add_argument("--spec-b", required=True)
    p.add_argument("--sims", type=int, required=True)
    p.add_argument("--c-puct", type=float, required=True)
    p.add_argument("--seed", type=int, required=True)
    p.add_argument("--threads", type=int, required=True)
    p.add_argument("--board-calls", choices=pg.BOARD_CALL_MODES, required=True)
    p.add_argument("--block-size", type=int, default=pg.BLOCK_SIZE)
    p.add_argument("--pairs", type=int, default=10)
    p.add_argument("--load-label", required=True, help="Lastlage des Wiederholungslaufs, Freitext")
    p.add_argument("--out", required=True)
    args = p.parse_args(argv)
    if args.pairs % args.block_size != 0:
        raise SystemExit("ABBRUCH: --pairs muss ein Vielfaches von --block-size sein")

    reference = json.loads(Path(args.reference).read_text(encoding="utf-8"))
    ref_games = (reference.get("games") or [])[: 2 * args.pairs]
    if len(ref_games) != 2 * args.pairs:
        raise SystemExit(f"ABBRUCH: Referenz traegt nur {len(ref_games)} Partie-Records")

    t_wall0, t_cpu0 = time.monotonic(), time.process_time()
    print(f"Start: {args.pairs} Paare = {2 * args.pairs} Partien, Lastlage '{args.load_label}', "
          f"threads={args.threads}, board_calls={args.board_calls}", flush=True)
    original_append_run = pg.append_run
    pg.append_run = lambda **_: None   # kein Eintrag in evaluations/arena_trends.csv
    try:
        result = pg.run_paired_gating(
            args.model_a, args.model_b, name_a=args.name_a, name_b=args.name_b,
            sims_a=args.sims, sims_b=args.sims, c_puct_a=args.c_puct, c_puct_b=args.c_puct,
            block_size=args.block_size, max_pairs=args.pairs, base_seed=args.seed,
            threads=args.threads, promote_winner=False, spec_a=args.spec_a, spec_b=args.spec_b,
            log_games=True, partial_path=None, resume=False, fixed_length=True,
            board_calls=args.board_calls,
        )
    finally:
        pg.append_run = original_append_run
    new_games = result.get("games") or []

    excluded: set = set()
    diff = first_difference(ref_games, new_games, "games", excluded)
    if diff is not None:
        m = re.match(r"games\[(\d+)\]", diff["path"])
        if m:
            g = ref_games[int(m.group(1))]
            diff["game"] = {k: g.get(k) for k in ("pair_index", "orientation", "block_seed")}
        # im Bericht heissen die beiden Seiten hier Referenz und Wiederholung
        diff["reference"] = diff.pop("sequential", None)
        diff["rerun"] = diff.pop("parallel", None)
    verdict = "GLEICH" if diff is None else "ABWEICHUNG"
    report = {
        "verdict": verdict,
        "first_difference": diff,
        "n_games_compared": len(ref_games),
        "excluded_time_keys": sorted(excluded),
        "load_label": args.load_label,
        "reference": args.reference,
        "reference_laufzeit": reference.get("laufzeit"),
        "config": {"model_a": args.model_a, "model_b": args.model_b, "spec_a": args.spec_a,
                   "spec_b": args.spec_b, "sims": args.sims, "c_puct": args.c_puct,
                   "seed": args.seed, "threads": args.threads, "board_calls": args.board_calls,
                   "block_size": args.block_size, "pairs": args.pairs},
        "mosaic_env": result.get("mosaic_env"),
        "rerun_laufzeit": result.get("laufzeit"),
        "laufzeit": laufzeit_block(t_wall0, cpu_start=t_cpu0, threads=args.threads,
                                   n_games=len(new_games)),
    }
    out_path = Path(args.out)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(report, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"ERGEBNIS: {verdict} ({len(ref_games)} Partien verglichen, Lastlage "
          f"'{args.load_label}', ausgenommene Zeitfelder: {sorted(excluded) or 'keine'})", flush=True)
    if diff is not None:
        print(f"  erste Abweichung: {json.dumps(diff, ensure_ascii=False)[:2000]}", flush=True)
    print(f"Artefakt: {out_path}", flush=True)
    return 0 if verdict == "GLEICH" else 1


if __name__ == "__main__":
    raise SystemExit(main())
