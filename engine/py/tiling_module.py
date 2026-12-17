# -*- coding: utf-8 -*-
"""Arm D3 (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): Tiling-Modul vor dem unveraenderten
Drafting-Netz (g3-b18sN), ueber den Wertkopf verbunden.

AUFBAU. EIN Netz: `CombinedTilingNet` = `TilingModule` + Basisnetz (`MosaicEntityNet` mit Flach-Breite 920).
Das Modul liest die loeserfreien Merkmale (828, Breite des Basisnetzes minus 92) und sagt die 92 Loeser-Werte
voraus (`neural_net.SOLVER_INPUT_INDICES`: estimated_score je Spieler, 90 Werte der Tiling-Projektion).
Sie werden an ihren Stellen in den 920er-Vektor eingesetzt, den das Basisnetz liest. `x_planes` geht
unveraendert durch. Die uebrigen 828 Spalten stehen in der Reihenfolge der loeserfreien Engine-Merkmale
(`neural_net.drop_solver_values`, Test `test_no_solver_inputs.py`), das Einsetzen ist ein Gather ueber eine
feste Indexliste (ONNX `Gather`, exakt, keine Matrixmultiplikation).

ZWEI EINGANGSBREITEN, EIN NETZ. Im Training liest `train.py` den vorhandenen 920er-Cache (kein neuer
Cache): `forward` mit Breite 920 schneidet die 92 Spalten ab (sie sind dann das ORAKEL fuer Anker-MSE und
Wirkungsverlust). `forward` mit Breite 828 ist die Engine-Form (ONNX-Eingang `state` 828, Export und Spiel).
Beim ONNX-Tracing gilt immer die 828er-Form.

ZUSATZKANAELE (`extra_channels` k, Standard 0). Mit k > 0 gibt das Modul 92 + k Werte aus; die k Zusatzwerte
laufen ueber `extra_proj` (Linear k -> Breite von `flat_branch.0`, ohne Bias, NULL-Init) auf die Ausgabe der
ersten Flach-Schicht des Basisnetzes (Vorwaertshaken, vor BatchNorm). Das ist rechnerisch eine neue
Eingangsspalte von `flat_branch.0` (gleiche Summe), aber das Basisnetz bleibt UNVERAENDERT: kein Umbau von
`flat_branch.0.weight`, die Basisgewichte behalten Form und Schluessel. Darum Haken statt Spaltenanbau: die
Breite `input_size` des Basisnetzes ist in `flat_branch`, `margin_now_from_flat` und `rescale_inputs` fest
verdrahtet; eine 921. Spalte haette dort jeweils Folgen. Null-Init: am Start ist das Gesamtnetz mit k > 0
funktionsgleich zu k = 0; der Gradient auf `extra_proj` ist ab dem ersten Schritt ungleich null, sobald die
Zusatzwerte nicht null sind (d out / d W = Zusatzwert x Rueckgradient). Die Zusatzkanaele liegen intern, der
ONNX-Eingang bleibt 828, die Ausgaenge bleiben die des Basisnetzes.

STUFEN (`--tiling-module-stage`):
  1 Anlernen. Basisnetz eingefroren (requires_grad aus, dauerhaft eval). Verlust = w_effect * Wirkungsverlust
    + w_mse * MSE auf die 92 Werte. Wirkungsverlust: Basisnetz mit den ECHTEN 92 Werten (nur Vorwaertslauf,
    ohne Gradient) gegen das Gesamtnetz auf denselben Eingaengen: Policy-KL ueber legale Aktionen (Maske wie
    `train_losses.policy_loss`, gewichtet mit `pol_w`) plus mittlerer quadratischer Abstand der Wertausgabe.
  2 Verbinden. Verluste der Linie (aus `train.py`) plus Anker-MSE mit abklingendem Gewicht `anchor`
    (je Epoche, ab der letzten Angabe konstant). `frozen_base=1`: nur das Modul (und `extra_proj`) lernt,
    das Basisnetz bleibt eingefroren (Zuordnungstest: kommt ein Gewinn vom Tiling?).

SPEC-STRING (`--tiling-module-spec`, `schluessel=wert` kommagetrennt, Listen mit `|`):
  hidden=512 layers=3 extra=0 w_effect=1.0 w_mse=0.1 anchor=1.0|0.5|0.25|0.1 frozen_base=0
STANDARDS SIND VORLAEUFIG UND NICHT GEMESSEN (Regel 0): hidden 512 / layers 3 sind Annahmen (das Basisnetz
hat 512 im Flach-Zweig; ein Drei-Schicht-MLP ueber 828 Eingaenge ist klein gegen den Rumpf); Stufe-1-Gewichte
w_effect 1 und w_mse 0,1: der Wirkungsverlust misst, worauf es ankommt (Zuege und Wert des Gesamtnetzes
gleich dem Lehrer), die MSE ist nur Beigabe, die verhindert, dass die 92 Werte in Richtungen wandern, die
das Basisnetz (noch) nicht sieht; die Groessenordnungen von KL (nats) und Wert-MSE (Einheit Wert^2) und
der MSE (Eingangsskala^2) sind NICHT gegeneinander abgeglichen. `anchor` 1|0.5|0.25|0.1 ist eine Annahme.
Das Modul sieht nur den Flachvektor (828), nicht `x_planes`; ob das fuer die Tiling-Projektion reicht,
misst die Sonde `tools/probes/tiling_module_fidelity.py`.

CHECKPOINT. `state_dict()` = Zustand des Basisnetzes UNVERAENDERT (Schluessel wie ein 920er-Entity-Checkpoint,
andere Werkzeuge lesen es als Basisnetz) plus `tiling_module.*` und `tiling_extra.*`. Die Gestalt des
Moduls steht in diesen Gewichten (`module_kwargs_from_state`).

MODUL JE FELD (`cells=1`, Spec `cells`, `cell_d`, `cell_blocks`, `cell_heads`; zweite Bauform neben dem MLP,
Nutzer-Anweisung "bau das modul"). Die Loeser-Ausgabe hat die Gestalt eines Brettes: je Spieler 36 Zellen
"wird neu gefuellt" und 9 Slots "Kuppelplatte wird vollendet" (`features.rs` push_tiling_projection, Zelle k =
Slot * 4 + Feld im Slot). `CellTilingModule` gibt sie darum JE FELD mit geteilten Gewichten aus:
  * 36 Feld-Token: Kanalvektor (alle Kanaele der Planes an dieser Brettposition, beide Spielerbretter stehen
    darin: Kanaele 0-15 Ego, 16-31 Gegner) -> Linear -> d, plus gelernte Positionseinbettung. Die Token stehen
    in der Reihenfolge der PROJEKTION (Zelle k), nicht zeilenweise: `CELL_POSITIONS` ordnet Zelle k der
    Planes-Position r * 6 + c zu (Herleitung dort).
  * 1 globales Token aus dem loeserfreien Flachvektor (828 -> d).
  * `cell_blocks` Schichten `nn.TransformerEncoderLayer` ueber alle 37 Token (kein BatchNorm).
  * Ausgabe: Feld-Token -> 2 Logits (Ego, Gegner) "neu gefuellt"; Slot = Mittel der 4 Feld-Token des Slots ->
    2 Logits "vollendet"; globales Token -> 2 `estimated_score` (Regression, Skala des Vektors = Punkte / 100).
    Die Projektionswerte gehen als sigmoid(Logit) in den Vektor (die echten Werte sind 0/1), die Logits
    bleiben fuer den Verlust in `last["logits"]`.
  Verlust der Zellform: BCE-mit-Logits auf die 90 Projektionswerte (gegen das 0/1-Orakel) plus MSE auf die 2
  `estimated_score` (statt der MSE auf alle 92); Gewicht `w_mse` wie bisher. Mit `cells=0` (Standard) bleibt
  alles bitgleich zum MLP-Pfad. `cells=1` schliesst `trunk`, `extra` und `mse_norm` aus; `hidden`/`layers`
  gelten dann nicht. NUR Python: nicht exportierbar (`export_onnx._wrap_tiling_module` wirft ValueError).
  STANDARDS SIND ANNAHMEN, NICHT GEMESSEN (Regel 0): cell_d 64, cell_blocks 2, cell_heads 4 (klein gegen das
  Basisnetz, vier Koepfe teilen d = 64 glatt); dass BCE und MSE gleich gewichtet im selben Verlust stehen,
  ist ebenfalls eine Setzung (BCE in nats je Spalte, MSE in (Punkte/100)^2).
  Checkpoint: erkannt an `tiling_module.cell_embed.weight`; die Gestalt (d, Bloecke, Koepfe) steht im
  persistenten Buffer `tiling_module.cell_cfg`.

Torch ist die einzige Abhaengigkeit (neural_net fuer die Index-Tabelle).
"""
from __future__ import annotations

import math
from collections import OrderedDict

import torch
import torch.nn as nn
import torch.nn.functional as F

import neural_net

SOLVER_INDICES = tuple(neural_net.SOLVER_INPUT_INDICES)
N_SOLVER = len(SOLVER_INDICES)  # 92
STAGES = (1, 2)
# Gruppen der 92 Werte (Reihenfolge = SOLVER_INPUT_INDICES): estimated_score je Spieler, Tiling-Projektion.
VALUE_GROUPS = {"estimated_score": (0, 2), "projection": (2, N_SOLVER)}
MODULE_PREFIX = "tiling_module."
EXTRA_PREFIX = "tiling_extra."

SPEC_DEFAULTS = {"hidden": 512, "layers": 3, "extra": 0, "w_effect": 1.0, "w_mse": 0.1,
                 "anchor": (1.0, 0.5, 0.25, 0.1), "frozen_base": 0, "trunk": 0, "mse_norm": 0,
                 "cells": 0, "cell_d": 64, "cell_blocks": 2, "cell_heads": 4}

# Geometrie der Projektion (Spiegel: tiling_solver.rs PROJECTION_CELLS/PROJECTION_SLOTS, features.rs Abschnitt 17).
N_CELLS = 36
N_SLOTS = 9
PROJ_PER_PLAYER = N_CELLS + N_SLOTS  # 45; Spieler am Zug zuerst, je Spieler erst 36 Zellen, dann 9 Slots


def _cell_positions() -> tuple:
    """Zelle k der Projektion -> Planes-Position r * 6 + c. `tiling_solver.rs:689-693`: Zelle = slot * 4 + si,
    slot = sr * 3 + sc; `neural_net.py:917-918` (`_board_channels`): r = sr * 2 + si // 2, c = sc * 2 + si % 2.
    Das ist NICHT zeilenweise (Zelle 1 liegt rechts neben Zelle 0, Zelle 2 unter Zelle 0, Zelle 4 zwei Spalten weiter)."""
    pos = []
    for k in range(N_CELLS):
        slot, si = divmod(k, 4)
        sr, sc = divmod(slot, 3)
        pos.append((sr * 2 + si // 2) * 6 + (sc * 2 + si % 2))
    return tuple(pos)


CELL_POSITIONS = _cell_positions()


def free_indices(full_width: int) -> tuple:
    """Stellen des vollen Vektors, die NICHT Loeser-Werte sind, aufsteigend (= loeserfreie Reihenfolge)."""
    drop = set(SOLVER_INDICES)
    return tuple(i for i in range(full_width) if i not in drop)


def parse_spec(text) -> dict:
    """Spec-String -> Dict mit Standards. Wirft ValueError bei unbekanntem Schluessel oder Wert."""
    spec = dict(SPEC_DEFAULTS)
    if text:
        for part in str(text).split(","):
            if not part.strip():
                continue
            if "=" not in part:
                raise ValueError(f"Spec-Teil {part!r}: schluessel=wert erwartet")
            k, v = (s.strip() for s in part.split("=", 1))
            if k not in SPEC_DEFAULTS:
                raise ValueError(f"Spec-Schluessel {k!r} unbekannt (erlaubt: {sorted(SPEC_DEFAULTS)})")
            if k == "anchor":
                spec[k] = tuple(float(x) for x in v.split("|"))
            elif k in ("hidden", "layers", "extra", "frozen_base", "trunk", "mse_norm",
                       "cells", "cell_d", "cell_blocks", "cell_heads"):
                spec[k] = int(v)
            else:
                spec[k] = float(v)
    errs = []
    if spec["hidden"] < 1:
        errs.append("hidden >= 1")
    if spec["layers"] < 1:
        errs.append("layers >= 1")
    if spec["extra"] < 0:
        errs.append("extra >= 0")
    if spec["frozen_base"] not in (0, 1):
        errs.append("frozen_base 0 oder 1")
    if spec["trunk"] not in (0, 1):
        errs.append("trunk 0 oder 1")
    if spec["mse_norm"] not in (0, 1):
        errs.append("mse_norm 0 oder 1")
    if spec["cells"] not in (0, 1):
        errs.append("cells 0 oder 1")
    if spec["cells"] == 1:
        if min(spec["cell_d"], spec["cell_blocks"], spec["cell_heads"]) < 1:
            errs.append("cell_d, cell_blocks, cell_heads >= 1")
        elif spec["cell_d"] % spec["cell_heads"]:
            errs.append("cell_d durch cell_heads teilbar")
        if spec["trunk"] or spec["extra"] or spec["mse_norm"]:
            errs.append("cells=1 schliesst trunk, extra und mse_norm aus")
    for k in ("w_effect", "w_mse"):
        if not math.isfinite(spec[k]) or spec[k] < 0.0:
            errs.append(f"{k} endlich und >= 0")
    if (not spec["anchor"] or any((not math.isfinite(a)) or a < 0.0 for a in spec["anchor"])):
        errs.append("anchor: nichtleere Liste endlicher Zahlen >= 0")
    if errs:
        raise ValueError("Spec ungueltig: " + "; ".join(errs))
    return spec


def tiling_config_error(stage, spec, load_version, model_encoder, no_solver_inputs=False):
    """Fehlertext oder None (Vorab-Pruefung, Muster `policy_certainty.certainty_config_error`).
    Ohne Stufe (Bestand) darf auch keine Spec gesetzt sein."""
    if stage is None:
        return None if not spec else "--tiling-module-spec ohne --tiling-module-stage."
    if isinstance(stage, bool) or stage not in STAGES:
        return f"--tiling-module-stage {stage!r}: erlaubt sind {STAGES}."
    if not load_version:
        return ("--tiling-module-stage braucht --load (Stufe 1: das Basisnetz g3-b18sN, "
                "Stufe 2: das Gesamtnetz aus Stufe 1).")
    if model_encoder != "entity":
        return "--tiling-module-stage nur mit --encoder entity."
    if no_solver_inputs:
        return ("--tiling-module-stage liest den 920er-Cache (die 92 Spalten sind Orakel und Anker); "
                "MOSAIC_NO_SOLVER_INPUTS darf nicht gesetzt sein.")
    try:
        parse_spec(spec)
    except ValueError as e:
        return f"--tiling-module-spec: {e}"
    return None


class TilingModule(nn.Module):
    """MLP: loeserfreier Flachvektor -> 92 (+ extra) Werte. Reines ReLU-MLP ohne BatchNorm (kein
    Train/Eval-Unterschied, Ausgabe je Zeile unabhaengig vom Batch)."""

    def __init__(self, in_width: int, hidden: int = 512, layers: int = 3, extra_channels: int = 0):
        super().__init__()
        if layers < 1:
            raise ValueError("layers >= 1")
        self.in_width, self.extra_channels = int(in_width), int(extra_channels)
        dims = [self.in_width] + [int(hidden)] * (layers - 1)
        self.body = nn.Sequential(*[m for i in range(layers - 1)
                                    for m in (nn.Linear(dims[i], dims[i + 1]), nn.ReLU())])
        self.out = nn.Linear(dims[-1], N_SOLVER + self.extra_channels)

    def forward_with_hidden(self, x):
        h = self.body(x)
        return self.out(h), h

    def forward(self, x):
        return self.forward_with_hidden(x)[0]


class CellTilingModule(nn.Module):
    """Modul je Feld (Modulkopf, Abschnitt MODUL JE FELD): Feld-Token aus den Planes plus ein globales Token aus
    dem Flachvektor, Transformer-Schichten, geteilte Ausgabekoepfe. Ausgabe 92 Werte in der Reihenfolge von
    `SOLVER_INDICES`: [est Ego, est Gegner | Ego: 36 Zellen, 9 Slots | Gegner: 36 Zellen, 9 Slots]."""

    extra_channels = 0

    def __init__(self, free_width: int, in_channels: int, d: int = 64, blocks: int = 2, heads: int = 4):
        super().__init__()
        if d < 1 or blocks < 1 or heads < 1 or d % heads:
            raise ValueError("d, blocks, heads >= 1 und d durch heads teilbar")
        self.in_width = int(free_width)
        self.in_channels = int(in_channels)
        self.register_buffer("cell_cfg", torch.tensor([d, blocks, heads], dtype=torch.long))
        self.register_buffer("_cell_pos", torch.tensor(CELL_POSITIONS, dtype=torch.long), persistent=False)
        self.cell_embed = nn.Linear(self.in_channels, d)
        self.pos_embed = nn.Parameter(torch.zeros(N_CELLS, d))
        nn.init.normal_(self.pos_embed, std=0.02)
        self.global_embed = nn.Linear(self.in_width, d)
        self.blocks = nn.ModuleList([
            nn.TransformerEncoderLayer(d, heads, dim_feedforward=2 * d, dropout=0.0, batch_first=True)
            for _ in range(blocks)])
        self.cell_head = nn.Linear(d, 2)    # je Feld: "neu gefuellt" fuer Ego und Gegner
        self.slot_head = nn.Linear(d, 2)    # je Slot (Mittel der 4 Feld-Token): "vollendet" fuer Ego und Gegner
        self.score_head = nn.Linear(d, 2)   # globales Token: estimated_score Ego und Gegner

    def forward_parts(self, x_planes, x_free):
        """(est [B,2], Projektions-Logits [B,90] in Vektor-Reihenfolge, hidden = globales Token [B,d])."""
        b = x_planes.shape[0]
        cells = x_planes.flatten(2).transpose(1, 2).index_select(1, self._cell_pos)   # [B,36,C] in Zellreihenfolge
        tok = self.cell_embed(cells.to(self.cell_embed.weight.dtype)) + self.pos_embed
        glob = self.global_embed(x_free.to(self.global_embed.weight.dtype)).unsqueeze(1)
        h = torch.cat([glob, tok], dim=1)
        for blk in self.blocks:
            h = blk(h)
        g, ct = h[:, 0], h[:, 1:]
        cell_logit = self.cell_head(ct)                                                # [B,36,2]
        slot_logit = self.slot_head(ct.reshape(b, N_SLOTS, 4, -1).mean(dim=2))         # [B,9,2]
        per_player = [torch.cat([cell_logit[:, :, p], slot_logit[:, :, p]], dim=1) for p in (0, 1)]
        return self.score_head(g), torch.cat(per_player, dim=1), g

    def forward_with_hidden(self, x_planes, x_free):
        est, logits, g = self.forward_parts(x_planes, x_free)
        return torch.cat([est, torch.sigmoid(logits)], dim=1), g

    def forward(self, x_planes, x_free):
        return self.forward_with_hidden(x_planes, x_free)[0]


def is_cell_state(state: dict) -> bool:
    """Traegt der Zustand ein Modul je Feld? Eindeutiger Schluessel: `tiling_module.cell_embed.weight`."""
    return (MODULE_PREFIX + "cell_embed.weight") in state


def cell_kwargs_from_state(state: dict) -> dict:
    d, blocks, heads = (int(v) for v in state[MODULE_PREFIX + "cell_cfg"].tolist())
    return {"free_width": int(state[MODULE_PREFIX + "global_embed.weight"].shape[1]),
            "in_channels": int(state[MODULE_PREFIX + "cell_embed.weight"].shape[1]),
            "d": d, "blocks": blocks, "heads": heads}


def module_from_state(state: dict) -> nn.Module:
    """Leeres Modul der richtigen Bauform (MLP oder je Feld) aus `tiling_module.*`-Gewichten."""
    if is_cell_state(state):
        return CellTilingModule(**cell_kwargs_from_state(state))
    return TilingModule(**module_kwargs_from_state(state))


def trunk_width(base_net) -> int:
    """Breite der flachen Rumpfausgabe `base.conv(planes).flatten(1)` (Entity: d_model * 36)."""
    with torch.no_grad():
        dev = next(base_net.parameters()).device
        z = torch.zeros(1, base_net.conv.in_channels, 6, 6, device=dev)
        was = base_net.conv.training
        base_net.conv.eval()
        w = int(base_net.conv(z).flatten(1).shape[1])
        base_net.conv.train(was)
    return w


def module_kwargs_from_state(state: dict) -> dict:
    """Gestalt des Moduls aus `tiling_module.*`-Gewichten (Schluessel mit Praefix)."""
    ws = sorted((int(k.split(".")[2]), v) for k, v in state.items()
                if k.startswith(MODULE_PREFIX + "body.") and k.endswith(".weight"))
    out_w = state[MODULE_PREFIX + "out.weight"]
    in_width = int(ws[0][1].shape[1]) if ws else int(out_w.shape[1])
    hidden = int(ws[0][1].shape[0]) if ws else int(out_w.shape[1])
    return {"in_width": in_width, "hidden": hidden, "layers": len(ws) + 1,
            "extra_channels": int(out_w.shape[0]) - N_SOLVER}


class CombinedTilingNet(nn.Module):
    """Tiling-Modul + Basisnetz, siehe Modulkopf. Attribut-Lesezugriffe, die dieses Objekt nicht kennt,
    gehen an das Basisnetz (`output_names()`, `value_head_variant`, `input_rescale_v1` ...), damit
    `train.py` und `export_onnx.py` es wie das Basisnetz ansprechen koennen."""

    def __init__(self, tiling_module: TilingModule, base_net: nn.Module, stage: int = 2,
                 freeze_base: bool = False, spec: dict | None = None):
        super().__init__()
        self.full_width = int(base_net.input_size)
        self.free_width = self.full_width - N_SOLVER
        # trunk=1 (Versuch 2026-12-17): das Modul liest zusaetzlich die Ausgabe des Plane-Rumpfs `base.conv`
        # (flach, d_model * 36); erkannt an der Eingangsbreite. NUR Python: der native Pfad kennt das nicht.
        self.trunk_width = trunk_width(base_net)
        # Modul je Feld (cells=1): liest die Planes selbst, nicht den Rumpf; `needs_planes` steuert den Aufruf.
        self.needs_planes = isinstance(tiling_module, CellTilingModule)
        self.uses_trunk = (not self.needs_planes) and tiling_module.in_width == self.free_width + self.trunk_width
        if self.needs_planes and tiling_module.in_channels != base_net.conv.in_channels:
            raise ValueError(f"Modul je Feld: {tiling_module.in_channels} Kanaele != Basisnetz "
                             f"{base_net.conv.in_channels}")
        if tiling_module.in_width != self.free_width and not self.uses_trunk:
            raise ValueError(f"Modul-Eingang {tiling_module.in_width} != Basisbreite - 92 = {self.free_width}"
                             f" (mit Rumpf {self.free_width + self.trunk_width})")
        if self.full_width <= max(SOLVER_INDICES):
            raise ValueError(f"Basisbreite {self.full_width} zu schmal fuer die Loeser-Stellen")
        self.tiling_module = tiling_module
        self.base = base_net
        self.stage = int(stage)
        self.freeze_base = bool(freeze_base)
        self.spec = dict(SPEC_DEFAULTS if spec is None else spec)
        k = tiling_module.extra_channels
        self.extra_proj = None
        if k > 0:
            first = base_net.flat_branch[0]
            self.extra_proj = nn.Linear(k, first.out_features, bias=False)
            nn.init.zeros_(self.extra_proj.weight)
            first.register_forward_hook(self._add_extra)
        self._extra = None
        free = free_indices(self.full_width)
        # Quelle je Zielstelle des 920er-Vektors im Verbund [x_frei (828) | y (92)].
        src = [0] * self.full_width
        for j, i in enumerate(free):
            src[i] = j
        for j, i in enumerate(SOLVER_INDICES):
            src[i] = self.free_width + j
        self.register_buffer("_gather", torch.tensor(src, dtype=torch.long), persistent=False)
        self.register_buffer("_free_idx", torch.tensor(free, dtype=torch.long), persistent=False)
        self.register_buffer("_solver_idx", torch.tensor(SOLVER_INDICES, dtype=torch.long), persistent=False)
        self.last = {}
        if self.freeze_base:
            for p in self.base.parameters():
                p.requires_grad_(False)
            self.base.eval()

    # -- Zusatzkanaele ----------------------------------------------------------------------------
    def _add_extra(self, _module, _inp, out):
        if self._extra is None:
            return out
        return out + self.extra_proj(self._extra)

    # -- Zustand ----------------------------------------------------------------------------------
    def train(self, mode: bool = True):
        super().train(mode)
        if self.freeze_base:
            self.base.eval()  # BatchNorm-Laufwerte des eingefrorenen Basisnetzes bleiben stehen
        return self

    def __getattr__(self, name):
        try:
            return super().__getattr__(name)
        except AttributeError:
            if name == "base" or name.startswith("__"):
                raise
            return getattr(self.base, name)

    def state_dict(self, *args, **kwargs):
        sd = OrderedDict(self.base.state_dict(*args, **kwargs))
        for k, v in self.tiling_module.state_dict(*args, **kwargs).items():
            sd[MODULE_PREFIX + k] = v
        if self.extra_proj is not None:
            for k, v in self.extra_proj.state_dict(*args, **kwargs).items():
                sd[EXTRA_PREFIX + k] = v
        return sd

    def load_state_dict(self, state, strict: bool = True, **kwargs):
        mod = {k[len(MODULE_PREFIX):]: v for k, v in state.items() if k.startswith(MODULE_PREFIX)}
        ext = {k[len(EXTRA_PREFIX):]: v for k, v in state.items() if k.startswith(EXTRA_PREFIX)}
        base = {k: v for k, v in state.items() if not k.startswith((MODULE_PREFIX, EXTRA_PREFIX))}
        res = self.base.load_state_dict(base, strict=strict, **kwargs)
        if mod or strict:
            self.tiling_module.load_state_dict(mod, strict=strict, **kwargs)
        if self.extra_proj is not None and (ext or strict):
            self.extra_proj.load_state_dict(ext, strict=strict, **kwargs)
        return res

    # -- Vorwaertslauf ----------------------------------------------------------------------------
    def split_input(self, x_flat):
        """(x_frei [B,828], Orakel [B,92] oder None). Breite 920 = Trainingsform, 828 = Engine-Form."""
        if torch.jit.is_tracing():
            return x_flat, None
        w = int(x_flat.shape[-1])
        if w == self.free_width:
            return x_flat, None
        if w == self.full_width:
            return x_flat.index_select(1, self._free_idx), x_flat.index_select(1, self._solver_idx)
        raise ValueError(f"x_flat Breite {w}: erwartet {self.free_width} (Engine) oder {self.full_width} (Training)")

    def assemble(self, x_free, y):
        """Setzt die 92 Werte `y` an die Loeser-Stellen: [B,828] + [B,92] -> [B,920]."""
        return torch.cat([x_free, y], dim=1).index_select(1, self._gather)

    def module_input(self, x_planes, x_free):
        """Eingang des Moduls: der loeserfreie Flachvektor, mit trunk=1 dazu die Rumpfausgabe des Basisnetzes."""
        if not self.uses_trunk:
            return x_free
        xp = self.scaled_planes(x_planes)
        c = self.base.conv(xp).flatten(1)
        if self.freeze_base:
            c = c.detach()
        return torch.cat([x_free, c.to(x_free.dtype)], dim=1)

    def scaled_planes(self, x_planes):
        """Planes mit der Eingangsskalierung des Basisnetzes (`input_rescale_v1`), wie das Basisnetz sie liest."""
        if getattr(self.base, "input_rescale_v1", False):
            return x_planes / self.base._planes_rescale_div.to(x_planes.dtype)
        return x_planes

    def module_forward(self, x_planes, x_free):
        """(Ausgabe des Moduls [B, 92 + extra], hidden, Projektions-Logits oder None). Gemeinsamer Einstieg fuer
        `forward` und die Sonden, fuer beide Bauformen des Moduls."""
        if self.needs_planes:
            est, logits, hidden = self.tiling_module.forward_parts(self.scaled_planes(x_planes), x_free)
            return torch.cat([est, torch.sigmoid(logits)], dim=1), hidden, logits
        out, hidden = self.tiling_module.forward_with_hidden(self.module_input(x_planes, x_free))
        return out, hidden, None

    def forward(self, x_planes, x_flat=None):
        if x_flat is None:
            raise ValueError("CombinedTilingNet braucht x_flat")
        x_free, oracle = self.split_input(x_flat)
        out, hidden, logits = self.module_forward(x_planes, x_free)
        y = out[:, :N_SOLVER]
        self._extra = out[:, N_SOLVER:] if self.extra_proj is not None else None
        self.last = {"pred": y, "oracle": oracle, "hidden": hidden, "logits": logits}
        try:
            return self.base(x_planes, self.assemble(x_free, y))
        finally:
            self._extra = None

    def reference_heads(self, x_planes, x_flat920):
        """Basisnetz mit den ECHTEN 92 Werten, ohne Gradient (Lehrer der Stufe 1)."""
        was = self.base.training
        self.base.eval()
        try:
            with torch.no_grad():
                out = self.base(x_planes, x_flat920)
        finally:
            self.base.train(was)
        return dict(zip(self.base.output_names(), out))

    # -- Verluste ---------------------------------------------------------------------------------
    def anchor_mse(self):
        """Mittlere quadratische Abweichung der 92 Werte vom Orakel des LETZTEN Vorwaertslaufs (Breite 920)."""
        o = self.last.get("oracle")
        if o is None:
            raise ValueError("kein Orakel: der letzte Vorwaertslauf lief mit Breite 828")
        o = o.to(self.last["pred"].dtype)
        if self.needs_planes:
            # Zellform: BCE-mit-Logits auf die 90 Projektionswerte (Orakel 0/1: `features.rs` push_tiling_projection
            # schreibt 1.0/0.0; die 90 Spalten liegen nicht unter `_flat_rescale_mul`, das nur die letzten
            # MARGIN_BOOKED_VALUES Stellen skaliert, `neural_net.py:2171-2173`) plus MSE auf die 2 estimated_score
            # (Skala des Vektors: Punkte / 100, `features.rs:1516`).
            target = o[:, 2:].clamp(0.0, 1.0).float()
            bce = F.binary_cross_entropy_with_logits(self.last["logits"].float(), target)
            return bce + F.mse_loss(self.last["pred"][:, :2].float(), o[:, :2].float())
        if self.spec.get("mse_norm", 0):
            # Versuch 2026-12-17 (par.4i-h-5): Fehler je Spalte durch die Batch-Streuung der echten Werte, damit
            # Spalten mit kleiner Streuung nicht untergehen (Modul faellt sonst auf wenige Richtungen zusammen).
            # Untergrenze 0,05 gegen fast konstante Spalten im Batch (Setzung, nicht gemessen).
            sd = o.std(dim=0, unbiased=False).clamp_min(0.05).detach()
            return (((self.last["pred"] - o) / sd) ** 2).mean()
        return F.mse_loss(self.last["pred"], o)

    def stage_loss(self, loss, planes, states, masks, pol_w, heads, epoch):
        """Verlust je Stufe. Stufe 1 ERSETZT `loss` (die Linien-Verluste tragen im eingefrorenen Basisnetz
        nichts), Stufe 2 addiert die Anker-MSE mit dem Gewicht der Epoche."""
        sp = self.spec
        mse = self.anchor_mse()
        if self.stage == 1:
            ref = self.reference_heads(planes, states)
            eff = effect_loss(heads["policy"], heads["value"], ref["policy"], ref["value"], masks, pol_w)
            return sp["w_effect"] * eff + sp["w_mse"] * mse
        plan = sp["anchor"]
        return loss + plan[min(int(epoch), len(plan) - 1)] * mse


def effect_loss(pred_policy, pred_value, ref_policy, ref_value, masks, pol_w=None):
    """Wirkungsverlust: KL(Lehrer || Gesamtnetz) der Policy ueber legale Aktionen (Maskierung wie
    `train_losses.policy_loss`) plus mittlerer quadratischer Abstand der Wertausgaben. Zeilen gewichtet mit
    `pol_w` (nur echte Drafting-Schritte tragen eine Policy); der Wertabstand zaehlt alle Zeilen."""
    neg = (masks - 1.0) * 1e9
    lp_c = F.log_softmax(pred_policy + neg, dim=1)
    lp_r = F.log_softmax(ref_policy.detach() + neg, dim=1)
    kl = (lp_r.exp() * (lp_r - lp_c)).sum(dim=1)
    if pol_w is None:
        kl_mean = kl.mean()
    else:
        w = pol_w.to(kl.dtype)
        kl_mean = (kl * w).sum() / w.sum().clamp(min=1e-6)
    vd = F.mse_loss(pred_value.reshape(-1), ref_value.detach().reshape(-1))
    return kl_mean + vd


def build_for_stage(model, stage: int, spec_text, load_state: dict) -> CombinedTilingNet:
    """Haengt das Modul an das geladene Basisnetz `model` (`MosaicEntityNet`, Breite 920).
    Stufe 1: Modul neu (Gestalt aus der Spec), Basisnetz eingefroren. Stufe 2: Modul und Zusatzgewichte aus
    `load_state` (Gesamt-Checkpoint der Stufe 1), Gestalt aus den Gewichten."""
    spec = parse_spec(spec_text)
    width = int(model.input_size) - N_SOLVER
    if stage == 1:
        if spec["cells"]:
            mod = CellTilingModule(width, model.conv.in_channels, spec["cell_d"], spec["cell_blocks"],
                                   spec["cell_heads"])
            return CombinedTilingNet(mod, model, stage=1, freeze_base=True, spec=spec)
        width += trunk_width(model) if spec["trunk"] else 0
        mod = TilingModule(width, spec["hidden"], spec["layers"], spec["extra"])
        return CombinedTilingNet(mod, model, stage=1, freeze_base=True, spec=spec)
    if not any(k.startswith(MODULE_PREFIX) for k in load_state):
        raise ValueError("Stufe 2: --load traegt keine tiling_module.*-Gewichte (Gesamtnetz aus Stufe 1 noetig)")
    mod = module_from_state(load_state)
    net = CombinedTilingNet(mod, model, stage=2, freeze_base=bool(spec["frozen_base"]), spec=spec)
    net.load_state_dict({k: v for k, v in load_state.items()
                         if k.startswith((MODULE_PREFIX, EXTRA_PREFIX))}, strict=False)
    return net


def apply_stage_loss(loss, model, planes, states, masks, pol_w, heads, epoch):
    """Einsatzstelle in `train.py`: ohne Verbund (Bestand) bleibt `loss` unveraendert."""
    if not isinstance(model, CombinedTilingNet):
        return loss
    return model.stage_loss(loss, planes, states, masks, pol_w, heads, epoch)


def split_combined_state(state: dict):
    """(Basis-Zustand, Modul-Zustand mit Praefixen) eines Gesamt-Checkpoints; fuer den Export."""
    mod = {k: v for k, v in state.items() if k.startswith((MODULE_PREFIX, EXTRA_PREFIX))}
    return {k: v for k, v in state.items() if k not in mod}, mod


def combined_from_checkpoint(ckpt: dict):
    """Gesamtnetz (eval) aus einem Checkpoint-Dict der Stufe 1/2; Basisnetz ueber
    `neural_net.build_model_from_checkpoint` (liest nur die Basisschluessel). Gibt (Gesamtnetz, Basisnetz) zurueck,
    beide teilen die Basisgewichte. Checkpoint ohne `tiling_module.*`: ValueError."""
    state = ckpt["model_state"]
    if not any(k.startswith(MODULE_PREFIX) for k in state):
        raise ValueError("Checkpoint traegt keine tiling_module.*-Gewichte")
    base, _enc = neural_net.build_model_from_checkpoint(ckpt)
    mod = module_from_state(state)
    net = CombinedTilingNet(mod, base, stage=2)
    net.load_state_dict({k: v for k, v in state.items() if k.startswith((MODULE_PREFIX, EXTRA_PREFIX))},
                        strict=False)
    return net.eval(), base.eval()


def graft_frozen_base_keys(combined_state: dict, base_state: dict) -> tuple:
    """Stufe 1 laeuft mit `--margin-round-blocks none`: das Basisnetz wird ohne die Rundenbloecke gebaut, der
    Checkpoint verliert `margin_round_heads.*` und `margin_round_mode` von g3-b18sN. Weil die Basis in Stufe 1
    eingefroren ist, sind diese Gewichte unveraendert die des Basisnetzes und werden hier exakt zurueckgesetzt.
    Bedingung: jeder gemeinsame Basisschluessel ist bitgleich (sonst ValueError, etwa bei Stufe 2 mit
    lernender Basis). Rueckgabe (neuer Zustand, Liste der eingesetzten Schluessel)."""
    shared = [k for k in combined_state if k in base_state]
    changed = [k for k in shared if not torch.equal(combined_state[k].cpu(), base_state[k].cpu())]
    if changed:
        raise ValueError(f"Basis nicht eingefroren: {len(changed)} Tensoren verschieden, z.B. {changed[:3]}")
    added = [k for k in base_state if k not in combined_state]
    out = OrderedDict(combined_state)
    for k in added:
        out[k] = base_state[k]
    return out, added
