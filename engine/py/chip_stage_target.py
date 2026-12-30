# -*- coding: utf-8 -*-
"""S3 des Netz-Tilings: bedingtes Lernziel je Teilschritt der Chip-Stufe
(`evaluations/PREREG_entity_net_tiling.md` par.4i-h-7, Eingangsblock offene Chip-Stufe).

Gilt NUR, wenn BEIDE Knoepfe stehen: `MOSAIC_CHIP_POLICY` (IDs 451..466) und
`MOSAIC_CHIP_STAGE_FEATURES` (36-Werte-Block ganz hinten, `chip_stage_features.py`).
Dann ersetzt dieses Ziel die Beutel-Randverteilung aus `chip_policy_target.py`:

* wurzel-Zeile (Eingang: Zustand, Block nur mit Hand): One-hot auf die gespielte
  Reihe `395 + row`, Maske = alle legalen Reihen-IDs (+ `1`, wenn Aufhoeren legal);
* je Teilschritt i = 0..n (n = Zahl der gewaehlten Chips, Arten aufsteigend):
  Eingang = derselbe Zustand mit Block (Reihe, bisher genommene `chosen[:i]`,
  Hand), Ziel = die NAECHSTE ID (`451 + chosen[i]`, nach dem letzten Chip der
  Abschluss `466`), Maske = die legalen Folge-IDs
  (`next_legal_ids`: Arten, die eine gueltige Chip-Menge mit
  Praefix `chosen[:i]` fortsetzen, und `466`, wenn das Praefix selbst gueltig ist).

Ein Aufhoer-Record bleibt eine Wurzel-Zeile (One-hot `1`), ohne Teilschritte.
Kein geratenes Ziel: Records, die `chip_policy_target.chip_policy_distribution`
ablehnt, liefern hier ebenfalls None.

Importarm (kein torch).
"""
from __future__ import annotations

import numpy as np

from chip_policy_target import (
    USE_CHIPS_ID_BASE, STOP_ID, CHIP_KIND_ACTION_ID_BASE, CHIP_CONFIRM_ACTION_ID,
    chip_policy_enabled, chip_policy_distribution, chip_kind_options, _row_info,
)
from chip_stage_features import (
    chip_stage_features_active, chip_stage_values, is_chip_stage_width, CHIP_STAGE_VALUES,
)


def chip_stage_target_enabled() -> bool:
    """Beide Knoepfe gesetzt (Holschuld, bei jedem Aufruf gelesen)."""
    return chip_policy_enabled() and chip_stage_features_active()


def next_legal_ids(options, partial) -> list[int]:
    """Legale naechste IDs nach dem Praefix `partial`: fortsetzende Arten, plus Abschluss, wenn `partial` gueltig ist."""
    n = len(partial)
    ids = set()
    for o in options:
        if o[:n] == tuple(partial):
            if len(o) > n:
                ids.add(CHIP_KIND_ACTION_ID_BASE + o[n])
            else:
                ids.add(CHIP_CONFIRM_ACTION_ID)
    return sorted(ids)


def chip_conditional_target(step):
    """Bedingte Ziele eines Records oder None. Rueckgabe
    `(root_probs, root_legal, subs)`; `subs` ist eine Liste
    `(stage, probs, legal)` mit `stage = (pi, row, taken_kinds)`; leer fuer Aufhoeren."""
    bag = chip_policy_distribution(step)
    if bag is None:
        return None
    probs, legal = bag
    if STOP_ID in probs and len(probs) == 1:
        return probs, legal, []
    action = step["policy"][0]["action"]
    row = int(action["pattern_row"])
    hand, color, missing = _row_info(step, row)
    options = chip_kind_options(hand, color, missing)
    chosen = sorted(int(c["kind"]) for c in step["tiling_choice"]["chips"])
    root_legal = sorted({USE_CHIPS_ID_BASE + int(a["pattern_row"])
                         for a in step.get("valid_actions") or [] if a.get("type") == "use_chips"}
                        | ({STOP_ID} if any(a.get("type") == "end_tiling"
                                            for a in step.get("valid_actions") or []) else set()))
    subs = []
    for i in range(len(chosen) + 1):
        nxt = CHIP_KIND_ACTION_ID_BASE + chosen[i] if i < len(chosen) else CHIP_CONFIRM_ACTION_ID
        subs.append(((int(step["player"]), row, tuple(chosen[:i])), {nxt: 1.0},
                     next_legal_ids(options, tuple(chosen[:i]))))
    return {USE_CHIPS_ID_BASE + row: 1.0}, root_legal, subs


def _fill(vec: np.ndarray, probs, legal=None):
    vec[:] = 0.0
    if legal is None:
        for i, p in probs.items():
            vec[i] = p
    else:
        vec[legal] = 1.0


def chip_stage_apply_root(target, t_policy: np.ndarray, mask: np.ndarray) -> None:
    """Wurzel-Zeile in place (ersetzt den Beutel)."""
    _fill(t_policy, target[0])
    _fill(mask, None, target[1])


def chip_stage_append_rows(target, rows: dict, state_json) -> int:
    """Haengt je Teilschritt EINE Zeile an alle parallelen Listen in `rows`
    (Name -> Liste oder None; Pflicht: `states`, `policies`, `masks`, `polw`);
    `state_json` ist das Zustands-Dict des Records (Hand fuer den Block).
    Jede Zeile kopiert die letzte Zeile der Wurzel (Wert-, Punkte-, Rundenziele
    gelten fuer denselben Zustand), setzt Eingang mit Block, Ziel, Maske; Ranking-
    und Wurzel-Q-Masken auf 0 (sie gehoeren zur Wurzelsuche). Rueckgabe: Zahl der
    angehaengten Zeilen.

    Gewichtung (Nutzer 2026-12-17: *"Ja, zusammen eins"*): Wurzel und Teilschritte
    teilen sich das Policy-Gewicht der Wurzel zu gleichen Teilen (je pol_w/(n+1)),
    zusammen zaehlt der Chips-Zustand im Policy-Verlust also so viel wie EINE Zeile.
    Im Wertweg traegt nur die Wurzel ihr Gewicht, die Teilzeilen bekommen
    `value_weights` 0 (gleiches Wertziel, sonst zaehlte der Zustand n+1-fach); darum
    ist `value_weights` (Knopf MOSAIC_MASK_DICE_PHASE_VALUE) hier Pflicht."""
    subs = target[2]
    if not subs:
        return 0
    if rows.get("value_weights") is None:
        raise RuntimeError("Chip-Teilschritt-Zeilen brauchen value_weights (MOSAIC_MASK_DICE_PHASE_VALUE=1), "
                           "sonst zaehlt der Zustand im Wertverlust mehrfach")
    width = len(rows["states"][-1])
    if not is_chip_stage_width(width):
        raise RuntimeError("MOSAIC_CHIP_STAGE_FEATURES: Zustandsvektor der Breite %d traegt keinen "
                           "Chip-Stufen-Block (config.INPUT_SIZE pruefen)" % width)
    for stage, probs, legal in subs:
        for name, lst in rows.items():
            if lst is None:
                continue
            last = lst[-1]
            lst.append(last.copy() if hasattr(last, "copy") else last)
        # Die kopierte Wurzel-Zeile bekommt den Block (letzte 36 Werte) der Stufe.
        s = rows["states"][-1]
        s[-CHIP_STAGE_VALUES:] = np.asarray(chip_stage_values(state_json, stage), dtype=s.dtype)
        _fill(rows["policies"][-1], probs)
        _fill(rows["masks"][-1], None, legal)
        for z in ("ranking_mask", "root_q_mask"):
            if rows.get(z) is not None:
                rows[z][-1] = np.float32(0.0)
        rows["value_weights"][-1] = np.float32(0.0)
    n_all = len(subs) + 1
    root_w = float(rows["polw"][-n_all])
    for i in range(1, n_all + 1):
        rows["polw"][-i] = np.float32(root_w / n_all)
    return len(subs)
