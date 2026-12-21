"""OFFEN-Zeile der Preregs: Lesen, "wartet auf Nutzer", Hygiene-Pruefung (tools/prereg_todo_line.py, Regel 9)."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import prereg_todo_line as ptl  # noqa: E402


class ParseAndUserWait(unittest.TestCase):
    def test_parse(self):
        self.assertIsNone(ptl.parse_todo_items("keine Zeile"))
        self.assertEqual(ptl.parse_todo_items("<!-- OFFEN: a (par.1); b -->"), ["a (par.1)", "b"])

    def test_user_wait_only_when_the_item_says_so(self):
        cases = [
            ("dated_citation_is_a_past_decision", "T1 laeuft in g4 mit (Nutzer 2026-12-20, par.7)", False),
            ("dated_decision_word", "Nutzer-Entscheid 2026-12-11 gefallen", False),
            ("explicit_wait", "Planform wartet auf Nutzer-Entscheid (par.5a)", True),
            ("verdict_with_user", "Verdikt beim Nutzer", True),
            ("open_question", "Val-Seed, Nutzer-Rueckfrage offen", True),
        ]
        for name, item, expected in cases:
            with self.subTest(case=name):
                self.assertEqual(ptl.item_waits_for_user(item), expected)


class Lint(unittest.TestCase):
    def test_clean_line(self):
        items = ["Seed 2 wartet auf Nutzer-Start (par.9)", "Tor 0 nach der Erzeugung fahren", "Training steht aus"]
        self.assertEqual(ptl.lint_todo_items("OFFEN", items), [])

    def test_findings(self):
        cases = [
            ("decided_head_with_items", "ENTSCHIEDEN", ["Arena fahren"], "Kopf ENTSCHIEDEN"),
            ("too_many", "OFFEN", [f"Punkt {i} offen" for i in range(ptl.MAX_ITEMS + 1)], "Punkte (hoechstens"),
            ("too_long", "OFFEN", ["offen " + "x" * ptl.MAX_ITEM_CHARS], "Zeichen (hoechstens"),
            ("done_only", "OFFEN", ["Wheel gebaut, Drift GRUEN (par.4)"], "nur Erledigtes"),
        ]
        for name, status, items, needle in cases:
            with self.subTest(case=name):
                self.assertTrue(any(needle in p for p in ptl.lint_todo_items(status, items)))

    def test_no_false_alarms(self):
        cases = [
            ("decided_head_with_none", "ENTSCHIEDEN", ["keine (geschlossen 2026-12-20)"]),
            ("negated_done_word", "OFFEN", ["Mondreihenfolge von der Sonde nicht gemessen (par.6a)"]),
            ("done_word_with_open_part", "OFFEN", ["Dosisstufe registriert, wartet auf die Planform"]),
        ]
        for name, status, items in cases:
            with self.subTest(case=name):
                self.assertEqual(ptl.lint_todo_items(status, items), [])


if __name__ == "__main__":
    unittest.main()
