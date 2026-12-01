# -*- coding: utf-8 -*-
"""K6b-Auswertung eines gepaarten Arena-Artefakts (`tools/paired_gating.py --log-games`).

PREREG_entity_search_generations.md par.4 (K6b) verlangt neben dem SPRT-Entscheid: Siege, Margin je
Partie auf Block-Ebene mit Block-SE, Ziehungen je Partie und Strafpunkte durch Ziehen je Seite, die
Zaehler der Logzeile `[stack_chance]` und Sekunden je Partie.

Grundmengen und Einheiten:
  * Margin: je Partie Punkte(B) - Punkte(A) (Endstand `scores`, Seite B = Kandidat); Block = ein
    Block von paired_gating (`block_seed`), Blockmittel ueber seine Partien, SE = Standardabweichung
    der Blockmittel / sqrt(Zahl der Bloecke).
  * Ziehungen: Logzeilen "Kachel vom Stapel gezogen" je Partie und Seite. Jede Ziehung kostet 1 Punkt
    (`game.rs::execute_draw_stack_peek`), ausser bei Stand 0. `draw_points_max` = Zahl der Ziehungen
    (Obergrenze), `draws_to_zero` = Ziehungen mit "-> 0 Gesamt" (darunter die moeglicherweise freien).
  * `[stack_chance]`: Summe der Zaehler je Seite ueber alle Partien (Format
    `net_mcts::format_stack_chance_line`).

Aufruf: python -X utf8 tools/probes/stack_chance_from_arena.py <artefakt.json> [weitere ...]
Mehrere Artefakte werden zusaetzlich gepoolt (Bloecke beider Laeufe zusammen).
"""
import json
import math
import re
import statistics
import sys
from collections import defaultdict

DRAW_RE = re.compile(r"📦 (?P<name>\S+): \d+\. Kachel vom Stapel gezogen .*→ (?P<score>-?\d+) Gesamt")
SC_RE = re.compile(r"\[stack_chance\] p0 (?P<p0>.*?) \| p1 (?P<p1>.*)$")
SC_FIELDS = ("dn", "dp", "dnew", "sn", "sp", "snew", "scap")


def analyse(arts):
    blocks = defaultdict(list)
    draws = {"A": 0, "B": 0}
    to_zero = {"A": 0, "B": 0}
    sc = {"A": defaultdict(int), "B": defaultdict(int)}
    sc_games = 0
    wins = {"A": 0, "B": 0, "draw": 0}
    n_games = 0
    wall = 0.0
    for art in arts:
        name_a = art["name_a"]
        wall += float((art.get("laufzeit") or {}).get("wanduhr_s") or 0.0)
        for g in art["games"]:
            n_games += 1
            board_side = ["A" if g["side_names"][b] == name_a else "B" for b in (0, 1)]
            sa = g["scores"][board_side.index("A")]
            sb = g["scores"][board_side.index("B")]
            blocks[(art["base_seed"], g["block_seed"])].append(sb - sa)
            w = g.get("winner")
            if w in (0, 1):
                wins[board_side[w]] += 1
            else:
                wins["draw"] += 1
            names = g["names"]
            for line in g.get("log") or []:
                m = DRAW_RE.search(line)
                if m and m.group("name") in names:
                    s = board_side[names.index(m.group("name"))]
                    draws[s] += 1
                    if int(m.group("score")) == 0:
                        to_zero[s] += 1
                    continue
                m = SC_RE.search(line)
                if m:
                    sc_games += 1
                    for b, part in ((0, m.group("p0")), (1, m.group("p1"))):
                        for tok in part.split():
                            if "=" in tok:
                                k, v = tok.split("=", 1)
                                sc[board_side[b]][k] += int(v)
    means = [statistics.fmean(v) for v in blocks.values()]
    se = statistics.stdev(means) / math.sqrt(len(means)) if len(means) > 1 else float("nan")
    m = statistics.fmean(means) if means else float("nan")
    return {
        "n_games": n_games,
        "n_blocks": len(means),
        "wins": wins,
        "margin_b_minus_a_block_mean": m,
        "margin_block_se": se,
        "margin_ci95": [m - 1.96 * se, m + 1.96 * se],
        "draws_per_game": {s: draws[s] / n_games for s in draws} if n_games else {},
        "draws_total": draws,
        "draw_points_max": draws,
        "draws_to_zero": to_zero,
        "stack_chance_games": sc_games,
        "stack_chance": {s: {k: sc[s][k] for k in SC_FIELDS} for s in sc},
        "s_per_game": wall / n_games if n_games else None,
    }


def main():
    arts = [json.load(open(p, encoding="utf-8")) for p in sys.argv[1:]]
    out = {}
    for p, a in zip(sys.argv[1:], arts):
        r = analyse([a])
        r["sprt_verdict"] = a.get("sprt_verdict")
        r["sprt_llr"] = a.get("sprt_llr")
        r["done_pairs"] = a.get("done_pairs")
        out[p] = r
    if len(arts) > 1:
        out["pooled"] = analyse(arts)
    print(json.dumps(out, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
