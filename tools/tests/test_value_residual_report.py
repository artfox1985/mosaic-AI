# -*- coding: utf-8 -*-
"""Residuen-Report des Wertkopfs (tools/probes/value_residual_report.py, Netz-Audit Pruefung (2),
PREREG_entity_search_generations.md Abschnitt "Pruefkanaele").

Festgenagelt wird nur die reine Logik (synthetische Daten, kein torch, kein Cache, kein Netz):
  1. Dekodierung der Gruppenmerkmale aus einem synthetischen Flachvektor an den Indizes der
     Tabelle, inklusive der Plausibilitaetspruefungen (verschobene Werte fallen auf).
  2. Summen je Datei und Gruppe.
  3. Bootstrap: Gruppe mit klarem Bias ist auffaellig, Gruppe ohne Bias nicht, Gruppe unter
     500 Zustaenden nie.
"""
from __future__ import annotations

import sys
import unittest
from pathlib import Path

import numpy as np

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "tools" / "probes"))

import value_residual_report as vrr  # noqa: E402


def _flat(n, round_=2, floor_ego=1, floor_opp=0, marker="ego", full_cols_ego=0, phase="drafting",
          plates=(0, 2, 4), tile_points_ego=None):
    t = vrr.flat_index_table()
    f = np.zeros((n, 890), dtype=np.float32)
    f[:, t["round"]] = round_ / 6.0
    f[:, t["floor_ego"]] = floor_ego / 4.0
    f[:, t["floor_opp"]] = floor_opp / 4.0
    if marker == "ego":
        f[:, t["marker_ego"]] = 1.0
    elif marker == "opp":
        f[:, t["marker_opp"]] = 1.0
    for k, c in enumerate(t["col_fill_ego"]):
        f[:, c] = (6 if k < full_cols_ego else 3) / 6.0
    if phase is not None:
        f[:, t["phase_onehot"][vrr.PHASE_ORDER.index(phase)]] = 1.0
    for p in plates:
        f[:, t["active_plates"][p]] = 1.0
    if tile_points_ego is not None:
        for i, c in enumerate(t["tile_points_ego"]):
            f[:, c] = tile_points_ego[i] / vrr.SCORE_NORM[i]
    return f


class DecodeTest(unittest.TestCase):
    def test_index_table_anchors(self):
        t = vrr.flat_index_table()
        self.assertEqual((t["marker_ego"], t["marker_opp"]), (90, 142))
        self.assertEqual((t["floor_ego"], t["floor_opp"]), (127, 179))
        self.assertEqual(t["col_fill_ego"], list(range(512, 518)))
        self.assertEqual(t["col_fill_opp"], list(range(549, 555)))
        self.assertEqual(t["phase_onehot"], list(range(758, 764)))
        self.assertEqual(t["active_plates"], list(range(27, 35)))

    def test_decode_values(self):
        f = np.concatenate([_flat(3, round_=1, floor_ego=4, marker="opp", full_cols_ego=2, phase="start_placement"),
                            _flat(2, round_=5, floor_ego=0, marker="none", full_cols_ego=0, phase="tiling")])
        feats, rep = vrr.decode_group_features(f)
        self.assertEqual(rep["problems"], [])
        self.assertEqual(feats["round"].tolist(), [1, 1, 1, 5, 5])
        self.assertEqual(feats["floor_ego"].tolist(), [4, 4, 4, 0, 0])
        self.assertEqual(feats["start_marker"].tolist(), [2, 2, 2, 0, 0])
        self.assertEqual(feats["full_columns_ego"].tolist(), [2, 2, 2, 0, 0])
        self.assertEqual([vrr.group_label("phase", v) for v in feats["phase"]],
                         ["start_placement"] * 3 + ["tiling"] * 2)
        self.assertNotIn("open_criteria_ego", feats)

    def test_shifted_layout_is_flagged(self):
        f = _flat(4)
        f[:, vrr.flat_index_table()["floor_ego"]] = 0.33  # kein Vielfaches von 1/4
        _, rep = vrr.decode_group_features(f)
        self.assertTrue(any(p.startswith("floor_ego") for p in rep["problems"]))
        g = _flat(4, plates=(0, 1))  # nur 2 aktive Platten
        _, rep = vrr.decode_group_features(g)
        self.assertTrue(any(p.startswith("active_plates") for p in rep["problems"]))

    def test_open_criteria_max_gap(self):
        pts = [18, 0, 5, 0, 0, 0, 0, 0]  # Platte 0 am Maximum, Platten 2 und 4 offen
        feats, rep = vrr.decode_group_features(_flat(2, plates=(0, 2, 4), tile_points_ego=pts),
                                               open_criteria="max_gap")
        self.assertEqual(rep["problems"], [])
        self.assertEqual(feats["open_criteria_ego"].tolist(), [2, 2])
        feats, _ = vrr.decode_group_features(_flat(1, plates=(1, 2, 6)), open_criteria="max_gap")
        self.assertEqual(feats["open_criteria_ego"].tolist(), [2])  # Platte 7 (Index 6) bei 0 = Maximum


class SumsAndBootstrapTest(unittest.TestCase):
    def test_per_file_group_sums(self):
        fp = np.array([0, 0, 1, 2, 2, 2])
        vals = np.array([1, 2, 1, 1, 2, 2])
        err = np.array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
        s = vrr.per_file_group_sums(fp, vals, {"err_u": err}, 3)
        self.assertEqual(s[1]["n"], [1, 1, 1])
        self.assertEqual(s[1]["sum_err_u"], [1.0, 3.0, 4.0])
        self.assertEqual(s[2]["n"], [1, 0, 2])
        self.assertEqual(s[2]["sum_err_u"], [2.0, 0.0, 11.0])

    def _groups(self, rng, n_files=75, per_file=20, bias=0.0, small=False):
        n = np.full(n_files, 2 if small else per_file, dtype=np.float64)
        if bias == 0.0:
            # deterministisch ohne Bias: Dateimittel abwechselnd +0,1 / -0,1 (kein Zufallsbefund)
            return n, n * 0.1 * np.where(np.arange(n_files) % 2 == 0, 1.0, -1.0)
        sums = np.array([rng.normal(bias, 0.1, int(k)).sum() for k in n])
        return n, sums

    def test_assess_flags_biased_group_only(self):
        rng = np.random.default_rng(0)
        idx = vrr.bootstrap_draw_indices(75)
        n_b, s_b = self._groups(rng, bias=0.05)
        n_0, s_0 = self._groups(rng, bias=0.0)
        n_s, s_s = self._groups(rng, bias=0.05, small=True)
        a_b = vrr.assess_error(n_b, s_b, idx)
        a_0 = vrr.assess_error(n_0, s_0, idx)
        a_s = vrr.assess_error(n_s, s_s, idx)
        self.assertTrue(a_b["conspicuous"])
        self.assertGreater(a_b["ci95"][0], 0)
        self.assertFalse(a_0["conspicuous"])
        self.assertLess(a_0["ci95"][0], 0)
        self.assertGreater(a_0["ci95"][1], 0)
        self.assertEqual(a_s["n"], 150)
        self.assertFalse(a_s["conspicuous"])  # unter 500 Zustaenden nie auffaellig

    def test_bootstrap_nan_for_empty_draws(self):
        idx = np.array([[0, 0], [1, 1], [0, 1]])
        d = vrr.bootstrap_mean([0, 4], [0.0, 2.0], idx)
        self.assertTrue(np.isnan(d[0]))
        self.assertAlmostEqual(d[1], 0.5)
        self.assertAlmostEqual(d[2], 0.5)

    def test_assess_groups_and_list(self):
        rng = np.random.default_rng(1)
        idx = vrr.bootstrap_draw_indices(75)
        groups = {}
        for v, bias in ((0, 0.0), (1, -0.06)):
            n, su = self._groups(rng, bias=bias)
            _, sp = self._groups(rng, bias=0.0)
            groups[v] = {"n": n.tolist(), "sum_err_u": su.tolist(), "sum_err_p": sp.tolist()}
        res = vrr.assess_groups({"start_marker": groups}, idx)
        self.assertEqual(set(res["start_marker"]), {"none", "ego"})
        flagged = vrr.conspicuous_list(res)
        self.assertEqual([(c["group"], c["error"]) for c in flagged], [("ego", "err_u")])


if __name__ == "__main__":
    unittest.main()
