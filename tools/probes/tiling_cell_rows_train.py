# -*- coding: utf-8 -*-
"""tools/probes/tiling_cell_rows_train.py -- g2-b16 (Netz-Tiling S1): NUR die 36 Zell-Zeilen lernen.

WAS: g2-b16sN = g2-b87sN (fertiger Checkpoint inklusive Rundenbloecke, Margin-Kopf, Policy-Breite
415), der Policy-Kopf wird auf 451 Ausgaenge aufgefuellt (`train.widen_policy_head_rows`, Nullzeilen),
und NUR die 36 neuen Zeilen der letzten Policy-Schicht (Policy-IDs 415-450 = Zell-IDs
`415 + row6 * 6 + col6`, `neural_net.tiling_cell_action_id`; Gewicht UND Bias) lernen. Alles andere
ist eingefroren und wird BITGLEICH erhalten; das prueft das Werkzeug selbst vor dem Speichern
(`freeze_check`, Abbruch ohne Speichern bei Abweichung). Quelle der Bauform:
evaluations/PREREG_entity_net_tiling.md par.4i-b (Punkte 1-3) und par.4i-e. Hinweis: der in der
Auftragsformulierung genannte Absatz "Training g2-b16 NEU" steht in der Fassung dieser Datei im
Arbeitsbaum NICHT (Grep nach "g2-b16 NEU" ueber *.md, 2026-12-10, ohne Treffer); die Bauform hier folgt
den Auftragspunkten.

G3 (g3-b13sN, PREREG_entity_net_tiling.md par.4i-f): derselbe Ablauf mit g3-b01sN als Quelle. Dessen
Policy-Kopf ist schon 451 breit (Verbreiterung beim Warmstart), die Zell-Zeilen sind exakt Null; `widen_state`
nimmt Breite 451 darum ohne Auffuellen an und prueft die Nullen, `freeze_check` vergleicht dann ebenfalls nur
die Zeilen 0-414 der letzten Schicht.

WARUM so (Einfrieren und Features): Rumpf und versteckte Policy-Schicht sind eingefroren und im
eval-Modus deterministisch. Die Eingabe der letzten Policy-Schicht (Ausgang von `policy_head[:-1]`,
per forward_pre_hook auf `policy_head[-1]`, also aus dem unveraenderten `forward`) haengt damit nur an
der Zeile. Sie wird EINMAL fuer alle Zell-Zeilen gerechnet (float32), danach ist das Training eine
Softmax-Regression auf 36 Zeilen: Kreuzentropie gegen das Policy-Ziel des Datensatzes, Softmax nur
ueber die legalen Zell-IDs der Maske (dieselbe Maskierung wie train.py: `pred + (mask - 1) * 1e9`).

ZEILEN (Zell-Zeilen): Zeilen des Trainings-Monolithen mit policy_weights > 0, Maske ausschliesslich
auf den IDs 415-450 (mindestens eine) und keiner ID darunter. Das sind genau die Zeilen, die der
Datensatzbau unter dem Knopf MOSAIC_TILING_CELL_POLICY mit Zell-Ziel baut (corpus_dataset.py,
`_cell_target`; Ziel und Maske ersetzen dort das alte Ziel, `pol_w` wird 1). Drafting-Zeilen tragen
keine Zell-ID in der Maske und fallen heraus. Als S0-Platzierung zaehlt eine Zell-Zeile mit
One-hot-Ziel (Maximum >= 0,999); `chooser == "s2"`-Records (volle Verteilung) sind im Datensatz nicht
vom S0-Fall zu trennen und werden an der Weichheit des Ziels erkannt und getrennt gezaehlt
(`soft_target_rows`); in g2-Records kommen sie nicht vor (UNGEPRUEFT, S2 ist erst nach der
g2-Erzeugung gebaut worden).

KNOPF: das Werkzeug setzt MOSAIC_TILING_CELL_POLICY=1 SELBST (nach `resolve_env_and_recipe`, vor dem
Import von corpus_dataset) und bricht ab, wenn die Umgebung den Knopf mit anderem Wert traegt.
Begruendung: der Knopf muss beim Cache-SCHLUESSEL und beim Datensatzbau derselbe sein
(file_cache_key._tiling_cell_policy_key liest os.environ in beiden Pfaden); das Manifest der Basis
(b25) traegt ihn nicht, die Kette soll ihn nicht vergessen koennen. Das Werkzeug BAUT KEINEN Cache:
der Monolith der Trainingsliste MIT Knopf (Fenster-Schluessel traegt den Marker `tilingcellpolicy_v1`,
file_cache_key.py:688) muss vorab liegen (`--train-cache-file` oder `data/.cache_<schluessel>.h5`);
fehlt er, Abbruch mit Meldung (ein serieller Neubau kostet Stunden, siehe
corpus_dataset.verify_cache_file). MIT `--build-cache` baut das Werkzeug ihn stattdessen ueber den
Bestandsweg `tools/build_cache_incremental.py --file-list <Trainingsliste> --merge-out <Monolith>`
(Datei-Block-Caches je Datei plus Zusammenfuegen mit Fenster-Schluessel, derselbe Weg wie fuer jeden
Trainings-Monolithen, train.py:5447-5448), als Unterprozess mit der geerbten Umgebung (inklusive
Knopf). Die Datei-Bloecke tragen den Knopf im Schluessel (file_cache_key.per_file_cache_key), werden
also NEU gebaut; schon liegende Bloecke ohne Knopf bleiben unberuehrt und werden nicht benutzt.

VAL-MENGE (Entscheid, Begruendung): STANDARD ist ein Hold-out aus der Trainingsliste, NICHT die
g1-Val-Liste. Grund: das Record-Feld `tiling_choice` (Waehler s0/solver) ist am 2026-12-01 gebaut
worden, ausdruecklich "vor der g2-Erzeugung" (evaluations/PREREG_entity_g2_window.md:382 und :439;
Schreibstelle engine/src/self_play.rs:3349 und :3394). Die g1-Val-Records stammen aus der Zeit davor
(Herleitung aus den Daten der Prereg; die Daten liegen im Arbeitsbaum nicht, UNGEPRUEFT) und tragen
das Feld sehr wahrscheinlich nicht: dann gaebe es dort KEINEN S0-Platzierungsschritt, die Trefferquote
waere ohne Grundmenge. Die g2-Trainingsliste dagegen spielt das Tiling mit S0 (par.4i, g2_window.md
Nr. 4). Der Hold-out ist nach DATEIEN gezogen (`--holdout-frac`, Default 0,1, feste Ziehung
default_rng(HOLDOUT_SEED).permutation ueber die sortierten Dateinamen, UNABHAENGIG vom --seed, damit
alle Seeds dieselben Dateien halten); Trainingszeilen der gehaltenen Dateien gehen NICHT ins Training
der 36 Zeilen. Restschuld: Rumpf und versteckte Policy-Schicht haben diese Dateien im Training von b87
(Wert) bzw. b25 (Policy auf Drafting-Zeilen) gesehen; die Zell-Zeilen nie. Wer die g1-Val-Liste
trotzdem will, gibt `--val-list` an (dann eigener Val-Datensatz, Cache MIT Knopf muss liegen, und bei 0
S0-Zeilen bricht das Werkzeug ab).

TREFFER: Anteil der S0-Platzierungsschritte, bei denen argmax der Logits ueber die LEGALEN Zell-IDs
gleich der S0-Zelle ist. Haupt-Grundmenge: Schritte mit MINDESTENS ZWEI legalen Zellen, denn die
Engine fragt das Netz nur dann (engine/src/self_play.rs:3123, `legal.len() <= 1` entfaellt der
Forward-Pass); Schritte mit genau einer Zelle sind trivial und stehen getrennt. Je Runde 1-4 und
gesamt, mit n (Zeilen), Grundmenge (Zell-Zeilen mit One-hot-Ziel im Hold-out, >= 2 legale Zellen),
Einheit (Anteil Platzierungsschritte, je Zeile ein Schritt), Standardfehler mit der PARTIE als Block
(Partieindex aus `margin_dist.reconstruct_game_index`, Naeherung aus Zeilenreihenfolge; ohne
margin_eff_final die Datei). Dazu der Zufallsboden = Mittel von 1/Anzahl legaler Zellen ueber
dieselben Zeilen. NICHT berichtet: der Treffer einer Null-Policy. Die Engine nimmt bei Gleichstand die
ERSTE legale Platzierung in der Reihenfolge von `generate_tiling_actions` (self_play.rs:3079), die der
Datensatz nicht traegt (nur die Maske, nach ID sortiert); der Wert waere eine geratene Zahl.

EPOCHENWAHL: die Epoche mit dem hoechsten Gesamttreffer (Haupt-Grundmenge) auf dem Hold-out; Gleichstand
= die fruehere. Auswahl und Bericht liegen auf DERSELBEN Menge (leicht optimistisch, bei 2-3 Epochen
und 36 Zeilen klein, aber nicht null; im Artefakt als Hinweis).

AUFRUF (je Seed; GPU oder CPU, kein Messlauf, aber Features ueber den ganzen Zell-Zeilen-Satz):
    python -X utf8 -u tools/probes/tiling_cell_rows_train.py \\
        --checkpoint models/alphazero_g2-b87s1.pth \\
        --recipe models/entity_g2_b25.recipe.json --recipe-class base \\
        --train-list data/window_entity_g2_train.txt --seed 1 \\
        --out evaluations/artifacts/tiling_cell_rows_g2-b16s1.json \\
        --save-checkpoint models/alphazero_g2-b16s1.pth --save-version g2-b16s1 --device cuda
Kette: tools/chains/entity_g2_b16.ps1 -Seed 1.
"""
from __future__ import annotations

import argparse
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
sys.path.insert(0, str(_ROOT / "tools" / "probes"))

PREREG = "PREREG_entity_net_tiling.md par.4i-b und par.4i-e (g2-b16, S1)"
CELL_BASE = 415          # Spiegel von neural_net.TILING_CELL_ACTION_ID_BASE (Test prueft)
CELL_COUNT = 36          # Spiegel von neural_net.TILING_CELL_ACTION_COUNT
TARGET_WIDTH = CELL_BASE + CELL_COUNT   # 451 = config.NUM_ACTIONS
HOLDOUT_SEED = 20261210
ONE_HOT_MIN = 0.999      # Zielmaximum, ab dem eine Zell-Zeile als S0-One-hot zaehlt
MASK_CHUNK = 262144
KNOB = "MOSAIC_TILING_CELL_POLICY"
SCRATCH_TAGS = ("optimizer_state", "scheduler_state", "scaler_state")


# ---------------------------------------------------------------------------
# Bausteine (unit-getestet in tools/tests/test_tiling_cell_rows_train.py)
# ---------------------------------------------------------------------------

def last_policy_layer_keys(state: dict):
    """(Gewichtsschluessel, Biasschluessel) der LETZTEN Policy-Schicht: `policy_head.2` bei
    zweilagigem Kopf, sonst `policy_head.0` (wie `neural_net.policy_width_from_state`)."""
    prefix = "policy_head.2" if "policy_head.2.weight" in state else "policy_head.0"
    return f"{prefix}.weight", f"{prefix}.bias"


def widen_state(state: dict, width: int = TARGET_WIDTH) -> dict:
    """Kopie des state_dict mit der letzten Policy-Schicht in Breite `width`.

    * Breite 415 (g2-b87): aufgefuellt mit Nullzeilen ueber `train.widen_policy_head_rows` (Bestandsfunktion des
      Warmstarts).
    * Breite 451 (g3-Netze, die Zeilen stammen aus der Verbreiterung beim Warmstart): Kopie ohne Aufuellen, ABER
      nur wenn die Zell-Zeilen (Gewicht und Bias, IDs 415-450) EXAKT Null sind; ein Netz mit schon trainierten
      Zell-Zeilen waere kein Ausgangspunkt (ValueError).
    Jede andere Breite: ValueError."""
    from train import widen_policy_head_rows
    wk, bk = last_policy_layer_keys(state)
    w = state[wk]
    rows = int(w.shape[0])
    new = {k: v.detach().clone() for k, v in state.items()}
    if rows == width:
        if float(w[CELL_BASE:].abs().max()) != 0.0 or float(state[bk][CELL_BASE:].abs().max()) != 0.0:
            raise ValueError(f"Policy-Breite {rows}, aber die Zell-Zeilen {CELL_BASE}-{width - 1} sind nicht Null "
                             f"(schon trainiert?); kein Ausgangspunkt")
        return new
    if rows != CELL_BASE:
        raise ValueError(f"Policy-Breite {rows}, erwartet {CELL_BASE} (-> {width}) oder {width} mit Null-Zellzeilen")
    # Nur die Form der letzten Schicht wird gelesen: Platzhalter statt eines 451er-Modells. Nur
    # dieser Schluessel steht drin, damit `policy_head.0` beim zweilagigen Kopf unberuehrt bleibt.
    shape_proxy = {wk: torch_empty(width, int(w.shape[1])), bk: torch_empty(width)}
    widened = widen_policy_head_rows(new, shape_proxy)
    if [k for k, _, _ in widened] != [wk]:
        raise ValueError(f"unerwartete Verbreiterung: {widened}")
    return new


def build_monolith_command(data_dir, list_path, value_target_variant, out_path, workers=None):
    """Befehl (argv) fuer den Bestandsweg zum Trainings-Monolithen: Datei-Bloecke plus Zusammenfuegen,
    `tools/build_cache_incremental.py --file-list ... --merge-out ...` (Encoder 2d). Die Umgebung (Knopf,
    MOSAIC_*) erbt der Unterprozess; die Kennzeichnung der Pfadform steckt in dessen
    `window_key_for_entries` (absolute Pfade, wie der Verbraucher)."""
    cmd = [sys.executable, "-X", "utf8", "-u", str(_ROOT / "tools" / "build_cache_incremental.py"),
           "--data-dir", str(data_dir), "--encoder", "2d", "--value-target-variant", str(value_target_variant),
           "--file-list", str(list_path), "--merge-out", str(out_path)]
    if workers:
        cmd += ["--workers", str(int(workers))]
    return cmd


def ensure_monolith(cache_path, build: bool, cmd_factory, runner=None) -> dict:
    """Liegt der Monolith, nichts tun. Fehlt er: ohne `build` Abbruch (SystemExit), mit `build` den Befehl
    aus `cmd_factory()` laufen lassen (Rueckgabewert != 0 oder Datei fehlt danach = Abbruch).
    Rueckgabe {"built": bool, "seconds": float|None, "command": list|None}."""
    cache_path = Path(cache_path)
    if cache_path.exists():
        return {"built": False, "seconds": None, "command": None}
    if not build:
        raise SystemExit(f"ABBRUCH: Monolith MIT {KNOB}=1 fehlt: {cache_path.name}; mit --build-cache "
                         f"bauen lassen (oder vorab mit {KNOB}=1 und der Umgebung der Basis bauen)")
    import subprocess
    cmd = cmd_factory()
    print(f"   Monolith fehlt, Bau ueber den Bestandsweg: {' '.join(cmd[4:])}", flush=True)
    t = time.monotonic()
    rc = (runner or subprocess.call)(cmd)
    if rc != 0:
        raise SystemExit(f"ABBRUCH: Monolith-Bau endete mit {rc}")
    if not cache_path.exists():
        raise SystemExit(f"ABBRUCH: Monolith-Bau lief durch, aber {cache_path.name} fehlt "
                         f"(Fenster-Schluessel des Bauwegs weicht vom hier errechneten ab?)")
    return {"built": True, "seconds": round(time.monotonic() - t, 1), "command": cmd[4:]}


def torch_empty(*shape):
    import torch
    return torch.empty(*shape)


def build_cell_model(ckpt: dict, width: int = TARGET_WIDTH):
    """Modell in Breite `width` mit ALLEM aus dem Checkpoint (Rumpf, Koepfe, Rundenbloecke, Puffer),
    Policy-Kopf auf `width` aufgefuellt; eval-Modus, alle Parameter eingefroren.

    Die Rundenbloecke kommen ueber `round_block_forms.build_model_from_checkpoint_with_round_blocks`
    (liest `margin_round_mode` und die Blockgewichte aus dem state_dict; auch parametrische Formen).
    Rueckgabe (Modell, aufgefuelltes state_dict, Probleme). `Probleme` = Abweichungen zwischen
    `model.state_dict()` und dem aufgefuellten Zustand (fehlende/ueberzaehlige Schluessel, ungleiche
    Tensoren); leer = alles geladen, auch die Bloecke."""
    from round_block_forms import build_model_from_checkpoint_with_round_blocks
    state = widen_state(ckpt["model_state"], width)
    ck = dict(ckpt)
    ck["model_state"] = state
    model, _ = build_model_from_checkpoint_with_round_blocks(ck, num_actions=width)
    model.eval()
    for p in model.parameters():
        p.requires_grad_(False)
    return model, state, state_problems(model.state_dict(), state)


def state_problems(model_state: dict, want: dict) -> list:
    """Unterschiede `model_state` gegen `want`: fehlende und ueberzaehlige Schluessel, Form und Wert."""
    import torch
    problems = []
    missing = sorted(set(want) - set(model_state))
    extra = sorted(set(model_state) - set(want))
    if missing:
        problems.append(f"im Checkpoint, nicht im Modell: {missing[:6]}")
    if extra:
        problems.append(f"im Modell, nicht im Checkpoint: {extra[:6]}")
    for k in sorted(set(want) & set(model_state)):
        a, b = model_state[k].detach().cpu(), want[k].detach().cpu()
        if a.shape != b.shape or a.dtype != b.dtype or not torch.equal(a, b):
            problems.append(f"Tensor {k} weicht ab")
    return problems


def cell_rows_mask(masks_01, weights):
    """Zell-Zeilen aus einem Maskenblock [B, >=451] (0/1, uint8) und policy_weights [B]:
    Gewicht > 0, mindestens eine Zell-ID in der Maske, keine ID darunter. Rueckgabe bool [B]."""
    cells = masks_01[:, CELL_BASE:TARGET_WIDTH].any(dim=1)
    outside = masks_01[:, :CELL_BASE].any(dim=1)
    return (weights > 0) & cells & ~outside


def select_cell_rows(ds, chunk: int = MASK_CHUNK):
    """Zeilen des Datensatzes `ds`, die ein Zell-Ziel tragen (siehe `cell_rows_mask`), aufsteigend."""
    import torch
    from neural_net import unpack_masks_batch
    n = int(ds.policy_weights.shape[0])
    found = []
    for a in range(0, n, chunk):
        b = min(n, a + chunk)
        w = ds.policy_weights[a:b].view(-1)
        cand = torch.nonzero(w > 0).view(-1)
        if cand.numel() == 0:
            continue
        m = ds.masks[a:b][cand]
        m = unpack_masks_batch(m) if getattr(ds, "bitpacked", False) else m
        keep = cell_rows_mask(m != 0, w[cand])
        found.append(cand[keep] + a)
    return torch.cat(found) if found else torch.zeros(0, dtype=torch.long)


def holdout_file_positions(sorted_names, frac: float, seed: int = HOLDOUT_SEED) -> np.ndarray:
    """Positionen (in der SORTIERTEN Dateiliste) der gehaltenen Dateien: die ersten
    round(F * frac) der Permutation default_rng(seed).permutation(F), mindestens 1, hoechstens F - 1."""
    if list(sorted_names) != sorted(sorted_names):
        raise ValueError("holdout_file_positions erwartet die sortierte Dateiliste")
    n = len(sorted_names)
    k = min(max(1, int(round(n * float(frac)))), n - 1)
    return np.sort(np.random.default_rng(seed).permutation(n)[:k])


class PolicyInputHook:
    """Haengt einen forward_pre_hook an die letzte Schicht des Policy-Kopfs und merkt sich deren Eingabe."""

    def __init__(self, model):
        self.value = None
        self._handle = model.policy_head[-1].register_forward_pre_hook(self._grab)

    def _grab(self, _module, inputs):
        self.value = inputs[0].detach()

    def close(self):
        self._handle.remove()


def extract_cell_inputs(model, ds, rows, device, batch_size: int, label: str = ""):
    """Je Zeile die Eingabe der letzten Policy-Schicht (float32), das Zell-Ziel [36], die Zell-Maske [36]
    (bool), Runde und Gewicht. `rows`: aufsteigender LongTensor. Rumpf eingefroren, eval, no_grad."""
    import torch
    from neural_net import unpack_masks_batch, unpack_planes_batch
    m = int(rows.numel())
    hidden = int(model.policy_head[-1].in_features)
    feats = torch.empty((m, hidden), dtype=torch.float32)
    target = torch.empty((m, CELL_COUNT), dtype=torch.float32)
    mask = torch.empty((m, CELL_COUNT), dtype=torch.bool)
    hook = PolicyInputHook(model)
    t_local = time.time()
    n_b = (m + batch_size - 1) // batch_size
    try:
        with torch.no_grad():
            for bi, a in enumerate(range(0, m, batch_size)):
                idx = rows[a:a + batch_size]
                batch = ds.get_batch(idx)
                planes, states = batch[0], batch[1]
                if ds.bitpacked:
                    planes = unpack_planes_batch(planes)
                model(planes.to(device).float(), states.to(device).float())
                j = slice(a, a + idx.numel())
                feats[j] = hook.value.to("cpu", torch.float32)
                target[j] = ds.policies[idx][:, CELL_BASE:TARGET_WIDTH].float()
                mk = ds.masks[idx]
                mk = unpack_masks_batch(mk) if ds.bitpacked else mk
                mask[j] = mk[:, CELL_BASE:TARGET_WIDTH] != 0
                if (bi + 1) % 100 == 0 or bi + 1 == n_b:
                    print(f"   [{label}] Features {min(a + batch_size, m):,}/{m:,} Zeilen, "
                          f"{time.time() - t_local:.0f} s", flush=True)
    finally:
        hook.close()
    return {"feats": feats, "target": target, "mask": mask,
            "rounds": ds.rounds[rows].view(-1).long(), "weights": ds.policy_weights[rows].view(-1).float(),
            "seconds": round(time.time() - t_local, 1)}


def masked_logits(feats, weight, bias, mask):
    """Logits der 36 Zeilen, illegale Zellen auf -1e9 (wie train.py: `pred + (mask - 1) * 1e9`)."""
    return feats @ weight.t() + bias + (mask.float() - 1.0) * 1e9


def cell_loss(logits, target, weights):
    """Gewichtete mittlere Kreuzentropie der Zeilen gegen das Zell-Ziel (Softmax ueber die legalen Zellen)."""
    import torch.nn.functional as F
    per = -(target * F.log_softmax(logits, dim=1)).sum(dim=1)
    return (per * weights).sum() / weights.sum().clamp(min=1e-6)


def train_cell_epoch(weight, bias, optimizer, data, batch_size, generator):
    """Eine Epoche ueber alle Zeilen in Zufallsreihenfolge; nur `weight` und `bias` (die 36 Zeilen) haengen
    am Optimierer. Rueckgabe mittlerer Verlust (gewichtet nach Zeilen je Batch)."""
    import torch
    n = int(data["feats"].shape[0])
    perm = torch.randperm(n, generator=generator)
    total, seen = 0.0, 0
    for a in range(0, n, batch_size):
        ix = perm[a:a + batch_size]
        logits = masked_logits(data["feats"][ix], weight, bias, data["mask"][ix])
        loss = cell_loss(logits, data["target"][ix], data["weights"][ix])
        optimizer.zero_grad()
        loss.backward()
        optimizer.step()
        total += float(loss.item()) * int(ix.numel())
        seen += int(ix.numel())
    return total / max(1, seen)


def cluster_rate(hits, blocks):
    """Anteil mit Cluster-Standardfehler (Block = Partie): Verhaeltnisschaetzer, Varianz
    G/(G-1) * sum_g (h_g - p n_g)^2 / N^2. None, wenn weniger als zwei Bloecke oder keine Zeile."""
    hits = np.asarray(hits, dtype=np.float64)
    n = hits.size
    if n == 0:
        return {"n": 0, "n_blocks": 0, "rate": None, "se": None}
    _, inv = np.unique(np.asarray(blocks), return_inverse=True)
    g = int(inv.max()) + 1
    h_g = np.bincount(inv, weights=hits, minlength=g)
    n_g = np.bincount(inv, minlength=g).astype(np.float64)
    p = float(hits.sum() / n)
    se = None
    if g >= 2:
        se = float(np.sqrt(g / (g - 1) * np.sum((h_g - p * n_g) ** 2)) / n)
    return {"n": int(n), "n_blocks": g, "rate": p, "se": se}


def hit_report(logits, target, mask, rounds, blocks):
    """Treffer gegen S0 auf einer Zeilenmenge (Hold-out). `logits` [N,36] (maskiert), `target` [N,36],
    `mask` [N,36] bool, `rounds` [N], `blocks` [N] (Partie je Zeile); alles Tensoren bzw. numpy.

    Haupt-Grundmenge ("decided"): One-hot-Ziel (Maximum >= ONE_HOT_MIN) UND mindestens zwei legale
    Zellen (nur dort fragt die Engine das Netz). "single_cell": One-hot mit genau einer legalen Zelle
    (trivial, getrennt). "soft_target_rows": Zeilen ohne One-hot-Ziel (S2-Verteilung), nicht im Treffer.
    Je Gruppe (gesamt, R<runde>): n, Treffer, Rate, Standardfehler, Zufallsboden (Mittel 1/legal)."""
    import torch
    logits = torch.as_tensor(logits)
    target = torch.as_tensor(target)
    mask = torch.as_tensor(mask).bool()
    rounds = np.asarray(torch.as_tensor(rounds).cpu().numpy())
    blocks = np.asarray(blocks)
    n_legal = mask.sum(dim=1).cpu().numpy()
    one_hot = (target.max(dim=1).values >= ONE_HOT_MIN).cpu().numpy()
    pred = logits.argmax(dim=1)
    hit = (pred == target.argmax(dim=1)).cpu().numpy()
    decided = one_hot & (n_legal >= 2)
    out = {"soft_target_rows": int((~one_hot).sum()),
           "single_cell_rows": int((one_hot & (n_legal == 1)).sum()),
           "decided_rows": int(decided.sum())}

    def group(sel):
        res = cluster_rate(hit[sel], blocks[sel])
        res["hits"] = int(hit[sel].sum())
        res["random_floor"] = float(np.mean(1.0 / n_legal[sel])) if sel.any() else None
        res["mean_legal_cells"] = float(np.mean(n_legal[sel])) if sel.any() else None
        return res

    out["total"] = group(decided)
    out["per_round"] = {f"R{int(r)}": group(decided & (rounds == r)) for r in sorted(set(rounds.tolist()))}
    return out


def assemble_state(source_state: dict, widened_state: dict, weight_cells, bias_cells) -> dict:
    """Zu speichernder model_state: Kopie des AUFGEFUELLTEN Zustands, die Zeilen CELL_BASE.. der letzten
    Policy-Schicht (Gewicht und Bias) durch die trainierten Zeilen ersetzt. Alles andere ist die
    unveraenderte Kopie des Quell-Checkpoints."""
    import torch
    wk, bk = last_policy_layer_keys(widened_state)
    out = {k: v.detach().cpu().clone() for k, v in widened_state.items()}
    w = out[wk].clone()
    b = out[bk].clone()
    w[CELL_BASE:] = torch.as_tensor(weight_cells).detach().cpu().to(w.dtype)
    b[CELL_BASE:] = torch.as_tensor(bias_cells).detach().cpu().to(b.dtype)
    out[wk], out[bk] = w, b
    return out


def freeze_check(source_state: dict, saved_state: dict) -> dict:
    """Einfrier-Pruefung vor dem Speichern: alle Tensoren von `saved_state` ausser den Zeilen 415-450
    der letzten Policy-Schicht sind `torch.equal` zum Quell-Checkpoint (Zeilen 0-414 der Schicht gegen das
    Original). Rueckgabe-Dict mit `ok`, `problems`, Zaehlern."""
    import torch
    wk, bk = last_policy_layer_keys(saved_state)
    problems = []
    if set(source_state) != set(saved_state):
        problems.append(f"Schluesselmenge verschieden: nur Quelle {sorted(set(source_state) - set(saved_state))[:5]}, "
                        f"nur gespeichert {sorted(set(saved_state) - set(source_state))[:5]}")
    n_equal = n_checked = 0
    for k in sorted(set(source_state) & set(saved_state)):
        a, b = source_state[k].detach().cpu(), saved_state[k].detach().cpu()
        n_checked += 1
        if k in (wk, bk):
            if b.shape[0] != TARGET_WIDTH or a.shape[0] not in (CELL_BASE, TARGET_WIDTH) or a.shape[1:] != b.shape[1:]:
                problems.append(f"{k}: Form {tuple(a.shape)} -> {tuple(b.shape)}, erwartet {CELL_BASE} oder "
                                f"{TARGET_WIDTH} -> {TARGET_WIDTH}")
            elif a.dtype != b.dtype or not torch.equal(a[:CELL_BASE], b[:CELL_BASE]):
                problems.append(f"{k}: Zeilen 0-{CELL_BASE - 1} weichen vom Original ab")
            else:
                n_equal += 1
        elif a.shape != b.shape or a.dtype != b.dtype or not torch.equal(a, b):
            problems.append(f"{k} weicht vom Original ab")
        else:
            n_equal += 1
    return {"ok": not problems, "problems": problems, "n_tensors_checked": n_checked,
            "n_tensors_equal": n_equal,
            "rule": f"alle Tensoren torch.equal zum Quell-Checkpoint; letzte Policy-Schicht ({wk}, {bk}) "
                    f"nur in den Zeilen 0-{CELL_BASE - 1} gegen das Original, Zeilen {CELL_BASE}-{TARGET_WIDTH - 1} frei"}


def base_manifest_version(ckpt: dict) -> str | None:
    """Version des Basis-Trainings (fuer das Manifest) aus `round_block_posttrain.base_checkpoint`, z.B.
    models/alphazero_g2-b25s1_p_ep2.pth -> g2-b25s1_p. None, wenn das Feld fehlt."""
    rb = ckpt.get("round_block_posttrain") or {}
    base = rb.get("base_checkpoint")
    if not base:
        return None
    return re.sub(r"^alphazero_|_(ep\d+|best|brierbest)$", "", Path(str(base)).stem)


def game_blocks(ds, rows) -> tuple[np.ndarray, str]:
    """Partieindex je Zeile aus `rows` und seine Herkunft: `reconstruct_game_index` ueber den ganzen
    Datensatz (Naeherung aus der Zeilenreihenfolge), sonst (kein margin_eff_final) Fehler an den Aufrufer."""
    from margin_dist import reconstruct_game_index
    if getattr(ds, "margin_eff_final", None) is None:
        raise ValueError("Datensatz ohne margin_eff_final: kein Partieindex")
    gi = reconstruct_game_index(ds.rounds, ds.margin_eff_final)
    return gi[rows].numpy(), "margin_dist.reconstruct_game_index (Naeherung aus der Zeilenreihenfolge)"


def file_blocks(file_starts, rows) -> np.ndarray:
    """Dateiposition je Zeile aus den Startzeilen der Dateien (aufsteigend)."""
    return np.searchsorted(np.asarray(file_starts), np.asarray(rows), side="right") - 1


# ---------------------------------------------------------------------------
# Hauptlauf
# ---------------------------------------------------------------------------

def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--checkpoint", required=True, help="g2-b87sN (Breite 415) oder g3-b01sN (Breite 451, Zell-Zeilen Null), jeweils mit Rundenbloecken")
    ap.add_argument("--recipe", default="models/entity_g2_b25.recipe.json")
    ap.add_argument("--recipe-class", default="base")
    ap.add_argument("--train-manifest", default=None,
                    help="Default: Manifest des Basis-Trainings aus round_block_posttrain.base_checkpoint")
    ap.add_argument("--train-list", required=True, help="Trainingsliste (g2: data/window_entity_g2_train.txt)")
    ap.add_argument("--train-cache-file", default=None,
                    help="Monolith der Trainingsliste MIT MOSAIC_TILING_CELL_POLICY=1; Default "
                         "data/.cache_<Fenster-Schluessel>.h5 (wird NICHT gebaut)")
    ap.add_argument("--build-cache", action="store_true",
                    help="fehlt der Monolith MIT Knopf, ihn ueber tools/build_cache_incremental.py bauen "
                         "(Datei-Bloecke plus Zusammenfuegen) statt abzubrechen")
    ap.add_argument("--build-workers", type=int, default=None, help="--workers des Cache-Baus")
    ap.add_argument("--val-list", default=None,
                    help="optional: eigene Val-Liste (Cache MIT Knopf muss liegen); Default: Hold-out aus "
                         "der Trainingsliste (Begruendung im Modul-Docstring)")
    ap.add_argument("--holdout-frac", type=float, default=0.1)
    ap.add_argument("--epochs", type=int, default=2)
    ap.add_argument("--lr", type=float, default=1e-3,
                    help="Adam ohne weight decay, konstant; ANNAHME (nicht gemessen): die Zeilen starten bei "
                         "Null, die Rezept-LR der Basis (5e-05) ist fuer frische Zeilen zu klein")
    ap.add_argument("--batch-size", type=int, default=None, help="Default config.BATCH_SIZE")
    ap.add_argument("--feature-batch", type=int, default=4096)
    ap.add_argument("--seed", type=int, default=0, help="nur Batch-Reihenfolge (Init ist Null)")
    ap.add_argument("--device", default=None, choices=["cuda", "cpu"])
    ap.add_argument("--threads", type=int, default=None)
    ap.add_argument("--out", required=True)
    ap.add_argument("--save-checkpoint", default=None)
    ap.add_argument("--save-version", default=None)
    args = ap.parse_args()
    if args.save_checkpoint and not args.save_version:
        raise SystemExit("ABBRUCH: --save-checkpoint braucht --save-version")
    if args.epochs < 1:
        raise SystemExit("ABBRUCH: --epochs >= 1")
    if args.save_checkpoint and Path(args.save_checkpoint).exists():
        raise SystemExit(f"ABBRUCH: Zieldatei liegt schon, nicht ueberschreiben: {args.save_checkpoint}")

    t0, c0 = time.monotonic(), time.process_time()
    print(f"== tiling_cell_rows_train ({PREREG}) Start {datetime.now():%Y-%m-%d %H:%M:%S}", flush=True)
    import torch
    ckpt = torch.load(args.checkpoint, map_location="cpu", weights_only=False)
    base_version = base_manifest_version(ckpt)
    if args.train_manifest:
        man_path = Path(args.train_manifest)
    else:
        if base_version is None:
            raise SystemExit("ABBRUCH: kein round_block_posttrain.base_checkpoint im Checkpoint; "
                             "--train-manifest angeben")
        from round_block_probe import find_train_manifest
        man_path = find_train_manifest(base_version)
    # Umgebung VOR jedem Projekt-Import (neural_net liest MOSAIC_* beim Import), dann der Knopf.
    from checkpoint_val_eval import file_row_ranges, rel, resolve_env_and_recipe
    env_report, _, _, manifest = resolve_env_and_recipe(
        SimpleNamespace(train_manifest=str(man_path), margin_fields=True))
    have = os.environ.get(KNOB)
    if have not in (None, "1"):
        raise SystemExit(f"ABBRUCH: {KNOB}={have!r} in der Umgebung; das Werkzeug braucht 1 (oder nicht gesetzt)")
    os.environ[KNOB] = "1"
    from round_block_probe import _files_in_data, recipe_settings
    st = recipe_settings(args.recipe, args.recipe_class, manifest)

    import corpus_dataset
    from config import BATCH_SIZE, DATA_DIR
    from runtime_block import laufzeit_block  # konvention-ok: Helfer mit festem Namen
    from neural_net import policy_width_from_state

    if args.threads:
        torch.set_num_threads(args.threads)
    device = torch.device(args.device or ("cuda" if torch.cuda.is_available() else "cpu"))
    batch_size = int(args.batch_size or BATCH_SIZE)
    src_state = ckpt["model_state"]
    width_in = policy_width_from_state(src_state)
    if width_in not in (CELL_BASE, TARGET_WIDTH):
        raise SystemExit(f"ABBRUCH: Policy-Breite des Checkpoints {width_in}, erwartet {CELL_BASE} (g2) oder "
                         f"{TARGET_WIDTH} mit Null-Zellzeilen (g3)")
    print(f"   Checkpoint {rel(args.checkpoint)}, Basis-Manifest {rel(man_path)}, Geraet {device.type}, "
          f"Threads {torch.get_num_threads()}, lr {args.lr}, Batch {batch_size}, Seed {args.seed}, "
          f"{KNOB}=1", flush=True)

    model, widened_state, problems = build_cell_model(ckpt)
    if problems:
        raise SystemExit("ABBRUCH: das 451er-Modell traegt den Checkpoint nicht vollstaendig:\n   "
                         + "\n   ".join(problems))
    model.to(device)
    model_state_before = {k: v.detach().cpu().clone() for k, v in model.state_dict().items()}
    has_blocks = "margin_round_mode" in src_state
    print(f"   Modell Breite {TARGET_WIDTH} gebaut, {len(model_state_before)} Tensoren geladen, "
          f"Rundenbloecke {'mitgeladen' if has_blocks else 'FEHLEN im Checkpoint'}", flush=True)

    # ---- Daten ----
    t_data = time.monotonic()
    train_files = _files_in_data(args.train_list, DATA_DIR)
    ds_kwargs = dict(value_target_variant=st["value_target_variant"], encoder="2d", conjunction_head=False,
                     moon_target_source=st["moon_target_source"])
    wk = corpus_dataset.window_cache_key(str(DATA_DIR), train_files, **ds_kwargs)
    cache_path = Path(args.train_cache_file) if args.train_cache_file else Path(DATA_DIR) / f".cache_{wk.key}.h5"
    build_info = ensure_monolith(
        cache_path, args.build_cache,
        lambda: build_monolith_command(DATA_DIR, args.train_list, st["value_target_variant"], cache_path,
                                       args.build_workers))
    ds = corpus_dataset.MosaicDataset(str(DATA_DIR), files=train_files, cache_file=str(cache_path), **ds_kwargs)
    n_rows = len(ds)
    rows_all = select_cell_rows(ds)
    print(f"   Trainings-Monolith {n_rows:,} Zeilen, Zell-Zeilen {rows_all.numel():,}", flush=True)
    if rows_all.numel() == 0:
        raise SystemExit("ABBRUCH: keine Zell-Zeilen im Monolithen (Knopf im Cache nicht aktiv, oder keine "
                         "S0-Platzierungen in diesen Records)")
    try:
        blocks_all, block_src = game_blocks(ds, rows_all)
    except ValueError:
        blocks_all, block_src = None, None

    holdout_info = {}
    if args.val_list:
        val_files = _files_in_data(args.val_list, DATA_DIR)
        overlap = set(map(os.path.basename, val_files)) & set(map(os.path.basename, train_files))
        if overlap:
            raise SystemExit(f"ABBRUCH: {len(overlap)} Dateien in Trainings- UND Val-Liste")
        wkv = corpus_dataset.window_cache_key(str(DATA_DIR), val_files, **ds_kwargs)
        vcache = Path(DATA_DIR) / f".cache_{wkv.key}.h5"
        if not vcache.exists():
            raise SystemExit(f"ABBRUCH: Val-Cache MIT {KNOB}=1 fehlt: {rel(vcache)}")
        dsv = corpus_dataset.MosaicDataset(str(DATA_DIR), files=val_files, cache_file=str(vcache), **ds_kwargs)
        rows_val_ds = select_cell_rows(dsv)
        if rows_val_ds.numel() == 0:
            raise SystemExit(f"ABBRUCH: {args.val_list} traegt keine S0-Platzierungszeilen (Records ohne "
                             f"tiling_choice?)")
        try:
            blocks_val, _ = game_blocks(dsv, rows_val_ds)
        except ValueError:
            blocks_val = None
        train_sel_rows = rows_all
        holdout_info = {"mode": "val_list", "val_list": args.val_list, "val_files": len(val_files),
                        "val_cell_rows": int(rows_val_ds.numel())}
    else:
        dsv = None
        ranges, align = file_row_ranges(train_files, ds, {"value_target_variant": st["value_target_variant"],
                                                             "encoder": "2d"}, DATA_DIR)
        names = [n for n, _, _ in ranges]
        sorted_names = sorted(names)
        pos_of = {n: i for i, n in enumerate(sorted_names)}
        held = set(holdout_file_positions(sorted_names, args.holdout_frac).tolist())
        starts = np.array([a for _, a, _ in ranges], dtype=np.int64)
        file_of_row = file_blocks(starts, rows_all.numpy())
        is_held = np.array([pos_of[names[f]] in held for f in file_of_row], dtype=bool)
        rows_val_ds = rows_all[torch.as_tensor(is_held)]
        train_sel_rows = rows_all[torch.as_tensor(~is_held)]
        blocks_val = None if blocks_all is None else blocks_all[is_held]
        if blocks_val is None:
            blocks_val, block_src = file_of_row[is_held], "Datei (kein margin_eff_final)"
        holdout_info = {"mode": "holdout_from_train_list", "holdout_frac": args.holdout_frac,
                        "holdout_seed": HOLDOUT_SEED, "files_total": len(names), "files_held_out": len(held),
                        "files_held_out_names": sorted(sorted_names[p] for p in held),
                        "train_cell_rows": int(train_sel_rows.numel()), "val_cell_rows": int(rows_val_ds.numel()),
                        "file_alignment": align}
        if rows_val_ds.numel() == 0 or train_sel_rows.numel() == 0:
            raise SystemExit("ABBRUCH: Hold-out oder Training ohne Zell-Zeilen")

    tr = extract_cell_inputs(model, ds, train_sel_rows, device, args.feature_batch, "train")
    va = extract_cell_inputs(model, ds if dsv is None else dsv, rows_val_ds, device, args.feature_batch, "val")
    data_s = time.monotonic() - t_data
    print(f"   Zell-Zeilen Training {tr['feats'].shape[0]:,}, Hold-out {va['feats'].shape[0]:,}; "
          f"Datenaufbau {data_s:.0f} s", flush=True)
    if blocks_val is None:
        raise SystemExit("ABBRUCH: kein Partie-/Dateiindex fuer den Hold-out")

    # ---- Training der 36 Zeilen ----
    wk_key, bk_key = last_policy_layer_keys(widened_state)
    weight = torch.nn.Parameter(widened_state[wk_key][CELL_BASE:].clone().to(torch.float32))
    bias = torch.nn.Parameter(widened_state[bk_key][CELL_BASE:].clone().to(torch.float32))
    if float(weight.abs().max()) != 0.0 or float(bias.abs().max()) != 0.0:
        raise SystemExit("ABBRUCH: aufgefuellte Zell-Zeilen sind nicht Null")
    optimizer = torch.optim.Adam([weight, bias], lr=args.lr)
    gen = torch.Generator().manual_seed(int(args.seed))
    history, best = [], None
    for epoch in range(1, args.epochs + 1):
        t_ep = time.monotonic()
        train_loss = train_cell_epoch(weight, bias, optimizer, tr, batch_size, gen)
        with torch.no_grad():
            lg = masked_logits(va["feats"], weight, bias, va["mask"])
            val_loss = float(cell_loss(lg, va["target"], va["weights"]).item())
            rep = hit_report(lg, va["target"], va["mask"], va["rounds"], blocks_val)
        entry = {"epoch": epoch, "train_loss": train_loss, "holdout_loss": val_loss, "hits": rep,
                 "seconds": round(time.monotonic() - t_ep, 1)}
        history.append(entry)
        rate = rep["total"]["rate"]
        if rate is None:
            raise SystemExit("ABBRUCH: keine entschiedenen S0-Schritte (One-hot-Ziel, >= 2 legale Zellen) "
                             "im Hold-out; Trefferquote ohne Grundmenge")
        print(f"== Epoche {epoch}/{args.epochs}: Verlust Training {train_loss:.4f}, Hold-out {val_loss:.4f}, "
              f"Treffer {rate:.4f} +- {rep['total']['se'] if rep['total']['se'] is not None else float('nan'):.4f} "
              f"(n {rep['total']['n']:,}, Boden {rep['total']['random_floor']:.4f}); je Runde "
              + " ".join(f"{r}: {v['rate']:.3f}" for r, v in rep["per_round"].items() if v["rate"] is not None)
              + f" | {entry['seconds']:.0f} s", flush=True)
        if best is None or (rate is not None and rate > best["rate"]):
            best = {"epoch": epoch, "rate": rate, "weight": weight.detach().clone(), "bias": bias.detach().clone(),
                    "hits": rep}

    # ---- Einfrier-Pruefung (vor dem Speichern) ----
    model_state_after = {k: v.detach().cpu() for k, v in model.state_dict().items()}
    model_unchanged = not state_problems(model_state_after, model_state_before)
    saved_state = assemble_state(src_state, widened_state, best["weight"], best["bias"])
    fc = freeze_check(src_state, saved_state)
    fc["model_state_unchanged_during_run"] = model_unchanged
    fc["ok"] = bool(fc["ok"] and model_unchanged)
    print(f"   Einfrier-Pruefung: {'OK' if fc['ok'] else 'FEHLER'} ({fc['n_tensors_equal']}/"
          f"{fc['n_tensors_checked']} Tensoren gleich, Modell waehrend des Laufs unveraendert: {model_unchanged})",
          flush=True)
    if not fc["ok"]:
        raise SystemExit("ABBRUCH: Einfrier-Pruefung fehlgeschlagen, nichts gespeichert:\n   "
                         + "\n   ".join(fc["problems"]))

    if args.save_checkpoint:
        out_ck = {k: v for k, v in ckpt.items() if k not in ("model_state",) + SCRATCH_TAGS}
        out_ck["model_state"] = saved_state
        out_ck["version"] = args.save_version
        out_ck["is_epoch_snapshot"] = False
        out_ck["timestamp"] = datetime.now().isoformat(timespec="seconds")
        out_ck["num_actions"] = TARGET_WIDTH
        out_ck["tiling_cell_rows"] = {
            "source_checkpoint": rel(args.checkpoint), "epoch": best["epoch"], "epochs": int(args.epochs),
            "hit_rate_holdout": best["rate"], "hit_se": best["hits"]["total"]["se"],
            "hit_n": best["hits"]["total"]["n"], "lr": args.lr, "seed": int(args.seed),
            "trained_rows": f"Zeilen {CELL_BASE}-{TARGET_WIDTH - 1} der letzten Policy-Schicht ({wk_key}, {bk_key})",
            "holdout": holdout_info.get("mode"), "tool": "tools/probes/tiling_cell_rows_train.py"}
        path = Path(args.save_checkpoint)
        path.parent.mkdir(parents=True, exist_ok=True)
        tmp = Path(str(path) + ".tmp")
        torch.save(out_ck, tmp)
        tmp.replace(path)
        print(f"   Checkpoint gespeichert: {path}", flush=True)

    wall = time.monotonic() - t0
    out = {
        "tool": "tools/probes/tiling_cell_rows_train.py", "prereg": PREREG,
        "created": datetime.now().isoformat(timespec="seconds"),
        "checkpoint": rel(args.checkpoint), "train_manifest": rel(man_path),
        "train_cache": {"file": rel(cache_path), "window_key": wk.key, "window_key_full": wk.key_full,
                        "n_files": len(wk.files), **build_info}, "recipe": {"path": args.recipe, "class": args.recipe_class, **st},
        "seed": int(args.seed), "epochs": int(args.epochs), "lr": args.lr, "batch_size": batch_size,
        "device": device.type, "knob": {KNOB: "1"}, "env": env_report,
        "saved_checkpoint": args.save_checkpoint, "round_blocks_loaded": has_blocks,
        "holdout": holdout_info, "best_epoch": best["epoch"],
        "n": {"train_rows_total": n_rows, "cell_rows_total": int(rows_all.numel()),
              "train_cell_rows": int(tr["feats"].shape[0]), "holdout_cell_rows": int(va["feats"].shape[0]),
              "holdout_decided_rows": best["hits"]["decided_rows"],
              "holdout_single_cell_rows": best["hits"]["single_cell_rows"],
              "holdout_soft_target_rows": best["hits"]["soft_target_rows"]},
        "grundmenge": "S0-Platzierungsschritte (Zell-Zeilen mit One-hot-Ziel) im Hold-out, mit mindestens "
                      "zwei legalen Zellen (nur dort fragt die Engine das Netz, self_play.rs:3123); je Runde "
                      "und gesamt",
        "einheit": {"treffer": "Anteil der Platzierungsschritte, bei denen argmax ueber die legalen Zell-IDs "
                               "gleich der S0-Zelle ist; ein Schritt = eine Zeile",
                    "se": f"Cluster-Standardfehler, Block = Partie ({block_src}), Verhaeltnisschaetzer",
                    "random_floor": "Mittel von 1/Anzahl legaler Zellen ueber dieselben Zeilen",
                    "loss": "mittlere Kreuzentropie in nats je Zeile, Softmax ueber die legalen Zell-IDs"},
        "hinweise": ["Epochenwahl und Bericht liegen auf derselben Hold-out-Menge (leicht optimistisch)",
                     "Null-Policy-Treffer nicht berichtet: Gleichstand = erste legale Platzierung in der "
                     "Reihenfolge von generate_tiling_actions (self_play.rs:3079), im Datensatz nicht abgelegt",
                     "Rumpf und Hold-out-Dateien: b87/b25 haben diese Dateien im Training gesehen, die Zell-Zeilen nie"],
        "history": history, "result_best_epoch": best["hits"],
        "freeze_check": fc,
        "laufzeit": {**laufzeit_block(t0, cpu_start=c0, threads=torch.get_num_threads(), n_games=None),  # konvention-ok
                     "s_je_partie_hinweis": "null: das Werkzeug spielt keine Partien; Einheit waere Zell-Zeile",
                     "daten_und_features_s": round(data_s, 1)},
    }
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    tmp = Path(str(args.out) + ".tmp")
    tmp.write_text(json.dumps(out, indent=1, ensure_ascii=False, default=float) + "\n", encoding="utf-8")
    tmp.replace(args.out)
    print(f"Artefakt: {args.out} ({wall:.0f} s)", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
