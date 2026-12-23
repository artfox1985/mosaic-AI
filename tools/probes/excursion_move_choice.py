# -*- coding: utf-8 -*-
"""Sonde Ausflug-Zugwahl (PREREG_excursion_move_choice.md par.3/par.4 Nr. 2).

Frage: liefert die heutige Zugwahl des Ausflugs (R0, bester von bis zu 6 Kandidaten nach Netzwert) am
Folgezustand mehr lernbaren Fehler bei plausiblem Zug als eine Prior-Ziehung (R1) oder der zweitbeste Suchzug (R2)?

Grundmenge: Ausflug-Abzweigstellen, d.h. Records mit `deviation.source == "excursion"` und `deviation.rel == 0`
(Drafting, mit `state_exact_fields` und `played_action`) aus `selfplay_g3-b31s1-excursion_*.pkl`; Dateien mit
festem Seed gemischt, je Datei hoechstens `--per-file` Stellen, bis `--sites` erreicht. Einheit: Wert je Stelle.

Regeln je Stelle (alle ohne den Suchzug S):
  S   Suchzug = Aktion mit der hoechsten Masse im Record-Suchziel `policy` (HERLEITUNG: unter argmax ab Halbzug 1
      ist das der gespielte Suchzug; Gleichstand wird gezaehlt und die Stelle verworfen)
  R0  `played_action` (heutige Regel, exakt aus dem Record)
  R1  Prior-Ziehung, Temperatur 1 / 2 / unendlich zu 70 / 25 / 5 % (KataGo, Wu 2019 Anhang D)
  R2  zweitbester Zug des Suchziels (hoechste Masse ausser S)
  R3  gleichverteilt (nur Masstab)

Je Folgezustand: Referenz = Arena-Suche des Erzeugers mit `--ref-factor`-fachen Spec-Budgets; Netzurteil =
Einzelblick (`net_glance_states_json_batch`, Doku in `position_probe_common`). Messgroessen:
  (a) Zugverlust  = Ref-Siegwahrscheinlichkeit(S-Kind) - Ref-Siegwahrscheinlichkeit(Regel-Kind), Sicht des
      abweichenden Spielers
  (b) Wertfehler  = (Netz-Siegwahrscheinlichkeit - Ref-Siegwahrscheinlichkeit)^2 am Kind
  (c) Policy-Fehler = KL(Ref-Besuchsverteilung || Netz-Prior) am Kind, nats
Rauschboden: an `--noise-children` Kindern eine zweite Referenz mit anderem Seed.
Kinder, deren Zustand kein Drafting-Entscheid mehr ist (Rundenende), haben keine Referenz: gezaehlt, Stelle fuer
diese Regel ohne Wert (Paarung nur ueber Stellen, an denen beide Regeln einen Wert haben).
CI: Datei-Bootstrap, 1.000 Ziehungen. Leseregel par.5 (bestaetigt) wird ausgewertet und als `verdict` geschrieben.
"""
from __future__ import annotations

import argparse
import glob
import json
import math
import os
import sys
import time

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import position_probe_common as pc  # noqa: E402

sys.path.insert(0, pc.ROOT)
import corpus_io  # noqa: E402

RULES = ("S", "R0", "R1", "R2", "R3")
TEMP_MIX = ((1.0, 0.70), (2.0, 0.25), (math.inf, 0.05))
PAIRS = (("R1", "R0"), ("R2", "R0"), ("R3", "R0"), ("R1", "R2"))
SELECT_SEED = 20261223
RULE_SEED = 20261224
REF_SEED_BASE = 20261225_000000
NOISE_SEED_BASE = 20261226_000000
GLANCE_SEED_BASE = 20261227_000000
LOSS_MARGIN = 0.05  # par.5: Zugverlust hoechstens 0,05 ueber R0


# ---------------------------------------------------------------- Auswahl

def is_site(rec: dict) -> bool:
    dev = rec.get("deviation") or {}
    return (dev.get("source") == "excursion" and int(dev.get("rel", -9)) == 0 and pc.is_drafting_decision(rec)
            and "state_exact_fields" in rec and rec.get("played_action") is not None
            and len(rec.get("valid_actions") or []) >= 2)


def select_sites(files: list[str], n_sites: int, per_file: int, seed: int = SELECT_SEED) -> tuple[list[dict], dict]:
    rng = np.random.default_rng(seed)
    order = rng.permutation(len(files))
    out: list[dict] = []
    stats = {"files_read": 0, "site_records": 0}
    for fi in order:
        if len(out) >= n_sites:
            break
        recs = corpus_io.load_records(files[fi])
        stats["files_read"] += 1
        cands = [r for r in recs if is_site(r)]
        stats["site_records"] += len(cands)
        take = rng.permutation(len(cands))[:min(per_file, n_sites - len(out))]
        for j in take:
            r = cands[int(j)]
            out.append({"file": os.path.basename(files[fi]), "game_id": r["game_id"],
                        "round": int(r["state"]["round"]), "mover": int(r["player"]),
                        "policy": r["policy"], "played_action": r["played_action"],
                        "valid_actions": r["valid_actions"], "branch_kl": r.get("branch_kl"),
                        "state_json": pc.union_state_json(r)})
        print(f"[select] Dateien {stats['files_read']}, Stellen {len(out)}/{n_sites}", flush=True)
    return out, stats


# ---------------------------------------------------------------- Regeln

def search_move(policy: list[dict]) -> tuple[dict | None, dict | None, bool]:
    """(S, R2, Gleichstand) aus dem Suchziel; Eintraege `{"action": env-dict, "prob": p}`."""
    ranked = sorted(policy, key=lambda e: -float(e["prob"]))
    if not ranked:
        return None, None, False
    tie = len(ranked) > 1 and float(ranked[0]["prob"]) == float(ranked[1]["prob"])
    second = ranked[1]["action"] if len(ranked) > 1 else None
    return ranked[0]["action"], second, tie


def pick_rules(site: dict, children: list[dict], rng: np.random.Generator, id_fn=pc.env_action_id) -> dict:
    """Regel -> Kind des Einzelblick-Berichts (Engine-Schema) oder Fehlergrund (str)."""
    s_env, r2_env, tie = search_move(site["policy"])
    if tie:
        return {"_skip": "suchziel_gleichstand"}
    s = pc.map_env_action(s_env, children, id_fn) if s_env else None
    if s is None:
        return {"_skip": "suchzug_nicht_abbildbar"}
    pool = [c for c in children if pc.action_key(c["action"]) != pc.action_key(s["action"])]
    if not pool:
        return {"_skip": "keine_alternative"}
    out: dict = {"S": s}
    r0 = pc.map_env_action(site["played_action"], children, id_fn)
    out["R0"] = r0 if r0 is not None else "nicht_abbildbar"
    if r0 is not None and pc.action_key(r0["action"]) == pc.action_key(s["action"]):
        out["R0"] = "gleich_suchzug"
    temps, probs = zip(*TEMP_MIX)
    t = temps[int(rng.choice(len(temps), p=np.asarray(probs) / sum(probs)))]
    out["R1"] = pool[pc.tempered_draw([float(c["prior"]) for c in pool], t, rng)]
    out["R1_temperature"] = t
    r2 = pc.map_env_action(r2_env, children, id_fn) if r2_env else None
    out["R2"] = r2 if r2 is not None else "nicht_abbildbar"
    out["R3"] = pool[int(rng.integers(0, len(pool)))]
    return out


# ---------------------------------------------------------------- Auswertung

def metric_rows(sites: list[dict]) -> list[dict]:
    """Je Stelle und Regel (a), (b), (c); fehlende Werte als NaN."""
    rows = []
    for st in sites:
        s_ref = (st["kids"].get("S") or {}).get("ref_wp")
        row = {"file": st["file"], "round": st["round"]}
        for rule in RULES:
            k = st["kids"].get(rule) or {}
            ref, net = k.get("ref_wp"), k.get("net_wp")
            row[f"a_{rule}"] = (s_ref - ref) if (s_ref is not None and ref is not None) else math.nan
            row[f"b_{rule}"] = ((net - ref) ** 2) if (net is not None and ref is not None) else math.nan
            row[f"c_{rule}"] = k.get("kl", math.nan)
        rows.append(row)
    return rows


def evaluate(rows: list[dict]) -> dict:
    files = [r["file"] for r in rows]
    res: dict = {"levels": {}, "pairs": {}}
    for rule in RULES:
        res["levels"][rule] = {m: pc.bootstrap_mean([r[f"{m}_{rule}"] for r in rows], files) for m in "abc"}
    for x, y in PAIRS:
        res["pairs"][f"{x}-{y}"] = {
            m: pc.bootstrap_mean([r[f"{m}_{x}"] - r[f"{m}_{y}"] for r in rows], files) for m in "abc"}
    return res


def verdict(ev: dict, noise: dict) -> dict:
    """Leseregel par.5. `noise`: mittlere |Brier-Differenz| zweier Referenzen."""
    winners = []
    if all(ev["pairs"][f"{x}-R0"]["b"]["mean"] is None for x in ("R1", "R2")):
        return {"regel_erfuellt": [], "rauschboden_brier": noise.get("mean_abs_brier_diff"),
                "ausgang": "keine Daten"}
    for x in ("R1", "R2"):
        pb, pa = ev["pairs"][f"{x}-R0"]["b"], ev["pairs"][f"{x}-R0"]["a"]
        if pb["mean"] is None or pa["mean"] is None:
            continue
        if pb["ci95"][0] > 0 and pa["ci95"][1] <= LOSS_MARGIN:
            winners.append(x)
    out = {"regel_erfuellt": winners, "rauschboden_brier": noise.get("mean_abs_brier_diff")}
    if not winners:
        out["ausgang"] = "R0 bleibt"
    elif len(winners) == 1:
        out["ausgang"] = f"{winners[0]} schlaegt R0"
    else:
        d = ev["pairs"]["R1-R2"]["b"]
        if d["ci95"][0] > 0:
            out["ausgang"] = "R1 schlaegt R0 (hoeheres b als R2)"
        elif d["ci95"][1] < 0:
            out["ausgang"] = "R2 schlaegt R0 (hoeheres b als R1)"
        else:
            c = ev["pairs"]["R1-R2"]["c"]
            out["ausgang"] = ("Gleichstand in b, c entscheidet: "
                              + ("R1" if c["ci95"][0] > 0 else "R2" if c["ci95"][1] < 0 else "offen"))
    best = max((ev["pairs"][f"{x}-R0"]["b"]["mean"] or 0.0 for x in ("R1", "R2")), key=abs)
    nb = noise.get("mean_abs_brier_diff")
    if nb is not None and winners and nb > abs(best):
        out["ausgang"] = "nicht aufgeloest (Rauschboden groesser als die Differenz in b)"
    return out


# ---------------------------------------------------------------- Lauf

def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--pattern", default="selfplay_g3-b31s1-excursion_*.pkl")
    ap.add_argument("--model", default="models/alphazero_g3-b31s1_moments_leafeu.onnx")
    ap.add_argument("--spec", default="models/g3-b31s1_st_onepass.spec.json",
                    help="Spec der Ausflugsklasse s1-excursion (models/entity_g4_generation.recipe.json)")
    ap.add_argument("--spec-dir", default="evaluations/artifacts/excursion_move_choice_specs")
    ap.add_argument("--sites", type=int, default=1000)
    ap.add_argument("--per-file", type=int, default=2)
    ap.add_argument("--noise-children", type=int, default=200)
    ap.add_argument("--ref-factor", type=int, default=16)
    ap.add_argument("--sims", type=int, default=400, help="Parameter sims (Rezept common.sims)")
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
    files = sorted(glob.glob(os.path.join(args.data_dir, args.pattern)))
    if not files:
        raise SystemExit(f"keine Dateien {args.pattern} in {args.data_dir}")
    specs = pc.derive_specs(args.spec, args.spec_dir, "excursion_move_choice", args.ref_factor)
    sites, sel = select_sites(files, args.sites, args.per_file)
    counts: dict = {"sites_selected": len(sites)}

    # 1. Einzelblick an der Stelle: legale Aktionen im Engine-Schema und Prior
    glance = pc.run_glance(mr, [s["state_json"] for s in sites], args.model, specs["arm"],
                           [GLANCE_SEED_BASE + i for i in range(len(sites))], args.threads, args.chunk,
                           "Stelle Einzelblick", t_start)
    rng = np.random.default_rng(RULE_SEED)
    jobs: list[tuple[int, str, dict]] = []  # (Stelle, Regel, Kind)
    for i, (s, rep) in enumerate(zip(sites, glance)):
        s["kids"], s["rule_note"] = {}, {}
        kids = pc.glance_actions(rep)
        if kids is None:
            s["skip"] = "einzelblick_unvollstaendig"
        elif not pc.id_sets_agree(s["valid_actions"], kids):
            s["skip"] = "id_mengen_verschieden"
        else:
            picks = pick_rules(s, kids, rng)
            if "_skip" in picks:
                s["skip"] = picks["_skip"]
            else:
                s["r1_temperature"] = picks.pop("R1_temperature")
                in_target = {pc.env_action_id(e["action"]) for e in s["policy"] if float(e["prob"]) > 0}
                for rule in RULES:
                    v = picks[rule]
                    if isinstance(v, str):
                        s["rule_note"][rule] = v
                    else:
                        s["rule_note"][rule] = "ok"
                        s["kids"][rule] = {"action": v["action"], "prior": float(v["prior"]),
                                           "in_search_target": int(v["action_id"]) in in_target}
                        jobs.append((i, rule, v))
        if "skip" in s:
            counts[f"skip_{s['skip']}"] = counts.get(f"skip_{s['skip']}", 0) + 1

    # 2. Folgezustaende
    applied = pc.apply_actions(mr, [sites[i]["state_json"] for i, _, _ in jobs], [k["action"] for _, _, k in jobs],
                               args.threads)
    child_states, child_jobs = [], []
    for (i, rule, _), res in zip(jobs, applied):
        if "error" in res:
            sites[i]["kids"][rule]["error"] = res["error"]
            counts["apply_error"] = counts.get("apply_error", 0) + 1
        elif res["phase"] != "Drafting":
            sites[i]["kids"][rule]["child_phase"] = res["phase"]
            counts["child_not_drafting"] = counts.get("child_not_drafting", 0) + 1
        else:
            child_states.append(json.dumps(res["state"]))
            child_jobs.append((i, rule, int(res["current_player"])))
    print(f"Kinder mit Referenz: {len(child_states)} von {len(jobs)}", flush=True)

    # 3. Referenz und Einzelblick am Kind
    n = len(child_states)
    ref = pc.run_reports(mr, child_states, args.model, specs["ref"], args.sims * args.ref_factor,
                         [REF_SEED_BASE + j for j in range(n)], args.threads, args.chunk, "Referenz", t_start)
    net = pc.run_glance(mr, child_states, args.model, specs["arm"],
                        [GLANCE_SEED_BASE + 10_000_000 + j for j in range(n)], args.threads, args.chunk,
                        "Kind Einzelblick", t_start)
    for (i, rule, cp), rr, nr in zip(child_jobs, ref, net):
        k, mover = sites[i]["kids"][rule], sites[i]["mover"]
        if "error" in rr or "error" in nr or rr.get("root_win_p") is None or pc.glance_actions(nr) is None:
            k["error"] = rr.get("error") or nr.get("error") or "ein_zug_ohne_wert"
            counts["report_error"] = counts.get("report_error", 0) + 1
            continue
        k["ref_wp"] = pc.mover_win_p(rr["root_win_p"], cp, mover)
        k["net_wp"] = pc.mover_win_p(nr["win_p"], int(nr["current_player"]), mover)
        k["kl"] = pc.kl(pc.visit_dist(rr["children"]), pc.glance_prior_dist(nr))
        k["ref_sims_effective"] = rr["sims_effective"]

    # 4. Rauschboden: zweite Referenz an den ersten `noise_children` Kindern
    m = min(args.noise_children, n)
    ref2 = pc.run_reports(mr, child_states[:m], args.model, specs["ref"], args.sims * args.ref_factor,
                          [NOISE_SEED_BASE + j for j in range(m)], args.threads, args.chunk, "Rauschboden", t_start)
    diffs = []
    for (i, rule, cp), r2 in zip(child_jobs[:m], ref2):
        k = sites[i]["kids"][rule]
        if "ref_wp" in k and "error" not in r2 and r2.get("root_win_p") is not None:
            w2 = pc.mover_win_p(r2["root_win_p"], cp, sites[i]["mover"])
            diffs.append(abs((k["net_wp"] - k["ref_wp"]) ** 2 - (k["net_wp"] - w2) ** 2))
    noise = {"n": len(diffs), "mean_abs_brier_diff": float(np.mean(diffs)) if diffs else None}

    rows = metric_rows([s for s in sites if "skip" not in s])
    ev = evaluate(rows)
    artifact = {
        "prereg": "evaluations/PREREG_excursion_move_choice.md par.3",
        "grundmenge": "Ausflug-Abzweigstellen (deviation.source excursion, rel 0) aus "
                      f"{args.pattern}; Einheit Wert je Stelle; Bootstrap ueber Dateien",
        "einheiten": {"a": "Siegwahrscheinlichkeit 0..1, Sicht des abweichenden Spielers",
                      "b": "Brier, (Netz - Referenz)^2", "c": "KL nats, Ref-Besuche || Netz-Prior"},
        "args": vars(args), "specs": specs, "auswahl": sel, "zaehlung": counts,
        "rauschboden": noise, "ergebnis": ev, "verdict": verdict(ev, noise),
        "stellen": [{k: v for k, v in s.items() if k not in ("state_json", "policy", "valid_actions")}
                    for s in sites],
        "laufzeit": pc.runtime_block(t_start, cpu_start, args.threads, len(sites), "stelle", args.note_throttled),
    }
    os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
    with open(args.out, "w", encoding="utf-8") as fh:
        json.dump(artifact, fh, ensure_ascii=False, indent=1)
    print(f"fertig: {len(sites)} Stellen, {artifact['laufzeit']['wanduhr_s']} s, Artefakt {args.out}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
