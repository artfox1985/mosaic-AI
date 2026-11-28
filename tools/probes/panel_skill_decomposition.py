"""Panel-Diagnose: Punkte je Spieler in "Punkte machen" (s) und "Gegner druecken" (d) zerlegen
(PREREG_base_and_specialist.md par.3).

Modell je Partie und Seite: Punkte(X gegen Y) = mu + s_X - d_Y + e, kleinste Quadrate ueber alle
Partien der uebergebenen Match-Artefakte (`nosearch_match.py --log-games`), Bezugspunkt
s(ref) = d(ref) = 0. SE per Block-Bootstrap (Bloecke zu `--block-size` Paaren je Match). Reste je
Paarung als Stil-Abhaengigkeit. Mit `_critic.npz` neben einem Artefakt (`--log-critic`) dazu der
Fehler von Punkte- und Gegner-Kopf je Netz und Gegner.

    python -X utf8 -u tools/probes/panel_skill_decomposition.py --ref U4374 \
        --matches evaluations/artifacts/base_specialist_stage0/*.json --out .../panel_result.json
"""
from __future__ import annotations

import argparse
import glob
import json
import math
import pathlib
import sys
import time

for _p in (pathlib.Path(__file__).resolve().parents[1],):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

import numpy as np  # noqa: E402

from runtime_block import laufzeit_block  # noqa: E402  # konvention-ok: Pflichtblock-Helfer aus tools/


def load_match(path):
    m = json.loads(pathlib.Path(path).read_text(encoding="utf-8"))
    rows = []  # (pair_index, player, opponent, points)
    for g in m["games"]:
        names = g["side_names"]  # Sitz 0, Sitz 1
        for seat in (0, 1):
            rows.append((int(g["pair_index"]), names[seat], names[1 - seat], float(g["scores"][seat])))
    return m, rows


def fit(rows, players, ref):
    """Kleinste Quadrate fuer mu, s, d mit s(ref) = d(ref) = 0. Rueckgabe dict und Reste."""
    free = [p for p in players if p != ref]
    col = {p: i for i, p in enumerate(free)}
    k = 1 + 2 * len(free)
    X = np.zeros((len(rows), k))
    y = np.zeros(len(rows))
    for r, (_, x, o, pts) in enumerate(rows):
        X[r, 0] = 1.0
        if x in col:
            X[r, 1 + col[x]] = 1.0
        if o in col:
            X[r, 1 + len(free) + col[o]] = -1.0
        y[r] = pts
    beta, *_ = np.linalg.lstsq(X, y, rcond=None)
    s = {ref: 0.0, **{p: float(beta[1 + col[p]]) for p in free}}
    d = {ref: 0.0, **{p: float(beta[1 + len(free) + col[p]]) for p in free}}
    return {"mu": float(beta[0]), "s": s, "d": d}, y - X @ beta


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--matches", nargs="+", required=True)
    ap.add_argument("--ref", required=True, help="Spielername mit s = d = 0")
    ap.add_argument("--block-size", type=int, default=5)
    ap.add_argument("--boot", type=int, default=2000)
    ap.add_argument("--seed", type=int, default=20266950)
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)
    t0, c0 = time.monotonic(), time.process_time()
    paths = sorted({p for pat in args.matches for p in glob.glob(pat) if not p.endswith("_metrics.json")})
    matches = []
    for p in paths:
        m, rows = load_match(p)
        matches.append({"path": p, "m": m, "rows": rows})
        print(f"{p}: {m['name_a']} gegen {m['name_b']}, {len(m['games'])} Partien", flush=True)
    players = sorted({r[1] for mt in matches for r in mt["rows"]})
    if args.ref not in players:
        raise SystemExit(f"--ref {args.ref} nicht unter {players}")
    all_rows = [r for mt in matches for r in mt["rows"]]
    est, res = fit(all_rows, players, args.ref)

    # Block-Bootstrap je Match.
    rng = np.random.default_rng(args.seed)
    boot_s = {p: [] for p in players}
    boot_d = {p: [] for p in players}
    blocks = []
    for mt in matches:
        by_block = {}
        for r in mt["rows"]:
            by_block.setdefault(r[0] // args.block_size, []).append(r)
        blocks.append(list(by_block.values()))
    for _ in range(args.boot):
        rows_b = []
        for bl in blocks:
            for j in rng.integers(0, len(bl), size=len(bl)):
                rows_b.extend(bl[j])
        e_b, _ = fit(rows_b, players, args.ref)
        for p in players:
            boot_s[p].append(e_b["s"][p])
            boot_d[p].append(e_b["d"][p])
    se = lambda xs: float(np.std(xs, ddof=1))  # noqa: E731

    # Reste je Paarung (X gegen Y), Mittel und Block-SE.
    cells = {}
    pos = 0
    for mt in matches:
        for r in mt["rows"]:
            cells.setdefault((r[1], r[2]), []).append((r[0] // args.block_size, res[pos]))
            pos += 1
    resid = {}
    for (x, o), vals in cells.items():
        bm = {}
        for b, v in vals:
            bm.setdefault(b, []).append(v)
        means = np.array([np.mean(v) for v in bm.values()])
        resid[f"{x} gegen {o}"] = {"mean": float(np.mean([v for _, v in vals])),
                                   "block_se": float(means.std(ddof=1) / math.sqrt(means.size)) if means.size > 1 else None,
                                   "n_sides": len(vals)}
    rms = {p: float(math.sqrt(np.mean([c["mean"] ** 2 for k, c in resid.items() if k.startswith(p + " gegen ")])))
           for p in players if any(k.startswith(p + " gegen ") for k in resid)}

    # Kritiker je Netz und Gegner.
    critic = {}
    for mt in matches:
        cp = pathlib.Path(mt["path"]).with_name(pathlib.Path(mt["path"]).stem + "_critic.npz")
        if not cp.exists():
            continue
        z = np.load(cp)
        fin_a = dict(zip(z["final_game"].tolist(), z["final_a"].tolist()))
        fin_b = dict(zip(z["final_game"].tolist(), z["final_b"].tolist()))
        for side, (me, other) in ((0, (mt["m"]["name_a"], mt["m"]["name_b"])), (1, (mt["m"]["name_b"], mt["m"]["name_a"]))):
            sel = z["side"] == side
            if not sel.any():
                continue
            own_t = np.array([fin_a[g] if side == 0 else fin_b[g] for g in z["game"][sel]], dtype=np.float64)
            opp_t = np.array([fin_b[g] if side == 0 else fin_a[g] for g in z["game"][sel]], dtype=np.float64)
            po, pp = z["pred_own"][sel].astype(np.float64), z["pred_opp"][sel].astype(np.float64)
            by_round = {}
            for rnd in sorted(set(z["round"][sel].tolist())):
                rs = z["round"][sel] == rnd
                by_round[str(rnd)] = {"n": int(rs.sum()), "mae_own": float(np.mean(np.abs(po[rs] - own_t[rs]))),
                                      "mae_opp": float(np.mean(np.abs(pp[rs] - opp_t[rs])))}
            critic[f"{me} gegen {other}"] = {
                "n_decisions": int(sel.sum()),
                "mae_own": float(np.mean(np.abs(po - own_t))), "mae_opp": float(np.mean(np.abs(pp - opp_t))),
                "corr_own": float(np.corrcoef(po, own_t)[0, 1]), "corr_opp": float(np.corrcoef(pp, opp_t)[0, 1]),
                "corr_margin": float(np.corrcoef(po - pp, own_t - opp_t)[0, 1]), "by_round": by_round}

    out = {
        "tool": "panel_skill_decomposition", "prereg": "evaluations/PREREG_base_and_specialist.md",
        "matches": paths, "ref": args.ref, "n_sides": len(all_rows), "mu": est["mu"],
        "unit": "Punkte je Partie und Seite (geklemmt, wie die Arena)",
        "players": {p: {"s": est["s"][p], "s_se": se(boot_s[p]), "d": est["d"][p], "d_se": se(boot_d[p]),
                        "residual_rms": rms.get(p)} for p in players},
        "residuals": resid, "critic": critic,
        "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=1),
    }
    pathlib.Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    pathlib.Path(args.out).write_text(json.dumps(out, indent=1, ensure_ascii=False), encoding="utf-8")
    for p in players:
        q = out["players"][p]
        print(f"{p:10s} s {q['s']:+7.2f} (SE {q['s_se']:.2f})  d {q['d']:+7.2f} (SE {q['d_se']:.2f})  "
              f"Rest-RMS {q['residual_rms'] if q['residual_rms'] is None else round(q['residual_rms'], 2)}", flush=True)
    print(f"Artefakt {args.out}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
