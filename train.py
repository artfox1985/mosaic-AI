# train.py
import sys
import os
import argparse
from dataclasses import dataclass

# Windows-Konsolen (cp1252) können die Emoji-Ausgaben sonst nicht kodieren.
try:
    sys.stdout.reconfigure(encoding="utf-8")
except Exception:
    pass

# Rezeptdatei (docs/working_rules.md "Rezeptdatei statt langer Flag-Listen";
# Klasse = Trainings-ARM). Das `env` des Rezepts muss stehen, BEVOR ein Modul
# `MOSAIC_*` beim Import liest: `config` (MOSAIC_DATA_DIR, config.py:28),
# `neural_net` (MOSAIC_IGNORE_POLICY_TARGET_VALID, MOSAIC_FEATURES_FROM_RUST
# beim Import, engine/py/neural_net.py), und damit alles darunter
# (`train_manifest`, `corpus_dataset`). Darum VOR `import torch`
# und vor dem ersten Projekt-Import. Nur im Hauptprozess: DataLoader-Worker
# (spawn) importieren das Modul als `__mp_main__` neu und erben die Umgebung.
from tools.recipe_config import (RecipeError, apply_recipe_env_from_argv,  # noqa: E402
                                 apply_to_parser, check_engine_config,
                                 expected_engine_config, manifest_block)

# Variablen, die train.py SELBST aus einem Flag setzt (am Ende dieser Datei):
# im Rezept das FLAG setzen, nicht die Variable -- sonst zwei Quellen.
RECIPE_RESERVED_ENV = {
    "MOSAIC_MOON_TARGET_SOURCE": "moon_target_source",
}

_RECIPE_PRE = None
if __name__ == "__main__":
    try:
        _RECIPE_PRE = apply_recipe_env_from_argv(
            tool="train",
            reserved={name: f"setzt train.py aus dem Flag; im Rezept den Schluessel {dest!r} "
                            f"verwenden" for name, dest in RECIPE_RESERVED_ENV.items()})
    except RecipeError as _e:
        raise SystemExit(f"❌ Rezept abgelehnt: {_e}")

import torch
import math
import glob
import time
import json
import re
import subprocess
import random
import itertools
import torch.nn as nn
import torch.optim as optim
import torch.nn.functional as F
from pathlib import Path
from datetime import datetime
from torch.utils.data import DataLoader

from weight_average import (WEIGHT_AVERAGE_MODES, DEFAULT_WEIGHT_AVERAGE_DECAY,
                            DEFAULT_WEIGHT_AVERAGE_FROM_EPOCH, WEIGHT_AVERAGE_SELECTS,
                            DEFAULT_WEIGHT_AVERAGE_SELECT, WeightAverager,
                            copy_bn_stats, preserved_rng, recompute_bn_stats,
                            validate_weight_average_args)
# Die Literale in der train()-Signatur und im argparse-Block (none / 0.75 / 2 / final) MUESSEN diesen
# Konstanten entsprechen: tools/tests/source_parser.py baut den Parser per exec ohne die
# Importe nach, und ast.literal_eval liest die Signatur-Defaults (test_margin_thresholds.py).
assert WEIGHT_AVERAGE_MODES == ("none", "ema", "swa")
assert DEFAULT_WEIGHT_AVERAGE_DECAY == 0.75 and DEFAULT_WEIGHT_AVERAGE_FROM_EPOCH == 2
assert WEIGHT_AVERAGE_SELECTS == ("final", "brierbest") and DEFAULT_WEIGHT_AVERAGE_SELECT == "final"


# ── Diagnose-Instrumentierung (2026-07-31, Task #11 Phase 2, fs_2d_s1-
# Absturzuntersuchung) ────────────────────────────────────────────────────
# Kein psutil installiert (Sicherheitsregel: kein pip ins System-Python) --
# direkt ueber die Windows-API (`GetProcessMemoryInfo`, psapi.dll), analog zu
# dem, was `psutil.Process().memory_info()` intern ebenfalls tut. Best-effort:
# auf Nicht-Windows oder bei jedem API-Fehler liefert die Funktion `None`,
# der Aufrufer ueberspringt die Zeile dann einfach -- die Instrumentierung
# darf das eigentliche Training nie gefaehrden.
def _mem_info_gb():
    """(WorkingSetSize, PrivateUsage) in GB, oder None bei Fehler/Nicht-Windows.
    WorkingSetSize ~= RSS (physisch resident), PrivateUsage ~= Commit Charge
    (inkl. reserviertem, noch nicht physisch belegtem virtuellem Speicher --
    die Kennzahl, die bei einem `MemoryError`/Allokationsfehler zuerst an
    ein Limit stoesst)."""
    try:
        import ctypes
        from ctypes import wintypes

        class _PROCESS_MEMORY_COUNTERS_EX(ctypes.Structure):
            _fields_ = [
                ("cb", wintypes.DWORD),
                ("PageFaultCount", wintypes.DWORD),
                ("PeakWorkingSetSize", ctypes.c_size_t),
                ("WorkingSetSize", ctypes.c_size_t),
                ("QuotaPeakPagedPoolUsage", ctypes.c_size_t),
                ("QuotaPagedPoolUsage", ctypes.c_size_t),
                ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t),
                ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
                ("PagefileUsage", ctypes.c_size_t),
                ("PeakPagefileUsage", ctypes.c_size_t),
                ("PrivateUsage", ctypes.c_size_t),
            ]

        # WICHTIG: `ctypes.windll.kernel32.GetCurrentProcess()` OHNE explizites
        # `restype` truncated das (Pseudo-)Handle stillschweigend auf `c_int`
        # -- `GetProcessMemoryInfo` scheitert dann leise (Rueckgabe 0, keine
        # Python-Exception). Explizite `WinDLL`+`restype`/`argtypes` beheben das.
        kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
        psapi = ctypes.WinDLL("psapi", use_last_error=True)
        kernel32.GetCurrentProcess.restype = wintypes.HANDLE
        kernel32.GetCurrentProcess.argtypes = []
        psapi.GetProcessMemoryInfo.restype = wintypes.BOOL
        psapi.GetProcessMemoryInfo.argtypes = [
            wintypes.HANDLE, ctypes.POINTER(_PROCESS_MEMORY_COUNTERS_EX), wintypes.DWORD,
        ]

        counters = _PROCESS_MEMORY_COUNTERS_EX()
        counters.cb = ctypes.sizeof(_PROCESS_MEMORY_COUNTERS_EX)
        handle = kernel32.GetCurrentProcess()
        ok = psapi.GetProcessMemoryInfo(handle, ctypes.byref(counters), counters.cb)
        if not ok:
            return None
        return (counters.WorkingSetSize / 1e9, counters.PrivateUsage / 1e9)
    except Exception:
        return None


def _system_mem_info_gb():
    """(TotalPhys, AvailPhys, TotalPageFile/Commit-Limit, AvailPageFile) in GB,
    oder None -- einmalig beim Start geloggt (2026-07-31 Diagnose-Auftrag,
    Arm B/A), damit die Bewertung von Arm A ("laeuft RSS gegen die Commit-
    Grenze?") einen konkreten Nenner hat statt eines geschaetzten Werts."""
    try:
        import ctypes

        class _MEMORYSTATUSEX(ctypes.Structure):
            _fields_ = [
                ("dwLength", ctypes.c_ulong),
                ("dwMemoryLoad", ctypes.c_ulong),
                ("ullTotalPhys", ctypes.c_uint64),
                ("ullAvailPhys", ctypes.c_uint64),
                ("ullTotalPageFile", ctypes.c_uint64),
                ("ullAvailPageFile", ctypes.c_uint64),
                ("ullTotalVirtual", ctypes.c_uint64),
                ("ullAvailVirtual", ctypes.c_uint64),
                ("ullAvailExtendedVirtual", ctypes.c_uint64),
            ]

        kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
        kernel32.GlobalMemoryStatusEx.restype = ctypes.c_int
        kernel32.GlobalMemoryStatusEx.argtypes = [ctypes.POINTER(_MEMORYSTATUSEX)]
        stat = _MEMORYSTATUSEX()
        stat.dwLength = ctypes.sizeof(_MEMORYSTATUSEX)
        ok = kernel32.GlobalMemoryStatusEx(ctypes.byref(stat))
        if not ok:
            return None
        return (stat.ullTotalPhys / 1e9, stat.ullAvailPhys / 1e9,
                stat.ullTotalPageFile / 1e9, stat.ullAvailPageFile / 1e9)
    except Exception:
        return None


def plackett_luce_moon_loss(pred_moon, moon_targets):
    """Negative Log-Likelihood der DFS-Referenz-Reihenfolge unter einem
    Plackett-Luce-Modell über die 5 rohen Moon-Head-Scores (sequenzieller
    Softmax über die jeweils noch nicht platzierten, ursprünglich vorhandenen
    Farben — Rust-Pendant: net_mcts.rs::plackett_luce_prob, hier differenzierbar
    fürs Training). `moon_targets`: je Farbe der Rang (0=zuerst…4=zuletzt) oder
    -1 (Farbe nicht in der Restmenge dieses Samples). Gibt (B,) NLL zurück —
    Zeilen ohne jede gültige Farbe (kein Sonnenzug) liefern 0.
    Nutzt -1e9 statt -inf als Masken-Wert: nach der Max-Subtraktion in
    log_softmax bleibt eine vollständig maskierte Zeile ein wohldefiniertes
    Gleichverteilungs-Softmax (kein NaN), unabhängig davon ob ihr Beitrag
    später über `has_rank_t` verworfen wird."""
    present = moon_targets >= 0                      # (B,5) bool
    placed = torch.zeros_like(present)
    total_nll = torch.zeros(moon_targets.shape[0], device=moon_targets.device)
    for t in range(5):
        is_rank_t = present & (moon_targets == t)     # (B,5): genau 1 True je Zeile, falls Rang t existiert
        has_rank_t = is_rank_t.any(dim=1)
        avail = present & (~placed)
        masked_logits = pred_moon.masked_fill(~avail, -1e9)
        log_probs = F.log_softmax(masked_logits, dim=1)
        step_nll = -(log_probs * is_rank_t.float()).sum(dim=1)
        total_nll = total_nll + torch.where(has_rank_t, step_nll, torch.zeros_like(step_nll))
        placed = placed | is_rank_t
    return total_nll


# Unsere dynamischen Pfade aus der Config laden
from config import (MODELS_DIR, DATA_DIR, NUM_ACTIONS, BATCH_SIZE, LEARNING_RATE, VALUE_WEIGHT,
                    POINTS_WEIGHT,
                    POINTS_DIST_BINS, POINTS_DIST_SIGMA)
from head_warmstart import apply_head_warmstart

# Netz/Dataset (PyTorch) liegen jetzt neben der Rust-Engine in engine/py/.
sys.path.insert(0, str(Path(__file__).resolve().parent / "engine" / "py"))
from train_manifest import (policy_carrier_report, corpus_composition,
                            write_train_manifest, append_train_cache_file,
                            _SELFPLAY_FILENAME_RE)
from corpus_dataset import MosaicDataset, _bootstrap_coherence_mode
from neural_net import (
    Mosaic2DNet, MosaicEntityNet, TD_LAMBDA, POLICY_TARGET_SHARPEN_EXPONENT,
    VALUE_SCHEMA_VERSION, encoder_from_state_dict, VALUE_HEAD_VARIANTS,
    named_outputs, drop_retired_head_keys,
    value_head_variant_from_state, unpack_planes_batch, unpack_masks_batch, RANKING_TOPK,
    MARGIN_ROUND_BLOCK_MODES, VALUE_HEAD_PARAM_MODES, state_for_param_head_warm,
    value_head_param_from_state,
    INPUT_RESCALE_V1, INPUT_RESCALE_NONE, INPUT_RESCALE_MARKER_KEY, input_rescale_from_checkpoint,
    ENTITY_ARCHITECTURES, ENTITY_ARCHITECTURE_TOWERS, TOWERS_MARKER_KEY, is_towers_state_dict,
    entity_architecture_from_checkpoint,
)
# g2-b35 (PREREG_entity_shared_base_towers.md): geteilte Basis plus Policy- und Wert-Turm.
from entity_towers_net import (MosaicEntityTowersNet, towers_state_from_joint,
                               towers_warmstart_uncovered,
                               # par.5b: Breite der Wert-Fusion, Kaltstart von S3
                               VALUE_INIT_COLD, VALUE_INIT_COPY, VALUE_INIT_MODES, VALUE_WIDTH_FIELD,
                               towers_state_without_value_tower, towers_value_init_error,
                               towers_value_width_from_checkpoint,
                               # par.5b, g2-b39: opp_points-Kopf in Phase 2 nur mit Phase-1-Kopf
                               towers_opp_head_load_error,
                               # par.5c g2-b45: Wert-Block startet als Kopie
                               towers_state_with_value_block_copy)
# E2-Arm (PREREG_evaluator_pretests.md par.4, PREREG_v34_window.md par.3):
# Margen-Schwellen als Zusatzverlust am WDL-Logit, kein neuer Kopf.
from margin_thresholds import MARGIN_THRESHOLDS, initial_log_scale, margin_threshold_loss
from file_cache_key import _final_margin_key
# Ast M (PREREG_entity_search_generations.md par.4j): Margin-Verteilungs-Kopf.
from file_cache_key import _margin_dist_key
from margin_dist import margin_dist_loss, margin_dist_loss_by_round, margin_round_block_loss
from config import (MARGIN_K_MIN, MARGIN_K_MAX, MARGIN_ROUND_BLOCKS, FLAT_ROUND_INDEX,
                    FLAT_ROUND_SCALE)
# par.4k (PREREG_entity_value_target.md): selbstregelnde Verlustgewichte.
from loss_weighting import LOSS_WEIGHTING_MODES, UncertaintyLossWeights
from policy_certainty import CERTAINTY_MEASURES, certainty_config_error, certainty_weight_factor
# Literal im argparse-Block (tools/tests/source_parser.py baut den Parser ohne Importe).
assert LOSS_WEIGHTING_MODES == ("fixed", "uncertainty_heads", "uncertainty_heads_rounds")


# ── Lauf-Manifest + Korpus-Log (#64 Teil 2, Phase 2b, 2026-07-22) ───────────
# Additiv neben dem bestehenden `--train-file-limit`-Flag (Daten-Skalierungs-
# Ablation, Task #69, unveraendert -- siehe dessen Kommentar unten). Ein
# Trainingslauf soll rueckwirkend rekonstruierbar sein: welche CLI-Args,
# welcher Rust/Python-Konstanten-Stand, welche Korpus-Zusammensetzung gingen
# ein. Nutzer-Wunsch: die Korpus-Zusammensetzung wird NUR geloggt (Konsole +
# Manifest) -- das Replay-Fenster selbst stellt der Nutzer weiterhin manuell
# zusammen (kein automatisches Filtern hier). Alles best-effort (git/
# engine_config_json koennen fehlen) -- ein Manifest-Fehler darf das
# eigentliche Training nie verhindern.



def points_dist_loss(logits, targets, model, rw2, denom):
    """Task #12: Kreuzentropie des Verteilungs-Punktekopfs gegen ein
    HL-Gauss-geglaettetes Ziel.

    `targets` ist der skalare tanh-gestauchte Punktedifferenz-Wert in [-1, 1].
    Statt ihn hart auf ein Bin zu legen (Two-Hot), wird eine Normalverteilung
    um ihn gelegt und ueber die Bin-KANTEN integriert (Differenz der Gauss-CDF)
    -- laut Farebrother et al. 2024 ("Stop Regressing") durchweg besser als
    Two-Hot, weil benachbarte Bins Gradient bekommen und das Ziel damit
    glatt in der Zielgroesse ist.

    Ziele ausserhalb von [-1, 1] koennen nicht auftreten (tanh), die
    Renormierung faengt aber die an den Raendern abgeschnittene
    Wahrscheinlichkeitsmasse ab.
    """
    edges = model.points_bin_edges.to(logits.device)          # (B+1,)
    sigma = POINTS_DIST_SIGMA * (edges[1] - edges[0])
    y = targets.view(-1, 1)                                    # (N, 1)
    # Gauss-CDF an jeder Bin-Kante: Phi(z) = 0.5*(1+erf(z/sqrt(2)))
    cdf = 0.5 * (1.0 + torch.erf((edges.view(1, -1) - y) / (sigma * math.sqrt(2.0))))
    probs = cdf[:, 1:] - cdf[:, :-1]                            # (N, B)
    probs = probs / probs.sum(dim=1, keepdim=True).clamp(min=1e-8)
    ce = -(probs * F.log_softmax(logits, dim=-1)).sum(dim=-1, keepdim=True)
    if rw2 is None:
        return ce.mean()
    return (ce * rw2).sum() / denom


def _unpack_optional_outputs(model, out_tuple):
    """Die OPTIONALEN Ausgaben von `model(...)`: `points_dist`-Logits (Task #12),
    `value_wdl_logits` (Task #34), `opp_points` (Task #28). Seit K7
    (2026-11-30) per NAME (`neural_net.named_outputs`), nicht mehr per Index
    hinter festen fuenf Ausgaengen -- `moon` ist optional, `ownership` und
    `endgame` gibt es nicht mehr. Gibt `(pred_points_logits,
    pred_value_wdl_logits, pred_opp_points)` zurueck, je `None` wenn nicht
    vorhanden."""
    heads = named_outputs(model, out_tuple)
    return heads.get("points_dist"), heads.get("value_wdl_logits"), heads.get("opp_points")


# ── Task #35b, "Ranking-Loss auf Geschwister-Q" (Research-Report Idee 7.1)
# ──────────────────────────────────────────────────────────────────────────
# Paarweiser RankNet-Stil-Loss auf den Policy-LOGITS: fuer je zwei
# Geschwister-Kandidaten (RANKING_CACHE_FIELDS, siehe neural_net.py) mit
# klar unterschiedlichem Suchwert Q soll der Kandidat mit dem GROESSEREN Q
# auch den GROESSEREN Policy-Logit bekommen -- ein zusaetzliches Signal
# neben der bestehenden Kreuzentropie auf der Besuchs-Softmax (die nur die
# GESAMTVERTEILUNG trifft, nicht explizit die paarweise REIHENFOLGE der
# Kandidaten trainiert). Additiv, `--ranking-loss-weight` (Default 0.0 =
# AUS) multipliziert das Gewicht in den Gesamt-Loss -- bei 0.0 wird der
# Term unten in `train()` komplett uebersprungen (kein Gradient, keine
# zusaetzliche Rechenzeit, byte-identisches Bestandsverhalten).
#
# MARGIN: nur Paare mit |q_i - q_j| > RANKING_MARGIN fliessen ein (Rauschen
# zwischen nahezu gleichwertigen Kandidaten soll kein hartes Rang-Signal
# erzeugen, siehe Task-Vorgabe "klare Q-Differenz"). Bewusst eine
# Code-Konstante statt ein weiteres CLI-Flag -- Loss-Design soll einfach
# bleiben (STATUS.md-Vorgabe); kann bei Bedarf spaeter zum Flag werden.
RANKING_MARGIN = 0.02

# Alle ungeordneten Paare aus den RANKING_TOPK Cache-Slots, EINMAL
# vorberechnet (K=8 -> 28 Paare) -- vektorisiert per Gather/Index statt
# einer Python-Schleife ueber Paare je Sample.
_RANKING_PAIR_IDX = list(itertools.combinations(range(RANKING_TOPK), 2))
_RANKING_PAIR_I = [i for i, _ in _RANKING_PAIR_IDX]
_RANKING_PAIR_J = [j for _, j in _RANKING_PAIR_IDX]

# Ab welchem --epochs die Cosine-Warnung greift (siehe Scheduler-Block in
# `train()`). Herleitung, nachgerechnet: CosineAnnealingLR mit eta_min=0 hat
# den Faktor (1 + cos(pi * t / T_max)) / 2.
#   T_max = 25, Stopp bei t = 15  ->  0,345  (34,5 % der Start-LR)
#   T_max = 100, Stopp bei t = 15 ->  0,946  (94,6 % der Start-LR)
# Bei T_max = 25 ist ein frueher Stopp also unkritisch (die LR ist bereits auf
# rund ein Drittel gefallen, der Sinn des Annealings ist erfuellt); bei einem
# grossen --epochs regelt der Scheduler faktisch nicht ab. 25 ist damit die
# Grenze, ab der die Kombination "cosine + Early Stopping + kein --lr-t-max"
# eine Meldung verdient. Die Zahl ist eine Auslegungsschwelle fuer eine
# WARNUNG, kein gemessener Optimalwert -- sie aendert kein Verhalten.
COSINE_TMAX_WARN_EPOCHS = 25


def _pairwise_ranking_loss(policy_logits, ranking_action_ids, ranking_child_q, ranking_mask):
    """Task #35b: paarweiser Ranking-Loss + deskriptive Ranking-Accuracy.

    `policy_logits`: (B, NUM_ACTIONS) rohe Policy-Logits (VOR Masking/
    Softmax -- die gespeicherten Geschwister-Aktionen sind per Konstruktion
    immer legale, tatsaechlich im Root-Suchbaum gesehene Kandidaten, ein
    zusaetzliches illegal-Masking ist hier nicht noetig).
    `ranking_action_ids`: (B, RANKING_TOPK) int, -1 = nicht belegter Slot.
    `ranking_child_q`: (B, RANKING_TOPK) float, [0,1]-Skala (root_child_q roh,
    siehe RANKING_CACHE_FIELDS-Kommentar in neural_net.py -- kein Remap
    noetig, nur Differenzen/Vorzeichen gehen ein).
    `ranking_mask`: (B,) float, 1.0 = Sample nutzbar (deckt bereits
    <2-Geschwister UND pol_w==0 ab, siehe Cache-Bau).

    Fuer jedes Paar (i,j) aus den RANKING_TOPK Slots mit BEIDEN Slots belegt,
    Sample-Maske=1 UND |q_i-q_j|>RANKING_MARGIN: RankNet-Logistik-Loss
    `softplus(-sign(q_i-q_j) * (logit_i-logit_j))` -- 0 (im Limit), wenn der
    Logit mit dem groesseren Q auch tatsaechlich groesser ist, waechst sonst.

    Rueckgabe `(loss, accuracy_or_None, n_pairs)`: `loss` ist ein
    Skalar-Tensor (0.0 bei keinem einzigen gueltigen Paar im Batch, sicher
    endlich/differenzierbar). `accuracy` ist der Anteil der gueltigen Paare,
    bei denen das Logit-Vorzeichen zum Q-Vorzeichen passt (rein deskriptiv,
    STATUS.md-Vorgabe "Val-Metrik: paarweise Ranking-Accuracy") -- `None`
    bei keinem gueltigen Paar im Batch. `n_pairs` = Anzahl gueltiger Paare
    (fuer Batch-uebergreifende Mittelung im Aufrufer)."""
    device = policy_logits.device
    ids = ranking_action_ids.long()
    valid_slot = ids >= 0                                   # (B,K) bool
    ids_clamped = ids.clamp(min=0)
    logits_k = policy_logits.gather(1, ids_clamped)          # (B,K)
    q_k = ranking_child_q.float()                            # (B,K)

    idx_i = torch.tensor(_RANKING_PAIR_I, device=device, dtype=torch.long)
    idx_j = torch.tensor(_RANKING_PAIR_J, device=device, dtype=torch.long)
    logit_i = logits_k[:, idx_i]                              # (B,P) P=28
    logit_j = logits_k[:, idx_j]
    q_i = q_k[:, idx_i]
    q_j = q_k[:, idx_j]
    valid_pair = (valid_slot[:, idx_i] & valid_slot[:, idx_j]).float()

    dq = q_i - q_j
    margin_ok = (dq.abs() > RANKING_MARGIN).float()
    sample_ok = ranking_mask.view(-1, 1).float()
    w = valid_pair * margin_ok * sample_ok                   # (B,P)

    sign = torch.sign(dq)
    logit_diff = logit_i - logit_j
    per_pair_loss = F.softplus(-sign * logit_diff)
    n_pairs = w.sum().item()
    loss = (per_pair_loss * w).sum() / w.sum().clamp(min=1e-6)

    accuracy = None
    if n_pairs > 0:
        correct = ((sign * logit_diff) > 0).float()
        accuracy = (correct * w).sum().item() / n_pairs
    return loss, accuracy, n_pairs


def _destretch_wdl_target(targets_v_wdl, wdl_outcome, a, b):
    """Erosions-Arm B (`--wdl-bootstrap-destretch`): entstaucht den
    Bootstrap-Anteil des `values_wdl`-Ziels OHNE Cache-Neubau.

    Hintergrund (Audit Befund 1): `bootstrap_value` stammt aus Suchen der
    Generator-Netze (tanh-Kopf) -- eine per `(v+1)/2` als Wahrscheinlichkeit
    etikettierte, gestauchte Punkte-Marge (gemessener Platt-Fit des
    Champions: B~1,93). Der Cache speichert nur das fertige Blend
    `t = TD_LAMBDA*bv + (1-TD_LAMBDA)*y`, aber `y` (`wdl_outcome`) liegt roh
    daneben -- `bv` ist daher algebraisch exakt rekonstruierbar
    (`bv = (t - (1-TD_LAMBDA)*y) / TD_LAMBDA`; der [0,1]-Clamp beim Cache-Bau
    kann nie gebunden haben, ein Konvex-Blend zweier [0,1]-Werte bleibt in
    [0,1]). Dann Platt-Streckung `sigmoid(a + b*logit(bv))` und Neu-Blend.
    Wo `y == -1` (kein echter Ausgang) bleibt das Ziel unveraendert.
    Grenzfall bv==y (Record ohne bootstrap_value): logit sattigt, sigmoid
    reproduziert ~y, Ziel bleibt effektiv unveraendert -- korrekt."""
    valid = wdl_outcome >= 0.0
    y = wdl_outcome.clamp(min=0.0)
    bv = ((targets_v_wdl - (1.0 - TD_LAMBDA) * y) / TD_LAMBDA).clamp(1e-6, 1.0 - 1e-6)
    logit_bv = torch.log(bv / (1.0 - bv))
    bv_corr = torch.sigmoid(a + b * logit_bv)
    t_corr = TD_LAMBDA * bv_corr + (1.0 - TD_LAMBDA) * y
    return torch.where(valid, t_corr, targets_v_wdl)



@dataclass(frozen=True)
class LossSetup:
    """Wie der Verlust gerechnet wird -- die Knoepfe, die BEIDE Epochen-
    Durchgaenge brauchen.

    Ein Buendel, kein Sammelbeutel: jedes Feld beantwortet dieselbe Frage
    ("wie wird aus Netzausgabe und Ziel eine Zahl?"). Ohne dieses Buendel
    haette `_train_one_epoch` 21 und `_validate_one_epoch` 20 Parameter --
    eine Naht, die so breit ist, ist keine.

    `frozen`, weil sich innerhalb eines Laufs keiner dieser Werte aendert;
    ein versehentliches Zuweisen im Durchgang faellt damit sofort auf.
    """
    destretch_a: float
    destretch_b: float
    wdl_bootstrap_destretch: bool
    wdl_hard_only: bool
    wdl_label_smooth: float
    ranking_loss_weight: float
    exclude_round5: bool
    value_weight: float
    points_weight: float
    moon_loss_weight: float
    surprise_alpha: float
    surprise_confidence_min: float
    mse_loss: object
    # E2-Arm (`--margin-thresholds`): die fuenf lernbaren Rundenskalen
    # (`margin_thresholds.initial_log_scale`) oder None = AUS. Bei None wird
    # der Term in beiden Durchgaengen komplett uebersprungen (kein Gradient,
    # keine Rechenzeit, Batch-Tupel unveraendert) -- Bestand byte-identisch.
    margin_log_scale: object = None
    margin_threshold_weight: float = 0.0
    # Ast M (`--value-head margin`, margin_dist.py): (k_min, k_max, residual) oder
    # None = AUS. Mit Wert haengen `margin_eff_final`/`margin_now` im Batch (hinter
    # `final_margin`, vor dem Wertgewicht), und der Wertverlust ist die
    # Kreuzentropie ueber die Margin-Bereiche.
    margin_dist: object = None
    # par.4k (`--loss-weighting`, loss_weighting.py): `UncertaintyLossWeights` oder
    # None = fixed. Bei None bleibt die Verlustsumme Operation fuer Operation die
    # bisherige (Handgewichte value_weight/points_weight).
    loss_weights: object = None
    # Feste Arme A1/A2 (PREREG_entity_value_target.md par.4k, `--margin-round-blocks`):
    # "none" = Bestand (kein Blockverlust, Summe Operation fuer Operation die bisherige),
    # sonst Verlust der vier abgekoppelten Rundenbloecke mit Gewicht `value_weight` je Block.
    margin_round_blocks: str = "none"
    # g2-b47 (PREREG_entity_shared_base_towers.md par.5d, `--margin-form-sigma` bzw.
    # `--margin-form-sigma-by-round`): Glockenbreite des weichen Form-Ziels je Runde R1..R5
    # (Tupel aus fuenf Werten in Punkten; eine feste Breite steht fuenfmal darin) oder
    # None = hartes Form-Ziel, Bestand bitgleich (margin_dist.py bekommt `form_sigma=None`).
    margin_form_sigma_by_round: object = None
    # g2-b49 (PREREG_entity_shared_base_towers.md par.5d, `--margin-form-teacher`): (Tabelle der
    # Lehrer-Verteilungen [M, K] float16, mu) oder None = hartes Form-Ziel, Bestand bitgleich.
    # Die Tabelle gilt fuer den Datensatz, dessen `margin_form_teacher_ref` auf sie zeigt; die
    # Validierung bekommt deshalb ein eigenes Setup (`val_loss_setup`).
    margin_form_teacher: object = None
    # Geltungsbereich des Lehrer-Ziels (PREREG_entity_g2_window.md par.5b, ENTSCHEID 2026-12-08,
    # `--margin-form-teacher-scope`): "form" = Bestand (Lehrer nur in der Form, bitgleich),
    # "full" = mu * Bestandsverlust + (1 - mu) * Kreuzentropie gegen die ganze Lehrer-Verteilung.
    margin_form_teacher_scope: str = "form"
    # Verlustgewichte je Rolle (g2-b32/g2-b33/g2-b35, PREREG_entity_g2_window.md Absatz "Zwei
    # eigens trainierte Tuerme"): `RoleWeights` oder None = Bestand. Bei None bleibt die
    # Verlustsumme Operation fuer Operation die bisherige; mit Wert bildet
    # `role_weighted_loss` die Summe, und ein Term mit Gewicht 0 wird NICHT addiert (kein
    # Gradient, auch kein 0 * NaN), aber weiter berechnet und protokolliert.
    role_weights: object = None
    # g4 T4 (policy_certainty.py, `--policy-certainty-measure/-alpha`): (Mass, alpha) oder None =
    # Bestand, bitgleich (der Block unten wird dann ganz uebersprungen).
    policy_certainty: object = None


@dataclass(frozen=True)
class RoleWeights:
    """Gewichte der vier Verluste, wie sie in die Summe eingehen (`role_weighted_loss`).

    policy: Faktor auf den Policy-Verlust (einschliesslich Mondterm, der auf `p_loss`
    addiert ist); value/points: die wirksamen Handgewichte (`--value-weight`/
    `--points-weight` bzw. config.py); opp_points: `--opp-points-weight`, ungesetzt
    gleich points (Bestand: Gegnerpunkte haengen am Punktegewicht)."""
    policy: float
    value: float
    points: float
    opp_points: float


def role_weighted_loss(p_loss, v_loss, points_loss, opp_loss, ranking_loss, role_weights,
                       ranking_loss_weight: float):
    """Gesamtverlust mit Rollengewichten (nur mit --loss-weighting fixed; train() bricht
    sonst ab). Ein Term mit Gewicht 0 wird uebersprungen: die Parameter, die nur er
    erreicht, bekommen grad None, der Rumpf bekommt von ihm nichts. Gewicht 1,0 beim Policy-
    Term multipliziert nicht (p_loss unveraendert). Der Ranking-Term (Policy-Logits) folgt
    seinem eigenen Gewicht; train() verbietet ihn bei Policy-Gewicht 0. Alle Gewichte 0 ->
    ValueError (train() faengt das vorher mit Meldung ab)."""
    rw = role_weights
    terms = []
    if rw.policy != 0.0:
        terms.append(p_loss if rw.policy == 1.0 else rw.policy * p_loss)
    if rw.value != 0.0:
        terms.append(rw.value * v_loss)
    if rw.points != 0.0:
        terms.append(rw.points * points_loss)
    if rw.opp_points != 0.0:
        terms.append(rw.opp_points * opp_loss)
    if ranking_loss_weight > 0.0:
        terms.append(ranking_loss_weight * ranking_loss)
    if not terms:
        raise ValueError("role_weighted_loss: alle Verlustgewichte 0, nichts zu lernen")
    loss = terms[0]
    for t in terms[1:]:
        loss = loss + t
    return loss


def towers_phase1_self_weighting(towers_phase, policy_weight, value_weight, points_weight,
                                 opp_points_weight, loss_weighting: str) -> bool:
    """par.5b (PREREG_entity_shared_base_towers.md, "Verlustgewichte der Hilfskoepfe werden selbst
    eingestellt"): Tuerme Phase 1 mit selbstregelnden Gewichten. Die Policy bleibt Bezug mit
    Gewicht 1, das Wertgewicht bleibt 0 (S3 ruht, kein s fuer den Wert); selbstregelnd sind nur
    points und, mit Kopf, opp_points (Start s = -ln(Punktegewicht), loss_weighting.py). Nur je Kopf
    (`uncertainty_heads`), nicht je Runde (das braucht den Wertverlust); kein eigenes
    Gegnerpunkte-Gewicht (es startete sonst nicht am Punktegewicht)."""
    return (towers_phase == 1 and loss_weighting == "uncertainty_heads"
            and float(policy_weight) == 1.0 and opp_points_weight is None
            and float(value_weight) == 0.0 and float(points_weight) > 0.0)


def role_weights_error(policy_weight, value_weight, points_weight, opp_points_weight,
                       opp_points_head: bool, loss_weighting: str, ranking_loss_weight: float,
                       towers_phase=None):
    """Pruefung der Rollengewichte VOR dem Datenaufbau; Rueckgabe Fehlertext oder None.
    `value_weight`/`points_weight` sind die WIRKSAMEN Werte (nach config.py-Default),
    `opp_points_weight` None = folgt points (Bestand). `towers_phase` (None = kein Tuerme-Netz,
    Bestand) gibt die eine Ausnahme der Sperre unten frei: Tuerme Phase 1 mit Wertgewicht 0 und
    selbstregelnden Hilfskoepfen (`towers_phase1_self_weighting`)."""
    for name, w in (("--policy-weight", policy_weight), ("--opp-points-weight", opp_points_weight)):
        if w is not None and not (float(w) >= 0.0):
            return f"{name} {w!r} ungueltig, erlaubt ist >= 0."
    if opp_points_weight is not None and not opp_points_head:
        return "--opp-points-weight ohne --opp-points-head (Knopf ohne Wirkung)."
    opp_eff = float(points_weight) if opp_points_weight is None else float(opp_points_weight)
    deviates = (float(policy_weight) != 1.0 or opp_points_weight is not None
                or float(value_weight) == 0.0 or float(points_weight) == 0.0)
    if deviates and towers_phase1_self_weighting(towers_phase, policy_weight, value_weight,
                                                 points_weight, opp_points_weight, loss_weighting):
        deviates = False
    if loss_weighting != "fixed" and deviates:
        return ("--policy-weight/--opp-points-weight bzw. Gewicht 0 bei Wert oder Punkten "
                "laufen nur mit --loss-weighting fixed (die selbstregelnden Gewichte starten bei "
                "-ln(Handgewicht) und kennen kein Policy-Gewicht).")
    if float(policy_weight) == 0.0 and ranking_loss_weight > 0.0:
        return ("--policy-weight 0 mit --ranking-loss-weight > 0: der Ranking-Term liest die "
                "Policy-Logits und schickte weiter Policy-Gradient in den Rumpf.")
    if (float(policy_weight) == 0.0 and float(value_weight) == 0.0 and float(points_weight) == 0.0
            and (opp_eff == 0.0 or not opp_points_head)):
        return "alle Verlustgewichte 0 (Policy, Wert, Punkte, Gegnerpunkte): nichts zu lernen."
    return None


# g2-b44 (par.5c, Bauform GEAENDERT 2026-12-06): Parameter der Basis, die in Phase 2 mit lernender
# Basis trainierbar sind (S1-Rumpf und Flach-Zweig; die S1-Koepfe bleiben eingefroren,
# entity_towers_net.freeze_base_and_policy).
TOWERS_TRAINABLE_BASE_PREFIXES = ("conv.", "flat_branch.")


def towers_base_lr_groups(model, opt_params, effective_lr, base_lr_scale):
    """g2-b44: teilt die trainierbaren Parameter in (Hauptgruppe, Zusatzgruppen). Ungesetzt
    (None): Hauptgruppe = `opt_params` unveraendert, keine Zusatzgruppe (Bestand bitgleich).
    Gesetzt: die Basis-Parameter (TOWERS_TRAINABLE_BASE_PREFIXES) wandern in eine eigene Gruppe
    mit lr = effective_lr * base_lr_scale. Der Scheduler (Cosine) skaliert jede Gruppe ab ihrer
    eigenen Start-LR, der Plan ist damit derselbe. Reihenfolge der Parameter in beiden Gruppen
    wie in `opt_params`. ValueError, wenn keine Basis-Parameter trainierbar sind."""
    if base_lr_scale is None:
        return list(opt_params), []
    base_ids = {id(p) for n, p in model.named_parameters()
                if n.startswith(TOWERS_TRAINABLE_BASE_PREFIXES)}
    base = [p for p in opt_params if id(p) in base_ids]
    main = [p for p in opt_params if id(p) not in base_ids]
    if not base:
        raise ValueError("--towers-value-base-lr-scale: keine trainierbaren Basis-Parameter "
                         "(Basis eingefroren?)")
    return main, [{"params": base, "lr": float(effective_lr) * float(base_lr_scale)}]


def towers_config_error(entity_architecture, towers_phase, model_encoder, load_version,
                        opp_points_head, moon_head, policy_weight, value_weight, points_weight,
                        weight_average, towers_value_width=None, towers_value_init=VALUE_INIT_COPY,
                        opp_points_weight=None, towers_value_head_hidden=None,
                        towers_value_base_grad_scale=None, towers_freeze_value_tower=False,
                        towers_value_block=False, towers_value_head_param=None,
                        towers_value_base_lr_scale=None):
    """g2-b35 (evaluations/PREREG_entity_shared_base_towers.md par.3): Pruefung von
    --entity-architecture/--towers-phase VOR dem Datenaufbau; Rueckgabe Fehlertext oder None.
    `value_weight`/`points_weight` sind die WIRKSAMEN Werte (nach config.py-Default).

    Phase 1: trainiert alles mit Verlustgewicht != 0 (Rezept: Wertgewicht 0, S3 ruht; > 0 heisst
    S3 trainiert abgeklemmt mit, ohne Gradient in die Basis). Phase 2: S1, S2 und points-Kopf
    eingefroren, nur der Wert-Turm lernt; verlangt einen Tuerme-Checkpoint als --load (Pruefung
    der Datei beim Laden), Policy- und Punktegewicht 0 und ein Wertgewicht > 0.

    par.5b: --towers-value-width (None = hidden_size) und --towers-value-init (copy|cold) nur mit
    towers; cold nur in Phase 2. Breite gegen Start-Checkpoint prueft der Ladeweg
    (`towers_value_init_error`).

    par.5b g2-b11: --towers-value-head-hidden (None = 64, Bestand) nur mit towers und nur mit
    --towers-value-init cold (ein schmalerer Kopf kann die Gewichte nicht uebernehmen).
    par.5b g2-b39: --opp-points-head ist mit towers erlaubt (Kopf an der Basis, nur im Training);
    in Phase 2 eingefroren, also kein eigenes Gewicht ungleich 0 (`opp_points_weight`, None =
    folgt points = 0). Ob der Phase-1-Stand den Kopf traegt, prueft der Ladeweg
    (`towers_opp_head_load_error`).

    Folgearme par.5c/par.5e (alle Defaults = Bestand):
    * g2-b44/g2-b46 `--towers-value-base-grad-scale` s in (0, 1]: S3 liest die Basis mit Gradient
      mal s statt abgeklemmt. In Phase 2 lernt die Basis dann mit (nur S2 und die Koepfe auf S1
      eingefroren); in Phase 1 laeuft der Wert-Gradient in die Basis (g2-b46 Abschnitt A/B).
    * g2-b46 `--towers-freeze-value-tower`: nur Phase 1, S3 fest.
    * g2-b46 Abschnitt A: `--towers-value-init cold` auch in Phase 1, aber nur mit Wertgewicht > 0
      (sonst ruhte ein zufaelliger Turm).
    * g2-b45 `--towers-value-block`, g2-b51 `--towers-value-head-param` (nur mit cold).
    * g2-b44 (Bauform GEAENDERT 2026-12-06) `--towers-value-base-lr-scale` f in (0, 1]: die Basis
      (S1-Rumpf und Flach-Zweig) bekommt eine eigene Parametergruppe mit Lernrate f mal der des
      Wert-Turms, gleicher Plan. Nur Phase 2 und nur mit lernender Basis
      (`--towers-value-base-grad-scale` gesetzt)."""
    if entity_architecture not in ENTITY_ARCHITECTURES:
        return (f"--entity-architecture {entity_architecture!r} unbekannt "
                f"(erlaubt: {', '.join(ENTITY_ARCHITECTURES)}).")
    if entity_architecture != ENTITY_ARCHITECTURE_TOWERS:
        if towers_phase is not None:
            return "--towers-phase nur mit --entity-architecture towers."
        if towers_value_width is not None or towers_value_init != VALUE_INIT_COPY:
            return "--towers-value-width/--towers-value-init nur mit --entity-architecture towers."
        if towers_value_head_hidden is not None:
            return "--towers-value-head-hidden nur mit --entity-architecture towers."
        if (towers_value_base_grad_scale is not None or towers_freeze_value_tower
                or towers_value_block or towers_value_head_param is not None
                or towers_value_base_lr_scale is not None):
            return ("--towers-value-base-grad-scale/--towers-freeze-value-tower/--towers-value-block/"
                    "--towers-value-head-param/--towers-value-base-lr-scale nur mit "
                    "--entity-architecture towers.")
        return None
    if towers_value_base_grad_scale is not None:
        _s = towers_value_base_grad_scale
        if isinstance(_s, bool) or not isinstance(_s, (int, float)) or not (0.0 < float(_s) <= 1.0):
            return (f"--towers-value-base-grad-scale {_s!r}: Zahl in (0, 1] erwartet "
                    f"(ungesetzt = abgeklemmt, Bestand).")
    if towers_value_base_lr_scale is not None:
        _f = towers_value_base_lr_scale
        if isinstance(_f, bool) or not isinstance(_f, (int, float)) or not (0.0 < float(_f) <= 1.0):
            return (f"--towers-value-base-lr-scale {_f!r}: Zahl in (0, 1] erwartet "
                    f"(ungesetzt = eine Parametergruppe, Bestand).")
        if towers_phase != 2 or towers_value_base_grad_scale is None:
            return ("--towers-value-base-lr-scale nur in Phase 2 mit lernender Basis "
                    "(--towers-value-base-grad-scale gesetzt; g2-b44, par.5c).")
    if towers_freeze_value_tower and towers_phase != 1:
        return ("--towers-freeze-value-tower nur in Phase 1 (g2-b46 Abschnitt B; in Phase 2 lernt "
                "nur der Wert-Turm).")
    if towers_value_head_param is not None:
        if towers_value_head_param not in ("logistic", "logistic2"):
            return (f"--towers-value-head-param {towers_value_head_param!r} unbekannt "
                    f"(erlaubt: logistic, logistic2).")
        if towers_value_init != VALUE_INIT_COLD:
            return ("--towers-value-head-param nur mit --towers-value-init cold (g2-b51: der "
                    "parametrische Kopf kann die freien Logits nicht uebernehmen).")
    if towers_value_head_hidden is not None:
        if not isinstance(towers_value_head_hidden, int) or towers_value_head_hidden < 1:
            return f"--towers-value-head-hidden {towers_value_head_hidden!r}: ganze Zahl >= 1 erwartet."
        if towers_value_init != VALUE_INIT_COLD:
            return ("--towers-value-head-hidden nur mit --towers-value-init cold (g2-b11, par.5b: der "
                    "Wertkopf startet kalt, ein anders breiter Kopf kann nicht kopiert werden).")
    if towers_value_init not in VALUE_INIT_MODES:
        return (f"--towers-value-init {towers_value_init!r} unbekannt "
                f"(erlaubt: {', '.join(VALUE_INIT_MODES)}).")
    if towers_value_width is not None and (not isinstance(towers_value_width, int)
                                           or towers_value_width < 1):
        return f"--towers-value-width {towers_value_width!r}: ganze Zahl >= 1 erwartet."
    if (towers_value_init == VALUE_INIT_COLD and towers_phase != 2
            and not (towers_phase == 1 and float(value_weight) > 0.0)):
        return ("--towers-value-init cold nur in Phase 2 (Kaltstart des Wert-Turms auf der fertigen "
                "Basis, PREREG_entity_shared_base_towers.md par.5b) oder in Phase 1 mit Wertgewicht "
                "> 0 (g2-b46 Abschnitt A, par.5c).")
    if model_encoder != "entity":
        return "--entity-architecture towers nur mit --encoder entity."
    if towers_phase not in (1, 2):
        return f"--entity-architecture towers braucht --towers-phase 1 oder 2, nicht {towers_phase!r}."
    if moon_head:
        return "--entity-architecture towers: kein Mondkopf (kein --moon-head)."
    if towers_phase == 2:
        if not load_version:
            return "--towers-phase 2 braucht --load mit einem Tuerme-Checkpoint aus Phase 1."
        if opp_points_weight is not None and float(opp_points_weight) != 0.0:
            return (f"--towers-phase 2: der opp_points-Kopf ist mit der Basis eingefroren, "
                    f"--opp-points-weight muss 0 oder ungesetzt sein (ist {opp_points_weight}).")
        if float(policy_weight) != 0.0 or float(points_weight) != 0.0:
            return (f"--towers-phase 2: Policy und points sind eingefroren, --policy-weight und "
                    f"--points-weight muessen 0 sein (sind {policy_weight}, {points_weight}).")
        if not float(value_weight) > 0.0:
            return f"--towers-phase 2: --value-weight muss > 0 sein (ist {value_weight})."
        if weight_average != "none":
            return ("--towers-phase 2 mit --weight-average: update_bn schaetzte die BatchNorm-"
                    "Statistik der EINGEFRORENEN Teile neu; nicht vorgesehen.")
    return None


def margin_form_teacher_error(teacher, mu, source, value_head, value_target_lambda_by_round,
                              margin_form_sigma_rounds, output="main", scope="form"):
    """g2-b49 (PREREG_entity_shared_base_towers.md par.5d): Pruefung der Lehrer-Knoepfe VOR dem
    Datenaufbau; Rueckgabe Fehlertext oder None. `teacher` None = Bestand (dann duerfen mu, eine
    abweichende Quelle, ein abweichender Ausgang und ein Geltungsbereich != form nicht gesetzt
    sein). Ob der Lehrer zum Ausgang `round_blocks` passt (A1-Bloecke), prueft train() nach dem
    Laden des Lehrers. `scope` (par.5b, ENTSCHEID 2026-12-08): "form" oder "full"."""
    if teacher is None:
        if (mu is not None or source not in (None, "same") or output not in (None, "main")
                or scope not in (None, "form")):
            return ("--margin-form-teacher-mu/--margin-form-teacher-source/"
                    "--margin-form-teacher-output/--margin-form-teacher-scope ohne "
                    "--margin-form-teacher.")
        return None
    if scope not in ("form", "full"):
        return f"--margin-form-teacher-scope {scope!r} unbekannt (erlaubt: form, full)."
    if source not in ("same", "next_round"):
        return f"--margin-form-teacher-source {source!r} unbekannt (erlaubt: same, next_round)."
    if output not in ("main", "round_blocks"):
        return f"--margin-form-teacher-output {output!r} unbekannt (erlaubt: main, round_blocks)."
    if mu is None:
        return ("--margin-form-teacher braucht --margin-form-teacher-mu (Prereg par.5d: mu wird "
                "beim Bau als Sweep festgelegt; kein Default).")
    if isinstance(mu, bool) or not isinstance(mu, (int, float)) or not (0.0 <= float(mu) <= 1.0):
        return f"--margin-form-teacher-mu {mu!r}: Zahl in [0, 1] erwartet."
    if value_head != "margin":
        return "--margin-form-teacher gilt nur mit --value-head margin."
    if value_target_lambda_by_round is None:
        return ("--margin-form-teacher braucht --value-target-lambda-by-round: das Form-Ziel ist "
                "nur ueber die zerlegte Kreuzentropie (M1b) definiert.")
    if margin_form_sigma_rounds is not None:
        return "--margin-form-teacher und --margin-form-sigma(-by-round) schliessen sich aus."
    return None


def build_weight_decay_optimizer(net_params, extra_groups, lr, weight_decay, aux_params=None):
    """g3 Faktor E: AdamW mit entkoppeltem Weight Decay auf den Netzgewichten (`net_params`
    und `extra_groups`, die Zusatzgruppen des Netzes, g2-b44); `aux_params` (Verlustgewichte
    bzw. E2-Skala, KEINE Netzgewichte) bekommen weight_decay 0. AdamW hat einen eigenen Default
    (0,01), darum steht der Wert in jeder Gruppe ausdruecklich. Gruppenreihenfolge wie im
    Bestandsaufbau: Netz, Hilfsgruppe, Zusatzgruppen."""
    wd = float(weight_decay)
    groups = [{"params": net_params, "weight_decay": wd}]
    if aux_params is not None:
        groups.append({"params": aux_params, "weight_decay": 0.0})
    groups += [dict(g, weight_decay=wd) for g in extra_groups]
    return optim.AdamW(groups, lr=lr, weight_decay=wd)


def weight_decay_error(weight_decay):
    """g3 Faktor E (PREREG_entity_g3_experiment_plan.md par.3): Pruefung VOR dem Datenaufbau;
    Rueckgabe Fehlertext oder None. 0 = Bestand (Adam ohne Weight Decay), > 0 = AdamW."""
    if isinstance(weight_decay, bool) or not isinstance(weight_decay, (int, float)):
        return f"--weight-decay {weight_decay!r}: Zahl >= 0 erwartet."
    if not (math.isfinite(float(weight_decay)) and float(weight_decay) >= 0.0):
        return f"--weight-decay {weight_decay!r}: endliche Zahl >= 0 erwartet."
    return None


def margin_form_search_error(mu, teacher, sigma_rounds, value_head, value_target_lambda_by_round,
                             cache_knob_set):
    """g3 Faktor C (PREREG_entity_g3_experiment_plan.md par.3, PREREG_entity_g3_window.md par.6):
    Pruefung der Knoepfe von `--margin-form-search-mu` VOR dem Datenaufbau; Rueckgabe Fehlertext
    oder None (None = Knopf ungesetzt = Bestand oder gueltig). `cache_knob_set`: ob
    MOSAIC_CACHE_ROOT_MARGIN_MOMENTS=1 in der Umgebung steht (ohne ihn traegt der Cache die
    Momente nicht)."""
    if mu is None:
        return None
    if isinstance(mu, bool) or not isinstance(mu, (int, float)) or not (0.0 <= float(mu) <= 1.0):
        return f"--margin-form-search-mu {mu!r}: Zahl in [0, 1] erwartet."
    if value_head != "margin":
        return "--margin-form-search-mu gilt nur mit --value-head margin."
    if value_target_lambda_by_round is None:
        return ("--margin-form-search-mu braucht --value-target-lambda-by-round: das Form-Ziel ist "
                "nur ueber die zerlegte Kreuzentropie (M1b) definiert.")
    if teacher is not None:
        return "--margin-form-search-mu und --margin-form-teacher schliessen sich aus (ein Form-Ziel)."
    if sigma_rounds is not None:
        return "--margin-form-search-mu und --margin-form-sigma(-by-round) schliessen sich aus."
    if not cache_knob_set:
        return ("--margin-form-search-mu braucht MOSAIC_CACHE_ROOT_MARGIN_MOMENTS=1 in der Umgebung "
                "(Rezept-`env`): ohne den Knopf traegt der Cache `root_margin_mean`/"
                "`root_margin_sq_mean` nicht.")
    return None


def first_epoch_snapshots_error(fracs):
    """g2-b42 (par.5c): Anteile in (0, 1), aufsteigend, ohne Doppel; None = Bestand."""
    if fracs is None:
        return None
    try:
        vals = parse_first_epoch_snapshots(fracs)
    except (TypeError, ValueError):
        return f"--first-epoch-snapshots: Zahlenliste erwartet, nicht {fracs!r}."
    if not vals:
        return "--first-epoch-snapshots: leere Liste."
    if not all(0.0 < v < 1.0 for v in vals):
        return f"--first-epoch-snapshots: Anteile in (0, 1) erwartet, nicht {vals!r}."
    if any(b <= a for a, b in zip(vals, vals[1:])):
        return f"--first-epoch-snapshots: streng aufsteigend erwartet, nicht {vals!r}."
    return None


def parse_first_epoch_snapshots(fracs) -> list:
    """'0.25,0.5,0.75' oder Liste -> [0.25, 0.5, 0.75]."""
    if isinstance(fracs, str):
        fracs = [x for x in fracs.split(",") if x.strip()]
    return [float(x) for x in fracs]


def first_epoch_snapshot_steps(fracs, n_batches: int) -> dict:
    """{Batchzahl: Anteil}: Zwischenstand nach round(f * n_batches) Batches der ersten Epoche
    (mindestens 1, hoechstens n_batches - 1; doppelte Schritte fallen zusammen)."""
    steps = {}
    for f in fracs:
        s = min(max(1, int(round(float(f) * n_batches))), max(1, n_batches - 1))
        steps.setdefault(s, float(f))
    return steps


def first_epoch_snapshot_name(version_name: str, frac: float) -> str:
    """Dateiname des Zwischenstands: alphazero_<name>_e1p25.pth fuer 0,25. Bewusst NICHT
    `_ep<E>`, damit Globs auf die Epochenstaende (`_ep*`) ihn nicht mitnehmen."""
    return f"alphazero_{version_name}_e1p{int(round(float(frac) * 100)):02d}.pth"


def epoch_snapshots_error(fracs, first_epoch_fracs=None):
    """g2-b81 bis g2-b85, Bau (a) (PREREG_entity_g2_window.md par.5b): `--epoch-snapshots`,
    Anteile wie beim Bestand (in (0, 1), streng aufsteigend), dazu: schliesst
    `--first-epoch-snapshots` aus, und zwei Anteile duerfen nicht auf denselben Dateinamen
    (`p<NN>`, ganze Prozent) fallen. None = Bestand."""
    if fracs is None:
        return None
    if first_epoch_fracs is not None:
        return ("--epoch-snapshots und --first-epoch-snapshots schliessen sich aus "
                "(--epoch-snapshots schreibt Epoche 1 schon unter denselben Namen _e1p<NN>).")
    err = first_epoch_snapshots_error(fracs)
    if err is not None:
        return err.replace("--first-epoch-snapshots", "--epoch-snapshots")
    vals = parse_first_epoch_snapshots(fracs)
    pcts = [int(round(v * 100)) for v in vals]
    if len(set(pcts)) != len(pcts):
        return (f"--epoch-snapshots: Anteile {vals!r} fallen auf denselben Dateinamen "
                f"(ganze Prozent {pcts!r}).")
    return None


def epoch_snapshot_name(version_name: str, epoch: int, frac: float) -> str:
    """`--epoch-snapshots`: alphazero_<name>_e<E>p<NN>.pth, E 1-basiert. Fuer E = 1 gleich
    `first_epoch_snapshot_name` (gleiche Begruendung: nicht `_ep<E>`)."""
    return f"alphazero_{version_name}_e{int(epoch)}p{int(round(float(frac) * 100)):02d}.pth"


def epoch_snapshot_epochs(epochs: int, epochs_done: int = 0) -> list:
    """Epochen (1-basiert), fuer die `--epoch-snapshots` in diesem Segment schreibt: die noch
    laufenden, also epochs_done + 1 .. epochs (nach --resume ab der ersten nicht fertigen)."""
    return list(range(int(epochs_done) + 1, int(epochs) + 1))


def lr_schedule_start_epoch_error(start_epoch, lr_schedule, lr_t_max, epochs, resume):
    """g2-b82/g2-b83 Stufe 2, Bau (b) (PREREG_entity_g2_window.md par.5b):
    `--lr-schedule-start-epoch K` setzt den Cosine-Plan eines Ursprungslaufs nach K fertigen
    Epochen fort. 0 = Bestand (kein Fehler, unabhaengig von den anderen Schaltern).
    Fehlermeldung oder None.

    `resume` sperrt NICHT mehr (2026-12-09, PREREG_entity_brier_minimum_teacher.md par.9,
    Resume-Befund): ein unterbrochener Stufe-2-Lauf wird mit DEMSELBEN K fortgesetzt. Der
    Scheduler wird dann zuerst versetzt gebaut und danach samt Optimierer aus dem
    Zwischenstand geladen (lr, initial_lr, base_lrs, last_epoch), laeuft also dort weiter, wo
    er stand; ein anderes K als im Zwischenstand faengt der Resume-Fingerabdruck ab
    (`lr_schedule_start_epoch` in `_followup_knobs`). Der Parameter bleibt in der Signatur."""
    if (isinstance(start_epoch, bool) or not isinstance(start_epoch, (int, float))
            or not math.isfinite(start_epoch)):
        return f"--lr-schedule-start-epoch {start_epoch!r}: Zahl >= 0 erwartet (ganz oder mit Bruchteil)."
    if start_epoch < 0:
        return f"--lr-schedule-start-epoch {start_epoch}: Zahl >= 0 erwartet (ganz oder mit Bruchteil)."
    if start_epoch == 0:
        return None
    if lr_schedule != "cosine":
        return (f"--lr-schedule-start-epoch {start_epoch} gilt nur mit --lr-schedule cosine "
                f"(gesetzt: {lr_schedule!r}).")
    if lr_t_max is None:
        return (f"--lr-schedule-start-epoch {start_epoch} verlangt ein ausdrueckliches --lr-t-max "
                f"(der Horizont des Ursprungslaufs; Ersatz durch --epochs waere hier falsch).")
    whole, _frac = split_lr_start_epoch(start_epoch)
    if epochs is not None and whole + int(epochs) > int(lr_t_max):
        return (f"--lr-schedule-start-epoch {start_epoch} plus --epochs {epochs} liegt ueber "
                f"--lr-t-max {lr_t_max}: der Plan liefe ueber sein Ende hinaus "
                f"(mit Bruchteil zaehlt die Teilepoche als erste der --epochs Epochen; Ende bei "
                f"Plan-Epoche {whole} + --epochs).")
    return None


def split_lr_start_epoch(start_epoch):
    """`--lr-schedule-start-epoch K` -> (ganze Epochen, Bruchteil in [0, 1)). g3-b10: K darf einen
    Bruchteil tragen (Zwischenstand e1p75 = 0,75). Ganze Zahlen geben (K, 0.0): Bestand."""
    whole = int(math.floor(float(start_epoch) + 1e-9))
    frac = round(float(start_epoch) - whole, 6)
    return whole, (0.0 if frac < 1e-6 else frac)


def lr_start_epoch_knob_value(start_epoch):
    """Wert fuer Manifest, Fingerabdruck und Checkpoint: ganz = int (Bestand bitgleich), sonst float."""
    whole, frac = split_lr_start_epoch(start_epoch)
    return whole if frac == 0.0 else float(start_epoch)


def lr_start_partial_batches(frac: float, n_batches: int) -> int:
    """Batches der ERSTEN Epoche eines Laufs mit Bruchteil `frac`: die Rest-Epoche hinter dem
    Zwischenstand, also n_batches minus der Schritt, an dem `--epoch-snapshots` bei `frac` speichert
    (`first_epoch_snapshot_steps`, dieselbe Rundung). Bei 0 (ganze Zahl): n_batches."""
    if frac <= 0.0:
        return int(n_batches)
    (step,) = first_epoch_snapshot_steps([frac], n_batches).keys()
    return max(1, int(n_batches) - int(step))   # n_batches = 1: Randfall, mindestens ein Schritt


def cosine_lr_factor(epoch, t_max):
    """Faktor der Cosine-Kurve (eta_min 0) nach `epoch` fertigen Plan-Epochen:
    (1 + cos(pi * epoch / t_max)) / 2. Epoche E (1-basiert) eines durchgehenden Laufs hat
    lr0 * cosine_lr_factor(E - 1, t_max)."""
    return (1.0 + math.cos(math.pi * float(epoch) / float(t_max))) / 2.0


def build_cosine_scheduler(optimizer, t_max, start_epoch=0):
    """CosineAnnealingLR, bei start_epoch = K > 0 um K Epochen versetzt: die erste Epoche
    dieses Laufs bekommt die Lernrate der Epoche K + 1 eines durchgehenden Laufs mit
    demselben T_max, und zwar in JEDER Parametergruppe relativ zu ihrer eigenen Start-LR.

    Weg: `initial_lr` = Start-LR der Gruppe (base_lr des Plans), `lr` = geschlossene Form an
    Stelle K, dann der Scheduler mit last_epoch = K - 1. Der Bau-Schritt des Schedulers zaehlt
    last_epoch auf K hoch und laesst die gesetzte lr stehen (torch 2.12: Zweig `_is_initial`;
    aeltere torch-Versionen nehmen dort die geschlossene Form aus base_lrs, gleicher Wert).
    Jedes weitere step() rechnet dieselbe Rekursion wie ein durchgehender Lauf. Kein step()
    vor optimizer.step(), also keine PyTorch-Warnung. K = 0: exakt der Bestandsaufruf."""
    if not start_epoch:
        return optim.lr_scheduler.CosineAnnealingLR(optimizer, T_max=t_max)
    # g3-b10: der Plan steppt je Epoche, die LR ist INNERHALB einer Epoche konstant. Ein Bruchteil
    # (Zwischenstand mitten in Epoche floor(K)+1) laeuft darum mit der LR dieser Epoche weiter, der
    # Scheduler steht auf floor(K); ganze Zahlen: wie bisher.
    start_epoch = split_lr_start_epoch(start_epoch)[0]
    if not start_epoch:
        return optim.lr_scheduler.CosineAnnealingLR(optimizer, T_max=t_max)
    factor = cosine_lr_factor(start_epoch, t_max)
    for group in optimizer.param_groups:
        group["initial_lr"] = group["lr"]
        group["lr"] = group["initial_lr"] * factor
    return optim.lr_scheduler.CosineAnnealingLR(optimizer, T_max=t_max,
                                                last_epoch=int(start_epoch) - 1)


def _onnx_exporter(towers: bool):
    """Exportfunktion `export(version)` fuer den Auto-Export am Ende von train(): Bestand
    `export_onnx.export`; bei Tuermen (g2-b35) `tools/export_towers_onnx.py` `export`, per Pfad
    geladen (tools/ steht nicht im Suchpfad und soll dort keine Module verschatten)."""
    if not towers:
        from export_onnx import export
        return export
    import importlib.util
    path = Path(__file__).resolve().parent / "tools" / "export_towers_onnx.py"
    spec = importlib.util.spec_from_file_location("export_towers_onnx", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod.export


def _margin_form_sigma_rows(loss_setup, rounds, device):
    """g2-b47: Glockenbreite je Zeile [N] aus der Runde der Zeile, oder None (hartes Form-Ziel,
    Bestand). Runden ausserhalb 1..5 prueft train() vor dem Lauf (`--margin-form-sigma-by-round`);
    bei fester Breite stehen alle fuenf Werte gleich, die Kappung ist dann wirkungslos."""
    if loss_setup.margin_form_sigma_by_round is None:
        return None
    table = torch.tensor(loss_setup.margin_form_sigma_by_round, dtype=torch.float32, device=device)
    r = torch.as_tensor(rounds).reshape(-1).to(device).long()
    return table[(r - 1).clamp(0, table.numel() - 1)]


def _margin_form_teacher_rows(loss_setup, teacher_ref, device):
    """g2-b49: (Quellverteilung [B, K], mu [B], gueltig [B]) fuer `margin_dist` oder None
    (hartes Form-Ziel, Bestand). `teacher_ref` ist der Verweis aus dem Batch-Tupel."""
    if loss_setup.margin_form_teacher is None or teacher_ref is None:
        return None
    from margin_form_teacher import form_teacher_for_batch
    table, mu = loss_setup.margin_form_teacher
    # k_min fuer die Spiegelung am Spielerwechsel (Quelle next_round, margin_form_teacher.py).
    return form_teacher_for_batch(table, teacher_ref, mu, device, k_min=loss_setup.margin_dist[0])


def _train_one_epoch(model, dataloader, dataset, optimizer, device, encoder, n_batches, epoch, loss_setup,
                     prefetch_batches=0, loader_threads=None, after_step=None, max_batches=None) -> dict:
    """EINE Trainingsepoche. Herausgeloest aus `train()` (2026-08-27).

    `after_step` (g2-b42, `--first-epoch-snapshots`; `--epoch-snapshots`): None = Bestand; sonst nach jedem
    Optimiererschritt mit der Zahl der fertigen Batches dieser Epoche aufgerufen.
    `max_batches` (g3-b10, `--lr-schedule-start-epoch` mit Bruchteil): None = ganze Epoche (Bestand);
    sonst endet die Epoche nach so vielen Batches (Rest-Epoche hinter einem Zwischenstand).

    Reine Extraktion: der Rumpf ist Zeile fuer Zeile der bisherige, nur
    ausgerueckt und mit `loss.` vor den Verlust-Knoepfen. Keine
    Verhaltensaenderung -- belegt gegen den Referenzlauf
    (`--train-file-limit 6 --epochs 2 --seed 4242`), dessen `epoch_history`
    im Manifest bitgleich bleiben muss.
    """
    t_loss, t_ploss, t_vloss, t_pointsloss = 0, 0, 0, 0
    t_opp_pointsloss = 0  # Task #28: nur != 0 relevant, wenn opp_points_head aktiv
    t_rankingloss = 0  # Task #35b: nur != 0 relevant, wenn ranking_loss_weight>0
    t_marginloss = 0  # E2-Arm: nur != 0 relevant, wenn --margin-thresholds aktiv
    t_round_block_loss = 0  # A1/A2: nur != 0 relevant, wenn --margin-round-blocks aktiv

    # --prefetch-batches (Lader-Umbau 2026-12-03, engine/py/batch_prefetch.py): 0 = Bestand,
    # der Batch wird im Hauptthread geholt. > 0: ein Hintergrund-Thread baut die naechsten
    # Batches (get_batch, pin_memory, Entpacken von planes/masks), waehrend die GPU rechnet.
    # Gleiche Batches, gleiche Reihenfolge, gleiche RNG-Zuege (Begruendung im Modulkopf);
    # `_pre_unpacked` sagt dem Rumpf unten, dass das Entpacken schon geschehen ist.
    _pre_unpacked = False
    _batches = dataloader
    if prefetch_batches and int(prefetch_batches) > 0:
        from batch_prefetch import prefetch_batches as _prefetch
        _pre_unpacked = bool(dataset.bitpacked) and encoder == "2d"
        _batches = _prefetch(dataloader, int(prefetch_batches), unpack_bitpacked=_pre_unpacked,
                             pin=torch.device(device).type == "cuda", worker_threads=loader_threads)

    if max_batches is not None:
        _batches = itertools.islice(_batches, int(max_batches))
    for _batch_idx, _batch in enumerate(_batches):
        # E2-Arm: mit aktivem Knopf haengt das Dataset die Endmarge als LETZTES
        # Element an (corpus_dataset.py, `final_margin`); hier abgetrennt, damit
        # das Entpacken darunter unveraendert bleibt. Ohne Knopf: kein Zugriff.
        # par.5d (PREREG_asymmetric_selfplay.md, MOSAIC_MASK_DICE_PHASE_VALUE):
        # das Wertgewicht steht HINTER der Endmarge, wird also zuerst abgetrennt.
        s_value_w = None
        if getattr(dataset, "value_weights", None) is not None:
            s_value_w = _batch[-1]
            _batch = _batch[:-1]
        # g2-b49: Verweis auf die Lehrer-Verteilung, hinter der Stichprobenmaske, vor dem
        # Wertgewicht (corpus_dataset.py). Ohne Lehrer kein Zugriff (Bestand).
        s_teacher_ref = None
        if getattr(dataset, "margin_form_teacher_ref", None) is not None:
            s_teacher_ref = _batch[-1]
            _batch = _batch[:-1]
        # M1b: (lambda, p_root) steht hinter m_now, vor dem Wertgewicht; nur nach
        # `prepare_margin_side_mix` (--value-head margin mit --value-target-lambda-by-round).
        # M1c: 0/1-Maske des Margin-Wertverlusts, hinter (lambda, p_root).
        s_value_sub = None
        if getattr(dataset, "value_subsample_w", None) is not None:
            s_value_sub = _batch[-1].to(device).float().view(-1)
            _batch = _batch[:-1]
        s_margin_mix = None
        if getattr(dataset, "margin_side_mix", None) is not None:
            s_margin_mix = _batch[-1].to(device).float()
            _batch = _batch[:-1]
        # Ast M: M* und m_now stehen hinter `final_margin`, vor dem Wertgewicht.
        s_margin_eff = s_margin_now = None
        if getattr(dataset, "margin_eff_final", None) is not None:
            s_margin_eff, s_margin_now = _batch[-2].to(device).float(), _batch[-1].to(device).float()
            _batch = _batch[:-2]
        s_final_margin = None
        if loss_setup.margin_log_scale is not None:
            s_final_margin = _batch[-1]
            _batch = _batch[:-1]
        # MosaicDataset liefert planes VORAN, dann das Basis-Tupel
        # (`corpus_dataset.py::MosaicDataset.__getitem__`). Die Felder
        # opp_points/WDL/Ranking existieren immer, werden nur ggf. nicht im
        # Loss genutzt. K7 (2026-11-30): ownership und endgame_margin/-mask
        # sind entfallen, der flache Encoder ebenso (encoder ist hier immer "2d").
        if encoder == "2d":
            (planes, states, targets_p, targets_v, masks, moon_targets, pol_w, targets_points,
             s_rounds, targets_opp_points, s_opp_mask,
             targets_v_wdl, s_wdl_outcome,
             s_rank_ids, s_rank_q, s_rank_mask) = _batch
            # RAM-Optimierung v21 (Bitpacking): liegt der Cache gepackt
            # vor (`dataset.bitpacked`, Standard seit diesem Feature),
            # kommt `planes` als [B,342]-Bytes statt [B,76,6,6] aus dem
            # DataLoader -- EINMAL pro Batch entpackt, NOCH VOR dem
            # Device-Move (Micro-Benchmark in neural_net.py zeigt diese
            # Reihenfolge als schnellsten Pfad, siehe
            # `unpack_planes_batch`-Kommentar). Alt-Cache/
            # MOSAIC_CACHE_NOPACK=1 -> `bitpacked=False`, `planes` ist
            # bereits [B,76,6,6] wie bisher, Aufruf entfaellt.
            if dataset.bitpacked and not _pre_unpacked:
                planes = unpack_planes_batch(planes)
            # RAM-Optimierung v20: Cache liefert kompakte Typen (planes
            # uint8, states/policies fp16, masks uint8) -- Cast auf
            # float32 erst NACH dem Device-Move (billig, spart Transfer).
            # `.float()` ist fuer Alt-Caches in float32 ein No-op.
            planes = planes.to(device).float()
        else:
            raise ValueError(f"encoder={encoder!r}: nur '2d' (K7, flacher Encoder entfernt)")
        # RAM-Optimierung v21 (Bitpacking): masks-Entpacken analog zu
        # planes oben, UNABHAENGIG vom Encoder (masks gehoeren zum
        # Basis-Tupel, siehe MosaicDataset.__getitem__).
        if dataset.bitpacked and not _pre_unpacked:
            masks = unpack_masks_batch(masks)
        states    = states.to(device).float()
        targets_p = targets_p.to(device).float()
        targets_v = targets_v.to(device)
        targets_points = targets_points.to(device)
        targets_opp_points = targets_opp_points.to(device)
        s_opp_mask = s_opp_mask.to(device)
        targets_v_wdl = targets_v_wdl.to(device)
        s_wdl_outcome = s_wdl_outcome.to(device)
        masks     = masks.to(device).float()
        pol_w     = pol_w.to(device)
        # Task #35b: NUR bei aktivem Gewicht auf Device verschoben --
        # bei ranking_loss_weight==0.0 (Default) bleibt der Batch-Pfad
        # sonst byte-identisch zum Bestand (kein zusaetzlicher Transfer).
        if loss_setup.ranking_loss_weight > 0.0:
            s_rank_ids  = s_rank_ids.to(device)
            s_rank_q    = s_rank_q.to(device)
            s_rank_mask = s_rank_mask.to(device)

        optimizer.zero_grad()
        _out = model(planes, states)
        _heads = named_outputs(model, _out)
        pred_p, pred_v, pred_points = _heads["policy"], _heads["value"], _heads["points"]
        pred_moon = _heads.get("moon")  # K7: nur bei Netzen mit Mondkopf
        (pred_points_logits, pred_value_wdl_logits,
         pred_opp_points) = _unpack_optional_outputs(model, _out)

        # Policy Loss mit Masking:
        # Illegale Aktionen aus pred_p rausrechnen, dann renormalisieren
        masked_logits = pred_p + (masks - 1) * 1e9   # illegale Aktionen auf -inf
        log_probs = F.log_softmax(masked_logits, dim=1)

        per_sample_ce = -torch.sum(targets_p * log_probs, dim=1)   # (B,)
        # Policy-Loss NUR auf echten Drafting-Schritten (pol_w=1); Tiling/Start-
        # One-Hot-Steps (pol_w=0) macht der DFS-Solver — sie würden sonst den
        # Policy-Head mit Tiling-Aktionen fluten und die Drafting-Priors ruinieren.
        # Task #15 B (2026-07-28): Runde-5-Samples optional komplett aus
        # dem Loss nehmen. Das Netz wird in Runde 5 NIE konsultiert
        # (net_mcts.rs:2265 bypassed den Suchpfad zu round5::choose_action,
        # der R4-Bootstrap nutzt round5::exact_round5_outcome) -- ~17% der
        # Value- und ~15% der Policy-Samples gehen dort in Entscheidungen,
        # die ein exakter Alpha-Beta-Solver trifft. Praezedenzfall: pol_w=0
        # fuer Tiling-Schritte, weil das der DFS-Solver macht.
        rw = (s_rounds.to(device) != 5).float() if loss_setup.exclude_round5 else None

        w = pol_w if rw is None else pol_w * rw

        # UEBERRAECHUNGS-GEWICHTUNG (v23-b03, PREREG_policy_surprise_weighting.md
        # par.3a). Stichproben, an denen das Netz JETZT danebenliegt, zaehlen
        # mehr. Bei alpha = 0.0 wird der Block GANZ uebersprungen -- dann ist
        # der Pfad bit-identisch zum Bestand (Muster wie moon_loss_weight).
        #
        # Die Ueberraschung kostet nichts Zusaetzliches: der Policy-Verlust IST
        # die Kreuzentropie, und CE = H(target) + KL(target || netz). Also ist
        # `kl = per_sample_ce - H(target)`, und H(target) ist eine reine
        # Funktion des gespeicherten Ziels. KEIN neues Feld, KEINE
        # Cache-Key-Komponente, alle Bloecke bleiben gueltig.
        if loss_setup.surprise_alpha > 0.0:
            with torch.no_grad():
                # H(target) mit 0*log0 = 0; `targets_p` ist bereits normiert.
                t_ent = -(targets_p * torch.log(targets_p.clamp(min=1e-12))).sum(dim=1)
                kl = (per_sample_ce.detach() - t_ent).clamp(min=0.0)
                # Bezug ist der Mittelwert ueber die GUELTIGEN Samples (w > 0):
                # maskierte Zeilen duerfen den Massstab nicht verschieben.
                wsum = w.sum().clamp(min=1e-6)
                kl_mean = (kl * w).sum() / wsum
                raw = (kl / kl_mean.clamp(min=1e-6)) ** loss_setup.surprise_alpha
                # Kappung: ein verrauschtes Ziel darf keinen Batch dominieren.
                w_surp = raw.clamp(0.25, 4.0)
                # SICHERHEITS-TOR (v24-b05, PREREG_policy_surprise_weighting.md
                # par.10, Nutzer 2026-09-05): die Ueberraschung zaehlt nur dort,
                # wo die SUCHE sich sicher ist -- Top-1 des (geschaerften)
                # Ziels >= Schwelle. Alle anderen Stichproben behalten Gewicht 1.
                # Grund: bei 100 Sims mit Wurzelrauschen liegen die groessten
                # Abweichungen Ziel/Netz in derselben Ecke wie die verrauschtesten
                # Ziele (v23-b03, alpha 0,5 ohne Tor: Spalten 0,500 gegen 0,631);
                # das Tor trennt Geschenk von Laerm. 0.0 (Default) = kein Tor,
                # bit-identisch zum v23-b03-Pfad.
                if loss_setup.surprise_confidence_min > 0.0:
                    conf_gate = (targets_p.max(dim=1).values >= loss_setup.surprise_confidence_min)
                    w_surp = torch.where(conf_gate, w_surp, torch.ones_like(w_surp))
                # Normierung auf Mittel 1 ueber die gueltigen Samples -- haelt
                # die Loss-SKALA und damit die effektive Lernrate konstant.
                # Ohne sie waere der Arm mit einem LR-Wechsel konfundiert.
                w_surp = w_surp / ((w_surp * w).sum() / wsum).clamp(min=1e-6)
            # `w_surp` ist detached (no_grad): flösse der Gradient durch das
            # Gewicht, koennte das Netz den Verlust senken, indem es das
            # Gewicht dort drueckt, wo die CE hoch ist -- eine Abkuerzung
            # statt Lernen.
            w = w * w_surp
        # g4 T4: Gewichtung nach Zielsicherheit (policy_certainty.py), nur im Training.
        if loss_setup.policy_certainty is not None:
            w = w * certainty_weight_factor(targets_p, masks, w, *loss_setup.policy_certainty)
        p_loss = (per_sample_ce * w).sum() / w.sum().clamp(min=1e-6)
        # par.5d: Wertmaske der Wuerfelphase. Faltet das Wertgewicht in `rw`,
        # NACHDEM das Policy-Gewicht `w` gebildet ist -- ab hier wirkt `rw` nur
        # noch auf die Wert-artigen Verluste (Wert/WDL, Margen-Schwellen, Punkte,
        # Gegnerpunkte), genau der Weg von --exclude-round5. Ohne Feld `None`,
        # `rw` bleibt unberuehrt (Bestand byte-identisch).
        if s_value_w is not None:
            _vw = s_value_w.to(device).float().view(-1)
            rw = _vw if rw is None else rw * _vw

        # Moon-Order Loss direkt zu Policy-Loss, seit --moon-loss-weight mit
        # EINEM Hyperparameter (Default 1.0 = Bestandsverhalten).
        # Plackett-Luce-NLL statt MSE-auf-Rängen: der moon_order_head liefert
        # jetzt echte Präferenz-SCORES, die net_mcts.rs zur Suchzeit direkt als
        # P(Order)-Verteilung nutzt (statt einer bloßen Rang-Regression).
        #
        # Warum abschaltbar (PREREG_implementation_review_unprimed.md Befund 2,
        # 2026-08-20): `moon_order_target` ist ein belegter No-Op --
        # `self_play.rs:678-685` bewertet alle Permutationen mit
        # `solve_round_final_score`, das nur `players[pi]` liest, waehrend die
        # Mondreihenfolge in `state.factories` lebt; alle Permutationen scoren
        # identisch, `perms[0]` (rohe Beutelreihenfolge) gewinnt. Der Kopf
        # trainiert also auf Rauschen und zieht dabei laut Task #38 potenziell
        # ~1/3 des Policy-Gradienten.
        #
        # Bei Gewicht 0.0 wird der Term GANZ uebersprungen (Muster
        # `ranking_loss_weight` oben: kein zusaetzlicher Device-Transfer, keine
        # 5-Schritt-Schleife) -- NICHT wegen NaN-Gefahr. GEPRUEFT 2026-08-30 an
        # einem Batch ohne jeden Sonnenzug: `plackett_luce_moon_loss` selbst
        # liefert dort saubere Nullen (sie maskiert mit -1e9 statt -inf, eine
        # vollstaendig maskierte Zeile bleibt ein wohldefiniertes
        # Gleichverteilungs-Softmax, und `torch.where(has_rank_t, ...)`
        # verwirft ihren Beitrag). NaN entsteht erst aus `.mean()` einer LEEREN
        # Auswahl -- und genau davor steht seit jeher der `sun_mask.any()`-
        # Guard unten. Die Falle ist also real nur OHNE diesen Guard; das
        # Ueberspringen bei 0.0 ist eine Kosten-, keine Korrektheitsmassnahme.
        # K7: ohne Mondkopf (Default neuer Netze) gibt es keinen Mondverlust.
        if loss_setup.moon_loss_weight > 0.0 and pred_moon is not None:
            moon_targets = moon_targets.to(device)
            # BUGFIX: sun_mask prüfte zuvor nur Spalte 0 (blau) auf >=0 -- das
            # schloss gültige Sonnenzug-Samples aus, deren Restfarben blau nicht
            # enthielten (z.B. remaining=[gelb,rot]), und verzerrte den Loss
            # systematisch zugunsten blau-haltiger Samples. Jetzt: irgendeine Spalte.
            sun_mask = (moon_targets >= 0).any(dim=1)
            if sun_mask.any():
                moon_nll = plackett_luce_moon_loss(pred_moon, moon_targets)
                p_loss = p_loss + loss_setup.moon_loss_weight * moon_nll[sun_mask].mean()

        # Value-/Punkte-Aux-Losses: reines Trainings-Zusatzsignal fuer den
        # Trunk (Suche/Self-Play nutzt weiterhin nur die Policy, siehe
        # evaluations/stage2_investigation.md) -- klein gewichtet, damit
        # sie den Policy-Loss nicht dominieren.
        rw2 = rw.view(-1, 1) if rw is not None else None
        denom = rw2.sum().clamp(min=1e-6) if rw2 is not None else None
        # Task #34: bei aktivem WDL-Kopf ist der Value-Verlust eine
        # Kreuzentropie mit WEICHEN Labels statt MSE (siehe
        # VALUE_SCHEMA_VERSION=16-Kommentar in neural_net.py). Ein
        # 2-Logit-Softmax reduziert algebraisch auf BCEWithLogits der
        # Logit-DIFFERENZ gegen die Ziel-Wahrscheinlichkeit `targets_v_wdl`
        # -- numerisch identisch zur kategorialen Kreuzentropie
        # -log(softmax)[y], aber stabiler (kein manuelles log(softmax)).
        # ACHTUNG (STATUS.md "val_combined"-Falle): diese Loss-GROESSE hat
        # eine ANDERE Einheit als die MSE des tanh-Arms -- `val_combined`
        # (current_metric weiter unten) ist damit NUR arm-INTERN fuer die
        # Checkpoint-Auswahl vergleichbar, NICHT zwischen tanh- und
        # wdl-Laeufen (siehe Kommentar an der current_metric-Stelle).
        if loss_setup.margin_dist is not None:
            # Ast M (par.4j): Kreuzentropie ueber die Margin-Bereiche gegen M* bzw.
            # den Rest M* - m_now, maskiert mit wdl_outcome >= 0 und gewichtet mit
            # `rw` wie der hard-only-Zweig darunter. M1b: mit `s_margin_mix`
            # zerlegte Kreuzentropie (Seite gegen root_q gemischt, lambda je Runde);
            # ohne (None) der M1-Verlust unveraendert.
            _mk_min, _mk_max, _m_resid = loss_setup.margin_dist
            # M1c: die Stichprobenmaske wirkt NUR hier (Policy und andere Koepfe
            # behalten `rw`), als 0/1-Faktor ohne Hochskalierung; Nenner bleibt die
            # maskierte Gewichtssumme wie im Bestand.
            _rw_m = rw
            if s_value_sub is not None:
                _rw_m = s_value_sub if rw is None else rw * s_value_sub
            # g2-b47: Glockenbreite des weichen Form-Ziels je Zeile (None = hartes Ziel, Bestand).
            _form_sigma = _margin_form_sigma_rows(loss_setup, s_rounds, device)
            # g2-b49: Form-Ziel aus dem Lehrer (None = Bestand).
            _form_teacher = _margin_form_teacher_rows(loss_setup, s_teacher_ref, device)
            if loss_setup.loss_weights is not None and loss_setup.loss_weights.per_round:
                # par.4k selbstregelnd je Runde: Verlust je Runde (gleiche Maske, Beimischung
                # und Stichprobe); `v_loss` ist das Gesamtmittel daraus, nur fuers Logging.
                v_loss_r, v_w_r = margin_dist_loss_by_round(
                    _heads["margin_logits"], s_margin_eff, s_margin_now, s_wdl_outcome,
                    _mk_min, _mk_max, _m_resid, s_rounds, _rw_m, side_mix=s_margin_mix,
                    form_sigma=_form_sigma, form_teacher=_form_teacher,
                    form_teacher_scope=loss_setup.margin_form_teacher_scope)
                v_loss = (v_loss_r * v_w_r).sum() / v_w_r.sum().clamp(min=1e-6)
            else:
                v_loss, _ = margin_dist_loss(_heads["margin_logits"], s_margin_eff, s_margin_now,
                                             s_wdl_outcome, _mk_min, _mk_max, _m_resid, _rw_m,
                                             side_mix=s_margin_mix, form_sigma=_form_sigma,
                                             form_teacher=_form_teacher,
                                             form_teacher_scope=loss_setup.margin_form_teacher_scope)
            # A1/A2 (par.4k): Block r lernt nur aus Zeilen der Runde r, mit demselben Ziel,
            # derselben Maske, Beimischung und Stichprobe wie der Hauptausgang (`_rw_m`);
            # Summe der Rundenmittel, Gewicht unten value_weight je Block. Die Bloecke
            # rechnen auf `shared.detach()` -- kein Gradient in den Rumpf.
            if loss_setup.margin_round_blocks != "none":
                rb_loss_r, _ = margin_round_block_loss(
                    _heads["margin_round_logits"], s_margin_eff, s_margin_now, s_wdl_outcome,
                    _mk_min, _mk_max, _m_resid, s_rounds, _rw_m, side_mix=s_margin_mix,
                    form_sigma=_form_sigma, form_teacher=_form_teacher,
                    form_teacher_scope=loss_setup.margin_form_teacher_scope)
                rb_loss = rb_loss_r.sum()
        elif pred_value_wdl_logits is not None:
            logit_diff = pred_value_wdl_logits[:, 1] - pred_value_wdl_logits[:, 0]
            # Task #34 Audit 2026-08-05 (`--wdl-hard-only`): `values_wdl`
            # ist TD-geblendet mit `bootstrap_value` -- und der stammt aus
            # Self-Play-Suchen der GENERATOR-Netze (v16-v18, tanh-Kopf,
            # Platt-B~1,9): eine gestauchte Punkte-Marge, als
            # Wahrscheinlichkeit gelesen. Die Haelfte (TD_LAMBDA=0,5) des
            # "kohaerenten" WDL-Ziels traegt also die ALTE Semantik weiter.
            # Dieser Schalter trainiert stattdessen auf dem ROHEN Ausgang
            # `wdl_outcome` (-1 = unbekannt -> maskiert) -- das einzige auf
            # Bestandskorpora saubere Wahrscheinlichkeits-Ziel, bis eine
            # Kampagne mit WDL-Generator neue Bootstrap-Werte liefert.
            if loss_setup.wdl_hard_only:
                v_wdl_target = s_wdl_outcome.view(-1)
                wdl_mask = (v_wdl_target >= 0.0).float()
                # Erosions-Arm A (`--wdl-label-smooth`): weiche Labels
                # 1-eps/2 bzw. eps/2 statt 1/0 -- testet die
                # Memorisierungs-Hypothese (Trainings-Loss 0,60->0,39 bei
                # steigendem Val-Brier). Brier unten bleibt gegen den
                # ROHEN Ausgang gerechnet, unveraendert vergleichbar.
                hard_t = v_wdl_target.clamp(min=0.0)
                if loss_setup.wdl_label_smooth > 0.0:
                    hard_t = hard_t * (1.0 - loss_setup.wdl_label_smooth) + 0.5 * loss_setup.wdl_label_smooth
                v_bce = F.binary_cross_entropy_with_logits(
                    logit_diff, hard_t, reduction="none") * wdl_mask
                if rw is None:
                    v_loss = v_bce.sum() / wdl_mask.sum().clamp(min=1.0)
                else:
                    # Audit-F3: Nenner muss die MASKIERTE Gewichtssumme
                    # sein -- `denom` (=rw2.sum()) zaehlt auch
                    # wdl_mask==0-Samples und verduennte den Loss.
                    v_loss = ((v_bce.view(-1, 1) * rw2).sum()
                              / (wdl_mask.view(-1, 1) * rw2).sum().clamp(min=1e-6))
            else:
                v_wdl_target = targets_v_wdl.view(-1)
                if loss_setup.wdl_bootstrap_destretch:
                    v_wdl_target = _destretch_wdl_target(
                        v_wdl_target, s_wdl_outcome.view(-1),
                        loss_setup.destretch_a, loss_setup.destretch_b)
                if rw is None:
                    v_loss = F.binary_cross_entropy_with_logits(logit_diff, v_wdl_target)
                else:
                    v_bce = F.binary_cross_entropy_with_logits(logit_diff, v_wdl_target, reduction="none")
                    v_loss = (v_bce.view(-1, 1) * rw2).sum() / denom
        elif rw is None:
            v_loss = loss_setup.mse_loss(pred_v, targets_v)
        else:
            v_loss = (((pred_v - targets_v) ** 2) * rw2).sum() / denom

        # E2-Arm (`--margin-thresholds`, margin_thresholds.py): Proportional-
        # Odds-Verlust auf DEMSELBEN Logit wie der Wertverlust oben
        # (`logit_diff`, nur im WDL-Zweig gesetzt; train() bricht ohne
        # `--value-head wdl` vorher ab). Ziel an der Schwelle 0 ist der rohe
        # Ausgang `s_wdl_outcome`, an +-5/+-10 die Endmarge. `rw` (--exclude-
        # round5) maskiert wie beim Wertverlust. Ohne Knopf uebersprungen.
        if loss_setup.margin_log_scale is not None:
            margin_loss, _ = margin_threshold_loss(
                logit_diff, s_wdl_outcome, s_final_margin.to(device), s_rounds.to(device),
                loss_setup.margin_log_scale, rw)

        # Task #12: bei aktivem Verteilungs-Kopf ist der Punkte-Verlust eine
        # KREUZENTROPIE gegen ein HL-Gauss-geglaettetes Ziel statt MSE auf
        # dem Erwartungswert -- reicheres Gradientensignal, robuster gegen
        # Ausreisser (Farebrother et al. 2024). Der ausgegebene Skalar
        # bleibt der Erwartungswert, die Schnittstelle also unveraendert.
        if pred_points_logits is not None:
            points_loss = points_dist_loss(
                pred_points_logits, targets_points, model, rw2, denom)
        elif rw is None:
            points_loss = loss_setup.mse_loss(pred_points, targets_points)
        else:
            points_loss = (((pred_points - targets_points) ** 2) * rw2).sum() / denom

        # Task #28 (PREREG_task28_aggression.md "Minimal-invasiver
        # Zuschnitt" Punkt 2): Opp-Punkte-Aux-Loss, NUR wenn der additive
        # Kopf aktiv ist. MSE, Gewicht = POINTS_WEIGHT (symmetrisch zum
        # eigenen Punkte-Kopf, kein neues Tuning), maskiert mit
        # `s_opp_mask` (0 bei unvollstaendigen Partien ODER einem Alt-
        # Cache ohne das Feld -- kein erfundener Zielwert geht in den
        # Loss ein) UND zusaetzlich mit `rw` (--exclude-round5), falls
        # aktiv -- gleiches Kombinationsmuster wie beim Punkte-Loss oben.
        # Geht NICHT in `val_combined`/die Checkpoint-Auswahl ein (siehe
        # Kommentar an der Auswahlstelle unten) -- Bestandsmetrik bleibt
        # unveraendert vergleichbar mit Alt-Laeufen.
        opp_loss = torch.zeros((), device=device)
        if pred_opp_points is not None:
            opp_w = s_opp_mask.view(-1, 1) if rw2 is None else s_opp_mask.view(-1, 1) * rw2
            opp_denom = opp_w.sum().clamp(min=1e-6)
            opp_loss = (((pred_opp_points - targets_opp_points) ** 2) * opp_w).sum() / opp_denom

        # Task #35b ("Ranking-Loss auf Geschwister-Q"): NUR berechnet,
        # wenn `ranking_loss_weight>0` -- bei 0.0 (Default) komplett
        # uebersprungen, kein zusaetzlicher Gradient/keine zusaetzliche
        # Rechenzeit, byte-identisches Bestandsverhalten. Kein eigener
        # Modell-Kopf (nutzt die bestehenden Policy-Logits `pred_p`
        # VOR dem Illegal-Masking, siehe `_pairwise_ranking_loss`-
        # Docstring). Geht NICHT in val_combined/Brier-Checkpoint-
        # Auswahl ein (Muster opp_loss oben).
        ranking_loss = torch.zeros((), device=device)
        if loss_setup.ranking_loss_weight > 0.0:
            ranking_loss, _rk_acc, _rk_n = _pairwise_ranking_loss(
                pred_p, s_rank_ids, s_rank_q, s_rank_mask)

        _lw = loss_setup.loss_weights
        if _lw is None:
            loss = (p_loss + loss_setup.value_weight * v_loss
                    + loss_setup.points_weight * points_loss
                    + loss_setup.points_weight * opp_loss
                    + loss_setup.ranking_loss_weight * ranking_loss)
            # Rollengewichte (g2-b32/g2-b33/g2-b35): ersetzen die Summe darueber, die damit
            # Zeichen fuer Zeichen der Bestandsausdruck bleibt (Test
            # test_fixed_source_is_unchanged_expression). Ohne Knopf (None) kein Eingriff.
            if loss_setup.role_weights is not None:
                loss = role_weighted_loss(p_loss, v_loss, points_loss, opp_loss, ranking_loss,
                                          loss_setup.role_weights, loss_setup.ranking_loss_weight)
        else:
            # par.4k selbstregelnd: je Kopf exp(-s) L + s/2 (loss_weighting.py), Policy
            # und Ranking (Policy-Hilfsterm) mit festem Gewicht. Gegnerpunkte nur, wenn der
            # Kopf existiert (sonst zoege L = 0 das s ohne Grenze nach unten).
            if _lw.per_round:
                _v_term = _lw.value_rounds_term(v_loss_r, v_w_r)
            elif "value" in _lw.head_names:
                _v_term = _lw.head_term("value", v_loss)
            else:
                # Tuerme Phase 1 (par.5b): Wertgewicht 0, kein s fuer den Wert, der Wertverlust
                # wird nicht addiert (S3 ruht), aber weiter gemessen.
                _v_term = None
            if _v_term is None:
                loss = (p_loss + _lw.head_term("points", points_loss)
                        + loss_setup.ranking_loss_weight * ranking_loss)
            else:
                loss = (p_loss + _v_term + _lw.head_term("points", points_loss)
                        + loss_setup.ranking_loss_weight * ranking_loss)
            if "opp_points" in _lw.head_names:
                loss = loss + _lw.head_term("opp_points", opp_loss)
        # E2-Arm: Gewicht relativ zum Wertverlust (value_weight *
        # margin_threshold_weight), damit 1.0 heisst "so schwer wie der
        # bestehende Wertterm". Nur mit Knopf addiert -- ohne bleibt die
        # Summe Operation fuer Operation die bisherige.
        if loss_setup.margin_log_scale is not None:
            loss = loss + (loss_setup.value_weight * loss_setup.margin_threshold_weight) * margin_loss
        # A1/A2: Blockverlust nur mit Knopf addiert (ohne bleibt die Summe die bisherige).
        if loss_setup.margin_round_blocks != "none":
            loss = loss + loss_setup.value_weight * rb_loss
        loss.backward()
        optimizer.step()
        if after_step is not None:
            after_step(_batch_idx + 1)

        t_loss       += loss.item()
        t_ploss      += p_loss.item()
        t_vloss      += v_loss.item()
        t_pointsloss += points_loss.item()
        if pred_opp_points is not None:
            t_opp_pointsloss += opp_loss.item()
        if loss_setup.ranking_loss_weight > 0.0:
            t_rankingloss += ranking_loss.item()
        if loss_setup.margin_log_scale is not None:
            t_marginloss += margin_loss.item()
        if loss_setup.margin_round_blocks != "none":
            t_round_block_loss += rb_loss.item()

    return {"t_loss": t_loss, "t_ploss": t_ploss, "t_vloss": t_vloss, "t_pointsloss": t_pointsloss, "t_opp_pointsloss": t_opp_pointsloss, "t_rankingloss": t_rankingloss, "t_marginloss": t_marginloss, "t_round_block_loss": t_round_block_loss}


def _model_inputs_from_batch(batch, dataset, device, encoder, loss_setup) -> tuple:
    """Nur die Netz-EINGABEN eines Trainings-Batches, fuer die BN-Neuschaetzung des
    gemittelten Stands (PREREG_v35_window.md par.16). Abtrennen und Entpacken wie in
    `_train_one_epoch`: Wertgewicht (par.5d) und Endmarge (E2-Arm) haengen hinten,
    `planes` kommt bei 2D voran und ggf. bitgepackt."""
    if getattr(dataset, "value_weights", None) is not None:
        batch = batch[:-1]
    if getattr(dataset, "margin_form_teacher_ref", None) is not None:  # g2-b49
        batch = batch[:-1]
    if getattr(dataset, "value_subsample_w", None) is not None:  # M1c
        batch = batch[:-1]
    if getattr(dataset, "margin_side_mix", None) is not None:  # M1b
        batch = batch[:-1]
    if getattr(dataset, "margin_eff_final", None) is not None:  # Ast M
        batch = batch[:-2]
    if loss_setup.margin_log_scale is not None:
        batch = batch[:-1]
    if encoder == "2d":
        planes, states = batch[0], batch[1]
        if dataset.bitpacked:
            planes = unpack_planes_batch(planes)
        return planes.to(device).float(), states.to(device).float()
    return (batch[0].to(device).float(),)


def _validate_one_epoch(model, val_dataloader, val_dataset, device, encoder, loss_setup) -> dict:
    """EINE Validierungsepoche. Herausgeloest aus `train()` (2026-08-27).

    Gibt die Kennzahlen zurueck, die `train()` danach in die Historien
    schreibt.
    """
    epoch_val_ploss = None
    epoch_val_vloss = None
    epoch_val_pointsloss = None
    epoch_val_value_r2 = None
    epoch_val_points_r2 = None
    epoch_val_opp_pointsloss = None
    epoch_val_opp_points_r2 = None
    epoch_val_ranking_acc = None  # Task #35b: rein deskriptiv, siehe val_ranking_acc_history
    epoch_val_brier = None  # Task #34: arm-uebergreifend vergleichbare Kalibrierungskennzahl
    epoch_val_margin_loss = None  # E2-Arm: rein deskriptiv, NICHT Teil von val_combined
    epoch_val_round_blocks = None  # A1/A2 (par.4k): rein deskriptiv, nur mit Knopf
    if val_dataloader is not None:
        model.eval()
        val_margin_loss_sum, val_margin_w = 0.0, 0.0  # E2-Arm, nur mit Knopf befuellt
        val_ploss_sum, val_vloss_sum, val_pointsloss_sum, val_batches = 0.0, 0.0, 0.0, 0
        val_opp_pointsloss_sum, val_opp_batches = 0.0, 0  # Task #28, nur relevant wenn opp_points_head aktiv
        val_rank_correct_sum, val_rank_n = 0.0, 0.0  # Task #35b, nur relevant wenn ranking_loss_weight>0
        v_sum, v_sumsq, v_sqerr_sum, n_v = 0.0, 0.0, 0.0, 0
        pts_sum, pts_sumsq, pts_sqerr_sum, n_pts = 0.0, 0.0, 0.0, 0
        opp_sum, opp_sumsq, opp_sqerr_sum, n_opp = 0.0, 0.0, 0.0, 0
        brier_sqerr_sum, n_brier = 0.0, 0  # Task #34
        # A1/A2 (par.4k): Summen je Block (R1..R4), nur mit --margin-round-blocks befuellt.
        _nb = MARGIN_ROUND_BLOCKS
        rb_val_loss_sum = torch.zeros(_nb, dtype=torch.float64)
        rb_val_w = torch.zeros(_nb, dtype=torch.float64)
        rb_brier_block, rb_brier_main, rb_brier_n = [0.0] * _nb, [0.0] * _nb, [0] * _nb
        with torch.no_grad():
            for _v_batch in val_dataloader:
                # E2-Arm: Endmarge als letztes Element abtrennen (wie im
                # Trainingsdurchgang); der Val-Cache traegt sie unter demselben
                # Knopf (Fenster-Schluessel `+finalmargin_v1`).
                # par.5d: Wertgewicht steht dahinter, also zuerst abtrennen.
                v_value_w = None
                if getattr(val_dataset, "value_weights", None) is not None:
                    v_value_w = _v_batch[-1]
                    _v_batch = _v_batch[:-1]
                v_teacher_ref = None  # g2-b49, wie im Trainingsdurchgang
                if getattr(val_dataset, "margin_form_teacher_ref", None) is not None:
                    v_teacher_ref = _v_batch[-1]
                    _v_batch = _v_batch[:-1]
                # M1b und Ast M: wie im Trainingsdurchgang.
                if getattr(val_dataset, "value_subsample_w", None) is not None:  # M1c, nie gesetzt
                    _v_batch = _v_batch[:-1]
                v_margin_mix = None
                if getattr(val_dataset, "margin_side_mix", None) is not None:
                    v_margin_mix = _v_batch[-1].to(device).float()
                    _v_batch = _v_batch[:-1]
                v_margin_eff = v_margin_now = None
                if getattr(val_dataset, "margin_eff_final", None) is not None:
                    v_margin_eff, v_margin_now = _v_batch[-2].to(device).float(), _v_batch[-1].to(device).float()
                    _v_batch = _v_batch[:-2]
                v_final_margin = None
                if loss_setup.margin_log_scale is not None:
                    v_final_margin = _v_batch[-1]
                    _v_batch = _v_batch[:-1]
                if encoder == "2d":
                    (v_planes, v_states, v_targets_p, v_targets_v, v_masks, _vmoon, v_pol_w,
                     v_targets_points, v_rounds, v_targets_opp_points, v_opp_mask,
                     v_targets_v_wdl, v_wdl_outcome,
                     v_rank_ids, v_rank_q, v_rank_mask) = _v_batch
                    # RAM-Optimierung v21 (Bitpacking): Entpacken wie im
                    # Trainingszweig, siehe dortigen Kommentar.
                    if val_dataset.bitpacked:
                        v_planes = unpack_planes_batch(v_planes)
                    # RAM-Optimierung v20: Cast wie im Trainingszweig.
                    v_planes = v_planes.to(device).float()
                else:
                    raise ValueError(f"encoder={encoder!r}: nur '2d' (K7, flacher Encoder entfernt)")
                if val_dataset.bitpacked:
                    v_masks = unpack_masks_batch(v_masks)
                v_states = v_states.to(device).float()
                v_targets_p = v_targets_p.to(device).float()
                v_targets_v = v_targets_v.to(device)
                v_targets_points = v_targets_points.to(device)
                v_targets_opp_points = v_targets_opp_points.to(device)
                v_opp_mask = v_opp_mask.to(device)
                v_targets_v_wdl = v_targets_v_wdl.to(device)
                v_wdl_outcome = v_wdl_outcome.to(device)
                v_masks = v_masks.to(device).float()
                v_pol_w = v_pol_w.to(device)
                if loss_setup.ranking_loss_weight > 0.0:
                    v_rank_ids  = v_rank_ids.to(device)
                    v_rank_q    = v_rank_q.to(device)
                    v_rank_mask = v_rank_mask.to(device)
                _vout = model(v_planes, v_states)
                _vheads = named_outputs(model, _vout)
                v_pred_p, v_pred_v, v_pred_points = _vheads["policy"], _vheads["value"], _vheads["points"]
                (_v_pred_points_logits, v_pred_value_wdl_logits,
                 v_pred_opp_points) = _unpack_optional_outputs(model, _vout)
                # Task #35b: rein DESKRIPTIVE Val-Metrik (paarweise
                # Ranking-Accuracy, STATUS.md-Vorgabe) -- NICHT Teil von
                # val_combined/der Checkpoint-Auswahl. Gewichtete Summe
                # ueber alle Val-Batches (Anzahl gueltiger Paare variiert
                # je Batch, ein einfaches Batch-Mittel wuerde kleine
                # Batches ueberbewerten).
                if loss_setup.ranking_loss_weight > 0.0:
                    _, _v_rk_acc, _v_rk_n = _pairwise_ranking_loss(
                        v_pred_p, v_rank_ids, v_rank_q, v_rank_mask)
                    if _v_rk_acc is not None:
                        val_rank_correct_sum += _v_rk_acc * _v_rk_n
                        val_rank_n += _v_rk_n
                v_masked_logits = v_pred_p + (v_masks - 1) * 1e9
                v_log_probs = F.log_softmax(v_masked_logits, dim=1)
                v_per_sample_ce = -torch.sum(v_targets_p * v_log_probs, dim=1)
                v_rw = (v_rounds.to(device) != 5).float() if loss_setup.exclude_round5 else None
                v_w = v_pol_w if v_rw is None else v_pol_w * v_rw
                v_p_loss = (v_per_sample_ce * v_w).sum() / v_w.sum().clamp(min=1e-6)
                # par.5d: wie im Trainingsdurchgang -- Wertgewicht NACH dem
                # Policy-Gewicht in `v_rw` falten (nur Wert-artige Verluste).
                if v_value_w is not None:
                    _v_vw = v_value_w.to(device).float().view(-1)
                    v_rw = _v_vw if v_rw is None else v_rw * _v_vw
                # Task #12, WICHTIG: der VALIDIERUNGS-Punkteverlust bleibt
                # auch bei aktivem Verteilungs-Kopf MSE auf dem
                # ERWARTUNGSWERT -- absichtlich NICHT die Kreuzentropie des
                # Trainings. Grund: `val_combined` ist zugleich die
                # Auswahlmetrik fuer den besten Checkpoint. Waere sie in den
                # beiden A/B-Armen eine andere GROESSE, waeren die Arme nicht
                # vergleichbar -- genau der Fehler, der am 2026-07-28 beim
                # lr1e5-Arm beinahe zur falschen Entscheidung gefuehrt haette
                # (siehe STATUS.md "Seed-Sweep", Abschnitt val_combined).
                # Task #34: der VALIDIERUNGS-Value-Verlust folgt (anders
                # als der Punkte-Verlust oben) bewusst DEMSELBEN Loss wie
                # das Training des jeweiligen Arms (MSE fuer 'tanh', BCE
                # fuer 'wdl') -- die STATUS.md-Vorgabe akzeptiert
                # ausdruecklich, dass `val_combined` dadurch zwischen den
                # Armen NICHT vergleichbar ist (nur armintern zur
                # Checkpoint-Auswahl, siehe Kommentar an der v_loss-Stelle
                # oben im Trainingsblock). Der arm-uebergreifend
                # vergleichbare Wert ist der Brier-Score weiter unten.
                if loss_setup.margin_dist is not None:
                    # Ast M: Val-Verlust = derselbe Verlust wie im Training.
                    _mk_min, _mk_max, _m_resid = loss_setup.margin_dist
                    # g2-b47: Glockenbreite je Zeile aus der Val-Runde, wie im Training.
                    _v_form_sigma = _margin_form_sigma_rows(loss_setup, v_rounds, device)
                    _v_form_teacher = _margin_form_teacher_rows(loss_setup, v_teacher_ref, device)
                    v_v_loss, _ = margin_dist_loss(_vheads["margin_logits"], v_margin_eff,
                                                   v_margin_now, v_wdl_outcome, _mk_min, _mk_max,
                                                   _m_resid, v_rw, side_mix=v_margin_mix,
                                                   form_sigma=_v_form_sigma,
                                                   form_teacher=_v_form_teacher,
                                                   form_teacher_scope=loss_setup.margin_form_teacher_scope)
                    # A1/A2 (par.4k): Bloecke je Runde, rein deskriptiv (nicht Teil von
                    # val_combined): Val-Verlust wie im Training und Brier des Blocks
                    # gegen den Hauptausgang derselben Runde. Brier-Maske wie
                    # `epoch_val_brier` (wdl_outcome >= 0, ohne Wertgewicht), Blattwert
                    # nach `margin_leaf_mode` wie `value`.
                    if loss_setup.margin_round_blocks != "none":
                        _rb_l, _rb_w = margin_round_block_loss(
                            _vheads["margin_round_logits"], v_margin_eff, v_margin_now,
                            v_wdl_outcome, _mk_min, _mk_max, _m_resid, v_rounds, v_rw,
                            side_mix=v_margin_mix, form_sigma=_v_form_sigma,
                            form_teacher=_v_form_teacher,
                            form_teacher_scope=loss_setup.margin_form_teacher_scope)
                        rb_val_loss_sum += (_rb_l * _rb_w).double().cpu()
                        rb_val_w += _rb_w.double().cpu()
                        _bp, _be = model.margin_round_values(_vheads["margin_round_logits"],
                                                             v_states)
                        _leaf_p = int(model.margin_leaf_mode) == 0
                        _bv = _bp if _leaf_p else _be                              # [B, 4]
                        # Hauptausgang: in A1 unter *_main (value_p/value_eu lesen dort
                        # die Bloecke), in A2 unter value_p/value_eu selbst.
                        _key = "value_p" if _leaf_p else "value_eu"
                        _mv = _vheads.get(_key + "_main", _vheads[_key])
                        _out = v_wdl_outcome.view(-1)
                        _okm = (_out >= 0.0)
                        _rr = v_rounds.to(device).view(-1).long()
                        for _i in range(_bv.shape[1]):
                            _sel = _okm & (_rr == _i + 1)
                            if bool(_sel.any()):
                                _y = _out[_sel].clamp(min=0.0)
                                rb_brier_block[_i] += float(((_bv[_sel, _i] - _y) ** 2).double().sum())
                                rb_brier_main[_i] += float(((_mv.view(-1)[_sel] - _y) ** 2).double().sum())
                                rb_brier_n[_i] += int(_sel.sum())
                elif v_pred_value_wdl_logits is not None:
                    v_logit_diff = v_pred_value_wdl_logits[:, 1] - v_pred_value_wdl_logits[:, 0]
                    v_wdl_target = v_targets_v_wdl.view(-1)
                    # `--wdl-hard-only`: Val-Loss konsistent zum Trainings-
                    # Ziel auf dem rohen Ausgang (Maskierung wie im
                    # Trainingsblock; der Brier unten bleibt unveraendert,
                    # er nutzt ohnehin schon `wdl_outcome`).
                    if loss_setup.wdl_bootstrap_destretch:
                        # Erosions-Arm B: Val-Ziel identisch zum
                        # Trainingsziel transformieren (sonst misst der
                        # Val-Loss ein anderes Ziel als trainiert wird).
                        v_wdl_target = _destretch_wdl_target(
                            v_wdl_target, v_wdl_outcome.view(-1),
                            loss_setup.destretch_a, loss_setup.destretch_b)
                    if loss_setup.wdl_hard_only:
                        v_raw = v_wdl_outcome.view(-1)
                        v_mask = (v_raw >= 0.0).float()
                        # Audit-F3: Val-Zweig muss `v_rw` genauso
                        # respektieren wie der Trainingszweig -- sonst
                        # enthaelt val_combined (Auswahlmetrik!) bei
                        # `--exclude-round5` andere Samples als der Loss.
                        if v_rw is not None:
                            v_mask = v_mask * v_rw.view(-1)
                        v_hard_t = v_raw.clamp(min=0.0)
                        if loss_setup.wdl_label_smooth > 0.0:
                            v_hard_t = v_hard_t * (1.0 - loss_setup.wdl_label_smooth) + 0.5 * loss_setup.wdl_label_smooth
                        v_bce_h = F.binary_cross_entropy_with_logits(
                            v_logit_diff, v_hard_t, reduction="none") * v_mask
                        v_v_loss = v_bce_h.sum() / v_mask.sum().clamp(min=1e-6)
                    elif v_rw is None:
                        v_v_loss = F.binary_cross_entropy_with_logits(v_logit_diff, v_wdl_target)
                    else:
                        v_rw2 = v_rw.view(-1, 1)
                        v_den = v_rw2.sum().clamp(min=1e-6)
                        v_bce = F.binary_cross_entropy_with_logits(v_logit_diff, v_wdl_target, reduction="none")
                        v_v_loss = (v_bce.view(-1, 1) * v_rw2).sum() / v_den
                    # E2-Arm: Val-Verlust der Margen-Schwellen, gewichtet ueber
                    # die gueltigen Zustaende gemittelt (rein deskriptiv).
                    if loss_setup.margin_log_scale is not None:
                        _vm_loss, _vm_w = margin_threshold_loss(
                            v_logit_diff, v_wdl_outcome, v_final_margin.to(device),
                            v_rounds.to(device), loss_setup.margin_log_scale, v_rw)
                        val_margin_loss_sum += _vm_loss.item() * _vm_w
                        val_margin_w += _vm_w
                elif v_rw is None:
                    v_v_loss = loss_setup.mse_loss(v_pred_v, v_targets_v)
                else:
                    v_rw2 = v_rw.view(-1, 1)
                    v_den = v_rw2.sum().clamp(min=1e-6)
                    v_v_loss = (((v_pred_v - v_targets_v) ** 2) * v_rw2).sum() / v_den
                if v_rw is None:
                    v_points_loss = loss_setup.mse_loss(v_pred_points, v_targets_points)
                else:
                    v_rw2 = v_rw.view(-1, 1)
                    v_den = v_rw2.sum().clamp(min=1e-6)
                    v_points_loss = (((v_pred_points - v_targets_points) ** 2) * v_rw2).sum() / v_den
                val_ploss_sum += v_p_loss.item()
                val_vloss_sum += v_v_loss.item()
                val_pointsloss_sum += v_points_loss.item()
                val_batches += 1

                # Task #34: R² auf der ARM-EIGENEN Groesse -- 'tanh'
                # bleibt byte-identisch (targets_v/pred_v, [-1,1]-Marge),
                # 'wdl' vergleicht auf der [0,1]-Wahrscheinlichkeitsskala
                # (P(Sieg) = (v_pred_v+1)/2 gegen targets_v_wdl) -- dieselben
                # Groessen wie der Loss oben, daher intern konsistent, aber
                # NICHT direkt mit dem 'tanh'-R² vergleichbar (andere
                # Zielgroesse).
                if v_pred_value_wdl_logits is not None or loss_setup.margin_dist is not None:
                    v_p_win = (v_pred_v + 1.0) * 0.5
                    v_sum += v_targets_v_wdl.sum().item()
                    v_sumsq += (v_targets_v_wdl ** 2).sum().item()
                    v_sqerr_sum += ((v_targets_v_wdl - v_p_win) ** 2).sum().item()
                    n_v += v_targets_v_wdl.numel()
                else:
                    v_sum += v_targets_v.sum().item()
                    v_sumsq += (v_targets_v ** 2).sum().item()
                    v_sqerr_sum += ((v_targets_v - v_pred_v) ** 2).sum().item()
                    n_v += v_targets_v.numel()

                # Task #34 (STATUS.md "gib pro Epoche eine Value-
                # KALIBRIERUNGSKENNZAHL aus, die zwischen Armen
                # vergleichbar ist"): Brier-Score von P(Sieg)=(pred_v+1)/2
                # gegen den ROHEN, UNGEBLENDETEN tatsaechlichen Ausgang
                # (`wdl_outcome`, -1 = unbekannt/maskiert) -- UNABHAENGIG
                # vom Arm, weil `pred_v` in BEIDEN Armen auf derselben
                # [-1,1]-Position/Skala liegt (siehe forward()-Kommentar in
                # neural_net.py). Anders als `targets_v`/`targets_v_wdl`
                # (beide TD-geblendet) ist `wdl_outcome` NICHT geblendet --
                # genau deshalb ist dieser Wert arm-uebergreifend
                # vergleichbar, waehrend val_vloss/value_r2 es nicht sind.
                brier_p_win = (v_pred_v + 1.0) * 0.5
                brier_mask = (v_wdl_outcome >= 0.0).float()
                brier_n_batch = brier_mask.sum().item()
                if brier_n_batch > 0:
                    brier_sqerr_sum += (((brier_p_win - v_wdl_outcome.clamp(min=0.0)) ** 2)
                                        * brier_mask).sum().item()
                    n_brier += brier_n_batch

                pts_sum += v_targets_points.sum().item()
                pts_sumsq += (v_targets_points ** 2).sum().item()
                pts_sqerr_sum += ((v_targets_points - v_pred_points) ** 2).sum().item()
                n_pts += v_targets_points.numel()

                # Task #28: Val-MSE + R² NUR ueber die tatsaechlich
                # gemaskten (opp_mask==1) Samples -- analog zum
                # Ownership-Loss-Muster, NICHT die volle Val-Menge (sonst
                # verwaesserte ein Alt-Cache-Anteil ohne das Feld die
                # Kennzahl mit erfundenen Nullen).
                if v_pred_opp_points is not None:
                    opp_m = v_opp_mask.view(-1, 1)
                    opp_n_batch = opp_m.sum().item()
                    if opp_n_batch > 0:
                        opp_batch_loss = (((v_targets_opp_points - v_pred_opp_points) ** 2)
                                          * opp_m).sum() / opp_m.sum().clamp(min=1e-6)
                        val_opp_pointsloss_sum += opp_batch_loss.item()
                        val_opp_batches += 1
                        opp_sum += (v_targets_opp_points * opp_m).sum().item()
                        opp_sumsq += ((v_targets_opp_points ** 2) * opp_m).sum().item()
                        opp_sqerr_sum += (((v_targets_opp_points - v_pred_opp_points) ** 2)
                                          * opp_m).sum().item()
                        n_opp += opp_n_batch
        model.train()
        epoch_val_ploss = val_ploss_sum / max(val_batches, 1)
        epoch_val_vloss = val_vloss_sum / max(val_batches, 1)
        epoch_val_pointsloss = val_pointsloss_sum / max(val_batches, 1)
        epoch_val_opp_pointsloss = (val_opp_pointsloss_sum / val_opp_batches
                                    if val_opp_batches > 0 else None)
        # Task #35b: gewichtetes Mittel ueber alle Val-Batches -- None
        # (statt einer erfundenen 0.0), wenn kein einziges gueltiges Paar
        # im Val-Split lag (Gewicht 0.0/Alt-Cache-Split ohne Geschwister-
        # Set). Rein deskriptiv, geht NICHT in val_combined ein.
        epoch_val_ranking_acc = (val_rank_correct_sum / val_rank_n
                                 if val_rank_n > 0 else None)
        # E2-Arm: None (statt einer erfundenen 0.0), wenn der Knopf aus ist oder
        # kein gueltiger Zustand im Val-Split lag.
        epoch_val_margin_loss = (val_margin_loss_sum / val_margin_w
                                 if val_margin_w > 0 else None)

        def _r2(sum_y, sumsq_y, sqerr, n):
            if n == 0:
                return None
            ss_tot = sumsq_y - (sum_y ** 2) / n
            if ss_tot <= 1e-9:  # entartet: Val-Targets praktisch konstant
                return None
            return 1.0 - sqerr / ss_tot

        epoch_val_value_r2 = _r2(v_sum, v_sumsq, v_sqerr_sum, n_v)
        epoch_val_points_r2 = _r2(pts_sum, pts_sumsq, pts_sqerr_sum, n_pts)
        epoch_val_opp_points_r2 = _r2(opp_sum, opp_sumsq, opp_sqerr_sum, n_opp)
        epoch_val_brier = brier_sqerr_sum / n_brier if n_brier > 0 else None
        if loss_setup.margin_round_blocks != "none":
            # Je Block r = Runde r: n = Zeilen der Runde mit wdl_outcome >= 0, Einheit
            # mittlerer quadratischer Fehler je Zustand; None ohne Zeile.
            epoch_val_round_blocks = {
                "rounds": [i + 1 for i in range(_nb)],
                "brier_block": [rb_brier_block[i] / rb_brier_n[i] if rb_brier_n[i] else None
                                for i in range(_nb)],
                "brier_main": [rb_brier_main[i] / rb_brier_n[i] if rb_brier_n[i] else None
                               for i in range(_nb)],
                "n_brier": list(rb_brier_n),
                "val_loss_block": [float(rb_val_loss_sum[i] / rb_val_w[i]) if rb_val_w[i] > 0
                                   else None for i in range(_nb)],
            }

    return {"epoch_val_round_blocks": epoch_val_round_blocks,"epoch_val_ploss": epoch_val_ploss, "epoch_val_vloss": epoch_val_vloss, "epoch_val_pointsloss": epoch_val_pointsloss, "epoch_val_value_r2": epoch_val_value_r2, "epoch_val_points_r2": epoch_val_points_r2, "epoch_val_opp_pointsloss": epoch_val_opp_pointsloss, "epoch_val_opp_points_r2": epoch_val_opp_points_r2, "epoch_val_ranking_acc": epoch_val_ranking_acc, "epoch_val_brier": epoch_val_brier, "epoch_val_margin_loss": epoch_val_margin_loss}


def check_round_fields(dataset, val_dataset=None):
    """par.4k A1/A2: Block r lernt aus Zeilen mit `rounds` == r; in A1 waehlt der Graph den
    Block ueber die Runde im Flachvektor (`config.FLAT_ROUND_INDEX`). Beide muessen
    uebereinstimmen, und es darf keine Zeile ausserhalb 1..5 geben (sie fiele still aus
    jedem Block heraus). Abbruch mit Meldung, sonst None."""
    for ds_name, ds in (("Trainingssatz", dataset), ("Val-Satz", val_dataset)):
        if ds is None:
            continue
        r_all = ds.rounds.view(-1).long()
        if bool(((r_all < 1) | (r_all > 5)).any()):
            sys.exit(f"❌ --margin-round-blocks: Runden ausserhalb 1..5 im {ds_name}.")
        r_flat = torch.round(ds.states[:, FLAT_ROUND_INDEX].float() * FLAT_ROUND_SCALE).long()
        n_bad = int((r_flat != r_all).sum())
        if n_bad:
            sys.exit(f"❌ --margin-round-blocks: Runde im Flachvektor != Feld rounds in {n_bad:,} "
                     f"Zeilen ({ds_name}; config.FLAT_ROUND_INDEX pruefen).")


def parse_lambda_by_round(spec):
    """`--value-target-lambda-by-round` lesen: None bleibt None, sonst fuenf Werte
    R1..R5 in [0,1] (kommagetrennter Text oder Liste). Harter Abbruch bei Fehlern."""
    if spec is None:
        return None
    parts = spec.split(",") if isinstance(spec, str) else list(spec)
    try:
        lams = [float(x) for x in parts]
    except (TypeError, ValueError):
        sys.exit(f"❌ --value-target-lambda-by-round {spec!r}: keine Zahlenliste -- Abbruch.")
    if len(lams) != 5 or not all(0.0 <= x <= 1.0 for x in lams):
        sys.exit(f"❌ --value-target-lambda-by-round {spec!r}: verlangt genau 5 Werte (R1..R5) "
                 f"in [0,1] -- Abbruch.")
    return lams


def resume_path(version_name: str) -> Path:
    """Pfad des Zwischenstands je Epoche (`models/alphazero_<name>_resume.pth`).

    Anlass 2026-09-05: das Training v24-b03 starb durch einen Neustart der
    Maschine in Epoche 12 von 12, Batch 18.000 von 20.827 -- rund 3 h 40 min
    GPU ohne eine einzige gespeicherte Gewichtsdatei, weil train.py bis dahin
    NUR am Ende speicherte (`torch.save` im Abschnitt 6). Seither schreibt
    jede Epoche ihren vollstaendigen Stand hierher; `--resume` nimmt dort
    wieder auf. Die Datei ist ein TRANSIENT: nach erfolgreichem Ende wird sie
    geloescht, ein Lauf gleichen Namens findet sie sonst beim naechsten
    `--resume` und wuerde einen fremden Stand fortsetzen.
    """
    return MODELS_DIR / f"alphazero_{version_name}_resume.pth"


PAUSE_EXIT_CODE = 75   # EX_TEMPFAIL: geordnet pausiert, Fortsetzung mit --resume moeglich


def stop_path(version_name: str) -> Path:
    """Stopp-Datei fuer die Pause auf Zuruf (`models/alphazero_<name>.stop`).

    Anlegen (Inhalt egal), waehrend der Lauf rechnet:
        touch models/alphazero_<name>.stop
    train.py prueft sie nach jeder Epoche, schreibt den Zwischenstand, loescht
    die Stopp-Datei und endet mit PAUSE_EXIT_CODE. Fortsetzung: derselbe Befehl
    plus --resume. Anders als ein Kill kostet die Pause keine Teil-Epoche.
    """
    return MODELS_DIR / f"alphazero_{version_name}.stop"


def save_resume_state(path: Path, state: dict) -> float:
    """Schreibt den Zwischenstand ATOMAR (tmp + os.replace).

    Ein Absturz waehrend des Schreibens darf den vorherigen Stand nicht
    zerstoeren -- genau dann braucht man ihn. Gibt die Schreibdauer zurueck.
    """
    t0 = time.time()
    tmp = path.with_suffix(".pth.tmp")
    torch.save(state, str(tmp))
    os.replace(str(tmp), str(path))
    return time.time() - t0


def save_checkpoint_atomic(obj, path: Path) -> None:
    """Ergebnis-Checkpoint ATOMAR schreiben (tmp + os.replace), Muster `save_resume_state`.

    Code-Review 2026-09-26 #23: die Endstaende (final, `_best`, `_brierbest`)
    wurden direkt geschrieben; ein Abbruch mitten im `torch.save` liess eine
    halbe Datei unter dem Ergebnisnamen liegen. Der temporaere Name liegt im
    selben Ordner, weil `os.replace` nur innerhalb eines Dateisystems atomar ist.
    """
    tmp = path.with_suffix(".pth.tmp")
    torch.save(obj, str(tmp))
    os.replace(str(tmp), str(path))


def widen_flat_input_weight(old_weight, new_width: int):
    """Erste Flach-Schicht beim Warmstart verbreitern: neue Eingangsspalten mit NULL, an der Stelle, an der der
    neue Block im Vektor steht. Gibt (Gewicht, erste neue Spalte) zurueck.

    Der Block der offenen Rundenabrechnung (`margin_booked_features`, 2 Werte) steht IMMER ganz hinten, hinter
    E4 und Chip-Gedaechtnis (Reihenfolge der Python-Bauer und von `pending_stage::flat_blocks`). Tragen alte und
    neue Breite diesen Block (890 -> 920 bei g2-b14), kommen die neuen Spalten VOR ihn; sonst haengten die
    Buchungs-Gewichte an den ersten zwei Chip-Werten und die Buchung bekaeme Null (Fund 2026-12-03 beim Paket
    fuer die zweite Maschine). Ohne Buchungs-Block bleibt das Anhaengen am Ende (Bestand)."""
    from margin_booked_features import MARGIN_BOOKED_VALUES, width_without_margin_booked
    old_width = old_weight.shape[1]
    pad = torch.zeros(old_weight.shape[0], new_width - old_width, dtype=old_weight.dtype, device=old_weight.device)
    old_booked = width_without_margin_booked(old_width) != old_width
    new_booked = width_without_margin_booked(new_width) != new_width
    if old_booked != new_booked:
        raise SystemExit(f"ABBRUCH: Warmstart {old_width} -> {new_width} wechselt den Buchungs-Block "
                         "(MOSAIC_MARGIN_NOW_BOOKED); additive Verbreiterung ist dafuer nicht gebaut")
    if old_booked:
        at = old_width - MARGIN_BOOKED_VALUES
        return torch.cat([old_weight[:, :at], pad, old_weight[:, at:]], dim=1), at
    return torch.cat([old_weight, pad], dim=1), old_width


def widen_policy_head_rows(old_state: dict, new_state: dict) -> list[tuple[str, int, int]]:
    """Letzte Policy-Schicht beim Warmstart verbreitern: fehlende AUSGANGSZEILEN (Gewicht und Bias) mit NULL
    auffuellen, IN PLACE in `old_state`. Gibt je verbreiterter Schicht (Schluessel, alte Breite, neue Breite).

    Bauform aus dem Warmstart von `train` (Weg A / R3 406 -> 414, PREREG_moon_stack_order.md par.12.6), seit
    2026-12-07 als Funktion fuer S1 des Netz-Tilings (415 -> 451, PREREG_entity_net_tiling.md par.4i-b): das Netz
    gibt fuer die neuen Aktionen im ersten Schritt genau 0 aus und bleibt fuer die alten exakt das alte Netz. Nur
    Verbreiterung bei gleicher Eingangsbreite; eine Verengung bleibt unberuehrt und faellt beim Aufrufer in die
    Shape-Mismatch-Liste. Geprueft werden `policy_head.2` (zweilagiger Kopf) und `policy_head.0` (einlagig; beim
    zweilagigen ist .0 die versteckte Schicht mit gleicher Form und bleibt deshalb unberuehrt)."""
    widened = []
    for k in ("policy_head.2.weight", "policy_head.0.weight"):
        if k not in old_state or k not in new_state:
            continue
        o, n = old_state[k], new_state[k]
        if not (o.dim() == 2 and n.dim() == 2 and o.shape[1] == n.shape[1] and o.shape[0] < n.shape[0]):
            continue
        pad = torch.zeros(n.shape[0] - o.shape[0], o.shape[1], dtype=o.dtype, device=o.device)
        old_state[k] = torch.cat([o, pad], dim=0)
        bk = k.replace(".weight", ".bias")
        if bk in old_state and bk in new_state:
            ob, nb = old_state[bk], new_state[bk]
            if ob.dim() == 1 and nb.dim() == 1 and ob.shape[0] < nb.shape[0]:
                old_state[bk] = torch.cat(
                    [ob, torch.zeros(nb.shape[0] - ob.shape[0], dtype=ob.dtype, device=ob.device)], dim=0)
        widened.append((k, int(o.shape[0]), int(n.shape[0])))
    return widened


def input_rescale_load_error(ckpt: dict, input_rescale_v1: bool) -> str | None:
    """g2-b13 Weg B, Warmstart-Regel (--load), Koordinator-Entscheid beim Einspielen
    2026-12-03. None = erlaubt, sonst die Meldung fuer den Abbruch.

    * gleiche Fassung: erlaubt;
    * none -> v1: ERLAUBT (gewollt: Warmstart von g1-b58 in das v1-Netz). Nur der
      Marker-Buffer kommt neu, die Gewichte bleiben; das Netz sieht ab dem ersten
      Schritt die skalierten Eingaenge. Das Laden mit strict=False toleriert den
      fehlenden Marker.
    * v1 -> none: ABBRUCH, die Gewichte sind auf skalierte Eingaenge gelernt und
      bekaemen im Bestandsnetz die rohen.
    * Feld und Marker des Checkpoints widersprechen sich: ABBRUCH."""
    try:
        src = input_rescale_from_checkpoint(ckpt)
    except ValueError as e:
        return str(e)
    if src == INPUT_RESCALE_V1 and not input_rescale_v1:
        return ("input_rescale='v1'-Checkpoint, das neue Netz ohne --input-rescale-v1 waere 'none' -- "
                "Warmstart v1 -> none nicht vorgesehen (Gewichte auf skalierte Eingaenge gelernt). Abbruch.")
    return None


def input_rescale_resume_error(resume_state: dict, input_rescale_v1: bool) -> str | None:
    """g2-b13 Weg B: --resume nur in DERSELBEN Eingangsfassung (anders als --load, wo
    none -> v1 erlaubt ist). Quelle ist der Marker im gespeicherten state_dict; ein
    vorhandenes Feld "input_rescale" muss dazu passen. None = erlaubt."""
    saved = (INPUT_RESCALE_V1 if INPUT_RESCALE_MARKER_KEY in resume_state["model_state"]
             else INPUT_RESCALE_NONE)
    field = resume_state.get("input_rescale", saved)
    if field != saved:
        return (f"Zwischenstand widerspruechlich (Feld input_rescale={field!r}, "
                f"state_dict {saved!r}). Abbruch.")
    now = INPUT_RESCALE_V1 if input_rescale_v1 else INPUT_RESCALE_NONE
    if saved != now:
        return (f"Zwischenstand hat input_rescale={saved!r}, dieser Lauf {now!r} (--input-rescale-v1 "
                f"{'gesetzt' if input_rescale_v1 else 'fehlt'}). Fortsetzen nur in derselben "
                f"Fassung -- Abbruch.")
    return None


def load_resume_state(path: Path) -> dict:
    """Laedt den Zwischenstand; harter Abbruch, wenn er fehlt (kein stiller
    Neustart von vorn -- Muster des --load-Waechters)."""
    if not path.exists():
        sys.exit(f"❌ --resume: kein Zwischenstand unter {path} -- Abbruch. "
                 f"Ohne --resume startet der Lauf von vorn.")
    state = torch.load(str(path), map_location="cpu", weights_only=False)
    fp = state.get("fingerprint", {})
    print(f"🔁 Zwischenstand gefunden: {path.name} -- Epoche {state['epochs_done']} von "
          f"{fp.get('epochs', '?')} abgeschlossen, gespeichert {state.get('saved_at', '?')}, "
          f"Lauf-Zeitstempel {state.get('run_timestamp', '?')}")
    return state


def check_resume_fingerprint(saved: dict, current: dict) -> None:
    """Der Zwischenstand passt nur zu DEMSELBEN Rezept: gleiche Daten, gleiche
    Knoepfe, gleiche Netzform. Jede Abweichung ist ein harter Abbruch mit
    beiden Werten im Text (Lauf-Manifest-gegen-Referenz-Regel)."""
    diffs = [(k, saved.get(k), current.get(k))
             for k in sorted(set(saved) | set(current)) if saved.get(k) != current.get(k)]
    if diffs:
        lines = "\n".join(f"   {k}: Zwischenstand={a!r}  jetzt={b!r}" for k, a, b in diffs)
        sys.exit(f"❌ --resume: Rezept passt nicht zum Zwischenstand -- Abbruch.\n{lines}")


def train(version_name, load_version=None, input_epoch=None, hidden_size=None, early_stop=True,
          select_by_brier=False, wdl_hard_only=False,
          wdl_label_smooth=0.0, wdl_bootstrap_destretch=False,
          destretch_a=0.0051, destretch_b=1.9269,
          show_plot=True, val_frac=0.1, train_file_limit=None, lr=None, lr_schedule="none",
          lr_t_max=None,
          exclude_round5=False, seed=None, snapshot=True,
          value_weight=None, points_weight=None, value_target_variant="default",
          points_dist_bins=None, reinit_points_head=False, encoder="2d",
          value_target_lambda=1.0, opp_points_head=False, value_head="tanh",
          ranking_loss_weight=0.0, moon_head=False, value_target_lambda_by_round=None,
          save_epoch_models=False,
          head_warmstart=True, extra_data_dir=None,
          cache_file=None, moon_loss_weight=1.0,
          moon_target_source="label",
          file_list=None, surprise_alpha=0.0, surprise_confidence_min=0.0,
          policy_certainty_measure=None, policy_certainty_alpha=None,
          resume=False, epoch_checkpoint=True, fast_loader=False,
          overwrite_model=False, recipe_info=None,
          margin_thresholds=False, margin_threshold_weight=1.0,
          margin_target="rest", margin_leaf_mode="p", margin_value_subsample_q=1.0,
          margin_value_subsample_q_by_round=None, loss_weighting="fixed",
          margin_round_blocks="none",
          weight_average="none", weight_average_decay=0.75,
          weight_average_from_epoch=2, weight_average_select="final",
          entity_d_model=48, entity_layers=2, entity_heads=4,
          loader_threads=None, prefetch_batches=0, input_rescale_v1=False,
          margin_value_subsample_unit="row", policy_weight=1.0, opp_points_weight=None,
          entity_architecture="joint", towers_phase=None, towers_value_width=None,
          towers_value_init="copy", towers_value_head_hidden=None,
          margin_form_sigma=None, margin_form_sigma_by_round=None,
          first_epoch_snapshots=None, towers_value_base_grad_scale=None,
          towers_freeze_value_tower=False, towers_value_block=False,
          towers_value_head_param=None, margin_form_teacher=None,
          margin_form_teacher_mu=None, margin_form_teacher_source="same",
          margin_form_teacher_output="main", margin_form_teacher_scope="form",
          towers_value_base_lr_scale=None, epoch_snapshots=None,
          lr_schedule_start_epoch=0, weight_decay=0.0, margin_form_search_mu=None,
          value_head_param=None):
    # Lader-Knoepfe (2026-12-03): None/0 = Bestand. Harte Pruefung VOR dem Datenaufbau.
    if loader_threads is not None and (not isinstance(loader_threads, int) or loader_threads < 1):
        sys.exit(f"❌ --loader-threads {loader_threads!r}: ganze Zahl >= 1 erwartet.")
    if not isinstance(prefetch_batches, int) or prefetch_batches < 0:
        sys.exit(f"❌ --prefetch-batches {prefetch_batches!r}: ganze Zahl >= 0 erwartet.")
    # Entity-Netz (PREREG_entity_attention_architecture.md, Arm `fs_entity`): gleiche Eingaenge
    # wie das 2D-Netz (planes + flat), darum laeuft ab hier jeder Daten-, Cache- und
    # Batch-Pfad als "2d". `model_encoder` haelt fest, welche Klasse gebaut und im Checkpoint
    # vermerkt wird.
    model_encoder = encoder
    if encoder == "entity":
        encoder = "2d"
    # Zwischenstand je Epoche / Wiederaufnahme (siehe resume_path()). Der
    # Zwischenstand wird VOR dem teuren Daten-Laden gelesen: fehlt er, soll
    # der Abbruch sofort kommen, nicht nach 100 s Datenaufbau.
    _resume_file = resume_path(version_name)
    _resume = load_resume_state(_resume_file) if resume else None
    # Stopp-Datei fuer die Pause auf Zuruf (siehe stop_path()). Liegt sie
    # schon beim Start, ist das entweder ein Rest oder ein Missverstaendnis --
    # in beiden Faellen harter Abbruch statt einer stillen Pause nach Epoche 1.
    _stop_file = stop_path(version_name)
    if _stop_file.exists():
        sys.exit(f"❌ Stopp-Datei {_stop_file} liegt schon vor dem Start -- entfernen und neu "
                 f"starten (sie wuerde den Lauf sonst nach der ersten Epoche pausieren).")
    # Code-Review 2026-09-26 #23: die Ergebnis-Checkpoints (final, _best,
    # _brierbest; Abschnitt 6 unten) wurden ohne Existenz-Waechter
    # ueberschrieben -- ein zweiter Lauf unter demselben --name ersetzte still
    # ein gemessenes Modell, und ein altes `_best` konnte neben einem neuen
    # finalen Stand liegen bleiben (der neue Lauf schreibt `_best` nur, wenn es
    # vom finalen abweicht). Abbruch VOR dem teuren Datenaufbau, ausser mit
    # --overwrite-model. `--resume` ist ausgenommen: er setzt ABSICHTLICH einen
    # Lauf desselben Namens fort, und ein Segment, das nach dem Speichern (etwa
    # im ONNX-Export) starb, muss den finalen Stand erneut schreiben duerfen.
    # Der Zwischenstand `_resume.pth` ist keine Ergebnisdatei und nicht betroffen.
    if not resume and not overwrite_model:
        _existing = [p for p in (MODELS_DIR / f"alphazero_{version_name}{suffix}.pth"
                                 # `_avg`: gemittelter Stand (--weight-average, PREREG_v35_window.md par.16)
                                 for suffix in ("", "_best", "_brierbest", "_avg")) if p.exists()]
        if _existing:
            sys.exit("❌ Unter --name " + repr(version_name) + " liegen schon Ergebnis-Checkpoints: "
                     + ", ".join(p.name for p in _existing)
                     + " -- Abbruch, damit kein gemessenes Modell still ersetzt wird. Neuen "
                       "Namen waehlen oder ausdruecklich --overwrite-model setzen.")
    # PREREG_v35_window.md par.16: Gewichtsmittelung, ebenfalls VOR dem Datenaufbau.
    validate_weight_average_args(weight_average, weight_average_decay, weight_average_from_epoch,
                                 input_epoch, weight_average_select)
    # Task #34: harte Validierung wie bei --value-target-lambda -- kein
    # stiller Fallback auf einen unbekannten Wert.
    if value_head not in VALUE_HEAD_VARIANTS:
        sys.exit(f"❌ --value-head {value_head!r} unbekannt -- erlaubt: {VALUE_HEAD_VARIANTS}.")
    # λ-Misch-Value-Target-Experiment (Willemsen et al. 2021, "soft-Z"):
    # harte Validierung VOR jedem teuren Daten-Laden -- kein stiller Clamp
    # (siehe train.py --load-Footgun-Historie im Modulkommentar/Memory
    # feedback_num_actions_change_breaks_old_checkpoints: neue Flags muessen
    # hart abbrechen statt still auf unerwartetes Verhalten zurueckzufallen).
    if not (0.0 <= value_target_lambda <= 1.0):
        sys.exit(
            f"❌ --value-target-lambda {value_target_lambda!r} ausserhalb [0,1] -- Abbruch. "
            f"1.0 = Bestandsverhalten (kein Mix), 0.0 = ausschliesslich root_q."
        )
    # lambda je Runde (PREREG_entity_search_generations.md par.4e): fuenf Werte R1..R5,
    # ueberschreibt den Skalar. None = Bestandsverhalten (Skalar-Zweig unveraendert).
    value_target_lambda_by_round = parse_lambda_by_round(value_target_lambda_by_round)
    # PREREG_implementation_review_unprimed.md Befund 2 (Moon-Ziel = No-Op):
    # harte Vorab-Validierung nach demselben Muster wie --value-target-lambda,
    # VOR jedem teuren Daten-Laden. Nach oben offen (ein Aufwerten des Terms
    # ist denkbar), nach unten hart gesperrt -- ein negatives Gewicht wuerde
    # den Policy-Loss ins Unbegrenzte druecken, statt still "nichts zu tun".
    if not (moon_loss_weight >= 0.0):
        sys.exit(
            f"❌ --moon-loss-weight {moon_loss_weight!r} ungueltig -- Abbruch, erlaubt ist >= 0. "
            f"1.0 = Bestandsverhalten, 0.0 = Moon-Term abgeschaltet."
        )
    # E2-Arm (`--margin-thresholds`): harte Vorab-Validierung, VOR jedem teuren
    # Daten-Laden (Muster der Pruefungen darueber).
    #  * Der Term haengt am WDL-Logit; ohne WDL-Kopf gibt es kein z.
    #  * Gewicht > 0: 0 waere "AN ohne Wirkung", also ein stiller Fehlarm.
    #  * Der Cache-Knopf MOSAIC_CACHE_FINAL_MARGIN muss zum Flag passen (setzt
    #    der __main__-Block); sonst traefe der Lauf einen Monolithen ohne Marge
    #    bzw. truege den E2-Schluessel ohne den E2-Verlust.
    if margin_thresholds:
        if value_head != "wdl":
            sys.exit("❌ --margin-thresholds braucht --value-head wdl (der Term haengt am WDL-Logit).")
        if not (margin_threshold_weight > 0.0):
            sys.exit(f"❌ --margin-threshold-weight {margin_threshold_weight!r} ungueltig -- "
                     f"mit --margin-thresholds ist > 0 Pflicht.")
    if bool(margin_thresholds) != _final_margin_key():
        sys.exit("❌ --margin-thresholds und MOSAIC_CACHE_FINAL_MARGIN passen nicht zusammen "
                 f"(Flag {bool(margin_thresholds)}, Umgebung {_final_margin_key()}). Der "
                 "Cache-Knopf gehoert genau zum E2-Arm: Flag setzen (train.py setzt die "
                 "Variable dann selbst) oder die Variable entfernen.")
    # Ast M (par.4j): Kopf und Cache-Knopf gehoeren zusammen (Muster E2); der
    # Margin-Kopf hat keinen WDL-Logit, also kein E2 daneben. lambda je Runde
    # (--value-target-lambda-by-round) mischt beim Margin-Kopf NUR die Seite der
    # zerlegten Kreuzentropie (M1b, PREREG_entity_value_target.md par.4j); der Skalar
    # --value-target-lambda greift dort nicht.
    if (value_head == "margin") != _margin_dist_key():
        sys.exit("❌ --value-head margin und MOSAIC_CACHE_MARGIN_DIST passen nicht zusammen "
                 f"(Kopf {value_head!r}, Umgebung {_margin_dist_key()}). train.py setzt die "
                 "Variable selbst aus --value-head margin; von aussen gesetzt ohne den Kopf ist "
                 "sie ein Fehler.")
    if value_head != "margin" and float(margin_value_subsample_q) != 1.0:
        # M1c, PREREG_entity_value_target.md par.4j
        sys.exit("❌ --margin-value-subsample-q gilt nur mit --value-head margin.")
    # q je Runde (par.4j, Nutzer 2026-12-01): "R1..R5" als Komma-Liste, schliesst ein skalares q < 1 aus.
    if margin_value_subsample_q_by_round is not None:
        if isinstance(margin_value_subsample_q_by_round, str):
            margin_value_subsample_q_by_round = [float(x) for x in margin_value_subsample_q_by_round.split(",")]
        margin_value_subsample_q_by_round = [float(x) for x in margin_value_subsample_q_by_round]
        if value_head != "margin":
            sys.exit("❌ --margin-value-subsample-q-by-round gilt nur mit --value-head margin.")
        if float(margin_value_subsample_q) != 1.0:
            sys.exit("❌ --margin-value-subsample-q und --margin-value-subsample-q-by-round schliessen sich aus.")
        if len(margin_value_subsample_q_by_round) != 5 or not all(
                0.0 < x <= 1.0 for x in margin_value_subsample_q_by_round):
            sys.exit(f"❌ --margin-value-subsample-q-by-round braucht 5 Werte in (0, 1], nicht "
                     f"{margin_value_subsample_q_by_round!r}.")
    # g2-b47 (PREREG_entity_shared_base_towers.md par.5d): weiches Form-Ziel des Margin-Kopfs.
    # Eine Breite fuer alle Runden ODER fuenf Werte R1..R5 (Punkte, je > 0); nur mit Margin-Kopf
    # und Suchwert-Beimischung, weil das weiche Ziel nur ueber die Zerlegung definiert ist
    # (margin_dist.margin_dist_decomposed_ce). `margin_form_sigma_rounds` ist das Tupel fuer
    # LossSetup; None = hartes Ziel, Bestand bitgleich.
    margin_form_sigma_rounds = None
    if margin_form_sigma is not None and margin_form_sigma_by_round is not None:
        sys.exit("❌ --margin-form-sigma und --margin-form-sigma-by-round schliessen sich aus.")
    if margin_form_sigma is not None or margin_form_sigma_by_round is not None:
        _fs_flag = ("--margin-form-sigma" if margin_form_sigma is not None
                    else "--margin-form-sigma-by-round")
        if value_head != "margin":
            sys.exit(f"❌ {_fs_flag} gilt nur mit --value-head margin.")
        if value_target_lambda_by_round is None:
            sys.exit(f"❌ {_fs_flag} braucht --value-target-lambda-by-round: das weiche Form-Ziel "
                     f"ist nur ueber die zerlegte Kreuzentropie (Suchwert-Beimischung, M1b) definiert.")
        if margin_form_sigma is not None:
            margin_form_sigma = float(margin_form_sigma)
            if not (margin_form_sigma > 0.0 and math.isfinite(margin_form_sigma)):
                sys.exit(f"❌ --margin-form-sigma braucht einen endlichen Wert > 0, nicht "
                         f"{margin_form_sigma!r}.")
            margin_form_sigma_rounds = (margin_form_sigma,) * 5
        else:
            try:
                if isinstance(margin_form_sigma_by_round, str):
                    margin_form_sigma_by_round = [float(x) for x in margin_form_sigma_by_round.split(",")]
                margin_form_sigma_by_round = [float(x) for x in margin_form_sigma_by_round]
            except (TypeError, ValueError):
                sys.exit(f"❌ --margin-form-sigma-by-round: Zahlenliste R1..R5 erwartet, nicht "
                         f"{margin_form_sigma_by_round!r}.")
            if len(margin_form_sigma_by_round) != 5 or not all(
                    x > 0.0 and math.isfinite(x) for x in margin_form_sigma_by_round):
                sys.exit(f"❌ --margin-form-sigma-by-round braucht 5 endliche Werte > 0 (R1..R5), "
                         f"nicht {margin_form_sigma_by_round!r}.")
            margin_form_sigma_rounds = tuple(margin_form_sigma_by_round)
    # g2-b49 (PREREG_entity_shared_base_towers.md par.5d): Form-Ziel aus einem festen Lehrer,
    # mu * Form(echtes Ende) + (1 - mu) * Form(Lehrer). Wie g2-b47 nur ueber die Zerlegung
    # definiert; mit g2-b47 nicht kombinierbar (nicht registriert). Pruefung VOR dem Datenaufbau.
    _teacher_err = margin_form_teacher_error(
        margin_form_teacher, margin_form_teacher_mu, margin_form_teacher_source, value_head,
        value_target_lambda_by_round, margin_form_sigma_rounds, margin_form_teacher_output,
        margin_form_teacher_scope)
    if _teacher_err is not None:
        sys.exit(f"❌ {_teacher_err}")
    # g4 T4: Gewichtung nach Zielsicherheit, Pruefung VOR dem Datenaufbau.
    _certainty_err = certainty_config_error(policy_certainty_measure, policy_certainty_alpha)
    if _certainty_err is not None:
        sys.exit(f"❌ {_certainty_err}")
    # g3 Faktor C: Form-Ziel aus der Suche (Glocke), Pruefung VOR dem Datenaufbau.
    from file_cache_key import _root_margin_moments_key
    _search_err = margin_form_search_error(
        margin_form_search_mu, margin_form_teacher, margin_form_sigma_rounds, value_head,
        value_target_lambda_by_round, _root_margin_moments_key())
    if _search_err is not None:
        sys.exit(f"❌ {_search_err}")
    # g3 Faktor E: Weight Decay (0 = Bestand).
    _wd_err = weight_decay_error(weight_decay)
    if _wd_err is not None:
        sys.exit(f"❌ {_wd_err}")
    _teacher_path = None
    _teacher_sha256 = None
    if margin_form_teacher is not None:
        _teacher_path = MODELS_DIR / f"alphazero_{margin_form_teacher}.pth"
        if not _teacher_path.exists():
            sys.exit(f"❌ --margin-form-teacher: Lehrer-Checkpoint fehlt: {_teacher_path.name}")
        from margin_form_teacher import file_sha256 as _file_sha256
        _teacher_sha256 = _file_sha256(_teacher_path)
    # g2-b42 (par.5c): Zwischenstaende innerhalb der ersten Epoche.
    _snap_err = first_epoch_snapshots_error(first_epoch_snapshots)
    if _snap_err is not None:
        sys.exit(f"❌ {_snap_err}")
    if first_epoch_snapshots is not None:
        first_epoch_snapshots = parse_first_epoch_snapshots(first_epoch_snapshots)
        if not resume and not overwrite_model:
            _snap_existing = [n for n in (first_epoch_snapshot_name(version_name, f)
                                          for f in first_epoch_snapshots)
                              if (MODELS_DIR / n).exists()]
            if _snap_existing:
                sys.exit("❌ Zwischenstaende liegen schon vor: " + ", ".join(_snap_existing)
                         + " -- Abbruch, kein Ueberschreiben.")
    # g2-b81 bis g2-b85, Bau (a) (PREREG_entity_g2_window.md par.5b): Zwischenstaende in JEDER
    # Epoche. Vorab-Pruefung ueber alle Epochen, die in DIESEM Segment noch laufen
    # (epoch_snapshot_epochs): ohne --resume alle 1..epochs; nach --resume nur die ab
    # epochs_done + 1 -- die Staende fertiger Epochen stammen aus frueheren Segmenten desselben
    # Laufs und bleiben unberuehrt. Anders als beim Bestand prueft auch --resume: die erste
    # wiederholte Epoche kann aus dem abgebrochenen Segment schon Zwischenstaende tragen; die
    # Fortsetzung wuerde sie neu erzeugen, also Abbruch VOR dem Datenaufbau statt mitten im
    # Lauf (Haken unten). Ausweg: Dateien sichten und entfernen oder --overwrite-model.
    _snap_err = epoch_snapshots_error(epoch_snapshots, first_epoch_snapshots)
    if _snap_err is not None:
        sys.exit(f"❌ {_snap_err}")
    if epoch_snapshots is not None:
        epoch_snapshots = parse_first_epoch_snapshots(epoch_snapshots)
        if not overwrite_model:
            _snap_epochs = epoch_snapshot_epochs(
                input_epoch, int(_resume["epochs_done"]) if _resume is not None else 0)
            _snap_existing = [n for n in (epoch_snapshot_name(version_name, e, f)
                                          for e in _snap_epochs for f in epoch_snapshots)
                              if (MODELS_DIR / n).exists()]
            if _snap_existing:
                sys.exit("❌ Zwischenstaende liegen schon vor: " + ", ".join(_snap_existing)
                         + " -- Abbruch, kein Ueberschreiben (--overwrite-model erlaubt es).")
    # g2-b82/g2-b83 Stufe 2, Bau (b) (PREREG_entity_g2_window.md par.5b): versetzter Cosine-Plan.
    _lr_start_err = lr_schedule_start_epoch_error(lr_schedule_start_epoch, lr_schedule, lr_t_max,
                                                  input_epoch, resume)
    if _lr_start_err is not None:
        sys.exit(f"❌ {_lr_start_err}")
    # g2-b31 (PREREG_entity_g2_window.md, "Wert-Unterstichprobe auf Partie-Ebene"): Einheit der
    # Stichprobe. 'row' = Bestand; 'game' = jede Partie mit allen Zeilen in genau jeder
    # period-ten Epoche, period = 1/q (q muss ein Stammbruch < 1 sein).
    margin_value_subsample_period = None
    if margin_value_subsample_unit not in ("row", "game"):
        sys.exit(f"❌ --margin-value-subsample-unit {margin_value_subsample_unit!r} unbekannt "
                 f"(erlaubt: row, game).")
    if margin_value_subsample_unit == "game":
        if value_head != "margin":
            sys.exit("❌ --margin-value-subsample-unit game gilt nur mit --value-head margin.")
        if margin_value_subsample_q_by_round is not None:
            sys.exit("❌ --margin-value-subsample-unit game und --margin-value-subsample-q-by-round "
                     "schliessen sich aus.")
        _q_game = float(margin_value_subsample_q)
        if not (0.0 < _q_game < 1.0):
            sys.exit(f"❌ --margin-value-subsample-unit game braucht --margin-value-subsample-q in "
                     f"(0, 1), nicht {_q_game!r} (q = 1 waere ein Knopf ohne Wirkung).")
        _inv_q = 1.0 / _q_game
        margin_value_subsample_period = int(round(_inv_q))
        if margin_value_subsample_period < 2 or abs(_inv_q - margin_value_subsample_period) > 1e-9 * _inv_q:
            sys.exit(f"❌ --margin-value-subsample-unit game braucht einen Stammbruch q = 1/k "
                     f"(k ganz, >= 2); 1/q = {_inv_q!r} ist nicht ganzzahlig.")
    # Rollengewichte (g2-b32/g2-b33/g2-b35, PREREG_entity_g2_window.md "Zwei eigens trainierte
    # Tuerme"): Pruefung VOR dem Datenaufbau, auf den wirksamen Handgewichten.
    _rw_err = role_weights_error(
        policy_weight, value_weight if value_weight is not None else VALUE_WEIGHT,
        points_weight if points_weight is not None else POINTS_WEIGHT, opp_points_weight,
        bool(opp_points_head), loss_weighting, ranking_loss_weight,
        towers_phase=(towers_phase if entity_architecture == ENTITY_ARCHITECTURE_TOWERS else None))
    if _rw_err is not None:
        sys.exit(f"❌ {_rw_err}")
    # g2-b35 (PREREG_entity_shared_base_towers.md par.3): Bauform und Phase, VOR dem Datenaufbau.
    _towers_err = towers_config_error(
        entity_architecture, towers_phase, model_encoder, load_version, opp_points_head, moon_head,
        policy_weight, value_weight if value_weight is not None else VALUE_WEIGHT,
        points_weight if points_weight is not None else POINTS_WEIGHT, weight_average,
        towers_value_width=towers_value_width, towers_value_init=towers_value_init,
        opp_points_weight=opp_points_weight, towers_value_head_hidden=towers_value_head_hidden,
        towers_value_base_grad_scale=towers_value_base_grad_scale,
        towers_freeze_value_tower=towers_freeze_value_tower, towers_value_block=towers_value_block,
        towers_value_head_param=towers_value_head_param,
        towers_value_base_lr_scale=towers_value_base_lr_scale)
    if _towers_err is not None:
        sys.exit(f"❌ {_towers_err}")
    if towers_value_head_param is not None and value_head != "margin":
        sys.exit("❌ --towers-value-head-param (g2-b51) gilt nur mit --value-head margin.")
    # g3-b09 (PREREG_entity_g3_window.md par.15): parametrischer Hauptkopf am GEMEINSAMEN Netz.
    if value_head_param is not None:
        if value_head_param not in VALUE_HEAD_PARAM_MODES:
            sys.exit(f"❌ --value-head-param {value_head_param!r} unbekannt "
                     f"(erlaubt: {', '.join(VALUE_HEAD_PARAM_MODES)}).")
        if value_head != "margin":
            sys.exit("❌ --value-head-param gilt nur mit --value-head margin.")
        if entity_architecture == ENTITY_ARCHITECTURE_TOWERS:
            sys.exit("❌ --value-head-param gilt am gemeinsamen Netz; die Tuerme haben "
                     "--towers-value-head-param.")
        if margin_round_blocks == "feed":
            sys.exit("❌ --value-head-param ist mit --margin-round-blocks feed nicht vorgesehen.")
    # Folgearme par.5c-par.5e: nur gesetzte Knoepfe, fuer Manifest, Fingerabdruck und Checkpoint
    # (leer = Bestand; Manifeste, Zwischenstaende und Checkpoints bleiben unveraendert).
    _followup_knobs = {}
    if first_epoch_snapshots is not None:
        _followup_knobs["first_epoch_snapshots"] = list(first_epoch_snapshots)
    if epoch_snapshots is not None:
        _followup_knobs["epoch_snapshots"] = list(epoch_snapshots)
    if lr_schedule_start_epoch:
        _followup_knobs["lr_schedule_start_epoch"] = lr_start_epoch_knob_value(lr_schedule_start_epoch)
    if towers_value_base_grad_scale is not None:
        _followup_knobs["towers_value_base_grad_scale"] = float(towers_value_base_grad_scale)
    if towers_value_base_lr_scale is not None:
        _followup_knobs["towers_value_base_lr_scale"] = float(towers_value_base_lr_scale)
    if towers_freeze_value_tower:
        _followup_knobs["towers_freeze_value_tower"] = True
    if towers_value_block:
        _followup_knobs["towers_value_block"] = True
    if towers_value_head_param is not None:
        _followup_knobs["towers_value_head_param"] = towers_value_head_param
    if value_head_param is not None:
        _followup_knobs["value_head_param"] = value_head_param
    if margin_form_teacher is not None:
        _followup_knobs["margin_form_teacher"] = margin_form_teacher
        _followup_knobs["margin_form_teacher_mu"] = float(margin_form_teacher_mu)
        _followup_knobs["margin_form_teacher_source"] = margin_form_teacher_source
        _followup_knobs["margin_form_teacher_sha256"] = _teacher_sha256
        _followup_knobs["margin_form_teacher_output"] = margin_form_teacher_output
        # par.5b (ENTSCHEID 2026-12-08): nur bei "full", damit Manifest, Fingerabdruck und
        # Checkpoint der Bestandslaeufe mit Lehrer bitgleich bleiben.
        if margin_form_teacher_scope != "form":
            _followup_knobs["margin_form_teacher_scope"] = margin_form_teacher_scope
    # g3 Faktor C und E (PREREG_entity_g3_experiment_plan.md par.3): nur gesetzt im Manifest,
    # Fingerabdruck und Checkpoint (Bestandslaeufe bleiben bitgleich).
    if margin_form_search_mu is not None:
        _followup_knobs["margin_form_search_mu"] = float(margin_form_search_mu)
    if float(weight_decay) > 0.0:
        _followup_knobs["weight_decay"] = float(weight_decay)
    towers =entity_architecture == ENTITY_ARCHITECTURE_TOWERS
    # par.5b: wirksame Breite der Wert-Fusion (ungesetzt = hidden_size wie im Netz-Bau unten).
    from config import HIDDEN_SIZE as _CFG_HIDDEN_SIZE
    _towers_value_width_eff = (int(towers_value_width) if towers_value_width is not None
                               else int(hidden_size if hidden_size is not None else _CFG_HIDDEN_SIZE))
    # par.4k (PREREG_entity_value_target.md): selbstregelnde Verlustgewichte. Je Runde nur
    # mit Margin-Kopf (dort liegt der Wertverlust je Zeile vor); E2 haengt mit festem
    # Faktor am Wertgewicht und bleibt darum beim Bestand.
    if loss_weighting not in LOSS_WEIGHTING_MODES:
        sys.exit(f"❌ --loss-weighting {loss_weighting!r} unbekannt (erlaubt: {LOSS_WEIGHTING_MODES}).")
    if loss_weighting == "uncertainty_heads_rounds" and value_head != "margin":
        sys.exit("❌ --loss-weighting uncertainty_heads_rounds gilt nur mit --value-head margin.")
    if loss_weighting != "fixed" and margin_thresholds:
        sys.exit("❌ --loss-weighting und --margin-thresholds schliessen sich aus.")
    if value_head == "margin":
        if margin_thresholds:
            sys.exit("❌ --value-head margin und --margin-thresholds schliessen sich aus.")
        if not (0.0 < float(margin_value_subsample_q) <= 1.0):
            sys.exit(f"❌ --margin-value-subsample-q {margin_value_subsample_q!r} ausserhalb (0, 1].")
        if margin_target not in ("rest", "end") or margin_leaf_mode not in ("p", "eu"):
            sys.exit(f"❌ --margin-target {margin_target!r} / --margin-leaf-mode "
                     f"{margin_leaf_mode!r} ungueltig.")
    # Feste Arme A1/A2 (PREREG_entity_value_target.md par.4k): Rundenbloecke des Margin-Kopfs.
    # Nur mit Margin-Kopf; nur mit --loss-weighting fixed (eine Aenderung je Arm, "NICHT auf
    # 'selbstregelnd je Runde' gestapelt"; die Bloecke haetten dort kein eigenes s, ihr
    # Gewicht hinge am festen value_weight neben einem gelernten Hauptgewicht -- nicht
    # gebaut und nicht geprueft); Kaltstart (par.4k), bei 'feed' passte der Eingang des
    # Hauptausgangs ohnehin nicht zu einem Checkpoint ohne Bloecke.
    if margin_round_blocks not in MARGIN_ROUND_BLOCK_MODES:
        sys.exit(f"❌ --margin-round-blocks {margin_round_blocks!r} unbekannt (erlaubt: "
                 f"{MARGIN_ROUND_BLOCK_MODES}).")
    if margin_round_blocks != "none":
        if value_head != "margin":
            sys.exit("❌ --margin-round-blocks gilt nur mit --value-head margin.")
        if loss_weighting != "fixed":
            sys.exit("❌ --margin-round-blocks laeuft nur mit --loss-weighting fixed "
                     "(Kombination mit selbstregelnden Gewichten nicht gebaut).")
        if load_version:
            sys.exit("❌ --margin-round-blocks: Warmstart (--load) nicht vorgesehen (nur Kaltstart; "
                     "bei 'feed' passt der Eingang des Hauptausgangs ohnehin nicht).")
    # PREREG_ownership_corpus.md §3.4: additiver Datei-Zugang, hart validiert
    # WIE die anderen CLI-Args oben -- ein Tippfehler im Pfad soll sofort
    # abbrechen, nicht still 0 zusaetzliche Dateien finden.
    if extra_data_dir is not None and not Path(extra_data_dir).is_dir():
        sys.exit(f"❌ --extra-data-dir {extra_data_dir!r} ist kein vorhandenes Verzeichnis -- Abbruch.")
    # Warm-Start-Checkpoint sofort validieren (vor dem teuren Daten-Laden).
    # --load hängt selbst "alphazero_" an; wer versehentlich den vollen
    # Dateinamen übergibt, landet bei alphazero_alphazero_*.pth. Das doppelte
    # Präfix wird erkannt und mit Warnung korrigiert. Fehlt der aufgelöste
    # Checkpoint, bricht das Training hart ab: der frühere stille
    # From-Scratch-Fallback hat im v13-Zyklus 6 Epochen gekostet, weil er nur
    # am zu niedrigen Epoche-1-Val-R² erkennbar war.
    if encoder != "2d":
        sys.exit(f"❌ Unbekannter --encoder '{encoder}' -- erlaubt: '2d', 'entity' "
                 f"(der flache Encoder ist seit K7, 2026-11-30, entfernt).")
    # Diagnose-Instrumentierung (2026-07-31, Arm A/B): einmalig physisches
    # Gesamt-RAM + Commit-Limit der Maschine loggen -- Nenner fuer die
    # RSS/Commit-Log-Interpretation waehrend des Laufs (siehe _mem_info_gb).
    _sys_mem = _system_mem_info_gb()
    if _sys_mem is not None:
        total_phys, avail_phys, total_commit, avail_commit = _sys_mem
        print(f"🖥️  System-RAM: {total_phys:.1f} GB gesamt, {avail_phys:.1f} GB frei beim Start "
              f"| Commit-Limit: {total_commit:.1f} GB, {avail_commit:.1f} GB frei beim Start")
    load_path = None
    if load_version:
        if load_version.startswith("alphazero_"):
            corrected = load_version[len("alphazero_"):]
            if (MODELS_DIR / f"alphazero_{corrected}.pth").exists():
                print(f"⚠️  --load '{load_version}' enthält bereits das Präfix 'alphazero_' — "
                      f"verwende '{corrected}'.")
                load_version = corrected
        load_path = MODELS_DIR / f"alphazero_{load_version}.pth"
        if not load_path.exists():
            sys.exit(
                f"❌ Start-Modell nicht gefunden: {load_path}\n"
                f"   --load erwartet den Versionsnamen OHNE 'alphazero_'-Präfix "
                f"(z.B. --load v12b_lr_best für alphazero_v12b_lr_best.pth).\n"
                f"   Abbruch, um stilles Training von null zu verhindern."
            )
        # Task #11 Phase 2: im 2D-Modus darf NUR von einem 2D-Checkpoint warm
        # gestartet werden -- ein stiller Teil-Load (Flach-Checkpoint hat
        # z.B. kein `conv.*`, aber teils gleich benannte `policy_head.*`/
        # `value_head.*`-Keys, die load_state_dict(strict=False) klaglos
        # uebernehmen wuerde) wuerde den Conv-Zweig zufaellig lassen, OHNE
        # dass das auffiele -- harter Fehler statt stillem Teil-Load.
        _load_ckpt = torch.load(str(load_path), map_location="cpu")
        _load_ckpt_state = _load_ckpt["model_state"]
        # g2-b13 Weg B, Warmstart-Regel (`input_rescale_load_error`): none -> v1 erlaubt,
        # v1 -> none und Widerspruch Feld/Marker brechen ab.
        _err = input_rescale_load_error(_load_ckpt, input_rescale_v1)
        if _err is not None:
            sys.exit(f"❌ --load '{load_version}': {_err}")
        if input_rescale_v1 and input_rescale_from_checkpoint(_load_ckpt) == INPUT_RESCALE_NONE:
            print(f"ℹ️  --input-rescale-v1 mit --load '{load_version}' (input_rescale='none'): "
                  f"Warmstart none -> v1, Gewichte unveraendert, nur der Marker-Buffer kommt neu.")
        # g2-b35: Bauform des Start-Checkpoints. Tuerme -> gemeinsames Netz brach still (Policy-
        # Fusion als Wert-Rumpf geladen), Phase 2 braucht die fertige Basis aus Phase 1.
        try:
            _load_arch = entity_architecture_from_checkpoint(_load_ckpt)
        except ValueError as _e:
            sys.exit(f"❌ --load '{load_version}': {_e}")
        if _load_arch == ENTITY_ARCHITECTURE_TOWERS and not towers:
            sys.exit(f"❌ --load '{load_version}' ist ein Tuerme-Checkpoint (g2-b35), das Netz hier "
                     f"ist gemeinsam (--entity-architecture joint) -- Abbruch statt stillem Teil-Load.")
        if towers and towers_phase == 2 and _load_arch != ENTITY_ARCHITECTURE_TOWERS:
            sys.exit(f"❌ --towers-phase 2: --load '{load_version}' ist kein Tuerme-Checkpoint; Phase 2 "
                     f"setzt auf der fertigen Basis aus Phase 1 auf.")
        # par.5b: Breite der Wert-Fusion im Start-Checkpoint (Tuerme: aus Gewichten und Feld;
        # gemeinsames Netz: Breite der Fusion, die beim Warmstart nach S3 kopiert wuerde) gegen die
        # des Modells. Abweichende Breite verlangt --towers-value-init cold.
        if towers:
            try:
                _load_value_width = (towers_value_width_from_checkpoint(_load_ckpt)
                                     if _load_arch == ENTITY_ARCHITECTURE_TOWERS
                                     else int(_load_ckpt_state["fusion.0.weight"].shape[0]))
            except (ValueError, KeyError) as _e:
                sys.exit(f"❌ --load '{load_version}': Breite der Wert-Fusion nicht lesbar ({_e}).")
            _vi_err = towers_value_init_error(towers_value_init, _load_value_width,
                                              _towers_value_width_eff)
            if _vi_err is not None:
                sys.exit(f"❌ --load '{load_version}': {_vi_err}")
            # g2-b39: in Phase 2 steht der opp_points-Kopf genau dann im Modell, wenn der
            # Phase-1-Stand ihn traegt (Bestand: beide ohne, keine Meldung).
            if towers_phase == 2:
                _opp_err = towers_opp_head_load_error(_load_ckpt_state, opp_points_head)
                if _opp_err is not None:
                    sys.exit(f"❌ --load '{load_version}': {_opp_err}")
        del _load_ckpt
        _load_ckpt_encoder = encoder_from_state_dict(_load_ckpt_state)
        if _load_ckpt_encoder != encoder:
            sys.exit(
                f"❌ --encoder {encoder!r}, aber --load '{load_version}' ist ein "
                f"{_load_ckpt_encoder!r}-Checkpoint. Warm-Start ueber Encoder-Grenzen "
                f"hinweg ist nicht sinnvoll (Architektur passt nicht) -- Abbruch statt "
                f"stillem Teil-Load."
            )
        # Task #34: KEIN harter Abbruch (anders als beim Encoder oben) -- ein
        # Wechsel der Value-Kopf-Variante beim Warm-Start ist bewusst erlaubt
        # (analog zu --reinit-points-head/--points-dist-bins): die bestehende
        # Shape-Mismatch-Skip-Logik weiter unten erkennt `value_head.*`
        # automatisch und laesst NUR diesen Kopf frisch starten, Trunk/Policy/
        # uebrige Koepfe bleiben warm. Nur ein informativer Hinweis vorab.
        _load_ckpt_value_head = value_head_variant_from_state(_load_ckpt_state)
        if _load_ckpt_value_head != value_head:
            print(f"ℹ️  --value-head {value_head!r}, aber --load '{load_version}' ist ein "
                  f"{_load_ckpt_value_head!r}-Checkpoint -- der Value-Kopf startet FRISCH "
                  f"(automatischer Shape-Mismatch-Skip weiter unten), Trunk/Policy/uebrige "
                  f"Koepfe starten warm.")

    # 1. Daten laden (Nutzt jetzt dynamisch den DATA_DIR Pfad)
    # Val-Split auf DATEI-Ebene (nicht Zug-Ebene!): Zuege derselben Partie sind
    # stark korreliert, ein Zug-Split wuerde nahezu identische Zustaende in
    # Training UND Validierung streuen und ein zu gutes Val-R² vortaeuschen.
    # Bewusst PRO TRAININGSLAUF neu gezogen (kein ueber Generationen fixer
    # Val-Satz) -- das Val-Ergebnis soll nur beantworten "ueberfittet DIESES
    # Modell auf sein eigenes aktuelles Fenster", nicht als generations-
    # uebergreifendes Benchmark dienen (das leistet schon die Arena vs.
    # Champion/Heuristik).
    all_files = sorted(glob.glob(str(DATA_DIR / "*.pkl")))
    # MOSAIC_DATA_EXCLUDE (Fenster-Pinning, 2026-08-07): MUSS VOR dem
    # Train/Val-Split greifen -- data/ waechst waehrend laufender
    # Generierungen, und schon die SPLIT-Partition haengt an der
    # Gesamtliste (Vorfall pi_ctrl_s3: frisch gelandete v19wdlann-Dateien
    # verschoben den Seed-Shuffle -> anderer Key, Voll-Neubau,
    # kontaminiertes Fenster). Gleicher Filter wie in neural_net.py.
    import os as _os
    # `re` unbedingt, nicht nur im _excl-Zweig: MOSAIC_VAL_POOL unten braucht es
    # auch ohne gesetztes MOSAIC_DATA_EXCLUDE.
    import re as _re
    _excl = _os.environ.get("MOSAIC_DATA_EXCLUDE")
    if _excl:
        _n0 = len(all_files)
        all_files = [f for f in all_files if not _re.search(_excl, _os.path.basename(f))]
        print(f"🔒 MOSAIC_DATA_EXCLUDE={_excl!r}: {_n0 - len(all_files)} von {_n0} Dateien ausgeschlossen (vor Split).")

    # PREREG_ownership_corpus.md §3.4: additiver Datei-Zugang -- NACH dem
    # MOSAIC_DATA_EXCLUDE-Filter (der ist fuer das waehrend laufender
    # Generierung wachsende Standard-Fenster gedacht, siehe Kommentar oben;
    # ein --extra-data-dir ist ein bewusst hinzugefuegtes, separates Korpus
    # und bleibt davon unberuehrt). Leer/None (Default) -> `all_files`
    # unveraendert, byte-identisch zum Bestand (Task-#28-Muster). NICHT
    # rekursiv, gleiche `*.pkl`-Konvention wie DATA_DIR (§1: Unterordner sind
    # strukturell getrennt, dieses Flag ist genau die vorgesehene Bruecke).
    if extra_data_dir:
        extra_files = sorted(glob.glob(str(Path(extra_data_dir) / "*.pkl")))
        print(f"➕ --extra-data-dir {extra_data_dir!r}: {len(extra_files)} zusaetzliche Datei(en) gefunden.")
        all_files = sorted(all_files + extra_files)

    # REIHENFOLGE (2026-08-31 verschoben): der --file-list-Filter laeuft NACH
    # dem --extra-data-dir-Zusammenzug. Grund: die Relabel-Kopie des Sockels
    # liegt in einem Unterordner, und ein Fenster muss sie adressieren koennen,
    # ohne dass die Dateien in data/ liegen. Vorher stand der Block direkt
    # hinter dem data/-Glob und haette solche Eintraege als "fehlt" abgelehnt.
    # --file-list (2026-08-31): das Fenster als EXPLIZITE Dateiliste, ein
    # Basename je Zeile. Gegenstueck zu `build_cache_incremental --file-list`.
    # Anlass: das v23-Fenster nimmt 1.745 von 2.400 hv2-Dateien (par.2 der
    # Fenster-Prereg, seed-gezogene Rotation) -- mit MOSAIC_DATA_EXCLUDE waere
    # das ein Regex aus 655 Alternativen, also unlesbar und im Manifest
    # unbrauchbar. Fehlende Eintraege brechen HART ab: ein stillschweigend
    # kleineres Fenster ist genau die Klasse Fehler, gegen die das
    # Fenster-Pinning gebaut ist.
    if file_list:
        _wanted = []
        for _line in open(file_list, encoding="utf-8"):
            _line = _line.strip()
            if _line and not _line.startswith("#"):
                _wanted.append(os.path.basename(_line))
        _have = {os.path.basename(f): f for f in all_files}
        _missing = [n for n in _wanted if n not in _have]
        if _missing:
            raise SystemExit(
                f"❌ --file-list {file_list}: {len(_missing)} Eintraege fehlen in "
                f"{DATA_DIR}, z.B. {_missing[:3]} -- Abbruch statt kleinerem Fenster.")
        if len(set(_wanted)) != len(_wanted):
            raise SystemExit(f"❌ --file-list {file_list}: doppelte Eintraege.")
        all_files = sorted(_have[n] for n in _wanted)
        print(f"📄 --file-list {file_list}: {len(all_files)} Dateien als Fenster gesetzt "
              f"(von {len(_have)} im Ordner).", flush=True)

    # Lauf-Manifest + Korpus-Log (#64 Teil 2) -- siehe Funktionskommentare
    # oben. Additiv, rührt die train_file_limit-Logik unten nicht an.
    # Bei --resume behaelt der Lauf den Zeitstempel des ERSTEN Starts: das
    # Manifest bleibt damit dieselbe Datei, die Fortsetzung wird dort als
    # eigener Block vermerkt (Abschnitt 6/9), statt ein zweites Manifest
    # neben das erste zu stellen.
    _run_timestamp = (_resume["run_timestamp"] if _resume is not None
                      else datetime.now().strftime("%Y%m%d_%H%M%S"))
    _t_start_train = time.time()
    _t_daten_fertig = None
    # Wanduhr der abgeschlossenen Epochen frueherer Segmente (0 ohne --resume);
    # die verlorene Teil-Epoche zaehlt bewusst nicht mit -- sie hat kein Ergebnis.
    _prev_wall_s = float(_resume["wall_s_so_far"]) if _resume is not None else 0.0
    _prev_segments = list(_resume.get("segments", [])) if _resume is not None else []
    # Val-Pool-Waechter (2026-08-27): MOSAIC_VAL_POOL schuetzt den Val-Split
    # beim Warm-Start heute nur, wenn man daran DENKT -- ohne die Variable
    # zieht der Split still frei (Mechanismus und die ~21 Prozent
    # Kontamination stehen im Kommentar am Split-Block unten). Der Zustand
    # wird hier EINMAL bestimmt: als Feld im Manifest, damit spaeter ablesbar
    # ist, unter welcher Bedingung der Split entstand, und als Warnung im Log.
    # Kein Abbruch: beim normalen Warm-Start rotiert der Vorgaenger-Korpus
    # groesstenteils aus dem Fenster, die Kontamination ist dann klein.
    # Die Bedingung `val_frac > 0 and len(all_files) >= 10` ist DIESELBE wie am
    # Split-Block unten -- sonst meldete der Waechter eine Kontaminationsgefahr
    # fuer einen Split, den es gar nicht gibt.
    _val_split_happens = val_frac > 0 and len(all_files) >= 10
    _val_pool_env = _os.environ.get("MOSAIC_VAL_POOL")
    if _val_pool_env:
        _val_pool_guard = "pool_set"
    elif load_version and _val_split_happens:
        _val_pool_guard = "warned"
    else:
        _val_pool_guard = "not_applicable"
    if _val_pool_guard == "warned":
        print(f"⚠️  Warm-Start (--load {load_version}) OHNE MOSAIC_VAL_POOL: der Val-Split "
              f"wird frei aus dem gesamten Fenster gezogen und kann darum Dateien "
              f"enthalten, auf denen das Startmodell bereits trainiert wurde -- die "
              f"Val-Metrik (und mit --select-by-brier die Checkpoint-Auswahl) ist dann "
              f"zugunsten spaeter Epochen verzerrt. Ausweg: MOSAIC_VAL_POOL auf einen "
              f"Regex setzen, der nur unverbrauchte Dateien als Val-Kandidaten zulaesst.")
    _cli_args = {
        "name": version_name, "load": load_version, "epochs": input_epoch, "hidden": hidden_size,
        "early_stop": early_stop, "show_plot": show_plot, "val_frac": val_frac,
        "train_file_limit": train_file_limit, "lr": lr, "lr_schedule": lr_schedule,
        "lr_t_max": lr_t_max,
        "exclude_round5": exclude_round5,
        "seed": seed, "snapshot": snapshot,
        "value_weight": value_weight, "points_weight": points_weight,
        "value_target_variant": value_target_variant, "encoder": model_encoder,
        "entity_d_model": entity_d_model, "entity_layers": entity_layers, "entity_heads": entity_heads,
        "value_target_lambda": value_target_lambda, "opp_points_head": opp_points_head,
        "value_target_lambda_by_round": value_target_lambda_by_round,
        "save_epoch_models": bool(save_epoch_models),
        "moon_head": moon_head,
        "value_head": value_head,
        "ranking_loss_weight": ranking_loss_weight,
        # `cli_args` ist eine HAND-gepflegte Auswahl, kein automatischer
        # argparse-Abzug (geprueft 2026-08-30: train_manifest.py:239 legt das
        # Dict unveraendert ab) -- ein neues Flag MUSS hier eingetragen werden,
        # sonst schweigt das Manifest ueber den gefahrenen Arm.
        "moon_loss_weight": moon_loss_weight,
        "moon_target_source": moon_target_source,
        "surprise_alpha": surprise_alpha,
        "surprise_confidence_min": surprise_confidence_min,
        **({"policy_certainty_measure": policy_certainty_measure,
            "policy_certainty_alpha": policy_certainty_alpha}
           if policy_certainty_measure is not None else {}),
        "extra_data_dir": extra_data_dir,
        # Schlachtplan A0 Schritt 2c: WELCHE vorab gebaute Cache-Datei benutzt
        # wurde. Der VALIDIERTE Schluessel kommt weiter unten nach
        # (`append_train_cache_file`) -- hier steht nur die Wahl, denn das
        # Manifest wird geschrieben, bevor der Datensatz gebaut ist.
        "cache_file": cache_file,
        "file_list": file_list,
        "val_pool": _val_pool_env,
        "val_pool_guard": _val_pool_guard,
        # MOSAIC_IGNORE_POLICY_TARGET_VALID definiert einen Trainings-ARM
        # (PREREG_v22_window.md par.4: der Policy-Kopf sieht die
        # `policy_target_valid=false`-Zuege oder nicht -- im v22-Korpus 61,8
        # Prozent der Draftingzuege), stand aber in keinem Manifest-Feld:
        # geprueft am hv2sanity_ptv-Manifest, 0 Treffer. Der Cache-Key
        # waechterte den Schalter, das Manifest schwieg -- exakt die
        # Fehlerklasse des MOSAIC_CARRIER_MANIFEST-Vorfalls
        # (train_manifest.py:74). Abgelegt wird der AUFGELOESTE Wert mit
        # DERSELBEN Regel wie neural_net.py:9 (`== "1"`, nicht Truthiness) --
        # rein dokumentierend, kein Verhalten haengt daran.
        "ignore_policy_target_valid":
            _os.environ.get("MOSAIC_IGNORE_POLICY_TARGET_VALID") == "1",
        # Arm K (MOSAIC_BOOTSTRAP_COHERENCE, PREREG_heuristic_v2_long_rows.md
        # par.3b.3): dieselbe Regel wie die Zeile darueber -- ein Knopf, der
        # die ZIELDEFINITION aendert, gehoert ins Manifest und nicht nur in
        # den Cache-Key. Aufgeloest ueber die EINE Quelle (corpus_dataset),
        # damit Manifest und Labelbau nicht auseinanderlaufen koennen.
        "bootstrap_coherence": _bootstrap_coherence_mode(),
        # 2026-09-06: beide fehlten hier -- das b03-Manifest (002718) schweigt
        # darum ueber den gefahrenen Lader (Regel "Lauf-Manifest gegen
        # Referenz": ein fehlendes Flag ist ein stiller Default). Bewusst NICHT
        # im Resume-Fingerabdruck: der Lader ist bitgleich zum Standardpfad
        # (Mini-Fenster-Test E), und ein laufender Zwischenstand ohne den
        # Schluessel muss fortsetzbar bleiben.
        "select_by_brier": bool(select_by_brier),
        "fast_loader": bool(fast_loader),
        # 2026-09-06 (Audit): acht Verhaltens-Flags standen in keinem Manifest.
        # Der Test tools/tests/test_train_manifest_flags.py haelt seither jedes
        # argparse-Flag gegen diese Auswahl (Ausnahmen nur fuer Negationen und
        # Prozess-Schalter, dort namentlich).
        "wdl_hard_only": bool(wdl_hard_only),
        "wdl_label_smooth": wdl_label_smooth,
        "wdl_bootstrap_destretch": bool(wdl_bootstrap_destretch),
        "destretch_a": destretch_a,
        "destretch_b": destretch_b,
        "reinit_points_head": bool(reinit_points_head),
        "points_dist_bins": points_dist_bins,
        "head_warmstart": bool(head_warmstart),
        "epoch_checkpoint": bool(epoch_checkpoint),
        # Code-Review #23: ob der Lauf bestehende Checkpoints ersetzen durfte.
        "overwrite_model": bool(overwrite_model),
        # E2-Arm (PREREG_v34_window.md par.3): Margen-Schwellen am WDL-Logit.
        # Die Schwellen selbst sind fest (margin_thresholds.MARGIN_THRESHOLDS);
        # der Cache-Knopf MOSAIC_CACHE_FINAL_MARGIN steht in `mosaic_env`.
        "margin_thresholds": bool(margin_thresholds),
        "margin_threshold_weight": margin_threshold_weight,
        # PREREG_v35_window.md par.16 (Arm v35-b08): Gewichtsmittelung der Epochen-Staende.
        # Ergebnis je Epoche in `epoch_history` (avg_*), Endstand im Block `weight_average`.
        "weight_average": weight_average,
        "weight_average_decay": weight_average_decay,
        "weight_average_from_epoch": weight_average_from_epoch,
        # par.16b (Arm v35-b08b): welcher gemittelte Stand als `_avg` gespeichert wird.
        "weight_average_select": weight_average_select,
    }
    # Manifest auf der GEFILTERTEN Liste (Fix 2026-08-21): neural_net.py:1217
    # wendet MOSAIC_DATA_EXCLUDE beim Laden auf die GESAMTE Liste an, auch auf
    # --extra-data-dir-Dateien -- das Manifest dokumentierte bis hierher die
    # ungefilterte Liste und damit ein Fenster, das nie trainiert wird
    # (Vorfall v21-asymS: asymN als Bestandteil gelistet, obwohl vom Loader
    # ausgeschlossen). Der Datenfluss (Split auf all_files) bleibt unberuehrt.
    _manifest_files = all_files
    if _excl:
        _manifest_files = [f for f in all_files if not _re.search(_excl, _os.path.basename(f))]
    # Rezeptdatei: Block (Pfad, sha256, Arm, Inhalt, Abweichungen) nur mit
    # --recipe, sonst None; `mosaic_env` schreibt write_train_manifest immer.
    _recipe_block = (None if recipe_info is None else
                     manifest_block(recipe_info["recipe"], recipe_info["recipe"].path,
                                    recipe_info.get("class"), recipe_info.get("overrides")))
    if _recipe_block is not None and recipe_info.get("engine_config_check") is not None:
        _recipe_block["engine_config_check"] = recipe_info["engine_config_check"]
    # Ast M (par.4j): Ziel, Blattwert und Bereiche des Margin-Kopfs, nur mit diesem Kopf
    # (Manifeste aller anderen Laeufe bleiben in ihren Schluesseln unveraendert).
    if value_head == "margin":
        _cli_args.update({"margin_target": margin_target, "margin_leaf_mode": margin_leaf_mode,
                          "margin_k_range": [MARGIN_K_MIN, MARGIN_K_MAX],
                          "margin_value_subsample_q": float(margin_value_subsample_q)})
        if margin_value_subsample_q_by_round is not None:
            _cli_args["margin_value_subsample_q_by_round"] = list(margin_value_subsample_q_by_round)
        # g2-b47: nur mit Knopf (Manifeste der Bestandslaeufe bleiben unveraendert).
        if margin_form_sigma is not None:
            _cli_args["margin_form_sigma"] = float(margin_form_sigma)
        if margin_form_sigma_by_round is not None:
            _cli_args["margin_form_sigma_by_round"] = list(margin_form_sigma_by_round)
        # g2-b31: nur bei 'game' (Manifeste der Bestandslaeufe bleiben unveraendert).
        if margin_value_subsample_unit != "row":
            _cli_args["margin_value_subsample_unit"] = margin_value_subsample_unit
    _cli_args.update(_followup_knobs)  # par.5c-par.5e, leer ohne Knopf
    # Rollengewichte: nur wenn vom Default abweichend (Manifeste der Bestandslaeufe bleiben
    # unveraendert; value_weight/points_weight stehen ohnehin im Dict-Literal).
    if float(policy_weight) != 1.0:
        _cli_args["policy_weight"] = float(policy_weight)
    if opp_points_weight is not None:
        _cli_args["opp_points_weight"] = float(opp_points_weight)
    # g2-b35: Bauform und Phase nur bei Tuermen (Manifeste der Bestandslaeufe bleiben unveraendert).
    if towers:
        _cli_args["entity_architecture"] = entity_architecture
        _cli_args["towers_phase"] = int(towers_phase)
        # par.5b: wirksame Breite (auch ungesetzt, dann hidden_size) und Start des Wert-Turms.
        _cli_args["towers_value_width"] = _towers_value_width_eff
        _cli_args["towers_value_init"] = towers_value_init
        # g2-b11: nur wenn gesetzt (Manifeste von g2-b35..b38 bleiben unveraendert).
        if towers_value_head_hidden is not None:
            _cli_args["towers_value_head_hidden"] = int(towers_value_head_hidden)
    # par.4k: nur wenn gesetzt (fixed laesst die Manifest-Schluessel aller Laeufe unveraendert).
    if loss_weighting != "fixed":
        _cli_args["loss_weighting"] = loss_weighting
    # par.4k A1/A2: nur wenn gesetzt (none laesst die Manifest-Schluessel aller Laeufe unveraendert).
    if margin_round_blocks != "none":
        _cli_args["margin_round_blocks"] = margin_round_blocks
    # g2-b13 Weg B: nur wenn gesetzt (Manifeste der Bestandslaeufe bleiben unveraendert).
    if input_rescale_v1:
        _cli_args["input_rescale_v1"] = True
    # Lader-Knoepfe: nur wenn gesetzt (Manifeste der Bestandslaeufe bleiben unveraendert).
    # Bewusst NICHT im Resume-Fingerabdruck: sie aendern keine Zahl (batch_prefetch.py).
    if loader_threads is not None:
        _cli_args["loader_threads"] = loader_threads
    if prefetch_batches:
        _cli_args["prefetch_batches"] = prefetch_batches
    write_train_manifest(version_name, _cli_args, corpus_composition(_manifest_files), _run_timestamp,
                          policy_carriers=policy_carrier_report(_manifest_files, _SELFPLAY_FILENAME_RE),
                          recipe=_recipe_block)

    val_files = []
    train_files = None  # wird unten IMMER gesetzt (A8: kein stiller Ordner-Glob mehr)
    if val_frac > 0 and len(all_files) >= 10:
        # MOSAIC_VAL_POOL (2026-08-25): Regex, der die KANDIDATEN fuer den
        # Val-Split einschraenkt -- alles, was NICHT matcht, geht garantiert in
        # den Trainings-Teil. Default (ungesetzt) = bestandsidentisch.
        #
        # ANLASS, und er ist spezifisch: beim Warm-Start von einem Modell, das
        # auf einer TEILMENGE desselben Korpus trainiert wurde, enthaelt ein
        # frei gezogener Val-Split Dateien, die das Startmodell bereits
        # trainiert hat. Beim hv2-Fall waeren das rund 21 Prozent des Val-Sets
        # (240 Val-Dateien von 2.400, davon ~51 aus den 513 hv2sanity-Dateien).
        # `--select-by-brier` waehlt den Checkpoint AUF diesem Mass aus -- die
        # Auswahl waere systematisch zugunsten spaeter Epochen verzerrt.
        # Sonst rotiert der Vorgaenger-Korpus beim naechsten Fenster
        # groesstenteils aus; hier bleibt er vollstaendig drin, deshalb ist die
        # Lage anders als bei den bisherigen Warm-Starts.
        # Derselbe Wert wie oben beim Waechter (`_val_pool_env`) -- EINMAL
        # gelesen, damit Manifest-Feld `val_pool_guard` und tatsaechlicher
        # Split nicht auseinanderlaufen koennen.
        _val_pool_rx = _val_pool_env
        if _val_pool_rx:
            _pool = [f for f in all_files if _re.search(_val_pool_rx, _os.path.basename(f))]
            _rest = [f for f in all_files if not _re.search(_val_pool_rx, _os.path.basename(f))]
            n_val = max(1, round(len(all_files) * val_frac))
            if len(_pool) < n_val:
                raise SystemExit(
                    f"MOSAIC_VAL_POOL trifft nur {len(_pool)} Dateien, gebraucht werden "
                    f"{n_val} fuer val_frac={val_frac}. Entweder den Regex weiten oder "
                    f"val_frac senken -- ein stillschweigend kleinerer Val-Split waere "
                    f"ein anderes Mass als das registrierte.")
            shuffled = _pool[:]
            random.Random(20260707).shuffle(shuffled)
            val_files = sorted(shuffled[:n_val])
            train_files = sorted(shuffled[n_val:] + _rest)
            print(f"🔒 MOSAIC_VAL_POOL: Val-Split aus {len(_pool)} von {len(all_files)} "
                  f"Kandidaten gezogen ({n_val} Val-Dateien); die uebrigen "
                  f"{len(_rest)} gehen garantiert ins Training.")
        else:
            shuffled = all_files[:]
            random.Random(20260707).shuffle(shuffled)
            n_val = max(1, round(len(shuffled) * val_frac))
            val_files = sorted(shuffled[:n_val])
            train_files = sorted(shuffled[n_val:])

    if train_files is None:
        # A8 (PREREG_code_cleanup_closeout.md par.3, Review 2026-09-11): ohne
        # Val-Split galt bisher "MosaicDataset globt den ganzen Ordner", und damit
        # fielen --file-list, MOSAIC_DATA_EXCLUDE und --train-file-limit STILL weg,
        # waehrend das Manifest das gewollte Fenster schrieb. all_files traegt
        # bereits alle Filter; es ist jetzt in jedem Fall das Trainingsfenster.
        train_files = sorted(all_files)
        print(f"📄 Kein Val-Split (val_frac={val_frac}, {len(all_files)} Dateien): "
              f"{len(train_files)} Dateien als Trainingsfenster gesetzt, kein Ordner-Glob.", flush=True)

    # Daten-Skalierungs-Ablation (Task #69): Trainings-Dateien NACH dem
    # Val-Split auf train_file_limit kappen -- der Val-Split oben ist davon
    # unberuehrt (bleibt identisch zu v11/vollem Korpus), nur die Trainings-
    # menge schrumpft. Eigener, vom Val-Split-Seed getrennter Seed (+1), damit
    # die Auswahl nicht zufaellig mit dem Val-Split-Shuffle korreliert.
    if train_file_limit is not None and train_files is not None and len(train_files) > train_file_limit:
        subsample_rng = random.Random(20260707 + 1)
        pool = train_files[:]
        subsample_rng.shuffle(pool)
        orig_n = len(train_files)
        train_files = sorted(pool[:train_file_limit])
        # Task #69 (Daten-Skalierungs-Ablation)
        print(f"   Subsampling: {len(train_files)} von {orig_n} Trainings-Dateien "
              f"(Seed 20260708, Val-Split unveraendert)")

    if value_target_variant != "default":
        # Task #84 (rtv-Ablation)
        print(f"🧪 Value-Target-Variante: '{value_target_variant}'")
    if encoder == "2d" and model_encoder != "entity":
        # Task #11 Phase 2
        print(f"🧩 Encoder: '2d' (Mosaic2DNet -- Conv-Zweig auf state_to_planes "
              f"+ Flach-Zweig auf state_to_tensor)")
    # `--cache-file` gilt fuer den TRAININGS-Datensatz. Der Val-Split hat ein
    # anderes Fenster und damit einen anderen Schluessel -- er baut/laedt
    # weiterhin seinen eigenen Cache (er ist auch der billigere von beiden:
    # val_frac=0,1). Wer den Voll-Korpus-Cache benutzen will, braucht folglich
    # ein Trainingsfenster, das dem Bau-Fenster GLEICHT (--val-frac 0, kein
    # --train-file-limit, dasselbe MOSAIC_DATA_EXCLUDE); jede Abweichung faengt
    # der Waechter in `corpus_dataset.verify_cache_file` mit hartem Abbruch ab.
    dataset = MosaicDataset(str(DATA_DIR), files=train_files, value_target_variant=value_target_variant,
                            encoder=encoder, conjunction_head=False,
                            cache_file=cache_file, moon_target_source=moon_target_source)
    if cache_file is not None:
        append_train_cache_file(version_name, _run_timestamp, dataset.cache_file_info)
    _t_daten_fertig = time.time()
    print(f"⏱️  Datenaufbau: {_t_daten_fertig - _t_start_train:.1f}s "
          f"({len(dataset)} Zustaende aus {len(train_files or [])} Dateien)")
    if len(dataset) == 0:
        print(f"❌ Fehler: Keine Daten im Ordner '{DATA_DIR}' gefunden!")
        return
    # E2-Arm: das Feld MUSS da sein (der Lader bricht sonst schon ab); hier die
    # Ansage, auf wie vielen Zustaenden der Term ueberhaupt greift.
    if value_head == "margin":
        # Ast M: Feld MUSS da sein (der Lader bricht sonst schon ab); Ansage der Grundmenge.
        if dataset.margin_eff_final is None:
            sys.exit("❌ --value-head margin: Trainings-Datensatz ohne Feld 'margin_eff_final'.")
        _md_ok = (torch.isfinite(dataset.margin_eff_final.reshape(-1))
                  & (dataset.wdl_outcome.reshape(-1) >= 0.0))
        print(f"🧪 Margin-Kopf: Ziel {margin_target!r}, Bereiche {MARGIN_K_MIN}..{MARGIN_K_MAX} "
              f"(Raender offen), Blattwert {margin_leaf_mode!r} -- gueltige Marge "
              f"(margin_eff_final) auf {int(_md_ok.sum())} von {len(dataset)} "
              f"Trainings-Zustaenden.", flush=True)
    if margin_thresholds:
        if dataset.final_margin is None:
            sys.exit("❌ --margin-thresholds: Trainings-Datensatz ohne Feld 'final_margin'.")
        _fm_ok = (torch.isfinite(dataset.final_margin.reshape(-1))
                  & (dataset.wdl_outcome.reshape(-1) >= 0.0))
        # Arm E2
        print(f"🧪 Margen-Schwellen {list(MARGIN_THRESHOLDS)} Punkte am WDL-Logit, Gewicht "
              f"{margin_threshold_weight} x value_weight -- gueltige Endmarge auf "
              f"{int(_fm_ok.sum())} von {len(dataset)} Trainings-Zustaenden.", flush=True)
    # λ-Misch-Value-Target-Experiment: mischt das TATSAECHLICH trainierte
    # Zielfeld IN-PLACE, direkt nach dem Laden, VOR dem DataLoader-Wrap
    # (siehe MosaicDataset.apply_value_target_lambda-Docstring). KORREKTHEITS-
    # FIX (Koordinator-Befund 2026-08-08): frueher wurde immer `self.values`
    # (tanh-Ziel) gemischt, auch wenn `--value-head wdl` gegen `self.values_wdl`
    # trainiert -- der Mix lief in dem Fall komplett ins Leere. `wdl=` waehlt
    # jetzt das zum aktiven Kopf passende Feld; das gemischte Feld heisst im
    # Log ausdruecklich beim Namen, damit ein solcher Irrtum kuenftig sofort
    # auffaellt. Wird auch bei value_target_lambda=1.0 aufgerufen -- die
    # Methode ruehrt das Zielfeld dann NICHT an (frueher Return), liefert
    # aber den Praesenz-Anteil fuers Log (PREREG_lambda_target.md verlangt
    # den Misch-Anteil dokumentiert, auch als Baseline-Referenz).
    _lambda_mix_wdl = (value_head == "wdl")
    _lambda_mix_field = "values_wdl" if _lambda_mix_wdl else "values"
    # Ast M (par.4j "Suchwert im Ziel von Ast M"): der Margin-Verlust liest weder
    # `values` noch `values_wdl`; die Mischaufrufe entfallen, damit kein Log einen Mix
    # behauptet, der nichts trainiert. M1b: mit --value-target-lambda-by-round wird
    # (lambda, p_root) je Zeile angelegt und NUR die Seite der zerlegten
    # Kreuzentropie gemischt (margin_dist.py); ohne das Flag der M1-Verlust.
    if value_head == "margin" and value_target_lambda_by_round is not None:
        train_root_q_frac = dataset.prepare_margin_side_mix(value_target_lambda_by_round)
        print(f"🧪 Margin-Kopf, Ziel teils aus der Suche: Seiten-Term der Margin-Kreuzentropie "
              f"gegen root_q gemischt, λ je Runde "
              f"R1..R5 = {value_target_lambda_by_round} (Zeilen ohne root_q: λ=1) -- "
              f"{train_root_q_frac*100:.1f}% der Trainings-Samples haben root_q.")
    elif value_head == "margin":
        train_root_q_frac = None
        print(f"ℹ️  Margin-Kopf ({margin_target}): --value-target-lambda "
              f"{value_target_lambda} greift NICHT (kein Suchwert im Ziel).")
    elif value_target_lambda_by_round is not None:
        train_root_q_frac = dataset.apply_value_target_lambda_by_round(
            value_target_lambda_by_round, wdl=_lambda_mix_wdl)
        print(f"🧪 λ je Runde R1..R5 = {value_target_lambda_by_round} auf Zielfeld "
              f"'{_lambda_mix_field}' (ueberschreibt --value-target-lambda {value_target_lambda}) -- "
              f"{train_root_q_frac*100:.1f}% der Trainings-Samples haben root_q.")
    else:
        train_root_q_frac = dataset.apply_value_target_lambda(value_target_lambda, wdl=_lambda_mix_wdl)
        if value_target_lambda < 1.0:
            print(f"🧪 λ-Misch-Value-Target (Willemsen et al. 2021, soft-Z): λ={value_target_lambda} "
                  f"auf Zielfeld '{_lambda_mix_field}' -- {train_root_q_frac*100:.1f}% der "
                  f"Trainings-Samples haben root_q (gemischt), Rest bleibt beim bisherigen Ziel.")
        else:
            print(f"ℹ️  λ-Misch-Value-Target: λ=1.0 (kein Mix, Bestandsverhalten, Zielfeld waere "
                  f"'{_lambda_mix_field}') -- {train_root_q_frac*100:.1f}% der Trainings-Samples "
                  f"HAETTEN root_q (informativ).")

    val_dataset = None
    if val_files:
        # BEIDE Seiten brauchen den Schalter: `feedback_feature_knob_belongs_in_both_cache_keys`
        # -- b03 trainierte 2026-09-14 MIT den Spezialfeld-Kanaelen und validierte OHNE sie,
        # weil der Val-Cache denselben Fenster-Schluessel benutzt.
        val_dataset = MosaicDataset(str(DATA_DIR), files=val_files, value_target_variant=value_target_variant,
                                    encoder=encoder, conjunction_head=False,
                                    moon_target_source=moon_target_source)
        if value_head == "margin" and value_target_lambda_by_round is not None:
            if val_dataset.margin_eff_final is None:
                sys.exit("❌ --value-head margin: Val-Datensatz ohne Feld 'margin_eff_final'.")
            val_root_q_frac = val_dataset.prepare_margin_side_mix(value_target_lambda_by_round)
            print(f"   Val-root_q-Anteil (Seiten-Term gemischt): {val_root_q_frac*100:.1f}%")
        elif value_head == "margin":
            val_root_q_frac = None
        elif value_target_lambda_by_round is not None:
            val_root_q_frac = val_dataset.apply_value_target_lambda_by_round(
                value_target_lambda_by_round, wdl=_lambda_mix_wdl)
        else:
            val_root_q_frac = val_dataset.apply_value_target_lambda(value_target_lambda, wdl=_lambda_mix_wdl)
        if value_head == "margin" and val_dataset.margin_eff_final is None:
            sys.exit("❌ --value-head margin: Val-Datensatz ohne Feld 'margin_eff_final'.")
        if margin_thresholds and val_dataset.final_margin is None:
            sys.exit("❌ --margin-thresholds: Val-Datensatz ohne Feld 'final_margin'.")
        print(f"   Val-Split: {len(train_files)} Trainings-Dateien / {len(val_files)} Val-Dateien "
              f"({len(dataset):,} / {len(val_dataset):,} Züge)")
        if value_target_lambda < 1.0 and val_root_q_frac is not None:
            print(f"   Val-root_q-Anteil (gemischt auf '{_lambda_mix_field}'): {val_root_q_frac*100:.1f}%")

    # drop_last=True: ohne das kann die letzte Batch einer Epoche zufällig auf
    # Größe 1 fallen (Datensatzgröße mod BATCH_SIZE == 1) — BatchNorm im Netz
    # verlangt >1 Sample pro Kanal im Training und crasht sonst hart.
    if fast_loader:
        # --fast-loader (2026-09-05): batchweises Holen statt 256 x __getitem__
        # je Batch (Begruendung: corpus_dataset.py::get_batch). Gleiche
        # Batch-Folge wie der Bestandspfad: DataLoader(shuffle=True) baut intern
        # genau RandomSampler(dataset) + BatchSampler(BATCH_SIZE, drop_last) --
        # dieselben Objekte, dieselben RNG-Zuege aus dem globalen torch-RNG,
        # also dieselbe Permutation. `batch_size=None` schaltet den Auto-
        # Collate ab; der Sampler liefert Index-LISTEN, das Dataset-Fenster
        # holt daraus einen fertigen Batch. `pin_memory` beschleunigt nur die
        # Host->Device-Kopie, aendert keine Zahl.
        from torch.utils.data import BatchSampler, RandomSampler, SequentialSampler

        class _BatchView(torch.utils.data.Dataset):
            def __init__(self, ds):
                self.ds = ds

            def __len__(self):
                return len(self.ds)

            def __getitem__(self, indices):
                return self.ds.get_batch(indices)

        dataloader = DataLoader(
            _BatchView(dataset), batch_size=None,
            sampler=BatchSampler(RandomSampler(dataset), BATCH_SIZE, drop_last=True),
            pin_memory=torch.cuda.is_available(),
        )
        val_dataloader = (DataLoader(
            _BatchView(val_dataset), batch_size=None,
            sampler=BatchSampler(SequentialSampler(val_dataset), BATCH_SIZE, drop_last=False),
            pin_memory=torch.cuda.is_available(),
        ) if val_dataset is not None else None)
        print("   Lader         : --fast-loader (batchweises Indizieren, pin_memory)")
    else:
        dataloader = DataLoader(dataset, batch_size=BATCH_SIZE, shuffle=True, drop_last=True)
        val_dataloader = (DataLoader(val_dataset, batch_size=BATCH_SIZE, shuffle=False)
                          if val_dataset is not None else None)

    # 2. Hardware Setup
    # Reproduzierbarkeit (Task #9, 2026-07-28): bis dahin setzte train.py
    # KEINEN Seed -- zwei Laeufe mit identischen Flags unterschieden sich durch
    # Gewichts-Init UND Batch-Shuffling. Damit war jeder Trainings-A/B auf
    # Einzellaeufen (v12b_lr, v17_lrfix, r5base/r5excl) nur bis auf eine
    # UNBEKANNTE Lauf-zu-Lauf-Varianz interpretierbar. Mit --seed laufen zwei
    # Arme auf identischer Init und identischer Batch-Reihenfolge, der
    # Unterschied ist dann allein die getestete Aenderung.
    # Default None = altes Verhalten (unseeded), damit Alt-Rezepte unveraendert
    # bleiben. torch.manual_seed deckt Init UND DataLoader-Shuffle ab.
    if seed is not None:
        torch.manual_seed(seed)
        random.seed(seed)
        print(f"   Seed          : {seed} (reproduzierbar)")
    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    print(f"\n🚀 Starte PyTorch Training auf: {device.type.upper()}")

    # 3. Modell Setup
    from config import HIDDEN_SIZE as DEFAULT_HIDDEN
    hs = hidden_size if hidden_size is not None else DEFAULT_HIDDEN
    print(f"🧠 Netz-Architektur: {dataset.input_size}→{hs}→{hs}→{hs}")
    # --lr/--lr-schedule (Task #77, v12b): additiv zum bisherigen Verhalten --
    # ohne --lr bleibt LEARNING_RATE aus config.py unveraendert massgeblich,
    # ohne --lr-schedule bleibt Adam mit konstanter LR wie bisher (kein
    # Scheduler-Objekt, kein zusaetzlicher .step()-Aufruf).
    effective_lr = lr if lr is not None else LEARNING_RATE
    # --value-weight/--points-weight (Task #79, v12d): additiv analog zu
    # --lr -- ohne die Flags bleiben VALUE_WEIGHT/POINTS_WEIGHT aus config.py
    # unveraendert massgeblich (Bestandsverhalten). Beeinflussen NUR den
    # Trainings-Loss (loss = p_loss + value_weight*v_loss + points_weight*
    # points_loss) und die Checkpoint-Auswahl (dieselbe gewichtete Val-Metrik,
    # siehe unten) -- NICHT die Targets selbst, der HDF5/Pickle-Cache bleibt
    # deshalb fuer diesen Sweep unveraendert wiederverwendbar.
    effective_value_weight = value_weight if value_weight is not None else VALUE_WEIGHT
    effective_points_weight = points_weight if points_weight is not None else POINTS_WEIGHT
    # Task #12: 0 = Skalar-Regression (Bestandsverhalten), >0 = Verteilungs-Kopf.
    effective_points_dist_bins = (points_dist_bins if points_dist_bins is not None
                                  else POINTS_DIST_BINS)
    if effective_points_dist_bins > 0:
        print(f"   Punkte-Kopf   : VERTEILUNG ueber {effective_points_dist_bins} Bins "
              f"(HL-Gauss sigma={POINTS_DIST_SIGMA} Bin-Breiten) -- "
              f"Ausgabe bleibt der Erwartungswert")
    print(f"⚙️  Hyperparameter (config.py, ggf. per CLI überschrieben):")
    print(f"   Learning Rate : {effective_lr}" + (f"  (Default {LEARNING_RATE})" if lr is not None else ""))
    print(f"   LR-Schedule   : {lr_schedule}")
    print(f"   Mondkopf      : {'AN (--moon-head)' if moon_head else 'AUS (Default)'}"
          + (f", Gewicht {moon_loss_weight}" if moon_head else ""))
    print(f"   Batch Size    : {BATCH_SIZE}")
    print(f"   Value Weight  : {effective_value_weight}  (Sieg/Niederlage, Aux-Signal fuer den Trunk)"
          + (f"  (Default {VALUE_WEIGHT})" if value_weight is not None else ""))
    print(f"   Points Weight : {effective_points_weight}  (Punktestand-Prognose, Aux-Signal)"
          + (f"  (Default {POINTS_WEIGHT})" if points_weight is not None else ""))
    if opp_points_head:
        # Task #28, PREREG_task28_aggression.md
        print(f"   Opp-Punkte-Kopf: AN -- "
              f"Gewicht={effective_points_weight} (=POINTS_WEIGHT-Override), NICHT Teil von val_combined")
    # Rollengewichte (g2-b32/g2-b33/g2-b35): nur gesetzt, wenn ein Gewicht vom Bestand abweicht
    # (Policy != 1, eigenes Gegnerpunkte-Gewicht, Wert oder Punkte 0); sonst None und die
    # Verlustsumme bleibt die bisherige.
    role_weights = None
    if (float(policy_weight) != 1.0 or opp_points_weight is not None
            or float(effective_value_weight) == 0.0 or float(effective_points_weight) == 0.0):
        role_weights = RoleWeights(
            policy=float(policy_weight), value=float(effective_value_weight),
            points=float(effective_points_weight),
            opp_points=(float(effective_points_weight) if opp_points_weight is None
                        else float(opp_points_weight)))
        _off = [k for k, w in (("policy", role_weights.policy), ("value", role_weights.value),
                               ("points", role_weights.points),
                               ("opp_points", role_weights.opp_points if opp_points_head else 0.0))
                if w == 0.0]
        print(f"   Rollengewichte: policy={role_weights.policy}, value={role_weights.value}, "
              f"points={role_weights.points}, opp_points={role_weights.opp_points}; ohne Gradient "
              f"(Gewicht 0, weiter gemessen): {', '.join(_off) if _off else '-'}", flush=True)
    if ranking_loss_weight > 0.0:
        # Task #35b
        print(f"   Ranking-Loss  : AN (Geschwister-Q) -- Gewicht={ranking_loss_weight}, "
              f"Margin={RANKING_MARGIN}, Top-{RANKING_TOPK}-Geschwister/Zustand, "
              f"NICHT Teil von val_combined (rein additiv, kein neuer Modell-Kopf)")
    if value_head == "wdl":
        # Task #34
        print(f"   Value-Kopf    : WDL -- 2-Logit-Softmax-Klassifikation, "
              f"Kreuzentropie auf Sieg/Niederlage-Ziel (`values_wdl`). ACHTUNG: val_combined "
              f"ist damit NICHT gegen einen 'tanh'-Lauf vergleichbar (andere Loss-EINHEIT, "
              f"siehe Kommentar an der current_metric-Stelle) -- Value-Brier-Score (unten) "
              f"ist die arm-uebergreifend vergleichbare Kennzahl.")
    elif value_head == "margin":
        # Ast M, PREREG_entity_value_target.md par.4j
        print(f"   Value-Kopf    : margin -- Verteilung ueber "
              f"{MARGIN_K_MAX - MARGIN_K_MIN + 1} Bereiche, Ziel {margin_target!r}, "
              f"`value` = 2*V-1 mit V nach Blattwert {margin_leaf_mode!r}; Brier wie beim WDL-Kopf.")
    else:
        print(f"   Value-Kopf    : tanh (Bestandsverhalten) -- Skalar-Regression, MSE auf "
              f"`values`.")
    # Ast M: Bauform des Margin-Kopfs; fuer jeden anderen Kopf leer (Bestand unveraendert).
    _margin_kwargs = ({"margin_k_min": MARGIN_K_MIN, "margin_k_max": MARGIN_K_MAX,
                       "margin_target": margin_target, "margin_leaf_mode": margin_leaf_mode}
                      if value_head == "margin" else {})
    # g3-b09: parametrischer Hauptkopf (nur gemeinsames Netz; Pruefung oben), ohne Knopf unveraendert.
    if value_head_param is not None:
        _margin_kwargs["value_head_param"] = value_head_param
        print(f"🧪 Parametrischer Wert-Hauptkopf '{value_head_param}' am gemeinsamen Netz (g3-b09): "
              f"{MARGIN_K_MAX - MARGIN_K_MIN + 1} Logits als diskretisierte Logistik mit offenen "
              f"Raendern; Start Lage 0, Skala aus PARAM_START_SD.", flush=True)
    # par.4k A1/A2: nur mit Knopf (ohne bleibt der Konstruktoraufruf der bisherige).
    if margin_round_blocks != "none":
        _margin_kwargs["margin_round_blocks"] = margin_round_blocks
        check_round_fields(dataset, val_dataset)
        # 'leaf' = Arm A1, 'feed' = Arm A2 (par.4k)
        _rb_desc = ("Suche liest in R1-R4 den Block der Runde, in R5 den Hauptausgang"
                    if margin_round_blocks == "leaf" else
                    "Hauptausgang liest die vier Rundenverteilungen")
        print(f"🧪 Margin-Rundenbloecke R1..R4 '{margin_round_blocks}' ({_rb_desc}), Bloecke auf "
              f"abgekoppelten Rumpf-Features, Gewicht value_weight je Block; Runde im "
              f"Flachvektor == rounds geprueft.", flush=True)
    if towers:
        # g2-b35: geteilte Basis (S1, mit points-Kopf), Policy-Turm (S2), Wert-Turm (S3); moon ist
        # oben (towers_config_error) ausgeschlossen. opp_points nur bei g2-b39 (--opp-points-head,
        # Kopf an der Basis, nur im Training); Default False baut wie bisher.
        model = MosaicEntityTowersNet(input_size=dataset.input_size, num_actions=NUM_ACTIONS, hidden_size=hs,
                                      points_dist_bins=effective_points_dist_bins,
                                      value_head_variant=value_head,
                                      d_model=entity_d_model, entity_layers=entity_layers,
                                      entity_heads=entity_heads, input_rescale_v1=input_rescale_v1,
                                      value_width=towers_value_width, opp_points_head=opp_points_head,
                                      value_head_hidden=towers_value_head_hidden,
                                      # g2-b45/g2-b51 (par.5c/par.5e): Defaults bauen wie bisher
                                      value_block=bool(towers_value_block),
                                      value_head_param=towers_value_head_param, **_margin_kwargs)
        # g2-b44/g2-b46 (par.5c): S3 liest die Basis mit Gradient mal s (None = abgeklemmt, Bestand).
        if towers_value_base_grad_scale is not None:
            model.value_base_grad_scale = float(towers_value_base_grad_scale)
            print(f"🧪 Wert-Gradient in die Basis mal {float(towers_value_base_grad_scale):g} "
                  f"(g2-b44/g2-b46, par.5c)", flush=True)
        if towers_value_block:
            print("🧪 Eigener oberster Rumpfblock fuer den Wert (g2-b45, par.5c): Kopie des letzten "
                  "Entity-Blocks samt Abschluss-Norm, lernt mit S3.", flush=True)
        if towers_value_head_param is not None:
            print(f"🧪 Parametrischer Wertkopf '{towers_value_head_param}' (g2-b51, par.5e): 111 "
                  f"Logits als diskretisierte Logistik mit offenen Raendern.", flush=True)
        # g2-b11: Bau gegen den Knopf (None = 64, Bestand).
        if (towers_value_head_hidden is not None
                and int(model.value_head_hidden) != int(towers_value_head_hidden)):
            sys.exit(f"❌ Breite des Wert-Hauptkopfs: Modell {model.value_head_hidden}, erwartet "
                     f"{towers_value_head_hidden}.")
        if int(model.value_width) != _towers_value_width_eff:  # Bau gegen Manifest-Wert
            sys.exit(f"❌ Breite der Wert-Fusion: Modell {model.value_width}, erwartet "
                     f"{_towers_value_width_eff} (hidden_size={hs}).")
        print(f"🧩 Encoder: 'entity', Bauform 'towers' (MosaicEntityTowersNet, g2-b35): S1 = Rumpf + "
              f"Flach-Zweig + points-Kopf, S2 = fusion + policy, S3 = value_fusion + Wert-Seite "
              f"(liest S1 abgeklemmt); Phase {towers_phase}; d_model={entity_d_model}, "
              f"Schichten={entity_layers}, Koepfe={entity_heads}; Wert-Fusion "
              f"{model.value_width}/{model.value_width}, Start des Wert-Turms '{towers_value_init}'"
              + (f", Wert-Hauptkopf versteckt {model.value_head_hidden} (g2-b11)"
                 if towers_value_head_hidden is not None else "")
              + (", opp_points-Kopf an der Basis (g2-b39, nur Training)" if opp_points_head else ""),
              flush=True)
    elif model_encoder == "entity":
        model = MosaicEntityNet(input_size=dataset.input_size, num_actions=NUM_ACTIONS, hidden_size=hs,
                                points_dist_bins=effective_points_dist_bins, opp_points_head=opp_points_head,
                                moon_head=moon_head,
                                value_head_variant=value_head,
                                d_model=entity_d_model, entity_layers=entity_layers,
                                entity_heads=entity_heads, input_rescale_v1=input_rescale_v1,
                                **_margin_kwargs)
        print(f"🧩 Encoder: 'entity' (MosaicEntityNet -- Attention ueber die 36 Zellen, "
              f"d_model={entity_d_model}, Schichten={entity_layers}, Koepfe={entity_heads}; "
              f"Daten wie '2d')")
    else:
        model = Mosaic2DNet(input_size=dataset.input_size, num_actions=NUM_ACTIONS, hidden_size=hs,
                            points_dist_bins=effective_points_dist_bins, opp_points_head=opp_points_head,
                            moon_head=moon_head,
                            value_head_variant=value_head, input_rescale_v1=input_rescale_v1,
                            **_margin_kwargs)
    # g2-b13: Feldwert fuer jeden Checkpoint dieses Laufs (Epochen-, Zwischen-, End-, Best-Stand).
    _input_rescale_field = INPUT_RESCALE_V1 if input_rescale_v1 else INPUT_RESCALE_NONE
    if input_rescale_v1:
        print("🧪 Eingangsskalierung input_rescale='v1' -- Buchung x 100/12, Kanal 77 / 6, Kanal 78 / 3 "
              "im Netz-Graphen (Trunk und Flach-Zweig); m_now und Runde lesen die rohen Werte.",
              flush=True)

    # Warm Start? (Existenz von load_path wurde oben bereits hart validiert)
    if load_version:
        print(f"📥 Lade altes Model als Startpunkt: {load_path.name}")
        ckpt = torch.load(str(load_path), map_location=device)
        # K7: Gewichte stillgelegter Koepfe (ownership, endgame) mit Hinweis
        # weglassen; einen Mondkopf ohne --moon-head ebenso (neue Netze haben
        # per Default keinen).
        old_state = drop_retired_head_keys(ckpt["model_state"], f"--load {load_version}")
        if not moon_head and any(k.startswith("moon_order_head.") for k in old_state):
            print(f"   Hinweis (--load {load_version}): Mondkopf im Checkpoint, das neue Netz "
                  f"hat keinen (ohne --moon-head) -- moon_order_head wird ignoriert (K7).")
            old_state = {k: v for k, v in old_state.items() if not k.startswith("moon_order_head.")}
        # g2-b35, Warmstart aus einem GEMEINSAMEN Entity-Netz (par.3 Punkt 3): Fusion nach S2 und
        # als Kopie nach S3, points-Kopf und opp_points fallen weg (points startet neu auf S1).
        # Danach laeuft der Bestandsweg (Polsterungen, Form-Filter); die Abdeckung wird unten
        # nach dem Laden geprueft.
        # g3-b09: ein Start-Checkpoint mit parametrischem Hauptkopf ohne den Knopf liesse die Form still
        # fallen (Shape-Filter unten, Kopf startete frisch): Abbruch statt Stillschweigen. Die Tuerme
        # tragen ihre Form ueber --towers-value-head-param und gehen diesen Weg nicht.
        if not towers and value_head_param is None and value_head_param_from_state(old_state) is not None:
            sys.exit(f"❌ --load '{load_version}' traegt einen parametrischen Hauptkopf "
                     f"({value_head_param_from_state(old_state)}); ohne --value-head-param ginge er verloren.")
        _towers_from_joint = towers and not is_towers_state_dict(old_state)
        if _towers_from_joint:
            old_state = towers_state_from_joint(old_state)
            print(f"   ↳ Tuerme-Warmstart aus gemeinsamem Netz: fusion -> fusion (S2) und value_fusion "
                  f"(S3, Kopie); points_head startet neu auf S1, opp_points entfaellt.", flush=True)
        # par.5b, Kaltstart des Wert-Turms (nur Phase 2, towers_config_error): S3 faellt aus dem
        # geladenen Zustand heraus und behaelt die Initialisierung des Konstruktors (Seed des
        # Laufs, torch.manual_seed oben vor dem Netz-Bau); S1, S2 und points kommen aus --load.
        _value_cold = towers and towers_value_init == VALUE_INIT_COLD
        if _value_cold:
            _n_before = len(old_state)
            old_state = towers_state_without_value_tower(old_state)
            print(f"   ❄ Kaltstart des Wert-Turms: {_n_before - len(old_state)} Tensoren (value_fusion, "
                  f"value_head, margin_round_heads) aus --load verworfen, S3 neu mit dem Lauf-Seed "
                  f"({seed!r}), Breite {_towers_value_width_eff}.", flush=True)
        # g2-b45 (par.5c): der Wert-Block startet als Kopie des letzten Entity-Blocks (und der
        # Abschluss-Norm) aus --load; traegt der Stand ihn schon, bleibt er (kein Ueberschreiben).
        if towers and towers_value_block:
            old_state = towers_state_with_value_block_copy(old_state)
        new_state = model.state_dict()
        # g3-b09: warmer Start mit parametrischem Hauptkopf: nur Ausgabe `value_head.2` und Formpuffer
        # `value_head.3` beginnen neu (wie beim kalten Kopf), der Rest kommt aus --load.
        _param_fresh = []
        if value_head_param is not None:
            try:
                old_state, _param_fresh = state_for_param_head_warm(old_state, new_state, value_head_param)
            except ValueError as _e:
                sys.exit(f"❌ --load '{load_version}': {_e}")
            print(f"   ↻ Parametrischer Hauptkopf '{value_head_param}' warm (g3-b09): value_head.0 und "
                  f"alles andere aus --load; NEU: "
                  f"{', '.join(_param_fresh) if _param_fresh else '- (Start-Checkpoint traegt die Form schon)'}",
                  flush=True)
        # strict=False allein reicht NICHT bei INPUT_SIZE-Änderungen: es
        # toleriert fehlende/zusätzliche Keys, aber KEINE Shape-Mismatches
        # bei gleichnamigen Keys (z.B. body.0.weight bei geändertem
        # INPUT_SIZE) — das würde crashen. Shape-inkompatible Keys daher
        # vorher explizit rausfiltern; der Rest (tiefere Body-Schichten,
        # alle Heads) startet weiterhin warm. Alte Checkpoints mit einem
        # value_head.* haben automatisch keine Entsprechung mehr in
        # new_state (Head existiert nicht mehr) -- werden einfach ignoriert.
        if reinit_points_head:
            # Task #12, FAIRER KONTROLLARM: der Verteilungs-Kopf KANN nicht warm
            # starten (andere Ausgabebreite) -- er beginnt zwangslaeufig zufaellig.
            # Ein Kontrollarm, dessen Skalar-Kopf warm startet, waere deshalb im
            # Vorteil, und der A/B wuerde "Verteilung vs. Skalar" mit "frisch vs.
            # warm" vermischen. Mit dieser Option startet auch der Skalar-Kopf
            # frisch, der Unterschied ist dann allein die Kopf-ART.
            drop = [k for k in old_state if k.startswith("points_head.")]
            print(f"   ↻ points_head wird NEU initialisiert ({len(drop)} Tensoren) "
                  f"-- fairer Kontrollarm zu --points-dist-bins")
            old_state = {k: v for k, v in old_state.items() if k not in drop}

        old_state = apply_head_warmstart(old_state, new_state, head_warmstart)
        # Additive Eingabe-Erweiterung (PREREG_stack_top_feature.md par.7, v24-b04,
        # 2026-09-05): ist die erste Linear-Schicht des Flach-Zweigs im
        # Checkpoint SCHMALER als im neuen Modell, werden die fehlenden
        # Eingangsspalten mit NULL aufgefuellt statt die Schicht frisch zu
        # starten -- das Netz ist im ersten Schritt exakt das alte, die neuen
        # Merkmale wirken erst, wenn das Training sie ankoppelt. Nur Verbreiterung
        # (neue Merkmale haengen hinten), nie Verengung.
        for _k in ("flat_branch.0.weight",):
            if _k in old_state and _k in new_state:
                _o, _n = old_state[_k], new_state[_k]
                if _o.dim() == 2 and _n.dim() == 2 and _o.shape[0] == _n.shape[0] and _o.shape[1] < _n.shape[1]:
                    old_state[_k], _at = widen_flat_input_weight(_o, _n.shape[1])
                    print(f"   ↔ {_k}: Eingangsbreite {_o.shape[1]} -> {_n.shape[1]}, "
                          f"{_n.shape[1] - _o.shape[1]} neue Spalten null-initialisiert ab Spalte {_at} "
                          f"(additive Eingabe)")
        # Additive AUSGABE-Erweiterung des Policy-Kopfs (Weg A / R3,
        # PREREG_moon_stack_order.md par.12.6 Bauvorgabe 1, 2026-09-18): ist die
        # letzte Linear-Schicht des Policy-Kopfs im Checkpoint SCHMALER als im
        # neuen Modell (406 gegen 414), werden die fehlenden Ausgangszeilen mit
        # NULL aufgefuellt statt den Kopf frisch zu starten. Das Netz gibt im
        # ersten Schritt fuer die acht neuen Aktionen genau 0 aus -- nach dem
        # masked log_softmax also eine gleichverteilte, nicht bevorzugte Masse --
        # und bleibt fuer die 406 alten Aktionen exakt das alte Netz.
        #
        # Spiegelbildlich zur EINGANGS-Polsterung darueber, nur eben dim=0
        # (Ausgangszeilen) statt dim=1 (Eingangsspalten), und Bias mit.
        # Verengung wird NICHT gepolstert (neue IDs haengen hinten an, die Regel
        # ist additiv) -- ein schmaleres neues Modell faellt unten in die
        # Shape-Mismatch-Liste und startet frisch.
        #
        # Seit 2026-12-07 als Funktion `widen_policy_head_rows` (Test ohne grosses
        # Modell, S1 des Netz-Tilings 415 -> 451, PREREG_entity_net_tiling.md par.4i-b).
        for _k, _ow, _nw in widen_policy_head_rows(old_state, new_state):
            print(f"   ↔ {_k}: Policy-Breite {_ow} -> {_nw}, "
                  f"{_nw - _ow} neue Ausgangszeilen null-initialisiert "
                  f"(additiver Policy-Kopf)")
        skipped = [k for k in old_state if k in new_state and old_state[k].shape != new_state[k].shape]
        if skipped:
            print(f"   ⚠️  Shape-Mismatch, startet frisch: {', '.join(skipped)}")
            old_state = {k: v for k, v in old_state.items() if k not in skipped}
        model.load_state_dict(old_state, strict=False)
        if _param_fresh:
            # g3-b09: ausser dem bewusst neuen Kopf darf nichts zufaellig geblieben sein, das ein Lauf
            # ohne den Knopf aus --load bekaeme (dort wird es nicht geprueft, hier schon).
            _uncovered_p = sorted(k for k in new_state if k not in old_state and k not in _param_fresh)
            print(f"   Warmstart-Abdeckung (g3-b09): ausser dem neuen Kopf nicht aus --load: "
                  f"{', '.join(_uncovered_p) if _uncovered_p else 'keine'}", flush=True)
        if towers:
            # g2-b35: S1 (ohne points), S2 und S3 muessen vollstaendig aus dem Start-Checkpoint
            # kommen; sonst rechnete das Netz beim Start NICHT dasselbe wie der Ausgangspunkt.
            _uncovered = towers_warmstart_uncovered(new_state, old_state, value_cold=_value_cold)
            # Phase 2: der points-Kopf (bei g2-b39 auch opp_points) ist eingefroren und muss darum
            # aus --load kommen (der erlaubte Neustart gilt nur fuer den Warmstart aus einem
            # gemeinsamen Netz).
            if towers_phase == 2:
                _uncovered += sorted(k for k in new_state
                                     if k.startswith(("points_head.", "opp_points_head."))
                                     and k not in old_state)
            if _uncovered:
                sys.exit(f"❌ Tuerme-Warmstart aus --load {load_version}: nicht abgedeckt (startete "
                         f"zufaellig): {', '.join(_uncovered[:8])}"
                         + (f" (+{len(_uncovered) - 8})" if len(_uncovered) > 8 else ""))

    model.to(device)
    # g2-b35 Phase 2: S1, S2 und points-Kopf einfrieren (requires_grad aus, dauerhaft eval-Modus
    # fuer ihre BatchNorm), VOR dem Bau des Optimierers und vor einem Resume-Laden.
    if towers and towers_phase == 2 and towers_value_base_grad_scale is not None:
        # g2-b44 (par.5c): die Basis lernt mit (gedaempfter Wert-Gradient); eingefroren sind nur
        # S2 und die Koepfe auf S1.
        _n_train, _n_frozen = model.freeze_base_and_policy(freeze_base=False)
        print(f"🧊 Phase 2 mit lernender Basis (g2-b44): S2 + points-Kopf eingefroren "
              f"({_n_frozen:,} Parameter); trainiert werden S1-Rumpf und Wert-Turm "
              f"({_n_train:,} Parameter).", flush=True)
    elif towers and towers_phase == 2:
        _n_train, _n_frozen = model.freeze_base_and_policy()
        print(f"🧊 Phase 2: S1 + S2 + points-Kopf eingefroren ({_n_frozen:,} Parameter, BatchNorm im "
              f"eval-Modus); trainiert wird nur der Wert-Turm ({_n_train:,} Parameter).", flush=True)
    if towers and towers_freeze_value_tower:
        # g2-b46 Abschnitt B (par.5c): S3 fest, Policy und Basis lernen weiter.
        _n_train, _n_frozen = model.freeze_value_tower()
        print(f"🧊 Wert-Turm eingefroren (g2-b46 Abschnitt B): {_n_frozen:,} Parameter fest, "
              f"{_n_train:,} trainierbar.", flush=True)

    # 4. Training Parameter
    # E2-Arm: die fuenf Rundenskalen sind KEIN Modellteil (kein neuer Kopf,
    # Checkpoint/Export unveraendert), sondern eine zweite Parametergruppe
    # desselben Adam mit derselben LR (und damit demselben Scheduler). Ohne
    # Knopf: exakt der bisherige Aufruf.
    margin_log_scale = None
    # par.4k (`--loss-weighting`): die s je Kopf (und je Runde) sind ebenfalls kein
    # Modellteil, sondern eine eigene Parametergruppe desselben Adam, ohne weight
    # decay (Adam hier ohnehin ohne), mit derselben LR und damit demselben Scheduler
    # (Muster E2). Start: s = -ln(Handgewicht), s_r = 0 (loss_weighting.py).
    loss_weights = None
    if loss_weighting != "fixed":
        _lw_init = {"value": float(value_weight if value_weight is not None else VALUE_WEIGHT),
                    "points": float(points_weight if points_weight is not None else POINTS_WEIGHT)}
        if opp_points_head:
            _lw_init["opp_points"] = _lw_init["points"]
        # Tuerme Phase 1 (par.5b, role_weights_error laesst Wertgewicht 0 nur dort zu): kein s fuer
        # den Wert, er bleibt bei Gewicht 0. Bestand (Wertgewicht > 0): keine Aenderung.
        if _lw_init["value"] == 0.0:
            del _lw_init["value"]
        loss_weights = UncertaintyLossWeights(
            _lw_init, per_round=(loss_weighting == "uncertainty_heads_rounds"), device=device)
        if loss_weights.per_round:
            # Der Verlust je Runde zaehlt nur Runden 1..5; andere Zeilen fielen still heraus.
            _r_all = dataset.rounds.view(-1).long()
            if bool(((_r_all < 1) | (_r_all > 5)).any()):
                sys.exit("❌ --loss-weighting uncertainty_heads_rounds: Runden ausserhalb 1..5 im "
                         "Trainingssatz.")
        print(f"   Verlustgewichte: {loss_weighting}, Start exp(-s) = "
              f"{ {k: round(v, 4) for k, v in _lw_init.items()} }"
              + (", je Runde s_r = 0" if loss_weights.per_round else ""), flush=True)
    # g2-b35 Phase 2: nur die trainierbaren Parameter (Wert-Turm) in den Optimierer; sonst
    # unveraendert alle Parameter wie bisher.
    # g2-b46 Abschnitt B: mit festem Wert-Turm ebenso nur die trainierbaren Parameter.
    _opt_params = ([p for p in model.parameters() if p.requires_grad]
                   if towers and (towers_phase == 2 or towers_freeze_value_tower)
                   else list(model.parameters()))
    # g2-b44: eigene Gruppe der Basis mit kleinerer LR (ungesetzt: keine Zusatzgruppe, Bestand).
    # Zusatzgruppen stehen HINTER den bestehenden, damit param_groups[0] (LR-Anzeige, Historie)
    # weiter die Gruppe des Wert-Turms ist.
    try:
        _opt_params, _extra_groups = towers_base_lr_groups(
            model, _opt_params, effective_lr, towers_value_base_lr_scale if towers else None)
    except ValueError as _e:
        sys.exit(f"❌ {_e}")
    if _extra_groups:
        print(f"🧪 Basis mit eigener Lernrate (g2-b44): {sum(p.numel() for p in _extra_groups[0]['params']):,} "
              f"Parameter, lr {_extra_groups[0]['lr']:.3g} = {float(towers_value_base_lr_scale):g} x "
              f"{effective_lr:.3g}; Wert-Turm {sum(p.numel() for p in _opt_params):,} Parameter.", flush=True)
    if float(weight_decay) > 0.0:
        # g3 Faktor E (PREREG_entity_g3_experiment_plan.md par.3): entkoppelter Weight Decay
        # (AdamW) auf dem ganzen Netz, nur im Rumpf-Training. Die Hilfsgruppen (Verlustgewichte,
        # E2-Skala) sind keine Netzgewichte und bleiben bei 0; Zusatzgruppen des Netzes
        # (g2-b44) tragen den Wert. AdamW hat einen EIGENEN Default (0,01), darum steht der
        # Wert in jeder Gruppe ausdruecklich.
        _wd = float(weight_decay)
        _aux_params = None
        if margin_thresholds:
            margin_log_scale = initial_log_scale(device)
            _aux_params = [margin_log_scale]
        elif loss_weights is not None:
            _aux_params = loss_weights.parameters()
        optimizer = build_weight_decay_optimizer(_opt_params, _extra_groups, effective_lr, _wd,
                                                 _aux_params)
        print(f"🧪 g3 Faktor E: AdamW, Weight Decay {_wd:g} (entkoppelt, ganzes Netz; "
              f"Hilfsgruppen 0).", flush=True)
    elif margin_thresholds:
        margin_log_scale = initial_log_scale(device)
        optimizer = optim.Adam([{"params": _opt_params},
                                {"params": [margin_log_scale]}] + _extra_groups, lr=effective_lr)
    elif loss_weights is not None:
        optimizer = optim.Adam([{"params": _opt_params},
                                {"params": loss_weights.parameters(), "weight_decay": 0.0}]
                               + _extra_groups, lr=effective_lr)
    elif _extra_groups:
        optimizer = optim.Adam([{"params": _opt_params}] + _extra_groups, lr=effective_lr)
    else:
        optimizer = optim.Adam(_opt_params, lr=effective_lr)

    # Epochen-Anzahl ---
    epochs = input_epoch
    print(f"   Epochen       : {epochs}")

    # LR-Scheduler (Task #77, v12b_lr): Cosine-Annealing ueber `T_max` Epochen,
    # `eta_min=0` (Standard von CosineAnnealingLR) -- die LR faellt bis Epoche
    # `T_max` gegen 0. Kein Scheduler (None) reproduziert exakt das alte
    # Verhalten (konstante LR).
    #
    # BERICHTIGUNG 2026-08-27: hier stand, ein frueher Stopp breche die Kurve
    # "einfach vorzeitig ab, das ist unproblematisch". Das verharmlost. T_max
    # hing bis hierher fest an `--epochs`, und mit Early Stopping (Patience 5)
    # endet ein Lauf typischerweise weit vor `--epochs`. Nachgerechnet (Faktor
    # (1 + cos(pi * t / T_max)) / 2): bei T_max = 100 und Stopp bei t = 15
    # liegt die LR noch bei 94,6 Prozent der Start-LR -- es hat faktisch KEIN
    # Annealing stattgefunden, der Lauf ist ein Lauf mit konstanter LR unter
    # anderem Namen. Erst bei T_max = 25 waere sie bis t = 15 auf 34,5 Prozent
    # gefallen. Der Sweep-Horizont (`--epochs`) und der Anneal-Horizont sind
    # also zwei verschiedene Groessen; `--lr-t-max` entkoppelt sie.
    #
    # `--lr-t-max` ungesetzt (Default None) = T_max ist `epochs`, also
    # bestandsidentisch -- KEIN stiller Default-Wechsel, nur die Warnung unten.
    lr_scheduler = None
    if lr_schedule == "cosine":
        cosine_t_max = lr_t_max if lr_t_max is not None else epochs
        if lr_t_max is not None:
            print(f"   Cosine-T_max  : {cosine_t_max} (--lr-t-max, entkoppelt von --epochs={epochs})")
        elif early_stop and epochs is not None and epochs > COSINE_TMAX_WARN_EPOCHS:
            print(f"   ⚠️  --lr-schedule cosine mit T_max=--epochs={epochs} UND aktivem Early "
                  f"Stopping (Patience 5): stoppt der Lauf frueh, ist die LR kaum gefallen "
                  f"(Faktor (1+cos(pi*t/T_max))/2 -- bei T_max={epochs} und Stopp bei Epoche 15 "
                  f"noch {(1 + math.cos(math.pi * 15 / epochs)) / 2:.1%} der Start-LR; zum "
                  f"Vergleich T_max={COSINE_TMAX_WARN_EPOCHS}: 34,5%). Ausweg: --lr-t-max auf "
                  f"den erwarteten Stopp-Horizont setzen oder --lr-schedule plateau nehmen.")
        # g2-b82/g2-b83 Stufe 2 (par.5b, Bau (b)): bei K > 0 versetzter Plan, K = 0 Bestand.
        lr_scheduler = build_cosine_scheduler(optimizer, cosine_t_max, lr_schedule_start_epoch)
        if lr_schedule_start_epoch:
            print(f"   Cosine-Versatz: Plan ab Epoche {split_lr_start_epoch(lr_schedule_start_epoch)[0] + 1} von T_max="
                  f"{cosine_t_max} (--lr-schedule-start-epoch {lr_schedule_start_epoch}), Start-LR "
                  f"{optimizer.param_groups[0]['lr']:.4g} = "
                  f"{cosine_lr_factor(split_lr_start_epoch(lr_schedule_start_epoch)[0], cosine_t_max):.4f} x "
                  f"{optimizer.param_groups[0]['initial_lr']:.4g}", flush=True)
    elif lr_schedule == "plateau":
        # Grob bis zum Plateau, dann feiner in der Zielregion (Nutzer-Anstoss
        # 2026-08-17). Adaptiv, braucht also den Horizont NICHT -- der Grund, warum
        # Cosine beim Cold Start ausfaellt: dessen T_max braucht einen geschaetzten
        # Anneal-Horizont (per --lr-t-max, sonst --epochs), und der
        # Saettigungspunkt eines Laufs von null ist unbekannt.
        # patience=2 ist bewusst KLEINER als die 5 Epochen des Early Stoppings --
        # sonst braeche der Lauf ab, bevor die LR je gesenkt wuerde. Greift die
        # Senkung, kommt wieder Fortschritt und der Early-Stop-Zaehler faellt zurueck.
        # factor/patience sind gaengige Startwerte, NICHT fuer dieses Projekt gemessen.
        lr_scheduler = optim.lr_scheduler.ReduceLROnPlateau(
            optimizer, mode="min", factor=0.5, patience=2)
    elif lr_schedule not in (None, "none"):
        print(f"   ⚠️  Unbekanntes --lr-schedule '{lr_schedule}' -- ignoriert (konstante LR).")
    if load_version:
        print(f"🔄 Warm-Start erkannt: Trainiere für {epochs} Epochen.")
    else:
        print(f"🆕 Neues Modell: Trainiere für {epochs} Epochen.")
    # --------------------------------------

    # 5. DIE SCHLEIFE
    mse_loss = nn.MSELoss()
    n_batches = len(dataloader)
    # g3-b10: Rest-Epoche bei Bruchteil in --lr-schedule-start-epoch (0 = keine Teilepoche, Bestand).
    _lr_frac = split_lr_start_epoch(lr_schedule_start_epoch)[1]
    _lr_partial_batches = 0
    if _lr_frac:
        if first_epoch_snapshots is not None or epoch_snapshots is not None:
            sys.exit("❌ --lr-schedule-start-epoch mit Bruchteil und --first-epoch-snapshots/--epoch-snapshots "
                     "sind nicht kombinierbar (die Schritte der Rest-Epoche waeren nicht die des Plans).")
        _lr_partial_batches = lr_start_partial_batches(_lr_frac, n_batches)
        print(f"   Rest-Epoche   : Bruchteil {_lr_frac:g} in --lr-schedule-start-epoch: Epoche 1 dieses Laufs "
              f"hat {_lr_partial_batches}/{n_batches} Batches (Rest hinter dem Zwischenstand bei "
              f"{n_batches - _lr_partial_batches} Batches), LR der Plan-Epoche "
              f"{split_lr_start_epoch(lr_schedule_start_epoch)[0] + 1}; danach ganze Epochen.", flush=True)
    if n_batches == 0:
        # Code-Review 2 (2026-10-02) Befund 5: mit drop_last=True ergibt ein Datensatz unter einer
        # Batchgroesse KEINE Batch; die Epochen-Mittel teilten danach durch null. Der Waechter oben
        # faengt nur 0 Zustaende.
        print(f"❌ Fehler: {len(dataset)} Trainings-Zustaende ergeben bei Batchgroesse {BATCH_SIZE} "
              f"und drop_last keine einzige Batch -- mehr Daten oder kleinere Batchgroesse.")
        return
    policy_history  = []
    epoch_history   = []   # je Epoche ein Datensatz -> Manifest (Nutzer 2026-08-17)
    value_history   = []
    points_history  = []
    # Task #28: nur befuellt, wenn --opp-points-head aktiv ist -- rein
    # informatives Logging/Checkpoint-Feld, NICHT Teil der Checkpoint-
    # Auswahl (siehe Kommentar an der `current_metric`-Stelle unten).
    opp_points_history = []
    # Task #35b: nur befuellt, wenn ranking_loss_weight>0 ist -- gleiches
    # Muster wie opp_points_history. NICHT Teil von
    # val_combined (siehe Kommentar an der current_metric-Stelle unten).
    ranking_loss_history = []
    val_ploss_history = []
    # Value/Points hatten bisher KEINEN Val-Split-Loss/R² -- nur der rohe
    # Trainings-Loss wurde reported (siehe TRAINING SUMMARY unten). Für den
    # Runden-Übergangs-Sampling-Vergleich (evaluations/STATUS.md, Phase-1-
    # Gate: points_forecast-Val-R² gegen die archivierte 0.2-0.3-Baseline)
    # braucht es einen echten Held-out-Wert -- Trainings-Loss allein sagt
    # nichts über Generalisierung aus.
    val_vloss_history = []
    val_pointsloss_history = []
    val_value_r2_history = []
    val_points_r2_history = []
    val_opp_pointsloss_history = []
    val_opp_points_r2_history = []
    # Task #35b: deskriptive paarweise Ranking-Accuracy auf dem Val-Split
    # (STATUS.md-Vorgabe) -- nur befuellt, wenn ranking_loss_weight>0.
    # NICHT Teil von val_combined/der Checkpoint-Auswahl (rein informativ,
    # gleiches Muster wie val_opp_pointsloss_history).
    val_ranking_acc_history = []
    # Task #34: Brier-Score von P(Sieg) gegen den echten Spielausgang -- die
    # ARM-UEBERGREIFEND vergleichbare Value-Kalibrierungskennzahl (siehe
    # Kommentar an der Berechnungsstelle im Val-Loop). Anders als
    # val_vloss/value_r2 gilt sie fuer 'tanh'- UND 'wdl'-Laeufe gleichermassen.
    val_brier_history = []
    plateau_window    = 5
    plateau_threshold = 0.01
    early_stop_patience = 5 if early_stop else 999999
    policy_plateau_since = None
    # Task #34 (2026-08-05, Nutzer-Vorschlag): DOPPELTES Early Stopping.
    # Bisher wurde NUR das Val-Policy-Plateau ueberwacht. Bei einem Lauf mit
    # FRISCH initialisiertem Value-Kopf (z.B. Wechsel tanh->wdl, Shape-
    # Mismatch beim Warm-Start) plateaut die warm gestartete Policy sofort,
    # waehrend der neue Value-Kopf noch lernt -- der Lauf stoppte damit
    # systematisch zu frueh (real beobachtet 2026-08-05: die v20_wdl-Arme
    # stoppten bei Epoche 15 mit einem 15 Epochen alten Kopf gegen eine ueber
    # 10 Generationen gereifte Kontrolle -- der Arena-Vergleich mass damit
    # nicht das ZIEL, sondern die Kopf-Reife).
    # Jetzt: Stop erst, wenn BEIDE Seiten plateauen. Value-Seite ueber den
    # BRIER-Score (arm-uebergreifend vergleichbar, existiert fuer tanh- UND
    # wdl-Arme; die rohen Value-Losses waeren es nicht).
    value_plateau_since = None
    stopped_early = False
    stop_reason = None
    total_history = []

    # Best-Checkpoint-Tracking: bisher wurde NUR der letzte Epochenstand
    # gespeichert, auch wenn Early Stopping (Patience-Fenster) erst einige
    # Epochen nach dem eigentlichen Optimum greift (siehe v8c: Minimum bei
    # Epoche 5, Stop typischerweise erst bei Epoche plateau_since+patience).
    # Bestes Modell nach GEWICHTETER Kombination aus Policy-/Value-/Points-
    # Val-Loss (Fallback Train-Loss ohne Val-Split), dieselbe Gewichtung wie
    # der Trainings-Loss selbst -- siehe Kommentar an der Vergleichsstelle
    # unten (Fund 8, Bugfixes.txt: reine Policy-Val-Loss-Auswahl ignorierte
    # den Value-Head, den erklärten Engpass dieser Session) -- zusätzlich als
    # *_best.pth/.onnx sichern.
    best_combined_metric = float("inf")
    best_epoch = None
    best_state_dict = None
    # Task #34 Audit: separater VALUE-optimaler Checkpoint (siehe Kommentar an
    # der Tracking-Stelle im Epoch-Loop).
    best_brier_metric = float("inf")
    best_brier_epoch = None
    best_brier_state_dict = None

    # ── Live-Plot (zusätzlich zur Textausgabe) ──────────────────────────────
    plot = None
    if show_plot:
        try:
            import matplotlib
            import matplotlib.pyplot as plt
            plt.ion()
            fig, (ax_top, ax_bot) = plt.subplots(2, 1, figsize=(8, 6), sharex=True)
            fig.suptitle(f"Training {version_name}")
            ax_top.set_ylabel("Policy Loss")
            ax_bot.set_ylabel("Value / Points Loss (Aux)")
            ax_bot.set_xlabel("Epoche")
            (line_policy,) = ax_top.plot([], [], label="Policy (Train)", color="tab:orange")
            (line_value,) = ax_bot.plot([], [], label="Value (Train)", color="tab:green")
            (line_points,) = ax_bot.plot([], [], label="Points (Train)", color="tab:purple")
            # Val-Kurven (gestrichelt, gleiche Farbe) -- der ganze Grund fuer
            # diese Ergaenzung: das v8-Overfitting (Value Train/Val-Verhaeltnis
            # 48.6x) war an der finalen Zahl allein erkennbar, aber NICHT, AB
            # WELCHER Epoche die Schere aufgeht -- nur sichtbar, wenn Train-
            # und Val-Kurve gemeinsam im Verlauf geplottet werden.
            (line_policy_val,) = ax_top.plot([], [], label="Policy (Val)", color="tab:orange", linestyle="--")
            (line_value_val,) = ax_bot.plot([], [], label="Value (Val)", color="tab:green", linestyle="--")
            (line_points_val,) = ax_bot.plot([], [], label="Points (Val)", color="tab:purple", linestyle="--")
            ax_top.legend(loc="upper right")
            ax_bot.legend(loc="upper right")
            plot = {
                "fig": fig, "ax": ax_top, "ax_bot": ax_bot,
                "line_policy": line_policy, "line_value": line_value, "line_points": line_points,
                "line_policy_val": line_policy_val, "line_value_val": line_value_val, "line_points_val": line_points_val,
                "plateau_line": None,
            }
        except Exception as e:
            print(f"⚠️  Live-Plot deaktiviert (kein Display?): {e}")
            plot = None

    # RSS/Commit stehen seit 2026-12-04 EINMAL je Epoche in der Zeitzeile nach der
    # Epochenzeile (Nutzer: die Batch-Position interessiert nicht). Vorher je N Batches
    # (MOSAIC_MEM_LOG_EVERY, entfallen). Ganz weglassen waere falsch: RAM ist in diesem
    # Projekt Engpass 2, ein Lauf belegt 15-19 GB von 32.

    epoch_count_done = 0
    # g2-b47: die Breite je Runde wird ueber das Feld `rounds` gewaehlt; eine Zeile ausserhalb
    # 1..5 bekaeme sonst still die Breite der naechsten Randrunde.
    if margin_form_sigma_by_round is not None:
        for _fs_name, _fs_ds in (("Trainingssatz", dataset), ("Val-Satz", val_dataset)):
            if _fs_ds is None:
                continue
            _fs_r = _fs_ds.rounds.view(-1).long()
            if bool(((_fs_r < 1) | (_fs_r > 5)).any()):
                sys.exit(f"❌ --margin-form-sigma-by-round: Runden ausserhalb 1..5 im {_fs_name}.")
    if margin_form_sigma_rounds is not None:
        print(f"🧪 g2-b47: weiches Form-Ziel des Margin-Kopfs, Glockenbreite R1..R5 = "
              f"{list(margin_form_sigma_rounds)} Punkte (Seite unveraendert).", flush=True)
    # g2-b49 (par.5d): Lehrer-Verteilungen einmal vorab rechnen, fuer Trainings- und Val-Satz
    # (beide Verluste lesen das Lehrer-Ziel, wie g2-b47 das weiche Ziel). Ohne Knopf kein Zugriff.
    _teacher_table = _teacher_val_table = None
    if margin_form_teacher is not None:
        from margin_form_teacher import attach_teacher_form, check_teacher_compatible
        from neural_net import build_model_from_checkpoint
        _t_ckpt = torch.load(str(_teacher_path), map_location=device, weights_only=False)
        _teacher, _ = build_model_from_checkpoint(_t_ckpt)
        _teacher.to(device)
        _t_err = check_teacher_compatible(_teacher, MARGIN_K_MIN, MARGIN_K_MAX, margin_target == "rest")
        if _t_err is None:
            from margin_form_teacher import check_teacher_output
            _t_err = check_teacher_output(_teacher, margin_form_teacher_output)
        if _t_err is not None:
            sys.exit(f"❌ --margin-form-teacher {margin_form_teacher}: {_t_err}")
        if int(_teacher.input_size) != int(dataset.input_size):
            sys.exit(f"❌ --margin-form-teacher {margin_form_teacher}: Eingangsbreite "
                     f"{_teacher.input_size}, Datensatz {dataset.input_size}.")
        _t0_teacher = time.time()
        # Gespeichertes Feld (PREREG_entity_round_result_heads.md par.7): Tabelle neben dem Cache
        # des jeweiligen Datensatzes, Schluessel u.a. ueber den SHA256 des Lehrer-Checkpoints.
        _teacher_store = {"teacher_sha256": _teacher_sha256, "k_min": MARGIN_K_MIN,
                          "k_max": MARGIN_K_MAX, "residual": margin_target == "rest"}
        _teacher_table, _t_frac, _t_info = attach_teacher_form(
            dataset, _teacher, margin_form_teacher_source, device, progress_every=100,
            store=_teacher_store, output=margin_form_teacher_output)
        print(f"🧪 g2-b49: Lehrer {margin_form_teacher} (Ausgang {margin_form_teacher_output}), "
              f"Quelle '{margin_form_teacher_source}', "
              f"mu {float(margin_form_teacher_mu):g}; Trainingssatz {_teacher_table.shape[0]:,} "
              f"Verteilungen, Anteil Zeilen mit Quelle {_t_frac:.4f} "
              f"({time.time() - _t0_teacher:.0f} s); Tabelle {_t_info['status']}: "
              f"{os.path.basename(_t_info['path'])}", flush=True)
        if margin_form_teacher_scope == "full":
            print("   Geltungsbereich 'full' (par.5b): Verlust je Zeile mu * Bestand (Seite + Form, "
                  "ohne Lehrer) + (1 - mu) * Kreuzentropie gegen die GANZE Lehrer-Verteilung.",
                  flush=True)
        else:
            print("   Geltungsbereich 'form' (Bestand): Lehrer nur im Form-Term, auf die "
                  "eingetretene Seite beschnitten.", flush=True)
        if val_dataset is not None:
            _teacher_val_table, _tv_frac, _tv_info = attach_teacher_form(
                val_dataset, _teacher, margin_form_teacher_source, device, progress_every=100,
                store=_teacher_store, output=margin_form_teacher_output)
            print(f"   Val-Satz: {_teacher_val_table.shape[0]:,} Verteilungen, Anteil mit Quelle "
                  f"{_tv_frac:.4f}; Tabelle {_tv_info['status']}: "
                  f"{os.path.basename(_tv_info['path'])}", flush=True)
        del _teacher, _t_ckpt
    # g3 Faktor C: Form-Ziel aus der Suche. Gleiche Schiene wie der Lehrer (g2-b49): Verweis je
    # Zeile am Datensatz, Tabelle (lazy: Glocke je Batch) im LossSetup, eigene Val-Tabelle.
    _form_mu = None if margin_form_teacher is None else margin_form_teacher_mu
    if margin_form_search_mu is not None:
        from search_margin_form import attach_search_form
        _form_mu = margin_form_search_mu
        _teacher_table, _s_frac = attach_search_form(
            dataset, MARGIN_K_MIN, MARGIN_K_MAX, margin_target == "rest")
        print(f"🧪 g3 Faktor C: Form-Ziel aus der Suche, mu {float(_form_mu):g} (Gewicht des echten "
              f"Endes), Glocke aus root_margin_mean/-sq_mean; Anteil Trainingszeilen mit Momenten "
              f"{_s_frac:.4f} (Rest: reines Partie-Ende).", flush=True)
        if val_dataset is not None:
            _teacher_val_table, _sv_frac = attach_search_form(
                val_dataset, MARGIN_K_MIN, MARGIN_K_MAX, margin_target == "rest")
            print(f"   Val-Satz: Anteil Zeilen mit Momenten {_sv_frac:.4f}.", flush=True)
    # Die Verlust-Knoepfe einmal buendeln (siehe `LossSetup`): sie aendern
    # sich innerhalb eines Laufs nicht, und beide Durchgaenge brauchen sie.
    _loss_setup = LossSetup(
        destretch_a=destretch_a, destretch_b=destretch_b,
        wdl_bootstrap_destretch=wdl_bootstrap_destretch,
        wdl_hard_only=wdl_hard_only, wdl_label_smooth=wdl_label_smooth,
        ranking_loss_weight=ranking_loss_weight, exclude_round5=exclude_round5,
        value_weight=effective_value_weight, points_weight=effective_points_weight,
        moon_loss_weight=moon_loss_weight,
        surprise_alpha=surprise_alpha,
        surprise_confidence_min=surprise_confidence_min,
        policy_certainty=(None if policy_certainty_measure is None
                          else (policy_certainty_measure, float(policy_certainty_alpha))),
        mse_loss=mse_loss,
        margin_log_scale=margin_log_scale,
        margin_threshold_weight=(margin_threshold_weight if margin_thresholds else 0.0),
        margin_dist=((MARGIN_K_MIN, MARGIN_K_MAX, margin_target == "rest")
                     if value_head == "margin" else None),
        loss_weights=loss_weights,
        margin_round_blocks=margin_round_blocks,
        margin_form_sigma_by_round=margin_form_sigma_rounds,
        margin_form_teacher=((_teacher_table, float(_form_mu))
                             if _teacher_table is not None else None),
        margin_form_teacher_scope=margin_form_teacher_scope,
        role_weights=role_weights,
    )
    # g2-b49: die Validierung liest die Tabelle des Val-Satzes; ohne Lehrer dasselbe Objekt.
    _val_loss_setup = _loss_setup
    if _teacher_table is not None:
        import dataclasses as _dc
        _val_loss_setup = _dc.replace(
            _loss_setup, margin_form_teacher=((_teacher_val_table, float(_form_mu))
                                              if _teacher_val_table is not None else None))
    # ── Zwischenstand je Epoche und Wiederaufnahme (resume_path()) ──────────
    # Alles, was die Schleife von Epoche zu Epoche traegt, steht in diesen
    # Listen und Skalaren. Die Listen werden IN PLACE befuellt (lst[:] = ...),
    # damit die lokalen Namen weiter auf dieselben Objekte zeigen.
    _resume_lists = {
        "policy_history": policy_history, "epoch_history": epoch_history,
        "value_history": value_history, "points_history": points_history,
        "opp_points_history": opp_points_history,
        "ranking_loss_history": ranking_loss_history, "total_history": total_history,
        "val_ploss_history": val_ploss_history, "val_vloss_history": val_vloss_history,
        "val_pointsloss_history": val_pointsloss_history,
        "val_value_r2_history": val_value_r2_history, "val_points_r2_history": val_points_r2_history,
        "val_opp_pointsloss_history": val_opp_pointsloss_history,
        "val_opp_points_r2_history": val_opp_points_r2_history,
        "val_ranking_acc_history": val_ranking_acc_history,
        "val_brier_history": val_brier_history,
    }
    # Fingerabdruck des Rezepts: Daten (Zahl der Batches/Zuege/Val-Zuege,
    # Eingangsbreite), Netzform und alle Knoepfe, die den Verlauf aendern.
    _resume_fingerprint = {
        "version_name": version_name, "load_version": load_version, "epochs": epochs,
        "lr": effective_lr, "lr_schedule": lr_schedule, "lr_t_max": lr_t_max, "seed": seed,
        "encoder": model_encoder, "value_head": value_head, "hidden_size": hs,
        "value_target_variant": value_target_variant, "value_target_lambda": value_target_lambda,
        **({"value_target_lambda_by_round": value_target_lambda_by_round}
           if value_target_lambda_by_round is not None else {}),
        "value_weight": effective_value_weight, "points_weight": effective_points_weight,
        "moon_loss_weight": moon_loss_weight,
        "surprise_alpha": surprise_alpha, "surprise_confidence_min": surprise_confidence_min,
        "select_by_brier": bool(select_by_brier),
        "early_stop": bool(early_stop), "file_list": file_list, "val_frac": val_frac,
        "n_batches": n_batches, "num_samples": len(dataset),
        "num_val_samples": len(val_dataset) if val_dataset is not None else 0,
        "input_size": dataset.input_size, "num_actions": NUM_ACTIONS, "batch_size": BATCH_SIZE,
    }
    # E2-Arm: nur mit Knopf im Fingerabdruck -- ein Zwischenstand von vor dem
    # Einbau bleibt fortsetzbar, ein E2-Zwischenstand passt nie zu einem Lauf ohne.
    if margin_thresholds:
        _resume_fingerprint["margin_thresholds"] = True
        _resume_fingerprint["margin_threshold_weight"] = margin_threshold_weight
    # Ast M: nur mit Margin-Kopf im Fingerabdruck (value_head steht schon drin).
    if value_head == "margin":
        _resume_fingerprint["margin_target"] = margin_target
        _resume_fingerprint["margin_leaf_mode"] = margin_leaf_mode
        if float(margin_value_subsample_q) != 1.0:  # M1c; q = 1 laesst den Abdruck wie bisher
            _resume_fingerprint["margin_value_subsample_q"] = float(margin_value_subsample_q)
        if margin_value_subsample_q_by_round is not None:
            _resume_fingerprint["margin_value_subsample_q_by_round"] = list(margin_value_subsample_q_by_round)
        if margin_form_sigma is not None:  # g2-b47; ohne Knopf bleibt der Abdruck wie bisher
            _resume_fingerprint["margin_form_sigma"] = float(margin_form_sigma)
        if margin_form_sigma_by_round is not None:
            _resume_fingerprint["margin_form_sigma_by_round"] = list(margin_form_sigma_by_round)
        if margin_value_subsample_unit != "row":  # g2-b31; 'row' laesst den Abdruck wie bisher
            _resume_fingerprint["margin_value_subsample_unit"] = margin_value_subsample_unit
        _resume_fingerprint["margin_k_range"] = [MARGIN_K_MIN, MARGIN_K_MAX]
    # Rollengewichte: nur abweichend vom Default im Fingerabdruck (Muster E2); value_weight und
    # points_weight stehen schon drin.
    if float(policy_weight) != 1.0:
        _resume_fingerprint["policy_weight"] = float(policy_weight)
    if opp_points_weight is not None:
        _resume_fingerprint["opp_points_weight"] = float(opp_points_weight)
    if towers:  # g2-b35, nur bei Tuermen (Zwischenstaende gemeinsamer Laeufe passen weiter)
        _resume_fingerprint["entity_architecture"] = entity_architecture
        _resume_fingerprint["towers_phase"] = int(towers_phase)
        _resume_fingerprint["towers_value_width"] = _towers_value_width_eff
        _resume_fingerprint["towers_value_init"] = towers_value_init
        # g2-b11: nur wenn gesetzt (Zwischenstaende von g2-b35..b38 bleiben fortsetzbar).
        if towers_value_head_hidden is not None:
            _resume_fingerprint["towers_value_head_hidden"] = int(towers_value_head_hidden)
    _resume_fingerprint.update(_followup_knobs)  # par.5c-par.5e, nur gesetzte Knoepfe
    # par.4k: nur mit Knopf im Fingerabdruck (Muster E2), Zwischenstaende von fixed-Laeufen passen.
    if loss_weighting != "fixed":
        _resume_fingerprint["loss_weighting"] = loss_weighting
    # par.4k A1/A2: nur mit Knopf (Muster E2), Zwischenstaende ohne Bloecke bleiben fortsetzbar.
    if margin_round_blocks != "none":
        _resume_fingerprint["margin_round_blocks"] = margin_round_blocks
    # g2-b13 Weg B: nur mit Knopf (Muster E2), Zwischenstaende ohne Knopf bleiben fortsetzbar.
    if input_rescale_v1:
        _resume_fingerprint["input_rescale"] = INPUT_RESCALE_V1
    # Code-Review 2 (2026-10-02) Befund 6: diese Knoepfe aendern Verlust oder Kopfform, standen aber
    # nicht im Fingerabdruck -- ein Resume mit geaenderten Verlust-Knoepfen blieb unbemerkt. Nach dem
    # E2-Muster nur, wenn sie vom Default abweichen: Zwischenstaende von Laeufen mit Defaults bleiben
    # fortsetzbar, jede Abweichung muss beim Resume uebereinstimmen.
    for _knob, _value, _default in (
            ("wdl_hard_only", bool(wdl_hard_only), False),
            ("wdl_label_smooth", wdl_label_smooth, 0.0),
            ("wdl_bootstrap_destretch", bool(wdl_bootstrap_destretch), False),
            ("destretch_a", destretch_a, 0.0051), ("destretch_b", destretch_b, 1.9269),
            ("exclude_round5", bool(exclude_round5), False),
            ("points_dist_bins", points_dist_bins, None),
            ("reinit_points_head", bool(reinit_points_head), False),
            ("opp_points_head", bool(opp_points_head), False),
            ("ranking_loss_weight", ranking_loss_weight, 0.0),
            ("moon_head", bool(moon_head), False),
            ("head_warmstart", bool(head_warmstart), True),
            ("moon_target_source", moon_target_source, "label")):
        if _value != _default:
            _resume_fingerprint[_knob] = _value
    # PREREG_v35_window.md par.16: Gewichtsmittelung. Nach dem E2-Muster nur mit Knopf im
    # Fingerabdruck; decay und from_epoch definieren den Arm nur, wenn gemittelt wird.
    weight_averager = None
    if weight_average != "none":
        _resume_fingerprint["weight_average"] = weight_average
        _resume_fingerprint["weight_average_decay"] = weight_average_decay
        _resume_fingerprint["weight_average_from_epoch"] = weight_average_from_epoch
        # par.16b: nur mit Knopf im Fingerabdruck, damit Zwischenstaende von `final`-Laeufen passen.
        if weight_average_select != "final":
            _resume_fingerprint["weight_average_select"] = weight_average_select
        weight_averager = WeightAverager(weight_average, weight_average_decay, weight_average_from_epoch,
                                         weight_average_select)
    start_epoch = 0
    if _resume is not None:
        # g2-b13: --resume mit abweichender Eingangsfassung bricht ab (anders als --load,
        # wo none -> v1 erlaubt ist): ein Zwischenstand wird nur in DERSELBEN Fassung
        # fortgesetzt. Quelle ist der Marker im gespeicherten state_dict, nicht nur das
        # Feld; der Fingerabdruck unten prueft dasselbe noch einmal ueber das Rezept.
        _err = input_rescale_resume_error(_resume, input_rescale_v1)
        if _err is not None:
            sys.exit(f"❌ --resume: {_err}")
        check_resume_fingerprint(_resume["fingerprint"], _resume_fingerprint)
        model.load_state_dict({k: v.to(device) for k, v in _resume["model_state"].items()})
        optimizer.load_state_dict(_resume["optimizer_state"])
        if margin_log_scale is not None:
            # E2-Arm: Stand der Rundenskalen; der Fingerabdruck oben garantiert,
            # dass der Zwischenstand aus einem E2-Lauf stammt.
            with torch.no_grad():
                margin_log_scale.copy_(_resume["margin_log_scale"].to(device))
        if loss_weights is not None:
            # par.4k: Stand der s; der Fingerabdruck garantiert denselben Arm.
            loss_weights.load_state_dict(_resume["loss_weights"])
        if lr_scheduler is not None and _resume.get("lr_scheduler_state") is not None:
            lr_scheduler.load_state_dict(_resume["lr_scheduler_state"])
        for _k, _lst in _resume_lists.items():
            _lst[:] = _resume["lists"][_k]
        best_combined_metric = _resume["best_combined_metric"]
        best_epoch = _resume["best_epoch"]
        best_state_dict = _resume["best_state_dict"]
        best_brier_metric = _resume["best_brier_metric"]
        best_brier_epoch = _resume["best_brier_epoch"]
        best_brier_state_dict = _resume["best_brier_state_dict"]
        policy_plateau_since = _resume["policy_plateau_since"]
        value_plateau_since = _resume["value_plateau_since"]
        if weight_averager is not None:
            weight_averager.load_state(_resume.get("weight_average"), model, device)
        # Zufallszustaende NACH dem Datenaufbau zuruecksetzen: der DataLoader
        # zieht seinen Shuffle-Seed je Epoche aus dem globalen torch-RNG, die
        # Batch-Reihenfolge der Fortsetzung entspricht so der eines
        # ununterbrochenen Laufs.
        torch.set_rng_state(_resume["rng"]["torch"])
        if torch.cuda.is_available() and _resume["rng"].get("cuda") is not None:
            torch.cuda.set_rng_state_all(_resume["rng"]["cuda"])
        random.setstate(_resume["rng"]["python"])
        start_epoch = int(_resume["epochs_done"])
        epoch_count_done = start_epoch
        print(f"🔁 Fortsetzung ab Epoche {start_epoch + 1}/{epochs} "
              f"(bisher {_prev_wall_s:.0f} s Wanduhr in {len(_prev_segments)} Segment(en); "
              f"bestes val_combined Epoche {best_epoch}, bester Brier Epoche {best_brier_epoch})")
        if start_epoch >= epochs:
            print("   Alle Epochen lagen schon vor -- es folgen nur Zusammenfassung, Speichern und Export.")
    # Falls die Schleife gar nicht laeuft (Fortsetzung nach der letzten Epoche),
    # braucht der Abschluss unten den letzten Epochenwert aus der Historie.
    epoch_ploss = policy_history[-1] if policy_history else None
    _segment_started = datetime.now().isoformat(timespec="seconds")

    # --loader-threads (2026-12-03): Intra-Op-Pool der CPU erst HIER verkleinern, nach Daten-
    # aufbau, Modellbau und Warmstart -- ab hier rechnet die CPU nur noch Kopier-/Index-
    # Operationen des Laders (get_batch, SparsePolicies._rows_dense, pin_memory), deren Ergebnis
    # nicht von der Thread-Zahl abhaengt. Anlass: `cpu_s / wanduhr_s` der fast-loader-Laeufe
    # liegt bei rund 5 bis 6 (Manifeste, threads = 6), der Pool konkurriert mit dem CPU-Auftrag
    # daneben. None = Bestand (torch-Default).
    if loader_threads is not None:
        _threads_before = torch.get_num_threads()
        torch.set_num_threads(int(loader_threads))
        print(f"   Lader-Threads : {_threads_before} -> {torch.get_num_threads()} (--loader-threads)")
    if prefetch_batches:
        print(f"   Prefetch      : {prefetch_batches} Batches im Hintergrund-Thread (--prefetch-batches)")

    # Startpunkt der Epochen DIESES Segments: nach --resume zaehlen nur die hier
    # gelaufenen Epochen in den Mittelwert der ETA.
    _t_epochs_start = time.time()
    for epoch in range(start_epoch, epochs):
        epoch_count_done = epoch + 1
        # M1c (par.4j): Stichprobe der Zustaende je Partie fuer den Margin-Wertverlust,
        # je Epoche neu aus (Partie, Epoche, Seed). Bei q = 1 kein Aufruf: Batch-Tupel
        # und Verlust bleiben bitgleich zum Bestand.
        if value_head == "margin" and margin_value_subsample_q_by_round is not None:
            _sub_frac = dataset.set_value_subsample_epoch_by_round(
                margin_value_subsample_q_by_round, epoch, 0 if seed is None else int(seed))
            print(f"🧪 Epoche {epoch + 1}: Margin-Wertverlust auf {_sub_frac*100:.2f}% der "
                  f"Trainingszeilen (R1..R5 = {margin_value_subsample_q_by_round}, "
                  f"{int(dataset.game_index[-1]) + 1:,} rekonstruierte Partien)", flush=True)
        elif value_head == "margin" and margin_value_subsample_period is not None:
            # g2-b31: Partie-Ebene, jede Partie in genau jeder period-ten Epoche mit allen Zeilen.
            _sub_frac = dataset.set_value_subsample_epoch_by_game(
                margin_value_subsample_period, epoch, 0 if seed is None else int(seed))
            print(f"🧪 Epoche {epoch + 1}: Margin-Wertverlust auf {_sub_frac*100:.2f}% der "
                  f"Trainingszeilen (Einheit Partie, q = {margin_value_subsample_q}, jede Partie "
                  f"in jeder {margin_value_subsample_period}. Epoche, "
                  f"{int(dataset.game_index[-1]) + 1:,} rekonstruierte Partien)", flush=True)
        elif value_head == "margin" and float(margin_value_subsample_q) < 1.0:
            _sub_frac = dataset.set_value_subsample_epoch(
                float(margin_value_subsample_q), epoch, 0 if seed is None else int(seed))
            print(f"🧪 Epoche {epoch + 1}: Margin-Wertverlust auf {_sub_frac*100:.2f}% der "
                  f"Trainingszeilen (q = {margin_value_subsample_q}, "
                  f"{int(dataset.game_index[-1]) + 1:,} rekonstruierte Partien)", flush=True)
        # g2-b42 (par.5c): Zwischenstaende innerhalb der ersten Epoche (nur Epochenindex 0; nach
        # --resume ab Epoche 2 also nicht mehr). Gleiche Felder wie die Epochenstaende darunter,
        # Speichern ohne Zufallszug: die Epochen selbst bleiben bitgleich zum Lauf ohne Knopf.
        # g2-b81 bis g2-b85, Bau (a): `--epoch-snapshots` haengt denselben Haken in JEDE Epoche.
        # Felder wie beim Bestand: "epochs" = fertige Epochen davor (Epoche 1 -> 0, wie bisher),
        # "first_epoch_fraction" = Anteil INNERHALB der Epoche "snapshot_epoch" (1-basiert; das
        # Feld kommt nur mit dem neuen Schalter dazu, die Bestandsstaende bleiben feldgleich).
        _after_step = None
        _snap_fracs = None
        if first_epoch_snapshots is not None and epoch == 0:
            _snap_fracs = first_epoch_snapshots
            _snap_extra = {}
        elif epoch_snapshots is not None:
            _snap_fracs = epoch_snapshots
            _snap_extra = {"snapshot_epoch": int(epoch + 1)}
        if _snap_fracs is not None:
            _snap_steps = first_epoch_snapshot_steps(_snap_fracs, n_batches)

            def _after_step(done, _steps=_snap_steps, _extra=_snap_extra, _ep=epoch):
                _f = _steps.get(done)
                if _f is None:
                    return
                _sp = MODELS_DIR / epoch_snapshot_name(version_name, _ep + 1, _f)
                if _sp.exists() and not overwrite_model:
                    sys.exit(f"❌ Zwischenstand {_sp.name} liegt schon vor -- Abbruch (kein Ueberschreiben).")
                save_checkpoint_atomic({
                    "model_state": {k: v.detach().cpu() for k, v in model.state_dict().items()},
                    "version": version_name, "epochs": int(_ep), "is_epoch_snapshot": True,
                    "first_epoch_fraction": float(_f), "batches_done": int(done), **_extra,
                    "input_size": dataset.input_size, "num_actions": NUM_ACTIONS, "hidden_size": hs,
                    "num_val_games": len(val_dataset) if val_dataset is not None else 0,
                    "batch_size": BATCH_SIZE,
                    "timestamp": datetime.now().isoformat(timespec="seconds"),
                    "input_rescale": _input_rescale_field,
                    **({"entity_architecture": entity_architecture, "towers_phase": int(towers_phase),
                        VALUE_WIDTH_FIELD: int(model.value_width), "towers_value_init": towers_value_init}
                       if towers else {}),
                }, _sp)
                print(f"💾 Zwischenstand Epoche {_ep + 1} bei {_f:g} ({done:,}/{n_batches:,} Batches): "
                      f"{_sp.name}", flush=True)
        # g3-b10: Bruchteil in --lr-schedule-start-epoch: die ERSTE Epoche dieses Laufs ist die Rest-
        # Epoche hinter dem Zwischenstand (LR der Plan-Epoche floor(K)+1, konstant), alle weiteren ganz.
        _n_ep = _lr_partial_batches if (epoch == 0 and _lr_partial_batches) else n_batches
        _t = _train_one_epoch(
            model, dataloader, dataset, optimizer, device, encoder,
            n_batches, epoch, _loss_setup,
            prefetch_batches=prefetch_batches, loader_threads=loader_threads,
            after_step=_after_step,
            **({"max_batches": _n_ep} if _n_ep != n_batches else {}),
        )
        t_loss = _t["t_loss"]
        t_ploss = _t["t_ploss"]
        t_vloss = _t["t_vloss"]
        t_pointsloss = _t["t_pointsloss"]
        t_opp_pointsloss = _t["t_opp_pointsloss"]
        t_rankingloss = _t["t_rankingloss"]
        epoch_marginloss = _t["t_marginloss"] / _n_ep  # E2-Arm, 0 ohne Knopf

        epoch_ploss = t_ploss / _n_ep
        epoch_vloss = t_vloss / _n_ep
        epoch_pointsloss = t_pointsloss / _n_ep
        epoch_opp_pointsloss = t_opp_pointsloss / _n_ep
        epoch_rankingloss = t_rankingloss / _n_ep
        epoch_tloss = t_loss / _n_ep
        policy_history.append(epoch_ploss)
        value_history.append(epoch_vloss)
        points_history.append(epoch_pointsloss)
        opp_points_history.append(epoch_opp_pointsloss)
        ranking_loss_history.append(epoch_rankingloss)
        total_history.append(epoch_tloss)

        # ── Validierung (Policy + Value + Points) auf dem NIE trainierten
        # Datei-Split. R² (nicht bloß MSE) je Kopf: 1 - SS_res/SS_tot über
        # den GESAMTEN Val-Split (nicht Mittel über Batch-R²s -- R² ist eine
        # globale Kennzahl, die von der Gesamtvarianz des Val-Sets abhängt,
        # ein Batch-Mittel würde das verzerren). SS_tot/SS_res daher als
        # laufende Summen über alle Batches akkumuliert, R² erst danach
        # einmalig berechnet.
        _v = _validate_one_epoch(
            model, val_dataloader, val_dataset, device, encoder, _val_loss_setup,
        )
        epoch_val_ploss = _v["epoch_val_ploss"]
        epoch_val_vloss = _v["epoch_val_vloss"]
        epoch_val_pointsloss = _v["epoch_val_pointsloss"]
        epoch_val_value_r2 = _v["epoch_val_value_r2"]
        epoch_val_points_r2 = _v["epoch_val_points_r2"]
        epoch_val_opp_pointsloss = _v["epoch_val_opp_pointsloss"]
        epoch_val_opp_points_r2 = _v["epoch_val_opp_points_r2"]
        epoch_val_ranking_acc = _v["epoch_val_ranking_acc"]
        epoch_val_brier = _v["epoch_val_brier"]
        epoch_val_margin_loss = _v["epoch_val_margin_loss"]  # E2-Arm, None ohne Knopf
        epoch_val_round_blocks = _v["epoch_val_round_blocks"]  # A1/A2, None ohne Knopf
        val_ploss_history.append(epoch_val_ploss)
        val_vloss_history.append(epoch_val_vloss)
        val_pointsloss_history.append(epoch_val_pointsloss)
        val_value_r2_history.append(epoch_val_value_r2)
        val_points_r2_history.append(epoch_val_points_r2)
        val_opp_pointsloss_history.append(epoch_val_opp_pointsloss)
        val_opp_points_r2_history.append(epoch_val_opp_points_r2)
        val_ranking_acc_history.append(epoch_val_ranking_acc)
        val_brier_history.append(epoch_val_brier)

        # Fund 8 (externer Hinweis, Bugfixes.txt Abschnitt C): "bestes Modell"
        # wurde bisher NUR nach Policy-Val-Loss gewählt -- der Value-Head
        # (dieser Session zentraler Engpass) lief dabei unbeachtet mit, ein
        # Checkpoint konnte also als "best" markiert werden, waehrend der
        # Value-Head an genau diesem Punkt bereits schlechter war als an
        # einem anderen Epochenstand. Fix: dieselbe gewichtete Kombination
        # wie der Trainings-Loss selbst (`p_loss + VALUE_WEIGHT*v_loss +
        # POINTS_WEIGHT*points_loss`), nur auf den Val-Metriken -- "best"
        # bedeutet jetzt "bestes GESAMTZIEL", nicht mehr "bestes Policy-Val
        # allein". Fallback (kein Val-Split) nutzt dieselbe Formel auf den
        # Trainings-Losses, konsistent mit dem bisherigen Fallback-Muster.
        #
        # Task #28 (PREREG_task28_aggression.md "Minimal-invasiver Zuschnitt"
        # Punkt 2): der opp-Punkte-Loss geht BEWUSST NICHT in `current_metric`
        # ein, obwohl er mit POINTS_WEIGHT in den Trainings-`loss` einfliesst
        # (siehe oben) -- `val_combined` bleibt dieselbe GROESSE wie vor
        # diesem Task, Checkpoints aus Laeufen MIT und OHNE --opp-points-head
        # bleiben damit anhand dieser Metrik vergleichbar (sonst waeren
        # --opp-points-head-Laeufe stillschweigend auf einer anderen Skala
        # ausgewaehlt worden als alle Alt-Laeufe).
        #
        # Task #34 (STATUS.md "Achtung val_combined"): bei `--value-head wdl`
        # ist `epoch_val_vloss` eine Kreuzentropie (~0.65-0.69 auf binaerem
        # Ausgang) statt der bisherigen MSE (~0.03 auf dem weichen Ziel) --
        # FAKTOR ~22 unterschiedliche EINHEIT. `current_metric`/`val_combined`
        # bleibt dadurch NUR ARM-INTERN sinnvoll (zur Checkpoint-Auswahl
        # INNERHALB eines Laufs) -- ein direkter Zahlenvergleich
        # `val_combined(tanh-Lauf)` vs. `val_combined(wdl-Lauf)` ist UNGUELTIG
        # (vergleicht nicht dieselbe Groesse, exakt dasselbe Muster wie beim
        # `--value-weight`-Sweep, [[feedback-preregister-decision-metric]]).
        # Die arm-uebergreifend vergleichbare Kennzahl ist `epoch_val_brier`
        # (siehe Berechnung im Val-Loop oben) -- NICHT Teil von
        # `current_metric`, nur separat geloggt/gespeichert.
        # Task #34 (2026-08-05): `--select-by-brier` ersetzt den VALUE-Term durch
        # den Brier-Score. Grund: bei WDL-Armen ist `epoch_val_vloss` eine BCE
        # (~0,6) statt einer MSE (~0,03) -- der Term ist damit entweder
        # vernachlaessigbar (kleines value_weight) oder dominiert (grosses), und
        # die Auswahl faellt real auf Epoche 1, also einen praktisch
        # untrainierten frischen Kopf (beobachtet 2026-08-05). Der Brier liegt
        # fuer BEIDE Kopfarten im selben Wertebereich (~0,2) und macht den Term
        # wieder sinnvoll gewichtet. Default AUS -> byte-identisches Verhalten.
        value_term_val = epoch_val_brier if (select_by_brier and epoch_val_brier is not None) else epoch_val_vloss
        if epoch_val_ploss is not None:
            current_metric = epoch_val_ploss + effective_value_weight * value_term_val + effective_points_weight * epoch_val_pointsloss
        else:
            current_metric = epoch_ploss + effective_value_weight * epoch_vloss + effective_points_weight * epoch_pointsloss
        if current_metric < best_combined_metric:
            best_combined_metric = current_metric
            best_epoch = epoch + 1
            best_state_dict = {k: v.detach().cpu().clone() for k, v in model.state_dict().items()}

        # Task #34 Audit 2026-08-05: der VALUE-optimale Checkpoint existierte
        # bisher nie als Datei. Beobachtet (t34-Laeufe): der WDL-Brier ist bei
        # Epoche ~3 minimal (0,1990) und steigt danach MONOTON (0,2030 bei
        # E15) -- fortgesetztes Policy-Training erodiert den Value-Fit. Die
        # val_combined-Auswahl kann das nie einfangen, weil der Policy-Term
        # (~1,16) den Brier-Term (~0,2*w) IMMER dominiert -- auch mit
        # --select-by-brier faellt die Wahl auf das Policy-Optimum (E1).
        # Daher zusaetzlich den brier-besten Zustand festhalten (nur Tracking,
        # aendert Auswahl/Verhalten nicht; gespeichert wird am Trainingsende
        # als `_brierbest`, nur falls von final/best verschieden).
        if epoch_val_brier is not None and epoch_val_brier < best_brier_metric:
            best_brier_metric = epoch_val_brier
            best_brier_epoch = epoch + 1
            best_brier_state_dict = {k: v.detach().cpu().clone() for k, v in model.state_dict().items()}

        # ── Gewichtsmittelung (PREREG_v35_window.md par.16, --weight-average) ──
        # Das Mittel wird NACH der Epoche fortgeschrieben und dann mit derselben
        # Val-Funktion gemessen. BN-Statistik hier = gemittelte Buffer (die
        # Neuschaetzung kostet einen Lauf ueber den Trainingsanteil und kommt nur
        # einmal am Ende). Die zusaetzliche Validierung laeuft unter
        # `preserved_rng`, damit der Trainingspfad dem Lauf ohne Knopf gleicht
        # (Begruendung im Modulkopf von weight_average.py). Kosten: eine weitere
        # Validierung je gemittelter Epoche (HERLEITUNG: rund +10 % Trainingszeit).
        # Nur Mitschrift, keine Rueckwirkung auf Auswahl, Plateau oder Scheduler.
        _avg_val = None
        _avg_val_combined = None
        if weight_averager is not None and weight_averager.update(model, epoch + 1):
            with preserved_rng():
                _avg_val = _validate_one_epoch(
                    weight_averager.model, val_dataloader, val_dataset, device, encoder, _val_loss_setup,
                )
                # par.16b: Brier mitschreiben; bei --weight-average-select brierbest den Stand
                # festhalten, wenn er streng besser ist (CPU-Kopie, kein RNG-Zug).
                weight_averager.observe_val_brier(_avg_val["epoch_val_brier"], epoch + 1)
            if _avg_val["epoch_val_ploss"] is not None:
                _avg_value_term = (_avg_val["epoch_val_brier"]
                                   if (select_by_brier and _avg_val["epoch_val_brier"] is not None)
                                   else _avg_val["epoch_val_vloss"])
                _avg_val_combined = (_avg_val["epoch_val_ploss"] + effective_value_weight * _avg_value_term
                                     + effective_points_weight * _avg_val["epoch_val_pointsloss"])

        # ── Plateau-Erkennung (auf Val-Policy-Loss wenn vorhanden, sonst
        # Fallback auf Train-Loss) ───────────────────────────────────────────
        # WARUM Val statt Train: v8b zeigte, dass die Train-Policy-Loss noch
        # bis Epoche 56 weiter sank, waehrend die Val-Policy-Loss bereits ab
        # ~Epoche 15-18 ihr Minimum hatte und danach durchgehend STIEG (2.2 ->
        # 2.67) -- Train-Loss-Plateau-Erkennung haette das nie bemerkt, weil
        # sie ja gar nicht plateaut, sondern normal weiter faellt. `rel < 0`
        # (Val-Loss steigt) unterschreitet plateau_threshold automatisch und
        # loest Early Stopping korrekt aus, auch wenn "PLATEAU" fuer einen
        # tatsaechlich divergierenden Verlauf untertrieben ist.
        has_val_ploss = val_dataloader is not None
        plateau_series = val_ploss_history if has_val_ploss else policy_history
        plateau_marker = ""
        policy_plateaued = False
        if len(plateau_series) >= plateau_window * 2:
            recent   = sum(plateau_series[-plateau_window:]) / plateau_window
            previous = sum(plateau_series[-plateau_window*2:-plateau_window]) / plateau_window
            rel = (previous - recent) / previous if previous > 0 else 0
            if rel < plateau_threshold:
                policy_plateaued = True

        plateau_label = "VAL-POLICY-PLATEAU" if has_val_ploss else "POLICY-PLATEAU"
        if policy_plateaued:
            if policy_plateau_since is None:
                policy_plateau_since = epoch + 1
            plateau_marker = f"  🟡 {plateau_label}"
        else:
            policy_plateau_since = None      # Plateau muss zusammenhaengen

        # ── Value-Plateau (Task #34): identische Fensterlogik auf dem Brier ──
        brier_series = [b for b in val_brier_history if b is not None]
        value_plateaued = False
        if len(brier_series) >= plateau_window * 2:
            b_recent   = sum(brier_series[-plateau_window:]) / plateau_window
            b_previous = sum(brier_series[-plateau_window*2:-plateau_window]) / plateau_window
            b_rel = (b_previous - b_recent) / b_previous if b_previous > 0 else 0
            if b_rel < plateau_threshold:
                value_plateaued = True
        elif not brier_series:
            value_plateaued = True           # kein Brier messbar -> Bestandsverhalten
        if value_plateaued:
            if value_plateau_since is None:
                value_plateau_since = epoch + 1
            plateau_marker += "  🟠 VALUE-PLATEAU"
        else:
            value_plateau_since = None

        # ── Live-Plot aktualisieren (zusätzlich zur Textzeile unten) ────────
        if plot is not None:
            try:
                xs = list(range(1, len(total_history) + 1))
                plot["line_policy"].set_data(xs, policy_history)
                plot["line_value"].set_data(xs, value_history)
                plot["line_points"].set_data(xs, points_history)
                nan = float("nan")
                plot["line_policy_val"].set_data(xs, [v if v is not None else nan for v in val_ploss_history])
                plot["line_value_val"].set_data(xs, [v if v is not None else nan for v in val_vloss_history])
                plot["line_points_val"].set_data(xs, [v if v is not None else nan for v in val_pointsloss_history])
                if policy_plateau_since is not None and plot["plateau_line"] is None:
                    plot["plateau_line"] = plot["ax"].axvline(
                        policy_plateau_since, color="red", linestyle="--", alpha=0.5, label="Plateau")
                    plot["ax"].legend(loc="upper right")
                plot["ax"].relim()
                plot["ax"].autoscale_view()
                plot["ax_bot"].relim()
                plot["ax_bot"].autoscale_view()
                plot["fig"].canvas.draw()
                plot["fig"].canvas.flush_events()
                import matplotlib.pyplot as _plt
                _plt.pause(0.001)
            except Exception:
                plot = None  # Fenster evtl. geschlossen o.ä. — Rest ohne Plot weiterlaufen

        val_p_str = f" | Policy-Val={epoch_val_ploss:5.2f}" if epoch_val_ploss is not None else ""
        val_r2_str = ""
        if epoch_val_value_r2 is not None or epoch_val_points_r2 is not None:
            v_r2_s = f"{epoch_val_value_r2:.3f}" if epoch_val_value_r2 is not None else "n/a"
            p_r2_s = f"{epoch_val_points_r2:.3f}" if epoch_val_points_r2 is not None else "n/a"
            val_r2_str = f" | Val-R² Value={v_r2_s} Points={p_r2_s}"
        # Task #34: Brier-Score separat ausgewiesen (arm-uebergreifend
        # vergleichbar, siehe Kommentar an der Berechnungsstelle).
        val_brier_str = f" | Value-Brier={epoch_val_brier:.4f}" if epoch_val_brier is not None else ""
        # Task #35b: kompakte Zusatz-Zeile NUR bei aktivem Gewicht, sonst
        # bleibt die Ausgabe unveraendert (gleiches Muster wie val_brier_str).
        ranking_str = ""
        if ranking_loss_weight > 0.0:
            _rk_acc_s = f"{epoch_val_ranking_acc:.3f}" if epoch_val_ranking_acc is not None else "n/a"
            ranking_str = f" | Ranking: {epoch_rankingloss:.4f} / Val-Acc {_rk_acc_s}"
        lr_str = f" | LR={optimizer.param_groups[0]['lr']:.2e}" if lr_scheduler is not None else ""
        # Epochen-Verlauf fuers Manifest. Bisher blieb er nur in der Konsole stehen und
        # war mit zwei Nachkommastellen zu grob, um daraus z.B. Scheduler-Parameter
        # abzuschaetzen (Anlass: Plateau-Abschaetzung 2026-08-17).
        _epoch_entry = {
            "epoch": epoch + 1,
            "lr": optimizer.param_groups[0]["lr"],
            "policy_loss": epoch_ploss,
            "policy_val_loss": epoch_val_ploss,
            "value_loss": epoch_vloss,
            "value_val_loss": epoch_val_vloss,
            "value_val_brier": epoch_val_brier,
            "points_loss": epoch_pointsloss,
            "points_val_loss": epoch_val_pointsloss,
            "val_combined": current_metric,
        }
        # E2-Arm: drei Zusatzfelder NUR mit Knopf (ohne bleibt der Eintrag der
        # bisherige). `margin_scale_points` = exp(log_scale) je Runde 1..5, also
        # Punkte je Logit-Einheit -- die Groesse, die der Vortest-Leser je Runde
        # anpasste. Weder Teil von val_combined noch der Brier-Auswahl.
        margin_str = ""
        if margin_log_scale is not None:
            _scales = [round(float(s), 4) for s in torch.exp(margin_log_scale.detach()).cpu()]
            _epoch_entry["margin_threshold_loss"] = epoch_marginloss
            _epoch_entry["margin_threshold_val_loss"] = epoch_val_margin_loss
            _epoch_entry["margin_scale_points"] = _scales
            _vm_s = f"{epoch_val_margin_loss:.4f}" if epoch_val_margin_loss is not None else "n/a"
            margin_str = f" | Margen: {epoch_marginloss:.4f} / Val {_vm_s} / Skala {_scales}"
        # par.4k: gelernte Gewichte exp(-s) am Epochenende, NUR mit Knopf (sonst bleibt der
        # Eintrag der bisherige); dazu die rohen s. Je Runde: wirksames Wertgewicht
        # exp(-(s_v + s_r)) unter `value_by_round`.
        if loss_weights is not None:
            _lw_now = loss_weights.weights()
            _epoch_entry["loss_weights"] = _lw_now
            _epoch_entry["loss_log_vars"] = loss_weights.log_vars()
            print(f"⚖️  Epoche {epoch + 1}: gelernte Verlustgewichte exp(-s) = "
                  + ", ".join(f"{k}={[round(x, 4) for x in v] if isinstance(v, list) else round(v, 4)}"
                              for k, v in _lw_now.items()), flush=True)
        # par.4k A1/A2: Trainingsverlust der Bloecke (Summe der vier Rundenmittel, je Batch
        # gemittelt) und Val-Brier/-Verlust je Block gegen den Hauptausgang derselben Runde,
        # NUR mit Knopf (sonst bleibt der Eintrag der bisherige).
        if margin_round_blocks != "none":
            _epoch_entry["round_block_loss"] = _t["t_round_block_loss"] / _n_ep
            _epoch_entry["round_blocks_val"] = epoch_val_round_blocks
            if epoch_val_round_blocks is not None:
                def _fmt(xs):
                    return [round(x, 5) if x is not None else None for x in xs]
                print(f"🧩 Epoche {epoch + 1}: Val-Brier je Runde R1-R4 Block "
                      f"{_fmt(epoch_val_round_blocks['brier_block'])} / Hauptausgang "
                      f"{_fmt(epoch_val_round_blocks['brier_main'])}", flush=True)
        # par.16: drei Zusatzfelder NUR mit Knopf; vor --weight-average-from-epoch None.
        avg_str = ""
        if weight_averager is not None:
            _epoch_entry["avg_value_val_brier"] = _avg_val["epoch_val_brier"] if _avg_val else None
            _epoch_entry["avg_policy_val_loss"] = _avg_val["epoch_val_ploss"] if _avg_val else None
            _epoch_entry["avg_val_combined"] = _avg_val_combined
            if _avg_val is not None and _avg_val["epoch_val_brier"] is not None:
                avg_str = (f" | Mittel({weight_average}, n={weight_averager.n_averaged}): "
                           f"Brier={_avg_val['epoch_val_brier']:.4f}")
        epoch_history.append(_epoch_entry)
        print(f"Epoche {epoch+1:2d}/{epochs} | Policy Loss: {epoch_ploss:6.2f}{val_p_str} "
              f"| Value: {epoch_vloss:.3f} | Points: {epoch_pointsloss:.3f}{val_r2_str}{val_brier_str}{ranking_str}{margin_str}{avg_str}{plateau_marker}{lr_str}")
        # Zeit- und Speicherzeile je Epoche. ETA = Restepochen x mittlere Epochendauer
        # dieses Segments (Training + Validierung; das Speichern der Vorepoche faellt in
        # die naechste Spanne). Obergrenze: Early Stopping kann frueher enden.
        _ep_done_seg = epoch + 1 - start_epoch
        _ep_mean_s = (time.time() - _t_epochs_start) / _ep_done_seg
        _eta_s = _ep_mean_s * (epochs - (epoch + 1))
        _eta_str = (f"ETA {_eta_s / 3600:.1f} h, Ende ca. "
                    f"{datetime.fromtimestamp(time.time() + _eta_s):%d.%m. %H:%M}"
                    if epoch + 1 < epochs else "letzte Epoche")
        _mi = _mem_info_gb()
        _mem_str = f" | RSS {_mi[0]:.2f} GB, Commit {_mi[1]:.2f} GB" if _mi is not None else ""
        print(f"   ⏱️  Epochendauer {_ep_mean_s / 60:.1f} min (Mittel) | {_eta_str}{_mem_str}",
              flush=True)

        # LR-Schedule-Schritt NACH der Epoche (Standard-PyTorch-Reihenfolge:
        # optimizer.step() viele Male innerhalb der Epoche, scheduler.step()
        # einmal danach) -- bleibt bei lr_scheduler=None ein no-op.
        if lr_scheduler is not None:
            # ReduceLROnPlateau ist der einzige Scheduler hier, der die Metrik
            # braucht -- dieselbe, nach der auch der beste Checkpoint gewaehlt wird.
            if isinstance(lr_scheduler, optim.lr_scheduler.ReduceLROnPlateau):
                lr_scheduler.step(current_metric)
            else:
                lr_scheduler.step()

        # ── Zwischenstand dieser Epoche (resume_path()): Gewichte, Optimizer,
        # Scheduler, Historien, Best-Tracker, Plateau-Zaehler, RNG. Nach dem
        # Scheduler-Schritt, damit die Fortsetzung die LR der NAECHSTEN Epoche
        # traegt; vor dem Early-Stopping-Abbruch, der ohnehin zum regulaeren
        # Ende fuehrt (dort wird die Datei geloescht).
        # Pause auf Zuruf (Nutzer 2026-09-05): liegt die Stopp-Datei vor, wird
        # der Zwischenstand dieser Epoche auf jeden Fall geschrieben (auch bei
        # --no-epoch-checkpoint) und der Prozess endet geordnet mit
        # PAUSE_EXIT_CODE. Wiederaufnahme: derselbe Befehl plus --resume. So
        # kann die GPU ohne Verlust einer Teil-Epoche freigeraeumt werden.
        # Testhaken: legt die Stopp-Datei nach der genannten Epoche selbst an,
        # damit der Pause-Pfad unabhaengig vom Tempo des Laufs geprueft wird
        # (2026-09-06: ein von aussen nach 20 s angelegter Stopp kam zu spaet,
        # der Mini-Lauf war fertig). Der zugehoerige Testtreiber ist am
        # 2026-09-20 entfallen (tote Fixtures); der gruene Lauf Fall A-E steht
        # in docs/working_rules.md.
        _stop_at = os.environ.get("MOSAIC_TEST_PAUSE_STOP_AT_EPOCH")
        if _stop_at and int(_stop_at) == epoch + 1 and not _stop_file.exists():
            _stop_file.write_text("MOSAIC_TEST_PAUSE_STOP_AT_EPOCH\n", encoding="utf-8")
            print(f"🧪 MOSAIC_TEST_PAUSE_STOP_AT_EPOCH={_stop_at}: Stopp-Datei angelegt.", flush=True)
        _pause_requested = _stop_file.exists()
        if save_epoch_models:
            # Modellstand JE EPOCHE als ladbarer Checkpoint (nur Gewichte plus die Felder,
            # die build_model_from_checkpoint liest), fuer Auswertungen je Epoche
            # (PREREG_entity_search_generations.md par.4e). Ohne Flag: nichts.
            _ep_path = MODELS_DIR / f"alphazero_{version_name}_ep{epoch + 1}.pth"
            save_checkpoint_atomic({
                "model_state": {k: v.detach().cpu() for k, v in model.state_dict().items()},
                "version": version_name, "epochs": epoch + 1, "is_epoch_snapshot": True,
                "input_size": dataset.input_size, "num_actions": NUM_ACTIONS, "hidden_size": hs,
                "num_val_games": len(val_dataset) if val_dataset is not None else 0,
                "batch_size": BATCH_SIZE,
                "timestamp": datetime.now().isoformat(timespec="seconds"),
                "input_rescale": _input_rescale_field,
                # g2-b35: Bauform nur bei Tuermen (massgeblich ist der Marker im state_dict).
                **({"entity_architecture": entity_architecture, "towers_phase": int(towers_phase),
                    VALUE_WIDTH_FIELD: int(model.value_width), "towers_value_init": towers_value_init}
                   if towers else {}),
            }, _ep_path)
            print(f"💾 Epochen-Modell gespeichert ({_ep_path.name})", flush=True)
        if epoch_checkpoint or _pause_requested:
            _rs = {
                "version": version_name,
                "run_timestamp": _run_timestamp,
                "saved_at": datetime.now().isoformat(timespec="seconds"),
                "epochs_done": epoch + 1,
                "fingerprint": _resume_fingerprint,
                "input_rescale": _input_rescale_field,
                "model_state": {k: v.detach().cpu() for k, v in model.state_dict().items()},
                "optimizer_state": optimizer.state_dict(),
                "lr_scheduler_state": lr_scheduler.state_dict() if lr_scheduler is not None else None,
                "lists": {k: list(v) for k, v in _resume_lists.items()},
                "best_combined_metric": best_combined_metric,
                "best_epoch": best_epoch,
                "best_state_dict": best_state_dict,
                "best_brier_metric": best_brier_metric,
                "best_brier_epoch": best_brier_epoch,
                "best_brier_state_dict": best_brier_state_dict,
                "policy_plateau_since": policy_plateau_since,
                "value_plateau_since": value_plateau_since,
                "rng": {
                    "torch": torch.get_rng_state(),
                    "cuda": torch.cuda.get_rng_state_all() if torch.cuda.is_available() else None,
                    "python": random.getstate(),
                },
                "wall_s_so_far": _prev_wall_s + (time.time() - _t_start_train),
                "segments": _prev_segments + [{
                    "start": _segment_started, "von_epoche": start_epoch + 1, "bis_epoche": epoch + 1}],
            }
            if margin_log_scale is not None:
                # E2-Arm: Rundenskalen gehoeren nicht zum Modell, also eigens sichern.
                _rs["margin_log_scale"] = margin_log_scale.detach().cpu().clone()
            if loss_weights is not None:
                # par.4k: die s gehoeren nicht zum Modell, also eigens sichern.
                _rs["loss_weights"] = loss_weights.state_dict()
            if weight_averager is not None:
                # par.16: das Mittel ist Zustand des Laufs, nicht des Modells.
                _rs["weight_average"] = weight_averager.state()
            try:
                _dt = save_resume_state(_resume_file, _rs)
                print(f"💾 Zwischenstand Epoche {epoch + 1} gespeichert ({_resume_file.name}, {_dt:.1f} s)",
                      flush=True)
            except Exception as e:
                if _pause_requested:
                    # Ohne gesicherten Stand darf die Pause NICHT greifen -- ein
                    # Abbruch jetzt waere derselbe Verlust wie ein Absturz.
                    print(f"  ⚠️  Zwischenstand Epoche {epoch + 1} NICHT gespeichert ({e!r}) -- Pause "
                          f"verweigert, Training laeuft weiter; Stopp-Datei bleibt liegen.", flush=True)
                    _pause_requested = False
                else:
                    print(f"  ⚠️  Zwischenstand Epoche {epoch + 1} NICHT gespeichert ({e!r}) -- Training laeuft weiter.",
                          flush=True)
            if _pause_requested:
                try:
                    _stop_file.unlink()     # Auftrag ist ausgefuehrt, nicht liegen lassen
                except OSError as e:
                    print(f"  ⚠️  Stopp-Datei {_stop_file.name} nicht loeschbar ({e!r}) -- vor dem "
                          f"--resume von Hand entfernen, sonst pausiert der Lauf nach der naechsten Epoche erneut.")
                print(f"\n⏸️  PAUSE nach Epoche {epoch + 1}/{epochs} (Stopp-Datei {_stop_file.name}). "
                      f"Zwischenstand: {_resume_file}\n   Fortsetzen: derselbe Befehl plus --resume "
                      f"(Exit-Code {PAUSE_EXIT_CODE}).", flush=True)
                sys.exit(PAUSE_EXIT_CODE)
            # Testhaken fuer die Wiederaufnahme (tools/tests): bricht nach dem
            # Speichern der genannten Epoche hart ab, wie ein Absturz.
            _abort_after = os.environ.get("MOSAIC_TEST_RESUME_ABORT_AFTER_EPOCH")
            if _abort_after and int(_abort_after) == epoch + 1:
                print(f"🧪 MOSAIC_TEST_RESUME_ABORT_AFTER_EPOCH={_abort_after}: simulierter Absturz.", flush=True)
                os._exit(99)

        # ── Early Stopping: BEIDE Koepfe muessen plateauen (Task #34) ──
        if policy_plateau_since is not None and value_plateau_since is not None:
            since = (epoch + 1) - max(policy_plateau_since, value_plateau_since)
            if since >= early_stop_patience:
                print(f"\n⏹️  Early Stopping: {plateau_label} seit Epoche {policy_plateau_since} "
                      f"+ VALUE-PLATEAU (Brier) seit Epoche {value_plateau_since} "
                      f"({since} Epochen ohne Fortschritt auf BEIDEN Seiten).")
                stopped_early = True
                stop_reason = "plateau"
                break

    if not policy_history:
        sys.exit("❌ Keine Epoche gelaufen (--epochs 0?) -- nichts zu speichern.")
    max_loss = math.log(NUM_ACTIONS)
    final_p = epoch_ploss
    pct = final_p / max_loss * 100

    if pct < 8:
        quality = "⚠️  Overfitting-Verdacht"
    elif pct < 25:
        quality = "🟢 Sehr gut"
    elif pct < 40:
        quality = "🟡 Gut"
    elif pct < 70:
        quality = "🟠 Schwaches Signal"
    else:
        quality = "🔴 Nichts gelernt"

    print(f"\n{'='*55}")
    print(f"  TRAINING SUMMARY")
    print(f"{'='*55}")
    print(f"  Epochen:       {epochs}")
    print(f"  Züge:          {len(dataset):,}"
          + (f"  (+{len(val_dataset):,} Val, nie trainiert)" if val_dataset is not None else ""))
    print(f"  Batches/Epoche:{n_batches}")
    print(f"{'─'*55}")
    def _last_valid(history):
        for v in reversed(history):
            if v is not None:
                return v
        return None

    print(f"  Policy Loss:   {final_p:.4f} / {max_loss:.2f} max  ({pct:.1f}%)  {quality}")
    print(f"  Value Loss:    {value_history[-1]:.4f}  (Aux, Sieg/Niederlage +1/-1, Training)")
    print(f"  Points Loss:   {points_history[-1]:.4f}  (Aux, Punktestand-Prognose, Training)")
    final_val_ploss = _last_valid(val_ploss_history)
    final_val_vloss = _last_valid(val_vloss_history)
    final_val_pointsloss = _last_valid(val_pointsloss_history)
    final_value_r2 = _last_valid(val_value_r2_history)
    final_points_r2 = _last_valid(val_points_r2_history)
    final_opp_points_val_loss = _last_valid(val_opp_pointsloss_history)
    final_opp_points_r2 = _last_valid(val_opp_points_r2_history)
    final_value_brier = _last_valid(val_brier_history)
    if final_val_ploss is not None:
        policy_val_gap = final_val_ploss - final_p
        print(f"  Policy Val-Loss: {final_val_ploss:.4f}  (Gap ggü. Train: {policy_val_gap:+.4f})")
    # Val-R² (nicht bloß Val-Loss) ist die Kennzahl, gegen die die archivierte
    # 0.2-0.3-Plateau-Baseline (evaluations/STATUS.md) vergleichbar ist --
    # Loss allein sagt ohne Referenz-Skala wenig aus.
    if final_val_vloss is not None:
        r2_s = f"{final_value_r2:.4f}" if final_value_r2 is not None else "n/a"
        _head_label = "wdl/BCE, [0,1]-Skala" if value_head == "wdl" else "tanh/MSE, [-1,1]-Skala"
        print(f"  Value Val-Loss:  {final_val_vloss:.4f}  (Val-R²: {r2_s}, {_head_label} -- "
              f"NUR armintern vergleichbar)")
    if final_value_brier is not None:
        print(f"  Value Brier:     {final_value_brier:.4f}  (P(Sieg) vs. echter Ausgang -- "
              f"ARM-UEBERGREIFEND vergleichbar)")
    if final_val_pointsloss is not None:
        r2_s = f"{final_points_r2:.4f}" if final_points_r2 is not None else "n/a"
        print(f"  Points Val-Loss: {final_val_pointsloss:.4f}  (Val-R²: {r2_s})")
    if final_opp_points_val_loss is not None:
        r2_s = f"{final_opp_points_r2:.4f}" if final_opp_points_r2 is not None else "n/a"
        print(f"  Opp-Punkte Val-Loss: {final_opp_points_val_loss:.4f}  (Val-R²: {r2_s})  "
              f"(NICHT Teil von val_combined)")
    print(f"{'─'*55}")
    if stopped_early:
        print(f"  ⏹️  Early Stopping (Policy-Plateau) nach Epoche {len(policy_history)}/{epochs}")
    if policy_plateau_since:
        print(f"  🟡 Plateau ab Epoche {policy_plateau_since}.")
        print(f"     → Für nächste Generation: mehr Sims im Self-Play.")
    else:
        print(f"  🟢 Kein Plateau — Policy sinkt noch. Mehr Epochen möglich.")
    print(f"{'='*55}")

    # 5b. Netzauslastung (Dead Neurons + Effective Rank)
    try:
        _cb = next(iter(dataloader))
        if encoder == "2d":
            # 2026-09-06: bis dahin sprang dieser Schritt bei JEDEM 2D-Netz mit
            # "Auslastungsanalyse uebersprungen" ueber (seit v19 fuer jeden
            # Champion). Batch-Aufbau wie in der Trainingsschleife (planes
            # gepackt -> entpacken, dann Cast/Device).
            _pl = _cb[0][:512]
            if dataset.bitpacked:
                _pl = unpack_planes_batch(_pl)
            sample_batch = _cb[1][:512].float().to(device)
            _pl = _pl.float().to(device)
        else:
            sample_batch = _cb[0][:512].float().to(device)
        if sample_batch.shape[0] >= 2:
            cap = model.analyze_capacity(_pl, sample_batch) if encoder == "2d" else model.analyze_capacity(sample_batch)
            print(f"\n{'='*55}")
            print(f"  NETZAUSLASTUNG (Hidden Size: {hs})")
            print(f"{'─'*55}")
            print(f"  {'Schicht':<9} {'Dead':>11} {'Aktiv-Rate':>12} {'Eff.Rank':>15}")
            print(f"  {'─'*51}")
            for ln, m in cap.items():
                dead_str = f"{m['dead']}/{m['n_neurons']} ({m['dead_ratio']*100:.0f}%)"
                rank_str = f"{m['eff_rank']:.0f}/{m.get('rank_base', m['n_neurons'])} ({m['rank_pct']*100:.0f}%)"
                print(f"  {ln:<9} {dead_str:>11} {m['active_rate']*100:>11.0f}% {rank_str:>15}")
            print(f"  {'─'*51}")
            avg_dead = sum(m['dead_ratio'] for m in cap.values()) / len(cap)
            avg_rank = sum(m['rank_pct'] for m in cap.values()) / len(cap)
            if avg_dead > 0.4:
                print(f"  🔴 Viele tote Neuronen ({avg_dead*100:.0f}%) — Netz unterausgelastet.")
            elif avg_rank > 0.7:
                print(f"  🟡 Hohe Auslastung (Eff.Rank {avg_rank*100:.0f}%) — bei Plateau mehr Neuronen erwägen.")
            else:
                print(f"  🟢 Gesunde Auslastung (Dead {avg_dead*100:.0f}%, Rank {avg_rank*100:.0f}%).")
            print(f"{'='*55}")
        model.train()
    except Exception as e:
        print(f"  ⚠️  Auslastungsanalyse übersprungen: {e}")

    # 5c. Gewichtsmittelung abschliessen (PREREG_v35_window.md par.16): BN-Statistik
    #     des gemittelten Netzes auf dem Trainingsanteil neu schaetzen (ein
    #     Vorwaertslauf ueber alle Trainings-Batches, Verfahren von
    #     torch.optim.swa_utils.update_bn, siehe weight_average.py), dann eine
    #     Schlussvalidierung GENAU des Stands, der als `_avg` gespeichert wird.
    #     Scheitert die Neuschaetzung, gilt die BN-Statistik des letzten
    #     Epochenstands (`bn_stats: "last_epoch"`).
    #     par.16b (--weight-average-select brierbest): VOR der Neuschaetzung wird
    #     der festgehaltene gemittelte Stand mit dem besten eigenen Val-Brier
    #     eingesetzt; Neuschaetzung, Schlussvalidierung und `_avg` gelten dann ihm.
    weight_average_block = None
    weight_average_final_val = None
    if weight_averager is not None:
        weight_average_block = {
            "mode": weight_average,
            "decay": weight_average_decay if weight_average == "ema" else None,
            "from_epoch": weight_average_from_epoch,
            "n_averaged": weight_averager.n_averaged,
            "averaged_epochs": list(weight_averager.averaged_epochs),
            # par.16b: Auswahl des gespeicherten Stands. selected_epoch = Epoche, nach der das
            # gespeicherte Mittel stand; selected_avg_value_val_brier = sein Brier aus
            # epoch_history (gemittelte BN-Buffer, VOR der Neuschaetzung).
            "select": weight_average_select,
            "selected_epoch": None, "selected_avg_value_val_brier": None,
            "bn_stats": None, "bn_batches": None,
            # Kennzahlen des GESPEICHERTEN `_avg`-Stands (nach der BN-Neuschaetzung);
            # tools/brier_best_checkpoint.py vergleicht `value_val_brier` mit den Einzelstaenden.
            # Feldnamen wie in `epoch_history`, damit tools/checkpoint_val_eval.py
            # (Selbstpruefung) den `_avg` gegen diesen Block pruefen kann.
            "value_val_brier": None, "policy_val_loss": None, "value_val_loss": None,
            "points_val_loss": None, "val_combined": None,
            "checkpoint": None,
        }
        if weight_averager.n_averaged == 0:
            print(f"⚠️  --weight-average {weight_average}: kein Stand gemittelt (Lauf endete vor "
                  f"Epoche {weight_average_from_epoch}) -- es entsteht kein _avg.")
        else:
            _selected_epoch = weight_averager.apply_selection(device)
            if _selected_epoch is None:
                # brierbest ohne einen einzigen gemessenen Brier: kein stiller Wechsel der
                # Bauform -- der Endstand bleibt, selected_epoch bleibt None im Manifest.
                print(f"⚠️  --weight-average-select {weight_average_select}: kein Val-Brier des Mittels "
                      f"gemessen -- gespeichert wird der ENDSTAND des Mittels (selected_epoch=None).")
            weight_average_block["selected_epoch"] = _selected_epoch
            weight_average_block["selected_avg_value_val_brier"] = (
                weight_averager.selected_brier() if _selected_epoch is not None else None)
            try:
                _bn_batches = recompute_bn_stats(
                    weight_averager.model, dataloader,
                    lambda b: _model_inputs_from_batch(b, dataset, device, encoder, _loss_setup))
                weight_average_block["bn_stats"] = "recomputed"
                weight_average_block["bn_batches"] = _bn_batches
            except Exception as e:
                copy_bn_stats(model, weight_averager.model)
                weight_average_block["bn_stats"] = "last_epoch"
                print(f"  ⚠️  BN-Neuschaetzung des gemittelten Stands gescheitert ({e!r}) -- "
                      f"BN-Statistik des letzten Epochenstands uebernommen (bn_stats=last_epoch).")
            weight_average_final_val = _validate_one_epoch(
                weight_averager.model, val_dataloader, val_dataset, device, encoder, _val_loss_setup)
            _wf = weight_average_final_val
            if _wf["epoch_val_ploss"] is not None:
                _wf_value_term = (_wf["epoch_val_brier"]
                                  if (select_by_brier and _wf["epoch_val_brier"] is not None)
                                  else _wf["epoch_val_vloss"])
                weight_average_block["val_combined"] = (
                    _wf["epoch_val_ploss"] + effective_value_weight * _wf_value_term
                    + effective_points_weight * _wf["epoch_val_pointsloss"])
            weight_average_block["value_val_brier"] = _wf["epoch_val_brier"]
            weight_average_block["policy_val_loss"] = _wf["epoch_val_ploss"]
            weight_average_block["value_val_loss"] = _wf["epoch_val_vloss"]
            weight_average_block["points_val_loss"] = _wf["epoch_val_pointsloss"]
            weight_average_block["checkpoint"] = f"alphazero_{version_name}_avg.pth"
            _wf_brier_s = f"{_wf['epoch_val_brier']:.4f}" if _wf["epoch_val_brier"] is not None else "n/a"
            print(f"🧮 Gemittelter Stand ({weight_average}, {weight_averager.n_averaged} Epochen "
                  f"{weight_averager.averaged_epochs}, Auswahl {weight_average_select}: Stand nach "
                  f"Epoche {_selected_epoch}, BN {weight_average_block['bn_stats']}): "
                  f"Value-Brier={_wf_brier_s}")

    # 6. Speichern
    model.cpu()
    # Epochen-Verlauf ins bereits geschriebene Manifest nachtragen (es entsteht VOR
    # dem Training, den Verlauf gibt es erst danach).
    _mpath = MODELS_DIR / f"manifest_train_{version_name}_{_run_timestamp}.json"
    try:
        _m = json.loads(_mpath.read_text(encoding="utf-8"))
        _m["epoch_history"] = epoch_history
        if weight_average_block is not None:
            _m["weight_average"] = weight_average_block  # par.16, nur mit Knopf
        if _resume is not None:
            # Fortsetzung sichtbar machen: welche Epochen aus welchem Segment
            # stammen. Die Epochen 1..start_epoch sind aus dem Zwischenstand
            # uebernommen, nicht in diesem Prozess gerechnet.
            _m["fortsetzung"] = {
                "resume_file": _resume_file.name,
                "fortgesetzt_ab_epoche": start_epoch + 1,
                "segmente": _prev_segments + [{
                    "start": _segment_started, "von_epoche": start_epoch + 1,
                    "bis_epoche": epoch_count_done}],
            }
        _mpath.write_text(json.dumps(_m, indent=2, ensure_ascii=False), encoding="utf-8")
        print(f"📝 Epochen-Verlauf ({len(epoch_history)} Epochen) ins Manifest nachgetragen.")
    except Exception as e:
        print(f"  ⚠️  Epochen-Verlauf nicht nachtragbar ({e!r}) -- Rest laeuft weiter.")

    save_path = MODELS_DIR / f"alphazero_{version_name}.pth"
    actual_epochs = len(policy_history)
    checkpoint = {
        "model_state":       model.state_dict(),
        # g2-b13 Weg B: Eingangsfassung, IMMER geschrieben ("none" fuer Bestand); muss zum
        # Marker im state_dict passen (`input_rescale_from_checkpoint`). `_best`,
        # `_brierbest` und `_avg` erben das Feld per dict(checkpoint).
        "input_rescale":     _input_rescale_field,
        "version":           version_name,
        "timestamp":         __import__("datetime").datetime.now().isoformat(),
        "epochs":            actual_epochs,
        "epochs_requested":  epochs,
        "early_stopped":     stopped_early,
        "stop_reason":       stop_reason,
        "early_stop_epoch":  policy_plateau_since if stopped_early else None,
        "num_games":         len(dataset),  # Züge
        "input_size":        dataset.input_size,
        "num_actions":       NUM_ACTIONS,
        "hidden_size":       hs,
        "batch_size":        BATCH_SIZE,
        "lr":                effective_lr,
        "lr_schedule":       lr_schedule,
        # Nur bei 'cosine' belegt: der TATSAECHLICH benutzte Anneal-Horizont
        # (--lr-t-max oder ersatzweise --epochs). Ohne ihn ist aus dem
        # Checkpoint nicht ablesbar, wie weit die LR ueberhaupt abregeln konnte.
        "lr_t_max":          (lr_t_max if lr_t_max is not None else epochs) if lr_schedule == "cosine" else None,
        "final_policy_loss": round(final_p, 4),
        "final_policy_val_loss": round(final_val_ploss, 4) if final_val_ploss is not None else None,
        "final_value_loss":  round(value_history[-1], 4),
        "final_points_loss": round(points_history[-1], 4),
        "final_value_val_loss": round(final_val_vloss, 4) if final_val_vloss is not None else None,
        "final_points_val_loss": round(final_val_pointsloss, 4) if final_val_pointsloss is not None else None,
        "final_value_val_r2": round(final_value_r2, 4) if final_value_r2 is not None else None,
        "final_points_val_r2": round(final_points_r2, 4) if final_points_r2 is not None else None,
        "value_weight":      effective_value_weight,
        "points_weight":     effective_points_weight,
        "val_frac":          val_frac,
        "num_val_games":     len(val_dataset) if val_dataset is not None else 0,
        "policy_pct":        round(pct, 1),
        "load_version":      load_version,
        "value_target_variant": value_target_variant,
        "value_target_lambda": value_target_lambda,
        **({"value_target_lambda_by_round": value_target_lambda_by_round}
           if value_target_lambda_by_round is not None else {}),
        # Task #11 Phase 2: nur ein Bequemlichkeits-/Dokumentationsfeld --
        # `neural_net.py::encoder_from_state_dict` bleibt die maßgebliche,
        # rückwirkend funktionierende Quelle (Erkennung aus `model_state`).
        "encoder":           encoder,
        # Task #28 (PREREG_task28_aggression.md): analoges Bequemlichkeits-
        # feld -- `neural_net.py::opp_points_head_present` bleibt die
        # massgebliche, rueckwirkend funktionierende Quelle. `final_opp_*`
        # sind rein informativ, NICHT Teil von val_combined/der Checkpoint-
        # Auswahl (siehe Kommentar an der `current_metric`-Stelle oben).
        "opp_points_head":   bool(opp_points_head),
        "final_opp_points_loss": round(opp_points_history[-1], 4) if opp_points_history else None,
        "final_opp_points_val_loss": (
            round(final_opp_points_val_loss, 4) if final_opp_points_val_loss is not None else None),
        "final_opp_points_val_r2": (
            round(final_opp_points_r2, 4) if final_opp_points_r2 is not None else None),
        # Task #34: `neural_net.py::value_head_variant_from_state` bleibt die
        # massgebliche, rueckwirkend funktionierende Quelle (analog zu
        # `encoder`/`opp_points_head` oben) -- dieses Feld ist nur ein
        # Bequemlichkeits-/Dokumentationswert. `final_value_val_brier` ist die
        # arm-uebergreifend vergleichbare Kalibrierungskennzahl (siehe
        # Kommentar an der current_metric-Stelle) -- NICHT Teil von
        # val_combined/der Checkpoint-Auswahl, nur informativ.
        "value_head":        value_head,
        "final_value_val_brier": (
            round(final_value_brier, 4) if final_value_brier is not None else None),
        # Task #35b: analoges Bequemlichkeitsfeld -- kein neuer Modell-Kopf
        # (nutzt die bestehenden Policy-Logits), daher keine "*_present"-
        # Rueckerkennungsfunktion in neural_net.py noetig/vorhanden. Rein
        # informativ, NICHT Teil von val_combined/der Checkpoint-Auswahl.
        "ranking_loss_weight": ranking_loss_weight,
        "final_ranking_loss": round(ranking_loss_history[-1], 4) if ranking_loss_history else None,
        "final_ranking_val_acc": (
            round(val_ranking_acc_history[-1], 4)
            if val_ranking_acc_history and val_ranking_acc_history[-1] is not None else None),
    }
    # E2-Arm: Dokumentationsfeld NUR mit Knopf (ohne bleibt der Checkpoint der
    # bisherige). Die Skalen sind der Endstand; `_best`/`_brierbest` erben das
    # Feld per dict(checkpoint) -- ihr Epochenstand steht im Manifest
    # (epoch_history, margin_scale_points).
    if loss_weights is not None:
        # par.4k: Endstand der s und Gewichte exp(-s), nur mit Knopf (Dokumentationsfeld;
        # `_best`/`_brierbest` erben es per dict(checkpoint), ihr Epochenstand steht im
        # Manifest unter epoch_history[].loss_weights).
        checkpoint["loss_weighting"] = {"mode": loss_weighting,
                                        "log_vars": loss_weights.log_vars(),
                                        "weights": loss_weights.weights()}
    if value_head == "margin":
        # Ast M: Dokumentationsfeld; massgeblich sind die Puffer im state_dict
        # (`neural_net.margin_head_kwargs_from_state`).
        checkpoint["margin_dist"] = {"target": margin_target, "leaf_mode": margin_leaf_mode,
                                     "k_range": [MARGIN_K_MIN, MARGIN_K_MAX]}
        if float(margin_value_subsample_q) != 1.0:
            checkpoint["margin_dist"]["value_subsample_q"] = float(margin_value_subsample_q)
        if margin_value_subsample_q_by_round is not None:
            checkpoint["margin_dist"]["value_subsample_q_by_round"] = list(margin_value_subsample_q_by_round)
        if margin_form_sigma is not None:  # g2-b47, Dokumentationsfeld nur mit Knopf
            checkpoint["margin_dist"]["form_sigma"] = float(margin_form_sigma)
        if margin_form_sigma_by_round is not None:
            checkpoint["margin_dist"]["form_sigma_by_round"] = list(margin_form_sigma_by_round)
        if margin_value_subsample_unit != "row":  # g2-b31, Dokumentationsfeld nur bei 'game'
            checkpoint["margin_dist"]["value_subsample_unit"] = margin_value_subsample_unit
        # par.4k A1/A2: Dokumentationsfeld; massgeblich ist der Puffer `margin_round_mode`.
        if margin_round_blocks != "none":
            checkpoint["margin_dist"]["round_blocks"] = margin_round_blocks
    if role_weights is not None:
        # Rollengewichte: Dokumentationsfeld NUR mit Knopf (`_best`/`_brierbest` erben es).
        checkpoint["role_weights"] = {"policy": role_weights.policy, "value": role_weights.value,
                                      "points": role_weights.points,
                                      "opp_points": role_weights.opp_points}
    if towers:
        # g2-b35: Bauform und Phase, nur bei Tuermen; massgeblich ist der Marker im state_dict
        # (`neural_net.entity_architecture_from_checkpoint` prueft beides gegeneinander).
        checkpoint["entity_architecture"] = entity_architecture
        checkpoint["towers_phase"] = int(towers_phase)
        # par.5b: Dokumentationsfeld; massgeblich ist die Form von value_fusion.0.weight
        # (`entity_towers_net.towers_value_width_from_checkpoint` prueft beides gegeneinander).
        checkpoint[VALUE_WIDTH_FIELD] = int(model.value_width)
        checkpoint["towers_value_init"] = towers_value_init
    if _followup_knobs:
        # par.5c-par.5e: Dokumentationsfeld nur mit Knopf; massgeblich fuer die Bauform (g2-b45,
        # g2-b51) sind die Gewichte (`towers_model_kwargs_from_state`).
        checkpoint["followup_knobs"] = dict(_followup_knobs)
    if margin_log_scale is not None:
        checkpoint["margin_thresholds"] = {
            "thresholds_points": list(MARGIN_THRESHOLDS),
            "weight_times_value_weight": margin_threshold_weight,
            "final_scale_points": [float(s) for s in torch.exp(margin_log_scale.detach()).cpu()],
        }
    save_checkpoint_atomic(checkpoint, save_path)
    print(f"\n✅ Training beendet! Neues Model gespeichert unter:\n📂 {save_path}")

    best_version_name = None
    if best_state_dict is not None and best_epoch != actual_epochs:
        best_idx = best_epoch - 1
        best_checkpoint = dict(checkpoint)
        best_checkpoint["model_state"]      = best_state_dict
        best_checkpoint["epochs"]           = best_epoch
        best_checkpoint["is_best_checkpoint"] = True
        best_checkpoint["selected_by"]      = ("val_combined(p+v*value_w+pts*points_w)" if val_dataloader is not None
                                                else "train_combined(p+v*value_w+pts*points_w)")
        best_checkpoint["final_policy_loss"] = round(policy_history[best_idx], 4)
        best_checkpoint["final_policy_val_loss"] = (
            round(val_ploss_history[best_idx], 4) if val_ploss_history[best_idx] is not None else None)
        best_checkpoint["final_value_loss"]  = round(value_history[best_idx], 4)
        best_checkpoint["final_points_loss"] = round(points_history[best_idx], 4)
        best_checkpoint["final_value_val_loss"] = (
            round(val_vloss_history[best_idx], 4) if val_vloss_history[best_idx] is not None else None)
        best_checkpoint["final_points_val_loss"] = (
            round(val_pointsloss_history[best_idx], 4) if val_pointsloss_history[best_idx] is not None else None)
        best_checkpoint["final_value_val_r2"] = (
            round(val_value_r2_history[best_idx], 4) if val_value_r2_history[best_idx] is not None else None)
        best_checkpoint["final_points_val_r2"] = (
            round(val_points_r2_history[best_idx], 4) if val_points_r2_history[best_idx] is not None else None)
        # Task #28: rein informativ am selben best_idx, siehe Kommentar oben.
        best_checkpoint["final_opp_points_loss"] = (
            round(opp_points_history[best_idx], 4) if best_idx < len(opp_points_history) else None)
        best_checkpoint["final_opp_points_val_loss"] = (
            round(val_opp_pointsloss_history[best_idx], 4)
            if best_idx < len(val_opp_pointsloss_history) and val_opp_pointsloss_history[best_idx] is not None
            else None)
        best_checkpoint["final_opp_points_val_r2"] = (
            round(val_opp_points_r2_history[best_idx], 4)
            if best_idx < len(val_opp_points_r2_history) and val_opp_points_r2_history[best_idx] is not None
            else None)
        # Task #34: rein informativ am selben best_idx, siehe Kommentar oben.
        best_checkpoint["final_value_val_brier"] = (
            round(val_brier_history[best_idx], 4)
            if best_idx < len(val_brier_history) and val_brier_history[best_idx] is not None
            else None)
        # Task #35b: rein informativ am selben best_idx, siehe Kommentar oben.
        best_checkpoint["final_ranking_loss"] = (
            round(ranking_loss_history[best_idx], 4) if best_idx < len(ranking_loss_history) else None)
        best_checkpoint["final_ranking_val_acc"] = (
            round(val_ranking_acc_history[best_idx], 4)
            if best_idx < len(val_ranking_acc_history) and val_ranking_acc_history[best_idx] is not None
            else None)
        best_version_name = f"{version_name}_best"
        best_save_path = MODELS_DIR / f"alphazero_{best_version_name}.pth"
        save_checkpoint_atomic(best_checkpoint, best_save_path)
        print(f"⭐ Bestes Modell (Epoche {best_epoch}, {best_checkpoint['selected_by']}="
              f"{best_combined_metric:.4f}) zusätzlich gespeichert unter:\n📂 {best_save_path}")
    elif best_state_dict is not None:
        print(f"ℹ️  Letzte Epoche ({actual_epochs}) war bereits die beste — kein separater Best-Checkpoint nötig.")

    # Task #34 Audit: VALUE-optimalen Checkpoint (`_brierbest`) speichern, nur
    # falls er weder mit dem finalen noch mit dem val_combined-besten Stand
    # zusammenfaellt (sonst waere er ein Duplikat).
    brierbest_version_name = None
    if (best_brier_state_dict is not None
            and best_brier_epoch not in (actual_epochs, best_epoch)):
        bb_idx = best_brier_epoch - 1
        bb_checkpoint = dict(checkpoint)
        bb_checkpoint["model_state"] = best_brier_state_dict
        bb_checkpoint["epochs"] = best_brier_epoch
        bb_checkpoint["is_best_checkpoint"] = True
        bb_checkpoint["selected_by"] = "val_brier(value-optimal, Task #34 Audit)"
        bb_checkpoint["final_policy_val_loss"] = (
            round(val_ploss_history[bb_idx], 4)
            if bb_idx < len(val_ploss_history) and val_ploss_history[bb_idx] is not None else None)
        bb_checkpoint["final_value_val_brier"] = round(best_brier_metric, 4)
        brierbest_version_name = f"{version_name}_brierbest"
        bb_save_path = MODELS_DIR / f"alphazero_{brierbest_version_name}.pth"
        save_checkpoint_atomic(bb_checkpoint, bb_save_path)
        print(f"🎯 Value-optimales Modell (Epoche {best_brier_epoch}, val_brier={best_brier_metric:.4f}) "
              f"zusätzlich gespeichert unter:\n📂 {bb_save_path}")

    # PREREG_v35_window.md par.16: gemittelter Stand als eigener `_avg`, NEBEN den
    # Bestandsstaenden (die oben unveraendert entstehen). Metadaten erben vom finalen
    # Checkpoint; die Val-Kennzahlen stammen aus der Schlussvalidierung des Mittels,
    # Trainingsverluste gibt es fuer ein Mittel nicht (None statt geerbter Zahl).
    avg_version_name = None
    if weight_average_final_val is not None:
        _wf = weight_average_final_val

        def _r4(x):
            return round(x, 4) if x is not None else None

        avg_checkpoint = dict(checkpoint)
        avg_checkpoint["model_state"] = weight_averager.cpu_state_dict()
        avg_checkpoint["epochs"] = actual_epochs
        avg_checkpoint["is_averaged_checkpoint"] = True
        avg_checkpoint["selected_by"] = (
            f"weight_average({weight_average}, PREREG_v35_window.md par.16)"
            if weight_average_select == "final" else
            f"weight_average({weight_average}, select {weight_average_select} epoch "
            f"{weight_average_block['selected_epoch']}, PREREG_v35_window.md par.16b)")
        avg_checkpoint["weight_average"] = weight_average_block
        avg_checkpoint["policy_pct"] = None
        for _k in ("final_policy_loss", "final_value_loss", "final_points_loss",
                   "final_opp_points_loss", "final_ranking_loss"):
            avg_checkpoint[_k] = None
        avg_checkpoint["final_policy_val_loss"] = _r4(_wf["epoch_val_ploss"])
        avg_checkpoint["final_value_val_loss"] = _r4(_wf["epoch_val_vloss"])
        avg_checkpoint["final_points_val_loss"] = _r4(_wf["epoch_val_pointsloss"])
        avg_checkpoint["final_value_val_r2"] = _r4(_wf["epoch_val_value_r2"])
        avg_checkpoint["final_points_val_r2"] = _r4(_wf["epoch_val_points_r2"])
        avg_checkpoint["final_opp_points_val_loss"] = _r4(_wf["epoch_val_opp_pointsloss"])
        avg_checkpoint["final_opp_points_val_r2"] = _r4(_wf["epoch_val_opp_points_r2"])
        avg_checkpoint["final_value_val_brier"] = _r4(_wf["epoch_val_brier"])
        avg_checkpoint["final_ranking_val_acc"] = _r4(_wf["epoch_val_ranking_acc"])
        avg_version_name = f"{version_name}_avg"
        avg_save_path = MODELS_DIR / f"alphazero_{avg_version_name}.pth"
        save_checkpoint_atomic(avg_checkpoint, avg_save_path)
        print(f"🧮 Gemitteltes Modell ({weight_average}, Epochen {weight_averager.averaged_epochs}) "
              f"zusätzlich gespeichert unter:\n📂 {avg_save_path}")

    if plot is not None:
        try:
            plot_path = MODELS_DIR / f"alphazero_{version_name}_loss.png"
            plot["fig"].savefig(str(plot_path))
            print(f"📈 Loss-Verlauf gespeichert unter:\n📂 {plot_path}")
        except Exception as e:
            print(f"⚠️  Loss-Plot konnte nicht gespeichert werden: {e}")

    # 7. ONNX direkt mitexportieren (Rust-Inferenz für Self-Play/Arena), damit
    #    kein manueller export_onnx.py-Schritt nötig ist. g2-b35: Tuerme-Netze exportiert
    #    tools/export_towers_onnx.py (export_onnx.py baut nur das gemeinsame Netz und bricht
    #    an einem Tuerme-Checkpoint mit PartialLoadError ab).
    try:
        export = _onnx_exporter(towers)
        export(version_name)
    except Exception as e:
        print(f"⚠️  ONNX-Export übersprungen (manuell nachholbar: python export_onnx.py --version {version_name}): {e}")
    if best_version_name is not None:
        try:
            export = _onnx_exporter(towers)
            export(best_version_name)
        except Exception as e:
            print(f"⚠️  ONNX-Export (Best) übersprungen "
                  f"(manuell nachholbar: python export_onnx.py --version {best_version_name}): {e}")
    if brierbest_version_name is not None:
        try:
            export = _onnx_exporter(towers)
            export(brierbest_version_name)
        except Exception as e:
            print(f"⚠️  ONNX-Export (Brierbest) übersprungen "
                  f"(manuell nachholbar: python export_onnx.py --version {brierbest_version_name}): {e}")
    if avg_version_name is not None:
        try:
            export = _onnx_exporter(towers)
            export(avg_version_name)
        except Exception as e:
            print(f"⚠️  ONNX-Export (Avg) übersprungen "
                  f"(manuell nachholbar: python export_onnx.py --version {avg_version_name}): {e}")

    # 8. Modell-Snapshot ins OneDrive-Backup (Nutzer-Entscheid 2026-07-24 nach
    #    dem models/-Datenverlust: ereignisgesteuert nach JEDEM Training statt
    #    nur zeitgesteuert). Scheitert leise mit Warnung — ein Backup-Problem
    #    darf nie ein fertiges Training entwerten.
    if snapshot:
        _snapshot_models_to_backup(version_name)
    else:
        print("💾 Modell-Snapshot uebersprungen (--no-snapshot): fuer Ablations-/Sweep-Laeufe, "
              "deren Checkpoints per --seed reproduzierbar und keine Champions sind. "
              "Ein Snapshot je Lauf zippt den GESAMTEN models/-Ordner (>140 MB).")

    # 9. Laufzeit ins Manifest (CLAUDE.md, Nutzer-Anweisung 2026-08-25). Bis
    #    dahin hielt es nur den START-Zeitstempel; die Dauer stand allein auf
    #    stdout. `datenaufbau_s` ist hier eigens getrennt, weil genau dieser
    #    Teil am 2026-08-25 ueber eine Stunde ohne Fortschrittsausgabe lief und
    #    niemand sagen konnte, ob er arbeitet oder haengt.
    from train_manifest import append_train_laufzeit
    append_train_laufzeit(version_name, _run_timestamp, {
        # Bei --resume: Summe ueber alle Segmente OHNE die verlorene Teil-Epoche
        # (sie hat kein Ergebnis); `segment_wanduhr_s` ist nur dieser Prozess,
        # `cpu_s` und `datenaufbau_s` ebenfalls (Prozessgroessen).
        "wanduhr_s": round(_prev_wall_s + (time.time() - _t_start_train), 1),
        "segment_wanduhr_s": round(time.time() - _t_start_train, 1) if _resume is not None else None,
        "fortgesetzt_ab_epoche": (start_epoch + 1) if _resume is not None else None,
        "cpu_s": round(time.process_time(), 1),
        "datenaufbau_s": round(_t_daten_fertig - _t_start_train, 1)
        if _t_daten_fertig is not None else None,
        "threads": torch.get_num_threads(),
        "device": str(device),
        "lader": "fast" if fast_loader else "standard",
        # Lader-Umbau 2026-12-03: nur mit Knopf (Bestandsmanifeste unveraendert). `threads`
        # darueber zeigt mit --loader-threads bereits den verkleinerten Pool.
        **({"prefetch_batches": prefetch_batches} if prefetch_batches else {}),
        "epochen": epoch_count_done,
        "samples": len(dataset) if dataset is not None else None,
    })

    # 10. Zwischenstand loeschen: der Lauf ist vollstaendig gespeichert und
    #     exportiert; ein liegen gebliebener Zwischenstand wuerde beim
    #     naechsten `--resume` desselben Namens einen fremden Lauf fortsetzen.
    if _resume_file.exists():
        try:
            _resume_file.unlink()
            print(f"🧹 Zwischenstand {_resume_file.name} geloescht (Lauf vollstaendig).")
        except OSError as e:
            print(f"  ⚠️  Zwischenstand {_resume_file.name} nicht loeschbar ({e!r}).")


def _snapshot_models_to_backup(version_name: str) -> None:
    """Sichert den models/-Ordner als benannten restic-Snapshot.

    Der ANLASS ist unveraendert der vom 2026-07-24 (Modellverlust): der
    Tageslauf um 12:00 haelt nur den Stand EINES Zeitpunkts fest, zwei
    Trainings am selben Tag waeren darin nicht getrennt zu sehen. Dieser
    ereignisgesteuerte Snapshot haelt einen Zustand fest, den der Tageslauf
    strukturell nicht sehen kann.

    Geaendert hat sich am 2026-08-31 nur die FORM. Vorher entstand hier je
    Lauf ein Zip-Archiv des ganzen models/-Ordners (0,3 bis 1,1 GB) unter
    <OneDrive>\\Backups\\mosaic-AI\\models_snapshots\\. Ein Archiv ist fuer
    content-defined chunking undurchdringlich -- zwei Zips, die sich in
    einer Datei unterscheiden, dedupen zu praktisch null, also kostete jeder
    Lauf den vollen Betrag. Als restic-Snapshot kostet er nur die
    tatsaechlich neuen Netze.

    Die Beschriftung, die frueher im Dateinamen stand, ist jetzt die Marke
    "run:<version>"; wiederfinden mit
    `restic snapshots --tag "run:v22-b05"`. Siehe docs/backup_restore.md.

    Ein Fehlschlag bleibt eine WARNUNG: ein fertiges Training darf nicht an
    seiner Sicherung scheitern.
    """
    script = Path(__file__).resolve().parent / "tools" / "snapshot_models.ps1"
    if not script.is_file():
        print(f"⚠️  Modell-Snapshot übersprungen: {script} fehlt.")
        return
    command = ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass",
              "-File", str(script), "-Version", version_name, "-Path", str(MODELS_DIR)]

    # WARUM DIE UMSTAENDE (2026-09-09): der Aufruf ist bei v25-b01 UND v26-b01 mit
    # Exitcode 0xC0000142 (STATUS_DLL_INIT_FAILED) gescheitert -- das Kind kam nicht
    # einmal bis zu seiner main(). Von Hand, nach dem Training, laeuft dasselbe Skript
    # in 4 Sekunden durch. UNGEPRUEFTE Vermutung: an dieser Stelle haelt der
    # Trainingsprozess noch das ganze Fenster im RAM (gemessen 13 GB RSS, 17,8 GB
    # Commit), und ein Kind kann seine DLLs nicht mehr initialisieren. Drei Sperren
    # dagegen, von der billigsten zur teuersten -- keine davon aendert eine
    # Trainingszahl:
    #   1. vorher aufraeumen (gc + CUDA-Cache), damit Commit frei wird -- billig und
    #      ohne Nebenwirkung, aber die Ursache ist damit NICHT bewiesen;
    #   2. bei Fehlschlag EINMAL wiederholen, nach fuenf Sekunden;
    #   3. und wenn es dann immer noch klemmt, den fertigen Befehl als Merkzettel
    #      hinterlegen -- ein verlorener Snapshot darf nicht nur in einer Logzeile
    #      stehen, sondern muss der naechsten Sitzung entgegenfallen.
    # Die eigentliche Probe ist das naechste Training; scheitert es wieder, ist der
    # Merkzettel da und die Vermutung widerlegt.
    try:
        import gc
        gc.collect()
        try:
            import torch as _t
            if _t.cuda.is_available():
                _t.cuda.empty_cache()
        except Exception:
            pass
    except Exception:
        pass

    # KEINE eigene Umgebung fuer das Kind (2026-09-09, geprueft statt vermutet).
    # Der erste Entwurf reichte eine Weissliste durch, um einen verbogenen
    # Umgebungsblock als Ursache auszuschliessen. Die Trockenprobe hat das
    # widerlegt UND den Entwurf gleich mit: unter Windows sind die Schluessel in
    # `os.environ` GROSSGESCHRIEBEN, eine Liste mit `SystemRoot` und `OneDrive`
    # trifft sie also nicht -- die so gebaute Umgebung liess PowerShell mit
    # 0x8009001d beim Laden einer Bibliothek scheitern. Mit der GEERBTEN Umgebung
    # laeuft derselbe Aufruf aus derselben Shell mit Rueckgabe 0 durch. Die
    # Umgebung ist damit als Ursache ausgeschlossen, und eine handgebaute waere
    # eine neue Fehlerquelle gewesen.

    def _attempt(attempt: int):
        import subprocess
        # encoding explizit: ohne das dekodiert Python die Ausgabe als cp1252
        # und zerlegt sich an Umlauten (Projektfalle 2026-08-xx).
        # timeout, damit ein haengender Aufruf kein Training festhaelt.
        return subprocess.run(command, capture_output=True, text=True,
                              encoding="utf-8", errors="replace",
                              timeout=1800)

    result = None
    for attempt in (1, 2):
        try:
            result = _attempt(attempt)
        except Exception as e:
            print(f"⚠️  Modell-Snapshot, Versuch {attempt} warf: {e}")
            result = None
        if result is not None and result.returncode == 0:
            print(f"💾 Modell-Snapshot gesichert (restic, Marke run:{version_name}"
                  + (", zweiter Versuch)." if attempt == 2 else ")."))
            return
        if attempt == 1:
            import time as _time
            _time.sleep(5)

    code = result.returncode if result is not None else "Ausnahme"
    print(f"⚠️  Modell-Snapshot fehlgeschlagen (Training davon unberührt), Exitcode {code}:")
    if result is not None:
        for stream in (result.stdout, result.stderr):
            for line in (stream or "").splitlines()[-5:]:
                print(f"    {line}")
    # Merkzettel: der Snapshot ist NACH dem Training von Hand in 4 s nachzuholen.
    try:
        note_path = Path(MODELS_DIR) / f".snapshot_pending_{version_name}.txt"
        note_lines = [
            "Der ereignisgesteuerte Modell-Snapshot dieses Laufs ist fehlgeschlagen "
            f"(Exitcode {code}).",
            "Von Hand nachholen, kostet rund 4 s:",
            "",
            f"    powershell -NoProfile -File tools/snapshot_models.ps1 -Version {version_name}",
            "",
            "Danach diese Datei loeschen. Hintergrund: train.py::_snapshot_models_to_backup.",
        ]
        note_path.write_text(chr(10).join(note_lines) + chr(10), encoding="utf-8", newline=chr(10))
        print(f"    Merkzettel geschrieben: {note_path}")
    except Exception as e:
        print(f"    (Merkzettel konnte nicht geschrieben werden: {e})")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Trainiere das Mosaic-AI Neuronale Netz")
    parser.add_argument("--name", type=str, required=True, help="Name der neuen Version, z.B. v2")
    parser.add_argument("--load", type=str, default=None, help="Name der alten Version für Warm Start, z.B. v1")
    parser.add_argument("--epochs", type=int, default=15, help="Wieviele Epochen")
    parser.add_argument("--resume", action="store_true",
                        help="Abgebrochenen Lauf gleichen Namens am Zwischenstand "
                             "models/alphazero_<name>_resume.pth fortsetzen (Gewichte, Optimizer, "
                             "Scheduler, Historien, Best-Tracker, RNG der letzten abgeschlossenen "
                             "Epoche). Alle uebrigen Flags MUESSEN denen des abgebrochenen Laufs "
                             "entsprechen (Fingerabdruck-Waechter, harter Abbruch bei Abweichung). "
                             "Fehlt der Zwischenstand: harter Abbruch, kein stiller Neustart. "
                             "Anlass: v24-b03 starb 2026-09-05 in Epoche 12/12 durch einen "
                             "Maschinen-Neustart ohne gespeicherten Stand. PAUSE auf Zuruf: "
                             "`touch models/alphazero_<name>.stop` waehrend des Laufs -- er "
                             "speichert nach der laufenden Epoche, loescht die Stopp-Datei und "
                             f"endet mit Exit-Code {PAUSE_EXIT_CODE}; Fortsetzung wie oben.")
    parser.add_argument("--fast-loader", action="store_true",
                        help="Batchweises Holen der Trainingsdaten (EIN Index-Tensor je Feld statt "
                             "256 x __getitem__ plus Collate; corpus_dataset.py::get_batch) und "
                             "pin_memory. Gleiche Batch-Folge und gleiche Zahlen wie der Bestand "
                             "(Beleg: Fall E des Resume-Tests vom 2026-09-06, docs/working_rules.md); Default AUS, "
                             "bis der Beleg fuer das Vollfenster steht. Anlass 2026-09-05: GPU beim "
                             "b04-Training zur Haelfte arbeitslos, Datenpfad auf einem Kern.")
    parser.add_argument("--loader-threads", type=int, default=None,
                        help="torch-Intra-Op-Threads ab Beginn der Epochen-Schleife (nach Datenaufbau "
                             "und Modellbau). Default: unveraendert (torch-Default). Der Lader rechnet "
                             "dann nur Kopier-/Index-Operationen, deren Ergebnis nicht von der Thread-"
                             "Zahl abhaengt. Anlass 2026-12-03: der Pool konkurriert mit dem CPU-Auftrag "
                             "neben dem Training (docs/working_rules.md, GPU und CPU parallel).")
    parser.add_argument("--prefetch-batches", type=int, default=0,
                        help="Anzahl Trainings-Batches, die ein Hintergrund-Thread im Voraus baut "
                             "(get_batch, pin_memory, Entpacken von planes/masks; engine/py/"
                             "batch_prefetch.py). 0 = Bestand (Hauptthread). Gleiche Batches, gleiche "
                             "Reihenfolge; Beleg tools/tests/test_batch_prefetch_parity.py.")
    parser.add_argument("--no-epoch-checkpoint", action="store_true",
                        help="Zwischenstand je Epoche NICHT schreiben (Default: schreiben, "
                             "rund 35 MB, atomar, nach erfolgreichem Ende geloescht). Aendert "
                             "keine Trainingszahl -- nur fuer Laeufe, bei denen die Datei stoert.")
    parser.add_argument("--hidden", type=int, default=None, help="Hidden Layer Größe (Standard: aus config.py)")
    parser.add_argument("--no-early-stop", action="store_true", help="Early Stopping deaktivieren")
    parser.add_argument("--select-by-brier", action="store_true",
                        help="Checkpoint-Auswahl: Brier statt roher Value-Loss im kombinierten Mass (Task #34 -- noetig bei --value-head wdl, sonst waehlt die Auswahl einen praktisch untrainierten frischen Kopf). Default AUS = byte-identisch.")
    parser.add_argument("--weight-average", choices=("none", "ema", "swa"), default="none",
                        help="PREREG_v35_window.md par.16: gemittelter Stand ueber die Epochen-"
                             "Schnappschuesse ab --weight-average-from-epoch (ema: avg = decay*avg + "
                             "(1-decay)*aktuell; swa: gleichgewichtet), je Epoche validiert "
                             "(epoch_history avg_*), BN-Statistik am Ende neu geschaetzt, gespeichert "
                             "als alphazero_<name>_avg.pth/.onnx NEBEN den Bestandsstaenden. Kosten "
                             "HERLEITUNG rund +10 %% Trainingszeit. Default none = byte-identisch.")
    parser.add_argument("--weight-average-decay", type=float, default=0.75,
                        help="EMA-decay je Epoche (nur --weight-average ema; Default 0.75 nach KataGo).")
    parser.add_argument("--weight-average-from-epoch", type=int, default=2,
                        help="Erste Epoche (1-basiert), die ins Mittel eingeht (Default 2).")
    parser.add_argument("--weight-average-select", choices=("final", "brierbest"), default="final",
                        help="PREREG_v35_window.md par.16b: welcher gemittelte Stand als _avg gespeichert "
                             "wird. final = Mittel nach der letzten Epoche (Default, byte-identisch); "
                             "brierbest = der gemittelte Stand mit dem kleinsten eigenen Val-Brier "
                             "(epoch_history avg_value_val_brier, erstes Minimum), BN-Neuschaetzung und "
                             "Schlussvalidierung fuer DIESEN Stand. Nur mit --weight-average ungleich none.")
    parser.add_argument("--wdl-label-smooth", type=float, default=0.0,
                        help="Erosions-Arm A: Label-Smoothing eps auf dem harten WDL-Ziel "
                             "(1 -> 1-eps/2, 0 -> eps/2) -- testet die Memorisierungs-Hypothese. "
                             "Nur zusammen mit --wdl-hard-only. Default 0 = byte-identisch.")
    parser.add_argument("--wdl-bootstrap-destretch", action="store_true",
                        help="Erosions-Arm B: entstaucht den Bootstrap-Anteil des values_wdl-Blends "
                             "per Platt-Streckung (Champion-Fit A/B, siehe --destretch-a/-b) -- "
                             "macht den Stabilisator sauber, ohne Cache-Neubau (bv wird aus "
                             "values_wdl + wdl_outcome rekonstruiert). Nicht mit --wdl-hard-only "
                             "kombinieren. Default AUS = byte-identisch.")
    parser.add_argument("--destretch-a", type=float, default=0.0051,
                        help="Platt-A fuer --wdl-bootstrap-destretch (Default: v19_2d_best-Fit, value_calibration_fit.json 'full').")
    parser.add_argument("--destretch-b", type=float, default=1.9269,
                        help="Platt-B fuer --wdl-bootstrap-destretch (Default: v19_2d_best-Fit).")
    parser.add_argument("--wdl-hard-only", action="store_true",
                        help="Task #34 Audit: WDL-Ziel = ROHER Ausgang (`wdl_outcome`) statt TD-geblendetes "
                             "`values_wdl` -- der Blend-Anteil (bootstrap_value) stammt aus Alt-Netz-Suchen "
                             "(tanh-Kopf, B~1,9) und traegt die gestauchte Alt-Semantik ins neue Ziel. "
                             "Nur zusammen mit --value-head wdl sinnvoll. Default AUS = byte-identisch.")
    parser.add_argument("--no-plot", action="store_true",
                        help="Live-Loss-Plot deaktivieren (z.B. ohne Display)")
    parser.add_argument("--val-frac", type=float, default=0.1,
                        help="Anteil der Spiele-DATEIEN (nicht Züge), der als Val-Split nie "
                             "trainiert wird (Standard: 0.1). 0 deaktiviert den Split.")
    parser.add_argument("--train-file-limit", type=int, default=None,
                        help="Begrenzt die TRAININGS-Dateien (nach Abzug des Val-Splits) auf N "
                             "(Daten-Skalierungs-Ablation, Task #69). Val-Split bleibt unveraendert "
                             "identisch zu einem Lauf ohne dieses Flag.")
    parser.add_argument("--extra-data-dir", type=str, default=None,
                        help="Zusaetzliches Datenverzeichnis, ADDITIV zu DATA_DIR (*.pkl, NICHT "
                             "rekursiv, gleiche Lade-Konvention wie das Standard-Fenster) -- fuer "
                             "Korpora ausserhalb von data/ (z.B. data/ownership_corpus/, siehe "
                             "PREREG_ownership_corpus.md §1: das Standard-Fenster laedt "
                             "Unterordner nicht). Default leer = byte-identisches Bestandsverhalten "
                             "(Task-#28-Muster).")
    parser.add_argument("--lr", type=float, default=None,
                        help="Start-Learning-Rate fuer Adam (Standard: LEARNING_RATE aus config.py, "
                             "aktuell 0.0004). Task #77 (v12b_lr): Warm-Start-Feintuning-Kontrolle "
                             "mit niedrigerer Start-LR.")
    parser.add_argument("--no-snapshot", action="store_true",
                        help="Den OneDrive-Modell-Snapshot nach dem Training auslassen. "
                             "Gedacht fuer Ablations-/Seed-Sweep-Laeufe: der Hook zippt den "
                             "GESAMTEN models/-Ordner (>140 MB) je Lauf, was bei einem Sweep "
                             "mehrere GB fast identischer Archive erzeugt. Fuer echte "
                             "Generationen NICHT setzen -- der Hook ist die Absicherung nach "
                             "dem models/-Datenverlust vom 2026-07-24.")
    parser.add_argument("--seed", type=int, default=None,
                        help="Seed fuer Gewichts-Init und Batch-Shuffling. Default None = "
                             "altes, unseeded Verhalten. Zwei Arme eines A/B mit DEMSELBEN "
                             "Seed unterscheiden sich allein durch die getestete Aenderung "
                             "-- ohne Seed vermischt sich der Effekt mit der Lauf-zu-Lauf-"
                             "Varianz (die in diesem Projekt bis 2026-07-28 nie gemessen wurde).")
    parser.add_argument("--reinit-points-head", action="store_true",
                        help="Den points_head beim Warm-Start NEU initialisieren statt ihn zu "
                             "uebernehmen. Fairer Kontrollarm zu --points-dist-bins: der "
                             "Verteilungs-Kopf kann nicht warm starten (andere Ausgabebreite), "
                             "ein Vergleich gegen einen warm gestarteten Skalar-Kopf vermischt "
                             "sonst 'Verteilung vs Skalar' mit 'frisch vs warm'.")
    parser.add_argument("--points-dist-bins", type=int, default=None,
                        help="Task #12: Anzahl Bins fuer den DISTRIBUTIONALEN Punkte-Kopf. "
                             "0 = aus (Skalar-Regression, Standard). Typisch 51 (C51). Der Kopf "
                             "sagt dann eine Verteilung der tanh-gestauchten Punktedifferenz "
                             "vorher und wird per Kreuzentropie gegen ein HL-Gauss-geglaettetes "
                             "Ziel trainiert; nach aussen wird weiterhin der ERWARTUNGSWERT als "
                             "Skalar ausgegeben (ONNX-Ausgang 'points', die Engine liest per Name). "
                             "ACHTUNG: warm-gestartete points_head-Gewichte passen dann nicht mehr (Shape-Mismatch) und starten frisch -- die Warnung dazu ist erwuenscht.")
    parser.add_argument("--exclude-round5", action="store_true",
                        help="Task #15 B: Runde-5-Samples komplett aus Value-, Points- UND "
                             "Policy-Loss nehmen (Training UND Validierung, damit die "
                             "Checkpoint-Auswahl konsistent ist). Begruendung: das Netz wird "
                             "in Runde 5 nie konsultiert -- net_mcts.rs:2265 bypassed den "
                             "Suchpfad zu round5::choose_action (exakte Alpha-Beta-Suche), "
                             "und der Runde-4-Bootstrap nutzt round5::exact_round5_outcome. "
                             "~17%% der Value- und ~15%% der Policy-Samples liegen dort.")
    parser.add_argument("--lr-schedule", type=str, default="none", choices=["none", "cosine", "plateau"],
                        help="LR-Verlauf ueber die Epochen. 'none' (Standard): konstante LR wie bisher. "
                             "'cosine': CosineAnnealingLR mit T_max=--lr-t-max, ersatzweise --epochs "
                             "(ACHTUNG: bei zu grossem --epochs regelt er faktisch nicht ab -- dann "
                             "--lr-t-max setzen). 'plateau': ReduceLROnPlateau (factor 0.5, patience 2) "
                             "-- adaptiv, fuer Laeufe mit unbekanntem Saettigungspunkt.")
    parser.add_argument("--lr-t-max", type=int, default=None,
                        help="Anneal-Horizont fuer --lr-schedule cosine (T_max in Epochen). "
                             "Ungesetzt (Default): T_max = --epochs, bestandsidentisch. ANLASS: mit "
                             "Early Stopping (Patience 5) endet ein Lauf meist weit vor --epochs, und "
                             "T_max=--epochs heisst dann faktisch konstante LR -- bei --epochs 100 und "
                             "Stopp bei Epoche 15 steht die LR noch bei 94,6%% der Start-LR (Faktor "
                             "(1+cos(pi*t/T_max))/2). Mit diesem Flag wird der Anneal-Horizont auf den "
                             "ERWARTETEN Stopp-Horizont gesetzt, unabhaengig vom Epochen-Deckel. "
                             "Landet als Feld 'lr_t_max' im Trainings-Manifest.")
    parser.add_argument("--value-weight", type=float, default=None,
                        help="Gewicht des Value-Aux-Loss im Gesamt-Loss (Standard: VALUE_WEIGHT aus "
                             "config.py, aktuell 0.2). Task #79 (v12d): VALUE_WEIGHT/POINTS_WEIGHT-Sweep. "
                             "Wirkt nur im Loss/der Checkpoint-Auswahl, nicht im Cache/Targets.")
    parser.add_argument("--points-weight", type=float, default=None,
                        help="Gewicht des Punktestand-Aux-Loss im Gesamt-Loss (Standard: POINTS_WEIGHT "
                             "aus config.py, aktuell 0.5). Siehe --value-weight.")
    parser.add_argument("--value-target-variant", type=str, default="nortv",
                        choices=["default", "nortv", "nortv_r1"],
                        help="Task #84 (rtv-Ablation Phase 1). STANDARD SEIT 2026-07-28: 'nortv' "
                             "(vorher 'default'). Begruendung: v13_nortv_best schlug den Champion "
                             "v12b_lr_best 171:129 allein durch das Weglassen des rtv-Overrides im "
                             "Value-Target, bei zugleich ~3x guenstigerem Self-Play -- und JEDE "
                             "Generation seit v15 wurde ohnehin explizit mit 'nortv' trainiert, der "
                             "alte Default wurde faktisch nie genutzt. Ihn stehen zu lassen war nur "
                             "ein Footgun (Flag vergessen = stillschweigend schlechteres Netz). "
                             "'default' bleibt waehlbar, um Alt-Laeufe byte-identisch zu "
                             "reproduzieren (rtv-Override bevorzugt, wo vorhanden); 'nortv_r1' "
                             "ignoriert den Override nur fuer Runde-1-Zustaende. Aendert den "
                             "HDF5-Cache-Key (siehe corpus_dataset.py::MosaicDataset).")
    parser.add_argument("--value-target-lambda", type=float, default=1.0,
                        help="λ-Misch-Value-Target-Experiment (Willemsen et al. 2021, 'soft-Z' -- "
                             "Varianzreduktion des HAUPT-Value-Targets durch Mischen mit dem "
                             "Root-Suchwert). target = λ*z + (1-λ)*root_q_remapped fuer Samples mit "
                             "geloggtem root_q (Commit 2718b9a, aktuell nur selfplay_v18_*-Dateien), "
                             "sonst bleibt z unveraendert. STANDARD 1.0 = KEIN Mix, byte-identisches "
                             "Bestandsverhalten (values-Tensor bleibt unangetastet). Harte Validierung "
                             "0<=λ<=1 (kein stiller Clamp). Siehe "
                             "corpus_dataset.py::MosaicDataset.apply_value_target_lambda, "
                             "evaluations/PREREG_lambda_target.md. Aendert den HDF5-Cache-Key NICHT "
                             "(root_q ist additiv im Cache, der Mix passiert erst hier). "
                             "KORREKTHEITS-FIX 2026-08-08: bei --value-head wdl mischt dies "
                             "stattdessen 'values_wdl' (Skala [0,1], root_q wird dafuer von [-1,1] "
                             "zurueckgerechnet) -- vorher wirkte λ in dem Fall folgenlos auf "
                             "'values', das der WDL-Kopf gar nicht sieht.")
    parser.add_argument("--value-target-lambda-by-round", type=str, default=None,
                        help="lambda je Runde: fuenf Werte R1..R5, kommagetrennt, je in [0,1] "
                             "(z.B. '0.3,0.4,0.6,0.8,0.9'); ueberschreibt --value-target-lambda. "
                             "Runde ueber das Datensatzfeld `rounds`. Ohne Flag Bestandsverhalten. "
                             "Aendert den Cache-Schluessel NICHT. Rezept-Schluessel "
                             "value_target_lambda_by_round. PREREG_entity_search_generations.md par.4e.")
    parser.add_argument("--save-epoch-models", action="store_true",
                        help="nach jeder Epoche alphazero_<name>_ep<k>.pth schreiben (nur Gewichte "
                             "plus Bauform-Felder), fuer Auswertungen je Epoche. Ohne Flag nichts.")
    parser.add_argument("--file-list", type=str, default=None,
                        help="Fenster als explizite Dateiliste (ein Basename je Zeile, "
                             "#-Kommentare erlaubt). Fehlende Eintraege = harter Abbruch. "
                             "Gegenstueck zu build_cache_incremental --file-list; gedacht "
                             "fuer rotierende Fenster, die sich nicht als Regex schreiben "
                             "lassen.")
    parser.add_argument("--surprise-alpha", type=float, default=0.0,
                        help="Ueberraschungs-Gewichtung des Policy-Verlusts (v23-b03, "
                             "PREREG_policy_surprise_weighting.md par.3a): Gewicht je Sample "
                             "= (KL(Ziel||Netz) / Batch-Mittel)^alpha, gekappt auf [0,25; 4,0] "
                             "und auf Mittel 1 normiert. 0.0 (Default) = bestandsidentisch, "
                             "der Block wird dann ganz uebersprungen.")
    parser.add_argument("--surprise-confidence-min", type=float, default=0.0,
                        help="Sicherheits-Tor fuer --surprise-alpha (v24-b05, "
                             "PREREG_policy_surprise_weighting.md par.10): die Ueberraschungs-"
                             "gewichtung greift nur bei Stichproben, deren (geschaerftes) Policy-"
                             "Ziel eine Top-1-Wahrscheinlichkeit >= Schwelle hat; alle anderen "
                             "behalten Gewicht 1 (vor der Normierung). 0.0 (Default) = kein Tor.")
    # Ohne choices: der Name wird in certainty_config_error gegen CERTAINTY_MEASURES geprueft (die
    # Parser-Tests bauen den Parser ohne Importe, tools/tests/source_parser.py).
    parser.add_argument("--policy-certainty-measure", dest="policy_certainty_measure", default=None,
                        help="g4 T4 (policy_certainty.py): Policy-Verlust nach Zielsicherheit gewichten. "
                             "Mass aus dem Policy-Ziel (target_entropy = 1 - H/ln(n_legal)); Gewicht = "
                             "(Mass/Mittel)^alpha, gekappt [0,25; 4,0], Mittel 1. Ungesetzt = Bestand.")
    parser.add_argument("--policy-certainty-alpha", dest="policy_certainty_alpha", type=float,
                        default=None, help="g4 T4: Exponent, Pflicht mit --policy-certainty-measure.")
    parser.add_argument("--moon-target-source", choices=["label", "played"], default="label",
                        help="Quelle des Moon-Order-Trainingsziels (PREREG_moon_stack_order.md "
                             "par.12.1, Arm v29-b04). 'label' = Bestand: das Record-Feld "
                             "moon_order_target -- laut par.12.0 ein No-Op, weil sein Bewerter "
                             "die Fabriken nicht liest und das Label IMMER die kanonische "
                             "Reihenfolge ist. 'played' = die von der SUCHE bevorzugte "
                             "Reihenfolge aus der policy-Verteilung des Records (bei aktivem "
                             "Fan-out traegt jeder Kandidat seine moon_order mit "
                             "Besuchswahrscheinlichkeit) -- braucht KEINE neue Erzeugung. "
                             "Aendert die gecachten Ziele und geht deshalb in den "
                             "Fenster-Cache-Schluessel ein.")
    parser.add_argument("--moon-loss-weight", type=float, default=1.0,
                        help="Gewicht des Moon-Order-Terms im Policy-Loss (train.py: "
                             "plackett_luce_moon_loss, auf sun_mask gemittelt und auf p_loss "
                             "addiert). STANDARD 1.0 = byte-identisches Bestandsverhalten. "
                             "0.0 ueberspringt den Term GANZ (kein Device-Transfer der "
                             "moon_targets, keine 5-Schritt-Schleife). Anlass: "
                             "evaluations/PREREG_implementation_review_unprimed.md Befund 2 -- "
                             "moon_order_target ist ein belegter No-Op (self_play.rs:678-685 "
                             "scort alle Permutationen identisch, perms[0] gewinnt), der Kopf "
                             "trainiert auf Rauschen und zieht laut Task #38 potenziell ~1/3 "
                             "des Policy-Gradienten. Harte Validierung >= 0 (kein stiller Clamp, "
                             "Muster --value-target-lambda). Aendert den HDF5-Cache-Key NICHT "
                             "(reiner Loss-Knopf, die Ziele im Cache bleiben unberuehrt). Wirkt "
                             "nur mit --moon-head (K7): ohne Mondkopf gibt es keinen Mondverlust.")
    parser.add_argument("--opp-points-head", action="store_true",
                        help="Task #28 (PREREG_task28_aggression.md): additiven opp_points_head "
                             "aktivieren (reine GEGNER-Punkteprognose, gleiche Architektur wie der "
                             "skalare points_head, Gewicht=POINTS_WEIGHT, MSE, maskiert wo das "
                             "Cache-Feld 'opp_points_forecast' fehlt/0 ist). STANDARD AUS -- ohne "
                             "dieses Flag byte-identisches Bestandsverhalten (Kopf existiert nicht "
                             "im Modell, kein ONNX-Output 'opp_points'). Der opp-Loss geht NICHT in "
                             "val_combined/die Checkpoint-Auswahl ein (Bestandsmetrik bleibt "
                             "unveraendert vergleichbar mit Alt-Laeufen), nur separat geloggt. "
                             "--load von einem Alt-Checkpoint OHNE diesen Kopf funktioniert "
                             "(fehlende Keys -> frisch initialisiert, Rest warm).")
    parser.add_argument("--moon-head", action="store_true",
                        help="K7 (PREREG_entity_search_generations.md par.6): das neue Netz MIT "
                             "Mondkopf bauen (5 Plackett-Luce-Logits, ONNX-Ausgang 'moon'). "
                             "STANDARD AUS: neue Netze haben keinen Mondkopf, bei 414er-Netzen "
                             "entscheidet in der Suche der Mondknoten; fehlt der Ausgang, liest die "
                             "Engine Gleichverteilung bzw. die kanonische Reihenfolge. Ohne das Flag "
                             "faellt auch der Mondverlust weg (--moon-loss-weight wirkungslos), und "
                             "ein --load-Checkpoint mit Mondkopf verliert ihn mit Hinweis.")
    parser.add_argument("--no-head-warmstart", action="store_true",
                        help="Nutzer-Auftrag 2026-08-11: deaktiviert die gezielte Teiluebernahme "
                             "formabweichender Koepfe beim Warm-Start (Standard: AN, siehe "
                             "head_warmstart.py::apply_head_warmstart() fuer beide Faelle/Details). "
                             "Mit diesem Flag: Bestandsverhalten (formabweichende Tensoren werden "
                             "immer zufaellig neu gewuerfelt) -- fuer den A/B 'Warmstart gegen "
                             "Zufall'.")
    parser.add_argument("--encoder", type=str, default="2d", choices=["2d", "entity"],
                        help="Task #11 Phase 2. Der flache Encoder ('flat', MosaicNet) ist seit K7 "
                             "(2026-11-30) entfernt. '2d': Mosaic2DNet -- "
                             "Conv-Zweig auf state_to_planes ([76,6,6]) + Flach-Zweig auf demselben "
                             "708er-Vektor, spaete Fusion (siehe archive/design_2d_encoder.md). "
                             "Aendert den HDF5-Cache-Key (Suffix '+enc2d_v1', der Flach-Cache derselben "
                             "Dateiliste bleibt unberuehrt). --load erwartet dann einen 2D-Checkpoint "
                             "(harter Fehler bei Encoder-Mismatch statt stillem Teil-Load). "
                             "'entity' (2026-11-22, PREREG_entity_attention_architecture.md): "
                             "MosaicEntityNet, Attention ueber die 36 Zellen der Planes statt Conv, "
                             "sonst wie '2d' (gleiche Daten, gleicher Cache, gleiche Koepfe).")
    parser.add_argument("--entity-d-model", dest="entity_d_model", type=int, default=48,
                        help="Nur --encoder entity: Token-Breite (48 = groessengleich zu Tessa, "
                             "2.864.201 gegen 2.875.769 Parameter).")
    parser.add_argument("--entity-layers", dest="entity_layers", type=int, default=2,
                        help="Nur --encoder entity: Zahl der Attention-Bloecke.")
    parser.add_argument("--entity-heads", dest="entity_heads", type=int, default=4,
                        help="Nur --encoder entity: Attention-Koepfe je Block.")
    parser.add_argument("--value-head", type=str, default="tanh", choices=list(VALUE_HEAD_VARIANTS),
                        help="Task #34 (STATUS.md 'Sieg/Niederlage-Ziel wiederherstellen'). 'tanh' "
                             "(Standard, Bestandsverhalten byte-identisch): Skalar-Regressionskopf, "
                             "MSE auf der weichen Punkte-Marge ('values'). 'wdl': 2-Logit-Softmax-"
                             "Klassifikationskopf, Kreuzentropie mit weichen Labels auf der harten "
                             "Sieg/Niederlage-Wahrscheinlichkeit ('values_wdl') -- `forward()` gibt an "
                             "der BESTEHENDEN Position weiterhin `2*P(Sieg)-1` aus (identische Skala/"
                             "Position, `net_mcts.rs::value_to_win_prob` unveraendert kompatibel, keine "
                             "Rust-Aenderung noetig). Schaltet ZIEL+LOSS+ARCHITEKTUR gemeinsam um. "
                             "ACHTUNG: val_combined ist zwischen 'tanh'- und 'wdl'-Laeufen NICHT "
                             "vergleichbar (andere Loss-Einheit) -- fuer den Arm-Vergleich den "
                             "geloggten/gespeicherten Value-Brier-Score nutzen (arm-uebergreifend "
                             "vergleichbar). Checkpoint speichert die Wahl; "
                             "`build_model_from_checkpoint`/`value_head_variant_from_state` erkennen "
                             "sie rueckwirkend aus dem state_dict, Alt-Checkpoints bleiben unveraendert "
                             "ladbar (gleiches Muster wie --points-dist-bins/--opp-points-head).")
    parser.add_argument("--ranking-loss-weight", type=float, default=0.0,
                        help="Task #35b (Research-Report Idee 7.1, 'Ranking-Loss auf Geschwister-Q'). "
                             "Zusaetzlicher paarweiser RankNet-Stil-Loss auf den Policy-LOGITS: fuer "
                             "Geschwister-Kandidaten (Top-8 Root-Q-Paare je Zustand, "
                             "RANKING_CACHE_FIELDS in neural_net.py) mit klarer Q-Differenz "
                             "(|dq|>0.02) soll der Kandidat mit dem groesseren Suchwert Q auch den "
                             "groesseren Policy-Logit bekommen -- ergaenzt die bestehende Kreuzentropie "
                             "auf der Besuchs-Softmax (die nur die Gesamtverteilung trifft, nicht "
                             "explizit die paarweise Reihenfolge). STANDARD 0.0 = AUS, dann komplett "
                             "uebersprungen (kein neuer Modell-Kopf, kein Gradient, byte-identisches "
                             "Bestandsverhalten). Gewicht multiplikativ ins Gesamt-Loss, geht NICHT in "
                             "val_combined/die Brier-Checkpoint-Auswahl ein -- separat geloggt "
                             "(Trainings-Loss + deskriptive paarweise Val-Ranking-Accuracy). Nur "
                             "nutzbar auf Zuegen mit `pol_w>0` UND geloggtem Geschwister-Set "
                             "(v19wdl/v19wdlann-Sockel-Partien; policy-maskierte Schwarm-Partien tragen "
                             "kein nutzbares Set, Maske dort 0).")
    parser.add_argument("--margin-thresholds", action="store_true",
                        help="E2-Arm (PREREG_evaluator_pretests.md par.4/par.8a, PREREG_v34_window.md "
                             "par.3): Proportional-Odds-Zusatzverlust am WDL-Logit z = l1 - l0, "
                             "P(Marge > t) = sigmoid(z - t/s_r) mit festen Schwellen t in "
                             "{-10,-5,+5,+10} Punkten auf die Endmarge (scores_unclamped, Sicht des "
                             "Ziehers; OHNE t=0, Nutzer 2026-10-02) und fuenf lernbaren Rundenskalen "
                             "s_r (kein neuer Kopf, nicht im Checkpoint-Modell). Braucht --value-head wdl und Cache-Bloecke/Monolith mit "
                             "MOSAIC_CACHE_FINAL_MARGIN=1 (Zusatzfeld final_margin, eigener Schluessel "
                             "in BEIDEN Namensraeumen); train.py setzt die Variable selbst. STANDARD AUS "
                             "= byte-identisches Bestandsverhalten.")
    parser.add_argument("--margin-threshold-weight", type=float, default=1.0,
                        help="E2-Arm: Gewicht des Margen-Schwellen-Terms RELATIV zum Wertverlust "
                             "(Gesamtfaktor value_weight * dieser Wert). 1.0 = der Term (Mittel ueber "
                             "fuenf BCEs, also dieselbe Einheit wie die eine BCE des Wertverlusts) wiegt "
                             "so viel wie der bestehende Wertterm. Nur mit --margin-thresholds wirksam.")
    parser.add_argument("--margin-target", dest="margin_target", type=str, default="rest",
                        choices=["rest", "end"],
                        help="Ast M (PREREG_entity_search_generations.md par.4j), nur mit --value-head "
                             "margin: 'rest' = der Kopf sagt den offenen Rest M* - m_now voraus (m_now "
                             "= Differenz der angezeigten Punktestaende, im Graphen aus dem "
                             "Flachvektor), 'end' = die Endmargin M* selbst (Kontrollarm in M1).")
    parser.add_argument("--margin-value-subsample-q", dest="margin_value_subsample_q", type=float,
                        default=1.0,
                        help="M1c (PREREG_entity_value_target.md par.4j), nur mit --value-head margin: "
                             "der Margin-Wertverlust zaehlt je Partie nur einen Anteil q der Zustaende, "
                             "deterministisch aus (Partie, Epoche, Seed), jede Epoche neu; Partien aus "
                             "der Zeilenreihenfolge rekonstruiert (margin_dist.reconstruct_game_index). "
                             "Keine Hochskalierung der Gewichte. 1.0 = Bestand (bitgleich).")
    parser.add_argument("--margin-value-subsample-q-by-round", dest="margin_value_subsample_q_by_round",
                        type=str, default=None,
                        help="q je Runde (par.4j), Komma-Liste R1..R5 in (0, 1], z. B. "
                             "'0.25,0.25,0.5,1,1'; gezogen je (Partie, Runde). Schliesst "
                             "--margin-value-subsample-q < 1 aus. Ungesetzt = Bestand.")
    parser.add_argument("--margin-form-sigma", dest="margin_form_sigma", type=float, default=None,
                        help="g2-b47 (PREREG_entity_shared_base_towers.md par.5d), nur mit --value-head "
                             "margin und --value-target-lambda-by-round: weiches Form-Ziel, Glocke der "
                             "Breite sigma (Punkte, > 0) um den Zielbereich, auf die realisierte Seite "
                             "beschnitten (margin_dist.soft_form_target); Seiten-Term unveraendert. "
                             "Schliesst --margin-form-sigma-by-round aus. Ungesetzt = Bestand (bitgleich).")
    parser.add_argument("--margin-form-sigma-by-round", dest="margin_form_sigma_by_round", type=str,
                        default=None,
                        help="g2-b47 Stufen c/d (par.5d): Glockenbreite je Runde, Komma-Liste R1..R5 "
                             "(Punkte, je > 0), z. B. '2.04,1.96,1.80,1.49,0.94'. Sonst wie "
                             "--margin-form-sigma (schliesst es aus). Ungesetzt = Bestand.")
    # Folgearme der Tuerme (PREREG_entity_shared_base_towers.md par.5c-par.5e); alle Defaults = Bestand.
    parser.add_argument("--first-epoch-snapshots", dest="first_epoch_snapshots", type=str, default=None,
                        help="g2-b42 (par.5c): Zwischenstaende innerhalb der ersten Epoche, Anteile als "
                             "Komma-Liste in (0, 1), z. B. '0.25,0.5,0.75'; Dateien "
                             "alphazero_<name>_e1p25.pth usw. Ungesetzt = Bestand.")
    parser.add_argument("--epoch-snapshots", dest="epoch_snapshots", type=str, default=None,
                        help="g2-b81 bis g2-b85 (PREREG_entity_g2_window.md par.5b): wie "
                             "--first-epoch-snapshots, aber in JEDER Epoche E; Dateien "
                             "alphazero_<name>_e<E>p25.pth usw. (Epoche 1 = gleiche Namen). Schliesst "
                             "--first-epoch-snapshots aus. Ungesetzt = Bestand.")
    parser.add_argument("--lr-schedule-start-epoch", dest="lr_schedule_start_epoch", type=float,
                        default=0,
                        help="g2-b82/g2-b83 Stufe 2 (PREREG_entity_g2_window.md par.5b, Bau (b)): "
                             "Cosine-Plan um K Epochen versetzt beginnen, K = im Ursprungslauf fertige "
                             "Epochen. Epoche 1 dieses Laufs bekommt die LR der Epoche K+1 eines "
                             "durchgehenden Laufs mit gleichem T_max (lr0 * (1+cos(pi*K/T_max))/2), in "
                             "jeder Parametergruppe. Verlangt --lr-schedule cosine, --lr-t-max und "
                             "K + --epochs <= --lr-t-max; schliesst --resume aus. 0 (Default) = Bestand. "
                             "g3-b10: K darf einen Bruchteil tragen (z.B. 0.75 = Zwischenstand e1p75): "
                             "Epoche 1 dieses Laufs ist dann die Rest-Epoche hinter dem Zwischenstand "
                             "(LR der Plan-Epoche floor(K)+1), danach ganze Epochen; floor(K) + --epochs "
                             "<= --lr-t-max; nicht mit --epoch-snapshots/--first-epoch-snapshots.")
    parser.add_argument("--towers-value-base-grad-scale", dest="towers_value_base_grad_scale",
                        type=float, default=None,
                        help="g2-b44/g2-b46 (par.5c): S3 liest die Basis mit Gradient mal s in (0, 1] "
                             "statt abgeklemmt; in Phase 2 lernt die Basis dann mit (S2 und die "
                             "S1-Koepfe bleiben eingefroren). Ungesetzt = abgeklemmt (Bestand).")
    parser.add_argument("--towers-value-base-lr-scale", dest="towers_value_base_lr_scale",
                        type=float, default=None,
                        help="g2-b44 (par.5c, Bauform GEAENDERT 2026-12-06): eigene Parametergruppe der "
                             "Basis (S1-Rumpf, Flach-Zweig) mit Lernrate f mal der des Wert-Turms, f in "
                             "(0, 1], gleicher Plan. Nur Phase 2 mit --towers-value-base-grad-scale. "
                             "Ungesetzt = eine Gruppe (Bestand).")
    parser.add_argument("--towers-freeze-value-tower", dest="towers_freeze_value_tower",
                        action="store_true",
                        help="g2-b46 Abschnitt B (par.5c): nur Phase 1, S3 fest; Basis und Policy lernen.")
    parser.add_argument("--towers-value-block", dest="towers_value_block", action="store_true",
                        help="g2-b45 (par.5c): eigener oberster Rumpfblock fuer den Wert, Kopie des "
                             "letzten Entity-Blocks samt Abschluss-Norm, lernt mit S3.")
    parser.add_argument("--towers-value-head-param", dest="towers_value_head_param", type=str,
                        default=None, choices=["logistic", "logistic2"],
                        help="g2-b51 (par.5e): parametrischer Wertkopf (logistic: Lage, Skala; "
                             "logistic2: Lage, zwei Skalen); nur mit --towers-value-init cold.")
    parser.add_argument("--value-head-param", dest="value_head_param", type=str,
                        default=None, choices=["logistic", "logistic2"],
                        help="g3-b09 (PREREG_entity_g3_window.md par.15): parametrischer Wert-HAUPTkopf "
                             "am GEMEINSAMEN Entity-Netz (logistic: Lage, Skala). Mit --load: alles "
                             "warm, nur value_head.2/.3 neu. Nur mit --value-head margin; Rundenbloecke "
                             "bleiben frei.")
    parser.add_argument("--margin-form-teacher", dest="margin_form_teacher", type=str, default=None,
                        help="g2-b49 (par.5d): Lehrer-Version (models/alphazero_<v>.pth) fuer das "
                             "Form-Ziel mu * Form(Ende) + (1 - mu) * Form(Lehrer). Ungesetzt = Bestand.")
    parser.add_argument("--margin-form-teacher-mu", dest="margin_form_teacher_mu", type=float,
                        default=None, help="g2-b49: mu in [0, 1], Pflicht mit --margin-form-teacher.")
    parser.add_argument("--margin-form-teacher-source", dest="margin_form_teacher_source", type=str,
                        default="same", choices=["same", "next_round"],
                        help="g2-b49: 'same' (Stufe a, Lehrer am selben Zustand) oder 'next_round' "
                             "(Stufe b, erster Zustand der Folgerunde, um die verbuchte Margin verschoben).")
    parser.add_argument("--margin-form-teacher-output", dest="margin_form_teacher_output", type=str,
                        default="main", choices=["main", "round_blocks"],
                        help="g2-b49: Lehrer-Ausgang; 'main' = Hauptkopf margin_logits (Bestand), "
                             "'round_blocks' = margin_leaf_logits wie im Spiel am Blatt (Block der "
                             "Runde der Tabellenzeile in R1-R4, Hauptkopf in R5); verlangt A1-Bloecke.")
    parser.add_argument("--margin-form-teacher-scope", dest="margin_form_teacher_scope", type=str,
                        default="form", choices=["form", "full"],
                        help="par.5b (ENTSCHEID 2026-12-08): 'form' = Bestand (Lehrer nur im "
                             "Form-Term, auf die eingetretene Seite beschnitten); 'full' = je Zeile "
                             "mu * Bestandsverlust ohne Lehrer + (1 - mu) * Kreuzentropie gegen die "
                             "ganze Lehrer-Verteilung. Nur mit --margin-form-teacher.")
    parser.add_argument("--margin-form-search-mu", dest="margin_form_search_mu", type=float,
                        default=None,
                        help="g3 Faktor C (par.3, Fenster par.6): Form-Ziel des Margin-Kopfs als "
                             "mu * Form(echtes Ende) + (1 - mu) * Form(Glocke aus der Suche), mu in "
                             "[0, 1] (Plan: 0,3). Glocke aus den Record-Feldern root_margin_mean/"
                             "-sq_mean; Zeilen ohne Momente: reines Partie-Ende. Braucht "
                             "MOSAIC_CACHE_ROOT_MARGIN_MOMENTS=1, --value-head margin und "
                             "--value-target-lambda-by-round. Ungesetzt = Bestand.")
    parser.add_argument("--weight-decay", dest="weight_decay", type=float, default=0.0,
                        help="g3 Faktor E (par.3): > 0 = AdamW mit entkoppeltem Weight Decay auf dem "
                             "ganzen Netz (Plan: 1e-4); Verlustgewichte und E2-Skala bleiben bei 0. "
                             "0 = Bestand (Adam ohne Weight Decay).")
    parser.add_argument("--margin-value-subsample-unit", dest="margin_value_subsample_unit", type=str,
                        default="row", choices=["row", "game"],
                        help="g2-b31 (PREREG_entity_g2_window.md, 'Wert-Unterstichprobe auf Partie-"
                             "Ebene'), nur mit --value-head margin: Einheit der Stichprobe von "
                             "--margin-value-subsample-q. 'row' = Bestand (je Partie ein Anteil q der "
                             "Zeilen, jede Epoche neu); 'game' = jede Partie zaehlt mit ALLEN Zeilen in "
                             "genau jeder (1/q)-ten Epoche (Versatz aus hash(Partie, Seed)), sonst gar "
                             "nicht; q muss ein Stammbruch < 1 sein. Nicht mit "
                             "--margin-value-subsample-q-by-round.")
    parser.add_argument("--policy-weight", dest="policy_weight", type=float, default=1.0,
                        help="Tuerme g2-b32/g2-b33 (PREREG_entity_g2_window.md 'Zwei eigens "
                             "trainierte Tuerme'): Faktor auf den Policy-Verlust (inkl. Mondterm). "
                             "1.0 = Bestand. 0 = der Term wird nicht addiert (kein Gradient), aber "
                             "weiter gemessen und protokolliert. Nur mit --loss-weighting fixed; "
                             "nicht 0 zusammen mit --ranking-loss-weight > 0.")
    parser.add_argument("--opp-points-weight", dest="opp_points_weight", type=float, default=None,
                        help="Eigenes Gewicht des Gegnerpunkte-Verlusts (nur mit --opp-points-head). "
                             "Ungesetzt = Bestand (folgt dem Punktegewicht). 0 = kein Gradient, "
                             "weiter gemessen. Nur mit --loss-weighting fixed. Alle vier Gewichte "
                             "(Policy, Wert, Punkte, Gegnerpunkte) 0 zugleich = Abbruch.")
    parser.add_argument("--entity-architecture", dest="entity_architecture", type=str, default="joint",
                        choices=["joint", "towers"],
                        help="g2-b35 (evaluations/PREREG_entity_shared_base_towers.md par.3), nur mit "
                             "--encoder entity: 'joint' = Bestand (MosaicEntityNet, alle Koepfe auf einer "
                             "Fusion); 'towers' = MosaicEntityTowersNet (engine/py/entity_towers_net.py): "
                             "S1 = Rumpf + Flach-Zweig mit points-Kopf, S2 = eigene Fusion + Policy, S3 = "
                             "eigene Fusion + Wert-Seite, liest S1 abgeklemmt; kein Mond; opp_points nur "
                             "mit --opp-points-head (g2-b39: Kopf an S1, nur im Training, nicht im Export). "
                             "Warmstart aus einem gemeinsamen Netz: Fusion nach S2 und S3 kopiert, points "
                             "neu. Steht in Manifest, Checkpoint-Feld und Marker-Puffer.")
    parser.add_argument("--towers-phase", dest="towers_phase", type=int, default=None, choices=[1, 2],
                        help="g2-b35, Pflicht mit --entity-architecture towers: 1 = trainiert alles mit "
                             "Verlustgewicht != 0 (Rezept: --value-weight 0, S3 ruht); 2 = S1, S2 und "
                             "points-Kopf eingefroren (auch BatchNorm), nur der Wert-Turm lernt; braucht "
                             "--load eines Tuerme-Checkpoints, --policy-weight 0, --points-weight 0.")
    parser.add_argument("--towers-value-width", dest="towers_value_width", type=int, default=None,
                        help="g2-b36..b38 (PREREG_entity_shared_base_towers.md par.5b), nur mit "
                             "--entity-architecture towers: Breite beider Schichten der Wert-Fusion "
                             "(S3); Wertkopf und Rundenbloecke lesen diese Breite. Ungesetzt = "
                             "hidden_size (Bestand). Steht in Manifest, Checkpoint-Feld und in den "
                             "Gewichten (beim Laden daraus gelesen). Abweichend vom Start-Checkpoint "
                             "nur mit --towers-value-init cold.")
    parser.add_argument("--towers-value-init", dest="towers_value_init", type=str, default="copy",
                        choices=["copy", "cold"],
                        help="g2-b36..b38 (par.5b), nur mit --entity-architecture towers: 'copy' = "
                             "Wert-Turm aus --load (Bestand); 'cold' = nur Phase 2, S1, S2 und points "
                             "aus --load, S3 (value_fusion, value_head, margin_round_heads) neu mit "
                             "dem Seed des Laufs. Pflicht, wenn --towers-value-width von der Breite "
                             "im Start-Checkpoint abweicht.")
    parser.add_argument("--towers-value-head-hidden", dest="towers_value_head_hidden", type=int,
                        default=None,
                        help="g2-b11 (PREREG_entity_shared_base_towers.md par.5b), nur mit "
                             "--entity-architecture towers und --towers-value-init cold: versteckte "
                             "Breite des Wert-HAUPTkopfs (value_head), Ausgang unveraendert. Ungesetzt "
                             "= 64 (Bestand); points-Kopf und Rundenbloecke bleiben bei 64. Steht in "
                             "Manifest und Fingerabdruck nur, wenn gesetzt; beim Laden aus den Gewichten.")
    parser.add_argument("--loss-weighting", dest="loss_weighting", type=str, default="fixed",
                        choices=["fixed", "uncertainty_heads", "uncertainty_heads_rounds"],
                        help="par.4k (PREREG_entity_value_target.md): 'fixed' = Handgewichte "
                             "(Bestand, bitgleich); 'uncertainty_heads' = je Kopf (Wert, Punkte, "
                             "Gegnerpunkte) ein lernbares s, Term exp(-s) L + s/2 (Kendall et al. "
                             "2018), Start s = -ln(Handgewicht), Policy fest 1; "
                             "'uncertainty_heads_rounds' = zusaetzlich je Runde 1..5 ein s_r fuer den "
                             "Margin-Wertverlust (nur --value-head margin), Start 0. Gelernte "
                             "Gewichte je Epoche in epoch_history[].loss_weights.")
    parser.add_argument("--input-rescale-v1", dest="input_rescale_v1", action="store_true",
                        help="g2-b13 Weg B (PREREG_entity_g2_window.md Armtabelle g2-b13): das Netz "
                             "skaliert drei Eingangsgruppen IM GRAPHEN (Buchung x 100/12, Kanal 77 / 6, "
                             "Kanal 78 / 3); Merkmalsbau und Caches unveraendert. Rezeptfeld "
                             "`input_rescale_v1: true`. Checkpoints tragen input_rescale='v1', der Export "
                             "schreibt metadata_props mosaic.input_rescale=v1. --load von einem "
                             "'none'-Checkpoint erlaubt, von 'v1' ohne Schalter Abbruch; --resume nur in "
                             "derselben Fassung. Standard AUS = Bestand.")
    parser.add_argument("--margin-round-blocks", dest="margin_round_blocks", type=str, default="none",
                        choices=["none", "leaf", "feed"],
                        help="Feste Arme A1/A2 (PREREG_entity_value_target.md par.4k), nur mit "
                             "--value-head margin und --loss-weighting fixed: vier vom Rumpf "
                             "abgekoppelte Ausgabebloecke des Margin-Kopfs fuer R1..R4, Block r "
                             "lernt nur aus Zeilen der Runde r (Ziel, Maske, Beimischung, Stichprobe "
                             "wie der Hauptausgang, Gewicht value_weight). 'leaf' (A1): `value` liest "
                             "in R1-R4 den Block der Runde, in R5 den Hauptausgang; 'feed' (A2): der "
                             "Hauptausgang bekommt die vier Rundenverteilungen (abgekoppelt) als "
                             "Eingabe, `value` liest ihn ueberall. 'none' = Bestand (bitgleich).")
    parser.add_argument("--margin-leaf-mode", dest="margin_leaf_mode", type=str, default="p",
                        choices=["p", "eu"],
                        help="Ast M, nur mit --value-head margin: welcher Wert unter `value` "
                             "ausgegeben wird, 'p' = P(x > 0) + 0,5 P(x = 0), 'eu' = 0,5 + E[u(x)] "
                             "mit u = sigmoid(0,25 x) - 0,5. Beide stehen zusaetzlich als value_p "
                             "und value_eu im Netz.")

    parser.add_argument("--cache-file", type=str, default=None,
                        help="Vorab gebauten Trainings-Cache BENUTZEN statt ihn hier seriell zu "
                             "bauen (Schlachtplan A0 Schritt 2c, PREREG_cache_build_time.md). "
                             "Gebaut wird er mit tools/build_cache_parallel.py (parallel, ~36 min) "
                             "oder tools/build_cache_incremental.py --merge-out (mitlaufend "
                             "waehrend der Erzeugung); der serielle Selbstbau kostet auf dem "
                             "vollen Korpus ~2,6 h und liegt dabei VOR jeder Trainingsfrage. "
                             "WAECHTER: die Datei muss ihren Fenster-Schluessel als HDF5-Attribut "
                             "tragen UND er muss zum aktuell gerechneten passen -- sonst harter "
                             "Abbruch mit beiden Schluesseln im Text. Ein Cache ohne Attribut wird "
                             "ABGELEHNT (Nachruesten: tools/stamp_cache_key.py). Der Schluessel "
                             "haengt an der DATEILISTE, also auch an --val-frac, "
                             "--train-file-limit und MOSAIC_DATA_EXCLUDE: ein ueber ALLE "
                             "data/*.pkl gebauter Cache passt nur zu einem Lauf mit --val-frac 0 "
                             "und ohne --train-file-limit. Gilt NUR fuer den Trainings-Datensatz; "
                             "der Val-Split behaelt seinen eigenen Cache. STANDARD None = "
                             "Bestandsverhalten unveraendert.")
    parser.add_argument("--overwrite-model", dest="overwrite_model", action="store_true",
                        help="Code-Review 2026-09-26 #23: bestehende Ergebnis-Checkpoints "
                             "models/alphazero_<name>[_best|_brierbest].pth ausdruecklich "
                             "ueberschreiben. Ohne das Flag bricht der Lauf VOR dem Datenaufbau "
                             "ab, sobald einer davon existiert. --resume ist ausgenommen (setzt "
                             "absichtlich denselben Namen fort).")

    # Rezeptdatei: EIN zusaetzlicher Schritt statt des direkten parse_args-Aufrufs --
    # ohne --recipe ein normaler parse_args (plus --recipe/--class).
    try:
        args, _recipe_overrides = apply_to_parser(
            parser, None,
            _RECIPE_PRE["recipe"] if _RECIPE_PRE else None,
            _RECIPE_PRE["class"] if _RECIPE_PRE else None,
            tool="train")
    except RecipeError as e:
        parser.error(str(e))
    # `apply_to_parser` hebt `required` fuer Rezept-dests auf; null im Rezept
    # (Platzhalter) darf daraus keinen Lauf ohne Namen machen.
    if args.name is None:
        parser.error("--name fehlt (im Rezept null oder nicht gesetzt)")
    _recipe_info = None
    if _RECIPE_PRE is not None:
        _recipe_info = {"recipe": _RECIPE_PRE["recipe"], "class": _RECIPE_PRE["class"],
                        "overrides": _recipe_overrides}
        # Waechter wie im Self-Play: hat das Rezept `expect_engine_config`,
        # wird es gegen das geladene Wheel geprueft, bevor Daten geladen werden.
        _expected = expected_engine_config(_RECIPE_PRE["recipe"], _RECIPE_PRE["class"])
        if _expected:
            import mosaic_rust as _mr_check
            _deviations = check_engine_config(json.loads(_mr_check.engine_config_json()), _expected)
            if _deviations:
                raise SystemExit("❌ Rezept-Waechter: engine_config weicht vom Rezept "
                                 "(expect_engine_config) ab -- Abbruch vor dem Training:\n  - "
                                 + "\n  - ".join(_deviations))
            _recipe_info["engine_config_check"] = {"expected": _expected, "deviations": [],
                                                   "source": "train.py-Prozess"}

    # Der BLOCK-Schluessel liest den Schalter aus der Umgebung
    # (file_cache_key._moon_target_source_key) -- ohne dieses Setzen wuerde ein
    # b04-Lauf die Bloecke von b03 mit den LABEL-Zielen wiederverwenden.
    os.environ["MOSAIC_MOON_TARGET_SOURCE"] = args.moon_target_source
    # E2-Arm: der Cache-Knopf folgt dem Flag (Muster der Zeile darueber), damit
    # Fenster- und Val-Schluessel `+finalmargin_v1` tragen. Ohne Flag wird NICHTS
    # gesetzt -- der Umgebungs-Fingerabdruck des Bestands bleibt unveraendert;
    # eine von aussen gesetzte Variable ohne Flag faengt train() mit Abbruch ab.
    if args.margin_thresholds:
        os.environ["MOSAIC_CACHE_FINAL_MARGIN"] = "1"
    # Ast M: der Cache-Knopf folgt dem Kopf (Muster E2 darueber).
    if args.value_head == "margin":
        os.environ["MOSAIC_CACHE_MARGIN_DIST"] = "1"
    train(points_dist_bins=args.points_dist_bins, reinit_points_head=args.reinit_points_head,
          version_name=args.name, load_version=args.load, input_epoch=args.epochs,
          hidden_size=args.hidden, early_stop=not args.no_early_stop,
          select_by_brier=args.select_by_brier, wdl_hard_only=args.wdl_hard_only,
          wdl_label_smooth=args.wdl_label_smooth,
          wdl_bootstrap_destretch=args.wdl_bootstrap_destretch,
          destretch_a=args.destretch_a, destretch_b=args.destretch_b,
          show_plot=not args.no_plot, val_frac=args.val_frac,
          train_file_limit=args.train_file_limit, lr=args.lr, lr_schedule=args.lr_schedule,
          lr_t_max=args.lr_t_max,
          exclude_round5=args.exclude_round5,
          seed=args.seed, snapshot=not args.no_snapshot,
          value_weight=args.value_weight, points_weight=args.points_weight,
          value_target_variant=args.value_target_variant, encoder=args.encoder,
          value_target_lambda=args.value_target_lambda, opp_points_head=args.opp_points_head,
          value_target_lambda_by_round=args.value_target_lambda_by_round,
          save_epoch_models=args.save_epoch_models,
          moon_head=args.moon_head,
          value_head=args.value_head,
          ranking_loss_weight=args.ranking_loss_weight,
          head_warmstart=not args.no_head_warmstart, extra_data_dir=args.extra_data_dir,
          cache_file=args.cache_file,
          moon_loss_weight=args.moon_loss_weight, moon_target_source=args.moon_target_source, file_list=args.file_list,
          surprise_alpha=args.surprise_alpha,
          policy_certainty_measure=args.policy_certainty_measure,
          policy_certainty_alpha=args.policy_certainty_alpha,
          surprise_confidence_min=args.surprise_confidence_min,
          resume=args.resume, epoch_checkpoint=not args.no_epoch_checkpoint,
          fast_loader=args.fast_loader, overwrite_model=args.overwrite_model,
          recipe_info=_recipe_info,
          margin_thresholds=args.margin_thresholds,
          margin_threshold_weight=args.margin_threshold_weight,
          margin_target=args.margin_target, margin_leaf_mode=args.margin_leaf_mode,
          margin_value_subsample_q=args.margin_value_subsample_q,
          margin_value_subsample_q_by_round=args.margin_value_subsample_q_by_round,
          margin_form_sigma=args.margin_form_sigma,
          margin_form_sigma_by_round=args.margin_form_sigma_by_round,
          first_epoch_snapshots=args.first_epoch_snapshots,
          epoch_snapshots=args.epoch_snapshots,
          lr_schedule_start_epoch=args.lr_schedule_start_epoch,
          towers_value_base_grad_scale=args.towers_value_base_grad_scale,
          towers_value_base_lr_scale=args.towers_value_base_lr_scale,
          towers_freeze_value_tower=args.towers_freeze_value_tower,
          towers_value_block=args.towers_value_block,
          towers_value_head_param=args.towers_value_head_param,
          value_head_param=args.value_head_param,
          margin_form_teacher=args.margin_form_teacher,
          margin_form_teacher_mu=args.margin_form_teacher_mu,
          margin_form_teacher_source=args.margin_form_teacher_source,
          margin_form_teacher_output=args.margin_form_teacher_output,
          margin_form_teacher_scope=args.margin_form_teacher_scope,
          margin_form_search_mu=args.margin_form_search_mu,
          weight_decay=args.weight_decay,
          loss_weighting=args.loss_weighting,
          margin_round_blocks=args.margin_round_blocks,
          weight_average=args.weight_average,
          weight_average_decay=args.weight_average_decay,
          weight_average_from_epoch=args.weight_average_from_epoch,
          weight_average_select=args.weight_average_select,
          entity_d_model=args.entity_d_model, entity_layers=args.entity_layers,
          entity_heads=args.entity_heads,
          loader_threads=args.loader_threads, prefetch_batches=args.prefetch_batches,
          input_rescale_v1=args.input_rescale_v1,
          margin_value_subsample_unit=args.margin_value_subsample_unit,
          policy_weight=args.policy_weight, opp_points_weight=args.opp_points_weight,
          entity_architecture=args.entity_architecture, towers_phase=args.towers_phase,
          towers_value_width=args.towers_value_width, towers_value_init=args.towers_value_init,
          towers_value_head_hidden=args.towers_value_head_hidden)
