# -*- coding: utf-8 -*-
"""Tests fuer tools/probes/swarm_move_agreement.py auf synthetischen Records.

Kein Wheel, keine Korpusdatei: die Records werden von Hand gebaut, in der
Form, die self_play.rs schreibt (state.phase/round, policy, root_child_q,
valid_actions, search_sims, label_source) plus die vorgeschlagenen Felder
played_action/teacher_action.

Stil unittest (pre-commit-Hook laeuft `unittest discover`).
"""
import copy
import os
import sys
import unittest

_ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
sys.path.insert(0, os.path.join(_ROOT, "tools", "probes"))

import swarm_move_agreement as sma  # noqa: E402


def _act(i):
    return {"type": "stone", "color": "rot", "factory_index": i, "row": 1, "moon_order": []}


def _record(game_id, move, rnd, played, teacher, probs, q, kind="main", **extra):
    rec = {
        "game_id": game_id,
        "state": {"phase": "drafting", "round": rnd, "move": move},
        "valid_actions": [_act(i) for i in range(len(probs))],
        "policy": [{"action": _act(i), "prob": p} for i, p in enumerate(probs)],
        "root_child_q": list(q),
        "search_sims": {"node_kind": kind, "budget": 100, "executed": 100},
        "label_source": "teacher",
        "played_action": _act(played),
        "teacher_action": _act(teacher),
    }
    rec.update(extra)
    return rec


def _runs():
    """Zwei Dateien zu je einer Partie; B = Lehrer-Lauf, A = gleicher Verlauf ohne Lehrer."""
    b1 = [
        # agree, Rang 1
        _record("vB_20261202_000000_c0_g1", 1, 1, 0, 0, [0.6, 0.3, 0.1], [0.6, 0.5, 0.4]),
        # Schueler waehlt 2, Lehrer 0: Rang policy 3, Verlust 0,2
        _record("vB_20261202_000000_c0_g1", 2, 2, 2, 0, [0.5, 0.3, 0.2, 0.0], [0.7, 0.6, 0.5, 0.9]),
        # Tiling-Record zaehlt nicht
        {"game_id": "vB_20261202_000000_c0_g1", "state": {"phase": "tiling", "round": 2}},
        # Ein-Aktion-Record zaehlt nicht
        _record("vB_20261202_000000_c0_g1", 3, 2, 0, 0, [1.0], [0.5]),
    ]
    b2 = [
        # Rueckgabe-Streuung: ausgeschlossen
        _record("vB_20261202_000000_c1_g1", 1, 1, 1, 0, [0.9, 0.1], [0.6, 0.4], kind="stack_sub",
                return_order_randomized=True),
        # Vorzug (kein Lehrer-Label): ausgeschlossen
        dict(_record("vB_20261202_000000_c1_g1", 2, 1, 0, 0, [0.5, 0.5], [0.5, 0.5]), label_source="student"),
        # Schueler waehlt 1 (Rang 4 in policy), Lehrer 1 -> agree, aber nicht policy-argmax
        _record("vB_20261202_000000_c1_g1", 3, 5, 1, 1, [0.4, 0.1, 0.3, 0.2], [0.5, 0.55, 0.5, 0.5],
                kind="slot_only"),
    ]
    a1, a2 = [], []
    for recs, target in ((b1, a1), (b2, a2)):
        for r in recs:
            ra = copy.deepcopy(r)
            ra["game_id"] = ra["game_id"].replace("vB_", "vA_")
            for k in ("label_source", "teacher_action"):
                ra.pop(k, None)
            target.append(ra)
    student = [("selfplay_vA_x_g10.pkl", a1), ("selfplay_vA_y_g20.pkl", a2)]
    teacher = [("selfplay_vB_x_g10.pkl", b1), ("selfplay_vB_y_g20.pkl", b2)]
    return student, teacher


class TestHelpers(unittest.TestCase):
    def test_game_key_drops_version_and_timestamp(self):
        self.assertEqual(sma.game_key("v35-b16-agree-s100_20261202_105412_c3_g7"), "c3_g7")
        self.assertEqual(sma.game_key("v35-b16-agree-s100-t400_20261203_010101_c3_g7"), "c3_g7")

    def test_rank_counts_strictly_greater(self):
        self.assertEqual(sma.rank_of([0.5, 0.5, 0.1], 1), 1)
        self.assertEqual(sma.rank_of([0.5, 0.4, 0.3, 0.2], 3), 4)

    def test_run_files_pattern_separates_prefix_versions(self):
        import tempfile
        with tempfile.TemporaryDirectory() as d:
            for name in ("selfplay_v-s100_20261202_1054_g10.pkl", "selfplay_v-s100-t400_20261202_1054_g10.pkl"):
                open(os.path.join(d, name), "wb").close()
            self.assertEqual([os.path.basename(p) for p in sma.run_files(d, "v-s100")],
                             ["selfplay_v-s100_20261202_1054_g10.pkl"])


class TestEvaluate(unittest.TestCase):
    def test_metrics_and_exclusions(self):
        student, teacher = _runs()
        res = sma.evaluate(student, teacher)
        self.assertTrue(res["identity_check"]["identical"])
        self.assertEqual(res["n"], 3)
        self.assertEqual(res["n_games"], 2)
        self.assertEqual(res["record_classes"],
                         {"no_teacher_label": 1, "ok": 3, "return_order_randomized": 1, "single_action": 1})
        allc = res["cells"]["all"]
        self.assertAlmostEqual(allc["agree"]["mean"], 2 / 3)
        self.assertAlmostEqual(allc["top3_policy"]["mean"], 2 / 3)
        # top3_q: Entscheid 2 hat q[2]=0,5, strikt groesser 0,7/0,6/0,9 -> Rang 4
        self.assertAlmostEqual(allc["top3_q"]["mean"], 2 / 3)
        self.assertAlmostEqual(allc["loss_vs_teacher"]["mean"], (0.0 + 0.2 + 0.0) / 3)
        self.assertAlmostEqual(allc["loss_vs_max"]["mean"], (0.0 + 0.4 + 0.0) / 3)
        self.assertAlmostEqual(allc["agree_policy_argmax"]["mean"], 1 / 3)
        self.assertEqual(res["cells"]["r5"]["n"], 1)
        self.assertEqual(res["cells"]["kind:slot_only"]["agree"]["mean"], 1.0)
        self.assertAlmostEqual(res["cells"]["r2:main"]["loss_vs_teacher"]["mean"], 0.2)
        lo, hi = allc["agree"]["ci95"]
        self.assertLessEqual(lo, allc["agree"]["mean"])
        self.assertGreaterEqual(hi, allc["agree"]["mean"])
        self.assertIn("grundmenge", res)
        self.assertIn("einheit", res)

    def test_bootstrap_is_reproducible(self):
        student, teacher = _runs()
        a = sma.evaluate(student, teacher)["cells"]["all"]["agree"]["ci95"]
        b = sma.evaluate(*_runs())["cells"]["all"]["agree"]["ci95"]
        self.assertEqual(a, b)

    def test_aborts(self):
        """Abbruchfaelle: je (Eingriff in die Laeufe, erwarteter Exit-Code, Pflichtteil der Meldung)."""
        def diverged_trajectory(student, teacher):
            student[0][1][1]["state"]["move"] = 99

        def diverged_played_action(student, teacher):
            student[0][1][0]["played_action"] = _act(2)

        def missing_game(student, teacher):
            del student[1:]

        def missing_fields(student, teacher):
            for _, recs in student + teacher:
                for r in recs:
                    r.pop("played_action", None)
                    r.pop("teacher_action", None)

        cases = (
            ("diverged_trajectory", diverged_trajectory, sma.EXIT_DIVERGED, None),
            ("diverged_played_action", diverged_played_action, sma.EXIT_DIVERGED, None),
            ("missing_game", missing_game, sma.EXIT_DIVERGED, None),
            ("missing_fields", missing_fields, sma.EXIT_MISSING_FIELDS, "MOSAIC_RECORD_PLAYED_ACTION"),
        )
        for name, tamper, code, hint in cases:
            with self.subTest(case=name):
                student, teacher = _runs()
                tamper(student, teacher)
                with self.assertRaises(sma.AgreementError) as cm:
                    sma.evaluate(student, teacher)
                self.assertEqual(cm.exception.code, code)
                if hint:
                    self.assertIn(hint, str(cm.exception))


if __name__ == "__main__":
    unittest.main()
