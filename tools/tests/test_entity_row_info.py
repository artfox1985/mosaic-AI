# -*- coding: utf-8 -*-
"""Schritt B (PREREG_entity_net_tiling.md par.4i-h-8): Reihen-Info auf dem Zell-Token,
`engine/py/entity_row_info.py` und die Bauform `MosaicEntityNet(entity_row_info=True)`.

Kleine Netze auf der CPU (Sekunden), kein Cache, kein Wheel. Die Rechnung selbst (Reihenwerte auf ihrer
Brettzeile, "Farbe passt" nach `dome.rs::accepts`) hat ihre Tests in `test_solver_value_learnability.py`
(RowInfoTests, die Sonde importiert den Baustein); hier stehen Spaltenlage, Bauform, Marker, Warmstart.
"""
from __future__ import annotations

import os
import sys
import unittest

import torch

_ROOT = os.path.join(os.path.dirname(__file__), "..", "..")
sys.path.insert(0, os.path.join(_ROOT, "engine", "py"))
sys.path.insert(0, _ROOT)

import entity_row_info as eri  # noqa: E402
import neural_net as nn_  # noqa: E402
import tiling_module as tm  # noqa: E402

FULL_W = 920                                  # Breite MIT Loeser-Werten (888 + 32), keine loeserfreie Breite
FREE_W = FULL_W - nn_.SOLVER_INPUT_VALUES     # 828


def _planes(n, seed=0, c=79):
    g = torch.Generator().manual_seed(seed)
    p = torch.rand(n, c, 6, 6, generator=g)
    p[:, :32] = (p[:, :32] > 0.6).float()      # Brettkanaele 0/1
    return p


def _flat(n, w, seed=0):
    g = torch.Generator().manual_seed(seed + 100)
    return torch.rand(n, w, generator=g)


def _net(**kw):
    args = dict(input_size=FREE_W, hidden_size=32, d_model=16, entity_layers=2, entity_heads=2,
                value_head_variant="wdl", opp_points_head=True)
    args.update(kw)
    return nn_.MosaicEntityNet(**args).eval()


class ColumnLayoutTests(unittest.TestCase):
    def test_full_vs_free_layout(self):
        with self.subTest(case="full_and_free_bases"):
            self.assertEqual(eri.pattern_row_base(FULL_W), (91, 143))
            self.assertTrue(nn_.is_solver_free_width(FREE_W))
            self.assertFalse(nn_.is_solver_free_width(FULL_W))
            self.assertEqual(eri.pattern_row_base(FREE_W), (90, 141))
        with self.subTest(case="free_layout_matches_free_indices_for_all_widths"):
            # Die loeserfreie Lage ist die Position der vollen Spalte in `free_indices` (nicht hart kodiert).
            for full_w in (888, 890, 918, 920, 936, 938, 966, 968):
                free = tm.free_indices(full_w)
                full_cols = eri.row_columns(full_w)
                free_cols = eri.row_columns(full_w - nn_.SOLVER_INPUT_VALUES)
                for pl in (0, 1):
                    for r in range(6):
                        for k in range(6):
                            self.assertEqual(free_cols[pl][r][k], free.index(full_cols[pl][r][k]),
                                             f"Breite {full_w} Spieler {pl} Reihe {r} Wert {k}")
        with self.subTest(case="same_result_on_full_and_free_vector"):
            planes = _planes(8)
            full = _flat(8, FULL_W)
            free = full[:, list(tm.free_indices(FULL_W))]
            self.assertTrue(torch.equal(eri.row_info_planes(full, planes), eri.row_info_planes(free, planes)))

    def test_shape_and_channel_order(self):
        planes, free = _planes(3), _flat(3, FREE_W)
        free[:, 90] = 0.5                                   # Reihe 0 des Spielers am Zug, Fuellstand
        ri = eri.row_info_planes(free, planes)
        self.assertEqual(tuple(ri.shape), (3, 16, 6, 6))
        self.assertTrue(torch.all(ri[:, 0, 0] == 0.5))      # Kanal 0 = Fuellstand, Zeile 0
        free[:, 141 + 6 * 5] = 1.0                          # Reihe 5 des Gegners voll
        ri = eri.row_info_planes(free, planes)
        self.assertTrue(torch.all(ri[:, 8 + 1, 5] == 1.0))  # Gegner: Kanaele 8-15, Kanal 1 = voll
        # Die Schicht ist die Funktion in Token-Form [B,36,16]
        planes, free = _planes(5), _flat(5, FREE_W)
        planes_form = eri.row_info_planes(free, planes)                       # [B,16,6,6]
        tokens = eri.RowInfoLayer(FREE_W)(free, planes)                       # [B,36,16]
        self.assertEqual(tuple(tokens.shape), (5, 36, 16))
        self.assertTrue(torch.equal(tokens, planes_form.reshape(5, 16, 36).transpose(1, 2)))


class ConfigErrorTests(unittest.TestCase):
    def test_config_error(self):
        f = eri.entity_row_info_config_error
        self.assertIsNone(f(False, "2d", False))
        self.assertIsNone(f(True, "entity", False))
        self.assertIn("--encoder entity", f(True, "2d", False))
        self.assertIn("Tuerme", f(True, "entity", True))
        self.assertIn("tiling", f(True, "entity", False, tiling_module_stage=1))


class NetTests(unittest.TestCase):
    def test_state_dict_knob_off_and_on(self):
        with self.subTest(case="default_off_changes_nothing"):
            # Ohne Knopf: gleiche Schluessel und Formen wie das Bestandsnetz, kein Marker, gleiche Gewichte.
            torch.manual_seed(7)
            a = _net()
            torch.manual_seed(7)
            b = _net(entity_row_info=False)
            sa, sb = a.state_dict(), b.state_dict()
            self.assertEqual(list(sa), list(sb))
            self.assertNotIn(eri.ROW_INFO_MARKER_KEY, sa)
            self.assertFalse(any("row_info" in k for k in sa))
            self.assertEqual(tuple(sa["conv.embed.weight"].shape), (16, 79))
            for k in sa:
                self.assertTrue(torch.equal(sa[k], sb[k]), k)
            self.assertNotIn("entity_row_info", nn_.entity_hparams_from_state(sa))
        with self.subTest(case="knob_on_widens_embed_and_sets_marker"):
            net = _net(entity_row_info=True)
            sd = net.state_dict()
            self.assertIn(eri.ROW_INFO_MARKER_KEY, sd)
            self.assertEqual(tuple(sd["conv.embed.weight"].shape), (16, 79 + 16))
            hp = nn_.entity_hparams_from_state(sd)
            self.assertEqual((hp["planes_channels"], hp["entity_row_info"]), (79, True))
            self.assertEqual(nn_.model_input_widths(net, "2d"), (FREE_W, 79))      # Eingabe-Kanaele ohne die 16

    def test_checkpoint_roundtrip_is_bitwise(self):
        torch.manual_seed(3)
        net = _net(entity_row_info=True)
        back, enc = nn_.build_model_from_checkpoint({"model_state": net.state_dict(), "hidden_size": 32})
        back.eval()
        self.assertTrue(back.entity_row_info)
        self.assertEqual(enc, "2d")
        p, f = _planes(6), _flat(6, FREE_W)
        for x, y in zip(net(p, f), back(p, f)):
            self.assertTrue(torch.equal(x, y))

    def test_row_info_changes_the_output(self):
        """Der Pfad ist wirksam: mit zufaelligen (nicht 0) Spalten reagiert das Netz auf die Reihenwerte."""
        torch.manual_seed(4)
        net = _net(entity_row_info=True)
        with torch.no_grad():
            net.conv.embed.weight[:, 79:] = torch.randn_like(net.conv.embed.weight[:, 79:])
        p, f = _planes(4), _flat(4, FREE_W)
        f2 = f.clone()
        f2[:, 90] = 1.0 - f2[:, 90]                        # Fuellstand Reihe 0 geaendert
        base_trunk = net._spatial(p, f)
        self.assertFalse(torch.equal(base_trunk, net._spatial(p, f2)))

    def test_trunk_needs_flat(self):
        net = _net(entity_row_info=True)
        with self.assertRaises(ValueError):
            net.conv(_planes(1))


class WarmstartTests(unittest.TestCase):
    def test_warmstart_is_functionally_equal_to_the_source(self):
        torch.manual_seed(11)
        src = _net()
        dst = _net(entity_row_info=True)
        old, msg = eri.row_info_warmstart(src.state_dict(), dst.state_dict(), True)
        self.assertIsNotNone(msg)
        missing, unexpected = dst.load_state_dict(old, strict=False)
        self.assertEqual(list(missing), [eri.ROW_INFO_MARKER_KEY])
        self.assertEqual(list(unexpected), [])
        self.assertTrue(torch.all(dst.state_dict()["conv.embed.weight"][:, 79:] == 0))
        p, f = _planes(100, seed=5), _flat(100, FREE_W, seed=5)
        with torch.no_grad():
            outs_a, outs_b = src(p, f), dst(p, f)
        gap = max(float((x - y).abs().max()) for x, y in zip(outs_a, outs_b))
        self.assertLess(gap, 1e-5, f"max. Abweichung {gap}")

    def test_warmstart_marker_rules(self):
        # (Fall, Quelle mit Knopf, Ziel mit Knopf, Knopf an, erwartet Abbruch)
        cases = [("checkpoint_with_marker_into_net_without_knob_is_refused", True, False, False, True),
                 ("no_knob_leaves_state_untouched", False, False, False, False),
                 ("checkpoint_with_marker_into_net_with_knob_is_untouched", True, True, True, False)]
        for name, src_knob, dst_knob, flag, refused in cases:
            with self.subTest(case=name):
                sd = _net(entity_row_info=src_knob).state_dict()
                dst = _net(entity_row_info=dst_knob).state_dict()
                if refused:
                    with self.assertRaises(ValueError):
                        eri.row_info_warmstart(sd, dst, flag)
                else:
                    out, msg = eri.row_info_warmstart(sd, dst, flag)
                    self.assertIs(out, sd)
                    self.assertIsNone(msg)


class OnnxTests(unittest.TestCase):
    def test_export_parity_small(self):
        try:
            import onnxruntime as ort
        except ImportError:
            self.skipTest("onnxruntime fehlt")
        import io
        torch.manual_seed(2)
        net = _net(entity_row_info=True, value_head_variant="tanh", opp_points_head=False)
        p, f = _planes(7), _flat(7, FREE_W)
        buf = io.BytesIO()
        torch.onnx.export(net, (p[:1], f[:1]), buf, input_names=["planes", "state"],
                          output_names=net.output_names(),
                          dynamic_axes={n: {0: "batch"} for n in ["planes", "state"] + net.output_names()},
                          opset_version=13, dynamo=False)
        sess = ort.InferenceSession(buf.getvalue())
        got = sess.run(None, {"planes": p.numpy(), "state": f.numpy()})
        with torch.no_grad():
            ref = net(p, f)
        for g, r in zip(got, ref):
            self.assertLess(float(abs(g - r.numpy()).max()), 1e-4)


if __name__ == "__main__":
    unittest.main()
