# -*- coding: utf-8 -*-
"""Test fuer tools/probes/chip_usage_from_arena.py gegen ECHTE Logzeilen.

Die Zeilen stammen woertlich aus Partie 0 von
`evaluations/artifacts/g3_b11_t58_p2_g3-b11s1_vs_g3-b01s1_s20261391_fixed200.json`
(Chip-Zeilen "Bonusplättchen ... genommen" und die `[tiling_s0]`-Zeile; `[tiling_s0]`-Format:
`engine/src/self_play.rs`, `format_tiling_s0_line`). Erwartung von Hand gerechnet: Brett 0 (NetzA)
nimmt je Runde 2 Chips, setzt in Runde 3 fuenf (zwei Komplettierungen) und in Runde 5 drei
(eine Komplettierung) ein und haelt am Ende 2.
"""
from __future__ import annotations

import sys
import unittest
from pathlib import Path

_ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(_ROOT / "tools" / "probes"))
import chip_usage_from_arena as cu  # noqa: E402

TILING_S0 = (
    "[R5] [tiling_s0] p0 s0=1 r1:3,0,0,2,3,3,1,0,0,0,0,0 r2:6,0,0,4,4,20,5,0,0,1,1,4 "
    "r3:16,2,5,1,7,295,180,0,0,0,0,0 r4:11,0,0,3,4,11,4,0,0,1,1,0 r5:23,1,3,2,0,0,0,0,0,0,0,0 | "
    "p1 s0=1 r1:3,0,0,2,4,4,1,0,0,0,0,0 r2:6,1,3,1,5,25,14,0,0,0,0,0 r3:17,0,0,3,5,10,4,0,0,1,1,0 "
    "r4:18,0,0,5,4,57,36,0,0,1,1,4 r5:13,3,7,0,0,0,0,0,0,0,0,0"
)
TAKES = [
    (1, "NetzA", 1), (1, "NetzB", 3), (1, "NetzA", 2), (1, "NetzB", 4),
    (2, "NetzA", 4), (2, "NetzA", 2), (2, "NetzB", 3), (2, "NetzB", 1),
    (3, "NetzA", 3), (3, "NetzA", 2), (3, "NetzB", 1), (3, "NetzB", 4),
    (4, "NetzB", 4), (4, "NetzB", 1), (4, "NetzA", 3), (4, "NetzA", 2),
    (5, "NetzA", 4), (5, "NetzB", 3), (5, "NetzB", 1), (5, "NetzA", 2),
]


def real_game() -> dict:
    log = ["[R1] Spiel gestartet. NetzA beginnt.", "[R1] 🎴 F3: Bonusplättchen aufgedeckt!"]
    for rnd, name, fid in TAKES:
        k = sum(1 for r, n, _ in TAKES[:TAKES.index((rnd, name, fid))] if r == rnd and n == name) + 1
        log.append(f"[R{rnd}] {name}: Bonusplättchen von Fabrik {fid} genommen [{k}/2 diese Runde]")
    log += ["#a {\"x\":1}", TILING_S0, "[R5] Das Spiel ist beendet!"]
    return {"names": ["NetzA", "NetzB"], "log": log, "side_names": ["g3-b01s1", "g3-b14s1"], "pair_index": 0}


class ParseTest(unittest.TestCase):
    def test_parse_tiling_s0(self):
        with self.subTest(case="tiling_s0_fields"):
            r = cu.parse_tiling_s0(TILING_S0)
            self.assertEqual(r[0][3], {"completions": 2, "spent": 5, "held_end": 1})
            self.assertEqual(r[1][5], {"completions": 3, "spent": 7, "held_end": 0})
            self.assertEqual(set(r), {0, 1})
        with self.subTest(case="no_line_gives_none"):
            self.assertIsNone(cu.parse_tiling_s0("[R1] NetzA: rot → Slot (0,0) Space 1"))

    def test_game_stats_board0(self):
        st = cu.game_chip_stats(real_game())
        self.assertEqual([st[0][r]["taken"] for r in cu.ROUNDS], [2, 2, 2, 2, 2])
        self.assertEqual([st[0][r]["spent"] for r in cu.ROUNDS], [0, 0, 5, 0, 3])
        self.assertEqual([st[0][r]["completions"] for r in cu.ROUNDS], [0, 0, 2, 0, 1])
        self.assertEqual([st[0][r]["held_end"] for r in cu.ROUNDS], [2, 4, 1, 3, 2])

    def test_balance(self):
        with self.subTest(case="balance_holds_on_real_line"):
            st = cu.game_chip_stats(real_game())
            self.assertEqual(cu.balance_violations(st[0]), 0)
            self.assertEqual(cu.balance_violations(st[1]), 0)
        with self.subTest(case="balance_detects_break"):
            st = cu.game_chip_stats(real_game())
            st[0][3]["held_end"] += 1
            self.assertGreater(cu.balance_violations(st[0]), 0)

    def test_analyze_two_models(self):
        g1 = real_game()
        g2 = real_game()
        g2["side_names"] = ["g3-b14s1", "g3-b01s1"]  # andere Orientierung, derselbe Pair
        art = {"name_a": "g3-b01s1", "name_b": "g3-b14s1", "games": [g1, g2]}
        res = cu.analyze(art, 5)
        self.assertEqual(res["bilanz"], {"bretter_geprueft": 4, "bretter_verletzt": 0})
        self.assertEqual(res["modelle"]["g3-b01s1"]["n_bretter"], 2)
        # Modell A hat einmal Brett 0 (Rest 2) und einmal Brett 1 (Rest 0): Mittel 1
        self.assertAlmostEqual(res["modelle"]["g3-b01s1"]["mittel"]["unused_at_end"], 1.0)
        self.assertEqual(res["gepaart_B_minus_A"]["kennzahlen"]["unused_at_end"]["n_paare"], 1)


if __name__ == "__main__":
    unittest.main()
