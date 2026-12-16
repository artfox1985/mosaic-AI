# -*- coding: utf-8 -*-
"""Arm D3 (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): Treue des Tiling-Moduls.

NUR MESSINSTRUMENT, bisher NIE gelaufen (Regel 0: Bauform ungeprueft, Befehle unten sind Annahmen).

Vergleicht das Gesamtnetz (Tiling-Modul + g3-b18sN, Checkpoint der Stufe 1 oder 2) mit dem Basisnetz auf
ECHTEN Werten, an denselben Stellungen:

  A  Val-Stellungen (Cache, Val-Liste `data/window_entity_g3_val.txt`, N zufaellige Zeilen, Seed fest).
     Grundmenge: Zeilen des Val-Satzes; Einheit: Zeile. Je Wert-Gruppe (estimated_score = Spalten 0-1 der 92,
     Projektion = 2-91) MSE und Pearson-Korrelation Modul gegen echte Werte; Top-1-Zugubereinstimmung und
     mittlere Policy-KL (Basis gegen Gesamt, ueber legale Aktionen) NUR auf Zeilen mit `pol_w` > 0 (echte
     Drafting-Schritte); Wertabstand (mittlerer |Delta| und RMS der Ausgabe `value`) auf allen Zeilen.
  B  Seed-Kontrolle (optional `--base2`): dieselben Kennzahlen Basisnetz gegen zweites Basisnetz (g3-b18s1
     gegen g3-b18s2), jedes mit den eigenen ECHTEN Werten. Massstab fuer "deutlich unter der Seed-Kontrolle".
  C  Engpass (Nutzerfrage 2026-12-16: reichen 92 Werte?):
     (a) Hauptkomponenten der Modulausgaben (kumulierte Varianz; Zahl der Richtungen fuer 90/95/99 Prozent),
         zum Vergleich dieselbe Zahl fuer die echten 92 Werte.
     (b) Zwei lineare Sonden (Ridge, geschlossene Loesung, CPU) sagen den Rest "Wertziel minus Wertvorhersage
         des Gesamtnetzes" voraus: Sonde H bekommt die letzte verborgene Schicht des Moduls vor der Ausgabe,
         Sonde O die 92 (+ k) Ausgaben. R^2 auf der zurueckgehaltenen Haelfte (Zeilen nach Datensatzposition
         geteilt: erste Haelfte Anpassung, zweite Pruefung, annaehernd dateigetrennt, da die Zeilen dateiweise
         liegen). Wertziel = roher Partieausgang `wdl_outcome` auf der Skala 2 o - 1 (ANNAHME: nicht das mit
         Lambda gemischte Trainingsziel `values`; Zeilen mit wdl_outcome < 0 ausgeschlossen).
         Deutung: traegt H deutlich mehr R^2 als O, steckt im Modul mehr Information, als die 92 Werte
         durchlassen (Engpass); gleich viel: die 92 Werte reichen fuer diesen Rest.
  D  Suchblaetter (optional `--leaf-files`): Blatt-Records der Stichprobe (`self_play.py --leaf-sample-k k`,
     `data/leafsample/leafsample_<version>_*.pkl`, Feld `state`, gebaut in `engine/src/self_play.rs`
     `leaf_sample_record`). Merkmale und Planes werden aus `state` mit `neural_net.state_to_tensor` /
     `state_to_planes` gebaut (920er-Breite, Umgebung wie das Rezept; UNGEPRUEFT, dass `state` dort dieselbe
     Form wie in Korpus-Records hat). Kennzahlen: Wert-Gruppen-MSE/Korrelation und Wertabstand (keine
     Policy-Kennzahlen: Blaetter tragen keine Maske). Einheit: Blatt; Block waere die Quellpartie.
  E  S0-Abschluesse (optional `--s0-onnx-combined/--s0-onnx-base`): ueber `tiling_choice_compare` und das
     Binding `mosaic_rust.tiling_s0_compare_batch_json` (Tiling-Beginn Runde 1-4, beide Netze waehlen per
     S0 einen Abschluss; Anteil gleicher Abschluss). Grenze: das Binding liefert die WAHL, nicht die
     Endzustaende der Abschluesse; die 92-Werte-Genauigkeit auf Endzustaenden (Besitzer hat gelegt, `EndTiling`
     steht aus, Gegner nicht gelegt: `net_mcts.rs` ST-Kommentar) ist damit NICHT messbar. Dafuer fehlt ein
     Binding, das die Abschluss-Endzustaende (`enumerate_tiling_completions`, `completion.final_state`) als
     Zustands-JSON liefert; mit ihm koennte `--leaf-files` dieselben Records lesen.

Rezept-Umgebung (Cache-Schluessel): Klasse b16 aus `models/entity_g3_train.recipe.json` (920 Breite,
Chip-Gedaechtnis, Buchung), `MOSAIC_NO_SOLVER_INPUTS` darf NICHT gesetzt sein.

Aufruf (Annahme, nicht gelaufen; Last: CPU, einige Minuten, nicht neben einer Messung mit Wanduhr):
  python -X utf8 -u tools/probes/tiling_module_fidelity.py --combined g3-b24s1_t1 --base g3-b18s1 \\
      --base2 g3-b18s2 --n 20000 --out evaluations/artifacts/tiling_module_fidelity_g3-b24s1_t1.json
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RECIPE = ROOT / "models" / "entity_g3_train.recipe.json"


def apply_recipe_env(cls: str = "b16") -> dict:
    """Rezept-Umgebung (common env + Klassen-env) setzen, VOR dem Import von config/neural_net
    (die Knoepfe werden beim Import gebunden). Schon gesetzte Werte gewinnen nicht: Abweichung = Abbruch."""
    rec = json.loads(RECIPE.read_text(encoding="utf-8"))
    env = dict(rec.get("env", {}))
    env.update(rec["classes"][cls].get("env", {}))
    for k, v in env.items():
        if k == "MOSAIC_VAL_POOL":
            continue  # nur fuer das Training (Val-Auswahl), die Sonde nimmt die Val-Liste
        if k in os.environ and os.environ[k] != v:
            raise SystemExit(f"ABBRUCH: {k}={os.environ[k]!r} weicht vom Rezept ({v!r}) ab")
        os.environ[k] = v
    if os.environ.get("MOSAIC_NO_SOLVER_INPUTS") == "1":
        raise SystemExit("ABBRUCH: MOSAIC_NO_SOLVER_INPUTS 1 -- die Sonde braucht die 920er-Breite")
    return {"common": rec.get("common", {}), "class": rec["classes"][cls]}


# ---------------------------------------------------------------------------------------------
# Reine Rechenfunktionen (ohne Daten testbar)
# ---------------------------------------------------------------------------------------------
def group_metrics(pred, oracle, groups) -> dict:
    """MSE und Pearson-Korrelation je Wert-Gruppe. pred/oracle: Tensoren [n, 92]. Korrelation ueber alle
    Elemente der Gruppe (Spalten und Zeilen gemeinsam, nach Entfernen des Spaltenmittels des Orakels
    nicht: roh), plus Mittel der spaltenweisen Korrelation (konstante Spalten ausgenommen)."""
    import torch
    out = {}
    for name, (a, b) in groups.items():
        p, o = pred[:, a:b].double(), oracle[:, a:b].double()
        mse = float(((p - o) ** 2).mean())
        pc, oc = p - p.mean(0, keepdim=True), o - o.mean(0, keepdim=True)
        den = (pc.pow(2).sum(0).sqrt() * oc.pow(2).sum(0).sqrt())
        ok = den > 1e-12
        col_corr = float(((pc * oc).sum(0)[ok] / den[ok]).mean()) if bool(ok.any()) else None
        pf, of = p.flatten() - p.mean(), o.flatten() - o.mean()
        d = float(pf.norm() * of.norm())
        out[name] = {"mse": mse, "corr_alle_elemente": float((pf * of).sum() / d) if d > 0 else None,
                     "corr_spaltenmittel": col_corr, "n_zeilen": int(p.shape[0]),
                     "n_konstante_spalten": int((~ok).sum())}
    return out


def pca_components(x, fractions=(0.90, 0.95, 0.99)) -> dict:
    """Zahl der Hauptkomponenten, die `fractions` der Gesamtvarianz tragen (Spalten zentriert, Kovarianz).
    x: [n, d]."""
    import torch
    xc = x.double() - x.double().mean(0, keepdim=True)
    cov = xc.T @ xc / max(1, xc.shape[0] - 1)
    ev = torch.linalg.eigvalsh(cov).flip(0).clamp(min=0.0)
    tot = float(ev.sum())
    if tot <= 0.0:
        return {"gesamtvarianz": 0.0, **{f"{int(f * 100)}": 0 for f in fractions}}
    cum = (ev.cumsum(0) / tot).tolist()
    return {"gesamtvarianz": tot, "dim": int(x.shape[1]),
            **{f"{int(round(f * 100))}": next(i + 1 for i, c in enumerate(cum) if c >= f - 1e-12)
               for f in fractions}}


def ridge_r2(x_fit, y_fit, x_test, y_test, lam: float = 1.0) -> dict:
    """Ridge in geschlossener Form auf standardisierten Merkmalen (Mittel/Streuung der Anpassungshaelfte),
    Achsenabschnitt unbestraft. R^2 = 1 - SSE/SST auf der Pruefhaelfte (SST um das Pruefmittel)."""
    import torch
    xf, xt = x_fit.double(), x_test.double()
    mu, sd = xf.mean(0, keepdim=True), xf.std(0, keepdim=True).clamp(min=1e-8)
    xf, xt = (xf - mu) / sd, (xt - mu) / sd
    yf, yt = y_fit.double().view(-1), y_test.double().view(-1)
    ym = yf.mean()
    d = xf.shape[1]
    a = xf.T @ xf + float(lam) * torch.eye(d, dtype=torch.float64)
    w = torch.linalg.solve(a, xf.T @ (yf - ym))
    pt = xt @ w + ym
    sse = float(((yt - pt) ** 2).sum())
    sst = float(((yt - yt.mean()) ** 2).sum())
    pf = xf @ w + ym
    sse_f, sst_f = float(((yf - pf) ** 2).sum()), float(((yf - yf.mean()) ** 2).sum())
    return {"r2_test": 1.0 - sse / sst if sst > 0 else None,
            "r2_fit": 1.0 - sse_f / sst_f if sst_f > 0 else None,
            "n_fit": int(yf.numel()), "n_test": int(yt.numel()), "dim": int(d), "lambda": float(lam)}


def head_comparison(ref: dict, got: dict, masks, pol_w) -> dict:
    """Summen fuer Top-1-Uebereinstimmung, Policy-KL (ref || got) und Wertabstand eines Batches.
    ref/got: Dicts "policy" [n,A] (Logits), "value" [n,1]. Rueckgabe: Summen, additiv ueber Batches."""
    import torch
    import torch.nn.functional as F
    neg = (masks - 1.0) * 1e9
    lr = F.log_softmax(ref["policy"].double() + neg, 1)
    lg = F.log_softmax(got["policy"].double() + neg, 1)
    kl = (lr.exp() * (lr - lg)).sum(1)
    agree = ((ref["policy"] + neg).argmax(1) == (got["policy"] + neg).argmax(1)).double()
    w = (pol_w.view(-1) > 0).double()
    dv = (ref["value"].reshape(-1).double() - got["value"].reshape(-1).double())
    return {"rows": int(dv.numel()), "policy_rows": float(w.sum()), "top1_agree": float((agree * w).sum()),
            "kl": float((kl * w).sum()), "dv_abs": float(dv.abs().sum()), "dv_sq": float((dv ** 2).sum())}


def finish_head_sums(s: dict) -> dict:
    pr = max(1.0, s["policy_rows"])
    n = max(1, s["rows"])
    return {"top1_uebereinstimmung": s["top1_agree"] / pr, "policy_kl_mittel": s["kl"] / pr,
            "wert_abstand_abs_mittel": s["dv_abs"] / n, "wert_abstand_rms": (s["dv_sq"] / n) ** 0.5,
            "n_zeilen": s["rows"], "n_policy_zeilen": int(s["policy_rows"]),
            "grundmenge": "Zeilen des Stichproben-Satzes; Policy-Kennzahlen nur Zeilen mit pol_w > 0",
            "einheit": "Zeile"}


def add_sums(a: dict | None, b: dict) -> dict:
    return dict(b) if a is None else {k: a[k] + b[k] for k in b}


# ---------------------------------------------------------------------------------------------
# Daten und Netze
# ---------------------------------------------------------------------------------------------
def load_ckpt(version: str):
    import torch
    p = ROOT / "models" / f"alphazero_{version}.pth"
    if not p.exists():
        raise SystemExit(f"ABBRUCH: {p.name} fehlt")
    return torch.load(str(p), map_location="cpu")


def val_dataset(val_list: str, rec: dict):
    """Val-Datensatz wie `round_block_probe` (Fenster-Schluessel muss einen vorhandenen Val-Cache treffen)."""
    sys.path.insert(0, str(ROOT / "engine" / "py"))
    sys.path.insert(0, str(ROOT / "tools"))
    import corpus_dataset
    from config import DATA_DIR
    from checkpoint_val_eval import read_list
    import glob
    wanted = read_list(val_list)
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
    return corpus_dataset.MosaicDataset(str(DATA_DIR), files=files, value_target_variant=vt, encoder="2d",
                                        conjunction_head=False)


def batches(ds, rows, batch, device):
    """Liefert je Batch (planes, states, masks, pol_w, outcome, rounds), wie train.py sie vor dem Modell sieht."""
    from train_losses import split_batch_extras, prepare_base_batch
    for i in range(0, len(rows), batch):
        idx = rows[i:i + batch]
        b = ds.get_batch(idx)
        b, *_ = split_batch_extras(b, ds, device, True)
        (planes, states, _tp, _tv, masks, _mo, pol_w, _pts, rnds, _op, _om, _vw, outcome) = \
            prepare_base_batch(b, ds, device, "2d", False)
        yield planes, states, masks, pol_w, outcome, rnds


def leaf_batches(files, limit, batch):
    """Blatt-Records -> (planes, states) Tensoren (nur Merkmale, ohne Maske)."""
    import torch
    import neural_net
    from corpus_io import load_records
    n = 0
    pl, st = [], []
    for f in files:
        for rec in load_records(f):
            if not isinstance(rec, dict) or not rec.get("leaf_sample") or "state" not in rec:
                continue
            pl.append(neural_net.state_to_planes(rec["state"]))
            st.append(torch.tensor(list(neural_net.state_to_tensor(rec["state"])), dtype=torch.float32))
            n += 1
            if len(pl) == batch:
                yield torch.stack(pl).float(), torch.stack(st)
                pl, st = [], []
            if n >= limit:
                break
        if n >= limit:
            break
    if pl:
        yield torch.stack(pl).float(), torch.stack(st)


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--combined", required=True, help="Gesamtnetz-Version (Checkpoint der Stufe 1 oder 2)")
    ap.add_argument("--base", required=True, help="Basisnetz-Version (g3-b18sN)")
    ap.add_argument("--base2", default=None, help="zweites Basisnetz (Seed-Kontrolle)")
    ap.add_argument("--val-list", default="data/window_entity_g3_val.txt")
    ap.add_argument("--n", type=int, default=20000)
    ap.add_argument("--seed", type=int, default=20261216)
    ap.add_argument("--batch", type=int, default=512)
    ap.add_argument("--ridge-lambda", type=float, default=1.0)
    ap.add_argument("--device", default="cpu", choices=["cpu", "cuda"])
    ap.add_argument("--threads", type=int, default=None)
    ap.add_argument("--leaf-files", nargs="*", default=[], help="Blatt-Stichprobe .pkl (par.7f)")
    ap.add_argument("--leaf-limit", type=int, default=5000)
    ap.add_argument("--s0-onnx-combined", default=None)
    ap.add_argument("--s0-onnx-base", default=None)
    ap.add_argument("--s0-max-states", type=int, default=1000)
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)

    rec = apply_recipe_env("b16")
    sys.path.insert(0, str(ROOT / "engine" / "py"))
    sys.path.insert(0, str(ROOT))
    import numpy as np
    import torch
    import neural_net
    import tiling_module as tm

    t0, c0 = time.monotonic(), time.process_time()
    if args.threads:
        torch.set_num_threads(args.threads)
    dev = torch.device(args.device)
    comb, base = tm.combined_from_checkpoint(load_ckpt(args.combined))
    comb.to(dev)
    base.to(dev)
    base2 = None
    if args.base2:
        base2, _ = neural_net.build_model_from_checkpoint(load_ckpt(args.base2))
        base2.eval().to(dev)
    # Basisnetz der Gegenprobe muss das ERSTE `--base` sein: das Gesamtnetz teilt seine Gewichte
    # nur mit dem Basisnetz aus seinem eigenen Checkpoint; stimmt das nicht mit --base ueberein, Abbruch.
    base_ref, _ = neural_net.build_model_from_checkpoint(load_ckpt(args.base))
    base_ref.eval().to(dev)
    diff = [k for k, v in base.state_dict().items()
            if k in base_ref.state_dict() and not torch.equal(v.cpu(), base_ref.state_dict()[k].cpu())]
    print(f"   Gesamtnetz {args.combined}: Modul {comb.tiling_module.in_width} -> "
          f"{tm.N_SOLVER}+{comb.tiling_module.extra_channels}; Basisgewichte gegen --base: "
          f"{'gleich' if not diff else f'{len(diff)} Tensoren verschieden (Stufe 2 mit lernender Basis?)'}",
          flush=True)

    ds = val_dataset(args.val_list, rec)
    n_all = len(ds)
    rng = np.random.default_rng(args.seed)
    rows = np.sort(rng.choice(n_all, size=min(args.n, n_all), replace=False)).tolist()
    print(f"   Val-Satz {n_all:,} Zeilen, Stichprobe {len(rows):,}", flush=True)

    sums_vs_true, sums_seed = None, None
    preds, orcs, hids, tgt = [], [], [], []
    done = 0
    for planes, states, masks, pol_w, outcome, rnds in batches(ds, rows, args.batch, dev):
        with torch.no_grad():
            ref = dict(zip(base_ref.output_names(), base_ref(planes, states)))
            got = dict(zip(comb.output_names(), comb(planes, states)))
            sums_vs_true = add_sums(sums_vs_true, head_comparison(ref, got, masks, pol_w))
            preds.append(comb.last["pred"].cpu())
            orcs.append(comb.last["oracle"].cpu())
            hids.append(comb.last["hidden"].cpu())
            extra = comb.tiling_module.extra_channels
            if extra:
                # Zusatzkanaele fuer Sonde O: die ganze Ausgabe des Moduls, nicht nur die 92
                out_full, _ = comb.tiling_module.forward_with_hidden(
                    states.index_select(1, comb._free_idx))
                preds[-1] = out_full.cpu()
            tgt.append(((2.0 * outcome - 1.0) - got["value"].reshape(-1)).cpu())
            tgt[-1] = torch.stack([tgt[-1], (outcome >= 0).float().cpu()], 1)
            if base2 is not None:
                r2 = dict(zip(base2.output_names(), base2(planes, states)))
                sums_seed = add_sums(sums_seed, head_comparison(ref, r2, masks, pol_w))
        done += int(states.shape[0])
        print(f"   Val {done:,}/{len(rows):,}", flush=True)

    pred, orc = torch.cat(preds), torch.cat(orcs)
    hid, tg = torch.cat(hids), torch.cat(tgt)
    pred92 = pred[:, :tm.N_SOLVER]
    result = {
        "kopf": "Arm D3 Treue des Tiling-Moduls (par.4i-h-5)",
        "gesamtnetz": args.combined, "basisnetz": args.base, "basisnetz2": args.base2,
        "val_liste": args.val_list, "n_stichprobe": len(rows), "seed": args.seed,
        "basisgewichte_verschieden": diff[:5],
        "A_val": {"wert_gruppen": group_metrics(pred92, orc, tm.VALUE_GROUPS),
                  "gesamt_gegen_basis_mit_echten_werten": finish_head_sums(sums_vs_true)},
    }
    if sums_seed is not None:
        result["B_seed_kontrolle"] = {"basis_gegen_basis2": finish_head_sums(sums_seed),
                                      "hinweis": "jedes Netz mit eigenen echten Werten, Massstab fuer A"}

    # C (a) Hauptkomponenten
    result["C_engpass"] = {"a_hauptkomponenten_modulausgaben": pca_components(pred),
                           "a_hauptkomponenten_echte_92_werte": pca_components(orc)}
    # C (b) Ridge-Sonden auf dem Rest Wertziel minus Wertvorhersage
    valid = tg[:, 1] > 0.5
    y = tg[:, 0]
    half = pred.shape[0] // 2
    fit = torch.zeros(pred.shape[0], dtype=torch.bool)
    fit[:half] = True
    mf, mt = valid & fit, valid & ~fit
    result["C_engpass"]["b_rest_wertziel_minus_vorhersage"] = {
        "ziel": "2 * wdl_outcome - 1 - value des Gesamtnetzes (Annahme, siehe Kopf)",
        "sonde_H_letzte_verborgene_schicht": ridge_r2(hid[mf], y[mf], hid[mt], y[mt], args.ridge_lambda),
        "sonde_O_ausgaben": ridge_r2(pred[mf], y[mf], pred[mt], y[mt], args.ridge_lambda),
        "teilung": "Datensatzposition, erste Haelfte Anpassung, zweite Pruefung",
        "mittel_rest_test": float(y[mt].mean()) if bool(mt.any()) else None}

    # D Blaetter
    if args.leaf_files:
        lp, lo = [], []
        sums_leaf = None
        for planes, states in leaf_batches(args.leaf_files, args.leaf_limit, args.batch):
            planes, states = planes.to(dev), states.to(dev)
            with torch.no_grad():
                got = dict(zip(comb.output_names(), comb(planes, states)))
                ref = dict(zip(base_ref.output_names(), base_ref(planes, states)))
                lp.append(comb.last["pred"].cpu())
                lo.append(comb.last["oracle"].cpu())
                dv = (ref["value"].reshape(-1) - got["value"].reshape(-1)).double().cpu()
                s = {"rows": int(dv.numel()), "dv_abs": float(dv.abs().sum()), "dv_sq": float((dv ** 2).sum())}
                sums_leaf = add_sums(sums_leaf, s)
            print(f"   Blaetter {sums_leaf['rows']:,}", flush=True)
        if lp:
            n = sums_leaf["rows"]
            result["D_blaetter"] = {"n_blaetter": n,
                                    "wert_gruppen": group_metrics(torch.cat(lp), torch.cat(lo), tm.VALUE_GROUPS),
                                    "wert_abstand_abs_mittel": sums_leaf["dv_abs"] / n,
                                    "wert_abstand_rms": (sums_leaf["dv_sq"] / n) ** 0.5,
                                    "grundmenge": "Blatt-Records mit Feld state", "einheit": "Blatt"}
        else:
            result["D_blaetter"] = {"n_blaetter": 0, "hinweis": "keine Blatt-Records in --leaf-files"}

    # E S0-Abschluesse
    if args.s0_onnx_combined and args.s0_onnx_base:
        sys.path.insert(0, str(ROOT / "tools" / "probes"))
        import tiling_choice_compare as tcc
        compare = tcc.default_compare([args.s0_onnx_combined, args.s0_onnx_base])
        files = [str(ROOT / "data" / n) for n in tcc.read_file_list(Path(tcc.DEFAULT_LIST))]
        rows_s0 = tcc.collect(files, compare, max_states=args.s0_max_states)["rows"]
        result["E_s0_abschluesse"] = tcc.summarize(rows_s0, labels=("gesamtnetz", "basisnetz"))
        result["E_s0_abschluesse_grenze"] = ("Wahl des Abschlusses, nicht die 92-Werte-Genauigkeit auf Abschluss-"
                                             "Endzustaenden (Binding fehlt, siehe Kopf)")

    wall, cpu = time.monotonic() - t0, time.process_time() - c0
    result["laufzeit"] = {"wanduhr_s": wall, "cpu_s": cpu, "threads": torch.get_num_threads(),
                          "s_je_stellung": wall / max(1, len(rows))}
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_text(json.dumps(result, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"   geschrieben: {args.out} ({wall:.0f} s)", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
