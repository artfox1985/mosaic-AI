"""
Mosaic-AI — Flask API Server (Rust-Engine)

Alle Spiel- und KI-Logik läuft über die Rust-Engine (`mosaic_rust.PyGame`).
Es gibt keinen Python-Engine-/Agenten-Pfad mehr — `engine/` und `agents/`
werden vom Server nicht mehr importiert.

Endpoints:
  POST /api/new_game          — Neues Spiel starten
  GET  /api/state             — Aktuellen State abrufen
  POST /api/move/stone        — Stein-Zug (Aktion B/C)
  POST /api/move/dome                — Kuppelplatte aus Ablage (Aktion A)
  POST /api/move/dome_stack_peek     — Aktion A Schritt 1: verdeckt ziehen (-1Pkt, endet Zug nicht)
  POST /api/move/dome_stack_stop     : Aktion A: aufhoeren, Vorderseiten aufdecken (K2/K4, endet Zug nicht)
  POST /api/move/dome_stack_choose   : Aktion A Schritt 2: (ggf. aufhören +) Platte wählen (beendet Zug)
  POST /api/move/bonus_chip   — Bonusplättchen nehmen (Aktion D)
  POST /api/move/start_tile   — Startkachel platzieren (Vorbereitung)
  POST /api/tiling            — Tiling-Aktion (Phase 2)
  POST /api/end_tiling        — Tiling-Phase abschließen
  GET  /api/ai/config         — KI-Konfiguration abrufen
  POST /api/ai/config         — Schwierigkeit setzen
  POST /api/ai/move           — KI führt ihren nächsten Zug aus

Alle Responses: {"ok": true, "state": {...}} oder {"ok": false, "error": "..."}
"""

import sys
import os
import re as _re
import json as _json
import math as _math
import datetime as _dt
import ipaddress as _ipaddress
import socket as _socket
from pathlib import Path

# Stelle sicher dass der Hauptordner im Python-Path ist (nur im normalen
# Skriptbetrieb sinnvoll -- im PyInstaller-Bundle (Task #96) ist __file__
# keine reale Datei auf der Platte und dieser Schritt wird übersprungen).
# server.py liegt in der Repo-Wurzel, also ist `.parent` die Wurzel --
# hier stand `.parent.parent` und schob das ELTERNverzeichnis des Repos in
# den Importpfad (wirkungslos bis leicht schaedlich; die Importe trugen nur,
# weil Python das Skriptverzeichnis ohnehin einbindet). Korrigiert 2026-08-19.
if not getattr(sys, "frozen", False):
    BASE_DIR = str(Path(__file__).resolve().parent)
    sys.path.insert(0, BASE_DIR)

from flask import Flask, request, jsonify, send_from_directory
import threading
from config import MODELS_DIR
import player_profiles as _pp
import tutorial_video

# Frozen-Modus (PyInstaller onedir, Task #96): static/-Daten liegen neben der
# EXE (sys._MEIPASS), nicht relativ zu __file__ -- Bestandsverhalten (Dev)
# unverändert, da getattr(sys, "frozen", False) dort stets False ist.
if getattr(sys, "frozen", False):
    APP_DIR = Path(getattr(sys, "_MEIPASS", os.path.dirname(sys.executable)))
else:
    APP_DIR = Path(__file__).resolve().parent

# Rust-Engine — einzige Engine. Ohne sie kann kein Spiel laufen.
try:
    import mosaic_rust as _mr
except ImportError:
    _mr = None

STATIC_DIR = APP_DIR / 'static'
app = Flask(__name__, static_folder=str(STATIC_DIR))
tutorial_video.register(app, APP_DIR)
try:
    from flask_cors import CORS
    # Code-Review 2026-09-26 Befund 21: `CORS(app)` ohne Argumente liess JEDE
    # Webseite im Browser des Nutzers die lokale API aufrufen (Zuege setzen,
    # Partien starten). Die GUI selbst braucht CORS gar nicht -- sie kommt vom
    # selben Ursprung (Flask liefert static/ aus). Zugelassen bleiben nur
    # lokale Urspruenge, falls ein Werkzeug auf einem anderen Port die API
    # anspricht. Regex-Eintraege nach flask_cors-Konvention [UNGEPRUEFT an der
    # flask_cors-Quelle].
    CORS(app, origins=[
        r"^https?://localhost(:\d+)?$",
        r"^https?://127\.0\.0\.1(:\d+)?$",
        r"^https?://\[::1\](:\d+)?$",
    ])
except ImportError:
    pass

_LOCAL_ORIGIN = _re.compile(r"^https?://(localhost|127\.0\.0\.1|\[::1\])(:\d+)?$")


def _known_host(host: str) -> bool:
    """Adressen, unter denen dieser Server gemeint sein kann: localhost, jede IP-Adresse, der eigene Rechnername. Eine
    fremde Domain, die auf diesen Rechner zeigt (DNS-Rebinding), stuende in `Host` UND `Origin` gleich und kaeme sonst durch."""
    name = _re.sub(r":\d+$", "", host).strip("[]").rstrip(".").lower()
    own = _socket.gethostname().lower()
    if name in ("localhost", own, f"{own}.local"):
        return True
    try:
        _ipaddress.ip_address(name)
        return True
    except ValueError:
        return False


@app.before_request
def _reject_foreign_pages():
    """CORS verbietet einer fremden Webseite nur, die ANTWORT zu lesen; ein einfacher POST ohne Vorabfrage lief trotzdem und
    startete eine neue Partie (Review 2026-12-28 Nr. 8). Erlaubt: dieselbe Adresse (auch im Heimnetz) und lokale
    Urspruenge. Anfragen ohne diese Kopfzeilen (Werkzeuge, Tests) kommen nicht aus einer fremden Seite."""
    if not _known_host(request.host):
        return jsonify({"ok": False, "error": "Unbekannte Serveradresse in der Anfrage."}), 403
    if not request.path.startswith("/api/"):
        return None
    origin = request.headers.get("Origin")
    if origin:
        foreign = not _LOCAL_ORIGIN.match(origin) and origin.split("://", 1)[-1] != request.host
    else:
        foreign = request.headers.get("Sec-Fetch-Site") == "cross-site"
    if foreign:
        return jsonify({"ok": False, "error": "Anfrage von einer fremden Webseite abgelehnt."}), 403
    return None

# ── MIME-Types fix (besonders Windows) ───────────────────────────────────────
# Auf Windows liest Pythons mimetypes-Modul die Registry, wo .js oft OHNE
# charset=utf-8 registriert ist → Multibyte-Zeichen zerbrechen. Wir erzwingen
# die korrekten Typen unabhängig vom OS.
import mimetypes as _mt
_mt.add_type('text/javascript', '.js')
_mt.add_type('text/css', '.css')
_mt.add_type('application/json', '.json')

@app.after_request
def _ensure_utf8(resp):
    ct = resp.headers.get('Content-Type', '')
    if ('charset' not in ct.lower()) and any(
        ct.startswith(p) for p in
        ('text/', 'application/javascript', 'application/json')
    ):
        resp.headers['Content-Type'] = ct + '; charset=utf-8'
    return resp

# ── Globaler Spielzustand (Rust) ─────────────────────────────────────────────
_rust = None            # mosaic_rust.PyGame oder None
_rust_logged = 0        # bereits in die Logdatei geschriebene Log-Zeilen
_game_log_path: Path | None = None
LOG_DIR = APP_DIR / "static" / "log"
LOG_DIR.mkdir(parents=True, exist_ok=True)
# Spielerprofile / Elo (Nutzer-Erweiterung 2026-08-02): Logs GEWERTETER
# Partien werden zusaetzlich hierhin KOPIERT (Original bleibt in LOG_DIR
# liegen) -- siehe _archive_rated_game_log().
ELO_LOG_DIR = LOG_DIR / "elo"
ELO_LOG_DIR.mkdir(parents=True, exist_ok=True)

# ── KI-Konfiguration ─────────────────────────────────────────────────────────
_ai_player   = None        # 0 oder 1 — welcher Spieler ist die KI
_ai_sims     = 300         # MCTS-Basis-Simulationen der Rust-KI
_level_opponent = None     # Gegner der gewaehlten Schwierigkeitsstufe (difficulty_levels.py); None = freie Wahl per API
_ai_model    = None        # None = Heuristik; sonst Versionsname (z.B. "v8") -> Netz-Modus
_ai_c_puct   = 1.5         # PUCT-Konstante im Netz-Modus (Standard wie net_mcts.rs)
_last_ai_log = None        # voller Such-Trace des zuletzt gespielten KI-Drafting-Zugs, oder Funktion, die ihn nachrechnet
_ai_lock     = threading.Lock()
_explain_lock = threading.Lock()  # Nachrechnen fuer den Debugger, siehe `ai_debug_history_entry`
_ai_debug_history = []     # Liste aller KI-Zug-Analysen des aktuellen Spiels

# ── Spielerprofile / Elo (Nutzer-Feature 2026-08-02) ─────────────────────────
# Aktive Profil-IDs (oder None = Gast/ungewertet) je Spielerindex fuer die
# LAUFENDE Partie -- gesetzt in /api/new_game, konsumiert in /api/end_scoring.
# `_game_rated` verhindert Doppel-Wertung, falls der Client /api/end_scoring
# mehrfach aufruft (z.B. Seiten-Reload nach Spielende). `_hints_used_this_game`
# wird in /api/ai/hint gesetzt (Feld `hints_used` im Historien-Eintrag, siehe
# player_profiles.py::apply_result -- ob deswegen spaeter mal automatisch
# unwertet werden soll, ist eine offene User-Entscheidung, siehe Bericht).
_profile_p0: str | None = None
_profile_p1: str | None = None
_game_rated = False
_hints_used_this_game = False
# Code-Review 2 Befund 10: (Runde, Spieler), die /api/end_tiling schon
# abgeschlossen haben -- die Engine merkt sich das (`tiling_done`), serialisiert
# es aber nicht. Je Partie zurueckgesetzt.
_tiling_ended: set = set()

# Anker-Tabelle (Bradley-Terry-Fit aus evaluations/elo_history.csv) einmal
# beim Serverstart berechnen -- WIEDERVERWENDET tools/elo_tracker.py::fit_all,
# keine eigene Elo-Rechnung (siehe player_profiles.py-Moduldoc).
try:
    _pp.refresh_anchor_table()
except Exception as _e:
    print(f"WARNUNG: Elo-Anker-Tabelle konnte nicht geladen werden ({_e}) -- "
          f"Spielerprofile bleiben ungewertet, bis evaluations/elo_history.csv lesbar ist.")

# ── Lehrer-Modus (Task #97) ──────────────────────────────────────────────────
# 0=aus, 1=Kandidaten (ohne Zahlen), 2=+Bewertungen (Win%), 3=+Coach-Feedback.
_teacher_level      = 0
_teacher_history    = []    # Liste der teacher_feedback-Einträge dieser Partie (für /api/teacher/summary)
_teacher_cache = {"key": None, "analysis": None}  # (log_len, current_player) -> zuletzt berechnete Analyse

def _champion_onnx_path(name: str) -> Path | None:
    """ONNX-Datei zu einem Versionsnamen (`v21_2d_brierbest`) oder None.

    Zwei Fundorte, in dieser Reihenfolge:

    1. `models/alphazero_<name>.onnx` -- der Bestandsplatz, den Training und
       `tools/set_champion.py` bedienen.
    2. `models/frozen_champions/<name>/model.onnx` -- das EINGEFRORENE
       Artefakt (docs/working_rules.md: ein Verzeichnis je Referenz). Seit
       dem Aufraeumen von `models/` liegt der amtierende Champion nur noch
       dort, und der Server fand ihn nicht mehr.

    Bewusst gehaertet wie `tools/arena.py::_champion_model_path`: kein stiller
    Ersatz durch ein anderes Modell, sondern None -- der Aufrufer entscheidet
    (Server: Warnung + Heuristik statt Absturz).
    """
    for candidate in (MODELS_DIR / f"alphazero_{name}.onnx",
                      MODELS_DIR / "frozen_champions" / name / "model.onnx"):
        if candidate.exists():
            return candidate
    return None


def _load_champion_model(fallback: str = "v16_best") -> str:
    """Liest den amtierenden Champion aus `models/champion.txt` (EINE Zeile,
    Versionsname wie `v17_best`) -- einzige Quelle der Wahrheit fuer den
    Server-Default, von `tools/set_champion.py` nach jedem entscheidenden
    Gating aktualisiert (siehe Nutzer-Anstoss 2026-07-27: "sobald neuer
    Champ da ist, sofort in das Server-Game ruebernehmen"). Fehlt die Datei
    (frischer Checkout ohne `models/`-Snapshot) oder ist sie leer, faellt
    dies auf `fallback` zurueck -- rein additiv, kein Hard-Error beim
    Serverstart."""
    try:
        name = (MODELS_DIR / "champion.txt").read_text(encoding="utf-8").strip()
        name = name or fallback
    except OSError:
        name = fallback
    # Audit-V2 (2026-08-05): Existenz des ONNX pruefen und LAUT warnen --
    # vorher konnte der Server bei fehlender Datei (OneDrive-Verlust)
    # kommentarlos mit einem falschen/fehlenden Modell starten. Bewusst
    # weiterhin kein Hard-Error beim Serverstart (GUI soll hochkommen),
    # aber die Warnung macht den Zustand sichtbar.
    if _champion_onnx_path(name) is None:
        print(f"⚠️  WARNUNG: Champion-ONNX zu '{name}' fehlt -- weder "
              f"alphazero_{name}.onnx noch frozen_champions/{name}/model.onnx "
              f"in {MODELS_DIR}. Modell-Laden wird fehlschlagen "
              f"(champion.txt pruefen, OneDrive-Verlust?).")
    return name

_CHAMPION_MODEL = _load_champion_model()


# Spec-Knoepfe des Champions -> Umgebung (Promotion 2026-09-04, v23-b01_k3p10):
# ein Champion ist Modell PLUS Spec (`models/<name>.spec.json`, Schema
# `net_mcts::SearchConfig::from_spec_file`). Der GUI-Suchpfad (`py.rs`) liest
# seine SearchConfig aus der Umgebung (`SearchConfig::from_env`), deshalb
# werden die Spec-Felder hier EINMAL beim Start in die Env-Knoepfe
# uebersetzt -- nur, wo der Nutzer den Knopf nicht schon selbst gesetzt hat
# (explizite Umgebung gewinnt, und sie wird laut gemeldet). Ohne Spec-Datei
# bleibt alles beim Bestand.
#
# Die Abbildung selbst steht seit 2026-09-21 in `spec_env.py` (par.8h Fund 6):
# sie stand hier und in `tools/claude_play.py` wortgleich und lag in beiden
# Fassungen zwoelf Felder hinter `net_mcts.rs::KNOWN_FIELDS`.
from spec_env import SPEC_TO_ENV as _SPEC_TO_ENV, apply_spec_env as _apply_spec_env
import champion_gui_spec as _cgs
import difficulty_levels as _levels
import teacher_player as _teacher_player
import play_engine as _play_engine
import guided_game as _guided


def _resolve_champion_spec(name: str):
    """Spec des Champions: `models/<name>.spec.json`, sonst das eingefrorene
    Artefakt `models/frozen_champions/<name>/spec.json` (jeweils auch ohne
    Export-Endung `_brierbest`/`_best`/`_leafeu`, Fundort in `champion_gui_spec.py`).

    2026-09-10, gefunden beim Rauchtest der Claude-Partien: seit v25-b01 (2026-09-08)
    gab es KEINE `models/<champion>.spec.json` mehr -- die Spec blieb bewusst unter
    `v24-b07_brierbest.spec.json` (Einfrieren, PREREG_v27_window.md par.5) -- und
    diese Funktion kehrte STILL zurueck: der Champion spielte im Browser mit den
    Env-Defaults (Huelle aus, hull_form 1, special_row6_w 0) statt mit seiner Spec.
    Ein Champion ist Modell PLUS Spec (docs/promotion_checklist.md); das Artefakt
    traegt sie immer, deshalb ist es der zweite Ort. Kein dritter: fehlt beides,
    wird das laut gemeldet, nicht still hingenommen.

    Promotion g3-b18s2 (2026-12-17): der Modellname ist der ONNX-Stamm
    (`g3-b18s2_leafeu`), die Spec heisst `g3-b18s2.spec.json`; die Endung `_leafeu`
    stand nicht in der Liste, der Server haette keine Spec gefunden."""
    return _cgs.find_champion_spec(MODELS_DIR, name)


def _apply_champion_spec_env(name: str) -> None:
    spec_path = _resolve_champion_spec(name)
    if spec_path is None:
        print(f"⚠️  KEINE Spec fuer Champion {name} gefunden (weder models/{name}.spec.json noch "
              f"frozen_champions/<name>/spec.json) -- Env-Defaults gelten, das ist NICHT der Champion.")
        return
    try:
        spec = _json.loads(spec_path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        print(f"⚠️  Champion-Spec {spec_path} nicht lesbar ({e}) -- Env-Defaults gelten.")
        return
    bericht = _apply_spec_env(spec, respect_existing=True)
    # Entity-Champion: Seiten-Felder ohne Env-Knopf laufen ueber `PyGame.load_search_spec`
    # (s. `_attach_champion_spec`), dazu die native Inferenz wie in den Arenen.
    global _CHAMPION_SIDE_SPEC_PATH
    if _cgs.needs_side_spec(spec):
        _CHAMPION_SIDE_SPEC_PATH = spec_path
        for gesetzt in _cgs.apply_entity_runtime_env(spec):
            bericht["gesetzt"].append(gesetzt)
        nicht_verdrahtet = _cgs.unwired_in_gui(spec)
        if nicht_verdrahtet:
            print("⚠️  Spec-Felder, die die GUI NICHT liest (nur S0 ist im Tiling verdrahtet): "
                  + ", ".join(nicht_verdrahtet))
    print(f"Champion-Spec {spec_path.name}: "
          + (", ".join(bericht["gesetzt"]) if bericht["gesetzt"] else "nichts gesetzt"))
    if bericht["ueberstimmt"]:
        print("⚠️  Umgebung ueberstimmt die Champion-Spec: " + ", ".join(bericht["ueberstimmt"]))
    if bericht["unbekannt"]:
        # LAUT, nicht still: ein Feld ohne Env-Knopf wirkt in der GUI nicht,
        # und die Partie saehe trotzdem plausibel aus (par.8h Fund 6).
        print("⚠️  Spec-Felder OHNE Env-Knopf -- sie wirken in der GUI NICHT: "
              + ", ".join(bericht["unbekannt"]))


# Volle Staerke des Champions: ab dieser Basis gilt die Sims-Zuteilung der Arena.
ARENA_BASE_SIMS = 400


def _champion_spec_for_sims() -> dict | None:
    """Spec des Champions, wenn die laufende Partie ihn mit voller Staerke spielt; sonst None.

    Nutzer 2026-12-24 ("die gui auf den hauptentscheid anpassen"): die GUI sucht mit denselben Sims
    je Knotenart wie die Arena (Hauptentscheid 565) statt pauschal 400. Gilt nur
    fuer die freie Wahl per API; eine Stufe rechnet ihre Sims selbst (`search_player.py`)."""
    if _CHAMPION_SIDE_SPEC_PATH is None or _ai_model != _CHAMPION_MODEL or _ai_sims != ARENA_BASE_SIMS:
        return None
    return _json.loads(_CHAMPION_SIDE_SPEC_PATH.read_text(encoding="utf-8"))


def _net_step_sims() -> int:
    """Sims des anstehenden Netz-Entscheids bei freier Wahl per API (auch fuer die Analyse-Anzeige derselben Stellung)."""
    spec = _champion_spec_for_sims()
    return _ai_sims if spec is None else _cgs.arena_sims(_rust_state(), spec, _ai_sims)


# Pfad der Champion-Spec, wenn sie Seiten-Felder traegt (sonst None = Env-Weg wie bisher).
_CHAMPION_SIDE_SPEC_PATH = None
_apply_champion_spec_env(_CHAMPION_MODEL)


def _attach_champion_spec(game, model_name) -> str | None:
    """Laedt die Champion-Spec in die Partie, wenn sie Seiten-Felder traegt UND das gewaehlte
    Modell der Champion ist. Gibt eine Warnung zurueck (oder None). Ohne Seiten-Felder (Tessa,
    jede Spec bis g2) ein No-Op: die Partie bleibt auf `SearchConfig::from_env`, bitgleich."""
    if _CHAMPION_SIDE_SPEC_PATH is None or model_name != _CHAMPION_MODEL:
        return None
    if not hasattr(game, "load_search_spec"):
        return ("Installiertes mosaic_rust kennt load_search_spec nicht -- der Champion spielt "
                "ohne seine Seiten-Felder (Wheel neu bauen).")
    try:
        game.load_search_spec(str(_CHAMPION_SIDE_SPEC_PATH))
    except Exception as e:
        return f"Champion-Spec {_CHAMPION_SIDE_SPEC_PATH.name} nicht ladbar ({e}) -- Env-Defaults gelten."
    return None


def _ai_anchor():
    """(Elo, geschaetzt?, Knoten) des laufenden KI-Gegners."""
    if _level_opponent is not None:
        return _level_opponent.rating_anchor(_pp.estimate_ai_anchor)
    return _pp.estimate_ai_anchor(_ai_model or "Heuristik", _ai_sims)


def _inside_models_dir(p: Path) -> bool:
    """Code-Review 2026-09-26 Befund 22: liegt `p` innerhalb von `models/`?

    Bewusst LEXIKALISCH normalisiert (`os.path.abspath` loest `..` auf), nicht
    per `resolve()`: Verzeichnis-Verknuepfungen UNTER `models/` (Junctions,
    siehe Worktree-Vorfall 2026-07-24) sind Einrichtung des Nutzers und sollen
    weiter laden; abgewehrt wird der Weg aus `models/` heraus."""
    try:
        base = os.path.normcase(os.path.abspath(str(MODELS_DIR)))
        target = os.path.normcase(os.path.abspath(str(p)))
        return os.path.commonpath([base, target]) == base
    except (OSError, ValueError):
        return False


def _resolve_model_path(model: str | None) -> Path | None:
    """`model` ("v8", "heuristic", None, ...) -> ONNX-Pfad oder None (= Heuristik).
    Akzeptiert auch einen bereits vollständigen Pfad/Dateinamen.

    Versionsnamen loest `_champion_onnx_path` auf (Bestandsplatz zuerst,
    dann das gefrorene Artefakt).

    Befund 22 (Code-Review 2026-09-26): nur Dateien UNTERHALB von `models/`.
    Vorher lud der Server jede vorhandene `.onnx`-Datei, deren Pfad im
    Anfrage-Rumpf stand (auch per `..` aus dem Versionsnamen heraus). Ein
    Pfad ausserhalb gilt als "nicht gefunden" -- der Aufrufer faellt dann wie
    bisher mit Warnung auf die Heuristik zurueck."""
    if not model or model.strip().lower() in ("", "heuristic", "heuristik"):
        return None
    m = model.strip()
    # Direkte Pfad-/Dateinamen-Angabe hat Vorrang (Bestandsverhalten).
    for c in (Path(m), MODELS_DIR / m):
        if c.suffix == ".onnx" and c.exists() and _inside_models_dir(c):
            return c
    found = _champion_onnx_path(m)
    if found is not None and not _inside_models_dir(found):
        return None
    return found


# Befund 22 (Code-Review 2026-09-26): Obergrenze fuer Such-Simulationen aus
# dem Anfrage-Rumpf. 5000 ist die Grenze, die das Formular der GUI selbst
# frueher setzte (`ng-sims`: min 1, max 5000) -- keine GUI-Anfrage wird dadurch abgewiesen. Darueber hinaus
# haelt eine einzige Suche den Prozess beliebig lange fest (py.rs gibt die GIL
# waehrend der Suche nicht frei, laut Pruefbericht [HERLEITUNG]).
MAX_REQUEST_SIMS = 5000


def _capped_sims(value, name: str) -> int:
    """`value` als ganze Zahl, gedeckelt auf 1..MAX_REQUEST_SIMS. Gedeckelt
    statt abgewiesen. Nur eine Nicht-Zahl ist ein Fehler (ValueError; vorher ein
    unbehandelter 500er aus `int()`)."""
    try:
        n = int(value)
    except (TypeError, ValueError, OverflowError):
        # OverflowError: JSON `Infinity` wird zu float('inf'), int() wirft dann
        # (Code-Review 2 Befund 12).
        raise ValueError(f"{name} muss eine ganze Zahl sein.")
    return max(1, min(n, MAX_REQUEST_SIMS))


# ── Rust-Helfer ──────────────────────────────────────────────────────────────
def _rust_active() -> bool:
    return _rust is not None

def _rust_state() -> dict:
    return _json.loads(_rust.state_json())

def _rust_view_state() -> dict:
    """K4 (PREREG_entity_search_generations.md par.3): ANZEIGE-Sicht fuer das
    Frontend. Vor dem Aufhoeren stehen unbekannte gezogene Stapelplatten nur
    mit Typ darin, und `valid_moves` hat keine Wahlzuege
    (`serialize.rs::state_to_view_json`). Intern liest der Server weiter
    `_rust_state()` (vollstaendig).

    Betrachter (par.10.7, Nutzer "verdeck mir noch das json im menschlichem
    sitz"): im KI-Spiel der MENSCHLICHE Sitz (1 - _ai_player), im Spiel Mensch
    gegen Mensch der Spieler am Zug. Fuer ihn stehen gezogene Platten des
    anderen Sitzes nur mit Typ darin (auch nach dessen Aufhoeren), fremde
    Rueckgabebloecke ohne Designs, unaufgedeckte Bonuschips ohne Identitaet,
    und `valid_moves` ist leer, solange der andere Sitz handelt."""
    view = _json.loads(_rust.state_view_json(_view_seat()))
    # Sichtgleichheit (Review 2026-12-20): `pending_stage` ist ein Record-Feld
    # fuer Lehr-/Trainingswerkzeuge und traegt waehrend eines mehrstufigen
    # KI-Zugs die Rueckgabe-Platten-IDs (`return_order`, `rest_in_draw_order`).
    # Ein Mensch am Tisch sieht sie nicht, das Frontend liest das Feld nicht.
    view.pop("pending_stage", None)
    return view

def _view_seat() -> int:
    """Sitz, aus dessen Sicht das Frontend den Zustand bekommt (siehe
    `_rust_view_state`)."""
    if _ai_player is not None:
        return 1 - _ai_player
    # Mensch gegen Mensch: Betrachter ist, wer gerade handelt. Bei offener
    # Startsetzung ist das der Setzende (der Nicht-Startspieler legt zuerst),
    # nicht `current_player` -- sonst bekaeme er eine leere Zugliste.
    if not _rust.both_start_placed():
        vm = _rust_state().get("valid_moves", [])
        if vm and vm[0].get("type") == "start_tile_pending":
            return int(vm[0].get("player", _rust.current_player()))
    return _rust.current_player()

_HIDDEN_ACTION_KEYS = ("return_order", "rest_in_draw_order")


def _redact_ai_action(action):
    """Sichtgleichheit (Review 2026-12-20): aus `ai_action` (und den `#a`-Zeilen
    des laufenden Logs) faellt die Rueckgabe-Reihenfolge der KI heraus, auch
    verschachtelt, und eine Beschreibung, die sie nennt ("Rueckgabe:
    Ziehposition n zuerst"). Der Gegner sieht von zurueckgelegten Platten nur
    die Rueckseiten (`docs/engine_manual.md`, Phase 1 A)."""
    if isinstance(action, dict):
        out = {}
        for k, v in action.items():
            if k in _HIDDEN_ACTION_KEYS:
                continue
            if k == "description" and isinstance(v, str) and "ueckgabe" in v:
                continue
            out[k] = _redact_ai_action(v)
        return out
    if isinstance(action, list):
        return [_redact_ai_action(v) for v in action]
    return action


def _redacted_log_text(text: str) -> str:
    """Log der LAUFENDEN Partie ohne Rueckgabe-Reihenfolge in den `#a`-Zeilen.
    Nach Spielende liefert `serve_game_log` die Datei vollstaendig aus (Replay, `tools/analyze_game_log.py`). Ob die
    Partie vorbei ist, sagt nur die Engine: im Text steht auch, was der Spieler schreibt (Name)."""
    out = []
    for line in text.splitlines(keepends=True):
        if line.startswith("#a "):
            try:
                body = _json.loads(line[3:])
                nl = "\n" if line.endswith("\n") else ""
                line = "#a " + _json.dumps(_redact_ai_action(body), ensure_ascii=False,
                                           separators=(",", ":")) + nl
            except ValueError:
                pass
        out.append(line)
    return "".join(out)


def _same_file(a: Path, b: Path) -> bool:
    try:
        return os.path.samefile(a, b)
    except (OSError, ValueError):
        return False


def _is_running_log(path: Path) -> bool:
    return _game_log_path is not None and _rust is not None and not _rust.is_over() and _same_file(path, _game_log_path)


@app.before_request
def _logs_only_through_their_route():
    """Unter Windows trifft auch `/static/LOG/...` den Log-Ordner, aber ueber die allgemeine Static-Route und damit
    ungeschwaerzt (Review 2026-12-28, L1)."""
    if request.endpoint != "static":
        return None
    target = STATIC_DIR / os.path.normpath((request.view_args or {}).get("filename", ""))
    if any(_same_file(parent, LOG_DIR) for parent in target.parents):
        return "Not Found", 404
    return None


@app.route('/static/log/<path:name>')
def serve_game_log(name):
    """Spiel-Log-Download. Die Datei der laufenden Partie wird geschwaerzt
    ausgeliefert (siehe `_redacted_log_text`), alles andere unveraendert."""
    from flask import Response, abort, send_from_directory
    # `samefile` statt Namensvergleich: Windows oeffnet dieselbe Datei auch unter anderer Schreibweise.
    if _is_running_log(LOG_DIR / name):
        try:
            text = _game_log_path.read_text(encoding='utf-8')
        except OSError:
            abort(404)
        return Response(_redacted_log_text(text), mimetype='text/plain; charset=utf-8',
                        headers={"Content-Disposition": f'inline; filename="{name}"'})
    return send_from_directory(str(LOG_DIR), name)


def _rust_flush_log() -> None:
    global _rust_logged
    if _game_log_path is None or _rust is None:
        return
    new = _rust.log_since(_rust_logged)
    if new:
        try:
            with open(_game_log_path, 'a', encoding='utf-8') as lf:
                for e in new:
                    lf.write(f"{e}\n")
            _rust_logged = _rust.log_len()
        except Exception:
            pass

def ok() -> dict:
    return {"ok": True, "state": _rust_view_state()}

def err(msg: str, status: int = 400):
    """Fehlerantwort. 400 = Eingabe oder Zug abgelehnt, 409 = passt nicht zum Spielstand, 404 = gibt es nicht, 500 = Fehler im
    Server. Die Oberflaeche liest `ok` und `error` aus dem Rumpf, der Status ist fuer Werkzeuge und Protokolle."""
    return jsonify({"ok": False, "error": msg}), status

def _slot_out_of_range(slot_row: int, slot_col: int) -> bool:
    """A5 (PREREG_code_cleanup_closeout.md par.3 Punkt 4): das Kuppel-Raster
    ist 3x3. Slot-Indizes aus dem Anfrage-Rumpf gingen bis 2026-09-11
    ungeprueft in Rust-Indexzugriffe; die Rust-Seite liefert seitdem einen
    Fehler statt zu panicken, aber die Pruefung gehoert AUCH hierher -- ein
    Panic im PyO3-Aufruf beendet den Prozess und wird von `except Exception`
    nicht gefangen, und eine klare Meldung ist billiger als ein Trace."""
    return not (0 <= slot_row <= 2 and 0 <= slot_col <= 2)

def _flush_game_log() -> None:
    _rust_flush_log()

def _both_start_placed() -> bool:
    return _rust is not None and _rust.both_start_placed()

def _require_game():
    """Gibt eine Fehler-Response zurück, wenn kein Spiel aktiv ist, sonst None."""
    if not _rust_active():
        return err("Kein aktives Spiel", 409)
    return None


def _with_ai_lock(fn):
    """Code-Review 2026-09-26 Befund 22: `_ai_lock` war definiert, aber nie
    benutzt. Jetzt umschliesst es jeden KI-ZUG (Pruefung "ist die KI dran?"
    UND Ausfuehrung in einem Stueck), damit zwei ueberlappende Anfragen nicht
    beide den Zugspieler-Check bestehen und zwei Zuege setzen. Nicht
    blockierend: eine zweite Anfrage bekommt sofort eine Fehlermeldung statt
    hinter einer langen Suche zu warten. Die GUI fragt ohnehin seriell
    (`static/js/app.js` `triggerAIMove`: `AI_THINKING`-Sperre, `await` je
    Schritt) und trifft das nie.

    Code-Review 2 (2026-10-02) Befund 15: dieselbe Sperre umschliesst
    /api/new_game und /api/debug/replay_log -- vorher konnte eine neue Partie
    die Engine ersetzen, waehrend die KI-Suche auf der alten noch lief."""
    import functools

    @functools.wraps(fn)
    def wrapper(*args, **kwargs):
        if not _ai_lock.acquire(blocking=False):
            return err("Die KI berechnet bereits einen Zug.", 409)
        try:
            return fn(*args, **kwargs)
        finally:
            _ai_lock.release()
    return wrapper


def _serialised(fn):
    """Dieselbe Sperre fuer alle uebrigen Routen, die Partie oder Wertung aendern (Review 2026-12-28, M5). Hier WARTET die
    zweite Anfrage: danach prueft sie den neuen Stand selbst, und ein Neuladen nach Spielende bekommt seine Endwertung."""
    import functools

    @functools.wraps(fn)
    def wrapper(*args, **kwargs):
        with _ai_lock:
            return fn(*args, **kwargs)
    return wrapper


MAX_NAME_LEN = 40


def _validated_names(raw) -> list:
    """Code-Review 2 Befund 14: zwei Spielernamen als Text, ohne
    Zeilenumbrueche und Steuerzeichen (eine Logzeile je Ereignis) und
    VERSCHIEDEN -- `tools/analyze_game_log.py` ordnet Logzeilen ueber den
    Namen einem Spieler zu, bei gleichen Namen fiel alles auf einen Index.
    Gleiche Namen werden nicht abgewiesen, sondern der zweite bekommt ein
    " (2)", damit z. B. ein Profil "Tessa" gegen die KI weiter spielbar bleibt."""
    if not isinstance(raw, (list, tuple)) or len(raw) != 2:
        raise ValueError("names muss eine Liste mit zwei Namen sein.")
    out = []
    for n in raw:
        if not isinstance(n, str):
            raise ValueError("Spielernamen muessen Text sein.")
        n = "".join(" " if ch.isspace() else ch for ch in n if ch.isprintable() or ch.isspace()).strip()
        out.append(n[:MAX_NAME_LEN] or f"Spieler {len(out) + 1}")
    if out[0] == out[1]:
        out[1] = f"{out[1][:MAX_NAME_LEN - 4]} (2)"
    return out


def _create_unique_log(stem: str, header_lines: list) -> Path:
    """Code-Review 2 Befund 15: legt `LOG_DIR/<stem>.log` NEU an (Modus `x`);
    liegt der Name schon (gleiche Sekunde, gleicher Seed), kommt ein Zaehler
    dazu. Vorher ueberschrieb `'w'` das Log der vorigen Partie."""
    for i in range(1000):
        path = LOG_DIR / (f"{stem}.log" if i == 0 else f"{stem}_{i}.log")
        try:
            with open(path, 'x', encoding='utf-8') as lf:
                for line in header_lines:
                    lf.write(f"{line}\n")
            return path
        except FileExistsError:
            continue
    raise OSError(f"kein freier Logname fuer {stem}")


def _json_body() -> dict:
    """Code-Review 2 (2026-10-02) Befund 12: der Rumpf als Objekt oder `{}`.
    `request.get_json()` liefert bei einer JSON-LISTE eine Liste (danach
    `.get` -> AttributeError, 500er) und wirft bei fehlendem Rumpf; mit
    `silent=True` allein kam die Liste trotzdem durch."""
    d = request.get_json(silent=True)
    return d if isinstance(d, dict) else {}


def _human_turn_guard():
    """Code-Review 2 Befund 9: kein Zug-Endpunkt pruefte, WER am Zug ist. Ein
    Doppelklick oder ein gebauter Request setzte den Zug der KI. Im
    KI-Spiel nimmt das Drafting nur Zuege an, wenn der Mensch dran ist; ohne
    KI (Hotseat) bleibt es bei der Engine-Pruefung."""
    if _ai_player is not None and _rust.phase() == "drafting" and _rust.current_player() == _ai_player:
        return err("Die KI ist am Zug.", 409)
    return None


def _tiling_player(d: dict):
    """Code-Review 2 Befunde 9/10: Spielerindex fuer die Tiling-Routen aus dem
    Rumpf, geprueft. Im KI-Spiel tilet der Mensch nur seine eigene Seite (die
    KI tilet ueber /api/ai/move); nach /api/end_tiling nimmt der Server fuer
    diese Seite und Runde keine Tiling-Aktion mehr an. Die Engine prueft
    `tiling_done` in `apply_tiling` und den Chip-Varianten nicht
    (`py.rs:476-489`, Engine-Teil in der naechsten Wheel-Runde); bis dahin
    haelt der Server die Linie. Gibt (pi, None) oder (None, Fehler-Response)."""
    try:
        pi = int(d['player'])
    except (KeyError, TypeError, ValueError, OverflowError):
        return None, err("Parameter 'player' fehlt oder ist keine ganze Zahl.")
    if pi not in (0, 1):
        return None, err(f"player muss 0 oder 1 sein (war {pi}).")
    if _ai_player is not None and pi == _ai_player:
        return None, err("Die KI tilet ihre Seite selbst.", 409)
    if (_rust_state().get('round'), pi) in _tiling_ended:
        return None, err(f"Spieler {pi} hat das Tiling dieser Runde bereits beendet.", 409)
    return pi, None


# ── Lehrer-Modus: Beschreibungs-Parsing + Analyse-Cache ─────────────────────
# Die Regexe UND die move_key/played_key-Logik sind bewusst aus
# tools/analyze_game_log.py dupliziert (dort battle-tested für exakt dasselbe
# Problem: eine gespielte Aktion gegen die von ai_debug_*_json gelabelten
# Kandidaten abgleichen), NICHT importiert -- tools/ wird nicht ins
# PyInstaller-Bundle gepackt (siehe mosaic_release.spec), server.py muss
# eigenständig lauffähig bleiben.
_T_STONE_DESC_RE = _re.compile(
    r"Stein (?P<color>\S+) (?:von|vom) (?P<src>F\d+|GF|Mondpool) → (?P<dest>Reihe \d+|Strafleiste)"
)
_T_DOME_DISPLAY_DESC_RE = _re.compile(r"Kuppel #(?P<tile>\d+) → \((?P<r>\d+),(?P<c>\d+)\)")
_T_DOME_STACK_DESC_RE = _re.compile(r"Stapel → \((?P<r>\d+),(?P<c>\d+)\)")
_T_BONUS_DESC_RE = _re.compile(r"Bonuschip F(?P<fid>\d+)")


def _teacher_move_key(typ: str, desc: str):
    """Vergleichsschlüssel EINES Kandidaten aus moves[] (Analyse-Dict) --
    Pendant zu analyze_game_log.py::move_key."""
    if typ == "stone":
        m = _T_STONE_DESC_RE.search(desc or "")
        return ("stone", m.group("color"), m.group("src"), m.group("dest")) if m else None
    if typ == "choose_dome_slot":
        m = _T_DOME_DISPLAY_DESC_RE.search(desc or "")
        return ("dome_display", m.group("tile"), m.group("r"), m.group("c")) if m else None
    if typ == "choose_draw_stack_slot":
        m = _T_DOME_STACK_DESC_RE.search(desc or "")
        return ("dome_stack", m.group("r"), m.group("c")) if m else None
    if typ == "dome_stack_peek":
        return ("dome_stack_peek",)
    if typ == "dome_stack_stop":
        return ("dome_stack_stop",)
    if typ == "bonus_chip":
        m = _T_BONUS_DESC_RE.search(desc or "")
        return ("bonus_chip", m.group("fid")) if m else None
    return None


def _teacher_played_key(kind: str, **f):
    """Vergleichsschlüssel der TATSÄCHLICH gespielten Aktion, direkt aus den
    Request-Parametern gebaut (kein Text-Parsing nötig, wir haben die
    strukturierten Felder bereits) -- Pendant zu analyze_game_log.py::played_key.
    Gibt exakt dieselbe Tupel-Form wie `_teacher_move_key` zurück, damit beide
    vergleichbar sind."""
    if kind == "stone":
        # Punkt 9-Nachtrag (engine-seitige Disambiguierung in
        # mcts.rs::label_search_move, siehe Kommentar unten): factory_id=None
        # ist zweideutig (echte Grossfabrik-Ziehung ODER globaler Mondpool-Zug,
        # Aktion C) -- der `source`-Rohwert aus der Request (identisch zu
        # `serialize::source_name`, z.B. "SMALL_FACTORY_MOON") loest das auf.
        # `source` ist optional (Rueckwaertskompatibilitaet mit Aufrufern, die
        # ihn nicht mitgeben) -- fehlt er, wird wie bisher auf "GF" geraten.
        if f["factory_id"] is not None:
            src = f"F{f['factory_id']}"
        elif f.get("source") == "SMALL_FACTORY_MOON":
            src = "Mondpool"
        else:
            src = "GF"
        dest = "Strafleiste" if f["row"] < 0 else f"Reihe {f['row'] + 1}"
        return ("stone", f["color"], src, dest)
    if kind == "dome_display":
        return ("dome_display", str(f["tile_id"]), str(f["slot_row"]), str(f["slot_col"]))
    if kind == "dome_stack":
        return ("dome_stack", str(f["slot_row"]), str(f["slot_col"]))
    if kind == "dome_stack_peek":
        return ("dome_stack_peek",)
    if kind == "dome_stack_stop":
        return ("dome_stack_stop",)
    if kind == "bonus_chip":
        return ("bonus_chip", str(f["factory_id"]))
    raise ValueError(kind)


TEACHER_HINT_TOP_N = 3  # Nutzer-Feedback: max. 3 Kandidaten (vorher 5), alle Stufen.


# Punkt 9 (Nutzer-Feedback 2026-08-02, Live-Spiel-Log game_20260802_151513_seed631890),
# NACHTRAG (Folgeauftrag am selben Tag): `label_search_move` (engine/src/mcts.rs)
# baute die Anzeige-Beschreibung eines Stein-Zugs bisher als
# "...Stein {color} von {src} → {dest}" mit
#     src = match m.take.factory_id { Some(id) => "F{id}", None => "GF" }
# -- das war NUR fuer echte Grossfabrik-Ziehungen (TakeSource::LargeFactorySun/
# -Moon) korrekt. Aktion C (geteilter Mondpool, TakeSource::SmallFactoryMoon mit
# factory_id=None -- der EINZIGE andere Fall, der ebenfalls factory_id=None hat,
# siehe engine/src/moves.rs::is_global_moon_take) wurde von derselben Match-Arm
# faelschlich GENAUSO als "GF" gelabelt. Der reale Spiel-LOG war davon nie
# betroffen (execute_moon_take in execution.rs listet die beitragenden Fabriken
# einzeln auf) -- nur dieser Lehrer-Tipp-/Coach-Text.
#
# FIX AN DER QUELLE: `label_search_move` disambiguiert jetzt selbst (emittiert
# "Mondpool" statt "GF" fuer Aktion C, inkl. korrekter Praeposition "vom").
# Die frueher hier lebende Nachbearbeitung (`_fix_moon_pool_label`, Text-Regex
# + Live-State-Abfrage) ist dadurch ueberfluessig geworden und wurde entfernt.
# `_T_STONE_DESC_RE` akzeptiert "Mondpool" als dritten `src`-Wert (neben
# F\d+/GF); `_teacher_played_key` loest die verbleibende Ambiguitaet der
# GESPIELTEN Aktion (dort liegt kein Text vor) ueber das rohe `source`-Feld
# der Request auf (siehe dort).
def _teacher_describe_move(mv: dict) -> str:
    """Anzeige-Beschreibung EINES Analyse-Kandidaten für Lehrer-Ausgaben (Hint-
    Kandidaten UND Coach-`bester_zug_description`). Hängt bei Kuppel-Zügen
    (choose_dome_slot/choose_draw_stack_slot) die Rotation an, FALLS die Suche
    dafür eine Rotationswahl gefunden hat (`best_rotation`-Kind-Knoten-Feld,
    siehe engine/src/net_mcts.rs bzw. mcts.rs -- `null`, wenn der Suchbaum an
    dieser Stelle nie bis zur Rotationsstufe vertieft wurde, z.B. bei kleinem
    Sim-Budget). Die ROHE `description` (ohne Rotation) bleibt unverändert für
    das Matching in `_teacher_move_key`."""
    desc = mv.get("description") or ""
    if mv.get("type") in ("choose_dome_slot", "choose_draw_stack_slot"):
        br = mv.get("best_rotation")
        if isinstance(br, dict) and br.get("rotation") is not None:
            desc = f"{desc}, {int(br['rotation'])}°"
    return desc


# Beschriftungen der beiden Stapelzug-Knoten (engine/src/mcts.rs:802/808).
_T_MOON_TOP_DESC_RE = _re.compile(r"Mondstapel:\s*(?P<color>\S+)\s+oben")
_T_RETURN_FIRST_DESC_RE = _re.compile(r"Rueckgabe:\s*Ziehposition\s*(?P<pos>\d+)\s+zuerst")


def _teacher_action_params(typ: str, desc: str) -> dict | None:
    """Strukturierte Parameter EINES Kandidaten für die Brett-Markierung im
    Frontend (Quell-Fabrik/Farbe/Zielreihe bzw. Kuppel-Slot). Funktioniert
    identisch für Heuristik- UND Netz-Pfad (beide liefern `description` im
    selben Format), anders als das rohe `action`-Feld aus moves[] (nur im
    Netz-Pfad befüllt, siehe net_mcts.rs::action_to_env_dict)."""
    if typ == "stone":
        m = _T_STONE_DESC_RE.search(desc or "")
        if not m:
            return None
        dest = m.group("dest")
        row = -1 if dest == "Strafleiste" else int(dest.split(" ")[1]) - 1
        src = m.group("src")
        factory_id = int(src[1:]) if src not in ("GF", "Mondpool") else None
        # `source` ist die disambiguierte Roh-Quelle ("GF"/"Mondpool"/"F3") --
        # rein additiv, loest die vorher auf factory_id=None kollabierte
        # GF/Mondpool-Ambiguitaet fuer Konsumenten (z.B. Brett-Highlight im
        # Frontend) explizit auf, ohne bestehende `factory_id`-Semantik zu
        # aendern (die bleibt fuer beide Faelle None, wie schon immer).
        return {"color": m.group("color"), "factory_id": factory_id, "row": row, "source": src}
    if typ == "choose_dome_slot":
        m = _T_DOME_DISPLAY_DESC_RE.search(desc or "")
        if not m:
            return None
        return {"tile_id": int(m.group("tile")), "slot_row": int(m.group("r")), "slot_col": int(m.group("c"))}
    if typ == "choose_draw_stack_slot":
        m = _T_DOME_STACK_DESC_RE.search(desc or "")
        if not m:
            return None
        return {"slot_row": int(m.group("r")), "slot_col": int(m.group("c"))}
    if typ == "dome_stack_peek":
        return {}
    # K2: "aufhoeren" markiert kein Feld, wie `dome_stack_peek`.
    if typ == "dome_stack_stop":
        return {}
    # Die beiden Suchknoten des Stapelzugs (2026-09-19, Nutzer-Auftrag "bau die
    # knoten auch fuer den lehrer modus ein"). Ihre Beschriftungen kommen aus
    # engine/src/mcts.rs:800-811 und sind eindeutig -- anders als bei `stone`,
    # wo die Mondreihenfolge im Text fehlt und Kandidaten gleich aussehen.
    #
    # ES GIBT NICHTS ZU MARKIEREN: beide Entscheide betreffen eine REIHENFOLGE,
    # kein Feld auf dem Brett. Sie liefern deshalb ein leeres Parameter-Dict wie
    # `dome_stack_peek` -- damit faellt das Frontend nicht mehr in seinen
    # `if (!a) return;`-Ausstieg (static/js/app.js:471) und zeigt die Klartextzeile.
    if typ == "choose_moon_top":
        m = _T_MOON_TOP_DESC_RE.search(desc or "")
        return {"color": m.group("color")} if m else {}
    if typ == "choose_return_first":
        m = _T_RETURN_FIRST_DESC_RE.search(desc or "")
        return {"position": int(m.group("pos"))} if m else {}
    if typ == "bonus_chip":
        m = _T_BONUS_DESC_RE.search(desc or "")
        if not m:
            return None
        return {"factory_id": int(m.group("fid"))}
    return None


def _teacher_compute_analysis() -> dict | None:
    """Analyse der AKTUELLEN Stellung aus Sicht des current_player. Lehrer ist immer der Meister mit
    doppelter Suche, unabhaengig vom Gegner dieser Partie (`teacher_player.py`)."""
    if _rust is None:
        return None
    try:
        return _teacher_player.analyse(_champion_engine(), _rust, MODELS_DIR, _CHAMPION_MODEL, _champion_onnx_path(_CHAMPION_MODEL))
    except Exception as e:
        print(f"WARNUNG Lehrer: Analyse fehlgeschlagen ({e})")
        return None


def _teacher_cached_or_fresh_analysis() -> dict | None:
    """Cache-Schlüssel = (log_len, current_player) -- log_len steigt bei JEDER
    zustandsändernden Aktion (siehe _rust_flush_log/Replay-Validierung in
    tools/analyze_game_log.py), ist also ein zuverlässiger "Zustands-Zähler"
    ohne eigene Zusatz-Buchhaltung. Ein vorheriger /api/ai/hint-Abruf
    DERSELBEN Stellung wird hier wiederverwendet (eliminiert die Coach-
    Latenz beim nachfolgenden Zug); sonst wird frisch gerechnet."""
    global _teacher_cache
    if _rust is None:
        return None
    key = (_rust.log_len(), _rust.current_player())
    if _teacher_cache.get("key") == key and _teacher_cache.get("analysis") is not None:
        return _teacher_cache["analysis"]
    analysis = _teacher_compute_analysis()
    if analysis is not None:
        _teacher_cache = {"key": key, "analysis": analysis}
    return analysis


def _teacher_pre_move_snapshot() -> dict | None:
    """Vor einem menschlichen Drafting-Zug (nur Stufe 3 = Coach): liefert die
    (evtl. gecachte) Analyse des VOR-Zustands, oder None, wenn Coach nicht
    aktiv/anwendbar ist. Bei teacher_level != 3 wird sofort None
    zurückgegeben -- KEIN zusätzlicher MCTS-Aufruf, KEINE Zusatzlatenz für
    Stufe 0/1/2."""
    try:
        if _teacher_level != 3 or _ai_player is None or _rust is None:
            return None
        if _rust.phase() != "drafting" or _rust.current_player() == _ai_player:
            return None
        return _teacher_cached_or_fresh_analysis()
    except Exception:
        return None


def _record_feedback(entry: dict) -> None:
    """Wer Coach-Rueckmeldung bekommt, spielt mit Hilfe, auch wenn die Stufe erst waehrend der Partie eingeschaltet wurde
    (Review 2026-12-28, M4)."""
    global _hints_used_this_game
    _hints_used_this_game = True
    _teacher_history.append(entry)


def _teacher_feedback_from_snapshot(analysis: dict | None, kind: str, played_key) -> dict | None:
    """Vergleicht die gespielte Aktion (`played_key`) gegen die VOR-Zustands-
    Analyse `analysis` (aus `_teacher_pre_move_snapshot`, VOR dem Zug geholt).
    Bei Kuppel-Zweistufigkeit wird -- wie in tools/analyze_game_log.py -- NUR
    die erste Stufe (Kachel/Stapel + Slot) bewertet, nie die Rotationswahl
    danach (die ist ohnehin kein eigener Analyse-Kandidat). Hängt bei Erfolg
    einen Eintrag an `_teacher_history` (für /api/teacher/summary), vermerkt die Hilfe und gibt
    das Response-Feld {rang, delta_win_pp, bester_zug_description} zurück,
    oder None (keine Analyse verfügbar -> kein teacher_feedback im Response,
    aber der Zug selbst bleibt unberührt). Hat der Lehrer den Zug nicht
    untersucht, bewertet er die Stellung NACH dem Zug (`rang` None)."""
    if not analysis or played_key is None:
        return None
    moves = analysis.get("moves") or []
    if not moves:
        return None
    matches = [m for m in moves if _teacher_move_key(m.get("type"), m.get("description", "")) == played_key]
    if not matches:
        return _teacher_unexamined_feedback(analysis, kind)
    ranked = sorted(moves, key=lambda m: -(m.get("mcts_q") or 0.0))
    top_q = ranked[0].get("mcts_q") or 0.0
    top_desc = _teacher_describe_move(ranked[0])
    played_q = max((m.get("mcts_q") or 0.0) for m in matches)
    rang = 1 + sum(1 for m in moves if (m.get("mcts_q") or 0.0) > played_q + 1e-12)
    delta = round((top_q - played_q) * 100.0, 1)
    _record_feedback({
        "round": _rust.round_number() if _rust is not None else None,
        "kind": kind, "rang": rang, "delta_win_pp": delta, "top_desc": top_desc,
    })
    return {"rang": rang, "delta_win_pp": delta, "bester_zug_description": top_desc}


def _teacher_unexamined_feedback(analysis: dict, kind: str) -> dict | None:
    """Rueckmeldung zu einem Zug ausserhalb der untersuchten Kandidaten (`_rust` steht schon NACH dem Zug)."""
    # Verdeckt gezogen: die Folgestellung kennt die Platte, die beim Entscheid niemand kannte. Nach dem letzten
    # Zug der Runde gibt es keinen Entscheid mehr. Beides: Rueckmeldung ohne Zahl.
    rateable = kind != "dome_stack_peek" and _rust.phase() == "drafting"
    fb = _teacher_player.unexamined_feedback(analysis, _teacher_compute_analysis() if rateable else None, 1 - _ai_player)
    if fb is None:
        return None
    top_desc = _teacher_describe_move(max(analysis["moves"], key=lambda m: m.get("mcts_q") or 0.0))
    _record_feedback({"round": _rust.round_number(), "kind": kind, "top_desc": top_desc, **fb})
    return {**fb, "bester_zug_description": top_desc}


# ── Routes ───────────────────────────────────────────────────────────────────

@app.route('/')
def index():
    return send_from_directory(STATIC_DIR, 'index.html')


@app.route('/debug')
def debug_page():
    return send_from_directory(STATIC_DIR, 'debug.html')


def _champion_engine():
    """Engine des Champions fuer Tipps und Tutorial-Spiel, unabhaengig vom Gegner der Partie."""
    return _play_engine.engine_for(_CHAMPION_MODEL, MODELS_DIR, _mr)


def _make_level_opponent(game, level):
    return _levels.LevelOpponent(_mr, game, level, MODELS_DIR, _CHAMPION_MODEL, _champion_onnx_path(_CHAMPION_MODEL))


@app.route('/api/levels', methods=['GET'])
def get_levels():
    """Schwierigkeitsstufen fuer den Dialog "Neues Spiel" (eine Tabelle: `difficulty_levels.LEVELS`)."""
    return jsonify({"ok": True, **_levels.levels_payload()})


@app.route('/api/new_game', methods=['POST'])
@_with_ai_lock
def new_game():
    global _rust, _rust_logged, _ai_sims, _ai_player, _ai_model, _ai_debug_history, _game_log_path, _level_opponent
    global _teacher_level, _teacher_history, _teacher_cache
    global _profile_p0, _profile_p1, _game_rated, _hints_used_this_game
    data = _guided.prepare_request(_json_body())  # Tutorial-Spiel: feste Vorgaben, sonst unveraendert
    names_raw  = data.get('names', ['Spieler 1', 'Spieler 2'])
    seed       = data.get('seed', None)
    ai_enabled = data.get('ai_enabled', False)
    ai_side    = data.get('ai_side', 1)   # 0 = KI ist P1, 1 = KI ist P2

    # Code-Review 2026-09-26 Befunde 4 und 22: alle Zahlen aus dem Rumpf
    # pruefen, BEVOR irgendein globaler Zustand angefasst wird -- ein Fehler
    # laesst die laufende Partie unveraendert. `first_player` ging vorher
    # ungeprueft in `PyGame` (Panic im Konstruktor bei >= 2), `ai_side`
    # ungeprueft in `_ai_player`, die Sims ungedeckelt in die Suche.
    # Code-Review 2 (2026-10-02) Befunde 8/12/14: dazu Seed (-1 aus dem
    # GUI-Feld war ein 500er, NACHDEM Profile und Wertungsstatus schon
    # umgestellt waren), `model` (eine Zahl brach nach dem Engine-Neubau ab,
    # die neue Partie schrieb ins Log der alten), Namen (Zeilenumbruch zerlegt
    # Logzeilen, gleiche Namen brechen das Replay) und `Infinity` (int() wirft
    # OverflowError, die vorher niemand fing).
    try:
        names = _validated_names(names_raw)
        seed_req = None if seed is None else int(seed)
        if seed_req is not None and not 0 <= seed_req < 2**63:
            raise ValueError(f"seed muss zwischen 0 und 2^63-1 liegen (war {seed_req}).")
        model_raw = data.get('model')
        if model_raw is not None and not isinstance(model_raw, str):
            raise ValueError("model muss ein Versionsname (Text) sein.")
        fp_raw = data.get('first_player', None)
        first_player_req = None if fp_raw is None else int(fp_raw)
        ai_player_req = int(ai_side) if ai_enabled else None
        # Stufe (GUI) oder freie Wahl ueber `model` und `sims` (nur API); eine genannte Stufe geht vor.
        level, ai_sims_req = None, None
        if ai_enabled and (data.get('level') is not None or model_raw is None):
            level = _levels.get_level(data.get('level') or _levels.DEFAULT_LEVEL)
            ai_sims_req = level.sims
        elif ai_enabled:
            ai_sims_req = _capped_sims(data.get('sims') or ARENA_BASE_SIMS, "sims")
    except (TypeError, ValueError, OverflowError) as e:
        return err(f"Ungültige Eingabe: {e}")
    if first_player_req is not None and first_player_req not in (0, 1):
        return err(f"first_player muss 0 oder 1 sein (war {first_player_req}).")
    if ai_player_req is not None and ai_player_req not in (0, 1):
        return err(f"ai_side muss 0 oder 1 sein (war {ai_player_req}).")
    if _mr is None:
        return err("Rust-Engine (mosaic_rust) ist nicht installiert. "
                           "Bitte im engine/-Verzeichnis `maturin build --release` ausführen "
                           "und das Wheel installieren.", 500)

    # Lehrer-Modus (Task #97): 0=aus (Default -- Bestandsverhalten unverändert),
    # 1=Kandidaten, 2=+Bewertungen, 3=+Coach-Feedback. Pro Partie zurückgesetzt.
    try:
        teacher_level = int(data.get('teacher_level', 0) or 0)
    except (TypeError, ValueError, OverflowError):
        teacher_level = 0
    if teacher_level not in (0, 1, 2, 3):
        teacher_level = 0

    # Code-Review 2 Befund 8: die neue Partie entsteht vollstaendig in LOKALEN
    # Variablen (Engine, Netz, Logdatei); erst wenn alles steht, werden die
    # globalen Zustaende in einem Zug umgestellt. Ein Fehler davor laesst die
    # laufende Partie samt Profilen, Wertungsstatus und Log unberuehrt.
    import random as _random
    first_player = _random.randint(0, 1) if first_player_req is None else first_player_req
    if seed_req is None:
        seed_req = _random.randint(0, 999999)
    try:
        new_rust = _mr.PyGame((names[0], names[1]), first_player=first_player, seed=seed_req)
    except Exception as e:
        return err(f"Partie konnte nicht angelegt werden: {e}", 500)
    seed = new_rust.seed()

    model_warning = None
    new_ai_model = None
    new_level_opponent = None
    if level is not None:
        # Kein stiller Ersatz durch die Heuristik: eine Stufe spielt ihren Gegner oder gar nicht.
        try:
            new_level_opponent = _make_level_opponent(new_rust, level)
        except Exception as e:
            return err(f"Stufe '{level.name}' kann nicht starten: {e}")
        new_ai_model = new_level_opponent.model
    elif ai_enabled:
        requested_model = model_raw
        model_path = _resolve_model_path(requested_model)
        if model_path is not None:
            try:
                new_rust.load_net(str(model_path))
                new_ai_model = requested_model
                model_warning = _attach_champion_spec(new_rust, requested_model)
            except Exception as e:
                model_warning = f"Netz '{requested_model}' konnte nicht geladen werden ({e}) - spiele gegen Heuristik."
        elif requested_model and requested_model.strip().lower() not in ("", "heuristic", "heuristik"):
            model_warning = (f"Modell '{requested_model}' nicht gefunden "
                             f"(weder models/alphazero_{requested_model}.onnx noch "
                             f"models/frozen_champions/{requested_model}/model.onnx) "
                             f"- spiele gegen Heuristik.")

    new_guide = None
    if _guided.is_requested(data):
        try:
            new_rust.select_scoring(list(_guided.SCORING))
            new_guide = _guided.Guide(_champion_engine(), new_rust, MODELS_DIR, _CHAMPION_MODEL, _champion_onnx_path(_CHAMPION_MODEL))
        except Exception as e:
            return err(f"Das Tutorial-Spiel kann nicht starten: {e}")

    # Spielerprofile (Nutzer-Feature 2026-08-02): ungueltige/leere IDs werden
    # stillschweigend als Gast (None, ungewertet) behandelt -- kein Hard-Error,
    # das Spiel soll auch ohne Profil-Auswahl ganz normal starten.
    def _resolve_profile_id(raw):
        pid = (raw or "").strip() if isinstance(raw, str) else None
        return pid if pid and _pp.get_profile(pid) is not None else None

    new_profile_p0 = _resolve_profile_id(data.get('profile_p0'))
    new_profile_p1 = _resolve_profile_id(data.get('profile_p1'))

    # Log-Datei für dieses Spiel erstellen. Code-Review 2 Befund 15: gleiche
    # Sekunde plus gleicher Seed ergab denselben Namen, `'w'` ueberschrieb das
    # Log der vorigen Partie -- `'x'` legt nur neu an, sonst Zaehler-Suffix.
    timestamp = _dt.datetime.now().strftime("%Y%m%d_%H%M%S")
    new_ai_player = ai_player_req if ai_enabled else None
    new_ai_sims = ai_sims_req if ai_enabled else _ai_sims
    meta = {
        "timestamp":    timestamp,
        "seed":         seed,
        "players":      names,
        "first_player": first_player,
        "ai_enabled":   ai_enabled,
        "ai_player":    new_ai_player,
        "ai_model":     new_ai_model or "heuristic",
        "ai_sims":      new_ai_sims if ai_enabled else None,
        "level":        level.id if level else None,
        "level_name":   level.name if level else None,
        "level_spec":   new_level_opponent.spec if new_level_opponent else None,
        "teacher_level":      teacher_level,
        "guided":             new_guide is not None,
        "teacher_model":         _CHAMPION_MODEL if teacher_level else None,
        "teacher_search_factor": _teacher_player.SEARCH_FACTOR if teacher_level else None,
        # 2026-09-10: Spec-Pfad und die wirksamen Knoepfe in den Kopf -- bis heute war aus
        # keinem Log ablesbar, ob der Champion mit seiner Spec spielte (Vorfall: zwei Tage
        # ohne, STATUS 2026-09-10). Werte aus os.environ, so wie die Engine sie liest.
        "champion_spec": (str(_resolve_champion_spec(new_ai_model).relative_to(MODELS_DIR.parent))
                          if (new_ai_model and _resolve_champion_spec(new_ai_model)) else None),
        "knobs": {env_name: os.environ.get(env_name) for env_name in _SPEC_TO_ENV.values()},
    }
    try:
        new_log_path = _create_unique_log(f"game_{timestamp}_seed{seed}", [
            "# MOSAIC GAME LOG",
            f"# {_json.dumps(meta, ensure_ascii=False)}",
            f"# {'='*60}",
        ])
    except OSError as e:
        return err(f"Spiel-Log konnte nicht angelegt werden: {e}", 500)

    # K2/K4 (PREREG_entity_search_generations.md par.3): "aufhoeren zu ziehen"
    # ist fuer jeden menschlichen Sitz ein eigener Schritt (Vorderseiten erst
    # danach). Die KI-Seite bleibt hier aus: die Netz-KI setzt ihr Tor je Zug
    # selbst (py.rs `ai_drafting_net_step`), die Heuristik-KI spielt den alten
    # zusammengelegten Wahlzug.
    for _pi in (0, 1):
        new_rust.set_stack_stop_node(_pi, _pi != new_ai_player)

    # Ab hier kann nichts mehr scheitern: globale Umstellung in einem Zug.
    _rust, _rust_logged, _game_log_path = new_rust, 0, new_log_path
    _ai_debug_history = []
    _ai_player, _ai_model = new_ai_player, new_ai_model
    _level_opponent = new_level_opponent
    _ai_sims = new_ai_sims
    _profile_p0, _profile_p1 = new_profile_p0, new_profile_p1
    _game_rated = False
    _hints_used_this_game = False
    _tiling_ended.clear()
    _teacher_level      = teacher_level
    _teacher_history    = []
    _teacher_cache      = {"key": None, "analysis": None}

    # Spielerprofile / Elo (User-Entscheid 2026-08-02): Coach-Stufe 3 gibt
    # AUTOMATISCH nach jedem Zug eine KI-Zugempfehlung (_teacher_feedback_
    # from_snapshot in den Move-Handlern, "bester_zug_description") -- das
    # ist eine KI-Hilfe genau wie der manuelle Tipp-Button (/api/ai/hint,
    # setzt dasselbe Flag), nur eben automatisch statt auf Klick. Die Partie
    # gilt daher schon ab Spielstart als "mit KI-Hilfe" -- NICHT erst, wenn
    # tatsaechlich mal ein Feedback-Match gefunden wird (waere unnoetig
    # unklar: die Stufe wurde bewusst gewaehlt). Stufe 1/2 geben NUR auf
    # Klick Hinweise (derselbe /api/ai/hint-Kanal) -- kein automatischer
    # Trigger hier. Das reine Debug-Panel (/debug, ai_debug_json; der Endpunkt
    # /api/ai/suggest ist am 2026-09-19 als aufruferlos entfernt worden)
    # zaehlt bewusst NICHT: es zeigt Bewertungen/Analyse, aber liefert keine
    # Zugempfehlung im normalen Spielfluss und ist nur ueber die separate
    # Debug-Seite erreichbar, nicht Teil der Partie-UI.
    if (teacher_level == 3 and ai_enabled) or new_guide is not None:
        _hints_used_this_game = True
    _guided_session.switch(new_guide)

    response = ok()
    response['ai_enabled']  = ai_enabled
    response['ai_player']   = _ai_player
    response['ai_model']    = _ai_model or "heuristic"
    response['level']       = level.id if level else None
    if model_warning:
        response['warning'] = model_warning
    response['log_file']    = _game_log_path.name
    response['seed']        = seed
    response['teacher_level']      = _teacher_level

    # Spielerprofile: aufgeloeste Profil-Daten (fuer sofortige Rating-Anzeige
    # im Frontend ohne Extra-Request) + KI-Elo-Anker (falls gegen KI gespielt
    # wird) -- Schaetzwerte (is_estimate=True) markiert das Frontend mit "~".
    response.update(_rating_payload())
    return jsonify(response)


def _rating_payload() -> dict:
    """Profile, KI-Anker und "ungewertet" der laufenden Partie: beim Start und nach einem Neuladen der Seite."""
    response = {
        'profile_p0': _pp.get_profile(_profile_p0) if _profile_p0 else None,
        'profile_p1': _pp.get_profile(_profile_p1) if _profile_p1 else None,
    }
    # Coach-Stufe 3 macht die Partie schon ab Start ungewertet (s.o.) --
    # Frontend zeigt das persistente "ungewertet"-Badge dann sofort, ohne
    # auf einen Tipp-Klick zu warten.
    response['hints_used'] = _hints_used_this_game
    if _ai_player is not None:
        ai_identity = _ai_model or "Heuristik"
        ai_elo, ai_is_estimate, ai_node = _ai_anchor()
        response['ai_rating'] = {
            "node": ai_node or f"{ai_identity}@{_ai_sims}",
            "elo": round(ai_elo, 1) if ai_elo is not None else None,
            "is_estimate": ai_is_estimate,
        }
    return response


@app.route('/api/debug/replay_log', methods=['POST'])
@_with_ai_lock
def debug_replay_log():
    """DEBUG-Werkzeug: setzt den Server auf die Stellung einer GELOGGTEN Partie.

    Zweck (Nutzer-Auftrag 2026-08-30): eine gemeldete Situation von Hand
    nachspielen, statt sie zu erraten. `log` ist ein Dateiname aus
    `static/log/`, `limit` die Anzahl Logzeilen, bis zu der nachgespielt wird
    (ohne `limit` bis ans Ende).

    Der Zustand entsteht ueber `tools/analyze_game_log.py::run` -- also ueber
    dieselben validierten `apply_*`-Aufrufe wie im echten Spiel, mit
    Zeilen-Gegenprobe. Es wird nichts rekonstruiert oder geraten; weicht auch
    nur eine Zeile ab, bricht der Aufruf mit Fehler ab.

    Das ORIGINAL-Log bleibt unangetastet: Weiterspielen schreibt in eine neue
    Datei (`_replay`-Suffix). Das ist wichtig, wenn das Original ein
    Beweisstueck ist.
    """
    global _rust, _rust_logged, _ai_sims, _ai_player, _ai_model, _ai_debug_history, _game_log_path, _level_opponent
    global _teacher_level, _teacher_history, _teacher_cache
    global _profile_p0, _profile_p1, _game_rated, _hints_used_this_game

    if _mr is None:
        return err("Rust-Engine (mosaic_rust) ist nicht installiert.", 500)
    data = _json_body()
    log_name = data.get('log') or ""
    if not isinstance(log_name, str):
        return err("Parameter 'log' muss ein Dateiname sein.")
    log_name = log_name.strip()
    if not log_name or "/" in log_name or "\\" in log_name:
        return err("Parameter 'log' fehlt oder ist kein einfacher Dateiname.")
    log_path = LOG_DIR / log_name
    if not log_path.is_file():
        return err(f"Logdatei '{log_name}' nicht gefunden.", 404)
    # Code-Review 2 Befund 12: `limit="abc"` war ein 500er ausserhalb jedes try.
    try:
        limit = data.get('limit')
        limit = int(limit) if limit is not None else None
    except (TypeError, ValueError, OverflowError):
        return err("Parameter 'limit' muss eine ganze Zahl sein.")
    if limit is not None and limit < 0:
        return err("Parameter 'limit' darf nicht negativ sein.")

    import sys as _sys
    tools_dir = str(APP_DIR / "tools")
    if tools_dir not in _sys.path:
        _sys.path.insert(0, tools_dir)
    try:
        import analyze_game_log as _agl
        rep, lines, li, divergence = _agl.run(
            log_path, Path("models/dummy.onnx"), 1, 1.0, False, limit
        )
    except Exception as e:
        return err(f"Replay fehlgeschlagen: {e}")
    if divergence:
        return err(f"Replay divergiert: {divergence}")

    # Code-Review 2 Befund 13: alles erst LOKAL pruefen und aufbauen (Kopf,
    # Netz, Logdatei), die globalen Zustaende erst danach in einem Zug
    # umstellen. Vorher war `_rust` schon ersetzt, wenn das Netz scheiterte;
    # ein Modell, das es nicht mehr gibt, liess die Partie still ohne Netz
    # weiterlaufen ("Kein Netz geladen" beim ersten KI-Zug), und ein
    # editierter Kopf (`ai_player: "1"`) fuehrte spaeter zu einem 500er.
    header = rep.header if isinstance(rep.header, dict) else {}
    new_rust = rep.g
    ai_player_raw = header.get('ai_player')
    if ai_player_raw is not None and (isinstance(ai_player_raw, bool) or ai_player_raw not in (0, 1)):
        return err(f"Log-Kopf: ai_player muss 0, 1 oder null sein (war {ai_player_raw!r}).")
    # Befund 22: auch aus dem Log-Kopf nur gedeckelt (MAX_REQUEST_SIMS).
    try:
        new_ai_sims = _capped_sims(header.get('ai_sims') or 100, "ai_sims")
    except (ValueError, OverflowError):
        new_ai_sims = 100
    model_raw = header.get('ai_model')
    if model_raw is not None and not isinstance(model_raw, str):
        return err(f"Log-Kopf: ai_model muss Text sein (war {model_raw!r}).")
    new_ai_model = model_raw if model_raw and model_raw != "heuristic" else None
    new_level_opponent = None
    if header.get('level') is not None:
        try:
            new_level_opponent = _make_level_opponent(new_rust, _levels.get_level(header['level']))
        except Exception as e:
            return err(f"Stufe aus dem Log-Kopf kann nicht starten: {e}")
        new_ai_model, new_ai_sims = new_level_opponent.model, new_level_opponent.level.sims
    elif new_ai_model:
        model_path = _resolve_model_path(new_ai_model)
        if model_path is None:
            return err(f"Netz '{new_ai_model}' aus dem Log-Kopf nicht gefunden.", 404)
        try:
            new_rust.load_net(str(model_path))
        except Exception as e:
            return err(f"Netz '{new_ai_model}' nicht ladbar: {e}")
        _attach_champion_spec(new_rust, new_ai_model)

    stamp = _dt.datetime.now().strftime("%Y%m%d_%H%M%S")
    try:
        new_log_path = _create_unique_log(f"game_{stamp}_replay_{log_path.stem}", [
            "# MOSAIC GAME LOG (nachgestellte Stellung, /api/debug/replay_log)",
            f"# {_json.dumps({'quelle': log_name, 'bis_zeile': li, 'seed': rep.seed}, ensure_ascii=False)}",
            f"# {'='*60}",
        ])
    except OSError as e:
        return err(f"Spiel-Log konnte nicht angelegt werden: {e}", 500)

    _rust, _game_log_path = new_rust, new_log_path
    # Alles bis hierher steht schon im Quell-Log -- nur NEUE Zeilen mitschreiben.
    _rust_logged = _rust.log_len()
    _ai_debug_history = []
    _ai_player, _ai_sims, _ai_model = ai_player_raw, new_ai_sims, new_ai_model
    _level_opponent = new_level_opponent
    _teacher_level = 0
    _teacher_history, _teacher_cache = [], {"key": None, "analysis": None}
    _profile_p0 = _profile_p1 = None
    # Nachgestellte Stellung: nie werten, und Hilfen gelten als benutzt.
    _game_rated, _hints_used_this_game = True, True
    _tiling_ended.clear()

    response = ok()
    response.update({
        'quelle': log_name, 'zeilen_nachgespielt': li, 'zeilen_gesamt': len(lines),
        'ai_enabled': _ai_player is not None, 'ai_player': _ai_player,
        'ai_model': _ai_model or "heuristic", 'log_file': _game_log_path.name,
        'phase': _rust.phase(), 'current_player': _rust.current_player(),
        'chip_plan': getattr(rep, 'chip_plan', {}) or {},
    })
    return jsonify(response)


@app.route('/api/state', methods=['GET'])
def get_state():
    if (e := _require_game()) is not None:
        return e
    return jsonify(ok())


@app.route('/api/champion', methods=['GET'])
def get_champion():
    """Amtierender Champion (`models/champion.txt`, siehe `_load_champion_model`)
    -- Frontend nutzt das, um das Modell-Feld im Neues-Spiel-Modal beim Oeffnen
    automatisch auf den aktuellen Stand zu setzen (Nutzer-Anstoss 2026-07-27:
    "ich dachte hier wird dann immer der aktuelle Champ verwendet"), statt
    einen Versionsnamen im HTML hart zu kodieren, der bei jedem Champion-
    Wechsel veraltet."""
    return jsonify({"ok": True, "model": _CHAMPION_MODEL})


@app.route('/api/profiles', methods=['GET'])
def list_profiles():
    """Alle lokalen Spielerprofile (id/name/rating/games_rated), alphabetisch
    -- fuer die Profil-Auswahl im Neues-Spiel-Modal."""
    return jsonify({"ok": True, "profiles": _pp.list_profiles()})


@app.route('/api/profiles', methods=['POST'])
def create_profile():
    """Legt ein neues Spielerprofil an (Start-Rating 1000)."""
    data = _json_body()
    try:
        profile = _pp.create_profile(data.get('name', ''))
        return jsonify({"ok": True, "profile": profile})
    except ValueError as e:
        return err(str(e))


@app.route('/api/log_info', methods=['GET'])
def log_info():
    """Dateiname des Spiel-Logs der laufenden Partie (für den Download-Button im Frontend)."""
    if _game_log_path is None:
        return err("Noch kein Spiel-Log vorhanden.", 404)
    return jsonify({
        "ok": True,
        "log_file": _game_log_path.name,
        "url": f"/static/log/{_game_log_path.name}",
    })


def _stack_draw_lock():
    """Nutzer-Feedback 2026-08-07: Aktion A (Stapel-Zug) ist EIN
    durchgaengiger Zug. Laufen bereits Ziehungen (pending_stack_draw),
    sind andere Drafting-Aktionen ungueltig -- die Engine GENERIERT sie
    korrekt nicht mehr (game.rs::drafting_actions), aber die Move-
    Endpoints wandten Zuege bisher ohne diese Pruefung an (gleiche
    Fehlerklasse wie Audit-U1: Apply-Ebene ohne Sperre). Hier die
    apply-seitige Verteidigungslinie."""
    try:
        st = _json.loads(_rust.state_json())
        if st.get('pending_stack_draw'):
            return err("Stapel-Zug läuft - bitte erst eine gezogene Platte wählen und legen.", 409)
    except Exception:
        pass
    return None


@app.route('/api/move/stone', methods=['POST'])
@_serialised
def move_stone():
    if (e := _require_game()) is not None:
        return e
    if (e := _stack_draw_lock()) is not None:
        return e
    if not _both_start_placed():
        return err("Startkacheln fehlen.", 409)
    if (e := _human_turn_guard()) is not None:
        return e
    d = _json_body()
    try:
        raw = d.get('factory_id')
        fid = int(raw) if raw is not None else None
        row = int(d['row'])
        pre_analysis = _teacher_pre_move_snapshot()
        _rust.apply_stone(d['source'], d['color'], row,
                          fid, list(d.get('moon_order', [])))
        _flush_game_log()
        resp = ok()
        fb = _teacher_feedback_from_snapshot(
            pre_analysis, "stone",
            _teacher_played_key("stone", color=d['color'], factory_id=fid, row=row, source=d.get('source')))
        if fb:
            resp["teacher_feedback"] = fb
        return jsonify(resp)
    except Exception as e:
        return err(str(e))


@app.route('/api/move/dome', methods=['POST'])
@_serialised
def move_dome():
    if (e := _require_game()) is not None:
        return e
    if (e := _stack_draw_lock()) is not None:
        return e
    if not _both_start_placed():
        return err("Startkacheln fehlen.", 409)
    if (e := _human_turn_guard()) is not None:
        return e
    d = _json_body()
    try:
        tile_id, slot_row, slot_col = int(d['tile_id']), int(d['slot_row']), int(d['slot_col'])
        if _slot_out_of_range(slot_row, slot_col):
            return err(f"Ungültiger Slot ({slot_row},{slot_col}).")
        pre_analysis = _teacher_pre_move_snapshot()
        _rust.apply_dome(tile_id, slot_row, slot_col, int(d.get('rotation', 0)))
        _flush_game_log()
        resp = ok()
        fb = _teacher_feedback_from_snapshot(
            pre_analysis, "dome_display",
            _teacher_played_key("dome_display", tile_id=tile_id, slot_row=slot_row, slot_col=slot_col))
        if fb:
            resp["teacher_feedback"] = fb
        return jsonify(resp)
    except Exception as e:
        return err(str(e) or "Zug abgelehnt.")


@app.route('/api/move/dome_stack_peek', methods=['POST'])
@_serialised
def move_dome_stack_peek():
    """Aktion A, Schritt 1: eine weitere verdeckte Kuppelplatte ziehen (-1 Pkt).
    Beendet den Zug NICHT -- Rückseite zeigt nur den Typ (special/wild), die
    Vorderseite kommt erst mit move_dome_stack_choose. Gibt den gezogenen Typ
    zurück, damit das Frontend "Special!"/"Wild." anzeigen kann."""
    if (e := _require_game()) is not None:
        return e
    if not _both_start_placed():
        return err("Startkacheln fehlen.", 409)
    if (e := _human_turn_guard()) is not None:
        return e
    try:
        pre_analysis = _teacher_pre_move_snapshot()
        typ = _rust.apply_dome_stack_peek()
        _flush_game_log()
        res = ok()
        res['type'] = typ
        fb = _teacher_feedback_from_snapshot(pre_analysis, "dome_stack_peek", _teacher_played_key("dome_stack_peek"))
        if fb:
            res["teacher_feedback"] = fb
        return jsonify(res)
    except Exception as e:
        return err(str(e) or "Zug abgelehnt.")


@app.route('/api/move/dome_stack_stop', methods=['POST'])
@_serialised
def move_dome_stack_stop():
    """K2/K4: aufhoeren zu ziehen. Deckt die Vorderseiten der gezogenen Platten
    auf (die Antwort traegt sie in `state.pending_stack_draw`), beendet den Zug
    NICHT -- danach folgt move_dome_stack_choose."""
    if (e := _require_game()) is not None:
        return e
    if not _both_start_placed():
        return err("Startkacheln fehlen.", 409)
    if (e := _human_turn_guard()) is not None:
        return e
    try:
        pre_analysis = _teacher_pre_move_snapshot()
        _rust.apply_dome_stack_stop()
        _flush_game_log()
        res = ok()
        fb = _teacher_feedback_from_snapshot(pre_analysis, "dome_stack_stop", _teacher_played_key("dome_stack_stop"))
        if fb:
            res["teacher_feedback"] = fb
        return jsonify(res)
    except Exception as e:
        return err(str(e) or "Zug abgelehnt.")


@app.route('/api/move/dome_stack_choose', methods=['POST'])
@_serialised
def move_dome_stack_choose():
    """Aktion A, Schritt 2: das Ziehen beenden -- eine der bisher gezogenen
    Platten (state.pending_stack_draw) wählen und platzieren, Rest zurück
    unter den Stapel. Beendet den Zug."""
    if (e := _require_game()) is not None:
        return e
    if not _both_start_placed():
        return err("Startkacheln fehlen.", 409)
    if (e := _human_turn_guard()) is not None:
        return e
    d = _json_body()
    try:
        return_order = d.get('return_order')
        if return_order is not None:
            return_order = [int(x) for x in return_order]
        slot_row, slot_col = int(d['slot_row']), int(d['slot_col'])
        if _slot_out_of_range(slot_row, slot_col):
            return err(f"Ungültiger Slot ({slot_row},{slot_col}).")
        pre_analysis = _teacher_pre_move_snapshot()
        _rust.apply_dome_stack_choose(int(d['chosen_id']),
                                      slot_row, slot_col,
                                      int(d.get('rotation', 0)), return_order)
        _flush_game_log()
        resp = ok()
        fb = _teacher_feedback_from_snapshot(
            pre_analysis, "dome_stack", _teacher_played_key("dome_stack", slot_row=slot_row, slot_col=slot_col))
        if fb:
            resp["teacher_feedback"] = fb
        return jsonify(resp)
    except Exception as e:
        return err(str(e) or "Zug abgelehnt.")


@app.route('/api/move/bonus_chip', methods=['POST'])
@_serialised
def move_bonus_chip():
    if (e := _require_game()) is not None:
        return e
    if (e := _stack_draw_lock()) is not None:
        return e
    if not _both_start_placed():
        return err("Startkacheln fehlen.", 409)
    if (e := _human_turn_guard()) is not None:
        return e
    d = _json_body()
    try:
        factory_id = int(d['factory_id'])
        pre_analysis = _teacher_pre_move_snapshot()
        _rust.apply_bonus_chip(factory_id)
        _flush_game_log()
        resp = ok()
        fb = _teacher_feedback_from_snapshot(
            pre_analysis, "bonus_chip", _teacher_played_key("bonus_chip", factory_id=factory_id))
        if fb:
            resp["teacher_feedback"] = fb
        return jsonify(resp)
    except Exception as e:
        return err(str(e))


@app.route('/api/move/start_tile', methods=['POST'])
@_serialised
def move_start_tile():
    if (e := _require_game()) is not None:
        return e
    d = _json_body()
    try:
        slot_row, slot_col = int(d['slot_row']), int(d['slot_col'])
        if _slot_out_of_range(slot_row, slot_col):
            return err(f"Ungültiger Slot ({slot_row},{slot_col}).")
        # Code-Review 2 Befund 9: nur der Spieler, dessen Startplatte ansteht
        # (`start_tile_pending`, wie `ai_start_tile`), und im KI-Spiel nie die KI.
        player = int(d['player'])
        vm = _rust_state().get("valid_moves", [])
        pending = vm[0].get("player") if vm and vm[0].get("type") == "start_tile_pending" else None
        if pending is None or player != pending:
            return err(f"Startplatte: Spieler {player} ist nicht dran.", 409)
        if _ai_player is not None and player == _ai_player:
            return err("Die KI legt ihre Startplatte selbst.", 409)
        _rust.apply_start_tile(player, int(d['tile_id']),
                               slot_row, slot_col,
                               int(d.get('rotation', 0)))
        _flush_game_log()
        return jsonify(ok())
    except Exception as e:
        return err(str(e) or "Zug abgelehnt.")


@app.route('/api/move/pass', methods=['POST'])
@_serialised
def move_pass():
    if (e := _require_game()) is not None:
        return e
    if not _both_start_placed():
        return err("Startkacheln fehlen.", 409)
    if _rust.phase() != "drafting":
        return err("Passen nur in Phase 1 möglich.", 409)
    if (e := _human_turn_guard()) is not None:
        return e
    real_moves = [m for m in _rust_state().get("valid_moves", []) if m.get("type") != "pass"]
    if real_moves:
        return err("Passen nicht erlaubt - es gibt noch gültige Aktionen.")
    try:
        _rust.apply_pass()
        _flush_game_log()
        return jsonify(ok())
    except Exception as e:
        return err(str(e))


@app.route('/api/tiling', methods=['POST'])
@_serialised
def tiling():
    if (e := _require_game()) is not None:
        return e
    if _rust.phase() != "tiling":
        return err("Nicht in der Tiling-Phase", 409)
    d = _json_body()
    pi, e = _tiling_player(d)
    if e is not None:
        return e
    try:
        slot_row, slot_col = int(d['slot_row']), int(d['slot_col'])
        if _slot_out_of_range(slot_row, slot_col):
            return err(f"Ungültiger Slot ({slot_row},{slot_col}).")
        _rust.apply_tiling(pi, int(d['pattern_row']),
                           slot_row, slot_col,
                           int(d['space_index']))
        _flush_game_log()
        return jsonify(ok())
    except Exception as e:
        return err(str(e))


@app.route('/api/tiling/bonus_chips', methods=['POST'])
@_serialised
def tiling_bonus_chips():
    if (e := _require_game()) is not None:
        return e
    if _rust.phase() != "tiling":
        return err("Nicht in der Tiling-Phase", 409)
    d = _json_body()
    pi, e = _tiling_player(d)
    if e is not None:
        return e
    # Code-Review 2 Befund 11: Rumpf und Reihe wurden ausserhalb jedes try
    # gelesen (`null`, fehlendes Feld oder `chip_uses` als Text: 500er).
    try:
        row = int(d['pattern_row'])
        groups = d.get('chip_uses') or []
        if not isinstance(groups, list) or not all(isinstance(g, dict) for g in groups):
            return err("chip_uses muss eine Liste von Gruppen sein.")
        chip_ids = []
        for g in groups:
            ids = g.get('chip_ids') or []
            if not isinstance(ids, list):
                return err("chip_ids muss eine Liste sein.")
            chip_ids.extend(int(cid) for cid in ids)
    except (KeyError, TypeError, ValueError, OverflowError) as ex:
        return err(f"Ungültige Eingabe: {ex}")
    # Das Chip-Modal laesst den Spieler GENAU auswaehlen, welche Plaettchen er
    # ausgibt (`chip_uses` = Gruppen mit `chip_ids`). Bis 2026-08-30 hat dieser
    # Endpunkt die Auswahl weggeworfen und `apply_tiling_chips` gerufen -- das
    # waehlt GREEDY (round_end.rs::greedy_chip_indices: ohne zwei farbgleiche
    # die ersten drei der Hand). Der Spieler bekam also andere Plaettchen
    # abgezogen als er angeklickt hatte, und eine als zweites geplante
    # Vollendung konnte dadurch unmoeglich werden. Seit der additiven Bindung
    # `apply_tiling_chips_with` (py.rs) wird die Auswahl respektiert; die
    # Regelpruefung bleibt in der Engine.
    try:
        if chip_ids:
            # chip_id -> Position in der Hand; die Serialisierung gibt
            # `bonus_chips` in genau der Vec-Reihenfolge aus, die
            # `apply_bonus_chips_with` als Indizes erwartet (serialize.rs:142).
            hand = _json.loads(_rust.state_json())['players'][pi]['bonus_chips']
            position = {}
            for i, chip in enumerate(hand):
                position.setdefault(int(chip['id']), []).append(i)
            indices = []
            for cid in chip_ids:
                if not position.get(cid):
                    return err(f"Bonusplättchen {cid} liegt nicht (mehr) in deiner Hand.")
                indices.append(position[cid].pop(0))
            _rust.apply_tiling_chips_with(pi, row, indices)
        else:
            # Kein Auswahl-Mitschnitt (aelterer Client, Skript): Bestandsweg.
            _rust.apply_tiling_chips(pi, row)
        _flush_game_log()
        return jsonify(ok())
    except Exception as e:
        return err(str(e))



@app.route('/api/tiling/move_to_floor', methods=['POST'])
@_serialised
def tiling_move_to_floor():
    if (e := _require_game()) is not None:
        return e
    d = _json_body()
    pi, e = _tiling_player(d)
    if e is not None:
        return e
    try:
        _rust.move_row_to_floor(pi, int(d['pattern_row']))
        _flush_game_log()
        return jsonify(ok())
    except Exception as e:
        return err(str(e))


@app.route('/api/end_tiling', methods=['POST'])
@_serialised
def end_tiling():
    if (e := _require_game()) is not None:
        return e
    # Mit KI beendet der Mensch (= 1-_ai_player) sein Tiling; danach übernimmt
    # die KI via /api/ai/move. Ohne KI: der aktuelle Spieler.
    pi = (1 - _ai_player) if _ai_player is not None else _rust.current_player()
    if _rust.pending_tiling_count(pi):
        return err("Du hast noch platzierbare Reihen. Bitte lege sie zuerst an die Kuppel!", 409)
    round_before = _rust_state().get('round')
    try:
        _rust.end_tiling(pi)
        # Befund 10: Runde VOR dem Aufruf merken -- beendet die zweite Seite
        # das Tiling, springt die Engine schon in die naechste Runde.
        _tiling_ended.add((round_before, pi))
        _flush_game_log()
        return jsonify(ok())
    except Exception as e:
        return err(str(e))


@app.route('/api/scoring_tiles', methods=['GET'])
def get_scoring_tiles():
    """Statischer Wertungsplatten-Katalog für die Auswahl-UI (aus Rust)."""
    if _mr is None:
        return err("Rust-Engine (mosaic_rust) ist nicht installiert.", 500)
    data = _json.loads(_mr.scoring_tiles_json())
    data["ok"] = True
    return jsonify(data)


@app.route('/api/scoring_tiles/select', methods=['POST'])
@_serialised
def select_scoring_tiles():
    if (e := _require_game()) is not None:
        return e
    d = _json_body()
    try:
        _rust.select_scoring([int(i) for i in d.get('ids', [])])
        _flush_game_log()
        return jsonify(ok())
    except Exception as e:
        return err(str(e))


def _archive_rated_game_log() -> str | None:
    """Kopiert das Log der GERADE beendeten (gewerteten) Partie nach
    ELO_LOG_DIR (static/log/elo/) -- Nutzer-Erweiterung 2026-08-02. Original
    bleibt UNVERAENDERT in LOG_DIR liegen (kein `move`/`rename`): der
    Log-Writer haelt nie eine offene Dateihandle zwischen Requests (jeder
    `_flush_game_log()`-Aufruf oeffnet/schreibt/schliesst synchron innerhalb
    EINES Requests, siehe dortige `with open(..., 'a') as lf:`-Musters) --
    zum Zeitpunkt dieses Aufrufs (innerhalb von /api/end_scoring, NACH dem
    dortigen `_flush_game_log()`) ist die Datei also immer vollstaendig
    geschrieben und geschlossen, ein direktes Kopieren ist sicher. Trotzdem
    bewusst KOPIEREN statt VERSCHIEBEN (nicht `move`): (a) der Client ruft
    `/api/end_game_log` (haengt die SPIELENDE-Zusammenfassung an) typischerweise
    VOR `/api/end_scoring` auf, aber ungesichert per Race (beides sind
    unabhaengige Fetches) -- ein `move` hier koennte der ANHAENGENDEN
    end_game_log-Schreibung die Datei unter den Fuessen wegziehen und einen
    FileNotFoundError ausloesen; (b) der bestehende Download-Button
    ("📄 Log") zeigt weiterhin auf LOG_DIR und soll nach der Wertung nicht
    kaputtgehen. Gibt den Dateinamen im Archiv zurueck, oder None bei Fehler
    (dann faellt der Historien-Eintrag auf den Original-Dateinamen in
    LOG_DIR zurueck -- nie ein Hard-Error, Wertung selbst bleibt unberuehrt)."""
    if _game_log_path is None or not _game_log_path.exists():
        return None
    try:
        import shutil as _shutil
        dest = ELO_LOG_DIR / _game_log_path.name
        _shutil.copy2(_game_log_path, dest)
        return dest.name
    except OSError as e:
        print(f"WARNUNG: Log-Archivierung fuer gewertete Partie fehlgeschlagen ({e}) -- "
              f"Original bleibt in {LOG_DIR}, nur die Elo-Historie referenziert den Original-Pfad.")
        return None


def _mirror_determine_winner(state: dict) -> int:
    """Python-Nachbildung von engine/src/game.rs::determine_winner (REIN
    LESEND aus state_json, keine Engine-Aenderung) -- Punktegleichstand wird
    exakt wie dort per `first_player_next_round` aufgeloest (siehe
    game.rs-Kommentar: `holds_first_player_marker` ist zu diesem Zeitpunkt
    immer false, score_penalty loescht es bei jeder Rundenwertung)."""
    s0 = state["players"][0]["score"]
    s1 = state["players"][1]["score"]
    if s0 > s1:
        return 0
    if s1 > s0:
        return 1
    return state["first_player_next_round"]


def _apply_elo_for_finished_game(state: dict) -> dict:
    """Spielerprofile-Feature (2026-08-02): wertet die GERADE beendete
    Partie fuer alle ausgewaehlten Profile per Standard-Elo (KI-Ratings sind
    fixe Anker, siehe player_profiles.py). Wird vom Aufrufer GENAU EINMAL
    pro Partie aufgerufen (Idempotenz-Schutz per `_game_rated`-Flag) -- ein
    spaeterer Reload/erneuter /api/end_scoring-Aufruf darf nicht nochmal
    werten. Gibt {"0": entry|None, "1": entry|None, "note": str|None}
    zurueck, vom Frontend fuer die Endwertungs-Anzeige genutzt.

    User-Entscheid 2026-08-02: sobald IRGENDWO in der Partie KI-Hilfe genutzt
    wurde (`_hints_used_this_game` -- manueller Tipp ODER automatisches
    Coach-Feedback Stufe 3, siehe new_game()/ai_hint()), wird sie fuer ALLE
    beteiligten Profile ungewertet (`_pp.record_unrated` statt
    `_pp.apply_result`) -- Rating bleibt unveraendert, aber ein Historien-
    Eintrag mit `rated:false` wird trotzdem geschrieben (Transparenz: "das
    hast du gespielt", keine Wertungsgrundlage).

    Abgebrochene Spiele (kein /api/end_scoring erreicht) werten sich von
    selbst nie -- es gibt bewusst keinen expliziten Abbruch-Zustand."""
    winner = _mirror_determine_winner(state)
    # Unentschieden ist nach aktuellem Regelwerk NIE erreichbar (siehe
    # determine_winner-Tie-Break oben) -- Pfad bleibt fuer kuenftige
    # Regelaenderungen (Design-Vorgabe #4).
    result_p0 = 1.0 if winner == 0 else 0.0
    result_p1 = 1.0 - result_p0
    rated = not _hints_used_this_game
    # WARUM ungewertet -- wandert in den Historien-Eintrag und traegt den Text
    # der Oberflaeche (Nutzer-Meldung 2026-09-09: das Endwertungsfenster
    # behauptete "KI-Tipps genutzt" in einer Partie ohne Tipp). Der zweite
    # Grund kommt weiter unten dazu, wenn der KI-Anker nur geschaetzt ist.
    unrated_reason = _pp.UNRATED_HINTS

    # Seed + Log-Referenz (Nutzer-Erweiterung 2026-08-02): NUR gewertete
    # Partien werden nach ELO_LOG_DIR kopiert (Original bleibt zusaetzlich in
    # LOG_DIR) -- ungewertete Partien (Tipps genutzt) referenzieren weiterhin
    # den Original-Dateinamen in LOG_DIR, siehe player_profiles.py-Doku. Die
    # Archivierung passiert LAZY (memoized Closure) und hoechstens einmal je
    # Partie -- NICHT schon hier oben, sonst wuerden auch Gast-Spiele ohne
    # jedes ausgewaehlte Profil unnoetig archiviert (erst `_record()` weiss,
    # ob ueberhaupt ein Profil tatsaechlich gewertet wird).
    seed = _rust.seed() if _rust is not None else None
    _orig_log_name = _game_log_path.name if _game_log_path is not None else None
    _archive_cache = {"done": False, "name": _orig_log_name}

    def _log_ref():
        if rated and not _archive_cache["done"]:
            _archive_cache["name"] = _archive_rated_game_log() or _orig_log_name
            _archive_cache["done"] = True
        return _archive_cache["name"]

    out = {"0": None, "1": None, "note": None}

    def _record(pid, opponent_label, opponent_rating, opponent_is_estimate, result):
        # `unrated_reason` steht im umgebenden Rahmen und kann sich zwischen
        # den beiden Aufrufen nicht mehr aendern -- gelesen, nie geschrieben.
        # Vorfall 2026-08-02: pro-Profil abgesichert, damit ein fehlendes/
        # nicht mehr auffindbares Profil (Datei zwischenzeitlich geleert/
        # ersetzt) NICHT die Wertung der ANDEREN Seite mitreisst (Mensch-vs-
        # Mensch) und v.a. NICHT die gesamte /api/end_scoring-Antwort zum
        # Fehler macht (siehe End-Route: dort sitzt zusaetzlich ein globaler
        # Schutz als zweite Verteidigungslinie fuer alles andere).
        try:
            if rated:
                return _pp.apply_result(pid, opponent_label, opponent_rating,
                                         opponent_is_estimate, result, False,
                                         seed=seed, log=_log_ref())
            return _pp.record_unrated(pid, opponent_label, opponent_rating,
                                       opponent_is_estimate, result,
                                       seed=seed, log=_orig_log_name,
                                       reason=unrated_reason)
        except KeyError:
            print(f"WARNUNG: Elo-Update fuer Profil-ID '{pid}' uebersprungen -- "
                  f"Profil nicht gefunden (Datei evtl. zwischenzeitlich geleert/ersetzt).")
            out["note"] = out["note"] or "Rating nicht gespeichert: Profil nicht gefunden."
            return None
        except Exception as e:
            print(f"WARNUNG: Elo-Update fuer Profil-ID '{pid}' fehlgeschlagen "
                  f"({type(e).__name__}: {e}).")
            out["note"] = out["note"] or f"Rating nicht gespeichert: {e}"
            return None

    if _ai_player is not None:
        # Mensch gegen KI: nur die menschliche Seite kann ein Profil haben,
        # die KI ist der fixe Anker (wird selbst nie aktualisiert).
        human_pi = 1 - _ai_player
        human_profile_id = _profile_p0 if human_pi == 0 else _profile_p1
        if human_profile_id is None:
            out["note"] = "Kein Profil ausgewählt - Spiel ungewertet."
            return out
        ai_identity = _ai_model or "Heuristik"
        ai_elo, ai_is_estimate, ai_node = _ai_anchor()
        # Elo-Betrugsschutz (Nutzer 2026-08-06): GEWERTET wird nur gegen
        # Konfigurationen mit DIREKTER Arena-Kante (is_estimate=False).
        # Vorher wertete auch der Sims-Tier-SCHAETZWERT -- damit liess sich
        # Elo farmen (z.B. Champion@60 schlagen, Anker aber nahe der
        # @400-Staerke geschaetzt). Historien-Eintrag wird trotzdem
        # geschrieben (rated:false, Transparenz wie beim Tipp-Fall).
        if rated and ai_is_estimate:
            out["note"] = (f"{ai_node or f'{ai_identity}@{_ai_sims}'} hat keinen direkten Arena-Anker "
                           f"(nur Schätzwert) - Spiel ungewertet. Gewertete Spiele nur "
                           f"gegen Gegner mit gemessener Stärke.")
            rated = False
            unrated_reason = _pp.UNRATED_NO_DIRECT_ANCHOR
        if ai_elo is None and rated:
            # Kein Anker bekannt: nur bei GEWERTETEN Spielen ein Problem
            # (ohne Anker keine Elo-Rechnung moeglich) -- bei ungewerteten
            # Spielen (Tipps genutzt) wird trotzdem ein Historien-Eintrag
            # geschrieben, auch ohne bekannten Gegner-Wert (opponent_rating=None).
            out["note"] = f"Kein Elo-Anker für {ai_identity}@{_ai_sims} bekannt - Spiel ungewertet."
            return out
        result = result_p0 if human_pi == 0 else result_p1
        entry = _record(human_profile_id, ai_node or f"{ai_identity}@{_ai_sims}",
                         ai_elo, ai_is_estimate, result)
        out[str(human_pi)] = entry
        return out

    # Mensch gegen Mensch: nur werten, wenn BEIDE Seiten ein (unterschiedliches)
    # Profil ausgewählt haben — ohne Gegner-Rating gibt es keinen Anker für
    # eine Elo-Aktualisierung (Design-Vorgabe #3). Bei genutzten Tipps
    # (rated=False) gilt dieselbe Grundvoraussetzung: ohne Gegner-Profil kein
    # sinnvoller Historien-Eintrag.
    if not _profile_p0 or not _profile_p1:
        out["note"] = "Werten nur, wenn beide Spieler ein Profil ausgewählt haben."
        return out
    if _profile_p0 == _profile_p1:
        out["note"] = "Beide Seiten haben dasselbe Profil ausgewählt - ungewertet."
        return out
    p0 = _pp.get_profile(_profile_p0)
    p1 = _pp.get_profile(_profile_p1)
    if p0 is None or p1 is None:
        out["note"] = "Profil nicht gefunden - ungewertet."
        return out
    # Beide Ratings VOR dem Update einfrieren (symmetrisches Matchup) --
    # Standard-Elo-Konvention für gegenseitige Updates, sonst würde die
    # Reihenfolge der Aufrufe das Ergebnis leicht verzerren (nur relevant,
    # wenn rated=True -- bei record_unrated aendert sich ohnehin nichts).
    rating_p0_before = p0["rating"]
    rating_p1_before = p1["rating"]
    out["0"] = _record(_profile_p0, p1["name"], rating_p1_before, False, result_p0)
    out["1"] = _record(_profile_p1, p0["name"], rating_p0_before, False, result_p1)
    return out


@app.route('/api/end_scoring', methods=['POST'])
@_serialised
def end_scoring():
    global _game_rated
    if (e := _require_game()) is not None:
        return e
    if _rust.phase() != "end":
        return err("Spiel noch nicht beendet", 409)
    # Die eigentliche Punktewertung (apply_end_scoring in der Engine) ist
    # STATEFUL und darf nicht an einem spaeteren Profil-/Rating-Fehler
    # scheitern -- eigener try/except NUR dafuer.
    try:
        results = _json.loads(_rust.end_scoring_json())
        _flush_game_log()
    except Exception as e:
        return err(str(e))

    state = _rust_state()  # intern (Elo-Spiegel), vollstaendig
    response = {"ok": True, "state": _rust_view_state(), **results}

    # Spielerprofile/Elo: darf die Endwertung NIEMALS zum Scheitern bringen
    # (Vorfall 2026-08-02: eine Profil-Ausnahme hier hat vorher die GESAMTE
    # /api/end_scoring-Antwort als Fehler zurueckgegeben, obwohl die
    # eigentliche Punktewertung oben laengst erfolgreich und bereits
    # state-veraendernd durchgelaufen war -- der Spieler bekam einen Fehler
    # UND keine Endwertung angezeigt, obwohl das Spiel serverseitig fertig
    # war. Deshalb: eigener, komplett isolierter try/except NUR um die
    # Rating-Logik, mit Server-Log-Zeile bei Fehlern; Elo-Wertung GENAU
    # EINMAL pro Partie (Idempotenz-Schutz per `_game_rated`, falls der
    # Client /api/end_scoring mehrfach aufruft, z.B. nach einem Reload).
    if not _game_rated:
        _game_rated = True
        try:
            response["rating_updates"] = _apply_elo_for_finished_game(state)
        except Exception as e:
            print(f"WARNUNG: Elo-Wertung fuer beendete Partie fehlgeschlagen "
                  f"({type(e).__name__}: {e}) -- Endwertung wird trotzdem normal "
                  f"ausgeliefert, Rating-Teil wird uebersprungen.")
            response["rating_updates"] = {
                "0": None, "1": None,
                "note": "Rating nicht gespeichert: Profil nicht gefunden.",
            }

    return jsonify(response)


@app.route('/api/end_game_log', methods=['POST'])
@_serialised
def end_game_log():
    """Schreibt Spielende-Summary ins Log."""
    if not _rust_active():
        return jsonify(ok())
    if not _rust.is_over():
        return err("Spiel noch nicht beendet", 409)
    if _game_log_path:
        _flush_game_log()
        scores = list(_rust.scores())
        try:
            with open(_game_log_path, 'a', encoding='utf-8') as lf:
                lf.write(f"# {'='*60}\n")
                lf.write(f"# SPIELENDE: {scores}\n")
                lf.write(f"# Seed: {_rust.seed()}\n")
                # Task #97: Lehrer-Kernzahlen als Kommentarzeile (Format-
                # kompatibel -- tools/analyze_game_log.py::load_log()
                # überspringt JEDE Zeile, die mit "#" beginnt und nicht mit
                # "# {" (Header) startet oder auf SPIELENDE_RE matcht, siehe
                # dortige `elif raw_line.startswith("#"): ... continue`).
                if _teacher_level == 3 and _teacher_history:
                    summary = _teacher_player.summary(_teacher_history)
                    del summary["worst"]  # die Zeile traegt nur die Kernzahlen
                    lf.write(f"# TEACHER_SUMMARY: {_json.dumps(summary, ensure_ascii=False)}\n")
        except Exception as e:
            print(f"WARNUNG: Spielende nicht ins Log geschrieben ({type(e).__name__}: {e})")
    return jsonify(ok())


# `/api/stack/peek` entfernt (Code-Review 2026-09-26 Befund 10): die Route gab
# die obersten n VERDECKTEN Kuppelplatten mit Vorderseite aus, ohne Schalter
# und ohne Aufrufer in `static/` oder `tools/`. Die Rust-Bindung
# `peek_stack_json` ist mit entfernt. Das verdeckte Ziehen der GUI laeuft
# ueber `/api/move/dome_stack_peek` (zeigt nur den Typ der Rueckseite).


# ── KI ───────────────────────────────────────────────────────────────────────

@app.route('/api/ai/config', methods=['GET'])
def ai_config():
    """Gibt aktuelle KI-Konfiguration zurück."""
    return jsonify({
        "ok": True,
        "ai_enabled": _ai_player is not None,
        "ai_player": _ai_player,
        "sims": _ai_sims,
        "model": _ai_model or "heuristic",
        "level": _level_opponent.level.id if _level_opponent else None,
        "teacher_level": _teacher_level,
        **(_rating_payload() if _rust is not None else {}),
    })



# `/api/aggression` (GET/POST, Task #28) entfernt (Rueckbau-Plan Schritt 10, E6, Nutzer 2026-12-21):
# der GUI-Slider ist seit 2026-08-05 weg, nichts rief die Route mehr auf, beide Preregs
# (`PREREG_task28_aggression.md`, `PREREG_aggression_style_measurement.md`) sind ENTSCHIEDEN
# (Blend inert). Die Rust-Bindungen `set_aggression_params`/`get_aggression_params` und die
# Knoepfe `MOSAIC_POINTS_UTILITY_W`/`MOSAIC_AGGR_LAMBDA` bleiben (Arena-Werkzeug).


@app.route('/api/ai/move', methods=['GET', 'POST'])
@_with_ai_lock
def ai_move():
    """Lässt die KI (Rust-MCTS) einen Zug ausführen."""
    global _last_ai_log
    if (e := _require_game()) is not None:
        return e
    if _ai_player is None:
        return err("KI-Spieler nicht gesetzt", 409)
    phase = _rust.phase()
    if phase not in ("drafting", "tiling"):
        return err(f"KI kann in Phase '{phase}' nicht ziehen", 409)
    if _rust.current_player() != _ai_player:
        return err("Nicht der Zug der KI" if phase == "drafting"
                           else "Mensch ist noch am Tilen", 409)
    try:
        if _level_opponent is not None:
            res = _level_opponent.step(_rust)
        elif _ai_model is not None:
            # Netz-Modus: kein Text-Trace (anders als Heuristik), dafür Priors+PUCT-Stats im debug-Dict.
            res = _json.loads(_rust.ai_step_net_json(_net_step_sims(), _ai_c_puct, True))
        else:
            # KI-Drafting-Zug immer geloggt ausführen → Trace für den Debugger-Button.
            res = _json.loads(_rust.ai_step_json(_ai_sims, True))
    except Exception as e:
        return err(f"KI-Fehler: {e}", 500)
    if not res.get("applied"):
        return err(res.get("reason", "KI konnte nicht ziehen"), 409)
    if res.get("log_text"):
        _last_ai_log = res["log_text"]
    debug = res.get("debug")  # eine Stufe liefert je Teilentscheid eine Analyse
    for dbg in debug if isinstance(debug, list) else [debug]:
        if isinstance(dbg, dict) and "moves" in dbg:
            dbg["round"]    = _rust.round_number()
            dbg["move_idx"] = len(_ai_debug_history) + 1
            _ai_debug_history.append(dbg)
    _flush_game_log()
    response = ok()
    # Sicht je Sitz (PREREG_entity_search_generations.md par.10.7): die Antwort
    # an den Browser traegt keine Rueckgabe-Reihenfolge der KI (Platten-IDs der
    # zurueckgelegten Kuppelplatten) und keinen Kandidatenbaum. Den Baum liest
    # nur der KI-Debugger, ueber `_ai_debug_history` und seinen eigenen Endpunkt.
    action = res.get("action")
    if isinstance(action, dict) and isinstance(action.get("move"), dict):
        action = dict(action)
        action["move"] = {k: v for k, v in action["move"].items() if k != "return_order"}
    response["ai_action"] = _redact_ai_action(action)
    response["done"]      = res.get("done", False)
    return jsonify(response)


@app.route('/api/ai/start_tile', methods=['GET', 'POST'])
@_with_ai_lock
def ai_start_tile():
    """KI legt ihre Startkuppelplatte (Rust-Heuristik)."""
    if (e := _require_game()) is not None:
        return e
    if _ai_player is None:
        return err("KI-Spieler nicht gesetzt", 409)
    if _rust.both_start_placed():
        return jsonify({"ok": True, "state": _rust_view_state(), "skipped": True})
    vm = _rust_state().get("valid_moves", [])
    pending = vm[0].get("player") if vm and vm[0].get("type") == "start_tile_pending" else None
    if pending != _ai_player:
        # Noch nicht die KI dran (Nicht-Startspieler zuerst) → warten.
        return jsonify({"ok": True, "state": _rust_view_state(), "skipped": True})
    try:
        if _level_opponent is not None:
            res = _level_opponent.place_start_tile(_rust, _ai_player)
        else:
            spec = _champion_spec_for_sims()
            # Ohne Champion-Spec bleibt es beim Default der Engine (300 Sims).
            res = _json.loads(_rust.ai_start_tile_json(_ai_player) if spec is None else
                              _rust.ai_start_tile_json(_ai_player, _cgs.arena_start_sims(spec, _ai_sims)))
    except Exception as e:
        return err(str(e))
    _flush_game_log()
    response = ok()
    response["ai_action"] = _redact_ai_action(res)
    return jsonify(response)


# ── Anzeige-Kalibrierung der Gewinnwahrscheinlichkeit (Weg A, Nutzer 2026-08-09)
# Auftrag: "ehrlichere Gewinnwahrscheinlichkeit" im Spiel. Der Value-Kopf ist
# leicht UEBERKONFIDENT -- gemessener Platt-Fit des amtierenden Champions
# `v21_2d_brierbest` auf dem eingefrorenen Eval-Set (1440 Records, Runden 1-4,
# tools/platt_fit.py -> evaluations/platt_fit_v21.json): B=0,9060, A=-0,0033.
# B<1 heisst: die Ausschlaege sind zu gross. Die Korrektur
#     p_anzeige = sigmoid(A + B * logit(p_roh))
# schrumpft sie auf das gemessene Mass zurueck.
#
# BEWUSST NUR IM ANZEIGEPFAD, NICHT IN DER SUCHE: die Engine hat fuer den
# Suchpfad eigene Knoepfe (MOSAIC_VALUE_CAL_A/B, Task #30) -- die bleiben
# INERT (A=0/B=1), weil Task #30 fuer die Suchseite H0 gemessen hat und eine
# Aenderung dort die Blattwerte und damit die Spielstaerke verschieben wuerde.
# Hier wird ausschliesslich die ANGEZEIGTE Zahl korrigiert; das Rohsignal
# bleibt als `win_prob_raw` erhalten, damit nichts verloren geht.
#
# WICHTIG: A/B sind MODELLSPEZIFISCH. Bei jedem Champion-Wechsel neu messen
# (`python tools/platt_fit.py --models models/alphazero_<neu>.pth`) und hier
# eintragen -- steht als Punkt in der Promotions-Checkliste (STATUS.md).
# Abschalten: MOSAIC_DISPLAY_CAL=0. Ueberschreiben: MOSAIC_DISPLAY_CAL_A/_B.
# Promotion 2026-09-04, Champion v23-b01_k3p10: Anzeige-Fit auf frozen_v3 (zeitgemaesse
# Zustaende, Caveat der Checkliste): A=-0.1080, B=0.5587 (evaluations/platt_fit_v23-b01_k3p10_frozenv3.json);
# Trendmetrik frozen_v1: B=0.6092, A=+0.2678. Vorgaenger v21: A=-0.0033, B=0.9060.
# Promotion 2026-09-09, Champion v26-b01: Anzeige-Fit auf frozen_v3
# A=-0.0732, B=0.6736, Brier 0.22486 (evaluations/artifacts/platt_fit_v26-b01_v3.json);
# Trendmetrik frozen_v1: A=+0.3377, B=0.6587, Brier 0.24492. Vorgaenger v25-b01:
# A=-0.0814, B=0.6386 (Brier 0.2268 auf frozen_v3).
# Promotion 2026-09-10, Champion v27-b01: Anzeige-Fit auf frozen_v3
# A=-0.0476, B=0.6853, Brier 0.22379 (evaluations/artifacts/platt_fit_v27-b01_v3.json);
# Trendmetrik frozen_v1: A=+0.4010, B=0.6335, Brier 0.25135. Vorgaenger v26-b01:
# A=-0.0732, B=0.6736 (Brier 0.22486 auf frozen_v3).
# Promotion 2026-09-12, Champion v28-b02: Anzeige-Fit auf frozen_v3
# A=-0.0539, B=0.6684, Brier 0.22537 (evaluations/artifacts/platt_fit_v28-b02_v3.json);
# Trendmetrik frozen_v1: A=+0.3840, B=0.6074, Brier 0.25217. Vorgaenger v27-b01:
# A=-0.0476, B=0.6853 (Brier 0.22379 auf frozen_v3).
# Promotion 2026-09-25, Champion v32-b01: Anzeige-Fit auf frozen_v3
# A=-0.0127, B=0.5989, Brier 0.22864 (evaluations/artifacts/platt_v32-b01_frozenv3.json,
# im selben Lauf reproduziert der Vorgaenger v31-b01 seine Werte exakt: A=-0.0261, B=0.6006,
# Brier 0.22919); Trendmetrik frozen_v1: A=+0.4273, B=0.5462, Brier 0.26181.
# Promotion 2026-10-03, Champion v34-b01: Anzeige-Fit auf frozen_v3
# A=+0.0059, B=0.5804, Brier 0.22806 (evaluations/artifacts/platt_v34-b01_frozenv3.json,
# im selben Lauf reproduziert der Vorgaenger v32-b01 seine Werte exakt: A=-0.0127, B=0.5989,
# Brier 0.22864); Trendmetrik frozen_v1: A=+0.4738, B=0.5204, Brier 0.26848.
# Promotion 2026-10-09, Champion v35-b16: Anzeige-Fit auf frozen_v3
# A=-0.0312, B=0.5870, Brier 0.22688 (evaluations/artifacts/platt_v35-b16_frozenv3.json,
# im selben Lauf reproduziert der Vorgaenger v34-b01 seine Werte exakt: A=+0.0059, B=0.5804,
# Brier 0.22806); Trendmetrik frozen_v1: A=+0.3981, B=0.5530, Brier 0.25353.
_DISPLAY_CAL_A = float(os.environ.get("MOSAIC_DISPLAY_CAL_A", "-0.0312"))  # v35-b16, Platt frozen_v3 2026-10-09
_DISPLAY_CAL_B = float(os.environ.get("MOSAIC_DISPLAY_CAL_B", "0.5870"))  # v35-b16 (v34-b01: +0.0059 / 0.5804)
_DISPLAY_CAL_ON = os.environ.get("MOSAIC_DISPLAY_CAL", "1") != "0"
# Anzeige-Fit JE MODELL (Promotion g3-b18s2): die Konstanten oben sind die von Tessa (2D-Netz) und
# gelten fuer jedes Modell ohne eigenen Eintrag. Ein Entity-Champion traegt seine eigenen Werte hier
# ein, GEMESSEN mit `tools/platt_fit_dump.py` auf dem Dump von `checkpoint_val_eval.py` (Befehle:
# `PREREG_entity_g4_experiment_plan.md` par.11). Schluessel = Modellname wie in `champion.txt`.
_DISPLAY_CAL_BY_MODEL: dict[str, tuple[float, float]] = {
    # g3-b18s2, gepoolter Fit R1-R5 auf Spalte value_eu (= 0,5 + E[u], was die GUI zeigt), n=193.396 Val-Zeilen
    # (Grundmenge data/window_entity_g3_val.txt, Einheit Zustand); Beleg: evaluations/artifacts/platt_g3-b18s2_dump_r1_5.json.
    # Je Runde A/B: R1 -0,009/1,06, R2 0,055/1,02, R3 0,017/1,12, R4 -0,036/1,34, R5 0,275/1,51 (eine Kurve gilt fuer alle).
    "g3-b18s2_leafeu": (0.0357, 1.2225),
    # g4-b20s2, gleiche Messung, n=191.271 (Grundmenge data/window_entity_g4_val.txt, Einheit Zustand);
    # Beleg: evaluations/artifacts/platt_g4-b20s2_dump_r1_5.json.
    "g4-b20s2_leafeu": (-0.0205, 1.2546),
}
# Fit je Runde (gleiche Messung, Spalte value_eu, Zeilen der Runde; n: R1 30.968, R2 42.845, R3 43.747, R4 42.413,
# R5 33.423). Hat ein Modell hier einen Eintrag, gilt die Kurve der Runde der Stellung; sonst der gepoolte Fit oben.
# Beleg: evaluations/artifacts/platt_g3-b18s2_dump_r1_5.json.
_DISPLAY_CAL_BY_MODEL_ROUND: dict[str, dict[int, tuple[float, float]]] = {
    "g3-b18s2_leafeu": {1: (-0.0089, 1.0595), 2: (0.0553, 1.0164), 3: (0.0165, 1.1209),
                        4: (-0.0363, 1.3420), 5: (0.2745, 1.5110)},
    "g4-b20s2_leafeu": {1: (0.0139, 1.0669), 2: (-0.0071, 1.0411), 3: (-0.0787, 1.2321),
                        4: (-0.0310, 1.4099), 5: (0.0123, 1.3833)},
}


if _CHAMPION_SIDE_SPEC_PATH is not None and _CHAMPION_MODEL not in _DISPLAY_CAL_BY_MODEL:
    print(f"⚠️  Champion {_CHAMPION_MODEL}: kein eigener Anzeige-Fit in _DISPLAY_CAL_BY_MODEL -- die GUI zeigt "
          f"die Gewinnwahrscheinlichkeit mit der Kurve des 2D-Vorgaengers (Checkliste Schritt 5b).")


def _display_cal_for(model_name, round_no=None):
    """(A, B) des angezeigten Modells (bei vorhandenem Rundenfit der Runde `round_no`);
    die Umgebungsknoepfe MOSAIC_DISPLAY_CAL_A/_B gewinnen."""
    if "MOSAIC_DISPLAY_CAL_A" in os.environ or "MOSAIC_DISPLAY_CAL_B" in os.environ:
        return _DISPLAY_CAL_A, _DISPLAY_CAL_B
    by_round = _DISPLAY_CAL_BY_MODEL_ROUND.get(model_name, {}).get(round_no)
    if by_round is not None:
        return by_round
    return _DISPLAY_CAL_BY_MODEL.get(model_name, (_DISPLAY_CAL_A, _DISPLAY_CAL_B))


def _calibrate_display_win_prob(analysis):
    """Ersetzt `value_debug.win_prob` durch die kalibrierte Wahrscheinlichkeit
    und legt das Rohsignal unter `win_prob_raw` ab. Reine Anzeige-Transformation
    (idempotent-sicher: wenn `win_prob_raw` schon existiert, wird nichts
    nochmals transformiert). Fehlt das Feld oder ist die Kalibrierung aus,
    bleibt `analysis` unveraendert."""
    if not _DISPLAY_CAL_ON or not isinstance(analysis, dict):
        return analysis
    vd = analysis.get("value_debug")
    if not isinstance(vd, dict) or vd.get("win_prob") is None or "win_prob_raw" in vd:
        return analysis
    try:
        p = float(vd["win_prob"])
    except (TypeError, ValueError):
        return analysis
    eps = 1e-6
    p = min(max(p, eps), 1.0 - eps)
    z = _math.log(p / (1.0 - p))
    try:
        round_no = int(_rust.round_number()) if _rust is not None else None
    except Exception:
        round_no = None
    cal_a, cal_b = _display_cal_for(_ai_model, round_no)
    p_cal = 1.0 / (1.0 + _math.exp(-(cal_a + cal_b * z)))
    vd["win_prob_raw"] = float(vd["win_prob"])
    vd["win_prob"] = p_cal
    vd["win_prob_calibrated"] = True
    vd["win_prob_cal_ab"] = [cal_a, cal_b]
    return analysis


@app.route('/api/ai/debug', methods=['GET'])
def ai_debug():
    """Analyse der AKTUELLEN Stellung (ohne Zug auszuführen), aus der Rust-KI."""
    if (e := _require_game()) is not None:
        return e
    try:
        if _ai_model is not None:
            analysis = _calibrate_display_win_prob(
                _level_opponent.analyse(_rust) if _level_opponent is not None else
                _json.loads(_rust.ai_debug_net_json(_net_step_sims(), _ai_c_puct)))
        else:
            analysis = _json.loads(_rust.ai_debug_json(_ai_sims))
    except Exception as e:
        return err(f"Analyse nicht verfügbar: {e}", 500)
    if not isinstance(analysis, dict):
        return jsonify({"ok": True, "moves": [], "current_player": _rust.current_player()})
    analysis["ok"] = True
    return jsonify(analysis)


@app.route('/api/ai/debug_history', methods=['GET'])
def ai_debug_history():
    """Komplette KI-Zug-Analyse-Historie des aktuellen Spiels."""
    return jsonify({"ok": True, "history": _ai_debug_history, "count": len(_ai_debug_history)})


@app.route('/api/ai/debug_history/<int:index>', methods=['GET'])
def ai_debug_history_entry(index):
    """Ein Eintrag der Historie; die Suche einer Stufe wird beim ersten Abruf nachgerechnet (`search_player.py`).
    Eigene Sperre statt `_ai_lock`: gerechnet wird auf Kopien, der naechste KI-Zug darf daran nicht scheitern."""
    history, opponent = _ai_debug_history, _level_opponent  # eine neue Partie ersetzt beide
    if index >= len(history):
        return err("Diesen KI-Zug gibt es nicht.", 404)
    with _explain_lock:
        if "decision" in history[index]:
            try:
                history[index] = opponent.explain(history[index])
            except Exception as e:
                return err(f"Analyse nicht verfügbar: {e}", 500)
    return jsonify({"ok": True, "entry": history[index]})


@app.route('/api/ai/last_log', methods=['GET', 'POST'])
def ai_last_log():
    """Schreibt den vollständigen MCTS-Trace des ZULETZT gespielten KI-Zugs als Textdatei."""
    if not _last_ai_log:
        return err("Noch kein KI-Zug protokolliert.", 404)
    try:
        text = _last_ai_log() if callable(_last_ai_log) else _last_ai_log  # Stufe mit Suche: erst jetzt nachgerechnet
        ts = _dt.datetime.now().strftime("%Y%m%d_%H%M%S")
        fname = f"mcts_lastmove_{ts}.txt"
        with open(LOG_DIR / fname, 'w', encoding='utf-8') as f:
            f.write(text)
        return jsonify({
            "ok": True,
            "file": fname,
            "url": f"/static/log/{fname}",
            "lines": text.count("\n") + 1,
        })
    except Exception as e:
        return err(f"Log-Fehler: {e}", 500)



# ── Lehrer-Modus (Task #97) ──────────────────────────────────────────────────

@app.route('/api/teacher/config', methods=['GET'])
def teacher_config():
    return jsonify({
        "ok": True,
        "level": _teacher_level,
    })


@app.route('/api/teacher/config', methods=['POST'])
@_serialised
def teacher_config_set():
    """Setzt die Lehrer-Stufe während des Spiels (analog /api/ai/config)."""
    global _teacher_level, _teacher_cache
    d = _json_body()
    if 'level' in d:
        try:
            lvl = int(d['level'])
        except (TypeError, ValueError, OverflowError):
            return err("teacher_level muss 0-3 sein.")
        if lvl not in (0, 1, 2, 3):
            return err("teacher_level muss 0-3 sein.")
        _teacher_level = lvl
    _teacher_cache = {"key": None, "analysis": None}  # Stufenwechsel -> alte Analyse verwerfen
    return jsonify({"ok": True, "level": _teacher_level})


@app.route('/api/ai/hint', methods=['GET'])
def ai_hint(select=None):
    """Lehrer-Tipp (Stufe 1/2/3): Top-3-Kandidaten (Nutzer-Feedback, vorher
    Top-5) der Analyse des AKTUELLEN (menschlichen) Zustands -- nur gültig,
    wenn der Mensch am Zug UND in der Drafting-Phase ist. Lehrer ist immer
    der Meister mit doppelter Suche (`_teacher_compute_analysis`). `select` waehlt
    im Tutorial-Spiel aus der Rangliste (`guided_game.distinct_moves`)."""
    global _hints_used_this_game
    if (e := _require_game()) is not None:
        return e
    if _teacher_level == 0:
        return err("Lehrer-Modus ist aus.", 409)
    if _ai_player is None:
        return err("Tipps gibt es nur im Spiel gegen die KI.", 409)
    if _rust.current_player() == _ai_player:
        return err("Nicht dein Zug.", 409)
    if _rust.phase() != "drafting":
        return err("Tipps gibt es nur in der Drafting-Phase.", 409)
    # Spielerprofile: Tipp-Nutzung wird im Elo-Historien-Eintrag vermerkt
    # (Feld hints_used, siehe player_profiles.py::apply_result) -- das Spiel
    # zaehlt trotzdem ganz normal (Design-Vorgabe #4: werten, nur vermerken).
    _hints_used_this_game = True
    analysis = _teacher_cached_or_fresh_analysis()
    moves = analysis.get("moves") if isinstance(analysis, dict) else None
    if not moves:
        return err("Analyse derzeit nicht verfügbar.", 500)

    ranked = sorted(moves, key=lambda m: -(m.get("mcts_q") or 0.0))
    top_n = select(ranked) if select else ranked[:TEACHER_HINT_TOP_N]
    top_win_pct = top_n[0].get("mcts_win_pct") or 0.0
    candidates = []
    for i, mv in enumerate(top_n):
        typ = mv.get("type")
        params = _teacher_action_params(typ, mv.get("description", ""))
        br = mv.get("best_rotation")
        if params is not None and isinstance(br, dict) and br.get("rotation") is not None:
            params["rotation"] = int(br["rotation"])
        # REIHENFOLGE-EMPFEHLUNG fuer die beiden Dialoge (2026-09-19, Nutzer:
        # "das gui bleibt so wie es ist. also kannst einen hinweis im dialog
        # machen"). Die Information liegt im ROHEN Aktions-Dict des Kandidaten
        # (`serialize.rs::action_to_dict`: `moon_order` beim Steinzug Z.550,
        # `return_order` beim Stapelzug Z.565) -- `_teacher_action_params` liest
        # sie nicht, weil es nur die Beschreibung parst und die Reihenfolge dort
        # gar nicht vorkommt (genau der Grund, warum Kandidaten im Panel
        # identisch aussehen koennen).
        #
        # KEIN Umbau des Spielablaufs: die Oberflaeche fragt beide Reihenfolgen
        # weiter im eigenen Dialog ab, sie bekommt jetzt nur die Empfehlung dazu.
        raw = mv.get("action")
        if params is not None and isinstance(raw, dict):
            if raw.get("moon_order"):
                params["moon_order"] = list(raw["moon_order"])
            if raw.get("return_order"):
                params["return_order"] = list(raw["return_order"])
        cand = {
            "rank":        i + 1,
            "description": _teacher_describe_move(mv),
            "type":        typ,
            "action":      params,
        }
        if _teacher_level >= 2:
            wp = mv.get("mcts_win_pct")
            cand["win_pct"]      = round(wp, 1) if wp is not None else None
            cand["delta_win_pp"] = round(top_win_pct - wp, 1) if wp is not None else None
        candidates.append(cand)

    return jsonify({"ok": True, "level": _teacher_level, "candidates": candidates})


@app.route('/api/teacher/summary', methods=['GET'])
def teacher_summary():
    """Endbilanz des Coach-Modus (Stufe 3) der laufenden/letzten Partie."""
    return jsonify({"ok": True, **_teacher_player.summary(_teacher_history)})


_guided_session = _guided.GuidedGame()
_guided.register(
    app, _guided_session, current_game=lambda: _rust,
    log_name=lambda: _game_log_path.name if _game_log_path else None,
    tiling_done=lambda: (_rust.round_number(), _guided.HUMAN) in _tiling_ended,
    hint=lambda: ai_hint(_guided.distinct_moves).get_json())


if __name__ == '__main__':
    # Reloader per Default AUS (Nutzer-Entscheid 2026-08-29): der Werkzeug-
    # Stat-Reloader beobachtet den ganzen Projektbaum, JEDE .py-Aenderung
    # (auch reine Doku in tools/) startete den Server mitten in laufenden
    # Partien neu (docs/pitfalls.md, Vorfall 23:21). Wer beim Entwickeln
    # Auto-Reload will, setzt MOSAIC_SERVER_RELOAD=1.
    use_reloader = os.environ.get("MOSAIC_SERVER_RELOAD") == "1"
    # Code-Review 2026-09-26 Befund 21: der Werkzeug-Debugger (`debug=True`)
    # zeigt bei jedem unbehandelten Fehler eine interaktive Konsole, die
    # beliebigen Python-Code im Serverprozess ausfuehrt. Nur noch per
    # Umgebung, Default AUS -- dasselbe Muster wie MOSAIC_SERVER_RELOAD oben.
    use_debug = os.environ.get("MOSAIC_SERVER_DEBUG") == "1"
    print("Mosaic-AI Server läuft auf http://localhost:5000"
          + ("" if use_reloader else " (Auto-Reload AUS)")
          + (" (Debug-Modus AN)" if use_debug else ""))
    app.run(debug=use_debug, port=5000, use_reloader=use_reloader)
