"""Wie stark aendern halb so grosse Gewichte (f16) die Ausgaben eines Entity-Netzes?

Offline-Sonde zu `evaluations/PREREG_native_kernel_wallclock.md`: rundet die Gewichte ab einer Mindestgroesse
(Kopfteil, `--min-values`) im ONNX auf f16 und zurueck, rechnet Original und gerundetes Netz mit ORT auf denselben
Spielstellungen und vergleicht. Aendert keine Datei des Netzes. Die Engine faltet BatchNorm in die Gewichte, bevor sie
runden wuerde; die Zahlen hier sind darum eine gute Naeherung, kein Bitbeleg fuer den Einbau.
"""
from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "probes"))

import mosaic_rust as mr  # noqa: E402
from entity_infer_parity_bench import collect_states, features_for, onnx_flat_width  # noqa: E402
from entity_native_margin_parity import widen_features  # noqa: E402

THREADS = 4


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--model", required=True)
    ap.add_argument("--corpus-glob", required=True)
    ap.add_argument("--n-states", type=int, default=600)
    ap.add_argument("--per-file", type=int, default=60)
    ap.add_argument("--min-values", type=int, default=20000, help="nur Gewichte mit mindestens so vielen Werten")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    t0, c0 = time.monotonic(), time.process_time()
    import onnx
    import onnxruntime as ort
    from onnx import numpy_helper

    model = onnx.load(str(ROOT / args.model))
    original = model.SerializeToString()
    rounded_layers = []
    for init in model.graph.initializer:
        w = numpy_helper.to_array(init)
        if w.dtype != np.float32 or w.ndim != 2 or w.size < args.min_values:
            continue
        r = w.astype(np.float16).astype(np.float32)
        if not np.isfinite(r).all():
            raise SystemExit(f"ABBRUCH: {init.name} passt nicht in f16")
        rounded_layers.append({"name": init.name, "shape": list(w.shape), "max_abs_weight": float(np.abs(w).max())})
        init.CopyFrom(numpy_helper.from_array(r, init.name))
    if not rounded_layers:
        raise SystemExit("ABBRUCH: keine Schicht getroffen")
    states = collect_states(args.n_states, args.per_file, args.corpus_glob)
    feats, phases = features_for(states)
    n_planes = len(mr.state_planes_from_json(json.dumps(states[0]))[0])
    width = onnx_flat_width(args.model)
    if width != feats.shape[1] - n_planes:
        feats = widen_features(feats, states, n_planes, width)
    outs = []
    for blob in (original, model.SerializeToString()):
        so = ort.SessionOptions()
        so.intra_op_num_threads = THREADS
        sess = ort.InferenceSession(blob, so, providers=["CPUExecutionProvider"])
        shape = {i.name: i.shape for i in sess.get_inputs()}
        c, flat = shape["planes"][1], shape["state"][1]
        feed = {"planes": feats[:, : c * 36].reshape(-1, c, 6, 6), "state": feats[:, n_planes: n_planes + flat]}
        names = [o.name for o in sess.get_outputs()]
        outs.append(dict(zip(names, sess.run(None, feed))))
        print(f"gerechnet: {len(outs)} von 2", flush=True)
    heads = {}
    for name, a in outs[0].items():
        d = np.abs(a.astype(np.float64) - outs[1][name])
        heads[name] = {"max_abs": float(d.max()), "mean_abs": float(d.mean()), "p99_abs": float(np.quantile(d, 0.99))}
    scale = {name: float(np.abs(a).mean()) for name, a in outs[0].items()}
    pol = next(k for k in outs[0] if "policy" in k)
    flips = int((outs[0][pol].argmax(1) != outs[1][pol].argmax(1)).sum())
    report = {
        "modell": args.model, "n_stellungen": len(states), "phasen": phases, "grundmenge": args.corpus_glob,
        "gerundete_schichten": rounded_layers, "abweichung_je_ausgang": heads,
        "mittlerer_betrag_je_ausgang": scale,
        "policy_argmax_wechsel_ohne_zugmaske": flips,
        "laufzeit": {"wanduhr_s": round(time.monotonic() - t0, 1), "cpu_s": round(time.process_time() - c0, 1),
                     "threads": THREADS, "s_je_partie": None},
    }
    Path(args.out).write_text(json.dumps(report, indent=2, ensure_ascii=False), encoding="utf-8")
    print(json.dumps({k: v for k, v in report.items() if k != "gerundete_schichten"}, ensure_ascii=False), flush=True)
    print(f"{len(rounded_layers)} Schichten:", [(x['name'], x['shape']) for x in rounded_layers], flush=True)


if __name__ == "__main__":
    main()
