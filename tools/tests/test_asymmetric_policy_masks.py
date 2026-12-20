# -*- coding: utf-8 -*-
"""Policy-Masken des asymmetrischen Self-Plays in der Bauschleife (Bauplan 7, Tests 8.3).

`evaluations/PREREG_asymmetric_selfplay.md` par.3/par.3a:

* S-Maske (Stoerer, `MOSAIC_AGGR_OWN_Q_EPS`): zurueckgebaut; die Variable bricht ab.
* Wuerfel-Eroeffnung: `MOSAIC_MASK_DICE_PHASE_VALUE` (aktiv, Rezept g3).
* Die W-Ausloeser-Maske (`MOSAIC_MASK_DICE_TRIGGER`, Default aus, in keinem Rezept) hat keine
  Tests mehr (Stufe 2 des Test-Reviews, 2026-12-20).
"""
from __future__ import annotations

import os
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))

EPS_ENV = "MOSAIC_AGGR_OWN_Q_EPS"
DICE_ENV = "MOSAIC_MASK_DICE_TRIGGER"


class _Env:
    """Setzt/entfernt Variablen fuer die Dauer des Blocks (None = entfernen)."""

    def __init__(self, **values):
        self.values, self.before = values, {}

    def __enter__(self):
        for k, v in self.values.items():
            self.before[k] = os.environ.get(k)
            if v is None:
                os.environ.pop(k, None)
            else:
                os.environ[k] = v
        return self

    def __exit__(self, *_):
        for k, v in self.before.items():
            if v is None:
                os.environ.pop(k, None)
            else:
                os.environ[k] = v
        return False


class CacheKeys(unittest.TestCase):
    FILES = ["selfplay_asym_a.pkl", "selfplay_asym_b.pkl"]
    WINDOW_KW = dict(value_target_variant="nortv", encoder="2d", conjunction_head=False)
    BLOCK_KW = dict(file_size=1234, value_target_variant="nortv", encoder="2d", conjunction_head=False,
                    bootstrap_native=True)

    def _keys(self):
        import corpus_dataset
        from file_cache_key import per_file_cache_key
        wk = corpus_dataset.window_cache_key("data", self.FILES, **self.WINDOW_KW)
        return wk.key, wk.material, per_file_cache_key(self.FILES[0], **self.BLOCK_KW)

    def test_retired_eps_knob_aborts_every_key_builder(self):
        """Die S-Maske ist zurueckgebaut: eine gesetzte MOSAIC_AGGR_OWN_Q_EPS bricht beim
        Block- UND beim Fenster-Schluessel ab (leer bleibt Bestand)."""
        import corpus_dataset
        from file_cache_key import per_file_cache_key
        from retired_arms import require_aggr_own_q_eps_unset
        for value in ("0.02", "abc"):
            with _Env(**{EPS_ENV: value, DICE_ENV: None}):
                with self.assertRaises(SystemExit) as ctx:
                    require_aggr_own_q_eps_unset()
                self.assertIn("PREREG_asymmetric_selfplay.md", str(ctx.exception))
                with self.assertRaises(SystemExit):
                    per_file_cache_key(self.FILES[0], **self.BLOCK_KW)
                with self.assertRaises(SystemExit):
                    corpus_dataset.window_cache_key("data", self.FILES, **self.WINDOW_KW)


PHASE_ENV = "MOSAIC_MASK_DICE_PHASE_VALUE"


class DicePhaseValueMask(unittest.TestCase):
    """par.5d (Eroeffnungs-Wuerfel): unter `MOSAIC_MASK_DICE_PHASE_VALUE=1` bekommen
    Records mit `dice_phase: true` (beide Seiten) KEIN Wertziel. Mechanismus: das
    Zusatzfeld `value_weights` im Cache, train.py faltet es in den Gewichtsweg der
    Wertverluste (`rw`, wie --exclude-round5). Policy-Ziele bleiben."""

    def test_rule(self):
        import corpus_dataset
        f = corpus_dataset.dice_phase_value_weight
        self.assertEqual(f({"player": 0, "dice_phase": True}), 0.0)
        self.assertEqual(f({"player": 1, "dice_phase": True}), 0.0, "beide Seiten")
        self.assertEqual(f({"player": 0, "dice_phase": False}), 1.0)
        self.assertEqual(f({"player": 0}), 1.0, "ohne Feld (G-G, Alt-Korpus) bleibt das Wertziel")

    def _keys(self):
        import corpus_dataset
        from file_cache_key import per_file_cache_key
        wk = corpus_dataset.window_cache_key("data", CacheKeys.FILES, **CacheKeys.WINDOW_KW)
        return wk.key, wk.material, per_file_cache_key(CacheKeys.FILES[0], **CacheKeys.BLOCK_KW)

    def test_knob_changes_both_keys(self):
        with _Env(**{EPS_ENV: None, DICE_ENV: None, PHASE_ENV: None}):
            w0, _, b0 = self._keys()
        with _Env(**{EPS_ENV: None, DICE_ENV: None, PHASE_ENV: "1"}):
            w1, material, b1 = self._keys()
        self.assertIn("+maskdicephasevalue_v1", material)
        self.assertNotEqual(w0, w1, "Fenster-Schluessel ignoriert MOSAIC_MASK_DICE_PHASE_VALUE")
        self.assertNotEqual(b0, b1, "Block-Schluessel ignoriert MOSAIC_MASK_DICE_PHASE_VALUE")

    def test_dataset_appends_the_field_only_with_the_knob(self):
        """Ohne Feld exakt die bisherige Tupel-Form; mit Feld als letztes Element,
        in `__getitem__` UND `get_batch`."""
        import torch
        import corpus_dataset
        ds = corpus_dataset.MosaicDataset.__new__(corpus_dataset.MosaicDataset)
        n = 3
        for name in corpus_dataset.MosaicDataset._BATCH_FIELDS:
            setattr(ds, name, torch.arange(n, dtype=torch.float32))
        ds.final_margin, ds.value_weights, ds.encoder = None, None, "flat"
        base_item, base_batch = ds[1], ds.get_batch([0, 2])
        self.assertEqual(len(base_item), len(corpus_dataset.MosaicDataset._BATCH_FIELDS))
        ds.value_weights = torch.tensor([1.0, 0.0, 1.0])
        item, batch = ds[1], ds.get_batch([0, 2])
        self.assertEqual(len(item), len(base_item) + 1)
        self.assertEqual(float(item[-1]), 0.0)
        self.assertEqual(batch[-1].tolist(), [1.0, 1.0])
        ds.final_margin = torch.tensor([5.0, -3.0, 0.0])
        item = ds[1]
        self.assertEqual((float(item[-2]), float(item[-1])), (-3.0, 0.0), "Wertgewicht HINTER der Endmarge")

    def test_masked_value_loss_ignores_dice_phase_records(self):
        """Rechnerisch: mit Gewicht 0 traegt ein Record nichts zum Wertverlust bei
        (dieselbe Formel wie der rw-Zweig in train.py), Policy-Verlust unveraendert."""
        import torch
        import torch.nn.functional as F
        logit = torch.tensor([0.3, -1.2, 2.0])
        target = torch.tensor([0.9, 0.1, 0.0])
        vw = torch.tensor([1.0, 0.0, 1.0]).view(-1, 1)
        bce = F.binary_cross_entropy_with_logits(logit, target, reduction="none")
        masked = (bce.view(-1, 1) * vw).sum() / vw.sum()
        ref = F.binary_cross_entropy_with_logits(logit[[0, 2]], target[[0, 2]])
        self.assertAlmostEqual(float(masked), float(ref), places=6)


if __name__ == "__main__":
    unittest.main()
