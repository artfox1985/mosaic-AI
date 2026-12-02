# -*- coding: utf-8 -*-
"""tools/probes/booked_paired_ubrier.py -- gepaarter Offline-Vergleich des Wertkopfs, gebuchte
gegen ungebuchte A1-Netze, je Runde (evaluations/PREREG_entity_search_generations.md par.6c,
"Testfassung geaendert": U-Brier je Runde des gebuchten Netzes in keiner Runde signifikant
schlechter als lam03a1, Datei-Bootstrap).

WAS: je Checkpoint (A1 nachtrainiert, Bloecke schon im Checkpoint) ein reiner Auswertungslauf
auf der Pruefhaelfte des Tessa-Val-Satzes, Zuordnung und Grundmenge wie
tools/probes/round_block_probe.py (sortierte Val-Dateinamen, default_rng(20261201).permutation,
perm[F//2:] = Pruefhaelfte; Zeilen mit wdl_outcome >= 0, value_weights > 0, M* endlich). Je
Datei und Runde (R1-R5) werden Zeilenzahl, Summe der quadrierten Nutzenfehler und Summe der
quadrierten Brier-Fehler geschrieben; der Vergleich paart je VAL-DATEI (die beiden Netzfamilien
lesen verschiedene Caches, Breite 888 gegen 890, die Zeilenreihenfolge ist nicht nachweislich
gleich).

E[u] = die Groesse, die die Suche liest: Ausgang `value_eu` des Netzes im A1-Modus "leaf"
(`Mosaic2DNet.margin_leaf_logits`: Block der Runde in R1-R4, Hauptausgang in R5) minus 0,5,
also Summe p_k u(m_now + k) mit m_now aus `margin_now_from_flat` auf dem VOLLEN Flachvektor
(beim gebuchten Netz inklusive der beiden Buchungsspalten). u_real = u(M*), M* =
margin_eff_final, u(x) = sigmoid(K x) - 0,5 (round_seam_metric.utility).

EICHPUNKT (Nebenrechnung "replica"): round_block_probe.py rechnet die Blockwerte ueber
`flat_from_columns` aus nur drei Flachspalten (Runde, Ego-, Gegnerpunkte); die
Buchungsspalten sind dort Null. Fuer die ungebuchten Netze ist das identisch zur Suche, fuer
die gebuchten NICHT (die A1-Artefakte g1-b57/b58 tragen
`block_recompute_max_abs_dev_val` ~0,13-0,16 statt 0). Die Replica reproduziert die
A1-Punktwerte und ist nur der Abgleich des Aufbaus, nicht die Abnahmegroesse.

Aufruf (GPU, exklusiv wie jede netzgestuetzte Sonde; startet je Checkpoint einen
Unterprozess, weil die Umgebung MOSAIC_MARGIN_NOW_BOOKED beim Import gelesen wird):
    python -X utf8 -u tools/probes/booked_paired_ubrier.py \\
        --out evaluations/artifacts/booked_paired_ubrier.json
"""
from __future__ import annotations

import argparse
import glob
import json
import os
import subprocess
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
sys.path.insert(0, str(_ROOT / "tools" / "probes"))

PREREG = "PREREG_entity_search_generations.md par.6c, Testfassung geaendert"
SEED = 20261201
DRAWS = 1000
ROUNDS = (1, 2, 3, 4, 5)
CHECK_FOLD = 1

# Paare: gleicher Trainings-Seed, gleiches Rezept bis auf die Buchung
# (docs/generation_naming.md, letzter Abschnitt; Basis-Manifeste der A1-Basen).
SIDES = {
    "g1-b53": {"family": "unbooked", "manifest": "models/manifest_train_g1-b49_20261202_061411.json",
               "recipe": "models/entity_margin_lamvar.recipe.json", "recipe_class": "lam03"},
    "g1-b54": {"family": "unbooked", "manifest": "models/manifest_train_g1-b50_20261202_063944.json",
               "recipe": "models/entity_margin_lamvar.recipe.json", "recipe_class": "lam03"},
    "g1-b57": {"family": "booked", "manifest": "models/manifest_train_g1-b55_20261202_172433.json",
               "recipe": "models/entity_margin_booked.recipe.json", "recipe_class": "lam03booked"},
    "g1-b58": {"family": "booked", "manifest": "models/manifest_train_g1-b56_20261202_200115.json",
               "recipe": "models/entity_margin_booked.recipe.json", "recipe_class": "lam03booked"},
}
PAIRS = [("seed1", "g1-b53", "g1-b57"), ("seed2", "g1-b54", "g1-b58")]
CALIBRATION = {"g1-b53": "evaluations/artifacts/round_block_posttrain_lam03_s1.json",
               "g1-b54": "evaluations/artifacts/round_block_posttrain_lam03_s2.json",
               "g1-b57": "evaluations/artifacts/round_block_posttrain_g1-b57.json",
               "g1-b58": "evaluations/artifacts/round_block_posttrain_g1-b58.json"}


# ---------------------------------------------------------------------------
# Teil 1: ein Checkpoint (Unterprozess)
# ---------------------------------------------------------------------------

def eval_one(version: str, part_out: str, device_name: str | None, batch_size: int) -> int:
    t0, c0 = time.monotonic(), time.process_time()
    spec = SIDES[version]
    from checkpoint_val_eval import file_row_ranges, resolve_env_and_recipe
    env_report, _, _, manifest = resolve_env_and_recipe(
        SimpleNamespace(train_manifest=str(_ROOT / spec["manifest"]), margin_fields=True))
    from round_block_probe import (_files_in_data, file_halves, flat_from_columns, recipe_settings,
                                   N_BLOCKS)
    st = recipe_settings(str(_ROOT / spec["recipe"]), spec["recipe_class"], manifest)
    import torch
    import corpus_dataset
    from config import DATA_DIR, MARGIN_UTILITY_K
    from neural_net import build_model_from_checkpoint, named_outputs, unpack_planes_batch
    from round_seam_metric import utility

    device = torch.device(device_name or ("cuda" if torch.cuda.is_available() else "cpu"))
    ckpt_path = _ROOT / "models" / f"alphazero_{version}.pth"
    ckpt = torch.load(ckpt_path, map_location="cpu", weights_only=False)
    meta = ckpt.get("round_block_posttrain") or {}
    state = ckpt["model_state"]
    model, _ = build_model_from_checkpoint(ckpt, model_overrides={"margin_round_blocks": "leaf"})
    own = model.state_dict()
    missing = sorted(k for k in own if k not in state)
    unexpected = sorted(k for k in state if k not in own)
    if missing or unexpected:
        raise SystemExit(f"ABBRUCH: Checkpoint deckt das Modell nicht genau ab: fehlend {missing[:5]}, "
                         f"ueberzaehlig {unexpected[:5]}")
    model.to(device).eval()
    print(f"   [{version}] Breite {model.input_size}, Seed {st['train_seed']}, Geraet {device.type}, "
          f"Bloecke-Fruehstopp {meta.get('best_epoch_per_block')}", flush=True)

    val_files = _files_in_data(str(_ROOT / "data/window_entity_g1_k12_val.txt"), DATA_DIR)
    wk = corpus_dataset.window_cache_key(str(DATA_DIR), val_files,
                                         value_target_variant=st["value_target_variant"],
                                         encoder="2d", conjunction_head=False,
                                         moon_target_source=st["moon_target_source"])
    val_cache = Path(DATA_DIR) / f".cache_{wk.key}.h5"
    if len(wk.files) != len(val_files) or not val_cache.exists():
        raise SystemExit(f"ABBRUCH: Val-Cache {val_cache.name} fehlt oder Dateien ausgeschlossen")
    dsv = corpus_dataset.MosaicDataset(str(DATA_DIR), files=val_files,
                                       value_target_variant=st["value_target_variant"], encoder="2d",
                                       conjunction_head=False,
                                       moon_target_source=st["moon_target_source"])
    ranges, align_report = file_row_ranges(
        val_files, dsv, {"value_target_variant": st["value_target_variant"], "encoder": "2d"}, DATA_DIR)
    names = [n for n, _, _ in ranges]
    sorted_names = sorted(names)
    pos_of = {n: i for i, n in enumerate(sorted_names)}
    nv = len(dsv)
    file_pos = np.empty(nv, dtype=np.int64)
    for n, a, b in ranges:
        file_pos[a:b] = pos_of[n]
    fold_of_file = file_halves(sorted_names, SEED)
    chk_files = np.flatnonzero(fold_of_file == CHECK_FOLD)
    chk_pos_of = {int(p): i for i, p in enumerate(chk_files)}

    vrounds = dsv.rounds.view(-1).long().numpy()
    vout = dsv.wdl_outcome.view(-1).float().numpy().astype(np.float64)
    vm_eff = dsv.margin_eff_final.view(-1).double().numpy()
    vm_now = dsv.margin_now.view(-1).double().numpy()
    vvw = (dsv.value_weights.view(-1).float().numpy() if dsv.value_weights is not None
           else np.ones(nv, dtype=np.float32))
    base = (vout >= 0) & (vvw > 0) & np.isfinite(vm_eff) & (fold_of_file[file_pos] == CHECK_FOLD)
    rows = np.flatnonzero(base & (vrounds >= 1) & (vrounds <= max(ROUNDS)))

    p_leaf = np.empty(rows.size)
    eu_leaf = np.empty(rows.size)
    p_rep = np.full(rows.size, np.nan)
    eu_rep = np.full(rows.size, np.nan)
    m_now_flat = np.empty(rows.size)
    round_flat = np.empty(rows.size, dtype=np.int64)
    t_f = time.monotonic()
    n_b = (rows.size + batch_size - 1) // batch_size
    with torch.no_grad():
        for bi, a in enumerate(range(0, rows.size, batch_size)):
            idx = torch.as_tensor(rows[a:a + batch_size], dtype=torch.long)
            batch = dsv.get_batch(idx)
            planes, states = batch[0], batch[1]
            if dsv.bitpacked:
                planes = unpack_planes_batch(planes)
            planes = planes.to(device).float()
            states = states.to(device).float()
            heads = named_outputs(model, model(planes, states))
            j = slice(a, a + idx.numel())
            p_leaf[j] = heads["value_p"].double().view(-1).cpu().numpy()
            eu_leaf[j] = heads["value_eu"].double().view(-1).cpu().numpy() - 0.5
            m_now_flat[j] = model.margin_now_from_flat(states).double().view(-1).cpu().numpy()
            round_flat[j] = model.round_from_flat(states).long().view(-1).cpu().numpy()
            # Replica der A1-Sonde: Blockwerte aus nur drei Flachspalten (round_block_probe.py)
            cols = states[:, [i for i in _flat_cols()]]
            vp_c, veu_c = model.margin_round_values(heads["margin_round_logits"].float(),
                                                    flat_from_columns(cols, model.input_size))
            rr = torch.as_tensor(vrounds[rows[a:a + batch_size]], device=device)
            inb = (rr >= 1) & (rr <= N_BLOCKS)
            pick = (rr - 1).clamp(0, N_BLOCKS - 1).view(-1, 1)
            vpr = vp_c.gather(1, pick).view(-1).double()
            veur = veu_c.gather(1, pick).view(-1).double() - 0.5
            p_rep[j] = torch.where(inb, vpr, torch.full_like(vpr, float("nan"))).cpu().numpy()
            eu_rep[j] = torch.where(inb, veur, torch.full_like(veur, float("nan"))).cpu().numpy()
            if (bi + 1) % 10 == 0 or bi + 1 == n_b:
                print(f"   [{version}] {min(a + batch_size, rows.size):,}/{rows.size:,} Zeilen, "
                      f"{time.monotonic() - t_f:.0f} s", flush=True)

    rr = vrounds[rows]
    fp = np.array([chk_pos_of[int(p)] for p in file_pos[rows]], dtype=np.int64)
    u_real = utility(vm_eff[rows], MARGIN_UTILITY_K)
    y = vout[rows]
    nf = chk_files.size
    per_round = {}
    for r in ROUNDS:
        s = rr == r
        f = fp[s]
        rec = {"n": np.bincount(f, minlength=nf).astype(np.int64).tolist(),
               "sq_u": np.bincount(f, weights=(eu_leaf[s] - u_real[s]) ** 2, minlength=nf).tolist(),
               "sq_b": np.bincount(f, weights=(p_leaf[s] - y[s]) ** 2, minlength=nf).tolist(),
               "sum_m_eff": np.bincount(f, weights=vm_eff[rows][s], minlength=nf).tolist(),
               "sum_outcome": np.bincount(f, weights=y[s], minlength=nf).tolist()}
        if r <= N_BLOCKS:
            rec["sq_u_replica"] = np.bincount(f, weights=(eu_rep[s] - u_real[s]) ** 2, minlength=nf).tolist()
            rec["sq_b_replica"] = np.bincount(f, weights=(p_rep[s] - y[s]) ** 2, minlength=nf).tolist()
        per_round[f"R{r}"] = rec
    m_now_dev = np.abs(m_now_flat - vm_now[rows])
    part = {
        "version": version, "family": spec["family"], "checkpoint": f"models/alphazero_{version}.pth",
        "posttrain_meta": meta, "train_manifest": spec["manifest"],
        "recipe": {"path": spec["recipe"], "class": spec["recipe_class"], **st},
        "input_size": int(model.input_size), "val_cache": f"data/{val_cache.name}", "env": env_report,
        "check_files": [sorted_names[int(p)] for p in chk_files],
        "per_round": per_round,
        "checks": {"val_alignment": align_report,
                   "m_now_flat_vs_dataset_max_abs_dev": float(m_now_dev.max()),
                   "m_now_flat_vs_dataset_rows_dev": int((m_now_dev > 0).sum()),
                   "round_flat_vs_dataset_mismatch": int((round_flat != rr).sum()),
                   "leaf_vs_replica_eu_max_abs_dev_r1_4": float(np.nanmax(np.abs(eu_leaf - eu_rep))),
                   "m_now_booked_minus_displayed_note": "beim gebuchten Netz ist m_now der Datensatz-Stand "
                                                        "mit Buchung (corpus_dataset.margin_now_of_step)"},
        "laufzeit": {"wanduhr_s": round(time.monotonic() - t0, 1),
                     "cpu_s": round(time.process_time() - c0, 1),
                     "threads": torch.get_num_threads(), "device": device.type},
    }
    Path(part_out).parent.mkdir(parents=True, exist_ok=True)
    Path(part_out).write_text(json.dumps(part, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"   [{version}] Teil geschrieben ({time.monotonic() - t0:.0f} s)", flush=True)
    return 0


def _flat_cols():
    from round_block_probe import flat_columns
    return flat_columns()


# ---------------------------------------------------------------------------
# Teil 2: Paarung und Bootstrap
# ---------------------------------------------------------------------------

def ratio_draws(num, den, idx):
    s_num, s_den = num[idx].sum(axis=1), den[idx].sum(axis=1)
    return s_num / s_den


def ci95(d):
    lo, hi = np.percentile(d, [2.5, 97.5])
    return [float(lo), float(hi)]


def compare(parts: dict) -> dict:
    idx = np.random.default_rng(SEED).integers(0, 75, size=(DRAWS, 75))
    # Dateien und Zeilenzahlen je Datei und Runde muessen auf beiden Seiten gleich sein
    ref_files = parts["g1-b53"]["check_files"]
    if len(ref_files) != 75:
        raise SystemExit(f"ABBRUCH: {len(ref_files)} Pruefdateien statt 75")
    for v, p in parts.items():
        if p["check_files"] != ref_files:
            raise SystemExit(f"ABBRUCH: Pruefdateien von {v} weichen ab")
        for r in parts["g1-b53"]["per_round"]:
            for key in ("n", "sum_outcome"):
                if p["per_round"][r][key] != parts["g1-b53"]["per_round"][r][key]:
                    raise SystemExit(f"ABBRUCH: {key} je Datei in {r} weicht ab ({v} gegen g1-b53)")
            if not np.allclose(p["per_round"][r]["sum_m_eff"], parts["g1-b53"]["per_round"][r]["sum_m_eff"],
                               rtol=0, atol=1e-6):
                raise SystemExit(f"ABBRUCH: Summe M* je Datei in {r} weicht ab ({v} gegen g1-b53)")
    a = lambda v, r, k: np.asarray(parts[v]["per_round"][r][k], dtype=np.float64)
    out = {}
    for r in parts["g1-b53"]["per_round"]:
        n = a("g1-b53", r, "n")
        if n.sum() == 0:
            out[r] = {"n_rows": 0}
            continue
        res = {"n_rows": int(n.sum()), "n_files_with_rows": int((n > 0).sum())}
        for metric, key in (("u_brier", "sq_u"), ("brier", "sq_b")):
            m = {}
            sums = {}
            for label, unb, bkd in PAIRS:
                sq_u, sq_k = a(unb, r, key), a(bkd, r, key)
                sums[label] = (sq_u, sq_k)
                pu, pk = sq_u.sum() / n.sum(), sq_k.sum() / n.sum()
                du, dk = ratio_draws(sq_u, n, idx), ratio_draws(sq_k, n, idx)
                d = dk - du
                c = ci95(d)
                m[label] = {"unbooked": unb, "booked": bkd, "unbooked_value": float(pu),
                            "booked_value": float(pk), "diff_booked_minus_unbooked": float(pk - pu),
                            "ci95": c, "sig_worse": bool(c[0] > 0), "sig_better": bool(c[1] < 0)}
            su = sums["seed1"][0] + sums["seed2"][0]
            sk = sums["seed1"][1] + sums["seed2"][1]
            n2 = 2 * n
            pu, pk = su.sum() / n2.sum(), sk.sum() / n2.sum()
            d = ratio_draws(sk, n2, idx) - ratio_draws(su, n2, idx)
            c = ci95(d)
            m["pooled"] = {"unbooked_value": float(pu), "booked_value": float(pk),
                           "diff_booked_minus_unbooked": float(pk - pu), "ci95": c,
                           "sig_worse": bool(c[0] > 0), "sig_better": bool(c[1] < 0)}
            res[metric] = m
        out[r] = res
    return out


def calibration(parts: dict) -> dict:
    """Abgleich mit den A1-Artefakten: Replica (drei Flachspalten wie die Sonde) und Leaf."""
    cal = {}
    for v, path in CALIBRATION.items():
        art = json.load(open(_ROOT / path, encoding="utf-8"))
        blk = art["result_check_half"]["fruehstopp_je_block"]
        rows = {}
        for r in ("R1", "R2", "R3", "R4"):
            pr = parts[v]["per_round"][r]
            n = np.asarray(pr["n"], dtype=np.float64).sum()
            rows[r] = {"a1_n_rows": blk[r]["n_rows"], "n_rows": int(n),
                       "a1_u_brier": blk[r]["block"]["u_brier"],
                       "replica_u_brier": float(np.sum(pr["sq_u_replica"]) / n),
                       "leaf_u_brier": float(np.sum(pr["sq_u"]) / n),
                       "a1_brier": blk[r]["block"]["brier"],
                       "replica_brier": float(np.sum(pr["sq_b_replica"]) / n),
                       "leaf_brier": float(np.sum(pr["sq_b"]) / n)}
            rows[r]["replica_minus_a1_u_brier"] = rows[r]["replica_u_brier"] - rows[r]["a1_u_brier"]
            rows[r]["leaf_minus_a1_u_brier"] = rows[r]["leaf_u_brier"] - rows[r]["a1_u_brier"]
        cal[v] = {"artifact": path, "a1_block_recompute_max_abs_dev_val":
                  art["checks"]["block_recompute_max_abs_dev_val"], "rounds": rows}
    return cal


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--out", default="evaluations/artifacts/booked_paired_ubrier.json")
    ap.add_argument("--parts-dir", default="evaluations/artifacts/booked_paired_ubrier_parts")
    ap.add_argument("--device", default=None, choices=["cuda", "cpu"])
    ap.add_argument("--batch-size", type=int, default=4096)
    ap.add_argument("--eval-one", default=None, help="intern: ein Checkpoint (Version), schreibt --part-out")
    ap.add_argument("--part-out", default=None)
    ap.add_argument("--reuse-parts", action="store_true", help="vorhandene Teile nicht neu rechnen")
    args = ap.parse_args()
    if args.eval_one:
        return eval_one(args.eval_one, args.part_out, args.device, args.batch_size)

    t0, c0 = time.monotonic(), time.process_time()
    print(f"== booked_paired_ubrier ({PREREG}) Start {datetime.now():%Y-%m-%d %H:%M:%S}", flush=True)
    parts = {}
    part_seconds = {}
    for v in SIDES:
        pp = _ROOT / args.parts_dir / f"{v}.json"
        if not (args.reuse_parts and pp.exists()):
            cmd = [sys.executable, "-X", "utf8", "-u", __file__, "--eval-one", v, "--part-out", str(pp),
                   "--batch-size", str(args.batch_size)]
            if args.device:
                cmd += ["--device", args.device]
            env = {k: val for k, val in os.environ.items() if not k.startswith("MOSAIC_")}
            rc = subprocess.call(cmd, env=env, cwd=str(_ROOT))
            if rc != 0:
                raise SystemExit(f"ABBRUCH: Auswertung {v} mit Code {rc}")
        parts[v] = json.load(open(pp, encoding="utf-8"))
        part_seconds[v] = parts[v]["laufzeit"]
    result = compare(parts)
    cal = calibration(parts)
    for r, res in result.items():
        if not res.get("n_rows"):
            print(f"   {r}: keine Zeilen", flush=True)
            continue
        line = " | ".join(f"{k} {res['u_brier'][k]['diff_booked_minus_unbooked']:+.5f} "
                          f"[{res['u_brier'][k]['ci95'][0]:+.5f}, {res['u_brier'][k]['ci95'][1]:+.5f}]"
                          for k in ("seed1", "seed2", "pooled"))
        print(f"   {r} (n {res['n_rows']}): U-Brier gebucht minus ungebucht {line}", flush=True)
    any_worse = {r: [k for k in ("seed1", "seed2", "pooled") if res["u_brier"][k]["sig_worse"]]
                 for r, res in result.items() if res.get("n_rows")}
    from runtime_block import laufzeit_block
    out = {
        "tool": "tools/probes/booked_paired_ubrier.py", "prereg": PREREG,
        "created": datetime.now().isoformat(timespec="seconds"),
        "pairs": [{"label": l, "unbooked": u, "booked": b} for l, u, b in PAIRS],
        "sides": {v: {k: parts[v][k] for k in ("checkpoint", "family", "posttrain_meta", "train_manifest",
                                                 "recipe", "input_size", "val_cache", "env", "checks")}
                  for v in parts},
        "n": {r: res.get("n_rows", 0) for r, res in result.items()},
        "n_files": 75,
        "grundmenge": "Pruefhaelfte des Tessa-Val-Satzes (data/window_entity_g1_k12_val.txt, 75 von 150 "
                      "Dateien, Zuordnung per Seed 20261201 wie tools/probes/round_block_probe.py), Zeilen "
                      "mit wdl_outcome >= 0 UND value_weights > 0 (M* endlich), je Runde; beide Seiten "
                      "eines Paars auf denselben Dateien mit gleicher Zeilenzahl je Datei und Runde "
                      "(geprueft, ebenso Summe Ausgang und Summe M* je Datei und Runde)",
        "einheit": {"u_brier": "(E[u] - u_real)^2 je Zustand, Mittel ueber Zustaende der Runde; E[u] = "
                               "value_eu - 0,5 des Leaf-Ausgangs (Block der Runde in R1-R4, Hauptausgang "
                               "in R5), m_now aus dem vollen Flachvektor des jeweiligen Netzes",
                    "brier": "(value_p - Ausgang)^2 je Zustand, Ausgang 0/1",
                    "diff": "gebucht minus ungebucht; > 0 = gebucht schlechter",
                    "n": "Zustaende (Zeilen) je Runde, je Netz"},
        "definitions": {
            "u": "u(x) = 1/(1+exp(-K x)) - 0,5 (config.MARGIN_UTILITY_K), u_real = u(margin_eff_final)",
            "pairing": "je Val-Datei: Summe der Quadratfehler und Zeilenzahl je Datei und Runde",
            "pooled": "Summe/Summe ueber beide Seed-Paare (Zaehler und Nenner je Datei addiert)",
            "ci95": f"Perzentil-Bootstrap 2,5/97,5, Block = Val-Datei der Pruefhaelfte, {DRAWS} Ziehungen, "
                    f"Seed {SEED}, dieselben Ziehungen fuer alle Vergleiche",
            "sig_worse": "CI der Differenz ganz ueber 0",
            "replica": "Blockwerte wie round_block_probe.py (flat_from_columns, drei Flachspalten, "
                       "Buchungsspalten = 0); nur Eichpunkt"},
        "result": result,
        "significantly_worse": any_worse,
        "calibration_a1": cal,
        "laufzeit": {**laufzeit_block(t0, cpu_start=c0, threads=None, n_games=None,
                                      n_units=len(parts), unit="checkpoint"),
                     "teile": part_seconds,
                     "hinweis": "cpu_s des Hauptprozesses ohne Unterprozesse; die Teile tragen ihre eigene"},
    }
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    tmp = Path(str(args.out) + ".tmp")
    tmp.write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    tmp.replace(args.out)
    print(f"Artefakt: {args.out} ({time.monotonic() - t0:.0f} s)", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
