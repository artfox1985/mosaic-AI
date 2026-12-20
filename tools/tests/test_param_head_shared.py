"""g3-b09 (evaluations/PREREG_entity_g3_window.md par.15): parametrischer Wert-HAUPTkopf (`logistic`)
am GEMEINSAMEN Entity-Netz mit warmem Rumpf. Mini-Netz, CPU, ohne Daten.

Geprueft: Kopf-Aufbau (Form, Summe der Wahrscheinlichkeiten 1, Start symmetrisch um 0), Default =
Bestand (bitgleich, auch der Zustand des globalen Zufallsgenerators), Rest des Netzes beim selben Seed
bitgleich zum freien Kopf, Warmstart (Rumpf und versteckte Schicht bitgleich zur Quelle, nur
value_head.2/.3 neu), Fortsetzung (g3-b10), Speichern/Laden, Export-Metadaten und Paritaet
(onnxruntime), Rundenbloecke auf dem parametrischen Kopf, ein Trainingsschritt, train.py-Knopf
(Parser, Rezept, Signatur, Pruefungen), Rezeptklasse b09 gegen b01, Kette.

Aufruf: python -X utf8 -m unittest tools.tests.test_param_head_shared
"""
from __future__ import annotations

import json
import re
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO / "tools"))
sys.path.append(str(REPO / "tools" / "tests"))

import torch  # noqa: E402

from config import INPUT_SIZE  # noqa: E402
from neural_net import (MosaicEntityNet, VALUE_HEAD_PARAM_KEY, build_model_from_checkpoint,  # noqa: E402
                        named_outputs, state_for_param_head_warm, value_head_param_from_state)

HIDDEN = 16
K_MIN, K_MAX = -5, 5
K = K_MAX - K_MIN + 1
SMALL = dict(input_size=INPUT_SIZE, hidden_size=HIDDEN, d_model=8, entity_layers=1, entity_heads=2,
             value_head_variant="margin", margin_k_min=K_MIN, margin_k_max=K_MAX, margin_target="rest",
             margin_leaf_mode="p")
FRESH_PREFIXES = ("value_head.2.", "value_head.3.")


def _net(seed=7, **kw):
    torch.manual_seed(seed)
    return MosaicEntityNet(**dict(SMALL, **kw))


def _inputs(net, b=6, seed=11):
    g = torch.Generator().manual_seed(seed)
    planes = torch.rand(b, net.conv.in_channels, 6, 6, generator=g)
    flat = torch.rand(b, INPUT_SIZE, generator=g) * 0.5
    return planes, flat


def _ckpt(net):
    return {"model_state": {k: v.detach().clone() for k, v in net.state_dict().items()},
            "hidden_size": HIDDEN}


def _eq(a, b, keys=None):
    keys = list(a) if keys is None else keys
    return all(torch.equal(a[k], b[k]) for k in keys)


class Build(unittest.TestCase):
    def test_default_is_existing_and_rest_paired(self):
        with self.subTest(case="default_is_existing"):
            a, b = _net(), _net(value_head_param=None)
            self.assertEqual(list(a.state_dict()), list(b.state_dict()))
            self.assertTrue(_eq(a.state_dict(), b.state_dict()))
            self.assertNotIn(VALUE_HEAD_PARAM_KEY, a.state_dict())
            self.assertIsNone(value_head_param_from_state(a.state_dict()))
            self.assertIsNone(b.value_head_param)
        with self.subTest(case="rest_of_net_and_rng_paired_with_free_head"):
            # Bei gleichem Seed ist ALLES ausser value_head.2/.3 bitgleich (auch value_head.0), und
            # der globale Zufallsgenerator steht danach wie nach dem freien Bau (Batch-Reihenfolge
            # gepaart).
            torch.manual_seed(5)
            free = MosaicEntityNet(**SMALL)
            rng_free = torch.get_rng_state()
            torch.manual_seed(5)
            par = MosaicEntityNet(**dict(SMALL, value_head_param="logistic"))
            rng_par = torch.get_rng_state()
            self.assertTrue(torch.equal(rng_free, rng_par))
            sf, sp = free.state_dict(), par.state_dict()
            same = [k for k in sf if not k.startswith(FRESH_PREFIXES)]
            self.assertTrue(_eq(sf, sp, same))
            self.assertEqual(sorted(set(sp) - set(sf)), [VALUE_HEAD_PARAM_KEY])

    def test_shape_sum_and_symmetric_start(self):
        with self.subTest(form="logistic"):
            net = _net(value_head_param="logistic").eval()
            planes, flat = _inputs(net)
            with torch.no_grad():
                lg = named_outputs(net, net(planes, flat))["margin_logits"]
            self.assertEqual(tuple(lg.shape), (planes.shape[0], K))
            self.assertTrue(torch.allclose(lg.exp().sum(-1), torch.ones(planes.shape[0]), atol=1e-5))
            p = lg.exp()
            self.assertTrue(torch.allclose(p, p.flip(-1), atol=1e-6))   # Lage 0
            # zwei Parameter, Form im Puffer
            self.assertEqual(tuple(net.value_head[2].weight.shape), (2, net.value_head[0].out_features))
            self.assertEqual(int(net.state_dict()[VALUE_HEAD_PARAM_KEY]), 1)
            self.assertEqual(value_head_param_from_state(net.state_dict()), "logistic")
        with self.subTest(form="logistic2_builds_too"):
            net = _net(value_head_param="logistic2").eval()
            planes, flat = _inputs(net)
            with torch.no_grad():
                lg = named_outputs(net, net(planes, flat))["margin_logits"]
            self.assertTrue(torch.allclose(lg.exp().sum(-1), torch.ones(planes.shape[0]), atol=1e-5))

    def test_rejects(self):
        with self.assertRaises(ValueError):
            _net(value_head_param="gauss")
        with self.assertRaises(ValueError):
            MosaicEntityNet(**dict(SMALL, value_head_variant="wdl", value_head_param="logistic"))
        with self.assertRaises(ValueError):
            _net(value_head_param="logistic", margin_round_blocks="feed")


class WarmStart(unittest.TestCase):
    def _source(self):
        src = _net(seed=3)
        g = torch.Generator().manual_seed(13)
        for m in src.modules():
            if isinstance(m, torch.nn.BatchNorm1d):
                m.running_mean.copy_(torch.randn(m.running_mean.shape, generator=g) * 0.3)
                m.running_var.copy_(torch.rand(m.running_var.shape, generator=g) + 0.5)
        return src

    def test_trunk_bit_equal_head_fresh(self):
        src = self._source()
        s = {k: v.detach().clone() for k, v in src.state_dict().items()}
        model = _net(seed=99, value_head_param="logistic")
        new_state = model.state_dict()
        fresh_before = {k: new_state[k].clone() for k in new_state if k.startswith(FRESH_PREFIXES)}
        loaded, fresh = state_for_param_head_warm(s, new_state, "logistic")
        self.assertEqual(sorted(fresh), sorted(fresh_before))
        self.assertEqual(sorted(fresh), ["value_head.2.bias", "value_head.2.weight", VALUE_HEAD_PARAM_KEY])
        self.assertFalse(any(k.startswith(FRESH_PREFIXES) for k in loaded))
        res = model.load_state_dict(loaded, strict=False)
        self.assertEqual(sorted(res.missing_keys), sorted(fresh))
        self.assertEqual(res.unexpected_keys, [])
        ms = model.state_dict()
        warm_keys = [k for k in s if not k.startswith(FRESH_PREFIXES)]
        self.assertTrue(_eq(s, ms, warm_keys))                       # Rumpf und value_head.0 bitgleich
        self.assertTrue(_eq(fresh_before, {k: ms[k] for k in fresh_before}))   # Kopf blieb neu
        self.assertIn("value_head.2.weight", s)                      # Eingabe der Quelle unberuehrt

    def test_start_outputs_equal_source_except_value(self):
        src = self._source().eval()
        model = _net(seed=99, value_head_param="logistic")
        loaded, _ = state_for_param_head_warm(src.state_dict(), model.state_dict(), "logistic")
        model.load_state_dict(loaded, strict=False)
        model.eval()
        planes, flat = _inputs(src)
        with torch.no_grad():
            a = named_outputs(src, src(planes, flat))
            b = named_outputs(model, model(planes, flat))
        self.assertTrue(torch.equal(a["policy"], b["policy"]))
        self.assertTrue(torch.equal(a["points"], b["points"]))
        self.assertTrue(torch.allclose(b["margin_logits"].exp().sum(-1), torch.ones(6), atol=1e-5))

    def test_continuation_keeps_parametric_head(self):
        """g3-b10: Start-Checkpoint traegt die Form schon: nichts faellt weg, nichts ist neu."""
        a = _net(seed=3, value_head_param="logistic")
        with torch.no_grad():
            a.value_head[2].weight.normal_()
        model = _net(seed=99, value_head_param="logistic")
        loaded, fresh = state_for_param_head_warm(a.state_dict(), model.state_dict(), "logistic")
        self.assertEqual(fresh, [])
        model.load_state_dict(loaded, strict=True)
        self.assertTrue(_eq(a.state_dict(), model.state_dict()))

    def test_rejects(self):
        free = _net(seed=3)
        par = _net(seed=3, value_head_param="logistic")
        with self.assertRaises(ValueError):   # Modell ohne parametrischen Kopf
            state_for_param_head_warm(free.state_dict(), free.state_dict(), "logistic")
        with self.assertRaises(ValueError):   # andere Form im Checkpoint
            state_for_param_head_warm(_net(value_head_param="logistic2").state_dict(), par.state_dict(),
                                      "logistic")
        with self.assertRaises(ValueError):   # andere Zahl der Bereiche
            other = _net(seed=3, margin_k_min=-6, margin_k_max=6)
            state_for_param_head_warm(other.state_dict(), par.state_dict(), "logistic")
        with self.assertRaises(ValueError):   # Modellform passt nicht zur verlangten
            state_for_param_head_warm(free.state_dict(), par.state_dict(), "logistic2")

    def test_train_refuses_param_checkpoint_without_knob(self):
        src = (REPO / "train.py").read_text(encoding="utf-8")
        self.assertIn("ohne --value-head-param ginge er verloren", src)


class RoundTrip(unittest.TestCase):
    def test_build_model_from_checkpoint_recovers_head(self):
        with self.subTest(case="param_head_recovered"):
            net = _net(value_head_param="logistic").eval()
            with torch.no_grad():
                net.value_head[2].weight.normal_(0, 0.1)
                net.value_head[2].bias[0] = 0.7
            model, _ = build_model_from_checkpoint(_ckpt(net))
            model.eval()
            self.assertEqual(model.value_head_param, "logistic")
            planes, flat = _inputs(net)
            with torch.no_grad():
                for x, y in zip(net(planes, flat), model(planes, flat)):
                    self.assertTrue(torch.equal(x, y))
        with self.subTest(case="free_checkpoint_unchanged"):
            net = _net().eval()
            model, _ = build_model_from_checkpoint(_ckpt(net))
            self.assertIsNone(model.value_head_param)
            self.assertNotIn(VALUE_HEAD_PARAM_KEY, model.state_dict())

    def test_round_blocks_leaf_on_parametric_head(self):
        """A1 (round_block_probe): Bloecke neu auf einem Rumpf mit parametrischem Hauptkopf."""
        net = _net(value_head_param="logistic").eval()
        model, _ = build_model_from_checkpoint(_ckpt(net), model_overrides={"margin_round_blocks": "leaf"})
        model.eval()
        self.assertEqual(model.value_head_param, "logistic")
        self.assertEqual(model.margin_round_blocks, "leaf")
        planes, flat = _inputs(net)
        with torch.no_grad():
            out = named_outputs(model, model(planes, flat))
        self.assertEqual(tuple(out["margin_round_logits"].shape), (6, 4, K))
        self.assertEqual(tuple(out["margin_logits"].shape), (6, K))
        sd = model.state_dict()
        self.assertIn(VALUE_HEAD_PARAM_KEY, sd)
        self.assertTrue(any(k.startswith("margin_round_heads.") for k in sd))


class Export(unittest.TestCase):
    def _export(self, net, tmp):
        import export_onnx
        old = export_onnx.MODELS_DIR
        export_onnx.MODELS_DIR = Path(tmp)
        try:
            return export_onnx._export_2d("t", _ckpt(net), 13)
        finally:
            export_onnx.MODELS_DIR = old

    @staticmethod
    def _meta(path):
        import onnx
        return {p.key: p.value for p in onnx.load(str(path)).metadata_props}

    def test_metadata_only_with_param_head(self):
        try:
            import onnx  # noqa: F401
        except ImportError:
            self.skipTest("onnx nicht installiert")
        with tempfile.TemporaryDirectory() as d:
            out = self._export(_net(value_head_param="logistic").eval(), d)
            self.assertEqual(self._meta(out).get("mosaic.value_head_param"), "logistic")
        with tempfile.TemporaryDirectory() as d:
            out = self._export(_net().eval(), d)
            self.assertNotIn("mosaic.value_head_param", self._meta(out))

    def test_export_parity_onnxruntime(self):
        try:
            import onnxruntime as ort
        except ImportError:
            self.skipTest("onnxruntime nicht installiert")
        net = _net(value_head_param="logistic").eval()
        with torch.no_grad():
            net.value_head[2].weight.normal_(0, 0.3)
            net.value_head[2].bias[0] = 1.5
        planes, flat = _inputs(net, b=3)
        with tempfile.TemporaryDirectory() as d:
            out = self._export(net, d)
            sess = ort.InferenceSession(str(out), providers=["CPUExecutionProvider"])
            names = [o.name for o in sess.get_outputs()]
            got = sess.run(None, {"planes": planes.numpy(), "state": flat.numpy()})
        with torch.no_grad():
            want = net(planes, flat)
        self.assertEqual(names, net.output_names())
        for n, g, t in zip(names, got, want):
            self.assertTrue(torch.allclose(torch.from_numpy(g), t, atol=1e-4), n)


class TrainStep(unittest.TestCase):
    def test_step_moves_head_and_loss_finite(self):
        import dataclasses
        import train
        import net_test_helpers as nth
        run = nth.EpochRun()
        setup = dataclasses.replace(run._setup(), value_weight=1.0, points_weight=0.5)
        net = _net(seed=11, value_head_param="logistic").train()
        before = {k: v.detach().clone() for k, v in net.state_dict().items()}
        opt = torch.optim.Adam(net.parameters(), lr=1e-2)
        train._train_one_epoch(net, [run._batch(1)], run._dataset(), opt, "cpu", "2d", 1, 0, setup)
        after = net.state_dict()
        self.assertFalse(torch.equal(before["value_head.2.weight"], after["value_head.2.weight"]))
        self.assertTrue(torch.equal(before[VALUE_HEAD_PARAM_KEY], after[VALUE_HEAD_PARAM_KEY]))
        for k, v in after.items():
            self.assertTrue(bool(torch.isfinite(v.float()).all()), k)


class TrainKnob(unittest.TestCase):
    def test_parser_signature_recipe(self):
        import inspect
        import test_train_recipe as trr
        import train
        from tools.recipe_config import apply_to_parser
        self.assertIsNone(trr.fresh_parser().parse_args(["--name", "x"]).value_head_param)
        ns = trr.fresh_parser().parse_args(["--name", "x", "--value-head-param", "logistic"])
        self.assertEqual(ns.value_head_param, "logistic")
        self.assertIsNone(inspect.signature(train.train).parameters["value_head_param"].default)
        recipe = json.loads(json.dumps(trr.ARM_RECIPE))
        recipe["classes"]["b03"]["value_head_param"] = "logistic"
        with tempfile.TemporaryDirectory() as d:
            path = trr.write_recipe(Path(d), recipe)
            ns, overrides = apply_to_parser(trr.fresh_parser(), ["--recipe", str(path), "--class", "b03"],
                                            str(path), "b03", tool="train")
        self.assertEqual(overrides, {})
        self.assertEqual(ns.value_head_param, "logistic")


class RecipeAndChain(unittest.TestCase):
    RECIPE = REPO / "models" / "entity_g3_train.recipe.json"
    CHAIN = REPO / "tools" / "chains" / "entity_g3_plan_t.ps1"

    def test_b09_recipe(self):
        import test_train_recipe as trr
        from tools.recipe_config import apply_to_parser
        with self.subTest(case="b09_is_b01_plus_param_head_and_snapshots"):
            r = json.loads(self.RECIPE.read_text(encoding="utf-8"))
            b01, b09 = r["classes"]["b01"], r["classes"]["b09"]
            self.assertEqual(b09["file_list"], b01["file_list"])
            self.assertEqual(b09["cache_file"], b01["cache_file"])
            self.assertEqual(b09["val_frac"], b01["val_frac"])
            self.assertEqual(b09.get("env"), b01.get("env"))
            self.assertEqual(b09["value_head_param"], "logistic")
            self.assertEqual(b09["epoch_snapshots"], "0.25,0.5,0.75")
            extra = set(b09) - set(b01)
            self.assertEqual(extra, {"value_head_param", "epoch_snapshots"})
            self.assertNotIn("value_head_param", r["common"])
            self.assertNotIn("value_head_param", b01)
        with self.subTest(case="b09_parses_against_real_parser"):
            argv = ["--recipe", str(self.RECIPE), "--class", "b09", "--name", "x", "--seed", "1"]
            ns, overrides = apply_to_parser(trr.fresh_parser(), argv, str(self.RECIPE), "b09", tool="train")
            self.assertEqual(overrides, {})
            self.assertEqual(ns.value_head_param, "logistic")
            self.assertEqual(ns.epoch_snapshots, "0.25,0.5,0.75")
            self.assertEqual(ns.epochs, 4)

    def test_chain_accepts_b09_and_files_are_clean(self):
        with self.subTest(case="chain_accepts_b09"):
            text = self.CHAIN.read_text(encoding="utf-8")
            m = re.search(r'ValidateSet\(([^)]*)\)\]\[string\]\$Cell', text)
            self.assertIsNotNone(m)
            self.assertIn('"b09"', m.group(1))
        with self.subTest(case="no_em_dash_or_user_path_in_new_files"):
            for f in (self.RECIPE, self.CHAIN, Path(__file__)):
                self.assertNotIn("\u2014", f.read_text(encoding="utf-8"), f.name)
            for f in (self.RECIPE, self.CHAIN):   # die Suchmuster stehen nicht in dieser Datei selbst
                self.assertIsNone(re.search("Pat" + "rick|OneDrive.(Documents|Backups)",
                                            f.read_text(encoding="utf-8")), f.name)


if __name__ == "__main__":
    unittest.main()
