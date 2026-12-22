"""Waechter fuer das zurueckgebaute Tuerme-Netz (E3, 2026-12-20, `engine/py/retired_towers.py`):
entfernte Optionen (Kommandozeile und Rezept) und Tuerme-Checkpoints brechen mit Hinweis ab,
statt als `unrecognized arguments`, `unbekannter Schluessel` oder still als gemeinsames Netz.

Aufruf: python -X utf8 -m unittest tools.tests.test_retired_towers
"""
from __future__ import annotations

import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))

from retired_towers import (D3_MODULE_PREFIX, RETIRED_D3_OPTIONS,  # noqa: E402
                            RETIRED_G3_PLAN_T_OPTIONS, RETIRED_STEP10_OPTIONS,
                            RETIRED_TOWERS_OPTIONS, TOWERS_MARKER_KEY, retired_env_error,
                            retired_towers_checkpoint_error, retired_towers_option_error)
from tools.recipe_config import load_recipe  # noqa: E402

TOWERS_RECIPES = [f"entity_g2_b{n}" for n in (35, 42, 43, 44, 45, 46, 49, 51, 52, 65)]


class RetiredTowers(unittest.TestCase):
    def test_options_on_command_line(self):
        self.assertIsNone(retired_towers_option_error(["--name", "x", "--value-head-param", "logistic"]))
        for dest in RETIRED_TOWERS_OPTIONS:
            flag = "--" + dest.replace("_", "-")
            for argv in ([flag, "1"], [f"{flag}=1"]):
                err = retired_towers_option_error(argv)
                self.assertIn(dest, err or "")
                self.assertIn("zurueckgebaut", err)

    def test_old_recipes_are_rejected_and_live_ones_pass(self):
        for name in TOWERS_RECIPES:
            err = retired_towers_option_error(None, load_recipe(REPO / "models" / f"{name}.recipe.json"))
            self.assertIn("Tuerme-Netz zurueckgebaut", err or "", name)
        for name in ("entity_g3_train", "entity_g2_towers"):  # lebend; g2_towers = Rollengewichte
            self.assertIsNone(retired_towers_option_error(None, load_recipe(
                REPO / "models" / f"{name}.recipe.json")), name)

    def test_towers_checkpoint_is_refused(self):
        import torch
        from neural_net import build_model_from_checkpoint
        self.assertIsNone(retired_towers_checkpoint_error({"conv.embed.weight": 0}))
        state = {TOWERS_MARKER_KEY: torch.ones(1)}
        self.assertIn("Tuerme-Checkpoint", retired_towers_checkpoint_error(state) or "")
        with self.assertRaises(ValueError) as ctx:
            build_model_from_checkpoint({"model_state": state})
        self.assertIn("Tuerme-Checkpoint", str(ctx.exception))

    def test_g3_plan_t_options_on_command_line_and_in_recipe(self):
        # E7 (2026-12-21): Weight Decay und Form-Ziel aus der Suche, eigene Tabelle, eigener Hinweis.
        for dest in RETIRED_G3_PLAN_T_OPTIONS:
            flag = "--" + dest.replace("_", "-")
            for argv in ([flag, "0.3"], [f"{flag}=0.3"]):
                err = retired_towers_option_error(argv)
                self.assertIn(dest, err or "")
                self.assertIn("par.13a", err)
                self.assertNotIn("Tuerme-Netz", err)
            err = retired_towers_option_error(None, {"common": {}, "classes": {"p": {dest: 0.3}}})
            self.assertIn(dest, err or "")
        # beide Tabellen gleichzeitig: beide Hinweise
        err = retired_towers_option_error(["--weight-decay", "1e-4", "--towers-phase", "1"])
        self.assertIn("par.13a", err)
        self.assertIn("Tuerme-Netz zurueckgebaut", err)

    def test_d3_options_on_command_line_and_in_recipe(self):
        # E7 (2026-12-21): Tiling-Modul D3, dritte Tabelle, eigener Hinweis.
        self.assertEqual(RETIRED_D3_OPTIONS, ("tiling_module_stage", "tiling_module_spec"))
        for dest in RETIRED_D3_OPTIONS:
            flag = "--" + dest.replace("_", "-")
            for argv in ([flag, "1"], [f"{flag}=1"]):
                err = retired_towers_option_error(argv)
                self.assertIn(dest, err or "")
                self.assertIn("par.4i-h-5", err)
                self.assertNotIn("Tuerme-Netz", err)
                self.assertNotIn("par.13a", err)
            err = retired_towers_option_error(None, {"common": {}, "classes": {"p": {dest: 1}}})
            self.assertIn(dest, err or "")
        # D3 neben einer Tuerme-Option: beide Hinweise
        err = retired_towers_option_error(["--tiling-module-stage", "1", "--towers-phase", "1"])
        self.assertIn("par.4i-h-5", err)
        self.assertIn("Tuerme-Netz zurueckgebaut", err)

    def test_d3_combined_checkpoint_is_refused(self):
        import torch
        from neural_net import build_model_from_checkpoint
        state = {"conv.embed.weight": 0, D3_MODULE_PREFIX + "out.weight": torch.ones(1)}
        err = retired_towers_checkpoint_error(state)
        self.assertIn("D3-Gesamtnetz-Checkpoint", err or "")
        self.assertIn("par.4i-h-5", err)
        # Praefix muss am Anfang stehen: ein Schluessel, der nur "tiling_module" enthaelt, ist kein D3-Netz
        self.assertIsNone(retired_towers_checkpoint_error({"x.tiling_module.out.weight": 0}))
        with self.assertRaises(ValueError) as ctx:
            build_model_from_checkpoint({"model_state": state})
        self.assertIn("D3-Gesamtnetz-Checkpoint", str(ctx.exception))

    def test_step10_options_on_command_line_and_in_recipe(self):
        # Schritt 10, Rest (2026-12-21): conjunction_head und moon_target_source, vierte Tabelle.
        self.assertEqual(RETIRED_STEP10_OPTIONS, ("conjunction_head", "moon_target_source"))
        for dest in RETIRED_STEP10_OPTIONS:
            flag = "--" + dest.replace("_", "-")
            for argv in ([flag, "played"], [f"{flag}=played"]):
                err = retired_towers_option_error(argv)
                self.assertIn(dest, err or "")
                self.assertIn("Schritt 10", err)
                self.assertNotIn("Tuerme-Netz", err)
            err = retired_towers_option_error(None, {"common": {}, "classes": {"p": {dest: "label"}}})
            self.assertIn(dest, err or "", "auch der Default-Wert im Rezept bricht ab (Schluessel entfernt)")

    def test_retired_env_knobs_abort_when_set(self):
        # Ungesetzt, leer und `label` sind der Bestand und bleiben erlaubt.
        for env in ({}, {"MOSAIC_MOON_TARGET_SOURCE": ""}, {"MOSAIC_MOON_TARGET_SOURCE": "label"},
                    {"MOSAIC_MOON_TARGET_SOURCE": " Label "}, {"MOSAIC_MASK_DICE_TRIGGER": "0"},
                    {"MOSAIC_MASK_DICE_TRIGGER": ""}):
            self.assertIsNone(retired_env_error(env), env)
        for value in ("played", "unsinn"):
            err = retired_env_error({"MOSAIC_MOON_TARGET_SOURCE": value})
            self.assertIn("MOSAIC_MOON_TARGET_SOURCE", err or "", value)
            self.assertNotIn("MOSAIC_MASK_DICE_TRIGGER", err)
        err = retired_env_error({"MOSAIC_MASK_DICE_TRIGGER": "1"})
        self.assertIn("MOSAIC_MASK_DICE_TRIGGER", err or "")
        err = retired_env_error({"MOSAIC_MASK_DICE_TRIGGER": "1", "MOSAIC_MOON_TARGET_SOURCE": "played"})
        self.assertIn("MOSAIC_MASK_DICE_TRIGGER", err)
        self.assertIn("MOSAIC_MOON_TARGET_SOURCE", err)

    def test_train_and_cache_build_call_the_env_guard(self):
        self.assertIn("retired_env_error()", (REPO / "train.py").read_text(encoding="utf-8"))
        self.assertIn("retired_env_error()",
                      (REPO / "tools" / "build_cache_incremental.py").read_text(encoding="utf-8"))

    def test_train_and_export_use_the_checkpoint_guard(self):
        self.assertIn("retired_towers_checkpoint_error(_load_ckpt_state)",
                      (REPO / "train.py").read_text(encoding="utf-8"))
        self.assertIn("retired_towers_checkpoint_error(state)",
                      (REPO / "export_onnx.py").read_text(encoding="utf-8"))

    def test_train_checks_options_before_the_parser_runs(self):
        text = (REPO / "train.py").read_text(encoding="utf-8")
        self.assertLess(text.index("retired_towers_option_error(sys.argv"), text.index("args, _recipe_overrides = apply_to_parser("))


if __name__ == "__main__":
    unittest.main()
