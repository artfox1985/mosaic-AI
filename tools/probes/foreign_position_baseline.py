# -*- coding: utf-8 -*-
"""Sonde Basislinie Fremdheitsaufschlag des Erzeugers g3-b31 (PREREG_foreign_position_baseline.md par.3-par.5).

Frage: wie viel schlechter bewertet und spielt g3-b31 Stellungen fremder Spieler und Stellungen nach groben Fehlern
als eigene, gemessen an einer Referenzsuche?

Stufen (je `--per-stage` Drafting-Stellungen mit >= 2 legalen Aktionen, Dateien mit festem Seed gemischt, je
Partie hoechstens `--per-game`):
  F0  g3-b31 selbst, nur Records VOR der Weg-C-Stelle (`deviation.rel == -1`; Partien ohne Abweichung ganz)
  F1  g2-b90, F2 g1-b58, beide exakt
  F3  Tessa v35-b16, ueber die Bruecke `state_json_to_exact_json` (eine Determinisierung je Stellung)
  F0B dieselben Stellungen wie F0 (nur Vollknoten), ueber die Bruecke (Brueckenfehler = F0B - F0V)
  F0V Auswertungsstufe: die Vollknoten-Stellungen von F0 (keine eigene Suche), Bezug fuer F3 und F0B
Bruecke (PREREG_foreign_position_baseline.md par.5 Nr. 1, Nutzer-Entscheid 2026-12-23 "Felder nachtragen"): die
Bruecke verliert die Knoten-Schalter und angefangene Teilzuege. Die Schalter werden nachgetragen
(`BRIDGE_SWITCHES`, in g3-b31 Konstante); Teilknoten (Aktionstypen `SUB_NODE_TYPES`) sind aus dem Trainingszustand
nicht rekonstruierbar und fallen in den Brueckenstufen heraus. Gemessen ohne Suche an 400 F0-Stellungen: mit
nachgetragenen Schaltern gleiche Aktionsmenge an 277/277 Vollknoten, mittlere Prior-KL exakt gegen Bruecke 0,003
nats (ohne: 257/277, 0,91); an Teilknoten 0/123.
  P1, P3  aus F0, danach 1 bzw. 3 gleichverteilte legale Zuege (beide Seiten, ueber
      `apply_action_states_json_batch`); endet das Drafting vorher, wird die Stellung verworfen und gezaehlt
Referenz: Arena-Suche von g3-b31 mit `--ref-factor`-fachen Spec-Budgets, eine je Stellung.
Je Netz (g3-b31; g2-b90 beschreibend) und Stellung:
  value_brier  (Netz-Siegwahrscheinlichkeit aus dem Einzelblick - Ref-Siegwahrscheinlichkeit)^2
  policy_kl    KL(Ref-Besuchsverteilung || Netz-Prior), nats
  move_agree   1, wenn die Rezept-Suche des Netzes denselben Zug waehlt wie die Referenz, sonst 0
Aufschlag Stufe X = Fehler(X) - Fehler(eigene F0: g3-b31 F0, g2-b90 F1); D_gen = Fehler(g2-b90 auf F0) -
Fehler(g3-b31 auf F0). CI: Datei-Bootstrap (Datei der Herkunft), 1.000 Ziehungen; Differenzen zwischen Stufen sind
UNGEPAART (verschiedene Stellungen) und werden aus getrennten Bootstraps gebildet (CI-Grenzen beider Mittel).
Die Sonde schreibt nur die Zahlen, kein Verdikt; die Leseregel par.6 (bestaetigt 2026-12-23) wird beim Registrieren
ausgewertet.
"""
from __future__ import annotations

import argparse
import glob
import json
import os
import sys
import time

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import position_probe_common as pc  # noqa: E402

sys.path.insert(0, pc.ROOT)
import corpus_io  # noqa: E402

STAGE_SOURCES = {
    "F0": ("selfplay_g3-b31s1-policy_*.pkl", "exact"),
    "F1": ("selfplay_g2-b90s1-*.pkl", "exact"),
    "F2": ("selfplay_g1-b58-g3-*.pkl", "exact"),
    "F3": ("selfplay_v35-b16-policy-s400-k12_*.pkl", "bridge"),
}
WALK_STAGES = {"P1": 1, "P3": 3}
SUB_NODE_TYPES = frozenset({"choose_moon_top", "choose_dome_rotation", "choose_return_first"})
BRIDGE_SWITCHES = {"extended_action_nodes_exact": [True, True], "stack_stop_node_exact": [True, True]}
METRICS = ("value_brier", "policy_kl", "move_agree")
SELECT_SEED = 20261228
WALK_SEED = 20261229
BRIDGE_SEED_BASE = 20261230_000000
REF_SEED_BASE = 20261231_000000
ARM_SEED_BASE = 20270101_000000
GLANCE_SEED_BASE = 20270102_000000


# ---------------------------------------------------------------- Auswahl

def is_sub_node(rec: dict) -> bool:
    """Angefangener Teilzug (Mond-Reihenfolge, Kuppel-Rotation, Rueckgabe-Reihenfolge), an den Aktionstypen."""
    return bool({a.get("type") for a in rec.get("valid_actions") or []} & SUB_NODE_TYPES)


def is_candidate(rec: dict, stage: str, need_exact: bool) -> bool:
    if not pc.is_drafting_decision(rec) or len(rec.get("valid_actions") or []) < 2:
        return False
    if need_exact and "state_exact_fields" not in rec:
        return False
    if not need_exact and is_sub_node(rec):
        return False
    if stage == "F0":
        dev = rec.get("deviation")
        if dev is not None and int(dev.get("rel", 0)) != -1:
            return False
    return True


def select_stage(files: list[str], stage: str, mode: str, n: int, per_game: int, seed: int) -> tuple[list, dict]:
    rng = np.random.default_rng(seed)
    order = rng.permutation(len(files))
    out: list[dict] = []
    stats = {"files_read": 0, "candidates": 0}
    for fi in order:
        if len(out) >= n:
            break
        recs = corpus_io.load_records(files[fi])
        stats["files_read"] += 1
        by_game: dict[str, list[dict]] = {}
        for r in recs:
            if is_candidate(r, stage, mode == "exact"):
                by_game.setdefault(r["game_id"], []).append(r)
        for gid in sorted(by_game):
            if len(out) >= n:
                break
            cands = by_game[gid]
            stats["candidates"] += len(cands)
            for j in rng.permutation(len(cands))[:per_game]:
                r = cands[int(j)]
                out.append({"stage": stage, "file": os.path.basename(files[fi]), "game_id": gid,
                            "round": int(r["state"]["round"]), "sub_node": is_sub_node(r),
                            "state_json": pc.union_state_json(r) if mode == "exact" else None,
                            "raw_state": json.dumps(r["state"]) if mode == "bridge" or stage == "F0" else None})
                if len(out) >= n:
                    break
        print(f"[select {stage}] Dateien {stats['files_read']}, Stellungen {len(out)}/{n}", flush=True)
    return out, stats


def bridge(mr, positions: list[dict], seed_base: int) -> int:
    """Setzt `state_json` ueber die Bruecke und traegt die Knoten-Schalter nach; gibt die Zahl der Fehler zurueck
    (Stellung ohne Zustand)."""
    errors = 0
    for i, p in enumerate(positions):
        try:
            st = json.loads(mr.state_json_to_exact_json(p["raw_state"], seed_base + i))
            st.update(BRIDGE_SWITCHES)
            p["state_json"] = json.dumps(st)
        except ValueError as e:
            p["state_json"], p["bridge_error"] = None, str(e)
            errors += 1
    return errors


def random_walk(mr, positions: list[dict], steps: int, model: str, glance_spec: str, threads: int,
                chunk: int, rng: np.random.Generator, t_all: float) -> tuple[list[dict], dict]:
    """Je Schritt eine gleichverteilte legale Aktion (Aktionsliste aus dem Einzelblick)."""
    cur = [dict(p, state_json=p["state_json"]) for p in positions]
    stats = {"start": len(cur), "dropped_not_drafting": 0, "dropped_error": 0}
    for step in range(steps):
        reps = pc.run_glance(mr, [p["state_json"] for p in cur], model, glance_spec,
                             [GLANCE_SEED_BASE + 5_000_000 * (step + 1) + i for i in range(len(cur))],
                             threads, chunk, f"Zufallsgang Schritt {step + 1}/{steps}", t_all)
        keep, acts = [], []
        for p, rep in zip(cur, reps):
            kids = pc.glance_actions(rep)
            if kids is None:
                stats["dropped_error"] += 1
                continue
            keep.append(p)
            acts.append(kids[int(rng.integers(0, len(kids)))]["action"])
        applied = pc.apply_actions(mr, [p["state_json"] for p in keep], acts, threads)
        cur = []
        for p, res in zip(keep, applied):
            if "error" in res:
                stats["dropped_error"] += 1
            elif res["phase"] != "Drafting":
                stats["dropped_not_drafting"] += 1
            else:
                cur.append(dict(p, state_json=json.dumps(res["state"])))
    # Ziel: wieder ein Entscheid mit >= 2 Aktionen; Stellungen mit genau einer bleiben, werden aber gezaehlt
    stats["end"] = len(cur)
    return cur, stats


# ---------------------------------------------------------------- Auswertung

def stage_metrics(positions: list[dict], ref: list[dict], glance: list[dict], arm: list[dict]) -> list[dict]:
    rows = []
    for p, rr, gr, ar in zip(positions, ref, glance, arm):
        row = {"file": p["file"], "stage": p["stage"], "sub_node": bool(p.get("sub_node"))}
        ok = all("error" not in r for r in (rr, gr, ar)) and rr.get("root_win_p") is not None \
            and pc.glance_actions(gr) is not None
        if not ok:
            row.update({m: float("nan") for m in METRICS})
            row["error"] = rr.get("error") or gr.get("error") or ar.get("error") or "ein_zug_ohne_wert"
        else:
            # beide aus Sicht von current_player desselben Zustands
            row["value_brier"] = (float(gr["win_p"]) - float(rr["root_win_p"])) ** 2
            row["policy_kl"] = pc.kl(pc.visit_dist(rr["children"]), pc.glance_prior_dist(gr))
            row["move_agree"] = 1.0 if pc.action_key(ar["chosen"]) == pc.action_key(rr["chosen"]) else 0.0
        rows.append(row)
    return rows


def summarize(rows_by_net_stage: dict) -> dict:
    out: dict = {}
    for net, stages in rows_by_net_stage.items():
        out[net] = {}
        for stage, rows in stages.items():
            files = [r["file"] for r in rows]
            out[net][stage] = {m: pc.bootstrap_mean([r[m] for r in rows], files) for m in METRICS}
    return out


def unpaired_diff(a: dict, b: dict) -> dict:
    """Differenz zweier Mittel a - b mit konservativer Spanne aus den CI-Grenzen (ungepaart)."""
    if a["mean"] is None or b["mean"] is None:
        return {"mean": None, "range": [None, None]}
    return {"mean": a["mean"] - b["mean"], "range": [a["ci95"][0] - b["ci95"][1], a["ci95"][1] - b["ci95"][0]]}


def surcharges(summary: dict, own_f0: dict) -> dict:
    out: dict = {}
    for net, stages in summary.items():
        base = own_f0[net]
        out[net] = {st: {m: unpaired_diff(v[m], stages[base][m]) for m in METRICS}
                    for st, v in stages.items() if st != base}
    if "g2-b90" in summary and "g3-b31" in summary:
        out["D_gen"] = {m: unpaired_diff(summary["g2-b90"]["F0"][m], summary["g3-b31"]["F0"][m]) for m in METRICS}
    return out


# ---------------------------------------------------------------- Lauf

def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--ref-model", default="models/alphazero_g3-b31s1_moments_leafeu.onnx")
    ap.add_argument("--ref-spec", default="models/g3-b31s1_st.spec.json",
                    help="Spec der Klasse s1-policy (models/entity_g4_generation.recipe.json)")
    ap.add_argument("--g2-model", default="models/alphazero_g2-b87s1_leafeu.onnx",
                    help="g2-b90 = Netz g2-b87s1 mit Spec g2-b90s1 (wie single_pass_target_quality_probe)")
    ap.add_argument("--g2-spec", default="models/g2-b90s1.spec.json")
    ap.add_argument("--no-g2", action="store_true", help="nur g3-b31 (ohne die beschreibende Vorgeneration)")
    ap.add_argument("--spec-dir", default="evaluations/artifacts/foreign_position_baseline_specs")
    ap.add_argument("--per-stage", type=int, default=2000)
    ap.add_argument("--per-game", type=int, default=2)
    ap.add_argument("--stages", default="F0,F0B,F1,F2,F3,P1,P3")
    ap.add_argument("--ref-factor", type=int, default=16)
    ap.add_argument("--sims", type=int, default=400)
    ap.add_argument("--threads", type=int, default=0, help="0 = alle Kerne")
    ap.add_argument("--chunk", type=int, default=50)
    ap.add_argument("--note-throttled", action="store_true", help="Laufzeit als GEBREMST markieren")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    pc.guard_env()
    import mosaic_rust as mr
    for fn in ("apply_action_states_json_batch", "net_glance_states_json_batch"):
        if not hasattr(mr, fn):
            raise SystemExit(f"ABBRUCH: das installierte Wheel kennt {fn} nicht")
    t_start, cpu_start = time.time(), time.process_time()
    wanted = [s.strip() for s in args.stages.split(",") if s.strip()]

    nets = {"g3-b31": (args.ref_model, pc.derive_specs(args.ref_spec, args.spec_dir, "g3-b31", args.ref_factor))}
    if not args.no_g2:
        nets["g2-b90"] = (args.g2_model, pc.derive_specs(args.g2_spec, args.spec_dir, "g2-b90", args.ref_factor))
    ref_model, ref_specs = nets["g3-b31"]

    # Stellungen je Stufe
    stages: dict[str, list[dict]] = {}
    sel: dict = {}
    needs_f0 = any(s in wanted for s in ("F0", "F0B", "P1", "P3"))
    for k, (pattern, mode) in STAGE_SOURCES.items():
        if k not in wanted and not (k == "F0" and needs_f0):
            continue
        files = sorted(glob.glob(os.path.join(args.data_dir, pattern)))
        if not files:
            raise SystemExit(f"ABBRUCH: Stufe {k}: keine Dateien {pattern}")
        stages[k], sel[k] = select_stage(files, k, mode, args.per_stage, args.per_game, SELECT_SEED + len(sel))
        if mode == "bridge":
            sel[k]["bridge_errors"] = bridge(mr, stages[k], BRIDGE_SEED_BASE + 1_000_000 * len(sel))
            stages[k] = [p for p in stages[k] if p["state_json"]]
    if "F0B" in wanted:
        f0b = [dict(p, stage="F0B") for p in stages["F0"] if not p["sub_node"]]
        sel["F0B"] = {"bridge_errors": bridge(mr, f0b, BRIDGE_SEED_BASE)}
        stages["F0B"] = [p for p in f0b if p["state_json"]]
    rng = np.random.default_rng(WALK_SEED)
    for k, steps in WALK_STAGES.items():
        if k in wanted:
            start = [dict(p, stage=k) for p in stages["F0"]]
            stages[k], sel[k] = random_walk(mr, start, steps, ref_model, ref_specs["arm"],
                                            args.threads, args.chunk, rng, t_start)
    if "F0" not in wanted:
        stages.pop("F0", None)

    # Referenz (g3-b31), dann je Netz Einzelblick und Rezept-Suche
    rows: dict = {net: {} for net in nets}
    wall_by_stage: dict = {}
    for k, pos in stages.items():
        t0 = time.time()
        sj = [p["state_json"] for p in pos]
        ref = pc.run_reports(mr, sj, ref_model, ref_specs["ref"], args.sims * args.ref_factor,
                             [REF_SEED_BASE + i for i in range(len(sj))], args.threads, args.chunk,
                             f"{k} Referenz", t_start)
        for net, (model, specs) in nets.items():
            gl = pc.run_glance(mr, sj, model, specs["arm"],
                               [GLANCE_SEED_BASE + i for i in range(len(sj))], args.threads, args.chunk,
                               f"{k} {net} Einzelblick", t_start)
            arm = pc.run_reports(mr, sj, model, specs["arm"], args.sims,
                                 [ARM_SEED_BASE + i for i in range(len(sj))], args.threads, args.chunk,
                                 f"{k} {net} Rezept-Suche", t_start)
            rows[net][k] = stage_metrics(pos, ref, gl, arm)
        dt = time.time() - t0
        wall_by_stage[k] = {"wanduhr_s": round(dt, 1), "n": len(pos), "s_je_stellung": round(dt / max(1, len(pos)), 3)}

    for net in rows:
        if "F0" in rows[net]:
            rows[net]["F0V"] = [r for r in rows[net]["F0"] if not r["sub_node"]]
    summary = summarize(rows)
    bridge_cmp = {net: {st: {m: unpaired_diff(summary[net][st][m], summary[net]["F0V"][m]) for m in METRICS}
                        for st in ("F3", "F0B") if st in summary[net] and "F0V" in summary[net]}
                  for net in summary}
    own_f0 = {"g3-b31": "F0", "g2-b90": "F1"}
    can_surcharge = all(own_f0[n] in summary[n] for n in summary)
    n_pos = sum(len(v) for v in stages.values())
    artifact = {
        "prereg": "evaluations/PREREG_foreign_position_baseline.md par.4",
        "grundmenge": "Drafting-Stellungen mit >= 2 legalen Aktionen je Stufe; Einheit Wert je Stellung; "
                      "Bootstrap ueber Dateien der Herkunft",
        "einheiten": {"value_brier": "Brier, (Netz - Referenz)^2, Siegwahrscheinlichkeit 0..1",
                      "policy_kl": "KL nats, Ref-Besuche || Netz-Prior", "move_agree": "Anteil 0..1"},
        "leseregel": "par.6 (bestaetigt 2026-12-23) wird beim Registrieren ausgewertet, die Sonde schreibt kein Verdikt",
        "args": vars(args), "netze": {n: {"model": m, "specs": s} for n, (m, s) in nets.items()},
        "auswahl": sel, "ergebnis": summary,
        "aufschlag": surcharges(summary, own_f0) if can_surcharge else None,
        "bruecke_gegen_F0V": bridge_cmp,
        "bruecke": {"schalter_nachgetragen": BRIDGE_SWITCHES, "teilknoten_typen": sorted(SUB_NODE_TYPES),
                    "teilknoten_in_brueckenstufen": "ausgeschlossen"},
        "zeilen": {net: [r for st, v in sts.items() if st != "F0V" for r in v] for net, sts in rows.items()},
        "fehler_je_stufe": {n: {k: sum(1 for r in v if "error" in r) for k, v in st.items()} for n, st in rows.items()},
        "laufzeit_je_stufe": wall_by_stage,
        "laufzeit": pc.runtime_block(t_start, cpu_start, args.threads, n_pos, "stellung", args.note_throttled),
    }
    os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
    with open(args.out, "w", encoding="utf-8") as fh:
        json.dump(artifact, fh, ensure_ascii=False, indent=1)
    print(f"fertig: {n_pos} Stellungen, {artifact['laufzeit']['wanduhr_s']} s, Artefakt {args.out}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
