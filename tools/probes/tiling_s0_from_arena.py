"""Tiling-Zaehler aus einem Arena-Artefakt (PREREG_entity_search_generations.md par.4i, S0).

Liest die Logzeile `[tiling_s0]` jeder Partie (geschrieben von
`self_play::unified_game_loop`, Format `self_play::format_tiling_s0_line`; nur
vorhanden, wenn mindestens eine Seite `tiling_value_select` setzt und der Lauf mit
`--log-games` lief) und summiert je SEITE (Name aus `side_names[sitz]`), je Runde 1-5:

- Tiling-Punkte (Score-Zuwachs aus Platzierungen inkl. Spezialfeld-Bonus, ohne
  Strafleiste; Grundmenge Partien, Einheit Punkte je Partie und Seite),
- Chip-Schritte und eingesetzte Chips (Einheit je Partie und Seite),
- Chips in der Hand beim eigenen `EndTiling` (Einheit Chips je Partie und Seite;
  Runde 5 = Chips am Spielende),
- S0-Zaehler der S0-Seite: Entscheide (= Tiling-Schritte der S0-Seite in Runde 1-4),
  Abschluesse je Entscheid (Mittel, Maximum), Budget- und Obergrenzen-Bruch,
  Abweichung vom Bestand im ersten Schritt, davon Abweichung im Ergebnis (gewaehlter
  Abschluss vom Bestandsschritt aus nicht mehr erreichbar), und Entscheide, deren
  gewaehlter Abschluss nutzbare Chips haelt (Grundmenge S0-Entscheide).

Seit 2026-12-10 (S1, PREREG_entity_net_tiling.md par.4i-e): zusaetzlich die Logzeile `[tiling_s1]`
(Format `self_play::format_tiling_s1_line`, nur wenn eine Seite die S1-Zellwahl wirklich hat): je Seite und
Runde 1-4 die S1-Entscheide an Platzierungsschritten und davon die mit anderer Zelle als S0/Bestand
(Grundmenge S1-Entscheide, Einheit Anteil). Partien ohne die Zeile tragen keine S1-Felder.

Aufruf:  python -X utf8 tools/probes/tiling_s0_from_arena.py <artefakt.json> [--out <json>]
"""

from __future__ import annotations

import argparse
import json
from collections import defaultdict

FIELDS = ["points", "chip_steps", "chips_spent", "chips_held", "s0_decisions", "s0_completions_sum",
          "s0_completions_max", "s0_budget_exhausted", "s0_cap_hit", "s0_deviates", "s0_deviates_outcome",
          "s0_holds_usable_chips"]


def parse_line(line: str) -> list[dict]:
    """Zerlegt eine `[tiling_s0]`-Zeile in zwei Sitz-Eintraege."""
    body = line.split("[tiling_s0]", 1)[1].strip()
    seats = []
    for part in body.split("|"):
        tokens = part.split()
        if len(tokens) != 7 or not tokens[0].startswith("p") or not tokens[1].startswith("s0="):
            raise ValueError(f"unerwartete Zeile: {line}")
        rounds = {}
        for tok in tokens[2:]:
            head, vals = tok.split(":", 1)
            nums = [int(x) for x in vals.split(",")]
            if not head.startswith("r") or len(nums) != len(FIELDS):
                raise ValueError(f"unerwartete Zelle {tok!r} in {line}")
            rounds[int(head[1:])] = dict(zip(FIELDS, nums))
        seats.append({"seat": int(tokens[0][1:]), "s0": tokens[1] == "s0=1", "rounds": rounds})
    return seats


def parse_s1_line(line: str) -> list[dict]:
    """Zerlegt eine `[tiling_s1]`-Zeile in zwei Sitz-Eintraege: Flagge und je Runde 1-4 (Entscheide, anders)."""
    body = line.split("[tiling_s1]", 1)[1].strip()
    seats = []
    for part in body.split("|"):
        tokens = part.split()
        if len(tokens) != 6 or not tokens[0].startswith("p") or not tokens[1].startswith("s1="):
            raise ValueError(f"unerwartete Zeile: {line}")
        rounds = {}
        for tok in tokens[2:]:
            head, vals = tok.split(":", 1)
            nums = [int(x) for x in vals.split(",")]
            if not head.startswith("r") or len(nums) != 2:
                raise ValueError(f"unerwartete Zelle {tok!r} in {line}")
            rounds[int(head[1:])] = {"decisions": nums[0], "changed": nums[1]}
        seats.append({"seat": int(tokens[0][1:]), "s1": tokens[1] == "s1=1", "rounds": rounds})
    return seats


def aggregate_s1(games: list) -> dict:
    """S1-Zaehler je Seite: Entscheide und davon andere Zelle als S0/Bestand, je Runde 1-4 und gesamt."""
    per_side = defaultdict(lambda: {"games": 0, "s1": set(), "dec": defaultdict(int), "chg": defaultdict(int)})
    with_line = 0
    for g in games:
        lines = [x for x in g.get("log", []) if isinstance(x, str) and "[tiling_s1]" in x]
        if not lines:
            continue
        with_line += 1
        for seat in parse_s1_line(lines[-1]):
            s = per_side[g["side_names"][seat["seat"]]]
            s["games"] += 1
            s["s1"].add(seat["s1"])
            for r, c in seat["rounds"].items():
                s["dec"][r] += c["decisions"]
                s["chg"][r] += c["changed"]
    sides = {}
    for name, s in per_side.items():
        dec, chg = sum(s["dec"].values()), sum(s["chg"].values())
        sides[name] = {
            "games": s["games"], "s1": sorted(s["s1"]), "s1_decisions": dec, "s1_changed": chg,
            "s1_changed_rate": chg / dec if dec else None,
            "rounds": {f"r{r}": {"s1_decisions": s["dec"][r], "s1_changed": s["chg"][r],
                                 "s1_changed_rate": s["chg"][r] / s["dec"][r] if s["dec"][r] else None}
                       for r in range(1, 5)},
        }
    return {"games_with_line": with_line, "sides": sides}


def aggregate(artifact: dict) -> dict:
    games = artifact.get("games") or []
    per_side = defaultdict(lambda: {"games": 0, "s0": set(), "sum": defaultdict(lambda: defaultdict(int)),
                                    "max_comp": 0, "held_missing": defaultdict(int)})
    missing = 0
    for g in games:
        lines = [x for x in g.get("log", []) if isinstance(x, str) and "[tiling_s0]" in x]
        if not lines:
            missing += 1
            continue
        for seat in parse_line(lines[-1]):
            name = g["side_names"][seat["seat"]]
            s = per_side[name]
            s["games"] += 1
            s["s0"].add(seat["s0"])
            for r, cell in seat["rounds"].items():
                for k, v in cell.items():
                    if k == "s0_completions_max":
                        s["max_comp"] = max(s["max_comp"], v)
                    elif k == "chips_held" and v < 0:
                        s["held_missing"][r] += 1
                    else:
                        s["sum"][r][k] += v
    out = {"games_total": len(games), "games_without_line": missing, "sides": {}, "s1": aggregate_s1(games)}
    for name, s in per_side.items():
        n = s["games"]
        rounds = {}
        tot = defaultdict(int)
        for r in range(1, 6):
            c = s["sum"][r]
            for k, v in c.items():
                tot[k] += v
            held_n = n - s["held_missing"][r]
            dec = c["s0_decisions"]
            rounds[f"r{r}"] = {
                "tiling_points_per_game": c["points"] / n,
                "chip_steps_per_game": c["chip_steps"] / n,
                "chips_spent_per_game": c["chips_spent"] / n,
                "chips_held_at_end_tiling": c["chips_held"] / held_n if held_n else None,
                "s0_decisions_per_game": dec / n,
                "s0_completions_per_decision": c["s0_completions_sum"] / dec if dec else None,
                "s0_deviation_rate": c["s0_deviates"] / dec if dec else None,
                "s0_outcome_deviation_rate": c["s0_deviates_outcome"] / dec if dec else None,
                "s0_holds_usable_chips_rate": c["s0_holds_usable_chips"] / dec if dec else None,
            }
        dec = tot["s0_decisions"]
        out["sides"][name] = {
            "games": n,
            "s0": sorted(s["s0"]),
            "tiling_points_per_game_total": tot["points"] / n,
            "chips_spent_per_game_total": tot["chips_spent"] / n,
            "s0_decisions": dec,
            "s0_completions_per_decision": tot["s0_completions_sum"] / dec if dec else None,
            "s0_completions_max": s["max_comp"],
            "s0_budget_exhausted": tot["s0_budget_exhausted"],
            "s0_cap_hit": tot["s0_cap_hit"],
            "s0_deviates": tot["s0_deviates"],
            "s0_deviates_outcome": tot["s0_deviates_outcome"],
            "s0_holds_usable_chips": tot["s0_holds_usable_chips"],
            "rounds": rounds,
        }
    return out


def fmt(x, spec=".2f"):
    return "-" if x is None else format(x, spec)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("artifact")
    ap.add_argument("--out", default=None)
    args = ap.parse_args()
    with open(args.artifact, encoding="utf-8") as f:
        art = json.load(f)
    res = aggregate(art)
    print(f"Partien {res['games_total']}, ohne [tiling_s0]-Zeile {res['games_without_line']}")
    for name, s in res["sides"].items():
        print(f"\n== {name} (Partien {s['games']}, S0 {s['s0']})")
        print(f"  Tiling-Punkte je Partie gesamt {s['tiling_points_per_game_total']:.2f}, "
              f"Chips eingesetzt je Partie {s['chips_spent_per_game_total']:.2f}")
        if s["s0_decisions"]:
            d = s["s0_decisions"]
            print(f"  S0: Entscheide {d}, Abschluesse je Entscheid {s['s0_completions_per_decision']:.2f} "
                  f"(max {s['s0_completions_max']}), Budget gerissen {s['s0_budget_exhausted']}, "
                  f"Obergrenze {s['s0_cap_hit']}, abweichend {s['s0_deviates']} ({s['s0_deviates'] / d:.4f}), "
                  f"davon im Ergebnis {s['s0_deviates_outcome']} ({s['s0_deviates_outcome'] / d:.4f}), "
                  f"haelt nutzbare Chips {s['s0_holds_usable_chips']} ({s['s0_holds_usable_chips'] / d:.4f})")
        print(f"  {'Runde':5s} {'Pkt/P':>7s} {'ChipSchr/P':>10s} {'Chips/P':>8s} {'gehalten':>8s} "
              f"{'S0-Ent/P':>8s} {'Absch/E':>8s} {'abw':>7s} {'abwErg':>7s} {'halt':>7s}")
        for r, c in s["rounds"].items():
            print(f"  {r:5s} {c['tiling_points_per_game']:7.2f} {c['chip_steps_per_game']:10.2f} "
                  f"{c['chips_spent_per_game']:8.2f} {fmt(c['chips_held_at_end_tiling']):>8s} "
                  f"{c['s0_decisions_per_game']:8.2f} {fmt(c['s0_completions_per_decision']):>8s} "
                  f"{fmt(c['s0_deviation_rate'], '.4f'):>7s} {fmt(c['s0_outcome_deviation_rate'], '.4f'):>7s} "
                  f"{fmt(c['s0_holds_usable_chips_rate'], '.4f'):>7s}")
    s1 = res["s1"]
    if s1["games_with_line"]:
        print(f"\n[tiling_s1] in {s1['games_with_line']} Partien")
        for name, s in s1["sides"].items():
            per_r = "  ".join(f"{r} {c['s1_changed']}/{c['s1_decisions']}" for r, c in s["rounds"].items())
            print(f"  {name} (S1 {s['s1']}): andere Zelle als S0 {s['s1_changed']}/{s['s1_decisions']} "
                  f"({fmt(s['s1_changed_rate'], '.4f')}); je Runde {per_r}")
    if args.out:
        with open(args.out, "w", encoding="utf-8") as f:
            json.dump(res, f, indent=1)
        print(f"\ngeschrieben: {args.out}")


if __name__ == "__main__":
    main()
