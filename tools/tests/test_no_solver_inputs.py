# -*- coding: utf-8 -*-
"""S4-Eingangsvariante ohne Loeser-Werte, Python-Teil
(`evaluations/PREREG_entity_net_tiling.md` par.4i-f, Inventur `docs/solver_inputs_inventory.md`).

Geprueft wird:

1. `config`: Breite 796 (und die Kombinationen mit E4, Chip-Gedaechtnis, Rundenabrechnung), die
   Bestandsbreite `LEGACY_INPUT_SIZE`, Stelle des Gegner-Punktestands (139 statt 140). Der Knopf wird
   beim Import gebunden, darum je Fall ein Unterprozess.
2. Encoder-Zwilling: Vektor mit Knopf = Vektor ohne Knopf minus genau die 92 Stellen
   `neural_net.SOLVER_INPUT_INDICES`, Reihenfolge der uebrigen unveraendert. (Die Stellen selbst
   bewacht der Rust-Test `solver_free_vector_is_legacy_minus_the_solver_values`; Rust gegen Python
   im Bestand bewacht die vorhandene Paritaetspruefung, damit gilt die Gleichheit ueber beide.)
3. Cache-Schluessel: der Marker `nosolverinputs_v1` steht im Fenster- UND im Block-Schluessel, nur wenn
   der Knopf exakt "1" ist; Knopf und `config` muessen uebereinstimmen (sonst harter Fehler).
4. Warmstart: `train.narrow_flat_input_weight` im Modus `fresh` (None) und `slice` (92 Spalten
   gestrichen, Rest uebernommen, Reihenfolge erhalten); falsche Breiten brechen ab. Dazu der
   Vorderschnitt-Waechter `neural_net._check_flat_crop_keeps_blocks`: Breiten mit und ohne Loeser-Werte
   sind nie gegenseitig ein Vorderschnitt.

Stil unittest. Der Zwilling-Test (2) braucht das installierte Wheel (Zustand aus `PyGame`).
"""
from __future__ import annotations

import json
import os
import subprocess
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO))

KNOB = "MOSAIC_NO_SOLVER_INPUTS"
OTHER_KNOBS = ("MOSAIC_SUPPLY_DEMAND_FEATURES", "MOSAIC_CHIP_MEMORY_FEATURES", "MOSAIC_MARGIN_NOW_BOOKED")
PRELUDE = (
    "import sys, json\n"
    f"sys.path.insert(0, {str(REPO / 'engine' / 'py')!r})\n"
    f"sys.path.insert(0, {str(REPO)!r})\n"
)


def run_py(code: str, **env):
    """Fuehrt `code` in einem frischen Prozess aus (Knoepfe werden beim Import gebunden) und gibt das JSON
    der letzten Ausgabezeile zurueck."""
    base = {k: v for k, v in os.environ.items() if k != KNOB and k not in OTHER_KNOBS}
    base.update(env)
    out = subprocess.run([sys.executable, "-X", "utf8", "-c", PRELUDE + code], env=base, cwd=str(REPO),
                         capture_output=True, text=True, encoding="utf-8")
    if out.returncode != 0:
        raise AssertionError(f"Unterprozess scheiterte ({out.returncode}):\n{out.stderr[-2000:]}")
    return json.loads(out.stdout.strip().splitlines()[-1])


class ConfigWidths(unittest.TestCase):
    CODE = ("import config\n"
            "print(json.dumps([config.INPUT_SIZE, config.LEGACY_INPUT_SIZE, config.NO_SOLVER_INPUTS,"
            " config.FLAT_OPP_SCORE_INDEX, config.FLAT_EGO_SCORE_INDEX]))")

    def test_config_widths_by_knob(self):
        with self.subTest(case="without_knob_nothing_changes"):
            self.assertEqual(run_py(self.CODE), [888, 888, False, 140, 88])
            self.assertEqual(run_py(self.CODE, **{KNOB: "0"}), [888, 888, False, 140, 88], "nur exakt '1' schaltet")
        with self.subTest(case="with_knob_width_is_smaller_by_the_removed_values"):
            self.assertEqual(run_py(self.CODE, **{KNOB: "1"}), [796, 888, True, 139, 88])
        with self.subTest(case="with_all_other_blocks"):
            env = {KNOB: "1", "MOSAIC_SUPPLY_DEMAND_FEATURES": "1", "MOSAIC_CHIP_MEMORY_FEATURES": "1",
                   "MOSAIC_MARGIN_NOW_BOOKED": "1"}
            got = run_py(self.CODE, **env)
            self.assertEqual(got[:3], [876, 968, True])  # 888 + 48 + 30 + 2 = 968, minus 92

    def test_widths_mirror_rust(self):
        import re
        text = (REPO / "engine" / "src" / "features.rs").read_text(encoding="utf-8")
        self.assertIsNotNone(re.search(r"pub const SOLVER_INPUT_VALUES: usize = 2 \+ TILING_PROJECTION_VALUES;", text))
        import config
        import neural_net
        self.assertEqual(config.SOLVER_INPUT_VALUES, 92)
        self.assertEqual(len(neural_net.SOLVER_INPUT_INDICES), config.SOLVER_INPUT_VALUES)
        self.assertEqual(neural_net.TILING_PROJECTION_VALUES, 90)


class EncoderTwin(unittest.TestCase):
    CODE = (
        "import mosaic_rust, neural_net\n"
        "g = mosaic_rust.PyGame(('a', 'b'), 0, 3)\n"
        "g.ai_start_tile_json(1, 5); g.ai_start_tile_json(0, 5)\n"
        "out = []\n"
        "for i in range(60):\n"
        "    if g.is_over(): break\n"
        "    if i % 6 == 0:\n"
        "        v = neural_net.state_to_tensor(json.loads(g.state_json()))\n"
        "        out.append([float(x) for x in v])\n"
        "    g.ai_step_json(5, False)\n"
        "print(json.dumps(out))\n"
    )

    def test_twin_and_positions_carry_values(self):
        import neural_net
        off = run_py(self.CODE)   # ein Lauf fuer beide Pruefungen
        with self.subTest(case="knob_vector_is_legacy_vector_without_the_92_positions"):
            on = run_py(self.CODE, **{KNOB: "1"})
            self.assertGreaterEqual(len(off), 5)
            self.assertEqual(len(off), len(on))
            drop = set(neural_net.SOLVER_INPUT_INDICES)
            for i, (a, b) in enumerate(zip(off, on)):
                self.assertEqual(len(a), 888, f"Zustand {i}: Bestandsbreite")
                self.assertEqual(len(b), 796, f"Zustand {i}: Variantenbreite")
                self.assertEqual([x for j, x in enumerate(a) if j not in drop], b, f"Zustand {i}")
        with self.subTest(case="with_pending_stage_block_1187_minus_92"):
            # Seit 2026-12-22: der Zwischenstufen-Block (299) ist mit der Variante kombinierbar.
            env = {"MOSAIC_PENDING_STAGE_FEATURES": "1", "MOSAIC_FEATURES_FROM_RUST": "1"}
            full = run_py(self.CODE, **env)
            free = run_py(self.CODE, **env, **{KNOB: "1"})
            self.assertEqual(len(full), len(free))
            drop = set(neural_net.SOLVER_INPUT_INDICES)
            for i, (a, b) in enumerate(zip(full, free)):
                self.assertEqual(len(a), 1187, f"Zustand {i}")
                self.assertEqual(len(b), 1095, f"Zustand {i}")
                self.assertEqual([x for j, x in enumerate(a) if j not in drop], b, f"Zustand {i}")
        with self.subTest(case="the_removed_positions_are_not_constant_in_the_legacy_vector"):
            # Nachweis, dass die Stellen etwas tragen (sonst waere die Streichung ein leerer Test).
            self.assertTrue(any(v[j] != 0.0 for v in off for j in neural_net.SOLVER_INPUT_INDICES))

    def test_drop_helper_on_tensor_and_list(self):
        import torch
        import neural_net
        base = list(range(888))
        out = neural_net.drop_solver_values(base)
        self.assertEqual(len(out), 796)
        self.assertEqual(out, [x for x in base if x not in set(neural_net.SOLVER_INPUT_INDICES)])
        self.assertEqual(neural_net.drop_solver_values(torch.tensor(base, dtype=torch.float32)).tolist(),
                         [float(x) for x in out])


class CacheKeys(unittest.TestCase):
    CODE = (
        "import corpus_dataset, file_cache_key\n"
        "wk = corpus_dataset.window_cache_key('data', ['data/selfplay_test-a_0001.pkl'],"
        " value_target_variant='nortv', encoder='2d', conjunction_head=False)\n"
        "bk = file_cache_key.per_file_cache_key('selfplay_test-a_0001.pkl', file_size=1234,"
        " value_target_variant='nortv', encoder='2d', conjunction_head=False, bootstrap_native=True)\n"
        "print(json.dumps([wk.material, wk.key, bk]))\n"
    )

    def test_marker_in_both_keys(self):
        with self.subTest(case="marker_in_both_keys_only_when_set"):
            off_m, off_k, off_b = run_py(self.CODE)
            zero_m, zero_k, zero_b = run_py(self.CODE, **{KNOB: "0"})
            on_m, on_k, on_b = run_py(self.CODE, **{KNOB: "1"})
            self.assertNotIn("nosolverinputs", off_m)
            self.assertEqual((off_k, off_b), (zero_k, zero_b), "nur exakt '1' schaltet")
            self.assertIn("+nosolverinputs_v1", on_m)
            self.assertNotEqual(off_k, on_k)
            self.assertNotEqual(off_b, on_b)
        with self.subTest(case="block_key_material_carries_the_marker"):
            text = (REPO / "engine" / "py" / "file_cache_key.py").read_text(encoding="utf-8")
            self.assertIn('material += "|nosolverinputs_v1"', text)

    def test_knob_and_config_must_agree(self):
        code = ("import file_cache_key\n"
                "try:\n"
                "    file_cache_key._no_solver_inputs_key(); print(json.dumps('no error'))\n"
                "except RuntimeError:\n"
                "    print(json.dumps('error'))\n")
        code_mismatch = "import os, config\nos.environ['MOSAIC_NO_SOLVER_INPUTS'] = '1'\n" + code
        self.assertEqual(run_py(code_mismatch), "error")
        self.assertEqual(run_py(code, **{KNOB: "1"}), "no error")
        self.assertEqual(run_py(code), "no error")


class Warmstart(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        import train
        cls.train = train

    def test_warmstart(self):
        with self.subTest(case="slice_drops_exactly_the_solver_columns"):
            import torch
            import neural_net
            w = torch.arange(888, dtype=torch.float32).repeat(5, 1) + torch.arange(5).unsqueeze(1) * 1000
            got = self.train.narrow_flat_input_weight(w, 796, "slice")
            self.assertEqual(tuple(got.shape), (5, 796))
            keep = [i for i in range(888) if i not in set(neural_net.SOLVER_INPUT_INDICES)]
            self.assertTrue(torch.equal(got, w[:, keep]))
        with self.subTest(case="fresh_returns_none_and_wrong_widths_abort"):
            import torch
            w = torch.zeros(4, 888)
            self.assertIsNone(self.train.narrow_flat_input_weight(w, 796, "fresh"))
            with self.assertRaises(SystemExit):
                self.train.narrow_flat_input_weight(w, 800, "slice")
            with self.assertRaises(SystemExit):
                self.train.narrow_flat_input_weight(torch.zeros(4, 794), 702, "slice")
        with self.subTest(case="mode_env"):
            from unittest import mock
            with mock.patch.dict(os.environ, {}, clear=False):
                os.environ.pop("MOSAIC_NO_SOLVER_WARMSTART", None)
                self.assertEqual(self.train.solver_free_warmstart_mode(), "fresh")
            with mock.patch.dict(os.environ, {"MOSAIC_NO_SOLVER_WARMSTART": "slice"}):
                self.assertEqual(self.train.solver_free_warmstart_mode(), "slice")
            with mock.patch.dict(os.environ, {"MOSAIC_NO_SOLVER_WARMSTART": "zero"}):
                with self.assertRaises(SystemExit):
                    self.train.solver_free_warmstart_mode()


class ModelWidthReaders(unittest.TestCase):
    """Das Modell entscheidet an seiner BREITE, nicht am Knopf des laufenden Prozesses."""

    def test_width_tables(self):
        import neural_net as nn
        import margin_booked_features as mbf
        free = [796, 844, 826, 874, 798, 846, 828, 876]
        legacy = [888, 936, 918, 966, 890, 938, 920, 968, 1187, 1235, 1217, 1265, 1189, 1237, 1219, 1267]
        for w in free:
            self.assertTrue(nn.is_solver_free_width(w), w)
        for w in legacy + [794, 884, 755]:
            self.assertFalse(nn.is_solver_free_width(w), w)
        self.assertEqual(tuple(mbf.MARGIN_BOOKED_WIDTHS), (890, 938, 920, 968, 1189, 1237, 1219, 1267))
        self.assertEqual(mbf.MARGIN_BOOKED_WIDTHS_NO_SOLVER, (798, 846, 828, 876, 1097, 1145, 1127, 1175))
        self.assertEqual(mbf._SOLVER_INPUT_VALUES, 92)
        for w in (798, 846, 828, 876, 890, 968):
            self.assertTrue(mbf.is_margin_booked_width(w), w)
            self.assertEqual(mbf.width_without_margin_booked(w), w - 2)
        for w in (796, 888, 844, 936):
            self.assertFalse(mbf.is_margin_booked_width(w), w)

    def test_margin_now_reads_the_opponent_score_one_slot_earlier_on_free_widths(self):
        import types
        import torch
        import neural_net as nn
        read = nn.Mosaic2DNet.margin_now_from_flat

        def m_now(width):
            x = torch.zeros(1, width)
            x[0, 88] = 0.17
            x[0, 139] = 0.29   # Variante
            x[0, 140] = 0.99   # Bestand
            if width in (798, 890):
                x[0, width - 2] = -0.06
                x[0, width - 1] = -0.02
            return float(read(types.SimpleNamespace(input_size=width), x))

        self.assertEqual(m_now(796), 17.0 - 29.0)
        self.assertEqual(m_now(798), 17.0 - 29.0 - 6.0 + 2.0)
        self.assertEqual(m_now(888), 17.0 - 99.0)
        self.assertEqual(m_now(890), 17.0 - 99.0 - 6.0 + 2.0)


class CropGuard(unittest.TestCase):
    def test_with_and_without_solver_values_are_never_a_front_cut(self):
        import neural_net as nn
        chk = nn._check_flat_crop_keeps_blocks
        chk(796, 796)
        chk(888, 888)
        chk(876, 844)   # innerhalb der Variante
        chk(876, 796)
        for delivered, model in ((888, 796), (796, 888), (876, 794), (968, 876), (876, 936), (796, 755)):
            with self.subTest(delivered=delivered, model=model):
                with self.assertRaises(RuntimeError):
                    chk(delivered, model)
        chk(936, 888)   # Bestand unveraendert
        chk(888, 794)   # Bestand unveraendert (Alt-Modell)


if __name__ == "__main__":
    unittest.main()
