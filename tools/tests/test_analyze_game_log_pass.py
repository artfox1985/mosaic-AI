# -*- coding: utf-8 -*-
"""Pass als eigene Log-Zeile (Nutzer 2026-09-07; PREREG_action_id_logging.md S2, Luecke 1
geschlossen): der Replayer klassifiziert die Zeile `⏭️ <Name>: passt` als PASS und
behandelt sie als primaere Aktionszeile. Ohne Engine (nur die Zeilen-Klassifikation)."""
import json
import pathlib
import sys
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools"))

import analyze_game_log as agl  # noqa: E402


def bare_replayer():
    """Replayer ohne Engine: nur die Zaehler, die `_lines_equal` und `_chip_choice_from_log` lesen."""
    rep = agl.Replayer.__new__(agl.Replayer)
    rep.emoji_toleriert = 0
    rep.chip_zusatz_toleriert = 0
    rep.chip_symbol_toleriert = 0
    rep.return_list_tolerated = 0
    rep.chip_log_mehrdeutig = 0
    return rep


class PassLineTest(unittest.TestCase):
    def test_pass_line_classification(self):
        self.assertIn("PASS", agl.PRIMARY_CATEGORIES)
        # (Fall, Zeile, mit Runden-Praefix?, erwartete Kategorie (None = nicht PASS), Name)
        cases = [
            ("pass_line_is_primary_category", "⏭️ NetzA: passt", False, "PASS", "NetzA"),
            ("pass_line_with_space_in_name", "⏭️ Spieler 1: passt", False, "PASS", "Spieler 1"),
            ("round_prefix_is_stripped_like_other_lines", "[R3] ⏭️ KI: passt", True, "PASS", "KI"),
            ("similar_text_is_not_pass", "⏭️ NetzA: passt nicht", False, None, None),
        ]
        for name, line, prefixed, expected_cat, expected_name in cases:
            with self.subTest(case=name):
                body = line
                if prefixed:
                    mm = agl.ROUND_PREFIX.match(line)
                    self.assertIsNotNone(mm)
                    body = mm.group(2)
                cat, m = agl.classify(body)
                if expected_cat is None:
                    self.assertNotEqual(cat, "PASS")
                else:
                    self.assertEqual(cat, expected_cat)
                    self.assertEqual(m.group("name"), expected_name)


class ChipLineTest(unittest.TestCase):
    """Bonuschip-Zeile: Symbol 🎴 (Nutzer 2026-09-07) und der Plaettchen-Zusatz.
    Altlogs tragen 🎫 und keinen Zusatz und muessen weiter replaybar bleiben."""

    def test_chip_lines_classify(self):
        # (Fall, Zeile, erwartete Gruppen)
        cases = [
            ("old_symbol", "🎫 NetzA komplettiert Reihe 3 mit Bonus-Chips!", {"row": "3"}),
            ("new_symbol", "🎴 NetzA komplettiert Reihe 3 mit Bonus-Chips!", {"row": "3"}),
            ("new_line_with_chip_list",
             "🎴 KI komplettiert Reihe 5 mit Bonus-Chips (3 Plättchen: rot, gelb+blau, schwarz)!",
             {"name": "KI"}),
        ]
        for name, line, groups in cases:
            with self.subTest(case=name):
                cat, m = agl.classify(line)
                self.assertEqual(cat, "CHIPS_COMPLETE")
                for key, value in groups.items():
                    self.assertEqual(m.group(key), value)

    def test_old_log_line_against_new_engine_line(self):
        # (Fall, Altlog, Engine-Zeile heute, erwartet gleich?, erwartete Zaehler (Symbol, Zusatz); None = nicht geprueft)
        cases = [
            ("old_log_line_equals_new_engine_line",
             "[R3] 🎫 KI komplettiert Reihe 5 mit Bonus-Chips!",
             "[R3] 🎴 KI komplettiert Reihe 5 mit Bonus-Chips (2 Plättchen: rot, rot)!", True, (1, 1)),
            ("symbol_only_difference_is_tolerated",
             "[R2] 🎫 KI komplettiert Reihe 4 mit Bonus-Chips!",
             "[R2] 🎴 KI komplettiert Reihe 4 mit Bonus-Chips!", True, (1, None)),
            ("different_row_is_not_tolerated",
             "[R3] 🎫 KI komplettiert Reihe 5 mit Bonus-Chips!",
             "[R3] 🎴 KI komplettiert Reihe 4 mit Bonus-Chips (2 Plättchen: rot, rot)!", False, None),
            ("different_round_is_not_tolerated",
             "[R2] 🎫 KI komplettiert Reihe 5 mit Bonus-Chips!",
             "[R3] 🎴 KI komplettiert Reihe 5 mit Bonus-Chips (2 Plättchen: rot, rot)!", False, None),
        ]
        for name, old, new, expected, counters in cases:
            with self.subTest(case=name):
                rep = bare_replayer()
                self.assertEqual(rep._lines_equal(old, new), expected)
                if counters:
                    symbol, zusatz = counters
                    self.assertEqual(rep.chip_symbol_toleriert, symbol)
                    if zusatz is not None:
                        self.assertEqual(rep.chip_zusatz_toleriert, zusatz)


def _fake_game(hand):
    return type("G", (), {"state_json": lambda self_: json.dumps(
        {"players": [{"bonus_chips": hand}, {"bonus_chips": []}]})})()


class ChipChoiceFromLogTest(unittest.TestCase):
    """Die Chip-Wahl kommt aus dem Log statt aus dem Raten (Nutzer 2026-09-07)."""

    def test_label_matches_engine_format(self):
        hand = [{"colors": ["rot"]}, {"colors": ["gelb", "blau"]}, {"colors": ["schwarz"]}]
        self.assertEqual(
            agl.Replayer._chip_label_from_hand(hand, [0, 1, 2]),
            "3 Plättchen: rot, gelb+blau, schwarz",
        )
        self.assertEqual(agl.Replayer._chip_label_from_hand(hand, [2, 0]), "2 Plättchen: rot, schwarz")

    def test_choice_from_the_line(self):
        rot, gelb_blau, schwarz = {"colors": ["rot"]}, {"colors": ["gelb", "blau"]}, {"colors": ["schwarz"]}
        # (Fall, Hand, Zeile, Kandidaten, erwartete Wahl, erwartete Mehrdeutigkeits-Zaehlung; None = nicht geprueft)
        cases = [
            ("choice_is_recovered_from_the_line", [rot, gelb_blau, schwarz],
             "🎴 KI komplettiert Reihe 5 mit Bonus-Chips (2 Plättchen: rot, schwarz)!",
             [[0, 1], [0, 2], [1, 2]], [0, 2], None),
            ("old_line_without_addition_returns_none", [],
             "🎫 KI komplettiert Reihe 5 mit Bonus-Chips!", [[0]], None, None),
            ("no_matching_candidate_returns_none", [rot, {"colors": ["blau"]}],
             "🎴 KI komplettiert Reihe 5 mit Bonus-Chips (2 Plättchen: gelb, gelb)!",
             [[0, 1]], None, None),
            ("ambiguous_signature_is_counted", [rot, dict(rot), dict(rot)],
             "🎴 KI komplettiert Reihe 5 mit Bonus-Chips (2 Plättchen: rot, rot)!",
             [[0, 1], [0, 2], [1, 2]], [0, 1], 1),
        ]
        for name, hand, body, candidates, expected, ambiguous in cases:
            with self.subTest(case=name):
                rep = bare_replayer()
                rep.g = _fake_game(hand)
                self.assertEqual(rep._chip_choice_from_log(body, 0, candidates), expected)
                if ambiguous is not None:
                    self.assertEqual(rep.chip_log_mehrdeutig, ambiguous)


class DomeReturnLineTest(unittest.TestCase):
    """Rueckleg-Zeile nach dem Nutzer-Entscheid 2026-09-10 ("Die Reihenfolge der
    zurueckgelegten Kuppelplatten ist nur fuer den Spieler sichtbar, der sie auch
    erstellt"): die Engine schreibt nur noch die Anzahl, Logs von davor tragen die
    Plattenliste. Beide Formen muessen klassifizieren, und ein Altlog muss gegen die
    heutige Zeile replaybar bleiben."""

    OLD_FORM = ("↩️ 4 Kuppelplatte(n) zurueck unter den Stapel (Reihenfolge): "
                "#16 (Wild), #11 (Wild), #12 (Special), #7 (Special)")
    NEW_FORM = "↩️ 4 Kuppelplatte(n) zurueck unter den Stapel"

    def test_both_forms_classify(self):
        for body in (self.OLD_FORM, self.NEW_FORM):
            cat, m = agl.classify(body)
            self.assertEqual(cat, "DOME_RETURN_TO_STACK", body)
            self.assertEqual(m.group("n"), "4")
        self.assertIsNone(agl.classify(self.NEW_FORM)[1].group("liste"))
        self.assertIsNotNone(agl.classify(self.OLD_FORM)[1].group("liste"))

    def test_only_old_log_against_new_engine_is_tolerated(self):
        # (Fall, Altlog, Engine-Zeile heute, erwartet gleich?, erwartete Zaehlung)
        cases = [
            ("old_log_line_equals_new_engine_line",
             f"[R3] {self.OLD_FORM}", f"[R3] {self.NEW_FORM}", True, 1),
            ("different_count_is_not_tolerated",
             f"[R3] {self.OLD_FORM}", "[R3] ↩️ 3 Kuppelplatte(n) zurueck unter den Stapel", False, None),
            # Nur die Richtung ALT -> NEU ist erlaubt; andersherum waere es Drift.
            ("new_log_against_old_engine_is_not_tolerated",
             f"[R3] {self.NEW_FORM}", f"[R3] {self.OLD_FORM}", False, None),
        ]
        for name, old, new, expected, tolerated in cases:
            with self.subTest(case=name):
                rep = bare_replayer()
                self.assertEqual(rep._lines_equal(old, new), expected)
                if tolerated is not None:
                    self.assertEqual(rep.return_list_tolerated, tolerated)


if __name__ == "__main__":
    unittest.main()
