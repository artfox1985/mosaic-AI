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
          plates=(0, 2, 4)):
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
        # Platten 1, 3, 5 aktiv, Reihen/Diagonalen/Rand leer: nichts begonnen
        self.assertEqual(feats["open_criteria_ego"].tolist(), [0] * 5)
        self.assertEqual(feats["open_criteria_opp"].tolist(), [0] * 5)
        # Platte 2 (Spalten) aktiv: 4 Spalten mit 3 von 6 offen, die zwei vollen abgeschlossen
        feats, rep = vrr.decode_group_features(_flat(1, full_cols_ego=2, plates=(1, 2, 4)))
        self.assertEqual(rep["problems"], [])
        self.assertEqual(feats["open_criteria_ego"].tolist(), [4])

    def test_shifted_layout_is_flagged(self):
        f = _flat(4)
        f[:, vrr.flat_index_table()["floor_ego"]] = 0.33  # kein Vielfaches von 1/4
        _, rep = vrr.decode_group_features(f)
        self.assertTrue(any(p.startswith("floor_ego") for p in rep["problems"]))
        g = _flat(4, plates=(0, 1))  # nur 2 aktive Platten
        _, rep = vrr.decode_group_features(g)
        self.assertTrue(any(p.startswith("active_plates") for p in rep["problems"]))

    def test_open_units_per_plate(self):
        d = {"row_fill": np.array([[6, 3, 0, 1, 5, 0]]), "col_fill": np.array([[6, 6, 2, 0, 0, 0]]),
             "diag_fill": np.array([[6, 1]]), "row_colors": np.array([[5, 3, 0, 1, 4, 0]]),
             "border_fill": np.array([20]), "corner_fill": np.array([[4, 0, 2, 3]]),
             "wild_filled": np.array([2]), "wild_total": np.array([3]), "special_empty": np.array([2])}
        expect = [3, 1, 1, 1, 0, 2, 2, 3]  # je Platte 1..8
        for p, e in enumerate(expect):
            active = np.zeros((1, 8), dtype=np.int64)
            active[0, p] = 1
            self.assertEqual(vrr.open_units(active, d).tolist(), [e], f"Platte {p + 1}")
        # volle Reihe mit 3 Farben ist fuer Platte 8 gescheitert, nicht offen
        d2 = dict(d, row_fill=np.array([[6, 6, 6, 6, 6, 6]]), row_colors=np.array([[3, 3, 3, 3, 3, 3]]))
        active = np.zeros((1, 8), dtype=np.int64)
        active[0, 7] = 1
        self.assertEqual(vrr.open_units(active, d2).tolist(), [0])
        # Wildfelder: keines belegt = nicht begonnen, alle belegt = abgeschlossen
        active = np.zeros((1, 8), dtype=np.int64)
        active[0, 3] = 1
        for wf, wt, e in ((0, 3, 0), (3, 3, 0), (0, 0, 0)):
            self.assertEqual(vrr.open_units(active, dict(d, wild_filled=np.array([wf]),
                                                         wild_total=np.array([wt]))).tolist(), [e])

    def test_cross_round_open(self):
        feats = {"round": np.array([1, 5, 5]), "open_criteria_ego": np.array([0, 10, 3]),
                 "open_criteria_opp": np.array([2, 0, 10])}
        x = vrr.cross_round_open_features(feats)
        self.assertEqual(x["round_x_open_ego"].tolist(), [100, 510, 503])
        self.assertEqual([vrr.group_label("round_x_open_opp", v) for v in x["round_x_open_opp"]],
                         ["R1/2", "R5/0", "R5/10"])

    def test_cross_round_other(self):
        feats = {"round": np.array([3, 3]), "floor_ego": np.array([0, 4]), "floor_opp": np.array([1, 2]),
                 "full_columns_ego": np.array([0, 5]), "full_columns_opp": np.array([1, 0]),
                 "start_marker": np.array([0, 2]), "phase": np.array([-1, 0])}
        x = vrr.cross_round_other_features(feats)
        self.assertEqual([vrr.group_label("round_x_floor_ego", v) for v in x["round_x_floor_ego"]], ["R3/0", "R3/4"])
        self.assertEqual([vrr.group_label("round_x_start_marker", v) for v in x["round_x_start_marker"]],
                         ["R3/none", "R3/opp"])
        self.assertEqual([vrr.group_label("round_x_phase", v) for v in x["round_x_phase"]],
                         ["R3/none", "R3/" + vrr.PHASE_ORDER[0]])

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


class PairedDifferenceTest(unittest.TestCase):
    """Gepaarter Vergleich zweier Netze auf denselben Zeilen (Abnahme-Regel Zelle R5 x Ego 10+)."""

    def _group(self, n, sums):
        return {"n": list(n), "sum_err_u": list(sums), "sum_err_p": list(sums)}

    def test_shared_file_noise_cancels(self):
        # Beide Netze tragen dasselbe starke Datei-Rauschen, b liegt ueberall 0,01 je Zeile hoeher. Die
        # getrennten KIs ueberlappen, die gepaarte Differenz ist eng um -0,01 und ganz unter 0.
        rng = np.random.default_rng(3)
        n = rng.integers(50, 200, size=75)
        file_bias = rng.normal(0, 0.05, size=75)
        sum_a = n * file_bias
        sum_b = n * (file_bias + 0.01)
        idx = vrr.bootstrap_draw_indices(75)
        r = vrr.assess_paired_difference(n, sum_a, sum_b, idx)
        self.assertAlmostEqual(r["diff"], -0.01, places=12)
        self.assertTrue(r["ci95_below_0"])
        self.assertLess(r["ci95"][1] - r["ci95"][0], 1e-9)
        a = vrr.assess_error(n, sum_a, idx)
        b = vrr.assess_error(n, sum_b, idx)
        self.assertGreater(a["ci95"][1], b["ci95"][0])  # unpaarig waere das nicht unterscheidbar

    def test_groups_and_guard(self):
        idx = vrr.bootstrap_draw_indices(3)
        ga = {"round_x_open_ego": {510: self._group([2, 3, 5], [0.2, 0.3, 0.5])}}
        gb = {"round_x_open_ego": {510: self._group([2, 3, 5], [0.4, 0.6, 1.0])}}
        res = vrr.assess_paired_groups(ga, gb, idx)
        cell = res["round_x_open_ego"]["R5/10"]["err_u"]
        self.assertEqual(cell["n"], 10)
        self.assertAlmostEqual(cell["diff"], 0.1 - 0.2)
        gb_bad = {"round_x_open_ego": {510: self._group([2, 4, 4], [0.4, 0.6, 1.0])}}
        with self.assertRaises(SystemExit):
            vrr.assess_paired_groups(ga, gb_bad, idx)

    def test_rule_nets_registered(self):
        for net in ("g2-b01s1", "g2-b01s1_p", "g2-b01s2"):
            self.assertIn(net, vrr.NETS)
        self.assertFalse(vrr.NETS["g2-b01s1_p"]["a1"])
        self.assertEqual(vrr.RULE_CELL, ("round_x_open_ego", "R5/10"))


if __name__ == "__main__":
    unittest.main()
