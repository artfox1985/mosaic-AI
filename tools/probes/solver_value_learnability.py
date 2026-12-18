# -*- coding: utf-8 -*-
"""Schritt A (evaluations/PREREG_entity_net_tiling.md par.4i-h-8): Lernbarkeit der 92 Loeser-Werte.

Rein ueberwachter Test, ohne Basisnetz, ohne Wirkungsverlust, ohne Arena: trifft IRGENDEIN Netz die 92 Werte
(`neural_net.SOLVER_INPUT_INDICES`: `estimated_score` je Spieler, 90 Werte der Tiling-Projektion) aus dem
loeserfreien Eingang (die uebrigen 828 Flach-Spalten, bei der Zellform dazu die Planes)?

DATEN (gelesen am 2026-12-18, Fundstellen im Artefakt-Feld `daten`):
  * Training: `data/.cache_g3_52k_chip1.h5` (9.820.780 Zeilen, Flachbreite 920, `states` fp16, `planes_packed`
    uint8 [419], `rounds` int8). Die Datensaetze sind in Zeilenbloecken von 38.363 Zeilen komprimiert, die
    Spalten in Vierergruppen (Chunk (38363, 4)): wahlfreier Zeilenzugriff waere sehr teuer. Darum liest die
    Sonde ganze Zeilenbloecke, mischt die Reihenfolge der Bloecke je Epoche und mischt die Zeilen innerhalb
    eines Pools aus mehreren Bloecken (ein Pool = `--pool-blocks` Bloecke).
  * Validierung: `data/.cache_e2ee562e0f4b.h5` (197.992 Zeilen, 100 Dateien, Breite 920). Das ist der
    Val-Split des g3-Rezepts: `train.py` zieht ihn dateiweise (val_frac 0,0192, `MOSAIC_VAL_POOL`-Regex,
    `random.Random(20260707)`), das Fenster `data/window_entity_g3_52k.txt` hat 5.200 Dateien = 5.100 Training
    + 100 Val. Die Val-Zeilen sind damit nach SPIEL getrennt von den Trainingszeilen.

ZIELE UND SEITEN: Spalte 0/1 der 92 = `estimated_score` Spieler am Zug / Gegner (`features.rs`
`solver_value_indices`-Test: erst der Spieler am Zug), Spalten 2-46 = Projektion Seite am Zug (36 Zellen "neu
gefuellt", 9 Slots "vollendet"), 47-91 = Gegnerseite (`features.rs` `tiling_projection_from_state`).

MODELLE: `tiling_module.TilingModule` (MLP, D3 Stufe 1) und `CellTilingModule` (`cells=1`), direkt auf die Ziele
trainiert: BCE-mit-Logits auf die 90 Projektionswerte plus `w_mse` mal MSE auf die 2 `estimated_score`.
Beim MLP werden die 90 Ausgaben als LOGITS gelesen (im Gesamtnetz sind sie rohe Werte; hier ist es ein
eigener Lernversuch), bei der Zellform sind es die Logits `forward_parts`.

MODI:
  overfit  `--rows N` Trainingszeilen (gleichmaessig ueber den Cache gestreut), Training UND Auswertung auf
           denselben Zeilen, bis `exact_own_projection` >= 0,99 oder `--max-epochs`.
  curve    Lernkurve ueber volle Epochen des Trainingsteils; Auswertung auf den Val-Zeilen nach jeder Epoche;
           Halt, wenn `exact_own_projection` `--patience` Epochen nicht steigt, hoechstens `--max-epochs`.

Aufruf (Beispiele):
  python -X utf8 -u tools/probes/solver_value_learnability.py --mode overfit --rows 1000 --model mlp
  python -X utf8 -u tools/probes/solver_value_learnability.py --mode curve --model cells --max-epochs 10
"""
from __future__ import annotations

import argparse
import json
import math
import queue
import random
import sys
import threading
import time
from pathlib import Path

import numpy as np
import torch
import torch.nn.functional as F

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO))  # corpus_io (von neural_net importiert) liegt im Repo-Wurzelordner
sys.path.insert(0, str(REPO / "tools"))

import neural_net  # noqa: E402
import tiling_module as tm  # noqa: E402
from runtime_block import laufzeit_block  # noqa: E402

TRAIN_CACHE = "data/.cache_g3_52k_chip1.h5"
VAL_CACHE = "data/.cache_e2ee562e0f4b.h5"
N_EST = 2                       # estimated_score Seite am Zug / Gegner
N_PROJ = tm.N_SOLVER - N_EST    # 90
N_OWN = tm.PROJ_PER_PLAYER      # 45 Werte je Seite
PROGRESS_EVERY_S = 30.0

# Stufe (c), F2 (par.4i-h-8): Reihen-Information auf den Zell-Token. Musterreihe r speist Brettzeile r
# (`round_end.rs:689-691` und `validate_tiling_action` Zeilen 164-165: Slot-Reihe r/2, Teilreihe r%2; mit
# `_cell_positions` Brettzeile sr*2 + si//2 = r). Flachspalten je Reihe: Fuellstand/Kapazitaet, dann Farbe 5-fach
# (`neural_net.py` Abschnitt 5 "Musterreihen"); Spielerblock 52 Werte ab Spalte 88 (am Zug) bzw. 140 (Gegner),
# Reihen ab +3. Planes-Kanaele je Spieler (`_board_channels`): 0 Slot da, 1-6 gefuellt, 7-11 geforderte Farbe,
# 12-14 Typ NORMAL/WILD/SPECIAL, 15 gesperrt; am Zug 0-15, Gegner 16-31.
ROW_INFO = False
ROW_INFO_CHANNELS = 16                      # je Spieler 8: Fuellstand, voll, Farbe 5, Farbe passt auf offenes Feld
PATTERN_ROW_BASE = (88 + 3, 140 + 3)        # erste Reihenspalte im vollen Vektor, Spieler am Zug / Gegner
BOARD_CHANNEL_BASE = (0, 16)


def row_info_planes(full: torch.Tensor, planes: torch.Tensor) -> torch.Tensor:
    """[B,16,6,6] aus dem vollen Flachvektor [B,W] und den Planes [B,C,6,6] (Kanaele 0-31 roh, 0/1).
    "Farbe passt" = `dome.rs::accepts` (Slot da, nicht gefuellt, nicht gesperrt, WILD oder NORMAL mit geforderter
    Farbe gleich der Reihenfarbe); NICHT geprueft sind Vollstaendigkeit der Reihe und die Reihenfolge-Sperre."""
    b = full.shape[0]
    out = []
    for pl in (0, 1):
        cols = PATTERN_ROW_BASE[pl] + torch.arange(6, device=full.device) * 6
        fill = full[:, cols]                                                     # [B,6]
        color = torch.stack([full[:, cols + 1 + k] for k in range(5)], dim=1)    # [B,5,6]
        bc = BOARD_CHANNEL_BASE[pl]
        pb = planes[:, bc:bc + 16]
        open_cell = pb[:, 0] * (1.0 - pb[:, 1:7].sum(dim=1).clamp(max=1.0)) * (1.0 - pb[:, 15])   # [B,6,6]
        normal_match = (pb[:, 7:12] * color.unsqueeze(-1)).sum(dim=1) * pb[:, 12]                 # [B,6,6]
        has_color = color.sum(dim=1).clamp(max=1.0).unsqueeze(-1)                                 # [B,6,1]
        fits = open_cell * (normal_match + pb[:, 13] * has_color).clamp(max=1.0)
        row_map = lambda v: v.unsqueeze(-1).expand(b, 6, 6)                      # Reihenwert auf alle Zellen der Zeile
        out.append(row_map(fill))
        out.append(row_map((fill >= 0.999).float()))
        out.extend(row_map(color[:, k]) for k in range(5))
        out.append(fits)
    return torch.stack(out, dim=1)

# Schwellen aus par.4i-h-8 "Schritt A: Schwellen und Bauform, festgelegt VOR dem Lauf".
THRESHOLDS = {"exact_own_projection_min": 0.90, "projection_bce_max": 0.02, "r2_estimated_score_min": 0.98,
              "not_learnable_exact_below": 0.50, "overfit_exact_min": 0.99}


# --------------------------------------------------------------------------------------------------
# Kennzahlen (reine Funktionen auf CPU-Tensoren)
# --------------------------------------------------------------------------------------------------
def exact_projection(logits: torch.Tensor, target: torch.Tensor, side: str = "own") -> float:
    """Anteil Zeilen, in denen ALLE 45 Werte der Seite nach Schwelle 0,5 stimmen (Logit > 0 = p > 0,5).
    `logits`/`target`: [N, 90] (Reihenfolge der 92 ohne die zwei estimated_score)."""
    sl = slice(0, N_OWN) if side == "own" else slice(N_OWN, N_PROJ)
    if logits.shape[0] == 0:
        return float("nan")
    hit = ((logits[:, sl] > 0) == (target[:, sl] > 0.5)).all(dim=1)
    return float(hit.float().mean())


def zero_baseline_exact(target: torch.Tensor, side: str = "own") -> float:
    """Anteil Zeilen, in denen die Seite nur Nullen traegt (= exakter Anteil der Vorhersage 'alles 0')."""
    sl = slice(0, N_OWN) if side == "own" else slice(N_OWN, N_PROJ)
    if target.shape[0] == 0:
        return float("nan")
    return float((target[:, sl] < 0.5).all(dim=1).float().mean())


def projection_bce(logits: torch.Tensor, target: torch.Tensor) -> float:
    """Mittlere BCE ueber alle Zeilen und alle uebergebenen Spalten (Einheit nats je Wert)."""
    return float(F.binary_cross_entropy_with_logits(logits.double(), target.double()))


def marginal_bce(target: torch.Tensor) -> float:
    """BCE der konstanten Vorhersage 'Spaltenmittel dieser Zeilen' (Bezug 'konstant', nicht das Trainingsmittel)."""
    p = target.double().mean(dim=0).clamp(1e-6, 1 - 1e-6)
    t = target.double()
    return float(-(t * p.log() + (1 - t) * (1 - p).log()).mean())


def r2_score(pred: torch.Tensor, target: torch.Tensor) -> float:
    """1 - SS_res / SS_tot (eine Spalte)."""
    pred, target = pred.double(), target.double()
    ss_tot = float(((target - target.mean()) ** 2).sum())
    if ss_tot <= 0.0:
        return float("nan")
    return 1.0 - float(((target - pred) ** 2).sum()) / ss_tot


def summarize(est: torch.Tensor, logits: torch.Tensor, y: torch.Tensor) -> dict:
    """Alle Kennzahlen einer Zeilenmenge. `est` [N,2], `logits` [N,90], `y` [N,92] (Orakel)."""
    tp = y[:, N_EST:]
    return {
        "n_rows": int(y.shape[0]),
        "exact_own_projection": exact_projection(logits, tp, "own"),
        "exact_opp_projection": exact_projection(logits, tp, "opp"),
        "exact_own_zero_baseline": zero_baseline_exact(tp, "own"),
        "projection_bce": projection_bce(logits, tp) if y.shape[0] else float("nan"),
        "projection_bce_own": projection_bce(logits[:, :N_OWN], tp[:, :N_OWN]) if y.shape[0] else float("nan"),
        "projection_bce_marginal": marginal_bce(tp) if y.shape[0] else float("nan"),
        "r2_est_own": r2_score(est[:, 0], y[:, 0]),
        "r2_est_opp": r2_score(est[:, 1], y[:, 1]),
    }


def summarize_by_round(est, logits, y, rounds) -> dict:
    """`summarize` je Runde 1..5 (aus dem Cache-Feld `rounds`); leere Runden entfallen."""
    out = {}
    for r in range(1, 6):
        m = rounds == r
        if int(m.sum()) > 0:
            out[str(r)] = summarize(est[m], logits[m], y[m])
    return out


def thresholds_met(m: dict) -> dict:
    t = THRESHOLDS
    return {"exact_own_projection": m["exact_own_projection"] >= t["exact_own_projection_min"],
            "projection_bce": m["projection_bce"] <= t["projection_bce_max"],
            "r2_estimated_score": min(m["r2_est_own"], m["r2_est_opp"]) >= t["r2_estimated_score_min"]}


def classify(m: dict) -> str:
    """Einordnung nach den vorregistrierten Schwellen (par.4i-h-8), auf der Val-Kennzahl am Ende der Kurve."""
    if all(thresholds_met(m).values()):
        return "lernbar"
    if m["exact_own_projection"] < THRESHOLDS["not_learnable_exact_below"]:
        return "in dieser Bauform nicht lernbar"
    return "unentschieden (Stufe c entscheidet)"


# --------------------------------------------------------------------------------------------------
# Zeilenspeicher und Lesen aus dem Cache
# --------------------------------------------------------------------------------------------------
class RowStore:
    """Zeilen im RAM: Flachvektor fp16 [n, W], Planes gepackt uint8 [n, 419] (oder None), Runde int8 [n]."""

    def __init__(self, flat: torch.Tensor, planes, rounds: torch.Tensor):
        self.flat, self.planes, self.rounds = flat, planes, rounds
        width = int(flat.shape[1])
        free = tm.free_indices(width)
        self._free = torch.tensor(free, dtype=torch.long)
        self._solver = torch.tensor(tm.SOLVER_INDICES, dtype=torch.long)

    def __len__(self):
        return int(self.flat.shape[0])

    @property
    def free_width(self) -> int:
        return int(self._free.numel())

    def batch(self, idx: torch.Tensor, device, need_planes: bool):
        """(x_free [B,828] float, planes [B,79,6,6] skaliert oder None, y [B,92] float) auf `device`."""
        f = self.flat[idx].to(device).float()
        x_free = f.index_select(1, self._free.to(device))
        y = f.index_select(1, self._solver.to(device))
        planes = None
        if need_planes:
            if self.planes is None:
                raise ValueError("RowStore ohne Planes, Modell braucht sie")
            p = neural_net.unpack_planes_batch(self.planes[idx]).to(device).float()
            p[:, neural_net.SPECIAL_YIELD_CHANNEL] /= neural_net.SPECIAL_YIELD_SCALE_V1
            p[:, neural_net.SPECIAL_UNLOCK_DISTANCE_CHANNEL] /= neural_net.SPECIAL_UNLOCK_DISTANCE_SCALE_V1
            if ROW_INFO:
                p = torch.cat([p, row_info_planes(f, p)], dim=1)
            planes = p
        return x_free, planes, y


def concat_stores(stores) -> RowStore:
    planes = None if stores[0].planes is None else torch.cat([s.planes for s in stores])
    return RowStore(torch.cat([s.flat for s in stores]), planes, torch.cat([s.rounds for s in stores]))


def read_range(hf, start: int, stop: int, with_planes: bool) -> RowStore:
    flat = torch.from_numpy(np.ascontiguousarray(hf["states"][start:stop]))
    planes = torch.from_numpy(np.ascontiguousarray(hf["planes_packed"][start:stop])) if with_planes else None
    rounds = torch.from_numpy(np.ascontiguousarray(hf["rounds"][start:stop]))
    return RowStore(flat, planes, rounds)


def spread_segments(n_total: int, n_rows: int, seg_len: int) -> list:
    """`n_rows` Zeilen als Segmente zu je `seg_len` Zeilen, gleichmaessig ueber [0, n_total) gestreut."""
    n_rows = min(n_rows, n_total)
    seg_len = min(seg_len, n_rows)
    n_seg = max(1, math.ceil(n_rows / seg_len))
    starts = np.linspace(0, n_total - seg_len, n_seg).astype(np.int64)
    segs, left = [], n_rows
    for s in starts:
        take = min(seg_len, left)
        segs.append((int(s), int(s) + take))
        left -= take
    return segs


def load_segments(h5py, path: str, segs, with_planes: bool) -> RowStore:
    with h5py.File(path, "r") as hf:
        return concat_stores([read_range(hf, a, b, with_planes) for a, b in segs])


class BlockStream:
    """Liest den vollen Trainingsteil blockweise (Block = Chunkhoehe der Zeilenachse) in einem Hintergrund-
    Thread. Je Epoche: Bloecke in neuer Reihenfolge, `pool_blocks` Bloecke ergeben einen Pool im RAM."""

    def __init__(self, h5py, path: str, with_planes: bool, pool_blocks: int, seed: int):
        self.h5py, self.path, self.with_planes = h5py, path, with_planes
        self.pool_blocks, self.seed = pool_blocks, seed
        with h5py.File(path, "r") as hf:
            self.n_rows = int(hf["states"].shape[0])
            self.block = int(hf["states"].chunks[0]) if hf["states"].chunks else 65536
            self.width = int(hf["states"].shape[1])

    def pools(self, epoch: int):
        n_blocks = math.ceil(self.n_rows / self.block)
        order = list(range(n_blocks))
        random.Random(self.seed * 1009 + epoch).shuffle(order)
        q: queue.Queue = queue.Queue(maxsize=2)

        def producer():
            try:
                with self.h5py.File(self.path, "r") as hf:
                    for i in range(0, n_blocks, self.pool_blocks):
                        parts = []
                        for b in order[i:i + self.pool_blocks]:
                            parts.append(read_range(hf, b * self.block, min(self.n_rows, (b + 1) * self.block),
                                                    self.with_planes))
                        q.put(concat_stores(parts))
                q.put(None)
            except BaseException as e:  # noqa: BLE001 (Fehler an den Hauptthread weiterreichen)
                q.put(e)

        threading.Thread(target=producer, daemon=True).start()
        while True:
            item = q.get()
            if item is None:
                return
            if isinstance(item, BaseException):
                raise item
            yield item


# --------------------------------------------------------------------------------------------------
# Modelle, Verlust, Auswertung
# --------------------------------------------------------------------------------------------------
def build_model(kind: str, free_width: int, spec_text: str = "") -> torch.nn.Module:
    """`TilingModule` (mlp) oder `CellTilingModule` (cells) mit den Standards aus `tiling_module.SPEC_DEFAULTS`,
    ueberschreibbar per Spec-String (`hidden=256,layers=2` bzw. `cell_d=...`)."""
    spec = tm.parse_spec(("cells=1," if kind == "cells" else "") + (spec_text or ""))
    if kind == "cells":
        return tm.CellTilingModule(free_width, neural_net.NUM_PLANES_CHANNELS + (ROW_INFO_CHANNELS if ROW_INFO else 0),
                                   spec["cell_d"],
                                   spec["cell_blocks"], spec["cell_heads"])
    return tm.TilingModule(free_width, spec["hidden"], spec["layers"], 0)


def predict(model, kind: str, x_free, planes):
    """(estimated_score [B,2], Projektions-Logits [B,90])."""
    if kind == "cells":
        est, logits, _ = model.forward_parts(planes, x_free)
        return est, logits
    out = model(x_free)
    return out[:, :N_EST], out[:, N_EST:tm.N_SOLVER]


def loss_parts(est, logits, y, w_mse: float):
    bce = F.binary_cross_entropy_with_logits(logits, y[:, N_EST:].clamp(0.0, 1.0))
    mse = F.mse_loss(est, y[:, :N_EST])
    return bce + w_mse * mse, bce, mse


@torch.no_grad()
def evaluate(model, kind: str, store: RowStore, device, batch_size: int = 4096) -> dict:
    """Alle Kennzahlen insgesamt und je Runde auf `store`."""
    model.eval()
    ests, lgs, ys = [], [], []
    for a in range(0, len(store), batch_size):
        idx = torch.arange(a, min(len(store), a + batch_size))
        x, p, y = store.batch(idx, device, kind == "cells")
        e, lg = predict(model, kind, x, p)
        ests.append(e.cpu()), lgs.append(lg.cpu()), ys.append(y.cpu())
    est, lg, y = torch.cat(ests), torch.cat(lgs), torch.cat(ys)
    rounds = store.rounds.long()
    return {"overall": summarize(est, lg, y), "by_round": summarize_by_round(est, lg, y, rounds)}


class Progress:
    def __init__(self):
        self.last = time.monotonic()

    def due(self) -> bool:
        now = time.monotonic()
        if now - self.last >= PROGRESS_EVERY_S:
            self.last = now
            return True
        return False


def train_pool(model, kind, store: RowStore, opt, batch_size, w_mse, device, gen, acc, prog, label, total_rows):
    """Eine Zeilenmenge einmal in zufaelliger Reihenfolge durchlaufen; `acc` sammelt Verlustsummen."""
    model.train()
    perm = torch.randperm(len(store), generator=gen)
    for a in range(0, len(perm), batch_size):
        idx = perm[a:a + batch_size]
        if len(idx) < 2:
            continue
        x, p, y = store.batch(idx, device, kind == "cells")
        est, lg = predict(model, kind, x, p)
        loss, bce, mse = loss_parts(est, lg, y, w_mse)
        opt.zero_grad(set_to_none=True)
        loss.backward()
        opt.step()
        n = len(idx)
        acc["n"] += n
        acc["loss"] += float(loss.detach()) * n
        acc["bce"] += float(bce.detach()) * n
        acc["mse"] += float(mse.detach()) * n
        if prog.due():
            print(f"  [{label}] {acc['n']:,}/{total_rows:,} Zeilen  loss {acc['loss'] / acc['n']:.4f} "
                  f"bce {acc['bce'] / acc['n']:.4f} mse {acc['mse'] / acc['n']:.5f}  "
                  f"t={time.monotonic() - acc['t0']:.0f}s", flush=True)


def new_acc():
    return {"n": 0, "loss": 0.0, "bce": 0.0, "mse": 0.0, "t0": time.monotonic()}


def acc_mean(acc):
    n = max(1, acc["n"])
    return {"train_loss": acc["loss"] / n, "train_bce": acc["bce"] / n, "train_mse": acc["mse"] / n,
            "train_rows_seen": acc["n"]}


def fit_overfit(store: RowStore, kind: str, spec_text: str, lr: float, batch_size: int, max_epochs: int,
                w_mse: float, device, seed: int, print_every: int = 10, log=print, target_exact: float | None = None) -> list:
    """Funktionsprobe: Training und Auswertung auf DENSELBEN Zeilen. Halt bei exact_own_projection >= `target_exact`
    (Standard 0,99, Schwelle der Prereg)."""
    target_exact = THRESHOLDS["overfit_exact_min"] if target_exact is None else target_exact
    torch.manual_seed(seed)
    model = build_model(kind, store.free_width, spec_text).to(device)
    opt = torch.optim.Adam(model.parameters(), lr=lr)
    gen = torch.Generator().manual_seed(seed)
    history, prog = [], Progress()
    t0 = time.monotonic()
    for epoch in range(1, max_epochs + 1):
        acc = new_acc()
        train_pool(model, kind, store, opt, batch_size, w_mse, device, gen, acc, prog, f"overfit e{epoch}", len(store))
        ev = evaluate(model, kind, store, device)
        rec = {"epoch": epoch, "elapsed_s": round(time.monotonic() - t0, 1), **acc_mean(acc), "train_rows_eval": ev}
        history.append(rec)
        ex = ev["overall"]["exact_own_projection"]
        done = ex >= target_exact
        if epoch % print_every == 0 or done or epoch == max_epochs or prog.due():
            o = ev["overall"]
            log(f"[overfit {kind}] epoche {epoch} loss {rec['train_loss']:.4f} exact_own {ex:.4f} "
                f"bce {o['projection_bce']:.4f} r2_est {o['r2_est_own']:.3f}/{o['r2_est_opp']:.3f} "
                f"t={rec['elapsed_s']}s", flush=True)
        if done:
            break
    return history


# --------------------------------------------------------------------------------------------------
# Hauptprogramm
# --------------------------------------------------------------------------------------------------
def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--mode", choices=("overfit", "curve"), required=True)
    ap.add_argument("--model", choices=("mlp", "cells"), default="mlp")
    ap.add_argument("--spec", default="", help="Spec-Zusatz wie `tiling_module.parse_spec` (z.B. hidden=256)")
    ap.add_argument("--rows", type=int, default=1000, help="overfit: Zahl Trainingszeilen")
    ap.add_argument("--max-epochs", type=int, default=None, help="Standard: overfit 500, curve 10")
    ap.add_argument("--patience", type=int, default=2)
    ap.add_argument("--device", default="cuda" if torch.cuda.is_available() else "cpu")
    ap.add_argument("--batch-size", type=int, default=1024)
    ap.add_argument("--lr", type=float, default=1e-3)
    ap.add_argument("--w-mse", type=float, default=1.0, help="Gewicht der MSE auf estimated_score (Setzung)")
    ap.add_argument("--w-mse-from-var", action="store_true",
                    help="w_mse = 1 / Varianz von estimated_score ueber ALLE Trainingszeilen (Mittel beider Seiten); "
                         "gleichbedeutend mit standardisiertem Ziel, ersetzt --w-mse (Schritt A, Folgelauf (i))")
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--row-info", action="store_true",
                    help="Stufe (c): 16 Reihen-Kanaele je Zelle (nur --model cells), siehe row_info_planes")
    ap.add_argument("--max-train-rows", type=int, default=None,
                    help="curve: Trainingsteil auf N gestreute Zeilen kuerzen (Smoke); im RAM, kein Streaming")
    ap.add_argument("--max-val-rows", type=int, default=None, help="Val-Zeilen kuerzen (Smoke)")
    ap.add_argument("--pool-blocks", type=int, default=8, help="Bloecke (je ~38k Zeilen) je Misch-Pool")
    ap.add_argument("--train-cache", default=TRAIN_CACHE)
    ap.add_argument("--val-cache", default=VAL_CACHE)
    ap.add_argument("--out", default=None)
    args = ap.parse_args(argv)

    import h5py
    t0, c0 = time.monotonic(), time.process_time()
    if args.mode == "overfit" and args.max_epochs is None:
        args.max_epochs = 500
    if args.mode == "curve" and args.max_epochs is None:
        args.max_epochs = 10
    torch.set_float32_matmul_precision("high")
    random.seed(args.seed)
    np.random.seed(args.seed)
    device = torch.device(args.device)
    kind = args.model
    global ROW_INFO
    if args.row_info and kind != "cells":
        ap.error("--row-info nur mit --model cells")
    ROW_INFO = bool(args.row_info)
    need_planes = kind == "cells"
    out_path = Path(args.out) if args.out else (
        REPO / "evaluations" / "artifacts" / f"solver_value_learnability_{args.mode}_{kind}_s{args.seed}.json")
    train_path, val_path = str(REPO / args.train_cache), str(REPO / args.val_cache)

    result = {
        "probe": "tools/probes/solver_value_learnability.py", "prereg": "evaluations/PREREG_entity_net_tiling.md par.4i-h-8",
        "config": {k: v for k, v in vars(args).items()}, "thresholds": THRESHOLDS,
        "model_note": ("mlp: tiling_module.TilingModule, Ausgaben 2..91 als Logits gelesen; cells: CellTilingModule "
                       "(forward_parts). Eingang: 828 loeserfreie Flachspalten roh (wie im Gesamtnetz), Zellform "
                       "dazu Planes mit Kanal 77/6, 78/3. Verlust BCE(90) + w_mse * MSE(estimated_score)."),
        "side_note": "own = Seite am Zug (Spalten 2-46 der 92, estimated_score Spalte 0); opp = Gegner",
        "history": [],
    }

    def save(final: bool = False):
        result["laufzeit"] = laufzeit_block(t0, cpu_start=c0, threads=torch.get_num_threads())
        result["finished"] = final
        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_text(json.dumps(result, indent=1, ensure_ascii=False), encoding="utf-8")

    with h5py.File(train_path, "r") as hf:
        n_train_total = int(hf["states"].shape[0])
        if args.w_mse_from_var:
            # Spalten 0 und 1 der 92 Loeser-Werte = estimated_score (Seite am Zug, Gegner); Grundmenge alle Train-Zeilen.
            cols = [int(neural_net.SOLVER_INPUT_INDICES[0]), int(neural_net.SOLVER_INPUT_INDICES[1])]
            var = [float(np.var(hf["states"][:, c].astype(np.float64))) for c in cols]
            args.w_mse = 1.0 / (sum(var) / len(var))
            result["config"]["w_mse"] = args.w_mse
            result["est_variance_train"] = {"columns": cols, "var": var, "n_rows": n_train_total}
            print(f"w_mse aus Varianz: var {var} -> w_mse {args.w_mse:.2f}", flush=True)
    print(f"Modus {args.mode}, Modell {kind}, Geraet {device}, Cache {args.train_cache} ({n_train_total:,} Zeilen)",
          flush=True)

    if args.mode == "overfit":
        segs = spread_segments(n_train_total, args.rows, max(1, args.rows // 10))
        store = load_segments(h5py, train_path, segs, need_planes)
        result["data"] = {"train_rows": len(store), "segments": len(segs), "source": args.train_cache,
                          "note": "Training und Auswertung auf denselben Zeilen"}
        print(f"{len(store):,} Zeilen geladen ({time.monotonic() - t0:.1f}s)", flush=True)
        hist = fit_overfit(store, kind, args.spec, args.lr, min(args.batch_size, len(store)), args.max_epochs,
                           args.w_mse, device, args.seed)
        result["history"] = hist
        last = hist[-1]["train_rows_eval"]["overall"]
        result["final"] = {"epochs": len(hist), "exact_own_projection": last["exact_own_projection"],
                           "reached_99": last["exact_own_projection"] >= THRESHOLDS["overfit_exact_min"],
                           "metrics": last}
        save(True)
        print(f"fertig: exact_own_projection {last['exact_own_projection']:.4f} nach {len(hist)} Epochen; "
              f"Artefakt {out_path}", flush=True)
        return result

    # --- curve ---
    with h5py.File(val_path, "r") as hf:
        n_val_total = int(hf["states"].shape[0])
    if args.max_val_rows and args.max_val_rows < n_val_total:
        val_segs = spread_segments(n_val_total, args.max_val_rows, 2000)
    else:
        val_segs = [(a, min(n_val_total, a + 38363)) for a in range(0, n_val_total, 38363)]
    val = load_segments(h5py, val_path, val_segs, need_planes)
    rflat = torch.round(val.flat[:, neural_net.FLAT_ROUND_INDEX].float() * neural_net.FLAT_ROUND_SCALE).long()
    round_agree = float((rflat == val.rounds.long()).float().mean())
    capped = args.max_train_rows is not None and args.max_train_rows < n_train_total
    if capped:
        train_ram = load_segments(h5py, train_path, spread_segments(n_train_total, args.max_train_rows, 2000), need_planes)
        n_train = len(train_ram)
        stream = None
    else:
        stream, train_ram, n_train = BlockStream(h5py, train_path, need_planes, args.pool_blocks, args.seed), None, n_train_total
    result["data"] = {
        "train_cache": args.train_cache, "train_rows": n_train, "train_rows_cache_total": n_train_total,
        "train_mode": "gestreute Segmente zu 2000 Zeilen im RAM (gekuerzt)" if capped else
                      f"voller Cache, blockweise, Pool = {args.pool_blocks} Bloecke",
        "val_cache": args.val_cache, "val_rows": len(val), "val_rows_cache_total": n_val_total,
        "val_split": ("Val-Cache = Val-Split des g3-Rezepts von train.py (dateiweise, val_frac 0,0192, MOSAIC_VAL_POOL, "
                      "random.Random(20260707)); 100 Val-Dateien gegen 5.100 Trainingsdateien, nach Spiel getrennt"),
        "round_source": "Cache-Feld `rounds` (int8)", "round_flat_agreement_val": round_agree,
        "val_by_round_counts": {str(r): int((val.rounds == r).sum()) for r in range(1, 6)},
    }
    print(f"Val {len(val):,} Zeilen, Train {n_train:,} Zeilen, Runde cache/flach gleich: {round_agree:.4f} "
          f"({time.monotonic() - t0:.1f}s)", flush=True)

    torch.manual_seed(args.seed)
    model = build_model(kind, val.free_width, args.spec).to(device)
    result["n_parameters"] = sum(p.numel() for p in model.parameters())
    opt = torch.optim.Adam(model.parameters(), lr=args.lr)
    gen = torch.Generator().manual_seed(args.seed)
    prog = Progress()
    best, best_epoch, bad = -1.0, 0, 0
    for epoch in range(1, args.max_epochs + 1):
        te = time.monotonic()
        acc = new_acc()
        if capped:
            train_pool(model, kind, train_ram, opt, args.batch_size, args.w_mse, device, gen, acc, prog,
                       f"e{epoch}", n_train)
        else:
            for pool in stream.pools(epoch):
                train_pool(model, kind, pool, opt, args.batch_size, args.w_mse, device, gen, acc, prog,
                           f"e{epoch}", n_train)
        ttrain = time.monotonic() - te
        ev = evaluate(model, kind, val, device)
        o = ev["overall"]
        rec = {"epoch": epoch, "epoch_s": round(time.monotonic() - te, 1), "train_s": round(ttrain, 1),
               **acc_mean(acc), "val": ev, "thresholds_met": thresholds_met(o)}
        result["history"].append(rec)
        print(f"[curve {kind}] epoche {epoch}: loss {rec['train_loss']:.4f} | val exact_own "
              f"{o['exact_own_projection']:.4f} (Null-Basis {o['exact_own_zero_baseline']:.4f}) bce "
              f"{o['projection_bce']:.4f} (konst {o['projection_bce_marginal']:.4f}) r2_est "
              f"{o['r2_est_own']:.3f}/{o['r2_est_opp']:.3f} | {rec['epoch_s']}s", flush=True)
        if o["exact_own_projection"] > best:
            best, best_epoch, bad = o["exact_own_projection"], epoch, 0
        else:
            bad += 1
        save(False)
        if bad >= args.patience:
            print(f"Halt: exact_own_projection steigt seit {bad} Epochen nicht (bester Wert {best:.4f}, Epoche "
                  f"{best_epoch})", flush=True)
            break
    best_rec = result["history"][best_epoch - 1]
    result["final"] = {"epochs_run": len(result["history"]), "best_epoch": best_epoch,
                       "stopped_by": "patience" if bad >= args.patience else "max_epochs",
                       "best_val": best_rec["val"]["overall"], "thresholds_met": best_rec["thresholds_met"],
                       "classification_par_4i_h_8": classify(best_rec["val"]["overall"]) + (
                           " (NUR Smoke-Lauf, keine Wertung)" if capped else "")}
    save(True)
    print(f"fertig: {result['final']['classification_par_4i_h_8']}; Artefakt {out_path}", flush=True)
    return result


if __name__ == "__main__":
    main()
