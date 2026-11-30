# -*- coding: utf-8 -*-
"""Erzeugt das Rust-Testnetz `engine/tests/fixtures/net_k7_nomoon.onnx`.

K7 (evaluations/PREREG_entity_search_generations.md par.6, 2026-11-30): das neue
Netz hat die Koepfe policy, value (wdl), points, opp_points -- keinen Mondkopf,
kein ownership, kein endgame. Dieses Werkzeug baut ein KLEINES, zufaellig
initialisiertes Entity-Netz dieser Form und exportiert es ueber denselben
Exportweg wie jeder Checkpoint (`export_onnx._export_2d_graph`). Der Rust-Test
`net_mcts::tests::k7_net_without_moon_loads_and_searches` laedt es und sucht.

Deterministisch (Seed 20261130); ein Neubau ist nur noetig, wenn sich der
Exportweg oder die Eingangsbreiten aendern.

  python -X utf8 tools/build_nomoon_test_onnx.py
"""
import pathlib
import shutil
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "engine" / "py"))

import torch  # noqa: E402

import export_onnx  # noqa: E402
from config import INPUT_SIZE, NUM_ACTIONS  # noqa: E402
from neural_net import NUM_PLANES_CHANNELS, MosaicEntityNet  # noqa: E402

OUT = ROOT / "engine" / "tests" / "fixtures" / "net_k7_nomoon.onnx"


def main() -> None:
    torch.manual_seed(20261130)
    model = MosaicEntityNet(input_size=INPUT_SIZE, num_actions=NUM_ACTIONS, hidden_size=32,
                            policy_hidden=32, value_hidden=16, opp_points_head=True,
                            value_head_variant="wdl", d_model=8, entity_layers=1,
                            entity_heads=2).eval()
    assert model.output_names() == ["policy", "value", "points", "value_wdl_logits", "opp_points"]
    with tempfile.TemporaryDirectory() as tmp:
        export_onnx.MODELS_DIR = pathlib.Path(tmp)
        path = export_onnx._export_2d_graph("k7_nomoon", model, NUM_PLANES_CHANNELS, 8, 1,
                                            INPUT_SIZE, 32, 13)
        OUT.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(path, OUT)
    print(f"geschrieben: {OUT.relative_to(ROOT)} ({OUT.stat().st_size} Bytes)")


if __name__ == "__main__":
    main()
