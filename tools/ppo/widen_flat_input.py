# -*- coding: utf-8 -*-
"""tools/ppo/widen_flat_input.py -- Flach-Eingang eines 2D/Entity-Checkpoints um den
Zwischenstufen-Block erweitern (PREREG_ppo_entity_training.md par.8a Punkt 1c).

Die Engine haengt den Block (`engine/src/pending_stage.rs`, 880 Werte seit den bekannten gezogenen
Platten vor "stop", davor 516 bzw. 151) nur an, wenn das MODELL ihn per Flach-Breite verlangt:
888 -> 1768, 936 -> 1816. Die Breite folgt aus dem Checkpoint
(`flat_branch.0.weight`, `neural_net.build_model_from_checkpoint`); dieses Werkzeug haengt an
diese Schicht Spalten mit NULL-Gewichten an. Damit rechnet das verbreiterte Netz auf
(Bestandseingang + Block) exakt dasselbe wie das Original auf dem Bestandseingang, bis das
Training die neuen Gewichte bewegt.

    python -X utf8 -u tools/ppo/widen_flat_input.py --src models/alphazero_entity-g1.pth \
        --dst models/alphazero_entity-g1-pv.pth

Namensvorschlag: Suffix `-pv` ("pending visible").

Abnahme (`--verify N`, auch allein mit `--verify-only`): N BatchEnv-Zustaende aus Zufallspartien
(Breite des verbreiterten Netzes, Zwischenstufen werden ueberrepraesentiert gesammelt);
Logits und Value des verbreiterten Netzes auf (Eingang MIT Block) gegen das Original auf
(Eingang OHNE Block, per Kuerzung). Ergebnis-JSON mit max. Abweichung und Laufzeit (`--out`).
"""
from __future__ import annotations

import argparse
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
for _p in (ROOT, ROOT / "engine" / "py", ROOT / "tools"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

import json  # noqa: E402
import time  # noqa: E402

import numpy as np  # noqa: E402
import torch  # noqa: E402

FLAT_KEY = "flat_branch.0.weight"


def widen_state(state: dict, target_width: int) -> tuple[dict, int]:
    """Neue state_dict-Kopie mit auf `target_width` verbreiterter erster Flach-Schicht."""
    if FLAT_KEY not in state:
        raise SystemExit(f"kein {FLAT_KEY} im Checkpoint: nur 2D-/Entity-Netze (Planes+Flach) werden erweitert")
    w = state[FLAT_KEY]
    old = int(w.shape[1])
    if target_width <= old:
        raise SystemExit(f"Zielbreite {target_width} nicht groesser als die vorhandene {old}")
    pad = torch.zeros(w.shape[0], target_width - old, dtype=w.dtype)
    out = dict(state)
    out[FLAT_KEY] = torch.cat([w, pad], dim=1).contiguous()
    return out, old


def collect_states(flat_width: int, planes_c: int, n_states: int, seed: int, threads: int):
    """Zufallspartien in BatchEnv; Beobachtungen sammeln, Zustaende mit offener Zwischenstufe
    (Block nicht null) bevorzugt, bis `n_states` erreicht sind (Haelfte mit Block, sofern es
    so viele gibt). Rueckgabe: planes, flat, Zahl der Zustaende mit Block."""
    sys.path.insert(0, str(ROOT / "tools" / "ppo"))
    import batch_env_api as api
    import mosaic_rust
    base_w = int(mosaic_rust.BatchEnv.flat_width_with(
        "supply_demand" in mosaic_rust.BatchEnv.flat_blocks_for_width(flat_width), False))
    env = mosaic_rust.BatchEnv(64, planes_channels=planes_c, flat_width=flat_width, threads=threads)
    rng = np.random.default_rng(seed)
    env.reset([seed * 1000 + i for i in range(64)], [i % 2 for i in range(64)])
    with_block, without = [], []
    for _ in range(20000):
        ob = api.observe(env)
        live = ~ob.done
        if not live.any():
            env.reset([int(rng.integers(1 << 40)) for _ in range(64)], [i % 2 for i in range(64)])
            continue
        for i in np.nonzero(live)[0]:
            row = (ob.planes[i].copy(), ob.flat[i].copy())
            (with_block if ob.flat[i, base_w:].any() else without).append(row)
        if len(with_block) >= n_states // 2 and len(without) >= n_states:
            break
        api.step(env, api.random_legal_actions(ob.mask, rng))
    k = min(len(with_block), n_states // 2)
    picked = with_block[:k] + without[:n_states - k]
    planes = np.stack([p for p, _ in picked])
    flat = np.stack([f for _, f in picked])
    return planes, flat, k


def verify(src: pathlib.Path, dst: pathlib.Path, n_states: int, seed: int, threads: int) -> dict:
    import neural_net
    m_old, enc = neural_net.build_model_from_checkpoint(torch.load(src, map_location="cpu", weights_only=False))
    m_new, _ = neural_net.build_model_from_checkpoint(torch.load(dst, map_location="cpu", weights_only=False))
    m_old.eval()
    m_new.eval()
    f_old, pc = neural_net.model_input_widths(m_old, enc)
    f_new, _ = neural_net.model_input_widths(m_new, enc)
    planes, flat, k = collect_states(f_new, pc, n_states, seed, threads)
    xp = torch.from_numpy(planes)
    with torch.no_grad():
        out_new = m_new(xp, torch.from_numpy(flat))
        out_old = m_old(xp, torch.from_numpy(np.ascontiguousarray(flat[:, :f_old])))
    d_logits = float((out_new[0] - out_old[0]).abs().max())
    d_value = float((out_new[1] - out_old[1]).abs().max())
    # Gegenprobe, dass der Block den Eingang ueberhaupt aendert: Anteil Zustaende mit Block != 0.
    return {"states": int(flat.shape[0]), "states_with_block": int(k), "flat_width_src": f_old,
            "flat_width_dst": f_new, "max_abs_diff_logits": d_logits, "max_abs_diff_value": d_value,
            "seed": seed}


def main(argv=None) -> int:
    import mosaic_rust

    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--src", required=True, help="Quell-Checkpoint (.pth)")
    ap.add_argument("--dst", required=True, help="Ziel-Checkpoint (.pth); existiert er, Abbruch")
    ap.add_argument("--verify", type=int, default=0, help="Abnahme an N BatchEnv-Zustaenden (0 = aus)")
    ap.add_argument("--verify-only", action="store_true", help="nur Abnahme, --dst muss existieren")
    ap.add_argument("--seed", type=int, default=20261123)
    ap.add_argument("--threads", type=int, default=0)
    ap.add_argument("--out", default=None, help="Ergebnis-JSON der Abnahme")
    args = ap.parse_args(argv)
    src, dst = pathlib.Path(args.src), pathlib.Path(args.dst)
    if args.verify_only:
        return run_verify(args, src, dst)
    if dst.exists():
        raise SystemExit(f"{dst} existiert bereits; nicht ueberschrieben")

    ckpt = torch.load(src, map_location="cpu", weights_only=False)
    state = ckpt["model_state"]
    old = int(state[FLAT_KEY].shape[1])
    blocks = list(mosaic_rust.BatchEnv.flat_blocks_for_width(old))
    if "pending_stage" in blocks:
        raise SystemExit(f"{src}: Breite {old} traegt den Zwischenstufen-Block schon")
    target = int(mosaic_rust.BatchEnv.flat_width_with("supply_demand" in blocks, True))
    if old not in (int(mosaic_rust.BatchEnv.flat_width_with(False, False)),
                   int(mosaic_rust.BatchEnv.flat_width_with(True, False))):
        raise SystemExit(f"{src}: Flach-Breite {old} ist weder Basis noch Basis+E4; der Block "
                         f"saesse an einer anderen Stelle als die Engine ihn schreibt")
    new_state, _ = widen_state(state, target)
    out = dict(ckpt)
    out["model_state"] = new_state
    out["input_size"] = target
    out["widened_from"] = {"checkpoint": src.as_posix(), "flat_width": old,
                           "block": "pending_stage", "init": "zero"}
    out.pop("optimizer_state", None)
    dst.parent.mkdir(parents=True, exist_ok=True)
    torch.save(out, dst)

    # Probe: der Lader leitet die neue Breite aus dem Checkpoint ab.
    import neural_net
    model, encoder = neural_net.build_model_from_checkpoint(torch.load(dst, map_location="cpu",
                                                                       weights_only=False))
    flat_in, planes_c = neural_net.model_input_widths(model, encoder)
    if flat_in != target:
        raise SystemExit(f"Lader liest Breite {flat_in}, erwartet {target}")
    print(f"{src} ({old}) -> {dst} ({target}, Planes {planes_c}), Block-Spalten mit 0 initialisiert",
          flush=True)
    if args.verify:
        return run_verify(args, src, dst)
    return 0


def run_verify(args, src: pathlib.Path, dst: pathlib.Path) -> int:
    from runtime_block import laufzeit_block
    n = args.verify or 512
    t0, c0 = time.monotonic(), time.process_time()
    res = verify(src, dst, n, args.seed, args.threads)
    res.update({"tool": "widen_flat_input", "src": src.as_posix(), "dst": dst.as_posix(),
                "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=args.threads, n_units=res["states"], unit="state")})
    print(json.dumps({k: v for k, v in res.items() if k != "laufzeit"}), flush=True)
    if args.out:
        out = pathlib.Path(args.out)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(json.dumps(res, indent=1), encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
