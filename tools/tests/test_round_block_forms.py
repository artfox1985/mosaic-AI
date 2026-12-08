# -*- coding: utf-8 -*-
"""Form der A1-Rundenbloecke (evaluations/PREREG_entity_shared_base_towers.md par.9/par.10;
tools/round_block_forms.py, tools/probes/round_block_probe.py --block-head / --block-target,
tools/export_towers_onnx.py). Mini-Netze, CPU, synthetische Zeilen, keine Daten.

Festgenagelt wird:
  1. Default = Bestand: `build_probe_model` ohne/mit block_head="free" bitgleich, globaler RNG
     danach gleich; Epoche ohne Schluessel "block_form_sigma" = Bestandsaufruf des Verlusts.
  2. Parametrische Bloecke: Formen (P Parameter, K Logits, [B, 4, K] im Netz), Start wie der
     Hauptkopf von g2-b51, Umbau ohne Zugriff auf den globalen RNG, nur Blockparameter lernen.
  3. Weiches Ziel: Breite je Zeile aus ihrer Runde, Ziel summiert zu 1 und hat die Breite der
     Runde, der Sondenverlust ist `margin_round_block_loss(form_sigma=...)`, anders als hart.
  4. Speichern/Laden: Form im state_dict, Laden ohne Flag, Export-Bau und ONNX-Rundlauf mit
     Kennung `mosaic.round_block_param` (onnxruntime-Paritaet, wenn installiert).

Aufruf: python -X utf8 tools/tests/test_round_block_forms.py
"""
from __future__ import annotations

import math
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO / "tools"))
sys.path.insert(0, str(REPO / "tools" / "probes"))
sys.path.append(str(REPO / "tools" / "tests"))

import torch  # noqa: E402

import round_block_forms as rbf  # noqa: E402
import round_block_probe as rbp  # noqa: E402
import test_round_block_probe as trp  # noqa: E402
from entity_towers_net import (PARAM_SCALE_MIN, PARAM_START_SD, VALUE_HEAD_PARAM_MODES,  # noqa: E402
                               MosaicEntityTowersNet, ParametricMarginLogits)
from margin_dist import margin_round_block_loss, margin_side_positive, soft_form_target  # noqa: E402
from neural_net import named_outputs  # noqa: E402

K_MIN, K_MAX = trp.K_MIN, trp.K_MAX
K = K_MAX - K_MIN + 1
SIGMAS = [5.10, 4.91, 4.51, 3.73]   # R1-R4 aus models/entity_g2_b52.recipe.json, Klasse phase2_b52


def _states_equal(a, b):
    return list(a) == list(b) and all(torch.equal(a[k], b[k]) for k in a)


def _epoch(model, data, cache_extra=None, lr=1e-2, optimizer="adam"):
    cache, keep = trp._cache(model, *data)
    if cache_extra:
        cache.update(cache_extra(cache))
    params = rbp.block_parameters(model)
    opt = (torch.optim.Adam(params, lr=lr) if optimizer == "adam" else torch.optim.SGD(params, lr=lr))
    rw = torch.ones(keep.numel())
    rw[::3] = 0.0
    n = data[2].numel()
    stats = rbp.train_blocks_epoch(model, opt, cache, rw, n, n if optimizer == "sgd" else 64,
                                   torch.Generator().manual_seed(0), torch.device("cpu"), 0.2)
    return cache, rw, stats


class Constants(unittest.TestCase):
    def test_head_choices_match_value_head_modes(self):
        self.assertEqual(rbf.BLOCK_HEAD_CHOICES, ("free",) + tuple(VALUE_HEAD_PARAM_MODES))

    def test_probe_module_import_does_not_import_neural_net_first(self):
        # round_block_forms selbst importiert auf Modulebene nichts aus engine/py.
        src = (REPO / "tools" / "round_block_forms.py").read_text(encoding="utf-8")
        top = [ln for ln in src.splitlines() if ln.startswith(("import ", "from "))]
        self.assertTrue(all(ln.split()[1] in ("__future__", "math", "sys", "pathlib") for ln in top), top)


class DefaultIsExisting(unittest.TestCase):
    def test_default_build_bit_identical_and_rng_untouched(self):
        ckpt, _ = trp._base_ckpt()
        a, _ = rbp.build_probe_model(ckpt, seed=3)
        rng_a = torch.get_rng_state()
        b, _ = rbp.build_probe_model(ckpt, seed=3, block_head="free")
        rng_b = torch.get_rng_state()
        self.assertTrue(_states_equal(a.state_dict(), b.state_dict()))
        self.assertTrue(torch.equal(rng_a, rng_b))
        self.assertIsNone(getattr(a, "round_block_param", None))

    def test_default_epoch_is_existing_loss_call(self):
        # Ein SGD-Schritt ueber alle Zeilen = Gradient von value_weight * sum_b L_b des
        # Bestandsaufrufs (ohne form_sigma). Toleranz statt Bitgleichheit: die Sonde summiert in
        # permutierter Zeilenreihenfolge (`randperm`), die Referenz in Cache-Reihenfolge.
        ckpt, net = trp._base_ckpt()
        data = trp._rows(net, n=128)
        model, _ = rbp.build_probe_model(ckpt, seed=5)
        ref, _ = rbp.build_probe_model(ckpt, seed=5)
        cache, rw, _ = _epoch(model, data, lr=1.0, optimizer="sgd")
        opt = torch.optim.SGD(rbp.block_parameters(ref), lr=1.0)
        rl = rbp.round_logits_of(ref, cache["feats"].float())
        l_r, _ = margin_round_block_loss(rl, cache["m_eff"], cache["m_now"], cache["outcome"], K_MIN,
                                         K_MAX, True, cache["rounds"], rw=rw, side_mix=cache["side_mix"])
        (0.2 * l_r.sum()).backward()
        opt.step()
        for (n, p), q in zip(model.margin_round_heads.named_parameters(),
                             ref.margin_round_heads.parameters()):
            self.assertTrue(torch.allclose(p, q, atol=1e-6), n)

    def test_default_block_form_record(self):
        rec = rbp.block_form_record()
        self.assertEqual((rec["block_head"], rec["block_target"], rec["block_form_sigma_by_round"]),
                         ("free", "hard", None))


class ParametricBlocks(unittest.TestCase):
    def test_shapes_and_start(self):
        ckpt, net = trp._base_ckpt()
        planes, states, *_ = trp._rows(net, n=7)
        for mode, p in (("logistic", 2), ("logistic2", 3)):
            model, _ = rbp.build_probe_model(ckpt, seed=3, block_head=mode)
            self.assertEqual(model.round_block_param, mode)
            for blk in model.margin_round_heads:
                self.assertEqual(blk[2].out_features, p)
                self.assertIsInstance(blk[3], ParametricMarginLogits)
                self.assertEqual(blk[3].mode, mode)
            with torch.no_grad():
                shared, heads = rbp.forward_features(model, planes, states)
                rl = rbp.round_logits_of(model, shared)
            self.assertEqual(tuple(heads["margin_round_logits"].shape), (7, 4, K))
            self.assertTrue(torch.equal(rl, heads["margin_round_logits"]))
            # Logits sind log-Massen: Summe der Massen 1.
            self.assertTrue(torch.allclose(rl.exp().sum(-1), torch.ones(7, 4), atol=1e-5))
            # Start wie beim Hauptkopf: mu 0, s = PARAM_START_SD * sqrt(3)/pi, fuer jede Eingabe.
            s0 = PARAM_START_SD * math.sqrt(3.0) / math.pi
            start = torch.tensor([[0.0] + [math.log(math.expm1(s0 - PARAM_SCALE_MIN))] * (p - 1)])
            want = ParametricMarginLogits(K_MIN, K_MAX, mode)(start)
            self.assertTrue(torch.allclose(rl, want.view(1, 1, K).expand(7, 4, K), atol=1e-5), mode)

    def test_reshape_keeps_first_layer_and_global_rng(self):
        ckpt, _ = trp._base_ckpt()
        free, _ = rbp.build_probe_model(ckpt, seed=3)
        torch.manual_seed(99)
        before = torch.get_rng_state()
        rbf.make_round_blocks_parametric(free, "logistic2")
        self.assertTrue(torch.equal(before, torch.get_rng_state()))
        ref, _ = rbp.build_probe_model(ckpt, seed=3)
        for blk, rblk in zip(free.margin_round_heads, ref.margin_round_heads):
            self.assertTrue(torch.equal(blk[0].weight, rblk[0].weight))
            self.assertTrue(torch.equal(blk[0].bias, rblk[0].bias))

    def test_only_block_parameters_change_and_main_unchanged(self):
        ckpt, net = trp._base_ckpt()
        data = trp._rows(net)
        for mode in VALUE_HEAD_PARAM_MODES:
            model, rep = rbp.build_probe_model(ckpt, seed=5, block_head=mode)
            n_block = sum(p.numel() for n, p in model.named_parameters() if n.startswith(rbp.BLOCK_PREFIX))
            self.assertEqual(rep["params_trainable"], n_block)
            before = {n: p.detach().clone() for n, p in model.named_parameters()}
            with torch.no_grad():
                _, h0 = rbp.forward_features(model, data[0], data[1])
            _epoch(model, data)
            for n, p in model.named_parameters():
                changed = not torch.equal(before[n], p.detach())
                self.assertEqual(changed, n.startswith(rbp.BLOCK_PREFIX), f"{mode}/{n}")
            with torch.no_grad():
                _, h1 = rbp.forward_features(model, data[0], data[1])
            for k in ("margin_logits", "value_p_main", "policy"):
                self.assertTrue(torch.equal(h0[k], h1[k]), k)
            for blk in model.margin_round_heads:
                self.assertEqual(int(blk[3].param_mode), VALUE_HEAD_PARAM_MODES.index(mode) + 1)

    def test_rejects_unknown_and_double_reshape(self):
        ckpt, _ = trp._base_ckpt()
        model, _ = rbp.build_probe_model(ckpt, seed=3)
        with self.assertRaises(ValueError):
            rbf.make_round_blocks_parametric(model, "gauss")
        rbf.make_round_blocks_parametric(model, "logistic")
        with self.assertRaises(ValueError):
            rbf.make_round_blocks_parametric(model, "logistic")


class SoftTarget(unittest.TestCase):
    def test_sigma_parsing_and_rows(self):
        self.assertEqual(rbf.parse_block_sigmas("5.10,4.91,4.51,3.73"), SIGMAS)
        self.assertEqual(rbf.block_sigmas_from_recipe_value("5.10,4.91,4.51,3.73,2.35"), SIGMAS)
        for bad in ("1,2,3", "1,2,3,0", "1,2,3,nan", "1,2,3,4,5"):
            with self.assertRaises(ValueError):
                rbf.parse_block_sigmas(bad)
        with self.assertRaises(ValueError):
            rbf.block_sigmas_from_recipe_value("1,2,3,4")
        rows = rbf.block_form_sigma_rows(torch.tensor([1, 2, 3, 4, 5, 2]), SIGMAS)
        self.assertEqual(rows.tolist(), torch.tensor(SIGMAS + [SIGMAS[3], SIGMAS[1]]).tolist())

    def test_sigmas_from_b52_recipe(self):
        got = rbf.block_sigmas_from_recipe(REPO / "models" / "entity_g2_b52.recipe.json", "phase2_b52")
        self.assertEqual(got, SIGMAS)

    def test_target_sums_to_one_with_width_of_round(self):
        # Ganzes Raster auf einer Seite (m_now gross), Zielbereich in der Mitte: die Glocke ist
        # eine diskretisierte Normalverteilung, Streuung sqrt(sigma^2 + 1/12) (Bereichsbreite 1),
        # nicht beschnitten bei K = 111.
        k_min, k_max = -55, 55
        rounds = torch.tensor([1, 2, 3, 4])
        sig = rbf.block_form_sigma_rows(rounds, SIGMAS)
        idx = torch.full((4,), 55, dtype=torch.long)
        side = margin_side_positive(torch.full((4,), 200.0), k_min, k_max, True, 4, "cpu")
        q = soft_form_target(idx, side, sig)
        self.assertTrue(torch.allclose(q.sum(1), torch.ones(4, dtype=q.dtype), atol=1e-12))
        j = torch.arange(k_max - k_min + 1, dtype=q.dtype)
        mean = (q * j).sum(1)
        sd = ((q * (j - mean.view(-1, 1)) ** 2).sum(1)).sqrt()
        for r in range(4):
            self.assertAlmostEqual(float(mean[r]), 55.0, places=6)
            self.assertAlmostEqual(float(sd[r]), math.sqrt(SIGMAS[r] ** 2 + 1.0 / 12.0), places=3)
        # mit Seitenschnitt (m_now 0): Masse nur auf der Seite des Ziels, Summe 1
        side0 = margin_side_positive(torch.zeros(4), k_min, k_max, True, 4, "cpu")
        q0 = soft_form_target(torch.full((4,), 58, dtype=torch.long), side0, sig)
        self.assertTrue(torch.allclose(q0.sum(1), torch.ones(4, dtype=q0.dtype), atol=1e-12))
        self.assertEqual(float(q0[:, :56].sum()), 0.0)

    def test_soft_epoch_is_form_sigma_loss_and_differs_from_hard(self):
        ckpt, net = trp._base_ckpt()
        data = trp._rows(net, n=128)
        extra = (lambda c: {"block_form_sigma": rbf.block_form_sigma_rows(c["rounds"], SIGMAS)})
        soft, _ = rbp.build_probe_model(ckpt, seed=5)
        hard, _ = rbp.build_probe_model(ckpt, seed=5)
        ref, _ = rbp.build_probe_model(ckpt, seed=5)
        cache, rw, _ = _epoch(soft, data, cache_extra=extra, lr=1.0, optimizer="sgd")
        _epoch(hard, data, lr=1.0, optimizer="sgd")
        opt = torch.optim.SGD(rbp.block_parameters(ref), lr=1.0)
        rl = rbp.round_logits_of(ref, cache["feats"].float())
        fs = torch.tensor(SIGMAS)[(cache["rounds"] - 1).clamp(0, 3)]
        l_r, _ = margin_round_block_loss(rl, cache["m_eff"], cache["m_now"], cache["outcome"], K_MIN,
                                         K_MAX, True, cache["rounds"], rw=rw, side_mix=cache["side_mix"],
                                         form_sigma=fs)
        (0.2 * l_r.sum()).backward()
        opt.step()
        any_diff = False
        for (n, p), q, h in zip(soft.margin_round_heads.named_parameters(),
                                ref.margin_round_heads.parameters(), hard.margin_round_heads.parameters()):
            self.assertTrue(torch.allclose(p, q, atol=1e-6), n)
            any_diff |= not torch.allclose(p, h, atol=1e-6)
        self.assertTrue(any_diff, "weiches Ziel aendert nichts gegen hart")

    def test_parametric_and_soft_combine(self):
        ckpt, net = trp._base_ckpt()
        data = trp._rows(net, n=128)
        model, _ = rbp.build_probe_model(ckpt, seed=5, block_head="logistic")
        before = {n: p.detach().clone() for n, p in model.margin_round_heads.named_parameters()}
        _epoch(model, data, cache_extra=lambda c: {
            "block_form_sigma": rbf.block_form_sigma_rows(c["rounds"], SIGMAS)})
        self.assertTrue(any(not torch.equal(before[n], p) for n, p in
                            model.margin_round_heads.named_parameters()))


def _teacher_extra(mu, seed=31):
    """Sonden-Cache-Eintrag "block_form_teacher" mit zufaelliger Lehrer-Tabelle und Verweisen
    (Zeilen mit und ohne Quelle, Verschiebungen, beide Vorzeichen)."""
    def extra(c):
        g = torch.Generator().manual_seed(seed)
        n = c["rounds"].numel()
        m = 9
        table = torch.softmax(torch.randn(m, K, generator=g), dim=-1).half()
        pos = torch.randint(-1, m, (n,), generator=g)
        shift = torch.randint(-3, 4, (n,), generator=g)
        sign = torch.where(torch.rand(n, generator=g) < 0.5, -1, 1).long()
        ref = torch.stack([pos, shift, sign], dim=1)
        return {"block_form_teacher": rbf.block_teacher_cache_entry(table, ref, mu, K_MIN)}
    return extra


class TeacherNextRound(unittest.TestCase):
    """g2-b62 (PREREG_entity_round_result_heads.md par.3): Lehrer am Start der Folgerunde."""

    def test_choices_and_record(self):
        self.assertIn("teacher_next_round", rbf.BLOCK_TARGET_CHOICES)
        self.assertEqual(rbf.BLOCK_TARGET_CHOICES[:2], ("hard", "soft_form"))
        rec = rbp.block_form_record()
        self.assertNotIn("block_form_teacher", rec)
        t = {"checkpoint": "models/x.pth", "sha256": "0" * 64, "mu": 0.5, "source": "next_round"}
        rec_t = rbp.block_form_record("free", "teacher_next_round", teacher=t)
        self.assertEqual(rec_t["block_form_teacher"], t)
        self.assertEqual(rec_t["block_target"], "teacher_next_round")

    def test_mu_check(self):
        self.assertEqual(rbf.check_block_teacher_mu(0.5), 0.5)
        self.assertEqual(rbf.check_block_teacher_mu(1), 1.0)
        for bad in (-0.1, 1.1, True, "0.5", None):
            with self.assertRaises(ValueError):
                rbf.check_block_teacher_mu(bad)
        with self.assertRaises(ValueError):
            rbf.block_teacher_cache_entry(torch.zeros(1, K), torch.zeros(3, 2, dtype=torch.long), 0.5, K_MIN)

    def test_mu_one_equals_hard_and_mu_zero_differs(self):
        ckpt, net = trp._base_ckpt()
        data = trp._rows(net, n=128)
        t1, _ = rbp.build_probe_model(ckpt, seed=5)
        t0, _ = rbp.build_probe_model(ckpt, seed=5)
        hard, _ = rbp.build_probe_model(ckpt, seed=5)
        _epoch(t1, data, cache_extra=_teacher_extra(1.0), lr=1.0, optimizer="sgd")
        _epoch(t0, data, cache_extra=_teacher_extra(0.0), lr=1.0, optimizer="sgd")
        _epoch(hard, data, lr=1.0, optimizer="sgd")
        any_diff = False
        for (n, p1), p0, h in zip(t1.margin_round_heads.named_parameters(),
                                  t0.margin_round_heads.parameters(), hard.margin_round_heads.parameters()):
            self.assertTrue(torch.allclose(p1, h, atol=1e-6), n)
            any_diff |= not torch.allclose(p0, h, atol=1e-6)
        self.assertTrue(any_diff, "Lehrer-Ziel mit mu 0 aendert nichts gegen hart")

    def test_epoch_is_form_teacher_loss(self):
        ckpt, net = trp._base_ckpt()
        data = trp._rows(net, n=128)
        model, _ = rbp.build_probe_model(ckpt, seed=5)
        ref, _ = rbp.build_probe_model(ckpt, seed=5)
        cache, rw, _ = _epoch(model, data, cache_extra=_teacher_extra(0.3), lr=1.0, optimizer="sgd")
        opt = torch.optim.SGD(rbp.block_parameters(ref), lr=1.0)
        rl = rbp.round_logits_of(ref, cache["feats"].float())
        e = cache["block_form_teacher"]
        from margin_form_teacher import form_teacher_for_batch
        ft = form_teacher_for_batch(e["table"], e["ref"], 0.3, "cpu", k_min=K_MIN)
        l_r, _ = margin_round_block_loss(rl, cache["m_eff"], cache["m_now"], cache["outcome"], K_MIN,
                                         K_MAX, True, cache["rounds"], rw=rw, side_mix=cache["side_mix"],
                                         form_teacher=ft)
        (0.2 * l_r.sum()).backward()
        opt.step()
        for (n, p), q in zip(model.margin_round_heads.named_parameters(), ref.margin_round_heads.parameters()):
            self.assertTrue(torch.allclose(p, q, atol=1e-6), n)

    def test_teacher_and_sigma_exclusive(self):
        ckpt, net = trp._base_ckpt()
        data = trp._rows(net, n=64)
        model, _ = rbp.build_probe_model(ckpt, seed=5)

        def both(c):
            out = _teacher_extra(0.5)(c)
            out["block_form_sigma"] = rbf.block_form_sigma_rows(c["rounds"], SIGMAS)
            return out
        with self.assertRaises(ValueError):
            _epoch(model, data, cache_extra=both)


def _towers_ckpt(value_head_param=None, block_head="free", seed=7):
    """Tuerme-Mini-Netz mit A1-Bloecken (Bauform der Sonde), BatchNorm-Statistik nicht trivial."""
    torch.manual_seed(seed)
    net = MosaicEntityTowersNet(input_size=trp_input_size(), hidden_size=16, d_model=8,
                                entity_layers=1, entity_heads=2, value_head_variant="margin",
                                margin_k_min=K_MIN, margin_k_max=K_MAX, margin_target="rest",
                                margin_leaf_mode="p", margin_round_blocks="leaf",
                                value_head_param=value_head_param)
    if block_head != "free":
        rbf.make_round_blocks_parametric(net, block_head)
    g = torch.Generator().manual_seed(17)
    with torch.no_grad():
        for m in net.modules():
            if isinstance(m, torch.nn.BatchNorm1d):
                m.running_mean.copy_(torch.randn(m.running_mean.shape, generator=g) * 0.3)
                m.running_var.copy_(torch.rand(m.running_var.shape, generator=g) + 0.5)
        # Blockparameter weg vom Start, damit die Bloecke je Zeile verschieden rechnen
        for p in net.margin_round_heads.parameters():
            p.add_(torch.randn(p.shape, generator=g) * 0.3)
    net.eval()
    ckpt = {"model_state": {k: v.detach().clone() for k, v in net.state_dict().items()},
            "hidden_size": 16, "entity_architecture": "towers", "towers_value_width": 16}
    return ckpt, net


def trp_input_size():
    from config import INPUT_SIZE
    return INPUT_SIZE


def _towers_inputs(net, b=8):
    from config import FLAT_ROUND_INDEX, FLAT_ROUND_SCALE
    g = torch.Generator().manual_seed(23)
    planes = torch.rand(b, net.planes_channels, 6, 6, generator=g)
    flat = torch.rand(b, net.input_size, generator=g) * 0.5
    flat[:, FLAT_ROUND_INDEX] = torch.tensor([(i % 5) + 1 for i in range(b)], dtype=torch.float32) / FLAT_ROUND_SCALE
    return planes, flat


class SaveLoadExport(unittest.TestCase):
    def test_saved_probe_checkpoint_carries_form(self):
        from neural_net import build_model_from_checkpoint
        ckpt, net = trp._base_ckpt()
        for mode in VALUE_HEAD_PARAM_MODES:
            model, _ = rbp.build_probe_model(ckpt, seed=5, block_head=mode)
            tracker = rbp.BestBlockTracker()
            tracker.epoch = [1, 1, 2, 1]
            form = rbp.block_form_record(mode, "soft_form", SIGMAS, "test")
            with tempfile.TemporaryDirectory() as td:
                path = Path(td) / "alphazero_test-a1p.pth"
                args = SimpleNamespace(save_checkpoint=str(path), save_version="test-a1p",
                                       checkpoint=str(Path(td) / "base.pth"), epochs=1,
                                       recipe="r.json", recipe_class="c")
                rbp.save_posttrained_checkpoint(ckpt, model, args, tracker, 5, block_form=form)
                saved = torch.load(path, map_location="cpu")
            self.assertEqual(saved["round_block_posttrain"]["block_form"]["block_head"], mode)
            self.assertEqual(saved["round_block_posttrain"]["block_form"]["block_form_sigma_by_round"], SIGMAS)
            self.assertEqual(rbf.round_block_param_from_state(saved["model_state"]), mode)
            # Bestandslader scheitert LAUT (Formabweichung), der Lader mit Blockform nicht
            with self.assertRaises(RuntimeError):
                build_model_from_checkpoint(saved)
            loaded, _ = rbf.build_model_from_checkpoint_with_round_blocks(saved)
            res = loaded.load_state_dict(saved["model_state"], strict=True)
            self.assertEqual((list(res.missing_keys), list(res.unexpected_keys)), ([], []))
            loaded.eval()
            planes, states, *_ = trp._rows(net, n=24)
            with torch.no_grad():
                a = named_outputs(loaded, loaded(planes, states))
                b = named_outputs(model, model(planes, states))
            for k in ("value", "margin_round_logits", "margin_logits", "policy"):
                self.assertTrue(torch.equal(a[k], b[k]), (mode, k))

    def test_single_net_export_carries_block_form(self):
        """Gemeinsames Netz (PREREG_entity_round_result_heads.md par.10): `export_onnx._export_2d`
        exportiert parametrische Rundenbloecke und schreibt die Kennung; freie Bloecke bleiben ohne."""
        try:
            import onnx
        except ImportError:
            self.skipTest("onnx nicht installiert")
        import export_onnx
        ckpt, _net = trp._base_ckpt()
        for mode in ("free",) + tuple(VALUE_HEAD_PARAM_MODES):
            model, _ = rbp.build_probe_model(ckpt, seed=5, block_head=mode)
            tracker = rbp.BestBlockTracker()
            tracker.epoch = [1, 1, 1, 1]
            form = rbp.block_form_record(mode, "hard", None, "test")
            with tempfile.TemporaryDirectory() as td:
                path = Path(td) / "alphazero_test-a1s.pth"
                args = SimpleNamespace(save_checkpoint=str(path), save_version="test-a1s",
                                       checkpoint=str(Path(td) / "base.pth"), epochs=1,
                                       recipe="r.json", recipe_class="c")
                rbp.save_posttrained_checkpoint(ckpt, model, args, tracker, 5, block_form=form)
                saved = torch.load(path, map_location="cpu")
                old_dir = export_onnx.MODELS_DIR
                export_onnx.MODELS_DIR = Path(td)
                try:
                    out = export_onnx._export_2d("test-a1s", saved, 13, margin_leaf_mode="eu")
                finally:
                    export_onnx.MODELS_DIR = old_dir
                props = {p.key: p.value for p in onnx.load(str(out)).metadata_props}
            self.assertEqual(props.get(rbf.ROUND_BLOCK_PARAM_META_KEY), None if mode == "free" else mode)

    def test_state_form_detection(self):
        ckpt, _ = _towers_ckpt()
        self.assertIsNone(rbf.round_block_param_from_state(ckpt["model_state"]))
        ckpt, _ = _towers_ckpt(block_head="logistic2")
        st = ckpt["model_state"]
        self.assertEqual(rbf.round_block_param_from_state(st), "logistic2")
        broken = dict(st)
        broken.pop(rbf.param_mode_key(2))
        with self.assertRaises(ValueError):
            rbf.round_block_param_from_state(broken)
        mixed = dict(st)
        mixed[rbf.param_mode_key(1)] = torch.tensor(1)
        with self.assertRaises(ValueError):
            rbf.round_block_param_from_state(mixed)

    def test_export_build_all_combinations(self):
        from export_towers_onnx import build_towers_model
        for vhp in (None, "logistic", "logistic2"):
            for bh in rbf.BLOCK_HEAD_CHOICES:
                ckpt, net = _towers_ckpt(value_head_param=vhp, block_head=bh)
                model, _hp = build_towers_model(ckpt, f"test_{vhp}_{bh}")
                self.assertEqual(getattr(model, "round_block_param", None), None if bh == "free" else bh)
                self.assertEqual(model.value_head_param, vhp)
                planes, flat = _towers_inputs(net)
                with torch.no_grad():
                    a = named_outputs(model, model(planes, flat))
                    b = named_outputs(net, net(planes, flat))
                for k in a:
                    self.assertTrue(torch.equal(a[k], b[k]), (vhp, bh, k))

    def test_onnx_round_trip_metadata_and_parity(self):
        try:
            import onnx
        except ImportError:
            self.skipTest("onnx nicht installiert")
        from export_towers_onnx import (ROUND_BLOCK_PARAM_META_KEY, VALUE_HEAD_PARAM_META_KEY,
                                        TowersExportWrapper, build_towers_model,
                                        write_round_block_param_metadata,
                                        write_value_head_param_metadata)
        try:
            import onnxruntime as ort
        except ImportError:
            ort = None
        for vhp, bh in ((None, "free"), (None, "logistic"), ("logistic", "logistic2"),
                        ("logistic2", "logistic")):
            ckpt, net = _towers_ckpt(value_head_param=vhp, block_head=bh)
            model, _hp = build_towers_model(ckpt, "test")
            w = TowersExportWrapper(model).eval()
            names = w.output_names()
            planes, flat = _towers_inputs(model)
            with tempfile.TemporaryDirectory() as d:
                path = Path(d) / "t.onnx"
                dyn = {"planes": {0: "batch"}, "state": {0: "batch"}}
                dyn.update({n: {0: "batch"} for n in names})
                torch.onnx.export(w, (planes[:1], flat[:1]), str(path), input_names=["planes", "state"],
                                  output_names=names, opset_version=13, dynamo=False, dynamic_axes=dyn)
                self.assertEqual(write_value_head_param_metadata(path, model), vhp is not None)
                self.assertEqual(write_round_block_param_metadata(path, model), bh != "free")
                proto = onnx.load(str(path))
                meta = {p.key: p.value for p in proto.metadata_props}
                self.assertEqual(meta.get(ROUND_BLOCK_PARAM_META_KEY), None if bh == "free" else bh)
                self.assertEqual(meta.get(VALUE_HEAD_PARAM_META_KEY), vhp)
                # Blockausgang im Graphen weiter K Logits je Block
                out = {o.name: o for o in proto.graph.output}
                dims = [dd.dim_value for dd in out["margin_round_logits"].type.tensor_type.shape.dim]
                self.assertEqual(dims[1:], [4, K])
                if bh != "free":  # doppelter Eintrag = Abbruch
                    with self.assertRaises(Exception):
                        write_round_block_param_metadata(path, model)
                if ort is not None:
                    sess = ort.InferenceSession(str(path), providers=["CPUExecutionProvider"])
                    got = sess.run(None, {"planes": planes.numpy(), "state": flat.numpy()})
                    with torch.no_grad():
                        want = w(planes, flat)
                    for n, g, t in zip(names, got, want):
                        self.assertTrue(torch.allclose(torch.from_numpy(g), t, atol=1e-4), (vhp, bh, n))


if __name__ == "__main__":
    unittest.main()
