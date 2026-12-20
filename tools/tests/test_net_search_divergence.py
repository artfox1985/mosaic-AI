# -*- coding: utf-8 -*-
"""Tests fuer tools/probes/net_search_divergence.py auf synthetischen Daten.

Kein Netz, kein Cache, kein Wheel: nur die reinen Bausteine (Prior, Abbildung 414 -> 415,
KL, Zugwahl-Vergleich, Kennzahlen je Zelle, Datei-Bootstrap, Knotenart). Die Aktions-ID
kommt aus einer Test-Abbildung statt aus neural_net.action_to_id (kein torch-Import).

Stil unittest (pre-commit-Hook laeuft `unittest discover`).
"""
import math
import os
import sys
import unittest

import numpy as np

_ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
sys.path.insert(0, os.path.join(_ROOT, "tools", "probes"))

import net_search_divergence as nsd  # noqa: E402

WIDTH = 415


def _id_of(action):
    return int(action["id"])


def _rec(probs_by_id, root_q=0.6, root_win_p=None, kind="main", played=None, rnd=2):
    rec = {
        "root_q": root_q,
        "policy": [{"action": {"id": i}, "prob": p} for i, p in probs_by_id],
        "valid_actions": [{"type": "stone", "id": i} for i, _ in probs_by_id],
        "search_sims": {"node_kind": kind, "budget": 100, "executed": 100},
        "state": {"round": rnd},
    }
    if root_win_p is not None:
        rec["root_win_p"] = root_win_p
    if played is not None:
        rec["played_action"] = {"id": played}
    return rec


def _legal(ids):
    m = np.zeros(WIDTH, dtype=bool)
    m[list(ids)] = True
    return m


class TestPrior(unittest.TestCase):
    def test_masked_softmax_only_over_legal(self):
        logits = np.zeros(WIDTH, dtype=np.float32)
        logits[5] = math.log(3.0)
        q = nsd.masked_softmax(logits, _legal([4, 5]))
        self.assertAlmostEqual(q[4], 0.25)
        self.assertAlmostEqual(q[5], 0.75)
        self.assertEqual(q.sum(), 1.0)
        self.assertEqual(q[6], 0.0)

    def test_prior_from_logits_cases(self):
        e = math.e
        # (Name, Netzbreite, {Logit-Index: Wert}, legale IDs, Modus, erwartete fehlende IDs,
        #  erwartetes q als {Index: Wert} oder None). 414er-Netz: Logits 0..413, 414 = stop.
        cases = [
            ("narrow_exclude", 414, {}, [405, 414], "exclude", [414], None),
            ("narrow_zero", 414, {}, [405, 414], "zero", [414], {414: 0.0, 405: 1.0}),
            ("narrow_without_stop_unaffected", 414, {3: 1.0}, [3, 7], "exclude", [],
             {3: e / (e + 1.0)}),
            ("full_width", WIDTH, {}, [405, 414], "exclude", [], {414: 0.5}),
        ]
        for name, width, hot, legal, mode, want_missing, want_q in cases:
            with self.subTest(case=name):
                logits = np.zeros(width, dtype=np.float32)
                for i, v in hot.items():
                    logits[i] = v
                q, missing = nsd.prior_from_logits(logits, _legal(legal), mode)
                self.assertEqual(missing, want_missing)
                if want_q is None:
                    self.assertIsNone(q)
                else:
                    for i, v in want_q.items():
                        self.assertAlmostEqual(q[i], v, msg=f"q[{i}]")


class TestKlAndArgmax(unittest.TestCase):
    def test_kl_cases(self):
        # (Name, p auf IDs, q auf IDs, Glaettung, erwarteter Wert, places)
        cases = [
            ("zero_for_identical", {1: 0.2, 2: 0.3, 3: 0.5}, {1: 0.2, 2: 0.3, 3: 0.5},
             1e-6, 0.0, 5),
            ("known_value", {1: 0.5, 2: 0.5}, {1: 0.25, 2: 0.75}, 0.0,
             0.5 * math.log(0.5 / 0.25) + 0.5 * math.log(0.5 / 0.75), 12),
            # Glaettung haelt q = 0 endlich: q'(2) = 1e-6 / (1 + 2e-6)
            ("smoothing_keeps_prior_zero_finite", {1: 0.5, 2: 0.5}, {1: 1.0}, 1e-6,
             0.5 * math.log(0.5) + 0.5 * math.log(0.5 / 1e-6), 4),
        ]
        for name, p_vals, q_vals, smooth, want, places in cases:
            with self.subTest(case=name):
                legal = _legal(set(p_vals) | set(q_vals))
                p = np.zeros(WIDTH)
                q = np.zeros(WIDTH)
                for i, v in p_vals.items():
                    p[i] = v
                for i, v in q_vals.items():
                    q[i] = v
                kl = nsd.kl_search_prior(p, q, legal, smooth)
                self.assertTrue(math.isfinite(kl))
                self.assertAlmostEqual(kl, want, places=places)

    def test_argmax_set_ties(self):
        legal = _legal([1, 2, 3])
        v = np.zeros(WIDTH)
        v[[1, 2, 3]] = [0.4, 0.4, 0.2]
        self.assertEqual(nsd.argmax_set(v, legal), {1, 2})


class TestDecision(unittest.TestCase):
    def test_decision_values_and_mismatch(self):
        rec = _rec([(10, 0.1), (11, 0.9)], root_q=0.70, root_win_p=0.62, played=10)
        logits = np.zeros(414, dtype=np.float32)
        logits[10] = 2.0  # Prior-Favorit 10, Such-Favorit 11
        row, why = nsd.compute_decision(rec, _legal([10, 11]), logits, 0.55, 3, 0,
                                        _id_of, "exclude", 1e-6)
        self.assertEqual(why, "ok")
        self.assertAlmostEqual(row["abs_dq"], 0.15)
        self.assertAlmostEqual(row["abs_dw"], 0.07)
        self.assertTrue(row["mismatch_argmax"])
        self.assertFalse(row["mismatch_played"])  # gespielt 10 = Prior-Favorit
        self.assertGreater(row["kl"], 0.0)
        self.assertEqual(row["round"], 3)
        self.assertEqual(row["kind"], "main")

    def test_duplicate_ids_accumulate(self):
        # zwei Mondreihenfolge-Varianten mit derselben ID
        rec = _rec([(10, 0.3), (10, 0.3), (11, 0.4)])
        v = nsd.search_policy_vector(rec["policy"], _id_of, WIDTH)
        self.assertAlmostEqual(v[10], 0.6)

    def test_skipped_decisions_report_their_reason(self):
        def no_search():
            rec = _rec([(10, 0.5), (11, 0.5)])
            del rec["root_q"]
            return rec

        cases = [
            ("single_option", _rec([(10, 1.0)]), [10], "single_option"),
            ("no_search", no_search(), [10, 11], "no_search"),
        ]
        for name, rec, legal, want_why in cases:
            with self.subTest(case=name):
                row, why = nsd.compute_decision(rec, _legal(legal), np.zeros(415), 0.5, 1, 0,
                                                _id_of, "exclude", 1e-6)
                self.assertIsNone(row)
                self.assertEqual(why, want_why)

    def test_stop_node_excluded_from_b_c_but_kept_in_a(self):
        rec = _rec([(405, 0.3), (414, 0.7)], root_q=0.4, kind="stack_sub")
        row, why = nsd.compute_decision(rec, _legal([405, 414]), np.zeros(414), 0.5, 2, 0,
                                        _id_of, "exclude", 1e-6)
        self.assertEqual(why, "ok")
        self.assertFalse(row["prior_defined"])
        self.assertIsNone(row["kl"])
        self.assertIsNone(row["mismatch_argmax"])
        self.assertAlmostEqual(row["abs_dq"], 0.1)

    def test_node_kind_fallback(self):
        self.assertEqual(nsd.node_kind_from_valid_actions(
            [{"type": "dome_stack_peek"}, {"type": "dome_stack_stop"}]), "stack_sub")
        self.assertEqual(nsd.node_kind_from_valid_actions(
            [{"type": "choose_dome_rotation"}] * 2), "rotation")
        self.assertEqual(nsd.node_kind_from_valid_actions(
            [{"type": "choose_dome_slot"}, {"type": "stone"}]), "main")
        rec = _rec([(10, 0.5), (11, 0.5)])
        del rec["search_sims"]
        row, _ = nsd.compute_decision(rec, _legal([10, 11]), np.zeros(415), 0.5, 1, 0,
                                      _id_of, "exclude", 1e-6)
        self.assertEqual(row["kind_src"], "derived")


class TestAggregation(unittest.TestCase):
    def _rows(self):
        # zwei Dateien; Datei 0: |dq| 0.01, 0.15, 0.30; Datei 1: 0.02
        rows = []
        for fi, dq, rnd, kind in ((0, 0.01, 1, "main"), (0, 0.15, 1, "main"),
                                  (0, 0.30, 2, "rotation"), (1, 0.02, 1, "main")):
            rec = _rec([(1, 0.6), (2, 0.4)], root_q=0.5 + dq, kind=kind, rnd=rnd)
            logits = np.zeros(415, dtype=np.float32)
            logits[2] = 1.0
            row, _ = nsd.compute_decision(rec, _legal([1, 2]), logits, 0.5, rnd, fi,
                                          _id_of, "exclude", 1e-6)
            rows.append(row)
        return rows

    def test_cell_fractions_and_quantiles(self):
        rows = self._rows()
        draws = np.random.default_rng(nsd.BOOTSTRAP_SEED_DEFAULT).integers(0, 2, size=(200, 2))
        st = nsd.cell_stats(rows, 2, draws, n_games=2)
        self.assertEqual(st["n"], 4)
        v = st["value"]["root_q"]
        self.assertEqual(v["gt_0.05"]["k"], 2)
        self.assertAlmostEqual(v["gt_0.05"]["frac"], 0.5)
        self.assertAlmostEqual(v["gt_0.20"]["frac"], 0.25)
        self.assertAlmostEqual(v["gt_0.10"]["per_game_side"], 2 / 4)
        self.assertAlmostEqual(v["quantiles_abs"]["P50"], float(np.quantile([0.01, 0.15, 0.30, 0.02], 0.5)))
        self.assertEqual(st["value"]["root_win_p"]["n"], 0)
        # Prior-Favorit 2, Such-Favorit 1 -> ueberall Abweichung
        self.assertAlmostEqual(st["move_mismatch_policy_argmax"]["frac"], 1.0)
        self.assertEqual(st["move_mismatch_played"]["n"], 0)
        lo, hi = v["gt_0.05"]["ci95"]
        self.assertLessEqual(lo, 0.5 + 1e-12)
        self.assertGreaterEqual(hi, 0.5 - 1e-12)

    def test_aggregate_class_cells(self):
        rows = self._rows()
        draws = np.random.default_rng(1).integers(0, 2, size=(50, 2))
        agg = nsd.aggregate_class(rows, 2, draws, n_games=2)
        self.assertEqual(agg["all"]["all"]["n"], 4)
        self.assertEqual(agg["R1"]["all"]["n"], 3)
        self.assertEqual(agg["R1"]["main"]["n"], 3)
        self.assertEqual(agg["R2"]["rotation"]["n"], 1)
        self.assertEqual(agg["R5"]["all"]["n"], 0)

    def test_bootstrap_block_is_file(self):
        # Datei 0: 10 von 10, Datei 1: 0 von 10 -> Ziehungen nur aus Datei 0 ergeben 1.0
        k = np.array([10, 0])
        n = np.array([10, 10])
        draws = np.array([[0, 0], [1, 1], [0, 1]])
        out = nsd.bootstrap_fraction(k, n, draws)
        self.assertEqual(out["n_draws_valid"], 3)
        self.assertAlmostEqual(out["ci95"][0], 0.025, places=6)
        self.assertAlmostEqual(out["ci95"][1], 0.975, places=6)


class TestUBrier(unittest.TestCase):
    """--u-brier (PREREG_entity_search_generations.md par.6c Nr. 4): U-Brier je Zelle."""

    def _row(self, f, p_net, wp, rq, u):
        logits = np.zeros(WIDTH, dtype=np.float32)
        rec = _rec([(1, 0.5), (2, 0.5)], root_q=rq, root_win_p=wp)
        row, why = nsd.compute_decision(rec, _legal([1, 2]), logits, p_net, 2, f, _id_of,
                                        "exclude", 1e-6, u_real=u)
        self.assertEqual(why, "ok")
        return row

    def test_u_brier_values_and_sign(self):
        rows = [self._row(0, 0.60, 0.70, 0.75, 0.30), self._row(1, 0.40, 0.35, 0.30, -0.20)]
        out = nsd.u_brier_stats(rows, 2, np.array([[0, 1], [1, 0], [0, 0], [1, 1]]))
        want_net = ((0.10 - 0.30) ** 2 + (-0.10 + 0.20) ** 2) / 2
        want_wp = ((0.20 - 0.30) ** 2 + (-0.15 + 0.20) ** 2) / 2
        want_rq = ((0.25 - 0.30) ** 2 + (-0.20 + 0.20) ** 2) / 2
        self.assertEqual(out["n"], 2)
        self.assertAlmostEqual(out["u_brier_net"], want_net, places=12)
        self.assertAlmostEqual(out["u_brier_root_win_p"], want_wp, places=12)
        self.assertAlmostEqual(out["u_brier_root_q"], want_rq, places=12)
        self.assertAlmostEqual(out["diff_net_minus_root_win_p"]["mean"], want_net - want_wp, places=12)
        self.assertGreater(out["diff_net_minus_root_q"]["mean"], 0)  # Suche besser
        self.assertAlmostEqual(out["u_brier_const"], 0.25 ** 2, places=12)

    def test_u_real_is_optional_and_carried_into_cell_stats(self):
        logits = np.zeros(WIDTH, dtype=np.float32)
        plain, _ = nsd.compute_decision(_rec([(1, 0.5), (2, 0.5)]), _legal([1, 2]), logits, 0.5,
                                        2, 0, _id_of, "exclude", 1e-6)
        self.assertIsNone(plain["u_real"])
        self.assertNotIn("u_brier", nsd.cell_stats([plain], 1, np.zeros((5, 1), dtype=int), 1))
        rows = [self._row(0, 0.60, 0.70, 0.75, 0.30)]
        cs = nsd.cell_stats(rows, 1, np.zeros((5, 1), dtype=int), 1)
        self.assertEqual(cs["u_brier"]["n"], 1)


if __name__ == "__main__":
    unittest.main()
