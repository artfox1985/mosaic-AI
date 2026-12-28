# -*- coding: utf-8 -*-
"""tools/build_window_entity_g5.py -- Altbestand des g5-Fensters auswaehlen und als Liste schreiben.

Mengen und Klassen: evaluations/PREREG_entity_g5_plan.md par.3 und par.9 (Nutzer 2026-12-28). Reihenfolge und Auswahl
wie beim g4-Fenster: ganze Dateien, je Klasse die ersten N, Val-Dateien von g3 und g4 ausgenommen.
  * g3-Netz: Klasse policy ohne ST aus data/, sortiert nach Zeitstempel, dann g-Suffix.
  * g2-Netz: die ersten N Dateien je Klasse aus dem Altbestand des g4-Fensters (dessen Reihenfolge).
Der Teil der neuen Partien kommt erst nach der Erzeugung dazu.

Aufruf (aus dem Projektordner):
    python -X utf8 tools/build_window_entity_g5.py [--check]
"""
import argparse
import os
import sys

from build_window_entity_g4 import DATA_DIR, FILE_RX, read_list, write_list

GAMES_PER_FILE = 10
G3_CLASS = "g3-b31s1-policy-nost"
LEGACY_GAMES = {
    G3_CLASS: 12000,
    "g2-b90s1-policy": 1100, "g2-b90s1-excursion": 700, "g2-b90s1-dice-v2-r1": 200,
    "g2-b90s2-policy": 1100, "g2-b90s2-excursion": 700, "g2-b90s2-dice-v2-r1": 200,
}
G4_LEGACY = os.path.join(DATA_DIR, "window_entity_g4_legacy.txt")
VAL_LISTS = ("window_entity_g3_val.txt", "window_entity_g4_val.txt")
OUT = os.path.join(DATA_DIR, "window_entity_g5_legacy.txt")


def select_legacy(data_names: list[str], g4_legacy: list[str], val: set[str]) -> list[str]:
    by_class: dict[str, list] = {c: [] for c in LEGACY_GAMES}
    for name in data_names:
        m = FILE_RX.match(name)
        if m and m.group("prefix") == G3_CLASS and name not in val:
            by_class[G3_CLASS].append((m.group("stamp"), int(m.group("game")), name))
    by_class[G3_CLASS] = [name for _, _, name in sorted(by_class[G3_CLASS])]
    for name in g4_legacy:
        m = FILE_RX.match(name)
        if m and m.group("prefix") in by_class and m.group("prefix") != G3_CLASS and name not in val:
            by_class[m.group("prefix")].append(name)
    present, out = set(data_names), []
    for cls, games in LEGACY_GAMES.items():
        need = games // GAMES_PER_FILE
        picked = by_class[cls][:need]
        if len(picked) < need:
            raise SystemExit(f"FEHLER: {cls} hat nur {len(picked)} Dateien, gebraucht {need}")
        missing = [n for n in picked if n not in present]
        if missing:
            raise SystemExit(f"FEHLER: {cls}: {len(missing)} Dateien fehlen in data/, erste {missing[0]}")
        print(f"{cls}: {need} von {len(by_class[cls])} Dateien, bis {picked[-1]}", flush=True)
        out.extend(picked)
    if len(set(out)) != len(out):
        raise SystemExit("FEHLER: doppelte Dateien im Altbestand")
    return out


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--check", action="store_true", help="nur pruefen, nichts schreiben")
    a = ap.parse_args(argv)
    val = {n for v in VAL_LISTS for n in read_list(os.path.join(DATA_DIR, v))}
    legacy = select_legacy(os.listdir(DATA_DIR), read_list(G4_LEGACY), val)
    print(f"Altbestand: {len(legacy)} Dateien = {len(legacy) * GAMES_PER_FILE} Partien", flush=True)
    if not a.check:
        write_list(OUT, "Altbestand des g5-Fensters (evaluations/PREREG_entity_g5_plan.md par.9), gebaut mit "
                        "tools/build_window_entity_g5.py.", legacy)
    return 0


if __name__ == "__main__":
    sys.exit(main())
