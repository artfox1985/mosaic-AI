# -*- coding: utf-8 -*-
"""Arm D3 (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): laedt die Engine das Gesamtnetz (Tiling-Modul vor dem
Basisnetz, mit Rundenbloecken, Blattform eu) nativ und rechnet sie wie PyTorch? 200 Zustaende aus dem g2-Korpus,
Toleranz wie entity_native_margin_parity (par.TOLERANCE).

    python -X utf8 tools/probes/tiling_module_native_check.py --version g3-b24s1_t1rb --onnx models/alphazero_g3-b24s1_t1rb_leafeu.onnx --out <json>
"""
import json, os, sys, time
from pathlib import Path
import argparse
ap = argparse.ArgumentParser()
ap.add_argument("--version", required=True)
ap.add_argument("--onnx", required=True)
ap.add_argument("--out", required=True)
_a = ap.parse_args()
ROOT = Path(__file__).resolve().parents[2]
os.chdir(ROOT)
for p in (ROOT, ROOT / "engine" / "py", ROOT / "tools" / "probes", ROOT / "tools"):
    sys.path.insert(0, str(p))
os.environ.setdefault("MOSAIC_CHIP_MEMORY_FEATURES", "1")
import numpy as np, torch
import mosaic_rust as mr
import entity_native_margin_parity as par
from entity_infer_parity_bench import collect_states, features_for
from round_block_forms import build_model_from_checkpoint_with_round_blocks
import export_onnx as ex
from tiling_module import split_combined_state
from neural_net import drop_solver_values

version, onnx_path = _a.version, _a.onnx
t0 = time.time()
ckpt = torch.load(f"models/alphazero_{version}.pth", map_location="cpu", weights_only=False)
bstate, tstate = split_combined_state(ckpt["model_state"])
base, _ = build_model_from_checkpoint_with_round_blocks(dict(ckpt, model_state=bstate))
base.eval()
ex._apply_margin_leaf_mode(base, version, "eu")
net, free = ex._wrap_tiling_module(base, tstate)
states = collect_states(200, 12, "data/selfplay_g2-b90s1-dice-v2-r1_*.pkl")
feats, phases = features_for(states)
npv = feats.shape[1] - len(mr.state_features_from_json(json.dumps(states[0])))
engine_len = feats.shape[1]
wide = par.widen_features(feats, states, npv, base.input_size)
rows = np.stack([np.concatenate([r[:npv], np.asarray(drop_solver_values(list(r[npv:])), np.float32)]) for r in wide])
c = base.conv.in_channels
planes = torch.from_numpy(rows[:, :c * 36].reshape(-1, c, 6, 6).copy())
flats = torch.from_numpy(rows[:, npv:npv + free].copy())
with torch.no_grad():
    heads = {k: v.numpy() for k, v in par.named_outputs(net, net(planes, flats)).items()}
nat = json.loads(mr.entity_native_eval_json(onnx_path, par.native_row_buffer(rows, engine_len).reshape(-1).tolist(), rows.shape[0]))
r = nat["rows"]
res = {"native": nat["native"], "n": len(r), "breite_flach": free, "phasen": phases, "max_abs": {
    "value": par.max_abs([x["value"] for x in r], heads["value"].reshape(-1)),
    "tract_value": par.max_abs([x["tract_value"] for x in r], heads["value"].reshape(-1)),
    "policy": par.max_abs([x["policy"] for x in r], heads["policy"]),
    "points": par.max_abs([x["points"] for x in r], heads["points"].reshape(-1))}}
if r and r[0].get("margin"):
    for f in ("value_p", "value_eu"):
        res["max_abs"][f] = par.max_abs([x["margin"][f] for x in r], heads[f].reshape(-1))
res["bestanden"] = max(res["max_abs"].values()) <= par.TOLERANCE
res["wanduhr_s"] = round(time.time() - t0, 1)
Path(_a.out).write_text(json.dumps(res, indent=1, ensure_ascii=False), encoding="utf-8")
print(json.dumps(res, indent=1, ensure_ascii=False))
