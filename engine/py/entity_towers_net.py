"""Entity-Netz mit geteilter Basis und zwei Tuermen (Arm g2-b35,
evaluations/PREREG_entity_shared_base_towers.md par.3).

EIN Netz, drei Teile:

* **S1, geteilte Basis:** Token-Rumpf (`conv`, `EntityCellTrunk`) und Flach-Zweig
  (`flat_branch`), also alles VOR der Fusion. Auf ihrer Verkettung sitzt der `points`-Kopf
  (`points_head`, Eingang 36 * d_model + hidden_size).
* **S2, Policy-Turm:** eigene Fusion (`fusion`, Name wie im gemeinsamen Netz) plus `policy_head`.
* **S3, Wert-Turm:** eigene Fusion (`value_fusion`) plus Wert-Seite (`value_head`, beim
  Margin-Kopf samt Puffern, dazu die A1/A2-Rundenbloecke `margin_round_heads`).

`opp_points` gibt es im Bestand (g2-b35) nicht; nur der Arm g2-b39 (par.5b) legt ihn mit
`opp_points_head=True` an der geteilten Basis an, NUR fuer das Training (der Export laesst ihn
weg). Den Mondkopf gibt es nicht (K7: neue Netze ohne; seine Zuordnung zu S2 oder S3 waere ein
eigener Entscheid).

g2-b11 (par.5b): `value_head_hidden` (None = value_hidden = 64, Bestand bitgleich) setzt die
versteckte Breite des Wert-HAUPTkopfs; points-Kopf und Rundenbloecke behalten value_hidden. Die
Breite steht nur in den Gewichten (`towers_value_head_hidden_from_state`).

Gradient (par.3 Punkt 2, Variante c): `points` und Policy erreichen S1; S3 liest S1 ueber
`base.detach()`, der Wert schreibt nichts in die Basis. Die Rundenbloecke lesen wie im
gemeinsamen Netz die ABGEKOPPELTEN Rumpf-Features, hier den Ausgang der Wert-Fusion.

Zwei Trainingsphasen (train.py `--towers-phase`): Phase 1 trainiert, was ein Verlustgewicht
ungleich 0 hat (Rezept: Wertgewicht 0, S3 ruht); Phase 2 friert S1, S2 und den `points`-Kopf
ein (`freeze_base_and_policy`: requires_grad aus, die eingefrorenen Module bleiben auch nach
`model.train()` im eval-Modus, damit BatchNorm weder mit Batch-Statistik rechnet noch seine
Laufstatistik verschiebt; LayerNorm des Rumpfs hat keine Laufstatistik, Dropout gibt es im
Netz nicht).

Warmstart aus einem gemeinsamen Entity-Checkpoint (par.3 Punkt 3): `towers_state_from_joint`
kopiert dessen Fusion nach `fusion` UND `value_fusion` und laesst `points_head`/
`opp_points_head` weg (der `points`-Kopf startet neu). Damit rechnet das Netz beim Start fuer
Policy und Wert-Seite dasselbe wie der Ausgangs-Checkpoint
(Test `test_entity_towers_net.py` im Test-Review 2026-12-19 entfernt, Tuerme-Arm geschlossen).

Erkennung im Checkpoint: Marker-Puffer `neural_net.TOWERS_MARKER_KEY`; `neural_net.
build_model_from_checkpoint` baut damit diese Klasse. ADDITIV: `MosaicEntityNet` und alle
alten Checkpoints/ONNX bleiben unveraendert.

Breite der Wert-Fusion (g2-b36 bis g2-b38, PREREG_entity_shared_base_towers.md par.5b):
Konstruktorargument `value_width` (None = hidden_size, Bestand bitgleich), beide Schichten der
Wert-Fusion gleich breit; Wertkopf und Rundenbloecke lesen dann `value_width` Eingaenge. Die
Breite steht in den Gewichten (`towers_value_width_from_state`) und als Dokumentationsfeld
`towers_value_width` im Checkpoint (`towers_value_width_from_checkpoint` prueft beides
gegeneinander). Kaltstart des Wert-Turms (train.py `--towers-value-init cold`): S3 faellt aus dem
geladenen Zustand heraus (`towers_state_without_value_tower`) und behaelt die Initialisierung
des Konstruktors, also die des Lauf-Seeds.

Folgearme par.5c/par.5e (alle Schalter mit Default = Bestand, bitgleich):
* g2-b44/g2-b46: Klassenattribut `value_base_grad_scale` (None = `base.detach()`, Bestand). Mit
  einem Faktor s in (0, 1] liest S3 die Basis mit Gradient mal s (`_GradScale`); die Vorwaerts-
  werte bleiben gleich. Kein Puffer, steht nicht im state_dict (Trainings-Einstellung, train.py
  `--towers-value-base-grad-scale`). Phase 2 friert dann nur S2 und die Koepfe auf S1 ein
  (`freeze_base_and_policy(freeze_base=False)`), die Basis lernt mit.
* g2-b46 Abschnitt B: `freeze_value_tower()` friert S3 ein (requires_grad aus, eval-Modus).
* g2-b45: `value_block=True` legt eine Kopie des LETZTEN Entity-Blocks samt Schluss-LayerNorm
  fuer S3 an (`value_conv_block`, `value_conv_norm`); S3 liest dann die Tokens dieser Kopie
  (auf dem Ausgang der vorderen Bloecke) statt der Basis-Tokens, der Flach-Zweig bleibt geteilt.
  Start als Kopie: `towers_state_with_value_block_copy`.
* g2-b51: `value_head_param` ("logistic" = Lage und Skala, "logistic2" = Lage und zwei Skalen)
  ersetzt die 111 freien Logits durch eine diskretisierte Logistik (`ParametricMarginLogits`);
  der Ausgang `margin_logits` behaelt Form und Bedeutung.
Erkennung im Checkpoint fuer beide Bauformen: `towers_model_kwargs_from_state`.
"""
from __future__ import annotations

import copy
import math

import torch
import torch.nn as nn
import torch.nn.functional as F

from config import HIDDEN_SIZE, MARGIN_ROUND_BLOCKS, NUM_ACTIONS, POINTS_DIST_BINS
from neural_net import (MosaicEntityNet, NUM_PLANES_CHANNELS, TOWERS_MARKER_KEY,
                        is_towers_state_dict,
                        # g3-b09: eine Quelle fuer Formen und Formpuffer (auch am gemeinsamen Netz)
                        VALUE_HEAD_PARAM_MODES, VALUE_HEAD_PARAM_KEY)

# Parameter-Praefixe je Teil (state_dict-Namen). "fusion." trifft NICHT "value_fusion.".
# "opp_points_head." nur bei g2-b39 belegt (Kopf an der Basis); "points_head." trifft ihn nicht.
# "value_conv_block."/"value_conv_norm." nur bei g2-b45 belegt (eigener Rumpf-Block des Werts).
BASE_PREFIXES = ("conv.", "flat_branch.", "points_head.", "opp_points_head.")  # S1
POLICY_TOWER_PREFIXES = ("fusion.", "policy_head.")                           # S2
VALUE_TOWER_PREFIXES = ("value_fusion.", "value_head.", "margin_round_heads.",
                        "value_conv_block.", "value_conv_norm.")              # S3
FROZEN_IN_PHASE2_PREFIXES = BASE_PREFIXES + POLICY_TOWER_PREFIXES
# g2-b44: in Phase 2 mit lernender Basis eingefroren: S2 und die Koepfe auf S1 (ihr Gewicht ist
# in Phase 2 ohnehin 0, sie bekaemen keinen Gradienten).
FROZEN_WITH_TRAINABLE_BASE_PREFIXES = ("points_head.", "opp_points_head.") + POLICY_TOWER_PREFIXES

# g2-b51 (par.5e): Kopfformen (VALUE_HEAD_PARAM_MODES, seit g3-b09 in neural_net.py); Code im Puffer
# `value_head.3.param_mode`.
# Untergrenze der Skala in Punkten (Schutz gegen s -> 0; Festlegung des Baus, kein Messwert).
PARAM_SCALE_MIN = 0.1
# Start: Streuung der unbedingten Rest-Margin, 20,8 Punkte (par.5d/par.5e); Logistik s = sd*sqrt(3)/pi.
PARAM_START_SD = 20.8
# Untergrenze der Bereichsmasse vor dem Logarithmus (gegen log(0)).
PARAM_MASS_MIN = 1e-30


class _GradScale(torch.autograd.Function):
    """Identitaet vorwaerts, Gradient mal `scale` rueckwaerts (g2-b44)."""

    @staticmethod
    def forward(ctx, x, scale):
        ctx.scale = float(scale)
        return x.view_as(x)

    @staticmethod
    def backward(ctx, grad):
        return grad * ctx.scale, None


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


# Start des Wert-Turms in Phase 2 (train.py --towers-value-init): "copy" = aus dem geladenen
# Checkpoint (Bestand), "cold" = S3 neu mit dem Seed des Laufs (par.5b).
VALUE_INIT_COPY = "copy"
VALUE_INIT_COLD = "cold"
VALUE_INIT_MODES = (VALUE_INIT_COPY, VALUE_INIT_COLD)
# Dokumentationsfeld im Checkpoint; massgeblich ist die Form von value_fusion.0.weight.
VALUE_WIDTH_FIELD = "towers_value_width"


class MosaicEntityTowersNet(MosaicEntityNet):
    """Geteilte Basis (S1) plus Policy-Turm (S2) plus Wert-Turm (S3), Modulkopf.

    Gleiche Eingaenge wie `MosaicEntityNet`, gleiche Ausgangsnamen und -reihenfolge
    (`output_names()`), ohne `moon` und (ausser bei g2-b39, `opp_points_head=True`) ohne
    `opp_points`."""

    _frozen_base = False

    # Sonden-Schalter (tools/probes/entity_role_ablation_probe.py, Nutzungskarte der Breite,
    # PREREG_entity_g2_window.md): True = Bestand, der Wert-Turm liest `base.detach()`. Nur die
    # Sonde setzt ihn VORUEBERGEHEND auf False, damit der Gradient des Werts die Basis erreicht
    # und die Karte messen kann, was der Wert-Turm LIEST. Klassenattribut, kein Puffer: steht
    # nicht im state_dict, der ONNX-Graph (Tracing mit True) und Training bleiben bitgleich; die
    # Vorwaertswerte haengen nicht am Schalter (detach aendert keine Werte).
    detach_value_base = True
    # g2-b44/g2-b46: Gradient des Werts in die Basis mal diesem Faktor; None = Bestand (detach).
    # Klassenattribut, train.py setzt es am Objekt; kein Puffer, Export und state_dict unberuehrt.
    value_base_grad_scale = None
    _frozen_policy_only = False   # g2-b44: Phase 2 mit lernender Basis
    _frozen_value = False         # g2-b46 Abschnitt B: S3 fest

    _row_info_supported = False   # Schritt B (par.4i-h-8): Reihen-Info nur am gemeinsamen Netz

    def __init__(self, input_size, num_actions=NUM_ACTIONS, hidden_size=HIDDEN_SIZE,
                 d_model=48, entity_layers=2, entity_heads=4,
                 planes_channels=NUM_PLANES_CHANNELS, value_hidden=64,
                 points_dist_bins=POINTS_DIST_BINS, opp_points_head=False, moon_head=False,
                 value_width=None, value_head_hidden=None, value_block=False,
                 value_head_param=None, **kwargs):
        if value_head_param is not None and value_head_param not in VALUE_HEAD_PARAM_MODES:
            raise ValueError(f"MosaicEntityTowersNet: value_head_param={value_head_param!r}, "
                             f"erlaubt None oder {VALUE_HEAD_PARAM_MODES}")
        if value_width is not None and int(value_width) < 1:
            raise ValueError(f"MosaicEntityTowersNet: value_width={value_width!r}, erwartet >= 1")
        if value_head_hidden is not None and int(value_head_hidden) < 1:
            raise ValueError(f"MosaicEntityTowersNet: value_head_hidden={value_head_hidden!r}, "
                             f"erwartet >= 1")
        if moon_head:
            raise ValueError("MosaicEntityTowersNet: kein Mondkopf (K7; Zuordnung zu S2/S3 nicht "
                             "entschieden)")
        super().__init__(input_size, num_actions=num_actions, hidden_size=hidden_size,
                         d_model=d_model, entity_layers=entity_layers, entity_heads=entity_heads,
                         planes_channels=planes_channels, value_hidden=value_hidden,
                         points_dist_bins=points_dist_bins, opp_points_head=False,
                         moon_head=False, **kwargs)
        # Breite der Verkettung Token-Rumpf (36 Zellen x d_model) plus Flach-Zweig = Eingang
        # der beiden Fusionen und des points-Kopfs.
        self.base_width = 36 * int(d_model) + int(hidden_size)
        # Breite der Wert-Fusion (par.5b); None = hidden_size, dann ist der Bau bitgleich zum
        # Stand vor dem Knopf (gleiche Module, gleiche Initialisierungsfolge).
        self.value_width = int(hidden_size) if value_width is None else int(value_width)
        vw = self.value_width
        # S3: eigene Fusion, Bauform Schicht fuer Schicht wie `fusion` (Mosaic2DNet.__init__),
        # damit der Warmstart sie als Kopie der gemeinsamen Fusion laden kann (nur bei
        # value_width == hidden_size; sonst Kaltstart).
        self.value_fusion = nn.Sequential(
            nn.Linear(self.base_width, vw),
            nn.BatchNorm1d(vw),
            nn.ReLU(),
            nn.Linear(vw, vw),
            nn.ReLU(),
        )
        # S1: points-Kopf auf der Verkettung statt auf dem Fusions-Ausgang; Bauform sonst wie
        # im Elternteil (Skalar mit Tanh oder Verteilung mit points_dist_bins Logits). Ersetzt
        # das vom Elternteil angelegte Modul (gleicher Name, andere Eingangsbreite).
        if self.points_dist_bins > 0:
            self.points_head = nn.Sequential(
                nn.Linear(self.base_width, value_hidden), nn.ReLU(),
                nn.Linear(value_hidden, self.points_dist_bins))
        else:
            self.points_head = nn.Sequential(
                nn.Linear(self.base_width, value_hidden), nn.ReLU(),
                nn.Linear(value_hidden, 1), nn.Tanh())
        # Wert-Seite auf die Breite der Wert-Fusion: der Elternteil hat Wertkopf und
        # Rundenbloecke mit hidden_size Eingaengen angelegt; bei abweichender Breite werden sie
        # hier (nach value_fusion und points_head) in derselben Bauform neu angelegt. Gleiche
        # Modulnamen, also gleiche state_dict-Schluessel, nur andere Formen.
        if vw != int(hidden_size):
            self._rebuild_value_side(int(value_hidden))
        # Eingangsbreite der Rundenbloecke = Breite der Wert-Fusion; die A1-Sonde liest das
        # (tools/probes/round_block_probe.py `_round_block_dims[0]`). Bei vw == hidden_size
        # derselbe Wert wie im Elternteil.
        self._round_block_dims = (vw, int(value_hidden))
        # g2-b11 (par.5b): versteckte Breite des Wert-HAUPTkopfs. None oder gleich value_hidden =
        # Bestand (kein Modul neu, Initialisierungsfolge unveraendert). Sonst wird nur `value_head`
        # neu angelegt; points-Kopf und Rundenbloecke behalten value_hidden (`_round_block_dims`
        # oben), die Eingangsbreite (Wert-Fusion, bei A2 plus Rundenverteilungen) bleibt.
        self.value_head_hidden = int(value_hidden) if value_head_hidden is None else int(value_head_hidden)
        if self.value_head_hidden != int(value_hidden):
            self._rebuild_value_head_hidden(self.value_head_hidden)
        # g2-b51 (par.5e): parametrischer Wertkopf. None = Bestand (nichts neu angelegt). Sonst
        # wird nur `value_head` neu gebaut (Eingang und versteckte Breite wie vorher, Ausgang P
        # Parameter, dahinter die gerechneten K Logits); angelegt NACH der Wert-Fusion, damit
        # diese beim selben Seed wie bei g2-b38 initialisiert wird (Paarung).
        self.value_head_param = value_head_param
        if value_head_param is not None:
            self._rebuild_value_head_param(value_head_param)
        # g2-b39 (par.5b): opp_points-Kopf an der geteilten Basis, NUR im Training (der Export
        # laesst ihn weg, tools/export_towers_onnx.py). Bauform wie der skalare points-Kopf auf S1
        # (Eingang base_width). Angelegt ZULETZT, damit alle anderen Module beim selben Seed so
        # initialisiert werden wie ohne den Kopf (gepaarter Vergleich gegen g2-b35).
        self.has_opp_points_head = bool(opp_points_head)
        if self.has_opp_points_head:
            self.opp_points_head = nn.Sequential(
                nn.Linear(self.base_width, value_hidden), nn.ReLU(),
                nn.Linear(value_hidden, 1), nn.Tanh())
        # g2-b45 (par.5c): eigener oberster Rumpf-Block fuer S3, Bauform = Kopie des letzten
        # Entity-Blocks samt Schluss-LayerNorm (deepcopy zieht keine Zufallszahlen, alle anderen
        # Module bleiben beim selben Seed gepaart). Die Gewichte kommen beim Start aus dem
        # Checkpoint (`towers_state_with_value_block_copy`).
        self.has_value_block = bool(value_block)
        if self.has_value_block:
            self.value_conv_block = copy.deepcopy(self.conv.blocks[-1])
            self.value_conv_norm = copy.deepcopy(self.conv.norm)
        self.register_buffer(TOWERS_MARKER_KEY, torch.ones(1))

    def _rebuild_value_head_param(self, mode: str):
        """g2-b51: `value_head` = Linear(Eingang, versteckt), ReLU, Linear(versteckt, P),
        ParametricMarginLogits. Start mu = 0, s = PARAM_START_SD * sqrt(3) / pi fuer jede Eingabe
        (letzte Schicht Gewicht 0, Bias auf den Startwert)."""
        if self.value_head_variant != "margin":
            raise ValueError("value_head_param (g2-b51) nur mit dem Margin-Kopf")
        ks = self.margin_k_range
        logits = ParametricMarginLogits(int(ks[0]), int(ks[-1]), mode)
        in_features = int(self.value_head[0].in_features)
        hidden = int(self.value_head[0].out_features)
        last = nn.Linear(hidden, logits.n_params)
        s0 = PARAM_START_SD * math.sqrt(3.0) / math.pi
        with torch.no_grad():
            last.weight.zero_()
            last.bias.zero_()
            last.bias[1:] = _inv_softplus(s0 - PARAM_SCALE_MIN)
        self.value_head = nn.Sequential(nn.Linear(in_features, hidden), nn.ReLU(), last, logits)

    def _value_input(self, t):
        """Was S3 von der Basis liest: Bestand `t.detach()` (bzw. `t` in der Sonde); mit
        `value_base_grad_scale` s derselbe Wert mit Gradient mal s (g2-b44/g2-b46)."""
        s = self.value_base_grad_scale
        if s is None:
            return t.detach() if self.detach_value_base else t
        if float(s) == 1.0 or torch.jit.is_tracing() or not torch.is_grad_enabled():
            return t
        return _GradScale.apply(t, float(s))

    def _trunk_tokens_with_prefix(self, x_planes_in):
        """g2-b45: Token-Rumpf wie `EntityCellTrunk.forward`, gibt zusaetzlich den Eingang des
        letzten Blocks zurueck. (Basis-Tokens [B, 36, d], Prefix [B, 36, d])."""
        t = self.conv
        b = x_planes_in.shape[0]
        x = x_planes_in.reshape(b, t.in_channels, 36).transpose(1, 2)
        x = t.embed(x) + t.pos
        for blk in t.blocks[:-1]:
            x = blk(x)
        return t.norm(t.blocks[-1](x)), x

    def _base_and_value_input(self, x_planes_in, x_flat_in):
        """(base, value_in): base = S1-Verkettung; value_in = was die Wert-Fusion liest."""
        if not self.has_value_block:
            base = self.shared_base(x_planes_in, x_flat_in)
            return base, self._value_input(base)
        tok, prefix = self._trunk_tokens_with_prefix(x_planes_in)
        f = self.flat_branch(x_flat_in)
        base = torch.cat([tok.flatten(1), f], dim=1)
        v_tok = self.value_conv_norm(self.value_conv_block(self._value_input(prefix)))
        return base, torch.cat([v_tok.flatten(1), self._value_input(f)], dim=1)

    def _rebuild_value_head_hidden(self, head_hidden: int):
        """g2-b11: `value_head` mit `head_hidden` versteckten Einheiten statt value_hidden; Eingang
        und Ausgang wie das vorhandene Modul (Breite der Wert-Fusion bzw. bei A2 plus
        Rundenverteilungen; 2 Logits, K Bereiche oder 1 mit Tanh)."""
        in_features = int(self.value_head[0].in_features)
        out_features = int(self.value_head[2].out_features)
        layers = [nn.Linear(in_features, head_hidden), nn.ReLU(), nn.Linear(head_hidden, out_features)]
        if self.value_head_variant not in ("wdl", "margin"):
            layers.append(nn.Tanh())
        self.value_head = nn.Sequential(*layers)

    def _rebuild_value_side(self, value_hidden: int):
        """Wertkopf (und bei A1/A2 die Rundenbloecke) mit `value_width` Eingaengen, Bauform wie
        in `Mosaic2DNet.__init__` bzw. `_add_round_blocks` (dort mit hidden_size). Die Puffer des
        Margin-Kopfs (`margin_k_range`, `margin_residual`, `margin_leaf_mode`,
        `margin_round_mode`) hat der Elternteil schon angelegt; sie haengen nicht an der Breite."""
        vw = self.value_width
        if self.value_head_variant == "wdl":
            self.value_head = nn.Sequential(nn.Linear(vw, value_hidden), nn.ReLU(),
                                            nn.Linear(value_hidden, 2))
        elif self.value_head_variant == "margin":
            k_bins = int(self.margin_k_range.numel())
            value_in = vw + (MARGIN_ROUND_BLOCKS * k_bins if self.margin_round_blocks == "feed" else 0)
            self.value_head = nn.Sequential(nn.Linear(value_in, value_hidden), nn.ReLU(),
                                            nn.Linear(value_hidden, k_bins))
        else:
            self.value_head = nn.Sequential(nn.Linear(vw, value_hidden), nn.ReLU(),
                                            nn.Linear(value_hidden, 1), nn.Tanh())
        if self.margin_round_blocks != "none":
            k_bins = int(self.margin_k_range.numel())
            self.margin_round_heads = nn.ModuleList([
                nn.Sequential(nn.Linear(vw, value_hidden), nn.ReLU(),
                              nn.Linear(value_hidden, k_bins))
                for _ in range(MARGIN_ROUND_BLOCKS)])

    # ------------------------------------------------------------------ Vorwaerts
    def shared_base(self, x_planes_in, x_flat_in):
        """S1: Verkettung von Token-Rumpf (abgeflacht) und Flach-Zweig, [B, base_width]."""
        c = self.conv(x_planes_in).flatten(1)
        f = self.flat_branch(x_flat_in)
        return torch.cat([c, f], dim=1)

    def forward(self, x_planes, x_flat=None):
        # Eingangsbehandlung wortgleich zu Mosaic2DNet.forward (Nullen ohne x_flat, Schnitt
        # auf Modellbreite ausserhalb des Tracings, Skalierung nur fuer Rumpf und Flach-Zweig).
        if x_flat is None:
            x_flat = torch.zeros(
                x_planes.shape[0], self.input_size, dtype=x_planes.dtype, device=x_planes.device
            )
        elif not torch.jit.is_tracing() and x_flat.shape[-1] > self.input_size:
            x_flat = x_flat[..., : self.input_size]
        x_planes_in, x_flat_in = self.rescale_inputs(x_planes, x_flat)
        if (self.value_base_grad_scale is None and not self.has_value_block):
            # Bestand, Zeile fuer Zeile wie vor den Folgearmen (par.5c).
            base = self.shared_base(x_planes_in, x_flat_in)
            value_in = base.detach() if self.detach_value_base else base
        else:
            # g2-b44/g2-b46 (Gradientenfaktor) bzw. g2-b45 (eigener Rumpf-Block des Werts).
            base, value_in = self._base_and_value_input(x_planes_in, x_flat_in)
        shared = self.fusion(base)                      # S2
        # S3, abgeklemmt (par.3 Punkt 2c); ohne Abklemmung nur in der Sonde (`detach_value_base`).
        value_shared = self.value_fusion(value_in)

        # Ab hier die Kopf-Logik von Mosaic2DNet.forward, mit `base` fuer points, `shared` fuer
        # die Policy und `value_shared` fuer die Wert-Seite. Die Gleichheit mit dem Elternteil
        # beim Warmstart pruefte `test_entity_towers_net.py` (im Test-Review 2026-12-19 entfernt).
        pts_out = self.points_head(base)
        pts_logits = None
        if self.points_dist_bins > 0:
            pts_logits = pts_out
            probs = torch.softmax(pts_logits, dim=-1)
            pts_out = (probs * self.points_bin_centers).sum(dim=-1, keepdim=True)

        round_logits = None
        if self.margin_round_blocks != "none":
            value_shared_d = value_shared.detach()
            round_logits = torch.stack([blk(value_shared_d) for blk in self.margin_round_heads], dim=1)
        if self.margin_round_blocks == "feed":
            feed = torch.softmax(round_logits.detach(), dim=-1).flatten(1)
            value_raw = self.value_head(torch.cat([value_shared, feed], dim=1))
        else:
            value_raw = self.value_head(value_shared)
        value_wdl_logits = None
        margin_heads = None
        if self.value_head_variant == "wdl":
            value_wdl_logits = value_raw
            p_win = torch.softmax(value_wdl_logits, dim=-1)[:, 1:2]
            value_out = 2.0 * p_win - 1.0
        elif self.value_head_variant == "margin" and self.margin_round_blocks == "leaf":
            leaf_logits = self.margin_leaf_logits(value_raw, round_logits, x_flat)
            # par.5d: Momente (Export-Schalter `export_margin_moments`) aus den Blatt-Logits,
            # also aus derselben Verteilung wie `value_p`.
            value_out, margin_heads = self._margin_value(leaf_logits, x_flat,
                                                         with_moments=self.export_margin_moments)
            _, main_heads = self._margin_value(value_raw, x_flat)
            margin_heads.update({"margin_logits": value_raw, "margin_leaf_logits": leaf_logits,
                                 "value_p_main": main_heads["value_p"],
                                 "value_eu_main": main_heads["value_eu"]})
        elif self.value_head_variant == "margin":
            value_out, margin_heads = self._margin_value(value_raw, x_flat,
                                                         with_moments=self.export_margin_moments)
        else:
            value_out = value_raw

        heads = {"policy": self.policy_head(shared), "value": value_out, "points": pts_out}
        if pts_logits is not None:
            heads["points_dist"] = pts_logits
        if value_wdl_logits is not None:
            heads["value_wdl_logits"] = value_wdl_logits
        if margin_heads is not None:
            heads.update(margin_heads)
        if self.has_opp_points_head:  # g2-b39: auf der Basis, Gradient in S1 wie points
            heads["opp_points"] = self.opp_points_head(base)
        if round_logits is not None:
            heads["margin_round_logits"] = round_logits
        return tuple(heads[n] for n in self.output_names())

    def value_features_module(self):
        """Das Modul, dessen Ausgang die Wert-Seite liest (A1-Sonde haengt hier ihren Hook ein,
        tools/probes/round_block_probe.py `forward_features`)."""
        return self.value_fusion

    # ------------------------------------------------------------------ Phase 2
    def freeze_base_and_policy(self, freeze_base: bool = True) -> tuple[int, int]:
        """Phase 2: S1 (Rumpf, Flach-Zweig, points-Kopf) und S2 (Policy-Fusion, Policy-Kopf)
        einfrieren. requires_grad aus; die Module bleiben dauerhaft im eval-Modus (`train`
        unten), damit BatchNorm in `flat_branch` und `fusion` mit der Laufstatistik rechnet und
        sie nicht verschiebt. Rueckgabe (trainierbar, eingefroren) in Parametern. Ein
        Parameter, der keinem der drei Teile gehoert, ist ein Bau-Fehler (ValueError).

        g2-b44 (`freeze_base=False`): nur S2 und die Koepfe auf S1 (points, opp_points) fest;
        Rumpf und Flach-Zweig bleiben trainierbar und im Trainingsmodus (BatchNorm des
        Flach-Zweigs rechnet dann mit Batch-Statistik)."""
        frozen_prefixes = (FROZEN_IN_PHASE2_PREFIXES if freeze_base
                           else FROZEN_WITH_TRAINABLE_BASE_PREFIXES)
        trainable_prefixes = (VALUE_TOWER_PREFIXES if freeze_base
                              else VALUE_TOWER_PREFIXES + ("conv.", "flat_branch."))
        n_train = n_frozen = 0
        unknown = []
        for name, p in self.named_parameters():
            if name.startswith(frozen_prefixes):
                p.requires_grad_(False)
                n_frozen += p.numel()
            elif name.startswith(trainable_prefixes):
                n_train += p.numel()
            else:
                unknown.append(name)
        if unknown:
            raise ValueError(f"freeze_base_and_policy: Parameter ohne Teil-Zuordnung: {unknown[:5]}")
        if freeze_base:
            self._frozen_base = True
        else:
            self._frozen_policy_only = True
        self.train(self.training)
        return n_train, n_frozen

    def freeze_value_tower(self) -> tuple[int, int]:
        """g2-b46 Abschnitt B (par.5c): S3 (Wert-Fusion, Wertkopf, Rundenbloecke, bei g2-b45 der
        eigene Rumpf-Block) fest: requires_grad aus, dauerhaft eval-Modus (BatchNorm der
        Wert-Fusion rechnet mit der Laufstatistik und verschiebt sie nicht). Rueckgabe
        (trainierbar, eingefroren) in Parametern."""
        n_train = n_frozen = 0
        for name, p in self.named_parameters():
            if name.startswith(VALUE_TOWER_PREFIXES):
                p.requires_grad_(False)
                n_frozen += p.numel()
            elif p.requires_grad:
                n_train += p.numel()
        self._frozen_value = True
        self.train(self.training)
        return n_train, n_frozen

    def value_tower_modules(self):
        mods = (self.value_fusion, self.value_head)
        if self.margin_round_blocks != "none":
            mods += (self.margin_round_heads,)
        if self.has_value_block:
            mods += (self.value_conv_block, self.value_conv_norm)
        return mods

    def frozen_modules(self):
        opp = (self.opp_points_head,) if self.has_opp_points_head else ()
        if self._frozen_policy_only:
            mods = (self.points_head, self.fusion, self.policy_head) + opp
        elif self._frozen_base or not self._frozen_value:
            # Bestand (auch ohne Flag die Liste von Phase 2, wie vor den Folgearmen).
            mods = (self.conv, self.flat_branch, self.points_head, self.fusion, self.policy_head) + opp
        else:
            mods = ()
        if self._frozen_value:
            mods = mods + self.value_tower_modules()
        return mods

    def train(self, mode: bool = True):
        super().train(mode)
        if self._frozen_base or self._frozen_policy_only or self._frozen_value:
            for m in self.frozen_modules():
                m.train(False)
        return self

    # ------------------------------------------------------------------ Auslastung
    def analyze_capacity(self, x_planes, x_flat):
        """Auslastung wie `MosaicEntityNet.analyze_capacity` (flat, fusion1/2 = Policy-Turm),
        dazu die Wert-Fusion als value_fusion1/2."""
        results = super().analyze_capacity(x_planes, x_flat)
        self.eval()
        acts = []
        with torch.no_grad():
            # g2-b45: Eingang der Wert-Fusion ueber den eigenen Rumpf-Block; sonst wie bisher.
            z = (self._base_and_value_input(x_planes, x_flat)[1] if self.has_value_block
                 else self.shared_base(x_planes, x_flat))
            k = 0
            for layer in self.value_fusion:
                z = layer(z)
                if isinstance(layer, nn.ReLU):
                    k += 1
                    acts.append((f"value_fusion{k}", z))
        for name, a in acts:
            per_unit_active = (a > 1e-6).any(dim=0)
            n_units = a.shape[1]
            dead = int((~per_unit_active).sum().item())
            results[name] = {"n_neurons": n_units, "dead": dead,
                             "dead_ratio": dead / n_units if n_units else 0.0,
                             "active_rate": (a > 1e-6).float().mean().item()}
        return results


# ---------------------------------------------------------------------- Warmstart
def towers_state_from_joint(joint_state: dict) -> dict:
    """state_dict eines GEMEINSAMEN Entity-Netzes (z.B. g1-b58) -> Startzustand der Tuerme.

    * `fusion.*` (Gewichte und BatchNorm-Puffer) bleibt als S2 und wird nach `value_fusion.*`
      kopiert (S3, eigene Tensoren);
    * `points_head.*` und `opp_points_head.*` fallen weg (points startet neu auf S1,
      opp_points entfaellt);
    * alles andere (Rumpf, Flach-Zweig, Policy- und Wert-Kopf, Margin-Puffer, Rundenbloecke)
      wird unveraendert uebernommen.

    Gibt ein NEUES Dict zurueck; das Original bleibt unberuehrt."""
    if is_towers_state_dict(joint_state):
        raise ValueError("towers_state_from_joint: Checkpoint ist schon ein Tuerme-Netz")
    if "fusion.0.weight" not in joint_state or "conv.embed.weight" not in joint_state:
        raise ValueError("towers_state_from_joint: kein gemeinsames Entity-Netz (fusion.0/conv.embed fehlt)")
    out = {}
    for k, v in joint_state.items():
        if k.startswith(("points_head.", "opp_points_head.")):
            continue
        out[k] = v
        if k.startswith("fusion."):
            out["value_" + k] = v.detach().clone()
    return out


# Schluessel, die beim Warmstart aus einem gemeinsamen Netz NEU starten duerfen; beim Kaltstart
# des Wert-Turms (value_cold) zusaetzlich alles unter S3.
# Kopf-Praefixe auf S1, die beim Warmstart aus einem gemeinsamen Netz neu starten und in Phase 2
# (eingefroren) aus dem geladenen Stand kommen MUESSEN; opp_points nur bei g2-b39 vorhanden.
BASE_HEAD_PREFIXES = ("points_head.", "opp_points_head.")


def _may_start_fresh(key: str, value_cold: bool = False) -> bool:
    if value_cold and key.startswith(VALUE_TOWER_PREFIXES):
        return True
    return key.startswith(BASE_HEAD_PREFIXES) or key == TOWERS_MARKER_KEY


def towers_warmstart_uncovered(model_state: dict, loaded_state: dict, value_cold: bool = False) -> list:
    """Schluessel des Tuerme-Modells, die der Warmstart NICHT abdeckt, ohne die erlaubten
    Neustarts (points-Kopf, Marker; mit `value_cold` auch S3). Leer = S1 (ohne points), S2 und
    (ohne `value_cold`) S3 kommen vollstaendig aus dem Ausgangs-Checkpoint."""
    return sorted(k for k in model_state
                  if k not in loaded_state and not _may_start_fresh(k, value_cold))


# ---------------------------------------------------------------------- Breite, Kaltstart
def towers_value_width_from_state(state: dict) -> int:
    """Breite der Wert-Fusion aus den Gewichten (Ausgang der ersten Schicht). Prueft, dass die
    zweite Schicht quadratisch in derselben Breite ist (par.5b: beide Schichten gleich breit)."""
    if "value_fusion.0.weight" not in state:
        raise ValueError("towers_value_width_from_state: value_fusion.0.weight fehlt (kein Tuerme-Netz)")
    w = int(state["value_fusion.0.weight"].shape[0])
    second = state.get("value_fusion.3.weight")
    if second is not None and tuple(second.shape) != (w, w):
        raise ValueError(f"towers_value_width_from_state: value_fusion.3.weight hat Form "
                         f"{tuple(second.shape)}, erwartet ({w}, {w})")
    return w


def towers_value_width_from_checkpoint(ckpt: dict) -> int:
    """Breite der Wert-Fusion eines Tuerme-Checkpoint-Dicts: Feld `towers_value_width` (fehlt =
    aus den Gewichten, Bestand vor dem Knopf) gegen die Gewichte; Widerspruch -> ValueError
    (Muster `neural_net.entity_architecture_from_checkpoint`)."""
    from_state = towers_value_width_from_state(ckpt["model_state"])
    field = ckpt.get(VALUE_WIDTH_FIELD, from_state)
    if int(field) != from_state:
        raise ValueError(f"Checkpoint widerspruechlich: Feld {VALUE_WIDTH_FIELD}={field!r}, "
                         f"value_fusion.0.weight sagt {from_state}")
    return from_state


def towers_value_init_error(value_init: str, loaded_width: int, model_width: int) -> str | None:
    """Pruefung des Wert-Turm-Starts gegen die Breiten; Rueckgabe Fehlertext oder None. Eine Kopie
    (`copy`) setzt gleiche Breite voraus; bei abweichender Breite ist `cold` Pflicht."""
    if value_init not in VALUE_INIT_MODES:
        return f"--towers-value-init {value_init!r} unbekannt (erlaubt: {', '.join(VALUE_INIT_MODES)})."
    if value_init == VALUE_INIT_COPY and int(loaded_width) != int(model_width):
        return (f"Breite der Wert-Fusion im Start-Checkpoint {int(loaded_width)}, im Modell "
                f"{int(model_width)} (--towers-value-width): eine Kopie ist nicht moeglich, "
                f"--towers-value-init cold noetig.")
    return None


def towers_state_without_value_tower(state: dict) -> dict:
    """Kaltstart von S3: neues Dict ohne `value_fusion.*`, `value_head.*`, `margin_round_heads.*`.
    Alles andere (S1, S2, points-Kopf, Marker, Margin-Puffer) bleibt; das Original bleibt
    unberuehrt."""
    return {k: v for k, v in state.items() if not k.startswith(VALUE_TOWER_PREFIXES)}


def load_towers_value_cold(model: MosaicEntityTowersNet, towers_state: dict) -> dict:
    """Streng: laedt einen Tuerme-Zustand (Phase-1-Checkpoint) OHNE S3 in `model`; S3 behaelt die
    Initialisierung des Konstruktors (Seed des Aufrufers). Abbruch (ValueError) bei Form-
    Abweichung ausserhalb S3, ueberzaehligen Schluesseln oder einem nicht abgedeckten Teil
    ausser S3 und Marker. Gleiche Bausteine wie der Ladeweg in train.py
    (`towers_state_without_value_tower`, `towers_warmstart_uncovered(..., value_cold=True)`).
    Rueckgabe: Bericht mit den neu gestarteten Schluesseln."""
    if not is_towers_state_dict(towers_state):
        raise ValueError("load_towers_value_cold: kein Tuerme-Checkpoint (Marker fehlt)")
    state = towers_state_without_value_tower(towers_state)
    own = model.state_dict()
    shape = sorted(k for k in state if k in own and tuple(state[k].shape) != tuple(own[k].shape))
    unexpected = sorted(k for k in state if k not in own)
    # Anders als beim Warmstart aus einem gemeinsamen Netz muessen hier auch die Koepfe auf S1
    # (points, bei g2-b39 opp_points) aus dem Checkpoint kommen (in Phase 2 eingefroren).
    uncovered = (towers_warmstart_uncovered(own, state, value_cold=True)
                 + sorted(k for k in own if k.startswith(BASE_HEAD_PREFIXES) and k not in state))
    problems = []
    if shape:
        problems.append(f"Form-Abweichung: {shape[:5]}")
    if unexpected:
        problems.append(f"im Checkpoint, nicht im Modell: {unexpected[:5]}")
    if uncovered:
        problems.append(f"nicht abgedeckt: {uncovered[:5]}")
    if problems:
        raise ValueError("load_towers_value_cold: " + "; ".join(problems))
    model.load_state_dict(state, strict=False)
    return {"fresh": sorted(k for k in own if k not in state)}


# ---------------------------------------------------------------------- g2-b11, g2-b39
def towers_value_head_hidden_from_state(state: dict) -> int:
    """g2-b11: versteckte Breite des Wert-Hauptkopfs aus den Gewichten (Ausgang von
    `value_head.0`). Bestand: 64 (= value_hidden)."""
    if "value_head.0.weight" not in state:
        raise ValueError("towers_value_head_hidden_from_state: value_head.0.weight fehlt")
    return int(state["value_head.0.weight"].shape[0])


def towers_opp_head_load_error(loaded_state: dict, opp_points_head: bool) -> str | None:
    """g2-b39, Phase 2: der opp_points-Kopf ist mit der Basis eingefroren und muss darum genau
    dann im Modell stehen, wenn der Phase-1-Stand ihn traegt (sonst fiele er still weg bzw.
    startete zufaellig). Rueckgabe Fehlertext oder None."""
    present = "opp_points_head.0.weight" in loaded_state
    if present == bool(opp_points_head):
        return None
    if present:
        return ("der Phase-1-Stand traegt einen opp_points-Kopf (g2-b39), das Modell hier nicht: "
                "--opp-points-head setzen (Rezeptklasse phase2_row_b39).")
    return "--opp-points-head gesetzt, der Phase-1-Stand traegt aber keinen opp_points-Kopf."


# Koepfe, die nur im Training existieren und die der Export weglaesst (g2-b39, par.5b).
TRAINING_ONLY_HEAD_PREFIXES = ("opp_points_head.",)


def towers_state_without_training_only_heads(state: dict) -> tuple[dict, list]:
    """Export: neues Dict ohne die Nur-Trainings-Koepfe (opp_points); Rueckgabe (Dict, Liste
    der weggelassenen Schluessel). Ohne solche Schluessel dasselbe Dict, Liste leer."""
    dropped = sorted(k for k in state if k.startswith(TRAINING_ONLY_HEAD_PREFIXES))
    if not dropped:
        return state, []
    return {k: v for k, v in state.items() if k not in dropped}, dropped


# ---------------------------------------------------------------------- g2-b45, g2-b51
VALUE_BLOCK_KEY_PREFIX = "value_conv_block."


def towers_model_kwargs_from_state(state: dict) -> dict:
    """Konstruktorargumente der Folgearme AUS DEN GEWICHTEN: `value_block=True` (g2-b45), wenn
    der Checkpoint `value_conv_block.*` traegt; `value_head_param` (g2-b51) aus dem Puffer
    `value_head.3.param_mode`. Leer fuer jeden Bestands-Checkpoint (dann baut der Aufrufer wie
    bisher)."""
    kw = {}
    if any(k.startswith(VALUE_BLOCK_KEY_PREFIX) for k in state):
        kw["value_block"] = True
    if VALUE_HEAD_PARAM_KEY in state:
        code = int(state[VALUE_HEAD_PARAM_KEY])
        if not 1 <= code <= len(VALUE_HEAD_PARAM_MODES):
            raise ValueError(f"{VALUE_HEAD_PARAM_KEY}={code} unbekannt")
        kw["value_head_param"] = VALUE_HEAD_PARAM_MODES[code - 1]
    return kw


def towers_state_with_value_block_copy(state: dict) -> dict:
    """g2-b45, Start als Kopie: neues Dict, in dem `value_conv_block.*` die Gewichte des LETZTEN
    Entity-Blocks (`conv.blocks.<L-1>.*`) und `value_conv_norm.*` die der Schluss-LayerNorm
    (`conv.norm.*`) als eigene Tensoren tragen. Traegt der Zustand den Block schon (Fortsetzung
    eines g2-b45-Stands), bleibt er unveraendert. Das Original bleibt unberuehrt."""
    if any(k.startswith(VALUE_BLOCK_KEY_PREFIX) for k in state):
        return dict(state)
    layers = sorted({int(k.split(".")[2]) for k in state if k.startswith("conv.blocks.")})
    if not layers:
        raise ValueError("towers_state_with_value_block_copy: keine conv.blocks.* im Zustand")
    last = f"conv.blocks.{layers[-1]}."
    out = dict(state)
    for k, v in state.items():
        if k.startswith(last):
            out[VALUE_BLOCK_KEY_PREFIX + k[len(last):]] = v.detach().clone()
        elif k.startswith("conv.norm."):
            out["value_conv_norm." + k[len("conv.norm."):]] = v.detach().clone()
    return out


def load_towers_from_joint(model: MosaicEntityTowersNet, joint_state: dict) -> dict:
    """Streng: laedt `towers_state_from_joint(joint_state)` in `model`. Abbruch (ValueError) bei
    Form-Abweichung, ueberzaehligen Schluesseln oder einem nicht abgedeckten Teil ausser den
    erlaubten Neustarts. Rueckgabe: Bericht mit den neu gestarteten Schluesseln."""
    state = towers_state_from_joint(joint_state)
    own = model.state_dict()
    shape = sorted(k for k in state if k in own and tuple(state[k].shape) != tuple(own[k].shape))
    unexpected = sorted(k for k in state if k not in own)
    uncovered = towers_warmstart_uncovered(own, state)
    problems = []
    if shape:
        problems.append(f"Form-Abweichung: {shape[:5]}")
    if unexpected:
        problems.append(f"im Ausgangs-Checkpoint, nicht im Tuerme-Modell: {unexpected[:5]}")
    if uncovered:
        problems.append(f"nicht abgedeckt: {uncovered[:5]}")
    if problems:
        raise ValueError("load_towers_from_joint: " + "; ".join(problems))
    model.load_state_dict(state, strict=False)
    return {"fresh": sorted(k for k in own if k not in state),
            "copied_to_value_fusion": sorted(k for k in state if k.startswith("value_fusion."))}
