"""Waechter fuer den aufwaerts-toleranten Record-Vergleich (Nutzer-Entscheid 2026-09-13).

Anlass: der additive Record `tiled_max_row` (P.14) liess die Anker-Drift ROT melden,
obwohl die Zugfolge Zug fuer Zug identisch war -- belegt in
`evaluations/artifacts/anchor_drift_counterproof_20260913_wheel1.json` (0 von 1.763
Records abweichend nach Abzug des neuen Feldes und des `game_id`-Zeitstempels, bei
GRUENER Konservierung gegen dieselbe Probe). Der Nutzer hat daraufhin Variante D
gewaehlt: nur AUFWAERTS tolerant.

Dieser Test misst die Regel an beiden Seiten, nicht nur an der bequemen
(Feedback `gate_that_is_bypassed_teaches_bypassing`: ein Waechter wird an Ausloesung
GEGEN Wirkung gemessen). Wird der Vergleich je auf "ignoriere alle Feldunterschiede"
verbreitert, fallen hier mehrere Faelle um.

Bezeichner englisch (CLAUDE.md 2026-08-24), Inhaltssprache deutsch.
"""

import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "probes"))

from generator_repro_probe import _first_divergence  # noqa: E402


def rec(players, **extra):
    r = {"game_id": "probe_1", "state": {"players": players}, "policy": [0.5, 0.5]}
    r.update(extra)
    return r


def state_rec(state):
    return {"game_id": "probe_1", "state": state, "policy": [0.5, 0.5]}


def chip_factory(colors):
    return state_rec({"factories": [{"bonus_chip": {"id": 6, "colors": colors}}]})


# Faelle, die GRUEN bleiben muessen: (Name, Referenz, neuer Lauf, erwartete
# `added`-Liste oder None = nicht geprueft).
GREEN_CASES = [
    ("identical_records",
     [rec([{"score": 3}, {"score": 5}])],
     [rec([{"score": 3}, {"score": 5}])],
     None),
    # Der additive Zuwachs kippt die Pruefung nicht, bleibt aber sichtbar.
    ("added_field_is_tolerated_and_logged",
     [rec([{"score": 3}, {"score": 5}])],
     [rec([{"score": 3, "tiled_max_row": 2}, {"score": 5, "tiled_max_row": -1}])],
     ["/state/players[0]/tiled_max_row", "/state/players[1]/tiled_max_row"]),
    ("top_level_added_is_tolerated",
     [rec([{"score": 3}])],
     [rec([{"score": 3}], extra_field=1)],
     ["/extra_field"]),
    # Farb-Normalisierung (Nutzer-Entscheid 2026-09-20, Weg a): Reihenfolge der
    # Bonuschip-Farben ist Schreibweise, nicht Spiel.
    ("chip_colors_are_order_insensitive",
     [chip_factory(["schwarz", "blau"])],
     [chip_factory(["blau", "schwarz"])],
     None),
    ("unused_chip_colors_are_order_insensitive",
     [state_rec({"players": [{"unused_chip_colors": ["schwarz", "gelb"]}]})],
     [state_rec({"players": [{"unused_chip_colors": ["gelb", "schwarz"]}]})],
     None),
]

# Faelle, die ROT bleiben muessen: (Name, Referenz, neuer Lauf, Token in der
# Fundstelle, ob die Fundstelle exakt gleich dem Token sein muss).
RED_CASES = [
    # Ein Rueckschritt ist kein Zuwachs -- die andere Richtung muss beissen.
    ("missing_field",
     [rec([{"score": 3, "relevant": 7}])], [rec([{"score": 3}])], "relevant", False),
    ("changed_value",
     [rec([{"score": 3}])], [rec([{"score": 4}])], "score", False),
    # Der Zuwachs darf eine echte Abweichung nicht verdecken.
    ("changed_value_next_to_added_field",
     [rec([{"score": 3}])], [rec([{"score": 4, "tiled_max_row": 2}])], "score", False),
    ("top_level_missing",
     [rec([{"score": 3}])],
     [{"game_id": "probe_1", "state": {"players": [{"score": 3}]}}], "policy", True),
    ("list_length_mismatch",
     [rec([{"score": 3}, {"score": 5}])], [rec([{"score": 3}])], "LAENGE", False),
    ("step_count_is_still_checked",
     [rec([{"score": 3}]), rec([{"score": 4}])], [rec([{"score": 3}])],
     "<schrittzahl>", True),
    # Reihenfolge traegt Bedeutung: Mondstapel-Koepfe sind der Zug (Aktionen
    # 406-410), `row_colors` ist die Farbe JE Musterreihe.
    ("moon_top_colors_stay_order_sensitive",
     [state_rec({"moon_top_colors": ["rot", "blau"]})],
     [state_rec({"moon_top_colors": ["blau", "rot"]})], None, False),
    ("row_colors_stay_order_sensitive",
     [state_rec({"players": [{"row_colors": ["rot", "blau"]}]})],
     [state_rec({"players": [{"row_colors": ["blau", "rot"]}]})], None, False),
    # Normalisiert wird die REIHENFOLGE, nicht der Inhalt.
    ("a_different_chip_colour_is_still_red",
     [chip_factory(["schwarz", "blau"])], [chip_factory(["schwarz", "rot"])], None, False),
]


class UpwardTolerantDivergence(unittest.TestCase):
    def test_tolerated_cases_stay_green(self):
        for name, ref, new_run, expected_added in GREEN_CASES:
            with self.subTest(case=name):
                added = []
                self.assertIsNone(_first_divergence(ref, new_run, added=added))
                if expected_added is not None:
                    self.assertEqual(sorted(set(added)), expected_added)

    def test_deviations_stay_red(self):
        for name, ref, new_run, token, exact in RED_CASES:
            with self.subTest(case=name):
                divergence = _first_divergence(ref, new_run)
                self.assertIsNotNone(divergence)
                if exact:
                    self.assertEqual(divergence[1], token)
                elif token is not None:
                    self.assertIn(token, divergence[1])

    def test_canonicalisation_is_limited_to_two_fields(self):
        """Wer die Liste erweitert, faellt hier um -- und liest den Kopfkommentar
        von `generator_repro_probe.CHIP_COLOR_FIELDS`."""
        from generator_repro_probe import CHIP_COLOR_FIELDS
        self.assertEqual(tuple(CHIP_COLOR_FIELDS), ("colors", "unused_chip_colors"))


if __name__ == "__main__":
    unittest.main()
