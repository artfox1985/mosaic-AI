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

ARM g2-b10 "Epochen entkoppeln" (PREREG_entity_search_generations.md, Wiedervorlage "Wertkopf zu
gross oder Rumpf der Engpass?" Test (1); Armtabelle PREREG_entity_g2_window.md Zeile g2-b10):
`--retrain-main-head` laesst ZUSAETZLICH zu den Bloecken den Wert-Hauptkopf neu lernen. Ohne den
Schalter ist das Verhalten das obige, unveraendert (kein neues Feld im Artefakt, gleiche Grundmengen,
gleiche Zufallsfolge).
  * Was als "Wertkopf" gilt (engine/py/neural_net.py, `Mosaic2DNet.__init__`, Zweig
    `value_head_variant == "margin"`): das Modul `value_head` = Linear(hidden -> value_hidden), ReLU,
    Linear(value_hidden -> K), also die vier Parameter value_head.0.weight/.bias und
    value_head.2.weight/.bias. Im `forward` liest es bei "leaf" NUR `shared` (`self.value_head(shared)`;
    der breitere Eingang gehoert zu "feed", den die Sonde nie baut; `main_head_parameters` prueft die
    Eingangsbreite). Rohe Flachwerte gehen NICHT in die Logits, nur in die Auslesung `_margin_value`
    (m_now aus x_flat) und in den Verlust (m_now des Datensatzes, wie train.py); die Val-Auslesung
    nutzt dafuer die gespeicherten Flachspalten (`flat_columns`). Puffer margin_k_range,
    margin_residual, margin_leaf_mode sind keine Parameter und bleiben. Eingefroren bleiben Rumpf
    (conv/Entity-Trunk, flat_branch, fusion), policy_head, points_head, opp_points_head (und ein
    Mondkopf, falls vorhanden).
  * Verlust: `margin_dist.margin_dist_loss` auf `value_head(shared)`, mit m_eff, m_now, Ausgang,
    `rw` = value_weights mal Stichprobenmaske und `side_mix` (lambda je Runde) mal value_weight,
    derselbe Aufruf wie train.py im Zweig ohne `--loss-weighting` (train.py, Block "Ast M (par.4j)",
    `v_loss, _ = margin_dist_loss(_heads["margin_logits"], ...)`, Gesamtverlust `value_weight *
    v_loss`). Rezepte mit `loss_weighting` != fixed oder `exclude_round5` werden abgewiesen
    (`main_head_recipe_problems`; dort waere der Hauptkopf-Verlust ein anderer). Grundmenge wie die
    Bloecke, aber R1-R5: M* endlich, wdl_outcome >= 0, value_weights > 0, Stichprobe q je Epoche;
    der Merkmalscache haelt dafuer `shared` auch fuer R5. Eigener Adam und Cosine-Plan mit LR/T_max
    des Rezepts (Adam ist je Parameter, der Blockpfad bleibt damit derselbe wie ohne Schalter); ein
    Batch ohne Hauptkopf-Zeile macht einen Nullgradient-Schritt wie bei den Bloecken.
  * Reihenfolge: die Bloecke haengen nicht vom Hauptkopf ab (`_add_round_blocks` legt sie mit
    eigener Initialisierung an, `forward` rechnet sie auf `shared.detach()`); Bloecke und Hauptkopf
    lernen im selben Batch-Takt, aber unabhaengig. Das gespeicherte Netz ist dasselbe, das der Bau
    mit `margin_round_blocks="leaf"` laedt: dort liest die Suche in R1-R4 den Block, in R5 den
    Hauptkopf (`margin_leaf_logits`).
  * FRUEHSTOPP HAUPTKOPF (eigener Block, eigenes Minimum): Brier von V_P auf der Auswahlhaelfte,
    Zeilen der RUNDE 5. Begruendung: im A1-Netz liest die Suche den Hauptkopf nur in R5 (und bei
    unlesbarer Runde), in R1-R4 ersetzt ihn der Block (`margin_leaf_logits`); bei Init checkpoint
    ist der Startstand Kandidat "Epoche 0" (bleibt stehen, wenn keine Epoche R5 verbessert); ein Minimum ueber
    alle Runden waere von R1-R4 dominiert (Tessa-Val-Satz: 254.192 von 302.995 Zustaenden mit
    Ausgang und endlichem M* liegen in R1-R4, n je Runde aus PREREG_entity_search_generations.md,
    "Gebrauchte Breite je Runde"; HERLEITUNG, Summe dort nicht gelesen), Runden, in denen das
    gespeicherte Netz den Hauptkopf gar nicht liest. Brier aller Runden und je Runde stehen trotzdem in der Historie.
  * `--main-head-init checkpoint` (Default): Start vom Kopf des eingefrorenen Checkpoints;
    `random`: `reset_parameters` der beiden Linear-Schichten (Standard-Init von nn.Linear, wie beim
    Modellbau; neural_net.py setzt dort keine eigene Init), Seed = --seed + MAIN_HEAD_INIT_SEED_OFFSET,
    in einem abgezweigten RNG (die Blockinit bleibt dieselbe). Der alte Kopf wird VOR dem Neusetzen
    auf Val ausgelesen (Vergleichsbasis "alt").
  * Bericht zusaetzlich: `result_check_half_main_head`, Hauptkopf neu gegen alt je Runde R1-R5
    (gleiche Kennzahlen und Datei-Bootstrap wie Block gegen Hauptausgang), Varianten ohne Fruehstopp
    und mit; `best_epoch_main_head`. Der Vergleich Block gegen Hauptausgang bleibt gegen den ALTEN
    Hauptausgang (vergleichbar mit den A1-Artefakten). --save-checkpoint speichert Rumpf + neuen
    Hauptkopf (Stand seines Minimums) + Bloecke; Checkpoint-Feld `main_head_posttrain`.
  Aufruf g2-b10 (Rumpf der Policy-besten Epoche; Beispiel g2-b01s1, Epoche nach epoch_history):
    python -X utf8 -u tools/probes/round_block_probe.py \\
        --checkpoint models/alphazero_g2-b01s1_p_ep2.pth \\
        --recipe models/entity_g2_train.recipe.json --recipe-class base \\
        --train-list data/window_entity_g2_train.txt --val-list data/window_entity_g1_k12_val.txt \\
        --retrain-main-head --main-head-init checkpoint --seed 1 \\
        --out evaluations/artifacts/round_block_probe_g2-b10s1.json \\
        --save-checkpoint models/alphazero_g2-b10s1.pth --save-version g2-b10s1 --device cuda

FORM DER BLOECKE (PREREG_entity_shared_base_towers.md par.9/par.10, g2-b55 bis g2-b57; Bausteine in
tools/round_block_forms.py). Zwei unabhaengige Optionen, Default jeweils der Bestand (bitgleich):
  * `--block-head free|logistic|logistic2`: bei logistic/logistic2 gibt jeder Block 2 bzw. 3
    Parameter aus, die K Logits rechnet `ParametricMarginLogits` (dieselbe Klasse wie der
    Hauptkopf von g2-b51). Der Block liefert weiter K Logits; Verlust, Auslesung und Export
    unveraendert. Form im state_dict (Puffer `margin_round_heads.<r>.3.param_mode`).
  * `--block-target hard|soft_form`: soft_form = weiches Form-Ziel wie der Hauptkopf von
    g2-b47/g2-b52 (`soft_form_target` ueber `margin_round_block_loss(form_sigma=...)`), Breite der
    Runde des Blocks: `--block-form-sigma-by-round "s1,s2,s3,s4"` oder, ohne Flag, die ersten vier
    Werte von `margin_form_sigma_by_round` der Rezeptklasse (--recipe/--recipe-class).
  Ziel der Bloecke (beide Formen): die Rest-Margin bis PARTIE-Ende, M* - m_now (M* =
  `margin_eff_final` des Datensatzes, `margin_dist.margin_target_bins`), nicht das Rundenergebnis.
  Die gewaehlte Form steht im Artefakt (`block_form`) und im Checkpoint
  (`round_block_posttrain.block_form`).
  Aufruf g2-b55 (parametrisch logistic auf g2-b51a, Beispiel Seed 1, Epoche 3):
    python -X utf8 -u tools/probes/round_block_probe.py \\
        --checkpoint models/alphazero_g2-b51as1_ep3.pth \\
        --recipe <Rezept von g2-b51> --recipe-class phase2_b51a \\
        --train-list data/window_entity_g2_train.txt --val-list data/window_entity_g1_k12_val.txt \\
        --block-head logistic --seed 1 --out evaluations/artifacts/round_block_probe_g2-b55s1.json \\
        --save-checkpoint models/alphazero_g2-b55s1.pth --save-version g2-b55s1 --device cuda
  Aufruf g2-b57 (weiches Ziel auf g2-b52, Breiten aus dem Rezept):
    ... --checkpoint models/alphazero_g2-b52s1_<stand>.pth \\
        --recipe models/entity_g2_b52.recipe.json --recipe-class phase2_b52 --block-target soft_form ...

ARM g2-b62 (evaluations/PREREG_entity_round_result_heads.md par.3, par.7): `--block-target
teacher_next_round` mit `--block-form-teacher <Checkpoint>` und `--block-form-teacher-mu <mu>`
(beide Pflicht, kein Default; Lehrer und mu sind Nutzer-Entscheide, par.6). Form-Ziel des Blocks
r = mu * Form(echtes Ende) + (1 - mu) * Form(Lehrer am ersten Zustand der Runde r+1), Quelle
`next_round` von g2-b49 (engine/py/margin_form_teacher.py: Verschiebung um das verbuchte
Rundenergebnis, Spiegelung am Spielerwechsel). `--block-form-teacher-output main` (Default):
der Lehrer liefert `margin_logits`, bei einem A1-Stand also den Hauptkopf; `round_blocks`:
`margin_leaf_logits` wie im Spiel am Blatt, also an der Zeile j (erster Zustand der Runde r+1)
der Block der Runde r+1, beim Uebergang R4 nach R5 der Hauptkopf (R5 hat keinen Block); ohne
A1-Bloecke im Lehrer Abbruch. Die Lehrer-Tabelle liegt neben dem Cache des
Trainings-Monolithen (`.teacher_form_<hash16>.pt`) und wird beim naechsten Lauf gelesen. Lehrer,
SHA256, mu und die Anteile stehen im Artefakt und im Checkpoint unter
`block_form.block_form_teacher`. Val-Auswahl und Bericht lesen den Brier, kein Lehrer noetig.
mu = 1 ist das harte Ziel (Test). Ohne die Schalter unveraendert.

ARM g2-b87 (PREREG_entity_round_result_heads.md par.11, Zielquelle `d`, Bausteine
tools/round_block_forms.py Punkt 4), zwei Laeufe auf derselben Basis:
  * Stufe 1 `--block-target round_margin [--block-round-margin-bound b]`: die letzte Schicht jedes
    Blocks wird (nach der Feature-Kontrolle) auf 2b+1 Klassen umgebaut; Ziel = Rest-Margin der
    Runde ab der Zeile (Verschiebung des next_round-Verweises), Kreuzentropie; Fruehstopp je
    Block auf der Kreuzentropie der Auswahlhaelfte; Bericht `result_check_half_round_margin`
    statt des Brier-Berichts. `--save-checkpoint` schreibt NUR die Bloecke (kein `model_state`,
    `playable` False). Default b aus evaluations/artifacts/round_margin_distribution_count.json.
  * Stufe 2 `--block-target round_dist_convolved --block-round-dist-source <Stufe 1>
    --block-form-teacher <Lehrer> [--block-form-teacher-output round_blocks]`: Bloecke in
    Bestandsform, Verlust = Kreuzentropie ueber ALLE Bereiche gegen die Faltung Q
    (`round_dist_full_block_loss`, ohne Seiten-Zerlegung, ohne side_mix, ohne Beschneidung;
    Zeilen ohne Quelle ausmaskiert; Gewicht value_weights * Stichprobe wie der Bestand);
    `--block-form-teacher-mu` entfaellt (nur 0 zulaessig). Lehrer-Tabelle wie
    teacher_next_round. Fruehstopp und Bericht wie der Bestand (Brier von V_P = P(Rest-Margin
    + m_now > 0) aus den Blocklogits, `model.margin_round_values`, gegen den Ausgang).
    Vergleichsvariante `round_dist_convolved_side_clipped` (Pflicht --block-form-teacher-mu):
    Bestandsverlust mit form_teacher, Q nur als Form auf der eingetretenen Seite.
  Aufruf (Seed 1): tools/chains/entity_g2_b87.ps1 -Seed 1.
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
# g2-b10 (--retrain-main-head): der Wert-Hauptkopf (neural_net.py, `self.value_head`)
MAIN_HEAD_PREFIX = "value_head."
N_ROUNDS = 5
MAIN_HEAD_SELECT_ROUND = 5          # Fruehstopp des Hauptkopfs: Brier der Runde 5 (Modulkopf)
MAIN_HEAD_INIT_SEED_OFFSET = 10007  # --main-head-init random: Seed = seed + Offset
MAIN_HEAD_INIT_CHOICES = ("checkpoint", "random")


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


def build_probe_model(ckpt: dict, seed: int, block_head: str = "free"):
    """Checkpoint plus vier neue Rundenbloecke ("leaf", Bauform des Baus); alles ausser den
    Bloecken eingefroren, eval-Modus. Rueckgabe (Modell, Lade-Bericht).
    `block_head` (par.10): "free" = Bestand; "logistic"/"logistic2" baut die Bloecke danach in
    die parametrische Form um (`round_block_forms.make_round_blocks_parametric`, ohne Zugriff
    auf den globalen RNG)."""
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
    if block_head != "free":
        from round_block_forms import make_round_blocks_parametric
        make_round_blocks_parametric(model, block_head)
    n_trainable, n_frozen = freeze_except_blocks(model)
    model.eval()
    return model, {"encoder": encoder, "missing_keys": missing, "unexpected_keys": unexpected,
                   "params_trainable": n_trainable, "params_frozen": n_frozen}


def freeze_except_blocks(model, extra_prefixes=()):
    """requires_grad nur fuer die Rundenbloecke (und Parameter mit einem Praefix aus
    `extra_prefixes`, g2-b10: `MAIN_HEAD_PREFIX`); Rueckgabe (trainierbar, eingefroren) Parameter."""
    prefixes = (BLOCK_PREFIX,) + tuple(extra_prefixes)
    n_t = n_f = 0
    for name, p in model.named_parameters():
        is_block = name.startswith(prefixes)
        p.requires_grad_(is_block)
        if is_block:
            n_t += p.numel()
        else:
            n_f += p.numel()
    return n_t, n_f


def block_parameters(model):
    return [p for n, p in model.named_parameters() if n.startswith(BLOCK_PREFIX)]


# ---------------------------------------------------------------------------
# g2-b10 (--retrain-main-head): Wert-Hauptkopf auf eingefrorenem Rumpf
# ---------------------------------------------------------------------------

def main_head_parameter_names(model):
    """Namen der Parameter des Wert-Hauptkopfs (`value_head.*`). Prueft die Bauform: zwei
    Linear-Schichten, Eingang = Breite von `shared` (kein A2-"feed"-Eingang)."""
    import torch
    head = model.value_head
    linears = [m for m in head if isinstance(m, torch.nn.Linear)]
    if getattr(model, "value_head_variant", None) != "margin" or len(linears) != 2:
        raise ValueError("Wert-Hauptkopf nicht in der Margin-Bauform (Linear, ReLU, Linear)")
    if int(linears[0].in_features) != int(model._round_block_dims[0]):
        raise ValueError(f"Wert-Hauptkopf liest {linears[0].in_features} Eingaenge, shared hat "
                         f"{model._round_block_dims[0]} (A2-feed?)")
    return [n for n, _ in model.named_parameters() if n.startswith(MAIN_HEAD_PREFIX)]


def main_head_parameters(model):
    names = set(main_head_parameter_names(model))
    return [p for n, p in model.named_parameters() if n in names]


def enable_main_head_training(model):
    """Schaltet zusaetzlich zu den Bloecken den Wert-Hauptkopf trainierbar; Rueckgabe
    (trainierbar, eingefroren, Namen der Hauptkopf-Parameter)."""
    names = main_head_parameter_names(model)
    n_t, n_f = freeze_except_blocks(model, extra_prefixes=(MAIN_HEAD_PREFIX,))
    return n_t, n_f, names


def reinit_main_head(model, seed: int):
    """--main-head-init random: beide Linear-Schichten des Hauptkopfs mit `reset_parameters`
    (Standard-Init von nn.Linear wie beim Modellbau) in einem abgezweigten RNG, Seed
    seed + MAIN_HEAD_INIT_SEED_OFFSET; der globale RNG bleibt unberuehrt."""
    import torch
    main_head_parameter_names(model)  # Bauform pruefen
    # Init auf der CPU (CPU-RNG), dann zurueck aufs Geraet: gleiches Ergebnis auf cuda und cpu.
    dev = next(model.value_head.parameters()).device
    model.value_head.to("cpu")
    with torch.random.fork_rng(devices=[]):
        torch.manual_seed(int(seed) + MAIN_HEAD_INIT_SEED_OFFSET)
        for m in model.value_head:
            if isinstance(m, torch.nn.Linear):
                m.reset_parameters()
    model.value_head.to(dev)


def main_head_values(model, feats, cols):
    """V_P und V_EU des Hauptkopfs je Zeile aus `shared` und den gespeicherten Flachspalten
    (dieselbe Rechnung wie `forward`: `value_head(shared)`, dann `_margin_value`)."""
    import torch
    with torch.no_grad():
        logits = model.value_head(feats.float())
        _, heads = model._margin_value(logits, flat_from_columns(cols, model.input_size))
        return heads["value_p"].view(-1), heads["value_eu"].view(-1)


def main_head_recipe_problems(cli: dict) -> list:
    """Rezeptschalter, unter denen der Hauptkopf-Verlust in train.py NICHT der hier nachgebaute
    `margin_dist_loss`-Aufruf ist (Abbruch mit --retrain-main-head)."""
    problems = []
    lw = cli.get("loss_weighting")
    if lw not in (None, "fixed"):
        problems.append(f"loss_weighting={lw!r} (nur 'fixed' nachgebaut)")
    if cli.get("exclude_round5"):
        problems.append("exclude_round5 (R5 waere ohne Wertziel, Fruehstopp liest R5)")
    if cli.get("margin_round_blocks") not in (None, "none"):
        problems.append(f"margin_round_blocks={cli.get('margin_round_blocks')!r} im Basistraining")
    # g2-b47: weiches Form-Ziel; der Nachbau hier rechnet das harte Form-Ziel.
    for key in ("margin_form_sigma", "margin_form_sigma_by_round"):
        if cli.get(key) is not None:
            problems.append(f"{key}={cli.get(key)!r} (weiches Form-Ziel nicht nachgebaut)")
    return problems


def forward_features(model, planes, states):
    """Ein unveraenderter `model.forward`; `shared` (Ausgang von `model.fusion`) per Hook.
    Rueckgabe (shared, heads-dict).

    Tuerme-Netz (g2-b35, `MosaicEntityTowersNet`): die Wert-Seite und die Rundenbloecke lesen den
    Ausgang des Wert-Turms (`value_fusion`), nicht den der Policy-Fusion; das Netz nennt das Modul
    selbst (`value_features_module`). Gemeinsame Netze haben die Methode nicht: Bestand."""
    from neural_net import named_outputs
    captured = {}
    feature_module = (model.value_features_module() if hasattr(model, "value_features_module")
                      else model.fusion)
    hook = feature_module.register_forward_hook(lambda _m, _i, o: captured.__setitem__("shared", o))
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
    `booked_paired_ubrier.json`: Abweichung 0,157 bzw. 0,131 in g1-b57/b58).

    Entschieden an der MODELLBREITE wie `neural_net.margin_now_from_flat` (nicht am Knopf
    `MOSAIC_NO_SOLVER_INPUTS` des laufenden Prozesses): S4-Breiten (ohne Loeser-Werte, z.B. 798)
    haben die Gegnerpunkte eine Stelle frueher und tragen die Buchung ebenfalls
    (`is_margin_booked_width`); `MARGIN_BOOKED_WIDTHS` allein kennt sie nicht (Befund g3-b14s1 A1,
    2026-12-15: Abweichung 0,127)."""
    from config import FLAT_EGO_SCORE_INDEX, FLAT_OPP_SCORE_INDEX_LEGACY, FLAT_ROUND_INDEX
    from margin_booked_features import MARGIN_BOOKED_VALUES, is_margin_booked_width
    from neural_net import is_solver_free_width
    opp_index = FLAT_OPP_SCORE_INDEX_LEGACY - (1 if is_solver_free_width(input_size) else 0)
    cols = [FLAT_ROUND_INDEX, FLAT_EGO_SCORE_INDEX, opp_index]
    if is_margin_booked_width(input_size):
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
                       value_weight, log_every=0, label="", main_optimizer=None):
    """Eine Epoche nur der Bloecke. `cache`: feats [M, H] (CPU), row_to_cache [N] (-1 = keine
    Blockzeile), m_eff, m_now, outcome, rounds, side_mix [M, ...]. `rw_cache` [M] = Gewicht der
    Epoche (value_weights mal Stichprobe). Batches ueber ALLE N Zeilen wie train.py.

    g2-b10: mit `main_optimizer` (Optimierer ueber `main_head_parameters`) lernt im selben Batch
    zusaetzlich der Wert-Hauptkopf auf allen Cache-Zeilen des Batches (der Cache traegt dann auch
    R5), Verlust `margin_dist_loss` mal value_weight wie train.py; die Bloecke sehen weiter nur
    ihre Runden R1-R4. Ohne `main_optimizer` ist der Pfad der bisherige.

    par.10 (weiches Form-Ziel der Bloecke): traegt `cache` den Schluessel "block_form_sigma" [M]
    (Breite je Cache-Zeile aus ihrer Runde, `round_block_forms.block_form_sigma_rows`), geht sie
    als `form_sigma` in `margin_round_block_loss`; ohne den Schluessel der Bestandsaufruf.

    g2-b62 (Lehrer am Start der Folgerunde): traegt `cache` den Schluessel "block_form_teacher"
    (`round_block_forms.block_teacher_cache_entry`), geht die Lehrer-Verteilung der Batch-Zeilen
    als `form_teacher` in `margin_round_block_loss`. Schliesst "block_form_sigma" aus."""
    import torch
    from margin_dist import margin_dist_loss, margin_round_block_loss
    k_min = int(model.margin_k_range[0].item())
    k_max = int(model.margin_k_range[-1].item())
    resid = bool(int(model.margin_residual.item()))
    params = block_parameters(model)
    main_params = main_head_parameters(model) if main_optimizer is not None else None
    block_sigma = cache.get("block_form_sigma")
    block_teacher = cache.get("block_form_teacher")
    # g2-b87 Stufe 1: "block_round_margin" ({"idx", "valid"} je Cache-Zeile), die Bloecke (Stufe-1-
    # Form, 2b+1 Klassen) lernen das Rundenergebnis (`round_block_forms.round_margin_block_loss`).
    # Stufe 2: "block_round_dist" (`round_block_forms.block_round_dist_cache_entry`), die Faltung
    # geht als `form_teacher` in `margin_round_block_loss`. Beide schliessen die anderen aus.
    block_round_margin = cache.get("block_round_margin")
    block_round_dist = cache.get("block_round_dist")
    if block_teacher is not None and block_sigma is not None:
        raise ValueError("block_form_teacher und block_form_sigma schliessen sich aus")
    if sum(x is not None for x in (block_sigma, block_teacher, block_round_margin, block_round_dist)) > 1:
        raise ValueError("block_form_sigma, block_form_teacher, block_round_margin und "
                         "block_round_dist schliessen sich aus")
    if (block_round_margin is not None or block_round_dist is not None) and main_optimizer is not None:
        raise ValueError("g2-b87-Ziele nicht mit --retrain-main-head")
    if block_teacher is not None:
        from round_block_forms import block_teacher_for_rows
    if block_round_margin is not None:
        from round_block_forms import round_margin_block_loss
    if block_round_dist is not None:
        from round_block_forms import (LOSS_FORM_FULL, block_round_dist_for_rows,
                                       round_dist_full_block_loss)
    perm = torch.randperm(n_rows, generator=generator)
    n_batches = n_rows // batch_size
    loss_sum, w_sum, steps, empty = 0.0, 0.0, 0, 0
    m_loss_sum, m_w_sum, m_empty = 0.0, 0.0, 0
    t_local = time.time()
    for b in range(n_batches):
        rows = perm[b * batch_size:(b + 1) * batch_size]
        pos = cache["row_to_cache"][rows]
        pos = pos[pos >= 0]
        if main_optimizer is not None:
            main_pos = pos
            pos = pos[cache["rounds"][pos] <= N_BLOCKS]
            main_optimizer.zero_grad()
            if main_pos.numel():
                mfeats = cache["feats"][main_pos].to(device).float()
                m_l, m_w = margin_dist_loss(
                    model.value_head(mfeats), cache["m_eff"][main_pos], cache["m_now"][main_pos],
                    cache["outcome"][main_pos], k_min, k_max, resid, rw=rw_cache[main_pos],
                    side_mix=cache["side_mix"][main_pos])
                m_loss = value_weight * m_l
                m_w_sum += m_w
            else:
                m_loss = sum(p.sum() for p in main_params) * 0.0
                m_empty += 1
            m_loss.backward()
            main_optimizer.step()
            m_loss_sum += float(m_loss.item())
        optimizer.zero_grad()
        if pos.numel():
            feats = cache["feats"][pos].to(device).float()
            rl = round_logits_of(model, feats)
            if block_round_margin is not None:
                l_r, w_r = round_margin_block_loss(
                    rl, block_round_margin["idx"][pos], block_round_margin["valid"][pos],
                    cache["rounds"][pos], rw=rw_cache[pos])
            elif block_round_dist is not None and block_round_dist["loss_form"] == LOSS_FORM_FULL:
                # g2-b87: volle Kreuzentropie gegen Q, Gewicht wie die Bestands-Blockzeilen (rw =
                # value_weights * Stichprobe; Cache-Zeilen tragen nur M* endlich und wdl >= 0).
                q_b, _, ok_b = block_round_dist_for_rows(block_round_dist, pos, feats,
                                                         cache["rounds"][pos], device)
                l_r, w_r = round_dist_full_block_loss(rl, q_b, ok_b, cache["rounds"][pos],
                                                      rw=rw_cache[pos])
            elif block_round_dist is not None:
                l_r, w_r = margin_round_block_loss(
                    rl, cache["m_eff"][pos], cache["m_now"][pos], cache["outcome"][pos], k_min, k_max,
                    resid, cache["rounds"][pos], rw=rw_cache[pos], side_mix=cache["side_mix"][pos],
                    form_teacher=block_round_dist_for_rows(block_round_dist, pos, feats,
                                                           cache["rounds"][pos], device))
            elif block_teacher is not None:
                l_r, w_r = margin_round_block_loss(
                    rl, cache["m_eff"][pos], cache["m_now"][pos], cache["outcome"][pos], k_min, k_max,
                    resid, cache["rounds"][pos], rw=rw_cache[pos], side_mix=cache["side_mix"][pos],
                    form_teacher=block_teacher_for_rows(block_teacher, pos, device))
            elif block_sigma is None:
                l_r, w_r = margin_round_block_loss(
                    rl, cache["m_eff"][pos], cache["m_now"][pos], cache["outcome"][pos], k_min, k_max,
                    resid, cache["rounds"][pos], rw=rw_cache[pos], side_mix=cache["side_mix"][pos])
            else:
                l_r, w_r = margin_round_block_loss(
                    rl, cache["m_eff"][pos], cache["m_now"][pos], cache["outcome"][pos], k_min, k_max,
                    resid, cache["rounds"][pos], rw=rw_cache[pos], side_mix=cache["side_mix"][pos],
                    form_sigma=block_sigma[pos])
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
            extra = (f", Hauptkopfverlust {m_loss_sum / steps:.4f}" if main_optimizer is not None
                     else "")
            print(f"   [{label}] Batch {b + 1}/{n_batches}, Blockverlust {loss_sum / steps:.4f}{extra}, "
                  f"{time.time() - t_local:.0f} s", flush=True)
    out = {"steps": steps, "batches_without_block_rows": empty,
           "mean_block_loss": loss_sum / max(1, steps), "weight_sum": w_sum,
           "seconds": round(time.time() - t_local, 1)}
    if main_optimizer is not None:
        out.update({"batches_without_main_head_rows": m_empty,
                    "mean_main_head_loss": m_loss_sum / max(1, steps),
                    "main_head_weight_sum": m_w_sum})
    return out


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


def check_half_metrics(rows, n_files, idx, k=None, rounds=None, sides=("block", "main"),
                       diff_key="block_minus_main"):
    """Kennzahlen je Runde R1-R4 auf einer Zeilenmenge (der Pruefhaelfte).

    `rows`: numpy-Felder gleicher Laenge: round, outcome (0/1), m_eff (M*), file_pos (0..F-1),
    p_block, eu_block, p_main, eu_main (eu = E[u] = value_eu - 0,5).
    g2-b10: `rounds` (Default R1-R4), `sides` (Default block/main, Felder p_<seite>/eu_<seite>)
    und `diff_key` (erste minus zweite Seite) fuer den Vergleich Hauptkopf neu gegen alt, R1-R5."""
    from round_seam_metric import (boot_moments, ci95, diff_summary, moment_sums,
                                   ols_from_moments, utility)
    u_real = utility(rows["m_eff"], k)
    out = {}
    for r in (range(1, N_BLOCKS + 1) if rounds is None else rounds):
        s = rows["round"] == r
        fp = rows["file_pos"][s]
        ones = np.bincount(fp, minlength=n_files).astype(np.float64)
        res = {"n_rows": int(s.sum()), "n_files_with_rows": int((ones > 0).sum())}
        point, draws = {}, {}
        for side in sides:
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
        a, b = sides
        res[diff_key] = {
            m: diff_summary(point[a][m] - point[b][m], draws[a][m] - draws[b][m])
            for m in ("brier", "u_brier", "slope")}
        out[f"R{r}"] = res
    return out


def block_form_record(block_head: str = "free", block_target: str = "hard", sigmas=None,
                      sigma_source=None, teacher: dict | None = None,
                      round_margin: dict | None = None, round_dist: dict | None = None) -> dict:
    """par.10: Form der Bloecke fuer Artefakt und Checkpoint. Massgeblich fuer Laden und Export
    ist der Puffer im state_dict (`round_block_forms.round_block_param_from_state`); dieses Feld
    haelt zusaetzlich das Ziel fest, das im Netz nicht steht.
    g2-b62: `teacher` (Lehrer-Checkpoint, SHA256, mu, Quelle, ...) nur bei
    --block-target teacher_next_round; ohne ihn ist der Datensatz der bisherige."""
    rec = {"block_head": block_head, "block_target": block_target,
           "block_form_sigma_by_round": (None if sigmas is None else [float(s) for s in sigmas]),
           "block_form_sigma_source": sigma_source,
           "target": "Rest-Margin bis Partie-Ende M* - m_now (margin_eff_final), nicht das "
                     "Rundenergebnis",
           "tool": "tools/round_block_forms.py"}
    if teacher is not None:
        rec["block_form_teacher"] = dict(teacher)
        rec["target"] = ("Rest-Margin bis Partie-Ende M* - m_now; Form-Ziel mu * Form(echtes Ende) "
                         "+ (1 - mu) * Form(Lehrer am ersten Zustand der Runde r+1, um das "
                         "verbuchte Rundenergebnis verschoben, am Spielerwechsel gespiegelt)")
    if round_margin is not None:
        rec["block_round_margin"] = dict(round_margin)
        rec["playable"] = False
        rec["target"] = ("g2-b87 Stufe 1: Rest-Margin der RUNDE ab dem Zustand, s * round(m_now_j) - "
                         "round(m_now_i) (j = erster Record der Runde r+1, Sicht der Zeile), "
                         "geklemmt auf -b..b, 2b+1 Klassen; NICHT spielbar")
    if round_dist is not None:
        rec["block_round_dist"] = dict(round_dist)
        rec["loss_form"] = round_dist.get("loss_form")
        q_txt = ("Faltung(Stufe-1-Verteilung des Rundenrests am Zustand, Lehrer-Verteilung am ersten "
                 "Zustand der Runde r+1, am Spielerwechsel gespiegelt), Masse jenseits des Rasters am "
                 "Rand")
        if round_dist.get("loss_form") == "full_distribution":
            rec["target"] = ("g2-b87 Stufe 2: Rest-Margin bis Partie-Ende; Ziel = volle Verteilung Q = "
                             + q_txt + "; Kreuzentropie ueber alle Bereiche")
        else:
            rec["target"] = ("Stufe 2 seitenbeschnitten: Rest-Margin bis Partie-Ende; Form-Ziel mu * "
                             "Form(echtes Ende) + (1 - mu) * Q auf der eingetretenen Seite, Q = " + q_txt)
    return rec


def round_margin_selection_ce(model, val, rows, v_idx, device, batch_size=8192):
    """g2-b87 Stufe 1, Fruehstopp: mittlere Kreuzentropie je Block auf den Zeilen `rows` (numpy,
    Auswahlhaelfte, Zeilen mit Folgerunde) seiner Runde. Rueckgabe Liste R1-R4 (None ohne Zeile)."""
    import torch
    from round_block_forms import round_margin_probs
    ce = np.empty(rows.size, dtype=np.float64)
    with torch.no_grad():
        for a in range(0, rows.size, batch_size):
            r = torch.as_tensor(rows[a:a + batch_size], dtype=torch.long)
            p = round_margin_probs(model.margin_round_heads, val["feats"][r].to(device),
                                   val["rounds_t"][r].to(device))
            y = v_idx[r].to(device).view(-1, 1)
            ce[a:a + r.numel()] = (-torch.log(p.gather(1, y).clamp(min=1e-30))).view(-1).cpu().numpy()
    rr = val["rounds"][rows]
    return [float(ce[rr == r].mean()) if (rr == r).any() else None for r in range(1, N_BLOCKS + 1)]


def round_margin_check_report(model, val, rows, v_idx, bound, device, marginal_rows=None,
                              batch_size=8192):
    """g2-b87 Stufe 1, Bericht je Runde auf `rows` (Pruefhaelfte): `round_margin_metrics` des
    Blocks; dazu die Kreuzentropie der Randverteilung (Klassenhaeufigkeit je Runde auf
    `marginal_rows`, Auswahlhaelfte, Laplace +1) als Vergleich ohne Zustand."""
    import torch
    from round_block_forms import round_margin_metrics, round_margin_probs
    k1 = 2 * int(bound) + 1
    out = {}
    rr = val["rounds"][rows]
    for r in range(1, N_BLOCKS + 1):
        rows_r = rows[rr == r]
        parts = []
        with torch.no_grad():
            for a in range(0, rows_r.size, batch_size):
                ix = torch.as_tensor(rows_r[a:a + batch_size], dtype=torch.long)
                parts.append(round_margin_probs(model.margin_round_heads, val["feats"][ix].to(device),
                                                val["rounds_t"][ix].to(device)).cpu())
        probs = torch.cat(parts) if parts else torch.zeros(0, k1)
        y = v_idx[torch.as_tensor(rows_r, dtype=torch.long)]
        res = round_margin_metrics(probs, y, bound)
        if marginal_rows is not None and rows_r.size:
            m_r = marginal_rows[val["rounds"][marginal_rows] == r]
            cnt = torch.bincount(v_idx[torch.as_tensor(m_r, dtype=torch.long)], minlength=k1).double() + 1.0
            pm = cnt / cnt.sum()
            res["ce_marginal_selection_half"] = float(-torch.log(pm[y]).mean())
        out[f"R{r}"] = res
    return out


def save_posttrained_checkpoint(ckpt: dict, model, args, tracker, seed: int,
                                main_head_meta: dict | None = None,
                                block_form: dict | None = None) -> None:
    """A1 nachtrainiert (PREREG_entity_value_target.md par.10.36): Basis-Checkpoint mit dem
    vollstaendigen state_dict des Sondenmodells (Rumpf/Koepfe der Basis, Bloecke im Stand des
    Fruehstopps je Block, Puffer `margin_round_mode` = leaf). Optimierer-Zustaende der Basis
    entfallen; ein Weitertrainieren aus diesem Checkpoint ist nicht vorgesehen.
    g2-b10: mit `main_head_meta` traegt das state_dict den neuen Hauptkopf (Stand seines
    Fruehstopps), das Feld `main_head_posttrain` haelt den Ursprung fest."""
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
        "block_form": block_form if block_form is not None else block_form_record(),
        "tool": "tools/probes/round_block_probe.py"}
    if main_head_meta is not None:
        out["main_head_posttrain"] = {"base_checkpoint": rel(args.checkpoint), "seed": int(seed),
                                      "epochs": int(args.epochs), **main_head_meta,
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


def recipe_settings(recipe_path, recipe_class, manifest, block_lr=None, base_epochs=None) -> dict:
    """Rezeptwerte der Basis lesen und gegen das Trainings-Manifest des Checkpoints abgleichen.
    `block_lr` (g2-b55 ff.): Lernrate der Bloecke ausdruecklich gesetzt. Noetig, wenn die Kette die
    Lernrate der Phase 2 ueberschrieben hat (Rezept 5e-05, Manifest 1,5e-05): der Abgleich von `lr`
    entfaellt dann, alle anderen Schluessel werden weiter geprueft.
    `base_epochs` (Stufe 3, PREREG_entity_brier_minimum_teacher.md par.3): Epochenzahl, die das
    Basistraining ABSICHTLICH abweichend vom Rezept trug (Stufe 2: 6 bzw. 5 statt 8). `epochs` wird
    dann gegen diesen Wert statt gegen das Rezept geprueft; die Sonde selbst liest die Epochenzahl
    der Basis nicht (sie steht nur in diesem Abgleich)."""
    from recipe_config import load_recipe, resolve
    rargs, renv = resolve(load_recipe(recipe_path), recipe_class)
    cli = manifest.get("cli_args") or {}
    menv = manifest.get("mosaic_env") or {}
    st = {"value_target_lambda_by_round": _lams(rargs["value_target_lambda_by_round"]),
          "margin_value_subsample_q": float(rargs["margin_value_subsample_q"]),
          "lr": float(rargs["lr"]), "lr_t_max": int(rargs["lr_t_max"]),
          "cache_file": (str(rargs["cache_file"]) if rargs.get("cache_file") else None),  # None: Cache ueber den Fenster-Schluessel (z.B. MOSAIC_MARGIN_NOW_BOOKED)
          "value_target_variant": rargs["value_target_variant"],
          "margin_target": rargs["margin_target"],
          "epochs": int(rargs["epochs"]) if base_epochs is None else int(base_epochs)}
    # Die Sonde zieht die Stichprobe nur zeilenweise (`set_value_subsample_epoch`); eine Basis mit
    # Partie-Einheit (g2-b31, --margin-value-subsample-unit game) wuerde sie still falsch
    # nachbilden. Abbruch statt stiller Abweichung.
    for _src, _unit in (("Rezept", rargs.get("margin_value_subsample_unit", "row")),
                        ("Manifest", cli.get("margin_value_subsample_unit", "row"))):
        if _unit != "row":
            raise SystemExit(f"ABBRUCH: {_src} traegt margin_value_subsample_unit {_unit!r}; die "
                             f"Sonde kennt nur die Zeilen-Stichprobe.")
    problems = []
    for key in st:
        want = cli.get(key)
        have = st[key]
        if key == "value_target_lambda_by_round":
            want = None if want is None else _lams(want)
        if key == "lr" and block_lr is not None:
            continue
        if want is not None and want != have:
            src = "--base-epochs" if (key == "epochs" and base_epochs is not None) else "Rezept"
            problems.append(f"{key}: {src} {have!r}, Manifest {want!r}")
    for k, v in renv.items():
        if str(menv.get(k)) != str(v):
            problems.append(f"env {k}: Rezept {v!r}, Manifest {menv.get(k)!r}")
    if problems:
        raise SystemExit("ABBRUCH: Rezept und Trainings-Manifest des Checkpoints weichen ab:\n   "
                         + "\n   ".join(problems))
    if block_lr is not None:
        st["lr"] = float(block_lr)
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


def val_main_head_values(model, val, rows, device, batch_size=8192):
    """g2-b10: V_P/V_EU des (neuen) Hauptkopfs fuer Val-Zeilen `rows` (numpy-Index)."""
    import torch
    vp = np.empty(rows.size, dtype=np.float64)
    veu = np.empty(rows.size, dtype=np.float64)
    for a in range(0, rows.size, batch_size):
        r = torch.as_tensor(rows[a:a + batch_size], dtype=torch.long)
        p, e = main_head_values(model, val["feats"][r].to(device), val["cols"][r].to(device))
        vp[a:a + r.numel()] = p.cpu().numpy()
        veu[a:a + r.numel()] = e.cpu().numpy()
    return vp, veu


def main_head_selection_briers(vp, y, rr):
    """g2-b10: Brier des Hauptkopfs je Runde R1-R5 und ueber alle Zeilen (Auswahlhaelfte).
    Rueckgabe (Liste je Runde, gesamt); Fruehstopp liest Runde MAIN_HEAD_SELECT_ROUND."""
    per = []
    for r in range(1, N_ROUNDS + 1):
        s = rr == r
        per.append(float(np.mean((vp[s] - y[s]) ** 2)) if s.any() else None)
    return per, (float(np.mean((vp - y) ** 2)) if vp.size else None)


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
    ap.add_argument("--train-cache-file", default=None,
                    help="Cache der Bloecke statt des Rezept-Caches. NUR fuer Rumpfe mit Loeser-Ziel-Kopf "
                         "(Manifest MOSAIC_SOLVER_TARGET_HEAD 1, PREREG_entity_solver_target_head.md): ihr "
                         "Rumpf las den Bestands-Cache MIT Loeser-Werten (890), das Netz hat aber die Breite "
                         "OHNE (798) und die Folgestufen laufen mit MOSAIC_NO_SOLVER_INPUTS 1 auf dem Cache "
                         "dieser Variante. Der Abgleich Rezept gegen Manifest (cache_file) bleibt unveraendert.")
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
    ap.add_argument("--retrain-main-head", action="store_true",
                    help="g2-b10: zusaetzlich den Wert-Hauptkopf (value_head) auf R1-R5 neu lernen, "
                         "eigener Fruehstopp (Brier R5, Auswahlhaelfte); Default aus = A1 wie bisher")
    ap.add_argument("--main-head-init", default="checkpoint", choices=list(MAIN_HEAD_INIT_CHOICES),
                    help="g2-b10: Start des Hauptkopfs, checkpoint = Kopf des Checkpoints, random = "
                         "nn.Linear-Standardinit (Seed --seed + %d)" % MAIN_HEAD_INIT_SEED_OFFSET)
    # round_block_forms importiert auf Modulebene nichts aus dem Projekt (neural_net erst nach der
    # Umgebung, siehe unten).
    from round_block_forms import (BLOCK_HEAD_CHOICES, BLOCK_TARGET_CHOICES,
                                   BLOCK_TARGET_ROUND_DIST_CONVOLVED, BLOCK_TARGET_ROUND_MARGIN,
                                   BLOCK_TARGET_SOFT_FORM, BLOCK_TARGET_TEACHER_NEXT_ROUND,
                                   BLOCK_TARGETS_WITH_TEACHER, DEFAULT_ROUND_MARGIN_BOUND,
                                   LOSS_FORM_FULL, STAGE2_TARGET_LOSS_FORM,
                                   block_sigmas_from_recipe, check_block_teacher_mu,
                                   check_round_margin_bound, check_stage2_mu, parse_block_sigmas)
    ap.add_argument("--base-epochs", type=int, default=None,
                    help="Epochenzahl des Basistrainings, wenn sie absichtlich vom Rezept abweicht "
                         "(Stufe 3 auf Stufe-2-Staenden: 6 bzw. 5); Default: epochs des Rezepts")
    ap.add_argument("--block-lr", type=float, default=None,
                    help="Lernrate der Bloecke ausdruecklich (Default: lr des Rezepts, das dann zum "
                         "Manifest passen muss)")
    ap.add_argument("--block-head", default="free", choices=list(BLOCK_HEAD_CHOICES),
                    help="par.10: Form der Rundenbloecke; free = freie K Logits (Bestand), logistic/"
                         "logistic2 = parametrischer Kopf wie der Hauptkopf von g2-b51")
    ap.add_argument("--block-target", default="hard", choices=list(BLOCK_TARGET_CHOICES),
                    help="par.10: Form-Ziel der Bloecke; hard = Bestand, soft_form = weiches Form-Ziel "
                         "wie g2-b47/g2-b52 mit der Breite der Runde des Blocks; teacher_next_round = "
                         "g2-b62 (PREREG_entity_round_result_heads.md par.3), braucht "
                         "--block-form-teacher und --block-form-teacher-mu")
    ap.add_argument("--block-form-teacher", default=None,
                    help="g2-b62: Lehrer-Checkpoint (Pfad zur .pth); seine Margin-Verteilung "
                         "(margin_logits = Hauptkopf) am ersten Zustand der Folgerunde")
    ap.add_argument("--block-form-teacher-mu", type=float, default=None,
                    help="g2-b62: Anteil des echten Endes im Form-Ziel, [0, 1]; kein Default "
                         "(Nutzer-Entscheid); 1 = hartes Ziel")
    ap.add_argument("--block-form-teacher-output", default="main", choices=["main", "round_blocks"],
                    help="g2-b62: Lehrer-Ausgang; main = Hauptkopf margin_logits (Default), "
                         "round_blocks = margin_leaf_logits wie im Spiel am Blatt (Block der Runde "
                         "der Tabellenzeile, R5 Hauptkopf); verlangt einen Lehrer mit A1-Bloecken")
    ap.add_argument("--block-form-sigma-by-round", default=None,
                    help="par.10: vier Breiten 's1,s2,s3,s4' (Punkte, R1-R4) fuer --block-target "
                         "soft_form; ohne Angabe die ersten vier Werte von margin_form_sigma_by_round "
                         "der Rezeptklasse")
    ap.add_argument("--block-round-margin-bound", type=int, default=None,
                    help="g2-b87 Stufe 1 (--block-target round_margin): Klassen -b..b (2b+1), Default "
                         "%d (evaluations/artifacts/round_margin_distribution_count.json)"
                         % DEFAULT_ROUND_MARGIN_BOUND)
    ap.add_argument("--block-round-dist-source", default=None,
                    help="g2-b87 Stufe 2 (--block-target round_dist_convolved): Stufe-1-Checkpoint "
                         "(--save-checkpoint eines round_margin-Laufs auf DERSELBEN Basis)")
    args = ap.parse_args()
    if args.save_checkpoint and not args.save_version:
        raise SystemExit("ABBRUCH: --save-checkpoint braucht --save-version")
    if args.main_head_init != "checkpoint" and not args.retrain_main_head:
        raise SystemExit("ABBRUCH: --main-head-init gilt nur mit --retrain-main-head")
    retrain_main = bool(args.retrain_main_head)
    block_sigmas, sigma_source = None, None
    if args.block_target == BLOCK_TARGET_SOFT_FORM:
        try:
            if args.block_form_sigma_by_round is not None:
                block_sigmas = parse_block_sigmas(args.block_form_sigma_by_round)
                sigma_source = "--block-form-sigma-by-round"
            else:
                block_sigmas = block_sigmas_from_recipe(args.recipe, args.recipe_class)
                sigma_source = (f"{args.recipe} Klasse {args.recipe_class}, margin_form_sigma_by_round "
                                f"R1-R4")
        except ValueError as e:
            raise SystemExit(f"ABBRUCH: {e}")
        if block_sigmas is None:
            raise SystemExit("ABBRUCH: --block-target soft_form ohne Breiten: weder "
                             "--block-form-sigma-by-round noch margin_form_sigma_by_round im Rezept")
    elif args.block_form_sigma_by_round is not None:
        raise SystemExit("ABBRUCH: --block-form-sigma-by-round gilt nur mit --block-target soft_form")
    teacher_mu = None
    stage1 = args.block_target == BLOCK_TARGET_ROUND_MARGIN
    stage2 = args.block_target in STAGE2_TARGET_LOSS_FORM
    stage2_loss_form = STAGE2_TARGET_LOSS_FORM.get(args.block_target)
    round_bound = None
    if stage1:
        try:
            round_bound = check_round_margin_bound(DEFAULT_ROUND_MARGIN_BOUND
                                                   if args.block_round_margin_bound is None
                                                   else args.block_round_margin_bound)
        except ValueError as e:
            raise SystemExit(f"ABBRUCH: {e}")
        if args.block_head != "free":
            raise SystemExit("ABBRUCH: --block-target round_margin nur mit --block-head free")
        if args.dump_dir:
            raise SystemExit("ABBRUCH: --dump-dir nicht mit --block-target round_margin (keine "
                             "Margin-Bereiche in den Bloecken)")
    elif args.block_round_margin_bound is not None:
        raise SystemExit("ABBRUCH: --block-round-margin-bound gilt nur mit --block-target round_margin")
    if (stage1 or stage2) and retrain_main:
        raise SystemExit("ABBRUCH: g2-b87-Ziele nicht mit --retrain-main-head")
    if stage2:
        if not args.block_round_dist_source:
            raise SystemExit(f"ABBRUCH: --block-target {args.block_target} braucht "
                             "--block-round-dist-source")
        if not Path(args.block_round_dist_source).is_file():
            raise SystemExit(f"ABBRUCH: Stufe-1-Checkpoint fehlt: {args.block_round_dist_source}")
    elif args.block_round_dist_source is not None:
        raise SystemExit("ABBRUCH: --block-round-dist-source gilt nur mit --block-target "
                         "round_dist_convolved oder round_dist_convolved_side_clipped")
    if args.block_target in BLOCK_TARGETS_WITH_TEACHER:
        # Voller Verlust (g2-b87): mu bedeutungslos, nicht verlangt, nur 0 zulaessig.
        mu_required = stage2_loss_form != LOSS_FORM_FULL
        if not args.block_form_teacher or (mu_required and args.block_form_teacher_mu is None):
            raise SystemExit(f"ABBRUCH: --block-target {args.block_target} braucht --block-form-teacher"
                             + (" und --block-form-teacher-mu" if mu_required else ""))
        try:
            teacher_mu = (check_stage2_mu(args.block_form_teacher_mu, stage2_loss_form) if stage2
                          else check_block_teacher_mu(args.block_form_teacher_mu))
        except ValueError as e:
            raise SystemExit(f"ABBRUCH: {e}")
        if not Path(args.block_form_teacher).is_file():
            raise SystemExit(f"ABBRUCH: Lehrer-Checkpoint fehlt: {args.block_form_teacher}")
    elif (args.block_form_teacher is not None or args.block_form_teacher_mu is not None
          or args.block_form_teacher_output != "main"):
        raise SystemExit("ABBRUCH: --block-form-teacher/--block-form-teacher-mu/"
                         "--block-form-teacher-output gelten nur mit --block-target teacher_next_round "
                         "oder round_dist_convolved(_side_clipped)")
    block_form = block_form_record(args.block_head, args.block_target, block_sigmas, sigma_source)
    if stage1:
        block_form = block_form_record(args.block_head, args.block_target, round_margin={
            "bound": round_bound, "n_classes": 2 * round_bound + 1,
            "values": f"-{round_bound}..{round_bound} Punkte, Raender offen",
            "source": "margin_form_teacher.teacher_reference(next_round) Spalte 1 (shift)",
            "loss": "Kreuzentropie gegen die geklemmte Klasse, Gewicht value_weights * Stichprobe",
            "early_stop": "mittlere Kreuzentropie je Block, Auswahlhaelfte, Zeilen mit Folgerunde",
            "prereg": "PREREG_entity_round_result_heads.md par.11 (g2-b87 Stufe 1)"})

    t0, c0 = time.monotonic(), time.process_time()
    print(f"== round_block_probe ({PREREG}) Start {datetime.now():%Y-%m-%d %H:%M:%S}", flush=True)
    import torch
    ckpt = torch.load(args.checkpoint, map_location="cpu")
    base_sha = None
    stage1_heads = stage1_ckpt = None
    if stage1 or stage2:
        from margin_form_teacher import file_sha256 as _sha
        base_sha = _sha(args.checkpoint)
    if stage2:
        # Frueh pruefen (vor Daten und Features): Stufe 1 muss auf DERSELBEN Basis gelernt sein.
        from round_block_forms import load_round_margin_blocks
        stage1_ckpt = torch.load(args.block_round_dist_source, map_location="cpu", weights_only=False)
        try:
            # Breite: hier die des Checkpoints selbst; gegen die Bloecke des Modells geprueft, sobald
            # es gebaut ist (unten).
            stage1_heads, round_bound = load_round_margin_blocks(
                stage1_ckpt, base_sha, int(stage1_ckpt.get("hidden", -1)) if isinstance(stage1_ckpt, dict) else -1)
        except (ValueError, KeyError, RuntimeError) as e:
            raise SystemExit(f"ABBRUCH: --block-round-dist-source {args.block_round_dist_source}: {e}")
    version = ckpt.get("version") or re.sub(r"^alphazero_|_(ep\d+|best|brierbest)$", "",
                                             Path(args.checkpoint).stem)
    man_path = Path(args.train_manifest) if args.train_manifest else find_train_manifest(version)
    # Umgebung VOR jedem Projekt-Import (neural_net liest MOSAIC_* beim Import)
    from checkpoint_val_eval import file_row_ranges, rel, resolve_env_and_recipe
    env_report, _, _, manifest = resolve_env_and_recipe(
        SimpleNamespace(train_manifest=str(man_path), margin_fields=True))
    st = recipe_settings(args.recipe, args.recipe_class, manifest, block_lr=args.block_lr,
                         base_epochs=args.base_epochs)
    if args.train_cache_file:
        if str((manifest.get("mosaic_env") or {}).get("MOSAIC_SOLVER_TARGET_HEAD")) != "1":
            raise SystemExit("ABBRUCH: --train-cache-file nur fuer Rumpfe mit MOSAIC_SOLVER_TARGET_HEAD 1 im Manifest.")
        if os.environ.get("MOSAIC_NO_SOLVER_INPUTS") != "1":
            raise SystemExit("ABBRUCH: --train-cache-file braucht MOSAIC_NO_SOLVER_INPUTS 1 in der Shell (Folgestufen auf 798).")
        st["cache_file_recipe"], st["cache_file"] = st["cache_file"], str(args.train_cache_file)
    seed = int(args.seed if args.seed is not None else (st["train_seed"] or 0))
    if retrain_main:
        problems = main_head_recipe_problems(manifest.get("cli_args") or {})
        if problems:
            raise SystemExit("ABBRUCH: --retrain-main-head, Hauptkopf-Verlust des Basistrainings "
                             "nicht nachgebaut:\n   " + "\n   ".join(problems))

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

    model, load_report = build_probe_model(ckpt, seed, block_head=args.block_head)
    model.to(device)
    print(f"   Modell: {load_report['params_trainable']:,} Blockparameter trainierbar, "
          f"{load_report['params_frozen']:,} eingefroren", flush=True)
    print(f"   Bloecke: Kopf {args.block_head}, Ziel {args.block_target}"
          + (f", Breiten R1-R4 {block_sigmas} ({sigma_source})" if block_sigmas else "")
          + (f", Stufe-1-Klassen -{round_bound}..{round_bound}" if (stage1 or stage2) else ""), flush=True)
    if stage2:
        if int(stage1_ckpt["hidden"]) != int(model._round_block_dims[0]):
            raise SystemExit(f"ABBRUCH: Stufe-1-Bloecke lesen {stage1_ckpt['hidden']} Eingaenge, die "
                             f"Bloecke dieses Modells {model._round_block_dims[0]}")
        stage1_heads.to(device)
    main_names = []
    if retrain_main:
        n_t, n_f, main_names = enable_main_head_training(model)
        load_report.update({"main_head_parameter_names": main_names,
                            "params_trainable_with_main_head": n_t,
                            "params_frozen_with_main_head": n_f,
                            "main_head_init": args.main_head_init})
        print(f"   g2-b10: Hauptkopf trainierbar ({', '.join(main_names)}), zusammen mit den Bloecken "
              f"{n_t:,} trainierbar, {n_f:,} eingefroren; Init {args.main_head_init}", flush=True)
    max_round = N_ROUNDS if retrain_main else N_BLOCKS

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
    cache_mask = ((rounds >= 1) & (rounds <= max_round) & torch.isfinite(m_eff) & (outcome >= 0)
                  & (vw > 0))
    cache_rows = torch.nonzero(cache_mask).view(-1)
    print(f"   Trainings-Monolith {n_rows:,} Zeilen, Blockzeilen (R1-R{max_round}, gueltig, vw>0) "
          f"{cache_rows.numel():,}, root_q-Anteil {root_q_frac:.3f}", flush=True)
    tr = extract_features(model, ds, cache_rows, device, args.feature_batch, torch.float16, "train")
    round_mismatch_train = int((tr["round_flat"] != rounds[cache_rows]).sum())
    row_to_cache = torch.full((n_rows,), -1, dtype=torch.long)
    row_to_cache[cache_rows] = torch.arange(cache_rows.numel())
    cache = {"feats": tr["feats"], "row_to_cache": row_to_cache, "m_eff": m_eff[cache_rows],
             "m_now": ds.margin_now.view(-1).float()[cache_rows], "outcome": outcome[cache_rows],
             "rounds": rounds[cache_rows], "side_mix": ds.margin_side_mix[cache_rows]}
    if block_sigmas is not None:
        # par.10: Breite je Cache-Zeile aus ihrer Runde; ohne soft_form kein Schluessel (Bestand).
        from round_block_forms import block_form_sigma_rows
        cache["block_form_sigma"] = block_form_sigma_rows(cache["rounds"], block_sigmas)
    if stage1:
        # g2-b87 Stufe 1: Rest-Margin der Runde ab der Zeile = Verschiebung des next_round-Verweises
        # (dieselbe Definition und Perspektive wie teacher_next_round), geklemmt auf -b..b.
        from margin_form_teacher import teacher_reference
        from round_block_forms import round_margin_targets
        _, rm_ref = teacher_reference(ds, "next_round")
        rm_ref_c = rm_ref[cache_rows]
        rm_idx, rm_ok = round_margin_targets(rm_ref_c[:, 1], rm_ref_c[:, 0] >= 0, round_bound)
        cache["block_round_margin"] = {"idx": rm_idx, "valid": rm_ok}
        rm_shift_ok = rm_ref_c[rm_ok, 1]
        block_form["block_round_margin"].update({
            "frac_block_rows_with_source": float(rm_ok.float().mean()) if rm_ok.numel() else 0.0,
            "frac_targets_clamped_train": (float((rm_shift_ok.abs() > round_bound).float().mean())
                                           if rm_shift_ok.numel() else 0.0)})
        print(f"   g2-b87 Stufe 1: Blockzeilen mit Folgerunde "
              f"{block_form['block_round_margin']['frac_block_rows_with_source']:.4f}, Ziele am Rand "
              f"geklemmt {block_form['block_round_margin']['frac_targets_clamped_train']:.5f}", flush=True)
    if teacher_mu is not None:
        # g2-b62: Lehrer-Verteilung am ersten Zustand der Folgerunde (Quelle next_round von
        # g2-b49), Tabelle neben dem Cache des Trainings-Monolithen gespeichert bzw. von dort
        # gelesen (margin_form_teacher.attach_teacher_form mit store).
        from margin_form_teacher import (attach_teacher_form, check_teacher_compatible,
                                         check_teacher_output, file_sha256)
        from round_block_forms import (block_teacher_cache_entry,
                                       build_model_from_checkpoint_with_round_blocks)
        t_k_min = int(model.margin_k_range[0].item())
        t_k_max = int(model.margin_k_range[-1].item())
        t_resid = bool(int(model.margin_residual.item()))
        t_ckpt = torch.load(args.block_form_teacher, map_location="cpu", weights_only=False)
        with torch.random.fork_rng(devices=[]):  # Modellbau zieht Zufallszahlen; global unberuehrt
            teacher, _ = build_model_from_checkpoint_with_round_blocks(t_ckpt)
        t_out = args.block_form_teacher_output
        t_err = check_teacher_compatible(teacher, t_k_min, t_k_max, t_resid)
        if t_err is None:
            t_err = check_teacher_output(teacher, t_out)  # round_blocks ohne Bloecke: Abbruch
        if t_err is None and int(teacher.input_size) != int(ds.input_size):
            t_err = f"Eingangsbreite {teacher.input_size}, Datensatz {ds.input_size}"
        if t_err is not None:
            raise SystemExit(f"ABBRUCH: --block-form-teacher {args.block_form_teacher}: {t_err}")
        teacher.to(device)
        t_sha = file_sha256(args.block_form_teacher)
        t_t0 = time.monotonic()
        t_table, t_frac, t_info = attach_teacher_form(
            ds, teacher, "next_round", device, batch_size=args.feature_batch, progress_every=100,
            store={"teacher_sha256": t_sha, "k_min": t_k_min, "k_max": t_k_max, "residual": t_resid},
            output=t_out)
        t_ref = ds.margin_form_teacher_ref
        # Der Verweis gehoert in den Sonden-Cache, nicht ins Batch-Tupel des Datensatzes.
        ds.margin_form_teacher_ref = None
        del teacher, t_ckpt
        t_ref_cache = t_ref[cache_rows]
        if stage2:
            # g2-b87 Stufe 2: Lehrer-Tabelle und Verweis wie teacher_next_round (dieselbe Datei
            # `.teacher_form_<hash16>.pt` bei gleichem Lehrer, Ausgang und Fenster), aber statt der
            # Verschiebung um das beobachtete Rundenergebnis die Faltung mit Stufe 1.
            from round_block_forms import block_round_dist_cache_entry
            cache["block_round_dist"] = block_round_dist_cache_entry(
                t_table, t_ref_cache, teacher_mu, t_k_min, t_k_max, stage1_heads, round_bound,
                loss_form=stage2_loss_form)
        else:
            cache["block_form_teacher"] = block_teacher_cache_entry(t_table, t_ref_cache, teacher_mu,
                                                                    t_k_min)
        t_block_frac = float((t_ref_cache[:, 0] >= 0).float().mean().item()) if cache_rows.numel() else 0.0
        t_flip_frac = (float(((t_ref_cache[:, 0] >= 0) & (t_ref_cache[:, 2] < 0)).float().mean().item())
                       if cache_rows.numel() else 0.0)
        block_form = block_form_record(args.block_head, args.block_target, block_sigmas, sigma_source,
                                       teacher={"checkpoint": rel(args.block_form_teacher),
                                                "sha256": t_sha, "mu": teacher_mu,
                                                "source": "next_round",
                                                "teacher_output": t_out,
                                                "teacher_output_head": (
                                                    "margin_logits (Hauptkopf)" if t_out == "main"
                                                    else "margin_leaf_logits (Block der Runde der "
                                                         "Tabellenzeile R1-R4, R5 Hauptkopf)"),
                                                "table_file": os.path.basename(t_info["path"]),
                                                "table_key": t_info["key"],
                                                "table_status": t_info["status"],
                                                "table_rows": int(t_table.shape[0]),
                                                "frac_train_rows_with_source": t_frac,
                                                "frac_block_rows_with_source": t_block_frac,
                                                "frac_block_rows_player_switch": t_flip_frac,
                                                "seconds": round(time.monotonic() - t_t0, 1)},
                                       round_dist=(None if not stage2 else {
                                           "source_checkpoint": rel(args.block_round_dist_source),
                                           "source_sha256": file_sha256(args.block_round_dist_source),
                                           "source_bound": round_bound,
                                           "source_n_classes": 2 * round_bound + 1,
                                           "source_base_checkpoint": stage1_ckpt.get("base_checkpoint"),
                                           "source_best_epoch_per_block": stage1_ckpt.get(
                                               "best_epoch_per_block"),
                                           "loss_form": stage2_loss_form,
                                           "loss": ("Kreuzentropie ueber alle Bereiche gegen Q, ohne "
                                                    "Seiten-Zerlegung, ohne side_mix, ohne Beschneidung "
                                                    "(round_block_forms.round_dist_full_block_loss)"
                                                    if stage2_loss_form == LOSS_FORM_FULL else
                                                    "Bestandsverlust margin_round_block_loss mit "
                                                    "form_teacher: Seite gegen hartes Ergebnis mit "
                                                    "p_root-Beimischung, Q nur als Form auf der "
                                                    "eingetretenen Seite"),
                                           "mu": (None if stage2_loss_form == LOSS_FORM_FULL
                                                  else teacher_mu),
                                           "teacher_shift_used": False,
                                           "teacher_sign_used": True,
                                           "clamp": f"Masse jenseits {t_k_min}..{t_k_max} am Rand",
                                           "rows_without_source": (
                                               "ausmaskiert (Gewicht 0)" if stage2_loss_form == LOSS_FORM_FULL
                                               else "hartes Ziel (teacher_form_target, wie "
                                                    "teacher_next_round)"),
                                           "frac_block_rows_without_source": 1.0 - t_block_frac,
                                           "prereg": "PREREG_entity_round_result_heads.md par.11 "
                                                     "(g2-b87 Stufe 2)"}))
        print(f"   {('g2-b87 Stufe 2, Verlust ' + stage2_loss_form) if stage2 else 'g2-b62'}: Lehrer {rel(args.block_form_teacher)} (Ausgang {t_out}), mu {teacher_mu:g}; Tabelle "
              f"{t_info['status']} ({os.path.basename(t_info['path'])}, {t_table.shape[0]:,} Zeilen); "
              f"Blockzeilen mit Quelle {t_block_frac:.4f}, davon mit Spielerwechsel (Anteil an allen "
              f"Blockzeilen) {t_flip_frac:.4f}", flush=True)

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
    main_check = None
    if retrain_main:
        in_rounds = (vrounds >= 1) & (vrounds <= N_ROUNDS)
        sel_rows_main = np.flatnonzero(base & in_rounds & (fold == SELECTION_FOLD))
        chk_rows_main = np.flatnonzero(base & in_rounds & (fold == CHECK_FOLD))
        # Harte Kontrolle: Hauptkopf aus den gespeicherten Features/Spalten gegen den Netzausgang
        # (alter Kopf, VOR einem Neusetzen), alle Val-Zeilen.
        vp_old_chk, veu_old_chk = val_main_head_values(model, val, np.arange(nv), device)
        main_check = float(max(np.abs(vp_old_chk - val["p_main"]).max(),
                               np.abs(veu_old_chk - val["eu_main"]).max()))
        if main_check > 1e-4:
            raise SystemExit(f"ABBRUCH: Hauptkopf-Nachrechnung (val) weicht um {main_check:.3g} vom "
                             f"Netzausgang ab (Toleranz 1e-4)")
        if args.main_head_init == "random":
            reinit_main_head(model, seed)
        print(f"   g2-b10: Hauptkopf-Grundmenge R1-R5 Auswahl {sel_rows_main.size:,}, Pruefung "
              f"{chk_rows_main.size:,} Zeilen; Nachrechnung max. Abweichung {main_check:.2e}", flush=True)
    data_s = time.monotonic() - t_data
    print(f"   Val {nv:,} Zeilen in {len(file_names)} Dateien; Grundmenge R1-R4: Auswahl "
          f"{sel_rows.size:,} Zeilen ({int((fold_of_file == 0).sum())} Dateien), Pruefung "
          f"{chk_rows.size:,} ({int((fold_of_file == 1).sum())} Dateien); Datenaufbau {data_s:.0f} s",
          flush=True)
    v_rm_idx = None
    if stage1:
        # g2-b87 Stufe 1: Val-Ziel wie im Training; Auswahl/Pruefung nur Zeilen mit Folgerunde.
        # Erst NACH der Feature-Kontrolle oben (die liest die Bloecke in Bestandsform) wird die
        # letzte Blockschicht auf 2b+1 Klassen umgebaut.
        from margin_form_teacher import teacher_reference
        from round_block_forms import make_round_blocks_round_margin, round_margin_targets
        _, v_rm_ref = teacher_reference(dsv, "next_round")
        v_rm_idx, v_rm_ok = round_margin_targets(v_rm_ref[:, 1], v_rm_ref[:, 0] >= 0, round_bound)
        v_ok_np = v_rm_ok.numpy()
        n_sel_before, n_chk_before = sel_rows.size, chk_rows.size
        sel_rows = sel_rows[v_ok_np[sel_rows]]
        chk_rows = chk_rows[v_ok_np[chk_rows]]
        make_round_blocks_round_margin(model, round_bound, seed)
        model.margin_round_heads.to(device)
        block_form["block_round_margin"].update({
            "val_selection_rows_without_source": int(n_sel_before - sel_rows.size),
            "val_check_rows_without_source": int(n_chk_before - chk_rows.size)})
        print(f"   g2-b87 Stufe 1: Bloecke auf {2 * round_bound + 1} Klassen umgebaut; Val ohne "
              f"Folgerunde: Auswahl {n_sel_before - sel_rows.size}, Pruefung {n_chk_before - chk_rows.size} "
              f"Zeilen", flush=True)

    # ---- Training der Bloecke ----
    params = block_parameters(model)
    optimizer = torch.optim.Adam(params, lr=st["lr"])
    scheduler = torch.optim.lr_scheduler.CosineAnnealingLR(optimizer, T_max=st["lr_t_max"])
    gen = torch.Generator().manual_seed(seed)
    tracker = BestBlockTracker()
    main_optimizer = main_scheduler = main_tracker = None
    trained_prefixes = (BLOCK_PREFIX,)
    if retrain_main:
        main_optimizer = torch.optim.Adam(main_head_parameters(model), lr=st["lr"])
        main_scheduler = torch.optim.lr_scheduler.CosineAnnealingLR(main_optimizer, T_max=st["lr_t_max"])
        main_tracker = BestBlockTracker(n_blocks=1)
        trained_prefixes = (BLOCK_PREFIX, MAIN_HEAD_PREFIX)
        if args.main_head_init == "checkpoint":
            # Startstand = Kopf des Checkpoints ist Kandidat (Epoche 0): verbessert das Training R5
            # nie, bleibt der alte Kopf stehen statt eines schlechteren.
            per0, _ = main_head_selection_briers(val["p_main"][sel_rows_main], voutcome[sel_rows_main],
                                                 vrounds[sel_rows_main])
            main_tracker.update(0, [per0[MAIN_HEAD_SELECT_ROUND - 1]], [model.value_head])
    frozen_before = {n: p.detach().cpu().clone() for n, p in model.named_parameters()
                     if not n.startswith(trained_prefixes)}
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
                                   value_weight, log_every=2000, label=f"ep{epoch + 1}",
                                   main_optimizer=main_optimizer)
        scheduler.step()
        if stage1:
            # g2-b87 Stufe 1: Fruehstopp auf der Kreuzentropie des eigenen Ziels (kein Brier: die
            # Bloecke sagen das Rundenergebnis, keine Siegwahrscheinlichkeit).
            blk = round_margin_selection_ce(model, val, sel_rows, v_rm_idx, device)
            tracker.update(epoch + 1, blk, model.margin_round_heads)
            history.append({"epoch": epoch + 1, "lr": lr_now, "subsample_frac": frac, **stats,
                            "selection_ce_round_margin_block": blk})
            print(f"   Auswahl-Kreuzentropie je Block R1-R4: " + " ".join(f"{x:.5f}" for x in blk)
                  + f" | {stats['seconds']:.0f} s", flush=True)
            continue
        blk, main_b = selection_briers(model, val, sel_rows, device)
        tracker.update(epoch + 1, blk, model.margin_round_heads)
        history.append({"epoch": epoch + 1, "lr": lr_now, "subsample_frac": frac, **stats,
                        "selection_brier_block": blk, "selection_brier_main": main_b})
        print(f"   Auswahl-Brier je Block R1-R4: " + " ".join(f"{x:.5f}" for x in blk)
              + " | Hauptausgang " + " ".join(f"{x:.5f}" for x in main_b)
              + f" | {stats['seconds']:.0f} s", flush=True)
        if retrain_main:
            main_scheduler.step()
            vp_sel, _ = val_main_head_values(model, val, sel_rows_main, device)
            per_r, all_r = main_head_selection_briers(vp_sel, voutcome[sel_rows_main],
                                                      vrounds[sel_rows_main])
            main_tracker.update(epoch + 1, [per_r[MAIN_HEAD_SELECT_ROUND - 1]], [model.value_head])
            history[-1].update({"selection_brier_main_head_new_per_round": per_r,
                                "selection_brier_main_head_new_all": all_r})
            print(f"   Auswahl-Brier Hauptkopf neu R1-R5: " + " ".join(f"{x:.5f}" for x in per_r)
                  + f" | alle {all_r:.5f} | Fruehstopp liest R{MAIN_HEAD_SELECT_ROUND}", flush=True)
    frozen_unchanged = all(torch.equal(frozen_before[n], p.detach().cpu())
                           for n, p in model.named_parameters() if not n.startswith(trained_prefixes))
    if not frozen_unchanged:
        raise SystemExit("ABBRUCH: eingefrorene Parameter haben sich veraendert")

    # ---- Bericht auf der Pruefhaelfte ----
    chk_files = np.flatnonzero(fold_of_file == CHECK_FOLD)
    chk_pos_of = {int(p): i for i, p in enumerate(chk_files)}
    idx = bootstrap_index(chk_files.size, BOOTSTRAP_DRAWS, BOOTSTRAP_SEED)
    variants = {}
    block_rows_all = np.flatnonzero(in_blocks)
    variants_main = {}
    main_head_meta = None
    if retrain_main:
        main_head_meta = {"retrain_main_head": True, "main_head_init": args.main_head_init,
                          "main_head_init_seed": (seed + MAIN_HEAD_INIT_SEED_OFFSET
                                                  if args.main_head_init == "random" else None),
                          "main_head_parameters": main_names,
                          "early_stop": f"Brier V_P, Auswahlhaelfte, Runde {MAIN_HEAD_SELECT_ROUND}",
                          "best_epoch_main_head": main_tracker.epoch[0],
                          "best_epoch_per_block": {f"R{i + 1}": e for i, e in enumerate(tracker.epoch)},
                          "recipe": args.recipe, "recipe_class": args.recipe_class,
                          "prereg": "PREREG_entity_search_generations.md Wertkopf-Wiedervorlage (1); "
                                    "PREREG_entity_g2_window.md g2-b10"}
    round_margin_result = None
    if stage1:
        # g2-b87 Stufe 1: Bericht auf der Pruefhaelfte (Kreuzentropie, Lage, Breite je Runde), dann
        # Stufe-1-Checkpoint (nur Bloecke, nicht spielbar). Der Brier-Bericht unten entfaellt: die
        # Bloecke geben keine Margin-Bereiche aus.
        from round_block_forms import round_margin_blocks_state, round_margin_checkpoint
        round_margin_result = {"ohne_fruehstopp": round_margin_check_report(
            model, val, chk_rows, v_rm_idx, round_bound, device, marginal_rows=sel_rows)}
        tracker.load_into(model.margin_round_heads)
        round_margin_result["fruehstopp_je_block"] = round_margin_check_report(
            model, val, chk_rows, v_rm_idx, round_bound, device, marginal_rows=sel_rows)
        round_margin_result["fruehstopp_je_block"]["_epoch_per_block"] = {
            f"R{i + 1}": e for i, e in enumerate(tracker.epoch)}
        for vname, res in round_margin_result.items():
            for r, m in res.items():
                if r.startswith("_"):
                    continue
                print(f"   [{vname}] {r}: CE {m['ce']:.4f} (Randverteilung "
                      f"{m.get('ce_marginal_selection_half', float('nan')):.4f}), E[X] {m['mean_pred']:+.2f} "
                      f"Ziel {m['mean_target']:+.2f}, SD vorhergesagt {m['sd_pred_mean']:.2f} Ziel "
                      f"{m['sd_target']:.2f}, Steigung {m['slope_target_on_pred']:.3f}", flush=True)
        if args.save_checkpoint:
            s1 = round_margin_checkpoint(
                round_margin_blocks_state(model), round_bound, rel(args.checkpoint), base_sha,
                int(model._round_block_dims[0]),
                {"version": args.save_version, "seed": int(seed), "epochs": int(args.epochs),
                 "best_epoch_per_block": {f"R{i + 1}": e for i, e in enumerate(tracker.epoch)},
                 "recipe": args.recipe, "recipe_class": args.recipe_class, "block_form": block_form,
                 "timestamp": datetime.now().isoformat(timespec="seconds"),
                 "tool": "tools/probes/round_block_probe.py"})
            path = Path(args.save_checkpoint)
            path.parent.mkdir(parents=True, exist_ok=True)
            tmp = Path(str(path) + ".tmp")
            torch.save(s1, tmp)
            tmp.replace(path)
            print(f"   Stufe-1-Checkpoint gespeichert (NICHT spielbar): {path}", flush=True)
    for vname in (() if stage1 else ("ohne_fruehstopp", "fruehstopp_je_block")):
        if vname == "fruehstopp_je_block":
            tracker.load_into(model.margin_round_heads)
            if retrain_main:
                main_tracker.load_into([model.value_head])
            if args.save_checkpoint:
                save_posttrained_checkpoint(ckpt, model, args, tracker, seed, main_head_meta=main_head_meta,
                                            block_form=block_form)
        if retrain_main:
            vp_new, veu_new = val_main_head_values(model, val, np.arange(nv), device)
            rows_m = {"round": vrounds[chk_rows_main], "outcome": voutcome[chk_rows_main],
                      "m_eff": vm_eff[chk_rows_main],
                      "file_pos": np.array([chk_pos_of[int(p)] for p in file_pos[chk_rows_main]],
                                           dtype=np.int64),
                      "p_new": vp_new[chk_rows_main], "eu_new": veu_new[chk_rows_main] - 0.5,
                      "p_old": val["p_main"][chk_rows_main], "eu_old": val["eu_main"][chk_rows_main] - 0.5}
            variants_main[vname] = check_half_metrics(
                rows_m, chk_files.size, idx, MARGIN_UTILITY_K, rounds=range(1, N_ROUNDS + 1),
                sides=("new", "old"), diff_key="new_minus_old")
            if vname == "fruehstopp_je_block":
                variants_main[vname]["_epoch_main_head"] = main_tracker.epoch[0]
            for r, m in variants_main[vname].items():
                if r.startswith("_"):
                    continue
                d = m["new_minus_old"]
                print(f"   [{vname}] Hauptkopf {r}: Brier neu {m['new']['brier']:.5f} alt "
                      f"{m['old']['brier']:.5f} diff {d['brier']['diff']:+.5f} {d['brier']['ci95']}; "
                      f"U-Brier diff {d['u_brier']['diff']:+.5f}; Steigung neu {m['new']['eu_slope']:.3f} "
                      f"alt {m['old']['eu_slope']:.3f}", flush=True)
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
            # g2-b10: Hauptausgang im Dump = NEUER Kopf (der, den das gespeicherte Netz als
            # value_*_main ausgibt und in R5 liest); der alte steht unter *_main_old.
            eu_main_d = veu_new if retrain_main else val["eu_main"]
            p_main_d = vp_new if retrain_main else val["p_main"]
            extra = ({"value_eu_main_old": val["eu_main"].astype(np.float32),
                      "value_p_main_old": val["p_main"].astype(np.float32)} if retrain_main else {})
            leaf_eu = np.where(in_blocks, veu_full, eu_main_d)
            leaf_p = np.where(in_blocks, vp_full, p_main_d)
            np.savez_compressed(
                Path(args.dump_dir) / f"{Path(args.checkpoint).stem}_probe_{vname}.npz",
                round=vrounds.astype(np.int64), outcome=voutcome.astype(np.float32),
                mask_vw=mask_vw.astype(np.float32), file_index=file_index,
                file_names=np.array(file_names), margin_eff_final=vm_eff.astype(np.float32),
                margin_now=dsv.margin_now.view(-1).float().numpy(),
                value_eu=leaf_eu.astype(np.float32), value_p=leaf_p.astype(np.float32),
                value_eu_main=eu_main_d.astype(np.float32),
                value_p_main=p_main_d.astype(np.float32),
                value_eu_block=veu_full.astype(np.float32), value_p_block=vp_full.astype(np.float32),
                value_head_variant=np.array("margin"), margin_target=np.array(
                    "rest" if bool(int(model.margin_residual.item())) else "end"), **extra)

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
        "block_form": block_form,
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
    if round_margin_result is not None:
        out["playable"] = False
        out["result_check_half_round_margin"] = round_margin_result
        out["einheit"]["round_margin"] = ("ce: mittlere Kreuzentropie in nats je Zustand; mean/sd: "
                                          "Punkte (Rundenrest ab dem Zustand, geklemmt auf -b..b); "
                                          "Steigung: OLS Ziel auf E[X], dimensionslos")
    if retrain_main:
        old_per_r, old_all = main_head_selection_briers(
            val["p_main"][sel_rows_main], voutcome[sel_rows_main], vrounds[sel_rows_main])
        out["main_head"] = {
            **main_head_meta,
            "n": {"train_rows_r1_5": int(cache_rows.numel()),
                  "selection_rows_r1_5": int(sel_rows_main.size),
                  "check_rows_r1_5": int(chk_rows_main.size),
                  "check_rows_per_round": {f"R{r}": int((vrounds[chk_rows_main] == r).sum())
                                           for r in range(1, N_ROUNDS + 1)}},
            "grundmenge": "wie Bloecke, aber Runden R1-R5 (Training: M* endlich, wdl_outcome >= 0, "
                          "value_weights > 0, Stichprobe q je Epoche; Bericht: Pruefhaelfte, gepaart neu/alt "
                          "auf denselben Zeilen)",
            "loss": "margin_dist.margin_dist_loss(value_head(shared), m_eff, m_now, outcome, rw = "
                    "value_weights * Stichprobe, side_mix) * value_weight, wie train.py ohne loss_weighting",
            "old": "Hauptausgang des eingefrorenen Checkpoints (value_p_main/value_eu_main, vor dem Neusetzen)",
            "selection_brier_main_head_old_per_round": old_per_r,
            "selection_brier_main_head_old_all": old_all,
            "check_main_head_recompute_max_abs_dev_val": main_check,
        }
        out["best_epoch_main_head"] = main_tracker.epoch[0]
        out["result_check_half_main_head"] = variants_main
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    tmp = Path(str(args.out) + ".tmp")
    tmp.write_text(json.dumps(out, indent=1, ensure_ascii=False, default=float) + "\n", encoding="utf-8")
    tmp.replace(args.out)
    print(f"Artefakt: {args.out} ({wall:.0f} s)", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
