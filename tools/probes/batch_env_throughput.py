# -*- coding: utf-8 -*-
"""Abnahme P0 (c): Durchsatz der gebuendelten Umgebung in Partien je Stunde
(evaluations/PREREG_ppo_entity_training.md par.5 P0, offene Frage par.8.3: wo liegt der Engpass?).

Zwei Arme, getrennt ausgewiesen:
  * `random`: gleichverteilt legale IDs, kein Netz -- reine Umgebungskosten (CPU).
  * `net` (mit --checkpoint): je Zug EIN gebuendelter Vorwaertspass des Netzes auf --device fuer alle
    laufenden Partien, Aktion aus der maskierten Policy gesampelt -- so, wie die PPO-Schleife
    rollt (tools/ppo/ppo_train.py), nur ohne Lernschritt und mit einem einzigen Netz.

Gemessen werden je Arm: Wanduhr, CPU-Zeit des Prozesses (zaehlt die rayon-Threads mit,
tools/runtime_block.py), Zeitanteil Umgebung (observe + step) gegen Netz, Partien und Entscheide.
Ein Rollout ist synchron: alle `n_envs` Partien starten zugleich, der Block endet mit der letzten;
die Nachzuegler-Kosten sind darum Teil der Zahl (Batch schrumpft gegen Ende).

Exklusiv laufen lassen (CLAUDE.md "Messungen laufen EXKLUSIV"); GPU-Training daneben ist erlaubt,
ein zweiter CPU-Auftrag nicht.

Aufruf (NICHT gestartet):
    python -u tools/probes/batch_env_throughput.py --n-envs 256 --games 1024 --threads 0 \
        --checkpoint models/alphazero_entity-g1_brierbest.pth --out evaluations/artifacts/batch_env_throughput.json
"""
from __future__ import annotations

import argparse
import json
import pathlib
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[2]
for _p in (ROOT, ROOT / "engine" / "py", ROOT / "tools", ROOT / "tools" / "ppo"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

import numpy as np  # noqa: E402

import batch_env_api as api  # noqa: E402
import mosaic_rust  # noqa: E402
from runtime_block import laufzeit_block  # noqa: E402  konvention-ok: Pflichtblock-Helfer


def run_arm(name: str, n_envs: int, n_games: int, threads: int, seed_base: int, chooser,
            planes_c: int, flat_w: int, extended_nodes: bool, progress_every: int) -> dict:
    env = mosaic_rust.BatchEnv(n_envs, planes_channels=planes_c, flat_width=flat_w, skip_forced=True,
                               extended_nodes=extended_nodes, start_by_policy=True, threads=threads)
    api.check_phase_codes(env)
    t0, c0 = time.monotonic(), time.process_time()
    env_s = net_s = 0.0
    games = decisions = forced = collisions = truncated = batch_steps = 0
    lengths = []
    block = 0
    while games < n_games:
        seeds = [seed_base + block * n_envs + i for i in range(n_envs)]
        t = time.monotonic()
        env.reset(seeds, [i % 2 for i in range(n_envs)])
        env_s += time.monotonic() - t
        while True:
            t = time.monotonic()
            ob = api.observe(env)
            env_s += time.monotonic() - t
            if ob.done.all():
                break
            t = time.monotonic()
            actions = chooser(ob)
            net_s += time.monotonic() - t
            t = time.monotonic()
            api.step(env, actions)
            env_s += time.monotonic() - t
            batch_steps += 1
        stats = json.loads(env.stats_json())
        decisions += int(np.sum(stats["decisions"]))
        forced += int(np.sum(stats["forced"]))
        collisions += int(np.sum(stats["id_collisions"]))
        lengths.extend(int(d) for d in stats["decisions"])
        truncated += int(sum(env.truncated()))
        games += n_envs
        block += 1
        if (progress_every and block % progress_every == 0) or games >= n_games:
            el = time.monotonic() - t0
            print(f"  [{name}] {games}/{n_games} Partien, {el:.0f} s, "
                  f"{games / el * 3600:.0f} Partien/h (Umgebung {env_s:.0f} s, Netz {net_s:.0f} s)", flush=True)
    wall = time.monotonic() - t0
    return {
        "arm": name, "n_envs": n_envs, "games": games, "truncated": truncated,
        "games_per_hour": round(games / wall * 3600, 1) if wall > 0 else None,
        "decisions_total": decisions,
        "decisions_per_game_mean": round(decisions / games, 2) if games else None,
        "decisions_per_game_p50": float(np.median(lengths)) if lengths else None,
        "forced_per_game_mean": round(forced / games, 2) if games else None,
        "decisions_per_s": round(decisions / wall, 1) if wall > 0 else None,
        "id_collisions_total": collisions,
        "batch_steps": batch_steps,
        "time_split_s": {"env": round(env_s, 1), "net_or_policy": round(net_s, 1)},
        "env_share": round(env_s / wall, 3) if wall > 0 else None,
        "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=threads, n_games=games),
    }


def main() -> int:
    ap = argparse.ArgumentParser(description="Durchsatz BatchEnv (Abnahme P0 c)")
    ap.add_argument("--n-envs", type=int, default=256)
    ap.add_argument("--games", type=int, default=1024, help="Partien je Arm (auf n_envs aufgerundet)")
    ap.add_argument("--threads", type=int, default=0, help="rayon-Threads, 0 = alle Kerne")
    ap.add_argument("--seed-base", type=int, default=7_000_000)
    ap.add_argument("--checkpoint", default=None, help="Netz fuer den Arm `net` (sonst nur `random`)")
    ap.add_argument("--device", default="auto")
    ap.add_argument("--skip-random", action="store_true")
    ap.add_argument("--no-extended-nodes", dest="extended_nodes", action="store_false")
    ap.add_argument("--progress-every", type=int, default=1, help="Fortschritt alle N Bloecke")
    ap.add_argument("--out", default="evaluations/artifacts/batch_env_throughput.json")
    args = ap.parse_args()

    t0, c0 = time.monotonic(), time.process_time()
    arms = []
    rng = np.random.default_rng(args.seed_base)
    if not args.skip_random:
        print(f"Arm random: {args.games} Partien, n_envs {args.n_envs}, threads {args.threads}", flush=True)
        arms.append(run_arm("random", args.n_envs, args.games, args.threads, args.seed_base,
                            lambda ob: api.random_legal_actions(ob.mask, rng),
                            79, 888, args.extended_nodes, args.progress_every))
    net_info = None
    if args.checkpoint:
        import torch
        import neural_net
        import ppo_math as pm
        device = torch.device("cuda" if (args.device == "auto" and torch.cuda.is_available())
                              else ("cpu" if args.device == "auto" else args.device))
        ckpt = torch.load(args.checkpoint, map_location="cpu", weights_only=False)
        model, encoder = neural_net.build_model_from_checkpoint(ckpt)
        if encoder != "2d":
            raise SystemExit(f"Encoder {encoder!r} statt 2d")
        flat_in, planes_c = neural_net.model_input_widths(model, encoder)
        model.to(device).eval()
        width = int(model.policy_head[-1].out_features)
        net_info = {"checkpoint": args.checkpoint, "device": str(device), "planes_channels": planes_c,
                    "flat_width": flat_in, "policy_width": width}

        def net_chooser(ob):
            out = np.full(len(ob.done), -1, dtype=np.int64)
            idx = np.nonzero(~ob.done)[0]
            if idx.size == 0:
                return out
            with torch.no_grad():
                xp = torch.from_numpy(ob.planes[idx]).to(device)
                xf = torch.from_numpy(ob.flat[idx]).to(device)
                logits = model(xp, xf)[0]
                if logits.shape[1] < ob.mask.shape[1]:
                    pad = torch.full((logits.shape[0], ob.mask.shape[1] - logits.shape[1]), pm.MASK_FILL,
                                     device=device, dtype=logits.dtype)
                    logits = torch.cat([logits, pad], dim=1)
                logp = pm.masked_log_probs(logits, torch.from_numpy(ob.mask[idx]).to(device))
                out[idx] = torch.distributions.Categorical(logits=logp).sample().cpu().numpy()
            return out

        print(f"Arm net: {args.games} Partien auf {device}", flush=True)
        arms.append(run_arm("net", args.n_envs, args.games, args.threads, args.seed_base + 500_000,
                            net_chooser, planes_c, flat_in, args.extended_nodes, args.progress_every))

    total_games = sum(a["games"] for a in arms)
    result = {
        "tool": "batch_env_throughput",
        "prereg": "evaluations/PREREG_ppo_entity_training.md par.5 P0 (c), par.8.3",
        "units": {"games_per_hour": "vollstaendige Partien je Wanduhr-Stunde, je Arm",
                  "decisions": "Agenten-Entscheide (ohne erzwungene, skip_forced=True), alle Phasen"},
        "net": net_info,
        "arms": arms,
        "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=args.threads, n_games=total_games or None),
    }
    out = pathlib.Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"Artefakt {out}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
