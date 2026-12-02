# -*- coding: utf-8 -*-
"""Pruefung des Probe-Chunks vor der g2-Erzeugung (PREREG_entity_search_generations.md par.6c Nr. 5,
PREREG_entity_g2_window.md par.7 "Pruefung vor dem Start: je Feld einen Record des Probelaufs oeffnen").

Liest die Probe-Dateien je Klasse und zaehlt, ob die vor g2 gebauten Record-Felder dort stehen, wo sie
stehen muessen:
* Such-Records (Drafting mit Suche): `root_q`, `root_win_p`, `root_child_q`, `search_sims`, `played_action`;
  dazu der Anteil, bei dem `root_win_p` von `root_q` abweicht (bei einem Margin-Netz mit Blattwert E[u] ist
  `root_win_p` P(Sieg), `root_q` 0,5 + E[u]; gleich auf allen Zeilen hiesse: Umstellung wirkt nicht).
* Tiling-Records: `tiling_choice` mit Waehler (s0/solver).
* Zustand: `pending_stage`, `hidden_bonus_chip_kinds`, je Spieler `spent_bonus_chips`.
* Klassen-Merkmale: Wuerfel-Klasse `dome_dice_side`; Wert-Schwarm `policy_target_valid` False auf den
  Billigzuegen; Suchform `search_sims` (Budget je Runde und Knotenart).
* Kosten je Partie aus den Lauf-Manifesten.

Grundmenge: alle Records der Probe-Dateien je Klasse; Einheit Anzahl bzw. Anteil der Records.

Aufruf:
  python -X utf8 -u tools/probes/g2_probe_chunk_check.py --data-dir data/probe_g2_chunk \\
      --out evaluations/artifacts/g2_probe_chunk_check.json
"""
from __future__ import annotations

import argparse
import glob
import json
import os
import re
import sys
import time
from collections import Counter, defaultdict
from pathlib import Path

_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "tools"))

from corpus_io import load_records  # noqa: E402

SEARCH_FIELDS = ("root_q", "root_win_p", "root_child_q", "search_sims", "played_action")
STATE_FIELDS = ("pending_stage", "hidden_bonus_chip_kinds")
FILE_RE = re.compile(r"selfplay_(.+?)_\d{8}_\d{4}_g\d+\.pkl$")


def class_of(path: str) -> str:
    m = FILE_RE.search(os.path.basename(path))
    return m.group(1) if m else "unknown"


def check_records(records: list[dict]) -> dict:
    c = Counter()
    budgets = Counter()
    for r in records:
        c["records"] += 1
        st = r.get("state") or {}
        phase = st.get("phase")
        for f in STATE_FIELDS:
            if f in st:
                c[f"state.{f}"] += 1
        players = st.get("players") or []
        if players and all("spent_bonus_chips" in p for p in players):
            c["state.players.spent_bonus_chips"] += 1
        if "dome_dice_side" in r:
            c["dome_dice_side"] += 1
        if r.get("policy_target_valid") is False:
            c["policy_target_valid_false"] += 1
        if "tiling_choice" in r:
            c["tiling_choice"] += 1
            c[f"tiling_chooser_{(r['tiling_choice'] or {}).get('chooser')}"] += 1
        if phase == "tiling":
            c["phase_tiling"] += 1
        if "search_sims" in r:
            c["search_records"] += 1
            for f in SEARCH_FIELDS:
                if f in r:
                    c[f"search.{f}"] += 1
            if r.get("root_q") is not None and r.get("root_win_p") is not None:
                c["search.root_pair"] += 1
                if abs(float(r["root_q"]) - float(r["root_win_p"])) > 1e-9:
                    c["search.root_win_p_differs"] += 1
            ss = r["search_sims"] or {}
            budgets[(st.get("round"), ss.get("node_kind"), ss.get("budget"))] += 1
    return {"counts": dict(c),
            "search_budget_by_round_kind": {f"R{k[0]}|{k[1]}|{k[2]}": v for k, v in sorted(
                budgets.items(), key=lambda t: (t[0][0] or 0, str(t[0][1]), t[0][2] or 0))}}


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--data-dir", required=True)
    ap.add_argument("--out", required=True)
    a = ap.parse_args(argv)
    t0, c0 = time.monotonic(), time.process_time()
    files = sorted(glob.glob(os.path.join(a.data_dir, "selfplay_*.pkl")))
    if not files:
        raise SystemExit(f"ABBRUCH: keine Dateien in {a.data_dir}")
    per_class = defaultdict(list)
    for f in files:
        per_class[class_of(f)].append(f)
    out_classes = {}
    for cls, fl in sorted(per_class.items()):
        recs = []
        for f in fl:
            recs.extend(load_records(f))
        res = check_records(recs)
        res["files"] = len(fl)
        games = {r.get("game_id") for r in recs}
        res["games"] = len(games)
        out_classes[cls] = res
        cnt = res["counts"]
        sr = cnt.get("search_records", 0)
        print(f"== {cls}: {len(fl)} Dateien, {len(games)} Partien, {cnt.get('records', 0)} Records, "
              f"Such-Records {sr}", flush=True)
        for f in SEARCH_FIELDS:
            print(f"   search.{f}: {cnt.get('search.' + f, 0)} / {sr}", flush=True)
        print(f"   root_win_p != root_q: {cnt.get('search.root_win_p_differs', 0)} / {cnt.get('search.root_pair', 0)}; "
              f"tiling_choice {cnt.get('tiling_choice', 0)} (s0 {cnt.get('tiling_chooser_s0', 0)}, solver "
              f"{cnt.get('tiling_chooser_solver', 0)}) bei {cnt.get('phase_tiling', 0)} Tiling-Records; "
              f"pending_stage {cnt.get('state.pending_stage', 0)}, hidden_bonus_chip_kinds "
              f"{cnt.get('state.hidden_bonus_chip_kinds', 0)}, spent_bonus_chips "
              f"{cnt.get('state.players.spent_bonus_chips', 0)}; dome_dice_side {cnt.get('dome_dice_side', 0)}; "
              f"policy_target_valid False {cnt.get('policy_target_valid_false', 0)}", flush=True)
    manifests = {}
    for m in sorted(glob.glob(os.path.join(a.data_dir, "manifest_*.json"))):
        d = json.loads(Path(m).read_text(encoding="utf-8"))
        l = d.get("laufzeit") or {}
        manifests[os.path.basename(m)] = {"wanduhr_s": l.get("wanduhr_s"), "s_je_partie": l.get("s_je_partie"),
                                          "threads": l.get("threads"), "chunk": (d.get("cli_args") or {}).get("chunk")}
        print(f"   Manifest {os.path.basename(m)}: {manifests[os.path.basename(m)]}", flush=True)
    from runtime_block import laufzeit_block
    res = {"tool": "tools/probes/g2_probe_chunk_check.py",
           "prereg": "PREREG_entity_search_generations.md par.6c Nr. 5; PREREG_entity_g2_window.md par.7",
           "data_dir": a.data_dir, "classes": out_classes, "manifests": manifests,
           "grundmenge": "alle Records der Probe-Dateien je Klasse",
           "einheit": "Anzahl Records; Kosten aus den Lauf-Manifesten (s je Partie)",
           "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=1, n_games=None)}
    Path(a.out).parent.mkdir(parents=True, exist_ok=True)
    Path(a.out).write_text(json.dumps(res, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"-> {a.out}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
