"""Anteil der Netz-Inferenz an der Partiezeit der Netz-gegen-Netz-Arena.

Auftrag 2026-12-08 (Wanduhr der gepaarten Arena, Hebel "Buendeln von Blattanfragen").
Spielt Bloecke wie `tools/paired_gating.py` mit `--board-calls sequential` (zwei
Brett-Aufrufe `mosaic_rust.net_vs_net_arena_match` nacheinander, je `--pairs`
Partien) und liest danach das env-gegatete Zeitprofil
(`MOSAIC_PROFILE_SELFPLAY=1`, `profiling.rs::selfplay_profile`): Inferenz-Zeit,
Aufrufe, Zeilen und Zeilen-Histogramm je geladenem Netz.

Lesart: die Profilzaehler summieren Nanosekunden JE THREAD. Der Nenner des Anteils
ist deshalb die Summe der Thread-Partiezeiten. Die Arena misst sie nicht selbst
(`total_selfplay` zaehlt nur im Self-Play), also steht hier als Nenner die
Prozess-CPU-Zeit der Brett-Aufrufe (`time.process_time`, alle Threads) und zur
Kontrolle Wanduhr mal gleichzeitige Partien. Beide stehen im Artefakt.

Es werden keine Korpusdateien geschrieben. Aufruf (exklusiv):
    python -X utf8 -u tools/probes/arena_inference_share_probe.py \\
        --model-a models/<a>.onnx --model-b models/<b>.onnx --spec models/<spec>.json
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def repo_relative(path: str) -> str:
    """Pfad relativ zum Repo mit Vorwaertsschraegstrichen; ausserhalb des Repos nur der Dateiname."""
    try:
        return Path(path).resolve().relative_to(ROOT.resolve()).as_posix()
    except ValueError:
        return Path(path).name


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--model-a", required=True)
    ap.add_argument("--model-b", required=True)
    ap.add_argument("--spec-a", required=True)
    ap.add_argument("--spec-b", required=True)
    ap.add_argument("--sims", type=int, default=400)
    ap.add_argument("--pairs", type=int, default=5, help="Paare je Block (Blockgroesse)")
    ap.add_argument("--blocks", type=int, default=1)
    ap.add_argument("--threads", type=int, default=14)
    ap.add_argument("--seed", type=int, default=20261208)
    ap.add_argument("--c-puct", type=float, default=None)
    ap.add_argument("--side-load", default="keine", help="Nebenlast waehrend des Laufs, Freitext")
    ap.add_argument("--out", default="evaluations/artifacts/arena_inference_share_probe.json")
    args = ap.parse_args()

    # Vor dem Import: beide Schalter liest die Engine einmalig je Prozess.
    os.environ["MOSAIC_PROFILE_SELFPLAY"] = "1"
    os.environ["MOSAIC_ENTITY_NATIVE"] = "1"
    sys.path.insert(0, str(ROOT))
    sys.path.insert(0, str(ROOT / "tools"))
    sys.path.insert(0, str(ROOT / "engine" / "py"))
    import mosaic_rust as mr
    import paired_gating as pg
    from runtime_block import laufzeit_block

    c_puct = pg.DEFAULT_C_PUCT if args.c_puct is None else args.c_puct
    a, b = str(ROOT / args.model_a), str(ROOT / args.model_b)
    spec_a, spec_b = str(ROOT / args.spec_a), str(ROOT / args.spec_b)
    mr.selfplay_profile_reset()
    t_wall, t_cpu = time.monotonic(), time.process_time()
    blocks = []
    for bi in range(args.blocks):
        seed = args.seed + bi
        tb = time.monotonic()
        # Wie paired_gating.run_block_pair, sequential: Brett-Tausch mit gleichem Seed.
        for first, second, sp1, sp2 in ((a, b, spec_a, spec_b), (b, a, spec_b, spec_a)):
            raw = mr.net_vs_net_arena_match(
                first, second, sims_a=args.sims, sims_b=args.sims, n_games=args.pairs, seed=seed,
                num_threads=args.threads, c_puct_a=c_puct, c_puct_b=c_puct, spec_a=sp1, spec_b=sp2)
            games = json.loads(raw)
            if len(games) != args.pairs:
                raise SystemExit(f"ABBRUCH: {len(games)} Partien statt {args.pairs}")
        blocks.append(round(time.monotonic() - tb, 2))
        print(f"Block {bi + 1}/{args.blocks}: {blocks[-1]} s", flush=True)
    n_games = 2 * args.pairs * args.blocks
    runtime = laufzeit_block(t_wall, cpu_start=t_cpu, threads=args.threads, n_games=n_games)
    prof = json.loads(mr.selfplay_profile_json())
    if not prof.get("enabled"):
        raise SystemExit("ABBRUCH: Profil nicht aktiv (MOSAIC_PROFILE_SELFPLAY)")

    concurrent = min(args.pairs, args.threads) if args.threads > 1 else 1
    inf_s = prof["net_inference_ns"] / 1e9
    cpu_s = runtime["cpu_s"]
    wall_threads_s = runtime["wanduhr_s"] * concurrent
    # Engine meldet den Ladepfad absolut; ins Artefakt nur relativ zum Repo (oeffentliches Repo, CLAUDE.md).
    per_net = [{**n, "path": repo_relative(n.get("path", ""))} for n in prof.get("per_net", [])]
    rows = sum(n["rows"] for n in per_net)
    calls = sum(n["calls"] for n in per_net)
    out = {
        "auftrag": "Hebel Buendeln von Blattanfragen: Inferenz-Anteil in der Netz-gegen-Netz-Arena",
        "modell_a": args.model_a, "modell_b": args.model_b,
        "spec_a": args.spec_a, "spec_b": args.spec_b,
        "sims": args.sims, "paare_je_block": args.pairs, "bloecke": args.blocks,
        "board_calls": "sequential", "native": True, "seed_basis": args.seed,
        "nebenlast": args.side_load,
        "anteil": {
            "n_partien": n_games,
            "grundmenge": "alle Netz-Aufrufe (Drafting-Suche, Wurzel, Tiling-Auswahl, Rundenuebergang) "
                          "beider Seiten in diesen Partien",
            "einheit": "Inferenz-Zeit (Summe ueber Threads) je Nenner",
            "inferenz_s": round(inf_s, 2),
            "nenner_cpu_s": cpu_s,
            "anteil_an_cpu": round(inf_s / cpu_s, 4) if cpu_s else None,
            "nenner_wanduhr_mal_gleichzeitige_partien_s": round(wall_threads_s, 2),
            "gleichzeitige_partien": concurrent,
            "anteil_an_wanduhr_mal_partien": round(inf_s / wall_threads_s, 4) if wall_threads_s else None,
        },
        "aufrufe": {"calls": calls, "rows": rows,
                    "rows_per_call": round(rows / calls, 3) if calls else None,
                    "us_per_row": round(inf_s * 1e6 / rows, 1) if rows else None,
                    "calls_je_partie": round(calls / n_games, 1)},
        "per_net": per_net,
        "profil_roh": {k: v for k, v in prof.items() if k != "per_net"},
        "block_wanduhr_s": blocks,
        "laufzeit": runtime,
    }
    Path(ROOT / args.out).write_text(json.dumps(out, indent=2, ensure_ascii=False), encoding="utf-8")
    print(json.dumps({"anteil": out["anteil"], "aufrufe": out["aufrufe"], "laufzeit": runtime},
                     indent=2, ensure_ascii=False), flush=True)
    for n in per_net:
        print(f"  Netz load_seq {n['load_seq']}: {n['calls']} Aufrufe, {n['rows_per_call']:.2f} Zeilen je Aufruf, "
              f"{n['us_per_row']:.0f} us je Zeile, Histogramm 1/2/3-4/5-8/9-16/17-32/33+ "
              f"{n['hist_rows_1_2_3to4_5to8_9to16_17to32_33plus']}", flush=True)
    print(f"Artefakt {args.out}", flush=True)


if __name__ == "__main__":
    os.chdir(ROOT)
    main()
