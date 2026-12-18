"""Erzeuger des Test-Fixtures `engine/tests/fixtures/entity_row_info_mini.onnx` (Schritt B,
evaluations/PREREG_entity_net_tiling.md par.4i-h-8): ein kleines Entity-Netz MIT Reihen-Info am Zell-Token
(`entity_row_info=True`), loeserfreie Flach-Breite 828 (Rezeptklasse b20: 920 - 92), exportiert ueber denselben
Weg wie `export_onnx.py` (Schreiber der Kennung `mosaic.entity_row_info`).

Bauform: 79 Ebenen-Kanaele (+16 berechnete), d = 8, 2 Koepfe, 2 Bloecke, hidden 16, Margin-Kopf k = -5..5
(Rest, Blatt P), points skalar. Die 16 Reihen-Spalten von `conv.embed` sind zufaellig (nicht 0), die
BatchNorm-Statistik ist nicht trivial.

Gepruefte Eigenschaften beim Erzeugen (sonst Abbruch, keine Datei):
- onnxruntime gegen torch auf 6 Zufallszeilen (Brettkanaele 0/1), alle Ausgaenge, |Abweichung| <= 1e-4;
- die Reihen-Info wirkt: torch-Ausgang ohne die 16 Spalten (auf 0 gesetzt) weicht ab;
- Kennung `mosaic.entity_row_info` = "v1" im Export.

Verbraucher: engine/src/entity_infer.rs Test `row_info_onnx_native_matches_tract`.

Aufruf (CPU, Sekunden): python -X utf8 tools/build_entity_row_info_test_onnx.py
"""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

import torch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "engine" / "py"))

import export_onnx  # noqa: E402
from entity_row_info import ROW_INFO_CHANNELS, ROW_INFO_META_KEY  # noqa: E402
from neural_net import MosaicEntityNet, SOLVER_INPUT_VALUES  # noqa: E402

DEFAULT_OUT = ROOT / "engine" / "tests" / "fixtures" / "entity_row_info_mini.onnx"
SEED = 78
ORT_TOL = 1e-4
FLAT_WIDTH = 920 - SOLVER_INPUT_VALUES   # 828, loeserfrei (Chip-Gedaechtnis + Buchung)
NET_KWARGS = dict(input_size=FLAT_WIDTH, hidden_size=16, d_model=8, entity_layers=2, entity_heads=2,
                  planes_channels=79, value_head_variant="margin", margin_k_min=-5, margin_k_max=5,
                  margin_target="rest", margin_leaf_mode="p", entity_row_info=True)


def build_net() -> MosaicEntityNet:
    torch.manual_seed(SEED)
    net = MosaicEntityNet(**NET_KWARGS)
    g = torch.Generator().manual_seed(SEED + 1)
    with torch.no_grad():
        w = net.conv.embed.weight
        w[:, 79:] = torch.randn(w.shape[0], ROW_INFO_CHANNELS, generator=g) * 0.8
        for m in net.modules():
            if isinstance(m, torch.nn.BatchNorm1d):
                m.running_mean.copy_(torch.randn(m.running_mean.shape, generator=g) * 0.3)
                m.running_var.copy_(torch.rand(m.running_var.shape, generator=g) + 0.5)
    return net.eval()


def inputs(b: int = 6, seed: int = SEED + 2):
    g = torch.Generator().manual_seed(seed)
    planes = torch.rand(b, 79, 6, 6, generator=g)
    planes[:, :32] = (planes[:, :32] > 0.5).float()
    flat = torch.rand(b, FLAT_WIDTH, generator=g)
    return planes, flat


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(DEFAULT_OUT))
    out = Path(ap.parse_args().out)
    net = build_net()
    planes, flat = inputs()
    out.parent.mkdir(parents=True, exist_ok=True)
    names = net.output_names()
    torch.onnx.export(net, (planes[:1], flat[:1]), str(out), input_names=["planes", "state"],
                      output_names=names, dynamic_axes={n: {0: "batch"} for n in ["planes", "state"] + names},
                      opset_version=13, dynamo=False)
    export_onnx.write_entity_row_info_metadata(out, net)
    import onnx
    import onnxruntime as ort
    proto = onnx.load(str(out))
    if not any(p.key == ROW_INFO_META_KEY and p.value == "v1" for p in proto.metadata_props):
        raise SystemExit("Kennung fehlt im Export")
    sess = ort.InferenceSession(str(out))
    got = sess.run(None, {"planes": planes.numpy(), "state": flat.numpy()})
    with torch.no_grad():
        ref = net(planes, flat)
        worst = max(float((torch.as_tensor(g) - r).abs().max()) for g, r in zip(got, ref))
        if worst > ORT_TOL:
            raise SystemExit(f"onnxruntime gegen torch: {worst} > {ORT_TOL}")
        saved = net.conv.embed.weight[:, 79:].clone()
        net.conv.embed.weight[:, 79:] = 0.0
        off = net(planes, flat)
        net.conv.embed.weight[:, 79:] = saved
    effect = max(float((a - b).abs().max()) for a, b in zip(ref, off))
    if effect < 1e-3:
        raise SystemExit(f"Reihen-Info ohne Wirkung ({effect})")
    print(f"OK {out}  ({out.stat().st_size} Byte), max. Abweichung ort/torch {worst:.2e}, Wirkung der Reihen-Info {effect:.2e}")


if __name__ == "__main__":
    main()
