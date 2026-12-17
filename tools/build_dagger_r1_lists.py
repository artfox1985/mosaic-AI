# -*- coding: utf-8 -*-
"""Dateilisten fuer das DAgger-Nachtraining Runde 1 (evaluations/PREREG_entity_net_tiling.md par.4i-h-4).

Je Seed N (1, 2) entstehen zwei Listen:
  data/window_dagger_r1_sN_train.txt  500 Trainingsdateien = 100 DAgger-Dateien + 400 gezogene Fensterdateien
                                      (Fenster des Cache-Baus, build_cache_incremental --file-list, und
                                      round_block_probe --train-list)
  data/window_dagger_r1_sN.txt        dieselben 500 PLUS die 100 Val-Dateien aus data/window_entity_g3_val.txt
                                      (train.py --file-list; MOSAIC_VAL_POOL waehlt daraus die Val-Dateien,
                                      train.py:1777-1791, darum MUESSEN die Val-Dateien in der Liste stehen)
DAgger-Anteil: 100 von 500 Trainingsdateien = 20 Prozent (im natuerlichen Fenster rund 2 Prozent).

Auswahl der 400: random.Random(20261217 + N).sample(sortierte Fenster-Trainingsliste, 400), danach sortiert.
Grundmenge: data/window_entity_g3_52k_train.txt (5.100 Dateien, Einheit Datei).

Bricht ab (Exit 2), wenn: die DAgger-Dateien eines Seeds nicht genau 100 sind, eine Listendatei im Ordner fehlt,
Val- und Trainingsdateien sich ueberschneiden oder eine Zieldatei schon liegt (nichts wird ueberschrieben).
Mit --dry-run wird nur berichtet (Probleme als WARNUNG, Exit 0), nichts geschrieben.

Volles Fenster (--full-window, Folgevariante 3f, par.4i-h-4): je Seed eine Liste
  data/window_dagger_r1f_sN.txt       das GANZE g3-b20-Fenster (WINDOW_LIST, 5.200 Dateien inkl. der 100 Val-Dateien)
                                      plus die 100 DAgger-Dateien des Seeds = 5.300 Dateien; train.py --file-list.
Der Cache-Bau braucht keine eigene Trainingsliste: train.py nimmt aus der Liste die Val-Dateien (MOSAIC_VAL_POOL)
heraus, die Kette baut den Cache aus der Liste ohne Val (WINDOW_LIST minus VAL_LIST plus DAgger) als
data/window_dagger_r1f_sN_train.txt (5.200 Dateien). Der DAgger-Anteil wird dort NICHT per Liste, sondern per Gewicht
gesetzt (engine/py/file_row_weight.py).

Aufruf: python tools/build_dagger_r1_lists.py [--seed 1 2] [--dry-run] [--full-window]
"""
from __future__ import annotations

import argparse
import os
import random
import re
import sys

N_DAGGER = 100
N_TRAIN_DRAW = 400
DRAW_SEED_BASE = 20261217
TRAIN_POOL_LIST = "data/window_entity_g3_52k_train.txt"
VAL_LIST = "data/window_entity_g3_val.txt"
WINDOW_LIST = "data/window_entity_g3_52k.txt"
DAGGER_NAME_RE = r"^selfplay_g3-b20s{seed}-dagger-r1_.+\.pkl$"


class ListError(Exception):
    """Eine Bedingung der Listenbildung ist verletzt (Abbruch, nicht reparieren)."""


def read_name_list(path: str) -> list[str]:
    """Basenamen einer Dateiliste; Leerzeilen und #-Kommentare raus (Leseregel wie train.py --file-list)."""
    out = []
    with open(path, encoding="utf-8") as fh:
        for line in fh:
            s = line.strip()
            if s and not s.startswith("#"):
                out.append(os.path.basename(s))
    return out


def find_dagger_files(names, seed: int) -> list[str]:
    """DAgger-Dateien des Seeds aus den Namen im Datenordner; es muessen genau N_DAGGER sein."""
    rx = re.compile(DAGGER_NAME_RE.format(seed=seed))
    found = sorted(n for n in names if rx.match(n))
    if len(found) != N_DAGGER:
        raise ListError(f"Seed {seed}: {len(found)} DAgger-Dateien gefunden, erwartet genau {N_DAGGER}")
    return found


def draw_train(pool, seed: int, n: int = N_TRAIN_DRAW) -> list[str]:
    """n Dateien aus dem Pool, deterministisch (Random(DRAW_SEED_BASE + seed)), sortiert zurueck."""
    uniq = sorted(set(pool))
    if len(uniq) != len(pool):
        raise ListError("Fenster-Trainingsliste enthaelt doppelte Eintraege")
    if len(uniq) < n:
        raise ListError(f"Pool hat {len(uniq)} Dateien, gebraucht werden {n}")
    return sorted(random.Random(DRAW_SEED_BASE + seed).sample(uniq, n))


def build_lists(dagger, val, pool, seed: int, present=None):
    """(train_500, full_600) fuer einen Seed; present = Menge der im Ordner vorhandenen Basenamen (None: nicht pruefen)."""
    if len(dagger) != N_DAGGER:
        raise ListError(f"Seed {seed}: {len(dagger)} DAgger-Dateien, erwartet {N_DAGGER}")
    if len(set(val)) != len(val):
        raise ListError("Val-Liste enthaelt doppelte Eintraege")
    drawn = draw_train(pool, seed)
    train = sorted(set(dagger) | set(drawn))
    if len(train) != N_DAGGER + N_TRAIN_DRAW:
        raise ListError(f"Seed {seed}: {len(train)} Trainingsdateien, erwartet {N_DAGGER + N_TRAIN_DRAW} (Ueberschneidung?)")
    overlap = sorted(set(train) & set(val))
    if overlap:
        raise ListError(f"Seed {seed}: {len(overlap)} Dateien in Trainings- UND Val-Menge, z.B. {overlap[:3]}")
    if present is not None:
        missing = sorted((set(train) | set(val)) - set(present))
        if missing:
            raise ListError(f"Seed {seed}: {len(missing)} Listendateien fehlen im Datenordner, z.B. {missing[:3]}")
    full = sorted(set(train) | set(val))
    return train, full


def build_full_window_lists(dagger, val, window, seed: int, present=None):
    """(train_5200, full_5300) fuer einen Seed: Fenster ohne Val plus DAgger bzw. Fenster plus DAgger."""
    if len(dagger) != N_DAGGER:
        raise ListError(f"Seed {seed}: {len(dagger)} DAgger-Dateien, erwartet {N_DAGGER}")
    if len(set(window)) != len(window) or len(set(val)) != len(val):
        raise ListError("Fensterliste oder Val-Liste enthaelt doppelte Eintraege")
    if not set(val) <= set(window):
        raise ListError(f"{len(set(val) - set(window))} Val-Dateien stehen nicht in der Fensterliste")
    if set(dagger) & set(window):
        raise ListError(f"Seed {seed}: DAgger-Dateien stehen schon in der Fensterliste")
    full = sorted(set(window) | set(dagger))
    train = sorted(set(full) - set(val))
    if present is not None:
        missing = sorted(set(full) - set(present))
        if missing:
            raise ListError(f"Seed {seed}: {len(missing)} Listendateien fehlen im Datenordner, z.B. {missing[:3]}")
    return train, full


def _header(kind: str, seed: int) -> list[str]:
    return [f"# DAgger Runde 1, Seed {seed}, {kind} (tools/build_dagger_r1_lists.py, "
            f"evaluations/PREREG_entity_net_tiling.md par.4i-h-4); {N_DAGGER} DAgger-Dateien + {N_TRAIN_DRAW} aus "
            f"{os.path.basename(TRAIN_POOL_LIST)} (Random({DRAW_SEED_BASE}+{seed}))"]


def _write(path: str, header: list[str], names: list[str]) -> None:
    if os.path.exists(path):
        raise ListError(f"liegt schon: {path} (nicht ueberschreiben, melden)")
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(header + list(names)) + "\n")


def main_full_window(a, val, present) -> int:
    """Listen des vollen Fensters je Seed (siehe Modulkopf)."""
    window = read_name_list(WINDOW_LIST)
    for s in a.seed:
        out_train = os.path.join(a.data_dir, f"window_dagger_r1f_s{s}_train.txt")
        out_full = os.path.join(a.data_dir, f"window_dagger_r1f_s{s}.txt")
        try:
            dagger = find_dagger_files(present, s)
            train, full = build_full_window_lists(dagger, val, window, s, present)
            for p in (out_train, out_full):
                if os.path.exists(p) and not a.dry_run:
                    raise ListError(f"liegt schon: {p} (nicht ueberschreiben, melden)")
        except ListError as e:
            print(f"{'WARNUNG' if a.dry_run else 'ABBRUCH'}: {e}", flush=True)
            if not a.dry_run:
                return 2
            continue
        print(f"Seed {s} (volles Fenster): {len(dagger)} DAgger + {len(window)} Fenster = {len(full)} Dateien "
              f"(train.py --file-list), ohne {len(val)} Val = {len(train)} (Cache-Bau) -> {out_full}, {out_train}", flush=True)
        if not a.dry_run:
            hdr = (f"# DAgger Runde 1 volles Fenster, Seed {s}, %s (tools/build_dagger_r1_lists.py --full-window, "
                   f"evaluations/PREREG_entity_net_tiling.md par.4i-h-4 Punkt 3f); {os.path.basename(WINDOW_LIST)} plus {N_DAGGER} DAgger-Dateien")
            _write(out_train, [hdr % "Cache-Bau (ohne Val)"], train)
            _write(out_full, [hdr % "train.py --file-list (mit Val)"], full)
    return 0


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--seed", type=int, nargs="+", default=[1, 2], choices=[1, 2])
    ap.add_argument("--full-window", action="store_true",
                    help="Listen des vollen Fensters (data/window_dagger_r1f_sN*.txt) statt der 500er-Listen")
    ap.add_argument("--dry-run", action="store_true", help="nur berichten, nichts schreiben")
    a = ap.parse_args(argv)
    pool = read_name_list(TRAIN_POOL_LIST)
    val = read_name_list(VAL_LIST)
    present = {n for n in os.listdir(a.data_dir) if n.endswith(".pkl")}
    rc = 0
    if a.full_window:
        return main_full_window(a, val, present)
    for s in a.seed:
        out_train = os.path.join(a.data_dir, f"window_dagger_r1_s{s}_train.txt")
        out_full = os.path.join(a.data_dir, f"window_dagger_r1_s{s}.txt")
        try:
            dagger = find_dagger_files(present, s)
            train, full = build_lists(dagger, val, pool, s, present)
            for p in (out_train, out_full):
                if os.path.exists(p) and not a.dry_run:
                    raise ListError(f"liegt schon: {p} (nicht ueberschreiben, melden)")
        except ListError as e:
            print(f"{'WARNUNG' if a.dry_run else 'ABBRUCH'}: {e}", flush=True)
            if not a.dry_run:
                return 2
            continue
        print(f"Seed {s}: {len(dagger)} DAgger + {len(train) - len(dagger)} Fenster = {len(train)} Trainingsdateien "
              f"({100 * len(dagger) / len(train):.0f} Prozent DAgger), plus {len(full) - len(train)} Val = {len(full)} "
              f"-> {out_train}, {out_full}", flush=True)
        if not a.dry_run:
            _write(out_train, _header("Trainingsfenster (ohne Val)", s), train)
            _write(out_full, _header("train.py --file-list (Training + Val)", s), full)
    return rc


if __name__ == "__main__":
    sys.exit(main())
