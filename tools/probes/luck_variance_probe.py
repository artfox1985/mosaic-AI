"""Varianz-Sonde fuer glueckbereinigte Value-Ziele (PREREG_luck_adjusted_value_targets.md par.4-6).

Je Partie und Rundenuebergang r -> r+1 (r = 1..4):
  1. Vorzustand = letzter Record der Runde r mit phase == "tiling";
     `mosaic_rust.autoplay_to_next_round_and_resample_json` spult ihn deterministisch bis vor
     den letzten EndTiling vor und zieht K Neubefuellungen.
  2. Echte Folgestellung = erster Record der Runde r+1.
  3. luck_r = V(echt) - Mittel_k V(Stichprobe k), Perspektive Spieler 0, roher Netzwert ohne Suche
     (Value-Kopf tanh-Skala; Punktekopf in Punkten ueber `points_to_pts`).

Tragende Kennzahl: R2_z = 1 - Var(z - L) / Var(z), L = Summe_r luck_r, z aus `winner`
(+1 / -1 / 0, Sicht Spieler 0). n = Partien, deren vier Anker gruen sind.

Gegenproben (par.5): (a) Anker: `players` jeder Stichprobe gleich `players` des echten
Folge-Records (der deterministische Teil des Uebergangs), gleiche Seite am Zug;
(b) Mittel(luck_r) je Runde mit 95-%-Intervall; (c) R2 mit den ersten 8 statt aller K Stichproben
auf den ersten `--k-check-games` Partien.

Aufruf (aus der Repo-Wurzel, ohne Pipe):
    python -X utf8 -u tools/probes/luck_variance_probe.py --max-games 20 --out evaluations/artifacts/luck_variance_probe_smoke.json
"""
from __future__ import annotations

import argparse
import glob
import json
import math
import os
import sys
import time
from collections import OrderedDict

import numpy as np
import torch

HERE = os.path.dirname(os.path.abspath(__file__))
TOOLS = os.path.dirname(HERE)
ROOT = os.path.dirname(TOOLS)
sys.path.insert(0, TOOLS)
sys.path.insert(0, ROOT)

for _stream in (sys.stdout, sys.stderr):
    if hasattr(_stream, "reconfigure"):
        _stream.reconfigure(encoding="utf-8", errors="replace")

import mosaic_rust  # noqa: E402
from r5_value_calibration import (  # noqa: E402
    load_torch_model, points_to_pts, _model_plane_channels,
)
from neural_net import state_to_tensor, state_to_planes  # noqa: E402
from corpus_io import load_records  # noqa: E402
from runtime_block import laufzeit_block  # noqa: E402

DEFAULT_GLOBS = [
    "data/selfplay_v34-b01-policy-s400_*.pkl",
    "data/selfplay_v34-b01-policy-s400-vol_*.pkl",
]
DEFAULT_MODEL = "models/alphazero_v35-b16_brierbest.pth"


def batch_values(model, encoder: str, states: list) -> tuple[np.ndarray, np.ndarray]:
    """Roher (value, points) je Zustand, tanh-Skala, Sicht des jeweiligen `current_player`.
    Gleiche Rechnung wie `r5_value_calibration.raw_value_points_torch`, nur gestapelt."""
    x_flat = torch.stack([state_to_tensor(s) for s in states])
    with torch.no_grad():
        if encoder == "2d":
            x_planes = torch.stack([state_to_planes(s) for s in states])
            want = _model_plane_channels(model)
            if want is not None and want < x_planes.shape[1]:
                x_planes = x_planes[:, :want, :, :]
            out = model(x_planes, x_flat)
        else:
            out = model(x_flat)
    from neural_net import named_outputs  # K7: per Name statt Index
    heads = named_outputs(model, out)
    return (heads["value"].reshape(-1).numpy().astype(np.float64),
            heads["points"].reshape(-1).numpy().astype(np.float64))


def to_p0(values: np.ndarray, current_players: list) -> np.ndarray:
    sign = np.array([1.0 if cp == 0 else -1.0 for cp in current_players])
    return values * sign


def pts(p: np.ndarray) -> np.ndarray:
    return np.array([points_to_pts(float(x)) for x in p])


def iter_games(files: list):
    """(datei, game_id, records) je Partie, Reihenfolge der Datei."""
    for f in files:
        recs = load_records(f)
        games: "OrderedDict[str, list]" = OrderedDict()
        for r in recs:
            games.setdefault(r["game_id"], []).append(r)
        for gid, rs in games.items():
            yield f, gid, rs


# Abgeleitete Spielerfelder, die vom Fabrikinhalt abhaengen und sich darum zwischen Befuellungen
# rechtmaessig unterscheiden: beide aus `provocation::remaining_colors(state)`, das die Farben in
# den Fabriken zaehlt (provocation.rs:594, verwendet in serialize.rs:256-261).
FILL_DEPENDENT_PLAYER_FIELDS = {"cell_reachable_mask", "col_f_max"}


def players_differences(a: dict, b: dict) -> list:
    """Schluessel der `players`-Eintraege, in denen sich zwei Zustaende unterscheiden
    (ohne die befuellungsabhaengigen Felder)."""
    diffs = []
    for i, (pa, pb) in enumerate(zip(a["players"], b["players"])):
        for k in sorted((set(pa) | set(pb)) - FILL_DEPENDENT_PLAYER_FIELDS):
            if pa.get(k) != pb.get(k):
                diffs.append(f"p{i}.{k}")
    return diffs


def measure_game(model, encoder, rs, k, seed, game_index, k_check):
    out = {"luck_v": [None] * 4, "luck_p": [None] * 4, "luck_v8": [None] * 4,
           "anchor_ok": [False] * 4, "anchor_diffs": [None] * 4, "skip": [None] * 4}
    for r in range(1, 5):
        tiling = [x for x in rs if x["state"]["round"] == r and x["state"]["phase"] == "tiling"]
        nxt = [x for x in rs if x["state"]["round"] == r + 1]
        if not tiling or not nxt:
            out["skip"][r - 1] = "kein Tiling-Record" if not tiling else "kein Folge-Record"
            continue
        pre, real = tiling[-1]["state"], nxt[0]["state"]
        s = seed + 1000 * game_index + 100 * r
        try:
            res = json.loads(mosaic_rust.autoplay_to_next_round_and_resample_json(json.dumps(pre), k, s))
        except Exception as e:  # noqa: BLE001 -- Fehler je Uebergang zaehlen, nicht abbrechen
            out["skip"][r - 1] = f"autoplay: {e}"[:200]
            continue
        samples = res["samples"]
        diffs = sorted({d for smp in samples for d in players_differences(smp, real)})
        same_side = all(smp["current_player"] == real["current_player"] for smp in samples)
        out["anchor_ok"][r - 1] = (not diffs) and same_side
        out["anchor_diffs"][r - 1] = diffs if diffs else ([] if same_side else ["current_player"])

        states = samples + [real]
        v, p = batch_values(model, encoder, states)
        cps = [x["current_player"] for x in states]
        v0, p0 = to_p0(v, cps), pts(to_p0(p, cps))
        out["luck_v"][r - 1] = float(v0[-1] - v0[:-1].mean())
        out["luck_p"][r - 1] = float(p0[-1] - p0[:-1].mean())
        if k_check:
            out["luck_v8"][r - 1] = float(v0[-1] - v0[:8].mean())
    return out


def r2(target: np.ndarray, correction: np.ndarray) -> float:
    vt = float(np.var(target))
    return float("nan") if vt == 0 else 1.0 - float(np.var(target - correction)) / vt


def bootstrap_ci(fn, groups: list, n_boot: int, rng) -> list:
    """95-%-Intervall von fn(Indexliste) per Bootstrap ueber Gruppen (Partien oder Dateien)."""
    vals = []
    for _ in range(n_boot):
        pick = rng.integers(0, len(groups), len(groups))
        idx = [i for g in pick for i in groups[g]]
        vals.append(fn(np.array(idx)))
    return [float(np.nanpercentile(vals, 2.5)), float(np.nanpercentile(vals, 97.5))]


def summarize(games: list, n_boot: int, seed: int, k_check_games: int) -> dict:
    rng = np.random.default_rng(seed)
    ok = [g for g in games if all(g["anchor_ok"]) and all(x is not None for x in g["luck_v"])]
    n_tr = sum(1 for g in games for r in range(4) if g["luck_v"][r] is not None)
    n_tr_ok = sum(1 for g in games for r in range(4) if g["anchor_ok"][r])
    summary = {
        "n_partien_gesamt": len(games),
        "n_partien_alle_anker_gruen": len(ok),
        "anker_quote_uebergaenge": (n_tr_ok / n_tr) if n_tr else None,
        "n_uebergaenge_gemessen": n_tr,
    }
    diff_counts: dict = {}
    for g in games:
        for d in g["anchor_diffs"]:
            for key in (d or []):
                diff_counts[key] = diff_counts.get(key, 0) + 1
    summary["anker_abweichungen_je_feld"] = dict(sorted(diff_counts.items(), key=lambda kv: -kv[1]))
    skips: dict = {}
    for g in games:
        for sk in g["skip"]:
            if sk:
                key = sk.split(":")[0]
                skips[key] = skips.get(key, 0) + 1
    summary["uebersprungen"] = skips
    if len(ok) < 10:
        summary["hinweis"] = "zu wenige Partien mit gruenen Ankern fuer R2"
        return summary

    z = np.array([g["z"] for g in ok], dtype=np.float64)
    m = np.array([g["margin"] for g in ok], dtype=np.float64)
    lv = np.array([g["luck_v"] for g in ok], dtype=np.float64)
    lp = np.array([g["luck_p"] for g in ok], dtype=np.float64)
    L, LP = lv.sum(axis=1), lp.sum(axis=1)

    by_game = [[i] for i in range(len(ok))]
    file_groups: "OrderedDict[str, list]" = OrderedDict()
    for i, g in enumerate(ok):
        file_groups.setdefault(g["file"], []).append(i)
    by_file = list(file_groups.values())

    summary["R2_z"] = {
        "wert": r2(z, L),
        "ci95_partien": bootstrap_ci(lambda ix: r2(z[ix], L[ix]), by_game, n_boot, rng),
        "ci95_dateien": bootstrap_ci(lambda ix: r2(z[ix], L[ix]), by_file, n_boot, rng),
        "n": len(ok), "grundmenge": "Partien mit vier gruenen Ankern", "einheit": "erwartetes Ergebnis, Sicht Spieler 0",
    }
    summary["R2_margin"] = {
        "wert": r2(m, LP),
        "ci95_partien": bootstrap_ci(lambda ix: r2(m[ix], LP[ix]), by_game, n_boot, rng),
        "n": len(ok), "einheit": "Punkte (scores[0] - scores[1])",
    }
    beta = float(np.dot(L - L.mean(), z - z.mean()) / np.dot(L - L.mean(), L - L.mean()))
    summary["diagnose_ols_beta_z_auf_L"] = {
        "beta": beta, "R2_mit_beta": r2(z, beta * L),
        "hinweis": "nur Diagnose; die Leseregel gilt fuer beta = 1 (unverzerrt)",
    }
    summary["je_runde"] = []
    for r in range(4):
        mean_r = float(lv[:, r].mean())
        summary["je_runde"].append({
            "uebergang": f"{r + 1}->{r + 2}",
            "R2_z_allein": r2(z, lv[:, r]),
            "sd_luck_v": float(lv[:, r].std(ddof=1)),
            "mittel_luck_v": mean_r,
            "mittel_luck_v_ci95": bootstrap_ci(lambda ix, rr=r: float(lv[ix, rr].mean()), by_game, n_boot, rng),
            "sd_luck_punkte": float(lp[:, r].std(ddof=1)),
            "mittel_luck_punkte": float(lp[:, r].mean()),
        })
    sub = [g for g in ok[:k_check_games] if all(x is not None for x in g["luck_v8"])]
    if len(sub) >= 10:
        zs = np.array([g["z"] for g in sub])
        summary["gegenprobe_c_k8_gegen_k"] = {
            "n": len(sub),
            "R2_z_k_voll": r2(zs, np.array([sum(g["luck_v"]) for g in sub])),
            "R2_z_k8": r2(zs, np.array([sum(g["luck_v8"]) for g in sub])),
        }
    scores = np.array([g["scores"] for g in ok], dtype=np.float64)
    summary["standard_kennzahlen"] = {
        "eigene_punkte_mittel_je_seite": [float(scores[:, 0].mean()), float(scores[:, 1].mean())],
        "margin_mittel_sicht_p0": float(m.mean()), "margin_sd": float(m.std(ddof=1)),
        "siegquote_p0": float((z > 0).mean()),
        "entfallen": "Reihen-/Spalten-/Strafleistenauslastung, Punkte je Wertungsplatte: kein zweiter Arm (par.5)",
    }
    return summary


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--data-glob", action="append", default=None)
    ap.add_argument("--model", default=DEFAULT_MODEL)
    ap.add_argument("--k", type=int, default=32)
    ap.add_argument("--seed", type=int, default=20261121)
    ap.add_argument("--max-games", type=int, default=0, help="0 = alle")
    ap.add_argument("--k-check-games", type=int, default=200)
    ap.add_argument("--n-boot", type=int, default=2000)
    ap.add_argument("--progress-every", type=int, default=50)
    ap.add_argument("--out", default="evaluations/artifacts/luck_variance_probe.json")
    args = ap.parse_args()

    os.chdir(ROOT)
    globs = args.data_glob or DEFAULT_GLOBS
    files = sorted({f for gpat in globs for f in glob.glob(gpat)})
    print(f"[luck] {len(files)} Dateien, Modell {args.model}, K={args.k}", flush=True)
    model, encoder = load_torch_model(args.model)
    print(f"[luck] Encoder {encoder}, torch-Threads {torch.get_num_threads()}", flush=True)

    wall0, cpu0 = time.monotonic(), time.process_time()
    games, skipped_incomplete = [], 0
    for f, gid, rs in iter_games(files):
        if args.max_games and len(games) >= args.max_games:
            break
        if not all(x.get("completed") for x in rs):
            skipped_incomplete += 1
            continue
        w = rs[0].get("winner")
        z = 1.0 if w == 0 else (-1.0 if w == 1 else 0.0)
        sc = rs[0]["scores"]
        g = measure_game(model, encoder, rs, args.k, args.seed, len(games),
                         k_check=len(games) < args.k_check_games)
        g.update({"file": os.path.basename(f), "game_id": gid, "z": z, "scores": sc,
                  "margin": float(sc[0] - sc[1]), "tie_mirrored": rs[0].get("tie_mirrored")})
        games.append(g)
        if len(games) % args.progress_every == 0:
            el = time.monotonic() - wall0
            ok = sum(1 for x in games if all(x["anchor_ok"]))
            print(f"[luck] {len(games)} Partien, {ok} mit vier gruenen Ankern, {el:.0f} s "
                  f"({el / len(games):.2f} s/Partie)", flush=True)

    summary = summarize(games, args.n_boot, args.seed, args.k_check_games)
    summary["partien_unvollstaendig_uebersprungen"] = skipped_incomplete
    result = {
        "prereg": "evaluations/PREREG_luck_adjusted_value_targets.md",
        "args": vars(args), "dateien": len(files), "encoder": encoder,
        "summary": summary,
        "laufzeit": laufzeit_block(wall0, cpu_start=cpu0, threads=torch.get_num_threads(), n_games=len(games)),
        "partien": games,
    }
    os.makedirs(os.path.dirname(args.out), exist_ok=True)
    with open(args.out, "w", encoding="utf-8") as fh:
        json.dump(result, fh, ensure_ascii=False, indent=1)
    print(json.dumps(summary, ensure_ascii=False, indent=1)[:4000], flush=True)
    print(f"[luck] geschrieben: {args.out}", flush=True)


if __name__ == "__main__":
    main()
