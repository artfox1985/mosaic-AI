# -*- coding: utf-8 -*-
"""Offene Rundenabrechnung in den verbuchten Stand (par.6c), Python-Seite.

Bezug: `engine/src/margin_booked.rs` (Regel, Breiten), `engine/py/
margin_booked_features.py` (Knopf, Wheel-Aufrufe), `PREREG_entity_search_generations.md`
par.6c "Bau vor dem g2-Training: offene Rundenabrechnung in den verbuchten Stand".
Muster: `test_chip_memory_features.py`, `test_chip_memory_cache_keys.py`.

Geprueft (ohne Wheel, synthetisch):
  1. Spiegelkonstanten (2 Werte, Skala 100, die acht Breiten) gegen den Rust-Quelltext,
  2. Knopf "exakt 1" und die gemeinsame Breitenrechnung aller drei Anhang-Knoepfe
     (888/890/918/920/936/938/966/968),
  3. die Kette der Schaltstellen E4 -> Chip -> Buchung an jeder Breite: richtige
     Laenge, Block an richtiger Stelle, Chip-Block auch bei 920/968,
  4. Vorderschnitt-Grenzen (`_check_flat_crop_keeps_blocks`),
  5. `margin_now_from_flat` im Modell mit und ohne Block (wie `entity_infer.rs`),
  6. `corpus_dataset.margin_now_of_step` mit und ohne Knopf,
  7. BEIDE Cache-Schluessel getrennt, ohne Knopf unveraendert, Gleichlauf-Pruefung.
MIT Wheel (sonst uebersprungen): Export liefert fuer einen echten Zustand 2 Werte,
und `margin_now_of_step` stimmt mit den Werten im Flachvektor ueberein.
"""
from __future__ import annotations

import importlib
import os
import re
import sys
import types
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
for p in (str(ROOT), str(ROOT / "engine" / "py")):
    if p not in sys.path:
        sys.path.insert(0, p)

import margin_booked_features as mbf  # noqa: E402
import chip_memory_features as cmf  # noqa: E402

# Das echte Wheel VOR den Ersatzmodulen laden: `_EnvGuard` stellt `sys.modules["mosaic_rust"]`
# danach auf diesen Stand zurueck. Ohne diesen Import wuerde nach einem Ersatzmodul der Paketeintrag
# geloescht, waehrend das Untermodul `mosaic_rust.mosaic_rust` im Cache bleibt; ein spaeterer echter
# Import fuehrt das Paket dann neu aus und scheitert (NameError in dessen `__init__`).
try:
    import mosaic_rust  # noqa: E402,F401
except ImportError:
    pass
import supply_demand_features as sdf  # noqa: E402

RUST_MODULE = ROOT / "engine" / "src" / "margin_booked.rs"
KNOB = "MOSAIC_MARGIN_NOW_BOOKED"
CHIP_KNOB = "MOSAIC_CHIP_MEMORY_FEATURES"
E4_KNOB = "MOSAIC_SUPPLY_DEMAND_FEATURES"
ALL_KNOBS = (KNOB, CHIP_KNOB, E4_KNOB)


class _EnvGuard(unittest.TestCase):
    def setUp(self):
        self._saved_env = {k: os.environ.get(k) for k in ALL_KNOBS}
        for k in ALL_KNOBS:
            os.environ.pop(k, None)
        self._saved_wheel = sys.modules.get("mosaic_rust")

    def tearDown(self):
        for k, v in self._saved_env.items():
            os.environ.pop(k, None)
            if v is not None:
                os.environ[k] = v
        if self._saved_wheel is not None:
            sys.modules["mosaic_rust"] = self._saved_wheel
        else:
            sys.modules.pop("mosaic_rust", None)


class _FakeWheel(types.ModuleType):
    """Liefert erkennbare Werte je Block, damit die Position im Vektor pruefbar ist."""

    def __init__(self, deductions=(-3, -2)):
        super().__init__("mosaic_rust")
        self.deductions = list(deductions)
        self.calls = {"sd": 0, "chip": 0, "booked": 0, "ded": 0}

    def supply_demand_values_from_json(self, s):
        self.calls["sd"] += 1
        return [0.25] * sdf.SUPPLY_DEMAND_VALUES

    def chip_memory_values_from_json(self, s):
        self.calls["chip"] += 1
        return [0.5] * cmf.CHIP_MEMORY_VALUES

    def margin_booked_values_from_json(self, s):
        self.calls["booked"] += 1
        return [-0.03, -0.02]

    def pending_settlement_deductions_from_json(self, s):
        self.calls["ded"] += 1
        return list(self.deductions)


class MirrorsMatchRust(unittest.TestCase):
    def test_constants_and_widths(self):
        src = RUST_MODULE.read_text(encoding="utf-8")
        self.assertIn("pub const MARGIN_BOOKED_VALUES: usize = 2;", src)
        self.assertIn("pub const MARGIN_BOOKED_SCALE: f32 = 100.0;", src)
        m = re.search(r"assert_eq!\(MARGIN_BOOKED_WIDTHS, \[([0-9, ]+)\]\);", src)
        self.assertIsNotNone(m, "Breiten-Test in margin_booked.rs nicht gefunden")
        rust_widths = tuple(int(x) for x in m.group(1).split(","))
        self.assertEqual(rust_widths, mbf.MARGIN_BOOKED_WIDTHS)
        # seit g4 baut Python alle acht (Zwischenstufen-Block), Reihenfolge wie Rust
        self.assertEqual(mbf.MARGIN_BOOKED_PY_WIDTHS, rust_widths)
        import config
        self.assertEqual(mbf.MARGIN_BOOKED_SCALE, config.FLAT_SCORE_SCALE)
        # Keine Buchungs-Breite ist eine Bestandsbreite.
        for w in mbf.MARGIN_BOOKED_WIDTHS:
            self.assertNotIn(w, (888, 936, 918, 966, 1187, 1235, 1217, 1265))


class KnobSemantics(_EnvGuard):
    def test_knob_and_widths(self):
        with self.subTest(case="only_exact_one_switches_on"):
            self.assertFalse(mbf.margin_booked_active())
            for off in ("", "0", "true", " 1"):
                os.environ[KNOB] = off
                self.assertFalse(mbf.margin_booked_active(), repr(off))
            os.environ[KNOB] = "1"
            self.assertTrue(mbf.margin_booked_active())
            os.environ.pop(KNOB)
        with self.subTest(case="expected_width_for_all_eight_combinations"):
            for e4 in (False, True):
                for chip in (False, True):
                    for booked in (False, True):
                        for k in ALL_KNOBS:
                            os.environ.pop(k, None)
                        if e4:
                            os.environ[E4_KNOB] = "1"
                        if chip:
                            os.environ[CHIP_KNOB] = "1"
                        if booked:
                            os.environ[KNOB] = "1"
                        want = 888 + 48 * e4 + 30 * chip + 2 * booked
                        self.assertEqual(cmf.expected_input_size(), want, (e4, chip, booked))
        with self.subTest(case="width_without_booking"):
            for w in (890, 938, 920, 968, 1189, 1237, 1219, 1267):
                self.assertEqual(mbf.width_without_margin_booked(w), w - 2, w)
            for w in (888, 936, 918, 966, 889, 891):
                self.assertEqual(mbf.width_without_margin_booked(w), w, w)

    def test_key_guard_fires_when_knob_and_config_disagree(self):
        import config
        if config.INPUT_SIZE != 888:
            self.skipTest("Prozess wurde mit gesetztem Knopf gestartet")
        self.assertFalse(mbf.margin_booked_key())
        os.environ[KNOB] = "1"
        with self.assertRaises(RuntimeError):
            mbf.margin_booked_key()


class AppendChain(_EnvGuard):
    """Die Kette der Python-Schaltstellen in der Reihenfolge von `state_to_tensor`."""

    def _chain(self, width):
        base = [0.0] * 888
        v = sdf.append_supply_demand(base, {}, width)
        v = cmf.append_chip_memory(v, {}, width)
        return mbf.append_margin_booked(v, {}, width)

    def test_every_python_width_builds_its_layout(self):
        sys.modules["mosaic_rust"] = _FakeWheel()
        for e4 in (False, True):
            for chip in (False, True):
                for booked in (False, True):
                    w = 888 + 48 * e4 + 30 * chip + 2 * booked
                    v = self._chain(w)
                    self.assertEqual(len(v), w, w)
                    pos = 888
                    if e4:
                        self.assertEqual(v[pos:pos + 48], [0.25] * 48, w)
                        pos += 48
                    if chip:
                        self.assertEqual(v[pos:pos + 30], [0.5] * 30, w)
                        pos += 30
                    if booked:
                        self.assertEqual(v[pos:pos + 2], [-0.03, -0.02], w)
                        pos += 2
                    self.assertEqual(pos, w)

    def test_other_widths_do_not_call_the_export(self):
        fake = _FakeWheel()
        sys.modules["mosaic_rust"] = fake
        for w in (888, 918, 936, 966):
            base = [0.0] * w
            self.assertIs(mbf.append_margin_booked(base, {}, w), base)
        self.assertEqual(fake.calls["booked"], 0)

    def test_hard_errors(self):
        with self.subTest(case="wrong_length_before_is_an_error"):
            sys.modules["mosaic_rust"] = _FakeWheel()
            with self.assertRaises(RuntimeError):
                mbf.append_margin_booked([0.0] * 888, {}, 920)  # Chip-Block fehlt davor
            with self.assertRaises(RuntimeError):
                mbf.append_margin_booked([0.0] * 918, {}, 890)
        with self.subTest(case="missing_export_is_a_hard_error"):
            sys.modules["mosaic_rust"] = types.ModuleType("mosaic_rust")
            with self.assertRaises(RuntimeError):
                mbf.append_margin_booked([0.0] * 888, {}, 890)
            with self.assertRaises(RuntimeError):
                mbf.pending_settlement_deductions({})


class MarginNowOfStep(_EnvGuard):
    def _step(self, player):
        return {"player": player,
                "state": {"players": [{"score": 17}, {"score": 29}], "current_player": player}}

    def test_margin_now_without_and_with_knob(self):
        import corpus_dataset
        # (Fall, Knopf, Abzuege des Fake-Wheels, Spieler, erwartet, Wheel-Aufrufe)
        # Mit Knopf: Spieler 0: (17 - 6) - (29 - 2) = -16; Spieler 1: (29 - 2) - (17 - 6) = 16.
        cases = [("without_knob_unchanged_p0", False, (-3, -2), 0, -12.0, 0),
                 ("without_knob_unchanged_p1", False, (-3, -2), 1, 12.0, 0),
                 ("with_knob_adds_deductions_p0", True, (-6, -2), 0, -16.0, 1),
                 ("with_knob_adds_deductions_p1", True, (-6, -2), 1, 16.0, 1)]
        for name, knob, ded, player, want, ded_calls in cases:
            with self.subTest(case=name):
                os.environ.pop(KNOB, None)
                fake = _FakeWheel(deductions=ded)
                sys.modules["mosaic_rust"] = fake
                if knob:
                    os.environ[KNOB] = "1"
                self.assertEqual(corpus_dataset.margin_now_of_step(self._step(player)), want)
                self.assertEqual(fake.calls["ded"], ded_calls)  # ohne Knopf bleibt das Wheel unberuehrt


class ModelReadout(unittest.TestCase):
    """`Mosaic2DNet.margin_now_from_flat` ohne Netzbau (die Methode liest nur
    `self.input_size`); dieselben Faelle wie `entity_infer.rs`
    `margin_now_and_flat_readers_by_model_width`."""

    @classmethod
    def setUpClass(cls):
        import torch
        import neural_net
        cls.torch = torch
        cls.nn = neural_net

    def _m_now(self, width, model_width, booked=(0.0, 0.0)):
        x = self.torch.zeros(1, width)
        x[0, 88] = 0.17
        x[0, 140] = 0.29
        if width >= 890:
            x[0, width - 2] = booked[0]
            x[0, width - 1] = booked[1]
        fake = types.SimpleNamespace(input_size=model_width)
        return float(self.nn.Mosaic2DNet.margin_now_from_flat(fake, x).item())

    def test_margin_now_with_and_without_block(self):
        x16 = self.torch.tensor([-0.06], dtype=self.torch.float16).float().item()
        # (Fall, Breite, Modellbreite, Buchungsspalten, erwarteter m_now)
        cases = [("without_block_888", 888, 888, (0.0, 0.0), -12.0),
                 ("without_block_918", 918, 918, (-0.06, -0.02), -12.0),
                 ("block_890_adds_both_columns", 890, 890, (-0.06, -0.02), -16.0),
                 ("block_920", 920, 920, (-0.12, 0.0), -24.0),
                 ("block_968", 968, 968, (0.0, -0.05), -7.0),
                 # fp16 wie im Cache: die Rundung haelt.
                 ("block_890_fp16", 890, 890, (x16, 0.0), -18.0)]
        for name, width, model_width, booked, want in cases:
            with self.subTest(case=name):
                self.assertEqual(self._m_now(width, model_width, booked), want)

    def test_crop_boundaries(self):
        check = self.nn._check_flat_crop_keeps_blocks
        for delivered, ok in ((890, (888, 890)), (920, (888, 918, 920)),
                              (938, (888, 936, 938)), (968, (888, 936, 966, 968))):
            for w in ok:
                check(delivered, w)
        for delivered, bad in ((920, 890), (968, 938), (968, 920), (938, 890)):
            with self.assertRaises(RuntimeError, msg=(delivered, bad)):
                check(delivered, bad)


def _block_key():
    import file_cache_key
    return file_cache_key.per_file_cache_key(
        "selfplay_test-a_0001.pkl", file_size=1234, value_target_variant="nortv", encoder="2d",
        conjunction_head=False, bootstrap_native=True)


class CacheKeys(_EnvGuard):
    FILES = ["data/selfplay_test-a_0001.pkl", "data/selfplay_test-b_0001.pkl"]

    def setUp(self):
        super().setUp()
        import config
        importlib.reload(config)

    def tearDown(self):
        super().tearDown()
        import config
        importlib.reload(config)

    def _window_key(self):
        import corpus_dataset
        return corpus_dataset.window_cache_key("data", self.FILES).key

    def test_knob_moves_both_keys_and_the_width(self):
        import config
        self.assertEqual(config.INPUT_SIZE, 888)
        w_off, b_off = self._window_key(), _block_key()
        os.environ[KNOB] = "1"
        importlib.reload(config)
        self.assertEqual(config.INPUT_SIZE, 890)
        w_on, b_on = self._window_key(), _block_key()
        self.assertNotEqual(w_on, w_off)
        self.assertNotEqual(b_on, b_off)
        # Mit Chip-Gedaechtnis: 920, wieder eigene Schluessel, verschieden von 918.
        os.environ[CHIP_KNOB] = "1"
        importlib.reload(config)
        self.assertEqual(config.INPUT_SIZE, 920)
        w_both, b_both = self._window_key(), _block_key()
        os.environ.pop(KNOB)
        importlib.reload(config)
        self.assertEqual(config.INPUT_SIZE, 918)
        w_chip, b_chip = self._window_key(), _block_key()
        self.assertEqual(len({w_off, w_on, w_both, w_chip}), 4)
        self.assertEqual(len({b_off, b_on, b_both, b_chip}), 4)

    def test_knob_off_leaves_the_block_key_without_marker(self):
        import hashlib
        captured = []
        real = hashlib.md5

        def spy(data=b"", *a, **kw):
            captured.append(data)
            return real(data, *a, **kw)

        hashlib.md5 = spy
        try:
            _block_key()
        finally:
            hashlib.md5 = real
        self.assertTrue(captured)
        self.assertNotIn(b"marginbooked", captured[-1])

    def test_knob_without_config_reload_is_a_hard_error(self):
        os.environ[KNOB] = "1"  # config bleibt auf 888 gebunden
        with self.assertRaises(RuntimeError):
            _block_key()
        with self.assertRaises(RuntimeError):
            self._window_key()


class WithWheel(_EnvGuard):
    """Echte Zustaende einer kurzen Wheel-Partie. Nur mit einem Wheel, das die
    Exporte kennt (nach dem Neubau durch den Koordinator); vorher uebersprungen."""

    FLOOR = (-1, -2, -3, -4)

    def setUp(self):
        super().setUp()
        try:
            import mosaic_rust
        except ImportError:
            self.skipTest("kein Wheel")
        if not hasattr(mosaic_rust, "margin_booked_values_from_json"):
            self.skipTest("Wheel ohne margin_booked_values_from_json (vor dem Neubau)")
        import json
        self.mr = mosaic_rust
        raw = mosaic_rust.self_play_games(n_games=1, base_sims=8, seed=20261202, num_threads=1,
                                          prefix="marginbooked")
        self.steps = [s for s in json.loads(raw) if isinstance(s.get("state"), dict)]

    @staticmethod
    def _f32(x):
        import struct
        return struct.unpack("f", struct.pack("f", x))[0]

    def test_real_states(self):
        # Eine Wheel-Partie fuer alle drei Pruefungen (setUp erzeugt sie je Test neu).
        with self.subTest(case="values_follow_deductions_and_the_visible_floor"):
            n_open = 0
            for step in self.steps:
                s = step["state"]
                d = mbf.pending_settlement_deductions(s)
                v = mbf.margin_booked_values(s)
                cp = int(s["current_player"])
                self.assertEqual(v, [self._f32(d[cp] / 100.0), self._f32(d[1 - cp] / 100.0)])
                for pi, p in enumerate(s["players"]):
                    self.assertLessEqual(d[pi], 0)
                    if s["phase"] in ("drafting", "tiling"):
                        visible = sum(self.FLOOR[:len(p["floor"])]) + (-2 if p["marker"] else 0)
                        # Unplatzierbare Reihen koennen nur dazukommen.
                        self.assertLessEqual(d[pi], visible)
                    else:
                        self.assertEqual(d[pi], 0, s["phase"])
                n_open += d != [0, 0]
            self.assertGreater(n_open, 0, "Partie ohne offenen Abzug, nichts geprueft")
        with self.subTest(case="margin_now_of_step_matches_the_graph_readout"):
            import corpus_dataset
            import neural_net as nn
            from unittest import mock
            os.environ[KNOB] = "1"
            fake = types.SimpleNamespace(input_size=890)
            for step in self.steps[::5]:
                if int(step["player"]) != int(step["state"]["current_player"]):
                    continue  # Sitzwechsel-Zeilen: Ego des Vektors ist nicht der Zieher
                with mock.patch.object(nn, "INPUT_SIZE", 890):
                    x = nn.state_to_tensor_rust(step["state"]).unsqueeze(0)
                self.assertEqual(x.shape[1], 890)
                m_graph = float(nn.Mosaic2DNet.margin_now_from_flat(fake, x.half().float()).item())
                self.assertEqual(m_graph, corpus_dataset.margin_now_of_step(step))
            os.environ.pop(KNOB, None)
        with self.subTest(case="both_builders_append_the_block_last"):
            import neural_net as nn
            from unittest import mock
            for builder in (nn.state_to_tensor_rust, nn.state_to_tensor_python):
                for step in self.steps[::9]:
                    s = step["state"]
                    booked = torch_list(mbf.margin_booked_values(s))
                    with mock.patch.object(nn, "INPUT_SIZE", 888):
                        base = builder(s).tolist()
                    with mock.patch.object(nn, "INPUT_SIZE", 918):
                        v918 = builder(s).tolist()
                    with mock.patch.object(nn, "INPUT_SIZE", 890):
                        self.assertEqual(builder(s).tolist(), base + booked, builder.__name__)
                    with mock.patch.object(nn, "INPUT_SIZE", 920):
                        self.assertEqual(builder(s).tolist(), v918 + booked, builder.__name__)


def torch_list(values):
    import torch
    return torch.tensor(values, dtype=torch.float32).tolist()


if __name__ == "__main__":
    unittest.main()
