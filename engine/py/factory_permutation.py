# -*- coding: utf-8 -*-
"""Vertauschen der vier kleinen Fabriken im Training (`PREREG_factory_permutation_augmentation.md`, g4-b24).

Die Nummer einer kleinen Fabrik bedeutet im Spiel nichts, im Netz hat aber jede ihren festen Platz. Je Zeile und Schritt
wird eine der 24 Nummerierungen gezogen und auf Eingang, Policy-Ziel und Zugmaske angewandt. Wertziele, Brettkanaele,
Cache und Val-Satz bleiben unveraendert, die Inferenz auch.

Ohne den Knopf fasst keiner der Bausteine etwas an, auch keinen Zufallsgenerator. Der eigene Zufallsstrom haengt nur an
Seed und Epoche: ein fortgesetzter Lauf zieht dieselben Nummerierungen.

- `factory_permutation_config_error`     Vorab-Pruefung (train.py)
- `factory_permutation_manifest_fields`  Manifest, Fingerabdruck, Checkpoint (train.py)
- `make_factory_permuter`                einmal je Epoche, None ohne Knopf (train.py)
"""
from __future__ import annotations

import itertools

import torch

N_FACTORIES = 4
PERMUTATIONS = tuple(itertools.permutations(range(N_FACTORIES)))
FLAT_WIDTH = 1127                          # loeserfreie g4/g5-Breite, nur fuer sie stimmen die Plaetze
N_ACTIONS = 451
# (Beginn, Werte je Fabrik) im Flachvektor: Sonnenseite und Chip; Mondseite; Fabrik der offenen Mondreihenfolge
FLAT_BLOCKS = ((35, 12), (616, 15), (796 + 127, 1))
STONE_BASE, STONE_COLORS, STONE_ROWS, STONE_STRIDE = 10, 5, 8, 6   # neural_net.action_to_id, Typ "stone"
BONUS_CHIP_BASE = 401


def _source_table(width: int, groups) -> torch.Tensor:
    """[24, width]: neue Stelle -> alte Stelle. `groups` sind Listen (Beginn, Laenge), je vier Fabriken hintereinander;
    auf Platz k steht danach der Inhalt der alten Fabrik `order[k]`."""
    table = torch.arange(width).repeat(len(PERMUTATIONS), 1)
    for p, order in enumerate(PERMUTATIONS):
        for start, length in groups:
            for k, old in enumerate(order):
                table[p, start + k * length:start + (k + 1) * length] = torch.arange(start + old * length,
                                                                                     start + (old + 1) * length)
    return table


def flat_table() -> torch.Tensor:
    return _source_table(FLAT_WIDTH, FLAT_BLOCKS)


def action_table() -> torch.Tensor:
    stones = [(STONE_BASE + STONE_STRIDE * i, 1) for i in range(STONE_COLORS * STONE_ROWS)]
    return _source_table(N_ACTIONS, stones + [(BONUS_CHIP_BASE, 1)])


def permute_rows(x: torch.Tensor, table: torch.Tensor, choice: torch.Tensor) -> torch.Tensor:
    """Zeile i von `x` nach der Nummerierung `choice[i]` umordnen."""
    if x.shape[1] != table.shape[1]:
        raise ValueError(f"Breite {x.shape[1]}, erwartet {table.shape[1]}")
    return x.gather(1, table[choice])


class FactoryPermuter:
    def __init__(self, seed: int, epoch: int, device):
        self.generator = torch.Generator(device=device).manual_seed(int(seed) * 1_000_003 + int(epoch))
        self.device = device
        self.flat, self.actions = flat_table().to(device), action_table().to(device)

    def __call__(self, states, targets_p, masks):
        choice = torch.randint(len(PERMUTATIONS), (states.shape[0],), generator=self.generator, device=self.device)
        return (permute_rows(states, self.flat, choice), permute_rows(targets_p, self.actions, choice),
                permute_rows(masks, self.actions, choice))


def factory_permutation_config_error(active: bool, encoder: str) -> str | None:
    if not active:
        return None
    from config import INPUT_SIZE, NUM_ACTIONS
    if encoder != "entity" or INPUT_SIZE != FLAT_WIDTH or NUM_ACTIONS != N_ACTIONS:
        return (f"--permute-factories braucht --encoder entity mit {FLAT_WIDTH} Eingangswerten und {N_ACTIONS} Zuegen, "
                f"hat {encoder}, {INPUT_SIZE}, {NUM_ACTIONS}.")
    return None


def factory_permutation_manifest_fields(active: bool) -> dict:
    return {"permute_factories": True} if active else {}


def make_factory_permuter(dataset, epoch: int, device):
    """`dataset.factory_permutation_seed` setzt train.py nur mit dem Knopf und nur am TRAININGS-Datensatz."""
    seed = getattr(dataset, "factory_permutation_seed", None)
    return None if seed is None else FactoryPermuter(seed, epoch, device)
