# -*- coding: utf-8 -*-
"""tools/probes/value_tower_move_outcome.py -- K8b Ausgang an den Zugabweichungen zweier Wert-Tuerme.

Vorregistriert: `evaluations/PREREG_entity_value_metric_validation.md` par.6 (K8b, Festlegung
2026-12-13). Eingang ist ein K8a-Artefakt (`tools/probes/value_tower_move_divergence.py`). Auf den
Stellungen, an denen Turm A und Turm B verschieden ziehen (`decision.ab.differ`), wird jeder der
beiden Zuege gesetzt und die Partie von einem FESTEN DRITTEN SPIELER fuer beide Seiten zu Ende
gespielt, je Stellung und Arm mit denselben `--reps` Partie-Seeds (gemeinsame Zufallszahlen).

Kennzahl je Stellung: d = Mittel(Margin | Zug A) - Mittel(Margin | Zug B) ueber die Seeds, Margin
aus Sicht des Spielers, der den ersten Zug macht, auf den GEKLEMMTEN `scores` (entscheidend);
`scores_unclamped` wird mitgerechnet. Berichtet: Mittel von d mit SE, Block = Stellung, je Runde
und gesamt (Grundmenge Stellungen mit verschiedenem Zug, Einheit Punkte je Partie).

Kontrolle (Rauschboden): dieselbe Rechnung "Zug a minus Zug a2" auf den Stellungen, an denen A mit
Such-Seed 1 und A mit Such-Seed 2 verschieden ziehen (`decision.aa.differ`), hoechstens
`--control-max` Stellungen (deterministisch die ersten nach `pos`). Erwartung 0.

ENGINE-EINSTIEG: `mosaic_rust.net_playouts_from_state_json` (engine/src/lib.rs, Rumpf
`self_play::run_net_playouts_from_state`): Zustand exakt (der K8a-Zustand wird hier wie in K8a mit
`state_json_to_exact_json(state, recon_seed)` determinisiert), erster Zug aus der Zugliste der
Stellung gesucht (nicht legal -> Fehler), danach dieselbe Arena-Schleife wie
`run_net_vs_net_arena` mit dem dritten Spieler auf beiden Brettern. Die Partie haengt nur am Seed.

Standard-Kennzahlen (CLAUDE.md) je Arm, aus Sicht des Ziehenden: Reihenauslastung (volle Reihen,
mittlere Fuellung), Spaltenauslastung (volle Spalten, maximale Hoehe, Teilspalten >= 3 / >= 4),
Strafleiste (`total_floor`), Plattenpunkte je Kriterium (aus dem Partie-Log ueber
`plate_points_from_arena.evaluate`, das Log selbst wird nicht gespeichert), eigene Punkte, Margin.
Die Geometrie ist der Endstand der GANZEN Partie, nicht nur der Fortsetzung.

Aufruf (Beispiel W1 Seed 1; Lauf nur auf Wort des Nutzers):
  python -u tools/probes/value_tower_move_outcome.py \
      --k8a evaluations/artifacts/value_move_divergence_w1_s1.json \
      --model models/alphazero_g2-b87s1_leafeu.onnx --spec models/g2-b90s1.spec.json \
      --out evaluations/artifacts/value_move_outcome_w1_s1.json --procs 7 --nebenlast "..."
"""
from __future__ import annotations

import argparse
import json
import math
import multiprocessing as mp
import os
import sys
import time
from collections import defaultdict
from datetime import datetime
from pathlib import Path

_ROOT = Path(__file__).resolve().parent.parent.parent
for _p in (_ROOT, _ROOT / "tools", _ROOT / "tools" / "probes"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

from value_tower_move_divergence import block_mean, derive_seed  # noqa: E402

PREREG = "PREREG_entity_value_metric_validation.md par.6 (K8b Ausgang an den Abweichungen)"
ROUNDS = (1, 2, 3, 4, 5)
REPS_DEFAULT = 4
SIMS_DEFAULT = 400
C_PUCT_DEFAULT = 1.5
SEED_DEFAULT = 20261213
CONTROL_MAX_DEFAULT = 100
# Arme je Vergleich: (Name, erster Zug, zweiter Zug) ueber die Felder von `decision`.
COMPARISONS = {"ab": ("a", "b"), "aa": ("a", "a2")}


# ---------------------------------------------------------------------------
# Reine Bausteine (ohne Engine, Tests in tools/tests/test_value_tower_move_outcome.py)
# ---------------------------------------------------------------------------

def select_positions(rows: list[dict], comparison: str, limit: int | None = None) -> list[dict]:
    """Stellungen eines K8a-Artefakts, an denen die beiden Zuege des Vergleichs verschieden sind,
    nach `pos` sortiert, hoechstens `limit` (None = alle)."""
    picked = sorted((r for r in rows if r["decision"][comparison]["differ"]), key=lambda r: r["pos"])
    return picked if limit is None else picked[:limit]


def playout_seeds(base: int, pos_key: str, reps: int) -> list[int]:
    """Die gemeinsamen Partie-Seeds einer Stellung (fuer beide Arme dieselben)."""
    return [derive_seed(base, pos_key, f"playout{i}") for i in range(reps)]


def margin(playout: dict, mover: int, key: str = "scores") -> float:
    s = playout[key]
    return float(s[mover] - s[1 - mover])


def column_stats(col_fill: list[int]) -> dict:
    return {"volle_spalten": sum(1 for c in col_fill if c >= 6), "max_hoehe": max(col_fill) if col_fill else 0,
            "spalten_ge3": sum(1 for c in col_fill if c >= 3), "spalten_ge4": sum(1 for c in col_fill if c >= 4)}


def row_stats(row_fill: list[int]) -> dict:
    return {"volle_reihen": sum(1 for r in row_fill if r >= 6),
            "mittlere_reihenfuellung": sum(row_fill) / len(row_fill) if row_fill else 0.0}


def compact_playout(sp: dict, mover: int, plates: dict | None) -> dict:
    """Das, was je Ausspiel gespeichert wird (ohne Log): beide Margins, eigene Punkte, Sieg,
    Geometrie und Strafleiste des Ziehenden, Plattenpunkte je Kriterium (falls aus dem Log)."""
    if "error" in sp:
        return {"error": sp["error"]}
    geo = (sp.get("score_geo") or [{}, {}])[mover]
    floor = sp.get("total_floor")
    out = {
        "completed": bool(sp.get("completed")),
        "margin": margin(sp, mover, "scores"),
        "margin_unclamped": margin(sp, mover, "scores_unclamped"),
        "punkte": float(sp["scores"][mover]),
        "sieg": 1 if sp.get("winner") == mover else 0,
        "boden": floor[mover] if isinstance(floor, list) else floor,
        "steps": sp.get("steps"),
    }
    if geo.get("row_fill") is not None:
        out.update(row_stats(geo["row_fill"]))
    if geo.get("col_fill") is not None:
        out.update(column_stats(geo["col_fill"]))
    if plates is not None:
        out["platten"] = plates.get("platten")
        out["je_kriterium"] = plates.get("je_kriterium") or {}
    return out


def position_row(pos: dict, comparison: str, first: list[dict], second: list[dict]) -> dict:
    """Eine Stellung -> d (geklemmt und ungeklemmt) aus zwei gepaarten Ausspiel-Listen."""
    ok = [(x, y) for x, y in zip(first, second)
          if "error" not in x and "error" not in y and x["completed"] and y["completed"]]
    n = len(ok)
    d = sum(x["margin"] - y["margin"] for x, y in ok) / n if n else None
    du = sum(x["margin_unclamped"] - y["margin_unclamped"] for x, y in ok) / n if n else None
    return {"pos": pos["pos"], "round": pos["round"], "node_kind": pos.get("node_kind"),
            "game_id": pos.get("game_id"), "vergleich": comparison, "n_paare": n,
            "n_fehler_oder_abbruch": len(first) - n, "d": d, "d_unclamped": du,
            "arm1": first, "arm2": second}


def _mean(xs: list[float]) -> float | None:
    xs = [x for x in xs if x is not None]
    return sum(xs) / len(xs) if xs else None


def arm_metrics(playouts: list[dict]) -> dict:
    """Die sechs Standard-Kennzahlen eines Arms (Grundmenge vollendete Ausspiele, Sicht des
    Ziehenden, Einheit je Partie)."""
    ok = [p for p in playouts if "error" not in p and p["completed"]]
    keys = ("punkte", "margin", "margin_unclamped", "sieg", "boden", "volle_reihen", "mittlere_reihenfuellung",
            "volle_spalten", "max_hoehe", "spalten_ge3", "spalten_ge4", "platten")
    out = {"n_ausspiele": len(ok)}
    for k in keys:
        out[k] = _mean([p.get(k) for p in ok])
    crit = defaultdict(list)
    for p in ok:
        for name, v in (p.get("je_kriterium") or {}).items():
            crit[name].append(v)
    out["je_kriterium"] = {k: sum(v) / len(v) for k, v in sorted(crit.items())}
    return out


def summarize(rows: list[dict]) -> dict:
    """Kennzahl je Runde und gesamt; Block = Stellung (jede Stellung ihr eigener Block)."""
    out = {}
    groups = {f"R{r}": [x for x in rows if x["round"] == r] for r in ROUNDS}
    groups["gesamt"] = rows
    for key, rs in groups.items():
        blocks = [str(x["pos"]) for x in rs]
        d = block_mean([x["d"] for x in rs], blocks)
        du = block_mean([x["d_unclamped"] for x in rs], blocks)
        z = d["mittel"] / d["se"] if d["mittel"] is not None and d["se"] else None
        out[key] = {"n_stellungen": len(rs), "d": d, "z": z, "d_unclamped": du,
                    "arm1": arm_metrics([p for x in rs for p in x["arm1"]]),
                    "arm2": arm_metrics([p for x in rs for p in x["arm2"]])}
    return out


# ---------------------------------------------------------------------------
# Arbeitsprozesse
# ---------------------------------------------------------------------------

def _init_worker(env: dict) -> None:
    os.environ.update(env)


def _plates(sp: dict, mover: int) -> dict | None:
    if not sp.get("log"):
        return None
    from plate_points_from_arena import evaluate
    return evaluate(sp, seite=mover)


def _task(task: dict) -> dict:
    """Eine Stellung: beide Arme mit denselben Seeds ausspielen."""
    import mosaic_rust as mr  # erst hier: Umgebung steht schon (Initialisierer)
    t0 = time.process_time()
    pos = task["pos"]
    exact = mr.state_json_to_exact_json(pos["state_json"], pos["recon_seed"])
    arms = []
    for label in task["labels"]:
        # Ein Engine-Fehler (auch eine Panik, `PanicException` ist BaseException) wird je Arm als
        # Fehler gezaehlt (`n_fehler_oder_abbruch`), statt den Arbeitsprozess und damit den Pool
        # anzuhalten (Rauchtest 2026-12-13).
        try:
            js = mr.net_playouts_from_state_json(
                exact, json.dumps(pos["decision"][label]), task["model"], task["sims"], task["c_puct"],
                task["seeds"], task["spec"], task["engine_threads"], True)
        except BaseException as e:  # noqa: BLE001
            print(f"[fehler] pos {pos['pos']} Arm {label}: {str(e)[:200]}", flush=True)
            arms.append([{"error": str(e)[:500]} for _ in task["seeds"]])
            continue
        res = json.loads(js)
        mover = int(res["mover"])
        arms.append([compact_playout(sp, mover, _plates(sp, mover)) for sp in res["playouts"]])
    row = position_row(pos, task["comparison"], arms[0], arms[1])
    return {"row": row, "cpu_s": time.process_time() - t0}


def run_pool(tasks: list[dict], env: dict, procs: int, label: str, t_start: float) -> tuple[list[dict], float]:
    rows, cpu, done = [], 0.0, 0
    ctx = mp.get_context("spawn")
    with ctx.Pool(processes=procs, initializer=_init_worker, initargs=(env,)) as pool:
        for r in pool.imap_unordered(_task, tasks):
            rows.append(r["row"])
            cpu += r["cpu_s"]
            done += 1
            print(f"[{label}] {done}/{len(tasks)} Stellungen, {time.time() - t_start:.0f} s seit Start", flush=True)
    rows.sort(key=lambda x: x["pos"])
    return rows, cpu


# ---------------------------------------------------------------------------
# Hauptprogramm
# ---------------------------------------------------------------------------

def _rel(p) -> str:
    try:
        return Path(p).resolve().relative_to(_ROOT).as_posix()
    except ValueError:
        return Path(p).name


def attach_states(positions: list[dict], data_dir: Path) -> None:
    import corpus_io
    by_file = defaultdict(list)
    for s in positions:
        by_file[s["file"]].append(s)
    for fn, items in by_file.items():
        recs = corpus_io.load_records(data_dir / fn)
        for s in items:
            s["state_json"] = json.dumps(recs[s["idx"]]["state"])


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--k8a", required=True, help="K8a-Artefakt (value_move_divergence_*.json)")
    ap.add_argument("--model", required=True, help="ONNX des festen dritten Spielers")
    ap.add_argument("--spec", required=True, help="Spec des festen dritten Spielers")
    ap.add_argument("--out", required=True)
    ap.add_argument("--sims", type=int, default=SIMS_DEFAULT)
    ap.add_argument("--c-puct", type=float, default=C_PUCT_DEFAULT)
    ap.add_argument("--reps", type=int, default=REPS_DEFAULT, help="Ausspiele je Stellung und Arm")
    ap.add_argument("--seed", type=int, default=SEED_DEFAULT, help="Basis der Partie-Seeds")
    ap.add_argument("--control-max", type=int, default=CONTROL_MAX_DEFAULT,
                    help="hoechstens so viele Kontroll-Stellungen (a gegen a2); 0 = keine Kontrolle")
    ap.add_argument("--limit", type=int, default=None, help="nur die ersten N Stellungen je Vergleich (Rauchtest)")
    ap.add_argument("--procs", type=int, default=max(1, (os.cpu_count() or 2) // 2))
    ap.add_argument("--engine-threads", type=int, default=1, help="Threads je Engine-Aufruf (1 = sequenziell)")
    ap.add_argument("--native", type=int, default=1, help="MOSAIC_ENTITY_NATIVE in den Arbeitsprozessen")
    ap.add_argument("--data-dir", default=str(_ROOT / "data"))
    ap.add_argument("--nebenlast", default="", help="Beschreibung der Nebenlast (leer = exklusiv)")
    args = ap.parse_args(argv)

    t_start = time.time()
    cpu_main0 = time.process_time()
    k8a = json.loads(Path(args.k8a).read_text(encoding="utf-8"))
    rows_k8a = k8a["stellungen"]
    plan = [("ab", select_positions(rows_k8a, "ab", args.limit))]
    if args.control_max > 0:
        lim = args.control_max if args.limit is None else min(args.control_max, args.limit)
        plan.append(("aa", select_positions(rows_k8a, "aa", lim)))
    for comp, ps in plan:
        print(f"[plan] {comp}: {len(ps)} Stellungen x 2 Arme x {args.reps} Ausspiele", flush=True)
    attach_states([p for _, ps in plan for p in ps], Path(args.data_dir))
    print(f"[plan] Zustaende gelesen, {time.time() - t_start:.0f} s", flush=True)

    env = {"MOSAIC_ENTITY_NATIVE": "1"} if args.native else {}
    results, cpu_pool = {}, 0.0
    for comp, ps in plan:
        tasks = [{"pos": p, "comparison": comp, "labels": COMPARISONS[comp], "model": str(args.model),
                  "spec": str(args.spec), "sims": args.sims, "c_puct": args.c_puct,
                  "engine_threads": args.engine_threads,
                  "seeds": playout_seeds(args.seed, f"{p['file']}:{p['idx']}", args.reps)} for p in ps]
        rows, cpu = run_pool(tasks, env, args.procs, comp, t_start)
        cpu_pool += cpu
        results[comp] = {"zeilen": rows, "kennzahlen": summarize(rows)}

    wall = time.time() - t_start
    n_playouts = sum(2 * args.reps * len(ps) for _, ps in plan)
    result = {
        "prereg": PREREG,
        "werkzeug": "tools/probes/value_tower_move_outcome.py",
        "gestartet": datetime.fromtimestamp(t_start).isoformat(timespec="seconds"),
        "konfiguration": {"k8a": _rel(args.k8a), "k8a_konfiguration": k8a.get("konfiguration"),
                          "model": _rel(args.model), "spec": _rel(args.spec),
                          "spec_inhalt": json.loads(Path(args.spec).read_text(encoding="utf-8")),
                          "sims": args.sims, "c_puct": args.c_puct, "reps": args.reps, "seed": args.seed,
                          "control_max": args.control_max, "limit": args.limit, "native": args.native},
        "kennzahl_definition": {
            "d": "je Stellung Mittel ueber die gemeinsamen Seeds von Margin(Zug 1) - Margin(Zug 2), "
                 "Margin = scores[mover] - scores[1-mover] (geklemmt, entscheidend), mover = Spieler des ersten Zugs; "
                 "Grundmenge Stellungen mit verschiedenem Zug, Einheit Punkte je Partie, SE mit Stellung als Block",
            "ab": "Zug 1 = Turm A (decision.a), Zug 2 = Turm B (decision.b)",
            "aa": "Kontrolle: Zug 1 = A Such-Seed 1 (decision.a), Zug 2 = A Such-Seed 2 (decision.a2); Erwartung 0",
        },
        "ergebnisse": {k: v["kennzahlen"] for k, v in results.items()},
        "nebenlast": args.nebenlast or "keine angegeben",
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(cpu_pool + time.process_time() - cpu_main0, 1),
                     "threads": args.procs * args.engine_threads, "procs": args.procs,
                     "engine_threads": args.engine_threads, "n_ausspiele": n_playouts,
                     "s_je_ausspiel": round(wall / n_playouts, 3) if n_playouts else None,
                     "gebremst": bool(args.nebenlast)},
        "stellungen": {k: v["zeilen"] for k, v in results.items()},
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    tmp = out.with_suffix(out.suffix + ".tmp")
    tmp.write_text(json.dumps(result, indent=1, ensure_ascii=False), encoding="utf-8")
    tmp.replace(out)
    for comp in results:
        g = results[comp]["kennzahlen"]["gesamt"]
        print(f"[{comp}] n={g['n_stellungen']} d={g['d']['mittel']} SE={g['d']['se']} z={g['z']}", flush=True)
    print(f"[fertig] {out} ({wall:.0f} s)", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
