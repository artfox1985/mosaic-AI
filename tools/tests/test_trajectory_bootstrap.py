# -*- coding: utf-8 -*-
"""Trajektorien-Bootstrap (PREREG_v35_window.md par.12a, Arm v35-b03).

Prueft die reine Suchfunktion `trajectory_bootstrap_lookup`, ihre Zaehl-Hilfen, den Knopf-Leser
`file_cache_key._bootstrap_trajectory_horizon_key` und die Standardwege (kein Variantenmarker,
MOSAIC_TD_LAMBDA nur abseits des Defaults im Schluessel) auf synthetischen Records im
Speicher. Die Varianten b11 bis b15 (par.19) und der Margen-Bootstrap (par.14) sind ohne Hebel
registriert (PREREG_v35_window.md) und ihre Mathe-Tests entfernt (Stufe 2 des Test-Reviews,
2026-12-20). Kein torch, keine Dateien, kein Korpus: beide Module laden ohne
Netz-Umgebung (`trajectory_bootstrap` nur Standardbibliothek, `file_cache_key`
importiert erst beim Aufruf von `per_file_cache_key`).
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
    TD_LAMBDA_DEFAULT,
    _bootstrap_trajectory_horizon_key,
    _bootstrap_trajectory_lambda_key,
    _bootstrap_trajectory_suffix_key,
    _bootstrap_variant_config,
    td_lambda_from_env,
    td_lambda_marker,
)
from trajectory_bootstrap import (  # noqa: E402
    add_trajectory_counts,
    format_trajectory_counts,
    is_support_record,
    trajectory_bootstrap_lookup,
    trajectory_bootstrap_values,
)


def rec(player, rd, root_q=None, dice_phase=None, game_id="g1", root_child_q=None):
    """Synthetischer Record mit genau den Feldern, die die Suche liest."""
    r = {"game_id": game_id, "player": player, "state": {"round": rd}}
    if root_q is not None:
        r["root_q"] = root_q
    if dice_phase is not None:
        r["dice_phase"] = dice_phase
    if root_child_q is not None:
        r["root_child_q"] = root_child_q
    return r


def full_game(game_id="g1"):
    """Zwei Spieler, Runden 1-5, je Runde und Spieler zwei Records im Wechsel.

    root_q kodiert Spieler, Runde und Position: 0.p r i als Zahl, z. B. Spieler
    1, Runde 3, zweiter Record -> 0.132. So ist jeder Treffer eindeutig lesbar.
    """
    out = []
    for rd in range(1, 6):
        for i in range(2):
            for p in (0, 1):
                out.append(rec(p, rd, root_q=q(p, rd, i), game_id=game_id))
    return out


def q(p, rd, i):
    """root_q, das `full_game` dem i-ten Record (0/1) von Spieler p in Runde rd gibt."""
    return round(p * 0.1 + rd * 0.01 + i * 0.001 + 0.001, 4)


def index_of(game, p, rd, i):
    hits = [n for n, r in enumerate(game) if r["player"] == p and r["state"]["round"] == rd]
    return hits[i]


class LookupTest(unittest.TestCase):
    def test_lookup(self):
        with self.subTest(case="first_record_of_same_side_k_rounds_later"):
            g = full_game()
            self.assertEqual(trajectory_bootstrap_lookup(g, index_of(g, 0, 1, 0), 2), q(0, 3, 0))
            self.assertEqual(trajectory_bootstrap_lookup(g, index_of(g, 1, 1, 1), 2), q(1, 3, 0))
            self.assertEqual(trajectory_bootstrap_lookup(g, index_of(g, 0, 2, 0), 1), q(0, 3, 0))
            self.assertEqual(trajectory_bootstrap_lookup(g, index_of(g, 1, 1, 0), 3), q(1, 4, 0))
        with self.subTest(case="value_is_record_space_without_remap"):
            g = [rec(0, 1, root_q=0.9), rec(0, 3, root_q=0.25)]
            self.assertEqual(trajectory_bootstrap_lookup(g, 0, 2), 0.25)
        with self.subTest(case="horizon_is_an_upper_bound_not_an_exact_distance"):
            # Runde 3 der Seite 0 ganz ohne root_q -> der erste zulaessige spaetere
            # Record liegt in Runde 4 (>= rd + k, nicht == rd + k).
            g = full_game()
            for i in range(2):
                del g[index_of(g, 0, 3, i)]["root_q"]
            self.assertEqual(trajectory_bootstrap_lookup(g, index_of(g, 0, 1, 0), 2), q(0, 4, 0))
        with self.subTest(case="opponent_records_are_never_taken"):
            g = [rec(0, 1, root_q=0.5), rec(1, 3, root_q=0.9), rec(1, 4, root_q=0.8)]
            self.assertIsNone(trajectory_bootstrap_lookup(g, 0, 2))


class FileLevelTest(unittest.TestCase):

    def test_counts_add_and_format(self):
        total = {}
        add_trajectory_counts(total, {1: [3, 0, 0], 4: [0, 2, 0]})
        add_trajectory_counts(total, None)
        add_trajectory_counts(total, {"1": [1, 0, 0], 5: [0, 0, 4]})
        self.assertEqual(total, {1: [4, 0, 0], 4: [0, 2, 0], 5: [0, 0, 4]})
        lines = format_trajectory_counts(total, 2)
        self.assertEqual(len(lines), 4)
        self.assertIn("Runde 1: 4 / 0 / 0", lines[1])


SOURCE = "MOSAIC_BOOTSTRAP_SOURCE"
HORIZON = "MOSAIC_BOOTSTRAP_HORIZON_ROUNDS"
SCALE = "MOSAIC_BOOTSTRAP_MARGIN_SCALE"


class KnobReaderTest(unittest.TestCase):
    def _read(self, **env):
        clean = {k: v for k, v in os.environ.items() if k not in ALL_BOOTSTRAP_KNOBS}
        clean.update(env)
        with mock.patch.dict(os.environ, clean, clear=True):
            return _bootstrap_trajectory_horizon_key()

    def test_reader(self):
        with self.subTest(case="unset_and_empty_mean_stock"):
            self.assertIsNone(self._read())
            self.assertIsNone(self._read(**{SOURCE: "", HORIZON: ""}))
        with self.subTest(case="valid_settings"):
            for k in (1, 2, 3):
                self.assertEqual(self._read(**{SOURCE: "trajectory", HORIZON: str(k)}), k)
            self.assertEqual(self._read(**{SOURCE: " Trajectory ", HORIZON: " 2 "}), 2)


TRAJ_LAMBDA = "MOSAIC_BOOTSTRAP_TRAJ_LAMBDA"
TRAJ_OPPONENT = "MOSAIC_BOOTSTRAP_TRAJ_OPPONENT"
TRAJ_MIX = "MOSAIC_BOOTSTRAP_TRAJ_MIX"
TRAJ_CONF = "MOSAIC_BOOTSTRAP_TRAJ_CONF_SCALE"
TD = "MOSAIC_TD_LAMBDA"
ALL_BOOTSTRAP_KNOBS = (SOURCE, HORIZON, SCALE, TRAJ_LAMBDA, TRAJ_OPPONENT, TRAJ_MIX, TRAJ_CONF, TD)


def clean_env(**env):
    """Umgebung ohne alle Bootstrap-Knoepfe, plus `env`."""
    clean = {k: v for k, v in os.environ.items() if k not in ALL_BOOTSTRAP_KNOBS}
    clean.update(env)
    return mock.patch.dict(os.environ, clean, clear=True)


class SupportRecordTest(unittest.TestCase):
    def test_support_predicate_matches_b03_conditions(self):
        self.assertTrue(is_support_record(rec(0, 1, root_q=0.5)))
        self.assertFalse(is_support_record(rec(0, 1)))
        self.assertFalse(is_support_record(rec(0, 1, root_q=0.5, dice_phase=True)))
        self.assertTrue(is_support_record(rec(0, 1, root_q=0.5, dice_phase=False)))


class StockPathTest(unittest.TestCase):
    """Standardweg bitgleich: ohne Varianten-Knoepfe liefern die Leser genau
    den Bestand (kein Zusatz, keine lambda-Quelle, TD_LAMBDA 0.5, kein
    TD-Marker), und die b03-Werte kommen unveraendert aus der Index-Suche."""

    def test_stock_path(self):
        with self.subTest(case="no_knobs_means_stock"):
            with clean_env():
                self.assertIsNone(_bootstrap_variant_config())
                self.assertEqual(_bootstrap_trajectory_suffix_key(), "")
                self.assertIsNone(_bootstrap_trajectory_lambda_key())
                self.assertIsNone(_bootstrap_trajectory_horizon_key())
                self.assertEqual(td_lambda_from_env(), 0.5)
                self.assertEqual(str(td_lambda_from_env()), "0.5")
                self.assertIsNone(td_lambda_marker(td_lambda_from_env()))
            self.assertEqual(TD_LAMBDA_DEFAULT, 0.5)
        with self.subTest(case="plain_trajectory_has_no_suffix_and_unchanged_values"):
            with clean_env(**{SOURCE: "trajectory", HORIZON: "1"}):
                self.assertEqual(_bootstrap_trajectory_suffix_key(), "")
                cfg = _bootstrap_variant_config()
            self.assertEqual(cfg, {"source": "trajectory", "horizon": 1, "mix": None, "conf_scale": None,
                                   "traj_lambda": None, "opponent": False, "margin_scale": None})
            g = full_game()
            self.assertEqual(trajectory_bootstrap_values(g, 1)[index_of(g, 0, 2, 0)], q(0, 3, 0))


class TdLambdaKnobTest(unittest.TestCase):
    """par.19.4 (b14): MOSAIC_TD_LAMBDA."""

    def test_td_lambda(self):
        with self.subTest(case="values_and_marker"):
            with clean_env(**{TD: "0.7"}):
                self.assertEqual(td_lambda_from_env(), 0.7)
            with clean_env(**{TD: "0.50"}):
                self.assertEqual(td_lambda_from_env(), 0.5)
            with clean_env(**{TD: " 1 "}):
                self.assertEqual(td_lambda_from_env(), 1.0)
            self.assertEqual(td_lambda_marker(0.7), "tdlambda0.7")
            self.assertEqual(td_lambda_marker(1.0), "tdlambda1")
            self.assertIsNone(td_lambda_marker(0.5))
        with self.subTest(case="invalid_values_raise"):
            for bad in ("0", "-0.2", "1.1", "nan", "inf", "hoch"):
                with self.subTest(value=bad), clean_env(**{TD: bad}), self.assertRaises(ValueError):
                    td_lambda_from_env()


if __name__ == "__main__":
    unittest.main()
