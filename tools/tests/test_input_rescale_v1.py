# -*- coding: utf-8 -*-
"""g2-b13 Weg B: Skalierung der Netzeingaenge IM GRAPHEN (Python-Seite).

Spiegel von `engine/src/input_rescale.rs`: ein Netz mit `input_rescale_v1=True`
rechnet am Anfang von `forward` Kanal 77 / 6, Kanal 78 / 3 und (nur an
Buchungs-Breiten) die zwei letzten Flachwerte mal 100/12 um; m_now und die Runde
lesen das ROHE `x_flat`.

Geprueft:
- Flag auf Rohwerten == ohne Flag auf vorskalierten Eingaben (gleiche Gewichte),
  bei WDL-Kopf alle Ausgaenge, beim Margin-Kopf die Logits, und V_P/V_EU mit dem
  m_now der ROHEN Werte;
- ohne Buchungs-Breite bleibt der Flachvektor unskaliert; der Schnitt auf die
  Modellbreite kommt VOR der Skalierung; die Eingabetensoren bleiben unberuehrt;
- strenges Laden einer Mischung (v1 <-> none) scheitert in beide Richtungen;
- Checkpoint-Feld und Marker muessen uebereinstimmen (`build_model_from_checkpoint`);
- Warmstart- und Resume-Regel in train.py;
- Export: v1 schreibt `mosaic.input_rescale=v1` in metadata_props, ohne Flag kein
  Eintrag; ORT auf dem v1-ONNX gleich torch auf Rohwerten.
"""
from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import torch

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO))

import neural_net as nn_  # noqa: E402
from neural_net import named_outputs  # noqa: E402

BOOKED_WIDTH = 890        # 888 + 2, eine der Buchungs-Breiten (margin_booked_features)
PLAIN_WIDTH = 888         # ohne Buchung
C = nn_.NUM_PLANES_CHANNELS


def _small(cls, flag, input_size=BOOKED_WIDTH, seed=0, **kw):
    torch.manual_seed(seed)
    # value_hidden und die Conv-Bauform bleiben auf Default: `build_model_from_checkpoint`
    # leitet sie nicht aus dem state_dict ab.
    args = dict(input_size=input_size, hidden_size=32, policy_hidden=16, input_rescale_v1=flag)
    if cls is nn_.MosaicEntityNet:
        args.update(d_model=16, entity_layers=1, entity_heads=2)
    args.update(kw)
    return cls(**args).eval()


def _raw_inputs(width, batch=6, seed=1):
    g = torch.Generator().manual_seed(seed)
    xp = (torch.rand(batch, C, 6, 6, generator=g) < 0.3).float()
    xp[:, nn_.SPECIAL_YIELD_CHANNEL] = torch.randint(0, 7, (batch, 6, 6), generator=g).float()
    xp[:, nn_.SPECIAL_UNLOCK_DISTANCE_CHANNEL] = torch.randint(0, 4, (batch, 6, 6), generator=g).float()
    xf = torch.rand(batch, width, generator=g)
    # Punktestaende (score/100) und Buchung (-d/100, d in 0..12) wie im Encoder.
    xf[:, nn_.FLAT_EGO_SCORE_INDEX] = torch.randint(0, 80, (batch,), generator=g).float() / 100.0
    xf[:, nn_.FLAT_OPP_SCORE_INDEX] = torch.randint(0, 80, (batch,), generator=g).float() / 100.0
    if width in nn_.MARGIN_BOOKED_WIDTHS:
        xf[:, -2:] = -torch.randint(0, 13, (batch, 2), generator=g).float() / 100.0
    return xp, xf


def _prescaled(xp, xf, width):
    xp2, xf2 = xp.clone(), xf.clone()
    xp2[:, nn_.SPECIAL_YIELD_CHANNEL] = xp2[:, nn_.SPECIAL_YIELD_CHANNEL] / 6.0
    xp2[:, nn_.SPECIAL_UNLOCK_DISTANCE_CHANNEL] = xp2[:, nn_.SPECIAL_UNLOCK_DISTANCE_CHANNEL] / 3.0
    if width in nn_.MARGIN_BOOKED_WIDTHS:
        xf2[:, -2:] = xf2[:, -2:] * torch.tensor(100.0 / 12.0, dtype=torch.float32)
    return xp2, xf2


def _pair(cls, width=BOOKED_WIDTH, **kw):
    """(v1-Netz, Bestandsnetz) mit identischen Gewichten."""
    a = _small(cls, True, input_size=width, **kw)
    b = _small(cls, False, input_size=width, **kw)
    sd = {k: v for k, v in a.state_dict().items() if k != nn_.INPUT_RESCALE_MARKER_KEY}
    b.load_state_dict(sd, strict=True)
    return a, b


class TestForwardEquivalence(unittest.TestCase):
    def test_constants_mirror_rust(self):
        self.assertEqual(nn_.SPECIAL_YIELD_CHANNEL, 77)
        self.assertEqual(nn_.SPECIAL_UNLOCK_DISTANCE_CHANNEL, 78)
        self.assertEqual(nn_.INPUT_RESCALE_META_KEY, "mosaic.input_rescale")
        self.assertEqual((nn_.INPUT_RESCALE_V1, nn_.INPUT_RESCALE_NONE), ("v1", "none"))
        self.assertEqual(tuple(nn_.MARGIN_BOOKED_WIDTHS), (890, 938, 920, 968, 1792, 1840, 1822, 1870))

    def test_flag_on_raw_equals_no_flag_on_prescaled_wdl(self):
        for cls in (nn_.Mosaic2DNet, nn_.MosaicEntityNet):
            for width in (BOOKED_WIDTH, PLAIN_WIDTH):
                with self.subTest(cls=cls.__name__, width=width):
                    a, b = _pair(cls, width, value_head_variant="wdl", opp_points_head=True)
                    xp, xf = _raw_inputs(width)
                    xp2, xf2 = _prescaled(xp, xf, width)
                    with torch.no_grad():
                        oa, ob = a(xp, xf), b(xp2, xf2)
                    for name, ta, tb in zip(a.output_names(), oa, ob):
                        torch.testing.assert_close(ta, tb, rtol=0, atol=0, msg=name)

    def test_margin_head_reads_raw_flat_for_m_now(self):
        for cls in (nn_.Mosaic2DNet, nn_.MosaicEntityNet):
            with self.subTest(cls=cls.__name__):
                a, b = _pair(cls, BOOKED_WIDTH, value_head_variant="margin")
                xp, xf = _raw_inputs(BOOKED_WIDTH)
                xp2, xf2 = _prescaled(xp, xf, BOOKED_WIDTH)
                self.assertTrue((xf[:, -2:] != 0).any(), "Buchung muss im Test vorkommen")
                with torch.no_grad():
                    oa = named_outputs(a, a(xp, xf))
                    ob = named_outputs(b, b(xp2, xf2))
                    # Trunk sieht dasselbe -> gleiche Logits.
                    torch.testing.assert_close(oa["margin_logits"], ob["margin_logits"], rtol=0, atol=0)
                    torch.testing.assert_close(oa["policy"], ob["policy"], rtol=0, atol=0)
                    # m_now aus den ROHEN Werten: V aus B's Logits mit rohem x_flat.
                    _, ref = b._margin_value(ob["margin_logits"], xf)
                    torch.testing.assert_close(oa["value_p"], ref["value_p"], rtol=0, atol=0)
                    torch.testing.assert_close(oa["value_eu"], ref["value_eu"], rtol=0, atol=0)
                    # Gleiche m_now-Funktion auf denselben Rohwerten, mit und ohne Flag.
                    torch.testing.assert_close(a.margin_now_from_flat(xf), b.margin_now_from_flat(xf))
                    torch.testing.assert_close(a.round_from_flat(xf), b.round_from_flat(xf))
                    # Gegenprobe: m_now aus den skalierten Werten waere ein anderes.
                    self.assertFalse(torch.equal(a.margin_now_from_flat(xf), a.margin_now_from_flat(xf2)))

    def test_round_blocks_leaf_reads_raw_round(self):
        a, b = _pair(nn_.MosaicEntityNet, BOOKED_WIDTH, value_head_variant="margin",
                     margin_round_blocks="leaf")
        xp, xf = _raw_inputs(BOOKED_WIDTH)
        xf[:, nn_.FLAT_ROUND_INDEX] = torch.tensor([1, 2, 3, 4, 5, 0], dtype=torch.float32) / nn_.FLAT_ROUND_SCALE
        xp2, xf2 = _prescaled(xp, xf, BOOKED_WIDTH)
        with torch.no_grad():
            oa = named_outputs(a, a(xp, xf))
            ob = named_outputs(b, b(xp2, xf2))
            torch.testing.assert_close(oa["margin_leaf_logits"], ob["margin_leaf_logits"], rtol=0, atol=0)
            _, ref = b._margin_value(ob["margin_leaf_logits"], xf)
            torch.testing.assert_close(oa["value_p"], ref["value_p"], rtol=0, atol=0)

    def test_inputs_not_mutated_and_crop_before_rescale(self):
        a = _small(nn_.Mosaic2DNet, True, value_head_variant="wdl")
        xp, xf = _raw_inputs(BOOKED_WIDTH)
        wide = torch.cat([xf, torch.full((xf.shape[0], 4), -0.07)], dim=1)
        xp0, wide0 = xp.clone(), wide.clone()
        with torch.no_grad():
            out_wide = a(xp, wide)
            out_exact = a(xp, xf)
        self.assertTrue(torch.equal(xp, xp0) and torch.equal(wide, wide0))
        for ta, tb in zip(out_wide, out_exact):
            torch.testing.assert_close(ta, tb, rtol=0, atol=0)

    def test_flag_construction(self):
        with self.subTest(case="no_flag_returns_inputs_unchanged"):
            b = _small(nn_.Mosaic2DNet, False)
            xp, xf = _raw_inputs(BOOKED_WIDTH)
            p, f = b.rescale_inputs(xp, xf)
            self.assertIs(p, xp)
            self.assertIs(f, xf)
            self.assertNotIn(nn_.INPUT_RESCALE_MARKER_KEY, b.state_dict())
        with self.subTest(case="flag_needs_special_channels"):
            with self.assertRaises(ValueError):
                _small(nn_.Mosaic2DNet, True, planes_channels=77)
        with self.subTest(case="flag_does_not_change_initialisation"):
            a, b = _small(nn_.MosaicEntityNet, True), _small(nn_.MosaicEntityNet, False)
            sa, sb = a.state_dict(), b.state_dict()
            self.assertEqual(set(sa) - set(sb), {nn_.INPUT_RESCALE_MARKER_KEY})
            for k in sb:
                self.assertTrue(torch.equal(sa[k], sb[k]), k)


class TestStrictLoadingAndCheckpoint(unittest.TestCase):
    def test_strict_load_rejects_mixing_both_directions(self):
        for cls in (nn_.Mosaic2DNet, nn_.MosaicEntityNet):
            with self.subTest(cls=cls.__name__):
                a, b = _small(cls, True), _small(cls, False)
                with self.assertRaises(RuntimeError):
                    b.load_state_dict(a.state_dict(), strict=True)
                with self.assertRaises(RuntimeError):
                    a.load_state_dict(b.state_dict(), strict=True)

    def test_checkpoint_field_and_marker(self):
        for cls in (nn_.Mosaic2DNet, nn_.MosaicEntityNet):
            with self.subTest(case="build_model_takes_flag", cls=cls.__name__):
                a = _small(cls, True, value_head_variant="wdl")
                ck = {"model_state": a.state_dict(), "hidden_size": 32, "input_rescale": "v1"}
                m, _ = nn_.build_model_from_checkpoint(ck)
                self.assertTrue(m.input_rescale_v1)
                self.assertIsInstance(m, cls)
                b = _small(cls, False, value_head_variant="wdl")
                m2, _ = nn_.build_model_from_checkpoint({"model_state": b.state_dict(), "hidden_size": 32})
                self.assertFalse(m2.input_rescale_v1)
        # Feld und Marker muessen uebereinstimmen
        a = _small(nn_.Mosaic2DNet, True)
        b = _small(nn_.Mosaic2DNet, False)
        bad = [{"model_state": a.state_dict()},                           # Marker, Feld fehlt
               {"model_state": a.state_dict(), "input_rescale": "none"},
               {"model_state": b.state_dict(), "input_rescale": "v1"},   # Feld ohne Marker
               {"model_state": b.state_dict(), "input_rescale": "v2"}]   # unbekannt
        for ck in bad:
            with self.subTest(case="field_and_marker_must_agree", field=ck.get("input_rescale")):
                with self.assertRaises(ValueError):
                    nn_.input_rescale_from_checkpoint(ck)
                with self.assertRaises(ValueError):
                    nn_.build_model_from_checkpoint(dict(ck, hidden_size=32))


class TestTrainRules(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        import train as tm  # noqa: PLC0415
        cls.tm = tm

    def test_warmstart_and_resume_rules(self):
        v1 = {"model_state": _small(nn_.Mosaic2DNet, True).state_dict(), "input_rescale": "v1"}
        none_ws = {"model_state": _small(nn_.Mosaic2DNet, False).state_dict()}
        none_rs = dict(none_ws, input_rescale="none")
        legacy = {"model_state": none_ws["model_state"]}   # Zwischenstand von vor dem Feld
        v1_no_field = {"model_state": v1["model_state"]}
        v1_none_field = {"model_state": v1["model_state"], "input_rescale": "none"}
        # (Regel, Checkpoint, Flag, Fehler erwartet)
        cases = [
            ("warmstart", "none", none_ws, False, False),
            ("warmstart", "none -> v1 erlaubt (g1-b58)", none_ws, True, False),
            ("warmstart", "v1", v1, True, False),
            ("warmstart", "v1 -> none Abbruch", v1, False, True),
            ("warmstart", "Widerspruch", v1_no_field, True, True),
            ("resume", "v1", v1, True, False),
            ("resume", "none", none_rs, False, False),
            ("resume", "legacy ohne Feld", legacy, False, False),
            ("resume", "none -> v1 bricht ab", none_rs, True, True),
            ("resume", "legacy -> v1 bricht ab", legacy, True, True),
            ("resume", "v1 -> none bricht ab", v1, False, True),
            ("resume", "Widerspruch", v1_none_field, True, True),
        ]
        fns = {"warmstart": self.tm.input_rescale_load_error,
               "resume": self.tm.input_rescale_resume_error}
        for rule, label, ck, flag, expect_error in cases:
            with self.subTest(rule=rule, case=label):
                err = fns[rule](ck, flag)
                if expect_error:
                    self.assertIsNotNone(err)
                else:
                    self.assertIsNone(err)

    def test_warmstart_none_into_v1_loads_with_only_marker_missing(self):
        none_sd = _small(nn_.Mosaic2DNet, False).state_dict()
        target = _small(nn_.Mosaic2DNet, True, seed=5)
        res = target.load_state_dict(none_sd, strict=False)
        self.assertEqual(list(res.missing_keys), [nn_.INPUT_RESCALE_MARKER_KEY])
        self.assertEqual(list(res.unexpected_keys), [])

    def test_cli_switch_present(self):
        text = (REPO / "train.py").read_text(encoding="utf-8")
        self.assertIn('"--input-rescale-v1", dest="input_rescale_v1", action="store_true"', text)
        self.assertIn("input_rescale_v1=args.input_rescale_v1", text)


class TestExportMetadata(unittest.TestCase):
    def _export(self, flag, tmp):
        import export_onnx  # noqa: PLC0415
        m = _small(nn_.MosaicEntityNet, flag, value_head_variant="margin")
        ck = {"model_state": m.state_dict(),
              "input_rescale": "v1" if flag else "none"}
        with mock.patch.object(export_onnx, "MODELS_DIR", Path(tmp)):
            out = export_onnx._export_2d(f"t_{'v1' if flag else 'none'}", ck, 13)
        return m, out

    def test_v1_writes_metadata_and_none_does_not(self):
        import onnx  # noqa: PLC0415
        with tempfile.TemporaryDirectory() as tmp:
            _, out_v1 = self._export(True, tmp)
            _, out_none = self._export(False, tmp)
            props_v1 = {p.key: p.value for p in onnx.load(str(out_v1)).metadata_props}
            keys_none = [p.key for p in onnx.load(str(out_none)).metadata_props]
        self.assertEqual(props_v1.get(nn_.INPUT_RESCALE_META_KEY), "v1")
        self.assertNotIn(nn_.INPUT_RESCALE_META_KEY, keys_none)

    def test_v1_onnx_matches_torch_on_raw_inputs(self):
        try:
            import onnxruntime as ort  # noqa: PLC0415
        except ImportError:
            self.skipTest("onnxruntime fehlt")
        with tempfile.TemporaryDirectory() as tmp:
            m, out = self._export(True, tmp)
            xp, xf = _raw_inputs(BOOKED_WIDTH)
            sess = ort.InferenceSession(str(out), providers=["CPUExecutionProvider"])
            got = dict(zip([o.name for o in sess.get_outputs()],
                           sess.run(None, {"planes": xp.numpy(), "state": xf.numpy()})))
            del sess
        with torch.no_grad():
            ref = named_outputs(m, m(xp, xf))
        for name in ("policy", "margin_logits", "value_p"):
            torch.testing.assert_close(torch.from_numpy(got[name]), ref[name], rtol=1e-4, atol=1e-5,
                                       msg=name)

    def test_contradicting_checkpoint_aborts_export(self):
        import export_onnx  # noqa: PLC0415
        m = _small(nn_.Mosaic2DNet, True)
        with tempfile.TemporaryDirectory() as tmp, \
                mock.patch.object(export_onnx, "MODELS_DIR", Path(tmp)):
            with self.assertRaises(export_onnx.PartialLoadError):
                export_onnx._export_2d("t_bad", {"model_state": m.state_dict()}, 13)


if __name__ == "__main__":
    unittest.main()
