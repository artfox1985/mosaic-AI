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
  Plattenpunkte je Kriterium ueber `plate_points_from_arena.evaluate` (dieselben Regexe wie die Bestandswerkzeuge).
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
        "laufzeit_source": d.get("laufzeit"),
    }
    pathlib.Path(a.out).write_text(json.dumps(out, indent=1, ensure_ascii=False), encoding="utf-8")
    print(json.dumps({k: out[k] for k in ("base_set", "wins_a", "mirrored_seeds")}, ensure_ascii=False))
    print(f"gepaart A-B: {mean:+.2f} (SE {se:.2f}, z {out['paired']['z']}) ueber {n} Bloecke", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
