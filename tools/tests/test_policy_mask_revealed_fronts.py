# -*- coding: utf-8 -*-
"""K2-Korpuskorrektur (PREREG_entity_search_generations.md par.3/par.6): ein
korrigierter Record "vor dem Aufhoeren" traegt `policy_from_revealed_fronts:
true` und darf kein Policy-Ziel tragen (sein Ziel stammt aus einer Suche, die
die Vorderseiten schon kannte).

Rein textnah wie test_policy_mask_fallback.py: die Maske sitzt in der
Record-Schleife von `corpus_dataset.py`. Geprueft wird:

* sie steht hinter der `fallback_random_action`-Maske und VOR dem Anhaengen von
  `pol_w`;
* ihre Bedingung kennt KEINE `_IGNORE_PTV`-Ausnahme (das Rezept faehrt
  MOSAIC_IGNORE_POLICY_TARGET_VALID=1);
* sie vergleicht mit `is True`, damit Records ohne Feld byte-gleich bleiben.
"""
from __future__ import annotations

import re
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
# Die Bauschleife steht seit dem Auszug aus `MosaicDataset.__init__` in `corpus_build.py`.
CORPUS_DATASET = REPO / "engine" / "py" / "corpus_build.py"
CONDITION = 'if step.get("policy_from_revealed_fronts") is True:'


class RevealedFrontsMask(unittest.TestCase):
    def setUp(self):
        self.text = CORPUS_DATASET.read_text(encoding="utf-8")

    def test_mask_position_and_form(self):
        with self.subTest(case="mask_sits_between_fallback_mask_and_append"):
            fb = self.text.index('if step.get("fallback_random_action") is True:')
            rf = self.text.index(CONDITION)
            append = self.text.index("polw_l.append(np.float32(pol_w))")
            self.assertLess(fb, rf)
            self.assertLess(rf, append)
            self.assertEqual(self.text.count('step.get("policy_from_revealed_fronts")'), 1)
        with self.subTest(case="mask_zeroes_pol_w_without_ptv_exception"):
            m = re.search(r'( *)if step\.get\("policy_from_revealed_fronts"\) is True:\n\1    pol_w = 0\.0\n',
                          self.text)
            self.assertIsNotNone(m, "Maske setzt pol_w nicht direkt auf 0.0")
            self.assertNotIn("_IGNORE_PTV", self.text[m.start():m.end()])


if __name__ == "__main__":
    unittest.main()
