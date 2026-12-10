"""Erzeuger des Test-Fixtures `engine/tests/fixtures/towers_value_block_mini.onnx` (g2-b45,
evaluations/PREREG_entity_shared_base_towers.md par.5c): ein kleines Tuerme-Netz MIT eigenem
Rumpf-Block des Wert-Turms (`value_block=True`), exportiert ueber denselben Weg wie
tools/export_towers_onnx.py (Huelle `TowersExportWrapper`, Initializer `towers.*`, Kennung
`write_value_block_metadata`).

Bauform: 79 Ebenen-Kanaele, d = 8, 2 Koepfe, 2 Rumpf-Bloecke, Flach-Breite config.INPUT_SIZE,
hidden 16, Margin-Kopf k = -5..5 (Rest, Blatt P), points skalar (tanh). Attention und FFN des
Wert-Blocks werden zufaellig neu gezogen (fester Seed; als Kopie des letzten Rumpf-Blocks waere
der Block wirkungslos), seine LayerNorms und die Abschluss-Norm bleiben auf der Start-
Initialisierung und werden darum von torch als Aliase exportiert (`RANDOMIZED_PREFIXES`).
Die BatchNorm-Statistik ist nicht trivial (Laufmittel/-varianz zufaellig).

Gepruefte Eigenschaften beim Erzeugen (sonst Abbruch, keine Datei):
- onnxruntime gegen torch auf 6 Zufallszeilen, alle Ausgaenge, |Abweichung| <= 1e-4;
- der Wert-Block wirkt: torch-value mit und ohne Block (`has_value_block` aus) weicht ab;
- Kennung `mosaic.value_block` = "1" und Initializer `towers.value_conv_block.*` im Export.

Verbraucher: engine/src/entity_infer.rs Tests `value_block_onnx_native_matches_tract` und
`value_block_load_errors_are_hard`.

Aufruf (CPU, Sekunden): python -X utf8 tools/build_towers_value_block_test_onnx.py
"""
from __future__ import annotations

import argparse
import sys
from pathlib import Path

import torch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "engine" / "py"))
sys.path.insert(0, str(ROOT / "tools"))

from config import (FLAT_EGO_SCORE_INDEX, FLAT_OPP_SCORE_INDEX, FLAT_ROUND_INDEX,  # noqa: E402
                    FLAT_ROUND_SCALE, FLAT_SCORE_SCALE, INPUT_SIZE)
from entity_towers_net import MosaicEntityTowersNet  # noqa: E402
from export_towers_onnx import (EXPORT_PREFIX, VALUE_BLOCK_META_KEY,  # noqa: E402
                                VALUE_BLOCK_META_VALUE, TowersExportWrapper,
                                write_value_block_metadata)

DEFAULT_OUT = ROOT / "engine" / "tests" / "fixtures" / "towers_value_block_mini.onnx"
SEED = 45
ORT_TOL = 1e-4
# Neu gezogen werden nur Attention und FFN des Wert-Blocks (Streuung BLOCK_NOISE um 0). Seine
# LayerNorms und die Abschluss-Norm bleiben auf der Start-Initialisierung (Gewicht 1, Bias 0),
# gleich denen des Rumpfs: torch legt diese Initializer zusammen und gibt die Namen des Wert-Blocks
# ueber Identity-Knoten aus. Das Fixture prueft damit auch diesen Lesepfad der nativen Inferenz
# (Aliase in entity_infer.rs `from_proto_with_scope`), wie er bei einem Export direkt nach dem
# Start als Kopie (`towers_state_with_value_block_copy`) auftritt.
RANDOMIZED_PREFIXES = ("value_conv_block.attn.", "value_conv_block.ffn.")
BLOCK_NOISE = 0.6
# Mindestwirkung des Blocks auf value (2V-1) ueber die Pruefzeilen; gleich der Schwelle der
# Gegenprobe im Rust-Test `value_block_onnx_native_matches_tract`.
MIN_BLOCK_EFFECT = 1e-2
NET_KWARGS = dict(input_size=INPUT_SIZE, hidden_size=16, d_model=8, entity_layers=2, entity_heads=2,
                  planes_channels=79, value_head_variant="margin", margin_k_min=-5, margin_k_max=5,
                  margin_target="rest", margin_leaf_mode="p", value_block=True)


def build_net() -> MosaicEntityTowersNet:
    torch.manual_seed(SEED)
    net = MosaicEntityTowersNet(**NET_KWARGS)
    g = torch.Generator().manual_seed(SEED + 1)
    with torch.no_grad():
        for name, p in net.named_parameters():
            if name.startswith(RANDOMIZED_PREFIXES):
                p.copy_(torch.randn(p.shape, generator=g) * BLOCK_NOISE)
        for m in net.modules():
            if isinstance(m, torch.nn.BatchNorm1d):
                m.running_mean.copy_(torch.randn(m.running_mean.shape, generator=g) * 0.3)
                m.running_var.copy_(torch.rand(m.running_var.shape, generator=g) + 0.5)
    return net.eval()


def inputs(net, b=6, seed=SEED + 2):
    """Zufallszeilen; Runde 1..5 und ein Punktestand mit Margin -3..+2, damit der Margin-Wert
    nicht gesaettigt ist (sonst saehe man die Wirkung des Blocks im value kaum)."""
    g = torch.Generator().manual_seed(seed)
    planes = torch.rand(b, net.planes_channels, 6, 6, generator=g)
    flat = torch.rand(b, net.input_size, generator=g) * 0.5
    for i in range(b):
        flat[i, FLAT_ROUND_INDEX] = (1 + i % 5) / FLAT_ROUND_SCALE
        flat[i, FLAT_EGO_SCORE_INDEX] = 0.30
        flat[i, FLAT_OPP_SCORE_INDEX] = 0.30 - (i - 3) / FLAT_SCORE_SCALE
    return planes, flat


def export_fixture(out: Path) -> dict:
    import onnx
    import onnxruntime as ort
    net = build_net()
    wrapper = TowersExportWrapper(net).eval()
    names = wrapper.output_names()
    dyn = {"planes": {0: "batch"}, "state": {0: "batch"}}
    dyn.update({n: {0: "batch"} for n in names})
    planes, flat = inputs(net)
    out.parent.mkdir(parents=True, exist_ok=True)
    tmp = out.with_name(out.name + ".tmp")
    torch.onnx.export(wrapper, (planes[:1], flat[:1]), str(tmp), input_names=["planes", "state"],
                      output_names=names, dynamic_axes=dyn, opset_version=13, dynamo=False)
    if not write_value_block_metadata(tmp, net):
        raise SystemExit("ABBRUCH: Kennung des Wert-Blocks nicht geschrieben")
    proto = onnx.load(str(tmp))
    meta = {p.key: p.value for p in proto.metadata_props}
    if meta.get(VALUE_BLOCK_META_KEY) != VALUE_BLOCK_META_VALUE:
        raise SystemExit(f"ABBRUCH: metadata_props {meta}")
    inits = {t.name for t in proto.graph.initializer}
    aliases = {o for n in proto.graph.node if n.op_type == "Identity" for o in n.output}
    block_names = sorted(n for n in inits | aliases if n.startswith(f"{EXPORT_PREFIX}.value_conv_"))
    block_aliases = sorted(n for n in aliases if n.startswith(f"{EXPORT_PREFIX}.value_conv_"))
    # 8 benannte Tensoren im Block (2 LN zu je 2, 4 Bias) plus 2 der Abschluss-Norm.
    if len(block_names) != 10:
        raise SystemExit(f"ABBRUCH: Namen des Wert-Blocks unvollstaendig: {block_names}")
    if not any(n.startswith(f"{EXPORT_PREFIX}.value_conv_norm.") for n in block_aliases):
        raise SystemExit(f"ABBRUCH: Abschluss-Norm des Wert-Blocks nicht als Alias exportiert ({block_aliases}); "
                         f"der Alias-Lesepfad waere ungeprueft")
    sess = ort.InferenceSession(str(tmp), providers=["CPUExecutionProvider"])
    got = sess.run(None, {"planes": planes.numpy(), "state": flat.numpy()})
    with torch.no_grad():
        want = wrapper(planes, flat)
        net.has_value_block = False
        try:
            value_without_block = dict(zip(names, wrapper(planes, flat)))["value"]
        finally:
            net.has_value_block = True
    worst = 0.0
    for n, g_, t in zip(names, got, want):
        d = float((torch.from_numpy(g_) - t).abs().max())
        worst = max(worst, d)
        if d > ORT_TOL:
            raise SystemExit(f"ABBRUCH: onnxruntime gegen torch, Ausgang {n}: {d:.3e} > {ORT_TOL}")
    value_with_block = dict(zip(names, want))["value"]
    block_effect = float((value_with_block - value_without_block).abs().max())
    if block_effect <= MIN_BLOCK_EFFECT:
        raise SystemExit(f"ABBRUCH: Wert-Block ohne Wirkung auf value ({block_effect:.3e})")
    tmp.replace(out)
    return {"ausgaenge": names, "ort_gegen_torch_max": worst, "wert_block_wirkung_value_max": block_effect,
            "namen_wert_block": len(block_names), "davon_alias": len(block_aliases),
            "zeilen": int(planes.shape[0])}


def main() -> None:
    ap = argparse.ArgumentParser(description="Fixture: Mini-Tuerme-ONNX mit Wert-Block (g2-b45)")
    ap.add_argument("--out", default=str(DEFAULT_OUT))
    args = ap.parse_args()
    info = export_fixture(Path(args.out))
    print(f"Fixture geschrieben: {args.out}", flush=True)
    for k, v in info.items():
        print(f"  {k}: {v}", flush=True)


if __name__ == "__main__":
    main()
