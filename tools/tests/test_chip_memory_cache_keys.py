# -*- coding: utf-8 -*-
"""Ast-C-Knopf in BEIDEN Cache-Schluesseln, Default unberuehrt.

`feedback_feature_knob_belongs_in_both_cache_keys`: mit `MOSAIC_CHIP_MEMORY_FEATURES`
aendern sich Block- UND Fenster-Schluessel. (Der Default-Schluessel steht auf dem
Stolperdraht `KEY_WITH_SWITCH_OFF` in test_window_cache_key_planes_ablation.py.) `config` bindet die Breite beim
Import, deshalb wird es fuer den Knopf-Fall neu geladen und am Ende zurueckgesetzt.
Muster: test_supply_demand_cache_keys.py.
"""
import importlib
import os
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
for p in (str(ROOT), str(ROOT / "engine" / "py")):
    if p not in sys.path:
        sys.path.insert(0, p)

import config  # noqa: E402
import corpus_dataset  # noqa: E402
import file_cache_key  # noqa: E402

KNOB = "MOSAIC_CHIP_MEMORY_FEATURES"
E4_KNOB = "MOSAIC_SUPPLY_DEMAND_FEATURES"
FILES = ["data/selfplay_test-a_0001.pkl", "data/selfplay_test-b_0001.pkl"]


def _block_key():
    return file_cache_key.per_file_cache_key(
        "selfplay_test-a_0001.pkl", file_size=1234, value_target_variant="nortv", encoder="2d",
        conjunction_head=False, bootstrap_native=True)


class ChipMemoryCacheKeys(unittest.TestCase):
    def setUp(self):
        self._saved = {k: os.environ.get(k) for k in (KNOB, E4_KNOB)}
        os.environ.pop(KNOB, None)
        os.environ.pop(E4_KNOB, None)
        importlib.reload(config)

    def tearDown(self):
        for k, v in self._saved.items():
            os.environ.pop(k, None)
            if v is not None:
                os.environ[k] = v
        importlib.reload(config)

    def test_knob_moves_both_keys_and_the_width(self):
        w_off = corpus_dataset.window_cache_key("data", FILES).key
        b_off = _block_key()
        os.environ[KNOB] = "1"
        importlib.reload(config)
        self.assertEqual(config.INPUT_SIZE, 918)
        w_on = corpus_dataset.window_cache_key("data", FILES).key
        b_on = _block_key()
        self.assertNotEqual(w_on, w_off)
        self.assertNotEqual(b_on, b_off)
        # Mit E4 zusammen: 966, und wieder ein eigener Schluessel je Kombination.
        os.environ[E4_KNOB] = "1"
        importlib.reload(config)
        self.assertEqual(config.INPUT_SIZE, 966)
        self.assertNotIn(corpus_dataset.window_cache_key("data", FILES).key, (w_off, w_on))
        self.assertNotIn(_block_key(), (b_off, b_on))

    def test_knob_without_config_reload_is_a_hard_error(self):
        os.environ[KNOB] = "1"  # config bleibt auf 888 gebunden
        with self.assertRaises(RuntimeError):
            _block_key()
        with self.assertRaises(RuntimeError):
            corpus_dataset.window_cache_key("data", FILES)


if __name__ == "__main__":
    unittest.main()
