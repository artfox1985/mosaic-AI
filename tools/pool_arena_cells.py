# -*- coding: utf-8 -*-
"""Poolt die Arena-Artefakte einer Zelle ueber ihre Seeds: Siege, Margin auf Blockebene, die sechs Standard-Kennzahlen.

Liest je Tag `evaluations/artifacts/<prefix>_<tag>_*{fixed200,columns,plate_points,rounds}.json`, wie sie
`tools/chains/entity_g4_cell_arena.ps1` schreibt. Einheit der Margin: Punkte je Partie, Seite A minus Seite B, Blockgroesse 5 Paare.

  python -X utf8 tools/pool_arena_cells.py g4_b08 t128,t129
"""
from __future__ import annotations

import glob
import json
import math
import sys
from collections import defaultdict

ARTIFACTS = "evaluations/artifacts/"
COLUMN_KEYS = ("spalten_max_hoehe", "spalten_ge4", "spalten_ge3", "zeilen_voll", "zeilen_fuellung_summe",
               "lange_reihen_vollendet", "lange_reihen_begonnen")
MATCH_KEYS = ("avg_score_a", "avg_score_b", "avg_floor_a", "avg_floor_b", "pair_a_sweeps_b", "pair_b_sweeps_c", "pair_splits",
              "report_mcnemar_p")


def describe(values: list[float]) -> str:
    mean = sum(values) / len(values)
    se = math.sqrt(sum((v - mean) ** 2 for v in values) / (len(values) - 1) / len(values))
    return f"{mean:+.2f} SE {se:.2f} z {mean / se:+.2f} n {len(values)}"


def load(prefix: str, tag: str, kind: str) -> dict:
    with open(glob.glob(f"{ARTIFACTS}{prefix}_{tag}_*{kind}.json")[0], encoding="utf-8") as f:
        return json.load(f)


def main() -> None:
    prefix, tags = sys.argv[1], sys.argv[2].split(",")
    blocks_all, wins = [], [0, 0]
    rounds, by_field = [], defaultdict(list)
    for tag in tags:
        d = load(prefix, tag, "fixed200")
        blocks = defaultdict(list)
        for p in d["per_pair_scores"]:
            blocks[p["pair_index"] // 5].append((p["a_score"] - p["b_score"]) / 2)
        means = [sum(v) / len(v) for v in blocks.values()]
        blocks_all += means
        wins[0] += d["a_wins_total"]
        wins[1] += d["b_wins_total"]
        print(tag, d["name_a"], d["name_b"], d["a_wins_total"], d["b_wins_total"], describe(means), {k: d[k] for k in MATCH_KEYS}, d["laufzeit"])
        for name, side in load(prefix, tag, "columns")["arme"]["(einarmig)"]["seiten"].items():
            k = side["kennzahlen_mittel"]
            print("  ", "A" if name == d["name_a"] else "B", "voll", side["volle_spalten"], {x: round(k[x], 3) for x in COLUMN_KEYS})
        paired = list(load(prefix, tag, "plate_points")["modell_reports"].values())[0]["gepaart"]
        sign = 1 if paired["a"] == d["name_a"] else -1
        if not any("se_block" in v for v in paired["felder"].values()):
            print("   ACHTUNG: z der Felder ueber Paare statt Bloecke; plate_points_from_arena.py --block 5 neu laufen lassen")
        for key, v in list(paired["felder"].items()) + list(paired["je_kriterium"].items()):
            by_field[key].append((sign * v["mittel"], v.get("se_block") or v["se"], v["n_paare"]))
        rounds.append(load(prefix, tag, "rounds")["reports"][0])
    print("POOL", wins, describe(blocks_all))
    print("A minus B:")
    for key, v in by_field.items():
        n = sum(x[2] for x in v)
        mean, se = sum(x[0] * x[2] for x in v) / n, sum((x[1] * x[2]) ** 2 for x in v) ** 0.5 / n
        print("  ", key, f"{mean:+.2f} z {mean / se:+.1f} n {n}" if se else mean)
    tables = [{(x["metric"], x["round"]): x for x in r["rows"] if "mean_a" in x} for r in rounds]
    print("je Runde, ACHTUNG Vorzeichen B minus A, A =", rounds[0]["name_a"])
    for key in tables[0]:
        if key[0] in ("net", "rows_completed", "floor_drafts", "draw_cost"):
            mean = sum(t[key]["mean"] for t in tables) / len(tables)
            se = sum(t[key]["se"] ** 2 for t in tables) ** 0.5 / len(tables)
            print("  ", key, f"{mean:+.3f}", f"z {mean / se:+.1f}" if se else "")


if __name__ == "__main__":
    main()
