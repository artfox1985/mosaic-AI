# -*- coding: utf-8 -*-
"""Wo entsteht die Zwangslage hinter den erzwungenen Strafleisten-Zuegen einer geloggten Arena?

Fortsetzung von `arena_forced_floor_share.py`: Replay, Zugkosten und Klassen kommen unveraendert von dort.
"Erzwungen" heisst hier: Klasse `forced` oder `only_other_move` mit Kosten > 0. Kein Netz, keine Suche,
nur Nachspielen und erlaubte Steinzuege auf Kopien der Stellung durchprobieren. Nur vollstaendig
nachgespielte Partien zaehlen.

Einheiten: "Brett-Runde" = eine Seite in einer Runde einer Partie; "Partie-Runde" = beide Seiten zusammen.

Bloecke der Ausgabe (je Arena, je Seite, Runde 1 bis 5 und zusammen):
  A  Nullsummen-Pruefung je Partie-Runde; Differenz je Partie ueber Partie-Paare (`game_seed`)
  B  Tempo: erster und letzter Steinzug der Runde
  C  Vorlauf: freie Zuege (Leistenkosten 0, Startspielerstein nicht gerechnet) j = 1, 2, 3 eigene Steinzuege
     vor einem erzwungenen Zug; Kontrolle am k-letzten eigenen Steinzug von Brett-Runden ohne Zwang
  D  Was erzwungen wird

Lesehinweis zu C (k-Zaehlung): in Brett-Runden MIT Zwang liegt der erzwungene Zug selbst meist unter den
letzten eigenen Zuegen und hat dort per Definition weniger freie Zuege; das ist Konstruktion, kein Befund.

Aufruf:
    python -X utf8 -u tools/probes/forced_floor_origin_probe.py --artifact <arena.json> [--artifact ...]
        [--workers 4] [--limit N] [--out ergebnis.json]
"""
from __future__ import annotations

import argparse
import json
import multiprocessing
import os
import pathlib
import re
import statistics
import sys
import time

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import arena_forced_floor_share as base_probe  # noqa: E402 -- setzt selbst `tools/` auf den Pfad

FORCED_CLASSES = ("forced", "only_other_move")
ROUNDS = (1, 2, 3, 4, 5)
LOOKBACK = (1, 2, 3)
ROUND_FILTERS = [(f"R{r}", (r,)) for r in ROUNDS] + [("all", ROUNDS)]
TAKE_COUNT = re.compile(r"(\d+)(?: \([\d+]+\))?× ")


class _OriginProbeGame(base_probe._FloorProbeGame):
    """Wie die Huelle des Bestands, merkt sich zusaetzlich JEDE Stellung vor einem Steinzug."""

    def __getattr__(self, name):
        attr = super().__getattr__(name)
        if name != "apply_stone":
            return attr

        def wrapper(source, color, row, factory_id=None, moon_order=None):
            pre = json.loads(self._inner.state_json())
            pre_exact = self._inner.state_json_exact()
            log_start = self._inner.log_len()
            result = attr(source, color, row, factory_id, moon_order)
            lines = [line for line in self._inner.log_since(log_start) if not line.startswith("#a ")]
            counts = [int(m.group(1)) for m in map(TAKE_COUNT.search, lines) if m]
            self._owner.stone_records[-1].update(
                pre=pre, pre_exact=pre_exact, color=color, move=[source, factory_id, color, row],
                log_line=lines[0] if lines else None, taken_tiles=counts[0] if counts else None)
            return result

        return wrapper


def _worker_init():
    base_probe._worker_init()
    agl = sys.modules["analyze_game_log"]
    floor_replayer = agl.Replayer

    class OriginProbeReplayer(floor_replayer):
        def __init__(self, *a, **kw):
            super().__init__(*a, **kw)
            self.g = _OriginProbeGame(self.g._inner, self)

    agl.Replayer = OriginProbeReplayer


def probe_position(record: dict) -> dict:
    """Alle erlaubten Steinzuege (entdoppelt wie im Bestand) auf Kopien ausfuehren."""
    mosaic_rust = base_probe._W["mr"]
    pre, player = record["pre"], record["player"]
    floor_before = base_probe.floor_cost(len(pre["players"][player]["floor"]))
    seen = set()
    costs = []
    free_colors = set()
    free = 0
    for move in pre["valid_moves"]:
        if move["type"] != "stone":
            continue
        key = (move["source"], move.get("factory_id"), move["color"], move["row"])
        if key in seen:
            continue
        seen.add(key)
        clone = mosaic_rust.PyGame.from_state_json_exact(record["pre_exact"], 0)
        clone.apply_stone(move["source"], move["color"], move["row"], move.get("factory_id"), move.get("moon_order"))
        after = json.loads(clone.state_json())["players"][player]
        cost = base_probe.floor_cost(len(after["floor"])) - floor_before
        costs.append(cost)
        if cost == 0:
            free += 1
            free_colors.add(move["color"])
    return {"legal": len(seen), "free": free, "free_colors": sorted(free_colors),
            "min_cost": min(costs) if costs else None}


def _replay_one(task):
    index, game = task
    cpu_started = time.process_time()
    game = dict(game, log=[line for line in game["log"] if not base_probe.DIAGNOSTIC_LINE.match(line)])
    rep, complete, _attempts, _reach, divergence = base_probe._W["alc"].replay_game(game)
    records = list(rep.stone_records) if complete else []
    by_board: dict = {}
    for i, r in enumerate(records):
        r["forced"] = r["cost"] > 0 and r.get("class") in FORCED_CLASSES
        by_board.setdefault((r["round"], r["player"]), []).append(i)
    needed = set()
    for idxs in by_board.values():
        needed.update(idxs[-len(LOOKBACK):])
        for pos, i in enumerate(idxs):
            if records[i]["forced"]:
                needed.update(idxs[max(0, pos - len(LOOKBACK)):pos + 1])
    mismatches = 0
    for i in sorted(needed):
        r = records[i]
        r["position"] = probe_position(r)
        # Selbstpruefung gegen den Bestand: gleiche Zugzahl und gleiches Minimum
        if "alternatives" in r:
            mismatches += (r["position"]["legal"] != r["alternatives"]) or (r["position"]["min_cost"] != r["min_cost"])
    # Beispiel fuer die Pruefung von Hand: erster erzwungener Zug mit zwei frueheren eigenen Zuegen
    sample = None
    for (rnd, player), idxs in by_board.items():
        for pos, i in enumerate(idxs):
            if sample is None and records[i]["forced"] and pos >= 2:
                alternatives = []
                pre = records[i]["pre"]
                for move in pre["valid_moves"]:
                    if move["type"] == "stone":
                        entry = [move["source"], move.get("factory_id"), move["color"], move["row"]]
                        if entry not in alternatives:
                            alternatives.append(entry)
                sample = {"game_index": index, "round": rnd, "player": player, "cost": records[i]["cost"],
                          "class": records[i]["class"], "played": records[i]["move"],
                          "log_line": records[i]["log_line"], "legal_stone_moves": alternatives,
                          "position": records[i]["position"],
                          "earlier": [{"j": j, "log_line": records[idxs[pos - j]]["log_line"],
                                       "position": records[idxs[pos - j]]["position"]} for j in (1, 2)],
                          "own_lines_of_round": [records[k]["log_line"] for k in idxs]}
    for r in records:
        for key in ("pre", "pre_exact"):
            r.pop(key, None)
    return {"index": index, "complete": complete, "cpu_s": time.process_time() - cpu_started,
            "game_seed": game["game_seed"], "side_names": game["side_names"], "records": records,
            "mismatches": mismatches, "sample": sample,
            "divergence": None if complete else str(divergence)[:200]}


# ─── Auswertung ──────────────────────────────────────────────────────────────

def mean(values):
    return statistics.fmean(values) if values else None


def share(values):
    return sum(bool(v) for v in values) / len(values) if values else None


def cluster_mean(items):
    """items = [(game_seed, Wert)]: Mittel ueber die Werte, Standardfehler ueber Partie-Paare."""
    if not items:
        return {"n": 0, "mean": None, "se": None, "pairs": 0}
    average = statistics.fmean(v for _, v in items)
    residuals: dict = {}
    for seed, value in items:
        residuals[seed] = residuals.get(seed, 0.0) + value - average
    n_pairs = len(residuals)
    se = None
    if n_pairs > 1:
        se = (n_pairs / (n_pairs - 1) * sum(v * v for v in residuals.values())) ** 0.5 / len(items)
    return {"n": len(items), "mean": average, "se": se, "pairs": n_pairs}


def pearson(xs, ys):
    if len(xs) < 2 or len(set(xs)) < 2 or len(set(ys)) < 2:
        return None
    return statistics.correlation(xs, ys)


def build_board_rounds(results, side_a):
    """Eine Zeile je (Partie, Runde, Seite), in Spielreihenfolge der Runde."""
    boards = []
    for res in results:
        if not res["complete"]:
            continue
        by_round: dict = {}
        for r in res["records"]:
            by_round.setdefault(r["round"], []).append(r)
        for rnd, records in sorted(by_round.items()):
            for player, side in enumerate(res["side_names"]):
                own = [r for r in records if r["player"] == player]
                forced = [(pos, r) for pos, r in enumerate(own) if r["forced"]]
                boards.append({
                    "game": res["index"], "seed": res["game_seed"], "round": rnd, "side": side, "own": own,
                    "forced": forced, "forced_cost": sum(r["cost"] for _, r in forced),
                    "is_first": records[0]["player"] == player, "is_last": records[-1]["player"] == player,
                    "last_of_round": records[-1],
                })
    return boards


def block_a(boards, sides, rounds):
    per_round: dict = {}
    for b in boards:
        if b["round"] in rounds:
            per_round.setdefault((b["game"], b["round"]), {})[b["side"]] = b
    a_costs = [p[sides[0]]["forced_cost"] for p in per_round.values()]
    b_costs = [p[sides[1]]["forced_cost"] for p in per_round.values()]
    hit = [(x > 0) + (y > 0) for x, y in zip(a_costs, b_costs)]
    diff: dict = {}
    for (game, _), p in per_round.items():
        entry = diff.setdefault(game, [p[sides[0]]["seed"], 0])
        entry[1] += p[sides[0]]["forced_cost"] - p[sides[1]]["forced_cost"]
    pairs: dict = {}
    for seed, value in diff.values():
        pairs.setdefault(seed, []).append(value)
    pair_means = [statistics.fmean(v) for v in pairs.values()]
    return {
        "game_rounds": len(per_round), "cost_first_side": mean(a_costs), "cost_second_side": mean(b_costs),
        "cost_sum": mean([x + y for x, y in zip(a_costs, b_costs)]),
        "share_neither": share([h == 0 for h in hit]), "share_exactly_one": share([h == 1 for h in hit]),
        "share_both": share([h == 2 for h in hit]), "correlation": pearson(a_costs, b_costs),
        "game_diff_mean": mean(pair_means),
        "game_diff_se": statistics.stdev(pair_means) / len(pair_means) ** 0.5 if len(pair_means) > 1 else None,
        "pairs": len(pair_means),
    }


def block_b(mine):
    def cell(rows):
        result = cluster_mean([(b["seed"], b["forced_cost"]) for b in rows])
        result["share_with_forced"] = share([b["forced"] for b in rows])
        result["own_moves"] = mean([len(b["own"]) for b in rows])
        return result

    moves = [(b, r) for b in mine for _, r in b["forced"]]
    return {
        "board_rounds": len(mine), "share_first": share([b["is_first"] for b in mine]),
        "share_last": share([b["is_last"] for b in mine]), "own_moves": mean([len(b["own"]) for b in mine]),
        "first_yes": cell([b for b in mine if b["is_first"]]), "first_no": cell([b for b in mine if not b["is_first"]]),
        "last_yes": cell([b for b in mine if b["is_last"]]), "last_no": cell([b for b in mine if not b["is_last"]]),
        "forced_moves": len(moves),
        "forced_share_last_of_round": share([r is b["last_of_round"] for b, r in moves]),
        "forced_share_last_own": share([r is b["own"][-1] for b, r in moves]),
    }


def position_stats(records):
    free = [r["position"]["free"] for r in records]
    return {
        "n": len(records), "free_mean": mean(free), "legal_mean": mean([r["position"]["legal"] for r in records]),
        "free_dist": {"0": share([f == 0 for f in free]), "1-2": share([1 <= f <= 2 for f in free]),
                      "3-5": share([3 <= f <= 5 for f in free]), "6+": share([f >= 6 for f in free])},
        "share_played_cost": share([r["cost"] > 0 for r in records]),
    }


def block_c(mine):
    lead = {}
    for j in LOOKBACK:
        pairs = [(b["own"][pos - j], r) for b in mine for pos, r in b["forced"] if pos - j >= 0]
        lead[str(j)] = position_stats([early for early, _ in pairs])
        lead[str(j)]["share_color_had_free"] = share(
            [r["color"] in early["position"]["free_colors"] for early, r in pairs])
    by_end = {}
    for label, wanted in (("forced_round", True), ("unforced_round", False)):
        group = [b for b in mine if bool(b["forced"]) is wanted]
        by_end[label] = {"board_rounds": len(group),
                         "k": {str(k): position_stats([b["own"][-k] for b in group if len(b["own"]) >= k])
                               for k in LOOKBACK}}
    return {"before_forced_move": lead, "by_round_end": by_end}


def block_d(mine):
    records = [r for b in mine for _, r in b["forced"]]
    costs = [r["cost"] for r in records]
    return {
        "forced_moves": len(records), "moves_per_board_round": len(records) / len(mine) if mine else None,
        "cost_per_board_round": sum(costs) / len(mine) if mine else None,
        "taken_tiles_mean": mean([r["taken_tiles"] for r in records if r["taken_tiles"] is not None]),
        "taken_tiles_missing": sum(r["taken_tiles"] is None for r in records),
        "floor_tiles_mean": mean([r["floor_tiles"] for r in records]), "cost_mean": mean(costs),
        "share_start_stone": share([r["start_stone"] for r in records]),
        "share_direct": share([r["direct"] for r in records]),
        "share_overflow": share([not r["direct"] for r in records]),
        "cost_dist": {"1": share([c == 1 for c in costs]), "2": share([c == 2 for c in costs]),
                      "3": share([c == 3 for c in costs]), "4+": share([c >= 4 for c in costs])},
    }


def summarize(results, sides):
    boards = build_board_rounds(results, sides[0])
    games = len({b["game"] for b in boards})
    output = {"A": {}, "sides": {}}
    for label, rounds in ROUND_FILTERS:
        output["A"][label] = block_a(boards, sides, rounds)
    for side in sides:
        entry = {"games": games, "forced_cost_per_board": None, "B": {}, "C": {}, "D": {}}
        entry["forced_cost_per_board"] = (sum(b["forced_cost"] for b in boards if b["side"] == side) / games
                                          if games else None)
        for label, rounds in ROUND_FILTERS:
            mine = [b for b in boards if b["side"] == side and b["round"] in rounds]
            entry["B"][label] = block_b(mine)
            entry["C"][label] = block_c(mine)
            entry["D"][label] = block_d(mine)
        output["sides"][side] = entry
    return output


# ─── Druck ───────────────────────────────────────────────────────────────────

def num(value, digits=2, width=6):
    return f"{'-':>{width}}" if value is None else f"{value:{width}.{digits}f}"


def pct(value, width=5):
    return f"{'-':>{width}}" if value is None else f"{value:{width}.0%}"


def print_arena(summary, sides):
    print(f"\nA) Partie-Runden: erzwungene Kosten, erste Seite = {sides[0]}, zweite = {sides[1]}")
    print(f"  {'Rd':4s} {'n':>5s} {'erste':>6s} {'zweite':>6s} {'Summe':>6s} {'keine':>5s} {'eine':>5s} "
          f"{'beide':>5s} {'Korr.':>6s} {'Diff/Partie':>11s} {'SE':>6s} {'Paare':>5s}")
    for label, a in summary["A"].items():
        print(f"  {label:4s} {a['game_rounds']:5d} {num(a['cost_first_side'])} {num(a['cost_second_side'])} "
              f"{num(a['cost_sum'])} {pct(a['share_neither'])} {pct(a['share_exactly_one'])} {pct(a['share_both'])} "
              f"{num(a['correlation'])} {num(a['game_diff_mean'], width=11)} {num(a['game_diff_se'])} {a['pairs']:5d}")
    for side, entry in summary["sides"].items():
        print(f"\n== {side}: {entry['games']} Partien, erzwungene Kosten je Brett "
              f"{num(entry['forced_cost_per_board']).strip()}")
        print("B) Tempo: erzwungene Kosten je Brett-Runde (in Klammern n Brett-Runden)")
        print(f"  {'Rd':4s} {'erster':>6s} {'letzter':>7s} {'Zuege':>5s} | {'erster ja':>12s} {'erster nein':>12s} "
              f"| {'letzter ja':>12s} {'letzter nein':>12s} | erzw.: {'letzt.Runde':>11s} {'letzt.eig.':>10s}")
        for label, b in entry["B"].items():
            cells = [f"{num(b[k]['mean'], width=5)} ({b[k]['n']:4d})" for k in
                     ("first_yes", "first_no", "last_yes", "last_no")]
            print(f"  {label:4s} {pct(b['share_first'], 6)} {pct(b['share_last'], 7)} {num(b['own_moves'], 1, 5)} | "
                  f"{cells[0]} {cells[1]} | {cells[2]} {cells[3]} |        "
                  f"{pct(b['forced_share_last_of_round'], 11)} {pct(b['forced_share_last_own'], 10)}")
        total = entry["C"]["all"]
        print("C) Vorlauf, alle Runden: j eigene Steinzuege vor dem erzwungenen Zug")
        print(f"  {'j':>2s} {'n':>5s} {'frei':>6s} {'erlaubt':>7s} {'0':>5s} {'1-2':>5s} {'3-5':>5s} {'6+':>5s} "
              f"{'gesp.Kosten':>11s} {'Farbe frei':>10s}")
        for j, s in total["before_forced_move"].items():
            d = s["free_dist"]
            print(f"  {j:>2s} {s['n']:5d} {num(s['free_mean'])} {num(s['legal_mean'], 1, 7)} {pct(d['0'])} "
                  f"{pct(d['1-2'])} {pct(d['3-5'])} {pct(d['6+'])} {pct(s['share_played_cost'], 11)} "
                  f"{pct(s['share_color_had_free'], 10)}")
        print("   k-letzter eigener Steinzug, Runde endet erzwungen (ERZW) gegen nicht erzwungen (FREI)")
        print(f"  {'Rd':4s} {'k':>2s} | {'n ERZW':>6s} {'frei':>6s} {'erlaubt':>7s} {'frei=0':>6s} {'Kosten':>6s} "
              f"| {'n FREI':>6s} {'frei':>6s} {'erlaubt':>7s} {'frei=0':>6s} {'Kosten':>6s}")
        for label, c in entry["C"].items():
            for k in ("1", "2", "3"):
                cells = []
                for end in ("forced_round", "unforced_round"):
                    s = c["by_round_end"][end]["k"][k]
                    cells.append(f"{s['n']:6d} {num(s['free_mean'])} {num(s['legal_mean'], 1, 7)} "
                                 f"{pct(s['free_dist']['0'], 6)} {pct(s['share_played_cost'], 6)}")
                print(f"  {label:4s} {k:>2s} | {cells[0]} | {cells[1]}")
        print("   freie Zuege vor dem erzwungenen Zug je Runde (j = 1 / 2 / 3)")
        for label, c in entry["C"].items():
            lead = c["before_forced_move"]
            print(f"  {label:4s} frei " + " / ".join(num(lead[j]["free_mean"]).strip() for j in "123")
                  + "   Farbe frei " + " / ".join(pct(lead[j]["share_color_had_free"]).strip() for j in "123")
                  + "   n " + " / ".join(str(lead[j]["n"]) for j in "123"))
        print("D) Erzwungene Zuege")
        print(f"  {'Rd':4s} {'n':>5s} {'Kost/BR':>7s} {'Steine':>6s} {'Leiste':>6s} {'Kosten':>6s} {'Start':>5s} "
              f"{'direkt':>6s} {'Ueberl.':>7s} | {'1':>5s} {'2':>5s} {'3':>5s} {'4+':>5s}")
        for label, d in entry["D"].items():
            dist = d["cost_dist"]
            print(f"  {label:4s} {d['forced_moves']:5d} {num(d['cost_per_board_round'], width=7)} "
                  f"{num(d['taken_tiles_mean'])} {num(d['floor_tiles_mean'])} {num(d['cost_mean'])} "
                  f"{pct(d['share_start_stone'])} {pct(d['share_direct'], 6)} {pct(d['share_overflow'], 7)} | "
                  f"{pct(dist['1'])} {pct(dist['2'])} {pct(dist['3'])} {pct(dist['4+'])}")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--artifact", action="append", required=True)
    parser.add_argument("--workers", type=int, default=4)
    parser.add_argument("--limit", type=int, default=None, help="nur die ersten N Partien je Artefakt")
    parser.add_argument("--out")
    args = parser.parse_args()
    started_wall = time.time()
    worker_cpu = 0.0
    output = {"probe": "forced_floor_origin_probe", "arenas": []}
    total_games = 0
    for path in args.artifact:
        with open(path, encoding="utf-8") as handle:
            data = json.load(handle)
        games = data["games"][: args.limit] if args.limit else data["games"]
        sides = games[0]["side_names"]
        total_games += len(games)
        print(f"# {os.path.basename(path)}: {len(games)} Partien, Seiten {sides}", flush=True)
        results = []
        ctx = multiprocessing.get_context("spawn")
        with ctx.Pool(args.workers, initializer=_worker_init) as pool:
            for done, res in enumerate(pool.imap_unordered(_replay_one, list(enumerate(games)), chunksize=2), 1):
                results.append(res)
                if done % 25 == 0 or done == len(games):
                    complete = sum(r["complete"] for r in results)
                    print(f"  {done}/{len(games)} Partien nachgespielt, {complete} vollstaendig, "
                          f"{time.time() - started_wall:.0f} s", flush=True)
        results.sort(key=lambda r: r["index"])
        worker_cpu += sum(r["cpu_s"] for r in results)
        complete = sum(r["complete"] for r in results)
        mismatches = sum(r["mismatches"] for r in results)
        print(f"  vollstaendig nachgespielt: {complete} von {len(results)} Partien "
              f"(unvollstaendige zaehlen nicht mit); Abweichungen der Selbstpruefung: {mismatches}")
        summary = summarize(results, sides)
        if complete:
            print_arena(summary, sides)
        output["arenas"].append({
            "artifact": os.path.basename(path), "games": len(results), "complete": complete, "side_names": sides,
            "mismatches": mismatches, **summary,
            "check_sample": next((r["sample"] for r in results if r["sample"]), None),
            "incomplete": [{"index": r["index"], "divergence": r["divergence"]}
                           for r in results if not r["complete"]][:20]})
    wall = time.time() - started_wall
    output["laufzeit"] = {"wanduhr_s": round(wall, 1), "cpu_s": round(worker_cpu, 1), "threads": args.workers,
                          "s_je_partie": round(wall / total_games, 3) if total_games else None}
    print(f"\nLaufzeit {wall:.0f} s Wanduhr, {args.workers} Prozesse, {output['laufzeit']['s_je_partie']} s je Partie, "
          f"CPU {worker_cpu:.0f} s")
    if args.out:
        with open(args.out, "w", encoding="utf-8") as handle:
            json.dump(output, handle, indent=1, ensure_ascii=False)
        print(f"geschrieben: {args.out}")


if __name__ == "__main__":
    main()
