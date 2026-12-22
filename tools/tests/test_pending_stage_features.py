# -*- coding: utf-8 -*-
"""g4: Zwischenstufen-Block (pending stage, 299 Werte), Python-Seite.

Bezug: `engine/src/pending_stage.rs` (Regel, Breiten, Reihenfolge),
`engine/py/pending_stage_features.py` (Knopf, Wheel-Aufruf, Warmstart),
`PREREG_entity_input_sight_gaps.md` par.7a. Muster: `test_chip_memory_features.py`,
`test_chip_memory_cache_keys.py`, `test_margin_booked_features.py`.

Geprueft ohne neues Wheel (Wheel-Aufruf ersetzt):
  1. Spiegelkonstanten und Breitentabellen gegen den Rust-Quelltext,
  2. Knopf "exakt 1", gemeinsame Breitenrechnung, Konfigurationsfehler,
  3. `append_pending_stage`: Reihenfolge, Laengenpruefung, harte Fehler,
  4. beide Python-Bauer in Engine-Reihenfolge (Basis, E4, Block, Chip, Buchung),
  5. Vorderschnitt-Grenzen, `margin_now_from_flat`-Breitenerkennung,
  6. BEIDE Cache-Schluessel aendern sich nur mit dem Knopf,
  7. Warmstart: Einfuegestelle der 299 Nullspalten.
Klasse `ParityWithRealWheel` braucht das NEUE Wheel und schlaegt ohne den Export LAUT fehl.
"""
from __future__ import annotations

import importlib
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

# Das echte Wheel VOR den Ersatzmodulen laden (siehe test_margin_booked_features.py).
try:
    import mosaic_rust  # noqa: F401
except ImportError:
    pass

import pending_stage_features as psf  # noqa: E402
import chip_memory_features as cmf  # noqa: E402
import margin_booked_features as mbf  # noqa: E402

RUST_MODULE = ROOT / "engine" / "src" / "pending_stage.rs"
KNOB = "MOSAIC_PENDING_STAGE_FEATURES"
CHIP_KNOB = "MOSAIC_CHIP_MEMORY_FEATURES"
E4_KNOB = "MOSAIC_SUPPLY_DEMAND_FEATURES"
BOOK_KNOB = "MOSAIC_MARGIN_NOW_BOOKED"
STAGE_KNOB = "MOSAIC_CHIP_STAGE_FEATURES"
SOLVER_KNOB = "MOSAIC_NO_SOLVER_INPUTS"
ALL_KNOBS = (KNOB, CHIP_KNOB, E4_KNOB, BOOK_KNOB, STAGE_KNOB, SOLVER_KNOB)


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

    def __init__(self, n=psf.PENDING_STAGE_VALUES):
        super().__init__("mosaic_rust")
        self._n = n
        self.calls = 0

    def pending_stage_values_from_json(self, s):
        self.calls += 1
        return [0.75] * self._n


class MirrorsMatchRust(unittest.TestCase):
    def test_constants_and_widths(self):
        src = RUST_MODULE.read_text(encoding="utf-8")
        flags = int(re.search(r"pub const PENDING_STAGE_FLAGS: usize = (\d+);", src).group(1))
        self.assertEqual(flags, 5)
        self.assertIn("pub const PENDING_STAGE_VALUES: usize = KNOWN_DRAWN_MASK_OFFSET + NUM_DOME_TILE_DESIGNS;", src)
        # Layout im Modulkopf: die Maske der bekannten gezogenen Platten endet bei Index 298, also 299 Werte.
        self.assertIn("| 281-298 |", src)
        self.assertEqual(psf.PENDING_STAGE_VALUES, 299)
        self.assertIn("PENDING_STAGE_ONLY_INPUT_SIZE: usize = crate::features::INPUT_SIZE + PENDING_STAGE_VALUES;", src)
        self.assertIn("SUPPLY_DEMAND_INPUT_SIZE + PENDING_STAGE_VALUES;", src)
        self.assertEqual(psf.PENDING_STAGE_REST_WIDTHS, (1187, 1235))
        # Spiegel der Nachbarbloecke, an denen die Tabelle haengt.
        self.assertEqual(cmf.CHIP_MEMORY_VALUES, 30)
        self.assertEqual(mbf.MARGIN_BOOKED_VALUES, 2)

    def test_width_tables(self):
        self.assertEqual(psf.PENDING_STAGE_PY_WIDTHS, (1187, 1189, 1217, 1219, 1235, 1237, 1265, 1267))
        self.assertEqual(cmf.CHIP_MEMORY_PY_WIDTHS, (918, 966, 1217, 1265))
        # Reihenfolge wie `margin_booked.rs::MARGIN_BOOKED_WIDTHS` (dort im Test festgenagelt).
        self.assertEqual(mbf.MARGIN_BOOKED_PY_WIDTHS, (890, 938, 920, 968, 1189, 1237, 1219, 1267))
        self.assertEqual(mbf.MARGIN_BOOKED_WIDTHS, mbf.MARGIN_BOOKED_PY_WIDTHS)
        # Die Variante ohne Loeser-Werte: dieselben acht Breiten, je 92 weniger.
        self.assertEqual(mbf.MARGIN_BOOKED_WIDTHS_NO_SOLVER, (798, 846, 828, 876, 1097, 1145, 1127, 1175))
        for w in psf.PENDING_STAGE_PY_WIDTHS:
            self.assertTrue(psf.is_pending_stage_width(w))
        for w in (888, 890, 918, 920, 936, 938, 966, 968, 1789, 1791, 1900):
            self.assertFalse(psf.is_pending_stage_width(w), w)
        self.assertEqual([psf.width_without_pending_stage(w) for w in (1187, 1219, 1265, 920)],
                         [888, 920, 966, 920])


class KnobSemantics(_EnvGuard):
    def test_only_exact_one_switches_on(self):
        self.assertFalse(psf.pending_stage_features_active())
        for off in ("", "0", "true", "yes", " 1"):
            os.environ[KNOB] = off
            self.assertFalse(psf.pending_stage_features_active(), repr(off))
        os.environ[KNOB] = "1"
        self.assertTrue(psf.pending_stage_features_active())

    def test_expected_width_combines_all_knobs(self):
        cases = ((None, None, None, None, 888), (None, None, None, "1", 1187), ("1", None, None, "1", 1235),
                 (None, "1", None, "1", 1217), ("1", "1", None, "1", 1265), (None, "1", "1", "1", 1219),
                 ("1", "1", "1", "1", 1267), (None, None, "1", "1", 1189), ("1", None, "1", "1", 1237),
                 ("1", "1", "1", None, 968))
        for e4, chip, book, pend, want in cases:
            with self.subTest(e4=e4, chip=chip, book=book, pend=pend):
                for k in ALL_KNOBS:
                    os.environ.pop(k, None)
                for k, v in ((E4_KNOB, e4), (CHIP_KNOB, chip), (BOOK_KNOB, book), (KNOB, pend)):
                    if v:
                        os.environ[k] = v
                self.assertEqual(cmf.expected_input_size(), want)

    def test_config_error_combinations(self):
        self.assertIsNone(psf.pending_stage_config_error())
        os.environ[SOLVER_KNOB] = "1"  # ohne den Block-Knopf kein Fehler
        self.assertIsNone(psf.pending_stage_config_error())
        os.environ[KNOB] = "1"
        self.assertIsNone(psf.pending_stage_config_error())  # seit 2026-12-22 kombinierbar
        del os.environ[SOLVER_KNOB]
        self.assertIsNone(psf.pending_stage_config_error())
        for ok in (E4_KNOB, CHIP_KNOB, BOOK_KNOB):
            os.environ[ok] = "1"
        self.assertIsNone(psf.pending_stage_config_error())
        os.environ[STAGE_KNOB] = "1"
        self.assertIn(STAGE_KNOB, psf.pending_stage_config_error())
        with self.assertRaises(RuntimeError):
            psf.pending_stage_key()

    def test_key_guard_fires_when_knob_and_config_disagree(self):
        import config
        if config.INPUT_SIZE != 888:
            self.skipTest("Prozess wurde mit gesetztem Knopf gestartet")
        self.assertFalse(psf.pending_stage_key())
        os.environ[KNOB] = "1"  # config bleibt auf 888 gebunden
        with self.assertRaises(RuntimeError):
            psf.pending_stage_key()


class AppendSwitch(_EnvGuard):
    def test_other_widths_are_left_alone_and_wheel_not_called(self):
        fake = _FakeWheel()
        sys.modules["mosaic_rust"] = fake
        for width in (888, 890, 918, 920, 936, 938, 966, 968):
            base = [0.0] * width
            self.assertIs(psf.append_pending_stage(base, {}, width), base)
        self.assertEqual(fake.calls, 0)

    def test_block_widths_append_exactly_the_block(self):
        sys.modules["mosaic_rust"] = _FakeWheel()
        for width in psf.PENDING_STAGE_PY_WIDTHS:
            before = 888 if width - 1187 in (0, 2, 30, 32) else 936
            base = [0.25] * before
            out = psf.append_pending_stage(base, {}, width)
            self.assertEqual(len(out), before + 299, width)
            self.assertEqual(out[:before], base)
            self.assertEqual(out[before:], [0.75] * 299)

    def test_hard_errors(self):
        cases = [
            ("e4_missing_before_1235", _FakeWheel(), lambda: psf.append_pending_stage([0.0] * 888, {}, 1235)),
            ("e4_extra_before_1187", _FakeWheel(), lambda: psf.append_pending_stage([0.0] * 936, {}, 1187)),
            ("chip_already_appended_before_1217", _FakeWheel(),
             lambda: psf.append_pending_stage([0.0] * 918, {}, 1217)),
            ("missing_export", types.ModuleType("mosaic_rust"), lambda: psf.pending_stage_values({})),
            ("wrong_block_length", _FakeWheel(901), lambda: psf.pending_stage_values({})),
        ]
        for name, wheel, call in cases:
            with self.subTest(case=name):
                sys.modules["mosaic_rust"] = wheel
                with self.assertRaises(RuntimeError):
                    call()


class BuildersKeepEngineOrder(unittest.TestCase):
    """Beide Python-Bauer: Basis, E4, Block, Chip-Gedaechtnis, Buchung (`pending_stage::flat_blocks`).
    Der Block kommt aus einem Ersatz der Modulfunktion, damit der Test ohne neues Wheel laeuft."""

    @classmethod
    def setUpClass(cls):
        import mosaic_rust as mr  # Pflicht: Basis, E4, Chip und Buchung kommen aus dem Wheel
        raw = mr.self_play_games(n_games=1, base_sims=8, seed=20261220, num_threads=1, prefix="pendfeat")
        cls.states = [s["state"] for s in json.loads(raw) if isinstance(s.get("state"), dict)]
        cls.mr = mr
        import neural_net
        cls.nn = neural_net

    def test_both_builders_in_engine_order(self):
        nn, mr = self.nn, self.mr
        block = [0.5 + i / 4096.0 for i in range(299)]
        for builder in (nn.state_to_tensor_rust, nn.state_to_tensor_python):
            for s in self.states[::11]:
                js = json.dumps(s)
                t = nn.torch.tensor
                with mock.patch.object(nn, "INPUT_SIZE", 888):
                    base = builder(s).tolist()
                e4 = t(mr.supply_demand_values_from_json(js)).tolist()
                chip = t(mr.chip_memory_values_from_json(js)).tolist()
                booked = t(mr.margin_booked_values_from_json(js)).tolist()
                want = {
                    1187: base + block, 1235: base + e4 + block,
                    1217: base + block + chip, 1265: base + e4 + block + chip,
                    1189: base + block + booked, 1237: base + e4 + block + booked,
                    1219: base + block + chip + booked, 1267: base + e4 + block + chip + booked,
                }
                for width, expected in want.items():
                    with self.subTest(builder=builder.__name__, width=width):
                        with mock.patch.object(nn, "INPUT_SIZE", width), \
                                mock.patch.object(psf, "pending_stage_values", lambda d: list(block)):
                            got = builder(s).tolist()
                        self.assertEqual(len(got), width)
                        self.assertEqual(got, expected)


class CropAndModelWidths(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        import neural_net
        cls.nn = neural_net

    def _crop(self, delivered, model_width):
        flats = self.nn.torch.arange(delivered, dtype=self.nn.torch.float32).unsqueeze(0)
        model = types.SimpleNamespace(flat_branch=[types.SimpleNamespace(in_features=model_width)],
                                      conv=[types.SimpleNamespace(in_channels=4)])
        out, _ = self.nn.crop_features_to_model(model, "2d", flats)
        return out

    def test_valid_cuts(self):
        for delivered, model_width in ((1267, 1235), (1267, 1265), (1267, 936), (1267, 888), (1265, 1235),
                                       (1265, 936), (1219, 1217), (1219, 1187), (1219, 888), (1237, 1235),
                                       (1235, 936), (1187, 888), (1217, 1187), (1219, 1219)):
            with self.subTest(delivered=delivered, model_width=model_width):
                self.assertEqual(self._crop(delivered, model_width).shape[1], model_width)

    def test_cuts_through_a_block_are_refused(self):
        # Eine andere Block-Zusammensetzung ist nie ein Vorderschnitt (E4 fehlt, Block anders gelegen,
        # Buchung steht nicht hinten).
        for delivered, model_width in ((1219, 1189), (1219, 918), (1219, 920), (1187, 936), (1235, 1187),
                                       (1219, 1000), (1267, 1187), (1267, 1237), (1267, 1219), (1265, 1217)):
            with self.subTest(delivered=delivered, model_width=model_width):
                with self.assertRaises(RuntimeError):
                    self._crop(delivered, model_width)

    def test_margin_booked_readout_recognises_the_new_widths(self):
        for w in (1189, 1237, 1219, 1267):
            self.assertTrue(mbf.is_margin_booked_width(w), w)
        for w in (1187, 1235, 1217, 1265):
            self.assertFalse(mbf.is_margin_booked_width(w), w)
        self.assertEqual([mbf.width_without_margin_booked(w) for w in (1189, 1219, 1187)], [1187, 1217, 1187])

    def test_model_accepts_1219_flat_width(self):
        """Das Modell hat an Breite 1219 keine Tabelle, die abweist: `margin_now_from_flat` liest die
        letzten beiden Werte, die Eingangs-Umrechnung skaliert sie."""
        nn = self.nn
        self.assertTrue(nn.is_margin_booked_width(1219))
        self.assertFalse(nn.is_solver_free_width(1219))


class CacheKeys(unittest.TestCase):
    def setUp(self):
        self._saved = {k: os.environ.get(k) for k in ALL_KNOBS}
        for k in ALL_KNOBS:
            os.environ.pop(k, None)
        import config
        self.config = config
        importlib.reload(config)

    def tearDown(self):
        for k, v in self._saved.items():
            os.environ.pop(k, None)
            if v is not None:
                os.environ[k] = v
        importlib.reload(self.config)

    def _keys(self):
        import corpus_dataset
        import file_cache_key
        files = ["data/selfplay_test-a_0001.pkl", "data/selfplay_test-b_0001.pkl"]
        block = file_cache_key.per_file_cache_key(
            "selfplay_test-a_0001.pkl", file_size=1234, value_target_variant="nortv", encoder="2d",
            conjunction_head=False, bootstrap_native=True)
        return corpus_dataset.window_cache_key("data", files).key, block

    def test_knob_moves_both_keys_and_the_width(self):
        w_off, b_off = self._keys()
        os.environ[KNOB] = "1"
        importlib.reload(self.config)
        self.assertEqual(self.config.INPUT_SIZE, 1187)
        w_on, b_on = self._keys()
        self.assertNotEqual(w_on, w_off)
        self.assertNotEqual(b_on, b_off)
        # Mit allen Anhang-Bloecken: 1267, wieder ein eigener Schluessel.
        for k in (E4_KNOB, CHIP_KNOB, BOOK_KNOB):
            os.environ[k] = "1"
        importlib.reload(self.config)
        self.assertEqual(self.config.INPUT_SIZE, 1267)
        w_all, b_all = self._keys()
        self.assertNotIn(w_all, (w_off, w_on))
        self.assertNotIn(b_all, (b_off, b_on))

    def test_default_key_is_unchanged_by_the_new_code(self):
        """Ohne Knopf haengt kein Marker an: Schluessel zweimal gleich und ohne `pendingstage`."""
        self.assertEqual(self.config.INPUT_SIZE, 888)
        self.assertEqual(self._keys(), self._keys())
        import file_cache_key
        self.assertFalse(file_cache_key._pending_stage_key())

    def test_knob_without_config_reload_is_a_hard_error(self):
        os.environ[KNOB] = "1"  # config bleibt auf 888 gebunden
        with self.assertRaises(RuntimeError):
            self._keys()

    def test_config_width_without_knob_is_bitwise_default(self):
        self.assertEqual(self.config.INPUT_SIZE, 888)
        self.assertEqual(self.config._PENDING_STAGE_EXTRA, 0)


class WarmstartInsertion(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        import torch
        cls.torch = torch
        from train import widen_flat_input_weight
        cls.widen = staticmethod(widen_flat_input_weight)

    def test_block_goes_between_base_and_chip_memory(self):
        torch = self.torch
        torch.manual_seed(0)
        old = torch.randn(5, 920)
        new, at = self.widen(old, 1219)
        self.assertEqual(at, 888)
        self.assertEqual(tuple(new.shape), (5, 1219))
        self.assertTrue(torch.equal(new[:, :888], old[:, :888]))
        self.assertTrue(torch.equal(new[:, 888:1187], torch.zeros(5, 299)))
        self.assertTrue(torch.equal(new[:, 1187:1219], old[:, 888:920]))
        # gleiche Ausgabe: alter Vektor gegen neuen mit eingeschobenem Block (beliebige Werte)
        base, chips_booked, block = torch.randn(3, 888), torch.randn(3, 32), torch.rand(3, 299)
        y_old = torch.cat([base, chips_booked], 1) @ old.T
        y_new = torch.cat([base, block, chips_booked], 1) @ new.T
        self.assertTrue(torch.allclose(y_old, y_new, atol=1e-4))

    def test_with_e4_the_block_sits_behind_e4(self):
        torch = self.torch
        old = torch.randn(4, 968)
        new, at = self.widen(old, 1267)
        self.assertEqual(at, 936)
        self.assertTrue(torch.equal(new[:, :936], old[:, :936]))
        self.assertTrue(torch.equal(new[:, 936:1235], torch.zeros(4, 299)))
        self.assertTrue(torch.equal(new[:, 1235:], old[:, 936:]))

    def test_all_pairs_keep_old_columns_at_their_values(self):
        """(alt, neu): jede alte Spalte steht im neuen Gewicht an der Stelle ihres Werts; die Spalten
        des Blocks (und weiterer neuer Bloecke) sind null."""
        torch = self.torch
        pairs = ((888, 1187), (888, 1217), (918, 1217), (890, 1189), (920, 1219), (890, 1219),
                 (936, 1235), (966, 1265), (938, 1237), (968, 1267), (918, 1219 - 2 + 2))
        for old_w, new_w in pairs:
            with self.subTest(old=old_w, new=new_w):
                old = torch.arange(1, old_w + 1, dtype=torch.float32).repeat(2, 1)
                try:
                    new, at = self.widen(old, new_w)
                except SystemExit:
                    # nur die Paare, die schon der Bestand ablehnt (Buchungs-Wechsel), duerfen abbrechen
                    self.assertNotEqual(psf_has_booking(old_w), psf_has_booking(new_w))
                    continue
                self.assertEqual(tuple(new.shape), (2, new_w))
                self.assertEqual(at, 936 if new_w in (1235, 1237, 1265, 1267) else 888)
                # Spalte der Basis (0..887) bleibt, Block-Stelle ist null
                self.assertTrue(torch.equal(new[:, :at], old[:, :at]))
                self.assertTrue(torch.equal(new[:, at:at + 299], torch.zeros(2, 299)))
                # der Rest der alten Spalten (Chip-Gedaechtnis/Buchung) steht ganz hinten, in Reihenfolge
                tail_old = old[:, at:]
                kept = new[:, at + 299:]
                nonzero = kept[:, (kept != 0).any(0)]
                self.assertTrue(torch.equal(nonzero, tail_old))

    def test_refusals(self):
        torch = self.torch
        for old_w, new_w in ((936, 1187), (888, 1235), (918, 1265), (966, 1187), (888, 1219)):
            with self.subTest(old=old_w, new=new_w):
                with self.assertRaises(SystemExit):
                    self.widen(torch.randn(2, old_w), new_w)

    def test_existing_pairs_unchanged(self):
        torch = self.torch
        old = torch.randn(3, 888)
        new, at = self.widen(old, 936)
        self.assertEqual(at, 888)
        self.assertTrue(torch.equal(new, torch.cat([old, torch.zeros(3, 48)], 1)))
        old = torch.randn(3, 890)
        new, at = self.widen(old, 920)
        self.assertEqual(at, 888)


def psf_has_booking(width: int) -> bool:
    return mbf.width_without_margin_booked(width) != width


class ParityWithRealWheel(unittest.TestCase):
    """Nach dem Wheel-Neubau gezielt laufen lassen. Ohne den Export schlaegt die Klasse LAUT fehl
    (kein stiller Skip, CLAUDE.md): ein gruener Lauf ohne Beleg ist der Unfall, den sie verhindert."""

    @classmethod
    def setUpClass(cls):
        import mosaic_rust as mr
        if not hasattr(mr, "pending_stage_values_from_json"):
            raise AssertionError("Wheel ohne pending_stage_values_from_json: Wheel neu bauen und installieren")
        cls.mr = mr
        raw = mr.self_play_games(n_games=1, base_sims=8, seed=20261220, num_threads=1, prefix="pendpar")
        cls.states = [s["state"] for s in json.loads(raw) if isinstance(s.get("state"), dict)]

    def test_no_open_stage_gives_299_zeros(self):
        # Offene Stufe = Record-Feld `pending_stage` (serialize::state_to_json) oder gezogene Stapelplatten.
        closed = [s for s in self.states if not s.get("pending_stage") and not s.get("pending_stack_draw")]
        self.assertGreater(len(closed), 0, "kein Zustand ohne offene Stufe in der Probepartie")
        for s in closed:
            got = psf.pending_stage_values(s)
            self.assertEqual(len(got), 299)
            self.assertEqual(got, [0.0] * 299)

    def test_record_field_sets_the_matching_flag(self):
        # Flags laut Layout in pending_stage.rs: 1 Rotation Auslage, 2 Rotation Stapel, 3 Rueckgabe-Kopf, 4 Mond.
        opened = [s for s in self.states if s.get("pending_stage")]
        self.assertGreater(len(opened), 0, "keine offene Stufe in der Probepartie (Seed wechseln)")
        for s in opened:
            got = psf.pending_stage_values(s)
            stage = s["pending_stage"]
            if stage.get("moon_order"):
                want = (4,)
            elif stage.get("return_order"):
                want = (3,)
            else:
                want = (1, 2)
            self.assertEqual(sum(got[i] for i in (1, 2, 3, 4)), 1.0, stage)
            self.assertEqual(sum(got[i] for i in want), 1.0, stage)

    def test_unreadable_json_is_a_value_error(self):
        with self.assertRaises(ValueError):
            self.mr.pending_stage_values_from_json("{kaputt")


if __name__ == "__main__":
    unittest.main()
