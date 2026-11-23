# -*- coding: utf-8 -*-
"""Die sechs Standard-Kennzahlen (CLAUDE.md, "Standard-Kennzahlen jedes
Messberichts") fuer ein GEPAARTES Gating mit --log-games, je Modell, je Seed
und gepoolt, mit gepaarter Differenz A minus B auf BLOCK-Ebene.

Kein eigener Parser: die Log-Regexe kommen aus `analyze_game_log.PATTERNS`/
`ROUND_PREFIX`, die Plattenpunkte je Kriterium aus
`plate_points_from_arena.evaluate`, die Spalten-/Zeilen-Endstaende aus
`arena_column_probe._end_state_from_artifact`/`_side_extras` (lesen
`score_geo` direkt aus dem Record, kein Replay). Neu ist nur die
Zusammenfuehrung je Modell und die Blockrechnung.

Seitenzuordnung: `side_names[brett]` ist das MODELL auf diesem Brett
(tools/paired_gating.py, GatingTally.add_block); die Log-Namen
("NetzA"/"NetzB") sind Brett-Etiketten und werden ueber `names` auf den
Brettindex abgebildet.

Blockrechnung: Einheit ist das PAAR (beide Orientierungen desselben Seeds,
gemittelt), Block = 5 aufeinanderfolgende Paare (`pair_index // block`,
dieselbe Einteilung wie paired_gating mit --block-size 5). SE = SD der
Blockmittel / sqrt(Bloecke). Fuer Plattenkriterien, die nicht in jeder Partie
aktiv sind, mittelt ein Block nur ueber die Paare, in denen das Kriterium
aktiv war.

Reine Dateiarbeit, single-thread. `analyze_game_log` importiert mosaic_rust
auf Modulebene (nur Import, keine Suche, kein Netz).

Aufruf:
    python -X utf8 -u tools/probes/paired_arena_standard_metrics.py \\
        evaluations/artifacts/<gating_seed1>.json evaluations/artifacts/<gating_seed2>.json \\
        --out evaluations/artifacts/standard_metrics_<name>.json
"""
from __future__ import annotations

import argparse
import json
import math
import pathlib
import sys
import time
from collections import defaultdict

_ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(_ROOT / "tools"))
sys.path.insert(0, str(_ROOT / "tools" / "probes"))
for _stream in (sys.stdout, sys.stderr):
    if hasattr(_stream, "reconfigure"):
        _stream.reconfigure(encoding="utf-8", errors="replace")

from analyze_game_log import PATTERNS, ROUND_PREFIX  # noqa: E402
from plate_points_from_arena import evaluate  # noqa: E402
from arena_column_probe import _end_state_from_artifact, _side_extras, _full_columns  # noqa: E402
from runtime_block import laufzeit_block  # noqa: E402

DRAFT_CATS = ("SUN_TAKE", "MOON_GLOBAL_TAKE")

UNITS = {
    "punkte": "Punkte je Partie (Endstand `scores`)",
    "marge": "Punkte je Partie (eigener minus gegnerischer Endstand)",
    "sieg": "Siege je Partie (1/0)",
    "draft_n": "Drafting-Entnahmen je Partie (Ziel Musterreihe oder Strafleiste)",
    "draft_floor_direct": "Entnahmen je Partie mit Ziel Strafleiste",
    "draft_row_share_long_4_6": "Anteil der Musterreihen-Entnahmen mit Ziel Reihe 4-6",
    "draft_fills_line": "Anteil der Musterreihen-Entnahmen, nach denen die Reihe voll ist (fill == cap)",
    "draft_fill_ratio": "mittleres fill/cap nach der Entnahme, je Musterreihen-Entnahme",
    "tiling_placements": "Tiling-Platzierungen je Partie (Zeilen `🎯 ... Reihe r`)",
    "dome_rows_full": "volle Kuppel-Zeilen bei Spielende (row_fill == 6)",
    "dome_row_fill_sum": "Summe row_fill bei Spielende (gefuellte Kuppelzellen)",
    "long_rows_started": "begonnene lange Musterreihen je Partie (Record)",
    "long_rows_completed": "vollendete lange Musterreihen je Partie (Record)",
    "cols_full": "volle Spalten bei Spielende (col_fill >= 6)",
    "cols_max_height": "maximale Spaltenhoehe bei Spielende (Zellen)",
    "cols_ge3": "Spalten mit Hoehe >= 3 bei Spielende",
    "cols_ge4": "Spalten mit Hoehe >= 4 bei Spielende",
    "cols_eq5": "Spalten mit Hoehe genau 5 bei Spielende (eine Zelle verpasst)",
    "floor_pen": "Strafleisten-Punkte je Partie (`total_floor`, positiv, OHNE Startspielerstein; round_end.rs:447-458)",
    "floor_overflow_events": "Entnahmen je Partie mit Ueberlauf `(+N Strafleiste)`",
    "floor_overflow_stones": "Ueberlauf-Steine je Partie aus Entnahmen",
    "floor_direct_stones": "Steine je Partie, direkt auf die Strafleiste entnommen",
    "floor_unplaceable_events": "unplatzierbare Musterreihen je Partie am Rundenende (game.rs:1435-1441)",
    "floor_unplaceable_stones": "Steine je Partie aus unplatzierbaren Musterreihen",
    "floor_tower_events": "Zeilen `Stein(e) -> Turm (Strafleiste voll)` je Partie",
    "round_penalty_log": "Summe der Rundenstrafen je Partie laut Log, INKL. Startspielerstein (negativ)",
    "plates_total": "Endwertung je Partie (Summe aller Plattenkriterien)",
}


def side_log_metrics(log: list[str], name_to_board: dict[str, int]) -> list[dict]:
    """Je Brett: Drafting-Ziele/Fuellstaende, Strafleisten-Ereignisse,
    Tiling-Platzierungen je Musterreihe -- nur ueber PATTERNS."""
    out = [dict(rows=defaultdict(int), fill=[], fills_line=0, floor_direct=0,
                floor_direct_stones=0, ovf_events=0, ovf_stones=0, unpl_events=0,
                unpl_stones=0, tower=0, tiling_rows=defaultdict(int))
           for _ in (0, 1)]
    for raw in log:
        if raw.startswith("#"):
            continue
        m = ROUND_PREFIX.match(raw)
        text = m.group(2) if m else raw
        hit = False
        for cat in DRAFT_CATS:
            mm = PATTERNS[cat].match(text)
            if not mm:
                continue
            hit = True
            b = name_to_board.get(mm.group("name"))
            if b is None:
                break
            s = out[b]
            n = int(mm.group("n"))
            dest = mm.group("dest")
            if dest == "Strafleiste":
                s["floor_direct"] += 1
                s["floor_direct_stones"] += n
            else:
                r = int(dest.split()[1])
                s["rows"][r] += 1
                if mm.group("fill") is not None:
                    f, c = int(mm.group("fill")), int(mm.group("cap"))
                    s["fill"].append(f / c)
                    s["fills_line"] += int(f == c)
            if mm.group("overflow") is not None:
                s["ovf_events"] += 1
                s["ovf_stones"] += int(mm.group("overflow"))
            break
        if hit:
            continue
        ts = PATTERNS["TILING_SCORE"].match(text)
        if ts:
            b = name_to_board.get(ts.group("name"))
            if b is not None:
                out[b]["tiling_rows"][int(ts.group("row"))] += 1
            continue
        if PATTERNS["UNPLACEABLE"].match(text):
            # "⚠️  NAME: Musterreihe r (farbe) nicht platzierbar → n× Strafleiste" (game.rs:1438)
            name = PATTERNS["UNPLACEABLE"].match(text).group("name")
            b = name_to_board.get(name)
            if b is not None:
                out[b]["unpl_events"] += 1
                tail = text.rsplit("→", 1)[-1].strip()
                out[b]["unpl_stones"] += int(tail.split("×")[0])
            continue
        tw = PATTERNS["TOWER_OVERFLOW"].match(text)
        if tw:
            b = name_to_board.get(tw.group("name"))
            if b is not None:
                out[b]["tower"] += 1
    return out


def per_side_records(g: dict) -> list[dict]:
    names = g["names"]
    name_to_board = {n: i for i, n in enumerate(names)}
    logm = side_log_metrics(g.get("log") or [], name_to_board)
    state = _end_state_from_artifact(g)
    if state is None:
        raise SystemExit("Record ohne score_geo/dome_grid -- Altartefakt, hier nicht vorgesehen")
    recs = []
    for b in (0, 1):
        ev = evaluate(g, b)
        ex = _side_extras(state, g, b)
        lm = logm[b]
        rows = lm["rows"]
        n_row = sum(rows.values())
        cols = state["players"][b]["score_geo"]["col_fill"]
        rec = {
            "punkte": ev["punkte"], "marge": ev["marge"], "sieg": ev["sieg"],
            "draft_n": n_row + lm["floor_direct"],
            "draft_floor_direct": lm["floor_direct"],
            "draft_row_share_long_4_6": (sum(rows[r] for r in (4, 5, 6)) / n_row) if n_row else None,
            "draft_fills_line": (lm["fills_line"] / len(lm["fill"])) if lm["fill"] else None,
            "draft_fill_ratio": (sum(lm["fill"]) / len(lm["fill"])) if lm["fill"] else None,
            "tiling_placements": sum(lm["tiling_rows"].values()),
            "dome_rows_full": ex["zeilen_voll"],
            "dome_row_fill_sum": ex["zeilen_fuellung_summe"],
            "long_rows_started": ex["lange_reihen_begonnen"],
            "long_rows_completed": ex["lange_reihen_vollendet"],
            "cols_full": _full_columns(state, b),
            "cols_max_height": ex["spalten_max_hoehe"],
            "cols_ge3": ex["spalten_ge3"],
            "cols_ge4": ex["spalten_ge4"],
            "cols_eq5": sum(1 for x in cols if x == 5),
            "floor_pen": ex["strafleiste_gesamt"],
            "floor_overflow_events": lm["ovf_events"],
            "floor_overflow_stones": lm["ovf_stones"],
            "floor_direct_stones": lm["floor_direct_stones"],
            "floor_unplaceable_events": lm["unpl_events"],
            "floor_unplaceable_stones": lm["unpl_stones"],
            "floor_tower_events": lm["tower"],
            "round_penalty_log": ev["penalty_log"],
            "plates_total": ev["platten"],
            "_rows": {r: rows[r] for r in range(1, 7)},
            "_tiling_rows": {r: lm["tiling_rows"][r] for r in range(1, 7)},
            "_criteria": ev["je_kriterium"],
        }
        recs.append(rec)
    return recs


def mean(xs):
    return sum(xs) / len(xs) if xs else None


def block_stat(block_vals: list[float]) -> dict:
    n = len(block_vals)
    if n == 0:
        return {"mittel": None, "se_block": None, "n_bloecke": 0}
    m = sum(block_vals) / n
    se = math.sqrt(sum((x - m) ** 2 for x in block_vals) / (n - 1)) / math.sqrt(n) if n > 1 else None
    return {"mittel": m, "se_block": se, "t": (m / se) if se else None, "n_bloecke": n}


def summarize(games: list[tuple[str, dict, list[dict]]], name_a: str, name_b: str,
              block: int) -> dict:
    """games: [(seed_tag, game, recs_by_board)]"""
    # pro Paar sammeln: key (seed_tag, pair_index)
    pairs: dict = defaultdict(lambda: {"A": [], "B": []})
    for tag, g, recs in games:
        sn = g["side_names"]
        for b in (0, 1):
            side = "A" if sn[b] == name_a else ("B" if sn[b] == name_b else None)
            if side is None:
                raise SystemExit(f"unbekanntes Modell {sn[b]}")
            pairs[(tag, g["pair_index"])][side].append(recs[b])
    n_games = len(games)
    keys = [k for k in UNITS]
    criteria = sorted({c for _, _, recs in games for r in recs for c in r["_criteria"]})

    def side_value(lst, getter):
        vals = [getter(r) for r in lst]
        vals = [v for v in vals if v is not None]
        return mean(vals), len(vals)

    def build(getter):
        out = {"A": None, "B": None, "diff": None}
        per_side_all = {"A": [], "B": []}
        blocks = defaultdict(list)
        for (tag, pi), pr in sorted(pairs.items()):
            for s in ("A", "B"):
                per_side_all[s] += [v for v in (getter(r) for r in pr[s]) if v is not None]
            # Paardifferenz nur aus Partien, in denen BEIDE Werte da sind
            ds = []
            # Partie-genau paaren: A und B einer Partie stehen in
            # pr["A"][i]/pr["B"][i], weil `summarize` beide Bretter derselben
            # Partie direkt nacheinander anhaengt.
            for ra, rb in zip(pr["A"], pr["B"]):
                va, vb = getter(ra), getter(rb)
                if va is not None and vb is not None:
                    ds.append(va - vb)
            if ds:
                blocks[(tag, pi // block)].append(sum(ds) / len(ds))
        out["A"] = {"mittel": mean(per_side_all["A"]), "n_bretter": len(per_side_all["A"])}
        out["B"] = {"mittel": mean(per_side_all["B"]), "n_bretter": len(per_side_all["B"])}
        bm = [mean(v) for _, v in sorted(blocks.items())]
        out["diff"] = block_stat(bm) | {"n_paare": sum(len(v) for v in blocks.values())}
        return out

    res = {"n_partien": n_games, "n_paare": len(pairs), "kennzahlen": {}, "je_kriterium": {},
           "draft_ziel_je_reihe": {}, "tiling_je_reihe": {}}
    for k in keys:
        res["kennzahlen"][k] = build(lambda r, k=k: r[k]) | {"einheit": UNITS[k]}
    for c in criteria:
        res["je_kriterium"][c] = build(lambda r, c=c: r["_criteria"].get(c)) | {
            "einheit": "Punkte je Partie mit aktivem Kriterium"}
    for row in range(1, 7):
        res["draft_ziel_je_reihe"][str(row)] = build(lambda r, row=row: r["_rows"][row]) | {
            "einheit": f"Entnahmen je Partie mit Ziel Musterreihe {row}"}
        res["tiling_je_reihe"][str(row)] = build(lambda r, row=row: r["_tiling_rows"][row]) | {
            "einheit": f"Tiling-Platzierungen je Partie aus Musterreihe {row}"}
    return res


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[1])
    ap.add_argument("artifacts", nargs="+")
    ap.add_argument("--block", type=int, default=5, help="Paare je Block (Default 5)")
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    t0, c0 = time.monotonic(), time.process_time()
    per_seed = {}
    pooled = []
    names = None
    for path in a.artifacts:
        d = json.loads(pathlib.Path(path).read_text(encoding="utf-8"))
        nm = (d["name_a"], d["name_b"])
        if names is None:
            names = nm
        elif names != nm:
            raise SystemExit(f"{path}: andere Modelle {nm} als {names}")
        tag = str(d.get("base_seed", pathlib.Path(path).stem))
        gl = []
        for i, g in enumerate(d["games"]):
            gl.append((tag, g, per_side_records(g)))
            if (i + 1) % 100 == 0:
                print(f"  {tag}: {i + 1}/{len(d['games'])} Partien", flush=True)
        per_seed[tag] = summarize(gl, *names, a.block)
        pooled += gl
    doc = {
        "werkzeug": "tools/probes/paired_arena_standard_metrics.py",
        "artefakte": [pathlib.Path(p).name for p in a.artifacts],
        "A": names[0], "B": names[1],
        "grundmenge": "Bretter je Modell; jede Partie liefert jedem Modell ein Brett, beide "
                      "Orientierungen zusammen. Differenz A minus B je Paar gemittelt, dann "
                      f"Blockmittel ueber {a.block} Paare; SE ueber die Bloecke.",
        "je_seed": per_seed,
        "gepoolt": summarize(pooled, *names, a.block),
    }
    doc["laufzeit"] = laufzeit_block(t0, cpu_start=c0, threads=1, n_games=len(pooled))
    pathlib.Path(a.out).write_text(json.dumps(doc, indent=2, ensure_ascii=False),
                                   encoding="utf-8", newline="\n")
    print(f"Artefakt: {a.out}", flush=True)


if __name__ == "__main__":
    main()
