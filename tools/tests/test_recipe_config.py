# -*- coding: utf-8 -*-
"""Rezeptdatei-Helfer `tools/recipe_config.py` (Regel "Rezeptdatei statt langer
Flag-Listen", docs/working_rules.md, Nutzer 2026-09-26).

Die tragenden Zusagen des Helfers, je eine Testgruppe:

* ein unbekannter Schluessel bricht ab und nennt den naechstliegenden Namen
  (ein Tippfehler darf nicht still zum Default werden);
* die Klasse ueberschreibt `common`, fuer Argumente wie fuer `env`;
* ein explizites Kommandozeilen-Flag, das einen Rezeptwert ueberschreibt,
  wird als `overrides` gemeldet -- auch wenn es denselben Wert wiederholt;
* Schalter (store_true/false) und Typen werden gegen den Parser geprueft;
* `env` setzt nur `MOSAIC_*` und bricht bei einer Doppelquelle ab, ohne
  irgendetwas zu setzen;
* der Manifest-Block traegt sha256 der Datei und alle `MOSAIC_*`;
* der Engine-Waechter findet Abweichungen und fehlende Schluessel.

Gearbeitet wird mit einem Mini-Parser, der die Bauformen der echten Werkzeuge
nachstellt (Pflicht-Flag mit choices, zwei Flags auf einem dest), nicht mit
den Werkzeugen selbst. Nur Standardbibliothek, kein Wheel, kein torch;
`os.environ` wird NICHT beruehrt (alle Env-Tests laufen ueber `environ=`).
"""
from __future__ import annotations

import argparse
import contextlib
import hashlib
import io
import json
import pathlib
import sys
import tempfile
import unittest

_TOOLS = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(_TOOLS))

from recipe_config import (  # noqa: E402
    Recipe,
    RecipeError,
    apply_env,
    apply_recipe_env_from_argv,
    apply_to_parser,
    check_engine_config,
    expected_engine_config,
    load_recipe,
    manifest_block,
    mosaic_env_snapshot,
    resolve,
)


def make_parser() -> argparse.ArgumentParser:
    """Mini-Parser mit den Bauformen der Zielwerkzeuge: Pflicht-Flag mit
    choices (self_play `--mode`), int/float mit Default, float mit Default
    None (`--pcr-full-prob`), store_true, zwei Flags auf EINEM dest
    (paired_gating `--promote-winner`/`--no-promote-winner`), eine Liste und
    eine append-Aktion (nicht rezeptfaehig)."""
    parser = argparse.ArgumentParser(prog="mini")
    parser.add_argument("--mode", type=str, required=True, choices=["mcts", "network"])
    parser.add_argument("--games", type=int, default=100)
    parser.add_argument("--sims", type=int, default=100)
    parser.add_argument("--c-puct", dest="c_puct", type=float, default=1.5)
    parser.add_argument("--pcr-full-prob", dest="pcr_full_prob", type=float, default=None)
    parser.add_argument("--value-only", dest="value_only", action="store_true")
    parser.add_argument("--no-root-noise", action="store_true")
    parser.add_argument("--spec", type=str, default=None)
    parser.add_argument("--promote-winner", dest="promote_winner", action="store_true",
                        default=True)
    parser.add_argument("--no-promote-winner", dest="promote_winner", action="store_false")
    parser.add_argument("--profile", type=float, nargs="+", default=None)
    parser.add_argument("--tags", action="append", default=None)
    return parser


BASE_RECIPE = {
    "recipe_version": 1,
    "tool": "mini",
    "description": "Testrezept",
    "common": {"mode": "network", "games": 4000, "sims": 100},
    "env": {"MOSAIC_STACK_DRAW_RESEARCH": "1", "MOSAIC_RETURN_ORDER_MODE": "0"},
    "classes": {
        "policy": {"c_puct": 2.0, "env": {"MOSAIC_RETURN_ORDER_MODE": "1"}},
        "value": {"value_only": True, "sims": 50, "description": "Schwarm"},
    },
}


def base_content(**changes) -> dict:
    """Tiefe Kopie von BASE_RECIPE; `common_extra` wird in `common` gemischt,
    alle anderen Schluessel ersetzen die oberste Ebene."""
    content = json.loads(json.dumps(BASE_RECIPE))
    extra = changes.pop("common_extra", None)
    if extra:
        content["common"].update(extra)
    content.update(changes)
    return content


def quiet_parse_failure(test: unittest.TestCase, call) -> None:
    """argparse meldet Fehler per SystemExit und schreibt auf stderr --
    beides abfangen, damit die Testausgabe sauber bleibt."""
    with contextlib.redirect_stderr(io.StringIO()):
        with test.assertRaises(SystemExit):
            call()


class RecipeFileCase(unittest.TestCase):
    """Basis: Rezepte liegen in einem temporaeren Verzeichnis."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = pathlib.Path(tmp.name)

    def write(self, content, name: str = "r.recipe.json") -> pathlib.Path:
        path = self.dir / name
        text = content if isinstance(content, str) else json.dumps(content, indent=1)
        path.write_text(text, encoding="utf-8")
        return path

    def load(self, content=None, name: str = "r.recipe.json") -> Recipe:
        return load_recipe(self.write(base_content() if content is None else content, name))


class LoadRecipe(RecipeFileCase):
    def test_sha256_is_over_the_file_bytes(self):
        path = self.write(base_content())
        recipe = load_recipe(path)
        self.assertEqual(recipe.sha256, hashlib.sha256(path.read_bytes()).hexdigest())
        self.assertEqual(recipe.path, str(path))
        self.assertEqual(dict(recipe), BASE_RECIPE)

    def load_rejections(self):
        """(Fall, Rezeptinhalt oder Rohtext, Teilstrings der Fehlermeldung)."""
        no_tool = base_content()
        del no_tool["tool"]
        misspelled = base_content()
        misspelled["comon"] = {"games": 1}
        # Ohne den Haken gewinnt in json.loads still die zweite Zeile.
        duplicate = ('{"recipe_version": 1, "tool": "mini", '
                     '"common": {"games": 1, "games": 2}}')
        return [
            ("wrong_version", base_content(recipe_version=2), ["recipe_version"]),
            ("missing_tool", no_tool, []),
            ("unknown_section_with_suggestion", misspelled, ["comon", "common"]),
            ("duplicate_key", duplicate, ["games"]),
            ("env_name_without_prefix", base_content(env={"PATH": "x"}), ["PATH"]),
            ("env_bool", base_content(env={"MOSAIC_X": True}), []),
            ("env_variable_in_argument_section",
             base_content(common_extra={"MOSAIC_X": "1"}), ["env"]),
            ("reserved_dest", base_content(common_extra={"recipe": "other.json"}), []),
            ("empty_classes_section", base_content(classes={}), []),
        ]

    def test_load_rejections(self):
        for case, content, fragments in self.load_rejections():
            with self.subTest(case=case):
                with self.assertRaises(RecipeError) as ctx:
                    self.load(content)
                for fragment in fragments:
                    self.assertIn(fragment, str(ctx.exception))

    def test_byte_order_mark_is_tolerated(self):
        path = self.dir / "bom.recipe.json"
        raw = b"\xef\xbb\xbf" + json.dumps(base_content()).encode("utf-8")
        path.write_bytes(raw)
        recipe = load_recipe(path)
        self.assertEqual(recipe.sha256, hashlib.sha256(raw).hexdigest())


class Resolve(RecipeFileCase):
    def test_class_resolution(self):
        """Klasse gewinnt gegen `common` (Argumente wie env); Meta-Schluessel
        der Klasse (`description`, `env`) sind keine Argumente."""
        cases = [
            ("policy", {"mode": "network", "games": 4000, "sims": 100, "c_puct": 2.0},
             {"MOSAIC_STACK_DRAW_RESEARCH": "1", "MOSAIC_RETURN_ORDER_MODE": "1"}),
            ("value", {"mode": "network", "games": 4000, "sims": 50, "value_only": True},
             {"MOSAIC_STACK_DRAW_RESEARCH": "1", "MOSAIC_RETURN_ORDER_MODE": "0"}),
        ]
        for class_name, want_args, want_env in cases:
            with self.subTest(class_name=class_name):
                args, env = resolve(self.load(), class_name)
                self.assertEqual(args, want_args)
                self.assertEqual(env, want_env)

    def test_class_selection_errors(self):
        """(Fall, Rezept hat Klassen, gewaehlte Klasse, Teilstrings der Meldung).
        Still nur `common` zu fahren hiesse: `--class` wirkungslos, unbemerkt."""
        cases = [
            ("missing_class_lists_the_available_ones", True, "sockel",
             ["sockel", "policy", "value"]),
            ("no_class_chosen_although_classes_exist", True, None, ["policy"]),
            ("class_chosen_but_recipe_has_none", False, "policy", []),
        ]
        for case, has_classes, class_name, fragments in cases:
            with self.subTest(case=case):
                content = base_content()
                if not has_classes:
                    del content["classes"]
                with self.assertRaises(RecipeError) as ctx:
                    resolve(self.load(content), class_name)
                for fragment in fragments:
                    self.assertIn(fragment, str(ctx.exception))

    def test_without_classes_only_common_applies(self):
        content = base_content()
        del content["classes"]
        recipe = self.load(content)
        args, env = resolve(recipe, None)
        self.assertEqual(args, content["common"])
        self.assertEqual(env, content["env"])


class ClassExpectation(RecipeFileCase):
    """Waechter-Erwartung je Klasse (Smoke-Lauf v34, 2026-10-01): ein Knopf,
    den nur eine Klasse setzt, darf die anderen nicht vor dem Start abbrechen."""

    def content(self):
        content = base_content()
        content["expect_engine_config"] = {"tie_mirror_p": 0.5, "excursion_kl_weight": 0}
        content["classes"]["value"]["expect_engine_config"] = {"excursion_kl_weight": 1}
        return content

    def test_class_extends_and_overrides_the_recipe_wide_expectation(self):
        recipe = self.load(self.content())
        self.assertEqual(expected_engine_config(recipe, "value"),
                         {"tie_mirror_p": 0.5, "excursion_kl_weight": 1})
        self.assertEqual(expected_engine_config(recipe, "policy"),
                         {"tie_mirror_p": 0.5, "excursion_kl_weight": 0})
        # die Erwartung ist kein Argument des Werkzeugs
        args, _env = resolve(recipe, "value")
        self.assertNotIn("expect_engine_config", args)

    def test_class_expectation_must_be_an_object(self):
        content = self.content()
        content["classes"]["value"]["expect_engine_config"] = [1]
        with self.assertRaises(RecipeError):
            self.load(content)


class ApplyRejections(RecipeFileCase):
    def test_apply_to_parser_rejections(self):
        """(Fall, Zusatzschluessel in `common`, Klasse, Kwargs, Teilstrings der Meldung)."""
        cases = [
            ("unknown_key_with_suggestion", {"gmes": 10}, "policy", {}, ["gmes", "games"]),
            ("flag_spelling_suggests_the_dest", {"c-puct": 2.0}, "value", {}, ["c_puct"]),
            ("all_problems_are_reported_at_once", {"gmes": 10, "simz": 5}, "value", {},
             ["gmes", "simz"]),
            ("help_is_not_a_recipe_key", {"help": True}, "value", {}, []),
            ("tool_mismatch", {}, "policy", {"tool": "train"}, ["train"]),
        ]
        for case, extra, class_name, kwargs, fragments in cases:
            with self.subTest(case=case):
                recipe = self.load(base_content(common_extra=extra))
                with self.assertRaises(RecipeError) as ctx:
                    apply_to_parser(make_parser(), [], recipe, class_name, **kwargs)
                for fragment in fragments:
                    self.assertIn(fragment, str(ctx.exception))


class ApplyToParser(RecipeFileCase):
    def test_recipe_values_become_defaults(self):
        """`--mode` ist Pflicht; das Rezept liefert ihn, argv ist leer. Ein Rezept
        als Text (Pfad) wird geladen."""
        path = self.write(base_content())
        for recipe in (self.load(), str(path)):
            with self.subTest(recipe=type(recipe).__name__):
                namespace, overrides = apply_to_parser(make_parser(), [], recipe, "policy")
                self.assertEqual(namespace.mode, "network")
                self.assertEqual(namespace.games, 4000)
                self.assertEqual(namespace.c_puct, 2.0)
                self.assertEqual(namespace.sims, 100)
                self.assertEqual(overrides, {})

    def test_required_flag_stays_required_without_recipe(self):
        quiet_parse_failure(self, lambda: apply_to_parser(make_parser(), [], None, None))

    def test_without_recipe_it_is_a_plain_parse(self):
        namespace, overrides = apply_to_parser(make_parser(), ["--mode", "mcts"], None, None)
        self.assertEqual(namespace.mode, "mcts")
        self.assertEqual(namespace.games, 100)
        self.assertEqual(overrides, {})

    def test_cli_overrides(self):
        """(Fall, Zusatzschluessel in `common`, Klasse, argv, erwartete Namespace-Werte,
        erwartete `overrides`). Der Wertvergleich wuerde einen wiederholten gleichen
        Wert uebersehen; die Marke nicht."""
        cases = [
            ("cli_override_is_detected", {}, "policy", ["--games", "10"],
             {"games": 10}, {"games": {"recipe": 4000, "cli": 10}}),
            ("explicit_flag_with_equal_value", {}, "policy", ["--games", "4000"],
             {"games": 4000}, {"games": {"recipe": 4000, "cli": 4000}}),
            ("equals_form", {}, "policy", ["--c-puct=3"],
             {"c_puct": 3.0}, {"c_puct": {"recipe": 2.0, "cli": 3.0}}),
            ("flag_outside_the_recipe_is_no_override", {}, "policy",
             ["--spec", "x.spec.json"], {"spec": "x.spec.json"}, {}),
            ("store_true_switched_on_by_cli", {"no_root_noise": False}, "value",
             ["--no-root-noise"], {"no_root_noise": True},
             {"no_root_noise": {"recipe": False, "cli": True}}),
            ("shared_dest_overridden_by_the_other_flag", {"promote_winner": False}, "value",
             ["--promote-winner"], {"promote_winner": True},
             {"promote_winner": {"recipe": False, "cli": True}}),
        ]
        for case, extra, class_name, argv, want_attrs, want_overrides in cases:
            with self.subTest(case=case):
                recipe = self.load(base_content(common_extra=extra))
                namespace, overrides = apply_to_parser(make_parser(), argv, recipe, class_name)
                for attr, want in want_attrs.items():
                    self.assertEqual(getattr(namespace, attr), want)
                    self.assertIs(type(getattr(namespace, attr)), type(want))
                self.assertEqual(overrides, want_overrides)

    def test_parser_keeps_recipe_defaults_after_the_probe(self):
        parser = make_parser()
        apply_to_parser(parser, ["--games", "10"], self.load(), "policy")
        self.assertEqual(parser.get_default("games"), 4000)
        self.assertEqual(parser.get_default("c_puct"), 2.0)


class SwitchesAndTypes(RecipeFileCase):
    def test_values_from_the_recipe(self):
        """(Fall, Zusatzschluessel, Klasse, Attribut, erwarteter Wert); Rezeptwerte
        sind nie ein Override."""
        cases = [
            ("store_true", {}, "value", "value_only", True),
            ("shared_dest_store_false", {"promote_winner": False}, "value",
             "promote_winner", False),
            ("int_is_accepted_for_float", {"c_puct": 2}, "value", "c_puct", 2.0),
            ("null_where_the_default_is_none", {"pcr_full_prob": None}, "value",
             "pcr_full_prob", None),
            ("list_argument", {"profile": [1, 0.5, 0]}, "value", "profile", [1.0, 0.5, 0.0]),
        ]
        for case, extra, class_name, attr, want in cases:
            with self.subTest(case=case):
                recipe = self.load(base_content(common_extra=extra))
                namespace, overrides = apply_to_parser(make_parser(), [], recipe, class_name)
                self.assertEqual(getattr(namespace, attr), want)
                self.assertIs(type(getattr(namespace, attr)), type(want))
                self.assertEqual(overrides, {})

    def test_wrong_type_aborts(self):
        cases = [
            ("games", "4000"),          # Zahl als Text
            ("games", 4000.5),          # Bruch fuer int
            ("games", True),            # bool ist in Python ein int -- hier nicht
            ("games", None),            # null, obwohl der Default 100 ist
            ("value_only", "yes"),      # Schalter braucht true/false
            ("value_only", 1),
            ("mode", "heuristic"),      # nicht in choices
            ("c_puct", "1.5"),
            ("spec", 3),
            ("profile", 1.0),           # nargs='+' verlangt eine Liste
            ("profile", []),
            ("profile", ["a"]),
            ("tags", ["x"]),            # append ist nicht rezeptfaehig
        ]
        for index, (key, value) in enumerate(cases):
            with self.subTest(key=key, value=value):
                recipe = self.load(base_content(common_extra={key: value}),
                                   name=f"type_{index}.recipe.json")
                with self.assertRaises(RecipeError) as ctx:
                    apply_to_parser(make_parser(), [], recipe, "value")
                self.assertIn(key, str(ctx.exception))


class CommandLineConsistency(RecipeFileCase):
    def test_command_line_against_the_applied_recipe(self):
        """(Fall, argv aus (angewandtes Rezept, anderes Rezept), uebergebenes Rezept
        ja/nein, uebergebene Klasse, soll abbrechen?). Der Vorab-Parse fehlt: dann
        waere `env` nie gesetzt worden."""
        cases = [
            ("recipe_on_the_command_line_must_be_the_applied_one",
             lambda recipe, other: ["--recipe", str(other), "--class", "policy"],
             True, "policy", True),
            ("class_on_the_command_line_must_be_the_applied_one",
             lambda recipe, other: ["--recipe", recipe.path, "--class", "value"],
             True, "policy", True),
            ("recipe_on_the_command_line_but_not_applied",
             lambda recipe, other: ["--mode", "mcts", "--recipe", str(other)],
             False, None, True),
            ("matching_command_line_is_accepted",
             lambda recipe, other: ["--recipe", recipe.path, "--class", "policy"],
             True, "policy", False),
        ]
        for case, make_argv, pass_recipe, class_name, aborts in cases:
            with self.subTest(case=case):
                recipe = self.load()
                other = self.write(base_content(), name="other.recipe.json")
                argv = make_argv(recipe, other)
                applied = recipe if pass_recipe else None
                if aborts:
                    with self.assertRaises(RecipeError):
                        apply_to_parser(make_parser(), argv, applied, class_name)
                else:
                    namespace, _ = apply_to_parser(make_parser(), argv, applied, class_name)
                    self.assertEqual(namespace.recipe_class, "policy")


class ApplyEnv(unittest.TestCase):
    def test_rejections_set_nothing(self):
        """(Fall, abzubildende Variablen, Kwargs, Umgebung vorher, Teilstring der
        Meldung). Alles-oder-nichts: nach jeder Ablehnung ist die Umgebung
        unveraendert."""
        reserved = {"MOSAIC_RETURN_ORDER_RANDOM_P": "Schluessel return_order_random_p nehmen"}
        cases = [
            ("only_mosaic_names", {"PATH": "x"}, {}, {}, "PATH"),
            ("bool_value", {"MOSAIC_A": True}, {}, {}, "MOSAIC_A"),
            ("none_value", {"MOSAIC_A": None}, {}, {}, "MOSAIC_A"),
            ("list_value", {"MOSAIC_A": [1, 2]}, {}, {}, "MOSAIC_A"),
            ("double_source", {"MOSAIC_A": "2", "MOSAIC_B": "3"}, {}, {"MOSAIC_A": "1"},
             "MOSAIC_A"),
            ("reserved_name_with_hint", {"MOSAIC_RETURN_ORDER_RANDOM_P": "0.81"},
             {"reserved": reserved}, {}, "return_order_random_p"),
        ]
        for case, mapping, kwargs, before, fragment in cases:
            with self.subTest(case=case):
                environ = dict(before)
                with self.assertRaises(RecipeError) as ctx:
                    apply_env(mapping, environ=environ, **kwargs)
                self.assertIn(fragment, str(ctx.exception))
                self.assertEqual(environ, before)

    def test_values_become_text(self):
        environ = {}
        report = apply_env({"MOSAIC_A": 1, "MOSAIC_B": 0.81, "MOSAIC_C": "x"}, environ=environ)
        self.assertEqual(environ, {"MOSAIC_A": "1", "MOSAIC_B": "0.81", "MOSAIC_C": "x"})
        self.assertEqual(len(report["set"]), 3)

    def test_existing_variables(self):
        """(Fall, Umgebung vorher, Abbildung, Kwargs, Umgebung nachher, Meldeschluessel, Meldung)."""
        cases = [
            ("same_value_is_no_conflict", {"MOSAIC_A": "1"}, {"MOSAIC_A": 1}, {},
             {"MOSAIC_A": "1"}, "unchanged", ["MOSAIC_A"]),
            ("allow_existing_replaces_and_reports", {"MOSAIC_A": "1"}, {"MOSAIC_A": "2"},
             {"allow_existing": True}, {"MOSAIC_A": "2"}, "replaced", ["MOSAIC_A: 1 -> 2"]),
        ]
        for case, before, mapping, kwargs, after, key, want in cases:
            with self.subTest(case=case):
                environ = dict(before)
                report = apply_env(mapping, environ=environ, **kwargs)
                self.assertEqual(environ, after)
                self.assertEqual(report[key], want)


class EarlyEnvFromArgv(RecipeFileCase):
    def test_sets_the_class_env_and_ignores_other_flags(self):
        path = self.write(base_content())
        environ = {}
        result = apply_recipe_env_from_argv(
            ["--recipe", str(path), "--class", "policy", "--games", "5"], environ=environ)
        self.assertEqual(environ, {"MOSAIC_STACK_DRAW_RESEARCH": "1",
                                   "MOSAIC_RETURN_ORDER_MODE": "1"})
        self.assertEqual(result["class"], "policy")
        self.assertIsInstance(result["recipe"], Recipe)

    def test_without_a_recipe_argument(self):
        environ = {}
        self.assertIsNone(apply_recipe_env_from_argv(["--games", "5"], environ=environ))
        self.assertEqual(environ, {})
        with self.assertRaises(RecipeError):      # `--class` ohne Rezept
            apply_recipe_env_from_argv(["--class", "policy"], environ={})

    def test_tool_mismatch_aborts_before_setting_env(self):
        path = self.write(base_content())
        environ = {}
        with self.assertRaises(RecipeError):
            apply_recipe_env_from_argv(["--recipe", str(path), "--class", "policy"],
                                       tool="train", environ=environ)
        self.assertEqual(environ, {})

    def test_early_result_feeds_apply_to_parser(self):
        path = self.write(base_content())
        argv = ["--recipe", str(path), "--class", "value", "--games", "7"]
        early = apply_recipe_env_from_argv(argv, environ={})
        namespace, overrides = apply_to_parser(make_parser(), argv, early["recipe"],
                                               early["class"])
        self.assertEqual(namespace.games, 7)
        self.assertEqual(overrides, {"games": {"recipe": 4000, "cli": 7}})


class ManifestBlock(RecipeFileCase):
    def test_block_carries_sha256_content_overrides_and_env(self):
        path = self.write(base_content())
        recipe = load_recipe(path)
        environ = {"MOSAIC_B": "2", "PATH": "x", "MOSAIC_A": "1"}
        overrides = {"games": {"recipe": 4000, "cli": 10}}
        block = manifest_block(recipe, path, "policy", overrides, environ=environ)
        self.assertEqual(block["path"], str(path))
        self.assertEqual(block["sha256"], hashlib.sha256(path.read_bytes()).hexdigest())
        self.assertEqual(block["class"], "policy")
        self.assertEqual(block["content"], BASE_RECIPE)
        self.assertEqual(block["overrides"], overrides)
        self.assertEqual(list(block["mosaic_env"]), ["MOSAIC_A", "MOSAIC_B"])
        self.assertNotIn("PATH", block["mosaic_env"])
        json.dumps(block)  # muss ins Manifest passen
        # der Schnappschuss selbst: sortiert und auf MOSAIC_* gefiltert
        snapshot = mosaic_env_snapshot({"MOSAIC_Z": "1", "OTHER": "2", "MOSAIC_A": "3"})
        self.assertEqual(list(snapshot.items()), [("MOSAIC_A", "3"), ("MOSAIC_Z", "1")])
        # ein einfaches dict statt Recipe wird aus der Datei gehasht
        plain = manifest_block(base_content(), path, None, {}, environ={})
        self.assertEqual(plain["sha256"], hashlib.sha256(path.read_bytes()).hexdigest())

    def test_no_recipe_means_no_block(self):
        self.assertIsNone(manifest_block(None, None, None, {}))


class CheckEngineConfig(unittest.TestCase):
    ENGINE = {"input_size": 888, "num_actions": 414, "active_leaf": "Net",
              "use_gumbel_search": True, "gumbel_c_scale": 0.1 + 0.2}

    def test_engine_config_cases(self):
        """(Fall, Ist-Konfiguration, Erwartung, Zahl der Abweichungen, Teilstring der
        ersten Abweichung). Zahlen werden als float verglichen, bool ist keine Zahl,
        Pfade werden normalisiert (par.7b: ein Modellpfad kommt unter Windows mit
        Rueckstrichen aus pathlib, das Rezept schreibt Vorwaertsstriche; ein anderes
        Modell bleibt eine Abweichung); das `_error`-dict aus
        selfplay_manifest._engine_config darf nicht als gruen durchgehen."""
        import os
        got_path = {"label_model": os.path.normpath("models/alphazero_v32-b01_brierbest.onnx")}
        cases = [
            ("match_is_empty", self.ENGINE,
             {"input_size": 888, "num_actions": 414.0, "active_leaf": "Net",
              "use_gumbel_search": True}, 0, None),
            ("float_tolerance", self.ENGINE, {"gumbel_c_scale": 0.3}, 0, None),
            ("number_as_text", self.ENGINE, {"input_size": "888"}, 0, None),
            ("deviation_is_found", self.ENGINE, {"input_size": 755, "num_actions": 414}, 1,
             "input_size"),
            ("missing_key_is_a_deviation", self.ENGINE, {"contract_hash": "abc"}, 1,
             "contract_hash"),
            ("bool_is_not_a_number", {"flag": 1}, {"flag": True}, 1, None),
            ("path_normalized", got_path,
             {"label_model": "models/alphazero_v32-b01_brierbest.onnx"}, 0, None),
            ("other_model_is_a_deviation", got_path,
             {"label_model": "models/alphazero_v33-b01.onnx"}, 1, None),
            ("none_against_a_path", {"label_model": None}, {"label_model": "models/x.onnx"},
             1, None),
            ("none_against_none", {"label_model": None}, {"label_model": None}, 0, None),
            ("error_dict_is_not_green", {"_error": "altes Wheel"}, {"input_size": 888}, 1,
             "_error"),
        ]
        for case, got, expected, count, fragment in cases:
            with self.subTest(case=case):
                deviations = check_engine_config(got, expected)
                self.assertEqual(len(deviations), count)
                if fragment is not None:
                    self.assertIn(fragment, deviations[0])


if __name__ == "__main__":
    unittest.main()
