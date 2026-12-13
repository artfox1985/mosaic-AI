"""g3-b10 (PREREG_entity_g3_window.md par.15.2/15.3/15.5 Nr. 6): `--lr-schedule-start-epoch` mit Bruchteil.

Der Cosine-Plan steppt je EPOCHE (train.py, `lr_scheduler.step()` am Epochenende), die LR ist innerhalb
einer Epoche konstant. Ein Lauf ab Zwischenstand e1p75 (Schritt `first_epoch_snapshot_steps`) mit Start
0.75 laeuft darum die Rest-Epoche mit der LR der Plan-Epoche 1, danach ganze Epochen mit den Werten des
durchgehenden Laufs. Geprueft: Fehlerfunktion, ganze Zahlen bitgleich zum Bestand, LR je Schritt gegen
den durchgehenden Lauf, Epochenzaehlung (Rest-Epoche, dann ganze Epochen bis zur vollen Zahl), die
Teilepoche in `_train_one_epoch`, Knopfwert fuer Manifest/Fingerabdruck.

Aufruf: python -X utf8 -m unittest tools.tests.test_lr_start_fraction
"""
from __future__ import annotations

import math
import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO / "tools"))
sys.path.append(str(REPO / "tools" / "tests"))

import torch  # noqa: E402

import train  # noqa: E402

T_MAX = 12
BASE = 5e-5
N_BATCHES = 74


def _opt():
    p = torch.nn.Parameter(torch.zeros(1))
    return torch.optim.Adam([p], lr=BASE)


def _run_lrs(start, epochs, n_batches=N_BATCHES):
    """LR je Schritt eines Laufs: [(Plan-Epoche 1-basiert, Schritte, [lr je Schritt])] je Epoche des
    Laufs, mit der Teilepoche an erster Stelle bei Bruchteil. Spiegel der Schleife in train()."""
    whole, frac = train.split_lr_start_epoch(start)
    opt = _opt()
    sch = train.build_cosine_scheduler(opt, T_MAX, start)
    partial = train.lr_start_partial_batches(frac, n_batches)
    out = []
    for epoch in range(epochs):
        n = partial if (epoch == 0 and partial) else n_batches
        out.append((whole + epoch + 1, n, [opt.param_groups[0]["lr"]] * n))
        sch.step()
    return out


def _continuous(epochs=4):
    return _run_lrs(0, epochs)


class Error(unittest.TestCase):
    def test_fraction_accepted_bounds_kept(self):
        e = train.lr_schedule_start_epoch_error
        self.assertIsNone(e(0.75, "cosine", T_MAX, 4, False))
        self.assertIsNone(e(1.5, "cosine", T_MAX, 4, False))
        self.assertIsNone(e(0.25, "cosine", T_MAX, 4, True))
        self.assertIsNotNone(e(9.5, "cosine", T_MAX, 4, False))     # floor 9 + 4 > 12
        self.assertIsNotNone(e(0.75, "cosine", None, 4, False))
        self.assertIsNotNone(e(0.75, "plateau", T_MAX, 4, False))
        for bad in (-0.25, float("nan"), float("inf"), True, "0.75"):
            self.assertIsNotNone(e(bad, "cosine", T_MAX, 4, False), bad)
        self.assertIsNone(e(0, "none", None, 4, False))
        self.assertIsNone(e(0.0, "none", None, 4, False))

    def test_split(self):
        self.assertEqual(train.split_lr_start_epoch(2), (2, 0.0))
        self.assertEqual(train.split_lr_start_epoch(2.0), (2, 0.0))
        self.assertEqual(train.split_lr_start_epoch(0.75), (0, 0.75))
        self.assertEqual(train.split_lr_start_epoch(1.5), (1, 0.5))
        self.assertEqual(train.split_lr_start_epoch(0.1 + 0.2 + 0.45), (0, 0.75))   # Gleitkomma-Rauschen

    def test_knob_value_int_for_whole(self):
        self.assertIsInstance(train.lr_start_epoch_knob_value(2.0), int)
        self.assertEqual(train.lr_start_epoch_knob_value(2.0), 2)
        self.assertEqual(train.lr_start_epoch_knob_value(0.75), 0.75)


class WholeNumbersUnchanged(unittest.TestCase):
    def test_scheduler_matches_closed_form_and_existing_recursion(self):
        for k in (0, 1, 2, 3):
            lrs = [e[2][0] for e in _run_lrs(k, 4)]
            want = [BASE * train.cosine_lr_factor(k + i, T_MAX) for i in range(4)]
            for a, b in zip(lrs, want):
                self.assertAlmostEqual(a, b, places=15, msg=k)
            for _, n, _l in _run_lrs(k, 4):
                self.assertEqual(n, N_BATCHES)                       # keine Teilepoche

    def test_float_whole_equals_int(self):
        a = [e[2][0] for e in _run_lrs(2, 4)]
        b = [e[2][0] for e in _run_lrs(2.0, 4)]
        self.assertEqual(a, b)

    def test_zero_is_plain_cosine(self):
        opt = _opt()
        sch = train.build_cosine_scheduler(opt, T_MAX, 0)
        self.assertEqual(type(sch).__name__, "CosineAnnealingLR")
        self.assertEqual(sch.last_epoch, 0)

    def test_partial_batches_whole_is_all(self):
        self.assertEqual(train.lr_start_partial_batches(0.0, N_BATCHES), N_BATCHES)


class FractionLrPerStep(unittest.TestCase):
    def test_run_from_snapshot_matches_continuous_run_from_that_step(self):
        """Lauf ab e1p<NN> mit Start 0.<NN> hat je Schritt dieselbe LR wie der durchgehende Lauf."""
        cont = _continuous(4)
        flat = [lr for _, _, lrs in cont for lr in lrs]              # LR je Schritt, 4 * 74
        for frac in (0.25, 0.5, 0.75):
            (step,) = train.first_epoch_snapshot_steps([frac], N_BATCHES).keys()
            run = _run_lrs(frac, 4)
            run_flat = [lr for _, _, lrs in run for lr in lrs]
            self.assertEqual(run_flat, flat[step:], frac)
            self.assertEqual(len(run_flat), 4 * N_BATCHES - step)

    def test_snapshot_in_later_epoch(self):
        """Start 1.5: Rest-Epoche mit der LR der Plan-Epoche 2, dann Epochen 3 bis 5 (4 Epochen)."""
        cont = _run_lrs(0, 6)
        flat = [lr for _, _, lrs in cont for lr in lrs]
        (step,) = train.first_epoch_snapshot_steps([0.5], N_BATCHES).keys()
        run = _run_lrs(1.5, 4)
        self.assertEqual([lr for _, _, lrs in run for lr in lrs],
                         flat[N_BATCHES + step: N_BATCHES + step + 3 * N_BATCHES + (N_BATCHES - step)])

    def test_first_partial_epoch_lr_is_plan_epoch_lr(self):
        run = _run_lrs(0.75, 4)
        self.assertAlmostEqual(run[0][2][0], BASE * train.cosine_lr_factor(0, T_MAX), places=15)
        self.assertAlmostEqual(run[1][2][0], BASE * train.cosine_lr_factor(1, T_MAX), places=15)


class EpochCounting(unittest.TestCase):
    def test_rest_epoch_then_whole_epochs_to_full_count(self):
        """Start 0.75, --epochs 4: Rest-Epoche (18 Batches) als Plan-Epoche 1, dann Plan-Epochen 2 bis 4
        ganz: Ende bei Plan-Epoche 4 = volle Epochenzahl des Bezugs; das Gesamtvolumen ist 4 Epochen
        minus der 56 Schritte vor dem Zwischenstand."""
        run = _run_lrs(0.75, 4)
        self.assertEqual([(ep, n) for ep, n, _ in run], [(1, 18), (2, 74), (3, 74), (4, 74)])
        self.assertEqual(sum(n for _, n, _ in run), 3 * 74 + 18)

    def test_partial_batches_use_snapshot_rounding(self):
        for frac, n in ((0.25, 74), (0.5, 74), (0.75, 74), (0.5, 3), (0.75, 1)):
            (step,) = train.first_epoch_snapshot_steps([frac], n).keys()
            self.assertEqual(train.lr_start_partial_batches(frac, n), max(1, n - step))
            self.assertGreaterEqual(train.lr_start_partial_batches(frac, n), 1)

    def test_plan_end_check_counts_rest_epoch_as_first(self):
        e = train.lr_schedule_start_epoch_error
        self.assertIsNone(e(0.75, "cosine", 4, 4, False))            # Ende bei Plan-Epoche 4 <= 4
        self.assertIsNotNone(e(0.75, "cosine", 3, 4, False))


class PartialEpochInLoop(unittest.TestCase):
    def test_max_batches_ends_epoch_after_n_batches(self):
        import dataclasses
        import test_towers_followup_arms as fa
        run = fa._EpochRun()
        setup = dataclasses.replace(run._setup(), value_weight=1.0, points_weight=0.5)
        calls = []
        net = fa._net(seed=11).train()
        opt = torch.optim.Adam(net.parameters(), lr=1e-3)
        batches = [run._batch(i) for i in range(1, 5)]
        out = train._train_one_epoch(net, batches, run._dataset(), opt, "cpu", "2d", len(batches), 0, setup,
                                     after_step=calls.append, max_batches=2)
        self.assertEqual(calls, [1, 2])
        self.assertTrue(math.isfinite(float(out["t_loss"])))

    def test_default_runs_whole_epoch(self):
        import dataclasses
        import test_towers_followup_arms as fa
        run = fa._EpochRun()
        setup = dataclasses.replace(run._setup(), value_weight=1.0, points_weight=0.5)
        calls = []
        net = fa._net(seed=11).train()
        opt = torch.optim.Adam(net.parameters(), lr=1e-3)
        batches = [run._batch(i) for i in range(1, 4)]
        train._train_one_epoch(net, batches, run._dataset(), opt, "cpu", "2d", len(batches), 0, setup,
                               after_step=calls.append)
        self.assertEqual(calls, [1, 2, 3])

    def test_parser_takes_fraction_and_recipe(self):
        import test_train_recipe as trr
        ns = trr.fresh_parser().parse_args(["--name", "x", "--lr-schedule-start-epoch", "0.75"])
        self.assertEqual(ns.lr_schedule_start_epoch, 0.75)
        ns = trr.fresh_parser().parse_args(["--name", "x", "--lr-schedule-start-epoch", "2"])
        self.assertEqual(ns.lr_schedule_start_epoch, 2)
        self.assertEqual(trr.fresh_parser().parse_args(["--name", "x"]).lr_schedule_start_epoch, 0)

    def test_train_refuses_fraction_with_snapshots(self):
        src = (REPO / "train.py").read_text(encoding="utf-8")
        self.assertIn("mit Bruchteil und --first-epoch-snapshots/--epoch-snapshots", src)


if __name__ == "__main__":
    unittest.main()
