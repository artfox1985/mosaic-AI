# -*- coding: utf-8 -*-
"""Gemeinsame Datenhilfen der Entity-Sonden auf dem Val-Cache (Rezept-Umgebung, Checkpoint laden, Val-Datensatz,
Batches wie `train.py` sie vor dem Modell sieht, Kopfvergleich Referenz gegen Vergleichsnetz).

Herkunft: der D3-Teil der frueheren Sonde `tiling_module_fidelity.py` (Treue des Tiling-Moduls,
evaluations/PREREG_entity_net_tiling.md par.4i-h-5) ist zurueckgebaut (E7, 2026-12-21, Plan Schritt 10; Rueckholen
aus der Git-Historie). Geblieben sind die Hilfen, die andere Sonden importieren:
`tools/probes/solver_free_value_gap.py` und `tools/probes/deviation_novelty.py` (Alias `pvd`).

Rezept-Umgebung (Cache-Schluessel): Klasse b16 aus `models/entity_g3_train.recipe.json` (920 Breite,
Chip-Gedaechtnis, Buchung), `MOSAIC_NO_SOLVER_INPUTS` darf NICHT gesetzt sein.
Die Stichprobe der Val-Zeilen (Val-Liste `data/window_entity_g3_val.txt`, N zufaellige Zeilen, Seed fest) wickelt
der Aufrufer selbst ab; Grundmenge: Zeilen des Val-Satzes; Einheit: Zeile.
"""
from __future__ import annotations

import json
import os
import sys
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
    # Der g3-Val-Cache (.cache_e2ee562e0f4b) stammt aus `round_block_probe`, das zusaetzlich diese beiden
    # Knoepfe setzt (Artefakt round_block_posttrain_g3-b18s1.json, env.applied_by_tool); ohne sie trifft der
    # Fenster-Schluessel keinen vorhandenen Cache. Sie bestimmen nur mitgeladene Zielspalten, nicht die Zeilen.
    for k, v in (("MOSAIC_CACHE_MARGIN_DIST", "1"), ("MOSAIC_MOON_TARGET_SOURCE", "label")):
        if k in os.environ and os.environ[k] != v:
            raise SystemExit(f"ABBRUCH: {k}={os.environ[k]!r} weicht vom Val-Cache ({v!r}) ab")
        os.environ[k] = v
    if os.environ.get("MOSAIC_NO_SOLVER_INPUTS") == "1":
        raise SystemExit("ABBRUCH: MOSAIC_NO_SOLVER_INPUTS 1 -- die Sonde braucht die 920er-Breite")
    return {"common": rec.get("common", {}), "class": rec["classes"][cls]}


# ---------------------------------------------------------------------------------------------
# Reine Rechenfunktionen (ohne Daten testbar)
# ---------------------------------------------------------------------------------------------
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
            "kl": float((kl * w).sum()), "dv_abs": float(dv.abs().sum()), "dv_sq": float((dv ** 2).sum()),
            "dv_sum": float(dv.sum())}


def finish_head_sums(s: dict) -> dict:
    pr = max(1.0, s["policy_rows"])
    n = max(1, s["rows"])
    return {"top1_uebereinstimmung": s["top1_agree"] / pr, "policy_kl_mittel": s["kl"] / pr,
            "wert_abstand_abs_mittel": s["dv_abs"] / n, "wert_abstand_rms": (s["dv_sq"] / n) ** 0.5,
            # Vorzeichen: Referenz minus Vergleichsnetz (positiv = Vergleichsnetz bewertet niedriger)
            "wert_abstand_mittel_signiert": s.get("dv_sum", 0.0) / n,
            # naive SE (Zeilen als unabhaengig; Zeilen einer Partie/Stellung sind korreliert, also eher zu klein)
            "wert_abstand_signiert_se_naiv": max(0.0, s["dv_sq"] / n - (s.get("dv_sum", 0.0) / n) ** 2) ** 0.5 / n ** 0.5,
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
