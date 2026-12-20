# -*- coding: utf-8 -*-
"""Code-Review 2026-09-26 #20: ein Knoten mit NUR Siegen oder NUR Niederlagen
hat im Bradley-Terry-Fit keine endliche Schaetzung; der Report druckte eine
Scheinzahl (sie misst die Iterationszahl von `_mm_fit`). Und ein
Bootstrap-Intervall der Breite 0 sah wie hoechste Sicherheit aus.

Geprueft: `unbeaten_label` erkennt beide Faelle, `ci_label` markiert Breite 0
und uebergrosse Breite als "degeneriert" (der Anker bleibt ausgenommen), und
`report()` druckt fuer einen ungeschlagenen Knoten keine Elo-Zahl.
"""
from __future__ import annotations

import contextlib
import io
import os
import sys
import unittest
from unittest import mock

sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))
import elo_tracker as et  # noqa: E402


class UnbeatenLabel(unittest.TestCase):
    CASES = [
        ((10, 10), "alle 10 gewonnen"),
        ((0, 10), "alle 10 verloren"),
        ((5, 10), None),    # gemischt
        ((0, 0), None),     # leer
    ]

    def test_label_per_case(self):
        for args, expected in self.CASES:
            with self.subTest(wins_n=args):
                self.assertEqual(et.unbeaten_label(*args), expected)


class CiLabel(unittest.TestCase):
    CASES = [
        ((2079.9, 2079.9), {}, "degeneriert"),       # Breite 0
        ((-2600.0, 1100.0), {}, "degeneriert"),      # uebergrosse Breite
        ((900.4, 1100.6), {}, "[900, 1101]"),        # normal
        ((1000.0, 1000.0), {"is_anchor": True}, "[1000, 1000]"),   # Anker ausgenommen
        ((None, None), {}, "n/a"),
    ]

    def test_label_per_case(self):
        for args, kw, expected in self.CASES:
            with self.subTest(lo_hi=args, kw=kw):
                self.assertEqual(et.ci_label(*args, **kw), expected)


class ReportShowsNoFakeNumber(unittest.TestCase):
    def test_sweep_against_the_anchor(self):
        row = {"date": "2026-09-27", "player_a": "sweeper", "sims_a": 400,
               "player_b": et.ANCHOR_NAME, "sims_b": et.ANCHOR_SIMS,
               "wins_a": 10, "wins_b": 0, "n": 10, "comment": "Test", "units": "",
               "early_stop": False}
        fitted, *_ = et.fit_all([row])
        sweeper = et.node_key("sweeper", 400)
        # Der Fit selbst liefert die Scheinzahl weiter (Herleitung Review #20: ~2080).
        self.assertGreater(fitted[sweeper][0], 1800)
        out = io.StringIO()
        with mock.patch.object(et, "load_rows", lambda: [row]), contextlib.redirect_stdout(out):
            et.report(n_boot=20)
        line = next(ln for ln in out.getvalue().splitlines() if ln.startswith(sweeper))
        self.assertIn("unbeschr.", line)
        self.assertIn("alle 10 gewonnen", line)
        self.assertNotIn(f"{fitted[sweeper][0]:.0f}", line)


if __name__ == "__main__":
    unittest.main()
