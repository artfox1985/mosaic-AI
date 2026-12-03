# -*- coding: utf-8 -*-
"""tools/build_window_entity_g2_chipmem.py -- Teilfenster fuer g2-b14 (Chip-Gedaechtnis) und seinen Zwilling.

`evaluations/PREREG_entity_g2_window.md` par.5b, Absatz "g2-b14 auf dem Teilfenster" (Nutzer 2026-12-03:
"Teilfenster + Kontrolle"). Das Chip-Gedaechtnis liest je Record `hidden_bonus_chip_kinds` und
`spent_bonus_chips`; beide Felder tragen erst Records ab Commit 3d3e0fcf. Im g2-Fenster fehlen sie in drei
Klassen (Tessa-Sockel `v35-b16-policy-s400-k12`, v34-b01-Schwarm `-deviate-`/`-excursion-s400-k12`), der
Record-Export bricht dort bewusst ab. Das Teilfenster laesst genau diese Klassen weg, Reihenfolge wie
`data/window_entity_g2.txt`.

Der Val-Split bleibt der von g2-b01: `train.py` zieht ihn aus den Dateien zum Muster `MOSAIC_VAL_POOL`
(`^selfplay_g1-b58-policy_`) in Fenster-Reihenfolge mit `random.Random(20260707).shuffle`, n_val =
round(Dateien x val_frac). Diese Kandidaten bleiben alle im Teilfenster in derselben Reihenfolge; mit
val_frac 0,02 (40 von 2.000) entstehen dieselben 40 Val-Dateien. Das Skript rechnet beide Splits nach (b01:
2.600 Dateien, 0,0154) und bricht ab, wenn sie sich unterscheiden oder `data/window_entity_g2_val.txt`
(falls vorhanden) nicht treffen.

    python tools/build_window_entity_g2_chipmem.py [--verify-fields]

Schreibt data/window_entity_g2_chipmem.txt (Fenster), _train.txt (Fenster ohne die 40 Val-Dateien, fuer
round_block_probe --train-list) und _val.txt (die 40 Val-Dateien, fuer A1 und den Offline-Vergleich; sie tragen
die Chip-Felder, der Tessa-Val-Satz nicht). --verify-fields laedt jede Datei und prueft das Feld im ersten Record.
"""
from __future__ import annotations

import argparse
import random
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from corpus_io import load_records  # noqa: E402

SOURCE = ROOT / "data" / "window_entity_g2.txt"
VAL_REFERENCE = ROOT / "data" / "window_entity_g2_val.txt"
OUT = ROOT / "data" / "window_entity_g2_chipmem.txt"
OUT_TRAIN = ROOT / "data" / "window_entity_g2_chipmem_train.txt"
OUT_VAL = ROOT / "data" / "window_entity_g2_chipmem_val.txt"
B01_VAL_FRAC = 0.0154
# Klassen ohne die Chip-Felder (Stichprobe 2026-12-03 je Klasse; --verify-fields prueft jede Datei).
EXCLUDED_PREFIXES = (
    "selfplay_v35-b16-policy-s400-k12_",
    "selfplay_v34-b01-value-deviate-s400-k12_",
    "selfplay_v34-b01-value-excursion-s400-k12_",
)
VAL_POOL = r"^selfplay_g1-b58-policy_"
VAL_FRAC = 0.02
SPLIT_SEED = 20260707


def read_list(path: Path) -> list[str]:
    return [line.strip() for line in path.read_text(encoding="utf-8").splitlines()
            if line.strip() and not line.startswith("#")]


def first_record_has_field(name: str) -> bool:
    records = load_records(str(ROOT / "data" / name))
    state = records[0]["state"]
    return "hidden_bonus_chip_kinds" in state


def val_split(files: list[str], val_frac: float = VAL_FRAC) -> list[str]:
    """Nachbau von train.py (MOSAIC_VAL_POOL-Zweig)."""
    pool = [f for f in files if re.search(VAL_POOL, f)]
    n_val = max(1, round(len(files) * val_frac))
    shuffled = pool[:]
    random.Random(SPLIT_SEED).shuffle(shuffled)
    return sorted(shuffled[:n_val])


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--verify-fields", action="store_true")
    args = ap.parse_args()
    source = read_list(SOURCE)
    window = [f for f in source if not f.startswith(EXCLUDED_PREFIXES)]
    dropped = len(source) - len(window)
    print(f"{len(source)} Dateien im g2-Fenster, {dropped} ohne Chip-Felder weggelassen, {len(window)} bleiben",
          flush=True)
    if args.verify_fields:
        missing = []
        for i, name in enumerate(window, 1):
            if not first_record_has_field(name):
                missing.append(name)
            if i % 200 == 0:
                print(f"  Feldpruefung {i}/{len(window)}, ohne Feld bisher {len(missing)}", flush=True)
        if missing:
            print(f"ABBRUCH: {len(missing)} Dateien ohne hidden_bonus_chip_kinds, etwa {missing[:3]}")
            return 1
        print("  Feldpruefung: alle Dateien tragen hidden_bonus_chip_kinds", flush=True)
    val = val_split(window)
    b01_val = val_split(source, B01_VAL_FRAC)
    if val != b01_val:
        print(f"ABBRUCH: Val-Split ({len(val)}) trifft den von g2-b01 ({len(b01_val)}, nachgerechnet) nicht")
        return 1
    if VAL_REFERENCE.exists() and sorted(read_list(VAL_REFERENCE)) != val:
        print(f"ABBRUCH: Val-Split trifft {VAL_REFERENCE.relative_to(ROOT)} nicht")
        return 1
    print(f"Val-Split nachgerechnet: dieselben {len(val)} Dateien wie g2-b01 (val_frac {VAL_FRAC})", flush=True)
    val_set = set(val)
    train = [f for f in window if f not in val_set]
    head = ("# Teilfenster fuer g2-b14 und Zwilling (PREREG_entity_g2_window.md par.5b), aus "
            "data/window_entity_g2.txt ohne " + ", ".join(p.rstrip("_") for p in EXCLUDED_PREFIXES)
            + "; gebaut mit tools/build_window_entity_g2_chipmem.py")
    OUT.write_text(head + "\n" + "\n".join(window) + "\n", encoding="utf-8")
    OUT_TRAIN.write_text(f"# Trainingsanteil von {OUT.name} (val_frac {VAL_FRAC}, val_pool '{VAL_POOL}', "
                         f"Split-Seed {SPLIT_SEED})\n" + "\n".join(train) + "\n", encoding="utf-8")
    OUT_VAL.write_text("\n".join(val) + "\n", encoding="utf-8")
    print(f"geschrieben: {OUT.relative_to(ROOT)} ({len(window)}), {OUT_TRAIN.relative_to(ROOT)} ({len(train)}), "
          f"{OUT_VAL.relative_to(ROOT)} ({len(val)})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
