# -*- coding: utf-8 -*-
"""Lesekopf-Vortest fuer Punkte je Spalte und Reihe (evaluations/PREREG_entity_line_points_probe.md).

Liest die Rumpfvektoren und Zeilen des Vortests (`line_completion_probe.py`, `logs/line_completion_probe_parts`)
und fragt: wie gut sagt ein Lesekopf die noch kommenden Legepunkte je Linie vorher, verglichen mit einer
Zaehltabelle aus Runde, Linie und Fuellstand? Dazu die Gegenprobe par.5 (Ziel "voll am Partieende" gegen
die Tabelle, die die Linie kennt). Das Werkzeug wertet kein Netz aus und spielt keine Partien.
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import time
from collections import OrderedDict
from datetime import datetime
from pathlib import Path

import numpy as np

_ROOT = Path(__file__).resolve().parents[2]
for _p in (str(_ROOT), str(_ROOT / "engine" / "py"), str(_ROOT / "tools"), str(_ROOT / "tools" / "probes")):
    if _p not in sys.path:
        sys.path.insert(0, _p)

import line_completion_probe as lcp  # noqa: E402

PREREG = "evaluations/PREREG_entity_line_points_probe.md"
N_LINES = lcp.N_LINES
BLOCKS = ("ego_columns", "ego_rows", "opp_columns", "opp_rows")

# ---------------------------------------------------------------------------
# Reine Bausteine (tools/tests/test_line_points_probe.py)
# ---------------------------------------------------------------------------


def step_line_points(records: list) -> np.ndarray:
    """Je Record einer Partie [n, 2, 12]: Legepunkte des Uebergangs i -> i+1 je Spieler (Spalten 6, Reihen 6);
    die letzte Zeile ist 0."""
    step = np.zeros((len(records), 2, 12), dtype=np.int64)
    for i, (a, b) in enumerate(zip(records[:-1], records[1:])):
        for p in (0, 1):
            f0, _ = lcp.filled_grid(a["state"]["players"][p])
            f1, sp = lcp.filled_grid(b["state"]["players"][p])
            if (f1 & ~f0).any():
                pts = lcp.placement_points(f0, f1, sp)
                step[i, p, :6], step[i, p, 6:] = pts["col"], pts["row"]
    return step


def by_record_player(records: list, per_player: np.ndarray) -> np.ndarray:
    """[n, 2, 12] je Spieler -> [n, 24] aus Sicht des Record-Spielers (eigen 12, Gegner 12)."""
    out = np.empty((len(records), N_LINES), dtype=np.int16)
    for i, rec in enumerate(records):
        p = rec["player"]
        out[i, :12], out[i, 12:] = per_player[i, p], per_player[i, 1 - p]
    return out


def future_line_points(records: list) -> np.ndarray:
    """Je Record einer Partie [n, 24]: Legepunkte, die jede Linie ab diesem Record bis zum Partieende noch
    einbringt, aus Sicht des Record-Spielers (eigene Spalten, eigene Reihen, Gegner Spalten, Gegner Reihen)."""
    n = len(records)
    future = step_line_points(records)[::-1].cumsum(axis=0)[::-1]   # Summe der Uebergaenge j >= i
    out = np.empty((n, N_LINES), dtype=np.int16)
    for i, rec in enumerate(records):
        p = rec["player"]
        out[i, :12], out[i, 12:] = future[i, p], future[i, 1 - p]
    return out


def line_keys(rounds: np.ndarray, cur: np.ndarray, by_line: bool) -> np.ndarray:
    """Tabellenzelle [n, 24]: Runde (1-4) x Linie (24) oder Linienblock (4) x Fuellstand (0-6)."""
    unit = np.arange(N_LINES) if by_line else np.repeat(np.arange(4), 6)
    return ((rounds[:, None] - 1) * (N_LINES if by_line else 4) + unit[None, :]) * 7 + cur


def fit_mean_table(keys: np.ndarray, y: np.ndarray, size: int) -> np.ndarray:
    """Mittel je Zelle; leere Zellen bekommen das Gesamtmittel."""
    s = np.bincount(keys.ravel(), weights=y.ravel().astype(np.float64), minlength=size)
    n = np.bincount(keys.ravel(), minlength=size)
    return np.where(n > 0, s / np.maximum(n, 1), float(y.mean()))


def fit_rate_table(keys: np.ndarray, y: np.ndarray, mask: np.ndarray, size: int) -> np.ndarray:
    """Haeufigkeit je Zelle mit Laplace-Glaettung, nur maskierte Beobachtungen."""
    hit = np.bincount(keys[mask], weights=y[mask], minlength=size)
    n = np.bincount(keys[mask], minlength=size)
    return (hit + 1.0) / (n + 2.0)


def file_sums(values: np.ndarray, file_idx: np.ndarray, n_files: int) -> np.ndarray:
    return np.bincount(file_idx, weights=values.sum(axis=1), minlength=n_files)


# ---------------------------------------------------------------------------
# Ziele aus den Records, an den Zeilen des Vortests ausgerichtet
# ---------------------------------------------------------------------------


def build_points(set_name: str, lab: dict, out_path: Path) -> np.ndarray:
    if out_path.exists():
        with np.load(out_path) as z:
            return z["points"]
    from config import DATA_DIR
    from corpus_io import load_records_fh
    from round_block_probe import _files_in_data
    t0 = time.monotonic()
    files = _files_in_data(str(_ROOT / lcp.SET_LISTS[set_name]), DATA_DIR)
    names = [str(x) for x in lab["names"]]
    pts, cur, rnd, fidx = [], [], [], []
    for fi, f in enumerate(files):
        with open(f, "rb") as fh:
            records = load_records_fh(fh)
        games = OrderedDict()
        for i, rec in enumerate(records):
            games.setdefault(rec["game_id"], []).append(i)
        fp = np.zeros((len(records), N_LINES), dtype=np.int16)
        for ids in games.values():
            fp[np.array(ids)] = future_line_points([records[i] for i in ids])
        pts.append(fp)
        cur.append(np.stack([lcp.line_fills(r["state"], r["player"]) for r in records]))
        rnd.append(np.array([r["state"]["round"] for r in records]))
        fidx.append(np.full(len(records), names.index(os.path.basename(f))))
        if (fi + 1) % 20 == 0:
            print(f"   [{set_name}] Punkt-Ziele {fi + 1}/{len(files)}, {time.monotonic() - t0:.0f} s", flush=True)
    pts, cur, rnd, fidx = (np.concatenate(a) for a in (pts, cur, rnd, fidx))
    rows = lab["rows"]
    if rows.max() >= len(pts) or (cur[rows] != lab["cur"]).any() or (rnd[rows] != lab["rounds"]).any() \
            or (fidx[rows] != lab["file_idx"]).any():
        raise SystemExit(f"ABBRUCH: {set_name}: Records passen nicht zu den Zeilen des Vortests")
    out_path.parent.mkdir(parents=True, exist_ok=True)
    np.savez_compressed(out_path, points=pts[rows])
    return pts[rows]


# ---------------------------------------------------------------------------
# Lesekoepfe
# ---------------------------------------------------------------------------


def train_regression(x_tr, y_tr, x_ho, y_ho, hidden: int | None, label: str):
    """Wie `line_completion_probe.train_probe`, mit quadratischem Fehler auf standardisierten Zielen."""
    import torch
    torch.manual_seed(lcp.SEED)
    dev = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    width = x_tr.shape[1]
    net = (torch.nn.Linear(width, N_LINES) if hidden is None else
           torch.nn.Sequential(torch.nn.Linear(width, hidden), torch.nn.ReLU(), torch.nn.Linear(hidden, N_LINES)))
    net.to(dev)
    opt = torch.optim.Adam(net.parameters(), lr=lcp.LEARNING_RATE, weight_decay=1e-4)
    xt, yt, xh, yh = (torch.as_tensor(a, device=dev) for a in (x_tr, y_tr, x_ho, y_ho))
    best, best_state, best_epoch = float("inf"), None, 0
    gen = torch.Generator(device="cpu").manual_seed(lcp.SEED)
    for epoch in range(1, lcp.EPOCHS + 1):
        perm = torch.randperm(xt.shape[0], generator=gen).to(dev)
        for a in range(0, perm.numel(), lcp.BATCH):
            b = perm[a:a + lcp.BATCH]
            loss = ((net(xt[b]) - yt[b]) ** 2).mean()
            opt.zero_grad()
            loss.backward()
            opt.step()
        with torch.no_grad():
            ho = float(((net(xh) - yh) ** 2).mean())
        if ho < best:
            best, best_epoch = ho, epoch
            best_state = {k: v.clone() for k, v in net.state_dict().items()}
        if epoch - best_epoch >= lcp.PATIENCE:
            print(f"      {label} Stillstand, Ende nach Epoche {epoch} (beste {best:.4f} in {best_epoch})", flush=True)
            break
        if epoch % 5 == 0:
            print(f"      {label} Epoche {epoch}, Rueckhalt {ho:.4f} (beste {best:.4f} in {best_epoch})", flush=True)
    net.load_state_dict(best_state)
    return net, best_epoch


def predict_raw(net, x) -> np.ndarray:
    import torch
    dev = next(net.parameters()).device
    with torch.no_grad():
        return np.concatenate([net(torch.as_tensor(x[a:a + 16384], device=dev)).cpu().numpy()
                               for a in range(0, x.shape[0], 16384)])


def analyse_net(net: str, parts_dir: Path, labs: dict, points: dict) -> dict:
    tr, te = labs[lcp.TRAIN_SET], labs[lcp.TEST_SET]
    x_tr = np.load(parts_dir / f"{net}_{lcp.TRAIN_SET}.npy").astype(np.float32)
    x_te = np.load(parts_dir / f"{net}_{lcp.TEST_SET}.npy").astype(np.float32)
    mean, std = x_tr.mean(axis=0), x_tr.std(axis=0) + 1e-6
    x_tr, x_te = (x_tr - mean) / std, (x_te - mean) / std
    ho = tr["file_idx"] % lcp.HOLDOUT_EVERY == 0
    y_tr, y_te = points[lcp.TRAIN_SET].astype(np.float32), points[lcp.TEST_SET].astype(np.float32)
    ym, ys = y_tr.mean(axis=0), y_tr.std(axis=0) + 1e-6
    z_tr = (y_tr - ym) / ys
    n_files = len(te["names"])
    idx = np.random.default_rng(lcp.SEED).integers(0, n_files, size=(lcp.DRAWS, n_files))
    preds, epochs = {}, {}
    for label, hidden in (("linear", None), ("mlp", 256)):
        model, epochs[label] = train_regression(x_tr[~ho], z_tr[~ho], x_tr[ho], z_tr[ho], hidden, f"[{net}] {label}")
        preds[label] = predict_raw(model, x_te) * ys + ym
    for name, by_line in (("table_a", False), ("table_b", True)):
        size = 4 * (N_LINES if by_line else 4) * 7
        table = fit_mean_table(line_keys(tr["rounds"], tr["cur"], by_line), y_tr, size)
        preds[name] = table[line_keys(te["rounds"], te["cur"], by_line)]
    err = {k: (p - y_te) ** 2 for k, p in preds.items()}
    ones = np.ones_like(y_te)

    def gains(sel_rows, cols) -> dict:
        n = np.bincount(te["file_idx"][sel_rows], weights=ones[sel_rows][:, cols].sum(axis=1), minlength=n_files)
        fs = {k: file_sums(e[sel_rows][:, cols], te["file_idx"][sel_rows], n_files) for k, e in err.items()}
        mse = {k: float(v.sum() / n.sum()) for k, v in fs.items()}
        g_lin = lcp.bootstrap_gain(fs["table_b"], fs["linear"], n, idx)
        g_mlp = lcp.bootstrap_gain(fs["table_b"], fs["mlp"], n, idx)
        return {"n_observations": int(n.sum()), "mean_target": float(y_te[sel_rows][:, cols].mean()),
                "variance_target": float(y_te[sel_rows][:, cols].var()), "mse": mse,
                "gain_linear": g_lin, "gain_mlp": g_mlp,
                "gain_mlp_over_linear": lcp.bootstrap_gain(fs["linear"], fs["mlp"], n, idx),
                "share_removed_linear": g_lin["gain"] / mse["table_b"],
                "share_removed_mlp": g_mlp["gain"] / mse["table_b"]}

    all_rows, all_cols = np.ones(len(y_te), dtype=bool), slice(0, N_LINES)
    res = gains(all_rows, all_cols)
    res["n_states"], res["files"] = int(len(y_te)), n_files
    res["verdict"] = lcp.read_rule(res["gain_linear"], res["gain_mlp"])
    res["by_block"] = {b: gains(all_rows, slice(i * 6, i * 6 + 6)) for i, b in enumerate(BLOCKS)}
    res["by_round"] = {int(r): gains(te["rounds"] == r, all_cols) for r in lcp.ROUNDS}
    res["probe_epochs"] = epochs

    # Gegenprobe par.5: "voll am Partieende", linearer Lesekopf gegen Tabelle B
    yc_tr, mc_tr = lcp.targets_and_mask(tr)
    yc_te, mc_te = lcp.targets_and_mask(te)
    model, ep = lcp.train_probe(x_tr[~ho], yc_tr[~ho], mc_tr[~ho], x_tr[ho], yc_tr[ho], mc_tr[ho], None,
                                f"[{net}] voll linear")
    p_lin = lcp.predict(model, x_te)[:, :N_LINES]
    y, m = yc_te[:, :N_LINES], mc_te[:, :N_LINES]
    check = {"probe_epoch": ep, "n_observations": int(m.sum())}
    fs = {"linear": file_sums(lcp.log_loss_rows(p_lin, y) * m, te["file_idx"], n_files)}
    for name, by_line in (("table_a", False), ("table_b", True)):
        size = 4 * (N_LINES if by_line else 4) * 7
        table = fit_rate_table(line_keys(tr["rounds"], tr["cur"], by_line), yc_tr[:, :N_LINES], mc_tr[:, :N_LINES], size)
        fs[name] = file_sums(lcp.log_loss_rows(table[line_keys(te["rounds"], te["cur"], by_line)], y) * m,
                             te["file_idx"], n_files)
    n = np.bincount(te["file_idx"], weights=m.sum(axis=1), minlength=n_files)
    check["log_loss"] = {k: float(v.sum() / n.sum()) for k, v in fs.items()}
    check["gain_linear_over_table_b"] = lcp.bootstrap_gain(fs["table_b"], fs["linear"], n, idx)
    check["holds"] = check["gain_linear_over_table_b"]["ci95"][0] > 0
    res["full_final_check"] = check
    return res


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--out", default="evaluations/artifacts/line_points_probe_g4-b01.json")
    ap.add_argument("--parts-dir", default="logs/line_completion_probe_parts")
    args = ap.parse_args()
    t0, c0 = time.monotonic(), time.process_time()
    print(f"== line_points_probe ({PREREG}), Start {datetime.now():%Y-%m-%d %H:%M:%S}", flush=True)
    parts_dir = _ROOT / args.parts_dir
    labs, points = {}, {}
    for set_name in (lcp.TRAIN_SET, lcp.TEST_SET):
        with np.load(parts_dir / f"labels_{set_name}.npz") as z:
            labs[set_name] = {k: z[k] for k in z.files}
        points[set_name] = build_points(set_name, labs[set_name], parts_dir / f"points_{set_name}.npz")
        print(f"   [{set_name}] {len(points[set_name]):,} Zustaende, Ziele ausgerichtet", flush=True)
    import torch
    torch.set_num_threads(lcp.THREADS)
    nets = {net: analyse_net(net, parts_dir, labs, points) for net in lcp.NET_NAMES}
    v = [nets[n]["verdict"] for n in lcp.NET_NAMES]
    verdict = v[0] if len(set(v)) == 1 else "uneinheitlich: " + " / ".join(v)
    for n in lcp.NET_NAMES:
        r = nets[n]
        print(f"   {n}: Fehler Tabelle A {r['mse']['table_a']:.3f}, B {r['mse']['table_b']:.3f}, linear "
              f"{r['mse']['linear']:.3f}, Zwischenschicht {r['mse']['mlp']:.3f}; Gewinn linear "
              f"{r['gain_linear']['gain']:+.3f} {r['gain_linear']['ci95']}; Gegenprobe voll: "
              f"{r['full_final_check']['log_loss']}", flush=True)
    print(f"   VERDIKT: {verdict}", flush=True)
    wall = time.monotonic() - t0
    out = {"tool": "tools/probes/line_points_probe.py", "prereg": PREREG,
           "created": datetime.now().isoformat(timespec="seconds"),
           "grundmenge": f"alle Records der Runden 1-4; Lesekopf-Training {lcp.SET_LISTS[lcp.TRAIN_SET]} (jede "
                         f"{lcp.HOLDOUT_EVERY}. Datei nur Epochenwahl), Pruefung {lcp.SET_LISTS[lcp.TEST_SET]}; je "
                         "Zustand 24 Linien (Spalten, Reihen; eigen, Gegner), alle",
           "einheit": {"mse": "Punkte^2 je Linien-Beobachtung", "gain": "Fehler Tabelle B minus Lesekopf; ci95 "
                       "Datei-Bootstrap", "n_observations": "Zustand x Linie",
                       "full_final_check": "nat je Beobachtung (Zustand x offene Linie)"},
           "verdict": verdict, "nets": nets,
           "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - c0, 1),
                        "threads": lcp.THREADS, "s_je_partie": None,
                        "hinweis": "GEBREMST (GPU-Training der Kette g4-b15/b16 lief daneben); das Werkzeug "
                                   "spielt keine Partien"}}
    out_path = _ROOT / args.out
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"Artefakt: {args.out} ({wall:.0f} s)", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
