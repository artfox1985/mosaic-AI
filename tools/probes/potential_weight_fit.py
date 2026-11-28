# -*- coding: utf-8 -*-
"""Gewichtsfrage der Potential-Belohnung (PREREG_entity_search_hybrid.md par.3).

Spielt Partien eines Netzes gegen sich selbst ueber BatchEnv (ohne Suche, Sampling mit
den Rezept-Temperaturen 0,4 / Tiling 1,0), zerlegt an jedem Entscheid das Potential des Ziehenden und seines Gegners in
seine Bestandteile und passt je Runde lineare Gewichte an den REST-Ertrag an:

    y_own    = Endstand_eigen (ungeklemmt) - Stand_eigen jetzt
    y_margin = (Endstand_eigen - Endstand_fremd) - (Stand_eigen - Stand_fremd)

Bestandteile (aus `BatchEnv.potentials`, Differenzen zweier Aufrufe, `batch_env.rs` `potential`):
    plates  = potentials(1, F, F, 0) - Stand     (Plattenfortschritt alpha 1 plus Platte 6)
    pending = potentials(1, T, F, 0) - potentials(1, F, F, 0)   (faellige Strafe)
    hull    = potentials(1, F, F, 1) - potentials(1, F, F, 0)   (Huellenterm je Einheit Gewicht)
    rest    = potentials(1, F, T, 0) - potentials(1, F, F, 0)   (Rundenprojektion statt Strafe)
    plates05, plates2: Plattenfortschritt mit alpha 0,5 und 2

Vergleich auf gehaltenen Partien (k-fach nach Paaren): Bezug = Rezept-Gewichte (plates 1, pending 1,
hull 0,25) plus angepasste Konstante je Runde; daneben Rezept ohne Konstante und angepasste Gewichte je Runde. Fehlermass: mittlerer quadratischer
Fehler je Entscheid, SE per Bootstrap ueber Bloecke zu `--block-size` Paaren.

    python -X utf8 -u tools/probes/potential_weight_fit.py --net evaluations/artifacts/ppo_k2_cont/ppo_u04374.pth \
        --pairs 200 --out evaluations/artifacts/entity_search_hybrid/potential_weight_fit.json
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
import torch  # noqa: E402

import batch_env_api as api  # noqa: E402
from nosearch_match import choose, load_net  # noqa: E402
from runtime_block import laufzeit_block  # noqa: E402  # konvention-ok: Pflichtblock-Helfer aus tools/

COMPONENTS = ["plates", "pending", "hull", "rest", "plates05", "plates2"]
RECIPE = {"plates": 1.0, "pending": 1.0, "hull": 0.25}  # models/ppo_entity.recipe.json (alpha 1, Strafe, Huelle 0,25)
MODELS = {
    "recipe_fixed": None,
    "recipe_plus_const": [],
    "fit_recipe_terms": ["plates", "pending", "hull"],
    "fit_with_round_estimate": ["plates", "rest", "hull"],
    "fit_all": ["plates", "pending", "hull", "rest", "plates05", "plates2"],
}


def components(env, n):
    def pot(alpha, pend, rnd, hull):
        return np.asarray(env.potentials(alpha, pend, rnd, hull), dtype=np.float64).reshape(n, 2)
    score = np.asarray(env.scores_unclamped(), dtype=np.float64).reshape(n, 2)
    base = pot(1.0, False, False, 0.0)
    return score, {
        "plates": base - score,
        "pending": pot(1.0, True, False, 0.0) - base,
        "hull": pot(1.0, False, False, 1.0) - base,
        "rest": pot(1.0, False, True, 0.0) - base,
        "plates05": pot(0.5, False, False, 0.0) - score,
        "plates2": pot(2.0, False, False, 0.0) - score,
    }


def design(rows, terms, margin):
    """Spalten: Konstante, dann je Term eigen (und bei margin eigen minus fremd)."""
    cols = [np.ones(len(rows["round"]))]
    for t in terms:
        cols.append(rows[t + "_own"] - rows[t + "_opp"] if margin else rows[t + "_own"])
    return np.stack(cols, axis=1)


def recipe_pred(rows, margin):
    p = np.zeros(len(rows["round"]))
    for t, w in RECIPE.items():
        p += w * (rows[t + "_own"] - rows[t + "_opp"] if margin else rows[t + "_own"])
    return p


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--net", required=True)
    ap.add_argument("--pairs", type=int, default=200)
    ap.add_argument("--n-envs", type=int, default=40)
    ap.add_argument("--temperature", type=float, default=0.4, help="ausser Tiling (Rezept temperature_other)")
    ap.add_argument("--temperature-tiling", type=float, default=1.0, help="Rezept temperature_tiling")
    ap.add_argument("--seed", type=int, default=20266921)
    ap.add_argument("--folds", type=int, default=5)
    ap.add_argument("--block-size", type=int, default=5)
    ap.add_argument("--boot", type=int, default=2000)
    ap.add_argument("--threads", type=int, default=0)
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)
    if args.pairs % args.block_size or args.pairs % args.folds:
        raise SystemExit("--pairs muss durch --block-size und --folds teilbar sein")
    t0, c0 = time.monotonic(), time.process_time()
    import mosaic_rust
    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    gen = torch.Generator(device=device)
    gen.manual_seed(args.seed)
    net, fw, pc = load_net(args.net, device)

    keys = ["pair", "round", "phase"] + [c + s for c in COMPONENTS for s in ("_own", "_opp")] + ["score_own", "score_opp"]
    rec = {k: [] for k in keys}
    rec_game = []  # globale Partie-Nummer je Entscheid
    seat_rec = []
    finals = {}
    seeds_all = [args.seed * 1_000_003 + i for i in range(args.pairs)]
    env = None
    for start in range(0, args.pairs, args.n_envs // 2):
        chunk = seeds_all[start:start + args.n_envs // 2]
        n = 2 * len(chunk)
        if env is None or env.num_games != n:
            env = mosaic_rust.BatchEnv(n, planes_channels=pc, flat_width=fw, threads=args.threads)
            api.check_phase_codes(env)
        seeds = [s for s in chunk for _ in (0, 1)]
        env.reset(seeds, [i % 2 for i in range(n)])  # Paar = gleicher Seed, Startspieler getauscht
        n_actions = env.num_actions
        while True:
            ob = api.observe(env)
            live = ~ob.done
            if not live.any():
                break
            idx = np.nonzero(live)[0]
            score, comp = components(env, n)
            for g in idx:
                me = int(ob.to_move[g])
                rec["pair"].append(start + g // 2)
                rec["round"].append(int(ob.round[g]))
                rec["phase"].append(int(ob.phase[g]))
                rec["score_own"].append(score[g, me])
                rec["score_opp"].append(score[g, 1 - me])
                for c in COMPONENTS:
                    rec[c + "_own"].append(comp[c][g, me])
                    rec[c + "_opp"].append(comp[c][g, 1 - me])
                rec_game.append(2 * start + int(g))
                seat_rec.append(me)
            actions = np.full(n, -1, dtype=np.int64)
            with torch.no_grad():
                til = ob.phase[idx] == api.PHASE_TILING
                for sel, temp in ((idx[til], args.temperature_tiling), (idx[~til], args.temperature)):
                    if sel.size:
                        actions[sel] = choose(net, ob, sel, n_actions, device, temp, gen, fw)
            api.step(env, actions)
        su = np.asarray(env.scores_unclamped(), dtype=np.float64).reshape(n, 2)
        trunc = np.asarray(env.truncated(), dtype=bool)
        errs = [e for e in env.errors() if e]
        if errs:
            raise SystemExit(f"Umgebungsfehler: {errs[:3]}")
        for g in range(n):
            finals[2 * start + g] = (su[g], bool(trunc[g]))
        print(f"Paare {start + len(chunk)}/{args.pairs}, Entscheide {len(rec_game)}, "
              f"{time.monotonic() - t0:.0f} s", flush=True)

    rows = {k: np.asarray(v, dtype=np.float64) for k, v in rec.items()}
    gid = np.asarray(rec_game)
    seat = np.asarray(seat_rec)
    keep = np.array([not finals[g][1] for g in gid])
    fin_own = np.array([finals[g][0][s] for g, s in zip(gid, seat)])
    fin_opp = np.array([finals[g][0][1 - s] for g, s in zip(gid, seat)])
    rows = {k: v[keep] for k, v in rows.items()}
    fin_own, fin_opp = fin_own[keep], fin_opp[keep]
    targets = {"own": fin_own - rows["score_own"],
               "margin": (fin_own - fin_opp) - (rows["score_own"] - rows["score_opp"])}
    pair = rows["pair"].astype(np.int64)
    fold = pair % args.folds
    rounds = sorted(set(rows["round"].astype(int).tolist()))

    result_targets = {}
    for tname, y in targets.items():
        margin = tname == "margin"
        preds = {}
        weights = {}
        for mname, terms in MODELS.items():
            pred = np.zeros_like(y)
            if terms is None:
                pred = recipe_pred(rows, margin)
            elif not terms:
                # Rezept-Gewichte fest, nur Konstante je Runde (Bezug der Leseregel, par.5).
                rp = recipe_pred(rows, margin)
                weights[mname] = {}
                for r in rounds:
                    rsel = rows["round"] == r
                    for f in range(args.folds):
                        tr, te = rsel & (fold != f), rsel & (fold == f)
                        if te.any():
                            pred[te] = rp[te] + np.mean((y - rp)[tr])
                    weights[mname][str(r)] = {"const": float(np.mean((y - rp)[rsel])), **RECIPE}
            else:
                weights[mname] = {}
                for r in rounds:
                    rsel = rows["round"] == r
                    for f in range(args.folds):
                        tr, te = rsel & (fold != f), rsel & (fold == f)
                        if te.any():
                            beta, *_ = np.linalg.lstsq(design({k: v[tr] for k, v in rows.items()}, terms, margin),
                                                       y[tr], rcond=None)
                            pred[te] = design({k: v[te] for k, v in rows.items()}, terms, margin) @ beta
                    beta_all, *_ = np.linalg.lstsq(design({k: v[rsel] for k, v in rows.items()}, terms, margin),
                                                   y[rsel], rcond=None)
                    weights[mname][str(r)] = dict(zip(["const"] + terms, [float(b) for b in beta_all]))
            preds[mname] = pred
        # Block-Bootstrap der MSE-Differenz zu recipe_plus_const (Bezug).
        block = pair // args.block_size
        ub = np.unique(block)
        rng = np.random.default_rng(args.seed)
        se_sq = {m: (y - p) ** 2 for m, p in preds.items()}
        blk_sum = {m: np.array([v[block == b].sum() for b in ub]) for m, v in se_sq.items()}
        blk_n = np.array([(block == b).sum() for b in ub])
        REF = "recipe_plus_const"
        boot = {m: [] for m in preds if m != REF}
        for _ in range(args.boot):
            j = rng.integers(0, ub.size, size=ub.size)
            nn = blk_n[j].sum()
            base = blk_sum[REF][j].sum() / nn
            for m in boot:
                boot[m].append((blk_sum[m][j].sum() / nn - base) / base)
        models_out = {}
        for m, p in preds.items():
            by_round = {}
            for r in rounds:
                rs = rows["round"] == r
                by_round[str(r)] = {"n": int(rs.sum()), "mse": float(np.mean((y[rs] - p[rs]) ** 2)),
                                    "var_y": float(np.var(y[rs]))}
            entry = {"mse": float(np.mean((y - p) ** 2)), "rmse": float(np.sqrt(np.mean((y - p) ** 2))),
                     "by_round": by_round}
            if m in boot:
                b = np.asarray(boot[m])
                entry["rel_mse_change_vs_ref"] = float(np.mean((y - p) ** 2) / np.mean((y - preds[REF]) ** 2) - 1)
                entry["rel_change_ci95"] = [float(np.quantile(b, 0.025)), float(np.quantile(b, 0.975))]
                entry["rel_change_se"] = float(b.std(ddof=1))
            models_out[m] = entry
        result_targets[tname] = {"var_y": float(np.var(y)), "models": models_out, "weights_full_fit": weights}

    out = {
        "tool": "potential_weight_fit", "prereg": "evaluations/PREREG_entity_search_hybrid.md",
        "net": str(args.net).replace("\\", "/"), "pairs": args.pairs, "temperature": args.temperature, "temperature_tiling": args.temperature_tiling,
        "seed": args.seed, "folds": args.folds, "block_size": args.block_size,
        "n_decisions": int(keep.sum()), "n_decisions_dropped_truncated": int((~keep).sum()),
        "population": "alle Entscheide (Drafting, Tiling, Start) beider Sitze, Selbstspiel des Netzes",
        "unit": "Punkte (ungeklemmt) Rest-Ertrag ab dem Entscheid; mse in Punkte^2 je Entscheid",
        "recipe_weights": RECIPE, "reference_model": "recipe_plus_const", "targets": result_targets,
        "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=args.threads, n_games=2 * args.pairs),
    }
    p = pathlib.Path(args.out)
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(json.dumps(out, indent=1, ensure_ascii=False), encoding="utf-8")
    for tname, t in result_targets.items():
        print(f"Ziel {tname}: Var {t['var_y']:.1f}", flush=True)
        for m, e in t["models"].items():
            extra = (f"  rel {e['rel_mse_change_vs_ref']:+.3f} KI [{e['rel_change_ci95'][0]:+.3f}, "
                     f"{e['rel_change_ci95'][1]:+.3f}]") if "rel_change_ci95" in e else ""
            print(f"  {m:26s} RMSE {e['rmse']:6.2f}{extra}", flush=True)
    print(f"Artefakt {p}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
