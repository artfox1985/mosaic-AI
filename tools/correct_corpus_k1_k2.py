# -*- coding: utf-8 -*-
"""K1/K2-Korrektur alter Self-Play-Korpora (PREREG_entity_search_generations.md par.3, par.6).

Alte Korpora sind VOR K1 (Startsetzung aus Sicht des Setzenden) und VOR K2 (eigener Zug
"Aufhoeren" im Stapelzug, `dome_stack_stop`, ID 414) erzeugt. Dieses Werkzeug schreibt sie in
korrigierte KOPIEN um; die Originale bleiben unberuehrt.

Regeln (Nutzer-Entscheid bzw. Prereg par.6):

1. Start-Records (ein Policy-Eintrag mit `action.is_start`) werden VERWORFEN: Wert- und
   Policy-Ziel stammen aus der falschen Sicht.
2. Records der WAHLSTUFE mitten im Stapelzug (`state.pending_stack_draw` nicht leer, Policy aus
   `choose_draw_stack_slot`, eventuell `dome_stack_peek`) werden in Spielreihenfolge geteilt:
   A "vor dem Aufhoeren": Zustand wie ihn die Engine mit gesetztem Tor `stack_stop_node`
     schreibt (Vorderseiten verdeckt), Policy {peek: p_peek, stop: Summe der Wahlzuege},
     normiert; `policy_from_revealed_fronts: true` (Policy-Gewicht 0 in
     engine/py/corpus_dataset.py). Wertfelder unveraendert bis auf `root_q` (s.u.).
   B "nach dem Aufhoeren": `stack_draw_stopped: true`, Policy nur die Wahlzuege, renormiert.
     Wertfelder unveraendert. KEIN B, wenn die Partie an dieser Stelle weitergezogen hat
     (naechster Record derselben Partie mit um eins laengerem Stapelzug).
   A traegt kein `root_q`/`root_child_q` (Suchwerte mit Kenntnis der Vorderseiten).
   Records der Rotations- und der Rueckgabestufe (Policy `choose_dome_rotation` bzw.
   `choose_return_first`, ebenfalls mit nicht leerem `pending_stack_draw`) liegen NACH der
   Wahl; sie bleiben unveraendert (Regel 3) und werden eigens gezaehlt.
3. Alle anderen Records unveraendert (dasselbe Objekt, also pickle-gleich).

Zustand A/B: das Werkzeug aendert genau die Felder, die `serialize.rs::state_to_json` bei
gesetztem Tor anders schreibt (Gegenprobe gegen die Engine selbst in
tools/tests/test_correct_corpus_k1_k2.py, Orakel ueber `PyGame.set_stack_stop_node`):

* A: `dome_pool_mask` mit den Bits der unbekannten gezogenen Platten (serialize.rs
  `dome_pool_mask`, `hidden_drawn_tile_ids`), `pending_stack_draw_known`,
  `stack_faces_hidden: true`, in `valid_moves` der Zug `dome_stack_stop` (ID 414) hinter
  `dome_stack_peek`.
* B: `stack_draw_stopped: true`, `dome_stack_peek` aus `valid_moves` entfernt (game.rs
  `validate_draw_stack_peek`: nach dem Aufhoeren nicht mehr legal), die Logzeile des
  Aufhoerens (game.rs, `Action::StopDrawStack`) angehaengt, Fenster 30 wie `log_sichtbar`.

`pending_stack_draw_known`: aus dem Record selbst und dem letzten Record derselben Partie mit
leerem `pending_stack_draw` (der Peek-Entscheid, der den Stapelzug eroeffnet hat) rekonstruiert,
nach derselben Regel wie game.rs `execute_draw_stack_peek` (`dome_pool_top_returner`): eine
Ziehung ist bekannt, wenn das unbekannte Praefix leer war und der oberste bekannte Block dem
Ziehenden gehoert. Status je Record: `prefix` (Praefix nach den Ziehungen > 0, dann kamen alle
Ziehungen aus dem Praefix: alle unbekannt, exakt), `reconstructed` (aus dem Eroeffnungs-Record,
mit Bestandspruefung), `fallback` (kein passender Eroeffnungs-Record: alle unbekannt,
konservativ).

Ausgabe: `data/<praefix>-k12_<zeitstempel>_gNN.pkl` (Cache-Schluessel haengen am Namen).

Aufruf (Lauf ueber das g1-Fenster):
    python -X utf8 -u tools/correct_corpus_k1_k2.py --window data/window_v35_b09.txt \
        --glob "data/selfplay_v35-b16-policy-s400_*.pkl" --workers 8 \
        --out evaluations/artifacts/correct_corpus_k1_k2.json \
        --window-out data/window_entity_g1_k12.txt
"""
from __future__ import annotations

import argparse
import copy
import glob
import json
import os
import pathlib
import re
import sys
import time
from collections import Counter
from concurrent.futures import ProcessPoolExecutor, as_completed

_ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(_ROOT))
from corpus_io import dump_records, load_records  # noqa: E402

STOP_ACTION_ID = 414  # neural_net.py action_to_id("dome_stack_stop"), features.rs (K2)
PEEK = "dome_stack_peek"
STOP = "dome_stack_stop"
CHOOSE = "choose_draw_stack_slot"
LOG_WINDOW = 30  # serialize.rs `log_sichtbar`: take(30)
VERSION_SUFFIX = "-k12"
NAME_RE = re.compile(r"^(selfplay_.+?)(_\d{8}_\d{4}_g\d+\.pkl)$")

COUNT_KEYS = (
    "files", "games", "records_in", "records_out", "start_dropped", "mid_stack",
    "mid_stack_choose_stage", "mid_stack_rotation_stage", "mid_stack_return_stage",
    "mid_stack_other", "split_a", "split_b", "b_dropped_no_choose_mass", "b_dropped_counterfactual",
    "choose_stage_without_peek", "choose_stage_peek_played", "known_prefix",
    "known_reconstructed", "known_fallback", "known_plates_true", "drawn_plates",
)


def output_name(basename: str) -> str:
    """selfplay_<praefix>_<datum>_<zeit>_gNN.pkl -> selfplay_<praefix>-k12_<...>.pkl"""
    m = NAME_RE.match(basename)
    if not m:
        raise ValueError(f"Dateiname passt nicht zum Muster: {basename}")
    if m.group(1).endswith(VERSION_SUFFIX):
        raise ValueError(f"bereits korrigiert: {basename}")
    return m.group(1) + VERSION_SUFFIX + m.group(2)


def corpus_class(basename: str) -> str:
    """Generator-Praefix ohne 'selfplay_' als Klasse der Zaehlung."""
    m = NAME_RE.match(basename)
    return m.group(1)[len("selfplay_"):] if m else "unbekannt"


def is_start_record(rec: dict) -> bool:
    return any((pe.get("action") or {}).get("is_start") for pe in rec.get("policy") or [])


def policy_types(rec: dict) -> set:
    return {(pe.get("action") or {}).get("type") for pe in rec.get("policy") or []}


def stack_stage(rec: dict) -> str | None:
    """None ausserhalb eines Stapelzugs; sonst 'choose', 'rotation', 'return' oder 'other'."""
    if not (rec.get("state") or {}).get("pending_stack_draw"):
        return None
    t = policy_types(rec)
    if CHOOSE in t and t <= {CHOOSE, PEEK}:
        return "choose"
    if t == {"choose_dome_rotation"}:
        return "rotation"
    if t == {"choose_return_first"}:
        return "return"
    return "other"


def reconstruct_known(pre_state: dict | None, mid_state: dict) -> tuple[list[bool], str]:
    """Herkunft der gezogenen Platten (True = aus dem eigenen Rueckgabeblock), siehe Modulkopf."""
    pending = mid_state["pending_stack_draw"]
    k = len(pending)
    view = mid_state.get("dome_pool_view") or {}
    if int(view.get("unknown_prefix", 0)) > 0:
        # Ziehen nimmt von oben, bekannte Bloecke schrumpfen erst bei leerem Praefix
        # (state.rs `note_dome_pool_draw_from_top`): alle k Ziehungen kamen aus dem Praefix.
        return [False] * k, "prefix"
    drawer = mid_state.get("current_player")
    if (
        pre_state is None
        or pre_state.get("pending_stack_draw")
        or pre_state.get("current_player") != drawer
        or pre_state.get("round") != mid_state.get("round")
        or pre_state.get("phase") != mid_state.get("phase")
        or "dome_pool_view" not in pre_state
        or int(pre_state.get("dome_stack_count", -1)) - int(mid_state.get("dome_stack_count", -2)) != k
    ):
        return [False] * k, "fallback"
    pre_view = pre_state["dome_pool_view"]
    prefix = int(pre_view.get("unknown_prefix", 0))
    blocks = pre_view.get("blocks") or []
    if prefix + sum(int(b.get("len", 0)) for b in blocks) != int(pre_state["dome_stack_count"]):
        return [False] * k, "fallback"
    known = []
    for i in range(k):
        if i < prefix:
            known.append(False)
            continue
        j = i - prefix
        own = False
        for b in blocks:
            n = int(b.get("len", 0))
            if j < n:
                own = bool(b.get("own"))
                break
            j -= n
        known.append(own)
    # Gegenprobe ueber die eigenen Bloecke: bekannte Platten muessen im Eroeffnungs-Record
    # als Design des eigenen Blocks in Stapelreihenfolge stehen.
    pos = 0
    ordered: list = []
    for b in blocks:
        ids = b.get("designs_ordered") if b.get("own") else None
        n = int(b.get("len", 0))
        ordered.extend(ids if ids else [None] * n)
        pos += n
    for i, kn in enumerate(known):
        if kn and ordered[i - prefix] is not None and ordered[i - prefix] != pending[i].get("id"):
            return [False] * k, "fallback"
    return known, "reconstructed"


def build_state_before_stop(state: dict, known: list[bool]) -> dict:
    """Zustand A: wie state_to_json bei Tor an und nicht aufgehoert (stack_faces_hidden)."""
    s = copy.deepcopy(state)
    mask = list(s["dome_pool_mask"])
    for t, kn in zip(s["pending_stack_draw"], known):
        tid = t.get("id")
        if not kn and isinstance(tid, int) and 0 <= tid < len(mask):
            mask[tid] = 1
    s["dome_pool_mask"] = mask
    s["pending_stack_draw_known"] = list(known)
    s["stack_faces_hidden"] = True
    moves = []
    inserted = False
    for m in s["valid_moves"]:
        moves.append(m)
        if m.get("type") == PEEK and not inserted:
            moves.append({"id": STOP_ACTION_ID, "type": STOP})
            inserted = True
    if not inserted:
        moves.insert(0, {"id": STOP_ACTION_ID, "type": STOP})
    s["valid_moves"] = moves
    return s


def build_state_after_stop(state: dict) -> dict:
    """Zustand B: wie state_to_json bei Tor an nach `Action::StopDrawStack`."""
    s = copy.deepcopy(state)
    s["stack_draw_stopped"] = True
    s["valid_moves"] = [m for m in s["valid_moves"] if m.get("type") != PEEK]
    pi = s["current_player"]
    name = s["players"][pi]["name"]
    n = len(s["pending_stack_draw"])
    log = list(s.get("log") or [])
    log.append(f"[R{s['round']}] {name}: hoert auf zu ziehen ({n} Platte(n) aufgedeckt)")  # state.rs log_event
    s["log"] = log[-LOG_WINDOW:]
    return s


def split_choose_record(rec: dict, known: list[bool], counterfactual: bool = False) -> tuple[dict, dict | None]:
    """Record der Wahlstufe -> (A, B). B ist None, wenn die Wahlzuege keine Masse tragen
    oder die Partie an dieser Stelle weitergezogen hat (`counterfactual`)."""
    p_peek = 0.0
    p_choose = 0.0
    peek_action = None
    choose_entries = []
    choose_q = []
    rcq = rec.get("root_child_q")
    for i, pe in enumerate(rec["policy"]):
        t = pe["action"].get("type")
        if t == PEEK:
            p_peek += float(pe["prob"])
            peek_action = pe["action"]
        else:
            p_choose += float(pe["prob"])
            choose_entries.append(pe)
            if rcq is not None:
                choose_q.append(rcq[i])

    # A ohne `root_q`/`root_child_q`: beide stammen aus einer Suche, die die Vorderseiten
    # kannte (Koordinator 2026-11-30). Fehlt `root_q`, setzt corpus_dataset.py die
    # root_q-Maske auf 0 (Zweig `rq = step.get("root_q")`), und trajectory_bootstrap.py
    # nimmt den Record nicht als Anker (`record.get("root_q") is not None`).
    # `bootstrap_value` bleibt: er ist je RUNDE aus den Rundenuebergangs-Bewertungen
    # gesetzt (self_play.rs, `bootstrap_source.get(round)`), nicht aus dieser Suche.
    a = {k: v for k, v in rec.items()
         if k not in ("state", "policy", "valid_actions", "root_child_q", "root_q")}
    a["state"] = build_state_before_stop(rec["state"], known)
    total = p_peek + p_choose
    pol_a = []
    if peek_action is not None:
        pol_a.append({"action": peek_action, "prob": p_peek / total if total > 0 else 0.0})
    pol_a.append({"action": {"type": STOP}, "prob": p_choose / total if total > 0 else 1.0})
    a["policy"] = pol_a
    va = []
    if any(x.get("type") == PEEK for x in rec.get("valid_actions") or []):
        va.append({"type": PEEK})
    va.append({"type": STOP})
    a["valid_actions"] = va
    a["policy_from_revealed_fronts"] = True

    if p_choose <= 0.0 or counterfactual:
        return a, None
    b = {k: v for k, v in rec.items() if k not in ("state", "policy", "valid_actions", "root_child_q")}
    b["state"] = build_state_after_stop(rec["state"])
    b["policy"] = [{"action": pe["action"], "prob": float(pe["prob"]) / p_choose} for pe in choose_entries]
    b["valid_actions"] = [x for x in rec.get("valid_actions") or [] if x.get("type") == CHOOSE]
    if rcq is not None:
        b["root_child_q"] = choose_q
    return a, b


def correct_records(records: list) -> tuple[list, Counter]:
    """Kern: alte Record-Liste -> korrigierte Liste plus Zaehlungen."""
    c = Counter()
    c["records_in"] = len(records)
    out = []
    last_empty_state: dict = {}  # game_id -> Zustand des letzten Records ohne laufenden Stapelzug
    games = set()
    for idx, rec in enumerate(records):
        gid = rec.get("game_id")
        games.add(gid)
        if is_start_record(rec):
            c["start_dropped"] += 1
            continue
        stage = stack_stage(rec)
        if stage is None:
            last_empty_state[gid] = rec.get("state")
            out.append(rec)
            continue
        c["mid_stack"] += 1
        c[f"mid_stack_{stage}_stage" if stage != "other" else "mid_stack_other"] += 1
        if stage != "choose":
            out.append(rec)
            continue
        known, status = reconstruct_known(last_empty_state.get(gid), rec["state"])
        c[f"known_{status}"] += 1
        c["known_plates_true"] += sum(known)
        c["drawn_plates"] += len(known)
        if PEEK not in policy_types(rec):
            c["choose_stage_without_peek"] += 1
        # Wurde in der Partie weitergezogen? Naechster Record derselben Partie mit um eins
        # laengerem Stapelzug -> B waere ein Zustand, den die Partie nicht erreicht hat; sein
        # Wertziel gehoert zu einer anderen Fortsetzung, das Wahlziel stammt aus wenigen
        # Besuchen. Kein B (Koordinator 2026-11-30).
        counterfactual = False
        for nxt in records[idx + 1:idx + 3]:
            if nxt.get("game_id") == gid:
                pend = (nxt.get("state") or {}).get("pending_stack_draw") or []
                counterfactual = len(pend) == len(rec["state"]["pending_stack_draw"]) + 1
                break
        if counterfactual:
            c["choose_stage_peek_played"] += 1
        a, b = split_choose_record(rec, known, counterfactual)
        out.append(a)
        c["split_a"] += 1
        if b is None:
            c["b_dropped_counterfactual" if counterfactual else "b_dropped_no_choose_mass"] += 1
        else:
            out.append(b)
            c["split_b"] += 1
    c["records_out"] = len(out)
    c["games"] = len(games)
    return out, c


def process_file(src: str, dst: str) -> dict:
    t_cpu = time.process_time()
    t0 = time.perf_counter()
    records = load_records(src)
    out, c = correct_records(records)
    dump_records(dst, out)
    c["files"] = 1
    return {
        "src": os.path.basename(src),
        "dst": os.path.basename(dst),
        "counts": dict(c),
        "cpu_s": time.process_time() - t_cpu,
        "wall_s": time.perf_counter() - t0,
    }


def read_window(path: str) -> list[str]:
    with open(path, encoding="utf-8") as f:
        return [ln.strip() for ln in f if ln.strip() and not ln.startswith("#")]


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--window", action="append", default=[], help="Fensterliste (Dateinamen je Zeile)")
    ap.add_argument("--glob", action="append", default=[], help="zusaetzliches Dateimuster")
    ap.add_argument("--workers", type=int, default=max(1, (os.cpu_count() or 2) - 2))
    ap.add_argument("--out", required=True, help="Ergebnis-JSON")
    ap.add_argument("--window-out", help="neue Fensterliste der korrigierten Dateien")
    args = ap.parse_args()

    t_wall = time.perf_counter()
    t_cpu_main = time.process_time()
    names: list[str] = []
    for w in args.window:
        names += read_window(w)
    for g in args.glob:
        names += sorted(os.path.basename(p) for p in glob.glob(g))
    if len(set(names)) != len(names):
        raise SystemExit("doppelte Dateinamen in der Eingabe")
    jobs = []
    for n in names:
        src = os.path.join(args.data_dir, n)
        if not os.path.exists(src):
            raise SystemExit(f"fehlt: {src}")
        jobs.append((src, os.path.join(args.data_dir, output_name(n))))
    print(f"[k12] {len(jobs)} Dateien, {args.workers} Prozesse", flush=True)

    per_class: dict[str, Counter] = {}
    total = Counter()
    cpu_workers = 0.0
    done = 0
    results = {}
    with ProcessPoolExecutor(max_workers=args.workers) as ex:
        futs = {ex.submit(process_file, s, d): s for s, d in jobs}
        for fut in as_completed(futs):
            r = fut.result()
            results[r["src"]] = r
            cpu_workers += r["cpu_s"]
            cls = corpus_class(r["src"])
            per_class.setdefault(cls, Counter()).update(r["counts"])
            total.update(r["counts"])
            done += 1
            if done % 20 == 0 or done == len(jobs):
                el = time.perf_counter() - t_wall
                print(f"[k12] {done}/{len(jobs)} Dateien, {el:.0f} s, Records ein {total['records_in']} "
                      f"aus {total['records_out']}, A {total['split_a']} B {total['split_b']}", flush=True)

    wall = time.perf_counter() - t_wall
    cpu = cpu_workers + (time.process_time() - t_cpu_main)
    artifact = {
        "werkzeug": "tools/correct_corpus_k1_k2.py",
        "prereg": "evaluations/PREREG_entity_search_generations.md par.3, par.6",
        "einheit": "Records (Grundmenge: alle Records der Eingabedateien); games = Partien (game_id)",
        "eingabe": {"window": args.window, "glob": args.glob, "dateien": len(jobs)},
        "gesamt": {k: total.get(k, 0) for k in COUNT_KEYS},
        "je_klasse": {cls: {k: c.get(k, 0) for k in COUNT_KEYS} for cls, c in sorted(per_class.items())},
        "laufzeit": {
            "wanduhr_s": round(wall, 1),
            "cpu_s": round(cpu, 1),
            "threads": args.workers,
            "s_je_partie": round(wall / max(total["games"], 1), 5),
        },
    }
    os.makedirs(os.path.dirname(args.out) or ".", exist_ok=True)
    with open(args.out, "w", encoding="utf-8") as f:
        json.dump(artifact, f, indent=2, ensure_ascii=False)
        f.write("\n")
    if args.window_out:
        with open(args.window_out, "w", encoding="utf-8", newline="\n") as f:
            f.write(f"# Entity-g1-Fenster nach K1/K2-Korpuskorrektur (PREREG_entity_search_generations.md "
                    f"par.6, tools/correct_corpus_k1_k2.py): {len(jobs)} Dateien = "
                    f"{' + '.join(args.window + args.glob)}, je mit Suffix {VERSION_SUFFIX}\n")
            for s, d in jobs:
                f.write(os.path.basename(d) + "\n")
    print(f"[k12] fertig: {wall:.0f} s Wanduhr, {cpu:.0f} s CPU -> {args.out}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
