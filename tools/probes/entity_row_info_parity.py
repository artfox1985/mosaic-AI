# -*- coding: utf-8 -*-
"""Paritaet der Reihen-Info am Zell-Token (Schritt B, PREREG_entity_net_tiling.md par.4i-h-8) auf echten
Cache-Zeilen: Torch gegen ONNX Runtime und Torch gegen den nativen Pfad (`entity_infer.rs`).

Schritt 1 (`export`): ein ZUFAELLIG initialisiertes Netz in der Bauform der Rezeptklasse b20/b30 (loeserfreie
Breite 828, d_model 48, 2 Bloecke, 4 Koepfe, Margin-Kopf, parametrischer Hauptkopf logistic, input_rescale v1,
opp_points) mit `entity_row_info`; die 16 Reihen-Spalten von `conv.embed` zufaellig (nicht 0), BatchNorm-
Statistik nicht trivial. Export ueber `export_onnx._export_2d_graph` in `--out-dir` (NICHT nach models/).
Zeilen: `--n` Zeilen aus dem loeserfreien Cache (Standard `data/.cache_g3_52k_chip1_nosolver.h5`, Zeilen
zufaellig mit festem Seed). Gerechnet werden Torch (CPU) und onnxruntime; die Zeilen gehen roh (f32, je Zeile
79*36 + 828 Werte) nach `rows.bin`, die Torch-Ausgaben (policy, value, points je Zeile) nach `torch.bin`.

Schritt 2 (`native`): das Gegenstueck im Rust-Test (aus `engine/`, Python-DLL im PATH)::

    ROWINFO_DUMP_MODEL=<out-dir>/alphazero_<name>.onnx ROWINFO_DUMP_ROWS=<out-dir>/rows.bin \\
    ROWINFO_DUMP_OUT=<out-dir>/native.bin cargo test --release --lib dump_row_info_native -- --ignored

Schritt 3 (`compare`): liest `native.bin` und `torch.bin`, meldet die groesste Abweichung je Ausgabe.

Aufruf: python -X utf8 tools/probes/entity_row_info_parity.py export|compare --out-dir <verzeichnis>
"""
from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path

import numpy as np
import torch

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "tools"))

import export_onnx  # noqa: E402
import neural_net as nn_  # noqa: E402
from runtime_block import laufzeit_block  # noqa: E402

NAME = "rowinfo_parity"
FLAT_WIDTH = 828
DEFAULT_CACHE = "data/.cache_g3_52k_chip1_nosolver.h5"
NET_KWARGS = dict(input_size=FLAT_WIDTH, d_model=48, entity_layers=2, entity_heads=4, opp_points_head=True,
                  value_head_variant="margin", margin_target="rest", margin_leaf_mode="p",
                  input_rescale_v1=True, value_head_param="logistic", entity_row_info=True)


def build_net(seed: int = 20261218):
    torch.manual_seed(seed)
    net = nn_.MosaicEntityNet(**NET_KWARGS)
    g = torch.Generator().manual_seed(seed + 1)
    with torch.no_grad():
        w = net.conv.embed.weight
        w[:, nn_.NUM_PLANES_CHANNELS:] = torch.randn(w.shape[0], 16, generator=g) * 0.5
        for m in net.modules():
            if isinstance(m, torch.nn.BatchNorm1d):
                m.running_mean.copy_(torch.randn(m.running_mean.shape, generator=g) * 0.3)
                m.running_var.copy_(torch.rand(m.running_var.shape, generator=g) + 0.5)
    return net.eval()


def load_rows(cache: str, n: int, seed: int):
    import h5py
    with h5py.File(cache, "r") as f:
        total = f["states"].shape[0]
        idx = np.sort(np.random.default_rng(seed).choice(total, size=n, replace=False))
        states = torch.from_numpy(f["states"][idx].astype(np.float32))
        packed = torch.from_numpy(f["planes_packed"][idx])
    planes = nn_.unpack_planes_batch(packed).float()
    return planes, states, idx


def cmd_export(a) -> None:
    t0, c0 = time.monotonic(), time.process_time()
    out_dir = Path(a.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    net = build_net()
    planes, flat, idx = load_rows(a.cache, a.n, a.seed)
    print(f"{planes.shape[0]} Zeilen, Planes {tuple(planes.shape)}, Flach {tuple(flat.shape)} "
          f"(Cache {a.cache})", flush=True)
    ckpt = {"model_state": net.state_dict(), "hidden_size": 512, "input_rescale": nn_.INPUT_RESCALE_V1}
    torch.save(ckpt, str(out_dir / f"alphazero_{NAME}.pth"))
    export_onnx.MODELS_DIR = out_dir
    onnx_path = export_onnx.export(NAME, opset=13)
    names = net.output_names()
    with torch.no_grad():
        ref = net(planes, flat)
    heads = dict(zip(names, ref))
    import onnxruntime as ort
    sess = ort.InferenceSession(str(onnx_path))
    got = sess.run(None, {"planes": planes.numpy(), "state": flat.numpy()})
    worst = {n: float((torch.as_tensor(g) - r).abs().max()) for n, g, r in zip(names, got, ref)}
    print("Torch gegen ONNX Runtime, max. Abweichung je Ausgang:", json.dumps(worst), flush=True)
    rows = torch.cat([planes.reshape(planes.shape[0], -1), flat], dim=1).numpy().astype("<f4")
    (out_dir / "rows.bin").write_bytes(rows.tobytes())
    tor = torch.cat([heads["policy"], heads["value"], heads["points"]], dim=1).numpy().astype("<f4")
    (out_dir / "torch.bin").write_bytes(tor.tobytes())
    (out_dir / "meta.json").write_text(json.dumps({
        "n": int(planes.shape[0]), "policy_width": int(heads["policy"].shape[1]), "onnx": str(onnx_path),
        "ort_max_abs": worst, "cache": a.cache, "seed": a.seed,
        "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=torch.get_num_threads(), n_games=None)}, indent=1), encoding="utf-8")
    print(f"fertig: {out_dir}  ({time.monotonic() - t0:.1f} s); naechster Schritt: cargo-Test dump_row_info_native", flush=True)


def cmd_compare(a) -> None:
    out_dir = Path(a.out_dir)
    meta = json.loads((out_dir / "meta.json").read_text(encoding="utf-8"))
    width = meta["policy_width"] + 2
    tor = np.frombuffer((out_dir / "torch.bin").read_bytes(), dtype="<f4").reshape(meta["n"], width)
    nat = np.frombuffer((out_dir / "native.bin").read_bytes(), dtype="<f4").reshape(meta["n"], width)
    pw = meta["policy_width"]
    parts = {"policy": slice(0, pw), "value": slice(pw, pw + 1), "points": slice(pw + 1, pw + 2)}
    res = {k: float(np.abs(tor[:, s] - nat[:, s]).max()) for k, s in parts.items()}
    print(f"Torch gegen nativ auf {meta['n']} Zeilen, max. Abweichung:", json.dumps(res))


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd", choices=["export", "compare"])
    ap.add_argument("--out-dir", required=True)
    ap.add_argument("--cache", default=DEFAULT_CACHE)
    ap.add_argument("--n", type=int, default=1000)
    ap.add_argument("--seed", type=int, default=7)
    args = ap.parse_args()
    {"export": cmd_export, "compare": cmd_compare}[args.cmd](args)
