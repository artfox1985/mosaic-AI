"""Waechter fuer Regel 5 des Konventions-Linters (stille Test-Skips).

Die Regel soll Tests finden, die bei fehlender Voraussetzung STILL zurueckkehren
und damit leer gruen bestehen. Sie hat das am 2026-09-20 nicht getan: ein Test in
`net_mcts.rs` lud ein Modell, das nicht mehr im Baum lag, ueber

    let Some(net) = load_v18_legacy_test_net() else { return };

und lief monatelang leer durch. Weder der Ausloeser (`let Some(` fehlte in der
Liste) noch das Rueckgabemuster (verlangte `return;` ALLEIN auf der Zeile)
trafen diese Form. Gefunden hat es eine Durchsicht, nicht der Waechter
(par.8f Beifang 1).

Dieser Test pinnt beide Haelften an genau diesem Fall -- ein Waechter, dessen
Anlassfall nicht getestet ist, ist eine Behauptung.

Bezeichner englisch (CLAUDE.md 2026-08-24), Inhaltssprache deutsch.
"""

import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))

from check_conventions import (  # noqa: E402
    SILENT_SKIP_RETURN,
    SILENT_SKIP_TRIGGER,
    TEST_MODULE_START,
)

ANLASSFALL = "        let Some(net) = load_v18_legacy_test_net() else { return };"


class TheOriginalCaseIsCaught(unittest.TestCase):
    def test_both_halves_match(self):
        """Beide Haelften muessen greifen -- eine allein meldet nichts."""
        self.assertTrue(SILENT_SKIP_RETURN.search(ANLASSFALL), "Rueckgabemuster")
        self.assertTrue(SILENT_SKIP_TRIGGER.search(ANLASSFALL), "Ausloeser")


class ReturnForms(unittest.TestCase):
    def test_return_forms(self):
        """(Fall, Zeile, soll als stiller Skip gelten?)."""
        cases = [
            ("plain_return_on_its_own_line", "        return;", True),
            ("return_ok_unit", "        return Ok(());", True),
            ("let_else_form", "    let Ok(x) = f() else { return };", True),
            # Ein lautes Scheitern ist genau das gewuenschte Verhalten.
            ("panic_instead_of_return_is_not_flagged",
             '    let Some(x) = f() else { panic!("fehlt") };', False),
            ("a_return_with_a_value_is_not_a_skip", "        return 42;", False),
        ]
        for case, line, expected in cases:
            with self.subTest(case=case):
                self.assertIs(bool(SILENT_SKIP_RETURN.search(line)), expected, line)


class Triggers(unittest.TestCase):
    def test_trigger_lines(self):
        """(Zeile, soll als Ausloeser gelten?)."""
        cases = [
            ("    if !path.exists() {", True),
            ("    if res.is_err() {", True),
            ("    let Ok(net) = load() else { return };", True),
            ("    let Some(net) = load() else { return };", True),
            ("    // uebersprungen: kein Modell", True),
            ("    let net = load_test_net();", False),      # gewoehnliche Zeile
        ]
        for line, expected in cases:
            with self.subTest(line=line):
                self.assertIs(bool(SILENT_SKIP_TRIGGER.search(line)), expected, line)


class TestModuleDetection(unittest.TestCase):
    """Die Regel heisst 'Test-Skips' und darf nur im Testteil suchen.

    Vorher scannte sie die ganze Datei und bat den Leser, Nicht-Test-Treffer zu
    ignorieren -- eine Warnung, die man wegsehen soll, verdeckt die naechste echte.
    """

    def test_module_start_lines(self):
        """(Zeile, soll als Beginn des Testmoduls gelten?). Wortgrenze: `mod testsuite`
        ist kein Testmodul dieser Bauart; Produktionscode loest nicht aus."""
        cases = [
            ("#[cfg(test)]", True),
            ("mod tests {", True),
            ("    mod tests {", True),
            ("pub mod tests {", True),
            ("mod testsuite {", False),
            ("fn apply_step() {", False),
        ]
        for line, expected in cases:
            with self.subTest(line=line):
                self.assertIs(bool(TEST_MODULE_START.match(line)), expected, line)


if __name__ == "__main__":
    unittest.main()
