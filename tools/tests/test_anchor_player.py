"""Waechter fuer `anchor_player.py`: Stufe 1 spielt eine ganze Partie mit dem eingefrorenen Anker in der lebenden Engine.
Der Vergleich Zug fuer Zug mit dem Messaufbau ist `tools/probes/anchor_player_fidelity.py`."""
import json
import sys
import unittest
from pathlib import Path

BASE_DIR = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(BASE_DIR))

import anchor_player as ap  # noqa: E402
import difficulty_levels as dl  # noqa: E402
import play_engine as pe  # noqa: E402

MODELS = BASE_DIR / "models"

try:
    import mosaic_rust as mr
    pe.heuristic_engine(ap.ANCHOR, MODELS)
except (ImportError, ValueError):
    mr = None


@unittest.skipIf(mr is None, "mosaic_rust oder Wheel des Ankers fehlt")
class AnchorPlayerTest(unittest.TestCase):
    def test_level_one_plays_a_whole_game_with_the_anchor(self):
        game = mr.PyGame(("A", "B"), first_player=0, seed=3)
        opponents = [dl.LevelOpponent(mr, game, dl.get_level(1), MODELS, "", None) for _ in range(2)]
        self.assertIsInstance(opponents[0]._player, ap.AnchorPlayer)
        for player in (1, 0):
            opponents[player].place_start_tile(game, player)
        kinds, done = set(), False
        while not done:
            result = opponents[game.current_player()].step(game, 1.5)
            self.assertTrue(result["applied"])
            kinds.add(result["action"]["type"])
            done = result["done"]
        self.assertTrue(game.is_over())
        self.assertLessEqual({"stone", "tiling", "end_tiling"}, kinds)

    def test_stack_move_is_replayed_exactly(self):
        game = mr.PyGame(("A", "B"), first_player=0, seed=5)
        for player in (1, 0):
            game.ai_start_tile_json(player)
        before = json.loads(game.state_json_exact())
        out = json.loads(mr.apply_action_states_json_batch([json.dumps(before)], ['{"type": "dome_stack_peek"}'], 1)[0])
        draws, move = ap._stack_choice(mr, before, out["state"])
        ap._draw_and_choose(game, draws, move["chosen_id"], (move["slot_row"], move["slot_col"]), move["rotation"])
        self.assertEqual(ap._position(game.state_json_exact()), ap._position(json.dumps(out["state"])))


if __name__ == "__main__":
    unittest.main()
