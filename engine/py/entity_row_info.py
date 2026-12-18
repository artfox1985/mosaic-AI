# -*- coding: utf-8 -*-
"""Reihen-Info auf dem Zell-Token (PREREG_entity_net_tiling.md par.4i-h-8, Schritt B, Bauform F2).

Musterreihe r speist Brettzeile r (`round_end.rs:689-691`, `validate_tiling_action`). Das Entity-Netz mit
Knopf `entity_row_info` rechnet aus `x_flat` und `x_planes` 16 feste Kanaele (je Spieler 8) und haengt sie
VOR dem Zell-Trunk an die Planes; `conv.embed` hat dann C+16 Eingaenge. Die Rechnung hat keine Parameter,
sie ist dieselbe wie in der Stufe-(c)-Sonde (`tools/probes/solver_value_learnability.py`, die sie von hier
importiert).

Kanaele je Spieler (Reihenfolge im Ausgang: Spieler am Zug 0-7, Gegner 8-15):
0 Fuellstand/Kapazitaet der speisenden Reihe, 1 voll (>= 0,999), 2-6 Farbe der Reihe (5-fach, 0/1),
7 "Farbe passt auf offenes Feld" (`dome.rs::accepts`; Vollstaendigkeit der Reihe und Reihenfolge-Sperre
werden NICHT geprueft). Jeder Reihenwert steht auf allen 6 Zellen der Brettzeile der Reihe.

Spaltenlage der Musterreihen im Flachvektor: Spielerblock ab dem Index von `estimated_score` minus 1
(`neural_net.SOLVER_INPUT_INDICES`: 89 und 141, also Bloecke ab 88 und 140), im Block `score`,
`estimated_score`, `marker`, dann je Reihe Fuellstand und 5 Farben (6 Werte, Reihen ab Blockanfang + 3).
Im loeserfreien Vektor (`neural_net.is_solver_free_width`) fehlen die Loeser-Spalten: jede Spalte rueckt um die
Zahl der davor gestrichenen Loeser-Indizes vor (91 -> 90, 143 -> 141). Die Lage wird aus diesen Konstanten
abgeleitet, nicht hart kodiert.

Eingabewerte: das Netz gibt dem Trunk die Eingaben NACH `rescale_inputs` (input_rescale v1). Diese Skalierung
beruehrt nur Planes-Kanal 77/78 und die zwei letzten Flachwerte (Buchung), keine Brettkanaele 0-31 und keine
Musterreihen-Spalten: die Rechnung liest rohe und skalierte Eingaben identisch.

Importiert `neural_net` nur spaet (in den Funktionen): `neural_net` importiert dieses Modul selbst.
Bezeichner englisch, Inhaltssprache deutsch (CLAUDE.md)."""
from __future__ import annotations

import torch
import torch.nn as nn

ROW_INFO_CHANNELS = 16                      # je Spieler 8
PER_PLAYER_CHANNELS = ROW_INFO_CHANNELS // 2
N_ROWS = 6                                  # Musterreihen = Brettzeilen
ROW_STRIDE = 6                              # Fuellstand + 5 Farben je Reihe im Flachvektor
ROW_OFFSET_IN_BLOCK = 3                     # score, estimated_score, marker
BOARD_CHANNEL_BASE = (0, 16)                # Brettkanaele der Planes: am Zug 0-15, Gegner 16-31
ROW_INFO_MARKER_KEY = "entity_row_info_marker"      # Puffer im state_dict (Muster `TOWERS_MARKER_KEY`)
ROW_INFO_META_KEY = "mosaic.entity_row_info"        # ONNX metadata_props, Lesestelle entity_infer.rs
ROW_INFO_META_VALUE = "v1"


def pattern_row_base(flat_width: int) -> tuple[int, int]:
    """Erste Reihenspalte je Spieler (am Zug, Gegner) im Flachvektor der Breite `flat_width`."""
    import neural_net as nn_mod
    from chip_stage_features import width_without_chip_stage
    idx = nn_mod.SOLVER_INPUT_INDICES
    full = (idx[0] - 1 + ROW_OFFSET_IN_BLOCK, idx[1] - 1 + ROW_OFFSET_IN_BLOCK)
    # Der Chip-Stufen-Block (S3) steht GANZ hinten; die Variante entscheidet an der Breite ohne ihn
    # (wie `entity_infer.rs::margin_now_from_flat`, `chip_stage::chip_stage_base_width`).
    if not nn_mod.is_solver_free_width(width_without_chip_stage(int(flat_width))):
        return full
    dropped = sorted(idx)
    return tuple(b - sum(1 for d in dropped if d < b) for b in full)


def row_columns(flat_width: int) -> list[list[list[int]]]:
    """[Spieler][Reihe][0 = Fuellstand, 1-5 = Farbe] -> Spaltenindex im Flachvektor."""
    return [[[base + ROW_STRIDE * r + k for k in range(ROW_STRIDE)] for r in range(N_ROWS)]
            for base in pattern_row_base(flat_width)]


def _tokens(x_flat: torch.Tensor, x_planes: torch.Tensor, cols: torch.Tensor, row_of_cell: torch.Tensor) -> torch.Tensor:
    """[B,36,16] (Zelle = Zeile * 6 + Spalte, Kanaele je Spieler wie im Modulkopf). `cols` [2,6,6] long (Spieler,
    Reihe, Wert) wie `row_columns`, `row_of_cell` [36] long (Brettzeile jeder Zelle).

    Die Reihenwerte kommen ueber ein Gather auf die Zellen (nicht ueber ein Expand): tract (Rust-Laufzeit) bricht
    beim Optimieren ab, wenn ein expandierter Eingang vor der Einbettung im Concat-Matmul steht (gemessen
    2026-12-18 an der ersten Fassung mit `expand`: "Trying to substitute 1,6,6,8 by 1,6,1,8")."""
    b = x_flat.shape[0]
    pl_all = x_planes[:, :32].reshape(b, 32, 36)
    out = []
    for pl in (0, 1):
        vals = x_flat[:, cols[pl].reshape(-1)].reshape(b, N_ROWS, ROW_STRIDE)       # [B,Reihe,Wert]
        fill = vals[:, :, 0]                                                          # [B,6]
        color = vals[:, :, 1:]                                                        # [B,6,5]
        has_color = color.sum(dim=2).clamp(max=1.0)                                   # [B,6]
        full = (fill >= 0.999).to(x_flat.dtype)
        row_vals = torch.cat([fill.unsqueeze(-1), full.unsqueeze(-1), color], dim=2)  # [B,6,7]
        bc = BOARD_CHANNEL_BASE[pl]
        pb = pl_all[:, bc:bc + 16]                                                    # [B,16,36]
        open_cell = pb[:, 0] * (1.0 - pb[:, 1:7].sum(dim=1).clamp(max=1.0)) * (1.0 - pb[:, 15])   # [B,36]
        color_cells = color[:, row_of_cell, :].transpose(1, 2)                         # [B,5,36]
        normal_match = (pb[:, 7:12] * color_cells).sum(dim=1) * pb[:, 12]              # [B,36]
        fits = open_cell * (normal_match + pb[:, 13] * has_color[:, row_of_cell]).clamp(max=1.0)
        out.append(row_vals[:, row_of_cell, :])                                       # [B,36,7]
        out.append(fits.unsqueeze(-1))                                                # [B,36,1]
    return torch.cat(out, dim=-1)


def _row_of_cell(device=None) -> torch.Tensor:
    return torch.arange(36, device=device) // 6


def row_info_tokens(x_flat: torch.Tensor, x_planes: torch.Tensor, flat_width: int | None = None) -> torch.Tensor:
    """[B,36,16], die Token-Form von `row_info_planes` (Zellen als Token, Kanaele zuletzt)."""
    width = int(x_flat.shape[1]) if flat_width is None else int(flat_width)
    cols = torch.tensor(row_columns(width), dtype=torch.long, device=x_flat.device)
    return _tokens(x_flat, x_planes, cols, _row_of_cell(x_flat.device))


def row_info_planes(x_flat: torch.Tensor, x_planes: torch.Tensor, flat_width: int | None = None) -> torch.Tensor:
    """[B,16,6,6] aus dem Flachvektor [B,W] und den Planes [B,C,6,6] (Kanaele 0-31 roh, 0/1).
    `flat_width` (Default: Breite von `x_flat`) bestimmt die Spaltenlage (voll oder loeserfrei)."""
    tok = row_info_tokens(x_flat, x_planes, flat_width)
    return tok.transpose(1, 2).reshape(tok.shape[0], ROW_INFO_CHANNELS, 6, 6)


class RowInfoLayer(nn.Module):
    """Parameterlose Schicht fuer das Netz: die Spaltenlage ist zur Bauzeit aus der Flachbreite festgelegt
    (nicht persistente Puffer, kein Checkpoint-Inhalt, kein Zufallszug). Ausgang: Token [B,36,16]."""

    def __init__(self, flat_width: int):
        super().__init__()
        self.flat_width = int(flat_width)
        self.register_buffer("cols", torch.tensor(row_columns(self.flat_width), dtype=torch.long),
                             persistent=False)
        self.register_buffer("row_of_cell", _row_of_cell(), persistent=False)

    def forward(self, x_flat: torch.Tensor, x_planes: torch.Tensor) -> torch.Tensor:
        return _tokens(x_flat, x_planes, self.cols, self.row_of_cell)


def entity_row_info_config_error(entity_row_info, model_encoder, towers: bool,
                                 tiling_module_stage=None) -> str | None:
    """Vorab-Pruefung fuer train.py (VOR dem Datenaufbau). `None` = in Ordnung."""
    if not entity_row_info:
        return None
    if model_encoder != "entity":
        return "--entity-row-info gilt nur mit --encoder entity (Reihen-Info auf dem Zell-Token)."
    if towers:
        return "--entity-row-info ist mit der Tuerme-Bauform (--entity-architecture towers) nicht vorgesehen."
    if tiling_module_stage is not None:
        return "--entity-row-info ist mit --tiling-module-stage nicht vorgesehen."
    return None


def is_row_info_state(state: dict) -> bool:
    """True fuer Checkpoints eines Entity-Netzes mit Reihen-Info (Marker-Puffer im state_dict)."""
    return ROW_INFO_MARKER_KEY in state


def row_info_warmstart(old_state: dict, new_state: dict, entity_row_info: bool) -> tuple[dict, str | None]:
    """Warmstart (`--load`) fuer train.py. Ohne Knopf und ohne Marker im Start-Checkpoint: unveraendert
    (None). Checkpoint MIT Marker, Netz OHNE Knopf: ValueError (sonst fiele `conv.embed` still frisch aus).
    Checkpoint OHNE Marker, Netz MIT Knopf: die 16 neuen Eingangsspalten von `conv.embed.weight` werden mit 0
    aufgefuellt (hinten angehaengt, wie die Kanaele), das Netz ist beim Laden funktionsgleich zur Quelle.
    Gibt (old_state, Meldung oder None) zurueck."""
    if is_row_info_state(old_state) and not entity_row_info:
        raise ValueError("der Start-Checkpoint traegt Reihen-Info (Marker); ohne --entity-row-info ginge "
                         "conv.embed verloren")
    if not entity_row_info or is_row_info_state(old_state):
        return old_state, None
    key = "conv.embed.weight"
    if key not in old_state or key not in new_state:
        return old_state, None
    o, n = old_state[key], new_state[key]
    if (o.dim() != 2 or n.dim() != 2 or o.shape[0] != n.shape[0]
            or n.shape[1] - o.shape[1] != ROW_INFO_CHANNELS):
        return old_state, None
    widened = dict(old_state)
    widened[key] = torch.cat([o, o.new_zeros(o.shape[0], ROW_INFO_CHANNELS)], dim=1)
    return widened, (f"   ↔ {key}: Eingangsbreite {o.shape[1]} -> {n.shape[1]}, {ROW_INFO_CHANNELS} "
                     f"Reihen-Info-Spalten null-initialisiert (Schritt B, par.4i-h-8)")
