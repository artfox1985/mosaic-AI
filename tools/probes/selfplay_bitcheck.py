# -*- coding: utf-8 -*-
"""Bitgleich-Vergleich zweier Self-Play-Laeufe derselben Klasse (gleiche Seeds), etwa vor und nach einem Wheel-Wechsel.

Vergleicht Record fuer Record in Erzeugungsreihenfolge (Dateien nach g-Suffix, Records in Dateireihenfolge). Felder, die
vom Laufzeitpunkt abhaengen (`game_id`, enthaelt den Zeitstempel des Laufs), werden ausgenommen; jedes andere Feld muss
gleich sein. Grundmenge: alle Records beider Laeufe; Einheit Records.

Aufruf:
  python -X utf8 -u tools/probes/selfplay_bitcheck.py --a-dir data/probe_g4_chunk --a-prefix g3-b31s1-policy-probe \\
      --b-dir data/probe_g4_bitcheck --b-prefix g3-b31s1-policy-bitcheck --out evaluations/artifacts/x.json
"""
from __future__ import annotations

import argparse
import glob
import json
import os
import re
import sys
import time
from pathlib import Path

_ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(_ROOT), str(_ROOT / "tools"), str(_ROOT / "tools" / "probes")]
from g2_probe_chunk_check import load_records  # noqa: E402
from runtime_block import laufzeit_block  # noqa: E402

IGNORE = {"game_id"}
# Unterfelder mit dem Zeitstempel des Laufs (wie game_id): der Ausflug verweist auf die game_id seiner Hauptpartie.
IGNORE_SUB = {"excursion_branch": {"main_game_id"}}


def _strip(rec: dict, key: str):
    v = rec.get(key)
    if key in IGNORE_SUB and isinstance(v, dict):
        return {k: w for k, w in v.items() if k not in IGNORE_SUB[key]}
    return v
G_RX = re.compile(r"_g+(\d+)\.pkl$")


def run_records(d: str, prefix: str) -> list[dict]:
    files = glob.glob(os.path.join(d, f"selfplay_{prefix}_*.pkl"))
    files.sort(key=lambda f: int(G_RX.search(f).group(1)))
    out = []
    for f in files:
        out.extend(load_records(f))
    return out


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    for s in ("a", "b"):
        ap.add_argument(f"--{s}-dir", required=True)
        ap.add_argument(f"--{s}-prefix", required=True)
    ap.add_argument("--out", required=True)
    a = ap.parse_args(argv)
    t0, c0 = time.monotonic(), time.process_time()
    ra, rb = run_records(a.a_dir, a.a_prefix), run_records(a.b_dir, a.b_prefix)
    first_diff, n_diff, fields = None, 0, {}
    for i, (x, y) in enumerate(zip(ra, rb)):
        keys = (set(x) | set(y)) - IGNORE
        bad = sorted(k for k in keys if _strip(x, k) != _strip(y, k))
        if bad:
            n_diff += 1
            for k in bad:
                fields[k] = fields.get(k, 0) + 1
            if first_diff is None:
                first_diff = {"index": i, "felder": bad}
    res = {"tool": "tools/probes/selfplay_bitcheck.py", "a": vars(a) | {"records": len(ra)}, "records_a": len(ra),
           "records_b": len(rb), "records_ungleich": n_diff, "felder_ungleich": fields, "erste_abweichung": first_diff,
           "gleich": len(ra) == len(rb) and n_diff == 0, "ausgenommen": sorted(IGNORE) + [f"{k}.{u}" for k, v in IGNORE_SUB.items() for u in sorted(v)],
           "grundmenge": "alle Records beider Laeufe in Erzeugungsreihenfolge", "einheit": "Records",
           "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=1, n_units=len(ra) + len(rb), unit="record")}
    Path(a.out).write_text(json.dumps(res, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"{a.a_prefix} gegen {a.b_prefix}: Records {len(ra)} / {len(rb)}, ungleich {n_diff}, "
          f"GLEICH={res['gleich']}, Felder {fields}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
