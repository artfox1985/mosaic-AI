"""Waechter fuer die EINE Blockmittel-Regel (Durchsicht 2026-09-21, par.8h Fund 3).

Anlass: dieselbe Zusammenfassung stand dreimal im Baum, mit drei verschiedenen
Regeln fuer den angebrochenen letzten Block -- `plate_points_from_arena` zaehlte
ihn ab halber Blockgroesse mit, `probes/env_ab_swap_eval` immer,
`probes/arena_block_sd_probe` nie. Daran haengt laut CLAUDE.md die
Entscheidungsmetrik JEDER Arena-Auswertung ("Arena-Block-Korrelation").

Gemessen war die Divergenz folgenlos -- `paired_gating` wertet je Block aus und
stoppt darum auf einer Blockgrenze; genau ein Artefakt im Baum hat einen Rest,
ein Rauchtest mit n = 2. Dieser Test haelt fest, dass es dabei bleibt: er pinnt
die Regel UND dass alle drei Aufrufer dieselbe benutzen. Seit dem Aufraeumen
vom 2026-11-30 (Sonden geloescht) ist `plate_points_from_arena` der einzige
verbliebene Aufrufer.

Bezeichner englisch (CLAUDE.md 2026-08-24), Inhaltssprache deutsch.
"""

import pathlib
import sys
import unittest

_TOOLS = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(_TOOLS))
sys.path.insert(0, str(_TOOLS / "probes"))

from block_stats import block_means, block_t, cluster_se  # noqa: E402


class BlockMeans(unittest.TestCase):
    CASES = [
        # (Name, Werte, Blockgroesse, erwartet)
        ("full_blocks_are_plain_means", [1, 2, 3, 4, 5, 5, 5, 5, 5, 5], 5, [3.0, 5.0]),
        # Schwelle ist `max(1, block // 2)` -- bei 5 also 2.
        ("remainder_at_half_block_counts", [0, 0, 0, 0, 0, 4, 6], 5, [0.0, 5.0]),
        # Ein 1-Partie-Rest waere ein Datenpunkt mit der Streuung einer Einzelpartie.
        ("remainder_below_half_block_is_dropped", [0, 0, 0, 0, 0, 9], 5, [0.0]),
        ("block_one_keeps_every_value", [1, 2, 3], 1, [1.0, 2.0, 3.0]),
        ("empty_input_gives_no_blocks", [], 5, []),
    ]

    def test_block_means_per_case(self):
        for name, values, size, expected in self.CASES:
            with self.subTest(case=name):
                self.assertEqual(block_means(values, size), expected)

    def test_block_size_zero_is_refused(self):
        with self.assertRaises(ValueError):
            block_means([1, 2], 0)


class BlockT(unittest.TestCase):
    def test_t_is_zero_when_not_evaluable(self):
        """Kein auswertbarer Fall -- eine erkennbare 0 statt inf im Artefakt."""
        for name, values in (("below_two_blocks", [1, 2, 3]), ("without_spread", [2] * 10)):
            with self.subTest(case=name):
                _, m, t = block_t(values, 5)
                self.assertEqual((m, t), (2.0, 0.0))

    def test_t_is_positive_for_a_positive_shift(self):
        _, m, t = block_t([1, 1, 1, 1, 1, 3, 3, 3, 3, 3], 5)
        self.assertEqual(m, 2.0)
        self.assertGreater(t, 0.0)


class ClusterSe(unittest.TestCase):
    def test_equal_blocks_match_the_se_of_block_means(self):
        values, blocks = [1, 3, 2, 6, 5, 9, 0, 2], [0, 0, 1, 1, 2, 2, 3, 3]
        means = block_means(values, 2)
        m = sum(means) / 4
        expected = (sum((x - m) ** 2 for x in means) / 3 / 4) ** 0.5
        se, k = cluster_se(values, blocks)
        self.assertEqual(k, 4)
        self.assertAlmostEqual(se, expected)

    def test_single_block_has_no_se(self):
        self.assertEqual(cluster_se([1.0, 2.0], [0, 0]), (None, 1))


class AllThreeCallersShareTheRule(unittest.TestCase):
    """Der eigentliche Punkt: drei Aufrufer, eine Regel.

    Gemessen wird an der AUSGABE, nicht daran, ob der Import dasteht -- ein
    Waechter, der nur die Zeile prueft, faellt beim naechsten Umbau um.
    """

    WERTE = [0, 0, 0, 0, 0, 4, 6]   # Rest von 2 bei Blockgroesse 5: zaehlt mit

    def test_plate_points_from_arena(self):
        import plate_points_from_arena as a
        self.assertEqual(a.block_mean(self.WERTE, 5), block_means(self.WERTE, 5))
