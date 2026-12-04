"""g2-b30: Paritaet des zusammengesetzten Netzes (Akteur und Kritiker) im Inferenzpfad der Arena.

PREREG_entity_g2_window.md par.5b, Absatz "g2-b30: Akteur und Kritiker aus zwei fertigen Netzen".
Die Arena liest das ONNX ueber tract (ohne `MOSAIC_ENTITY_NATIVE`); genau dieser Pfad wird hier
geprueft, ueber `mosaic_rust.onnx_eval` (`Net::load_auto`, Kernausgaenge per Name).

Je Zustand (echte Partien, Korpus wie `entity_native_margin_parity.py`):
1. Policy des zusammengesetzten ONNX gleich der des Akteur-Arms (dessen Arena-ONNX), tract.
2. Wertzeile (`value` und `value_p`) und `points` gleich denen des Kritiker-Arms (dessen
   Arena-ONNX), tract.
3. Zusammengesetztes ONNX in tract gleich dem PyTorch-Modell (`ActorCriticNet`).
4. Gegenprobe, dass wirklich gemischt wurde: Policy unterscheidet sich von der des
   Kritiker-Arms, Wert von dem des Akteur-Arms (max. Abweichung ueber der Toleranz).
5. NUR BERICHT (bis 2026-12-04 Pflicht): ob die native Inferenz das zusammengesetzte ONNX
   ablehnt. Seit dem Wheel vom 2026-12-04 laedt sie es; die native Paritaet prueft
   `actor_critic_native_parity.py`. Die Arena dieses Arms laeuft weiter ueber tract.

Toleranz VOR der Messung: 1e-3 absolut je Ausgabewert (wie `entity_native_margin_parity.py`
und `net.rs` ENTITY_NATIVE_SELFCHECK_TOL). Erwartung (HERLEITUNG): Punkte 1 und 2 nahe 0, weil
dieselben Gewichte im selben Pfad rechnen; tract darf den groesseren Graphen aber anders
optimieren.

Aufruf (exklusiv, CPU; Dauer ungemessen, tract laedt das Netz je Zustand neu):
    python -X utf8 -u tools/probes/actor_critic_parity.py --actor g2-b25s1 --critic g2-b28s1 \\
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
from entity_infer_parity_bench import CORPUS_GLOB, collect_states, features_for  # noqa: E402
from entity_native_margin_parity import max_abs, widen_features  # noqa: E402
from export_actor_critic_onnx import build_actor_critic  # noqa: E402
from neural_net import named_outputs  # noqa: E402

TOLERANCE = 1e-3


def tract_rows(onnx_path: str, feats: np.ndarray, label: str) -> dict:
    """Je Zeile `onnx_eval` (tract, weil MOSAIC_ENTITY_NATIVE nicht gesetzt ist): policy,
    value-Zeile (bei Margin-Netzen `[value, value_p]`), points."""
    pol, val, pts = [], [], []
    n = feats.shape[0]
    for i, row in enumerate(feats):
        p, v, _m, pt = mr.onnx_eval(onnx_path, row.tolist())
        pol.append(p)
        val.append(v)
        pts.append(pt)
        if (i + 1) % 25 == 0 or i + 1 == n:
            print(f"  {label}: {i + 1}/{n}", flush=True)
    return {"policy": np.asarray(pol, np.float64), "value": np.asarray(val, np.float64),
            "points": np.asarray(pts, np.float64)}


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--actor", required=True, help="Akteur-Arm, z.B. g2-b25s1 (.pth und _leafeu.onnx)")
    ap.add_argument("--critic", required=True, help="Kritiker-Arm, z.B. g2-b28s1 (.pth und _leafeu.onnx)")
    ap.add_argument("--combined", required=True, help="zusammengesetzter Arm, z.B. g2-b30s1")
    ap.add_argument("--leaf", default="eu")
    ap.add_argument("--n-states", type=int, default=120)
    ap.add_argument("--per-file", type=int, default=12)
    ap.add_argument("--corpus-glob", default=CORPUS_GLOB)
    ap.add_argument("--out", default=None)
    args = ap.parse_args()
    if os.environ.get("MOSAIC_ENTITY_NATIVE", "").strip() == "1":
        raise SystemExit("ABBRUCH: MOSAIC_ENTITY_NATIVE=1 gesetzt; die Arena dieses Arms laeuft ueber tract, "
                         "die Paritaet muss denselben Pfad pruefen")
    t_wall = time.time()
    t_cpu = time.process_time()
    onnx = {role: f"models/alphazero_{v}_leaf{args.leaf}.onnx"
            for role, v in (("actor", args.actor), ("critic", args.critic), ("combined", args.combined))}
    for role, p in onnx.items():
        if not (ROOT / p).exists():
            raise SystemExit(f"ABBRUCH: fehlt {p} ({role})")

    print(f"Zustaende sammeln ({args.n_states}) ...", flush=True)
    states = collect_states(args.n_states, args.per_file, args.corpus_glob)
    feats, phases = features_for(states)
    n_planes_values = feats.shape[1] - len(mr.state_features_from_json(json.dumps(states[0])))
    net, _hp, _a, _c = build_actor_critic(args.actor, args.critic, args.leaf)
    feats = widen_features(feats, states, n_planes_values, net.input_size)
    print(f"  {feats.shape[0]} Zustaende, Phasen {phases}, Merkmalsbreite {feats.shape[1]}", flush=True)

    c = net.critic.conv.in_channels
    planes = torch.from_numpy(feats[:, : c * 36].reshape(-1, c, 6, 6).copy())
    flats = torch.from_numpy(feats[:, n_planes_values: n_planes_values + net.input_size].copy())
    with torch.no_grad():
        heads = {k: v.numpy().astype(np.float64) for k, v in named_outputs(net, net(planes, flats)).items()}

    rows = {role: tract_rows(p, feats, role) for role, p in onnx.items()}
    comb, act, cri = rows["combined"], rows["actor"], rows["critic"]
    torch_value = heads["value"].reshape(-1)
    torch_vp = heads["value_p"].reshape(-1) if "value_p" in heads else None

    checks = {
        "policy_gleich_akteur": max_abs(comb["policy"], act["policy"]),
        "wertzeile_gleich_kritiker": max_abs(comb["value"], cri["value"]),
        "points_gleich_kritiker": max_abs(comb["points"], cri["points"]),
        "tract_gleich_torch_policy": max_abs(comb["policy"], heads["policy"]),
        "tract_gleich_torch_value": max_abs(comb["value"][:, 0], torch_value),
        "tract_gleich_torch_points": max_abs(comb["points"].reshape(-1), heads["points"].reshape(-1)),
    }
    if torch_vp is not None and comb["value"].shape[1] > 1:
        checks["tract_gleich_torch_value_p"] = max_abs(comb["value"][:, 1], torch_vp)
    contrast = {
        "policy_gegen_kritiker": max_abs(comb["policy"], cri["policy"]),
        "wertzeile_gegen_akteur": max_abs(comb["value"], act["value"]),
    }
    try:
        mr.entity_native_eval_json(onnx["combined"], feats[:1].reshape(-1).tolist(), 1)
        native = {"abgelehnt": False, "meldung": None}
    except Exception as e:  # noqa: BLE001 -- jede Ablehnung zaehlt, die Meldung wird mitgeschrieben
        native = {"abgelehnt": True, "meldung": str(e)[:400]}

    passed = (all(v <= TOLERANCE for v in checks.values())
              and all(v > TOLERANCE for v in contrast.values()))
    # Seit dem Wheel vom 2026-12-04 laedt die native Entity-Inferenz das zusammengesetzte Netz
    # (`engine/src/entity_infer.rs`, Akteur/Kritiker). Ob sie ablehnt, wird nur noch berichtet und
    # entscheidet nicht; die native Paritaet prueft `actor_critic_native_parity.py`.
    for k, v in checks.items():
        print(f"  {k}: {v:.3e} {'ok' if v <= TOLERANCE else 'GERISSEN'}", flush=True)
    for k, v in contrast.items():
        print(f"  Gegenprobe {k}: {v:.3e} {'ok' if v > TOLERANCE else 'GERISSEN (nicht gemischt?)'}", flush=True)
    print(f"  native Inferenz lehnt ab (nur Bericht): {native['abgelehnt']} ({native['meldung']})", flush=True)

    wall = time.time() - t_wall
    out = {
        "auftrag": "PREREG_entity_g2_window.md par.5b, g2-b30: Paritaet Akteur/Kritiker im tract-Pfad",
        "arme": {"akteur": args.actor, "kritiker": args.critic, "zusammengesetzt": args.combined},
        "onnx": onnx,
        "inferenzpfad": "tract (mosaic_rust.onnx_eval, MOSAIC_ENTITY_NATIVE nicht 1)",
        "zustaende": {"n": int(feats.shape[0]), "phasen": phases,
                      "grundmenge": f"Records des Korpus {args.corpus_glob}, hoechstens {args.per_file} je Datei"},
        "toleranz_abs": TOLERANCE,
        "einheit": "max. absolute Abweichung je Ausgabewert ueber alle Zustaende "
                   "(value: 2V-1, value_p: V in [0,1], policy: Logit, points: tanh-Skala)",
        "pruefungen": checks,
        "gegenproben": contrast,
        "native": native,
        "bestanden": bool(passed),
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - t_cpu, 1),
                     "threads": torch.get_num_threads(), "s_je_partie": None,
                     "hinweis": "keine Partien; drei ONNX je Zustand in tract, dazu PyTorch"},
    }
    path = args.out or f"evaluations/artifacts/actor_critic_parity_{args.combined}.json"
    Path(ROOT / path).write_text(json.dumps(out, indent=2, ensure_ascii=False), encoding="utf-8")
    print(f"Paritaet {'BESTANDEN' if passed else 'GERISSEN'}, Artefakt {path}", flush=True)
    if not passed:
        sys.exit(1)


if __name__ == "__main__":
    os.chdir(ROOT)
    main()
