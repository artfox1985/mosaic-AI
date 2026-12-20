# -*- coding: utf-8 -*-
"""Ast C (Chip-Gedaechtnis), Python-Seite: Spiegel, Knopf, Schaltstelle, Paritaet.

Bezug: `engine/src/chip_memory.rs` (Regel und Zuschnitt), `engine/py/
chip_memory_features.py` (Knopf und Wheel-Aufruf), `PREREG_entity_search_generations.md`
par.4m.

Geprueft:
  1. Spiegelkonstante 30 und die Breiten 918/966 gegen den Rust-Quelltext,
  2. Knopf-Semantik "exakt 1" und die gemeinsame Gleichlauf-Pruefung (E4 und
     Ast C zusammen),
  3. `append_chip_memory` haengt nur bei 918/966 an, prueft die Laenge davor und
     behandelt einen fehlenden Export als harten Fehler,
  4. `crop_features_to_model` lehnt Schnitte ab, die einen Block anschneiden oder
     den falschen Block liefern (Koordinator-Entscheid 2026-12-02),
  5. MIT Wheel, auf echten Zustaenden einer Heuristik-Partie: beide Python-Bauer
     liefern bei 918 Basis + Chip-Block und bei 966 Basis + E4 + Chip-Block, und
     der Chip-Block stimmt mit einem unabhaengigen Orakel aus den Record-Feldern.
"""
from __future__ import annotations

import json
import os
import re
import sys
import types
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
for p in (str(ROOT), str(ROOT / "engine" / "py")):
    if p not in sys.path:
        sys.path.insert(0, p)

import chip_memory_features as cmf  # noqa: E402

RUST_MODULE = ROOT / "engine" / "src" / "chip_memory.rs"
RUST_FEATURES = ROOT / "engine" / "src" / "features.rs"
KNOB = "MOSAIC_CHIP_MEMORY_FEATURES"
E4_KNOB = "MOSAIC_SUPPLY_DEMAND_FEATURES"
# Reihenfolge von `tile.rs` TileColor::NORMAL, Strings wie `TileColor::value`.
NORMAL_COLORS = ("blau", "gelb", "rot", "schwarz", "türkis")


class MirrorsMatchRust(unittest.TestCase):
    def test_block_width_and_layout(self):
        src = RUST_MODULE.read_text(encoding="utf-8")
        self.assertIn("pub const CHIP_MEMORY_VALUES: usize = 2 * BONUS_CHIP_KINDS;", src)
        feats = RUST_FEATURES.read_text(encoding="utf-8")
        kinds = int(re.search(r"pub const BONUS_CHIP_KINDS: usize = (\d+);", feats).group(1))
        self.assertEqual(2 * kinds, cmf.CHIP_MEMORY_VALUES)
        self.assertEqual(int(re.search(r"pub const INPUT_SIZE: usize = (\d+)", feats).group(1)),
                         cmf.BASE_WIDTH)
        self.assertEqual(cmf.CHIP_MEMORY_PY_WIDTHS, (918, 966, 1217, 1265))  # seit g4 auch mit Zwischenstufen-Block
        # Die Engine kennt dieselben Breiten (plus die Zwischenstufen-Breiten, seit g4 auch in Python).
        self.assertIn("INPUT_SIZE + CHIP_MEMORY_VALUES", src)
        self.assertIn("SUPPLY_DEMAND_INPUT_SIZE + CHIP_MEMORY_VALUES", src)


class KnobSemantics(unittest.TestCase):
    def setUp(self):
        self._saved = {k: os.environ.get(k) for k in (KNOB, E4_KNOB)}

    def tearDown(self):
        for k, v in self._saved.items():
            os.environ.pop(k, None)
            if v is not None:
                os.environ[k] = v

    def test_knob_and_expected_width(self):
        with self.subTest(case="only_exact_one_switches_on"):
            os.environ.pop(KNOB, None)
            self.assertFalse(cmf.chip_memory_features_active())
            for off in ("", "0", "true", "yes", " 1"):
                os.environ[KNOB] = off
                self.assertFalse(cmf.chip_memory_features_active(), repr(off))
            os.environ[KNOB] = "1"
            self.assertTrue(cmf.chip_memory_features_active())
        for e4, chip, want in ((None, None, 888), ("1", None, 936), (None, "1", 918), ("1", "1", 966)):
            with self.subTest(case="expected_width_combines_both_knobs", e4=e4, chip=chip):
                os.environ.pop(E4_KNOB, None)
                os.environ.pop(KNOB, None)
                if e4:
                    os.environ[E4_KNOB] = e4
                if chip:
                    os.environ[KNOB] = chip
                self.assertEqual(cmf.expected_input_size(), want, (e4, chip))

    def test_key_guard_fires_when_knob_and_config_disagree(self):
        import config
        if config.INPUT_SIZE != 888:
            self.skipTest("Prozess wurde mit gesetztem Knopf gestartet")
        os.environ.pop(KNOB, None)
        os.environ.pop(E4_KNOB, None)
        self.assertFalse(cmf.chip_memory_key())
        os.environ[KNOB] = "1"
        with self.assertRaises(RuntimeError):
            cmf.chip_memory_key()


class _FakeWheel(types.ModuleType):
    def __init__(self, n):
        super().__init__("mosaic_rust")
        self._n = n
        self.calls = 0

    def chip_memory_values_from_json(self, state_json):
        self.calls += 1
        return [0.5] * self._n


class AppendSwitch(unittest.TestCase):
    def setUp(self):
        self._saved = sys.modules.get("mosaic_rust")

    def tearDown(self):
        if self._saved is not None:
            sys.modules["mosaic_rust"] = self._saved
        else:
            sys.modules.pop("mosaic_rust", None)

    def test_other_widths_are_left_alone_and_wheel_not_called(self):
        fake = _FakeWheel(cmf.CHIP_MEMORY_VALUES)
        sys.modules["mosaic_rust"] = fake
        for width in (888, 936):
            base = [0.0] * width
            self.assertIs(cmf.append_chip_memory(base, {}, width), base)
        self.assertEqual(fake.calls, 0, "ohne Chip-Breite darf der Export nicht einmal laufen")

    def test_chip_widths_append_exactly_the_block(self):
        sys.modules["mosaic_rust"] = _FakeWheel(cmf.CHIP_MEMORY_VALUES)
        for before, width in ((888, 918), (936, 966)):
            base = [0.25] * before
            out = cmf.append_chip_memory(base, {}, width)
            self.assertEqual(len(out), width)
            self.assertEqual(out[:before], base)
            self.assertEqual(out[before:], [0.5] * cmf.CHIP_MEMORY_VALUES)

    def test_hard_errors(self):
        # (Fall, Fake-Wheel, Aufruf); jeder Fall muss RuntimeError werfen
        cases = [
            # 966 ohne vorher angehaengten E4-Block: der Chip-Block saesse auf 888.
            ("wrong_length_before_966", _FakeWheel(cmf.CHIP_MEMORY_VALUES),
             lambda: cmf.append_chip_memory([0.0] * 888, {}, 966)),
            ("wrong_length_before_918", _FakeWheel(cmf.CHIP_MEMORY_VALUES),
             lambda: cmf.append_chip_memory([0.0] * 936, {}, 918)),
            ("missing_export", types.ModuleType("mosaic_rust"),
             lambda: cmf.chip_memory_values({})),
            ("wrong_block_length", _FakeWheel(cmf.CHIP_MEMORY_VALUES - 1),
             lambda: cmf.chip_memory_values({})),
        ]
        for name, wheel, call in cases:
            with self.subTest(case=name):
                sys.modules["mosaic_rust"] = wheel
                with self.assertRaises(RuntimeError):
                    call()


class CropRefusesBrokenBlocks(unittest.TestCase):
    """`neural_net.crop_features_to_model` schneidet vorn ab; mit E4 und Chips
    zusammen (966) bekaeme ein 918er-Netz sonst still Basis + 30 E4-Werte."""

    @classmethod
    def setUpClass(cls):
        import neural_net
        cls.nn = neural_net

    def _model(self, flat_in):
        return types.SimpleNamespace(
            flat_branch=[types.SimpleNamespace(in_features=flat_in)],
            conv=[types.SimpleNamespace(in_channels=4)])

    def _crop(self, delivered, model_width):
        import torch
        flats = torch.arange(delivered, dtype=torch.float32).unsqueeze(0)
        out, _ = self.nn.crop_features_to_model(self._model(model_width), "2d", flats)
        return out

    def test_crops(self):
        # Alte Schnitte funktionieren weiter: Vorderschnitt, keine Umordnung.
        for delivered, model_width in ((936, 888), (918, 888), (966, 888), (888, 888),
                                       (888, 794), (966, 794), (936, 936), (918, 918),
                                       (966, 966), (966, 936)):
            with self.subTest(case="legacy_crop", delivered=delivered, model_width=model_width):
                out = self._crop(delivered, model_width)
                self.assertEqual(out.shape[1], model_width, (delivered, model_width))
                self.assertEqual(out[0, -1].item(), model_width - 1, "Vorderschnitt, keine Umordnung")
        # Falsche oder angeschnittene Bloecke, und ein breiteres Modell als geliefert, sind Fehler.
        for delivered, model_width in ((966, 918), (936, 918), (936, 900), (918, 900),
                                       (966, 950), (1000, 918), (888, 918)):
            with self.subTest(case="refused", delivered=delivered, model_width=model_width):
                with self.assertRaises(RuntimeError):
                    self._crop(delivered, model_width)


def _kind_from_colors(colors):
    """Unabhaengiges Orakel fuer `features::bonus_chip_kind_from_sig`."""
    pos = sorted(NORMAL_COLORS.index(c) for c in colors)
    if len(pos) == 1:
        return pos[0]
    a, b = pos
    return 5 + sum(4 - i for i in range(a)) + (b - a - 1)


class ParityOnRealStates(unittest.TestCase):
    """Echte Zustaende aus einer Heuristik-Partie des installierten Wheels."""

    @classmethod
    def setUpClass(cls):
        import mosaic_rust as mr  # Pflicht: ohne Wheel kein Beleg (nie leer gruen)
        if not hasattr(mr, "chip_memory_values_from_json"):
            raise AssertionError("Wheel ohne chip_memory_values_from_json")
        cls.mr = mr
        raw = mr.self_play_games(n_games=1, base_sims=8, seed=20261202, num_threads=1,
                                 prefix="chipmem")
        cls.states = [s["state"] for s in json.loads(raw) if isinstance(s.get("state"), dict)]
        import neural_net
        cls.nn = neural_net

    def test_block_matches_independent_oracle(self):
        with_spent = [s for s in self.states if any(p.get("spent_bonus_chips") for p in s["players"])]
        self.assertGreater(len(with_spent), 0, "Partie ohne ausgegebene Chips, Orakel prueft Block 2 nicht")
        full = self.states[0]["hidden_bonus_chip_kinds"]
        self.assertEqual(self.states[0]["round"], 1)
        self.assertEqual(sum(full), 20, "Rundenbeginn 1: der ganze Vorrat ist verdeckt")
        for s in self.states:
            spent = [0] * 15
            for p in s["players"]:
                for chip in p.get("spent_bonus_chips") or []:
                    spent[_kind_from_colors(chip["colors"])] += 1
            want = [h / f if f else 0.0 for h, f in zip(s["hidden_bonus_chip_kinds"], full)]
            want += [n / f if f else 0.0 for n, f in zip(spent, full)]
            got = self.mr.chip_memory_values_from_json(json.dumps(s))
            self.assertEqual(len(got), 30)
            for g, w in zip(got, want):
                self.assertAlmostEqual(g, w, places=6)

    def test_both_builders_append_blocks_in_engine_order(self):
        nn = self.nn
        for builder in (nn.state_to_tensor_rust, nn.state_to_tensor_python):
            for s in self.states[::7]:
                with mock.patch.object(nn, "INPUT_SIZE", 888):
                    base = builder(s).tolist()
                with mock.patch.object(nn, "INPUT_SIZE", 918):
                    v918 = builder(s).tolist()
                with mock.patch.object(nn, "INPUT_SIZE", 966):
                    v966 = builder(s).tolist()
                chips = self.nn.torch.tensor(self.mr.chip_memory_values_from_json(json.dumps(s))).tolist()
                e4 = self.nn.torch.tensor(self.mr.supply_demand_values_from_json(json.dumps(s))).tolist()
                self.assertEqual(len(base), 888)
                self.assertEqual(v918, base + chips, builder.__name__)
                self.assertEqual(v966, base + e4 + chips, builder.__name__)


if __name__ == "__main__":
    unittest.main()
