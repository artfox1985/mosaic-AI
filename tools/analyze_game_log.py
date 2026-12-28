"""
tools/analyze_game_log.py -- wiederverwendbares Werkzeug zur Analyse von
Mensch-vs-KI-Partie-Logs (static/log/game_*.log).

Pipeline (Auftrag "Spiel-Analyse-Werkzeug", 2026-07-25):
  1. Parser:  Log-Datei -> geordnete Liste struktureller Aktionen (Drafting,
      Startkacheln, Tiling, Wertungsplatten-Wahl, Endwertung). Log-Formate
      wurden NICHT geraten, sondern direkt aus den log_event(...)-Aufrufen in
      engine/src/{execution,game,round_end,state,py}.rs abgelesen.
  2. Replay:  mosaic_rust.PyGame + die passenden apply_*-Methoden, Zug für
      Zug. Seit PREREG_action_id_logging.md (2026-08-18) wird ein Stein-Zug
      NICHT mehr aus der Prosa erraten, sondern ueber die AKTIONS-ID
      aufgeloest, die die Engine je Zug mitschreibt:

          #a {"id": 137, "p": 0, "a": {"type": "stone", ...}}

      Das ist dieselbe ID, gegen die der Policy-Kopf trainiert
      (`features.rs::action_to_id`, `NUM_ACTIONS` = 414 seit Weg A/R3, damals 406); sie steht seither
      auch an jedem `valid_moves`-Eintrag. Die Zeile geht NUR in die
      gespeicherte Fassung, nicht in die Anzeige (serialize.rs filtert sie).
      Logs ohne solche Zeilen (alles vor dem 2026-08-18, Arena-Logs, und der
      KI-Stapelzug) laufen unveraendert ueber den alten Textweg.
      Kreuzvalidierung: nach JEDER Aktion wird `g.log_since(checkpoint)`
      (== dieselben log_event-Strings wie im Original-Log, inkl. "[Rn] "-
      Präfix, siehe GameState::log_event) exakt gegen den entsprechenden
      Original-Log-Abschnitt verglichen. Divergenz -> sofortiger Abbruch mit
      genauer Stelle (nicht weiterraten).
  3. Oracle:  an jedem Drafting-Entscheidungspunkt BEIDER Spieler (vor der
      Aktion, sofern Runde < 5 -- Runde 5 läuft über den exakten Alpha-Beta-
      Solver, siehe round5.rs, und wird bewusst NICHT netz-oracle-bewertet)
      ein `mosaic_rust.net_search_state_json`-Aufruf (v16_best, 5000 Sims,
      deterministischer Seed je Zugindex) -- Rang/Δwin% der gespielten Aktion
      im Vergleich zum Oracle-Top-Zug.
  4. Report:  Markdown nach evaluations/game_analysis/game_analysis_<...>.md.

Bekannte, bewusste Einschränkung (Task #89): PendingDomeChoice-Zwischen-
zustände (Kuppel-Rotation NACH Kachel+Slot-Wahl) haben Serialisierungs-
Näherungen -- Kuppelzüge werden daher NUR am Vor-Zustand (Kachel+Slot-Wahl,
Stufe 1) oracle-bewertet, nie an der Rotations-Zwischenstufe. `apply_dome`/
`apply_dome_stack_choose` bleiben nach aussen atomar (Slot+Rotation in einem
Python-Aufruf), daher gibt es hier ohnehin keine echte Zwischen-Entscheidung
auf Python-Seite.

Laufzeit: ~60-90 Drafting-Entscheidungspunkte x ~3-6s (5000 Sims) ~= 5-10 Min.
Mit --no-oracle laeuft nur Parser+Replay (Sekunden) -- nuetzlich zum Testen
und fuer jede zukuenftige Partie, bei der nur die Replay-Korrektheit
interessiert.
"""
from __future__ import annotations

import argparse
import ast
import hashlib
import itertools
import json
import re
import sys
import time
import dataclasses
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

import mosaic_rust  # noqa: E402

DEFAULT_MODEL = ROOT / "models" / "alphazero_v16_best.onnx"
DEFAULT_SIMS = 5000
DEFAULT_C_PUCT = 1.5


def check_prereqs() -> None:
    """Auftrag: NICHT selbst neu bauen, wenn net_search_state_json im
    installierten Wheel fehlt -- das würde auf einen aelteren Rebuild-Stand
    hindeuten (siehe Vorfall-Notiz zum Rebuild davor)."""
    missing = [name for name in ("PyGame", "net_search_state_json") if not hasattr(mosaic_rust, name)]
    if missing:
        print(
            "ABBRUCH: mosaic_rust fehlt " + ", ".join(missing) + " -- das installierte Wheel "
            "scheint einen aelteren Stand zu haben. Bitte pruefen/neu installieren; dieses "
            "Werkzeug baut NICHT selbst neu.",
            file=sys.stderr,
        )
        sys.exit(1)


class ReplayDivergence(RuntimeError):
    pass


# ═══════════════════════════════════════════════════════════════════════════
# Log-Klassifikation -- Regexe 1:1 aus den log_event(...)-Formatstrings der
# Engine (siehe Modul-Docstring fuer die Fundstellen: execution.rs, game.rs,
# round_end.rs, state.rs, py.rs).
# ═══════════════════════════════════════════════════════════════════════════

PATTERNS: dict[str, re.Pattern] = {
    "GAME_START": re.compile(r"^Spiel gestartet\. (?P<starter>.+?) beginnt\.$"),
    "SCORING_CHOICE": re.compile(r"^Wertungsplatten gewählt: (?P<ids>\[.*\])$"),
    "START_TILE": re.compile(
        r"^(?P<name>.+?): Startkachel (?P<tile>\d+) → \((?P<row>\d+),(?P<col>\d+)\) rot=(?P<rot>\d+)°$"
    ),
    # Das Emoji ist seit der Korrektur vom 2026-08-18 (execution.rs:59) KEIN
    # Formatmerkmal mehr, sondern folgt der QUELLE: eine Teil-Entnahme aus dem
    # Mondbereich (SmallFactoryMoon/LargeFactoryMoon mit factory_id) traegt
    # 🌙 im SCHLICHTEN Format, ohne die (detail)-Klammer der globalen
    # Mond-Entnahme. Deshalb hier beide Emoji zulassen -- der Aktionstyp wird
    # ohnehin nicht mehr daraus abgeleitet (siehe resolve_stone).
    # Alte Logs behalten ihr ☀️ und bleiben unveraendert parsebar.
    "SUN_TAKE": re.compile(
        r"^(?P<emoji>☀️|🌙)\s*(?P<name>.+?): (?P<n>\d+)× (?P<color>\S+) von (?P<src>F\d+|GF) → "
        r"(?P<dest>Reihe \d+|Strafleiste)(?: \[(?P<fill>\d+)/(?P<cap>\d+)\])?"
        r"(?: \(\+(?P<overflow>\d+) Strafleiste\))?$"
    ),
    "MOON_GLOBAL_TAKE": re.compile(
        r"^🌙 (?P<name>.+?): (?P<n>\d+) \((?P<detail>[\d+]+)\)× (?P<color>\S+) von "
        r"(?P<srcs>.+?) → (?P<dest>Reihe \d+|Strafleiste)(?: \[(?P<fill>\d+)/(?P<cap>\d+)\])?"
        r"(?: \(\+(?P<overflow>\d+) Strafleiste\))?$"
    ),
    "PASS": re.compile(r"^⏭️\s*(?P<name>.+?): passt$"),
    "CHIP_TAKE": re.compile(
        r"^(?P<name>.+?): Bonusplättchen von Fabrik (?P<fid>\d+) genommen \[(?P<used>\d+)/2 diese Runde\]$"
    ),
    "STACK_PEEK": re.compile(r"^📦 (?P<name>.+?): (?P<n>\d+)\. Kachel vom Stapel gezogen"),
    # Eigener Schritt seit K2 (game.rs, `Action::StopDrawStack`), nur bei Seiten mit offenem Tor.
    "STACK_STOP": re.compile(r"^(?P<name>.+?): hoert auf zu ziehen \((?P<n>\d+) Platte\(n\) aufgedeckt\)$"),
    "DOME_PLACE": re.compile(
        r"^(?P<name>.+?): Kachel (?P<tile>\d+) → Slot \((?P<r>\d+),(?P<c>\d+)\) rot=(?P<rot>\d+)° "
        r"\[Plättchen (?P<tok>\d+)/2\]$"
    ),
    "TILING_PLACE": re.compile(
        r"^(?P<name>.+?): (?P<color>\S+) → Slot \((?P<r>\d+),(?P<c>\d+)\) Space (?P<si>\d+)"
        r"(?P<special> \[Special freigeschaltet!\])?$"
    ),
    "TILING_SCORE": re.compile(
        r"^🎯 (?P<name>.+?): \+(?P<pts>\d+) Pkt \(Reihe (?P<row>\d+) → Kuppel (?P<sr>\d+)/(?P<sc>\d+) - (?P<expl>.+)\)$"
    ),
    # Symbol: die Engine schreibt seit 2026-09-07 durchgaengig 🎴 (Nutzer), Altlogs
    # tragen 🎫 -- beide muessen treffen, sonst faellt jede aeltere Partie aus der
    # Klassifikation.
    "CHIPS_COMPLETE": re.compile(r"^[🎫🎴] (?P<name>.+?) komplettiert Reihe (?P<row>\d+)"),
    # Seit 2026-09-07 (Nutzer) nennt die Zeile die verbrauchten Plaettchen:
    # "... mit Bonus-Chips (3 Plättchen: rot, gelb+blau, schwarz)!". Der Regex
    # oben ist nicht am Zeilenende verankert und trifft weiter; dieser hier
    # liest den Zusatz, wenn er da ist.
    "_CHIP_USE": re.compile(r"\((?P<n>\d+) Plättchen: (?P<colors>[^)]*)\)"),
    "ROUND_START": re.compile(r"^Runde (?P<rn>\d+) beginnt\. (?P<starter>.+?) ist Startspieler\.$"),
    "GAME_OVER": re.compile(r"^Das Spiel ist beendet!$"),
    "ROUND_STRAFE": re.compile(r"^(?P<name>.+?): Strafe (?P<pen>-?\d+) Pkt → (?P<score>-?\d+) Gesamt$"),
    "UNPLACEABLE": re.compile(r"^⚠️\s*(?P<name>.+?): Musterreihe"),
    # Watchlist-Fund 2026-08-07: Endwertung kann NEGATIV sein (leere
    # Spezialfelder bei aktiver Platte 7) -- Vorzeichen zulassen.
    "FINAL_SCORE": re.compile(r"^🏆 (?P<name>.+?): Endwertung (?P<total>-?\d+) Pkt → Gesamt: (?P<score>\d+) Pkt$"),
    # Rein informativ (werden nie als naechste primaere Zeile erwartet,
    # sondern immer als Anhang eines vorausgehenden consume_block verbraucht):
    # GUI-Symbol seit 2026-08-06: ❖ statt 🏁 (beide akzeptieren --
    # Alt-Logs bleiben parsebar; Watchlist-Fund 2026-08-07).
    "MARKER": re.compile(r"^[🏁❖]\s*(?P<name>.+?): Startspielerstein genommen"),
    # Arena-Log-Fund 2026-08-11: Quelle engine/src/game.rs::execute_draw_
    # from_stack (~Zeile 284) -- Spieler zieht >=2 Kuppelplatten, legt >=1
    # zurueck. 0 Treffer in den 64 Nutzer-Logs (latent), aber jede Arena-
    # Partie (net_arena_match(log_games=True)) kann sie erzeugen. Geht der
    # DOME_PLACE-Zeile immer unmittelbar voraus (ein log_event-Aufruf) --
    # wie MARKER per SECONDARY_LINE_CATEGORIES uebersprungen.
    # Zwei Formen, seit dem Nutzer-Entscheid 2026-09-10 ("Die Reihenfolge der
    # zurueckgelegten Kuppelplatten ist nur fuer den Spieler sichtbar, der sie
    # auch erstellt"): die heutige Engine schreibt NUR die Anzahl, Logs von vor
    # dem 2026-09-10 tragen zusaetzlich "(Reihenfolge): #id (Typ), ...".
    # `liste` ist darum optional und bei neuen Logs None. Die Reihenfolge selbst
    # kommt beim Replay nicht mehr aus dem Text, sondern aus `return_order` in
    # der `#a`-Zeile (siehe resolve_dome).
    "DOME_RETURN_TO_STACK": re.compile(
        r"^↩️\s*(?P<n>\d+) Kuppelplatte\(n\) zurueck unter den Stapel"
        r"(?: \(Reihenfolge\): (?P<liste>.+))?$"
    ),
    "MOON_STACK_INFO": re.compile(r"^🌙 F(?P<fid>\d+) Mond-Stapel(?: nach Entnahme)?: (?P<desc>.+)$"),
    "MOON_POOL_INFO": re.compile(r"^🌙 GF Moon-Pool: (?P<desc>.+)$"),
    "CHIP_REVEAL": re.compile(r"^🎴 F(?P<fid>\d+): Bonusplättchen aufgedeckt!$"),
    "TILING_START": re.compile(r"^Tiling-Phase beginnt\.$"),
    "OVERFLOW_PENALTY": re.compile(r"^⚠️\s*(?P<name>.+?): \d+× auf Strafleiste"),
    "TOWER_OVERFLOW": re.compile(r"^⚠️\s*(?P<name>.+?): \d+ Stein\(e\) → Turm"),
    "SPECIAL_BONUS": re.compile(r"^⭐ (?P<name>.+?): \+(?P<bonus>\d+) Spezial-Punkte"),
    "FINAL_DETAIL": re.compile(r"^\s+\S+ (?P<name2>.+?): (?P<score>\d+) Pkt$"),
}

# Primaere Aktionszeilen: loesen einen (oder mehrere) apply_*-Aufrufe aus.
PRIMARY_CATEGORIES = {
    "GAME_START", "SCORING_CHOICE", "START_TILE", "SUN_TAKE", "MOON_GLOBAL_TAKE",
    "CHIP_TAKE", "STACK_PEEK", "STACK_STOP", "DOME_PLACE", "TILING_PLACE", "CHIPS_COMPLETE", "PASS",
    "ROUND_START", "GAME_OVER", "ROUND_STRAFE", "UNPLACEABLE", "FINAL_SCORE",
}

ROUND_PREFIX = re.compile(r"^\[R(\d+)\] (.*)$")

# Zeilen, die einer primaeren Aktionszeile IMMER unmittelbar vorausgehen (Teil
# desselben log_event-Aufrufblocks) und daher fuer die Dispatch-Klassifikation
# uebersprungen werden -- die Textvalidierung (siehe apply()/_call_and_check)
# bekommt sie trotzdem zu sehen, da `li` (Blockanfang) unveraendert bleibt.
SECONDARY_LINE_CATEGORIES = {"MARKER", "DOME_RETURN_TO_STACK"}

# Diagnosezeilen: die Engine haengt sie je Partie ins Log, wenn der jeweilige
# Knopf an war -- `[moon_order] applied= changed=` (self_play.rs:4256-4261) und
# `[rt_leaf] leaves= pseudo= applied=` (self_play.rs:4275-4281). Beide stehen
# zwischen "Das Spiel ist beendet!" und der Endwertung und gehoeren zu KEINEM
# apply_*-Aufruf; der Replayer kann sie also nie selbst erzeugen.
#
# Ohne diese Liste bricht jede solche Partie mit "nicht als primaere
# Aktionszeile erkannt" ab: gemessen 0 von 360 Partien in
# evaluations/artifacts/arena_columns_rt_leaf_on_vs_off_s20261152.json, gegen
# 40 von 40 im Lauf ohne den Knopf. `[moon_order]` stand nur deshalb nie auf,
# weil bis heute kein Log mit gesetztem Knopf nachgespielt wurde -- die Zeile
# sitzt an genau derselben Stelle (moon_order_diagnostics_s20261110.json,
# games[0]["log"] Zeile 308, direkt vor der Endwertung).
#
# Der naechste Marker gehoert HIERHIN, nicht in einen neuen Sonderweg.
DIAGNOSTIC_LINE_MARKERS = ("[moon_order]", "[rt_leaf]")

# WEG A / R3 (2026-09-18, PREREG_moon_stack_order.md par.12.6,
# PREREG_dome_return_order.md par.12.7): die beiden neuen Entscheidungsknoten
# (`Action::ChooseMoonTop`, `Action::ChooseReturnFirst`) brauchen HIER KEINE
# neue Kategorie -- und das ist eine Bauentscheidung, kein Vergessen.
#
# Der Grund, am Code geprueft: die Knoten schreiben KEINE eigene Logzeile. Ein
# Sonnenzug aus einer kleinen Fabrik loggt weiter erst seine Aktionszeile
# (`☀️ ...`, execution.rs::execute_move), dann etwaige Strafleisten-/Turm-
# Warnungen, und die Mond-Stapel-Zeile kommt vom LETZTEN Teilzug
# (execution.rs::finish_moon_placement schreibt genau die Zeilen, die
# `execute_take_with_moon` ohne Knoten geschrieben haette, in derselben
# Reihenfolge). Der Rueckgabeknoten sitzt zwischen zwei Stufen, die beide schon
# heute stumm sind. Der Log-BLOCK einer Partie mit Knoten ist damit Zeile fuer
# Zeile derselbe wie ohne -- genau die Voraussetzung dafuer, dass der Replayer
# unten unveraendert bleibt.
#
# Der Replayer selbst setzt ohnehin ATOMAR auf: `apply_stone(..., moon_order=…)`
# (py.rs) nimmt die Reihenfolge als Parameter und geht NICHT durch den Knoten --
# die GUI-/Replay-Seite setzt `GameState::extended_action_nodes` nie. Die
# tatsaechlich gespielte Reihenfolge holt sich `resolve_stone` weiter aus der
# naechsten `Mond-Stapel:`-Zeile (Permutations-Kandidaten, s.u.).
#
# NACHTRAG 2026-10-08: das gilt fuer den TEXTWEG. Der ID-Weg probierte nur
# Hinweis- und kanonische Reihenfolge, und die `moon_order` im `#a`-Hinweis
# eines Netz-Steinzugs ist die kanonische -- die Wahl des Knotens steht in
# eigenen `#a`-Zeilen (`choose_moon_top`, keine Textzeile). Jede andere Wahl
# brach deshalb mit "Divergenz" ab. `derive_moon_order_from_nodes` liest sie
# jetzt dort (PREREG_claude_play_interface.md par.14a Werkzeug-Befund 1).
#
# WENN das je anders wird (eigene Logzeile je Teilzug, oder das Tor auch im
# GUI-Pfad), gehoert die neue Zeile in PATTERNS plus -- je nach Bauform -- in
# PRIMARY_CATEGORIES oder in DIAGNOSTIC_LINE_MARKERS, und der Replayer braucht
# einen `py.rs`-Einstieg fuer den Teilzug.


def is_diagnostic_log_line(text: str) -> bool:
    """True, wenn `text` eine reine Diagnosezeile der Engine ist.

    Nimmt die Zeile mit oder ohne "[Rn] "-Praefix entgegen."""
    m = ROUND_PREFIX.match(text)
    body = m.group(2) if m else text
    return body.startswith(DIAGNOSTIC_LINE_MARKERS)


def classify(text: str):
    for cat, pat in PATTERNS.items():
        m = pat.match(text)
        if m:
            return cat, m
    return None, None


@dataclass
class LogLine:
    round_num: int
    raw: str   # kompletter Original-Text INKLUSIVE "[Rn] "-Praefix
    body: str  # ohne Praefix (fuer die Klassifikation)


# Maschinenlesbare Aktionszeile (PREREG_action_id_logging.md S2), geschrieben
# von py.rs::push_action_id_line. Traegt die Aktions-ID aus DEMSELBEN Raum,
# gegen den der Policy-Kopf trainiert (features::action_to_id), plus die
# kanonischen Felder als Rueckfallebene.
ACTION_HINT_RE = re.compile(r"^#a (\{.*\})$")

SPIELENDE_RE = re.compile(r"^# SPIELENDE: (\[.*\])$")


def load_log(path: Path):
    """Gibt (header_meta, lines, hints) zurueck.

    `hints[i]` = Liste der `#a`-Nutzlasten, die im Original UNMITTELBAR VOR
    Textzeile `i` stehen. Die Engine schreibt sie VOR dem Anwenden, sie
    gehoeren also zu der Aktion, die die folgenden Textzeilen erzeugt hat.
    Fehlen sie (alte Logs, Arena-Logs, KI-Stapelzug -- siehe py.rs), bleibt
    der Eintrag leer und der Replay faellt auf den Textweg zurueck."""
    header_meta = None
    lines: list[LogLine] = []
    hints: dict[int, list[dict]] = {}
    spielende_scores = None
    with open(path, encoding="utf-8") as fh:
        for raw_line in fh:
            raw_line = raw_line.rstrip("\n").rstrip("\r")
            if raw_line.startswith("# {"):
                header_meta = json.loads(raw_line[2:])
                continue
            if raw_line.startswith("#"):
                mh = ACTION_HINT_RE.match(raw_line)
                if mh:
                    try:
                        hints.setdefault(len(lines), []).append(json.loads(mh.group(1)))
                    except json.JSONDecodeError:
                        pass  # defekte Zeile ignorieren, der Textweg traegt weiter
                    continue
                m2 = SPIELENDE_RE.match(raw_line)
                if m2:
                    spielende_scores = ast.literal_eval(m2.group(1))
                continue
            m = ROUND_PREFIX.match(raw_line)
            if not m:
                continue
            lines.append(LogLine(int(m.group(1)), raw_line, m.group(2)))
    if header_meta is None:
        raise ReplayDivergence("Header-JSON-Zeile (# {...}) nicht gefunden.")
    header_meta["_spielende_scores"] = spielende_scores
    return header_meta, lines, hints


# ═══════════════════════════════════════════════════════════════════════════
# Oracle
# ═══════════════════════════════════════════════════════════════════════════

@dataclass
class OracleRecord:
    turn_idx: int
    round_num: int
    actor: int
    actor_name: str
    kind: str
    played_desc: str
    evaluated: bool = False
    reason: str = ""
    num_actions: int = 0
    root_value: float | None = None  # Win% des Spielers am Zug (0..1), Oracle-Schaetzung VOR dem Zug
    played_rank: int | None = None
    played_q: float | None = None
    top_q: float | None = None
    top_desc: str | None = None
    delta_win_pct: float | None = None
    ambiguous_match: bool = False
    state_exact: bool = False  # 2026-09-10: Orakel auf dem exakten Zustand (Wissensbloecke) statt der Pool-Maske


def deterministic_seed(log_name: str, turn_idx: int) -> int:
    h = hashlib.sha256(f"{log_name}:{turn_idx}".encode()).digest()
    return int.from_bytes(h[:8], "big") & 0x7FFFFFFFFFFFFFFF


STONE_DESC_RE = re.compile(
    r"Stein (?P<color>\S+) (?:von|vom) (?P<src>F\d+|GF|Mondpool) → (?P<dest>Reihe \d+|Strafleiste)"
)
DOME_DISPLAY_DESC_RE = re.compile(r"Kuppel #(?P<tile>\d+) → \((?P<r>\d+),(?P<c>\d+)\)")
DOME_STACK_DESC_RE = re.compile(r"Stapel → \((?P<r>\d+),(?P<c>\d+)\)")
BONUS_DESC_RE = re.compile(r"Bonuschip F(?P<fid>\d+)")


def played_key(kind: str, fields: dict):
    if kind == "stone":
        return ("stone", fields["color"], fields["src"], fields["dest"])
    if kind == "dome_display":
        return ("dome_display", str(fields["tile"]), str(fields["r"]), str(fields["c"]))
    if kind == "dome_stack":
        return ("dome_stack", str(fields["r"]), str(fields["c"]))
    if kind == "dome_stack_peek":
        return ("dome_stack_peek",)
    if kind == "bonus_chip":
        return ("bonus_chip", str(fields["fid"]))
    raise ValueError(kind)


def move_key(mv: dict):
    typ = mv.get("type")
    desc = mv.get("description", "")
    if typ == "stone":
        m = STONE_DESC_RE.search(desc)
        return ("stone", m.group("color"), m.group("src"), m.group("dest")) if m else None
    if typ == "choose_dome_slot":
        m = DOME_DISPLAY_DESC_RE.search(desc)
        return ("dome_display", m.group("tile"), m.group("r"), m.group("c")) if m else None
    if typ == "choose_draw_stack_slot":
        m = DOME_STACK_DESC_RE.search(desc)
        return ("dome_stack", m.group("r"), m.group("c")) if m else None
    if typ == "dome_stack_peek":
        return ("dome_stack_peek",)
    if typ == "bonus_chip":
        m = BONUS_DESC_RE.search(desc)
        return ("bonus_chip", m.group("fid")) if m else None
    return None


def evaluate_oracle(state_json: str, model_path: str, sims: int, c_puct: float, seed: int,
                     kind: str, fields: dict) -> dict:
    raw = mosaic_rust.net_search_state_json(state_json, model_path, sims, c_puct, seed)
    result = json.loads(raw)
    moves = result.get("moves", [])
    out = {"num_actions": result.get("num_actions"), "root_value": result.get("root_value")}
    if not moves:
        out["error"] = "keine moves (root nicht drafting?)"
        return out
    target = played_key(kind, fields)
    matches = [mv for mv in moves if move_key(mv) == target]
    ranked = sorted(moves, key=lambda mv: -mv.get("mcts_q", 0.0))
    out["top_q"] = ranked[0].get("mcts_q")
    out["top_desc"] = ranked[0].get("description")
    if not matches:
        out["error"] = "gespielte Aktion nicht unter Oracle-Kandidaten identifiziert"
        return out
    out["ambiguous_match"] = len(matches) > 1
    played_q = max(mv.get("mcts_q", 0.0) for mv in matches)
    out["played_q"] = played_q
    out["played_rank"] = 1 + sum(1 for mv in ranked if mv.get("mcts_q", 0.0) > played_q + 1e-12)
    out["delta_win_pct"] = (ranked[0].get("mcts_q", 0.0) - played_q) * 100.0
    return out


# ═══════════════════════════════════════════════════════════════════════════
# Replay
# ═══════════════════════════════════════════════════════════════════════════

class Replayer:
    """Treibt eine PyGame-Instanz Zug fuer Zug entlang des geparsten Logs.

    `action_log` haelt JEDEN mutierenden Aufruf (inkl. impliziter apply_pass/
    end_tiling-Aufrufe) fest -- das erlaubt, bei mehrdeutigen Kandidaten
    (z.B. moon_order-Permutationen) eine frische Kopie exakt bis zum
    aktuellen Punkt nachzuspielen und dort testweise einen Kandidaten
    anzuwenden, OHNE die echte Instanz zu verunreinigen (kein Undo in Rust
    verfuegbar -- diese Replay-von-vorn-Strategie ist der Ersatz dafuer).
    """

    # Engine zum Log-Kopf. `server.py` setzt hier die des Gegners ein (`play_engine.py`).
    engine_for_header = staticmethod(lambda header: mosaic_rust)

    def __init__(self, header: dict, log_name: str, model_path: str, sims: int, c_puct: float,
                 do_oracle: bool, dump_path: str | None = None):
        # --dump-states: Datei bleibt fuer die Dauer des Replays offen
        self.dump_fh = open(dump_path, "w", encoding="utf-8") if dump_path else None
        self.header = header
        self.players = header["players"]
        self.name_to_idx = {name: i for i, name in enumerate(self.players)}
        self.first_player = header["first_player"]
        self.seed = header["seed"]
        self.log_name = log_name
        self.model_path = model_path
        self.sims = sims
        self.c_puct = c_puct
        self.do_oracle = do_oracle

        # PREREG_action_id_logging.md S3: von `load_log` nachgereicht.
        # `hints[i]` = `#a`-Nutzlasten unmittelbar vor Textzeile i.
        self.hints: dict[int, list[dict]] = {}
        self.emoji_toleriert = 0  # Zeilen, die nur am ☀️/🌙-Praefix abwichen
        self.chip_zusatz_toleriert = 0  # Chip-Zeilen ohne den Plaettchen-Zusatz (Logs vor 2026-09-07)
        self.chip_symbol_toleriert = 0  # Chip-Zeilen mit dem alten Symbol 🎫 statt 🎴
        self.return_list_tolerated = 0  # Rueckleg-Zeilen mit Plattenliste (Logs vor 2026-09-10)
        self.return_order_from_hint = 0  # Stapelzuege, deren Rueckleg-Reihenfolge aus der `#a`-Zeile kam
        self.chip_aus_log = 0        # Vollendungen, deren Chip-Wahl AUS DEM LOG kam
        self.chip_log_mehrdeutig = 0  # davon: mehrere Kandidaten mit gleicher Farbsignatur
        self.hint_used = 0      # Zuege, die ueber die ID aufgeloest wurden
        self.hint_missing = 0   # Stein-Zuege ohne Hinweis (Textweg)
        self.moon_order_from_nodes = 0  # Netz-Steinzuege, deren Mondreihenfolge aus `choose_moon_top`-Zeilen kam
        self.action_log: list[tuple[str, tuple, dict]] = []
        self.g = self._fresh_game()
        self.turn_idx = 0
        self.oracle_records: list[OracleRecord] = []
        self.sun_used: dict = {}
        self._reset_sun_used()
        self.round_scores_crosscheck: list[tuple[int, tuple[int, int]]] = []
        self.silent_chip_gaps: list[tuple[int, int, int]] = []  # (round, actor, pattern_row)

        # Chip-Vollendungen: welche Auswahl wurde getroffen? (siehe
        # `apply_chip_completion`). `chip_plan` bindet EREIGNIS-NUMMER ->
        # Chip-Indizes; nicht belegte Ereignisse laufen greedy wie im Bestand.
        self.chip_plan: dict[int, list[int]] = {}
        self.chip_event_idx = 0
        self.chip_events: list[dict] = []   # Protokoll: idx, actor, row, Kandidaten, Wahl
        self.chip_plan_used = 0             # wie viele Ereignisse eine explizite Wahl bekamen

    def _reset_sun_used(self):
        self.sun_used = {1: False, 2: False, 3: False, 4: False, "GF": False}

    def _fresh_game(self):
        g = self.engine_for_header(self.header).PyGame((self.players[0], self.players[1]), self.first_player, self.seed)
        for method, args, kwargs in self.action_log:
            getattr(g, method)(*args, **kwargs)
        return g

    # ── Textvergleich mit EINER benannten, datierten Toleranz ───────────────
    def _lines_equal(self, original: str, replay: str) -> bool:
        """String-Gleichheit -- mit genau einer Ausnahme, und die ist keine
        Aufweichung, sondern eine bekannte Aenderung am Logtext.

        Am 2026-08-18 hat die Emoji-Korrektur (`execution.rs:59`, Commits
        9c92c66/86c1144) das Praefix einer Teil-Entnahme aus dem Mondbereich
        von ☀️ auf 🌙 umgestellt. Alte Logs tragen ☀️, die heutige Engine
        schreibt 🌙 -- der Rest der Zeile ist zeichengleich (nachgemessen an
        `game_20260818_200516_seed585858` Zeile 17). Ohne diese Toleranz ist
        JEDE aeltere Partie mit einer solchen Entnahme dauerhaft unreplaybar,
        obwohl der Zug korrekt aufgeloest wurde.

        Eng gehalten: NUR das Emoji direkt nach dem `[Rn] `-Praefix, und nur
        zwischen diesen beiden Zeichen. Die globale Mond-Entnahme bleibt
        unterscheidbar, weil sie zusaetzlich die `(detail)`-Klammer traegt --
        die Toleranz kann also keine Quellen-Verwechslung durchlassen. Jeder
        Treffer wird gezaehlt und im Report ausgewiesen, nicht verschwiegen."""
        if original == replay:
            return True
        m_o, m_r = ROUND_PREFIX.match(original), ROUND_PREFIX.match(replay)
        if not m_o or not m_r or m_o.group(1) != m_r.group(1):
            return False
        rest_o, rest_r = m_o.group(2), m_r.group(2)
        for a, b in (("☀️ ", "🌙"), ("☀️", "🌙")):
            if rest_o.startswith(a) and rest_r.startswith(b)                     and rest_o[len(a):].lstrip() == rest_r[len(b):].lstrip():
                self.emoji_toleriert += 1
                return True
        # Zweite und dritte datierte Toleranz, beide vom 2026-09-07 und beide aus
        # demselben Nutzer-Auftrag ("den Chip-Verbrauch sauber im Log", "fuer das
        # bonuschip symbol ueberall 🎴"): die Chip-Zeile hat seither (a) das Symbol
        # 🎴 statt 🎫 und (b) die verbrauchten Plaettchen in Klammern. Ein Log VON
        # DAVOR hat beides nicht. Ohne diese Toleranzen waere jede aeltere Partie
        # mit einer Chip-Vollendung unreplaybar. Eng gehalten: nur auf der
        # Chip-Zeile, und der Rest muss zeichengleich bleiben.
        if rest_o.startswith("🎫") and rest_r.startswith("🎴"):
            rest_o_norm = "🎴" + rest_o[len("🎫"):]
            symbol_toleriert = True
        else:
            rest_o_norm = rest_o
            symbol_toleriert = False
        if rest_r.startswith("🎴") and rest_o_norm.startswith("🎴"):
            if rest_o_norm == rest_r:
                self.chip_symbol_toleriert += symbol_toleriert
                return True
            m_use = PATTERNS["_CHIP_USE"].search(rest_r)
            if m_use and rest_r[:m_use.start()].rstrip() + rest_r[m_use.end():] == rest_o_norm:
                self.chip_symbol_toleriert += symbol_toleriert
                self.chip_zusatz_toleriert += 1
                return True
        # Vierte datierte Toleranz (2026-09-10, Nutzer-Entscheid: "Die Reihenfolge
        # der zurueckgelegten Kuppelplatten ist nur fuer den Spieler sichtbar, der
        # sie auch erstellt"). Die Engine schreibt seither nur noch die ANZAHL;
        # jedes Log von DAVOR traegt zusaetzlich "(Reihenfolge): #id (Typ), ...".
        # Ohne diese Toleranz waere jede aeltere Partie mit einem Stapelzug
        # dauerhaft unreplaybar (16 Logdateien am 2026-09-10, u.a. die Fixtures
        # der Kuppelstapel-Prereg und evaluations/artifacts/claude_play/g01).
        #
        # Eng gehalten: beide Seiten muessen die Rueckleg-Zeile sein, die Anzahl
        # muss uebereinstimmen, und nur die ALTE Seite darf die Liste tragen.
        # Was dabei aufgegeben wird: die Textprobe kann eine abweichende
        # Rueckleg-REIHENFOLGE nicht mehr melden. Diese Pruefung wandert auf den
        # ID-Weg -- `resolve_dome` uebernimmt `return_order` aus der `#a`-Zeile,
        # wo sie steht; fehlt sie (Arena-/KI-Log), ist die Reihenfolge ohnehin
        # kanonisch (game.rs::generate_draw_stack_moves).
        m_ret_o = PATTERNS["DOME_RETURN_TO_STACK"].match(rest_o)
        m_ret_r = PATTERNS["DOME_RETURN_TO_STACK"].match(rest_r)
        if (m_ret_o and m_ret_r and m_ret_o.group("n") == m_ret_r.group("n")
                and m_ret_r.group("liste") is None and m_ret_o.group("liste") is not None):
            self.return_list_tolerated += 1
            return True
        return False

    # ── zentrale Anwendung + exakte Textvalidierung ─────────────────────────
    def _call_and_check(self, g, lines: list[LogLine], li: int, method: str, args: tuple, kwargs: dict):
        """Fuehrt den Aufruf auf `g` aus und vergleicht die neu erzeugten
        Log-Zeilen exakt (String-Gleichheit, inkl. "[Rn] "-Praefix) gegen
        `lines[li:]`. Gibt (matched: bool, n, new_lines) zurueck -- die
        Mutation von `g` bleibt in JEDEM Fall bestehen (kein Undo in Rust)."""
        before = g.log_len()
        getattr(g, method)(*args, **kwargs)
        # Die Engine schreibt seit PREREG_action_id_logging.md S2 eigene
        # Maschinenzeilen (`#a {...}`) mit in den Strom. `load_log` haelt sie
        # aus `lines` heraus (sie stehen in `hints`), also muessen sie auch
        # hier raus -- sonst verschiebt sich der Vergleich um genau eine Zeile
        # und JEDER Zug meldet Divergenz.
        new_lines = [l for l in g.log_since(before) if not l.startswith("#a ")]
        n = len(new_lines)
        if li + n > len(lines):
            return False, n, new_lines
        matched = all(self._lines_equal(lines[li + k].raw, new_lines[k]) for k in range(n))
        return matched, n, new_lines

    def apply(self, lines: list[LogLine], li: int, method: str, *args, **kwargs) -> int:
        """Ein EINDEUTIGER Aufruf (kein Kandidaten-Set): anwenden + validieren."""
        matched, n, new_lines = self._call_and_check(self.g, lines, li, method, args, kwargs)
        if not matched:
            expected = [lines[li + k].raw for k in range(min(n, len(lines) - li))] if li < len(lines) else []
            raise ReplayDivergence(
                f"Divergenz bei Original-Zeile {li} (Runde {lines[li].round_num if li < len(lines) else '?'}) "
                f"nach {method}{args}:\n  erwartet: {expected!r}\n  Replay:   {new_lines!r}"
            )
        self.action_log.append((method, args, kwargs))
        return li + n

    def apply_ambiguous(self, lines: list[LogLine], li: int, method: str, candidates: list[tuple]) -> int:
        """Mehrere strukturell gleichwertige Kandidaten (z.B. moon_order-
        Permutationen): auf einer frischen Kopie (exakt bis hierher
        nachgespielt) je Kandidat testen, welcher die Original-Log-Zeilen ab
        `li` exakt reproduziert -- der Gewinner wird auf die echte Instanz
        angewendet."""
        if len(candidates) == 1:
            args, kwargs = candidates[0]
            return self.apply(lines, li, method, *args, **kwargs)
        for args, kwargs in candidates:
            trial = self._fresh_game()
            matched, n, _ = self._call_and_check(trial, lines, li, method, args, kwargs)
            if matched:
                _matched2, n2, _ = self._call_and_check(self.g, lines, li, method, args, kwargs)  # auf Original anwenden
                self.action_log.append((method, args, kwargs))
                return li + n2
        raise ReplayDivergence(
            f"Mehrdeutiger Zug ({method}, {len(candidates)} Kandidaten) bei Original-Zeile {li} "
            f"(Runde {lines[li].round_num}) -- keiner reproduziert den Original-Log exakt."
        )

    # ── Hilfsfunktionen (implizite, unlogged Zwischenzuege) ─────────────────
    def ensure_drafting_actor(self, target: int, li: int = -1):
        guard = 0
        while self.g.phase() == "drafting" and self.g.current_player() != target:
            guard += 1
            if guard > 4:
                raise ReplayDivergence(f"Zeile {li}: ensure_drafting_actor: Spieler {target} nach {guard} Pass-Versuchen nicht erreicht.")
            before = self.g.log_len()
            self.g.apply_pass()
            # Seit 2026-09-07 schreibt die Engine den Pass als eigene Zeile
            # (game.rs Action::Pass, Kategorie PASS). Hier wird ein IMPLIZITER
            # Pass nachgespielt (altes Log ohne Pass-Zeilen); seine Zeile steht
            # nicht im Original und bleibt darum ausserhalb des Vergleichs --
            # `_call_and_check` misst ab dem naechsten `log_len()`. Alles andere
            # als genau diese eine Pass-Zeile (oder keine, altes Wheel) ist Drift.
            extra = [l for l in self.g.log_since(before) if not l.startswith("#a ")]
            body = (ROUND_PREFIX.match(extra[0]).group(2) if extra and ROUND_PREFIX.match(extra[0]) else (extra[0] if extra else ""))
            if extra and not (len(extra) == 1 and classify(body)[0] == "PASS"):
                raise ReplayDivergence(f"Zeile {li}: apply_pass() hat unerwartet Log-Zeilen erzeugt: {extra!r}")
            self.action_log.append(("apply_pass", (), {}))

    def end_tiling_cascade(self, lines: list[LogLine], li: int) -> int:
        """Rundenende: beide Spieler beenden ihr Tiling (mind. der letzte
        Aufruf loest execute_end_tiling aus -- Strafen, Rundenwechsel/Ende).

        WICHTIG (empirisch entdeckt): `apply_tiling`/`end_tiling` nehmen den
        Spieler-Index EXPLIZIT entgegen (siehe py.rs) -- Tiling-Zuege sind
        NICHT an `current_player` gebunden (anders als Drafting), Spieler
        koennen ihre volle Reihen in beliebiger Reihenfolge/Verzahnung legen.
        Deshalb hier beide Spieler unconditional in fester Reihenfolge
        beenden, statt `current_player` zu verfolgen."""
        before = self.g.log_len()
        cascade_calls = []
        for player in (0, 1):
            if self.g.phase() != "tiling":
                break
            if self.g.pending_tiling_count(player) != 0:
                raise ReplayDivergence(
                    f"Zeile {li}: Spieler {player} hat beim Rundenende noch offene Tiling-Zuege."
                )
            self.g.end_tiling(player)
            cascade_calls.append(player)
        after = self.g.log_len()
        new_lines = self.g.log_since(before)
        n = len(new_lines)
        if li + n > len(lines) or any(lines[li + k].raw != new_lines[k] for k in range(n)):
            raise ReplayDivergence(
                f"Divergenz in der Rundenende-Kaskade ab Original-Zeile {li} (Runde {lines[li].round_num}):\n"
                f"  erwartet: {[lines[li + k].raw for k in range(min(n, len(lines) - li))]!r}\n"
                f"  Replay:   {new_lines!r}"
            )
        for p in cascade_calls:
            self.action_log.append(("end_tiling", (p,), {}))
        return li + n

    def maybe_silent_chip_complete(self, actor: int, pattern_row: int) -> bool:
        """Entdeckte Logging-Asymmetrie: der MENSCH-Pfad `apply_tiling_chips`
        (py.rs) loggt "🎴 ... komplettiert Reihe N ...", aber der KI-Pfad
        (`ai_tiling_step` -> `TilingStep::Chips` -> `apply_bonus_chips_with`,
        round_end.rs) tut das NICHT -- die KI kann also eine Musterreihe
        per Bonuschip vervollstaendigen, OHNE dass eine Log-Zeile dafuer
        entsteht. Erkennung: Zielreihe der kommenden Tiling-Aktion ist noch
        nicht voll -- dann hier nachholen (die erzeugte "🎴"-Zeile wird
        bewusst NICHT gegen das Original geprueft, da sie dort fehlt; das
        Ereignis wird stattdessen in `silent_chip_gaps` vermerkt und im
        Report transparent gemacht).

        NACHTRAG 2026-08-30: dieser Pfad haengt jetzt am SELBEN Chip-Plan wie
        `apply_chip_completion`. Grund ist eine Messung an 20 Arena-Partien
        (`paired_arena_env_imm_netvnet.json`): dort laufen ALLE
        Chip-Vollendungen still (0 geloggte gegen 14 stille in den drei
        abbrechenden Partien), eben weil KEINE Chip-Zeile entsteht -- die
        Plan-Suche aus cf53aab konnte sie darum nie erreichen, obwohl das
        Problem identisch ist: `apply_tiling_chips` waehlt greedy, die KI
        waehlt exakt. Ohne Plan-Eintrag bleibt es greedy, Bestandsverhalten
        also byte-gleich; nur der Fehlerfall bekommt eine zweite Chance.
        Der Logtext beider Engine-Einstiege ist zeichengleich (py.rs:353 vs
        :398), die Zeilen-Gegenprobe sieht den Unterschied darum nicht."""
        st = json.loads(self.g.state_json())
        row = st["players"][actor]["pattern_lines"][pattern_row]
        if row["tiles"] and len(row["tiles"]) == row["capacity"]:
            return False
        k = self.chip_event_idx
        self.chip_event_idx += 1
        # Kandidaten VOR der Anwendung holen (siehe `apply_chip_completion`):
        # danach sind die Indizes verschoben. Eine LEERE Liste ist hier die
        # Signatur des Fehlschlags -- dann ist der Chip-Bestand schon
        # verbrannt, und `_search_chip_plan` muss ein FRUEHERES Ereignis
        # desselben Spielers revidieren.
        cands = json.loads(self.g.chip_allocations_json(actor, pattern_row))
        choice = self.chip_plan.get(k)
        self.chip_events.append(
            {"idx": k, "actor": actor, "row": pattern_row, "cands": cands,
             "choice": choice, "silent": True}
        )
        if choice is None:
            self.g.apply_tiling_chips(actor, pattern_row)
            self.action_log.append(("apply_tiling_chips", (actor, pattern_row), {}))
        else:
            self.chip_plan_used += 1
            self.g.apply_tiling_chips_with(actor, pattern_row, list(choice))
            self.action_log.append(
                ("apply_tiling_chips_with", (actor, pattern_row, list(choice)), {})
            )
        self.silent_chip_gaps.append((self.g.round_number(), actor, pattern_row))
        return True

    @staticmethod
    def _chip_label_from_hand(hand: list, indices) -> str:
        """Gegenstueck zu `round_end::chips_label` (engine/src/round_end.rs): aus der
        Hand (Liste von {"colors": [...]}) und den Handindizes die Beschriftung bauen,
        die die Engine in die Logzeile schreibt. Aufsteigende Indizes, mehrfarbige
        Chips mit `+`."""
        idx = sorted(set(indices))
        parts = []
        for i in idx:
            if 0 <= i < len(hand):
                parts.append("+".join((hand[i] or {}).get("colors") or []))
        return f"{len(parts)} Plättchen: {', '.join(parts)}"

    def _chip_choice_from_log(self, body: str, actor: int, cands: list) -> list | None:
        """Die im Log genannte Chip-Auswahl unter den Kandidaten wiederfinden.

        Seit 2026-09-07 (Nutzer) nennt die Vollendungs-Zeile die verbrauchten
        Plaettchen. Damit entfaellt fuer neue Logs das Raten samt Backtracking, das
        `chip_plan` betreibt -- und mit ihm der Vorfall vom 2026-08-29, bei dem
        greedy Chips verbrannte, die der echte Spieler behalten hatte. Gibt `None`
        zurueck, wenn die Zeile keinen Zusatz traegt (Altlog) oder keine eindeutige
        Zuordnung moeglich ist; dann bleibt es beim Bestandsverhalten.
        """
        m = PATTERNS["_CHIP_USE"].search(body)
        if not m or not cands:
            return None
        want = f"{m.group('n')} Plättchen: {m.group('colors')}"
        try:
            hand = (json.loads(self.g.state_json())["players"][actor].get("bonus_chips") or [])
        except Exception:
            return None
        matches = [c for c in cands if self._chip_label_from_hand(hand, c) == want]
        if not matches:
            return None
        # Mehrere Kandidaten koennen dieselbe FARB-Signatur haben (zwei rote Chips
        # sind fuer Regel und Log ununterscheidbar). Fuer den Replay ist das
        # gleichwertig; der erste wird genommen, und die Zahl wird berichtet.
        if len(matches) > 1:
            self.chip_log_mehrdeutig += 1
        return matches[0]

    def apply_chip_completion(self, lines: list[LogLine], li: int, actor: int, pattern_row: int) -> int:
        """Eine geloggte Chip-Vollendung nachspielen -- die Stelle, an der das
        Log SCHWEIGT.

        Die Engine kennt zwei Wege, eine Reihe mit Chips zu fuellen, und sie
        waehlen unterschiedlich: der Menschen-Einstieg `apply_tiling_chips`
        (py.rs) waehlt GREEDY (`round_end.rs::greedy_chip_indices`: ohne zwei
        farbgleiche schlicht die ersten drei der Hand), die KI dagegen exakt
        (Solver-Schritt `TilingStep::Chips` -> `apply_bonus_chips_with`). Die
        Logzeile nennt nur die Reihe, nie die verbrauchten Chips -- welche
        Auswahl real getroffen wurde, ist aus dem Log NICHT rekonstruierbar.

        Folge (Vorfall 2026-08-29, `docs/pitfalls.md`): greedy verbrennt
        Chips, die der echte Spieler behalten hatte, und Runden spaeter wird
        eine real gespielte Vollendung unmoeglich -- `game_20260823_085652`
        brach so in Runde 5 ab. Deshalb ist die Wahl hier ein PLAN, den
        `run()` bei einem spaeteren Fehlschlag revidieren kann; ohne Eintrag
        bleibt es beim Bestandsverhalten (greedy), damit bisher saubere
        Partien byte-gleich replayen.

        WICHTIG: Die rekonstruierte Chip-Historie ist damit eine PLAUSIBLE,
        nicht die tatsaechliche -- sie erfuellt dieselben Regeln und dasselbe
        Log, aber welche Chips real lagen, bleibt unbekannt. Das ist
        relevant, weil das Netz Chips als Merkmal sieht (`features.rs`).
        """
        k = self.chip_event_idx
        self.chip_event_idx += 1
        # Kandidaten VOR der Anwendung holen: `apply_bonus_chips_with`
        # entfernt die Chips, danach sind alle Indizes verschoben.
        cands = json.loads(self.g.chip_allocations_json(actor, pattern_row))
        # Vorrang: was im Log steht (seit 2026-09-07), dann der Plan, dann greedy.
        aus_log = self._chip_choice_from_log(lines[li].body if li < len(lines) else "", actor, cands)
        choice = aus_log if aus_log is not None else self.chip_plan.get(k)
        if aus_log is not None:
            self.chip_aus_log += 1
        self.chip_events.append(
            {"idx": k, "actor": actor, "row": pattern_row, "cands": cands,
             "choice": choice, "silent": False, "aus_log": aus_log is not None}
        )
        if choice is None:
            return self.apply(lines, li, "apply_tiling_chips", actor, pattern_row)
        self.chip_plan_used += 1
        return self.apply(lines, li, "apply_tiling_chips_with", actor, pattern_row, list(choice))

    def apply_end_scoring(self, lines: list[LogLine], li: int) -> int:
        before = self.g.log_len()
        self.g.end_scoring_json()
        after = self.g.log_len()
        new_lines = self.g.log_since(before)
        n = len(new_lines)
        if li + n > len(lines) or any(lines[li + k].raw != new_lines[k] for k in range(n)):
            raise ReplayDivergence(
                f"Divergenz bei der Endwertung ab Original-Zeile {li} (Runde {lines[li].round_num}):\n"
                f"  erwartet: {[lines[li + k].raw for k in range(min(n, len(lines) - li))]!r}\n"
                f"  Replay:   {new_lines!r}"
            )
        self.action_log.append(("end_scoring_json", (), {}))
        return li + n

    # ── Oracle-Hook ──────────────────────────────────────────────────────────
    def maybe_oracle(self, actor: int, kind: str, played_desc: str, fields: dict):
        self.turn_idx += 1
        rec = OracleRecord(
            turn_idx=self.turn_idx, round_num=self.g.round_number(), actor=actor,
            actor_name=self.players[actor], kind=kind, played_desc=played_desc,
        )
        if self.g.phase() != "drafting":
            rec.reason = f"Phase '{self.g.phase()}' statt drafting (unerwartet)"
            self.oracle_records.append(rec)
            return
        # --dump-states (2026-08-18, Nutzer-Auftrag "die Partien als
        # AUSGANGSSTELLUNG hernehmen, um Drafting und Tiling zu debuggen"):
        # der Zustand wird VOR allen Frueh-Ausstiegen geschrieben, damit auch
        # Runde 5 und `--no-oracle` einen Pruefstand liefern. Rein additiv --
        # ohne den Schalter aendert sich nichts.
        if self.dump_fh is not None:
            self.dump_fh.write(json.dumps({
                "turn": self.turn_idx, "round": rec.round_num, "kind": kind,
                "player": rec.actor,
                "played": rec.played_desc,
                "fields": fields,
                "state": json.loads(self.g.state_json()),
            }, ensure_ascii=False) + chr(10))
        if rec.round_num >= 5:
            rec.reason = "Runde 5 -- exakter Alpha-Beta-Solver (round5.rs), nicht netz-oracle-bewertet"
            self.oracle_records.append(rec)
            return
        if not self.do_oracle:
            rec.reason = "--no-oracle"
            self.oracle_records.append(rec)
            return
        # 2026-09-10 (PREREG_dome_stack_information_sets.md par.12): das Orakel
        # bekommt den EXAKTEN Zustand (verdeckte Reihenfolgen, Wissensbloecke),
        # sobald das Wheel `state_json_exact` kennt. Vorher lief es auf dem
        # Frontend-JSON, also auf der Pool-Maske mit Neumischung -- der POST-Lauf
        # des Kuppelstapel-Umbaus war damit byte-gleich zum PRE-Lauf (16:30).
        # Alt-Wheel: Rueckfall auf den bisherigen Weg, im Record vermerkt.
        exact_fn = getattr(self.g, "state_json_exact", None)
        state_json = exact_fn() if exact_fn is not None else self.g.state_json()
        rec.state_exact = exact_fn is not None
        seed = deterministic_seed(self.log_name, self.turn_idx)
        try:
            out = evaluate_oracle(state_json, self.model_path, self.sims, self.c_puct, seed, kind, fields)
        except Exception as e:  # defensiv, Praezedenz build_frozen_oracle_labels.py
            rec.reason = f"Fehler: {e}"
            self.oracle_records.append(rec)
            return
        rec.num_actions = out.get("num_actions") or 0
        rec.root_value = out.get("root_value")
        if "error" in out:
            rec.reason = out["error"]
        else:
            rec.evaluated = True
            rec.played_rank = out["played_rank"]
            rec.played_q = out["played_q"]
            rec.top_q = out["top_q"]
            rec.top_desc = out["top_desc"]
            rec.delta_win_pct = out["delta_win_pct"]
            rec.ambiguous_match = out.get("ambiguous_match", False)
        self.oracle_records.append(rec)

    # ── Aktions-Hinweis (#a) ─────────────────────────────────────────────────
    def hint_for(self, li: int, typ: str) -> dict | None:
        """Die `#a`-Nutzlast vor Zeile `li`, sofern sie zum erwarteten
        Aktionstyp passt. `None` heisst: kein Hinweis vorhanden (altes Log,
        Arena-Log, KI-Stapelzug) -- der Aufrufer faellt dann auf den Textweg
        zurueck. Ein Hinweis mit ANDEREM Typ wird ebenfalls verworfen, statt
        ihn zu erzwingen: das waere genau die Sorte stiller Ersatzwahl, gegen
        die diese Registrierung angetreten ist."""
        for h in self.hints.get(li, []):
            a = h.get("a") or {}
            if a.get("type") == typ and isinstance(h.get("id"), int):
                return h
        return None

    def derive_moon_order_from_nodes(self, lines: list[LogLine], li: int, hint: dict) -> list | None:
        """Gespielte Mondstapel-Reihenfolge (unten -> oben) eines Netz-Steinzugs
        aus den `choose_moon_top`-Zeilen, die ihm folgen; `None`, wenn keine da
        sind oder sie nicht zum Hinweis passen.

        Woher die Zeilen kommen: spielt eine Seite mit den Zusatzknoten (Weg A,
        PREREG_moon_stack_order.md par.12.2), legt der Steinzug die Reststeine
        NICHT ab (game.rs:1125-1133, `pending_moon_order`), sondern derselbe
        Spieler waehlt sie mit `Action::ChooseMoonTop` von OBEN nach unten
        (moves.rs:110-125); jede Wahl schreibt im Netz-Pfad eine eigene
        `#a`-Zeile (py.rs:1185-1189) mit demselben `p` (py.rs:904-910 nimmt
        `current_player`, der bis zum letzten Teilzug nicht wechselt,
        game.rs:1156-1168). Die `moon_order` im Steinhinweis bleibt dabei die
        kanonische des gewaehlten Zugs (self_play.rs:368), also die
        Fabrik-Reihenfolge der Reste (validation.rs:176-183) -- dieselbe
        Folge, die die Engine als `remaining` haelt (factory.rs:54-55,
        execution.rs:207-213).

        Regel, wie die Engine sie anwendet: `resolved_bottom_up`
        (moves.rs:132-136) = verbleibende Reste in ihrer Folge plus die
        gewaehlten Farben UMGEKEHRT; entfernt wird je Wahl das ERSTE
        Vorkommen der Farbe (game.rs:1145 `position`, game.rs:1154 `remove`).

        Gesucht wird in Dateireihenfolge ab dem Steinhinweis: erst die
        restlichen Nutzlasten vor Zeile `li`, dann die vor jeder folgenden
        Textzeile. Schluss bei der ersten Nutzlast, die kein `choose_moon_top`
        DESSELBEN Spielers ist, nach der ersten `Mond-Stapel`-Zeile (die
        Knoten stehen vor ihr, execution.rs:122-131) und an der naechsten
        primaeren Aktionszeile. Fremde Knoten werden also nie verwendet."""
        base = (hint.get("a") or {}).get("moon_order")
        if not isinstance(base, list) or len(base) < 2:
            return None
        player = hint.get("p")
        nodes: list = []

        def node_color(h: dict):
            a = h.get("a") or {}
            if a.get("type") != "choose_moon_top" or h.get("p") != player:
                return None
            return a.get("color")

        own = self.hints.get(li, [])
        start = next((k for k, h in enumerate(own) if h is hint), len(own) - 1) + 1
        stopped = False
        for h in own[start:]:
            c = node_color(h)
            if c is None:
                stopped = True
                break
            nodes.append(c)
        j = li + 1
        while not stopped and j < len(lines):
            for h in self.hints.get(j, []):
                c = node_color(h)
                if c is None:
                    stopped = True
                    break
                nodes.append(c)
            cat, _ = classify(lines[j].body)
            if cat == "MOON_STACK_INFO" or cat in PRIMARY_CATEGORIES:
                break
            j += 1
        if not nodes:
            return None
        rest = list(base)
        for c in nodes:
            if c not in rest:
                return None
            rest.remove(c)
        return rest + list(reversed(nodes))

    # ── Stein-Zug: Quelle/Kandidaten aufloesen ──────────────────────────────
    def resolve_stone(self, lines: list[LogLine], li: int, m: re.Match, is_global: bool, actor: int) -> int:
        color = m.group("color")
        dest = m.group("dest")
        row = -1 if dest == "Strafleiste" else int(dest.split(" ")[1]) - 1

        if is_global:
            factory_id = None
            expected = {"SMALL_FACTORY_MOON"}
        else:
            src = m.group("src")
            factory_id = None if src == "GF" else int(src[1:])
            key = "GF" if factory_id is None else factory_id
            if not self.sun_used[key]:
                expected = {"LARGE_FACTORY_SUN"} if factory_id is None else {"SMALL_FACTORY_SUN"}
            else:
                expected = {"LARGE_FACTORY_MOON"} if factory_id is None else {"SMALL_FACTORY_MOON"}

        st = json.loads(self.g.state_json())

        # ── ID-WEG (PREREG_action_id_logging.md S3) ──────────────────────────
        # Liegt ein `#a`-Hinweis vor, wird die aufgezeichnete Aktion ANGEWANDT
        # statt aus der Prosa erraten. Das erledigt genau die drei Ebenen, die
        # am 2026-08-18 gekippt sind (par.1): das Emoji bestimmt den Aktionstyp
        # nicht, "von GF" bestimmt die Quelle nicht, und eine gueltige, aber nie
        # GENERIERTE Aktion (`LargeFactoryMoon`) fehlt in der Kandidatenliste.
        # Die ID kommt aus `valid_moves` (Stueck S1) und ist damit dieselbe
        # Zahl, gegen die der Policy-Kopf trainiert.
        #
        # WICHTIG -- die ID ist NICHT eindeutig: `moon_order` fliesst nicht in
        # sie ein (net_mcts.rs:1824). Der Hinweis traegt die Reihenfolge
        # deshalb in seinen kanonischen Feldern mit; sie wird hier bevorzugt,
        # und wenn sie nicht passt, bleibt die Permutations-Disambiguierung
        # weiter unten als Netz darunter.
        hint = self.hint_for(li, "stone")
        if hint is not None:
            per_id = [mv for mv in st["valid_moves"] if mv.get("id") == hint["id"]]
            if per_id:
                self.hint_used += 1
                ha = hint["a"]
                cand_calls = []
                # Mondknoten (Befund 2026-10-08, PREREG_claude_play_interface.md
                # par.14a Werkzeug-Befund 1): bei einem Netz-Steinzug traegt
                # `moon_order` im Hinweis nur die KANONISCHE Restreihenfolge; die
                # gespielte steht in den folgenden `choose_moon_top`-Zeilen.
                # Sie geht als ERSTER Kandidat voran, danach unveraendert Hinweis
                # und kanonische Reihenfolge. Ohne Knotenzeilen ist die Liste
                # Eintrag fuer Eintrag die alte.
                node_order = self.derive_moon_order_from_nodes(lines, li, hint)
                if node_order is not None:
                    self.moon_order_from_nodes += 1
                # Exakte Reihenfolge aus dem Hinweis zuerst, danach die
                # kanonische je Kandidat -- niemals raten, nur ordnen.
                for mv in sorted(per_id, key=lambda m: 0 if m["source"] == ha.get("source") else 1):
                    orders = []
                    if node_order is not None and sorted(node_order) == sorted(mv["moon_order"]):
                        orders.append(list(node_order))
                    if isinstance(ha.get("moon_order"), list) and list(ha["moon_order"]) not in orders:
                        orders.append(list(ha["moon_order"]))
                    if list(mv["moon_order"]) not in orders:
                        orders.append(list(mv["moon_order"]))
                    for o in orders:
                        cand_calls.append(((mv["source"], mv["color"], mv["row"],
                                            mv["factory_id"], o), {}))
                # `sun_used` weiterfuehren -- nur der Textweg liest es, aber
                # ein Log kann beide Wege mischen (Arena-Zeilen ohne Hinweis).
                if cand_calls and cand_calls[0][0][0] in ("SMALL_FACTORY_SUN", "LARGE_FACTORY_SUN"):
                    self.sun_used["GF" if factory_id is None else factory_id] = True
                return self.apply_ambiguous(lines, li, "apply_stone", cand_calls)
            raise ReplayDivergence(
                f"Zeile {li} (Runde {lines[li].round_num}): Aktions-ID {hint['id']} "
                f"aus dem Log ist hier nicht legal. Verfuegbare Stein-IDs: "
                + ", ".join(sorted({str(mv['id']) for mv in st['valid_moves'] if mv['type'] == 'stone'}))
            )
        self.hint_missing += 1
        # ── TEXTWEG (Rueckfall: alte Logs, Arena-Logs, KI-Stapelzug) ─────────

        candidates = [
            mv for mv in st["valid_moves"]
            if mv["type"] == "stone" and mv["color"] == color and mv["row"] == row
            and mv["factory_id"] == factory_id and mv["source"] in expected
        ]
        if not candidates:
            # QUELLEN-TOLERANTER RUECKFALL (2026-08-18): das Log-Emoji ist KEIN
            # verlaesslicher Indikator des Aktionstyps, und "von GF" ist keiner
            # der Quelle. Nachgewiesen an game_20260818_200516_seed585858:
            # dieselbe Lage -- Rest der grossen Fabrik im Mondpool,
            # Startspielerstein vergeben (laut engine_manual.md:118 NUR bei
            # einer Mond-Entnahme) -- steht in Runde 1 (Zeilen 15/20/21) mit
            # SONNE und in Runde 2 (Zeilen 78/79/80) mit MOND im Log. Zudem
            # traegt Aktion C (Mond ueber alle Fabriken + GF-Mondpool) intern
            # `SMALL_FACTORY_MOON` mit `factory_id=None`, passt also nicht zu
            # den LARGE_*-Quellen, die "von GF" erwarten laesst.
            # Deshalb: ueber ALLE Quellen suchen, `expected` nur noch als
            # Sortier-Praeferenz. Farbe, Reihe und factory_id bleiben harte
            # Bedingungen -- die Zuordnung wird also nicht beliebig.
            candidates = sorted(
                (mv for mv in st["valid_moves"]
                 if mv["type"] == "stone" and mv["color"] == color and mv["row"] == row
                 and mv["factory_id"] == factory_id),
                key=lambda mv: 0 if mv["source"] in expected else 1,
            )
        if not candidates:
            # Diagnose statt Raten (2026-08-18): die verfuegbaren Stein-Zuege
            # mitgeben, sonst ist die Divergenz nicht aufzuklaeren.
            verf = [
                f"{mv['source']}/f{mv['factory_id']}/{mv['color']}/r{mv['row']}"
                for mv in st["valid_moves"] if mv["type"] == "stone"
            ]
            raise ReplayDivergence(
                f"Zeile {li} (Runde {lines[li].round_num}): kein passender Stein-Zug: "
                f"color={color} row={row} factory_id={factory_id} is_global={is_global} "
                f"erwartet={expected}  |  verfuegbar ({len(verf)}): " + ", ".join(sorted(set(verf))[:24])
            )

        if candidates[0]["source"] in ("SMALL_FACTORY_SUN", "LARGE_FACTORY_SUN"):
            key = "GF" if factory_id is None else factory_id
            self.sun_used[key] = True

        # `generate_valid_moves` (validation.rs) liefert je (Fabrik,Farbe,Reihe)
        # NUR EINE kanonische moon_order -- validate_move akzeptiert aber JEDE
        # Permutation desselben Multisets (siehe validation.rs::validate_small_sun,
        # Multiset-Vergleich). Das reale Spiel (Server/UI) kann eine ANDERE
        # gueltige Reihenfolge gewaehlt haben -- daher hier alle distinkten
        # Permutationen als Kandidaten generieren und ueber die Original-Log-
        # Zeilen (naechste "Mond-Stapel"-Zeile zeigt die tatsaechliche
        # Reihenfolge) disambiguieren.
        cand_calls = []
        seen_orders: set[tuple] = set()
        for cand in candidates:
            base_order = cand["moon_order"]
            if len(base_order) >= 2:
                perms = set(itertools.permutations(base_order))
            else:
                perms = {tuple(base_order)}
            for perm in perms:
                key2 = (cand["source"], cand["color"], cand["row"], cand["factory_id"], perm)
                if key2 in seen_orders:
                    continue
                seen_orders.add(key2)
                cand_calls.append(((cand["source"], cand["color"], cand["row"], cand["factory_id"], list(perm)), {}))

        # NACHGESTELLTE RETTUNGS-KANDIDATEN (par.8 Punkt 1 der Registrierung).
        # Die Kandidatenliste oben kommt aus `valid_moves`, also aus dem
        # GENERATOR -- und der erzeugt Mond-Entnahmen ausschliesslich in der
        # globalen Form (validation.rs:214). Die TEIL-Entnahmen
        # (`LargeFactoryMoon`, `SmallFactoryMoon` mit factory_id) werden vom
        # Validator aber AKZEPTIERT und sind ueber die API im Menschenspiel
        # entstanden. Genau daran scheitert `game_20260818_200516_seed585858`:
        # der Textweg griff zur globalen Mond-Entnahme, also zu einer ANDEREN
        # Aktion, und das fiel erst drei Zeilen spaeter auf.
        #
        # Warum das gefahrlos ist: `apply_ambiguous` probiert JEDEN Kandidaten
        # auf einer frischen Kopie und verlangt, dass er die Original-Zeilen
        # EXAKT reproduziert. Ein zusaetzlicher Kandidat kann also nie eine
        # falsche Wahl herbeifuehren -- er kann nur einen Fall retten, den der
        # Generator nicht abdeckt. Deshalb steht er HINTEN.
        #
        # Nur fuer das schlichte Format (`is_global == False`), und nur fuer
        # neue Logs unnoetig: dort greift der ID-Weg weiter oben.
        if not is_global:
            teil_quelle = "LARGE_FACTORY_MOON" if factory_id is None else "SMALL_FACTORY_MOON"
            if not any(c[0][0] == teil_quelle and c[0][3] == factory_id for c in cand_calls):
                cand_calls.append(((teil_quelle, color, row, factory_id, []), {}))

        return self.apply_ambiguous(lines, li, "apply_stone", cand_calls)

    # ── Kuppel-Zug ────────────────────────────────────────────────────────────
    def resolve_dome(self, lines: list[LogLine], li: int, tile_id: int, slot_row: int, slot_col: int, rotation: int) -> int:
        st = json.loads(self.g.state_json())
        vm = st["valid_moves"]
        if any(mv["type"] == "dome_stack_choose" and mv["chosen_id"] == tile_id
               and mv["slot_row"] == slot_row and mv["slot_col"] == slot_col and mv["rotation"] == rotation
               for mv in vm):
            # Rueckleg-Reihenfolge: seit dem Nutzer-Entscheid 2026-09-10 nennt die
            # Textzeile sie nicht mehr (sie ist nur fuer den ziehenden Spieler
            # sichtbar), also kommt sie aus der `#a`-Zeile -- dort steht sie seit
            # PREREG_action_id_logging.md S2 im Feld `return_order`
            # (py.rs::apply_dome_stack_choose). Fehlt der Hinweis (Arena-/KI-Log,
            # Log vor S2), bleibt es beim Default der Engine: die kanonische
            # Ziehreihenfolge, die die KI ohnehin spielt
            # (game.rs::generate_draw_stack_moves).
            h = self.hint_for(li, "dome_stack_choose")
            ro = (h.get("a") or {}).get("return_order") if h else None
            if isinstance(ro, list):
                self.return_order_from_hint += 1
                return self.apply(lines, li, "apply_dome_stack_choose", tile_id, slot_row, slot_col,
                                  rotation, return_order=[int(x) for x in ro])
            return self.apply(lines, li, "apply_dome_stack_choose", tile_id, slot_row, slot_col, rotation)
        if any(mv["type"] == "dome_display" and mv["tile_id"] == tile_id
               and mv["slot_row"] == slot_row and mv["slot_col"] == slot_col and mv["rotation"] == rotation
               for mv in vm):
            return self.apply(lines, li, "apply_dome", tile_id, slot_row, slot_col, rotation)
        raise ReplayDivergence(
            f"Zeile {li} (Runde {lines[li].round_num}): kein passender Kuppel-Zug: "
            f"tile={tile_id} slot=({slot_row},{slot_col}) rot={rotation}"
        )


# ═══════════════════════════════════════════════════════════════════════════
# Haupt-Treiber
# ═══════════════════════════════════════════════════════════════════════════

#: Deckel der Chip-Plan-Suche (siehe `_search_chip_plan`). Jeder Versuch ist
#: ein kompletter, orakelfreier Replay (Groessenordnung Sekunden); 60 reichen
#: fuer die real vorkommenden Faelle um Groessenordnungen -- die Partie, an der
#: die Suche entstand, war beim ERSTEN Rueckzug geloest.
MAX_CHIP_PLAN_ATTEMPTS = 60


def _replay_once(header: dict, lines: list[LogLine], hints: dict, log_name: str,
                 model_path: Path, sims: int, c_puct: float, do_oracle: bool,
                 n_lines: int, dump_states: str | None, chip_plan: dict[int, list[int]]):
    """Ein vollstaendiger Replay-Durchlauf mit vorgegebenem Chip-Plan.
    Gibt (rep, li, divergence_or_None, chip_failure_or_None) zurueck."""
    rep = Replayer(header, log_name, str(model_path), sims, c_puct, do_oracle,
                   dump_path=dump_states)
    rep.hints = hints
    rep.chip_plan = dict(chip_plan)
    try:
        li = _run_loop(rep, lines, rep.name_to_idx, n_lines, do_oracle, time.time())
    except ReplayDivergence as e:
        li_match = re.search(r"Zeile (\d+)", str(e))
        return rep, (int(li_match.group(1)) if li_match else 0), str(e), None
    except ValueError as e:
        # Die Engine lehnt eine geloggte Chip-Vollendung ab -- das ist der
        # Fall, den die Plan-Suche aufloest (alles andere fliegt weiter).
        if "mit Chips komplettierbar" not in str(e) and "Chip-Auswahl komplettierbar" not in str(e):
            raise
        return rep, 0, None, str(e)
    return rep, li, None, None


def _search_chip_plan(header: dict, lines: list[LogLine], hints: dict, log_name: str,
                      model_path: Path, n_lines: int, first_rep: "Replayer") -> dict | None:
    """Sucht eine Chip-Auswahl-Folge, unter der die Partie durchlaeuft.

    Der Fehlschlag zeigt sich IMMER an einem SPAETEREN Ereignis als dem, das
    ihn verursacht hat (der falsch verbrannte Chip fehlt erst Runden danach),
    darum wird von hinten zurueckgezogen: das juengste Chip-Ereignis
    DESSELBEN Spielers vor dem Fehlschlag bekommt der Reihe nach seine
    Kandidaten (`round_end::chip_allocations`, ueber die Engine geholt -- die
    Regel wird hier NICHT nachgebaut), spaetere Festlegungen fallen dabei
    weg, weil ihre Kandidatenlisten sich mit der Hand aendern.

    Die Suchlaeufe sind bewusst orakelfrei und ohne Zustands-Dump: gefunden
    wird nur der PLAN, den der Aufrufer dann einmal in voller Bestueckung
    faehrt. Gibt den Plan zurueck oder None, wenn keiner gefunden wurde."""
    plan: dict[int, list[int]] = {}
    tried: dict[int, list[list[int]]] = {}
    events = first_rep.chip_events
    attempts = 0

    while attempts < MAX_CHIP_PLAN_ATTEMPTS:
        # Das verursachende Ereignis liegt VOR dem gescheiterten; nur Ereignisse
        # desselben Spielers koennen dessen Chip-Bestand veraendert haben.
        failed = events[-1] if events else None
        if failed is None:
            return None
        actor = failed["actor"]
        target = None
        for ev in reversed(events[:-1]):
            if ev["actor"] != actor:
                continue
            used = tried.setdefault(ev["idx"], [])
            untried = [c for c in ev["cands"] if c not in used]
            if untried:
                target = (ev["idx"], untried[0])
                break
        if target is None:
            return None

        idx, choice = target
        tried[idx].append(choice)
        plan = {k: v for k, v in plan.items() if k < idx}
        plan[idx] = choice
        attempts += 1
        print(f"  Chip-Plan-Suche, Versuch {attempts}: Ereignis {idx} "
              f"(Spieler {actor}) -> Chips {choice}", flush=True)

        rep, _li, div, chip_fail = _replay_once(
            header, lines, hints, log_name, model_path, 1, 1.0, False, n_lines, None, plan
        )
        if chip_fail is None and div is None:
            return plan
        if div is not None:
            # Eine echte Divergenz ist KEIN Chip-Problem -- nicht weitersuchen.
            return None
        events = rep.chip_events
    return None


def run(log_path: Path, model_path: Path, sims: int, c_puct: float, do_oracle: bool,
        limit: int | None, dump_states: str | None = None):
    """Gibt (rep, lines, li_reached, divergence_msg_or_None) zurueck -- wirft
    NICHT bei einer ReplayDivergence, sondern faengt sie ab, damit der
    Aufrufer trotzdem einen (Teil-)Report ueber das bis dahin Erreichte
    schreiben kann (Auftrag: "bei Divergenz praezise abbrechen und
    berichten", nicht einfach nur crashen).

    Scheitert eine geloggte Chip-Vollendung, wird EINMAL eine Plan-Suche
    gefahren (`_search_chip_plan`) und der Lauf mit dem gefundenen Plan
    wiederholt -- ohne Fund bleibt es beim Fehler, nur mit klarer Meldung
    statt rohem ValueError."""
    header, lines, hints = load_log(log_path)
    n_lines = len(lines) if limit is None else min(limit, len(lines))

    rep, li, div, chip_fail = _replay_once(
        header, lines, hints, log_path.name, model_path, sims, c_puct, do_oracle,
        n_lines, dump_states, {}
    )
    if chip_fail is None:
        return rep, lines, li, div

    print(f"  Chip-Vollendung abgelehnt ({chip_fail}) -- suche eine tragfaehige "
          f"Chip-Auswahl (greedy verbrennt die falschen Chips, siehe docs/pitfalls.md)", flush=True)
    if rep.dump_fh is not None:
        rep.dump_fh.close()
    plan = _search_chip_plan(header, lines, hints, log_path.name, model_path, n_lines, rep)
    if plan is None:
        return rep, lines, 0, (
            f"Chip-Vollendung nicht nachspielbar und keine Auswahl-Folge gefunden "
            f"(nach bis zu {MAX_CHIP_PLAN_ATTEMPTS} Versuchen): {chip_fail}"
        )
    print(f"  Chip-Plan gefunden: {plan} -- finaler Lauf in voller Bestueckung", flush=True)
    rep, li, div, chip_fail = _replay_once(
        header, lines, hints, log_path.name, model_path, sims, c_puct, do_oracle,
        n_lines, dump_states, plan
    )
    if chip_fail is not None:
        return rep, lines, 0, f"Chip-Plan trug im finalen Lauf nicht: {chip_fail}"
    return rep, lines, li, div


def _draw_ends_with_stop(lines: list[LogLine], li: int) -> bool:
    """Ob der Stapelzug ab `li` den eigenen Schritt "hoert auf zu ziehen" hat. Das Tor steht nicht im Log-Kopf: der
    Server setzt es fuer Menschen, die Netz-KI je Zug selbst, die Heuristik nie. Umschalten geht nur VOR dem Zug."""
    for line in lines[li:]:
        cat, _ = classify(line.body)
        if cat in ("STACK_STOP", "DOME_PLACE"):
            return cat == "STACK_STOP"
    return False


def _run_loop(rep: "Replayer", lines: list[LogLine], name_to_idx: dict, n_lines: int, do_oracle: bool, t_start: float) -> int:
    li = 0
    n_oracle_done = 0
    while li < n_lines:
        # Diagnosezeilen (DIAGNOSTIC_LINE_MARKERS) gehoeren zu keinem
        # apply_*-Aufruf und stehen immer ZWISCHEN zwei Bloecken -- einfach
        # ueberspringen, statt sie als Aktionszeile zu deuten. Der Skip sitzt
        # hier und nicht in `load_log()`, damit auch die Replay-Wege greifen,
        # die ihre `LogLine`-Liste selbst aus Arena-JSON bauen (z.B.
        # tools/probes/column_completion_legality_probe.py::lines_from_arena_log).
        if is_diagnostic_log_line(lines[li].body):
            li += 1
            continue

        # Die 🏁-Marker-Zeile (Startspielerstein) wird VOR der eigentlichen
        # Aktionszeile geloggt (siehe execution.rs::apply_first_player_marker,
        # aufgerufen aus execute_take VOR dem Aktions-Log) -- fuer die
        # Dispatch-Entscheidung ueberspringen, aber `li` selbst bleibt beim
        # Marker (bzw. der ersten Zeile des Blocks), damit consume_block sie
        # als Teil derselben erzeugten Log-Zeilenfolge mitvalidiert.
        li_disp = li
        cat, m = classify(lines[li_disp].body)
        while cat in SECONDARY_LINE_CATEGORIES:
            li_disp += 1
            if li_disp >= n_lines:
                raise ReplayDivergence(f"Zeile {li}: {cat}-Zeile ohne folgende Aktionszeile.")
            cat, m = classify(lines[li_disp].body)
        cur = lines[li_disp]
        if cat is None or cat not in PRIMARY_CATEGORIES:
            raise ReplayDivergence(
                f"Zeile {li_disp} (Runde {cur.round_num}) nicht als primaere Aktionszeile erkannt: {cur.raw!r}"
            )

        if cat == "GAME_START":
            # Die Zeile wurde bereits durch die PyGame-Konstruktion erzeugt --
            # nur validieren, kein neuer Aufruf noetig.
            new_lines = rep.g.log_since(0)
            if len(new_lines) < 1 or lines[0].raw != new_lines[0]:
                raise ReplayDivergence(f"GAME_START stimmt nicht ueberein: {new_lines!r} vs {lines[0].raw!r}")
            li = 1

        elif cat == "SCORING_CHOICE":
            ids = ast.literal_eval(m.group("ids"))
            li = rep.apply(lines, li, "select_scoring", ids)

        elif cat == "START_TILE":
            actor = name_to_idx[m.group("name")]
            li = rep.apply(lines, li, "apply_start_tile", actor, int(m.group("tile")),
                            int(m.group("row")), int(m.group("col")), int(m.group("rot")))

        elif cat in ("SUN_TAKE", "MOON_GLOBAL_TAKE"):
            actor = name_to_idx[m.group("name")]
            rep.ensure_drafting_actor(actor, li)
            is_global = cat == "MOON_GLOBAL_TAKE"
            # Engine-Fix (mcts.rs::label_search_move) disambiguiert factory_id=None
            # jetzt selbst: "Mondpool" fuer Aktion C (is_global), "GF" nur noch fuer
            # echte Grossfabrik-Ziehungen -- played_key() muss dieselbe Konvention
            # nutzen wie move_key()/STONE_DESC_RE, sonst schlaegt der Oracle-Abgleich
            # fuer JEDEN globalen Mondpool-Zug fehl ("nicht unter Kandidaten identifiziert").
            src_label = "Mondpool" if is_global else m.group("src")
            fields = {"color": m.group("color"), "src": src_label, "dest": m.group("dest")}
            rep.maybe_oracle(actor, "stone", cur.body, fields)
            li = rep.resolve_stone(lines, li, m, is_global, actor)
            n_oracle_done += 1

        elif cat == "STACK_PEEK":
            actor = name_to_idx[m.group("name")]
            rep.ensure_drafting_actor(actor, li)
            if not json.loads(rep.g.state_json()).get("pending_stack_draw") and hasattr(rep.g, "set_stack_stop_node"):
                gate = (actor, _draw_ends_with_stop(lines, li_disp))
                rep.g.set_stack_stop_node(*gate)
                rep.action_log.append(("set_stack_stop_node", gate, {}))  # `_fresh_game` spielt die Liste nach
            rep.maybe_oracle(actor, "dome_stack_peek", cur.body, {})
            li = rep.apply(lines, li, "apply_dome_stack_peek")
            n_oracle_done += 1

        elif cat == "STACK_STOP":
            rep.ensure_drafting_actor(name_to_idx[m.group("name")], li)
            li = rep.apply(lines, li, "apply_dome_stack_stop")

        elif cat == "DOME_PLACE":
            actor = name_to_idx[m.group("name")]
            rep.ensure_drafting_actor(actor, li)
            st = json.loads(rep.g.state_json())
            is_stack = any(mv["type"] == "dome_stack_choose" for mv in st["valid_moves"])
            kind = "dome_stack" if is_stack else "dome_display"
            fields = {"tile": m.group("tile"), "r": m.group("r"), "c": m.group("c")}
            rep.maybe_oracle(actor, kind, cur.body, fields)
            li = rep.resolve_dome(lines, li, int(m.group("tile")), int(m.group("r")), int(m.group("c")), int(m.group("rot")))
            n_oracle_done += 1

        elif cat == "PASS":
            # Eigene Pass-Zeile (Engine seit 2026-09-07). Der Spieler muss dran
            # sein; sonst ist das Log inkonsistent, kein impliziter Pass davor.
            actor = name_to_idx[m.group("name")]
            if rep.g.phase() != "drafting" or rep.g.current_player() != actor:
                raise ReplayDivergence(f"Zeile {li}: Pass-Zeile von {m.group('name')!r}, aber nicht am Zug.")
            li = rep.apply(lines, li, "apply_pass")

        elif cat == "CHIP_TAKE":
            actor = name_to_idx[m.group("name")]
            rep.ensure_drafting_actor(actor, li)
            rep.maybe_oracle(actor, "bonus_chip", cur.body, {"fid": m.group("fid")})
            li = rep.apply(lines, li, "apply_bonus_chip", int(m.group("fid")))
            n_oracle_done += 1

        elif cat == "TILING_PLACE":
            actor = name_to_idx[m.group("name")]
            nxt = lines[li + 1]
            _, score_m = classify(nxt.body)
            if score_m is None or "row" not in score_m.groupdict():
                raise ReplayDivergence(f"Zeile {li}: erwartete TILING_SCORE-Folgezeile fehlt: {nxt.raw!r}")
            pattern_row = int(score_m.group("row")) - 1
            slot_row, slot_col, space_index = int(m.group("r")), int(m.group("c")), int(m.group("si"))
            rep.maybe_silent_chip_complete(actor, pattern_row)
            li = rep.apply(lines, li, "apply_tiling", actor, pattern_row, slot_row, slot_col, space_index)

        elif cat == "CHIPS_COMPLETE":
            actor = name_to_idx[m.group("name")]
            li = rep.apply_chip_completion(lines, li, actor, int(m.group("row")) - 1)

        elif cat in ("ROUND_START", "GAME_OVER", "ROUND_STRAFE", "UNPLACEABLE"):
            rep.round_scores_crosscheck.append((rep.g.round_number(), rep.g.scores()))
            li = rep.end_tiling_cascade(lines, li)
            rep._reset_sun_used()

        elif cat == "FINAL_SCORE":
            li = rep.apply_end_scoring(lines, li)

        else:  # pragma: no cover
            raise ReplayDivergence(f"Unbehandelte Kategorie {cat} bei Zeile {li}: {cur.raw!r}")

        if do_oracle and rep.oracle_records and rep.oracle_records[-1].evaluated:
            elapsed = time.time() - t_start
            print(
                f"  [{n_oracle_done}] Runde {rep.oracle_records[-1].round_num} "
                f"{rep.oracle_records[-1].actor_name}: Rang {rep.oracle_records[-1].played_rank}"
                f"/{rep.oracle_records[-1].num_actions}, "
                f"Δwin%={rep.oracle_records[-1].delta_win_pct:.1f} "
                f"(elapsed={elapsed:.0f}s)",
                flush=True,
            )
        elif li % 20 == 0:
            print(f"  ... Zeile {li}/{n_lines}", flush=True)

    # ALTBESTANDS-KORREKTUR (gefunden 2026-08-18 beim Bau von S3): hier stand
    # `return rep, lines`. Der Aufrufer `run()` legt das Ergebnis aber auf `li`
    # ab und gibt es als `li_reached` weiter -- die "wie weit kam der Replay"-
    # Zahl im Report war auf dem ERFOLGSPFAD also ein Tupel, kein Zeilenindex.
    # Auf dem Divergenzpfad war sie korrekt, deshalb ist es nie aufgefallen.
    return li


def main() -> None:
    # Verzoegerter Import: die Report-Schicht liegt seit 2026-08-18 in einem
    # eigenen Modul und greift ihrerseits auf `classify`/`LogLine`/`ROOT` von
    # hier zurueck. Der Import steht deshalb IN `main()` -- an beiden
    # Modul-Koepfen waere er ein Zyklus (siehe game_log_report.py).
    from game_log_report import build_report

    check_prereqs()
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--log", default=str(ROOT / "static" / "log" / "game_20260725_214038_seed465392.log"))
    ap.add_argument("--model", default=str(DEFAULT_MODEL))
    ap.add_argument("--sims", type=int, default=DEFAULT_SIMS)
    ap.add_argument("--c-puct", type=float, default=DEFAULT_C_PUCT)
    ap.add_argument("--no-oracle", action="store_true", help="nur Parser+Replay, keine Netzsuche (schnell, zum Testen)")
    ap.add_argument("--limit", type=int, default=None, help="nur die ersten N Log-Zeilen verarbeiten (Debug)")
    ap.add_argument("--dump-states", default=None,
                    help="JSONL-Datei mit dem Zustand an JEDEM Entscheidungspunkt "
                         "(Pruefstand fuer Drafting/Tiling-Debugging)")
    ap.add_argument("--oracle-json", default=None,
                    help="JSONL-Datei mit den Oracle-Records (maschinenlesbar; "
                         "Verbraucher: PREREG_human_game_oracle_gap.md par.4)")
    ap.add_argument("--out", default=None, help="Ziel-Markdown-Datei (Default: evaluations/game_analysis/game_analysis_<logname>.md)")
    args = ap.parse_args()

    log_path = Path(args.log)
    out_path = Path(args.out) if args.out else ROOT / "evaluations" / "game_analysis" / f"game_analysis_{log_path.stem.replace('game_', '')}.md"

    print(f"Lade {log_path} ...")
    t0 = time.time()
    rep, lines, li_reached, divergence = run(
        log_path, Path(args.model), args.sims, args.c_puct, not args.no_oracle, args.limit,
        dump_states=args.dump_states
    )
    if getattr(rep, "dump_fh", None) is not None:
        rep.dump_fh.close()
        print(f"  Zustands-Dump: {args.dump_states}")
    if args.oracle_json:
        # Maschinenlesbare Fassung dessen, was der Markdown-Report aus
        # `oracle_records` rendert -- damit die par.4-Klassifikation
        # (PREREG_human_game_oracle_gap.md) nicht den Report parsen muss.
        with open(args.oracle_json, "w", encoding="utf-8") as fh:
            for rec in rep.oracle_records:
                fh.write(json.dumps(dataclasses.asdict(rec), ensure_ascii=False) + "\n")
        print(f"  Oracle-JSONL: {args.oracle_json}")
    elapsed = time.time() - t0
    n_lines_total = len(lines)
    if divergence:
        print(f"\nABBRUCH: {divergence}\n", file=sys.stderr)

    header, _, _ = load_log(log_path)
    report = build_report(header, log_path, rep, divergence, li_reached, n_lines_total, elapsed, lines)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(report, encoding="utf-8")
    print(f"\nReport geschrieben: {out_path}")
    if divergence:
        sys.exit(1)


if __name__ == "__main__":
    main()
