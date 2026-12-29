# -*- coding: utf-8 -*-
"""Bootstrap-Knoepfe in BEIDEN Cache-Schluesseln (PREREG_v35_window.md par.14/par.19.4).

Stolperdraht: die Schluessel ohne Knopf und mit b04 (margin 20) sind die Werte, die der Code vor
dem Bau der Varianten lieferte; faellt einer, sind die liegenden Bloecke und Monolithen nicht mehr
adressierbar. MOSAIC_TD_LAMBDA wird ueber den wirksamen Wert `TD_LAMBDA` geprueft (er wird beim
Import von neural_net gelesen, darum hier per Patch des Namens in beiden Modulen). Die Parameter
des zurueckgebauten Trajektorien-Bootstraps brechen ab.
"""
from __future__ import annotations

import os
import sys
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
for p in (str(ROOT), str(ROOT / "engine" / "py")):
    if p not in sys.path:
        sys.path.insert(0, p)

import corpus_dataset  # noqa: E402
import file_cache_key  # noqa: E402
import neural_net  # noqa: E402
from retired_towers import (RETIRED_BOOTSTRAP_ENV, RETIRED_BOOTSTRAP_SOURCES,  # noqa: E402
                            retired_env_error)

FILES = ["data/selfplay_test-a_0001.pkl", "data/selfplay_test-b_0001.pkl"]
BLOCK_BASENAME = "selfplay_test-a_0001.pkl"
BOOTSTRAP_KNOBS = ("MOSAIC_BOOTSTRAP_SOURCE", "MOSAIC_BOOTSTRAP_MARGIN_SCALE",
                   "MOSAIC_TD_LAMBDA") + RETIRED_BOOTSTRAP_ENV
# (Fenster-Schluessel, Block-Schluessel) vor dem Bau der Varianten, siehe Kopf. Neu gesetzt
# 2026-11-30: NUM_ACTIONS 414 -> 415 (K2, PREREG_entity_search_generations.md par.10.3)
# steht in beiden Schluesseln; alte Bloecke haben die schmalere Policy und sind zu Recht
# nicht mehr adressierbar. Neu gesetzt 2026-12-03 (nur Fenster-Schluessel): Dateiliste als
# Dateinamen statt voller Pfade (docs/pitfalls.md); die Block-Schluessel bleiben.
# Neu gesetzt 2026-12-07 (beide Schluessel): NUM_ACTIONS 415 -> 451 (S1 des Netz-Tilings,
# PREREG_entity_net_tiling.md par.4i-b); 415er-Bloecke und -Monolithe sind zu Recht nicht mehr adressierbar.
# Neu gesetzt 2026-12-11 (nur Block-Schluessel): Dateigroesse `|fsize_v1=<bytes>` im Material
# (Code-Review #23b, file_cache_key.py); der Test rechnet mit file_size=1234.
# Neu gesetzt 2026-12-28 (beide Schluessel): `featsrc_rust` steht immer im Material, seit der
# Python-Merkmalsbauer entfernt ist; die Werte sind die, die der Code davor mit
# MOSAIC_FEATURES_FROM_RUST=1 lieferte.
# Neu gesetzt 2026-12-30 (beide Schluessel): `policy_raw_v1` statt des Exponenten, seit das
# Quadrieren des Policy-Ziels ausgebaut ist (PREREG_net_search_design_review.md).
LEGACY_KEYS = {
    "stock": ({}, ("00a6846f65c4", "cc1aa3aa2214")),
    "b04_margin_20": ({"MOSAIC_BOOTSTRAP_SOURCE": "margin", "MOSAIC_BOOTSTRAP_MARGIN_SCALE": "20"},
                      ("d4a17108c398", "b9fb045e662c")),
}
def env_with(**env):
    clean = {k: v for k, v in os.environ.items() if k not in BOOTSTRAP_KNOBS}
    clean.update(env)
    return mock.patch.dict(os.environ, clean, clear=True)


def window_key():
    return corpus_dataset.window_cache_key("data", FILES, value_target_variant="nortv",
                                           encoder="2d")


def block_material_and_key():
    """Block-Schluessel plus das Material, aus dem er gehasht wird (md5 wird
    abgefangen, damit der Test den Marker im Text sehen kann)."""
    import hashlib
    seen = {}

    def spy(data):
        seen["material"] = data.decode()
        return hashlib.new("md5", data)

    # per_file_cache_key importiert hashlib lokal und ruft hashlib.md5 einmal.
    with mock.patch.object(hashlib, "md5", spy):
        key = file_cache_key.per_file_cache_key(BLOCK_BASENAME, file_size=1234, value_target_variant="nortv", encoder="2d",
                                                bootstrap_native=True)
    return seen["material"], key


class LegacyKeysUnchanged(unittest.TestCase):
    def test_stock_and_existing_arms_keep_their_keys(self):
        for name, (env, (want_window, want_block)) in LEGACY_KEYS.items():
            with self.subTest(arm=name), env_with(**env):
                self.assertEqual(window_key().key, want_window)
                self.assertEqual(block_material_and_key()[1], want_block)


class MarkersInBothKeys(unittest.TestCase):
    def test_td_lambda_marks_both_keys_only_off_default(self):
        for value, marker in ((0.5, None), (0.7, "tdlambda0.7")):
            with self.subTest(td_lambda=value), env_with(), \
                    mock.patch.object(corpus_dataset, "TD_LAMBDA", value), \
                    mock.patch.object(neural_net, "TD_LAMBDA", value):
                wk = window_key()
                material, bk = block_material_and_key()
                if marker is None:
                    self.assertNotIn("tdlambda", wk.material)
                    self.assertNotIn("tdlambda", material)
                    self.assertEqual((wk.key, bk), LEGACY_KEYS["stock"][1])
                else:
                    self.assertIn("+" + marker + "_v1", wk.material)
                    self.assertIn("|" + marker + "_v1", material)
                    self.assertNotEqual(wk.key, LEGACY_KEYS["stock"][1][0])
                    self.assertNotEqual(bk, LEGACY_KEYS["stock"][1][1])


class RetiredTrajectoryKnobs(unittest.TestCase):
    def test_retired_source_and_parameters_abort(self):
        cases = [{"MOSAIC_BOOTSTRAP_SOURCE": s} for s in RETIRED_BOOTSTRAP_SOURCES]
        cases += [{name: "1"} for name in RETIRED_BOOTSTRAP_ENV]
        for env in cases:
            with self.subTest(env=env), env_with(**env):
                with self.assertRaises(ValueError):
                    window_key()
                self.assertIsNotNone(retired_env_error(env))


if __name__ == "__main__":
    unittest.main()
