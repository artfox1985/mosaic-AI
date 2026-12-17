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
