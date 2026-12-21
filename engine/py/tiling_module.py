# -*- coding: utf-8 -*-
"""Kern des Arms D3 "Tiling-Modul" (evaluations/PREREG_entity_net_tiling.md par.4i-h-5).

RUECKBAU (E7, Nutzer-Entscheid 2026-12-21, `docs/test_review_2026-12-19/dead_arm_removal_plan.md`
Schritt 10): der Arm D3, das Tiling-Modul vor dem eingefrorenen Basisnetz (`CombinedTilingNet`,
`--tiling-module-stage`, Stufen 1 und 2, Wirkungsverlust, Export des Gesamtnetzes), ist zurueckgebaut.
Verdikt par.4i-h-5: das Modul ersetzt den Loeser nicht (Arena -8,44 Punkte je Partie). Rueckholen aus
der Git-Historie (Commit vor dem Rueckbau-Commit E7). Ein Gesamtnetz-Checkpoint (Schluessel
`tiling_module.*`) bricht ueber `retired_towers.retired_towers_checkpoint_error` mit Hinweis ab.

WAS BLEIBT (der Kern, den die lebenden Sonden brauchen):
  * die Index-Tabelle der 92 Loeser-Eingabewerte (`SOLVER_INDICES`, `N_SOLVER`, `free_indices`) und die
    Geometrie der Tiling-Projektion (`N_CELLS`, `N_SLOTS`, `PROJ_PER_PLAYER`, `CELL_POSITIONS`);
  * `TilingModule` (MLP: loeserfreier Flachvektor -> 92 Werte) und `CellTilingModule` (je Feld, Feld-Token
    aus den Planes plus globales Token, Transformer-Schichten, geteilte Ausgabekoepfe);
  * `parse_spec` / `SPEC_DEFAULTS`: der Spec-String (`schluessel=wert`, kommagetrennt), den
    `tools/probes/solver_value_learnability.py` (Option `--spec`) fuer die Standards der beiden Module liest.
    Die Schluessel, die nur das Gesamtnetz las (`w_effect`, `w_mse`, `anchor`, `frozen_base`, `trunk`,
    `mse_norm`, `extra`), bleiben der Vollstaendigkeit halber in der Tabelle; sie wirken in den Modulen nicht.
Verbraucher: `tools/probes/solver_value_learnability.py`, `tools/probes/solver_free_value_gap.py`,
`engine/py/entity_row_info.py` (ueber die Sonde), `tools/tests/test_solver_value_learnability.py`,
`tools/tests/test_entity_row_info.py`, `tools/tests/test_tiling_module_core.py`.

AUFBAU DER LOESER-AUSGABE. Die 92 Werte stehen in der Reihenfolge `neural_net.SOLVER_INPUT_INDICES`:
estimated_score je Spieler, dann 90 Werte der Tiling-Projektion (je Spieler 36 Zellen "wird neu gefuellt"
und 9 Slots "Kuppelplatte wird vollendet", `features.rs` push_tiling_projection, Zelle k = Slot * 4 + Feld
im Slot). Die uebrigen 828 Spalten des 920er-Vektors stehen in der Reihenfolge der loeserfreien
Engine-Merkmale (`neural_net.drop_solver_values`).

MODUL JE FELD (`cells=1`). `CellTilingModule` gibt die Loeser-Ausgabe JE FELD mit geteilten Gewichten aus:
  * 36 Feld-Token: Kanalvektor (alle Kanaele der Planes an dieser Brettposition, beide Spielerbretter stehen
    darin: Kanaele 0-15 Ego, 16-31 Gegner) -> Linear -> d, plus gelernte Positionseinbettung. Die Token stehen
    in der Reihenfolge der PROJEKTION (Zelle k), nicht zeilenweise: `CELL_POSITIONS` ordnet Zelle k der
    Planes-Position r * 6 + c zu (Herleitung dort).
  * 1 globales Token aus dem loeserfreien Flachvektor (828 -> d).
  * `cell_blocks` Schichten `nn.TransformerEncoderLayer` ueber alle 37 Token (kein BatchNorm).
  * Ausgabe: Feld-Token -> 2 Logits (Ego, Gegner) "neu gefuellt"; Slot = Mittel der 4 Feld-Token des Slots ->
    2 Logits "vollendet"; globales Token -> 2 `estimated_score` (Regression, Skala des Vektors = Punkte / 100).
    Die Projektionswerte gehen als sigmoid(Logit) in den Vektor (die echten Werte sind 0/1).
  STANDARDS SIND ANNAHMEN, NICHT GEMESSEN (Regel 0): hidden 512 / layers 3 (MLP), cell_d 64, cell_blocks 2,
  cell_heads 4 (klein gegen das Basisnetz, vier Koepfe teilen d = 64 glatt).

Torch ist die einzige Abhaengigkeit (neural_net fuer die Index-Tabelle).
"""
from __future__ import annotations

import math

import torch
import torch.nn as nn

import neural_net

SOLVER_INDICES = tuple(neural_net.SOLVER_INPUT_INDICES)
N_SOLVER = len(SOLVER_INDICES)  # 92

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
