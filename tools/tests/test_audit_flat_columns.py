# -*- coding: utf-8 -*-
"""Spaltenzuordnung der Audit-Sonden bei Eingaengen ohne Loeser-Werte und mit Zwischenstufen-Block (g4, Breite 1127)."""
import sys
import unittest
from pathlib import Path

_ROOT = Path(__file__).resolve().parents[2]
for _p in (_ROOT, _ROOT / "engine" / "py", _ROOT / "tools", _ROOT / "tools" / "probes"):
    sys.path.insert(0, str(_p))

import input_range_survey as irs  # noqa: E402
import value_residual_report as vrr  # noqa: E402
from neural_net import SOLVER_INPUT_INDICES, drop_solver_values  # noqa: E402
from pending_stage_features import PENDING_STAGE_VALUES  # noqa: E402


class FlatColumnTest(unittest.TestCase):
    def test_pending_width_is_mirrored(self):
        self.assertEqual(irs.PENDING_STAGE_VALUES, PENDING_STAGE_VALUES)

    def test_known_widths_have_no_unclear_columns(self):
        for width in (828, 888, 890, 920, 1127, 1219):
            cols, _ = irs.flat_column_map(width)
            self.assertEqual(len(cols), width)
            self.assertFalse([c for c in cols if c[2] == "unklar"], width)

    def test_g4_layout_order(self):
        names = [c[1] for c in irs.flat_column_map(1127)[0]]
        self.assertEqual(names[-2:], ["ego_booked_deduction", "gegner_booked_deduction"])
        self.assertEqual(names[1127 - 2 - 30 - 299], "flag_stapelwahl")
        self.assertNotIn("ego_estimated_score", names)
        self.assertEqual(names.index("gegner_score"), 139)

    def test_report_columns_follow_the_dropped_solver_values(self):
        legacy = list(range(1219))
        kept = drop_solver_values(legacy)
        needed = vrr.flat_columns_needed()
        self.assertFalse(set(needed) & set(SOLVER_INPUT_INDICES))
        self.assertEqual([kept[i] for i in vrr.model_column_positions(needed, 1127)], needed)
        self.assertEqual(vrr.model_column_positions(needed, 890), needed)


if __name__ == "__main__":
    unittest.main()
