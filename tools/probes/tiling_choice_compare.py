# -*- coding: utf-8 -*-
"""Tiling-Wahl zweier Netze vergleichen (S0, Runde 1-4), offline auf vorhandenen Partien.

Frage (Nutzer 2026-12-16): nicht "welches Netz tilt besser", sondern WIE tilen zwei Netze
ANDERS. Je Stellung (Tiling-Beginn eines Spielers in einer Runde 1-4) waehlt jedes Netz per S0
einen Abschluss ueber dieselbe Aufzaehlung (`mosaic_rust.tiling_s0_compare_batch_json`,
engine/src/lib.rs); die Sonde zaehlt, wie oft und worin sich die Abschluesse unterscheiden.

GRUNDMENGEN (nicht verwechseln):
* STELLUNG = Tiling-Beginn: der ERSTE Tiling-Record je (game_id, player, Runde) der Runden 1-4
  (`state.phase == "tiling"`). Spaetere Records desselben Tilings sind Neuplanungen und zaehlen nicht.
* Einheit der Anteile: Stellungen. Punkte = Tiling-Punkte des gewaehlten Abschlusses
  (`TilingOutcome.points`, Punktzuwachs des Spielers bis zum Abschluss).
* Endmargin = eigene minus gegnerische Punkte aus `scores` des Records. Pruefstelle: die Records
  tragen `scores` erst bei Partieende (engine/src/self_play.rs, Aufzeichnung der Records:
  `m.insert("scores", ...)` zusammen mit `winner`), `scores` ist also der Endstand der Partie.
  Die Margin-Zahlen sind eine BESCHREIBUNG je Gruppe, kein kausaler Befund (die gespielten Partien
  stammen von einem anderen Erzeuger als beiden Netzen).

Aufruf:
  python -X utf8 -u tools/probes/tiling_choice_compare.py --max-states 2000 \\
      --out evaluations/artifacts/tiling_choice_compare.json
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import time
from pathlib import Path

_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))

from corpus_io import load_records  # noqa: E402

DEFAULT_LIST = "data/window_entity_g3_val.txt"
DEFAULT_MODELS = ("models/alphazero_g3-b01s1_leafeu.onnx", "models/alphazero_g3-b14s1_leafeu.onnx")
DEFAULT_LABELS = ("mit_loeser", "ohne_loeser")
ROUNDS = (1, 2, 3, 4)


def read_file_list(list_path: Path) -> list[str]:
    out = []
    for line in Path(list_path).read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if line and not line.startswith("#"):
            out.append(line)
    return out


def is_tiling_start_candidate(record: dict) -> bool:
    """Tiling-Record der Runden 1-4 (Rundenfeld wie in round5_enumeration_probe.is_round5_tiling)."""
    st = record.get("state") or {}
    return st.get("phase") == "tiling" and st.get("round") in ROUNDS


def select_tiling_starts(records, seen: set | None = None):
    """Je (game_id, player, round) nur der ERSTE Tiling-Record der Runden 1-4 (Tiling-Beginn).

    `seen` haelt die schon vergebenen Schluessel (ueber Dateien hinweg). Erzeugt die Records in
    Eingangsreihenfolge."""
    seen = seen if seen is not None else set()
    for r in records:
        if not is_tiling_start_candidate(r):
            continue
        key = (r.get("game_id"), r.get("player"), r["state"]["round"])
        if key in seen:
            continue
        seen.add(key)
        yield r


def final_margin(record: dict):
    """Endmargin des Spielers `player` (eigene minus gegnerische Punkte), None ohne `scores`."""
    sc = record.get("scores")
    p = record.get("player")
    if not sc or len(sc) != 2 or p not in (0, 1):
        return None
    return sc[p] - sc[1 - p]


def played_first_action(record: dict):
    pol = record.get("policy") or []
    return pol[0].get("action") if pol else None


def collect(files, compare, batch=100, max_states=2000, log=print):
    """`compare(states_json: list[str]) -> list[dict]`. Rueckgabe {"rows", "files_read", "records_seen"}.

    Zeile = Ausgabe von `compare` plus `game_id`, `rec_player`, `played_action`, `margin`."""
    rows: list = []
    seen: set = set()
    pending: list = []
    records_seen = 0
    files_read = 0

    def flush():
        if not pending:
            return
        res = compare([json.dumps(r["state"]) for r in pending])
        for r, x in zip(pending, res):
            x["game_id"] = r.get("game_id")
            x["rec_player"] = r.get("player")
            x["played_action"] = played_first_action(r)
            x["margin"] = final_margin(r)
            rows.append(x)
        pending.clear()
        log(f"{len(rows)} Stellungen gerechnet", flush=True)

    for fi, path in enumerate(files, 1):
        recs = load_records(path)
        files_read += 1
        records_seen += len(recs)
        for r in select_tiling_starts(recs, seen):
            if len(rows) + len(pending) >= max_states:
                break
            pending.append(r)
            if len(pending) >= batch:
                flush()
        log(f"[{fi}/{len(files)}] {Path(path).name}: vorgemerkt {len(pending)}, gerechnet {len(rows)}",
            flush=True)
        if len(rows) + len(pending) >= max_states:
            break
    flush()
    return {"rows": rows, "files_read": files_read, "records_seen": records_seen}


def metric(value, n, grundmenge: str, einheit: str) -> dict:
    return {"wert": value, "n": n, "grundmenge": grundmenge, "einheit": einheit}


def _mean(xs):
    return sum(xs) / len(xs) if xs else None


def _share(pred, rows):
    return (sum(1 for r in rows if pred(r)) / len(rows)) if rows else None


def difference_kind(a: dict, b: dict) -> str:
    """Worin sich zwei gewaehlte, verschiedene Abschluesse unterscheiden (die erste zutreffende Regel):
    andere_reihen: Mengen getilter Musterreihen verschieden;
    gleiche_reihen_andere_zellen: gleiche Reihen, andere belegte Zellen;
    nur_chips: gleiche Reihen und Zellen, aber andere Chip-Zahl am Ende;
    sonstiges: gleiche Reihen, Zellen und Chip-Zahl (z.B. andere Chip-Farben)."""
    if sorted(a["rows_tiled"]) != sorted(b["rows_tiled"]):
        return "andere_reihen"
    ca = sorted(map(tuple, a["placed_cells"]))
    cb = sorted(map(tuple, b["placed_cells"]))
    if ca != cb:
        return "gleiche_reihen_andere_zellen"
    if a["chips_after"] != b["chips_after"]:
        return "nur_chips"
    return "sonstiges"


KINDS = ("andere_reihen", "gleiche_reihen_andere_zellen", "nur_chips", "sonstiges")


def _group_summary(rows: list, labels) -> dict:
    n = len(rows)
    G = "Tiling-Beginn-Stellungen (erster Tiling-Record je Partie, Spieler, Runde)"
    out: dict = {"stellungen": metric(n, n, G, "Stellungen")}
    if not rows:
        return out
    out["aufzaehlung_gerissen"] = metric(
        _share(lambda r: r["budget_exhausted"] or r["cap_hit"], rows), n, G,
        "Anteil mit budget_exhausted oder cap_hit (Menge evtl. unvollstaendig)")
    out["aufzaehlung_leer"] = metric(_share(lambda r: r["empty"], rows), n, G, "Anteil mit leerer Aufzaehlung")
    out["abschluesse_je_stellung"] = metric(_mean([r["completions"] for r in rows]), n, G,
                                            "verschiedene Abschluesse je Stellung, Mittel")
    nonempty = [r for r in rows if not r["empty"]]
    m = len(nonempty)
    GN = G + " mit nichtleerer Aufzaehlung"
    same = [r["same_completion"][0][1] for r in nonempty]
    out["gleicher_abschluss"] = metric((sum(same) / m) if m else None, m, GN,
                                       "Anteil Stellungen, in denen beide Netze denselben Abschluss waehlen")
    out["gleicher_erster_schritt"] = metric(
        _share(lambda r: r["nets"][0]["first_step"] == r["nets"][1]["first_step"], nonempty), m, GN,
        "Anteil Stellungen mit gleichem ersten Schritt (Debug-Text)")
    # je Netz
    for k, lab in enumerate(labels):
        ns = [r["nets"][k] for r in nonempty]
        out[f"netz_{lab}"] = {
            "tiling_punkte": metric(_mean([x["points"] for x in ns]), m, GN,
                                    "Tiling-Punkte des gewaehlten Abschlusses je Stellung, Mittel"),
            "chips_eingesetzt": metric(_mean([x["chips_before"] - x["chips_after"] for x in ns]), m, GN,
                                       "Chips (vorher minus nachher) je Stellung, Mittel"),
            "chips_gehalten": metric(_mean([x["chips_after"] for x in ns]), m, GN,
                                     "Chips nach dem Abschluss je Stellung, Mittel"),
            "holds_usable_chips": metric(_share(lambda x: x["holds_usable_chips"], ns), m, GN,
                                         "Anteil Abschluesse, die nutzbare Chips behalten"),
            "abweichung_vom_loeser": metric(_share(lambda x: not x["same_as_solver_first_step"], ns), m, GN,
                                            "Anteil Stellungen, in denen der erste Schritt vom Loeser-Bestand abweicht"),
            "reihen_je_abschluss": metric(_mean([len(x["rows_tiled"]) for x in ns]), m, GN,
                                          "getilte Musterreihen je Stellung, Mittel"),
            "zellen_je_abschluss": metric(_mean([len(x["placed_cells"]) for x in ns]), m, GN,
                                          "neu belegte Zellen je Stellung, Mittel"),
        }
    # ungleiche Abschluesse
    diff = [r for r in nonempty if not r["same_completion"][0][1]]
    d = len(diff)
    GD = G + " mit ungleichem Abschluss"
    pd = [r["nets"][1]["points"] - r["nets"][0]["points"] for r in diff]
    out["ungleich_punktdifferenz"] = metric(
        _mean(pd), d, GD, f"Tiling-Punkte ({labels[1]} minus {labels[0]}) je Stellung, Mittel")
    out["ungleich_punktdifferenz_verteilung"] = {
        "netz2_mehr": metric(sum(1 for x in pd if x > 0), d, GD, "Stellungen mit Differenz > 0"),
        "gleich": metric(sum(1 for x in pd if x == 0), d, GD, "Stellungen mit Differenz = 0"),
        "netz2_weniger": metric(sum(1 for x in pd if x < 0), d, GD, "Stellungen mit Differenz < 0"),
    }
    kinds = [difference_kind(r["nets"][0], r["nets"][1]) for r in diff]
    out["ungleich_worin"] = {
        k: metric((kinds.count(k) / d) if d else None, d, GD, "Anteil der ungleichen Stellungen")
        for k in KINDS
    }
    # deskriptive Margin
    sm = [r["margin"] for r in nonempty if r["same_completion"][0][1] and r["margin"] is not None]
    dm = [r["margin"] for r in diff if r["margin"] is not None]
    out["beschreibung_margin_nach_gleichheit"] = {
        "hinweis": "Beschreibung, nicht kausal: die Partien wurden von einem anderen Erzeuger gespielt, "
                   "keines der beiden Netze hat getilt; Gruppen unterscheiden sich auch in Stellung und Runde.",
        "gleicher_abschluss": metric(_mean(sm), len(sm), GN + " mit gleichem Abschluss",
                                     "Endmargin des Spielers (eigene minus gegnerische Punkte), Mittel"),
        "ungleicher_abschluss": metric(_mean(dm), len(dm), GD, "Endmargin des Spielers, Mittel"),
    }
    return out


def summarize(rows: list, labels=DEFAULT_LABELS) -> dict:
    """Kennzahlen je Runde 1-4 und gesamt. Reine Funktion, ohne Wheel testbar.

    Zeile = Ausgabe von `tiling_s0_compare_batch_json` (zwei Netze) plus `margin`."""
    out = {"gesamt": _group_summary(rows, labels)}
    for rd in ROUNDS:
        out[f"runde_{rd}"] = _group_summary([r for r in rows if r["round"] == rd], labels)
    return out


def default_compare(models):
    import mosaic_rust

    fn = getattr(mosaic_rust, "tiling_s0_compare_batch_json", None)
    if fn is None:
        raise SystemExit("mosaic_rust hat tiling_s0_compare_batch_json nicht: Wheel neu bauen")

    def compare(states_json):
        return json.loads(fn(states_json, [str(m) for m in models]))

    return compare


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--file-list", default=DEFAULT_LIST)
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--models", nargs=2, default=list(DEFAULT_MODELS))
    ap.add_argument("--labels", nargs=2, default=list(DEFAULT_LABELS))
    ap.add_argument("--max-states", type=int, default=2000)
    ap.add_argument("--batch", type=int, default=100)
    ap.add_argument("--out", default="evaluations/artifacts/tiling_choice_compare.json")
    args = ap.parse_args(argv)

    for m in args.models:
        if not Path(m).exists():
            raise SystemExit(f"Modell fehlt: {m}")
    t0 = time.perf_counter()
    c0 = time.process_time()
    names = read_file_list(Path(args.file_list))
    files = [Path(args.data_dir) / n for n in names]
    print(f"{len(files)} Dateien aus {args.file_list}; Modelle {args.models}", flush=True)
    got = collect(files, default_compare(args.models), batch=args.batch, max_states=args.max_states)
    rows = got["rows"]
    summary = summarize(rows, tuple(args.labels))
    wall = time.perf_counter() - t0
    result = {
        "sonde": "tiling_choice_compare",
        "args": vars(args),
        "eingaben": {"modelle": args.models, "labels": args.labels, "dateiliste": args.file_list,
                     "seeds": "keine (S0 ist deterministisch; Aufzaehlung ohne Zufall)"},
        "dateien_gelesen": got["files_read"],
        "records_gesehen": got["records_seen"],
        "kennzahlen": summary,
        "laufzeit": {"wanduhr_s": wall, "cpu_s": time.process_time() - c0,
                     "threads": os.cpu_count(),
                     "s_je_stellung": (wall / len(rows)) if rows else None,
                     "hinweis": "cpu_s zaehlt nur den Python-Prozess-Anteil; Rust-Rechnung laeuft im selben "
                                "Prozess (process_time schliesst sie ein), threads = Kerne der Maschine"},
    }
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_text(json.dumps(result, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"geschrieben: {args.out}", flush=True)
    g = summary["gesamt"]
    for k in ("stellungen", "gleicher_abschluss", "gleicher_erster_schritt", "ungleich_punktdifferenz"):
        if k in g:
            x = g[k]
            print(f"{k}: {x['wert']} (n={x['n']}; {x['einheit']})", flush=True)
    print(f"Wanduhr {wall:.1f} s, CPU {result['laufzeit']['cpu_s']:.1f} s", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
