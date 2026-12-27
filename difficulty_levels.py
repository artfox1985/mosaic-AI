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
from anchor_player import ANCHOR, AnchorPlayer
from level_player import LevelPlayer, temp_spec_file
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
    DifficultyLevel(6, "Meister", "Sumsi denkt gründlich voraus. Der stärkste Gegner.",
                    "Sumsi", CHAMPION, FULL_SIMS, 2211, ("g4-b20s2-env00", 400)),
)
DEFAULT_LEVEL = 3

# Engine-Defaults der Felder, die eine Champion-Spec in die Umgebung setzt und eine andere Spec nicht nennt
# (`net_mcts/leaf_value.rs` FLOOR_SHAPING_WEIGHT, `net_mcts/knobs.rs` SINGLE_PASS_OTHER_VAL_DEFAULT).
ENGINE_DEFAULTS = {"floor_shaping_w": 0.3, "single_pass_other_val": 0}
# Tiling-Aufzaehlung im Suchblatt: nur die GUI-Spec des Champions traegt sie, die Kante der Stufe mit wenig Suche lief ohne.
TILING_LEAF_FIELDS = ("tiling_leaf_enumeration", "tiling_leaf_round5")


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
    out = {k: v for k, v in spec.items() if k not in TILING_LEAF_FIELDS}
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
    if level.sims == 0:
        spec["prior_only_rounds"] = [1, 2, 3, 4, 5]
    elif level.sims != FULL_SIMS:
        spec = scale_search(spec, level.sims)
    return spec


class LevelOpponent:
    """Gegner einer Stufe fuer EINE Partie: laedt Netz und Spec in die Partie und fuehrt die KI-Schritte aus."""

    def __init__(self, engine_module, game, level: DifficultyLevel, models_dir: Path, champion: str,
                 champion_path: Path | None):
        self.level = level
        self.model = model_name(level, champion)
        self.spec: dict | None = None
        self._player = None
        model_path = level_net_path(level, models_dir, champion_path)
        if model_path is None:
            self._player = AnchorPlayer(engine_module, models_dir, level.sims, game.seed())
            return
        self.spec = level_spec(level, models_dir, champion)
        game.load_net(str(model_path))
        with temp_spec_file(self.spec) as path:
            game.load_search_spec(path)
            self._player = LevelPlayer(engine_module, model_path, path, level.sims or FULL_SIMS, game.seed())

    def step_sims(self, state: dict) -> int:
        """Suchmenge des anstehenden Entscheids. Ohne Suche: Menge der ANALYSE (Debugger), der Zug selbst sucht nicht."""
        base = self.level.sims or FULL_SIMS
        return base if self.spec is None else cgs.arena_sims(state, self.spec, base)

    def place_start_tile(self, game, player: int) -> dict:
        return self._player.place_start_tile(game, player)

    def step(self, game, c_puct: float) -> dict:
        """Ein KI-Schritt, Rueckgabe wie `ai_step_net_json`."""
        drafting = game.phase() == "drafting"
        if self.model is None or (self.level.sims == 0 and drafting):
            move = self._player.step(game) if drafting else self._player.tiling_step(game)
            return {"applied": True, "action": {"type": move["type"], "move": move}, "done": game.is_over()}
        return json.loads(game.ai_step_net_json(self.step_sims(json.loads(game.state_json())), c_puct, True))

    def rating_anchor(self, estimate) -> tuple[float, bool, str]:
        """(Elo, geschaetzt?, Knoten) wie `player_profiles.estimate_ai_anchor`, das als `estimate` hereinkommt."""
        measured = self.level.model != CHAMPION or self.model == MEASURED_CHAMPION
        if self.level.ladder is not None and measured:
            elo, is_estimate, node = estimate(*self.level.ladder)
            if elo is not None and not is_estimate:
                return elo, False, node
        return float(self.level.elo), True, f"Stufe {self.level.id} ({self.level.name})"
