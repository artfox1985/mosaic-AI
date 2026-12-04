# -*- coding: utf-8 -*-
"""Terminal-Grafik Brier gegen Policy (`tools/epoch_tradeoff_view.py`).

Festgenagelt:
  1. Feldzuordnung: ZIEL / TAUSCH / KEIN GEWINN / SCHLECHTER; die Schwelle selbst zaehlt als gehalten.
  2. Bezugspunkt: genannte Epoche, sonst die Brier-beste; unbekannte Epoche ist ein Fehler.
  3. Epochen ohne beide Messwerte fallen aus dem Verlauf.
  4. Quelle: Manifest mit Verlauf; Manifest OHNE Verlauf (laufendes Training) faellt auf den
     Zwischenstand zurueck, dessen Verlauf unter "lists" liegt.
  5. Bester Stand im Zielfeld ist der Policy-beste; die Grafik traegt Schwelle und Bezug.
"""
from __future__ import annotations

import json
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "tools"))

import epoch_tradeoff_view as view  # noqa: E402

TOL = 0.0025


def entry(epoch, policy, brier):
    return {"epoch": epoch, view.POLICY_KEY: policy, view.BRIER_KEY: brier}


class ClassifyTest(unittest.TestCase):
    def test_four_zones(self):
        self.assertEqual(view.classify(-0.01, 0.001, TOL), view.ZONE_TARGET)
        self.assertEqual(view.classify(-0.01, 0.004, TOL), view.ZONE_TRADE)
        self.assertEqual(view.classify(0.01, 0.001, TOL), view.ZONE_NO_GAIN)
        self.assertEqual(view.classify(0.01, 0.004, TOL), view.ZONE_WORSE)

    def test_threshold_counts_as_held_and_zero_policy_is_no_gain(self):
        self.assertEqual(view.classify(-0.01, TOL, TOL), view.ZONE_TARGET)
        self.assertEqual(view.classify(0.0, 0.0, TOL), view.ZONE_NO_GAIN)


class HistoryTest(unittest.TestCase):
    def test_clean_history_drops_incomplete_and_sorts(self):
        raw = [entry(2, 1.2, 0.19), entry(1, 1.3, 0.18), entry(3, None, 0.2), {"epoch": 4}]
        self.assertEqual([e["epoch"] for e in view.clean_history(raw)], [1, 2])
        self.assertEqual(view.clean_history(None), [])

    def test_pick_reference(self):
        history = view.clean_history([entry(1, 1.3, 0.185), entry(2, 1.2, 0.183), entry(3, 1.1, 0.19)])
        self.assertEqual(view.pick_reference(history, None)["epoch"], 2)
        self.assertEqual(view.pick_reference(history, 3)["epoch"], 3)
        with self.assertRaises(ValueError):
            view.pick_reference(history, 9)
        with self.assertRaises(ValueError):
            view.pick_reference([], None)

    def test_best_in_target_is_policy_best(self):
        history = view.clean_history([entry(1, 1.30, 0.180), entry(2, 1.28, 0.181),
                                      entry(3, 1.26, 0.182), entry(4, 1.20, 0.190)])
        points = view.to_points(history, history[0], TOL)
        self.assertEqual(view.best_in_target(points)["epoch"], 3)
        self.assertEqual(points[3]["zone"], view.ZONE_TRADE)
        self.assertIsNone(view.best_in_target(points[:1]))


class SourceTest(unittest.TestCase):
    def test_manifest_then_resume_under_lists(self):
        import torch
        with tempfile.TemporaryDirectory() as tmp:
            done = Path(tmp) / "manifest_train_done_20260101_000000.json"
            done.write_text(json.dumps({"epoch_history": [entry(1, 1.3, 0.18)]}), encoding="utf-8")
            self.assertEqual(view.load_history("done", tmp)[1], "manifest")

            # Laufendes Training: das Manifest liegt schon, traegt aber noch keinen Verlauf.
            (Path(tmp) / "manifest_train_live_20260101_000000.json").write_text("{}", encoding="utf-8")
            self.assertEqual(view.load_history("live", tmp), ([], "fehlt"))
            torch.save({"lists": {"epoch_history": []}}, Path(tmp) / "alphazero_live_resume.pth")
            self.assertEqual(view.load_history("live", tmp), ([], "resume ohne fertige Epoche"))
            torch.save({"lists": {"epoch_history": [entry(1, 1.3, 0.18), entry(2, 1.2, 0.19)]}},
                       Path(tmp) / "alphazero_live_resume.pth")
            history, source = view.load_history("live", tmp)
            self.assertEqual((len(history), source), (2, "resume"))

    def test_report_marks_threshold_reference_and_missing_run(self):
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / "manifest_train_ref_20260101_000000.json").write_text(
                json.dumps({"epoch_history": [entry(1, 1.30, 0.180), entry(2, 1.25, 0.181),
                                              entry(3, 1.20, 0.190)]}), encoding="utf-8")
            report = view.build_report("ref:1", ["ref", "ghost"], TOL, tmp)
            self.assertIn("Schwelle", report)
            self.assertIn("Bezug ref Ep 1", report)
            self.assertIn("bester Stand im Feld ZIEL: Ep 2", report)
            self.assertIn("ghost: noch kein Epochenverlauf (fehlt)", report)
            self.assertIn("kein Epochenverlauf", view.build_report("ghost", ["ref"], TOL, tmp))

    def test_without_reference_uses_own_brier_best_epoch(self):
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / "manifest_train_solo_20260101_000000.json").write_text(
                json.dumps({"epoch_history": [entry(1, 1.30, 0.185), entry(2, 1.25, 0.181),
                                              entry(3, 1.20, 0.182), entry(4, 1.15, 0.190)]}),
                encoding="utf-8")
            report = view.build_report(None, ["solo"], TOL, tmp)
            self.assertIn("Eigenbezug solo Ep 2", report)
            self.assertIn("bester Stand im Feld ZIEL: Ep 3", report)
            self.assertIn("noch kein Epochenverlauf (fehlt)", view.build_report(None, ["ghost"], TOL, tmp))


if __name__ == "__main__":
    unittest.main()
