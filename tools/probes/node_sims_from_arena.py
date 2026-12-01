"""Sims je Knotenart aus einem Arena-Artefakt (PREREG_entity_search_generations.md par.4d, Arm R2).

Liest die Logzeile `[node_sims]` jeder Partie (mit Rundenpraefix `[R5] `) (geschrieben von
`self_play::unified_game_loop`, Inhalt `net_mcts::format_node_sims_line`; nur
vorhanden, wenn mindestens eine Seite `node_kind_net_sims` setzt und der Lauf mit
`--log-games` lief) und summiert je SEITE (Name aus `side_names[sitz]`):

- Suchen je Partie je Runde und Knotenart (Grundmenge: Arena-Entscheide mit
  mehr als einer legalen Aktion, an denen die Netzsuche lief, also ohne
  Ein-Aktion-Kurzschluss und ohne Bauer-Vorzug; Einheit Suchen je Partie und Seite),
- uebergebenes Budget je Suche (Sims) und gelaufene Wurzel-Simulationen je Suche,
- Sims je Partie und Seite in Runde 1-4 und in Runde 5 (Einheit gelaufene
  Wurzel-Simulationen je Partie und Seite).

Die Startsetzungs-Suche ist NICHT enthalten (eigener Einstieg, zaehlt nicht mit).

Aufruf:  python -X utf8 tools/probes/node_sims_from_arena.py <artefakt.json> [--out <json>]
"""

from __future__ import annotations

import argparse
import json
import re
from collections import defaultdict

KINDS = ["main", "rotation", "moon_order", "stack_sub", "slot_only"]
CELL_RE = re.compile(r"^r(\d)\.([a-z_]+)=(\d+):(\d+):(\d+)$")


def parse_line(line: str) -> list[dict]:
    """Zerlegt eine `[node_sims]`-Zeile in zwei Sitz-Eintraege."""
    body = line.split("[node_sims]", 1)[1].strip()
    seats = []
    for part in body.split("|"):
        tokens = part.split()
        if not tokens or not tokens[0].startswith("p"):
            raise ValueError(f"unerwartete Zeile: {line}")
        seat = int(tokens[0][1:])
        configured = tokens[1] == "cfg"
        cells = {}
        for tok in tokens[2:]:
            m = CELL_RE.match(tok)
            if not m:
                raise ValueError(f"unerwartete Zelle {tok!r} in {line}")
            r, kind, n, budget, executed = m.groups()
            cells[(int(r), kind)] = (int(n), int(budget), int(executed))
        seats.append({"seat": seat, "configured": configured, "cells": cells})
    return seats


def aggregate(artifact: dict) -> dict:
    games = artifact.get("games") or []
    per_side = defaultdict(lambda: {"games": 0, "configured": set(), "cells": defaultdict(lambda: [0, 0, 0]),
                                    "r14_exec": [], "r5_exec": [], "r14_budget": []})
    missing = 0
    for g in games:
        lines = [x for x in g.get("log", []) if isinstance(x, str) and "[node_sims]" in x]
        if not lines:
            missing += 1
            continue
        for seat in parse_line(lines[-1]):
            name = g["side_names"][seat["seat"]]
            s = per_side[name]
            s["games"] += 1
            s["configured"].add(seat["configured"])
            r14_e = r5_e = r14_b = 0
            for (r, kind), (n, b, e) in seat["cells"].items():
                c = s["cells"][(r, kind)]
                c[0] += n
                c[1] += b
                c[2] += e
                if r <= 4:
                    r14_e += e
                    r14_b += b
                else:
                    r5_e += e
            s["r14_exec"].append(r14_e)
            s["r5_exec"].append(r5_e)
            s["r14_budget"].append(r14_b)
    out = {"games_total": len(games), "games_without_line": missing, "sides": {}}
    for name, s in per_side.items():
        n = s["games"]
        table = {}
        for (r, kind), (cnt, b, e) in sorted(s["cells"].items()):
            table[f"r{r}.{kind}"] = {
                "searches_per_game": cnt / n,
                "budget_per_search": b / cnt if cnt else None,
                "executed_per_search": e / cnt if cnt else None,
                "executed_over_budget": e / b if b else None,
            }
        out["sides"][name] = {
            "games": n,
            "configured": sorted(s["configured"]),
            "sims_per_game_r1_4_executed": sum(s["r14_exec"]) / n,
            "sims_per_game_r1_4_budget": sum(s["r14_budget"]) / n,
            "sims_per_game_r5_executed": sum(s["r5_exec"]) / n,
            "cells": table,
        }
    return out


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("artifact")
    ap.add_argument("--out", default=None)
    args = ap.parse_args()
    with open(args.artifact, encoding="utf-8") as f:
        art = json.load(f)
    res = aggregate(art)
    print(f"Partien {res['games_total']}, ohne [node_sims]-Zeile {res['games_without_line']}")
    for name, s in res["sides"].items():
        print(f"\n== {name} (Partien {s['games']}, Feld gesetzt {s['configured']})")
        print(f"  Sims je Partie R1-4: gelaufen {s['sims_per_game_r1_4_executed']:.1f}, "
              f"Budget {s['sims_per_game_r1_4_budget']:.1f}; R5 gelaufen {s['sims_per_game_r5_executed']:.1f}")
        print(f"  {'Zelle':16s} {'Suchen/P':>9s} {'Budget/S':>9s} {'gelauf/S':>9s} {'gel/Bud':>8s}")
        for key, c in s["cells"].items():
            print(f"  {key:16s} {c['searches_per_game']:9.2f} {c['budget_per_search']:9.1f} "
                  f"{c['executed_per_search']:9.1f} {c['executed_over_budget']:8.4f}")
    if args.out:
        with open(args.out, "w", encoding="utf-8") as f:
            json.dump(res, f, indent=1)
        print(f"\ngeschrieben: {args.out}")


if __name__ == "__main__":
    main()
