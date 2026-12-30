"""Rundenweise Auswertung einer gepaarten Arena aus dem mitgeschriebenen Partie-Log (`--log-games`).

Anlass (Nutzer 2026-12-04): Arenen sollen je Runde gelesen werden, nicht nur als Mittel ueber die Partie.
Reiner Log-Parser, keine Engine, kein Netz: jede Zeile traegt ihr Rundenkuerzel `[Rn]`.

Grundmenge: Bretter je Modell und Runde; jede Partie liefert jedem Modell genau ein Brett.
Einheit: Punkte bzw. Anzahl je Brett und Runde. Gepaart: B minus A innerhalb derselben Partie, gemittelt je
Block (`block_seed`), Mittel/SE/z ueber die Blockmittel.

Seitenzuordnung: `names[i]` (Log-Name) gehoert zu `side_names[i]` (Modell); geprueft an Endstand und `scores`.
Rundensaldo: der Stand wird aus dem Log mitgefuehrt (Startstand START_SCORE, Tiling- und Spezial-Punkte addiert,
die Zeilen "Strafe ... → T Gesamt" und "Kachel vom Stapel gezogen ... → T Gesamt" setzen ihn auf T, weil der Stand im
Spiel bei 0 geklemmt wird und die Rohsumme der Posten ihn sonst unterschaetzt). Die Posten-Zeilen (Strafe,
Stapelzug) bleiben Rohwerte aus dem Log.
Waechter: Stand nach Runde 5 plus Endwertung muss den Endstand des Logs und `scores` ergeben; Abweichungen werden
gezaehlt.

Aufruf:  python -X utf8 tools/probes/arena_round_breakdown.py <paired_*.json> [...] --out <artefakt.json>
Mehrere Artefakte derselben Paarung (gleiches A/B-Schema, z. B. zwei Seeds) werden zusaetzlich gepoolt, wenn
`--pool-label` gesetzt ist; A und B sind dann die Rollen (`name_a`, `name_b`), nicht die Modellnamen.
"""
import argparse
import json
import math
import re
import statistics
import time
from collections import defaultdict

ROUND_RE = re.compile(r"^\[R(\d)\] (.*)$")
START_SCORE = 5  # gelesen im Log: "aktuell 5 Pkt" vor dem ersten punktewirksamen Ereignis
TILING_RE = re.compile(r"^🎯 (?P<n>.+?): \+(?P<p>\d+) Pkt \((?P<rest>.*)\)$")
SPECIAL_RE = re.compile(r"^⭐ (?P<n>.+?): \+(?P<p>\d+) Spezial-Punkte")
PENALTY_RE = re.compile(r"^(?P<n>.+?): Strafe -(?P<p>\d+) Pkt → (?P<t>-?\d+) Gesamt$")
DRAW_RE = re.compile(r"^📦 (?P<n>.+?): \d+\. Kachel vom Stapel gezogen .*?−(?P<p>\d+) Pkt → (?P<t>-?\d+) Gesamt")
DRAFT_RE = re.compile(r"^(?:☀️|🌙)\s+(?P<n>.+?): (?P<k>\d+) ?(?:\([^)]*\))?× \S+ von .*? → "
                      r"(?:Reihe (?P<row>\d) \[(?P<a>\d)/(?P<b>\d)\]|(?P<floor>Strafleiste))")
FINAL_RE = re.compile(r"^🏆 (?P<n>.+?): Endwertung (?P<p>-?\d+) Pkt → Gesamt: (?P<t>-?\d+) Pkt$")
START_RE = re.compile(r"^❖ (?P<n>.+?): Startspielerstein genommen")
DOME_RE = re.compile(r"^(?P<n>.+?): Kachel \d+ → Slot ")
H_RE = re.compile(r"(\d+) horizontal")
V_RE = re.compile(r"(\d+) vertikal")

METRICS = [
    ("net", "Rundensaldo (Stand nach der Runde minus Stand davor)"),
    ("tiling_points", "Tiling-Punkte"),
    ("tiling_horizontal", "davon horizontaler Anteil"),
    ("tiling_vertical", "davon vertikaler Anteil"),
    ("placements", "gelegte Steine im Tiling (Anzahl)"),
    ("special_points", "Spezial-Punkte (Kuppel-Bonus)"),
    ("penalty", "Rundenstrafe (positiv gezaehlt, inkl. Startspielerstein)"),
    ("draw_cost", "Kosten gezogener Kuppelplatten (positiv)"),
    ("floor_tiles", "Strafleisten-Punkte ohne Startspielerstein (Record floor_per_round, positiv; KEINE Steinzahl)"),
    ("rows_completed", "im Drafting vollgemachte Musterreihen (Anzahl)"),
    ("long_draft_tiles", "Drafting-Zuege in Reihe 4-6 (Anzahl)"),
    ("short_draft_tiles", "Drafting-Zuege in Reihe 1-3 (Anzahl)"),
    ("floor_drafts", "Drafting-Zuege direkt auf die Strafleiste (Anzahl)"),
    ("start_stone", "Startspielerstein genommen (0/1)"),
    ("domes_placed", "gelegte Kuppelplatten (Anzahl)"),
]
KEYS = [k for k, _ in METRICS]


def parse_game(game):
    """Liefert je Brett (Index wie `names`) eine Liste von 5 Dicts plus Endwertung; None bei unvollstaendiger Partie."""
    names = game["names"]
    idx = {n: i for i, n in enumerate(names)}
    per = [[dict.fromkeys(KEYS, 0) for _ in range(5)] for _ in names]
    final = [None, None]
    final_total = [None, None]
    total = [START_SCORE for _ in names]
    end_of_round = [[None] * 5 for _ in names]

    def book(i, r, value, absolute=False):
        total[i] = value if absolute else total[i] + value
        end_of_round[i][r] = total[i]
    for line in game["log"]:
        m = ROUND_RE.match(line)
        if not m:
            continue
        r = int(m.group(1)) - 1
        body = m.group(2).strip()
        mm = TILING_RE.match(body)
        if mm and mm.group("n") in idx:
            d = per[idx[mm.group("n")]][r]
            d["tiling_points"] += int(mm.group("p"))
            d["placements"] += 1
            book(idx[mm.group("n")], r, int(mm.group("p")))
            h = H_RE.search(mm.group("rest"))
            v = V_RE.search(mm.group("rest"))
            d["tiling_horizontal"] += int(h.group(1)) if h else 0
            d["tiling_vertical"] += int(v.group(1)) if v else 0
            continue
        mm = SPECIAL_RE.match(body)
        if mm and mm.group("n") in idx:
            per[idx[mm.group("n")]][r]["special_points"] += int(mm.group("p"))
            book(idx[mm.group("n")], r, int(mm.group("p")))
            continue
        mm = PENALTY_RE.match(body)
        if mm and mm.group("n") in idx:
            per[idx[mm.group("n")]][r]["penalty"] += int(mm.group("p"))
            book(idx[mm.group("n")], r, int(mm.group("t")), absolute=True)
            continue
        mm = DRAW_RE.match(body)
        if mm and mm.group("n") in idx:
            per[idx[mm.group("n")]][r]["draw_cost"] += int(mm.group("p"))
            book(idx[mm.group("n")], r, int(mm.group("t")), absolute=True)
            continue
        mm = FINAL_RE.match(body)
        if mm and mm.group("n") in idx:
            final[idx[mm.group("n")]] = int(mm.group("p"))
            final_total[idx[mm.group("n")]] = int(mm.group("t"))
            continue
        mm = START_RE.match(body)
        if mm and mm.group("n") in idx:
            per[idx[mm.group("n")]][r]["start_stone"] += 1
            continue
        mm = DRAFT_RE.match(body)
        if mm and mm.group("n") in idx:
            d = per[idx[mm.group("n")]][r]
            if mm.group("floor"):
                d["floor_drafts"] += 1
            else:
                row = int(mm.group("row"))
                d["long_draft_tiles" if row >= 4 else "short_draft_tiles"] += 1
                if mm.group("a") == mm.group("b"):
                    d["rows_completed"] += 1
            continue
        mm = DOME_RE.match(body)
        if mm and mm.group("n") in idx:
            per[idx[mm.group("n")]][r]["domes_placed"] += 1
    for i in range(len(names)):
        for r in range(5):
            d = per[i][r]
            d["floor_tiles"] = game["floor_per_round"][i][r]
        prev = START_SCORE
        for r in range(5):
            end = end_of_round[i][r] if end_of_round[i][r] is not None else prev
            per[i][r]["net"] = end - prev
            prev = end
    return per, final, final_total


def block_stats(values_by_block):
    means = [sum(v) / len(v) for v in values_by_block.values() if v]
    n = len(means)
    mean = sum(means) / n
    se = statistics.stdev(means) / math.sqrt(n) if n > 1 else float("nan")
    z = mean / se if se and se > 0 else None
    return {"n_blocks": n, "mean": mean, "se": se, "z": z}


def analyse(artifacts, label):
    """`artifacts`: Liste geladener Arena-JSONs gleicher Rollen. Rollen A/B = name_a/name_b des jeweiligen Artefakts."""
    side = {"A": defaultdict(list), "B": defaultdict(list)}
    diff = defaultdict(lambda: defaultdict(list))
    guards = {"games": 0, "side_map_ok": 0, "balance_ok": 0, "balance_abs_rest_sum": 0, "skipped": 0}
    for art in artifacts:
        for game in art["games"]:
            if not game.get("completed", True) or "log" not in game:
                guards["skipped"] += 1
                continue
            per, final, final_total = parse_game(game)
            guards["games"] += 1
            role_of = {art["name_a"]: "A", art["name_b"]: "B"}
            roles = [role_of[n] for n in game["side_names"]]
            scores = game["scores"]
            ok_side = all(final_total[i] == game["scores"][i] for i in range(2))
            guards["side_map_ok"] += int(ok_side)
            rest = [scores[i] - max(0, START_SCORE + sum(per[i][r]["net"] for r in range(5)) + (final[i] or 0))
                    for i in range(2)]
            guards["balance_ok"] += int(all(x == 0 for x in rest))
            guards["balance_abs_rest_sum"] += sum(abs(x) for x in rest)
            block = (art["name_b"], game["block_seed"])
            ia, ib = roles.index("A"), roles.index("B")
            cum = 0
            for r in range(5):
                for k in KEYS:
                    side["A"][(k, r)].append(per[ia][r][k])
                    side["B"][(k, r)].append(per[ib][r][k])
                    diff[(k, r)][block].append(per[ib][r][k] - per[ia][r][k])
                cum += per[ib][r]["net"] - per[ia][r]["net"]
                diff[("margin_cumulative", r)][block].append(cum)
            for k in KEYS:
                diff[(k, "all")][block].append(sum(per[ib][r][k] - per[ia][r][k] for r in range(5)))
            diff[("final_scoring", "end")][block].append((final[ib] or 0) - (final[ia] or 0))
            diff[("score", "end")][block].append(scores[ib] - scores[ia])
    rows = []
    for (k, r), blocks in diff.items():
        st = block_stats(blocks)
        row = {"metric": k, "round": r if isinstance(r, str) else r + 1, **st}
        if (k, r) in side["A"]:
            row["mean_a"] = sum(side["A"][(k, r)]) / len(side["A"][(k, r)])
            row["mean_b"] = sum(side["B"][(k, r)]) / len(side["B"][(k, r)])
            row["n_boards_per_side"] = len(side["A"][(k, r)])
        rows.append(row)
    return {"label": label, "name_a": sorted({a["name_a"] for a in artifacts}),
            "name_b": sorted({a["name_b"] for a in artifacts}), "guards": guards, "rows": rows}


def mean_with_z(x: dict) -> str:
    """Mittel mit z; ohne Streuung (beide Seiten spielen gleich) gibt es kein z."""
    z = x["z"]
    if z is None:
        return f"{x['mean']:+7.2f}(  n/a) "
    return f"{x['mean']:+7.2f}({z:+5.2f}){'*' if abs(z) >= 2 else ' '}"


def print_report(rep):
    g = rep["guards"]
    print(f"\n=== {rep['label']}: A = {', '.join(rep['name_a'])}, B = {', '.join(rep['name_b'])}")
    print(f"Partien {g['games']} (uebersprungen {g['skipped']}); Seitenzuordnung ok {g['side_map_ok']}/{g['games']}; "
          f"Bilanz Start+Rundensalden+Endwertung=Endstand ok {g['balance_ok']}/{g['games']} "
          f"(Summe |Rest| {g['balance_abs_rest_sum']} Pkt)")
    by = {(r["metric"], r["round"]): r for r in rep["rows"]}
    desc = dict(METRICS)
    print("B minus A je Brett, Mittel ueber Blockmittel (z in Klammern, * = |z| >= 2)")
    print(f"{'Groesse':<58}" + "".join(f"{'R' + str(r):>15}" for r in range(1, 6)) + f"{'Summe':>15}")
    for k in KEYS:
        cells = []
        for r in [1, 2, 3, 4, 5, "all"]:
            x = by[(k, r)]
            cells.append(mean_with_z(x))
        print(f"{desc[k][:57]:<58}" + "".join(f"{c:>15}" for c in cells))
    cells = []
    for r in range(1, 6):
        x = by[("margin_cumulative", r)]
        cells.append(mean_with_z(x))
    print(f"{'Margin kumuliert nach der Runde (ohne Endwertung)':<58}" + "".join(f"{c:>15}" for c in cells))
    for k, name in (("final_scoring", "Endwertung (Platten)"), ("score", "Endstand (scores)")):
        x = by[(k, "end")]
        print(f"{name:<58}{mean_with_z(x)} {x['n_blocks']} Bloecke")
    print("Niveau je Seite (A / B), Mittel je Brett und Runde:")
    for k in ("net", "tiling_points", "tiling_vertical", "penalty", "floor_tiles", "rows_completed"):
        print(f"{desc[k][:57]:<58}" + "".join(
            f"{by[(k, r)]['mean_a']:>7.2f}/{by[(k, r)]['mean_b']:<7.2f}" for r in range(1, 6)))


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("artifacts", nargs="+")
    ap.add_argument("--pool-label", default=None, help="zusaetzlich alle Artefakte gepoolt unter diesem Namen")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    t0, c0 = time.time(), time.process_time()
    loaded = []
    for path in args.artifacts:
        with open(path, encoding="utf-8") as fh:
            loaded.append((path, json.load(fh)))
    reports = [analyse([a], f"{a['name_b']} gegen {a['name_a']}") for _, a in loaded]
    if args.pool_label and len(loaded) > 1:
        reports.append(analyse([a for _, a in loaded], args.pool_label))
    for rep in reports:
        print_report(rep)
    n_games = sum(r["guards"]["games"] for r in reports[:len(loaded)])
    wall = time.time() - t0
    out = {"tool": "tools/probes/arena_round_breakdown.py", "inputs": args.artifacts,
           "grundmenge": "Bretter je Modell und Runde; gepaart B minus A innerhalb der Partie, Bloecke = block_seed",
           "einheit": "Punkte bzw. Anzahl je Brett und Runde",
           "metrics": dict(METRICS), "reports": reports,
           "laufzeit": {"wanduhr_s": round(wall, 2), "cpu_s": round(time.process_time() - c0, 2), "threads": 1,
                        "s_je_partie": round(wall / n_games, 5) if n_games else None}}
    with open(args.out, "w", encoding="utf-8") as fh:
        json.dump(out, fh, ensure_ascii=False, indent=1)
    print(f"\nArtefakt: {args.out}")


if __name__ == "__main__":
    main()
