"""Erzeuger des Test-Fixtures `engine/tests/fixtures/shared_items_mini.onnx` (g4-b25, `PREREG_shared_factory_weights.md`
par.4): ein kleines Entity-Netz mit Fabriken und Kuppelplatten als Tokens, Reihen-Info am Zell-Token wie im echten Arm,
Flachbreite 1.127 und 451 Zuegen, exportiert mit den Schreibern aus `export_onnx.py`.

Beim Erzeugen geprueft (sonst Abbruch, keine Datei): onnxruntime gegen torch auf 6 Zufallszeilen, |Abweichung| <= 1e-4; beide
Kennungen stehen im Export. Verbraucher: Test `shared_items_onnx_native_matches_tract` in `engine/src/entity_infer.rs`.

Aufruf (CPU, Sekunden): python -X utf8 tools/build_shared_items_test_onnx.py
"""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

import torch

ROOT = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(ROOT), str(ROOT / "engine" / "py")]

import export_onnx  # noqa: E402
import shared_items as shx  # noqa: E402
from neural_net import MosaicEntityNet  # noqa: E402

DEFAULT_OUT = ROOT / "engine" / "tests" / "fixtures" / "shared_items_mini.onnx"
SEED = 25
ORT_TOL = 1e-4


def build_net() -> MosaicEntityNet:
    torch.manual_seed(SEED)
    net = MosaicEntityNet(input_size=shx.FLAT_WIDTH, num_actions=shx.N_ACTIONS, hidden_size=16, d_model=8, entity_layers=2,
                          entity_heads=2, planes_channels=79, value_head_variant="margin", margin_k_min=-5, margin_k_max=5,
                          margin_target="rest", margin_leaf_mode="p", entity_row_info=True, shared_items=True)
    g = torch.Generator().manual_seed(SEED + 1)
    with torch.no_grad():
        for m in net.modules():
            if isinstance(m, torch.nn.BatchNorm1d):      # nicht triviale Statistik, sonst prueft das Einfalten nichts
                m.running_mean.copy_(torch.randn(m.running_mean.shape, generator=g) * 0.3)
                m.running_var.copy_(torch.rand(m.running_var.shape, generator=g) + 0.5)
        net.shared_items.drawn_kind.copy_(torch.randn(net.shared_items.drawn_kind.shape, generator=g))
    return net.eval()


def inputs(n: int = 6) -> tuple[torch.Tensor, torch.Tensor]:
    g = torch.Generator().manual_seed(SEED + 2)
    planes, flat = torch.rand(n, 79, 6, 6, generator=g), torch.rand(n, shx.FLAT_WIDTH, generator=g)
    planes[:, :32] = (planes[:, :32] > 0.5).float()
    for cols in shx.display_columns():
        flat[:, cols[:4]] = torch.randint(0, 6, (n, 4), generator=g) / 5.0
    flat[::2, shx.drawn_columns()[3]] = 0.0          # leere Plaetze: ausgeblendet
    flat[1, shx.display_columns()[2]] = 0.0
    return planes, flat


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(DEFAULT_OUT))
    out = Path(ap.parse_args().out)
    net, (planes, flat) = build_net(), inputs()
    names = net.output_names()
    draft = out.with_suffix(".tmp")
    torch.onnx.export(net, (planes[:1], flat[:1]), str(draft), input_names=["planes", "state"], output_names=names,
                      dynamic_axes={n: {0: "batch"} for n in ["planes", "state"] + names}, opset_version=13, dynamo=False)
    try:
        if not (export_onnx.write_entity_row_info_metadata(draft, net) and export_onnx.write_shared_items_metadata(draft, net)):
            raise SystemExit("Kennung fehlt im Export")
        import onnxruntime as ort
        got = ort.InferenceSession(str(draft)).run(None, {"planes": planes.numpy(), "state": flat.numpy()})
        with torch.no_grad():
            worst = max(float((torch.as_tensor(a) - b).abs().max()) for a, b in zip(got, net(planes, flat)))
        if worst > ORT_TOL:
            raise SystemExit(f"onnxruntime gegen torch: {worst} > {ORT_TOL}")
        draft.replace(out)
    finally:
        draft.unlink(missing_ok=True)
    print(f"OK {out.name} ({out.stat().st_size} Byte), max. Abweichung ort/torch {worst:.2e}")


if __name__ == "__main__":
    main()
