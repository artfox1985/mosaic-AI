# -*- coding: utf-8 -*-
"""Ast-C-Knopf in BEIDEN Cache-Schluesseln, Default unberuehrt.

`feedback_feature_knob_belongs_in_both_cache_keys`: mit `MOSAIC_CHIP_MEMORY_FEATURES`
aendern sich Block- UND Fenster-Schluessel; ohne Knopf bleibt der Fenster-Schluessel
auf dem Stolperdraht `KEY_WITH_SWITCH_OFF` (test_window_cache_key_planes_ablation.py)
und der Block-Schluessel auf seinem Bestandswert. `config` bindet die Breite beim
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
KEY_WITH_SWITCH_OFF = "484772bf96fb"  # aus test_window_cache_key_planes_ablation.py (NUM_ACTIONS 451)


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

    def test_default_is_888_and_keeps_the_legacy_window_key(self):
        self.assertEqual(config.INPUT_SIZE, 888)
        three = ["data/selfplay_test-a_0001.pkl", "data/selfplay_test-a_0002.pkl",
                 "data/selfplay_test-b_0001.pkl"]
        self.assertEqual(corpus_dataset.window_cache_key("data", three).key, KEY_WITH_SWITCH_OFF)

    def test_knob_off_leaves_the_block_key_without_marker(self):
        # Der Marker darf ohne Knopf nicht im Material stehen (Bestandsschluessel).
        # `per_file_cache_key` importiert hashlib lokal und hasht mit md5
        # (file_cache_key.py, Ende von per_file_cache_key); dasselbe Modulobjekt.
        import hashlib
        captured = []
        real = hashlib.md5

        def spy(data=b"", *a, **kw):
            captured.append(data)
            return real(data, *a, **kw)

        hashlib.md5 = spy
        try:
            key_off = _block_key()
        finally:
            hashlib.md5 = real
        self.assertTrue(captured, "Spion hat kein Schluesselmaterial gesehen")
        self.assertEqual(real(captured[-1]).hexdigest()[:12], key_off)
        self.assertNotIn(b"chipmemory", captured[-1])
        self.assertNotIn(b"supplydemand", captured[-1])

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

    def test_e4_alone_keeps_its_key_unchanged_by_the_chip_patch(self):
        # E4 ohne Chips: Breite 936, die E4-Gleichlauf-Pruefung darf nicht anschlagen.
        os.environ[E4_KNOB] = "1"
        importlib.reload(config)
        self.assertEqual(config.INPUT_SIZE, 936)
        _block_key()
        corpus_dataset.window_cache_key("data", FILES)

    def test_knob_without_config_reload_is_a_hard_error(self):
        os.environ[KNOB] = "1"  # config bleibt auf 888 gebunden
        with self.assertRaises(RuntimeError):
            _block_key()
        with self.assertRaises(RuntimeError):
            corpus_dataset.window_cache_key("data", FILES)


if __name__ == "__main__":
    unittest.main()
