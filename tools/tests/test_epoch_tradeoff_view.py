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
    CASES = [
        # (Name, d_brier, policy, erwartetes Feld)
        ("zone_target", -0.01, 0.001, view.ZONE_TARGET),
        ("zone_trade", -0.01, 0.004, view.ZONE_TRADE),
        ("zone_no_gain", 0.01, 0.001, view.ZONE_NO_GAIN),
        ("zone_worse", 0.01, 0.004, view.ZONE_WORSE),
        ("threshold_counts_as_held", -0.01, TOL, view.ZONE_TARGET),
        ("zero_policy_is_no_gain", 0.0, 0.0, view.ZONE_NO_GAIN),
    ]

    def test_classify_per_case(self):
        for name, d_brier, policy, zone in self.CASES:
            with self.subTest(case=name):
                self.assertEqual(view.classify(d_brier, policy, TOL), zone)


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

    def test_report_per_case(self):
        """Gleiche Struktur: Manifest je Lauf schreiben, Bericht bauen, Teilstrings pruefen."""
        cases = [
            ("report_marks_threshold_reference_and_missing_run", "ref:1", ["ref", "ghost"],
             {"ref": [entry(1, 1.30, 0.180), entry(2, 1.25, 0.181), entry(3, 1.20, 0.190)]},
             ["Schwelle", "Bezug ref Ep 1", "bester Stand im Feld ZIEL: Ep 2",
              "ghost: noch kein Epochenverlauf (fehlt)"]),
            ("missing_reference_run_is_reported", "ghost", ["ref"],
             {"ref": [entry(1, 1.30, 0.180), entry(2, 1.25, 0.181), entry(3, 1.20, 0.190)]},
             ["kein Epochenverlauf"]),
            ("without_reference_uses_own_brier_best_epoch", None, ["solo"],
             {"solo": [entry(1, 1.30, 0.185), entry(2, 1.25, 0.181),
                       entry(3, 1.20, 0.182), entry(4, 1.15, 0.190)]},
             ["Eigenbezug solo Ep 2", "bester Stand im Feld ZIEL: Ep 3"]),
            ("without_reference_missing_run", None, ["ghost"],
             {"solo": [entry(1, 1.30, 0.185)]},
             ["noch kein Epochenverlauf (fehlt)"]),
        ]
        for name, ref, runs, manifests, expected in cases:
            with self.subTest(case=name), tempfile.TemporaryDirectory() as tmp:
                for run, history in manifests.items():
                    (Path(tmp) / f"manifest_train_{run}_20260101_000000.json").write_text(
                        json.dumps({"epoch_history": history}), encoding="utf-8")
                report = view.build_report(ref, runs, TOL, tmp)
                for text in expected:
                    self.assertIn(text, report)


if __name__ == "__main__":
    unittest.main()
