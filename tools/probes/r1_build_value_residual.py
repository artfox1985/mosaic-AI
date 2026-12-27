# -*- coding: utf-8 -*-
"""Erkennt der Wertkopf zu Beginn von Runde 2 den besseren Aufbau aus Runde 1?

`evaluations/PREREG_entity_round1_search_depth.md` par.8 (Frage, Groessen, Leseregel). Jede Partie einer geloggten Arena
wird bis zum Rundenuebergang R1 -> R2 nachgespielt (`tools/arena_luck_correction.py`, `replay_game`), das Netz bewertet
die Stellung ohne Suche, und die Vorhersage wird gegen den tatsaechlichen Ausgang gehalten. Alles aus Sicht der Seite A.

    rest_pred   = Mittel der Margin-Verteilung `margin_leaf_logits` (Rest nach dem verbuchten Stand)
    rest_actual = Endmargin (geklemmte `scores`) minus Punktestand-Abstand zu Beginn von Runde 2
    residual    = rest_actual - rest_pred;   dazu Sieg minus `value_p`

SE ueber Bloecke (`block_seed` je Arena). Steigungen: OLS mit Achsenabschnitt, Standardfehler nach Bloecken gebuendelt.

    python -X utf8 -u tools/probes/r1_build_value_residual.py --out <json> [--workers 4] [--limit 20] \\
        --arena <fixed200.json>=<modell.onnx> [--arena ...]
"""
from __future__ import annotations

import argparse
import json
import math
import os
import pathlib
import re
import sys
import time
from concurrent.futures import ProcessPoolExecutor

ROOT = pathlib.Path(__file__).resolve().parents[2]
RECIPE = ROOT / "models" / "entity_g4_train.recipe.json"
ROUND2 = re.compile(r"^\[R2\] Runde 2 beginnt")
STONE = re.compile(r"^\[R1\] (?P<name>\S+): \S+ → Slot \(\d,\d\) Space \d")
PARITY_TOLERANCE = 1e-3
_W: dict = {}


def worker_init(model: str):
    # Merkmals-Umgebung des Rezepts VOR dem Import von config/neural_net (dort beim Import gebunden)
    for key, value in json.loads(RECIPE.read_text(encoding="utf-8"))["env"].items():
        if key != "MOSAIC_VAL_POOL":
            os.environ[key] = str(value)
    os.environ["MOSAIC_ENTITY_NATIVE"] = "1"
    sys.path[:0] = [str(ROOT / "tools"), str(ROOT / "engine" / "py"), str(ROOT)]
    import analyze_game_log as agl
    import arena_luck_correction as alc
    import mosaic_rust
    import onnxruntime as ort
    import neural_net
    agl.Replayer = alc._make_replayer_class(agl)
    alc._W.update(agl=agl, mr=mosaic_rust)
    options = ort.SessionOptions()
    options.intra_op_num_threads = 1
    _W.update(alc=alc, mr=mosaic_rust, nn=neural_net, model=model,
              session=ort.InferenceSession(str(ROOT / model), options, providers=["CPUExecutionProvider"]))


def softmax(row):
    import numpy as np
    e = np.exp(row - row.max())
    return e / e.sum()


def process_game(task):
    import numpy as np
    index, name_a, game = task
    log = game["log"]
    cut = next((i for i, line in enumerate(log) if ROUND2.match(line)), None)
    if cut is None:
        return {"index": index, "error": "keine Zeile 'Runde 2 beginnt'"}
    rep, complete, _attempts, _reach, div = _W["alc"].replay_game({**game, "log": log[:cut + 1]})
    rounds = [e for e in rep.events if e["kind"] == "round"]
    if not complete or len(rounds) != 1:
        return {"index": index, "error": f"Replay: {str(div)[:200]}"}
    exact = rounds[0]["post"]
    data = json.loads(exact)
    nn = _W["nn"]
    planes = nn.state_to_planes(data).numpy()[None].astype(np.float32)
    flat = nn.state_to_tensor(data).numpy()[None].astype(np.float32)
    names = ["value", "value_p", "margin_leaf_logits"]
    value, value_p, logits = _W["session"].run(names, {"planes": planes, "state": flat})
    cp, engine_value = _W["mr"].net_heads_states_json_batch([exact], str(ROOT / _W["model"]))[0][:2]
    probs = softmax(logits[0].astype(np.float64))
    half = (len(probs) - 1) // 2
    rest_cp = float((probs * np.arange(-half, half + 1)).sum())
    a = 0 if game["board0_name"] == name_a else 1
    sign = 1 if int(cp) == a else -1
    now = [int(p["score"]) for p in data["players"]]
    placed = [0, 0]
    for line in log[:cut]:
        m = STONE.match(line)
        if m:
            placed[game["names"].index(m.group("name"))] += 1
    final = game["scores"]
    p_cp = float(value_p[0, 0])
    return {"index": index, "block": game["block_seed"], "pair": game["pair_index"],
            "parity_abs": abs(float(value[0, 0]) - engine_value),
            "now_a": now[a] - now[1 - a], "rest_pred": sign * rest_cp, "margin_a": final[a] - final[1 - a],
            "rest_actual": (final[a] - final[1 - a]) - (now[a] - now[1 - a]),
            "p_pred": p_cp if sign == 1 else 1.0 - p_cp, "win_a": 1.0 if game["winner"] == a else 0.0,
            "stones": placed[a] - placed[1 - a]}


def block_mean(rows, key):
    import numpy as np
    blocks = {}
    for r in rows:
        blocks.setdefault((r["arena"], r["block"]), []).append(r[key])
    means = np.array([np.mean(v) for v in blocks.values()])
    se = means.std(ddof=1) / math.sqrt(len(means)) if len(means) > 1 else float("nan")
    return {"mean": round(float(means.mean()), 4), "se": round(float(se), 4),
            "z": round(float(means.mean() / se), 2) if se > 0 else None, "n_blocks": len(means), "n_games": len(rows)}


def clustered_ols(rows, y_key, x_keys):
    import numpy as np
    x = np.column_stack([np.ones(len(rows))] + [[r[k] for r in rows] for k in x_keys]).astype(float)
    y = np.array([r[y_key] for r in rows], float)
    inv = np.linalg.inv(x.T @ x)
    beta = inv @ x.T @ y
    u = y - x @ beta
    groups = {}
    for i, r in enumerate(rows):
        groups.setdefault((r["arena"], r["block"]), []).append(i)
    scores = np.array([x[i].T @ u[i] for i in groups.values()])
    g = len(scores)
    cov = inv @ (scores.T @ scores) @ inv * g / (g - 1)
    se = np.sqrt(np.diag(cov))
    return {name: {"b": round(float(b), 4), "se": round(float(s), 4), "z": round(float(b / s), 2)}
            for name, b, s in zip(["const"] + list(x_keys), beta, se)}


def summarize(rows):
    for r in rows:
        r["residual"] = r["rest_actual"] - r["rest_pred"]
        r["win_residual"] = r["win_a"] - r["p_pred"]
    return {"means": {k: block_mean(rows, k) for k in ("now_a", "rest_pred", "rest_actual", "residual", "p_pred", "win_a",
                                                      "win_residual", "stones", "margin_a")},
            "rest_pred_on_stones": clustered_ols(rows, "rest_pred", ["stones", "now_a"]),
            "rest_actual_on_stones": clustered_ols(rows, "rest_actual", ["stones", "now_a"]),
            "residual_on_stones": clustered_ols(rows, "residual", ["stones", "now_a"]),
            "rest_actual_on_pred": clustered_ols(rows, "rest_actual", ["rest_pred"])}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--arena", action="append", required=True, help="artefakt.json=modell.onnx")
    ap.add_argument("--out", required=True)
    ap.add_argument("--workers", type=int, default=4)
    ap.add_argument("--limit", type=int, default=0, help="nur die ersten N Partien je Arena, ohne Auswertung (Rauchtest)")
    args = ap.parse_args()
    t0 = time.time()
    rows, errors = [], []
    for spec in args.arena:
        path, model = spec.split("=")
        art = json.loads(pathlib.Path(path).read_text(encoding="utf-8"))
        games = art["games"][:args.limit] if args.limit else art["games"]
        tasks = [(i, art["name_a"], g) for i, g in enumerate(games)]
        with ProcessPoolExecutor(args.workers, initializer=worker_init, initargs=(model,)) as pool:
            for n, r in enumerate(pool.map(process_game, tasks, chunksize=4), 1):
                r["arena"] = pathlib.Path(path).stem
                (errors if "error" in r else rows).append(r)
                if n % 100 == 0:
                    print(f"  {pathlib.Path(path).name}: {n}/{len(tasks)}, Fehler {len(errors)}", flush=True)
    worst = max((r["parity_abs"] for r in rows), default=float("nan"))
    print(f"{len(rows)} Partien, {len(errors)} Fehler, groesste Abweichung zum Engine-Wert {worst:.2e}")
    if not rows or worst > PARITY_TOLERANCE:
        raise SystemExit("ABBRUCH: Merkmale oder Netz nicht wie im Spiel")
    out = {"tool": "tools/probes/r1_build_value_residual.py", "arenas": args.arena, "errors": errors, "parity_abs_max": worst}
    if not args.limit:
        out["pooled"] = summarize(rows)
        out["per_arena"] = {a: summarize([r for r in rows if r["arena"] == a]) for a in sorted({r["arena"] for r in rows})}
        print(json.dumps(out["pooled"], ensure_ascii=False, indent=1))
    out["laufzeit"] = {"wanduhr_s": round(time.time() - t0, 1), "cpu_s": None, "threads": args.workers,
                       "s_je_partie": round((time.time() - t0) / max(1, len(rows)), 3)}
    pathlib.Path(args.out).write_text(json.dumps(out, ensure_ascii=False, indent=1), encoding="utf-8")


if __name__ == "__main__":
    main()
