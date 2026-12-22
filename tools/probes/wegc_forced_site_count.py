# -*- coding: utf-8 -*-
"""tools/probes/wegc_forced_site_count.py -- erzwungene Weg-C-Stellen im ganzen Korpus zaehlen.

`PREREG_search_prior_divergence_map.md` par.3 Nr. 3 und Leseregel par.6 Nr. 3, vorgezogen auf
ALLE Dateien der Weg-C-Klassen (par.7b). Braucht kein Netz und keinen Cache: gezaehlt wird aus
den Records allein. Stellen und Index-Abnahme kommen aus
`search_prior_divergence_map.annotate_games` (jede Abweichung ist ein Abbruch).

GRUNDMENGE: Weg-C-Stellen (`deviation.source == "wegc"`, `rel == 0`) der Hauptpartien.
EINHEIT: Anteil der Stellen. "Genau eine Alternative": `len(valid_actions) == 2` am Record
der Stelle (Kandidatenzahl `min(6, legal - 1)`, ohne Wuerfel-Zusammenfassung, par.5). CI:
Datei-Bootstrap wie in der Kartierung.

Nur lesend, nur CPU. Aufruf:
    python -u tools/probes/wegc_forced_site_count.py --class-prefix selfplay_g3-b31s1- \\
        --classes policy dice-v2-r1 --out evaluations/artifacts/g4_wegc_forced_sites_s1.json
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import time
from collections import Counter, defaultdict
from datetime import datetime
from pathlib import Path

import numpy as np

_ROOT = Path(__file__).resolve().parent.parent.parent
for _p in (_ROOT, _ROOT / "engine" / "py", _ROOT / "tools", _ROOT / "tools" / "probes"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

import search_prior_divergence_map as sdm  # noqa: E402

PREREG = "PREREG_search_prior_divergence_map.md"


def site_rows(records: list) -> tuple[list, dict]:
    """Je Weg-C-Stelle: (round, index, n_valid, played_type, pool_types)."""
    ann, counts = sdm.annotate_games(records)
    rows = []
    for r, a in zip(records, ann):
        if not (a and a["wegc_site"]):
            continue
        va = r.get("valid_actions") or []
        pa = r.get("played_action") if isinstance(r.get("played_action"), dict) else {}
        rows.append((a["round"], a["index"], len(va), pa.get("type"),
                     tuple(sorted({(x or {}).get("type") or "?" for x in va}))))
    return rows, counts


def summarize(rows: list, fidx: list, nf: int, draws: np.ndarray) -> dict:
    if not rows:
        return {"n_sites": 0}
    nv = np.asarray([r[2] for r in rows], np.int64)
    rnd = np.asarray([r[0] for r in rows], np.int64)
    fi = np.asarray(fidx, np.int64)
    forced = (nv == 2).astype(np.float64)
    out = {"n_sites": len(rows),
           "only_one_alternative": sdm._boot_mean(forced, fi, nf, draws),
           "no_alternative": int((nv <= 1).sum()),
           "legal_lt3": sdm._boot_mean((nv < 3).astype(np.float64), fi, nf, draws),
           "candidates": {}, "by_round": {}, "forced_played_type": {}, "forced_pool_types": {}}
    cand = np.asarray([sdm.deviation_candidates(int(v)) for v in nv])
    for lo, hi, name in sdm.CAND_BINS:
        out["candidates"][name] = sdm._boot_mean(((cand >= lo) & (cand <= hi)).astype(np.float64),
                                                 fi, nf, draws)
    for R in sorted(set(rnd.tolist())):
        m = rnd == R
        out["by_round"][f"R{R}"] = {"n_sites": int(m.sum()),
                                     "only_one_alternative": float(forced[m].mean())}
    out["forced_played_type"] = dict(Counter(r[3] for r in rows if r[2] == 2).most_common())
    out["forced_pool_types"] = {"+".join(k): v for k, v in
                                Counter(r[4] for r in rows if r[2] == 2).most_common()}
    out["all_played_type"] = dict(Counter(r[3] for r in rows).most_common())
    return out


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--class-prefix", required=True)
    ap.add_argument("--classes", nargs="+", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--bootstrap-draws", type=int, default=sdm.BOOTSTRAP_DRAWS_DEFAULT)
    ap.add_argument("--bootstrap-seed", type=int, default=sdm.BOOTSTRAP_SEED_DEFAULT)
    args = ap.parse_args(argv)
    os.chdir(_ROOT)
    from corpus_io import load_records
    from runtime_block import laufzeit_block  # konvention-ok: Artefakt-Feldname aus CLAUDE.md

    t_wall0, t_cpu0 = time.monotonic(), time.process_time()
    print(f"== wegc_forced_site_count ({PREREG}) Start {datetime.now():%Y-%m-%d %H:%M:%S}", flush=True)
    data = Path(args.data_dir)
    results, n_files_total = {}, 0
    for k in args.classes:
        pre = f"{args.class_prefix}{k}_"
        files = sorted(p for p in data.iterdir() if p.name.startswith(pre) and p.suffix == ".pkl")
        rows, fidx, counts = [], [], defaultdict(int)
        for i, p in enumerate(files):
            rr, cc = site_rows(load_records(str(p)))
            if cc.get("wegc_site_index_mismatch"):
                raise SystemExit(f"ABBRUCH: Index-Rekonstruktion bricht in {p.name}: {cc}")
            for kk, vv in cc.items():
                counts[kk] += vv
            rows += rr
            fidx += [i] * len(rr)
            if (i + 1) % 50 == 0 or i + 1 == len(files):
                print(f"   {k}: {i + 1}/{len(files)} Dateien, {len(rows)} Stellen, "
                      f"{time.monotonic() - t_wall0:.0f} s", flush=True)
        nf = len(files)
        n_files_total += nf
        draws = np.random.default_rng(args.bootstrap_seed).integers(0, max(nf, 1),
                                                                     size=(args.bootstrap_draws, max(nf, 1)))
        results[k] = {"n_files": nf, "annotation": dict(counts), **summarize(rows, fidx, nf, draws)}
        s = results[k]
        if s.get("n_sites"):
            print(f"   {k}: n={s['n_sites']}, genau eine Alternative "
                  f"{s['only_one_alternative']['mean']:.3f} {s['only_one_alternative']['ci95']}", flush=True)
    wall = time.monotonic() - t_wall0
    art = {"tool": "tools/probes/wegc_forced_site_count.py", "prereg": PREREG,
           "created": datetime.now().isoformat(timespec="seconds"), "args": vars(args),
           "grundmenge": "Weg-C-Stellen (deviation.source wegc, rel 0) der Hauptpartien, alle Dateien je Klasse",
           "einheit": "Anteil der Stellen; CI Datei-Bootstrap",
           "results": results,
           "laufzeit": laufzeit_block(t_wall0, cpu_start=t_cpu0, threads=1,
                                      n_units=n_files_total, unit="datei")}
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_text(json.dumps(art, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"== fertig: {args.out}, {wall:.1f} s", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
