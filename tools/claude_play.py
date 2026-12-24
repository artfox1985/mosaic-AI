# -*- coding: utf-8 -*-
"""Spiel-Interface Claude gegen Netz (PREREG_claude_play_interface.md, Nutzer-Auftrag 2026-09-06).

Jeder Zug ist ein eigener Prozess: der Zustand wird bei jedem Aufruf aus `.state_exact.json`
wiederhergestellt (Partien vor 2026-12-24: per Replay). Das Maschinen-Log
`.engine.log` (Server-Format wie `static/log/game_*.log`, inklusive Kopfzeilen und der
`#a`-Maschinenzeilen) per `tools/analyze_game_log.Replayer` rekonstruiert, damit jede Partie
mit den vorhandenen Sonden auswertbar bleibt (par.3.1). Claude sieht genau das, was
`serialize.rs` liefert und das Netz kodiert (par.3.2), nicht mehr. Tiling legt Claude
selbst (Nutzer 2026-09-06 12:50: "tiling spielst selber").

ZWEI Logdateien je Partie, und der Unterschied ist der Informationsstand (Nutzer-Entscheid
2026-09-10, "Die Reihenfolge der zurueckgelegten Kuppelplatten ist nur fuer den Spieler
sichtbar, der sie auch erstellt"):

  `.engine.log`  vollstaendig, fuer den Replayer -- mit Kopf und `#a`-Zeilen, und damit auch
                 mit der `return_order` des Gegners.
  `game.log`     die Lesefassung fuer Claude: jede Zeile, die NICHT mit "#" beginnt. Das ist
                 dieselbe Filterung, die die Web-Anzeige macht (serialize.rs::state_to_json).

Wer die Partie liest, liest `game.log`. `.engine.log` und `.state_exact.json` (exakter Zustand, aus
dem jeder Aufruf die Partie wiederherstellt) sind Maschinenstand, kein Spielerwissen.

Aufrufe (Projektordner; Netz-Zuege sind CPU-Auftraege -> NICHT neben einer Arena oder Sonde):
    python -X utf8 tools/claude_play.py new --game g01 --seed 20260906 --first-player 0
    python -X utf8 tools/claude_play.py show --game g01
    python -X utf8 tools/claude_play.py move --game g01 "s 2 rot 3"
    python -X utf8 tools/claude_play.py note --game g01 "R2: Netz laesst Reihe 6 liegen (Zeile 41)"
    python -X utf8 tools/claude_play.py step --game g01     # NUR die KI ziehen lassen (Notausgang)

Zugnotation (par.3.3), Farben blau gelb rot schwarz tuerkis (auch B G R S T):
    s <quelle> <farbe> <reihe|floor> [mond:<farbe,...>]   Stein; Quelle = 1-4 (Sonnenseite der Fabrik),
                                                          m (Mondzug, Aktion C), gf (grosse Fabrik,
                                                          Sonne); <reihe> 0-5 oder "floor";
                                                          die Anzeige nennt zu jedem legalen Zug die Kurzform.
                                                          Bei Aktion C steht dort zusaetzlich die STUECKZAHL
                                                          ("s m tuerkis x4 0-3|floor") und, wo sie die freie
                                                          Kapazitaet einer Zielreihe uebersteigt, wie viele
                                                          Steine auf die Strafleiste fielen. Die Zahl darf
                                                          beim Zug mitkopiert werden, sie wird ignoriert.
                                                          Aktion C ist IMMER global: sie nimmt den obersten
                                                          Stein der Farbe von JEDEM Mondstapel plus alle
                                                          dieser Farbe aus dem Pool der grossen Fabrik
                                                          (docs/engine_manual.md, Phase 1 C). Eine Auswahl
                                                          EINER Fabrik gibt es nicht; `m1`-`m4` und `gm`
                                                          werden darum abgewiesen (der Zuggenerator erzeugt
                                                          sie nicht; seit K11 lehnt auch die Engine solche
                                                          Teilzuege ab, sobald sie weniger als Aktion C
                                                          nehmen, validation.rs partial_moon_take_error)
                                                          `mond:` darf nur wegbleiben, wenn die Reste
                                                          nichts zu entscheiden lassen (hoechstens einer
                                                          oder lauter gleichfarbige); sonst weist das
                                                          Werkzeug ab und nennt die Reste. Unten zuerst,
                                                          erreichbar ist spaeter nur der oberste Stein.
    d <platte> <slot_r> <slot_c> [rot]                    Kuppelplatte aus der Auslage (rot 0/90/180/270)
    peek                                                  verdeckt vom Stapel ziehen (Aktion A, Schritt 1).
                                                          Gezogene Platten zeigen bis `stop` NUR den Typ
                                                          der Rueckseite (wild/spezial): keine Nummer,
                                                          keine Vorderseite. Regel (Nutzer 2026-09-13):
                                                          erst wer aufhoert zu ziehen, dreht um; die
                                                          Nummer allein wuerde die Vorderseite ueber den
                                                          18er-Katalog verraten (par.14, 2026-10-08).
    stop                                                  Ziehen beenden und die gezogenen Platten
                                                          umdrehen (kein Engine-Zug, nur Fenster-Sicht);
                                                          danach zeigt `show` Nummern, Vorderseiten und
                                                          die choose-Zuege
    choose <platte> <slot_r> <slot_c> [rot] [zurueck:<id,...>]  gezogene Platte legen (erst nach `stop`)
    chip <fabrik>                                         Bonuschip nehmen
    start <platte> <slot_r> <slot_c> [rot]                Startplatte legen (Anfang der Partie)
    pass
    -- Tiling-Phase (Claude am Zug): --
    tile <reihe> <r> <c>        Stein aus Musterreihe <reihe> auf Rasterzelle (r, c) (r = Reihe der Zeile)
    chips <reihe> [i,j,...]     Reihe mit Bonuschips vollenden; optional die Chips selbst waehlen
                                (Positionen in der eigenen Chipliste ab 0; ohne Angabe waehlt
                                die Engine die ersten passenden)
    floor <reihe>               unplatzierbare Reihe raeumen
    done                        Tiling beenden (danach zieht das Netz weiter)
"""
from __future__ import annotations

import argparse
import datetime as dt
import json
import os
import re
import sys
import time
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "tools"))

GAMES_DIR = REPO / "evaluations" / "artifacts" / "claude_play"
# "end" = nach Runde 5, "final" = nach der Endwertung (serialize.rs, Phase::End / Phase::Final).
END_PHASES = ("end", "final")
COLORS = {"blau": "B", "gelb": "G", "rot": "R", "schwarz": "S", "türkis": "T", "bunt": "*"}
COLOR_IN = {"b": "blau", "blau": "blau", "g": "gelb", "gelb": "gelb", "r": "rot", "rot": "rot",
            "s": "schwarz", "schwarz": "schwarz", "t": "türkis", "tuerkis": "türkis", "türkis": "türkis"}
# Spec-Felder des Gegners als Env-Knoepfe, VOR dem Import der Engine gesetzt
# (OnceLock-Getter lesen nur einmal je Prozess). Die Abbildung steht seit
# 2026-09-21 in `spec_env.py` -- sie stand hier und in `server.py` wortgleich
# und lag in beiden zwoelf Felder hinter `net_mcts.rs::KNOWN_FIELDS`
# (par.8h Fund 6). Der Name bleibt re-exportiert, `tools/oracle_metrics.py`
# hat ihn frueher von hier bezogen.
from champion_gui_spec import arena_sims, arena_start_sims, node_kind
from spec_env import SPEC_TO_ENV  # noqa: F401 -- Re-Export fuer Altaufrufer


# ---------------------------------------------------------------- Partie-Verzeichnis
def game_dir(name: str) -> Path:
    return GAMES_DIR / name


def engine_log_path(name: str) -> Path:
    """Der VOLLE Log-Strom der Partie (Replayer-Eingabe). Rueckfall auf
    `game.log`, solange eine Partie von vor dem 2026-09-10 kein `.engine.log`
    hat (g01): deren `game.log` traegt noch den kompletten Strom."""
    d = game_dir(name)
    eng = d / ".engine.log"
    return eng if eng.exists() else d / "game.log"


def load_manifest(name: str) -> dict:
    return json.loads((game_dir(name) / "manifest.json").read_text(encoding="utf-8"))


def save_manifest(name: str, m: dict) -> None:
    """Manifest schreiben, mit Wiederholversuchen gegen kurzzeitige Sperren.

    OneDrive sperrt eine Datei waehrend der Synchronisierung fuer Sekundenbruchteile.
    In g06 (2026-09-11) ist `drive_ai` genau daran gestorben, NACHDEM die KI ihren Zug
    schon berechnet hatte; der Zug ging verloren, weil `append_log` erst danach kommt
    (PREREG_claude_play_interface.md par.9)."""
    path = game_dir(name) / "manifest.json"
    payload = json.dumps(m, indent=2, ensure_ascii=False) + "\n"
    for attempt in range(6):
        try:
            path.write_text(payload, encoding="utf-8", newline="\n")
            return
        except OSError:   # PermissionError (OneDrive) und EINVAL (Rauchprobe 2026-12-24)
            if attempt == 5:
                raise
            time.sleep(0.5)


def apply_spec_env(spec_path: Path) -> None:
    """Spec-Felder setzen. Ein Feld OHNE Env-Knopf wird laut gemeldet: still
    uebergangen hiesse, dass ein A/B-Lauf zwei identische Arme faehrt."""
    from spec_env import apply_spec_env as _apply
    bericht = _apply(spec_path)
    if bericht["unbekannt"]:
        print(f"WARNUNG: {spec_path.name} traegt Felder OHNE Env-Knopf, sie wirken NICHT: "
              + ", ".join(bericht["unbekannt"]))


def resolve_model(name: str) -> Path:
    for c in (REPO / "models" / f"alphazero_{name}.onnx", REPO / "models" / "frozen_champions" / name / "model.onnx"):
        if c.exists():
            return c
    raise SystemExit(f"Modell '{name}' nicht gefunden (models/alphazero_{name}.onnx, models/frozen_champions/{name}/model.onnx)")


# ---------------------------------------------------------------- Engine laden / Zustand aufbauen
def engine(m: dict):
    apply_spec_env(REPO / m["spec"])
    from champion_gui_spec import apply_entity_runtime_env
    apply_entity_runtime_env(load_spec(m))   # native Entity-Inferenz wie in den Arenen
    import mosaic_rust as mr  # noqa: WPS433 (nach dem Env-Setzen)
    return mr


def load_spec(m: dict) -> dict:
    return json.loads((REPO / m["spec"]).read_text(encoding="utf-8"))


def attach_opponent(m: dict, g) -> None:
    """Netz und Spec des Gegners in die Partie laden, nach JEDEM Neuaufbau (jeder Zug ist ein Prozess).

    Seiten-Felder eines Entity-Netzes (`two_pass_symmetric`, `node_kind_net_sims`, ...) haben keinen
    Env-Knopf; sie erreichen die Suche nur ueber `PyGame.load_search_spec` (Muster:
    `server.py::_attach_champion_spec`). Ohne Seiten-Felder bleibt es beim Env-Weg.
    Scheitert das Laden, bricht der Aufruf ab, statt gegen einen anderen Agenten zu spielen."""
    if m["opponent"] == "heuristic":
        return
    g.load_net(str(REPO / m["model_path"]))
    from champion_gui_spec import needs_side_spec
    if needs_side_spec(load_spec(m)):
        g.load_search_spec(str(REPO / m["spec"]))


# Schalter fuer die Umgehung unten, seit 2026-10-08 AUS: der Replayer leitet die
# Mondreihenfolge jetzt selbst aus den `choose_moon_top`-Zeilen ab
# (analyze_game_log.py, `Replayer.derive_moon_order_from_nodes`), ohne das Log
# umzuschreiben. Die Funktion bleibt als Lesehilfe: sie hat g11/g12 schon
# umgeschrieben (Manifest-Feld `moon_hint_normalized`), und diese Logs laufen
# mit dem neuen Replayer weiter durch, weil Hinweis- und Knotenfolge dort gleich
# sind. Nur wieder anschalten, wenn der Replayer-Weg ausfaellt.
NORMALIZE_MOON_HINTS_BEFORE_REPLAY = False


def normalize_moon_hints(log_path: Path) -> int:
    """`moon_order` der Netz-Steinzuege in `.engine.log` auf die tatsaechlich gespielte Reihenfolge setzen.

    Befund 2026-10-08 (g11, Runde 2): das `#a`-Feld `moon_order` eines Netz-Steinzugs traegt nur
    die kanonische (nach Farbindex sortierte) Reihenfolge; die WIRKLICHE Reihenfolge der
    Restfliesen entscheidet der Netz-Knoten `choose_moon_top`, der danach als eigene `#a`-Zeile
    folgt (erste Zeile = oberster Stein, dann der naechste, der Rest bleibt unten). Der Replayer
    (`analyze_game_log.py`, ID-Weg) probiert nur Hinweis- und kanonische Reihenfolge, die beide
    gleich sind, und bricht bei jeder anderen Wahl mit "Replay-Divergenz" ab. In Runde 1 war die
    Wahl zufaellig die sortierte, darum fiel es erst jetzt auf.

    Umgehung NUR hier (der Replayer ist von laufenden Lauefen mitbenutzt und bleibt unberuehrt):
    die Reihenfolge wird aus den Knotenzeilen abgeleitet und idempotent ins Log zurueckgeschrieben.
    Unten -> oben = verbleibende Farben (in Hinweisreihenfolge) + umgekehrte Knotenfolge.
    Gibt die Zahl umgeschriebener Zeilen zurueck.

    Seit 2026-10-08 ruft `rebuild_game` sie nicht mehr auf (Schalter
    `NORMALIZE_MOON_HINTS_BEFORE_REPLAY`); der saubere Fix sitzt im Replayer."""
    if not log_path.exists():
        return 0
    lines = log_path.read_text(encoding="utf-8").split("\n")
    changed = 0
    for i, ln in enumerate(lines):
        if not ln.startswith("#a "):
            continue
        try:
            rec = json.loads(ln[3:])
        except ValueError:
            continue
        a = rec.get("a") or {}
        order = a.get("moon_order")
        if a.get("type") != "stone" or not order or len(order) < 2:
            continue
        nodes = []
        for ln2 in lines[i + 1:]:
            if not ln2.startswith("#a "):
                if ln2.startswith("[R") or ln2.strip() == "":
                    continue
                break
            try:
                r2 = json.loads(ln2[3:])
            except ValueError:
                break
            a2 = r2.get("a") or {}
            if a2.get("type") != "choose_moon_top" or r2.get("p") != rec.get("p"):
                break
            nodes.append(a2["color"])
        if not nodes:
            continue
        rest = list(order)
        for c in nodes:
            if c in rest:
                rest.remove(c)
        new_order = rest + list(reversed(nodes))
        if sorted(new_order) == sorted(order) and new_order != order:
            a["moon_order"] = new_order
            lines[i] = "#a " + json.dumps(rec, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
            changed += 1
    if changed:
        log_path.write_text("\n".join(lines), encoding="utf-8", newline="\n")
    return changed


def rebuild_game(name: str, m: dict):
    """PyGame wiederherstellen, Netz und Spec laden, (Modul, g) zurueckgeben.

    Seit 2026-12-24 aus dem exakten Schnappschuss (`snapshot_path`); Partien davor haben keinen und
    laufen weiter ueber den Replayer. Grund: der Replayer kennt den Stopp-Teilzug der Entity-Netze
    nicht ("hoert auf zu ziehen", K2) und brach nach dem ersten Stapelzug des Netzes ab."""
    mr = engine(m)
    snap = snapshot_path(name)
    if snap.exists():
        # RNG der neuen Instanz (Turm-Nachfuellung, Such-Seeds): je Aufruf anders, aber
        # reproduzierbar aus Partie-Seed und Zahl der Schnappschuesse.
        g = mr.PyGame.from_state_json_exact(
            snap.read_text(encoding="utf-8"), (int(m["seed"]) * 1_000_003 + int(m.get("snapshots", 0))) % 2**63)
        attach_opponent(m, g)
        return mr, g
    import analyze_game_log as agl
    log_path = engine_log_path(name)
    if NORMALIZE_MOON_HINTS_BEFORE_REPLAY:
        n_fixed = normalize_moon_hints(log_path)
        if n_fixed:
            m["moon_hint_normalized"] = int(m.get("moon_hint_normalized", 0)) + n_fixed
            save_manifest(name, m)
    rep, _lines, li, div = agl.run(log_path, model_path=None, sims=1, c_puct=0.3, do_oracle=False, limit=None)
    if div:
        raise SystemExit(f"Replay-Divergenz in {log_path.name}: {div}")
    g = rep.g
    # Seit 2026-09-07 schreibt die Engine den Pass als eigene Log-Zeile, der Replayer
    # spielt ihn nach; das Manifest-Feld `trailing_pass` (Blocker 3 von g01) ist damit
    # nur noch fuer Logs aus der Zeit davor von Bedeutung und wird nicht mehr gesetzt.
    tp = m.get("trailing_pass")
    if tp is not None and not m.get("engine_logs_pass", False)             and json.loads(g.state_json()).get("phase") == "drafting" and g.current_player() == tp:
        g.apply_pass()
    attach_opponent(m, g)
    return mr, g


def snapshot_path(name: str) -> Path:
    """Exakter Zustand der Partie. Maschinenstand wie `.engine.log`: enthaelt Beutel- und
    Stapelreihenfolge und die Vorderseiten verdeckter Platten, ist also KEIN Spielerwissen."""
    return game_dir(name) / ".state_exact.json"


def write_snapshot(name: str, g) -> None:
    """Schnappschuss ersetzen (erst Nebendatei, dann umbenennen, damit nie ein halber Stand liegt)."""
    path = snapshot_path(name)
    tmp = path.with_suffix(".tmp")
    tmp.write_text(g.state_json_exact(), encoding="utf-8", newline="\n")
    for attempt in range(6):
        try:
            os.replace(tmp, path)
            return
        except OSError:   # siehe `save_manifest`
            if attempt == 5:
                raise
            time.sleep(0.5)


def append_log(name: str, g, since: int, m: dict | None = None) -> int:
    """Neue Log-Zeilen wegschreiben -- VOLL nach `.engine.log`, gefiltert nach `game.log`.

    Die Filterung ist dieselbe wie in der Web-Anzeige (serialize.rs::state_to_json):
    alles mit "#"-Praefix ist Maschinenstand. Konkret haelt sie die `#a`-Zeilen des
    GEGNERS heraus, und damit dessen `return_order` -- welche Kuppelplatten er in
    welcher Reihenfolge unter den Stapel gelegt hat, sieht nur er selbst
    (Nutzer-Entscheid 2026-09-10, game.rs::execute_draw_from_stack).

    Alt-Partien ohne `.engine.log` (g01) behalten ihren EINEN gemischten Strom in
    `game.log` -- ein zweiter, kopfloser `.engine.log` waere ab der naechsten
    Rekonstruktion die falsche Quelle (`load_log` braucht die "# {...}"-Kopfzeile)."""
    new = g.log_since(since)
    if new:
        eng = engine_log_path(name)
        with open(eng, "a", encoding="utf-8", newline="\n") as fh:
            for e in new:
                fh.write(f"{e}\n")
        if eng.name != "game.log":
            visible = [e for e in new if not e.startswith("#")]
            if visible:
                with open(game_dir(name) / "game.log", "a", encoding="utf-8", newline="\n") as fh:
                    for e in visible:
                        fh.write(f"{e}\n")
    if m is not None and (snapshot_path(name).exists() or m.get("snapshots") is not None):
        m["snapshots"] = int(m.get("snapshots") or 0) + 1
        write_snapshot(name, g)
        save_manifest(name, m)
    return g.log_len()


# ---------------------------------------------------------------- Netz-Zuege bis Claude dran ist
def ai_lines(g, seen: int) -> tuple[list[str], int]:
    """Sichtbare Logzeilen, die die Engine seit `seen` geschrieben hat, plus neue Marke.

    2026-09-11: ERSETZT die frueher gedruckte `action.description`. Deren Zaehler sind
    nachweislich falsch (`0x Stein tuerkis von F1 -> Reihe 2 [0/2]`, waehrend die Reihe
    danach auf 1/2 stand; `[4/4] (+1 Strafleiste)` bei leerer Leiste), das Engine-Log
    danebent traegt dieselbe Aktion korrekt als `2 (2)x`. Quelle der Beschreibung ist
    `mcts.rs::label_search_move` ueber `tiles_taken`; die Ursache dort ist offen
    (PREREG_claude_play_interface.md par.9 Punkt 2). Der Spielbetrieb braucht sie nicht:
    die Engine schreibt fuer jede Aktion ohnehin ihre Klartextzeile, und genau die steht
    auch in `game.log`. `#`-Zeilen bleiben draussen (Maschinenstand, s. `append_log`)."""
    new = [l for l in g.log_since(seen) if not l.startswith("#")]
    return new, g.log_len()


def drive_ai(name: str, m: dict, g, since: int, out: list[str]) -> int:
    ai = m["ai_player"]
    spec = load_spec(m)
    seen = since
    for _ in range(400):
        st = json.loads(g.state_json())
        phase = st.get("phase")
        if phase == "end":
            if not m.get("end_scored"):
                res = json.loads(g.end_scoring_json())
                m["end_scored"] = True
                m["result"] = {"scores": list(g.scores()), "end_scoring": res.get("end_scoring")}
                save_manifest(name, m)
                out.append(f"SPIELENDE: Punkte {g.scores()} (Claude = Spieler {m['me']})")
            return append_log(name, g, since, m)
        pend = [v for v in st.get("valid_moves", []) if v.get("type") == "start_tile_pending"]
        if pend:
            if pend[0]["player"] == ai:
                json.loads(g.ai_start_tile_json(ai, arena_start_sims(spec, m["sims"])))
                lines, seen = ai_lines(g, seen)
                out.extend(lines)
                continue
            return append_log(name, g, since, m)
        if phase in ("drafting", "tiling") and g.current_player() == ai:
            if m["opponent"] == "heuristic":
                res = json.loads(g.ai_step_json(m["sims"], True))
            else:
                sims = arena_sims(st, spec, m["sims"])
                res = json.loads(g.ai_step_net_json(sims, m["c_puct"], True))
                if phase == "drafting":   # Beleg im Manifest: Entscheide je Knotenart und Sims
                    used = m.setdefault("opponent_decisions", {})
                    key = f"{'r5_' if st.get('round') == 5 else ''}{node_kind(st)}@{(res.get('debug') or {}).get('simulations', sims)}"
                    used[key] = used.get(key, 0) + 1
            if not res.get("applied"):
                out.append(f"KI konnte nicht ziehen: {res.get('reason')}")
                return append_log(name, g, since, m)
            m["trailing_pass"] = None; m["engine_logs_pass"] = True
            save_manifest(name, m)
            lines, seen = ai_lines(g, seen)
            out.extend(lines)
            continue
        return append_log(name, g, since, m)
    raise SystemExit("drive_ai: Schleifendeckel erreicht")


# ---------------------------------------------------------------- Darstellung
def cell_char(sp: dict | None) -> str:
    if sp is None:
        return "."
    t = sp.get("type")
    if sp.get("filled") is not None:
        # 2026-09-10 (PREREG_claude_play_interface.md par.9): ein GEFUELLTES
        # Spezialfeld zeigt `@`, ein leeres `#` -- g01 konnte beide nicht
        # unterscheiden und musste den Fuellstand aus der Punktzahl erschliessen.
        return "@" if sp["filled"] == "special" else COLORS.get(sp["filled"], "?").upper()
    if t == "SPECIAL":
        return "#"
    if t == "WILD":
        return "*"
    return COLORS.get(sp.get("color"), "?").lower()


def grid_lines(grid) -> list[str]:
    rows = []
    for r in range(6):
        cells = []
        for c in range(6):
            slot = grid[r // 2][c // 2] if grid and r // 2 < len(grid) and c // 2 < len(grid[r // 2]) else None
            sp = None
            if slot:
                spaces = slot.get("spaces") or []
                idx = (r % 2) * 2 + (c % 2)
                sp = spaces[idx] if idx < len(spaces) else None
            cells.append(cell_char(sp))
        rows.append(f"    z{r} " + " ".join(cells))
    return rows


def tile_str(t: dict) -> str:
    # `bonus` (immer 3) ist in der Engine nur die Typkennung Spezial/Wild; gezahlt wird die Rasterzeile (1 bis 6).
    sp = t.get("spaces") or []
    return f"#{t['id']}[{''.join(cell_char(s) for s in sp[:2])}/{''.join(cell_char(s) for s in sp[2:4])}]"


def drawn_revealed(st: dict, m: dict) -> bool:
    """Darf das Fenster Nummern und Vorderseiten der gezogenen Stapelplatten zeigen?

    Regel (Nutzer 2026-09-13, PREREG_stack_top_feature.md par.16): beim Weiterziehen sind nur
    die Rueckseiten bekannt, erst wer aufhoert, dreht um. `serialize.rs:423` liefert
    `pending_stack_draw` trotzdem mit voller Vorderseite ("vereinfacht"), und bis 2026-10-08
    druckte `show` sie samt Design-Nummer; die Nummer allein identifiziert die Vorderseite
    ueber den 18er-Katalog (`known_designs`). Das Fenster fuehrt darum selbst Buch
    (Sicht-Audit par.11a.4, Fix par.14): `peek` setzt `drawn_revealed` im Manifest zurueck,
    `stop` setzt es. Das Netz ist nicht betroffen, es bekommt von der Ziehserie nur Anzahl,
    Wild- und Spezialzahl (`features.rs:417-423`, P.3).
    """
    return bool(st.get("pending_stack_draw")) and bool(m.get("drawn_revealed"))


def drawn_back_str(draw: list) -> str:
    """Rueckseiten-Sicht der Ziehserie: Anzahl und Typen, keine Nummern, keine Farbanordnung."""
    types = ["spezial" if t.get("bonus") else "wild" for t in draw]
    return f"{len(draw)} verdeckt ({', '.join(types)})"


# Farb-Zaehlfelder der Engine (`bag_colors`, `tower_colors`): LISTE von 5 Zaehlern in der
# Reihenfolge TileColor::NORMAL (serialize.rs:309, color_counts), kein Dict.
NORMAL_ORDER = ("blau", "gelb", "rot", "schwarz", "türkis")


def counts_str(counts) -> str:
    if isinstance(counts, dict):
        return " ".join(f"{COLORS.get(k, '?')}{v}" for k, v in counts.items()) or "-"
    if isinstance(counts, list):
        return " ".join(f"{COLORS[c]}{n}" for c, n in zip(NORMAL_ORDER, counts)) or "-"
    return "-"


def colors_str(lst) -> str:
    return "".join(COLORS.get(c, "?") for c in lst) or "-"


# ---------------------------------------------------------------- Reihen-Ziele (Handrechnung)
DOME_TILES_PER_ROUND = 2


def slot_space(grid, r: int, c: int):
    """(Space, hat_platte) fuer Rasterzelle (r, c) -- dieselbe Indexrechnung wie `grid_lines`."""
    slot = grid[r // 2][c // 2] if grid and r // 2 < len(grid) and c // 2 < len(grid[r // 2]) else None
    if not slot:
        return None, False
    spaces = slot.get("spaces") or []
    idx = (r % 2) * 2 + (c % 2)
    return (spaces[idx] if idx < len(spaces) else None), True


def row_targets(pl: dict) -> list[str]:
    """Je Musterreihe: welche Zellen der zugehoerigen Kuppelzeile sie noch aufnehmen kann.

    Steht vollstaendig auf dem Brett, ist also keine Zusatzinformation gegenueber der Sicht
    des Netzes -- nur die Handrechnung, die beim Spielen jede Runde anfiel. Sie zeigt genau
    die Falle, die in g02, g04 und g05 je zweistellig gekostet hat: eine Reihe, deren
    Kuppelzeile ihre Farbe nicht mehr aufnehmen kann UND deren drei Slots alle belegt sind,
    wird beim Tiling zwangsgeraeumt (game.rs:869/966). Dieselbe Falle hat das Netz in
    g03/g04/g05 fuenfmal selbst getroffen.
    """
    grid = pl.get("dome_grid") or []
    out: list[str] = []
    for row in pl.get("pattern_lines", []):
        i, cap = row["index"], row["capacity"]
        color, k = row.get("color"), len(row.get("tiles") or [])
        free: list[tuple[int, str]] = []
        cells_without_plate = 0
        for c in range(6):
            sp, has_plate = slot_space(grid, i, c)
            if not has_plate:
                cells_without_plate += 1
                continue
            if sp is None or sp.get("filled") is not None or sp.get("type") == "SPECIAL":
                continue
            free.append((c, "*" if sp.get("type") == "WILD" else sp.get("color")))
        open_slots = cells_without_plate // 2
        if k and color:
            fit = [f"c{c}" for c, col in free if col in ("*", color)]
            head = f"R{i} {COLORS.get(color, '?')}{k}/{cap} -> z{i}: "
            if fit:
                out.append(head + ", ".join(fit))
            elif open_slots:
                out.append(head + f"keine Zelle, aber {open_slots} Slot(s) frei (bleibt liegen)")
            else:
                out.append(head + "KEINE Zelle und Slots voll -> ZWANGSRAEUMUNG beim Tiling")
        else:
            cols = sorted({"jede" if col == "*" else COLORS.get(col, "?") for _, col in free})
            tail = ", ".join(cols) if cols else "nichts"
            out.append(f"R{i} leer ({cap}) -> z{i} frei fuer: {tail}"
                       + (f" (+{open_slots} Slot(s) offen)" if open_slots else ""))
    return out


def duty_line(st: dict, pl: dict) -> str:
    """Pflichten der laufenden Runde: Kuppelplatten (2 in Runde 1-4) und Bonuschips (2).

    `dome_tiles_placed_this_round` ist nicht serialisiert (serialize.rs:759), laesst sich
    aber exakt ausrechnen: Startplatte plus zwei je abgeschlossener Runde.
    """
    rnd = st.get("round") or 1
    grid = pl.get("dome_grid") or []
    placed_total = sum(1 for row in grid for slot in row if slot)
    owed = DOME_TILES_PER_ROUND if rnd <= 4 else 0
    base = 1 + DOME_TILES_PER_ROUND * (rnd - 1) if pl.get("start_placed") else 0
    placed_now = max(0, placed_total - base)
    return (f"    Pflicht diese Runde: Kuppelplatten {min(placed_now, owed)}/{owed}, "
            f"Bonuschips {pl.get('chips_taken', 0)}/2")

# Rotationstabelle wie in der Engine (engine/src/dome.rs:89-97): die gedrehte Platte ist
# `rotated[i] = spaces[perm[i]]` (dome.rs:162-165). Wird fuer die Platzierungs-Vorschau
# gebraucht, die eine Platte legt, OHNE den Zustand anzufassen.
ROTATION_INDICES = {0: (0, 1, 2, 3), 90: (2, 0, 3, 1), 180: (3, 2, 1, 0), 270: (1, 3, 0, 2)}


def special_lines(pl: dict) -> list[str]:
    """Je LEEREM Spezialfeld: was seiner Platte noch fehlt und was es zahlt.

    Ein Spezialfeld schaltet frei, sobald die drei anderen Zellen SEINER Platte belegt sind,
    und zahlt dann Punkte in Hoehe seiner Rasterzeile (1..6, engine_manual Abschnitt 5).
    Liegt die Wertungsplatte "Spezialfelder" aus, kostet jedes leere zusaetzlich -3. Beides
    war in g06/g07 die teuerste Handrechnung der Partie: in g06 haben drei so geplante
    Freischaltungen +4, +2 und +6 gebracht, in g07 blieben zwei Felder leer (-6).
    """
    grid = pl.get("dome_grid") or []
    out: list[str] = []
    for sr in range(3):
        for sc in range(3):
            slot = grid[sr][sc] if sr < len(grid) and sc < len(grid[sr]) else None
            if not slot:
                continue
            spaces = slot.get("spaces") or []
            for i, sp in enumerate(spaces):
                if not sp or sp.get("type") != "SPECIAL":
                    continue
                r, c = 2 * sr + i // 2, 2 * sc + i % 2
                if sp.get("filled") is not None:
                    out.append(f"({r},{c}) BELEGT (+{r + 1})")
                    continue
                missing = []
                for j, other in enumerate(spaces):
                    if j == i or not other or other.get("filled") is not None:
                        continue
                    orr, occ = 2 * sr + j // 2, 2 * sc + j % 2
                    col = "jede" if other.get("type") == "WILD" else COLORS.get(other.get("color"), "?")
                    missing.append(f"({orr},{occ}) {col}")
                out.append(f"({r},{c}) +{r + 1}, es fehlt: " + (", ".join(missing) if missing else "nichts"))
    return out


def _filled_colors_in_row(grid, r: int) -> set:
    """Farben der belegten Zellen einer Rasterzeile. Spezialfliesen zaehlen als KEINE Farbe
    (engine_manual, Wertungsplatte 8)."""
    cols = set()
    for c in range(6):
        sp, has = slot_space(grid, r, c)
        if has and sp and sp.get("filled") is not None and sp["filled"] != "special":
            cols.add(sp["filled"])
    return cols


def _reachable_colors_in_row(grid, r: int) -> set:
    """Farben, die eine Rasterzeile ueber ihre noch FREIEN Zellen aufnehmen koennte."""
    cols = set()
    for c in range(6):
        sp, has = slot_space(grid, r, c)
        if not has or sp is None or sp.get("filled") is not None or sp.get("type") == "SPECIAL":
            continue
        if sp.get("type") == "WILD":
            return set(NORMAL_ORDER)
        cols.add(sp.get("color"))
    return cols


def _criterion_state(pl: dict, key: str) -> str:
    """Stand EINER Wertungsplatte auf EINEM Brett, als kurzer Text."""
    grid = pl.get("dome_grid") or []

    def filled(r, c):
        sp, has = slot_space(grid, r, c)
        return has and sp is not None and sp.get("filled") is not None

    if key == "horizontal":
        done = [r for r in range(6) if all(filled(r, c) for c in range(6))]
        return f"{len(done)} voll" + (f" (z{', z'.join(map(str, done))})" if done else "")
    if key == "vertikal":
        done = [c for c in range(6) if all(filled(r, c) for r in range(6))]
        best = max((sum(filled(r, c) for r in range(6)) for c in range(6)), default=0)
        return f"{len(done)} voll, hoechste Spalte {best}"
    if key == "diagonal":
        main_diag = sum(filled(i, i) for i in range(6))
        anti_diag = sum(filled(i, 5 - i) for i in range(6))
        return f"Haupt {main_diag}/6, Gegen {anti_diag}/6"
    if key == "wild":
        total = empty = 0
        for r in range(6):
            for c in range(6):
                sp, has = slot_space(grid, r, c)
                if has and sp and sp.get("type") == "WILD":
                    total += 1
                    empty += sp.get("filled") is None
        if not total:
            return "kein Wildfeld"
        return f"{total - empty}/{total} belegt -> {2 * total if not empty else 0} Pkt"
    if key == "aussen":
        n = sum(filled(r, c) for r in range(6) for c in range(6) if r in (0, 5) or c in (0, 5))
        return f"{n} Fliesen am Rand"
    if key == "ecken":
        pts, done = 0, []
        for sr, sc in ((0, 0), (0, 2), (2, 0), (2, 2)):
            if all(filled(2 * sr + i // 2, 2 * sc + i % 2) for i in range(4)):
                done.append(f"({sr},{sc})")
                pts += 3 if sr == 0 else 8
        return f"{len(done)} fertig = {pts} Pkt" + (" " + ",".join(done) if done else "")
    if key == "spezial":
        empty = 0
        for r in range(6):
            for c in range(6):
                sp, has = slot_space(grid, r, c)
                if has and sp and sp.get("type") == "SPECIAL" and sp.get("filled") is None:
                    empty += 1
        return f"{empty} leer = {-3 * empty} Pkt"
    if key == "farben":
        done_rows, open_rows = [], []
        for r in range(6):
            have = _filled_colors_in_row(grid, r)
            if len(have) >= 5:
                done_rows.append(f"z{r}")
                continue
            missing = _reachable_colors_in_row(grid, r) - have
            if len(have) + len(missing) >= 5 and have:
                open_rows.append(f"z{r} {len(have)} (+{'/'.join(sorted(COLORS.get(x, '?') for x in missing))})")
        return (f"{len(done_rows)} fertig" + (" " + ",".join(done_rows) if done_rows else "")
                + ("; moeglich: " + ", ".join(open_rows[:3]) if open_rows else ""))
    return "?"


# Zuordnung ueber den NAMEN der Wertungsplatte, nicht ueber ihre Id: der Katalog liefert die
# Namen mit, und ein Id-Wechsel in der Engine wuerde hier sonst still falsch rechnen.
CRITERION_KEYS = (
    ("Horizontale", "horizontal"), ("Vertikale", "vertikal"), ("Diagonale", "diagonal"),
    ("Mehrfarbige", "wild"), ("ere Felder", "aussen"), ("Eckplatten", "ecken"),
    ("Spezialfelder", "spezial"), ("Farbenreiche", "farben"),
)


def criteria_lines(st: dict, m: dict, tiles_catalog: dict) -> list[str]:
    """Stand der AUSLIEGENDEN Wertungsplatten fuer beide Seiten, eine Zeile je Kriterium.

    Reine Brett-Arithmetik (dieselbe Begruendung wie bei den Reihen-Zielen). Anlass ist ein
    4-Punkte-Fehler in g06: R2 wurde mit Gelb vollendet, um ein Wildfeld zu belegen, obwohl
    Gelb in derselben Kuppelzeile schon lag -- also keine fuenfte Farbe war.
    """
    players = st.get("players") or []
    me = m["me"]
    out: list[str] = []
    for tid in st.get("scoring_tile_ids") or []:
        name = tiles_catalog.get(tid, {}).get("name", "")
        key = next((k for needle, k in CRITERION_KEYS if needle in name), None)
        if key is None:
            continue
        mine = _criterion_state(players[me], key) if me < len(players) else "?"
        theirs = _criterion_state(players[1 - me], key) if len(players) > 1 else "?"
        out.append(f"{name}: Claude {mine} | KI {theirs}")
    return out


def forced_clears_after(pl: dict, slot_r: int, slot_c: int, spaces_rot: list) -> list[str]:
    """Welche eigenen Musterreihen nach DIESER Platzierung zwangsgeraeumt wuerden.

    Eine Platte nimmt nie eine Zelle weg -- gefaehrlich ist nur die LETZTE Platte einer
    Kuppelzeile: erst wenn alle drei Slots belegt sind und keine freie Zelle die Farbe der
    Musterreihe aufnimmt, wird geraeumt (game.rs:869/966). Genau das ist in g07 Runde 4
    passiert: Platte #10 mit Rotation 0 statt 180 gelegt, die Schwarz-Zelle landete in z5
    statt z4, und die zwei geparkten Schwarz in R4 verloren ihre letzte Zielzelle.
    """
    grid = pl.get("dome_grid") or []
    hits: list[str] = []
    for row in pl.get("pattern_lines", []):
        i, color = row["index"], row.get("color")
        k = len(row.get("tiles") or [])
        if not k or not color:
            continue
        cells_with_plate = fits = 0
        for c in range(6):
            if i // 2 == slot_r and c // 2 == slot_c:
                idx = (i % 2) * 2 + (c % 2)
                sp, has = (spaces_rot[idx] if idx < len(spaces_rot) else None), True
            else:
                sp, has = slot_space(grid, i, c)
            if not has:
                continue
            cells_with_plate += 1
            if sp is None or sp.get("filled") is not None or sp.get("type") == "SPECIAL":
                continue
            if sp.get("type") == "WILD" or sp.get("color") == color:
                fits += 1
        if cells_with_plate == 6 and fits == 0:
            hits.append(f"R{i} {COLORS.get(color, '?')}{k}/{row['capacity']}")
    return hits


def placement_warnings(st: dict, m: dict) -> list[str]:
    """Vorschau VOR dem Legen: welche Platte auf welchem Slot in welcher Drehung eine
    eigene Musterreihe heimatlos macht. Zeigt nur die gefaehrlichen Kombinationen."""
    players = st.get("players") or []
    if m["me"] >= len(players):
        return []
    pl = players[m["me"]]
    open_tiles = list(st.get("dome_display") or [])
    if drawn_revealed(st, m):   # par.14: vor `stop` sind die gezogenen Platten verdeckt
        open_tiles += list(st.get("pending_stack_draw") or [])
    catalog = {t["id"]: t for t in open_tiles if t}
    # Menge, nicht Liste: `valid_moves` fuehrt denselben (Platte, Slot) mehrfach auf, sonst
    # stuende jede Drehung vierfach in der Warnung.
    cands: dict[tuple, set[int]] = {}
    for v in st.get("valid_moves") or []:
        if v["type"] == "dome_display":
            tid, verb = v.get("tile_id"), "d"
        elif v["type"] == "dome_stack_choose":
            tid, verb = v.get("chosen_id"), "choose"
        else:
            continue
        tile = catalog.get(tid)
        if not tile:
            continue
        spaces = tile.get("spaces") or []
        for deg, perm in ROTATION_INDICES.items():
            rot = [spaces[p] if p < len(spaces) else None for p in perm]
            hits = forced_clears_after(pl, v["slot_row"], v["slot_col"], rot)
            if hits:
                cands.setdefault((verb, tid, v["slot_row"], v["slot_col"], tuple(hits)), set()).add(deg)
    if not cands:
        return []
    out = ["ACHTUNG Plattenwahl -- so gelegt folgt beim Tiling eine ZWANGSRAEUMUNG:"]
    for (verb, tid, sr, sc, hits), degs in sorted(cands.items()):
        out.append(f"  {verb} {tid} {sr} {sc} rot {'|'.join(str(d) for d in sorted(degs))}"
                   f"  -> {', '.join(hits)} ohne Zielzelle")
    return out


def design_str(spaces) -> str:
    """Die Platte als DESIGN, unabhaengig davon, wer welche Zelle gefuellt hat.

    `tile_str` zeigt den Fuellstand (grosse Buchstaben, `@`); fuer die Frage "welches Design
    liegt noch im Stapel" ist aber die Farbanordnung gemeint. Darum hier eine eigene Fassung,
    die `filled` ignoriert.
    """
    out = []
    for sp in (spaces or [])[:4]:
        if not sp:
            out.append(".")
        elif sp.get("type") == "SPECIAL":
            out.append("#")
        elif sp.get("type") == "WILD":
            out.append("*")
        else:
            out.append(COLORS.get(sp.get("color"), "?").lower())
    while len(out) < 4:
        out.append(".")
    return f"[{out[0]}{out[1]}/{out[2]}{out[3]}]"


def known_designs(st: dict, include_drawn: bool = False) -> dict:
    """Farbanordnung je Platten-Id, soweit sie AKTUELL auf dem Tisch zu sehen ist.

    Quellen sind ausschliesslich offene: die Auslage, die gezogenen Platten NUR nach `stop`
    (`include_drawn`, par.14) und jede schon gelegte Platte auf einem der beiden Bretter. Eine
    Platte, die nie offen lag, bleibt ohne Design -- dann steht nur ihre Nummer da.
    """
    out: dict = {}
    open_tiles = list(st.get("dome_display") or [])
    if include_drawn:
        open_tiles += list(st.get("pending_stack_draw") or [])
    for t in open_tiles:
        if t and t.get("id") is not None:
            out[t["id"]] = t.get("spaces")
    for pl in st.get("players") or []:
        for row in pl.get("dome_grid") or []:
            for slot in row or []:
                if slot and slot.get("id") is not None:
                    out.setdefault(slot["id"], slot.get("spaces"))
    return out


def stack_lines(st: dict, m: dict) -> list[str]:
    """Was der Zustand ueber den verdeckten Kuppelstapel hergibt -- dieselben Groessen, die der
    Encoder bekommt (`features.rs:274-286` Maske und Wild-Anteil, `features.rs:744-754` das
    Rueckgabe-Wissen aus `dome_pool_view`).

    Bis 2026-09-13 zeigte `show` vom Stapel nur Hoehe und obersten Typ; die Maske und das
    Rueckgabe-Wissen kamen im Fenster gar nicht vor, obwohl das Netz sie seit v28-b02 bekommt
    (Sicht-Audit par.11b). Nutzer-Entscheid 2026-09-13: "die kannst bei dir einbauen."

    WAECHTER: `dome_pool_view` wird fuer `state.current_player` gerechnet (serialize.rs:99), das
    `own`-Flag und die Reihenfolge `types` gehoeren also dem Spieler AM ZUG. Ist die KI am Zug,
    bleibt der Block weg -- sonst laese ich ihre Blockreihenfolge mit.
    """
    n = st.get("dome_stack_count") or 0
    L: list[str] = []
    mask = st.get("dome_pool_mask") or []
    ids = {i for i, bit in enumerate(mask) if bit}
    if not drawn_revealed(st, m):
        # Vor `stop` gelten verdeckt gezogene Platten als noch im Stapel (Fund g4p1b, 2026-12-24): sonst
        # verriete die schrumpfende Liste ihre Nummer. Die Engine tut dasselbe nur auf der Netz-Seite
        # (`serialize.rs::dome_pool_mask`, Tor `stack_stop_node`), Claudes Seite hat das Tor aus.
        ids |= {t["id"] for t in st.get("pending_stack_draw") or [] if t.get("id") is not None}
    ids = sorted(ids)
    frac = st.get("dome_wild_remaining_frac")
    head = f"Kuppelstapel {n} verdeckt"
    if n and isinstance(frac, (int, float)):
        wild = round(frac * n)
        head += f": {wild} wild / {n - wild} spezial"
    if ids:
        designs = known_designs(st, drawn_revealed(st, m))
        head += " | Designs: " + " ".join(
            f"#{i}{design_str(designs[i]) if designs.get(i) else ''}" for i in ids)
    L.append(head)

    view = st.get("dome_pool_view") or {}
    if view and st.get("current_player") == m["me"] and st.get("phase") not in END_PHASES:
        parts = []
        prefix = view.get("unknown_prefix") or 0
        if prefix:
            parts.append(f"{prefix} unbekannt")
        for b in view.get("blocks") or []:
            if b.get("own") and b.get("types"):
                parts.append("EIGEN " + str(b.get("len")) + ": "
                             + " ".join("S" if t == "special" else "W" for t in b["types"]))
            else:
                parts.append(f"fremd {b.get('len')}: {b.get('wild')}W {b.get('special')}S")
        if parts:
            L.append("  Stapelwissen (von oben nach unten): " + " | ".join(parts))
    return L



def render(st: dict, m: dict, tiles_catalog: dict) -> str:
    me, ai = m["me"], m["ai_player"]
    L = []
    L.append(f"Runde {st.get('round')} | Phase {st.get('phase')} | am Zug: Spieler {st.get('current_player')} ({'CLAUDE' if st.get('current_player') == me else 'KI'})")
    ids = st.get("scoring_tile_ids") or []
    L.append("Wertungsplatten: " + "; ".join(f"{i} {tiles_catalog.get(i, {}).get('name', '?')} ({tiles_catalog.get(i, {}).get('description', '')})" for i in ids))
    L.append(f"Beutel {counts_str(st.get('bag_colors'))} | Turm {counts_str(st.get('tower_colors'))} | Stapel {st.get('dome_stack_count')} (oben: {st.get('dome_stack_top_type')})")
    L.extend(stack_lines(st, m))
    draw = st.get("pending_stack_draw") or []
    if draw and drawn_revealed(st, m):
        drawn_s = f"  | gezogen (umgedreht): {'  '.join(tile_str(t) for t in draw)}"
    elif draw:
        drawn_s = f"  | gezogen: {drawn_back_str(draw)}  -- Vorderseiten erst nach `stop`"
    else:
        drawn_s = ""
    L.append("Auslage Kuppelplatten: " + "  ".join(tile_str(t) for t in st.get("dome_display", [])) + drawn_s)
    for f in st.get("factories", []):
        chip = f.get("bonus_chip")
        chip_s = f" chip:{colors_str(chip['colors'])}" if chip and f.get("chip_revealed") else (" chip:?" if chip else "")
        L.append(f"Fabrik {f['id']}: Sonne {colors_str(f['sun'])} | Mond {' '.join(colors_str(s) for s in f['moon']) or '-'}{chip_s}")
    lf = st.get("large_factory") or {}
    L.append(f"Grosse Fabrik: Sonne {colors_str(lf.get('sun', []))} | Mond {colors_str(lf.get('moon', []))}{' | Startmarker' if lf.get('marker') else ''}")
    for pi, pl in enumerate(st.get("players", [])):
        tag = "CLAUDE" if pi == me else "KI"
        L.append(f"--- Spieler {pi} {tag} ({pl.get('name')}): {pl.get('score')} Punkte{' | Startmarker' if pl.get('marker') else ''}")
        rows = []
        for row in pl.get("pattern_lines", []):
            k = len(row.get("tiles") or [])
            rows.append(f"R{row['index']}:{COLORS.get(row.get('color'), '-') if k else '-'}{k}/{row['capacity']}{'(' + str(row['phantom_count']) + 'ph)' if row.get('phantom_count') else ''}")
        L.append("    Musterreihen " + " ".join(rows) + f" | Strafleiste {colors_str(pl.get('floor', []))} | Chips {' '.join(colors_str(c['colors']) for c in pl.get('bonus_chips', [])) or '-'}")
        L.append("    Raster (gross = belegt, klein = Farbe der freien Zelle, * wild, # Spezial leer, @ Spezial gefuellt, . ohne Platte)")
        L.extend(grid_lines(pl.get("dome_grid") or []))
        if pi == me and st.get("phase") not in END_PHASES:
            L.append(duty_line(st, pl))
            L.append("    Reihen-Ziele (was jede Musterreihe in ihrer Kuppelzeile noch aufnehmen kann):")
            L.extend("      " + s for s in row_targets(pl))
            sp_lines = special_lines(pl)
            if sp_lines:
                L.append("    Spezialfelder (frei, sobald die 3 anderen Zellen IHRER Platte belegt sind):")
                L.extend("      " + s for s in sp_lines)
    if st.get("phase") not in END_PHASES:
        crit = criteria_lines(st, m, tiles_catalog)
        if crit:
            L.append("Wertungsplatten-Stand (reine Brett-Arithmetik):")
            L.extend("  " + s for s in crit)
    return "\n".join(L)


def compact_rows(rows: list[int]) -> str:
    """"0-5|floor" statt sechs Einzelzeilen; -1 ist die Strafleiste."""
    floor = -1 in rows
    nums = sorted({r for r in rows if r >= 0})
    parts: list[str] = []
    i = 0
    while i < len(nums):
        j = i
        while j + 1 < len(nums) and nums[j + 1] == nums[j] + 1:
            j += 1
        parts.append(str(nums[i]) if i == j else f"{nums[i]}-{nums[j]}")
        i = j + 1
    if floor:
        parts.append("floor")
    return "|".join(parts) if parts else "-"


def moon_take_count(st: dict, color: str) -> int:
    """Wie viele Steine Aktion C in DIESEM Zustand fuer `color` einsammelt.

    Am Code geprueft, nicht am Handbuch allein: `execution.rs:262-300`
    (`execute_moon_take`) laeuft ueber alle kleinen Fabriken und danach ueber den Mondpool
    der grossen. Je kleinem Mondstapel faellt GENAU EIN Stein, und nur wenn er OBEN liegt
    (`factory.rs:86-108`: `stack.last() == color`; Index 0 = unten, `factory.rs:60-61`);
    aus dem Pool der grossen Fabrik dagegen ALLE Steine der Farbe (`factory.rs:196-208`).

    Warum das hier gerechnet wird: der Zugeintrag traegt die Stueckzahl NICHT
    (`serialize.rs:546-552` -- Quelle, Farbe, Reihe, Rueckgabe-Reihenfolge, sonst nichts).
    Genau diese fehlende Zahl hat in g08-g10 viermal zum Ueberlauf gefuehrt
    (PREREG_claude_play_interface.md par.13, zusammen -15 Strafpunkte).
    """
    n = 0
    for f in st.get("factories") or []:
        for stack in f.get("moon") or []:
            if stack and stack[-1] == color:
                n += 1
    return n + sum(1 for c in ((st.get("large_factory") or {}).get("moon") or []) if c == color)


def row_free_capacity(st: dict, m: dict) -> dict:
    """Freier Platz je Musterreihe von Claude: Kapazitaet minus liegende Steine."""
    players = st.get("players") or []
    if m["me"] >= len(players):
        return {}
    return {r["index"]: r["capacity"] - len(r.get("tiles") or [])
            for r in (players[m["me"]].get("pattern_lines") or [])}


def legal_moves_text(st: dict, m: dict) -> str:
    vm = st.get("valid_moves") or []
    if not vm:
        # Der erzwungene Pass steht nicht in `valid_moves`, nur in `can_pass`.
        return "Legale Zuege:\n  pass   (kein anderer Zug moeglich)" if st.get("can_pass") else ""
    L = ["Legale Zuege:"]
    stones = [v for v in vm if v["type"] == "stone"]
    # 2026-09-11: Zielreihen je (Quelle, Farbe) ZUSAMMENFASSEN statt eine Zeile je
    # Kombination. In Runde 1 waren das mehrere hundert Zeilen, praktisch alle
    # gleichlautend bis auf die Reihennummer -- der groesste Einzelposten am
    # Token-Verbrauch einer Partie und der Grund, warum `show` oft nur gefiltert
    # gelesen wurde (was seinerseits Ablehnungen verschluckt hat).
    groups: dict[tuple, list[int]] = {}
    for v in stones:
        src = move_source_key(v)
        key = (src, v["color"], tuple(v.get("moon_order") or []))
        groups.setdefault(key, []).append(v["row"])
    free = row_free_capacity(st, m)
    for (src, color, moon), rows in groups.items():
        # Aktion C ist der einzige Zug, dessen Stueckzahl nicht in der Auslage abzulesen ist:
        # sie ergibt sich erst aus bis zu fuenf Stapelspitzen (par.13). Darum steht sie hier,
        # zusammen mit der Warnung, in welcher Reihe sie ueberlaeuft.
        line = f"  s {src} {color}"
        if src == "m":
            n = moon_take_count(st, color)
            line += f" x{n}"
        line += f" {compact_rows(rows)}"
        if moon:
            line += f" mond:{','.join(moon)}"
        if src == "m":
            over = [f"R{r} +{n - free[r]}" for r in sorted(rows)
                    if r >= 0 and r in free and free[r] < n]
            if over:
                line += "   !! UEBERLAUF auf die Strafleiste: " + ", ".join(over)
        L.append(line)
    domes = {}
    for v in vm:
        if v["type"] == "dome_display":
            domes.setdefault(v["tile_id"], set()).add((v["slot_row"], v["slot_col"]))
    for tid, slots in sorted(domes.items()):
        L.append(f"  d {tid} <slot_r> <slot_c> [rot]  Slots: {sorted(slots)}")
    if any(v["type"] == "dome_stack_peek" for v in vm):
        L.append("  peek")
    chooses = {}
    for v in vm:
        if v["type"] == "dome_stack_choose":
            chooses.setdefault(v["chosen_id"], set()).add((v["slot_row"], v["slot_col"]))
    if chooses and not drawn_revealed(st, m):
        # par.14: die chosen_id ist die Design-Nummer und damit die Vorderseite.
        L.append("  stop   (Ziehen beenden, gezogene Platten umdrehen; danach choose)")
    else:
        for tid, slots in sorted(chooses.items()):
            L.append(f"  choose {tid} <slot_r> <slot_c> [rot]  Slots: {sorted(slots)}")
    for v in vm:
        if v["type"] == "bonus_chip":
            L.append(f"  chip {v['factory_id']}")
        if v["type"] == "pass":
            L.append("  pass")
        if v["type"] == "start_tile_pending":
            L.append(f"  start <platte> <slot_r> <slot_c> [rot]   (Spieler {v['player']} legt die Startplatte; Platten der Auslage)")
    L.extend(placement_warnings(st, m))
    return "\n".join(L)


def tiling_text(st: dict, g, m: dict) -> str:
    me = m["me"]
    rows = [r for r in st.get("valid_tiling_rows", []) if r["pi"] == me]
    unpl = [u for u in json.loads(g.unplaceable_json()) if u["player"] == me]
    L = ["Tiling (Claude): volle Reihen " + (", ".join(f"R{r['ri']}" for r in rows) or "keine")
         + (" | unplatzierbar: " + ", ".join(f"R{u['pattern_row']} ({u['color']})" for u in unpl) if unpl else "")]
    L.append("  tile <reihe> <r> <c> | chips <reihe> [i,j,..] | floor <reihe> | done")
    return "\n".join(L)


# ---------------------------------------------------------------- Zug anwenden
def parse_color(tok: str) -> str:
    c = COLOR_IN.get(tok.lower())
    if not c:
        raise SystemExit(f"unbekannte Farbe '{tok}'")
    return c

def move_source_key(v: dict) -> str:
    """Kurzform der Quelle EINES Zuges -- dieselbe Abbildung fuer Anzeige und Eingabe.

    Aktion C (globaler Mondzug) kommt ohne Fabrik-Id (moves.rs:39) und heisst darum "m".
    """
    fid = v.get("factory_id")
    return {"SMALL_FACTORY_SUN": f"{fid}", "SMALL_FACTORY_MOON": ("m" if fid is None else f"m{fid}"),
            "LARGE_FACTORY_SUN": "gf", "LARGE_FACTORY_MOON": "gm"}.get(v["source"], v["source"])


def resolve_moon_order(g, src: str, color: str, row_i: int) -> list:
    """Mond-Reihenfolge nachschlagen, wenn sie beim Zug weggelassen wurde.

    Weglassen ist nur erlaubt, wenn es NICHTS zu entscheiden gibt: hoechstens ein Reststein
    oder lauter gleichfarbige. Sobald echte Wahl besteht, bleibt die Angabe Pflicht. Die
    Reihenfolge legt fest, was der Gegner oben auf dem Mondstapel vorfindet, und genau das
    war in g06 mehrfach der Hebel (Blau ganz unten vergraben, damit das Netz seine Reihe
    nicht schliessen kann); ein stiller Default waere hier ein stiller Punktverlust.

    **Wichtig zur Quelle (geprueft 2026-09-12):** `valid_moves` traegt je (Quelle, Farbe,
    Reihe) nur EINE, kanonische Reihenfolge -- der Zuggenerator zaehlt die Permutationen
    nicht auf. Abweichende Reihenfolgen sind trotzdem legal, weil `apply_stone` nur die
    MENGE der Reststeine prueft. Die Zahl der Eintraege sagt hier also nichts ueber die
    Wahlfreiheit; entscheidend ist die Laenge der Liste.
    """
    st = json.loads(g.state_json())
    orders = {tuple(v.get("moon_order") or []) for v in st.get("valid_moves", [])
              if v.get("type") == "stone" and v.get("color") == color and v.get("row") == row_i
              and move_source_key(v) == src}
    if not orders:
        return []
    canonical = sorted(orders)[0]
    if len(set(canonical)) <= 1:
        return list(canonical)
    raise SystemExit(
        f"'{src} {color} {row_i}' braucht eine Mond-Reihenfolge (unten zuerst): die Reste "
        f"{', '.join(canonical)} lassen sich verschieden stapeln, und nur der oberste Stein "
        f"ist spaeter mit Aktion C erreichbar. Vorschlag des Zuggenerators: mond:"
        + ",".join(canonical))



def apply_move(g, m: dict, text: str) -> str:
    me = m["me"]
    parts = text.split()
    if not parts:
        raise SystemExit("leerer Zug")
    cmd = parts[0].lower()
    if cmd == "s":
        # Die Zugliste nennt bei Aktion C die Stueckzahl als "x4" (par.13). Wer die Zeile
        # samt dieser Anzeige kopiert, soll nicht daran scheitern: "x<Zahl>" ist an keiner
        # Stelle der Notation ein gueltiges Feld (Quelle, Farbe, Reihe, mond:...).
        parts = [tok for tok in parts if not re.fullmatch(r"x\d+", tok)]
        src, color, row = parts[1], parse_color(parts[2]), parts[3]
        moon = []
        for extra in parts[4:]:
            if extra.startswith("mond:"):
                moon = [parse_color(x) for x in extra[5:].split(",") if x]
        row_i = -1 if row.lower() == "floor" else int(row)
        s_ = src.lower()
        if not moon:
            moon = resolve_moon_order(g, s_, color, row_i)
        if s_ == "gf":
            g.apply_stone("LARGE_FACTORY_SUN", color, row_i, None, moon or None)
        elif s_ == "gm" or s_.startswith("m"):
            # K11 (PREREG_entity_search_generations.md par.3): Mondzuege aus EINER Quelle
            # (gm = Mondpool der grossen Fabrik, m1-m4 = ein kleiner Mondstapel) gibt es nicht.
            if s_ != "m":
                raise SystemExit(
                    f"'{src}' ist kein legaler Zug: Aktion C nimmt IMMER alle obersten Steine der Farbe "
                    "ueber alle Mondbereiche zugleich, kleine Fabriken UND Pool der grossen Fabrik "
                    "(docs/engine_manual.md, Phase 1 C). Kurzform: 's m "
                    f"{color} <reihe>'.")
            g.apply_stone("SMALL_FACTORY_MOON", color, row_i, None, moon or None)
        else:
            g.apply_stone("SMALL_FACTORY_SUN", color, row_i, int(s_), moon or None)
        return f"Claude: Stein {color} aus {src} nach {'Strafleiste' if row_i < 0 else 'R' + str(row_i)}"
    if cmd == "d":
        tid, r, c = int(parts[1]), int(parts[2]), int(parts[3]); rot = int(parts[4]) if len(parts) > 4 else 0
        g.apply_dome(tid, r, c, rot)
        return f"Claude: Platte {tid} -> Slot ({r},{c}) rot {rot}"
    if cmd == "peek":
        res = g.apply_dome_stack_peek()   # liefert nur den Typ (py.rs:396)
        m["drawn_revealed"] = False
        return f"Claude: Stapel gezogen -> {res} (Rueckseite; 'stop' dreht um)"
    if cmd == "stop":
        if not json.loads(g.state_json()).get("pending_stack_draw"):
            raise ValueError("'stop' nur mit gezogenen Stapelplatten (erst 'peek')")
        m["drawn_revealed"] = True
        return "Claude: hoert auf zu ziehen -- die gezogenen Platten liegen jetzt offen"
    if cmd == "choose":
        if not drawn_revealed(json.loads(g.state_json()), m):
            raise ValueError("'choose' erst nach 'stop': beim Ziehen sind Nummern und Vorderseiten "
                             "der gezogenen Platten verdeckt (par.14)")
        tid, r, c = int(parts[1]), int(parts[2]), int(parts[3]); rot = 0; back = []
        for extra in parts[4:]:
            if extra.startswith("zurueck:"):
                back = [int(x) for x in extra[8:].split(",") if x]
            else:
                rot = int(extra)
        g.apply_dome_stack_choose(tid, r, c, rot, back or None)
        return f"Claude: gezogene Platte {tid} -> Slot ({r},{c}) rot {rot}"
    if cmd == "chip":
        g.apply_bonus_chip(int(parts[1]))
        return f"Claude: Bonuschip aus Fabrik {parts[1]}"
    if cmd == "start":
        tid, r, c = int(parts[1]), int(parts[2]), int(parts[3]); rot = int(parts[4]) if len(parts) > 4 else 0
        g.apply_start_tile(me, tid, r, c, rot)
        return f"Claude: Startplatte {tid} -> Slot ({r},{c}) rot {rot}"
    if cmd == "pass":
        g.apply_pass()
        return "Claude: passt"
    if cmd == "tile":
        row, r, c = int(parts[1]), int(parts[2]), int(parts[3])
        pts = g.apply_tiling(me, row, r // 2, c // 2, (r % 2) * 2 + (c % 2))
        return f"Claude: Stein aus R{row} auf ({r},{c}), +{pts} Punkte"
    if cmd == "chips":
        if len(parts) > 2:
            g.apply_tiling_chips_with(me, int(parts[1]), [int(x) for x in parts[2].split(",") if x])
        else:
            g.apply_tiling_chips(me, int(parts[1]))
        return f"Claude: R{parts[1]} mit Chips vollendet"
    if cmd == "floor":
        g.move_row_to_floor(me, int(parts[1]))
        return f"Claude: R{parts[1]} unplatzierbar geraeumt"
    if cmd == "done":
        g.end_tiling(me)
        return "Claude: Tiling beendet"
    raise SystemExit(f"unbekannter Zug '{text}' (Notation im Kopf der Datei)")


# ---------------------------------------------------------------- Befehle
def cmd_new(a) -> int:
    name = a.game
    d = game_dir(name)
    if d.exists():
        raise SystemExit(f"{d} existiert schon")
    me = 0 if a.claude_side == 0 else 1
    ai = 1 - me
    names = ["Claude", "KI"] if me == 0 else ["KI", "Claude"]
    opponent = a.opponent
    # 2026-09-10: Spec wie server.py aufloesen -- `models/<name>.spec.json`, sonst das
    # eingefrorene Artefakt. Seit v25-b01 gibt es keine Spec-Datei unter dem
    # Champion-Namen mehr (Einfrieren, PREREG_v27_window.md par.5); ohne den Rueckfall
    # brach `new` mit FileNotFoundError ab (Rauchtest 2026-09-10, 18:20).
    spec = a.spec
    if spec is None:
        if opponent == "heuristic":
            spec = "models/k3v_off.spec.json"
        else:
            direct = REPO / "models" / f"{opponent}.spec.json"
            base = opponent
            for suffix in ("_brierbest", "_best"):
                if base.endswith(suffix):
                    base = base[: -len(suffix)]
            frozen = REPO / "models" / "frozen_champions" / base / "spec.json"
            if direct.exists():
                spec = f"models/{opponent}.spec.json"
            elif frozen.exists():
                spec = f"models/frozen_champions/{base}/spec.json"
            else:
                raise SystemExit(f"Keine Spec fuer {opponent}: weder {direct} noch {frozen}. "
                                 "Ein Champion ist Modell PLUS Spec; --spec angeben.")
    model_path = None if opponent == "heuristic" else str(resolve_model(opponent).relative_to(REPO))
    m = {"game": name, "seed": a.seed, "first_player": a.first_player, "me": me, "ai_player": ai,
         "names": names, "opponent": opponent, "model_path": model_path, "spec": spec,
         "sims": a.sims, "c_puct": 1.5, "prereg": "PREREG_claude_play_interface.md",
         "started": dt.datetime.now().isoformat(timespec="seconds"), "moves_claude": 0, "snapshots": 0}
    mr = engine(m)
    cfg = json.loads(mr.engine_config_json())
    m["engine"] = {"input_size": cfg.get("input_size"), "contract_hash": cfg.get("contract_hash")}
    d.mkdir(parents=True)
    g = mr.PyGame((names[0], names[1]), a.first_player, a.seed)
    attach_opponent(m, g)
    meta = {"timestamp": dt.datetime.now().strftime("%Y%m%d_%H%M%S"), "seed": g.seed(), "players": names,
            "first_player": a.first_player, "ai_enabled": True, "ai_player": ai,
            "ai_model": opponent, "ai_sims": a.sims, "teacher_level": 0, "teacher_sims": None,
            "teacher_coach_sims": None, "claude_play": True}
    # Der Kopf (inkl. der "# {...}"-Metazeile, die `load_log` braucht) gehoert in
    # den MASCHINEN-Strom; `game.log` ist die gefilterte Lesefassung fuer Claude
    # und beginnt darum leer (siehe Modul-Docstring und `append_log`). Die Metadaten
    # stehen fuer den Leser ohnehin in manifest.json.
    with open(d / ".engine.log", "w", encoding="utf-8", newline="\n") as fh:
        fh.write("# MOSAIC GAME LOG\n")
        fh.write(f"# {json.dumps(meta, ensure_ascii=False)}\n")
        fh.write(f"# {'=' * 60}\n")
    (d / "game.log").write_text("", encoding="utf-8", newline="\n")
    m["seed"] = g.seed()
    save_manifest(name, m)
    out: list[str] = []
    drive_ai(name, m, g, 0, out)
    print("\n".join(out))
    return show(name, m, mr, g)


def winner_text(scores, first_next, me: int) -> str:
    """Sieger nach Handbuch Abschnitt 6: mehr Punkte, bei Gleichstand der Startspielerstein aus Runde 5."""
    if scores[0] != scores[1]:
        w, why = (0 if scores[0] > scores[1] else 1), ""
    elif first_next in (0, 1):
        w, why = first_next, " (Gleichstand, Startspielerstein aus Runde 5)"
    else:
        return "Gleichstand, Steininhaber unbekannt"
    return ("Claude" if w == me else "KI") + why


def show(name: str, m: dict, mr, g) -> int:
    st = json.loads(g.state_json())
    catalog = {t["id"]: t for t in json.loads(mr.scoring_tiles_json()).get("tiles", [])}
    print(render(st, m, catalog))
    if st.get("phase") == "drafting" and g.current_player() == m["me"] or any(v.get("type") == "start_tile_pending" for v in st.get("valid_moves", [])):
        print(legal_moves_text(st, m))
    if st.get("phase") == "tiling" and g.current_player() == m["me"]:
        print(tiling_text(st, g, m))
    if st.get("phase") in END_PHASES:
        print(f"SPIELENDE. Punkte {g.scores()} (Claude = Spieler {m['me']}); "
              f"Sieger: {winner_text(g.scores(), st.get('first_player_next_round'), m['me'])}.")
    return 0


def cmd_show(a) -> int:
    m = load_manifest(a.game)
    mr, g = rebuild_game(a.game, m)
    return show(a.game, m, mr, g)


def cmd_move(a) -> int:
    m = load_manifest(a.game)
    mr, g = rebuild_game(a.game, m)
    since = g.log_len()
    try:
        out = [apply_move(g, m, a.move)]
    except (ValueError, RuntimeError, IndexError) as e:
        print(f"ZUG ABGEWIESEN ({a.move!r}): {e}")
        print("Die legalen Zuege stehen unter 'show' -- Kurzform genau so uebernehmen (auch mond:...).")
        return 1
    if a.move.split()[0].lower() != "stop":   # `stop` ist Fenster-Sicht, kein Engine-Zug (par.14)
        m["moves_claude"] = m.get("moves_claude", 0) + 1
    m["trailing_pass"] = None; m["engine_logs_pass"] = True
    save_manifest(a.game, m)
    since = append_log(a.game, g, since, m)
    drive_ai(a.game, m, g, since, out)
    print("\n".join(out))
    print()
    return show(a.game, m, mr, g)


def cmd_step(a) -> int:
    """Nur die KI ziehen lassen, ohne eigenen Zug.

    Notausgang fuer den Fall, dass `drive_ai` mitten im Gegenzug abgebrochen ist
    (g06 2026-09-11: PermissionError auf manifest.json). Der KI-Zug ist dann NICHT
    persistiert -- `append_log` kommt erst nach dem Manifest --, die Partie steht also
    sauber, aber mit der KI am Zug, und `move` kaeme nicht durch.
    """
    m = load_manifest(a.game)
    mr, g = rebuild_game(a.game, m)
    out: list[str] = []
    drive_ai(a.game, m, g, g.log_len(), out)
    if out:
        print(chr(10).join(out))
        print()
    return show(a.game, m, mr, g)


def cmd_note(a) -> int:
    d = game_dir(a.game)
    with open(d / "notes.md", "a", encoding="utf-8", newline="\n") as fh:
        fh.write(f"- {dt.datetime.now().strftime('%H:%M')}: {a.text}\n")
    print("Notiz gespeichert.")
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    n = sub.add_parser("new"); n.add_argument("--game", required=True); n.add_argument("--seed", type=int, required=True)
    n.add_argument("--first-player", type=int, default=0, help="wer beginnt (Spielerindex 0/1)")
    n.add_argument("--claude-side", type=int, default=0, help="Claude ist Spieler 0 oder 1")
    n.add_argument("--opponent", default=None, help="Modellname (Default: models/champion.txt) oder 'heuristic'")
    n.add_argument("--spec", default=None, help="Spec-Datei des Gegners (Default models/<opponent>.spec.json)")
    n.add_argument("--sims", type=int, default=400)
    s = sub.add_parser("show"); s.add_argument("--game", required=True)
    mv = sub.add_parser("move"); mv.add_argument("--game", required=True); mv.add_argument("move")
    nt = sub.add_parser("note"); nt.add_argument("--game", required=True); nt.add_argument("text")
    sp = sub.add_parser("step"); sp.add_argument("--game", required=True)
    a = ap.parse_args()
    if a.cmd == "new":
        if a.opponent is None:
            a.opponent = (REPO / "models" / "champion.txt").read_text(encoding="utf-8").strip()
        return cmd_new(a)
    if a.cmd == "show":
        return cmd_show(a)
    if a.cmd == "move":
        return cmd_move(a)
    if a.cmd == "step":
        return cmd_step(a)
    if a.cmd == "note":
        return cmd_note(a)
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
