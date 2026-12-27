# -*- coding: utf-8 -*-
"""Tutorial-Spiel: eine echte Partie gegen den Einsteiger, in der ein Neuling die Regeln beim Spielen lernt.

Nutzer-Auftrag 2026-12-27: Runde 1 und 2 geben jeden Schritt vor, Runde 3 und 4 zeigen die drei besten Zuege zur Wahl,
Runde 5 ist freies Spiel. Das Fliesenlegen ist ebenso abgestuft: vorgegeben, dann empfohlen, dann frei.

Dieses Modul liefert zu einer Stellung den empfohlenen SCHRITT und die TEXTE dazu (Warum, Regel). Welches Element der
Mensch dafuer anklickt, entscheidet `static/js/guided_game.js`. Alle Texte entstehen aus der Stellung und aus dem
Vorher-Nachher auf einer Kopie; die laufende Partie wird hier nie veraendert.

Empfohlen wird wie bei den Tipps vom Meister mit doppelter Suche (`teacher_player`). Die Partie zaehlt nie fuers Profil.
Nicht zu verwechseln mit `tutorial_video.py`, dem Erklaervideo.
"""
from __future__ import annotations

import json
import threading
from pathlib import Path

from flask import jsonify

import difficulty_levels as levels
import teacher_player as teacher
from level_player import C_PUCT, LevelPlayer, temp_spec_file

HUMAN = 0
OPPONENT = levels.LEVELS[0]
# Feste Startaufstellung: in Runde 1 und 2 kommen damit moeglichst viele Regeln vor.
SEED = 13
STEP_ROUNDS = (1, 2)     # jeder Schritt vorgegeben
CHOICE_ROUNDS = (3, 4)   # drei Zuege zur Wahl, Fliesenlegen mit Vorschlag

# Wertungsplatten der Partie, leicht zu verstehen und fuer Neulinge erreichbar.
SCORING = {
    0: "Jede volle waagerechte Reihe deiner Kuppel bringt 3 Punkte.",
    4: "Jede Fliese am äußeren Rand deiner Kuppel bringt 1 Punkt.",
    5: "Jede ganz gefüllte Eckplatte bringt Punkte: oben 3, unten 8.",
}

LESSONS = {
    "start": ("Die Kuppel", "Deine Kuppel hat Platz für neun Platten, jede mit vier Feldern. Auf diese Felder legst du "
              "später Fliesen. Die erste Platte ist kostenlos."),
    "sun": ("Fliesen nehmen", "Du nimmst immer alle Fliesen einer Farbe aus einer Fabrik und legst sie in eine einzige "
            "Musterreihe. In jeder Reihe liegt nur eine Farbe."),
    "moon_order": ("Der Mondstapel", "Was du in einer kleinen Fabrik liegen lässt, wird dort zum Mondstapel. Du bestimmst "
                   "die Reihenfolge. Nehmen kann man später nur die oberste Fliese."),
    "moon": ("Fliesen vom Mond", "Vom Mond nimmst du alle obersten Fliesen einer Farbe auf einmal, aus allen Fabriken "
             "zusammen."),
    "marker": ("Der Startspielerstein ❖", "Wer zuerst Fliesen aus dem Mondbereich der großen Fabrik nimmt, bekommt den "
               "Stein. Er beginnt die nächste Runde, zahlt dafür aber 2 Punkte."),
    "floor": ("Zerbrochene Fliesen", "Fliesen, die nicht in die Reihe passen, zerbrechen. Die erste kostet 1 Punkt, dann "
              "2, 3 und 4. Unter 0 Punkte fällst du nie."),
    "dome": ("Neue Kuppelplatten", "In den Runden 1 bis 4 legt jeder genau zwei Platten. Nur eine Platte schafft Felder, "
             "auf die deine Fliesen passen."),
    "stack": ("Vom Stapel ziehen", "Statt einer offenen Platte darfst du verdeckt ziehen. Jede gezogene Platte kostet "
              "1 Punkt. Eine behältst du, die anderen kommen unter den Stapel."),
    "chip": ("Bonusplättchen", "Jeder nimmt pro Runde zwei Bonusplättchen. Ein Plättchen wird frei, sobald seine Fabrik "
             "leer geräumt ist. Mit Plättchen füllst du später Lücken in deinen Reihen."),
    "place": ("Fliesen legen", "Jede volle Reihe schickt eine Fliese in die Kuppel, von oben nach unten. Reihe 1 und 2 "
              "gehören zur oberen Kuppelreihe, 3 und 4 zur mittleren, 5 und 6 zur unteren."),
    "line": ("Punkte für Linien", "Liegt die Fliese neben anderen, zählt die ganze Linie: ein Punkt je Fliese, "
             "waagerecht und senkrecht. Die Farbe ist dabei egal."),
    "special": ("Das Sternfeld", "Sind die drei anderen Felder einer Platte voll, füllt sich das Sternfeld von selbst. "
                "Es bringt so viele Punkte, wie seine Zeile von oben zählt: 1 bis 6."),
    "chips": ("Lücken füllen", "Eine fehlende Fliese kostet 2 Plättchen in der Farbe der Reihe oder 3 beliebige. Du musst "
              "die Reihe damit ganz füllen."),
    "carry": ("Volle Reihe ohne Feld", "Gibt es noch kein passendes Feld, bleibt die Reihe liegen und wartet auf eine "
              "neue Platte. Ist die Kuppelreihe schon mit Platten voll, wird die Reihe geräumt und ihre Fliesen "
              "zerbrechen."),
    "end": ("Die Runde endet", "Jetzt werden zerbrochene Fliesen und der Startspielerstein abgezogen. Unfertige Reihen "
            "bleiben für die nächste Runde liegen."),
}

DOME_ROWS = ("obere", "mittlere", "untere")
DOME_ROTATION = {0: (0, 1, 2, 3), 90: (2, 0, 3, 1), 180: (3, 2, 1, 0), 270: (1, 3, 0, 2)}
FLOOR_COST = (1, 2, 3, 4)
MARKER_COST = 2


# ── Start der Partie ────────────────────────────────────────────────────────
def is_requested(data: dict) -> bool:
    return data.get("guided") is True


def prepare_request(data: dict) -> dict:
    """Rumpf von /api/new_game: das Tutorial-Spiel legt alles fest ausser dem Namen. Ohne `guided` unveraendert."""
    if not is_requested(data):
        return data
    names = data.get("names")
    name = names[0] if isinstance(names, list) and names else "Du"
    return {"names": [name, OPPONENT.opponent], "seed": SEED, "first_player": HUMAN, "ai_enabled": True,
            "ai_side": 1 - HUMAN, "level": OPPONENT.id, "teacher_level": 1, "guided": True}


# ── Hilfen zum Lesen der Stellung ───────────────────────────────────────────
def _plural(n: int, one: str, many: str) -> str:
    return f"{n} {one if n == 1 else many}"


def _tiles(n: int) -> str:
    return _plural(n, "Fliese", "Fliesen")


def _points(n: int) -> str:
    return _plural(n, "Punkt", "Punkte")


def _row_cells(slot: dict | None, row: int) -> list[dict]:
    """Die zwei Felder einer Kuppelplatte, die zur Musterreihe `row` gehoeren."""
    return [] if slot is None else slot["spaces"][2 * (row % 2):2 * (row % 2) + 2]


def _accepts(cell: dict, color: str) -> bool:
    return not cell["filled"] and not cell["locked"] and (cell["type"] == "WILD" or cell["color"] == color)


def _has_open_cell(player: dict, row: int, color: str) -> bool:
    return any(_accepts(c, color) for slot in player["dome_grid"][row // 2] for c in _row_cells(slot, row))


def _dome_row_complete(player: dict, row: int) -> bool:
    return all(slot is not None for slot in player["dome_grid"][row // 2])


def _taken_count(state: dict, move: dict) -> int:
    color, source = move["color"], move["source"]
    if source == "SMALL_FACTORY_SUN":
        factory = next(f for f in state["factories"] if f["id"] == move["factory_id"])
        return factory["sun"].count(color)
    if source == "LARGE_FACTORY_SUN":
        return state["large_factory"]["sun"].count(color)
    tops = sum(1 for f in state["factories"] for stack in f["moon"] if stack and stack[-1] == color)
    return tops + state["large_factory"]["moon"].count(color)


def _takes_marker(state: dict, move: dict) -> bool:
    large = state["large_factory"]
    return move["source"] == "SMALL_FACTORY_MOON" and bool(large["marker"]) and move["color"] in large["moon"]


# ── Warum: ein bis drei Saetze je Zug ───────────────────────────────────────
def _why_stone(state: dict, move: dict) -> tuple[list[str], list[str]]:
    player, row, n = state["players"][HUMAN], move["row"], _taken_count(state, move)
    why, lessons = [], ["sun" if move["source"].endswith("_SUN") else "moon"]
    broken = n
    if row >= 0:
        line = player["pattern_lines"][row]
        free = line["capacity"] - len(line["tiles"])
        broken = max(0, n - free)
        has_cell = _has_open_cell(player, row, move["color"])
        if n < free:
            rest = free - n
            why.append(f"Danach {'fehlt' if rest == 1 else 'fehlen'} in Reihe {row + 1} noch {_tiles(rest)}.")
            if has_cell:
                why.append("Ein passendes Feld dafür liegt schon in deiner Kuppel.")
        elif has_cell:
            why.append(f"Damit ist Reihe {row + 1} voll. Am Ende der Runde geht eine Fliese davon in deine Kuppel.")
        else:
            why.append(f"Damit ist Reihe {row + 1} voll.")
        if not has_cell and not _dome_row_complete(player, row):
            why.append("Ein passendes Feld in der Kuppel fehlt noch, das kommt mit einer neuen Platte.")
    if broken:
        first = len(player["floor"])
        cost = sum(FLOOR_COST[first:first + broken])
        text = (f"{_tiles(broken)} {'passt' if broken == 1 else 'passen'} nicht mehr hinein und "
                f"{'zerbricht' if broken == 1 else 'zerbrechen'}." if row >= 0
                else f"{_tiles(broken)} {'zerbricht' if broken == 1 else 'zerbrechen'} dabei.")
        why.append(text + (f" Das kostet am Rundenende {_points(cost)}." if cost else ""))
        lessons.append("floor")
    if _takes_marker(state, move):
        why.append("Du bekommst dabei den Startspielerstein: 2 Punkte Abzug, dafür beginnst du die nächste Runde.")
        lessons.append("marker")
    if len(set(move.get("moon_order") or [])) > 1:
        lessons.append("moon_order")
    return why, lessons


def _plate(state: dict, move: dict) -> dict | None:
    wanted = move.get("chosen_id", move.get("tile_id"))
    plates = state["dome_display"] + [t for t in state["pending_stack_draw"] if "spaces" in t]
    return next((t for t in plates if t["id"] == wanted), None)


def _why_plate(state: dict, move: dict) -> list[str]:
    """Wohin die Platte kommt und welche angefangene Reihe dadurch ihr erstes passendes Feld bekommt."""
    player, slot_row = state["players"][HUMAN], move["slot_row"]
    rows = (2 * slot_row, 2 * slot_row + 1)
    why = [f"Die Platte kommt in die {DOME_ROWS[slot_row]} Kuppelreihe. Dort landen die Fliesen aus Reihe "
           f"{rows[0] + 1} und {rows[1] + 1}."]
    plate, rotation = _plate(state, move), move.get("rotation")
    if plate is None or rotation is None:
        return why
    turned = {"spaces": [plate["spaces"][i] for i in DOME_ROTATION[rotation]]}
    for row in rows:
        line = player["pattern_lines"][row]
        color = line["color"] if line["tiles"] else None
        if color and not _has_open_cell(player, row, color) and any(_accepts(c, color) for c in _row_cells(turned, row)):
            why.append(f"So gedreht bekommt Reihe {row + 1} das passende Feld, das ihr noch fehlt.")
    if any(c["type"] == "SPECIAL" for c in plate["spaces"]):
        why.append("Auf der Platte ist ein Sternfeld ⭐. Es bringt Extrapunkte, sobald der Rest der Platte voll ist.")
    return why


def explain_draft(state: dict, move: dict) -> tuple[list[str], list[str]]:
    """(Warum-Saetze, Regel-Schluessel) zu einem Zug der ersten Phase."""
    kind = move["type"]
    if kind == "stone":
        return _why_stone(state, move)
    if kind == "start_tile":
        return _why_plate(state, move), ["start"]
    if kind == "dome_display":
        return _why_plate(state, move), ["dome"]
    if kind == "dome_stack":
        return _why_plate(state, move), []
    if kind == "dome_stack_peek":
        cost = "Das kostet 1 Punkt." if state["players"][HUMAN]["score"] > 0 else "Bei 0 Punkten kostet dich das nichts."
        lead = "Wir ziehen noch eine." if state["pending_stack_draw"] else "Wir suchen etwas Besseres als die offenen Platten."
        return [f"{lead} {cost}"], ["stack"]
    if kind == "dome_stack_stop":
        return ["Das reicht. Jetzt drehst du die gezogenen Platten um und suchst dir eine aus."], []
    if kind == "bonus_chip":
        chip = next(f["bonus_chip"] for f in state["factories"] if f["id"] == move["factory_id"])
        colors = " und ".join(dict.fromkeys(chip["colors"])) if chip and chip.get("colors") else None
        return ([f"Das Plättchen zeigt {colors}."] if colors else []) + [
            "Du hebst es auf, bis dir in einer Reihe Fliesen fehlen."], ["chip"]
    return ["Du hast gerade keinen möglichen Zug, darum geht es von selbst weiter."], []


def _why_place(before: dict, after: dict, action: dict) -> tuple[list[str], list[str]]:
    old, new = before["players"][HUMAN], after["players"][HUMAN]
    star = 0
    for sr, slots in enumerate(new["dome_grid"]):
        for sc, slot in enumerate(slots):
            for si, cell in enumerate(slot["spaces"] if slot else []):
                if cell["type"] == "SPECIAL" and cell["filled"] and not old["dome_grid"][sr][sc]["spaces"][si]["filled"]:
                    star += 2 * sr + si // 2 + 1
    line = new["score"] - old["score"] - star
    lessons = ["place"]
    if line <= 1:
        why = ["Die Fliese liegt noch allein, das bringt 1 Punkt."]
    else:
        why = [f"Die Fliese liegt in einer Linie mit anderen, das bringt {_points(line)}."]
        lessons.append("line")
    if star:
        why.append(f"Dadurch füllt sich das Sternfeld der Platte von selbst: noch einmal {_points(star)}.")
        lessons.append("special")
    return why, lessons


def _why_end(state: dict) -> tuple[list[str], list[str]]:
    player, why, lessons = state["players"][HUMAN], [], []
    waiting = [i for i, r in enumerate(player["pattern_lines"]) if r["tiles"] and len(r["tiles"]) == r["capacity"]
               and not _has_open_cell(player, i, r["color"])]
    for row in waiting:
        fate = ("Ihre Kuppelreihe ist mit Platten voll, darum wird sie geräumt." if _dome_row_complete(player, row)
                else "Sie bleibt liegen, bis eine passende Platte kommt.")
        why.append(f"Für Reihe {row + 1} gibt es kein passendes Feld. {fate}")
    if waiting:
        lessons.append("carry")
    if any(c["pi"] == HUMAN for c in state.get("chippable_tiling_rows") or []):
        why.append("Mit Bonusplättchen ginge noch etwas. Wir heben sie lieber auf, sie verfallen nicht.")
    cost = sum(FLOOR_COST[:len(player["floor"])]) + (MARKER_COST if player["marker"] else 0)
    why.append(f"Abgezogen {'wird dir' if cost == 1 else 'werden dir'} {_points(cost)}." if cost
               else "Du hast nichts zerbrochen, dir wird nichts abgezogen.")
    return why, lessons + ["end"]


def chip_groups(player: dict, row: int, indices: list[int]) -> list[list[int]]:
    """Teilt die gewaehlten Plaettchen (Handpositionen) in Gruppen, wie das Fenster sie verlangt: je fehlende Fliese zwei
    in der Farbe der Reihe oder drei beliebige. Rueckgabe: Plaettchen-IDs."""
    line = player["pattern_lines"][row]
    missing = line["capacity"] - len(line["tiles"])
    chips = [player["bonus_chips"][i] for i in indices]
    triples = len(chips) - 2 * missing
    pairs = missing - triples
    matching = [c for c in chips if line["color"] in c["colors"]]
    if triples < 0 or pairs < 0 or len(matching) < 2 * pairs:
        raise ValueError(f"Plaettchen {indices} fuellen Reihe {row + 1} nicht.")
    # Einfarbige zuerst in die Paare: zweifarbige sind im Dreier genauso gut.
    paired = sorted(matching, key=lambda c: len(set(c["colors"])))[:2 * pairs]
    rest = [c for c in chips if c not in paired]
    groups = [paired[i:i + 2] for i in range(0, len(paired), 2)] + [rest[i:i + 3] for i in range(0, len(rest), 3)]
    return [[c["id"] for c in g] for g in groups]


# ── Schritt zur Stellung ────────────────────────────────────────────────────
class Guide:
    """Fuehrung durch EINE Partie. Merkt sich den letzten Schritt, damit ein Neuladen denselben Rat gibt."""

    def __init__(self, engine_module, game, models_dir: Path, champion: str, champion_path: Path | None):
        self._mr, self.game = engine_module, game
        self._spec = levels.level_spec(teacher.MASTER, models_dir, champion)
        net = levels.level_net_path(teacher.MASTER, models_dir, champion_path)
        with temp_spec_file(self._spec) as path:
            self._player = LevelPlayer(engine_module, net, path, teacher.MASTER.sims, game.seed())
            self._worker = engine_module.FrozenWorkerEngine(str(net), path)
        self._lock = threading.Lock()
        self._cache: tuple[str, dict] | None = None

    def _copy(self, text: str):
        return self._mr.PyGame.from_state_json_exact(text, self.game.seed())

    def step(self) -> dict:
        """{"move": Schritt, "why": [...], "lessons": [...]} fuer den Menschen in der aktuellen Stellung."""
        with self._lock:
            text = self.game.state_json_exact()
            if self._cache is None or self._cache[0] != text:
                self._cache = (text, self._compute(text))
            return self._cache[1]

    def _compute(self, text: str) -> dict:
        state = json.loads(text)
        if state["phase"] == "tiling":
            move, (why, lessons) = self._tiling(text, state)
        elif not self.game.both_start_placed():
            p = json.loads(self._worker.start_placement(text, HUMAN, self.game.seed(), teacher.MASTER.sims))
            move = {"type": "start_tile", "tile_id": p["tile_id"], "slot_row": p["row"], "slot_col": p["col"],
                    "rotation": p["rot"]}
            why, lessons = explain_draft(state, move)
        else:
            self._player.sims = teacher.teacher_sims(state, self._spec)
            move = self._player.step(self._copy(text))
            why, lessons = explain_draft(state, move)
        return {"move": move, "why": why, "lessons": lesson_list(lessons)}

    def _tiling(self, text: str, state: dict) -> tuple[dict, tuple[list[str], list[str]]]:
        action = json.loads(self._worker.tiling(json.dumps({**state, "current_player": HUMAN})))
        if action["type"] == "place":
            copy = self._copy(text)
            copy.apply_tiling(HUMAN, action["pattern_row"], action["slot_row"], action["slot_col"], action["space_index"])
            return action, _why_place(state, json.loads(copy.state_json()), action)
        if action["type"] == "chips":
            player, row = state["players"][HUMAN], action["row"]
            line = player["pattern_lines"][row]
            missing = line["capacity"] - len(line["tiles"])
            move = {"type": "chips", "row": row, "groups": chip_groups(player, row, action["chips"])}
            return move, ([f"In Reihe {row + 1} {'fehlt' if missing == 1 else 'fehlen'} nur noch {_tiles(missing)}. "
                           f"{len(action['chips'])} Bonusplättchen füllen die Lücke, dann kannst du sie in die Kuppel "
                           "legen."], ["chips"])
        return {"type": "end"}, _why_end(state)


def lesson_list(keys: list[str]) -> list[dict]:
    return [{"key": k, "title": LESSONS[k][0], "text": LESSONS[k][1]} for k in keys]


def distinct_moves(ranked: list[dict], count: int = 3) -> list[dict]:
    """Die besten Zuege, die sich fuer den Spieler unterscheiden.

    Die Rangliste fuehrt denselben Fliesenzug einmal je Reihenfolge des Mondstapels; mit gleicher Beschreibung zaehlt
    nur der beste. Zuege, die die Suche nie angesehen hat (ohne `mcts_q`), sind keine Empfehlung."""
    best: dict[str, dict] = {}
    for move in ranked:
        if move.get("mcts_q") is not None or not best:
            best.setdefault(move.get("description", ""), move)
    return list(best.values())[:count]


def explain_candidate(state: dict, candidate: dict) -> dict | None:
    """Ein Tipp aus /api/ai/hint als Zug in der Schreibweise dieses Moduls, mit Anzahl und kurzem Warum."""
    kind, a = candidate["type"], candidate["action"] or {}
    if kind == "stone" and "row" in a:
        source = {"GF": "LARGE_FACTORY_SUN", "Mondpool": "SMALL_FACTORY_MOON"}.get(a["source"], "SMALL_FACTORY_SUN")
        move = {"type": "stone", "source": source, "factory_id": a["factory_id"], "color": a["color"], "row": a["row"],
                "moon_order": a.get("moon_order") or []}
        move["count"] = _taken_count(state, move)
    elif kind == "choose_dome_slot" and "tile_id" in a:
        move = {"type": "dome_display", **a}
    elif kind == "bonus_chip" and "factory_id" in a:
        move = {"type": "bonus_chip", **a}
    elif kind == "dome_stack_peek":
        move = {"type": "dome_stack_peek"}
    else:
        return None
    return {"move": move, "why": explain_draft(state, move)[0]}


# ── Anbindung an den Server ─────────────────────────────────────────────────
class GuidedGame:
    """Haelt die Fuehrung der laufenden Partie. `guide` ist None, solange kein Tutorial-Spiel laeuft."""

    def __init__(self):
        self.guide: Guide | None = None

    def switch(self, guide: Guide | None) -> None:
        self.guide = guide

    def status(self, game, log_name: str | None) -> dict:
        active = self.guide is not None and self.guide.game is game
        return {"ok": True, "active": active, "log_file": log_name if active else None,
                "scoring": SCORING if active else None}

    def next_step(self, game, tiling_done: bool, hint) -> dict:
        """`hint` ruft /api/ai/hint und gibt dessen Antwort als dict."""
        if self.guide is None or self.guide.game is not game:
            return {"ok": False, "error": "Es läuft kein Tutorial-Spiel."}
        state = json.loads(game.state_json())
        phase, round_no = state["phase"], state["round"]
        starting = phase == "drafting" and not game.both_start_placed()
        pending = (state["valid_moves"] or [{}])[0].get("player") if starting else state["current_player"]
        if phase not in ("drafting", "tiling") or (tiling_done if phase == "tiling" else pending != HUMAN):
            return {"ok": True, "mode": "wait"}
        if round_no not in STEP_ROUNDS + CHOICE_ROUNDS:
            return {"ok": True, "mode": "free"}
        if round_no in STEP_ROUNDS:
            return {"ok": True, "mode": "step", **self.guide.step()}
        # Mitten im Stapelzug und beim Fliesenlegen gibt es einen Vorschlag statt dreier Zuege.
        if phase == "tiling" or state["pending_stack_draw"] or state["can_pass"]:
            return {"ok": True, "mode": "suggest", **self.guide.step()}
        answer = hint()
        if not answer.get("ok"):
            return answer
        options = []
        for candidate in answer["candidates"]:
            explained = explain_candidate(state, candidate)
            if explained:
                options.append({"rank": candidate["rank"], **explained})
        return {"ok": True, "mode": "choice", "options": options, "candidates": answer["candidates"]}


def register(app, session: GuidedGame, current_game, log_name, tiling_done, hint) -> None:
    """Zwei lesende Wege. Die Funktionen kommen vom Server, weil Partie und Log dort leben."""
    @app.route("/api/guided/status", methods=["GET"])
    def guided_status():
        return jsonify(session.status(current_game(), log_name()))

    @app.route("/api/guided/step", methods=["GET"])
    def guided_step():
        game = current_game()
        if game is None:
            return jsonify({"ok": False, "error": "Kein aktives Spiel"})
        try:
            return jsonify(session.next_step(game, tiling_done(), hint))
        except Exception as e:  # der Rat ist Beiwerk: die Partie laeuft ohne ihn weiter
            print(f"WARNUNG Tutorial-Spiel: kein Rat ({type(e).__name__}: {e})")
            return jsonify({"ok": False, "error": "Der Lehrer hat gerade keinen Rat."})
