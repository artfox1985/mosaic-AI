# -*- coding: utf-8 -*-
"""Form der A1-Rundenbloecke (evaluations/PREREG_entity_shared_base_towers.md par.9, par.10):
parametrischer Kopf JE Block (g2-b55/g2-b56) und weiches Form-Ziel JE Block (g2-b57).

Heute (Bestand) ist jeder Rundenblock `margin_round_heads.<r>` = Linear(Eingang, versteckt), ReLU,
Linear(versteckt, K), also K freie Logits (`Mosaic2DNet._add_round_blocks` in
engine/py/neural_net.py, `MosaicEntityTowersNet._rebuild_value_side` in
engine/py/entity_towers_net.py), gelernt gegen das harte Form-Ziel.

1. Parametrischer Block (`logistic` / `logistic2`): Linear(Eingang, versteckt), ReLU,
   Linear(versteckt, P), `ParametricMarginLogits` -- dieselbe Bauform und DIESELBE Klasse wie der
   parametrische Hauptkopf von g2-b51 (`MosaicEntityTowersNet._rebuild_value_head_param`). Der
   Block gibt damit weiter K Logits aus: `forward`, `margin_round_values`, `margin_leaf_logits`,
   der Verlust (`margin_dist.margin_round_block_loss`) und der ONNX-Graph sehen keinen
   Unterschied. Die Form steht im state_dict als Puffer `margin_round_heads.<r>.3.param_mode`
   (Code wie `value_head.3.param_mode`: 1 = logistic, 2 = logistic2); Laden und Export lesen sie
   von dort, ohne Flag (`round_block_param_from_state`).
   Start: die erste Schicht bleibt die des freien Blocks (gleiche Initialisierung wie im
   Bestand beim selben Seed), die letzte startet wie beim Hauptkopf mit Gewicht 0 und Bias
   (mu = 0, s = PARAM_START_SD * sqrt(3) / pi). Der Umbau zieht keine Zufallszahlen aus dem
   globalen RNG (eigener `fork_rng`), die Zufallsfolge danach bleibt die des Bestands.
2. Weiches Form-Ziel (`soft_form`): Breite sigma der Runde des Blocks (vier Werte R1-R4), je
   Zeile nachgeschlagen wie `_margin_form_sigma_rows` in train.py, dann `form_sigma` an
   `margin_dist.margin_round_block_loss` (dort `soft_form_target`, g2-b47). Das weiche Ziel ist
   nur ueber die zerlegte Kreuzentropie (`side_mix`) definiert; die A1-Sonde gibt `side_mix`
   immer mit.
3. Lehrer am Start der Folgerunde (`teacher_next_round`, g2-b62,
   evaluations/PREREG_entity_round_result_heads.md par.3): Form-Ziel des Blocks r =
   mu * Form(echtes Ende) + (1 - mu) * Form(Lehrer am ersten Zustand der Runde r+1, um das bis
   dahin verbuchte Rundenergebnis verschoben, am Spielerwechsel gespiegelt). Quelle `next_round`
   von g2-b49 (`engine/py/margin_form_teacher.py`), Mischung `margin_dist.teacher_form_target`,
   gegeben als `form_teacher` an `margin_round_block_loss`. Der Block gibt weiter die ganze
   Rest-Margin aus; mu = 1 ist das harte Ziel.

Engine-seitig: tools/export_towers_onnx.py schreibt die Kennung `mosaic.round_block_param`
(`ROUND_BLOCK_PARAM_META_KEY`), engine/src/entity_infer.rs `round_block_form` liest sie.
"""
from __future__ import annotations

import math
import sys
from pathlib import Path

_ROOT = Path(__file__).resolve().parents[1]
if str(_ROOT / "engine" / "py") not in sys.path:
    sys.path.insert(0, str(_ROOT / "engine" / "py"))

BLOCK_HEAD_FREE = "free"
# Freie Logits plus die Formen von g2-b51 (`VALUE_HEAD_PARAM_MODES` in entity_towers_net.py). Als
# Konstante, damit die Argumentliste der A1-Sonde neural_net NICHT vor der Umgebung importiert
# (neural_net liest MOSAIC_* beim Import); die Gleichheit prueft
# tools/tests/test_round_block_forms.py.
BLOCK_HEAD_CHOICES = (BLOCK_HEAD_FREE, "logistic", "logistic2")
BLOCK_TARGET_HARD = "hard"
BLOCK_TARGET_SOFT_FORM = "soft_form"
# g2-b62 (PREREG_entity_round_result_heads.md par.3): Form-Ziel mu * Form(echtes Ende) +
# (1 - mu) * Form(Lehrer am ersten Zustand der Folgerunde, um das Rundenergebnis verschoben),
# Quelle `next_round` von g2-b49 (engine/py/margin_form_teacher.py) je Rundenblock.
BLOCK_TARGET_TEACHER_NEXT_ROUND = "teacher_next_round"
BLOCK_TARGET_CHOICES = (BLOCK_TARGET_HARD, BLOCK_TARGET_SOFT_FORM, BLOCK_TARGET_TEACHER_NEXT_ROUND)
ROUND_BLOCK_PREFIX = "margin_round_heads."
# Kennung in `ModelProto.metadata_props` (engine/src/entity_infer.rs `ROUND_BLOCK_PARAM_META_KEY`).
ROUND_BLOCK_PARAM_META_KEY = "mosaic.round_block_param"
# Zahl der Rundenbloecke (R1-R4) = Zahl der Breiten des weichen Ziels.
N_BLOCK_SIGMAS = 4


def param_mode_key(block: int) -> str:
    return f"{ROUND_BLOCK_PREFIX}{int(block)}.3.param_mode"


def make_round_blocks_parametric(model, mode: str) -> None:
    """Baut jeden Rundenblock in die parametrische Form `mode` um (Modulkopf, Punkt 1). Erwartet
    freie Bloecke (Linear, ReLU, Linear); setzt `model.round_block_param = mode`."""
    import torch
    from torch import nn
    from entity_towers_net import (PARAM_SCALE_MIN, PARAM_START_SD, VALUE_HEAD_PARAM_MODES,
                                   ParametricMarginLogits, _inv_softplus)
    if mode not in VALUE_HEAD_PARAM_MODES:
        raise ValueError(f"Blockform {mode!r} unbekannt (parametrisch: {VALUE_HEAD_PARAM_MODES})")
    if getattr(model, "value_head_variant", None) != "margin":
        raise ValueError("parametrische Rundenbloecke nur mit dem Margin-Kopf")
    heads = getattr(model, "margin_round_heads", None)
    if heads is None or len(heads) == 0:
        raise ValueError("Modell ohne Rundenbloecke (margin_round_blocks 'none')")
    ks = model.margin_k_range
    k_min, k_max = int(ks[0]), int(ks[-1])
    s0 = PARAM_START_SD * math.sqrt(3.0) / math.pi
    with torch.random.fork_rng(devices=[]):  # nn.Linear zieht Zufallszahlen; global unberuehrt
        for i in range(len(heads)):
            blk = heads[i]
            linears = [m for m in blk if isinstance(m, nn.Linear)]
            if len(blk) != 3 or len(linears) != 2:
                raise ValueError(f"Rundenblock {i}: keine freie Bauform (Linear, ReLU, Linear)")
            first = blk[0]
            logits = ParametricMarginLogits(k_min, k_max, mode)
            last = nn.Linear(int(first.out_features), logits.n_params)
            with torch.no_grad():
                last.weight.zero_()
                last.bias.zero_()
                last.bias[1:] = _inv_softplus(s0 - PARAM_SCALE_MIN)
            dev, dt = first.weight.device, first.weight.dtype
            heads[i] = nn.Sequential(first, nn.ReLU(), last.to(dev, dt), logits.to(dev))
    model.round_block_param = mode


def round_block_param_from_state(state: dict):
    """Blockform aus den Gewichten: None = freie Bloecke (oder keine), sonst "logistic" /
    "logistic2" aus den Puffern `margin_round_heads.<r>.3.param_mode`. Uneinheitliche oder
    teilweise vorhandene Puffer -> ValueError (kein Raten)."""
    from entity_towers_net import VALUE_HEAD_PARAM_MODES
    blocks = sorted({int(k.split(".")[1]) for k in state
                     if k.startswith(ROUND_BLOCK_PREFIX) and k.endswith(".0.weight")})
    if not blocks:
        return None
    codes = [state.get(param_mode_key(b)) for b in blocks]
    if all(c is None for c in codes):
        return None
    if any(c is None for c in codes):
        raise ValueError("Rundenbloecke: param_mode nur bei einem Teil der Bloecke")
    vals = sorted({int(c) for c in codes})
    if len(vals) != 1:
        raise ValueError(f"Rundenbloecke: uneinheitliche Blockform {vals}")
    code = vals[0]
    if not 1 <= code <= len(VALUE_HEAD_PARAM_MODES):
        raise ValueError(f"Rundenbloecke: param_mode={code} unbekannt")
    return VALUE_HEAD_PARAM_MODES[code - 1]


def apply_round_block_form_from_state(model, state: dict):
    """Vor dem Laden eines state_dict: Bloecke in die Form bringen, die der Zustand traegt.
    Rueckgabe der Form (None = frei, dann bleibt das Modell unveraendert)."""
    mode = round_block_param_from_state(state)
    if mode is not None:
        make_round_blocks_parametric(model, mode)
    return mode


def build_model_from_checkpoint_with_round_blocks(ckpt: dict, **kwargs):
    """`neural_net.build_model_from_checkpoint` fuer Checkpoints mit parametrischen
    Rundenbloecken: baut ohne die Blockgewichte, formt die Bloecke um und laedt sie dann.
    Ohne parametrische Bloecke derselbe Aufruf wie vorher. Rueckgabe (Modell, Encoder)."""
    from neural_net import build_model_from_checkpoint
    state = ckpt["model_state"]
    mode = round_block_param_from_state(state)
    if mode is None:
        return build_model_from_checkpoint(ckpt, **kwargs)
    block_keys = [k for k in state if k.startswith(ROUND_BLOCK_PREFIX)]
    stripped = dict(ckpt)
    stripped["model_state"] = {k: v for k, v in state.items() if k not in block_keys}
    model, encoder = build_model_from_checkpoint(stripped, **kwargs)
    make_round_blocks_parametric(model, mode)
    res = model.load_state_dict({k: state[k] for k in block_keys}, strict=False)
    missing = [k for k in res.missing_keys if k.startswith(ROUND_BLOCK_PREFIX)]
    if missing or res.unexpected_keys:
        raise ValueError(f"Rundenbloecke nicht vollstaendig geladen: fehlend {missing[:5]}, "
                         f"unerwartet {list(res.unexpected_keys)[:5]}")
    return model, encoder


# ------------------------------------------------------------------ weiches Form-Ziel
def parse_block_sigmas(value) -> list:
    """Vier Breiten (Punkte) fuer R1-R4 aus "s1,s2,s3,s4" oder einer Liste; jede > 0 und endlich."""
    vals = [float(x) for x in (value.split(",") if isinstance(value, str) else value)]
    if len(vals) != N_BLOCK_SIGMAS or not all(v > 0.0 and math.isfinite(v) for v in vals):
        raise ValueError(f"Blockbreiten: {N_BLOCK_SIGMAS} Werte > 0 erwartet, nicht {value!r}")
    return vals


def block_sigmas_from_recipe_value(value) -> list:
    """`margin_form_sigma_by_round` eines Rezepts (fuenf Werte R1-R5, train.py) -> die ersten vier
    (R1-R4, je Block die Breite seiner Runde)."""
    vals = [float(x) for x in (value.split(",") if isinstance(value, str) else value)]
    if len(vals) != 5:
        raise ValueError(f"margin_form_sigma_by_round: 5 Werte erwartet, nicht {value!r}")
    return parse_block_sigmas(vals[:N_BLOCK_SIGMAS])


def block_sigmas_from_recipe(recipe_path, recipe_class):
    """Breiten R1-R4 aus `margin_form_sigma_by_round` der Rezeptklasse; None, wenn sie fehlt."""
    from recipe_config import load_recipe, resolve
    rargs, _ = resolve(load_recipe(recipe_path), recipe_class)
    value = rargs.get("margin_form_sigma_by_round")
    return None if value is None else block_sigmas_from_recipe_value(value)


def block_form_sigma_rows(rounds, sigmas):
    """Breite je Zeile [N] float32 aus der Runde der Zeile (1..4; Bauform `_margin_form_sigma_rows`
    in train.py, Kappung auf den Tabellenrand). Zeilen der Runde 5 tragen in den Bloecken nichts
    bei (`margin_round_block_loss`), ihr Wert ist gleichgueltig."""
    import torch
    table = torch.tensor([float(s) for s in sigmas], dtype=torch.float32)
    r = torch.as_tensor(rounds).reshape(-1).long()
    return table[(r - 1).clamp(0, table.numel() - 1)]


# ------------------------------------------------------------------ Lehrer am Start der Folgerunde
def check_block_teacher_mu(mu) -> float:
    """g2-b62: mu in [0, 1] (kein Default, Nutzer-Entscheid par.6)."""
    if isinstance(mu, bool) or not isinstance(mu, (int, float)) or not 0.0 <= float(mu) <= 1.0:
        raise ValueError(f"--block-form-teacher-mu {mu!r}: Zahl in [0, 1] erwartet")
    return float(mu)


def block_teacher_cache_entry(table, ref_rows, mu: float, k_min: int) -> dict:
    """Eintrag "block_form_teacher" im Sonden-Cache: Lehrer-Tabelle [M, K], Verweis je Cache-Zeile
    [C, 3] (`margin_form_teacher.teacher_reference`, auf die Cache-Zeilen eingeschraenkt), mu und
    der unterste Bereich des Rasters (Spiegelung am Spielerwechsel)."""
    import torch
    ref_rows = torch.as_tensor(ref_rows).long()
    if ref_rows.dim() != 2 or ref_rows.shape[1] != 3:
        raise ValueError(f"Verweis [C, 3] erwartet, nicht {tuple(ref_rows.shape)}")
    return {"table": table, "ref": ref_rows.contiguous(), "mu": check_block_teacher_mu(mu),
            "k_min": int(k_min)}


def block_teacher_for_rows(entry: dict, pos, device):
    """(Verteilung [B, K], mu [B], gueltig [B]) fuer `margin_round_block_loss(form_teacher=...)`
    auf den Cache-Zeilen `pos`."""
    from margin_form_teacher import form_teacher_for_batch
    return form_teacher_for_batch(entry["table"], entry["ref"][pos.cpu()], entry["mu"], device,
                                  k_min=entry["k_min"])
