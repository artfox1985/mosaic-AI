# -*- coding: utf-8 -*-
"""g2-b16 (Netz-Tiling S1): Werkzeug tools/probes/tiling_cell_rows_train.py, kleines synthetisches Modell.

Festgenagelt (keine Daten, kein GPU):
  1. Auffuellen 415 -> 451 (Nullzeilen, alte Zeilen gleich, Form), nur bei Breite 415.
  2. Modellbau in Breite 451 inklusive Rundenbloecke: Zustand des Modells == aufgefuellter Zustand,
     die ersten 415 Logits gleich dem 415er-Netz, die 36 neuen Null.
  3. Eingabe der letzten Policy-Schicht per Hook == `policy_head[:-1](shared)` des unveraenderten forward.
  4. Einfrieren: nach Optimierungsschritten haben sich nur die 36 Zeilen geaendert, das Modell nicht.
  5. Treffermetrik am Hand-Beispiel (Grundmenge, Boden, Standardfehler je Runde).
  6. Einfrier-Pruefung schlaegt bei manipuliertem Tensor und bei manipulierten Altzeilen an.
  7. Zell-Zeilen-Auswahl, Hold-out-Ziehung, Maskierung der Verlustfunktion.
"""
from __future__ import annotations

import sys
import unittest
from pathlib import Path
from types import SimpleNamespace

import numpy as np

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO / "tools"))
sys.path.insert(0, str(REPO / "tools" / "probes"))

import torch  # noqa: E402

import tiling_cell_rows_train as tcr  # noqa: E402

K_MIN, K_MAX = -5, 5


def _make_net(num_actions=415, seed=0, blocks=True):
    from config import INPUT_SIZE
    from neural_net import MosaicEntityNet
    torch.manual_seed(seed)
    kw = dict(margin_round_blocks="leaf") if blocks else {}
    net = MosaicEntityNet(input_size=INPUT_SIZE, num_actions=num_actions, d_model=16, entity_layers=1,
                          entity_heads=2, opp_points_head=True, value_head_variant="margin",
                          margin_k_min=K_MIN, margin_k_max=K_MAX, margin_target="rest",
                          margin_leaf_mode="p", **kw)
    with torch.no_grad():
        for m in net.modules():
            if isinstance(m, torch.nn.BatchNorm1d):
                m.running_mean.uniform_(-0.1, 0.1)
                m.running_var.uniform_(0.5, 1.5)
    net.eval()
    return net


def _ckpt(net):
    from config import HIDDEN_SIZE
    return {"model_state": {k: v.detach().clone() for k, v in net.state_dict().items()},
            "hidden_size": HIDDEN_SIZE, "version": "t-b87s1"}


def _inputs(net, n=12, seed=3):
    from config import INPUT_SIZE
    g = torch.Generator().manual_seed(seed)
    return (torch.rand(n, net.planes_channels, 6, 6, generator=g),
            torch.rand(n, INPUT_SIZE, generator=g) * 0.5)


class Widen(unittest.TestCase):
    def test_mirrors_and_layer_keys(self):
        with self.subTest(case="constants_mirror_runtime"):
            import config
            import neural_net
            self.assertEqual(tcr.CELL_BASE, neural_net.TILING_CELL_ACTION_ID_BASE)
            self.assertEqual(tcr.CELL_COUNT, neural_net.TILING_CELL_ACTION_COUNT)
            self.assertEqual(tcr.TARGET_WIDTH, config.NUM_ACTIONS)
        with self.subTest(case="last_layer_key_two_layer"):
            state = _ckpt(_make_net())["model_state"]
            self.assertEqual(tcr.last_policy_layer_keys(state), ("policy_head.2.weight", "policy_head.2.bias"))

    def test_widen(self):
        with self.subTest(case="widen_pads_zero_rows_and_keeps_old"):
            net = _make_net()
            state = _ckpt(net)["model_state"]
            new = tcr.widen_state(state)
            wk, bk = tcr.last_policy_layer_keys(state)
            self.assertEqual(tuple(new[wk].shape), (451, state[wk].shape[1]))
            self.assertEqual(tuple(new[bk].shape), (451,))
            self.assertTrue(torch.equal(new[wk][:415], state[wk]))
            self.assertTrue(torch.equal(new[bk][:415], state[bk]))
            self.assertEqual(float(new[wk][415:].abs().max()), 0.0)
            self.assertEqual(float(new[bk][415:].abs().max()), 0.0)
            for k in state:
                if k not in (wk, bk):
                    self.assertTrue(torch.equal(new[k], state[k]), k)
            # die Eingabe wurde nicht veraendert (Kopie)
            self.assertEqual(tuple(state[wk].shape)[0], 415)
        with self.subTest(case="widen_accepts_451_only_with_zero_cell_rows"):
            # g3-Netze: Breite 451 mit Null-Zellzeilen (Verbreiterung beim Warmstart) ist ein gueltiger Ausgangspunkt
            wide = _ckpt(_make_net(num_actions=451))["model_state"]
            wk, bk = tcr.last_policy_layer_keys(wide)
            wide[wk][415:] = 0.0
            wide[bk][415:] = 0.0
            new = tcr.widen_state(wide)
            for k in wide:
                self.assertTrue(torch.equal(new[k], wide[k]), k)
            self.assertIsNot(new[wk], wide[wk])
            # schon trainierte Zellzeilen (Gewicht oder Bias) sind es nicht
            for key in (wk, bk):
                bad = {k: v.clone() for k, v in wide.items()}
                bad[key][420] += 1e-3
                with self.assertRaises(ValueError):
                    tcr.widen_state(bad)
        with self.subTest(case="widen_rejects_other_widths"):
            other = _ckpt(_make_net(num_actions=420))["model_state"]
            with self.assertRaises(ValueError):
                tcr.widen_state(other)


class BuildModel(unittest.TestCase):
    def test_build_cell_model(self):
        with self.subTest(case="model_451_with_round_blocks_matches_state"):
            net = _make_net(blocks=True)
            ck = _ckpt(net)
            self.assertIn("margin_round_mode", ck["model_state"])
            model, widened, problems = tcr.build_cell_model(ck)
            self.assertEqual(problems, [])
            self.assertTrue(any(k.startswith("margin_round_heads.") for k in model.state_dict()))
            self.assertEqual(int(model.policy_head[-1].out_features), 451)
            self.assertFalse(any(p.requires_grad for p in model.parameters()))
            self.assertFalse(model.training)
            planes, states = _inputs(net)
            from neural_net import named_outputs
            with torch.no_grad():
                old = named_outputs(net, net(planes, states))
                new = named_outputs(model, model(planes, states))
            self.assertTrue(torch.equal(new["policy"][:, :415], old["policy"]))
            self.assertEqual(float(new["policy"][:, 415:].abs().max()), 0.0)
            # Rundenbloecke wirken: Blatt-Ausgang gleich
            self.assertTrue(torch.equal(new["margin_round_logits"], old["margin_round_logits"]))
        with self.subTest(case="missing_blocks_are_reported"):
            net = _make_net(blocks=True)
            ck = _ckpt(net)
            ck["model_state"] = {k: v for k, v in ck["model_state"].items()
                                 if not k.startswith("margin_round_heads.")}
            # ohne Blockgewichte (aber mit Marker) baut das Modell Zufallsbloecke: das muss auffallen
            _, _, problems = tcr.build_cell_model(ck)
            self.assertTrue(problems)


class Hook(unittest.TestCase):
    def test_policy_input_hook_equals_hidden_output(self):
        net = _make_net()
        planes, states = _inputs(net)
        hook = tcr.PolicyInputHook(net)
        try:
            with torch.no_grad():
                net(planes, states)
                grabbed = hook.value.clone()
                # Eingabe der letzten Schicht == Ausgang der davor liegenden Schichten
                expected_logits = net.policy_head[-1](grabbed)
                from neural_net import named_outputs
                logits = named_outputs(net, net(planes, states))["policy"]
        finally:
            hook.close()
        self.assertTrue(torch.equal(expected_logits, logits))

    def test_extract_cell_inputs_from_fake_dataset(self):
        net = _make_net(num_actions=451)
        planes, states = _inputs(net, n=10)
        n = 10
        policies = torch.zeros(n, 451)
        policies[torch.arange(n), 415 + torch.arange(n)] = 1.0
        masks = torch.zeros(n, 451, dtype=torch.uint8)
        masks[:, 415:] = 1
        ds = SimpleNamespace(bitpacked=False, policies=policies, masks=masks,
                             rounds=torch.arange(n).view(-1, 1) % 4 + 1, policy_weights=torch.ones(n),
                             get_batch=lambda idx: (planes[idx], states[idx]))
        rows = torch.tensor([1, 4, 7])
        out = tcr.extract_cell_inputs(net, ds, rows, torch.device("cpu"), 2, "t")
        self.assertEqual(tuple(out["feats"].shape), (3, net.policy_head[-1].in_features))
        self.assertTrue(torch.equal(out["target"].argmax(1), torch.tensor([1, 4, 7])))
        self.assertTrue(bool(out["mask"].all()))
        self.assertEqual(out["rounds"].tolist(), [2, 1, 4])
        with torch.no_grad():
            from neural_net import named_outputs
            logits = named_outputs(net, net(planes[rows], states[rows]))["policy"]
        self.assertTrue(torch.allclose(out["feats"] @ net.policy_head[-1].weight.t() + net.policy_head[-1].bias,
                                       logits, atol=1e-5))


class FreezeAndTrain(unittest.TestCase):
    def test_only_cell_rows_change_after_optimizer_steps(self):
        net = _make_net()
        model, widened, problems = tcr.build_cell_model(_ckpt(net))
        self.assertEqual(problems, [])
        before = {k: v.detach().clone() for k, v in model.state_dict().items()}
        hidden = int(model.policy_head[-1].in_features)
        g = torch.Generator().manual_seed(5)
        n = 64
        data = {"feats": torch.randn(n, hidden, generator=g),
                "mask": torch.rand(n, 36, generator=g) < 0.4,
                "weights": torch.ones(n)}
        data["mask"][:, 0] = True
        tgt = torch.zeros(n, 36)
        pick = torch.where(data["mask"], torch.rand(n, 36, generator=g), torch.full((n, 36), -1.0)).argmax(1)
        tgt[torch.arange(n), pick] = 1.0
        data["target"] = tgt
        wk, bk = tcr.last_policy_layer_keys(widened)
        weight = torch.nn.Parameter(widened[wk][415:].clone())
        bias = torch.nn.Parameter(widened[bk][415:].clone())
        opt = torch.optim.Adam([weight, bias], lr=1e-2)
        gen = torch.Generator().manual_seed(1)
        losses = [tcr.train_cell_epoch(weight, bias, opt, data, 16, gen) for _ in range(6)]
        self.assertLess(losses[-1], losses[0])
        after = model.state_dict()
        self.assertEqual(tcr.state_problems(after, before), [])
        self.assertGreater(float(weight.detach().abs().max()), 0.0)
        saved = tcr.assemble_state(_ckpt(net)["model_state"], widened, weight.detach(), bias.detach())
        fc = tcr.freeze_check(_ckpt(net)["model_state"], saved)
        self.assertTrue(fc["ok"], fc["problems"])
        self.assertTrue(torch.equal(saved[wk][415:], weight.detach()))
        self.assertTrue(torch.equal(saved[bk][415:], bias.detach()))

    def test_loss_masks_illegal_cells(self):
        feats = torch.zeros(1, 2)
        bias = torch.zeros(36)
        bias[5] = 50.0   # illegal, riesig
        mask = torch.zeros(1, 36, dtype=torch.bool)
        mask[0, 1] = mask[0, 2] = True
        target = torch.zeros(1, 36)
        target[0, 1] = 1.0
        masked = tcr.masked_logits(feats, torch.zeros(36, 2), bias, mask)
        loss = tcr.cell_loss(masked, target, torch.ones(1))
        self.assertAlmostEqual(float(loss), float(np.log(2.0)), places=5)


class FreezeCheck(unittest.TestCase):
    def _states(self):
        net = _make_net()
        src = _ckpt(net)["model_state"]
        widened = tcr.widen_state(src)
        wk, bk = tcr.last_policy_layer_keys(src)
        saved = tcr.assemble_state(src, widened, torch.ones(36, src[wk].shape[1]), torch.ones(36))
        return src, saved, wk, bk

    def test_freeze_check(self):
        with self.subTest(case="ok"):
            src, saved, _, _ = self._states()
            fc = tcr.freeze_check(src, saved)
            self.assertTrue(fc["ok"], fc["problems"])
            self.assertEqual(fc["n_tensors_checked"], len(src))
        with self.subTest(case="ok_from_451_source"):
            net = _make_net(num_actions=451)
            src = _ckpt(net)["model_state"]
            wk, bk = tcr.last_policy_layer_keys(src)
            src[wk][415:] = 0.0
            src[bk][415:] = 0.0
            widened = tcr.widen_state(src)
            saved = tcr.assemble_state(src, widened, torch.ones(36, src[wk].shape[1]), torch.ones(36))
            fc = tcr.freeze_check(src, saved)
            self.assertTrue(fc["ok"], fc["problems"])
            saved[wk] = saved[wk].clone()
            saved[wk][3, 0] += 1.0
            self.assertFalse(tcr.freeze_check(src, saved)["ok"])
        with self.subTest(case="manipulated_tensor_fails"):
            src, saved, wk, bk = self._states()
            other = next(k for k, v in saved.items() if k not in (wk, bk) and v.dtype.is_floating_point
                         and v.numel() > 0)
            saved[other] = saved[other].clone()
            saved[other].view(-1)[0] += 1.0
            fc = tcr.freeze_check(src, saved)
            self.assertFalse(fc["ok"])
            self.assertTrue(any(other in p for p in fc["problems"]))
        with self.subTest(case="manipulated_old_policy_rows_fail"):
            src, saved, wk, bk = self._states()
            saved[wk] = saved[wk].clone()
            saved[wk][3, 0] += 1.0
            self.assertFalse(tcr.freeze_check(src, saved)["ok"])
            src2, saved2, wk2, bk2 = self._states()
            saved2[bk2] = saved2[bk2].clone()
            saved2[bk2][0] += 1.0
            self.assertFalse(tcr.freeze_check(src2, saved2)["ok"])
        with self.subTest(case="missing_key_fails"):
            src, saved, wk, bk = self._states()
            k = next(k for k in saved if k not in (wk, bk))
            del saved[k]
            self.assertFalse(tcr.freeze_check(src, saved)["ok"])


class HitMetric(unittest.TestCase):
    def test_hit_metric(self):
        with self.subTest(case="hand_example"):
            n = 5
            logits = torch.zeros(n, 36)
            mask = torch.zeros(n, 36, dtype=torch.bool)
            target = torch.zeros(n, 36)
            # Zeile 0: legal {0,1,2}, Ziel 1, Netz waehlt 1 -> Treffer (Runde 1, Partie 0)
            mask[0, [0, 1, 2]] = True
            target[0, 1] = 1.0
            logits[0, :3] = torch.tensor([0.0, 5.0, 1.0])
            # Zeile 1: legal {0,1}, Ziel 0, Netz waehlt 1 -> kein Treffer (Runde 1, Partie 0)
            mask[1, [0, 1]] = True
            target[1, 0] = 1.0
            logits[1, :2] = torch.tensor([0.0, 1.0])
            # Zeile 2: legal {3,4}, Ziel 4, Netz waehlt 4 -> Treffer (Runde 2, Partie 1)
            mask[2, [3, 4]] = True
            target[2, 4] = 1.0
            logits[2, 3:5] = torch.tensor([0.0, 2.0])
            # Zeile 3: genau eine legale Zelle -> nicht entschieden
            mask[3, 5] = True
            target[3, 5] = 1.0
            # Zeile 4: weiches Ziel (S2) -> nicht im Treffer
            mask[4, [6, 7]] = True
            target[4, 6] = target[4, 7] = 0.5
            # eine illegale Zelle mit riesigem Logit darf nie gewinnen (Maskierung)
            logits[0, 30] = 100.0
            masked = logits + (mask.float() - 1.0) * 1e9
            rep = tcr.hit_report(masked, target, mask, torch.tensor([1, 1, 2, 2, 3]), np.array([0, 0, 1, 1, 2]))
            self.assertEqual(rep["decided_rows"], 3)
            self.assertEqual(rep["single_cell_rows"], 1)
            self.assertEqual(rep["soft_target_rows"], 1)
            t = rep["total"]
            self.assertEqual((t["n"], t["hits"], t["n_blocks"]), (3, 2, 2))
            self.assertAlmostEqual(t["rate"], 2 / 3)
            self.assertAlmostEqual(t["random_floor"], (1 / 3 + 1 / 2 + 1 / 2) / 3)
            # Block A: h=1, n=2; Block B: h=1, n=1; p=2/3 -> resid -1/3, 1/3; var = 2 * (2/9) / 9
            self.assertAlmostEqual(t["se"], 2 / 9, places=6)
            self.assertEqual((rep["per_round"]["R1"]["n"], rep["per_round"]["R1"]["hits"]), (2, 1))
            self.assertEqual((rep["per_round"]["R2"]["n"], rep["per_round"]["R2"]["hits"]), (1, 1))
            self.assertAlmostEqual(rep["per_round"]["R1"]["rate"], 0.5)
            self.assertEqual(rep["per_round"]["R3"]["n"], 0)
            self.assertIsNone(rep["per_round"]["R3"]["rate"])
            self.assertIsNone(rep["per_round"]["R1"]["se"] if rep["per_round"]["R1"]["n_blocks"] < 2 else None)
        with self.subTest(case="cluster_rate_edge_cases"):
            self.assertEqual(tcr.cluster_rate([], [])["rate"], None)
            r = tcr.cluster_rate([1, 0, 1], [7, 7, 7])
            self.assertEqual((r["n"], r["n_blocks"]), (3, 1))
            self.assertIsNone(r["se"])


class Selection(unittest.TestCase):
    def test_select_cell_rows(self):
        with self.subTest(case="select_cell_rows"):
            n = 6
            masks = torch.zeros(n, 451, dtype=torch.uint8)
            masks[0, 3] = 1                      # Drafting
            masks[1, 420] = masks[1, 421] = 1    # Zellen
            masks[2, 420] = 1
            masks[2, 100] = 1                    # Mischung: nicht Zell-Zeile
            masks[3, 450] = 1                    # Zelle, aber Gewicht 0
            masks[4, 415] = masks[4, 416] = 1    # Zellen
            w = torch.tensor([1.0, 1.0, 1.0, 0.0, 1.0, 1.0])
            ds = SimpleNamespace(bitpacked=False, masks=masks, policy_weights=w)
            rows = tcr.select_cell_rows(ds, chunk=4)
            self.assertEqual(rows.tolist(), [1, 4])
        with self.subTest(case="select_cell_rows_bitpacked"):
            import numpy as _np
            n = 4
            raw = _np.zeros((n, 451), dtype=_np.uint8)
            raw[1, 430] = 1
            raw[2, 2] = 1
            packed = torch.from_numpy(_np.packbits(raw, axis=-1))
            ds = SimpleNamespace(bitpacked=True, masks=packed, policy_weights=torch.ones(n))
            self.assertEqual(tcr.select_cell_rows(ds).tolist(), [1])

    def test_holdout_blocks_and_manifest_version(self):
        with self.subTest(case="holdout_is_deterministic_sorted_and_bounded"):
            names = [f"f{i:03d}.pkl" for i in range(40)]
            a = tcr.holdout_file_positions(names, 0.1)
            b = tcr.holdout_file_positions(names, 0.1)
            self.assertEqual(a.tolist(), b.tolist())
            self.assertEqual(len(a), 4)
            self.assertEqual(a.tolist(), sorted(a.tolist()))
            self.assertEqual(len(tcr.holdout_file_positions(names[:3], 0.01)), 1)
            self.assertEqual(len(tcr.holdout_file_positions(names[:3], 0.99)), 2)
            with self.assertRaises(ValueError):
                tcr.holdout_file_positions(list(reversed(names)), 0.1)
        with self.subTest(case="file_blocks"):
            self.assertEqual(tcr.file_blocks([0, 10, 25], [0, 9, 10, 24, 25, 40]).tolist(), [0, 0, 1, 1, 2, 2])
        with self.subTest(case="base_manifest_version"):
            ck = {"round_block_posttrain": {"base_checkpoint": "models/alphazero_g2-b25s1_p_ep2.pth"}}
            self.assertEqual(tcr.base_manifest_version(ck), "g2-b25s1_p")
            self.assertIsNone(tcr.base_manifest_version({}))


class BuildCacheSwitch(unittest.TestCase):
    def test_ensure_monolith(self):
        with self.subTest(case="existing_cache_is_left_alone"):
            import tempfile
            with tempfile.TemporaryDirectory() as d:
                f = Path(d) / "c.h5"
                f.write_bytes(b"x")
                calls = []
                info = tcr.ensure_monolith(f, True, lambda: calls.append(1) or ["a"], runner=lambda c: 0)
                self.assertEqual(info, {"built": False, "seconds": None, "command": None})
                self.assertEqual(calls, [])
        with self.subTest(case="missing_without_switch_aborts"):
            import tempfile
            with tempfile.TemporaryDirectory() as d:
                with self.assertRaises(SystemExit):
                    tcr.ensure_monolith(Path(d) / "c.h5", False, lambda: ["a"], runner=lambda c: 0)
        with self.subTest(case="missing_with_switch_runs_builder"):
            import tempfile
            with tempfile.TemporaryDirectory() as d:
                f = Path(d) / "c.h5"
                seen = []

                def runner(cmd):
                    seen.append(cmd)
                    f.write_bytes(b"x")
                    return 0
                info = tcr.ensure_monolith(f, True, lambda: ["p", "-X", "utf8", "-u", "tool.py", "--x"], runner=runner)
                self.assertTrue(info["built"])
                self.assertEqual(info["command"], ["tool.py", "--x"])
                self.assertEqual(len(seen), 1)
        with self.subTest(case="builder_failure_or_missing_output_aborts"):
            import tempfile
            with tempfile.TemporaryDirectory() as d:
                with self.assertRaises(SystemExit):
                    tcr.ensure_monolith(Path(d) / "c.h5", True, lambda: ["a", "b", "c", "d", "e"], runner=lambda c: 1)
                with self.assertRaises(SystemExit):
                    tcr.ensure_monolith(Path(d) / "c.h5", True, lambda: ["a", "b", "c", "d", "e"], runner=lambda c: 0)

    def test_command_uses_existing_incremental_tool(self):
        cmd = tcr.build_monolith_command("data", "l.txt", "default", "data/.cache_k.h5", workers=3)
        self.assertTrue(cmd[4].replace("\\", "/").endswith("tools/build_cache_incremental.py"))
        self.assertTrue(Path(cmd[4]).exists())
        for flag, val in (("--file-list", "l.txt"), ("--merge-out", "data/.cache_k.h5"),
                          ("--encoder", "2d"), ("--workers", "3")):
            self.assertEqual(cmd[cmd.index(flag) + 1], val)


if __name__ == "__main__":
    unittest.main()
