"""Tests fuer tools/probes/value_decision_skew.py (K9, PREREG_entity_value_metric_validation.md par.6b)."""
import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "probes"))
import value_decision_skew as vds  # noqa: E402

K = len(vds.FEATURES)


def _synthetic_files(rng, n_files=12, rows=400, beta=None):
    beta = np.zeros(K) if beta is None else np.asarray(beta, float)
    files = []
    for _ in range(n_files):
        x = rng.normal(size=(rows, K)) * (1 + np.arange(K))
        rounds = rng.integers(1, 6, size=rows)
        r = 0.05 + x @ beta + rng.normal(scale=0.01, size=rows)
        files.append((x, r, rounds))
    return files


class SumsMatchDirectRegression(unittest.TestCase):
    def test_recovers_known_beta_and_s(self):
        rng = np.random.default_rng(1)
        beta = [0.02, 0, 0, -0.01, 0, 0, 0.001]
        files = _synthetic_files(rng, beta=beta)
        stacked = vds.stack_files([vds.file_sums(*f) for f in files])
        res = vds.checkpoint_skew(stacked, np.ones(len(files)))
        for rd in vds.ROUNDS:
            np.testing.assert_allclose(res[rd]["beta"], beta, atol=2e-3)
            self.assertAlmostEqual(res[rd]["S"], float(np.sum((res[rd]["beta"] * res[rd]["sd"]) ** 2)))

    def test_weighted_sums_equal_regression_on_resampled_rows(self):
        rng = np.random.default_rng(2)
        files = _synthetic_files(rng, n_files=8, rows=200, beta=[0.01] * K)
        stacked = vds.stack_files([vds.file_sums(*f) for f in files])
        w = np.array([0, 2, 1, 0, 3, 1, 0, 1], float)
        res = vds.checkpoint_skew(stacked, w)
        for rd in vds.ROUNDS:
            xs, rs = [], []
            for wi, (x, r, rounds) in zip(w, files):
                m = rounds == rd
                for _ in range(int(wi)):
                    xs.append(x[m]); rs.append(r[m])
            x = np.vstack(xs); r = np.concatenate(rs)
            coef = np.linalg.lstsq(np.hstack([np.ones((len(x), 1)), x]), r, rcond=None)[0]
            np.testing.assert_allclose(res[rd]["beta"], coef[1:], rtol=1e-8, atol=1e-10)
            np.testing.assert_allclose(res[rd]["sd"], x.std(axis=0), rtol=1e-8)

    def test_summary_is_mean_of_rounds_2_to_5(self):
        rng = np.random.default_rng(3)
        files = _synthetic_files(rng, beta=[0.01] + [0] * (K - 1))
        res = vds.checkpoint_skew(vds.stack_files([vds.file_sums(*f) for f in files]), np.ones(len(files)))
        self.assertAlmostEqual(res["gesamt_S"], np.mean([res[r]["S"] for r in (2, 3, 4, 5)]))
        self.assertAlmostEqual(res["gesamt_beta_floor"], np.mean([res[r]["beta"][0] for r in (2, 3, 4, 5)]))


class RecordReading(unittest.TestCase):
    @staticmethod
    def _player(floor, lines, cols, score):
        return {"floor": ["rot"] * floor,
                "pattern_lines": [{"tiles": ["x"] * n} for n in lines],
                "score_geo": {"col_fill": cols}, "score": score}

    def test_features_are_own_minus_opponent_from_record_player(self):
        p0 = self._player(2, [1, 2, 0, 4, 0, 1], [6, 4, 3, 2, 0, 0], 30)
        p1 = self._player(0, [0, 0, 3, 0, 5, 0], [3, 3, 0, 0, 0, 0], 25)
        rec = {"player": 1, "winner": 1, "state": {"round": 3, "players": [p0, p1]}}
        f, rd = vds.record_features(rec)
        self.assertEqual(rd, 3)
        # Sicht Spieler 1: eigene Seite p1 minus p0
        self.assertEqual(f, [0 - 2, 3 - 3, 5 - 5, 0 - 1, 0 - 2, 2 - 3, 25 - 30])
        self.assertEqual(vds.record_outcome(rec), 1.0)
        self.assertEqual(vds.record_outcome({**rec, "winner": 0}), 0.0)
        self.assertEqual(vds.record_outcome({**rec, "winner": None}), 0.5)

    def test_alignment_check_counts_mismatches(self):
        ok = vds.check_alignment("f", [1, 2, 3], [1, 0, 0.5], np.array([1, 2, 3]), np.array([1.0, 0, 0.5]))
        self.assertEqual((ok["round_mismatch"], ok["outcome_mismatch"]), (0, 0))
        bad = vds.check_alignment("f", [1, 2, 2], [1, 1, 0.5], np.array([1, 2, 3]), np.array([1.0, 0, 0.5]))
        self.assertEqual((bad["round_mismatch"], bad["outcome_mismatch"]), (1, 1))
        short = vds.check_alignment("f", [1, 2], [1, 0], np.array([1, 2, 3]), np.array([1.0, 0, 0.5]))
        self.assertIsNone(short["round_mismatch"])


class Verdict(unittest.TestCase):
    @staticmethod
    def _boot(ds, dbf, n=200, spread=0.001, seed=0):
        rng = np.random.default_rng(seed)
        return {"dS": list(ds + rng.normal(scale=spread, size=n)), "dbf": list(dbf + rng.normal(scale=spread, size=n))}

    def _case(self, w4s1=(0.02, 0.01), w4s2=(0.0, 0.0), others=0.01):
        point = {"W4_s1": {"dS": w4s1[0], "dbf": w4s1[1]}, "W4_s2": {"dS": w4s2[0], "dbf": w4s2[1]}}
        for k in ("W1_s1", "W1_s2", "W3_s1", "W3_s2"):
            point[k] = {"dS": others, "dbf": 0.0}
        boot = {k: self._boot(v["dS"], v["dbf"], seed=i) for i, (k, v) in enumerate(point.items())}
        return vds.verdict(point, boot)

    def test_passes_when_all_rules_hold(self):
        self.assertTrue(self._case()["bestanden"])

    def test_fails_when_w4_seeds_not_separated(self):
        v = self._case(w4s1=(0.0, 0.01), w4s2=(0.0, 0.0))
        self.assertFalse(v["regel1_W4"]["erfuellt"])
        self.assertFalse(v["bestanden"])

    def test_fails_when_floor_beta_not_positive(self):
        self.assertFalse(self._case(w4s1=(0.02, -0.01))["bestanden"])

    def test_fails_on_wrong_direction(self):
        v = self._case(others=-0.01)
        self.assertFalse(v["regel2_richtung"]["erfuellt"])
        self.assertFalse(v["bestanden"])


if __name__ == "__main__":
    unittest.main()
