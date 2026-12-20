# -*- coding: utf-8 -*-
"""A1-Sonde auf eingefrorenem Rumpf (tools/probes/round_block_probe.py,
PREREG_entity_value_target.md par.4k, Ergaenzungen zu A1 (2) und (3)).

Festgenagelt wird (Mini-Entity-Netz, synthetische Zeilen, keine Daten, kein GPU):
  1. Bau: Checkpoint plus Rundenbloecke in der Bauform des Baus; fehlende Schluessel nur die
     Bloecke; nur Blockparameter trainierbar; Checkpoint mit Bloecken wird abgewiesen.
  2. Training: nach einer Epoche haben sich NUR Blockparameter geaendert, der Hauptausgang
     ist bitgleich.
  3. Auslesung ueber die gespeicherten Flachspalten gleich der Auslesung ueber den vollen
     Flachvektor.
  4. Fruehstopp: je Block der Stand mit dem kleinsten Auswahl-Brier.
  5. Haelften: 75/75, disjunkt, gleiche Zuordnung wie tools/eu_offline_metric.py.
  6. Bericht: Block == Hauptausgang -> Differenzen 0; besserer Block -> Brier sig. kleiner.
"""
from __future__ import annotations

import sys
import unittest
from pathlib import Path

import numpy as np

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO / "tools"))
sys.path.insert(0, str(REPO / "tools" / "probes"))

import torch  # noqa: E402

import round_block_probe as rbp  # noqa: E402

K_MIN, K_MAX = -5, 5


def _base_ckpt(seed=0):
    from config import HIDDEN_SIZE, INPUT_SIZE
    from neural_net import MosaicEntityNet
    torch.manual_seed(seed)
    net = MosaicEntityNet(input_size=INPUT_SIZE, d_model=16, entity_layers=1, entity_heads=2,
                          opp_points_head=True, value_head_variant="margin",
                          margin_k_min=K_MIN, margin_k_max=K_MAX, margin_target="rest",
                          margin_leaf_mode="p")
    # BatchNorm-Laufstatistik ungleich Anfangswert, damit eval-Modus nicht trivial ist
    with torch.no_grad():
        for m in net.modules():
            if isinstance(m, torch.nn.BatchNorm1d):
                m.running_mean.uniform_(-0.1, 0.1)
                m.running_var.uniform_(0.5, 1.5)
    return {"model_state": net.state_dict(), "hidden_size": HIDDEN_SIZE}, net


def _rows(net, n=640, seed=0):
    from config import (FLAT_EGO_SCORE_INDEX, FLAT_OPP_SCORE_INDEX, FLAT_ROUND_INDEX,
                        FLAT_ROUND_SCALE, INPUT_SIZE)
    g = torch.Generator().manual_seed(seed)
    planes = torch.rand(n, net.planes_channels, 6, 6, generator=g)
    states = torch.rand(n, INPUT_SIZE, generator=g)
    rounds = torch.randint(1, 6, (n,), generator=g)
    states[:, FLAT_ROUND_INDEX] = rounds.float() / FLAT_ROUND_SCALE
    ego = torch.randint(0, 60, (n,), generator=g).float()
    opp = torch.randint(0, 60, (n,), generator=g).float()
    states[:, FLAT_EGO_SCORE_INDEX] = ego / 100.0
    states[:, FLAT_OPP_SCORE_INDEX] = opp / 100.0
    m_now = torch.round(states[:, FLAT_EGO_SCORE_INDEX] * 100) - torch.round(
        states[:, FLAT_OPP_SCORE_INDEX] * 100)
    m_eff = m_now + torch.randint(-8, 9, (n,), generator=g).float()
    m_eff = torch.where(m_eff == 0, torch.ones_like(m_eff), m_eff)
    outcome = (m_eff > 0).float()
    side_mix = torch.stack([torch.full((n,), 0.5), torch.rand(n, generator=g)], dim=1)
    return planes, states, rounds, m_eff, m_now, outcome, side_mix


def _cache(model, planes, states, rounds, m_eff, m_now, outcome, side_mix):
    with torch.no_grad():
        shared, _ = rbp.forward_features(model, planes, states)
    keep = torch.nonzero(rounds <= 4).view(-1)
    r2c = torch.full((rounds.numel(),), -1, dtype=torch.long)
    r2c[keep] = torch.arange(keep.numel())
    return {"feats": shared[keep].to(torch.float16), "row_to_cache": r2c, "m_eff": m_eff[keep],
            "m_now": m_now[keep], "outcome": outcome[keep], "rounds": rounds[keep],
            "side_mix": side_mix[keep]}, keep


class Build(unittest.TestCase):
    def test_only_block_keys_missing_and_only_blocks_trainable(self):
        ckpt, _ = _base_ckpt()
        model, rep = rbp.build_probe_model(ckpt, seed=3)
        self.assertTrue(rep["missing_keys"])
        for k in rep["missing_keys"]:
            self.assertTrue(k.startswith(rbp.BLOCK_PREFIX) or k == "margin_round_mode", k)
        self.assertEqual(rep["unexpected_keys"], [])
        self.assertEqual(model.margin_round_blocks, "leaf")
        n_block = sum(p.numel() for n, p in model.named_parameters() if n.startswith(rbp.BLOCK_PREFIX))
        self.assertEqual(rep["params_trainable"], n_block)
        for n, p in model.named_parameters():
            self.assertEqual(p.requires_grad, n.startswith(rbp.BLOCK_PREFIX), n)
        self.assertFalse(model.training)

    def test_checkpoint_with_blocks_is_rejected(self):
        ckpt, _ = _base_ckpt()
        model, _ = rbp.build_probe_model(ckpt, seed=3)
        with self.assertRaises(ValueError):
            rbp.build_probe_model({"model_state": model.state_dict(), "hidden_size": 512}, seed=3)

    def test_main_head_equals_checkpoint(self):
        ckpt, net = _base_ckpt()
        model, _ = rbp.build_probe_model(ckpt, seed=3)
        net.eval()
        planes, states, *_ = _rows(net, n=32)
        from neural_net import named_outputs
        with torch.no_grad():
            h_net = named_outputs(net, net(planes, states))
            _, h_probe = rbp.forward_features(model, planes, states)
        self.assertTrue(torch.equal(h_net["margin_logits"], h_probe["margin_logits"]))
        self.assertTrue(torch.equal(h_net["value_eu"], h_probe["value_eu_main"]))
        self.assertTrue(torch.equal(h_net["value_p"], h_probe["value_p_main"]))


class Training(unittest.TestCase):
    def test_only_block_parameters_change(self):
        ckpt, net = _base_ckpt()
        model, _ = rbp.build_probe_model(ckpt, seed=5)
        planes, states, rounds, m_eff, m_now, outcome, side_mix = _rows(net)
        cache, keep = _cache(model, planes, states, rounds, m_eff, m_now, outcome, side_mix)
        before = {n: p.detach().clone() for n, p in model.named_parameters()}
        with torch.no_grad():
            _, h0 = rbp.forward_features(model, planes, states)
        opt = torch.optim.Adam(rbp.block_parameters(model), lr=1e-2)
        rw = torch.ones(keep.numel())
        rw[::3] = 0.0  # Stichprobe/Wertgewicht 0 auf einem Drittel
        stats = rbp.train_blocks_epoch(model, opt, cache, rw, rounds.numel(), 64,
                                       torch.Generator().manual_seed(0), torch.device("cpu"), 0.2)
        self.assertEqual(stats["steps"], rounds.numel() // 64)
        for n, p in model.named_parameters():
            if n.startswith(rbp.BLOCK_PREFIX):
                self.assertFalse(torch.equal(before[n], p.detach()), n)
            else:
                self.assertTrue(torch.equal(before[n], p.detach()), n)
        with torch.no_grad():
            _, h1 = rbp.forward_features(model, planes, states)
        for k in ("margin_logits", "value_p_main", "value_eu_main", "policy"):
            self.assertTrue(torch.equal(h0[k], h1[k]), k)
        # A1-Auslesung: in R1-R4 hat sich `value_eu` (Block) bewegt, in R5 nicht
        r5 = rounds == 5
        self.assertTrue(torch.equal(h0["value_eu"][r5], h1["value_eu"][r5]))
        self.assertFalse(torch.equal(h0["value_eu"][~r5], h1["value_eu"][~r5]))

    def test_batch_without_block_rows_still_steps(self):
        ckpt, net = _base_ckpt()
        model, _ = rbp.build_probe_model(ckpt, seed=5)
        planes, states, rounds, m_eff, m_now, outcome, side_mix = _rows(net, n=64)
        rounds[:] = 5  # keine Blockzeile
        cache, keep = _cache(model, planes, states, rounds, m_eff, m_now, outcome, side_mix)
        opt = torch.optim.Adam(rbp.block_parameters(model), lr=1e-2)
        stats = rbp.train_blocks_epoch(model, opt, cache, torch.ones(0), 64, 32,
                                       torch.Generator().manual_seed(0), torch.device("cpu"), 0.2)
        self.assertEqual(stats["batches_without_block_rows"], 2)
        self.assertEqual(stats["steps"], 2)


class Readout(unittest.TestCase):
    def test_flat_columns_equal_full_flat_vector(self):
        ckpt, net = _base_ckpt()
        model, _ = rbp.build_probe_model(ckpt, seed=1)
        planes, states, rounds, *_ = _rows(net, n=50)
        with torch.no_grad():
            shared, heads = rbp.forward_features(model, planes, states)
            vp_full, veu_full = model.margin_round_values(heads["margin_round_logits"], states)
        pick = (rounds - 1).clamp(0, 3).view(-1, 1)
        vp, veu = rbp.block_values(model, shared, states[:, rbp.flat_columns(model.input_size)], rounds)
        self.assertTrue(torch.allclose(vp, vp_full.gather(1, pick).view(-1), atol=0, rtol=0))
        self.assertTrue(torch.allclose(veu, veu_full.gather(1, pick).view(-1), atol=1e-7))
        # und gleich der A1-Auslesung des Netzes selbst in R1-R4
        r14 = rounds <= 4
        self.assertTrue(torch.allclose(veu[r14], heads["value_eu"].view(-1)[r14], atol=1e-6))

    def test_flat_columns_layout(self):
        with self.subTest(case="flat_columns_include_booking_columns"):
            # Buchungs-Breite: die zwei Spalten ganz hinten gehoeren dazu (margin_now_from_flat liest sie)
            base = rbp.flat_columns(888)
            self.assertEqual(len(base), 3)
            self.assertEqual(rbp.flat_columns(890), base + [888, 889])
            self.assertEqual(rbp.flat_columns(920)[-2:], [918, 919])
        with self.subTest(case="flat_columns_solver_free_width"):
            # S4-Breiten (ohne 92 Loeser-Werte): Gegnerpunkte eine Stelle frueher, Buchung bleibt
            # (Befund g3-b14s1 A1 2026-12-15, Breite 798: ohne Buchungsspalten Abweichung 0,127)
            self.assertEqual(rbp.flat_columns(798), [0, 88, 139, 796, 797])
            self.assertEqual(rbp.flat_columns(796), [0, 88, 139])

    def test_flat_columns_reproduce_margin_now_for_every_width(self):
        # Gegenprobe gegen das Modell selbst: margin_now_from_flat auf dem vollen Vektor gleich
        # dem auf dem aus flat_columns rekonstruierten Vektor, Bestands- und S4-Breiten
        from types import SimpleNamespace
        from neural_net import MosaicEntityNet
        g = torch.Generator().manual_seed(7)
        for width in (888, 890, 920, 796, 798, 846):
            x = torch.round(torch.rand(16, width, generator=g) * 100) / 100
            fake = SimpleNamespace(input_size=width)
            full = MosaicEntityNet.margin_now_from_flat(fake, x)
            cols = x[:, rbp.flat_columns(width)]
            rebuilt = MosaicEntityNet.margin_now_from_flat(fake, rbp.flat_from_columns(cols, width))
            self.assertTrue(torch.equal(full, rebuilt), width)


class EarlyStop(unittest.TestCase):
    def test_best_state_per_block(self):
        heads = torch.nn.ModuleList([torch.nn.Linear(2, 2) for _ in range(4)])
        tr = rbp.BestBlockTracker()
        briers = {1: [0.30, 0.40, 0.50, 0.20], 2: [0.20, 0.45, 0.40, 0.25],
                  3: [0.25, 0.35, 0.45, 0.30]}
        for ep in (1, 2, 3):
            with torch.no_grad():
                for h in heads:
                    h.weight.fill_(float(ep))
            tr.update(ep, briers[ep], heads)
        self.assertEqual(tr.epoch, [2, 3, 2, 1])
        tr.load_into(heads)
        for h, ep in zip(heads, [2, 3, 2, 1]):
            self.assertTrue(torch.all(h.weight == float(ep)))


class Halves(unittest.TestCase):
    def test_disjoint_75_75_and_same_as_eu_offline_metric(self):
        names = sorted(f"selfplay_v35-b16-policy-s400-k12_{i:04d}.pkl" for i in range(150))
        fold = rbp.file_halves(names, 20261201)
        sel = {n for n, f in zip(names, fold) if f == rbp.SELECTION_FOLD}
        chk = {n for n, f in zip(names, fold) if f == rbp.CHECK_FOLD}
        self.assertEqual((len(sel), len(chk)), (75, 75))
        self.assertFalse(sel & chk)
        self.assertEqual(sel | chk, set(names))
        # Bauform tools/eu_offline_metric.py main(), Abschnitt 2 (fold_of_file)
        perm = np.random.default_rng(20261201).permutation(len(names))
        ref = np.zeros(len(names), dtype=np.int64)
        ref[perm[len(names) // 2:]] = 1
        self.assertTrue(np.array_equal(fold, ref))
        with self.assertRaises(ValueError):
            rbp.file_halves(list(reversed(names)))


class Report(unittest.TestCase):
    def _rows(self, n=4000, n_files=30, seed=0):
        rng = np.random.default_rng(seed)
        m_eff = rng.integers(-30, 31, n).astype(np.float64)
        m_eff[m_eff == 0] = 1
        outcome = (m_eff > 0).astype(np.float64)
        p_main = np.clip(outcome * 0.4 + 0.3 + rng.normal(0, 0.1, n), 0, 1)
        eu_main = 0.2 * (2 * outcome - 1) + rng.normal(0, 0.1, n)
        return {"round": rng.integers(1, 5, n), "outcome": outcome, "m_eff": m_eff,
                "file_pos": rng.integers(0, n_files, n), "p_main": p_main, "eu_main": eu_main}, n_files

    def test_half_metrics_report(self):
        with self.subTest(case="identical_block_gives_zero_diff"):
            rows, nf = self._rows()
            rows["p_block"], rows["eu_block"] = rows["p_main"].copy(), rows["eu_main"].copy()
            res = rbp.check_half_metrics(rows, nf, np.random.default_rng(1).integers(0, nf, (200, nf)))
            for r in ("R1", "R2", "R3", "R4"):
                for m in ("brier", "u_brier", "slope"):
                    self.assertEqual(res[r]["block_minus_main"][m]["diff"], 0.0)
        with self.subTest(case="better_block_is_significantly_better"):
            rows, nf = self._rows()
            rows["p_block"] = np.clip(rows["outcome"] * 0.8 + 0.1, 0, 1)
            rows["eu_block"] = rows["eu_main"].copy()
            res = rbp.check_half_metrics(rows, nf, np.random.default_rng(1).integers(0, nf, (200, nf)))
            for r in ("R1", "R2", "R3", "R4"):
                self.assertTrue(res[r]["block_minus_main"]["brier"]["sig_neg"], r)


if __name__ == "__main__":
    unittest.main()
