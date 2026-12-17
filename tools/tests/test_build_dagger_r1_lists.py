# -*- coding: utf-8 -*-
"""Listenlogik von tools/build_dagger_r1_lists.py (reine Funktionen, ohne Datenordner)."""
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "tools"))

import build_dagger_r1_lists as bl  # noqa: E402


def _dagger(seed, n=100):
    return [f"selfplay_g3-b20s{seed}-dagger-r1_20261217_{i:04d}_c1.pkl" for i in range(n)]


def _pool(n=5100):
    return [f"selfplay_g2-b90s1-policy_20261211_{i:04d}_g{i}.pkl" for i in range(n)]


def _val(n=100):
    return [f"selfplay_g2-b90s2-policy_20261212_{i:04d}_g{i}.pkl" for i in range(n)]


class FindDaggerTest(unittest.TestCase):
    def test_exact_100_found_and_smoke_ignored(self):
        names = _dagger(1) + _dagger(2) + ["selfplay_g3-b20s1-dagger-r1-smoke_20261216_0001_c1.pkl"] + _pool(10)
        self.assertEqual(len(bl.find_dagger_files(names, 1)), 100)
        self.assertTrue(all("s1-dagger-r1_" in n for n in bl.find_dagger_files(names, 1)))

    def test_not_100_aborts(self):
        with self.assertRaises(bl.ListError):
            bl.find_dagger_files(_dagger(1, 99), 1)
        with self.assertRaises(bl.ListError):
            bl.find_dagger_files(_dagger(1, 101), 1)


class DrawTest(unittest.TestCase):
    def test_deterministic_sorted_and_seed_dependent(self):
        a, b, c = bl.draw_train(_pool(), 1), bl.draw_train(_pool(), 1), bl.draw_train(_pool(), 2)
        self.assertEqual(a, b)
        self.assertEqual(a, sorted(a))
        self.assertEqual(len(set(a)), 400)
        self.assertNotEqual(a, c)

    def test_order_of_pool_irrelevant(self):
        p = _pool()
        self.assertEqual(bl.draw_train(p, 1), bl.draw_train(list(reversed(p)), 1))

    def test_duplicates_and_small_pool_abort(self):
        with self.assertRaises(bl.ListError):
            bl.draw_train(_pool(10) + _pool(10), 1)
        with self.assertRaises(bl.ListError):
            bl.draw_train(_pool(399), 1)


class BuildListsTest(unittest.TestCase):
    def test_counts_and_share(self):
        train, full = bl.build_lists(_dagger(1), _val(), _pool(), 1)
        self.assertEqual((len(train), len(full)), (500, 600))
        self.assertEqual(sum("dagger-r1" in n for n in train), 100)
        self.assertTrue(set(train) < set(full))
        self.assertEqual(set(full) - set(train), set(_val()))
        self.assertEqual(train, sorted(train))
        self.assertEqual(full, sorted(full))

    def test_val_overlap_aborts(self):
        pool = _pool()
        with self.assertRaises(bl.ListError):
            bl.build_lists(_dagger(1), pool[:100], pool, 1)  # Val-Dateien stehen im Pool: Ueberschneidung moeglich
            bl.build_lists(_dagger(1), pool[:100], pool, 2)

    def test_val_overlap_with_dagger_aborts(self):
        d = _dagger(1)
        with self.assertRaises(bl.ListError):
            bl.build_lists(d, d[:5] + _val(95), _pool(), 1)

    def test_missing_file_aborts(self):
        d = _dagger(1)
        present = set(d) | set(_pool()) | set(_val())
        present.discard(d[7])
        with self.assertRaises(bl.ListError):
            bl.build_lists(d, _val(), _pool(), 1, present)
        present.add(d[7])
        bl.build_lists(d, _val(), _pool(), 1, present)

    def test_wrong_dagger_count_aborts(self):
        with self.assertRaises(bl.ListError):
            bl.build_lists(_dagger(1, 99), _val(), _pool(), 1)


class FullWindowTest(unittest.TestCase):
    def _window(self):
        return sorted(_pool() + _val())

    def test_full_list_is_window_plus_dagger_and_train_list_has_no_val(self):
        d = _dagger(1)
        train, full = bl.build_full_window_lists(d, _val(), self._window(), 1)
        self.assertEqual(len(full), 5300)
        self.assertEqual(len(train), 5200)
        self.assertEqual(full, sorted(set(self._window()) | set(d)))
        self.assertFalse(set(train) & set(_val()))
        self.assertTrue(set(d) <= set(train))

    def test_val_outside_window_or_dagger_inside_window_aborts(self):
        with self.assertRaises(bl.ListError):
            bl.build_full_window_lists(_dagger(1), _val(), _pool(), 1)  # Val nicht im Fenster
        with self.assertRaises(bl.ListError):
            bl.build_full_window_lists(_dagger(1), _val(), self._window() + _dagger(1)[:1], 1)

    def test_missing_file_aborts(self):
        d = _dagger(1)
        present = set(d) | set(self._window())
        present.discard(d[3])
        with self.assertRaises(bl.ListError):
            bl.build_full_window_lists(d, _val(), self._window(), 1, present)


if __name__ == "__main__":
    unittest.main()
