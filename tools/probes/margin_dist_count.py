# -*- coding: utf-8 -*-
"""Ast M, Stufe M0: Zaehlung der Margin-Zielgroessen je Runde
(evaluations/PREREG_entity_search_generations.md par.4j, Ergebnis par.10.22).

Grundmenge: alle Records der Dateilisten (Default das g1-Fenster, Train- plus
Val-Liste) mit bekanntem Ausgang (`wdl_outcome >= 0`, also `scores`/`winner` da und
`completed` nicht False) UND Wertgewicht > 0 (kein `dice_phase`-Record, par.5d) --
genau die Zeilen, auf denen der Margin-Verlust in train.py wirkt
(`margin_dist.margin_dist_loss`: Maske wdl_outcome >= 0, Gewicht value_weights).
Einheit Punkte je Zustand, Sicht des Ziehers p = step["player"].

Je Runde (`state["round"]`):
  * n, Perzentile P0,5 / P5 / P50 / P95 / P99,5 von M* (effektive Endmargin, geklemmte
    scores, Gleichstand nach winner auf +-1) und von Rest = M* - m_now;
  * Gleichstandsanteil (geklemmte scores gleich);
  * Anteil Vorzeichen(scores_unclamped-Differenz) != Sieger (Gleichstand ungeklemmt
    zaehlt als Abweichung, weil er kein Vorzeichen hat);
  * Anteil |Rest| > 50 und Anteil |M*| > 50;
  * Kontrollen: Zahl der Records mit Vorzeichen(M*) != Sieger (muss 0 sein) und mit
    step["player"] != state["current_player"] (der Kopf liest m_now im Graphen aus der
    Ego-Sicht `current_player`, das Ziel aus der Sicht `player`).

Optional `--cache-check <h5> ...`: prueft in fertigen Caches mit
MOSAIC_CACHE_MARGIN_DIST=1 je Zeile, dass `margin_now` gleich der Differenz der
Punktestaende im gespeicherten Flachvektor ist (Stellen config.FLAT_*_SCORE_INDEX),
also dass der Kopf im Graphen dasselbe m_now sieht wie das Ziel.

Aufruf (Fortschritt mit flush, Laufzeit im Artefakt):
    python -X utf8 -u tools/probes/margin_dist_count.py --workers 6 \\
        --out evaluations/artifacts/margin_dist_count_g1.json
"""
import argparse
import json
import math
import multiprocessing as mp
import os
import sys
import time
from datetime import datetime
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
sys.path.insert(0, str(ROOT / "engine" / "py"))

DEFAULT_LISTS = ["data/window_entity_g1_k12_train.txt", "data/window_entity_g1_k12_val.txt"]
PCTS = [0.5, 5.0, 50.0, 95.0, 99.5]


def _read_list(path):
    return [os.path.basename(l.strip()) for l in open(ROOT / path, encoding="utf-8")
            if l.strip() and not l.startswith("#")]


def _count_file(path):
    """Je Record (Runde, M*, m_now, unclamped-Abweichung, Gleichstand, Sitz-Abweichung,
    Vorzeichenfehler) nur fuer die Grundmenge; dazu die Zahl aller Records."""
    from corpus_io import load_records_fh
    from corpus_dataset import effective_margin_of_step, margin_now_of_step
    with open(path, "rb") as fh:
        records = load_records_fh(fh)
    rows = []
    for step in records:
        m_star = effective_margin_of_step(step)
        if not math.isfinite(m_star) or step.get("dice_phase") is True:
            continue
        p = int(step["player"])
        st = step["state"]
        m_now = margin_now_of_step(step)
        sc = step["scores"]
        uc = step.get("scores_unclamped", sc)
        d_unc = float(uc[p]) - float(uc[1 - p])
        won = int(step["winner"]) == p
        rows.append((int(st.get("round") or 0), m_star, m_now,
                     int((d_unc > 0) != won or d_unc == 0), int(sc[0] == sc[1]),
                     int(int(st.get("current_player", p)) != p), int((m_star > 0) != won)))
    return len(records), np.array(rows, dtype=np.float64).reshape(-1, 7)


def _pct(a):
    return [float(np.percentile(a, q)) for q in PCTS] if a.size else None


def cache_check(paths):
    """margin_now gegen die Punktestaende im Flachvektor, je Zeile. Traegt der Cache den
    Buchungsblock (`MOSAIC_MARGIN_NOW_BOOKED`, letzte zwei Spalten, Breite in
    `margin_booked_features.MARGIN_BOOKED_PY_WIDTHS`), werden die gebuchten Abzuege
    addiert, wie es die Auslese im Graphen tut."""
    import h5py
    from config import FLAT_EGO_SCORE_INDEX, FLAT_OPP_SCORE_INDEX, FLAT_SCORE_SCALE
    from margin_booked_features import MARGIN_BOOKED_PY_WIDTHS, MARGIN_BOOKED_SCALE
    out = {}
    for p in paths:
        t0 = time.time()
        with h5py.File(p, "r") as hf:
            mn = hf["margin_now"][:].astype(np.float64)
            st = hf["states"]
            n = st.shape[0]
            booked = int(st.shape[1]) in MARGIN_BOOKED_PY_WIDTHS
            ego = np.empty(n, dtype=np.float64)
            opp = np.empty(n, dtype=np.float64)
            step = 200_000
            for a in range(0, n, step):
                blk = st[a:a + step]
                ego[a:a + step] = np.round(blk[:, FLAT_EGO_SCORE_INDEX].astype(np.float64) * FLAT_SCORE_SCALE)
                opp[a:a + step] = np.round(blk[:, FLAT_OPP_SCORE_INDEX].astype(np.float64) * FLAT_SCORE_SCALE)
                if booked:
                    ego[a:a + step] += np.round(blk[:, -2].astype(np.float64) * MARGIN_BOOKED_SCALE)
                    opp[a:a + step] += np.round(blk[:, -1].astype(np.float64) * MARGIN_BOOKED_SCALE)
                print(f"   [cache-check] {Path(p).name}: {min(a + step, n):,}/{n:,} Zeilen, "
                      f"{time.time() - t0:.0f} s", flush=True)
        diff = ego - opp
        out[str(Path(p).name)] = {
            "n_rows": int(n), "margin_booked_block": booked, "n_equal": int((diff == mn).sum()),
            # Zeilen, deren Abweichung genau ein Sitzwechsel ist (player != current_player)
            "n_equal_negated": int(((-diff == mn) & (diff != mn)).sum()),
            "n_mismatch": int((diff != mn).sum()),
            "seconds": round(time.time() - t0, 1)}
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--lists", nargs="+", default=DEFAULT_LISTS)
    ap.add_argument("--workers", type=int, default=6)
    ap.add_argument("--out", required=True)
    ap.add_argument("--cache-check", nargs="*", default=[])
    args = ap.parse_args()
    t0, c0 = time.time(), time.process_time()

    from config import DATA_DIR
    names = []
    for lst in args.lists:
        names += _read_list(lst)
    paths = [str(Path(DATA_DIR) / n) for n in names]
    missing = [p for p in paths if not os.path.exists(p)]
    if missing:
        raise SystemExit(f"ABBRUCH: {len(missing)} Dateien fehlen, z.B. {missing[:2]}")

    n_records = 0
    parts = []
    n_base = 0
    with mp.Pool(args.workers) as pool:
        for i, (n_rec, r) in enumerate(pool.imap(_count_file, paths, chunksize=4), 1):
            n_records += n_rec
            parts.append(r)
            n_base += r.shape[0]
            if i % 100 == 0 or i == len(paths):
                print(f"   Datei {i}/{len(paths)}, {n_records:,} Records, {n_base:,} in der "
                      f"Grundmenge, {time.time() - t0:.0f} s", flush=True)
    a = np.concatenate(parts, axis=0)
    rnd, m_star, m_now = a[:, 0].astype(int), a[:, 1], a[:, 2]
    rest = m_star - m_now
    per_round = {}
    for r in sorted(set(rnd.tolist())):
        s = rnd == r
        per_round[f"R{r}"] = {
            "n": int(s.sum()),
            "m_star_pct": _pct(m_star[s]), "rest_pct": _pct(rest[s]),
            "tie_share": float(a[s, 4].mean()),
            "unclamped_sign_ne_winner_share": float(a[s, 3].mean()),
            "abs_rest_gt_50_share": float((np.abs(rest[s]) > 50).mean()),
            "abs_m_star_gt_50_share": float((np.abs(m_star[s]) > 50).mean()),
            "m_now_pct": _pct(m_now[s]),
        }
    checks = {"n_sign_m_star_ne_winner": int(a[:, 6].sum()),
              "n_player_ne_current_player": int(a[:, 5].sum())}
    cc = cache_check(args.cache_check) if args.cache_check else None

    wall = time.time() - t0
    out = {"tool": "tools/probes/margin_dist_count.py",
           "prereg": "PREREG_entity_search_generations.md par.4j / par.10.22 (M0)",
           "created": datetime.now().isoformat(timespec="seconds"),
           "lists": args.lists, "files": len(paths), "n_records_all": n_records,
           "n_base": int(a.shape[0]),
           "definitions": {
               "base": "Records mit bekanntem Ausgang (wdl_outcome >= 0) und ohne dice_phase "
                       "(value_weights > 0) = Zeilen des Margin-Verlusts; Einheit Punkte je Zustand, "
                       "Sicht des Ziehers",
               "m_star": "corpus_dataset.effective_margin_of_step (geklemmte scores, Gleichstand +-1)",
               "rest": "M* - m_now, m_now = corpus_dataset.margin_now_of_step",
               "percentiles": PCTS},
           "per_round": per_round, "checks": checks, "cache_check": cc,
           "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - c0, 1),
                        "threads": args.workers, "s_je_partie": None,
                        "einheit": "Hauptprozess-CPU; Arbeiter nicht mitgezaehlt"}}
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    for r, v in per_round.items():
        print(f"{r}: n={v['n']:,} M* {[round(x, 1) for x in v['m_star_pct']]} "
              f"Rest {[round(x, 1) for x in v['rest_pct']]} tie {v['tie_share']:.4f} "
              f"unc!=win {v['unclamped_sign_ne_winner_share']:.4f} |Rest|>50 "
              f"{v['abs_rest_gt_50_share']:.5f}", flush=True)
    print(f"Kontrollen: {checks}; Cache: {cc}; {wall:.0f} s", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
