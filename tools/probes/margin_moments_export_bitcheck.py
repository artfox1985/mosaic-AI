"""Bitgleichheit des ONNX-Exports ohne Momente-Schalter (PREREG_entity_shared_base_towers.md
par.5d, Form-Feld, Teil 2).

Exportiert feste Checkpoints mit den Bestands-Exportwegen (tools/export_towers_onnx.py,
export_onnx.py) in ein eigenes Verzeichnis (export_onnx.MODELS_DIR wird nur fuer die AUSGABE
umgelenkt, die Checkpoints kommen weiter aus models/) und druckt die SHA256 je Datei. Einmal vor
und einmal nach einer Aenderung am Export laufen lassen, mit verschiedenem Etikett; die Hashes
muessen gleich sein. Ueberschreibt nichts unter models/.

    python -X utf8 -u tools/probes/margin_moments_export_bitcheck.py --tag before
"""
from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "engine" / "py"))
sys.path.insert(0, str(ROOT / "tools"))

import export_onnx  # noqa: E402

TOWERS_VERSIONS = ("g2-b35s1_p2row_ep1", "g2-b41s1")  # ohne bzw. mit A1-Rundenbloecken
SHARED_VERSIONS = ("g2-b28s1",)                       # gemeinsames Entity-Netz mit Margin-Kopf


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--tag", required=True, help="Unterverzeichnis, z.B. before / after")
    ap.add_argument("--out-root", default="data/probe_margin_moments/export_check")
    ap.add_argument("--only-shared", action="store_true",
                    help="nur die gemeinsamen Netze (SHARED_VERSIONS) exportieren")
    args = ap.parse_args()
    out_dir = ROOT / args.out_root / args.tag
    out_dir.mkdir(parents=True, exist_ok=False)  # nie in ein vorhandenes Verzeichnis schreiben
    export_onnx.MODELS_DIR = out_dir
    import export_towers_onnx as et  # nach dem Umlenken importiert, liest MODELS_DIR nur fuer .pth

    hashes = {}
    for v in (() if args.only_shared else TOWERS_VERSIONS):
        p = et.export(v, margin_leaf_mode="eu")
        hashes[p.name] = hashlib.sha256(p.read_bytes()).hexdigest()
        print(p.name, hashes[p.name], flush=True)
    import torch
    for v in SHARED_VERSIONS:
        # export_onnx.export liest das .pth aus MODELS_DIR; darum hier selbst laden.
        ckpt = torch.load(str(ROOT / "models" / f"alphazero_{v}.pth"), map_location="cpu")
        p = export_onnx._export_2d(v, ckpt, 13, False, "eu")
        hashes[p.name] = hashlib.sha256(p.read_bytes()).hexdigest()
        print(p.name, hashes[p.name], flush=True)
    (out_dir / "hashes.json").write_text(json.dumps(hashes, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
