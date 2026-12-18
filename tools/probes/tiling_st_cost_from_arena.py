"""Kostenzaehler der Stufe ST aus einem Arena-Artefakt (PREREG_entity_net_tiling.md par.4i-d Schritt 1).

Liest die Logzeile `[tiling_st]` jeder Partie (geschrieben von `self_play::unified_game_loop`, Format
`net_mcts::format_tiling_leaf_line`; nur vorhanden, wenn mindestens eine Seite `tiling_leaf_enumeration`
setzt und der Lauf mit `--log-games` lief) und summiert je SEITE (Name aus `side_names[sitz]`) und je Runde 1-4.

Je Runde und Seite (Grundmenge Drafting-Suchen der ST-Seite in dieser Runde):

- Sims (Sims der Drafting-Suchen, Gumbel-Pfad: je Besuch eines Wurzelkandidaten),
- Ankuenfte (Sims, die an einem Tiling-Grenzknoten enden) und Ankunftsquote = Ankuenfte / Sims,
- Grenzknoten (angelegte Knoten, je einer = eine Aufzaehlung),
- Abschluesse (Summe = zusaetzliche Netz-ZEILEN; je Zeile ein Mover-Pass, bei Zweipass-Suche dazu ein
  Gegner-Pass) und Abschluesse je Suche und je Grenzknoten,
- Rueckfaelle auf den Bestandswert (leere Aufzaehlung, Budget/Deckel gerissen, Netzfehler),
- Argmax-Abweichung (Knoten, deren Baum-Argmax nicht das Rohwert-Argmax der S0-Regel ist),
- Wanduhr in Aufzaehlung und Abschluss-Bewertung (ms, Summe ueber die Partien der Seite).

Dazu die Wanduhr je Partie des ganzen Artefakts (`laufzeit` des Arena-Laufs). Der Vergleich gegen den Bestand
braucht einen zweiten Lauf mit denselben Partien ohne ST (Kette `tools/chains/entity_st_cost_gate.ps1`).

Aufruf:  python -X utf8 tools/probes/tiling_st_cost_from_arena.py <artefakt.json> [--out <json>]
"""

from __future__ import annotations

import argparse
import json
import sys
import time
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from runtime_block import laufzeit_block  # noqa: E402

FIELDS = ["searches", "sims", "arrivals", "nodes", "completions", "fallback_empty", "fallback_budget",
          "fallback_eval", "argmax_differs", "enum_ms", "eval_ms"]
# H2 (`tiling_leaf_round5`, par.4i-h-5): Zelle `r5:` mit zwei Zaehlern mehr; dort zaehlt "completions" die
# bewerteten Netz-Zeilen (eine je Grenzknoten). Runde 5 geht NICHT in die Summe der Runden 1-4 ein.
FIELDS_R5 = FIELDS + ["truncated", "escalations"]


def parse_line(line: str) -> list[dict]:
    """Zerlegt eine `[tiling_st]`-Zeile in zwei Sitz-Eintraege (`st` Flagge, je Runde 1-4 ein Zaehler-Dict)."""
    body = line.split("[tiling_st]", 1)[1].strip()
    seats = []
    for part in body.split("|"):
        tokens = part.split()
        if len(tokens) < 2 or not tokens[0].startswith("p") or tokens[1] not in ("st=0", "st=1"):
            raise ValueError(f"unerwartete Zeile: {line}")
        rounds = {}
        if tokens[1] == "st=1":
            if len(tokens) not in (6, 7):
                raise ValueError(f"unerwartete Rundenzahl in {line}")
            for tok in tokens[2:]:
                head, vals = tok.split(":", 1)
                nums = [int(x) for x in vals.split(",")]
                fields = FIELDS_R5 if head == "r5" else FIELDS
                if not head.startswith("r") or len(nums) != len(fields):
                    raise ValueError(f"unerwartete Zelle {tok!r} in {line}")
                rounds[int(head[1:])] = dict(zip(fields, nums))
            if len(tokens) == 7 and 5 not in rounds:
                raise ValueError(f"siebte Zelle ist nicht r5 in {line}")
        seats.append({"seat": int(tokens[0][1:]), "st": tokens[1] == "st=1", "rounds": rounds})
    return seats


def ratio(a, b):
    return a / b if b else None


def aggregate(artifact: dict) -> dict:
    games = artifact.get("games") or []
    per_side = defaultdict(lambda: {"games": 0, "sum": defaultdict(lambda: defaultdict(int))})
    without_line = 0
    for g in games:
        lines = [x for x in g.get("log", []) if isinstance(x, str) and "[tiling_st]" in x]
        if not lines:
            without_line += 1
            continue
        for seat in parse_line(lines[-1]):
            if not seat["st"]:
                continue
            s = per_side[g["side_names"][seat["seat"]]]
            s["games"] += 1
            for r, cell in seat["rounds"].items():
                for k, v in cell.items():
                    s["sum"][r][k] += v
    sides = {}
    for name, s in per_side.items():
        tot = defaultdict(int)
        rounds = {}
        for r in range(1, 5):
            c = s["sum"][r]
            for k in FIELDS:
                tot[k] += c[k]
            rounds[f"r{r}"] = {
                **{k: c[k] for k in FIELDS},
                "arrival_share": ratio(c["arrivals"], c["sims"]),
                "completions_per_search": ratio(c["completions"], c["searches"]),
                "completions_per_node": ratio(c["completions"], c["nodes"]),
            }
        sides[name] = {
            "games": s["games"],
            **{k: tot[k] for k in FIELDS},
            "arrival_share": ratio(tot["arrivals"], tot["sims"]),
            "completions_per_search": ratio(tot["completions"], tot["searches"]),
            "completions_per_node": ratio(tot["completions"], tot["nodes"]),
            "fallbacks": tot["fallback_empty"] + tot["fallback_budget"] + tot["fallback_eval"],
            "argmax_differs_rate": ratio(tot["argmax_differs"], tot["nodes"]),
            "enum_s_per_game": tot["enum_ms"] / 1000 / s["games"] if s["games"] else None,
            "eval_s_per_game": tot["eval_ms"] / 1000 / s["games"] if s["games"] else None,
            "rounds": rounds,
        }
        if 5 in s["sum"]:
            c = s["sum"][5]
            sides[name]["round5"] = {
                **{k: c[k] for k in FIELDS_R5},
                "arrival_share": ratio(c["arrivals"], c["sims"]),
                "fallbacks": c["fallback_empty"] + c["fallback_eval"],
                "enum_s_per_game": c["enum_ms"] / 1000 / s["games"] if s["games"] else None,
                "eval_s_per_game": c["eval_ms"] / 1000 / s["games"] if s["games"] else None,
            }
    return {
        "games_total": len(games),
        "games_without_line": without_line,
        "arena_laufzeit": artifact.get("laufzeit"),
        "sides": sides,
    }


def fmt(x, spec=".3f"):
    return "-" if x is None else format(x, spec)


def main() -> None:
    t0 = time.monotonic()
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("artifact")
    ap.add_argument("--out", default=None)
    args = ap.parse_args()
    with open(args.artifact, encoding="utf-8") as f:
        art = json.load(f)
    res = aggregate(art)
    lz = res["arena_laufzeit"] or {}
    print(f"Partien {res['games_total']}, ohne [tiling_st]-Zeile {res['games_without_line']}; "
          f"Arena-Wanduhr {lz.get('wanduhr_s')} s, je Partie {lz.get('s_je_partie')} s, Threads {lz.get('threads')}")
    for name, s in res["sides"].items():
        print(f"\n== {name} (ST-Partien {s['games']})")
        print(f"  Ankunftsquote {fmt(s['arrival_share'])} ({s['arrivals']}/{s['sims']} Sims), Grenzknoten {s['nodes']}, "
              f"Abschluesse {s['completions']} ({fmt(s['completions_per_search'], '.1f')} je Suche, "
              f"{fmt(s['completions_per_node'], '.1f')} je Knoten), Rueckfaelle {s['fallbacks']}, "
              f"Argmax-Abweichung {fmt(s['argmax_differs_rate'])}")
        print(f"  Wanduhr je Partie: Aufzaehlung {fmt(s['enum_s_per_game'], '.2f')} s, "
              f"Abschluss-Bewertung {fmt(s['eval_s_per_game'], '.2f')} s")
        print(f"  {'Runde':5s} {'Suchen':>7s} {'Sims':>8s} {'Ankuenfte':>9s} {'Quote':>6s} {'Knoten':>7s} "
              f"{'Abschl':>8s} {'je Kn':>6s} {'FB l/b/e':>9s} {'abw':>5s}")
        for r, c in s["rounds"].items():
            fb = f"{c['fallback_empty']}/{c['fallback_budget']}/{c['fallback_eval']}"
            print(f"  {r:5s} {c['searches']:7d} {c['sims']:8d} {c['arrivals']:9d} {fmt(c['arrival_share'], '.3f'):>6s} "
                  f"{c['nodes']:7d} {c['completions']:8d} {fmt(c['completions_per_node'], '.1f'):>6s} {fb:>9s} "
                  f"{c['argmax_differs']:5d}")
    res["laufzeit"] = laufzeit_block(t0, threads=1, n_units=res["games_total"], unit="partie")
    if args.out:
        with open(args.out, "w", encoding="utf-8") as f:
            json.dump(res, f, indent=1)
        print(f"\ngeschrieben: {args.out}")


if __name__ == "__main__":
    main()
