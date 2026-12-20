"""Parametrischer Rest-Margin-Kopf (`ParametricMarginLogits`) samt Konstanten, aus `entity_towers_net.py`
ausgelagert (reine Verschiebung, 2026-12-20, `docs/test_review_2026-12-19/dead_arm_removal_plan.md` Schritt 3).
Das gemeinsame Netz (`neural_net.py`, `value_head_param`), `tools/round_block_forms.py` und die g3-Linie benutzen
die Klasse; sie bleibt, wenn das Tuerme-Netz zurueckgebaut wird."""
from __future__ import annotations

import math

import torch
import torch.nn as nn
import torch.nn.functional as F

from neural_net import VALUE_HEAD_PARAM_MODES

# g2-b51 (par.5e): Kopfformen (VALUE_HEAD_PARAM_MODES, seit g3-b09 in neural_net.py); Code im Puffer
# `value_head.3.param_mode`.
# Untergrenze der Skala in Punkten (Schutz gegen s -> 0; Festlegung des Baus, kein Messwert).
PARAM_SCALE_MIN = 0.1
# Start: Streuung der unbedingten Rest-Margin, 20,8 Punkte (par.5d/par.5e); Logistik s = sd*sqrt(3)/pi.
PARAM_START_SD = 20.8
# Untergrenze der Bereichsmasse vor dem Logarithmus (gegen log(0)).
PARAM_MASS_MIN = 1e-30


def _inv_softplus(y: float) -> float:
    return float(y + math.log(-math.expm1(-y)))


class ParametricMarginLogits(nn.Module):
    """g2-b51 (PREREG_entity_shared_base_towers.md par.5e): Parameter [B, P] -> Logits [B, K].

    logit_k = log(F(k + 0,5) - F(k - 0,5)), F die (zweiteilige) logistische Verteilungs-
    funktion mit Lage mu (Rest-Margin-Punkte) und Skala s = softplus(roh) + PARAM_SCALE_MIN;
    unterster und oberster Bereich offen. "logistic": P = 2 (mu, s). "logistic2": P = 3 (mu,
    s_links, s_rechts), Dichte A g((x-mu)/s_Seite) mit A = 2/(s_l+s_r), stetig am Gipfel.
    Masse links des Gipfels a*sigmoid(z_l), rechts ueber die Gegenseite b*sigmoid(-z_r)
    (a = 2 s_l/(s_l+s_r), b = 2 s_r/(s_l+s_r)), damit Schwaenze nicht ausloeschen. Alle
    Zwischenwerte endlich (offene Raender per `torch.where`, nicht per inf)."""

    def __init__(self, k_min: int, k_max: int, mode: str):
        super().__init__()
        if mode not in VALUE_HEAD_PARAM_MODES:
            raise ValueError(f"value_head_param {mode!r} unbekannt (erlaubt: {VALUE_HEAD_PARAM_MODES})")
        self.mode = mode
        self.n_params = 2 if mode == "logistic" else 3
        self.register_buffer("param_mode", torch.tensor(VALUE_HEAD_PARAM_MODES.index(mode) + 1,
                                                        dtype=torch.long))
        self.register_buffer("bin_centers", torch.arange(int(k_min), int(k_max) + 1,
                                                         dtype=torch.float32), persistent=False)

    def scales(self, params):
        s_l = F.softplus(params[:, 1:2]) + PARAM_SCALE_MIN
        s_r = s_l if self.n_params == 2 else F.softplus(params[:, 2:3]) + PARAM_SCALE_MIN
        return s_l, s_r

    def forward(self, params):
        mu = params[:, 0:1]
        s_l, s_r = self.scales(params)
        k = self.bin_centers.view(1, -1).to(params.dtype)
        lo, hi = k - 0.5, k + 0.5
        tot = s_l + s_r
        a, b = 2.0 * s_l / tot, 2.0 * s_r / tot
        n_bins = k.shape[1]
        idx = torch.arange(n_bins, device=params.device).view(1, -1)
        first, last = idx == 0, idx == n_bins - 1
        zero = torch.zeros_like(lo + mu)
        # F(lo) links des Gipfels, G(hi) = 1 - F(hi) rechts des Gipfels; offene Raender: 0.
        f_lo_left = torch.where(first, zero, a * torch.sigmoid((lo - mu) / s_l))
        f_hi_left = a * torch.sigmoid((hi - mu) / s_l)
        g_lo_right = b * torch.sigmoid(-(lo - mu) / s_r)
        g_hi_right = torch.where(last, zero, b * torch.sigmoid(-(hi - mu) / s_r))
        left = f_hi_left - f_lo_left               # Bereich ganz links des Gipfels
        right = g_lo_right - g_hi_right            # Bereich ganz rechts des Gipfels
        straddle = 1.0 - f_lo_left - g_hi_right    # Gipfel liegt im Bereich
        mass = torch.where(hi <= mu, torch.where(last, 1.0 - f_lo_left, left),
                           torch.where(lo >= mu, torch.where(first, 1.0 - g_hi_right, right),
                                       straddle))
        return torch.log(mass.clamp(min=PARAM_MASS_MIN))
