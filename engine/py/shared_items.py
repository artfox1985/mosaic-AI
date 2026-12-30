# -*- coding: utf-8 -*-
"""Fabriken und Kuppelplatten als eigene Tokens neben den Zellen (`PREREG_shared_factory_weights.md` par.3 und par.9, g4-b25).

Welche Nummer eine kleine Fabrik, eine offene oder eine gezogene Kuppelplatte hat, bedeutet im Spiel nichts. Statt eigener
Spalten und Zugzeilen je Nummer gibt es je SORTE einen Leser und einen Zugkopf, die fuer jedes Ding gleich rechnen:

    Ding (28 Werte) --Leser--> Token --Rumpf, zusammen mit den 36 Zellen--> Merkmale --Summe je Gruppe--> Flach-Zweig
                                                                               |
    Policy-Merkmale der Stellung ----------------------------------------------+--Zugkopf--> Zuege dieses Dings

Gruppen: 4 Fabriken, 3 offene Platten, 4 gezogene Platten; die beiden Plattengruppen teilen Leser und Zugkopf, ein gelernter
Versatz unterscheidet sie. Die Tokens tragen keine Platznummer. Damit gilt ohne Lernen: umnummerierte Dinge geben denselben
Wert und mitgetauschte Zugempfehlungen. Leere Plattenplaetze sind ausgeblendet: kein Token liest sie, ihre Merkmale sind
0. Eine leere Fabrik bleibt sichtbar (sie sagt etwas ueber den Stand der Runde). Eingangsvektor (1.127) und Zugnummern (451) aendern sich nicht; das Netz sortiert
selbst um. Rechenkern der Engine: `engine/src/entity_infer/shared_items.rs`.

- `shared_items_config_error`, `shared_items_manifest_fields`   Vorab-Pruefung und Manifest (train.py)
- `prepare_warm_start`, `finish_model`                          vor und nach dem Laden des Startnetzes (train.py)
- `install_shared_items`, `is_shared_items_state`               Einbau und Erkennung im Checkpoint (neural_net.py)
"""
from __future__ import annotations

import torch
import torch.nn as nn

from factory_permutation import BONUS_CHIP_BASE, FLAT_BLOCKS, FLAT_WIDTH, N_ACTIONS, N_FACTORIES
from factory_permutation import STONE_BASE, STONE_COLORS, STONE_ROWS, STONE_STRIDE

MARKER_KEY = "shared_items_marker"          # Puffer im state_dict (Muster ROW_INFO_MARKER_KEY)
META_KEY = "mosaic.shared_items"            # ONNX metadata_props, Lesestelle entity_infer/shared_items.rs
META_VALUE = "v1"

ITEM_VALUES = 28                            # Fabrik: 12 + 15 + 1; Platte: 4 Felder x (5 Farben, Wild, Spezial)
READER_HIDDEN, MOVES_HIDDEN = 64, 64
N_DISPLAY, N_DRAWN, N_SLOTS, N_CELLS, N_COLORS = 3, 4, 9, 4, 5
DISPLAY_BASE, DISPLAY_STRIDE = 681, 8       # features.rs Abschnitt 9: je Feld (belegt, Farbe / 5)
DISPLAY_TYPE_BASE = 714                     # Abschnitt 12: je Platte (Spezial, Wild)
DRAWN_BASE = 796 + 151                      # pending_stage.rs, Muster der gezogenen Platten
DISPLAY_MOVE_BASE, DRAWN_MOVE_BASE = 328, 355
FACTORY_MOVES = STONE_COLORS * STONE_ROWS + 1


def factory_columns() -> list[list[int]]:
    """[Fabrik][28] -> Stelle im Flachvektor."""
    return [[start + k * width + i for start, width in FLAT_BLOCKS for i in range(width)] for k in range(N_FACTORIES)]


def display_columns() -> list[list[int]]:
    """[Platte][6]: vier Farbwerte, dann Spezial, Wild. Das Feld "belegt" ist in der Auslage immer 0 und entfaellt."""
    return [[DISPLAY_BASE + DISPLAY_STRIDE * t + 2 * c + 1 for c in range(N_CELLS)]
            + [DISPLAY_TYPE_BASE + 2 * t, DISPLAY_TYPE_BASE + 2 * t + 1] for t in range(N_DISPLAY)]


def drawn_columns() -> list[list[int]]:
    return [[DRAWN_BASE + ITEM_VALUES * t + i for i in range(ITEM_VALUES)] for t in range(N_DRAWN)]


def rest_columns() -> list[int]:
    """Alle Stellen, die zu keinem Ding gehoeren, in alter Reihenfolge."""
    used = {c for group in (factory_columns(), drawn_columns()) for item in group for c in item}
    used |= set(range(DISPLAY_BASE, DISPLAY_BASE + DISPLAY_STRIDE * N_DISPLAY))
    used |= set(range(DISPLAY_TYPE_BASE, DISPLAY_TYPE_BASE + 2 * N_DISPLAY))
    return [c for c in range(FLAT_WIDTH) if c not in used]


def item_moves() -> list[int]:
    """Zugnummern in der Reihenfolge der Zugkoepfe: Fabriken, offene Platten, gezogene Platten."""
    factory = [m for k in range(N_FACTORIES)
               for m in [STONE_BASE + STONE_STRIDE * i + k for i in range(STONE_COLORS * STONE_ROWS)] + [BONUS_CHIP_BASE + k]]
    return factory + [base + N_SLOTS * t + s for base, n in ((DISPLAY_MOVE_BASE, N_DISPLAY), (DRAWN_MOVE_BASE, N_DRAWN))
                      for t in range(n) for s in range(N_SLOTS)]


def rest_moves() -> list[int]:
    used = set(item_moves())
    return [m for m in range(N_ACTIONS) if m not in used]


N_REST_VALUES, N_REST_MOVES = len(rest_columns()), len(rest_moves())
GROUPS = (N_FACTORIES, N_DISPLAY, N_DRAWN)
HIDDEN_SCORE = -1e4                         # auf q*k vor der Skala; e^(-1e4 / Wurzel dk) ist 0
N_ITEMS = sum(GROUPS)


def flat_branch_inputs(d_model: int) -> int:
    return N_REST_VALUES + len(GROUPS) * d_model


def _reader(d_model: int) -> nn.Sequential:
    return nn.Sequential(nn.Linear(ITEM_VALUES, READER_HIDDEN), nn.ReLU(), nn.Linear(READER_HIDDEN, d_model))


class ItemMoves(nn.Module):
    """Zugkopf einer Sorte. Der Beitrag der Stellung wird je Zeile einmal gerechnet und zu jedem Ding addiert."""

    def __init__(self, context_width: int, d_model: int, n_moves: int):
        super().__init__()
        self.context = nn.Linear(context_width, MOVES_HIDDEN)
        self.item = nn.Linear(d_model, MOVES_HIDDEN)
        self.out = nn.Linear(MOVES_HIDDEN, n_moves)

    def forward(self, context: torch.Tensor, items: torch.Tensor) -> torch.Tensor:
        return self.out(torch.relu(self.item(items) + self.context(context).unsqueeze(1))).flatten(1)


class SharedItems(nn.Module):
    def __init__(self, context_width: int, d_model: int):
        super().__init__()
        self.factory_reader, self.tile_reader = _reader(d_model), _reader(d_model)
        self.drawn_kind = nn.Parameter(torch.randn(d_model) * 0.02)     # Versatz gezogener gegen offene Platten
        self.factory_moves = ItemMoves(context_width, d_model, FACTORY_MOVES)
        self.tile_moves = ItemMoves(context_width, d_model, N_SLOTS)
        order = torch.tensor(rest_moves() + item_moves())
        for name, value in (("factory_at", torch.tensor(factory_columns())), ("display_at", torch.tensor(display_columns())),
                            ("drawn_at", torch.tensor(drawn_columns())), ("rest_at", torch.tensor(rest_columns())),
                            ("move_at", torch.argsort(order)), ("color_ids", torch.arange(1.0, N_COLORS + 1))):
            self.register_buffer(name, value, persistent=False)

    def _pick(self, x_flat: torch.Tensor, at: torch.Tensor) -> torch.Tensor:
        return x_flat[:, at.reshape(-1)].reshape(-1, at.shape[0], at.shape[1])

    def display_tiles(self, x_flat: torch.Tensor) -> torch.Tensor:
        """Auslage in der Schreibweise der Zwischenstufe: je Feld 5 Farben, Wild, Spezial; leerer Platz = lauter Nullen."""
        raw = self._pick(x_flat, self.display_at)
        color = (raw[:, :, :N_CELLS] * N_COLORS).unsqueeze(-1)                              # [B,3,4,1], 0 = keine Farbe
        one_hot = torch.relu(1.0 - (color - self.color_ids).abs())
        blank = torch.relu(1.0 - color)
        special, wild = raw[:, :, 4:5].unsqueeze(-1), raw[:, :, 5:6].unsqueeze(-1)
        return torch.cat([one_hot, blank * wild, blank * special], dim=-1).reshape(-1, N_DISPLAY, ITEM_VALUES)

    def tokens(self, x_flat: torch.Tensor) -> tuple[torch.Tensor, torch.Tensor]:
        """([B, 11, d] vor dem Rumpf: Fabriken, offene, gezogene Platten; [B, 11] 1 = da, 0 = leerer Plattenplatz)."""
        display, drawn = self.display_tiles(x_flat), self._pick(x_flat, self.drawn_at)
        factories = self.factory_reader(self._pick(x_flat, self.factory_at))
        tokens = torch.cat([factories, self.tile_reader(display), self.tile_reader(drawn) + self.drawn_kind], dim=1)
        filled = torch.cat([display.sum(-1), drawn.sum(-1)], dim=1)          # je Platte 4 gesetzte Werte, leer 0
        return tokens, torch.cat([torch.ones_like(factories[:, :, 0]), 1.0 - torch.relu(1.0 - filled)], dim=1)

    def hide(self, present: torch.Tensor) -> torch.Tensor:
        """[B, 1, 1, 47] fuer die Aufmerksamkeit: Zellen und vorhandene Dinge 0, leere Plaetze `HIDDEN_SCORE`."""
        cells = torch.zeros_like(present[:, :1]).repeat(1, 36)
        return torch.cat([cells, (1.0 - present) * HIDDEN_SCORE], dim=1).unsqueeze(1).unsqueeze(1)

    def flat_values(self, x_flat: torch.Tensor, items) -> torch.Tensor:
        """Eingang des Flach-Zweigs: was zu keinem Ding gehoert, dazu je Gruppe die Summe der Merkmale nach dem Rumpf."""
        return torch.cat([x_flat[:, self.rest_at]] + [group.sum(1) for group in items], dim=1)

    def moves(self, context: torch.Tensor, rest: torch.Tensor, items) -> torch.Tensor:
        """Alle 451 Zuege in der Nummerierung der Engine."""
        factories, display, drawn = items
        logits = torch.cat([rest, self.factory_moves(context, factories), self.tile_moves(context, display),
                            self.tile_moves(context, drawn)], dim=1)
        return logits[:, self.move_at]


def split_groups(tokens: torch.Tensor) -> tuple[torch.Tensor, ...]:
    """[B, 11, d] nach dem Rumpf -> je Gruppe ein Stueck."""
    a, b = N_FACTORIES, N_FACTORIES + N_DISPLAY
    return tokens[:, :a], tokens[:, a:b], tokens[:, b:]


def shared_items_config_error(active: bool, encoder: str, permute_factories: bool = False) -> str | None:
    if not active:
        return None
    from config import INPUT_SIZE, NUM_ACTIONS
    if encoder != "entity" or INPUT_SIZE != FLAT_WIDTH or NUM_ACTIONS != N_ACTIONS:
        return (f"--shared-items braucht --encoder entity mit {FLAT_WIDTH} Eingangswerten und {N_ACTIONS} Zuegen, "
                f"hat {encoder}, {INPUT_SIZE}, {NUM_ACTIONS}.")
    if permute_factories:
        return "--shared-items und --permute-factories zusammen sind sinnlos: die Gleichheit ist schon eingebaut."
    return None


def install_shared_items(net) -> None:
    """Ersetzt am Entity-Netz die Eingangsschicht des Flach-Zweigs und die letzte Policy-Schicht. Spalten und Zugzeilen, die zu
    keinem Ding gehoeren, kommen aus den ersetzten Schichten; Leser, Zugkoepfe und ihre Eingangsspalten sind frisch. Auf einem
    warm geladenen Netz ist das der Warmstart, auf einem frischen die Bauform."""
    first, last = net.flat_branch[0], net.policy_head[-1]
    if first.in_features != FLAT_WIDTH or last.out_features != N_ACTIONS or len(net.policy_head) != 3:
        raise ValueError(f"gemeinsame Gewichte brauchen {FLAT_WIDTH} Eingangswerte, {N_ACTIONS} Zuege und einen zweilagigen "
                         f"Policy-Kopf, das Netz hat {first.in_features}, {last.out_features}, {len(net.policy_head)} Teile")
    device, d_model = first.weight.device, net.conv.d_model
    new_first = nn.Linear(flat_branch_inputs(d_model), first.out_features).to(device)
    new_last = nn.Linear(last.in_features, N_REST_MOVES).to(device)
    with torch.no_grad():
        new_first.weight[:, :N_REST_VALUES] = first.weight[:, rest_columns()]
        new_first.bias.copy_(first.bias)
        new_last.weight.copy_(last.weight[rest_moves()])
        new_last.bias.copy_(last.bias[rest_moves()])
    net.flat_branch[0], net.policy_head[-1] = new_first, new_last
    net.shared_items = SharedItems(last.in_features, d_model).to(device)
    net.register_buffer(MARKER_KEY, torch.ones(1, device=device))


def is_shared_items_state(state: dict) -> bool:
    return MARKER_KEY in state


def prepare_warm_start(net, old_state: dict, active: bool) -> None:
    """Vor dem Laden (`--load`): traegt schon der Start-Checkpoint die Form, muss das Netz sie vorher haben."""
    if not is_shared_items_state(old_state):
        return
    if not active:
        raise SystemExit("❌ der Start-Checkpoint traegt gemeinsame Gewichte; ohne --shared-items gingen sie verloren.")
    install_shared_items(net)


def finish_model(net, active: bool) -> None:
    """Nach dem Laden bzw. ohne `--load`: Form einbauen, falls verlangt und noch nicht da."""
    if active and net.shared_items is None:
        install_shared_items(net)
        print(f"   ↔ Fabriken und Platten als Tokens: {N_REST_VALUES} Eingangsspalten und {N_REST_MOVES} Zugzeilen uebernommen, Leser und "
              "Zugkoepfe frisch", flush=True)


def shared_items_manifest_fields(active: bool) -> dict:
    return {"shared_items": True} if active else {}
