# -*- coding: utf-8 -*-
"""Margin der abweichenden Seite in Weg-C-Partien.

Frage (evaluations/PREREG_entity_g2_window.md par.8 Nr. 6, Messung (i)): wie
stark verschiebt der eine Abweichzug von Weg C den Ausgang gegen die Seite,
die abweicht? Die Wertziele aller Stellungen VOR der Abweichstelle tragen
diese Verschiebung.

Eingabe:
- gesicherte Log-Zeilen ``[deviate] quelle=... seed=... move=... runde=...
  index=... player=... legal=... candidates=...`` (engine/src/self_play.rs),
- die Record-Dateien derselben Erzeugung.

Zuordnung Zeile -> Partie: Partie-Seed = Klassen-Seed + Chunk + (g - 1) *
0x9E3779B97F4A7C15 modulo 2^64 (self_play.rs, Chunk-Schleife); Chunk und g
stehen in der ``game_id`` (``_c<chunk>_g<nr>``, g ab 1).

Nur lesend, ein Thread.
"""
from __future__ import annotations

import argparse
import glob
import json
import os
import random
import re
import sys
import time
from collections import defaultdict

_ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
sys.path.insert(0, _ROOT)

from corpus_io import load_records  # noqa: E402

GOLDEN = 0x9E3779B97F4A7C15
MASK64 = (1 << 64) - 1
LINE_RE = re.compile(
    r"^\[deviate\] quelle=(\S+) seed=(\d+) move=(\d+) runde=(\d+) index=(\d+) "
    r"player=(\d+) legal=(\d+) candidates=(\d+)")
GAME_ID_RE = re.compile(r"_c(\d+)_g(\d+)$")


def read_deviate_lines(path: str) -> dict[int, dict]:
    """Seed -> Felder der Zeile; Dubletten mit abweichendem Inhalt sind ein Fehler."""
    out: dict[int, dict] = {}
    with open(path, encoding="utf-8", errors="replace") as fh:
        for raw in fh:
            m = LINE_RE.match(raw.strip())
            if not m:
                continue
            row = {"source": m.group(1), "move": int(m.group(3)), "round": int(m.group(4)),
                   "index": int(m.group(5)), "player": int(m.group(6)), "legal": int(m.group(7))}
            seed = int(m.group(2))
            if seed in out and out[seed] != row:
                raise SystemExit(f"widerspruechliche Zeilen fuer seed {seed}")
            out[seed] = row
    return out


def game_seed(class_seed: int, game_id: str) -> int | None:
    m = GAME_ID_RE.search(game_id or "")
    if not m:
        return None
    chunk, number = int(m.group(1)), int(m.group(2))
    return (class_seed + chunk + (number - 1) * GOLDEN) & MASK64


def site_matches(records: list[dict], row: dict) -> bool | None:
    """Kontrolle: stimmen Spieler und Aktionszahl am ``move``-ten Drafting-Record
    (Startsetzungen nicht mitgezaehlt)? ``None``, wenn der Record fehlt."""
    moves = [r for r in records
             if isinstance(r.get("state"), dict) and r["state"].get("phase") == "drafting"
             and "start_by_search" not in r]
    if row["move"] < 1 or row["move"] > len(moves):
        return None
    rec = moves[row["move"] - 1]
    return rec.get("player") == row["player"] and len(rec.get("valid_actions") or []) == row["legal"]


def mean(xs):
    return sum(xs) / len(xs) if xs else None


def summarize(games: list[dict]) -> dict:
    d = [g["dev_margin"] for g in games]
    m0_dev0 = [g["m0"] for g in games if g["dev_player"] == 0]
    m0_dev1 = [g["m0"] for g in games if g["dev_player"] == 1]
    adj = None
    if m0_dev0 and m0_dev1:
        adj = (mean(m0_dev0) - mean(m0_dev1)) / 2.0
    decided = [g for g in games if g["winner"] in (0, 1)]
    return {
        "n_games": len(games),
        "n_dev_board0": len(m0_dev0),
        "n_dev_board1": len(m0_dev1),
        "dev_margin_mean": mean(d),
        "dev_margin_seat_adjusted": adj,
        "board0_margin_mean": mean([g["m0"] for g in games]),
        "dev_side_win_rate": mean([1.0 if g["winner"] == g["dev_player"] else 0.0 for g in decided]),
        "n_decided": len(decided),
    }


def bootstrap(by_file: dict[str, list[dict]], key: str, reps: int, rng: random.Random):
    files = sorted(by_file)
    vals = []
    for _ in range(reps):
        sample = []
        for _ in files:
            sample.extend(by_file[rng.choice(files)])
        v = summarize(sample)[key]
        if v is not None:
            vals.append(v)
    vals.sort()
    if not vals:
        return None
    return [vals[int(0.025 * (len(vals) - 1))], vals[int(0.975 * (len(vals) - 1))]]


def main(argv=None) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--lines", required=True)
    ap.add_argument("--glob", required=True, dest="pattern")
    ap.add_argument("--class-seed", type=int, required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--bootstrap", type=int, default=2000)
    ap.add_argument("--seed", type=int, default=20261202)
    args = ap.parse_args(argv)

    t0, c0 = time.time(), time.process_time()
    lines = read_deviate_lines(args.lines)
    files = sorted(glob.glob(args.pattern))
    print(f"[deviate_side_margin] Zeilen {len(lines)}, Dateien {len(files)}", flush=True)

    by_file: dict[str, list[dict]] = defaultdict(list)
    counts = defaultdict(int)
    site_ok = site_bad = site_missing = 0
    for i, path in enumerate(files, 1):
        per_game: dict[str, list[dict]] = defaultdict(list)
        for rec in load_records(path):
            per_game[rec.get("game_id")].append(rec)
        for gid, recs in per_game.items():
            counts["games_seen"] += 1
            last = recs[-1]
            if not last.get("completed", True):
                counts["not_completed"] += 1
                continue
            seed = game_seed(args.class_seed, gid)
            row = lines.get(seed) if seed is not None else None
            if row is None:
                counts["no_line"] += 1
                continue
            scores = last.get("scores_unclamped") or last.get("scores")
            if not scores or len(scores) != 2:
                counts["no_scores"] += 1
                continue
            ok = site_matches(recs, row)
            if ok is None:
                site_missing += 1
            elif ok:
                site_ok += 1
            else:
                site_bad += 1
            p = row["player"]
            by_file[os.path.basename(path)].append({
                "dev_player": p, "round": row["round"], "move": row["move"],
                "m0": float(scores[0]) - float(scores[1]),
                "dev_margin": float(scores[p]) - float(scores[1 - p]),
                "winner": last.get("winner"),
            })
        if i % 10 == 0 or i == len(files):
            print(f"[deviate_side_margin] {i}/{len(files)} Dateien, "
                  f"{sum(len(v) for v in by_file.values())} Partien zugeordnet", flush=True)

    games = [g for v in by_file.values() for g in v]
    rng = random.Random(args.seed)
    total = summarize(games)
    total["ci95_dev_margin_mean"] = bootstrap(by_file, "dev_margin_mean", args.bootstrap, rng)
    total["ci95_dev_margin_seat_adjusted"] = bootstrap(by_file, "dev_margin_seat_adjusted", args.bootstrap, rng)
    total["ci95_dev_side_win_rate"] = bootstrap(by_file, "dev_side_win_rate", args.bootstrap, rng)
    per_round = {}
    for rnd in sorted({g["round"] for g in games}):
        sub = [g for g in games if g["round"] == rnd]
        per_round[str(rnd)] = summarize(sub)
    wall = time.time() - t0
    out = {
        "question": "Margin der abweichenden Seite in Weg-C-Partien (PREREG_entity_g2_window.md par.8 Nr. 6)",
        "unit": "Punkte je Partie, scores_unclamped, abweichende Seite minus andere",
        "population": "fertige Partien mit gesicherter [deviate]-Zeile",
        "inputs": {"lines": args.lines, "glob": args.pattern, "class_seed": args.class_seed,
                   "n_lines": len(lines), "n_files": len(files), "n_files_with_games": len(by_file)},
        "counts": dict(counts),
        "site_check": {"match": site_ok, "mismatch": site_bad, "record_missing": site_missing},
        "mean_move_of_deviation": mean([g["move"] for g in games]),
        "total": total,
        "per_round_of_deviation": per_round,
        "bootstrap": {"reps": args.bootstrap, "unit": "Datei", "seed": args.seed},
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - c0, 1), "threads": 1,
                     "s_je_partie": round(wall / max(1, len(games)), 4),
                     "nebenlast": "g2-Sockel-Erzeugung lief parallel (10 Threads), Laufzeit gebremst zu lesen"},
    }
    with open(args.out, "w", encoding="utf-8") as fh:
        json.dump(out, fh, ensure_ascii=False, indent=1)
    print(json.dumps({k: out[k] for k in ("counts", "site_check", "mean_move_of_deviation", "total")},
                     ensure_ascii=False, indent=1), flush=True)
    print(json.dumps(per_round, ensure_ascii=False), flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
