# -*- coding: utf-8 -*-
"""Schwierigkeitsstufen der GUI: EINE Tabelle fuer Server und Regler, dazu der Gegner je Stufe.

Zuschnitt und Messungen: `evaluations/PREREG_difficulty_levels.md` par.18 bis par.22. Eine Stufe hinzufuegen,
streichen oder umbenennen heisst: `LEVELS` aendern. Der Regler im Dialog zeichnet sich aus `/api/levels`.

Jede Stufe spielt ihr EIGENES Netz mit ihrer EIGENEN Spec. Der Server setzt beim Start die Spec des Champions in die
Umgebung, und die Engine nimmt fuer jedes Feld, das eine Spec nicht nennt, den Wert aus der Umgebung. Tessas Spec nennt
`floor_shaping_w` nicht (Engine-Default 0,3, der Champion setzt 0): ohne `isolate_from_environment` spielte sie still
mit dem Wert des Champions.
"""
from __future__ import annotations

import json
from dataclasses import dataclass
from pathlib import Path

import champion_gui_spec as cgs
import play_engine
from anchor_player import ANCHOR, AnchorPlayer
from level_player import LevelPlayer, temp_spec_file
from search_player import SearchPlayer
from spec_env import SPEC_TO_ENV

CHAMPION = "champion"  # Platzhalter: der Name kommt aus models/champion.txt
TESSA = "v35-b16"
# Netz, an dem die Zahlen der Champion-Stufen haengen. Ein neuer Champion hat keine Leiter-Kanten fuer diese Stufen:
# dann gelten die Zahlen unten nur noch als Schaetzwert, und die Partien bleiben ungewertet.
MEASURED_CHAMPION = "g4-b20s2_leafeu"
FULL_SIMS = 400


@dataclass(frozen=True)
class DifficultyLevel:
    id: int
    name: str             # Anzeige im Dialog
    text: str             # ein Satz, was der Gegner tut
    opponent: str         # Anzeigename des Gegners am Brett
    model: str | None     # Netz (None = eingefrorener Anker, anchor_player.py)
    sims: int             # Suchmenge in der Zaehlung der Leiter ("@400"), 0 = ohne Suche
    elo: int              # Staerke auf der Leiter (par.18, par.23)
    ladder: tuple[str, int] | None  # Knoten der Leiter mit DIREKTER Kante, sonst None (Partie ungewertet)


LEVELS = (
    DifficultyLevel(1, "Einsteiger", "Spielt nach einfachen Regeln und denkt nur kurz nach.",
                    "Computer", None, 150, 1000, (f"Heuristik_{ANCHOR}", 150)),
    DifficultyLevel(2, "Leicht", "Tessa spielt aus dem Bauch, ohne vorauszudenken.",
                    "Tessa", TESSA, 0, 1141, ("v35-b16-nosearch", 0)),
    DifficultyLevel(3, "Mittel", "Sumsi spielt aus dem Bauch, ohne vorauszudenken.",
                    "Sumsi", CHAMPION, 0, 1467, ("g4-b20s2-nosearch", 0)),
    DifficultyLevel(4, "Schwer", "Tessa denkt bei jedem Zug gründlich voraus.",
                    "Tessa", TESSA, FULL_SIMS, 1672, ("v35-b16", 400)),
    # Alle Suchbudgets durch 16, ohne ST: so ist die Kante gemessen (par.23).
    DifficultyLevel(5, "Experte", "Sumsi denkt ein wenig voraus.",
                    "Sumsi", CHAMPION, 25, 1927, ("g4-b20s2-env00", 25)),
    # Gemessen ohne ST, gespielt mit ST: der Unterschied geht im Intervall der Messung unter (par.27).
    DifficultyLevel(6, "Meister", "Sumsi denkt gründlich voraus. Der stärkste Gegner.",
                    "Sumsi", CHAMPION, FULL_SIMS, 2211, ("g4-b20s2-env00", 400)),
)
DEFAULT_LEVEL = 3

# Engine-Defaults der Felder, die eine Champion-Spec in die Umgebung setzt und eine andere Spec nicht nennt
# (`net_mcts/leaf_value.rs` FLOOR_SHAPING_WEIGHT, `net_mcts/knobs.rs` SINGLE_PASS_OTHER_VAL_DEFAULT).
ENGINE_DEFAULTS = {"floor_shaping_w": 0.3, "single_pass_other_val": 0}
# Felder der GUI-Spec des Champions, die nur die volle Stufe bekommt: die Stufen ohne und mit wenig Suche sind ohne sie gemessen.
FULL_LEVEL_FIELDS = ("tiling_leaf_enumeration", "tiling_leaf_round5", "round5_exact_leaf", "round5_tiling_enumeration")


def get_level(level_id) -> DifficultyLevel:
    if isinstance(level_id, bool) or not isinstance(level_id, int):
        raise ValueError("level muss eine ganze Zahl sein.")
    for level in LEVELS:
        if level.id == level_id:
            return level
    raise ValueError(f"Stufe {level_id} gibt es nicht (1 bis {len(LEVELS)}).")


def model_name(level: DifficultyLevel, champion: str) -> str | None:
    return champion if level.model == CHAMPION else level.model


def level_net_path(level: DifficultyLevel, models_dir: Path, champion_path: Path | None) -> Path | None:
    """Netz der Stufe. Tessa IMMER aus dem eingefrorenen Paket: `models/alphazero_v35-b16.onnx` traegt denselben Namen,
    ist aber ein anderer Trainingsstand als das gemessene Netz (`..._brierbest`, siehe manifest.json des Pakets)."""
    if level.model is None:
        return None
    path = champion_path if level.model == CHAMPION else models_dir / "frozen_champions" / level.model / "model.onnx"
    if path is None or not path.exists():
        raise ValueError(f"Das Netz der Stufe {level.name} fehlt.")
    return path


def levels_payload() -> dict:
    """Was der Dialog zeichnet. `wins_of_ten`: erwartete Siege aus 10 Partien gegen die Stufe darunter, aus dem Elo-Abstand."""
    rows, below = [], None
    for lv in LEVELS:
        wins = None if below is None else round(10 / (1 + 10 ** ((below.elo - lv.elo) / 400)))
        rows.append({"id": lv.id, "name": lv.name, "text": lv.text, "opponent": lv.opponent,
                     "elo": lv.elo, "wins_of_ten": wins})
        below = lv
    return {"levels": rows, "default": DEFAULT_LEVEL}


def isolate_from_environment(spec: dict, champion_spec: dict) -> dict:
    """Nennt jedes Feld ausdruecklich, das die Champion-Spec in die Umgebung setzt."""
    out = dict(spec)
    for field in champion_spec:
        if field in SPEC_TO_ENV and field not in out:
            if field not in ENGINE_DEFAULTS:
                raise ValueError(f"Spec-Feld {field}: Engine-Default fehlt in difficulty_levels.ENGINE_DEFAULTS.")
            out[field] = ENGINE_DEFAULTS[field]
    return out


def scale_search(spec: dict, sims: int) -> dict:
    """Alle Suchbudgets im Verhaeltnis `sims`/400, abgerundet (par.19, par.23)."""
    out = dict(spec)
    if "node_kind_net_sims" in out:
        out["node_kind_net_sims"] = {k: max(1, v * sims // FULL_SIMS) for k, v in out["node_kind_net_sims"].items()}
    if out.get("r5_net_sims"):
        out["r5_net_sims"] = max(1, out["r5_net_sims"] * sims // FULL_SIMS)
    return out


def level_spec(level: DifficultyLevel, models_dir: Path, champion: str) -> dict:
    """Die vollstaendige Spec, mit der die Stufe spielt."""
    def read(name: str) -> dict:
        path = cgs.find_champion_spec(models_dir, name)
        if path is None:
            raise ValueError(f"Spec zu '{name}' fehlt.")
        return json.loads(path.read_text(encoding="utf-8"))

    champion_spec = read(champion)
    spec = isolate_from_environment(read(model_name(level, champion)), champion_spec)
    if level.sims != FULL_SIMS:
        spec = {k: v for k, v in spec.items() if k not in FULL_LEVEL_FIELDS}
    if level.sims == 0:
        spec["prior_only_rounds"] = [1, 2, 3, 4, 5]
    elif level.sims != FULL_SIMS:
        spec = scale_search(spec, level.sims)
    return spec


class LevelOpponent:
    """Gegner einer Stufe fuer EINE Partie. Die Partie laeuft in der lebenden Engine `live`; das Netz rechnet in seiner eigenen
    (`play_engine.py`) auf Kopien der Stellung und nennt nur Zuege (par.26)."""

    def __init__(self, live, game, level: DifficultyLevel, models_dir: Path, champion: str, champion_path: Path | None):
        self.level = level
        self.model = model_name(level, champion)
        self.spec: dict | None = None
        self._seat: int | None = None
        model_path = level_net_path(level, models_dir, champion_path)
        if model_path is None:
            self._player = AnchorPlayer(live, models_dir, level.sims, game.seed())
            return
        self.spec = level_spec(level, models_dir, champion)
        engine = play_engine.engine_for(self.model, models_dir, live)
        self._new_search = lambda: SearchPlayer(engine, live, model_path, self.spec, level.sims or FULL_SIMS, game.seed())
        if level.sims:
            self._player = self._new_search()
            return
        with temp_spec_file(self.spec) as path:
            self._player = LevelPlayer(engine, model_path, path, FULL_SIMS, game.seed(), live)

    def place_start_tile(self, game, player: int) -> dict:
        self._seat = player
        return self._player.place_start_tile(game, player)

    def step(self, game) -> dict:
        """Ein KI-Schritt im Schema von `ai_step_net_json`. `debug` ist eine Liste: je Schritt beim Legen und je
        Teilentscheid einer Suche ein Eintrag. Eintraege mit `decision` rechnet erst `explain` nach."""
        self._seat = game.current_player()
        debug, log_text = [], None
        if game.phase() != "drafting":
            move = self._player.tiling_step(game)
            if self.model is not None:
                debug = [_tiling_debug(move, self._seat)]
        else:
            positions = getattr(self._player, "positions", {})
            known = len(positions)
            move = self._player.step(game)
            decisions = list(positions)[known:]
            debug = [{"decision": n, "current_player": self._seat, "ai_player": self._seat, "moves": []} for n in decisions]
            if decisions:
                log_text = lambda: "\n".join(self._player.explain(n)["log_text"] for n in decisions)
        return {"applied": True, "action": {"type": move["type"], "move": move}, "done": game.is_over(),
                "debug": debug, "log_text": log_text}

    def explain(self, entry: dict) -> dict:
        """Eintrag des Debuggers mit nachgerechneter Suche."""
        rest = {k: v for k, v in entry.items() if k != "decision"}
        return {**rest, **self._player.explain(entry["decision"])["debug"]}

    def analyse(self, game) -> dict:
        """Analyse der Stellung fuer den Debugger, ohne Zug. Ohne Suche rechnet sie trotzdem mit voller Menge."""
        player = self._player if self.level.sims else self._new_search()
        return player.analyse(game, self._seat)

    def rating_anchor(self, estimate) -> tuple[float, bool, str]:
        """(Elo, geschaetzt?, Knoten) wie `player_profiles.estimate_ai_anchor`, das als `estimate` hereinkommt."""
        measured = self.level.model != CHAMPION or self.model == MEASURED_CHAMPION
        if self.level.ladder is not None and measured:
            elo, is_estimate, node = estimate(*self.level.ladder)
            if elo is not None and not is_estimate:
                return elo, False, node
        return float(self.level.elo), True, f"Stufe {self.level.id} ({self.level.name})"


def _tiling_debug(move: dict, player: int) -> dict:
    """Zeile des Debuggers fuer einen Schritt beim Legen: es gibt keinen Suchbaum, nur den gespielten Schritt."""
    kind = move["type"]
    if kind == "tiling":
        text = f"Tiling R{move['pattern_row'] + 1} → Slot({move['slot_row']},{move['slot_col']}) Sp{move['space_index']}"
    else:
        text = f"Chips R{move['pattern_row'] + 1}" if kind == "use_chips" else "Tiling beenden"
    category = {"tiling": "tiling", "use_chips": "chip"}.get(kind, "pass")
    return {"current_player": player, "ai_player": player, "value": None, "win_pct": None, "has_net": False,
            "simulations": 0, "num_actions": 1, "max_depth": 0, "ai_action": 0, "tree": None,
            "moves": [{"action_id": 0, "type": kind, "description": text, "category": category, "mcts_visits": 0,
                       "mcts_share": 1.0, "mcts_q": None, "mcts_win_pct": None, "max_depth": 0, "chosen": True}]}
