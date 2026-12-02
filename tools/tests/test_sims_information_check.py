# -*- coding: utf-8 -*-
"""Tests fuer tools/probes/sims_information_check.py auf synthetischen Records.

Kein Wheel, keine Korpusdatei, kein torch: Partien werden von Hand in der Form gebaut,
die group_games liefert ({key: {"file", "records"}}). Geprueft werden der Bestandsmodus
`win` (Brier gegen den Ausgang) und der Modus `u` (U-Brier gegen u_real, Definition wie
corpus_dataset.effective_margin_of_step, engine/py/corpus_dataset.py:442-463).

Stil unittest (pre-commit-Hook laeuft `unittest discover`).
"""
import math
import os
import sys
import unittest

_ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
sys.path.insert(0, os.path.join(_ROOT, "tools", "probes"))

import sims_information_check as sic  # noqa: E402

K = 0.25


def _act(i):
    return {"type": "stone", "color": "rot", "factory_index": i, "row": 1, "moon_order": []}


def _rec(rnd, player, rq, wp, scores, winner, teacher=0, completed=True, kind="main"):
    return {
        "state": {"phase": "drafting", "round": rnd, "move": rnd},
        "valid_actions": [_act(0), _act(1)],
        "label_source": "teacher",
        "player": player,
        "root_q": rq,
        "root_win_p": wp,
        "scores": list(scores),
        "winner": winner,
        "completed": completed,
        "teacher_action": _act(teacher),
        "search_sims": {"node_kind": kind, "budget": 100, "executed": 100},
    }


def _games(values, scores=(60, 50), winner=0):
    """Eine Partie mit zwei Drafting-Records (Spieler 0 in R1, Spieler 1 in R2)."""
    recs = [_rec(1, 0, values[0], values[0], scores, winner),
            _rec(2, 1, values[1], values[1], scores, winner)]
    return {"g1": {"file": "f0.pkl", "records": recs}}


def _u(m):
    return 1.0 / (1.0 + math.exp(-K * m)) - 0.5


class EffectiveMarginTest(unittest.TestCase):
    def test_sign_from_mover_view(self):
        self.assertEqual(sic.effective_margin({"player": 0, "scores": [60, 50], "winner": 0}), 10.0)
        self.assertEqual(sic.effective_margin({"player": 1, "scores": [60, 50], "winner": 0}), -10.0)

    def test_tie_follows_winner(self):
        self.assertEqual(sic.effective_margin({"player": 1, "scores": [40, 40], "winner": 1}), 1.0)
        self.assertEqual(sic.effective_margin({"player": 0, "scores": [40, 40], "winner": 1}), -1.0)

    def test_unknown(self):
        self.assertIsNone(sic.effective_margin({"player": 0, "winner": 0}))
        self.assertIsNone(sic.effective_margin({"player": 0, "scores": [1, 0]}))
        self.assertIsNone(sic.effective_margin(
            {"player": 0, "scores": [1, 0], "winner": 0, "completed": False}))

    def test_realized_utility(self):
        self.assertAlmostEqual(sic.realized_utility({"player": 0, "scores": [60, 50], "winner": 0}, K),
                               _u(10.0), places=12)
        self.assertAlmostEqual(sic.realized_utility({"player": 1, "scores": [60, 50], "winner": 0}, K),
                               _u(-10.0), places=12)

    def test_config_k(self):
        # tragende Konstante aus config.py, nicht im Werkzeug dupliziert
        sys.path.insert(0, os.path.abspath(_ROOT))
        from config import MARGIN_UTILITY_K
        self.assertEqual(sic.utility_k(), float(MARGIN_UTILITY_K))


class PairedRowsTest(unittest.TestCase):
    def test_win_mode_unchanged(self):
        rows, skipped = sic.paired_rows(_games([0.7, 0.4]), _games([0.8, 0.3]))
        self.assertEqual(skipped, {})
        self.assertEqual([r["y"] for r in rows], [1.0, 0.0])
        res = sic.summarize(rows, ["f0.pkl"])
        e = res["all"]["root_win_p"]
        self.assertAlmostEqual(e["brier_low"], ((0.7 - 1) ** 2 + 0.4 ** 2) / 2, places=12)
        self.assertAlmostEqual(e["brier_high"], ((0.8 - 1) ** 2 + 0.3 ** 2) / 2, places=12)
        self.assertAlmostEqual(e["abs_move"]["mean"], 0.1, places=12)

    def test_default_target_is_win(self):
        a = sic.paired_rows(_games([0.7, 0.4]), _games([0.8, 0.3]))
        b = sic.paired_rows(_games([0.7, 0.4]), _games([0.8, 0.3]), target="win")
        self.assertEqual(a, b)
        self.assertEqual(sic.summarize(a[0], ["f0.pkl"]), sic.summarize(b[0], ["f0.pkl"], target="win"))

    def test_u_mode(self):
        rows, _ = sic.paired_rows(_games([0.7, 0.4]), _games([0.8, 0.3]), target="u", k=K)
        self.assertAlmostEqual(rows[0]["y"], _u(10.0), places=12)
        self.assertAlmostEqual(rows[1]["y"], _u(-10.0), places=12)
        res = sic.summarize(rows, ["f0.pkl"], target="u")
        e = res["all"]["root_q"]
        want_low = ((0.7 - 0.5 - _u(10)) ** 2 + (0.4 - 0.5 - _u(-10)) ** 2) / 2
        want_high = ((0.8 - 0.5 - _u(10)) ** 2 + (0.3 - 0.5 - _u(-10)) ** 2) / 2
        self.assertAlmostEqual(e["brier_low"], want_low, places=12)
        self.assertAlmostEqual(e["brier_high"], want_high, places=12)
        self.assertAlmostEqual(e["diff_low_minus_high"]["mean"], want_low - want_high, places=12)
        self.assertAlmostEqual(e["abs_move"]["mean"], 0.1, places=12)

    def test_u_mode_skips_incomplete_and_needs_k(self):
        g = _games([0.7, 0.4])
        g["g1"]["records"][0]["completed"] = False
        h = _games([0.8, 0.3])
        h["g1"]["records"][0]["completed"] = False
        rows, skipped = sic.paired_rows(g, h, target="u", k=K)
        self.assertEqual(len(rows), 1)
        self.assertEqual(skipped, {"no_outcome": 1})
        with self.assertRaises(ValueError):
            sic.paired_rows(g, h, target="u")

    def test_tie_counts_in_u_but_not_in_win_without_winner(self):
        g, h = _games([0.6, 0.5], scores=(40, 40), winner=1), _games([0.6, 0.5], scores=(40, 40), winner=1)
        rows, _ = sic.paired_rows(g, h, target="u", k=K)
        self.assertAlmostEqual(rows[0]["y"], _u(-1.0), places=12)  # Spieler 0, Sieger 1
        self.assertAlmostEqual(rows[1]["y"], _u(1.0), places=12)


if __name__ == "__main__":
    unittest.main()
