# -*- coding: utf-8 -*-
"""Lauf-Manifest des Self-Play (#64 Teil 1, Phase 2a, 2026-07-22).

Herausgeloest aus `self_play.py` am 2026-08-25: die Datei lag bereits ueber
der 40-KB-Modularitaetsschwelle, und der Laufzeit-Nachtrag haette sie weiter
wachsen lassen. Symmetrisch zu `train_manifest.py`, das dieselbe Rolle fuer
das Training spielt.

Ein Self-Play-Lauf soll rueckwirkend rekonstruierbar sein: welche CLI-Args,
welcher Rust-Commit-Stand, welche aktiven Suchkonstanten haben DIESE Daten
erzeugt -- ohne den Rust-Quellcode zum jeweiligen Stand extra auschecken zu
muessen. Alles hier best-effort (git/engine_config_json koennen fehlen, z.B.
in einem isolierten Wheel-Export ohne .git oder mit altem Wheel ohne die neue
pyo3-Funktion) -- ein Manifest-Fehler darf den eigentlichen Self-Play-Lauf NIE
verhindern.
"""
import hashlib
import json
from pathlib import Path

from config import BASE_DIR, DATA_DIR
from tools.recipe_config import mosaic_env_snapshot

def _git_commit_hash() -> str | None:
    """Best-effort HEAD-Commit-Hash. None, wenn nicht ermittelbar."""
    import subprocess
    try:
        out = subprocess.run(
            ["git", "rev-parse", "HEAD"], cwd=str(BASE_DIR),
            capture_output=True, text=True, timeout=5, check=True,
        )
        return out.stdout.strip()
    except Exception:
        return None


def _git_is_dirty() -> bool | None:
    """Best-effort: gibt es uncommittete Änderungen im Arbeitsbaum? None,
    wenn nicht ermittelbar -- wichtig fürs Manifest, sonst sieht ein Lauf
    gegen einen unsauberen Stand fälschlich wie ein sauberer Commit aus."""
    import subprocess
    try:
        out = subprocess.run(
            ["git", "status", "--porcelain"], cwd=str(BASE_DIR),
            capture_output=True, text=True, timeout=5, check=True,
        )
        return bool(out.stdout.strip())
    except Exception:
        return None


def _engine_config() -> dict:
    """Aktive Rust-Suchkonstanten, siehe `mosaic_rust.engine_config_json`
    (lib.rs). Best-effort: ein altes Wheel ohne diese Funktion (AttributeError)
    darf das Manifest nicht verhindern, nur diesen Teil leer/fehlerhaft lassen."""
    try:
        import mosaic_rust as _mr
        return json.loads(_mr.engine_config_json())
    except Exception as e:
        return {"_error": f"engine_config_json nicht verfügbar: {e!r}"}


def _spec_block(spec_path) -> dict | None:
    """Pfad, sha256 und INHALT der Spec-Datei, mit der der Lauf gefahren ist.

    Anlass (STATUS 6 Punkt 7, geprueft 2026-09-13; Nutzer-Auftrag 2026-09-25):
    `engine_config` meldet fuer die Spec-Felder `envelope_search_c`,
    `envelope_projection_mode`, `envelope_hull_form`, `special_row6_w` und
    `return_order_mode` den ENV-Default, nicht den wirksamen Spec-Wert -- die
    Spec wird je Seite in der Spielschleife geladen, `engine_config_json` sieht
    davon nichts. Am 2026-09-23 hat genau das eine falsche Aufzaehlung in
    `PREREG_v32_window.md` par.6 erzeugt ("alles uebrige 0", die Datei trug
    `envelope_search_c 1,0`).

    Bisher stand im Manifest nur der PFAD. Eine Datei unter demselben Namen
    kann sich aendern; der sha256 haelt fest, WELCHE es war, und der Inhalt
    macht die Frage "mit welchen Knoepfen lief das?" ohne die Datei
    beantwortbar. Ab v33 laufen zwei Klassen mit verschiedenen Specs
    (`PREREG_geometric_envelope.md` par.14d); das Manifest ist dann die Stelle,
    an der man sie auseinanderhaelt.

    Additiv und best-effort wie der Rest dieser Datei: `engine_config` bleibt
    unveraendert, damit alte und neue Manifeste diffbar bleiben, und ein
    Lesefehler landet als `_error` im Block statt den Lauf zu stoppen.
    """
    if not spec_path:
        return None
    path = Path(spec_path)
    if not path.is_absolute() and not path.exists():
        path = BASE_DIR / path
    try:
        raw = path.read_bytes()
        return {
            "path": str(spec_path),
            "sha256": hashlib.sha256(raw).hexdigest(),
            "content": json.loads(raw.decode("utf-8")),
        }
    except Exception as e:
        return {"path": str(spec_path), "_error": repr(e)}


def _file_block(file_path) -> dict | None:
    """Pfad und sha256 einer Modelldatei (Exploiter-Gegner,
    PREREG_asymmetric_selfplay.md par.7): das zweite Netz eines Laufs soll nicht
    nur am Namen haengen -- `_brierbest` und finales Modell eines Arms koennen
    beide existieren, und ein Name kann neu belegt werden. Best-effort wie
    `_spec_block`: ein Lesefehler landet als `_error` im Block."""
    if not file_path:
        return None
    path = Path(file_path)
    if not path.is_absolute() and not path.exists():
        path = BASE_DIR / path
    try:
        return {"path": str(file_path), "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}
    except Exception as e:
        return {"path": str(file_path), "_error": repr(e)}


def _write_run_manifest(version_name: str, run_timestamp: str, cli_args: dict,
                        recipe: dict | None = None, engine_config: dict | None = None) -> None:
    """Schreibt `data/manifest_<version>_<timestamp>.json` neben die
    generierten .pkl-Dateien.

    Rezeptdatei (docs/working_rules.md "Rezeptdatei statt langer Flag-Listen"),
    beide Felder ADDITIV hinter den bisherigen:
    * `recipe`: der Block aus `tools/recipe_config.manifest_block` (Pfad,
      sha256, Klasse, voller Inhalt, Kommandozeilen-Abweichungen), None ohne
      Rezept -- wie `spec_file` ohne Spec.
    * `mosaic_env`: IMMER, alle `MOSAIC_*` des Elternprozesses zum
      Schreibzeitpunkt (Rezept, Kette, Shell). NICHT darin: was erst der Worker
      aus Flags setzt (`_worker_run_chunk`); das steht in `cli_args`."""
    manifest = {
        "version": version_name,
        "run_timestamp": run_timestamp,
        "cli_args": cli_args,
        "git_commit": _git_commit_hash(),
        "git_dirty": _git_is_dirty(),
        # `engine_config` = Sicht eines CHUNK-Prozesses (dort wird gespielt), wenn der Aufrufer sie
        # mitgibt; `engine_config_parent` = Sicht des Elternprozesses (fehlen dort Knoepfe, die erst
        # der Worker aus Flags setzt). Ohne Chunk-Sicht (Heuristik-Modus) bleibt es beim Bestand.
        "engine_config": engine_config if engine_config is not None else _engine_config(),
        "engine_config_parent": _engine_config() if engine_config is not None else None,
        "spec_file": _spec_block(cli_args.get("spec")),
        # par.7: Identitaet des Gegner-Netzes (None ohne --opponent-model).
        "opponent_model_file": _file_block(cli_args.get("opponent_model")),
        # DAgger-Lehrer (PREREG_entity_search_generations.md par.6): Identitaet von
        # Lehrer-Modell und Lehrer-Spec (None ohne --label-model). Additiv.
        "label_model_file": _file_block(cli_args.get("label_model")),
        "label_spec_file": _spec_block(cli_args.get("label_spec")),
        "recipe": recipe,
        "mosaic_env": mosaic_env_snapshot(),
    }
    path = DATA_DIR / f"manifest_{version_name}_{run_timestamp}.json"
    try:
        with open(path, "w", encoding="utf-8") as f:
            json.dump(manifest, f, indent=2, ensure_ascii=False)
        print(f"📝 Lauf-Manifest geschrieben: '{path}'")
    except Exception as e:
        print(f"  ⚠️  Manifest konnte nicht geschrieben werden ({e!r}) -- Self-Play läuft trotzdem weiter.")


def _append_laufzeit(version_name: str, run_timestamp: str, laufzeit: dict) -> None:
    """Traegt den `laufzeit`-Block NACHTRAEGLICH ins Lauf-Manifest ein.

    CLAUDE.md, Nutzer-Anweisung 2026-08-25: jeder Messlauf schreibt seine Dauer
    in SEIN EIGENES Artefakt -- nicht (nur) nach STATUS.md, das regelmaessig
    gekuerzt wird. Bis 2026-08-25 hielt das Manifest nur `run_timestamp`, also
    den START; die Dauer stand allein auf stdout und war nach dem Lauf
    verloren. `threads` gehoert laut Regel ausdruecklich dazu, weil dieselbe
    Zahl in verschiedenen Einstiegen Verschiedenes bedeutet (0 = alle Kerne,
    1 = sequenziell).

    Bewusst NACHTRAEGLICH und nicht als zweite Datei: das Manifest bleibt der
    eine Ort, an dem der Lauf beschrieben ist. Faellt der Lauf vorher um, fehlt
    der Block -- und genau das ist dann die richtige Aussage.
    """
    path = DATA_DIR / f"manifest_{version_name}_{run_timestamp}.json"
    try:
        with open(path, "r", encoding="utf-8") as f:
            manifest = json.load(f)
        manifest["laufzeit"] = laufzeit
        with open(path, "w", encoding="utf-8") as f:
            json.dump(manifest, f, indent=2, ensure_ascii=False)
        print(f"⏱️  Laufzeit ins Manifest nachgetragen: {laufzeit['wanduhr_s']:.1f}s "
              f"({laufzeit['s_je_partie']:.2f}s je Partie, threads={laufzeit['threads']})")
    except Exception as e:
        print(f"  ⚠️  Laufzeit konnte nicht nachgetragen werden ({e!r}).")
