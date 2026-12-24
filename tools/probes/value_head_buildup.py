# -*- coding: utf-8 -*-
"""tools/probes/value_head_buildup.py -- unterschaetzt der Wertkopf gut vorbereitete Bretter am
Rundenende? (evaluations/PREREG_entity_value_head_buildup.md, par.2 bis par.8.)

Offline: keine neuen Partien, kein Training. Je Netz und Val-Satz laeuft ein Unterprozess (Umgebung aus
dem Trainings-Manifest, wie value_residual_report.py), der je Partie und Runde 1-3 den Blattzustand der
Suche (erster Tiling-Record) mit dem Netz bewertet und die Aufbau-Masse vom Brett nach dem Tiling
(erster Record der Folgerunde) misst. Der Hauptprozess rechnet die Regressionen.

Aufruf (GPU, Minuten):
    python -X utf8 -u tools/probes/value_head_buildup.py
Artefakt: evaluations/artifacts/value_head_buildup_g4-b01.json
"""
from __future__ import annotations

import argparse
import json
import math
import os
import re
import subprocess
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

PREREG = "evaluations/PREREG_entity_value_head_buildup.md"
NET_NAMES = ("g4-b01s1", "g4-b01s2")
SET_LISTS = {"g4val": "data/window_entity_g4_val.txt", "g3val": "data/window_entity_g3_val.txt"}
ROUNDS = (1, 2, 3)
MEASURES = ("connected", "open_h", "open_v", "anchored_lines")
Z_PRIMARY = 2.394        # Bonferroni 0,05/3, zweiseitig (par.6)
Z_SINGLE = 2.865         # Bonferroni 0,05/12
Z_POWER = 0.842          # 80 Prozent Trennschaerfe
SESOI = 1.0              # Punkte Endmarge je SD von K (par.5)
THREADS = 4

# ---------------------------------------------------------------------------
# Reine Bausteine (tools/tests/test_value_head_buildup.py)
# ---------------------------------------------------------------------------


def board_from_state_player(player: dict) -> tuple[np.ndarray, np.ndarray, dict]:
    """(filled[6,6], open[6,6], accepts{(r,c): (typ, farbe)}) aus `dome_grid` eines Spielers.
    Zuordnung Slot/Feld -> Raster wie engine/src/board.rs `cell_to_dome_space`."""
    filled = np.zeros((6, 6), dtype=bool)
    open_ = np.zeros((6, 6), dtype=bool)
    accepts: dict = {}
    for sr, row in enumerate(player["dome_grid"]):
        for sc, slot in enumerate(row):
            if not slot:
                continue
            for si, sp in enumerate(slot["spaces"]):
                r, c = sr * 2 + si // 2, sc * 2 + si % 2
                if sp["filled"] is not None:
                    filled[r, c] = True
                elif not sp["locked"]:
                    open_[r, c] = True
                    accepts[(r, c)] = (sp["type"], sp["color"])
    return filled, open_, accepts


def has_neighbor(filled: np.ndarray, direction: str) -> np.ndarray:
    """Je Feld: liegt ein belegter Nachbar in dieser Richtung ("h" links/rechts, "v" oben/unten)?"""
    out = np.zeros_like(filled)
    if direction == "h":
        out[:, 1:] |= filled[:, :-1]
        out[:, :-1] |= filled[:, 1:]
    else:
        out[1:, :] |= filled[:-1, :]
        out[:-1, :] |= filled[1:, :]
    return out


def measures_from_board(filled: np.ndarray, open_: np.ndarray, accepts: dict, lines: list) -> dict:
    """Die vier Masse eines Bretts (Prereg par.3). `lines`: je Musterreihe (tiles-Anzahl, capacity,
    farbe); angefangen = 0 < Anzahl < capacity."""
    hn, vn = has_neighbor(filled, "h"), has_neighbor(filled, "v")
    anchored = 0
    for i, (n, cap, color) in enumerate(lines):
        if not (0 < n < cap):
            continue
        for c in range(6):
            if not open_[i, c] or not (hn[i, c] or vn[i, c]):
                continue
            typ, req = accepts[(i, c)]
            if typ == "WILD" or (typ == "NORMAL" and req == color):
                anchored += 1
                break
    return {"connected": int((filled & (hn | vn)).sum()), "open_h": int((open_ & hn).sum()),
            "open_v": int((open_ & vn).sum()), "anchored_lines": anchored,
            "stones": int(filled.sum())}


def measures_from_state(state: dict, player: int) -> dict:
    """Masse eigen minus Gegner aus Sicht `player`."""
    both = []
    for p in (player, 1 - player):
        pl = state["players"][p]
        lines = [(len(row["tiles"]), row["capacity"], row["color"]) for row in pl["pattern_lines"]]
        both.append(measures_from_board(*board_from_state_player(pl), lines))
    return {k: both[0][k] - both[1][k] for k in both[0]}


def round_end_records(records: list) -> list:
    """Je Partie und Runde 1-3: (runde, index_blatt, index_folgerunde) im Record-Verzeichnis.
    Blatt = erster Record mit phase 'tiling' der Runde; Folge = erster Record der Runde r+1.
    Partien ohne eines von beiden fallen fuer diese Runde heraus."""
    first_tiling: dict = {}
    first_of_round: dict = {}
    for i, rec in enumerate(records):
        st = rec["state"]
        key = (rec["game_id"], st["round"])
        first_of_round.setdefault(key, i)
        if st["phase"] == "tiling":
            first_tiling.setdefault(key, i)
    out = []
    for (game, r), i in first_tiling.items():
        j = first_of_round.get((game, r + 1))
        if r in ROUNDS and j is not None:
            out.append((r, i, j))
    return out


def ols_cluster(y: np.ndarray, x_cols: list, cluster: np.ndarray) -> dict:
    """OLS mit Achsenabschnitt; CR1-clusterrobuste Standardfehler. Rueckgabe beta/se je Spalte
    (Index 0 = Achsenabschnitt)."""
    X = np.column_stack([np.ones_like(y)] + list(x_cols))
    n, k = X.shape
    xtx_inv = np.linalg.pinv(X.T @ X)
    beta = xtx_inv @ (X.T @ y)
    e = y - X @ beta
    groups = np.unique(cluster, return_inverse=True)[1]
    g = int(groups.max()) + 1
    scores = np.zeros((g, k))
    np.add.at(scores, groups, X * e[:, None])
    c = g / (g - 1) * (n - 1) / (n - k)
    cov = c * xtx_inv @ (scores.T @ scores) @ xtx_inv
    return {"beta": beta, "se": np.sqrt(np.diag(cov)), "n": n, "clusters": g}


def standardize(x: np.ndarray, strata: np.ndarray) -> np.ndarray:
    """x durch seine Standardabweichung je Schicht (Satz); ohne Zentrierung (Achsenabschnitt
    und Satz-Dummy tragen das Niveau)."""
    out = np.asarray(x, dtype=np.float64).copy()
    for s in np.unique(strata):
        m = strata == s
        sd = out[m].std()
        out[m] = out[m] / sd if sd > 0 else 0.0
    return out


def composite(diffs: dict, strata: np.ndarray) -> np.ndarray:
    """K (par.3): Mittel der vier standardisierten Differenzen, danach auf SD 1."""
    z = np.mean([standardize(diffs[m], strata) for m in MEASURES], axis=0)
    return standardize(z, strata)


def slope_report(y, x, pred, m_now, cluster, strata, extra=None, z=Z_PRIMARY) -> dict:
    """Steigung von y auf x mit Vorhersage und Punktestand als Kontrolle (par.4)."""
    cols = [x, pred, m_now] + list(extra or [])
    for s in np.unique(strata)[1:]:
        cols.append((strata == s).astype(np.float64))
    fit = ols_cluster(np.asarray(y, dtype=np.float64), cols, cluster)
    b, se = float(fit["beta"][1]), float(fit["se"][1])
    return {"slope": b, "se": se, "lo": b - z * se, "hi": b + z * se, "z": z,
            "mde": (z + Z_POWER) * se, "n": fit["n"], "files": fit["clusters"]}


# -- Gegenprobe Claude-Partien ------------------------------------------------

TILE_LINE = re.compile(r"^\[R(\d)\] 🎯 (\S+?): \+\d+ Pkt \(Reihe (\d) → Kuppel (\d)/(\d) - (.+)\)$")
SPECIAL_LINE = re.compile(r"^\[R(\d)\] ⭐ (\S+?): \+(\d+) Spezial-Punkte")
PLATE_LINE = re.compile(r"^\[R(\d)\] (\S+?): (?:Kachel|Startkachel) \d+ → (?:Slot )?\((\d),(\d)\)")


def run_text(filled: np.ndarray, r: int, c: int) -> str:
    """Wertungstext der Engine (round_end.rs `score_placed_tile`) fuer ein eben gelegtes Feld."""
    def run(dr, dc):
        n = 1
        for s in (1, -1):
            rr, cc = r + s * dr, c + s * dc
            while 0 <= rr < 6 and 0 <= cc < 6 and filled[rr, cc]:
                n += 1
                rr, cc = rr + s * dr, cc + s * dc
        return n
    h, v = run(0, 1), run(1, 0)
    if h == 1 and v == 1:
        return "alleinstehend"
    parts = ([f"{h} horizontal"] if h > 1 else []) + ([f"{v} vertikal"] if v > 1 else [])
    return " + ".join(parts)


def reconstruct_boards(events: list, final_filled: np.ndarray, special: np.ndarray) -> list | None:
    """Belegte Felder nach jeder Runde aus den Wertungszeilen: events = [(runde, zeile0, slot_sc,
    text)] bzw. (runde, "special", zeile0). Das Feld innerhalb des Slots wird durch Ruecksetzen so
    gewaehlt, dass jeder Wertungstext stimmt und am Ende genau `final_filled` liegt.
    Rueckgabe: je Ereignis (runde, r, c) oder None, wenn keine Belegung passt."""
    filled = np.zeros((6, 6), dtype=bool)
    placed: list = []

    def step(k: int) -> bool:
        if k == len(events):
            return bool((filled == final_filled).all())
        ev = events[k]
        rnd = ev[0]
        if ev[1] == "special":
            r = ev[2]
            cands = [(r, c) for c in range(6) if special[r, c] and final_filled[r, c] and not filled[r, c]
                     and filled[r // 2 * 2:r // 2 * 2 + 2, c // 2 * 2:c // 2 * 2 + 2].sum() == 3]
            text = None
        else:
            _, r, sc, text = ev
            cands = [(r, c) for c in (2 * sc, 2 * sc + 1)
                     if final_filled[r, c] and not filled[r, c] and not special[r, c]]
        for r, c in cands:
            filled[r, c] = True
            if text is None or run_text(filled, r, c) == text:
                placed.append((rnd, r, c))
                if step(k + 1):
                    return True
                placed.pop()
            filled[r, c] = False
        return False

    return placed if step(0) else None


def claude_game_counts(game_dir: Path) -> dict | None:
    """Masse connected/open_h/open_v je Runde 1-3, Claude minus KI, aus Endzustand und Log."""
    man = json.loads((game_dir / "manifest.json").read_text(encoding="utf-8"))
    state = json.loads((game_dir / ".state_exact.json").read_text(encoding="utf-8"))
    log = (game_dir / "game.log").read_text(encoding="utf-8").splitlines()
    out = {}
    boards = {}
    for p, name in enumerate(man["names"]):
        grid = state["players"][p]["dome_grid"]
        final = np.zeros((6, 6), dtype=bool)
        special = np.zeros((6, 6), dtype=bool)
        exists = np.zeros((6, 6), dtype=bool)
        for sr in range(3):
            for sc in range(3):
                if not grid[sr][sc]:
                    continue
                for si, sp in enumerate(grid[sr][sc]["spaces"]):
                    r, c = sr * 2 + si // 2, sc * 2 + si % 2
                    exists[r, c] = True
                    final[r, c] = sp["filled"] is not None
                    special[r, c] = sp["type"] == "SPECIAL"
        events, plates = [], []
        for line in log:
            m = TILE_LINE.match(line)
            if m and m.group(2) == name:
                events.append((int(m.group(1)), int(m.group(3)) - 1, int(m.group(5)) - 1, m.group(6)))
                continue
            m = SPECIAL_LINE.match(line)
            if m and m.group(2) == name:
                events.append((int(m.group(1)), "special", int(m.group(3)) - 1))
                continue
            m = PLATE_LINE.match(line)
            if m and m.group(2) == name:
                plates.append((int(m.group(1)), int(m.group(3)), int(m.group(4))))
        placed = reconstruct_boards(events, final, special)
        if placed is None:
            return None
        boards[p] = (placed, plates, exists, special)
    me = man["me"]
    for r in ROUNDS:
        vals = []
        for p in (me, 1 - me):
            placed, plates, exists, special = boards[p]
            filled = np.zeros((6, 6), dtype=bool)
            for rnd, rr, cc in placed:
                if rnd <= r:
                    filled[rr, cc] = True
            have = np.zeros((6, 6), dtype=bool)
            for rnd, sr, sc in plates:
                if rnd <= r:
                    have[2 * sr:2 * sr + 2, 2 * sc:2 * sc + 2] = True
            open_ = have & exists & ~filled & ~special
            vals.append(measures_from_board(filled, open_, {}, []))
        out[r] = {k: vals[0][k] - vals[1][k] for k in ("connected", "open_h", "open_v", "stones")}
    return out


# ---------------------------------------------------------------------------
# Unterprozess: ein Netz, ein Val-Satz
# ---------------------------------------------------------------------------

def eval_part(net: str, set_name: str, part_out: str, batch_size: int) -> int:
    t0, c0 = time.monotonic(), time.process_time()
    from value_residual_report import NETS, resolve_manifest
    spec = dict(NETS[net])
    spec["manifest"] = resolve_manifest(spec["manifest"])
    from checkpoint_val_eval import file_row_ranges, resolve_env_and_recipe
    env_report, _, _, manifest = resolve_env_and_recipe(
        SimpleNamespace(train_manifest=str(_ROOT / spec["manifest"]), margin_fields=True))
    from round_block_probe import _files_in_data, recipe_settings
    st = recipe_settings(str(_ROOT / spec["recipe"]), spec["recipe_class"], manifest)
    import torch
    torch.set_num_threads(THREADS)
    import corpus_dataset
    from config import DATA_DIR, MARGIN_UTILITY_K
    from corpus_io import load_records_fh
    from neural_net import build_model_from_checkpoint, named_outputs, unpack_planes_batch

    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    ckpt = torch.load(_ROOT / f"models/alphazero_{net}.pth", map_location="cpu", weights_only=False)
    model, _ = build_model_from_checkpoint(ckpt, model_overrides={"margin_round_blocks": "leaf"})
    if int(model.input_size) != spec["expected_input_size"] or int(model.margin_residual) != 1:
        raise SystemExit(f"ABBRUCH: Breite {model.input_size} / margin_residual {model.margin_residual}")
    model.to(device).eval()

    val_files = _files_in_data(str(_ROOT / SET_LISTS[set_name]), DATA_DIR)
    dsv = corpus_dataset.MosaicDataset(str(DATA_DIR), files=val_files,
                                       value_target_variant=st["value_target_variant"], encoder="2d")
    ranges, align = file_row_ranges(
        val_files, dsv, {"value_target_variant": st["value_target_variant"], "encoder": "2d"}, DATA_DIR)
    path_of = {os.path.basename(f): f for f in val_files}
    vrounds = dsv.rounds.view(-1).long().numpy()
    vout = dsv.wdl_outcome.view(-1).float().numpy().astype(np.float64)
    vm_eff = dsv.margin_eff_final.view(-1).double().numpy()
    vm_now = dsv.margin_now.view(-1).double().numpy()
    vvw = (dsv.value_weights.view(-1).float().numpy() if dsv.value_weights is not None
           else np.ones(len(dsv), dtype=np.float32))
    print(f"   [{net}/{set_name}] {len(val_files)} Dateien, {len(dsv):,} Zeilen, "
          f"{time.monotonic() - t0:.0f} s", flush=True)

    rows: list = []
    for fi, (name, a, b) in enumerate(ranges):
        with open(path_of[name], "rb") as fh:
            records = load_records_fh(fh)
        if len(records) != b - a:
            raise SystemExit(f"ABBRUCH: {name}: {len(records)} Records, {b - a} Cache-Zeilen")
        rounds_pkl = np.array([r["state"]["round"] for r in records])
        if (rounds_pkl != vrounds[a:b]).any():
            raise SystemExit(f"ABBRUCH: {name}: Runde der Records weicht vom Cache ab")
        for r, i, j in round_end_records(records):
            leaf, nxt = records[i], records[j]
            p = leaf["player"]
            if leaf["state"]["current_player"] != p:
                raise SystemExit(f"ABBRUCH: {name}: Record-Spieler ist nicht am Zug")
            rows.append({"file": fi, "round": r, "leaf": a + i, "nxt": a + j,
                         "same_mover": 1.0 if nxt["player"] == p else -1.0,
                         **measures_from_state(nxt["state"], p)})
        if (fi + 1) % 20 == 0:
            print(f"   [{net}/{set_name}] Records {fi + 1}/{len(ranges)}, "
                  f"{time.monotonic() - t0:.0f} s", flush=True)

    all_rows = np.array([r["leaf"] for r in rows] + [r["nxt"] for r in rows], dtype=np.int64)
    n_all = all_rows.size
    e_margin, eu, pw, m_flat = (np.empty(n_all) for _ in range(4))
    ks = model.margin_k_range.double().cpu().numpy()
    with torch.no_grad():
        for a in range(0, n_all, batch_size):
            batch = dsv.get_batch(torch.as_tensor(all_rows[a:a + batch_size], dtype=torch.long))
            planes, states = batch[0], batch[1]
            if dsv.bitpacked:
                planes = unpack_planes_batch(planes)
            planes, states = planes.to(device).float(), states.to(device).float()
            heads = named_outputs(model, model(planes, states))
            k = slice(a, a + planes.shape[0])
            now = model.margin_now_from_flat(states).double().view(-1).cpu().numpy()
            probs = torch.softmax(heads["margin_leaf_logits"].double(), dim=-1).cpu().numpy()
            e_margin[k] = now + probs @ ks
            eu[k] = heads["value_eu"].double().view(-1).cpu().numpy() - 0.5
            pw[k] = heads["value_p"].double().view(-1).cpu().numpy()
            m_flat[k] = now
            # Kontrolle: E[u] aus denselben Logits muss value_eu treffen (sonst falsche Logits fuer E[M])
            x = now[:, None] + ks[None, :]
            eu_check = (probs / (1.0 + np.exp(-MARGIN_UTILITY_K * x))).sum(axis=1) - 0.5
            if np.abs(eu_check - eu[k]).max() > 1e-3:
                raise SystemExit("ABBRUCH: E[u] aus margin_leaf_logits weicht von value_eu ab")
    n = len(rows)
    leaf = np.array([r["leaf"] for r in rows])
    nxt = np.array([r["nxt"] for r in rows])
    m_star = vm_eff[leaf]
    ok = (vout[leaf] >= 0) & (vvw[leaf] > 0) & np.isfinite(m_star)
    ok_next = ok & (vout[nxt] >= 0) & (vvw[nxt] > 0)
    flip = np.array([r["same_mover"] for r in rows])
    out = {
        "file_idx": np.array([r["file"] for r in rows]), "round": np.array([r["round"] for r in rows]),
        "ok": ok, "ok_next": ok_next, "m_star": m_star, "outcome": vout[leaf], "m_now": vm_now[leaf],
        "e_margin": e_margin[:n], "eu": eu[:n], "p": pw[:n],
        "e_margin_next": flip * e_margin[n:],
        "m_now_dev": np.abs(m_flat[:n] - vm_now[leaf]),
        "u_real": 1.0 / (1.0 + np.exp(-MARGIN_UTILITY_K * m_star)) - 0.5,
    }
    for key in MEASURES + ("stones",):
        out[key] = np.array([r[key] for r in rows], dtype=np.float64)
    meta = {"net": net, "set": set_name, "train_manifest": spec["manifest"], "env": env_report,
            "val_files": [os.path.basename(f) for f in val_files], "alignment": align,
            "laufzeit": {"wanduhr_s": round(time.monotonic() - t0, 1),
                         "cpu_s": round(time.process_time() - c0, 1), "threads": THREADS,
                         "s_je_partie": None, "device": device.type}}
    Path(part_out).parent.mkdir(parents=True, exist_ok=True)
    np.savez_compressed(part_out, meta=json.dumps(meta), **out)
    print(f"   [{net}/{set_name}] {n} Rundenenden geschrieben ({time.monotonic() - t0:.0f} s)", flush=True)
    return 0


# ---------------------------------------------------------------------------
# Auswertung
# ---------------------------------------------------------------------------

def analyse_cell(parts: list, r: int) -> dict:
    """Alle Regressionen einer Runde fuer ein Netz; `parts` = ein Satz oder gepoolt (zwei Saetze)."""
    def take(key, mask_key="ok"):
        return np.concatenate([p[key][(p["round"] == r) & p[mask_key]] for p in parts])

    def clusters(mask_key="ok"):
        return np.concatenate([p["file_idx"][(p["round"] == r) & p[mask_key]] + 1000 * s
                               for s, p in enumerate(parts)])

    def strata(mask_key="ok"):
        return np.concatenate([np.full(int(((p["round"] == r) & p[mask_key]).sum()), s)
                               for s, p in enumerate(parts)])

    s, cl = strata(), clusters()
    pred, m_now = take("e_margin"), take("m_now")
    y = take("m_star") - pred
    diffs = {m: take(m) for m in MEASURES}
    k = composite(diffs, s)
    res = {"K": slope_report(y, k, pred, m_now, cl, s),
           "K_stones_control": slope_report(y, k, pred, m_now, cl, s, extra=[take("stones")]),
           "K_on_p": slope_report(take("outcome") - take("p"), k, pred, m_now, cl, s),
           "K_on_u": slope_report(take("u_real") - take("eu"), k, pred, m_now, cl, s),
           "single": {m: slope_report(y, standardize(diffs[m], s), pred, m_now, cl, s, z=Z_SINGLE)
                      for m in MEASURES},
           "sd": {m: float(diffs[m].std()) for m in MEASURES},
           "residual_mean": float(y.mean()), "residual_sd": float(y.std())}
    sn, cln = strata("ok_next"), clusters("ok_next")
    pred_n, m_now_n = take("e_margin_next", "ok_next"), take("m_now", "ok_next")
    k_n = composite({m: take(m, "ok_next") for m in MEASURES}, sn)
    res["K_next_round_state"] = slope_report(take("m_star", "ok_next") - pred_n, k_n, pred_n, m_now_n, cln, sn)
    return res


def verdict(cells: dict) -> dict:
    """Leseregel par.6."""
    per_round = {}
    for r in ROUNDS:
        conds = {
            "g4val_lo_above_0": all(cells[n]["g4val"][r]["K"]["lo"] > 0 for n in NET_NAMES),
            "g3val_slope_positive": all(cells[n]["g3val"][r]["K"]["slope"] > 0 for n in NET_NAMES),
            "next_state_positive": all(cells[n]["g4val"][r]["K_next_round_state"]["slope"] > 0 for n in NET_NAMES),
        }
        per_round[r] = {**conds, "A": all(conds.values()),
                        "pooled_hi_below_sesoi": all(cells[n]["pooled"][r]["K"]["hi"] < SESOI for n in NET_NAMES)}
    if any(v["A"] for v in per_round.values()):
        label = "A"
    elif all(v["pooled_hi_below_sesoi"] for v in per_round.values()):
        label = "B"
    else:
        label = "nicht entschieden"
    return {"label": label, "per_round": per_round}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--out", default="evaluations/artifacts/value_head_buildup_g4-b01.json")
    ap.add_argument("--parts-dir", default="logs/value_head_buildup_parts")
    ap.add_argument("--batch-size", type=int, default=2048)
    ap.add_argument("--reuse-parts", action="store_true")
    ap.add_argument("--eval-one", nargs=2, metavar=("NET", "SET"), help="intern: Unterprozess")
    ap.add_argument("--part-out")
    args = ap.parse_args()
    if args.eval_one:
        return eval_part(args.eval_one[0], args.eval_one[1], args.part_out, args.batch_size)

    t0, c0 = time.monotonic(), time.process_time()
    print(f"== value_head_buildup ({PREREG}), Start {datetime.now():%Y-%m-%d %H:%M:%S}", flush=True)
    parts, metas = {}, {}
    for net in NET_NAMES:
        for set_name in SET_LISTS:
            pp = _ROOT / args.parts_dir / f"{net}_{set_name}.npz"
            if not (args.reuse_parts and pp.exists()):
                env = {k: v for k, v in os.environ.items() if not k.startswith("MOSAIC_")}
                env.update({"OMP_NUM_THREADS": str(THREADS), "MKL_NUM_THREADS": str(THREADS),
                            "RAYON_NUM_THREADS": str(THREADS)})
                rc = subprocess.call([sys.executable, "-X", "utf8", "-u", __file__, "--eval-one", net, set_name,
                                      "--part-out", str(pp), "--batch-size", str(args.batch_size)],
                                     env=env, cwd=str(_ROOT))
                if rc != 0:
                    raise SystemExit(f"ABBRUCH: {net}/{set_name} mit Code {rc}")
            with np.load(pp) as z:
                parts[(net, set_name)] = {k: z[k] for k in z.files if k != "meta"}
                metas[f"{net}/{set_name}"] = json.loads(str(z["meta"]))

    cells: dict = {}
    for net in NET_NAMES:
        cells[net] = {s: {r: analyse_cell([parts[(net, s)]], r) for r in ROUNDS} for s in SET_LISTS}
        cells[net]["pooled"] = {r: analyse_cell([parts[(net, s)] for s in SET_LISTS], r) for r in ROUNDS}
    v = verdict(cells)
    for net in NET_NAMES:
        for s in ("g4val", "g3val", "pooled"):
            for r in ROUNDS:
                c = cells[net][s][r]["K"]
                print(f"   {net} {s} R{r}: K {c['slope']:+.2f} [{c['lo']:+.2f}, {c['hi']:+.2f}] "
                      f"Punkte/SD, n {c['n']}, MDE {c['mde']:.2f}", flush=True)
    print(f"   VERDIKT: {v['label']}", flush=True)

    games = {}
    for d in sorted((_ROOT / "evaluations" / "artifacts" / "claude_play").glob("g4p*")):
        if not d.is_dir():
            continue
        games[d.name] = claude_game_counts(d)
    n_ok = sum(1 for g in games.values() if g is not None)
    claude = {"games": games, "reconstructed": n_ok, "of": len(games),
              "mean": {r: {k: float(np.mean([g[r][k] for g in games.values() if g is not None]))
                           for k in ("connected", "open_h", "open_v", "stones")} for r in ROUNDS} if n_ok else None,
              "einheit": "Felder bzw. Steine, Claude minus KI, je Partie und Runde; nur Beschreibung (par.8)"}

    wall = time.monotonic() - t0
    out = {
        "tool": "tools/probes/value_head_buildup.py", "prereg": PREREG,
        "created": datetime.now().isoformat(timespec="seconds"),
        "grundmenge": "je Partie und Runde 1-3 der erste Tiling-Record (Blattzustand der Suche), Masse vom "
                      "Brett des ersten Records der Folgerunde, Spieler am Zug; Filter wdl_outcome >= 0, "
                      "value_weights > 0, M* endlich; Val-Listen " + ", ".join(SET_LISTS.values()),
        "einheit": {"slope": "Punkte Endmarge (K_on_p: Wahrscheinlichkeit, K_on_u: u) je SD des Masses",
                    "n": "Rundenenden (ein Zustand je Partie und Runde)",
                    "files": "Val-Dateien als Cluster"},
        "rule": {"z_primary": Z_PRIMARY, "z_single": Z_SINGLE, "sesoi_points_per_sd": SESOI},
        "verdict": v,
        "cells": cells,
        "claude_games": claude,
        "m_now_dev_max": float(max(p["m_now_dev"].max() for p in parts.values())),
        "parts": metas,
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - c0, 1),
                     "threads": THREADS, "s_je_partie": None,
                     "hinweis": "GEBREMST (CPU-Arena und GPU-Arbeiten liefen daneben); Teil-Laufzeiten unter parts; "
                                "s_je_partie null, das Werkzeug spielt keine Partien"},
    }
    out_path = _ROOT / args.out
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"Artefakt: {args.out} ({wall:.0f} s)", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
