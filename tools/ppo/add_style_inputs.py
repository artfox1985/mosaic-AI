# -*- coding: utf-8 -*-
"""tools/ppo/add_style_inputs.py -- zwei Stil-Spalten an die Flach-Eingabe eines Checkpoints haengen
(PREREG_entity_closeout_arms.md, Arm B: margin_beta und Huellengewicht als Eingabe).

Die neuen Spalten von `flat_branch.0.weight` bekommen NULL-Gewichte: das Netz rechnet damit auf jedem
Stilwert exakt wie das Original, bis das Training sie bewegt (wie `widen_flat_input.py`). PPO-Zustand
(`ppo`, `optimizer_state`) wird entfernt; der Arm startet mit `--start-checkpoint` auf der Ausgabe.

    python -X utf8 -u tools/ppo/add_style_inputs.py --src evaluations/artifacts/ppo_k2_cont/ppo_u04374.pth \
        --dst evaluations/artifacts/closeout/B/start_u04374_style.pth
"""
from __future__ import annotations

import argparse
import pathlib

import torch

STYLE_COLUMNS = 2
KEY = "flat_branch.0.weight"


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--src", required=True)
    ap.add_argument("--dst", required=True)
    args = ap.parse_args(argv)
    dst = pathlib.Path(args.dst)
    if dst.exists():
        raise SystemExit(f"{dst} existiert schon")
    ck = torch.load(args.src, map_location="cpu", weights_only=False)
    w = ck["model_state"][KEY]
    ck["model_state"][KEY] = torch.cat([w, torch.zeros(w.shape[0], STYLE_COLUMNS, dtype=w.dtype)], dim=1)
    ck["input_size"] = int(w.shape[1]) + STYLE_COLUMNS  # wie widen_flat_input.py:142
    for k in ("ppo", "optimizer_state"):
        ck.pop(k, None)
    ck["style_inputs"] = {"columns": ["margin_beta", "hull_w"], "from": str(args.src).replace("\\", "/"),
                          "flat_width_before": int(w.shape[1])}
    dst.parent.mkdir(parents=True, exist_ok=True)
    torch.save(ck, str(dst))
    print(f"{KEY}: {tuple(w.shape)} -> {tuple(ck['model_state'][KEY].shape)}; {dst}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
