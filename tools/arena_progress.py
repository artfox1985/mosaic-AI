"""Knappe Fortschrittszeile je Block fuer `frozen_referee_match` (Nutzer 2026-12-19: Werte, die sich je Block nicht
aendern, sind "unnoetig und verwirrend", bei Referee-Serien erst recht).

Ein Block sind `block` FERTIGE Seeds (ein Seed ist fertig, wenn alle seine Partien da sind; bei gespiegelten Seeds also
beide Sitzordnungen). Die Bloecke folgen der FERTIGSTELLUNGS-Reihenfolge, nicht der Seed-Reihenfolge: die Zeile ist eine
Fortschrittsanzeige. Die Auswertung (Bloecke in Seed-Reihenfolge, Kennzahlen) macht `tools/probes/referee_arena_summary.py`.
Margin = Punkte je Partie, Seite A minus Seite B, je Seed gemittelt; z ueber die Blockmittel.
"""
from __future__ import annotations

import time
from collections import Counter


class SeedProgress:
    def __init__(self, seeds: list[int], block: int = 5, names: tuple[str, str] = ("A", "B")):
        self.expected = Counter(int(s) for s in seeds)
        self.block = block
        self.name_a, self.name_b = names  # Modellnamen in der Zeile (Nutzer 2026-12-20)
        self.total_blocks = -(-len(self.expected) // block)
        self.pending: dict[int, list[float]] = {}
        self.done_margins: list[float] = []
        self.block_means: list[float] = []
        self.wins_a = self.wins_b = self.draws = 0
        self.t_block = time.monotonic()

    def add(self, seed: int, scores, winner, board_a: int) -> str | None:
        """Eine fertige Partie; liefert eine Zeile, sobald ein Block voll ist (oder der letzte, kuerzere)."""
        ba = int(board_a)
        if winner == ba:
            self.wins_a += 1
        elif winner == 1 - ba:
            self.wins_b += 1
        else:
            self.draws += 1
        margins = self.pending.setdefault(int(seed), [])
        margins.append(float(scores[ba] - scores[1 - ba]))
        if len(margins) < self.expected[int(seed)]:
            return None
        self.done_margins.append(sum(margins) / len(margins))
        del self.pending[int(seed)]
        n_done = len(self.done_margins)
        if n_done % self.block and n_done < len(self.expected):
            return None
        chunk = self.done_margins[len(self.block_means) * self.block:]
        self.block_means.append(sum(chunk) / len(chunk))
        return self._line(len(chunk))

    def _line(self, chunk_len: int) -> str:
        m = self.block_means
        cum = sum(m) / len(m)
        z = ""
        if len(m) > 1:
            sd = (sum((x - cum) ** 2 for x in m) / (len(m) - 1)) ** 0.5
            if sd > 0:
                z = f" (z {cum / (sd / len(m) ** 0.5):+.1f})"
        dur = time.monotonic() - self.t_block
        self.t_block = time.monotonic()
        draws = f":{self.draws}R" if self.draws else ""
        short = f", {chunk_len} Seeds" if chunk_len != self.block else ""
        a, b = self.name_a, self.name_b
        return (f"[referee] Block {len(m)}/{self.total_blocks} ({dur:.0f}s{short}) | Siege {a} {self.wins_a} : "
                f"{self.wins_b} {b}{draws} | Margin {a} minus {b}: Block {m[-1]:+.2f}, kumulativ {cum:+.2f}{z}")
