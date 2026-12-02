# -*- coding: utf-8 -*-
"""par.4k (evaluations/PREREG_entity_value_target.md): selbstregelnde Verlustgewichte.

Bauform Unsicherheits-Gewichtung nach Kendall, Gal, Cipolla (2018, "Multi-Task Learning
Using Uncertainty to Weigh Losses"): je Kopf ein lernbarer Parameter s_i = log sigma_i^2.
Die Policy bleibt Bezug mit Gewicht 1 und ohne s.

Form je Kopf (EINE Form fuer alle Koepfe):

    exp(-s_i) * L_i + s_i / 2

Begruendung (Herleitung aus dem Paper, Gleichungen dort nicht in dieser Sitzung
nachgeschlagen, aus dem Gedaechtnis):
  * Kreuzentropie-Koepfe (Margin-Kopf, Punkte-Verteilungskopf): Kendall leiten fuer
    eine Softmax mit Temperatur sigma^2 her: L ~ (1/sigma^2) L_CE + log sigma; mit
    s = log sigma^2 ist das exp(-s) L + s/2, also genau diese Form.
  * MSE-Koepfe (skalarer Punkte-Kopf, Gegnerpunkte): Kendall Gauss-Fall
    (1/(2 sigma^2)) L + log sigma = 0,5 exp(-s) L + s/2. Mit t = s + ln 2 wird daraus
    exp(-t) L + t/2 - (ln 2)/2: dieselbe Form bis auf eine Konstante und eine
    Verschiebung des Parameters. Die Dynamik ist identisch, nur der Startwert von s,
    der ein bestimmtes Gewicht ergibt, verschiebt sich -- und den setzen wir ohnehin
    aus dem Handgewicht (unten).
  * Gleichgewicht: d/ds = 0 bei exp(-s) = 1 / (2 L). Beide Paper-Formen haben dieses
    Gleichgewicht; die oft benutzte Kurzform exp(-s) L + s (auch so in par.4k notiert)
    hat 1 / L, also doppeltes Gewicht gegenueber der Policy. Weil die Policy hier mit
    festem Gewicht 1 daneben steht, ist der Faktor nicht bedeutungslos; gewaehlt ist
    die Paper-Form.

Start: s_i = -ln(Handgewicht) (VALUE_WEIGHT bzw. --value-weight, POINTS_WEIGHT fuer
Punkte und Gegnerpunkte). Dann ist exp(-s_i) im ersten Schritt das bisherige Gewicht
(bis auf float32-Rundung), der Gradient in das Netz also der des Bestands; der Arm
unterscheidet sich vom Bestand nur dadurch, dass s_i lernt. Start bei 0 hiesse Gewicht 1
fuer Wert (5x) und Punkte (2x) ab dem ersten Schritt: ein Sprung, der mit dem Lernen
konfundiert waere.

Je Runde (Arm uncertainty_heads_rounds, nur Margin-Kopf): zusaetzlich s_r, r = 1..5,
Start 0. Wertterm je ZEILE der Runde r: exp(-(s_v + s_r)) * l + (s_v + s_r) / 2, gemittelt
ueber die gewichteten Zeilen des Batchs. Zusammengefasst je Runde:

    sum_r pi_r * ( exp(-(s_v + s_r)) * L_r + (s_v + s_r) / 2 ),   pi_r = W_r / sum W

(L_r = Mittel ueber die Zeilen der Runde r, W_r = ihre Gewichtssumme, pi_r ohne
Gradient; Runden ohne Zeile haben pi_r = 0 und tragen nichts bei). Bei s_r = 0 ist das
exakt der Kopfterm exp(-s_v) L + s_v / 2 (bis auf Rundung), wie par.4k es verlangt.
ABWEICHUNG vom Wortlaut "Summe_r exp(-s_r) L_r + s_r": die unbeschwerte Summe ueber die
Runden waere bei s_r = 0 rund fuenfmal der Kopfterm (nicht bitgleich) und gaebe jeder
Runde dasselbe Gewicht unabhaengig von ihrem Anteil -- die Rundenmischung verschoebe
sich, genau der Effekt, der mixqr gekostet hat (par.10.31). Mit pi_r bleibt die
Mischung, und das Gleichgewicht exp(-(s_v + s_r)) = 1 / (2 L_r) haengt nur vom
Restverlust der Runde ab, nicht von ihrem Anteil.
Bekannt: s_v und s_r sind nur als Summe bestimmt (eine flache Richtung s_v + d,
s_r - d). Fuer den Verlust bedeutungslos; berichtet wird deshalb das wirksame Gewicht
je Runde exp(-(s_v + s_r)).
"""
from __future__ import annotations

import math

import torch

LOSS_WEIGHTING_MODES = ("fixed", "uncertainty_heads", "uncertainty_heads_rounds")
NUM_ROUNDS = 5


class UncertaintyLossWeights:
    """Lernbare Log-Varianzen je Kopf (und optional je Runde fuer den Wertkopf).

    Kein nn.Module: die Parameter gehoeren nicht zum Modell (Checkpoint-Gewichte und
    ONNX-Export bleiben unveraendert), sondern in eine eigene Parametergruppe des
    Optimizers (Muster E2-Arm `margin_log_scale` in train.py)."""

    def __init__(self, init_weights: dict, per_round: bool = False, device="cpu"):
        if not init_weights:
            raise ValueError("mindestens ein Kopf noetig")
        for name, w in init_weights.items():
            if not (float(w) > 0.0):
                raise ValueError(f"Handgewicht fuer {name!r} muss > 0 sein, nicht {w!r}")
        self.head_names = tuple(init_weights.keys())
        self.log_var = torch.tensor([-math.log(float(init_weights[n])) for n in self.head_names],
                                    dtype=torch.float32, device=device, requires_grad=True)
        self.round_log_var = (torch.zeros(NUM_ROUNDS, dtype=torch.float32, device=device,
                                          requires_grad=True) if per_round else None)

    @property
    def per_round(self) -> bool:
        return self.round_log_var is not None

    def parameters(self) -> list:
        return [self.log_var] + ([self.round_log_var] if self.per_round else [])

    def _s(self, name: str):
        return self.log_var[self.head_names.index(name)]

    def head_term(self, name: str, loss):
        """exp(-s) * L + s / 2 fuer Kopf `name`."""
        s = self._s(name)
        return torch.exp(-s) * loss + 0.5 * s

    def value_rounds_term(self, l_r, w_r):
        """Wertterm je Runde (siehe Modulkopf). `l_r`, `w_r` [5] aus
        `margin_dist.margin_dist_loss_by_round`. Ohne gewichtete Zeile im Batch: 0."""
        if not self.per_round:
            raise RuntimeError("value_rounds_term ohne Rundenparameter")
        pi = (w_r / w_r.sum().clamp(min=1e-6)).detach()
        s = self._s("value") + self.round_log_var
        return (pi * (torch.exp(-s) * l_r + 0.5 * s)).sum()

    @torch.no_grad()
    def weights(self) -> dict:
        """Wirksame Gewichte exp(-s) je Kopf, bei Rundenparametern zusaetzlich das
        wirksame Wertgewicht je Runde exp(-(s_v + s_r))."""
        out = {n: float(torch.exp(-self.log_var[i])) for i, n in enumerate(self.head_names)}
        if self.per_round:
            s = self._s("value") + self.round_log_var
            out["value_by_round"] = [float(x) for x in torch.exp(-s).cpu()]
        return out

    @torch.no_grad()
    def log_vars(self) -> dict:
        out = {n: float(self.log_var[i]) for i, n in enumerate(self.head_names)}
        if self.per_round:
            out["round"] = [float(x) for x in self.round_log_var.cpu()]
        return out

    def state_dict(self) -> dict:
        return {"head_names": list(self.head_names),
                "log_var": self.log_var.detach().cpu().clone(),
                "round_log_var": (self.round_log_var.detach().cpu().clone()
                                  if self.per_round else None)}

    @torch.no_grad()
    def load_state_dict(self, state: dict) -> None:
        if list(state["head_names"]) != list(self.head_names):
            raise ValueError(f"Koepfe {state['head_names']} passen nicht zu {list(self.head_names)}")
        if (state.get("round_log_var") is not None) != self.per_round:
            raise ValueError("Rundenparameter passen nicht zum Arm")
        self.log_var.copy_(state["log_var"].to(self.log_var.device))
        if self.per_round:
            self.round_log_var.copy_(state["round_log_var"].to(self.round_log_var.device))
