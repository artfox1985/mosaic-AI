# -*- coding: utf-8 -*-
"""Die Brett-Hilfen von `tools/claude_play.py` an nachgebauten Stellungen.

Der Anlass ist konkret: in g07 Runde 4 wurde Platte #10 auf Slot (2,1) mit Rotation 0 statt
180 gelegt. Dadurch landete ihre Schwarz-Zelle in z5 statt z4, die zwei geparkten Schwarz in
R4 verloren ihre letzte Zielzelle und wurden beim Tiling zwangsgeraeumt (rund -5 Punkte).
`forced_clears_after` ist genau die Vorschau, die das gezeigt haette; dieser Test haelt die
Stellung fest, damit die Rechnung nicht wieder still kaputtgeht.
"""
import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
import claude_play as cp  # noqa: E402


def space(color=None, kind="NORMAL", filled=None):
    return {"type": kind, "color": color, "filled": filled}


def slot(*spaces):
    return {"spaces": list(spaces)}


def g07_round4_board():
    """z4/z5 von Claude kurz vor der Plattenwahl in g07 Runde 4; Slot (2,1) ist noch frei.

    z4: t G g . g r      z5: * s s . * b
    R4 haelt zwei Schwarz (Kapazitaet 5).
    """
    grid = [[None] * 3 for _ in range(3)]
    grid[2][0] = slot(space("türkis"), space("gelb", filled="gelb"), space(None, "WILD"), space("schwarz"))
    grid[2][2] = slot(space("gelb"), space("rot"), space(None, "WILD"), space("blau"))
    pl = {
        "dome_grid": grid,
        "pattern_lines": [
            {"index": 4, "capacity": 5, "color": "schwarz", "tiles": ["schwarz", "schwarz"]},
        ],
    }
    return pl


# Platte #10 aus der Auslage: [gelb, SPEZIAL, schwarz, rot] (Reihenfolge oben-links,
# oben-rechts, unten-links, unten-rechts).
TILE_10 = [space("gelb"), space(None, "SPECIAL"), space("schwarz"), space("rot")]


def rotated(spaces, deg):
    return [spaces[i] for i in cp.ROTATION_INDICES[deg]]


def _open_slot(pl):
    pl["dome_grid"][2][2] = None  # Slot (2,2) wieder offen


def _empty_row(pl):
    pl["pattern_lines"][0]["tiles"] = []
    pl["pattern_lines"][0]["color"] = None


# (Fall, Aenderung am Brett, Rotation, erwartete Zahl Zwangsraeumungen, Text im ersten Treffer)
FORCED_CLEAR_CASES = [
    # Der tatsaechlich gespielte Zug: Schwarz landet auf (5,2), z4 bleibt ohne Schwarz.
    ("rotation_0_orphans_the_black_row", None, 0, 1, "R4"),
    # Die bessere Wahl: Schwarz auf (4,3) -- keine Zwangsraeumung.
    ("rotation_180_keeps_a_home", None, 180, 0, None),
    # Solange ein Slot der Kuppelzeile frei ist, bleiben die Steine liegen.
    ("open_slot_is_never_a_forced_clear", _open_slot, 0, 0, None),
    # Eine leere Musterreihe kann nicht geraeumt werden.
    ("empty_row_is_not_at_risk", _empty_row, 0, 0, None),
]


class ForcedClearPreview(unittest.TestCase):
    def test_forced_clear_cases(self):
        for name, mutate, deg, n_hits, needle in FORCED_CLEAR_CASES:
            with self.subTest(case=name):
                pl = g07_round4_board()
                if mutate:
                    mutate(pl)
                hits = cp.forced_clears_after(pl, 2, 1, rotated(TILE_10, deg))
                self.assertEqual(len(hits), n_hits, hits)
                if needle:
                    self.assertIn(needle, hits[0])


class RotationTable(unittest.TestCase):
    def test_matches_engine(self):
        """engine/src/dome.rs:89-97 -- rotated[i] = spaces[perm[i]] (dome.rs:162-165)."""
        self.assertEqual(cp.ROTATION_INDICES[0], (0, 1, 2, 3))
        self.assertEqual(cp.ROTATION_INDICES[90], (2, 0, 3, 1))
        self.assertEqual(cp.ROTATION_INDICES[180], (3, 2, 1, 0))
        self.assertEqual(cp.ROTATION_INDICES[270], (1, 3, 0, 2))


def _row0_grid(*slots):
    grid = [[None] * 3 for _ in range(3)]
    for col, sl in enumerate(slots):
        grid[0][col] = sl
    return grid


def _colour_rich_grid():
    return _row0_grid(
        slot(space("rot", filled="rot"), space("gelb", filled="gelb"),
             space("blau"), space("türkis")),
        slot(space("schwarz", filled="schwarz"), space("türkis", filled="türkis"),
             space("blau"), space("rot")),
        slot(space(None, "SPECIAL", filled="special"), space("blau", filled="blau"),
             space("gelb"), space("rot")))


def _outer_grid():
    grid = [[None] * 3 for _ in range(3)]
    # Slot (1,1) deckt (2,2), (2,3), (3,2), (3,3) -- keine davon liegt am Rand.
    grid[1][1] = slot(space("rot", filled="rot"), space("gelb", filled="gelb"),
                      space("blau", filled="blau"), space("türkis", filled="türkis"))
    return grid


# (Fall, Gitter, Kriterium, erwarteter Text, exakt?)
CRITERION_CASES = [
    # Farbenreiche Reihen: z0 traegt rot, gelb, schwarz, tuerkis, blau = fuenf Farben,
    # die Spezialfliese zaehlt nicht.
    ("colour_rich_row_counts_distinct_colours", _colour_rich_grid, "farben", "1 fertig z0", False),
    ("outer_counts_only_the_edge", _outer_grid, "aussen", "0 Fliesen am Rand", True),
]


class SpecialAndCriteria(unittest.TestCase):
    def test_special_line_names_the_missing_cells(self):
        pl = g07_round4_board()
        pl["dome_grid"][2][1] = slot(*rotated(TILE_10, 0))
        lines = cp.special_lines(pl)
        self.assertEqual(len(lines), 1, lines)
        # Rotation 0 legt das Spezialfeld auf (4,3) -- Rasterzeile 5, also +5 beim Freischalten.
        # Fehlen tun die drei anderen Zellen DERSELBEN Platte: (4,2) gelb, (5,2) schwarz,
        # (5,3) rot. Genau so stand es in g07 auf dem Brett ("z4 t G g # g r").
        self.assertIn("(4,3) +5", lines[0])
        for cell in ("(4,2)", "(5,2)", "(5,3)"):
            self.assertIn(cell, lines[0])

    def test_criterion_state_cases(self):
        for name, make_grid, criterion, expected, exact in CRITERION_CASES:
            with self.subTest(case=name):
                grid = make_grid()
                got = cp._criterion_state({"dome_grid": grid, "pattern_lines": []}, criterion)
                if exact:
                    self.assertEqual(got, expected)
                else:
                    self.assertIn(expected, got)
        # Spezialfliesen zaehlen als keine Farbe (Zeile 0 der Farbenreichen Stellung).
        self.assertEqual(cp._filled_colors_in_row(_colour_rich_grid(), 0),
                         {"rot", "gelb", "schwarz", "türkis", "blau"})


def stack_state(current_player, phase="drafting"):
    """Zustand mit Kuppelstapel-Wissen: 4 verdeckte Platten, ein eigener und ein fremder Block."""
    return {
        "phase": phase,
        "current_player": current_player,
        "dome_stack_count": 4,
        "dome_wild_remaining_frac": 0.75,
        "dome_pool_mask": [1 if i in (2, 5) else 0 for i in range(18)],
        "dome_display": [{"id": 5, "spaces": [space("gelb"), space("rot"),
                                              space(None, "WILD"), space("blau")]}],
        "players": [],
        "dome_pool_view": {
            "unknown_prefix": 1,
            "blocks": [
                {"own": True, "len": 2, "special": 1, "wild": 1, "types": ["special", "wild"]},
                {"own": False, "len": 1, "special": 0, "wild": 1, "types": None},
            ],
        },
    }


class StackKnowledge(unittest.TestCase):
    """Die Stapel-Anzeige traegt die Groessen, die der Encoder seit v28-b02 bekommt
    (`features.rs:274-286` Maske und Wild-Anteil, `features.rs:744-754` Rueckgabe-Wissen);
    bis 2026-09-13 fehlten sie im Fenster (Sicht-Audit par.11b)."""

    def test_mask_wild_split_and_design_of_open_plates(self):
        line = cp.stack_lines(stack_state(0), {"me": 0})[0]
        self.assertIn("3 wild / 1 spezial", line)   # 0,75 von 4
        self.assertIn("#2", line)
        self.assertIn("#5", line)
        # #5 liegt in der Auslage, sein Design ist oeffentlich; #2 lag nie offen.
        self.assertIn("#5[gr/*b]", line)
        self.assertNotIn("#2[", line)

    def test_pool_view_visibility(self):
        """WAECHTER: `dome_pool_view` gilt fuer den Spieler AM ZUG (serialize.rs:99) -- ist die
        KI dran, waere das `own`-Flag ihres, und die Reihenfolge ihrer Rueckgabe."""
        # (Fall, Spieler am Zug, Phase, erwartete Zeilenzahl)
        cases = [
            ("shown_when_claude_is_to_move", 0, "drafting", 2),
            ("hidden_while_the_net_is_to_move", 1, "drafting", 1),
            ("hidden_after_the_game", 0, "end", 1),
        ]
        for name, player, phase, n_lines in cases:
            with self.subTest(case=name):
                lines = cp.stack_lines(stack_state(player, phase=phase), {"me": 0})
                self.assertEqual(len(lines), n_lines, lines)
                if n_lines == 2:
                    self.assertIn("1 unbekannt", lines[1])
                    self.assertIn("EIGEN 2: S W", lines[1])
                    self.assertIn("fremd 1: 1W 0S", lines[1])


class FakeGame:
    """Nur so viel Engine, wie `resolve_moon_order` liest."""

    def __init__(self, moon_order):
        import json
        self._json = json.dumps({"valid_moves": [
            {"type": "stone", "source": "SMALL_FACTORY_SUN", "factory_id": 1,
             "color": "gelb", "row": 2, "moon_order": moon_order}]})

    def state_json(self):
        return self._json


class MoonOrder(unittest.TestCase):
    """Weglassen darf man die Reihenfolge nur, wenn es nichts zu entscheiden gibt.

    Der Zuggenerator liefert je (Quelle, Farbe, Reihe) nur EINE Reihenfolge -- abweichende
    sind trotzdem legal, weil `apply_stone` die Menge prueft. Die Wahlfreiheit haengt also
    an der Laenge der Restliste, nicht an der Zahl der Zugeintraege.
    """

    def test_resolve_moon_order_cases(self):
        # (Fall, Rest der Reihenfolge, erwartet; None = muss angesagt werden)
        cases = [
            ("single_leftover_is_unambiguous", ["blau"], ["blau"]),
            ("same_colour_leftovers_are_unambiguous", ["rot", "rot", "rot"], ["rot", "rot", "rot"]),
            ("no_leftovers_needs_nothing", [], []),
            ("mixed_leftovers_must_be_stated", ["blau", "rot"], None),
        ]
        for name, leftovers, expected in cases:
            with self.subTest(case=name):
                if expected is None:
                    with self.assertRaises(SystemExit) as ctx:
                        cp.resolve_moon_order(FakeGame(leftovers), "1", "gelb", 2)
                    self.assertIn("mond:", str(ctx.exception))
                else:
                    self.assertEqual(cp.resolve_moon_order(FakeGame(leftovers), "1", "gelb", 2),
                                     expected)

    def test_source_key_matches_the_display(self):
        """Aktion C kommt ohne Fabrik-Id und heisst 'm' (moves.rs:39)."""
        self.assertEqual(cp.move_source_key({"source": "SMALL_FACTORY_MOON", "factory_id": None}), "m")
        self.assertEqual(cp.move_source_key({"source": "SMALL_FACTORY_SUN", "factory_id": 3}), "3")
        self.assertEqual(cp.move_source_key({"source": "LARGE_FACTORY_SUN"}), "gf")


def moon_state(rows=None):
    """Zustand mit Mondbestand: drei kleine Stapel (oben tuerkis, blau, tuerkis) und ein
    Pool der grossen Fabrik mit zwei Tuerkis. Aktion C auf Tuerkis nimmt also 2 + 2 = 4."""
    return {
        "phase": "drafting",
        "current_player": 1,
        "factories": [
            {"id": 1, "sun": [], "moon": [["blau", "türkis"]]},          # oben tuerkis
            {"id": 2, "sun": [], "moon": [["türkis", "blau"]]},          # oben blau
            {"id": 3, "sun": [], "moon": [["rot", "rot", "türkis"]]},    # oben tuerkis
            {"id": 4, "sun": [], "moon": []},                            # leer
        ],
        "large_factory": {"sun": [], "moon": ["türkis", "gelb", "türkis"], "marker": False},
        "players": [
            {"pattern_lines": []},
            {"pattern_lines": rows if rows is not None else [
                {"index": 0, "capacity": 1, "color": None, "tiles": []},
                {"index": 1, "capacity": 2, "color": None, "tiles": []},
                {"index": 3, "capacity": 4, "color": None, "tiles": []},
            ]},
        ],
        "valid_moves": [
            {"type": "stone", "source": "SMALL_FACTORY_MOON", "factory_id": None,
             "color": "türkis", "row": r, "moon_order": []} for r in (0, 1, 3, -1)
        ] + [
            {"type": "stone", "source": "SMALL_FACTORY_SUN", "factory_id": 2,
             "color": "blau", "row": 1, "moon_order": []},
        ],
    }


class MoonTakeCount(unittest.TestCase):
    """Die Stueckzahl eines Mondzugs (par.13). Zaehlweise geprueft an `execution.rs:262-300`:
    je kleinem Stapel HOECHSTENS EINER, und nur wenn er oben liegt (`factory.rs:86-108`,
    Index 0 = unten), aus dem Pool der grossen Fabrik dagegen ALLE der Farbe
    (`factory.rs:196-208`)."""

    def test_counts(self):
        cases = [
            ("tops_and_the_whole_pool", "türkis", 4),   # 2 Spitzen + 2 Pool
            # Blau liegt in F1 und F3 unten und in F2 oben -> nur der eine zaehlt.
            ("buried_tiles_do_not_count", "blau", 1),
            ("pool_only", "gelb", 1),
            ("absent_colour_is_zero", "schwarz", 0),
        ]
        for name, color, expected in cases:
            with self.subTest(case=name):
                self.assertEqual(cp.moon_take_count(moon_state(), color), expected)


def _moon_line(st, prefix="  s m "):
    return [l for l in cp.legal_moves_text(st, {"me": 1}).splitlines() if l.startswith(prefix)][0]


class OverflowWarning(unittest.TestCase):
    """Die Warnzeile ist der eigentliche Zweck: viermal in g08-g10 sind Steine auf die
    Strafleiste gefallen, weil die Stueckzahl nirgends stand (par.13, -15 Punkte)."""

    def test_line_carries_count_and_overflow(self):
        line = _moon_line(moon_state())
        self.assertIn("s m türkis x4", line)
        self.assertIn("UEBERLAUF", line)
        self.assertIn("R0 +3", line)   # Kapazitaet 1, vier Steine
        self.assertIn("R1 +2", line)
        self.assertNotIn("R3", line.split("UEBERLAUF")[1])  # Kapazitaet 4 fasst alle
        # Nur Aktion C bekommt die Zahl -- bei einer Sonnenseite steht die Stueckzahl
        # ablesbar in der Fabrikzeile, und die Zeile soll nicht laenger werden.
        self.assertEqual(_moon_line(moon_state(), "  s 2 "), "  s 2 blau 1")

    def test_overflow_counts_only_the_free_places(self):
        partly = moon_state([{"index": 3, "capacity": 4, "color": "türkis",
                              "tiles": ["türkis", "türkis"]}])
        partly["valid_moves"] = [v for v in partly["valid_moves"] if v.get("row") in (3, -1)]
        fits = moon_state([{"index": 5, "capacity": 6, "color": None, "tiles": []}])
        fits["valid_moves"] = [{"type": "stone", "source": "SMALL_FACTORY_MOON", "factory_id": None,
                                "color": "türkis", "row": 5, "moon_order": []}]
        # (Fall, Stellung, im Text, nicht im Text)
        cases = [
            ("partly_filled_row", partly, ["R3 +2"], []),   # 4 Steine, nur zwei Plaetze frei
            ("no_warning_when_everything_fits", fits, ["x4"], ["UEBERLAUF"]),
        ]
        for name, st, present, absent in cases:
            with self.subTest(case=name):
                line = _moon_line(st)
                for needle in present:
                    self.assertIn(needle, line)
                for needle in absent:
                    self.assertNotIn(needle, line)


class MoveParserTolerance(unittest.TestCase):
    def test_count_token_is_ignored(self):
        """Wer die Zeile samt Anzeige kopiert, soll nicht abgewiesen werden."""
        calls = []

        class G:
            def state_json(self):
                import json as _j
                return _j.dumps({"valid_moves": []})

            def apply_stone(self, *a):
                calls.append(a)

        cp.apply_move(G(), {"me": 1}, "s m türkis x4 3")
        self.assertEqual(calls, [("SMALL_FACTORY_MOON", "türkis", 3, None, None)])


def drawn_state():
    """Ziehserie mit zwei gezogenen Platten (#17 spezial, #2 wild), #5 liegt in der Auslage."""
    return {
        "phase": "drafting", "current_player": 0, "round": 2,
        "dome_display": [{"id": 5, "spaces": [space("gelb"), space("rot"), space(None, "WILD"), space("blau")]}],
        "pending_stack_draw": [
            {"id": 17, "bonus": 3, "spaces": [space("gelb"), space(None, "SPECIAL"), space("schwarz"), space("rot")]},
            {"id": 2, "spaces": [space("blau"), space("rot"), space(None, "WILD"), space("gelb")]},
        ],
        "valid_moves": [
            {"type": "dome_stack_peek"},
            {"type": "dome_stack_choose", "chosen_id": 17, "slot_row": 0, "slot_col": 0},
            {"type": "dome_stack_choose", "chosen_id": 2, "slot_row": 0, "slot_col": 0},
        ],
        "players": [],
    }


class DrawnFrontsHiddenUntilStop(unittest.TestCase):
    """par.14 (2026-10-08): beim Ziehen zeigt das Fenster von gezogenen Stapelplatten nur die
    Rueckseite (Typ). Die Design-Nummer wuerde die Vorderseite ueber den 18er-Katalog verraten
    (`known_designs`), darum bleibt auch sie verdeckt, bis `stop` umdreht."""

    def test_known_designs_excludes_drawn_until_stop(self):
        st = drawn_state()
        self.assertNotIn(17, cp.known_designs(st))
        self.assertIn(5, cp.known_designs(st))
        self.assertIn(17, cp.known_designs(st, include_drawn=True))

    def test_legal_moves_offer_stop_until_revealed(self):
        # (Fall, Marke, im Text, nicht im Text)
        cases = [
            ("before_stop_offers_stop_instead_of_choose", {"me": 0},
             ["  stop", "  peek"], ["choose 17", "choose 2"]),
            ("after_stop_the_choose_moves_name_the_tiles", {"me": 0, "drawn_revealed": True},
             ["choose 17", "choose 2"], ["  stop"]),
        ]
        for name, m, present, absent in cases:
            with self.subTest(case=name):
                txt = cp.legal_moves_text(drawn_state(), m)
                for needle in present:
                    self.assertIn(needle, txt)
                for needle in absent:
                    self.assertNotIn(needle, txt)

    def test_revealed_needs_both_flag_and_drawn_tiles(self):
        st = drawn_state()
        self.assertFalse(cp.drawn_revealed(st, {"me": 0}))
        self.assertTrue(cp.drawn_revealed(st, {"me": 0, "drawn_revealed": True}))
        st["pending_stack_draw"] = []
        self.assertFalse(cp.drawn_revealed(st, {"me": 0, "drawn_revealed": True}))

    def test_render_hides_fronts_until_stop(self):
        st = drawn_state()
        hidden = cp.render(st, {"me": 0, "ai_player": 1}, {})
        self.assertIn("gezogen: 2 verdeckt (spezial, wild)", hidden)
        # In der Designliste MUSS die Nummer stehen (sonst verriete ihr Fehlen die Platte), sonst nirgends.
        self.assertIn("Designs: #2 #17", hidden)
        self.assertEqual(hidden.count("#17"), 1)
        self.assertNotIn("#17[", hidden)
        self.assertNotIn("#2[", hidden)
        shown = cp.render(st, {"me": 0, "ai_player": 1, "drawn_revealed": True}, {})
        self.assertIn("#17[", shown)
        self.assertIn("#2[", shown)

    def test_choose_is_rejected_before_stop_and_peek_resets(self):
        import json

        class G:
            def __init__(self):
                self.peeked = 0

            def state_json(self):
                return json.dumps(drawn_state())

            def apply_dome_stack_peek(self):
                self.peeked += 1
                return "wild"

            def apply_dome_stack_choose(self, *a):
                raise AssertionError("choose darf vor stop nicht bei der Engine ankommen")

        g, m = G(), {"me": 0}
        with self.assertRaises(ValueError):
            cp.apply_move(g, m, "choose 17 0 0")
        self.assertIn("offen", cp.apply_move(g, m, "stop"))
        self.assertTrue(m["drawn_revealed"])
        cp.apply_move(g, m, "peek")
        self.assertFalse(m["drawn_revealed"])
        self.assertEqual(g.peeked, 1)


class HiddenDrawStaysInDesignList(unittest.TestCase):
    """Fund g4p1b: die Liste der verdeckten Designs verriet vor `stop` die gezogene Platte."""

    def head(self, revealed):
        st = {"dome_stack_count": 2, "dome_pool_mask": [1, 1, 0], "dome_wild_remaining_frac": 0.5,
              "pending_stack_draw": [{"id": 2, "bonus": None, "spaces": []}]}
        return cp.stack_lines(st, {"me": 0, "drawn_revealed": revealed})[0]

    def test_drawn_id_is_listed_until_stop(self):
        self.assertIn("#2", self.head(False))
        self.assertTrue(self.head(True).split("Designs:")[1].split() == ["#0", "#1"])


class WinnerText(unittest.TestCase):
    def test_points_first_then_first_player_marker(self):
        self.assertEqual(cp.winner_text((100, 86), 1, 0), "Claude")
        self.assertEqual(cp.winner_text((100, 86), 1, 1), "KI")
        self.assertTrue(cp.winner_text((87, 87), 0, 0).startswith("Claude (Gleichstand"))
        self.assertTrue(cp.winner_text((87, 87), 1, 0).startswith("KI (Gleichstand"))


if __name__ == "__main__":
    unittest.main()
