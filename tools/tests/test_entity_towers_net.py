"""g2-b35: Tuerme-Netz (engine/py/entity_towers_net.py, evaluations/PREREG_entity_shared_base_towers.md
par.3) auf einem Mini-Netz, CPU.

Geprueft:
1. Warmstart-Gleichheit: ein gemeinsames Entity-Netz (mit opp_points, BatchNorm-Laufstatistik
   nicht trivial) und das daraus per `load_towers_from_joint` gebaute Tuerme-Netz liefern im
   eval-Modus dieselben policy- und Wert-Ausgaben (points startet neu und ist ausgenommen).
   Toleranz 1e-6 absolut: dieselben float32-Operationen auf denselben Gewichten, die Fusion
   rechnet zweimal dasselbe; erwartet ist exakte Gleichheit, die Toleranz faengt nur
   Reihenfolge-Unterschiede der Kernel ab.
2. Gradientenfluss: Wertverlust -> kein Gradient in S1 (Rumpf, Flach-Zweig) und S2; points-
   Verlust -> Gradient in S1, keiner in die Fusionen; Policy-Verlust -> Gradient in S1 und S2,
   keiner in S3 und points.
3. Phase 2: nach `freeze_base_and_policy` und einem Adam-Schritt im train-Modus sind S1, S2 und
   points samt BatchNorm-Puffern bitgleich, der Wert-Turm hat sich bewegt.
4. Checkpoint-Rundweg (`build_model_from_checkpoint`), Bauform-Feld gegen Marker.
5. Export-Huelle: Ausgangsnamen ohne opp_points, alle Parameter unter `towers.`, kein Initializer
   `conv.pos` im ONNX (nur mit installiertem `onnx`).
6. train.py `towers_config_error` (opp_points ist seit g2-b39 erlaubt; Folgearme in
   tools/tests/test_towers_followup_arms.py).
7. Breite der Wert-Fusion (par.5b, g2-b36..b38): Default = explizit hidden_size (bitgleich),
   schmale Breite baut und rechnet (auch mit A1/A2-Bloecken), Checkpoint-Rundweg, Export und
   A1-Sonde lesen die Breite aus dem Checkpoint.
8. Kaltstart des Wert-Turms: S1, S2 und points bitgleich zum Phase-1-Stand, S3 neu (Seed des
   Aufrufers, reproduzierbar); Kopie bei abweichender Breite bricht ab; Phase-2-Schritt mit
   schmalem Turm laesst S1 und S2 unberuehrt.

Aufruf: python -m pytest tools/tests/test_entity_towers_net.py -q
"""
from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO / "tools"))
sys.path.append(str(REPO / "tools" / "probes"))  # A1-Sonde; hinten, verschattet nichts

import torch  # noqa: E402

from config import INPUT_SIZE, MARGIN_ROUND_BLOCKS  # noqa: E402
from neural_net import (MosaicEntityNet, TOWERS_MARKER_KEY, build_model_from_checkpoint,  # noqa: E402
                        entity_architecture_from_checkpoint, named_outputs)
from entity_towers_net import (BASE_PREFIXES, FROZEN_IN_PHASE2_PREFIXES,  # noqa: E402
                               POLICY_TOWER_PREFIXES, VALUE_TOWER_PREFIXES, MosaicEntityTowersNet,
                               load_towers_from_joint, load_towers_value_cold,
                               towers_state_from_joint, towers_value_init_error,
                               towers_value_width_from_checkpoint)

HIDDEN = 16
SMALL = dict(input_size=INPUT_SIZE, hidden_size=HIDDEN, d_model=8, entity_layers=1, entity_heads=2,
             value_head_variant="margin", margin_k_min=-5, margin_k_max=5, margin_target="rest",
             margin_leaf_mode="p")
TOL = 1e-6
S1_PREFIXES = ("conv.", "flat_branch.")


def _joint(round_blocks="none"):
    torch.manual_seed(3)
    net = MosaicEntityNet(opp_points_head=True, margin_round_blocks=round_blocks, **SMALL)
    # BatchNorm-Laufstatistik nicht trivial, damit eine nicht kopierte Statistik auffaellt.
    g = torch.Generator().manual_seed(5)
    for m in net.modules():
        if isinstance(m, torch.nn.BatchNorm1d):
            m.running_mean.copy_(torch.randn(m.running_mean.shape, generator=g) * 0.3)
            m.running_var.copy_(torch.rand(m.running_var.shape, generator=g) + 0.5)
    return net.eval()


def _towers(round_blocks="none"):
    torch.manual_seed(7)
    return MosaicEntityTowersNet(margin_round_blocks=round_blocks, **SMALL)


def _inputs(net, b=6, seed=11):
    g = torch.Generator().manual_seed(seed)
    planes = torch.rand(b, net.planes_channels, 6, 6, generator=g)
    flat = torch.rand(b, INPUT_SIZE, generator=g) * 0.5
    return planes, flat


def _grads(net, loss, prefixes):
    """Gradienten des Verlusts nach den Parametern mit diesen Praefixen; None = kein Pfad."""
    named = [(n, p) for n, p in net.named_parameters() if n.startswith(prefixes)]
    gs = torch.autograd.grad(loss, [p for _, p in named], allow_unused=True, retain_graph=True)
    return {n: g for (n, _), g in zip(named, gs)}


def _reached(grads):
    return any(g is not None and bool(g.abs().sum() > 0) for g in grads.values())


class WarmStart(unittest.TestCase):
    def _check(self, round_blocks):
        joint = _joint(round_blocks)
        towers = _towers(round_blocks)
        report = load_towers_from_joint(towers, joint.state_dict())
        self.assertTrue(all(k.startswith("points_head.") or k == TOWERS_MARKER_KEY
                            for k in report["fresh"]), report["fresh"])
        self.assertIn("value_fusion.1.running_mean", report["copied_to_value_fusion"])
        towers.eval()
        planes, flat = _inputs(joint)
        with torch.no_grad():
            a = named_outputs(joint, joint(planes, flat))
            b = named_outputs(towers, towers(planes, flat))
        self.assertNotIn("opp_points", b)
        self.assertIn("opp_points", a)
        keys = [k for k in a if k not in ("points", "points_dist", "opp_points")]
        self.assertIn("policy", keys)
        self.assertIn("value_p", keys)
        for k in keys:
            self.assertIn(k, b, k)
            diff = (a[k] - b[k]).abs().max().item()
            self.assertLessEqual(diff, TOL, f"{round_blocks}/{k}: {diff:.3e}")

    def test_equal_without_round_blocks(self):
        self._check("none")

    def test_equal_with_leaf_round_blocks(self):
        self._check("leaf")

    def test_value_fusion_is_own_copy(self):
        joint = _joint()
        state = towers_state_from_joint(joint.state_dict())
        self.assertTrue(torch.equal(state["value_fusion.0.weight"], state["fusion.0.weight"]))
        self.assertNotEqual(state["value_fusion.0.weight"].data_ptr(), state["fusion.0.weight"].data_ptr())
        self.assertFalse(any(k.startswith(("points_head.", "opp_points_head.")) for k in state))
        with self.assertRaises(ValueError):
            towers_state_from_joint(_towers().state_dict())

    def test_shape_mismatch_aborts(self):
        joint = MosaicEntityNet(**dict(SMALL, d_model=16)).eval()
        with self.assertRaises(ValueError):
            load_towers_from_joint(_towers(), joint.state_dict())

    def test_constructor_rejects_moon(self):
        # opp_points ist seit g2-b39 (par.5b) als Nur-Trainings-Kopf an der Basis erlaubt
        # (tools/tests/test_towers_followup_arms.py); der Mondkopf bleibt abgelehnt.
        with self.assertRaises(ValueError):
            MosaicEntityTowersNet(moon_head=True, **SMALL)

    def test_every_parameter_has_a_part(self):
        net = _towers("leaf")
        parts = BASE_PREFIXES + POLICY_TOWER_PREFIXES + VALUE_TOWER_PREFIXES
        orphans = [n for n, _ in net.named_parameters() if not n.startswith(parts)]
        self.assertEqual(orphans, [])


class GradientFlow(unittest.TestCase):
    def setUp(self):
        self.net = _towers("leaf").train()
        planes, flat = _inputs(self.net, b=8)
        self.out = named_outputs(self.net, self.net(planes, flat))

    def test_value_loss_does_not_reach_base_or_policy(self):
        loss = self.out["value"].sum() + self.out["margin_logits"].pow(2).sum()
        self.assertFalse(_reached(_grads(self.net, loss, S1_PREFIXES + POLICY_TOWER_PREFIXES
                                         + ("points_head.",))))
        loss = self.out["value"].sum() + self.out["margin_logits"].pow(2).sum()
        self.assertTrue(_reached(_grads(self.net, loss, ("value_fusion.",))))

    def test_points_loss_reaches_base_only(self):
        loss = self.out["points"].pow(2).sum()
        self.assertTrue(_reached(_grads(self.net, loss, S1_PREFIXES)))
        loss = self.out["points"].pow(2).sum()
        self.assertFalse(_reached(_grads(self.net, loss, ("fusion.", "value_fusion.", "policy_head."))))

    def test_policy_loss_reaches_base_and_policy_tower(self):
        loss = self.out["policy"].pow(2).sum()
        self.assertTrue(_reached(_grads(self.net, loss, S1_PREFIXES)))
        loss = self.out["policy"].pow(2).sum()
        self.assertTrue(_reached(_grads(self.net, loss, ("fusion.",))))
        loss = self.out["policy"].pow(2).sum()
        self.assertFalse(_reached(_grads(self.net, loss, VALUE_TOWER_PREFIXES + ("points_head.",))))


class PhaseTwo(unittest.TestCase):
    FROZEN = BASE_PREFIXES + POLICY_TOWER_PREFIXES

    def test_step_keeps_base_and_policy_bit_identical(self):
        net = _towers("leaf")
        n_train, n_frozen = net.freeze_base_and_policy()
        self.assertGreater(n_train, 0)
        self.assertGreater(n_frozen, 0)
        net.train()
        for m in net.frozen_modules():
            self.assertFalse(m.training)
            for sub in m.modules():
                self.assertFalse(sub.training)
        self.assertTrue(net.value_fusion.training)
        before = {k: v.detach().clone() for k, v in net.state_dict().items()}
        params = [p for p in net.parameters() if p.requires_grad]
        self.assertTrue(all(n.startswith(VALUE_TOWER_PREFIXES)
                            for n, p in net.named_parameters() if p.requires_grad))
        opt = torch.optim.Adam(params, lr=1e-2)
        planes, flat = _inputs(net, b=8)
        out = named_outputs(net, net(planes, flat))
        loss = out["value"].pow(2).sum() + out["margin_logits"].pow(2).sum()
        opt.zero_grad()
        loss.backward()
        opt.step()
        after = net.state_dict()
        frozen_keys = [k for k in before if k.startswith(self.FROZEN)]
        self.assertIn("flat_branch.1.running_mean", frozen_keys)
        self.assertIn("fusion.1.running_mean", frozen_keys)
        for k in frozen_keys:
            self.assertTrue(torch.equal(before[k], after[k]), k)
        self.assertFalse(torch.equal(before["value_fusion.0.weight"], after["value_fusion.0.weight"]))
        # BatchNorm im Wert-Turm laeuft im train-Modus mit (Statistik wird neu geschaetzt).
        self.assertFalse(torch.equal(before["value_fusion.1.running_mean"],
                                     after["value_fusion.1.running_mean"]))

    def test_eval_after_freeze_switches_everything_off(self):
        net = _towers()
        net.freeze_base_and_policy()
        net.eval()
        self.assertFalse(any(m.training for m in net.modules()))
        net.train()
        self.assertFalse(net.fusion.training)
        self.assertTrue(net.value_head.training)


class Checkpoint(unittest.TestCase):
    def test_round_trip_builds_towers_class(self):
        net = _towers("leaf").eval()
        ckpt = {"model_state": net.state_dict(), "hidden_size": HIDDEN, "entity_architecture": "towers"}
        model, encoder = build_model_from_checkpoint(ckpt)
        self.assertIsInstance(model, MosaicEntityTowersNet)
        self.assertEqual(encoder, "2d")
        missing = set(net.state_dict()) - set(model.state_dict())
        self.assertEqual(missing, set())
        model.eval()
        planes, flat = _inputs(net)
        with torch.no_grad():
            a = named_outputs(net, net(planes, flat))
            b = named_outputs(model, model(planes, flat))
        for k in a:
            self.assertTrue(torch.equal(a[k], b[k]), k)

    def test_field_against_marker(self):
        towers_state = _towers().state_dict()
        joint_state = _joint().state_dict()
        self.assertEqual(entity_architecture_from_checkpoint({"model_state": towers_state}), "towers")
        self.assertEqual(entity_architecture_from_checkpoint({"model_state": joint_state}), "joint")
        with self.assertRaises(ValueError):
            entity_architecture_from_checkpoint({"model_state": joint_state, "entity_architecture": "towers"})
        with self.assertRaises(ValueError):
            entity_architecture_from_checkpoint({"model_state": towers_state, "entity_architecture": "joint"})
        with self.assertRaises(ValueError):
            entity_architecture_from_checkpoint({"model_state": towers_state, "entity_architecture": "x"})


class Export(unittest.TestCase):
    def _wrapper(self):
        from export_towers_onnx import EXPORT_PREFIX, TowersExportWrapper
        return EXPORT_PREFIX, TowersExportWrapper(_towers("leaf").eval()).eval()

    def test_output_names_without_opp_points(self):
        _prefix, w = self._wrapper()
        names = w.output_names()
        self.assertEqual(names[:3], ["policy", "value", "points"])
        self.assertNotIn("opp_points", names)
        self.assertNotIn("moon", names)
        for n in ("margin_logits", "value_p", "value_eu", "margin_round_logits"):
            self.assertIn(n, names)

    def test_parameter_names_carry_prefix(self):
        prefix, w = self._wrapper()
        keys = list(w.state_dict())
        self.assertTrue(keys)
        self.assertTrue(all(k.startswith(prefix + ".") for k in keys))
        self.assertNotIn("conv.pos", keys)
        self.assertIn(prefix + ".conv.pos", keys)

    def test_wrapper_rejects_joint_net(self):
        from export_towers_onnx import TowersExportWrapper
        with self.assertRaises(TypeError):
            TowersExportWrapper(_joint())

    def test_onnx_initializers_without_conv_pos(self):
        try:
            import onnx
        except ImportError:
            self.skipTest("onnx nicht installiert")
        prefix, w = self._wrapper()
        net = w.net
        planes = torch.zeros(1, net.planes_channels, 6, 6)
        flat = torch.zeros(1, net.input_size)
        names = w.output_names()
        with tempfile.TemporaryDirectory() as d:
            path = str(Path(d) / "towers.onnx")
            torch.onnx.export(w, (planes, flat), path, input_names=["planes", "state"],
                              output_names=names, opset_version=13, dynamo=False)
            model = onnx.load(path)
        inits = {t.name for t in model.graph.initializer}
        self.assertNotIn("conv.pos", inits)
        self.assertEqual([o.name for o in model.graph.output], names)


class ConfigError(unittest.TestCase):
    def _err(self, **kw):
        import train
        base = dict(entity_architecture="towers", towers_phase=1, model_encoder="entity",
                    load_version="g1-b58", opp_points_head=False, moon_head=False, policy_weight=1.0,
                    value_weight=0.0, points_weight=0.5, weight_average="none")
        base.update(kw)
        return train.towers_config_error(**base)

    def test_valid_phases(self):
        self.assertIsNone(self._err())
        self.assertIsNone(self._err(towers_phase=2, policy_weight=0.0, points_weight=0.0, value_weight=0.2))
        self.assertIsNone(self._err(entity_architecture="joint", towers_phase=None))

    def test_rejections(self):
        cases = [dict(entity_architecture="split"),
                 dict(entity_architecture="joint"),
                 dict(model_encoder="2d"),
                 dict(towers_phase=None),
                 dict(towers_phase=3),
                 dict(moon_head=True),
                 dict(towers_phase=2, load_version=None, policy_weight=0.0, points_weight=0.0, value_weight=0.2),
                 dict(towers_phase=2, policy_weight=1.0, points_weight=0.0, value_weight=0.2),
                 dict(towers_phase=2, policy_weight=0.0, points_weight=0.5, value_weight=0.2),
                 dict(towers_phase=2, policy_weight=0.0, points_weight=0.0, value_weight=0.0),
                 dict(towers_phase=2, policy_weight=0.0, points_weight=0.0, value_weight=0.2,
                      weight_average="swa")]
        for kw in cases:
            self.assertIsNotNone(self._err(**kw), kw)

    def test_value_width_and_init(self):
        p2 = dict(towers_phase=2, policy_weight=0.0, points_weight=0.0, value_weight=0.2)
        self.assertIsNone(self._err(**p2, towers_value_width=NARROW, towers_value_init="cold"))
        self.assertIsNone(self._err(**p2, towers_value_init="cold"))
        # Kopie mit gesetzter Breite: die Breite gegen den Checkpoint prueft erst der Ladeweg.
        self.assertIsNone(self._err(**p2, towers_value_width=NARROW))
        self.assertIsNone(self._err(towers_value_width=NARROW))  # Phase 1 ohne Kaltstart
        cases = [dict(towers_value_init="cold"),                       # cold nur Phase 2
                 dict(**p2, towers_value_init="warm"),
                 dict(**p2, towers_value_width=0, towers_value_init="cold"),
                 dict(**p2, towers_value_width=8.0, towers_value_init="cold"),
                 dict(entity_architecture="joint", towers_phase=None, towers_value_width=NARROW),
                 dict(entity_architecture="joint", towers_phase=None, towers_value_init="cold")]
        for kw in cases:
            self.assertIsNotNone(self._err(**kw), kw)


# ------------------------------------------------------------------ par.5b: Breite und Kaltstart
NARROW = 8
K_BINS = 11  # SMALL: margin_k_min -5 .. margin_k_max 5


def _towers_w(width, round_blocks="none", seed=7):
    torch.manual_seed(seed)
    return MosaicEntityTowersNet(margin_round_blocks=round_blocks, value_width=width, **SMALL)


def _phase1_state():
    """Ein Phase-1-Stand: Tuerme-Netz der Breite hidden_size, BatchNorm-Laufstatistik nicht trivial
    (damit eine nicht geladene oder neu gestartete Statistik auffaellt)."""
    net = _towers()
    g = torch.Generator().manual_seed(13)
    for m in net.modules():
        if isinstance(m, torch.nn.BatchNorm1d):
            m.running_mean.copy_(torch.randn(m.running_mean.shape, generator=g) * 0.3)
            m.running_var.copy_(torch.rand(m.running_var.shape, generator=g) + 0.5)
    return {k: v.detach().clone() for k, v in net.state_dict().items()}


def _cold(p1_state, width, seed=99):
    torch.manual_seed(seed)  # Lauf-Seed (train.py setzt ihn vor dem Netz-Bau)
    model = MosaicEntityTowersNet(value_width=width, **SMALL)
    report = load_towers_value_cold(model, p1_state)
    return model, report


class ValueWidth(unittest.TestCase):
    def test_default_equals_explicit_hidden_width(self):
        a = _towers("leaf").state_dict()
        b = _towers_w(HIDDEN, "leaf").state_dict()
        self.assertEqual(list(a), list(b))
        for k in a:
            self.assertTrue(torch.equal(a[k], b[k]), k)

    def test_narrow_builds_and_runs(self):
        for rb in ("none", "leaf", "feed"):
            ref = _towers_w(None, rb).eval()
            net = _towers_w(NARROW, rb).eval()
            self.assertEqual(net.value_width, NARROW)
            self.assertEqual(net.value_fusion[0].out_features, NARROW)
            self.assertEqual(tuple(net.value_fusion[3].weight.shape), (NARROW, NARROW))
            want_in = NARROW + (MARGIN_ROUND_BLOCKS * K_BINS if rb == "feed" else 0)
            self.assertEqual(net.value_head[0].in_features, want_in, rb)
            self.assertEqual(net._round_block_dims[0], NARROW)
            if rb != "none":
                for blk in net.margin_round_heads:
                    self.assertEqual(blk[0].in_features, NARROW, rb)
            # Gleiche Schluessel wie der Bestand, nur andere Formen; Policy-Turm unveraendert breit.
            self.assertEqual(set(net.state_dict()), set(ref.state_dict()), rb)
            self.assertEqual(net.fusion[0].out_features, HIDDEN)
            planes, flat = _inputs(net)
            with torch.no_grad():
                a = named_outputs(ref, ref(planes, flat))
                b = named_outputs(net, net(planes, flat))
            self.assertEqual(list(a), list(b), rb)
            for k in a:
                self.assertEqual(tuple(a[k].shape), tuple(b[k].shape), f"{rb}/{k}")
                self.assertTrue(bool(torch.isfinite(b[k]).all()), f"{rb}/{k}")

    def test_rejects_zero_width(self):
        with self.assertRaises(ValueError):
            MosaicEntityTowersNet(value_width=0, **SMALL)

    def test_every_parameter_has_a_part(self):
        parts = BASE_PREFIXES + POLICY_TOWER_PREFIXES + VALUE_TOWER_PREFIXES
        orphans = [n for n, _ in _towers_w(NARROW, "leaf").named_parameters() if not n.startswith(parts)]
        self.assertEqual(orphans, [])


class ValueWidthCheckpoint(unittest.TestCase):
    def _ckpt(self, net, field=True):
        ckpt = {"model_state": {k: v.detach().clone() for k, v in net.state_dict().items()},
                "hidden_size": HIDDEN, "entity_architecture": "towers"}
        if field:
            ckpt["towers_value_width"] = int(net.value_width)
        return ckpt

    def test_round_trip_keeps_width(self):
        net = _towers_w(NARROW, "leaf").eval()
        for field in (True, False):  # ohne Feld: aus den Gewichten (Bestand vor dem Knopf)
            model, _enc = build_model_from_checkpoint(self._ckpt(net, field))
            self.assertIsInstance(model, MosaicEntityTowersNet)
            self.assertEqual(model.value_width, NARROW)
            self.assertEqual(set(model.state_dict()), set(net.state_dict()))
            model.eval()
            planes, flat = _inputs(net)
            with torch.no_grad():
                a = named_outputs(net, net(planes, flat))
                b = named_outputs(model, model(planes, flat))
            for k in a:
                self.assertTrue(torch.equal(a[k], b[k]), k)

    def test_field_against_weights(self):
        ckpt = self._ckpt(_towers_w(NARROW))
        self.assertEqual(towers_value_width_from_checkpoint(ckpt), NARROW)
        ckpt["towers_value_width"] = HIDDEN
        with self.assertRaises(ValueError):
            towers_value_width_from_checkpoint(ckpt)
        with self.assertRaises(ValueError):
            build_model_from_checkpoint(ckpt)

    def test_export_reads_width(self):
        from export_towers_onnx import TowersExportWrapper, build_towers_model
        model, _hp = build_towers_model(self._ckpt(_towers_w(NARROW, "leaf")), "test_narrow")
        self.assertEqual(model.value_width, NARROW)
        w = TowersExportWrapper(model).eval()
        planes, flat = _inputs(model, b=2)
        with torch.no_grad():
            out = w(planes, flat)
        self.assertEqual(len(out), len(w.output_names()))

    def test_a1_probe_reads_width(self):
        from round_block_probe import build_probe_model, main_head_parameter_names
        model, report = build_probe_model(self._ckpt(_towers_w(NARROW)), seed=1)
        self.assertEqual(model.value_width, NARROW)
        self.assertEqual(model._round_block_dims[0], NARROW)
        for blk in model.margin_round_heads:
            self.assertEqual(blk[0].in_features, NARROW)
        self.assertTrue(main_head_parameter_names(model))
        self.assertTrue(all(k.startswith("margin_round_heads.") or k == "margin_round_mode"
                            for k in report["missing_keys"]), report["missing_keys"])


class ColdStart(unittest.TestCase):
    def setUp(self):
        self.p1 = _phase1_state()

    def test_s1_s2_bit_identical_s3_new(self):
        for width in (HIDDEN, NARROW):  # HIDDEN = Arm g2-b36 (512 kalt), NARROW = g2-b37/b38
            model, report = _cold(self.p1, width)
            sd = model.state_dict()
            kept = [k for k in self.p1 if not k.startswith(VALUE_TOWER_PREFIXES)]
            self.assertIn("flat_branch.1.running_mean", kept)
            self.assertIn("fusion.1.running_mean", kept)
            self.assertIn("points_head.0.weight", kept)
            for k in kept:
                self.assertTrue(torch.equal(sd[k], self.p1[k]), f"{width}/{k}")
            self.assertTrue(report["fresh"])
            self.assertTrue(all(k.startswith(VALUE_TOWER_PREFIXES) for k in report["fresh"]), report["fresh"])
            for k in ("value_fusion.0.weight", "value_fusion.1.running_mean", "value_head.0.weight"):
                self.assertIn(k, report["fresh"], f"{width}/{k}")
                self.assertFalse(sd[k].shape == self.p1[k].shape and torch.equal(sd[k], self.p1[k]),
                                 f"{width}/{k}: S3 gleich dem Phase-1-Stand")
            self.assertEqual(model.value_width, width)

    def test_cold_start_is_seeded(self):
        a, _ = _cold(self.p1, NARROW, seed=5)
        b, _ = _cold(self.p1, NARROW, seed=5)
        c, _ = _cold(self.p1, NARROW, seed=6)
        sa, sb, sc = a.state_dict(), b.state_dict(), c.state_dict()
        self.assertTrue(all(torch.equal(sa[k], sb[k]) for k in sa))
        self.assertFalse(torch.equal(sa["value_fusion.0.weight"], sc["value_fusion.0.weight"]))

    def test_copy_with_other_width_aborts(self):
        self.assertIsNotNone(towers_value_init_error("copy", HIDDEN, NARROW))
        self.assertIsNone(towers_value_init_error("cold", HIDDEN, NARROW))
        self.assertIsNone(towers_value_init_error("copy", HIDDEN, HIDDEN))
        self.assertIsNotNone(towers_value_init_error("warm", HIDDEN, HIDDEN))
        # Die Kopie selbst scheiterte an den Formen der Wert-Fusion.
        with self.assertRaises(RuntimeError):
            _towers_w(NARROW).load_state_dict(self.p1, strict=True)

    def test_cold_needs_towers_state_and_complete_base(self):
        model = _towers_w(NARROW)
        with self.assertRaises(ValueError):
            load_towers_value_cold(model, _joint().state_dict())
        no_points = {k: v for k, v in self.p1.items() if not k.startswith("points_head.")}
        with self.assertRaises(ValueError):
            load_towers_value_cold(_towers_w(NARROW), no_points)

    def test_phase2_step_with_narrow_tower_keeps_base_and_policy(self):
        model, _ = _cold(self.p1, NARROW)
        model.freeze_base_and_policy()
        model.train()
        before = {k: v.detach().clone() for k, v in model.state_dict().items()}
        opt = torch.optim.Adam([p for p in model.parameters() if p.requires_grad], lr=1e-2)
        planes, flat = _inputs(model, b=8)
        out = named_outputs(model, model(planes, flat))
        loss = out["value"].pow(2).sum() + out["margin_logits"].pow(2).sum()
        opt.zero_grad()
        loss.backward()
        opt.step()
        after = model.state_dict()
        frozen = [k for k in before if k.startswith(FROZEN_IN_PHASE2_PREFIXES)]
        self.assertIn("fusion.1.running_mean", frozen)
        for k in frozen:
            self.assertTrue(torch.equal(before[k], after[k]), k)
            self.assertTrue(torch.equal(after[k], self.p1[k]), k)
        self.assertFalse(torch.equal(before["value_fusion.0.weight"], after["value_fusion.0.weight"]))


if __name__ == "__main__":
    unittest.main()
