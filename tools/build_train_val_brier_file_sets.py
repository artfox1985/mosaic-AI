# -*- coding: utf-8 -*-
"""tools/build_train_val_brier_file_sets.py -- die zwei Dateimengen des Train/Val-Brier-Tests
(`evaluations/PREREG_entity_g2_lambda_sweep.md` par.5, Absatz "Train/Val-Brier-Test nach dem Sweep").

Menge (a): die Val-Dateien der Sweep-Laeufe. Sie stehen in keinem Manifest; das Werkzeug rechnet den Split von
train.py nach (Block "MOSAIC_VAL_POOL": Fenster sortiert, Pool = Dateien, die der Regex trifft,
`random.Random(20260707).shuffle`, die ersten n_val = max(1, round(Fensterdateien * val_frac)) sortiert) und
vergleicht das Ergebnis mit `data/window_entity_g2_val.txt`. Fenster, val_frac und Pool-Regex kommen aus den
Trainings-Manifesten der Arme; weichen zwei Manifeste darin ab, bricht das Werkzeug ab.

Menge (b): gleich viele TRAININGS-Dateien derselben Klasse, fest gezogen (`random.Random(--seed).sample`) aus dem
Rest des Pools. Nach train.py gehen genau diese Restdateien ins Training (`train_files = shuffled[n_val:] + _rest`),
sofern kein `train_file_limit` und kein `MOSAIC_DATA_EXCLUDE` gesetzt ist; beides prueft das Werkzeug am Manifest.
Gegenprobe: jede gezogene Datei steht in `data/window_entity_g2_train.txt`.

Keine Rechenlast: nur Standardbibliothek, liest Listen und Manifeste, laedt weder Modell noch Cache.

    python -X utf8 tools/build_train_val_brier_file_sets.py
"""
from __future__ import annotations

import argparse
import glob
import hashlib
import json
import os
import random
import re
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SPLIT_SEED = 20260707  # train.py, Block "MOSAIC_VAL_POOL"
DRAW_SEED_DEFAULT = 20261204
ARMS_DEFAULT = ["g2-b27", "g2-b18", "g2-b17", "g2-b08", "g2-b25"]


def read_list(path: Path) -> list[str]:
    """Basenames einer Dateiliste; Kommentar- und Leerzeilen raus (Leseregel wie train.py --file-list)."""
    out = []
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if line and not line.startswith("#"):
            out.append(os.path.basename(line))
    return out


def sha256_of(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def manifest_facts(path: Path) -> dict:
    doc = json.loads(path.read_text(encoding="utf-8"))
    cli, env = doc.get("cli_args") or {}, doc.get("mosaic_env") or {}
    return {"manifest": path.name, "version": doc.get("version"), "file_list": cli.get("file_list"),
            "val_frac": cli.get("val_frac"), "val_pool": cli.get("val_pool"),
            "val_pool_env": env.get("MOSAIC_VAL_POOL"), "train_file_limit": cli.get("train_file_limit"),
            "extra_data_dir": cli.get("extra_data_dir"), "data_exclude_env": env.get("MOSAIC_DATA_EXCLUDE"),
            "epochs_in_history": len(doc.get("epoch_history") or []),
            "train_samples": (doc.get("laufzeit") or {}).get("samples")}


def reproduce_split(window: list[str], val_frac: float, pool_rx: str) -> tuple[list[str], list[str]]:
    """Val-Dateien und Trainingsrest des Pools wie train.py. Dort wird nach vollem Pfad sortiert; alle
    Fensterdateien liegen in einem Ordner (kein extra_data_dir), die Reihenfolge der Basenames ist dieselbe."""
    all_files = sorted(window)
    pool = [f for f in all_files if re.search(pool_rx, f)]
    n_val = max(1, round(len(all_files) * val_frac))
    if len(pool) < n_val:
        raise SystemExit(f"ABBRUCH: Pool {len(pool)} Dateien < n_val {n_val}")
    shuffled = pool[:]
    random.Random(SPLIT_SEED).shuffle(shuffled)
    return sorted(shuffled[:n_val]), sorted(shuffled[n_val:])


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--arms", nargs="+", default=ARMS_DEFAULT)
    ap.add_argument("--seed", type=int, default=DRAW_SEED_DEFAULT, help="Seed der Trainingsdatei-Ziehung")
    ap.add_argument("--reference-val-list", default="data/window_entity_g2_val.txt")
    ap.add_argument("--reference-train-list", default="data/window_entity_g2_train.txt")
    ap.add_argument("--out-val", default="data/train_val_brier_g2_val.txt")
    ap.add_argument("--out-train", default="data/train_val_brier_g2_train.txt")
    ap.add_argument("--out", default="evaluations/artifacts/train_val_brier_file_sets.json")
    args = ap.parse_args()
    t0, c0 = time.time(), time.process_time()

    manifests = []
    for arm in args.arms:
        for p in sorted(glob.glob(str(ROOT / "models" / f"manifest_train_{arm}s*_p_*.json"))):
            manifests.append(manifest_facts(Path(p)))
    if not manifests:
        raise SystemExit("ABBRUCH: kein Trainings-Manifest der Arme gefunden")
    split_keys = ("file_list", "val_frac", "val_pool", "val_pool_env", "train_file_limit", "extra_data_dir",
                  "data_exclude_env")
    first = manifests[0]
    for m in manifests[1:]:
        diff = [k for k in split_keys if m[k] != first[k]]
        if diff:
            raise SystemExit(f"ABBRUCH: {m['manifest']} weicht von {first['manifest']} ab in {diff}")
    if first["val_pool"] != first["val_pool_env"] or not first["val_pool"]:
        raise SystemExit("ABBRUCH: val_pool im Manifest fehlt oder weicht von MOSAIC_VAL_POOL ab")
    for k in ("train_file_limit", "extra_data_dir", "data_exclude_env"):
        if first[k]:
            raise SystemExit(f"ABBRUCH: {k} = {first[k]!r} gesetzt; die Herleitung 'Poolrest ist im Training' "
                             f"gilt dann nicht ohne weitere Pruefung")

    window_path = ROOT / first["file_list"]
    window = read_list(window_path)
    if len(set(window)) != len(window):
        raise SystemExit("ABBRUCH: doppelte Eintraege im Fenster")
    val, pool_rest = reproduce_split(window, float(first["val_frac"]), first["val_pool"])

    ref_val = sorted(read_list(ROOT / args.reference_val_list))
    val_equals_reference = ref_val == val
    if not val_equals_reference:
        only_ref = sorted(set(ref_val) - set(val))
        only_new = sorted(set(val) - set(ref_val))
        print(f"WARNUNG: nachgerechneter Val-Split != {args.reference_val_list}: nur dort {only_ref[:3]}, "
              f"nur nachgerechnet {only_new[:3]}. Geschrieben wird der NACHGERECHNETE Split.", flush=True)

    train = sorted(random.Random(args.seed).sample(pool_rest, len(val)))
    ref_train = set(read_list(ROOT / args.reference_train_list))
    checks = {
        "val_equals_reference_list": val_equals_reference,
        "train_draw_disjoint_from_val": not (set(train) & set(val)),
        "train_draw_in_window": set(train) <= set(window),
        "train_draw_in_reference_train_list": set(train) <= ref_train,
        "val_not_in_reference_train_list": not (set(val) & ref_train),
        "all_files_match_pool_regex": all(re.search(first["val_pool"], f) for f in val + train),
        "all_files_exist_in_data": all((ROOT / "data" / f).exists() for f in val + train),
    }
    failed = [k for k, v in checks.items() if not v and k != "val_equals_reference_list"]
    if failed:
        raise SystemExit(f"ABBRUCH: Pruefungen rot: {failed}")

    header_val = (f"# Train/Val-Brier-Test (PREREG_entity_g2_lambda_sweep.md par.5): Val-Split der Sweep-Laeufe, "
                  f"nachgerechnet wie train.py (Fenster {first['file_list']}, val_frac {first['val_frac']}, "
                  f"Pool {first['val_pool']!r}, Split-Seed {SPLIT_SEED}); tools/build_train_val_brier_file_sets.py")
    header_train = (f"# Train/Val-Brier-Test (PREREG_entity_g2_lambda_sweep.md par.5): {len(train)} Trainingsdateien, "
                    f"random.Random({args.seed}).sample aus den {len(pool_rest)} Pooldateien ausserhalb des "
                    f"Val-Splits (sortiert); tools/build_train_val_brier_file_sets.py")
    for path, header, names in ((args.out_val, header_val, val), (args.out_train, header_train, train)):
        (ROOT / path).write_text(header + "\n" + "".join(n + "\n" for n in names), encoding="utf-8", newline="\n")

    out = {
        "tool": "tools/build_train_val_brier_file_sets.py",
        "prereg": "PREREG_entity_g2_lambda_sweep.md par.5, Train/Val-Brier-Test nach dem Sweep",
        "split_rule": "train.py, Block MOSAIC_VAL_POOL: sorted(Fenster), Pool per Regex, "
                      f"random.Random({SPLIT_SEED}).shuffle, erste n_val sortiert = Val, Rest plus Nicht-Pool = Training",
        "window": {"path": first["file_list"], "sha256": sha256_of(window_path), "n_files": len(window)},
        "val_frac": first["val_frac"], "val_pool": first["val_pool"],
        "n_val": len(val), "n_pool": len(val) + len(pool_rest), "n_pool_rest_in_training": len(pool_rest),
        "train_draw": {"seed": args.seed, "method": "random.Random(seed).sample(sorted(Poolrest), n_val), sortiert",
                       "n": len(train)},
        "lists": {"val": {"path": args.out_val, "sha256": sha256_of(ROOT / args.out_val), "files": val},
                  "train": {"path": args.out_train, "sha256": sha256_of(ROOT / args.out_train), "files": train}},
        "reference_lists": {"val": args.reference_val_list, "train": args.reference_train_list},
        "checks": checks,
        "manifests_checked": manifests,
        "limits": "Der Split ist aus dem Code nachgerechnet, nicht aus einem Lauf gelesen (kein Manifest listet "
                  "die Val-Dateien). Der Beleg am Lauf selbst ist der Abgleich des Val-Brier mit epoch_history in "
                  "tools/probes/train_val_brier_readout.py. Manifeste von Armen, die beim Aufruf noch nicht "
                  "existierten, sind hier nicht geprueft; der Readout prueft jedes Manifest erneut.",
        "laufzeit": {"wanduhr_s": round(time.time() - t0, 3), "cpu_s": round(time.process_time() - c0, 3),
                     "threads": 1, "s_je_partie": None},
    }
    (ROOT / args.out).parent.mkdir(parents=True, exist_ok=True)
    (ROOT / args.out).write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"Val {len(val)} Dateien ({args.out_val}), gleich {args.reference_val_list}: {val_equals_reference}; "
          f"Training {len(train)} von {len(pool_rest)} ({args.out_train}); {len(manifests)} Manifeste geprueft; "
          f"Artefakt {args.out}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
