# -*- coding: utf-8 -*-
"""Abnahme (b) der K1/K2-Korpuskorrektur (tools/correct_corpus_k1_k2.py) auf echten Dateien.

Je Stichprobendatei: korrigieren (im Speicher), dann fuer jeden A/B-Record pruefen:
* der Zustand laedt per Engine (`state_json_to_exact_json` -> `json_to_state`);
* flache Merkmale (`state_features_from_json`) und Planes (`state_planes_from_json`) bauen;
* die Kuppelstapel-Maske im MERKMALSVEKTOR (features.rs DOME_POOL_MASK_OFFSET = 8, 18 Bits)
  hat in A die Bits aller unbekannten gezogenen Platten auf 1, in B alle gezogenen auf 0;
* `valid_moves` von A enthalten `dome_stack_stop`, die von B weder Peek noch Stop;
* A traegt weder `root_q` noch `root_child_q`;
* jede Policy-Aktion hat eine ID (`action_to_id`), Stop ist 414.

Aufruf:
    python -X utf8 -u tools/probes/correct_corpus_k1_k2_check.py --n-files 6
"""
from __future__ import annotations

import argparse
import glob
import json
import os
import pathlib
import random
import sys
import time
from collections import Counter

_ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "tools"))
sys.path.insert(0, str(_ROOT / "engine" / "py"))
import mosaic_rust  # noqa: E402

import correct_corpus_k1_k2 as K  # noqa: E402
from corpus_io import load_records  # noqa: E402
from neural_net import action_to_id  # noqa: E402

MASK_OFFSET = 8  # features.rs DOME_POOL_MASK_OFFSET (3 + 5)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--n-files", type=int, default=6)
    ap.add_argument("--seed", type=int, default=0)
    ap.add_argument("--out", default="evaluations/artifacts/correct_corpus_k1_k2_check.json")
    args = ap.parse_args()
    t0 = time.perf_counter()
    rnd = random.Random(args.seed)
    win = K.read_window("data/window_v35_b09.txt")
    tessa = sorted(os.path.basename(p) for p in glob.glob("data/selfplay_v35-b16-policy-s400_*.pkl"))
    half = max(1, args.n_files // 2)
    files = rnd.sample(win, half) + rnd.sample(tessa, args.n_files - half)
    c = Counter()
    errors = []
    for fi, name in enumerate(files):
        out, _ = K.correct_records(load_records(os.path.join("data", name)))
        for rec in out:
            st = rec["state"]
            if not st.get("pending_stack_draw") or "policy_from_revealed_fronts" not in rec and not st.get("stack_draw_stopped"):
                continue
            kind = "A" if rec.get("policy_from_revealed_fronts") else "B"
            c[kind] += 1
            try:
                js = json.dumps(st)
                mosaic_rust.state_json_to_exact_json(js, 0)
                f = mosaic_rust.state_features_from_json(js)
                mosaic_rust.state_planes_from_json(js)
                mask = f[MASK_OFFSET:MASK_OFFSET + 18]
                known = st.get("pending_stack_draw_known") or [False] * len(st["pending_stack_draw"])
                types = [m["type"] for m in st["valid_moves"]]
                for t, kn in zip(st["pending_stack_draw"], known):
                    want = 0.0 if (kind == "B" or kn) else 1.0
                    if mask[t["id"]] != want:
                        raise AssertionError(f"{kind}: Maske Bit {t['id']} = {mask[t['id']]}, erwartet {want}")
                if kind == "A" and ("root_q" in rec or "root_child_q" in rec):
                    raise AssertionError("A traegt root_q/root_child_q")
                if kind == "A" and K.STOP not in types:
                    raise AssertionError("A ohne dome_stack_stop in valid_moves")
                if kind == "B" and (K.STOP in types or K.PEEK in types):
                    raise AssertionError("B mit Peek/Stop in valid_moves")
                ids = [action_to_id(pe["action"]) for pe in rec["policy"]]
                if kind == "A" and ids[-1] != 414:
                    raise AssertionError(f"A: Stop-ID {ids[-1]}")
                if abs(sum(pe["prob"] for pe in rec["policy"]) - 1.0) > 1e-9:
                    raise AssertionError("Policy nicht normiert")
                c[f"{kind}_ok"] += 1
                c[f"{kind}_known_true"] += sum(known) if kind == "A" else 0
            except Exception as e:  # noqa: BLE001
                c[f"{kind}_error"] += 1
                if len(errors) < 10:
                    errors.append(f"{name}: {e}")
        print(f"[check] {fi + 1}/{len(files)} {name}: {dict(c)}", flush=True)
    wall = time.perf_counter() - t0
    res = {"dateien": files, "zaehlung": dict(c), "fehler": errors,
           "einheit": "A/B-Records der Stichprobendateien",
           "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time(), 1),
                        "threads": 1, "s_je_partie": None}}
    with open(args.out, "w", encoding="utf-8") as fh:
        json.dump(res, fh, indent=2, ensure_ascii=False)
        fh.write("\n")
    print(json.dumps(res["zaehlung"]), errors[:3], flush=True)
    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
