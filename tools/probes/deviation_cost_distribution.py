# -*- coding: utf-8 -*-
"""Diag-2: Verteilung der Abweichkosten von Weg C.

Frage (evaluations/PREREG_entity_deviation_excursion_benefit.md par.10.4):
wie sehen die Abweichzuege aus, plausibler Fehler oder Unsinn? Bekannt war nur
das Mittel der Margin der abweichenden Seite (par.3).

Grundmenge: je Partie der Record mit ``deviation.rel == 0`` und
``deviation.source == "wegc"`` (Zustand vor dem abweichenden Zug). Einheit:
eine Abweichung je Partie.

Was die Felder tragen (im Code nachgelesen, 2026-12-19):

- ``root_child_q`` laeuft in der Reihenfolge von ``policy``, NICHT in der von
  ``valid_actions`` (engine/src/self_play/net_drafting_policy.rs, Pruefung
  "root_child_q muss aktionsweise exakt zu completed_q_policy passen"). Der
  gespielte Zug wird deshalb in der Aktionsliste von ``policy`` gesucht.
- Ein Eintrag ist das completed-Q der Suche aus Sicht der Seite am Zug: fuer
  ein besuchtes Kind sein eigenes Mittel, fuer JEDES unbesuchte Kind derselbe
  Sammelwert ``v_mix`` (engine/src/net_mcts/gumbel.rs,
  ``completed_q_per_candidate``). Ein Q-Verlust ist also nur fuer besuchte
  Kinder eine Schaetzung des Zugs. Besuchszahlen stehen nicht im Record; ein
  Zug gilt hier als unbesucht, wenn sein Wert der haeufigste mehrfach
  vorkommende Wert des Vektors ist.
- Skala: Blattwert der Suche auf 0 bis 1 (beim E[u]-Export 0,5 + E[u], keine
  reine Siegwahrscheinlichkeit; engine/src/net_mcts/leaf_eval.rs).

Nur lesend. ``--workers`` Prozesse lesen die Dateien, die Auswertung laeuft in
einem Thread.
"""
from __future__ import annotations

import argparse
import glob
import json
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

PREREG = "PREREG_entity_deviation_excursion_benefit.md par.10.4 (Diag-2)"
ROUNDS = (1, 2, 3, 4)
QUANTILES = (10, 25, 50, 75, 90)


def shared_value(q: list[float]):
    """Haeufigster mehrfach vorkommender Wert (``v_mix`` der unbesuchten Kinder)
    und seine Haeufigkeit; ``(None, 0)``, wenn kein Wert doppelt vorkommt."""
    value, count = Counter(q).most_common(1)[0]
    return (value, count) if count >= 2 else (None, 0)


def deviation_row(rec: dict) -> tuple[str, dict]:
    """Messgroessen eines ``rel == 0``-Records; erster Wert ist der Befund
    (``ok`` oder der Name des Ausfallgrunds)."""
    policy = rec.get("policy") or []
    q = rec.get("root_child_q") or []
    row = {"legal": len(rec.get("valid_actions") or []), "n_candidates": len(q)}
    if not q or len(q) != len(policy):
        return "no_child_q", row
    played = rec.get("played_action")
    actions = [p.get("action") for p in policy]
    if played not in actions:
        return "played_not_in_policy", row
    i = actions.index(played)
    probs = [float(p.get("prob", 0.0)) for p in policy]
    vmix, n_unvisited = shared_value(q)
    visited = [x for x in q if x != vmix]
    played_visited = q[i] != vmix
    row.update({
        "n_unvisited": n_unvisited,
        "n_visited": len(q) - n_unvisited,
        "visited_ties": len(visited) - len(set(visited)),
        "played_visited": played_visited,
        "q_loss": max(q) - q[i],
        "rank_visited": 1 + sum(1 for x in visited if x > q[i]) if played_visited else None,
        "p_played": probs[i],
        "policy_rank": 1 + sum(1 for x in probs if x > probs[i]),
    })
    return "ok", row


def read_file(task: tuple[str, str]) -> dict:
    """Eine Korpus-Datei: je fertiger Partie eine Zeile, dazu die Zaehler."""
    label, path = task
    c0 = time.process_time()
    per_game: dict[str, list[dict]] = defaultdict(list)
    for rec in load_records(path):
        per_game[rec.get("game_id")].append(rec)
    counts: Counter = Counter()
    games = []
    for recs in per_game.values():
        counts["games_seen"] += 1
        last = recs[-1]
        if not last.get("completed", True):
            counts["not_completed"] += 1
            continue
        scores = last.get("scores_unclamped") or last.get("scores")
        if not scores or len(scores) != 2:
            counts["no_scores"] += 1
            continue
        sites = [r for r in recs if (r.get("deviation") or {}).get("rel") == 0]
        if not sites:
            counts["no_deviation"] += 1
            continue
        if len(sites) > 1:
            counts["several_sites"] += 1
            continue
        site = sites[0]
        dev = site["deviation"]
        if dev.get("source") != "wegc":
            counts["other_source"] += 1
            continue
        p = int(dev["player"])
        if site.get("player") != p:
            counts["player_mismatch"] += 1
        status, row = deviation_row(site)
        counts[f"site_{status}"] += 1
        n_before = sum(1 for r in recs if (r.get("deviation") or {}).get("rel") == -1)
        row.update({
            "site_ok": status == "ok",
            "dev_player": p,
            "round": int(dev["round"]),
            "move": int(dev["move"]),
            "m0": float(scores[0]) - float(scores[1]),
            "dev_margin": float(scores[p]) - float(scores[1 - p]),
            "dev_score": float(scores[p]),
            "other_score": float(scores[1 - p]),
            "winner": last.get("winner"),
            "share_before": n_before / len(recs),
        })
        games.append(row)
    return {"label": label, "file": os.path.basename(path), "games": games,
            "counts": dict(counts), "cpu_s": time.process_time() - c0}


def quantile_block(values: np.ndarray) -> dict:
    if values.size == 0:
        return {"n": 0}
    out = {"n": int(values.size), "mean": float(values.mean()), "max": float(values.max())}
    for pct, v in zip(QUANTILES, np.percentile(values, QUANTILES)):
        out[f"p{pct}"] = float(v)
    return out


class Evaluator:
    """Mittelwerte mit 95-%-Intervall aus einem Datei-Bootstrap (Summe je Datei)."""

    def __init__(self, file_idx: np.ndarray, n_files: int, draws: int, seed: int):
        from value_residual_report import bootstrap_draw_indices, bootstrap_mean
        self.file_idx = file_idx
        self.n_files = n_files
        self.idx = bootstrap_draw_indices(n_files, draws, seed)
        self._bootstrap_mean = bootstrap_mean

    def _sums(self, mask: np.ndarray, values: np.ndarray):
        f = self.file_idx[mask]
        n = np.bincount(f, minlength=self.n_files).astype(np.float64)
        s = np.bincount(f, weights=values[mask].astype(np.float64), minlength=self.n_files)
        return n, s

    def draws(self, mask: np.ndarray, values: np.ndarray) -> np.ndarray:
        n, s = self._sums(mask, values)
        return self._bootstrap_mean(n, s, self.idx)

    @staticmethod
    def interval(draws: np.ndarray):
        ok = draws[~np.isnan(draws)]
        if ok.size == 0:
            return None
        return [float(np.percentile(ok, 2.5)), float(np.percentile(ok, 97.5))]

    def mean(self, mask: np.ndarray, values: np.ndarray) -> dict:
        n = int(mask.sum())
        if n == 0:
            return {"n": 0}
        return {"n": n, "mean": float(values[mask].mean()), "ci95": self.interval(self.draws(mask, values))}


def margin_block(ev: Evaluator, a: dict, mask: np.ndarray) -> dict:
    """Wiederholung von par.3 auf der Teilmenge ``mask``."""
    dev0, dev1 = mask & (a["dev_player"] == 0), mask & (a["dev_player"] == 1)
    decided = mask & a["decided"]
    out = {
        "dev_margin": ev.mean(mask, a["dev_margin"]),
        "dev_side_win_rate": ev.mean(decided, a["dev_win"]),
        "dev_score": ev.mean(mask, a["dev_score"]),
        "other_score": ev.mean(mask, a["other_score"]),
        "dev_margin_sd": float(a["dev_margin"][mask].std(ddof=1)) if mask.sum() > 1 else None,
        "n_dev_board0": int(dev0.sum()),
        "n_dev_board1": int(dev1.sum()),
    }
    if dev0.any() and dev1.any():
        point = (a["m0"][dev0].mean() - a["m0"][dev1].mean()) / 2.0
        draws = (ev.draws(dev0, a["m0"]) - ev.draws(dev1, a["m0"])) / 2.0
        out["dev_margin_seat_adjusted"] = {"mean": float(point), "ci95": ev.interval(draws)}
    return out


def site_block(ev: Evaluator, a: dict, mask: np.ndarray) -> dict:
    """Beschreibung der Abweichzuege auf der Teilmenge ``mask`` (nur Records mit Q-Vektor)."""
    ok = mask & a["site_ok"]
    visited = ok & a["played_visited"]
    unvisited = ok & ~a["played_visited"]
    out = {
        "n_sites": int(ok.sum()),
        "share_played_visited": ev.mean(ok, a["played_visited"].astype(np.float64)),
        "legal": quantile_block(a["legal"][ok]),
        "n_visited": quantile_block(a["n_visited"][ok]),
        "p_played": quantile_block(a["p_played"][ok]),
        "policy_rank": quantile_block(a["policy_rank"][ok]),
        "policy_rank_relative": quantile_block(a["policy_rank"][ok] / np.maximum(a["n_candidates"][ok], 1)),
        "visited": {
            "q_loss": quantile_block(a["q_loss"][visited]),
            "share_q_loss_zero": ev.mean(visited, (a["q_loss"] == 0).astype(np.float64)),
            "rank_visited": quantile_block(a["rank_visited"][visited]),
            "p_played": quantile_block(a["p_played"][visited]),
            "dev_margin": ev.mean(visited, a["dev_margin"]),
        },
        "unvisited": {
            "vmix_gap": quantile_block(a["q_loss"][unvisited]),
            "p_played": quantile_block(a["p_played"][unvisited]),
            "dev_margin": ev.mean(unvisited, a["dev_margin"]),
        },
    }
    return out


def tercile_block(ev: Evaluator, a: dict, mask: np.ndarray, key: str) -> dict:
    """Margin der abweichenden Seite je Terzil von ``key``; Schnitte am vollen Satz, nicht je Ziehung."""
    if mask.sum() < 3:
        return {"n": int(mask.sum())}
    cuts = np.percentile(a[key][mask], [100 / 3, 200 / 3])
    group = (a[key] > cuts[0]).astype(int) + (a[key] > cuts[1]).astype(int)
    out = {"cuts": [float(c) for c in cuts], "terciles": []}
    for t in range(3):
        sub = mask & (group == t)
        out["terciles"].append({
            "dev_margin": ev.mean(sub, a["dev_margin"]),
            "dev_side_win_rate": ev.mean(sub & a["decided"], a["dev_win"]),
            key: quantile_block(a[key][sub]),
        })
    return out


def parse_corpus(spec: str) -> tuple[str, str]:
    label, sep, pattern = spec.partition("=")
    if not sep or not label or not pattern:
        raise argparse.ArgumentTypeError("erwartet <kennung>=<glob>")
    return label, pattern


def main(argv=None) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--corpus", action="append", type=parse_corpus, required=True,
                    help="<kennung>=<glob>, mehrfach (z.B. s1=data/selfplay_g2-b90s1-policy_*.pkl)")
    ap.add_argument("--out", required=True)
    ap.add_argument("--workers", type=int, default=4)
    ap.add_argument("--every", type=int, default=1, help="nur jede N-te Datei je Kennung (Probelauf)")
    ap.add_argument("--bootstrap", type=int, default=2000)
    ap.add_argument("--seed", type=int, default=20261219)
    ap.add_argument("--side-load", default="", help="Nebenlast waehrend des Laufs, Freitext fuers Artefakt")
    args = ap.parse_args(argv)

    t0, c0 = time.time(), time.process_time()
    tasks, files_per_label = [], {}
    for label, pattern in args.corpus:
        files = sorted(glob.glob(pattern))[::max(1, args.every)]
        files_per_label[label] = len(files)
        tasks.extend((label, f) for f in files)
    if not tasks:
        raise SystemExit("keine Dateien gefunden")
    print(f"[deviation_cost] Dateien {len(tasks)} {files_per_label}, Prozesse {args.workers}", flush=True)

    rows, row_file, row_label = [], [], []
    counts: Counter = Counter()
    file_names: list[str] = []
    worker_cpu = 0.0
    with multiprocessing.Pool(max(1, args.workers)) as pool:
        for i, res in enumerate(pool.imap_unordered(read_file, tasks, chunksize=4), 1):
            counts.update(res["counts"])
            worker_cpu += res["cpu_s"]
            if res["games"]:
                file_names.append(f'{res["label"]}/{res["file"]}')
                for g in res["games"]:
                    rows.append(g)
                    row_file.append(len(file_names) - 1)
                    row_label.append(res["label"])
            if i % 50 == 0 or i == len(tasks):
                print(f"[deviation_cost] {i}/{len(tasks)} Dateien, {len(rows)} Partien, "
                      f"{time.time() - t0:.0f} s", flush=True)
    if not rows:
        raise SystemExit("keine Partie mit Weg-C-Abweichung gefunden")

    def column(key, default=0.0, dtype=np.float64):
        return np.array([default if r.get(key) is None else r[key] for r in rows], dtype=dtype)

    a = {k: column(k) for k in ("legal", "n_candidates", "n_visited", "n_unvisited", "visited_ties", "q_loss",
                                "rank_visited", "p_played", "policy_rank", "m0", "dev_margin", "dev_score",
                                "other_score", "share_before")}
    a["site_ok"] = column("site_ok", False, bool)
    a["played_visited"] = column("played_visited", False, bool)
    a["dev_player"] = column("dev_player", 0, np.int64)
    a["round"] = column("round", 0, np.int64)
    winner = np.array([-1 if r["winner"] not in (0, 1) else r["winner"] for r in rows], dtype=np.int64)
    a["decided"] = winner >= 0
    a["dev_win"] = (winner == a["dev_player"]).astype(np.float64)
    labels = np.array(row_label)
    ev = Evaluator(np.array(row_file, dtype=np.int64), len(file_names), args.bootstrap, args.seed)

    everything = np.ones(len(rows), dtype=bool)
    ok = a["site_ok"]
    visited = ok & a["played_visited"]
    visited_cap = int(a["n_visited"][ok & (a["n_unvisited"] > 0)].max()) if (ok & (a["n_unvisited"] > 0)).any() else None
    out = {
        "question": "Verteilung der Abweichkosten von Weg C: wie sehen die Abweichzuege aus?",
        "prereg": PREREG,
        "population": "je fertiger Partie der Record deviation.rel == 0 mit source wegc; Einheit: eine Abweichung "
                      "je Partie",
        "units": {
            "q_loss": "groesster Eintrag von root_child_q minus Eintrag des gespielten Zugs; Blattwert der Suche "
                      "auf 0 bis 1 aus Sicht der Seite am Zug; nur fuer besuchte Kinder eine Schaetzung des Zugs",
            "vmix_gap": "derselbe Abstand fuer UNBESUCHTE Kinder: Abstand des Sammelwerts v_mix zum besten "
                        "Eintrag, KEINE Schaetzung des gespielten Zugs",
            "rank_visited": "Rang des gespielten Zugs unter den besuchten Kindern (1 = bester)",
            "p_played": "Anteil des gespielten Zugs im Suchziel policy",
            "dev_margin": "Punkte je Partie, scores_unclamped, abweichende Seite minus andere",
        },
        "inputs": {"corpus": dict(args.corpus), "files_per_label": files_per_label, "every": args.every,
                   "n_files": len(tasks), "n_files_with_games": len(file_names)},
        "counts": dict(counts),
        "unvisited_detection": {
            "rule": "unbesucht = Wert ist der haeufigste mehrfach vorkommende Wert des Vektors",
            "max_n_visited_where_detected": visited_cap,
            "sites_without_shared_value": int((ok & (a["n_unvisited"] == 0)).sum()),
            "of_those_with_more_candidates_than_cap": int((ok & (a["n_unvisited"] == 0)
                                                           & (a["n_candidates"] > (visited_cap or 0))).sum()),
            "sites_with_ties_among_visited": int((ok & (a["visited_ties"] > 0)).sum()),
            "n_visited_histogram": {str(int(k)): int(v) for k, v in
                                    sorted(Counter(a["n_visited"][ok].astype(int).tolist()).items())},
        },
        "margin": {"total": margin_block(ev, a, everything)},
        "sites": {"total": site_block(ev, a, everything)},
        "share_records_before_site": ev.mean(everything, a["share_before"]),
        "by_q_loss_tercile_visited": tercile_block(ev, a, visited, "q_loss"),
        "by_p_played_tercile": tercile_block(ev, a, ok, "p_played"),
        "standard_metrics_note": "Punkte und Margin je Seite stehen in margin; Reihen-, Spalten-, Strafleisten- "
                                 "und Plattenpunkte-Auslastung nicht erhoben: die Sonde vergleicht keine Arme, "
                                 "sie beschreibt die Auswahl EINES Zugs je Partie.",
        "bootstrap": {"draws": args.bootstrap, "unit": "Datei", "seed": args.seed},
    }
    for label in files_per_label:
        out["margin"][label] = margin_block(ev, a, labels == label)
        out["sites"][label] = site_block(ev, a, labels == label)
    for rnd in ROUNDS:
        sub = a["round"] == rnd
        out["margin"][f"round_{rnd}"] = margin_block(ev, a, sub)
        out["sites"][f"round_{rnd}"] = site_block(ev, a, sub)
    wall = time.time() - t0
    out["laufzeit"] = {"wanduhr_s": round(wall, 1), "cpu_s": round(worker_cpu + time.process_time() - c0, 1),
                       "threads": max(1, args.workers), "s_je_partie": round(wall / len(rows), 4),
                       "nebenlast": args.side_load or "keine angegeben"}
    with open(args.out, "w", encoding="utf-8") as fh:
        json.dump(out, fh, ensure_ascii=False, indent=1)

    total_m, total_s = out["margin"]["total"], out["sites"]["total"]
    print(json.dumps({"counts": out["counts"], "unvisited_detection": {
        k: v for k, v in out["unvisited_detection"].items() if k != "n_visited_histogram"}}, ensure_ascii=False),
        flush=True)
    print(json.dumps({"dev_margin": total_m["dev_margin"], "seat_adjusted": total_m.get("dev_margin_seat_adjusted"),
                      "win_rate": total_m["dev_side_win_rate"]}, ensure_ascii=False), flush=True)
    print(json.dumps({"share_played_visited": total_s["share_played_visited"], "legal": total_s["legal"],
                      "q_loss_visited": total_s["visited"]["q_loss"], "p_played": total_s["p_played"]},
                     ensure_ascii=False), flush=True)
    print(json.dumps(out["laufzeit"], ensure_ascii=False), flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
