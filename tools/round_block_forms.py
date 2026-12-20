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
4. Zielquelle `d` (g2-b87, evaluations/PREREG_entity_round_result_heads.md par.4, par.5, par.11),
   zwei Stufen:
   - Stufe 1 (`round_margin`): jeder Block gibt K1 = 2b+1 Klassen fuer die Rest-Margin SEINER
     Runde ab dem Zustand der Zeile aus (Werte -b..b, Raender offen). Ziel = `shift` des Verweises
     von `margin_form_teacher.teacher_reference(source="next_round")`, also s * round(m_now_j) -
     round(m_now_i) (j = erster Record der Runde r+1, Sicht des Spielers der Zeile i), auf -b..b
     geklemmt; Verlust schlichte Kreuzentropie, gewichtet wie der Bestand. Diese Bloecke spielen
     NICHT: der Checkpoint traegt nur die Blockgewichte (kein `model_state`, `playable` False),
     export_onnx.py bricht an ihm ab (liest `ckpt["model_state"]`).
   - Stufe 2 (`round_dist_convolved`): Block in Bestandsform (Rest-Margin, K Bereiche). Q =
     Faltung der Stufe-1-Verteilung am Zustand der Zeile mit der Lehrer-Verteilung am ersten
     Zustand der Runde r+1 (am Spielerwechsel gespiegelt, OHNE die Verschiebung um das
     beobachtete Rundenergebnis; die ersetzt die Faltung), Masse jenseits k_min..k_max am Rand.
     Verlust (`round_dist_full_block_loss`, Verlustform `full_distribution`): schlichte
     Kreuzentropie ueber ALLE K Bereiche gegen Q, ohne Seiten-Zerlegung, ohne side_mix, ohne
     Beschneidung; mu bedeutungslos (nur 0 zulaessig).
     Vergleichsvariante `round_dist_convolved_side_clipped` (Verlustform `side_clipped`, von der
     Kette nicht benutzt): Bestandsverlust mit `form_teacher`; dort lernt die Seite weiter gegen
     das harte Ergebnis mit p_root-Beimischung und Q traegt nur die Form innerhalb der
     eingetretenen Seite (`margin_dist.teacher_form_target`).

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
# Freie Logits plus die Formen von g2-b51 (`VALUE_HEAD_PARAM_MODES` in neural_net.py). Als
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
# g2-b87 (PREREG_entity_round_result_heads.md par.11), Modulkopf Punkt 4.
BLOCK_TARGET_ROUND_MARGIN = "round_margin"
BLOCK_TARGET_ROUND_DIST_CONVOLVED = "round_dist_convolved"
# Variante mit Seiten-Zerlegung (Faltung nur als Form innerhalb der eingetretenen Seite); NICHT
# die registrierte Lesung von g2-b87, nur zum Vergleich erhalten.
BLOCK_TARGET_ROUND_DIST_CONVOLVED_SIDE_CLIPPED = "round_dist_convolved_side_clipped"
BLOCK_TARGET_CHOICES = (BLOCK_TARGET_HARD, BLOCK_TARGET_SOFT_FORM, BLOCK_TARGET_TEACHER_NEXT_ROUND,
                        BLOCK_TARGET_ROUND_MARGIN, BLOCK_TARGET_ROUND_DIST_CONVOLVED,
                        BLOCK_TARGET_ROUND_DIST_CONVOLVED_SIDE_CLIPPED)
# Stufe-2-Ziele und ihre Verlustform (Feld `loss_form` in block_form).
LOSS_FORM_FULL = "full_distribution"
LOSS_FORM_SIDE_CLIPPED = "side_clipped"
STAGE2_TARGET_LOSS_FORM = {BLOCK_TARGET_ROUND_DIST_CONVOLVED: LOSS_FORM_FULL,
                           BLOCK_TARGET_ROUND_DIST_CONVOLVED_SIDE_CLIPPED: LOSS_FORM_SIDE_CLIPPED}
# Ziele, deren Blockform ein Lehrer-Verweis traegt (Lehrer-Tabelle, Quelle next_round).
BLOCK_TARGETS_WITH_TEACHER = (BLOCK_TARGET_TEACHER_NEXT_ROUND, BLOCK_TARGET_ROUND_DIST_CONVOLVED,
                              BLOCK_TARGET_ROUND_DIST_CONVOLVED_SIDE_CLIPPED)
# Stufe 1: Grenze b der Klassen -b..b (K1 = 2b+1). Default aus der Auszaehlung
# evaluations/artifacts/round_margin_distribution_count.json (Vorschlag, Festlegung Koordinator).
DEFAULT_ROUND_MARGIN_BOUND = 30
# Kennung des Stufe-1-Checkpoints (nicht spielbar, ohne `model_state`).
ROUND_MARGIN_CKPT_KIND = "round_margin_blocks_stage1"
# Seed-Versatz fuer die neue letzte Schicht der Stufe-1-Bloecke (abgezweigter RNG).
ROUND_MARGIN_INIT_SEED_OFFSET = 20261208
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
    from neural_net import VALUE_HEAD_PARAM_MODES
    from parametric_margin import (PARAM_SCALE_MIN, PARAM_START_SD, ParametricMarginLogits,
                                   _inv_softplus)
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
    from neural_net import VALUE_HEAD_PARAM_MODES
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


# ------------------------------------------------------------------ g2-b87 Stufe 1: Rundenergebnis
def check_round_margin_bound(bound) -> int:
    """Grenze b der Stufe-1-Klassen -b..b: ganze Zahl >= 1."""
    if isinstance(bound, bool) or int(bound) != bound or int(bound) < 1:
        raise ValueError(f"--block-round-margin-bound {bound!r}: ganze Zahl >= 1 erwartet")
    return int(bound)


def round_margin_targets(shift, has_source, bound: int):
    """(Klassenindex [N] long, gueltig [N] bool) des Stufe-1-Ziels. `shift` = Rest-Margin der Runde
    ab der Zeile (Spalte 1 von `teacher_reference`), auf -b..b geklemmt (Raender offen);
    `has_source` = Zeile hat einen ersten Zustand der Folgerunde (Spalte 0 >= 0). Zeilen ohne
    Quelle bekommen Index 0 (beliebig, `gueltig` nimmt sie heraus)."""
    import torch
    b = check_round_margin_bound(bound)
    s = torch.as_tensor(shift).reshape(-1).long()
    ok = torch.as_tensor(has_source).reshape(-1).bool()
    idx = s.clamp(-b, b) + b
    return torch.where(ok, idx, torch.zeros_like(idx)), ok


def make_round_blocks_round_margin(model, bound: int, seed: int) -> None:
    """Stufe 1: ersetzt die letzte Schicht jedes freien Blocks durch Linear(versteckt, 2b+1). Die
    erste Schicht bleibt (gleiche Initialisierung wie im Bestand beim selben Seed); die neue
    Schicht wird in einem abgezweigten RNG mit Seed seed + ROUND_MARGIN_INIT_SEED_OFFSET auf der
    CPU initialisiert (global unberuehrt, gleich auf cuda und cpu). Setzt
    `model.round_margin_bound`. Danach liefern die Bloecke KEINE Margin-Bereiche mehr: `forward`
    und `margin_round_values` des Netzes sind fuer dieses Modell nicht mehr gueltig."""
    import torch
    from torch import nn
    b = check_round_margin_bound(bound)
    heads = getattr(model, "margin_round_heads", None)
    if heads is None or len(heads) == 0:
        raise ValueError("Modell ohne Rundenbloecke (margin_round_blocks 'none')")
    if getattr(model, "round_margin_bound", None) is not None:
        raise ValueError("Bloecke tragen schon die Stufe-1-Form")
    with torch.random.fork_rng(devices=[]):
        torch.manual_seed(int(seed) + ROUND_MARGIN_INIT_SEED_OFFSET)
        for i in range(len(heads)):
            blk = heads[i]
            linears = [m for m in blk if isinstance(m, nn.Linear)]
            if len(blk) != 3 or len(linears) != 2:
                raise ValueError(f"Rundenblock {i}: keine freie Bauform (Linear, ReLU, Linear)")
            first = blk[0]
            last = nn.Linear(int(first.out_features), 2 * b + 1)
            dev, dt = first.weight.device, first.weight.dtype
            heads[i] = nn.Sequential(first, nn.ReLU(), last.to(dev, dt))
    model.round_margin_bound = b


def round_margin_block_loss(round_logits, idx, valid, rounds, rw=None):
    """Stufe 1: (L_b [B], W_b [B]) wie `margin_round_block_loss`, aber schlichte Kreuzentropie
    gegen den Klassenindex. `round_logits` [N, B, K1]; Block b sieht nur Zeilen der Runde b+1;
    Gewicht = gueltig * rw; L_b = gewichtetes Mittel, W_b = Gewichtssumme (0 ohne Zeile)."""
    import torch
    import torch.nn.functional as F
    n, nb, _ = round_logits.shape
    dev = round_logits.device
    r = torch.as_tensor(rounds).reshape(-1).to(dev).long()
    pick = (r - 1).clamp(0, nb - 1)
    logits = round_logits[torch.arange(n, device=dev), pick]
    ce = F.cross_entropy(logits, idx.reshape(-1).to(dev).long(), reduction="none")
    w = torch.as_tensor(valid).reshape(-1).to(dev).float()
    if rw is not None:
        w = w * rw.reshape(-1).to(dev).float()
    onehot = (r.view(-1, 1) == torch.arange(1, nb + 1, device=dev).view(1, -1)).to(ce.dtype)
    w_b = (w.view(-1, 1) * onehot).sum(dim=0)
    l_b = ((ce * w).view(-1, 1) * onehot).sum(dim=0) / w_b.clamp(min=1e-6)
    return l_b, w_b


def round_margin_probs(heads, feats, rounds):
    """Stufe-1-Verteilung [N, K1] (float32): Softmax des Blocks der Zeilen-Runde (1..4) auf den
    Features `feats` [N, H]. `heads` = die vier Stufe-1-Bloecke (ModuleList oder Liste)."""
    import torch
    r = torch.as_tensor(rounds).reshape(-1).to(feats.device).long()
    pick = (r - 1).clamp(0, len(heads) - 1)
    logits = torch.stack([blk(feats.float()) for blk in heads], dim=1)
    sel = logits[torch.arange(feats.shape[0], device=feats.device), pick]
    return torch.softmax(sel.float(), dim=-1)


def round_margin_metrics(probs, idx, bound: int) -> dict:
    """Kennzahlen einer Stufe-1-Vorhersage gegen das (geklemmte) Ziel, Einheit Punkte: mittlere
    Kreuzentropie (nats), Mittel von E[X] und vom Ziel, mittlere vorhergesagte Streuung gegen die
    Streuung des Ziels, OLS-Steigung Ziel auf E[X], Anteil der Ziele am Rand."""
    import torch
    b = int(bound)
    p = probs.double()
    y = idx.reshape(-1).long()
    n = int(y.numel())
    if n == 0:
        return {"n_rows": 0}
    v = torch.arange(-b, b + 1, dtype=torch.float64, device=p.device).view(1, -1)
    ex = (p * v).sum(1)
    sd_pred = ((p * (v - ex.view(-1, 1)) ** 2).sum(1)).clamp(min=0).sqrt()
    yv = (y - b).double().to(p.device)
    ce = -torch.log(p.gather(1, y.view(-1, 1).to(p.device)).view(-1).clamp(min=1e-300))
    vx = float(ex.var(unbiased=False)) if n > 1 else 0.0
    slope = (float(((ex - ex.mean()) * (yv - yv.mean())).mean()) / vx) if vx > 0 else float("nan")
    return {"n_rows": n, "ce": float(ce.mean()), "mean_pred": float(ex.mean()),
            "mean_target": float(yv.mean()), "sd_pred_mean": float(sd_pred.mean()),
            "sd_target": float(yv.std(unbiased=True)) if n > 1 else 0.0, "slope_target_on_pred": slope,
            "frac_target_at_edge": float(((y == 0) | (y == 2 * b)).double().mean())}


def round_margin_blocks_state(model) -> dict:
    """state_dict der vier Stufe-1-Bloecke (Schluessel ohne Praefix `margin_round_heads.`)."""
    return {k: v.detach().cpu().clone() for k, v in model.margin_round_heads.state_dict().items()}


def round_margin_checkpoint(blocks_state: dict, bound: int, base_checkpoint: str, base_sha256: str,
                            hidden: int, meta: dict) -> dict:
    """Stufe-1-Checkpoint: NUR die Blockgewichte und ihre Herkunft. Kein `model_state`: Laden ueber
    `build_model_from_checkpoint` und `export_onnx.py` brechen an ihm ab (dort
    `ckpt["model_state"]`), `playable` False steht zusaetzlich als Feld."""
    return {"kind": ROUND_MARGIN_CKPT_KIND, "playable": False,
            "not_playable_reason": "g2-b87 Stufe 1: Bloecke geben das Rundenergebnis (2b+1 Klassen) "
                                   "aus, nicht die Rest-Margin; nur Quelle fuer das Stufe-2-Ziel",
            "round_margin_bound": int(bound), "n_classes": 2 * int(bound) + 1,
            "base_checkpoint": str(base_checkpoint), "base_sha256": str(base_sha256),
            "hidden": int(hidden), "blocks_state": blocks_state, **meta}


def load_round_margin_blocks(ckpt: dict, base_sha256: str, hidden: int, n_blocks: int = N_BLOCK_SIGMAS):
    """Stufe-1-Bloecke aus einem Checkpoint von `round_margin_checkpoint` bauen (eval, eingefroren).
    Prueft Kennung, Basis (SHA256 des eingefrorenen Rumpfs muss der der Stufe 2 sein, sonst passen
    die Features nicht), Breite. Rueckgabe (ModuleList, b)."""
    import torch
    from torch import nn
    if not isinstance(ckpt, dict) or ckpt.get("kind") != ROUND_MARGIN_CKPT_KIND:
        raise ValueError(f"kein Stufe-1-Checkpoint (kind {ckpt.get('kind') if isinstance(ckpt, dict) else None!r})")
    if ckpt.get("base_sha256") != base_sha256:
        raise ValueError(f"Stufe 1 auf Basis {ckpt.get('base_checkpoint')!r} (SHA256 "
                         f"{str(ckpt.get('base_sha256'))[:12]}), Stufe 2 auf anderer Basis "
                         f"({str(base_sha256)[:12]})")
    if int(ckpt.get("hidden", -1)) != int(hidden):
        raise ValueError(f"Stufe-1-Bloecke lesen {ckpt.get('hidden')} Eingaenge, Basis hat {hidden}")
    b = check_round_margin_bound(ckpt["round_margin_bound"])
    state = ckpt["blocks_state"]
    heads = nn.ModuleList()
    for i in range(n_blocks):
        w0 = state[f"{i}.0.weight"]
        blk = nn.Sequential(nn.Linear(int(w0.shape[1]), int(w0.shape[0])), nn.ReLU(),
                            nn.Linear(int(w0.shape[0]), 2 * b + 1))
        heads.append(blk)
    heads.load_state_dict(state, strict=True)
    heads.eval()
    for p in heads.parameters():
        p.requires_grad_(False)
    return heads, b


# ------------------------------------------------------------------ g2-b87 Stufe 2: Faltung
def convolve_round_with_rest(p_round, round_bound: int, p_rest, k_min: int, k_max: int):
    """Verteilung der Summe X + Y [N, K] (K = k_max - k_min + 1, Wert k_min + Index) fuer
    unabhaengige X ~ p_round [N, 2b+1] (Werte -b..b) und Y ~ p_rest [N, K] (Werte k_min..k_max);
    Masse jenseits k_min..k_max sammelt sich im Randbereich (Raender offen wie die Zielbereiche).
    Gerechnet in float64."""
    import torch
    import torch.nn.functional as F
    b = int(round_bound)
    pr = torch.as_tensor(p_round).double()
    py = torch.as_tensor(p_rest).double().to(pr.device)
    n, k1 = pr.shape
    k = int(k_max) - int(k_min) + 1
    if k1 != 2 * b + 1 or py.shape != (n, k):
        raise ValueError(f"Formen {tuple(pr.shape)} / {tuple(py.shape)} passen nicht zu b={b}, K={k}")
    if n == 0:
        return torch.zeros(0, k, dtype=torch.float64, device=pr.device)
    # Volle Faltung je Zeile ueber conv1d mit groups = N: out[m] = sum_x pr[x] * py[m - x],
    # Wert des Ausgangsindex m = k_min - b + m.
    full = F.conv1d(py.unsqueeze(0), pr.flip(1).unsqueeze(1), padding=k1 - 1, groups=n).squeeze(0)
    out = full[:, b:b + k].clone()
    out[:, 0] += full[:, :b].sum(1)
    out[:, -1] += full[:, b + k:].sum(1)
    return out


def round_dist_convolved_target(p_round, round_bound: int, teacher_probs, sign, k_min: int, k_max: int):
    """Q [N, K] der Stufe 2: Lehrer-Verteilung am ersten Zustand der Folgerunde (aus Sicht des
    Spielers dort) am Spielerwechsel gespiegelt (sign -1: Wert v -> -v, `shift_teacher_probs` mit
    Verschiebung 0), dann mit der Stufe-1-Verteilung des Rundenrests (Sicht der Zeile) gefaltet."""
    import torch
    from margin_dist import shift_teacher_probs
    t = torch.as_tensor(teacher_probs).float()
    sg = torch.as_tensor(sign).reshape(-1).long()
    if bool((sg != 1).any()):
        t = shift_teacher_probs(t, torch.zeros_like(sg), sign=sg, k_min=k_min)
    return convolve_round_with_rest(p_round, round_bound, t, k_min, k_max)


def check_stage2_mu(mu, loss_form: str) -> float:
    """Voller Verlust: mu bedeutungslos, nur None oder 0 zulaessig (-> 0.0). Beschnittene Variante:
    mu in [0, 1] Pflicht wie bei teacher_next_round."""
    if loss_form == LOSS_FORM_FULL:
        if mu is None:
            return 0.0
        if check_block_teacher_mu(mu) != 0.0:
            raise ValueError(f"--block-form-teacher-mu {mu!r}: beim vollen Verlust "
                             "(round_dist_convolved) nur 0 zulaessig")
        return 0.0
    if loss_form == LOSS_FORM_SIDE_CLIPPED:
        if mu is None:
            raise ValueError("round_dist_convolved_side_clipped braucht --block-form-teacher-mu")
        return check_block_teacher_mu(mu)
    raise ValueError(f"Verlustform {loss_form!r} unbekannt")


def round_dist_full_block_loss(round_logits, q, valid, rounds, rw=None):
    """g2-b87 Stufe 2, voller Verlust: (L_b [B], W_b [B]) mit loss_i = -sum_k Q_ik *
    log_softmax(logits_i)_k ueber ALLE K Bereiche, ohne Seiten-Zerlegung, ohne side_mix, ohne
    Beschneidung. Block b sieht nur Zeilen der Runde b+1 (wie `margin_round_block_loss`); Gewicht
    = gueltig * rw (rw = value_weights * Stichprobe wie im Bestand); Zeilen ohne Quelle sind
    ausmaskiert. L_b = gewichtetes Mittel, W_b = Gewichtssumme."""
    import torch
    n, nb, _ = round_logits.shape
    dev = round_logits.device
    r = torch.as_tensor(rounds).reshape(-1).to(dev).long()
    pick = (r - 1).clamp(0, nb - 1)
    logits = round_logits[torch.arange(n, device=dev), pick]
    qq = torch.as_tensor(q).to(dev, logits.dtype)
    logp = torch.log_softmax(logits, dim=-1)
    ok = torch.as_tensor(valid).reshape(-1).to(dev).bool()
    terms = torch.where(qq > 0, qq * logp, torch.zeros_like(logp))  # Q = 0 -> Term exakt 0
    ce = -terms.sum(dim=1)
    ce = torch.where(ok, ce, torch.zeros_like(ce))
    w = ok.float()
    if rw is not None:
        w = w * rw.reshape(-1).to(dev).float()
    onehot = (r.view(-1, 1) == torch.arange(1, nb + 1, device=dev).view(1, -1)).to(ce.dtype)
    w_b = (w.view(-1, 1) * onehot).sum(dim=0)
    l_b = ((ce * w).view(-1, 1) * onehot).sum(dim=0) / w_b.clamp(min=1e-6)
    return l_b, w_b


def block_round_dist_cache_entry(table, ref_rows, mu: float, k_min: int, k_max: int, heads,
                                 round_bound: int, loss_form: str = LOSS_FORM_FULL) -> dict:
    """Eintrag "block_round_dist" im Sonden-Cache (Stufe 2): Lehrer-Tabelle [M, K], Verweis je
    Cache-Zeile [C, 3] (Spalte 1, die Verschiebung, wird NICHT benutzt), mu, Raster, die
    eingefrorenen Stufe-1-Bloecke mit ihrer Grenze b und die Verlustform (`full_distribution` =
    `round_dist_full_block_loss`; `side_clipped` = Bestandsverlust mit form_teacher)."""
    import torch
    ref_rows = torch.as_tensor(ref_rows).long()
    if ref_rows.dim() != 2 or ref_rows.shape[1] != 3:
        raise ValueError(f"Verweis [C, 3] erwartet, nicht {tuple(ref_rows.shape)}")
    return {"table": table, "ref": ref_rows.contiguous(), "mu": check_stage2_mu(mu, loss_form),
            "k_min": int(k_min), "k_max": int(k_max), "heads": heads,
            "round_bound": check_round_margin_bound(round_bound), "loss_form": loss_form}


def block_round_dist_for_rows(entry: dict, pos, feats, rounds, device):
    """(Q [B, K], mu [B], gueltig [B]) fuer `margin_round_block_loss(form_teacher=...)` auf den
    Cache-Zeilen `pos` mit ihren Features `feats` [B, H] und Runden. Zeilen ohne Folgerunde
    (Verweis -1) sind ungueltig und behalten dort das harte Ziel (`teacher_form_target`)."""
    import torch
    ref = entry["ref"][pos.cpu()]
    tpos, sign = ref[:, 0], ref[:, 2]
    valid = tpos >= 0
    probs = entry["table"][tpos.clamp(min=0)].float()
    probs = torch.where(valid.view(-1, 1), probs, torch.zeros_like(probs)).to(feats.device)
    with torch.no_grad():
        p_round = round_margin_probs(entry["heads"], feats, rounds)
        q = round_dist_convolved_target(p_round, entry["round_bound"], probs, sign.to(feats.device),
                                        entry["k_min"], entry["k_max"])
    b = q.shape[0]
    return (q.float().to(device), torch.full((b,), float(entry["mu"]), device=device),
            valid.to(device))
