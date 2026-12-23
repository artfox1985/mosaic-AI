# -*- coding: utf-8 -*-
"""tools/probes/deviation_dose_count.py -- wie viel Material liegt HINTER einer Abweichung?

`PREREG_foreign_position_baseline.md` par.3 Nr. 0. Zaehlt aus den Records allein (kein Netz,
kein Cache), welcher Anteil der Entscheide einer Klasse nach einer Abweichung entsteht:
- Weg C: Records mit `deviation.source == "wegc"` und `rel == 1` (nach der Stelle); die Stelle
  selbst (`rel == 0`) wird getrennt gezaehlt.
- Ausflug: Records einer Ausflugspartie (Feld `excursion_branch` vorhanden); sie beginnen an der
  Abzweigstelle, liegen also ganz hinter der Abweichung. Records mit `deviation.source ==
  "excursion"` und `rel == 0` sind die Abweichstelle selbst.

GRUNDMENGE: alle Records der Klasse, getrennt nach Phase (drafting / sonstige).
EINHEIT: Records (je ein Entscheid); Anteil je Klasse mit Datei-Bootstrap-CI.

Nur lesend, nur CPU, ein Thread. Aufruf:
    python -u tools/probes/deviation_dose_count.py --class-prefix selfplay_g3-b31s1- \\
        --classes policy excursion dice-v2-r1 --out evaluations/artifacts/g4_deviation_dose_s1.json
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import time
from collections import defaultdict
from datetime import datetime
from pathlib import Path

import numpy as np

_ROOT = Path(__file__).resolve().parent.parent.parent
for _p in (_ROOT, _ROOT / "engine" / "py", _ROOT / "tools", _ROOT / "tools" / "probes"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

import search_prior_divergence_map as sdm  # noqa: E402

PREREG = "PREREG_foreign_position_baseline.md"
CATEGORIES = ("plain", "wegc_site", "after_wegc", "excursion_site", "excursion_game")


def record_category(rec: dict) -> str:
    """Ordnet einen Record genau einer Kategorie zu (Ausflugspartie geht vor)."""
    dev = rec.get("deviation") if isinstance(rec.get("deviation"), dict) else None
    if rec.get("excursion_branch") is not None:
        if dev and dev.get("source") == "excursion" and dev.get("rel") == 0:
            return "excursion_site"
        return "excursion_game"
    if dev and dev.get("source") == "wegc":
        if dev.get("rel") == 0:
            return "wegc_site"
        if dev.get("rel") == 1:
            return "after_wegc"
    return "plain"


def file_counts(records: list) -> dict:
    """Zaehler je (phase_group, category) plus Partien mit/ohne Abweichung."""
    c = defaultdict(int)
    games_dev = defaultdict(bool)
    for r in records:
        # Phase steht in `state.phase`, nicht am Record; Startsetzungen zaehlen nicht als
        # Drafting-Entscheid (gleiche Regel wie die Kartierung).
        ph = "drafting" if sdm.is_drafting_record(r) else "other"
        cat = record_category(r)
        c[(ph, cat)] += 1
        gid = r.get("game_id")
        if cat != "plain":
            games_dev[gid] = True
        else:
            games_dev.setdefault(gid, False)
    c[("games", "with_deviation")] = sum(1 for v in games_dev.values() if v)
    c[("games", "total")] = len(games_dev)
    return c


def boot_share(num: np.ndarray, den: np.ndarray, draws: np.ndarray) -> dict:
    """Verhaeltnis-Schaetzer sum(num)/sum(den) mit Datei-Bootstrap."""
    tot = float(den.sum())
    if tot <= 0:
        return {"mean": None, "ci95": None}
    est = float(num.sum()) / tot
    bs = num[draws].sum(axis=1) / np.maximum(den[draws].sum(axis=1), 1)
    return {"mean": est, "ci95": [float(np.percentile(bs, 2.5)), float(np.percentile(bs, 97.5))]}


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--class-prefix", required=True)
    ap.add_argument("--classes", nargs="+", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--bootstrap-draws", type=int, default=1000)
    ap.add_argument("--bootstrap-seed", type=int, default=20261223)
    args = ap.parse_args(argv)
    os.chdir(_ROOT)
    from corpus_io import load_records
    from runtime_block import laufzeit_block  # konvention-ok: Artefakt-Feldname aus CLAUDE.md

    t_wall0, t_cpu0 = time.monotonic(), time.process_time()
    print(f"== deviation_dose_count ({PREREG}) Start {datetime.now():%Y-%m-%d %H:%M:%S}", flush=True)
    data = Path(args.data_dir)
    results, n_files_total = {}, 0
    for k in args.classes:
        pre = f"{args.class_prefix}{k}_"
        files = sorted(p for p in data.iterdir() if p.name.startswith(pre) and p.suffix == ".pkl")
        per_file = []
        for i, p in enumerate(files):
            per_file.append(file_counts(load_records(str(p))))
            if (i + 1) % 100 == 0 or i + 1 == len(files):
                print(f"   {k}: {i + 1}/{len(files)} Dateien, {time.monotonic() - t_wall0:.0f} s", flush=True)
        nf = len(files)
        n_files_total += nf
        if nf == 0:
            results[k] = {"n_files": 0}
            continue
        draws = np.random.default_rng(args.bootstrap_seed).integers(0, nf, size=(args.bootstrap_draws, nf))
        res = {"n_files": nf, "games_total": int(sum(f[("games", "total")] for f in per_file)),
               "games_with_deviation": int(sum(f[("games", "with_deviation")] for f in per_file))}
        for ph in ("drafting", "other"):
            mat = np.asarray([[f[(ph, c)] for c in CATEGORIES] for f in per_file], np.float64)
            den = mat.sum(axis=1)
            res[ph] = {"n_records": int(den.sum()),
                       "counts": {c: int(mat[:, j].sum()) for j, c in enumerate(CATEGORIES)},
                       "share": {c: boot_share(mat[:, j], den, draws) for j, c in enumerate(CATEGORIES)}}
            behind = mat[:, CATEGORIES.index("after_wegc")] + mat[:, CATEGORIES.index("excursion_game")]
            res[ph]["share_behind_deviation"] = boot_share(behind, den, draws)
        results[k] = res
        sb = res["drafting"]["share_behind_deviation"]
        print(f"   {k}: drafting n={res['drafting']['n_records']}, hinter Abweichung "
              f"{sb['mean']} {sb['ci95']}", flush=True)
        if not res["drafting"]["n_records"]:
            raise SystemExit(f"ABBRUCH: keine Drafting-Records in Klasse {k}, Filter pruefen")
    art = {"tool": "tools/probes/deviation_dose_count.py", "prereg": PREREG,
           "created": datetime.now().isoformat(timespec="seconds"), "args": vars(args),
           "grundmenge": "alle Records je Klasse, getrennt nach Phase drafting / sonstige",
           "einheit": "Records (Entscheide); Anteil mit Datei-Bootstrap-CI",
           "results": results,
           "laufzeit": laufzeit_block(t_wall0, cpu_start=t_cpu0, threads=1,
                                      n_units=n_files_total, unit="datei")}
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_text(json.dumps(art, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"== fertig: {args.out}, {time.monotonic() - t_wall0:.1f} s", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
