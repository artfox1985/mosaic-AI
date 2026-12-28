"""Waechter fuer `champion_gui_spec.py` (Promotion g3-b18s2): Spec-Fundort mit Export-Endung,
Seiten-Felder gegen `spec_env.UNMAPPED_ON_PURPOSE`, 2D-Specs bleiben auf dem Env-Weg."""
import json
import pathlib
import sys
import tempfile
import unittest

_ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "tools"))

import champion_gui_spec as cgs  # noqa: E402
import spec_env  # noqa: E402


class SideFieldsTest(unittest.TestCase):
    def test_every_side_field_of_spec_env_is_listed(self):
        side = {k for k, why in spec_env.UNMAPPED_ON_PURPOSE.items() if why.startswith("Seiten-Feld")}
        self.assertEqual(side - set(cgs.SIDE_FIELDS), set(), "Seiten-Feld ohne Eintrag in SIDE_FIELDS")

    def test_side_fields_are_known_to_spec_env(self):
        for k in cgs.SIDE_FIELDS:
            self.assertIn(k, spec_env.UNMAPPED_ON_PURPOSE, k)

    def test_2d_champion_spec_stays_on_env_path(self):
        spec = json.loads((_ROOT / "models/frozen_champions/v35-b16/spec.json").read_text(encoding="utf-8"))
        self.assertFalse(cgs.needs_side_spec(spec))
        env = {}
        self.assertEqual(cgs.apply_entity_runtime_env(spec, env), [])
        self.assertEqual(env, {})

    def test_entity_spec_needs_side_spec_and_sets_native(self):
        spec = {"tiling_value_select": 1, "node_kind_net_sims": {"main": 565}}
        self.assertTrue(cgs.needs_side_spec(spec))
        env = {}
        self.assertEqual(cgs.apply_entity_runtime_env(spec, env), ["MOSAIC_ENTITY_NATIVE=1"])
        self.assertEqual(env["MOSAIC_ENTITY_NATIVE"], "1")
        env = {"MOSAIC_ENTITY_NATIVE": "0"}
        self.assertEqual(cgs.apply_entity_runtime_env(spec, env), [], "explizite Umgebung gewinnt")
        self.assertEqual(env["MOSAIC_ENTITY_NATIVE"], "0")

    def test_unwired_fields_are_reported_only_when_on(self):
        self.assertEqual(cgs.unwired_in_gui({"tiling_policy": 0, "tiling_search_sims": 0}), [])
        self.assertEqual(len(cgs.unwired_in_gui({"tiling_policy": 1, "tiling_search_sims": 8,
                                                 "round5_tiling_enumeration": 1})), 3)


class FindSpecTest(unittest.TestCase):
    def test_name_candidates(self):
        self.assertEqual(cgs.name_candidates("g3-b18s2_leafeu"), ["g3-b18s2_leafeu", "g3-b18s2"])
        self.assertEqual(cgs.name_candidates("v35-b16_brierbest"), ["v35-b16_brierbest", "v35-b16"])
        self.assertEqual(cgs.name_candidates("v34-b01"), ["v34-b01"])

    def test_finds_spec_without_export_suffix_and_frozen_artifact(self):
        with tempfile.TemporaryDirectory() as d:
            models = pathlib.Path(d)
            self.assertIsNone(cgs.find_champion_spec(models, "g3-b18s2_leafeu"))
            (models / "frozen_champions" / "g3-b18s2").mkdir(parents=True)
            frozen = models / "frozen_champions" / "g3-b18s2" / "spec.json"
            frozen.write_text("{}", encoding="utf-8")
            self.assertEqual(cgs.find_champion_spec(models, "g3-b18s2_leafeu"), frozen)
            direct = models / "g3-b18s2.spec.json"
            direct.write_text("{}", encoding="utf-8")
            self.assertEqual(cgs.find_champion_spec(models, "g3-b18s2_leafeu"), direct, "models/ vor Artefakt")

    def test_real_entity_spec_is_found_and_has_side_fields(self):
        p = cgs.find_champion_spec(_ROOT / "models", "g3-b18s2_leafeu")
        if p is None:
            self.skipTest("models/g3-b18s2.spec.json nicht im Arbeitsbaum")
        spec = json.loads(p.read_text(encoding="utf-8"))
        self.assertTrue(cgs.needs_side_spec(spec))
        self.assertEqual(cgs.unwired_in_gui(spec), [], "g3-b18s2 traegt kein nicht verdrahtetes Feld")


class ArenaSimsTest(unittest.TestCase):
    """Sims je Knotenart wie `sim_budget.rs::round_adjusted_base_sims`."""

    SPEC = {"node_kind_net_sims": {"main": 565, "rotation": 64, "moon_order": 96, "stack_sub": 200, "slot_only": 401},
            "r5_net_sims": 402, "r5_net_solver": 0}

    def sims(self, spec=None, rnd=1, phase="drafting", **state):
        return cgs.arena_sims({"phase": phase, "round": rnd, **state}, self.SPEC if spec is None else spec, 400)

    def test_each_node_kind(self):
        dome, peek, stone = {"type": "dome_display"}, {"type": "dome_stack_peek"}, {"type": "stone"}
        self.assertEqual(self.sims(valid_moves=[stone, dome]), 565)
        self.assertEqual(self.sims(valid_moves=[dome, peek]), 565)
        self.assertEqual(self.sims(valid_moves=[dome, dome]), 401)
        self.assertEqual(self.sims(valid_moves=[peek], pending_stack_draw=[{"id": 1}]), 200)
        self.assertEqual(self.sims(valid_moves=[stone], pending_stage={"dome_choice": {"x": 1}}), 64)
        self.assertEqual(self.sims(valid_moves=[], pending_stage={"moon_order": {"x": 1}}), 96)
        self.assertEqual(self.sims(valid_moves=[], pending_stage={"return_order": {"x": 1}}), 200)

    def test_round_five_other_phase_and_plain_spec(self):
        self.assertEqual(self.sims(rnd=5), 402)
        self.assertEqual(self.sims(phase="tiling"), 400)
        self.assertEqual(self.sims(spec={}), 400)
        self.assertEqual(self.sims(spec={}, rnd=5), 400)
        self.assertEqual(cgs.arena_start_sims(self.SPEC, 400), 565)
        self.assertEqual(cgs.arena_start_sims({}, 400), 400)

    def test_round_factor_and_round_sims(self):
        deep = {**self.SPEC, "round_sims_factor": [4, 3, 1, 1]}
        stone = {"valid_moves": [{"type": "stone"}]}
        self.assertEqual([self.sims(spec=deep, rnd=r, **stone) for r in range(1, 6)], [2260, 1695, 565, 565, 402])
        self.assertEqual(cgs.arena_start_sims(deep, 400), 2260)
        self.assertEqual(self.sims(spec=deep, phase="tiling"), 400)
        per_round = {"round_net_sims": [100, 200, 300, 500], "round_sims_factor": [2, 1, 1, 1]}
        self.assertEqual([self.sims(spec=per_round, rnd=r, **stone) for r in range(1, 5)], [200, 200, 300, 500])
        self.assertEqual(cgs.arena_start_sims(per_round, 400), 200)


class PlattDumpTest(unittest.TestCase):
    def test_fit_recovers_calibrated_and_overconfident_curves(self):
        import numpy as np
        import platt_fit_dump as pf
        rng = np.random.default_rng(3)
        z = rng.normal(0, 1.5, 4000)
        p = 1 / (1 + np.exp(-z))
        y = (rng.random(4000) < 1 / (1 + np.exp(-0.5 * z))).astype(float)  # wahre Steigung 0,5
        dump = {"p_win": p, "outcome": y, "round": np.full(4000, 2), "mask_vw": np.ones(4000)}
        res = pf.fit_dump(dump, ("p_win", "value_eu"), {1, 2, 3, 4})
        self.assertNotIn("value_eu", res)
        self.assertAlmostEqual(res["p_win"]["pooled"]["B"], 0.5, delta=0.1)
        self.assertEqual(list(res["p_win"]["by_round"]), ["2"])
        none = pf.fit_dump(dump, ("p_win",), {5})
        self.assertEqual(none, {})


if __name__ == "__main__":
    unittest.main()
