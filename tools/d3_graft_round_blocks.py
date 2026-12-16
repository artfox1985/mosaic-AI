# -*- coding: utf-8 -*-
"""Arm D3 Stufe 1 (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): setzt die Rundenbloecke des
eingefrorenen Basisnetzes in den Gesamt-Checkpoint zurueck (`tiling_module.graft_frozen_base_keys`).

    python -X utf8 tools/d3_graft_round_blocks.py --combined g3-b24s1_t1 --base g3-b18s1 --out g3-b24s1_t1rb

Schreibt models/alphazero_<out>.pth (Abbruch, wenn die Datei schon da ist)."""
import argparse
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(ROOT / "engine" / "py"), str(ROOT)]
import torch  # noqa: E402
from tiling_module import graft_frozen_base_keys  # noqa: E402


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--combined", required=True)
    ap.add_argument("--base", required=True)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    target = ROOT / "models" / f"alphazero_{a.out}.pth"
    if target.exists():
        raise SystemExit(f"ABBRUCH: {target.name} existiert")
    ck = torch.load(ROOT / "models" / f"alphazero_{a.combined}.pth", map_location="cpu", weights_only=False)
    base = torch.load(ROOT / "models" / f"alphazero_{a.base}.pth", map_location="cpu", weights_only=False)
    state, added = graft_frozen_base_keys(ck["model_state"], base["model_state"])
    ck = dict(ck, model_state=state, version=a.out, grafted_from={"base": a.base, "keys": added})
    torch.save(ck, target)
    print(f"{target.name}: {len(added)} Schluessel aus {a.base} eingesetzt: {added}")


if __name__ == "__main__":
    main()
