# -*- coding: utf-8 -*-
"""tools/probes/search_prior_divergence_map.py -- Kartierung der Diskrepanz Suchziel gegen
Netz-Prior, und was Weg-C-Stellen und Ausflug-Abzweigungen davon treffen.

Vorregistriert: `evaluations/PREREG_search_prior_divergence_map.md` (Messgroessen par.3,
Datenbasis par.4, Bau par.5, Leseregel par.6, bestaetigt 2026-12-22).

Rechenbausteine aus `tools/probes/net_search_divergence.py` (KL, Prior, argmax-Menge),
Datenweg wie dort (Val-/Trainings-Cache ueber das Trainings-Manifest, Zeile = Dateistart +
Record-Index, `checkpoint_val_eval.file_row_ranges`, Abnahme root_q und Runde je Zeile).

GRUNDMENGE je Entscheid: Drafting-Records (`state.phase == "drafting"`, ohne Startsetzungen
(`is_start_record`) und ohne Platzwahl der gewuerfelten Platte (`dice_place`)) der HAUPTPARTIEN
(Records ohne `excursion_branch`), mit echter Suche (`root_q`) und mehr als einer legalen
Aktions-ID, Prior definiert. Einheit: Wert je Entscheid. Ausflugs-Records werden nur
gezaehlt: ihr Index in der Runde ist nicht der der Hauptpartie.

INDEX IN DER RUNDE: je Partie in Record-Reihenfolge, 1-basiert, beide Spieler, Ruecksetzen
bei Rundenwechsel (Spiegel von `round_move_index`, engine/src/self_play/game_loop.rs:264-277).
Abnahme an jeder Weg-C-Stelle: rekonstruiertes (Runde, Index, Zug) == `deviation`
(round, index, move); jede Abweichung ist ein Abbruch (par.5a).

Nur lesend. Aufruf (Beispiel, Manifest und Liste der g4-Linie einsetzen):
    python -X utf8 -u tools/probes/search_prior_divergence_map.py \\
        --checkpoint models/alphazero_g3-b31s1.pth --train-manifest <manifest.json> \\
        --window-list <liste.txt> --class-prefix selfplay_g3-b31s1- \\
        --classes policy dice-v2-r1 excursion --sample-per-class 200 \\
        --out evaluations/artifacts/g4_search_prior_divergence_map_s1.json
"""
from __future__ import annotations

import argparse
import json
import math
import os
import sys
import time
from collections import defaultdict
from datetime import datetime
from pathlib import Path

import numpy as np

_ROOT = Path(__file__).resolve().parent.parent.parent
for _p in (_ROOT, _ROOT / "engine" / "py", _ROOT / "tools", _ROOT / "tools" / "probes"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

import net_search_divergence as nsd  # noqa: E402

PREREG = "PREREG_search_prior_divergence_map.md"
BOOTSTRAP_SEED_DEFAULT = 20261222
BOOTSTRAP_DRAWS_DEFAULT = 1000
SAMPLE_SEED_DEFAULT = 20261222
CV_FOLDS = 5
TOP_SHARES = (0.10, 0.20)
WEGC_ROUNDS = (1, 2, 3, 4)
# Spiegel von engine/src/self_play/deviate.rs:118 und :135 (Bezugsmenge (b), par.3 Nr. 2).
DEVIATE_ROUND_MASS = (0.448, 0.280, 0.189, 0.083, 0.0)
DEVIATE_DECAY = (0.1676, 0.1530, 0.1485, 0.1483, 0.2518)
# Spiegel von engine/src/self_play/deviate.rs:84 (MOSAIC_DEVIATE_CANDIDATES Default).
DEVIATE_CANDIDATES = 6
INDEX_BINS = ((1, 5, "i1_5"), (6, 10, "i6_10"), (11, 20, "i11_20"), (21, 10 ** 9, "i21p"))
LEGAL_BINS = ((2, 2, "l2"), (3, 5, "l3_5"), (6, 10, "l6_10"), (11, 20, "l11_20"),
              (21, 10 ** 9, "l21p"))
CAND_BINS = ((1, 1, "c1"), (2, 5, "c2_5"), (6, 10 ** 9, "c6"))


# ---------------------------------------------------------------------------
# Reine Bausteine (ohne torch, Unit-Tests in tools/tests/test_search_prior_divergence_map.py)
# ---------------------------------------------------------------------------

def bin_of(v: int, bins) -> str:
    for lo, hi, name in bins:
        if lo <= v <= hi:
            return name
    return "other"


def is_start_record(rec: dict) -> bool:
    """Startsetzung wie `engine/py/corpus_build.py:626` (`is_start` an einer Policy-Aktion).
    Die Phase allein trennt nicht: der Start-Record wird vor dem Anwenden geschnitten und
    traegt "drafting"; `start_by_search` steht nur an GESUCHTEN Setzungen
    (`engine/src/self_play/start_placement_step.rs:264`), die Handregel-Seite traegt keins."""
    if "start_by_search" in rec:
        return True
    pol = rec.get("policy")
    return isinstance(pol, list) and any(
        isinstance(pe, dict) and isinstance(pe.get("action"), dict) and pe["action"].get("is_start")
        for pe in pol)


def is_drafting_record(rec: dict) -> bool:
    st = rec.get("state")
    return isinstance(st, dict) and st.get("phase") == "drafting" and not is_start_record(rec)


def annotate_games(records: list) -> tuple[list, dict]:
    """Je Record: None (kein Drafting-Entscheid der Hauptpartie) oder dict mit game, round,
    index, move, wegc_site, branch_site. Dazu Zaehler und die Abnahme an den Weg-C-Stellen."""
    out: list = [None] * len(records)
    counts: dict = defaultdict(int)
    per_game: dict = defaultdict(list)
    for i, r in enumerate(records):
        per_game[r.get("game_id")].append(i)
    for g, (gid, idx) in enumerate(per_game.items()):
        if any("excursion_branch" in records[i] for i in idx):
            counts["excursion_records"] += len(idx)
            continue
        counts["main_games"] += 1
        move, cur_round, ridx = 0, None, 0
        for i in idx:
            r = records[i]
            if not is_drafting_record(r):
                counts["non_drafting_records"] += 1
                continue
            # Platzwahl der gewuerfelten Platte: liegt INNERHALB des Schleifenschritts des
            # Ausloesers (`engine/src/self_play/dome_dice.rs:610-616`, beruehrt `move_number`
            # nicht), ist also kein eigener Index und keine moegliche Weg-C-Stelle.
            if r.get("dice_place"):
                counts["dice_place_records"] += 1
                continue
            rnd = int(r["state"].get("round", 0))
            move += 1
            if rnd != cur_round:
                cur_round, ridx = rnd, 0
            ridx += 1
            dev = r.get("deviation") if isinstance(r.get("deviation"), dict) else None
            site = bool(dev and dev.get("source") == "wegc" and dev.get("rel") == 0)
            if site:
                counts["wegc_sites"] += 1
                ok = (int(dev.get("round", -1)) == rnd and int(dev.get("index", -1)) == ridx
                      and int(dev.get("move", -1)) == move)
                counts["wegc_site_index_ok" if ok else "wegc_site_index_mismatch"] += 1
            out[i] = {"game": g, "round": rnd, "index": ridx, "move": move, "wegc_site": site,
                      "branch_site": bool(r.get("excursion_branch_site"))}
    return out, dict(counts)


def wegc_draw_weight(rnd: int, index: int) -> float:
    """Wahrscheinlichkeit, dass `deviation_site` (deviate.rs:216-230) mit deviate_prob 1
    genau (Runde, Index) zieht: Masse der Runde mal geometrisch P(X = index)."""
    if rnd < 1 or rnd > 5 or index < 1:
        return 0.0
    total = sum(m for m in DEVIATE_ROUND_MASS if m > 0)
    m = DEVIATE_ROUND_MASS[rnd - 1]
    if m <= 0:
        return 0.0
    lam = DEVIATE_DECAY[rnd - 1]
    return (m / total) * (1.0 - math.exp(-lam)) * math.exp(-lam * (index - 1))


def deviation_candidates(n_valid_actions: int) -> int:
    """Kandidatenzahl wie die Logzeile (game_loop.rs:467-478): min(max(6,2), Pool), Pool =
    legale Aktionen ohne den Suchzug (ohne die Wuerfel-Zusammenfassung)."""
    return min(max(DEVIATE_CANDIDATES, 2), max(n_valid_actions - 1, 0))


def entropy(q: np.ndarray, legal: np.ndarray) -> float:
    ql = q[legal]
    nz = ql > 0
    return float(-np.sum(ql[nz] * np.log(ql[nz])))


def boot_ratio(num: np.ndarray, num_n: np.ndarray, den: np.ndarray, den_n: np.ndarray,
               draws: np.ndarray) -> dict:
    """(Summe num / Summe num_n) / (Summe den / Summe den_n), Datei-Block-Bootstrap.
    Alle Eingaben je Datei (Laenge F); draws B x F."""
    def ratio(a, an, b, bn):
        with np.errstate(divide="ignore", invalid="ignore"):
            return (a / an) / (b / bn)
    point = float(ratio(num.sum(), num_n.sum(), den.sum(), den_n.sum())) \
        if num_n.sum() > 0 and den_n.sum() > 0 and den.sum() > 0 else None
    b = ratio(num[draws].sum(1), num_n[draws].sum(1), den[draws].sum(1), den_n[draws].sum(1))
    b = b[np.isfinite(b)]
    ci = [float(np.percentile(b, 2.5)), float(np.percentile(b, 97.5))] if b.size else None
    return {"value": point, "ci95": ci, "n_draws_valid": int(b.size)}


def kl_moment_ratio(s1: np.ndarray, s2: np.ndarray, n: np.ndarray, draws: np.ndarray) -> dict:
    """A_kl = E[KL^2] / E[KL]^2 (Ziehung proportional zur KL), Datei-Block-Bootstrap."""
    def f(a1, a2, an):
        with np.errstate(divide="ignore", invalid="ignore"):
            return (a2 / an) / (a1 / an) ** 2
    point = float(f(s1.sum(), s2.sum(), n.sum())) if n.sum() > 0 and s1.sum() > 0 else None
    b = f(s1[draws].sum(1), s2[draws].sum(1), n[draws].sum(1))
    b = b[np.isfinite(b)]
    ci = [float(np.percentile(b, 2.5)), float(np.percentile(b, 97.5))] if b.size else None
    return {"value": point, "ci95": ci}


def top_share_weighted(kl_desc: np.ndarray, w: np.ndarray, share: float) -> float:
    """Anteil der KL-Masse in den oberen `share` der Entscheide; kl_desc absteigend sortiert,
    w = Gewicht je Zeile (Bootstrap-Vielfachheit). Lineare Teilung der Grenzzeile."""
    cw = np.cumsum(w)
    tot_w = cw[-1]
    tot_m = float(np.sum(w * kl_desc))
    if tot_w <= 0 or tot_m <= 0:
        return float("nan")
    cut = share * tot_w
    k = int(np.searchsorted(cw, cut))
    mass = float(np.sum((w * kl_desc)[:k]))
    prev = cw[k - 1] if k > 0 else 0.0
    if k < len(kl_desc):
        mass += (cut - prev) * kl_desc[k]
    return mass / tot_m


def gini(x: np.ndarray) -> float:
    x = np.sort(np.asarray(x, dtype=np.float64))
    n = x.size
    if n == 0 or x.sum() <= 0:
        return float("nan")
    return float((2.0 * np.sum(np.arange(1, n + 1) * x) / (n * x.sum())) - (n + 1.0) / n)


def weighted_auc(group: np.ndarray, n_groups: int, label: np.ndarray, w: np.ndarray) -> float:
    """AUC (Mann-Whitney, Gleichstaende halb) mit Zeilengewichten. group = Rang der
    eindeutigen Scores (aufsteigend, aus np.unique(..., return_inverse=True))."""
    pos = np.bincount(group, weights=w * label, minlength=n_groups)
    neg = np.bincount(group, weights=w * (1.0 - label), minlength=n_groups)
    tp, tn = pos.sum(), neg.sum()
    if tp <= 0 or tn <= 0:
        return float("nan")
    below = np.cumsum(neg) - neg
    return float(np.sum(pos * (below + 0.5 * neg)) / (tp * tn))


def fit_logistic(x: np.ndarray, y: np.ndarray, l2: float = 1e-4, iters: int = 30) -> np.ndarray:
    """Logistische Regression per Newton (IRLS), Achsenabschnitt in Spalte 0 von x."""
    beta = np.zeros(x.shape[1])
    for _ in range(iters):
        z = np.clip(x @ beta, -30, 30)
        p = 1.0 / (1.0 + np.exp(-z))
        g = x.T @ (p - y) + l2 * beta
        h = (x * (p * (1 - p))[:, None]).T @ x + l2 * np.eye(x.shape[1])
        step = np.linalg.solve(h, g)
        beta -= step
        if np.max(np.abs(step)) < 1e-8:
            break
    return beta


def design_matrix(cols: dict, mean=None, std=None):
    """Merkmale vor der Suche (par.3 Nr. 4): log Zahl legaler IDs, Index, Entropie und
    Maximum des Priors standardisiert, Runde als Indikator (R1 Bezug)."""
    num = np.column_stack([np.log(cols["n_legal"]), cols["index"], cols["prior_entropy"],
                           cols["prior_max"]]).astype(np.float64)
    if mean is None:
        mean, std = num.mean(0), num.std(0)
        std = np.where(std > 0, std, 1.0)
    num = (num - mean) / std
    rd = np.column_stack([(cols["round"] == r).astype(np.float64) for r in (2, 3, 4, 5)])
    return np.column_stack([np.ones(len(num)), num, rd]), mean, std


# ---------------------------------------------------------------------------
# Auswertung (ohne torch): aus Spalten je Klasse
# ---------------------------------------------------------------------------

def _boot_mean(vals, fidx, nf, draws):
    return nsd.bootstrap_mean(np.asarray(vals, np.float64), np.asarray(fidx, np.int64), nf, draws)


def landscape(c: dict, nf: int, draws: np.ndarray) -> dict:
    """par.3 Nr. 1: KL und 'nicht Favorit' je Runde x Index-Stufe und Runde x Legal-Stufe."""
    out = {}
    for key, binfn in (("by_round_index", lambda i: bin_of(int(c["index"][i]), INDEX_BINS)),
                       ("by_round_legal", lambda i: bin_of(int(c["n_legal"][i]), LEGAL_BINS))):
        cells = defaultdict(list)
        for i in range(len(c["kl"])):
            cells[(int(c["round"][i]), binfn(i))].append(i)
            cells[(int(c["round"][i]), "all")].append(i)
        blk = {}
        for (rnd, b), ii in sorted(cells.items()):
            ii = np.asarray(ii)
            kl = c["kl"][ii]
            mm = c["mismatch"][ii]
            fi = c["file"][ii]
            blk[f"R{rnd}/{b}"] = {
                "n": int(ii.size),
                "kl_mean": _boot_mean(kl, fi, nf, draws),
                "kl_quantiles": nsd.quantiles(kl.tolist()),
                "not_favorite": _boot_mean(mm.astype(np.float64), fi, nf, draws),
            }
        out[key] = blk
    return out


def concentration(c: dict, mask: np.ndarray, nf: int, draws: np.ndarray) -> dict:
    kl = c["kl"][mask]
    fi = c["file"][mask]
    if kl.size == 0:
        return {"n": 0}
    order = np.argsort(-kl, kind="stable")
    kl_d, fi_d = kl[order], fi[order]
    out = {"n": int(kl.size), "gini": gini(kl)}
    for s in TOP_SHARES:
        point = top_share_weighted(kl_d, np.ones_like(kl_d), s)
        bs = []
        for d in draws:
            mult = np.bincount(d, minlength=nf).astype(np.float64)
            bs.append(top_share_weighted(kl_d, mult[fi_d], s))
        bs = np.asarray(bs)
        bs = bs[np.isfinite(bs)]
        out[f"top{int(s * 100)}_mass_share"] = {
            "value": point,
            "ci95": [float(np.percentile(bs, 2.5)), float(np.percentile(bs, 97.5))] if bs.size else None}
    return out


def per_file(vals: np.ndarray, fidx: np.ndarray, nf: int) -> np.ndarray:
    return np.bincount(fidx, weights=vals, minlength=nf)


def enrichment(c: dict, site_key: str, nf: int, draws: np.ndarray) -> dict:
    """par.3 Nr. 2 fuer eine Klasse und eine Stellenart (wegc_site | branch_site), Runden 1-4."""
    base = np.isin(c["round"], WEGC_ROUNDS)
    site = base & c[site_key]
    kl, fi = c["kl"], c["file"]
    one = np.ones_like(kl)
    b_s, b_n = per_file(kl * base, fi, nf), per_file(one * base, fi, nf)
    s_s, s_n = per_file(kl * site, fi, nf), per_file(one * site, fi, nf)
    w = c["wegc_w"] * base
    w_s, w_n = per_file(kl * w, fi, nf), per_file(w, fi, nf)
    b2 = per_file(kl ** 2 * base, fi, nf)
    out = {"n_sites": int(site.sum()), "n_base": int(base.sum()),
           "A_vs_uniform": boot_ratio(s_s, s_n, b_s, b_n, draws),
           "A_wegc_draw_vs_uniform": boot_ratio(w_s, w_n, b_s, b_n, draws),
           "A_vs_wegc_draw": boot_ratio(s_s, s_n, w_s, w_n, draws),
           "A_kl_upper_bound": kl_moment_ratio(b_s, b2, b_n, draws)}
    # A_top10: mittlere KL der oberen 10 % / mittlere KL (Punkt, Grundmenge Runden 1-4)
    kb = kl[base]
    if kb.size:
        thr = np.quantile(kb, 0.90)
        out["A_top10_upper_bound"] = float(kb[kb >= thr].mean() / kb.mean()) if kb.mean() > 0 else None
    # A_kl / A_site gemeinsam gebootstrapt (Leseregel par.6 Nr. 2)
    with np.errstate(divide="ignore", invalid="ignore"):
        def a_kl(d):
            return (b2[d].sum(-1) / b_n[d].sum(-1)) / (b_s[d].sum(-1) / b_n[d].sum(-1)) ** 2

        def a_site(d):
            return (s_s[d].sum(-1) / s_n[d].sum(-1)) / (b_s[d].sum(-1) / b_n[d].sum(-1))
        allf = np.arange(nf)
        pt = float(a_kl(allf) / a_site(allf)) if s_n.sum() > 0 else None
        r = a_kl(draws) / a_site(draws)
    r = r[np.isfinite(r)]
    out["A_kl_over_A_site"] = {"value": pt, "ci95": [float(np.percentile(r, 2.5)),
                                                     float(np.percentile(r, 97.5))] if r.size else None}
    # 'nicht Favorit' an den Stellen
    mm = c["mismatch"][site].astype(np.float64)
    out["not_favorite_at_sites"] = _boot_mean(mm, fi[site], nf, draws) if mm.size else None
    # je Runde: mittlere KL an Stellen gegen alle Entscheide derselben Runde
    by_round = {}
    for rnd in WEGC_ROUNDS:
        rb = c["round"] == rnd
        rs = rb & c[site_key]
        by_round[f"R{rnd}"] = {"n_sites": int(rs.sum()),
                               "A_vs_uniform": boot_ratio(per_file(kl * rs, fi, nf), per_file(one * rs, fi, nf),
                                                          per_file(kl * rb, fi, nf), per_file(one * rb, fi, nf),
                                                          draws)}
    out["by_round"] = by_round
    return out


def games_with_mismatch(c: dict) -> dict:
    """Leseregel par.6 Nr. 2: Anteil der Partien mit mindestens einem Entscheid der Runden 1-4,
    an dem der Suchzug nicht der Prior-Favorit ist."""
    games = defaultdict(bool)
    for g, rnd, mm in zip(c["game"], c["round"], c["mismatch"]):
        if rnd in WEGC_ROUNDS:
            games[int(g)] |= bool(mm)
    n = len(games)
    return {"n_games": n, "share": (sum(games.values()) / n) if n else None}


def predictability(c: dict, nf: int, draws: np.ndarray) -> dict:
    """par.3 Nr. 4: AUC der Merkmale vor der Suche fuer 'KL in den oberen 10 % der Klasse'."""
    n = len(c["kl"])
    if n < 100:
        return {"n": n}
    thr = np.quantile(c["kl"], 0.90)
    y = (c["kl"] >= thr).astype(np.float64)
    fi = c["file"]

    def auc_with_ci(score):
        uniq, grp = np.unique(score, return_inverse=True)
        pt = weighted_auc(grp, len(uniq), y, np.ones(n))
        bs = []
        for d in draws:
            mult = np.bincount(d, minlength=nf).astype(np.float64)
            bs.append(weighted_auc(grp, len(uniq), y, mult[fi]))
        bs = np.asarray(bs)
        bs = bs[np.isfinite(bs)]
        return {"auc": pt, "ci95": [float(np.percentile(bs, 2.5)),
                                    float(np.percentile(bs, 97.5))] if bs.size else None}
    out = {"n": n, "target": "KL >= 90-%-Quantil der Klasse", "threshold_kl": float(thr),
           "single": {}}
    for name in ("n_legal", "round", "index", "prior_entropy", "prior_max"):
        a = auc_with_ci(np.asarray(c[name], np.float64))
        a["direction"] = "hoeher = mehr KL" if (a["auc"] or 0.5) >= 0.5 else "niedriger = mehr KL"
        out["single"][name] = a
    # logistische Regression, Faltung = Datei mod 5 (Datei-getrennt), Out-of-fold-Scores
    oof = np.zeros(n)
    for k in range(CV_FOLDS):
        te = (fi % CV_FOLDS) == k
        tr = ~te
        if te.sum() == 0 or tr.sum() == 0:
            continue
        xtr, mu, sd = design_matrix({kk: c[kk][tr] for kk in c})
        xte, _, _ = design_matrix({kk: c[kk][te] for kk in c}, mu, sd)
        beta = fit_logistic(xtr, y[tr])
        oof[te] = xte @ beta
    out["logistic_cv"] = auc_with_ci(oof)
    out["logistic_cv"]["note"] = ("Out-of-fold-Scores einmal gefittet; die CI erfasst die "
                                  "Auswertungs-, nicht die Fit-Streuung")
    return out


def forced_deviations(sites: list, nf: int, draws: np.ndarray) -> dict:
    """par.3 Nr. 3 aus den Records: je Weg-C-Stelle (file, n_valid_actions)."""
    if not sites:
        return {"n_sites": 0}
    fi = np.asarray([s[0] for s in sites], np.int64)
    nv = np.asarray([s[1] for s in sites], np.int64)
    cand = np.asarray([deviation_candidates(int(v)) for v in nv])
    out = {"n_sites": len(sites),
           "only_one_alternative": _boot_mean((nv == 2).astype(np.float64), fi, nf, draws),
           "candidates": {}}
    for lo, hi, name in CAND_BINS:
        out["candidates"][name] = _boot_mean(((cand >= lo) & (cand <= hi)).astype(np.float64), fi, nf, draws)
    out["no_alternative"] = int((nv <= 1).sum())
    return out


def evaluate_class(c: dict, sites: list, nf: int, draws: np.ndarray) -> dict:
    out = {"n_decisions": len(c["kl"]), "landscape": landscape(c, nf, draws),
           "concentration_r1_4": concentration(c, np.isin(c["round"], WEGC_ROUNDS), nf, draws),
           "concentration_all": concentration(c, np.ones(len(c["kl"]), bool), nf, draws),
           "predictability": predictability(c, nf, draws)}
    if c["wegc_site"].any():
        out["wegc"] = enrichment(c, "wegc_site", nf, draws)
        out["games_with_mismatch_r1_4"] = games_with_mismatch(c)
    if c["branch_site"].any():
        out["excursion_branch"] = enrichment(c, "branch_site", nf, draws)
    out["forced_deviations"] = forced_deviations(sites, nf, draws)
    return out


COLS = ("file", "game", "round", "index", "n_legal", "n_valid", "kl", "mismatch",
        "prior_entropy", "prior_max", "wegc_site", "branch_site", "wegc_w")


def to_arrays(cols: dict) -> dict:
    dt = {"wegc_site": bool, "branch_site": bool, "mismatch": bool}
    ints = {"file", "game", "round", "index", "n_legal", "n_valid"}
    return {k: np.asarray(v, dtype=dt.get(k, np.int64 if k in ints else np.float64))
            for k, v in cols.items()}


# ---------------------------------------------------------------------------
# Hauptlauf
# ---------------------------------------------------------------------------

def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--checkpoint", required=True, help=".pth des Erzeuger-Netzes")
    ap.add_argument("--train-manifest", required=True,
                    help="Trainings-Manifest: MOSAIC_*-Umgebung und Rezept des Caches")
    ap.add_argument("--data-dir", default=None, help="setzt MOSAIC_DATA_DIR")
    ap.add_argument("--window-list", required=True,
                    help="Dateiliste (Basenames), ueber die der Cache gebaut ist")
    ap.add_argument("--classes", nargs="+", required=True)
    ap.add_argument("--class-prefix", default="")
    ap.add_argument("--sample-per-class", type=int, default=200)
    ap.add_argument("--sample-seed", type=int, default=SAMPLE_SEED_DEFAULT)
    ap.add_argument("--out", required=True)
    ap.add_argument("--narrow-stop", choices=["exclude", "zero"], default="exclude")
    ap.add_argument("--kl-eps", type=float, default=nsd.KL_EPS_DEFAULT)
    ap.add_argument("--batch-size", type=int, default=2048)
    ap.add_argument("--device", default=None, choices=["cuda", "cpu"])
    ap.add_argument("--threads", type=int, default=None)
    ap.add_argument("--bootstrap-draws", type=int, default=BOOTSTRAP_DRAWS_DEFAULT)
    ap.add_argument("--bootstrap-seed", type=int, default=BOOTSTRAP_SEED_DEFAULT)
    ap.add_argument("--allow-build", action="store_true",
                    help="fehlenden Cache bauen lassen (Default: Abbruch; Nutzer-Freigabe, par.4)")
    args = ap.parse_args(argv)
    args.margin_fields = False

    t_wall0, t_cpu0 = time.monotonic(), time.process_time()
    print(f"== search_prior_divergence_map ({PREREG}) Start {datetime.now():%Y-%m-%d %H:%M:%S}",
          flush=True)
    os.chdir(_ROOT)
    if args.data_dir:
        have = os.environ.get("MOSAIC_DATA_DIR")
        if have is not None and have != args.data_dir:
            raise SystemExit(f"ABBRUCH: MOSAIC_DATA_DIR={have!r} widerspricht --data-dir")
        os.environ["MOSAIC_DATA_DIR"] = args.data_dir

    import checkpoint_val_eval as cve
    env_report, recipe, recipe_source, _manifest = cve.resolve_env_and_recipe(args)
    data_encoder = "2d" if recipe["encoder"] == "entity" else recipe["encoder"]

    import torch
    from config import DATA_DIR, NUM_ACTIONS
    import corpus_dataset
    from corpus_io import load_records
    from neural_net import (action_to_id, build_model_from_checkpoint, named_outputs,
                            unpack_masks_batch, unpack_planes_batch)
    from runtime_block import laufzeit_block  # konvention-ok: Artefakt-Feldname aus CLAUDE.md

    if args.threads:
        torch.set_num_threads(args.threads)
    device = torch.device(args.device or ("cuda" if torch.cuda.is_available() else "cpu"))

    # 1. Fenster, Klassen, Stichprobe
    names = sorted(set(cve.read_list(args.window_list)))
    missing = [n for n in names if not (DATA_DIR / n).exists()]
    if missing or not names:
        raise SystemExit(f"ABBRUCH: {len(missing)} Dateien fehlen (z.B. {missing[:3]}) oder Liste leer")
    files = [str(DATA_DIR / n) for n in names]
    rng_s = np.random.default_rng(args.sample_seed)
    files_of, class_of = {}, {}
    for k in args.classes:
        pre = f"{args.class_prefix}{k}_"
        cand = [n for n in names if n.startswith(pre)]
        pick = sorted(rng_s.choice(cand, size=min(args.sample_per_class, len(cand)),
                                   replace=False).tolist()) if cand else []
        files_of[k] = pick
        for n in pick:
            if n in class_of:
                raise SystemExit(f"ABBRUCH: {n} faellt in zwei Klassen")
            class_of[n] = k
    print(f"   {len(names)} Dateien im Fenster; Stichprobe je Klasse "
          f"{ {k: len(v) for k, v in files_of.items()} }", flush=True)

    # 2. Cache wie net_search_divergence (gleicher Schluessel, gleiche Zeilen)
    wk = corpus_dataset.window_cache_key(
        str(DATA_DIR), files, value_target_variant=recipe["value_target_variant"],
        encoder=data_encoder, conjunction_head=bool(recipe.get("conjunction_head", False)),
        moon_target_source=recipe["moon_target_source"])
    if len(wk.files) != len(files):
        raise SystemExit("ABBRUCH: MOSAIC_DATA_EXCLUDE nimmt Dateien der Liste heraus.")
    cache_path = DATA_DIR / f".cache_{wk.key}.h5"
    if not cache_path.exists() and not args.allow_build:
        raise SystemExit(f"ABBRUCH: Cache {cache_path.name} fehlt; Neubau nur mit --allow-build.")
    ds = corpus_dataset.MosaicDataset(str(DATA_DIR), files=files,
                                      value_target_variant=recipe["value_target_variant"],
                                      encoder=data_encoder,
                                      conjunction_head=bool(recipe.get("conjunction_head", False)),
                                      moon_target_source=recipe["moon_target_source"])
    ranges, align_report = cve.file_row_ranges(files, ds, {**recipe, "encoder": data_encoder}, DATA_DIR)

    # 3. Netz
    ckpt = torch.load(str(args.checkpoint), map_location=device)
    model, enc = build_model_from_checkpoint(ckpt)
    if enc != data_encoder:
        raise SystemExit(f"ABBRUCH: Netz-Encoder {enc!r} != Datenpfad {data_encoder!r}")
    model.to(device)
    model.eval()

    # 4. Datei fuer Datei
    cols = {k: {c: [] for c in COLS} for k in args.classes}
    sites = {k: [] for k in args.classes}
    file_index = {k: {n: i for i, n in enumerate(v)} for k, v in files_of.items()}
    game_offset = {k: 0 for k in args.classes}
    counts = defaultdict(int)
    checks = {"root_q_mask_mismatch": 0, "round_mismatch": 0, "root_q_value_max_abs": 0.0,
              "missing_net_output_ids": {}}
    annot_counts = {k: defaultdict(int) for k in args.classes}
    n_done, n_total_files = 0, sum(len(v) for v in files_of.values())
    t_loop0 = time.monotonic()
    with torch.no_grad():
        for name, start, stop in ranges:
            cls = class_of.get(name)
            if cls is None:
                continue
            recs = load_records(str(DATA_DIR / name))
            if len(recs) != stop - start:
                raise SystemExit(f"ABBRUCH: {name}: {len(recs)} Records, Cache {stop - start} Zeilen")
            ann, ac = annotate_games(recs)
            for kk, vv in ac.items():
                annot_counts[cls][kk] += vv
            # jede Klasse: wo das Feld `deviation` steht, muss die Rekonstruktion es treffen
            if ac.get("wegc_site_index_mismatch"):
                raise SystemExit(f"ABBRUCH: Index-Rekonstruktion bricht in {name}: {ac}")
            idx_all = torch.arange(start, stop, dtype=torch.long)
            c_rqm = ds.root_q_mask[idx_all].numpy() > 0
            c_rq = ds.root_q[idx_all].numpy().astype(np.float64)
            c_rd = ds.rounds[idx_all].numpy().astype(np.int64)
            sel = []
            for i, r in enumerate(recs):
                has = r.get("root_q") is not None
                if has != bool(c_rqm[i]):
                    checks["root_q_mask_mismatch"] += 1
                if has:
                    checks["root_q_value_max_abs"] = max(
                        checks["root_q_value_max_abs"], abs(c_rq[i] - (2.0 * float(r["root_q"]) - 1.0)))
                if int(r["state"].get("round", 0)) != int(c_rd[i]):
                    checks["round_mismatch"] += 1
                a = ann[i]
                if a is None:
                    continue
                if a["wegc_site"]:
                    sites[cls].append((file_index[cls][name], len(r.get("valid_actions") or [])))
                if has:
                    sel.append(i)
                else:
                    counts["no_search"] += 1
            if (checks["root_q_mask_mismatch"] or checks["round_mismatch"]
                    or checks["root_q_value_max_abs"] > nsd.ROOT_Q_CACHE_TOL):
                raise SystemExit(f"ABBRUCH: Zeilenzuordnung Record/Cache bricht in {name}: {checks}")
            fi = file_index[cls][name]
            max_game = -1
            for b0 in range(0, len(sel), args.batch_size):
                part = sel[b0:b0 + args.batch_size]
                idx = torch.as_tensor([start + i for i in part], dtype=torch.long)
                batch = ds.get_batch(idx)
                planes, rest = (batch[0], batch[1:]) if data_encoder == "2d" else (None, batch)
                states, masks = rest[0], rest[3]
                if ds.bitpacked:
                    masks = unpack_masks_batch(masks)
                    if planes is not None:
                        planes = unpack_planes_batch(planes)
                states = states.to(device).float()
                outp = model(planes.to(device).float(), states) if planes is not None else model(states)
                logits = named_outputs(model, outp)["policy"].float().cpu().numpy()
                masks_np = masks.float().numpy() > 0.5
                for bi, i in enumerate(part):
                    rec, a, legal = recs[i], ann[i], masks_np[bi]
                    if legal.shape[0] != NUM_ACTIONS:
                        raise SystemExit(f"ABBRUCH: Maskenbreite {legal.shape[0]} != {NUM_ACTIONS}")
                    n_legal = int(legal.sum())
                    if n_legal <= 1:
                        counts["single_option"] += 1
                        continue
                    p = nsd.search_policy_vector(rec.get("policy"), action_to_id, NUM_ACTIONS)
                    p = np.where(legal, p, 0.0)
                    s = p.sum()
                    q, miss = nsd.prior_from_logits(logits[bi], legal, args.narrow_stop)
                    for mid in miss:
                        checks["missing_net_output_ids"][str(mid)] = \
                            checks["missing_net_output_ids"].get(str(mid), 0) + 1
                    if q is None or q.sum() <= 0 or s <= 0:
                        counts["prior_or_target_undefined"] += 1
                        continue
                    p = p / s
                    cc = cols[cls]
                    cc["file"].append(fi)
                    cc["game"].append(game_offset[cls] + a["game"])
                    max_game = max(max_game, a["game"])
                    cc["round"].append(a["round"])
                    cc["index"].append(a["index"])
                    cc["n_legal"].append(n_legal)
                    cc["n_valid"].append(len(rec.get("valid_actions") or []))
                    cc["kl"].append(nsd.kl_search_prior(p, q, legal, args.kl_eps))
                    cc["mismatch"].append(not (nsd.argmax_set(p, legal) & nsd.argmax_set(q, legal)))
                    cc["prior_entropy"].append(entropy(q, legal))
                    cc["prior_max"].append(float(q[legal].max()))
                    cc["wegc_site"].append(a["wegc_site"])
                    cc["branch_site"].append(a["branch_site"])
                    cc["wegc_w"].append(wegc_draw_weight(a["round"], a["index"]))
                    counts["ok"] += 1
            game_offset[cls] += max(ac.get("main_games", 0), max_game + 1)
            n_done += 1
            print(f"   Datei {n_done}/{n_total_files} {name} ({cls}): {len(recs)} Records, "
                  f"{len(sel)} mit Suche, {time.monotonic() - t_loop0:.1f} s", flush=True)

    unexpected = [k for k in checks["missing_net_output_ids"] if int(k) != nsd.STOP_ACTION_ID]
    if unexpected:
        raise SystemExit(f"ABBRUCH: legale IDs ohne Netz-Ausgang ausser {nsd.STOP_ACTION_ID}: {unexpected}")

    # 5. Auswertung je Klasse
    results = {}
    for k in args.classes:
        nf = len(files_of[k])
        if nf == 0:
            results[k] = {"n_files": 0}
            continue
        draws = np.random.default_rng(args.bootstrap_seed).integers(0, nf, size=(args.bootstrap_draws, nf))
        c = to_arrays(cols[k])
        print(f"   Auswertung {k}: {len(c['kl']):,} Entscheide", flush=True)
        results[k] = {"n_files": nf, "annotation": dict(annot_counts[k]),
                      **evaluate_class(c, sites[k], nf, draws)}

    n_total = sum(len(cols[k]["kl"]) for k in args.classes)
    lz = laufzeit_block(t_wall0, cpu_start=t_cpu0, threads=torch.get_num_threads(),
                        n_units=n_total or None, unit="entscheid")
    lz["device"] = device.type
    artifact = {
        "tool": "tools/probes/search_prior_divergence_map.py",
        "prereg": PREREG,
        "created": datetime.now().isoformat(timespec="seconds"),
        **cve.git_state(),
        "args": {k: v for k, v in vars(args).items() if k != "margin_fields"},
        "checkpoint": {"path": nsd._rel(args.checkpoint), "sha256": cve.sha256_of(args.checkpoint)},
        "env_report": env_report, "recipe": recipe, "recipe_source": recipe_source,
        "cache": {"path": nsd._rel(cache_path), "key": wk.key, "rows": len(ds)},
        "file_alignment": align_report,
        "classes": files_of,
        "n": n_total,
        "grundmenge": ("Drafting-Records der Hauptpartien (ohne excursion_branch, ohne "
                       "Startsetzung) mit root_q, mehr als einer legalen Aktions-ID und "
                       "definiertem Prior; je Klasse eine Stichprobe von Dateien"),
        "einheit": "Wert bzw. Anteil je Entscheid; Anreicherung A = Verhaeltnis mittlerer KL",
        "counts": dict(counts),
        "checks": checks,
        "definitions": {
            "kl": f"KL(Suchziel || Prior) in nats, net_search_divergence.kl_search_prior, eps {args.kl_eps}",
            "not_favorite": "argmax-Menge Suchziel schneidet argmax-Menge Prior nicht",
            "index": "Index in der Runde, Spiegel von round_move_index (game_loop.rs:264-277)",
            "A_vs_uniform": "mittlere KL an den Stellen / mittlere KL aller Entscheide, Runden 1-4",
            "A_wegc_draw_vs_uniform": "Bezugsmenge (b): mit wegc_draw_weight gewichtete KL / ungewichtete",
            "A_vs_wegc_draw": "Stellen gegen Bezugsmenge (b)",
            "A_kl_upper_bound": "E[KL^2]/E[KL]^2, Ziehung proportional zur KL (Runden 1-4)",
            "A_top10_upper_bound": "mittlere KL der oberen 10 % / mittlere KL (Runden 1-4), ohne CI",
            "forced_deviations": ("aus den Records: n_valid_actions an der Stelle; == 2 heisst eine "
                                  "Alternative; Kandidaten min(6, n-1); Klasse dice ohne die "
                                  "Wuerfel-Zusammenfassung (Naeherung, par.3 Nr. 3)"),
            "bootstrap": (f"{args.bootstrap_draws} Ziehungen, Seed {args.bootstrap_seed}, Block = "
                          "Datei, je Klasse eigene Ziehungen"),
            "standard_metrics": ("Die sechs Standard-Kennzahlen gehoeren zu den erzeugenden "
                                 "Self-Play-Laeufen, nicht zu dieser Sonde; hier nicht gerechnet."),
        },
        "results": results,
        "laufzeit": lz,
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(cve.json_safe(artifact), indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"== fertig: {nsd._rel(out)}, n={n_total}, {lz['wanduhr_s']} s", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
