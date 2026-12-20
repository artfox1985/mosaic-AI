# -*- coding: utf-8 -*-
"""S3 des Netz-Tilings, Python-Teil (`evaluations/PREREG_entity_net_tiling.md` par.4i-h-7).

Geprueft wird:

1. Spiegel gegen den QUELLTEXT von `features.rs`/`net_mcts.rs` (kein Wheel als Wahrheit):
   Konstanten, `config.NUM_ACTIONS_CHIP` gleich Rust-`NUM_ACTIONS`, ohne Knopf bleibt
   `config.NUM_ACTIONS` 451. Die Chip-Art-Tabelle ist dieselbe wie im Rust-Test
   `chip_policy::tests::chip_kind_table_pinned_for_python_mirror`, ebenso das Beispiel der
   Chip-Mengen (4 Rot und 1 Gelb, zwei fehlende Felder).
2. `chip_policy_target.chip_policy_distribution`: Ziel nur bei Waehler "s0" und Chip- oder
   Aufhoer-Schritt mit offener Chip-Option; Maske; kein geratenes Ziel.
3. `chip_policy_apply` ersetzt Ziel und Maske in place, sonst nichts.
4. Knopf `MOSAIC_CHIP_POLICY` in BEIDEN Cache-Schluesseln, nur exakt "1".
5. Default aus: `corpus_build` ruft ohne Knopf nichts auf (`chip_policy=False` ist der Default).

Stil unittest (pre-commit-Hook laeuft `unittest discover`).
"""
from __future__ import annotations

import os
import re
import sys
import unittest
from pathlib import Path
from unittest import mock

import numpy as np

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO))

import chip_policy_target as cpt  # noqa: E402
import config  # noqa: E402
import corpus_dataset  # noqa: E402
import file_cache_key  # noqa: E402

FEATURES_RS = REPO / "engine" / "src" / "features.rs"
NET_MCTS_RS = REPO / "engine" / "src" / "net_mcts.rs"
KNOB = "MOSAIC_CHIP_POLICY"


def rust_const(path: Path, name: str) -> int:
    m = re.search(rf"pub(?:\(crate\))? const {name}: usize = (\d+);", path.read_text(encoding="utf-8"))
    assert m is not None, f"{name} nicht in {path.name} gefunden"
    return int(m.group(1))


def chip(*colors):
    return {"id": 0, "colors": list(colors)}


class Mirror(unittest.TestCase):
    def test_mirrors_match_rust(self):
        with self.subTest(case="constants_match_rust"):
            self.assertEqual(cpt.CHIP_KIND_ACTION_ID_BASE, rust_const(FEATURES_RS, "CHIP_KIND_ACTION_ID_BASE"))
            self.assertEqual(cpt.CHIP_KIND_ACTION_COUNT, 15)
            self.assertEqual(cpt.CHIP_CONFIRM_ACTION_ID, 466)
            self.assertEqual(cpt.NUM_ACTIONS_WITH_CHIPS, rust_const(NET_MCTS_RS, "NUM_ACTIONS"))
            self.assertEqual(config.NUM_ACTIONS_CHIP, cpt.NUM_ACTIONS_WITH_CHIPS)
            self.assertEqual(config.NUM_ACTIONS_BASE, 451)
            self.assertEqual(config.NUM_ACTIONS, 467 if os.environ.get(KNOB) == "1" else 451)
            text = FEATURES_RS.read_text(encoding="utf-8")
            self.assertIn('"use_chips" => (395 + geti("pattern_row")) as usize', text)
            self.assertIn('"end_tiling" => 1,', text)
        with self.subTest(case="chip_kind_table_matches_rust_test"):
            table = [(["blau"], 0), (["gelb"], 1), (["rot"], 2), (["schwarz"], 3), (["türkis"], 4),
                     (["blau", "gelb"], 5), (["blau", "rot"], 6), (["schwarz", "türkis"], 14)]
            for cols, kind in table:
                self.assertEqual(cpt.chip_kind_of_colors(cols), kind, cols)
                self.assertEqual(cpt.chip_kind_of_colors(list(reversed(cols))), kind, "Reihenfolge egal")
            self.assertIsNone(cpt.chip_kind_of_colors(["bunt"]))
            self.assertIsNone(cpt.chip_kind_of_colors([]))
            self.assertIsNone(cpt.chip_kind_of_colors(["blau", "gelb", "rot"]))
            kinds = {cpt.chip_kind_of_colors(c) for c in
                     [[a] for a in ("blau", "gelb", "rot", "schwarz", "türkis")]
                     + [[a, b] for i, a in enumerate(("blau", "gelb", "rot", "schwarz", "türkis"))
                        for b in ("blau", "gelb", "rot", "schwarz", "türkis")[i + 1:]]}
            self.assertEqual(kinds, set(range(15)))
        with self.subTest(case="options_match_rust_example"):
            hand = [chip("rot")] * 4 + [chip("gelb")]
            opts = cpt.chip_kind_options(hand, "rot", 2)
            self.assertEqual(opts, [(1, 2, 2, 2, 2), (2, 2, 2, 2)])
            # 1 fehlt: 2 farbgleiche oder 3 beliebige.
            hand = [chip("blau", "rot"), chip("rot"), chip("rot")]
            opts = cpt.chip_kind_options(hand, "rot", 1)
            self.assertIn((2, 2), opts)
            self.assertIn((2, 6), opts)
            self.assertIn((2, 2, 6), opts)
            self.assertEqual(len(opts), len(set(opts)))
            self.assertEqual(cpt.chip_kind_options([chip("rot")], "rot", 1), [])


def state_json(row=2, color="rot", n_tiles=1, hand=None, player=0):
    lines = [{"index": i, "capacity": i + 1, "tiles": [], "color": None} for i in range(6)]
    lines[row] = {"index": row, "capacity": row + 1, "tiles": [color] * n_tiles, "color": color}
    players = [{"pattern_lines": [dict(x) for x in lines], "bonus_chips": []},
               {"pattern_lines": [dict(x) for x in lines], "bonus_chips": []}]
    players[player]["bonus_chips"] = hand or []
    return {"players": players}


def chips_record(chooser="s0", kinds=(2, 2, 2, 2), valid_rows=(2,), stop=True, hand=None, row=2):
    hand = hand if hand is not None else [chip("rot")] * 4 + [chip("gelb")]
    valid = [{"type": "use_chips", "player": 0, "pattern_row": r} for r in valid_rows]
    if stop:
        valid.append({"type": "end_tiling"})
    return {
        "player": 0, "state": state_json(row=row, hand=hand),
        "policy": [{"action": {"type": "use_chips", "player": 0, "pattern_row": row}, "prob": 1.0}],
        "valid_actions": valid,
        "tiling_choice": {"chooser": chooser, "chips": [{"chip_id": 0, "sig": 0, "kind": k} for k in kinds]},
    }


def stop_record(chooser="s0", valid_rows=(2,)):
    valid = [{"type": "use_chips", "player": 0, "pattern_row": r} for r in valid_rows]
    valid.append({"type": "end_tiling"})
    return {"player": 0, "state": state_json(), "policy": [{"action": {"type": "end_tiling"}, "prob": 1.0}],
            "valid_actions": valid, "tiling_choice": {"chooser": chooser}}


class Target(unittest.TestCase):
    def test_distribution_cases(self):
        with self.subTest(case="chips_record_gets_two_part_target"):
            probs, legal = cpt.chip_policy_distribution(chips_record())
            self.assertAlmostEqual(sum(probs.values()), 1.0)
            self.assertAlmostEqual(probs[395 + 2], 0.5)
            self.assertAlmostEqual(probs[451 + 2], 0.5 * 4 / 5)      # vier Rot-Chips
            self.assertAlmostEqual(probs[466], 0.5 / 5)              # Abschluss
            # Maske: Reihe, Aufhoeren, Abschluss, Arten aus den gueltigen Mengen (Gelb und Rot).
            self.assertEqual(legal, sorted([1, 397, 466, 451 + 1, 451 + 2]))
        with self.subTest(case="stop_with_open_chip_option"):
            probs, legal = cpt.chip_policy_distribution(stop_record(valid_rows=(2, 4)))
            self.assertEqual(probs, {1: 1.0})
            self.assertEqual(legal, [1, 397, 399])
        with self.subTest(case="no_target_without_open_chip_option_or_other_choosers"):
            self.assertIsNone(cpt.chip_policy_distribution(stop_record(valid_rows=())))
            for chooser in ("solver", "s1", "s2", "sr5", "s0_first_legal", None):
                rec = chips_record(chooser=chooser) if chooser else chips_record()
                if chooser is None:
                    rec.pop("tiling_choice")
                self.assertIsNone(cpt.chip_policy_distribution(rec), chooser)
                self.assertIsNone(cpt.chip_policy_distribution(stop_record(chooser=chooser or "x")), chooser)
            place = {"player": 0, "state": state_json(), "tiling_choice": {"chooser": "s0"},
                     "policy": [{"action": {"type": "tiling", "pattern_row": 0, "slot_row": 0, "slot_col": 0,
                                             "space_index": 0}, "prob": 1.0}],
                     "valid_actions": [{"type": "use_chips", "pattern_row": 2}]}
            self.assertIsNone(cpt.chip_policy_distribution(place), "Platzierungen gehoeren zum Zell-Knopf")
        with self.subTest(case="no_guessed_target"):
            # gewaehlte Menge keine gueltige Chip-Menge der Reihe
            self.assertIsNone(cpt.chip_policy_distribution(chips_record(kinds=(2, 2))))
            # Chip-Art fehlt im Record
            bad = chips_record()
            bad["tiling_choice"]["chips"][0]["kind"] = None
            self.assertIsNone(cpt.chip_policy_distribution(bad))
            # ohne Chips-Feld
            bad = chips_record()
            bad["tiling_choice"].pop("chips")
            self.assertIsNone(cpt.chip_policy_distribution(bad))

    def test_apply_replaces_in_place_only_on_hit(self):
        n = cpt.NUM_ACTIONS_WITH_CHIPS
        pol = np.zeros(n, dtype=np.float32)
        pol[397] = 1.0
        mask = np.ones(n, dtype=np.float32)
        self.assertTrue(cpt.chip_policy_apply(chips_record(), pol, mask))
        self.assertAlmostEqual(float(pol.sum()), 1.0, places=5)
        self.assertEqual(sorted(np.flatnonzero(mask).tolist()), [1, 397, 451 + 1, 451 + 2, 466])
        pol2, mask2 = np.full(n, 0.5, dtype=np.float32), np.ones(n, dtype=np.float32)
        self.assertFalse(cpt.chip_policy_apply(chips_record(chooser="solver"), pol2, mask2))
        self.assertTrue((pol2 == 0.5).all() and (mask2 == 1.0).all())


class KnobInBothCacheKeys(unittest.TestCase):
    FILES = ["data/selfplay_test-a_0001.pkl", "data/selfplay_test-b_0001.pkl"]

    def _keys(self):
        wk = corpus_dataset.window_cache_key("data", self.FILES, value_target_variant="nortv", encoder="2d",
                                             conjunction_head=False)
        block = file_cache_key.per_file_cache_key("selfplay_test-a_0001.pkl", file_size=1234,
                                                  value_target_variant="nortv", encoder="2d",
                                                  conjunction_head=False, bootstrap_native=True)
        return wk, block

    @staticmethod
    def _env(**extra):
        env = {k: v for k, v in os.environ.items() if k != KNOB}
        env.update(extra)
        return mock.patch.dict(os.environ, env, clear=True)

    def test_knob_changes_both_keys_only_when_set(self):
        with self._env():
            wk_off, block_off = self._keys()
        with self._env(**{KNOB: "0"}):
            wk_zero, block_zero = self._keys()
        with self._env(**{KNOB: "1"}):
            wk_on, block_on = self._keys()
        self.assertNotIn("chippolicy", wk_off.material)
        self.assertEqual((wk_off.key, block_off), (wk_zero.key, block_zero), "nur exakt '1' schaltet")
        self.assertIn("+chippolicy_v1", wk_on.material)
        self.assertNotEqual(wk_off.key, wk_on.key)
        self.assertNotEqual(block_off, block_on)


class DefaultOff(unittest.TestCase):
    def test_default_off_and_config_error(self):
        import inspect
        import corpus_build
        with self.subTest(case="build_record_arrays_default_is_off"):
            p = inspect.signature(corpus_build.build_record_arrays).parameters["chip_policy"]
            self.assertIs(p.default, False)
        with self.subTest(case="config_error"):
            env = {k: v for k, v in os.environ.items() if k != KNOB}
            with mock.patch.dict(os.environ, env, clear=True):
                self.assertIsNone(cpt.chip_policy_config_error(451))
                self.assertFalse(cpt.chip_policy_enabled())
            with mock.patch.dict(os.environ, {**env, KNOB: "1"}, clear=True):
                self.assertIsNotNone(cpt.chip_policy_config_error(451))
                self.assertIsNone(cpt.chip_policy_config_error(467))


if __name__ == "__main__":
    unittest.main()
