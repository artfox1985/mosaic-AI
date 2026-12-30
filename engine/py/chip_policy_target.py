# -*- coding: utf-8 -*-
"""S3 des Netz-Tilings: Lernziel fuer Chip-Entscheide und Aufhoeren
(`evaluations/PREREG_entity_net_tiling.md` par.4i S3 und par.4i-h-7).

Knopf `MOSAIC_CHIP_POLICY` (nur "1"): beim Cache-Bau bekommen Tiling-Records mit
`tiling_choice.chooser == "s0"` und Chip- oder Aufhoer-Schritt ein Policy-Ziel
ueber die IDs der Chip-Stufe, `pol_w = 1`. Ohne Knopf aendert dieses Modul
nichts. Die Aktions-IDs und ihre Begruendung stehen in `engine/src/features.rs`
(Spiegel der Konstanten hier; Spiegeltest `tools/tests/test_chip_policy_target.py`).

IDs: Reihe `395 + row` (Bestand `use_chips`), Aufhoeren `1` (Bestand
`end_tiling`), Chip-Art `451 + kind` (15), Abschluss `466`.

# Zielform ("Beutel", EIN Record, EIN Vektor)

Der Netz-Eingang kennt die offene Stufe (gewaehlte Reihe, bisher genommene
Chip-Arten) nicht (Bericht, Eingangsblock nur als Entwurf). Ein Chips-Record
wird deshalb NICHT in Teilrecords je Stufe zerlegt (sie haetten denselben
Eingang und verschiedene Ziele), sondern traegt EIN Ziel mit zwei Anteilen:

* Anteil A (Masse 0,5): One-hot auf die gespielte Reihe (`395 + row`),
  Maske: alle legalen Reihen-IDs (`use_chips` in `valid_actions`) und `1`, wenn
  `end_tiling` legal ist.
* Anteil B (Masse 0,5): die gewaehlten Chip-Arten (Zaehlung je Art, ein
  Chip = ein Eintrag) und der Abschluss (ein Eintrag), je geteilt durch die
  Zahl der Eintraege. Maske: alle Arten, die in IRGENDEINER gueltigen Chip-Menge
  dieser Reihe vorkommen, und der Abschluss.

Ein Aufhoer-Record (`end_tiling`) mit mindestens einer offenen Chip-Option hat
nur Anteil A: One-hot auf `1`, Maske `1` und alle legalen Reihen-IDs.

Der Softmax-Verlust ueber die Vereinigung beider Anteile ist kein gemeinsamer
Wahrscheinlichkeitsraum; die Verwendung als Prior normiert je Stufe NEU auf den
in der Stufe legalen IDs (eine gefuehrte Tiling-Suche, die das taete, ist nicht gebaut). Das Gelernte je Anteil ist
die bedingte Verteilung innerhalb ihrer Menge, das ist, was der Prior braucht.
Grenze (HERLEITUNG, nicht gemessen): die Art-Verteilung ist eine Randverteilung
ueber die Schritte der Auswahl, nicht je Teilschritt bedingt.
"""
from __future__ import annotations

import os

import numpy as np

KNOB = "MOSAIC_CHIP_POLICY"

USE_CHIPS_ID_BASE = 395          # features.rs action_to_id "use_chips"
STOP_ID = 1                      # features.rs action_to_id "end_tiling"
CHIP_KIND_ACTION_ID_BASE = 451   # features.rs CHIP_KIND_ACTION_ID_BASE
CHIP_KIND_ACTION_COUNT = 15      # features.rs BONUS_CHIP_KINDS
CHIP_CONFIRM_ACTION_ID = CHIP_KIND_ACTION_ID_BASE + CHIP_KIND_ACTION_COUNT   # 466
NUM_ACTIONS_WITH_CHIPS = CHIP_CONFIRM_ACTION_ID + 1                          # 467

# Reihenfolge von `TileColor::NORMAL` (features.rs), Namen wie `TileColor::value`.
_NORMAL = ("blau", "gelb", "rot", "schwarz", "türkis")
PART_A_MASS = 0.5
PART_B_MASS = 0.5


def chip_policy_enabled() -> bool:
    """Knopf `MOSAIC_CHIP_POLICY`, nur "1". Aus der Umgebung gelesen (Holschuld)."""
    return os.environ.get(KNOB) == "1"


def chip_policy_config_error(num_actions: int) -> str | None:
    """Vorab-Pruefung fuer die Ausfuehrungsdatei: Knopf an, aber Policy-Kopf
    schmaler als 467 (die Breite wird in `config.py` beim Import aus demselben
    Knopf gesetzt; ein Knopf, der erst danach in die Umgebung kam, fiele hier
    auf)."""
    if chip_policy_enabled() and num_actions < NUM_ACTIONS_WITH_CHIPS:
        return (f"{KNOB}=1, aber config.NUM_ACTIONS = {num_actions} < {NUM_ACTIONS_WITH_CHIPS}: "
                f"der Knopf muss vor dem Start des Prozesses in der Umgebung stehen.")
    return None


def chip_kind_of_colors(colors) -> int | None:
    """Chip-Art 0..14 aus den Farbnamen eines Chips (Spiegel von
    `features.rs::bonus_chip_kind_from_sig`): Einzelfarbe -> Index in
    `_NORMAL`; Paar a < b -> 5 + Rang in der lexikographischen Aufzaehlung.
    None fuer Unbekanntes, Leeres oder Dreifarbiges."""
    try:
        pos = sorted({_NORMAL.index(c) for c in colors})
    except ValueError:
        return None
    if len(pos) != len(set(colors)):
        return None
    if len(pos) == 1:
        return pos[0]
    if len(pos) == 2:
        a, b = pos
        return 5 + sum(4 - i for i in range(a)) + (b - a - 1)
    return None


def _chips_complete(s: int, cb: int, missing: int) -> bool:
    """Spiegel von `round_end.rs::chips_complete`."""
    if missing == 0 or s < 2 * missing or s > 3 * missing:
        return False
    return cb >= 2 * (3 * missing - s)


def chip_kind_options(hand, row_color, missing) -> list[tuple[int, ...]]:
    """Alle Chip-Mengen (aufsteigende Art-Tupel), die eine Reihe mit `missing`
    freien Feldern und Farbe `row_color` komplettieren, aus der Hand `hand`
    (Liste von `{"colors": [...]}`). Entspricht den Art-Tupeln von
    `round_end.rs::chip_allocations`. Leer bei unbekanntem Chip."""
    kinds = []
    for chip in hand:
        k = chip_kind_of_colors(chip.get("colors") or [])
        if k is None:
            return []
        kinds.append((k, row_color in (chip.get("colors") or [])))
    by_kind: dict[int, list[bool]] = {}
    for k, matches in kinds:
        by_kind.setdefault(k, []).append(matches)
    keys = sorted(by_kind)
    out: list[tuple[int, ...]] = []

    def rec(i, picked, s, cb):
        if s > 3 * missing:
            return
        if i == len(keys):
            if _chips_complete(s, cb, missing):
                out.append(tuple(picked))
            return
        k = keys[i]
        matches = by_kind[k][0]  # alle Chips einer Art haben dieselben Farben
        for n in range(len(by_kind[k]) + 1):
            rec(i + 1, picked + [k] * n, s + n, cb + (n if matches else 0))

    rec(0, [], 0, 0)
    return sorted(set(out))


def _row_info(step, row):
    state = step.get("state") or {}
    p = step.get("player")
    players = state.get("players") or []
    if p is None or not 0 <= p < len(players):
        return None
    pl = players[p]
    lines = pl.get("pattern_lines") or []
    if not 0 <= row < len(lines):
        return None
    line = lines[row]
    color = line.get("color")
    missing = int(line.get("capacity", 0)) - len(line.get("tiles") or [])
    return pl.get("bonus_chips") or [], color, missing


def chip_policy_distribution(step):
    """Ziel eines Tiling-Records oder None. Rueckgabe `(probs, legal_ids)`:
    `probs` Dict ID -> Masse (Summe 1), `legal_ids` sortierte Maske. None
    (kein geratenes Ziel), wenn der Waehler nicht S0 ist, der Schritt weder
    Chips noch Aufhoeren bei offener Chip-Option ist, eine Chip-Art fehlt oder
    die gewaehlte Menge nicht zu den gueltigen Mengen der Reihe gehoert."""
    choice = step.get("tiling_choice")
    if not isinstance(choice, dict) or choice.get("chooser") != "s0":
        return None
    policy = step.get("policy") or []
    if len(policy) != 1:
        return None
    action = policy[0].get("action") or {}
    root_rows = []
    stop_legal = False
    for a in step.get("valid_actions") or []:
        if a.get("type") == "use_chips":
            root_rows.append(USE_CHIPS_ID_BASE + int(a["pattern_row"]))
        elif a.get("type") == "end_tiling":
            stop_legal = True
    typ = action.get("type")
    if typ == "end_tiling":
        if not root_rows:
            return None
        legal = sorted(set(root_rows) | {STOP_ID})
        return {STOP_ID: 1.0}, legal
    if typ != "use_chips":
        return None
    row = int(action["pattern_row"])
    chips = choice.get("chips")
    info = _row_info(step, row)
    if not chips or info is None or info[1] is None:
        return None
    hand, color, missing = info
    chosen = []
    for c in chips:
        k = c.get("kind")
        if k is None or not 0 <= int(k) < CHIP_KIND_ACTION_COUNT:
            return None
        chosen.append(int(k))
    chosen.sort()
    options = chip_kind_options(hand, color, missing)
    if tuple(chosen) not in options:
        return None
    probs = {USE_CHIPS_ID_BASE + row: PART_A_MASS}
    entries = [CHIP_KIND_ACTION_ID_BASE + k for k in chosen] + [CHIP_CONFIRM_ACTION_ID]
    for e in entries:
        probs[e] = probs.get(e, 0.0) + PART_B_MASS / len(entries)
    legal = set(root_rows) | {USE_CHIPS_ID_BASE + row} | {CHIP_CONFIRM_ACTION_ID}
    if stop_legal:
        legal.add(STOP_ID)
    for o in options:
        legal.update(CHIP_KIND_ACTION_ID_BASE + k for k in o)
    return probs, sorted(legal)


def chip_policy_apply(step, t_policy: np.ndarray, mask: np.ndarray) -> bool:
    """Ersetzt Ziel und Maske IN PLACE, wenn `chip_policy_distribution` ein Ziel
    liefert; True dann (der Aufrufer setzt `pol_w = 1`). Sonst unveraendert."""
    tgt = chip_policy_distribution(step)
    if tgt is None:
        return False
    probs, legal = tgt
    t_policy[:] = 0.0
    for i, p in probs.items():
        t_policy[i] = p
    s = float(t_policy.sum())
    if s > 0:
        t_policy /= s
    mask[:] = 0.0
    mask[legal] = 1.0
    return True
