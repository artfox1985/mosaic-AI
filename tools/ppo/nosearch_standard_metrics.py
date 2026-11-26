# -*- coding: utf-8 -*-
"""tools/ppo/nosearch_standard_metrics.py -- die sechs Standard-Kennzahlen (CLAUDE.md) aus einem
`nosearch_match.py --log-games`-Artefakt, je MODELL ueber beide Sitze.

Anlass: PREREG_ppo_entity_training.md par.5/par.9.2 -- BatchEnv schrieb keine Partie-Logs, vier der
sechs Kennzahlen fehlten in P1. Seit 2026-11-24 liefert `BatchEnv.game_log` das Engine-Log im
Wortlaut der Arena (`state.rs::log_event`), `nosearch_match.py --log-games` legt es je Partie mit
`side_names`/`pair_index` ab.

KEIN eigener Parser, die Bausteine werden IMPORTIERT:
- Log-Regexe und Rundenpraefix: `analyze_game_log.PATTERNS` / `ROUND_PREFIX`.
- Wertungsplatten je Kriterium, Endwertung: `plate_points_from_arena.evaluate` (dort mit
  `seite` = Brett-Index).
- Kuppelraster aus dem Log: `column_build_structural_probe.reconstruct_game`, Spalten-Mapping
  `column_fill` / `struktur_kennzahlen` (Spalte = 2*tc + si%2). Zeilen analog
  Zeile = 2*sr + si//2 (`scoring.rs::build_grid`, so zitiert in tools/pattern_row_throughput.py:18).
- Blockstatistik: `block_stats.block_means`.

Gegenprobe (Abbruch bei Verstoss): ist "Vertikale Reihen" aktiv, MUSS die Endwertung 7 x volle
Spalten sein; ist "Horizontale Reihen" aktiv, 3 x volle Zeilen. So faellt ein Fehler in der
Rekonstruktion sofort auf, statt still falsche Spalten zu liefern.

Kennzahlen je Modell (Mittel je Partie und Seite) und gepaarte Differenz A - B (je Paar gemittelt,
dann ueber Bloecke zu `--block-size` Paaren; SE auf Block-Ebene):
1. Reihenauslastung: Zugziele der Steinnahme je Musterreihe 1-6 und Strafleiste (Anzahl Nahmen),
   volle Brettzeilen, maximale Zeilenfuellung, Zeilen >= 3 / >= 4.
2. Spaltenauslastung: volle Spalten, maximale Spaltenhoehe, Spalten >= 3 / >= 4.
3. Strafleistenauslastung: Strafpunkte (`total_floor`), Ueberlauf-Ereignisse (Nahmen mit
   "(+n Strafleiste)" plus direkte Strafleisten-Nahmen) und uebergelaufene Steine.
4. Punkte je Wertungsplatte, je Kriterium (Mittel ueber die Partien, in denen es aktiv war).
5. Eigene Punkte.  6. Margin.
Dazu Tiling-Punkte je Runde (`TILING_SCORE`), fuer den Loeser-Vergleich in Runde 4-5.

    python -X utf8 tools/ppo/nosearch_standard_metrics.py ARTEFAKT.json [--out bericht.json]
"""
from __future__ import annotations

import argparse
import json
import math
import pathlib
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[2]
for _p in (ROOT / "tools", ROOT / "tools" / "probes"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

from analyze_game_log import PATTERNS, ROUND_PREFIX  # noqa: E402
from block_stats import block_means  # noqa: E402
from column_build_structural_probe import column_fill, reconstruct_game, struktur_kennzahlen  # noqa: E402
from plate_points_from_arena import evaluate  # noqa: E402

VERTICAL = "Vertikale Reihen"
HORIZONTAL = "Horizontale Reihen"
TARGETS = [f"Reihe {k}" for k in range(1, 7)] + ["Strafleiste"]


def row_fill(cells) -> list[int]:
    """Brettzeile = 2*sr + si//2 (scoring.rs::build_grid)."""
    fill = [0] * 6
    for (r, _c, si) in cells:
        fill[2 * r + si // 2] += 1
    return fill


def hull_score_row6pair(cells) -> float:
    """Huellenmass H am Brett, Form Row6Pair, wie `envelope::envelope_score_in(board, Row6Pair)`
    (engine/src/envelope.rs): Rasterzelle (2*sr + si//2, 2*sc + si%2) wie `build_grid`; Huelle
    links r + c <= 5 plus (5,1), rechts r <= c plus (5,4); bestpassend = kleinere Abweichung
    (Zellen, in denen Huelle und Belegung verschieden sind), bei Gleichstand links (`pick_hull`
    ungespiegelt); H = (Kosten innen - Kosten aussen) / 62 mit Zellenkosten r + 1."""
    occ = {(2 * sr + si // 2, 2 * sc + si % 2) for (sr, sc, si) in cells}
    left = lambda r, c: r + c <= 5 or (r == 5 and c == 1)  # noqa: E731
    right = lambda r, c: r <= c or (r == 5 and c == 4)  # noqa: E731
    dev = lambda h: sum(1 for r in range(6) for c in range(6) if h(r, c) != ((r, c) in occ))  # noqa: E731
    hull = left if dev(left) <= dev(right) else right
    inside = sum(r + 1 for (r, c) in occ if hull(r, c))
    outside = sum(r + 1 for (r, c) in occ if not hull(r, c))
    return (inside - outside) / 62.0


def side_metrics(game: dict, seat: int, cells_by_name: dict) -> dict:
    name = game["names"][seat]
    ev = evaluate(game, seat)
    cols = struktur_kennzahlen(column_fill(cells_by_name.get(name, set())))
    rf = row_fill(cells_by_name.get(name, set()))
    targets = {t: 0 for t in TARGETS}
    overflow_events = overflow_stones = 0
    tiling_by_round = {str(r): 0 for r in range(1, 6)}
    for raw in game.get("log") or []:
        if raw.startswith("#"):
            continue
        m = ROUND_PREFIX.match(raw)
        rnd, text = (m.group(1), m.group(2)) if m else (None, raw)
        for key in ("SUN_TAKE", "MOON_GLOBAL_TAKE"):
            t = PATTERNS[key].match(text)
            if t and t.group("name") == name:
                targets[t.group("dest")] += 1
                if t.group("dest") == "Strafleiste":
                    overflow_events += 1
                    overflow_stones += int(t.group("n"))
                elif t.group("overflow"):
                    overflow_events += 1
                    overflow_stones += int(t.group("overflow"))
                break
        ts = PATTERNS["TILING_SCORE"].match(text)
        if ts and ts.group("name") == name and rnd in tiling_by_round:
            tiling_by_round[rnd] += int(ts.group("pts"))
    crit = ev["je_kriterium"]
    if VERTICAL in crit and crit[VERTICAL] != 7 * cols["volle_spalten"]:
        raise SystemExit(f"Gegenprobe Spalten verletzt: Seed {game['game_seed']} {name}: "
                         f"{crit[VERTICAL]} Pkt gegen {cols['volle_spalten']} volle Spalten")
    full_rows = sum(1 for f in rf if f == 6)
    if HORIZONTAL in crit and crit[HORIZONTAL] != 3 * full_rows:
        raise SystemExit(f"Gegenprobe Zeilen verletzt: Seed {game['game_seed']} {name}: "
                         f"{crit[HORIZONTAL]} Pkt gegen {full_rows} volle Zeilen")
    out = {
        "points": ev["punkte"], "margin": ev["marge"], "win": ev["sieg"],
        "floor_penalty": ev["boden"], "overflow_events": overflow_events, "overflow_stones": overflow_stones,
        "full_rows": full_rows, "max_row_fill": max(rf), "rows_ge3": sum(1 for f in rf if f >= 3),
        "rows_ge4": sum(1 for f in rf if f >= 4),
        "full_columns": cols["volle_spalten"], "max_column_height": cols["max_hoehe"],
        "columns_ge3": cols["teilspalten_ge3"], "columns_ge4": cols["teilspalten_ge4"],
        "plate_points_total": ev["platten"],
        "hull_h_row6pair": hull_score_row6pair(cells_by_name.get(name, set())),
    }
    for t in TARGETS:
        out["takes_" + t.replace(" ", "_").lower()] = targets[t]
    for r, v in tiling_by_round.items():
        out[f"tiling_points_r{r}"] = v
    out["tiling_points_r45"] = tiling_by_round["4"] + tiling_by_round["5"]
    return out, crit


def mean_se(xs):
    n = len(xs)
    if n == 0:
        return None, None
    m = sum(xs) / n
    if n < 2:
        return m, None
    sd = math.sqrt(sum((x - m) ** 2 for x in xs) / (n - 1))
    return m, sd / math.sqrt(n)


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("artifact")
    ap.add_argument("--block-size", type=int, default=None, help="Paare je Block (Default: aus dem Artefakt)")
    ap.add_argument("--out", default=None)
    args = ap.parse_args(argv)
    t0, c0 = time.monotonic(), time.process_time()
    art = json.loads(pathlib.Path(args.artifact).read_text(encoding="utf-8"))
    games = art.get("games")
    if not games:
        raise SystemExit("Artefakt ohne `games` -- nosearch_match.py mit --log-games laufen lassen")
    bs = args.block_size or art.get("block_size", 5)
    name_a, name_b = art["name_a"], art["name_b"]
    per_model = {name_a: [], name_b: []}
    crit_by_model = {name_a: {}, name_b: {}}
    pairs: dict[int, list[tuple[dict, dict]]] = {}
    for g in games:
        if g.get("truncated"):
            continue
        cells = reconstruct_game(g["log"])
        recs = {}
        for seat in (0, 1):
            model = g["side_names"][seat]
            rec, crit = side_metrics(g, seat, cells)
            per_model[model].append(rec)
            for k, v in crit.items():
                crit_by_model[model].setdefault(k, []).append(v)
            recs[model] = rec
        pairs.setdefault(g["pair_index"], []).append((recs[name_a], recs[name_b]))
    keys = list(per_model[name_a][0].keys())
    order = sorted(pairs)
    report = {"tool": "nosearch_standard_metrics", "artifact": args.artifact, "name_a": name_a,
              "name_b": name_b, "games": len(games), "pairs": len(order), "block_size": bs,
              "per_model": {}, "plate_criteria": {}, "diff_a_minus_b": {}}
    for model, recs in per_model.items():
        report["per_model"][model] = {k: mean_se([r[k] for r in recs])[0] for k in keys}
        report["plate_criteria"][model] = {k: {"mean": mean_se(v)[0], "n": len(v)}
                                           for k, v in sorted(crit_by_model[model].items())}
    for k in keys:
        per_pair = [sum(a[k] - b[k] for a, b in pairs[p]) / len(pairs[p]) for p in order]
        m, se = mean_se(block_means(per_pair, bs))
        report["diff_a_minus_b"][k] = {"mean": m, "block_se": se, "blocks": len(block_means(per_pair, bs))}
    wall = time.monotonic() - t0
    report["laufzeit"] = {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - c0, 1),
                          "threads": 1, "s_je_partie": round(wall / max(1, len(games)), 4)}
    w = max(len(k) for k in keys)
    print(f"{'Kennzahl':<{w}}  {name_a[:18]:>18}  {name_b[:18]:>18}  {'A-B':>8}  {'Block-SE':>8}")
    for k in keys:
        a, b = report["per_model"][name_a][k], report["per_model"][name_b][k]
        d = report["diff_a_minus_b"][k]
        se = "-" if d["block_se"] is None else f"{d['block_se']:.3f}"
        print(f"{k:<{w}}  {a:>18.3f}  {b:>18.3f}  {d['mean']:>+8.3f}  {se:>8}")
    print("Wertungsplatten je Kriterium (Mittel ueber Partien mit aktivem Kriterium, n = Seiten):")
    for crit in sorted(set(report["plate_criteria"][name_a]) | set(report["plate_criteria"][name_b])):
        ca = report["plate_criteria"][name_a].get(crit, {})
        cb = report["plate_criteria"][name_b].get(crit, {})
        print(f"  {crit:<22} A {ca.get('mean', float('nan')):7.3f} (n {ca.get('n', 0)})   "
              f"B {cb.get('mean', float('nan')):7.3f} (n {cb.get('n', 0)})")
    if args.out:
        pathlib.Path(args.out).write_text(json.dumps(report, indent=1), encoding="utf-8")
        print(f"Bericht {args.out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
