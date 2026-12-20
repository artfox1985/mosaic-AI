# -*- coding: utf-8 -*-
"""Abstand des rohen Netzes zum EINZELNEN gegen das GEMITTELTE Suchziel
(PREREG_entity_g4_experiment_plan.md par.7 Nr. 8).

Daten und Zuordnung wie `tools/probes/g3_target_noise_floor.py` (drei Laeufe, gleiche Stellungen, n 14.407
erwartet). Prior q: rohes Netz auf dem Zustand des Schueler-Records, Datenweg wie
`tools/probes/net_search_divergence.py` (Val-Cache, maskierte Softmax ueber legale Aktions-IDs, Glaettung).

Je Stellung (alle ueber Aktions-IDs, Ziele auf die legalen IDs normiert):
  kl_s / kl_t / kl_h   KL(Ziel || q) fuer Schueler, Lehrer N, Lehrer 2N
  kl_mean2 / kl_mean3  KL(Mittelziel || q), k = 2 (s, t) bzw. k = 3 (s, t, h)
  js2 / js3            mittlere KL der Einzelziele zum Mittelziel (ohne Glaettung)
  Identitaet: Mittel(KL(Ziel_i || q)) = KL(Mittelziel || q) + js  (die Glaettung von q hebt sich weg)
  fav_s / fav_t / fav_m2 / fav_m3  Prior-Favorit schneidet den Favoriten des jeweiligen Ziels

Aufruf:
  python -X utf8 -u tools/probes/averaged_target_gap.py --device cpu --threads 4 --allow-build \\
      --out evaluations/artifacts/averaged_target_gap.json
"""
from __future__ import annotations

import argparse
import glob
import json
import math
import os
import sys
import time
from collections import defaultdict
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
for _p in (ROOT, ROOT / "engine" / "py", ROOT / "tools", Path(__file__).resolve().parent):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

from g3_target_noise_floor import boot, game_key, load_run  # noqa: E402
import net_search_divergence as nsd  # noqa: E402

PREREG = "PREREG_entity_g4_experiment_plan.md par.7 Nr. 8"
ROUND_KEYS = ("R1", "R2", "R3", "R4", "R5")
METRICS = ("kl_s", "kl_t", "kl_h", "kl_mean2", "kl_mean3", "js2", "js3",
           "avg_kl2", "avg_kl3", "fav_s", "fav_t", "fav_m2", "fav_m3")


def kl_plain(p: np.ndarray, m: np.ndarray) -> float:
    """KL(p || m) ohne Glaettung ueber p > 0 (m > 0 wo p > 0 per Konstruktion)."""
    nz = p > 0
    return float(np.sum(p[nz] * np.log(p[nz] / m[nz])))


def normed(v: np.ndarray, legal: np.ndarray):
    p = np.where(legal, v, 0.0)
    s = p.sum()
    return p / s if s > 0 else None


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--student", default="g2-b90s1-smoke1pass")
    ap.add_argument("--low", default="g2-b90s1-sims-tN")
    ap.add_argument("--high", default="g2-b90s1-sims-t2N")
    ap.add_argument("--checkpoint", default="models/alphazero_g2-b87s1.pth")
    ap.add_argument("--train-manifest", default="models/manifest_train_g2-b25s1_p_20261203_163844.json")
    ap.add_argument("--kl-eps", type=float, default=nsd.KL_EPS_DEFAULT)
    ap.add_argument("--batch-size", type=int, default=1024)
    ap.add_argument("--device", default="cpu", choices=["cuda", "cpu"])
    ap.add_argument("--threads", type=int, default=4)
    ap.add_argument("--allow-build", action="store_true")
    ap.add_argument("--expected-n", type=int, default=14407)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    args.margin_fields = False
    t0, c0 = time.monotonic(), time.process_time()
    os.chdir(ROOT)

    # 1. Umgebung vor den Projekt-Importen
    import checkpoint_val_eval as cve
    _env, recipe, _src, _man = cve.resolve_env_and_recipe(args)
    data_encoder = "2d" if recipe["encoder"] == "entity" else recipe["encoder"]
    import torch
    from config import DATA_DIR, NUM_ACTIONS
    import corpus_dataset
    from corpus_io import load_records
    from neural_net import (action_to_id, build_model_from_checkpoint, named_outputs,
                            unpack_masks_batch, unpack_planes_batch)
    torch.set_num_threads(args.threads)
    device = torch.device(args.device)

    # 2. Schueler-Dateien, Val-Cache
    val_files = sorted(glob.glob(str(DATA_DIR / f"selfplay_{args.student}_*.pkl")))
    if not val_files:
        raise SystemExit("ABBRUCH: keine Schueler-Dateien")
    wk = corpus_dataset.window_cache_key(
        str(DATA_DIR), val_files, value_target_variant=recipe["value_target_variant"],
        encoder=data_encoder, conjunction_head=bool(recipe.get("conjunction_head", False)),
        moon_target_source=recipe["moon_target_source"])
    cache_path = DATA_DIR / f".cache_{wk.key}.h5"
    if not cache_path.exists() and not args.allow_build:
        raise SystemExit(f"ABBRUCH: Val-Cache {cache_path.name} fehlt, --allow-build")
    cache_existed = cache_path.exists()
    ds = corpus_dataset.MosaicDataset(str(DATA_DIR), files=val_files,
                                      value_target_variant=recipe["value_target_variant"],
                                      encoder=data_encoder,
                                      conjunction_head=bool(recipe.get("conjunction_head", False)),
                                      moon_target_source=recipe["moon_target_source"])
    ranges, _align = cve.file_row_ranges(val_files, ds, {**recipe, "encoder": data_encoder}, DATA_DIR)
    print(f"   Val-Cache {cache_path.name} ({'vorhanden' if cache_existed else 'neu gebaut'}): "
          f"{len(ds):,} Zeilen", flush=True)

    # 3. Netz
    ckpt = torch.load(str(ROOT / args.checkpoint), map_location=device)
    model, enc = build_model_from_checkpoint(ckpt)
    if enc != data_encoder:
        raise SystemExit(f"ABBRUCH: Netz-Encoder {enc!r} != Datenpfad {data_encoder!r}")
    model.to(device)
    model.eval()

    # 4. Prior je Schueler-Record; Schluessel (Partie, Rang) -> (Datei, Record-Index) wie load_run
    priors = {}  # (Dateiname, Index) -> (q, legal)
    key_to_loc = {}
    n_prior_undefined = 0
    checks = {"root_q_mask_mismatch": 0, "round_mismatch": 0, "root_q_value_max_abs": 0.0}
    t_loop = time.monotonic()
    with torch.no_grad():
        for j, (name, start, stop) in enumerate(ranges):
            recs = load_records(str(DATA_DIR / name))
            if len(recs) != stop - start:
                raise SystemExit(f"ABBRUCH: {name}: {len(recs)} Records, Cache {stop - start} Zeilen")
            idx_all = torch.arange(start, stop, dtype=torch.long)
            c_rqm = ds.root_q_mask[idx_all].numpy() > 0
            c_rq = ds.root_q[idx_all].numpy().astype(np.float64)
            c_rd = ds.rounds[idx_all].numpy().astype(np.int64)
            rank = defaultdict(int)
            sel = []
            for i, r in enumerate(recs):
                has = r.get("root_q") is not None
                if has != bool(c_rqm[i]):
                    checks["root_q_mask_mismatch"] += 1
                if has:
                    checks["root_q_value_max_abs"] = max(
                        checks["root_q_value_max_abs"], abs(c_rq[i] - (2.0 * float(r["root_q"]) - 1.0)))
                    sel.append(i)
                if int(r["state"].get("round", 0)) != int(c_rd[i]):
                    checks["round_mismatch"] += 1
                if r.get("policy") is None or not has:
                    continue
                gk = game_key(r["game_id"])
                key_to_loc[(gk, rank[gk])] = (name, i)
                rank[gk] += 1
            if (checks["root_q_mask_mismatch"] or checks["round_mismatch"]
                    or checks["root_q_value_max_abs"] > nsd.ROOT_Q_CACHE_TOL):
                raise SystemExit(f"ABBRUCH: Zeilenzuordnung Record/Cache bricht in {name}: {checks}")
            for b0 in range(0, len(sel), args.batch_size):
                part = sel[b0:b0 + args.batch_size]
                idx = torch.as_tensor([start + i for i in part], dtype=torch.long)
                batch = ds.get_batch(idx)
                planes, rest = (batch[0], batch[1:]) if data_encoder == "2d" else (None, batch)
                states, masks = rest[0], rest[3]
                if ds.bitpacked:
                    masks = unpack_masks_batch(masks)
                    if planes is not None:
                        planes = unpack_planes_batch(planes)
                states = states.to(device).float()
                outp = model(planes.to(device).float(), states) if planes is not None else model(states)
                logits = named_outputs(model, outp)["policy"].float().cpu().numpy()
                masks_np = masks.float().numpy() > 0.5
                for bi, i in enumerate(part):
                    legal = masks_np[bi]
                    if legal.shape[0] != NUM_ACTIONS:
                        raise SystemExit("ABBRUCH: Maskenbreite != NUM_ACTIONS")
                    q, _missing = nsd.prior_from_logits(logits[bi], legal, "exclude")
                    if q is None or q.sum() <= 0:
                        n_prior_undefined += 1
                        continue
                    priors[(name, i)] = (q, legal)
            print(f"   Datei {j + 1}/{len(ranges)} {name}: {len(sel)} mit Suche, "
                  f"{time.monotonic() - t_loop:.1f} s", flush=True)

    # 5. Zuordnung und Messgroessen
    S, L, H = load_run(args.student), load_run(args.low), load_run(args.high)
    cells = defaultdict(lambda: defaultdict(lambda: defaultdict(list)))
    n_dev = n_skip = n_noprior = n_badtarget = 0
    ident_max = 0.0
    n_used = 0
    for key, (fname, lr) in L.items():
        if key not in S or key not in H:
            n_skip += 1
            continue
        sr, hr = S[key][1], H[key][1]
        if not (sr["state"] == lr["state"] == hr["state"]):
            raise SystemExit(f"ABBRUCH: Zustand verschieden bei {key}")
        if lr.get("label_source") != "teacher" or hr.get("label_source") != "teacher":
            continue
        if len(lr.get("valid_actions") or []) <= 1:
            continue
        if (lr.get("deviation") or {}).get("rel") == 0:
            n_dev += 1
            continue
        loc = key_to_loc.get(key)
        if loc is None or loc[0] != S[key][0]:
            raise SystemExit(f"ABBRUCH: Schluessel {key} ohne konsistente Zeile im Schueler-Lauf")
        if priors.get(loc) is None:
            n_noprior += 1
            continue
        q, legal = priors[loc]
        s, t, h = (normed(nsd.search_policy_vector(r["policy"], action_to_id, NUM_ACTIONS), legal)
                   for r in (sr, lr, hr))
        if s is None or t is None or h is None:
            n_badtarget += 1
            continue
        m2, m3 = (s + t) / 2.0, (s + t + h) / 3.0
        e = args.kl_eps
        kl_s, kl_t, kl_h = (nsd.kl_search_prior(x, q, legal, e) for x in (s, t, h))
        kl_m2, kl_m3 = nsd.kl_search_prior(m2, q, legal, e), nsd.kl_search_prior(m3, q, legal, e)
        js2 = 0.5 * kl_plain(s, m2) + 0.5 * kl_plain(t, m2)
        js3 = (kl_plain(s, m3) + kl_plain(t, m3) + kl_plain(h, m3)) / 3.0
        avg2, avg3 = 0.5 * (kl_s + kl_t), (kl_s + kl_t + kl_h) / 3.0
        ident_max = max(ident_max, abs(avg2 - kl_m2 - js2), abs(avg3 - kl_m3 - js3))
        qs = nsd.argmax_set(q, legal)
        fav = lambda v: float(bool(qs & nsd.argmax_set(v, legal)))  # noqa: E731
        row = dict(kl_s=kl_s, kl_t=kl_t, kl_h=kl_h, kl_mean2=kl_m2, kl_mean3=kl_m3, js2=js2, js3=js3,
                   avg_kl2=avg2, avg_kl3=avg3, fav_s=fav(s), fav_t=fav(t), fav_m2=fav(m2), fav_m3=fav(m3))
        rd = f"R{lr['state'].get('round')}"
        for cell in (rd, "all"):
            for m, v in row.items():
                cells[cell][m][fname].append(v)
        n_used += 1
    print(f"   n = {n_used} (erwartet {args.expected_n})"
          + ("" if n_used == args.expected_n else "  *** ABWEICHUNG ***"), flush=True)

    res = {}
    for cell in sorted(cells, key=lambda c: (c == "all", c)):
        res[cell] = {}
        for m in METRICS:
            byf = cells[cell][m]
            v = [x for f in byf.values() for x in f]
            res[cell][m] = {"n": len(v), "mean": float(np.mean(v))}
            if m in ("kl_s", "kl_mean2", "kl_mean3"):
                res[cell][m]["ci95"] = boot(byf)
        res[cell]["noise_share2"] = res[cell]["js2"]["mean"] / res[cell]["avg_kl2"]["mean"]
        res[cell]["noise_share3"] = res[cell]["js3"]["mean"] / res[cell]["avg_kl3"]["mean"]
        r = res[cell]
        print(cell, "n", r["kl_s"]["n"],
              "kl s/t/h", *(round(r[k]["mean"], 4) for k in ("kl_s", "kl_t", "kl_h")),
              "mean2", round(r["kl_mean2"]["mean"], 4), "mean3", round(r["kl_mean3"]["mean"], 4),
              "js2", round(r["js2"]["mean"], 4), "js3", round(r["js3"]["mean"], 4),
              "share2", round(r["noise_share2"], 3), "share3", round(r["noise_share3"], 3),
              "fav s/t/m2/m3", *(round(r[k]["mean"], 3) for k in ("fav_s", "fav_t", "fav_m2", "fav_m3")),
              flush=True)
    print("identity_max_abs", ident_max, flush=True)

    wall, cpu = time.monotonic() - t0, time.process_time() - c0
    art = {
        "tool": "tools/probes/averaged_target_gap.py", "prereg": PREREG, "args": vars(args),
        "grundmenge": "Drafting-Records mit Suche, Lehrer-Label in N und 2N, mehr als eine legale Aktion, nicht die "
                      "Weg-C-Abweichstelle (deviation.rel != 0); Zustand in allen drei Laeufen gleich; Prior "
                      "definiert (keine legale ID ohne Netz-Ausgang)",
        "einheit": "nats je Stellung (kl_*, js*, avg_kl*) bzw. Anteil der Stellungen (fav_*); noise_share = "
                   "Mittel(js) / Mittel(avg_kl)",
        "n_excluded_deviation_site": n_dev, "n_unmatched": n_skip, "n_prior_undefined": n_noprior,
        "n_prior_undefined_in_student_run": n_prior_undefined, "n_target_zero": n_badtarget,
        "n": n_used, "n_expected": args.expected_n, "identity_max_abs": ident_max,
        "checks": checks, "val_cache": {"name": cache_path.name, "existed_before": cache_existed},
        "definitions": {
            "avg_kl2": "0,5 (KL(s||q) + KL(t||q)), geglaettetes q (eps = kl_eps)",
            "js2": "0,5 KL(s||m2) + 0,5 KL(t||m2), m2 = (s+t)/2, ohne Glaettung",
            "avg_kl3/js3": "analog mit s, t, h und m3 = (s+t+h)/3",
            "bootstrap": "1000 Ziehungen, Seed 20261201, Block = Datei des Lehrerlaufs N (wie g3_target_noise_floor)"},
        "results": res,
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(cpu, 1), "threads": args.threads,
                     "s_je_partie": None, "hinweis": "GEBREMST, lief neben dem Training g3-b31"},
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(art, indent=1, ensure_ascii=False), encoding="utf-8")
    print("->", args.out, flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
