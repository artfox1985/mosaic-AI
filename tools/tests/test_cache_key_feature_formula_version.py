"""Waechter: die Merkmals-FORMEL und die Merkmals-QUELLE stehen in BEIDEN
Cache-Schluesseln -- im Block-Schluessel (`engine/py/file_cache_key.py`) und im
Fenster-Schluessel (`corpus_dataset.window_cache_key`).

DER BEFUND, der das ausgeloest hat (PREREG_rust_data_layer.md par.9/par.9a,
Nutzer-Entscheid 2026-09-17 "Weg (1)"): der A2-Phantom-Fix vom 2026-09-12
(Commit 2a0cf4bf) hat `provocation::remaining_colors` geaendert. Davon haengen
zwei GESPEICHERTE Groessen ab, `cell_reachable_mask` (Planes-Kanal 76) und
`col_f_max` (6 Flachvektor-Werte). Bloecke werden MEMOISIERT, und damals
entschied ein Schalter, welcher Bauer (Python oder Rust) den Inhalt lieferte.
Seit 2026-12-28 gibt es nur den Rust-Bauer; die Schluessel tragen seinen Marker
`featsrc_rust` fest, damit Caches des Rust-Wegs ihren Namen behalten.

WAS DIESER TEST FESTNAGELT:
  (a) beide Schluessel aendern sich, wenn `config.FEATURE_FORMULA_VERSION`
      hochgezogen wird (die Regel dazu steht in `config.py`);
  (b) der Fenster-Schluessel traegt den Marker `+featsrc_rust` auch ohne jede
      Umgebungsvariable.

Warum BEIDE: ein Knopf, der nur in einem der zwei Schluessel steht, ist der
Fehler vom 2026-09-14 -- b03 trainierte mit, validierte ohne die
Spezialfeld-Kanaele.
"""
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", ".."))
sys.path.insert(0, os.path.join(os.path.dirname(__file__), "..", "..", "engine", "py"))

import config  # noqa: E402
import corpus_dataset  # noqa: E402
from file_cache_key import per_file_cache_key  # noqa: E402

FILES = ["selfplay_featfmt_a.pkl", "selfplay_featfmt_b.pkl"]
WINDOW_KW = dict(value_target_variant="nortv", encoder="2d")
BLOCK_KW = dict(file_size=1234, value_target_variant="nortv", encoder="2d",
                bootstrap_native=True)

# Knoepfe, die beide Schluessel sonst mitfaerben -- fuer den Test ausgeraeumt,
# damit die Aussage nur an der Formelversion bzw. der Merkmalsquelle haengt.
NEUTRAL = ("MOSAIC_CARRIER_MANIFEST",
           "MOSAIC_SPECIAL_PLANES_OFF", "MOSAIC_DATA_EXCLUDE")


class _CleanEnv:
    """Setzt die datenwirksamen Knoepfe auf einen definierten Stand und stellt
    den Bestand danach wieder her (kein Seiteneffekt auf andere Tests)."""

    def __init__(self, **values):
        self.values = values
        self.vorher = {}

    def __enter__(self):
        for name in NEUTRAL:
            self.vorher[name] = os.environ.get(name)
            os.environ.pop(name, None)
        for name, value in self.values.items():
            self.vorher.setdefault(name, os.environ.get(name))
            os.environ[name] = value
        return self

    def __exit__(self, *_):
        for name, value in self.vorher.items():
            if value is None:
                os.environ.pop(name, None)
            else:
                os.environ[name] = value
        return False


def _block_key():
    return per_file_cache_key(FILES[0], **BLOCK_KW)


def _window_key():
    return corpus_dataset.window_cache_key("data", FILES, **WINDOW_KW).key


class TestFeatureFormulaVersionInBothKeys(unittest.TestCase):
    def test_version_bump_changes_both_keys(self):
        """(a) Eine hochgezogene Formelversion trennt alte von neuer Semantik."""
        original = config.FEATURE_FORMULA_VERSION
        with _CleanEnv():
            vorher_block, vorher_window = _block_key(), _window_key()
            try:
                config.FEATURE_FORMULA_VERSION = original + "-TESTBUMP"
                nachher_block, nachher_window = _block_key(), _window_key()
            finally:
                config.FEATURE_FORMULA_VERSION = original
            again_block, again_window = _block_key(), _window_key()
        self.assertNotEqual(
            vorher_block, nachher_block,
            "Der BLOCK-Schluessel ignoriert FEATURE_FORMULA_VERSION -- eine "
            "Formelaenderung an einer gespeicherten Groesse (cell_reachable_mask, "
            "col_f_max) wuerde still die Alt-Bloecke adressieren.")
        self.assertNotEqual(
            vorher_window, nachher_window,
            "Der FENSTER-Schluessel ignoriert FEATURE_FORMULA_VERSION -- der "
            "Monolith eines Arms mit neuer Formel traegt dann den Namen des "
            "alten (Fehlerklasse vom 2026-09-14, b02s Monolith).")
        self.assertEqual((again_block, again_window),
                         (vorher_block, vorher_window),
                         "Der Schluessel ist nach dem Zuruecksetzen nicht wieder "
                         "derselbe -- der Test hat einen Seiteneffekt.")

    def test_window_material_names_the_rust_builder(self):
        """(b) Der Marker der Merkmals-Quelle steht fest im Fenster-Material."""
        with _CleanEnv():
            material = corpus_dataset.window_cache_key("data", FILES, **WINDOW_KW).material
        self.assertIn("+featsrc_rust", material)


if __name__ == "__main__":
    unittest.main()
