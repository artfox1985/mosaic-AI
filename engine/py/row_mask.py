# -*- coding: utf-8 -*-
"""Zeilenmaske fuer das Training (PREREG_entity_deviation_excursion_benefit.md par.10.6, g4-b06/b07/b15/b16).

Eine Maske ist ein .npy mit 0/1 je Zeile des TRAININGS-Datensatzes (gebaut von tools/build_row_masks.py).
0 nimmt die Zeile aus Policy- UND Wertverlust. Die Zeile bleibt im Datensatz (Batch-Folge und
Zeilenzahl unveraendert).

Kein eigener Weg durch Lader und Verlust: die Maske wird in die zwei vorhandenen Zeilengewichte
gefaltet. `policy_weights` -> `pol_w` (train_losses.policy_loss); `value_weights` -> `rw`
(train_losses.fold_value_weight: Wert, Margin samt Rundenbloecken, Punkte, Gegnerpunkte). Fehlt
`value_weights`, legt die Maske das Feld an; `__getitem__`/`get_batch` haengen es dann an.

NUR den Trainings-Datensatz uebergeben, nie den Validierungs-Datensatz. Ohne Maske (`path` leer)
wird nichts angefasst.
"""
from __future__ import annotations

import hashlib
import os

import numpy as np


def file_sha256(path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def load_row_mask(path) -> np.ndarray:
    return np.load(path, allow_pickle=False)


def row_mask_config_error(path, n_rows: int | None = None) -> str | None:
    """`None` = in Ordnung. Ohne `n_rows` (Vorab-Pruefung vor dem Datenaufbau) entfaellt die
    Laengenpruefung."""
    if not path:
        return None
    if not os.path.isfile(path):
        return f"--row-mask {path}: Datei fehlt."
    try:
        mask = load_row_mask(path)
    except (OSError, ValueError) as e:
        return f"--row-mask {path}: nicht als .npy lesbar ({e})."
    if mask.ndim != 1:
        return f"--row-mask {path}: erwartet eine Dimension, hat {mask.ndim}."
    if n_rows is not None and mask.shape[0] != int(n_rows):
        return f"--row-mask {path}: Laenge {mask.shape[0]} != {int(n_rows)} Zeilen des Datensatzes."
    if not np.isin(mask, (0, 1)).all():
        return f"--row-mask {path}: andere Werte als 0 und 1."
    if not (mask == 0).any():
        return f"--row-mask {path}: keine einzige 0, die Maske waere wirkungslos."
    if not (mask == 1).any():
        return f"--row-mask {path}: nur Nullen, es bliebe keine Trainingszeile."
    return None


def row_mask_manifest_fields(path) -> dict:
    """Manifest-, Resume- und Checkpoint-Felder; leer ohne Maske."""
    if not path:
        return {}
    return {"row_mask": str(path).replace("\\", "/"), "row_mask_sha256": file_sha256(path)}


def apply_row_mask(dataset, path) -> str | None:
    """Maske in die Zeilengewichte des TRAININGS-Datensatzes falten (vor dem ersten Batch).
    Ohne `path` keine Aenderung und `None`, sonst eine Meldung fuer das Log."""
    if not path:
        return None
    import torch

    err = row_mask_config_error(path, len(dataset))
    if err is not None:
        raise ValueError(err)
    keep = torch.from_numpy(load_row_mask(path).astype(np.bool_))
    drop = ~keep
    n_drop = int(drop.sum())
    n_drop_policy = int((drop & (dataset.policy_weights.view(-1) > 0)).sum())

    # Neue Tensoren statt In-place: der alte Speicher kann anderweitig referenziert sein.
    pol_w = dataset.policy_weights.clone()
    pol_w[drop] = 0
    dataset.policy_weights = pol_w

    value_w = getattr(dataset, "value_weights", None)
    value_w = torch.ones(len(dataset), dtype=torch.float32) if value_w is None else value_w.clone()
    value_w[drop] = 0
    dataset.value_weights = value_w

    # Der Mondverlust traegt kein Zeilengewicht (train_losses.add_moon_term), er zaehlt Zeilen mit
    # Ziel >= 0; ohne Ziel faellt die Zeile auch dort heraus (nur Netze mit Mondkopf).
    moon = getattr(dataset, "moon_order_targets", None)
    if moon is not None:
        moon = moon.clone()
        moon[drop] = -1
        dataset.moon_order_targets = moon

    return (f"Zeilenmaske {os.path.basename(str(path))}: {n_drop:,} von {len(dataset):,} "
            f"Trainingszeilen auf Gewicht 0 (davon {n_drop_policy:,} mit Policy-Gewicht > 0)")
