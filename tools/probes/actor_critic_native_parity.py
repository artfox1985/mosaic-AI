"""g2-b30: native Inferenz des zusammengesetzten Netzes (Akteur und Kritiker) gegen PyTorch.

Gegenstueck zu `actor_critic_parity.py` (dort: tract-Pfad). Seit 2026-12-04 laedt die native
Entity-Inferenz auch das Akteur/Kritiker-ONNX aus `tools/export_actor_critic_onnx.py`
(`entity_infer.rs` `EntityNet::load_actor_critic`, `net.rs` `build_entity_native`). Diese Sonde
prueft, dass der native Pfad dasselbe liefert wie der Graph von `ActorCriticNet`:

1. `policy` nativ gleich der Policy des AKTEURS in PyTorch (`net.actor` allein).
2. `value`, `points`, `opp_points` und beim Margin-Kopf `value_p`, `value_eu`, bei A1
   `value_p_main`, `value_eu_main` nativ gleich denen des KRITIKERS in PyTorch (`net.critic` allein,
   Blattwert wie beim Export umgestellt, `build_actor_critic`).
3. Dieselben Groessen nativ gleich dem zusammengesetzten PyTorch-Modell (`ActorCriticNet`).
4. Nativer `value` gleich dem tract-`value` desselben ONNX (aus `entity_native_eval_json`).
5. A1: der gelesene Block passt zur Runde des Zustands (R1..R4 Block r, sonst Hauptausgang).
6. Gegenprobe, dass wirklich gemischt wurde: native Policy weicht von der des Kritikers ab,
   nativer `value` von dem des Akteurs (max. Abweichung ueber der Toleranz), und die native
   Beschreibung nennt "Akteur/Kritiker".

Native Ausgaben ueber `mosaic_rust.entity_native_eval_json` (erzwungen nativ, Lade-Selbstpruefung
gegen tract, Batch 1 je Zeile). Die Zeilen gehen in Stuecken zu `--chunk` hinein, damit Fortschritt
sichtbar ist; jedes Stueck laedt das Netz neu (tract-Optimierung plus Selbstpruefung).

Toleranz VOR der Messung: 1e-3 absolut je Ausgabewert, wie `entity_native_margin_parity.py`,
`actor_critic_parity.py` und `net.rs` ENTITY_NATIVE_SELFCHECK_TOL.

Braucht ein Wheel mit der Akteur/Kritiker-Erkennung (Bau 2026-12-04). Aufruf (exklusiv, CPU;
Dauer ungemessen):
    python -X utf8 -u tools/probes/actor_critic_native_parity.py --actor g2-b25s1 --critic g2-b28s1 \\
        --combined g2-b30s1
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

import numpy as np  # noqa: E402
import torch  # noqa: E402

import mosaic_rust as mr  # noqa: E402
from config import FLAT_ROUND_INDEX, FLAT_ROUND_SCALE  # noqa: E402
from entity_infer_parity_bench import CORPUS_GLOB, collect_states, features_for  # noqa: E402
from entity_native_margin_parity import max_abs, widen_features  # noqa: E402
from export_actor_critic_onnx import build_actor_critic  # noqa: E402
from neural_net import named_outputs  # noqa: E402

TOLERANCE = 1e-3
MARGIN_FIELDS = ("value_p", "value_eu", "value_p_main", "value_eu_main")


def torch_heads(model, planes, flats) -> dict:
    with torch.no_grad():
        return {k: v.numpy().astype(np.float64) for k, v in named_outputs(model, model(planes, flats)).items()}


def native_rows(onnx_path: str, feats: np.ndarray, chunk: int) -> tuple[list, str]:
    """`entity_native_eval_json` in Stuecken; gibt (Zeilen, Beschreibung des nativen Netzes)."""
    rows: list = []
    desc = ""
    n = feats.shape[0]
    for start in range(0, n, chunk):
        part = feats[start:start + chunk]
        res = json.loads(mr.entity_native_eval_json(onnx_path, part.reshape(-1).tolist(), part.shape[0]))
        rows.extend(res["rows"])
        desc = res["native"]
        print(f"  nativ: {len(rows)}/{n}", flush=True)
    return rows, desc


def compare_to(rows: list, heads: dict, label: str, with_policy: bool, with_values: bool) -> dict:
    """Max. absolute Abweichung der nativen Zeilen gegen PyTorch-Koepfe `heads`."""
    out: dict = {}
    if with_policy:
        out[f"policy_{label}"] = max_abs([r["policy"] for r in rows], heads["policy"])
    if with_values:
        out[f"value_{label}"] = max_abs([r["value"] for r in rows], heads["value"].reshape(-1))
        out[f"points_{label}"] = max_abs([r["points"] for r in rows], heads["points"].reshape(-1))
        if "opp_points" in heads:
            out[f"opp_points_{label}"] = max_abs([r["opp_points"] for r in rows], heads["opp_points"].reshape(-1))
        if "margin_logits" in heads:
            for f in MARGIN_FIELDS:
                if f in heads:
                    out[f"{f}_{label}"] = max_abs([r["margin"][f] for r in rows], heads[f].reshape(-1))
    return out


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--actor", required=True, help="Akteur, z.B. g2-b25s1 (.pth)")
    ap.add_argument("--critic", required=True, help="Kritiker, z.B. g2-b28s1 (.pth)")
    ap.add_argument("--combined", required=True, help="zusammengesetztes ONNX, z.B. g2-b30s1")
    ap.add_argument("--leaf", default="eu", help="Blattwert des Kritikers wie beim Export (p/eu)")
    ap.add_argument("--n-states", type=int, default=120)
    ap.add_argument("--per-file", type=int, default=12)
    ap.add_argument("--chunk", type=int, default=40, help="Zeilen je Aufruf der nativen Auswertung")
    ap.add_argument("--corpus-glob", default=CORPUS_GLOB)
    ap.add_argument("--out", default=None)
    args = ap.parse_args()
    t_wall = time.time()
    t_cpu = time.process_time()
    onnx_path = f"models/alphazero_{args.combined}_leaf{args.leaf}.onnx"
    if not (ROOT / onnx_path).exists():
        raise SystemExit(f"ABBRUCH: fehlt {onnx_path}")
    if args.chunk < 1:
        raise SystemExit("ABBRUCH: --chunk muss >= 1 sein")

    print(f"Zustaende sammeln ({args.n_states}) ...", flush=True)
    states = collect_states(args.n_states, args.per_file, args.corpus_glob)
    feats, phases = features_for(states)
    n_planes_values = feats.shape[1] - len(mr.state_features_from_json(json.dumps(states[0])))
    print("PyTorch-Modell bauen (Akteur, Kritiker) ...", flush=True)
    net, _hp, _a, _c = build_actor_critic(args.actor, args.critic, args.leaf)
    feats = widen_features(feats, states, n_planes_values, net.input_size)
    print(f"  {feats.shape[0]} Zustaende, Phasen {phases}, Merkmalsbreite {feats.shape[1]}", flush=True)

    c = net.critic.conv.in_channels
    planes = torch.from_numpy(feats[:, : c * 36].reshape(-1, c, 6, 6).copy())
    flats = torch.from_numpy(feats[:, n_planes_values: n_planes_values + net.input_size].copy())
    print("PyTorch auswerten ...", flush=True)
    heads_comb = torch_heads(net, planes, flats)
    heads_actor = torch_heads(net.actor, planes, flats)
    heads_critic = torch_heads(net.critic, planes, flats)

    print(f"Native Auswertung {onnx_path} ...", flush=True)
    rows, native_desc = native_rows(onnx_path, feats, args.chunk)
    print(f"  {native_desc}", flush=True)

    errors: list[str] = []
    is_margin = "margin_logits" in heads_critic
    if is_margin and any(r["margin"] is None for r in rows):
        errors.append("nativ ohne Margin-Wertgroessen bei Margin-Kritiker")
        is_margin = False
    if not is_margin and any(r["margin"] is not None for r in rows):
        errors.append("nativ meldet Margin-Wertgroessen bei Nicht-Margin-Kritiker")
    if "opp_points" in heads_critic and any(r["opp_points"] is None for r in rows):
        errors.append("nativ ohne opp_points, Kritiker hat den Kopf")

    checks: dict = {}
    if not errors:
        checks.update(compare_to(rows, heads_actor, "gleich_akteur", with_policy=True, with_values=False))
        checks.update(compare_to(rows, heads_critic, "gleich_kritiker", with_policy=False, with_values=True))
        checks.update(compare_to(rows, heads_comb, "gleich_zusammengesetzt", with_policy=True, with_values=True))
        checks["value_gleich_tract"] = max_abs([r["value"] for r in rows],
                                               [r["tract_value"] for r in rows])
    block = {}
    if not errors and is_margin and "value_p_main" in heads_critic:
        rounds = np.round(flats[:, FLAT_ROUND_INDEX].numpy() * FLAT_ROUND_SCALE).astype(int)
        want_block = [int(r) if 1 <= r <= 4 else None for r in rounds]
        got_block = [r["margin"]["round_block"] for r in rows]
        block = {"block_falsch": int(sum(1 for a, b in zip(want_block, got_block) if a != b)),
                 "zeilen_je_block": {str(k): int(sum(1 for b in got_block if b == k)) for k in (1, 2, 3, 4, None)}}
    contrast = {}
    if not errors:
        contrast = {
            "policy_gegen_kritiker": max_abs([r["policy"] for r in rows], heads_critic["policy"]),
            "value_gegen_akteur": max_abs([r["value"] for r in rows], heads_actor["value"].reshape(-1)),
        }
    described_as_ac = native_desc.startswith("Akteur/Kritiker")

    passed = (not errors
              and all(v <= TOLERANCE for v in checks.values())
              and all(v > TOLERANCE for v in contrast.values())
              and block.get("block_falsch", 0) == 0
              and described_as_ac)
    for k, v in checks.items():
        print(f"  {k}: {v:.3e} {'ok' if v <= TOLERANCE else 'GERISSEN'}", flush=True)
    for k, v in contrast.items():
        print(f"  Gegenprobe {k}: {v:.3e} {'ok' if v > TOLERANCE else 'GERISSEN (nicht gemischt?)'}", flush=True)
    if block:
        print(f"  A1-Bloecke: {json.dumps(block)}", flush=True)
    print(f"  Beschreibung nennt Akteur/Kritiker: {described_as_ac}", flush=True)
    for e in errors:
        print(f"  FEHLER: {e}", flush=True)

    wall = time.time() - t_wall
    out = {
        "auftrag": "PREREG_entity_g2_window.md par.5b, g2-b30: native Akteur/Kritiker-Inferenz gegen PyTorch",
        "arme": {"akteur": args.actor, "kritiker": args.critic, "zusammengesetzt": args.combined,
                 "blattwert": args.leaf},
        "onnx": onnx_path,
        "inferenzpfad": "nativ (mosaic_rust.entity_native_eval_json, erzwungen, Batch 1 je Zeile)",
        "native_beschreibung": native_desc,
        "zustaende": {"n": int(feats.shape[0]), "phasen": phases,
                      "grundmenge": f"Records des Korpus {args.corpus_glob}, hoechstens {args.per_file} je Datei"},
        "toleranz_abs": TOLERANCE,
        "einheit": "max. absolute Abweichung je Ausgabewert ueber alle Zustaende "
                   "(value: 2V-1, value_p/value_eu: V in [0,1], policy: Logit, points: tanh-Skala)",
        "pruefungen": checks,
        "gegenproben": contrast,
        "a1_bloecke": block or None,
        "fehler": errors,
        "bestanden": bool(passed),
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - t_cpu, 1),
                     "threads": torch.get_num_threads(), "s_je_partie": None,
                     "hinweis": "keine Partien; PyTorch dreifach (zusammengesetzt, Akteur, Kritiker), "
                                f"nativ in Stuecken zu {args.chunk} Zeilen mit Neuladen je Stueck"},
    }
    path = args.out or f"evaluations/artifacts/actor_critic_native_parity_{args.combined}.json"
    Path(ROOT / path).write_text(json.dumps(out, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"Paritaet {'BESTANDEN' if passed else 'GERISSEN'}, Artefakt {path}", flush=True)
    if not passed:
        sys.exit(1)


if __name__ == "__main__":
    os.chdir(ROOT)
    main()
