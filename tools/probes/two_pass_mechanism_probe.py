# -*- coding: utf-8 -*-
"""Sonde Stufe 1 der par.12b-Registrierung (PREREG_entity_g3_experiment_plan.md): was tut der zweite Pass?

Offline, keine Suche. Auf den 1.200 Stellungen von par.12a (dieselbe Auswahl-Logik, dieselbe Quelle) wird der
Blattwert der Wurzel und aller Kinder (Zustand nach jeder legalen Drafting-Aktion) in beiden Pass-Modi gelesen.
Der Blattwert kommt aus dem Engine-Einstieg `net_leaf_children_states_json_batch`, der `make_node` der Suche selbst
aufruft (Netz, Rundenskala `leaf_value_round_scale`, Zustands-Korrekturen der Spec); kein Nachbau.

Messgroessen (Grundmenge je Zeile im Artefakt):
  M1 Spalt g = V_mover(S) + V_other(S geflippt) - 1 je Zustand (Zwei-Pass-Blattwerte `lv[0] + lv[1] - 1`, wie die
     Suche sie liest; daneben der Rohspalt aus den value-Ausgaengen). Wurzeln und Kinder getrennt, je Runde und
     Phase; Zerlegung in Rundenmittel und Rest, der Rest wiederum in Anteil zwischen Wurzeln und Anteil INNERHALB
     einer Wurzel (nur dieser kann Rangfolgen aendern).
  M2 Rangwirkung je Wurzel: Rangfolge der Kinder aus Sicht des Wurzelziehenden, Einpass (`lv_one[ziehender]`) gegen
     zwei Paesse (`lv_two[ziehender]`): Kendall-tau-b, Anteil anderes bestes Kind, Wertverlust. Beschreibend:
     Passung zu den in par.12a gewaehlten Zuegen von E400/Z400.
  M3 Korrelation des Rests mit Spielgroessen (Feldnamen: engine/src/board.rs, factory.rs; Regeln:
     docs/engine_manual.md Abschnitte Strafleiste und Startspielerstein).
KI 95 % per Bootstrap ueber PARTIEN (1000 Ziehungen, Seed 20261201), gezogen aus Summenstatistiken je Partie.

Behandlung der Kinder: ein Kind ist der Zustand nach `apply_tree_action` auf eine legale Aktion der Wurzel. Bei
Zwischenphasen (Kuppelrotation, Stapelzug, Mond-/Rueckgabe-Reihenfolge) bleibt `current_player` der Ziehende; die
Werte sind nach Spielerindex geordnet, M2 liest immer die Seite des Wurzelziehenden. Kanten, die die Suche als
Zufallsknoten ohne Netzaufruf fuehrt (`chance_edge`: Stapel-Ziehen/-Aufhoeren, Sammelkante Platte), laufen in M1
als eigene Klasse `child_chance` und fehlen in M2/M3.
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import time

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import single_pass_target_quality_probe as sp  # noqa: E402  (Auswahl-Logik von par.12a wiederverwenden)

BOOT_N = 1000
BOOT_SEED = 20261201
SEED_BASE = 20261214
ROUNDS = (1, 2, 3, 4, 5)
FEATURES = ("marker_available", "mover_holds_marker", "other_holds_marker", "tiles_left", "mover_floor",
            "other_floor", "score_diff", "mover_lines_nonempty", "other_lines_nonempty", "mover_lines_complete",
            "other_lines_complete", "cp_is_root_player")


# ---------------------------------------------------------------- reine Funktionen

def gap_leaf(lv) -> float:
    """Spalt der Blattwerte nach Spielerindex: lv[0] + lv[1] - 1."""
    return float(lv[0]) + float(lv[1]) - 1.0


def gap_raw(raw, other_raw) -> float:
    """Rohspalt aus den value-Ausgaengen (value = 2 V - 1): V_m + V_o - 1 = (raw + other_raw) / 2."""
    if raw is None or other_raw is None:
        return float("nan")
    return (float(raw) + float(other_raw)) / 2.0


def kendall_tau_b(a, b) -> float:
    """Kendall-tau-b (Bindungen korrigiert); NaN bei weniger als 2 Werten oder konstanter Reihe."""
    a = np.asarray(a, dtype=float)
    b = np.asarray(b, dtype=float)
    n = len(a)
    if n < 2:
        return float("nan")
    da = np.sign(a[:, None] - a[None, :])
    db = np.sign(b[:, None] - b[None, :])
    iu = np.triu_indices(n, 1)
    x, y = da[iu], db[iu]
    conc_minus_disc = float((x * y).sum())
    n1 = float((x != 0).sum())
    n2 = float((y != 0).sum())
    if n1 == 0 or n2 == 0:
        return float("nan")
    return conc_minus_disc / float(np.sqrt(n1 * n2))


def rank_summary(v_one, v_two) -> dict:
    """Rangvergleich der Kinder einer Wurzel (Werte aus Sicht des Wurzelziehenden, groesser = besser)."""
    v1 = np.asarray(v_one, dtype=float)
    v2 = np.asarray(v_two, dtype=float)
    i1, i2 = int(np.argmax(v1)), int(np.argmax(v2))
    tie1 = int((v1 == v1[i1]).sum()) > 1
    tie2 = int((v2 == v2[i2]).sum()) > 1
    return {"tau": kendall_tau_b(v1, v2), "top_differs": float(i1 != i2), "i_one": i1, "i_two": i2,
            "tie": bool(tie1 or tie2),
            "regret_two": float(v2.max() - v2[i1]),   # Zwei-Pass-Wert, der beim Einpass-Zug verloren geht
            "regret_one": float(v1.max() - v1[i2])}


def games_index(game_ids):
    uniq, inv = np.unique(np.asarray(game_ids), return_inverse=True)
    return uniq, inv


def boot_stat(game_ids, cols: np.ndarray, func, n_boot: int = BOOT_N, seed: int = BOOT_SEED) -> dict:
    """Bootstrap ueber Partien aus Summenstatistiken. `cols` (n x k): je Zeile die additiven Beitraege,
    `func(summen)` mit `summen` (m x k) -> (m,). Punktwert aus der Gesamtsumme."""
    cols = np.asarray(cols, dtype=float)
    n = len(cols)
    out = {"n": int(n)}
    if n == 0:
        out.update(value=None, lo=None, hi=None, n_games=0)
        return out
    uniq, inv = games_index(game_ids)
    s = np.zeros((len(uniq), cols.shape[1]))
    np.add.at(s, inv, cols)
    point = float(func(s.sum(0)[None, :])[0])
    rng = np.random.default_rng(seed)
    idx = rng.integers(0, len(uniq), size=(n_boot, len(uniq)))
    boots = func(s[idx].sum(axis=1))
    boots = boots[np.isfinite(boots)]
    out.update(value=point, lo=float(np.percentile(boots, 2.5)) if len(boots) else None,
               hi=float(np.percentile(boots, 97.5)) if len(boots) else None, n_games=int(len(uniq)))
    return out


def boot_mean(game_ids, values) -> dict:
    v = np.asarray(values, dtype=float)
    ok = np.isfinite(v)
    g = np.asarray(game_ids)[ok]
    return boot_stat(g, np.stack([v[ok], np.ones(ok.sum())], axis=1), lambda s: s[:, 0] / s[:, 1])


def _corr(s):
    n, sx, sy, sxx, syy, sxy = s[:, 5], s[:, 0], s[:, 1], s[:, 2], s[:, 3], s[:, 4]
    cov = sxy - sx * sy / n
    vx = sxx - sx * sx / n
    vy = syy - sy * sy / n
    with np.errstate(divide="ignore", invalid="ignore"):
        return cov / np.sqrt(vx * vy)


def boot_corr(game_ids, x, y) -> dict:
    x = np.asarray(x, dtype=float)
    y = np.asarray(y, dtype=float)
    ok = np.isfinite(x) & np.isfinite(y)
    x, y, g = x[ok], y[ok], np.asarray(game_ids)[ok]
    return boot_stat(g, np.stack([x, y, x * x, y * y, x * y, np.ones(len(x))], axis=1), _corr)


def boot_r2(game_ids, X: np.ndarray, y: np.ndarray) -> dict:
    """R^2 der linearen Regression y ~ 1 + X, per Normalgleichungen aus Summen je Partie (Bootstrap ueber Partien)."""
    X = np.asarray(X, dtype=float)
    y = np.asarray(y, dtype=float)
    ok = np.isfinite(y) & np.isfinite(X).all(axis=1)
    X, y, g = X[ok], y[ok], np.asarray(game_ids)[ok]
    k = X.shape[1] + 1
    Z = np.concatenate([np.ones((len(y), 1)), X], axis=1)
    uniq, inv = games_index(g)
    xtx = np.zeros((len(uniq), k * k))
    xty = np.zeros((len(uniq), k))
    yy = np.zeros(len(uniq))
    cnt = np.zeros(len(uniq))
    np.add.at(xtx, inv, (Z[:, :, None] * Z[:, None, :]).reshape(len(y), -1))
    np.add.at(xty, inv, Z * y[:, None])
    np.add.at(yy, inv, y * y)
    np.add.at(cnt, inv, 1.0)

    def r2(a, b, c, n):
        A = a.reshape(k, k)
        beta = np.linalg.lstsq(A, b, rcond=None)[0]
        sse = c - beta @ b
        sy = b[0]
        sst = c - sy * sy / n
        return 1.0 - sse / sst if sst > 0 else float("nan")

    out = {"n": int(len(y)), "n_games": int(len(uniq))}
    if len(y) <= k:
        out.update(value=None, lo=None, hi=None)
        return out
    out["value"] = float(r2(xtx.sum(0), xty.sum(0), yy.sum(), cnt.sum()))
    rng = np.random.default_rng(BOOT_SEED)
    idx = rng.integers(0, len(uniq), size=(BOOT_N, len(uniq)))
    vals = []
    for row in idx:
        vals.append(r2(xtx[row].sum(0), xty[row].sum(0), yy[row].sum(), cnt[row].sum()))
    vals = np.asarray(vals)
    vals = vals[np.isfinite(vals)]
    out.update(lo=float(np.percentile(vals, 2.5)), hi=float(np.percentile(vals, 97.5)))
    return out


def feature_vector(feat: dict, root_player: int | None) -> list:
    """Spielgroessen aus Sicht des am Zug stehenden Spielers des Zustands (`feat` von `leaf_state_features`)."""
    m, o = feat["mover"], feat["other"]
    return [float(feat["marker_available"]), float(m["holds_marker"]), float(o["holds_marker"]),
            float(feat["tiles_left"]), float(m["floor_tiles"]), float(o["floor_tiles"]),
            float(m["score"] - o["score"]), float(m["lines_nonempty"]), float(o["lines_nonempty"]),
            float(m["lines_complete"]), float(o["lines_complete"]),
            float(1.0 if root_player is None or feat["cp"] == root_player else 0.0)]


# ---------------------------------------------------------------- Lauf

def load_positions(args) -> tuple[list[dict], dict]:
    """Dieselbe Auswahl wie par.12a (`select_positions`, gleiche Argumente) und Beleg gegen das Artefakt."""
    ref = json.load(open(args.par12a_artifact, encoding="utf-8"))["stellungen"]
    positions: list[dict] = []
    stats: dict = {}
    for net_seed in [int(x) for x in args.net_seeds.split(",")]:
        pos, st = sp.select_positions(args.data_dir, net_seed, 120, 3, None, progress=lambda *a, **k: None)
        for i, p in enumerate(pos):
            p["pos_index"] = i
        stats[f"s{net_seed}"] = st
        positions.extend(pos)
    key = lambda d: (d["net_seed"], d["game_id"], d["round"], d["mover"], d["winner"], d["n_valid_actions"])  # noqa: E731
    mine = [key(p) for p in positions]
    theirs = [key(r) for r in ref]
    proof = {"n_mine": len(mine), "n_par12a": len(theirs), "identical_ordered": mine == theirs,
             "identical_as_sets": sorted(map(str, mine)) == sorted(map(str, theirs))}
    if args.require_same_positions and not proof["identical_ordered"]:
        raise SystemExit(f"Stellungen weichen von par.12a ab: {proof}")
    return positions, {"selection_stats": stats, "equality_with_par12a": proof, "par12a_rows": ref}


def read_leaf_reports(mr, positions, model_for, spec_for, threads, chunk, t_all) -> list[dict]:
    out: list[dict] = []
    t0 = time.time()
    by_seed: dict[int, list[int]] = {}
    for i, p in enumerate(positions):
        by_seed.setdefault(p["net_seed"], []).append(i)
    res: dict[int, dict] = {}
    for net_seed, idxs in by_seed.items():
        for j in range(0, len(idxs), chunk):
            part = idxs[j:j + chunk]
            seeds = [SEED_BASE + p_idx for p_idx in part]
            reps = mr.net_leaf_children_states_json_batch(
                [positions[i]["state_json"] for i in part], model_for(net_seed), seeds, spec_for(net_seed), threads)
            for i, r in zip(part, reps):
                res[i] = json.loads(r)
            print(f"[leaf s{net_seed}] {len(res)}/{len(positions)} Wurzeln, {time.time() - t0:.1f} s "
                  f"(gesamt {time.time() - t_all:.1f} s)", flush=True)
    out = [res[i] for i in range(len(positions))]
    return out


def build_tables(positions, reports, round_scale_for) -> dict:
    """Flache Zustandsliste (Wurzeln und Kinder) und Wurzelliste aus den Berichten."""
    states: list[dict] = []
    roots: list[dict] = []
    errors = 0
    for pi, (p, rep) in enumerate(zip(positions, reports)):
        if "error" in rep:
            errors += 1
            continue
        game = f"{p['net_seed']}:{p['game_id']}"
        rp = rep["mover"]
        root_feat = feature_vector(rep["feat"], None)
        states.append({"cls": "root", "game": game, "root": pi, "round": rep["round"], "phase": "Drafting/none",
                       "g": gap_leaf(rep["two"]["leaf_value"]), "g_one": gap_leaf(rep["one"]["leaf_value"]),
                       "g_raw": gap_raw(rep["two"]["raw_value"], rep["two"]["other_raw_value"]),
                       "scale": round_scale_for(p["net_seed"])[rep["round"] - 1], "feat": root_feat})
        kids = []
        for c in rep["children"]:
            if not c.get("ok"):
                continue
            f = c["feat"]
            cls = "child_chance" if c["chance_edge"] else "child"
            st = {"cls": cls, "game": game, "root": pi, "round": f["round"], "phase": f"{f['phase']}/{f['sub']}",
                  "g": gap_leaf(c["two"]["leaf_value"]), "g_one": gap_leaf(c["one"]["leaf_value"]),
                  "g_raw": gap_raw(c["two"]["raw_value"], c["two"]["other_raw_value"]),
                  "scale": round_scale_for(p["net_seed"])[min(max(f["round"], 1), 5) - 1],
                  "feat": feature_vector(f, rp), "action_id": c["action_id"],
                  "v_one": c["one"]["leaf_value"][rp], "v_two": c["two"]["leaf_value"][rp], "kind": c["kind"]}
            states.append(st)
            kids.append(st)
        roots.append({"pi": pi, "game": game, "net_seed": p["net_seed"], "round": rep["round"], "mover": rp,
                      "n_actions": rep["n_actions"], "kids": [k for k in kids if k["cls"] == "child"],
                      "n_kids_all": len(kids)})
    return {"states": states, "roots": roots, "report_errors": errors}


def decile(a):
    a = np.asarray(a, dtype=float)
    return {q: float(np.percentile(a, q)) for q in (5, 25, 50, 75, 95)} if len(a) else {}


def analyze(tables, par12a_rows) -> dict:
    states, roots = tables["states"], tables["roots"]
    res: dict = {"n_states": len(states), "n_roots": len(roots), "report_errors": tables["report_errors"]}

    # ---------------- M1: Verteilung des Spalts je Klasse, Runde, Phase
    m1: dict = {"je_klasse_runde": {}, "je_klasse_phase": {}, "gesamt": {}, "sanity": {}}
    for cls in ("root", "child", "child_chance"):
        sel = [s for s in states if s["cls"] == cls]
        if not sel:
            continue
        g = np.array([s["g"] for s in sel])
        games = [s["game"] for s in sel]
        m1["gesamt"][cls] = {"mean_g": boot_mean(games, g), "sd_g": float(g.std(ddof=1)), "quantile_g": decile(g),
                             "mean_g_raw": boot_mean(games, [s["g_raw"] for s in sel]),
                             "mean_g_einpass_blatt": float(np.mean([s["g_one"] for s in sel]))}
        for rd in ROUNDS:
            sub = [s for s in sel if s["round"] == rd]
            if sub:
                gg = np.array([s["g"] for s in sub])
                m1["je_klasse_runde"][f"{cls}_R{rd}"] = {
                    "mean_g": boot_mean([s["game"] for s in sub], gg), "sd_g": float(gg.std(ddof=1)) if len(gg) > 1 else None,
                    "quantile_g": decile(gg)}
        for ph in sorted({s["phase"] for s in sel}):
            sub = [s for s in sel if s["phase"] == ph]
            gg = np.array([s["g"] for s in sub])
            m1["je_klasse_phase"][f"{cls}_{ph}"] = {
                "mean_g": boot_mean([s["game"] for s in sub], gg), "sd_g": float(gg.std(ddof=1)) if len(gg) > 1 else None}
    # Gleichheit des Spalts mit s_r * Rohspalt (Skala) und Einpass-Blattsumme (Nullsumme bis auf Klemmung)
    ok = [s for s in states if np.isfinite(s["g_raw"])]
    d_scale = np.array([s["g"] - s["scale"] * s["g_raw"] for s in ok])
    m1["sanity"] = {"n": len(ok), "max_abs_g_minus_scale_times_raw": float(np.abs(d_scale).max()),
                    "share_abs_over_1e-6": float((np.abs(d_scale) > 1e-6).mean()),
                    "max_abs_einpass_summe_minus_1": float(np.abs([s["g_one"] for s in states]).max())}
    res["M1"] = m1

    # Zerlegung (nur Klasse child): SS um den Gesamtmittelwert = Runde + zwischen Wurzeln + innerhalb Wurzel
    dec: dict = {}
    for cls in ("child", "root"):
        sel = [s for s in states if s["cls"] == cls]
        if len(sel) < 3:
            continue
        g = np.array([s["g"] for s in sel])
        rnd = np.array([s["round"] for s in sel])
        rm = {r: g[rnd == r].mean() for r in set(rnd.tolist())}
        rest = g - np.array([rm[r] for r in rnd])
        roots_id = np.array([s["root"] for s in sel])
        games = [s["game"] for s in sel]
        mean_all = g.mean()
        ss_round = (np.array([rm[r] for r in rnd]) - mean_all) ** 2
        ss_rest = rest ** 2
        entry = {"n_states": len(sel), "round_means": {str(r): float(v) for r, v in sorted(rm.items())},
                 "sd_total": float(g.std(ddof=1)), "sd_of_round_means_weighted": float(np.sqrt(ss_round.mean())),
                 "sd_rest": float(np.sqrt(ss_rest.mean()))}
        if cls == "child":
            root_mean = {}
            for r in np.unique(roots_id):
                root_mean[r] = rest[roots_id == r].mean()
            within = rest - np.array([root_mean[r] for r in roots_id])
            between = np.array([root_mean[r] for r in roots_id])
            ss_within, ss_between = within ** 2, between ** 2
            tot = (g - mean_all) ** 2
            entry["sd_between_roots"] = float(np.sqrt(ss_between.mean()))
            entry["sd_within_root"] = float(np.sqrt(ss_within.mean()))
            ratio = lambda s: s[:, 0] / s[:, 1]  # noqa: E731
            entry["share_round"] = boot_stat(games, np.stack([ss_round, tot], axis=1), ratio)
            entry["share_between_roots"] = boot_stat(games, np.stack([ss_between, tot], axis=1), ratio)
            entry["share_within_root"] = boot_stat(games, np.stack([ss_within, tot], axis=1), ratio)
        dec[cls] = entry
    res["M1_zerlegung"] = dec

    # ---------------- M2: Rangwirkung je Wurzel (nur Kinder ohne chance_edge, >= 2)
    rows = []
    for r in roots:
        k = r["kids"]
        if len(k) < 2:
            continue
        v1 = [c["v_one"] for c in k]
        v2 = [c["v_two"] for c in k]
        rs = rank_summary(v1, v2)
        within_g = np.std([c["g"] for c in k], ddof=1)
        rows.append({**{x: r[x] for x in ("pi", "game", "net_seed", "round", "mover", "n_actions")}, **rs,
                     "n_kids": len(k), "sd_g_within": float(within_g), "sd_v_two_within": float(np.std(v2, ddof=1)),
                     "sd_v_one_within": float(np.std(v1, ddof=1)), "ids": [c["action_id"] for c in k]})
    m2: dict = {"n_roots_ranked": len(rows), "je_runde": {}}
    for scope, sub in [("alle", rows)] + [(f"R{rd}", [x for x in rows if x["round"] == rd]) for rd in ROUNDS]:
        if not sub:
            continue
        games = [x["game"] for x in sub]
        m2["je_runde"][scope] = {
            "n_roots": len(sub), "tau_b_mean": boot_mean(games, [x["tau"] for x in sub]),
            "share_top_differs": boot_mean(games, [x["top_differs"] for x in sub]),
            "share_tie_in_top": float(np.mean([x["tie"] for x in sub])),
            "regret_two_pass_value_mean": boot_mean(games, [x["regret_two"] for x in sub]),
            "regret_one_pass_value_mean": boot_mean(games, [x["regret_one"] for x in sub]),
            "median_n_kids": float(np.median([x["n_kids"] for x in sub])),
            "mean_sd_g_within_root": float(np.mean([x["sd_g_within"] for x in sub])),
            "mean_sd_v_two_within_root": float(np.mean([x["sd_v_two_within"] for x in sub])),
            "mean_sd_v_one_within_root": float(np.mean([x["sd_v_one_within"] for x in sub])),
            "sd_g_within_over_sd_v_one_within_median": float(np.median(
                [x["sd_g_within"] / x["sd_v_one_within"] for x in sub if x["sd_v_one_within"] > 0]))}
    # beschreibend: Passung zu den in par.12a gewaehlten Zuegen von E400/Z400
    desc = {"n": 0, "chosen_missing": 0}
    hit = {"e400_vs_one": [], "z400_vs_two": [], "e400_vs_two": [], "z400_vs_one": []}
    rk = {"e400_under_one": [], "z400_under_two": [], "e400_under_two": [], "z400_under_one": []}
    games_d = []
    by_pi = {x["pi"]: x for x in rows}
    for pi, x in by_pi.items():
        ref = par12a_rows[pi]["arms"] if pi < len(par12a_rows) else None
        # pi ist der Index in `positions`; die par.12a-Zeilen haben dieselbe Reihenfolge (Beleg in equality_with_par12a)
        if not ref or not ref.get("E400") or not ref.get("Z400"):
            desc["chosen_missing"] += 1
            continue
        k = next(r for r in roots if r["pi"] == pi)["kids"]
        ids = [c["action_id"] for c in k]
        v1 = np.array([c["v_one"] for c in k])
        v2 = np.array([c["v_two"] for c in k])
        i_one, i_two = int(np.argmax(v1)), int(np.argmax(v2))
        e, z = ref["E400"]["chosen_id"], ref["Z400"]["chosen_id"]
        if e not in ids or z not in ids:
            desc["chosen_missing"] += 1
            continue
        ie, iz = ids.index(e), ids.index(z)
        desc["n"] += 1
        games_d.append(x["game"])
        hit["e400_vs_one"].append(float(ids[i_one] == e))
        hit["z400_vs_two"].append(float(ids[i_two] == z))
        hit["e400_vs_two"].append(float(ids[i_two] == e))
        hit["z400_vs_one"].append(float(ids[i_one] == z))
        pct = lambda v, i: float((v < v[i]).sum() + 0.5 * ((v == v[i]).sum() - 1)) / max(len(v) - 1, 1)  # noqa: E731
        rk["e400_under_one"].append(pct(v1, ie))
        rk["z400_under_two"].append(pct(v2, iz))
        rk["e400_under_two"].append(pct(v2, ie))
        rk["z400_under_one"].append(pct(v1, iz))
    desc["top1_uebereinstimmung_blatt_gegen_suchzug"] = {k: boot_mean(games_d, v) for k, v in hit.items()}
    desc["rang_perzentil_des_suchzugs_unter_blattwert"] = {k: boot_mean(games_d, v) for k, v in rk.items()}
    desc["einheit"] = ("Anteil Wurzeln (top1); Perzentil 0..1 des gewaehlten Kindes unter den Kindern der Wurzel "
                       "(1 = bester); Blattwert = ein Netzaufruf je Kind, die Suche dagegen 565 Sims tief")
    m2["suchzug_passung"] = desc
    res["M2"] = m2
    res["_rows_m2"] = [{k: v for k, v in x.items() if k != "ids"} for x in rows]

    # ---------------- M3: Rest gegen Spielgroessen
    m3: dict = {"features": FEATURES, "globaler_rest": {}, "innerhalb_wurzel": {}}
    for cls in ("root", "child"):
        sel = [s for s in states if s["cls"] == cls]
        if len(sel) < 20:
            continue
        g = np.array([s["g"] for s in sel])
        rnd = np.array([s["round"] for s in sel])
        rest = g.copy()
        for r in set(rnd.tolist()):
            rest[rnd == r] -= g[rnd == r].mean()
        X = np.array([s["feat"] for s in sel])
        games = [s["game"] for s in sel]
        m3["globaler_rest"][cls] = {
            "n_states": len(sel),
            "corr": {f: boot_corr(games, X[:, j], rest) for j, f in enumerate(FEATURES) if X[:, j].std() > 0},
            "r2_alle_merkmale": boot_r2(games, X[:, [j for j in range(X.shape[1]) if X[:, j].std() > 0]], rest)}
    kid_states = [s for s in states if s["cls"] == "child"]
    if kid_states:
        roots_id = np.array([s["root"] for s in kid_states])
        g = np.array([s["g"] for s in kid_states])
        X = np.array([s["feat"] for s in kid_states])
        gc = g.copy()
        Xc = X.copy()
        for r in np.unique(roots_id):
            m = roots_id == r
            gc[m] -= g[m].mean()
            Xc[m] -= X[m].mean(axis=0)
        games = [s["game"] for s in kid_states]
        keep = [j for j in range(X.shape[1]) if Xc[:, j].std() > 1e-12]
        m3["innerhalb_wurzel"] = {
            "n_states": len(kid_states), "n_roots": int(len(np.unique(roots_id))),
            "corr": {FEATURES[j]: boot_corr(games, Xc[:, j], gc) for j in keep},
            "r2_alle_merkmale": boot_r2(games, Xc[:, keep], gc),
            "merkmale_ohne_streuung_innerhalb_wurzel": [FEATURES[j] for j in range(X.shape[1]) if j not in keep]}
    res["M3"] = m3
    return res


def verify_against_heads(mr, positions, reports, model_for, n_per_seed: int) -> dict:
    """Gleichheitsbeleg: die rohen Netzwerte des Blatt-Einstiegs gleich `net_heads_states_json_batch` (Wurzel und
    geflippte Wurzel), auf den ersten `n_per_seed` Wurzeln je Netz-Seed."""
    diffs_m, diffs_o, n = [], [], 0
    for net_seed in sorted({p["net_seed"] for p in positions}):
        idxs = [i for i, p in enumerate(positions) if p["net_seed"] == net_seed][:n_per_seed]
        sj, flipped = [], []
        for i in idxs:
            d = json.loads(positions[i]["state_json"])
            sj.append(json.dumps(d))
            d["current_player"] = 1 - d["current_player"]
            flipped.append(json.dumps(d))
        a = mr.net_heads_states_json_batch(sj, model_for(net_seed))
        b = mr.net_heads_states_json_batch(flipped, model_for(net_seed))
        for i, ra, rb in zip(idxs, a, b):
            rep = reports[i]
            if "error" in rep or rep["two"]["raw_value"] is None:
                continue
            diffs_m.append(abs(rep["two"]["raw_value"] - ra[1]))
            diffs_o.append(abs(rep["two"]["other_raw_value"] - rb[1]))
            n += 1
    return {"n_roots": n, "max_abs_diff_mover_raw": float(max(diffs_m)) if diffs_m else None,
            "max_abs_diff_other_raw": float(max(diffs_o)) if diffs_o else None,
            "quelle": "net_heads_states_json_batch (Mover-Zustand und Zustand mit current_player gespiegelt)"}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--models-dir", default="models")
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--net-seeds", default="1,2")
    ap.add_argument("--par12a-artifact", default="evaluations/artifacts/single_pass_target_quality_main.json")
    ap.add_argument("--smoke", type=int, default=None, help="nur die ersten N Wurzeln je Netz-Seed")
    ap.add_argument("--threads", type=int, default=0, help="0 = alle Kerne")
    ap.add_argument("--chunk", type=int, default=20)
    ap.add_argument("--verify-n", type=int, default=40)
    ap.add_argument("--no-require-same-positions", dest="require_same_positions", action="store_false")
    ap.add_argument("--note-throttled", action="store_true")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    os.environ.setdefault("MOSAIC_ENTITY_NATIVE", "1")
    stray = sorted(k for k in os.environ if k.startswith("MOSAIC_") and k != "MOSAIC_ENTITY_NATIVE")
    if stray:
        raise SystemExit(f"MOSAIC_*-Variablen gesetzt (Specs sollen allein gelten): {stray}")
    import mosaic_rust as mr

    t_start = time.time()
    cpu_start = time.process_time()
    positions, sel = load_positions(args)
    par12a_rows = sel.pop("par12a_rows")
    print(f"[select] {len(positions)} Stellungen, Gleichheit mit par.12a: {sel['equality_with_par12a']}", flush=True)
    if args.smoke:
        keep, count = [], {}
        for i, p in enumerate(positions):
            count[p["net_seed"]] = count.get(p["net_seed"], 0) + 1
            if count[p["net_seed"]] <= args.smoke:
                keep.append(i)
        positions = [positions[i] for i in keep]
        par12a_rows = [par12a_rows[i] for i in keep]
    model_for = lambda s: os.path.join(args.models_dir, f"alphazero_g2-b87s{s}_leafeu.onnx")  # noqa: E731
    spec_for = lambda s: os.path.join(args.models_dir, f"g2-b90s{s}.spec.json")  # noqa: E731
    scales = {}
    for s in sorted({p["net_seed"] for p in positions}):
        scales[s] = json.load(open(spec_for(s), encoding="utf-8"))["leaf_value_round_scale"]
    t_leaf = time.time()
    reports = read_leaf_reports(mr, positions, model_for, spec_for, args.threads, args.chunk, t_start)
    leaf_wall = time.time() - t_leaf
    proof = verify_against_heads(mr, positions, reports, model_for, args.verify_n)
    print(f"[verify] {proof}", flush=True)
    tables = build_tables(positions, reports, lambda s: scales[s])
    ev = analyze(tables, par12a_rows)
    rows_m2 = ev.pop("_rows_m2")
    wall = time.time() - t_start
    artifact = {
        "prereg": "evaluations/PREREG_entity_g3_experiment_plan.md par.12b Stufe 1",
        "grundmenge": "1.200 Drafting-Stellungen aus g3-Self-Play (selfplay_g2-b90sN-policy), Auswahl wie par.12a; "
                      "Zustaende: Wurzeln und je legale Aktion ein Kind; Bootstrap ueber Partien",
        "einheiten": {"g": "Blattwert-Summe minus 1, P(Sieg)-Skala 0..1", "tau_b": "Kendall-tau-b (-1..1)",
                      "regret": "Wert auf 0..1-Skala, aus Sicht des Wurzelziehenden",
                      "share": "Anteil der Summe der Abweichungsquadrate um den Gesamtmittelwert"},
        "annahmen": {"blattwert": "make_node der Suche (Spec models/g2-b90sN.spec.json inkl. leaf_value_round_scale und "
                                  "Zustands-Korrekturen), Netz alphazero_g2-b87sN_leafeu.onnx, MOSAIC_ENTITY_NATIVE=1",
                     "chance_edges": "Kinder ueber Stapel-/Sammelkanten ohne Netzaufruf der Suche: Klasse child_chance, "
                                     "nicht in M2/M3", "bootstrap": {"n": BOOT_N, "seed": BOOT_SEED, "einheit": "Partie"},
                     "seed_make_node": SEED_BASE, "m3_korrelation": "Pearson auf zentrierten Groessen"},
        "args": vars(args),
        "stellungen_beleg": sel,
        "gleichheitsbeleg_blattwert": proof,
        "ergebnis": ev,
        "m2_je_wurzel": rows_m2,
        "laufzeit": {"wanduhr_s": round(wall, 1), "wanduhr_blattlesen_s": round(leaf_wall, 1),
                     "cpu_s": round(time.process_time() - cpu_start, 1), "threads": args.threads,
                     "s_je_wurzel": round(leaf_wall / max(1, len(positions)), 3), "gebremst": bool(args.note_throttled),
                     "hinweis": "threads 0 = alle Kerne (rayon-Global); cpu_s = process_time dieses Prozesses "
                                "(ohne die Rust-Threads, daher nur Python-Anteil)"},
    }
    os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
    with open(args.out, "w", encoding="utf-8") as fh:
        json.dump(artifact, fh, ensure_ascii=False, indent=1)
    print(f"[fertig] {args.out}, Wanduhr {wall:.1f} s", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
