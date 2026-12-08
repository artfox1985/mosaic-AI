#!/usr/bin/env python3
"""Versatz des Blattwerts je Runde mit Partie-Bootstrap aus einem checkpoint_val_eval-Dump.

Frage (PREREG_entity_leaf_value_calibration.md par.6.4, Feld "eigene Linie verrauscht"): ist der
Wert, den die Suche liest (`value_eu` im Dump; bei Netzen mit Rundenbloecken der Block der Runde),
fuer die Seite am Zug nach oben verschoben?

Grundmenge je Dump und Runde: Val-Zeilen mit mask_vw > 0, endlichem M*, margin_nll und value_eu
(dieselbe Auswahl wie tools/probes/leaf_value_round_scale_fit.py). Einheit: Zeile = Stellung.
  x = value_eu - 0,5 (Vorhersage, Nutzen-Skala, Sicht der Seite am Zug)
  y = u(M*) (Ziel, u aus tools/eu_offline_metric.py ueber round_seam_metric.utility)
Groessen je Runde: Mittel x, Mittel y, Mittel (x - y), OLS y auf x (Steigung, Achsenabschnitt).
Intervalle: 95 Prozent Perzentil-Bootstrap, Block = PARTIE (game_id aus den .pkl-Records).

Zuordnung Zeile -> Partie: die Zeilen einer Val-Datei stehen im Dump in Record-Reihenfolge der
.pkl (checkpoint_val_eval.file_row_ranges zaehlt Records je Datei). Das Skript prueft das je Zeile
an Runde (state.round) und Ausgang (winner == player) und bricht bei Rundenabweichung ab.

Aufruf:
    python -u tools/probes/value_offset_game_bootstrap.py \
        --dumps name_a=pfad_a.npz name_b=pfad_b.npz --out evaluations/artifacts/x.json
"""
import argparse
import json
import os
import sys
import time
from datetime import datetime
from pathlib import Path

import numpy as np

_ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(_ROOT / "tools"))
sys.path.insert(0, str(_ROOT))

from corpus_io import load_records_fh  # noqa: E402
from round_seam_metric import utility  # noqa: E402

ROUNDS = (1, 2, 3, 4, 5)
FIELDS = ("value_eu", "margin_eff_final", "margin_nll", "round", "mask_vw", "file_index",
          "file_names", "outcome")


def game_ids_for_dump(d, data_dir: Path):
    """Partie-Kennung je Dump-Zeile plus Abgleichsprotokoll (Runde, Ausgang)."""
    names = [str(x) for x in d["file_names"]]
    file_index = np.asarray(d["file_index"], dtype=np.int64)
    rounds = np.asarray(d["round"], dtype=np.int64)
    outcome = np.asarray(d["outcome"], dtype=np.float64)
    game_of_row = np.full(file_index.shape[0], -1, dtype=np.int64)
    gid_index = {}
    round_mismatch, outcome_mismatch, outcome_checked = 0, 0, 0
    for i, name in enumerate(names):
        rows = np.flatnonzero(file_index == i)
        if rows.size and not np.all(np.diff(rows) == 1):
            raise SystemExit(f"{name}: Zeilen der Datei nicht zusammenhaengend im Dump")
        with open(data_dir / name, "rb") as fh:
            recs = load_records_fh(fh)
        if len(recs) != rows.size:
            raise SystemExit(f"{name}: {len(recs)} Records, {rows.size} Dump-Zeilen")
        for j, rec in enumerate(recs):
            row = rows[j]
            gid = rec["game_id"]
            game_of_row[row] = gid_index.setdefault(gid, len(gid_index))
            if int(rec["state"]["round"]) != int(rounds[row]):
                round_mismatch += 1
            w, p = rec.get("winner"), rec.get("player")
            if w in (0, 1) and p in (0, 1) and outcome[row] in (0.0, 1.0):
                outcome_checked += 1
                if float(w == p) != outcome[row]:
                    outcome_mismatch += 1
        if (i + 1) % 25 == 0:
            print(f"   Partie-Zuordnung {i + 1}/{len(names)} Dateien", flush=True)
    report = {"n_files": len(names), "n_games": len(gid_index), "n_rows": int(file_index.size),
              "round_mismatch_rows": round_mismatch, "outcome_checked_rows": outcome_checked,
              "outcome_mismatch_rows": outcome_mismatch}
    if round_mismatch:
        raise SystemExit(f"ABBRUCH: {round_mismatch} Zeilen mit abweichender Runde -- Zuordnung unsicher")
    return game_of_row, report


def stats_from_sums(n, sx, sy, sxx, sxy, syy):
    """Mittel und OLS (y auf x) aus Summen; arbeitet auf Skalaren oder Arrays."""
    mx, my = sx / n, sy / n
    cxx = sxx / n - mx * mx
    cxy = sxy / n - mx * my
    slope = cxy / cxx
    return {"mean_pred_minus_half": mx, "mean_target": my, "mean_pred_minus_target": mx - my,
            "slope": slope, "intercept": my - slope * mx}


def analyse(x, y, games, draws, rng):
    """Punktwerte und Partie-Bootstrap fuer eine Zeilenmenge."""
    uniq, g = np.unique(games, return_inverse=True)
    ng = uniq.size
    sums = np.stack([np.bincount(g, minlength=ng).astype(np.float64),
                     np.bincount(g, weights=x, minlength=ng),
                     np.bincount(g, weights=y, minlength=ng),
                     np.bincount(g, weights=x * x, minlength=ng),
                     np.bincount(g, weights=x * y, minlength=ng),
                     np.bincount(g, weights=y * y, minlength=ng)])
    point = stats_from_sums(*sums.sum(axis=1))
    boot = {k: np.empty(draws) for k in point}
    for b in range(draws):
        w = np.bincount(rng.integers(0, ng, ng), minlength=ng).astype(np.float64)
        s = stats_from_sums(*(sums @ w))
        for k in point:
            boot[k][b] = s[k]
    out = {"n_rows": int(x.size), "n_games": int(ng)}
    for k, v in point.items():
        lo, hi = np.percentile(boot[k], [2.5, 97.5])
        out[k] = {"value": float(v), "ci95": [float(lo), float(hi)]}
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--dumps", required=True, nargs="+", help="<name>=<dump.npz>")
    ap.add_argument("--data-dir", default="data", help="Verzeichnis der .pkl-Dateien des Dumps")
    ap.add_argument("--draws", type=int, default=1000)
    ap.add_argument("--seed", type=int, default=20261208)
    ap.add_argument("--note", default="", help="Freitext ins Artefakt (z.B. Lastlage)")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    t0, c0 = time.perf_counter(), time.process_time()
    result = {"tool": "tools/probes/value_offset_game_bootstrap.py",
              "prereg": "evaluations/PREREG_entity_leaf_value_calibration.md par.6.4",
              "created": datetime.now().isoformat(timespec="seconds"),
              "args": vars(args),
              "units": {
                  "grundmenge": "Dump-Zeilen mit mask_vw > 0, endlichem M*, margin_nll und value_eu, je Runde "
                                "(Auswahl wie leaf_value_round_scale_fit.py)",
                  "einheit": "Zeile = Stellung (Record) aus Sicht der Seite am Zug",
                  "x": "value_eu - 0,5 (Wert der Suche; bei Rundenblock-Netzen der Block der Runde)",
                  "y": "u(M*) = 1/(1+exp(-0,25 M*)) - 0,5 (round_seam_metric.utility)",
                  "slope_intercept": "OLS y auf x mit Achsenabschnitt",
                  "ci95": "Perzentil-Bootstrap, Block = Partie (game_id der .pkl-Records), "
                          f"{args.draws} Ziehungen, Seed {args.seed}, je Dump und Runde neu"},
              "sides": {}}
    data_dir = Path(args.data_dir)
    for spec in args.dumps:
        name, path = spec.split("=", 1)
        print(f"== {name}: {path}", flush=True)
        with np.load(path, allow_pickle=False) as z:
            missing = [k for k in FIELDS if k not in z]
            if missing:
                raise SystemExit(f"{path}: Felder fehlen {missing}")
            d = {k: z[k] for k in FIELDS}
            block = "value_eu_block" in z.files
        games, report = game_ids_for_dump(d, data_dir)
        eu = d["value_eu"].astype(np.float64)
        m_star = d["margin_eff_final"].astype(np.float64)
        nll = d["margin_nll"].astype(np.float64)
        rounds = d["round"].astype(np.int64)
        keep = (d["mask_vw"] > 0) & np.isfinite(m_star) & np.isfinite(nll) & np.isfinite(eu)
        x = eu - 0.5
        y = utility(np.where(np.isfinite(m_star), m_star, 0.0))
        rng = np.random.default_rng(args.seed)
        side = {"dump": path, "dump_has_round_blocks": bool(block), "alignment": report, "rounds": {}}
        for r in ROUNDS:
            s = keep & (rounds == r)
            side["rounds"][f"R{r}"] = analyse(x[s], y[s], games[s], args.draws, rng)
            v = side["rounds"][f"R{r}"]
            print(f"   R{r}: n={v['n_rows']} Partien={v['n_games']} "
                  f"x={v['mean_pred_minus_half']['value']:+.4f} y={v['mean_target']['value']:+.4f} "
                  f"a={v['intercept']['value']:+.4f} {v['intercept']['ci95']} "
                  f"s={v['slope']['value']:.3f} {v['slope']['ci95']}", flush=True)
        s = keep & (rounds >= 1) & (rounds <= 5)
        side["rounds"]["R1-5"] = analyse(x[s], y[s], games[s], args.draws, rng)
        result["sides"][name] = side
    wall = time.perf_counter() - t0
    result["laufzeit"] = {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - c0, 1),
                          "threads": 1, "s_je_partie": None, "gebremst": True,
                          "hinweis": args.note or "neben laufendem Self-Play und fremden Laeufen (Nebenlast)"}
    os.makedirs(os.path.dirname(args.out) or ".", exist_ok=True)
    with open(args.out, "w", encoding="utf-8") as fh:
        json.dump(result, fh, ensure_ascii=False, indent=1)
    print(f"geschrieben: {args.out} ({wall:.1f} s)", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
