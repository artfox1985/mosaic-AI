"""Punkte-Anatomie: wann und in welcher Form entstehen die Punkte, und wie werden Bonuschips
eingesetzt? Grundlage fuer die Parameter von T-V (evaluations/PREREG_entity_attention_architecture.md
par.5b, Bauplan T-V) und Teil der Standard-Kennzahlen (CLAUDE.md).

Drei Quellen, je getrennt berichtet:
  logs   Partie-Logs im Engine-Textformat: menschliche Partien (static/log/game_*.log) und
         Arena-Artefakte mit --log-games (Feld `log` je Partie). Je Spieler und Runde:
         Platzierungspunkte (Zeilen "🎯 ... +N Pkt (Reihe r -> ... - Art)"), Spezialpunkte
         ("⭐ ... Spezial-Punkte"), Stapel-Ziehungen ("📦 ... −1 Pkt"), Rundenabrechnung
         ("Strafe -N Pkt"), Endwertung je Platte, Chip-Vervollstaendigungen
         ("🎴 ... komplettiert Reihe r ... (n Plättchen: ...)").
         ACHTUNG: Arena und Self-Play loggen den Chip-Einsatz NICHT (self_play.rs:7501 ruft
         apply_bonus_chips_with ohne log_event); dort fehlt die Chip-Zeile, nicht der Einsatz.
  corpus Chip-Oekonomie aus Self-Play-Records: Chip-Hand je Spieler (`players[i].bonus_chips`)
         an jedem Record; Einsatz = Abnahme der Hand innerhalb der Tiling-Phase einer Runde.

Aufruf:
  python -X utf8 -u tools/probes/points_anatomy.py --human-logs "static/log/game_*.log" \
      --arena "evaluations/artifacts/entity_stage2_arena_seed*.json*" \
      --corpus "data/selfplay_v35-b16-policy-s400_*.pkl" --corpus-max-files 100 \
      --out evaluations/artifacts/points_anatomy_20261122.json
"""
from __future__ import annotations

import argparse
import glob
import json
import os
import re
import sys
import time
from collections import defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
TOOLS = os.path.dirname(HERE)
ROOT = os.path.dirname(TOOLS)
sys.path.insert(0, TOOLS)
sys.path.insert(0, ROOT)
for _stream in (sys.stdout, sys.stderr):
    if hasattr(_stream, "reconfigure"):
        _stream.reconfigure(encoding="utf-8", errors="replace")

from runtime_block import laufzeit_block  # noqa: E402

RE_ROUND = re.compile(r"^\[R(?P<r>\d)\]\s*")
RE_PLACE = re.compile(r"🎯 (?P<name>.+?): \+(?P<pts>\d+) Pkt \(Reihe (?P<row>\d+) → Kuppel [^-]*- (?P<kind>.+)\)")
RE_SPECIAL = re.compile(r"⭐ (?P<name>.+?): \+(?P<pts>\d+) Spezial-Punkte")
RE_STACK = re.compile(r"📦 (?P<name>.+?): \d+\. Kachel vom Stapel gezogen.*?−(?P<pts>\d+) Pkt")
RE_STRAFE = re.compile(r"^(?P<name>[^:]+?): Strafe (?P<pen>-?\d+) Pkt → (?P<score>-?\d+) Gesamt")
RE_CHIPS = re.compile(r"🎴 (?P<name>.+?) komplettiert Reihe (?P<row>\d+).*?\((?P<n>\d+) Plättchen: (?P<colors>[^)]*)\)")
RE_FINAL = re.compile(r"🏆 (?P<name>.+?): Endwertung (?P<total>-?\d+) Pkt → Gesamt: (?P<score>-?\d+) Pkt")
RE_PLATE = re.compile(r"^\s*\S+\s+(?P<plate>[^:]+): (?P<pts>-?\d+) Pkt$")
RE_START = re.compile(r"Spiel gestartet\. (?P<name>.+?) beginnt\.")


def kind_class(kind: str) -> str:
    k = kind.lower()
    h, v = "horizontal" in k, "vertikal" in k
    if h and v:
        return "both"
    if h:
        return "horizontal"
    if v:
        return "vertical"
    return "single"


def parse_log(lines):
    """-> dict name -> Zaehler; dazu Reihenfolge der Namen nach Endwertung."""
    per = defaultdict(lambda: {
        "place_pts": defaultdict(int), "place_n": defaultdict(int),
        "place_kind_pts": defaultdict(lambda: defaultdict(int)),
        "special_pts": defaultdict(int), "stack_pts": defaultdict(int),
        "strafe": defaultdict(int), "chip_rows": defaultdict(list),
        "chip_row_pts": defaultdict(int), "plates": {}, "final_total": None, "final_score": None,
    })
    pending_chip = {}  # (name, round, row) -> index in chip_rows list
    last_final = None
    for raw in lines:
        m = RE_ROUND.match(raw)
        rnd = int(m.group("r")) if m else 0
        line = raw[m.end():] if m else raw.strip()
        if (x := RE_PLACE.search(line)):
            nm, pts, row = x.group("name"), int(x.group("pts")), int(x.group("row"))
            p = per[nm]
            p["place_pts"][rnd] += pts
            p["place_n"][rnd] += 1
            p["place_kind_pts"][rnd][kind_class(x.group("kind"))] += pts
            key = (nm, rnd, row)
            if key in pending_chip:
                p["chip_row_pts"][rnd] += pts
                p["chip_rows"][rnd][pending_chip.pop(key)]["pts"] = pts
            continue
        if (x := RE_SPECIAL.search(line)):
            per[x.group("name")]["special_pts"][rnd] += int(x.group("pts"))
            continue
        if (x := RE_STACK.search(line)):
            per[x.group("name")]["stack_pts"][rnd] -= int(x.group("pts"))
            continue
        if (x := RE_CHIPS.search(line)):
            nm, row = x.group("name"), int(x.group("row"))
            colors = [c.strip() for c in x.group("colors").split(",") if c.strip()]
            per[nm]["chip_rows"][rnd].append({"row": row, "n_chips": int(x.group("n")),
                                              "colors": colors, "pts": None})
            pending_chip[(nm, rnd, row)] = len(per[nm]["chip_rows"][rnd]) - 1
            continue
        if (x := RE_STRAFE.match(line)):
            per[x.group("name")]["strafe"][rnd] += int(x.group("pen"))
            continue
        if (x := RE_FINAL.search(line)):
            last_final = x.group("name")
            per[last_final]["final_total"] = int(x.group("total"))
            per[last_final]["final_score"] = int(x.group("score"))
            continue
        if last_final and (x := RE_PLATE.match(line)):
            per[last_final]["plates"][x.group("plate").strip()] = int(x.group("pts"))
    return per


class Agg:
    """Mittelwerte je Spielerklasse; n je Groesse wird mitgezaehlt."""

    def __init__(self):
        self.n_players = 0
        self.sums = defaultdict(float)
        self.plate_sum = defaultdict(float)
        self.plate_n = defaultdict(int)
        self.chip_events = []
        self.wins = 0.0

    def add(self, p, won):
        self.n_players += 1
        self.wins += won
        for r in range(1, 6):
            s = str(r)
            self.sums[f"r{s}_place"] += p["place_pts"].get(r, 0)
            self.sums[f"r{s}_place_n"] += p["place_n"].get(r, 0)
            for k in ("single", "horizontal", "vertical", "both"):
                self.sums[f"r{s}_place_{k}"] += p["place_kind_pts"].get(r, {}).get(k, 0)
            self.sums[f"r{s}_special"] += p["special_pts"].get(r, 0)
            self.sums[f"r{s}_stack"] += p["stack_pts"].get(r, 0)
            self.sums[f"r{s}_strafe"] += p["strafe"].get(r, 0)
            self.sums[f"r{s}_chip_rows"] += len(p["chip_rows"].get(r, []))
            self.sums[f"r{s}_chip_row_pts"] += p["chip_row_pts"].get(r, 0)
            for ev in p["chip_rows"].get(r, []):
                self.chip_events.append({"round": r, **ev})
        self.sums["final_total"] += p["final_total"] or 0
        self.sums["final_score"] += p["final_score"] or 0
        for plate, pts in p["plates"].items():
            self.plate_sum[plate] += pts
            self.plate_n[plate] += 1

    def summary(self):
        n = max(1, self.n_players)
        out = {"n_players": self.n_players, "win_rate": self.wins / n,
               "mean": {k: round(v / n, 3) for k, v in sorted(self.sums.items())},
               "plates_mean_where_active": {k: {"mean": round(self.plate_sum[k] / self.plate_n[k], 3),
                                               "n": self.plate_n[k]} for k in sorted(self.plate_sum)}}
        ev = self.chip_events
        if ev:
            by_n = defaultdict(int)
            by_row = defaultdict(int)
            for e in ev:
                by_n[e["n_chips"]] += 1
                by_row[e["row"]] += 1
            pts = [e["pts"] for e in ev if e["pts"] is not None]
            out["chip_completions"] = {
                "n_events": len(ev),
                "by_round": {str(r): sum(1 for e in ev if e["round"] == r) for r in range(1, 6)},
                "by_n_chips": dict(sorted(by_n.items())),
                "by_row": dict(sorted(by_row.items())),
                "mean_placement_pts_of_chip_row": round(sum(pts) / len(pts), 3) if pts else None,
                "n_with_pts": len(pts),
            }
        return out


def classify_human(name, ai_names):
    return "ai" if any(a.lower() in name.lower() for a in ai_names) else "human"


def run_logs(args, result):
    # menschliche Logs
    agg = defaultdict(Agg)
    files = sorted(glob.glob(args.human_logs)) if args.human_logs else []
    n_games = 0
    for f in files:
        with open(f, encoding="utf-8", errors="replace") as fh:
            lines = [l.rstrip("\n") for l in fh]
        per = parse_log(lines)
        finals = {nm: p["final_score"] for nm, p in per.items() if p["final_score"] is not None}
        if len(finals) != 2:
            continue
        n_games += 1
        best = max(finals.values())
        for nm, p in per.items():
            if p["final_score"] is None:
                continue
            won = 1.0 if finals[nm] == best and list(finals.values()).count(best) == 1 else (
                0.5 if finals[nm] == best else 0.0)
            agg[classify_human(nm, args.ai_names)].add(p, won)
    result["human_logs"] = {"files": len(files), "games_with_final": n_games,
                            "ai_name_markers": args.ai_names,
                            "by_class": {k: v.summary() for k, v in agg.items()}}
    print(f"[logs] menschliche Logs: {n_games} Partien mit Endwertung aus {len(files)} Dateien", flush=True)

    # Arena-Logs
    agg = defaultdict(Agg)
    n_games = 0
    for f in sorted(glob.glob(args.arena)) if args.arena else []:
        with open(f, encoding="utf-8") as fh:
            d = json.load(fh)
        games = []
        if "block_records" in d:
            for b in d["block_records"]:
                for gk, swap in (("g1", False), ("g2", True)):
                    games += [(g, swap) for g in b.get(gk, [])]
        elif "games" in d:
            # paired_gating --log-games schreibt KEIN `swapped`, sondern
            # `board0_name` (paired_gating.py, GatingTally.add_block): in
            # Orientierung 2 steht Modell B auf Brett 0. Ohne diese Zuordnung
            # liefe jede zweite Partie unter dem falschen Kandidaten.
            games = [(g, g["board0_name"] == d.get("name_b")) if "board0_name" in g
                     else (g, g.get("swapped", False)) for g in d["games"]]
        names = (d.get("config") or {}).get("name_a"), (d.get("config") or {}).get("name_b")
        for g, swap in games:
            per = parse_log(g.get("log", []))
            n_games += 1
            # NetzA steht auf Brett 0. In g1 ist A = Kandidat A, in g2 (vertauscht) Kandidat B.
            for board, label in ((0, "NetzA"), (1, "NetzB")):
                if label not in per:
                    continue
                cand = ("A" if board == 0 else "B") if not swap else ("B" if board == 0 else "A")
                won = 1.0 if g.get("winner") == board else (0.5 if g.get("winner") in (None, -1) else 0.0)
                agg[cand].add(per[label], won)
    result["arena_logs"] = {"games": n_games, "pattern": args.arena,
                            "note": "A = --model-a der Arena, B = --model-b; Chip-Einsatz wird in "
                                    "Arena-Partien nicht geloggt (self_play.rs:7501)",
                            "by_candidate": {k: v.summary() for k, v in agg.items()}}
    print(f"[logs] Arena: {n_games} Partien", flush=True)


def chip_hand(st, i):
    try:
        return len(st["players"][i]["bonus_chips"])
    except (KeyError, IndexError, TypeError):
        return None


def run_corpus(args, result):
    from corpus_io import load_records
    files = sorted(glob.glob(args.corpus))[: args.corpus_max_files]
    spent = defaultdict(int)            # Runde -> verbrauchte Chips (Summe)
    hand_at_tiling_start = defaultdict(list)
    hand_at_end = []
    n_games = 0
    for fi, f in enumerate(files):
        recs = load_records(f)
        games = defaultdict(list)
        for r in recs:
            games[r["game_id"]].append(r)
        for gid, rs in games.items():
            n_games += 1
            for i in (0, 1):
                prev = None
                seen_tiling = set()
                for r in rs:
                    st = r.get("state") or {}
                    h = chip_hand(st, i)
                    if h is None:
                        continue
                    rnd, ph = st.get("round"), st.get("phase")
                    if ph == "tiling" and rnd not in seen_tiling:
                        seen_tiling.add(rnd)
                        hand_at_tiling_start[rnd].append(h)
                    if prev is not None and ph == "tiling" and prev[1] == rnd and h < prev[0]:
                        spent[rnd] += prev[0] - h
                    prev = (h, rnd)
                if prev is not None:
                    hand_at_end.append(prev[0])
        if (fi + 1) % 20 == 0 or fi + 1 == len(files):
            print(f"[corpus] {fi + 1}/{len(files)} Dateien, {n_games} Partien", flush=True)
    sides = max(1, 2 * n_games)
    result["corpus_chips"] = {
        "files": len(files), "games": n_games, "pattern": args.corpus,
        "note": "Einsatz = Abnahme der Chip-Hand zwischen aufeinanderfolgenden Records derselben "
                "Tiling-Phase; ein Einsatz NACH dem letzten Record einer Runde fehlt (Untergrenze). "
                "Hand am Ende = letzter Record der Partie (vor dem Tiling von Runde 5 moeglich).",
        "chips_spent_per_side_by_round": {str(r): round(spent[r] / sides, 3) for r in range(1, 6)},
        "hand_at_tiling_start_mean_by_round": {
            str(r): round(sum(v) / len(v), 3) for r, v in sorted(hand_at_tiling_start.items()) if v},
        "hand_last_record_mean": round(sum(hand_at_end) / len(hand_at_end), 3) if hand_at_end else None,
    }


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--human-logs", default="static/log/game_*.log")
    ap.add_argument("--ai-names", nargs="*", default=["Tessa", "KI", "Netz", "AI", "Bot", "Heuristik"])
    ap.add_argument("--arena", default="evaluations/artifacts/entity_stage2_arena_seed*.json*")
    ap.add_argument("--corpus", default="data/selfplay_v35-b16-policy-s400_*.pkl")
    ap.add_argument("--corpus-max-files", dest="corpus_max_files", type=int, default=100)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    t0, c0 = time.monotonic(), time.process_time()
    result = {}
    run_logs(args, result)
    if args.corpus:
        run_corpus(args, result)
    result["laufzeit"] = laufzeit_block(t0, cpu_start=c0, threads=1)
    with open(args.out, "w", encoding="utf-8") as fh:
        json.dump(result, fh, indent=2, ensure_ascii=False)
    print(f"Artefakt: {args.out}", flush=True)


if __name__ == "__main__":
    main()
