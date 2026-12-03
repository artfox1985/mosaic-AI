# -*- coding: utf-8 -*-
"""tools/build_window_entity_g2.py -- Fensterliste des g2-Trainings (Arm g2-b01) bauen.

Quelle der Mengen: evaluations/PREREG_entity_g2_window.md par.4 (ENTSCHIEDEN 2026-12-02, 26.000 Partien
mit Wertziel), par.5b (Arm g2-b01), par.6 (Validierung), par.8 Nr. 1 (DAgger bleibt draussen).

Das Fenster ist eine EXPLIZITE Dateiliste (train.py --file-list), kein Regex ueber data/: in data/ liegen
Klassen, die NICHT in g2-b01 gehoeren (Vergleichsklassen ohne Weg C fuer g2-b02, `value-plain` fuer
g2-b03/b04/b07, DAgger, die v34-Policy-Klassen, die unkorrigierten v34-Fassungen ohne -k12). Jede Klasse
hat eine feste Sollzahl an Dateien; weicht der Bestand ab, bricht das Werkzeug ab, statt still ein
anderes Fenster zu schreiben.

Aufruf (aus dem Projektordner, erst wenn alle Klassen vollstaendig in data/ liegen):
    python -X utf8 tools/build_window_entity_g2.py
    python -X utf8 tools/build_window_entity_g2.py --check     # nur zaehlen, nichts schreiben
"""
import argparse
import os
import random
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATA_DIR = os.path.join(ROOT, "data")
OUT_PATH = os.path.join(DATA_DIR, "window_entity_g2.txt")
G1_VAL_LIST = os.path.join(DATA_DIR, "window_entity_g1_k12_val.txt")

# Seed fuer die Teilmengen (v34-Schwarm: 4.000 von 8.000 Partien; Tessa-Sockel: 2.000 von 2.500).
V34_SUBSET_SEED = 20261203

# 26.000 Partien zu 10 je Datei (par.4). Tessa-Sockel 2.000 Partien (Nutzer 2026-12-03: "wir nehmen nur 2000
# tessa partien"): 200 der 250 Trainingsdateien, seed-gezogen wie die v34-Teilmenge.
EXPECTED_WINDOW_FILES = 2600

# (Dateipraefix ohne "_<Datum>_<Zeit>_g<N>.pkl", Sollzahl im Bestand, davon ins Fenster, Herkunft)
# Ins Fenster None = alle.
CLASSES = [
    # Erzeuger g1-b58, Sockel (Policy + Wert), Hauptmaschine
    ("selfplay_g1-b58-policy", 200, None, "Erzeuger Sockel"),
    ("selfplay_g1-b58-policy-dice-v2-r1", 200, None, "Erzeuger Sockel, Wuerfel R1"),
    # Erzeuger g1-b58, Schwarm (nur Wert), zweite Maschine
    ("selfplay_g1-b58-value-deviate", 400, None, "Erzeuger Schwarm"),
    # Der Lauf hat 4.040 statt 4.000 Partien geschrieben (Manifest manifest_g1-b58-value-excursion_20261203_005812.json,
    # laufzeit.partien 4040, cli_args.games 4000): 404 Dateien, ins Fenster die ersten 400 nach Partieindex (FIRST_BY_INDEX).
    ("selfplay_g1-b58-value-excursion", 404, 400, "Erzeuger Schwarm"),
    # Tessa (v35-b16): Sockel = Bestand aus dem g1-Fenster ohne die 150 Val-Dateien (Ausschluss unten)
    ("selfplay_v35-b16-policy-s400-k12", 400, 200, "Tessa Sockel (Bestand)"),
    # Tessa, Schwarm (nur Wert), zweite Maschine
    ("selfplay_v35-b16-value-deviate-s400", 400, None, "Tessa Schwarm"),
    ("selfplay_v35-b16-value-excursion-s400", 400, None, "Tessa Schwarm"),
    # v34-b01, Schwarm (nur Wert), korrigierte Fassung -k12, je die Haelfte (seed-gezogen)
    ("selfplay_v34-b01-value-deviate-s400-k12", 400, 200, "v34 Schwarm, aelteste Aera"),
    ("selfplay_v34-b01-value-excursion-s400-k12", 400, 200, "v34 Schwarm, aelteste Aera"),
]

# Klassen, deren Teilmenge die ersten N nach Partieindex (Suffix _g<N>) ist statt einer Seed-Ziehung: Ueberhang
# eines Laufs ueber die Sollzahl wird hinten abgeschnitten.
FIRST_BY_INDEX = {"selfplay_g1-b58-value-excursion"}
GAME_INDEX_RX = re.compile(r"_g(\d+)\.pkl$")

FILE_RX = re.compile(r"^(?P<prefix>selfplay_.+)_\d{8}_\d{4}_g\d+\.pkl$")


def read_list(path: str) -> list[str]:
    with open(path, encoding="utf-8") as fh:
        return [ln.strip() for ln in fh if ln.strip() and not ln.startswith("#")]


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--check", action="store_true", help="nur zaehlen und pruefen, keine Datei schreiben")
    ap.add_argument("--available-out", default=None,
                    help="Teilliste fuer den Block-Bau waehrend der Erzeugung (tools/build_cache_incremental.py "
                         "--file-list): nur die Klassen, die schon VOLLSTAENDIG in data/ liegen, mit derselben "
                         "Auswahl wie das Fenster; unvollstaendige Klassen werden ausgelassen, keine Gesamtpruefung")
    args = ap.parse_args()

    by_prefix: dict[str, list[str]] = {}
    for name in os.listdir(DATA_DIR):
        m = FILE_RX.match(name)
        if m:
            by_prefix.setdefault(m.group("prefix"), []).append(name)

    # Fester externer Val-Satz (par.6): die 150 Tessa-Val-Dateien des g1-Fensters bleiben AUSSERHALB.
    held_out = set(read_list(G1_VAL_LIST))
    if len(held_out) != 150:
        print(f"FEHLER: {G1_VAL_LIST} hat {len(held_out)} Eintraege, erwartet 150.")
        return 1

    window: list[str] = []
    available: list[str] = []
    problems: list[str] = []
    print(f"{'Klasse':<45} {'Bestand':>7} {'Soll':>5} {'Fenster':>7}  Herkunft")
    for prefix, expected, take, origin in CLASSES:
        files = sorted(by_prefix.get(prefix, []))
        if len(files) != expected:
            problems.append(f"{prefix}: {len(files)} Dateien, erwartet {expected}")
        picked = [f for f in files if f not in held_out]
        if take is not None and len(picked) >= take:
            if prefix in FIRST_BY_INDEX:
                picked = sorted(sorted(picked, key=lambda f: int(GAME_INDEX_RX.search(f).group(1)))[:take])
            else:
                picked = sorted(random.Random(V34_SUBSET_SEED).sample(picked, take))
        window.extend(picked)
        if len(files) == expected:
            available.extend(picked)
        print(f"{prefix:<45} {len(files):>7} {expected:>5} {len(picked):>7}  {origin}")

    if args.available_out:
        # Teilliste: Auswahl je Klasse identisch zum Fenster (gleiche Sortierung, gleicher Seed), weil die
        # Ziehung nur von der vollstaendigen Klasse abhaengt.
        with open(args.available_out, "w", encoding="utf-8", newline="\n") as fh:
            fh.write("# Teilliste des g2-Fensters (nur vollstaendige Klassen) fuer den Block-Bau, "
                     "tools/build_window_entity_g2.py --available-out\n")
            for name in available:
                fh.write(name + "\n")
        print(f"Teilliste geschrieben: {args.available_out} ({len(available)} Dateien)")
        return 0

    missing_val = sorted(held_out - set(by_prefix.get("selfplay_v35-b16-policy-s400-k12", [])))
    if missing_val:
        problems.append(f"{len(missing_val)} Val-Dateien des g1-Fensters fehlen in data/")
    if held_out & set(window):
        problems.append("Val-Datei im Fenster")

    print(f"Fenster: {len(window)} Dateien (Soll {EXPECTED_WINDOW_FILES}: 1.200 Erzeuger, 1.000 Tessa, 400 v34)")
    if len(window) != EXPECTED_WINDOW_FILES:
        problems.append(f"Fenster hat {len(window)} Dateien, erwartet {EXPECTED_WINDOW_FILES}")
    if problems:
        print("ABBRUCH, Bestand weicht ab:")
        for p in problems:
            print(f"  - {p}")
        return 1
    if args.check:
        print("--check: nichts geschrieben.")
        return 0

    header = (
        "# Entity-g2-Fenster fuer Arm g2-b01 (evaluations/PREREG_entity_g2_window.md par.4, par.5b, par.6), "
        "gebaut mit tools/build_window_entity_g2.py. Erzeuger g1-b58 Sockel 400 + Schwarm 800 Dateien, "
        "Tessa Sockel 200 von 250 (ohne die 150 Val-Dateien aus data/window_entity_g1_k12_val.txt) + Schwarm 800, "
        f"v34-b01 Schwarm 2 x 200 (-k12); Teilmengen je random.Random({V34_SUBSET_SEED}).sample. Nicht im Fenster: "
        "*-nodev (g2-b02), value-plain (g2-b03/b04/b07), g1k-dagger (par.8 Nr. 1), v34-Policy-Klassen, "
        "v34-Fassungen ohne -k12."
    )
    with open(OUT_PATH, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(header + "\n")
        for name in window:
            fh.write(name + "\n")
    print(f"geschrieben: {os.path.relpath(OUT_PATH, ROOT)} ({len(window)} Dateien)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
