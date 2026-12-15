# -*- coding: utf-8 -*-
"""Loeser-Ziel-Kopf (Arm g3-b15, evaluations/PREREG_entity_solver_target_head.md par.3).

Ein Netz OHNE Loeser-Eingaben (S4, Flachbreite 798) soll im Training die 92 Loeser-Werte
VORHERSAGEN, die ihm im Eingang fehlen (`neural_net.SOLVER_INPUT_INDICES`: `estimated_score`
je Spieler = 2 Werte, Tiling-Projektion = 90 Werte). Der Kopf ist NUR Trainingshilfe: er haengt
an den Fusions-Features (`model.fusion`, dort sitzt auch der `points`-Kopf), liegt NICHT im
`state_dict` des Modells und wird nicht exportiert. Checkpoint, A1-Rundenbloecke, Export und
native Paritaet sehen ein 798er-Netz wie das von g3-b14.

Daten: der Bestands-Cache MIT Loeser-Werten (Breite 890, Cache von g3-b01) wird gelesen, der
Cache-Schluessel aendert sich nicht. Im Batch wird der Zustandsvektor zerlegt: die 798 uebrigen
Spalten (Reihenfolge unveraendert, identisch zum S4-Vektor) gehen ins Netz, die 92 Loeser-Spalten
sind das Ziel. Knopf: Umgebungsvariable `MOSAIC_SOLVER_TARGET_HEAD=1` (Rezeptklasse b15).

Verlust, zwei Gruppen mit je einem Kendall-Parameter s (`loss_weighting.UncertaintyLossWeights`,
Start s = 0, also Gewicht 1,0, Form exp(-s) L + s/2):
  * `estimate`: MSE der 2 `estimated_score`-Werte (Eingangsmasstab score / 100).
  * `projection`: die 90 Projektionswerte sind im Cache genau 0 oder 1 (Stichprobe n 3.000 Zeilen,
    PREREG par.10), darum Binaere Kreuzentropie auf Logits statt MSE.
Die Gradientennorm des Kopfverlusts wird alle `GRAD_EVERY` Batches gegen die des Policy-Verlusts
an den Fusions-Features und an `flat_branch.0.weight` gemessen und je Epoche mit flush gedruckt.
"""
from __future__ import annotations

import os

import torch
import torch.nn as nn
import torch.nn.functional as F

from loss_weighting import UncertaintyLossWeights
from neural_net import SOLVER_INPUT_INDICES, SOLVER_INPUT_VALUES, is_solver_free_width

KNOB = "MOSAIC_SOLVER_TARGET_HEAD"
CTX_ATTR = "solver_target_ctx"   # Python-Attribut am Modell (KEIN Modul: nicht im state_dict)
N_ESTIMATE = 2                   # die ersten Eintraege von SOLVER_INPUT_INDICES
GRAD_EVERY = 100                 # Batches zwischen zwei Gradientennorm-Messungen
GROUPS = ("estimate", "projection")


def solver_target_head_active() -> bool:
    """Knopf `MOSAIC_SOLVER_TARGET_HEAD`: genau "1", nichts sonst."""
    return os.environ.get(KNOB) == "1"


def solver_target_head_config_error(active, *, towers=False, resume=False, no_solver_inputs=False,
                                    warmstart_mode="slice") -> str | None:
    """Fehlertext oder None. Ohne Knopf (Bestand) gibt es nichts zu pruefen."""
    if not active:
        return None
    if no_solver_inputs:
        return (f"{KNOB}=1 mit MOSAIC_NO_SOLVER_INPUTS=1: die Daten waeren schon ohne Loeser-Werte, "
                f"es gaebe kein Ziel (der Kopf liest den Bestands-Cache mit 92 Loeser-Spalten).")
    if towers:
        return f"{KNOB}=1 ist nur fuer das gemeinsame Entity-Netz gebaut, nicht fuer die Tuerme."
    if resume:
        return (f"{KNOB}=1 mit --resume: Kopfgewichte und Kendall-s stehen nicht im Checkpoint, "
                f"ein Fortsetzen waere kein Fortsetzen.")
    if warmstart_mode != "slice":
        return (f"{KNOB}=1 verlangt MOSAIC_NO_SOLVER_WARMSTART=slice (Warmstart wie g3-b14), "
                f"nicht {warmstart_mode!r}.")
    return None


def data_width_error(width: int) -> str | None:
    """Der Bestands-Cache muss eine Breite MIT Loeser-Werten haben, deren 92 weniger eine
    Breite OHNE sind (z.B. 890 -> 798)."""
    if not is_solver_free_width(int(width) - SOLVER_INPUT_VALUES):
        return (f"{KNOB}=1: Zustandsbreite {width} ist keine Bestandsbreite mit Loeser-Werten "
                f"(Breite minus {SOLVER_INPUT_VALUES} muesste eine Breite ohne sein).")
    return None


def split_columns(width: int) -> tuple[list, list]:
    """(keep, target): Spalten fuer das Netz (S4-Vektor, Reihenfolge unveraendert) und die 92
    Loeser-Spalten in der Reihenfolge von SOLVER_INPUT_INDICES."""
    drop = set(SOLVER_INPUT_INDICES)
    return [i for i in range(int(width)) if i not in drop], list(SOLVER_INPUT_INDICES)


def prepare_datasets(*datasets) -> int:
    """Setzt `input_size` der Datensaetze (None wird uebergangen) auf die Modellbreite ohne Loeser-
    Werte. Die Zustands-Tensoren bleiben breit; geschnitten wird im Batch (`cut_batch`)."""
    sets = [d for d in datasets if d is not None]
    widths = {int(d.states.shape[1]) for d in sets}
    if len(widths) != 1:
        raise SystemExit(f"❌ {KNOB}=1: Trainings- und Val-Satz haben verschiedene Breiten {sorted(widths)}.")
    width = widths.pop()
    err = data_width_error(width)
    if err is not None:
        raise SystemExit(f"❌ {err}")
    for d in sets:
        d.input_size = width - SOLVER_INPUT_VALUES
    return width - SOLVER_INPUT_VALUES


class SolverTargetHead(nn.Module):
    """Linear-ReLU-Linear wie `points_head`: Eingang Fusions-Breite, 92 Ausgaenge
    (2 Regressionswerte, 90 Logits) in der Reihenfolge von SOLVER_INPUT_INDICES."""

    def __init__(self, in_features: int, hidden: int):
        super().__init__()
        self.net = nn.Sequential(nn.Linear(in_features, hidden), nn.ReLU(),
                                 nn.Linear(hidden, SOLVER_INPUT_VALUES))

    def forward(self, x):
        return self.net(x)


def head_losses(pred, target):
    """(L_estimate, L_projection): MSE der 2 Schaetzwerte, BCE auf Logits der 90 Projektionswerte."""
    l_est = F.mse_loss(pred[:, :N_ESTIMATE], target[:, :N_ESTIMATE])
    l_proj = F.binary_cross_entropy_with_logits(pred[:, N_ESTIMATE:], target[:, N_ESTIMATE:])
    return l_est, l_proj


class _Ctx:
    """Zustand des Kopfs am Modell: Kopf, Kendall-s, Spaltenindizes, Epochen-Summen."""

    def __init__(self, model, device):
        width = int(model.input_size) + SOLVER_INPUT_VALUES
        keep, target = split_columns(width)
        self.keep = torch.tensor(keep, dtype=torch.long, device=device)
        self.target = torch.tensor(target, dtype=torch.long, device=device)
        in_features = int(model.points_head[0].in_features)  # der points-Kopf liest `fusion`
        hidden = int(model.points_head[0].out_features)
        # Zufallsstrom des Laufs unberuehrt lassen: b15 soll mit demselben Seed dieselben Batches
        # sehen wie g3-b14 (der Kopf ist das Einzige, das b14 nicht hat).
        with torch.random.fork_rng(devices=[]):
            torch.manual_seed(0)
            self.head = SolverTargetHead(in_features, hidden)
        self.head.to(device)
        self.weights = UncertaintyLossWeights({g: 1.0 for g in GROUPS}, device=device)
        self.features = None
        self.flat_weight = model.flat_branch[0].weight
        self.reset()

    def reset(self):
        z = torch.zeros((), device=self.target.device)
        self.n = 0
        self.sum_est, self.sum_proj = z.clone(), z.clone()
        self.grad_rows = []
        self.v_n = 0
        self.v_sse = z.clone()
        self.v_sum = z.clone()
        self.v_sq = z.clone()
        self.v_proj = z.clone()
        self.v_proj_const = z.clone()
        self.v_ones = z.clone()
        self.v_cells = 0


def build(model, device) -> _Ctx:
    """Legt Kopf und Kendall-s an und haengt die Merkmals-Abgreifung an `model.fusion`."""
    ctx = _Ctx(model, device)

    def _grab(_module, _inp, out):
        if not torch.jit.is_tracing():
            ctx.features = out

    model.fusion.register_forward_hook(_grab)
    setattr(model, CTX_ATTR, ctx)
    return ctx


def add_to_optimizer(model, optimizer) -> int:
    """Haengt Kopf und Kendall-s als eigene Gruppe (ohne Weight Decay) HINTER die bestehenden;
    vor dem LR-Scheduler aufrufen. Gibt die Zahl der Parameter zurueck."""
    ctx = getattr(model, CTX_ATTR, None)
    if ctx is None:
        return 0
    params = list(ctx.head.parameters()) + ctx.weights.parameters()
    optimizer.add_param_group({"params": params, "weight_decay": 0.0, "lr": optimizer.param_groups[0]["lr"]})
    return sum(p.numel() for p in params)


def cut_batch(model, states):
    """(states fuer das Netz, Ziel [B, 92] oder None). Ohne Knopf: (states, None), nichts geaendert."""
    ctx = getattr(model, CTX_ATTR, None)
    if ctx is None:
        return states, None
    return states.index_select(1, ctx.keep), states.index_select(1, ctx.target).float()


def _grad_norms(outputs, ctx):
    g = torch.autograd.grad(outputs, [ctx.features, ctx.flat_weight], retain_graph=True, allow_unused=True)
    return [float(x.norm()) if x is not None else 0.0 for x in g]


def add_loss(model, loss, target, p_loss, batch_idx):
    """Gesamtverlust plus Kopfterm (Kendall je Gruppe). Misst alle GRAD_EVERY Batches die
    Gradientennormen von Kopf- und Policy-Verlust. Ohne Knopf: `loss` unveraendert."""
    ctx = getattr(model, CTX_ATTR, None)
    if ctx is None:
        return loss
    l_est, l_proj = head_losses(ctx.head(ctx.features), target)
    term = ctx.weights.head_term("estimate", l_est) + ctx.weights.head_term("projection", l_proj)
    ctx.n += 1
    ctx.sum_est += l_est.detach()
    ctx.sum_proj += l_proj.detach()
    if batch_idx % GRAD_EVERY == 0:
        gp, gh = _grad_norms(p_loss, ctx), _grad_norms(term, ctx)
        ctx.grad_rows.append((gp, gh))
    return loss + term


@torch.no_grad()
def val_add(model, target):
    """Validierung: Summen fuer R2 der Schaetzwerte und BCE der Projektion (Kopf gegen die
    konstante Vorhersage der Basisrate). Ohne Knopf: nichts."""
    ctx = getattr(model, CTX_ATTR, None)
    if ctx is None:
        return
    pred = ctx.head(ctx.features)
    est_t, est_p = target[:, :N_ESTIMATE], pred[:, :N_ESTIMATE]
    ctx.v_n += int(target.shape[0])
    ctx.v_sse += ((est_p - est_t) ** 2).sum()
    ctx.v_sum += est_t.sum()
    ctx.v_sq += (est_t ** 2).sum()
    pt = target[:, N_ESTIMATE:]
    ctx.v_proj += F.binary_cross_entropy_with_logits(pred[:, N_ESTIMATE:], pt, reduction="sum")
    ctx.v_ones += pt.sum()
    ctx.v_cells += int(pt.numel())


def log_epoch(model, epoch: int) -> dict | None:
    """Druckt die Kopf-Kennzahlen der Epoche (flush) und setzt die Summen zurueck. Gibt das Dict
    zurueck (None ohne Knopf)."""
    ctx = getattr(model, CTX_ATTR, None)
    if ctx is None:
        return None
    n = max(ctx.n, 1)
    out = {"epoch": int(epoch), "train_estimate_mse": float(ctx.sum_est) / n,
           "train_projection_bce": float(ctx.sum_proj) / n, "weights": ctx.weights.weights(),
           "log_vars": ctx.weights.log_vars(), "grad_norm_samples": len(ctx.grad_rows)}
    if ctx.grad_rows:
        for i, name in enumerate(("fusion_features", "flat_branch_0_weight")):
            gp = sum(r[0][i] for r in ctx.grad_rows) / len(ctx.grad_rows)
            gh = sum(r[1][i] for r in ctx.grad_rows) / len(ctx.grad_rows)
            out[f"grad_norm_{name}"] = {"policy": gp, "head": gh, "ratio_head_to_policy": gh / gp if gp > 0 else None}
    if ctx.v_n > 0:
        cells_est = ctx.v_n * N_ESTIMATE
        mean = float(ctx.v_sum) / cells_est
        ss_tot = float(ctx.v_sq) - cells_est * mean * mean
        out["val_estimate_r2"] = 1.0 - float(ctx.v_sse) / ss_tot if ss_tot > 0 else None
        rate = float(ctx.v_ones) / max(ctx.v_cells, 1)
        const = -(rate * _safe_log(rate) + (1 - rate) * _safe_log(1 - rate))
        out["val_projection_bce"] = float(ctx.v_proj) / max(ctx.v_cells, 1)
        out["val_projection_bce_const"] = const
        out["val_projection_rate"] = rate
        out["val_rows"] = ctx.v_n
    print(f"   Loeser-Kopf Epoche {epoch}: {out}", flush=True)
    ctx.reset()
    return out


def _safe_log(x: float) -> float:
    import math
    return math.log(max(x, 1e-12))
