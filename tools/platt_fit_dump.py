# -*- coding: utf-8 -*-
"""tools/platt_fit_dump.py -- Platt-Fit (A, B) fuer die Anzeige-Kalibrierung aus einem
Vorhersage-Dump von `tools/checkpoint_val_eval.py --dump-predictions`.

Warum es dieses Werkzeug gibt (Promotion g3-b18s2, PREREG_entity_g4_experiment_plan.md par.11):
`tools/platt_fit.py` rechnet die Vorhersage per Torch-Forward auf `evaluations/frozen_eval_set.pkl`
und kodiert die Zustaende mit dem Python-Encoder der AKTUELLEN Konfiguration. Fuer ein Entity-Netz
stimmt das nur, wenn dessen Trainingsumgebung (Eingabebreite, Zusatzbloecke) nachgebaut ist; der
Val-Auswerter `checkpoint_val_eval.py` tut genau das ueber die Trainings-Pipeline (Manifest-Env,
Cache, Entity-Eingaben) und liefert je Zeile Vorhersage, Ausgang und Runde. Dieses Werkzeug fittet
darauf, mit derselben IRLS wie `platt_fit.py` (`chance_node_pretest.irls`), und zwar:

* je Spalte (`p_win` = (Wert+1)/2 des Torch-Hauptkopfs, `value_eu` = 0,5 + E[u], `value_p` = P(Sieg)
  des Margin-Kopfs; fehlende Spalten werden uebersprungen),
* gesamt ueber die gewaehlten Runden (Default 1-4 wie `platt_fit.py`) UND je Runde einzeln
  (die Entity-Linie kalibriert je Runde, `PREREG_entity_leaf_value_calibration.md`).

Lesart wie dort: B ~ 1 kalibriert, B < 1 ueberkonfident. WELCHE Spalte die GUI anzeigt, entscheidet
der Export des Netzes (`net_mcts/leaf_eval.rs`: Wert-Zeile `(v+1)/2`); das ist hier nicht geprueft,
sondern vom Aufrufer zu benennen (`--column`).
"""
from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path

BASE_DIR = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(BASE_DIR / "tools"))

COLUMNS = ("p_win", "value_eu", "value_p")


def fit_rows(p, y):
    """(A, B, brier, n) fuer Vorhersagen `p` und Ausgaenge `y` (Listen)."""
    from chance_node_pretest import irls, logit
    xs = [logit(float(v)) for v in p]
    a, b = irls(xs, [float(v) for v in y])
    brier = sum((float(pi) - float(yi)) ** 2 for pi, yi in zip(p, y)) / len(y)
    return {"A": round(a, 4), "B": round(b, 4), "brier": round(brier, 5), "n": len(y)}


def select_rows(dump, column, rounds):
    """Zeilen mit gueltigem Ausgang, Wertgewicht > 0 (mask_vw) und Runde in `rounds`."""
    import numpy as np
    p = np.asarray(dump[column], dtype=np.float64)
    y = np.asarray(dump["outcome"], dtype=np.float64)
    r = np.asarray(dump["round"])
    m = (np.asarray(dump["mask_vw"]) > 0) & (y >= 0) & np.isfinite(p) & np.isin(r, list(rounds))
    return p[m], y[m], r[m]


def fit_dump(dump, columns, rounds):
    out = {}
    for col in columns:
        if col not in dump:
            continue
        p, y, r = select_rows(dump, col, rounds)
        if len(y) == 0:
            continue
        entry = {"pooled": fit_rows(p, y), "by_round": {}}
        for rnd in sorted(set(int(v) for v in r)):
            sel = r == rnd
            entry["by_round"][str(rnd)] = fit_rows(p[sel], y[sel])
        out[col] = entry
    return out


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--dump", required=True, help="<stamm>.npz aus checkpoint_val_eval.py --dump-predictions")
    ap.add_argument("--rounds", default="1,2,3,4")
    ap.add_argument("--column", default="value_eu", choices=COLUMNS,
                    help="Spalte, die die GUI anzeigt (Anzeige-Fit); alle vorhandenen werden ausgegeben")
    ap.add_argument("--out", default=None)
    args = ap.parse_args()
    import numpy as np
    t0, c0 = time.monotonic(), time.process_time()
    npz = np.load(args.dump)
    dump = {k: npz[k] for k in npz.files}
    rounds = {int(r) for r in args.rounds.split(",")}
    res = fit_dump(dump, COLUMNS, rounds)
    for col, e in res.items():
        mark = "  <- Anzeige" if col == args.column else ""
        pl = e["pooled"]
        print(f"{col:9} Runden {sorted(rounds)}: A={pl['A']:+.4f} B={pl['B']:.4f} Brier={pl['brier']:.5f} n={pl['n']}{mark}")
        for rnd, f in e["by_round"].items():
            print(f"            R{rnd}: A={f['A']:+.4f} B={f['B']:.4f} Brier={f['brier']:.5f} n={f['n']}")
    if args.column not in res:
        raise SystemExit(f"Spalte {args.column} fehlt im Dump (vorhanden: {sorted(res)})")
    if args.out:
        n = res[args.column]["pooled"]["n"]
        (BASE_DIR / args.out).write_text(json.dumps({
            "dump": args.dump, "rounds": sorted(rounds), "display_column": args.column, "fits": res,
            "laufzeit": {"wanduhr_s": round(time.monotonic() - t0, 2), "cpu_s": round(time.process_time() - c0, 2),
                         "threads": 1, "s_je_partie": None, "n_zeilen": n},
        }, indent=1), encoding="utf-8")
        print(f"Ergebnis: {args.out}")


if __name__ == "__main__":
    main()
