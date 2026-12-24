# -*- coding: utf-8 -*-
"""tools/probes/line_completion_probe.py -- Lesekopf auf dem eingefrorenen Rumpf: kennt er, welche
Spalten und Reihen fertig werden? (evaluations/PREREG_entity_line_completion_probe.md)

Offline, keine neuen Partien, das Netz wird nicht veraendert. Je Netz und Val-Satz ein Unterprozess
(Umgebung aus dem Trainings-Manifest), der den Rumpfvektor je Zustand schreibt; die Ziele je Satz
kommen einmal aus den Records. Der Hauptprozess trainiert Zaehltabelle, linearen Lesekopf und
Lesekopf mit Zwischenschicht auf g3-Val und prueft auf g4-Val.

Aufruf (GPU, Minuten):
    python -X utf8 -u tools/probes/line_completion_probe.py
Artefakt: evaluations/artifacts/line_completion_probe_g4-b01.json
"""
from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import time
from collections import OrderedDict
from datetime import datetime
from pathlib import Path
from types import SimpleNamespace

import numpy as np

_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "engine" / "py"))
sys.path.insert(0, str(_ROOT / "tools"))
sys.path.insert(0, str(_ROOT / "tools" / "probes"))

from value_head_buildup import NET_NAMES, SET_LISTS, THREADS  # noqa: E402

PREREG = "evaluations/PREREG_entity_line_completion_probe.md"
TRAIN_SET, TEST_SET = "g3val", "g4val"
ROUNDS = (1, 2, 3, 4)
TARGETS = ("full_final", "full_next")
N_LINES = 24                      # ego Spalten 6, ego Reihen 6, Gegner Spalten 6, Gegner Reihen 6
SEED = 20261224
DRAWS = 1000
EPOCHS = 400                      # Obergrenze; Abbruch nach PATIENCE Epochen ohne Verbesserung
PATIENCE = 15
BATCH = 1024
LEARNING_RATE = 3e-3
HOLDOUT_EVERY = 10
MLP_SHARE = 0.25                  # Setzung der Leseregel par.4
START_SCORE = 5                   # Punktestand zu Partiebeginn (Records: score 5 vor dem ersten Zug)

# ---------------------------------------------------------------------------
# Reine Bausteine (tools/tests/test_line_completion_probe.py)
# ---------------------------------------------------------------------------


def line_fills(state: dict, player: int) -> np.ndarray:
    """Fuellstaende [24] aus Sicht `player`: eigene Spalten, eigene Reihen, Gegner Spalten, Reihen."""
    out = []
    for p in (player, 1 - player):
        geo = state["players"][p]["score_geo"]
        out += list(geo["col_fill"]) + list(geo["row_fill"])
    return np.asarray(out, dtype=np.int8)


def game_labels(records: list) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Je Record einer Partie (in Reihenfolge): (cur, final, next) Fuellstaende [n, 24] aus Sicht des
    Record-Spielers. final = Brett im letzten Record, next = Brett am Ende der Folgerunde (erster Record
    der Runde r+2, sonst das Endbrett)."""
    first_of_round = {}
    for i, rec in enumerate(records):
        first_of_round.setdefault(rec["state"]["round"], i)
    last = records[-1]["state"]
    cur, fin, nxt = [], [], []
    for rec in records:
        p, r = rec["player"], rec["state"]["round"]
        j = first_of_round.get(r + 2)
        cur.append(line_fills(rec["state"], p))
        fin.append(line_fills(last, p))
        nxt.append(line_fills(records[j]["state"] if j is not None else last, p))
    return np.stack(cur), np.stack(fin), np.stack(nxt)


def filled_grid(player: dict) -> tuple[np.ndarray, np.ndarray]:
    filled = np.zeros((6, 6), dtype=bool)
    special = np.zeros((6, 6), dtype=bool)
    for sr, row in enumerate(player["dome_grid"]):
        for sc, slot in enumerate(row):
            if not slot:
                continue
            for si, sp in enumerate(slot["spaces"]):
                r, c = sr * 2 + si // 2, sc * 2 + si % 2
                filled[r, c] = sp["filled"] is not None
                special[r, c] = sp["type"] == "SPECIAL"
    return filled, special


def _run(filled, r, c, dr, dc) -> int:
    n = 1
    for s in (1, -1):
        rr, cc = r + s * dr, c + s * dc
        while 0 <= rr < 6 and 0 <= cc < 6 and filled[rr, cc]:
            n += 1
            rr, cc = rr + s * dr, cc + s * dc
    return n


def placement_points(before: np.ndarray, after: np.ndarray, special: np.ndarray) -> dict:
    """Legepunkte der neuen Felder zwischen zwei Brettern, in Engine-Reihenfolge (Reihen von oben,
    `docs/engine_manual.md` Phase 2; Spezialfliese sofort nach dem Stein, der ihre Platte schliesst,
    Abschnitt 5). Waagrechter Lauf h > 1 zaehlt h zur Rasterzeile, senkrechter v > 1 zaehlt v zur
    Spalte, ein Stein ohne Nachbarn 1 Punkt (`engine/src/round_end.rs` `score_placed_tile`); die
    Spezialfliese zahlt ihre Rasterzeile 1 bis 6."""
    new = [(r, c) for r in range(6) for c in range(6) if after[r, c] and not before[r, c]]
    stones = sorted(x for x in new if not special[x])
    specials = [x for x in new if special[x]]
    f = before.copy()
    out = {"row": np.zeros(6, dtype=np.int64), "col": np.zeros(6, dtype=np.int64), "lone": 0, "special": 0}
    for r, c in stones:
        f[r, c] = True
        h, v = _run(f, r, c, 0, 1), _run(f, r, c, 1, 0)
        if h == 1 and v == 1:
            out["lone"] += 1
        if h > 1:
            out["row"][r] += h
        if v > 1:
            out["col"][c] += v
        for sr, sc in list(specials):
            pr, pc = sr // 2 * 2, sc // 2 * 2
            if pr <= r < pr + 2 and pc <= c < pc + 2 and f[pr:pr + 2, pc:pc + 2].sum() == 3:
                f[sr, sc] = True
                out["special"] += sr + 1
                specials.remove((sr, sc))
    out["unplaced_special"] = len(specials)
    return out


def game_point_sources(records: list) -> list:
    """Je Spieler: Punkte je Quelle ueber die Partie und die Zahl der Schritte, deren Punktbewegung
    nicht zur Ableitung passt (Abnahme: 0)."""
    tot = [{"row": 0, "col": 0, "lone": 0, "special": 0, "mismatch": 0} for _ in range(2)]
    for a, b in zip(records[:-1], records[1:]):
        for p in (0, 1):
            f0, _ = filled_grid(a["state"]["players"][p])
            f1, sp = filled_grid(b["state"]["players"][p])
            if not (f1 & ~f0).any():
                continue
            pts = placement_points(f0, f1, sp)
            got = int(pts["row"].sum() + pts["col"].sum() + pts["lone"] + pts["special"])
            delta = b["state"]["players"][p]["score"] - a["state"]["players"][p]["score"]
            if delta != got or pts["unplaced_special"] or a["state"]["round"] != b["state"]["round"]:
                tot[p]["mismatch"] += 1
            tot[p]["row"] += int(pts["row"].sum())
            tot[p]["col"] += int(pts["col"].sum())
            tot[p]["lone"] += pts["lone"]
            tot[p]["special"] += pts["special"]
    final = records[-1]["scores"]
    for p in (0, 1):
        tot[p]["final"] = int(final[p])
        tot[p]["rest"] = int(final[p]) - START_SCORE - sum(tot[p][k] for k in ("row", "col", "lone", "special"))
    return tot


def table_keys(rounds: np.ndarray, cur: np.ndarray) -> np.ndarray:
    """Zelle der Zaehltabelle je Beobachtung [n, 24]: Runde (1-4) x Linienblock (4) x Fuellstand (0-6)."""
    block = np.repeat(np.arange(4), 6)[None, :]
    return (rounds[:, None] - 1) * 28 + block * 7 + cur


def fit_table(keys, y, mask) -> np.ndarray:
    """Haeufigkeit je Zelle mit Laplace-Glaettung (1 Treffer, 1 Fehlschlag)."""
    hit = np.bincount(keys[mask], weights=y[mask], minlength=4 * 28)
    n = np.bincount(keys[mask], minlength=4 * 28)
    return (hit + 1.0) / (n + 2.0)


def log_loss_rows(p, y) -> np.ndarray:
    p = np.clip(p, 1e-6, 1 - 1e-6)
    return -(y * np.log(p) + (1 - y) * np.log(1 - p))


def auc(score: np.ndarray, y: np.ndarray) -> float:
    """Rang-AUC mit mittleren Raengen bei Gleichstand."""
    order = np.argsort(score, kind="mergesort")
    s = score[order]
    ranks = np.empty(s.size)
    bounds = np.flatnonzero(np.r_[True, s[1:] != s[:-1], True])
    for a, b in zip(bounds[:-1], bounds[1:]):
        ranks[a:b] = 0.5 * (a + b - 1) + 1
    r = np.empty(s.size)
    r[order] = ranks
    n1 = float(y.sum())
    n0 = y.size - n1
    return float((r[y == 1].sum() - n1 * (n1 + 1) / 2) / (n1 * n0)) if n1 and n0 else float("nan")


def bootstrap_gain(loss_a, loss_b, n, idx) -> dict:
    """Gewinn = mittlerer Verlust a minus mittlerer Verlust b; je Datei Summen, Datei-Bootstrap."""
    d = (loss_a[idx].sum(axis=1) - loss_b[idx].sum(axis=1)) / n[idx].sum(axis=1)
    lo, hi = np.percentile(d, [2.5, 97.5])
    return {"gain": float((loss_a.sum() - loss_b.sum()) / n.sum()), "ci95": [float(lo), float(hi)]}


def read_rule(g_lin: dict, g_mlp: dict) -> str:
    """Leseregel par.4 fuer ein Netz und ein Ziel."""
    lin_ok, mlp_ok = g_lin["ci95"][0] > 0, g_mlp["ci95"][0] > 0
    extra = g_mlp["gain"] - g_lin["gain"]
    if lin_ok and extra <= MLP_SHARE * g_lin["gain"]:
        return "Rumpf kennt es"
    if mlp_ok:
        return "im Rumpf, aber nicht linear lesbar"
    if not lin_ok:
        return "Rumpf kennt es nicht"
    return "nicht zuzuordnen"


# ---------------------------------------------------------------------------
# Unterprozess: Rumpfvektoren (und einmal je Satz die Ziele)
# ---------------------------------------------------------------------------

def eval_part(net: str, set_name: str, part_out: str, labels_out: str, batch_size: int) -> int:
    t0, c0 = time.monotonic(), time.process_time()
    from value_residual_report import NETS, resolve_manifest
    spec = dict(NETS[net])
    spec["manifest"] = resolve_manifest(spec["manifest"])
    from checkpoint_val_eval import file_row_ranges, resolve_env_and_recipe
    _, _, _, manifest = resolve_env_and_recipe(
        SimpleNamespace(train_manifest=str(_ROOT / spec["manifest"]), margin_fields=True))
    from round_block_probe import _files_in_data, recipe_settings
    st = recipe_settings(str(_ROOT / spec["recipe"]), spec["recipe_class"], manifest)
    import torch
    torch.set_num_threads(THREADS)
    import corpus_dataset
    from config import DATA_DIR
    from corpus_io import load_records_fh
    from neural_net import build_model_from_checkpoint, unpack_planes_batch

    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    ckpt = torch.load(_ROOT / f"models/alphazero_{net}.pth", map_location="cpu", weights_only=False)
    model, _ = build_model_from_checkpoint(ckpt, model_overrides={"margin_round_blocks": "leaf"})
    model.to(device).eval()
    val_files = _files_in_data(str(_ROOT / SET_LISTS[set_name]), DATA_DIR)
    dsv = corpus_dataset.MosaicDataset(str(DATA_DIR), files=val_files,
                                       value_target_variant=st["value_target_variant"], encoder="2d")
    ranges, _ = file_row_ranges(
        val_files, dsv, {"value_target_variant": st["value_target_variant"], "encoder": "2d"}, DATA_DIR)
    vrounds = dsv.rounds.view(-1).long().numpy()
    names = sorted(n for n, _, _ in ranges)
    file_of = np.empty(len(dsv), dtype=np.int64)
    for n, a, b in ranges:
        file_of[a:b] = names.index(n)
    rows = np.flatnonzero((vrounds >= ROUNDS[0]) & (vrounds <= ROUNDS[-1]))

    if not Path(labels_out).exists():
        path_of = {os.path.basename(f): f for f in val_files}
        cur = np.zeros((len(dsv), N_LINES), dtype=np.int8)
        fin, nxt = cur.copy(), cur.copy()
        sources = []
        for fi, (name, a, b) in enumerate(ranges):
            with open(path_of[name], "rb") as fh:
                records = load_records_fh(fh)
            if len(records) != b - a or (np.array([r["state"]["round"] for r in records]) != vrounds[a:b]).any():
                raise SystemExit(f"ABBRUCH: {name}: Records passen nicht zu den Cache-Zeilen")
            games = OrderedDict()
            for i, rec in enumerate(records):
                games.setdefault(rec["game_id"], []).append(i)
            for ids in games.values():
                recs = [records[i] for i in ids]
                c, f, x = game_labels(recs)
                cur[a + np.array(ids)], fin[a + np.array(ids)], nxt[a + np.array(ids)] = c, f, x
                for s in game_point_sources(recs):
                    sources.append([names.index(name)] + [s[k] for k in
                                                          ("row", "col", "lone", "special", "rest", "final", "mismatch")])
            if (fi + 1) % 20 == 0:
                print(f"   [{set_name}] Ziele {fi + 1}/{len(ranges)}, {time.monotonic() - t0:.0f} s", flush=True)
        Path(labels_out).parent.mkdir(parents=True, exist_ok=True)
        np.savez_compressed(labels_out, rows=rows, rounds=vrounds[rows], file_idx=file_of[rows], cur=cur[rows],
                            fin=fin[rows], nxt=nxt[rows], sources=np.asarray(sources, dtype=np.int64),
                            names=np.asarray(names))

    captured = []
    hook = model.value_head.register_forward_hook(lambda _m, inp, _o: captured.append(inp[0].detach()))
    feats = None
    with torch.no_grad():
        for a in range(0, rows.size, batch_size):
            batch = dsv.get_batch(torch.as_tensor(rows[a:a + batch_size], dtype=torch.long))
            planes, states = batch[0], batch[1]
            if dsv.bitpacked:
                planes = unpack_planes_batch(planes)
            captured.clear()
            model(planes.to(device).float(), states.to(device).float())
            h = captured[0].float().cpu().numpy()
            if feats is None:
                feats = np.empty((rows.size, h.shape[1]), dtype=np.float16)
            feats[a:a + h.shape[0]] = h
            if (a // batch_size + 1) % 20 == 0:
                print(f"   [{net}/{set_name}] {a + h.shape[0]:,}/{rows.size:,} Zeilen", flush=True)
    hook.remove()
    Path(part_out).parent.mkdir(parents=True, exist_ok=True)
    np.save(part_out, feats)
    meta = {"wanduhr_s": round(time.monotonic() - t0, 1), "cpu_s": round(time.process_time() - c0, 1),
            "threads": THREADS, "device": device.type, "rows": int(rows.size), "width": int(feats.shape[1])}
    Path(part_out + ".json").write_text(json.dumps(meta), encoding="utf-8")
    print(f"   [{net}/{set_name}] {rows.size:,} Rumpfvektoren, Breite {feats.shape[1]} "
          f"({time.monotonic() - t0:.0f} s)", flush=True)
    return 0


# ---------------------------------------------------------------------------
# Hauptprozess
# ---------------------------------------------------------------------------

def targets_and_mask(lab: dict) -> tuple[np.ndarray, np.ndarray]:
    """Y [n, 48] (24 x full_final, 24 x full_next), Maske: Linie im Zustand noch nicht voll."""
    y = np.concatenate([lab["fin"] == 6, lab["nxt"] == 6], axis=1).astype(np.float32)
    open_ = lab["cur"] < 6
    return y, np.concatenate([open_, open_], axis=1)


def train_probe(x_tr, y_tr, m_tr, x_ho, y_ho, m_ho, hidden: int | None, label: str):
    """Lesekopf trainieren bis zum Stillstand auf den Rueckhalte-Dateien (PATIENCE Epochen ohne
    Verbesserung, hoechstens EPOCHS); zurueck kommt die Epoche mit dem kleinsten Log-Verlust dort."""
    import torch
    torch.manual_seed(SEED)
    dev = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    width = x_tr.shape[1]
    net = (torch.nn.Linear(width, 2 * N_LINES) if hidden is None else
           torch.nn.Sequential(torch.nn.Linear(width, hidden), torch.nn.ReLU(), torch.nn.Linear(hidden, 2 * N_LINES)))
    net.to(dev)
    opt = torch.optim.Adam(net.parameters(), lr=LEARNING_RATE, weight_decay=1e-4)
    xt, yt, mt = (torch.as_tensor(a, device=dev) for a in (x_tr, y_tr, m_tr.astype(np.float32)))
    xh, yh, mh = (torch.as_tensor(a, device=dev) for a in (x_ho, y_ho, m_ho.astype(np.float32)))
    bce = torch.nn.functional.binary_cross_entropy_with_logits
    best, best_state, best_epoch = float("inf"), None, 0
    gen = torch.Generator(device="cpu").manual_seed(SEED)
    for epoch in range(1, EPOCHS + 1):
        perm = torch.randperm(xt.shape[0], generator=gen).to(dev)
        for a in range(0, perm.numel(), BATCH):
            b = perm[a:a + BATCH]
            loss = (bce(net(xt[b]), yt[b], reduction="none") * mt[b]).sum() / mt[b].sum()
            opt.zero_grad()
            loss.backward()
            opt.step()
        with torch.no_grad():
            ho = float((bce(net(xh), yh, reduction="none") * mh).sum() / mh.sum())
        if ho < best:
            best, best_epoch = ho, epoch
            best_state = {k: v.clone() for k, v in net.state_dict().items()}
        if epoch - best_epoch >= PATIENCE:
            print(f"      {label} Stillstand, Ende nach Epoche {epoch} (beste {best:.4f} in {best_epoch})", flush=True)
            break
        if epoch % 5 == 0:
            print(f"      {label} Epoche {epoch}/{EPOCHS}, Rueckhalt {ho:.4f} (beste {best:.4f} in {best_epoch})",
                  flush=True)
    net.load_state_dict(best_state)
    return net, best_epoch


def predict(net, x) -> np.ndarray:
    import torch
    dev = next(net.parameters()).device
    out = []
    with torch.no_grad():
        for a in range(0, x.shape[0], 16384):
            out.append(torch.sigmoid(net(torch.as_tensor(x[a:a + 16384], device=dev))).cpu().numpy())
    return np.concatenate(out)


def analyse_net(net: str, parts_dir: Path, labs: dict) -> dict:
    tr, te = labs[TRAIN_SET], labs[TEST_SET]
    x_tr = np.load(parts_dir / f"{net}_{TRAIN_SET}.npy").astype(np.float32)
    x_te = np.load(parts_dir / f"{net}_{TEST_SET}.npy").astype(np.float32)
    mean, std = x_tr.mean(axis=0), x_tr.std(axis=0) + 1e-6
    x_tr, x_te = (x_tr - mean) / std, (x_te - mean) / std
    y_tr, m_tr = targets_and_mask(tr)
    y_te, m_te = targets_and_mask(te)
    ho = tr["file_idx"] % HOLDOUT_EVERY == 0
    probes = {}
    for label, hidden in (("linear", None), ("mlp", 256)):
        model, epoch = train_probe(x_tr[~ho], y_tr[~ho], m_tr[~ho], x_tr[ho], y_tr[ho], m_tr[ho], hidden,
                                   f"[{net}] {label}")
        probes[label] = (predict(model, x_te), epoch)
    k_tr, k_te = table_keys(tr["rounds"], tr["cur"]), table_keys(te["rounds"], te["cur"])
    n_files = len(te["names"])
    idx = np.random.default_rng(SEED).integers(0, n_files, size=(DRAWS, n_files))
    out = {}
    for ti, target in enumerate(TARGETS):
        cols = slice(ti * N_LINES, (ti + 1) * N_LINES)
        y, m = y_te[:, cols], m_te[:, cols]
        table = fit_table(k_tr, y_tr[:, cols], m_tr[:, cols])
        preds = {"table": table[k_te], "linear": probes["linear"][0][:, cols], "mlp": probes["mlp"][0][:, cols]}
        fsum = {}
        for name, p in preds.items():
            loss = log_loss_rows(p, y) * m
            fsum[name] = np.bincount(te["file_idx"], weights=loss.sum(axis=1), minlength=n_files)
        n = np.bincount(te["file_idx"], weights=m.sum(axis=1), minlength=n_files)
        res = {"n_observations": int(m.sum()), "n_states": int(y.shape[0]), "files": n_files,
               "base_rate": float(y[m].mean()),
               "log_loss": {k: float(v.sum() / n.sum()) for k, v in fsum.items()},
               "auc": {k: auc(p[m].astype(np.float64), y[m]) for k, p in preds.items()},
               "gain_linear": bootstrap_gain(fsum["table"], fsum["linear"], n, idx),
               "gain_mlp": bootstrap_gain(fsum["table"], fsum["mlp"], n, idx),
               "gain_mlp_over_linear": bootstrap_gain(fsum["linear"], fsum["mlp"], n, idx)}
        res["verdict"] = read_rule(res["gain_linear"], res["gain_mlp"])
        pl, yy = preds["linear"][m], y[m]
        bins = np.minimum((pl * 10).astype(int), 9)
        res["calibration_linear"] = [{"bin": b, "n": int((bins == b).sum()),
                                      "predicted": float(pl[bins == b].mean()) if (bins == b).any() else None,
                                      "observed": float(yy[bins == b].mean()) if (bins == b).any() else None}
                                     for b in range(10)]
        res["by_round_gain_linear"] = {}
        for r in ROUNDS:
            rm = te["rounds"] == r
            fa = np.bincount(te["file_idx"][rm], weights=(log_loss_rows(preds["table"], y) * m)[rm].sum(axis=1),
                             minlength=n_files)
            fb = np.bincount(te["file_idx"][rm], weights=(log_loss_rows(preds["linear"], y) * m)[rm].sum(axis=1),
                             minlength=n_files)
            nr = np.bincount(te["file_idx"][rm], weights=m[rm].sum(axis=1), minlength=n_files)
            res["by_round_gain_linear"][r] = {**bootstrap_gain(fa, fb, nr, idx), "n_observations": int(nr.sum()),
                                              "log_loss_table": float(fa.sum() / nr.sum())}
        out[target] = res
    out["probe_epochs"] = {k: v[1] for k, v in probes.items()}
    out["probe_training"] = {"max_epochs": EPOCHS, "patience": PATIENCE, "batch": BATCH, "lr": LEARNING_RATE}
    out["width"] = int(x_tr.shape[1])
    return out


def point_sources(lab: dict) -> dict:
    s = lab["sources"].astype(np.float64)
    keys = ("row", "col", "lone", "special", "rest", "final")
    mean = {k: float(s[:, i + 1].mean()) for i, k in enumerate(keys)}
    return {"n_player_games": int(s.shape[0]), "mismatch_steps": int(s[:, 7].sum()), "mean_points": mean,
            "share_of_final": {k: mean[k] / mean["final"] for k in keys[:-1]},
            "einheit": "Punkte je Spieler und Partie; rest = Endstand - 5 Startpunkte - Legepunkte "
                       "(Endwertung der Platten minus Strafen und Stapelzuege)"}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--out", default="evaluations/artifacts/line_completion_probe_g4-b01.json")
    ap.add_argument("--parts-dir", default="logs/line_completion_probe_parts")
    ap.add_argument("--batch-size", type=int, default=4096)
    ap.add_argument("--reuse-parts", action="store_true")
    ap.add_argument("--eval-one", nargs=2, metavar=("NET", "SET"))
    ap.add_argument("--part-out")
    ap.add_argument("--labels-out")
    args = ap.parse_args()
    if args.eval_one:
        return eval_part(args.eval_one[0], args.eval_one[1], args.part_out, args.labels_out, args.batch_size)

    t0, c0 = time.monotonic(), time.process_time()
    print(f"== line_completion_probe ({PREREG}), Start {datetime.now():%Y-%m-%d %H:%M:%S}", flush=True)
    parts_dir = _ROOT / args.parts_dir
    part_meta = {}
    for net in NET_NAMES:
        for set_name in (TRAIN_SET, TEST_SET):
            pp = parts_dir / f"{net}_{set_name}.npy"
            lp = parts_dir / f"labels_{set_name}.npz"
            if not (args.reuse_parts and pp.exists() and lp.exists()):
                env = {k: v for k, v in os.environ.items() if not k.startswith("MOSAIC_")}
                env.update({"OMP_NUM_THREADS": str(THREADS), "MKL_NUM_THREADS": str(THREADS),
                            "RAYON_NUM_THREADS": str(THREADS)})
                rc = subprocess.call([sys.executable, "-X", "utf8", "-u", __file__, "--eval-one", net, set_name,
                                      "--part-out", str(pp), "--labels-out", str(lp),
                                      "--batch-size", str(args.batch_size)], env=env, cwd=str(_ROOT))
                if rc != 0:
                    raise SystemExit(f"ABBRUCH: {net}/{set_name} mit Code {rc}")
            part_meta[f"{net}/{set_name}"] = json.loads(Path(str(pp) + ".json").read_text(encoding="utf-8"))
    labs = {}
    for set_name in (TRAIN_SET, TEST_SET):
        with np.load(parts_dir / f"labels_{set_name}.npz") as z:
            labs[set_name] = {k: z[k] for k in z.files}
    import torch
    torch.set_num_threads(THREADS)
    nets = {net: analyse_net(net, parts_dir, labs) for net in NET_NAMES}
    verdict = {}
    for target in TARGETS:
        v = [nets[n][target]["verdict"] for n in NET_NAMES]
        verdict[target] = v[0] if len(set(v)) == 1 else "uneinheitlich: " + " / ".join(v)
        for n in NET_NAMES:
            r = nets[n][target]
            print(f"   {n} {target}: Log-Verlust Tabelle {r['log_loss']['table']:.4f}, linear "
                  f"{r['log_loss']['linear']:.4f}, mit Zwischenschicht {r['log_loss']['mlp']:.4f}; Gewinn linear "
                  f"{r['gain_linear']['gain']:+.4f} {r['gain_linear']['ci95']}, n {r['n_observations']:,}", flush=True)
        print(f"   VERDIKT {target}: {verdict[target]}", flush=True)
    wall = time.monotonic() - t0
    out = {"tool": "tools/probes/line_completion_probe.py", "prereg": PREREG,
           "created": datetime.now().isoformat(timespec="seconds"),
           "grundmenge": f"alle Records der Runden 1-4; Lesekopf-Training {SET_LISTS[TRAIN_SET]} (jede "
                         f"{HOLDOUT_EVERY}. Datei nur Epochenwahl), Pruefung {SET_LISTS[TEST_SET]}; je Zustand 24 "
                         "Linien (Spalten, Reihen; eigen, Gegner), nur im Zustand noch nicht volle",
           "einheit": {"log_loss": "nat je Linien-Beobachtung", "gain": "Log-Verlust Zaehltabelle minus Lesekopf, "
                       "nat je Linien-Beobachtung; ci95 Datei-Bootstrap", "n_observations": "Zustand x offene Linie"},
           "verdict": verdict, "nets": nets, "point_sources": {s: point_sources(labs[s]) for s in labs},
           "lines_full_at_end": {s: float((labs[s]["fin"] == 6).mean()) for s in labs},
           "parts": part_meta,
           "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - c0, 1), "threads": THREADS,
                        "s_je_partie": None, "hinweis": "GEBREMST (CPU-Arena und GPU-Arbeiten liefen daneben); "
                        "Teil-Laufzeiten unter parts; das Werkzeug spielt keine Partien"}}
    out_path = _ROOT / args.out
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"Artefakt: {args.out} ({wall:.0f} s)", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
