# -*- coding: utf-8 -*-
"""Chip-Nutzung je Runde aus einem Arena-Artefakt (paired_gating --log-games).

Zusatz-Kennzahl der g3-b14-Arena (PREREG_entity_net_tiling.md, Abschnitt "S4-EINGANG IN g3
VERIFIZIEREN"): wie oft wird der Bonus-Chip genommen, eingesetzt und gehalten, Runde 1-4 (Runde 5
wird mitgefuehrt, weil dort der Rest am Spielende steht).

QUELLEN (beide in jeder Partie mit `--log-games`, geprueft an einem g3-b11-Artefakt):

* GENOMMEN im Drafting: Logzeile `<Name>: Bonusplättchen von Fabrik <n> genommen [k/2 diese Runde]`
  (`analyze_game_log.PATTERNS["CHIP_TAKE"]`), Runde aus dem Praefix `[R<n>]`.
* EINGESETZT, GEHALTEN, KOMPLETTIERUNGEN: die Logzeile `[tiling_s0]` (Format in
  `engine/src/self_play.rs`, `format_tiling_s0_line`): je Brett `p<i>` und Runde
  `r<n>:pts,chip_steps,chips_spent,chips_held,...`. `chip_steps` = Chip-Komplettierungen der Runde,
  `chips_spent` = dabei verbrauchte Chips, `chips_held` = Chips auf der Hand am Ende der Tiling-Phase
  (Runde 5: am Spielende ungenutzt).

WARUM NICHT AUS "komplettiert Reihe"-Zeilen: der KI-Pfad (`apply_bonus_chips_with` im Tiling-Schritt)
schreibt KEINE solche Zeile (0 Treffer in 400 Partien des g3-b11-Artefakts t58); die Zaehler in
`[tiling_s0]` sind die einzige Quelle.

BILANZ (Wachter): gehalten(r) = gehalten(r-1) + genommen(r) - eingesetzt(r). Eine Verletzung wird gezaehlt
und im Artefakt ausgewiesen (`bilanz`), nicht still korrigiert.

GRUNDMENGE: Bretter je Modell, jede Partie liefert jedem Modell genau ein Brett (Modell ueber `side_names`,
Brett-Reihenfolge). EINHEIT: Chips (bzw. Komplettierungen) je Brett und Runde. Gepaarte Differenz B minus A:
Mittel je PAAR (`pair_index`, beide Orientierungen), dann Block-t ueber die Paar-Reihenfolge des Laufs
(`--block` Paare je Block, wie `--block-size` der Arena).

Aufruf:
    python -X utf8 tools/probes/chip_usage_from_arena.py <artefakt.json> --block 5 --out <ziel.json>
"""
from __future__ import annotations

import argparse
import json
import math
import re
import sys
import time
from pathlib import Path

_ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(_ROOT / "tools"))
from analyze_game_log import PATTERNS, ROUND_PREFIX  # noqa: E402
from block_stats import block_t  # noqa: E402

ROUNDS = (1, 2, 3, 4, 5)
METRICS = ("taken", "spent", "held_end", "completions")
S0_ROUND = re.compile(r"\br(?P<r>\d+):(?P<vals>[-\d,]+)")
S0_BOARD = re.compile(r"\bp(?P<p>[01]) s0=(?P<flag>[01]) (?P<rest>.*?)(?= \| p[01] s0=|$)")


def parse_tiling_s0(text: str) -> dict[int, dict[int, dict[str, int]]] | None:
    """`[tiling_s0]`-Zeile -> {brett: {runde: {completions, spent, held_end}}}; None ohne Zeile."""
    if "[tiling_s0]" not in text:
        return None
    body = text.split("[tiling_s0]", 1)[1]
    out: dict[int, dict[int, dict[str, int]]] = {}
    for mb in S0_BOARD.finditer(body):
        rounds: dict[int, dict[str, int]] = {}
        for mr in S0_ROUND.finditer(mb.group("rest")):
            vals = [int(v) for v in mr.group("vals").split(",")]
            if len(vals) < 4:
                continue
            rounds[int(mr.group("r"))] = {"completions": vals[1], "spent": vals[2], "held_end": vals[3]}
        out[int(mb.group("p"))] = rounds
    return out or None


def game_chip_stats(game: dict) -> dict[int, dict[int, dict[str, int | None]]]:
    """Eine Partie -> {brett: {runde: {taken, spent, held_end, completions}}}."""
    names = game["names"]
    taken = {b: {r: 0 for r in ROUNDS} for b in (0, 1)}
    s0 = None
    for raw in game.get("log") or []:
        if raw.startswith("#"):
            continue
        m = ROUND_PREFIX.match(raw)
        rnd, text = (int(m.group(1)), m.group(2)) if m else (None, raw)
        if "[tiling_s0]" in text:
            s0 = parse_tiling_s0(text)
            continue
        mt = PATTERNS["CHIP_TAKE"].match(text)
        if mt and rnd in taken[0] and mt.group("name") in names:
            taken[names.index(mt.group("name"))][rnd] += 1
    out: dict[int, dict[int, dict[str, int | None]]] = {}
    for b in (0, 1):
        out[b] = {}
        for r in ROUNDS:
            rec = (s0 or {}).get(b, {}).get(r)
            out[b][r] = {"taken": taken[b][r],
                         "spent": rec["spent"] if rec else None,
                         "held_end": rec["held_end"] if rec else None,
                         "completions": rec["completions"] if rec else None}
    return out


def balance_violations(board: dict[int, dict[str, int | None]]) -> int | None:
    """Anzahl Runden, in denen gehalten(r) != gehalten(r-1) + genommen(r) - eingesetzt(r); None ohne s0-Zeile."""
    prev, bad = 0, 0
    for r in ROUNDS:
        rec = board[r]
        if rec["held_end"] is None:
            return None
        if rec["held_end"] != prev + rec["taken"] - rec["spent"]:
            bad += 1
        prev = rec["held_end"]
    return bad


def _mean(xs: list[float]) -> float:
    return sum(xs) / len(xs) if xs else float("nan")


def _board_values(board: dict[int, dict[str, int | None]]) -> dict[str, float | None]:
    """Je Brett die Kennzahlen als flaches Dict: `<metrik>_r<n>` plus Summen und Rest am Spielende."""
    v: dict[str, float | None] = {}
    for met in METRICS:
        for r in ROUNDS:
            v[f"{met}_r{r}"] = board[r][met]
    for met in ("taken", "spent", "completions"):
        parts = [board[r][met] for r in ROUNDS]
        v[f"{met}_total"] = None if any(p is None for p in parts) else float(sum(parts))
    v["unused_at_end"] = board[5]["held_end"]
    return v


def analyze(artifact: dict, block: int) -> dict:
    games = artifact["games"]
    per_model: dict[str, list[dict]] = {}
    pairs: dict = {}
    skipped = no_s0 = bad_boards = checked = 0
    for i, g in enumerate(games):
        sn = g.get("side_names")
        if not (isinstance(sn, list) and len(sn) == 2 and sn[0] != sn[1]):
            skipped += 1
            continue
        st = game_chip_stats(g)
        recs = {}
        for b in (0, 1):
            vals = _board_values(st[b])
            viol = balance_violations(st[b])
            if viol is None:
                no_s0 += 1
            else:
                checked += 1
                bad_boards += 1 if viol else 0
            per_model.setdefault(sn[b], []).append(vals)
            recs[sn[b]] = vals
        pk = g.get("pair_index")
        pairs.setdefault(pk if pk is not None else ("partie", i), []).append(recs)
    keys = sorted({k for rs in per_model.values() for r in rs for k in r},
                  key=lambda k: (k.split("_r")[0] if "_r" in k else "z" + k, k))
    a_name, b_name = artifact.get("name_a"), artifact.get("name_b")
    names = [n for n in (a_name, b_name) if n in per_model] or sorted(per_model)
    out: dict = {
        "grundmenge": "Bretter je Modell (jede Partie liefert jedem Modell ein Brett, beide Orientierungen)",
        "einheit": "Chips bzw. Komplettierungen je Brett und Runde; unused_at_end = Chips auf der Hand am Spielende",
        "n_partien": len(games) - skipped, "partien_ohne_side_names": skipped,
        "bretter_ohne_tiling_s0_zeile": no_s0,
        "bilanz": {"bretter_geprueft": checked, "bretter_verletzt": bad_boards},
        "modelle": {}, "gepaart_B_minus_A": None,
    }
    for n in names:
        out["modelle"][n] = {"n_bretter": len(per_model[n]),
                             "mittel": {k: _mean([r[k] for r in per_model[n] if r[k] is not None]) for k in keys}}
    if len(names) == 2:
        a, b = names
        diffs: dict[str, list[float]] = {k: [] for k in keys}
        for _pk, pg in pairs.items():
            for k in keys:
                va = [g[a][k] for g in pg if g.get(a, {}).get(k) is not None]
                vb = [g[b][k] for g in pg if g.get(b, {}).get(k) is not None]
                if va and vb:
                    diffs[k].append(_mean(vb) - _mean(va))
        res = {}
        for k, dl in diffs.items():
            n = len(dl)
            m = _mean(dl)
            sd = math.sqrt(sum((x - m) ** 2 for x in dl) / (n - 1)) if n > 1 else 0.0
            se = sd / math.sqrt(n) if n > 1 else 0.0
            blocks, bm, bt = block_t(dl, block)
            res[k] = {"n_paare": n, "mittel_B_minus_A": m, "ci95": [m - 1.96 * se, m + 1.96 * se],
                      "n_bloecke": len(blocks), "block_t": bt}
        out["gepaart_B_minus_A"] = {"B": b, "A": a, "block_paare": block, "kennzahlen": res}
    return out


def print_report(res: dict) -> None:
    names = list(res["modelle"])
    print(f"Partien {res['n_partien']}, Bilanz verletzt: {res['bilanz']['bretter_verletzt']} von "
          f"{res['bilanz']['bretter_geprueft']} Brettern, ohne [tiling_s0]: {res['bretter_ohne_tiling_s0_zeile']}")
    head = "kennzahl".ljust(18) + "".join(n.rjust(14) for n in names)
    print(head + ("   B-A (95%-KI, Block-t)" if res["gepaart_B_minus_A"] else ""))
    gp = res["gepaart_B_minus_A"]
    for k in res["modelle"][names[0]]["mittel"]:
        row = k.ljust(18) + "".join(f"{res['modelle'][n]['mittel'][k]:14.3f}" for n in names)
        if gp:
            d = gp["kennzahlen"][k]
            row += f"   {d['mittel_B_minus_A']:+.3f} [{d['ci95'][0]:+.3f}, {d['ci95'][1]:+.3f}] t {d['block_t']:+.2f}"
        print(row)


def main() -> None:
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("artifact", help="Arena-Artefakt (paired_gating --log-games)")
    p.add_argument("--block", type=int, default=5, help="Paare je Block (= --block-size der Arena)")
    p.add_argument("--out", default=None)
    a = p.parse_args()
    t0, c0 = time.time(), time.process_time()
    art = json.load(open(a.artifact, encoding="utf-8"))
    res = analyze(art, a.block)
    print_report(res)
    wall = time.time() - t0
    res["werkzeug"] = "tools/probes/chip_usage_from_arena.py"
    res["quelle"] = Path(a.artifact).name
    res["laufzeit"] = {"wanduhr_s": round(wall, 2), "cpu_s": round(time.process_time() - c0, 2), "threads": 1,
                       "s_je_partie": round(wall / res["n_partien"], 4) if res["n_partien"] else None}
    if a.out:
        t = Path(a.out)
        t.parent.mkdir(parents=True, exist_ok=True)
        t.write_text(json.dumps(res, indent=2, ensure_ascii=False), encoding="utf-8", newline="\n")
        print(f"Artefakt: {t}")


if __name__ == "__main__":
    main()
