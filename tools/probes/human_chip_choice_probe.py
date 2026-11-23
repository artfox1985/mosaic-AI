# -*- coding: utf-8 -*-
"""tools/probes/human_chip_choice_probe.py -- waehlen Menschen andere Chips als die gierige Regel?

Frage: Bei einer Musterreihen-Vollendung mit Bonus-Chips waehlt die Engine-Regel
`round_end::greedy_chip_alloc` gierig. Menschen waehlen in der GUI seit 2026-08-30 ausdruecklich
(server.py: `apply_tiling_chips_with`, Commit 66546998); vorher hat der Server die Auswahl
verworfen und gierig angewandt. Seit 2026-09-07 nennt die Logzeile die verbrauchten Plaettchen.
Weicht die menschliche Wahl ab, und ist sie besser?

Daten: `static/log/game_*.log`, nachgespielt mit `tools/analyze_game_log.py::run` (ohne Orakel).
Die Sonde haengt sich an `Replayer.apply_chip_completion` und `maybe_silent_chip_complete` und
nimmt den EXAKTEN Zustand (`PyGame.state_json_exact`) unmittelbar VOR und NACH der Vollendung
auf. Kandidaten kommen aus der Engine (`PyGame.chip_allocations_json`, py.rs:581); die gierige
Auswahl aus dem Python-Spiegel `greedy_alloc` der Vorgaenger-Sonde
(tools/probes/chip_allocation_probe.py, beim Start gegen die Engine-Testfaelle geprueft).

Je Vollendung mit Chip-Angabe im Log:
  echte Wahl      = mehr als eine verschiedene Rest-Chip-Mehrfachmenge unter den Kandidaten
  abweichend      = Mehrfachmenge der Farbsignaturen der verbrauchten Chips != gierig
  V_x             = top1 der Loeser-Punkte der laufenden Tiling-Phase nach Auswahl x
                    (`tiling_candidates_json(state, p, k=1)`, exakte Allokationen im Rest)
  Kontrolle       = top1(Zustand NACH der echten Vollendung) gegen top1(Spiegel-Anwendung)
Spaeterer Vorteil (Naeherung): fuer jede spaetere Chip-Vollendung desselben Spielers wird die
Hand kontrafaktisch umgebaut (Chips, die der Mensch behielt und gierig verbraucht haette, raus;
Chips, die gierig behalten haette, rein) und geprueft, ob die spaetere Vollendung dann noch
eine Allokation haette. Zwischenzeitliche Verluste derselben Chips -> "unaufloesbar".

    python -u tools/probes/human_chip_choice_probe.py \
        --out evaluations/artifacts/human_chip_choice_probe_20261124.json
"""
from __future__ import annotations

import argparse
import glob
import json
import pathlib
import sys
import time
from collections import Counter

ROOT = pathlib.Path(__file__).resolve().parents[2]
for _p in (ROOT, ROOT / "tools", ROOT / "tools" / "probes"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

import mosaic_rust as mr  # noqa: E402
import analyze_game_log as agl  # noqa: E402
from chip_allocation_probe import (  # noqa: E402
    Solver, apply_alloc, chip_allocations, chip_sig, greedy_alloc, selftest,
)
from runtime_block import laufzeit_block  # noqa: E402

SERVER_CHOICE_DATE = "20260830"  # server.py respektiert die Auswahl erst ab hier (66546998)


# ── Haken in den Replayer ────────────────────────────────────────────────────

_orig_logged = agl.Replayer.apply_chip_completion
_orig_silent = agl.Replayer.maybe_silent_chip_complete


def _hooked_logged(self, lines, li, actor, pattern_row):
    pre = self.g.state_json_exact()
    body = lines[li].body if li < len(lines) else ""
    n_before = len(self.chip_events)
    out = _orig_logged(self, lines, li, actor, pattern_row)
    if len(self.chip_events) > n_before:
        ev = self.chip_events[-1]
        ev["pre"] = pre
        ev["post"] = self.g.state_json_exact()
        ev["body"] = body
        ev["round"] = self.g.round_number()
    return out


def _hooked_silent(self, actor, pattern_row):
    pre = self.g.state_json_exact()
    n_before = len(self.chip_events)
    out = _orig_silent(self, actor, pattern_row)
    if len(self.chip_events) > n_before:
        ev = self.chip_events[-1]
        ev["pre"] = pre
        ev["post"] = self.g.state_json_exact() if out else None
        ev["body"] = ""
        ev["round"] = self.g.round_number()
    return out


agl.Replayer.apply_chip_completion = _hooked_logged
agl.Replayer.maybe_silent_chip_complete = _hooked_silent

# Reihenfolge-Toleranz (nur in dieser Sonde): in Logs bis 2026-10-04 steht die Farbfolge
# INNERHALB eines Chips und die Folge der Chips in der Hand teils anders als im Nachspiel
# ("schwarz+blau" gegen "blau+schwarz"). Der Bestands-Abgleich `_chip_choice_from_log` vergleicht
# zeichengenau, findet dann keinen Kandidaten, faellt auf gierig zurueck und divergiert. Hier
# wird als MEHRFACHMENGE der Farbsignaturen verglichen, in der Wahl wie in der Zeilenprobe.
_orig_choice = agl.Replayer._chip_choice_from_log
_orig_lines_equal = agl.Replayer._lines_equal
ORDER_TOLERATED = {"choice": 0, "line": 0}


def canon_label(colors: str):
    return tuple(sorted(tuple(sorted(c.strip().split("+"))) for c in colors.split(",") if c.strip()))


def _hooked_choice(self, body, actor, cands):
    out = _orig_choice(self, body, actor, cands)
    if out is not None:
        return out
    m = agl.PATTERNS["_CHIP_USE"].search(body)
    if not m or not cands:
        return None
    want = canon_label(m.group("colors"))
    hand = json.loads(self.g.state_json())["players"][actor].get("bonus_chips") or []
    matches = [c for c in cands
               if tuple(sorted(tuple(sorted(hand[i]["colors"])) for i in c)) == want]
    if not matches:
        return None
    if len(matches) > 1:
        self.chip_log_mehrdeutig += 1
    ORDER_TOLERATED["choice"] += 1
    return matches[0]


def _hooked_lines_equal(self, original, replay):
    if _orig_lines_equal(self, original, replay):
        return True
    mo, mr_ = agl.PATTERNS["_CHIP_USE"].search(original), agl.PATTERNS["_CHIP_USE"].search(replay)
    if (mo and mr_ and original[:mo.start()] == replay[:mr_.start()]
            and original[mo.end():] == replay[mr_.end():] and mo.group("n") == mr_.group("n")
            and canon_label(mo.group("colors")) == canon_label(mr_.group("colors"))):
        ORDER_TOLERATED["line"] += 1
        return True
    return False


agl.Replayer._chip_choice_from_log = _hooked_choice
agl.Replayer._lines_equal = _hooked_lines_equal


def greedy_order_robust(hand, color, missing, n_perm=200, seed=0):
    """Ist die gierige Mehrfachmenge unabhaengig von der Handreihenfolge? `greedy_chip_indices`
    nimmt 'die ersten' Chips; weicht die Folge im Nachspiel vom Original ab, ist ein abweichender
    Gierig-Vergleich sonst ein Artefakt. Rueckgabe: Menge der gierigen Mehrfachmengen."""
    import random
    rng = random.Random(seed)
    outs = set()
    for _ in range(n_perm):
        perm = list(range(len(hand)))
        rng.shuffle(perm)
        h2 = [hand[i] for i in perm]
        g = greedy_alloc(h2, color, missing)
        if g is not None:
            outs.add(tuple(sorted(chip_sig(h2[i]) for i in g)))
    return outs


# ── Auswertung ───────────────────────────────────────────────────────────────

def hand_of(st, pi):
    return [set(c["colors"]) for c in st["players"][pi]["bonus_chips"]]


def used_sigs(hand, idx):
    return tuple(sorted(chip_sig(hand[i]) for i in idx))


def rest_sigs(hand, idx):
    used = set(idx)
    return tuple(sorted(chip_sig(c) for i, c in enumerate(hand) if i not in used))


def counterfactual_feasible(later_st, pi, row, keep_extra: Counter, spend_extra: Counter):
    """Spaetere Vollendung mit kontrafaktischer Hand: `keep_extra` (vom Menschen behalten,
    gierig verbraucht) heraus, `spend_extra` (vom Menschen verbraucht, gierig behalten) hinein.
    Rueckgabe: True/False oder None (die behaltenen Chips sind nicht mehr alle in der Hand)."""
    hand = [chip_sig(c) for c in hand_of(later_st, pi)]
    cnt = Counter(hand)
    if any(cnt[s] < n for s, n in keep_extra.items()):
        return None
    cnt.subtract(keep_extra)
    cnt.update(spend_extra)
    cf = [set(s) for s, n in cnt.items() for _ in range(max(n, 0))]
    line = later_st["players"][pi]["pattern_lines"][row]
    missing = line["capacity"] - len(line["tiles"])
    return bool(chip_allocations(cf, line["color"], missing))


def analyze_game(log_path, solver, log):
    header, _lines, _hints = agl.load_log(log_path)
    rep, _lines, li, div = agl.run(log_path, pathlib.Path("none"), 1, 1.0, False, None)
    ai_player = header.get("ai_player")
    if not header.get("ai_enabled", True):
        ai_player = None
    date = log_path.name.split("_")[1]
    names = header["players"]
    events = rep.chip_events
    recs = []
    for k, ev in enumerate(events):
        actor = ev["actor"]
        side = "ai" if actor == ai_player else "human"
        rec = {"log": log_path.name, "date": date, "event": k, "actor": actor,
               "name": names[actor], "side": side, "row": ev["row"] + 1,
               "round": ev.get("round"), "silent": ev["silent"],
               "choice_from_log": bool(ev.get("aus_log")),
               "label_in_log": "Plättchen:" in (ev.get("body") or ""),
               "server_respects_choice": date >= SERVER_CHOICE_DATE}
        recs.append(rec)
        if "pre" not in ev:
            rec["error"] = "kein Vorzustand"
            continue
        st = json.loads(ev["pre"])
        hand = hand_of(st, actor)
        line = st["players"][actor]["pattern_lines"][ev["row"]]
        color, missing = line["color"], line["capacity"] - len(line["tiles"])
        cands = ev["cands"]
        rec.update({"n_chips": len(hand), "missing": missing, "n_alloc": len(cands),
                    "n_rest_distinct": len({rest_sigs(hand, c) for c in cands})})
        rec["real_choice"] = rec["n_rest_distinct"] >= 2
        g = greedy_alloc(hand, color, missing)
        if g is None:
            rec["error"] = "Spiegel findet keine gierige Allokation"
            continue
        rec["greedy_in_cands"] = used_sigs(hand, g) in {used_sigs(hand, c) for c in cands}
        if not rec["choice_from_log"] or ev["choice"] is None:
            continue  # Wahl nicht aus dem Log bekannt
        ch = ev["choice"]
        rec["used"] = ["+".join(sorted(s)) for s in used_sigs(hand, ch)]
        rec["used_greedy"] = ["+".join(sorted(s)) for s in used_sigs(hand, g)]
        rec["differs"] = used_sigs(hand, ch) != used_sigs(hand, g)
        gset = greedy_order_robust(hand, color, missing)
        rec["n_greedy_variants_over_hand_order"] = len(gset)
        rec["differs_from_every_greedy_order"] = used_sigs(hand, ch) not in gset
        rec["rest_differs"] = rest_sigs(hand, ch) != rest_sigs(hand, g)
        v_choice = solver.top1(apply_alloc(st, actor, ev["row"], ch), actor)
        if ev.get("post"):
            rec["check_post_top1_eq_mirror"] = solver.top1(json.loads(ev["post"]), actor) == v_choice
        rec["v_choice"] = v_choice
        if rec["differs"]:
            rec["v_greedy"] = solver.top1(apply_alloc(st, actor, ev["row"], g), actor)
            vs = [solver.top1(apply_alloc(st, actor, ev["row"], c), actor) for c in cands]
            rec["v_best"] = max(vs)
            rec["diff_choice_minus_greedy"] = v_choice - rec["v_greedy"]
            # spaetere Vollendungen desselben Spielers
            hc, gc = Counter(used_sigs(hand, ch)), Counter(used_sigs(hand, g))
            keep_extra, spend_extra = gc - hc, hc - gc
            later = []
            for k2 in range(k + 1, len(events)):
                e2 = events[k2]
                if e2["actor"] != actor or "pre" not in e2:
                    continue
                st2 = json.loads(e2["pre"])
                feas = counterfactual_feasible(st2, actor, e2["row"], keep_extra, spend_extra)
                later.append({"event": k2, "round": e2.get("round"), "row": e2["row"] + 1,
                              "same_phase": e2.get("round") == ev.get("round"),
                              "feasible_under_greedy": feas})
            rec["later"] = later
            rec["later_enabled_by_choice"] = any(x["feasible_under_greedy"] is False for x in later)
    gm = {"log": log_path.name, "date": date, "players": names, "ai_player": ai_player,
          "lines_reached": li, "divergence": div, "n_events": len(events),
          "chip_from_log": rep.chip_aus_log, "chip_log_ambiguous": rep.chip_log_mehrdeutig}
    log(f"  {log_path.name}: {len(events)} Chip-Ereignisse, aus Log {rep.chip_aus_log}, "
        f"Divergenz={'ja' if div else 'nein'}")
    return gm, recs


def summarize(recs, side):
    rs = [r for r in recs if r["side"] == side]
    known = [r for r in rs if "differs" in r]
    diff = [r for r in known if r["differs"]]
    d = [r["diff_choice_minus_greedy"] for r in diff]
    return {
        "n_completions": len(rs),
        "n_logged": sum(1 for r in rs if not r["silent"]),
        "n_silent": sum(1 for r in rs if r["silent"]),
        "n_with_label": sum(1 for r in rs if r["label_in_log"]),
        "n_server_respects_choice": sum(1 for r in rs if r["server_respects_choice"]),
        "n_reconstructed": len(known),
        "n_real_choice": sum(1 for r in known if r["real_choice"]),
        "n_differs": len(diff),
        "n_differs_with_real_choice": sum(1 for r in diff if r["real_choice"]),
        "n_rest_differs": sum(1 for r in known if r["rest_differs"]),
        "n_differs_from_every_greedy_order": sum(1 for r in known if r["differs_from_every_greedy_order"]),
        "n_greedy_order_dependent": sum(1 for r in known if r["n_greedy_variants_over_hand_order"] > 1),
        "diff_points_choice_minus_greedy": d,
        "sum_diff_points": sum(d),
        "n_choice_better": sum(1 for x in d if x > 0),
        "n_choice_worse": sum(1 for x in d if x < 0),
        "n_choice_below_best": sum(1 for r in diff if r["v_choice"] < r["v_best"]),
        "n_later_enabled": sum(1 for r in diff if r.get("later_enabled_by_choice")),
        "n_check_mirror_ok": sum(1 for r in known if r.get("check_post_top1_eq_mirror")),
        "n_check_mirror_total": sum(1 for r in known if "check_post_top1_eq_mirror" in r),
        "n_greedy_in_cands": sum(1 for r in rs if r.get("greedy_in_cands")),
        "n_errors": sum(1 for r in rs if "error" in r),
    }


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--logs", default="static/log/game_*.log")
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)

    selftest()
    print("[selbsttest] Allokations-Spiegel gegen die Engine-Testfaelle: OK", flush=True)
    t0, c0 = time.monotonic(), time.process_time()
    solver = Solver(mr)
    files = sorted(glob.glob(str(ROOT / args.logs)))
    games, recs = [], []
    for i, f in enumerate(files, 1):
        print(f"[{i}/{len(files)}] {pathlib.Path(f).name}", flush=True)
        try:
            gm, rr = analyze_game(pathlib.Path(f), solver, lambda m: print(m, flush=True))
        except Exception as e:  # Replay-Fehler je Partie berichten, nicht abbrechen
            print(f"  FEHLER: {e!r}", flush=True)
            games.append({"log": pathlib.Path(f).name, "error": repr(e)})
            continue
        games.append(gm)
        recs.extend(rr)
    result = {
        "tool": "human_chip_choice_probe",
        "question": "Menschliche Chip-Aufteilung gegen round_end::greedy_chip_alloc",
        "unit_points": "Loeser-Punkte der laufenden Tiling-Phase (tiling_candidates_json top1)",
        "n_logs": len(files),
        "n_logs_replayed_clean": sum(1 for g in games if "error" not in g and not g.get("divergence")),
        "summary": {"human": summarize(recs, "human"), "ai": summarize(recs, "ai")},
        "order_tolerated": dict(ORDER_TOLERATED),
        "solver": {"calls": solver.calls, "s": round(solver.t, 2)},
        "games": games,
        "completions": recs,
        "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=1, n_games=len(files)),
    }
    out = ROOT / args.out
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, ensure_ascii=False, indent=1), encoding="utf-8")
    print(json.dumps(result["summary"], ensure_ascii=False, indent=1), flush=True)
    print(f"-> {args.out}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
