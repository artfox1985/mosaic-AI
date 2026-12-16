# -*- coding: utf-8 -*-
"""Pruefschritt "Lehrer-Ziel kommt als Policy-Ziel an" (DAgger Runde 1, evaluations/PREREG_entity_net_tiling.md par.4i-h-4).

Zwei Teile je Seed N, gelesen wird nur (nichts wird gebaut oder veraendert):

  (1) Records: je DAgger-Datei (`data/selfplay_g3-b20sN-dagger-r1_*.pkl`, Liste data/window_dagger_r1_sN_train.txt)
      alle Records ueber `corpus_io.load_records`. Ein DRAFTING-POLICY-Record ist einer, an dem der Cache-Bau
      (`engine/py/corpus_build.py`, pol_w-Regel um Zeile 629) ein Policy-Gewicht > 0 vergibt: Phase "drafting" ohne
      Start-Aktion (oder `start_by_search` ohne `policy_target_valid` false), nicht `return_order_randomized`,
      nicht `fallback_random_action`, nicht `policy_from_revealed_fronts`, nicht-leere `policy`. Gezaehlt wird,
      wie viele davon `label_source` "teacher" tragen (der Rest "student"/fehlend).
  (2) Cache: der gemergte Cache `data/.cache_g3_dagger_r1_sN_nosolver.h5`; die Zeilen der DAgger-Dateien werden ueber
      die Zeilenzahlen der Datei-Bloecke (`.filecache_<Schluessel>.h5`, sortierte Dateireihenfolge wie der Merge)
      gefunden. Je Record muss Zeile i dieselbe Records-Reihenfolge haben (Zeilenzahl Block gleich Recordzahl, sonst
      Abbruch); fuer jeden Drafting-Policy-Record muss `policy_weights` > 0 sein UND die Policy-Zeile eine Masse > 0
      tragen. Teacher-Records mit Gewicht 0 oder leerer Policy sind der Fehlerfall.

Exit-Code: 0 = bestanden; 3 = Teacher-Anteil der Drafting-Policy-Records < 50 Prozent ODER Teacher-Zeilen ohne
Policy-Gewicht/-Masse im Cache; 2 = Abbruch (Dateien fehlen, Zeilenzahlen passen nicht, Umgebung widerspricht).

Ergebnis-JSON (`--out`): n, Grundmenge, Einheit je Kennzahl und der laufzeit-Block (CLAUDE.md "Laufzeiten messen").
UNGEPRUEFT in dieser Sitzung: der Lauf auf echten DAgger-Dateien (sie liegen noch nicht im Baum); die reinen Zaehl-
funktionen sind an synthetischen Records geprueft.

Aufruf (aus dem Projektordner, ohne Pipe): python -X utf8 -u tools/probes/dagger_label_check.py --seed 1
"""
from __future__ import annotations

import argparse
import json
import os
import re
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

# Umgebung des Cache-Baus (tools/chains/entity_g3_dagger_r1_train.ps1 $mergeEnv, wie entity_g3_b20.ps1): der Schluessel der
# Datei-Bloecke haengt daran. Abweichende Shell-Werte = Abbruch, gleiche sind kein Konflikt.
CACHE_ENV = {
    "MOSAIC_CACHE_MARGIN_DIST": "1", "MOSAIC_FEATURES_FROM_RUST": "1", "MOSAIC_IGNORE_POLICY_TARGET_VALID": "1",
    "MOSAIC_MARGIN_NOW_BOOKED": "1", "MOSAIC_MASK_DICE_PHASE_VALUE": "1", "MOSAIC_MOON_TARGET_SOURCE": "label",
    "MOSAIC_CACHE_ROOT_MARGIN_MOMENTS": "1", "MOSAIC_CHIP_MEMORY_FEATURES": "1",
    "MOSAIC_NO_SOLVER_INPUTS": "1", "MOSAIC_NO_SOLVER_WARMSTART": "slice",
}
MIN_TEACHER_SHARE = 0.5
DAGGER_NAME_RE = r"^selfplay_g3-b20s{seed}-dagger-r1_.+\.pkl$"


def is_drafting_policy_record(rec: dict) -> bool:
    """Spiegel der pol_w-Regel in engine/py/corpus_build.py (ohne Traeger-Manifest, mit IGNORE_POLICY_TARGET_VALID 1)."""
    pol = rec.get("policy") or []
    if not pol:
        return False
    is_start = any((pe.get("action") or {}).get("is_start") for pe in pol)
    start_by_search = bool(rec.get("start_by_search")) and rec.get("policy_target_valid") is not False
    ok = ((rec.get("state") or {}).get("phase") == "drafting" and not is_start) or start_by_search
    if not ok:
        return False
    if rec.get("return_order_randomized") is True or rec.get("fallback_random_action") is True:
        return False
    if rec.get("policy_from_revealed_fronts") is True:
        return False
    return True


def classify_records(records) -> dict:
    """Zaehlt Records einer Datei: gesamt, Drafting-Policy-Records, davon teacher/student/andere."""
    out = {"records": 0, "drafting_policy": 0, "teacher": 0, "student": 0, "other_label": 0, "flags": []}
    for rec in records:
        out["records"] += 1
        flag = is_drafting_policy_record(rec) if isinstance(rec, dict) else False
        src = rec.get("label_source") if isinstance(rec, dict) else None
        out["flags"].append((flag, src))
        if not flag:
            continue
        out["drafting_policy"] += 1
        if src == "teacher":
            out["teacher"] += 1
        elif src == "student":
            out["student"] += 1
        else:
            out["other_label"] += 1
    return out


def teacher_share(n_teacher: int, n_drafting_policy: int):
    return None if n_drafting_policy == 0 else n_teacher / n_drafting_policy


def apply_cache_env() -> None:
    for k, v in CACHE_ENV.items():
        if k in os.environ and os.environ[k] != v:
            raise SystemExit(f"ABBRUCH: {k}={os.environ[k]!r} weicht vom Cache-Bau ({v!r}) ab")
        os.environ[k] = v


def read_list(path: Path) -> list[str]:
    out = []
    for line in open(path, encoding="utf-8"):
        s = line.strip()
        if s and not s.startswith("#"):
            out.append(os.path.basename(s))
    return out


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--seed", type=int, required=True, choices=[1, 2])
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--out", default=None, help="Default evaluations/artifacts/dagger_r1_label_check_sN.json")
    a = ap.parse_args(argv)
    s = a.seed
    out_path = Path(a.out) if a.out else ROOT / "evaluations" / "artifacts" / f"dagger_r1_label_check_s{s}.json"
    list_path = ROOT / a.data_dir / f"window_dagger_r1_s{s}_train.txt"
    cache_path = ROOT / a.data_dir / f".cache_g3_dagger_r1_s{s}_nosolver.h5"
    for p in (list_path, cache_path):
        if not p.exists():
            print(f"ABBRUCH: fehlt: {p}", flush=True)
            return 2
    if out_path.exists():
        print(f"ABBRUCH: liegt schon: {out_path} (nicht ueberschreiben)", flush=True)
        return 2
    t0, c0 = time.monotonic(), time.process_time()
    apply_cache_env()
    sys.path.insert(0, str(ROOT))
    sys.path.insert(0, str(ROOT / "engine" / "py"))
    sys.path.insert(0, str(ROOT / "tools"))
    import h5py
    import numpy as np
    from corpus_io import load_records
    from build_cache_incremental import _block_path

    files = sorted(read_list(list_path))
    rx = re.compile(DAGGER_NAME_RE.format(seed=s))
    dagger = [n for n in files if rx.match(n)]
    data_dir = str(ROOT / a.data_dir)
    # Zeilenbereiche je Datei aus den Block-Zeilenzahlen (sortierte Dateireihenfolge = Merge-Reihenfolge)
    kwargs = dict(encoder="2d", value_target_variant="nortv", conjunction_head=False)
    offsets, total = {}, 0
    for n in files:
        bp = _block_path(data_dir, n, kwargs)
        if not os.path.exists(bp):
            print(f"ABBRUCH: Block fehlt: {bp} (zu {n})", flush=True)
            return 2
        with h5py.File(bp, "r") as hf:
            rows = int(hf["values"].shape[0])
        offsets[n] = (total, rows)
        total += rows
    with h5py.File(cache_path, "r") as hf:
        cache_rows = int(hf["values"].shape[0])
        files_n = int(hf.attrs.get("mosaic_files_n", -1))
        pw = np.asarray(hf["policy_weights"][:])
        pol_h5 = hf["policies"]
        per_file, tot = [], {"records": 0, "drafting_policy": 0, "teacher": 0, "student": 0, "other_label": 0}
        teacher_no_weight = teacher_no_mass = drafting_no_weight = 0
        for i, n in enumerate(dagger, 1):
            recs = load_records(os.path.join(data_dir, n))
            c = classify_records(recs)
            start, rows = offsets[n]
            if rows != c["records"]:
                print(f"ABBRUCH: {n}: Block hat {rows} Zeilen, Datei {c['records']} Records", flush=True)
                return 2
            f_no_w = f_t_no_w = f_t_no_m = 0
            idx_t = [start + j for j, (flag, src) in enumerate(c["flags"]) if flag and src == "teacher"]
            idx_d = [start + j for j, (flag, _s) in enumerate(c["flags"]) if flag]
            f_no_w = sum(1 for r in idx_d if not pw[r] > 0)
            f_t_no_w = sum(1 for r in idx_t if not pw[r] > 0)
            if idx_t:
                mass = np.asarray(pol_h5[min(idx_t):max(idx_t) + 1][[r - min(idx_t) for r in idx_t]]).astype(np.float32).sum(axis=1)
                f_t_no_m = int((mass <= 0).sum())
            drafting_no_weight += f_no_w
            teacher_no_weight += f_t_no_w
            teacher_no_mass += f_t_no_m
            for k in tot:
                tot[k] += c[k]
            per_file.append({"datei": n, "records": c["records"], "drafting_policy": c["drafting_policy"],
                             "teacher": c["teacher"], "zeilen_start": start})
            if i % 10 == 0 or i == len(dagger):
                print(f"   {i}/{len(dagger)} DAgger-Dateien geprueft (Records {tot['records']:,}, "
                      f"teacher {tot['teacher']:,})", flush=True)
    share = teacher_share(tot["teacher"], tot["drafting_policy"])
    problems = []
    if len(dagger) != 100:
        problems.append(f"{len(dagger)} DAgger-Dateien in der Liste, erwartet 100")
    if files_n != len(files):
        problems.append(f"Cache traegt mosaic_files_n {files_n}, Liste hat {len(files)} Dateien")
    if cache_rows != total:
        problems.append(f"Cache hat {cache_rows} Zeilen, Bloecke zusammen {total}")
    verdict_fail = []
    if share is None or share < MIN_TEACHER_SHARE:
        verdict_fail.append(f"Teacher-Anteil der Drafting-Policy-Records {share} < {MIN_TEACHER_SHARE}")
    if teacher_no_weight or teacher_no_mass:
        verdict_fail.append(f"{teacher_no_weight} Teacher-Zeilen ohne Policy-Gewicht, {teacher_no_mass} ohne Policy-Masse")
    wall = time.monotonic() - t0
    art = {
        "werkzeug": "tools/probes/dagger_label_check.py", "prereg": "evaluations/PREREG_entity_net_tiling.md par.4i-h-4",
        "seed": s, "liste": str(list_path.relative_to(ROOT)).replace("\\", "/"), "cache": cache_path.name,
        "kennzahlen": {
            "drafting_policy_records": {"n": tot["drafting_policy"], "grundmenge": f"Records der {len(dagger)} DAgger-Dateien mit Policy-Gewicht > 0 laut pol_w-Regel", "einheit": "Record (Zug-Entscheid)"},
            "teacher": {"n": tot["teacher"], "anteil": share, "schwelle": MIN_TEACHER_SHARE, "grundmenge": "Drafting-Policy-Records", "einheit": "Record"},
            "student": {"n": tot["student"]}, "ohne_label_source": {"n": tot["other_label"]},
            "records_gesamt": {"n": tot["records"], "grundmenge": "alle Records der DAgger-Dateien", "einheit": "Record"},
            "cache_drafting_zeilen_ohne_gewicht": {"n": drafting_no_weight, "grundmenge": "Drafting-Policy-Records, Cache-Zeilen der DAgger-Dateien", "einheit": "Zeile"},
            "cache_teacher_zeilen_ohne_gewicht": {"n": teacher_no_weight, "grundmenge": "Teacher-Records, Cache-Zeilen", "einheit": "Zeile"},
            "cache_teacher_zeilen_ohne_policy_masse": {"n": teacher_no_mass, "grundmenge": "Teacher-Records, Cache-Zeilen", "einheit": "Zeile"},
        },
        "cache_zeilen": cache_rows, "bloecke_zeilen": total, "dateien_im_fenster": len(files),
        "probleme": problems, "durchgefallen": verdict_fail, "dateien": per_file,
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - c0, 1), "threads": 1, "s_je_partie": None},
    }
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(art, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"Seed {s}: teacher {tot['teacher']:,} von {tot['drafting_policy']:,} Drafting-Policy-Records "
          f"({'?' if share is None else f'{100 * share:.1f}'} Prozent); Cache-Zeilen Teacher ohne Gewicht {teacher_no_weight}, "
          f"ohne Masse {teacher_no_mass}; -> {out_path}", flush=True)
    if problems:
        for p in problems:
            print(f"ABBRUCH: {p}", flush=True)
        return 2
    if verdict_fail:
        for p in verdict_fail:
            print(f"DURCHGEFALLEN: {p}", flush=True)
        return 3
    return 0


if __name__ == "__main__":
    sys.exit(main())
