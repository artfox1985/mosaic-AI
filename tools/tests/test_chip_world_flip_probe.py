# -*- coding: utf-8 -*-
"""Auswertung der Plaettchen-Vorpruefung (`tools/probes/chip_world_flip_probe.py`), ohne Suche."""
import json
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT), str(ROOT / "tools" / "probes")]

try:
    import chip_world_flip_probe as probe
    import mosaic_rust
except ImportError as _e:  # pragma: no cover
    probe = None


@unittest.skipIf(probe is None, "mosaic_rust fehlt")
class ChipWorldFlip(unittest.TestCase):
    def test_equal_choices_cost_nothing(self):
        r = probe.arm_result([{"choice": "a", "q": {"a": 0.5}}] * 3)
        self.assertEqual((r["flip_share"], r["distinct"], r["cost"]), (0.0, 1, 0.0))

    def test_outlier_is_priced_in_the_other_worlds_only(self):
        same = {"choice": "a", "q": {"a": 0.6, "b": 0.5}}
        lured = {"choice": "b", "q": {"a": 0.1, "b": 0.9}}
        r = probe.arm_result([same, same, same, lured])
        self.assertAlmostEqual(r["flip_share"], 1 / 3)
        self.assertAlmostEqual(r["cost"], 0.1 / 4)

    def test_unvisited_move_is_counted_not_priced(self):
        r = probe.arm_result([{"choice": "a", "q": {"a": 0.6}}, {"choice": "a", "q": {"a": 0.6}}, {"choice": "b", "q": {"b": 0.9}}])
        self.assertEqual(r["unrated"], 1)

    def test_permutation_moves_only_hidden_chips(self):
        probe.twin._W.update(mr=mosaic_rust, chip_catalog={})
        before = json.loads(mosaic_rust.PyGame(("a", "b"), 0, 7).state_json_exact())
        after = json.loads(probe.permute_chips(json.dumps(before), 3))
        ids = lambda s: s["bonus_chip_pool_order_exact"] + [f["bonus_chip"]["id"] for f in probe.hidden_factories(s)]
        self.assertNotEqual(ids(before), ids(after))
        self.assertEqual(sorted(ids(before)), sorted(ids(after)))
        for state in (before, after):
            state.pop("bonus_chip_pool_order_exact")
            for f in state["factories"]:
                f.pop("bonus_chip")
        self.assertEqual(before, after)


if __name__ == "__main__":
    unittest.main()
