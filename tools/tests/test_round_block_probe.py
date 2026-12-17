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


    def test_flat_columns_include_booking_columns(self):
        # Buchungs-Breite: die zwei Spalten ganz hinten gehoeren dazu (margin_now_from_flat liest sie)
        base = rbp.flat_columns(888)
        self.assertEqual(len(base), 3)
        self.assertEqual(rbp.flat_columns(890), base + [888, 889])
        self.assertEqual(rbp.flat_columns(920)[-2:], [918, 919])

    def test_flat_columns_solver_free_width(self):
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

    def test_identical_block_gives_zero_diff(self):
        rows, nf = self._rows()
        rows["p_block"], rows["eu_block"] = rows["p_main"].copy(), rows["eu_main"].copy()
        res = rbp.check_half_metrics(rows, nf, np.random.default_rng(1).integers(0, nf, (200, nf)))
        for r in ("R1", "R2", "R3", "R4"):
            for m in ("brier", "u_brier", "slope"):
                self.assertEqual(res[r]["block_minus_main"][m]["diff"], 0.0)

    def test_better_block_is_significantly_better(self):
        rows, nf = self._rows()
        rows["p_block"] = np.clip(rows["outcome"] * 0.8 + 0.1, 0, 1)
        rows["eu_block"] = rows["eu_main"].copy()
        res = rbp.check_half_metrics(rows, nf, np.random.default_rng(1).integers(0, nf, (200, nf)))
        for r in ("R1", "R2", "R3", "R4"):
            self.assertTrue(res[r]["block_minus_main"]["brier"]["sig_neg"], r)



# ---------------------------------------------------------------------------
# g2-b10 (--retrain-main-head): Wert-Hauptkopf neu auf eingefrorenem Rumpf
# ---------------------------------------------------------------------------

def _cache_all_rounds(model, planes, states, rounds, m_eff, m_now, outcome, side_mix):
    """Cache wie `_cache`, aber R1-R5 (Bauform mit --retrain-main-head)."""
    with torch.no_grad():
        shared, _ = rbp.forward_features(model, planes, states)
    keep = torch.nonzero(rounds <= 5).view(-1)
    r2c = torch.full((rounds.numel(),), -1, dtype=torch.long)
    r2c[keep] = torch.arange(keep.numel())
    return {"feats": shared[keep].to(torch.float16), "row_to_cache": r2c, "m_eff": m_eff[keep],
            "m_now": m_now[keep], "outcome": outcome[keep], "rounds": rounds[keep],
            "side_mix": side_mix[keep]}, keep


def _is_trained(name):
    return name.startswith(rbp.BLOCK_PREFIX) or name.startswith(rbp.MAIN_HEAD_PREFIX)


class MainHeadBuild(unittest.TestCase):
    def test_main_head_parameters_are_value_head_only(self):
        ckpt, _ = _base_ckpt()
        model, _ = rbp.build_probe_model(ckpt, seed=3)
        n_t, n_f, names = rbp.enable_main_head_training(model)
        self.assertEqual(names, ["value_head.0.weight", "value_head.0.bias",
                                 "value_head.2.weight", "value_head.2.bias"])
        for n, p in model.named_parameters():
            self.assertEqual(p.requires_grad, _is_trained(n), n)
        n_exp = sum(p.numel() for n, p in model.named_parameters() if _is_trained(n))
        self.assertEqual(n_t, n_exp)
        self.assertEqual(n_t + n_f, sum(p.numel() for p in model.parameters()))

    def test_main_head_values_equal_network_main_output(self):
        ckpt, net = _base_ckpt()
        model, _ = rbp.build_probe_model(ckpt, seed=3)
        planes, states, *_ = _rows(net, n=40)
        with torch.no_grad():
            shared, heads = rbp.forward_features(model, planes, states)
        vp, veu = rbp.main_head_values(model, shared, states[:, rbp.flat_columns(model.input_size)])
        self.assertTrue(torch.allclose(vp, heads["value_p_main"].view(-1), atol=1e-7))
        self.assertTrue(torch.allclose(veu, heads["value_eu_main"].view(-1), atol=1e-7))

    def test_init_checkpoint_keeps_head_random_reinitialises(self):
        ckpt, _ = _base_ckpt()
        model, _ = rbp.build_probe_model(ckpt, seed=3)
        state = ckpt["model_state"]
        for k, v in model.value_head.state_dict().items():
            self.assertTrue(torch.equal(v, state["value_head." + k]), k)  # checkpoint = Kopf des Checkpoints
        torch.manual_seed(123)
        rng_before = torch.get_rng_state()
        rbp.reinit_main_head(model, seed=7)
        self.assertTrue(torch.equal(rng_before, torch.get_rng_state()))  # globaler RNG unberuehrt
        for k, v in model.value_head.state_dict().items():
            self.assertFalse(torch.equal(v, state["value_head." + k]), k)
        first = {k: v.clone() for k, v in model.value_head.state_dict().items()}
        model2, _ = rbp.build_probe_model(ckpt, seed=3)
        rbp.reinit_main_head(model2, seed=7)
        for k, v in model2.value_head.state_dict().items():
            self.assertTrue(torch.equal(v, first[k]), k)  # deterministisch je Seed
        # Bloecke und alles andere unberuehrt
        for (n, p), (_, p2) in zip(model.named_parameters(), model2.named_parameters()):
            if not n.startswith(rbp.MAIN_HEAD_PREFIX):
                self.assertTrue(torch.equal(p, p2), n)

    def test_recipe_problems(self):
        self.assertEqual(rbp.main_head_recipe_problems({}), [])
        self.assertEqual(rbp.main_head_recipe_problems({"loss_weighting": "fixed"}), [])
        self.assertEqual(len(rbp.main_head_recipe_problems({"loss_weighting": "uncertainty_heads"})), 1)
        self.assertEqual(len(rbp.main_head_recipe_problems({"exclude_round5": True})), 1)
        self.assertEqual(len(rbp.main_head_recipe_problems({"margin_round_blocks": "leaf"})), 1)


class MainHeadTraining(unittest.TestCase):
    def _epoch(self, with_main):
        ckpt, net = _base_ckpt()
        model, _ = rbp.build_probe_model(ckpt, seed=5)
        data = _rows(net)
        rounds = data[2]
        main_opt = None
        if with_main:
            rbp.enable_main_head_training(model)
            cache, keep = _cache_all_rounds(model, *data)
            main_opt = torch.optim.Adam(rbp.main_head_parameters(model), lr=1e-2)
        else:
            cache, keep = _cache(model, *data)
        before = {n: p.detach().clone() for n, p in model.named_parameters()}
        with torch.no_grad():
            _, h0 = rbp.forward_features(model, data[0], data[1])
        opt = torch.optim.Adam(rbp.block_parameters(model), lr=1e-2)
        rw_full = torch.ones(rounds.numel())
        rw_full[::3] = 0.0  # Gewicht je ZEILE, damit beide Cache-Formen dieselbe Stichprobe sehen
        rw = rw_full[keep]
        stats = rbp.train_blocks_epoch(model, opt, cache, rw, rounds.numel(), 64,
                                       torch.Generator().manual_seed(0), torch.device("cpu"), 0.2,
                                       main_optimizer=main_opt)
        with torch.no_grad():
            _, h1 = rbp.forward_features(model, data[0], data[1])
        return model, before, h0, h1, stats, data

    def test_only_value_head_and_blocks_change(self):
        model, before, h0, h1, stats, data = self._epoch(with_main=True)
        self.assertEqual(stats["steps"], data[2].numel() // 64)
        self.assertIn("mean_main_head_loss", stats)
        for n, p in model.named_parameters():
            if _is_trained(n):
                self.assertFalse(torch.equal(before[n], p.detach()), n)
            else:
                self.assertTrue(torch.equal(before[n], p.detach()), n)
        for k in ("policy", "points", "opp_points"):
            self.assertTrue(torch.equal(h0[k], h1[k]), k)
        self.assertFalse(torch.equal(h0["value_p_main"], h1["value_p_main"]))
        # A1-Auslesung in R5 = Hauptkopf: hat sich jetzt bewegt
        r5 = data[2] == 5
        self.assertFalse(torch.equal(h0["value_eu"][r5], h1["value_eu"][r5]))

    def test_blocks_identical_with_and_without_main_head(self):
        m_main, *_ = self._epoch(with_main=True)
        m_base, *_ = self._epoch(with_main=False)
        blocks_main = dict(m_main.margin_round_heads.named_parameters())
        for n, p in m_base.margin_round_heads.named_parameters():
            self.assertTrue(torch.equal(p, blocks_main[n]), n)

    def test_main_head_loss_matches_margin_dist_loss(self):
        # Verlustherkunft: ein Schritt mit Batch = alle Zeilen ist ein Gradientenschritt auf
        # value_weight * margin_dist_loss (train.py ohne loss_weighting). SGD statt Adam, damit
        # der Vergleich den Gradienten prueft (Adam normiert im ersten Schritt auf das Vorzeichen,
        # Summationsrauschen nahe 0 kippte dort einzelne Eintraege).
        from margin_dist import margin_dist_loss
        ckpt, net = _base_ckpt()
        model, _ = rbp.build_probe_model(ckpt, seed=5)
        rbp.enable_main_head_training(model)
        data = _rows(net, n=128)
        cache, keep = _cache_all_rounds(model, *data)
        rw = torch.rand(keep.numel(), generator=torch.Generator().manual_seed(4))
        ref = rbp.build_probe_model(ckpt, seed=5)[0]
        rbp.enable_main_head_training(ref)
        ref_params = [p for n, p in ref.named_parameters() if n.startswith(rbp.MAIN_HEAD_PREFIX)]
        ref_opt = torch.optim.SGD(ref_params, lr=1.0)
        logits = ref.value_head(cache["feats"].float())
        l, _ = margin_dist_loss(logits, cache["m_eff"], cache["m_now"], cache["outcome"], K_MIN, K_MAX,
                                True, rw=rw, side_mix=cache["side_mix"])
        (0.2 * l).backward()
        ref_opt.step()
        opt = torch.optim.Adam(rbp.block_parameters(model), lr=1e-2)
        main_opt = torch.optim.SGD(rbp.main_head_parameters(model), lr=1.0)
        rbp.train_blocks_epoch(model, opt, cache, rw, 128, 128, torch.Generator().manual_seed(0),
                               torch.device("cpu"), 0.2, main_optimizer=main_opt)
        for (n, p), q in zip([(n, p) for n, p in model.named_parameters()
                              if n.startswith(rbp.MAIN_HEAD_PREFIX)], ref_params):
            self.assertTrue(torch.allclose(p, q, atol=1e-6), n)

    def test_selection_briers_per_round(self):
        vp = np.array([0.9, 0.1, 0.5, 0.5, 0.8])
        y = np.array([1.0, 0.0, 1.0, 0.0, 0.0])
        rr = np.array([1, 2, 3, 5, 5])
        per, all_r = rbp.main_head_selection_briers(vp, y, rr)
        self.assertAlmostEqual(per[0], 0.01)
        self.assertIsNone(per[3])
        self.assertAlmostEqual(per[4], (0.25 + 0.64) / 2)
        self.assertAlmostEqual(all_r, float(np.mean((vp - y) ** 2)))


class MainHeadSave(unittest.TestCase):
    def test_saved_checkpoint_loads_strictly(self):
        import tempfile
        from types import SimpleNamespace
        from neural_net import build_model_from_checkpoint
        ckpt, net = _base_ckpt()
        model, _ = rbp.build_probe_model(ckpt, seed=5)
        rbp.enable_main_head_training(model)
        rbp.reinit_main_head(model, seed=5)
        tracker = rbp.BestBlockTracker()
        tracker.epoch = [1, 2, 1, 1]
        with tempfile.TemporaryDirectory() as td:
            path = Path(td) / "alphazero_test-b10.pth"
            args = SimpleNamespace(save_checkpoint=str(path), save_version="test-b10",
                                   checkpoint=str(Path(td) / "base.pth"), epochs=2,
                                   recipe="r.json", recipe_class="base")
            rbp.save_posttrained_checkpoint(ckpt, model, args, tracker, 5,
                                            main_head_meta={"retrain_main_head": True,
                                                            "main_head_init": "random",
                                                            "best_epoch_main_head": 2})
            saved = torch.load(path, map_location="cpu")
        self.assertEqual(saved["main_head_posttrain"]["main_head_init"], "random")
        self.assertEqual(saved["main_head_posttrain"]["best_epoch_main_head"], 2)
        self.assertIn("round_block_posttrain", saved)
        loaded, _ = build_model_from_checkpoint(saved)
        self.assertEqual(loaded.margin_round_blocks, "leaf")
        res = loaded.load_state_dict(saved["model_state"], strict=True)
        self.assertEqual((list(res.missing_keys), list(res.unexpected_keys)), ([], []))
        loaded.eval()
        planes, states, *_ = _rows(net, n=24)
        from neural_net import named_outputs
        with torch.no_grad():
            a = named_outputs(loaded, loaded(planes, states))
            b = named_outputs(model, model(planes, states))
        for k in ("value", "value_p_main", "margin_logits", "margin_round_logits", "policy"):
            self.assertTrue(torch.equal(a[k], b[k]), k)
        for k, v in model.value_head.state_dict().items():
            self.assertTrue(torch.equal(saved["model_state"]["value_head." + k], v), k)


class MainHeadReport(Report):
    def test_new_vs_old_over_five_rounds(self):
        rows, nf = self._rows()
        rows["round"] = np.random.default_rng(3).integers(1, 6, rows["outcome"].size)
        rows["p_old"], rows["eu_old"] = rows["p_main"], rows["eu_main"]
        rows["p_new"] = np.clip(rows["outcome"] * 0.8 + 0.1, 0, 1)
        rows["eu_new"] = rows["eu_main"].copy()
        res = rbp.check_half_metrics(rows, nf, np.random.default_rng(1).integers(0, nf, (200, nf)),
                                     rounds=range(1, 6), sides=("new", "old"), diff_key="new_minus_old")
        self.assertEqual(sorted(res), ["R1", "R2", "R3", "R4", "R5"])
        for r in res:
            self.assertTrue(res[r]["new_minus_old"]["brier"]["sig_neg"], r)
            self.assertEqual(res[r]["new_minus_old"]["u_brier"]["diff"], 0.0)
            self.assertNotIn("block_minus_main", res[r])


class TrainCacheFile(unittest.TestCase):
    """GAST g3-b29: --train-cache-file ersetzt den Cache nur bei Loeser-Ziel-Kopf-Rumpf und MOSAIC_NO_SOLVER_INPUTS 1."""

    HEAD = {"mosaic_env": {"MOSAIC_SOLVER_TARGET_HEAD": "1"}}

    def test_without_option_unchanged(self):
        st = {"cache_file": "a.h5"}
        rbp.apply_train_cache_file(None, {}, st, {})
        rbp.apply_train_cache_file("", self.HEAD, st, {})
        self.assertEqual(st, {"cache_file": "a.h5"})

    def test_replaces_cache(self):
        st = {"cache_file": "a.h5"}
        rbp.apply_train_cache_file("b.h5", self.HEAD, st, {"MOSAIC_NO_SOLVER_INPUTS": "1"})
        self.assertEqual(st, {"cache_file": "b.h5", "cache_file_recipe": "a.h5"})

    def test_needs_head_manifest(self):
        with self.assertRaises(SystemExit):
            rbp.apply_train_cache_file("b.h5", {"mosaic_env": {}}, {"cache_file": "a.h5"}, {"MOSAIC_NO_SOLVER_INPUTS": "1"})

    def test_needs_no_solver_inputs(self):
        with self.assertRaises(SystemExit):
            rbp.apply_train_cache_file("b.h5", self.HEAD, {"cache_file": "a.h5"}, {})


if __name__ == "__main__":
    unittest.main()
