"""Auswertung einer `frozen_referee_match`-Serie mit gespiegelten Seeds (jeder Seed zweimal, beide Sitzordnungen).

Anlass (PREREG_entity_net_tiling.md par.4i-h-11, 2026-12-19): Kanten gegen das EINGEFRORENE v35-b16 laufen ueber den
Referee; die Kennzahlen-Werkzeuge der gepaarten Arena (`arena_round_breakdown`, `arena_column_probe`,
`plate_points_from_arena`) lesen dessen Format nicht (`name_a`/`names` fehlen). Diese Sonde rechnet aus dem
Referee-Artefakt:

- gepaarte Margin A minus Gegenseite je Seed (Mittel der zwei Sitzordnungen), Bloecke zu `--block` Seeds, Mittel,
  Standardfehler und z ueber die Bloecke (Grundmenge Seeds mit beiden Partien; Einheit Punkte je Partie);
- Anteil der Seeds, deren zwei Partien spiegelgleich enden (gleiche Endstaende vertauscht: beide Seiten haben dort
  vermutlich Zug fuer Zug gleich gespielt);
- die Standard-Kennzahlen je Seite ueber `anchor_arena._metrics` (Reihen, Spalten, Strafpunkte, Punkte, Margin) und
  Plattenpunkte je Kriterium ueber `plate_points_from_arena.evaluate` (dieselben Regexe wie die Bestandswerkzeuge);
- je Runde (seit 2026-12-20, fuer das Dashboard): die Posten aus `arena_round_breakdown.parse_game` je Seite und
  gepaart A minus B in denselben Bloecken wie die Margin (Grundmenge Bretter je Seite und Runde, Einheit Punkte bzw.
  Anzahl je Brett und Runde). Das Referee-Artefakt traegt kein `floor_per_round`; die Strafleiste je Runde wird aus
  dem Log rekonstruiert (`floor_from_log`): `floor_stones` = Steine am Rundenende (hoechstens 4), `floor_tiles` =
  deren Strafpunkte ohne Startspielerstein, dieselbe Einheit wie `floor_per_round` der gepaarten Arena. Waechter:
  Strafleisten-Punkte plus 2 fuer den Startspielerstein der Runde gleich der Zeile "Strafe -N Pkt".
"""
from __future__ import annotations

import argparse
import json
import math
import pathlib
import sys
from collections import defaultdict

_ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT / "tools"))
sys.path.insert(0, str(_ROOT / "tools" / "probes"))

from anchor_arena import _metrics  # noqa: E402
from plate_points_from_arena import evaluate  # noqa: E402
from arena_round_breakdown import KEYS as ROUND_KEYS, START_SCORE, parse_game  # noqa: E402

import re  # noqa: E402

ROUND_METRICS = list(ROUND_KEYS) + ["floor_stones"]
FLOOR_PENALTIES = (1, 2, 3, 4)  # engine/src/execution.rs add_to_penalty, pen_vals
MARKER_PENALTY = 2  # engine/src/board.rs FIRST_PLAYER_MARKER_PENALTY
SLOT_RE = re.compile(r"^\[R(\d)\] ⚠️  (?P<n>.+?): \d+× auf Strafleiste \(Slots \d+–(?P<b>\d+), -?\d+ Pkt Strafe\)")
UNPLACEABLE_RE = re.compile(r"^\[R(\d)\] ⚠️  (?P<n>.+?): Musterreihe \d \(\S+\) nicht platzierbar → (?P<k>\d+)× Strafleiste")
ROUND_PENALTY_RE = re.compile(r"^\[R(\d)\] (?P<n>.+?): Strafe -(?P<p>\d+) Pkt → ")
START_STONE_RE = re.compile(r"^\[R(\d)\] ❖ (?P<n>.+?): Startspielerstein genommen")


def floor_from_log(log: list[str], names: list[str]) -> tuple[list[list[int]], int]:
    """Steine auf der Strafleiste am Ende jeder Runde je Brett, dazu die Zahl der Brett-Runden, deren
    Rundenstrafe im Log NICHT aus Steinen plus Startspielerstein aufgeht (Waechter, soll 0 sein).

    Quellen im Log: "n× auf Strafleiste (Slots a–b ...)" setzt den Stand auf b (Drafting, Ueberlauf);
    "Musterreihe ... nicht platzierbar → k× Strafleiste" legt am Rundenende k Steine nach (ohne Slot-Zeile).
    """
    idx = {n: i for i, n in enumerate(names)}
    stones = [[0] * 5 for _ in names]
    penalty = [[0] * 5 for _ in names]
    start = [[0] * 5 for _ in names]
    for line in log:
        m = SLOT_RE.match(line)
        if m and m.group("n") in idx:
            stones[idx[m.group("n")]][int(m.group(1)) - 1] = int(m.group("b"))
            continue
        m = UNPLACEABLE_RE.match(line)
        if m and m.group("n") in idx:
            i, r = idx[m.group("n")], int(m.group(1)) - 1
            stones[i][r] = min(len(FLOOR_PENALTIES), stones[i][r] + int(m.group("k")))
            continue
        m = ROUND_PENALTY_RE.match(line)
        if m and m.group("n") in idx:
            penalty[idx[m.group("n")]][int(m.group(1)) - 1] = int(m.group("p"))
            continue
        m = START_STONE_RE.match(line)
        if m and m.group("n") in idx:
            start[idx[m.group("n")]][int(m.group(1)) - 1] = 1
    mismatches = sum(1 for i in range(len(names)) for r in range(5)
                     if sum(FLOOR_PENALTIES[:stones[i][r]]) + MARKER_PENALTY * start[i][r] != penalty[i][r])
    return stones, mismatches


def round_rows(by_seed: dict[int, list[dict]], seeds: list[int], name_a: str, name_b: str, block: int) -> dict:
    """Posten je Runde: Seitenmittel je Brett und gepaarte Differenz A minus B, Bloecke zu `block` Seeds.

    Waechter wie `arena_round_breakdown`: Stand nach Runde 5 plus Endwertung (bei 0 geklemmt) gleich `scores`.
    """
    side = {"A": defaultdict(list), "B": defaultdict(list)}
    per_seed_diff: dict[tuple, list[float]] = defaultdict(list)
    guards = {"games": 0, "balance_ok": 0, "floor_mismatch_board_rounds": 0}
    for s in seeds:
        seed_diff: dict[tuple, list[float]] = defaultdict(list)
        for g in by_seed[s]:
            ba = int(g["board_a"])
            names = [name_a, name_b] if ba == 0 else [name_b, name_a]
            stones, mismatches = floor_from_log(g.get("log") or [], names)
            guards["floor_mismatch_board_rounds"] += mismatches
            floor_points = [[sum(FLOOR_PENALTIES[:k]) for k in board] for board in stones]
            per, final, _ = parse_game({"names": names, "log": g.get("log") or [],
                                        "floor_per_round": floor_points})
            for i in range(2):
                for r in range(5):
                    per[i][r]["floor_stones"] = stones[i][r]
            guards["games"] += 1
            guards["balance_ok"] += int(all(
                g["scores"][i] == max(0, START_SCORE + sum(per[i][r]["net"] for r in range(5)) + (final[i] or 0))
                for i in range(2)))
            ia, ib = ba, 1 - ba
            for r in range(5):
                for k in ROUND_METRICS:
                    side["A"][(k, r)].append(per[ia][r][k])
                    side["B"][(k, r)].append(per[ib][r][k])
                    seed_diff[(k, r)].append(per[ia][r][k] - per[ib][r][k])
        for key, v in seed_diff.items():
            per_seed_diff[key].append(sum(v) / len(v))
    rows = []
    for (k, r), vals in sorted(per_seed_diff.items()):
        blocks = [sum(vals[i:i + block]) / len(vals[i:i + block]) for i in range(0, len(vals) - block + 1, block)]
        n = len(blocks)
        mean = sum(blocks) / n if n else float("nan")
        sd = math.sqrt(sum((x - mean) ** 2 for x in blocks) / (n - 1)) if n > 1 else float("nan")
        se = sd / math.sqrt(n) if n > 1 else float("nan")
        a_vals, b_vals = side["A"][(k, r)], side["B"][(k, r)]
        rows.append({"metric": k, "round": r + 1, "n_boards_per_side": len(a_vals),
                     "mean_a": sum(a_vals) / len(a_vals), "mean_b": sum(b_vals) / len(b_vals),
                     "diff_a_minus_b": mean, "se": se, "n_blocks": n,
                     "z": mean / se if se and se > 0 else None})
    return {"unit": "Punkte bzw. Anzahl je Brett und Runde; diff = A minus B, gepaart je Seed, Bloecke wie paired",
            "guards": guards, "rows": rows}

NAME_A = "EngineA"  # Name der In-Process-Seite im Log (frozen_referee_match `names`)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("artifact")
    ap.add_argument("--block", type=int, default=5, help="Seeds je Block")
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    d = json.load(open(a.artifact, encoding="utf-8"))
    # Namen, unter denen die Seiten im Log stehen: aus dem Artefakt (`namen`), sonst wie bisher.
    names = d.get("namen") or {}
    if names.get("artefakt"):
        name_a, name_b = names.get("seite_a") or NAME_A, names["artefakt"]
    else:
        manifest = json.load(open(pathlib.Path(d["artifact_dir"]) / "manifest.json", encoding="utf-8")) \
            if d.get("artifact_dir") else {}
        name_a, name_b = NAME_A, manifest.get("artefakt") or manifest.get("champion") or "ArtefaktB"
    games = d["games"]

    by_seed: dict[int, list[dict]] = defaultdict(list)
    for g in games:
        by_seed[int(g["seed"])].append(g)
    seeds = sorted(s for s, gs in by_seed.items() if len(gs) == 2)
    incomplete = sorted(s for s, gs in by_seed.items() if len(gs) != 2)

    def margin_a(g: dict) -> float:
        ba = int(g["board_a"])
        return float(g["scores"][ba] - g["scores"][1 - ba])

    per_seed = [sum(margin_a(g) for g in by_seed[s]) / 2.0 for s in seeds]
    mirrored = sum(1 for s in seeds
                   if list(by_seed[s][0]["scores"]) == list(reversed(by_seed[s][1]["scores"])))
    blocks = [sum(per_seed[i:i + a.block]) / len(per_seed[i:i + a.block])
              for i in range(0, len(per_seed) - a.block + 1, a.block)]
    n = len(blocks)
    mean = sum(blocks) / n if n else float("nan")
    sd = math.sqrt(sum((x - mean) ** 2 for x in blocks) / (n - 1)) if n > 1 else float("nan")
    se = sd / math.sqrt(n) if n > 1 else float("nan")
    wins_a = sum(1 for g in games if g["winner"] == int(g["board_a"]))

    side_metrics = _metrics(games, name_a, name_b)
    plates: dict[str, dict[str, list[float]]] = {name_a: defaultdict(list), name_b: defaultdict(list)}
    for g in games:
        ba = int(g["board_a"])
        log_names = [name_a, name_b] if ba == 0 else [name_b, name_a]
        for side, idx in ((name_a, ba), (name_b, 1 - ba)):
            sp = {"names": log_names, "log": g.get("log") or [], "scores": g["scores"], "winner": g["winner"],
                  "game_seed": g["seed"], "total_floor": [None, None]}
            ev = evaluate(sp, seite=idx)
            for k, v in (ev.get("je_kriterium") or {}).items():
                plates[side][k].append(float(v))
            if ev.get("platten") is not None:
                plates[side]["gesamt"].append(float(ev["platten"]))
    plate_means = {s: {k: sum(v) / len(v) for k, v in kv.items()} for s, kv in plates.items()}

    out = {
        "artifact": str(a.artifact).replace("\\", "/"),
        "side_a": name_a, "side_b": name_b,
        "base_set": f"{len(seeds)} Seeds mit beiden Sitzordnungen ({len(games)} Partien)",
        "unit": "Punkte je Partie, Margin Seite A minus Seite B",
        "paired": {"blocks": n, "block_seeds": a.block, "mean": mean, "sd": sd, "se": se,
                   "z": mean / se if se and se > 0 else None, "block_means": blocks},
        "wins_a": wins_a, "n_games": len(games),
        "mirrored_seeds": mirrored, "incomplete_seeds": incomplete,
        "kennzahlen": side_metrics,
        "plate_points_mean": plate_means,
        "rounds": round_rows(by_seed, seeds, name_a, name_b, a.block),
        "laufzeit_source": d.get("laufzeit"),
    }
    pathlib.Path(a.out).write_text(json.dumps(out, indent=1, ensure_ascii=False), encoding="utf-8")
    print(json.dumps({k: out[k] for k in ("base_set", "wins_a", "mirrored_seeds")}, ensure_ascii=False))
    print(f"gepaart A-B: {mean:+.2f} (SE {se:.2f}, z {out['paired']['z']}) ueber {n} Bloecke", flush=True)
    print(f"Runden-Waechter: {out['rounds']['guards']}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
