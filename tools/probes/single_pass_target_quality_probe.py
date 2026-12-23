# -*- coding: utf-8 -*-
"""Sonde Zielqualitaet: Einpass gegen zwei Paesse (PREREG_entity_g3_experiment_plan.md par.12a).

Frage: liefert die Arena-Suche mit Einpass (`single_pass_other_val` 1) bei gleicher Sims-Zahl schlechtere
SUCHZIELE als mit zwei Paessen, gemessen an einer tiefen Referenzsuche?

Arme (je Stellung, gleicher Such-Seed, gleiches Netz): E400 (Einpass), Z400 (zwei Paesse); Referenzen RE, RZ
(Einpass bzw. zwei Paesse, 16-fache Sims). Die Suche ist die der Arena (Engine-Einstieg
`net_search_root_report_states_json_batch`, Gleichheitstest `root_report_chosen_equals_arena_choice`).

ABWEICHUNG VON par.12a (gemeldet, nicht still geloest): die Spec von Plan S setzt `node_kind_net_sims`
(main 565, rotation 64, moon_order 96, stack_sub 200, slot_only 400) und `r5_net_sims` 400; diese ersetzen den
Parameter `sims` in jeder Runde. "400 Sims" ist in der Arena also nominal. Die Arme laufen deshalb mit der
Spec UNVERAENDERT (so spielt die Arena), die Referenzen mit allen diesen Budgets mal `--ref-factor` (16 = 6400/400).

Grundmengen: Stellung = ein Drafting-Entscheid mit >= 2 legalen Aktionen aus g3-Self-Play-Partien der
Plan-S-Erzeugerspec (`data/selfplay_g2-b90sN-policy_*`, Record mit `state_exact_fields`). Je Netz-Seed
`--per-round` je Runde, hoechstens `--per-game` je Partie. Bootstrap ueber PARTIEN (1000 Ziehungen,
Seed 20261201).

Messgroessen je (Arm, Referenz), gepaart je Stellung:
  top1      Anteil gleicher gewaehlter Aktion (0/1 je Stellung)
  kl        KL(Referenz-Besuchsverteilung || Arm-Verteilung), nats; Arm mit additiver Glaettung KL_ALPHA
            (ANNAHME der Sonde: par.12a nennt keine Glaettung, ohne sie waere KL bei Arm-Besuch 0 unendlich)
  spearman  Rang-Korrelation der Kind-Q ueber Kinder mit >= 8 Besuchen in beiden; >= 3 solche Kinder noetig
  offset    Wurzelwert Arm minus Referenz (root_win_p und root_q getrennt)
  brier     (Wurzelwert - Partieausgang aus Sicht des Ziehenden)^2 je Arm und je Referenz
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

sys.path.insert(0, os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..")))
import corpus_io  # noqa: E402

KL_ALPHA = 0.5          # additive Glaettung der Arm-Besuche (Annahme, s.o.)
MIN_VISITS_RANK = 8     # par.12a Messgroesse (3)
MIN_KIDS_RANK = 3
BOOT_N = 1000
BOOT_SEED = 20261201
SEARCH_SEED_BASE = 20261213
SELECT_SEED_BASE = 20261301
ROUNDS = (1, 2, 3, 4, 5)
ARMS = ("E400", "Z400", "RE", "RZ")
PAIRS = (("E400", "RE"), ("E400", "RZ"), ("Z400", "RE"), ("Z400", "RZ"))
METRICS = ("top1", "kl", "spearman", "offset_win_p", "offset_q")


# ---------------------------------------------------------------- reine Metrik-Funktionen

def action_key(action: dict) -> str:
    return json.dumps(action, sort_keys=True, ensure_ascii=True)


def _ranks(x: np.ndarray) -> np.ndarray:
    """Mittlere Raenge (Bindungen teilen sich den Mittelwert)."""
    order = np.argsort(x, kind="mergesort")
    ranks = np.empty(len(x), dtype=float)
    i = 0
    while i < len(x):
        j = i
        while j + 1 < len(x) and x[order[j + 1]] == x[order[i]]:
            j += 1
        ranks[order[i:j + 1]] = (i + j) / 2.0 + 1.0
        i = j + 1
    return ranks


def spearman(a, b) -> float:
    """Spearman-Korrelation; NaN bei konstanter Reihe oder weniger als 2 Werten."""
    a = np.asarray(a, dtype=float)
    b = np.asarray(b, dtype=float)
    if len(a) < 2:
        return float("nan")
    ra, rb = _ranks(a), _ranks(b)
    sa, sb = ra.std(), rb.std()
    if sa == 0.0 or sb == 0.0:
        return float("nan")
    return float(((ra - ra.mean()) * (rb - rb.mean())).mean() / (sa * sb))


def kl_ref_arm(ref_visits: dict, arm_visits: dict, alpha: float = KL_ALPHA) -> float:
    """KL(Referenz || Arm) in nats ueber die Vereinigung der Kandidaten; Arm mit additiver Glaettung alpha.
    Die Referenz-Verteilung ist die unglaettete Besuchsverteilung (Terme mit p_ref = 0 entfallen)."""
    keys = sorted(set(ref_visits) | set(arm_visits))
    n_ref = float(sum(ref_visits.get(k, 0) for k in keys))
    n_arm = float(sum(arm_visits.get(k, 0) for k in keys))
    if n_ref <= 0:
        return float("nan")
    k = len(keys)
    kl = 0.0
    for key in keys:
        p = ref_visits.get(key, 0) / n_ref
        if p <= 0:
            continue
        q = (arm_visits.get(key, 0) + alpha) / (n_arm + alpha * k)
        kl += p * math.log(p / q)
    return kl


def sibling_spearman(ref_kids: dict, arm_kids: dict, min_visits: int = MIN_VISITS_RANK,
                     min_kids: int = MIN_KIDS_RANK) -> float:
    """Spearman der Kind-Q ueber Kinder, die in BEIDEN mindestens `min_visits` Besuche haben.
    `*_kids`: key -> (visits, q). NaN, wenn weniger als `min_kids` solche Kinder."""
    both = [k for k in ref_kids if k in arm_kids and ref_kids[k][0] >= min_visits and arm_kids[k][0] >= min_visits]
    if len(both) < min_kids:
        return float("nan")
    return spearman([arm_kids[k][1] for k in both], [ref_kids[k][1] for k in both])


def outcome_for_mover(winner, mover: int) -> float:
    """Partieausgang aus Sicht des Ziehenden: 1 Sieg, 0 Niederlage, 0,5 sonst (Gleichstand/unbekannt)."""
    if winner in (0, 1):
        return 1.0 if int(winner) == int(mover) else 0.0
    return 0.5


def brier(value: float, outcome: float) -> float:
    return (value - outcome) ** 2


def bootstrap_mean(values, game_ids, n_boot: int = BOOT_N, seed: int = BOOT_SEED) -> dict:
    """Mittel mit 95-%-Bootstrap-KI ueber PARTIEN. NaN-Werte fallen heraus (Zahl in n_valid).
    Rueckgabe: mean, lo, hi, n_valid (Stellungen), n_total, n_games (Partien mit Beitrag)."""
    v = np.asarray(values, dtype=float)
    g = np.asarray(game_ids)
    ok = ~np.isnan(v)
    v, g = v[ok], g[ok]
    out = {"n_valid": int(ok.sum()), "n_total": int(len(ok)), "n_games": int(len(set(g.tolist())))}
    if len(v) == 0:
        out.update(mean=None, lo=None, hi=None)
        return out
    uniq, inv = np.unique(g, return_inverse=True)
    sums = np.bincount(inv, weights=v, minlength=len(uniq))
    cnts = np.bincount(inv, minlength=len(uniq)).astype(float)
    rng = np.random.default_rng(seed)
    idx = rng.integers(0, len(uniq), size=(n_boot, len(uniq)))
    means = sums[idx].sum(axis=1) / cnts[idx].sum(axis=1)
    out.update(mean=float(v.mean()), lo=float(np.percentile(means, 2.5)), hi=float(np.percentile(means, 97.5)))
    return out


# ---------------------------------------------------------------- Stellungsquelle

def _is_start_record(rec: dict) -> bool:
    moves = rec["state"].get("valid_moves") or []
    return any(m.get("type") == "start_tile_pending" for m in moves)


def union_state_json(rec: dict) -> str:
    """`state` plus `state_exact_fields` plus `log_exact: []` (wie `self_play.rs::union_of`)."""
    u = dict(rec["state"])
    for k, v in rec["state_exact_fields"].items():
        if k in u:
            raise ValueError(f"Zusatzschluessel {k} steht schon in state")
        u[k] = v
    u["log_exact"] = []
    return json.dumps(u)


def select_positions(data_dir: str, net_seed: int, per_round: int, per_game: int, limit_total: int | None,
                     progress=print, corpus: str = "g2-b90s{seed}-policy") -> tuple[list[dict], dict]:
    """Zufallsauswahl (fester Seed). Je Partie hoechstens `per_game` Stellungen, je Runde `per_round`.
    Quelle: `selfplay_<corpus>_*.pkl` (gzip-Pickle, Liste von Records), `{seed}` = Netz-Seed."""
    name = corpus.format(seed=net_seed)
    files = sorted(glob.glob(os.path.join(data_dir, f"selfplay_{name}_*.pkl")))
    if not files:
        raise SystemExit(f"keine Self-Play-Dateien fuer {name} in {data_dir}")
    rng = np.random.default_rng(SELECT_SEED_BASE + net_seed)
    order = rng.permutation(len(files))
    need = {r: per_round for r in ROUNDS}
    if limit_total is not None:  # Smoke: gleichmaessig ueber die Runden
        base, extra = divmod(limit_total, len(ROUNDS))
        need = {r: base + (1 if i < extra else 0) for i, r in enumerate(ROUNDS)}
    out: list[dict] = []
    stats = {"files_read": 0, "games_seen": 0, "records_candidate": 0, "games_with_deviation": 0}
    for fi in order:
        if all(v <= 0 for v in need.values()):
            break
        recs = corpus_io.load_records(files[fi])
        stats["files_read"] += 1
        by_game: dict[str, list[dict]] = {}
        for rec in recs:
            by_game.setdefault(rec["game_id"], []).append(rec)
        for gid in sorted(by_game):
            stats["games_seen"] += 1
            cands = [r for r in by_game[gid]
                     if r["state"].get("phase") == "drafting" and not _is_start_record(r)
                     and len(r.get("valid_actions") or []) >= 2 and r.get("completed", True)
                     and r["state"].get("round") in need and need[r["state"]["round"]] > 0
                     and "state_exact_fields" in r]
            stats["records_candidate"] += len(cands)
            if any(r.get("deviation") for r in by_game[gid]):
                stats["games_with_deviation"] += 1
            picked: list[dict] = []
            pool = list(cands)
            while pool and len(picked) < per_game:
                live = [r for r in pool if need[r["state"]["round"]] > 0]
                if not live:
                    break
                top = max(need[r["state"]["round"]] for r in live)
                best = [r for r in live if need[r["state"]["round"]] == top]
                rec = best[int(rng.integers(0, len(best)))]
                pool.remove(rec)
                need[rec["state"]["round"]] -= 1
                picked.append(rec)
            for rec in picked:
                out.append({
                    "net_seed": net_seed, "game_id": rec["game_id"], "round": int(rec["state"]["round"]),
                    "mover": int(rec["player"]), "winner": rec.get("winner"), "scores": rec.get("scores"),
                    "n_valid_actions": len(rec["valid_actions"]), "state_json": union_state_json(rec),
                })
        progress(f"[select s{net_seed}] Dateien {stats['files_read']}, Stellungen {len(out)}, Rest {need}", flush=True)
    stats["unfilled_need"] = {str(k): v for k, v in need.items() if v > 0}
    return out, stats


# ---------------------------------------------------------------- Engine

def write_arm_specs(models_dir: str, spec_dir: str, net_seed: int, ref_factor: int) -> dict:
    """Leitet je Arm die Spec aus `g2-b90s{N}.spec.json` ab (= S1/Seite A von Plan S). Arme: nur
    `single_pass_other_val` (1/0), explizit gesetzt statt Umgebung; Referenzen zusaetzlich die Sims-Budgets
    (node_kind_net_sims, r5_net_sims) mal `ref_factor`."""
    base_path = os.path.join(models_dir, f"g2-b90s{net_seed}.spec.json")
    with open(base_path, encoding="utf-8") as fh:
        base = json.load(fh)
    os.makedirs(spec_dir, exist_ok=True)
    paths = {}
    for arm in ARMS:
        spec = dict(base)
        spec["single_pass_other_val"] = 1 if arm in ("E400", "RE") else 0
        spec["tree_reuse"] = 0
        spec["tree_reuse_round5"] = 0
        if arm in ("RE", "RZ"):
            spec["node_kind_net_sims"] = {k: int(v) * ref_factor for k, v in base["node_kind_net_sims"].items()}
            spec["r5_net_sims"] = int(base["r5_net_sims"]) * ref_factor
        p = os.path.join(spec_dir, f"single_pass_probe_{arm}_s{net_seed}.spec.json")
        with open(p, "w", encoding="utf-8") as fh:
            json.dump(spec, fh, indent=2)
        paths[arm] = p
    return paths


def run_arm(mr, positions: list[dict], model: str, spec: str, sims: int, threads: int, chunk: int,
            label: str, t_all: float) -> list[dict]:
    out: list[dict] = []
    t0 = time.time()
    for i in range(0, len(positions), chunk):
        part = positions[i:i + chunk]
        seeds = [SEARCH_SEED_BASE + (p["net_seed"] * 100000) + p["pos_index"] for p in part]
        res = mr.net_search_root_report_states_json_batch(
            [p["state_json"] for p in part], model, sims, 1.5, seeds, spec, threads)
        out.extend(json.loads(r) for r in res)
        print(f"[{label}] {len(out)}/{len(positions)} Stellungen, {time.time() - t0:.1f} s (gesamt {time.time() - t_all:.1f} s)",
              flush=True)
    return out


def digest(rep: dict) -> dict | None:
    if "error" in rep:
        return None
    kids = {}
    for c in rep["children"]:
        kids[action_key(c["action"])] = (int(c["visits"]), float(c["q"]))
    return {"chosen": action_key(rep["chosen"]), "chosen_id": rep["chosen_id"], "kids": kids,
            "root_win_p": rep["root_win_p"], "root_q": rep["root_q"], "n_actions": rep["n_actions"],
            "sims_effective": rep["sims_effective"], "preference": rep["preference"] is not None}


# ---------------------------------------------------------------- Auswertung

def position_metrics(arm: dict, ref: dict) -> dict:
    return {
        "top1": 1.0 if arm["chosen"] == ref["chosen"] else 0.0,
        "kl": kl_ref_arm({k: v[0] for k, v in ref["kids"].items()}, {k: v[0] for k, v in arm["kids"].items()}),
        "spearman": sibling_spearman(ref["kids"], arm["kids"]),
        "offset_win_p": arm["root_win_p"] - ref["root_win_p"],
        "offset_q": arm["root_q"] - ref["root_q"],
    }


def evaluate(rows: list[dict], n_boot: int = BOOT_N) -> dict:
    """rows: je Stellung {net_seed, game_id, round, mover, winner, arms: {arm: digest}}. Nur Stellungen, in denen
    alle Arme ein Ergebnis haben. Je Runde und gesamt."""
    rows = [r for r in rows if all(r["arms"].get(a) for a in ARMS)]
    res: dict = {"n_positions": len(rows)}
    scopes = {"alle": rows}
    for rd in ROUNDS:
        scopes[f"R{rd}"] = [r for r in rows if r["round"] == rd]
    for sname, srows in scopes.items():
        games = [f'{r["net_seed"]}:{r["game_id"]}' for r in srows]
        outcomes = [outcome_for_mover(r["winner"], r["mover"]) for r in srows]
        entry: dict = {"n_positions": len(srows), "n_games": len(set(games)), "pairs": {}, "diff_E_minus_Z": {},
                       "brier": {}, "root_value": {}, "brier_diff_E_minus_Z": {}}
        pm = {(a, ref): [position_metrics(r["arms"][a], r["arms"][ref]) for r in srows] for a, ref in PAIRS}
        for (a, ref) in PAIRS:
            entry["pairs"][f"{a}_vs_{ref}"] = {m: bootstrap_mean([x[m] for x in pm[(a, ref)]], games, n_boot)
                                               for m in METRICS}
        for ref in ("RE", "RZ"):
            entry["diff_E_minus_Z"][f"vs_{ref}"] = {
                m: bootstrap_mean([e[m] - z[m] for e, z in zip(pm[("E400", ref)], pm[("Z400", ref)])], games, n_boot)
                for m in METRICS}
        for arm in ARMS:
            for key in ("root_win_p", "root_q"):
                entry["brier"][f"{arm}_{key}"] = bootstrap_mean(
                    [brier(r["arms"][arm][key], o) for r, o in zip(srows, outcomes)], games, n_boot)
            entry["root_value"][arm] = {
                "win_p_mean": float(np.mean([r["arms"][arm]["root_win_p"] for r in srows])) if srows else None,
                "q_mean": float(np.mean([r["arms"][arm]["root_q"] for r in srows])) if srows else None}
        for key in ("root_win_p", "root_q"):
            entry["brier_diff_E_minus_Z"][key] = bootstrap_mean(
                [brier(r["arms"]["E400"][key], o) - brier(r["arms"]["Z400"][key], o)
                 for r, o in zip(srows, outcomes)], games, n_boot)
        res[sname] = entry
    return res


# ---------------------------------------------------------------- Lauf

def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--models-dir", default="models")
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--spec-dir", default="evaluations/artifacts/single_pass_probe_specs")
    ap.add_argument("--net-seeds", default="1,2")
    ap.add_argument("--per-round", type=int, default=120)
    ap.add_argument("--per-game", type=int, default=3)
    ap.add_argument("--smoke", type=int, default=None, help="N Stellungen je Netz-Seed (gleichmaessig ueber Runden)")
    ap.add_argument("--ref-factor", type=int, default=16)
    ap.add_argument("--arm-sims", type=int, default=400)
    ap.add_argument("--threads", type=int, default=0, help="0 = alle Kerne")
    ap.add_argument("--chunk", type=int, default=20)
    ap.add_argument("--note-throttled", action="store_true", help="Laufzeit als GEBREMST (Nebenlast) markieren")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    os.environ.setdefault("MOSAIC_ENTITY_NATIVE", "1")  # wie die Plan-S-Arenen
    stray = sorted(k for k in os.environ if k.startswith("MOSAIC_") and k != "MOSAIC_ENTITY_NATIVE")
    if stray:
        raise SystemExit(f"MOSAIC_*-Variablen gesetzt (Specs sollen allein gelten): {stray}")
    import mosaic_rust as mr

    t_start = time.time()
    cpu_start = time.process_time()
    rows: list[dict] = []
    sel_stats: dict = {}
    arm_wall: dict = {}
    run_meta: dict = {}
    for net_seed in [int(x) for x in args.net_seeds.split(",")]:
        positions, stats = select_positions(args.data_dir, net_seed, args.per_round, args.per_game, args.smoke)
        for i, p in enumerate(positions):
            p["pos_index"] = i
        sel_stats[f"s{net_seed}"] = stats
        model = os.path.join(args.models_dir, f"alphazero_g2-b87s{net_seed}_leafeu.onnx")
        specs = write_arm_specs(args.models_dir, args.spec_dir, net_seed, args.ref_factor)
        run_meta[f"s{net_seed}"] = {"model": model.replace("\\", "/"),
                                    "specs": {a: p.replace("\\", "/") for a, p in specs.items()}}
        results = {}
        for arm in ARMS:
            sims = args.arm_sims * (args.ref_factor if arm in ("RE", "RZ") else 1)
            t0 = time.time()
            results[arm] = run_arm(mr, positions, model, specs[arm], sims, args.threads, args.chunk,
                                   f"s{net_seed} {arm}", t_start)
            dt = time.time() - t0
            arm_wall[f"s{net_seed}_{arm}"] = {"wanduhr_s": round(dt, 2), "n": len(positions),
                                              "s_je_stellung": round(dt / max(1, len(positions)), 3)}
        sel_stats[f"s{net_seed}"]["engine_errors"] = {a: sum(1 for r in results[a] if "error" in r) for a in ARMS}
        sel_stats[f"s{net_seed}"]["preference_hits"] = {
            a: sum(1 for r in results[a] if r.get("preference") is not None) for a in ARMS}
        for i, p in enumerate(positions):
            rows.append({"net_seed": net_seed, "game_id": p["game_id"], "round": p["round"], "mover": p["mover"],
                         "winner": p["winner"], "n_valid_actions": p["n_valid_actions"],
                         "arms": {a: digest(results[a][i]) for a in ARMS}})

    ev = evaluate(rows)
    ev_by_seed = {f"s{s}": evaluate([r for r in rows if r["net_seed"] == s])
                  for s in sorted({r["net_seed"] for r in rows})}
    wall = time.time() - t_start
    n_pos = len(rows)
    compact = [{"net_seed": r["net_seed"], "game_id": r["game_id"], "round": r["round"], "mover": r["mover"],
                "winner": r["winner"], "n_valid_actions": r["n_valid_actions"],
                "arms": {a: (None if d is None else {k: d[k] for k in
                                                     ("chosen_id", "root_win_p", "root_q", "n_actions",
                                                      "sims_effective", "preference")})
                         for a, d in r["arms"].items()}} for r in rows]
    artifact = {
        "prereg": "evaluations/PREREG_entity_g3_experiment_plan.md par.12a",
        "grundmenge": "Stellungen = Drafting-Entscheide mit >= 2 legalen Aktionen aus g3-Self-Play-Partien "
                      "(selfplay_g2-b90sN-policy), je Netz-Seed; Bootstrap ueber Partien",
        "einheiten": {"top1": "Anteil", "kl": "nats", "spearman": "Rang-Korrelation (-1..1)",
                      "offset_win_p": "Wurzelwert Arm minus Referenz, win-Skala 0..1",
                      "offset_q": "Wurzelwert Arm minus Referenz, Q-Skala 0..1",
                      "brier": "(Wurzelwert - Ausgang)^2, Ausgang aus Sicht des Ziehenden 1/0,5/0"},
        "args": vars(args),
        "annahmen": {"kl_alpha": KL_ALPHA, "min_visits_rank": MIN_VISITS_RANK, "min_kids_rank": MIN_KIDS_RANK,
                     "bootstrap": {"n": BOOT_N, "seed": BOOT_SEED, "einheit": "Partie"},
                     "referenz_sims": "Spec-Budgets (node_kind_net_sims, r5_net_sims) mal ref_factor; "
                                      "Parameter sims = arm_sims * ref_factor",
                     "ausgang": "winner in {0,1} sonst 0,5"},
        "run": run_meta,
        "auswahl": sel_stats,
        "ergebnis": ev,
        "ergebnis_je_netz_seed": ev_by_seed,
        "stellungen": compact,
        "laufzeit_je_arm": arm_wall,
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - cpu_start, 1),
                     "threads": args.threads, "s_je_stellung": round(wall / max(1, n_pos), 3),
                     "gebremst": bool(args.note_throttled),
                     "hinweis": "threads 0 = alle Kerne (rayon-Global); cpu_s = process_time dieses Prozesses"},
    }
    os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
    with open(args.out, "w", encoding="utf-8") as fh:
        json.dump(artifact, fh, ensure_ascii=False, indent=1)
    print(f"fertig: {n_pos} Stellungen, {wall:.1f} s, Artefakt {args.out}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
