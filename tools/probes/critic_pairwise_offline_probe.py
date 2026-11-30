"""Kritiker offline auf Geschwister-Rollouts nachtrainieren (PREREG_critic_pairwise_offline.md).

Arme B (unveraendert), M (Regression der Punkte-/Gegner-Koepfe auf die Rollout-Mittel) und
P (M plus Paar-Verlust je Stellung). Gemessen wird auf zurueckgehaltenen Stellungen, wie gut
die Kritiker-Ordnung der Kandidaten (Punkte-Kopf minus Gegner-Kopf der Folgestellung, Sicht
des Ziehenden an der Wurzel) die Ordnung der Rollout-Mittel trifft.

Aufruf aus dem Repo-Wurzelverzeichnis:
    python -X utf8 -u tools/probes/critic_pairwise_offline_probe.py \
        --model evaluations/artifacts/ppo_k2_cont/ppo_u04374.pth \
        --train evaluations/artifacts/play_time_rollouts/accept_a_siblings.npz \
                evaluations/artifacts/play_time_rollouts/m2_siblings_seed20266604.npz \
        --test evaluations/artifacts/play_time_rollouts/m2_siblings_seed20266605.npz \
        --out evaluations/artifacts/critic_pairwise_offline/result.json
"""
from __future__ import annotations

import argparse
import copy
import json
import math
import pathlib
import sys
import time

for _p in (pathlib.Path(__file__).resolve().parents[1], pathlib.Path(__file__).resolve().parents[1] / "ppo",
           pathlib.Path(__file__).resolve().parents[2]):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

import numpy as np  # noqa: E402
import torch  # noqa: E402
import torch.nn.functional as F  # noqa: E402

import ppo_math as pm  # noqa: E402
from nosearch_match import load_net  # noqa: E402
from runtime_block import laufzeit_block  # noqa: E402  # konvention-ok: Pflichtblock-Helfer aus tools/


def load_groups(paths, flat_in):
    """Kandidaten je Stellung, ohne Partieende-Kandidaten; nur Stellungen mit >= 2 Kandidaten."""
    groups = []
    for fi, p in enumerate(paths):
        z = np.load(p)
        keep = ~z["done"].astype(bool)
        state = z["state"][keep]
        planes = z["planes"][keep]
        flat = z["flat"][keep][:, :flat_in]
        same = z["same_mover"][keep].astype(bool)
        own = z["own"][keep].astype(np.float64)
        opp = z["opp"][keep].astype(np.float64)
        order = np.argsort(state, kind="stable")
        bounds = np.flatnonzero(np.diff(state[order])) + 1
        for idx in np.split(order, bounds):
            if idx.size < 2:
                continue
            groups.append({
                "file": fi,
                "planes": planes[idx], "flat": flat[idx], "same": same[idx],
                # Ziel: Margin aus Sicht des Ziehenden an der Wurzel, ungeklemmt, je Welt [n, K].
                "margin_w": own[idx] - opp[idx],
                # Kopf-Ziele aus Sicht des in der Folgestellung Ziehenden (Punkte * 0,01).
                "pts_target": np.where(same[idx], own[idx].mean(1), opp[idx].mean(1)) * 0.01,
                "opp_target": np.where(same[idx], opp[idx].mean(1), own[idx].mean(1)) * 0.01,
            })
    return groups


def heads(model, out):
    import neural_net
    named = neural_net.named_outputs(model, out)  # K7: per Name
    return named["points"].squeeze(-1), named["opp_points"].squeeze(-1)


def batch_tensors(gs, device):
    planes = np.concatenate([g["planes"] for g in gs]).astype(np.float32)
    flat = np.concatenate([g["flat"] for g in gs]).astype(np.float32)
    sign = np.concatenate([np.where(g["same"], 1.0, -1.0) for g in gs]).astype(np.float32)
    seg = np.concatenate([np.full(len(g["same"]), i) for i, g in enumerate(gs)])
    return (torch.from_numpy(planes).to(device), torch.from_numpy(flat).to(device),
            torch.from_numpy(sign).to(device), seg)


def predict(model, groups, device, chunk=512):
    """Kritiker-Margin je Kandidat in Punkten, Sicht des Ziehenden an der Wurzel."""
    model.eval()
    out = []
    with torch.no_grad():
        for a in range(0, len(groups), chunk):
            gs = groups[a:a + chunk]
            xp, xf, sign, seg = batch_tensors(gs, device)
            p, o = heads(model, model(xp, xf))
            v = ((p - o) * sign * 100.0).float().cpu().numpy()
            for i in range(len(gs)):
                out.append(v[seg == i])
    return out


def kendall_tau(x, y) -> float:
    s = pairs = 0
    for i in range(len(x)):
        for j in range(i + 1, len(x)):
            a, b = np.sign(x[i] - x[j]), np.sign(y[i] - y[j])
            if a != 0 and b != 0:
                s += int(a == b) - int(a != b)
                pairs += 1
    return s / pairs if pairs else float("nan")


def mean_se(xs):
    xs = np.asarray([x for x in xs if not math.isnan(x)], dtype=np.float64)
    return {"n": int(xs.size), "mean": float(xs.mean()), "se": float(xs.std(ddof=1) / math.sqrt(xs.size))}


def per_state_scores(preds, groups):
    taus, top1, mae = [], [], []
    for v, g in zip(preds, groups):
        y = g["margin_w"].mean(1)
        taus.append(kendall_tau(v, y))
        top1.append(float(int(np.argmax(v)) == int(np.argmax(y))))
        mae.append(float(np.mean(np.abs(v - y))))
    return np.asarray(taus), np.asarray(top1), np.asarray(mae)


def paired(a, b):
    ok = ~(np.isnan(a) | np.isnan(b))
    return mean_se((a - b)[ok])


def train_arm(base, groups, pairwise, args, device):
    model = copy.deepcopy(base)
    model.train()
    opt = torch.optim.Adam(model.parameters(), lr=args.lr)
    rng = np.random.default_rng(args.seed)
    steps = 0
    t0 = time.monotonic()
    for ep in range(args.epochs):
        perm = rng.permutation(len(groups))
        sums = {"reg": 0.0, "pair": 0.0, "n": 0}
        for a in range(0, len(perm), args.batch):
            gs = [groups[i] for i in perm[a:a + args.batch]]
            xp, xf, sign, seg = batch_tensors(gs, device)
            pts_t = torch.from_numpy(np.concatenate([g["pts_target"] for g in gs]).astype(np.float32)).to(device)
            opp_t = torch.from_numpy(np.concatenate([g["opp_target"] for g in gs]).astype(np.float32)).to(device)
            p, o = heads(model, model(xp, xf))
            loss = pm.scalar_value_loss(p, pts_t) + pm.scalar_value_loss(o, opp_t)
            sums["reg"] += float(loss.item())
            if pairwise:
                v = (p - o) * sign * 100.0
                seg_t = torch.from_numpy(seg).to(device)
                pl = []
                for i, g in enumerate(gs):
                    vi = v[seg_t == i]
                    y = torch.from_numpy(g["margin_w"].mean(1).astype(np.float32)).to(device)
                    iu, ju = torch.triu_indices(len(y), len(y), offset=1, device=device)
                    logit = (vi[iu] - vi[ju]) / args.pair_t
                    target = torch.sigmoid((y[iu] - y[ju]) / args.pair_t)
                    pl.append(F.binary_cross_entropy_with_logits(logit, target))
                pair_loss = torch.stack(pl).mean()
                loss = loss + args.pair_w * pair_loss
                sums["pair"] += float(pair_loss.item())
            opt.zero_grad(set_to_none=True)
            loss.backward()
            opt.step()
            steps += 1
            sums["n"] += 1
        print(f"[{'P' if pairwise else 'M'}] Epoche {ep + 1}/{args.epochs}: reg {sums['reg'] / sums['n']:.5f}"
              + (f", pair {sums['pair'] / sums['n']:.4f}" if pairwise else "")
              + f", {time.monotonic() - t0:.0f} s", flush=True)
    model.eval()
    return model, steps


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--model", required=True)
    ap.add_argument("--train", nargs="+", required=True)
    ap.add_argument("--test", nargs="+", required=True)
    ap.add_argument("--epochs", type=int, default=3)
    ap.add_argument("--batch", type=int, default=256, help="Stellungen je Minibatch")
    ap.add_argument("--lr", type=float, default=2e-5)
    ap.add_argument("--pair-t", type=float, default=5.0, help="Temperatur des Paar-Verlusts in Punkten")
    ap.add_argument("--pair-w", type=float, default=1.0)
    ap.add_argument("--seed", type=int, default=20266606)
    ap.add_argument("--device", default="auto")
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)
    t0, c0 = time.monotonic(), time.process_time()
    device = torch.device("cuda" if args.device == "auto" and torch.cuda.is_available() else
                          ("cpu" if args.device == "auto" else args.device))
    torch.manual_seed(args.seed)
    base, flat_in, _ = load_net(args.model, device)
    train = load_groups(args.train, flat_in)
    test = load_groups(args.test, flat_in)
    print(f"Training {len(train)} Stellungen ({sum(len(g['same']) for g in train)} Kandidaten), "
          f"Test {len(test)} ({sum(len(g['same']) for g in test)})", flush=True)

    # Rauschdecke: Welten 0-3 gegen 4-7.
    half = [kendall_tau(g["margin_w"][:, :4].mean(1), g["margin_w"][:, 4:].mean(1)) for g in test]

    results = {}
    scores = {}
    for name in ("B", "M", "P"):
        if name == "B":
            model, steps = base, 0
        else:
            torch.manual_seed(args.seed)
            model, steps = train_arm(base, train, name == "P", args, device)
        tau, top1, mae = per_state_scores(predict(model, test, device), test)
        tau_tr, _, _ = per_state_scores(predict(model, train, device), train)
        scores[name] = tau
        results[name] = {"steps": steps, "test_tau": mean_se(tau), "test_top1": float(top1.mean()),
                         "test_mae_points": float(mae.mean()), "train_tau": mean_se(tau_tr)}
        print(f"[{name}] Test-tau {results[name]['test_tau']['mean']:.4f} "
              f"(SE {results[name]['test_tau']['se']:.4f}), Top-1 {results[name]['test_top1']:.3f}, "
              f"MAE {results[name]['test_mae_points']:.2f} Punkte, Trainings-tau "
              f"{results[name]['train_tau']['mean']:.4f}", flush=True)

    out = {
        "tool": "critic_pairwise_offline_probe",
        "prereg": "evaluations/PREREG_critic_pairwise_offline.md",
        "args": vars(args),
        "n_train_states": len(train), "n_test_states": len(test),
        "noise_ceiling_split_half_tau": mean_se(half),
        "arms": results,
        "paired": {"P_minus_B": paired(scores["P"], scores["B"]), "M_minus_B": paired(scores["M"], scores["B"]),
                   "P_minus_M": paired(scores["P"], scores["M"])},
        "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=torch.get_num_threads()),
    }
    pathlib.Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    pathlib.Path(args.out).write_text(json.dumps(out, indent=2, ensure_ascii=False), encoding="utf-8")
    print(json.dumps({k: out[k] for k in ("noise_ceiling_split_half_tau", "paired")}, indent=1), flush=True)
    print(f"Artefakt {args.out}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
