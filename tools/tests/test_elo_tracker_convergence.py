# -*- coding: utf-8 -*-
"""Der Elo-Fit laeuft bis zur Konvergenz, nicht fest 500 Iterationen (Nutzer-Auftrag 2026-12-11).

Anlass: mit festen 500 Iterationen stand Tessa auf dem Register vom 2026-10-09 bei 1660 statt 1671
und nach dem Nachtrag eines nur ueber sie angehaengten Teilgraphen bei 1620. Geprueft:
- eine lange Kette (langsamer Modus des MM) liefert die exakte MLE einer Kette,
- ein Teilgraph, der nur ueber einen Knoten haengt, verschiebt diesen Knoten nicht,
- der Fit meldet Konvergenz, und ein ungeschlagener Knoten bremst den Rest nicht aus.
"""
from __future__ import annotations

import math
import os
import sys
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), ".."))
import elo_tracker as et  # noqa: E402

A = et.ANCHOR_NAME
S = et.ANCHOR_SIMS


def row(a, b, wa, wb, sa=400, sb=400):
    return {"date": "2026-12-11", "player_a": a, "sims_a": sa, "player_b": b, "sims_b": sb,
            "wins_a": wa, "wins_b": wb, "n": wa + wb, "comment": "Test", "units": "",
            "early_stop": False}


def elo_diff(p):
    return math.log10(p / (1 - p)) * 400


class Convergence(unittest.TestCase):
    def test_chain_reaches_exact_mle(self):
        # Kette Anker - k1 - ... - k30, je Kante 60:40: MLE je Glied exakt elo_diff(0,6).
        rows = [row("k1", A, 60, 40, sb=S)]
        rows += [row(f"k{i + 1}", f"k{i}", 60, 40) for i in range(1, 30)]
        fitted, *_ = et.fit_all(rows)
        step = elo_diff(0.6)
        for i in (1, 10, 30):
            self.assertAlmostEqual(fitted[et.node_key(f"k{i}", 400)][0], et.ANCHOR_ELO + i * step, delta=0.01)

    def test_pendant_subgraph_does_not_move_its_hinge(self):
        base = [row("hub", A, 70, 30, sb=S), row("hub", "x", 55, 45), row("x", A, 60, 40, sb=S)]
        tail = [row(f"t{i}", "hub", 30 + i, 70 - i) for i in range(20)]
        tail += [row(f"t{i + 1}", f"t{i}", 50, 50) for i in range(19)]
        before = et.fit_all(base)[0][et.node_key("hub", 400)][0]
        after = et.fit_all(base + tail)[0][et.node_key("hub", 400)][0]
        self.assertAlmostEqual(before, after, delta=0.01)

    def test_reports_convergence_despite_unbeaten_node(self):
        rows = [row("k1", A, 60, 40, sb=S), row("k2", "k1", 60, 40), row("sweeper", "k2", 10, 0)]
        nodes, wins, games = et._build_graph(rows)
        comp = next(c for c in et._connected_components(nodes, games) if et.ANCHOR_KEY in c)
        st = {}
        et._mm_fit(comp, wins, games, anchor=et.ANCHOR_KEY, stats=st)
        self.assertTrue(st["converged"])
        self.assertLess(st["iters"], et.MM_MAX_ITERS)


if __name__ == "__main__":
    unittest.main()
