# -*- coding: utf-8 -*-
"""Fabriken und Kuppelplatten als Tokens mit gemeinsamen Gewichten (`engine/py/shared_items.py`, Prereg par.4 und par.9).

Der Vergleich an echten Stellungen laeuft in einem eigenen Prozess: `config` bindet die Eingangsbreite beim Import.
"""
from __future__ import annotations

import itertools
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
for p in (str(ROOT), str(ROOT / "engine" / "py"), str(ROOT / "tools" / "tests")):
    if p not in sys.path:
        sys.path.insert(0, p)

import torch  # noqa: E402

import factory_permutation as fpx  # noqa: E402
import neural_net as nn_  # noqa: E402
import shared_items as shx  # noqa: E402
from test_factory_permutation import RECIPE, sample_states  # noqa: E402

SMALL = dict(input_size=shx.FLAT_WIDTH, num_actions=shx.N_ACTIONS, hidden_size=32, d_model=8, entity_layers=1, entity_heads=2,
             value_head_variant="margin", margin_k_min=-5, margin_k_max=5, margin_target="rest", margin_leaf_mode="p",
             margin_round_blocks="leaf", opp_points_head=True, entity_row_info=True)

# Echte Stellungen: umgeordnete Auslage und umnummerierte Fabriken neu kodiert, durch ein untrainiertes Netz.
REAL_CHECK = r"""
import itertools, json, sys
import torch
sys.path[:0] = [sys.argv[1], sys.argv[1] + '/engine/py', sys.argv[1] + '/tools/probes', sys.argv[1] + '/tools/tests']
torch.set_num_threads(2)
import factory_permutation as fpx, shared_items as shx
from factory_permutation_probe import renumber
from neural_net import MosaicEntityNet, action_to_id, state_to_planes, state_to_tensor
from test_shared_items import SMALL
torch.manual_seed(3)
net = MosaicEntityNet(**dict(SMALL, shared_items=True)).eval()

def run(state):
    with torch.no_grad():
        out = net(state_to_planes(state)[None], state_to_tensor(state)[None])
    return out[0][0], out[1][0]

checked = 0
for s in json.loads(sys.stdin.readline()):
    policy, value = run(s)
    for order in itertools.permutations(range(4)):
        p, v = run(renumber(s, order))
        table = fpx.action_table()[fpx.PERMUTATIONS.index(order)]
        assert torch.allclose(p, policy[table], atol=1e-4) and torch.allclose(v, value, atol=1e-5), ('Fabrik', order)
        checked += 1
    if len(s['dome_display']) == 3:
        for order in itertools.permutations(range(3)):
            p, v = run(dict(s, dome_display=[s['dome_display'][k] for k in order]))
            want = policy.clone()
            for new, old in enumerate(order):
                want[328 + 9 * new:337 + 9 * new] = policy[328 + 9 * old:337 + 9 * old]
            assert torch.allclose(p, want, atol=1e-4) and torch.allclose(v, value, atol=1e-5), ('Auslage', order)
            checked += 1
# dieselbe Platte in der Auslage und als gewaehlte Platte der Zwischenstufe (Muster ab 796 + 5)
designs, empty = set(), 0
for s in json.loads(sys.stdin.readline()):
    tiles = net.shared_items.display_tiles(state_to_tensor(s)[None])[0]
    for k in range(3):
        if k >= len(s['dome_display']):
            assert tiles[k].abs().max() == 0; empty += 1
            continue
        tile = s['dome_display'][k]
        if tile['id'] in designs:
            continue
        stage = {'dome_choice': {'dome_tile_id': tile['id'], 'kind': 'from_display', 'slot_col': 1, 'slot_row': 0},
                 'moon_order': None, 'return_order': None}
        want = state_to_tensor(dict(s, pending_stage=stage))[796 + 5:796 + 33]
        assert want.sum() == 4 and torch.allclose(tiles[k], want, atol=1e-5), (tile, tiles[k], want)
        designs.add(tile['id'])
print(checked, len(designs), empty)
"""


def rows(n: int, seed: int = 5) -> tuple[torch.Tensor, torch.Tensor]:
    """Zufallszeilen mit gueltigen Farbstufen in der Auslage und gueltiger Runde."""
    g = torch.Generator().manual_seed(seed)
    planes, flat = (torch.rand(n, 79, 6, 6, generator=g) > 0.5).float(), torch.rand(n, shx.FLAT_WIDTH, generator=g)
    for cols in shx.display_columns():
        flat[:, cols[:4]] = torch.randint(0, 6, (n, 4), generator=g) / 5.0
        flat[:, cols[4:]] = torch.eye(2)[torch.randint(0, 2, (n,), generator=g)]
    flat[:, 0] = torch.randint(1, 6, (n,), generator=g) / 6.0
    return planes, flat


def small_net(shared: bool, seed: int = 11):
    torch.manual_seed(seed)
    return nn_.MosaicEntityNet(**dict(SMALL, shared_items=shared)).eval()


class SharedItemsTests(unittest.TestCase):
    def test_columns_and_moves_cover_everything_once(self):
        moves = shx.rest_moves() + shx.item_moves()
        self.assertEqual(sorted(moves), list(range(shx.N_ACTIONS)))
        self.assertEqual((shx.N_REST_VALUES, shx.N_REST_MOVES, shx.N_ITEMS, shx.flat_branch_inputs(48)), (873, 224, 11, 1017))
        items = [c for g in (shx.factory_columns(), shx.drawn_columns()) for item in g for c in item]
        self.assertEqual(len(items), len(set(items)))
        for color, row, factory in itertools.product(range(5), range(-1, 7), range(4)):
            at = shx.item_moves()[factory * shx.FACTORY_MOVES + color * 8 + row + 1]
            self.assertEqual(at, 10 + 48 * color + 6 * (row + 1) + factory)

    def test_real_positions_renumbered_give_the_same_answer(self):
        if not (ROOT / "data" / "window_entity_g4_val.txt").is_file():
            self.skipTest("kein Korpus")
        env = {k: v for k, v in os.environ.items() if not k.startswith("MOSAIC_")}
        env.update(json.loads(RECIPE.read_text(encoding="utf-8"))["env"], PYTHONIOENCODING="utf-8")
        many = sample_states(400)
        run = subprocess.run([sys.executable, "-X", "utf8", "-c", REAL_CHECK, str(ROOT)], env=env, text=True, encoding="utf-8",
                             capture_output=True, input=json.dumps(many[::60]) + "\n" + json.dumps(many) + "\n")
        self.assertEqual(run.returncode, 0, run.stderr[-1500:])
        checked, designs, empty = map(int, run.stdout.split()[-3:])
        self.assertGreater(checked, 24 * 5)
        self.assertEqual(designs, 18)
        self.assertGreater(empty, 0)

    def test_drawn_tiles_swap_with_their_moves(self):
        net = small_net(True)
        planes, flat = rows(16)
        swapped = flat.clone()
        a, b = shx.drawn_columns()[0], shx.drawn_columns()[2]
        swapped[:, a], swapped[:, b] = flat[:, b], flat[:, a]
        with torch.no_grad():
            one, two = net(planes, flat), net(planes, swapped)
        want = one[0].clone()
        want[:, 355:364], want[:, 373:382] = one[0][:, 373:382], one[0][:, 355:364]
        self.assertFalse(torch.allclose(one[0], want, atol=1e-3))
        self.assertTrue(torch.allclose(two[0], want, atol=1e-5))
        for x, y in zip(one[1:], two[1:]):
            self.assertTrue(torch.allclose(x, y, atol=1e-5))

    def test_a_tile_sees_the_cells_before_its_move_head(self):
        """Der Sinn des Ausbaus: die Merkmale der Dinge haengen vom Brett ab, die der Zellen von den Dingen."""
        net = small_net(True)
        planes, flat = rows(4)
        other_planes, other_flat = 1.0 - planes, flat.clone()
        at = shx.drawn_columns()[0]
        other_flat[:, at] = 1.0 - flat[:, at]
        with torch.no_grad():
            cells, _, items = net._trunk(planes, flat)
            self.assertFalse(torch.allclose(items[1], net._trunk(other_planes, flat)[2][1], atol=1e-3))
            self.assertFalse(torch.allclose(cells, net._trunk(planes, other_flat)[0], atol=1e-4))

    def test_empty_tile_slots_are_invisible(self):
        """Ein leerer Plattenplatz aendert nichts: weder sein Leser noch der Versatz der gezogenen Platten wirken durch ihn."""
        net = small_net(True)
        planes, flat = rows(6)
        for cols in shx.drawn_columns():
            flat[:, cols] = 0.0
        for cols in shx.display_columns()[1:]:
            flat[:, cols] = 0.0
        tokens, present = net.shared_items.tokens(flat)
        self.assertEqual(present[0].tolist(), [1.0] * 5 + [0.0] * 6)
        net.shared_items.tokens = lambda x: (tokens + 50.0 * (1.0 - present).unsqueeze(-1), present)
        with torch.no_grad():
            moved = net(planes, flat)
            del net.shared_items.tokens
            for x, y in zip(net(planes, flat), moved):
                self.assertTrue(torch.allclose(x, y, atol=1e-5))

    def test_warm_start_keeps_every_other_weight(self):
        net = small_net(False)
        before = {k: v.clone() for k, v in net.state_dict().items()}
        shx.finish_model(net, True)
        after = net.state_dict()
        changed = {k for k in before if before[k].shape != after[k].shape}
        self.assertEqual(changed, {"flat_branch.0.weight", "policy_head.2.weight", "policy_head.2.bias"})
        self.assertTrue(all(torch.equal(before[k], after[k]) for k in before if k not in changed))
        self.assertTrue(torch.equal(after["flat_branch.0.weight"][:, :873], before["flat_branch.0.weight"][:, shx.rest_columns()]))
        self.assertTrue(torch.equal(after["policy_head.2.weight"], before["policy_head.2.weight"][shx.rest_moves()]))
        self.assertTrue(all(k.startswith("shared_items") for k in set(after) - set(before)))

    def test_without_the_option_nothing_changes(self):
        net = small_net(False)
        keys = set(net.state_dict())
        shx.finish_model(net, False)
        self.assertEqual(set(net.state_dict()), keys)
        self.assertFalse(any("shared" in k for k in keys))
        self.assertEqual(shx.shared_items_manifest_fields(False), {})
        self.assertIsNone(shx.shared_items_config_error(False, "2d"))
        self.assertIn("--shared-items", shx.shared_items_config_error(True, "2d"))

    def test_checkpoint_rebuilds_the_form_and_refuses_the_wrong_start(self):
        net = small_net(True)
        state = net.state_dict()
        self.assertEqual((nn_.flat_width_from_state(state), nn_.policy_width_from_state(state)), (1127, 451))
        rebuilt, _ = nn_.build_model_from_checkpoint({"model_state": state, "hidden_size": 32, "input_rescale": "none"})
        planes, flat = rows(8)
        with torch.no_grad():
            for x, y in zip(net(planes, flat), rebuilt.eval()(planes, flat)):
                self.assertTrue(torch.equal(x, y))
        self.assertEqual(nn_.model_input_widths(rebuilt, "2d"), (1127, 79))
        plain = small_net(False)
        with self.assertRaises(SystemExit):
            shx.prepare_warm_start(plain, state, False)
        shx.prepare_warm_start(plain, state, True)
        plain.load_state_dict(state)
        kept = plain.shared_items
        shx.finish_model(plain, True)
        self.assertIs(plain.shared_items, kept)

    def test_onnx_gives_the_same_numbers(self):
        import onnxruntime as ort
        net = small_net(True)
        planes, flat = rows(12)
        names = net.output_names()
        with tempfile.TemporaryDirectory() as tmp:
            path = str(Path(tmp) / "x.onnx")
            torch.onnx.export(net, (planes[:1], flat[:1]), path, input_names=["planes", "state"], output_names=names,
                              dynamic_axes={n: {0: "batch"} for n in ["planes", "state"] + names}, opset_version=13, dynamo=False)
            got = ort.InferenceSession(path).run(None, {"planes": planes.numpy(), "state": flat.numpy()})
        with torch.no_grad():
            for x, y in zip(got, net(planes, flat)):
                self.assertLess(float((torch.as_tensor(x) - y).abs().max()), 1e-4)


if __name__ == "__main__":
    unittest.main()
