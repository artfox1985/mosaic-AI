# -*- coding: utf-8 -*-
"""Margen-Bootstrap im WDL-Wertziel (Knopf `MOSAIC_BOOTSTRAP_SOURCE=margin`).

`evaluations/PREREG_v35_window.md` par.14 (Arm v35-b04): die Quelle des
TD-Bootstraps ist sigmoid(Endmarge / b) mit der realisierten Endmarge aus Sicht
des Ziehers statt des gespeicherten Netz-Rollouts `bootstrap_value`; dieselbe
Record-Menge und dieselbe Blend-Formel. Den Knopf liest
`file_cache_key._bootstrap_margin_scale_key` (beide Cache-Schluessel und die
Bauschleife). Torch-frei (nur Standardbibliothek).

Val-Satz: train.py baut Train- und Val-Datensatz ueber dieselbe Bauschleife, der
Knopf wirkt also auf beide gleich. Der Val-Brier rechnet gegen den ungeblendeten
Ausgang `wdl_outcome` und bleibt zwischen Armen mit und ohne Knopf vergleichbar,
`val_vloss` dagegen nicht (anderes Ziel).
"""
from __future__ import annotations

import math


def add_margin_counts(total: dict, part) -> dict:
    """Summiert eine Zaehlung {runde: [Marge, Ausgang, ohne
    bootstrap_value]} in `total` (in place, auch zurueckgegeben). `part`
    None (Block lag schon, nichts gebaut) aendert nichts. Runden-Schluessel
    werden auf int normiert (aus JSON/pickle koennen sie als str kommen)."""
    if not part:
        return total
    for rd, counts in part.items():
        slot = total.setdefault(int(rd), [0, 0, 0])
        for i in range(3):
            slot[i] += int(counts[i])
    return total


def margin_bootstrap_value(final_margin, scale) -> float:
    """Margen-Bootstrap (par.14, Arm v35-b04): sigmoid(final_margin / scale).

    `final_margin`: realisierte Endmarge in Punkten aus Sicht des Ziehers,
    genau wie `corpus_dataset.final_margin_of_step` sie rechnet
    (`scores_unclamped[p] - scores_unclamped[1-p]`, Rueckfall `scores`).
    `scale`: b in Punkten, endlich und > 0. Marge 0 ergibt 0,5, Marge +b
    ergibt sigmoid(1), Marge -b ergibt 1 - sigmoid(1).

    Harte Fehler: Skala <= 0 oder nicht endlich, Marge nicht endlich (NaN heisst
    "Ausgang unbekannt", dort gibt es keinen Blend und der Aufrufer darf diese
    Funktion nicht erreichen). Numerisch stabil fuer grosse |Marge / b|.
    """
    scale = float(scale)
    if not (math.isfinite(scale) and scale > 0.0):
        raise ValueError(f"scale={scale!r} muss eine endliche Zahl > 0 sein")
    final_margin = float(final_margin)
    if not math.isfinite(final_margin):
        raise ValueError(f"final_margin={final_margin!r} ist keine endliche Zahl (Ausgang unbekannt?)")
    x = final_margin / scale
    if x >= 0.0:
        return 1.0 / (1.0 + math.exp(-x))
    z = math.exp(x)
    return z / (1.0 + z)


def format_margin_counts(counts: dict, scale) -> list:
    """Druckzeilen der Margen-Zaehlung (Slots [Marge, Ausgang, ohne
    bootstrap_value]; die mittlere Spalte "Ausgang" bleibt immer 0, weil jeder
    Record mit bekanntem Ausgang auch eine Marge hat)."""
    lines = [f"🔧 Margen-Bootstrap (b = {scale} Punkte) je Runde, nur vollstaendige "
             f"Partien -- Marge / Ausgang / ohne bootstrap_value:"]
    for rd in sorted(counts):
        margin, outcome, no_bv = counts[rd]
        lines.append(f"   Runde {rd}: {margin} / {outcome} / {no_bv}")
    return lines
