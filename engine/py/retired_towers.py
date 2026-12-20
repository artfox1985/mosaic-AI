"""Waechter fuer das zurueckgebaute Tuerme-Netz (g2-Linie, E3, Nutzer-Entscheid 2026-12-20).

Die Netz-Bauform "Tuerme" (geteilte Basis plus Policy- und Wert-Turm, Klasse
`MosaicEntityTowersNet`) gibt es im Baum nicht mehr: nur noch die gemeinsame Bauform
(`MosaicEntityNet`) wird trainiert und geladen. Wer ein altes g2-Rezept
(`models/entity_g2_b35` ... `b65`) startet oder einen Tuerme-Checkpoint laedt, soll
einen klaren Abbruch mit Hinweis bekommen statt `unrecognized arguments`, `unbekannter
Schluessel` oder `KeyError`. Eine Tabelle, zwei Pruefungen; die Python-Seite kennt die
Knoepfe sonst nicht mehr (Muster `retired_arms.py`).

Rueckholen: aus der Git-Historie (Commit vor dem Rueckbau-Commit E3;
`docs/test_review_2026-12-19/dead_arm_removal_plan.md`, Schritt 9).
"""
from __future__ import annotations

# dest-Namen der entfernten train.py-Optionen (CLI-Flag = "--" + dest mit "-" statt "_").
RETIRED_TOWERS_OPTIONS = (
    "entity_architecture", "towers_phase", "towers_value_width", "towers_value_init",
    "towers_value_head_hidden", "towers_value_base_grad_scale", "towers_value_base_lr_scale",
    "towers_freeze_value_tower", "towers_value_block", "towers_value_head_param",
)

# Marker-Puffer im state_dict eines Tuerme-Checkpoints (frueher `neural_net.TOWERS_MARKER_KEY`).
TOWERS_MARKER_KEY = "towers_marker"

_SUFFIX = ("Tuerme-Netz zurueckgebaut (E3, 2026-12-20); Rueckholen aus der Git-Historie "
           "(evaluations/PREREG_entity_shared_base_towers.md par.13).")


def retired_towers_option_error(argv=None, recipe=None) -> str | None:
    """Fehlertext, wenn die Kommandozeile `argv` (Liste der Argumente) oder ein Rezept
    (`common` und alle `classes`) eine entfernte Tuerme-Option setzt; sonst None.
    Aufruf VOR dem Parser-Lauf, damit die Meldung den Hinweis traegt."""
    flags = {"--" + dest.replace("_", "-"): dest for dest in RETIRED_TOWERS_OPTIONS}
    found = []
    for arg in (argv or []):
        flag = str(arg).split("=", 1)[0]
        if flag in flags and flags[flag] not in found:
            found.append(flags[flag])
    if recipe is not None:
        bodies = [recipe.get("common") or {}] + [b for b in (recipe.get("classes") or {}).values()
                                                  if isinstance(b, dict)]
        for body in bodies:
            for dest in RETIRED_TOWERS_OPTIONS:
                if dest in body and dest not in found:
                    found.append(dest)
    if not found:
        return None
    return f"Option(en) {', '.join(found)}: {_SUFFIX}"


def retired_towers_checkpoint_error(state: dict) -> str | None:
    """Fehlertext, wenn das state_dict den Tuerme-Marker traegt; sonst None. Ein solcher
    Checkpoint waere sonst still als gemeinsames Netz gebaut worden (falsche Fusion)."""
    if TOWERS_MARKER_KEY in state:
        return f"Tuerme-Checkpoint (Marker {TOWERS_MARKER_KEY!r}), Bauform entfernt: {_SUFFIX}"
    return None
