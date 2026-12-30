# -*- coding: utf-8 -*-
"""Rezeptdatei in `self_play.py` (STATUS Fahrplan 3e, docs/working_rules.md
"Rezeptdatei statt langer Flag-Listen").

Geprueft wird gegen den ECHTEN Parser von self_play.py (per `ast` aus dem
Quelltext gebaut, `source_parser.py`), ohne self_play.py zu importieren (das
zoege torch und das Wheel):

* jede Variable, die der Worker aus einem Flag setzt, ist fuer das Rezept-env reserviert;
* der Waechter gegen zurueckgebaute Arme (`retired_arms.py`) greift VOR Probe, Manifest, Chunk;
* das Manifest traegt den `recipe`-Block;
* das Rezept-env greift VOR `config`/`mosaic_rust`, der Waechter VOR dem Manifest.
(Rezept-Mechanik selbst: test_recipe_config.py.)
"""
from __future__ import annotations

import json
import re
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(Path(__file__).resolve().parent))

from source_parser import module_literal, parser_from_main_block  # noqa: E402
from tools.recipe_config import load_recipe, manifest_block  # noqa: E402

SELF_PLAY = REPO / "self_play.py"
KNOBS = REPO / "selfplay_knobs.py"
WORKER = REPO / "selfplay_worker.py"


def export_env_source() -> str:
    """Quelltext von `export_worker_env` (die Worker-Setzungen der MOSAIC_*-Variablen)."""
    text = KNOBS.read_text(encoding="utf-8")
    return text[text.index("def export_worker_env("):text.index("def start_banner(")]


def guard_runs_before_any_run(case, guard: str) -> None:
    """`guard` steht in `resolve_knobs` (selfplay_knobs.py), und `generate_data` ruft
    `resolve_knobs` VOR Probe, Manifest und erstem Chunk auf."""
    knobs_text = KNOBS.read_text(encoding="utf-8")
    resolve = knobs_text[knobs_text.index("def resolve_knobs("):knobs_text.index("def export_worker_env(")]
    case.assertIn(guard, resolve, guard)
    text = SELF_PLAY.read_text(encoding="utf-8")
    body = text[text.index("def generate_data("):]
    at = body.index("resolve_knobs(mode, model, knobs)")
    for later in ("_probe_worker_engine_config(mode", "_write_run_manifest(version_name",
                  "make_chunk(n, chunk_idx"):
        case.assertLess(at, body.index(later), f"{guard} vor {later}")

V34 = REPO / "models" / "v34.recipe.json"


def fresh_parser():
    return parser_from_main_block(SELF_PLAY)


class RecipeRejects(unittest.TestCase):
    def test_every_worker_variable_is_reserved(self):
        """Jede Variable, die der Worker aus einem Flag setzt, muss reserviert sein --
        sonst koennte ein Rezept sie per env setzen und der Worker ueberschriebe sie still."""
        worker = export_env_source()
        set_in_worker = set(re.findall(r'os\.environ\["(MOSAIC_[A-Z0-9_]+)"\]\s*=', worker))
        self.assertGreaterEqual(len(set_in_worker), 10, "Worker-Setzungen nicht gefunden -- Regex pruefen")
        reserved = set(module_literal(SELF_PLAY, "RECIPE_RESERVED_ENV"))
        self.assertEqual(sorted(set_in_worker - reserved), [])
        # Und jeder reservierte Name zeigt auf einen existierenden dest.
        dests = {a.dest for a in fresh_parser()._actions}
        for name, dest in module_literal(SELF_PLAY, "RECIPE_RESERVED_ENV").items():
            self.assertIn(dest, dests, f"{name} verweist auf unbekannten dest {dest!r}")


class RetiredArmsGuard(unittest.TestCase):
    """Stoerer und Exploiter-Gegner sind zurueckgebaut (PREREG_asymmetric_selfplay.md):
    die Flags gibt es nicht mehr, der Worker setzt die Variablen nicht mehr, eine geerbte
    Variable ausser dem alten Default bricht in generate_data VOR Probe, Manifest und Chunk ab."""

    def test_env_guard(self):
        from retired_arms import retired_arm_env_error
        self.assertIsNone(retired_arm_env_error({}))
        self.assertIsNone(retired_arm_env_error({
            "MOSAIC_AGGR_SIDE": "0", "MOSAIC_AGGR_SIDE_W": "0.1", "MOSAIC_RECORD_SIDES": "both",
            "MOSAIC_OPPONENT_MODEL": "", "MOSAIC_OPPONENT_SIMS": "  ", "MOSAIC_AGGR_SIDE_EPS": ""}))
        for name, value in (("MOSAIC_AGGR_SIDE", "1"), ("MOSAIC_AGGR_SIDE_W", "0.5"),
                            ("MOSAIC_AGGR_SIDE_LAMBDA", "1.0"), ("MOSAIC_AGGR_SIDE_EPS", "0.02"),
                            ("MOSAIC_OPPONENT_MODEL", "models/x.onnx"), ("MOSAIC_OPPONENT_SIMS", "200"),
                            ("MOSAIC_RECORD_SIDES", "primary")):
            message = retired_arm_env_error({name: value})
            self.assertIn(name, message)
            self.assertIn("PREREG_asymmetric_selfplay.md", message)
            self.assertIn("zurueckgebaut", message)

    def test_guard_runs_before_any_run(self):
        guard_runs_before_any_run(self, "retired_arm_env_error(os.environ)")


class ManifestCarriesRecipe(unittest.TestCase):
    def _write(self, recipe_block):
        import selfplay_manifest as sm
        with tempfile.TemporaryDirectory() as d, \
                mock.patch.object(sm, "DATA_DIR", Path(d)), \
                mock.patch.object(sm, "_git_commit_hash", lambda: "abc"), \
                mock.patch.object(sm, "_git_is_dirty", lambda: False), \
                mock.patch.object(sm, "_engine_config", lambda: {"tie_mirror_p": 0.0}):
            sm._write_run_manifest("vtest", "20260927_000000", {"games": 1, "spec": None},
                                   recipe=recipe_block)
            return json.loads((Path(d) / "manifest_vtest_20260927_000000.json")
                              .read_text(encoding="utf-8"))

    def test_with_recipe_block(self):
        recipe = load_recipe(V34)
        block = manifest_block(recipe, recipe.path, "policy", {"seed": {"recipe": None, "cli": 7}})
        manifest = self._write(block)
        self.assertEqual(manifest["recipe"]["sha256"], recipe.sha256)
        self.assertEqual(manifest["recipe"]["class"], "policy")
        self.assertEqual(manifest["recipe"]["content"], json.loads(V34.read_text(encoding="utf-8")))
        self.assertEqual(manifest["recipe"]["overrides"], {"seed": {"recipe": None, "cli": 7}})
        self.assertIsInstance(manifest["mosaic_env"], dict)


class Ordering(unittest.TestCase):
    def setUp(self):
        self.text = SELF_PLAY.read_text(encoding="utf-8")

    def test_recipe_env_is_applied_before_config_and_engine_imports(self):
        applied = self.text.index("_RECIPE_PRE = apply_recipe_env_from_argv(")
        for marker in ("from config import", "import mosaic_rust as _mr",
                       "from selfplay_manifest import", "from corpus_io import"):
            self.assertLess(applied, self.text.index(marker),
                            f"Rezept-env muss VOR `{marker}` stehen (OnceLock/Import-Zeit-Lesen)")

    def test_guard_runs_before_manifest_and_first_chunk(self):
        body = self.text[self.text.index("def generate_data("):]
        guard = body.index("check_engine_config(")
        self.assertLess(guard, body.index("_write_run_manifest(version_name"))
        self.assertLess(guard, body.index("make_chunk(n, chunk_idx"))

    def test_new_knobs_reach_the_worker_before_the_engine_import(self):
        text = WORKER.read_text(encoding="utf-8")
        worker = text[text.index("def _worker_run_chunk("):]
        self.assertLess(worker.index("export_worker_env(knobs)"), worker.index("import mosaic_rust as mr"))
        exported = export_env_source()
        for env in ("MOSAIC_TIE_MIRROR_P", "MOSAIC_LABEL_RNG_SPLIT"):
            self.assertIn(f'os.environ["{env}"]', exported)

    def test_parser_and_knob_check_allow_the_same_tiebreak_modes(self):
        """Eine neue Zugwahl-Regel im Parser muss auch `resolve_knobs` durchlassen, sonst
        bricht der Lauf erst beim Start ab."""
        action = next(a for a in fresh_parser()._actions if a.dest == "tau_tiebreak_q")
        found = re.search(r"if tau_tiebreak_q not in \(([0-9, ]+)\)", KNOBS.read_text(encoding="utf-8"))
        self.assertIsNotNone(found, "Pruefung in selfplay_knobs.py nicht gefunden")
        self.assertEqual(sorted(action.choices), sorted(int(v) for v in found.group(1).split(",")))


if __name__ == "__main__":
    unittest.main()
