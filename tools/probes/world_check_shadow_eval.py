# -*- coding: utf-8 -*-
"""tools/probes/world_check_shadow_eval.py -- Ast W: Schattenlauf W0 auswerten, Specs ableiten.

Vorregistriert: `evaluations/PREREG_entity_search_knobs.md` par.4b (Bauentwurf 2026-12-01,
Festlegung 2026-12-13). Im Schattenlauf traegt mindestens eine Seite `world_check` 2: jede ihrer
Drafting-Suchen mit zwei besuchten Finalisten rechnet die Zusatzwelten NACH dem fertigen Zug, die
Partie ist Zug fuer Zug dieselbe wie ohne Feld (engine/src/net_mcts.rs, `world_check_shadow`).
Belegt wird je Partie eine Logzeile

    [world_check] p0 mode=2 n=.. fired=.. flipped=.. xsims=.. r<runde>.<knotenart>:<dq>:<f>:<k> ... | p1 ...

(`format_world_check_line`). Das Arena-Artefakt muss mit `--log-games` entstanden sein.

Unterbefehle:

  eval  liest Arena-Artefakte, sammelt die Eintraege der Schatten-Seiten (mode=2) und berichtet
        die Kipprate (Grundmenge gepruefte Drafting-Suchen, Einheit Anteil gekippt) je Knotenart,
        je Runde und je Delta-q-Klasse, dazu die Schwelle nach par.4b:
          1. Knotenarten mit Kipprate unter 5 Prozent fallen heraus;
          2. Schwelle = das groesste Delta q x, fuer das die Kipprate unter den Suchen der
             verbleibenden Knotenarten mit Delta q < x noch mindestens 5 Prozent betraegt
             (Kandidaten x sind die beobachteten Delta-q-Werte; mindestens `--min-n` Suchen
             unter x, sonst kein Kandidat).
        Dazu der Anteil der Suchen, der bei dieser Schwelle ausloesen wuerde, und die
        Zusatz-Sims je Suche (HERLEITUNG fuer die Kosten von W1, ersetzt keine Kostensonde).
  spec  schreibt eine abgeleitete Spec: `--mode 2` (W0) oder `--mode 1` mit Schwelle und
        Knotenarten aus einem eval-Artefakt (W1). Die Kennung (Dateiname) waehlt der Aufrufer.

Aufrufe (Lauf nur auf Wort des Nutzers):
  python -u tools/probes/world_check_shadow_eval.py spec --base models/g2-b90s1.spec.json --mode 2 --out models/<kennung>.spec.json
  python -u tools/probes/world_check_shadow_eval.py eval --arena <arena.json> [...] --out evaluations/artifacts/world_check_w0_s1.json
  python -u tools/probes/world_check_shadow_eval.py spec --base models/g2-b90s1.spec.json --mode 1 --eval <w0.json> --out models/<kennung>.spec.json
"""
from __future__ import annotations

import argparse
import json
import re
import sys
import time
from collections import defaultdict
from datetime import datetime
from pathlib import Path

_ROOT = Path(__file__).resolve().parent.parent.parent
for _p in (_ROOT, _ROOT / "tools"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

PREREG = "PREREG_entity_search_knobs.md par.4b (Ast W, Schattenlauf W0)"
NODE_KINDS = ("main", "rotation", "moon_order", "stack_sub", "slot_only")
MIN_RATE = 0.05
MIN_N_DEFAULT = 30
MODE_SHADOW = 2

_LINE = re.compile(r"\[world_check\] p0 (?P<p0>.*?) \| p1 (?P<p1>.*)$")
_HEAD = re.compile(r"mode=(\d+) n=(\d+) fired=(\d+) flipped=(\d+) xsims=(\d+)")
_ENTRY = re.compile(r"^r(\d+)\.([a-z_]+):([0-9.eE+-]+):([01]):([01])$")


# ---------------------------------------------------------------------------
# Reine Bausteine (Tests in tools/tests/test_world_check_shadow_eval.py)
# ---------------------------------------------------------------------------

def parse_side(text: str) -> dict:
    """Eine Seite der Logzeile -> {mode, n, fired, flipped, xsims, entries}. Prueft die Zaehler
    gegen die Eintraege (ValueError bei Widerspruch: kein stilles Weiterrechnen)."""
    tokens = text.strip().split(" ")
    head = _HEAD.match(" ".join(tokens[:5]))
    if not head:
        raise ValueError(f"Kopf der Seite nicht lesbar: {text[:80]!r}")
    mode, n, fired, flipped, xsims = (int(x) for x in head.groups())
    entries = []
    for tok in tokens[5:]:
        m = _ENTRY.match(tok)
        if not m:
            raise ValueError(f"Eintrag nicht lesbar: {tok!r}")
        entries.append({"round": int(m.group(1)), "kind": m.group(2), "delta_q": float(m.group(3)),
                        "fired": m.group(4) == "1", "flipped": m.group(5) == "1"})
    if len(entries) != n or sum(e["fired"] for e in entries) != fired or sum(e["flipped"] for e in entries) != flipped:
        raise ValueError(f"Zaehler passen nicht zu den Eintraegen: {text[:80]!r}")
    return {"mode": mode, "n": n, "fired": fired, "flipped": flipped, "xsims": xsims, "entries": entries}


def parse_line(line: str) -> list[dict] | None:
    """Logzeile (mit oder ohne Rundenpraefix) -> [Seite 0, Seite 1], None, wenn keine Zeile."""
    m = _LINE.search(line)
    if not m:
        return None
    return [parse_side(m.group("p0")), parse_side(m.group("p1"))]


def shadow_entries(games: list[dict]) -> tuple[list[dict], dict]:
    """Eintraege aller Schatten-Seiten (mode 2) ueber die Partien; zweiter Wert: Zaehlung
    (Partien, Partien ohne Zeile, Schatten-Seiten, Zusatz-Sims)."""
    out, stats = [], {"partien": 0, "ohne_zeile": 0, "schatten_seiten": 0, "xsims": 0}
    for g in games:
        stats["partien"] += 1
        sides = None
        for line in g.get("log") or []:
            sides = parse_line(line)
            if sides is not None:
                break
        if sides is None:
            stats["ohne_zeile"] += 1
            continue
        for s in sides:
            if s["mode"] == MODE_SHADOW:
                stats["schatten_seiten"] += 1
                stats["xsims"] += s["xsims"]
                out.extend(s["entries"])
    return out, stats


def rate(entries: list[dict]) -> dict:
    n = len(entries)
    k = sum(e["flipped"] for e in entries)
    return {"n": n, "gekippt": k, "kipprate": k / n if n else None}


def by_key(entries: list[dict], key) -> dict:
    groups = defaultdict(list)
    for e in entries:
        groups[key(e)].append(e)
    return {k: rate(v) for k, v in sorted(groups.items())}


def kept_kinds(entries: list[dict], min_rate: float = MIN_RATE) -> list[str]:
    """Knotenarten mit Kipprate >= min_rate (Knotenarten ohne Eintrag fallen heraus)."""
    kinds = by_key(entries, lambda e: e["kind"])
    return [k for k in NODE_KINDS if k in kinds and kinds[k]["kipprate"] is not None and kinds[k]["kipprate"] >= min_rate]


def threshold(entries: list[dict], kinds: list[str], min_rate: float = MIN_RATE,
              min_n: int = MIN_N_DEFAULT) -> dict:
    """Groesstes x unter den beobachteten Delta q, fuer das die Kipprate der Suchen mit
    Delta q < x (nur `kinds`) mindestens `min_rate` ist, bei mindestens `min_n` Suchen.
    `x` None, wenn kein Kandidat traegt."""
    sel = sorted((e for e in entries if e["kind"] in kinds), key=lambda e: e["delta_q"])
    best = None
    flips = 0
    for i, e in enumerate(sel):
        # Suchen mit Delta q < x = e.delta_q sind sel[:j] mit j = erster Index mit diesem Wert.
        if i > 0 and sel[i - 1]["delta_q"] < e["delta_q"]:
            n_below = i
            if n_below >= min_n and flips / n_below >= min_rate:
                best = {"x": e["delta_q"], "n_unter_x": n_below, "kipprate_unter_x": flips / n_below}
        flips += e["flipped"]
    n_total = len(sel)
    if best is None:
        return {"x": None, "n_suchen": n_total, "anteil_ausgeloest": None}
    best["n_suchen"] = n_total
    best["anteil_ausgeloest"] = best["n_unter_x"] / n_total if n_total else None
    return best


def delta_q_bins(entries: list[dict], n_bins: int = 10) -> list[dict]:
    """Kipprate je Delta-q-Klasse (Quantil-Klassen ueber alle Eintraege)."""
    sel = sorted(entries, key=lambda e: e["delta_q"])
    if not sel:
        return []
    out = []
    size = max(1, len(sel) // n_bins)
    for i in range(0, len(sel), size):
        chunk = sel[i:i + size]
        r = rate(chunk)
        r.update({"dq_von": chunk[0]["delta_q"], "dq_bis": chunk[-1]["delta_q"]})
        out.append(r)
    return out


def threshold_local(entries: list[dict], kinds: list[str], min_rate: float = MIN_RATE, n_bins: int = 10) -> dict:
    """Oertliche Regel (par.4b, Entscheid 2026-12-23): Untergrenze der ersten Delta-q-Klasse, deren
    EIGENE Kipprate unter `min_rate` liegt; ausgeloest wird Delta q < x. `x` None, wenn schon die erste
    Klasse darunter liegt oder keine Klasse darunter faellt (dann trennt die Regel nichts)."""
    sel = [e for e in entries if e["kind"] in kinds]
    none = {"x": None, "n_suchen": len(sel), "anteil_ausgeloest": None}
    bins = delta_q_bins(sel, n_bins)
    first = next((i for i, b in enumerate(bins) if b["kipprate"] < min_rate), None)
    if not first:
        return none
    x = bins[first]["dq_von"]
    below = [e for e in sel if e["delta_q"] < x]
    if not below:
        return none
    flips = sum(e["flipped"] for e in below)
    total = sum(e["flipped"] for e in sel)
    return {"x": x, "n_unter_x": len(below), "kipprate_unter_x": flips / len(below), "n_suchen": len(sel),
            "anteil_ausgeloest": len(below) / len(sel), "anteil_kippfaelle_erfasst": flips / total}


def derive_spec(base: dict, mode: int, delta_q: float | None = None, kinds: list[str] | None = None) -> dict:
    spec = dict(base)
    for k in ("world_check", "world_check_delta_q", "world_check_node_kinds"):
        spec.pop(k, None)
    spec["world_check"] = mode
    if mode == 1:
        if delta_q is None:
            raise ValueError("world_check 1 verlangt eine Schwelle (Pflichtwert, par.4b)")
        spec["world_check_delta_q"] = delta_q
        if kinds is not None:
            spec["world_check_node_kinds"] = list(kinds)
    return spec


# ---------------------------------------------------------------------------
# Hauptprogramm
# ---------------------------------------------------------------------------

def _rel(p) -> str:
    try:
        return Path(p).resolve().relative_to(_ROOT).as_posix()
    except ValueError:
        return Path(p).name


def cmd_eval(args) -> int:
    from plate_points_from_arena import load_artifact
    t0, c0 = time.time(), time.process_time()
    entries, stats = [], defaultdict(int)
    for a in args.arena:
        _, games = load_artifact(Path(a))
        e, s = shadow_entries(games)
        entries.extend(e)
        for k, v in s.items():
            stats[k] += v
        print(f"[eval] {a}: {s['partien']} Partien, {len(e)} gepruefte Suchen", flush=True)
    if not entries:
        print("[eval] keine Schatten-Eintraege (Spec ohne world_check 2 oder Arena ohne --log-games?)", flush=True)
        return 2
    kinds = kept_kinds(entries, args.min_rate)
    if args.rule == "local":
        thr = threshold_local(entries, kinds, args.min_rate, args.bins)
    else:
        thr = threshold(entries, kinds, args.min_rate, args.min_n)
    result = {
        "prereg": PREREG,
        "werkzeug": "tools/probes/world_check_shadow_eval.py eval",
        "gestartet": datetime.fromtimestamp(t0).isoformat(timespec="seconds"),
        "eingang": [_rel(a) for a in args.arena],
        "zaehlung": dict(stats),
        "definition": "Grundmenge gepruefte Drafting-Suchen der Schatten-Seiten (zwei besuchte Finalisten), "
                      "Einheit Anteil, bei dem das Q-Mittel ueber Basis- und Zusatzwelten F2 vorzieht",
        "gesamt": rate(entries),
        "je_knotenart": by_key(entries, lambda e: e["kind"]),
        "je_runde": by_key(entries, lambda e: f"R{e['round']}"),
        "je_delta_q_klasse": delta_q_bins(entries, args.bins),
        "regel": {"art": args.rule, "min_kipprate": args.min_rate, "min_n": args.min_n},
        "knotenarten_behalten": kinds,
        "schwelle": thr,
        "zusatz_sims_je_gepruefter_suche": stats["xsims"] / len(entries),
        "laufzeit": {"wanduhr_s": round(time.time() - t0, 1), "cpu_s": round(time.process_time() - c0, 1),
                     "threads": 1, "s_je_partie": round((time.time() - t0) / max(1, stats["partien"]), 4)},
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"[eval] Kipprate gesamt {result['gesamt']}, behalten {kinds}, Schwelle {thr}", flush=True)
    print(f"[eval] -> {out}", flush=True)
    return 0


def cmd_spec(args) -> int:
    base = json.loads(Path(args.base).read_text(encoding="utf-8"))
    dq, kinds = None, None
    if args.mode == 1:
        # Schwelle und Knotenarten NUR aus dem W0-Artefakt (keine Handwerte, par.4b).
        if not args.eval:
            print("[spec] --mode 1 verlangt --eval (W0-Artefakt)", flush=True)
            return 2
        ev = json.loads(Path(args.eval).read_text(encoding="utf-8"))
        dq, kinds = ev["schwelle"]["x"], ev["knotenarten_behalten"]
        if dq is None:
            print("[spec] das W0-Artefakt hat keine tragende Schwelle", flush=True)
            return 2
    spec = derive_spec(base, args.mode, dq, kinds)
    out = Path(args.out)
    if out.exists() and not args.overwrite:
        print(f"[spec] {out} existiert (Kennung schon vergeben?) -- --overwrite nur mit Absicht", flush=True)
        return 2
    out.write_text(json.dumps(spec, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"[spec] -> {out} (world_check {args.mode}, Schwelle {dq}, Knotenarten {kinds})", flush=True)
    return 0


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = ap.add_subparsers(dest="cmd", required=True)
    e = sub.add_parser("eval")
    e.add_argument("--arena", nargs="+", required=True, help="Arena-Artefakte mit --log-games")
    e.add_argument("--out", required=True)
    e.add_argument("--min-rate", type=float, default=MIN_RATE)
    e.add_argument("--min-n", type=int, default=MIN_N_DEFAULT)
    e.add_argument("--bins", type=int, default=10)
    e.add_argument("--rule", choices=("cumulative", "local"), default="cumulative",
                   help="Schwelle kumuliert (Bestand) oder oertlich je Delta-q-Klasse (par.4b, Entscheid 2026-12-23)")
    s = sub.add_parser("spec")
    s.add_argument("--base", required=True)
    s.add_argument("--mode", type=int, choices=(1, 2), required=True)
    s.add_argument("--eval", help="W0-eval-Artefakt (Schwelle und Knotenarten fuer --mode 1)")
    s.add_argument("--out", required=True)
    s.add_argument("--overwrite", action="store_true")
    args = ap.parse_args(argv)
    return cmd_eval(args) if args.cmd == "eval" else cmd_spec(args)


if __name__ == "__main__":
    sys.exit(main())
