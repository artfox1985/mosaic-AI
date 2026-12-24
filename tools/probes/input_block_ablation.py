# -*- coding: utf-8 -*-
"""tools/probes/input_block_ablation.py -- Netz-Audit Teil (5), Wirkungs-Inventur der Eingangs-Abschnitte.

Definition: PREREG_entity_search_generations.md, Abschnitt "Pruefkanaele", Punkt (5). Diagnose ohne Verdikt.
Je Abschnitt des Flachvektors (Zuordnung aus dem Artefakt von `input_range_survey.py`, gleiche Breite):
  * Gewicht: Spaltennorm der ersten Schicht des Flach-Zweigs mal Std des Eingangs, Wurzel der Quadratsumme je Abschnitt;
  * Ablation: der Abschnitt steht im gelernten Pfad (Rumpf und Flach-Zweig, `rescale_inputs`) auf seinem Mittelwert ueber
    die Val-Zeilen. m_now und Runde liest der Wertkopf weiter aus dem ROHEN Vektor, die Bauform bleibt also ganz.
Gemessen wird abladiert minus unveraendert: U-Brier (E[u] gegen die realisierte Utility), P-Brier (P(Sieg) gegen Ausgang)
und Policy-Kreuzentropie. Grundmenge: Zeilen des g4-Val-Satzes; Wert: Ausgang bekannt und Wertgewicht > 0; Policy: pol_w > 0.
Einheit je Zustand, KI 95 % aus 1.000 Datei-Ziehungen (gepaart, dieselben Ziehungen je Abschnitt).
Ablation ohne Nachtraining misst, was das FERTIGE Netz nutzt, nicht, was ein ohne den Abschnitt trainiertes verloere.

    python -X utf8 -u tools/probes/input_block_ablation.py --net g4-b01s1
"""
from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path
from types import SimpleNamespace

import numpy as np

_ROOT = Path(__file__).resolve().parents[2]
for _p in (_ROOT, _ROOT / "tools", _ROOT / "engine" / "py", _ROOT / "tools" / "probes"):
    sys.path.insert(0, str(_p))

DRAWS, BOOT_SEED = 1000, 20261224


def paired_ci(diff_sum: np.ndarray, weight_sum: np.ndarray, idx: np.ndarray) -> tuple[float, list]:
    """Mittel und KI 95 % einer gepaarten Differenz aus Summen je Datei."""
    draws = diff_sum[idx].sum(axis=1) / weight_sum[idx].sum(axis=1)
    return float(diff_sum.sum() / weight_sum.sum()), [float(x) for x in np.percentile(draws, [2.5, 97.5])]


def section_columns(survey: dict, width: int) -> dict:
    """Abschnitt -> Spaltenindizes; jede Spalte genau einmal, sonst Abbruch."""
    cols: dict[str, list[int]] = {}
    for c in survey["flach_spalten"]:
        cols.setdefault(c["abschnitt"], []).append(int(c["index"]))
    if sorted(i for v in cols.values() for i in v) != list(range(width)):
        raise SystemExit(f"ABBRUCH: Inventur deckt die Breite {width} nicht genau ab")
    return cols


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--net", required=True, help="Eintrag aus value_residual_report.NETS")
    ap.add_argument("--survey", default="evaluations/artifacts/input_range_survey_g4.json")
    ap.add_argument("--val-list", default="data/window_entity_g4_val.txt")
    ap.add_argument("--batch-size", type=int, default=4096)
    ap.add_argument("--device", default="cuda", choices=["cuda", "cpu"])
    ap.add_argument("--out", default=None)
    args = ap.parse_args()
    t0, c0 = time.monotonic(), time.process_time()

    from value_residual_report import NETS, resolve_manifest
    spec = NETS[args.net]
    manifest_path = resolve_manifest(spec["manifest"])
    from checkpoint_val_eval import file_row_ranges, resolve_env_and_recipe
    _, _, _, manifest = resolve_env_and_recipe(
        SimpleNamespace(train_manifest=str(_ROOT / manifest_path), margin_fields=True))
    from round_block_probe import _files_in_data, recipe_settings
    st = recipe_settings(str(_ROOT / spec["recipe"]), spec["recipe_class"], manifest)
    import torch
    import corpus_dataset
    from config import DATA_DIR, MARGIN_UTILITY_K
    from neural_net import build_model_from_checkpoint, named_outputs, unpack_masks_batch, unpack_planes_batch
    from round_seam_metric import utility
    from runtime_block import laufzeit_block

    device = torch.device(args.device)
    ckpt_rel = spec.get("checkpoint", f"models/alphazero_{args.net}.pth")
    ckpt = torch.load(_ROOT / ckpt_rel, map_location="cpu", weights_only=False)
    model, _ = build_model_from_checkpoint(ckpt, model_overrides={"margin_round_blocks": "leaf"})
    if set(model.state_dict()) != set(ckpt["model_state"]):
        raise SystemExit("ABBRUCH: Checkpoint deckt das Modell nicht genau ab")
    model.to(device).eval()
    width = int(model.input_size)

    ds_args = dict(value_target_variant=st["value_target_variant"], encoder="2d")
    val_files = _files_in_data(str(_ROOT / args.val_list), DATA_DIR)
    key = corpus_dataset.window_cache_key(str(DATA_DIR), val_files, **ds_args)
    if len(key.files) != len(val_files) or not (Path(DATA_DIR) / f".cache_{key.key}.h5").exists():
        raise SystemExit("ABBRUCH: Val-Cache fehlt oder Dateien ausgeschlossen; kein Neubau")
    ds = corpus_dataset.MosaicDataset(str(DATA_DIR), files=val_files, **ds_args)
    n = len(ds)
    ranges, _ = file_row_ranges(val_files, ds, ds_args, DATA_DIR)
    file_of = np.empty(n, dtype=np.int64)
    for j, (_, a, b) in enumerate(ranges):
        file_of[a:b] = j

    outcome = ds.wdl_outcome.view(-1).float().numpy().astype(np.float64)
    m_eff = ds.margin_eff_final.view(-1).double().numpy()
    value_w = ds.value_weights.view(-1).float().numpy() if ds.value_weights is not None else np.ones(n)
    value_ok = (outcome >= 0) & (value_w > 0) & np.isfinite(m_eff)
    u_real = np.where(value_ok, utility(np.where(value_ok, m_eff, 0.0), MARGIN_UTILITY_K), 0.0)

    batches, total = [], torch.zeros(width, dtype=torch.float64, device=device)
    square = torch.zeros_like(total)
    pol_w = np.zeros(n)
    for a in range(0, n, args.batch_size):
        batch = ds.get_batch(torch.arange(a, min(a + args.batch_size, n)))
        planes, states, target_p, masks = batch[0], batch[1], batch[2], batch[4]
        weight = batch[6]
        if ds.bitpacked:
            planes, masks = unpack_planes_batch(planes), unpack_masks_batch(masks)
        states = states.to(device).float()
        total += states.double().sum(0)
        square += (states.double() ** 2).sum(0)
        pol_w[a:a + states.shape[0]] = weight.view(-1).double().numpy()
        batches.append((planes.to(device).to(torch.uint8), states.half(), target_p.to(device).half(),
                        masks.to(device).bool()))
    mean = (total / n).float()
    std = (square / n - (total / n) ** 2).clamp(min=0).sqrt().float()
    print(f"[{args.net}] {n:,} Zeilen, Breite {width}, geladen {time.monotonic() - t0:.0f} s", flush=True)

    active: list[torch.Tensor | None] = [None]
    original = model.rescale_inputs

    def rescale_with_ablation(x_planes, x_flat):
        if active[0] is not None:
            x_flat = x_flat.clone()
            x_flat[:, active[0]] = mean[active[0]]
        return original(x_planes, x_flat)

    model.rescale_inputs = rescale_with_ablation

    def evaluate() -> np.ndarray:
        res = np.empty((3, n))
        a = 0
        with torch.no_grad():
            for planes, states, target_p, masks in batches:
                out = model(planes.float(), states.float())
                heads = named_outputs(model, out)
                b = a + states.shape[0]
                log_p = torch.log_softmax(out[0].float().masked_fill(~masks, -1e9), dim=1)
                res[2, a:b] = -(target_p.float() * log_p).sum(1).double().cpu().numpy()
                res[0, a:b] = heads["value_eu"].double().view(-1).cpu().numpy() - 0.5
                res[1, a:b] = heads["value_p"].double().view(-1).cpu().numpy()
                a = b
        res[0] = (res[0] - u_real) ** 2
        res[1] = (res[1] - outcome) ** 2
        return res

    weights = {"u_brier": value_ok.astype(np.float64), "p_brier": value_ok.astype(np.float64), "policy_ce": pol_w}
    n_files = len(ranges)
    idx = np.random.default_rng(BOOT_SEED).integers(0, n_files, (DRAWS, n_files))
    per_file_w = {k: np.bincount(file_of, w, n_files) for k, w in weights.items()}
    base = evaluate()
    baseline = {k: float((base[i] * w).sum() / w.sum()) for i, (k, w) in enumerate(weights.items())}
    print(f"[{args.net}] unveraendert {baseline}", flush=True)

    survey = json.loads((_ROOT / args.survey).read_text(encoding="utf-8"))
    sections = section_columns(survey, width)
    col_effect = (model.flat_branch[0].weight.detach().norm(dim=0) * std).cpu().numpy()
    result = {}
    for name, cols in sections.items():
        active[0] = torch.as_tensor(cols, device=device)
        res = evaluate()
        entry = {"n_spalten": len(cols), "gewicht_mal_std": float(np.sqrt((col_effect[cols] ** 2).sum()))}
        for i, (k, w) in enumerate(weights.items()):
            diff = np.bincount(file_of, (res[i] - base[i]) * w, n_files)
            m, ci = paired_ci(diff, per_file_w[k], idx)
            entry[k] = {"differenz": m, "ci95": ci}
        result[name] = entry
        print(f"   {name:34s} n={len(cols):4d} w={entry['gewicht_mal_std']:.3f} " + " ".join(
            f"{k} {entry[k]['differenz']:+.5f}{'*' if entry[k]['ci95'][0] > 0 or entry[k]['ci95'][1] < 0 else ''}"
            for k in weights), flush=True)

    out_path = _ROOT / (args.out or f"evaluations/artifacts/input_block_ablation_{args.net}.json")
    out_path.write_text(json.dumps({
        "tool": "tools/probes/input_block_ablation.py", "prereg": "PREREG_entity_search_generations.md, Pruefkanaele (5)",
        "netz": args.net, "checkpoint": ckpt_rel, "survey": args.survey, "val_list": args.val_list,
        "grundmenge": {"zeilen": n, "wert": int(value_ok.sum()), "policy": int((pol_w > 0).sum()), "dateien": n_files},
        "einheit": "abladiert minus unveraendert, je Zustand; positiv = Abschnitt traegt",
        "bootstrap": {"draws": DRAWS, "seed": BOOT_SEED, "block": "Datei"}, "unveraendert": baseline,
        "abschnitte": result,
        "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=torch.get_num_threads()),
    }, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"Artefakt {out_path.name}, {time.monotonic() - t0:.0f} s", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
