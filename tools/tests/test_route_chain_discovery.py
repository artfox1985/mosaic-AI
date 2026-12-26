# -*- coding: utf-8 -*-
"""Reine Funktionen von tools/probes/route_chain_discovery.py (evaluations/PREREG_route_discovery.md)."""
import json
import os
import random
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "probes"))
import route_chain_discovery as rcd  # noqa: E402


class RouteChainDiscoveryTest(unittest.TestCase):
    def test_candidate_moves_drop_rotation_and_other_types(self):
        dome = {"type": "dome_display", "tile_id": 4, "slot_row": 0, "slot_col": 1}
        moves = [{**dome, "id": 1, "id_rotation": 7, "rotation": 0}, {**dome, "id": 1, "id_rotation": 8, "rotation": 90},
                 {"type": "stone", "color": "rot", "row": 2, "id": 5}, {"type": "bonus_chip", "id": 6}]
        self.assertEqual(rcd.candidate_moves(moves), [dome, {"type": "stone", "color": "rot", "row": 2}])

    def test_draw_move_ignores_disasters(self):
        rng = random.Random(3)
        self.assertEqual({rcd.draw_move([0.5, 0.36, 0.1], rng) for _ in range(60)}, {0, 1})

    def test_follower_keeps_timing_and_intent(self):
        def stone(color, row, factory):
            return {"type": "stone", "color": color, "row": row, "factory_id": factory}
        a, b, moved, c = stone("rot", 0, 1), stone("blau", 2, 1), stone("blau", 2, 3), stone("gelb", 1, 2)
        stats = {"followed": 0, "adapted": 0, "broken": 0}
        choose = rcd.follower([a, None, b, b], stats, lambda _game, options: 0)
        self.assertEqual(choose([a, b], None), a)
        self.assertIsNone(choose([a, b], None))
        self.assertEqual(choose([a, moved, c], None), moved)  # andere Quelle, dieselbe Farbe und Reihe
        self.assertIsNone(choose([a, c], None))
        self.assertIsNone(choose([a, b], None))  # Kette zu Ende
        self.assertEqual(stats, {"followed": 1, "adapted": 1, "broken": 1})

    def test_selection(self):
        items = [{"key": str(i), "gain": g} for i, g in enumerate([.1, .5, .3, .5, -.2])]
        self.assertEqual([t["key"] for t in rcd.top_share(items, 0.4)], ["1", "3"])
        self.assertEqual(rcd.interleave([[1, 2], [3, 4, 5]]), [1, 3, 2, 4, 5])

    def test_bridge_counts_placed_dome_tiles(self):
        # Record ohne exakte Felder: die Bruecke liefert 0, die gelegten Platten stehen in tokens_used
        class Bridge:
            @staticmethod
            def state_json_to_exact_json(state, _seed):
                return json.dumps({**json.loads(state), "dome_tiles_placed_this_round_exact": [0, 0]})
        old = rcd.rd._W.get("mr")
        rcd.rd._W["mr"] = Bridge
        try:
            state = json.loads(rcd.exact_state_json({"state": {"players": [{"tokens_used": 1}, {"tokens_used": 2}]}}, 1))
        finally:
            rcd.rd._W["mr"] = old
        self.assertEqual(state["dome_tiles_placed_this_round_exact"], [1, 2])


if __name__ == "__main__":
    unittest.main()
