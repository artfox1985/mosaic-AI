# -*- coding: utf-8 -*-
"""Diag-3: Paar Hauptpartie und Ausflug -- ordnet die Wertseite Geschwisterzuege richtig?

Frage (evaluations/PREREG_entity_deviation_excursion_benefit.md par.10.4): jeder
Ausflug ``<gid>_x1`` startet in Stellung A seiner Hauptpartie ``<gid>``. Die
Hauptpartie spielt dort den Suchzug, der Ausflug die erzwungene Abweichung.
Verglichen werden je Paar, aus Sicht der Seite am Zug in A:

- (a) GEMESSEN: Ausgang im Ausflug minus Ausgang in der Hauptpartie,
- (b) VORHERGESAGT: Eintrag der Abweichung minus Eintrag des Suchzugs in
  ``root_child_q`` des Records A der Hauptpartie,

und die Steigung von (a) auf (b).

Was die Felder tragen (im Code nachgelesen, 2026-12-20; Diag-2 par.10.4a):

- ``root_child_q`` laeuft in der Reihenfolge von ``policy``; unbesuchte Kinder
  tragen alle denselben Wert ``v_mix`` (gumbel.rs ``completed_q_per_candidate``),
  sind also keine Schaetzung des Zugs.
- Skala: Blattwert 0,5 + E[u] mit u(x) = 1/(1 + exp(-k x)) - 0,5, x = effektive
  Endmargin in Punkten (geklemmte ``scores``, bei Gleichstand +1/-1 nach
  ``winner``; ``corpus_dataset.effective_margin_of_step``), k =
  ``config.MARGIN_UTILITY_K``. (a) wird deshalb als Differenz von
  1/(1 + exp(-k x)) gerechnet, in derselben Einheit wie ``root_child_q``.
- Die Suche staucht den Blattwert je Runde des BEWERTETEN Zustands:
  0,5 + s_r (v - 0,5) (``leaf_value.rs`` ``scale_leaf_value_for_round``, Spec-Feld
  ``leaf_value_round_scale``). (b) wird zusaetzlich durch s_r der Runde von A
  geteilt ("_u"); das ist eine Naeherung (Blaetter hinter dem Rundenende tragen
  den Faktor der Folgerunde), HERLEITUNG.
- Der Ausflug spielt ab seinem ersten Halbzug argmax
  (``excursion.rs`` ``EXCURSION_TAU_ARGMAX_FROM_MOVE``); die verdeckte Information
  wird beim Start neu gemischt (``excursion_reshuffle``). Die Paare teilen keinen
  Zufall: das Einzelpaar ist Rauschen, nur Mittel und Steigung tragen.
- Der erste Ausflugs-Record traegt eine EIGENE Suche in der neu gemischten Welt.
  Ihr Eintrag Abweichung minus Suchzug der Hauptpartie ist eine zweite,
  unabhaengig verrauschte Schaetzung von (b). Mit ihr als Instrument wird die
  Steigung zusaetzlich ohne die Verduennung durch das Rauschen in (b) geschaetzt
  (cov(a, b_exc) / cov(b_main, b_exc)); HERLEITUNG, gilt nur bei unabhaengigen
  Fehlern der beiden Suchen.

Nur lesend. ``--workers`` Prozesse lesen die Dateien.
"""
from __future__ import annotations

import argparse
import glob
import json
import math
import multiprocessing
import os
import sys
import time
from collections import Counter, defaultdict

import numpy as np

_ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
sys.path.insert(0, _ROOT)
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from corpus_io import load_records  # noqa: E402
from deviation_cost_distribution import Evaluator, parse_corpus, quantile_block, shared_value  # noqa: E402

PREREG = "PREREG_entity_deviation_excursion_benefit.md par.10.4 (Diag-3)"
ROUNDS = (1, 2, 3, 4, 5)


def effective_margin(scores, winner, p: int) -> float | None:
    """Effektive Endmargin aus Sicht von p (wie ``corpus_dataset.effective_margin_of_step``)."""
    if not scores or len(scores) != 2 or winner not in (0, 1):
        return None
    m = float(scores[p]) - float(scores[1 - p])
    if m == 0.0:
        return 1.0 if winner == p else -1.0
    return m


def child_q(rec: dict):
    """(Aktionsliste, Q-Vektor, v_mix) eines Records; ``None`` ohne passenden Vektor."""
    policy = rec.get("policy") or []
    q = rec.get("root_child_q") or []
    if not q or len(q) != len(policy):
        return None
    vmix, _ = shared_value(q)
    return [p.get("action") for p in policy], q, vmix


def record_round(rec: dict):
    state = rec.get("state")
    return state.get("round") if isinstance(state, dict) else None


def outcome(last: dict, p: int) -> dict | None:
    if last.get("completed", True) is False:
        return None
    m_eff = effective_margin(last.get("scores"), last.get("winner"), p)
    unclamped = last.get("scores_unclamped") or last.get("scores")
    if m_eff is None or not unclamped or len(unclamped) != 2:
        return None
    return {"m_eff": m_eff, "margin": float(unclamped[p]) - float(unclamped[1 - p]),
            "win": 1.0 if last.get("winner") == p else 0.0}


def read_file(task: tuple[str, str]) -> dict:
    """Eine Korpus-Datei: Haelften der Paare (Hauptpartie mit Stelle A, Ausflug), Zaehler, Rundenanteile."""
    label, path = task
    c0 = time.process_time()
    per_game: dict[str, list[dict]] = defaultdict(list)
    for rec in load_records(path):
        per_game[rec.get("game_id")].append(rec)
    counts: Counter = Counter()
    round_records = {"main": Counter(), "excursion": Counter()}
    mains, excursions = {}, {}
    for gid, recs in per_game.items():
        is_exc = any("excursion_branch" in r for r in recs)
        kind = "excursion" if is_exc else "main"
        counts[f"games_{kind}"] += 1
        for r in recs:
            round_records[kind][str(record_round(r))] += 1
        last = recs[-1]
        if is_exc:
            branch = next(r["excursion_branch"] for r in recs if "excursion_branch" in r)
            first = [r for r in recs if (r.get("deviation") or {}).get("rel") == 0]
            if len(first) != 1 or (first[0].get("deviation") or {}).get("source") != "excursion":
                counts["excursion_no_single_site"] += 1
                continue
            site = first[0]
            p = int(site["deviation"]["player"])
            res = outcome(last, p)
            if res is None:
                counts["excursion_not_completed"] += 1
                continue
            excursions[branch.get("main_game_id")] = {
                "player": p, "round": branch.get("round"), "dev": site.get("played_action"),
                "q": child_q(site), "legal": len(site.get("valid_actions") or []), **res}
        else:
            sites = [r for r in recs if r.get("excursion_branch_site") is True]
            if not sites:
                counts["main_without_site"] += 1
                continue
            if len(sites) > 1:
                counts["main_several_sites"] += 1
                continue
            site = sites[0]
            p = int(site["player"])
            res = outcome(last, p)
            if res is None:
                counts["main_not_completed"] += 1
                continue
            mains[gid] = {"player": p, "round": record_round(site), "search": site.get("played_action"),
                          "q": child_q(site), "legal": len(site.get("valid_actions") or []), **res}
    return {"label": label, "file": os.path.basename(path), "mains": mains, "excursions": excursions,
            "counts": dict(counts), "round_records": {k: dict(v) for k, v in round_records.items()},
            "cpu_s": time.process_time() - c0}


def q_diff(qinfo, dev, search):
    """(Eintrag Abweichung minus Eintrag Suchzug, Abweichung besucht, Suchzug besucht) oder None."""
    if qinfo is None:
        return None
    actions, q, vmix = qinfo
    if dev not in actions or search not in actions:
        return None
    i, j = actions.index(dev), actions.index(search)
    return q[i] - q[j], q[i] != vmix, q[j] != vmix


def pair_row(main: dict, exc: dict, k: float, scale) -> tuple[str, dict]:
    if main["player"] != exc["player"]:
        return "player_mismatch", {}
    if exc["dev"] == main["search"]:
        return "deviation_equals_search", {}
    sig = lambda x: 1.0 / (1.0 + math.exp(-k * x))  # noqa: E731
    rnd = int(main["round"] if main["round"] is not None else exc["round"])
    s_r = scale[min(max(rnd, 1), 5) - 1] if scale else 1.0
    row = {
        "round": rnd, "legal_equal": main["legal"] == exc["legal"],
        "a_u": sig(exc["m_eff"]) - sig(main["m_eff"]),
        "a_margin": exc["margin"] - main["margin"],
        "a_win": exc["win"] - main["win"],
    }
    bm = q_diff(main["q"], exc["dev"], main["search"])
    if bm is None:
        return "no_main_q", row
    row.update({"b_main": bm[0], "b_main_u": bm[0] / s_r, "dev_visited": bm[1], "search_visited": bm[2]})
    be = q_diff(exc["q"], exc["dev"], main["search"])
    if be is not None:
        row.update({"b_exc": be[0], "b_exc_u": be[0] / s_r, "dev_visited_exc": be[1]})
    return "ok", row


class Stats:
    """Steigungen mit Datei-Bootstrap aus Summen je Datei (n, x, y, z, xx, xy, zx, zy)."""

    def __init__(self, ev: Evaluator):
        self.ev = ev

    def _sums(self, mask, *cols):
        f = self.ev.file_idx[mask]
        nf = self.ev.n_files
        out = [np.bincount(f, minlength=nf).astype(np.float64)]
        for c in cols:
            out.append(np.bincount(f, weights=c[mask].astype(np.float64), minlength=nf))
        return out

    def slope(self, mask, x, y) -> dict:
        """OLS-Steigung von y auf x."""
        n = int(mask.sum())
        if n < 3:
            return {"n": n}
        xm, ym = x[mask], y[mask]
        point = float(np.cov(xm, ym)[0, 1] / np.var(xm, ddof=1))
        cnt, sx, sy, sxx, sxy = self._sums(mask, x, y, x * x, x * y)
        idx = self.ev.idx
        N, SX, SY, SXX, SXY = (a[idx].sum(axis=1) for a in (cnt, sx, sy, sxx, sxy))
        with np.errstate(invalid="ignore", divide="ignore"):
            draws = (SXY - SX * SY / N) / (SXX - SX * SX / N)
        return {"n": n, "slope": point, "ci95": self.ev.interval(draws),
                "intercept": float(ym.mean() - point * xm.mean())}

    def iv_slope(self, mask, x, z, y) -> dict:
        """Steigung von y auf x mit Instrument z: cov(z, y) / cov(z, x)."""
        n = int(mask.sum())
        if n < 3:
            return {"n": n}
        xm, ym, zm = x[mask], y[mask], z[mask]
        point = float(np.cov(zm, ym)[0, 1] / np.cov(zm, xm)[0, 1])
        cnt, sx, sy, sz, szx, szy = self._sums(mask, x, y, z, z * x, z * y)
        idx = self.ev.idx
        N, SX, SY, SZ, SZX, SZY = (a[idx].sum(axis=1) for a in (cnt, sx, sy, sz, szx, szy))
        with np.errstate(invalid="ignore", divide="ignore"):
            draws = (SZY - SZ * SY / N) / (SZX - SZ * SX / N)
        return {"n": n, "slope": point, "ci95": self.ev.interval(draws),
                "first_stage_corr": float(np.corrcoef(zm, xm)[0, 1])}

    def mean_diff(self, mask, x, y) -> dict:
        """Mittel von y minus Mittel von x auf derselben Teilmenge."""
        n = int(mask.sum())
        if n == 0:
            return {"n": 0}
        draws = self.ev.draws(mask, y) - self.ev.draws(mask, x)
        return {"n": n, "mean": float(y[mask].mean() - x[mask].mean()), "ci95": self.ev.interval(draws)}


def pair_block(ev: Evaluator, st: Stats, a: dict, mask: np.ndarray) -> dict:
    ok = mask & a["has_b"]
    vis = ok & a["dev_visited"]
    vis_exc = vis & a["has_b_exc"]
    out = {
        "n_pairs": int(mask.sum()),
        "measured": {k: ev.mean(mask, a[k]) for k in ("a_u", "a_margin", "a_win")},
        "share_dev_visited_main": ev.mean(ok, a["dev_visited"].astype(np.float64)),
        "visited": {
            "a_u": ev.mean(vis, a["a_u"]),
            "a_margin": ev.mean(vis, a["a_margin"]),
            "b_main": quantile_block(a["b_main"][vis]),
            "b_main_u": ev.mean(vis, a["b_main_u"]),
            "a_u_minus_b_main_u": st.mean_diff(vis, a["b_main_u"], a["a_u"]),
            "slope_a_u_on_b_main_u": st.slope(vis, a["b_main_u"], a["a_u"]),
            "slope_a_u_on_b_exc_u": st.slope(vis_exc, a["b_exc_u"], a["a_u"]),
            "iv_slope_a_u_on_b_main_u_instr_b_exc_u": st.iv_slope(vis_exc, a["b_main_u"], a["b_exc_u"], a["a_u"]),
        },
        "unvisited": {
            "a_u": ev.mean(ok & ~a["dev_visited"], a["a_u"]),
            "a_margin": ev.mean(ok & ~a["dev_visited"], a["a_margin"]),
            "vmix_gap_u": ev.mean(ok & ~a["dev_visited"], a["b_main_u"]),
        },
    }
    return out


def main(argv=None) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--corpus", action="append", type=parse_corpus, required=True,
                    help="<kennung>=<glob>, mehrfach (z.B. s1=data/selfplay_g2-b90s1-excursion_*.pkl)")
    ap.add_argument("--spec", action="append", type=parse_corpus, default=[],
                    help="<kennung>=<Spec des Erzeugers> fuer leaf_value_round_scale, je Kennung")
    ap.add_argument("--out", required=True)
    ap.add_argument("--workers", type=int, default=4)
    ap.add_argument("--every", type=int, default=1, help="nur jede N-te Datei je Kennung (Probelauf)")
    ap.add_argument("--bootstrap", type=int, default=2000)
    ap.add_argument("--seed", type=int, default=20261220)
    ap.add_argument("--side-load", default="", help="Nebenlast waehrend des Laufs, Freitext fuers Artefakt")
    args = ap.parse_args(argv)

    from config import MARGIN_UTILITY_K
    k = float(MARGIN_UTILITY_K)
    scales = {}
    for label, path in args.spec:
        with open(path, encoding="utf-8") as fh:
            scales[label] = json.load(fh).get("leaf_value_round_scale")

    t0, c0 = time.time(), time.process_time()
    tasks, files_per_label = [], {}
    for label, pattern in args.corpus:
        files = sorted(glob.glob(pattern))[::max(1, args.every)]
        files_per_label[label] = len(files)
        tasks.extend((label, f) for f in files)
    if not tasks:
        raise SystemExit("keine Dateien gefunden")
    missing_spec = [lb for lb in files_per_label if lb not in scales]
    print(f"[excursion_pair] Dateien {len(tasks)} {files_per_label}, Prozesse {args.workers}, k {k}, "
          f"ohne Spec {missing_spec}", flush=True)

    counts: Counter = Counter()
    round_records = {"main": Counter(), "excursion": Counter()}
    halves = defaultdict(dict)  # label -> {"mains": {gid: (file, row)}, "excursions": {...}}
    file_names: list[str] = []
    worker_cpu = 0.0
    with multiprocessing.Pool(max(1, args.workers)) as pool:
        for i, res in enumerate(pool.imap_unordered(read_file, tasks, chunksize=4), 1):
            counts.update(res["counts"])
            worker_cpu += res["cpu_s"]
            for kind in ("main", "excursion"):
                round_records[kind].update(res["round_records"][kind])
            file_names.append(f'{res["label"]}/{res["file"]}')
            fi = len(file_names) - 1
            h = halves[res["label"]]
            h.setdefault("mains", {}).update({g: (fi, r) for g, r in res["mains"].items()})
            h.setdefault("excursions", {}).update({g: (fi, r) for g, r in res["excursions"].items()})
            if i % 50 == 0 or i == len(tasks):
                print(f"[excursion_pair] {i}/{len(tasks)} Dateien, {time.time() - t0:.0f} s", flush=True)

    rows, row_file, row_label = [], [], []
    for label, h in halves.items():
        mains, excs = h.get("mains", {}), h.get("excursions", {})
        counts["excursion_without_main"] += sum(1 for g in excs if g not in mains)
        counts["main_site_without_excursion"] += sum(1 for g in mains if g not in excs)
        for gid, (fi, exc) in excs.items():
            if gid not in mains:
                continue
            mfi, main_half = mains[gid]
            counts["pair_same_file"] += int(mfi == fi)
            status, row = pair_row(main_half, exc, k, scales.get(label))
            counts[f"pair_{status}"] += 1
            if status not in ("ok", "no_main_q"):
                continue
            rows.append(row)
            row_file.append(mfi)
            row_label.append(label)
    if not rows:
        raise SystemExit("kein Paar gefunden")

    def column(key, default=np.nan, dtype=np.float64):
        return np.array([default if r.get(key) is None else r[key] for r in rows], dtype=dtype)

    a = {key: column(key) for key in ("a_u", "a_margin", "a_win", "b_main", "b_main_u", "b_exc", "b_exc_u")}
    a["has_b"] = ~np.isnan(a["b_main"])
    a["has_b_exc"] = ~np.isnan(a["b_exc"])
    a["dev_visited"] = column("dev_visited", False, bool)
    a["round"] = column("round", 0, np.int64)
    labels = np.array(row_label)
    ev = Evaluator(np.array(row_file, dtype=np.int64), len(file_names), args.bootstrap, args.seed)
    st = Stats(ev)
    everything = np.ones(len(rows), dtype=bool)

    def shares(counter: Counter) -> dict:
        total = sum(counter.values())
        return {r: round(v / total, 4) for r, v in sorted(counter.items())} if total else {}

    out = {
        "question": "Diag-3: ordnet die Wertseite Geschwisterzuege richtig? Paar Hauptpartie (Suchzug in A) und "
                    "Ausflug (Abweichung in A)",
        "prereg": PREREG,
        "population": "je Ausflug <gid>_x1 mit fertiger Hauptpartie <gid> und Record excursion_branch_site; "
                      "Einheit: ein Paar",
        "units": {
            "a_u": "gemessen: sigma(k M*_Ausflug) - sigma(k M*_Hauptpartie), M* effektive Endmargin aus Sicht der "
                   "Seite am Zug in A (geklemmte scores, Gleichstand +-1 nach winner); Skala von root_child_q",
            "a_margin": "gemessen: Endmargin (scores_unclamped) Ausflug minus Hauptpartie, Punkte",
            "a_win": "gemessen: Sieg im Ausflug minus Sieg in der Hauptpartie (je 0 oder 1)",
            "b_main": "vorhergesagt: root_child_q[Abweichung] - root_child_q[Suchzug] im Record A der Hauptpartie, "
                      "Suchskala (je Runde gestaucht)",
            "b_main_u": "b_main / s_r (leaf_value_round_scale der Runde von A); Naeherung",
            "b_exc_u": "dieselbe Differenz in der eigenen Suche des ersten Ausflugs-Records, / s_r",
        },
        "utility_k": k,
        "leaf_value_round_scale": scales,
        "inputs": {"corpus": dict(args.corpus), "spec": dict(args.spec), "files_per_label": files_per_label,
                   "every": args.every, "n_files": len(tasks)},
        "counts": dict(counts),
        "legal_equal_share": float(np.mean([r["legal_equal"] for r in rows])),
        "pairs": {"total": pair_block(ev, st, a, everything)},
        "branch_round_histogram": {str(int(kk)): int(v) for kk, v in sorted(Counter(a["round"].tolist()).items())},
        "record_share_by_round": {kind: shares(c) for kind, c in round_records.items()},
        "record_counts_by_round": {kind: dict(sorted(c.items())) for kind, c in round_records.items()},
        "standard_metrics_note": "Margin und Sieg je Paar stehen in pairs.measured; Reihen-, Spalten-, "
                                 "Strafleisten- und Plattenpunkte-Auslastung nicht erhoben: die Sonde vergleicht "
                                 "keine Arme, sondern zwei Fortsetzungen derselben Stellung.",
        "bootstrap": {"draws": args.bootstrap, "unit": "Datei der Hauptpartie", "seed": args.seed},
    }
    for label in files_per_label:
        out["pairs"][label] = pair_block(ev, st, a, labels == label)
    for rnd in ROUNDS:
        sub = a["round"] == rnd
        if sub.any():
            out["pairs"][f"round_{rnd}"] = pair_block(ev, st, a, sub)
    wall = time.time() - t0
    out["laufzeit"] = {"wanduhr_s": round(wall, 1), "cpu_s": round(worker_cpu + time.process_time() - c0, 1),
                       "threads": max(1, args.workers), "s_je_partie": round(wall / len(rows), 4),
                       "s_je_partie_einheit": "Sekunden je Paar",
                       "nebenlast": args.side_load or "keine angegeben"}
    with open(args.out, "w", encoding="utf-8") as fh:
        json.dump(out, fh, ensure_ascii=False, indent=1)

    total = out["pairs"]["total"]
    print(json.dumps({"counts": out["counts"], "legal_equal_share": out["legal_equal_share"]}, ensure_ascii=False),
          flush=True)
    print(json.dumps({"measured": total["measured"], "share_dev_visited_main": total["share_dev_visited_main"]},
                     ensure_ascii=False), flush=True)
    print(json.dumps({key: total["visited"][key] for key in ("a_u", "b_main_u", "a_u_minus_b_main_u",
                                                            "slope_a_u_on_b_main_u",
                                                            "iv_slope_a_u_on_b_main_u_instr_b_exc_u")},
                     ensure_ascii=False), flush=True)
    print(json.dumps(out["laufzeit"], ensure_ascii=False), flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
