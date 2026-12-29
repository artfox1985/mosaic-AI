# -*- coding: utf-8 -*-
"""Jedes mitgelieferte Netz spielt mit der Engine, an der seine Staerke gemessen wurde.

Nutzer-Anweisung 2026-12-27 (`PREREG_difficulty_levels.md` par.24): die Netze der Schwierigkeitsstufen behalten ihr eigenes Wheel. Die
lebende Engine darf sich weiterentwickeln (Anlass: Rueckbau der Huelle, mit der Tessa spielt), ohne dass eine Stufe
anders spielt als ihre Elo-Zahl sagt.

`models/play_engines.json` nennt je Netz das Wheel. Dessen Engine-Datei wird NEBEN der installierten in denselben Prozess
geladen (das Release-Paket hat kein Python fuer einen zweiten Prozess). Sie rechnet auf Kopien der Stellung und nennt die Zuege;
die Partie laeuft in der lebenden Engine, Korrekturen an den Regeln gelten also in jeder Stufe (par.26). Ein Netz ohne Eintrag spielt mit der lebenden Engine. Ein Eintrag, dessen Datei fehlt oder nicht
passt, ist ein Fehler und kein stiller Ersatz.
"""
from __future__ import annotations

import hashlib
import importlib.machinery
import importlib.util
import json
import os
import threading
import zipfile
from pathlib import Path

TABLE = "play_engines.json"
BINARY = "mosaic_rust.cp314-win_amd64.pyd"
_loaded: dict[str, object] = {}
_lock = threading.Lock()


def _sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def _entry(section: str, name: str, models_dir: Path) -> dict | None:
    path = models_dir / TABLE
    return json.loads(path.read_text(encoding="utf-8")).get(section, {}).get(name) if path.exists() else None


def engine_file(model: str, models_dir: Path, section: str = "engines") -> Path | None:
    """Geprueft vorhandene Engine-Datei des Netzes; fehlt sie, wird sie aus dem Wheel entpackt. None: kein Eintrag."""
    entry = _entry(section, model, models_dir)
    if entry is None:
        return None
    path = models_dir / "play_engines" / entry["binary_sha256"][:12] / BINARY
    if not path.exists():
        wheel = models_dir / entry["wheel"]
        if not wheel.exists():
            raise ValueError(f"Die Engine zu '{model}' fehlt ({entry['wheel']}).")
        with zipfile.ZipFile(wheel) as z:
            data = z.read(f"mosaic_rust/{BINARY}")
        path.parent.mkdir(parents=True, exist_ok=True)
        part = path.with_suffix(f".part{os.getpid()}")  # erst fertig geschrieben sichtbar: zwei Prozesse gleichzeitig
        part.write_bytes(data)
        os.replace(part, path)
    if _sha256(path.read_bytes()) != entry["binary_sha256"]:
        raise ValueError(f"Die Engine-Datei zu '{model}' passt nicht zur Pruefsumme ({path.name}).")
    return path


def engine_for(model: str | None, models_dir: Path, live):
    """Engine-Modul, in dem `model` rechnet. Ohne Netz (Heuristik) oder ohne Eintrag: die lebende Engine `live`."""
    if model is None:
        return live
    with _lock:
        key = f"{models_dir}|{model}"
        if key not in _loaded:
            path = engine_file(model, models_dir)
            _loaded[key] = live if path is None else _load(path)
        return _loaded[key]


def heuristic_engine(name: str, models_dir: Path):
    """(Engine-Modul, Spec) einer eingefrorenen Heuristik. Sie liefert nur Zuege; eine Partie laeuft NICHT in ihr, weil
    ihre Engine aelter ist als der Server (anchor_player.py)."""
    with _lock:
        path = engine_file(name, models_dir, "heuristics")
        if path is None:
            raise ValueError(f"Die Heuristik '{name}' fehlt in {TABLE}.")
        return _load(path), _entry("heuristics", name, models_dir)["spec"]


def _load(path: Path):
    if str(path) not in _loaded:
        # Der Modulname ist fest: Python sucht darunter die Startfunktion der Datei. `sys.modules` bleibt unberuehrt.
        loader = importlib.machinery.ExtensionFileLoader("mosaic_rust", str(path))
        module = importlib.util.module_from_spec(importlib.util.spec_from_file_location("mosaic_rust", str(path), loader=loader))
        loader.exec_module(module)
        _loaded[str(path)] = module
    return _loaded[str(path)]
