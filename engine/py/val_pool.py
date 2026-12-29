# -*- coding: utf-8 -*-
"""Pruefung von MOSAIC_VAL_POOL gegen die Groesse des Val-Splits.

Zwei Formen: eine weite Regex nennt KANDIDATEN, aus denen gezogen wird; die uebrigen gehen gewollt ins Training. Eine
Aufzaehlung ganzer Dateinamen (`tools/set_recipe_val_pool.py`) IST die Val-Liste: passt `val_frac` nicht dazu, landete
der Rest der Val-Dateien still im Training (Review 2026-12-28, L5).
"""
from __future__ import annotations


def is_exact_list(regex: str) -> bool:
    return regex.startswith("^(?:") and regex.endswith(")$")


def val_pool_error(regex: str, pool_size: int, val_size: int, val_frac: float) -> str | None:
    if pool_size < val_size:
        return (f"MOSAIC_VAL_POOL trifft nur {pool_size} Dateien, gebraucht werden {val_size} fuer val_frac={val_frac}. "
                f"Entweder den Regex weiten oder val_frac senken -- ein stillschweigend kleinerer Val-Split waere ein "
                f"anderes Mass als das registrierte.")
    if is_exact_list(regex) and pool_size > val_size:
        return (f"MOSAIC_VAL_POOL nennt {pool_size} Val-Dateien, val_frac={val_frac} ergibt aber nur {val_size}: "
                f"{pool_size - val_size} Val-Dateien gingen ins Training. val_frac anpassen.")
    return None
