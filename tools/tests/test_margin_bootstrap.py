# -*- coding: utf-8 -*-
"""Margen-Bootstrap (PREREG_v35_window.md par.14): Zaehl-Hilfen, der Knopf-Leser
`file_cache_key._bootstrap_margin_scale_key` und MOSAIC_TD_LAMBDA (par.19.4). Kein torch, keine
Dateien, kein Korpus.

Aufruf: python -X utf8 -m unittest tools.tests.test_margin_bootstrap
"""
from __future__ import annotations

import os
import sys
import unittest
from pathlib import Path
from unittest import mock

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "engine" / "py"))

from file_cache_key import (  # noqa: E402
    TD_LAMBDA_DEFAULT, _bootstrap_margin_scale_key, td_lambda_from_env, td_lambda_marker)
from margin_bootstrap import add_margin_counts, format_margin_counts  # noqa: E402

SOURCE = "MOSAIC_BOOTSTRAP_SOURCE"
SCALE = "MOSAIC_BOOTSTRAP_MARGIN_SCALE"
TD = "MOSAIC_TD_LAMBDA"


def clean_env(**env):
    """Umgebung ohne die Bootstrap-Knoepfe, plus `env`."""
    clean = {k: v for k, v in os.environ.items()
             if not k.startswith("MOSAIC_BOOTSTRAP_") and k != TD}
    clean.update(env)
    return mock.patch.dict(os.environ, clean, clear=True)


class CountsTest(unittest.TestCase):
    def test_counts_add_and_format(self):
        total = {}
        add_margin_counts(total, {1: [3, 0, 0], 4: [0, 2, 0]})
        add_margin_counts(total, None)
        add_margin_counts(total, {"1": [1, 0, 0], 5: [0, 0, 4]})
        self.assertEqual(total, {1: [4, 0, 0], 4: [0, 2, 0], 5: [0, 0, 4]})
        lines = format_margin_counts(total, "20")
        self.assertEqual(len(lines), 4)
        self.assertIn("Runde 1: 4 / 0 / 0", lines[1])


class KnobReaderTest(unittest.TestCase):
    def test_reader(self):
        with self.subTest(case="unset_and_empty_mean_stock"), clean_env():
            self.assertIsNone(_bootstrap_margin_scale_key())
        with self.subTest(case="canonical_scale"):
            for raw in ("20", "20.0", " 20 "):
                with clean_env(**{SOURCE: "margin", SCALE: raw}):
                    self.assertEqual(_bootstrap_margin_scale_key(), "20")
        for env in ({SOURCE: "margin"}, {SOURCE: "margin", SCALE: "0"}, {SCALE: "20"}, {SOURCE: "x"}):
            with self.subTest(case="invalid", env=env), clean_env(**env), self.assertRaises(ValueError):
                _bootstrap_margin_scale_key()


class TdLambdaKnobTest(unittest.TestCase):
    """par.19.4 (b14): MOSAIC_TD_LAMBDA."""

    def test_td_lambda(self):
        with self.subTest(case="stock"), clean_env():
            self.assertEqual(TD_LAMBDA_DEFAULT, 0.5)
            self.assertEqual(str(td_lambda_from_env()), "0.5")
            self.assertIsNone(td_lambda_marker(td_lambda_from_env()))
        with self.subTest(case="values_and_marker"):
            for raw, want in (("0.7", 0.7), ("0.50", 0.5), (" 1 ", 1.0)):
                with clean_env(**{TD: raw}):
                    self.assertEqual(td_lambda_from_env(), want)
            self.assertEqual(td_lambda_marker(0.7), "tdlambda0.7")
            self.assertEqual(td_lambda_marker(1.0), "tdlambda1")
            self.assertIsNone(td_lambda_marker(0.5))
        with self.subTest(case="invalid_values_raise"):
            for bad in ("0", "-0.2", "1.1", "nan", "inf", "hoch"):
                with self.subTest(value=bad), clean_env(**{TD: bad}), self.assertRaises(ValueError):
                    td_lambda_from_env()


if __name__ == "__main__":
    unittest.main()
