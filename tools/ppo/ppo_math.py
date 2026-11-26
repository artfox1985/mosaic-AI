# -*- coding: utf-8 -*-
"""Rechenbausteine der PPO-Schleife, ohne Engine und ohne Netzklasse.

Alles hier ist mit einem handgerechneten Beispiel pruefbar (tools/tests/test_ppo_math.py).

Konventionen:
  * Maske: bool-Tensor [B, A], True = legal. Illegale Logits werden auf MASK_FILL gesetzt
    (endlich statt -inf, damit 0 * log 0 nie NaN ergibt).
  * Werte und Belohnungen aus Sicht des Spielers, der entscheidet (Ego, wie die Netz-Merkmale).
  * Value-Skalar aus dem WDL-Kopf: der Kopf hat zwei Logits, `forward` bildet
    `value = 2 * softmax(wdl)[:, 1] - 1` (engine/py/neural_net.py, Mosaic2DNet.forward, Zweig
    value_head_variant == "wdl"), also 2*p_sieg - 1. Weil die Partie kein Unentschieden kennt
    (engine/src/game.rs determine_winner: Gleichstand entscheidet first_player_next_round),
    ist das genau der Erwartungswert der Belohnung in {-1, +1} und damit die passende Baseline.
"""
from __future__ import annotations

import math

import numpy as np
import torch
import torch.nn.functional as F

MASK_FILL = -1.0e9


# ---------------------------------------------------------------------------
# Verteilungen ueber maskierte Logits
# ---------------------------------------------------------------------------

def masked_log_probs(logits: torch.Tensor, mask: torch.Tensor, temperature=1.0) -> torch.Tensor:
    """log-Softmax ueber die legalen IDs; illegale bekommen ~MASK_FILL.

    `temperature`: Zahl (fuer alle Zeilen) oder Tensor [B] (je Zeile, z.B. je Phase).
    """
    if isinstance(temperature, torch.Tensor):
        logits = logits / temperature.to(logits.device, logits.dtype).unsqueeze(-1)
    elif temperature != 1.0:
        logits = logits / temperature
    return F.log_softmax(logits.masked_fill(~mask, MASK_FILL), dim=-1)


def masked_entropy(logp: torch.Tensor, mask: torch.Tensor) -> torch.Tensor:
    """Entropie je Zeile, nur ueber legale IDs summiert."""
    p = logp.exp()
    return -(torch.where(mask, p * logp, torch.zeros_like(logp))).sum(dim=-1)


def masked_kl(logp_from: torch.Tensor, logp_to: torch.Tensor, mask: torch.Tensor) -> torch.Tensor:
    """KL(from || to) je Zeile, nur ueber legale IDs: sum p_from * (log p_from - log p_to)."""
    p = logp_from.exp()
    return torch.where(mask, p * (logp_from - logp_to), torch.zeros_like(logp_from)).sum(dim=-1)


def anchor_kl(logp_policy: torch.Tensor, logp_ref: torch.Tensor, mask: torch.Tensor,
              direction: str) -> torch.Tensor:
    """KL-Anker zur Startpolicy.

    `ref_to_policy` = KL(ref || policy): bestraft, wenn die Policy Zuege verliert, die das
    Startnetz mag ("nichts vergessen", massendeckend). `policy_to_ref` = KL(policy || ref):
    bestraft Zuege, die das Startnetz nicht spielen wuerde (modussuchend, die RLHF-Form).
    """
    if direction == "ref_to_policy":
        return masked_kl(logp_ref, logp_policy, mask)
    if direction == "policy_to_ref":
        return masked_kl(logp_policy, logp_ref, mask)
    raise ValueError(f"unbekannte KL-Richtung {direction!r}")


# ---------------------------------------------------------------------------
# GAE
# ---------------------------------------------------------------------------

def compute_gae(rewards: np.ndarray, values: np.ndarray, bootstrap_value: float,
                gamma: float, lam: float, cut: np.ndarray | None = None) -> tuple[np.ndarray, np.ndarray]:
    """GAE fuer EINE Trajektorie eines Spielers (seine eigenen Entscheidungen, in Reihenfolge).

    `rewards[t]` folgt auf Entscheidung t (bei PPO hier: nur die letzte traegt den Ausgang),
    `bootstrap_value` ist der Wert nach der letzten Entscheidung (0 bei Partieende).
    Rueckgabe (advantages, returns), returns = advantages + values.
    `cut[t]` True (Ausflug an Entscheidung t): die Spur reicht NICHT ueber t zurueck, Entscheidung
    t-1 stuetzt sich auf values[t] statt auf die Folgen des Zufallszugs (Ausflugs-Lauf,
    PREREG_critic_excursions.md).
    """
    rewards = np.asarray(rewards, dtype=np.float64)
    values = np.asarray(values, dtype=np.float64)
    T = len(values)
    if len(rewards) != T:
        raise ValueError("rewards und values muessen gleich lang sein")
    adv = np.zeros(T, dtype=np.float64)
    last = 0.0
    for t in range(T - 1, -1, -1):
        next_v = bootstrap_value if t == T - 1 else values[t + 1]
        if cut is not None and t + 1 < T and cut[t + 1]:
            last = 0.0
        delta = rewards[t] + gamma * next_v - values[t]
        last = delta + gamma * lam * last
        adv[t] = last
    return adv, adv + values


def terminal_trajectory_gae(values: np.ndarray, outcome: float, gamma: float, lam: float):
    """Sonderfall der Partie: Belohnung nur nach der letzten eigenen Entscheidung."""
    rewards = np.zeros(len(values), dtype=np.float64)
    if len(values):
        rewards[-1] = outcome
    return compute_gae(rewards, values, 0.0, gamma, lam)


# ---------------------------------------------------------------------------
# Verluste
# ---------------------------------------------------------------------------

def clipped_policy_loss(logp_new: torch.Tensor, logp_old: torch.Tensor, adv: torch.Tensor,
                        clip: float) -> tuple[torch.Tensor, dict]:
    """PPO-Clip-Ziel (negiert, zum Minimieren) plus Diagnose (clipfrac, approx_kl)."""
    log_ratio = logp_new - logp_old
    ratio = log_ratio.exp()
    surr1 = ratio * adv
    surr2 = ratio.clamp(1.0 - clip, 1.0 + clip) * adv
    loss = -torch.min(surr1, surr2).mean()
    with torch.no_grad():
        clipfrac = ((ratio - 1.0).abs() > clip).float().mean().item()
        # k3-Schaetzer (Schulman): (r - 1) - log r, nichtnegativ und erwartungstreu.
        approx_kl = ((ratio - 1.0) - log_ratio).mean().item()
    return loss, {"clipfrac": clipfrac, "approx_kl": approx_kl}


def wdl_value_loss(wdl_logits: torch.Tensor, returns: torch.Tensor) -> torch.Tensor:
    """Value-Verlust fuer den WDL-Kopf: weiche Kreuzentropie gegen p_sieg = (R + 1) / 2.

    Haelt den Kopf eine Wahrscheinlichkeit (wie sein Ueberwachungsziel in train.py), statt
    den Skalar per MSE zu ziehen. Spalte 1 = Sieg (Mosaic2DNet.forward: softmax[:, 1:2]).
    """
    p_win = ((returns + 1.0) * 0.5).clamp(0.0, 1.0)
    target = torch.stack([1.0 - p_win, p_win], dim=-1)
    return -(target * F.log_softmax(wdl_logits, dim=-1)).sum(dim=-1).mean()


def scalar_value_loss(values: torch.Tensor, returns: torch.Tensor) -> torch.Tensor:
    """MSE fuer einen Tanh-Value-Kopf (Altform)."""
    return F.mse_loss(values, returns)


# ---------------------------------------------------------------------------
# Gewichtsplan des KL-Ankers
# ---------------------------------------------------------------------------

def kl_weight(update: int, schedule: str, start: float, end: float,
              decay_updates: int, half_life_updates: float) -> float:
    """Gewicht des KL-Ankers in Update `update` (0-basiert).

    constant:    immer `start`.
    linear:      von `start` linear auf `end` ueber `decay_updates`, danach `end`.
    exponential: `end + (start - end) * 0.5 ** (update / half_life_updates)`.
    """
    if schedule == "constant":
        return float(start)
    if schedule == "linear":
        if decay_updates <= 0:
            return float(end)
        frac = min(max(update / decay_updates, 0.0), 1.0)
        return float(start + (end - start) * frac)
    if schedule == "exponential":
        if half_life_updates <= 0:
            return float(end)
        return float(end + (start - end) * math.pow(0.5, update / half_life_updates))
    raise ValueError(f"unbekannter KL-Plan {schedule!r}")


def normalize(x: torch.Tensor, eps: float = 1e-8) -> torch.Tensor:
    if x.numel() < 2:
        return x
    return (x - x.mean()) / (x.std() + eps)
