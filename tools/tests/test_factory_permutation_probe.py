# -*- coding: utf-8 -*-
import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "probes"))
import factory_permutation_probe as probe  # noqa: E402


def factory(number, sun, chip=None, revealed=False):
    return {"id": number, "sun": sun, "moon": [], "bonus_chip": chip, "chip_revealed": revealed}


STATE = {"factories": [factory(1, ["rot"]), factory(2, ["blau"]), factory(3, ["rot"]), factory(4, [], {"id": 7})],
         "pending_moon_order_exact": {"factory_id": 2, "remaining": ["blau"], "top_down": []}}


class FactoryPermutationProbeTest(unittest.TestCase):
    def test_renumber_moves_content_and_pending_factory(self):
        for order in probe.PERMUTATIONS:
            out = probe.renumber(STATE, order)
            self.assertEqual([f["id"] for f in out["factories"]], [1, 2, 3, 4])
            self.assertEqual(out["factories"][out["pending_moon_order_exact"]["factory_id"] - 1]["sun"], ["blau"])
        self.assertEqual(probe.renumber(STATE, (0, 1, 2, 3)), STATE)

    def test_reorder_display_keeps_the_plates(self):
        state = {"dome_display": [{"id": 3}, {"id": 7}, {"id": 9}], "round": 2}
        out = probe.reorder_display(state, (2, 0, 1))
        self.assertEqual([t["id"] for t in out["dome_display"]], [9, 3, 7])
        self.assertEqual((out["round"], [t["id"] for t in state["dome_display"]]), (2, [3, 7, 9]))
        usable = probe.ITEMS["display"][2]
        self.assertTrue(usable(state))
        self.assertFalse(usable({"dome_display": state["dome_display"][:2]}))

    def test_hidden_chip_is_not_visible(self):
        self.assertEqual(probe.visible_content(factory(1, [], {"id": 7})), probe.visible_content(factory(2, [], {"id": 9})))
        self.assertNotEqual(probe.visible_content(factory(1, [], {"id": 7}, True)),
                            probe.visible_content(factory(2, [], {"id": 9}, True)))

    def test_policy_follows_the_content(self):
        priors = {1: 0.1, 2: 0.5, 3: 0.3, 4: 0.1}  # je alter Fabrik
        base = None
        for order in probe.PERMUTATIONS:
            actions = [{"action": {"type": "stone", "factory_id": k + 1}, "prior": priors[old + 1]} for k, old in enumerate(order)]
            policy = probe.policy_by_content(actions, probe.renumber(STATE, order)["factories"])
            base = base or policy
            self.assertEqual(len(policy), 3)  # Fabrik 1 und 3 sehen gleich aus
            self.assertAlmostEqual(probe.total_variation(base, policy), 0.0)

    def test_row_and_verdict(self):
        p, q = {"a": 0.6, "b": 0.4}, {"a": 0.4, "b": 0.6}
        row = probe.position_row({"game": "g", "round": 1, "kind": "main"}, [[0.5, 0.6], [0.5, 0.8]], [[p, q], [p, p]])
        self.assertAlmostEqual(row["value_numbering"], 0.1)
        self.assertAlmostEqual(row["value_seed"], 0.1)
        self.assertAlmostEqual(row["policy_numbering"], 0.2)
        self.assertAlmostEqual(row["policy_seed"], 0.1)
        self.assertEqual(row["best_changes"], 1.0)
        self.assertIn("nicht gelernt", probe.verdict(probe.summarize([row], 1)))
        small = dict(row, value_numbering=0.001, policy_numbering=0.001)
        self.assertEqual(probe.verdict(probe.summarize([small], 1)), "gelernt, kein Training")


if __name__ == "__main__":
    unittest.main()
