# -*- coding: utf-8 -*-
"""Arm D3 (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): Tiling-Modul vor dem Drafting-Netz,
`engine/py/tiling_module.py`.

Winzige Netze auf der CPU (Sekunden), kein Cache, kein Wheel:
(a) Funktionsgleichheit: liefert das Modul die echten 92 Werte (Orakel-Stub), ist das Gesamtnetz gleich dem
    Basisnetz auf dem 920er-Vektor; mit und ohne Eingangsskalierung; Engine-Form (828) wie Trainingsform (920).
(b) Einsetzpositionen und Reihenfolge gegen `neural_net.SOLVER_INPUT_INDICES` und `drop_solver_values`.
(c) Stufe 1: das Basisnetz bekommt keine Gradienten, das Modul schon; Basisnetz bleibt eval.
(d) Vorab-Pruefung lehnt falsche Kombinationen ab.
(e) Parser-Optionen in train.py.
(f) Zusatzkanaele: Null-Init funktionsgleich zu k = 0, Gradient auf den Zusatzgewichten ungleich null.
(g) Wirkungsverlust 0, wenn das Modul ein Orakel ist; Stufe 2 mit eingefrorenem Basisnetz; Checkpoint-
    Rundreise; ONNX-Export der 828er-Form (nur wenn `onnx` installiert ist).
"""
from __future__ import annotations

import sys
import unittest
from pathlib import Path

import torch

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(Path(__file__).resolve().parent))

import neural_net  # noqa: E402
import tiling_module as tm  # noqa: E402
from neural_net import MosaicEntityNet  # noqa: E402
from source_parser import module_literal, parser_from_main_block  # noqa: E402

FULL = 920
FREE = FULL - 92
NA = 12
B = 5


def tiny_base(rescale=False, seed=0):
    torch.manual_seed(seed)
    net = MosaicEntityNet(input_size=FULL, num_actions=NA, hidden_size=16, d_model=8, entity_layers=1,
                          entity_heads=2, input_rescale_v1=rescale)
    # BatchNorm-Laufwerte vom Anfangswert wegbewegen, damit eval nicht trivial ist
    net.train()
    with torch.no_grad():
        for _ in range(3):
            net(torch.rand(8, neural_net.NUM_PLANES_CHANNELS, 6, 6), torch.rand(8, FULL))
    net.eval()
    return net


class OracleStub(tm.TilingModule):
    """Gibt vorgegebene Werte aus (`fixed`), als sei das Modul ein perfekter Loeser."""
    fixed = None

    def forward_with_hidden(self, x):
        h = torch.zeros(x.shape[0], 1)
        out = self.fixed
        if self.extra_channels:
            out = torch.cat([out, torch.zeros(x.shape[0], self.extra_channels)], dim=1)
        return out, h


def inputs(seed=1):
    g = torch.Generator().manual_seed(seed)
    return (torch.rand(B, neural_net.NUM_PLANES_CHANNELS, 6, 6, generator=g),
            torch.rand(B, FULL, generator=g))


def oracle_net(base, x920, extra=0, stage=1, freeze=True, spec=None):
    stub = OracleStub(FREE, hidden=4, layers=2, extra_channels=extra)
    stub.fixed = x920[:, list(tm.SOLVER_INDICES)]
    return tm.CombinedTilingNet(stub, base, stage=stage, freeze_base=freeze, spec=spec), stub


class FunctionEquality(unittest.TestCase):
    def check(self, rescale):
        base = tiny_base(rescale)
        planes, x920 = inputs()
        net, _ = oracle_net(base, x920)
        net.eval()
        with torch.no_grad():
            want = base(planes, x920)
            got920 = net(planes, x920)                       # Trainingsform
            got828 = net(planes, x920[:, list(tm.free_indices(FULL))])  # Engine-Form
        for w, a, b in zip(want, got920, got828):
            self.assertTrue(torch.equal(w, a))
            self.assertTrue(torch.equal(w, b))

    def test_oracle_module_gives_base_output(self):
        self.check(False)

    def test_oracle_module_gives_base_output_with_input_rescale(self):
        self.check(True)

    def test_wrong_width_is_rejected(self):
        base = tiny_base()
        net, _ = oracle_net(base, inputs()[1])
        with self.assertRaises(ValueError):
            net(inputs()[0], torch.rand(B, FULL + 3))


class Positions(unittest.TestCase):
    def test_solver_values_land_on_solver_indices_and_rest_keeps_order(self):
        base = tiny_base()
        net, _ = oracle_net(base, inputs()[1])
        x_free = torch.arange(FREE, dtype=torch.float32).repeat(B, 1)
        y = -1.0 - torch.arange(92, dtype=torch.float32).repeat(B, 1)
        full = net.assemble(x_free, y)
        self.assertEqual(tuple(full.shape), (B, FULL))
        for j, i in enumerate(neural_net.SOLVER_INPUT_INDICES):
            self.assertTrue(torch.equal(full[:, i], y[:, j]), f"Loeser-Wert {j} an Stelle {i}")
        # die uebrigen Spalten: genau der Vektor ohne die 92 Stellen, Reihenfolge unveraendert
        self.assertTrue(torch.equal(neural_net.drop_solver_values(full[0]), x_free[0]))

    def test_split_is_inverse_of_assemble(self):
        base = tiny_base()
        _, x920 = inputs()
        net, _ = oracle_net(base, x920)
        x_free, oracle = net.split_input(x920)
        self.assertTrue(torch.equal(net.assemble(x_free, oracle), x920))

    def test_free_width_is_engine_width(self):
        self.assertEqual(len(tm.free_indices(FULL)), 828)
        self.assertEqual(tm.N_SOLVER, 92)


class Stage1Freeze(unittest.TestCase):
    def test_base_gets_no_gradient_module_does(self):
        base = tiny_base()
        net = tm.build_for_stage(base, 1, "hidden=8,layers=2", {})
        net.train()
        self.assertFalse(net.base.training, "Basisnetz bleibt in train() im eval-Modus (BatchNorm)")
        bn_before = net.base.flat_branch[1].running_mean.clone()
        planes, x920 = inputs()
        masks = torch.ones(B, NA)
        out = net(planes, x920)
        heads = dict(zip(net.base.output_names(), out))
        loss = net.stage_loss(torch.zeros(()), planes, x920, masks, torch.ones(B), heads, 0)
        loss.backward()
        self.assertTrue(all(p.grad is None for p in net.base.parameters()))
        self.assertTrue(all(not p.requires_grad for p in net.base.parameters()))
        self.assertTrue(any(p.grad is not None and float(p.grad.abs().sum()) > 0
                            for p in net.tiling_module.parameters()))
        self.assertTrue(torch.equal(bn_before, net.base.flat_branch[1].running_mean))

    def test_state_dict_is_base_state_plus_prefixed_module(self):
        base = tiny_base()
        net = tm.build_for_stage(base, 1, "hidden=8,layers=2,extra=3", {})
        sd = net.state_dict()
        base_keys = set(base.state_dict().keys())
        self.assertTrue(base_keys <= set(sd))
        extra = set(sd) - base_keys
        self.assertTrue(all(k.startswith((tm.MODULE_PREFIX, tm.EXTRA_PREFIX)) for k in extra))
        self.assertIn("tiling_extra.weight", extra)
        # Rundreise: Stufe 2 aus dem Checkpoint der Stufe 1
        net2 = tm.build_for_stage(tiny_base(seed=7), 2, "frozen_base=1", dict(sd))
        net2.load_state_dict(sd)
        for k, v in net.state_dict().items():
            self.assertTrue(torch.equal(v, net2.state_dict()[k]), k)
        self.assertEqual(net2.tiling_module.extra_channels, 3)


class Config(unittest.TestCase):
    def err(self, **kw):
        a = dict(stage=1, spec=None, load_version="g3-b18s1", model_encoder="entity", no_solver_inputs=False)
        a.update(kw)
        return tm.tiling_config_error(a["stage"], a["spec"], a["load_version"], a["model_encoder"],
                                      a["no_solver_inputs"])

    def test_valid_and_default_off(self):
        self.assertIsNone(self.err())
        self.assertIsNone(self.err(stage=2, spec="frozen_base=1,anchor=1|0.5"))
        self.assertIsNone(self.err(stage=None))

    def test_rejections(self):
        self.assertIsNotNone(self.err(stage=3))
        self.assertIsNotNone(self.err(stage=0))
        self.assertIsNotNone(self.err(stage=None, spec="hidden=64"))
        self.assertIsNotNone(self.err(load_version=None))
        self.assertIsNotNone(self.err(model_encoder="2d"))
        self.assertIsNotNone(self.err(no_solver_inputs=True))
        for bad in ("hidden=0", "layers=0", "foo=1", "hidden", "w_mse=-1", "frozen_base=2", "anchor=", "extra=-1"):
            self.assertIsNotNone(self.err(spec=bad), bad)

    def test_stage2_needs_module_weights(self):
        with self.assertRaises(ValueError):
            tm.build_for_stage(tiny_base(), 2, None, {})


class ParserOptions(unittest.TestCase):
    def test_options_present_with_bestand_defaults(self):
        parser = parser_from_main_block(REPO / "train.py", extra_names={
            "VALUE_HEAD_VARIANTS": module_literal(REPO / "engine" / "py" / "neural_net.py",
                                                  "VALUE_HEAD_VARIANTS")})
        ns = parser.parse_args(["--name", "x"])
        self.assertIsNone(ns.tiling_module_stage)
        self.assertIsNone(ns.tiling_module_spec)
        ns = parser.parse_args(["--name", "x", "--tiling-module-stage", "2", "--tiling-module-spec", "extra=4"])
        self.assertEqual((ns.tiling_module_stage, ns.tiling_module_spec), (2, "extra=4"))


class ExtraChannels(unittest.TestCase):
    def test_zero_init_equals_k0_and_weights_get_gradient(self):
        base = tiny_base()
        planes, x920 = inputs()
        x828 = x920[:, list(tm.free_indices(FULL))]
        # Orakel mit k = 0 gegen Orakel mit k = 3 (Zusatzwerte != 0, aber Gewichte 0)
        net0, _ = oracle_net(base, x920, extra=0, stage=2, freeze=False)
        net3, stub3 = oracle_net(base, x920, extra=3, stage=2, freeze=False)

        class Nonzero(OracleStub):
            def forward_with_hidden(self, x):
                out, h = super().forward_with_hidden(x)
                out = out.clone()
                out[:, tm.N_SOLVER:] = 1.0 + torch.arange(self.extra_channels, dtype=out.dtype)
                return out, h
        nz = Nonzero(FREE, hidden=4, layers=2, extra_channels=3)
        nz.fixed = x920[:, list(tm.SOLVER_INDICES)]
        net3 = tm.CombinedTilingNet(nz, base, stage=2, freeze_base=False)
        net0.eval()
        net3.eval()
        with torch.no_grad():
            for a, b in zip(net0(planes, x828), net3(planes, x828)):
                self.assertTrue(torch.equal(a, b))
        self.assertEqual(float(net3.extra_proj.weight.abs().sum()), 0.0)
        # ein Optimierungsschritt: Gradient auf den Zusatzgewichten ungleich null, danach wirken sie
        net3.train()
        out = net3(planes, x828)
        loss = sum(o.float().pow(2).mean() for o in out)
        loss.backward()
        g = net3.extra_proj.weight.grad
        self.assertIsNotNone(g)
        self.assertGreater(float(g.abs().sum()), 0.0)
        opt = torch.optim.SGD(net3.extra_proj.parameters(), lr=float(1.0 / g.abs().max()))  # Schritt der Laenge 1 (sonst unter der float32-Aufloesung)
        opt.step()
        net3.eval()
        with torch.no_grad():
            changed = any(not torch.equal(a, b) for a, b in zip(net0(planes, x828), net3(planes, x828)))
        self.assertTrue(changed)

    def test_extra_channels_do_not_change_engine_width(self):
        base = tiny_base()
        net = tm.build_for_stage(base, 1, "hidden=8,layers=2,extra=5", {})
        self.assertEqual(net.free_width, 828)
        net.eval()
        with torch.no_grad():
            out = net(inputs()[0], torch.rand(B, 828))
        self.assertEqual(len(out), len(base.output_names()))


class EffectLoss(unittest.TestCase):
    def test_zero_for_oracle_and_positive_otherwise(self):
        base = tiny_base()
        planes, x920 = inputs()
        masks = (torch.rand(B, NA) > 0.3).float()
        masks[:, 0] = 1.0
        net, stub = oracle_net(base, x920, stage=1,
                               spec=tm.parse_spec(None))
        with torch.no_grad():
            heads = dict(zip(base.output_names(), net(planes, x920)))
            loss = net.stage_loss(torch.zeros(()), planes, x920, masks, torch.ones(B), heads, 0)
        self.assertLess(abs(float(loss)), 1e-9)
        stub.fixed = stub.fixed + 0.5
        with torch.no_grad():
            heads = dict(zip(base.output_names(), net(planes, x920)))
            loss2 = net.stage_loss(torch.zeros(()), planes, x920, masks, torch.ones(B), heads, 0)
        self.assertGreater(float(loss2), 0.0)

    def test_weights_are_parameters(self):
        base = tiny_base()
        planes, x920 = inputs()
        masks = torch.ones(B, NA)
        net, stub = oracle_net(base, x920, stage=1, spec=tm.parse_spec("w_effect=0,w_mse=2"))
        stub.fixed = stub.fixed + 1.0
        with torch.no_grad():
            heads = dict(zip(base.output_names(), net(planes, x920)))
            loss = net.stage_loss(torch.zeros(()), planes, x920, masks, None, heads, 0)
        self.assertAlmostEqual(float(loss), 2.0, places=5)  # nur MSE (1.0), Gewicht 2


class Stage2(unittest.TestCase):
    def test_anchor_plan_decays_and_adds(self):
        base = tiny_base()
        planes, x920 = inputs()
        masks = torch.ones(B, NA)
        net, stub = oracle_net(base, x920, stage=2, freeze=False, spec=tm.parse_spec("anchor=1|0.5"))
        stub.fixed = stub.fixed + 1.0   # MSE = 1
        with torch.no_grad():
            heads = dict(zip(base.output_names(), net(planes, x920)))
            vals = [float(net.stage_loss(torch.tensor(10.0), planes, x920, masks, None, heads, e))
                    for e in (0, 1, 5)]
        self.assertEqual([round(v, 5) for v in vals], [11.0, 10.5, 10.5])

    def test_frozen_base_variant_only_module_learns(self):
        base = tiny_base()
        net = tm.build_for_stage(base, 1, "hidden=8,layers=2", {})
        sd = net.state_dict()
        net2 = tm.build_for_stage(tiny_base(), 2, "frozen_base=1", dict(sd))
        net2.train()
        planes, x920 = inputs()
        out = net2(planes, x920)
        sum(o.float().pow(2).mean() for o in out).backward()
        self.assertTrue(all(p.grad is None for p in net2.base.parameters()))
        self.assertTrue(any(p.grad is not None and float(p.grad.abs().sum()) > 0
                            for p in net2.tiling_module.parameters()))
        net3 = tm.build_for_stage(tiny_base(), 2, "frozen_base=0", dict(sd))
        net3.train()
        sum(o.float().pow(2).mean() for o in net3(planes, x920)).backward()
        self.assertTrue(any(p.grad is not None for p in net3.base.parameters()))

    def test_apply_stage_loss_is_identity_without_combined_net(self):
        base = tiny_base()
        loss = torch.tensor(3.0)
        self.assertIs(tm.apply_stage_loss(loss, base, None, None, None, None, {}, 0), loss)


class CheckpointRoundtrip(unittest.TestCase):
    def test_combined_from_checkpoint_matches_original(self):
        base = tiny_base()
        net = tm.build_for_stage(base, 1, "hidden=8,layers=2,extra=2", {})
        # Zusatzgewichte != 0, damit die Rundreise sie wirklich pruefen muss
        with torch.no_grad():
            net.extra_proj.weight.normal_()
        net.eval()
        ckpt = {"model_state": net.state_dict(), "hidden_size": 16, "input_size": FULL}
        got, got_base = tm.combined_from_checkpoint(ckpt)
        planes, x920 = inputs()
        x828 = x920[:, list(tm.free_indices(FULL))]
        with torch.no_grad():
            for a, b in zip(net(planes, x828), got(planes, x828)):
                # nicht bitgleich: `build_model_from_checkpoint` baut die Basis mit eigener Init-Reihenfolge
                # (gemessen: Abweichung ~1e-8 je Ausgang), die Gewichte sind identisch
                self.assertTrue(torch.allclose(a, b, atol=1e-6))
        self.assertIs(got.base, got_base)


class FidelityProbeMath(unittest.TestCase):
    """Reine Rechenfunktionen der Sonde `tools/probes/tiling_module_fidelity.py` (keine Daten, keine Last)."""

    @classmethod
    def setUpClass(cls):
        import importlib.util
        spec = importlib.util.spec_from_file_location("tmf", REPO / "tools" / "probes" / "tiling_module_fidelity.py")
        cls.p = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cls.p)

    def test_group_metrics_perfect_and_noisy(self):
        g = torch.Generator().manual_seed(0)
        o = torch.randn(200, 92, generator=g)
        m = self.p.group_metrics(o.clone(), o, tm.VALUE_GROUPS)
        self.assertEqual(m["projection"]["mse"], 0.0)
        self.assertAlmostEqual(m["estimated_score"]["corr_alle_elemente"], 1.0, places=9)
        m2 = self.p.group_metrics(o + 0.5, o, tm.VALUE_GROUPS)
        self.assertAlmostEqual(m2["projection"]["mse"], 0.25, places=9)

    def test_pca_counts_known_rank(self):
        g = torch.Generator().manual_seed(1)
        x = torch.randn(500, 3, generator=g) @ torch.randn(3, 20, generator=g)  # Rang 3
        r = self.p.pca_components(x)
        self.assertEqual(r["99"], 3)
        self.assertLessEqual(r["90"], r["95"])

    def test_ridge_recovers_linear_target_and_ignores_noise(self):
        g = torch.Generator().manual_seed(2)
        x = torch.randn(400, 6, generator=g)
        y = x @ torch.tensor([1.0, -2.0, 0.5, 0.0, 0.0, 3.0])
        r = self.p.ridge_r2(x[:200], y[:200], x[200:], y[200:], 1e-3)
        self.assertGreater(r["r2_test"], 0.999)
        r0 = self.p.ridge_r2(x[:200], torch.randn(200, generator=g), x[200:], torch.randn(200, generator=g), 1.0)
        self.assertLess(r0["r2_test"], 0.1)

    def test_head_comparison_identical_nets(self):
        g = torch.Generator().manual_seed(3)
        pol = torch.randn(10, NA, generator=g)
        masks = torch.ones(10, NA)
        v = torch.randn(10, 1, generator=g)
        s = self.p.finish_head_sums(self.p.head_comparison({"policy": pol, "value": v}, {"policy": pol, "value": v},
                                                           masks, torch.ones(10)))
        self.assertEqual(s["top1_uebereinstimmung"], 1.0)
        self.assertAlmostEqual(s["policy_kl_mittel"], 0.0, places=12)
        self.assertEqual(s["wert_abstand_rms"], 0.0)


class Export(unittest.TestCase):
    def test_onnx_export_has_engine_width(self):
        try:
            import onnx  # noqa: F401
        except ImportError:
            self.skipTest("onnx nicht installiert")
        import io
        base = tiny_base()
        net = tm.build_for_stage(base, 1, "hidden=8,layers=2,extra=2", {})
        net.eval()
        buf = io.BytesIO()
        torch.onnx.export(net, (torch.zeros(1, neural_net.NUM_PLANES_CHANNELS, 6, 6), torch.zeros(1, FREE)),
                          buf, input_names=["planes", "state"], output_names=base.output_names(),
                          dynamic_axes={"planes": {0: "b"}, "state": {0: "b"}}, opset_version=13, dynamo=False)
        proto = onnx.load_from_string(buf.getvalue())
        dims = {i.name: [d.dim_value or d.dim_param for d in i.type.tensor_type.shape.dim] for i in proto.graph.input}
        self.assertEqual(dims["state"][1], FREE)
        self.assertEqual([o.name for o in proto.graph.output], list(base.output_names()))


class GraftAndExportNames(unittest.TestCase):
    """Stufe 1 verliert die Rundenbloecke beim Laden (bei eingefrorener Basis exakt zurueckzusetzen), und der
    Export muss die Basis unter `base.` benennen (`entity_infer.rs` onnx_is_tiling_module)."""

    def test_graft_adds_missing_keys(self):
        base = {"a": torch.ones(2), "margin_round_heads.0.0.weight": torch.full((3,), 2.0)}
        comb = {"a": torch.ones(2), "tiling_module.out.weight": torch.zeros(1)}
        out, added = tm.graft_frozen_base_keys(comb, base)
        self.assertEqual(added, ["margin_round_heads.0.0.weight"])
        self.assertTrue(torch.equal(out["margin_round_heads.0.0.weight"], base["margin_round_heads.0.0.weight"]))
        self.assertIn("tiling_module.out.weight", out)

    def test_graft_rejects_changed_base(self):
        with self.assertRaises(ValueError):
            tm.graft_frozen_base_keys({"a": torch.zeros(2)}, {"a": torch.ones(2), "b": torch.ones(1)})

    def test_export_state_names_carry_base_prefix(self):
        import export_onnx
        base = tiny_base()
        net = tm.build_for_stage(base, 1, "hidden=8,layers=2", {})
        _b, tstate = tm.split_combined_state(net.state_dict())
        wrapped, width = export_onnx._wrap_tiling_module(tiny_base(), tstate)
        self.assertEqual(width, FREE)
        keys = list(wrapped.state_dict())
        self.assertIn("base.conv.pos", keys)
        self.assertIn("tiling_module.out.weight", keys)
        self.assertNotIn("conv.pos", keys)


class TrunkInput(unittest.TestCase):
    """trunk=1: das Modul liest zusaetzlich die Rumpfausgabe des eingefrorenen Basisnetzes (nur Python)."""

    def test_stage1_trunk_forward_and_roundtrip(self):
        base = tiny_base()
        net = tm.build_for_stage(base, 1, "hidden=8,layers=2,trunk=1", {})
        self.assertTrue(net.uses_trunk)
        self.assertEqual(net.tiling_module.in_width, FREE + tm.trunk_width(base))
        planes, x920 = inputs()
        x828 = x920[:, list(tm.free_indices(FULL))]
        net.eval()
        with torch.no_grad():
            a = net(planes, x828)
            b = net(planes, x920)
        for u, v in zip(a, b):
            self.assertTrue(torch.allclose(u, v, atol=1e-6))
        got, _ = tm.combined_from_checkpoint({"model_state": net.state_dict(), "hidden_size": 16, "input_size": FULL})
        self.assertTrue(got.uses_trunk)
        with torch.no_grad():
            for u, v in zip(a, got(planes, x828)):
                self.assertTrue(torch.allclose(u, v, atol=1e-6))

    def test_trunk_spec_validated(self):
        with self.assertRaises(ValueError):
            tm.parse_spec("trunk=2")


class MseNorm(unittest.TestCase):
    """mse_norm=1: Anker-MSE je Spalte durch die Batch-Streuung der echten Werte geteilt."""

    def test_norm_changes_mse_and_default_unchanged(self):
        torch.manual_seed(0)
        base = tiny_base()
        planes, x920 = inputs()
        vals = []
        for spec in ("hidden=8,layers=2", "hidden=8,layers=2,mse_norm=1"):
            torch.manual_seed(1)
            net = tm.build_for_stage(base, 1, spec, {})
            net.eval()
            with torch.no_grad():
                net(planes, x920)
                vals.append(float(net.anchor_mse()))
        self.assertTrue(all(v == v and v >= 0.0 for v in vals))
        self.assertNotAlmostEqual(vals[0], vals[1], places=6)
        with self.assertRaises(ValueError):
            tm.parse_spec("mse_norm=2")


CELL_SPEC = "cells=1,cell_d=8,cell_blocks=1,cell_heads=2"


class CellModule(unittest.TestCase):
    """cells=1: Modul je Feld (`CellTilingModule`), Zuordnung Zelle/Slot gegen die Rust-Reihenfolge."""

    def test_shapes_and_sigmoid_range(self):
        base = tiny_base()
        net = tm.build_for_stage(base, 1, CELL_SPEC, {})
        self.assertTrue(net.needs_planes)
        self.assertFalse(net.uses_trunk)
        planes, x920 = inputs()
        x828 = x920[:, list(tm.free_indices(FULL))]
        net.eval()
        with torch.no_grad():
            out, hidden, logits = net.module_forward(planes, x828)
            heads_a = net(planes, x828)
            heads_b = net(planes, x920)
        self.assertEqual(tuple(out.shape), (B, 92))
        self.assertEqual(tuple(logits.shape), (B, 90))
        self.assertEqual(tuple(hidden.shape), (B, 8))
        self.assertTrue(bool(((out[:, 2:] >= 0) & (out[:, 2:] <= 1)).all()))
        self.assertEqual(len(heads_a), len(base.output_names()))
        for u, v in zip(heads_a, heads_b):
            self.assertTrue(torch.allclose(u, v, atol=1e-6))

    def test_cell_positions_follow_slot_and_space_order(self):
        # Zelle k = Slot * 4 + si (tiling_solver.rs:693); Planes-Position r = sr*2 + si//2, c = sc*2 + si%2
        # (neural_net.py:917-918). Unabhaengig neu gebaut: ein Marker an (sr, sc, si) muss bei Zelle k landen.
        mod = tm.CellTilingModule(FREE, neural_net.NUM_PLANES_CHANNELS, d=8, blocks=1, heads=2)
        self.assertEqual(sorted(tm.CELL_POSITIONS), list(range(36)))
        for sr in range(3):
            for sc in range(3):
                for si in range(4):
                    k = (sr * 3 + sc) * 4 + si
                    planes = torch.zeros(1, neural_net.NUM_PLANES_CHANNELS, 6, 6)
                    planes[0, 0, sr * 2 + si // 2, sc * 2 + si % 2] = 1.0
                    cells = planes.flatten(2).transpose(1, 2).index_select(1, mod._cell_pos)
                    self.assertEqual(int(cells[0, :, 0].argmax()), k)
                    self.assertEqual(float(cells[0, :, 0].sum()), 1.0)
        # die Projektion steht ab 794: je Spieler 36 Zellen, dann 9 Slots (features.rs:694-702, 633)
        for p in range(2):
            for j in range(45):
                self.assertEqual(tm.SOLVER_INDICES[2 + 45 * p + j], 794 + 45 * p + j)

    def test_output_layout_matches_solver_indices(self):
        base = tiny_base()
        net = tm.build_for_stage(base, 1, CELL_SPEC, {})
        mod = net.tiling_module
        with torch.no_grad():
            for lin, bias in ((mod.cell_head, (1.0, -1.0)), (mod.slot_head, (2.0, -2.0)), (mod.score_head, (0.3, 0.7))):
                lin.weight.zero_()
                lin.bias.copy_(torch.tensor(bias))
        planes, x920 = inputs()
        x828 = x920[:, list(tm.free_indices(FULL))]
        out, _h, _l = net.module_forward(planes, x828)
        sg = torch.sigmoid
        self.assertTrue(torch.allclose(out[:, 0], torch.full((B,), 0.3)))
        self.assertTrue(torch.allclose(out[:, 1], torch.full((B,), 0.7)))
        want = {(2, 38): sg(torch.tensor(1.0)), (38, 47): sg(torch.tensor(2.0)),
                (47, 83): sg(torch.tensor(-1.0)), (83, 92): sg(torch.tensor(-2.0))}
        for (a, b), v in want.items():
            self.assertTrue(torch.allclose(out[:, a:b], v.expand(B, b - a)), (a, b))
        # im 920er-Vektor landen sie an den Loeser-Stellen
        full = net.assemble(x828, out)
        self.assertTrue(torch.allclose(full[:, 794], out[:, 2]))
        self.assertTrue(torch.allclose(full[:, 794 + 45], out[:, 47]))
        self.assertTrue(torch.allclose(full[:, 89], out[:, 0]))

    def test_cell_token_reads_its_own_position(self):
        # Marker auf der Planes-Position von Zelle k veraendert die Ausgabe von Zelle k staerker als die einer
        # weit entfernten Zelle: mit einem Block ohne Aufmerksamkeitsmischung (nur Einbettung + Kopf) eindeutig.
        mod = tm.CellTilingModule(FREE, neural_net.NUM_PLANES_CHANNELS, d=8, blocks=1, heads=2)
        mod.blocks[0] = torch.nn.Identity()
        with torch.no_grad():
            mod.cell_embed.weight.normal_()
            mod.cell_head.weight.normal_()
        x_free = torch.zeros(1, FREE)
        base_out = mod(torch.zeros(1, neural_net.NUM_PLANES_CHANNELS, 6, 6), x_free)
        for k in (0, 1, 5, 17, 35):
            planes = torch.zeros(1, neural_net.NUM_PLANES_CHANNELS, 6, 6)
            planes[0, 3, tm.CELL_POSITIONS[k] // 6, tm.CELL_POSITIONS[k] % 6] = 1.0
            diff = (mod(planes, x_free) - base_out)[0]
            changed = [j for j in range(2, 92) if abs(float(diff[j])) > 1e-9]
            # Ego-Zelle k (2 + k) und Gegner-Zelle k (47 + k) aendern sich; Slot-Ausgaben nur im Slot k // 4
            cells_changed = [j for j in changed if (2 <= j < 38) or (47 <= j < 83)]
            self.assertEqual(sorted(cells_changed), [2 + k, 47 + k], k)

    def test_stage1_loss_runs_and_gradient_only_in_module(self):
        base = tiny_base()
        net = tm.build_for_stage(base, 1, CELL_SPEC, {})
        net.train()
        planes, x920 = inputs()
        x920 = x920.clone()
        x920[:, list(tm.SOLVER_INDICES[2:])] = (torch.rand(B, 90) > 0.5).float()  # 0/1-Orakel
        masks = torch.ones(B, NA)
        out = net(planes, x920)
        heads = dict(zip(net.base.output_names(), out))
        loss = net.stage_loss(torch.zeros(()), planes, x920, masks, torch.ones(B), heads, 0)
        self.assertTrue(bool(torch.isfinite(loss)))
        loss.backward()
        self.assertTrue(all(p.grad is None for p in net.base.parameters()))
        grads = [p.grad for p in net.tiling_module.parameters()]
        self.assertTrue(all(g is not None for g in grads))
        self.assertTrue(any(float(g.abs().sum()) > 0 for g in grads))
        # BCE gegen das Orakel: ein perfektes Ergebnis hat Verlust nahe 0
        net.last["logits"] = (x920[:, list(tm.SOLVER_INDICES[2:])] * 2 - 1) * 30.0
        net.last["pred"] = x920[:, list(tm.SOLVER_INDICES)]
        self.assertLess(float(net.anchor_mse()), 1e-6)

    def test_checkpoint_roundtrip_and_stage2(self):
        base = tiny_base()
        net = tm.build_for_stage(base, 1, CELL_SPEC, {})
        net.eval()
        sd = net.state_dict()
        self.assertIn("tiling_module.cell_embed.weight", sd)
        self.assertEqual(sd["tiling_module.cell_cfg"].tolist(), [8, 1, 2])
        self.assertTrue(tm.is_cell_state(sd))
        got, got_base = tm.combined_from_checkpoint({"model_state": sd, "hidden_size": 16, "input_size": FULL})
        self.assertTrue(got.needs_planes)
        self.assertEqual(got.tiling_module.cell_cfg.tolist(), [8, 1, 2])
        planes, x920 = inputs()
        x828 = x920[:, list(tm.free_indices(FULL))]
        with torch.no_grad():
            for a, b in zip(net(planes, x828), got(planes, x828)):
                self.assertTrue(torch.allclose(a, b, atol=1e-6))
        net2 = tm.build_for_stage(tiny_base(seed=7), 2, "frozen_base=1", dict(sd))
        self.assertTrue(net2.needs_planes)
        net2.load_state_dict(sd)
        for k, v in sd.items():
            self.assertTrue(torch.equal(v, net2.state_dict()[k]), k)

    def test_export_refuses_cell_form(self):
        import export_onnx
        net = tm.build_for_stage(tiny_base(), 1, CELL_SPEC, {})
        _b, tstate = tm.split_combined_state(net.state_dict())
        with self.assertRaises(ValueError):
            export_onnx._wrap_tiling_module(tiny_base(), tstate)

    def test_cells0_is_bitwise_the_mlp_path(self):
        base = tiny_base()
        planes, x920 = inputs()
        x828 = x920[:, list(tm.free_indices(FULL))]
        for spec in (None, "cells=0"):
            torch.manual_seed(3)
            net = tm.build_for_stage(base, 1, spec or "hidden=8,layers=2", {}) if spec is None else \
                tm.build_for_stage(base, 1, "hidden=8,layers=2,cells=0", {})
            self.assertFalse(net.needs_planes)
            net.eval()
            with torch.no_grad():
                got = net(planes, x828)
                y = net.tiling_module(x828)                   # das alte Rechenverfahren des MLP-Pfads
                want = base(planes, net.assemble(x828, y))
            for a, b in zip(got, want):
                self.assertTrue(torch.equal(a, b))

    def test_spec_validation(self):
        self.assertEqual(tm.parse_spec("cells=1")["cell_d"], 64)
        for bad in ("cells=2", "cells=1,cell_d=10,cell_heads=4", "cells=1,trunk=1", "cells=1,extra=2",
                    "cells=1,mse_norm=1", "cells=1,cell_blocks=0"):
            with self.assertRaises(ValueError, msg=bad):
                tm.parse_spec(bad)


if __name__ == "__main__":
    unittest.main()
