# -*- coding: utf-8 -*-
"""Vollstaendigkeit und Dubletten eines Self-Play-Korpus, Partie fuer Partie.

Anlass: g4-Erzeugung Seed 2, bei der ein Standby Partien abgeschnitten hat und drei Dateien ersetzt wurden
(PREREG_entity_g4_experiment_plan.md par.11d Nr. 9). Je Datei: Zahl der Partien, unvollstaendige (`completed` im letzten
Record nicht wahr), Runden mit Records und Inhalts-Dubletten (gleiche Zustaende trotz anderer `game_id`), damit eine
nachgespielte Partie nicht zweimal im Korpus steht. Gleiche `game_seed` allein ist kein Fehler: Hauptpartie und Ausflug
teilen ihn.

Aufruf: python -X utf8 -u tools/probes/corpus_completeness_check.py --pattern "data/selfplay_g3-b31s2-policy_*.pkl" \
            [--detail _20261221_1920_g590 ...] --out evaluations/artifacts/<name>.json
"""
from __future__ import annotations

import argparse
import collections
import glob
import hashlib
import json
import os
import sys
import time
from concurrent.futures import ProcessPoolExecutor

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path[:0] = [ROOT, os.path.join(ROOT, "engine", "py")]


def scan_games(records: list[dict]) -> list[dict]:
    games: "collections.OrderedDict[str, list]" = collections.OrderedDict()
    for r in records:
        games.setdefault(r["game_id"], []).append(r)
    out = []
    for gid, rows in games.items():
        # Kennung des Inhalts ohne game_id: Partie-Seed, Laenge, Endstand, erster und letzter Zustand (die Records dazwischen
        # folgen bei gleichem Seed; jeder Zustand kostete das Mehrfache der Lesezeit)
        ends = json.dumps([rows[0]["state"], rows[-1]["state"], rows[-1].get("scores"), rows[-1].get("game_seed"), len(rows)],
                          sort_keys=True, default=str)
        out.append({"game_id": gid, "records": len(rows), "completed": bool(rows[-1].get("completed", False)),
                    "last_round": rows[-1]["state"].get("round") if isinstance(rows[-1]["state"], dict) else None,
                    "digest": hashlib.sha256(ends.encode()).hexdigest()})
    return out


def scan_file(path: str) -> tuple[str, list[dict]]:
    import corpus_io
    return os.path.basename(path), scan_games(corpus_io.load_records(path))


def summarize(per_file: dict[str, list[dict]]) -> dict:
    games = [(f, g) for f, gs in per_file.items() for g in gs]
    by_digest, by_id = collections.defaultdict(list), collections.defaultdict(set)
    for f, g in games:
        by_digest[g["digest"]].append((f, g["game_id"]))
        by_id[g["game_id"]].add(f)
    return {"dateien": len(per_file), "partien": len(games), "records": sum(g["records"] for _, g in games),
            "dateien_nicht_10_partien": {f: len(gs) for f, gs in per_file.items() if len(gs) != 10},
            "unvollstaendig": [(f, g["game_id"], g["records"], g["last_round"]) for f, g in games if not g["completed"]],
            "letzte_runde": dict(collections.Counter(str(g["last_round"]) for _, g in games)),
            "inhalts_dubletten": [v for v in by_digest.values() if len(v) > 1],
            "game_id_in_mehreren_dateien": [k for k, v in by_id.items() if len(v) > 1]}


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--pattern", required=True)
    ap.add_argument("--detail", nargs="*", default=[], help="Namensteile, deren Partien einzeln ins Artefakt kommen")
    ap.add_argument("--workers", type=int, default=8)
    ap.add_argument("--out", required=True)
    a = ap.parse_args(argv)
    files = sorted(glob.glob(a.pattern))
    if not files:
        raise SystemExit(f"FEHLER: keine Datei zu {a.pattern}")
    t0, per_file = time.time(), {}
    with ProcessPoolExecutor(a.workers) as ex:
        for i, (name, games) in enumerate(ex.map(scan_file, files, chunksize=4), 1):
            per_file[name] = games
            if i % 100 == 0 or i == len(files):
                print(f"  {i}/{len(files)} Dateien, {time.time() - t0:.0f} s", flush=True)
    res = summarize(per_file)
    res["muster"] = a.pattern
    res["detail"] = {f: [{k: g[k] for k in ("game_id", "records", "completed", "last_round")} for g in gs]
                     for f, gs in per_file.items() if any(d in f for d in a.detail)}
    res["laufzeit"] = {"wanduhr_s": round(time.time() - t0, 1), "cpu_s": None, "threads": a.workers,
                       "s_je_partie": round((time.time() - t0) / max(res["partien"], 1), 4)}
    with open(a.out, "w", encoding="utf-8") as fh:
        json.dump(res, fh, ensure_ascii=False, indent=1)
    print(json.dumps({k: (v if not isinstance(v, (list, dict)) or len(v) < 12 else f"{len(v)} Eintraege")
                      for k, v in res.items() if k != "detail"}, ensure_ascii=False, indent=1), flush=True)
    return 1 if res["unvollstaendig"] or res["inhalts_dubletten"] else 0


if __name__ == "__main__":
    sys.exit(main())
