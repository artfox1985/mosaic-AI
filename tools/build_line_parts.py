# -*- coding: utf-8 -*-
"""tools/build_line_parts.py -- Ziele der Linien-Teile je Zeile des Trainings-Monolithen.

Spezifikation: PREREG_entity_line_parts_value_head.md par.3 (g4-b19).

Schreibt `<out>` (.npy, int8 [Zeilen, 24]) und daneben `<out ohne Endung>.json`. Je Zeile: die
Legepunkte, die jede der 24 Linien (eigene Spalten, eigene Reihen, Gegner-Spalten, Gegner-Reihen) vom
Zustand des Records bis zum Partieende noch einbringt (`tools/probes/line_points_probe.py`
`future_line_points`). Die Begleitdatei traegt Mittel und Varianz je Teil ueber die Wertzeilen (bekannter
Ausgang, Wertgewicht > 0); die Varianz normiert den Teil-Verlust (`engine/py/line_parts.py`).

Zeile zu Record wie `tools/build_row_masks.py`: `checkpoint_val_eval.file_row_ranges`, die Runde jedes
Records gegen die Cache-Zeile geprueft. Jede Partie wird gegen den gebuchten Punktestand abgenommen
(`line_completion_probe.game_point_sources`); eine Abweichung bricht ab. Der Cache wird nur gelesen.

Aufruf:
    python -u tools/build_line_parts.py --cache data/.cache_g4_52k.h5 \\
        --file-list data/window_entity_g4_52k_train.txt \\
        --recipe models/entity_g4_train.recipe.json --class b01 \\
        --out data/line_parts_g4_52k/line_parts.npy --workers 4
"""
from __future__ import annotations

import argparse
import json
import multiprocessing as mp
import os
import sys
import time
from collections import OrderedDict
from datetime import datetime
from pathlib import Path

import numpy as np

_ROOT = Path(__file__).resolve().parents[1]
for _p in (_ROOT, _ROOT / "engine" / "py", _ROOT / "tools", _ROOT / "tools" / "probes"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

PREREG = "PREREG_entity_line_parts_value_head.md par.3"
N_PARTS = 24


def file_targets(records: list) -> tuple[np.ndarray, int]:
    """Ziele [Records, 24] einer Datei und die Zahl der Legeschritte, die nicht zum gebuchten
    Punktestand passen (Abnahme: 0)."""
    from line_completion_probe import game_point_sources
    from line_points_probe import future_line_points

    games = OrderedDict()
    for i, rec in enumerate(records):
        games.setdefault(rec["game_id"], []).append(i)
    out = np.zeros((len(records), N_PARTS), dtype=np.int16)
    mismatch = 0
    for ids in games.values():
        recs = [records[i] for i in ids]
        out[np.array(ids)] = future_line_points(recs)
        mismatch += sum(s["mismatch"] for s in game_point_sources(recs))
    return out, mismatch


def target_stats(targets: np.ndarray, value_row: np.ndarray) -> dict:
    """Mittel und Varianz je Teil ueber die Wertzeilen."""
    sel = targets[value_row].astype(np.float64)
    return {"variance_rows": int(value_row.sum()), "target_mean": sel.mean(axis=0).tolist(),
            "target_variance": sel.var(axis=0).tolist()}


def _scan_file(job):
    name, path, n_rows = job
    from corpus_io import load_records

    records = load_records(path)
    if len(records) != n_rows:
        raise SystemExit(f"ABBRUCH: {name}: {len(records)} Records, Cache-Bereich {n_rows}")
    rounds = np.asarray([r["state"].get("round", 0) for r in records], dtype=np.int64)
    targets, mismatch = file_targets(records)
    return name, rounds, targets, mismatch


def build(cache_path, file_list_path, data_dir, out_path, *, workers, value_target_variant) -> dict:
    from build_cache_incremental import _load_file_list
    from build_row_masks import _CacheView, check_rounds
    from checkpoint_val_eval import file_row_ranges
    from line_parts import file_sha256, sidecar_path

    t0 = time.monotonic()
    names = _load_file_list(file_list_path)
    paths = [os.path.join(data_dir, n) for n in names]
    missing = [n for n, p in zip(names, paths) if not os.path.exists(p)]
    if missing:
        raise SystemExit(f"ABBRUCH: {len(missing)} Dateien fehlen in {data_dir}, z.B. {missing[:3]}")
    ds = _CacheView(cache_path)
    if ds.files_n is not None and int(ds.files_n) != len(names):
        raise SystemExit(f"ABBRUCH: Cache aus {int(ds.files_n)} Dateien, Liste hat {len(names)}")
    print(f"   Cache {cache_path}: {len(ds):,} Zeilen; Liste {len(names)} Dateien", flush=True)
    ranges, align = file_row_ranges(paths, ds, {"value_target_variant": value_target_variant, "encoder": "2d"},
                                    data_dir)
    rounds = ds.rounds.numpy().reshape(-1).astype(np.int64)
    value_row = ds.wdl_outcome.numpy().reshape(-1) >= 0
    if ds.value_weights is not None:
        value_row &= ds.value_weights.numpy().reshape(-1) > 0

    targets = np.zeros((len(ds), N_PARTS), dtype=np.int16)
    jobs = [(b, p, z - a) for (b, a, z), p in zip(ranges, paths)]
    pool = mp.Pool(min(workers, len(jobs))) if workers > 1 else None
    try:
        results = pool.imap(_scan_file, jobs) if pool is not None else map(_scan_file, jobs)
        for i, ((name, a, z), (rname, rec_rounds, file_t, mismatch)) in enumerate(zip(ranges, results), 1):
            if rname != name:
                raise SystemExit(f"ABBRUCH: Reihenfolge der Worker-Ergebnisse: {rname} statt {name}")
            check_rounds(name, rec_rounds, rounds[a:z])
            if mismatch:
                raise SystemExit(f"ABBRUCH: {name}: {mismatch} Legeschritte passen nicht zum Punktestand")
            targets[a:z] = file_t
            if i % 100 == 0 or i == len(ranges):
                print(f"   {i}/{len(ranges)} Dateien gelesen ({time.monotonic() - t0:.0f} s)", flush=True)
    finally:
        if pool is not None:
            pool.terminate()
            pool.join()
    if targets.min() < 0 or targets.max() > 127:
        raise SystemExit(f"ABBRUCH: Zielbereich {targets.min()}..{targets.max()} passt nicht in int8")
    out = Path(out_path)
    out.parent.mkdir(parents=True, exist_ok=True)
    np.save(out, targets.astype(np.int8))
    stats = target_stats(targets, value_row)
    if min(stats["target_variance"]) <= 0:
        raise SystemExit("ABBRUCH: ein Teil hat Varianz 0 ueber die Wertzeilen")
    art = {"tool": "tools/build_line_parts.py", "prereg": PREREG,
           "created": datetime.now().isoformat(timespec="seconds"),
           "grundmenge": "Zeilen des Trainings-Monolithen (Records der Dateien der Liste); Mittel und Varianz "
                         "ueber die Wertzeilen (wdl_outcome >= 0 und Wertgewicht > 0)",
           "einheit": "Legepunkte je Linie vom Zustand bis zum Partieende; Reihenfolge eigene Spalten 6, "
                      "eigene Reihen 6, Gegner-Spalten 6, Gegner-Reihen 6",
           "file": out.name, "sha256": file_sha256(out), "cache": Path(cache_path).name,
           "cache_key": ds.cache_key, "file_list": Path(file_list_path).name,
           "file_list_sha256": file_sha256(file_list_path), "n_files": len(names), "n_rows": len(ds),
           "mismatch_steps": 0, "alignment": align, **stats}
    Path(sidecar_path(out)).write_text(json.dumps(art, indent=1, ensure_ascii=False), encoding="utf-8")
    return art


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--cache", required=True, help="Trainings-Monolith (.h5)")
    ap.add_argument("--file-list", required=True, help="Dateiliste des Monolithen (Fenster ohne Val)")
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--recipe", default="models/entity_g4_train.recipe.json")
    ap.add_argument("--class", dest="recipe_class", default="b01")
    ap.add_argument("--out", required=True, help="Zieldatei (.npy); die Begleitdatei liegt daneben")
    ap.add_argument("--workers", type=int, default=4)
    args = ap.parse_args(argv)

    from build_row_masks import apply_cache_environment, apply_recipe_environment
    from line_parts import sidecar_path
    from runtime_block import laufzeit_block  # konvention-ok: Artefakt-Feldname aus CLAUDE.md

    t0, c0 = time.monotonic(), time.process_time()
    cache, file_list, recipe, out = (os.path.abspath(p) for p in (args.cache, args.file_list, args.recipe, args.out))
    os.chdir(_ROOT)
    print(f"== build_line_parts ({PREREG}) Start {datetime.now():%Y-%m-%d %H:%M:%S}", flush=True)
    recipe_args, _env = apply_recipe_environment(recipe, args.recipe_class)
    apply_cache_environment(cache)
    art = build(cache, file_list, args.data_dir, out, workers=args.workers,
                value_target_variant=recipe_args["value_target_variant"])
    art["laufzeit"] = laufzeit_block(t0, cpu_start=c0, threads=args.workers, n_units=art["n_files"], unit="datei")
    art["laufzeit"]["cpu_s_hinweis"] = "nur Elternprozess, Worker sind eigene Prozesse"
    Path(sidecar_path(out)).write_text(json.dumps(art, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"== fertig: {out}, {art['n_rows']:,} Zeilen, {time.monotonic() - t0:.1f} s", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
