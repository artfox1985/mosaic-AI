# -*- coding: utf-8 -*-
"""Naht an der Rundengrenze (tools/round_seam_metric.py, PREREG_entity_value_target.md par.4k,
Ergaenzungen zu A1 (1), berichtigte Form).

Festgenagelt wird:
  1. Paarung: letzte Grundmengen-Zeile der Runde r und erste der Runde r+1 je (Partie, Spieler),
     Spieler = Vorzeichen von M*, Partiegrenze auch am Dateiwechsel, Maske respektiert.
  2. Synthetisch ohne Naht (A1 = Hauptausgang plus kleines Rauschen): Verdikt "keine Naht".
  3. Synthetisch mit eingebauter Naht (A1 in R1 dreimal so scharf, also links flacher kalibriert):
     Verdikt "Naht" an der Grenze R1->R2 und nur dort.
  4. Netz ohne Bloecke: nur Hauptausgang, Verdikt "nicht anwendbar".
  5. OLS aus Momenten gleich numpy.polyfit; Poolen addiert Momente.
"""
from __future__ import annotations

import sys
import unittest
from pathlib import Path

import numpy as np

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "tools"))
sys.path.insert(0, str(REPO / "engine" / "py"))

import round_seam_metric as rsm  # noqa: E402


def _synthetic(n_files=40, games_per_file=8, rows_per_round=6, seed=0):
    """Partien mit 5 Runden, Zuege abwechselnd; M* je Partie, Vorzeichen je Sicht."""
    rng = np.random.default_rng(seed)
    rounds, m_eff, fidx = [], [], []
    for f in range(n_files):
        for _g in range(games_per_file):
            mag = int(rng.integers(1, 40))
            first_is_winner = int(rng.integers(0, 2))
            for r in range(1, 6):
                for i in range(rows_per_round):
                    sign = 1 if (i % 2 == 0) == bool(first_is_winner) else -1
                    rounds.append(r)
                    m_eff.append(sign * mag)
                    fidx.append(f)
    rounds = np.array(rounds, dtype=np.int64)
    m_eff = np.array(m_eff, dtype=np.float32)
    n = rounds.size
    u_real = rsm.utility(m_eff)
    main = 0.5 * (u_real + rng.normal(0.0, 0.15, n))
    d = {"round": rounds, "margin_eff_final": m_eff, "mask_vw": np.ones(n, dtype=np.float32),
         "file_index": np.array(fidx, dtype=np.int32),
         "file_names": np.array([f"selfplay_x_{f:03d}.pkl" for f in range(n_files)]),
         "value_eu_main": (main + 0.5).astype(np.float64)}
    return d, rng


class Pairing(unittest.TestCase):
    def test_last_and_first_state_per_player(self):
        # eine Datei, zwei Partien; Partie 1: R1 Zeilen 0-3, R2 Zeilen 4-7 (Sicht +,-,+,-)
        rounds = np.array([1, 1, 1, 1, 2, 2, 2, 2, 1, 1, 2, 2])
        m_eff = np.array([5, -5, 5, -5, 5, -5, 5, -5, 7, -7, 7, -7], dtype=np.float32)
        mask = np.ones(12)
        mask[2] = 0.0  # letzte (+)-Zeile in R1 der ersten Partie ausgeblendet -> Zeile 0
        pairs = rsm.boundary_pairs(rounds, m_eff, mask, np.zeros(12, dtype=np.int32))
        left, right = pairs[1]
        got = sorted(zip(left.tolist(), right.tolist()))
        self.assertEqual(got, [(0, 4), (3, 5), (8, 10), (9, 11)])
        for r in (2, 3, 4):
            self.assertEqual(pairs[r][0].size, 0)

    def test_file_change_starts_new_game(self):
        # gleiche |M*| und keine fallende Runde ueber die Dateigrenze: nur der Dateiwechsel trennt
        rounds = np.array([1, 1, 2, 2, 2, 2, 3, 3])
        m_eff = np.array([5, -5, 5, -5, 5, -5, 5, -5], dtype=np.float32)
        fidx = np.array([0, 0, 0, 0, 1, 1, 1, 1], dtype=np.int32)
        g = rsm.game_ids(rounds, m_eff, fidx)
        self.assertEqual(g.tolist(), [0, 0, 0, 0, 1, 1, 1, 1])
        pairs = rsm.boundary_pairs(rounds, m_eff, np.ones(8), fidx)
        self.assertEqual(sorted(zip(*[a.tolist() for a in pairs[1]])), [(0, 2), (1, 3)])
        self.assertEqual(sorted(zip(*[a.tolist() for a in pairs[2]])), [(4, 6), (5, 7)])


class Moments(unittest.TestCase):
    def test_ols_from_moments_matches_polyfit(self):
        rng = np.random.default_rng(3)
        x = rng.normal(size=200)
        y = 0.7 * x + 0.1 + rng.normal(scale=0.2, size=200)
        fp = rng.integers(0, 10, size=200)
        m = rsm.moment_sums(x, y, fp, 10)
        slope, icpt = rsm.ols_from_moments(m.sum(axis=1))
        ref = np.polyfit(x, y, 1)
        self.assertAlmostEqual(float(slope), ref[0], places=10)
        self.assertAlmostEqual(float(icpt), ref[1], places=10)


class Seam(unittest.TestCase):
    def test_no_seam(self):
        # Zwei Nullfaelle, beide Verdikt "keine Naht":
        #  offset: A1 = Hauptausgang plus fester Versatz in allen Runden, gleiche Steigungen auf
        #    beiden Seiten jeder Grenze, deterministisch keine Naht (Differenz exakt 0).
        #  independent_noise: A1 eine zweite, unabhaengig verrauschte, gleich kalibrierte
        #    Vorhersage (statistischer Nullfall, fester Seed). Hinweis: unter dieser
        #    Nullhypothese meldet eine EINZELNE Grenze in rund 4 Prozent der Seeds eine Naht
        #    (60 Seeds x 4 Grenzen, am 2026-12-02 gezaehlt); die Regel "an mindestens einer
        #    Grenze" hat ohne Mehrfachkorrektur entsprechend mehr.
        for case in ("offset", "independent_noise"):
            with self.subTest(case=case):
                if case == "offset":
                    d, _ = _synthetic(seed=1)
                    d["value_eu"] = d["value_eu_main"] + 0.01
                else:
                    d, rng = _synthetic(seed=4)
                    u = rsm.utility(d["margin_eff_final"])
                    d["value_eu"] = 0.5 * (u + rng.normal(0.0, 0.15, u.size)) + 0.5
                res, _, _, names = rsm.analyse_dump(d, draws=400)
                self.assertEqual(res["verdict_naht"], "keine Naht", case)
                if case == "offset":
                    self.assertEqual(names, ["a1", "main"])
                    self.assertEqual(res["readings_mode"], "a1_and_main")
                    b = res["boundaries"]["R1->R2"]
                    self.assertAlmostEqual(b["a_slope_diff_a1_minus_main"]["diff"], 0.0, places=9)
                    self.assertEqual(b["n_pairs"], 40 * 8 * 2)
                    self.assertEqual(b["order_violations"], 0)
                    self.assertEqual(b["same_file_violations"], 0)
                    self.assertEqual(res["n_games_reconstructed"], 40 * 8)

    def test_built_in_seam_is_detected(self):
        d, _ = _synthetic(seed=2)
        eu_main = d["value_eu_main"] - 0.5
        a1 = eu_main.copy()
        a1[d["round"] == 1] *= 3.0  # Block R1 dreimal so scharf: Steigung links ein Drittel
        d["value_eu"] = a1 + 0.5
        res, _, _, _ = rsm.analyse_dump(d, draws=400)
        self.assertEqual(res["verdict_naht"], "Naht")
        self.assertEqual(res["naht_boundaries"], ["R1->R2"])
        b = res["boundaries"]["R1->R2"]
        sl_a1 = b["readings"]["a1"]["a_left"]["slope"]
        sl_main = b["readings"]["main"]["a_left"]["slope"]
        self.assertAlmostEqual(sl_a1, sl_main / 3.0, places=6)
        # (c): links zu scharf gegenueber rechts -> Koeffizient bei A1 negativer als beim Haupt
        self.assertTrue(b["c_coef_a1_minus_main"]["sig_neg"])
        # (b) getrennt nach Endergebnis: Sieger springt bei A1 nach unten, Verlierer nach oben
        self.assertTrue(b["b_jump_a1_minus_main"]["winner"]["sig_neg"])
        self.assertTrue(b["b_jump_a1_minus_main"]["loser"]["sig_pos"])

    def test_main_only_readings(self):
        # Ohne Bloecke bzw. wenn value_eu gleich dem Hauptausgang ist: nur "main" auslesen.
        for case, mode in (("without_blocks", "main_only_no_blocks"),
                           ("feed_dump_equal_main", "main_only_equal_to_value_eu")):
            with self.subTest(case=case):
                d, _ = _synthetic(seed=4 if case == "without_blocks" else 5)
                if case == "without_blocks":
                    d["value_eu"] = d.pop("value_eu_main")
                else:
                    d["value_eu"] = d["value_eu_main"].copy()
                readings, got_mode = rsm.readings_of(d)
                self.assertEqual(list(readings), ["main"], case)
                self.assertEqual(got_mode, mode, case)
                res, _, _, names = rsm.analyse_dump(d, draws=100)
                self.assertEqual(names, ["main"], case)
                self.assertTrue(res["verdict_naht"].startswith("nicht anwendbar"), case)
                self.assertNotIn("a_slope_diff_a1_minus_main", res["boundaries"]["R1->R2"], case)

    def test_pooling_adds_moments(self):
        d, rng = _synthetic(seed=6)
        d["value_eu"] = d["value_eu_main"] + rng.normal(0.0, 0.01, d["round"].size)
        res, bm, names_sorted, rnames = rsm.analyse_dump(d, draws=100)
        pooled = rsm._add_moments(bm, bm)
        idx = rsm.bootstrap_index(len(names_sorted), 100)
        res2 = rsm.seam_from_moments(pooled, rnames, idx)
        for k in res["boundaries"]:
            a = res["boundaries"][k]["readings"]["a1"]["a_left"]["slope"]
            b = res2["boundaries"][k]["readings"]["a1"]["a_left"]["slope"]
            self.assertAlmostEqual(a, b, places=10)
            self.assertEqual(res2["boundaries"][k]["n_pairs"], 2 * res["boundaries"][k]["n_pairs"])


if __name__ == "__main__":
    unittest.main()
