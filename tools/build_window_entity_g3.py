# -*- coding: utf-8 -*-
"""tools/build_window_entity_g3.py -- Fensterlisten des g3-Trainings (Plan T) bauen.

Quellen der Mengen:
  * evaluations/PREREG_entity_g3_window.md par.13 (Fenster 52.000 Partien, Aufteilung nach Erzeugern),
  * evaluations/PREREG_entity_g3_experiment_plan.md par.3 (Faktor A: 26.000 ist Teilmenge von 52.000),
    par.8 Nr. 5 (eigener g3-Val-Satz), par.10.2 E4 (50 Dateien je Erzeuger-Seed aus der Teilmenge,
    fester Seed), par.10.3 Phase 1 (TEILMENGE 26.000 = je Klasse die ersten games/2 Partien).
  * games je Klasse stehen im Erzeugungsrezept models/entity_g3_generation.recipe.json (Feld
    `games` und `version` je Klasse, `per_file` in `common`); sie werden von dort GELESEN, nicht
    hier wiederholt.

Dateimaschinerie: eine Partie-Datei heisst selfplay_<Klasse>_<Datum>_<Zeit>_g<N>.pkl, N zaehlt die
Partien des LAUFS (self_play.py:1438, :1495-1505); mit per_file 10 gibt es je Klasse genau die
Dateien g10, g20, ..., g<games>. Vollstaendig ist eine Klasse, wenn genau diese Menge da ist (keine
Luecke, keine Doppelung, kein Ueberhang). Nur Dateien ab MIN_STAMP zaehlen: aeltere Dateien mit
gleichem Klassen-Praefix sind Probe-Laeufe und bleiben draussen (sie werden gemeldet).

Teilmenge 26.000 = je Klasse die Dateien mit g-Suffix <= games/2 (Erzeugungsreihenfolge, vor der
Erzeugung festgelegt, keine Auswahl).

Val-Satz (E4): je Erzeuger-Seed (g2-b90s1 / g2-b90s2, die Klassen policy, dice-v2-r1, excursion)
50 Dateien, gezogen mit random.Random(VAL_SEED).sample aus der Teilmenge 26.000 dieses Seeds. Die
Ziehung laeuft ueber die THEORETISCHE Menge (Klasse, g-Suffix), nicht ueber vorhandene Dateien: sie
steht damit schon vor Ende der Erzeugung fest und aendert sich nicht, wenn Dateien dazukommen.

Bauform fuer train.py (wie g2, `models/entity_g2_train.recipe.json`): train.py kennt KEINE Val-Liste,
es zieht den Val-Split selbst aus der --file-list. Darum gibt es zwei Arten Listen:
  window_entity_g3_{26k,52k}.txt        ganzes Fenster INKLUSIVE Val-Dateien (train.py --file-list)
  window_entity_g3_{26k,52k}_train.txt  Fenster OHNE Val (Cache-Fuegen, round_block_probe --train-list)
  window_entity_g3_val.txt              die 100 Val-Dateien (round_block_probe --val-list)
Damit der Split von train.py GENAU diese Dateien trifft, setzt das Rezept MOSAIC_VAL_POOL auf einen
Regex, der nur die 100 Val-Dateien trifft, und val_frac so, dass round(Dateien * val_frac) = 100 ist
(`--check` rechnet beides und vergleicht mit dem Rezept models/entity_g3_train.recipe.json).

Aufruf (aus dem Projektordner):
    python -X utf8 tools/build_window_entity_g3.py --check          # nur zaehlen, nichts schreiben
    python -X utf8 tools/build_window_entity_g3.py                  # Endlisten, nur wenn ALLES vollstaendig
    python -X utf8 tools/build_window_entity_g3.py --available-out logs/g3_available.txt
        # Teilliste fuer den Block-Bau: die Fenster-Dateien aller schon VOLLSTAENDIGEN Klassen
"""
import argparse
import json
import os
import time
import random
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT_DATA_DIR = os.path.join(ROOT, "data")
GENERATION_RECIPE = os.path.join(ROOT, "models", "entity_g3_generation.recipe.json")
TRAIN_RECIPE = os.path.join(ROOT, "models", "entity_g3_train.recipe.json")

# Probe-Dateien mit gleichem Klassen-Praefix liegen davor; die Erzeugung der Hauptmaschine begann
# 2026-12-11 22:48, die der zweiten Maschine (s2-policy) um 16:09. Auftrag des Nutzers: ab 15:00.
MIN_STAMP = "20261211_1500"

# Ziehung des Val-Satzes (E4: "per festem Seed gezogen"). Der Wert ist vom Bauer gesetzt (Datum der
# Entscheidung E4), nicht vom Nutzer vorgegeben: OFFENE FRAGE im Bericht.
VAL_SEED = 20261211
VAL_PER_GENERATOR_SEED = 50

# Klassen-Praefixe in fester Reihenfolge (Reihenfolge geht in die Val-Ziehung ein).
# (Praefix, Erzeuger-Seed oder None, Maschine)
CLASSES = [
    ("g1-b58-g3-excursion", None, "Hauptmaschine"),
    ("g1-b58-g3-policy", None, "Hauptmaschine"),
    ("g2-b90s1-dice-v2-r1", 1, "Hauptmaschine"),
    ("g2-b90s1-excursion", 1, "Hauptmaschine"),
    ("g2-b90s1-policy", 1, "Hauptmaschine"),
    ("g2-b90s2-dice-v2-r1", 2, "zweite Maschine"),
    ("g2-b90s2-excursion", 2, "zweite Maschine"),
    ("g2-b90s2-policy", 2, "zweite Maschine"),
    ("v35-b16-g3-excursion", None, "zweite Maschine"),
]

# Soll der Fenstergroessen (Dateien): 52.000 bzw. 26.000 Partien zu 10 je Datei.
EXPECTED_FILES_52K = 5200
EXPECTED_FILES_26K = 2600

FILE_RX = re.compile(r"^selfplay_(?P<prefix>.+)_(?P<stamp>\d{8}_\d{4})_g(?P<game>\d+)\.pkl$")


def load_class_games(recipe_path: str) -> tuple[dict, int]:
    """games je Klassen-Praefix (Feld `version`) und per_file aus dem Erzeugungsrezept."""
    with open(recipe_path, encoding="utf-8") as fh:
        recipe = json.load(fh)
    per_file = int(recipe["common"]["per_file"])
    games = {}
    for cls in recipe["classes"].values():
        games[cls["version"]] = int(cls["games"])
    return games, per_file


def scan(data_dir: str) -> dict:
    """prefix -> Liste (stamp, game, name) aller Dateien der Klassen aus CLASSES."""
    wanted = {p for p, _, _ in CLASSES}
    by_prefix: dict[str, list] = {p: [] for p in wanted}
    for name in os.listdir(data_dir):
        m = FILE_RX.match(name)
        if m and m.group("prefix") in wanted:
            by_prefix[m.group("prefix")].append((m.group("stamp"), int(m.group("game")), name))
    return by_prefix


def val_selection(games: dict, per_file: int) -> dict:
    """Val-Ziehung je Erzeuger-Seed: {prefix: sortierte g-Suffixe}. Ohne Daten rechenbar."""
    chosen: dict[str, list] = {}
    for gen_seed in (1, 2):
        frame = []
        for prefix, seed, _ in CLASSES:
            if seed != gen_seed:
                continue
            half = games[prefix] // 2
            frame.extend((prefix, g) for g in range(per_file, half + 1, per_file))
        picked = random.Random(VAL_SEED + gen_seed).sample(frame, VAL_PER_GENERATOR_SEED)
        for prefix, g in picked:
            chosen.setdefault(prefix, []).append(g)
    return {p: sorted(gs) for p, gs in chosen.items()}


def val_pool_regex(selection: dict) -> str:
    """Regex fuer MOSAIC_VAL_POOL, der genau die Val-Dateien trifft (Basename, re.search)."""
    parts = []
    for prefix, _, _ in CLASSES:
        gs = selection.get(prefix)
        if gs:
            parts.append(rf"{re.escape(prefix)}_\d{{8}}_\d{{4}}_g(?:{'|'.join(str(g) for g in gs)})")
    return r"^selfplay_(?:" + "|".join(parts) + r")\.pkl$"


def val_frac_for(n_files: int, n_val: int) -> float:
    """Kleinster vierstelliger val_frac mit round(n_files * val_frac) == n_val (wie train.py)."""
    vf = round(n_val / n_files, 4)
    if max(1, round(n_files * vf)) != n_val:
        raise SystemExit(f"FEHLER: kein vierstelliger val_frac fuer {n_files} Dateien und {n_val} Val-Dateien")
    return vf


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--check", action="store_true", help="nur zaehlen und pruefen, keine Datei schreiben")
    ap.add_argument("--available-out", default=None,
                    help="Teilliste fuer den Block-Bau waehrend der Erzeugung: die Fenster-Dateien der "
                         "schon VOLLSTAENDIGEN Klassen (alle games, nicht nur die Teilmenge), keine "
                         "Gesamtpruefung, keine Val-Trennung")
    ap.add_argument("--subset-only", action="store_true",
                    help="nur Teilmenge 26.000 und Val-Satz schreiben, sobald je Klasse die erste Haelfte "
                         "(g-Suffix <= games/2) vollstaendig und mindestens --min-age-s alt ist (Start von "
                         "g3-b01 vor dem Ende der Erzeugung, Nutzer 2026-12-12)")
    ap.add_argument("--min-age-s", type=float, default=180.0,
                    help="Mindestalter jeder Teilmengen-Datei in Sekunden (laufende Erzeugung)")
    ap.add_argument("--data-dir", default=DEFAULT_DATA_DIR)
    ap.add_argument("--generation-recipe", default=GENERATION_RECIPE)
    ap.add_argument("--train-recipe", default=TRAIN_RECIPE)
    args = ap.parse_args()

    games, per_file = load_class_games(args.generation_recipe)
    missing_cls = [p for p, _, _ in CLASSES if p not in games]
    if missing_cls:
        print(f"FEHLER: Klassen ohne Eintrag im Erzeugungsrezept: {missing_cls}")
        return 1
    by_prefix = scan(args.data_dir)

    problems: list[str] = []    # Abweichungen, die kein Warten behebt
    incomplete: list[str] = []  # nur "noch nicht fertig"
    window: list[str] = []      # alle Fenster-Dateien (52k)
    subset: list[str] = []      # Teilmenge 26k
    available: list[str] = []   # Dateien der vollstaendigen Klassen
    complete_classes = 0
    half_complete_classes = 0
    half_subset: list[str] = []  # Teilmenge aus den ersten Haelften (auch bei laufender Klasse)
    now = time.time()
    print(f"{'Klasse':<24} {'Maschine':<15} {'Soll':>5} {'Da':>5} {'Fehlt':>5} {'aelter':>6}  Stand")
    for prefix, _, machine in CLASSES:
        expected_files = games[prefix] // per_file
        entries = [e for e in by_prefix[prefix] if e[0] >= MIN_STAMP]
        older = len(by_prefix[prefix]) - len(entries)
        by_game: dict[int, list] = {}
        for stamp, game, name in entries:
            by_game.setdefault(game, []).append(name)
        dup = {g: ns for g, ns in by_game.items() if len(ns) > 1}
        expected = set(range(per_file, games[prefix] + 1, per_file))
        have = set(by_game)
        missing = sorted(expected - have)
        extra = sorted(have - expected)
        # Ueberschuss hinter der Sollzahl (z.B. g7002 bei 7000 Partien: der Lauf
        # hat zwei Partien mehr geliefert) geht in kein Fenster und blockt
        # nichts; jede andere Abweichung vom Raster bleibt ein Befund.
        surplus = [g for g in extra if g > games[prefix]]
        extra = [g for g in extra if g <= games[prefix]]
        complete = not missing and not extra and not dup
        if dup:
            problems.append(f"{prefix}: doppelte g-Suffixe {sorted(dup)[:5]} (Lauf unterbrochen und neu gestartet?)")
        if extra:
            problems.append(f"{prefix}: g-Suffixe neben dem Raster 1..{games[prefix]}: {extra[:5]}")
        if surplus:
            print(f"HINWEIS {prefix}: Ueberschuss hinter der Sollzahl {games[prefix]} bleibt aussen vor: {surplus[:5]}")
        if complete:
            complete_classes += 1
            state = "vollstaendig"
        else:
            state = "UNVOLLSTAENDIG" if have else "noch keine Datei"
            incomplete.append(f"{prefix}: {len(have)} von {expected_files} Dateien (fehlen {len(missing)})")
        print(f"{prefix:<24} {machine:<15} {expected_files:>5} {len(have):>5} {len(missing):>5} {older:>6}  {state}")
        names = {g: ns[0] for g, ns in by_game.items()}
        half = games[prefix] // 2
        expected_half = {g for g in expected if g <= half}
        half_ok = expected_half <= have and not any(g in dup for g in expected_half) and all(
            now - os.path.getmtime(os.path.join(args.data_dir, names[g])) >= args.min_age_s for g in expected_half)
        if half_ok:
            half_complete_classes += 1
            half_subset.extend(names[g] for g in sorted(expected_half))
        if complete:
            available.extend(sorted(names.values()))
            window.extend(names[g] for g in sorted(expected))
            subset.extend(names[g] for g in sorted(expected) if g <= half)

    # Val-Ziehung (ohne Daten rechenbar) und Abgleich mit dem Trainingsrezept
    selection = val_selection(games, per_file)
    n_val = sum(len(v) for v in selection.values())
    regex = val_pool_regex(selection)
    vf52 = val_frac_for(EXPECTED_FILES_52K, n_val)
    vf26 = val_frac_for(EXPECTED_FILES_26K, n_val)
    print(f"Val-Ziehung: {n_val} Dateien (Seed {VAL_SEED}+Erzeuger-Seed), je Klasse: "
          + ", ".join(f"{p} {len(v)}" for p, v in sorted(selection.items())))
    print(f"val_frac 52k {vf52}, 26k {vf26}; MOSAIC_VAL_POOL {len(regex)} Zeichen")
    if os.path.exists(args.train_recipe):
        with open(args.train_recipe, encoding="utf-8") as fh:
            tr = json.load(fh)
        rec_pool = tr.get("env", {}).get("MOSAIC_VAL_POOL")
        if rec_pool != regex:
            problems.append(f"Rezept {os.path.relpath(args.train_recipe, ROOT)}: MOSAIC_VAL_POOL weicht von der Ziehung ab")
        for cname, cls in tr.get("classes", {}).items():
            want = vf52 if "52k" in cls.get("file_list", "") else vf26
            if abs(float(cls.get("val_frac", -1)) - want) > 1e-12:
                problems.append(f"Rezept Klasse {cname}: val_frac {cls.get('val_frac')} statt {want}")
        print(f"Rezept-Abgleich: {os.path.relpath(args.train_recipe, ROOT)} geprueft")
    else:
        print("Rezept-Abgleich: Trainingsrezept fehlt, uebersprungen")

    if args.available_out:
        with open(args.available_out, "w", encoding="utf-8", newline="\n") as fh:
            fh.write("# Teilliste des g3-Fensters (nur vollstaendige Klassen) fuer den Block-Bau, "
                     "tools/build_window_entity_g3.py --available-out\n")
            for name in available:
                fh.write(name + "\n")
        print(f"Teilliste geschrieben: {args.available_out} ({len(available)} Dateien)")
        return 0

    if args.subset_only:
        print(f"Teilmenge: {half_complete_classes} von {len(CLASSES)} Klassen mit vollstaendiger erster Haelfte")
        return write_subset_only(args, half_complete_classes, half_subset, by_prefix, selection, n_val, problems)

    all_done = complete_classes == len(CLASSES)
    if not all_done:
        print(f"UNVOLLSTAENDIG: {complete_classes} von {len(CLASSES)} Klassen vollstaendig, "
              f"keine Endlisten geschrieben. Es fehlt:")
        for p in incomplete:
            print(f"  - {p}")
    if all_done:
        if len(window) != EXPECTED_FILES_52K or len(subset) != EXPECTED_FILES_26K:
            problems.append(f"Fenster {len(window)} / Teilmenge {len(subset)} Dateien, "
                            f"erwartet {EXPECTED_FILES_52K} / {EXPECTED_FILES_26K}")
        # Val-Dateien aufloesen (g-Suffix je Klasse -> Dateiname)
        name_of = {}
        for prefix, _, _ in CLASSES:
            for stamp, game, name in by_prefix[prefix]:
                if stamp >= MIN_STAMP:
                    name_of[(prefix, game)] = name
        val_names = sorted(name_of[(p, g)] for p, gs in selection.items() for g in gs)
        if len(val_names) != n_val or not set(val_names) <= set(subset):
            problems.append("Val-Dateien nicht vollstaendig in der Teilmenge 26.000")
        val_set = set(val_names)
        train52 = [n for n in window if n not in val_set]
        train26 = [n for n in subset if n not in val_set]
        print(f"Fenster 52k {len(window)} (ohne Val {len(train52)}), Teilmenge 26k {len(subset)} "
              f"(ohne Val {len(train26)}), Val {len(val_names)}")
    if problems:
        print("BEFUND (Abweichung, Warten behebt sie nicht):")
        for p in problems:
            print(f"  - {p}")
    if args.check:
        print("--check: nichts geschrieben.")
        return 1 if problems else 0
    if not all_done or problems:
        return 1

    header = (
        "# Entity-g3-Fenster (evaluations/PREREG_entity_g3_window.md par.13, PREREG_entity_g3_experiment_plan.md "
        "par.3 und par.10), gebaut mit tools/build_window_entity_g3.py; Dateien ab Zeitstempel {stamp}. {what}"
    )
    out = {
        "window_entity_g3_52k.txt": (sorted(window), "Ganzes Fenster, 5.200 Dateien, INKLUSIVE der 100 Val-Dateien (train.py --file-list)."),
        "window_entity_g3_26k.txt": (sorted(subset), "Teilmenge 26.000 (je Klasse g-Suffix <= games/2), INKLUSIVE der 100 Val-Dateien (train.py --file-list)."),
        "window_entity_g3_52k_train.txt": (sorted(train52), "Fenster 52.000 OHNE Val (Cache-Fuegen, round_block_probe --train-list)."),
        "window_entity_g3_26k_train.txt": (sorted(train26), "Teilmenge 26.000 OHNE Val (Cache-Fuegen, round_block_probe --train-list)."),
        "window_entity_g3_val.txt": (val_names, f"Val-Satz, 50 Dateien je Erzeuger-Seed aus der Teilmenge 26.000, random.Random({VAL_SEED}+Seed).sample (round_block_probe --val-list)."),
    }
    for fname, (names, what) in out.items():
        path = os.path.join(args.data_dir, fname)
        with open(path, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(header.format(stamp=MIN_STAMP, what=what) + "\n")
            for name in names:
                fh.write(name + "\n")
        print(f"geschrieben: data/{fname} ({len(names)} Dateien)")
    return 0


def write_subset_only(args, half_complete_classes, subset, by_prefix, selection, n_val, problems) -> int:
    """Schreibt nur die Teilmengen- und Val-Listen (Modus --subset-only); gleiche Bauform wie der Endlauf."""
    if half_complete_classes != len(CLASSES):
        print("Teilmenge noch nicht vollstaendig, nichts geschrieben.")
        return 1
    if len(subset) != EXPECTED_FILES_26K:
        problems.append(f"Teilmenge {len(subset)} Dateien, erwartet {EXPECTED_FILES_26K}")
    name_of = {}
    for prefix, _, _ in CLASSES:
        for stamp, game, name in by_prefix[prefix]:
            if stamp >= MIN_STAMP:
                name_of[(prefix, game)] = name
    val_names = sorted(name_of[(p, g)] for p, gs in selection.items() for g in gs)
    if len(val_names) != n_val or not set(val_names) <= set(subset):
        problems.append("Val-Dateien nicht vollstaendig in der Teilmenge 26.000")
    if problems:
        print("BEFUND (Abweichung, Warten behebt sie nicht):")
        for p in problems:
            print(f"  - {p}")
        return 1
    if args.check:
        print("--check: nichts geschrieben.")
        return 0
    val_set = set(val_names)
    train26 = [n for n in subset if n not in val_set]
    header = (
        "# Entity-g3-Fenster (evaluations/PREREG_entity_g3_window.md par.13, PREREG_entity_g3_experiment_plan.md "
        "par.3 und par.10), gebaut mit tools/build_window_entity_g3.py --subset-only; Dateien ab Zeitstempel {stamp}. {what}"
    )
    out = {
        "window_entity_g3_26k.txt": (sorted(subset), "Teilmenge 26.000 (je Klasse g-Suffix <= games/2), INKLUSIVE der 100 Val-Dateien (train.py --file-list)."),
        "window_entity_g3_26k_train.txt": (sorted(train26), "Teilmenge 26.000 OHNE Val (Cache-Fuegen, round_block_probe --train-list)."),
        "window_entity_g3_val.txt": (val_names, f"Val-Satz, 50 Dateien je Erzeuger-Seed aus der Teilmenge 26.000, random.Random({VAL_SEED}+Seed).sample (round_block_probe --val-list)."),
    }
    for fname, (names, what) in out.items():
        path = os.path.join(args.data_dir, fname)
        with open(path, "w", encoding="utf-8", newline="\n") as fh:
            fh.write(header.format(stamp=MIN_STAMP, what=what) + "\n")
            for name in names:
                fh.write(name + "\n")
        print(f"geschrieben: data/{fname} ({len(names)} Dateien)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
