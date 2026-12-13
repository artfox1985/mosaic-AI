# -*- coding: utf-8 -*-
"""Rezeptdatei in `train.py` (Klasse = Trainings-Arm; docs/working_rules.md
"Rezeptdatei statt langer Flag-Listen").

Gegen den ECHTEN Parser von train.py (per `ast` aus dem Quelltext,
`source_parser.py`; train.py selbst wird nicht importiert):

* das Rezept setzt die Werte (am Beispiel des v33-Arm-Rezepts aus
  tools/night_v33_b03_b04.sh, `train_arm`), die Klasse ueberschreibt `common`;
* ein unbekannter Schluessel bricht ab, `MOSAIC_MOON_TARGET_SOURCE` im env auch
  (train.py setzt die Variable selbst aus --moon-target-source);
* ohne Rezept ist das Parse-Ergebnis das bisherige;
* das Trainings-Manifest traegt `recipe` und `mosaic_env`;
* das Rezept-env greift VOR `import torch` und vor dem ersten Projekt-Import;
* Code-Review #23: der Ueberschreib-Waechter steht vor dem Datenaufbau und
  laesst --resume durch.
"""
from __future__ import annotations

import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(Path(__file__).resolve().parent))

from source_parser import module_literal, parser_from_main_block  # noqa: E402
from tools.recipe_config import (RecipeError, apply_recipe_env_from_argv,  # noqa: E402
                                 apply_to_parser, mosaic_env_snapshot)

TRAIN = REPO / "train.py"

# Das Arm-Rezept aus tools/night_v33_b03_b04.sh `train_arm` (bis auf die Laufteile).
V33_ARM_ARGV = ["--name", "v33-b03", "--load", "v32-b01_brierbest",
                "--file-list", "data/window_v33_b03_train.txt", "--cache-file", "data/.cache_x.h5",
                "--epochs", "12", "--lr", "5e-05", "--lr-schedule", "cosine", "--lr-t-max", "12",
                "--val-frac", "0.1", "--encoder", "2d", "--value-head", "wdl",
                "--value-target-variant", "nortv", "--value-target-lambda", "0.7",
                "--moon-loss-weight", "0.0",
                "--opp-points-head", "--destretch-a", "0.0051", "--destretch-b", "1.9269",
                "--select-by-brier", "--fast-loader", "--seed", "20260957"]

ARM_RECIPE = {
    "recipe_version": 1, "tool": "train",
    "description": "Test: v33-Arm-Rezept",
    "common": {"load": "v32-b01_brierbest", "epochs": 12, "lr": 5e-05, "lr_schedule": "cosine",
               "lr_t_max": 12, "encoder": "2d", "value_head": "wdl",
               "value_target_variant": "nortv", "value_target_lambda": 0.7,
               "moon_loss_weight": 0.0,
               "opp_points_head": True, "destretch_a": 0.0051, "destretch_b": 1.9269,
               "select_by_brier": True, "fast_loader": True, "seed": 20260957},
    "env": {"MOSAIC_FEATURES_FROM_RUST": "1"},
    "classes": {
        "b03": {"name": "v33-b03", "file_list": "data/window_v33_b03_train.txt",
                "cache_file": "data/.cache_x.h5", "val_frac": 0.1},
        "b04": {"name": "v33-b04", "file_list": "data/window_v33_b04_train.txt",
                "cache_file": "data/.cache_y.h5", "val_frac": 0.2},
    },
}


def fresh_parser():
    # `--value-head` nimmt choices=list(VALUE_HEAD_VARIANTS) aus neural_net
    # (importiert torch) -- der Wert steht dort als Literal und wird gelesen.
    return parser_from_main_block(TRAIN, extra_names={
        "VALUE_HEAD_VARIANTS": module_literal(REPO / "engine" / "py" / "neural_net.py",
                                              "VALUE_HEAD_VARIANTS")})


def write_recipe(directory: Path, content: dict) -> Path:
    path = directory / "arm.recipe.json"
    path.write_text(json.dumps(content), encoding="utf-8")
    return path


class RecipeSetsValues(unittest.TestCase):
    def test_arm_recipe_reproduces_the_v33_command_line(self):
        plain = vars(fresh_parser().parse_args(V33_ARM_ARGV))
        with tempfile.TemporaryDirectory() as d:
            path = write_recipe(Path(d), ARM_RECIPE)
            ns, overrides = apply_to_parser(fresh_parser(), ["--recipe", str(path), "--class", "b03"],
                                            str(path), "b03", tool="train")
        via = vars(ns)
        self.assertEqual(overrides, {})
        self.assertEqual({k: via[k] for k in plain}, plain)

    def test_class_overrides_common(self):
        with tempfile.TemporaryDirectory() as d:
            path = write_recipe(Path(d), ARM_RECIPE)
            ns, _ = apply_to_parser(fresh_parser(), ["--recipe", str(path), "--class", "b04"],
                                    str(path), "b04", tool="train")
        self.assertEqual((ns.name, ns.val_frac), ("v33-b04", 0.2))
        self.assertEqual(ns.lr, 5e-05)


class RecipeRejects(unittest.TestCase):
    def test_unknown_key_aborts(self):
        bad = json.loads(json.dumps(ARM_RECIPE))
        bad["common"]["epoch"] = 12
        with tempfile.TemporaryDirectory() as d:
            path = write_recipe(Path(d), bad)
            with self.assertRaises(RecipeError) as ctx:
                apply_to_parser(fresh_parser(), ["--recipe", str(path), "--class", "b03"],
                                str(path), "b03", tool="train")
        self.assertIn("'epoch'", str(ctx.exception))

    def test_self_play_recipe_is_refused(self):
        with self.assertRaises(RecipeError):
            apply_to_parser(fresh_parser(), None, str(REPO / "models" / "v34.recipe.json"),
                            "policy", tool="train")

    def test_moon_target_source_env_is_reserved(self):
        reserved_map = module_literal(TRAIN, "RECIPE_RESERVED_ENV")
        self.assertEqual(reserved_map, {"MOSAIC_MOON_TARGET_SOURCE": "moon_target_source"})
        bad = json.loads(json.dumps(ARM_RECIPE))
        bad["env"]["MOSAIC_MOON_TARGET_SOURCE"] = "played"
        with tempfile.TemporaryDirectory() as d:
            path = write_recipe(Path(d), bad)
            env = {}
            with self.assertRaises(RecipeError):
                apply_recipe_env_from_argv(["--recipe", str(path), "--class", "b03"], tool="train",
                                           reserved={k: v for k, v in reserved_map.items()},
                                           environ=env)
        self.assertEqual(env, {})

    def test_train_sets_the_reserved_variable_itself(self):
        text = TRAIN.read_text(encoding="utf-8")
        self.assertIn('os.environ["MOSAIC_MOON_TARGET_SOURCE"] = args.moon_target_source', text)


class G2B31AndTowerRecipes(unittest.TestCase):
    """Die Rezepte von g2-b31 und der Tuerme (g2-b32/g2-b33/g2-b35-Kandidaten,
    PREREG_entity_g2_window.md) parsen gegen den echten Parser, ohne zu trainieren, und tragen
    die Werte von g2-b25 (lambda 0,3 je Runde, q 0,25: Trainings-Manifest von g2-b25sN) plus
    genau die Rollengewichte bzw. die Einheit der Klasse."""

    B25 = REPO / "models" / "entity_g2_b25.recipe.json"
    B31 = REPO / "models" / "entity_g2_b31.recipe.json"
    TOWERS = REPO / "models" / "entity_g2_towers.recipe.json"
    # Klasse -> (policy_weight, value_weight, points_weight, opp_points_weight, Einheit)
    EXPECT = {
        "actor": (1.0, 0.0, 0.0, 0.0, "row"),
        "critic_row": (0.0, None, None, None, "row"),
        "critic_game": (0.0, None, None, None, "game"),
        "actor_points": (1.0, 0.0, None, 0.0, "row"),
        "critic_no_opp_row": (0.0, None, None, 0.0, "row"),
        "critic_no_opp_game": (0.0, None, None, 0.0, "game"),
    }
    # Felder, in denen sich die Arme von g2-b25 unterscheiden duerfen.
    ARM_KEYS = {"policy_weight", "value_weight", "points_weight", "opp_points_weight",
                "margin_value_subsample_unit", "name", "seed", "recipe", "recipe_class"}

    def _parse(self, path, cls, name):
        argv = ["--recipe", str(path), "--class", cls, "--name", name, "--seed", "1"]
        ns, overrides = apply_to_parser(fresh_parser(), argv, str(path), cls, tool="train")
        self.assertEqual(overrides, {})
        return vars(ns)

    def test_b31_is_b25_plus_game_unit(self):
        b25 = self._parse(self.B25, "base", "g2-b25s1_p")
        b31 = self._parse(self.B31, "base", "g2-b31s1_p")
        self.assertEqual(b31["margin_value_subsample_unit"], "game")
        self.assertEqual(b31["margin_value_subsample_q"], 0.25)
        self.assertEqual(b31["value_target_lambda_by_round"], "0.3,0.3,0.3,0.3,0.3")
        diff = {k for k in b25 if b25[k] != b31[k]} - self.ARM_KEYS
        self.assertEqual(diff, set())

    def test_tower_classes_parse_with_role_weights(self):
        b25 = self._parse(self.B25, "base", "g2-b25s1_p")
        for cls, (pw, vw, ptw, ow, unit) in self.EXPECT.items():
            ns = self._parse(self.TOWERS, cls, "g2-bxxs1_p")
            self.assertEqual((ns["policy_weight"], ns["value_weight"], ns["points_weight"],
                              ns["opp_points_weight"], ns["margin_value_subsample_unit"]),
                             (pw, vw, ptw, ow, unit), cls)
            diff = {k for k in b25 if b25[k] != ns[k]} - self.ARM_KEYS
            self.assertEqual(diff, set(), cls)

    def test_tower_classes_pass_role_weight_check(self):
        """Jede Klasse besteht train.role_weights_error mit den wirksamen Gewichten (config.py
        fuer ungesetzte value/points); Quelltextnah gelesen, train.py wird nicht importiert."""
        cfg = (REPO / "config.py").read_text(encoding="utf-8")
        import re
        vw0 = float(re.search(r"^VALUE_WEIGHT\s*=\s*([0-9.]+)", cfg, re.M).group(1))
        pw0 = float(re.search(r"^POINTS_WEIGHT\s*=\s*([0-9.]+)", cfg, re.M).group(1))
        for cls, (pw, vw, ptw, ow, _unit) in self.EXPECT.items():
            vw_eff = vw0 if vw is None else vw
            ptw_eff = pw0 if ptw is None else ptw
            opp_eff = ptw_eff if ow is None else ow
            self.assertFalse(pw == 0.0 and vw_eff == 0.0 and ptw_eff == 0.0 and opp_eff == 0.0, cls)
            self.assertGreaterEqual(min(pw, vw_eff, ptw_eff, opp_eff), 0.0, cls)


class G2B35Recipe(unittest.TestCase):
    """g2-b35 (PREREG_entity_shared_base_towers.md par.3): die drei Klassen parsen gegen den
    echten Parser und weichen von g2-b25 (Klasse base) nur in den Feldern der Bauform und der
    Phase ab; die Umgebung ist die von g2-b25."""

    B25 = REPO / "models" / "entity_g2_b25.recipe.json"
    B35 = REPO / "models" / "entity_g2_b35.recipe.json"
    COMMON_ARM = {"entity_architecture", "towers_phase", "opp_points_head", "select_by_brier",
                  "name", "seed", "recipe", "recipe_class"}
    PHASE1_KEYS = COMMON_ARM | {"value_weight"}
    PHASE2_KEYS = COMMON_ARM | {"policy_weight", "points_weight", "margin_value_subsample_unit", "load"}
    _parse = G2B31AndTowerRecipes._parse

    def test_phase1_is_b25_with_value_weight_zero(self):
        b25 = self._parse(self.B25, "base", "g2-b25s1_p")
        ns = self._parse(self.B35, "phase1", "g2-b35s1_p1")
        self.assertEqual((ns["entity_architecture"], ns["towers_phase"], ns["value_weight"], ns["load"]),
                         ("towers", 1, 0.0, "g1-b58"))
        self.assertFalse(ns["opp_points_head"])
        self.assertFalse(ns["select_by_brier"])
        diff = {k for k in b25 if b25[k] != ns[k]} - self.PHASE1_KEYS
        self.assertEqual(diff, set())

    def test_phase2_classes_freeze_policy_and_points(self):
        b25 = self._parse(self.B25, "base", "g2-b25s1_p")
        for cls, unit in (("phase2_row", "row"), ("phase2_game", "game")):
            ns = self._parse(self.B35, cls, "g2-b35s1_p2" + unit)
            self.assertEqual((ns["entity_architecture"], ns["towers_phase"], ns["policy_weight"],
                              ns["points_weight"], ns["margin_value_subsample_unit"]),
                             ("towers", 2, 0.0, 0.0, unit), cls)
            # Wertgewicht ungesetzt = config.py (VALUE_WEIGHT > 0, towers_config_error verlangt > 0).
            self.assertIsNone(ns["value_weight"], cls)
            # --load kommt auf der Kommandozeile (gewaehlte Phase-1-Epoche), nicht aus dem Rezept.
            self.assertIsNone(ns["load"], cls)
            self.assertTrue(ns["select_by_brier"], cls)
            diff = {k for k in b25 if b25[k] != ns[k]} - self.PHASE2_KEYS
            self.assertEqual(diff, set(), cls)

    def test_env_equals_b25(self):
        b25 = json.loads(self.B25.read_text(encoding="utf-8"))
        b35 = json.loads(self.B35.read_text(encoding="utf-8"))
        self.assertEqual(b35["env"], b25["env"])
        self.assertEqual(set(b35["classes"]), {"phase1", "phase2_row", "phase2_game", "phase2_cold512",
                                               "phase2_w256", "phase2_w128",
                                               # Folgearme par.5b (g2-b11, g2-b12, g2-b39, Kendall)
                                               "phase2_b11", "phase1_b12", "phase1_b39",
                                               "phase1_b39_fixed", "phase1_kendall", "phase2_row_b39",
                                               # Ziel-Arme par.5d (g2-b48, g2-b47)
                                               "phase2_b48a", "phase2_b48b",
                                               "phase2_b47a", "phase2_b47b", "phase2_b47c",
                                               "phase2_b47d"})

    def test_followup_classes_change_exactly_their_point(self):
        """par.5b: jede Folgeklasse weicht von ihrer Bezugsklasse nur in den Feldern ihres Arms ab
        (Bezug g2-b11: phase2_cold512 = g2-b36; g2-b12/g2-b39/Kendall: phase1; g2-b39 Phase 2:
        phase2_row)."""
        meta = {"name", "recipe_class"}
        cases = (("phase2_b11", "phase2_cold512", "g2-b11s1", {"towers_value_head_hidden": 32}),
                 ("phase1_b12", "phase1", "g2-b12s1_p1", {"points_weight": 0.0}),
                 ("phase1_b39", "phase1", "g2-b39s1_p1",
                  {"opp_points_head": True, "loss_weighting": "uncertainty_heads"}),
                 ("phase1_b39_fixed", "phase1", "g2-b39s1_p1", {"opp_points_head": True}),
                 ("phase1_kendall", "phase1", "g2-bxxs1_p1", {"loss_weighting": "uncertainty_heads"}),
                 ("phase2_row_b39", "phase2_row", "g2-b39s1_p2row", {"opp_points_head": True}),
                 # g2-b47 (par.5d): Bezug g2-b38 (phase2_w128, 128 kalt), nur das weiche Form-Ziel.
                 ("phase2_b47a", "phase2_w128", "g2-b47as1", {"margin_form_sigma": 1.0}),
                 ("phase2_b47b", "phase2_w128", "g2-b47bs1", {"margin_form_sigma": 3.0}),
                 ("phase2_b47c", "phase2_w128", "g2-b47cs1",
                  {"margin_form_sigma_by_round": "2.04,1.96,1.80,1.49,0.94"}),
                 ("phase2_b47d", "phase2_w128", "g2-b47ds1",
                  {"margin_form_sigma_by_round": "5.10,4.91,4.51,3.73,2.35"}))
        for cls, ref_cls, name, want in cases:
            ref = self._parse(self.B35, ref_cls, "ref")
            ns = self._parse(self.B35, cls, name)
            diff = {k for k in ref if ref[k] != ns[k]} - meta
            self.assertEqual(diff, set(want), cls)
            for k, v in want.items():
                self.assertEqual(ns[k], v, (cls, k))
        # Bestandsklassen tragen die neuen Knoepfe auf Default.
        for cls in ("phase1", "phase2_row", "phase2_game", "phase2_cold512", "phase2_w256", "phase2_w128"):
            ns = self._parse(self.B35, cls, "g2-b35s1_x")
            self.assertEqual((ns["towers_value_head_hidden"], ns["opp_points_head"], ns["loss_weighting"],
                              ns["margin_form_sigma"], ns["margin_form_sigma_by_round"]),
                             (None, False, "fixed", None, None), cls)

    @unittest.skipUnless((REPO / "tools" / "chains" / "entity_g2_b35.ps1").exists(),
                         "Kette beim Wechsel g2 -> g3 geloescht (Commit 3e87761b)")
    def test_chain_maps_arms_to_existing_classes(self):
        """tools/chains/entity_g2_b35.ps1: jede Rezeptklasse, die die Kette nennt, steht im Rezept;
        die Arme b35..b38 behalten ihre Klassen."""
        import re
        chain = (REPO / "tools" / "chains" / "entity_g2_b35.ps1").read_text(encoding="utf-8")
        classes = set(json.loads(self.B35.read_text(encoding="utf-8"))["classes"])
        named = set(re.findall(r'"b\d\d[a-z]?"\s*=\s*"([a-z0-9_]+)"', chain))
        self.assertTrue(named)
        self.assertEqual(named - classes, set())
        for snippet in ('"b36" = "phase2_cold512"; "b37" = "phase2_w256"; "b38" = "phase2_w128"',
                        '"b47a" = "phase2_b47a"; "b47b" = "phase2_b47b"; "b47c" = "phase2_b47c"; '
                        '"b47d" = "phase2_b47d"',
                        '"b11" = "phase2_b11"', '"b12" = "phase1_b12"; "b39" = "phase1_b39"',
                        '"b12" = "phase2_row"; "b39" = "phase2_row_b39"',
                        '$p2Class = "phase2_$Mask"', '$p1Class = "phase1"'):
            self.assertIn(snippet, chain)

    def test_width_classes_are_phase2_row_plus_cold_width(self):
        """par.5b (g2-b36/b37/b38): wie phase2_row, dazu Breite der Wert-Fusion und Kaltstart."""
        row = self._parse(self.B35, "phase2_row", "g2-b35s1_p2row")
        self.assertEqual((row["towers_value_width"], row["towers_value_init"]), (None, "copy"))
        for cls, width, name in (("phase2_cold512", 512, "g2-b36s1"), ("phase2_w256", 256, "g2-b37s1"),
                                 ("phase2_w128", 128, "g2-b38s1")):
            ns = self._parse(self.B35, cls, name)
            self.assertEqual((ns["towers_value_width"], ns["towers_value_init"]), (width, "cold"), cls)
            diff = {k for k in row if row[k] != ns[k]}
            self.assertEqual(diff, {"towers_value_width", "towers_value_init", "name", "recipe_class"}, cls)


class WithoutRecipeUnchanged(unittest.TestCase):
    def test_parse_equals_plain_parse_args(self):
        plain = vars(fresh_parser().parse_args(V33_ARM_ARGV))
        ns, overrides = apply_to_parser(fresh_parser(), V33_ARM_ARGV, None, None, tool="train")
        via = vars(ns)
        self.assertEqual(overrides, {})
        self.assertEqual({k: via[k] for k in plain}, plain)
        self.assertEqual(set(via) - set(plain), {"recipe", "recipe_class"})
        self.assertIs(via["overwrite_model"], False)


class ManifestCarriesRecipe(unittest.TestCase):
    def _write(self, recipe_block):
        import train_manifest as tm
        with tempfile.TemporaryDirectory() as d, \
                mock.patch.object(tm, "MODELS_DIR", Path(d)), \
                mock.patch.object(tm, "_git_commit_hash", lambda: "abc"), \
                mock.patch.object(tm, "_git_is_dirty", lambda: False), \
                mock.patch.object(tm, "_engine_config", lambda: {}):
            tm.write_train_manifest("vtest", {"name": "vtest"}, [], "20260927_000000",
                                    policy_carriers=None, recipe=recipe_block)
            return json.loads((Path(d) / "manifest_train_vtest_20260927_000000.json")
                              .read_text(encoding="utf-8"))

    def test_without_recipe(self):
        manifest = self._write(None)
        old = {"version", "run_timestamp", "cli_args", "git_commit", "git_dirty", "engine_config",
               "python_constants", "corpus_composition", "policy_carriers"}
        self.assertTrue(old <= set(manifest))
        self.assertEqual(set(manifest) - old, {"recipe", "mosaic_env"})
        self.assertIsNone(manifest["recipe"])
        self.assertEqual(manifest["mosaic_env"], mosaic_env_snapshot())

    def test_with_recipe_block(self):
        block = {"path": "x.recipe.json", "sha256": "0" * 64, "class": "b03",
                 "content": ARM_RECIPE, "overrides": {}, "mosaic_env": {}}
        manifest = self._write(block)
        self.assertEqual(manifest["recipe"], block)


class Ordering(unittest.TestCase):
    def setUp(self):
        self.text = TRAIN.read_text(encoding="utf-8")

    def test_recipe_env_is_applied_before_imports_that_read_it(self):
        applied = self.text.index("_RECIPE_PRE = apply_recipe_env_from_argv(")
        for marker in ("\nimport torch", "\nfrom weight_average import","\nfrom config import",
                       "\nfrom train_manifest import", "\nfrom corpus_dataset import",
                       "\nfrom neural_net import"):
            self.assertLess(applied, self.text.index(marker),
                            f"Rezept-env muss VOR `{marker.strip()}` stehen")

    def test_single_extra_parser_step(self):
        """Nur EIN zusaetzlicher Schritt: kein zweites parse_args im __main__-Block."""
        main = self.text[self.text.index('\nif __name__ == "__main__":\n    parser'):]
        self.assertNotIn("parser.parse_args(", main)
        self.assertEqual(main.count("apply_to_parser("), 1)

    def test_overwrite_guard_precedes_data_loading_and_spares_resume(self):
        body = self.text[self.text.index("\ndef train("):]
        guard = body.index("if not resume and not overwrite_model:")
        self.assertLess(guard, body.index("all_files"))
        self.assertLess(guard, body.index("write_train_manifest("))

    def test_result_checkpoints_are_written_atomically(self):
        """Code-Review #23: final, _best, _brierbest und _avg (par.16) nur ueber save_checkpoint_atomic."""
        body = self.text[self.text.index("\ndef train("):]
        # final, _best, _brierbest, _avg (par.16), _ep<k> (--save-epoch-models),
        # _e1pNN (--first-epoch-snapshots, g2-b42)
        self.assertEqual(body.count("save_checkpoint_atomic("), 6)
        for name in ("checkpoint, save_path", "best_checkpoint, best_save_path",
                     "bb_checkpoint, bb_save_path"):
            self.assertNotIn(f"torch.save({name.split(',')[0]}, str(", body)
            self.assertIn(f"save_checkpoint_atomic({name})", body)


if __name__ == "__main__":
    unittest.main()
