"""Sonde: wie weit liegen die zwei Vorratszaehlungen der Erreichbarkeit auseinander?

Audit-Befund F1 (`PREREG_entity_net_tiling.md` par.4i-h-11): die Netz-Eingaben
`cell_reachable_mask`/`col_f_max` (serialize.rs, features.rs Flach-Merkmal und
Ebenen-Kanal 76) rechnen mit `provocation::remaining_colors`, das Steine in
Fabriken und Mondfeld als verbraucht zaehlt. Fuer die Frage "ist die Zelle noch
vollendbar" nennt `provocation.rs` diese Zahl selbst die falsche; der
Spaltenbauer nutzt `still_reachable_colors` (frueher column_build.rs:643), ebenso
`plate_completability_json` (lib.rs).

Gemessen wird ohne neue Engine-Bindung, nur ueber zwei vorhandene Wege:
  A = `cell_reachable_mask` aus `state_json_to_exact_json` (remaining_colors),
  B = `plate_completability_json` (still_reachable_colors, dieselbe Zellfunktion
      `cell_is_completable`).
Verglichen werden Reihen, Spalten und Diagonalen (je "alle Zellen vollendbar"),
weil B keine Zellmaske liefert. Grundmenge: Drafting-Zustaende der Datei-Liste,
je Zustand beide Spieler; Einheit: Spieler-Zustaende.
"""
from __future__ import annotations

import argparse
import json
import os
import pathlib
import sys
import time
from collections import Counter, defaultdict

_ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "tools"))
sys.path.insert(0, str(_ROOT / "engine" / "py"))
import mosaic_rust  # noqa: E402

from corpus_io import load_records  # noqa: E402


def read_file_list(path: str) -> list[str]:
    with open(path, encoding="utf-8") as f:
        return [ln.strip() for ln in f if ln.strip() and not ln.startswith("#")]


def geometry_from_mask(mask: int) -> tuple[list[bool], list[bool], list[bool]]:
    bit = lambda r, c: bool((mask >> (r * 6 + c)) & 1)  # noqa: E731
    cols = [all(bit(r, c) for r in range(6)) for c in range(6)]
    rows = [all(bit(r, c) for c in range(6)) for r in range(6)]
    diags = [all(bit(i, i) for i in range(6)), all(bit(i, 5 - i) for i in range(6))]
    return cols, rows, diags


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--file-list", default="data/window_entity_g3_val.txt")
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--max-files", type=int, default=0, help="0 = alle Dateien der Liste")
    ap.add_argument("--runtime-note", default="")
    ap.add_argument("--out", default="evaluations/artifacts/reachability_count_gap.json")
    args = ap.parse_args()

    t0, c0 = time.perf_counter(), time.process_time()
    files = read_file_list(args.file_list)
    if args.max_files > 0:
        files = files[: args.max_files]

    per_round: dict[int, Counter] = defaultdict(Counter)
    kind_total = Counter()
    examples: list[dict] = []
    for fi, name in enumerate(files):
        for rec in load_records(os.path.join(args.data_dir, name)):
            state = rec["state"]
            if state.get("phase") != "drafting":
                continue
            rnd = int(state["round"])
            raw = json.dumps(state)
            exact = json.loads(mosaic_rust.state_json_to_exact_json(raw, 0))
            for pi, p in enumerate(exact["players"]):
                c = per_round[rnd]
                c["player_states"] += 1
                cols_a, rows_a, diag_a = geometry_from_mask(int(p["cell_reachable_mask"]))
                b = json.loads(mosaic_rust.plate_completability_json(raw, pi))
                diff = {
                    "columns": sum(x != y for x, y in zip(cols_a, b["columns"])),
                    "rows": sum(x != y for x, y in zip(rows_a, b["rows"])),
                    "diagonals": sum(x != y for x, y in zip(diag_a, b["diagonals"])),
                }
                # Richtung: A sagt "unvollendbar", B sagt "vollendbar" (erwartet,
                # weil A Fabrik-/Mondsteine abzieht). Die Gegenrichtung waere ein
                # zweiter Befund.
                c["col_a_false_b_true"] += sum((not x) and y for x, y in zip(cols_a, b["columns"]))
                c["col_a_true_b_false"] += sum(x and (not y) for x, y in zip(cols_a, b["columns"]))
                c["row_a_false_b_true"] += sum((not x) and y for x, y in zip(rows_a, b["rows"]))
                c["row_a_true_b_false"] += sum(x and (not y) for x, y in zip(rows_a, b["rows"]))
                c["cols_b_true"] += sum(b["columns"])
                c["cols_a_true"] += sum(cols_a)
                if any(diff.values()):
                    c["player_states_differing"] += 1
                for k, v in diff.items():
                    if v:
                        c[f"{k}_differing_states"] += 1
                        kind_total[k] += v
                if any(diff.values()) and len(examples) < 5:
                    examples.append({"file": name, "round": rnd, "player": pi, "diff": diff,
                                     "columns_a": cols_a, "columns_b": b["columns"]})
        print(f"[{fi + 1}/{len(files)}] {name}: Spieler-Zustaende bisher "
              f"{sum(c['player_states'] for c in per_round.values())}", flush=True)

    wall = time.perf_counter() - t0
    total = Counter()
    for c in per_round.values():
        total.update(c)
    out = {
        "probe": "reachability_count_gap",
        "question": "Weichen remaining_colors (Netz-Eingabe) und still_reachable_colors "
                    "(Spaltenbauer) in der Vollendbarkeit von Spalten/Reihen/Diagonalen ab?",
        "base_set": f"Drafting-Zustaende aus {args.file_list} ({len(files)} Dateien), beide Spieler",
        "unit": "Spieler-Zustaende; *_a_*_b_* zaehlen Linien (Spalten bzw. Reihen)",
        "total": dict(total),
        "per_round": {str(k): dict(v) for k, v in sorted(per_round.items())},
        "lines_differing_by_kind": dict(kind_total),
        "examples": examples,
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - c0, 1),
                     "threads": 1, "s_je_datei": round(wall / max(len(files), 1), 2),
                     "note": args.runtime_note},
    }
    pathlib.Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    with open(args.out, "w", encoding="utf-8") as f:
        json.dump(out, f, indent=1, ensure_ascii=False)
    print(json.dumps({"total": dict(total), "wanduhr_s": round(wall, 1)}, ensure_ascii=False), flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
