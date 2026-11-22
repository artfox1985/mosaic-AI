"""Lade-Test fuer die Entity-Architektur (PREREG_entity_attention_architecture.md par.5 Stufe 0,
par.8 Frage 1): exportiert UNTRAINIERTE Mini-Entity-Netze nach ONNX, damit
`engine/examples/entity_tract_smoke.rs` pruefen kann, ob tract sie laedt, ob die Ausgaben zu
PyTorch passen und wie teuer ein Aufruf gegen Tessas 2D-Netz ist.

Bauform (Plan par.3.2, hier nur als Geruest): Tokens [batch, T, D_TOKEN] plus Flachvektor
[batch, 888]; je Token eine lineare Einbettung auf d, Pre-LN-Encoder-Schichten mit
selbstgeschriebener Attention aus MatMul und Softmax (keine fusionierten Torch-Operatoren, damit
der Export nur Grundoperationen enthaelt), Mittel- und Max-Pooling, Fusion mit dem Flach-Zweig,
Koepfe policy (414), value (3, WDL), points (1). Kein Training; die Gewichte sind zufaellig.

Je Variante werden geschrieben: `<name>.onnx` und `<name>_ref.json` (fester Eingang Batch 2 plus
PyTorch-Ausgaben, fuer den Paritaetsvergleich in Rust).

Aufruf:
    python -X utf8 -u tools/probes/entity_tract_smoke_export.py
"""
from __future__ import annotations

import json
import math
import os
import sys
import time

import torch
import torch.nn as nn

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT_DIR = os.path.join(ROOT, "evaluations", "artifacts", "entity_tract_smoke")
FLAT = 888          # Flachvektor wie Tessa (ONNX-Input "state")
D_TOKEN = 32        # Merkmale je Token, Null-aufgefuellt (Plan par.3.2: festes [T, D_max])
NUM_ACTIONS = 414
HIDDEN = 512
OPSET = 13          # wie export_onnx.py (Default --opset 13)

VARIANTS = [
    # name, Tokens, Breite d, Schichten, Attention-Koepfe
    ("entity_t44_d64_l2", 44, 64, 2, 4),
    ("entity_t44_d64_l3", 44, 64, 3, 4),
    ("entity_t98_d64_l2", 98, 64, 2, 4),
    ("entity_t98_d64_l3", 98, 64, 3, 4),
]


class Attention(nn.Module):
    def __init__(self, d: int, heads: int):
        super().__init__()
        self.h, self.dk = heads, d // heads
        self.qkv = nn.Linear(d, 3 * d)
        self.out = nn.Linear(d, d)

    def forward(self, x):
        b, t, d = x.shape
        q, k, v = self.qkv(x).chunk(3, dim=-1)
        q = q.reshape(b, t, self.h, self.dk).transpose(1, 2)
        k = k.reshape(b, t, self.h, self.dk).transpose(1, 2)
        v = v.reshape(b, t, self.h, self.dk).transpose(1, 2)
        a = torch.softmax(torch.matmul(q, k.transpose(-2, -1)) / math.sqrt(self.dk), dim=-1)
        y = torch.matmul(a, v).transpose(1, 2).reshape(b, t, d)
        return self.out(y)


class Block(nn.Module):
    def __init__(self, d: int, heads: int):
        super().__init__()
        self.n1, self.n2 = nn.LayerNorm(d), nn.LayerNorm(d)
        self.att = Attention(d, heads)
        self.ff = nn.Sequential(nn.Linear(d, 2 * d), nn.ReLU(), nn.Linear(2 * d, d))

    def forward(self, x):
        x = x + self.att(self.n1(x))
        return x + self.ff(self.n2(x))


class EntitySmokeNet(nn.Module):
    def __init__(self, tokens: int, d: int, layers: int, heads: int):
        super().__init__()
        self.embed = nn.Linear(D_TOKEN, d)
        self.type_embed = nn.Parameter(torch.randn(1, tokens, d) * 0.02)
        self.blocks = nn.ModuleList([Block(d, heads) for _ in range(layers)])
        self.norm = nn.LayerNorm(d)
        self.flat = nn.Sequential(nn.Linear(FLAT, HIDDEN), nn.ReLU())
        self.fuse = nn.Sequential(nn.Linear(2 * d + HIDDEN, HIDDEN), nn.ReLU())
        self.policy = nn.Linear(HIDDEN, NUM_ACTIONS)
        self.value = nn.Linear(HIDDEN, 3)
        self.points = nn.Linear(HIDDEN, 1)

    def forward(self, tokens, state):
        x = self.embed(tokens) + self.type_embed
        for blk in self.blocks:
            x = blk(x)
        x = self.norm(x)
        pooled = torch.cat([x.mean(dim=1), x.max(dim=1).values], dim=-1)
        h = self.fuse(torch.cat([pooled, self.flat(state)], dim=-1))
        return self.policy(h), torch.softmax(self.value(h), dim=-1), torch.tanh(self.points(h))


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    torch.manual_seed(20261122)
    summary = []
    for name, t, d, layers, heads in VARIANTS:
        net = EntitySmokeNet(t, d, layers, heads).eval()
        n_params = sum(p.numel() for p in net.parameters())
        tok = torch.randn(2, t, D_TOKEN)
        st = torch.randn(2, FLAT)
        with torch.no_grad():
            pol, val, pts = net(tok, st)
            reps, t0 = 50, time.perf_counter()
            for _ in range(reps):
                net(tok[:1], st[:1])
            torch_ms = (time.perf_counter() - t0) / reps * 1000
        path = os.path.join(OUT_DIR, f"{name}.onnx")
        torch.onnx.export(
            net, (tok, st), path,
            input_names=["tokens", "state"],
            output_names=["policy", "value", "points"],
            dynamic_axes={"tokens": {0: "batch"}, "state": {0: "batch"}, "policy": {0: "batch"},
                          "value": {0: "batch"}, "points": {0: "batch"}},
            opset_version=OPSET, dynamo=False,
        )
        ref = {"name": name, "tokens_shape": [2, t, D_TOKEN], "state_shape": [2, FLAT],
               "tokens": tok.flatten().tolist(), "state": st.flatten().tolist(),
               "policy": pol.flatten().tolist(), "value": val.flatten().tolist(),
               "points": pts.flatten().tolist()}
        with open(os.path.join(OUT_DIR, f"{name}_ref.json"), "w", encoding="utf-8") as f:
            json.dump(ref, f)
        row = {"name": name, "tokens": t, "d": d, "layers": layers, "heads": heads,
               "params": n_params, "onnx_bytes": os.path.getsize(path),
               "torch_cpu_ms_batch1": round(torch_ms, 3), "torch_threads": torch.get_num_threads()}
        summary.append(row)
        print(json.dumps(row), flush=True)
    with open(os.path.join(OUT_DIR, "export_summary.json"), "w", encoding="utf-8") as f:
        json.dump({"opset": OPSET, "d_token": D_TOKEN, "flat": FLAT, "varianten": summary}, f, indent=1)


if __name__ == "__main__":
    sys.exit(main())
