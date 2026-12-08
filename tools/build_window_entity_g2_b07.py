# -*- coding: utf-8 -*-
"""tools/build_window_entity_g2_b07.py -- Fenster fuer Arm g2-b07 (Austausch der aeltesten Aera).

`evaluations/PREREG_entity_g3_window.md` par.11 A: das Fenster von g2-b01 (`data/window_entity_g2.txt`), in dem
die 400 Schwarm-Dateien von v34-b01 (`-value-deviate-s400-k12`, `-value-excursion-s400-k12`, je 200) durch die
400 Dateien der Klasse `selfplay_g1-b58-value-plain` ersetzt sind (4.000 gegen 4.000 Partien, gleiche Menge).
Alle anderen Dateien bleiben in ihrer Reihenfolge; die Ersatzdateien stehen sortiert am Ende.

Der Val-Split bleibt der von g2-b01: `train.py` zieht ihn aus den Dateien zum Muster `MOSAIC_VAL_POOL`
(`^selfplay_g1-b58-policy_`) in Fenster-Reihenfolge mit `random.Random(20260707).shuffle`, n_val =
round(Dateien x val_frac). Pool, Reihenfolge des Pools, Dateizahl (2.600) und val_frac (0,0154) sind dieselben
wie bei g2-b01; das Skript rechnet beide Splits nach und bricht ab, wenn sie sich unterscheiden oder
`data/window_entity_g2_val.txt` (falls vorhanden) nicht treffen.

    python -X utf8 tools/build_window_entity_g2_b07.py            # schreibt die drei Listen
    python -X utf8 tools/build_window_entity_g2_b07.py --check    # nur zaehlen und pruefen

Schreibt data/window_entity_g2_b07.txt (Fenster), _train.txt (Fenster ohne die 40 Val-Dateien, fuer
round_block_probe --train-list) und _val.txt (die 40 Val-Dateien).
"""
from __future__ import annotations

import argparse
import random
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DATA_DIR = ROOT / "data"
SOURCE = DATA_DIR / "window_entity_g2.txt"
VAL_REFERENCE = DATA_DIR / "window_entity_g2_val.txt"
OUT = DATA_DIR / "window_entity_g2_b07.txt"
OUT_TRAIN = DATA_DIR / "window_entity_g2_b07_train.txt"
OUT_VAL = DATA_DIR / "window_entity_g2_b07_val.txt"

# Die aelteste Aera im g2-Fenster (tools/build_window_entity_g2.py, CLASSES): je 200 Dateien.
REPLACED_PREFIXES = (
    "selfplay_v34-b01-value-deviate-s400-k12_",
    "selfplay_v34-b01-value-excursion-s400-k12_",
)
REPLACEMENT_RX = re.compile(r"^selfplay_g1-b58-value-plain_\d{8}_\d{4}_g\d+\.pkl$")
EXPECTED_SOURCE_FILES = 2600
EXPECTED_SWAPPED_FILES = 400
VAL_POOL = r"^selfplay_g1-b58-policy_"
VAL_FRAC = 0.0154
SPLIT_SEED = 20260707


def read_list(path: Path) -> list[str]:
    return [line.strip() for line in path.read_text(encoding="utf-8").splitlines()
            if line.strip() and not line.startswith("#")]


def val_split(files: list[str], val_frac: float = VAL_FRAC) -> list[str]:
    """Nachbau von train.py (MOSAIC_VAL_POOL-Zweig), wie tools/build_window_entity_g2_chipmem.py."""
    pool = [f for f in files if re.search(VAL_POOL, f)]
    n_val = max(1, round(len(files) * val_frac))
    shuffled = pool[:]
    random.Random(SPLIT_SEED).shuffle(shuffled)
    return sorted(shuffled[:n_val])


def swap_oldest_era(source: list[str], replacement: list[str]) -> list[str]:
    """Fenster ohne die Dateien der aeltesten Aera, Ersatzdateien sortiert am Ende."""
    kept = [f for f in source if not f.startswith(REPLACED_PREFIXES)]
    return kept + sorted(replacement)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--check", action="store_true", help="nur zaehlen und pruefen, keine Datei schreiben")
    args = ap.parse_args()

    source = read_list(SOURCE)
    replacement = sorted(name for name in (p.name for p in DATA_DIR.iterdir()) if REPLACEMENT_RX.match(name))
    removed = [f for f in source if f.startswith(REPLACED_PREFIXES)]
    window = swap_oldest_era(source, replacement)
    print(f"{len(source)} Dateien im g2-Fenster, {len(removed)} der aeltesten Aera entfernt, "
          f"{len(replacement)} Ersatzdateien value-plain, Fenster {len(window)}", flush=True)

    problems = []
    if len(source) != EXPECTED_SOURCE_FILES:
        problems.append(f"g2-Fenster hat {len(source)} Dateien, erwartet {EXPECTED_SOURCE_FILES}")
    if len(removed) != EXPECTED_SWAPPED_FILES:
        problems.append(f"{len(removed)} Dateien der aeltesten Aera im g2-Fenster, erwartet {EXPECTED_SWAPPED_FILES}")
    if len(replacement) != EXPECTED_SWAPPED_FILES:
        problems.append(f"{len(replacement)} Dateien value-plain in data/, erwartet {EXPECTED_SWAPPED_FILES}")
    if len(set(window)) != len(window):
        problems.append("Fenster enthaelt doppelte Dateien")
    val = val_split(window)
    reference_val = val_split(source)
    if val != reference_val:
        problems.append(f"Val-Split ({len(val)}) trifft den von g2-b01 ({len(reference_val)}, nachgerechnet) nicht")
    if VAL_REFERENCE.exists() and sorted(read_list(VAL_REFERENCE)) != val:
        problems.append(f"Val-Split trifft {VAL_REFERENCE.relative_to(ROOT)} nicht")
    if problems:
        print("ABBRUCH:")
        for problem in problems:
            print(f"  - {problem}")
        return 1
    print(f"Val-Split nachgerechnet: dieselben {len(val)} Dateien wie g2-b01 (val_frac {VAL_FRAC})", flush=True)
    if args.check:
        print("--check: nichts geschrieben.")
        return 0

    val_set = set(val)
    train = [f for f in window if f not in val_set]
    head = ("# Fenster fuer g2-b07 (PREREG_entity_g3_window.md par.11 A): data/window_entity_g2.txt ohne "
            + ", ".join(p.rstrip("_") for p in REPLACED_PREFIXES)
            + f", dafuer {len(replacement)} Dateien selfplay_g1-b58-value-plain; gebaut mit "
            "tools/build_window_entity_g2_b07.py")
    OUT.write_text(head + "\n" + "\n".join(window) + "\n", encoding="utf-8", newline="\n")
    OUT_TRAIN.write_text(f"# Trainingsanteil von {OUT.name} (val_frac {VAL_FRAC}, val_pool '{VAL_POOL}', "
                         f"Split-Seed {SPLIT_SEED})\n" + "\n".join(train) + "\n", encoding="utf-8", newline="\n")
    OUT_VAL.write_text("\n".join(val) + "\n", encoding="utf-8", newline="\n")
    print(f"geschrieben: {OUT.relative_to(ROOT)} ({len(window)}), {OUT_TRAIN.relative_to(ROOT)} ({len(train)}), "
          f"{OUT_VAL.relative_to(ROOT)} ({len(val)})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
