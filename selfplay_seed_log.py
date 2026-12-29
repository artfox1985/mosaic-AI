# -*- coding: utf-8 -*-
"""Protokoll der verbrauchten Chunk-Seeds einer Self-Play-Klasse.

Der Seed eines Chunks ist Basis + Zahl der VERSUCHE, nicht der fertigen Chunks: ein haengender Chunk verschiebt alle
folgenden. "Basis + fertige Chunks" konnte beim Fortsetzen darum schon gespielte Partien noch einmal erzeugen
(Review 2026-12-28, M1). Hier steht jeder Seed, aus dem Partien in den Korpus gehen, und `self_play.py` lehnt einen
Start ab, der einen davon wieder erreicht.

Naechster freier Seed: `python selfplay_seed_log.py <version> [--data-dir data]`
"""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path


def seed_log_path(data_dir, corpus_name: str) -> Path:
    return Path(data_dir) / f"seedlog_{corpus_name}.jsonl"


def record_seed(path: Path, seed: int, games: int) -> None:
    """VOR dem Speichern der Partien aufrufen: bricht der Lauf dazwischen ab, fehlt hoechstens ein Chunk, keiner ist doppelt."""
    with open(path, "a", encoding="utf-8") as f:
        # Umbruch vorweg: eine beim Absturz halb geschriebene Zeile verdirbt die naechste nicht.
        f.write("\n" + json.dumps({"seed": seed, "games": games}))
        f.flush()
        os.fsync(f.fileno())


def used_seeds(path: Path) -> list[int]:
    if not path.exists():
        return []
    seeds = []
    for line in path.read_text(encoding="utf-8").splitlines():
        try:
            seeds.append(int(json.loads(line)["seed"]))
        except (ValueError, KeyError, TypeError):
            continue  # leer oder halb geschrieben: deren Partien wurden nie gespeichert
    return seeds


def next_free_seed(path: Path) -> int | None:
    seeds = used_seeds(path)
    return max(seeds) + 1 if seeds else None


def seed_error(path: Path, base_seed: int) -> str | None:
    """Meldung, wenn ein Lauf ab `base_seed` aufwaerts einen verbrauchten Seed erreichen kann, sonst None."""
    free = next_free_seed(path)
    if free is None or base_seed >= free:
        return None
    return (f"Ab Seed {base_seed} liegen schon gespielte Chunks (Protokoll {path}). Fortsetzen mit --seed {free} und "
            f"--games <Rest>. Absichtlicher Neubeginn: Protokoll zusammen mit den alten Partien entfernen.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Naechster freier Chunk-Seed einer Self-Play-Klasse")
    parser.add_argument("version", help="wie --version (mit --tag: <version>_<tag>)")
    parser.add_argument("--data-dir", default=os.environ.get("MOSAIC_DATA_DIR", "data"))
    args = parser.parse_args()
    log = seed_log_path(args.data_dir, args.version)
    free = next_free_seed(log)
    if free is None:
        raise SystemExit(f"Kein Protokoll: {log}")
    print(free)
