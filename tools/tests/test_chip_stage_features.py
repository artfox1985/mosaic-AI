# -*- coding: utf-8 -*-
"""S3 des Netz-Tilings: Eingangsblock "offene Chip-Stufe" und bedingtes Lernziel
(`evaluations/PREREG_entity_net_tiling.md` par.4i-h-7).

1. Block: Layout, Spiegel zu `engine/src/chip_stage.rs` (Quelltext-Konstanten,
   gleiches festgenageltes Beispiel wie `chip_stage::tests::pinned_vector_for_python_mirror`),
   Breiten, `append_chip_stage` (nur an Block-Breiten, Laengenpruefung).
2. Knopf: nur exakt "1", Konfig-Fehler mit `MOSAIC_MARGIN_NOW_BOOKED`, ohne Knopf
   unveraenderte Breite, in BEIDEN Cache-Schluesseln (Marker `chipstage_v1`).
3. Zerlegung: `chip_conditional_target` je Teilschritt (naechste ID, Maske), Aufhoeren ohne
   Teilschritte, `chip_stage_append_rows` kopiert die Wurzel-Zeile, ersetzt Block, Ziel, Maske.

Stil unittest (pre-commit-Hook laeuft `unittest discover`).
"""
from __future__ import annotations

import os
import re
import sys
import unittest
from pathlib import Path
from unittest import mock

import numpy as np

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO))

import chip_stage_features as csf  # noqa: E402
import chip_stage_target as cst  # noqa: E402
import corpus_dataset  # noqa: E402
import file_cache_key  # noqa: E402
from test_chip_policy_target import chip, chips_record, stop_record  # noqa: E402

RS = REPO / "engine" / "src" / "chip_stage.rs"
KNOB = "MOSAIC_CHIP_STAGE_FEATURES"


def _env(**extra):
    env = {k: v for k, v in os.environ.items()
           if k not in (KNOB, "MOSAIC_CHIP_POLICY", "MOSAIC_MARGIN_NOW_BOOKED")}
    env.update(extra)
    return env


def data_for_pinned():
    """Dasselbe Beispiel wie `chip_stage.rs::tests::state()`: Spieler 1 am Zug mit
    Rot, Rot, Blau+Rot; Spieler 0 mit Gelb."""
    return {"current_player": 1, "players": [
        {"bonus_chips": [chip("gelb")]},
        {"bonus_chips": [chip("rot"), chip("rot"), chip("blau", "rot")]}]}


class Block(unittest.TestCase):
    def test_layout_and_widths(self):
        with self.subTest(case="layout_matches_rust_source"):
            text = RS.read_text(encoding="utf-8")
            self.assertIn("pub const CHIP_STAGE_ROWS: usize = 6;", text)
            self.assertIn("pub const KIND_NORM: f32 = 2.0;", text)
            self.assertEqual((csf.CHIP_STAGE_ROWS, csf.CHIP_STAGE_VALUES, csf.TAKEN_OFFSET,
                              csf.HAND_OFFSET), (6, 36, 6, 21))
            self.assertEqual(csf.KIND_NORM, 2.0)
        with self.subTest(case="widths"):
            self.assertEqual(csf.CHIP_STAGE_PY_WIDTHS, (924, 972, 954, 1002))
            for w in csf.CHIP_STAGE_PY_WIDTHS:
                self.assertEqual(csf.width_without_chip_stage(w), w - 36)
            for w in (888, 936, 918, 966, 890, 938, 920, 968):
                self.assertEqual(csf.width_without_chip_stage(w), w)

    def test_values(self):
        # Pinned: gleiches Beispiel wie `chip_stage::tests::pinned_vector_for_python_mirror`.
        with self.subTest(case="pinned_vector_matches_rust_test"):
            v = csf.chip_stage_values(data_for_pinned(), (1, 2, [2, 2]))
            want = [0.0] * 36
            want[2] = 1.0
            want[csf.TAKEN_OFFSET + 2] = 1.0
            want[csf.HAND_OFFSET + 2] = 1.0
            want[csf.HAND_OFFSET + 6] = 0.5
            self.assertEqual(v, want)
        with self.subTest(case="without_stage_only_the_hand_of_the_current_player"):
            v = csf.chip_stage_values(data_for_pinned())
            want = [0.0] * 36
            want[csf.HAND_OFFSET + 2] = 1.0
            want[csf.HAND_OFFSET + 6] = 0.5
            self.assertEqual(v, want)

    def test_append_only_on_block_widths_and_checks_length(self):
        base = [0.0] * 888
        self.assertIs(csf.append_chip_stage(base, data_for_pinned(), 888), base)
        out = csf.append_chip_stage(base, data_for_pinned(), 924)
        self.assertEqual(len(out), 924)
        self.assertEqual(out[888:], csf.chip_stage_values(data_for_pinned()))
        with self.assertRaises(RuntimeError):
            csf.append_chip_stage([0.0] * 100, data_for_pinned(), 924)


class Knob(unittest.TestCase):
    def test_knob_in_process(self):
        with self.subTest(case="only_exact_one"):
            for val, want in (("1", True), ("0", False), ("true", False), ("", False)):
                with mock.patch.dict(os.environ, _env(**{KNOB: val}), clear=True):
                    self.assertEqual(csf.chip_stage_features_active(), want, val)
            with mock.patch.dict(os.environ, _env(), clear=True):
                self.assertFalse(csf.chip_stage_features_active())
                self.assertIsNone(csf.chip_stage_config_error())
        with self.subTest(case="not_combinable_with_margin_booked"):
            with mock.patch.dict(os.environ, _env(**{KNOB: "1", "MOSAIC_MARGIN_NOW_BOOKED": "1"}),
                                 clear=True):
                self.assertIsNotNone(csf.chip_stage_config_error())
        with self.subTest(case="key_gleichlauf_error_and_default_off"):
            with mock.patch.dict(os.environ, _env(), clear=True):
                self.assertFalse(csf.chip_stage_key())
            # Knopf gesetzt, aber config bereits ohne Block gebunden: harter Fehler.
            with mock.patch.dict(os.environ, _env(**{KNOB: "1"}), clear=True):
                with self.assertRaises(RuntimeError):
                    csf.chip_stage_key()

    def test_config_width_follows_the_knob(self):
        import subprocess
        code = "import config; print(config.INPUT_SIZE)"
        base = subprocess.run([sys.executable, "-c", code], cwd=REPO, env=_env(), capture_output=True,
                              text=True).stdout.strip()
        on = subprocess.run([sys.executable, "-c", code], cwd=REPO, env=_env(**{KNOB: "1"}),
                            capture_output=True, text=True).stdout.strip()
        self.assertEqual(int(on), int(base) + 36)


class KnobInBothCacheKeys(unittest.TestCase):
    FILES = ["data/selfplay_test-a_0001.pkl", "data/selfplay_test-b_0001.pkl"]

    def _keys(self):
        wk = corpus_dataset.window_cache_key("data", self.FILES, value_target_variant="nortv", encoder="2d",
                                             conjunction_head=False)
        block = file_cache_key.per_file_cache_key("selfplay_test-a_0001.pkl", file_size=1234,
                                                  value_target_variant="nortv", encoder="2d",
                                                  conjunction_head=False, bootstrap_native=True)
        return wk, block

    def test_default_off_and_marker_when_on(self):
        with mock.patch.dict(os.environ, _env(), clear=True):
            off = self._keys()
        with mock.patch.dict(os.environ, _env(), clear=True), \
                mock.patch("chip_stage_features.chip_stage_key", return_value=True):
            on = self._keys()
        self.assertNotEqual(off[0], on[0], "Fenster-Schluessel")
        self.assertNotEqual(off[1], on[1], "Block-Schluessel")
        # Der Schluessel liest die Umgebung selbst, kein Parameter (env-gekoppelt).
        import inspect
        self.assertEqual(len(inspect.signature(file_cache_key._chip_stage_key).parameters), 0)


class Decomposition(unittest.TestCase):
    ENV = {"MOSAIC_CHIP_POLICY": "1", KNOB: "1"}

    def test_enabled_needs_both_knobs(self):
        with mock.patch.dict(os.environ, _env(**self.ENV), clear=True):
            self.assertTrue(cst.chip_stage_target_enabled())
        for only in ({"MOSAIC_CHIP_POLICY": "1"}, {KNOB: "1"}, {}):
            with mock.patch.dict(os.environ, _env(**only), clear=True):
                self.assertFalse(cst.chip_stage_target_enabled(), only)

    def test_conditional_target(self):
        with self.subTest(case="chips_record_gives_root_row_and_substeps"):
            # Reihe 2 (Rot, 2 fehlen... Fixture): gueltige Mengen (1,2,2,2,2) und (2,2,2,2), gewaehlt (2,2,2,2).
            root, legal, subs = cst.chip_conditional_target(chips_record())
            self.assertEqual(root, {397: 1.0})
            self.assertEqual(legal, [1, 397])
            self.assertEqual(len(subs), 5)
            stages = [s[0] for s in subs]
            self.assertEqual(stages, [(0, 2, ()), (0, 2, (2,)), (0, 2, (2, 2)), (0, 2, (2, 2, 2)),
                                      (0, 2, (2, 2, 2, 2))])
            nxt = [list(s[1])[0] for s in subs]
            self.assertEqual(nxt, [453, 453, 453, 453, 466])
            # Maske am Anfang: beide Mengen beginnen mit Art 1 oder Art 2.
            self.assertEqual(subs[0][2], [452, 453])
            # Nach vier Rot: Abschluss (Menge gueltig), Fortsetzung mit Gelb? (1,2,2,2,2) beginnt mit 1: nein.
            self.assertEqual(subs[4][2], [466])
            for _, probs, legal_ids in subs:
                self.assertAlmostEqual(sum(probs.values()), 1.0)
                self.assertTrue(set(probs) <= set(legal_ids))
        with self.subTest(case="prefix_that_is_valid_and_extendable_has_confirm_and_kind"):
            hand = [chip("rot")] * 4 + [chip("gelb")]
            rec = chips_record(kinds=(1, 2, 2, 2, 2), hand=hand)
            _, _, subs = cst.chip_conditional_target(rec)
            self.assertEqual([list(s[1])[0] for s in subs], [452, 453, 453, 453, 453, 466])
            self.assertEqual(subs[0][2], [452, 453])
        with self.subTest(case="stop_record_has_no_substeps_and_no_target_otherwise"):
            root, legal, subs = cst.chip_conditional_target(stop_record(valid_rows=(2, 4)))
            self.assertEqual((root, legal, subs), ({1: 1.0}, [1, 397, 399], []))
            self.assertIsNone(cst.chip_conditional_target(chips_record(chooser="solver")))
            self.assertIsNone(cst.chip_conditional_target(chips_record(kinds=(2, 2))))

    def test_append_rows_copies_root_and_sets_block_target_mask(self):
        n = 467
        width = 924
        states = [np.arange(width, dtype=np.float32)]
        pol = [np.zeros(n, dtype=np.float32)]
        masks = [np.zeros(n, dtype=np.float32)]
        polw = [np.float32(1.0)]
        values = [np.float32(0.25)]
        rk = [np.float32(1.0)]
        rq = [np.float32(1.0)]
        vw = [np.float32(1.0)]
        target = cst.chip_conditional_target(chips_record())
        cst.chip_stage_apply_root(target, pol[-1], masks[-1])
        self.assertEqual(float(pol[0][397]), 1.0)
        self.assertEqual(np.flatnonzero(masks[0]).tolist(), [1, 397])
        added = cst.chip_stage_append_rows(
            target, dict(states=states, policies=pol, masks=masks, polw=polw, values=values,
                         ranking_mask=rk, root_q_mask=rq, value_weights=vw, planes=None), chips_record()["state"])
        self.assertEqual(added, 5)
        self.assertEqual({len(x) for x in (states, pol, masks, polw, values, rk, rq, vw)}, {6})
        # "zusammen eins": Policy-Gewicht verteilt, Wertgewicht nur auf der Wurzel
        self.assertAlmostEqual(sum(float(x) for x in polw), 1.0, places=6)
        self.assertAlmostEqual(float(polw[0]), 1.0 / 6, places=6)
        self.assertEqual(float(vw[0]), 1.0)
        np.testing.assert_array_equal(states[0], np.arange(width, dtype=np.float32), "Wurzel unberuehrt")
        for i in range(1, 6):
            np.testing.assert_array_equal(states[i][:888], states[0][:888])
            self.assertEqual(float(states[i][888 + 2]), 1.0, "Reihe 2 gewaehlt")
            self.assertEqual(float(values[i]), 0.25)
            self.assertAlmostEqual(float(polw[i]), 1.0 / 6, places=6)
            self.assertEqual(float(vw[i]), 0.0)
            self.assertEqual(float(rk[i]), 0.0)
            self.assertEqual(float(rq[i]), 0.0)
        self.assertEqual(int(np.argmax(pol[5])), 466)
        self.assertEqual(np.flatnonzero(masks[5]).tolist(), [466])
        taken = states[3][888 + 6: 888 + 21]
        self.assertEqual(float(taken[2]), 1.0, "zwei Rot genommen: 2 / 2")

    def test_append_rows_refusals(self):
        target = cst.chip_conditional_target(chips_record())
        cases = [("refuses_width_without_block",
                  dict(states=[np.zeros(888, np.float32)], policies=[np.zeros(467, np.float32)],
                       masks=[np.zeros(467, np.float32)], polw=[np.float32(1.0)],
                       value_weights=[np.float32(1.0)])),
                 ("requires_value_weights",
                  dict(states=[np.zeros(924, np.float32)], policies=[np.zeros(467, np.float32)],
                       masks=[np.zeros(467, np.float32)], polw=[np.float32(1.0)]))]
        for name, cols in cases:
            with self.subTest(case=name):
                with self.assertRaises(RuntimeError):
                    cst.chip_stage_append_rows(target, cols, chips_record()["state"])


if __name__ == "__main__":
    unittest.main()
