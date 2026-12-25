# -*- coding: utf-8 -*-
"""tools/build_window_entity_g4.py -- Fensterlisten des g4-Trainings bauen.

Quellen der Mengen (evaluations/PREREG_entity_g4_experiment_plan.md):
  * Fenstertabelle "Groesse ... Val" (52.000 Partien: 40.000 vom Erzeuger g3-b31, 12.000 Altbestand),
  * Punkt "Altbestand: welche Klassen" (Nutzer 2026-12-19: g2-b90 8.000, g1-b58 4.000, kein Tessa-Anteil; Arten
    nach dem VORSCHLAG dort, Nutzer 2026-12-20 "Ja, wie vorgeschlagen"),
  * Erzeuger-Mengen aus dem Erzeugungsrezept models/entity_g4_generation.recipe.json (Felder `games`, `version`,
    `per_file`; GELESEN, nicht wiederholt).

ALTBESTAND: ganze Dateien, die im g3-Fenster (data/window_entity_g3_52k.txt) standen und NICHT im g3-Val-Satz
(data/window_entity_g3_val.txt bleibt fester Vergleichssatz ueber die Generationen). Je Klasse die ersten N Dateien in
Erzeugungsreihenfolge (g-Suffix aufsteigend): keine Auswahl, vor dem Bau festgelegt, wie die g3-Teilmenge 26.000.

ERZEUGER-TEIL: je Klasse die ersten games/per_file Dateien ab MIN_STAMP in Erzeugungsreihenfolge (Zeitstempel, dann
g-Suffix). Die Stelle in dieser Reihenfolge ist die laufende Nummer (Stelle k = Partien bis 10k), NICHT der g-Suffix: ein
fortgesetzter Lauf beginnt wieder bei g10 (Seed 1 policy ab 2026-12-21 13:43), Suffixe kommen also doppelt vor. Dateien
ueber die Sollzahl hinaus (Ausflug: 704 statt 700) bleiben draussen, damit das Fenster 52.000 Partien hat; sie werden
gemeldet. Zu wenige Dateien = unvollstaendig. Val: je Erzeuger-Seed 50 Dateien, gezogen mit
random.Random(VAL_SEED + Seed).sample aus der theoretischen ersten Haelfte des Seeds (steht vor Ende der Erzeugung
fest). VAL_SEED ist vom Bauer gesetzt (Datum des Entscheids), OFFENE FRAGE im Bericht.

HALBES FENSTER (Zelle g4-b14, Dosisstufe D26, par.11d Nr. 10): je Klasse, Erzeuger wie Altbestand, die erste Haelfte der
Dateien in derselben Reihenfolge; die Mischung bleibt gleich. Alle Val-Dateien liegen in den ersten Haelften.

Aufruf (aus dem Projektordner):
    python -X utf8 tools/build_window_entity_g4.py --legacy-out data/window_entity_g4_legacy.txt
        # nur der Altbestand (geht schon vor der Erzeugung)
    python -X utf8 tools/build_window_entity_g4.py --check
        # zaehlt Erzeuger-Teil und Altbestand, schreibt nichts
    python -X utf8 tools/build_window_entity_g4.py
        # Endlisten window_entity_g4_52k.txt (mit Val), _52k_train.txt (ohne), _val.txt, dazu _26k.txt und
        # _26k_train.txt (halbes Fenster); nur wenn ALLES vollstaendig
    python -X utf8 tools/build_window_entity_g4.py --replace-seed1-with data/compare_g4_nost --out-stem window_entity_g4_nost
        # Ersatz-Fenster der Zellen g4-b08/b09 (par.12h): alle Trainingsdateien von g3-b31s1 raus, der Vergleichskorpus
        # rein; Erzeuger-Seed 2, Altbestand und der Val-Satz (g4-Form) bleiben. Setzt die Endlisten voraus.
    python -X utf8 tools/build_window_entity_g4.py --replace-class g3-b31s1-policy-nost --with data/compare_g4_nost_redraw
        --base-stem window_entity_g4_nost --out-stem window_entity_g4_redraw
        # Fenster der Zelle g4-b18 (par.12e): nur EINE Klasse des Fensters von g4-b08 wird ersetzt
"""
import argparse
import json
import os
import random
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATA_DIR = os.path.join(ROOT, "data")
GENERATION_RECIPE = os.path.join(ROOT, "models", "entity_g4_generation.recipe.json")
G3_WINDOW = os.path.join(DATA_DIR, "window_entity_g3_52k.txt")
G3_VAL = os.path.join(DATA_DIR, "window_entity_g3_val.txt")
MIN_STAMP = "20261220_2000"  # nach den Probe-Chunks (letzte Probe-Datei 2026-12-20 16:54, eigener Ordner)
VAL_SEED = 20261220
VAL_PER_GENERATOR_SEED = 50
# Altbestand: Klasse -> Partien (Plan, Punkt "Altbestand: welche Klassen")
LEGACY_GAMES = {
    "g2-b90s1-policy": 2200, "g2-b90s1-excursion": 1400, "g2-b90s1-dice-v2-r1": 400,
    "g2-b90s2-policy": 2200, "g2-b90s2-excursion": 1400, "g2-b90s2-dice-v2-r1": 400,
    "g1-b58-g3-policy": 2000, "g1-b58-g3-excursion": 2000,
}
FILE_RX = re.compile(r"^selfplay_(?P<prefix>.+)_(?P<stamp>\d{8}_\d{4})_g(?P<game>\d+)\.pkl$")


def read_list(path: str) -> list[str]:
    with open(path, encoding="utf-8") as fh:
        return [ln.strip() for ln in fh if ln.strip() and not ln.lstrip().startswith("#")]


def legacy_selection(per_file: int) -> tuple[list[str], dict]:
    g3 = read_list(G3_WINDOW)
    val = set(read_list(G3_VAL))
    by_prefix: dict[str, list] = {p: [] for p in LEGACY_GAMES}
    for name in g3:
        m = FILE_RX.match(name)
        if m and m.group("prefix") in by_prefix and name not in val:
            by_prefix[m.group("prefix")].append((int(m.group("game")), m.group("stamp"), name))
    out, report = [], {}
    for prefix, games in LEGACY_GAMES.items():
        need = games // per_file
        have = sorted(by_prefix[prefix])
        if len(have) < need:
            raise SystemExit(f"FEHLER: {prefix} hat nur {len(have)} Dateien ausserhalb des g3-Val-Satzes, gebraucht {need}")
        picked = [n for _, _, n in have[:need]]
        for n in picked:
            if not os.path.exists(os.path.join(DATA_DIR, n)):
                raise SystemExit(f"FEHLER: {n} steht im g3-Fenster, fehlt aber in data/")
        out.extend(picked)
        report[prefix] = {"dateien": need, "verfuegbar": len(have), "letztes_g": have[need - 1][0]}
    return out, report


def generator_classes() -> tuple[dict, int]:
    with open(GENERATION_RECIPE, encoding="utf-8") as fh:
        r = json.load(fh)
    per_file = int(r["common"]["per_file"])
    games = {}
    for key, c in r["classes"].items():
        if key.startswith(("probe-", "bitcheck-")):  # Mess-Klassen, schreiben nicht ins Fenster
            continue
        games[c["version"]] = int(c["games"])
    return games, per_file


def generator_scan(games: dict, per_file: int, names: list[str] | None = None) -> tuple[dict, list, list]:
    """Je Klasse [(laufende Nummer in Partien, Datei)], dazu Maengel und Hinweise (ueberzaehlige Dateien)."""
    raw: dict[str, list] = {p: [] for p in games}
    for name in os.listdir(DATA_DIR) if names is None else names:
        m = FILE_RX.match(name)
        if m and m.group("prefix") in raw and m.group("stamp") >= MIN_STAMP:
            raw[m.group("prefix")].append((m.group("stamp"), int(m.group("game")), name))
    found, problems, notes = {}, [], []
    for p, g in games.items():
        want = g // per_file
        ordered = sorted(raw[p])
        found[p] = [((k + 1) * per_file, name) for k, (_, _, name) in enumerate(ordered[:want])]
        if len(ordered) < want:
            problems.append(f"{p}: {len(ordered)} von {want} Dateien")
        elif len(ordered) > want:
            notes.append(f"{p}: {len(ordered) - want} Dateien ueber der Sollzahl {want} bleiben draussen: "
                         + ", ".join(name for _, _, name in ordered[want:]))
    return found, problems, notes


def val_selection(games: dict, per_file: int) -> dict:
    chosen: dict[str, list] = {}
    for seed in (1, 2):
        frame = [(p, g) for p in sorted(games) if p.startswith(f"g3-b31s{seed}-")
                 for g in range(per_file, games[p] // 2 + 1, per_file)]
        for p, g in random.Random(VAL_SEED + seed).sample(frame, VAL_PER_GENERATOR_SEED):
            chosen.setdefault(p, []).append(g)
    return {p: sorted(v) for p, v in chosen.items()}


def half_window(games: dict, found: dict, legacy: list[str]) -> list[str]:
    """Je Klasse die erste Haelfte der Dateien, Reihenfolge wie im ganzen Fenster."""
    out = [n for p in sorted(games) for g, n in sorted(found[p]) if g <= games[p] // 2]
    by_prefix: dict[str, list] = {}
    for name in legacy:
        by_prefix.setdefault(FILE_RX.match(name).group("prefix"), []).append(name)
    for names in by_prefix.values():
        out.extend(names[:len(names) // 2])
    return out


def replacement_window(train: list[str], val: list[str], replacement: list[str],
                       drop_start: str = "selfplay_g3-b31s1-") -> list[str]:
    """Trainingsliste, in der alle Dateien mit Namensanfang `drop_start` durch `replacement` ersetzt sind (ohne Val)."""
    if not replacement:
        raise SystemExit("FEHLER: Ersatzkorpus ohne Partiedateien")
    kept = [n for n in train if not n.startswith(drop_start)]
    if len(kept) == len(train):
        raise SystemExit(f"FEHLER: keine Datei beginnt mit {drop_start}, nichts zu ersetzen")
    out = kept + sorted(replacement)
    if len(set(out)) != len(out) or set(out) & set(val):
        raise SystemExit("FEHLER: doppelte Dateien im Ersatz-Fenster oder Val-Dateien im Training")
    return out


def write_list(path: str, header: str, names: list[str]) -> None:
    with open(path, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(f"# {header}\n")
        for n in names:
            fh.write(n + "\n")
    print(f"-> {path}: {len(names)} Dateien", flush=True)


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--legacy-out", default=None)
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--replace-seed1-with", default=None, help="Ordner des Vergleichskorpus (par.12h)")
    ap.add_argument("--replace-class", default=None, help="Klasse, die im Fenster --base-stem ersetzt wird (par.12e)")
    ap.add_argument("--with", dest="replacement_dir", default=None, help="Ordner des Ersatzkorpus zu --replace-class")
    ap.add_argument("--base-stem", default="window_entity_g4_nost")
    ap.add_argument("--out-stem", default=None)
    a = ap.parse_args(argv)
    if a.replace_class:
        if not a.replacement_dir or not a.out_stem or a.out_stem == a.base_stem:
            ap.error("--replace-class braucht --with und einen eigenen --out-stem")
        val = read_list(os.path.join(DATA_DIR, "window_entity_g4_val.txt"))
        names = [n for n in os.listdir(a.replacement_dir) if FILE_RX.match(n)]
        train = replacement_window(read_list(os.path.join(DATA_DIR, a.base_stem + "_train.txt")), val, names,
                                   f"selfplay_{a.replace_class}_")
        head = f"Ersatz-Fenster (par.12e): Klasse {a.replace_class} aus {a.base_stem} durch {len(names)} Dateien ersetzt."
        write_list(os.path.join(DATA_DIR, a.out_stem + ".txt"), head + " Inklusive Val.", train + val)
        write_list(os.path.join(DATA_DIR, a.out_stem + "_train.txt"), head + " Ohne Val.", train)
        return 0
    if a.replace_seed1_with:
        val = read_list(os.path.join(DATA_DIR, "window_entity_g4_val.txt"))
        names = [n for n in os.listdir(a.replace_seed1_with) if FILE_RX.match(n)]
        train = replacement_window(read_list(os.path.join(DATA_DIR, "window_entity_g4_52k_train.txt")), val, names)
        a.out_stem = a.out_stem or "window_entity_g4_nost"
        head = f"Ersatz-Fenster (par.12h): Trainingsdateien von g3-b31s1 durch {len(names)} Dateien aus dem Vergleichskorpus ersetzt."
        write_list(os.path.join(DATA_DIR, a.out_stem + ".txt"), head + " Inklusive Val.", train + val)
        write_list(os.path.join(DATA_DIR, a.out_stem + "_train.txt"), head + " Ohne Val.", train)
        return 0
    games, per_file = generator_classes()
    legacy, rep = legacy_selection(per_file)
    for p, v in rep.items():
        print(f"Altbestand {p}: {v['dateien']} Dateien (von {v['verfuegbar']} ausserhalb g3-Val), bis g{v['letztes_g']}", flush=True)
    print(f"Altbestand gesamt: {len(legacy)} Dateien = {len(legacy) * per_file} Partien", flush=True)
    head = ("Entity-g4-Fenster (evaluations/PREREG_entity_g4_experiment_plan.md, Fenstertabelle und 'Altbestand: welche "
            "Klassen'), gebaut mit tools/build_window_entity_g4.py.")
    if a.legacy_out:
        write_list(a.legacy_out, head + " NUR Altbestand: je Klasse die ersten N Dateien des g3-Fensters ohne g3-Val.", legacy)
        return 0
    found, problems, notes = generator_scan(games, per_file)
    for n in notes:
        print("HINWEIS: " + n, flush=True)
    for p in problems:
        print("UNVOLLSTAENDIG: " + p, flush=True)
    if a.check or problems:
        return 0 if a.check else 2
    val_sel = val_selection(games, per_file)
    gen, val = [], []
    for p in sorted(games):
        for g, n in sorted(found[p]):
            gen.append(n)
            if g in val_sel.get(p, []):
                val.append(n)
    full = gen + legacy
    write_list(os.path.join(DATA_DIR, "window_entity_g4_52k.txt"), head + " Ganzes Fenster inklusive Val.", full)
    write_list(os.path.join(DATA_DIR, "window_entity_g4_52k_train.txt"), head + " Ohne Val.", [n for n in full if n not in set(val)])
    half = half_window(games, found, legacy)
    if not set(val) <= set(half) or len(half) * 2 != len(full):
        raise SystemExit(f"FEHLER: halbes Fenster mit {len(half)} von {len(full)} Dateien, Val enthalten: {set(val) <= set(half)}")
    write_list(os.path.join(DATA_DIR, "window_entity_g4_26k.txt"), head + " Halbes Fenster (D26) inklusive Val.", half)
    write_list(os.path.join(DATA_DIR, "window_entity_g4_26k_train.txt"), head + " Halbes Fenster (D26) ohne Val.",
               [n for n in half if n not in set(val)])
    write_list(os.path.join(DATA_DIR, "window_entity_g4_val.txt"), head + f" Val, {VAL_PER_GENERATOR_SEED} je Erzeuger-Seed, Random({VAL_SEED}+Seed).", val)
    return 0


if __name__ == "__main__":
    sys.exit(main())
