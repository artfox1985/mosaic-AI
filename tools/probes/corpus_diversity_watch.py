# -*- coding: utf-8 -*-
"""Vielfalt-Waechter je Generation, Groessen W1-W3 (PREREG_corpus_diversity_watch.md par.3-5). Liest nur Records, kein Netz.

GRUNDMENGE: je Gruppe (Generation x Erzeuger-Seed) die Dateien der Klasse policy des Generationsfensters, feste Stichprobe von
`--files` Dateien (Ziehung mit festem Seed), alle Partien darin. Intervalle: Datei-Bootstrap, 95 Prozent.

  W1  Entropie des Policy-Ziels, nats je Entscheid; Entscheide mit mindestens zwei Zieleintraegen und gueltigem Ziel, je Runde.
  W2  Entropie der Zielreihe (Strafleiste = -1, Musterreihen 0-5) der ersten zwei Steinzuege je Spieler, nats je Zug.
  W3a Anteil verschiedener Kuppelbretter beider Seiten am Rundenanfang, Feinheiten `slots` und `plates`
      (`generation_probe_report.canon_board`), je Runde 2-5; Anteil, abhaengig von n, darum je Gruppe gleich viele Partien (`--games`).
  W3b Entropie des Profils voller Spalten (welche der 6 Spalten 6 von 6 Feldern belegt) am letzten Record der Partie,
      nats je Brett. Am letzten Record kann die letzte Belegung der Runde 5 noch fehlen; das gilt fuer jede Generation gleich.

Aufruf: python -X utf8 -u tools/probes/corpus_diversity_watch.py --out evaluations/artifacts/corpus_diversity_watch_baseline.json
"""
from __future__ import annotations

import argparse
import json
import math
import random
import sys
import time
from collections import Counter, defaultdict
from pathlib import Path

_ROOT = Path(__file__).resolve().parent.parent.parent
for _p in (_ROOT, _ROOT / "engine" / "py", _ROOT / "tools", _ROOT / "tools" / "probes"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

from corpus_io import load_records  # noqa: E402
from generation_probe_report import canon_board  # noqa: E402
from runtime_block import laufzeit_block  # noqa: E402

PREREG = "evaluations/PREREG_corpus_diversity_watch.md"
# Gruppe -> (Fensterliste, Dateinamen-Praefix der eigenen Klasse policy)
GROUPS = {
    "g2": ("data/window_entity_g2.txt", "selfplay_g1-b58-policy_"),
    "g3-s1": ("data/window_entity_g3_52k.txt", "selfplay_g2-b90s1-policy_"),
    "g3-s2": ("data/window_entity_g3_52k.txt", "selfplay_g2-b90s2-policy_"),
    "g4-s1": ("data/window_entity_g4_52k.txt", "selfplay_g3-b31s1-policy_"),
    "g4-s2": ("data/window_entity_g4_52k.txt", "selfplay_g3-b31s2-policy_"),
}
BOOT = 1000


def entropy(counts) -> float:
    n = sum(counts)
    return -sum(c / n * math.log(c / n) for c in counts if c) if n else float("nan")


def entropy_of_probs(ps) -> float:
    s = sum(p for p in ps if p > 0)
    return -sum(p / s * math.log(p / s) for p in ps if p > 0) if s > 0 else float("nan")


def full_column_profile(player: dict) -> tuple:
    """6 Spalten des 6x6-Rasters; Slot (tr, tc), Feld si -> Spalte 2*tc + si%2 (Abbildung wie
    tools/probes/column_build_structural_probe.py, dort gegen die Engine geprueft)."""
    fill = [0] * 6
    for row in player.get("dome_grid") or []:
        for tc, slot in enumerate(row):
            if not slot:
                continue
            for si, sp in enumerate(slot.get("spaces", [])):
                if sp.get("filled") is not None:
                    fill[2 * tc + si % 2] += 1
    return tuple(int(f >= 6) for f in fill)


def game_stats(recs: list[dict]) -> dict:
    w1 = defaultdict(list)
    first_rows = defaultdict(list)
    boards = {}
    for r in recs:
        st = r.get("state") or {}
        rd = st.get("round")
        if rd is not None and rd not in boards:
            boards[rd] = (canon_board(st, "slots"), canon_board(st, "plates"))
        pol = r.get("policy") or []
        if len(pol) >= 2 and r.get("policy_target_valid", True) is not False:
            w1[rd].append(entropy_of_probs([max(0.0, e.get("prob", 0.0)) for e in pol]))
        pa = r.get("played_action")
        if pa and pa.get("type") == "stone" and len(first_rows[r["player"]]) < 2:
            first_rows[r["player"]].append(pa.get("row"))
    last = (recs[-1].get("state") or {}).get("players", [])
    return {"w1": dict(w1), "rows": [x for v in first_rows.values() for x in v], "boards": boards,
            "profiles": [full_column_profile(p) for p in last]}


def summarize(files: list[list[dict]]) -> dict:
    """files = Liste je Datei von game_stats-Eintraegen."""
    games = [g for f in files for g in f]
    w1 = {}
    for rd in range(1, 6):
        v = [e for g in games for e in g["w1"].get(rd, [])]
        w1[f"R{rd}"] = sum(v) / len(v) if v else float("nan")
    allw1 = [e for g in games for vs in g["w1"].values() for e in vs]
    w3a = {}
    for gi, grain in enumerate(("slots", "plates")):
        for rd in range(2, 6):
            b = [g["boards"][rd][gi] for g in games if rd in g["boards"]]
            w3a[f"{grain}.R{rd}"] = len(set(b)) / len(b) if b else float("nan")
    return {"w1_alle": sum(allw1) / len(allw1) if allw1 else float("nan"), "w1": w1,
            "w2": entropy(Counter(x for g in games for x in g["rows"]).values()), "w3a": w3a,
            "w3b": entropy(Counter(p for g in games for p in g["profiles"]).values())}


def flatten(d: dict, pre: str = "") -> dict:
    out = {}
    for k, v in d.items():
        if isinstance(v, dict):
            out.update(flatten(v, f"{pre}{k}."))
        else:
            out[f"{pre}{k}"] = v
    return out


# Lesung nach PREREG_corpus_diversity_watch.md par.5 und par.10: Groesse -> Schluessel, schlechte Richtung jeweils "faellt".
SIGN_KEYS = {"W1": ["w1_alle"], "W2": ["w2"], "W3a": [f"w3a_halb.slots.R{r}" for r in (2, 3, 4)], "W3b": ["w3b"]}


def signs(new: dict, old: dict) -> dict:
    """Je Groesse: Zeichen, wenn der Wert von `new` unter dem 95-Prozent-Intervall von `old` liegt. W3a zaehlt als Zeichen,
    wenn mindestens zwei der Runden 2-4 es zeigen."""
    out = {}
    for size, keys in SIGN_KEYS.items():
        hits = [k for k in keys if new["wert"][k] < old["ci95"][k][0]]
        out[size] = {"zeichen": len(hits) >= (2 if size == "W3a" else 1), "treffer": hits}
    return out


def compare(artifact_new: dict, artifact_old: dict, pairs: list[tuple[str, str]]) -> dict:
    """Zeichen je Seed-Paar; eine Groesse zaehlt nur, wenn ALLE Paare sie zeigen (par.5 Regel 1). Warnung nach Regel 2:
    W4 ist hier nicht gerechnet, also mindestens zwei Zeichen unter W1-W3, davon hoechstens eines W1."""
    per_pair = {f"{n}<-{o}": signs(artifact_new["gruppen"][n], artifact_old["gruppen"][o]) for n, o in pairs}
    joint = {size: all(v[size]["zeichen"] for v in per_pair.values()) for size in SIGN_KEYS}
    non_w1 = sum(joint[s] for s in ("W2", "W3a", "W3b"))
    warn = non_w1 >= 2 or (non_w1 >= 1 and joint["W1"])
    return {"je_paar": per_pair, "zeichen_in_allen_paaren": joint, "warnung_ohne_w4": warn}


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--files", type=int, default=200, help="Dateien je Gruppe (je 10 Partien)")
    ap.add_argument("--groups", help="Gruppen kommagetrennt; Default: die mit --group genannten, sonst g2 bis g4-s2")
    ap.add_argument("--w3a-files", type=int, default=20, help="Dateien je Teilstichprobe fuer W3a (gleich in allen Gruppen)")
    ap.add_argument("--group", action="append", default=[], metavar="NAME=FENSTER:PRAEFIX",
                    help="weitere Gruppe, z.B. g5-s1=data/window_entity_g5.txt:selfplay_g4-b01s1-policy_")
    ap.add_argument("--compare", help="Artefakt der Vorgeneration; dazu --pairs")
    ap.add_argument("--pairs", default="", help="NEU:ALT je Seed, kommagetrennt, z.B. g5-s1:g4-s1,g5-s2:g4-s2")
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)
    t0, c0 = time.monotonic(), time.process_time()
    result = {"prereg": PREREG, "grundmenge": "Klasse policy des Generationsfensters je Erzeuger-Seed, feste Dateistichprobe",
              "einheit": {"w1": "nats je Entscheid", "w2": "nats je Steinzug", "w3a": "Anteil distinkter Bretter",
                          "w3b": "nats je Brett"}, "bootstrap": BOOT, "gruppen": {}}
    n_games_total = 0
    for spec in args.group:
        name, rest = spec.split("=", 1)
        window, prefix = rest.rsplit(":", 1)
        GROUPS[name] = (window, prefix)
    if args.groups:
        names_run = [g.strip() for g in args.groups.split(",") if g.strip()]
    elif args.group:
        names_run = [spec.split("=", 1)[0] for spec in args.group]
    else:
        names_run = ["g2", "g3-s1", "g3-s2", "g4-s1", "g4-s2"]
    for name in names_run:
        window, prefix = GROUPS[name]
        lines = [ln.strip() for ln in open(_ROOT / window, encoding="utf-8") if ln.strip() and not ln.startswith("#")]
        listed = sorted({n for n in (ln.replace("\\", "/").split("/")[-1] for ln in lines) if n.startswith(prefix)})
        # Aeltere Korpora sind beim Generationswechsel teils geloescht: nur vorhandene Dateien, Zahl im Artefakt.
        names = [n for n in listed if (_ROOT / "data" / n).exists()]
        rng = random.Random(20261225)
        pick = sorted(rng.sample(names, min(args.files, len(names))))
        per_file = []
        for i, fn in enumerate(pick, 1):
            recs = load_records(str(_ROOT / "data" / fn))
            by_game = defaultdict(list)
            for r in recs:
                by_game[r["game_id"]].append(r)
            per_file.append([game_stats(g) for g in by_game.values()])
            if i % 20 == 0:
                print(f"{name}: {i}/{len(pick)} Dateien", flush=True)
        point = summarize(per_file)
        flat = flatten(point)
        boots = defaultdict(list)
        brng = random.Random(1)
        for _ in range(BOOT):
            sample = [per_file[brng.randrange(len(per_file))] for _ in per_file]
            for k, v in flatten(summarize(sample)).items():
                boots[k].append(v)
        # W3a haengt an n und an Dubletten: Ziehen mit Zuruecklegen wiederholt Dateien und senkt den Anteil kuenstlich.
        # Fuer W3a darum Teilstichproben von `--w3a-files` Dateien OHNE Zuruecklegen, in jeder Gruppe gleich viele,
        # damit der Anteil ueber Generationen vergleichbar ist (Wert = Mittel der Teilstichproben, Feld `w3a_halb`).
        half = min(args.w3a_files, len(per_file))
        for _ in range(BOOT):
            sub = brng.sample(per_file, half)
            for k, v in flatten(summarize(sub)).items():
                if k.startswith("w3a."):
                    boots["w3a_halb." + k[4:]].append(v)
        for k in [k for k in boots if k.startswith("w3a_halb.")]:
            flat[k] = sum(boots[k]) / len(boots[k])
        for k in [k for k in boots if k.startswith("w3a.")]:
            del boots[k]
        ci = {k: [sorted(v)[int(0.025 * len(v))], sorted(v)[int(0.975 * len(v)) - 1]] for k, v in boots.items()}
        n_games = sum(len(f) for f in per_file)
        n_games_total += n_games
        result["gruppen"][name] = {"dateien": len(pick), "dateien_im_fenster": len(listed), "dateien_vorhanden": len(names), "partien": n_games,
                                   "wert": flat, "ci95": ci}
        print(f"{name}: fertig, {n_games} Partien", flush=True)
    if args.compare:
        old = json.loads(Path(args.compare).read_text(encoding="utf-8"))
        pairs = [tuple(x.split(":")) for x in args.pairs.split(",") if x]
        result["vergleich"] = {"gegen": args.compare, **compare(result, old, pairs)}
        print(json.dumps(result["vergleich"], ensure_ascii=False), flush=True)
    result["laufzeit"] = laufzeit_block(t0, cpu_start=c0, threads=1, n_games=n_games_total)
    Path(args.out).write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding="utf-8")
    print(json.dumps({g: v["wert"] for g, v in result["gruppen"].items()}, ensure_ascii=False)[:3000], flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
