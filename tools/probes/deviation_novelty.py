# -*- coding: utf-8 -*-
"""Diag-1: sind Stellungen hinter einer Abweichung fuer das Netz anders als normale?

Frage und Leseregel: evaluations/PREREG_entity_deviation_excursion_benefit.md par.10.4 (Diag-1),
Bau par.10.4e. Grundmenge: alle Records der 100 Dateien des g3-Val-Satzes
(data/window_entity_g3_val.txt). Je Record:

- Stufe (a), aus dem Record: Brier der Erzeuger-Suche, (root_win_p - y)^2. ``root_win_p`` ist das
  Besuchsmittel der Siegwahrscheinlichkeit des Margin-Kopfs (``value_p``) aus Sicht der Seite am Zug,
  ohne Zustands-Korrekturen (engine/src/net_mcts/node.rs:87-89, gumbel.rs:454, Wurzel aus Sicht des
  Ziehers net_mcts.rs:665/675; der g3-Erzeuger ist ein Moments-Export, der ``value_p`` immer
  mitfuehrt, engine/src/net.rs:1274).
- Stufe (b), mit Inferenz eines vorhandenen g3-Netzes: Policy-Kreuzentropie gegen das Suchziel
  (nats, wie train_losses.policy_loss: maskierte log_softmax, nur Zeilen mit pol_w > 0), dazu die
  KL (Kreuzentropie minus Entropie des Ziels), und Brier von ``value_p`` gegen y.
- y = ``wdl_outcome`` des Val-Caches (0/1, Sicht des Ziehers; -1 = unfertig, faellt heraus);
  Brier-Zeilen zusaetzlich nur mit Wertgewicht > 0 (MOSAIC_MASK_DICE_PHASE_VALUE). Die Sonde zaehlt,
  wie oft y vom Record-Feld ``winner`` gegen ``player`` abweicht (``checks.outcome_vs_record``).

Gruppen (ein Record kann in mehreren stehen):
- ``normal``: Partien ohne ``deviation`` und ohne ``excursion_branch`` (Hauptpartien der Klasse
  ``excursion``, dazu die wenigen Partien der Klasse ``policy`` ohne Abweichung) -- die Referenz.
- ``wegc_*``: Partien mit Abweichung aus Weg C (Klassen ``policy`` und ``dice``): vor (``rel`` -1),
  an (0) und hinter der Stelle (+1), hinter der Stelle nach Abstand in Drafting-Entscheiden
  (Zeilen mit pol_w > 0 derselben Partie seit der Stelle, beide Seiten gezaehlt): 1-5, 6-20, ueber
  20; dazu im Abstand 1-5 getrennt nach Seite (abweichende Seite am Zug oder Gegner).
- ``exc_*``: Ausfluege (``excursion_branch``), an und hinter ihrer Abzweigstelle, gleiche Abstaende.

Messgroesse je Gruppe: Differenz der mittleren Fehler gegen ``normal`` IN DERSELBEN RUNDE, ueber die
Runden mit der Rundenverteilung der Gruppe gewichtet (``diff_round``). Zweite Fassung
``diff_round_conf``: Schichten Runde x Sicherheit des Netzes (|value_p - 0,5| in 5 Stufen), weil
Stellungen hinter einer Abweichung einseitiger sein koennen und einseitige Stellungen leichter
vorherzusagen sind. CI: Datei-Bootstrap ueber alle Dateien gemeinsam.

Datenweg wie tools/probes/tiling_module_fidelity.py (Rezept-Umgebung der Klasse, Val-Cache
.cache_e2ee562e0f4b; der Weg setzt die 920er-Breite voraus, darum ein Netz mit Loeser-Eingaengen wie
g3-b18sN). Record <-> Zeile ueber checkpoint_val_eval.file_row_ranges; je Datei wird die Runde jedes
Records gegen die Cache-Zeile geprueft (Abbruch bei Abweichung).

Nur lesend. Aufruf:
    python -X utf8 -u tools/probes/deviation_novelty.py --version g3-b18s2 --recipe-class b16 \\
        --device cpu --out evaluations/artifacts/g3_deviation_novelty_g3-b18s2.json
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import time
from collections import defaultdict
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
for _p in (ROOT, ROOT / "engine" / "py", ROOT / "tools", ROOT / "tools" / "probes"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

PREREG = "PREREG_entity_deviation_excursion_benefit.md par.10.4 (Diag-1)"
ROUNDS = (1, 2, 3, 4, 5)
CONF_BINS = 5
METRICS = ("ce", "kl", "brier_net", "brier_search")
GROUPS = ("normal",
          "wegc_before", "wegc_site", "wegc_after",
          "wegc_after_d1_5", "wegc_after_d6_20", "wegc_after_d21p",
          "wegc_after_d1_5_deviator", "wegc_after_d1_5_opponent",
          "exc_site", "exc_after", "exc_after_d1_5", "exc_after_d6_20", "exc_after_d21p")
G_INDEX = {g: i for i, g in enumerate(GROUPS)}


# ---------------------------------------------------------------------------
# Reine Bausteine (ohne torch, testbar)
# ---------------------------------------------------------------------------

def distance_bin(d: int) -> str:
    """Abstand in Drafting-Entscheiden seit der Stelle -> Name der Stufe."""
    if d <= 5:
        return "d1_5"
    if d <= 20:
        return "d6_20"
    return "d21p"


def assign_groups(records: list, decision_row: list) -> tuple[list, dict]:
    """Gruppen je Record einer Datei.

    records: die Records der Datei in Dateireihenfolge; decision_row[i]: Record i ist ein
    Drafting-Entscheid (pol_w > 0). Rueckgabe (Gruppenlisten je Record, Zaehler)."""
    counts: dict = defaultdict(int)
    out: list = [[] for _ in records]
    per_game: dict = defaultdict(list)
    for i, r in enumerate(records):
        per_game[r.get("game_id")].append(i)
    for gid, idx in per_game.items():
        recs = [records[i] for i in idx]
        is_exc = any("excursion_branch" in r for r in recs)
        dev = next((r["deviation"] for r in recs if isinstance(r.get("deviation"), dict)), None)
        if not is_exc and dev is None:
            counts["games_normal"] += 1
            for i in idx:
                out[i].append("normal")
            continue
        prefix = "exc" if is_exc else "wegc"
        counts[f"games_{prefix}"] += 1
        sites = [k for k, r in enumerate(recs) if (r.get("deviation") or {}).get("rel") == 0]
        if len(sites) != 1:
            counts[f"{prefix}_no_single_site"] += 1
            continue
        s = sites[0]
        dev_player = recs[s]["deviation"].get("player")
        n_dec = 0
        for k, i in enumerate(idx):
            r = recs[k]
            rel = (r.get("deviation") or {}).get("rel")
            if k > s and decision_row[i]:
                n_dec += 1
            if rel is None:
                counts[f"{prefix}_record_without_rel"] += 1
                continue
            if rel < 0:
                if prefix == "wegc":
                    out[i].append("wegc_before")
                else:
                    counts["exc_record_before_site"] += 1
            elif rel == 0:
                out[i].append(f"{prefix}_site")
            else:
                b = distance_bin(max(n_dec, 1))
                out[i] += [f"{prefix}_after", f"{prefix}_after_{b}"]
                if prefix == "wegc" and b == "d1_5":
                    side = "deviator" if r.get("player") == dev_player else "opponent"
                    out[i].append(f"wegc_after_d1_5_{side}")
    return out, dict(counts)


def conf_bin(p: float) -> int:
    """Sicherheit |p - 0,5| in CONF_BINS gleich breiten Stufen ueber [0; 0,5]."""
    return min(int(abs(p - 0.5) / 0.5 * CONF_BINS), CONF_BINS - 1)


def stratum(round_no: int, p: float) -> int:
    return (int(round_no) - 1) * CONF_BINS + conf_bin(p)


def standardized_diff(s: np.ndarray, c: np.ndarray, g: int, ref: int, collapse_conf: bool):
    """Differenz Gruppe minus Referenz je Schicht, gewichtet mit der Schichtverteilung der Gruppe.

    s, c: Summen und Zahlen [..., G, S] (S = Runden x Sicherheitsstufen); fuehrende Achsen
    (Bootstrap-Ziehungen) bleiben erhalten. collapse_conf: Sicherheitsstufen je Runde zusammenlegen."""
    if collapse_conf:
        sh = s.shape[:-1] + (len(ROUNDS), CONF_BINS)
        s, c = s.reshape(sh).sum(-1), c.reshape(sh).sum(-1)
    sg, cg, sr, cr = s[..., g, :], c[..., g, :], s[..., ref, :], c[..., ref, :]
    ok = (cg > 0) & (cr > 0)
    with np.errstate(invalid="ignore", divide="ignore"):
        d = np.where(ok, sg / np.where(cg > 0, cg, 1) - sr / np.where(cr > 0, cr, 1), 0.0)
    w = np.where(ok, cg, 0.0)
    tot = w.sum(-1)
    with np.errstate(invalid="ignore", divide="ignore"):
        return np.where(tot > 0, (d * w).sum(-1) / np.where(tot > 0, tot, 1), np.nan)


def per_round_diff(s: np.ndarray, c: np.ndarray, g: int, ref: int):
    """Differenz Gruppe minus Referenz je Runde (Sicherheitsstufen zusammengelegt): [..., R]."""
    sh = s.shape[:-1] + (len(ROUNDS), CONF_BINS)
    s, c = s.reshape(sh).sum(-1), c.reshape(sh).sum(-1)
    with np.errstate(invalid="ignore", divide="ignore"):
        return np.where((c[..., g, :] > 0) & (c[..., ref, :] > 0),
                        s[..., g, :] / c[..., g, :] - s[..., ref, :] / c[..., ref, :], np.nan)


def ci(x: np.ndarray) -> list | None:
    x = x[np.isfinite(x)]
    if x.size == 0:
        return None
    return [float(np.percentile(x, 2.5)), float(np.percentile(x, 97.5))]


def summarize(sums: dict, cnts: dict, mult: np.ndarray) -> dict:
    """Je Kennzahl und Gruppe: n, Mittel, Differenzen gegen normal mit Datei-Bootstrap.

    sums/cnts[m]: [F, G, S]; mult: [B, F] Ziehungshaeufigkeiten der Dateien."""
    ref = G_INDEX["normal"]
    out = {}
    for m in METRICS:
        s, c = sums[m], cnts[m]
        F, G, S = s.shape
        s_tot, c_tot = s.sum(0), c.sum(0)
        sb = (mult @ s.reshape(F, G * S)).reshape(-1, G, S)
        cb = (mult @ c.reshape(F, G * S)).reshape(-1, G, S)
        blk = {}
        for g, name in enumerate(GROUPS):
            n = int(c_tot[g].sum())
            e = {"n": n, "mean": float(s_tot[g].sum() / n) if n else None}
            if name != "normal" and n:
                d_r = standardized_diff(s_tot, c_tot, g, ref, True)
                d_rc = standardized_diff(s_tot, c_tot, g, ref, False)
                e["diff_round"] = {"est": float(d_r), "ci95": ci(standardized_diff(sb, cb, g, ref, True))}
                e["diff_round_conf"] = {"est": float(d_rc),
                                        "ci95": ci(standardized_diff(sb, cb, g, ref, False))}
                pr = per_round_diff(s_tot, c_tot, g, ref)
                prb = per_round_diff(sb, cb, g, ref)
                e["diff_by_round"] = {
                    f"R{r}": {"est": None if not np.isfinite(pr[k]) else float(pr[k]),
                              "ci95": ci(prb[:, k]),
                              "n": int(c_tot[g].reshape(len(ROUNDS), CONF_BINS)[k].sum())}
                    for k, r in enumerate(ROUNDS)}
            blk[name] = e
        out[m] = blk
    return out


# ---------------------------------------------------------------------------
# Hauptlauf
# ---------------------------------------------------------------------------

def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--version", default="g3-b18s2", help="Netz models/alphazero_<version>.pth (920er-Breite)")
    ap.add_argument("--recipe-class", default="b16", help="Klasse in models/entity_g3_train.recipe.json")
    ap.add_argument("--val-list", default="data/window_entity_g3_val.txt")
    ap.add_argument("--every", type=int, default=1, help="nur jede n-te Datei der Liste (Probelauf)")
    ap.add_argument("--batch", type=int, default=1024)
    ap.add_argument("--device", default="cpu", choices=["cpu", "cuda"])
    ap.add_argument("--threads", type=int, default=None, help="torch.set_num_threads")
    ap.add_argument("--bootstrap", type=int, default=2000)
    ap.add_argument("--seed", type=int, default=20261220)
    ap.add_argument("--side-load", default="keine angegeben", help="Nebenlast fuer den laufzeit-Block")
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)

    t0, c0 = time.monotonic(), time.process_time()
    os.chdir(ROOT)
    import tiling_module_fidelity as tmf
    rec = tmf.apply_recipe_env(args.recipe_class)  # VOR config/neural_net
    import glob
    import torch
    import torch.nn.functional as F
    import corpus_dataset
    from checkpoint_val_eval import file_row_ranges, read_list
    from config import DATA_DIR
    from corpus_io import load_records
    from neural_net import build_model_from_checkpoint
    from runtime_block import laufzeit_block  # konvention-ok: Artefakt-Feldname aus CLAUDE.md
    from train_losses import prepare_base_batch, split_batch_extras

    if args.threads:
        torch.set_num_threads(args.threads)
    dev = torch.device(args.device)
    print(f"== deviation_novelty ({PREREG}), Netz {args.version}, Klasse {args.recipe_class}, "
          f"Geraet {dev.type}, torch-Threads {torch.get_num_threads()}", flush=True)

    # Val-Datensatz wie tmf.val_dataset, aber mit der Dateiliste in der Hand
    wanted = read_list(args.val_list)
    have = {os.path.basename(f): f for f in glob.glob(str(Path(DATA_DIR) / "*.pkl"))}
    missing = [n for n in wanted if n not in have]
    if missing:
        raise SystemExit(f"ABBRUCH: {len(missing)} Val-Dateien fehlen in data/, z.B. {missing[:3]}")
    files = [have[n] for n in wanted]
    vt = rec["common"].get("value_target_variant", "default")
    wk = corpus_dataset.window_cache_key(str(DATA_DIR), files, value_target_variant=vt, encoder="2d",
                                         conjunction_head=False)
    cache = Path(DATA_DIR) / f".cache_{wk.key}.h5"
    if not cache.exists():
        raise SystemExit(f"ABBRUCH: Val-Cache {cache.name} fehlt (Umgebung/Rezept weichen ab?)")
    ds = corpus_dataset.MosaicDataset(str(DATA_DIR), files=files, value_target_variant=vt, encoder="2d",
                                      conjunction_head=False)
    ranges, align = file_row_ranges(files, ds, {"value_target_variant": vt, "encoder": "2d",
                                                "conjunction_head": False}, DATA_DIR)
    ranges = ranges[::max(1, args.every)]
    print(f"   Val-Cache {cache.name}: {len(ds):,} Zeilen; Dateien {len(ranges)} von {len(files)}", flush=True)

    model, _ = build_model_from_checkpoint(tmf.load_ckpt(args.version))
    model.eval().to(dev)
    names = model.output_names()
    has_vp = "value_p" in names
    print(f"   Netz: Ausgaenge {names}; Siegwahrscheinlichkeit aus "
          f"{'value_p' if has_vp else '(value + 1) / 2'}", flush=True)

    nf, G, S = len(ranges), len(GROUPS), len(ROUNDS) * CONF_BINS
    sums = {m: np.zeros((nf, G, S)) for m in METRICS}
    cnts = {m: np.zeros((nf, G, S)) for m in METRICS}
    counts: dict = defaultdict(int)
    checks = {"round_mismatch": 0, "outcome_vs_record": 0, "outcome_checked": 0}
    n_rows = 0
    with torch.no_grad():
        for fi, (name, start, stop) in enumerate(ranges):
            recs = load_records(str(Path(DATA_DIR) / name))
            if len(recs) != stop - start:
                raise SystemExit(f"ABBRUCH: {name}: {len(recs)} Records, Cache-Bereich {stop - start}")
            n = len(recs)
            ce = np.full(n, np.nan)
            kl = np.full(n, np.nan)
            p_net = np.full(n, np.nan)
            y = np.full(n, np.nan)
            vw = np.ones(n)
            polw = np.zeros(n)
            rnd = np.zeros(n, dtype=np.int64)
            for a in range(0, n, args.batch):
                idx = torch.arange(start + a, min(start + a + args.batch, stop), dtype=torch.long)
                b = ds.get_batch(idx)
                b, value_w, *_ = split_batch_extras(b, ds, dev, False)
                (planes, states, targets_p, _tv, masks, _mo, pol_w, _pts, rnds, _op, _om, _vwdl,
                 outcome) = prepare_base_batch(b, ds, dev, "2d", False)
                heads = dict(zip(names, model(planes, states)))
                j = slice(a, a + idx.numel())
                logp = F.log_softmax(heads["policy"].double() + (masks.double() - 1.0) * 1e9, 1)
                t = targets_p.double()
                tsum = t.sum(1, keepdim=True)
                tn = torch.where(tsum > 0, t / tsum.clamp(min=1e-300), t)
                ce_b = -(tn * logp).sum(1)
                ent = -(tn * torch.where(tn > 0, tn.log(), torch.zeros_like(tn))).sum(1)
                ok_p = (pol_w.view(-1) > 0) & (tsum.view(-1) > 0)
                ce[j] = torch.where(ok_p, ce_b, torch.full_like(ce_b, float("nan"))).cpu().numpy()
                kl[j] = torch.where(ok_p, ce_b - ent, torch.full_like(ce_b, float("nan"))).cpu().numpy()
                vp = heads["value_p"] if has_vp else (heads["value"] + 1.0) * 0.5
                p_net[j] = vp.double().view(-1).cpu().numpy()
                y[j] = outcome.double().view(-1).cpu().numpy()
                if value_w is not None:
                    vw[j] = value_w.double().view(-1).cpu().numpy()
                polw[j] = pol_w.double().view(-1).cpu().numpy()
                rnd[j] = rnds.long().view(-1).cpu().numpy()
            groups, gc = assign_groups(recs, [bool(w > 0) for w in polw])
            for k, v in gc.items():
                counts[k] += v
            for i, r in enumerate(recs):
                if int((r.get("state") or {}).get("round", -1)) != int(rnd[i]):
                    checks["round_mismatch"] += 1
                if y[i] >= 0 and r.get("winner") in (0, 1) and r.get("player") in (0, 1):
                    checks["outcome_checked"] += 1
                    checks["outcome_vs_record"] += int(float(r["winner"] == r["player"]) != y[i])
                if not groups[i] or not (1 <= rnd[i] <= 5):
                    counts["rows_without_group_or_round"] += 1
                    continue
                st = stratum(rnd[i], p_net[i])
                gi = [G_INDEX[g] for g in groups[i]]
                vals = {"ce": ce[i], "kl": kl[i]}
                if y[i] >= 0 and vw[i] > 0:
                    vals["brier_net"] = (p_net[i] - y[i]) ** 2
                    wp = r.get("root_win_p")
                    if wp is not None:
                        vals["brier_search"] = (float(wp) - y[i]) ** 2
                for m, v in vals.items():
                    if v is not None and np.isfinite(v):
                        sums[m][fi, gi, st] += v
                        cnts[m][fi, gi, st] += 1
            if checks["round_mismatch"]:
                raise SystemExit(f"ABBRUCH: Runde Record/Cache weicht ab in {name}: {checks}")
            n_rows += n
            print(f"   Datei {fi + 1}/{nf} {name}: {n} Records, {time.monotonic() - t0:.0f} s", flush=True)

    rng = np.random.default_rng(args.seed)
    draws = rng.integers(0, nf, size=(args.bootstrap, nf))
    mult = np.stack([np.bincount(d, minlength=nf) for d in draws]).astype(np.float64)
    result = summarize(sums, cnts, mult)
    lz = laufzeit_block(t0, cpu_start=c0, threads=torch.get_num_threads(), n_units=n_rows, unit="record")
    lz["device"] = dev.type
    lz["nebenlast"] = args.side_load
    artifact = {
        "question": "Diag-1: sind Stellungen hinter einer Abweichung fuer das Netz anders als normale?",
        "prereg": PREREG,
        "network": {"version": args.version, "recipe_class": args.recipe_class,
                    "win_prob_source": "value_p" if has_vp else "(value+1)/2"},
        "inputs": {"val_list": args.val_list, "every": args.every, "n_files": nf,
                   "val_cache": cache.name, "file_alignment": align},
        "units": {
            "ce": "Policy-Kreuzentropie Netz gegen Suchziel, nats je Drafting-Record (pol_w > 0)",
            "kl": "Kreuzentropie minus Entropie des Suchziels, nats je Drafting-Record",
            "brier_net": "(value_p - y)^2 je Record mit y >= 0 und Wertgewicht > 0",
            "brier_search": "(root_win_p - y)^2 je Record mit Feld, sonst wie brier_net",
            "diff_round": "Gruppe minus normal je Runde, gewichtet mit der Rundenverteilung der Gruppe",
            "diff_round_conf": "dasselbe in Schichten Runde x Sicherheit |value_p - 0,5| (5 Stufen)",
            "distance": "Drafting-Entscheide (pol_w > 0, beide Seiten) seit der Abweichstelle"},
        "counts": {**dict(counts), "records": n_rows},
        "checks": checks,
        "metrics": result,
        "bootstrap": {"draws": args.bootstrap, "unit": "Datei", "seed": args.seed},
        "standard_metrics_note": ("Reihen-, Spalten-, Strafleisten- und Plattenpunkte-Auslastung, eigene Punkte "
                                  "und Margin nicht erhoben: die Sonde vergleicht keine Arme, sondern "
                                  "Vorhersagefehler eines Netzes je Stellungsgruppe."),
        "laufzeit": lz,
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(artifact, indent=1, ensure_ascii=False), encoding="utf-8")
    for m in ("ce", "brier_net"):
        e = result[m]["wegc_after_d1_5"]
        print(f"   {m} wegc_after_d1_5: n {e['n']}, diff_round {e.get('diff_round')}", flush=True)
    print(f"   counts {json.dumps(artifact['counts'], ensure_ascii=False)}; checks {checks}", flush=True)
    print(f"   geschrieben: {out} ({lz.get('wanduhr_s')} s)", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
