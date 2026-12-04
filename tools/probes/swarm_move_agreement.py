# -*- coding: utf-8 -*-
"""Zugvergleich Schwarm-Suche gegen Erzeuger-Suche auf denselben Stellungen.

Frage (evaluations/PREREG_entity_g2_generation_sims.md par.4c, Lesart des Nutzers, und
par.7d Punkt 2): waehlt Tessa @100 auf ihren eigenen Self-Play-Stellungen
dieselben Zuege wie Tessa @400?

Eingabe: zwei Self-Play-Laeufe mit GLEICHEN Seeds aus
models/entity_g2_tessa_move_agreement.recipe.json:

- Lauf A (``--student-version``): Schueler allein (@100).
- Lauf B (``--teacher-version``): derselbe Schueler, zusaetzlich der Lehrer
  (@400) ueber den DAgger-Pfad. Die Records von B tragen Lehrer-``policy``,
  -``root_q``, -``root_child_q`` und ``label_source: "teacher"``
  (engine/src/self_play.rs apply_teacher_label).

Benoetigte Record-Felder, die das Wheel am 2026-12-02 NOCH NICHT schreibt
(Bauvorschlag hinter dem Knopf MOSAIC_RECORD_PLAYED_ACTION):

- ``played_action``: die tatsaechlich angewandte Aktion des Schuelers (nach
  Stichentscheid, Rueckgabe-Streuung und Weg C), als env-dict des
  Vor-Zustands, auf jedem Drafting-Record.
- ``teacher_action``: die Aktion, die die Lehrer-Suche nach derselben Regel
  (tau-argmax, Stichentscheid Modus 2) gespielt haette, env-dict, nur auf
  Records mit ``label_source: "teacher"``.

Warum nicht aus vorhandenen Feldern: ``policy`` ist das completed-Q-Ziel der
Gumbel-Suche, nicht die Besuchsverteilung; gespielt wird im tau-Zweig mit
Modus 2 das Kind mit dem hoechsten Q unter den Halving-Ueberlebenden
(self_play.rs survivor_best_q_index), und die Ueberlebenden (Besuche >=
``halving_min_visits``) stehen nicht im Record. ``root_child_q`` traegt fuer
unbesuchte Kandidaten ``v_mix`` (net_mcts.rs completed_q_per_candidate);
argmax(policy) und argmax(root_child_q) sind deshalb beide NICHT der
gespielte Zug.

Ablauf:

1. Identitaet der Zugverlaeufe: je Partie (Schluessel ``_c<chunk>_g<idx>`` der
   game_id) muessen die Zustandsfolgen der Drafting-Records und, falls
   vorhanden, ``played_action`` in A und B gleich sein. Sonst Abbruch (Exit 2).
2. Je Drafting-Entscheid von B mit mehr als einer legalen Aktion, Lehrer-Label,
   ohne Rueckgabe-Streuung und ohne Such-Rueckfall:
   (a) ``agree``: played_action == teacher_action;
   (b) ``top3_policy`` / ``top3_q``: Rang des Schuelerzugs in der Lehrer-Policy
       bzw. in den Lehrer-``root_child_q`` <= 3 (Rang = 1 + Zahl der strikt
       groesseren Eintraege; Gleichstand zaehlt zugunsten des Zugs);
   (c) ``loss_vs_teacher`` = Q(teacher_action) - Q(played), ``loss_vs_max`` =
       max Q - Q(played), beide aus den Lehrer-``root_child_q`` (Skala [0,1],
       Suchwert aus Sicht des Ziehenden; self_play.rs Test
       root_child_q_present_for_real_decisions_absent_for_shortcuts_and_tiling).
   Nebenbei ``agree_policy_argmax``: played == argmax Lehrer-Policy (Vergleich
   mit dem frueheren Proxy).
3. Zellen: alle, je Runde 1-5, je Knotenart (``search_sims.node_kind`` des
   Schuelers), je Runde x Knotenart. Je Zelle n und Mittel mit 95-%-KI aus dem
   Datei-Bootstrap (Block = Datei von B, 1000 Ziehungen, Seed 20261201).

Grundmenge: Drafting-Entscheide (Records) von Lauf B wie in 2. Einheit:
Anteil der Entscheide (a, b) bzw. Siegwahrscheinlichkeits-Punkte je Entscheid
(c, Suchwert-Skala [0,1]).

Aufruf:
  python -X utf8 -u tools/probes/swarm_move_agreement.py --data-dir data/probe_tessa_agreement \
      --student-version v35-b16-agree-s100 --teacher-version v35-b16-agree-s100-t400 \
      --out evaluations/artifacts/tessa_move_agreement_s100_vs_s400.json

Exit-Codes: 0 gruen, 2 Zugverlaeufe verschieden, 3 Pflichtfelder fehlen, 4 keine
Dateien bzw. keine Entscheide.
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

import numpy as np

_ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
sys.path.insert(0, _ROOT)
sys.path.insert(0, os.path.join(_ROOT, "tools"))

from corpus_io import load_records  # noqa: E402
from runtime_block import laufzeit_block  # noqa: E402  # konvention-ok: Artefakt-Feldname aus CLAUDE.md

BOOTSTRAP_DRAWS = 1000
BOOTSTRAP_SEED = 20261201
ROUNDS = (1, 2, 3, 4, 5)
GAME_KEY_RE = re.compile(r"_c(\d+)_g(\d+)$")
METRICS = ("agree", "top3_policy", "top3_q", "loss_vs_teacher", "loss_vs_max", "agree_policy_argmax")
SHARE_METRICS = ("agree", "top3_policy", "top3_q", "agree_policy_argmax")

EXIT_DIVERGED = 2
EXIT_MISSING_FIELDS = 3
EXIT_EMPTY = 4


class AgreementError(Exception):
    """Abbruch mit Exit-Code."""

    def __init__(self, code: int, message: str):
        super().__init__(message)
        self.code = code


# ── Einlesen ──────────────────────────────────────────────────────────────────

def run_files(data_dir: str, version: str) -> list[str]:
    """Korpusdateien EINES Laufs. Das Muster endet mit ``_`` nach der Version,
    damit ``v35-b16-agree-s100`` nicht die Dateien von ``...-s100-t400`` trifft."""
    return sorted(glob.glob(os.path.join(data_dir, f"selfplay_{version}_*.pkl")))


def game_key(game_id: str) -> str:
    """Laufunabhaengiger Partie-Schluessel ``c<chunk>_g<idx>`` aus der game_id
    (``<version>_<zeitstempel>_c<chunk>_g<idx>``)."""
    m = GAME_KEY_RE.search(game_id or "")
    if not m:
        raise AgreementError(EXIT_EMPTY, f"game_id ohne _c<chunk>_g<idx>: {game_id!r}")
    return f"c{int(m.group(1))}_g{int(m.group(2))}"


def group_games(files_records: list[tuple[str, list[dict]]]) -> dict[str, dict]:
    """Partie-Schluessel -> {"file": Datei, "records": Records in Dateireihenfolge}."""
    games: dict[str, dict] = {}
    for path, records in files_records:
        for rec in records:
            key = game_key(rec.get("game_id"))
            entry = games.setdefault(key, {"file": os.path.basename(path), "records": []})
            if entry["file"] != os.path.basename(path):
                raise AgreementError(EXIT_EMPTY, f"Partie {key} liegt in zwei Dateien")
            entry["records"].append(rec)
    return games


def is_drafting(rec: dict) -> bool:
    return isinstance(rec.get("state"), dict) and rec["state"].get("phase") == "drafting"


def drafting_trajectory(records: list[dict]) -> list[tuple[str, str | None]]:
    """Zustand (kanonisches JSON) und ``played_action`` je Drafting-Record."""
    out = []
    for rec in records:
        if not is_drafting(rec):
            continue
        pa = rec.get("played_action")
        out.append((json.dumps(rec["state"], sort_keys=True, ensure_ascii=False),
                    None if pa is None else json.dumps(pa, sort_keys=True, ensure_ascii=False)))
    return out


def check_identical(games_a: dict, games_b: dict) -> dict:
    """Prueft, dass A und B dieselben Partien mit denselben Zugverlaeufen haben."""
    only_a = sorted(set(games_a) - set(games_b))
    only_b = sorted(set(games_b) - set(games_a))
    if only_a or only_b:
        raise AgreementError(EXIT_DIVERGED, f"Partiemengen verschieden: nur A {only_a[:5]}, nur B {only_b[:5]} "
                                            f"({len(only_a)} / {len(only_b)})")
    diverged = []
    compared_actions = 0
    for key in sorted(games_a):
        ta = drafting_trajectory(games_a[key]["records"])
        tb = drafting_trajectory(games_b[key]["records"])
        if len(ta) != len(tb):
            diverged.append((key, f"Laenge {len(ta)} gegen {len(tb)}"))
            continue
        for i, ((sa, pa), (sb, pb)) in enumerate(zip(ta, tb)):
            if sa != sb:
                diverged.append((key, f"Zustand an Drafting-Record {i}"))
                break
            if pa is not None and pb is not None:
                compared_actions += 1
                if pa != pb:
                    diverged.append((key, f"played_action an Drafting-Record {i}"))
                    break
    if diverged:
        lines = "; ".join(f"{k}: {why}" for k, why in diverged[:5])
        raise AgreementError(EXIT_DIVERGED, f"Zugverlaeufe verschieden in {len(diverged)} von {len(games_a)} "
                                            f"Partien (erste: {lines}). Lehrer veraendert den Verlauf oder "
                                            "der Lauf war nicht deterministisch; keine Auswertung.")
    return {"games": len(games_a), "identical": True, "played_actions_compared": compared_actions}


# ── Kennzahlen je Entscheid ───────────────────────────────────────────────────

def _canon(action) -> str:
    return json.dumps(action, sort_keys=True, ensure_ascii=False)


def rank_of(values: list[float], idx: int) -> int:
    """1 + Zahl der Eintraege, die strikt groesser sind als ``values[idx]``."""
    v = values[idx]
    return 1 + sum(1 for x in values if x > v)


def decision_metrics(rec: dict) -> dict:
    """Kennzahlen eines geeigneten Lehrer-Records (siehe Modul-Docstring)."""
    policy = rec["policy"]
    q = [float(x) for x in rec["root_child_q"]]
    keys = [_canon(e["action"]) for e in policy]
    probs = [float(e["prob"]) for e in policy]
    try:
        i_played = keys.index(_canon(rec["played_action"]))
        i_teacher = keys.index(_canon(rec["teacher_action"]))
    except ValueError as e:
        raise AgreementError(EXIT_MISSING_FIELDS,
                             f"played_action/teacher_action nicht in der Lehrer-Policy (game_id "
                             f"{rec.get('game_id')}): {e}") from e
    i_pol_max = max(range(len(probs)), key=lambda i: (probs[i], -i))
    return {
        "agree": float(i_played == i_teacher),
        "top3_policy": float(rank_of(probs, i_played) <= 3),
        "top3_q": float(rank_of(q, i_played) <= 3),
        "loss_vs_teacher": q[i_teacher] - q[i_played],
        "loss_vs_max": max(q) - q[i_played],
        "agree_policy_argmax": float(i_played == i_pol_max),
    }


def classify(rec: dict) -> str:
    """Grund, aus dem ein Drafting-Record (nicht) in die Grundmenge geht."""
    if "start_by_search" in rec:
        # Startsetzung (eigene Suche, kein Drafting-Entscheid der Zugwahl)
        return "start_placement"
    if len(rec.get("valid_actions") or []) < 2:
        return "single_action"
    if rec.get("label_source") != "teacher":
        return "no_teacher_label"
    if rec.get("return_order_randomized"):
        return "return_order_randomized"
    if rec.get("fallback_random_action"):
        return "fallback_random_action"
    rcq = rec.get("root_child_q")
    if rcq is None or len(rcq) != len(rec.get("policy") or []) or len(rcq) < 2:
        return "no_root_child_q"
    if rec.get("played_action") is None or rec.get("teacher_action") is None:
        return "missing_fields"
    return "ok"


def node_kind(rec: dict) -> str:
    ss = rec.get("search_sims")
    return ss.get("node_kind", "unknown") if isinstance(ss, dict) else "unknown"


# ── Aggregation mit Datei-Bootstrap ───────────────────────────────────────────

def cells_of(rnd: int, kind: str) -> list[str]:
    return ["all", f"r{rnd}", f"kind:{kind}", f"r{rnd}:{kind}"]


def aggregate(decisions: list[dict], files: list[str]) -> dict:
    """``decisions``: dicts mit file, round, kind und den METRICS."""
    file_index = {f: i for i, f in enumerate(files)}
    n_files = len(files)
    sums: dict[str, np.ndarray] = defaultdict(lambda: np.zeros((len(METRICS), n_files)))
    counts: dict[str, np.ndarray] = defaultdict(lambda: np.zeros(n_files))
    for d in decisions:
        fi = file_index[d["file"]]
        vals = np.array([d[m] for m in METRICS])
        for cell in cells_of(d["round"], d["kind"]):
            sums[cell][:, fi] += vals
            counts[cell][fi] += 1
    rng = np.random.default_rng(BOOTSTRAP_SEED)
    draws = rng.integers(0, n_files, size=(BOOTSTRAP_DRAWS, n_files))
    out = {}
    for cell in sorted(counts, key=_cell_sort_key):
        c = counts[cell]
        s = sums[cell]
        n = int(c.sum())
        boot_n = c[draws].sum(axis=1)
        entry = {"n": n, "files_with_data": int((c > 0).sum())}
        for mi, m in enumerate(METRICS):
            mean = float(s[mi].sum() / n) if n else None
            boot_s = s[mi][draws].sum(axis=1)
            ok = boot_n > 0
            boot = boot_s[ok] / boot_n[ok]
            ci = [float(np.percentile(boot, 2.5)), float(np.percentile(boot, 97.5))] if boot.size else None
            entry[m] = {"mean": mean, "ci95": ci}
        out[cell] = entry
    return out


def _cell_sort_key(cell: str):
    order = {"all": 0}
    if cell in order:
        return (0, cell)
    if re.fullmatch(r"r\d", cell):
        return (1, cell)
    if cell.startswith("kind:"):
        return (2, cell)
    return (3, cell)


# ── Hauptablauf ───────────────────────────────────────────────────────────────

def evaluate(student_files: list[tuple[str, list[dict]]],
             teacher_files: list[tuple[str, list[dict]]]) -> dict:
    """Rechnet Identitaetspruefung und Kennzahlen aus geladenen Laeufen."""
    if not student_files or not teacher_files:
        raise AgreementError(EXIT_EMPTY, f"keine Dateien: A {len(student_files)}, B {len(teacher_files)}")
    games_a = group_games(student_files)
    games_b = group_games(teacher_files)
    identity = check_identical(games_a, games_b)

    reasons: dict[str, int] = defaultdict(int)
    decisions = []
    budgets: dict[str, dict[str, int]] = defaultdict(lambda: defaultdict(int))
    for key in sorted(games_b):
        g = games_b[key]
        for rec in g["records"]:
            if not is_drafting(rec):
                continue
            why = classify(rec)
            reasons[why] += 1
            if why == "missing_fields":
                raise AgreementError(
                    EXIT_MISSING_FIELDS,
                    "Record ohne played_action/teacher_action: das Wheel schreibt die Felder nicht "
                    "(Bauvorschlag MOSAIC_RECORD_PLAYED_ACTION, siehe Modul-Docstring).")
            if why != "ok":
                continue
            rnd = int(rec["state"]["round"])
            kind = node_kind(rec)
            ss = rec.get("search_sims")
            if isinstance(ss, dict):
                budgets[f"r{rnd}"][str(ss.get("budget"))] += 1
            d = decision_metrics(rec)
            d.update({"file": g["file"], "round": rnd, "kind": kind})
            decisions.append(d)
    if not decisions:
        raise AgreementError(EXIT_EMPTY, f"keine auswertbaren Entscheide (Gruende {dict(reasons)})")
    files = sorted({g["file"] for g in games_b.values()})
    return {
        "identity_check": identity,
        "n": len(decisions),
        "n_games": len(games_b),
        "n_files": len(files),
        "grundmenge": ("Drafting-Entscheide (Records) des Laufs mit Lehrer: mehr als eine legale Aktion, "
                       "label_source teacher, ohne return_order_randomized, ohne fallback_random_action, "
                       "root_child_q positionsgleich zur policy"),
        "einheit": ("agree/top3_*/agree_policy_argmax: Anteil der Entscheide; loss_*: Suchwert-Punkte "
                    "(root_child_q, Skala [0,1] aus Sicht des Ziehenden) je Entscheid"),
        "definitions": {
            "agree": "played_action == teacher_action",
            "top3_policy": "Rang des Schuelerzugs in der Lehrer-policy <= 3 (Rang = 1 + strikt groessere)",
            "top3_q": "Rang des Schuelerzugs in den Lehrer-root_child_q <= 3",
            "loss_vs_teacher": "root_child_q[teacher_action] - root_child_q[played_action] (Lehrer)",
            "loss_vs_max": "max root_child_q - root_child_q[played_action] (Lehrer; unbesuchte Kandidaten "
                           "tragen v_mix)",
            "agree_policy_argmax": "played_action == argmax Lehrer-policy (Proxy, nicht die Lehrer-Zugwahl)",
            "ci95": f"Datei-Bootstrap, Block = Datei des Lehrer-Laufs, {BOOTSTRAP_DRAWS} Ziehungen, "
                    f"Seed {BOOTSTRAP_SEED}, Perzentile 2,5/97,5",
            "node_kind": "search_sims.node_kind des Schuelers",
        },
        "record_classes": dict(sorted(reasons.items())),
        "student_budget_by_round": {r: dict(v) for r, v in sorted(budgets.items())},
        "cells": aggregate(decisions, files),
    }


def load_run(data_dir: str, version: str) -> list[tuple[str, list[dict]]]:
    files = run_files(data_dir, version)
    out = []
    for i, path in enumerate(files, 1):
        out.append((path, load_records(path)))
        print(f"  [{version}] {i}/{len(files)} {os.path.basename(path)}", flush=True)
    return out


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--data-dir", required=True)
    ap.add_argument("--student-version", required=True, help="Lauf A ohne Lehrer")
    ap.add_argument("--teacher-version", required=True, help="Lauf B mit Lehrer")
    ap.add_argument("--out", required=True, help="Ergebnis-JSON")
    args = ap.parse_args(argv)
    t0, c0 = time.monotonic(), time.process_time()
    try:
        result = evaluate(load_run(args.data_dir, args.student_version),
                          load_run(args.data_dir, args.teacher_version))
    except AgreementError as e:
        print(f"ABBRUCH: {e}", flush=True)
        return e.code
    result = {
        "tool": "tools/probes/swarm_move_agreement.py",
        "data_dir": args.data_dir.replace("\\", "/"),
        "student_version": args.student_version,
        "teacher_version": args.teacher_version,
        **result,
        "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=1, n_units=result["n"], unit="entscheid"),
    }
    os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
    with open(args.out, "w", encoding="utf-8", newline="\n") as f:
        json.dump(result, f, ensure_ascii=False, indent=2)
    allc = result["cells"]["all"]
    print(f"n={result['n']} Entscheide, {result['n_games']} Partien, {result['n_files']} Dateien | "
          f"agree {allc['agree']['mean']:.4f} {allc['agree']['ci95']} | "
          f"top3_policy {allc['top3_policy']['mean']:.4f} | "
          f"loss_vs_teacher {allc['loss_vs_teacher']['mean']:.5f} {allc['loss_vs_teacher']['ci95']}",
          flush=True)
    print(f"-> {args.out}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
