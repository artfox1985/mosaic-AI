# -*- coding: utf-8 -*-
"""Schritt A (PREREG_entity_net_tiling.md par.4i-h-8): `tools/probes/solver_value_learnability.py`.

Kleine synthetische Tensoren und ein winziger synthetischer HDF5-Cache auf der CPU (Sekunden), kein echter
Cache, kein Wheel.
"""
from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path

import numpy as np
import torch

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO / "tools"))
sys.path.insert(0, str(REPO / "tools" / "probes"))

import neural_net  # noqa: E402
import tiling_module as tm  # noqa: E402
import solver_value_learnability as svl  # noqa: E402

W = 920


def synthetic_flat(n: int, seed: int = 0) -> torch.Tensor:
    """[n, 920] fp16: loeserfreie Spalten Zufall, die 90 Projektionsspalten sind eine EINFACHE Funktion davon
    (Vorzeichen der ersten 90 freien Spalten), estimated_score linear. Damit ist die Aufgabe loesbar."""
    g = torch.Generator().manual_seed(seed)
    flat = torch.randn(n, W, generator=g)
    free = list(tm.free_indices(W))
    solver = list(tm.SOLVER_INDICES)
    xf = flat[:, free]
    flat[:, solver[2:]] = (xf[:, :90] > 0).float()
    flat[:, solver[0]] = 0.5 * xf[:, 90]
    flat[:, solver[1]] = -0.25 * xf[:, 91]
    return flat.half()


class RowInfoTests(unittest.TestCase):
    """Stufe (c): Reihenwerte landen auf der Brettzeile der Reihe; "Farbe passt" folgt `dome.rs::accepts`."""

    def _state(self):
        full = torch.zeros(1, 920)
        planes = torch.zeros(1, neural_net.NUM_PLANES_CHANNELS, 6, 6)
        return full, planes

    def test_row_info_values_and_fit(self):
        with self.subTest(case="row_values_on_their_board_row"):
            full, planes = self._state()
            base = svl.PATTERN_ROW_BASE[0] + 6 * 3          # Reihe 3 des Spielers am Zug: 2 von 4, Farbe 2
            full[0, base] = 0.5
            full[0, base + 1 + 2] = 1.0
            ri = svl.row_info_planes(full, planes)
            self.assertTrue(torch.all(ri[0, 0, 3] == 0.5))
            self.assertEqual(float(ri[0, 0].sum()), 3.0)     # nur Zeile 3, 6 Zellen zu 0,5
            self.assertTrue(torch.all(ri[0, 2 + 2, 3] == 1.0))
            self.assertEqual(float(ri[0, 1].sum()), 0.0)     # nicht voll
        with self.subTest(case="fits_follows_accepts"):
            full, planes = self._state()
            base = svl.PATTERN_ROW_BASE[1] + 6 * 1          # Gegner, Reihe 1 voll, Farbe 4
            full[0, base] = 1.0
            full[0, base + 1 + 4] = 1.0
            g = 16                                          # Brettkanaele des Gegners
            for c, (typ, req, filled, locked) in enumerate([(12, 4, 0, 0), (12, 3, 0, 0), (13, -1, 0, 0),
                                                           (14, -1, 0, 0), (12, 4, 1, 0), (12, 4, 0, 1)]):
                planes[0, g + 0, 1, c] = 1.0
                planes[0, g + typ, 1, c] = 1.0
                if req >= 0:
                    planes[0, g + 7 + req, 1, c] = 1.0
                planes[0, g + 1, 1, c] = float(filled)
                planes[0, g + 15, 1, c] = float(locked)
            ri = svl.row_info_planes(full, planes)
            self.assertEqual(ri[0, 8 + 7, 1].tolist(), [1.0, 0.0, 1.0, 0.0, 0.0, 0.0])
            self.assertEqual(float(ri[0, 8 + 7].sum()), 2.0)
            self.assertEqual(float(ri[0, 8 + 1, 1].sum()), 6.0)


class MetricTests(unittest.TestCase):
    def test_exact_projection(self):
        with self.subTest(case="own_side_selection_and_exact"):
            target = torch.zeros(4, 90)
            logits = torch.full((4, 90), -5.0)              # alles "0" vorhergesagt
            self.assertEqual(svl.exact_projection(logits, target, "own"), 1.0)
            target[0, 3] = 1.0                              # eigene Seite, Zeile 0 falsch
            target[1, 60] = 1.0                             # Gegnerseite, Zeile 1: eigene Seite bleibt richtig
            self.assertAlmostEqual(svl.exact_projection(logits, target, "own"), 0.75)
            self.assertAlmostEqual(svl.exact_projection(logits, target, "opp"), 0.75)
            logits[0, 3] = 2.0                              # Zeile 0 jetzt richtig
            self.assertAlmostEqual(svl.exact_projection(logits, target, "own"), 1.0)
        with self.subTest(case="exact_needs_all_45_values"):
            target = torch.ones(1, 90)
            logits = torch.full((1, 90), 3.0)
            self.assertEqual(svl.exact_projection(logits, target, "own"), 1.0)
            logits[0, 44] = -3.0                            # letzter eigener Wert falsch
            self.assertEqual(svl.exact_projection(logits, target, "own"), 0.0)
            logits[0, 44] = 3.0
            logits[0, 45] = -3.0                            # erster Gegnerwert: eigene Seite unberuehrt
            self.assertEqual(svl.exact_projection(logits, target, "own"), 1.0)
            self.assertEqual(svl.exact_projection(logits, target, "opp"), 0.0)
        with self.subTest(case="zero_baseline"):
            target = torch.zeros(4, 90)
            target[0, 0] = 1.0
            self.assertAlmostEqual(svl.zero_baseline_exact(target, "own"), 0.75)

    def test_scalar_metrics(self):
        with self.subTest(case="bce_matches_formula"):
            logits = torch.tensor([[0.0, 2.0]])
            target = torch.tensor([[1.0, 0.0]])
            want = (np.log(2.0) + np.log1p(np.exp(2.0))) / 2
            self.assertAlmostEqual(svl.projection_bce(logits, target), want, places=6)
        with self.subTest(case="marginal_bce_of_constant_column_is_zero_ish"):
            self.assertLess(svl.marginal_bce(torch.zeros(10, 90)), 1e-5)
        with self.subTest(case="r2"):
            t = torch.tensor([0.0, 1.0, 2.0, 3.0])
            self.assertAlmostEqual(svl.r2_score(t, t), 1.0)
            self.assertAlmostEqual(svl.r2_score(torch.full_like(t, 1.5), t), 0.0)
            self.assertTrue(np.isnan(svl.r2_score(t, torch.ones(4))))

    def test_summary_and_classification(self):
        with self.subTest(case="summarize_and_by_round"):
            n = 6
            y = torch.zeros(n, 92)
            y[:, 0] = torch.arange(n).float()
            y[:, 1] = torch.arange(n).float() * 2
            est = y[:, :2].clone()
            logits = torch.full((n, 90), -4.0)
            rounds = torch.tensor([1, 1, 2, 2, 2, 5])
            m = svl.summarize(est, logits, y)
            self.assertEqual(m["n_rows"], 6)
            self.assertEqual(m["exact_own_projection"], 1.0)
            self.assertAlmostEqual(m["r2_est_own"], 1.0)
            br = svl.summarize_by_round(est, logits, y, rounds)
            self.assertEqual(sorted(br), ["1", "2", "5"])
            self.assertEqual(br["2"]["n_rows"], 3)
        with self.subTest(case="thresholds_and_classification"):
            good = {"exact_own_projection": 0.95, "projection_bce": 0.01, "r2_est_own": 0.99, "r2_est_opp": 0.985}
            self.assertEqual(svl.classify(good), "lernbar")
            mid = dict(good, exact_own_projection=0.7)
            self.assertTrue(svl.classify(mid).startswith("unentschieden"))
            bad = dict(good, exact_own_projection=0.3)
            self.assertEqual(svl.classify(bad), "in dieser Bauform nicht lernbar")
            self.assertFalse(svl.thresholds_met(dict(good, r2_est_opp=0.9))["r2_estimated_score"])


class StoreTests(unittest.TestCase):
    def test_batch_split_and_spread_segments(self):
        with self.subTest(case="batch_splits_free_and_solver_columns"):
            flat = synthetic_flat(8)
            store = svl.RowStore(flat, None, torch.ones(8, dtype=torch.int8))
            x, p, y = store.batch(torch.arange(4), torch.device("cpu"), False)
            self.assertEqual(tuple(x.shape), (4, W - tm.N_SOLVER))
            self.assertEqual(tuple(y.shape), (4, tm.N_SOLVER))
            self.assertIsNone(p)
            want = neural_net.drop_solver_values(flat[0].float())
            self.assertTrue(torch.equal(x[0], want))
            self.assertTrue(torch.equal(y[0], flat[0, list(tm.SOLVER_INDICES)].float()))
        with self.subTest(case="spread_segments"):
            segs = svl.spread_segments(1000, 100, 10)
            self.assertEqual(sum(b - a for a, b in segs), 100)
            self.assertEqual(len(segs), 10)
            self.assertTrue(all(0 <= a < b <= 1000 for a, b in segs))

    def test_read_from_synthetic_h5_and_planes_unpack(self):
        import h5py
        n = 50
        flat = synthetic_flat(n).numpy()
        planes = np.zeros((n, neural_net.PLANES_PACKED_ROW_BYTES), dtype=np.uint8)
        rounds = (np.arange(n) % 5 + 1).astype(np.int8)
        with tempfile.TemporaryDirectory() as d:
            path = str(Path(d) / "c.h5")
            with h5py.File(path, "w") as hf:
                hf.create_dataset("states", data=flat, chunks=(16, 4), compression="gzip")
                hf.create_dataset("planes_packed", data=planes)
                hf.create_dataset("rounds", data=rounds)
            store = svl.load_segments(h5py, path, [(0, 20), (30, 50)], True)
            self.assertEqual(len(store), 40)
            self.assertEqual(int(store.rounds[20]), int(rounds[30]))
            x, p, y = store.batch(torch.arange(5), torch.device("cpu"), True)
            self.assertEqual(tuple(p.shape), (5, neural_net.NUM_PLANES_CHANNELS, 6, 6))
            stream = svl.BlockStream(h5py, path, False, 2, 1)
            self.assertEqual(stream.block, 16)
            seen = sum(len(pool) for pool in stream.pools(1))
            self.assertEqual(seen, n)


class FitTests(unittest.TestCase):
    def test_overfit_mlp_reaches_exact_one_on_solvable_set(self):
        flat = synthetic_flat(256)
        store = svl.RowStore(flat, None, torch.ones(256, dtype=torch.int8))
        hist = svl.fit_overfit(store, "mlp", "hidden=128,layers=2", 3e-3, 64, 400, 1.0, torch.device("cpu"), 1,
                               print_every=1000, log=lambda *a, **k: None, target_exact=1.0)
        ex = hist[-1]["train_rows_eval"]["overall"]["exact_own_projection"]
        self.assertEqual(ex, 1.0, f"exact {ex} nach {len(hist)} Epochen")
        self.assertLess(len(hist), 400)

    def test_cells_model_forward_and_loss_run(self):
        flat = synthetic_flat(8)
        planes = torch.zeros(8, neural_net.PLANES_PACKED_ROW_BYTES, dtype=torch.uint8)
        store = svl.RowStore(flat, planes, torch.ones(8, dtype=torch.int8))
        model = svl.build_model("cells", store.free_width, "")
        x, p, y = store.batch(torch.arange(8), torch.device("cpu"), True)
        est, lg = svl.predict(model, "cells", x, p)
        self.assertEqual(tuple(est.shape), (8, 2))
        self.assertEqual(tuple(lg.shape), (8, 90))
        loss, bce, mse = svl.loss_parts(est, lg, y, 1.0)
        loss.backward()
        self.assertTrue(torch.isfinite(loss))
        ev = svl.evaluate(model, "cells", store, torch.device("cpu"))
        self.assertEqual(ev["overall"]["n_rows"], 8)


if __name__ == "__main__":
    unittest.main()
