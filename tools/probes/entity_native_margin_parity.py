"""Ast M, Stufe M2: native Entity-Inferenz gegen PyTorch, Margin- und WDL-Kopf.

Auftrag 2026-12-02 (PREREG_entity_value_target.md, "Bau M2"). Je Checkpoint:

1. PyTorch-Modell aus dem `.pth` (`build_model_from_checkpoint`, eval-Modus).
2. ONNX-Export in ein temporaeres Verzeichnis mit denselben Argumenten wie
   `export_onnx._export_2d_graph` (Eingaenge `planes`/`state`, Ausgangsnamen aus
   `model.output_names()`, dynamische Batch-Achse, opset 13, dynamo=False). Kein Aufruf
   von export_onnx selbst: der schreibt fest nach models/.
3. Zustaende aus ECHTEN Partien (Korpus wie `entity_infer_parity_bench.py`), Merkmale
   ueber die Rust-JSON-Route.
4. Native Ausgaben ueber `mosaic_rust.entity_native_eval_json` (erzwungen nativ, mit
   Lade-Selbstpruefung gegen tract), PyTorch auf denselben Merkmalen.

Verglichen je Zeile: `value`, beim Margin-Kopf `value_p`, `value_eu` und bei A1
`value_p_main`, `value_eu_main` (PyTorch-Ausgaenge gleichen Namens), dazu policy, points,
opp_points und der tract-Wert `value`. A1: der gelesene Block muss der Runde des
Zustands entsprechen (R1..R4 Block r, sonst Hauptausgang).

Toleranz VOR der Messung: 1e-3 absolut je Ausgabewert, dieselbe wie die
Lade-Selbstpruefung (`net.rs` ENTITY_NATIVE_SELFCHECK_TOL) und die Paritaet in
`PREREG_entity_search_generations.md` par.10.12. Begruendung: der native Pfad rechnet
mit anderer Summationsreihenfolge, eingefalteter BatchNorm und eigener exp-Naeherung in
der Attention (entity_infer.rs Modulkopf); ein Fehler im Margin-Teil (falscher Bereich,
falsches m_now, falscher Block) verschiebt V um Groessenordnungen mehr (ein Punkt
Verschiebung von m_now aendert V_EU um bis zu 0,0625).

Braucht ein Wheel MIT `entity_native_eval_json` (Bau M2). Aufruf (exklusiv, keine
Nebenlast):
    python -X utf8 -u tools/probes/entity_native_margin_parity.py
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "engine" / "py"))
sys.path.insert(0, str(ROOT / "tools" / "probes"))

import numpy as np  # noqa: E402
import torch  # noqa: E402

import mosaic_rust as mr  # noqa: E402
from config import FLAT_ROUND_INDEX, FLAT_ROUND_SCALE  # noqa: E402
from entity_infer_parity_bench import CORPUS_GLOB, collect_states, features_for  # noqa: E402
from neural_net import named_outputs  # noqa: E402
sys.path.insert(0, str(ROOT / "tools"))
# Kennt parametrische Rundenbloecke (PREREG_entity_round_result_heads.md par.10); ohne sie derselbe Bau wie
# `neural_net.build_model_from_checkpoint`.
from round_block_forms import build_model_from_checkpoint_with_round_blocks  # noqa: E402

TOLERANCE = 1e-3
DEFAULT_CHECKPOINTS = [
    "models/alphazero_g1-b28_ep2.pth",
    "models/alphazero_g1-b37_ep3.pth",
    "models/alphazero_g1-b04_brierbest.pth",
]


def export_temp_onnx(model, out_path: Path) -> None:
    """Export wie `export_onnx._export_2d_graph` (ohne Referenzdatei)."""
    planes_channels = model.conv.in_channels
    out_names = model.output_names()
    dyn_axes = {"planes": {0: "batch"}, "state": {0: "batch"}}
    dyn_axes.update({n: {0: "batch"} for n in out_names})
    dummy_planes = torch.zeros(1, planes_channels, 6, 6, dtype=torch.float32)
    dummy_flat = torch.zeros(1, model.input_size, dtype=torch.float32)
    torch.onnx.export(model, (dummy_planes, dummy_flat), str(out_path), input_names=["planes", "state"],
                      output_names=out_names, dynamic_axes=dyn_axes, opset_version=13, dynamo=False)
    # g2-b13 Weg B: dieselbe Metadaten-Kennung wie export_onnx, sonst laedt Rust ein v1-Netz als Legacy.
    from export_onnx import (write_entity_row_info_metadata, write_input_rescale_metadata,
                             write_round_block_param_metadata, write_shared_items_metadata,
                             write_value_head_param_metadata)
    write_input_rescale_metadata(Path(out_path), model)
    # Schritt B (PREREG_entity_net_tiling.md par.4i-h-8): ohne Kennung laedt Rust die 16 Reihen-Kanaele nicht
    write_entity_row_info_metadata(Path(out_path), model)
    # g4-b25: ohne Kennung erwartet Rust den vollen Flachvektor (Fabriken und Kuppelplatten stehen in eigenen Tokens)
    write_shared_items_metadata(Path(out_path), model)
    write_round_block_param_metadata(Path(out_path), model)
    # g3-b09: parametrischer Wert-Hauptkopf am gemeinsamen Netz (nur mit Kopf, sonst nichts geschrieben)
    write_value_head_param_metadata(Path(out_path), model)


def max_abs(a, b) -> float:
    a = np.asarray(a, np.float64)
    b = np.asarray(b, np.float64)
    if a.shape != b.shape:
        return float("inf")
    d = np.abs(a - b)
    return float(np.nanmax(np.where(np.isnan(d), np.inf, d))) if d.size else 0.0


def widen_features(feats: np.ndarray, states: list, n_planes_values: int, input_size: int) -> np.ndarray:
    """Haengt an die Basis-Merkmale (Planes + 888 Flachwerte) die Zusatzbloecke an, die ein Netz der
    Breite `input_size` erwartet: Zwischenstufen-Block (g4, 299 Werte), Chip-Gedaechtnis (Ast C), dann offene Rundenabrechnung
    (`MOSAIC_MARGIN_NOW_BOOKED`), in der Reihenfolge der Python-Bauer
    (`pending_stage_features.append_pending_stage`, `chip_memory_features.append_chip_memory`, `margin_booked_features.append_margin_booked`). E4-Breiten
    (936 ff.) sind hier nicht vorgesehen: Abbruch."""
    base_flat = feats.shape[1] - n_planes_values
    if input_size == base_flat:
        return feats
    from chip_memory_features import append_chip_memory
    from margin_booked_features import append_margin_booked, width_without_margin_booked
    from pending_stage_features import append_pending_stage, width_without_pending_stage
    from neural_net import SOLVER_INPUT_VALUES, drop_solver_values, is_solver_free_width
    # S4-Variante (PREREG_entity_net_tiling.md par.4i-f, g3-b14): erst in der Bestandsbreite desselben
    # Layouts aufbauen, dann die 92 Loeser-Werte streichen, wie der Python-Encoder es tut.
    if is_solver_free_width(input_size):
        legacy = input_size + SOLVER_INPUT_VALUES
        wide = feats if legacy == base_flat else widen_features(feats, states, n_planes_values, legacy)
        rows = [np.concatenate([row[:n_planes_values],
                                np.asarray(drop_solver_values(list(row[n_planes_values:])), np.float32)])
                for row in wide]
        return np.stack(rows)
    no_booking = width_without_margin_booked(input_size)
    if width_without_pending_stage(no_booking) not in (base_flat, base_flat + 30):
        raise SystemExit(f"ABBRUCH: Breite {input_size} wird von der Sonde nicht unterstuetzt (Basis {base_flat})")
    rows = []
    for row, st in zip(feats, states):
        flat = list(row[n_planes_values:])
        flat = append_pending_stage(flat, st, input_size)
        flat = append_chip_memory(flat, st, no_booking)
        flat = append_margin_booked(flat, st, input_size)
        if len(flat) != input_size:
            raise SystemExit(f"ABBRUCH: Flachvektor {len(flat)} statt {input_size}")
        rows.append(np.concatenate([row[:n_planes_values], np.asarray(flat, np.float32)]))
    return np.stack(rows)


def native_row_buffer(feats: np.ndarray, engine_len: int) -> np.ndarray:
    """Zeilen fuer `entity_native_eval_json`: die Engine verlangt je Zeile
    `max(net.input_size(), NUM_PLANES_VALUES + INPUT_SIZE)` Werte (engine/src/lib.rs, entity_native_eval_json),
    also mindestens die Bestandsbreite. Eine schmalere S4-Zeile (Flach 798) wird hinten mit Nullen auf
    `engine_len` aufgefuellt. Gelesen werden die Nullen nie: nativ und tract schneiden den Flachteil als
    `s[NUM_PLANES_VALUES..NUM_PLANES_VALUES + flat]` (engine/src/net.rs native_outputs_for,
    split_planes_flat_batch_src)."""
    if feats.shape[1] >= engine_len:
        return feats
    pad = np.zeros((feats.shape[0], engine_len - feats.shape[1]), dtype=feats.dtype)
    return np.concatenate([feats, pad], axis=1)


def check_checkpoint(ckpt_path: str, feats: np.ndarray, n_planes_values: int, tmp: Path,
                     states: list | None = None) -> dict:
    ckpt = torch.load(str(ROOT / ckpt_path), map_location="cpu", weights_only=False)
    model, _enc = build_model_from_checkpoint_with_round_blocks(ckpt)
    model.eval()
    engine_len = feats.shape[1]  # Zeilenlaenge des Engine-Merkmalsbaus (Planes + Bestandsbreite)
    if states is not None and model.input_size != feats.shape[1] - n_planes_values:
        feats = widen_features(feats, states, n_planes_values, model.input_size)
    onnx_path = tmp / (Path(ckpt_path).stem + ".onnx")
    export_temp_onnx(model, onnx_path)
    c = model.conv.in_channels
    planes = torch.from_numpy(feats[:, : c * 36].reshape(-1, c, 6, 6).copy())
    flats = torch.from_numpy(feats[:, n_planes_values: n_planes_values + model.input_size].copy())
    with torch.no_grad():
        heads = named_outputs(model, model(planes, flats))
    heads = {k: v.numpy() for k, v in heads.items()}
    nat = json.loads(mr.entity_native_eval_json(str(onnx_path), native_row_buffer(feats, engine_len).reshape(-1).tolist(),
                                                feats.shape[0]))
    rows = nat["rows"]
    res: dict = {"checkpoint": ckpt_path, "native": nat["native"], "n_rows": len(rows), "max_abs": {}}
    res["max_abs"]["value"] = max_abs([r["value"] for r in rows], heads["value"].reshape(-1))
    res["max_abs"]["tract_value"] = max_abs([r["tract_value"] for r in rows], heads["value"].reshape(-1))
    res["max_abs"]["policy"] = max_abs([r["policy"] for r in rows], heads["policy"])
    res["max_abs"]["points"] = max_abs([r["points"] for r in rows], heads["points"].reshape(-1))
    if "opp_points" in heads:
        res["max_abs"]["opp_points"] = max_abs([r["opp_points"] for r in rows], heads["opp_points"].reshape(-1))
    is_margin = "margin_logits" in heads
    res["margin_head"] = is_margin
    if is_margin:
        if any(r["margin"] is None for r in rows):
            res["fehler"] = "nativ ohne Margin-Wertgroessen bei Margin-Netz"
        else:
            for f in ("value_p", "value_eu"):
                res["max_abs"][f] = max_abs([r["margin"][f] for r in rows], heads[f].reshape(-1))
            if "value_p_main" in heads:
                for f in ("value_p_main", "value_eu_main"):
                    res["max_abs"][f] = max_abs([r["margin"][f] for r in rows], heads[f].reshape(-1))
                rounds = np.round(flats[:, FLAT_ROUND_INDEX].numpy() * FLAT_ROUND_SCALE).astype(int)
                want_block = [int(r) if 1 <= r <= 4 else None for r in rounds]
                got_block = [r["margin"]["round_block"] for r in rows]
                res["block_falsch"] = int(sum(1 for a, b in zip(want_block, got_block) if a != b))
                res["zeilen_je_block"] = {str(k): int(sum(1 for b in got_block if b == k))
                                          for k in (1, 2, 3, 4, None)}
    elif any(r["margin"] is not None for r in rows):
        res["fehler"] = "nativ meldet Margin-Wertgroessen bei Nicht-Margin-Netz"
    worst = max(res["max_abs"].values())
    res["max_abs_gesamt"] = worst
    res["bestanden"] = bool(worst <= TOLERANCE and "fehler" not in res and res.get("block_falsch", 0) == 0)
    return res


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--checkpoints", nargs="+", default=DEFAULT_CHECKPOINTS)
    ap.add_argument("--n-states", type=int, default=600)
    ap.add_argument("--per-file", type=int, default=12)
    ap.add_argument("--out", default="evaluations/artifacts/entity_native_margin_parity.json")
    ap.add_argument("--corpus-glob", default=CORPUS_GLOB,
                    help="Korpus der Zustaende; fuer Chip-Gedaechtnis-Netze (g2-b14) einer mit "
                         "hidden_bonus_chip_kinds, etwa data/selfplay_g1-b58-policy_*.pkl")
    args = ap.parse_args()
    t_wall = time.time()
    t_cpu = time.process_time()
    print(f"Zustaende sammeln ({args.n_states}) ...", flush=True)
    states = collect_states(args.n_states, args.per_file, args.corpus_glob)
    feats, phases = features_for(states)
    n_planes_values = feats.shape[1] - len(mr.state_features_from_json(json.dumps(states[0])))
    rounds = {}
    for st in states:
        rounds[str(st.get("round_number"))] = rounds.get(str(st.get("round_number")), 0) + 1
    print(f"  {feats.shape[0]} Zustaende, Phasen {phases}, Runden {rounds}", flush=True)
    results = []
    with tempfile.TemporaryDirectory() as td:
        for i, ck in enumerate(args.checkpoints, 1):
            print(f"[{i}/{len(args.checkpoints)}] {ck} ...", flush=True)
            r = check_checkpoint(ck, feats, n_planes_values, Path(td), states)
            print(f"  {r['native']}", flush=True)
            print(f"  max_abs {json.dumps(r['max_abs'])} -> {'BESTANDEN' if r['bestanden'] else 'GERISSEN'}",
                  flush=True)
            results.append(r)
    wall = time.time() - t_wall
    out = {
        "auftrag": "PREREG_entity_value_target.md, Bau M2: native Margin-Inferenz gegen PyTorch",
        "zustaende": {"n": int(feats.shape[0]), "phasen": phases, "runden": rounds,
                      "grundmenge": f"Records des Korpus {args.corpus_glob}, "
                                    f"hoechstens {args.per_file} je Datei, alle Phasen"},
        "toleranz_abs": TOLERANCE,
        "einheit": "absolute Abweichung je Ausgabewert (value: 2V-1; value_p/value_eu: V in [0,1]; policy: Logit)",
        "ergebnisse": results,
        "bestanden": bool(all(r["bestanden"] for r in results)),
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - t_cpu, 1),
                     "threads": torch.get_num_threads(), "s_je_partie": None,
                     "hinweis": "keine Partien; Export, PyTorch- und native Auswertung je Checkpoint"},
    }
    Path(ROOT / args.out).write_text(json.dumps(out, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"Paritaet {'BESTANDEN' if out['bestanden'] else 'GERISSEN'}, Artefakt {args.out}", flush=True)


if __name__ == "__main__":
    os.chdir(ROOT)
    main()
