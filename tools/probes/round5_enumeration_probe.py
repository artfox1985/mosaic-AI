# -*- coding: utf-8 -*-
"""SR5 Schritt 1 (offline): Runde-5-Tiling, Bestand gegen Abschluss-Aufzaehlung
(PREREG_entity_net_tiling.md par.4i-c Schritt 1 samt NACHTRAG 2026-12-11, Bauplan par.4i-f).

Liest aus einer Dateiliste des g3-Korpus (Self-Play-Records, `corpus_io.load_records`) alle
Tiling-Records der Runde 5 (`state.phase == "tiling"`, `state.round == 5`; je Record EIN
Tiling-Schritt eines Spielers, das Feld `player` nennt das Brett) und ruft je Record den Einstieg
`mosaic_rust.round5_enumeration_compare_from_json` (engine/src/lib.rs). Der Einstieg rechnet fuer die
Stellung: Wahl des Bestands (`best_first_step_round5`, Top-400) mit Endstand, Wahl der Aufzaehlung mit
Endstand (Deckel 20.000 Schritte / 512 Abschluesse), und dieselbe Aufzaehlung mit `--big-factor`-fachen
Deckeln.

Berichtet (JEDE Zahl mit n, Grundmenge, Einheit; CLAUDE.md Zusatz 2):
* Anteil vollstaendiger Aufzaehlungen, Anteil gerissener Budgets (Schritte bzw. Abschluesse);
* Anteil anderer Wahl (erster Schritt verschieden vom Bestand);
* mittlerer Endstand-Gewinn (Aufzaehlung minus Bestand) je Entscheid und je Partie;
* bei gerissenem Budget: Abstand Aufzaehlung zu Grosses-Budget-Wahl in Punkten Endstand;
* Kosten: Schritte und Wanduhr je Entscheid, beide Wege.

GRUNDMENGEN, die man nicht verwechseln darf:
* ENTSCHEID = ein Runde-5-Tiling-Record = ein Tiling-SCHRITT. Mehrere Entscheide gehoeren zu
  demselben Tiling; ihre Gewinne sind NICHT additiv (jeder Entscheid plant das ganze Tiling neu).
* TILING-BEGINN = der erste Runde-5-Tiling-Record je (Partie, Brett). Nur dort ist der Gewinn der
  Gewinn des ganzen Tilings und damit der Wert, der in einen Partie-Endstand eingeht.
* PARTIE = `game_id` mit mindestens einem Runde-5-Tiling-Record. "Je Partie" ist die Summe der
  Tiling-Beginn-Gewinne beider Bretter; fehlt ein Brett im Korpus, zaehlt nur das vorhandene.

Aufruf:
  python -X utf8 -u tools/probes/round5_enumeration_probe.py --list data/window_entity_g3_26k_train.txt \\
      --data-dir data --max-files 50 --out evaluations/artifacts/round5_enumeration_probe.json

Der Bestand der Sonde ist `best_first_step_round5` allein, NICHT der volle Spielpfad (Spaltenbau- und
Praeferenz-Zweige von `best_first_step_exact_or_valued_envelope` laufen vorher); die Sonde misst die
Wahl in Runde 5 so, wie sie ohne diese Zweige faellt.
"""
from __future__ import annotations

import argparse
import json
import statistics
import sys
import time
from collections import OrderedDict
from pathlib import Path

_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))

from corpus_io import load_records  # noqa: E402


def read_file_list(list_path: Path) -> list[str]:
    """Dateinamen aus einer Fensterliste (eine je Zeile, `#` und Leerzeilen ignoriert)."""
    out = []
    for line in Path(list_path).read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if line and not line.startswith("#"):
            out.append(line)
    return out


def is_round5_tiling(record: dict) -> bool:
    st = record.get("state") or {}
    return st.get("phase") == "tiling" and st.get("round") == 5


def default_compare(big_factor: int):
    """Der echte Einstieg aus dem Wheel (Import erst hier, damit Einheitentests ohne Wheel laufen)."""
    import mosaic_rust

    fn = getattr(mosaic_rust, "round5_enumeration_compare_from_json", None)
    if fn is None:
        raise SystemExit("mosaic_rust hat round5_enumeration_compare_from_json nicht: Wheel aus dem "
                         "Zweig sr5-round5-enumeration noetig")

    def compare(state_json: str, player):
        return json.loads(fn(state_json, player, big_factor))

    return compare


def collect(files, compare, log=print, max_states=None) -> dict:
    """Ruft `compare(state_json, player) -> dict` je Runde-5-Tiling-Record und sammelt die Zeilen.

    Rueckgabe: {"rows": [Zeile je Entscheid], "files_read": n, "records_seen": n}. Zeile = Ausgabe von
    `compare` plus `game_id`, `player`, `is_start` (erster Record dieses (Partie, Brett))."""
    rows: list = []
    seen_starts: set = set()
    records_seen = 0
    files_read = 0
    for fi, path in enumerate(files, 1):
        recs = load_records(path)
        files_read += 1
        records_seen += len(recs)
        n_here = 0
        for r in recs:
            if not is_round5_tiling(r):
                continue
            if max_states is not None and len(rows) >= max_states:
                break
            player = r.get("player")
            key = (r.get("game_id"), player)
            res = compare(json.dumps(r["state"]), player)
            res["game_id"] = r.get("game_id")
            res["player"] = player
            res["is_start"] = key not in seen_starts
            seen_starts.add(key)
            rows.append(res)
            n_here += 1
        log(f"[{fi}/{len(files)}] {Path(path).name}: {n_here} Runde-5-Tiling-Records, "
            f"gesamt {len(rows)}", flush=True)
        if max_states is not None and len(rows) >= max_states:
            break
    return {"rows": rows, "files_read": files_read, "records_seen": records_seen}


def metric(value, n, grundmenge: str, einheit: str) -> dict:
    return {"wert": value, "n": n, "grundmenge": grundmenge, "einheit": einheit}


def _mean(xs):
    return sum(xs) / len(xs) if xs else None


def _sd(xs):
    return statistics.stdev(xs) if len(xs) > 1 else None


def _share(pred, rows):
    return (sum(1 for r in rows if pred(r)) / len(rows)) if rows else None


def summarize(rows: list) -> dict:
    """Die Kennzahlen aus den Zeilen von [`collect`]. Reine Funktion, ohne Wheel testbar."""
    G_DEC = "Runde-5-Tiling-Records (Entscheide = Tiling-Schritte)"
    G_START = "Tiling-Beginn je (Partie, Brett): erster Runde-5-Tiling-Record"
    out: dict = {}
    n = len(rows)
    en = [r["enumeration"] for r in rows]
    big = [r["enumeration_big"] for r in rows]
    be = [r["bestand"] for r in rows]

    out["entscheide"] = metric(n, n, G_DEC, "Records")
    out["vollstaendige_aufzaehlung"] = metric(
        _share(lambda r: r["enumeration"]["complete"], rows), n, G_DEC,
        "Anteil der Entscheide ohne gerissene Marke (Standard-Deckel)")
    out["budget_gerissen_schritte"] = metric(
        _share(lambda r: r["enumeration"]["budget_exhausted"], rows), n, G_DEC,
        "Anteil mit budget_exhausted (20.000 Schritte)")
    out["budget_gerissen_abschluesse"] = metric(
        _share(lambda r: r["enumeration"]["cap_hit"], rows), n, G_DEC,
        "Anteil mit cap_hit (512 Abschluesse)")
    out["budget_gerissen_gesamt"] = metric(
        _share(lambda r: not r["enumeration"]["complete"], rows), n, G_DEC,
        "Anteil mit mindestens einer gerissenen Marke")
    out["gross_vollstaendig"] = metric(
        _share(lambda r: r["enumeration_big"]["complete"], rows), n, G_DEC,
        "Anteil vollstaendig mit dem grossen Budget")
    out["bestand_budget_gerissen"] = metric(
        _share(lambda r: r["bestand"]["budget_exhausted"] or r["bestand"]["leaf_cap_hit"], rows), n, G_DEC,
        "Anteil, in dem der Bestand sein Knoten-Budget (2.000) oder seine Blatt-Grenze (400) erreicht")

    chosen = [r for r in rows if r["bestand"].get("has_choice", True)]
    out["bestand_ohne_wahl"] = metric(
        _share(lambda r: not r["bestand"].get("has_choice", True), rows), n, G_DEC,
        "Anteil, in dem der Bestand kein Blatt findet (z.B. nichts zu legen); dort ohne Gewinn gerechnet")
    out["andere_wahl"] = metric(
        _share(lambda r: not r["same_step"], chosen), len(chosen),
        G_DEC + " mit Bestandswahl", "Anteil mit anderem ersten Schritt als der Bestand")
    gains = [r["gain"] for r in rows if r["gain"] is not None]
    out["gewinn_je_entscheid"] = metric(
        _mean(gains), len(gains), G_DEC, "Punkte Endstand (Aufzaehlung minus Bestand), Mittel")
    out["gewinn_je_entscheid_sd"] = metric(_sd(gains), len(gains), G_DEC, "Punkte Endstand, Standardabweichung")
    out["gewinn_positiv"] = metric(_share(lambda r: (r["gain"] or 0) > 0, rows), n, G_DEC,
                                   "Anteil der Entscheide mit Gewinn > 0")
    out["gewinn_negativ"] = metric(_share(lambda r: (r["gain"] or 0) < 0, rows), n, G_DEC,
                                   "Anteil der Entscheide mit Gewinn < 0 (nur unter gerissenem Budget denkbar)")
    complete_rows = [r for r in rows if r["enumeration"]["complete"] and r["gain"] is not None]
    out["gewinn_vollstaendig_aufgezaehlt"] = metric(
        _mean([r["gain"] for r in complete_rows]), len(complete_rows),
        "Entscheide mit vollstaendiger Aufzaehlung", "Punkte Endstand, Mittel")

    # Tiling-Beginn und Partie.
    starts = [r for r in rows if r["is_start"]]
    sg = [r["gain"] for r in starts if r["gain"] is not None]
    out["gewinn_je_tiling_beginn"] = metric(
        _mean(sg), len(sg), G_START, "Punkte Endstand je Brett (Aufzaehlung minus Bestand), Mittel")
    out["gewinn_je_tiling_beginn_sd"] = metric(_sd(sg), len(sg), G_START, "Punkte Endstand, Standardabweichung")
    out["andere_wahl_beim_tiling_beginn"] = metric(
        _share(lambda r: not r["same_step"], [r for r in starts if r["bestand"].get("has_choice", True)]),
        sum(1 for r in starts if r["bestand"].get("has_choice", True)), G_START + " mit Bestandswahl",
        "Anteil mit anderem ersten Schritt als der Bestand")
    per_game = OrderedDict()
    for r in starts:
        if r["gain"] is not None:
            per_game[r["game_id"]] = per_game.get(r["game_id"], 0.0) + r["gain"]
    pg = list(per_game.values())
    out["gewinn_je_partie"] = metric(
        _mean(pg), len(pg), "Partien (game_id) mit Runde-5-Tiling-Beginn",
        "Punkte Endstand je Partie, Summe der Beginn-Gewinne beider Bretter, Mittel")
    out["gewinn_je_partie_sd"] = metric(_sd(pg), len(pg), "Partien (game_id) mit Runde-5-Tiling-Beginn",
                                        "Punkte Endstand je Partie, Standardabweichung")
    out["schwelle_nullbefund"] = {
        "text": "par.4i-c: Gewinn je Partie < 0,2 Punkte UND Aufzaehlung nicht billiger als der Bestand "
                "beendet die Stufe als Nullbefund",
        "gewinn_je_partie_unter_0_2": (_mean(pg) < 0.2) if pg else None,
        "aufzaehlung_billiger_als_bestand_wanduhr": (
            (_mean([e["wall_s"] for e in en]) < _mean([b["wall_s"] for b in be])) if rows else None),
    }

    # Gerissenes Budget: Abstand zur Grosses-Budget-Wahl.
    torn = [r for r in rows if not r["enumeration"]["complete"]]
    gaps = [r["gap_big_vs_enumeration"] for r in torn if r["gap_big_vs_enumeration"] is not None]
    G_TORN = "Entscheide mit gerissener Marke (Standard-Deckel)"
    out["gerissen_abstand_gross_gegen_standard"] = metric(
        _mean(gaps), len(gaps), G_TORN, "Punkte Endstand (Grosses-Budget-Wahl minus Standard-Wahl), Mittel")
    out["gerissen_anteil_mit_abstand"] = metric(
        _share(lambda r: (r["gap_big_vs_enumeration"] or 0) > 0, torn), len(torn), G_TORN,
        "Anteil mit Abstand > 0")
    gb = [r["gain_big"] for r in torn if r["gain_big"] is not None]
    out["gerissen_gewinn_gross_gegen_bestand"] = metric(
        _mean(gb), len(gb), G_TORN, "Punkte Endstand (Grosses-Budget-Wahl minus Bestand), Mittel")

    # Kosten.
    def cost(vals, label):
        return {"mittel": _mean(vals), "median": statistics.median(vals) if vals else None,
                "max": max(vals) if vals else None, "n": len(vals), "grundmenge": G_DEC, "einheit": label}

    out["kosten"] = {
        "bestand_schritte": cost([b["steps"] for b in be], "angewandte Schritte je Entscheid"),
        "aufzaehlung_schritte": cost([e["steps"] for e in en], "angewandte Schritte je Entscheid"),
        "aufzaehlung_gross_schritte": cost([b["steps"] for b in big], "angewandte Schritte je Entscheid"),
        "bestand_wanduhr_s": cost([b["wall_s"] for b in be], "Sekunden je Entscheid"),
        "aufzaehlung_wanduhr_s": cost([e["wall_s"] for e in en], "Sekunden je Entscheid"),
        "aufzaehlung_gross_wanduhr_s": cost([b["wall_s"] for b in big], "Sekunden je Entscheid"),
        "abschluesse": cost([e["completions"] for e in en], "verschiedene Abschluesse je Entscheid"),
    }
    # Standard-Kennzahl "eigene Punkte" (CLAUDE.md): Niveau des Endstands, beide Wege.
    en_scores = [e["final_score"] for e in en if e["final_score"] is not None]
    out["eigener_endstand"] = {
        "bestand": metric(_mean([b["final_score"] for b in be if b["final_score"] is not None]),
                          sum(1 for b in be if b["final_score"] is not None), G_DEC,
                          "Punkte Endstand der gewaehlten Abschlussstellung, Mittel"),
        "aufzaehlung": metric(_mean(en_scores), len(en_scores), G_DEC, "Punkte Endstand, Mittel"),
    }
    out["standard_kennzahlen_hinweis"] = (
        "Offline-Sonde ohne Partien: Reihen-, Spalten-, Strafleisten-Auslastung, Punkte je Wertungsplatte "
        "und Margin zum Gegner gibt es hier nicht (kein Spielverlauf, kein Gegner). Vorhanden: eigener "
        "Endstand (oben). Die Arena-Stufe (par.4i-c Schritt 2) liefert die sechs Kennzahlen.")
    return out


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--list", required=True, help="Dateiliste (eine Korpusdatei je Zeile)")
    ap.add_argument("--data-dir", default="data", help="Ordner der Korpusdateien (Default: data)")
    ap.add_argument("--max-files", type=int, default=None, help="nur die ersten N Dateien der Liste")
    ap.add_argument("--max-states", type=int, default=None, help="Obergrenze der Entscheide (Test)")
    ap.add_argument("--big-factor", type=int, default=10, help="Vielfaches der Deckel fuer die dritte Rechnung")
    ap.add_argument("--out", default=None, help="Ergebnis-JSON")
    args = ap.parse_args(argv)

    t0 = time.perf_counter()
    c0 = time.process_time()
    names = read_file_list(Path(args.list))
    if args.max_files is not None:
        names = names[: args.max_files]
    files = [Path(args.data_dir) / n for n in names]
    print(f"{len(files)} Dateien aus {args.list}", flush=True)
    compare = default_compare(args.big_factor)
    got = collect(files, compare, max_states=args.max_states)
    rows = got["rows"]
    summary = summarize(rows)
    games = len({r["game_id"] for r in rows})
    wall = time.perf_counter() - t0
    result = {
        "sonde": "round5_enumeration_probe",
        "prereg": "PREREG_entity_net_tiling.md par.4i-c Schritt 1 (Nachtrag 2026-12-11), par.4i-f",
        "args": vars(args),
        "dateien_gelesen": got["files_read"],
        "records_gesehen": got["records_seen"],
        "partien": games,
        "kennzahlen": summary,
        "laufzeit": {"wanduhr_s": wall, "cpu_s": time.process_time() - c0, "threads": 1,
                     "s_je_partie": (wall / games) if games else None},
    }
    if args.out:
        Path(args.out).parent.mkdir(parents=True, exist_ok=True)
        Path(args.out).write_text(json.dumps(result, indent=2, ensure_ascii=False), encoding="utf-8")
        print(f"geschrieben: {args.out}", flush=True)
    for k in ("entscheide", "vollstaendige_aufzaehlung", "budget_gerissen_gesamt", "andere_wahl",
              "gewinn_je_entscheid", "gewinn_je_tiling_beginn", "gewinn_je_partie",
              "gerissen_abstand_gross_gegen_standard"):
        m = summary[k]
        print(f"{k}: {m['wert']} (n={m['n']}; {m['einheit']})", flush=True)
    print(f"Wanduhr {wall:.1f} s, CPU {result['laufzeit']['cpu_s']:.1f} s", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
