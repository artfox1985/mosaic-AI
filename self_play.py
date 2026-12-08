"""
Self-Play Datengenerierung für Mosaic-AI — Rust-Hybrid.

Die gesamte Spiel-/Suchschleife läuft jetzt in Rust (`mosaic_rust.self_play_games`,
rayon-parallel, GIL frei). Dieses Skript ist nur noch der schlanke Treiber: es
ruft Rust auf, gruppiert die zurückgelieferten Step-Records nach Spiel und
pickled sie im UNVERÄNDERTEN Format (das `train.py` / `MosaicDataset` liest).

Modi:
  --mode mcts             Heuristik-MCTS in Rust (kein Netz)
  --mode mcts --model X   Heuristik-MCTS, ZUSÄTZLICH mit round_transition_value-
                          Labels aus Modell X (Netz-Chance-Node-Sampling an den
                          vier Rundenübergängen, siehe round_transition_deep.rs)
                          -- Zugentscheidungen bleiben komplett heuristisch
  --mode network          AlphaZero-Netz in Rust (Phase B: benötigt ONNX-Export)

Verwendung:
  python self_play.py --mode mcts --games 1500 --sims 50 --version v0 --threads 8
  python self_play.py --mode mcts --model alphazero_v8c.onnx --games 500 --sims 50 --version v0
"""
import os
import sys
import json
import time
import pickle
import argparse
import multiprocessing as mp
import queue as _queue_mod
from datetime import datetime

# Windows-Konsolen (cp1252) können die Emoji-Ausgaben sonst nicht kodieren.
try:
    sys.stdout.reconfigure(encoding="utf-8")
except Exception:
    pass

# Rezeptdatei (docs/working_rules.md, Arbeitskonventionen, "Rezeptdatei statt
# langer Flag-Listen"). Das `env` des Rezepts muss stehen, BEVOR `config`
# importiert wird (liest MOSAIC_DATA_DIR beim Import, config.py:28) und bevor
# `mosaic_rust` einen OnceLock-Getter liest. Darum hier, vor allen
# Projekt-Importen; `tools/recipe_config.py` braucht nur die Standardbibliothek.
#
# Nur im HAUPTprozess (`__name__ == "__main__"`): die Chunk-Kinder
# (`mp.Process`, unter Windows spawn) importieren dieses Modul als
# `__mp_main__` neu und erben die Umgebung des Elternprozesses beim Start --
# ein zweites Anwenden faende die Variablen schon gesetzt vor.
from tools.recipe_config import (RecipeError, apply_recipe_env_from_argv,  # noqa: E402
                                 apply_to_parser, check_engine_config,
                                 expected_engine_config, manifest_block)

# Variablen, die dieses Werkzeug SELBST aus einem Flag setzt (Worker
# `_worker_run_chunk`). Stuende eine davon im `env` eines Rezepts, gaebe es zwei
# Quellen fuer denselben Knopf, und der Worker ueberschriebe die des Rezepts
# still. Das Rezept setzt darum das FLAG (Schluessel = argparse-dest, hier der
# Wert), nie die Variable; `apply_env` bricht mit diesem Hinweis ab.
RECIPE_RESERVED_ENV = {
    "MOSAIC_TAU_ARGMAX_FROM_MOVE": "tau_argmax_from_move",
    "MOSAIC_DEVIATE_PROB": "deviate_prob",
    "MOSAIC_DEVIATE_CANDIDATES": "deviate_candidates",
    "MOSAIC_ACTION_TEMP": "action_temp",
    "MOSAIC_EXCURSION_PROB": "excursion_prob",
    "MOSAIC_EXCURSION_PROFILE": "excursion_profile",
    "MOSAIC_START_SLOT_RANDOM_P": "start_slot_random_p",
    "MOSAIC_RETURN_ORDER_RANDOM_P": "return_order_random_p",
    "MOSAIC_TIE_MIRROR_P": "tie_mirror_p",
    "MOSAIC_LABEL_RNG_SPLIT": "label_rng_split",
    "MOSAIC_EXCURSION_RESHUFFLE": "excursion_reshuffle",
    "MOSAIC_EXCURSION_KL_WEIGHT": "excursion_kl_weight",
    # Klasse W (PREREG_asymmetric_selfplay.md par.2/par.3a).
    "MOSAIC_DOME_DICE": "dome_dice",
    "MOSAIC_DOME_DICE_SIMS": "dome_dice_sims",
    # Eroeffnungs-Wuerfel (PREREG_asymmetric_selfplay.md par.5d).
    "MOSAIC_DOME_DICE_LAST_ROUND": "dome_dice_last_round",
    # W, naechste Form (PREREG_asymmetric_selfplay.md par.5d3).
    "MOSAIC_DOME_DICE_PLACE_EPS": "dome_dice_place_eps",
    "MOSAIC_DOME_DICE_PRIOR_TEMP": "dome_dice_prior_temp",
    # Klasse S (PREREG_asymmetric_selfplay.md par.3/par.3a).
    "MOSAIC_AGGR_SIDE": "aggr_side",
    "MOSAIC_AGGR_SIDE_W": "aggr_side_w",
    "MOSAIC_AGGR_SIDE_LAMBDA": "aggr_side_lambda",
    # Klasse S, Modus B (PREREG_asymmetric_selfplay.md par.5c).
    "MOSAIC_AGGR_SIDE_EPS": "aggr_side_eps",
    # Stichentscheid der tau-Zugwahl, Seitenknopf (PREREG_asymmetric_selfplay.md par.5e1).
    "MOSAIC_TAU_TIEBREAK_SIDE": "tau_tiebreak_side",
    "MOSAIC_TAU_TIEBREAK_Q": "tau_tiebreak_q",
    # Exploiter-Gegner, zwei Netze je Partie (PREREG_asymmetric_selfplay.md par.7).
    "MOSAIC_OPPONENT_MODEL": "opponent_model",
    "MOSAIC_RECORD_SIDES": "record_sides",
    # par.7c: Sims der Gegner-Netz-Seite.
    "MOSAIC_OPPONENT_SIMS": "opponent_sims",
    # DAgger-Lehrer (PREREG_entity_search_generations.md par.6).
    "MOSAIC_LABEL_MODEL": "label_model",
    "MOSAIC_LABEL_SPEC": "label_spec",
    "MOSAIC_LABEL_SIMS": "label_sims",
    # Blatt-Stichprobe der Suche (PREREG_entity_value_metric_validation.md par.7f).
    "MOSAIC_LEAF_SAMPLE_K": "leaf_sample_k",
}

_RECIPE_PRE = None
if __name__ == "__main__":
    try:
        _RECIPE_PRE = apply_recipe_env_from_argv(
            tool="self_play",
            reserved={name: f"setzt self_play.py aus dem Flag; im Rezept den Schluessel "
                            f"{dest!r} verwenden" for name, dest in RECIPE_RESERVED_ENV.items()})
    except RecipeError as _e:
        raise SystemExit(f"❌ Rezept abgelehnt: {_e}")

from config import DATA_DIR, MODELS_DIR, BASE_DIR
from selfplay_manifest import _write_run_manifest, _append_laufzeit
from corpus_io import dump_records, load_records

# GPU-Inferenzpfad (PREREG_gpu_inference_path.md §19, Nutzer-Auftrag 2026-08-13):
# das mit `--features ort_cuda_probe` gebaute Wheel bringt den ORT-CUDA-
# Kanal mit, der zur Laufzeit CUDA-12-DLLs braucht (cudart64_12, cublas64_12,
# cudnn64_9 u.a. -- siehe net_ort.rs-Modulkommentar). `torch` bringt genau
# diese DLLs in `torch/lib` schon mit (PREREG §11, dieselbe Datei-Liste),
# darum hier best-effort VOR dem `mosaic_rust`-Import bekanntmachen. Wirkt
# nur unter Windows (`add_dll_directory` existiert dort); No-Op, wenn `torch`
# fehlt oder die API nicht existiert (z.B. Linux) -- ein fehlender Zusatzpfad
# darf den Import nicht verhindern, `mosaic_rust` faellt in diesem Fall auf
# tract (CPU) zurueck, wie ohne diesen Knopf auch.
try:
    import torch as _torch_for_dll_path
    os.add_dll_directory(os.path.join(os.path.dirname(_torch_for_dll_path.__file__), "lib"))
except Exception:
    pass

try:
    import mosaic_rust as _mr
except ImportError as e:  # pragma: no cover
    raise SystemExit(
        "❌ Rust-Modul 'mosaic_rust' nicht gefunden. Bitte zuerst bauen:\n"
        "   cd engine && maturin build --release  (dann das Wheel installieren)\n"
        f"(Import-Fehler: {e})"
    )

# ── Hänger-Schutz auf Prozessebene ───────────────────────────────────────────
# Fund (round_transition_deep.rs-Debugging, siehe dortige Kommentare zu
# Gamma-Pruning): die internen Rust-Timeouts (heuristic_game_timeout_secs /
# EXTRA_GAME_TIMEOUT_SECS) greifen unter realer Last nicht immer zuverlässig
# -- eine isolierte Wiederholung des exakten Seeds einer 40+ Minuten
# gehängten Partie lief sauber in 77s durch. Ursache: Gamma-Prunings
# Sample-Zahl hängt von Wall-Clock-Deadlines ab, wodurch derselbe Seed unter
# unterschiedlicher Systemlast unterschiedlich viel RNG verbraucht --
# "Seed -> deterministische Partie" gilt nicht mehr uneingeschränkt. Da das
# nicht auf eine einzelne behebbare Zeile zurückgeführt werden konnte, hier
# stattdessen ein externes Sicherheitsnetz: jeder Chunk läuft in einem
# eigenen Subprozess mit Wall-Clock-Timeout; hängt er, wird er hart beendet
# und (mit neuem Seed, da chunk_idx den Seed mitbestimmt) automatisch neu
# versucht, statt den ganzen Lauf zu blockieren.
GAME_HANG_SAFETY_FACTOR = 5  # externe Grenze = Vielfaches des internen Timeouts
MIN_CHUNK_TIMEOUT_SECS = 120
# Harte AUSSEN-Obergrenze (2026-07-21, netcq-Batch), NICHT mehr der primäre
# Kill-Trigger seit Task #71 (siehe HEARTBEAT_TIMEOUT_SECS unten) -- reiner
# Not-Deckel gegen den Fall, dass der Herzschlag selbst aus irgendeinem Grund
# dauerhaft weiterläuft, ohne dass der Chunk je fertig wird. Die Hänger sind
# INTRINSISCH (seltener Spielzustand -> 1 Rust-Thread spinnt auf 100%, alle
# anderen rayon-Worker idle; auch SOLO ohne Parallellast beobachtet, py-spy-
# Dump: Python-Hauptthread parkt in rayons WaitOnAddress).
MAX_CHUNK_TIMEOUT_SECS = 450
# Task #71: primärer Kill-Trigger -- der Supervisor beendet einen Chunk NICHT
# mehr, sobald er insgesamt "zu lange" braucht (das verwechselt "langsam
# unter Last" mit "tot"), sondern nur noch, wenn der Fortschritts-Herzschlag
# (Rust schreibt ihn per Zug, siehe self_play.rs::start_heartbeat_reporter)
# für HEARTBEAT_TIMEOUT_SECS ausbleibt. WICHTIG: der Zug-Zähler tickt NICHT
# während eines laufenden Rundenübergangs-Samplings (das passiert innerhalb
# EINES Zugs, bevor der nächste Zähler-Tick kommt) -- der theoretische
# Worst-Case-Abstand zweier Ticks (falls ALLE Not-Deckel gleichzeitig voll
# ausgeschöpft würden, was die Kalibrierung nie beobachtet hat) liegt bei
# Runde 2/3 bei bis zu ~130s (75s Rundenübergang + 55s Bootstrap-Fortsetzung,
# siehe round_transition_deep.rs-Konstanten). 180s Toleranz lässt dafür
# komfortabel Luft, bleibt aber weit unter dem alten starren 450s-Deckel.
HEARTBEAT_TIMEOUT_SECS = 180
HEARTBEAT_POLL_INTERVAL_SECS = 5
MAX_CONSECUTIVE_CHUNK_FAILURES = 3


# ── Windows Keep-Awake (verhindert System-Standby während eines Laufs) ──────
# Fund (2026-07-22): der Nacht-Batch (--mode network, 2000 Spiele) brach nach
# 300/2000 Spielen mitten im Fortschritt ab -- Log endet fehlerlos (kein
# Chunk-Hänger, kein Traceback), Harness meldet den Prozess um ~00:30 Uhr als
# "killed". Ursache: Windows-Standby, nicht der Chunk-Supervisor. Diese
# Prozess-lokale API haelt das System wach, SOLANGE dieser Python-Prozess
# lebt (ES_SYSTEM_REQUIRED) -- bewusst OHNE ES_DISPLAY_REQUIRED, der Monitor
# darf ausgehen. Kein Eingriff in Systemeinstellungen/Registry, wirkt nur für
# diesen Prozess und wird beim Lauf-Ende (auch bei Fehlern, via `finally`)
# wieder auf ES_CONTINUOUS zurückgesetzt.
_ES_CONTINUOUS = 0x80000000
_ES_SYSTEM_REQUIRED = 0x00000001


def _keep_system_awake() -> None:
    if sys.platform != "win32":
        return
    try:
        import ctypes
        ctypes.windll.kernel32.SetThreadExecutionState(_ES_CONTINUOUS | _ES_SYSTEM_REQUIRED)
    except Exception:
        pass  # Best-effort -- ein fehlender Keep-Awake darf den Lauf nicht verhindern.


def _allow_system_sleep() -> None:
    if sys.platform != "win32":
        return
    try:
        import ctypes
        ctypes.windll.kernel32.SetThreadExecutionState(_ES_CONTINUOUS)
    except Exception:
        pass


def _internal_game_timeout_secs(sims: int, has_model: bool) -> int:
    """Spiegelt self_play.rs::heuristic_game_timeout_secs/EXTRA_GAME_TIMEOUT_SECS,
    um die externe Supervisor-Grenze proportional dazu zu skalieren.
    Task #71: EXTRA_GAME_TIMEOUT_SECS neu kalibriert (12+75+75+45=207 statt
    5+30+30+30=95, siehe round_transition_deep.rs -- die alten Zeitbudgets
    waren als primärer Cutoff zu knapp bemessen, jetzt nur noch Not-Deckel)."""
    base = max(30, (sims * 3) // 10)
    if has_model:
        base += 12 + 75 + 75 + 45  # EXTRA_GAME_TIMEOUT_SECS (Runde 4..1)
    return base


def _chunk_timeout_secs(n_games: int, threads: int, sims: int, has_model: bool) -> int:
    workers = threads if threads and threads > 0 else (os.cpu_count() or 1)
    waves = -(-n_games // max(1, workers))  # ceil
    per_game = _internal_game_timeout_secs(sims, has_model)
    return min(MAX_CHUNK_TIMEOUT_SECS,
               max(MIN_CHUNK_TIMEOUT_SECS, waves * per_game * GAME_HANG_SAFETY_FACTOR))


def _worker_run_chunk(mode, model, n, simulations, c_puct, seed, threads, prefix,
                      add_root_noise, deterministic, record_rtv, pcr_full_prob,
                      pcr_cheap_sims, tau_argmax_from_move, queue, progress_path,
                      heartbeat_path, seed_positions=None, seed_positions_offset=0,
                      heuristik_variante="hv1",  # konvention-ok: Feldname der pyo3-Signatur des eingefrorenen Wheels
                      spec=None, deviate_prob=0.0,
                      deviate_candidates=6, action_temp=0,
                      excursion_prob=0.0, excursion_profile=None,
                      start_slot_random_p=0.0, return_order_random_p=0.0,
                      tie_mirror_p=None, label_rng_split=False,
                      excursion_reshuffle=False, excursion_kl_weight=False,
                      dome_dice=False, dome_dice_sims=600, dome_dice_last_round=4,
                      aggr_side=False, aggr_side_w=0.1, aggr_side_lambda=None,
                      aggr_side_eps=None, tau_tiebreak_side=False, tau_tiebreak_q=0,
                      opponent_model=None, record_sides="both", opponent_sims=None,
                      dome_dice_place_eps=0.0, dome_dice_prior_temp=0.0,
                      label_model=None, label_spec=None, label_sims=None,
                      leaf_sample_k=0,
                      engine_config_only=False):
    """Läuft im Subprozess (siehe Modul-Kommentar oben) -- reine Rust-Aufruf-
    Weiterleitung, damit sie per multiprocessing.Process spawnbar ist.
    `progress_path`/`heartbeat_path` (Task #71): an die Rust-Seite
    durchgereicht -- Einzelspiel-Flush (JSONL) + periodischer Herzschlag,
    siehe self_play.rs::run_net_self_play & Geschwister. `record_rtv`
    (Task #85): steuert das teure round_transition_value-Sampling, siehe
    --rtv-Flag-Hilfetext. Bei mode == "mcts" ohne Modell irrelevant (rtv
    wurde dort noch nie berechnet).
    `tau_argmax_from_move` (PREREG_search_path_remeasurements.md, Messung 3):
    KEIN pyo3-Parameter -- Rust liest `MOSAIC_TAU_ARGMAX_FROM_MOVE` selbst
    per OnceLock-Env-Var (net_mcts::tau_argmax_from_move), gleiches Muster
    wie MOSAIC_GUMBEL_TOP_M/MOSAIC_FLOOR_SHAPING_W. Deshalb hier VOR dem
    `import mosaic_rust`, in DIESEM Subprozess gesetzt (jeder Chunk läuft in
    einem frischen `mp.Process`, der Prozess-weite OnceLock-Cache der
    Rust-Seite wird also pro Chunk neu initialisiert -- kein Stale-Value-
    Risiko über Chunks hinweg). `0` (Default) setzt den Wert explizit auf
    "0" -- Rust behandelt das identisch zu "ungesetzt" (AUS), siehe
    `tau_argmax_from_move`s `n>=1.0`-Prüfung.
    `spec` (PREREG_agent_encapsulation.md par.3/par.4 Punkt 4; von
    PREREG_implicit_minimax_backup.md par.3a fuer den Self-Play-Arm
    ausdruecklich verlangt): Pfad einer Such-Spec-Datei
    `models/<name>.spec.json`, EIN Spec fuer beide Seiten (beide Seiten SIND
    dasselbe Netz). `None` (Default) reicht `None` an pyo3 durch und damit
    `SearchConfig::from_env()` -- byte-identisches Bestandsverhalten. Nur im
    network-Modus wirksam (die anderen beiden Einstiege nehmen kein Spec).
    `deviate_*` (Weg C, PREREG_start_position_seeding.md par.9c): wie
    `tau_argmax_from_move` KEIN pyo3-Parameter -- Rust liest
    MOSAIC_DEVIATE_PROB / _CANDIDATES selbst per OnceLock
    (self_play.rs::deviate_prob und Geschwister), deshalb hier VOR dem
    `import mosaic_rust` in DIESEM Subprozess gesetzt (frischer mp.Process je
    Chunk -> kein Stale-Value-Risiko). `0.0` (Default) ist fuer Rust identisch
    zu "ungesetzt" (AUS, keine zusaetzliche Zufallszahl). WO abgewichen wird,
    ist seit 2026-09-07 kein Knopf mehr (par.9h): Runde und Index innerhalb
    der Runde kommen aus der gemessenen Verteilung, fest in self_play.rs
    (DEVIATE_ROUND_MASS / DEVIATE_DECAY).
    `action_temp` (PREREG_v25_window.md par.14, Arme S2/S5): wie die beiden
    oben KEIN pyo3-Parameter -- Rust liest MOSAIC_ACTION_TEMP selbst per
    OnceLock (net_mcts::action_temp_mode), deshalb hier VOR dem
    `import mosaic_rust` in DIESEM Subprozess gesetzt. `0` (Default) ist fuer
    Rust identisch zu "ungesetzt" (AUS, rohe Besuchszahlen, bitidentisch).
    `excursion_*` (Weg B, PREREG_start_position_seeding.md par.9f): wie
    `deviate_*` KEIN pyo3-Parameter -- Rust liest MOSAIC_EXCURSION_PROB /
    _PROFILE selbst per OnceLock (self_play.rs::excursion_prob
    und Geschwister), deshalb hier VOR dem `import mosaic_rust` gesetzt. Wie
    weit der Ausflug sampelt, ist seit 2026-09-07 kein Knopf mehr: er weicht
    an seinem ERSTEN Halbzug genau einmal ab und spielt danach argmax bis zum
    echten Partieende (unverzerrtes Wertziel, par.9a/par.17).
    `excursion_prob=0.0` (Default) ist fuer Rust identisch zu "ungesetzt"
    (AUS, kein Ausflug, keine zusaetzliche Zufallszahl, kein Zustands-Klon).
    `excursion_profile=None` (Default) laesst MOSAIC_EXCURSION_PROFILE
    UNGESETZT -- Rust faellt dann auf sein eigenes Default-Profil zurueck
    (ENVELOPE_PROFILE_DEFAULT), die Python-Seite muss die fuenf Zahlen also
    nicht kennen.
    `start_slot_random_p` (PREREG_start_dome_choice.md par.9b,
    PREREG_v29_window.md par.6b): wie die Knoepfe oben KEIN pyo3-Parameter --
    Rust liest MOSAIC_START_SLOT_RANDOM_P selbst per OnceLock
    (self_play.rs::start_slot_random_p), deshalb hier VOR dem
    `import mosaic_rust` in DIESEM Subprozess gesetzt. `0.0` (Default) ist
    fuer Rust identisch zu "ungesetzt" (AUS, keine zusaetzliche Zufallszahl,
    kein zusaetzliches Record-Feld). Wirkt in BEIDEN Modi -- die Streuung
    braucht kein Netz, sie ersetzt nur den Slot der Handregel.
    `tie_mirror_p` / `label_rng_split` / `excursion_reshuffle` (STATUS
    Fahrplan 3e; `PREREG_tie_mirror.md`, Code-Review 2026-09-26 #13/#14):
    dieselbe Bauform (OnceLock in Rust, Variable VOR `import mosaic_rust`),
    aber ANDERS als die Knoepfe oben nur gesetzt, wenn das Flag gegeben ist
    (`None`/`False` = Variable unberuehrt). Grund: vor diesen Flags wurden die
    drei Knoepfe nur ueber die Umgebung gesetzt; ein Aufruf ohne Flag muss sich
    darum genau wie bisher verhalten und eine geerbte Variable durchlassen.
    Die Doppelquelle (Flag UND abweichende geerbte Variable) faengt
    `generate_data` vor dem Start ab.
    `dome_dice` / `dome_dice_sims` (Klasse W, PREREG_asymmetric_selfplay.md
    par.2/par.3a): Wuerfel-Kuppelplatten auf einer Seite je Partie. Bauform wie
    `return_order_random_p` (OnceLock in Rust, Variable IMMER vor dem Import
    gesetzt, `0` = aus); eine abweichende geerbte Variable faengt
    `generate_data` vorher als Doppelquelle ab.
    `aggr_side` / `aggr_side_w` / `aggr_side_lambda` (Klasse S,
    PREREG_asymmetric_selfplay.md par.3/par.3a): Stoerer auf einer Seite je
    Partie. `MOSAIC_AGGR_SIDE` und `MOSAIC_AGGR_SIDE_W` IMMER gesetzt,
    `MOSAIC_AGGR_SIDE_LAMBDA` nur bei gegebenem Wert (Rust kennt bewusst keinen
    lambda-Default); Doppelquellen faengt `generate_data` vorher ab.
    `aggr_side_eps` (Klasse S, Modus B, par.5c): mit Wert wird
    `MOSAIC_AGGR_SIDE_EPS` gesetzt und `MOSAIC_AGGR_SIDE_W` ENTFERNT (Rust
    lehnt ein gesetztes W in Modus B ab, `self_play.rs
    resolve_aggr_side_params`); lambda kommt dann nicht vor (generate_data
    lehnt die Kombination ab).
    `tau_tiebreak_side` / `tau_tiebreak_q` (PREREG_asymmetric_selfplay.md
    par.5e1 Frage 3): Stichentscheid der tau-Zugwahl, mit Seitenknopf nur auf
    einer Seite je Partie. Beide Variablen IMMER gesetzt (Rust liest den
    Seitenknopf per OnceLock, den Modus ueber `SearchConfig::from_env` bzw. als
    Env-Default eines fehlenden Spec-Felds).
    `opponent_model` / `record_sides` (PREREG_asymmetric_selfplay.md par.7):
    zweites Netz je Partie (eine Seite je Partie, Hash aus dem Partie-Seed) und
    der Seitenfilter der Records. Beide Variablen IMMER gesetzt (leer = aus,
    `both` = Bestand), Rust liest sie per OnceLock.
    `opponent_sims` (par.7c): Sims der Gegner-Netz-Seite; `MOSAIC_OPPONENT_SIMS`
    IMMER gesetzt, leer = `--sims` (Bestand, byte-gleich).
    `label_model` / `label_spec` / `label_sims` (DAgger-Lehrer,
    PREREG_entity_search_generations.md par.6): Lehrer-Netz, -Spec und -Sims;
    die drei Variablen IMMER gesetzt (leer = aus bzw. Default), Rust liest sie
    per OnceLock.
    `leaf_sample_k` (Blatt-Stichprobe der Suche,
    PREREG_entity_value_metric_validation.md par.7f): k Suchblaetter je Partie,
    `MOSAIC_LEAF_SAMPLE_K` IMMER gesetzt (0 = aus, bitgleich zum Bestand), Rust
    liest per OnceLock. Die Blatt-Records kommen als EIN Diagnoseobjekt
    (`leaf_sample_records`) im Rueckgabe-Array und gehen in eine eigene Datei
    `data/leafsample/leafsample_*.pkl`, nie in den Korpus.
    `engine_config_only` (Rezept-Waechter, `check_engine_config`): nach dem
    Setzen der Umgebung und dem Import NUR `engine_config_json()` melden und
    ohne Partie enden -- so sieht der Waechter genau die Konfiguration, die ein
    Chunk-Prozess liest, nicht die des Elternprozesses (dem fehlen die hier
    gesetzten Variablen)."""
    os.environ["MOSAIC_TAU_ARGMAX_FROM_MOVE"] = str(tau_argmax_from_move)
    os.environ["MOSAIC_DEVIATE_PROB"] = str(deviate_prob)
    os.environ["MOSAIC_DEVIATE_CANDIDATES"] = str(deviate_candidates)
    os.environ["MOSAIC_ACTION_TEMP"] = str(action_temp)
    os.environ["MOSAIC_EXCURSION_PROB"] = str(excursion_prob)
    os.environ["MOSAIC_START_SLOT_RANDOM_P"] = str(start_slot_random_p)
    # PREREG_dome_return_order.md par.11a: dieselbe Stelle und derselbe Grund wie
    # oben -- Rust liest MOSAIC_RETURN_ORDER_RANDOM_P per OnceLock, also muss die
    # Variable VOR `import mosaic_rust` stehen.
    os.environ["MOSAIC_RETURN_ORDER_RANDOM_P"] = str(return_order_random_p)
    if excursion_profile:
        os.environ["MOSAIC_EXCURSION_PROFILE"] = excursion_profile
    # Fahrplan 3e: nur bei gegebenem Flag, siehe Docstring.
    if tie_mirror_p is not None:
        os.environ["MOSAIC_TIE_MIRROR_P"] = str(tie_mirror_p)
    if label_rng_split:
        os.environ["MOSAIC_LABEL_RNG_SPLIT"] = "1"
    if excursion_reshuffle:
        os.environ["MOSAIC_EXCURSION_RESHUFFLE"] = "1"
    if excursion_kl_weight:
        os.environ["MOSAIC_EXCURSION_KL_WEIGHT"] = "1"
    # Klasse W: immer gesetzt (siehe Docstring), Rust liest per OnceLock.
    os.environ["MOSAIC_DOME_DICE"] = "1" if dome_dice else "0"
    os.environ["MOSAIC_DOME_DICE_SIMS"] = str(dome_dice_sims)
    # par.5d: ebenso immer gesetzt; Rust liest sie nur bei MOSAIC_DOME_DICE=1.
    os.environ["MOSAIC_DOME_DICE_LAST_ROUND"] = str(dome_dice_last_round)
    # par.5d3: eps-Fenster der Platzwahl und Temperatur der Quellenregel, immer
    # gesetzt (0 = Bestand); Rust liest beide per OnceLock.
    os.environ["MOSAIC_DOME_DICE_PLACE_EPS"] = repr(float(dome_dice_place_eps))
    os.environ["MOSAIC_DOME_DICE_PRIOR_TEMP"] = repr(float(dome_dice_prior_temp))
    # Klasse S: wie Klasse W immer gesetzt, lambda nur mit Wert. Modus B
    # (par.5c): eps gesetzt, W entfernt (dort verboten), lambda nie.
    os.environ["MOSAIC_AGGR_SIDE"] = "1" if aggr_side else "0"
    os.environ["MOSAIC_AGGR_SIDE_W"] = repr(float(aggr_side_w))
    if aggr_side_lambda is not None:
        os.environ["MOSAIC_AGGR_SIDE_LAMBDA"] = repr(float(aggr_side_lambda))
    if aggr_side_eps is not None:
        os.environ["MOSAIC_AGGR_SIDE_EPS"] = repr(float(aggr_side_eps))
        os.environ.pop("MOSAIC_AGGR_SIDE_W", None)
    # par.5e1: wie Klasse W/S immer gesetzt (0 = Bestand).
    os.environ["MOSAIC_TAU_TIEBREAK_SIDE"] = "1" if tau_tiebreak_side else "0"
    os.environ["MOSAIC_TAU_TIEBREAK_Q"] = str(int(tau_tiebreak_q))
    # par.7: immer gesetzt (leer = kein Gegner-Netz, both = Bestand).
    os.environ["MOSAIC_OPPONENT_MODEL"] = opponent_model or ""
    os.environ["MOSAIC_RECORD_SIDES"] = record_sides
    os.environ["MOSAIC_OPPONENT_SIMS"] = "" if opponent_sims is None else str(int(opponent_sims))
    # DAgger-Lehrer: immer gesetzt (leer = aus / Default).
    os.environ["MOSAIC_LABEL_MODEL"] = label_model or ""
    os.environ["MOSAIC_LABEL_SPEC"] = label_spec or ""
    os.environ["MOSAIC_LABEL_SIMS"] = "" if label_sims is None else str(int(label_sims))
    # par.7f: immer gesetzt (0 = aus).
    os.environ["MOSAIC_LEAF_SAMPLE_K"] = str(int(leaf_sample_k))
    try:
        import mosaic_rust as mr
        if engine_config_only:
            queue.put(("engine_config", mr.engine_config_json()))
            return
        if mode == "network":
            raw = mr.net_self_play_games(
                model_path=model, n_games=n, base_sims=simulations, c_puct=c_puct,
                seed=seed, num_threads=threads, prefix=prefix,
                add_root_noise=add_root_noise, deterministic=deterministic,
                record_rtv=record_rtv,
                pcr_full_prob=pcr_full_prob, pcr_cheap_sims=pcr_cheap_sims,
                progress_path=progress_path, heartbeat_path=heartbeat_path,
                seed_positions_path=seed_positions, seed_positions_offset=seed_positions_offset,
                spec=spec,
            )
        elif mode == "mcts" and model:
            raw = mr.self_play_games_with_net_labels(
                model_path=model, n_games=n, base_sims=simulations,
                seed=seed, num_threads=threads, prefix=prefix,
                record_rtv=record_rtv,
                progress_path=progress_path, heartbeat_path=heartbeat_path,
                heuristik_variante=heuristik_variante,
            )
        else:
            # Die Variante gehoert AUCH auf diesen Pfad (2026-09-12, hv3-Port):
            # ohne sie haette `--heuristik-variante hv3` ohne `--model` still
            # ein hv1-Korpus erzeugt -- genau die Bauform, an der am 2026-08-26
            # ein falscher Befund entstand. Ein Wheel, das den Parameter noch
            # nicht kennt (jedes eingefrorene Artefakt vor diesem Tag), wirft
            # hier TypeError; deshalb nur mitgeben, wenn nicht der Default
            # gefahren wird -- der Golden-Probe-Lauf eines alten Artefakts
            # bleibt damit Zeichen fuer Zeichen derselbe Aufruf.
            extra = ({} if heuristik_variante == "hv1"
                     else {"heuristik_variante": heuristik_variante})  # konvention-ok: Feldname der pyo3-Signatur
            raw = mr.self_play_games(
                n_games=n, base_sims=simulations, seed=seed,
                num_threads=threads, prefix=prefix,
                progress_path=progress_path, heartbeat_path=heartbeat_path,
                **extra,
            )
        queue.put(("ok", raw))
    except Exception as e:  # pragma: no cover
        queue.put(("error", repr(e)))
    except BaseException as e:  # pragma: no cover
        # Code-Review 2026-09-26 #23: eine Rust-Panic AUSSERHALB der
        # Partie-Kapsel (Setup, Netz laden) kommt als pyo3 `PanicException`
        # an, und die erbt von BaseException, nicht von Exception -- sie lief
        # an der Zeile darueber vorbei, der Prozess starb stumm, und der
        # Supervisor meldete sie 180 s spaeter als "Herzschlag ausgeblieben".
        # Jetzt wird sie als das gemeldet, was sie ist. KeyboardInterrupt/
        # SystemExit bleiben unberuehrt. Panics INNERHALB einer Partie faengt
        # der Rust-Watchdog (self_play.rs run_with_watchdog); die sieht Python
        # nicht.
        if type(e).__name__ != "PanicException":
            raise
        queue.put(("panic", repr(e)))


def _recover_partial_progress(progress_path) -> list[list[dict]]:
    """Liest eine (möglicherweise durch einen harten Kill mitten im Schreiben
    abgebrochene) JSONL-Fortschrittsdatei -- eine Zeile je fertigem Spiel
    (siehe self_play.rs::append_game_progress). Toleriert eine unvollständige
    LETZTE Zeile (Kill mitten im Schreibvorgang, trotz Flush ein theoretisch
    möglicher Rest-Fall bei OS-Puffergrenzen) -- überspringt sie stumm statt
    abzustürzen. Gibt eine Liste bereits vollständiger Spiele zurück (je eine
    Step-Liste, direkt kompatibel mit `_group_by_game`s Rückgabeformat)."""
    games: list[list[dict]] = []
    if progress_path is None or not progress_path.exists():
        return games
    with open(progress_path, "r", encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            try:
                game_steps = json.loads(line)
            except json.JSONDecodeError:
                continue  # unvollständige/kaputte letzte Zeile -- verwerfen, nicht crashen
            if isinstance(game_steps, list) and game_steps:
                games.append(game_steps)
    return games


def _cleanup_progress_files(progress_path, heartbeat_path) -> None:
    """Räumt die Zwischendateien eines Chunk-Versuchs auf (best-effort) --
    weder auf Erfolg (Inhalt bereits im `raw`-JSON enthalten) noch auf
    Wiederherstellung (Inhalt bereits ins `buffer` übernommen) wird die
    JSONL/Heartbeat-Datei noch gebraucht."""
    for p in (progress_path, heartbeat_path):
        if p is not None:
            try:
                p.unlink(missing_ok=True)
            except OSError:
                pass


def _run_chunk_supervised(mode, model, n, simulations, c_puct, seed, threads, prefix,
                          add_root_noise, deterministic, record_rtv, timeout_secs,
                          progress_path, heartbeat_path, heuristik_variante="hv1",  # konvention-ok: Feldname der pyo3-Signatur des eingefrorenen Wheels
                          pcr_full_prob=None, pcr_cheap_sims=150,
                          tau_argmax_from_move=0, seed_positions=None,
                          seed_positions_offset=0, spec=None,
                          deviate_prob=0.0,
                          deviate_candidates=6, action_temp=0,
                          excursion_prob=0.0,
                          excursion_profile=None,
                          start_slot_random_p=0.0,
                          return_order_random_p=0.0,
                          tie_mirror_p=None, label_rng_split=False,
                          excursion_reshuffle=False,
                          excursion_kl_weight=False,
                          dome_dice=False, dome_dice_sims=600, dome_dice_last_round=4,
                          aggr_side=False, aggr_side_w=0.1,
                          aggr_side_lambda=None, aggr_side_eps=None,
                          tau_tiebreak_side=False, tau_tiebreak_q=0,
                          opponent_model=None, record_sides="both",
                          opponent_sims=None,
                          dome_dice_place_eps=0.0, dome_dice_prior_temp=0.0,
                          label_model=None, label_spec=None, label_sims=None,
                          leaf_sample_k=0) -> str | None:
    """Führt einen Chunk in einem Subprozess aus. Task #71: der primäre
    Kill-Trigger ist jetzt der Fortschritts-HERZSCHLAG (`heartbeat_path`s
    mtime), nicht mehr ein starres Gesamt-Timeout -- unterscheidet "läuft
    noch, nur langsam unter Last" von "hängt/ist tot". `timeout_secs` bleibt
    als äußerer Not-Deckel (MAX_CHUNK_TIMEOUT_SECS-basiert) zusätzlich aktiv.
    Gibt das rohe JSON zurück, oder None bei Hänger/Timeout (Aufrufer liest
    dann `progress_path` für die bereits geflushten Spiele und retried nur
    den fehlenden Rest -- siehe `generate_data`)."""
    queue: mp.Queue = mp.Queue()
    proc = mp.Process(
        target=_worker_run_chunk,
        args=(mode, model, n, simulations, c_puct, seed, threads, prefix,
              add_root_noise, deterministic, record_rtv, pcr_full_prob,
              pcr_cheap_sims, tau_argmax_from_move, queue,
              str(progress_path), str(heartbeat_path),
              seed_positions, seed_positions_offset, heuristik_variante, spec,
              deviate_prob, deviate_candidates, action_temp,
              excursion_prob, excursion_profile, start_slot_random_p,
              return_order_random_p, tie_mirror_p, label_rng_split,
              excursion_reshuffle, excursion_kl_weight, dome_dice, dome_dice_sims,
              dome_dice_last_round, aggr_side, aggr_side_w, aggr_side_lambda, aggr_side_eps,
              tau_tiebreak_side, tau_tiebreak_q, opponent_model, record_sides, opponent_sims,
              dome_dice_place_eps, dome_dice_prior_temp,
              label_model, label_spec, label_sims, leaf_sample_k),
    )
    proc.start()
    t_start = time.time()
    last_heartbeat_seen = t_start  # Prozessstart zaehlt als initialer Herzschlag

    def _result(status, payload):
        """Ergebnis aus der Queue auswerten -- EIN Pfad fuer den regulaeren
        Poll und fuer die Nachlese nach einem Prozessende."""
        proc.join()
        if status == "error":
            raise RuntimeError(f"Rust-Self-Play-Fehler im Subprozess: {payload}")
        if status == "panic":
            # Code-Review #23: ehrlich als Panic melden, dann derselbe Weg wie
            # bisher (Rettung der geflushten Partien, neuer Seed) -- nur ohne
            # die 180 s Wartezeit bis zum Herzschlag-Timeout.
            print(f"  ⚠️  Rust-PANIC im Subprozess (Seed {seed}) ausserhalb der Partie-Kapsel: "
                  f"{payload} -- kein Haenger. Versuche mit neuem Seed erneut.")
            return None
        return payload

    while True:
        # WICHTIG: das Ergebnis MUSS aus der Queue gelesen werden, während wir
        # warten, nicht erst nach proc.join() -- der Payload (JSON mehrerer
        # Partien) kann den OS-Pipe-Puffer überschreiten; der Feeder-Thread des
        # Kindprozesses blockiert dann beim Schreiben, und der Prozess bleibt
        # "am Leben", bis jemand aus der Queue liest. Ein join() VOR dem get()
        # würde also bei jedem größeren Chunk fälschlich als Hänger erkannt
        # (klassische multiprocessing-Falle, siehe Queue-Doku). Kurzes Poll-
        # Intervall statt eines einzigen langen `get(timeout=...)`, damit wir
        # zwischendurch den Herzschlag prüfen können.
        try:
            status, payload = queue.get(timeout=HEARTBEAT_POLL_INTERVAL_SECS)
        except _queue_mod.Empty:
            pass
        else:
            return _result(status, payload)

        # Code-Review #23: Prozess tot, aber nichts in der Queue -- kein Haenger,
        # sondern ein Absturz, den Python nicht als Ausnahme sieht (z.B. Rust
        # `abort`, Zugriffsfehler). Bisher lief dieser Fall ins
        # Herzschlag-Timeout und hiess dann "Herzschlag ausgeblieben". Vor dem
        # Urteil EINE Nachlese: das Kind kann sein Ergebnis zwischen dem Poll
        # oben und dieser Pruefung noch geschrieben haben.
        if not proc.is_alive():
            try:
                status, payload = queue.get(timeout=HEARTBEAT_POLL_INTERVAL_SECS)
            except _queue_mod.Empty:
                proc.join()
                print(f"  ⚠️  Subprozess (Seed {seed}) beendet OHNE Ergebnis, Exit-Code "
                      f"{proc.exitcode} -- Absturz, kein Haenger. Versuche mit neuem Seed erneut.")
                return None
            return _result(status, payload)

        try:
            hb_mtime = heartbeat_path.stat().st_mtime
            if hb_mtime > last_heartbeat_seen:
                last_heartbeat_seen = hb_mtime
        except FileNotFoundError:
            pass  # Noch kein Herzschlag geschrieben -- Prozessstart bleibt Referenz.

        stale_secs = time.time() - last_heartbeat_seen
        elapsed_secs = time.time() - t_start
        if stale_secs > HEARTBEAT_TIMEOUT_SECS:
            print(f"  ⚠️  Herzschlag ausgeblieben (Seed {seed}, {stale_secs:.0f}s ohne Fortschritt) -- "
                  f"beende Subprozess und versuche mit neuem Seed erneut.")
        elif elapsed_secs > timeout_secs:
            print(f"  ⚠️  Chunk-Notdeckel erreicht (Seed {seed}, > {timeout_secs}s trotz Herzschlag) -- "
                  f"beende Subprozess und versuche mit neuem Seed erneut.")
        else:
            continue
        proc.terminate()
        proc.join(10)
        if proc.is_alive():  # pragma: no cover
            proc.kill()
            proc.join()
        return None


ENGINE_CONFIG_PROBE_TIMEOUT_SECS = 300


def _probe_worker_engine_config(mode, model, knobs: dict) -> dict:
    """Rezept-Waechter: `engine_config_json()` so, wie ein CHUNK-Prozess sie
    sieht. Startet `_worker_run_chunk` mit denselben Knopf-Argumenten wie ein
    echter Chunk (`knobs` = die Schluesselwort-Argumente von
    `_run_chunk_supervised` ab `pcr_full_prob`), aber mit
    `engine_config_only=True`: Umgebung setzen, `mosaic_rust` importieren,
    Konfiguration melden, ohne Partie enden.

    Warum ein eigener Prozess statt `mosaic_rust.engine_config_json()` hier:
    der Elternprozess kennt die Variablen nicht, die erst der Worker setzt
    (`MOSAIC_RETURN_ORDER_RANDOM_P` u.a.), und haette seine OnceLocks unter
    Umstaenden schon gelesen. Gemessen werden soll, was spielt."""
    queue: mp.Queue = mp.Queue()
    proc = mp.Process(
        target=_worker_run_chunk,
        args=(mode, model, 0, 0, 0.0, 0, 0, "engine_config_probe", False, False, False,
              knobs.get("pcr_full_prob"), knobs.get("pcr_cheap_sims", 150),
              knobs.get("tau_argmax_from_move", 0), queue, None, None),
        kwargs={
            "deviate_prob": knobs.get("deviate_prob", 0.0),
            "deviate_candidates": knobs.get("deviate_candidates", 6),
            "action_temp": knobs.get("action_temp", 0),
            "excursion_prob": knobs.get("excursion_prob", 0.0),
            "excursion_profile": knobs.get("excursion_profile"),
            "start_slot_random_p": knobs.get("start_slot_random_p", 0.0),
            "return_order_random_p": knobs.get("return_order_random_p", 0.0),
            "tie_mirror_p": knobs.get("tie_mirror_p"),
            "label_rng_split": knobs.get("label_rng_split", False),
            "excursion_reshuffle": knobs.get("excursion_reshuffle", False),
            "excursion_kl_weight": knobs.get("excursion_kl_weight", False),
            "dome_dice": knobs.get("dome_dice", False),
            "dome_dice_sims": knobs.get("dome_dice_sims", 600),
            "dome_dice_last_round": knobs.get("dome_dice_last_round", 4),
            "aggr_side": knobs.get("aggr_side", False),
            "aggr_side_w": knobs.get("aggr_side_w", 0.1),
            "aggr_side_lambda": knobs.get("aggr_side_lambda"),
            "aggr_side_eps": knobs.get("aggr_side_eps"),
            "tau_tiebreak_side": knobs.get("tau_tiebreak_side", False),
            "tau_tiebreak_q": knobs.get("tau_tiebreak_q", 0),
            "opponent_model": knobs.get("opponent_model"),
            "record_sides": knobs.get("record_sides", "both"),
            "opponent_sims": knobs.get("opponent_sims"),
            "dome_dice_place_eps": knobs.get("dome_dice_place_eps", 0.0),
            "dome_dice_prior_temp": knobs.get("dome_dice_prior_temp", 0.0),
            "label_model": knobs.get("label_model"),
            "label_spec": knobs.get("label_spec"),
            "label_sims": knobs.get("label_sims"),
            "leaf_sample_k": knobs.get("leaf_sample_k", 0),
            "engine_config_only": True,
        },
    )
    proc.start()
    try:
        status, payload = queue.get(timeout=ENGINE_CONFIG_PROBE_TIMEOUT_SECS)
    except _queue_mod.Empty:
        proc.terminate()
        proc.join(10)
        raise SystemExit(f"❌ Rezept-Waechter: der Probe-Prozess meldete binnen "
                         f"{ENGINE_CONFIG_PROBE_TIMEOUT_SECS}s keine engine_config -- Abbruch.")
    proc.join()
    if status != "engine_config":
        raise SystemExit(f"❌ Rezept-Waechter: Probe-Prozess meldete {status!r}: {payload}")
    return json.loads(payload)


def _resolve_model_path(model: str, what: str) -> str:
    """Modellname gegen den models/-Ordner aufloesen (gilt fuer --model und
    --opponent-model). Reihenfolge (Kurzname genuegt, wie bei train.py --load):
    1. woertlicher Pfad, 2. models/<name>, 3. models/<name>.onnx,
    4. models/alphazero_<name>.onnx (z.B. --model v14b_best). Ein
    existierender expliziter Pfad bleibt, wie er ist."""
    from pathlib import Path
    candidates = [Path(model), MODELS_DIR / model,
                  MODELS_DIR / f"{model}.onnx",
                  MODELS_DIR / f"alphazero_{model}.onnx"]
    model_path = next((p for p in candidates if p.exists()), None)
    if model_path is None:
        raise SystemExit(
            f"❌ {what} nicht gefunden: '{model}', geprüft wurden: "
            + ", ".join(str(p) for p in candidates))
    if str(model_path) != model:
        print(f"🔎 {what} aufgelöst: {model} -> {model_path}")
    return str(model_path)


def _group_by_game(steps: list[dict]) -> list[list[dict]]:
    """Gruppiert die flache Step-Liste nach `game_id` (Reihenfolge bleibt erhalten)."""
    games: list[list[dict]] = []
    current_id = object()  # Sentinel
    for step in steps:
        gid = step.get("game_id")
        if gid != current_id:
            current_id = gid
            games.append([])
        games[-1].append(step)
    return games


def _check_completion(steps: list[dict], filename) -> None:
    """Prüft je Datei, wie viele Partien wirklich Phase::End erreicht haben
    (Rust-Feld 'completed', siehe self_play.rs). Abgebrochene Partien (Hänger-
    Schutz-Timeout) haben KEIN echtes Endergebnis in scores/winner — wurde als
    echter Bug beobachtet (30s-Timeout bei netzgeführter Suche zu knapp, siehe
    archive/STAGE2_TODO_ARCHIVED.md), deshalb hier ein Sanity-Check bei jeder
    generierten Datei."""
    games = _group_by_game(steps)
    if not games:
        return
    n = len(games)
    n_complete = sum(1 for g in games if g and g[-1].get("completed", True))
    if n_complete < n:
        print(f"  ⚠️  {filename.name}: nur {n_complete}/{n} Partien komplett "
              f"(Rest durch Hänger-Schutz abgebrochen — scores/winner unzuverlässig!)")


def _flush(steps: list[dict], version_name: str, tag: str, game_count: int) -> None:
    """Schreibt die akkumulierten Steps in eine .pkl (Dateinamens-Schema wie bisher)."""
    timestamp = datetime.now().strftime("%Y%m%d_%H%M")
    file_tag = f"_{tag}" if tag else ""
    filename = DATA_DIR / f"selfplay_{version_name}{file_tag}_{timestamp}_g{game_count}.pkl"
    # Komprimiert geschrieben, Endung bleibt .pkl (corpus_io-Doku: der Name
    # haengt an Cache-Schluessel, MOSAIC_DATA_EXCLUDE und allen Globs).
    # Gemessen 2026-08-26: Faktor 35,4 ueber 12 Dateien, 0,06 s Packen.
    dump_records(filename, steps)
    _check_completion(steps, filename)
    print(f"💾 {len(steps)} Züge gespeichert in '{filename}'")


def _flush_leaf_samples(records: list[dict], version_name: str, tag: str, game_count: int) -> None:
    """Blatt-Stichprobe der Suche (PREREG_entity_value_metric_validation.md
    par.7f): schreibt die Blatt-Records EINES Chunks nach
    `data/leafsample/leafsample_*.pkl`. Eigener UNTERORDNER, nicht nur ein
    eigenes Praefix: train.py und corpus_dataset.py sammeln jedes
    `data/*.pkl` ohne Praefixfilter ein (train.py `all_files`), ein
    Blatt-Record waere dort ein Spielschritt ohne Zug. Ein Record je Blatt.
    Geht ein Chunk ueber die Fortschrittsdatei-Rettung, sind seine Blaetter
    verloren (die Datei traegt nur Partien)."""
    timestamp = datetime.now().strftime("%Y%m%d_%H%M")
    file_tag = f"_{tag}" if tag else ""
    leaf_dir = DATA_DIR / "leafsample"
    leaf_dir.mkdir(parents=True, exist_ok=True)
    filename = leaf_dir / f"leafsample_{version_name}{file_tag}_{timestamp}_g{game_count}.pkl"
    dump_records(filename, records)
    n_done = sum(1 for r in records if r.get("completed"))
    print(f"🍃 {len(records)} Blatt-Records ({n_done} ausgespielt) gespeichert in '{filename}'")



def generate_data(mode: str, num_games: int, simulations: int, version_name: str,
                  tag: str = None, threads: int = 0, chunk: int = 10, seed: int = None,
                  per_file: int = 10, model: str = None, c_puct: float = 1.5,
                  add_root_noise: bool = True, deterministic: bool = False,
                  record_rtv: bool = False,
                  pcr_full_prob: float | None = None, pcr_cheap_sims: int = 150,
                  tau_argmax_from_move: int = 0, seed_positions: str = None,
                  heuristik_variante: str = "hv1",  # konvention-ok: Feldname der pyo3-Signatur des eingefrorenen Wheels
                  spec: str | None = None,
                  deviate_prob: float = 0.0,
                  deviate_candidates: int = 6, action_temp: int = 0,
                  excursion_prob: float = 0.0,
                  excursion_profile: str | None = None,
                  start_slot_random_p: float = 0.0,
                  return_order_random_p: float = 0.0,
                  tie_mirror_p: float | None = None,
                  label_rng_split: bool = False,
                  excursion_reshuffle: bool = False,
                  excursion_kl_weight: bool = False,
                  dome_dice: bool = False,
                  dome_dice_sims: int = 600,
                  dome_dice_last_round: int = 4,
                  aggr_side: bool = False,
                  aggr_side_w: float = 0.1,
                  aggr_side_lambda: float | None = None,
                  aggr_side_eps: float | None = None,
                  tau_tiebreak_side: bool = False,
                  tau_tiebreak_q: int = 0,
                  opponent_model: str | None = None,
                  record_sides: str = "both",
                  opponent_sims: int | None = None,
                  dome_dice_place_eps: float = 0.0,
                  dome_dice_prior_temp: float = 0.0,
                  label_model: str | None = None,
                  label_spec: str | None = None,
                  label_sims: int | None = None,
                  leaf_sample_k: int = 0,
                  recipe_info: dict | None = None):
    # `recipe_info` (Rezeptdatei, docs/working_rules.md): None ohne Rezept,
    # sonst {"recipe": Recipe, "class": str|None, "overrides": dict} aus
    # `apply_to_parser`. Wirkt nur auf Manifest und Waechter, nie auf Partien.
    # PCR (Task #14): pcr_full_prob=None -> AUS (Bestandsverhalten). Aktiv nur
    # im network-Modus; Details siehe self_play.rs::play_net_self_play_game.
    # pcr_full_prob=0.0 ist der VALUE-ONLY-Modus (v20-Zwei-Klassen-Schwarm,
    # via --value-only gesetzt): JEDER Mehrfach-Aktions-Zug laeuft mit
    # pcr_cheap_sims und traegt `policy_target_valid=false` -- die Partie
    # liefert nur Value-Material (Ausgang + Bootstrap), keine Policy-Ziele.
    # Rust-seitig sauber definiert: `rng.random::<f64>() < 0.0` ist nie wahr
    # (self_play.rs::pcr_decide_full), kein Epsilon-Hack noetig.
    if pcr_full_prob is not None and not (0.0 <= pcr_full_prob <= 1.0):
        raise SystemExit(f"❌ --pcr-full-prob muss in [0,1] liegen (0 = value-only), ist {pcr_full_prob}.")
    # τ-Annealing (PREREG_search_path_remeasurements.md, Messung 3): wirkt nur im
    # netzgeführten Self-Play-Pfad (net_drafting_policy, siehe self_play.rs).
    # --mode mcts liest MOSAIC_TAU_ARGMAX_FROM_MOVE gar nicht -- kein Fehler,
    # nur ein wirkungsloses Flag, deshalb Warnung statt SystemExit.
    if tau_argmax_from_move < 0:
        raise SystemExit(f"❌ --tau-argmax-from-move darf nicht negativ sein, ist {tau_argmax_from_move}.")
    if tau_argmax_from_move and mode != "network":
        print(f"  ⚠️  --tau-argmax-from-move={tau_argmax_from_move} wirkt nur bei --mode network "
              f"(net_drafting_policy) -- bei --mode {mode!r} ist es ein No-Op.")
    # Weg C (PREREG_start_position_seeding.md par.9c, KataGo/Wu 2019 Anhang D):
    # in einem Anteil der Partien weicht GENAU EIN Drafting-Zug von der Suche
    # ab. Wirkt nur im netzgefuehrten Self-Play -- die Abweichung filtert die
    # gezogenen Kandidaten per NETZBEWERTUNG ihres Folgezustands, dafuer
    # braucht es ein Netz im Drafting-Pfad. Wie bei tau deshalb Warnung statt
    # SystemExit, wenn der Modus nicht passt.
    if not (0.0 <= deviate_prob <= 1.0):
        raise SystemExit(f"❌ --deviate-prob muss in [0,1] liegen (0 = AUS), ist {deviate_prob}.")
    if deviate_candidates < 2:
        raise SystemExit(
            f"❌ --deviate-candidates muss >= 2 sein (unter 2 gibt es nichts zu filtern), "
            f"ist {deviate_candidates}."
        )
    if deviate_prob and mode != "network":
        print(f"  ⚠️  --deviate-prob={deviate_prob} wirkt nur bei --mode network "
              f"(die Abweichung braucht die Netzbewertung) -- bei --mode {mode!r} ist es ein No-Op.")
    # Aktionsabhaengige Temperatur (PREREG_v25_window.md par.14, Arme S2/S5):
    # MODUS, kein Skalierungsfaktor -- registriert sind GENAU ZWEI Regime:
    # 1 = die Staffel des Heuristik-Pfads (par.14), 2 = die glatte Form von
    # 0,2 bis 0,8 ueber die Aktionszahl (par.14d). Wirkt nur im netzgefuehrten
    # Self-Play (net_drafting_policy); --mode mcts hat die Staffel ohnehin
    # fest an, liest MOSAIC_ACTION_TEMP aber nicht -- deshalb wie bei tau
    # Warnung statt SystemExit.
    if action_temp not in (0, 1, 2):
        raise SystemExit(
            f"❌ --action-temp ist 0 (aus), 1 (Staffel) oder 2 (glatt), ist {action_temp}.")
    if action_temp and mode != "network":
        print(f"  ⚠️  --action-temp={action_temp} wirkt nur bei --mode network "
              f"(net_drafting_policy) -- bei --mode {mode!r} ist es ein No-Op.")
    # Weg B (PREREG_start_position_seeding.md par.9f): Ausflug -- an EINER per
    # gewichtetem Reservoir gezogenen Stelle wird der Zustand geklont, die
    # Hauptpartie laeuft unbeirrt weiter, vom Klon laeuft NACH der Hauptpartie
    # eine eigene Partie bis zum Ende. Wirkt nur im netzgefuehrten Self-Play
    # (die Reservoir-Gewichtung und der Ausflug selbst brauchen das Netz) --
    # wie bei deviate/tau/action_temp deshalb Warnung statt SystemExit, wenn
    # der Modus nicht passt.
    if not (0.0 <= excursion_prob <= 1.0):
        raise SystemExit(f"❌ --excursion-prob muss in [0,1] liegen (0 = AUS), ist {excursion_prob}.")
    if excursion_prob and mode != "network":
        print(f"  ⚠️  --excursion-prob={excursion_prob} wirkt nur bei --mode network "
              f"(der Ausflug braucht die Reservoir-Gewichtung und die Netz-Suche) -- "
              f"bei --mode {mode!r} ist es ein No-Op.")
    # Startkuppel-Streuung (PREREG_start_dome_choice.md par.9b,
    # PREREG_v29_window.md par.6b): je Partie und je Spieler unabhaengig wird
    # der Slot der Startkuppel gleichverteilt gezogen statt von der Handregel
    # gelegt; Platte und Rotation bleiben Handregel. Zweck ist die Abdeckung
    # des Zustandsraums, den ein Gegner mit anderer Regel erzeugt -- NICHT,
    # einen besseren Slot zu lernen (Stufe 0: der Bestandsslot ist der beste).
    # Anders als deviate/excursion braucht das KEIN Netz, wirkt also in beiden
    # Modi -- deshalb hier keine Modus-Warnung.
    if not (0.0 <= start_slot_random_p <= 1.0):
        raise SystemExit(
            f"❌ --start-slot-random-p muss in [0,1] liegen (0 = AUS), ist {start_slot_random_p}.")
    if not (0.0 <= return_order_random_p <= 1.0):
        raise SystemExit(
            f"❌ --return-order-random-p muss in [0,1] liegen (0 = AUS), ist {return_order_random_p}.")
    # Spiegelknopf (PREREG_tie_mirror.md): Rust setzt ihn NUR in
    # run_net_self_play (knob_registry.rs, MOSAIC_TIE_MIRROR_P) -- Warnung statt
    # SystemExit bei falschem Modus, wie bei tau/deviate. Ausserhalb [0,1] hart
    # ab: Rust wuerde still auf 0.0 zurueckfallen (tie_mirror.rs tie_mirror_p).
    if tie_mirror_p is not None and not (0.0 <= tie_mirror_p <= 1.0):
        raise SystemExit(f"❌ --tie-mirror-p muss in [0,1] liegen (0 = AUS), ist {tie_mirror_p}.")
    if tie_mirror_p and mode != "network":
        print(f"  ⚠️  --tie-mirror-p={tie_mirror_p} wirkt nur bei --mode network "
              f"(run_net_self_play) -- bei --mode {mode!r} ist es ein No-Op.")
    if excursion_reshuffle and not excursion_prob:
        print("  ℹ️  --excursion-reshuffle ohne --excursion-prob: es entsteht kein Ausflug, "
              "der Knopf hat nichts zu mischen (Record-Bytes unveraendert).")
    if excursion_kl_weight and not excursion_prob:
        print("  ℹ️  --excursion-kl-weight ohne --excursion-prob: es entsteht kein Ausflug, "
              "der Knopf gewichtet keinen Abzweig (Record-Bytes unveraendert).")
    # Doppelquelle: die drei Knoepfe gab es vor ihren Flags nur als Variable.
    # Wer das Flag setzt UND eine abweichende Variable aus Kette/Shell erbt,
    # haette zwei Quellen; das Manifest (`mosaic_env`) zeigte die geerbte, der
    # Worker faehrt das Flag. Darum Abbruch statt stiller Ueberschreibung.
    # Ohne Flag bleibt alles wie bisher (die geerbte Variable wirkt).
    for _flag, _env, _want in (
            ("--tie-mirror-p", "MOSAIC_TIE_MIRROR_P",
             None if tie_mirror_p is None else str(tie_mirror_p)),
            ("--label-rng-split", "MOSAIC_LABEL_RNG_SPLIT", "1" if label_rng_split else None),
            ("--excursion-reshuffle", "MOSAIC_EXCURSION_RESHUFFLE",
             "1" if excursion_reshuffle else None),
            ("--excursion-kl-weight", "MOSAIC_EXCURSION_KL_WEIGHT",
             "1" if excursion_kl_weight else None)):
        _have = os.environ.get(_env)
        if _want is not None and _have is not None and _have != _want:
            raise SystemExit(f"❌ {_flag} will {_env}={_want!r}, die Umgebung traegt schon "
                             f"{_have!r} (Doppelquelle: Variable aus Kette/Shell entfernen).")
    # Klasse W (PREREG_asymmetric_selfplay.md par.2/par.3a): Wuerfel-Kuppelplatten
    # auf einer Seite je Partie. Harte Fehler statt Warnung: eine W-Klasse, die
    # still als G-G laeuft, waere ein falsch etikettierter Korpus.
    if dome_dice_sims < 1:
        raise SystemExit(f"❌ --dome-dice-sims muss >= 1 sein, ist {dome_dice_sims}.")
    # par.5d (Eroeffnungs-Wuerfel): Bereich wie Rust (self_play.rs
    # parse_dome_dice_last_round), 4 = alle Plattenrunden (Bestand).
    if not (1 <= dome_dice_last_round <= 4):
        raise SystemExit(f"❌ --dome-dice-last-round muss 1..4 sein, ist {dome_dice_last_round}.")
    if dome_dice_last_round != 4 and not dome_dice:
        raise SystemExit(f"❌ --dome-dice-last-round={dome_dice_last_round} wirkt nur mit --dome-dice "
                         "(ohne Klasse W waere der Knopf still wirkungslos).")
    if dome_dice and mode != "network":
        raise SystemExit("❌ --dome-dice wirkt nur bei --mode network (die Platzsuche braucht das Netz).")
    # F8 (par.3a): Ausflug und Wuerfel nie zusammen -- ein Ausflug erbte die
    # Wuerfel-Seite nicht und liefe als G-G-Fortsetzung einer W-Partie weiter.
    # Rust lehnt dieselbe Kombination in run_net_self_play ab.
    if dome_dice and excursion_prob > 0:
        raise SystemExit(f"❌ --dome-dice und --excursion-prob={excursion_prob} schliessen sich aus "
                         "(F8, PREREG_asymmetric_selfplay.md par.3a): Ausfluege bleiben in der "
                         "G-G-Klasse value-excursion.")
    # Doppelquelle wie oben: der Worker setzt beide Variablen immer; eine
    # abweichende geerbte Variable wuerde still ueberschrieben.
    for _env, _want in (("MOSAIC_DOME_DICE", "1" if dome_dice else "0"),
                        ("MOSAIC_DOME_DICE_SIMS", str(dome_dice_sims)),
                        ("MOSAIC_DOME_DICE_LAST_ROUND", str(dome_dice_last_round))):
        _have = os.environ.get(_env)
        if _have is not None and _have != _want:
            raise SystemExit(f"❌ {_env}={_have!r} aus Kette/Shell widerspricht den Flags "
                             f"(--dome-dice/--dome-dice-sims -> {_want!r}); Variable entfernen.")
    # W, naechste Form (PREREG_asymmetric_selfplay.md par.5d3): Bereiche wie Rust
    # (self_play.rs dome_dice_place_eps [0, 1], dome_dice_prior_temp [0, 1000]); beide
    # wirken nur mit --dome-dice (sonst waeren sie still wirkungslos).
    if not (0.0 <= dome_dice_place_eps <= 1.0):
        raise SystemExit(f"❌ --dome-dice-place-eps muss in [0, 1] liegen, ist {dome_dice_place_eps}.")
    if not (0.0 <= dome_dice_prior_temp <= 1000.0):
        raise SystemExit(f"❌ --dome-dice-prior-temp muss in [0, 1000] liegen, ist {dome_dice_prior_temp}.")
    if (dome_dice_place_eps or dome_dice_prior_temp) and not dome_dice:
        raise SystemExit("❌ --dome-dice-place-eps/--dome-dice-prior-temp wirken nur mit --dome-dice.")
    for _env, _want in (("MOSAIC_DOME_DICE_PLACE_EPS", repr(float(dome_dice_place_eps))),
                        ("MOSAIC_DOME_DICE_PRIOR_TEMP", repr(float(dome_dice_prior_temp)))):
        _have = os.environ.get(_env)
        if _have is not None and _have != _want:
            raise SystemExit(f"❌ {_env}={_have!r} aus Kette/Shell widerspricht den Flags "
                             f"(--dome-dice-place-eps/--dome-dice-prior-temp -> {_want!r}); Variable entfernen.")
    # Klasse S (PREREG_asymmetric_selfplay.md par.3/par.3a): Stoerer auf einer
    # Seite je Partie. Harte Fehler wie bei W. Bereiche wie Rust
    # (self_play.rs parse_aggr_side_w/_lambda, net_mcts.rs set_aggression_params).
    if not (0.0 <= aggr_side_w <= 1.0):
        raise SystemExit(f"❌ --aggr-side-w muss in [0, 1] liegen, ist {aggr_side_w}.")
    if aggr_side_lambda is not None and not (0.0 <= aggr_side_lambda <= 5.0):
        raise SystemExit(f"❌ --aggr-side-lambda muss in [0, 5] liegen, ist {aggr_side_lambda}.")
    # Modus B (PREREG_asymmetric_selfplay.md par.5c): eps statt lambda/w. Bereich und
    # Ausschluss wie Rust (self_play.rs parse_aggr_side_eps, resolve_aggr_side_params).
    if aggr_side_eps is not None and not (0.0 <= aggr_side_eps <= 1.0):
        raise SystemExit(f"❌ --aggr-side-eps muss in [0, 1] liegen, ist {aggr_side_eps}.")
    if aggr_side_eps is not None and aggr_side_lambda is not None:
        raise SystemExit("❌ --aggr-side-eps (Modus B, lexikografisch an der Wurzel) und "
                         "--aggr-side-lambda (Blend am Blatt) schliessen sich aus (par.5c).")
    if aggr_side_eps is not None and aggr_side_w != 0.1:
        raise SystemExit(f"❌ --aggr-side-eps mischt nicht am Blatt; --aggr-side-w={aggr_side_w} "
                         "waere wirkungslos und ist verboten (par.5c).")
    if aggr_side and aggr_side_lambda is None and aggr_side_eps is None:
        raise SystemExit("❌ --aggr-side verlangt --aggr-side-lambda oder --aggr-side-eps (kein "
                         "Default: lambda ist die "
                         "Laufvariable des Pilots S4, PREREG_asymmetric_selfplay.md par.3a FS2).")
    if aggr_side and mode != "network":
        raise SystemExit("❌ --aggr-side wirkt nur bei --mode network (der Blend sitzt in der Netzsuche).")
    # Wie F8: ein Ausflug erbte die Stoerer-Seite nicht. Rust lehnt dieselbe
    # Kombination in run_net_self_play ab.
    if aggr_side and excursion_prob > 0:
        raise SystemExit(f"❌ --aggr-side und --excursion-prob={excursion_prob} schliessen sich aus "
                         "(wie F8, PREREG_asymmetric_selfplay.md par.3a): Ausfluege bleiben in der "
                         "G-G-Klasse value-excursion.")
    _aggr_lambda_want = None if aggr_side_lambda is None else repr(float(aggr_side_lambda))
    _aggr_eps_want = None if aggr_side_eps is None else repr(float(aggr_side_eps))
    # Modus B: der Worker entfernt W, eine geerbte Variable waere also eine
    # Doppelquelle (Rust lehnt ein gesetztes W in Modus B ab).
    _aggr_w_want = None if aggr_side_eps is not None else repr(float(aggr_side_w))
    for _env, _want in (("MOSAIC_AGGR_SIDE", "1" if aggr_side else "0"),
                        ("MOSAIC_AGGR_SIDE_W", _aggr_w_want),
                        ("MOSAIC_AGGR_SIDE_LAMBDA", _aggr_lambda_want),
                        ("MOSAIC_AGGR_SIDE_EPS", _aggr_eps_want)):
        _have = os.environ.get(_env)
        if _have is not None and _have != _want:
            raise SystemExit(f"❌ {_env}={_have!r} aus Kette/Shell widerspricht den Flags "
                             f"(--aggr-side/--aggr-side-w/--aggr-side-lambda/--aggr-side-eps "
                             f"-> {_want!r}); Variable entfernen.")
    # Stichentscheid der tau-Zugwahl (PREREG_asymmetric_selfplay.md par.5e1 Frage 3).
    # Bereich und Ausschluesse wie Rust (net_mcts.rs sanitize_tau_tiebreak_q,
    # self_play.rs tiebreak_side_conflict); harte Fehler wie bei W und S.
    if tau_tiebreak_q not in (0, 1, 2):
        raise SystemExit(f"❌ --tau-tiebreak-q muss 0, 1 oder 2 sein, ist {tau_tiebreak_q}.")
    if tau_tiebreak_q and not tau_argmax_from_move:
        print(f"  ⚠️  --tau-tiebreak-q={tau_tiebreak_q} wirkt nur im tau-Zweig "
              "(--tau-argmax-from-move > 0); ohne ihn wird gesampelt, der Knopf ist ein No-Op.")
    if tau_tiebreak_side:
        if mode != "network":
            raise SystemExit("❌ --tau-tiebreak-side wirkt nur bei --mode network.")
        # Ein Spec-Feld `tau_tiebreak_q` geht dem Flag vor (net_mcts.rs from_spec_file).
        _spec_q = 0
        if spec:
            try:
                with open(spec, encoding="utf-8") as _f:
                    _spec_q = int(json.load(_f).get("tau_tiebreak_q", 0) or 0)
            except (OSError, ValueError, TypeError):
                _spec_q = 0
        if not (_spec_q or tau_tiebreak_q):
            raise SystemExit("❌ --tau-tiebreak-side verlangt --tau-tiebreak-q 1 oder 2 (oder das "
                             "Spec-Feld tau_tiebreak_q); mit 0 waeren beide Seiten gleich (par.5e1).")
        if dome_dice or aggr_side:
            raise SystemExit("❌ --tau-tiebreak-side schliesst --dome-dice und --aggr-side aus "
                             "(par.5e1 misst G gegen G mit nur einem Unterschied).")
        if excursion_prob > 0:
            raise SystemExit(f"❌ --tau-tiebreak-side und --excursion-prob={excursion_prob} schliessen "
                             "sich aus (wie F8): ein Ausflug erbte die Seite nicht.")
    # Doppelquelle wie bei W und S: der Worker setzt beide Variablen immer.
    for _env, _want in (("MOSAIC_TAU_TIEBREAK_SIDE", "1" if tau_tiebreak_side else "0"),
                        ("MOSAIC_TAU_TIEBREAK_Q", str(int(tau_tiebreak_q)))):
        _have = os.environ.get(_env)
        if _have is not None and _have != _want:
            raise SystemExit(f"❌ {_env}={_have!r} aus Kette/Shell widerspricht den Flags "
                             f"(--tau-tiebreak-side/--tau-tiebreak-q -> {_want!r}); Variable entfernen.")
    # Exploiter-Gegner (PREREG_asymmetric_selfplay.md par.7, Bauplan
    # evaluations/exploiter_build_plan.md D5): Ausschluesse wie Rust
    # (self_play.rs opponent_conflict), harte Fehler VOR dem Lauf.
    if record_sides not in ("both", "primary", "opponent"):
        raise SystemExit(f"❌ --record-sides muss both, primary oder opponent sein, ist {record_sides!r}.")
    if opponent_sims is not None:
        if not opponent_model:
            raise SystemExit("❌ --opponent-sims verlangt --opponent-model (par.7c).")
        if opponent_sims < 1:
            raise SystemExit(f"❌ --opponent-sims muss >= 1 sein, ist {opponent_sims}.")
    if record_sides != "both" and not opponent_model:
        raise SystemExit(f"❌ --record-sides {record_sides} verlangt --opponent-model: ohne Gegner-Netz "
                         "gibt es keine Seiten zu filtern.")
    if opponent_model:
        if mode != "network":
            raise SystemExit("❌ --opponent-model wirkt nur bei --mode network.")
        if dome_dice or aggr_side or tau_tiebreak_side:
            raise SystemExit("❌ --opponent-model schliesst --dome-dice, --aggr-side und --tau-tiebreak-side "
                             "aus (die Exploiter-Partie hat genau einen Unterschied, das Netz).")
        if excursion_prob > 0:
            raise SystemExit(f"❌ --opponent-model und --excursion-prob={excursion_prob} schliessen sich "
                             "aus (wie F8): ein Ausflug erbte die Seite nicht.")
        if record_rtv:
            raise SystemExit("❌ --opponent-model und --rtv schliessen sich aus: das rtv-Label ist nicht "
                             "je Seite gebaut (Bauplan D5).")
        opponent_model = _resolve_model_path(opponent_model, "Gegner-Modell")
    # Doppelquelle: der Worker setzt beide Variablen immer.
    for _env, _want in (("MOSAIC_OPPONENT_MODEL", opponent_model or ""),
                        ("MOSAIC_RECORD_SIDES", record_sides),
                        ("MOSAIC_OPPONENT_SIMS", "" if opponent_sims is None else str(int(opponent_sims)))):
        _have = os.environ.get(_env)
        if _have is not None and _have != _want:
            raise SystemExit(f"❌ {_env}={_have!r} aus Kette/Shell widerspricht den Flags "
                             f"(--opponent-model/--record-sides/--opponent-sims -> {_want!r}); Variable entfernen.")
    # DAgger-Lehrer (PREREG_entity_search_generations.md par.6): Ausschluesse wie
    # Rust (self_play.rs teacher_conflict), harte Fehler VOR dem Lauf.
    if (label_spec or label_sims is not None) and not label_model:
        raise SystemExit("❌ --label-spec/--label-sims verlangen --label-model.")
    if label_sims is not None and label_sims < 1:
        raise SystemExit(f"❌ --label-sims muss >= 1 sein, ist {label_sims}.")
    if label_model:
        if mode != "network":
            raise SystemExit("❌ --label-model wirkt nur bei --mode network.")
        if opponent_model:
            raise SystemExit("❌ --label-model und --opponent-model schliessen sich aus.")
        if dome_dice or aggr_side:
            raise SystemExit("❌ --label-model schliesst --dome-dice und --aggr-side aus.")
        if excursion_prob > 0:
            raise SystemExit(f"❌ --label-model und --excursion-prob={excursion_prob} schliessen sich aus "
                             "(Ausflug mit Lehrer nicht gebaut).")
        if pcr_full_prob is not None:
            raise SystemExit("❌ --label-model und --pcr-full-prob schliessen sich aus.")
        label_model = _resolve_model_path(label_model, "Lehrer-Modell")
        if label_spec and not os.path.exists(label_spec):
            raise SystemExit(f"❌ --label-spec {label_spec!r} existiert nicht.")
    for _env, _want in (("MOSAIC_LABEL_MODEL", label_model or ""),
                        ("MOSAIC_LABEL_SPEC", label_spec or ""),
                        ("MOSAIC_LABEL_SIMS", "" if label_sims is None else str(int(label_sims)))):
        _have = os.environ.get(_env)
        if _have is not None and _have != _want:
            raise SystemExit(f"❌ {_env}={_have!r} aus Kette/Shell widerspricht den Flags "
                             f"(--label-model/--label-spec/--label-sims -> {_want!r}); Variable entfernen.")
    # Blatt-Stichprobe der Suche (PREREG_entity_value_metric_validation.md par.7f):
    # Bereich und Ausschluesse wie Rust (self_play.rs parse_leaf_sample_k,
    # leaf_sample_conflict). Das Ausspielen eines Blatts leitet keine Seite ab
    # (Gegner-Netz, Wuerfel, Stoerer, Stichentscheid) und ruft keinen Lehrer.
    if not (0 <= leaf_sample_k <= 1000):
        raise SystemExit(f"❌ --leaf-sample-k muss in 0..1000 liegen (0 = AUS), ist {leaf_sample_k}.")
    if leaf_sample_k:
        if mode != "network":
            raise SystemExit("❌ --leaf-sample-k wirkt nur bei --mode network (die Blaetter kommen aus der Netzsuche).")
        if opponent_model or dome_dice or aggr_side or tau_tiebreak_side or label_model:
            raise SystemExit("❌ --leaf-sample-k schliesst --opponent-model, --dome-dice, --aggr-side, "
                             "--tau-tiebreak-side und --label-model aus (par.7f): das Ausspielen erbte "
                             "die Seite bzw. den Lehrer nicht.")
    _have = os.environ.get("MOSAIC_LEAF_SAMPLE_K")
    if _have is not None and _have != str(int(leaf_sample_k)):
        raise SystemExit(f"❌ MOSAIC_LEAF_SAMPLE_K={_have!r} aus Kette/Shell widerspricht dem Flag "
                         f"(--leaf-sample-k -> {int(leaf_sample_k)!r}); Variable entfernen.")
    if mode not in ("mcts", "network"):
        raise SystemExit(f"❌ Unbekannter Modus: {mode}. Verwende 'mcts' oder 'network'.")
    if mode == "network" and not model:
        raise SystemExit(
            "❌ --mode network benötigt --model (z.B. alphazero_s100.onnx). "
            "Vorher 'export_onnx.py <version>' bzw. train.py ausführen."
        )
    if model:
        # --model gegen den models/-Ordner auflösen: der bloße Dateiname genügt
        # (z.B. "alphazero_s100.onnx"). Ein existierender expliziter Pfad bleibt.
        # Gilt jetzt auch für --mode mcts (siehe unten, Netz-Rundenübergangs-
        # Labels) -- nicht mehr nur für --mode network.
        model = _resolve_model_path(model, "Modell")

    import random as _random
    DATA_DIR.mkdir(parents=True, exist_ok=True)
    run_timestamp = datetime.now().strftime("%Y%m%d_%H%M%S")
    prefix = f"{version_name}{('_' + tag) if tag else ''}_{run_timestamp}"
    base_seed = seed if seed is not None else _random.randint(0, 2**31 - 1)
    chunk = max(1, chunk)
    per_file = max(1, per_file)

    # Rezept: Manifest-Block und Waechter (docs/working_rules.md). Ohne Rezept
    # ist `_recipe_block` None und hier passiert nichts.
    _recipe_block = None
    if recipe_info is not None:
        _recipe = recipe_info["recipe"]
        _recipe_block = manifest_block(_recipe, _recipe.path, recipe_info.get("class"),
                                       recipe_info.get("overrides"))
        _expected = expected_engine_config(_recipe, recipe_info.get("class"))
    # Die engine_config des MANIFESTS kommt IMMER aus einem Chunk-Prozess (2026-09-27): der
    # Elternprozess sieht die Knoepfe nicht, die erst der Worker aus Flags setzt
    # (tie_mirror_p, label_rng_split, ...), und haette sonst z.B. tie_mirror_p 0,0 gemeldet,
    # waehrend die Partien mit 0,5 liefen (Probelauf 2026-09-27).
    _worker_cfg = None
    if mode == "network":
        _worker_cfg = _probe_worker_engine_config(mode, model, {
                "pcr_full_prob": pcr_full_prob, "pcr_cheap_sims": pcr_cheap_sims,
                "tau_argmax_from_move": tau_argmax_from_move,
                "deviate_prob": deviate_prob, "deviate_candidates": deviate_candidates,
                "action_temp": action_temp, "excursion_prob": excursion_prob,
                "excursion_profile": excursion_profile,
                "start_slot_random_p": start_slot_random_p,
                "return_order_random_p": return_order_random_p,
                "tie_mirror_p": tie_mirror_p, "label_rng_split": label_rng_split,
                "excursion_reshuffle": excursion_reshuffle,
                "excursion_kl_weight": excursion_kl_weight,
                "dome_dice": dome_dice, "dome_dice_sims": dome_dice_sims,
                "dome_dice_last_round": dome_dice_last_round,
                "aggr_side": aggr_side, "aggr_side_w": aggr_side_w,
                "aggr_side_lambda": aggr_side_lambda,
                "aggr_side_eps": aggr_side_eps,
                "tau_tiebreak_side": tau_tiebreak_side, "tau_tiebreak_q": tau_tiebreak_q,
                "opponent_model": opponent_model, "record_sides": record_sides,
                "opponent_sims": opponent_sims,
                "dome_dice_place_eps": dome_dice_place_eps,
                "dome_dice_prior_temp": dome_dice_prior_temp,
                "label_model": label_model, "label_spec": label_spec,
                "label_sims": label_sims,
                "leaf_sample_k": leaf_sample_k,
            })
    if recipe_info is not None:
        if _expected:
            # VOR dem ersten Spiel und vor dem Manifest: ein abweichender Lauf
            # soll keine Spur in data/ hinterlassen.
            _deviations = check_engine_config(_worker_cfg or {}, _expected)
            if _deviations:
                raise SystemExit("❌ Rezept-Waechter: engine_config des Chunk-Prozesses weicht vom "
                                 "Rezept (expect_engine_config) ab -- Abbruch vor dem ersten Spiel:\n  - "
                                 + "\n  - ".join(_deviations))
            print(f"🛡️  Rezept-Waechter gruen: {len(_expected)} Knoepfe wie erwartet "
                  f"({', '.join(sorted(_expected))}).")
            _recipe_block["engine_config_check"] = {
                "expected": _expected, "deviations": [],
                "source": "Chunk-Prozess (_probe_worker_engine_config)",
            }

    _write_run_manifest(version_name, run_timestamp, {
        "mode": mode, "games": num_games, "sims": simulations, "version": version_name,
        "tag": tag, "threads": threads, "chunk": chunk, "seed": base_seed,
        "per_file": per_file, "model": model, "c_puct": c_puct,
        "add_root_noise": add_root_noise, "deterministic": deterministic,
        "record_rtv": record_rtv, "tau_argmax_from_move": tau_argmax_from_move,
        "heuristik_variante": heuristik_variante,
        # Diese vier standen bis 2026-08-30 NICHT im Manifest, obwohl sie den
        # erzeugten Korpus veraendern -- genau die Falle "ein fehlendes Flag
        # meldet sich nicht, es ist ein Default" (Nutzer-Regel: vor jeder
        # Auswertung die cli_args des eigenen Laufs gegen die Referenz diffen;
        # das geht nur, wenn sie drinstehen). `spec` traegt den Such-Knopf
        # (implicit_minimax_alpha), das pcr-Paar unterscheidet Sockel von
        # Schwarm (--value-only setzt pcr_full_prob=0.0), `seed_positions`
        # die kuratierten Startstellungen.
        "spec": spec, "pcr_full_prob": pcr_full_prob,
        "pcr_cheap_sims": pcr_cheap_sims, "seed_positions": seed_positions,
        # Weg C (par.9c): Erzeugungs-Parameter, kein Spielparameter -- gehoert
        # deshalb ins Lauf-Manifest und NICHT in models/<name>.spec.json.
        # Ohne diese zwei Felder waere ein fehlendes Flag ein stiller Default
        # (Nutzer-Regel: cli_args des eigenen Laufs gegen die Referenz diffen).
        "deviate_prob": deviate_prob,
        "deviate_candidates": deviate_candidates,
        # par.14 (Arme S2/S5): Erzeugungs-Parameter wie das deviate-Paar --
        # ohne dieses Feld waere ein fehlendes Flag ein stiller Default, und
        # S1/S3/S4 waeren im Nachhinein nicht von S2/S5 zu unterscheiden.
        "action_temp": action_temp,
        # Weg B (par.9f): Erzeugungs-Parameter, kein Spielparameter -- gehoert
        # ins Lauf-Manifest, nicht in models/<name>.spec.json, aus demselben
        # Grund wie das deviate-Paar oben.
        "excursion_prob": excursion_prob,
        "excursion_profile": excursion_profile,
        # par.9b: Erzeugungs-Parameter wie die Paare oben -- gehoert ins
        # Lauf-Manifest, nicht in models/<name>.spec.json. Ohne dieses Feld
        # waere ein fehlendes Flag ein stiller Default, und ein v29-Korpus
        # waere im Nachhinein nicht von einem v28-Korpus zu unterscheiden.
        "start_slot_random_p": start_slot_random_p,
        # par.11a: derselbe Grund wie eine Zeile hoeher. Der Knopf streut die
        # Rueckgabe-Reihenfolge und veraendert damit den KORPUS; ohne dieses Feld
        # waere ein gestreuter Korpus im Nachhinein nicht von einem ungestreuten zu
        # unterscheiden.
        "return_order_random_p": return_order_random_p,
        # Fahrplan 3e: Erzeugungs-Knoepfe wie die Zeile darueber. `None`/False
        # heisst "Flag nicht gesetzt" -- dann gilt, was die Umgebung traegt
        # (steht im Manifest unter `mosaic_env`).
        "tie_mirror_p": tie_mirror_p,
        "label_rng_split": label_rng_split,
        "excursion_reshuffle": excursion_reshuffle,
        "excursion_kl_weight": excursion_kl_weight,
        # Klasse W (PREREG_asymmetric_selfplay.md par.2): Erzeugungs-Knoepfe wie die
        # Zeilen darueber; die engine_config des Chunk-Prozesses meldet dazu
        # `dome_dice`, `dome_dice_sims`, `dome_dice_source_rule` und (par.3b) die
        # Baum-Regel `dome_dice_tree_rule`.
        "dome_dice": dome_dice,
        "dome_dice_sims": dome_dice_sims,
        # par.5d: letzte Wuerfelrunde (engine_config meldet `dome_dice_last_round`,
        # null ohne Klasse W).
        "dome_dice_last_round": dome_dice_last_round,
        # Klasse S (PREREG_asymmetric_selfplay.md par.3): die engine_config des
        # Chunk-Prozesses meldet dazu `aggr_side`, `aggr_side_w`,
        # `aggr_side_lambda` und `aggr_own_q_gap_n_min_rule`; Modus B (par.5c)
        # dazu `aggr_side_eps` und `aggr_side_mode`.
        "aggr_side": aggr_side,
        "aggr_side_w": aggr_side_w,
        "aggr_side_lambda": aggr_side_lambda,
        "aggr_side_eps": aggr_side_eps,
        # par.5e1 Frage 3: die engine_config des Chunk-Prozesses meldet dazu
        # `tau_tiebreak_side` und `tau_tiebreak_q` (Env-Wert; ein Spec-Feld geht vor).
        "tau_tiebreak_side": tau_tiebreak_side,
        "tau_tiebreak_q": tau_tiebreak_q,
        # Exploiter-Gegner (par.7): Pfad des zweiten Netzes (None = aus) und der
        # Seitenfilter; Pfad plus sha256 stehen zusaetzlich im Block
        # `opponent_model_file` (selfplay_manifest._file_block), die engine_config
        # des Chunk-Prozesses meldet `opponent_model` und `record_sides`.
        "opponent_model": opponent_model,
        "record_sides": record_sides,
        # par.7c: Sims der Gegner-Netz-Seite (None = --sims); engine_config meldet
        # `opponent_sims` (null = --sims).
        "opponent_sims": opponent_sims,
        # par.5d3: W, naechste Form; engine_config meldet `dome_dice_place_eps`,
        # `dome_dice_prior_temp` und die gueltige `dome_dice_source_rule`.
        "dome_dice_place_eps": dome_dice_place_eps,
        "dome_dice_prior_temp": dome_dice_prior_temp,
        # DAgger-Lehrer (PREREG_entity_search_generations.md par.6): Modell (None =
        # aus), Spec (None = Env-Default) und Sims (None = --sims); Pfad plus sha256
        # zusaetzlich in `label_model_file`/`label_spec_file`, die engine_config des
        # Chunk-Prozesses meldet `label_model`, `label_spec`, `label_sims`.
        "label_model": label_model,
        "label_spec": label_spec,
        "label_sims": label_sims,
        # par.7f: Blatt-Stichprobe (0 = aus); engine_config meldet `leaf_sample_k`.
        "leaf_sample_k": leaf_sample_k,
    }, recipe=_recipe_block, engine_config=_worker_cfg)

    # Nur der Rust-Aufruf unterscheidet sich je Modus; Fortschritt/Gruppierung/
    # Pickle teilen sich beide Pfade. MCTS = Heuristik-Suche; network = Netz-PUCT
    # (Priors vom Netz, Blatt immer per exaktem DFS-Solver), Policy-Target =
    # rohe Visit-Verteilung N/ΣN.
    has_model = bool(model)
    # DAgger: die Lehrer-Suchen laufen in derselben Partie, der Not-Deckel waechst mit.
    _timeout_sims = simulations + ((label_sims or simulations) if label_model else 0)
    timeout_secs = _chunk_timeout_secs(chunk, threads, _timeout_sims, has_model and mode == "mcts")
    # par.7f: jedes Blatt spielt nach der Hauptpartie im SELBEN Worker-Faden eine
    # weitere (Rest-)Partie; der Not-Deckel (hoechstens MAX_CHUNK_TIMEOUT_SECS)
    # waechst darum mit (1 + k). Der Herzschlag tickt in den Ausspielungen weiter
    # (gemeinsamer Zugzaehler), der primaere Kill-Trigger bleibt unberuehrt.
    if leaf_sample_k:
        timeout_secs *= 1 + leaf_sample_k
    # Task #85 (rtv-Ablation Phase 2): rtv wirkt nur, wenn ueberhaupt ein
    # Netz beteiligt ist (--mode network oder --mode mcts --model) -- ohne
    # Modell wurde rtv nie berechnet, das Flag ist dort ein No-Op.
    rtv_status = "an (--rtv)" if record_rtv else "AUS (Standard, Task #85)"
    _label_status = (f"{label_model} @{label_sims or simulations}, Spec {label_spec or 'Env-Default'}"
                     if label_model else "AUS (Standard)")
    # τ-Annealing (PREREG Messung 3): nur informativ, solange --deterministic
    # nicht gesetzt ist -- dieses Flag argmaxt ohnehin die GANZE Partie, der
    # Zug-Schwellenwert waere dann wirkungslos (net_drafting_policy prüft
    # `deterministic` zuerst).
    if deterministic:
        tau_status = "irrelevant (--deterministic argmaxt bereits die ganze Partie)"
    elif tau_argmax_from_move:
        tau_status = f"ab Zug {tau_argmax_from_move} ARGMAX (Messung 3)"
    else:
        tau_status = "AUS (Standard, τ=1/Sampling durchgehend)"
    # Weg C (par.9c): eine Zeile, damit im Log ablesbar ist, ob abgewichen wird.
    if deviate_prob:
        deviate_status = (f"p={deviate_prob} @ gemessene Verteilung (Runde x Index), "
                          f"{deviate_candidates} Kandidaten (par.9c/par.9h)")
    else:
        deviate_status = "AUS (Standard)"
    # par.14: die Temperatur wirkt nur im Sampling-Zweig -- argmax (ob per
    # --deterministic oder ab dem tau-Umschaltpunkt) haengt nicht von einer
    # monotonen Transformation der Gewichte ab.
    if not action_temp:
        action_temp_status = "AUS (Standard, τ=1 auf rohen Besuchen)"
    elif deterministic:
        action_temp_status = "irrelevant (--deterministic argmaxt bereits die ganze Partie)"
    else:
        form = ("Staffel T(n)=0,7/0,4/0,15 (par.14)" if action_temp == 1
                else "glatt T(n)=0,2..0,8 log ueber |Aktionen|, Anker 2 und 72 (par.14d/14g)")
        if tau_argmax_from_move:
            action_temp_status = (f"an: {form}, ab Zug {tau_argmax_from_move} "
                                  f"wirkungslos (argmax hat Vorrang)")
        else:
            action_temp_status = f"an: {form}"
    # Weg B (par.9f): eine Zeile, damit im Log ablesbar ist, ob ein Ausflug
    # entstehen kann (nur die Wahrscheinlichkeit -- OB tatsaechlich einer
    # entsteht, entscheidet das Bernoulli-Gate je Partie in Rust).
    if excursion_prob:
        excursion_status = (f"p={excursion_prob}, EINE erzwungene Abweichung am ersten "
                            f"Halbzug, danach argmax (par.9f)")
    else:
        excursion_status = "AUS (Standard)"
    # par.9b: eine Zeile, damit im Log ablesbar ist, ob gestreut wird (OB eine
    # einzelne Setzung gestreut wird, entscheidet das Bernoulli-Gate je Partie
    # und je Spieler in Rust).
    if start_slot_random_p:
        start_slot_status = (f"p={start_slot_random_p} je Spieler, Slot gleichverteilt, "
                             f"Record ohne Policy-Ziel (par.9b)")
    else:
        start_slot_status = "AUS (Standard)"
    dome_dice_status = (f"AN: eine Seite je Partie wuerfelt Platte/Tiefe/Rotation, Platzsuche "
                        f"{dome_dice_sims} Sims deterministisch, bis Runde {dome_dice_last_round} "
                        f"(Klasse W)" if dome_dice
                        else "AUS (Standard)")
    if not aggr_side:
        aggr_side_status = "AUS (Standard)"
    elif aggr_side_eps is not None:
        aggr_side_status = (f"AN: eine Seite je Partie stoert, Modus B lexikografisch an der Wurzel, "
                            f"eps {aggr_side_eps} (Klasse S, par.5c)")
    else:
        aggr_side_status = (f"AN: eine Seite je Partie stoert, w {aggr_side_w}, lambda {aggr_side_lambda} "
                            f"(Klasse S)")
    if mode == "network":
        print(f"🚀 Starte Netz-Self-Play (Rust): {num_games} Spiele | Modell {model} | "
              f"base_sims {simulations} | c_puct {c_puct} | "
              f"Root-Noise {'an' if add_root_noise else 'AUS'} | "
              f"Zugwahl {'ARGMAX (deterministisch)' if deterministic else 'Sampling (Standard)'} | "
              f"τ-Annealing {tau_status} | "
              f"Aktions-Temperatur {action_temp_status} | "
              f"Abweichung {deviate_status} | "
              f"Ausflug {excursion_status} | "
              f"Startslot-Streuung {start_slot_status} | "
              f"Wuerfel-Kuppelplatten {dome_dice_status} | "
              f"Stoerer {aggr_side_status} | "
              f"tau-Stichentscheid Modus {tau_tiebreak_q}"
              f"{' nur auf einer Seite je Partie' if tau_tiebreak_side else ''} | "
              f"Gegner-Netz {(opponent_model + ' auf einer Seite je Partie') if opponent_model else 'AUS (Standard)'}, Records {record_sides}"
              f"{f', Gegner-Sims {opponent_sims}' if opponent_sims is not None else ''} | "
              f"DAgger-Lehrer {_label_status} | "
              f"Blatt-Stichprobe {('k=' + str(leaf_sample_k) + ' je Partie -> data/leafsample/leafsample_*.pkl') if leaf_sample_k else 'AUS (Standard)'} | "
              f"rtv-Labels {rtv_status} | "
              f"Threads {threads or 'alle Kerne'} | Chunk {chunk} | {per_file} Spiele/Datei | "
              f"Chunk-Hänger-Timeout {timeout_secs}s")
    elif mode == "mcts" and model:
        # Heuristik entscheidet WEITERHIN ausschließlich über Züge -- optional
        # (Standard AUS, siehe --rtv) werden die vier Rundenübergänge
        # zusätzlich per Netz-Chance-Node-Sampling gelabelt
        # (round_transition_value, siehe round_transition_deep.rs). Kein
        # Vertrauen in die Netz-Suchqualität nötig, nur in dessen
        # Blattbewertung an den Übergängen. ~20s/Partie zusätzlich, wenn an
        # (Stand dieser Kalibrierung, siehe round_transition_deep.rs-Kommentar).
        print(f"🚀 Starte MCTS Self-Play (Rust) mit Netz-Rundenübergangs-Labels {rtv_status}: "
              f"{num_games} Spiele | "
              f"Modell {model} | Sims {simulations} | Threads {threads or 'alle Kerne'} | "
              f"Startslot-Streuung {start_slot_status} | "
              f"Chunk {chunk} | {per_file} Spiele/Datei | "
              f"Chunk-Hänger-Timeout {timeout_secs}s")
    else:
        print(f"🚀 Starte MCTS Self-Play (Rust): {num_games} Spiele "
              f"(Sims: {simulations} | Threads: {threads or 'alle Kerne'} | "
              f"Startslot-Streuung {start_slot_status} | "
              f"Chunk: {chunk} | {per_file} Spiele/Datei | Chunk-Hänger-Timeout {timeout_secs}s)")

    def make_chunk(n, chunk_idx, pos_offset=0):
        # Task #71: je Chunk-VERSUCH eigene Zwischendateien (chunk_idx macht
        # den Pfad pro Versuch eindeutig) -- Rust schreibt hier den
        # Einzelspiel-Flush (JSONL) + Herzschlag hinein, der Supervisor kann
        # sie bei einem Kill zur Wiederherstellung lesen (siehe unten).
        progress_path = DATA_DIR / f".progress_{prefix}_c{chunk_idx}.jsonl"
        heartbeat_path = DATA_DIR / f".heartbeat_{prefix}_c{chunk_idx}.json"
        raw = _run_chunk_supervised(
            mode, model, n, simulations, c_puct, base_seed + chunk_idx, threads,
            f"{prefix}_c{chunk_idx}", add_root_noise, deterministic, record_rtv, timeout_secs,
            progress_path, heartbeat_path, heuristik_variante,
            pcr_full_prob=pcr_full_prob, pcr_cheap_sims=pcr_cheap_sims,
            tau_argmax_from_move=tau_argmax_from_move,
            seed_positions=seed_positions, seed_positions_offset=pos_offset,
            spec=spec,
            deviate_prob=deviate_prob,
            deviate_candidates=deviate_candidates, action_temp=action_temp,
            excursion_prob=excursion_prob,
            excursion_profile=excursion_profile,
            start_slot_random_p=start_slot_random_p,
            return_order_random_p=return_order_random_p,
            tie_mirror_p=tie_mirror_p, label_rng_split=label_rng_split,
            excursion_reshuffle=excursion_reshuffle,
            excursion_kl_weight=excursion_kl_weight,
            dome_dice=dome_dice, dome_dice_sims=dome_dice_sims,
            dome_dice_last_round=dome_dice_last_round,
            aggr_side=aggr_side, aggr_side_w=aggr_side_w, aggr_side_lambda=aggr_side_lambda,
            aggr_side_eps=aggr_side_eps,
            tau_tiebreak_side=tau_tiebreak_side, tau_tiebreak_q=tau_tiebreak_q,
            opponent_model=opponent_model, record_sides=record_sides,
            opponent_sims=opponent_sims,
            dome_dice_place_eps=dome_dice_place_eps, dome_dice_prior_temp=dome_dice_prior_temp,
            label_model=label_model, label_spec=label_spec, label_sims=label_sims,
            leaf_sample_k=leaf_sample_k,
        )
        return raw, progress_path, heartbeat_path

    # WICHTIG: In Chunks generieren statt in EINEM riesigen Rust-Aufruf. Das gibt
    # laufenden Fortschritt + ETA und hält den Speicher klein (sonst lägen bei
    # z.B. 3000 Spielen mehrere GB JSON im RAM). Die .pkl-Granularität (per_file,
    # Standard 10 Spiele/Datei) ist davon ENTKOPPELT.
    #
    # Keep-Awake (siehe Modul-Kommentar oben) umspannt GENAU den lang laufenden
    # Teil -- ab hier bis zum Lauf-Ende, auch bei Fehlern/Abbruch (`finally`),
    # damit Windows-Standby diesen mehrstündigen Batch nicht mehr killt.
    _keep_system_awake()
    try:
        t_start = time.time()
        done = 0
        total_steps = 0
        chunk_idx = 0
        consecutive_failures = 0
        buffer: list[dict] = []      # akkumulierte Steps für die nächste .pkl
        buffer_games = 0             # Anzahl Spiele im Buffer

        def _absorb_games(games: list[list[dict]]) -> None:
            """Übernimmt bereits gruppierte Spiele (aus `raw` ODER aus einer
            geretteten JSONL) ins gemeinsame `buffer`/`done`/`total_steps`-
            Tracking und flusht bei Bedarf -- EIN Pfad für beide Quellen
            (Task #71), damit sich Erfolgs- und Recovery-Fall nicht
            auseinanderentwickeln."""
            nonlocal done, total_steps, buffer, buffer_games
            for game_steps in games:
                buffer.extend(game_steps)
                buffer_games += 1
                done += 1
                total_steps += len(game_steps)
                if buffer_games >= per_file:
                    _flush(buffer, version_name, tag, done)
                    buffer, buffer_games = [], 0

        while done < num_games:
            n = min(chunk, num_games - done)
            # Seeding: pos_offset=done haelt die Stellungs-Zuordnung global.
            raw, progress_path, heartbeat_path = make_chunk(n, chunk_idx, pos_offset=done)
            chunk_idx += 1  # Seed für den nächsten Versuch (auch bei Retry) ändert sich immer.
            if raw is None:
                # Chunk gehängt/getötet -- Task #71: statt den GESAMTEN Chunk zu
                # verwerfen, die bereits per Einzelspiel-Flush geschriebenen
                # Partien aus der JSONL retten und nur noch den fehlenden Rest
                # neu anfordern (nächste Schleifen-Iteration verkleinert `n`
                # automatisch über `num_games - done`).
                recovered = _recover_partial_progress(progress_path)
                _cleanup_progress_files(progress_path, heartbeat_path)
                if recovered:
                    print(f"  ♻️  {len(recovered)}/{n} Spiele aus dem unterbrochenen Chunk "
                          f"gerettet -- fordere nur den Rest neu an.")
                    _absorb_games(recovered)
                    consecutive_failures = 0  # echter Fortschritt zählt nicht als Fehlschlag
                    continue
                consecutive_failures += 1
                if consecutive_failures > MAX_CONSECUTIVE_CHUNK_FAILURES:
                    raise SystemExit(
                        f"❌ {MAX_CONSECUTIVE_CHUNK_FAILURES} Chunks in Folge gehängt/abgebrochen -- "
                        "wahrscheinlich ein systematisches Problem (Modell, Threads), kein Einzelfall-Hänger. Abbruch."
                    )
                continue  # gleiche Ziel-Spielezahl `n`, aber neuer Seed durch bumped chunk_idx
            consecutive_failures = 0
            # Erfolgreicher Chunk: `raw` enthält bereits ALLES -- die parallel
            # geschriebene JSONL wird nicht mehr gebraucht.
            _cleanup_progress_files(progress_path, heartbeat_path)
            steps = json.loads(raw)
            # run_net_self_play hängt ans JSON einen reinen Diagnose-Record an
            # (perspective_divergence_diagnostics, gleiches Muster wie
            # stage3_diagnostics in arena.py) -- der ist KEIN Spielschritt: er hat
            # kein "state"-Feld (MosaicDataset würde beim Training mit KeyError
            # crashen) und würde von _group_by_game als eigenes Pseudo-Spiel
            # gezählt (verfälscht `done` und das per_file-Chunking). Hier
            # rausfiltern, bevor gruppiert/gepickelt wird.
            steps = [s for s in steps if "perspective_divergence_diagnostics" not in s]
            # GPU-Inferenzpfad-Messung (PREREG §19): gleiches additives Muster --
            # `batcher_diagnostics` ist nur angehängt, wenn `MOSAIC_INTERLEAVE_
            # ENABLED=1` einen Sammel-Faden fuer dieses Netz registriert hat
            # (siehe self_play.rs::run_net_self_play), sonst fehlt der Record
            # komplett und diese Zeile ist ein No-Op. Ausgabe hier statt stillem
            # Verwerfen, weil die Abnahme-Messung genau diese Zahl braucht
            # ("berichte den TATSAECHLICH erreichten mittleren Batch").
            for s in steps:
                if s.get("batcher_diagnostics"):
                    print(f"  📊 [Batcher] batches={s.get('batches')} rows={s.get('rows')} "
                          f"mean_batch={s.get('mean_batch'):.2f} max_batch_seen={s.get('max_batch_seen')}")
            steps = [s for s in steps if "batcher_diagnostics" not in s]
            # Blatt-Stichprobe (par.7f): EIN Diagnoseobjekt je Chunk mit allen
            # Blatt-Records, nur bei --leaf-sample-k > 0 vorhanden. Kein
            # Spielschritt -- vor dem Gruppieren heraus, sonst zaehlte es als
            # Pseudo-Spiel und landete im Korpus.
            leaf_records = [r for s in steps if s.get("leaf_sample_records")
                            for r in s.get("records", [])]
            steps = [s for s in steps if "leaf_sample_records" not in s]

            # Chunk in Spiele aufteilen und je `per_file` Spiele eine .pkl schreiben.
            _absorb_games(_group_by_game(steps))
            if leaf_records:
                _flush_leaf_samples(leaf_records, version_name, tag, done)

            elapsed = time.time() - t_start
            rate = done / elapsed if elapsed > 0 else 0.0
            eta_min = (num_games - done) / rate / 60 if rate > 0 else 0.0
            print(f"  ⏳ {done}/{num_games} Spiele | {rate:.2f} Spiele/s | "
                  f"{total_steps} Züge | ETA {eta_min:.1f} min")

        if buffer:   # Rest (< per_file Spiele) sichern
            _flush(buffer, version_name, tag, done)

        _wanduhr = time.time() - t_start
        print(f"\n✅ Fertig: {num_games} Spiele, {total_steps} Züge nach {_wanduhr:.1f}s")
        # cpu_s: die Partien laufen in `mp.Process`-KINDERN, `time.process_time()`
        # misst aber nur diesen Prozess -- eine Zahl daraus waere um eine
        # Groessenordnung zu klein. `os.times()` fuehrt Kinderzeiten, auf Windows
        # aber als 0. Also nur eintragen, wo sie wirklich gemessen ist, sonst
        # None. Eine plausible falsche Zahl ist schlechter als eine fehlende.
        _t = os.times()
        _kinder = _t.children_user + _t.children_system
        _append_laufzeit(version_name, run_timestamp, {
            "wanduhr_s": round(_wanduhr, 1),
            "cpu_s": round(_kinder + _t.user + _t.system, 1) if _kinder > 0 else None,
            "cpu_s_hinweis": None if _kinder > 0 else
                "nicht gemessen: os.times() fuehrt auf dieser Plattform keine Kinderzeiten",
            "threads": threads,
            "s_je_partie": round(_wanduhr / max(1, done), 3),
            "partien": done,
            "zuege": total_steps,
        })
    finally:
        _allow_system_sleep()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Mosaic-AI Self-Play (Rust-Hybrid)")
    parser.add_argument("--mode", type=str, required=True, choices=["mcts", "network"],
                        help="'mcts' für Heuristik-MCTS, 'network' für AlphaZero-Netz-PUCT")
    parser.add_argument("--model", type=str, default=None,
                        help="ONNX-Modell (Pflicht bei --mode network; bei --mode mcts optional -- "
                             "aktiviert dann Netz-Rundenübergangs-Labels, Zugentscheidungen bleiben "
                             "heuristisch). Dateiname genügt — wird im models/-Ordner gesucht, "
                             "z.B. alphazero_s100.onnx (oder ein voller Pfad)")
    parser.add_argument("--c-puct", dest="c_puct", type=float, default=1.5,
                        help="PUCT-Explorationskonstante (nur --mode network)")
    parser.add_argument("--heuristik-variante", dest="heuristik_variante", type=str,
                        default="hv1",
                        # KEIN `choices=`. Die Verengung gehoert in die ENGINE, nicht in
                        # argparse: dieses Skript ist auch der Treiber, mit dem ein
                        # EINGEFRORENES Artefakt seine Golden Probe reproduziert
                        # (tools/verify_frozen_heuristic.py --venv ruft genau diese Datei
                        # mit dem Python UND dem Wheel des Artefakts). Ein hv2-Artefakt
                        # bringt ein Wheel mit, das seine Variante kann -- eine
                        # argparse-Schranke im Repo haette es trotzdem abgewiesen und dem
                        # Artefakt seinen staerksten Beleg genommen. Genau das ist am
                        # 2026-08-27 passiert. Wer entscheidet: das GELADENE Wheel.
                        #
                        # Deshalb steht hier auch die NAMENS-UEBERSETZUNG nicht (Umbenennung
                        # 2026-08-28, tools/frozen_name_dialect.py): welchen Dialekt ein
                        # Artefakt-Wheel spricht, weiss nur der Treiber, der es startet.
                        # Er uebersetzt und uebergibt hier den fertigen Namen.
                        help="Heuristik-Variante fuer den mcts-Modus. Seit dem 2026-08-26 "
                             "gibt es nur noch eine spielbare: hv1 (bis zur Umbenennung am "
                             "2026-08-28 hiess sie 'v1'). Der zweite Zweig ist aus dem "
                             "Quellstand entfernt (PREREG_heuristic_v2_long_rows.md par.19). "
                             "Die mit hv2 (frueher 'v2huelle') erzeugten Korpora liegen "
                             "unveraendert in data/, und das Erzeuger-Artefakt laeuft auf "
                             "seinem mitgelieferten Wheel weiter "
                             "(models/frozen_heuristics/hv2_generator/). "
                             "Das Flag BLEIBT, damit ein alter Kampagnen-Aufruf laut "
                             "scheitert statt still etwas anderes zu erzeugen.")
    parser.add_argument("--rtv", action="store_true",
                        help="Task #85 (rtv-Ablation Phase 2): das teure "
                             "round_transition_value-Sampling an den vier Rundenübergängen "
                             "(Netz-Chance-Node-Sampling, ~81%% der Self-Play-Kosten laut "
                             "Task #80/#81) REAKTIVIEREN. Standard: AUS -- die #84/#85-Gating-"
                             "Evidenz zeigt, dass rtv im aktuellen Setup keine messbare "
                             "Spielstärke beiträgt (v13_nortv_best schlägt Champion "
                             "v12b_lr_best 171:129), aber ~3x Durchsatz kostet. Nur bei "
                             "--mode network oder --mode mcts --model wirksam (ohne Modell "
                             "wurde rtv nie berechnet). bootstrap_value bleibt in jedem Fall "
                             "erhalten.")
    parser.add_argument("--games", type=int, default=100, help="Anzahl Spiele")
    parser.add_argument("--sims", type=int, default=100,
                        help="Basis-Simulationen pro Zug. Bei --mode mcts weiterhin dynamisch "
                             "skaliert (mehr Optionen -> mehr Sims). Bei --mode network seit "
                             "DECOUPLE_NET_SIMS_FROM_ACTIONS=true (2026-07-21) die TATSAECHLICHE, "
                             "unskalierte Sims-Zahl -- dort explizit --sims 400 verwenden (Nutzer-"
                             "Budget-Vorgabe, ersetzt das alte dynamic_sims-Hochskalieren eines "
                             "kleineren Basiswerts).")
    parser.add_argument("--version", type=str, required=True, help="Versionsname, z.B. v0")
    parser.add_argument("--tag", type=str, default=None,
                        help="Optionaler Tag für parallele Läufe (z.B. 'a', 'b')")
    parser.add_argument("--threads", type=int, default=8,
                        help="Rust-Worker-Threads (0 = alle Kerne, Standard jetzt 8 statt alle Kerne -- "
                             "reduziert die Wahrscheinlichkeit lastabhängiger Gamma-Pruning-Hänger, "
                             "siehe round_transition_deep.rs-Fund). Ersetzt das alte --terminals.")
    parser.add_argument("--chunk", type=int, default=10,
                        help="Spiele pro Rust-Aufruf (Fortschritts-Granularität + Speicherlimit). "
                             "Bewusst klein (Standard 10, vorher 50) seit round_transition_deep.rs: "
                             "Gamma-Pruning macht einzelne Partien teuer/variabel (~100s+ im Schnitt, "
                             "live beobachtete Nachzügler deutlich länger) -- ein 50er-Chunk lieferte "
                             "keinerlei Fortschrittsanzeige, bis ALLE 50 Partien durch waren.")
    parser.add_argument("--per-file", dest="per_file", type=int, default=10,
                        help="Spiele pro .pkl-Datei (Standard 10, entkoppelt von --chunk)")
    parser.add_argument("--seed", type=int, default=None,
                        help="Basis-Seed (für reproduzierbare Läufe). Standard: zufällig.")
    parser.add_argument("--seed-positions", dest="seed_positions", default=None,
                        help="JSONL kuratierter Startstellungen (PREREG_start_position_seeding.md); "
                             "nur --mode network.")
    parser.add_argument("--depth", type=int, default=0,
                        help="(Kompatibilität; ignoriert — Rust bewertet Blätter exakt per Tiling-Solver)")
    parser.add_argument("--pcr-full-prob", dest="pcr_full_prob", type=float, default=None,
                        help="Task #14 PCR: Anteil Voll-Suche pro Zug (z.B. 0.25); "
                             "None/weggelassen = AUS (Bestandsverhalten). Nur --mode network.")
    parser.add_argument("--value-only", dest="value_only", action="store_true",
                        help="v20-Zwei-Klassen-Schwarm: Partie liefert NUR Value-Material -- "
                             "jeder Zug laeuft mit dem --sims-Budget, alle Policy-Ziele werden "
                             "als ungueltig markiert (policy_target_valid=false). Aequivalent zu "
                             "--pcr-full-prob 0 --pcr-cheap-sims <--sims>; nicht mit "
                             "--pcr-full-prob kombinierbar. Nur --mode network.")
    parser.add_argument("--pcr-cheap-sims", dest="pcr_cheap_sims", type=int, default=150,
                        help="Task #14 PCR: Sim-Budget der Sparsuche (Default 150; "
                             "GUMBEL_TOP_M skaliert automatisch mit).")
    parser.add_argument("--no-root-noise", action="store_true",
                        help="Dirichlet-Wurzel-Rauschen abschalten (nur --mode network; Standard: an). "
                             "Diagnose-Flag fuer den Stufe-2-0:0-Test, siehe evaluations/stage2_investigation.md")
    parser.add_argument("--deterministic", action="store_true",
                        help="Immer den meistbesuchten Zug spielen statt visit-proportional zu sampeln "
                             "(nur --mode network; Standard: aus, also normales Sampling). Diagnose-Flag, "
                             "um rauschfreie Trajektorien wie in der Arena aufzuzeichnen -- siehe "
                             "evaluations/stage2_investigation.md. NICHT fuer reguläre Trainingsdaten-"
                             "Generierung gedacht (weniger Zustandsvielfalt).")
    parser.add_argument("--tau-argmax-from-move", dest="tau_argmax_from_move", type=int, default=0,
                        help="PREREG_search_path_remeasurements.md, Messung 3 (τ-Annealing): ab dem N-ten "
                             "Halbzug EINER Partie (1-basiert, beide Spieler zusammen gezählt) wird "
                             "statt visit-proportional zu sampeln der argmax der Besuchsverteilung "
                             "gespielt -- frühe Züge bleiben τ=1 (Sampling, Bestandsverhalten). "
                             "Vorab-Festlegung im PREREG: 30 (grob Runde 1+). Default 0 = AUS "
                             "(Bestandsverhalten, durchgehend Sampling). Setzt NUR "
                             "MOSAIC_TAU_ARGMAX_FROM_MOVE für den Rust-Aufruf, siehe net_mcts.rs. "
                             "Nur bei --mode network wirksam; Runde 5 bleibt davon unberührt "
                             "(Alpha-Beta-exakt, round5.rs).")
    parser.add_argument("--deviate-prob", dest="deviate_prob", type=float, default=0.0,
                        help="PREREG_start_position_seeding.md par.9c, Weg C (KataGo, Wu 2019, "
                             "Anhang D): Wahrscheinlichkeit je Partie, dass GENAU EIN "
                             "Drafting-Zug von dem abweicht, was die Suche gespielt haette. "
                             "WO abgewichen wird, ist kein Knopf: Runde und Index innerhalb "
                             "der Runde kommen aus der GEMESSENEN Verteilung (par.9h, fest in "
                             "self_play.rs). An dieser Stelle werden mehrere legale Aktionen "
                             "gleichverteilt gezogen, jede bekommt EINE Netzbewertung ihres "
                             "Folgezustands, die beste wird gespielt; danach laeuft die Partie "
                             "normal weiter. Es entsteht KEINE zweite Partie und kein zweiter "
                             "Datensatzstrom -- das Policy-Ziel des Records bleibt die "
                             "Besuchsverteilung der regulaeren Suche. KataGo faehrt 0.05. "
                             "Default 0.0 = AUS (Bestandsverhalten, bitidentisch: es wird keine "
                             "einzige zusaetzliche Zufallszahl gezogen). Setzt NUR "
                             "MOSAIC_DEVIATE_PROB fuer den Rust-Aufruf, siehe self_play.rs. "
                             "Nur bei --mode network wirksam.")
    parser.add_argument("--deviate-candidates", dest="deviate_candidates", type=int, default=6,
                        help="Weg C: wie viele legale Aktionen an der Abweichungsstelle "
                             "gleichverteilt gezogen werden (jede kostet EINE Netzbewertung). "
                             "KataGo zieht 3 bis 10; wir nehmen einen festen Wert, das spart "
                             "eine zweite Zufallsquelle und macht die Kosten je Abweichung "
                             "vorhersagbar. Muss >= 2 sein. Default 6. Setzt NUR "
                             "MOSAIC_DEVIATE_CANDIDATES.")
    parser.add_argument("--action-temp", dest="action_temp", type=int, default=0,
                        help="Arme S2/S5 (PREREG_v25_window.md par.14): aktionsabhaengige "
                             "Temperatur fuer die ZUGWAHL im Netz-Self-Play. 0 = aus "
                             "(Bestand: Zugwahl proportional zu den rohen Besuchszahlen, "
                             "bitidentisch), 1 = Staffel wie im Heuristik-Pfad (mehr als "
                             "50 gueltige Aktionen -> T 0,7; mehr als 15 -> 0,4; sonst 0,15), "
                             "2 = glatte Form (par.14d/14g): logarithmisch von T 0,2 bei 2 Aktionen "
                             "bis 0,8 bei 72, ausserhalb gekappt. In beiden Faellen werden die "
                             "Gewichte visits^(1/T); das Policy-ZIEL bleibt die "
                             "completed-Q-Verteilung. Setzt NUR MOSAIC_ACTION_TEMP.")
    parser.add_argument("--excursion-prob", dest="excursion_prob", type=float, default=0.0,
                        help="PREREG_start_position_seeding.md par.9f, Weg B (Ausflug): "
                             "Wahrscheinlichkeit je Partie, dass ueberhaupt ein Ausflug entsteht "
                             "-- eine ZWEITE, vollstaendige Partie ab einer per gewichtetem "
                             "Reservoir gezogenen Abzweigstelle (Gewicht = Rundenprofil * "
                             "Aktionszahl an diesem Halbzug). Die Hauptpartie laeuft von der "
                             "Abzweigstelle unbeirrt weiter; der Ausflug liefert eigene Records "
                             "mit eigener game_id (Suffix _x1) und kommt ZUSAETZLICH zur "
                             "Hauptpartie, nicht statt ihr. Default 0.0 = AUS (bitidentisch: es "
                             "wird keine einzige zusaetzliche Zufallszahl gezogen und kein "
                             "Zustand geklont). Setzt NUR MOSAIC_EXCURSION_PROB fuer den "
                             "Rust-Aufruf, siehe self_play.rs. Nur bei --mode network wirksam.")
    parser.add_argument("--excursion-profile", dest="excursion_profile", type=str, default=None,
                        help="Weg B: Rundenprofil der Abzweig-Gewichte, fuenf Kommazahlen "
                             "(Runde 1..5, z.B. '1,0.92,0.67,0.33,0'). Default None laesst "
                             "MOSAIC_EXCURSION_PROFILE UNGESETZT -- Rust faellt dann auf "
                             "envelope::ENVELOPE_PROFILE_DEFAULT zurueck (dieselbe Kurve, aus "
                             "der Verlaesslichkeit des Value-Kopfs je Runde hergeleitet, "
                             "PREREG_geometric_envelope.md par.8.5). EIGENER Knopf, gewichtet "
                             "NUR die Reservoir-Abzweigstelle, nicht Suche/Tiling wie "
                             "MOSAIC_ENVELOPE_PROFILE.")
    parser.add_argument("--start-slot-random-p", dest="start_slot_random_p", type=float, default=0.0,
                        help="PREREG_start_dome_choice.md par.9b / PREREG_v29_window.md par.6b "
                             "(Startkuppel-Streuung): Wahrscheinlichkeit JE PARTIE UND JE SPIELER "
                             "unabhaengig, dass der Slot der Startkuppel gleichverteilt aus den "
                             "freien Slots des 3x3-Rasters gezogen wird statt von der Handregel "
                             "gelegt; Platte und Rotation waehlt die Handregel weiter, nur in "
                             "diesem Slot. Zweck ist die ABDECKUNG des Zustandsraums, den ein "
                             "Gegner mit anderer Regel erzeugt -- nicht, einen besseren Slot zu "
                             "lernen (Stufe 0 hat gemessen: der Bestandsslot (0,0) ist der "
                             "beste). Der Start-Record einer gestreuten Setzung traegt "
                             "policy_target_valid=false und start_slot_randomized=true; die "
                             "Value-Labels bleiben gueltig, genau das ist der Zweck. Default 0.0 "
                             "= AUS (bitidentisch: keine zusaetzliche Zufallszahl, kein "
                             "zusaetzliches Record-Feld). Setzt NUR MOSAIC_START_SLOT_RANDOM_P "
                             "fuer den Rust-Aufruf, siehe self_play.rs. Wirkt in beiden Modi; "
                             "MOSAIC_START_SLOT_P0/P1 hat Vorrang, wenn gesetzt.")
    parser.add_argument("--return-order-random-p", dest="return_order_random_p", type=float,
                        default=0.0,
                        help="PREREG_dome_return_order.md par.11/par.11a/par.11b "
                             "(Rueckgabe-Streuung): "
                             "Wahrscheinlichkeit JE RUECKGABE mit mindestens DREI Restplatten "
                             "(par.11b: bei zwei laesst sich die Reihenfolge nicht gestalten) "
                             "und NUR IN DEN RUNDEN 1 BIS 4 (in Runde 5 folgt die Endwertung, "
                             "eine zurueckgelegte Platte kommt nie wieder an die Reihe), "
                             "dass deren Reihenfolge unter dem Kuppelstapel zufaellig gemischt "
                             "wird statt in Ziehreihenfolge zurueckzugehen. ACHTUNG: par.11b "
                             "will die Muenze EINMAL JE PARTIE (eine per Reservoir gezogene "
                             "Gelegenheit); gebaut ist bis auf Weiteres die Muenze je "
                             "Rueckgabe, die effektive Partie-Rate liegt also deutlich ueber p. "
                             "Gemischt wird der "
                             "GANZE Rest, auch bei langen Ziehserien -- der Deckel "
                             "RETURN_ORDER_MAX_PERMUTED gilt nur fuers Aufzaehlen von "
                             "Kandidaten, nicht fuer eine einzelne Zufallspermutation. Zweck ist "
                             "die VARIANZ im Korpus: heute ist die Reihenfolge konstant die "
                             "Ziehreihenfolge, deshalb hat das Netz nie gelernt, dass sie etwas "
                             "bedeutet, und ein A/B am fertigen Netz konnte nichts zeigen "
                             "(par.10, Henne-Ei). Anders als bei der Startkuppel bleibt "
                             "policy_target_valid GUELTIG -- zufaellig ist nur ein Nebenaspekt "
                             "desselben Zuges, und die Reihenfolge hat gar keine "
                             "Policy-Dimension. Der Record traegt return_order_randomized=true, "
                             "sobald die Muenze gefallen ist (auch wenn die Ziehung die "
                             "Ziehreihenfolge trifft). Default 0.0 = AUS (bitidentisch: keine "
                             "zusaetzliche Zufallszahl, kein zusaetzliches Record-Feld). Setzt "
                             "NUR MOSAIC_RETURN_ORDER_RANDOM_P fuer den Rust-Aufruf, siehe "
                             "self_play.rs. Der Zufall kommt aus dem je Entscheid ABGELEITETEN "
                             "Strom (derive_search_seed), nicht aus dem Partie-RNG -- dessen "
                             "Strom verschiebt sich dadurch nicht, der Lauf bleibt "
                             "seed-reproduzierbar.")
    parser.add_argument("--spec", type=str, default=None,
                        help="Such-Spec-Datei models/<name>.spec.json (Schema: "
                             "implicit_minimax_alpha, long_row_init_shaping_w, "
                             "heuristik_variante -- alle PFLICHT, unbekannte Felder sind ein "
                             "harter Fehler). EIN Spec fuer beide Seiten, weil im Self-Play "
                             "beide Seiten dasselbe Netz sind. Default None = "
                             "SearchConfig::from_env(), byte-identisches Bestandsverhalten. "
                             "Von PREREG_implicit_minimax_backup.md par.3a fuer den "
                             "Self-Play-Arm verlangt: der Knopf gehoert an den Lauf, nicht in "
                             "die Prozess-Umgebung. Nur --mode network.")
    parser.add_argument("--tie-mirror-p", dest="tie_mirror_p", type=float, default=None,
                        help="PREREG_tie_mirror.md (Spiegelknopf, Nutzer 2026-09-26: '50:50 "
                             "Aufteilung im self play'): Wahrscheinlichkeit JE PARTIE, dass die "
                             "deterministischen Gleichstandsregeln (Huellenwahl, Tiling-Zelle) "
                             "nach RECHTS kippen; die Muenze kommt aus dem Partie-Seed "
                             "(tie_mirror.rs), der Partie-RNG bleibt unberuehrt. Setzt NUR "
                             "MOSAIC_TIE_MIRROR_P fuer den Rust-Aufruf. Default None = Variable "
                             "UNBERUEHRT (Bestand: aus, ausser Kette/Shell setzt sie). Nur "
                             "--mode network (run_net_self_play).")
    parser.add_argument("--label-rng-split", dest="label_rng_split", action="store_true",
                        help="Code-Review 2026-09-26 #13: rtv- und Bootstrap-Labels ziehen aus "
                             "einem eigenen, aus dem Partie-Seed abgeleiteten Strom statt aus dem "
                             "Partie-RNG (self_play.rs label_rng). AENDERT Self-Play-Bytes. Setzt "
                             "MOSAIC_LABEL_RNG_SPLIT=1; ohne Flag bleibt die Variable unberuehrt.")
    parser.add_argument("--excursion-reshuffle", dest="excursion_reshuffle", action="store_true",
                        help="Code-Review 2026-09-26 #14: am Abzweig eines Ausflugs (Weg B, "
                             "--excursion-prob) mit dem Ausflug-RNG neu mischen, was KEINER der "
                             "beiden Spieler kennt (self_play.rs reshuffle_hidden_world_for_"
                             "excursion). Setzt MOSAIC_EXCURSION_RESHUFFLE=1; ohne Flag bleibt "
                             "die Variable unberuehrt.")
    parser.add_argument("--excursion-kl-weight", dest="excursion_kl_weight", action="store_true",
                        help="PREREG_targeted_branching.md par.7: der Ausflug (Weg B, "
                             "--excursion-prob) zieht seine Abzweigstelle mit Gewicht Rundenprofil "
                             "x Policy-Diskrepanz KL(completed-Q-Ziel || Prior) statt Rundenprofil x "
                             "Aktionszahl und schreibt `branch_kl` an den ersten Ausflug-Record. "
                             "Setzt MOSAIC_EXCURSION_KL_WEIGHT=1; ohne Flag bleibt die Variable "
                             "unberuehrt.")
    parser.add_argument("--dome-dice", dest="dome_dice", action="store_true",
                        help="PREREG_asymmetric_selfplay.md par.2/par.3a, Klasse W (Wuerfel-"
                             "Kuppelplatten): je Partie ist EINE Seite (Hash aus dem Partie-Seed) "
                             "die Wuerfel-Seite. Waehlt ihre normale Suche eine Plattenaktion, "
                             "wuerfelt die Engine Quelle, Platte bzw. Stapeltiefe (Deckel R2 7, R3 3) "
                             "und Rotation; den Platz sucht eine eigene deterministische Suche "
                             "(--dome-dice-sims). Die Teilschritte schreiben keine Records; neue "
                             "Record-Felder dome_dice_side, forced_domes_before, dice_trigger, "
                             "dome_dice_cost. Setzt MOSAIC_DOME_DICE=1 (ohne Flag 0). Nur --mode "
                             "network, nicht mit --excursion-prob > 0 (F8).")
    parser.add_argument("--dome-dice-sims", dest="dome_dice_sims", type=int, default=600,
                        help="Klasse W: Sim-Budget der Platzsuche des erzwungenen Plattenzugs "
                             "(Prereg par.2: 600). Setzt MOSAIC_DOME_DICE_SIMS; wirkt nur mit "
                             "--dome-dice.")
    parser.add_argument("--dome-dice-last-round", dest="dome_dice_last_round", type=int, default=4,
                        help="PREREG_asymmetric_selfplay.md par.5d (Eroeffnungs-Wuerfel): letzte "
                             "Runde 1..4, in der die Wuerfel-Seite wuerfelt; danach legt sie Platten "
                             "normal, auch im Suchbaum. Default 4 = alle Plattenrunden (Bestand). "
                             "Record-Feld dice_phase (Runde <= Grenze) auf jedem Record einer "
                             "W-Partie. Setzt MOSAIC_DOME_DICE_LAST_ROUND; nur mit --dome-dice "
                             "von 4 verschieden.")
    parser.add_argument("--dome-dice-place-eps", dest="dome_dice_place_eps", type=float, default=0.0,
                        help="PREREG_asymmetric_selfplay.md par.5d3 Punkt 1: Platzwahl der Wuerfel-Seite "
                             "mit eps-Spielraum; unter den besuchten Plaetzen mit Q >= Q_best - eps wird "
                             "gleichverteilt aus dem Wuerfelstrom gezogen. 0 = Bestand (Platz der Suche). "
                             "Record-Feld dice_place_eps_pick. Setzt MOSAIC_DOME_DICE_PLACE_EPS; nur mit "
                             "--dome-dice.")
    parser.add_argument("--dome-dice-prior-temp", dest="dome_dice_prior_temp", type=float, default=0.0,
                        help="PREREG_asymmetric_selfplay.md par.5d3 Punkt 2: Quellenregel prior_tempered, "
                             "die Wahl unter Auslageplaetzen und oberster Stapelplatte folgt "
                             "softmax(ln prior / T) des Netzes; im Suchbaum dieselbe Regel. 0 = Bestand "
                             "(gleichverteilt). Setzt MOSAIC_DOME_DICE_PRIOR_TEMP; nur mit --dome-dice.")
    parser.add_argument("--aggr-side", dest="aggr_side", action="store_true",
                        help="PREREG_asymmetric_selfplay.md par.3/par.3a, Klasse S (Stoerer): je "
                             "Partie ist EINE Seite der Stoerer (Hash aus dem Partie-Seed; mit "
                             "--dome-dice die Gegenseite der Wuerfel-Seite). Seine Drafting-Suche "
                             "mischt den Blattwert nur aus eigener Sicht (1-w)*wr + "
                             "w*clamp(pts - lambda*opp), die andere Seite bleibt beim reinen "
                             "Siegwert; Startsetzung und Tiling unvermischt. Record-Felder "
                             "aggr_side (jeder Record) und own_q_gap (Drafting-Records der "
                             "Stoerer-Seite). Setzt MOSAIC_AGGR_SIDE=1 (ohne Flag 0). Nur --mode "
                             "network, verlangt --aggr-side-lambda oder --aggr-side-eps, nicht mit "
                             "--excursion-prob > 0.")
    parser.add_argument("--aggr-side-w", dest="aggr_side_w", type=float, default=0.1,
                        help="Klasse S: Mischgewicht w des Stoerers in [0, 1] (FS2: fest 0,1). "
                             "Setzt MOSAIC_AGGR_SIDE_W; wirkt nur mit --aggr-side.")
    parser.add_argument("--aggr-side-lambda", dest="aggr_side_lambda", type=float, default=None,
                        help="Klasse S: Gegnerpunkte-Abzug lambda in [0, 5], PFLICHT mit "
                             "--aggr-side (kein Default, Pilot S4). Setzt "
                             "MOSAIC_AGGR_SIDE_LAMBDA; wirkt nur bei w > 0.")
    parser.add_argument("--aggr-side-eps", dest="aggr_side_eps", type=float, default=None,
                        help="Klasse S, Modus B (PREREG_asymmetric_selfplay.md par.5c): "
                             "lexikografischer Stoerer an der Wurzel. Budget eps in [0, 1] an "
                             "eigenem Siegwert; unter den Halving-Ueberlebenden mit Q_own >= "
                             "Q_best - eps spielt der Stoerer den Zug mit den wenigsten "
                             "prognostizierten Gegnerpunkten, ohne Blend am Blatt. Statt "
                             "--aggr-side-lambda (nicht zusammen; --aggr-side-w bleibt auf dem "
                             "Default). Setzt MOSAIC_AGGR_SIDE_EPS und entfernt "
                             "MOSAIC_AGGR_SIDE_W im Worker; wirkt nur mit --aggr-side.")
    parser.add_argument("--tau-tiebreak-q", dest="tau_tiebreak_q", type=int, default=0,
                        choices=(0, 1, 2),
                        help="PREREG_asymmetric_selfplay.md par.5e1: Stichentscheid der gespielten "
                             "Aktion im tau-Zweig (ab --tau-argmax-from-move). 0 = Bestand (argmax der "
                             "Besuche, Gleichstand erster Eintrag), 1 = Besuche, dann Q, 2 = hoechstes Q "
                             "unter den Halving-Ueberlebenden. Policy-Ziel unberuehrt. Setzt "
                             "MOSAIC_TAU_TIEBREAK_Q (Env-Default eines fehlenden Spec-Felds).")
    parser.add_argument("--opponent-model", dest="opponent_model", type=str, default=None,
                        help="PREREG_asymmetric_selfplay.md par.7 (Exploiter-Gegner): zweites ONNX-Netz. "
                             "Je Partie spielt EINE Seite (Hash aus dem Partie-Seed) mit diesem Netz, die "
                             "andere mit --model; jede Netzstelle nimmt das Netz ihrer Seite. Record-Felder "
                             "opponent_side und net_label. Nur --mode network; nicht mit --dome-dice, "
                             "--aggr-side, --tau-tiebreak-side, --excursion-prob > 0 oder --rtv. Setzt "
                             "MOSAIC_OPPONENT_MODEL (ohne Flag leer = aus, Bestand).")
    parser.add_argument("--record-sides", dest="record_sides", type=str, default="both",
                        choices=("both", "primary", "opponent"),
                        help="par.7: welche Seite Records schreibt (both = Bestand, primary = --model-Seite, "
                             "opponent = Seite des --opponent-model). Ungleich both nur mit --opponent-model. "
                             "Setzt MOSAIC_RECORD_SIDES.")
    parser.add_argument("--opponent-sims", dest="opponent_sims", type=int, default=None,
                        help="PREREG_asymmetric_selfplay.md par.7c: Sims ALLER Suchen der Gegner-Netz-Seite "
                             "(Drafting, Startsetzung, Platz-/Rueckgabesuchen; Runde 5 nach Spec). Ohne Flag "
                             "= --sims (Bestand, byte-gleich). Nur mit --opponent-model. Setzt "
                             "MOSAIC_OPPONENT_SIMS.")
    parser.add_argument("--label-model", dest="label_model", type=str, default=None,
                        help="DAgger-Lehrer (PREREG_entity_search_generations.md par.6): ONNX eines zweiten "
                             "Netzes. Der Schueler (--model) spielt jeden Zug unveraendert; an jeder "
                             "Drafting-Entscheidung (und der gesuchten Startsetzung) sucht der Lehrer "
                             "zusaetzlich auf dem exakten Partiezustand (eigener Zufallsstrom), der Record "
                             "traegt Lehrer-Policy, -root_q, -root_child_q und label_source. Wertziele und "
                             "Tiling bleiben die der Schueler-Partie. Nur --mode network; nicht mit "
                             "--opponent-model, --dome-dice, --aggr-side, --excursion-prob > 0, "
                             "--pcr-full-prob. Setzt MOSAIC_LABEL_MODEL (ohne Flag leer = aus).")
    parser.add_argument("--label-spec", dest="label_spec", type=str, default=None,
                        help="DAgger-Lehrer: Such-Spec des Lehrers (ohne Flag Env-Default wie --spec ohne "
                             "Wert). Nur mit --label-model. Setzt MOSAIC_LABEL_SPEC.")
    parser.add_argument("--label-sims", dest="label_sims", type=int, default=None,
                        help="DAgger-Lehrer: Sims der Lehrer-Suchen (ohne Flag = --sims). Nur mit "
                             "--label-model. Setzt MOSAIC_LABEL_SIMS.")
    parser.add_argument("--leaf-sample-k", dest="leaf_sample_k", type=int, default=0,
                        help="PREREG_entity_value_metric_validation.md par.7f: Blatt-Stichprobe der "
                             "Suche. Je Partie k Suchknoten (Reservoir ueber alle Drafting-Suchen), "
                             "jeder nach der Hauptpartie mit neu gemischter verdeckter Welt und den "
                             "Einstellungen der Hauptpartie ausgespielt; ein Record je Blatt nach "
                             "data/leafsample/leafsample_*.pkl, nie in den Korpus. 0 = AUS (Standard, "
                             "bitgleich). Nur --mode network. Setzt MOSAIC_LEAF_SAMPLE_K.")
    parser.add_argument("--tau-tiebreak-side", dest="tau_tiebreak_side", action="store_true",
                        help="PREREG_asymmetric_selfplay.md par.5e1 Frage 3: der Modus aus "
                             "--tau-tiebreak-q gilt je Partie nur fuer EINE Seite (Hash aus dem "
                             "Partie-Seed), die andere spielt Modus 0. Record-Feld tiebreak_side auf "
                             "jedem Record. Setzt MOSAIC_TAU_TIEBREAK_SIDE=1 (ohne Flag 0). Nur --mode "
                             "network, verlangt Modus 1 oder 2, nicht mit --dome-dice, --aggr-side oder "
                             "--excursion-prob > 0.")
    # Rezeptdatei: EIN zusaetzlicher Schritt statt `parser.parse_args()`. Ohne
    # --recipe ist `apply_to_parser` ein normaler parse_args (plus die zwei
    # Flags --recipe/--class), `_recipe_overrides` bleibt leer.
    try:
        args, _recipe_overrides = apply_to_parser(
            parser, None,
            _RECIPE_PRE["recipe"] if _RECIPE_PRE else None,
            _RECIPE_PRE["class"] if _RECIPE_PRE else None,
            tool="self_play")
    except RecipeError as e:
        parser.error(str(e))
    # `apply_to_parser` hebt `required` fuer Rezept-dests auf; ein Rezept mit
    # null (Platzhalter) darf daraus keinen Lauf ohne Pflichtwert machen.
    for _dest, _flag in (("mode", "--mode"), ("version", "--version")):
        if getattr(args, _dest) is None:
            parser.error(f"{_flag} fehlt (im Rezept null oder nicht gesetzt)")
    # Ein Rezeptlauf ohne Seed waere nicht reproduzierbar -- und im Entwurf
    # steht der Seed absichtlich als Platzhalter null. Ohne Rezept bleibt der
    # zufaellige Seed der Bestand.
    if _RECIPE_PRE and args.seed is None:
        parser.error("--seed fehlt: im Rezept ist der Seed null (Platzhalter) -- eintragen "
                     "oder --seed angeben (erscheint dann als Abweichung im Manifest)")

    if args.spec and args.mode != "network":
        raise SystemExit("❌ --spec: nur --mode network (die anderen Einstiege nehmen kein Spec).")
    if args.spec and not os.path.exists(args.spec):
        raise SystemExit(f"❌ --spec fehlt: {args.spec}")

    # --value-only (v20-Zwei-Klassen-Schwarm): expliziter Modus statt
    # Epsilon-Hack -- pcr_full_prob=0.0 heisst "kein Zug voll", das
    # --sims-Budget wird zum Cheap-Budget jedes Zugs.
    _resolved_pcr_full_prob = args.pcr_full_prob
    _resolved_pcr_cheap_sims = args.pcr_cheap_sims
    if args.value_only:
        if args.pcr_full_prob is not None:
            raise SystemExit("❌ --value-only und --pcr-full-prob schliessen sich aus.")
        if args.mode != "network":
            raise SystemExit("❌ --value-only ist nur mit --mode network sinnvoll.")
        _resolved_pcr_full_prob = 0.0
        _resolved_pcr_cheap_sims = args.sims

    if args.seed_positions and args.mode != "network":
        raise SystemExit("❌ --seed-positions: nur --mode network.")
    if args.seed_positions and not os.path.exists(args.seed_positions):
        raise SystemExit(f"❌ --seed-positions fehlt: {args.seed_positions}")

    generate_data(
        mode=args.mode,
        num_games=args.games,
        simulations=args.sims,
        version_name=args.version,
        tag=args.tag,
        threads=args.threads,
        chunk=args.chunk,
        seed=args.seed,
        per_file=args.per_file,
        model=args.model,
        c_puct=args.c_puct,
        add_root_noise=not args.no_root_noise,
        deterministic=args.deterministic,
        record_rtv=args.rtv,
        pcr_full_prob=_resolved_pcr_full_prob,
        pcr_cheap_sims=_resolved_pcr_cheap_sims,
        tau_argmax_from_move=args.tau_argmax_from_move,
        seed_positions=args.seed_positions,
        heuristik_variante=args.heuristik_variante,
        spec=args.spec,
        deviate_prob=args.deviate_prob,
        deviate_candidates=args.deviate_candidates,
        action_temp=args.action_temp,
        excursion_prob=args.excursion_prob,
        excursion_profile=args.excursion_profile,
        start_slot_random_p=args.start_slot_random_p,
        return_order_random_p=args.return_order_random_p,
        tie_mirror_p=args.tie_mirror_p,
        label_rng_split=args.label_rng_split,
        excursion_reshuffle=args.excursion_reshuffle,
        excursion_kl_weight=args.excursion_kl_weight,
        dome_dice=args.dome_dice,
        dome_dice_sims=args.dome_dice_sims,
        dome_dice_last_round=args.dome_dice_last_round,
        aggr_side=args.aggr_side,
        aggr_side_w=args.aggr_side_w,
        aggr_side_lambda=args.aggr_side_lambda,
        aggr_side_eps=args.aggr_side_eps,
        tau_tiebreak_side=args.tau_tiebreak_side,
        tau_tiebreak_q=args.tau_tiebreak_q,
        opponent_model=args.opponent_model,
        record_sides=args.record_sides,
        opponent_sims=args.opponent_sims,
        dome_dice_place_eps=args.dome_dice_place_eps,
        dome_dice_prior_temp=args.dome_dice_prior_temp,
        label_model=args.label_model,
        label_spec=args.label_spec,
        label_sims=args.label_sims,
        leaf_sample_k=args.leaf_sample_k,
        recipe_info=(None if _RECIPE_PRE is None else
                     {"recipe": _RECIPE_PRE["recipe"], "class": _RECIPE_PRE["class"],
                      "overrides": _recipe_overrides}),
    )
