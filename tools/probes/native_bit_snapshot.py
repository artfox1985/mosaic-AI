"""Bit-Schnappschuss der nativen Entity-Inferenz ueber das installierte Wheel (vor/nach einem Umbau).

Zweck: nach einem Umbau von `engine/src/entity_infer.rs` belegen, dass der Bestandspfad dieselben
Zahlen rechnet. Einmal mit dem ALTEN Wheel schreiben (`--write`), nach dem Wheel-Neubau mit
`--compare` gegen dieselbe Datei pruefen. Verglichen wird die JSON-Antwort von
`mosaic_rust.entity_native_eval_json` (erzwungen nativ) Zeile fuer Zeile auf exakte Gleichheit
der ausgegebenen Zahlen; die Beschreibung des Netzes (`native`) und die tract-Vergleichswerte der
Lade-Selbstpruefung werden berichtet, entscheiden aber nicht.

Zustaende wie `entity_native_margin_parity.py` (echte Partien des Korpus, feste Auswahl), auf die
Eingangsbreite des jeweiligen Checkpoints geweitet.

Aufruf (kurz, CPU; nicht neben einer Messung):
    python -X utf8 -u tools/probes/native_bit_snapshot.py --write  --versions g2-b28s1 g2-b25s1 g1-b58
    python -X utf8 -u tools/probes/native_bit_snapshot.py --compare --versions g2-b28s1 g2-b25s1 g1-b58
Erwartet je Version models/alphazero_<version>.pth (Eingangsbreite) und das ONNX
models/alphazero_<version><suffix>.onnx (`--onnx-suffix`, Standard `_leafeu`, mit Rueckfall auf
das ONNX ohne Suffix).
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "engine" / "py"))
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "tools" / "probes"))

import torch  # noqa: E402

import mosaic_rust as mr  # noqa: E402
from entity_infer_parity_bench import CORPUS_GLOB, collect_states, features_for  # noqa: E402
from entity_native_margin_parity import widen_features  # noqa: E402

DEFAULT_OUT = "evaluations/artifacts/native_bit_snapshot.json"


def input_size_of(version: str) -> int:
    """Eingangsbreite des Flach-Zweigs aus dem Checkpoint (Feld `input_size`)."""
    ckpt = torch.load(ROOT / f"models/alphazero_{version}.pth", map_location="cpu", weights_only=False)
    return int(ckpt["input_size"])


def onnx_of(version: str, suffix: str) -> str:
    for cand in (f"models/alphazero_{version}{suffix}.onnx", f"models/alphazero_{version}.onnx"):
        if (ROOT / cand).exists():
            return cand
    raise SystemExit(f"ABBRUCH: kein ONNX fuer {version}")


def snapshot(version: str, suffix: str, feats, states, n_planes_values: int) -> dict:
    onnx = onnx_of(version, suffix)
    f = widen_features(feats, states, n_planes_values, input_size_of(version))
    res = json.loads(mr.entity_native_eval_json(onnx, f.reshape(-1).tolist(), f.shape[0]))
    rows = [{k: v for k, v in r.items() if not k.startswith("tract")} for r in res["rows"]]
    return {"onnx": onnx, "native": res["native"], "n_rows": len(rows), "rows": rows}


def main() -> int:
    ap = argparse.ArgumentParser()
    mode = ap.add_mutually_exclusive_group(required=True)
    mode.add_argument("--write", action="store_true")
    mode.add_argument("--compare", action="store_true")
    ap.add_argument("--versions", nargs="+", required=True)
    ap.add_argument("--onnx-suffix", default="_leafeu")
    ap.add_argument("--n-states", type=int, default=64)
    ap.add_argument("--per-file", type=int, default=8)
    ap.add_argument("--corpus-glob", default=CORPUS_GLOB)
    ap.add_argument("--out", default=DEFAULT_OUT)
    args = ap.parse_args()
    t0 = time.time()
    states = collect_states(args.n_states, args.per_file, args.corpus_glob)
    feats, _phases = features_for(states)
    n_planes_values = feats.shape[1] - len(mr.state_features_from_json(json.dumps(states[0])))
    snaps = {}
    for v in args.versions:
        snaps[v] = snapshot(v, args.onnx_suffix, feats, states, n_planes_values)
        print(f"  {v}: {snaps[v]['n_rows']} Zeilen, {snaps[v]['native']}", flush=True)
    path = ROOT / args.out
    if args.write:
        path.write_text(json.dumps({"n_states": len(states), "snapshots": snaps}, ensure_ascii=False),
                        encoding="utf-8")
        print(f"Schnappschuss geschrieben: {args.out} ({time.time() - t0:.1f} s)", flush=True)
        return 0
    old = json.loads(path.read_text(encoding="utf-8"))["snapshots"]
    ok = True
    for v in args.versions:
        a, b = old[v]["rows"], snaps[v]["rows"]
        diff = sum(1 for x, y in zip(a, b) if x != y) + abs(len(a) - len(b))
        same_desc = old[v]["native"] == snaps[v]["native"]
        print(f"  {v}: {len(b)} Zeilen, abweichend {diff}, Beschreibung gleich: {same_desc}", flush=True)
        ok = ok and diff == 0
    print("BITGLEICH" if ok else "ABWEICHUNG", flush=True)
    return 0 if ok else 1


if __name__ == "__main__":
    os.chdir(ROOT)
    sys.exit(main())
