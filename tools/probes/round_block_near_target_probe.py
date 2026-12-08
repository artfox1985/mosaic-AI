# -*- coding: utf-8 -*-
"""Rundenbloecke gegen ein fernes und ein nahes Ziel, auf Stellungen gespielter Partien
(Kontext evaluations/PREREG_entity_round_result_heads.md par.3, g2-b62/`teacher_next_round`).
NUR Messinstrument: keine Partie wird gespielt, nur Vorwaertspaesse.

Je Netz (Default g2-b28s1 = hartes Blockziel, g2-b73s1 = `teacher_next_round` mu 0,5 mit Lehrer
g2-b28s1) und je Runde r = 1..4:
  * Grundmenge: Zeilen der Runde r aus den Partien der festen Dateiliste mit endlichem M*,
    Ausgang >= 0, Wertgewicht > 0 (Wuerfelphasen-Maske, wie `cache_mask` in
    tools/probes/round_block_probe.py) UND mit Lehrer-Quelle (erste Zeile der Runde r+1 derselben
    Partie vorhanden; `margin_form_teacher.teacher_reference`). Einheit: Stellung (Zeile). Block:
    Partie (game_id aus den Records).
  * Vorhersage x = value_eu - 0,5 des Netzes. `value_eu` liest in R1-R4 den Block der Runde
    (`Mosaic2DNet.margin_leaf_logits` + `_margin_value`, engine/py/neural_net.py), dieselbe
    Rechnung wie der Inferenzpfad der Suche (engine/src/entity_infer.rs `margin_values` auf den
    Blocklogits, `MarginLeaf::Eu` -> value_eu). Die Specs der beiden Netze tragen keine
    `leaf_value_round_scale`, die Suche liest value_eu also ungestaucht.
  * Ziel A (fern) = u(M*) mit u = round_seam_metric.utility = sigmoid(K x) - 0,5 (die 0,5 ist
    dort schon abgezogen, Wertebereich -0,5..0,5),
    M* = corpus_dataset.effective_margin_of_step (Sicht des Spielers am Zug).
  * Ziel B (nah, roh) = E[u] der Lehrer-Verteilung am ersten Zustand der Runde r+1, verschoben
    und am Spielerwechsel gespiegelt, auf das Raster der Zeile gelegt: genau
    `margin_form_teacher.form_teacher_for_batch` auf Tabelle und Verweis von
    `attach_teacher_form(..., "next_round", output=<Lehrer-Ausgang>)`. E[u] = Summe p_k
    sigmoid(K (k + m_now)) - 0,5, m_now = gerundetes verbuchtes `margin_now` der Zeile.
  * Ziel B_side = dieselbe Verteilung, auf die REALISIERTE Seite beschnitten und renormiert
    (`margin_dist.teacher_form_target` mit mu 0). Das ist der Lehrer-Anteil, der im Verlust
    tatsaechlich ankommt: `margin_dist_decomposed_ce` trainiert mit dem Lehrer nur die Form
    INNERHALB der realisierten Seite (ii); die Seite selbst (i) lernt gegen
    lambda * y + (1 - lambda) * p_root.
  * Ziel C = 0,5 * A + 0,5 * B (Nutzen-Skala, roh); C_side = E[u] des Form-Ziels
    `teacher_form_target` mit mu (= mu * One-hot(echtes Ende) + (1 - mu) * B_side-Verteilung).
  * Je Paar (x, Ziel): n Stellungen, n Partien, OLS-Steigung und Achsenabschnitt mit 95-Prozent-
    Bootstrap ueber Partien (round_seam_metric.bootstrap_index, 1000 Ziehungen, Seed 20261201),
    MSE, konstante Prognose (Varianz des Ziels), 1 - MSE/Varianz (mit Bootstrap-Intervall).
  * Runde 5 hat keinen Block (A1: vier Bloecke R1-R4, `margin_leaf_logits` liest in R5 den
    Hauptkopf) und keine Folgerunde: weggelassen.

Daten: die Dateiliste wird EINMAL beim Start gezogen (sortiert) und ins Artefakt geschrieben;
gelesen werden nur die ersten `--max-files`. Der Datensatz-Cache (`MosaicDataset`) liegt unter
`--cache-dir` (Default data/leafsample/round_block_near_target), nie direkt in data/.

Aufruf:
    python -X utf8 -u tools/probes/round_block_near_target_probe.py --max-files 40 \\
        --out evaluations/artifacts/round_block_near_target_g2-b28s1_games.json
"""
from __future__ import annotations

import argparse
import glob
import json
import os
import sys
import time
from datetime import datetime
from pathlib import Path
from types import SimpleNamespace

import numpy as np

_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "engine" / "py"))
sys.path.insert(0, str(_ROOT / "tools"))

N_BLOCKS = 4
TARGETS = ("A", "B", "B_side", "C", "C_side")


def _f(v):
    return None if v is None or not np.isfinite(v) else float(v)


def rel(p) -> str:
    try:
        return Path(p).resolve().relative_to(_ROOT).as_posix()
    except ValueError:
        return Path(p).name


def pair_stats(x, y, block, n_blocks, idx):
    """Kennzahlen eines Paars (Vorhersage x, Ziel y) mit Partie als Block."""
    from round_seam_metric import boot_moments, ci95, moment_sums, ols_from_moments
    if x.size < 2:
        return {"n_positions": int(x.size)}
    m = moment_sums(x, y, block, n_blocks)
    slope, icpt = ols_from_moments(m.sum(axis=1))
    bs, bi = ols_from_moments(boot_moments(m, idx))
    # Fehler je Partie summiert: n, Summe y, Summe y^2, Summe (x - y)^2
    e = np.stack([np.bincount(block, minlength=n_blocks).astype(np.float64),
                  np.bincount(block, weights=y, minlength=n_blocks),
                  np.bincount(block, weights=y * y, minlength=n_blocks),
                  np.bincount(block, weights=(x - y) ** 2, minlength=n_blocks)])

    def err_terms(s):
        n, sy, syy, se = s
        with np.errstate(divide="ignore", invalid="ignore"):
            mse = se / n
            var = syy / n - (sy / n) ** 2
            return mse, var, 1.0 - mse / var
    mse, var, skill = err_terms(e.sum(axis=1))
    _, _, skill_b = err_terms(e[:, idx].sum(axis=2))
    return {"n_positions": int(x.size), "n_games": int(np.unique(block).size),
            "slope": _f(slope), "slope_ci95": ci95(bs),
            "intercept": _f(icpt), "intercept_ci95": ci95(bi),
            "mse": _f(mse), "mse_constant": _f(var), "skill_1_minus_ratio": _f(skill),
            "skill_ci95": ci95(skill_b)}


def load_game_ids(files):
    """game_id, Runde (state) und M* je Record, in Datei- und Record-Reihenfolge."""
    from corpus_dataset import effective_margin_of_step
    from corpus_io import load_records
    gids, rounds, mstar, per_file = [], [], [], []
    for i, f in enumerate(files):
        recs = load_records(f)
        per_file.append(len(recs))
        for r in recs:
            gids.append(str(r.get("game_id")))
            rounds.append(int(r["state"].get("round", -1)) if isinstance(r.get("state"), dict) else -1)
            mstar.append(effective_margin_of_step(r))
        if (i + 1) % 10 == 0 or i + 1 == len(files):
            print(f"   Records gelesen: {i + 1}/{len(files)} Dateien, {len(gids):,} Zeilen", flush=True)
    return gids, np.asarray(rounds), np.asarray(mstar, dtype=np.float64), per_file


def forward_value_eu(model, ds, rows, device, batch_size, label):
    """value_eu (Blatt) je Zeile plus Kontrollen: Runde aus dem Flachvektor und die Abweichung
    value_eu gegen E[u] des Blocks der Runde ueber `margin_round_values`."""
    import torch
    from neural_net import named_outputs, unpack_planes_batch
    m = int(rows.numel())
    veu = np.empty(m, dtype=np.float64)
    rflat = np.empty(m, dtype=np.int64)
    mnow = np.empty(m, dtype=np.float64)
    max_dev = 0.0
    t_local = time.time()
    n_b = (m + batch_size - 1) // batch_size
    model.eval()
    with torch.no_grad():
        for bi, a in enumerate(range(0, m, batch_size)):
            idx = rows[a:a + batch_size]
            batch = ds.get_batch(idx)
            planes, states = batch[0], batch[1]
            if ds.bitpacked:
                planes = unpack_planes_batch(planes)
            planes = planes.to(device).float()
            states = states.to(device).float()
            heads = named_outputs(model, model(planes, states))
            v = heads["value_eu"].float().view(-1)
            r = model.round_from_flat(states).view(-1).long()
            _, veu_blocks = model.margin_round_values(heads["margin_round_logits"].float(), states)
            pick = (r - 1).clamp(0, N_BLOCKS - 1).view(-1, 1)
            v_blk = veu_blocks.gather(1, pick).view(-1)
            in_block = (r >= 1) & (r <= N_BLOCKS)
            if bool(in_block.any()):
                max_dev = max(max_dev, float((v - v_blk)[in_block].abs().max()))
            j = slice(a, a + idx.numel())
            veu[j] = v.cpu().numpy()
            rflat[j] = r.cpu().numpy()
            mnow[j] = model.margin_now_from_flat(states).view(-1).cpu().numpy()
            if (bi + 1) % 20 == 0 or bi + 1 == n_b:
                print(f"   [{label}] Vorwaertspaesse {min(a + batch_size, m):,}/{m:,} Zeilen, "
                      f"{time.time() - t_local:.0f} s", flush=True)
    return veu, rflat, mnow, max_dev


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--nets", nargs="+",
                    default=["g2-b28s1=models/alphazero_g2-b28s1.pth",
                             "g2-b73s1=models/alphazero_g2-b73s1.pth"],
                    help="<name>=<checkpoint>")
    ap.add_argument("--teacher", default="models/alphazero_g2-b28s1.pth")
    ap.add_argument("--teacher-output", default="round_blocks", choices=["main", "round_blocks"])
    ap.add_argument("--mu", type=float, default=0.5)
    ap.add_argument("--train-manifest", default="models/manifest_train_g2-b25s1_p_20261203_163844.json",
                    help="Manifest des gemeinsamen Basistrainings (Umgebung, Zielvariante)")
    ap.add_argument("--pattern", default="selfplay_g2-b28s1-arenaform_*.pkl")
    ap.add_argument("--max-files", type=int, default=40)
    ap.add_argument("--cache-dir", default="data/leafsample/round_block_near_target")
    ap.add_argument("--device", default="cuda")
    ap.add_argument("--threads", type=int, default=2)
    ap.add_argument("--batch", type=int, default=4096)
    ap.add_argument("--note", default="GEBREMST: neben laufendem Self-Play (10 CPU-Threads)")
    ap.add_argument("--out", default="evaluations/artifacts/round_block_near_target_g2-b28s1_games.json")
    args = ap.parse_args()
    t0, c0 = time.monotonic(), time.process_time()
    print(f"== round_block_near_target_probe Start {datetime.now():%Y-%m-%d %H:%M:%S}", flush=True)

    # Feste Dateiliste, EINMAL gezogen (ein Self-Play schreibt weitere Dateien dazu).
    data_dir = _ROOT / "data"
    all_files = sorted(glob.glob(str(data_dir / args.pattern)))
    if not all_files:
        raise SystemExit(f"keine Datei zu {args.pattern}")
    files = all_files[:args.max_files]
    print(f"   Dateiliste: {len(all_files)} vorhanden, gelesen {len(files)} (die ersten nach Name)",
          flush=True)

    # Umgebung VOR jedem Projekt-Import (neural_net liest MOSAIC_* beim Import).
    from checkpoint_val_eval import resolve_env_and_recipe
    env_report, _, _, manifest = resolve_env_and_recipe(
        SimpleNamespace(train_manifest=args.train_manifest, margin_fields=True))
    cli = manifest.get("cli_args") or {}

    import torch
    torch.set_num_threads(int(args.threads))
    device = torch.device(args.device if (args.device != "cuda" or torch.cuda.is_available()) else "cpu")
    import corpus_dataset
    from config import MARGIN_UTILITY_K
    from margin_dist import margin_side_positive, margin_target_bins, teacher_form_target
    from margin_form_teacher import (attach_teacher_form, check_teacher_compatible,
                                     check_teacher_output, file_sha256, form_teacher_for_batch)
    from round_block_forms import build_model_from_checkpoint_with_round_blocks
    from round_seam_metric import bootstrap_index, utility
    from runtime_block import laufzeit_block
    print(f"   Geraet {device.type}, torch-Threads {torch.get_num_threads()}, K {MARGIN_UTILITY_K}",
          flush=True)

    # ---- Datensatz (Cache unter --cache-dir) ----
    cache_dir = (_ROOT / args.cache_dir).resolve()
    if _ROOT / "data" == cache_dir:
        raise SystemExit("--cache-dir darf nicht data/ selbst sein (train.py sammelt data/*.pkl)")
    cache_dir.mkdir(parents=True, exist_ok=True)
    t_ds = time.monotonic()
    ds = corpus_dataset.MosaicDataset(str(cache_dir), files=files,
                                      value_target_variant=cli.get("value_target_variant", "default"),
                                      encoder="2d", conjunction_head=False,
                                      moon_target_source=cli.get("moon_target_source"))
    ds_seconds = round(time.monotonic() - t_ds, 1)
    if getattr(ds, "margin_eff_final", None) is None:
        raise SystemExit("Datensatz ohne margin_eff_final (MOSAIC_CACHE_MARGIN_DIST)")
    n_rows = len(ds)
    print(f"   Datensatz {n_rows:,} Zeilen, Cache {rel(ds.cache_path_h5)}, {ds_seconds} s", flush=True)

    # ---- Partie je Zeile aus den Records (Block des Bootstraps) ----
    gids, rec_rounds, rec_mstar, per_file = load_game_ids(files)
    if len(gids) != n_rows:
        raise SystemExit(f"Records {len(gids)} != Datensatzzeilen {n_rows}")
    rounds = ds.rounds.view(-1).long()
    m_eff = ds.margin_eff_final.view(-1).double()
    round_mismatch = int((rec_rounds != rounds.numpy()).sum())
    both = np.isfinite(rec_mstar) & np.isfinite(m_eff.numpy())
    mstar_mismatch = int((np.abs(rec_mstar[both] - m_eff.numpy()[both]) > 1e-6).sum()
                         + (np.isfinite(rec_mstar) != np.isfinite(m_eff.numpy())).sum())
    game_names = sorted(set(gids))
    game_pos = {g: i for i, g in enumerate(game_names)}
    game_of_row = np.array([game_pos[g] for g in gids], dtype=np.int64)
    n_games = len(game_names)
    print(f"   Partien {n_games}, Runde Records/Cache abweichend {round_mismatch}, M* abweichend "
          f"{mstar_mismatch}", flush=True)

    outcome = ds.wdl_outcome.view(-1).float()
    vw = (ds.value_weights.view(-1).float() if ds.value_weights is not None else torch.ones(n_rows))
    m_now_ds = torch.round(ds.margin_now.view(-1).double())

    # ---- Lehrer-Tabelle (Quelle next_round, wie im Training von g2-b73) ----
    t_teacher = time.monotonic()
    t_ckpt = torch.load(args.teacher, map_location="cpu", weights_only=False)
    with torch.random.fork_rng(devices=[]):
        teacher, _ = build_model_from_checkpoint_with_round_blocks(t_ckpt)
    k_min = int(teacher.margin_k_range[0].item())
    k_max = int(teacher.margin_k_range[-1].item())
    resid = bool(int(teacher.margin_residual.item()))
    if not resid:
        raise SystemExit("Lehrer ohne Rest-Kopf: die Sonde rechnet E[u] mit x = k + m_now")
    err = check_teacher_compatible(teacher, k_min, k_max, resid) or check_teacher_output(teacher, args.teacher_output)
    if err is None and int(teacher.input_size) != int(ds.input_size):
        err = f"Eingangsbreite {teacher.input_size}, Datensatz {ds.input_size}"
    if err:
        raise SystemExit(f"Lehrer {args.teacher}: {err}")
    teacher.to(device)
    t_table, t_frac, _ = attach_teacher_form(ds, teacher, "next_round", device, batch_size=args.batch,
                                             progress_every=20, store=None, output=args.teacher_output)
    t_ref = ds.margin_form_teacher_ref.clone()
    ds.margin_form_teacher_ref = None  # Batch-Tupel des Datensatzes unveraendert lassen
    del teacher
    teacher_seconds = round(time.monotonic() - t_teacher, 1)
    print(f"   Lehrer-Tabelle {tuple(t_table.shape)}, Zeilen mit Quelle {t_frac:.4f}, {teacher_seconds} s",
          flush=True)

    # ---- Grundmenge ----
    base = ((rounds >= 1) & (rounds <= N_BLOCKS) & torch.isfinite(m_eff.float()) & (outcome >= 0) & (vw > 0))
    has_src = t_ref[:, 0] >= 0
    sel = base & has_src
    rows = torch.nonzero(sel).view(-1)
    n_base_no_source = {f"R{r}": int((base & ~has_src & (rounds == r)).sum()) for r in range(1, N_BLOCKS + 1)}
    print(f"   Grundmenge R1-R4 {int(base.sum()):,} Zeilen, davon mit Lehrer-Quelle {rows.numel():,}",
          flush=True)

    # ---- Ziele ----
    ks = torch.arange(k_min, k_max + 1, dtype=torch.float64).view(1, -1)
    m_now_sel = m_now_ds[rows]
    util_k = torch.sigmoid(float(MARGIN_UTILITY_K) * (ks + m_now_sel.view(-1, 1))) - 0.5  # [n, K]
    probs_b, _, valid_b = form_teacher_for_batch(t_table, t_ref[rows], args.mu, "cpu", k_min=k_min)
    probs_b = probs_b.double()
    target_b = (probs_b * util_k).sum(dim=1).numpy()
    idx, _ = margin_target_bins(m_eff[rows].float(), m_now_sel.float(), outcome[rows], k_min, k_max, resid)
    pos = margin_side_positive(m_now_sel.float(), k_min, k_max, resid, rows.numel(), "cpu", torch.float32)
    y_bool = pos.gather(1, idx.view(-1, 1)).view(-1)
    side_t = torch.where(y_bool.view(-1, 1), pos, ~pos)
    q_side = teacher_form_target(idx, side_t, probs_b, 0.0, valid_b)
    q_mix = teacher_form_target(idx, side_t, probs_b, float(args.mu), valid_b)
    target_b_side = (q_side * util_k).sum(dim=1).numpy()
    target_c_side = (q_mix * util_k).sum(dim=1).numpy()
    # Zeilen, deren Lehrer-Masse auf der realisierten Seite 0 ist (dort faellt teacher_form_target
    # auf das harte Ziel zurueck)
    side_mass = (torch.where(side_t, probs_b, torch.zeros_like(probs_b))).sum(dim=1)
    n_zero_side_mass = int((side_mass <= 0).sum())
    target_a = utility(m_eff[rows].numpy())
    target_c = 0.5 * target_a + 0.5 * target_b
    targets = {"A": target_a, "B": target_b, "B_side": target_b_side, "C": target_c, "C_side": target_c_side}
    rr = rounds[rows].numpy()
    blk = game_of_row[rows.numpy()]
    boot_idx = bootstrap_index(n_games)

    # ---- Netze ----
    results, checks = {}, {}
    for item in args.nets:
        name, path = item.split("=", 1)
        ckpt = torch.load(path, map_location="cpu", weights_only=False)
        with torch.random.fork_rng(devices=[]):
            model, _ = build_model_from_checkpoint_with_round_blocks(ckpt)
        if getattr(model, "margin_round_blocks", "none") != "leaf":
            raise SystemExit(f"{name}: keine A1-Rundenbloecke (margin_round_blocks != 'leaf')")
        if int(model.margin_k_range[0]) != k_min or int(model.margin_k_range[-1]) != k_max:
            raise SystemExit(f"{name}: anderes Raster als der Lehrer")
        model.to(device)
        veu, rflat, mnow_flat, dev = forward_value_eu(model, ds, rows, device, args.batch, name)
        del model
        if device.type == "cuda":
            torch.cuda.empty_cache()
        x = veu - 0.5
        checks[name] = {"checkpoint": rel(path), "sha256": file_sha256(path),
                        "round_flat_vs_cache_mismatch": int((rflat != rr).sum()),
                        "m_now_flat_vs_dataset_max_abs": float(np.max(np.abs(mnow_flat - m_now_sel.numpy()))),
                        "value_eu_vs_block_eu_max_abs": dev}
        per_round = {}
        for r in range(1, N_BLOCKS + 1):
            s = rr == r
            entry = {"n_positions": int(s.sum()), "n_games": int(np.unique(blk[s]).size),
                     "sd": {"x": _f(np.std(x[s])), **{t: _f(np.std(v[s])) for t, v in targets.items()}},
                     "mean": {"x": _f(np.mean(x[s])), **{t: _f(np.mean(v[s])) for t, v in targets.items()}},
                     "corr_A_B": _f(np.corrcoef(targets["A"][s], targets["B"][s])[0, 1]),
                     "corr_A_B_side": _f(np.corrcoef(targets["A"][s], targets["B_side"][s])[0, 1]),
                     "pairs": {t: pair_stats(x[s], v[s], blk[s], n_games, boot_idx) for t, v in targets.items()}}
            per_round[f"R{r}"] = entry
            pa, pb = entry["pairs"]["A"], entry["pairs"]["B"]
            print(f"   {name} R{r}: n {entry['n_positions']:,} / {entry['n_games']} Partien | A: Steigung "
                  f"{pa['slope']:.3f} {pa['slope_ci95']}, 1-V {pa['skill_1_minus_ratio']:.3f} | B: Steigung "
                  f"{pb['slope']:.3f} {pb['slope_ci95']}, 1-V {pb['skill_1_minus_ratio']:.3f}", flush=True)
        results[name] = per_round

    n_games_used = n_games
    out = {
        "tool": "tools/probes/round_block_near_target_probe.py",
        "context": "evaluations/PREREG_entity_round_result_heads.md par.3 (g2-b62 teacher_next_round); nur gelesen",
        "created": datetime.now().isoformat(timespec="seconds"),
        "note": args.note,
        "args": vars(args),
        "files_available_at_start": [os.path.basename(f) for f in all_files],
        "files_used": [os.path.basename(f) for f in files],
        "files_used_note": (f"die ersten {len(files)} von {len(all_files)} Dateien nach Name (Teilmenge, damit der "
                            "einkernige Cache-Bau neben dem Self-Play kurz bleibt)"),
        "records_per_file": dict(zip([os.path.basename(f) for f in files], per_file)),
        "env": env_report,
        "dataset": {"cache": rel(ds.cache_path_h5), "rows": n_rows, "seconds": ds_seconds,
                    "round_records_vs_cache_mismatch": round_mismatch,
                    "mstar_records_vs_cache_mismatch": mstar_mismatch},
        "teacher": {"checkpoint": rel(args.teacher), "sha256": file_sha256(args.teacher),
                    "output": args.teacher_output, "source": "next_round", "mu": args.mu,
                    "table_rows": int(t_table.shape[0]), "frac_all_rows_with_source": t_frac,
                    "base_rows_without_source_by_round": n_base_no_source,
                    "rows_zero_teacher_mass_on_realized_side": n_zero_side_mass,
                    "seconds": teacher_seconds,
                    "side_target_context": ("value_target_lambda_by_round im Basis-Manifest "
                                            f"{cli.get('value_target_lambda_by_round')}: die Seite (i) der "
                                            "zerlegten Kreuzentropie lernt gegen lambda * y + (1 - lambda) * p_root, "
                                            "der Lehrer formt nur (ii)")},
        "units": {
            "grundmenge": ("Zeilen der Runde r (1..4) der gelesenen Dateien mit endlichem M*, Ausgang >= 0, "
                           "Wertgewicht > 0 und Lehrer-Quelle (erste Zeile der Runde r+1 derselben Partie)"),
            "einheit": "Stellung (Datensatzzeile = Record)",
            "block": "Partie (game_id der Records); Bootstrap 1000 Ziehungen, Seed 20261201 (round_seam_metric.bootstrap_index)",
            "x": "value_eu - 0,5 des Netzes (Block der Runde, Nutzen-Skala -0,5..0,5)",
            "A": "u(M*), M* = effective_margin_of_step",
            "B": "E[u] der verschobenen, gespiegelten Lehrer-Verteilung (form_teacher_for_batch), m_now gerundet",
            "B_side": "wie B, auf die realisierte Seite beschnitten und renormiert (teacher_form_target mu 0)",
            "C": "0,5 * A + 0,5 * B",
            "C_side": "E[u] von teacher_form_target mit mu (das Form-Ziel des Trainings)",
            "slope": "OLS-Steigung Ziel auf x (dimensionslos)",
            "mse": "Mittel (x - Ziel)^2, Nutzen-Skala zum Quadrat",
            "mse_constant": "Varianz des Ziels (Fehler der besten konstanten Prognose)",
            "skill_1_minus_ratio": "1 - mse / mse_constant",
        },
        "round5": ("weggelassen: A1 hat vier Bloecke R1-R4 (margin_leaf_logits liest in R5 den Hauptkopf), "
                   "und R5 hat keine Folgerunde, also kein Ziel B"),
        "checks": checks,
        "results": results,
        "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=int(args.threads), n_games=n_games_used),
    }
    out["laufzeit"]["gebremst"] = args.note
    out["laufzeit"]["einheit_s_je_partie"] = "Partien der gelesenen Dateien (nichts gespielt, nur ausgewertet)"
    Path(args.out).write_text(json.dumps(out, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"=== geschrieben: {args.out} ({out['laufzeit']['wanduhr_s']} s)", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
