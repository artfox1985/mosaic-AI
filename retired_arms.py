"""Waechter fuer zurueckgebaute Self-Play-Arme (Stoerer, Exploiter-Gegner).

`PREREG_asymmetric_selfplay.md`: "Stoerer, Exploiter v1, v32-Gegner tragen nicht".
Die Python-Seite kennt die Knoepfe nicht mehr (Flags, Worker-Variablen, S-Maske
im Training). Eine geerbte Umgebungsvariable (Kette, Shell, Rezept-`env`) darf
darum nicht still wirkungslos bleiben: wer sie auf einen anderen Wert als den
alten Default setzt, bekommt einen harten Abbruch mit Hinweis.

Die Rust-Seite liest bei UNGESETZTEN Variablen genau diese Defaults
(`engine/src/self_play.rs`: `aggr_side_enabled` false, `aggr_side_w` 0.1,
`record_sides` Both, `opponent_model_path` None, `opponent_sims` None), der
Worker setzt sie deshalb nicht mehr.
"""
from __future__ import annotations

import os

PREREG = "PREREG_asymmetric_selfplay.md"

# Variable -> Werte, die als "aus / Default" durchgehen (leer und ungesetzt immer).
RETIRED_SELF_PLAY_ENV = {
    "MOSAIC_AGGR_SIDE": ("0",),
    "MOSAIC_AGGR_SIDE_W": ("0.1",),
    "MOSAIC_AGGR_SIDE_LAMBDA": (),
    "MOSAIC_AGGR_SIDE_EPS": (),
    "MOSAIC_OPPONENT_MODEL": (),
    "MOSAIC_OPPONENT_SIMS": (),
    "MOSAIC_RECORD_SIDES": ("both",),
}


def retired_arm_env_error(environ=None) -> str | None:
    """Meldung, wenn eine zurueckgebaute Self-Play-Variable auf einen Wert
    ausser dem alten Default steht; sonst None."""
    environ = os.environ if environ is None else environ
    bad = []
    for name, tolerated in RETIRED_SELF_PLAY_ENV.items():
        raw = environ.get(name)
        if raw is None or raw.strip() == "" or raw in tolerated:
            continue
        bad.append(f"{name}={raw!r}")
    if not bad:
        return None
    return (f"{', '.join(bad)}: der Arm (Stoerer / Exploiter-Gegner) ist zurueckgebaut "
            f"({PREREG}: 'Stoerer, Exploiter v1, v32-Gegner tragen nicht'); "
            f"Variable entfernen.")


def require_aggr_own_q_eps_unset(environ=None) -> None:
    """Trainingsseite: `MOSAIC_AGGR_OWN_Q_EPS` (S-Maske) gibt es nicht mehr.
    Gesetzt (nicht leer) -> SystemExit."""
    environ = os.environ if environ is None else environ
    raw = (environ.get("MOSAIC_AGGR_OWN_Q_EPS") or "").strip()
    if raw:
        raise SystemExit(
            f"❌ MOSAIC_AGGR_OWN_Q_EPS={raw!r}: die S-Maske (Stoerer-Arm) ist zurueckgebaut "
            f"({PREREG}: 'Stoerer, Exploiter v1, v32-Gegner tragen nicht'); Variable entfernen.")
