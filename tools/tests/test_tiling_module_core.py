# -*- coding: utf-8 -*-
"""Kern des zurueckgebauten Arms D3 (`engine/py/tiling_module.py`, E7 2026-12-21): Index-Tabelle der 92
Loeser-Werte, Projektions-Geometrie, `parse_spec`, `TilingModule` und `CellTilingModule`. Die Tests des
Gesamtnetzes (`CombinedTilingNet`, Stufen, Export) sind mit dem Arm entfallen.

Winzige Netze auf der CPU (Sekunden), kein Cache, kein Wheel.
Aufruf: python -X utf8 -m unittest tools.tests.test_tiling_module_core
"""
from __future__ import annotations

import sys
import unittest
from pathlib import Path

import torch

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO))

import neural_net  # noqa: E402
import tiling_module as tm  # noqa: E402

FULL = 920
FREE = FULL - 92
B = 5
C = neural_net.NUM_PLANES_CHANNELS


class IndexTable(unittest.TestCase):
    def test_free_width_is_engine_width(self):
        self.assertEqual(len(tm.free_indices(FULL)), 828)
        self.assertEqual(tm.N_SOLVER, 92)
        self.assertEqual(tm.SOLVER_INDICES, tuple(neural_net.SOLVER_INPUT_INDICES))

    def test_free_indices_complement_solver_indices(self):
        free = tm.free_indices(FULL)
        self.assertEqual(sorted(set(free) | set(tm.SOLVER_INDICES)), list(range(FULL)))
        self.assertFalse(set(free) & set(tm.SOLVER_INDICES))
        self.assertEqual(list(free), sorted(free))
        x = torch.arange(FULL, dtype=torch.float32)
        self.assertTrue(torch.equal(x[list(free)], neural_net.drop_solver_values(x)))

    def test_projection_geometry(self):
        self.assertEqual(tm.PROJ_PER_PLAYER, tm.N_CELLS + tm.N_SLOTS)
        self.assertEqual(2 + 2 * tm.PROJ_PER_PLAYER, tm.N_SOLVER)
        # die Projektion steht ab 794: je Spieler 36 Zellen, dann 9 Slots (features.rs:694-702, 633)
        for p in range(2):
            for j in range(45):
                self.assertEqual(tm.SOLVER_INDICES[2 + 45 * p + j], 794 + 45 * p + j)


class Spec(unittest.TestCase):
    def test_defaults_and_overrides(self):
        self.assertEqual(tm.parse_spec(None), tm.SPEC_DEFAULTS)
        sp = tm.parse_spec("hidden=8,layers=2")
        self.assertEqual((sp["hidden"], sp["layers"]), (8, 2))
        self.assertEqual(tm.parse_spec("cells=1")["cell_d"], 64)

    def test_rejections(self):
        for bad in ("hidden=0", "layers=0", "nope=1", "hidden", "cells=2", "cells=1,cell_d=10,cell_heads=4",
                    "cells=1,trunk=1", "cells=1,extra=2", "cells=1,mse_norm=1", "cells=1,cell_blocks=0",
                    "w_mse=-1", "anchor=", "mse_norm=2"):
            with self.assertRaises(ValueError, msg=bad):
                tm.parse_spec(bad)


class MlpModule(unittest.TestCase):
    def test_shapes_and_row_independence(self):
        torch.manual_seed(0)
        mod = tm.TilingModule(FREE, hidden=8, layers=3, extra_channels=2)
        x = torch.rand(B, FREE)
        out, hidden = mod.forward_with_hidden(x)
        self.assertEqual(tuple(out.shape), (B, tm.N_SOLVER + 2))
        self.assertEqual(tuple(hidden.shape), (B, 8))
        self.assertTrue(torch.allclose(mod(x[:1]), out[:1], atol=1e-6))
        with self.assertRaises(ValueError):
            tm.TilingModule(FREE, layers=0)


class CellModule(unittest.TestCase):
    """`CellTilingModule`: Zuordnung Zelle/Slot gegen die Rust-Reihenfolge."""

    def test_shapes_and_sigmoid_range(self):
        torch.manual_seed(0)
        mod = tm.CellTilingModule(FREE, C, d=8, blocks=1, heads=2)
        g = torch.Generator().manual_seed(1)
        planes, x_free = torch.rand(B, C, 6, 6, generator=g), torch.rand(B, FREE, generator=g)
        mod.eval()
        with torch.no_grad():
            est, logits, hidden = mod.forward_parts(planes, x_free)
            out = mod(planes, x_free)
        self.assertEqual(tuple(est.shape), (B, 2))
        self.assertEqual(tuple(logits.shape), (B, 90))
        self.assertEqual(tuple(hidden.shape), (B, 8))
        self.assertEqual(tuple(out.shape), (B, 92))
        self.assertTrue(bool(((out[:, 2:] >= 0) & (out[:, 2:] <= 1)).all()))
        self.assertEqual(mod.cell_cfg.tolist(), [8, 1, 2])
        with self.assertRaises(ValueError):
            tm.CellTilingModule(FREE, C, d=10, blocks=1, heads=4)

    def test_cell_positions_follow_slot_and_space_order(self):
        # Zelle k = Slot * 4 + si (tiling_solver.rs:693); Planes-Position r = sr*2 + si//2, c = sc*2 + si%2
        # (neural_net.py:917-918). Unabhaengig neu gebaut: ein Marker an (sr, sc, si) muss bei Zelle k landen.
        mod = tm.CellTilingModule(FREE, C, d=8, blocks=1, heads=2)
        self.assertEqual(sorted(tm.CELL_POSITIONS), list(range(36)))
        for sr in range(3):
            for sc in range(3):
                for si in range(4):
                    k = (sr * 3 + sc) * 4 + si
                    planes = torch.zeros(1, C, 6, 6)
                    planes[0, 0, sr * 2 + si // 2, sc * 2 + si % 2] = 1.0
                    cells = planes.flatten(2).transpose(1, 2).index_select(1, mod._cell_pos)
                    self.assertEqual(int(cells[0, :, 0].argmax()), k)
                    self.assertEqual(float(cells[0, :, 0].sum()), 1.0)

    def test_output_layout_matches_solver_indices(self):
        torch.manual_seed(0)
        mod = tm.CellTilingModule(FREE, C, d=8, blocks=1, heads=2)
        with torch.no_grad():
            for lin, bias in ((mod.cell_head, (1.0, -1.0)), (mod.slot_head, (2.0, -2.0)),
                              (mod.score_head, (0.3, 0.7))):
                lin.weight.zero_()
                lin.bias.copy_(torch.tensor(bias))
            out = mod(torch.rand(B, C, 6, 6), torch.rand(B, FREE))
        sg = torch.sigmoid
        self.assertTrue(torch.allclose(out[:, 0], torch.full((B,), 0.3)))
        self.assertTrue(torch.allclose(out[:, 1], torch.full((B,), 0.7)))
        want = {(2, 38): sg(torch.tensor(1.0)), (38, 47): sg(torch.tensor(2.0)),
                (47, 83): sg(torch.tensor(-1.0)), (83, 92): sg(torch.tensor(-2.0))}
        for (a, b), v in want.items():
            self.assertTrue(torch.allclose(out[:, a:b], v.expand(B, b - a)), (a, b))

    def test_cell_token_reads_its_own_position(self):
        # Marker auf der Planes-Position von Zelle k veraendert die Ausgabe von Zelle k: mit einem Block ohne
        # Aufmerksamkeitsmischung (nur Einbettung + Kopf) eindeutig.
        mod = tm.CellTilingModule(FREE, C, d=8, blocks=1, heads=2)
        mod.blocks[0] = torch.nn.Identity()
        with torch.no_grad():
            mod.cell_embed.weight.normal_()
            mod.cell_head.weight.normal_()
        x_free = torch.zeros(1, FREE)
        with torch.no_grad():
            base_out = mod(torch.zeros(1, C, 6, 6), x_free)
        for k in (0, 1, 5, 17, 35):
            planes = torch.zeros(1, C, 6, 6)
            planes[0, 3, tm.CELL_POSITIONS[k] // 6, tm.CELL_POSITIONS[k] % 6] = 1.0
            with torch.no_grad():
                diff = (mod(planes, x_free) - base_out)[0]
            changed = [j for j in range(2, 92) if abs(float(diff[j])) > 1e-9]
            # Ego-Zelle k (2 + k) und Gegner-Zelle k (47 + k) aendern sich; Slot-Ausgaben nur im Slot k // 4
            cells_changed = [j for j in changed if (2 <= j < 38) or (47 <= j < 83)]
            self.assertEqual(sorted(cells_changed), [2 + k, 47 + k], k)


class RetiredGuard(unittest.TestCase):
    def test_train_has_no_d3_options_any_more(self):
        text = (REPO / "train.py").read_text(encoding="utf-8")
        self.assertNotIn("tiling_module", text)
        self.assertNotIn("tiling-module", text)


if __name__ == "__main__":
    unittest.main()
