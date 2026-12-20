"""Eigene Entity-Inferenz gegen tract 0.23 und ONNX Runtime (CPU): Paritaet und Durchsatz.

Auftrag 2026-11-30 (PREREG_entity_search_generations.md par.10.12). Zustaende aus
ECHTEN Partien (Tessa-Korpus `selfplay_v35-b16-policy-s400_*`, Drafting- und
Tiling-Records), Merkmale ueber die Rust-JSON-Route (`state_planes_from_json` +
`state_features_from_json`), dann:

* Paritaet nativ gegen tract (`mosaic_rust.entity_infer_compare_json`): je Zeile
  Batch 1 und in Bloecken zu 32, max. absolute Abweichung je Kopf. Toleranz
  VOR der Messung festgelegt: 1e-3 absolut fuer policy-Logits, value, points,
  opp_points.
* Durchsatz einthreadig je Batchgroesse: tract, nativ (in Rust gemessen), ORT
  CPU (aus Python, `intra_op_num_threads=1`; enthaelt den Python-Aufrufaufwand
  je Aufruf, bei Batch 1 merklich).

Aufruf (exklusiv, keine Nebenlast):
    python -X utf8 -u tools/probes/entity_infer_parity_bench.py
"""
from __future__ import annotations

import argparse
import glob
import json
import os
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "engine" / "py"))

import numpy as np  # noqa: E402

import mosaic_rust as mr  # noqa: E402
from corpus_io import load_records  # noqa: E402

TOLERANCE = 1e-3
DEFAULT_MODEL = "models/alphazero_g1-b04_best.onnx"
CORPUS_GLOB = "data/selfplay_v35-b16-policy-s400_*.pkl"


def collect_states(n_target: int, per_file: int, corpus_glob: str = CORPUS_GLOB) -> list[dict]:
    """Je Datei hoechstens `per_file` Zustaende, gleichmaessig ueber die Records. `corpus_glob` anders als
    der Default braucht g2-b14: Netze mit Chip-Gedaechtnis lesen `hidden_bonus_chip_kinds`, das erst Records
    ab 3d3e0fcf tragen (der Tessa-Korpus des Defaults nicht)."""
    files = sorted(glob.glob(str(ROOT / corpus_glob)))
    if not files:
        raise SystemExit(f"ABBRUCH: kein Korpus unter {corpus_glob}")
    out: list[dict] = []
    for f in files:
        recs = load_records(f)
        states = [r["state"] for r in recs if isinstance(r, dict) and r.get("state")]
        if not states:
            continue
        step = max(1, len(states) // per_file)
        out.extend(states[::step][:per_file])
        if len(out) >= n_target:
            break
    if len(out) < n_target:
        raise SystemExit(f"ABBRUCH: nur {len(out)} Zustaende gesammelt, Ziel {n_target}")
    return out[:n_target]


def features_for(states: list[dict]) -> tuple[np.ndarray, dict]:
    rows = []
    phases: dict[str, int] = {}
    for st in states:
        sj = json.dumps(st)
        planes, _shape = mr.state_planes_from_json(sj)
        flat = mr.state_features_from_json(sj)
        rows.append(np.concatenate([np.asarray(planes, np.float32), np.asarray(flat, np.float32)]))
        ph = str(st.get("phase"))
        phases[ph] = phases.get(ph, 0) + 1
    return np.stack(rows), phases


def onnx_flat_width(model: str) -> int:
    """Breite des Flach-Eingangs `state` laut ONNX-Graph (ohne Gewichte zu laden)."""
    import onnx
    m = onnx.load(str(ROOT / model), load_external_data=False)
    for i in m.graph.input:
        if i.name == "state":
            return int(i.type.tensor_type.shape.dim[1].dim_value)
    raise SystemExit(f"ABBRUCH: {model} hat keinen Eingang 'state'")


def ort_bench(model: str, feats: np.ndarray, n_planes_values: int, batch_sizes: list[int],
              min_seconds: float) -> dict:
    try:
        import onnxruntime as ort
    except ImportError:
        return {"verfuegbar": False}
    so = ort.SessionOptions()
    so.intra_op_num_threads = 1
    so.inter_op_num_threads = 1
    so.graph_optimization_level = ort.GraphOptimizationLevel.ORT_ENABLE_ALL
    sess = ort.InferenceSession(str(ROOT / model), so, providers=["CPUExecutionProvider"])
    inp = {i.name: i.shape for i in sess.get_inputs()}
    c = inp["planes"][1]
    flat_n = inp["state"][1]
    planes = feats[:, : c * 36].reshape(-1, c, 6, 6)
    flats = feats[:, n_planes_values: n_planes_values + flat_n]
    res = {"verfuegbar": True, "version": ort.__version__, "intra_op_num_threads": 1, "batches": []}
    n = feats.shape[0]
    for b in batch_sizes:
        i = 0
        calls = 0
        t0 = time.perf_counter()
        while time.perf_counter() - t0 < min_seconds or calls < 3:
            idx = [(i + k) % n for k in range(b)]
            i += b
            sess.run(None, {"planes": planes[idx], "state": flats[idx]})
            calls += 1
        secs = time.perf_counter() - t0
        res["batches"].append({"batch": b, "evals_per_s": calls * b / secs,
                               "us_per_eval": secs * 1e6 / (calls * b), "calls": calls})
        print(f"  ORT CPU batch {b}: {calls * b / secs:,.0f} Auswertungen/s", flush=True)
    return res


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--model", default=DEFAULT_MODEL)
    ap.add_argument("--n-states", type=int, default=1200)
    ap.add_argument("--per-file", type=int, default=12)
    ap.add_argument("--min-seconds", type=float, default=3.0)
    ap.add_argument("--out", default="evaluations/artifacts/entity_infer_parity_bench.json")
    # 2026-12-08 (Buendel-Kurve): Defaults sind der Bestand.
    ap.add_argument("--batch-sizes", default="1,8,32",
                    help="Batchgroessen der Durchsatzmessung, kommagetrennt")
    ap.add_argument("--corpus-glob", default=CORPUS_GLOB,
                    help="Korpus der Zustaende (Netze mit Chip-Gedaechtnis brauchen juengere Records)")
    ap.add_argument("--skip-ort", action="store_true", help="ORT-CPU-Messung auslassen")
    args = ap.parse_args()
    t_wall = time.time()
    t_cpu = time.process_time()
    batch_sizes = [int(b) for b in args.batch_sizes.split(",") if b.strip()]
    if not batch_sizes or min(batch_sizes) < 1:
        raise SystemExit(f"ABBRUCH: --batch-sizes {args.batch_sizes!r} ungueltig")

    print(f"Zustaende sammeln ({args.n_states}) ...", flush=True)
    states = collect_states(args.n_states, args.per_file, args.corpus_glob)
    feats, phases = features_for(states)
    # 2026-12-08: Netze mit breiterem Flachvektor (Chip-Gedaechtnis, offene Rundenabrechnung) bekommen die
    # Zusatzbloecke (Muster der frueheren towers_parity-Sonde, E3 entfernt); Basisbreite = Bestand, dann unveraendert.
    n_planes_values = feats.shape[1] - len(mr.state_features_from_json(json.dumps(states[0])))
    input_size = onnx_flat_width(args.model)
    if input_size != feats.shape[1] - n_planes_values:
        from entity_native_margin_parity import widen_features
        feats = widen_features(feats, states, n_planes_values, input_size)
    print(f"  {feats.shape[0]} Zustaende, Phasen {phases}, Zeilenbreite {feats.shape[1]}", flush=True)

    print("Paritaet und Durchsatz nativ/tract ...", flush=True)
    rust = json.loads(mr.entity_infer_compare_json(
        str(ROOT / args.model), feats.reshape(-1).tolist(), feats.shape[0], batch_sizes, args.min_seconds))
    par = rust["parity_batch1"]
    worst = max(v["max_abs"] for v in par.values())
    worst = max(worst, rust["parity_batch32_max_abs"])
    for k, v in par.items():
        print(f"  {k}: max {v['max_abs']:.3e}, mittel {v['mean_abs']:.3e} (n={v['n_values']})", flush=True)
    for b in rust["bench_single_thread"]:
        p = b["paths"]
        print(f"  batch {b['batch']}: tract {p['tract']['evals_per_s']:,.0f}/s, "
              f"nativ {p['native']['evals_per_s']:,.0f}/s, "
              f"Faktor {p['native']['evals_per_s'] / p['tract']['evals_per_s']:.2f}", flush=True)

    print("ORT CPU ...", flush=True)
    ort_res = ({"verfuegbar": False, "hinweis": "--skip-ort"} if args.skip_ort
               else ort_bench(args.model, feats, n_planes_values, batch_sizes, args.min_seconds))

    wall = time.time() - t_wall
    out = {
        "auftrag": "PREREG_entity_search_generations.md par.10.12, eigene Entity-Inferenz",
        "modell": args.model,
        "zustaende": {"n": int(feats.shape[0]), "grundmenge": f"Records aus {args.corpus_glob}, "
                      f"hoechstens {args.per_file} je Datei, alle Phasen", "phasen": phases},
        "toleranz_abs": TOLERANCE,
        "paritaet": {"batch1_je_kopf": par, "batch32_max_abs": rust["parity_batch32_max_abs"],
                     "max_abs_gesamt": worst, "bestanden": bool(worst <= TOLERANCE),
                     "einheit": "absolute Abweichung je Ausgabewert (Logit bzw. Kopfwert)"},
        "nativ": rust["native"],
        "durchsatz_einthreadig": {"tract_und_nativ": rust["bench_single_thread"], "ort_cpu": ort_res,
                                  "einheit": "Netz-Auswertungen (Zustaende) je Sekunde, ein Thread"},
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - t_cpu, 1),
                     "threads": 1, "s_je_partie": None,
                     "hinweis": "keine Partien; Messschleifen je Pfad und Batch mindestens "
                                f"{args.min_seconds} s"},
    }
    Path(ROOT / args.out).write_text(json.dumps(out, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"Paritaet {'BESTANDEN' if worst <= TOLERANCE else 'GERISSEN'} (max {worst:.3e}), "
          f"Artefakt {args.out}", flush=True)


if __name__ == "__main__":
    os.chdir(ROOT)
    main()
