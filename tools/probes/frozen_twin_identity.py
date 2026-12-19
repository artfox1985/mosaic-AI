"""Sind zwei eingefrorene Artefakte desselben Netzes Zug fuer Zug GLEICH? (PREREG_entity_net_tiling.md par.4i-h-11)

Anlass (Nutzer 2026-12-19): *"Mach dann die tiefe Ueberpruefung von Oktober Tessa gegen prewega Tessa"*, *"nicht
gegen sondern ob sie gleich sind"*. `v35-b16` (Oktober-Wheel) und `v35-b16_prewega` (Wheel ea9c7466, Stand direkt vor
Weg A) tragen dasselbe Modell und dieselbe Spec; die Golden-Probe (10 Drafting-Zustaende) spielt auf beiden gleich. Diese
Sonde prueft volle Partien: der Referee-Zustand (installiertes Wheel) treibt die Partie, JEDE Entscheidung beider Sitze
(Drafting, Tiling, Startsetzung) wird BEIDEN Artefakt-Workern mit demselben Zustand und Seed vorgelegt, die Antworten
werden verglichen (Aktion bzw. Schritt bzw. Platzierung exakt, beim Drafting zusaetzlich der Wert). Gespielt wird die
Antwort des ersten Artefakts; eine Abweichung wird mit Schritt, Phase, Runde und Art gemeldet, die Partie laeuft weiter.

Grundmenge: Entscheidungen in den gespielten Partien; Einheit: Anfragen; n steht im Artefakt.
"""
from __future__ import annotations

import argparse
import json
import multiprocessing as mp
import sys
import time
from pathlib import Path

_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT / "tools"))


def _workers(dirs: list[str], sims: int, c_puct: float):
    from frozen_referee_match import WorkerProc, load_manifest, worker_script_for
    out = []
    for d in dirs:
        p = Path(d).resolve()
        py = p / "venv" / "Scripts" / "python.exe"
        out.append(WorkerProc(py, worker_script_for(load_manifest(p), p), p, sims, c_puct))
    return out


def _play(job: dict) -> list[dict]:
    import mosaic_rust as mr
    w_ref, w_cmp = _workers(job["dirs"], job["sims"], job["c_puct"])
    model = str(Path(job["dirs"][0]) / "model.onnx")
    results = []
    try:
        for seed, first_player in job["games"]:
            rg = mr.RefereeGame(("T0", "T1"), first_player, seed, None)
            counts = {"drafting": 0, "tiling": 0, "start_placement": 0}
            diffs = []
            while True:
                status = rg.advance_to_decision(model, model, [0, 1], None, None, job["sims"])
                if status == "game_over":
                    rg.finalize_scoring()
                    break
                if status == "stuck":
                    raise RuntimeError(f"stuck seed={seed} steps={rg.steps()}")
                st = rg.state_json()
                ctx = {"seed": seed, "step": rg.steps(), "phase": rg.phase(),
                       "round": json.loads(st).get("round_number")}
                if status == "tiling":
                    a, b = w_ref.ask_tiling(st), w_cmp.ask_tiling(st)
                    counts["tiling"] += 1
                    if a != b:
                        diffs.append(dict(ctx, kind="tiling", ref=a, cmp=b))
                    rg.tiling_apply_external(json.dumps(a))
                elif status == "start_placement":
                    pi = rg.pending_start_placement_player()
                    a = w_ref.ask_start_placement(st, pi, rg.game_seed())
                    b = w_cmp.ask_start_placement(st, pi, rg.game_seed())
                    counts["start_placement"] += 1
                    if a != b:
                        diffs.append(dict(ctx, kind="start_placement", ref=a, cmp=b))
                    rg.start_placement_apply_external(json.dumps(a))
                else:
                    s = rg.pending_search_seed()
                    (a, va), (b, vb) = w_ref.ask(st, s), w_cmp.ask(st, s)
                    counts["drafting"] += 1
                    if a != b:
                        diffs.append(dict(ctx, kind="drafting", ref=a, cmp=b))
                    elif va != vb:
                        diffs.append(dict(ctx, kind="drafting_value_only", ref=va, cmp=vb))
                    rg.drafting_apply_external(json.dumps(a))
            rec = {"seed": seed, "first_player": first_player, "scores": list(rg.scores()),
                   "steps": rg.steps(), "decisions": counts, "diffs": diffs}
            results.append(rec)
            print(f"[twin] seed={seed} fp={first_player} Entscheidungen {sum(counts.values())} "
                  f"Abweichungen {len(diffs)}", flush=True)
    finally:
        w_ref.close()
        w_cmp.close()
    return results


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--ref", default="models/frozen_champions/v35-b16")
    ap.add_argument("--cmp", default="models/frozen_champions/v35-b16_prewega")
    ap.add_argument("--seed-from", type=int, required=True)
    ap.add_argument("--n-seeds", type=int, default=12, help="je Seed beide Startspieler")
    ap.add_argument("--sims", type=int, default=400)
    ap.add_argument("--c-puct", type=float, default=1.5)
    ap.add_argument("--procs", type=int, default=3)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    games = [(s, fp) for s in range(a.seed_from, a.seed_from + a.n_seeds) for fp in (0, 1)]
    chunks = [games[k::a.procs] for k in range(a.procs)]
    jobs = [{"dirs": [a.ref, a.cmp], "sims": a.sims, "c_puct": a.c_puct, "games": c} for c in chunks if c]
    t0 = time.monotonic()
    print(f"[twin] {len(games)} Partien auf {len(jobs)} Prozessen: {a.ref} gegen {a.cmp}", flush=True)
    with mp.Pool(len(jobs)) as pool:
        parts = pool.map(_play, jobs)
    recs = sorted((r for p in parts for r in p), key=lambda r: (r["seed"], r["first_player"]))
    totals = {k: sum(r["decisions"][k] for r in recs) for k in ("drafting", "tiling", "start_placement")}
    n_diff = sum(len(r["diffs"]) for r in recs)
    wall = time.monotonic() - t0
    out = {"frage": "Entscheiden die beiden Artefakte jede Anfrage gleich?", "ref": a.ref, "cmp": a.cmp,
           "sims": a.sims, "c_puct": a.c_puct, "n_games": len(recs), "decisions": totals,
           "diffs_total": n_diff, "verdict": "GLEICH" if n_diff == 0 else "VERSCHIEDEN", "games": recs,
           "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": None, "threads": len(jobs),
                        "s_je_partie": round(wall / max(1, len(recs)), 1)}}
    Path(a.out).write_text(json.dumps(out, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"[twin] {out['verdict']}: {n_diff} Abweichungen in {sum(totals.values())} Entscheidungen {totals}; "
          f"{wall:.0f} s", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
