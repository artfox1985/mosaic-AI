"""Waechter fuer das zurueckgebaute Tuerme-Netz (g2-Linie, E3, Nutzer-Entscheid 2026-12-20).

Die Netz-Bauform "Tuerme" (geteilte Basis plus Policy- und Wert-Turm, Klasse
`MosaicEntityTowersNet`) gibt es im Baum nicht mehr: nur noch die gemeinsame Bauform
(`MosaicEntityNet`) wird trainiert und geladen. Wer ein altes g2-Rezept
(`models/entity_g2_b35` ... `b65`) startet oder einen Tuerme-Checkpoint laedt, soll
einen klaren Abbruch mit Hinweis bekommen statt `unrecognized arguments`, `unbekannter
Schluessel` oder `KeyError`. Eine Tabelle, zwei Pruefungen; die Python-Seite kennt die
Knoepfe sonst nicht mehr (Muster `retired_arms.py`).

Zweite Tabelle (E7, 2026-12-21): `RETIRED_G3_PLAN_T_OPTIONS`, die zurueckgebauten Arme
Weight Decay und Form-Ziel aus der Suche (Plan T der g3-Generation, Verdikt "kein Effekt"
in `PREREG_entity_g3_experiment_plan.md` par.13a). Dieselbe Funktion `retired_towers_option_error`
prueft beide Tabellen (Kommandozeile und Rezept), mit je eigenem Hinweistext; Checkpoints
sind davon nicht betroffen.

Dritte Tabelle (E7, 2026-12-21): `RETIRED_D3_OPTIONS`, der zurueckgebaute Arm D3 "Tiling-Modul
vor dem eingefrorenen Basisnetz" (`--tiling-module-stage`, `--tiling-module-spec`; Verdikt
`PREREG_entity_net_tiling.md` par.4i-h-5). Zusaetzlich meldet `retired_towers_checkpoint_error`
einen Gesamtnetz-Checkpoint (Schluessel mit Praefix `tiling_module.`), der sonst still als
Basisnetz geladen worden waere (der Einleser ignoriert fremde Schluessel nur mit strict=False).

Vierte Tabelle (Schritt 10, Rest, 2026-12-21): `RETIRED_STEP10_OPTIONS`, die zurueckgebauten
Rezept-Felder `conjunction_head` und `moon_target_source` (Letzteres auch als CLI-Option
`--moon-target-source`). Dazu `retired_env_error` fuer die zurueckgebauten Umgebungsknoepfe
`MOSAIC_MOON_TARGET_SOURCE` (nur noch leer oder `label`) und `MOSAIC_MASK_DICE_TRIGGER` (nur noch
nicht `1`): ein gesetzter Knopf wuerde sonst still ignoriert und lieferte einen anderen Cache
als der Lauf, der ihn einst setzte.

Fuenfte Tabelle (2026-12-28): `RETIRED_TRAINING_ARM_OPTIONS`, die zurueckgebauten Trainings-Arme
Selbstregelnde Verlustgewichte, Mondkopf, weiches Form-Ziel und Margin-Rundenbloecke als
train.py-Schalter (die Bloecke selbst bleiben als Modell-Bauform fuer das Nachtraining,
`tools/probes/round_block_probe.py`). Ebenfalls `retired_env_error`: die Knoepfe der entfernten
Cache-Arme (rohe Endmarge, Angebots-Bedarfs-Block, Trajektorien-Bootstrap) und der entfernte
Python-Merkmalsbauer (`MOSAIC_FEATURES_FROM_RUST` nur noch leer oder `1`).

Rueckholen: aus der Git-Historie (Commit vor dem Rueckbau-Commit E3 bzw. E7;
`docs/test_review_2026-12-19/dead_arm_removal_plan.md`, Schritt 9 bzw. 10).
"""
from __future__ import annotations

import os

# dest-Namen der entfernten train.py-Optionen (CLI-Flag = "--" + dest mit "-" statt "_").
RETIRED_TOWERS_OPTIONS = (
    "entity_architecture", "towers_phase", "towers_value_width", "towers_value_init",
    "towers_value_head_hidden", "towers_value_base_grad_scale", "towers_value_base_lr_scale",
    "towers_freeze_value_tower", "towers_value_block", "towers_value_head_param",
)

# dest-Namen der zurueckgebauten Plan-T-Arme der g3-Generation (E7, 2026-12-21): Weight Decay
# (`--weight-decay`) und Form-Ziel aus der Suche (`--margin-form-search-mu`).
RETIRED_G3_PLAN_T_OPTIONS = ("weight_decay", "margin_form_search_mu")

# dest-Namen des zurueckgebauten Arms D3, Tiling-Modul vor dem Basisnetz (E7, 2026-12-21).
RETIRED_D3_OPTIONS = ("tiling_module_stage", "tiling_module_spec")

# dest-Namen bzw. Rezept-Felder der zurueckgebauten Parameter aus Schritt 10, Rest (2026-12-21).
RETIRED_STEP10_OPTIONS = ("conjunction_head", "moon_target_source")

# dest-Namen der zurueckgebauten Trainings-Arme (2026-12-28).
RETIRED_TRAINING_ARM_OPTIONS = ("loss_weighting", "moon_head", "moon_loss_weight", "margin_form_sigma",
                                "margin_form_sigma_by_round", "margin_round_blocks")

# Marker-Puffer im state_dict eines Tuerme-Checkpoints (frueher `neural_net.TOWERS_MARKER_KEY`).
TOWERS_MARKER_KEY = "towers_marker"

# Schluessel-Praefix des Tiling-Moduls im state_dict eines D3-Gesamtnetz-Checkpoints (E7, 2026-12-21).
D3_MODULE_PREFIX = "tiling_module."

_SUFFIX = ("Tuerme-Netz zurueckgebaut (E3, 2026-12-20); Rueckholen aus der Git-Historie "
           "(evaluations/PREREG_entity_shared_base_towers.md par.13).")

_SUFFIX_G3_PLAN_T = ("Weight Decay und Form-Ziel aus der Suche zurueckgebaut (E7, 2026-12-21), "
                     "Verdikt PREREG_entity_g3_experiment_plan.md par.13a; Rueckholen aus der "
                     "Git-Historie.")

_SUFFIX_D3 = ("Tiling-Modul D3 zurueckgebaut (E7, 2026-12-21), Verdikt "
              "PREREG_entity_net_tiling.md par.4i-h-5 (Arena -8,44 je Partie); Rueckholen aus der "
              "Git-Historie.")

_SUFFIX_STEP10 = ("zurueckgebaut (E7, Schritt 10, 2026-12-21): conjunction_head war immer False, "
                  "moon_target_source=played hat nie getragen (PREREG_moon_stack_order.md); "
                  "Rueckholen aus der Git-Historie (dead_arm_removal_plan.md Schritt 10).")

_SUFFIX_TRAINING_ARM = ("Trainings-Arm zurueckgebaut (2026-12-28, Nutzer-Entscheid); Rueckholen aus der "
                        "Git-Historie.")

# Cache-Arme, deren Knopf auf "1" stand (`retired_env_error`).
_RETIRED_ENV_FLAGS = ("MOSAIC_CACHE_FINAL_MARGIN", "MOSAIC_SUPPLY_DEMAND_FEATURES")
_RETIRED_ENV_FEATURES = "MOSAIC_FEATURES_FROM_RUST"
# Parameter des Trajektorien-Bootstraps; `file_cache_key` prueft dieselbe Liste.
RETIRED_BOOTSTRAP_ENV = ("MOSAIC_BOOTSTRAP_HORIZON_ROUNDS", "MOSAIC_BOOTSTRAP_TRAJ_LAMBDA",
                         "MOSAIC_BOOTSTRAP_TRAJ_OPPONENT", "MOSAIC_BOOTSTRAP_TRAJ_MIX",
                         "MOSAIC_BOOTSTRAP_TRAJ_CONF_SCALE")
RETIRED_BOOTSTRAP_SOURCES = ("trajectory", "trajectory_lambda")

# Zurueckgebaute Umgebungsknoepfe (`retired_env_error`).
_RETIRED_ENV_MOON = "MOSAIC_MOON_TARGET_SOURCE"
_RETIRED_ENV_DICE = "MOSAIC_MASK_DICE_TRIGGER"


def _retired_options_found(options, argv, recipe) -> list:
    """Die entfernten Optionen aus `options` (dest-Namen), die `argv` oder das Rezept setzen."""
    flags = {"--" + dest.replace("_", "-"): dest for dest in options}
    found = []
    for arg in (argv or []):
        flag = str(arg).split("=", 1)[0]
        if flag in flags and flags[flag] not in found:
            found.append(flags[flag])
    if recipe is not None:
        bodies = [recipe.get("common") or {}] + [b for b in (recipe.get("classes") or {}).values()
                                                  if isinstance(b, dict)]
        for body in bodies:
            for dest in options:
                if dest in body and dest not in found:
                    found.append(dest)
    return found


def retired_towers_option_error(argv=None, recipe=None) -> str | None:
    """Fehlertext, wenn die Kommandozeile `argv` (Liste der Argumente) oder ein Rezept
    (`common` und alle `classes`) eine entfernte Option setzt (Tuerme-, Plan-T-, D3-,
    Schritt-10- oder Trainings-Arm-Tabelle, je mit eigenem Hinweis); sonst None. Aufruf VOR dem Parser-Lauf, damit die
    Meldung den Hinweis traegt."""
    parts = []
    for options, suffix in ((RETIRED_TOWERS_OPTIONS, _SUFFIX),
                            (RETIRED_G3_PLAN_T_OPTIONS, _SUFFIX_G3_PLAN_T),
                            (RETIRED_D3_OPTIONS, _SUFFIX_D3),
                            (RETIRED_STEP10_OPTIONS, _SUFFIX_STEP10),
                            (RETIRED_TRAINING_ARM_OPTIONS, _SUFFIX_TRAINING_ARM)):
        found = _retired_options_found(options, argv, recipe)
        if found:
            parts.append(f"Option(en) {', '.join(found)}: {suffix}")
    return " ".join(parts) if parts else None


def retired_env_error(environ=None) -> str | None:
    """Fehlertext, wenn die Umgebung einen zurueckgebauten Knopf setzt; sonst None.

    * `MOSAIC_MOON_TARGET_SOURCE`: nur leer oder `label` (Bestand) ist noch erlaubt; `played`
      und jeder andere Wert bricht ab (frueher galten ungueltige Werte still als `label`).
    * `MOSAIC_MASK_DICE_TRIGGER`: `1` bricht ab (jeder andere Wert war schon vorher aus).
    `environ`: Mapping, Standard `os.environ`. Aufruf am Programmanfang von `train.py` und
    `tools/build_cache_incremental.py`, VOR jeder Schluesselrechnung."""
    env = os.environ if environ is None else environ
    parts = []
    moon = (env.get(_RETIRED_ENV_MOON) or "").strip().lower()
    if moon and moon != "label":
        parts.append(f"{_RETIRED_ENV_MOON}={env.get(_RETIRED_ENV_MOON)!r}: nur leer oder 'label' "
                     f"ist noch erlaubt, Ziel 'played' {_SUFFIX_STEP10}")
    if env.get(_RETIRED_ENV_DICE) == "1":
        parts.append(f"{_RETIRED_ENV_DICE}=1: Ausloeser-Maske der Klasse W zurueckgebaut (E7, "
                     "Schritt 10, 2026-12-21), Verdikt PREREG_asymmetric_selfplay.md; Rueckholen "
                     "aus der Git-Historie (dead_arm_removal_plan.md Schritt 10).")
    for name in _RETIRED_ENV_FLAGS:
        if env.get(name) == "1":
            parts.append(f"{name}=1: Cache-Arm zurueckgebaut (2026-12-28); die Variable entfernen.")
    features = env.get(_RETIRED_ENV_FEATURES)
    if features not in (None, "", "1"):
        parts.append(f"{_RETIRED_ENV_FEATURES}={features!r}: der Python-Merkmalsbauer ist zurueckgebaut "
                     "(2026-12-28), der Rust-Weg ist der einzige; Variable entfernen oder auf 1.")
    source = (env.get("MOSAIC_BOOTSTRAP_SOURCE") or "").strip().lower()
    if source in RETIRED_BOOTSTRAP_SOURCES:
        parts.append(f"MOSAIC_BOOTSTRAP_SOURCE={source!r}: Trajektorien-Bootstrap zurueckgebaut "
                     "(2026-12-28).")
    stale = [name for name in RETIRED_BOOTSTRAP_ENV if (env.get(name) or "").strip()]
    if stale:
        parts.append(f"{', '.join(stale)}: Parameter des zurueckgebauten Trajektorien-Bootstraps "
                     "(2026-12-28); Variable(n) entfernen.")
    return " ".join(parts) if parts else None


def retired_towers_checkpoint_error(state: dict) -> str | None:
    """Fehlertext, wenn das state_dict den Tuerme-Marker oder Schluessel des D3-Tiling-Moduls
    (`tiling_module.*`) traegt; sonst None. Ein Tuerme-Checkpoint waere sonst still als gemeinsames
    Netz gebaut worden (falsche Fusion), ein D3-Gesamtnetz still als Basisnetz ohne Modul."""
    if TOWERS_MARKER_KEY in state:
        return f"Tuerme-Checkpoint (Marker {TOWERS_MARKER_KEY!r}), Bauform entfernt: {_SUFFIX}"
    if any(str(k).startswith(D3_MODULE_PREFIX) for k in state):
        return (f"D3-Gesamtnetz-Checkpoint (Schluessel {D3_MODULE_PREFIX}*), Bauform entfernt: "
                f"{_SUFFIX_D3}")
    return None
