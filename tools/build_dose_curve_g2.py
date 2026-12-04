# -*- coding: utf-8 -*-
"""Dosispruefung g2 (PREREG_entity_g2_dose_curve.md par.7b, Ausfuehrung 2026-12-03): Listen und Traeger-Manifeste
der beiden Verdopplungskurven.

Nutzer 2026-12-03: *"setz die verdopplungskurve auf und starte"*, Policy-Dosis ueber Schwarm-Dateien als Traeger
("Policy-Dosis ueber Schwarm"), dann *"selbes spiel dann mit dem value kopf"*.

* Policy-Kurve: Fenster und Val-Split von g2-b01 unveraendert; zusaetzlich zu den Sockel-Traegern tragen
  verschachtelte Teilmengen der Schwarm-Dateien des Trainingsteils Policy (600, dann alle 2.000; die Stufe 2.000 ist "keine Maske", Nutzer 2026-12-03 "mach pdose2000").
  Ergebnis: Traeger-Manifeste data/policy_carrier_manifest_entity_g2_pdose<N>.json.
* Wert-Kurve: Traeger-Maske von g2-b01 unveraendert; das Fenster enthaelt alle Sockel-Dateien (inkl. der 40
  Val-Dateien) plus verschachtelte Teilmengen der Schwarm-Dateien (500, dann 1.000 von 2.000).
  Ergebnis: data/window_entity_g2_vdose<N>.txt. Die volle Stufe ist jeweils g2-b01 selbst (Epoche 2).

Teilmengen je Schwarm-Klasse anteilig (Anteil = Stufe / 2.000), verschachtelt: je Klasse EINE Reihenfolge per
random.Random(SEED).shuffle ueber die sortierten Dateinamen, Stufe = Praefix dieser Reihenfolge.
"""
import json
import os
import random
import sys
from collections import defaultdict

SEED = 20261203
WINDOW = "data/window_entity_g2.txt"
TRAIN = "data/window_entity_g2_train.txt"
BASE_MANIFEST = "data/policy_carrier_manifest_entity_g2.json"
POLICY_STAGES = (600, 2000)
VALUE_STAGES = (500, 1000)
SWARM_TOTAL = 2000


def read_names(path):
    return [os.path.basename(l.strip()) for l in open(path, encoding="utf-8")
            if l.strip() and not l.startswith("#")]


def swarm_class(name):
    """Schwarm-Klasse = Praefix bis vor den Zeitstempel; None fuer Sockel-Dateien (Policy-Klassen)."""
    stem = name[len("selfplay_"):]
    cls = stem.split("_")[0]
    return cls if "-value-" in cls else None


def nested_order(names):
    by_cls = defaultdict(list)
    for n in sorted(names):
        by_cls[swarm_class(n)].append(n)
    for cls in by_cls:
        random.Random(SEED).shuffle(by_cls[cls])
    return dict(by_cls)


def take(order, stage):
    out = []
    for cls, files in sorted(order.items()):
        k = round(len(files) * stage / SWARM_TOTAL)
        out += files[:k]
    if len(out) != stage:
        raise SystemExit(f"ABBRUCH: Stufe {stage} ergibt {len(out)} Dateien (Rundung je Klasse)")
    return sorted(out)


def main():
    window = read_names(WINDOW)
    train = read_names(TRAIN)
    swarm_train = [n for n in train if swarm_class(n)]
    swarm_window = [n for n in window if swarm_class(n)]
    sockel_window = [n for n in window if not swarm_class(n)]
    if len(swarm_train) != SWARM_TOTAL or sorted(swarm_window) != sorted(swarm_train):
        raise SystemExit(f"ABBRUCH: {len(swarm_train)} Schwarm-Dateien im Trainingsteil, erwartet {SWARM_TOTAL}, "
                         "und alle Schwarm-Dateien muessen im Trainingsteil liegen (Val nur aus dem Sockel)")
    order = nested_order(swarm_train)
    print({c: len(f) for c, f in order.items()})
    base = json.load(open(BASE_MANIFEST, encoding="utf-8"))
    for stage in POLICY_STAGES:
        m = dict(base)
        m["generator"] = f"tools/build_dose_curve_g2.py (Seed {SEED}), Policy-Kurve Stufe {stage}"
        m["design"] = (f"Dosispruefung PREREG_entity_g2_dose_curve.md par.7b: Traeger wie {BASE_MANIFEST} (Praefixe der "
                       f"Sockel) PLUS {stage} von {SWARM_TOTAL} Schwarm-Dateien des g2-Trainingsteils "
                       "(policy_carrier_files, anteilig je Klasse, verschachtelt).")
        m["policy_carrier_files"] = take(order, stage)
        path = f"data/policy_carrier_manifest_entity_g2_pdose{stage}.json"
        with open(path, "w", encoding="utf-8") as fh:
            json.dump(m, fh, indent=1, ensure_ascii=False)
            fh.write("\n")
        print(f"{path}: {len(m['policy_carrier_files'])} Schwarm-Traeger")
    for stage in VALUE_STAGES:
        files = sorted(sockel_window + take(order, stage))
        path = f"data/window_entity_g2_vdose{stage}.txt"
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(f"# Dosispruefung PREREG_entity_g2_dose_curve.md par.7b, Wert-Kurve: alle {len(sockel_window)} Sockel-"
                     f"Dateien des g2-Fensters plus {stage} von {SWARM_TOTAL} Schwarm-Dateien (anteilig je Klasse, "
                     f"verschachtelt, tools/build_dose_curve_g2.py Seed {SEED}). val_frac = 40/{len(files)}.\n")
            fh.writelines(f + "\n" for f in files)
        print(f"{path}: {len(files)} Dateien, val_frac {40 / len(files):.6f}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
