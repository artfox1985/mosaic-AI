# -*- coding: utf-8 -*-
"""Vertauschen der kleinen Fabriken im Training (`engine/py/factory_permutation.py`, Prereg par.3 Pflichttests 1 und 2).

Der Vergleich mit dem echten Merkmalsbau laeuft in einem eigenen Prozess: `config` bindet die Eingangsbreite beim Import.
Pflichttest 3 (ohne Knopf bitgleiche Gewichte) ist ein Trainingslauf, sein Ergebnis steht in der Prereg.
"""
from __future__ import annotations

import json
import os
import subprocess
import sys
import types
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
for p in (str(ROOT), str(ROOT / "engine" / "py"), str(ROOT / "tools" / "probes")):
    if p not in sys.path:
        sys.path.insert(0, p)

import torch  # noqa: E402

import factory_permutation as fpx  # noqa: E402

RECIPE = ROOT / "models" / "entity_g4_train_late.recipe.json"

# Je Stellung und Nummerierung: umnummeriertes JSON neu kodiert == im Batch vertauscht; ebenso alle legalen Zuege.
ENCODER_CHECK = r"""
import json, sys
import torch
sys.path[:0] = [sys.argv[1], sys.argv[1] + '/engine/py', sys.argv[1] + '/tools/probes']
import factory_permutation as fpx
from factory_permutation_probe import renumber
from neural_net import action_to_id, state_to_planes, state_to_tensor
flat, actions = fpx.flat_table(), fpx.action_table()
checked, moon, differing = 0, 0, 0

def with_moon_stage(s):
    # offene Mondreihenfolge an Fabrik 2, wie sie die Erzeugung in `pending_stage` schreibt
    return dict(s, pending_stage={'dome_choice': None, 'return_order': None,
                                  'moon_order': {'factory_id': 2, 'remaining': ['blau', 'rot'], 'top_down': []}})

def renumbered(s, order):
    out = renumber(s, order)
    stage = s.get('pending_stage')
    if stage and stage.get('moon_order'):
        m = dict(stage['moon_order'], factory_id=order.index(stage['moon_order']['factory_id'] - 1) + 1)
        out['pending_stage'] = dict(stage, moon_order=m)
    return out

for s in json.loads(sys.stdin.readline()):
    for state in (s, with_moon_stage(s)):
        base = state_to_tensor(state)
        moon += int(base[923:927].sum() == 1)
        for p, order in enumerate(fpx.PERMUTATIONS):
            other = renumbered(state, order)
            got = fpx.permute_rows(base[None], flat, torch.tensor([p]))[0]
            want = state_to_tensor(other)
            assert torch.equal(got, want), (p, (got != want).nonzero().flatten().tolist()[:10])
            assert p % 7 or torch.equal(state_to_planes(state), state_to_planes(other))
            differing += int(not torch.equal(base, want)); checked += 1
for a in [{'type': 'stone', 'color': c, 'row': r, 'factory_index': f} for c in ('blau', 'gelb', 'rot', 'schwarz', 'türkis')
          for r in range(-1, 6) for f in range(6)] + [{'type': 'bonus_chip', 'factory_index': f} for f in range(4)]:
    for p, order in enumerate(fpx.PERMUTATIONS):
        b = dict(a)
        if a['factory_index'] < 4:
            b['factory_index'] = order.index(a['factory_index'])
        one = torch.zeros(1, fpx.N_ACTIONS); one[0, action_to_id(a)] = 1
        assert fpx.permute_rows(one, actions, torch.tensor([p]))[0].argmax() == action_to_id(b), (a, b)
print(checked, moon, differing)
"""


def sample_states(n: int) -> list[dict]:
    """Stellungen aus dem Val-Fenster; ohne Korpus wird der Test uebersprungen."""
    import gzip
    import pickle
    names = [x for x in (ROOT / "data" / "window_entity_g4_val.txt").read_text(encoding="utf-8").splitlines() if x and x[0] != "#"]
    with gzip.open(ROOT / "data" / names[0]) as f:
        records = pickle.load(f)
    states = [r["state"] for r in records if len(r["state"].get("factories", [])) == 4 and r["state"].get("phase") == "drafting"]
    return states[:: max(1, len(states) // n)][:n]


class FactoryPermutationTests(unittest.TestCase):
    def test_encoder_and_action_ids_agree_with_the_real_ones(self):
        if not (ROOT / "data" / "window_entity_g4_val.txt").is_file():
            self.skipTest("kein Korpus")
        env = {k: v for k, v in os.environ.items() if not k.startswith("MOSAIC_")}
        env.update(json.loads(RECIPE.read_text(encoding="utf-8"))["env"], PYTHONIOENCODING="utf-8")
        run = subprocess.run([sys.executable, "-X", "utf8", "-c", ENCODER_CHECK, str(ROOT)], env=env, text=True,
                             encoding="utf-8", capture_output=True, input=json.dumps(sample_states(3)) + "\n")
        self.assertEqual(run.returncode, 0, run.stderr[-1500:])
        checked, moon, differing = map(int, run.stdout.split())
        self.assertEqual((checked, moon), (3 * 2 * 24, 3))
        self.assertGreater(differing, checked // 2)

    def test_tables_are_permutations_with_inverse(self):
        for table in (fpx.flat_table(), fpx.action_table()):
            identity = torch.arange(table.shape[1])
            self.assertTrue(torch.equal(table[0], identity))
            for p, order in enumerate(fpx.PERMUTATIONS):
                inverse = fpx.PERMUTATIONS.index(tuple(order.index(k) for k in range(4)))
                self.assertTrue(torch.equal(table[p][table[inverse]], identity))

    def test_policy_mass_and_mask_move_together(self):
        gen = torch.Generator().manual_seed(1)
        policy, states = torch.rand(64, fpx.N_ACTIONS, generator=gen), torch.rand(64, fpx.FLAT_WIDTH, generator=gen)
        mask = (policy > 0.7).float()
        s, p, m = fpx.FactoryPermuter(3, 1, "cpu")(states, policy * mask, mask)
        self.assertTrue(torch.allclose(p.sum(1), (policy * mask).sum(1)))
        self.assertTrue(torch.equal(m, (p > 0).float()))
        self.assertFalse(torch.equal(s, states))

    def test_draws_depend_on_seed_and_epoch_only_and_leave_the_global_generator_alone(self):
        x = torch.arange(fpx.FLAT_WIDTH).float().repeat(32, 1)
        y = torch.zeros(32, fpx.N_ACTIONS)
        before = torch.get_rng_state()
        draw = lambda seed, epoch: fpx.FactoryPermuter(seed, epoch, "cpu")(x, y, y)[0]  # noqa: E731
        self.assertTrue(torch.equal(draw(1, 2), draw(1, 2)))
        self.assertFalse(torch.equal(draw(1, 2), draw(1, 3)))
        self.assertFalse(torch.equal(draw(1, 2), draw(2, 2)))
        self.assertTrue(torch.equal(before, torch.get_rng_state()))

    def test_without_the_seed_field_nothing_is_built(self):
        self.assertIsNone(fpx.make_factory_permuter(types.SimpleNamespace(), 1, "cpu"))
        self.assertEqual(fpx.factory_permutation_manifest_fields(False), {})
        self.assertIsNone(fpx.factory_permutation_config_error(False, "2d"))
        self.assertIn("--permute-factories", fpx.factory_permutation_config_error(True, "2d"))


class SquaredPolicyCacheTests(unittest.TestCase):
    """`MOSAIC_POLICY_TARGET_SQUARED` darf nur einen alten Cache lesen, nie einen bauen."""

    def test_old_key_for_reading_and_refusal_for_building(self):
        from unittest import mock
        import corpus_dataset
        import file_cache_key
        key = lambda: corpus_dataset.window_cache_key("data", ["data/a.pkl"], encoder="2d").key  # noqa: E731
        with mock.patch.dict(os.environ):
            os.environ.pop("MOSAIC_POLICY_TARGET_SQUARED", None)
            now = key()
            file_cache_key.refuse_squared_policy_build("x")
            os.environ["MOSAIC_POLICY_TARGET_SQUARED"] = "1"
            self.assertNotEqual(now, key())
            with self.assertRaises(SystemExit):
                file_cache_key.refuse_squared_policy_build("x")

    def test_block_key_stays_readable_but_merging_is_refused(self):
        """Die Wertkopf-Stufen fragen nur, ob ein Datei-Block liegt; das darf nicht abbrechen (g4-b24, 2026-12-30)."""
        from unittest import mock
        import file_cache_key
        sys.path.insert(0, str(ROOT / "tools"))
        import build_cache_parallel
        with mock.patch.dict(os.environ, {"MOSAIC_POLICY_TARGET_SQUARED": "1"}):
            file_cache_key.per_file_cache_key("a.pkl", file_size=1, value_target_variant="nortv", encoder="2d",
                                              bootstrap_native=True)
            with self.assertRaises(SystemExit):
                build_cache_parallel.merge(["gibt_es_nicht.h5"], "ziel.h5")


if __name__ == "__main__":
    unittest.main()
