# -*- coding: utf-8 -*-
"""Zaehlung des Zwischenstufen-Blocks auf einem Korpus (PREREG_entity_input_sight_gaps.md par.7a/par.7b).

Frage: traegt der Korpus, auf dem die g4-Netze lernen, den Block `pending_stage` (902 Werte,
`engine/src/pending_stage.rs`) dort, wo eine Zwischenstufe offen ist, und stimmt das Record-Feld
`pending_stage` mit dem gebauten Block ueberein?

Baut den Block je Record ueber den Wheel-Export `mosaic_rust.pending_stage_values_from_json` (derselbe
Weg wie der Python-Encoder, `engine/py/pending_stage_features.py`) und zaehlt je Dateiklasse:
* Records gesamt und Drafting-Records;
* Records je Stufen-Flag (Rotation Auslage / Rotation Stapel / Rueckgabe-Kopf / Mondreihenfolge /
  Stapelwahl nach Aufhoeren) und Records mit bekannten gezogenen Platten vor dem Aufhoeren;
* Records mit Record-Feld `pending_stage`, und die Abweichungen "Feld da, aber keines der Flags 1-4"
  bzw. "Flag 1-4, aber kein Feld" (beide muessen 0 sein).

Grundmenge: alle Records der gelesenen Dateien; Einheit Anzahl Records. Kein Netz, keine Suche.

Aufruf:
  python -X utf8 -u tools/probes/pending_stage_window_count.py --glob "data/probe_g4_chunk/selfplay_*.pkl" \\
      --out evaluations/artifacts/pending_stage_window_count_<name>.json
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

# Spiegel der Layout-Konstanten aus `engine/src/pending_stage.rs` (dort per `const _` festgenagelt).
PENDING_STAGE_VALUES = 902
FLAGS = {
    "rotation_display": 1,
    "rotation_stack": 2,
    "return_first": 3,
    "moon_order": 4,
    "stack_choice_after_stop": 151,
}
RECORD_FIELD_FLAGS = ("rotation_display", "rotation_stack", "return_first", "moon_order")
KNOWN_DRAWN_RANGE = (516, 880)
FILE_RE = re.compile(r"selfplay_(.+?)_\d{8}_\d{4}_g\d+\.pkl$")


def class_of(path: str) -> str:
    m = FILE_RE.search(os.path.basename(path))
    return m.group(1) if m else "unknown"


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--glob", required=True, help="Dateimuster der Korpusdateien, relativ zum Projektordner")
    ap.add_argument("--out", required=True)
    ap.add_argument("--load-label", default="exklusiv", help="Lastlage des Laufs (wandert ins Artefakt)")
    ap.add_argument("--classes", default="", help="nur diese Dateiklassen (Komma-Liste der Erzeuger-Praefixe)")
    ap.add_argument("--max-files-per-class", type=int, default=0,
                    help="je Klasse nur die ersten N Dateien (sortiert); 0 = alle. Stichprobe, steht im Artefakt")
    args = ap.parse_args()

    import mosaic_rust
    if not hasattr(mosaic_rust, "pending_stage_values_from_json"):
        raise SystemExit("ABBRUCH: das installierte Wheel kennt pending_stage_values_from_json nicht")

    files = sorted(glob.glob(str(_ROOT / args.glob)))
    wanted = {c for c in args.classes.split(",") if c}
    if wanted:
        files = [f for f in files if class_of(f) in wanted]
        missing = wanted - {class_of(f) for f in files}
        if missing:
            raise SystemExit(f"ABBRUCH: keine Dateien fuer die Klassen {sorted(missing)}")
    if args.max_files_per_class > 0:
        taken: Counter = Counter()
        kept = []
        for f in files:
            if taken[class_of(f)] < args.max_files_per_class:
                taken[class_of(f)] += 1
                kept.append(f)
        files = kept
    if not files:
        raise SystemExit(f"ABBRUCH: keine Dateien fuer {args.glob}")
    t0, c0 = time.time(), time.process_time()
    per_class: dict[str, Counter] = defaultdict(Counter)
    for fi, path in enumerate(files):
        c = per_class[class_of(path)]
        c["files"] += 1
        for r in load_records(path):
            st = r.get("state") or {}
            c["records"] += 1
            if st.get("phase") == "drafting":
                c["drafting_records"] += 1
            has_field = st.get("pending_stage") is not None
            if has_field:
                c["field_pending_stage"] += 1
            v = mosaic_rust.pending_stage_values_from_json(json.dumps(st))
            if len(v) != PENDING_STAGE_VALUES:
                raise SystemExit(f"ABBRUCH: {len(v)} Werte statt {PENDING_STAGE_VALUES} in {path}")
            any_stage = False
            for name, idx in FLAGS.items():
                if v[idx] == 1.0:
                    c[f"flag_{name}"] += 1
                    any_stage = any_stage or name in RECORD_FIELD_FLAGS
            if any(x != 0.0 for x in v[KNOWN_DRAWN_RANGE[0]:KNOWN_DRAWN_RANGE[1]]):
                c["known_drawn_before_stop"] += 1
            if any(x != 0.0 for x in v):
                c["block_nonzero"] += 1
            if has_field and not any_stage:
                c["field_without_flag"] += 1
            if any_stage and not has_field:
                c["flag_without_field"] += 1
        print(f"[{fi + 1}/{len(files)}] {os.path.basename(path)} ({time.time() - t0:.0f} s)", flush=True)

    total = Counter()
    for c in per_class.values():
        total.update(c)
    result = {
        "probe": "pending_stage_window_count",
        "glob": args.glob,
        "classes": sorted(wanted),
        "max_files_per_class": args.max_files_per_class,
        "unit": "Anzahl Records",
        "population": "alle Records der gelesenen Dateien",
        "total": dict(total),
        "per_class": {k: dict(v) for k, v in sorted(per_class.items())},
        "laufzeit": {
            "wanduhr_s": round(time.time() - t0, 1),
            "cpu_s": round(time.process_time() - c0, 1),
            "threads": 1,
            "s_je_partie": None,
            "lastlage": args.load_label,
        },
    }
    out = _ROOT / args.out
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, indent=2, ensure_ascii=False), encoding="utf-8")
    print(json.dumps(result["total"], ensure_ascii=False), flush=True)
    bad = total["field_without_flag"] + total["flag_without_field"]
    print(f"Abweichungen Feld gegen Flag: {bad}", flush=True)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
