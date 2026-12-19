# -*- coding: utf-8 -*-
"""Formel 2 (PREREG_entity_net_tiling.md par.4i-h-11, "Bauplan Formel 2"): Python-Seite,
`engine/py/feature_formula.py`, die Cache-Schluessel, der Warmstart-Waechter und der Schreiber des
ONNX-Metadaten-Eintrags in `export_onnx.py`.

Kein Wheel noetig: der Rust-Teil (Werte beider Formeln, Ladefehler der Kennung) hat seine Tests in
`engine/src/feature_formula.rs`. Tests, die das neue pyo3-Argument `formula` brauchen, laufen nur mit einem Wheel,
das es kennt, und ueberspringen sonst mit Begruendung.
"""
from __future__ import annotations

import os
import sys
import tempfile
import types
import unittest
from pathlib import Path
from unittest import mock

import torch

_ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
sys.path.insert(0, os.path.join(_ROOT, "engine", "py"))
sys.path.insert(0, _ROOT)

import config  # noqa: E402
import corpus_dataset  # noqa: E402
import feature_formula as ff  # noqa: E402
import neural_net as nn_  # noqa: E402
from file_cache_key import per_file_cache_key  # noqa: E402

FILES = ["selfplay_ff_a.pkl", "selfplay_ff_b.pkl"]
WINDOW_KW = dict(value_target_variant="nortv", encoder="2d", conjunction_head=False)
BLOCK_KW = dict(file_size=1234, value_target_variant="nortv", encoder="2d", conjunction_head=False,
                bootstrap_native=True)
# Knoepfe, die die Schluessel sonst mitfaerben bzw. die Aussage der Tests veraendern.
NEUTRAL = ("MOSAIC_CARRIER_MANIFEST", "MOSAIC_MOON_TARGET_SOURCE", "MOSAIC_SPECIAL_PLANES_OFF",
           "MOSAIC_DATA_EXCLUDE", "MOSAIC_FEATURES_FROM_RUST", ff.KNOB)


class _Env:
    """Setzt die Knoepfe auf einen definierten Stand (Rest ausgeraeumt) und stellt den Bestand wieder her."""

    def __init__(self, **values):
        self.values = values
        self.before = {}

    def __enter__(self):
        for name in NEUTRAL:
            self.before[name] = os.environ.get(name)
            os.environ.pop(name, None)
        for name, value in self.values.items():
            os.environ[name] = value
        return self

    def __exit__(self, *_):
        for name, value in self.before.items():
            if value is None:
                os.environ.pop(name, None)
            else:
                os.environ[name] = value
        return False


def _block_key():
    return per_file_cache_key(FILES[0], **BLOCK_KW)


def _window():
    return corpus_dataset.window_cache_key("data", FILES, **WINDOW_KW)


class KnobAndConfigErrorTests(unittest.TestCase):
    def test_default_is_formula_1(self):
        with _Env():
            self.assertEqual(ff.feature_formula(), 1)
            self.assertIsNone(ff.feature_formula_config_error())
            self.assertEqual(ff.formula_kwargs(), {})
        with _Env(MOSAIC_FEATURE_FORMULA="1"):
            self.assertEqual(ff.feature_formula(), 1)
            self.assertIsNone(ff.feature_formula_config_error())

    def test_unknown_value_is_an_error_everywhere(self):
        for bad in ("0", "3", "v2", "two"):
            with _Env(MOSAIC_FEATURE_FORMULA=bad, MOSAIC_FEATURES_FROM_RUST="1"):
                self.assertIn("unbekannt", ff.feature_formula_config_error() or "")
                with self.assertRaises(ValueError):
                    ff.feature_formula()

    def test_formula_2_needs_the_rust_builder(self):
        with _Env(MOSAIC_FEATURE_FORMULA="2"):
            err = ff.feature_formula_config_error()
            self.assertIn("MOSAIC_FEATURES_FROM_RUST=1", err or "")
        with _Env(MOSAIC_FEATURE_FORMULA="2", MOSAIC_FEATURES_FROM_RUST="1"):
            self.assertIsNone(ff.feature_formula_config_error())
            self.assertEqual(ff.formula_kwargs(), {"formula": 2})
            self.assertIn("Tuerme", ff.feature_formula_config_error(towers=True) or "")

    def test_python_twin_refuses_formula_2(self):
        with _Env(MOSAIC_FEATURE_FORMULA="2"):
            with mock.patch.object(nn_, "_FEATURES_FROM_RUST", False):
                with self.assertRaises(RuntimeError):
                    nn_.state_to_tensor({})
                with self.assertRaises(RuntimeError):
                    nn_.state_to_planes({})


class CacheKeyTests(unittest.TestCase):
    def test_suffix_empty_under_formula_1(self):
        with _Env():
            self.assertEqual(ff.formula_cache_suffix(), "")
        with _Env(MOSAIC_FEATURE_FORMULA="1"):
            self.assertEqual(ff.formula_cache_suffix(), "")
        with _Env(MOSAIC_FEATURE_FORMULA="2"):
            self.assertEqual(ff.formula_cache_suffix(), "+ff2")

    def test_keys_under_formula_1_are_unchanged(self):
        """Unter Formel 1 (ungesetzt oder "1") ist der Schluessel der Bestand; der Zusatz steht nur unter Formel 2,
        und nur ER unterscheidet die Schluessel."""
        for rust in ({}, {"MOSAIC_FEATURES_FROM_RUST": "1"}):
            with _Env(**rust):
                block0, win0 = _block_key(), _window()
            with _Env(MOSAIC_FEATURE_FORMULA="1", **rust):
                block1, win1 = _block_key(), _window()
            with _Env(MOSAIC_FEATURE_FORMULA="2", **rust):
                block2, win2 = _block_key(), _window()
            self.assertEqual(block0, block1)
            self.assertEqual((win0.key, win0.material), (win1.key, win1.material))
            self.assertNotEqual(block0, block2, "Formel 2 faerbt den BLOCK-Schluessel nicht")
            self.assertNotEqual(win0.key, win2.key, "Formel 2 faerbt den FENSTER-Schluessel nicht")
            self.assertNotIn("ff2", win0.material)
            self.assertIn("+ff2", win2.material)
            # Der Zusatz ist das EINZIGE, was sich im Fenster-Material aendert.
            self.assertEqual(win2.material.replace("+ff2", "", 1), win0.material)


class WarmstartTests(unittest.TestCase):
    def test_guard(self):
        old1 = {"w": torch.zeros(1)}
        old2 = {"w": torch.zeros(1), ff.MARKER_KEY: torch.ones(1)}
        self.assertIsNone(ff.formula_warmstart(old1, 1))
        self.assertIsNone(ff.formula_warmstart(old2, 2))
        self.assertIn("Formel-1-Checkpoint", ff.formula_warmstart(old1, 2))     # erlaubt, mit Meldung
        with self.assertRaises(ValueError):                                      # Formel 1 von Formel 2: Fehler
            ff.formula_warmstart(old2, 1)


class MarkerTests(unittest.TestCase):
    def test_mark_model_is_idempotent_and_persistent(self):
        m = torch.nn.Linear(2, 2)
        self.assertEqual(ff.model_formula(m), 1)
        self.assertFalse(ff.is_formula2_state(m.state_dict()))
        ff.mark_model(m)
        ff.mark_model(m)
        self.assertEqual(ff.model_formula(m), 2)
        self.assertTrue(ff.is_formula2_state(m.state_dict()))
        # Als Untermodul (Mantel des Exports) bleibt die Formel sichtbar.
        outer = torch.nn.Sequential(m)
        self.assertEqual(ff.model_formula(outer), 2)

    def test_apply_marker_from_state(self):
        src = torch.nn.Linear(2, 2)
        ff.mark_model(src)
        fresh = torch.nn.Linear(2, 2)
        self.assertTrue(ff.apply_marker_from_state(fresh, src.state_dict()))
        self.assertEqual(ff.model_formula(fresh), 2)
        plain = torch.nn.Linear(2, 2)
        self.assertFalse(ff.apply_marker_from_state(plain, torch.nn.Linear(2, 2).state_dict()))
        self.assertEqual(ff.model_formula(plain), 1)


def _write_minimal_onnx(path: Path) -> None:
    import onnx
    from onnx import TensorProto, helper
    node = helper.make_node("Identity", ["x"], ["y"])
    graph = helper.make_graph([node], "g", [helper.make_tensor_value_info("x", TensorProto.FLOAT, [1])],
                              [helper.make_tensor_value_info("y", TensorProto.FLOAT, [1])])
    onnx.save(helper.make_model(graph), str(path))


class ExportWriterTests(unittest.TestCase):
    def setUp(self):
        try:
            import onnx  # noqa: F401
        except ImportError:
            self.skipTest("onnx nicht installiert")
        import export_onnx
        self.export_onnx = export_onnx

    def test_entry_only_with_marker(self):
        import onnx
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "m.onnx"
            _write_minimal_onnx(path)
            raw = path.read_bytes()
            plain = torch.nn.Linear(2, 2)
            self.assertFalse(self.export_onnx.write_feature_formula_metadata(path, plain))
            self.assertEqual(path.read_bytes(), raw, "ohne Marker darf die Datei nicht angefasst werden")
            marked = torch.nn.Linear(2, 2)
            ff.mark_model(marked)
            self.assertTrue(self.export_onnx.write_feature_formula_metadata(path, marked))
            props = [(p.key, p.value) for p in onnx.load(str(path)).metadata_props]
            self.assertEqual(props, [(ff.META_KEY, ff.META_VALUE)])
            self.assertEqual((ff.META_KEY, ff.META_VALUE), ("mosaic.feature_formula", "2"))
            # Doppelt schreiben ist ein Fehler (Rust bricht bei doppeltem Schluessel ab).
            with self.assertRaises(self.export_onnx.PartialLoadError):
                self.export_onnx.write_feature_formula_metadata(path, marked)


class RustCallTests(unittest.TestCase):
    """Die Exporte bekommen `formula=2` nur unter Formel 2; unter Formel 1 bleibt der Aufruf unveraendert."""

    def _fake_wheel(self, calls):
        fake = types.ModuleType("mosaic_rust")

        def features(state_json, **kw):
            calls.append(("features", kw))
            return [0.0] * nn_._legacy_size()

        def planes(state_json, **kw):
            calls.append(("planes", kw))
            return [0.0] * (nn_.NUM_PLANES_CHANNELS * 36), (nn_.NUM_PLANES_CHANNELS, 6, 6)

        fake.state_features_from_json = features
        fake.state_planes_from_json = planes
        return fake

    def test_formula_argument_only_under_formula_2(self):
        for env, want in (({}, {}), ({"MOSAIC_FEATURE_FORMULA": "1"}, {}),
                          ({"MOSAIC_FEATURE_FORMULA": "2", "MOSAIC_FEATURES_FROM_RUST": "1"}, {"formula": 2})):
            calls = []
            with _Env(**env), mock.patch.dict(sys.modules, {"mosaic_rust": self._fake_wheel(calls)}):
                nn_.state_to_planes_rust({})
                try:
                    nn_.state_to_tensor_rust({})
                except Exception:
                    pass  # die Anhaenge hinter dem Basisvektor sind hier nicht der Gegenstand
            self.assertIn(("planes", want), calls, env)
            self.assertIn(("features", want), calls, env)


class InstalledWheelTests(unittest.TestCase):
    def test_wheel_rejects_unknown_formula(self):
        try:
            import mosaic_rust
        except ImportError:
            self.skipTest("kein Wheel installiert")
        try:
            mosaic_rust.state_features_from_json("{}", formula=3)
        except TypeError:
            self.skipTest("das installierte Wheel kennt das Argument `formula` noch nicht (Wheel-Neubau steht aus)")
        except ValueError:
            return  # erwartet: unbekannte Formel oder nicht lesbarer Zustand, beides ValueError
        self.fail("formula=3 wurde nicht abgelehnt")


if __name__ == "__main__":
    unittest.main()
