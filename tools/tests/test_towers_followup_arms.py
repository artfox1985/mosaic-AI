"""Folgearme der Tuerme-Bauform (evaluations/PREREG_entity_shared_base_towers.md par.5b) auf einem
Mini-Netz, CPU, ohne Daten und ohne Training.

Geprueft:
1. g2-b11, Knopf `value_head_hidden` (train.py --towers-value-head-hidden): Default (None) und
   explizit 64 bauen bitgleich zum Bestand; 32 baut nur den Wert-HAUPTkopf neu (points-Kopf und
   Rundenbloecke bleiben 64), alle anderen Module beim selben Seed bitgleich zu g2-b36 (Paarung);
   Checkpoint-Rundweg, Export und Kaltstart lesen die Breite aus den Gewichten; train.py verlangt
   --towers-value-init cold.
2. g2-b39, `opp_points_head=True` am Tuerme-Netz: Default False bitgleich; mit Kopf alle anderen
   Module beim selben Seed bitgleich zu g2-b35; Gradient des Gegnerpunkte-Verlusts erreicht S1 und
   keinen Turm; Phase 2 friert ihn mit ein; Kaltstart und Ladeweg verlangen ihn aus dem Phase-1-
   Stand; Warmstart aus einem gemeinsamen Netz startet ihn neu; der Export laesst ihn weg und
   rechnet sonst dasselbe.
3. g2-b12: points-Gewicht 0 in Phase 1 laesst den points-Kopf unberuehrt (kein Gradient, Adam
   ueberspringt ihn), der Kopf steht trotzdem im Checkpoint, Phase 2 laedt ihn.
4. Selbstregelnde Gewichte in Tuerme-Phase 1 (Kendall, ohne Wert-s): role_weights_error gibt nur
   diesen Fall frei (Bestand unveraendert), der erste Schritt gleicht den Handgewichten, s lernt,
   der Wert-Turm bekommt keinen Gradienten.

Aufruf: python -X utf8 -m unittest tools.tests.test_towers_followup_arms
"""
from __future__ import annotations

import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO / "tools"))
sys.path.append(str(REPO / "tools" / "tests"))  # Batch-Hilfen aus test_margin_dist_head

import torch  # noqa: E402

import test_margin_dist_head as margin_tests  # noqa: E402
from config import INPUT_SIZE  # noqa: E402
from neural_net import MosaicEntityNet, build_model_from_checkpoint, named_outputs  # noqa: E402
from entity_towers_net import (BASE_PREFIXES, FROZEN_IN_PHASE2_PREFIXES,  # noqa: E402
                               POLICY_TOWER_PREFIXES, VALUE_TOWER_PREFIXES, MosaicEntityTowersNet,
                               load_towers_from_joint, load_towers_value_cold,
                               towers_opp_head_load_error, towers_state_without_training_only_heads,
                               towers_value_head_hidden_from_state)

HIDDEN = 16
SMALL = dict(input_size=INPUT_SIZE, hidden_size=HIDDEN, d_model=8, entity_layers=1, entity_heads=2,
             value_head_variant="margin", margin_k_min=-5, margin_k_max=5, margin_target="rest",
             margin_leaf_mode="p")
HEAD_NARROW = 32  # g2-b11: 32 statt 64
S1_PREFIXES = ("conv.", "flat_branch.")


def _net(seed=7, **kw):
    torch.manual_seed(seed)
    return MosaicEntityTowersNet(**dict(SMALL, **kw))


def _inputs(net, b=6, seed=11):
    g = torch.Generator().manual_seed(seed)
    planes = torch.rand(b, net.planes_channels, 6, 6, generator=g)
    flat = torch.rand(b, INPUT_SIZE, generator=g) * 0.5
    return planes, flat


def _states_equal(a: dict, b: dict, keys=None) -> bool:
    keys = list(a) if keys is None else keys
    return all(torch.equal(a[k], b[k]) for k in keys)


def _phase1_state(**kw):
    """Phase-1-Stand mit nicht trivialer BatchNorm-Statistik."""
    net = _net(**kw)
    g = torch.Generator().manual_seed(13)
    for m in net.modules():
        if isinstance(m, torch.nn.BatchNorm1d):
            m.running_mean.copy_(torch.randn(m.running_mean.shape, generator=g) * 0.3)
            m.running_var.copy_(torch.rand(m.running_var.shape, generator=g) + 0.5)
    return {k: v.detach().clone() for k, v in net.state_dict().items()}


def _ckpt(net):
    return {"model_state": {k: v.detach().clone() for k, v in net.state_dict().items()},
            "hidden_size": HIDDEN, "entity_architecture": "towers",
            "towers_value_width": int(net.value_width)}


def _config_error(**kw):
    import train
    base = dict(entity_architecture="towers", towers_phase=2, model_encoder="entity",
                load_version="g2-b35s1_p1_ep7", opp_points_head=False, moon_head=False,
                policy_weight=0.0, value_weight=0.2, points_weight=0.0, weight_average="none")
    base.update(kw)
    return train.towers_config_error(**base)


# ------------------------------------------------------------------ 1. g2-b11
class ValueHeadHidden(unittest.TestCase):
    def test_default_and_explicit_64_are_bit_identical_to_existing_build(self):
        for rb in ("none", "leaf", "feed"):
            ref = _net(margin_round_blocks=rb).state_dict()
            for kw in (dict(value_head_hidden=None), dict(value_head_hidden=64)):
                got = _net(margin_round_blocks=rb, **kw).state_dict()
                self.assertEqual(list(ref), list(got), (rb, kw))
                self.assertTrue(_states_equal(ref, got), (rb, kw))

    def test_narrow_head_rebuilds_only_the_main_value_head(self):
        for rb in ("none", "leaf", "feed"):
            ref = _net(margin_round_blocks=rb, value_width=HIDDEN)   # g2-b36-Bauform
            net = _net(margin_round_blocks=rb, value_width=HIDDEN, value_head_hidden=HEAD_NARROW)
            self.assertEqual(net.value_head_hidden, HEAD_NARROW)
            self.assertEqual(net.value_head[0].out_features, HEAD_NARROW)
            self.assertEqual(net.value_head[2].in_features, HEAD_NARROW)
            self.assertEqual(net.value_head[0].in_features, ref.value_head[0].in_features, rb)
            self.assertEqual(net.value_head[2].out_features, ref.value_head[2].out_features, rb)
            # points-Kopf und Rundenbloecke bleiben bei value_hidden = 64.
            self.assertEqual(net.points_head[0].out_features, 64)
            self.assertEqual(net._round_block_dims, (HIDDEN, 64))
            if rb != "none":
                for blk in net.margin_round_heads:
                    self.assertEqual(blk[0].out_features, 64, rb)
            # Paarung mit g2-b36: alles ausser value_head beim selben Seed bitgleich.
            a, b = ref.state_dict(), net.state_dict()
            self.assertEqual(set(a), set(b))
            others = [k for k in a if not k.startswith("value_head.")]
            self.assertTrue(_states_equal(a, b, others), rb)
            planes, flat = _inputs(net)
            net.eval()
            ref.eval()
            with torch.no_grad():
                oa = named_outputs(ref, ref(planes, flat))
                ob = named_outputs(net, net(planes, flat))
            self.assertEqual(list(oa), list(ob))
            for k in oa:
                self.assertEqual(tuple(oa[k].shape), tuple(ob[k].shape), k)
            self.assertTrue(torch.equal(oa["policy"], ob["policy"]))
            self.assertTrue(torch.equal(oa["points"], ob["points"]))

    def test_tanh_and_wdl_variants(self):
        for variant, out in (("tanh", 1), ("wdl", 2)):
            kw = dict(SMALL, value_head_variant=variant)
            for k in ("margin_k_min", "margin_k_max", "margin_target", "margin_leaf_mode"):
                kw.pop(k)
            torch.manual_seed(1)
            net = MosaicEntityTowersNet(value_head_hidden=HEAD_NARROW, **kw)
            self.assertEqual(net.value_head[2].out_features, out)
            self.assertEqual(isinstance(net.value_head[-1], torch.nn.Tanh), variant == "tanh")

    def test_rejects_zero(self):
        with self.assertRaises(ValueError):
            _net(value_head_hidden=0)

    def test_checkpoint_round_trip_export_and_cold_load(self):
        from export_towers_onnx import TowersExportWrapper, build_towers_model
        net = _net(value_head_hidden=HEAD_NARROW).eval()
        self.assertEqual(towers_value_head_hidden_from_state(net.state_dict()), HEAD_NARROW)
        self.assertEqual(towers_value_head_hidden_from_state(_net().state_dict()), 64)
        model, _enc = build_model_from_checkpoint(_ckpt(net))
        self.assertEqual(model.value_head_hidden, HEAD_NARROW)
        model.eval()
        planes, flat = _inputs(net)
        with torch.no_grad():
            a = named_outputs(net, net(planes, flat))
            b = named_outputs(model, model(planes, flat))
        for k in a:
            self.assertTrue(torch.equal(a[k], b[k]), k)
        exported, _hp = build_towers_model(_ckpt(net), "test_b11")
        self.assertEqual(exported.value_head_hidden, HEAD_NARROW)
        with torch.no_grad():
            out = TowersExportWrapper(exported).eval()(planes, flat)
        self.assertTrue(torch.equal(out[1], a["value"]))
        # Kaltstart (Phase 2) auf einem Bestands-Phase-1-Stand: S1, S2, points aus dem Stand.
        p1 = _phase1_state()
        torch.manual_seed(99)
        cold = MosaicEntityTowersNet(value_head_hidden=HEAD_NARROW, **SMALL)
        report = load_towers_value_cold(cold, p1)
        self.assertIn("value_head.0.weight", report["fresh"])
        sd = cold.state_dict()
        kept = [k for k in p1 if not k.startswith(VALUE_TOWER_PREFIXES)]
        self.assertIn("points_head.0.weight", kept)
        self.assertTrue(_states_equal(sd, p1, kept))

    def test_config_error(self):
        cold = dict(towers_value_init="cold")
        self.assertIsNone(_config_error(towers_value_head_hidden=HEAD_NARROW, **cold))
        self.assertIsNone(_config_error(towers_value_head_hidden=None))  # Bestand
        for kw in (dict(towers_value_head_hidden=HEAD_NARROW),                 # copy
                   dict(towers_value_head_hidden=0, **cold),
                   dict(towers_value_head_hidden=32.0, **cold),
                   dict(entity_architecture="joint", towers_phase=None, towers_value_head_hidden=32)):
            self.assertIsNotNone(_config_error(**kw), kw)


# ------------------------------------------------------------------ 2. g2-b39
class OppPointsHead(unittest.TestCase):
    def test_default_false_is_bit_identical(self):
        a = _net(margin_round_blocks="leaf").state_dict()
        b = _net(margin_round_blocks="leaf", opp_points_head=False).state_dict()
        self.assertEqual(list(a), list(b))
        self.assertTrue(_states_equal(a, b))
        self.assertFalse(any(k.startswith("opp_points_head.") for k in a))
        self.assertNotIn("opp_points", _net().output_names())

    def test_head_on_base_all_other_modules_paired(self):
        ref = _net(margin_round_blocks="leaf")
        net = _net(margin_round_blocks="leaf", opp_points_head=True)
        a, b = ref.state_dict(), net.state_dict()
        added = sorted(set(b) - set(a))
        self.assertTrue(added)
        self.assertTrue(all(k.startswith("opp_points_head.") for k in added), added)
        self.assertTrue(_states_equal(a, b, list(a)))
        self.assertEqual(net.opp_points_head[0].in_features, net.base_width)
        self.assertEqual(len(net.points_head), len(net.opp_points_head))  # Bauform wie skalar points
        self.assertIn("opp_points", net.output_names())
        orphans = [n for n, _ in net.named_parameters()
                   if not n.startswith(BASE_PREFIXES + POLICY_TOWER_PREFIXES + VALUE_TOWER_PREFIXES)]
        self.assertEqual(orphans, [])

    def test_gradient_reaches_base_only(self):
        net = _net(margin_round_blocks="leaf", opp_points_head=True).train()
        planes, flat = _inputs(net, b=8)
        out = named_outputs(net, net(planes, flat))
        loss = out["opp_points"].pow(2).sum()
        named = list(net.named_parameters())
        grads = dict(zip([n for n, _ in named],
                         torch.autograd.grad(loss, [p for _, p in named], allow_unused=True)))

        def reached(prefixes):
            return any(g is not None and bool(g.abs().sum() > 0)
                       for n, g in grads.items() if n.startswith(prefixes))
        self.assertTrue(reached(S1_PREFIXES))
        self.assertTrue(reached(("opp_points_head.",)))
        self.assertFalse(reached(POLICY_TOWER_PREFIXES + VALUE_TOWER_PREFIXES + ("points_head.",)))

    def test_phase2_freezes_the_head(self):
        net = _net(opp_points_head=True)
        net.freeze_base_and_policy()
        net.train()
        self.assertFalse(net.opp_points_head.training)
        self.assertFalse(any(p.requires_grad for p in net.opp_points_head.parameters()))
        before = {k: v.detach().clone() for k, v in net.state_dict().items()}
        opt = torch.optim.Adam([p for p in net.parameters() if p.requires_grad], lr=1e-2)
        planes, flat = _inputs(net, b=8)
        out = named_outputs(net, net(planes, flat))
        loss = out["value"].pow(2).sum() + out["margin_logits"].pow(2).sum()
        opt.zero_grad()
        loss.backward()
        opt.step()
        after = net.state_dict()
        frozen = [k for k in before if k.startswith(FROZEN_IN_PHASE2_PREFIXES)]
        self.assertIn("opp_points_head.0.weight", frozen)
        self.assertTrue(_states_equal(before, after, frozen))

    def test_cold_load_requires_head_from_phase1(self):
        p1 = _phase1_state(opp_points_head=True)
        torch.manual_seed(5)
        model = MosaicEntityTowersNet(opp_points_head=True, **SMALL)
        load_towers_value_cold(model, p1)
        self.assertTrue(torch.equal(model.state_dict()["opp_points_head.0.weight"],
                                    p1["opp_points_head.0.weight"]))
        no_opp = {k: v for k, v in p1.items() if not k.startswith("opp_points_head.")}
        with self.assertRaises(ValueError):
            load_towers_value_cold(MosaicEntityTowersNet(opp_points_head=True, **SMALL), no_opp)

    def test_load_error_both_directions(self):
        with_opp = _net(opp_points_head=True).state_dict()
        without = _net().state_dict()
        self.assertIsNone(towers_opp_head_load_error(without, False))  # Bestand
        self.assertIsNone(towers_opp_head_load_error(with_opp, True))
        self.assertIsNotNone(towers_opp_head_load_error(with_opp, False))
        self.assertIsNotNone(towers_opp_head_load_error(without, True))

    def test_warmstart_from_joint_starts_head_fresh(self):
        torch.manual_seed(3)
        joint = MosaicEntityNet(opp_points_head=True, **SMALL).eval()
        towers = _net(opp_points_head=True)
        report = load_towers_from_joint(towers, joint.state_dict())
        self.assertTrue(any(k.startswith("opp_points_head.") for k in report["fresh"]))
        self.assertTrue(all(k.startswith(("points_head.", "opp_points_head.")) or k == "towers_marker"
                            for k in report["fresh"]), report["fresh"])

    def test_checkpoint_round_trip_and_export_without_head(self):
        from export_towers_onnx import TowersExportWrapper, build_towers_model
        net = _net(margin_round_blocks="leaf", opp_points_head=True).eval()
        model, _enc = build_model_from_checkpoint(_ckpt(net))
        self.assertTrue(model.has_opp_points_head)
        model.eval()
        planes, flat = _inputs(net)
        with torch.no_grad():
            a = named_outputs(net, net(planes, flat))
            b = named_outputs(model, model(planes, flat))
        for k in a:
            self.assertTrue(torch.equal(a[k], b[k]), k)
        exported, _hp = build_towers_model(_ckpt(net), "test_b39")
        self.assertFalse(exported.has_opp_points_head)
        self.assertFalse(any(k.startswith("opp_points_head.") for k in exported.state_dict()))
        wrapper = TowersExportWrapper(exported).eval()
        names = wrapper.output_names()
        self.assertNotIn("opp_points", names)
        self.assertEqual(names, [n for n in a if n != "opp_points"])
        with torch.no_grad():
            out = dict(zip(names, wrapper(planes, flat)))
        for k in names:
            self.assertTrue(torch.equal(out[k], a[k]), k)
        state, dropped = towers_state_without_training_only_heads(_net().state_dict())
        self.assertEqual(dropped, [])

    def test_config_error(self):
        self.assertIsNone(_config_error(opp_points_head=True))                 # Phase 2, Gewicht folgt points = 0
        self.assertIsNone(_config_error(opp_points_head=True, opp_points_weight=0.0))
        self.assertIsNotNone(_config_error(opp_points_head=True, opp_points_weight=0.5))
        self.assertIsNone(_config_error(opp_points_head=True, towers_phase=1, policy_weight=1.0,
                                        value_weight=0.0, points_weight=0.5, load_version="g1-b58"))


# ------------------------------------------------------------------ 3./4. Training
class _EpochRun:
    """Ein echter `_train_one_epoch`-Durchgang mit einem Tuerme-Netz (Batch-Hilfen aus
    test_margin_dist_head.LossWeighting)."""

    K_MIN, K_MAX = -5, 5
    B = 24
    _batch = margin_tests.LossWeighting._batch
    _dataset = staticmethod(margin_tests.LossWeighting._dataset)

    def _setup(self, role=None, loss_weights=None, points_weight=0.5):
        import train
        return train.LossSetup(
            destretch_a=0.0051, destretch_b=1.9269, wdl_bootstrap_destretch=False,
            wdl_hard_only=False, wdl_label_smooth=0.0, ranking_loss_weight=0.0,
            exclude_round5=False, value_weight=0.0, points_weight=points_weight,
            moon_loss_weight=1.0, surprise_alpha=0.0, surprise_confidence_min=0.0,
            mse_loss=torch.nn.MSELoss(), margin_dist=(self.K_MIN, self.K_MAX, True),
            loss_weights=loss_weights, role_weights=role)

    def _run(self, setup, opp=False, batches=None, opt_cls=torch.optim.Adam, lr=1e-3, lw=None):
        import train
        net = _net(seed=11, opp_points_head=opp).train()
        before = {k: v.detach().clone() for k, v in net.state_dict().items()}
        if lw is not None:
            opt = opt_cls([{"params": list(net.parameters())},
                           {"params": lw.parameters(), "weight_decay": 0.0}], lr=lr)
        else:
            opt = opt_cls(net.parameters(), lr=lr)
        batches = batches or [self._batch(1)]
        out = train._train_one_epoch(net, batches, self._dataset(), opt, "cpu", "2d", len(batches), 0,
                                     setup)
        return net, before, out


class PointsWeightZero(_EpochRun, unittest.TestCase):
    """g2-b12: Rollengewichte policy 1, value 0, points 0 (Klasse phase1_b12)."""

    def test_points_head_untouched_and_kept_in_checkpoint(self):
        import train
        role = train.RoleWeights(policy=1.0, value=0.0, points=0.0, opp_points=0.0)
        net, before, out = self._run(self._setup(role=role, points_weight=0.0))
        after = net.state_dict()
        pts = [k for k in before if k.startswith("points_head.")]
        self.assertTrue(pts)
        self.assertTrue(_states_equal(before, after, pts))
        self.assertTrue(all(p.grad is None for n, p in net.named_parameters() if n.startswith("points_head.")))
        self.assertFalse(torch.equal(before["fusion.0.weight"], after["fusion.0.weight"]))
        self.assertGreater(out["t_pointsloss"], 0.0)  # weiter gemessen
        # Phase 2 (Kaltstart wie g2-b36, Kopie wie phase2_row): der points-Kopf kommt aus dem Stand.
        p1 = {k: v.detach().clone() for k, v in after.items()}
        torch.manual_seed(3)
        cold = MosaicEntityTowersNet(**SMALL)
        load_towers_value_cold(cold, p1)
        self.assertTrue(torch.equal(cold.state_dict()["points_head.0.weight"], p1["points_head.0.weight"]))
        copy = MosaicEntityTowersNet(**SMALL)
        copy.load_state_dict(p1, strict=True)


class TowersSelfWeighting(_EpochRun, unittest.TestCase):
    """Kendall in Tuerme-Phase 1 (Klassen phase1_b39, phase1_kendall)."""

    def test_role_weights_error_frees_only_towers_phase1(self):
        import train
        # Bestand ohne towers_phase: Wertgewicht 0 unter Kendall bleibt gesperrt.
        self.assertIsNotNone(train.role_weights_error(1.0, 0.0, 0.5, None, True, "uncertainty_heads", 0.0))
        self.assertIsNone(train.role_weights_error(1.0, 0.0, 0.5, None, True, "uncertainty_heads", 0.0,
                                                   towers_phase=1))
        self.assertIsNone(train.role_weights_error(1.0, 0.0, 0.5, None, False, "uncertainty_heads", 0.0,
                                                   towers_phase=1))
        for args, kw in (((1.0, 0.0, 0.5, None, True, "uncertainty_heads", 0.0), dict(towers_phase=2)),
                         ((1.0, 0.0, 0.5, None, True, "uncertainty_heads_rounds", 0.0), dict(towers_phase=1)),
                         ((1.0, 0.0, 0.5, 0.5, True, "uncertainty_heads", 0.0), dict(towers_phase=1)),
                         ((1.0, 0.0, 0.0, None, True, "uncertainty_heads", 0.0), dict(towers_phase=1)),
                         ((0.0, 0.2, 0.0, None, True, "uncertainty_heads", 0.0), dict(towers_phase=2))):
            self.assertIsNotNone(train.role_weights_error(*args, **kw), (args, kw))
        # fixed bleibt unberuehrt.
        self.assertIsNone(train.role_weights_error(1.0, 0.0, 0.5, None, True, "fixed", 0.0, towers_phase=1))

    def _lw(self, opp):
        from loss_weighting import UncertaintyLossWeights
        init = {"points": 0.5}
        if opp:
            init["opp_points"] = 0.5
        return UncertaintyLossWeights(init)

    def test_first_step_equals_hand_weights(self):
        """Start s = -ln 0,5: der erste SGD-Schritt gleicht dem mit Rollengewichten (1, 0, 0,5,
        0,5) bis auf float32-Rundung (Muster test_first_step_reproduces_hand_weights)."""
        import train
        sgd = dict(opt_cls=torch.optim.SGD, lr=0.1)
        for opp in (False, True):
            role = train.RoleWeights(policy=1.0, value=0.0, points=0.5, opp_points=0.5)
            ref, _, _ = self._run(self._setup(role=role), opp=opp, **sgd)
            lw = self._lw(opp)
            net, _, out = self._run(self._setup(role=role, loss_weights=lw), opp=opp, lw=lw, **sgd)
            self.assertTrue(torch.isfinite(torch.tensor(out["t_loss"])))
            for (k, a), b in zip(ref.state_dict().items(), net.state_dict().values()):
                if a.is_floating_point():
                    self.assertTrue(torch.allclose(a, b, rtol=0, atol=1e-6), f"opp={opp}: {k}")

    def test_s_learns_and_value_tower_gets_no_gradient(self):
        import train
        role = train.RoleWeights(policy=1.0, value=0.0, points=0.5, opp_points=0.5)
        lw = self._lw(True)
        start = lw.log_var.detach().clone()
        net, before, out = self._run(self._setup(role=role, loss_weights=lw), opp=True, lw=lw,
                                     batches=[self._batch(s) for s in range(3)])
        self.assertFalse(torch.equal(lw.log_var.detach(), start))
        self.assertEqual(set(lw.weights()), {"points", "opp_points"})
        value_params = [p for n, p in net.named_parameters() if n.startswith(VALUE_TOWER_PREFIXES)]
        self.assertTrue(value_params)
        self.assertTrue(all(p.grad is None for p in value_params))
        after = net.state_dict()
        self.assertTrue(torch.equal(before["value_fusion.0.weight"], after["value_fusion.0.weight"]))
        self.assertGreater(out["t_vloss"], 0.0)  # weiter gemessen

    def test_train_source(self):
        text = (REPO / "train.py").read_text(encoding="utf-8")
        # Bestandsweg (Wert-s vorhanden) unveraendert, Wert-s faellt nur bei Wertgewicht 0 weg.
        self.assertIn("                loss = (p_loss + _v_term + _lw.head_term(\"points\", points_loss)\n"
                      "                        + loss_setup.ranking_loss_weight * ranking_loss)", text)
        self.assertIn('        if _lw_init["value"] == 0.0:\n            del _lw_init["value"]', text)
        self.assertIn("towers_phase=(towers_phase if entity_architecture == ENTITY_ARCHITECTURE_TOWERS "
                      "else None))", text)


if __name__ == "__main__":
    unittest.main()
