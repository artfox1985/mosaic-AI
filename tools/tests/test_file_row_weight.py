# -*- coding: utf-8 -*-
"""engine/py/file_row_weight.py (PREREG_entity_net_tiling.md par.4i-h-4 Punkt 3f): Faktor, Zuordnung Zeile zu Datei,
Wirkung auf Policy- und Wertgewicht, Default aus, train.py ruft nichts ohne die Option auf."""
from __future__ import annotations

import os
import sys
import tempfile
import unittest
from pathlib import Path

import torch

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(Path(__file__).resolve().parent))

import file_row_weight as fw  # noqa: E402
from source_parser import module_literal, parser_from_main_block  # noqa: E402


class _DS:
    def __init__(self, n):
        self.policy_weights = torch.ones(n, dtype=torch.float32)
        self.value_weights = torch.ones(n, dtype=torch.float32)

    def __len__(self):
        return len(self.policy_weights)


NAMES = ["a_1.pkl", "b_3.pkl", "dag_2.pkl", "dag_4.pkl"]  # sortiert wie die Merge-Reihenfolge
ROWS = [10, 20, 5, 5]  # 10 DAgger-Zeilen von 40


class FactorTest(unittest.TestCase):
    def test_share_is_reached(self):
        k = fw.factor_for_share(10, 40, 0.2)
        self.assertAlmostEqual(k * 10 / (k * 10 + 30), 0.2)
        self.assertAlmostEqual(k, 0.2 * 30 / (0.8 * 10))

    def test_undefined_cases_raise(self):
        for args in ((0, 40, 0.2), (40, 40, 0.2)):
            with self.assertRaises(ValueError):
                fw.factor_for_share(*args)

    def test_spec_parsing(self):
        rx, share = fw.parse_share_spec("dag_=0.2")
        self.assertTrue(rx.search("dag_2.pkl"))
        self.assertEqual(share, 0.2)
        for bad in ("dag_", "dag_=x", "dag_=0", "dag_=1", "=0.2", "([=0.2"):
            with self.assertRaises(ValueError):
                fw.parse_share_spec(bad)

    def test_config_error_default_off_is_none(self):
        self.assertIsNone(fw.file_weight_config_error(None, None))
        self.assertIn("--cache-file", fw.file_weight_config_error("dag_=0.2", None))


class ApplyTest(unittest.TestCase):
    def _cache(self, tmp):
        cache = os.path.join(tmp, "c.h5")
        fw.write_file_rows_sidecar(NAMES, ROWS, cache)
        return cache

    def test_row_to_file_assignment_and_shares(self):
        with tempfile.TemporaryDirectory() as tmp:
            cache = self._cache(tmp)
            ds = _DS(40)
            rep = fw.apply_file_weight_share(ds, "dag_=0.2", ["x/" + n for n in reversed(NAMES)], cache)
            k = rep["k"]
            exp = torch.tensor([1.0] * 10 + [1.0] * 20 + [k] * 5 + [k] * 5)
            self.assertTrue(torch.allclose(ds.policy_weights, exp))
            self.assertTrue(torch.allclose(ds.value_weights, exp))
            self.assertAlmostEqual(rep["share_of_policy_weights_sum"]["after"], 0.2, places=6)
            self.assertEqual((rep["n_match_rows"], rep["n_rows"], rep["n_match_files"]), (10, 40, 2))

    def test_zero_weights_stay_zero(self):
        with tempfile.TemporaryDirectory() as tmp:
            cache = self._cache(tmp)
            ds = _DS(40)
            ds.policy_weights[32] = 0.0
            fw.apply_file_weight_share(ds, "dag_=0.2", NAMES, cache)
            self.assertEqual(float(ds.policy_weights[32]), 0.0)

    def test_default_off_changes_nothing(self):
        ds = _DS(40)
        self.assertIsNone(fw.apply_file_weight_share(ds, None, NAMES, None))
        self.assertTrue(torch.equal(ds.policy_weights, torch.ones(40)))

    def test_mismatches_abort(self):
        with tempfile.TemporaryDirectory() as tmp:
            cache = self._cache(tmp)
            with self.assertRaises(SystemExit):
                fw.apply_file_weight_share(_DS(39), "dag_=0.2", NAMES, cache)
            with self.assertRaises(SystemExit):
                fw.apply_file_weight_share(_DS(40), "dag_=0.2", NAMES[:3], cache)
            with self.assertRaises(SystemExit):
                fw.apply_file_weight_share(_DS(40), "dag_=0.2", NAMES, os.path.join(tmp, "fehlt.h5"))


class TrainPyWiringTest(unittest.TestCase):
    def test_option_default_is_none_and_train_py_guards_every_call(self):
        parser = parser_from_main_block(REPO / "train.py", extra_names={
            "VALUE_HEAD_VARIANTS": module_literal(REPO / "engine" / "py" / "neural_net.py", "VALUE_HEAD_VARIANTS")})
        self.assertIsNone(parser.parse_args(["--name", "x"]).file_weight_share)
        self.assertEqual(parser.parse_args(["--name", "x", "--file-weight-share", "d=0.2"]).file_weight_share, "d=0.2")
        src = (REPO / "train.py").read_text(encoding="utf-8")
        self.assertEqual(src.count("apply_file_weight_share("), 1)


if __name__ == "__main__":
    unittest.main()
