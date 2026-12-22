"""Self-Play-Kostenprofil @400: s je Partie und Aufteilung nach Kostenposten.

Auftrag 2026-11-30 (PREREG_entity_search_generations.md par.10.12). Fuehrt
Netz-Self-Play IM SELBEN PROZESS aus (`mosaic_rust.net_self_play_games`, wie die
Chunk-Kinder von `self_play.py`), damit das Profil (`MOSAIC_PROFILE_SELFPLAY=1`,
`profiling.rs::selfplay_profile`) auslesbar ist. Einstellung wie Klasse
`policy-s400` aus `models/entity_gen1_tessa.recipe.json` (Env, tau-Stichentscheid
Modus 2, Weg C, deviate_prob 1.0, Root-Noise, chunk 10, threads 10), Spec und Modell
per Argument. Es werden KEINE Korpusdateien geschrieben.

Profilzaehler summieren Nanosekunden JE THREAD; Anteile beziehen sich deshalb auf
`total_selfplay_ns` (Summe der Partiedauern ueber alle Threads), nicht auf die
Wanduhr. s je Partie (Wanduhr) = Wanduhr / Partien bei 10 parallelen Partien.

Aufruf (exklusiv):
    python -X utf8 -u tools/probes/selfplay_cost_profile.py --model models/alphazero_g1-b04_best.onnx \\
        --label entity_tract --games 150
    ... --native  (setzt MOSAIC_ENTITY_NATIVE=1)
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

# Einstellung Klasse policy-s400 (models/entity_gen1_tessa.recipe.json, common + env),
# so wie self_play.py sie in den Chunk-Prozessen setzt (self_play.py um :350).
RECIPE_ENV = {
    "MOSAIC_STACK_DRAW_RESEARCH": "1",
    "MOSAIC_SINGLE_PASS_OTHER_VAL": "1",
    "MOSAIC_R5_NET_SOLVER": "0",
    "MOSAIC_TAU_ARGMAX_FROM_MOVE": "1",
    "MOSAIC_DEVIATE_PROB": "1.0",
    "MOSAIC_DEVIATE_CANDIDATES": "6",
    "MOSAIC_ACTION_TEMP": "0",
    "MOSAIC_EXCURSION_PROB": "0.0",
    "MOSAIC_START_SLOT_RANDOM_P": "0.15",
    "MOSAIC_RETURN_ORDER_RANDOM_P": "0.81",
    "MOSAIC_TIE_MIRROR_P": "0.5",
    "MOSAIC_LABEL_RNG_SPLIT": "1",
    "MOSAIC_EXCURSION_RESHUFFLE": "1",
    "MOSAIC_DOME_DICE": "0",
    "MOSAIC_DOME_DICE_SIMS": "600",
    "MOSAIC_DOME_DICE_LAST_ROUND": "4",
    "MOSAIC_DOME_DICE_PLACE_EPS": "0.0",
    "MOSAIC_DOME_DICE_PRIOR_TEMP": "0.0",
    "MOSAIC_TAU_TIEBREAK_Q": "2",
    "MOSAIC_PROFILE_SELFPLAY": "1",
}


LABELS = {
    "net_inference": "Netz-Inferenz (Net::eval*)",
    "feature_build": "Merkmalsbau (features_for_net, ohne Tiling-Loeser darin)",
    "tiling_solver": "Tiling-Loeser (solve_round_final_score*)",
    "determinize": "Determinisierung (Wurzel)",
    "bootstrap_value": "Bootstrap/Rundenuebergang ohne Netz (bootstrap_value_after_rounds)",
    "round5_alphabeta": "Runde-5-Alpha-Beta ohne Tiling",
    "gumbel_search": "Suche eigen (Baum, Zustandsklone, Zuege, Backprop)",
    "total_selfplay": "Rest Partieschleife (Records, Labels, Tiling-Entscheid, Startsetzung)",
}


def breakdown(prof: dict) -> dict:
    """Ueberschneidungsfreie Posten: exklusive Zeit je Messpunkt (profiling.rs
    `exclusive_ns`, Summe ueber Threads), Anteil an total_selfplay_ns."""
    total = float(prof.get("total_selfplay_ns") or 0)
    excl = prof.get("exclusive_ns") or {}
    return {LABELS.get(k, k): {"ns": float(v), "anteil": (float(v) / total if total else None)}
            for k, v in sorted(excl.items(), key=lambda kv: -float(kv[1]))}


def per_net_summary(entries: list, games: int, nets_per_chunk: int) -> dict:
    """Summiert die je-Netz-Eintraege (einer je Netz und Chunk). Je Chunk laedt
    `run_net_self_play` zuerst den Schueler, danach den Lehrer (self_play.rs
    `Net::load_auto(model_path)` vor `teacher_net`); die Rolle ist deshalb der
    Rang der Ladereihenfolge modulo `nets_per_chunk`."""
    out: dict = {}
    entries = sorted(entries, key=lambda e: e["load_seq"])
    for i, e in enumerate(entries):
        role = ("schueler", "lehrer")[i % nets_per_chunk] if nets_per_chunk == 2 else "netz"
        key = f"{role}|{Path(e['path']).name}|native={e['native']}"
        a = out.setdefault(key, {"calls": 0, "rows": 0, "ns": 0, "hist": [0] * 7, "netze": 0})
        a["calls"] += e["calls"]
        a["rows"] += e["rows"]
        a["ns"] += e["ns"]
        a["netze"] += 1
        a["hist"] = [x + y for x, y in zip(a["hist"], e["hist_rows_1_2_3to4_5to8_9to16_17to32_33plus"])]
    for a in out.values():
        a["us_je_aufruf"] = a["ns"] / 1e3 / max(1, a["calls"])
        a["us_je_zeile"] = a["ns"] / 1e3 / max(1, a["rows"])
        a["zeilen_je_aufruf"] = a["rows"] / max(1, a["calls"])
        a["aufrufe_je_partie"] = a["calls"] / max(1, games)
        a["netzzeit_s_je_partie"] = a["ns"] / 1e9 / max(1, games)
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--model", required=True)
    ap.add_argument("--spec", default="models/v35-b16_brierbest.spec.json")
    ap.add_argument("--label", required=True)
    ap.add_argument("--games", type=int, default=150)
    ap.add_argument("--chunk", type=int, default=10)
    ap.add_argument("--threads", type=int, default=10)
    ap.add_argument("--sims", type=int, default=400)
    ap.add_argument("--seed", type=int, default=20269300)
    ap.add_argument("--native", action="store_true", help="MOSAIC_ENTITY_NATIVE=1")
    ap.add_argument("--out-dir", default="evaluations/artifacts")
    # Zusaetzliche Umgebung KEY=WERT (z.B. MOSAIC_INTERLEAVE_ENABLED=1), mehrfach.
    ap.add_argument("--env", action="append", default=[])
    # Rohe Records (JSON-Zeilen) fuer Zugidentitaets-Vergleiche vorher/nachher.
    ap.add_argument("--dump-records", default="")
    args = ap.parse_args()

    env = dict(RECIPE_ENV)
    env["MOSAIC_ENTITY_NATIVE"] = "1" if args.native else "0"
    for kv in args.env:
        k, _, v = kv.partition("=")
        env[k.strip()] = v
    os.environ.update(env)
    import mosaic_rust as mr  # noqa: E402  (nach dem Setzen der Umgebung)
    if args.dump_records and os.path.exists(args.dump_records):
        os.remove(args.dump_records)

    engine_config = json.loads(mr.engine_config_json())
    mr.selfplay_profile_reset()
    if hasattr(mr, "tiling_dup_stats_reset"):
        mr.tiling_dup_stats_reset()
    if hasattr(mr, "tiling_leaf_totals_reset"):
        mr.tiling_leaf_totals_reset()
    t_wall = time.time()
    t_cpu = time.process_time()
    games = 0
    moves = 0
    scores: list[list[float]] = []
    chunk_idx = 0
    while games < args.games:
        n = min(args.chunk, args.games - games)
        raw = mr.net_self_play_games(
            model_path=str(ROOT / args.model), n_games=n, base_sims=args.sims, c_puct=1.5,
            seed=args.seed + chunk_idx, num_threads=args.threads, prefix=f"costprof_{args.label}_c{chunk_idx}",
            add_root_noise=True, deterministic=False, record_rtv=False, spec=str(ROOT / args.spec),
        )
        chunk_idx += 1
        if args.dump_records:
            with open(args.dump_records, "a", encoding="utf-8") as fh:
                for rec in json.loads(raw):
                    fh.write(json.dumps(rec, sort_keys=True, ensure_ascii=False) + "\n")
        steps = [s for s in json.loads(raw) if isinstance(s, dict) and "state" in s]
        by_game: dict = {}
        for s in steps:
            by_game.setdefault(s.get("game_id"), []).append(s)
        for gid, recs in by_game.items():
            last = recs[-1]
            fs = last.get("final_scores") or last.get("scores")
            if isinstance(fs, (list, tuple)) and len(fs) == 2:
                scores.append([float(fs[0]), float(fs[1])])
        games += len(by_game)
        moves += len(steps)
        el = time.time() - t_wall
        print(f"  {games}/{args.games} Partien | {el:.0f} s | {el / max(1, games):.2f} s je Partie",
              flush=True)
    wall = time.time() - t_wall
    cpu = time.process_time() - t_cpu
    prof = json.loads(mr.selfplay_profile_json())
    total = float(prof.get("total_selfplay_ns") or 0)
    out = {
        "auftrag": "PREREG_entity_search_generations.md par.10.12/par.10.15, Self-Play-Kostenprofil",
        "label": args.label,
        "modell": args.model,
        "spec": args.spec,
        "sims": args.sims,
        "native": args.native,
        "seed_basis": args.seed,
        "chunk": args.chunk,
        "env": env,
        "engine_config_auszug": {k: engine_config.get(k) for k in
                                 ("contract_hash", "single_pass_other_val", "r5_net_solver",
                                  "tie_mirror_p", "label_rng_split", "excursion_reshuffle")},
        "partien": games,
        "records": moves,
        "punkte": ({"n_partien": len(scores),
                    "mittel_je_seite": sum(a + b for a, b in scores) / (2 * len(scores)),
                    "mittel_abs_margin": sum(abs(a - b) for a, b in scores) / len(scores)}
                   if scores else None),
        "s_je_partie_wanduhr": wall / max(1, games),
        "s_je_partie_threadzeit": total / 1e9 / max(1, games),
        "netz_aufrufe_je_partie": (prof.get("net_inference_calls") or 0) / max(1, games),
        "profil_roh": prof,
        "tiling_dup_stats": (json.loads(mr.tiling_dup_stats_json())
                             if hasattr(mr, "tiling_dup_stats_json") else None),
        "tiling_leaf_totals": (json.loads(mr.tiling_leaf_totals_json())
                               if hasattr(mr, "tiling_leaf_totals_json") else None),
        "posten": breakdown(prof),
        # Je Netz (profiling.rs NetCallStats, summiert ueber alle Chunks je Pfad).
        "je_netz": per_net_summary(prof.get("per_net") or [], games, 1),
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(cpu, 1), "threads": args.threads,
                     "s_je_partie": round(wall / max(1, games), 3)},
    }
    path = ROOT / args.out_dir / f"selfplay_cost_profile_{args.label}.json"
    path.write_text(json.dumps(out, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"Fertig: {games} Partien, {wall:.0f} s, {wall / max(1, games):.2f} s je Partie -> {path}", flush=True)
    for side in ("p0", "p1"):
        tl = (out["tiling_leaf_totals"] or {}).get(side)
        if not tl or not tl["games_configured"]:
            continue
        rs = [tl[f"r{i}"] for i in range(1, 5)]
        tot = {k: sum(r[k] for r in rs) for k in ("enum_us", "eval_us", "nodes", "completions", "arrivals", "sims")}
        print(f"  ST {side} (Runde 1-4, {tl['games_configured']} Partien): enum {tot['enum_us'] / 1e3:.0f} ms, "
              f"eval {tot['eval_us'] / 1e3:.0f} ms, nodes {tot['nodes']}, completions {tot['completions']}, "
              f"arrivals {tot['arrivals']}, sims {tot['sims']}", flush=True)
    for k, v in out["je_netz"].items():
        print(f"  {k}: {v['aufrufe_je_partie']:.0f} Aufrufe/Partie, {v['us_je_aufruf']:.0f} us/Aufruf, "
              f"{v['zeilen_je_aufruf']:.2f} Zeilen/Aufruf, {v['netzzeit_s_je_partie']:.2f} s Netz/Partie",
              flush=True)
    for k, v in out["posten"].items():
        if v["anteil"] is not None:
            print(f"  {k:70s} {100 * v['anteil']:6.2f} %  {v['ns'] / 1e9 / max(1, games):7.3f} s/Partie",
                  flush=True)


if __name__ == "__main__":
    os.chdir(ROOT)
    main()
