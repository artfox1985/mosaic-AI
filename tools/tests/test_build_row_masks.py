# -*- coding: utf-8 -*-
"""`tools/build_row_masks.py` (PREREG_entity_deviation_excursion_benefit.md par.10.6): Fensterregel,
gleiche Zeilenzahl je Runde in beiden Armen, Abbruch bei Runden-Versatz. Kuenstliche Records, CPU."""
from __future__ import annotations

import os
import pickle
import sys
import tempfile
import unittest
from unittest import mock

import numpy as np

_ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
for _p in (_ROOT, os.path.join(_ROOT, "engine", "py"), os.path.join(_ROOT, "tools"),
           os.path.join(_ROOT, "tools", "probes")):
    sys.path.insert(0, _p)

import build_row_masks as brm  # noqa: E402

FILE_A = "selfplay_x-policy_20260101_0000_g10.pkl"
FILE_B = "selfplay_x-excursion_20260101_0001_g20.pkl"


def _rec(game, rnd, **extra):
    return {"game_id": game, "player": 0, "state": {"round": rnd, "phase": "drafting"}, **extra}


def _wegc_game(game, before=3, after=30, rnd_of=lambda k: 1 + k // 12):
    recs = [_rec(game, rnd_of(k), deviation={"source": "wegc", "rel": -1, "player": 0}) for k in range(before)]
    recs.append(_rec(game, rnd_of(before), deviation={"source": "wegc", "rel": 0, "player": 0}))
    recs += [_rec(game, rnd_of(before + 1 + k), deviation={"source": "wegc", "rel": 1, "player": 0})
             for k in range(after)]
    return recs


def _files():
    plain = [_rec("p", 1 + k // 12) for k in range(60)]
    a = _wegc_game("w") + plain
    b = ([_rec("m", 1 + k // 12) for k in range(60)]
         + [_rec("m_x1", 2 + k // 5, excursion_branch=1) for k in range(10)])
    return {FILE_A: a, FILE_B: b}


class WindowRuleTests(unittest.TestCase):
    def test_wegc_window_ends_with_twentieth_decision(self):
        recs = _wegc_game("w", before=3, after=30)
        flags, counts = brm.window_flags(recs, [True] * len(recs))
        expected = [False] * 4 + [True] * 20 + [False] * 10
        self.assertEqual(flags["wegc"].tolist(), expected)
        self.assertFalse(flags["excursion"].any())
        self.assertEqual(counts["games_wegc"], 1)

    def test_non_decision_rows_do_not_count_towards_distance(self):
        recs = _wegc_game("w", before=0, after=30)
        decision = [True] * len(recs)
        for i in (2, 3, 4):  # drei Zeilen ohne Drafting-Entscheid hinter der Stelle
            decision[i] = False
        flags, _ = brm.window_flags(recs, decision)
        self.assertEqual(int(flags["wegc"].sum()), 23)

    def test_excursion_window_is_the_excursion_game(self):
        recs = [_rec("m", 1), _rec("m_x1", 2, excursion_branch=1,
                                  deviation={"source": "excursion", "rel": 0}),
                _rec("m_x1", 2, excursion_branch=1)]
        flags, _ = brm.window_flags(recs, [True] * 3)
        self.assertEqual(flags["excursion"].tolist(), [False, True, True])
        self.assertFalse(flags["wegc"].any())


class DrawTests(unittest.TestCase):
    def test_same_count_per_stratum_outside_window_and_reproducible(self):
        g = np.random.default_rng(11)
        rounds = np.repeat([1, 2, 3], 200)
        decision, value_row = g.random(600) < 0.6, g.random(600) < 0.7
        window = g.random(600) < 0.15
        c1 = brm.draw_control(window, rounds, decision, value_row, np.random.default_rng([7, 0]))
        c2 = brm.draw_control(window, rounds, decision, value_row, np.random.default_rng([7, 0]))
        np.testing.assert_array_equal(c1, c2)
        self.assertFalse((c1 & window).any())
        for r in (1, 2, 3):
            for p in (False, True):
                for v in (False, True):
                    cell = (rounds == r) & (decision == p) & (value_row == v)
                    self.assertEqual(int(c1[cell].sum()), int(window[cell].sum()), (r, p, v))

    def test_empty_pool_in_one_stratum_aborts_with_numbers(self):
        # Runde 1 hat genug Zeilen ausserhalb, aber keine Policy-Zeile mehr.
        window = np.array([True, False, False])
        rounds = np.array([1, 1, 1])
        decision = np.array([True, False, False])
        value_row = np.ones(3, bool)
        with self.assertRaises(SystemExit) as ctx:
            brm.draw_control(window, rounds, decision, value_row, np.random.default_rng(0))
        self.assertIn("R1|policy1|value1: gebraucht 1, Vorrat 0", str(ctx.exception))

    def test_round_mismatch_aborts(self):
        brm.check_rounds("f", np.array([1, 2]), np.array([1, 2]))
        with self.assertRaises(SystemExit):
            brm.check_rounds("f", np.array([1, 2]), np.array([2, 1]))
        with self.assertRaises(SystemExit):
            brm.check_rounds("f", np.array([1, 2]), np.array([1]))


class EndToEndTests(unittest.TestCase):
    """Ganzer Bau ohne Datei-Bloecke (Zeilenzahl aus den .pkl)."""

    def _setup(self, tmp, shift=0):
        import h5py

        rounds = []
        for name, recs in _files().items():
            with open(os.path.join(tmp, name), "wb") as f:
                pickle.dump(recs, f)
        for name in sorted(_files()):
            rounds += [r["state"]["round"] for r in _files()[name]]
        rounds = np.roll(np.asarray(rounds, np.int8), shift)
        n = rounds.size
        cache = os.path.join(tmp, "cache.h5")
        with h5py.File(cache, "w") as hf:
            hf["rounds"] = rounds
            hf["values"] = np.zeros((n, 1), np.float32)
            hf["wdl_outcome"] = np.ones((n, 1), np.float32)
            hf["policy_weights"] = np.ones(n, np.float32)
        listing = os.path.join(tmp, "files.txt")
        with open(listing, "w", encoding="utf-8") as f:
            f.write("# Test\n" + "\n".join(_files()) + "\n")
        return cache, listing, rounds

    def _build(self, tmp, cache, listing, sub):
        return brm.build(cache, listing, tmp, os.path.join(tmp, sub), seed=5, workers=1,
                         value_target_variant="nortv", allow_missing_blocks=True)

    def test_masks_counts_and_hashes(self):
        with tempfile.TemporaryDirectory() as tmp:
            cache, listing, rounds = self._setup(tmp)
            art = self._build(tmp, cache, listing, "out")
            again = self._build(tmp, cache, listing, "out2")
            self.assertEqual(art["n_rows"], rounds.size)
            for c, expected in (("wegc", 20), ("excursion", 10)):
                masks = {arm: np.load(os.path.join(tmp, "out", f"{c}_{arm}.npy")) for arm in ("with", "without")}
                for arm, m in masks.items():
                    self.assertEqual(m.dtype, np.uint8)
                    self.assertEqual(m.size, rounds.size)
                    self.assertEqual(int((m == 0).sum()), expected)
                    self.assertEqual(art["contrasts"][c][arm]["sha256"], again["contrasts"][c][arm]["sha256"])
                for r in np.unique(rounds):
                    self.assertEqual(int((masks["with"][rounds == r] == 0).sum()),
                                     int((masks["without"][rounds == r] == 0).sum()))
                self.assertFalse(((masks["with"] == 0) & (masks["without"] == 0)).any())
            for c in ("wegc", "excursion"):
                arms = art["contrasts"][c]
                self.assertEqual(arms["with"]["zeroed"]["by_stratum"], arms["without"]["zeroed"]["by_stratum"])
            classes = art["contrasts"]["excursion"]["without"]["zeroed"]["by_class"]
            self.assertEqual(classes["x-excursion"]["rows"], 10)
            self.assertEqual(classes["x-policy"]["rows"], 0)

    def test_one_wegc_class_leaves_other_windows_untouched(self):
        # Zweite Klasse mit eigenem Weg-C-Fenster: in keinem Arm auf 0, auch nicht ueber die Kontrolle.
        other = "selfplay_x-dice_20260101_0002_g30.pkl"
        files = {FILE_A: _files()[FILE_A], other: _wegc_game("d")}
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(sys.modules[__name__], "_files", lambda: files):
            cache, listing, _ = self._setup(tmp)
            art = brm.build(cache, listing, tmp, os.path.join(tmp, "out"), seed=5, workers=1,
                            value_target_variant="nortv", allow_missing_blocks=True, wegc_class="x-policy")
            self.assertEqual(list(art["contrasts"]), ["wegc"])
            self.assertEqual(art["blocked_rows"]["by_class"]["x-dice"]["rows"], 20)
            start = 0
            for name in files:  # Zeilen in der Reihenfolge der Liste
                if name == other:
                    break
                start += len(files[name])
            blocked = slice(start + 4, start + 24)
            for arm in ("with", "without"):
                mask = np.load(os.path.join(tmp, "out", f"wegc_{arm}.npy"))
                self.assertEqual(int((mask == 0).sum()), 20)
                self.assertTrue((mask[blocked] == 1).all())

    def test_shifted_cache_rounds_abort(self):
        with tempfile.TemporaryDirectory() as tmp:
            cache, listing, _ = self._setup(tmp, shift=1)
            with self.assertRaises(SystemExit) as ctx:
                self._build(tmp, cache, listing, "out")
            self.assertIn("Runde", str(ctx.exception))


if __name__ == "__main__":
    unittest.main()
