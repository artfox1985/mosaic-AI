# -*- coding: utf-8 -*-
"""g3 Faktor C (evaluations/PREREG_entity_g3_experiment_plan.md par.3, PREREG_entity_g3_window.md
par.6): Form-Ziel des Margin-Kopfs aus der Suche.

Das Form-Ziel (Hoehe der Margin innerhalb der Seite) kommt nicht mehr allein vom Partie-Ende,
sondern als Mischung mu * Form(echtes Ende) + (1 - mu) * Form(Glocke aus der Suche). Die Glocke
ist eine diskretisierte Normalverteilung mit den Momenten, die die Suche des Erzeugers an der
Wurzel hinterlaesst (Record-Felder `root_margin_mean` = E[x], `root_margin_sq_mean` = E[x^2], x =
Endmargin in Punkten aus Sicht des Ziehenden, `PREREG_entity_shared_base_towers.md` par.5d).

Bauform: dieselbe Maschinerie wie g2-b49 (`margin_form_teacher.py`, `margin_dist.teacher_form_target`):
der Datensatz bekommt einen Verweis je Zeile (`margin_form_teacher_ref`), und `form_teacher_for_batch`
holt die Verteilungen je Batch. Statt einer vorab gerechneten Tabelle [M, K] steht hier eine LAZY
Tabelle (`SearchBellTable`): sie haelt nur Mittel, Varianz und m_now je Zeile (Verweise auf die
Datensatz-Tensoren, keine Kopie) und rechnet die Glocke je Batch. Der Speicher waechst dadurch
nicht mit K = 111 mal Zeilenzahl.

Bauform der Glocke (je Zeile):
* Zielgroesse wie der Kopf: Rest-Kopf (`residual`) sagt Rest = M* - m_now voraus, die Glocke
  hat dann das Mittel `root_margin_mean - round(m_now)`; Endmargin-Kopf: Mittel unveraendert.
  m_now wird gerundet wie in `margin_dist.margin_side_positive` bzw. `margin_target_bins`
  (`torch.round`). Die Varianz aendert die Verschiebung nicht.
* Varianz = E[x^2] - E[x]^2, NACH UNTEN BEGRENZT auf `VAR_FLOOR` = 0,25 (Standardabweichung
  0,5 Punkte = eine halbe Bereichsbreite). Grund: die Momente sind Besuchsmittel aus der Suche;
  bei wenigen Besuchen oder Rundungsfehlern kann die Differenz null oder (minimal) negativ sein, und
  eine Glocke mit sigma -> 0 waere ein One-hot auf dem Bereich des Mittels, also ein
  Hartziel, das nicht aus dem Partie-Ende stammt. Der Wert 0,25 ist eine Annahme der Bauform,
  KEIN gemessener Wert; er greift nur bei Varianz < 0,25. Gezaehlt (2026-12-11, 4 Dateien
  `data/probe_g3_ref/selfplay_g3ref-s2-*`, 5.227 Schritte mit Feld): kein Schritt mit negativer
  Varianz; wie viele Zeilen zwischen 0 und 0,25 liegen, ist NICHT ausgezaehlt.
* Bereiche wie `margin_dist.soft_form_target`: Bereich j (0..K-1) hat Breite 1 Punkt, Mitte
  k_min + j, Kanten +-0,5; der unterste Bereich ist nach unten, der oberste nach oben OFFEN.
  Masse = Differenz der Gauss-CDF an den Kanten (rechts der Mitte ueber die gespiegelte CDF
  wegen der Ausloeschung nahe 1). Summe ueber alle K Bereiche = 1 (geprueft im Test).
* Beschnitt auf die eingetretene Seite und Renormierung macht `teacher_form_target` (wie bei
  g2-b49), nicht diese Datei.

Zeilen OHNE Momente (NaN, Record ohne Suche oder Erzeuger ohne Moments-Export) haben keinen
Verweis (-1) und behalten das harte Form-Ziel: reines Partie-Ende, Bestand.
"""
from __future__ import annotations

import math

import torch

# Untergrenze der Varianz in Punkten^2, siehe Modulkopf.
VAR_FLOOR = 0.25


def bell_probs(mean, var, k_min: int, k_max: int):
    """Diskretisierte Normalverteilung [N, K] (float64) ueber die Bereiche k_min..k_max.

    `mean` [N] Mittel in der Skala der Bereiche (bei Rest-Kopf schon um m_now verschoben),
    `var` [N] Varianz, wird auf `VAR_FLOOR` begrenzt. Raender offen. Zeilensumme 1."""
    mean = torch.as_tensor(mean, dtype=torch.float64).reshape(-1, 1)
    var = torch.as_tensor(var, dtype=torch.float64).reshape(-1, 1)
    sigma = torch.sqrt(var.clamp(min=VAR_FLOOR))
    k = int(k_max) - int(k_min) + 1
    j = torch.arange(k, dtype=torch.float64).view(1, -1) + float(k_min)
    z_lo = (j - 0.5 - mean) / sigma
    z_hi = (j + 0.5 - mean) / sigma
    z_lo[:, 0] = -float("inf")
    z_hi[:, -1] = float("inf")
    ndtr = torch.special.ndtr
    right = j > mean
    q = torch.where(right, ndtr(-z_lo) - ndtr(-z_hi), ndtr(z_hi) - ndtr(z_lo))
    return q.clamp(min=0.0)


class SearchBellTable:
    """Lazy-Tabelle fuer `margin_form_teacher.form_teacher_for_batch`: `table[pos]` mit `pos` =
    Datensatzzeilen (Index-Tensor [B]) liefert die Glocken [B, K] (float32). Zeilen mit
    ungueltigen Momenten liefern Nullzeilen (`form_teacher_for_batch` maskiert sie ueber den
    Verweis -1 ohnehin; die Nullzeile ist nur der Platzhalter)."""

    def __init__(self, mean, sq_mean, margin_now, k_min: int, k_max: int, residual: bool):
        self.mean = torch.as_tensor(mean)
        self.sq_mean = torch.as_tensor(sq_mean)
        self.margin_now = torch.as_tensor(margin_now)
        self.k_min = int(k_min)
        self.k_max = int(k_max)
        self.residual = bool(residual)
        self.shape = (int(self.mean.shape[0]), self.k_max - self.k_min + 1)

    def __len__(self):
        return self.shape[0]

    def __getitem__(self, pos):
        pos = torch.as_tensor(pos).long().reshape(-1)
        m = self.mean[pos].double()
        sq = self.sq_mean[pos].double()
        ok = torch.isfinite(m) & torch.isfinite(sq)
        m = torch.where(ok, m, torch.zeros_like(m))
        var = torch.where(ok, sq - m * m, torch.ones_like(m))
        if self.residual:
            m = m - torch.round(self.margin_now[pos].double())
        probs = bell_probs(m, var, self.k_min, self.k_max)
        probs = torch.where(ok.view(-1, 1), probs, torch.zeros_like(probs))
        return probs.float()


def attach_search_form(dataset, k_min: int, k_max: int, residual: bool):
    """Setzt `dataset.margin_form_teacher_ref` und gibt (SearchBellTable, Anteil der Zeilen mit
    Momenten) zurueck. Braucht `root_margin_mean`, `root_margin_sq_mean` (Knopf
    MOSAIC_CACHE_ROOT_MARGIN_MOMENTS=1) und `margin_now` im Datensatz. Verweis je Zeile
    (Zeile oder -1, Verschiebung 0, Vorzeichen +1)."""
    if getattr(dataset, "root_margin_mean", None) is None or \
            getattr(dataset, "root_margin_sq_mean", None) is None:
        raise ValueError("Form-Ziel aus der Suche ohne Felder 'root_margin_mean'/"
                         "'root_margin_sq_mean' (MOSAIC_CACHE_ROOT_MARGIN_MOMENTS=1 und Cache neu bauen)")
    if getattr(dataset, "margin_now", None) is None:
        raise ValueError("Form-Ziel aus der Suche ohne Feld 'margin_now' (MOSAIC_CACHE_MARGIN_DIST)")
    mean = dataset.root_margin_mean
    sq = dataset.root_margin_sq_mean
    n = int(mean.shape[0])
    valid = torch.isfinite(mean) & torch.isfinite(sq)
    rows = torch.arange(n, dtype=torch.long)
    pos = torch.where(valid, rows, torch.full_like(rows, -1))
    ref = torch.stack([pos, torch.zeros(n, dtype=torch.long), torch.ones(n, dtype=torch.long)], dim=1)
    dataset.margin_form_teacher_ref = ref.contiguous()
    table = SearchBellTable(mean, sq, dataset.margin_now, k_min, k_max, residual)
    frac = float(valid.float().mean().item()) if n else 0.0
    return table, frac
