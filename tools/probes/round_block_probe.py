# -*- coding: utf-8 -*-
"""tools/probes/round_block_probe.py -- A1-Sonde: Rundenbloecke auf eingefrorenem Rumpf
(evaluations/PREREG_entity_value_target.md par.4k, "Ergaenzungen zu A1" Punkte (2) und (3)).

WAS: ein eingefrorener Margin-Checkpoint (Basis mixsub4, z.B.
models/alphazero_g1-b28_ep2.pth) bekommt die vier Rundenbloecke R1-R4 in der
Bauform des Baus (`build_model_from_checkpoint(..., model_overrides={"margin_round_blocks":
"leaf"})`, also dieselbe Klasse und `Mosaic2DNet._add_round_blocks`); ALLE anderen Parameter
sind eingefroren, nur die Bloecke lernen. Danach Brier, U-Brier und E[u]-Steigung je Runde
R1-R4, Block gegen Hauptausgang DESSELBEN Checkpoints, auf der Pruefhaelfte des Val-Satzes.

GLEICH WIE DIE BASIS (Werte aus dem Rezept models/entity_margin_m1bc.recipe.json, Klasse
mixsub4, gegen `cli_args`/`mosaic_env` des Trainings-Manifests des Checkpoints abgeglichen,
Abweichung = Abbruch):
  * Daten: Trainings-Monolith ueber `MosaicDataset(..., cache_file=<rezept>)` mit der
    Trainingsliste aus --train-list (Pflicht seit 2026-12-03; der g1-Lauf nutzte
    data/window_entity_g1_k12_train.txt; der Waechter `verify_cache_file`
    prueft den Fenster-Schluessel), Umgebung aus `mosaic_env` des Manifests
    (`checkpoint_val_eval.resolve_env_and_recipe`).
  * Ziel und Verlust: `margin_dist.margin_round_block_loss` (Rest-Ziel, zerlegte Kreuzentropie
    mit Beimischung `prepare_margin_side_mix(lambda je Runde)`, Gewicht value_weights mal
    Stichprobenmaske `set_value_subsample_epoch(q, epoch, seed)` je Epoche neu), Summe der
    Rundenmittel mal value_weight, wie train.py.
  * Optimierer und Takt: Adam ohne weight decay, LR und Cosine-Plan (T_max) aus dem Rezept,
    Schritt je Epoche; Batchgroesse config.BATCH_SIZE ueber ALLE Trainingszeilen in
    Zufallsreihenfolge, drop_last (gleiche Schrittzahl und gleiche Rundenmischung je Batch wie
    im Kaltstart-Arm; Batches ohne Blockzeile machen einen Adam-Schritt mit Nullgradient wie
    dort).

ENTSCHEID Rumpf-Features (Begruendung): der Rumpf ist eingefroren und im eval-Modus
deterministisch; die Features `shared` (Ausgang von `model.fusion`, per Forward-Hook, also aus
dem unveraenderten `forward`) haengen damit nur an der Zeile, nicht an Epoche oder Stichprobe.
Sie werden EINMAL fuer alle Zeilen gerechnet, die je in einen Block-Verlust eingehen koennen
(Runde 1-4, M* endlich, wdl_outcome >= 0, value_weights > 0), und in float16 im Hauptspeicher
gehalten (rund 3 Mio. x 512 x 2 Byte, HERLEITUNG ~3 GB); die Stichprobe waehlt je Epoche nur
Zeilen daraus. Kosten: ein Vorwaertslauf des Rumpfs ueber diese Zeilen, danach je Epoche nur die
kleinen Bloecke. Die Alternative "je Epoche nur die gezogenen 25 Prozent vorwaerts" kostet ueber
4 Epochen dieselbe Rumpfrechnung, liest aber verstreut und rechnet bei jeder weiteren Epoche
neu. Val-Features in float32 (exakte Auswertung). Abweichung zum Kaltstart-Arm: dort sehen die
Bloecke Features aus dem Trainingsmodus (BatchNorm mit Batch-Statistik), hier die
eval-Features, die auch die Suche liest.

VAL: --val-list (Pflicht; bisher immer der Tessa-Val-Satz data/window_entity_g1_k12_val.txt) (Cache ueber den Fenster-Schluessel, Neubau = Abbruch),
Datei je Zeile ueber `checkpoint_val_eval.file_row_ranges`. Haelften wie par.4l /
tools/eu_offline_metric.py: sortierte Dateinamen, default_rng(20261201).permutation, Dateien an
den Positionen perm[F//2:] = Haelfte 1. Hier: Haelfte 0 = AUSWAHL (Fruehstopp), Haelfte 1 =
PRUEFUNG (Bericht). Grundmenge wie par.4l: wdl_outcome >= 0 UND value_weights > 0 (M* endlich).

FRUEHSTOPP JE BLOCK: nach jeder Epoche Brier je Block auf der Auswahlhaelfte (Zeilen seiner
Runde); Block r behaelt den Stand seines Minimums. Bericht zwei Zeilen: "ohne_fruehstopp"
(letzte Epoche) und "fruehstopp_je_block".

BERICHT (nur Pruefhaelfte): je Runde R1-R4 Brier (V_P gegen Ausgang), U-Brier ((E[u] -
u_real)^2, u(x) = sigmoid(K x) - 0,5, K = config.MARGIN_UTILITY_K, u_real = u(M*)), E[u]-Steigung
(OLS u_real auf E[u], par.4l) fuer Block und Hauptausgang, Differenz Block minus Hauptausgang
mit Datei-Bootstrap (1000 Ziehungen, Seed 20261201, Block = Val-Datei der Pruefhaelfte).

Aufruf (je Seed; GPU oder CPU, laeuft EXKLUSIV wie jede netzgestuetzte Sonde):
    python -X utf8 -u tools/probes/round_block_probe.py \\
        --checkpoint models/alphazero_g1-b28_ep2.pth \\
        --train-list data/window_entity_g1_k12_train.txt --val-list data/window_entity_g1_k12_val.txt \\
        --out evaluations/artifacts/round_block_probe_mixsub4_s1.json
Optional --dump-dir: je Variante ein Dump im Format von checkpoint_val_eval (Felder fuer
tools/round_seam_metric.py).
"""
from __future__ import annotations

import argparse
import copy
import glob
import json
import os
import re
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

PREREG = "PREREG_entity_value_target.md par.4k, Ergaenzungen zu A1 (2) und (3)"
HALVES_SEED = 20261201
BOOTSTRAP_SEED = 20261201
BOOTSTRAP_DRAWS = 1000
N_BLOCKS = 4
BLOCK_PREFIX = "margin_round_heads."
SELECTION_FOLD, CHECK_FOLD = 0, 1


# ---------------------------------------------------------------------------
# Bausteine (unit-getestet in tools/tests/test_round_block_probe.py)
# ---------------------------------------------------------------------------

def file_halves(sorted_names, seed: int = HALVES_SEED) -> np.ndarray:
    """Haelfte je Datei (Position in der SORTIERTEN Liste): 0 = Auswahl, 1 = Pruefung.
    Zuordnung wie tools/eu_offline_metric.py (default_rng(seed).permutation, perm[F//2:] -> 1)."""
    n = len(sorted_names)
    if list(sorted_names) != sorted(sorted_names):
        raise ValueError("file_halves erwartet die sortierte Dateiliste")
    perm = np.random.default_rng(seed).permutation(n)
    fold = np.zeros(n, dtype=np.int64)
    fold[perm[n // 2:]] = 1
    return fold


def build_probe_model(ckpt: dict, seed: int):
    """Checkpoint plus vier neue Rundenbloecke ("leaf", Bauform des Baus); alles ausser den
    Bloecken eingefroren, eval-Modus. Rueckgabe (Modell, Lade-Bericht)."""
    import torch
    from neural_net import build_model_from_checkpoint, value_head_variant_from_state
    state = ckpt["model_state"]
    if value_head_variant_from_state(state) != "margin":
        raise ValueError("Checkpoint ohne Margin-Kopf")
    if "margin_round_mode" in state or any(k.startswith(BLOCK_PREFIX) for k in state):
        raise ValueError("Checkpoint traegt schon Rundenbloecke (Sonde ist fuer Netze ohne)")
    torch.manual_seed(int(seed))  # Initialisierung der neuen Bloecke
    model, encoder = build_model_from_checkpoint(ckpt, model_overrides={"margin_round_blocks": "leaf"})
    own = model.state_dict()
    missing = sorted(k for k in own if k not in state)
    unexpected = sorted(k for k in state if k not in own)
    bad = [k for k in missing if not (k.startswith(BLOCK_PREFIX) or k == "margin_round_mode")]
    if bad:
        raise ValueError(f"Checkpoint deckt Nicht-Block-Teile nicht ab: {bad[:5]}")
    n_trainable, n_frozen = freeze_except_blocks(model)
    model.eval()
    return model, {"encoder": encoder, "missing_keys": missing, "unexpected_keys": unexpected,
                   "params_trainable": n_trainable, "params_frozen": n_frozen}


def freeze_except_blocks(model):
    """requires_grad nur fuer die Rundenbloecke; Rueckgabe (trainierbar, eingefroren) Parameter."""
    n_t = n_f = 0
    for name, p in model.named_parameters():
        is_block = name.startswith(BLOCK_PREFIX)
        p.requires_grad_(is_block)
        if is_block:
            n_t += p.numel()
        else:
            n_f += p.numel()
    return n_t, n_f


def block_parameters(model):
    return [p for n, p in model.named_parameters() if n.startswith(BLOCK_PREFIX)]


def forward_features(model, planes, states):
    """Ein unveraenderter `model.forward`; `shared` (Ausgang von `model.fusion`) per Hook.
    Rueckgabe (shared, heads-dict)."""
    from neural_net import named_outputs
    captured = {}
    hook = model.fusion.register_forward_hook(lambda _m, _i, o: captured.__setitem__("shared", o))
    try:
        out = model(planes, states)
    finally:
        hook.remove()
    return captured["shared"], named_outputs(model, out)


def flat_columns(input_size: int):
    """Die Stellen des Flachvektors, die die Margin-Auslesung liest: Runde, Ego-, Gegnerpunkte und,
    an einer Buchungs-Breite (`margin_booked_features.MARGIN_BOOKED_WIDTHS`), die zwei Buchungsspalten
    ganz hinten (`margin_now_from_flat` addiert sie zum Stand). Ohne sie rechnete die Kontrolle bei
    Breite 890 mit dem angezeigten statt dem gebuchten Stand (Befund 2026-12-02,
    `booked_paired_ubrier.json`: Abweichung 0,157 bzw. 0,131 in g1-b57/b58)."""
    from config import FLAT_EGO_SCORE_INDEX, FLAT_OPP_SCORE_INDEX, FLAT_ROUND_INDEX
    from margin_booked_features import MARGIN_BOOKED_VALUES, MARGIN_BOOKED_WIDTHS
    cols = [FLAT_ROUND_INDEX, FLAT_EGO_SCORE_INDEX, FLAT_OPP_SCORE_INDEX]
    if input_size in MARGIN_BOOKED_WIDTHS:
        cols += list(range(input_size - MARGIN_BOOKED_VALUES, input_size))
    return cols


def flat_from_columns(cols, input_size: int):
    """Flachvektor aus den gespeicherten Spalten (Rest 0); fuer `margin_round_values`, das nur
    diese Stellen liest (`margin_now_from_flat`)."""
    import torch
    x = torch.zeros(cols.shape[0], input_size, dtype=torch.float32, device=cols.device)
    x[:, flat_columns(input_size)] = cols.float()
    return x


def round_logits_of(model, feats):
    """Logits der vier Bloecke [B, 4, K] auf gegebenen Features (wie im forward)."""
    import torch
    return torch.stack([blk(feats) for blk in model.margin_round_heads], dim=1)


def block_values(model, feats, cols, rounds):
    """V_P und V_EU des Blocks der Zeilen-Runde (1..4) je Zeile, ueber
    `model.margin_round_values`."""
    import torch
    with torch.no_grad():
        rl = round_logits_of(model, feats.float())
        vp, veu = model.margin_round_values(rl, flat_from_columns(cols, model.input_size))
        pick = (rounds.long() - 1).clamp(0, N_BLOCKS - 1).view(-1, 1)
        return vp.gather(1, pick).view(-1), veu.gather(1, pick).view(-1)


def train_blocks_epoch(model, optimizer, cache, rw_cache, n_rows, batch_size, generator, device,
                       value_weight, log_every=0, label=""):
    """Eine Epoche nur der Bloecke. `cache`: feats [M, H] (CPU), row_to_cache [N] (-1 = keine
    Blockzeile), m_eff, m_now, outcome, rounds, side_mix [M, ...]. `rw_cache` [M] = Gewicht der
    Epoche (value_weights mal Stichprobe). Batches ueber ALLE N Zeilen wie train.py."""
    import torch
    from margin_dist import margin_round_block_loss
    k_min = int(model.margin_k_range[0].item())
    k_max = int(model.margin_k_range[-1].item())
    resid = bool(int(model.margin_residual.item()))
    params = block_parameters(model)
    perm = torch.randperm(n_rows, generator=generator)
    n_batches = n_rows // batch_size
    loss_sum, w_sum, steps, empty = 0.0, 0.0, 0, 0
    t_local = time.time()
    for b in range(n_batches):
        rows = perm[b * batch_size:(b + 1) * batch_size]
        pos = cache["row_to_cache"][rows]
        pos = pos[pos >= 0]
        optimizer.zero_grad()
        if pos.numel():
            feats = cache["feats"][pos].to(device).float()
            rl = round_logits_of(model, feats)
            l_r, w_r = margin_round_block_loss(
                rl, cache["m_eff"][pos], cache["m_now"][pos], cache["outcome"][pos], k_min, k_max,
                resid, cache["rounds"][pos], rw=rw_cache[pos], side_mix=cache["side_mix"][pos])
            loss = value_weight * l_r.sum()
            w_sum += float(w_r.sum().item())
        else:
            # wie train.py: ohne Blockzeile im Batch ein Adam-Schritt mit Nullgradient
            loss = sum(p.sum() for p in params) * 0.0
            empty += 1
        loss.backward()
        optimizer.step()
        loss_sum += float(loss.item())
        steps += 1
        if log_every and (b + 1) % log_every == 0:
            print(f"   [{label}] Batch {b + 1}/{n_batches}, Blockverlust {loss_sum / steps:.4f}, "
                  f"{time.time() - t_local:.0f} s", flush=True)
    return {"steps": steps, "batches_without_block_rows": empty,
            "mean_block_loss": loss_sum / max(1, steps), "weight_sum": w_sum,
            "seconds": round(time.time() - t_local, 1)}


class BestBlockTracker:
    """Fruehstopp je Block: merkt je Block den Stand mit dem kleinsten Auswahl-Brier."""

    def __init__(self, n_blocks: int = N_BLOCKS):
        self.best = [float("inf")] * n_blocks
        self.epoch = [None] * n_blocks
        self.states = [None] * n_blocks

    def update(self, epoch: int, briers, heads):
        for i, b in enumerate(briers):
            if b is not None and np.isfinite(b) and b < self.best[i]:
                self.best[i] = float(b)
                self.epoch[i] = int(epoch)
                self.states[i] = copy.deepcopy({k: v.detach().cpu().clone()
                                                for k, v in heads[i].state_dict().items()})

    def load_into(self, heads):
        for i, st in enumerate(self.states):
            if st is None:
                raise RuntimeError(f"Block {i + 1}: kein Stand gemerkt")
            heads[i].load_state_dict(st)


def _ratio_draws(num, den, idx):
    s_num, s_den = num[idx].sum(axis=1), den[idx].sum(axis=1)
    with np.errstate(divide="ignore", invalid="ignore"):
        return np.where(s_den > 0, s_num / s_den, np.nan)


def check_half_metrics(rows, n_files, idx, k=None):
    """Kennzahlen je Runde R1-R4 auf einer Zeilenmenge (der Pruefhaelfte).

    `rows`: numpy-Felder gleicher Laenge: round, outcome (0/1), m_eff (M*), file_pos (0..F-1),
    p_block, eu_block, p_main, eu_main (eu = E[u] = value_eu - 0,5)."""
    from round_seam_metric import (boot_moments, ci95, diff_summary, moment_sums,
                                   ols_from_moments, utility)
    u_real = utility(rows["m_eff"], k)
    out = {}
    for r in range(1, N_BLOCKS + 1):
        s = rows["round"] == r
        fp = rows["file_pos"][s]
        ones = np.bincount(fp, minlength=n_files).astype(np.float64)
        res = {"n_rows": int(s.sum()), "n_files_with_rows": int((ones > 0).sum())}
        point, draws = {}, {}
        for side in ("block", "main"):
            p = rows[f"p_{side}"][s].astype(np.float64)
            eu = rows[f"eu_{side}"][s].astype(np.float64)
            sq_b = np.bincount(fp, weights=(p - rows["outcome"][s]) ** 2, minlength=n_files)
            sq_u = np.bincount(fp, weights=(eu - u_real[s]) ** 2, minlength=n_files)
            mom = moment_sums(eu, u_real[s], fp, n_files)
            slope, icpt = ols_from_moments(mom.sum(axis=1))
            slope_d, _ = ols_from_moments(boot_moments(mom, idx))
            point[side] = {"brier": float(sq_b.sum() / ones.sum()),
                           "u_brier": float(sq_u.sum() / ones.sum()), "slope": float(slope)}
            draws[side] = {"brier": _ratio_draws(sq_b, ones, idx),
                           "u_brier": _ratio_draws(sq_u, ones, idx), "slope": slope_d}
            res[side] = {"brier": point[side]["brier"], "brier_ci95": ci95(draws[side]["brier"]),
                         "u_brier": point[side]["u_brier"],
                         "u_brier_ci95": ci95(draws[side]["u_brier"]),
                         "eu_slope": float(slope), "eu_intercept": float(icpt),
                         "eu_slope_ci95": ci95(slope_d)}
        res["block_minus_main"] = {
            m: diff_summary(point["block"][m] - point["main"][m], draws["block"][m] - draws["main"][m])
            for m in ("brier", "u_brier", "slope")}
        out[f"R{r}"] = res
    return out


def save_posttrained_checkpoint(ckpt: dict, model, args, tracker, seed: int) -> None:
    """A1 nachtrainiert (PREREG_entity_value_target.md par.10.36): Basis-Checkpoint mit dem
    vollstaendigen state_dict des Sondenmodells (Rumpf/Koepfe der Basis, Bloecke im Stand des
    Fruehstopps je Block, Puffer `margin_round_mode` = leaf). Optimierer-Zustaende der Basis
    entfallen; ein Weitertrainieren aus diesem Checkpoint ist nicht vorgesehen."""
    import torch
    from checkpoint_val_eval import rel
    out = {k: v for k, v in ckpt.items()
           if k not in ("model_state", "optimizer_state", "scheduler_state", "scaler_state")}
    out["model_state"] = {k: v.detach().cpu().clone() for k, v in model.state_dict().items()}
    out["version"] = args.save_version
    out["is_epoch_snapshot"] = False
    out["timestamp"] = datetime.now().isoformat(timespec="seconds")
    out["round_block_posttrain"] = {
        "base_checkpoint": rel(args.checkpoint), "seed": int(seed), "epochs": int(args.epochs),
        "best_epoch_per_block": {f"R{i + 1}": e for i, e in enumerate(tracker.epoch)},
        "recipe": args.recipe, "recipe_class": args.recipe_class,
        "tool": "tools/probes/round_block_probe.py"}
    path = Path(args.save_checkpoint)
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = Path(str(path) + ".tmp")
    torch.save(out, tmp)
    tmp.replace(path)
    print(f"   Checkpoint gespeichert: {path}", flush=True)


def find_train_manifest(version: str) -> Path:
    cands = sorted((_ROOT / "models").glob(f"manifest_train_{version}_*.json"))
    if not cands:
        raise SystemExit(f"ABBRUCH: kein Trainings-Manifest models/manifest_train_{version}_*.json")
    return cands[-1]


def _lams(v):
    if isinstance(v, str):
        return [float(x) for x in v.split(",")]
    return [float(x) for x in v]


def recipe_settings(recipe_path, recipe_class, manifest) -> dict:
    """Rezeptwerte der Basis lesen und gegen das Trainings-Manifest des Checkpoints abgleichen."""
    from recipe_config import load_recipe, resolve
    rargs, renv = resolve(load_recipe(recipe_path), recipe_class)
    cli = manifest.get("cli_args") or {}
    menv = manifest.get("mosaic_env") or {}
    st = {"value_target_lambda_by_round": _lams(rargs["value_target_lambda_by_round"]),
          "margin_value_subsample_q": float(rargs["margin_value_subsample_q"]),
          "lr": float(rargs["lr"]), "lr_t_max": int(rargs["lr_t_max"]),
          "cache_file": (str(rargs["cache_file"]) if rargs.get("cache_file") else None),  # None: Cache ueber den Fenster-Schluessel (z.B. MOSAIC_MARGIN_NOW_BOOKED)
          "value_target_variant": rargs["value_target_variant"],
          "margin_target": rargs["margin_target"], "epochs": int(rargs["epochs"])}
    problems = []
    for key in st:
        want = cli.get(key)
        have = st[key]
        if key == "value_target_lambda_by_round":
            want = None if want is None else _lams(want)
        if want is not None and want != have:
            problems.append(f"{key}: Rezept {have!r}, Manifest {want!r}")
    for k, v in renv.items():
        if str(menv.get(k)) != str(v):
            problems.append(f"env {k}: Rezept {v!r}, Manifest {menv.get(k)!r}")
    if problems:
        raise SystemExit("ABBRUCH: Rezept und Trainings-Manifest des Checkpoints weichen ab:\n   "
                         + "\n   ".join(problems))
    st["value_weight"] = cli.get("value_weight")
    st["moon_target_source"] = cli.get("moon_target_source")
    st["train_seed"] = cli.get("seed")
    return st


def _files_in_data(list_path, data_dir):
    from checkpoint_val_eval import read_list
    wanted = read_list(list_path)
    have = {os.path.basename(f): f for f in glob.glob(str(Path(data_dir) / "*.pkl"))}
    missing = [n for n in wanted if n not in have]
    if missing:
        raise SystemExit(f"ABBRUCH: {len(missing)} Dateien aus {list_path} fehlen in data/, "
                         f"z.B. {missing[:3]}")
    if len(set(wanted)) != len(wanted):
        raise SystemExit(f"ABBRUCH: doppelte Eintraege in {list_path}")
    return sorted(have[n] for n in wanted)


def extract_features(model, ds, rows, device, batch_size, feat_dtype, label):
    """Features `shared` und Hauptausgang fuer die Zeilen `rows` (Tensor, aufsteigend).
    Rueckgabe dict: feats [M, H] (feat_dtype, CPU), cols [M, 3], p_main, eu_main [M] (float32),
    round_flat [M] und die Kontrolle Block-Rechnung Netz gegen Neuberechnung (Anfangsbloecke)."""
    import torch
    from config import FLAT_ROUND_SCALE
    from neural_net import unpack_planes_batch
    m = int(rows.numel())
    hidden = int(model._round_block_dims[0])  # Eingangsbreite der Bloecke = Breite von shared
    feats = torch.empty((m, hidden), dtype=feat_dtype)
    cols = torch.empty((m, len(flat_columns(model.input_size))), dtype=torch.float32)
    p_main = torch.empty(m, dtype=torch.float32)
    eu_main = torch.empty(m, dtype=torch.float32)
    max_dev = 0.0
    t_local = time.time()
    n_b = (m + batch_size - 1) // batch_size
    with torch.no_grad():
        for bi, a in enumerate(range(0, m, batch_size)):
            idx = rows[a:a + batch_size]
            batch = ds.get_batch(idx)
            planes, states = batch[0], batch[1]
            if ds.bitpacked:
                planes = unpack_planes_batch(planes)
            planes = planes.to(device).float()
            states = states.to(device).float()
            shared, heads = forward_features(model, planes, states)
            j = slice(a, a + idx.numel())
            feats[j] = shared.to("cpu", feat_dtype)
            c = states[:, flat_columns(model.input_size)].float()
            cols[j] = c.cpu()
            p_main[j] = heads["value_p_main"].float().view(-1).cpu()
            eu_main[j] = heads["value_eu_main"].float().view(-1).cpu()
            if bi == 0 or bi == n_b - 1:
                # Kontrolle: Bloecke auf den Hook-Features ueber die gespeicherten Spalten gegen die
                # Blockausgaenge des Netzes selbst (margin_round_values auf dem vollen Flachvektor).
                vp_net, veu_net = model.margin_round_values(heads["margin_round_logits"].float(), states)
                rl = round_logits_of(model, shared.to(feat_dtype).float())
                vp_c, veu_c = model.margin_round_values(rl, flat_from_columns(c, model.input_size))
                max_dev = max(max_dev, float((vp_net - vp_c).abs().max()), float((veu_net - veu_c).abs().max()))
            if (bi + 1) % 100 == 0 or bi + 1 == n_b:
                print(f"   [{label}] Features {min(a + batch_size, m):,}/{m:,} Zeilen, "
                      f"{time.time() - t_local:.0f} s", flush=True)
    round_flat = torch.round(cols[:, 0] * FLAT_ROUND_SCALE).long()
    return {"feats": feats, "cols": cols, "p_main": p_main, "eu_main": eu_main,
            "round_flat": round_flat, "block_recompute_max_abs_dev": max_dev,
            "seconds": round(time.time() - t_local, 1)}


def val_block_values(model, val, rows, device, batch_size=8192):
    """V_P/V_EU des eigenen Blocks fuer Val-Zeilen `rows` (numpy-Index)."""
    import torch
    vp = np.empty(rows.size, dtype=np.float64)
    veu = np.empty(rows.size, dtype=np.float64)
    for a in range(0, rows.size, batch_size):
        r = torch.as_tensor(rows[a:a + batch_size], dtype=torch.long)
        p, e = block_values(model, val["feats"][r].to(device), val["cols"][r].to(device),
                            val["rounds_t"][r].to(device))
        vp[a:a + r.numel()] = p.cpu().numpy()
        veu[a:a + r.numel()] = e.cpu().numpy()
    return vp, veu


def selection_briers(model, val, sel_rows, device):
    """Brier je Block auf der Auswahlhaelfte (Zeilen seiner Runde), dazu der Hauptausgang."""
    vp, _ = val_block_values(model, val, sel_rows, device)
    rr = val["rounds"][sel_rows]
    y = val["outcome"][sel_rows]
    pm = val["p_main"][sel_rows]
    blk, main = [], []
    for r in range(1, N_BLOCKS + 1):
        s = rr == r
        blk.append(float(np.mean((vp[s] - y[s]) ** 2)) if s.any() else None)
        main.append(float(np.mean((pm[s] - y[s]) ** 2)) if s.any() else None)
    return blk, main


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--checkpoint", required=True)
    ap.add_argument("--epochs", type=int, default=4)
    ap.add_argument("--seed", type=int, default=None,
                    help="Init der Bloecke, Batch-Reihenfolge UND Seed der Stichprobenmaske; Default = "
                         "Trainings-Seed des Checkpoints (gleiche Stichprobe wie die Basis)")
    ap.add_argument("--device", default=None, choices=["cuda", "cpu"])
    ap.add_argument("--out", required=True)
    ap.add_argument("--threads", type=int, default=None, help="torch.set_num_threads")
    ap.add_argument("--recipe", default="models/entity_margin_m1bc.recipe.json")
    ap.add_argument("--recipe-class", default="mixsub4")
    ap.add_argument("--train-manifest", default=None,
                    help="Default: juengstes models/manifest_train_<version>_*.json")
    # Pflicht (Nutzer 2026-12-03): der fruehere Default war das g1-Fenster; die A1-Kette von g2-b01s1 lief
    # ohne die Angabe 41 min auf dem falschen Fenster, ohne Fehlermeldung.
    ap.add_argument("--train-list", required=True,
                    help="Trainingsliste des Checkpoints (Fenster minus Val, wie fuer den Monolithen)")
    ap.add_argument("--val-list", required=True,
                    help="Val-Liste, bisher der feste Tessa-Val-Satz data/window_entity_g1_k12_val.txt")
    ap.add_argument("--feature-batch", type=int, default=4096)
    ap.add_argument("--dump-dir", default=None)
    ap.add_argument("--save-checkpoint", default=None,
                    help="A1 nachtrainiert (par.10.36): Checkpoint mit den Bloecken im Stand des "
                         "Fruehstopps je Block speichern (Rumpf und Hauptausgang unveraendert)")
    ap.add_argument("--save-version", default=None,
                    help="Feld 'version' des gespeicherten Checkpoints (Pflicht mit --save-checkpoint)")
    args = ap.parse_args()
    if args.save_checkpoint and not args.save_version:
        raise SystemExit("ABBRUCH: --save-checkpoint braucht --save-version")

    t0, c0 = time.monotonic(), time.process_time()
    print(f"== round_block_probe ({PREREG}) Start {datetime.now():%Y-%m-%d %H:%M:%S}", flush=True)
    import torch
    ckpt = torch.load(args.checkpoint, map_location="cpu")
    version = ckpt.get("version") or re.sub(r"^alphazero_|_(ep\d+|best|brierbest)$", "",
                                             Path(args.checkpoint).stem)
    man_path = Path(args.train_manifest) if args.train_manifest else find_train_manifest(version)
    # Umgebung VOR jedem Projekt-Import (neural_net liest MOSAIC_* beim Import)
    from checkpoint_val_eval import file_row_ranges, rel, resolve_env_and_recipe
    env_report, _, _, manifest = resolve_env_and_recipe(
        SimpleNamespace(train_manifest=str(man_path), margin_fields=True))
    st = recipe_settings(args.recipe, args.recipe_class, manifest)
    seed = int(args.seed if args.seed is not None else (st["train_seed"] or 0))

    import corpus_dataset
    from config import BATCH_SIZE, DATA_DIR, MARGIN_UTILITY_K, VALUE_WEIGHT
    from round_seam_metric import bootstrap_index
    from runtime_block import laufzeit_block

    if args.threads:
        torch.set_num_threads(args.threads)
    device = torch.device(args.device or ("cuda" if torch.cuda.is_available() else "cpu"))
    value_weight = float(VALUE_WEIGHT if st["value_weight"] is None else st["value_weight"])
    print(f"   Checkpoint {rel(args.checkpoint)}, Manifest {rel(man_path)}, Seed {seed}, Geraet "
          f"{device.type}, Threads {torch.get_num_threads()}, lambda {st['value_target_lambda_by_round']}, "
          f"q {st['margin_value_subsample_q']}, lr {st['lr']}, T_max {st['lr_t_max']}, "
          f"value_weight {value_weight}, Batch {BATCH_SIZE}", flush=True)

    model, load_report = build_probe_model(ckpt, seed)
    model.to(device)
    print(f"   Modell: {load_report['params_trainable']:,} Blockparameter trainierbar, "
          f"{load_report['params_frozen']:,} eingefroren", flush=True)

    # ---- Trainingsdaten ----
    t_data = time.monotonic()
    val_files = _files_in_data(args.val_list, DATA_DIR)
    train_files = _files_in_data(args.train_list, DATA_DIR)
    overlap = set(map(os.path.basename, val_files)) & set(map(os.path.basename, train_files))
    if overlap:
        raise SystemExit(f"ABBRUCH: {len(overlap)} Dateien in Trainings- UND Val-Liste")
    ds = corpus_dataset.MosaicDataset(str(DATA_DIR), files=train_files,
                                      value_target_variant=st["value_target_variant"], encoder="2d",
                                      conjunction_head=False, cache_file=st["cache_file"],
                                      moon_target_source=st["moon_target_source"])
    if getattr(ds, "margin_eff_final", None) is None:
        raise SystemExit("ABBRUCH: Trainings-Datensatz ohne margin_eff_final")
    root_q_frac = ds.prepare_margin_side_mix(st["value_target_lambda_by_round"])
    n_rows = len(ds)
    rounds = ds.rounds.view(-1).long()
    outcome = ds.wdl_outcome.view(-1).float()
    m_eff = ds.margin_eff_final.view(-1).float()
    vw = (ds.value_weights.view(-1).float() if ds.value_weights is not None
          else torch.ones(n_rows))
    cache_mask = ((rounds >= 1) & (rounds <= N_BLOCKS) & torch.isfinite(m_eff) & (outcome >= 0)
                  & (vw > 0))
    cache_rows = torch.nonzero(cache_mask).view(-1)
    print(f"   Trainings-Monolith {n_rows:,} Zeilen, Blockzeilen (R1-R4, gueltig, vw>0) "
          f"{cache_rows.numel():,}, root_q-Anteil {root_q_frac:.3f}", flush=True)
    tr = extract_features(model, ds, cache_rows, device, args.feature_batch, torch.float16, "train")
    round_mismatch_train = int((tr["round_flat"] != rounds[cache_rows]).sum())
    row_to_cache = torch.full((n_rows,), -1, dtype=torch.long)
    row_to_cache[cache_rows] = torch.arange(cache_rows.numel())
    cache = {"feats": tr["feats"], "row_to_cache": row_to_cache, "m_eff": m_eff[cache_rows],
             "m_now": ds.margin_now.view(-1).float()[cache_rows], "outcome": outcome[cache_rows],
             "rounds": rounds[cache_rows], "side_mix": ds.margin_side_mix[cache_rows]}

    # ---- Val ---- (Cache ueber den Fenster-Schluessel; fehlt er, Abbruch statt seriellem Neubau,
    # Bauform checkpoint_val_eval.py)
    wk = corpus_dataset.window_cache_key(str(DATA_DIR), val_files,
                                         value_target_variant=st["value_target_variant"],
                                         encoder="2d", conjunction_head=False,
                                         moon_target_source=st["moon_target_source"])
    if len(wk.files) != len(val_files):
        raise SystemExit("ABBRUCH: MOSAIC_DATA_EXCLUDE nimmt Val-Dateien heraus")
    val_cache = Path(DATA_DIR) / f".cache_{wk.key}.h5"
    if not val_cache.exists():
        raise SystemExit(f"ABBRUCH: Val-Cache {rel(val_cache)} fehlt (Umgebung/Rezept weichen ab?)")
    dsv = corpus_dataset.MosaicDataset(str(DATA_DIR), files=val_files,
                                       value_target_variant=st["value_target_variant"], encoder="2d",
                                       conjunction_head=False,
                                       moon_target_source=st["moon_target_source"])
    if getattr(dsv, "margin_eff_final", None) is None:
        raise SystemExit("ABBRUCH: Val-Datensatz ohne margin_eff_final")
    ranges, align_report = file_row_ranges(
        val_files, dsv, {"value_target_variant": st["value_target_variant"], "encoder": "2d"}, DATA_DIR)
    file_names = [n for n, _, _ in ranges]
    sorted_names = sorted(file_names)
    pos_of = {n: i for i, n in enumerate(sorted_names)}
    nv = len(dsv)
    file_index = np.empty(nv, dtype=np.int32)
    for j, (_, a, b) in enumerate(ranges):
        file_index[a:b] = j
    file_pos = np.array([pos_of[n] for n in file_names], dtype=np.int64)[file_index]
    fold_of_file = file_halves(sorted_names, HALVES_SEED)
    fold = fold_of_file[file_pos]
    vrounds = dsv.rounds.view(-1).long().numpy()
    voutcome = dsv.wdl_outcome.view(-1).float().numpy().astype(np.float64)
    vm_eff = dsv.margin_eff_final.view(-1).double().numpy()
    vvw = (dsv.value_weights.view(-1).float().numpy() if dsv.value_weights is not None
           else np.ones(nv, dtype=np.float32))
    mask_vw = (voutcome >= 0) & (vvw > 0)
    base = mask_vw & np.isfinite(vm_eff)
    in_blocks = (vrounds >= 1) & (vrounds <= N_BLOCKS)
    all_rows_v = torch.arange(nv)
    va = extract_features(model, dsv, all_rows_v, device, args.feature_batch, torch.float32, "val")
    round_mismatch_val = int((va["round_flat"].numpy() != vrounds).sum())
    # Harte Kontrolle: die Blockwerte aus den gespeicherten Spalten muessen die Netzausgaenge treffen
    # (Toleranz fuer float16-Features im Training). Vorher nur berichtet; bei g1-b57/b58 stand 0,157 im
    # Artefakt, ohne dass der Lauf abbrach (Befund 2026-12-02).
    for lbl, dev, tol in (("train", tr["block_recompute_max_abs_dev"], 1e-3),
                          ("val", va["block_recompute_max_abs_dev"], 1e-4)):
        if dev > tol:
            raise SystemExit(f"ABBRUCH: Block-Nachrechnung ({lbl}) weicht um {dev:.3g} vom Netzausgang ab "
                             f"(Toleranz {tol}); gespeicherte Flachspalten unvollstaendig?")
    val = {"feats": va["feats"], "cols": va["cols"], "rounds_t": dsv.rounds.view(-1).long(),
           "rounds": vrounds, "outcome": voutcome, "p_main": va["p_main"].numpy().astype(np.float64),
           "eu_main": va["eu_main"].numpy().astype(np.float64)}
    sel_rows = np.flatnonzero(base & in_blocks & (fold == SELECTION_FOLD))
    chk_rows = np.flatnonzero(base & in_blocks & (fold == CHECK_FOLD))
    data_s = time.monotonic() - t_data
    print(f"   Val {nv:,} Zeilen in {len(file_names)} Dateien; Grundmenge R1-R4: Auswahl "
          f"{sel_rows.size:,} Zeilen ({int((fold_of_file == 0).sum())} Dateien), Pruefung "
          f"{chk_rows.size:,} ({int((fold_of_file == 1).sum())} Dateien); Datenaufbau {data_s:.0f} s",
          flush=True)

    # ---- Training der Bloecke ----
    params = block_parameters(model)
    optimizer = torch.optim.Adam(params, lr=st["lr"])
    scheduler = torch.optim.lr_scheduler.CosineAnnealingLR(optimizer, T_max=st["lr_t_max"])
    gen = torch.Generator().manual_seed(seed)
    tracker = BestBlockTracker()
    frozen_before = {n: p.detach().cpu().clone() for n, p in model.named_parameters()
                     if not n.startswith(BLOCK_PREFIX)}
    q = st["margin_value_subsample_q"]
    history = []
    n_train_games = None
    for epoch in range(args.epochs):
        if q < 1.0:
            frac = ds.set_value_subsample_epoch(q, epoch, seed)
            sub = ds.value_subsample_w.view(-1).float()
            n_train_games = int(ds.game_index[-1]) + 1
        else:
            frac, sub = 1.0, torch.ones(n_rows)
        rw_cache = vw[cache_rows] * sub[cache_rows]
        lr_now = optimizer.param_groups[0]["lr"]
        print(f"== Epoche {epoch + 1}/{args.epochs}: lr {lr_now:.3e}, Stichprobe {frac * 100:.2f}% "
              f"der Zeilen, Blockzeilen mit Gewicht {int((rw_cache > 0).sum()):,}", flush=True)
        stats = train_blocks_epoch(model, optimizer, cache, rw_cache, n_rows, BATCH_SIZE, gen, device,
                                   value_weight, log_every=2000, label=f"ep{epoch + 1}")
        scheduler.step()
        blk, main_b = selection_briers(model, val, sel_rows, device)
        tracker.update(epoch + 1, blk, model.margin_round_heads)
        history.append({"epoch": epoch + 1, "lr": lr_now, "subsample_frac": frac, **stats,
                        "selection_brier_block": blk, "selection_brier_main": main_b})
        print(f"   Auswahl-Brier je Block R1-R4: " + " ".join(f"{x:.5f}" for x in blk)
              + " | Hauptausgang " + " ".join(f"{x:.5f}" for x in main_b)
              + f" | {stats['seconds']:.0f} s", flush=True)
    frozen_unchanged = all(torch.equal(frozen_before[n], p.detach().cpu())
                           for n, p in model.named_parameters() if not n.startswith(BLOCK_PREFIX))
    if not frozen_unchanged:
        raise SystemExit("ABBRUCH: eingefrorene Parameter haben sich veraendert")

    # ---- Bericht auf der Pruefhaelfte ----
    chk_files = np.flatnonzero(fold_of_file == CHECK_FOLD)
    chk_pos_of = {int(p): i for i, p in enumerate(chk_files)}
    idx = bootstrap_index(chk_files.size, BOOTSTRAP_DRAWS, BOOTSTRAP_SEED)
    variants = {}
    block_rows_all = np.flatnonzero(in_blocks)
    for vname in ("ohne_fruehstopp", "fruehstopp_je_block"):
        if vname == "fruehstopp_je_block":
            tracker.load_into(model.margin_round_heads)
            if args.save_checkpoint:
                save_posttrained_checkpoint(ckpt, model, args, tracker, seed)
        vp_all, veu_all = val_block_values(model, val, block_rows_all, device)
        vp_full = np.full(nv, np.nan)
        veu_full = np.full(nv, np.nan)
        vp_full[block_rows_all] = vp_all
        veu_full[block_rows_all] = veu_all
        rows = {"round": vrounds[chk_rows], "outcome": voutcome[chk_rows], "m_eff": vm_eff[chk_rows],
                "file_pos": np.array([chk_pos_of[int(p)] for p in file_pos[chk_rows]], dtype=np.int64),
                "p_block": vp_full[chk_rows], "eu_block": veu_full[chk_rows] - 0.5,
                "p_main": val["p_main"][chk_rows], "eu_main": val["eu_main"][chk_rows] - 0.5}
        variants[vname] = check_half_metrics(rows, chk_files.size, idx, MARGIN_UTILITY_K)
        if vname == "fruehstopp_je_block":
            variants[vname]["_epoch_per_block"] = {f"R{i + 1}": e for i, e in enumerate(tracker.epoch)}
        for r, m in variants[vname].items():
            if r.startswith("_"):
                continue
            d = m["block_minus_main"]
            print(f"   [{vname}] {r}: Brier Block {m['block']['brier']:.5f} Haupt {m['main']['brier']:.5f} "
                  f"diff {d['brier']['diff']:+.5f} {d['brier']['ci95']}; U-Brier diff "
                  f"{d['u_brier']['diff']:+.5f}; Steigung Block {m['block']['eu_slope']:.3f} Haupt "
                  f"{m['main']['eu_slope']:.3f}", flush=True)
        if args.dump_dir:
            Path(args.dump_dir).mkdir(parents=True, exist_ok=True)
            leaf_eu = np.where(in_blocks, veu_full, val["eu_main"])
            leaf_p = np.where(in_blocks, vp_full, val["p_main"])
            np.savez_compressed(
                Path(args.dump_dir) / f"{Path(args.checkpoint).stem}_probe_{vname}.npz",
                round=vrounds.astype(np.int64), outcome=voutcome.astype(np.float32),
                mask_vw=mask_vw.astype(np.float32), file_index=file_index,
                file_names=np.array(file_names), margin_eff_final=vm_eff.astype(np.float32),
                margin_now=dsv.margin_now.view(-1).float().numpy(),
                value_eu=leaf_eu.astype(np.float32), value_p=leaf_p.astype(np.float32),
                value_eu_main=val["eu_main"].astype(np.float32),
                value_p_main=val["p_main"].astype(np.float32),
                value_eu_block=veu_full.astype(np.float32), value_p_block=vp_full.astype(np.float32),
                value_head_variant=np.array("margin"), margin_target=np.array(
                    "rest" if bool(int(model.margin_residual.item())) else "end"))

    wall = time.monotonic() - t0
    out = {
        "tool": "tools/probes/round_block_probe.py",
        "prereg": PREREG,
        "created": datetime.now().isoformat(timespec="seconds"),
        "checkpoint": rel(args.checkpoint),
        "train_manifest": rel(man_path),
        "val_cache": rel(val_cache),
        "recipe": {"path": args.recipe, "class": args.recipe_class, **st},
        "seed": seed,
        "epochs": args.epochs,
        "device": device.type,
        "value_weight": value_weight,
        "batch_size": BATCH_SIZE,
        "env": env_report,
        "load_report": load_report,
        "n": {"train_rows": n_rows, "train_block_rows": int(cache_rows.numel()),
              "train_games_reconstructed": n_train_games,
              "val_rows": nv, "val_files": len(file_names),
              "selection_files": int((fold_of_file == SELECTION_FOLD).sum()),
              "check_files": int(chk_files.size),
              "selection_rows_r1_4": int(sel_rows.size), "check_rows_r1_4": int(chk_rows.size),
              "check_rows_per_round": {f"R{r}": int((vrounds[chk_rows] == r).sum())
                                       for r in range(1, N_BLOCKS + 1)}},
        "grundmenge": "Pruefhaelfte des Tessa-Val-Satzes (data/window_entity_g1_k12_val.txt, 75 von 150 "
                      "Dateien, Zuordnung per Seed 20261201 wie par.4l), Zeilen mit wdl_outcome >= 0 UND "
                      "value_weights > 0 (M* endlich), je Runde R1-R4; Block und Hauptausgang auf "
                      "DENSELBEN Zeilen desselben Checkpoints (gepaart)",
        "einheit": {"brier": "quadratischer Fehler von V_P gegen den Ausgang (0/1) je Zustand",
                    "u_brier": "quadratischer Nutzenfehler (E[u] - u_real)^2 je Zustand, u in (-0,5, 0,5)",
                    "eu_slope": "OLS u_real auf E[u], dimensionslos (1 = kalibriert, < 1 = zu scharf)",
                    "n": "Zustaende (Zeilen) je Runde"},
        "definitions": {
            "u": f"u(x) = 1/(1+exp(-{MARGIN_UTILITY_K} x)) - 0,5, u_real = u(M*)",
            "block": "Block der Zeilen-Runde (Runde aus dem Datensatz), V_P/V_EU ueber "
                     "model.margin_round_values",
            "main": "Hauptausgang desselben Checkpoints (value_p_main/value_eu_main des Netzes)",
            "block_minus_main": "Block minus Hauptausgang; sig_neg = CI ganz unter 0 (bei Brier/U-Brier "
                                "Block besser), sig_pos = CI ganz ueber 0 (bei slope: Block flacher)",
            "ci95": "Perzentil-Bootstrap, Block = Val-Datei der Pruefhaelfte, 1000 Ziehungen, Seed 20261201",
            "halves": "sortierte Val-Dateinamen, default_rng(20261201).permutation, perm[F//2:] = "
                      "Pruefhaelfte (1), Rest = Auswahlhaelfte (0)",
            "features": "Rumpf eingefroren im eval-Modus, shared einmal gerechnet (Training float16, "
                        "Val float32)"},
        "checks": {"frozen_parameters_unchanged": frozen_unchanged,
                   "round_flat_vs_dataset_mismatch_train": round_mismatch_train,
                   "round_flat_vs_dataset_mismatch_val": round_mismatch_val,
                   "block_recompute_max_abs_dev_train_fp16": tr["block_recompute_max_abs_dev"],
                   "block_recompute_max_abs_dev_val": va["block_recompute_max_abs_dev"],
                   "val_alignment": align_report},
        "history_selection_half": history,
        "best_epoch_per_block": {f"R{i + 1}": e for i, e in enumerate(tracker.epoch)},
        "result_check_half": variants,
        "laufzeit": {**laufzeit_block(t0, cpu_start=c0, threads=torch.get_num_threads(),
                                      n_games=n_train_games),
                     "daten_und_features_s": round(data_s, 1),
                     "feature_s": {"train": tr["seconds"], "val": va["seconds"]},
                     "s_je_partie_einheit": "Wanduhr / rekonstruierte Trainingspartien (eine Epoche "
                                            "sieht jede Partie einmal)"},
    }
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    tmp = Path(str(args.out) + ".tmp")
    tmp.write_text(json.dumps(out, indent=1, ensure_ascii=False, default=float) + "\n", encoding="utf-8")
    tmp.replace(args.out)
    print(f"Artefakt: {args.out} ({wall:.0f} s)", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
