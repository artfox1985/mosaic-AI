"""Rollenbezogene Auslastung des Entity-Netzes: Wichtigkeit je Einheit und Rolle, Mittelwert-Ablation (Diagnose).

PREREG_entity_g2_window.md par.5b, Absatz "Rollenbezogene Auslastungssonde" (registriert VOR Bau und Lauf).
Frage: braucht die Policy im Akteur-Turm bzw. der Wert im Kritiker-Turm von g2-b30 nur einen Teil der
Breite von Rumpf und Fusion, und nutzen beide Koepfe dieselben oder verschiedene Einheiten? Die erste
Sonde (`entity_capacity_probe.py`) misst nur die Varianz der Aktivierungen, nicht, welcher Kopf sie liest.

Eigene Datei statt Umbau der ersten Sonde; Schichtnamen und Abgriffspunkte kommen aus deren
`capture_specs`, die Zeilenziehung aus deren `sample_rows`, die Haelften aus
`round_block_probe.file_halves` (Seed 20261201, wie A1), Bootstrap und KI aus `round_seam_metric`.

Je Checkpoint (an JEDEM Netz beide Rollen, damit "Rolle" und "Netzstand" getrennt lesbar sind):
1. Auswahlhaelfte, ohne Gradient: Mittelwert jeder Einheit je Schicht.
2. Auswahlhaelfte, mit Gradient: Wichtigkeit je Einheit und Rolle =
   Mittel ueber die Zeilen der Rolle von |Gradient mal zentrierte Aktivierung| (Taylor-Schaetzung erster
   Ordnung des Verlustanstiegs, wenn die Einheit in dieser Zeile auf ihren Mittelwert gesetzt wird).
   Policy-Rolle: Kreuzentropie gegen das Policy-Ziel (maskierte log_softmax, Gewicht pol_w, wie
   train.py:570-586); Wert-Rolle: Verlust des Wert-Hauptkopfs (`margin_logits`, zerlegte Kreuzentropie
   mit lambda je Runde wie im Training, `margin_dist.margin_dist_decomposed_ce`, Gewicht value_weights).
3. Pruefhaelfte: unveraendertes Netz, dann je Schicht einzeln UND "Rumpf und Fusion gemeinsam" die
   25 / 50 / 75 % unwichtigsten Einheiten (je Rangfolge Policy und Wert) per Hook auf ihren Mittelwert
   aus der Auswahlhaelfte, ohne Nachtraining. Je Runde R1-R5, R3-R5 und gesamt: Policy-Verlust,
   KL(unveraendert || abladiert) der Policy, Brier des Wert-Hauptkopfs, als gepaarte Differenz zum
   unveraenderten Netz auf denselben Zeilen, KI 95 % per Datei-Bootstrap (1000 Ziehungen, fester Seed).
4. Kreuzprobe (Rangfolge der einen Rolle, Schaden der anderen, gepaart gegen die eigene Rangfolge) und
   Jaccard der wichtigsten 50 % beider Rangfolgen je Schicht.
5. Leseregel als Code (Regeln 1-3 der Registrierung), je Netz und ueber beide Seeds.
6. Nutzungskarte der Breite (PREREG_entity_g2_window.md, Absatz "Nutzungskarte der Breite", Diagnose
   ohne Verdikt; abschaltbar mit --no-usage-map, Standard an; eigener Schluessel `usage_map` je
   Netz, Punkte 1-5 bleiben unveraendert): Verbraucher policy, value, points, opp_points (falls
   vorhanden), Rundenbloecke (falls vorhanden, je Block die Zeilen seiner Runde). Wichtigkeit je
   Einheit und Verbraucher wie in 2., zusaetzlich je Runde und je Phase (Drafting/Tiling aus der
   Sicht-Phase P.7 im Flachvektor). Je Schicht: Traegermenge (90 %), effektive Einheitenzahl,
   Klassen je Einheit, Jaccard und Spearman je Verbraucherpaar, Traegermengen je Runde und Phase;
   Gegenprobe auf der Pruefhaelfte (Mittelwert-Ablation jeder Klasse ab 2 % der Breite und jeder
   Traegermenge) mit dem Urteil "Karte bestaetigt / nicht bestaetigt" je Schicht.
   Tuerme-Netz (g2-b35): die Sonde schaltet `detach_value_base` nur fuer die Wichtigkeit der Karte
   aus; die Karte misst dort, was der Wert-Turm LIEST, nicht was er formt.

7. Zweig-Ablation (PREREG_entity_g4_experiment_plan.md par.6/par.8 Nr. 1, Diagnose ohne Verdikt; --branch-ablation,
   Standard aus; --branch-only rechnet NUR sie): je Netz, ohne Nachtraining, (rumpf) der Ausgang des Entity-Rumpfs
   (`trunk.flat`, vor Abflachen und Fusion), (flach_zweig) der Ausgang des Flach-Zweigs (`flat_branch.relu`), (beide)
   als Kontrolle, je GANZ auf den Mittelwert aus der Auswahlhaelfte. Auswertung wie Punkt 3 (je Runde R1-R5, R3-R5,
   gesamt; `brier_leaf` ist auf R1-R4 der Brier des Rundenblocks der Runde). Schluessel `branch_ablation` je Netz.

Speicher: die Aktivierungen leben nur je Batch; gehalten werden Summen je Einheit, je Zeile wenige
Skalare und die Log-Policy des unveraenderten Netzes auf der Pruefhaelfte (Zeilen x Aktionen, float32).

Aufruf (exklusiv, GPU; Dauer ungemessen):
    python -X utf8 -u tools/probes/entity_role_ablation_probe.py --device cuda
Tests (CPU, ohne Modelldateien):
    python -m pytest tools/tests/test_entity_role_ablation_probe.py
"""
from __future__ import annotations

import argparse
import json
import math
import os
import re
import sys
import time
from pathlib import Path
from types import SimpleNamespace

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "engine" / "py"))
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "tools" / "probes"))

import numpy as np  # noqa: E402

from entity_capacity_probe import DEFAULT_ENV, DEFAULT_VAL_LIST, ROUNDS, capture_specs, sample_rows  # noqa: E402
from round_block_probe import CHECK_FOLD, HALVES_SEED, SELECTION_FOLD, file_halves  # noqa: E402

PREREG = "PREREG_entity_g2_window.md par.5b, Absatz 'Rollenbezogene Auslastungssonde' (Diagnose)"

# Netze der Registrierung: Akteur g2-b25sN (Policy-Epoche 7 mit A1), Kritiker g2-b28sN (Epoche 2 mit A1).
DEFAULT_CHECKPOINTS = ("models/alphazero_g2-b25s1.pth", "models/alphazero_g2-b25s2.pth",
                       "models/alphazero_g2-b28s1.pth", "models/alphazero_g2-b28s2.pth")
DEFAULT_NET_ROLES = ("actor", "actor", "critic", "critic")
DEFAULT_NET_SEEDS = (1, 2, 1, 2)

ROLES = ("policy", "value")
FRACTIONS = (0.25, 0.50, 0.75)
VERDICT_FRACTION = 0.50

# Festlegung: Zeilen je Runde und Haelfte. 4.000 wie die erste Sonde (dort 20.000 Zeilen je Netz, rund
# 14 s je Netz auf der GPU inklusive gestreamter Kovarianz); hier je Haelfte 20.000 Zeilen.
DEFAULT_ROWS_PER_ROUND = 4000
# Festlegung: Ziehungs-Seeds je Haelfte (die Haelften selbst: HALVES_SEED = 20261201 wie A1).
SAMPLE_SEED_SELECTION = 20261205
SAMPLE_SEED_CHECK = 20261206
BOOTSTRAP_SEED = 20261201
BOOTSTRAP_DRAWS = 1000

# Schwellen der Leseregel (GESETZT in der Registrierung, nicht hergeleitet).
POLICY_LOSS_MAX_RISE = 0.005     # Einheit wie policy_val_loss (nats je policy-gewichteter Zeile)
BRIER_R345_MAX_RISE = 0.002      # Brier des Wert-Hauptkopfs, Zeilen der Runden 3-5 gepoolt
JACCARD_MAX = 0.25               # obere Haelften beider Rangfolgen; bei Unabhaengigkeit 1/3
JACCARD_INDEPENDENT = 1.0 / 3.0

# Festlegung: Schichten der Ablation (Namen wie entity_capacity_probe.capture_specs).
# Rumpf-Bloecke = Ausgang jedes Blocks (Residualstrom, Einheit = Kanal), abgeflachter Ausgang
# (Abschluss-LN je Zeile, Einheit = Token x Kanal), Flach-Zweig, Fusion 1 und 2 (Einheit = Neuron).
TRUNK_BLOCK_PATTERN = re.compile(r"^trunk\.block\d+\.out$")
FIXED_LAYERS = ("trunk.flat", "flat_branch.relu", "fusion.relu1", "fusion.relu2")
FUSION_LAYERS = ("fusion.relu1", "fusion.relu2")
# Festlegung "Rumpf und Fusion gemeinsam" (Leseregel 1): alle Blockausgaenge plus Fusion 1 und 2, je mit
# ihrer EIGENEN Rangfolge und demselben Anteil. Nicht dabei: der abgeflachte Ausgang (eine Ablation je
# Token x Kanal entspricht keiner schmaleren Breite und laege auf dem Ausgang des letzten Blocks) und der
# Flach-Zweig (weder Rumpf noch Fusion).
COMBINED_NAME = "trunk_and_fusion"
# Wert-Fusion des Tuerme-Netzes (nur Einzelschicht-Konfigurationen; "Rumpf und Fusion gemeinsam"
# bleibt wie registriert, dort ist `fusion` beim Tuerme-Netz die Policy-Fusion).
VALUE_FUSION_PREFIX = "value_fusion"

# Festlegung Einheit bei Token-Schichten: Kanal; die Ablation setzt den Kanal in ALLEN 36 Token auf
# seinen Mittelwert (ueber Zeilen und Token). Wichtigkeit je Zeile = |Mittel ueber die Token von
# g * (a - mu)|, also der Betrag NACH der Token-Mittelung (genau die Taylor-Schaetzung dieser Ablation,
# geteilt durch 36).
TOKEN_IMPORTANCE_REDUCTION = "abs_of_token_mean"

# Festlegung Entscheidung je Netz gegen eine Schwelle: "erfuellt", wenn die obere KI-Grenze der
# gepaarten Differenz <= Schwelle; "verfehlt", wenn die untere KI-Grenze > Schwelle; sonst "unklar".
# Ueber die Seeds: beide "erfuellt" -> "zutreffend", beide "verfehlt" -> "nicht zutreffend", sonst
# "nicht entschieden".
MET, MISSED, UNCLEAR = "erfuellt", "verfehlt", "unklar"
HOLDS, FAILS, UNDECIDED = "zutreffend", "nicht zutreffend", "nicht entschieden"

ROW_SETS = {"R1": (1,), "R2": (2,), "R3": (3,), "R4": (4,), "R5": (5,), "R3-R5": (3, 4, 5),
            "gesamt": ROUNDS}


# ---------------------------------------------------------------------------
# Schichten, Einheiten, Rangfolgen
# ---------------------------------------------------------------------------

def ablation_specs(model) -> dict:
    """{Schichtname: (Modul, Art)} der Ablationsschichten. Art: 'token' (Ausgang [B, T, C], Einheit =
    Kanal), 'token_flat' (Abschluss-LN [B, T, C] als [B, T*C], Einheit = Token x Kanal), 'row' ([B, H])."""
    out = {}
    for name, mod, kind, _relu in capture_specs(model):
        if TRUNK_BLOCK_PATTERN.match(name):
            out[name] = (mod, "token")
        elif name == "trunk.flat":
            out[name] = (mod, "token_flat")
        elif name in FIXED_LAYERS:
            out[name] = (mod, "row")
    # Tuerme-Netz (g2-b35): die Wert-Fusion als zusaetzliche Schichten (capture_specs kennt sie
    # nicht); Name wie fusion.reluN. Gemeinsame Netze haben kein `value_fusion`: Bestand.
    value_fusion = getattr(model, VALUE_FUSION_PREFIX, None)
    if value_fusion is not None:
        import torch.nn as nn
        relus = [m for m in value_fusion if isinstance(m, nn.ReLU)]
        for j, m in enumerate(relus):
            out[f"{VALUE_FUSION_PREFIX}.relu{j + 1}"] = (m, "row")
    missing = [n for n in FIXED_LAYERS if n not in out]
    if missing or not any(TRUNK_BLOCK_PATTERN.match(n) for n in out):
        raise ValueError(f"Ablationsschichten fehlen: {missing or 'Rumpf-Bloecke'}")
    return out


def combined_layers(names) -> list:
    return [n for n in names if TRUNK_BLOCK_PATTERN.match(n)] + [n for n in FUSION_LAYERS if n in names]


def unit_text(kind: str) -> str:
    return {"token": "Kanal (ueber die 36 Token gemittelt, Ablation in allen Token)",
            "token_flat": "Token x Kanal des abgeflachten Rumpf-Ausgangs",
            "row": "Neuron"}[kind]


def n_select(n_units: int, fraction: float) -> int:
    """Zahl der Einheiten zu einem Anteil, kaufmaennisch gerundet."""
    return int(math.floor(fraction * n_units + 0.5))


def least_important_units(importance, fraction: float) -> np.ndarray:
    """Indizes der `fraction` unwichtigsten Einheiten (aufsteigend nach Wichtigkeit, Gleichstand nach
    Index), sortiert zurueckgegeben."""
    imp = np.asarray(importance, dtype=np.float64)
    order = np.argsort(imp, kind="stable")
    return np.sort(order[:n_select(imp.size, fraction)])


def top_units(importance, fraction: float) -> np.ndarray:
    """Indizes der `fraction` wichtigsten Einheiten (absteigend, Gleichstand nach Index), sortiert."""
    imp = np.asarray(importance, dtype=np.float64)
    order = np.argsort(-imp, kind="stable")
    return np.sort(order[:n_select(imp.size, fraction)])


def jaccard(a, b) -> float | None:
    sa, sb = set(int(x) for x in a), set(int(x) for x in b)
    union = sa | sb
    return None if not union else len(sa & sb) / len(union)


def unit_mask(n_units: int, idx) -> np.ndarray:
    m = np.zeros(n_units, dtype=bool)
    m[np.asarray(idx, dtype=np.int64)] = True
    return m


# ---------------------------------------------------------------------------
# Mittelwert-Ablation per Hook
# ---------------------------------------------------------------------------

def apply_mean_ablation(out, kind: str, mask, mean):
    """Setzt die Einheiten mit mask=True auf `mean` (exakt: torch.where), alle anderen bleiben bitgleich.
    `mask` bool [n_units], `mean` [n_units], beide auf dem Geraet von `out`."""
    import torch
    mean = mean.to(device=out.device, dtype=out.dtype)
    mask = mask.to(device=out.device)
    if kind == "token":
        return torch.where(mask.view(1, 1, -1), mean.view(1, 1, -1), out)
    if kind == "token_flat":
        b, t, c = out.shape
        return torch.where(mask.view(1, t, c), mean.view(1, t, c), out)
    if kind == "row":
        return torch.where(mask.view(1, -1), mean.view(1, -1), out)
    raise ValueError(f"unbekannte Art {kind!r}")


class MeanAblationHooks:
    """Forward-Hooks, die je Schicht die gewaehlten Einheiten auf ihren Mittelwert setzen.
    `plan`: {Schichtname: bool-Maske [n_units]}; `means`: {Schichtname: Mittelwerte [n_units]}."""

    def __init__(self, specs: dict, plan: dict, means: dict, device):
        import torch
        self.handles = []
        for name, mask in plan.items():
            mod, kind = specs[name]
            m_t = torch.as_tensor(np.asarray(mask, dtype=bool), device=device)
            mu_t = torch.as_tensor(np.asarray(means[name], dtype=np.float32), device=device)
            self.handles.append(mod.register_forward_hook(self._hook(kind, m_t, mu_t)))

    @staticmethod
    def _hook(kind, mask, mean):
        def fn(_mod, _inp, out):
            return apply_mean_ablation(out, kind, mask, mean)
        return fn

    def remove(self) -> None:
        for h in self.handles:
            h.remove()
        self.handles = []

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.remove()


class ActivationTap:
    """Forward-Hooks, die die Ausgaenge der Ablationsschichten MIT Graph festhalten (nur fuer den
    laufenden Batch)."""

    def __init__(self, specs: dict):
        self.out = {}
        self.handles = [mod.register_forward_hook(self._hook(name)) for name, (mod, _k) in specs.items()]

    def _hook(self, name):
        def fn(_mod, _inp, out):
            self.out[name] = out
        return fn

    def remove(self) -> None:
        for h in self.handles:
            h.remove()


def unit_sums(act, kind: str):
    """(Summe je Einheit [n_units] float64 numpy, Zahl der Stichproben) einer Aktivierung."""
    a = act.detach().double()
    if kind == "token":
        return a.sum(dim=(0, 1)).cpu().numpy(), int(a.shape[0] * a.shape[1])
    if kind == "token_flat":
        return a.reshape(a.shape[0], -1).sum(dim=0).cpu().numpy(), int(a.shape[0])
    return a.sum(dim=0).cpu().numpy(), int(a.shape[0])


def importance_rows(grad, act, mean, kind: str):
    """|g * (a - mu)| je Zeile und Einheit [B, n_units] (float64, Torch, auf dem Geraet von `act`).
    `grad` = Gradient des GEWICHTETEN Summenverlusts. Je Zeile gueltig, weil die Zeilen im
    eval-Modus unabhaengig sind (BatchNorm mit Laufstatistik, Attention und LayerNorm je Zeile,
    neural_net.py:2306-2363): der Gradient der Summe nach a_i ist w_i * dL_i/da_i."""
    import torch
    mu = torch.as_tensor(np.asarray(mean), device=act.device, dtype=torch.float64)
    g = grad.double()
    a = act.detach().double()
    if kind == "token":
        return (g * (a - mu.view(1, 1, -1))).mean(dim=1).abs()      # [B, C], Mittel ueber Token
    if kind == "token_flat":
        b = a.shape[0]
        return (g.reshape(b, -1) * (a.reshape(b, -1) - mu.view(1, -1))).abs()
    return (g * (a - mu.view(1, -1))).abs()


def importance_contribution(grad, act, mean, kind: str):
    """Summe ueber die Zeilen des Batches von |g * (a - mu)| je Einheit [n_units] (float64 numpy).
    `grad` = Gradient des GEWICHTETEN Summenverlusts (also schon mal Zeilengewicht)."""
    return importance_rows(grad, act, mean, kind).sum(dim=0).cpu().numpy()


# ---------------------------------------------------------------------------
# Verluste je Zeile
# ---------------------------------------------------------------------------

def masked_log_policy(policy_logits, legal_mask):
    """Maskierte log_softmax wie train.py:570-571."""
    import torch.nn.functional as F
    return F.log_softmax(policy_logits + (legal_mask - 1) * 1e9, dim=1)


def policy_row_loss(policy_logits, legal_mask, target_p):
    """Kreuzentropie je Zeile gegen das Policy-Ziel (train.py:573)."""
    import torch
    return -torch.sum(target_p * masked_log_policy(policy_logits, legal_mask), dim=1)


def policy_row_kl(base_logp, logp, legal_mask):
    """KL(unveraendert || abladiert) je Zeile, nur ueber legale Aktionen."""
    import torch
    p = base_logp.exp()
    term = torch.where(legal_mask > 0, p * (base_logp - logp), torch.zeros_like(p))
    return term.sum(dim=1)


def value_row_loss(margin_logits, m_eff, m_now, outcome, k_min: int, k_max: int, residual: bool,
                   side_mix=None):
    """(Verlust je Zeile, gueltig je Zeile) des Wert-Hauptkopfs wie margin_dist.margin_dist_loss
    (ohne Mittelung): Zielbereich aus M* und m_now, zerlegte Kreuzentropie mit `side_mix`.
    m_now wird an ungueltigen Zeilen auf 0 gesetzt, damit kein NaN in den Gradienten laeuft."""
    import torch
    import torch.nn.functional as F
    from margin_dist import margin_dist_decomposed_ce, margin_target_bins
    m_now = torch.where(torch.isfinite(m_now), m_now, torch.zeros_like(m_now))
    idx, valid = margin_target_bins(m_eff, m_now, outcome, k_min, k_max, residual)
    idx = idx.to(margin_logits.device)
    valid = valid.to(margin_logits.device)
    if side_mix is None:
        ce = F.cross_entropy(margin_logits, idx, reduction="none")
    else:
        ce = margin_dist_decomposed_ce(margin_logits, idx, m_now, k_min, k_max, residual,
                                       side_mix.to(margin_logits.device))
    return ce, valid


# ---------------------------------------------------------------------------
# Daten je Haelfte
# ---------------------------------------------------------------------------

class HalfCache:
    """Gezogene Zeilen einer Haelfte, als Batches auf der CPU (Planes und Masken entpackt), plus
    Zeilenfelder als numpy: Runde, lokale Dateiposition, Policy-Gewicht, Brier-Maske."""

    def __init__(self, batches: list, rounds, file_pos, n_files: int, policy_w, brier_mask, outcome,
                 phase=None, phase_report=None):
        self.batches = batches
        self.rounds = np.asarray(rounds)
        self.file_pos = np.asarray(file_pos, dtype=np.int64)
        self.n_files = int(n_files)
        self.policy_w = np.asarray(policy_w, dtype=np.float64)
        self.brier_mask = np.asarray(brier_mask, dtype=bool)
        self.outcome = np.asarray(outcome, dtype=np.float64)
        self.n = int(self.rounds.size)
        # Nutzungskarte: Phasen-Code je Zeile (PHASES), None = Phase nicht verfuegbar.
        self.phase = None if phase is None else np.asarray(phase, dtype=np.int64)
        self.phase_report = phase_report or {"verfuegbar": self.phase is not None}

    def counts(self) -> dict:
        out = {}
        for key, rs in ROW_SETS.items():
            s = np.isin(self.rounds, rs)
            out[key] = {"zeilen": int(s.sum()),
                        "policy_zeilen": int((s & (self.policy_w > 0)).sum()),
                        "policy_gewicht": float(self.policy_w[s].sum()),
                        "brier_zeilen": int((s & self.brier_mask).sum()),
                        "dateien_mit_zeilen": int(np.unique(self.file_pos[s]).size)}
        return out


def narrow_policy_width(cache, width: int) -> dict:
    """Policy-Ziel und Legalmaske auf die Breite eines SCHMALEREN Netzes kuerzen (in place).

    Anlass 2026-12-13: `NUM_ACTIONS` ist seit dem Netz-Tiling S1 451 (config.py:85, Zell-IDs 415..450 additiv neben
    274..327), g2-b87 hat 415 Aktionen. Ein 415er-Netz sieht die Zell-IDs nicht; gekuerzt wird nur, wenn das Ziel
    dort KEINE Masse traegt (sonst Abbruch). Legale Zell-IDs in der Maske fallen weg -- genau die Sicht des
    415er-Netzes, dessen Tiling ueber 274..327 laeuft. Rueckgabe: Zaehlung fuer das Artefakt."""
    dropped_mass, dropped_legal, rows = 0.0, 0, 0
    for b in cache.batches:
        tp, mk = b["target_p"], b["masks"]
        if tp.shape[1] <= width:
            continue
        dropped_mass += float(tp[:, width:].abs().sum())
        dropped_legal += int((mk[:, width:] > 0).sum())
        rows += int(tp.shape[0])
        b["target_p"], b["masks"] = tp[:, :width].contiguous(), mk[:, :width].contiguous()
    if dropped_mass > 1e-6:
        raise SystemExit(f"ABBRUCH: Policy-Ziel traegt {dropped_mass:.4g} Masse jenseits Breite {width}")
    return {"breite_netz": width, "zeilen_gekuerzt": rows, "legale_eintraege_entfernt": dropped_legal,
            "zielmasse_entfernt": dropped_mass}


def build_half_cache(ds, rows, file_pos_local, n_files, batch_size, exclude_round5: bool):
    import torch
    from neural_net import unpack_masks_batch, unpack_planes_batch
    batches = []
    for a in range(0, rows.size, batch_size):
        idx = torch.as_tensor(rows[a:a + batch_size], dtype=torch.long)
        planes = ds.get_batch(idx)[0]
        masks = ds.masks[idx]
        if ds.bitpacked:
            planes = unpack_planes_batch(planes)
            masks = unpack_masks_batch(masks)
        vw = (ds.value_weights[idx].float().view(-1) if ds.value_weights is not None
              else torch.ones(idx.numel()))
        # Nutzungskarte: Ziele der Zusatzkoepfe in der Feldfolge von MosaicDataset.__getitem__
        # (corpus_dataset.py:2609-2616; train.py:668-669 targets_points, targets_opp_points, s_opp_mask).
        extra = {"points": _field_rows(ds, "points_forecast", idx),
                 "opp_points": _field_rows(ds, "opp_points_forecast", idx),
                 "opp_mask": _field_rows(ds, "opp_points_mask", idx), "phase": None}
        batches.append({**extra,
            "planes": planes, "states": ds.states[idx], "masks": masks,
            "target_p": ds.policies[idx].float(), "pol_w": ds.policy_weights[idx].float().view(-1),
            "rounds": ds.rounds[idx].long().view(-1), "outcome": ds.wdl_outcome[idx].float().view(-1),
            "vw": vw, "m_eff": ds.margin_eff_final[idx].float().view(-1),
            "m_now": ds.margin_now[idx].float().view(-1),
            "side_mix": (ds.margin_side_mix[idx].float() if getattr(ds, "margin_side_mix", None) is not None
                         else None)})
    rounds = ds.rounds.numpy().astype(int).reshape(-1)[rows]
    pol_w = ds.policy_weights.float().view(-1).numpy()[rows].astype(np.float64)
    if exclude_round5:
        pol_w = pol_w * (rounds != 5)
    outcome = ds.wdl_outcome.float().view(-1).numpy()[rows].astype(np.float64)
    vw = (ds.value_weights.float().view(-1).numpy()[rows] if ds.value_weights is not None
          else np.ones(rows.size))
    m_eff = ds.margin_eff_final.double().view(-1).numpy()[rows]
    brier_mask = (outcome >= 0) & (vw > 0) & np.isfinite(m_eff)
    # Nutzungskarte: Phase je Zeile aus dem Flachvektor (Sicht-Phase P.7), je Batch abgelegt.
    phase, phase_report = phase_codes_from_states(
        np.concatenate([b["states"].float().numpy() for b in batches]) if batches else np.zeros((0, 0)))
    if phase is not None:
        pos = 0
        for b in batches:
            m = int(b["states"].shape[0])
            b["phase"] = torch.as_tensor(phase[pos:pos + m], dtype=torch.long)
            pos += m
    return HalfCache(batches, rounds, file_pos_local, n_files, pol_w, brier_mask, outcome,
                     phase=phase, phase_report=phase_report)


def _field_rows(ds, name: str, idx):
    """Zeilen eines optionalen Datensatzfelds als float [B], None wenn das Feld fehlt."""
    t = getattr(ds, name, None)
    return None if t is None else t[idx].float().view(-1)


def to_device(b: dict, device) -> dict:
    return {k: (None if v is None else v.to(device)) for k, v in b.items()}


def batch_policy_w(b: dict, exclude_round5: bool):
    w = b["pol_w"].float()
    if exclude_round5:
        w = w * (b["rounds"] != 5).float()
    return w


# ---------------------------------------------------------------------------
# Durchlaeufe
# ---------------------------------------------------------------------------

def heads_of(model, b: dict):
    from neural_net import named_outputs
    return named_outputs(model, model(b["planes"].float(), b["states"].float()))


def compute_means(model, cache: HalfCache, specs: dict, device) -> dict:
    """Mittelwert je Einheit und Schicht ueber die Auswahlhaelfte (Token-Schicht: ueber Zeilen und
    Token)."""
    import torch
    tap = ActivationTap(specs)
    sums, counts = {}, {}
    try:
        with torch.no_grad():
            for b in cache.batches:
                heads_of(model, to_device(b, device))
                for name, (_m, kind) in specs.items():
                    s, n = unit_sums(tap.out[name], kind)
                    sums[name] = sums.get(name, 0.0) + s
                    counts[name] = counts.get(name, 0) + n
                tap.out.clear()
    finally:
        tap.remove()
    return {name: sums[name] / max(1, counts[name]) for name in specs}


def compute_importance(model, cache: HalfCache, specs: dict, means: dict, device, role_losses: dict):
    """Wichtigkeit je Rolle, Schicht und Einheit: Summe |g (a - mu)| / Summe Zeilengewicht der Rolle.
    `role_losses`: {Rolle: fn(heads, batch) -> (Verlust je Zeile, Gewicht je Zeile)}."""
    import torch
    names = list(specs)
    imp = {r: {n: 0.0 for n in names} for r in role_losses}
    wsum = {r: 0.0 for r in role_losses}
    nrows = {r: 0 for r in role_losses}
    tap = ActivationTap(specs)
    try:
        with torch.enable_grad():
            for b in cache.batches:
                bd = to_device(b, device)
                heads = heads_of(model, bd)
                acts = [tap.out[n] for n in names]
                roles = list(role_losses)
                for ri, role in enumerate(roles):
                    loss_rows, w_rows = role_losses[role](heads, bd)
                    w_rows = w_rows.detach().float()
                    total = (loss_rows * w_rows).sum()
                    wsum[role] += float(w_rows.sum().item())
                    nrows[role] += int((w_rows > 0).sum().item())
                    grads = torch.autograd.grad(total, acts, retain_graph=ri + 1 < len(roles),
                                                allow_unused=True)
                    for n, a, g in zip(names, acts, grads):
                        if g is None:
                            continue
                        imp[role][n] = imp[role][n] + importance_contribution(g, a, means[n], specs[n][1])
                tap.out.clear()
    finally:
        tap.remove()
    out = {}
    for role in role_losses:
        out[role] = {n: (np.asarray(imp[role][n], dtype=np.float64) / wsum[role] if wsum[role] > 0
                         else np.zeros_like(np.asarray(means[n], dtype=np.float64)))
                     for n in names}
    return out, wsum, nrows


def forward_rows(model, cache: HalfCache, device, exclude_round5: bool, base_logp=None, keep_logp=False):
    """Je Zeile der Haelfte: Policy-Kreuzentropie, Quadratfehler des Wert-Hauptkopfs (und, bei A1, des
    gelesenen Werts), mit `base_logp` die KL zum unveraenderten Netz; mit `keep_logp` die Log-Policy."""
    import torch
    n = cache.n
    ce = np.zeros(n)
    sq_main = np.zeros(n)
    sq_leaf = None
    kl = np.zeros(n) if base_logp is not None else None
    logp_all = None
    pos = 0
    with torch.no_grad():
        for b in cache.batches:
            bd = to_device(b, device)
            heads = heads_of(model, bd)
            pol = heads["policy"]
            if pol.shape[1] != bd["masks"].shape[1]:
                raise SystemExit(f"ABBRUCH: Policy-Breite {pol.shape[1]} != Masken-Breite "
                                 f"{bd['masks'].shape[1]}")
            masks = bd["masks"].float()
            logp = masked_log_policy(pol.float(), masks)
            m = int(pol.shape[0])
            j = slice(pos, pos + m)
            ce[j] = (-torch.sum(bd["target_p"] * logp, dim=1)).double().cpu().numpy()
            y = bd["outcome"].clamp(min=0.0)
            vp_main = heads.get("value_p_main", heads.get("value_p")).float().view(-1)
            sq_main[j] = ((vp_main - y) ** 2).double().cpu().numpy()
            if "value_p_main" in heads:
                if sq_leaf is None:
                    sq_leaf = np.zeros(n)
                sq_leaf[j] = ((heads["value_p"].float().view(-1) - y) ** 2).double().cpu().numpy()
            if base_logp is not None:
                kl[j] = policy_row_kl(base_logp[j].to(device), logp, masks).double().cpu().numpy()
            if keep_logp:
                if logp_all is None:
                    logp_all = torch.empty((n, pol.shape[1]), dtype=torch.float32)
                logp_all[j] = logp.float().cpu()
            pos += m
    return {"ce": ce, "sq_main": sq_main, "sq_leaf": sq_leaf, "kl": kl, "logp": logp_all}


# ---------------------------------------------------------------------------
# Statistik
# ---------------------------------------------------------------------------

def paired_summary(abl, base, weights, select, file_pos, n_files: int, boot_idx) -> dict:
    """Gewichtetes Mittel unter Ablation, ohne, und die gepaarte Differenz (dieselben Zeilen) mit
    Datei-Bootstrap. `base=None`: Differenz gegen 0 (KL). Rueckgabe mit n und Gewichtssumme."""
    from round_seam_metric import diff_summary
    s = np.asarray(select, dtype=bool) & (np.asarray(weights) > 0)
    fp = np.asarray(file_pos)[s]
    w = np.asarray(weights, dtype=np.float64)[s]
    a = np.asarray(abl, dtype=np.float64)[s]
    bse = np.zeros_like(a) if base is None else np.asarray(base, dtype=np.float64)[s]
    num_a = np.bincount(fp, weights=a * w, minlength=n_files)
    num_b = np.bincount(fp, weights=bse * w, minlength=n_files)
    den = np.bincount(fp, weights=w, minlength=n_files)
    out = {"n_zeilen": int(s.sum()), "gewicht": float(w.sum()),
           "dateien_mit_zeilen": int((den > 0).sum())}
    if den.sum() <= 0:
        out.update({"ohne": None, "mit": None, "diff": None, "ci95": None, "sig_pos": False,
                    "sig_neg": False})
        return out
    point = float((num_a.sum() - num_b.sum()) / den.sum())
    d_den = den[boot_idx].sum(axis=1)
    with np.errstate(divide="ignore", invalid="ignore"):
        draws = np.where(d_den > 0, (num_a - num_b)[boot_idx].sum(axis=1) / d_den, np.nan)
    out.update({"ohne": None if base is None else float(num_b.sum() / den.sum()),
                "mit": float(num_a.sum() / den.sum())})
    out.update(diff_summary(point, draws))
    return out


def ablation_summary(abl: dict, base: dict, cache: HalfCache, boot_idx) -> dict:
    """Je Zeilenmenge (R1-R5, R3-R5, gesamt) die vier Kennzahlen als gepaarte Differenz."""
    out = {}
    ones = cache.brier_mask.astype(np.float64)
    for key, rs in ROW_SETS.items():
        sel = np.isin(cache.rounds, rs)
        res = {"policy_loss": paired_summary(abl["ce"], base["ce"], cache.policy_w, sel, cache.file_pos,
                                             cache.n_files, boot_idx),
               "policy_kl": paired_summary(abl["kl"], None, cache.policy_w, sel, cache.file_pos,
                                           cache.n_files, boot_idx),
               "brier_main": paired_summary(abl["sq_main"], base["sq_main"], ones, sel, cache.file_pos,
                                            cache.n_files, boot_idx)}
        if abl.get("sq_leaf") is not None and base.get("sq_leaf") is not None:
            res["brier_leaf"] = paired_summary(abl["sq_leaf"], base["sq_leaf"], ones, sel, cache.file_pos,
                                               cache.n_files, boot_idx)
        out[key] = res
    return out


def cross_summary(rows_by_rank: dict, cache: HalfCache, boot_idx) -> dict:
    """Kreuzprobe bei einem Anteil: Schaden an der Rolle X unter der Rangfolge der ANDEREN Rolle minus
    unter X' eigener Rangfolge, gepaart. Positiv = die fremde Rangfolge schadet X staerker."""
    ones = cache.brier_mask.astype(np.float64)
    out = {}
    for key, rs in ROW_SETS.items():
        sel = np.isin(cache.rounds, rs)
        out[key] = {
            "policy_loss_value_rank_minus_policy_rank": paired_summary(
                rows_by_rank["value"]["ce"], rows_by_rank["policy"]["ce"], cache.policy_w, sel,
                cache.file_pos, cache.n_files, boot_idx),
            "brier_main_policy_rank_minus_value_rank": paired_summary(
                rows_by_rank["policy"]["sq_main"], rows_by_rank["value"]["sq_main"], ones, sel,
                cache.file_pos, cache.n_files, boot_idx)}
    return out


# ---------------------------------------------------------------------------
# Leseregel
# ---------------------------------------------------------------------------

def threshold_level(summary: dict | None, threshold: float) -> str:
    """Eine gepaarte Differenz gegen eine Schwelle (siehe MET/MISSED/UNCLEAR)."""
    if not summary or summary.get("ci95") is None:
        return UNCLEAR
    lo, hi = summary["ci95"]
    if hi <= threshold:
        return MET
    if lo > threshold:
        return MISSED
    return UNCLEAR


def combine_seeds(levels) -> str:
    levels = list(levels)
    if levels and all(x == MET for x in levels):
        return HOLDS
    if levels and all(x == MISSED for x in levels):
        return FAILS
    return UNDECIDED


ROLE_METRIC = {"policy": ("policy_loss", "gesamt", POLICY_LOSS_MAX_RISE),
               "value": ("brier_main", "R3-R5", BRIER_R345_MAX_RISE)}


def rule1_net(ablation: dict, config: str = COMBINED_NAME) -> dict:
    """Regel 1 und 3 je Netz: bei VERDICT_FRACTION Ablation nach EIGENER Rangfolge in `config`."""
    out = {}
    for role in ROLES:
        metric, main_set, thr = ROLE_METRIC[role]
        res = ablation[config][role][str(VERDICT_FRACTION)]
        out[role] = {"kennzahl": metric, "schwelle": thr,
                     "hauptmenge": main_set, "stufe": threshold_level(res[main_set][metric], thr),
                     "diff": res[main_set][metric].get("diff"), "ci95": res[main_set][metric].get("ci95"),
                     "je_runde": {f"R{r}": threshold_level(res[f"R{r}"][metric], thr) for r in ROUNDS}}
    return out


def rule2_net(jaccards: dict, cross: dict) -> dict:
    """Regel 2 je Netz: Jaccard <= JACCARD_MAX in jeder Rumpf- und Fusionsschicht UND die Kreuzprobe
    (kombiniert, VERDICT_FRACTION) schadet beiden Rollen signifikant staerker als die eigene Rangfolge.
    "verfehlt", wenn ein Jaccard darueber liegt oder eine Kreuzprobe signifikant in die Gegenrichtung
    zeigt; "unklar" sonst."""
    layers = combined_layers(list(jaccards))
    jac_ok = all(jaccards[n] is not None and jaccards[n] <= JACCARD_MAX for n in layers)
    c_pol = cross["gesamt"]["policy_loss_value_rank_minus_policy_rank"]
    c_val = cross["R3-R5"]["brier_main_policy_rank_minus_value_rank"]
    if not jac_ok or c_pol.get("sig_neg") or c_val.get("sig_neg"):
        level = MISSED
    elif c_pol.get("sig_pos") and c_val.get("sig_pos"):
        level = MET
    else:
        level = UNCLEAR
    return {"stufe": level, "jaccard_je_schicht": {n: jaccards[n] for n in layers},
            "jaccard_ok": bool(jac_ok), "kreuz_policy_gesamt": c_pol, "kreuz_brier_r3_r5": c_val}


def verdicts_across_seeds(nets: list) -> dict:
    """Je Netzstand (Rolle des Netzes) die Regeln ueber die Seeds; "nicht entschieden", wenn die Seeds
    sich widersprechen oder ein Seed "unklar" ist."""
    out = {}
    for net_role in sorted({n["rolle_netz"] for n in nets}):
        group = [n for n in nets if n["rolle_netz"] == net_role]
        seeds = [n["seed"] for n in group]
        res = {"seeds": seeds}
        if len(group) < 2:
            res["hinweis"] = "weniger als zwei Seeds: Verdikt per Regel nicht moeglich"
        r1 = {}
        for role in ROLES:
            levels = [n["verdikte_netz"]["regel1"][role]["stufe"] for n in group]
            per_round = {f"R{r}": combine_seeds(n["verdikte_netz"]["regel1"][role]["je_runde"][f"R{r}"]
                                                for n in group) if len(group) >= 2 else UNDECIDED
                         for r in ROUNDS}
            r1[role] = {"verdikt": combine_seeds(levels) if len(group) >= 2 else UNDECIDED,
                        "stufen_je_seed": levels, "regel3_je_runde": per_round}
        lv2 = [n["verdikte_netz"]["regel2"]["stufe"] for n in group]
        res["regel1_halbe_breite"] = r1
        res["regel2_getrennte_einheiten"] = {"verdikt": combine_seeds(lv2) if len(group) >= 2 else UNDECIDED,
                                             "stufen_je_seed": lv2}
        out[net_role] = res
    return out


# ---------------------------------------------------------------------------
# Nutzungskarte der Breite (PREREG_entity_g2_window.md, Absatz "Nutzungskarte der Breite")
# ---------------------------------------------------------------------------

USAGE_MAP_PREREG = ("PREREG_entity_g2_window.md, Absatz 'Nutzungskarte der Breite' (Erweiterung der "
                    "rollenbezogenen Sonde, Diagnose ohne Verdikt)")
CARRIER_SHARE = 0.90            # GESETZT: Traegermenge = kleinste Menge mit 90 % der Wichtigkeit
CLASS_MIN_WIDTH_SHARE = 0.02    # GESETZT: Klassen ab 2 % der Breite gehen in die Gegenprobe
MAP_CONFIRMED = "Karte bestaetigt"
MAP_NOT_CONFIRMED = "Karte nicht bestaetigt"
NO_CONSUMER = "keiner"
# Phasen-Codes je Zeile. "sonstige" = Startsetzung, Wertung, Ende, Final oder kein Phasen-Bit.
PHASES = ("drafting", "tiling", "sonstige")
PHASE_CODE = {name: i for i, name in enumerate(PHASES)}
# Festlegung: Gleitkomma-Spielraum der 90-%-Schwelle (Summe exakt auf der Schwelle zaehlt als erreicht).
CARRIER_REL_TOL = 1e-12


def phase_codes_from_states(states) -> tuple:
    """(Phasen-Code je Zeile [N] int64 oder None, Bericht). Quelle: Abschnitt 16 P.7 des
    Flachvektors, One-Hot ueber die sechs Phasen (neural_net.py:567 "758-763 P.7", features.rs:530-535);
    Indextabelle und Toleranz aus tools/probes/value_residual_report.py (SIGHT_START, PHASE_OFFSET,
    PHASE_ORDER, INT_TOL, MIN_INPUT_SIZE). NICHT Index 1 (`phase_id / 3`, features.rs:1240-1247,
    1300): der legt Drafting, Startsetzung und Wertung zusammen. NICHT `pol_w`: das ist auch an
    Drafting-Zeilen 0 (Traeger-Manifest, policy_target_valid, corpus_dataset.py:2029-2069).
    Nicht verfuegbar (None), wenn der Vektor zu schmal ist, ein Bit nicht binaer ist, eine Zeile
    mehr als ein Bit traegt oder keine Zeile Drafting oder Tiling ist."""
    from value_residual_report import INT_TOL, MIN_INPUT_SIZE, PHASE_OFFSET, PHASE_ORDER, SIGHT_START
    s = np.asarray(states, dtype=np.float64)
    first = SIGHT_START + PHASE_OFFSET
    report = {"quelle": f"Flachvektor Spalten {first}-{first + len(PHASE_ORDER) - 1} (P.7 One-Hot "
                        f"{list(PHASE_ORDER)})", "verfuegbar": False}
    if s.ndim != 2 or s.shape[0] == 0 or s.shape[1] < MIN_INPUT_SIZE:
        report["grund"] = f"Flachvektor {s.shape}: P.7 braucht >= {MIN_INPUT_SIZE} Spalten und Zeilen"
        return None, report
    cols = s[:, first:first + len(PHASE_ORDER)]
    r = np.rint(cols)
    bad = (np.abs(cols - r) > INT_TOL) | (r < 0) | (r > 1)
    n_hot = r.sum(axis=1)
    if bad.any() or (n_hot > 1).any():
        report["grund"] = (f"P.7 nicht sauber: {int(bad.any(axis=1).sum())} Zeilen mit nicht binaerem Bit, "
                           f"{int((n_hot > 1).sum())} mit mehr als einem Bit")
        return None, report
    idx = r.argmax(axis=1)
    codes = np.full(s.shape[0], PHASE_CODE["sonstige"], dtype=np.int64)
    codes[(n_hot == 1) & (idx == PHASE_ORDER.index("drafting"))] = PHASE_CODE["drafting"]
    codes[(n_hot == 1) & (idx == PHASE_ORDER.index("tiling"))] = PHASE_CODE["tiling"]
    report["zeilen_je_p7_phase"] = {p: int(((n_hot == 1) & (idx == i)).sum()) for i, p in enumerate(PHASE_ORDER)}
    report["zeilen_ohne_bit"] = int((n_hot == 0).sum())
    report["zeilen_je_code"] = {p: int((codes == i).sum()) for i, p in enumerate(PHASES)}
    if report["zeilen_je_code"]["drafting"] == 0 and report["zeilen_je_code"]["tiling"] == 0:
        report["grund"] = "keine Zeile mit Phase Drafting oder Tiling"
        return None, report
    report["verfuegbar"] = True
    return codes, report


class ValueBaseGradient:
    """Kontext: beim Tuerme-Netz (`detach_value_base`) den Gradienten des Werts in die Basis
    zulassen, danach den vorigen Zustand wiederherstellen. Gemeinsame Netze: wirkungslos."""

    def __init__(self, model):
        self.model = model
        self.active = hasattr(model, "detach_value_base")
        self.had_instance_attr = "detach_value_base" in vars(model)
        self.prev = getattr(model, "detach_value_base", None)

    def __enter__(self):
        if self.active:
            self.model.detach_value_base = False
        return self

    def __exit__(self, *exc):
        if self.active:
            if self.had_instance_attr:
                self.model.detach_value_base = self.prev
            else:
                del self.model.detach_value_base


def value_like_weight(b: dict, exclude_round5: bool):
    """Gewicht der Wert-artigen Zusatzverluste wie `rw` in train.py:737 und 790-792: Wertgewicht
    (Wuerfelphase) mal, bei exclude_round5, Runde != 5."""
    w = b["vw"].float()
    if exclude_round5:
        w = w * (b["rounds"] != 5).float()
    return w


def points_row_loss(heads: dict, b: dict, model):
    """Verlust je Zeile des points-Kopfs wie im Training: mit Verteilungskopf die Kreuzentropie gegen
    das HL-Gauss-geglaettete Ziel (train.py:246-271 `points_dist_loss`, Aufruf train.py:948-950),
    sonst der Quadratfehler (train.py:951-954). Ziel `points_forecast` (train.py:668)."""
    import torch
    import torch.nn.functional as F
    from config import POINTS_DIST_SIGMA
    y = b["points"].float().view(-1)
    logits = heads.get("points_dist")
    if logits is None:
        return (heads["points"].float().view(-1) - y) ** 2
    logits = logits.float()
    edges = model.points_bin_edges.to(device=logits.device, dtype=logits.dtype)
    sigma = POINTS_DIST_SIGMA * (edges[1] - edges[0])
    cdf = 0.5 * (1.0 + torch.erf((edges.view(1, -1) - y.view(-1, 1)) / (sigma * math.sqrt(2.0))))
    probs = cdf[:, 1:] - cdf[:, :-1]
    probs = probs / probs.sum(dim=1, keepdim=True).clamp(min=1e-8)
    return -(probs * F.log_softmax(logits, dim=-1)).sum(dim=-1)


def make_usage_consumers(model, exclude_round5: bool) -> dict:
    """Verbraucher der Karte: {Name: fn(heads, batch, feat) -> (Verlust je Zeile, Gewicht je Zeile)}.
    `feat` = Ausgang des Moduls, das die Wert-Seite liest (mit Graph), oder None; nur die
    Rundenbloecke brauchen ihn (siehe unten).
    - policy, value: dieselben Verluste wie die Rollen (make_role_losses, value mit Beimischung).
    - points: points_row_loss, Gewicht value_like_weight.
    - opp_points (nur mit Kopf): Quadratfehler gegen opp_points_forecast, Gewicht opp_points_mask mal
      value_like_weight (train.py:967-971).
    - round_block1..4 (nur mit Bloecken): Block b sieht nur Zeilen seiner Runde, zerlegte
      Kreuzentropie mit derselben Maske, Beimischung und Wertgewicht wie der Hauptkopf
      (train.py:878-882, margin_dist.py:305-323), ohne die Trainings-Unterstichprobe (wie die
      Wert-Rolle). Das Netz rechnet die Bloecke auf `shared.detach()` (neural_net.py:2154-2157);
      die Sonde rechnet sie mit `feat` neu (dieselben Werte, siehe check_round_block_recompute),
      damit ihr Gradient die Schichten VOR dem Lesepunkt erreicht: gemessen wird, was die Bloecke
      LESEN (im Training formen sie nichts davon)."""
    roles = make_role_losses(model, True, exclude_round5)
    out = {"policy": lambda h, b, _f: roles["policy"](h, b),
           "value": lambda h, b, _f: roles["value"](h, b),
           "points": lambda h, b, _f: (points_row_loss(h, b, model), value_like_weight(b, exclude_round5))}
    if "opp_points" in model.output_names():
        def opp(h, b, _f):
            err = (h["opp_points"].float().view(-1) - b["opp_points"].float().view(-1)) ** 2
            return err, b["opp_mask"].float().view(-1) * value_like_weight(b, exclude_round5)
        out["opp_points"] = opp
    if getattr(model, "margin_round_blocks", "none") != "none":
        k_min = int(model.margin_k_range[0].item())
        k_max = int(model.margin_k_range[-1].item())
        resid = bool(int(model.margin_residual.item()))

        def block(i):
            def fn(h, b, feat):
                logits = (model.margin_round_heads[i](feat) if feat is not None
                          else h["margin_round_logits"][:, i, :])
                ce, valid = value_row_loss(logits.float(), b["m_eff"], b["m_now"], b["outcome"], k_min, k_max,
                                           resid, b["side_mix"])
                return ce, valid * b["vw"] * (b["rounds"] == i + 1).float()
            return fn
        for i in range(len(model.margin_round_heads)):
            out[f"round_block{i + 1}"] = block(i)
    return out


def check_round_block_recompute(model, heads: dict, feat) -> None:
    """Selbstpruefung: die neu gerechneten Bloecke stimmen mit `margin_round_logits` des Netzes
    ueberein (sonst liest die Sonde nicht, was das Netz liest)."""
    import torch
    if "margin_round_logits" not in heads:
        return
    with torch.no_grad():
        again = torch.stack([blk(feat) for blk in model.margin_round_heads], dim=1)
    if not torch.allclose(again.float(), heads["margin_round_logits"].float(), rtol=1e-5, atol=1e-6):
        raise SystemExit("ABBRUCH: neu gerechnete Rundenbloecke weichen von margin_round_logits ab")


def compute_grouped_importance(model, cache: HalfCache, specs: dict, means: dict, device, consumers: dict):
    """Wichtigkeit wie compute_importance, je Verbraucher als SUMMEN von |g (a - mu)| gesamt, je Runde
    (R1-R5) und je Phase (PHASES, nur mit Phase im Batch), dazu die Gewichtssummen derselben Gruppen.
    Ein Rueckwaertslauf je Verbraucher und Batch; die Beitraege je Zeile (importance_rows) werden
    nach Runde bzw. Phase gruppiert summiert. Verlangt den eval-Modus (Zeilen unabhaengig).
    Rueckgabe (sums, wsums, nrows): sums[c] = {"total": {Schicht: [n]}, "round": {Schicht: [5, n]},
    "phase": {Schicht: [3, n]} oder None}; wsums[c] = {"total": float, "round": [5], "phase": [3] oder
    None}; nrows[c] = Zeilen mit Gewicht > 0."""
    import torch
    from round_block_probe import forward_features
    if model.training:
        raise ValueError("compute_grouped_importance: Modell im train-Modus, Zeilen nicht unabhaengig")
    names = list(specs)
    n_round = len(ROUNDS)
    has_phase = cache.phase is not None
    dev = torch.device(device) if not isinstance(device, torch.device) else device
    n_units = {n: int(np.asarray(means[n]).size) for n in names}

    def zeros(*shape):
        return torch.zeros(*shape, dtype=torch.float64, device=dev)
    sums = {c: {"total": {n: zeros(n_units[n]) for n in names},
                "round": {n: zeros(n_round, n_units[n]) for n in names},
                "phase": {n: zeros(len(PHASES), n_units[n]) for n in names} if has_phase else None}
            for c in consumers}
    wsums = {c: {"total": zeros(()), "round": zeros(n_round),
                 "phase": zeros(len(PHASES)) if has_phase else None} for c in consumers}
    nrows = {c: 0 for c in consumers}
    tap = ActivationTap(specs)
    checked = False
    try:
        with torch.enable_grad():
            for b in cache.batches:
                bd = to_device(b, dev)
                feat, heads = forward_features(model, bd["planes"].float(), bd["states"].float())
                if not checked:
                    check_round_block_recompute(model, heads, feat)
                    checked = True
                acts = [tap.out[n] for n in names]
                r_idx = bd["rounds"].long().view(-1) - 1
                r_ok = (r_idx >= 0) & (r_idx < n_round)
                ph = bd["phase"].long().view(-1) if has_phase else None
                losses = {c: fn(heads, bd, feat) for c, fn in consumers.items()}
                active = [c for c in consumers if float(losses[c][1].detach().float().sum().item()) > 0]
                for k, c in enumerate(active):
                    loss_rows, w_rows = losses[c]
                    w_rows = w_rows.detach().double().view(-1)
                    total = (loss_rows.double().view(-1) * w_rows).sum()
                    grads = torch.autograd.grad(total, acts, retain_graph=k + 1 < len(active), allow_unused=True)
                    wsums[c]["total"] += w_rows.sum()
                    wsums[c]["round"].index_add_(0, r_idx[r_ok], w_rows[r_ok])
                    if has_phase:
                        wsums[c]["phase"].index_add_(0, ph, w_rows)
                    nrows[c] += int((w_rows > 0).sum().item())
                    for n, a, g in zip(names, acts, grads):
                        if g is None:
                            continue
                        rows = importance_rows(g, a, means[n], specs[n][1])
                        sums[c]["total"][n] += rows.sum(dim=0)
                        sums[c]["round"][n].index_add_(0, r_idx[r_ok], rows[r_ok])
                        if has_phase:
                            sums[c]["phase"][n].index_add_(0, ph, rows)
                tap.out.clear()
    finally:
        tap.remove()

    def np_(t):
        return t.detach().cpu().numpy()
    sums_np = {c: {"total": {n: np_(v) for n, v in s["total"].items()},
                   "round": {n: np_(v) for n, v in s["round"].items()},
                   "phase": None if s["phase"] is None else {n: np_(v) for n, v in s["phase"].items()}}
               for c, s in sums.items()}
    wsums_np = {c: {"total": float(w["total"].item()), "round": np_(w["round"]),
                    "phase": None if w["phase"] is None else np_(w["phase"])} for c, w in wsums.items()}
    return sums_np, wsums_np, nrows


def carrier_set(importance, share: float = CARRIER_SHARE):
    """Kleinste Menge von Einheiten, die `share` der Wichtigkeit traegt (absteigend, Gleichstand nach
    Index), sortierte Indizes; None, wenn die Summe nicht positiv ist (Verbraucher erreicht die
    Schicht nicht oder hat keine Zeile)."""
    v = np.asarray(importance, dtype=np.float64)
    tot = float(v.sum())
    if v.size == 0 or not np.isfinite(tot) or tot <= 0:
        return None
    order = np.argsort(-v, kind="stable")
    cum = np.cumsum(v[order])
    k = int(np.searchsorted(cum, share * tot * (1.0 - CARRIER_REL_TOL), side="left")) + 1
    return np.sort(order[:min(k, v.size)])


def participation_ratio(importance):
    """Effektive Einheitenzahl (sum v)^2 / sum v^2 des Wichtigkeitsvektors; None bei Summe 0."""
    v = np.asarray(importance, dtype=np.float64)
    sq = float((v ** 2).sum())
    return None if sq <= 0 else float(v.sum() ** 2 / sq)


def rankdata_average(x) -> np.ndarray:
    """Raenge 1..n mit Mittelrang bei Gleichstand (wie scipy.stats.rankdata 'average')."""
    x = np.asarray(x, dtype=np.float64)
    order = np.argsort(x, kind="stable")
    xs = x[order]
    ranks = np.empty(x.size, dtype=np.float64)
    i = 0
    while i < x.size:
        j = i
        while j + 1 < x.size and xs[j + 1] == xs[i]:
            j += 1
        ranks[order[i:j + 1]] = (i + j) / 2.0 + 1.0
        i = j + 1
    return ranks


def spearman(a, b):
    """Rangkorrelation zweier Wichtigkeitsvektoren; None, wenn einer konstant ist."""
    ra, rb = rankdata_average(a), rankdata_average(b)
    sa, sb = ra.std(), rb.std()
    if sa <= 0 or sb <= 0:
        return None
    return float(((ra - ra.mean()) * (rb - rb.mean())).mean() / (sa * sb))


def class_label(members) -> str:
    if not members:
        return NO_CONSUMER
    if len(members) == 1:
        return f"nur {members[0]}"
    return "+".join(members)


def consumer_classes(carriers: dict, n_units: int) -> dict:
    """Klassen je Einheit nach Zugehoerigkeit zu den Traegermengen (Verbraucher in der Reihenfolge von
    `carriers`; None = leere Menge): {Klasse: {"verbraucher", "einheiten", "anteil_breite", "idx"}}."""
    member = {c: (np.zeros(n_units, dtype=bool) if idx is None else unit_mask(n_units, idx))
              for c, idx in carriers.items()}
    groups: dict = {}
    for u in range(n_units):
        key = tuple(c for c in carriers if member[c][u])
        groups.setdefault(key, []).append(u)
    out = {}
    for key, units in sorted(groups.items(), key=lambda kv: (len(kv[0]), kv[0])):
        out[class_label(list(key))] = {"verbraucher": list(key), "einheiten": len(units),
                                       "anteil_breite": len(units) / n_units if n_units else None,
                                       "idx": units}
    return out


def group_carriers(by_group: dict, n_units: int) -> dict:
    """Traegermengen je Gruppe (Runde oder Phase): Anteile, Jaccard je Paar, Anteil der Einheiten, die
    in genau einer Gruppe tragen (an der Breite und an der Vereinigung). `by_group`: {Gruppe: Vektor
    oder None}."""
    carriers = {g: (None if v is None else carrier_set(v)) for g, v in by_group.items()}
    present = [g for g, c in carriers.items() if c is not None]
    count = np.zeros(n_units, dtype=np.int64)
    for g in present:
        count[carriers[g]] += 1
    union = int((count > 0).sum())
    only_one = int((count == 1).sum())
    return {
        "traegermenge_anteil_breite": {g: (None if c is None else len(c) / n_units) for g, c in carriers.items()},
        "jaccard": {f"{a}|{b}": jaccard(carriers[a], carriers[b])
                    for i, a in enumerate(present) for b in present[i + 1:]},
        "nur_in_einer_gruppe_anteil_breite": only_one / n_units if n_units else None,
        "nur_in_einer_gruppe_anteil_vereinigung": only_one / union if union else None,
        "gruppen_mit_traegermenge": present}


def normalized_importance(sums_c: dict, wsums_c: dict, layer: str) -> dict:
    """Mittel je gewichteter Zeile: gesamt [n], je Runde {R1..R5: [n] oder None}, je Phase
    {Phase: [n] oder None} oder None (keine Phase)."""
    tot_w = wsums_c["total"]
    total = sums_c["total"][layer] / tot_w if tot_w > 0 else np.zeros_like(sums_c["total"][layer])
    rounds = {f"R{r}": (sums_c["round"][layer][i] / wsums_c["round"][i] if wsums_c["round"][i] > 0 else None)
              for i, r in enumerate(ROUNDS)}
    phases = None
    if sums_c["phase"] is not None:
        phases = {p: (sums_c["phase"][layer][i] / wsums_c["phase"][i] if wsums_c["phase"][i] > 0 else None)
                  for i, p in enumerate(PHASES)}
    return {"total": total, "round": rounds, "phase": phases}


def layer_usage_summary(imp: dict, n_units: int) -> dict:
    """Groessen (a) bis (d) der Registrierung fuer eine Schicht. `imp`: {Verbraucher:
    normalized_importance(...)}; Verbraucher ohne Traegermenge (Summe 0) bleiben in den Klassen leer."""
    consumers = list(imp)
    carriers = {c: carrier_set(imp[c]["total"]) for c in consumers}
    carrier_info, eff = {}, {}
    for c in consumers:
        idx = carriers[c]
        carrier_info[c] = {"einheiten": None if idx is None else int(len(idx)),
                           "anteil_breite": None if idx is None else len(idx) / n_units,
                           "idx": None if idx is None else idx.tolist()}
        pr = participation_ratio(imp[c]["total"])
        eff[c] = {"zahl": pr, "anteil_breite": None if pr is None else pr / n_units}
    pairs = {}
    for i, a in enumerate(consumers):
        for b in consumers[i + 1:]:
            if carriers[a] is None or carriers[b] is None:
                pairs[f"{a}|{b}"] = {"jaccard": None, "spearman": None,
                                     "hinweis": "ein Verbraucher ohne Traegermenge in dieser Schicht"}
                continue
            pairs[f"{a}|{b}"] = {"jaccard": jaccard(carriers[a], carriers[b]),
                                 "spearman": spearman(imp[a]["total"], imp[b]["total"])}
    per_round = {c: group_carriers(imp[c]["round"], n_units) for c in consumers}
    per_phase = {c: (None if imp[c]["phase"] is None else group_carriers(imp[c]["phase"], n_units))
                 for c in consumers}
    return {"traegermenge": carrier_info, "effektive_einheiten": eff,
            "klassen": consumer_classes(carriers, n_units), "paare": pairs,
            "je_runde": per_round, "je_phase": per_phase, "_carriers": carriers}


def forward_consumer_rows(model, cache: HalfCache, device, consumers: dict) -> tuple:
    """Ohne Gradient: Verlust und Gewicht je Zeile und Verbraucher auf der ganzen Haelfte
    ({c: [n]}, {c: [n]}). Rundenbloecke aus `margin_round_logits` des Netzes."""
    import torch
    loss = {c: np.zeros(cache.n) for c in consumers}
    weight = {c: np.zeros(cache.n) for c in consumers}
    pos = 0
    with torch.no_grad():
        for b in cache.batches:
            bd = to_device(b, device)
            heads = heads_of(model, bd)
            m = int(bd["rounds"].shape[0])
            j = slice(pos, pos + m)
            for c, fn in consumers.items():
                lr, wr = fn(heads, bd, None)
                loss[c][j] = lr.double().view(-1).cpu().numpy()
                weight[c][j] = wr.double().view(-1).cpu().numpy()
            pos += m
    return loss, weight


def map_layer_verdict(classes: dict, damage: dict, consumers: list) -> dict:
    """Urteil der Gegenprobe nach dem Wortlaut der Registrierung: die Karte gilt fuer die Schicht als
    bestaetigt, wenn das Stilllegen der Klasse "nur X" X staerker schadet als jedem anderen
    Verbraucher, je in seiner eigenen Einheit relativ zum Schaden bei Stilllegen seiner ganzen
    Traegermenge; sonst "Karte nicht bestaetigt", und die Anteile werden nicht zitiert.
    Festlegungen: Vergleich der Punktschaetzer; geprueft wird jede Klasse "nur X" mit mindestens 2 %
    der Breite gegen alle Verbraucher Y != X mit definiertem relativem Schaden (Nenner > 0); ohne
    solche Klasse oder bei nicht positivem eigenem Nenner: nicht bestaetigt."""
    denom = {c: (damage.get(f"traegermenge:{c}", {}).get(c) or {}).get("diff") for c in consumers}

    def rel(key, c):
        d = (damage.get(key, {}).get(c) or {}).get("diff")
        den = denom[c]
        return None if d is None or den is None or den <= 0 else float(d / den)
    singles = {c: f"nur {c}" for c in consumers
               if f"nur {c}" in classes and classes[f"nur {c}"]["anteil_breite"] >= CLASS_MIN_WIDTH_SHARE}
    checks, ok = {}, bool(singles)
    for x, label in singles.items():
        rels = {c: rel(f"klasse:{label}", c) for c in consumers}
        own = rels[x]
        others = [v for c, v in rels.items() if c != x and v is not None]
        passed = own is not None and all(own > v for v in others)
        checks[x] = {"klasse": label, "relativer_schaden_je_verbraucher": rels, "bestanden": bool(passed)}
        ok = ok and passed
    return {"urteil": MAP_CONFIRMED if ok else MAP_NOT_CONFIRMED, "anteile_zitierbar": bool(ok),
            "pruefungen": checks, "nenner_schaden_ganze_traegermenge": denom,
            "grund": None if singles else "keine Klasse 'nur X' mit mindestens 2 % der Breite"}


def evaluate_usage_map(model, specs: dict, means: dict, sel: HalfCache, chk: HalfCache, device, boot_idx,
                       exclude_round5: bool, label: str) -> dict:
    """Nutzungskarte eines Netzes: Wichtigkeit je Verbraucher (Auswahlhaelfte, gruppiert), Groessen
    (a)-(d) je Schicht, Gegenprobe auf der Pruefhaelfte, Urteil je Schicht."""
    t0 = time.monotonic()
    consumers = make_usage_consumers(model, exclude_round5)
    names = list(consumers)
    with ValueBaseGradient(model):
        sums, wsums, nrows = compute_grouped_importance(model, sel, specs, means, device, consumers)
    print(f"  [{label}] Karte: Wichtigkeit je Verbraucher ({', '.join(f'{c} {nrows[c]:,}' for c in names)} "
          f"Zeilen mit Gewicht), {time.monotonic() - t0:.1f} s", flush=True)
    base_loss, weights = forward_consumer_rows(model, chk, device, consumers)
    ones = np.ones(chk.n, dtype=bool)
    layers = {}
    for li, n in enumerate(specs, 1):
        t1 = time.monotonic()
        kind = specs[n][1]
        n_units = int(np.asarray(means[n]).size)
        imp = {c: normalized_importance(sums[c], wsums[c], n) for c in names}
        summary = layer_usage_summary(imp, n_units)
        carriers = summary.pop("_carriers")
        targets = [(f"klasse:{cl}", info["idx"]) for cl, info in summary["klassen"].items()
                   if info["anteil_breite"] >= CLASS_MIN_WIDTH_SHARE]
        targets += [(f"traegermenge:{c}", carriers[c]) for c in names if carriers[c] is not None]
        damage = {}
        for key, idx in targets:
            plan = {n: unit_mask(n_units, idx)}
            with MeanAblationHooks(specs, plan, means, device):
                abl, _w = forward_consumer_rows(model, chk, device, consumers)
            damage[key] = {"stillgelegte_einheiten": int(len(idx)),
                           **{c: paired_summary(abl[c], base_loss[c], weights[c], ones, chk.file_pos,
                                                chk.n_files, boot_idx) for c in names}}
        verdict = map_layer_verdict(summary["klassen"], damage, names)
        layers[n] = {"art": kind, "einheit": unit_text(kind), "n_einheiten": n_units,
                     "wichtigkeit_gesamt": {c: imp[c]["total"].tolist() for c in names},
                     **summary, "gegenprobe": damage, "urteil": verdict}
        print(f"  [{label}] Karte {li}/{len(specs)} {n}: Traegermengen "
              + ", ".join(f"{c} {_share(summary['traegermenge'][c]['anteil_breite'])}" for c in names)
              + f"; {len(summary['klassen'])} Klassen, {len(targets)} Stilllegungen; {verdict['urteil']} "
              f"({time.monotonic() - t1:.1f} s)", flush=True)
    return {
        "auftrag": USAGE_MAP_PREREG,
        "verbraucher": names,
        "tuerme_netz": hasattr(model, "detach_value_base"),
        "hinweis_tuerme": ("Tuerme-Netz: fuer die Wichtigkeit der Karte war detach_value_base aus; die Karte misst "
                           "in Basis-Schichten, was der Wert-Turm LIEST, nicht was er formt (im Training erreicht "
                           "der Gradient des Werts die Basis nicht). Die rollenbezogene Sonde (ausserhalb "
                           "usage_map) rechnet mit dem Bestand (Wert-Gradient in der Basis 0)."
                           if hasattr(model, "detach_value_base") else None),
        "hinweis_rundenbloecke": ("Rundenbloecke neu gerechnet auf dem Lesepunkt der Wert-Seite, damit ihr Gradient "
                                  "die Schichten davor erreicht: die Karte misst, was die Bloecke LESEN"
                                  if any(c.startswith("round_block") for c in names) else None),
        "phase": sel.phase_report,
        "zeilen_mit_gewicht_auswahl": nrows,
        "gewichtssumme_auswahl": {c: {"gesamt": wsums[c]["total"],
                                      "je_runde": {f"R{r}": float(wsums[c]["round"][i]) for i, r in enumerate(ROUNDS)},
                                      "je_phase": (None if wsums[c]["phase"] is None else
                                                   {p: float(wsums[c]["phase"][i]) for i, p in enumerate(PHASES)})}
                                  for c in names},
        "schichten": layers,
        "sekunden": round(time.monotonic() - t0, 1)}


def _share(x) -> str:
    return "n/a" if x is None else f"{100 * x:.0f} %"


# ---------------------------------------------------------------------------
# Hauptlauf
# ---------------------------------------------------------------------------

def make_role_losses(model, value_side_mix: bool, exclude_round5: bool) -> dict:
    """Verlust je Zeile und Gewicht je Zeile der beiden Rollen fuer `compute_importance`."""
    k_min = int(model.margin_k_range[0].item())
    k_max = int(model.margin_k_range[-1].item())
    resid = bool(int(model.margin_residual.item()))

    def policy(heads, b):
        return (policy_row_loss(heads["policy"].float(), b["masks"].float(), b["target_p"]),
                batch_policy_w(b, exclude_round5))

    def value(heads, b):
        ce, valid = value_row_loss(heads["margin_logits"].float(), b["m_eff"], b["m_now"], b["outcome"],
                                   k_min, k_max, resid, b["side_mix"] if value_side_mix else None)
        return ce, valid * b["vw"]

    return {"policy": policy, "value": value}


def _fmt(x) -> str:
    return "n/a" if x is None else f"{x:+.4f}"


def evaluate_net(model, specs, sel: HalfCache, chk: HalfCache, device, boot_idx, exclude_round5: bool,
                 label: str, usage_map: bool = False) -> dict:
    """Rollenbezogene Sonde je Netz (Punkte 1-5); mit `usage_map` zusaetzlich die Nutzungskarte unter
    dem Schluessel `usage_map` (Punkt 6), auf denselben Mittelwerten und Zeilen. Ohne `usage_map`
    bleibt der Rueckgabewert wie vor der Erweiterung."""
    t0 = time.monotonic()
    names = list(specs)
    means = compute_means(model, sel, specs, device)
    print(f"  [{label}] Mittelwerte auf der Auswahlhaelfte ({sel.n:,} Zeilen), {time.monotonic() - t0:.1f} s",
          flush=True)
    importance, wsum, nrows = compute_importance(model, sel, specs, means, device,
                                                 make_role_losses(model, True, exclude_round5))
    print(f"  [{label}] Wichtigkeit je Rolle (Policy-Zeilen {nrows['policy']:,}, Wert-Zeilen "
          f"{nrows['value']:,}), {time.monotonic() - t0:.1f} s", flush=True)
    base = forward_rows(model, chk, device, exclude_round5, keep_logp=True)
    base_logp = base.pop("logp")
    base["kl"] = np.zeros(chk.n)
    # Selbstpruefung: Hooks ohne gewaehlte Einheit lassen den Ausgang bitgleich.
    null_plan = {n: np.zeros(np.asarray(means[n]).size, dtype=bool) for n in names}
    with MeanAblationHooks(specs, null_plan, means, device):
        null = forward_rows(model, HalfCache(chk.batches[:1], chk.rounds, chk.file_pos, chk.n_files,
                                             chk.policy_w, chk.brier_mask, chk.outcome), device,
                            exclude_round5)
    m0 = len(chk.batches[0]["rounds"])
    if not (np.array_equal(null["ce"][:m0], base["ce"][:m0])
            and np.array_equal(null["sq_main"][:m0], base["sq_main"][:m0])):
        raise SystemExit("ABBRUCH: Hooks ohne gewaehlte Einheit veraendern den Ausgang")
    print(f"  [{label}] unveraendertes Netz auf der Pruefhaelfte ({chk.n:,} Zeilen), Selbstpruefung "
          f"bestanden, {time.monotonic() - t0:.1f} s", flush=True)

    layers = {}
    for n in names:
        kind = specs[n][1]
        n_units = int(np.asarray(means[n]).size)
        top = {r: top_units(importance[r][n], 0.5) for r in ROLES}
        layers[n] = {"art": kind, "einheit": unit_text(kind), "n_einheiten": n_units,
                     "wichtigkeit": {r: importance[r][n].tolist() for r in ROLES},
                     "jaccard_top50": jaccard(top["policy"], top["value"]),
                     "mittelwert": np.asarray(means[n]).tolist()}
    configs = {n: [n] for n in names}
    configs[COMBINED_NAME] = combined_layers(names)

    ablation, cross = {}, {}
    for cname, members in configs.items():
        ablation[cname] = {"schichten": members}
        rows_half = {}
        for role in ROLES:
            ablation[cname][role] = {}
            for frac in FRACTIONS:
                t1 = time.monotonic()
                plan = {n: unit_mask(layers[n]["n_einheiten"], least_important_units(importance[role][n], frac))
                        for n in members}
                with MeanAblationHooks(specs, plan, means, device):
                    rows = forward_rows(model, chk, device, exclude_round5, base_logp=base_logp)
                summ = ablation_summary(rows, base, chk, boot_idx)
                summ["abladierte_einheiten"] = {n: int(plan[n].sum()) for n in members}
                ablation[cname][role][str(frac)] = summ
                if frac == VERDICT_FRACTION:
                    rows_half[role] = rows
                g = summ["gesamt"]
                print(f"  [{label}] {cname} Rangfolge {role} {int(frac * 100)} %: dPolicy "
                      f"{_fmt(g['policy_loss']['diff'])} KL {_fmt(g['policy_kl']['diff'])} dBrier R3-R5 "
                      f"{_fmt(summ['R3-R5']['brier_main']['diff'])} ({time.monotonic() - t1:.1f} s)", flush=True)
        cross[cname] = cross_summary(rows_half, chk, boot_idx)

    jaccards = {n: layers[n]["jaccard_top50"] for n in names}
    verdicts = {"regel1": rule1_net(ablation), "regel2": rule2_net(jaccards, cross[COMBINED_NAME]),
                "regel1_je_konfiguration_nur_bericht": {c: rule1_net(ablation, c) for c in configs}}
    out = {"schichten": layers, "ablation": ablation, "kreuzprobe": cross, "verdikte_netz": verdicts,
           "gewichtssumme_auswahl": wsum, "zeilen_mit_gewicht_auswahl": nrows}
    if usage_map:
        out["usage_map"] = evaluate_usage_map(model, specs, means, sel, chk, device, boot_idx, exclude_round5,
                                              label)
    out["sekunden"] = round(time.monotonic() - t0, 1)
    return out


# ---------------------------------------------------------------------------
# Zweig-Ablation (PREREG_entity_g4_experiment_plan.md par.6 / par.8 Nr. 1, Diagnose ohne Verdikt)
# ---------------------------------------------------------------------------

BRANCH_TRUNK = "trunk.flat"          # Ausgang des Entity-Rumpfs (conv.norm, [B, 36, C]), VOR dem Abflachen+Fusion
BRANCH_FLAT = "flat_branch.relu"     # Ausgang des Flach-Zweigs (flat_branch[-1], [B, H]), VOR der Fusion
BRANCH_CONFIGS = {"rumpf": [BRANCH_TRUNK], "flach_zweig": [BRANCH_FLAT], "beide": [BRANCH_TRUNK, BRANCH_FLAT]}
BRANCH_PREREG = "PREREG_entity_g4_experiment_plan.md par.6 (Attention-Ablation) und par.8 Nr. 1 (Diagnose)"


def branch_specs(specs: dict) -> dict:
    """Die zwei Abgriffe der Zweig-Ablation aus den Ablationsschichten. Beide Module sind die EINZIGEN
    Eingaenge der Fusion (neural_net.py:2186-2188: `shared = fusion(cat([conv(x).flatten(1),
    flat_branch(x_flat)]))`); conv gibt `self.norm(x)` zurueck (neural_net.py:2423)."""
    missing = [n for n in (BRANCH_TRUNK, BRANCH_FLAT) if n not in specs]
    if missing:
        raise ValueError(f"Zweig-Abgriffe fehlen: {missing}")
    return {n: specs[n] for n in (BRANCH_TRUNK, BRANCH_FLAT)}


def compact_branch_rows(summ: dict) -> dict:
    """Je Zeilenmenge die vier Kennzahlen als (diff, ci95) fuer die Konsole und den schnellen Blick;
    `brier_leaf` (Wert, den die Suche liest) ist auf R1-R4 der Rundenblock der Runde, auf R5 der Hauptkopf."""
    out = {}
    for key, res in summ.items():
        out[key] = {m: {"diff": v.get("diff"), "ci95": v.get("ci95"), "n_zeilen": v.get("n_zeilen")}
                    for m, v in res.items()}
    return out


def evaluate_branch_ablation(model, specs: dict, sel: HalfCache, chk: HalfCache, device, boot_idx,
                             exclude_round5: bool, label: str) -> dict:
    """Mittelwert-Ablation GANZER Zweige ohne Nachtraining: (rumpf) Ausgang des Entity-Rumpfs,
    (flach_zweig) Ausgang des Flach-Zweigs, (beide) Kontrolle; Mittelwert je Einheit aus der
    Auswahlhaelfte, Auswertung auf der Pruefhaelfte als gepaarte Differenz zum unveraenderten Netz
    (ablation_summary: je Runde R1-R5, R3-R5, gesamt; Policy-Verlust, KL, Brier Hauptkopf, Brier des
    gelesenen Werts = Rundenblock R1-R4)."""
    t0 = time.monotonic()
    sub = branch_specs(specs)
    means = compute_means(model, sel, sub, device)
    n_units = {n: int(np.asarray(means[n]).size) for n in sub}
    print(f"  [{label}] Zweig-Ablation: Mittelwerte ({', '.join(f'{n} {k}' for n, k in n_units.items())} "
          f"Einheiten) auf {sel.n:,} Zeilen, {time.monotonic() - t0:.1f} s", flush=True)
    base = forward_rows(model, chk, device, exclude_round5, keep_logp=True)
    base_logp = base.pop("logp")
    base["kl"] = np.zeros(chk.n)
    print(f"  [{label}] Zweig-Ablation: unveraendertes Netz auf {chk.n:,} Zeilen, {time.monotonic() - t0:.1f} s",
          flush=True)
    configs = {}
    for ci, (cname, members) in enumerate(BRANCH_CONFIGS.items(), 1):
        t1 = time.monotonic()
        plan = {n: np.ones(n_units[n], dtype=bool) for n in members}
        with MeanAblationHooks(sub, plan, means, device):
            rows = forward_rows(model, chk, device, exclude_round5, base_logp=base_logp)
        if np.array_equal(rows["ce"], base["ce"]):
            raise SystemExit(f"ABBRUCH: Zweig-Ablation {cname} laesst den Ausgang unveraendert (Hook greift nicht)")
        summ = ablation_summary(rows, base, chk, boot_idx)
        configs[cname] = {"schichten": members, "abladierte_einheiten": {n: n_units[n] for n in members},
                          "ergebnis": summ}
        g, r345 = summ["gesamt"], summ["R3-R5"]
        print(f"  [{label}] Zweig-Ablation {ci}/{len(BRANCH_CONFIGS)} {cname}: gesamt dPolicy "
              f"{_fmt(g['policy_loss']['diff'])} KL {_fmt(g['policy_kl']['diff'])} dBrier {_fmt(g['brier_main']['diff'])}"
              f"; R3-R5 dBrier {_fmt(r345['brier_main']['diff'])} ({time.monotonic() - t1:.1f} s)", flush=True)
    return {"auftrag": BRANCH_PREREG,
            "abgriffe": {BRANCH_TRUNK: "model.conv (Ausgang der Abschluss-LN, [B, 36, C]); Fusions-Eingang "
                                       "conv(x).flatten(1)",
                         BRANCH_FLAT: "model.flat_branch (Ausgang der letzten ReLU, [B, H]); Fusions-Eingang f"},
            "n_einheiten": n_units,
            "rundenbloecke": getattr(model, "margin_round_blocks", "none"),
            "n_je_zeilenmenge": chk.counts(),
            "konfigurationen": configs,
            "sekunden": round(time.monotonic() - t0, 1)}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--checkpoints", nargs="+", default=list(DEFAULT_CHECKPOINTS))
    ap.add_argument("--net-roles", nargs="+", default=None, choices=["actor", "critic"],
                    help="Netzstand je Checkpoint (Default bei Default-Checkpoints: actor actor critic critic)")
    ap.add_argument("--net-seeds", nargs="+", type=int, default=None,
                    help="Trainings-Seed je Checkpoint (Default bei Default-Checkpoints: 1 2 1 2)")
    ap.add_argument("--val-list", default=DEFAULT_VAL_LIST)
    ap.add_argument("--train-manifest", default=DEFAULT_ENV,
                    help="Quelle der MOSAIC_*-Umgebung und des lambda je Runde (wie checkpoint_val_eval.py)")
    ap.add_argument("--rows-per-round", type=int, default=DEFAULT_ROWS_PER_ROUND,
                    help="Zeilen je Runde UND Haelfte")
    ap.add_argument("--batch-size", type=int, default=512)
    ap.add_argument("--device", default=None, choices=["cuda", "cpu"])
    ap.add_argument("--threads", type=int, default=None)
    ap.add_argument("--out", default=None,
                    help="Artefakt (Default: entity_role_ablation_probe.json, mit --branch-only "
                         "entity_branch_ablation.json)")
    ap.add_argument("--branch-ablation", action="store_true",
                    help="zusaetzlich die Zweig-Ablation (Schluessel branch_ablation je Netz): Rumpf-Ausgang, "
                         "Flach-Zweig, beide, je ganz auf den Mittelwert; Standard: aus")
    ap.add_argument("--branch-only", action="store_true",
                    help="NUR die Zweig-Ablation (impliziert --branch-ablation; Punkte 1-6 entfallen, "
                         "kein Regel-Verdikt)")
    ap.add_argument("--no-usage-map", action="store_true",
                    help="Nutzungskarte der Breite (Schluessel usage_map je Netz) auslassen; Standard: an")
    args = ap.parse_args()
    if args.branch_only:
        args.branch_ablation = True
    if args.out is None:
        args.out = ("evaluations/artifacts/entity_branch_ablation.json" if args.branch_only
                    else "evaluations/artifacts/entity_role_ablation_probe.json")
    if args.net_roles is None or args.net_seeds is None:
        if list(args.checkpoints) != list(DEFAULT_CHECKPOINTS):
            raise SystemExit("ABBRUCH: zu eigenen --checkpoints gehoeren --net-roles und --net-seeds")
        args.net_roles = args.net_roles or list(DEFAULT_NET_ROLES)
        args.net_seeds = args.net_seeds or list(DEFAULT_NET_SEEDS)
    if not (len(args.checkpoints) == len(args.net_roles) == len(args.net_seeds)):
        raise SystemExit("ABBRUCH: --checkpoints, --net-roles und --net-seeds verschieden lang")
    t_wall0, t_cpu0 = time.monotonic(), time.process_time()

    # 1. Umgebung VOR jedem Projekt-Import (Bauform checkpoint_val_eval.py)
    from checkpoint_val_eval import file_row_ranges, json_safe, read_list, resolve_env_and_recipe
    env_report, recipe, recipe_source, manifest = resolve_env_and_recipe(
        SimpleNamespace(train_manifest=args.train_manifest, margin_fields=True))
    cli = (manifest or {}).get("cli_args") or {}
    lams = cli.get("value_target_lambda_by_round")
    if lams is None or len(lams) != 5:
        raise SystemExit("ABBRUCH: Umgebungsdatei traegt kein value_target_lambda_by_round (5 Werte)")
    exclude_round5 = bool(recipe.get("exclude_round5", False))
    data_encoder = "2d" if recipe["encoder"] == "entity" else recipe["encoder"]

    import glob
    import torch
    import corpus_dataset
    from config import DATA_DIR
    from neural_net import build_model_from_checkpoint
    from round_seam_metric import bootstrap_index
    from runtime_block import laufzeit_block

    if args.threads:
        torch.set_num_threads(args.threads)
    device = torch.device(args.device or ("cuda" if torch.cuda.is_available() else "cpu"))

    # 2. Val-Datensatz wie die erste Sonde (Cache ueber den Namen, kein Neubau)
    wanted = read_list(args.val_list)
    have = {os.path.basename(f): f for f in glob.glob(str(DATA_DIR / "*.pkl"))}
    missing = [n for n in wanted if n not in have]
    if missing:
        raise SystemExit(f"ABBRUCH: {len(missing)} Val-Dateien fehlen in data/, z.B. {missing[:3]}")
    val_files = sorted(have[n] for n in wanted)
    ds_kwargs = dict(value_target_variant=recipe["value_target_variant"], encoder=data_encoder,
                     conjunction_head=bool(recipe.get("conjunction_head", False)),
                     moon_target_source=recipe["moon_target_source"])
    wk = corpus_dataset.window_cache_key(str(DATA_DIR), val_files, **ds_kwargs)
    cache_path = DATA_DIR / f".cache_{wk.key}.h5"
    if not cache_path.exists():
        raise SystemExit(f"ABBRUCH: Val-Cache {cache_path.name} fehlt (Umgebung weicht ab?); kein Neubau")
    ds = corpus_dataset.MosaicDataset(str(DATA_DIR), files=val_files, **ds_kwargs)
    if getattr(ds, "margin_eff_final", None) is None:
        raise SystemExit("ABBRUCH: Val-Datensatz ohne margin_eff_final (MOSAIC_CACHE_MARGIN_DIST)")
    root_q_frac = ds.prepare_margin_side_mix(lams)

    # 3. Haelften wie A1 und Ziehung je Runde und Haelfte
    ranges, align_report = file_row_ranges(val_files, ds, {**ds_kwargs, "encoder": data_encoder}, DATA_DIR)
    file_names = [n for n, _, _ in ranges]
    sorted_names = sorted(file_names)
    pos_of = {n: i for i, n in enumerate(sorted_names)}
    file_index = np.empty(len(ds), dtype=np.int64)
    for j, (_, a, b) in enumerate(ranges):
        file_index[a:b] = j
    file_pos = np.array([pos_of[n] for n in file_names], dtype=np.int64)[file_index]
    fold_of_file = file_halves(sorted_names, HALVES_SEED)
    fold = fold_of_file[file_pos]
    all_rounds = ds.rounds.numpy().astype(int).reshape(-1)

    halves = {}
    for label, fold_id, seed in (("auswahl", SELECTION_FOLD, SAMPLE_SEED_SELECTION),
                                 ("pruefung", CHECK_FOLD, SAMPLE_SEED_CHECK)):
        rounds_h = np.where(fold == fold_id, all_rounds, 0)
        rows, counts = sample_rows(rounds_h, args.rows_per_round, seed)
        files_h = np.flatnonzero(fold_of_file == fold_id)
        local = {int(p): i for i, p in enumerate(files_h)}
        fp_local = np.array([local[int(p)] for p in file_pos[rows]], dtype=np.int64)
        cache = build_half_cache(ds, rows, fp_local, files_h.size, args.batch_size, exclude_round5)
        halves[label] = {"cache": cache, "ziehung": counts, "dateien": int(files_h.size), "seed": seed}
        print(f"{label}: {files_h.size} Dateien, gezogen {rows.size:,} Zeilen ({counts}); Phase "
              f"{cache.phase_report.get('zeilen_je_code') or cache.phase_report.get('grund')}", flush=True)
    sel, chk = halves["auswahl"]["cache"], halves["pruefung"]["cache"]
    boot_idx = bootstrap_index(chk.n_files, BOOTSTRAP_DRAWS, BOOTSTRAP_SEED)

    n_layers_probe = None
    nets = []
    for ci, (cp, net_role, seed) in enumerate(zip(args.checkpoints, args.net_roles, args.net_seeds), 1):
        print(f"[{ci}/{len(args.checkpoints)}] {cp} (Netzstand {net_role}, Seed {seed}), Geraet {device.type}",
              flush=True)
        ckpt = torch.load(str(ROOT / cp), map_location="cpu", weights_only=False)
        model, _enc = build_model_from_checkpoint(ckpt)
        if not hasattr(model.conv, "blocks"):
            raise SystemExit(f"ABBRUCH: {cp} ist kein Entity-Netz")
        if getattr(model, "value_head_variant", None) != "margin":
            raise SystemExit(f"ABBRUCH: {cp} ohne Margin-Wertkopf")
        model.to(device).eval()
        width = int(ckpt.get("num_actions") or sel.batches[0]["target_p"].shape[1])
        narrowing = {"auswahl": narrow_policy_width(sel, width), "pruefung": narrow_policy_width(chk, width)}
        if narrowing["pruefung"]["zeilen_gekuerzt"]:
            print(f"  Policy-Breite des Netzes {width}: Ziel/Maske gekuerzt, "
                  f"{narrowing['pruefung']['legale_eintraege_entfernt']:,} legale Zell-IDs entfernt (Pruefhaelfte)",
                  flush=True)
        specs = ablation_specs(model)
        n_layers_probe = len(specs)
        label = f"{net_role} s{seed}"
        t_net = time.monotonic()
        res = ({} if args.branch_only else
               evaluate_net(model, specs, sel, chk, device, boot_idx, exclude_round5, label,
                            usage_map=not args.no_usage_map))
        if args.branch_ablation:
            res["branch_ablation"] = evaluate_branch_ablation(model, specs, sel, chk, device, boot_idx,
                                                              exclude_round5, label)
        res.setdefault("sekunden", round(time.monotonic() - t_net, 1))
        res["policy_breite"] = narrowing
        res.update({"checkpoint": cp, "rolle_netz": net_role, "seed": seed, "version": ckpt.get("version"),
                    "epochs": ckpt.get("epochs"),
                    "a1_rundenbloecke": getattr(model, "margin_round_blocks", "none"),
                    "architektur": "towers" if hasattr(model, "detach_value_base") else "joint"})
        nets.append(res)
        if "verdikte_netz" in res:
            v = res["verdikte_netz"]
            print(f"  [{net_role} s{seed}] Regel 1 Policy {v['regel1']['policy']['stufe']}, Wert "
                  f"{v['regel1']['value']['stufe']}; Regel 2 {v['regel2']['stufe']}; {res['sekunden']:.1f} s",
                  flush=True)
        if "usage_map" in res:
            um = res["usage_map"]["schichten"]
            print(f"  [{net_role} s{seed}] Karte: " + "; ".join(f"{n} {um[n]['urteil']['urteil']}" for n in um),
                  flush=True)
        del model
        if device.type == "cuda":
            torch.cuda.empty_cache()

    n_configs = (n_layers_probe or 0) + 1
    passes = {"auswahl": {"ohne_gradient": 1, "mit_gradient_zwei_rueckwaertslaeufe": 1},
              "pruefung": {"unveraendert": 1, "selbstpruefung_ein_batch": 1,
                           "ablation": n_configs * len(FRACTIONS) * len(ROLES)}}
    if args.branch_only:
        passes = {"auswahl": {"ohne_gradient": 1},
                  "pruefung": {"unveraendert": 1, "zweig_ablation": len(BRANCH_CONFIGS)}}
    if not args.no_usage_map and not args.branch_only:
        passes["nutzungskarte"] = {
            "auswahl_mit_gradient": "1 Vorwaertslauf, 1 Rueckwaertslauf je Verbraucher und Batch",
            "pruefung": "1 unveraendert plus je Schicht eine Stilllegung je Klasse ab 2 % der Breite und je "
                        "Traegermenge (Zahl je Netz und Schicht in usage_map.schichten.*.gegenprobe)"}
    out = {
        "auftrag": PREREG,
        "werkzeug": "tools/probes/entity_role_ablation_probe.py",
        "festlegungen": {
            "zeilen_je_runde_und_haelfte": args.rows_per_round,
            "haelften_seed": HALVES_SEED, "ziehung_seed_auswahl": SAMPLE_SEED_SELECTION,
            "ziehung_seed_pruefung": SAMPLE_SEED_CHECK,
            "bootstrap": {"ziehungen": BOOTSTRAP_DRAWS, "seed": BOOTSTRAP_SEED, "block": "Val-Datei der Pruefhaelfte"},
            "anteile": list(FRACTIONS), "verdikt_anteil": VERDICT_FRACTION,
            "kombiniert": {"name": COMBINED_NAME, "schichten": "alle trunk.blockN.out plus fusion.relu1/2, "
                           "je eigene Rangfolge"},
            "token_wichtigkeit": TOKEN_IMPORTANCE_REDUCTION,
            "schwellen": {"policy_loss": POLICY_LOSS_MAX_RISE, "brier_r3_r5": BRIER_R345_MAX_RISE,
                          "jaccard": JACCARD_MAX, "jaccard_unabhaengig": JACCARD_INDEPENDENT},
            "stufen_je_netz": "erfuellt: obere KI-Grenze <= Schwelle; verfehlt: untere KI-Grenze > Schwelle; "
                              "sonst unklar. Ueber die Seeds: beide erfuellt = zutreffend, beide verfehlt = "
                              "nicht zutreffend, sonst nicht entschieden",
            "wert_lambda_je_runde": list(lams), "root_q_anteil": root_q_frac,
            "exclude_round5": exclude_round5,
            "vorwaertslaeufe_je_netz": passes,
            "nutzungskarte": None if (args.no_usage_map or args.branch_only) else {
                "auftrag": USAGE_MAP_PREREG,
                "traegermenge_anteil": CARRIER_SHARE, "klasse_min_anteil_breite": CLASS_MIN_WIDTH_SHARE,
                "phasen": list(PHASES),
                "verbraucher_verluste": {
                    "policy": "wie Rolle policy (train.py:723-726, Gewicht pol_w)",
                    "value": "wie Rolle value (Hauptkopf margin_logits, zerlegte CE, gueltig * value_weights)",
                    "points": "Verteilungskopf: HL-Gauss-CE (train.py:246-271, 948-950), sonst Quadratfehler "
                              "(train.py:951-954); Gewicht value_weights, bei exclude_round5 mal Runde != 5",
                    "opp_points": "Quadratfehler (train.py:967-971), Gewicht opp_points_mask * Gewicht wie points",
                    "round_blockN": "zerlegte CE des Blocks N nur auf Zeilen der Runde N (train.py:878-882, "
                                    "margin_dist.py:305-323), gueltig * value_weights, ohne Trainings-Unterstichprobe"},
                "urteil": "bestaetigt, wenn jede Klasse 'nur X' (>= 2 % der Breite) X relativ zum Schaden ihrer "
                          "ganzen Traegermenge staerker schadet als jedem anderen Verbraucher (Punktschaetzer); "
                          "ohne solche Klasse nicht bestaetigt"}},
        "val": {"liste": args.val_list, "dateien": len(val_files), "zeilen_gesamt": len(ds),
                "cache": cache_path.name, "datei_zuordnung": align_report,
                "haelften": {k: {"dateien": h["dateien"], "ziehung": h["ziehung"], "seed": h["seed"],
                                 "n_je_zeilenmenge": h["cache"].counts(), "phase": h["cache"].phase_report}
                             for k, h in halves.items()}},
        "umgebung": {"quelle": recipe_source, **env_report},
        "grundmengen_und_einheiten": {
            "wichtigkeit": "Auswahlhaelfte; Mittel ueber die Zeilen der Rolle (gewichtet: Policy pol_w, Wert "
                           "gueltig * value_weights) von |dL/da * (a - mu)|; Einheit: Verlust-Einheit der Rolle "
                           "je gewichteter Zeile (Taylor erster Ordnung des Anstiegs bei Mittelwert-Ablation). "
                           "Token-Schicht: Einheit Kanal, Betrag nach Mittelung ueber die 36 Token.",
            "policy_loss": "Pruefhaelfte, Zeilen mit pol_w > 0 (Drafting-Schritte; MOSAIC_IGNORE_POLICY_TARGET_VALID "
                           "aus der Umgebung), gewichtet mit pol_w; Einheit nats je policy-gewichteter Zeile, "
                           "gepoolt sum(CE*w)/sum(w) wie policy_val_loss_pooled (train.py mittelt Batch-Mittel)",
            "policy_kl": "dieselben Zeilen und Gewichte; KL(unveraendert || abladiert) ueber legale Aktionen, nats",
            "brier_main": "Pruefhaelfte, Zeilen mit wdl_outcome >= 0, value_weights > 0, M* endlich (Grundmenge "
                          "wie round_block_probe.py); (V_P des Wert-Hauptkopfs - Ausgang)^2, Mittel je Zeile",
            "brier_leaf": "nur A1-Netze, ohne Verdikt: derselbe Brier auf dem Wert, den die Suche liest "
                          "(Block der Runde in R1-R4)",
            "diff": "gepaart auf denselben Zeilen: mit Ablation minus ohne; KI 95 % Perzentil-Bootstrap ueber "
                    "die Dateien der Pruefhaelfte",
            "kreuzprobe": "bei 50 %: Schaden an Rolle X unter der fremden minus unter der eigenen Rangfolge",
            "usage_map.traegermenge": "je Schicht und Verbraucher: n = Einheiten der kleinsten Menge mit 90 % der "
                                      "Wichtigkeit (Grundmenge: Wichtigkeit auf der Auswahlhaelfte, Zeilen des "
                                      "Verbrauchers mit Gewicht > 0); Einheit: Anteil der Breite der Schicht",
            "usage_map.effektive_einheiten": "Teilnahmequote (sum v)^2 / sum v^2 des Wichtigkeitsvektors; Einheit: "
                                             "Einheiten bzw. Anteil der Breite",
            "usage_map.klassen": "n = Einheiten je Klasse (Zugehoerigkeit zu den Traegermengen); Einheit: Anteil "
                                 "der Breite der Schicht",
            "usage_map.je_runde/je_phase": "Wichtigkeit nur ueber die Zeilen der Runde bzw. Phase (Gewichtssummen in "
                                           "usage_map.gewichtssumme_auswahl); Phase aus P.7 des Flachvektors",
            "usage_map.gegenprobe": "Pruefhaelfte, alle Zeilen mit Gewicht des Verbrauchers > 0; gepaarte Differenz "
                                    "des Verbraucher-Verlusts (eigene Einheit, je gewichteter Zeile) mit minus ohne "
                                    "Stilllegung; KI 95 % Datei-Bootstrap wie oben"},
        "netze": nets,
        "verdikte": None if args.branch_only else verdicts_across_seeds(nets),
        "zweig_ablation": None if not args.branch_ablation else {
            "auftrag": BRANCH_PREREG, "nur_zweig": bool(args.branch_only),
            "abgriffe": {BRANCH_TRUNK: "conv.norm-Ausgang (neural_net.py:2423), Einheit Token x Kanal",
                         BRANCH_FLAT: "flat_branch-Ausgang (neural_net.py:1899-1903), Einheit Neuron"},
            "konfigurationen": {k: v for k, v in BRANCH_CONFIGS.items()},
            "grundmenge": "Pruefhaelfte; Zeilen je Runde in val.haelften.pruefung.n_je_zeilenmenge; Mittelwert je "
                          "Einheit aus der Auswahlhaelfte (alle Zeilen)",
            "einheiten": "policy_loss und policy_kl: nats je policy-gewichteter Zeile; brier_main: Quadratfehler "
                         "des Wert-Hauptkopfs je Zeile; brier_leaf: dasselbe fuer den gelesenen Wert (R1-R4 Block "
                         "der Runde, R5 Hauptkopf); diff gepaart mit minus ohne Ablation, KI 95 % Datei-Bootstrap"},
        "grenzen": "Zweig-Ablation (falls aktiv): ganze Zweige auf den Mittelwert, ohne Nachtraining, "
                   "ueberschaetzt den Schaden gegenueber einem ohne diesen Zweig trainierten Netz. "
                   "Mittelwert-Ablation ohne Nachtraining ueberschaetzt den Schaden gegenueber einem schmaler "
                   "TRAINIERTEN Netz und sagt nichts ueber Spielstaerke; eine Wichtigkeit erster Ordnung "
                   "uebersieht Einheiten, die nur gemeinsam tragen (Registrierung).",
        "laufzeit": {**laufzeit_block(t_wall0, cpu_start=t_cpu0, threads=torch.get_num_threads()),
                     "s_je_partie_begruendung": "keine Partien; Laufeinheit ist der Checkpoint",
                     "s_je_netz": round((time.monotonic() - t_wall0) / max(1, len(nets)), 1),
                     "geraet": device.type},
    }
    Path(ROOT / args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(ROOT / args.out).write_text(json.dumps(json_safe(out), indent=1, ensure_ascii=False), encoding="utf-8")
    for net_role, v in (out["verdikte"] or {}).items():
        print(f"Verdikt {net_role}: Regel 1 Policy {v['regel1_halbe_breite']['policy']['verdikt']}, Wert "
              f"{v['regel1_halbe_breite']['value']['verdikt']}; Regel 2 "
              f"{v['regel2_getrennte_einheiten']['verdikt']}", flush=True)
    print(f"Artefakt {args.out}", flush=True)
    return 0


if __name__ == "__main__":
    os.chdir(ROOT)
    sys.exit(main())
