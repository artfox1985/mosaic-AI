# -*- coding: utf-8 -*-
"""Versionierte Merkmalsformel je Netz ("Formel 2", PREREG_entity_net_tiling.md par.4i-h-11, "Bauplan Formel 2").

Spiegel von `engine/src/feature_formula.rs`. Formel 1 ist der Bestand. Formel 2 aendert genau zwei Eingabestellen:
(B1) Flach-Abschnitt 11 und Planes-Kanal 76 rechnen mit `provocation::still_reachable_colors` statt
`remaining_colors`; (B2) der Sichtwert P.14 (`tiled_max_row`) ist ausserhalb des Tilings -1. Gebaut wird beides in
Rust (`state_features_from_json` / `state_planes_from_json` mit `formula=2`); der Python-Zwilling kennt Formel 2
nicht, darum nur mit `MOSAIC_FEATURES_FROM_RUST=1`.

Der Knopf `MOSAIC_FEATURE_FORMULA` (Default 1, erlaubt 1 und 2) steht in BEIDEN Cache-Schluesseln
(`formula_cache_suffix`, unter Formel 1 leer, also byte-gleiche Schluessel) und kommt aus der Umgebung, nie als
Parameter (`tools/tests/test_cache_key_knobs_are_env_coupled.py`). `config.FEATURE_FORMULA_VERSION` bleibt: sie
haengt unbedingt an und wuerde jeden Bestands-Cache entwerten.

Traeger je Netz: ein Marker-Puffer im state_dict (Muster `entity_row_info.ROW_INFO_MARKER_KEY`); der ONNX-Export
schreibt daraus `mosaic.feature_formula` = `2` in die metadata_props (Leser: `engine/src/feature_formula.rs`).

Importiert nichts aus `neural_net` (das importiert dieses Modul). Bezeichner englisch, Inhaltssprache deutsch."""
from __future__ import annotations

import os

KNOB = "MOSAIC_FEATURE_FORMULA"
ALLOWED = ("1", "2")
META_KEY = "mosaic.feature_formula"          # ONNX metadata_props, Lesestelle engine/src/feature_formula.rs
META_VALUE = "2"
MARKER_KEY = "feature_formula_marker"        # Puffer im state_dict (Muster ROW_INFO_MARKER_KEY)
CACHE_SUFFIX = "+ff2"


def _raw() -> str:
    return (os.environ.get("MOSAIC_FEATURE_FORMULA") or "1").strip()


def feature_formula() -> int:
    """Formel aus der Umgebung: 1 (Default) oder 2. Ein anderer Wert ist ein Fehler, kein stiller Rueckfall."""
    raw = _raw()
    if raw not in ALLOWED:
        raise ValueError(f"{KNOB}={raw!r} unbekannt (erlaubt: {', '.join(ALLOWED)})")
    return int(raw)


def formula_cache_suffix() -> str:
    """Zusatz fuer BEIDE Cache-Schluessel: leer unter Formel 1 (Schluessel byte-gleich), sonst `+ff2`."""
    return CACHE_SUFFIX if feature_formula() == 2 else ""


def formula_kwargs() -> dict:
    """Zusatzargumente fuer die pyo3-Exporte: unter Formel 1 leer (Aufruf unveraendert), sonst `formula=2`."""
    return {"formula": 2} if feature_formula() == 2 else {}


def feature_formula_config_error(features_from_rust: bool | None = None, towers: bool = False) -> str | None:
    """Vorab-Pruefung fuer train.py (VOR dem Datenaufbau). `None` = in Ordnung.

    Formel 2 braucht den Rust-Bauer (`MOSAIC_FEATURES_FROM_RUST=1`): der Python-Zwilling LIEST `col_f_max` und
    `cell_reachable_mask` aus dem Record und kennt Formel 2 nicht. Die Tuerme-Bauform ist nicht vorgesehen (der
    Export schreibt die Kennung nur am gemeinsamen Netz)."""
    raw = _raw()
    if raw not in ALLOWED:
        return f"{KNOB}={raw!r} unbekannt (erlaubt: {', '.join(ALLOWED)})."
    if raw == "1":
        return None
    if features_from_rust is None:
        features_from_rust = os.environ.get("MOSAIC_FEATURES_FROM_RUST") == "1"
    if not features_from_rust:
        return (f"{KNOB}=2 gilt nur mit MOSAIC_FEATURES_FROM_RUST=1 (der Python-Zwilling kennt Formel 2 nicht; "
                f"er liest col_f_max/cell_reachable_mask aus dem Record).")
    if towers:
        return f"{KNOB}=2 ist mit der Tuerme-Bauform (--entity-architecture towers) nicht vorgesehen."
    return None


def check_python_twin_allowed() -> None:
    """Der Python-Zwilling baut nur Formel 1; unter Formel 2 ohne Rust-Bauer ein lauter Fehler statt Formel-1-Daten."""
    if feature_formula() == 2:
        raise RuntimeError(f"{KNOB}=2 braucht MOSAIC_FEATURES_FROM_RUST=1 (Python-Zwilling kennt nur Formel 1)")


def is_formula2_state(state: dict) -> bool:
    """True fuer Checkpoints eines Netzes mit Formel 2 (Marker-Puffer im state_dict)."""
    return MARKER_KEY in state


def mark_model(model) -> None:
    """Haengt den Marker-Puffer an ein Modell (ohne Zufallszug, persistent) und merkt die Formel als Attribut.
    Idempotent. Der Export liest das Attribut (`model_formula`)."""
    if MARKER_KEY not in dict(model.named_buffers()):
        import torch
        model.register_buffer(MARKER_KEY, torch.ones(1))
    model.feature_formula = 2


def apply_marker_from_state(model, state: dict) -> bool:
    """Exporte und Auswertungswerkzeuge: traegt das state_dict den Marker, bekommt das frisch gebaute Modell ihn
    auch (sonst meldete `load_state_checked` einen unerwarteten Schluessel). Gibt zurueck, ob markiert wurde."""
    if not is_formula2_state(state):
        return False
    mark_model(model)
    return True


def model_formula(model) -> int:
    """Formel eines Modells: 2, wenn es den Marker-Puffer traegt (auch als Untermodul, etwa hinter dem
    Tiling-Modul-Mantel des Exports), sonst 1."""
    names = (n for n, _ in model.named_buffers())
    return 2 if any(n == MARKER_KEY or n.endswith("." + MARKER_KEY) for n in names) else 1


def formula_warmstart(old_state: dict, formula: int) -> str | None:
    """Warmstart (`--load`) fuer train.py. Formel-2-Training von einem Formel-1-Checkpoint: erlaubt (gleiche Breite,
    gleiche Gewichtsformen), Meldung. Formel-1-Training von einem Formel-2-Checkpoint: ValueError (das Netz hat
    Formel 2 gelernt und wuerde mit Formel-1-Eingaben weitertrainiert). Sonst None."""
    if is_formula2_state(old_state) and formula != 2:
        raise ValueError(f"der Start-Checkpoint traegt Formel 2 (Marker {MARKER_KEY}); ein Formel-1-Training "
                         f"({KNOB}=1) davon waere ein stiller Wechsel der Eingabe")
    if formula == 2 and not is_formula2_state(old_state):
        return "   ↔ Warmstart von einem Formel-1-Checkpoint in ein Formel-2-Training (gleiche Breite, erlaubt)"
    return None
