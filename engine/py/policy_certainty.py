# -*- coding: utf-8 -*-
"""g4 Plan T4, Kandidat T4 (evaluations/PREREG_entity_g4_experiment_plan.md par.3):
Policy-Verlust nach Zielsicherheit gewichten.

STAND DER BAUFORM (Regel 0): die Prereg legt das Sicherheitsmass NICHT fest (par.3 Zeile T4:
"Kandidaten (UNGEPRUEFT): Besuchs-Entropie, Gumbel-Abstand der Finalisten, zweite Suche"; par.6:
"Sicherheitsmass je Record festlegen" ist eine offene Vorarbeit). Gebaut ist darum nur das, was
OHNE neues Record-Feld und ohne Cache-Eingriff geht: ein Mass aus dem gespeicherten Policy-ZIEL
selbst (`targets_p`), im Batch gerechnet, Muster der Ueberraschungs-Gewichtung in `train.py`
(PREREG_policy_surprise_weighting.md par.3a: Potenz, Kappung [0,25; 4,0], Normierung auf Mittel 1
ueber die gueltigen Zeilen). Welches Mass und welche Form wirklich gelten, ist der offene
Entscheid; das Register `CERTAINTY_MEASURES` ist die Stelle, an der ein weiteres Mass eingetragen
wird.

Mass `target_entropy`: c = 1 - H(Ziel) / ln(n_legal), n_legal = Zahl legaler Aktionen der Zeile
(Maske). c = 1: One-Hot-Ziel, c = 0: Gleichverteilung. Zeilen mit n_legal <= 1 tragen c = 1.
UNGEPRUEFT: ob das Ziel-Entropiemass mit der Uneinigkeit zweier Suchen zusammenhaengt (par.3
nennt den Rauschboden 0,76 nats nur als Gesamtzahl); das ist die Vorarbeit "Lernbarer Anteil des
Zielrauschens", nicht diese Datei.

Gewicht je Zeile: raw = (c / Mittel(c ueber gueltige Zeilen)) ** alpha, gekappt auf [0,25; 4,0],
danach auf Mittel 1 ueber die gueltigen Zeilen normiert (haelt die Verlustskala, damit der Arm
nicht mit einer anderen effektiven Lernrate konfundiert ist). Detached: kein Gradient durch das
Gewicht. Torch ist die einzige Abhaengigkeit.
"""
from __future__ import annotations

import math

import torch

CERTAINTY_MEASURES = ("target_entropy",)
CLAMP_LOW = 0.25
CLAMP_HIGH = 4.0


def target_entropy_certainty(targets_p: torch.Tensor, masks: torch.Tensor) -> torch.Tensor:
    """[B] float in [0, 1]: 1 - H(Ziel) / ln(n_legal); n_legal <= 1 gibt 1."""
    p = targets_p.float()
    ent = -(p * torch.log(p.clamp(min=1e-12))).sum(dim=1)
    n_legal = (masks.float() > 0.5).sum(dim=1).float()
    h_max = torch.log(n_legal.clamp(min=2.0))
    c = 1.0 - ent / h_max
    c = torch.where(n_legal <= 1.0, torch.ones_like(c), c)
    return c.clamp(0.0, 1.0)


_MEASURE_FN = {"target_entropy": target_entropy_certainty}


def certainty_weight_factor(targets_p: torch.Tensor, masks: torch.Tensor, w: torch.Tensor,
                            measure: str, alpha: float) -> torch.Tensor:
    """[B] Faktor auf das Policy-Gewicht `w` (Mittel 1 ueber die Zeilen mit w > 0).
    Zeilen mit w == 0 tragen den Faktor 1 (sie gehen ohnehin nicht ein)."""
    if measure not in _MEASURE_FN:
        raise ValueError(f"Sicherheitsmass {measure!r} unbekannt (erlaubt: {CERTAINTY_MEASURES})")
    if not math.isfinite(alpha) or not alpha > 0.0:
        raise ValueError(f"alpha {alpha!r}: endliche Zahl > 0 erwartet")
    with torch.no_grad():
        c = _MEASURE_FN[measure](targets_p, masks)
        valid = (w > 0).float()
        n_valid = valid.sum()
        if float(n_valid) <= 0.0:
            return torch.ones_like(c)
        c_mean = ((c * valid).sum() / n_valid).clamp(min=1e-6)
        raw = ((c / c_mean) ** alpha).clamp(CLAMP_LOW, CLAMP_HIGH)
        wsum = (w * valid).sum().clamp(min=1e-6)
        norm = ((raw * w).sum() / wsum).clamp(min=1e-6)
        return torch.where(valid > 0, raw / norm, torch.ones_like(raw))


def certainty_config_error(measure, alpha) -> str | None:
    """Fehlertext oder None. Ohne Mass (Bestand) darf auch kein alpha gesetzt sein."""
    if measure is None:
        return None if alpha is None else "--policy-certainty-alpha ohne --policy-certainty-measure."
    if measure not in CERTAINTY_MEASURES:
        return f"--policy-certainty-measure {measure!r} unbekannt (erlaubt: {CERTAINTY_MEASURES})."
    if (alpha is None or isinstance(alpha, bool) or not isinstance(alpha, (int, float))
            or not math.isfinite(float(alpha)) or not float(alpha) > 0.0):
        return f"--policy-certainty-alpha {alpha!r}: Zahl > 0 erwartet (Pflicht mit dem Mass)."
    return None
