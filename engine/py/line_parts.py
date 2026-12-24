# -*- coding: utf-8 -*-
"""Wertkopf mit Linien-Teilen (PREREG_entity_line_parts_value_head.md, g4-b19).

Die Lage mu des parametrischen Hauptkopfs wird Summe aus dem Bestandsausgang (Rest) und 24 linearen
Teilen aus demselben Eingang: eigene Spalten 6, eigene Reihen 6 (Vorzeichen +), Gegner-Spalten 6,
Gegner-Reihen 6 (Vorzeichen -). Jeder Teil lernt zusaetzlich die Legepunkte, die seine Linie bis zum
Partieende noch einbringt (Seitendatei je Trainingszeile, tools/build_line_parts.py).

Dazu 24 Runden-Ausgaenge aus demselben Eingang, NUR als Lernziel (par.8): die Legepunkte je Linie bis
zum Ende der laufenden Runde. Sie gehen nicht in mu ein und werden beim Falten verworfen; sie sollen
den Rumpf auf das ausrichten, was die Rundenbloecke der Suche in Runde 1-4 vorhersagen.

Bausteine, die die Ausfuehrungsdateien rufen:
- `line_parts_config_error`   Vorab-Pruefung (train.py)
- `attach_line_parts`         Kopf umbauen, nach dem Modellbau und vor dem Laden (train.py)
- `line_parts_warm_state`     Start-Checkpoint passend machen (train.py)
- `apply_line_parts`          Ziele an den TRAININGS-Datensatz haengen (train.py)
- `pop_line_parts`            Ziel aus dem Batch nehmen (train.py)
- `add_line_parts_term`       Teil-Verlust in die Summe (train.py)
- `fold_line_parts_state`     Teile in den Bestandskopf falten (neural_net.build_model_from_checkpoint)

Ohne Knopf (`path` leer) fasst keiner der Bausteine etwas an.
"""
from __future__ import annotations

import hashlib
import json
import os

import numpy as np
import torch
import torch.nn as nn
import torch.nn.functional as F

N_PARTS = 24
LAST_LAYER = "value_head.2"
PARTS_WEIGHT_KEY = f"{LAST_LAYER}.parts_weight"
PARTS_BIAS_KEY = f"{LAST_LAYER}.parts_bias"
ROUND_WEIGHT_KEY = f"{LAST_LAYER}.round_weight"
ROUND_BIAS_KEY = f"{LAST_LAYER}.round_bias"
LOG_EVERY = 500          # Schritte zwischen zwei Protokollzeilen (Teil-Verlust, Gradientenanteil)


def part_signs():
    """+1 fuer die 12 eigenen Linien, -1 fuer die 12 des Gegners (mu ist eigen minus Gegner)."""
    return torch.cat([torch.ones(N_PARTS // 2), -torch.ones(N_PARTS // 2)])


def file_sha256(path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def _read_json(path) -> dict:
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def sidecar_path(path) -> str:
    return os.path.splitext(str(path))[0] + ".json"


def round_path(path) -> str:
    """Zieldatei der Runden-Ausgaenge neben der Hauptdatei (`<Name>_round.npy`)."""
    return os.path.splitext(str(path))[0] + "_round.npy"


# ---------------------------------------------------------------------------
# Kopf
# ---------------------------------------------------------------------------


class LinePartsLinear(nn.Linear):
    """`nn.Linear` mit den Bestandsparametern plus `parts_weight` [24, in], `parts_bias` [24] (gehen
    in mu ein) und `round_weight` [24, in], `round_bias` [24] (nur Lernziel)."""

    def forward(self, x):
        out = F.linear(x, self.weight, self.bias)
        parts = F.linear(x, self.parts_weight, self.parts_bias)
        self.last_parts = parts                          # Ausgang fuer den Teil-Verlust (kein Puffer)
        self.last_round = F.linear(x, self.round_weight, self.round_bias) if self.training else None
        mu = out[:, :1] + (parts * self.signs.to(parts.device, parts.dtype)).sum(dim=1, keepdim=True)
        return torch.cat([mu, out[:, 1:]], dim=1)


def make_parts_layer(base):
    """Letzte Schicht des Hauptkopfs mit 24 Zusatzausgaengen. Die Bestandsparameter (`weight`, `bias`)
    behalten Namen, Form und Werte; die Teile starten bei 0, das Netz rechnet also zunaechst wie
    zuvor. Kein Zug am globalen Zufallsgenerator."""
    with torch.random.fork_rng(devices=[]):
        layer = LinePartsLinear(base.in_features, base.out_features)
    with torch.no_grad():
        layer.weight.copy_(base.weight)
        layer.bias.copy_(base.bias)
    layer.parts_weight = nn.Parameter(torch.zeros(N_PARTS, base.in_features))
    layer.parts_bias = nn.Parameter(torch.zeros(N_PARTS))
    layer.round_weight = nn.Parameter(torch.zeros(N_PARTS, base.in_features))
    layer.round_bias = nn.Parameter(torch.zeros(N_PARTS))
    layer.last_round = None
    layer.signs = part_signs()                           # Konstante, bewusst nicht im state_dict
    layer.last_parts = None
    layer.inv_var = None
    layer.log_state = {"steps": 0, "sum": 0.0, "n": 0}
    return layer


def parts_layer(model):
    """Die umgebaute Schicht des Modells oder None."""
    head = getattr(model, "value_head", None)
    layer = head[2] if head is not None and len(head) > 2 else None
    return layer if hasattr(layer, "parts_weight") else None


def attach_line_parts(model, path):
    """Hauptkopf umbauen (ohne `path` nichts). Gibt eine Logzeile oder None zurueck."""
    if not path:
        return None
    head = model.value_head
    head[2] = make_parts_layer(head[2]).to(head[2].weight.device)
    return (f"Linien-Teile im Hauptkopf: {N_PARTS} Teile der Lage und {N_PARTS} Runden-Ausgaenge an {LAST_LAYER}, Start 0 "
            f"(PREREG_entity_line_parts_value_head.md)")


def fold_line_parts_state(state: dict) -> dict:
    """Die 24 Teile in die Rest-Lage falten: mu = (w0 + sum_j s_j p_j) x + (b0 + sum_j s_j q_j).
    Die Runden-Ausgaenge gehen nicht in mu ein und fallen weg. Ohne Teile im Zustand kommt derselbe
    Zustand zurueck; mit Teilen ein neues Dict ohne sie."""
    if PARTS_WEIGHT_KEY not in state:
        return state
    drop = (PARTS_WEIGHT_KEY, PARTS_BIAS_KEY, ROUND_WEIGHT_KEY, ROUND_BIAS_KEY)
    out = {k: v for k, v in state.items() if k not in drop}
    pw, pb = state[PARTS_WEIGHT_KEY], state[PARTS_BIAS_KEY]
    signs = part_signs().to(pw.device, pw.dtype)
    weight = state[f"{LAST_LAYER}.weight"].clone()
    bias = state[f"{LAST_LAYER}.bias"].clone()
    weight[0] += (signs[:, None] * pw).sum(dim=0)
    bias[0] += (signs * pb).sum()
    out[f"{LAST_LAYER}.weight"], out[f"{LAST_LAYER}.bias"] = weight, bias
    return out


def line_parts_warm_state(state: dict, path) -> dict:
    """Start-Checkpoint fuer --load: ohne Knopf werden vorhandene Teile gefaltet (sie fielen sonst
    still weg), mit Knopf bleibt der Zustand, fehlende Teile starten bei 0."""
    return state if path else fold_line_parts_state(state)


# ---------------------------------------------------------------------------
# Ziele
# ---------------------------------------------------------------------------


def line_parts_config_error(path, value_head_param=None, n_rows: int | None = None) -> str | None:
    """`None` = in Ordnung. Ohne `n_rows` (vor dem Datenaufbau) entfaellt die Laengenpruefung."""
    if not path:
        return None
    if value_head_param != "logistic":
        return "--line-parts braucht --value-head-param logistic (die Teile setzen die Lage mu zusammen)."
    for target in (path, round_path(path)):              # Ziele bis Partieende, Ziele bis Rundenende
        side = sidecar_path(target)
        for p in (target, side):
            if not os.path.isfile(p):
                return f"--line-parts {path}: {p} fehlt (tools/build_line_parts.py)."
        try:
            meta = _read_json(side)
            arr = np.load(target, mmap_mode="r", allow_pickle=False)
        except (OSError, ValueError) as e:
            return f"--line-parts {target}: nicht lesbar ({e})."
        if arr.ndim != 2 or arr.shape[1] != N_PARTS:
            return f"--line-parts {target}: erwartet [Zeilen, {N_PARTS}], hat {tuple(arr.shape)}."
        var = meta.get("target_variance")
        if not isinstance(var, list) or len(var) != N_PARTS or min(var) <= 0:
            return f"--line-parts {target}: Begleitdatei ohne {N_PARTS} positive Varianzen (target_variance)."
        if n_rows is not None and arr.shape[0] != int(n_rows):
            return f"--line-parts {target}: {arr.shape[0]} Zeilen != {int(n_rows)} Zeilen des Datensatzes."
    return None


def line_parts_manifest_fields(path) -> dict:
    """Manifest-, Resume- und Checkpoint-Felder; leer ohne Knopf."""
    if not path:
        return {}
    return {"line_parts": str(path).replace("\\", "/"), "line_parts_sha256": file_sha256(path),
            "line_parts_round_sha256": file_sha256(round_path(path))}


def apply_line_parts(dataset, model, path, value_head_param=None):
    """Ziele an den TRAININGS-Datensatz haengen (`dataset.line_parts`, int8 [Zeilen, 48]: 24 bis
    Partieende, 24 bis Rundenende) und die gemessene Normierung an die Kopfschicht. Ohne `path` nichts
    und None, sonst eine Logzeile."""
    if not path:
        return None
    err = line_parts_config_error(path, value_head_param, len(dataset))
    if err is not None:
        raise ValueError(err)
    files = (path, round_path(path))
    meta = _read_json(sidecar_path(path))
    variance = sum((_read_json(sidecar_path(p))["target_variance"] for p in files), [])
    dataset.line_parts = torch.from_numpy(np.concatenate(
        [np.load(p, allow_pickle=False).astype(np.int8) for p in files], axis=1))
    layer = parts_layer(model)
    if layer is None:
        raise ValueError("--line-parts: das Modell traegt die Teile nicht (attach_line_parts fehlt)")
    layer.inv_var = 1.0 / torch.tensor(variance, dtype=torch.float32)
    return (f"Linien-Teile: Ziele {os.path.basename(str(path))} und {os.path.basename(round_path(path))}, "
            f"{len(dataset):,} Zeilen; Normierung aus "
            f"{meta.get('variance_rows', '?')} Wertzeilen")


def setup_line_parts(model, dataset, path, value_head_param=None) -> list:
    """Kopf umbauen und Ziele anhaengen, nach dem Modellbau und VOR dem Laden; gibt die Logzeilen
    zurueck (leer ohne Knopf)."""
    if not path:
        return []
    return [attach_line_parts(model, path), apply_line_parts(dataset, model, path, value_head_param)]


def pop_line_parts(batch, dataset, device):
    """Das Ziel steht als LETZTES Feld im Batch (corpus_dataset haengt es hinter allem an). Gibt
    `(batch, target)` zurueck, `target` None ohne Knopf."""
    if getattr(dataset, "line_parts", None) is None:
        return batch, None
    return batch[:-1], batch[-1].to(device).float()


def line_parts_loss(pred, target, inv_var, row_weight):
    """Quadratischer Fehler je Teil, durch die Zielvarianz geteilt, Mittel ueber die 24 Teile und
    gewichtetes Mittel ueber die Zeilen."""
    per_row = (((pred - target) ** 2) * inv_var).mean(dim=1)
    return (per_row * row_weight).sum() / row_weight.sum().clamp(min=1e-6)


def add_line_parts_term(loss, model, target, weight, wdl_outcome, row_weight=None, value_subsample=None):
    """`loss + weight * (Teil-Verlust bis Partieende + Teil-Verlust bis Rundenende)`; ohne Ziel
    (`target` None) kommt `loss` unveraendert zurueck. Jeder der beiden Verluste ist ein Mittel ueber
    seine 24 Ausgaenge und traegt dasselbe Gewicht.
    Zeilen: bekannter Ausgang (`wdl_outcome` >= 0) mal Zeilengewicht und Stichprobenmaske des
    Wertverlusts. Alle LOG_EVERY Schritte eine Protokollzeile mit dem Gradientenanteil."""
    if target is None:
        return loss
    layer = parts_layer(model)
    w = (wdl_outcome.view(-1) >= 0).to(target.dtype)
    for extra in (row_weight, value_subsample):
        if extra is not None:
            w = w * extra.view(-1).to(target.dtype)
    inv_var = layer.inv_var.to(target.device)
    game = line_parts_loss(layer.last_parts, target[:, :N_PARTS], inv_var[:N_PARTS], w)
    in_round = line_parts_loss(layer.last_round, target[:, N_PARTS:], inv_var[N_PARTS:], w)
    part = game + in_round
    total = loss + weight * part
    st = layer.log_state
    st["steps"] += 1
    st["sum"] += float(game.detach())
    st["sum_round"] = st.get("sum_round", 0.0) + float(in_round.detach())
    st["n"] += 1
    if st["steps"] % LOG_EVERY == 0:
        probe = model.value_head[0].weight
        g_part = torch.autograd.grad(weight * part, probe, retain_graph=True)[0].norm()
        g_all = torch.autograd.grad(total, probe, retain_graph=True)[0].norm()
        print(f"   Linien-Teile Schritt {st['steps']}: Teil-Verlust bis Partieende {st['sum'] / st['n']:.4f}, "
              f"bis Rundenende {st['sum_round'] / st['n']:.4f} (1,0 = Zielvarianz), Gradientennorm an value_head.0 Teil/gesamt {float(g_part / g_all.clamp(min=1e-12)):.3f}",
              flush=True)
        st["sum"], st["sum_round"], st["n"] = 0.0, 0.0, 0
    return total
