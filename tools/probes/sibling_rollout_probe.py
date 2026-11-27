# -*- coding: utf-8 -*-
"""R1-Sonde der gekoppelten Geschwister-Rollouts (evaluations/PREREG_coupled_sibling_rollouts.md par.3 R1).

Ablauf:
1. Selbstspiel des Netzes gegen sich (argmax, beide Sitze). Jeder Lern-Entscheid in Drafting oder
   Tiling mit mindestens drei legalen IDs wird mit Wahrscheinlichkeit --sample-prob gemerkt
   (gleichmaessig ueber die Partie). Gemerkt heisst: per `BatchEnv.clone_into` in einen
   Park-Slot kopiert; Entscheide, die keinen Klon zulassen (Stapelzug, Chip-Stufe), zaehlen als
   ausgeschlossen.
2. Je voller Park-Charge: Top-3 der Policy, je Kandidat K Welten. Alle drei Kandidaten einer Welt
   bekommen denselben `world_seed` (gekoppelt). Beide Seiten spielen argmax bis zum Ende. Wert eines
   Zweigs = Endstand-Margin aus Sicht des Ziehenden (Punkte, `BatchEnv.scores`).
3. Wahrheitsprobe: an den Abweichungs-Stellungen (Rollout-Sieger != Policy-argmax) Sieger und
   Policy-Zug in K' frischen Welten neu gespielt.
4. Kritiker: Margin-Wert der Folgestellung (wie die Wertkopf-Probe, `BatchEnv.lookahead_observations`)
   gegen die Rollout-Ordnung der Top-3: Kendall-tau und Top-1-Treffer.

Nur die Partien, die gerade ziehen, werden beobachtet und gezogen (`observe_subset`,
`step_subset`); geparkte Stellungen und pausierte Selbstspiel-Partien bleiben stehen.

Aufruf (aus dem Repo-Wurzelverzeichnis):
    python -X utf8 -u tools/probes/sibling_rollout_probe.py --model evaluations/artifacts/ppo_m/ppo_u03349.pth \
        --n-states 2000 --seed 20266301 --out evaluations/artifacts/sibling_rollouts/r1_u3349.json
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import pathlib
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[2]
for _p in (ROOT, ROOT / "engine" / "py", ROOT / "tools", ROOT / "tools" / "ppo"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

import numpy as np  # noqa: E402
import torch  # noqa: E402

import batch_env_api as api  # noqa: E402
import ppo_math as pm  # noqa: E402
from nosearch_match import load_net, lookahead_value  # noqa: E402

TRUTH_WORLD_OFFSET = 1 << 20   # Welt-Index der Wahrheitsprobe: disjunkt zu den K Sonden-Welten


def observe_subset(env, indices) -> api.Observation:
    planes_b, flat_b, mask_b, to_move, phase, rnd, done = env.observe_subset([int(i) for i in indices])
    n = len(indices)
    return api.Observation(
        planes=np.frombuffer(planes_b, dtype="<f4").reshape(n, env.planes_channels, api.PLANE_H, api.PLANE_W),
        flat=np.frombuffer(flat_b, dtype="<f4").reshape(n, env.flat_width),
        mask=np.frombuffer(mask_b, dtype=np.uint8).reshape(n, env.num_actions).astype(bool),
        to_move=np.asarray(to_move, dtype=np.int64), phase=np.asarray(phase, dtype=np.int64),
        round=np.asarray(rnd, dtype=np.int64), done=np.asarray(done, dtype=bool))


def masked_logits(model, ob, rows, n_actions, device, flat_in, chunk=4096):
    """Policy-Logits [len(rows), n_actions], illegale IDs auf MASK_FILL."""
    out = []
    for a in range(0, len(rows), chunk):
        r = rows[a:a + chunk]
        xp = torch.from_numpy(np.ascontiguousarray(ob.planes[r])).to(device)
        xf = torch.from_numpy(np.ascontiguousarray(ob.flat[r][:, :flat_in])).to(device)
        lg = model(xp, xf)[0]
        if lg.shape[1] < n_actions:
            pad = torch.full((lg.shape[0], n_actions - lg.shape[1]), pm.MASK_FILL, device=lg.device, dtype=lg.dtype)
            lg = torch.cat([lg, pad], dim=1)
        mask = torch.from_numpy(ob.mask[r]).to(device)
        out.append(lg.masked_fill(~mask, pm.MASK_FILL).float().cpu().numpy())
    return np.concatenate(out) if out else np.zeros((0, n_actions), dtype=np.float32)


def world_seed(base: int, state_id: int, world: int) -> int:
    h = hashlib.blake2b(f"{base}/{state_id}/{world}".encode(), digest_size=8).digest()
    return int.from_bytes(h, "little")


def play_out(env, model, workers, first_ids, n_actions, device, flat_in):
    """Setzt in jedem Worker zuerst `first_ids[k]` und spielt dann beide Seiten argmax zu Ende.
    Rueckgabe: Zahl der Schritte (Netzaufrufe)."""
    workers = np.asarray(workers, dtype=np.int64)
    env.step_subset([int(w) for w in workers], [int(a) for a in first_ids])
    steps = 0
    with torch.no_grad():
        while True:
            ob = observe_subset(env, workers)
            live = np.nonzero(~ob.done)[0]
            if live.size == 0:
                return steps
            lg = masked_logits(model, ob, live, n_actions, device, flat_in)
            env.step_subset([int(w) for w in workers[live]], [int(a) for a in lg.argmax(axis=1)])
            steps += 1
            if steps > 2_000:
                raise SystemExit("Rollouts enden nicht (2.000 Schritte)")


def rollout_values(env, model, park_slot_of, jobs, worker_pool, n_actions, device, flat_in, seed):
    """jobs: Liste (state_id, action_id, world). Je Job: Klon des Park-Slots in der Welt
    world_seed(seed, state_id, world), Zug action_id, argmax zu Ende. Rueckgabe Margin je Job
    aus Sicht des Ziehenden der Stellung, Zahl abgeschnittener Partien."""
    vals = np.zeros(len(jobs), dtype=np.float64)
    trunc = 0
    W = len(worker_pool)
    for a in range(0, len(jobs), W):
        part = jobs[a:a + W]
        ws = worker_pool[:len(part)]
        for w, (sid, aid, world) in zip(ws, part):
            src = park_slot_of[sid]
            if not env.clone_into(int(src), int(w), world_seed(seed, sid, world)):
                raise SystemExit(f"Stellung {sid}: Park-Slot {src} laesst keinen Klon zu")
        movers = [int(m) for m in observe_subset(env, ws).to_move]
        play_out(env, model, ws, [aid for _, aid, _ in part], n_actions, device, flat_in)
        scores = np.asarray(env.scores(), dtype=np.int64).reshape(-1, 2)
        tr = np.asarray(env.truncated(), dtype=bool)
        for j, (w, m) in enumerate(zip(ws, movers)):
            vals[a + j] = float(scores[w, m] - scores[w, 1 - m])
            trunc += int(tr[w])
    return vals, trunc


def critic_values(env, model, park, top_ids, n_actions, device, flat_in, beta, salt):
    """Margin-Wert der Folgestellung (Sicht des Ziehenden) fuer die Top-k-IDs je Park-Slot, wie
    die Wertkopf-Probe (`nosearch_match.lookahead_choose`, value_kind margin)."""
    counts, ids, planes_b, flat_b, sign, term = env.lookahead_observations([int(p) for p in park], salt)
    counts = np.asarray(counts, dtype=np.int64)
    ids = np.asarray(ids, dtype=np.int64)
    k = len(ids)
    sign = np.asarray(sign, dtype=np.float32)
    term = np.asarray(term, dtype=np.float32)
    planes = np.frombuffer(planes_b, dtype="<f4").reshape(k, env.planes_channels, api.PLANE_H, api.PLANE_W)
    flat = np.frombuffer(flat_b, dtype="<f4").reshape(k, env.flat_width)
    values = np.zeros(k, dtype=np.float32)
    live = np.nonzero(np.isnan(term))[0]
    with torch.no_grad():
        for a in range(0, live.size, 4096):
            sel = live[a:a + 4096]
            xp = torch.from_numpy(np.ascontiguousarray(planes[sel])).to(device)
            xf = torch.from_numpy(np.ascontiguousarray(flat[sel][:, :flat_in])).to(device)
            values[sel] = lookahead_value(model, model(xp, xf), "margin", beta).float().cpu().numpy()
    q = np.where(np.isnan(term), sign * values, term)
    out = []
    pos = 0
    for g, c in enumerate(counts):
        if c == 0:
            raise SystemExit(f"Park-Slot {park[g]}: keine Vorausschau moeglich")
        m = dict(zip(ids[pos:pos + c].tolist(), q[pos:pos + c].tolist()))
        out.append([m[int(t)] for t in top_ids[g]])
        pos += c
    return out


def kendall_tau(x, y) -> float:
    n = len(x)
    s = 0
    pairs = 0
    for i in range(n):
        for j in range(i + 1, n):
            a, b = np.sign(x[i] - x[j]), np.sign(y[i] - y[j])
            if a != 0 and b != 0:
                s += int(a == b) - int(a != b)
                pairs += 1
    return s / pairs if pairs else float("nan")


def mean_se(xs):
    xs = np.asarray(xs, dtype=np.float64)
    if xs.size == 0:
        return None
    if xs.size < 2:
        return [float(xs.mean()), None]
    return [float(xs.mean()), float(xs.std(ddof=1) / math.sqrt(xs.size))]


def summarize(states, K):
    if not states:
        return {"n_states": 0}
    var_c, var_u, ratio, sep, dis, tau, top1 = [], [], [], [], [], [], []
    truth, truth_sep = [], []
    for s in states:
        v = np.asarray(s["rollout"], dtype=np.float64)   # [3, K]
        for i in range(v.shape[0]):
            for j in range(i + 1, v.shape[0]):
                dc = v[i] - v[j]
                du = v[i] - np.roll(v[j], 1)
                var_c.append(dc.var(ddof=1))
                var_u.append(du.var(ddof=1))
        means = v.mean(axis=1)
        order = np.argsort(-means, kind="stable")
        d = v[order[0]] - v[order[1]]
        se = d.std(ddof=1) / math.sqrt(K)
        s_sep = bool(d.mean() > 2 * se) if se > 0 else bool(d.mean() > 0)
        sep.append(s_sep)
        dis.append(bool(s["disagree"]))
        tau.append(kendall_tau(np.asarray(s["critic"]), means))
        top1.append(int(np.argmax(s["critic"])) == int(order[0]))
        if s.get("truth") is not None:
            truth.append(s["truth"])
            if s_sep:
                truth_sep.append(s["truth"])
    mc, mu = float(np.mean(var_c)), float(np.mean(var_u))
    tau_a = np.asarray([t for t in tau if not math.isnan(t)])
    return {
        "n_states": len(states),
        "coupling": {"var_diff_coupled_mean": mc, "var_diff_uncoupled_mean": mu,
                     "gain": mu / mc if mc > 0 else None, "n_pairs": len(var_c)},
        "separable_share": float(np.mean(sep)),
        "disagreement_share": float(np.mean(dis)),
        "disagreement_separable_share": float(np.mean([a and b for a, b in zip(dis, sep)])),
        "truth_probe_all": {"n": len(truth), "mean_se": mean_se(truth)},
        "truth_probe_separable": {"n": len(truth_sep), "mean_se": mean_se(truth_sep)},
        "critic_kendall_tau": {"n": int(tau_a.size), "mean_se": mean_se(tau_a)},
        "critic_top1_hit": float(np.mean(top1)),
        "policy_top1_hit": 1.0 - float(np.mean(dis)),
    }


def main(argv=None) -> int:
    from runtime_block import laufzeit_block
    import mosaic_rust

    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--model", required=True)
    ap.add_argument("--n-states", type=int, default=2000)
    ap.add_argument("--top-k", type=int, default=3)
    ap.add_argument("--k", type=int, default=8, help="Welten je Kandidat")
    ap.add_argument("--k-truth", type=int, default=8, help="frische Welten der Wahrheitsprobe")
    ap.add_argument("--batch-states", type=int, default=40, help="Park-Slots je Charge")
    ap.add_argument("--play-games", type=int, default=64, help="parallele Selbstspiel-Partien")
    ap.add_argument("--sample-prob", type=float, default=0.05)
    ap.add_argument("--margin-beta", type=float, default=1.0)
    ap.add_argument("--seed", type=int, required=True)
    ap.add_argument("--threads", type=int, default=0, help="rayon-Threads der Umgebung, 0 = alle")
    ap.add_argument("--device", default="auto")
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)

    t0, c0 = time.monotonic(), time.process_time()
    device = torch.device("cuda" if (args.device == "auto" and torch.cuda.is_available())
                          else ("cpu" if args.device == "auto" else args.device))
    model, flat_in, planes_c = load_net(args.model, device)
    G, B, K, TK = args.play_games, args.batch_states, args.k, args.top_k
    W = B * TK * K
    if B * 2 * args.k_truth > W:
        raise SystemExit("Worker reichen nicht fuer die Wahrheitsprobe")
    total = G + B + W
    env = mosaic_rust.BatchEnv(total, planes_channels=planes_c, flat_width=flat_in, threads=args.threads)
    api.check_phase_codes(env)
    n_actions = env.num_actions
    rng = np.random.default_rng(args.seed)
    next_game = [0]

    def game_seed():
        next_game[0] += 1
        return args.seed * 1000 + next_game[0]

    play = np.arange(G)
    park = np.arange(G, G + B)
    workers = np.arange(G + B, total)
    seeds0 = [game_seed() for _ in range(total)]
    env.reset_games(list(range(total)), seeds0, [s % 2 for s in seeds0])

    states = []          # fertige Stellungen
    pending = []         # gemerkte Stellungen der laufenden Charge
    counts = {"eligible_decisions": 0, "sampled": 0, "excluded_no_clone": 0, "dropped_park_full": 0,
              "games_finished": 0, "rollouts": 0, "rollouts_truncated": 0, "truth_rollouts": 0,
              "net_steps_rollout": 0}
    t_roll = 0.0
    batch_no = 0

    def process_batch():
        nonlocal t_roll, batch_no
        tb = time.monotonic()
        park_of = {p["state_id"]: int(park[j]) for j, p in enumerate(pending)}
        crit = critic_values(env, model, [park_of[p["state_id"]] for p in pending],
                             [p["top_ids"] for p in pending], n_actions, device, flat_in, args.margin_beta,
                             args.seed)
        jobs = [(p["state_id"], aid, w) for p in pending for aid in p["top_ids"] for w in range(K)]
        vals, tr = rollout_values(env, model, park_of, jobs, workers, n_actions, device, flat_in, args.seed)
        counts["rollouts"] += len(jobs)
        counts["rollouts_truncated"] += tr
        pos = 0
        truth_jobs, truth_owner = [], []
        for p, c in zip(pending, crit):
            v = vals[pos:pos + TK * K].reshape(TK, K)
            pos += TK * K
            means = v.mean(axis=1)
            best = int(np.argmax(means))
            if means[0] >= means[best]:
                best = 0          # Gleichstand mit dem Policy-Zug: keine Abweichung
            p["rollout"] = v.tolist()
            p["critic"] = c
            p["rollout_best"] = best
            p["disagree"] = best != 0
            p["truth"] = None
            if best != 0:
                for aid in (p["top_ids"][best], p["top_ids"][0]):
                    for w in range(args.k_truth):
                        truth_jobs.append((p["state_id"], aid, TRUTH_WORLD_OFFSET + w))
                truth_owner.append(p)
        if truth_jobs:
            tv, tr2 = rollout_values(env, model, park_of, truth_jobs, workers, n_actions, device, flat_in,
                                     args.seed)
            counts["truth_rollouts"] += len(truth_jobs)
            counts["rollouts_truncated"] += tr2
            for j, p in enumerate(truth_owner):
                seg = tv[j * 2 * args.k_truth:(j + 1) * 2 * args.k_truth].reshape(2, args.k_truth)
                p["truth"] = float(seg[0].mean() - seg[1].mean())
                p["truth_values"] = seg.tolist()
        states.extend(pending)
        pending.clear()
        batch_no += 1
        t_roll += time.monotonic() - tb
        n_d = sum(s["disagree"] for s in states)
        print(f"[Charge {batch_no}] Stellungen {len(states)}/{args.n_states}, Abweichungen {n_d}, "
              f"Rollouts {counts['rollouts'] + counts['truth_rollouts']}, Wanduhr {time.monotonic() - t0:.0f} s",
              flush=True)

    with torch.no_grad():
        while len(states) < args.n_states:
            ob = observe_subset(env, play)
            fin = np.nonzero(ob.done)[0]
            if fin.size:
                counts["games_finished"] += int(fin.size)
                ns = [game_seed() for _ in fin]
                env.reset_games([int(play[i]) for i in fin], ns, [s % 2 for s in ns])
                ob = observe_subset(env, play)
            rows = np.arange(G)
            lg = masked_logits(model, ob, rows, n_actions, device, flat_in)
            actions = lg.argmax(axis=1)
            legal = ob.mask.sum(axis=1)
            for g in rows:
                ph = int(ob.phase[g])
                if ph not in (api.PHASE_DRAFTING, api.PHASE_TILING) or legal[g] < TK:
                    continue
                counts["eligible_decisions"] += 1
                if rng.random() >= args.sample_prob:
                    continue
                if len(pending) + len(states) >= args.n_states:
                    continue
                if len(pending) >= B:
                    counts["dropped_park_full"] += 1
                    continue
                sid = len(states) + len(pending)
                slot = int(park[len(pending)])
                if not env.clone_into(int(play[g]), slot, world_seed(args.seed, sid, -1)):
                    counts["excluded_no_clone"] += 1
                    continue
                counts["sampled"] += 1
                top = np.argsort(-lg[g], kind="stable")[:TK]
                pending.append({"state_id": sid, "phase": "tiling" if ph == api.PHASE_TILING else "drafting",
                                "round": int(ob.round[g]), "mover": int(ob.to_move[g]),
                                "n_legal": int(legal[g]), "top_ids": [int(t) for t in top],
                                "top_logits": [float(lg[g, t]) for t in top]})
                assert int(top[0]) == int(actions[g])
            env.step_subset([int(p) for p in play], [int(a) for a in actions])
            if len(pending) >= B or (pending and len(pending) + len(states) >= args.n_states):
                process_batch()

    errs = [e for e in env.errors() if e]
    if errs:
        raise SystemExit(f"Umgebungsfehler: {errs[:3]}")
    n_roll = counts["rollouts"] + counts["truth_rollouts"]
    lb = laufzeit_block(t0, cpu_start=c0, threads=args.threads, n_units=n_roll, unit="rollout")
    lb["s_je_stellung"] = (time.monotonic() - t0) / max(1, len(states))
    lb["rollout_anteil_s"] = t_roll
    result = {
        "tool": "sibling_rollout_probe", "prereg": "evaluations/PREREG_coupled_sibling_rollouts.md par.3 R1",
        "cli_args": vars(args),
        "model_sha256": hashlib.sha256(pathlib.Path(args.model).read_bytes()).hexdigest(),
        "grundmenge": "Lern-Entscheide des Selbstspiels (beide Sitze, argmax) mit >= top_k legalen IDs, "
                      "Drafting und Tiling; Einheit Rollout-Wert = Endstand-Margin in Punkten aus Sicht des Ziehenden",
        "counts": counts,
        "summary_all": summarize(states, K),
        "summary_drafting": summarize([s for s in states if s["phase"] == "drafting"], K),
        "summary_tiling": summarize([s for s in states if s["phase"] == "tiling"], K),
        "laufzeit": lb,
        "states": states,
    }
    out = pathlib.Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, indent=1), encoding="utf-8")
    s = result["summary_all"]
    print(json.dumps({k: s[k] for k in s if k != "n_states"} | {"n_states": s["n_states"]}, indent=1), flush=True)
    print(f"Artefakt {out}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
