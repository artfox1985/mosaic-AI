# -*- coding: utf-8 -*-
"""tools/round_seam_metric.py -- Naht an der Rundengrenze, berichtigte Form gegen das Endergebnis
(evaluations/PREREG_entity_value_target.md par.4k, "Ergaenzungen zu A1" Punkt (1) mit der
Berichtigung vom 2026-12-02).

Eingabe: Dumps von `tools/checkpoint_val_eval.py --margin-fields --dump-predictions` (oder die
Dumps von `tools/probes/round_block_probe.py --dump-dir`, gleiche Felder). Gelesen werden je Zeile
`round`, `margin_eff_final` (M*, Sicht des Ziehers), `mask_vw`, `file_index`, `value_eu`
(0,5 + E[u] des Werts, den die Suche liest; A1: Block der Runde in R1-R4, Hauptausgang in R5) und,
falls vorhanden, `value_eu_main` (Hauptausgang desselben Netzes); dazu `file_names`.

PAARUNG (keine neuen Dump-Felder noetig, gelesen in checkpoint_val_eval.py per_file_pass):
  * Zeilen liegen in Monolith-Reihenfolge, Datei fuer Datei, je Datei in Record-Reihenfolge.
    Partie = `margin_dist.reconstruct_game_index(round, M*)`, zusaetzlich neue Partie bei jedem
    Wechsel von `file_index`.
  * Spieler = Vorzeichen von M*: |M*| ist innerhalb einer Partie konstant, das Vorzeichen haengt
    an der Sicht, und M* ist nie 0 (Gleichstand = +-1 nach winner, eu_offline_metric.py Kopf).
    M* > 0 heisst also zugleich "Sicht des spaeteren Siegers", M* < 0 "des spaeteren Verlierers".
  * Grundmenge wie par.4l: mask_vw > 0 (wdl_outcome >= 0 UND value_weights > 0), M* endlich,
    Runde 1..5. Links = letzte Zeile der Grundmenge in Runde r je (Partie, Spieler), rechts =
    erste Zeile in Runde r + 1 derselben (Partie, Spieler). Paar nur, wenn beide existieren.

GROESSEN je Grenze r -> r+1 (r = 1..4), u_real = u(M*) mit u(x) = sigmoid(K x) - 0,5,
K = config.MARGIN_UTILITY_K; E[u] = value_eu - 0,5:
  (a) OLS u_real auf E[u] links und rechts (Steigung, Achsenabschnitt) je Auslesung, Differenz
      der Steigungen rechts minus links mit Datei-Bootstrap, und die Differenz dieser Differenz
      A1 minus Hauptausgang (gepaart, dieselben Ziehungen).
  (b) Sprung J = E[u](rechts) - E[u](links) je Paar, Mittel und Standardabweichung getrennt nach
      spaeterem Sieger (M* > 0) und Verlierer (M* < 0), A1 minus Hauptausgang gepaart; der
      unbedingte mittlere Sprung (beide Sichten) nur mitberichtet.
  (c) OLS J auf E[u] links (Koeffizient; bei einem in sich stimmigen Wert 0, negativ = links zu
      scharf gegenueber rechts), A1 minus Hauptausgang gepaart.
Verdikt "Naht" (Prereg-Wortlaut): die Steigungsdifferenz in (a) ist bei A1 an mindestens einer
Grenze signifikant GROESSER als beim Hauptausgang (CI95 von (dA1 - dHaupt) ganz ueber 0).
Mitberichtet, nicht verdikt-tragend: dieselbe Pruefung auf den Betraegen |d| (eine Naht in die
andere Richtung, also links flacher als rechts, faellt unter dem Wortlaut nicht auf).
Netze ohne Rundenbloecke (kein `value_eu_main`, oder `value_eu_main` == `value_eu` wie bei A2)
laufen nur mit dem Hauptausgang; Verdikt dann "nicht anwendbar".

STATISTIK: Perzentil-Bootstrap 2,5/97,5, Block = Val-Datei, Ziehungen
numpy.random.default_rng(seed).integers(0, F, (draws, F)) ueber die SORTIERTEN Dateinamen
(Bauform tools/eu_offline_metric.py), 1000 Ziehungen, Seed 20261201. Statistiken aus
Datei-Summen (n, Summe x, y, xx, xy), damit eine Ziehung nur Summen addiert.
Mehrere Dumps (Seeds): je Dump eine Auswertung, bei gleichen Zeilenfeldern zusaetzlich gepoolt
(Datei-Summen ueber die Dumps addiert).

Aufruf (A1-Dumps, beide Seeds, gepoolt):
    python -X utf8 -u tools/round_seam_metric.py \\
        --dumps evaluations/artifacts/<a1_dumps>/alphazero_entity-marginrblocksleaf-s1_ep2.npz \\
                evaluations/artifacts/<a1_dumps>/alphazero_entity-marginrblocksleaf-s2_ep2.npz \\
        --out evaluations/artifacts/entity_margin_rblocksleaf_seam.json
Rechenlast: reine numpy-Nachrechnung aus Dumps (Sekunden), kein Netz.
"""
from __future__ import annotations

import argparse
import json
import sys
import time
from datetime import datetime
from pathlib import Path

import numpy as np

_ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "tools"))
sys.path.insert(0, str(_ROOT / "engine" / "py"))

BOUNDARIES = (1, 2, 3, 4)
ROW_FIELDS = ("round", "margin_eff_final", "mask_vw", "file_index")
BOOTSTRAP_SEED = 20261201
BOOTSTRAP_DRAWS = 1000


# ---------------------------------------------------------------------------
# Allgemeine Bausteine (auch von tools/probes/round_block_probe.py benutzt)
# ---------------------------------------------------------------------------

def utility(x, k=None):
    """u(x) wie par.4l, Implementierung aus tools/eu_offline_metric.py."""
    from eu_offline_metric import utility as _u
    return _u(x, k)


def ci95(draws):
    from margin_m1_analysis import ci95 as _ci
    return _ci(np.asarray(draws, dtype=np.float64))


def bootstrap_index(n_files: int, draws: int = BOOTSTRAP_DRAWS, seed: int = BOOTSTRAP_SEED):
    """Ziehungen [draws, F] mit der Datei als Block (Bauform eu_offline_metric.py)."""
    return np.random.default_rng(seed).integers(0, n_files, size=(draws, n_files))


def moment_sums(x, y, file_pos, n_files):
    """Datei-Summen [5, F]: n, Summe x, Summe y, Summe x^2, Summe x*y."""
    x = np.asarray(x, dtype=np.float64)
    y = np.asarray(y, dtype=np.float64)
    fp = np.asarray(file_pos, dtype=np.int64)
    return np.stack([np.bincount(fp, minlength=n_files).astype(np.float64),
                     np.bincount(fp, weights=x, minlength=n_files),
                     np.bincount(fp, weights=y, minlength=n_files),
                     np.bincount(fp, weights=x * x, minlength=n_files),
                     np.bincount(fp, weights=x * y, minlength=n_files)])


def ols_from_moments(m):
    """(Steigung, Achsenabschnitt) der OLS y auf x aus summierten Momenten; m [5] oder [5, D]."""
    m = np.asarray(m, dtype=np.float64)
    n, sx, sy, sxx, sxy = m
    with np.errstate(divide="ignore", invalid="ignore"):
        vxx = sxx - sx * sx / n
        cxy = sxy - sx * sy / n
        slope = np.where(vxx > 0, cxy / vxx, np.nan)
        intercept = (sy - slope * sx) / n
    return slope, intercept


def boot_moments(m, idx):
    """Momente je Ziehung [5, D] aus Datei-Momenten [5, F] und Ziehungen [D, F]."""
    return m[:, idx].sum(axis=2)


def mean_from_sums(m):
    """Mittel aus Momenten (y-Spalte): Summe y / n."""
    with np.errstate(divide="ignore", invalid="ignore"):
        return m[2] / m[0]


def diff_summary(point, draws):
    """Punktwert und CI einer Differenz; `sig_pos`/`sig_neg` = CI ganz ueber/unter 0."""
    c = ci95(draws)
    return {"diff": None if not np.isfinite(point) else float(point), "ci95": c,
            "sig_pos": bool(c is not None and c[0] > 0), "sig_neg": bool(c is not None and c[1] < 0)}


# ---------------------------------------------------------------------------
# Paarung
# ---------------------------------------------------------------------------

def game_ids(rounds, m_eff, file_index):
    """Partie je Zeile: reconstruct_game_index plus neue Partie bei jedem Dateiwechsel."""
    from margin_dist import reconstruct_game_index
    gi = reconstruct_game_index(np.asarray(rounds), np.asarray(m_eff, dtype=np.float64)).numpy()
    fi = np.asarray(file_index)
    n = gi.size
    new = np.zeros(n, dtype=bool)
    if n:
        new[0] = True
        new[1:] = (gi[1:] != gi[:-1]) | (fi[1:] != fi[:-1])
    return np.cumsum(new) - 1


def boundary_pairs(rounds, m_eff, mask_vw, file_index):
    """{r: (links_zeile, rechts_zeile)} je Grenze r -> r+1, Paarung siehe Modulkopf."""
    rounds = np.asarray(rounds).astype(np.int64)
    m_eff = np.asarray(m_eff, dtype=np.float64)
    gid = game_ids(rounds, m_eff, file_index)
    sel = (np.asarray(mask_vw) > 0) & np.isfinite(m_eff) & (rounds >= 1) & (rounds <= 5)
    idx = np.flatnonzero(sel)
    side = (m_eff[idx] > 0).astype(np.int64)
    key = (gid[idx] * 2 + side) * 8 + rounds[idx]
    uk, first = np.unique(key, return_index=True)
    uk_rev, last_rev = np.unique(key[::-1], return_index=True)
    assert np.array_equal(uk, uk_rev)
    first_row = idx[first]
    last_row = idx[len(key) - 1 - last_rev]
    out = {}
    for r in BOUNDARIES:
        left = np.flatnonzero(uk % 8 == r)
        want = (uk[left] // 8) * 8 + (r + 1)
        pos = np.searchsorted(uk, want)
        ok = (pos < uk.size) & (uk[np.minimum(pos, uk.size - 1)] == want)
        out[r] = (last_row[left[ok]], first_row[pos[ok]])
    return out


# ---------------------------------------------------------------------------
# Kennzahlen
# ---------------------------------------------------------------------------

def _reading_names(readings):
    names = list(readings)
    if "main" not in names:
        raise ValueError("Auslesung 'main' (Hauptausgang) fehlt")
    return names


def boundary_moments(arr, readings, file_pos, n_files, k=None):
    """Datei-Momente je Grenze und Auslesung (Grundlage fuer Punktwerte und Bootstrap).

    `readings`: {name: E[u] je Zeile}. Rueckgabe {r: {"n_pairs", "n_pairs_by_side",
    "order_violations", name: {"left","right","jump_all","jump_win","jump_lose"}}}
    mit Momenten [5, F]; jump_all traegt x = E[u] links, y = Sprung ((b) "all" und (c))."""
    pairs = boundary_pairs(arr["round"], arr["margin_eff_final"], arr["mask_vw"],
                           arr["file_index"])
    m_eff = np.asarray(arr["margin_eff_final"], dtype=np.float64)
    out = {}
    for r, (lr, rr) in pairs.items():
        y = utility(m_eff[lr], k)
        fp = file_pos[lr]
        win = m_eff[lr] > 0
        rec = {"n_pairs": int(lr.size),
               "n_pairs_by_side": {"winner": int(win.sum()), "loser": int((~win).sum())},
               "order_violations": int(np.sum(rr <= lr)),
               "same_file_violations": int(np.sum(file_pos[rr] != fp))}
        for name, eu in readings.items():
            el = np.asarray(eu, dtype=np.float64)[lr]
            er = np.asarray(eu, dtype=np.float64)[rr]
            jump = er - el
            rec[name] = {
                "left": moment_sums(el, y, fp, n_files),
                "right": moment_sums(er, y, fp, n_files),
                "jump_all": moment_sums(el, jump, fp, n_files),
                "jump_win": moment_sums(el[win], jump[win], fp[win], n_files),
                "jump_lose": moment_sums(el[~win], jump[~win], fp[~win], n_files),
                "_jump_sq": {"all": float(np.sum(jump ** 2)), "win": float(np.sum(jump[win] ** 2)),
                             "lose": float(np.sum(jump[~win] ** 2))},
            }
        out[r] = rec
    return out


def _add_moments(a, b):
    """Momente zweier Auswertungen (gleiche Dateien) addieren, fuer das Poolen ueber Seeds."""
    out = {}
    for r in a:
        rec = {"n_pairs": a[r]["n_pairs"] + b[r]["n_pairs"],
               "n_pairs_by_side": {s: a[r]["n_pairs_by_side"][s] + b[r]["n_pairs_by_side"][s]
                                   for s in ("winner", "loser")},
               "order_violations": a[r]["order_violations"] + b[r]["order_violations"],
               "same_file_violations": a[r]["same_file_violations"] + b[r]["same_file_violations"]}
        for name in a[r]:
            if not isinstance(a[r][name], dict) or "left" not in a[r][name]:
                continue
            if name not in b[r]:
                continue
            rec[name] = {key: (a[r][name][key] + b[r][name][key]) if key != "_jump_sq" else
                         {s: a[r][name][key][s] + b[r][name][key][s] for s in ("all", "win", "lose")}
                         for key in a[r][name]}
        out[r] = rec
    return out


def seam_from_moments(bm, names, idx):
    """Kennzahlen (a)-(c) und Verdikt aus Datei-Momenten; `names` z.B. ["a1", "main"]."""
    has_a1 = "a1" in names
    res = {"boundaries": {}}
    naht_any, naht_abs_any = False, False
    for r, rec in bm.items():
        b = {"boundary": f"R{r}->R{r + 1}", "n_pairs": rec["n_pairs"],
             "n_pairs_by_side": rec["n_pairs_by_side"],
             "order_violations": rec["order_violations"],
             "same_file_violations": rec["same_file_violations"], "readings": {}}
        dslope_draws = {}
        jump_draws = {}
        coef_draws = {}
        dslope_point = {}
        jump_point = {}
        coef_point = {}
        for name in names:
            m = rec[name]
            sl_l, ic_l = ols_from_moments(m["left"].sum(axis=1))
            sl_r, ic_r = ols_from_moments(m["right"].sum(axis=1))
            bl, _ = ols_from_moments(boot_moments(m["left"], idx))
            br, _ = ols_from_moments(boot_moments(m["right"], idx))
            dslope_point[name] = float(sl_r - sl_l)
            dslope_draws[name] = br - bl
            entry = {"a_left": {"slope": float(sl_l), "intercept": float(ic_l)},
                     "a_right": {"slope": float(sl_r), "intercept": float(ic_r)},
                     "a_slope_right_minus_left": diff_summary(sl_r - sl_l, br - bl)}
            jump_point[name], jump_draws[name] = {}, {}
            for side, key, sq in (("winner", "jump_win", "win"), ("loser", "jump_lose", "lose"),
                                  ("all", "jump_all", "all")):
                tot = m[key].sum(axis=1)
                n = tot[0]
                mean = float(tot[2] / n) if n > 0 else float("nan")
                var = (m["_jump_sq"][sq] / n - mean ** 2) if n > 0 else float("nan")
                jump_point[name][side] = mean
                jump_draws[name][side] = mean_from_sums(boot_moments(m[key], idx))
                entry[f"b_jump_{side}"] = {"n": int(n), "mean": mean,
                                           "sd": float(np.sqrt(max(var, 0.0))) if n > 0 else None,
                                           "mean_ci95": ci95(jump_draws[name][side])}
            c_pt, _ = ols_from_moments(m["jump_all"].sum(axis=1))
            c_bt, _ = ols_from_moments(boot_moments(m["jump_all"], idx))
            coef_point[name], coef_draws[name] = float(c_pt), c_bt
            entry["c_jump_on_left_coef"] = {"coef": float(c_pt), "ci95": ci95(c_bt)}
            b["readings"][name] = entry
        if has_a1:
            d = dslope_point["a1"] - dslope_point["main"]
            dd = dslope_draws["a1"] - dslope_draws["main"]
            b["a_slope_diff_a1_minus_main"] = diff_summary(d, dd)
            da = abs(dslope_point["a1"]) - abs(dslope_point["main"])
            dda = np.abs(dslope_draws["a1"]) - np.abs(dslope_draws["main"])
            b["a_abs_slope_diff_a1_minus_main"] = diff_summary(da, dda)
            b["b_jump_a1_minus_main"] = {
                side: diff_summary(jump_point["a1"][side] - jump_point["main"][side],
                                   jump_draws["a1"][side] - jump_draws["main"][side])
                for side in ("winner", "loser", "all")}
            b["c_coef_a1_minus_main"] = diff_summary(coef_point["a1"] - coef_point["main"],
                                                     coef_draws["a1"] - coef_draws["main"])
            naht_any |= b["a_slope_diff_a1_minus_main"]["sig_pos"]
            naht_abs_any |= b["a_abs_slope_diff_a1_minus_main"]["sig_pos"]
        res["boundaries"][f"R{r}->R{r + 1}"] = b
    if has_a1:
        hits = [k for k, b in res["boundaries"].items() if b["a_slope_diff_a1_minus_main"]["sig_pos"]]
        res["verdict_naht"] = "Naht" if naht_any else "keine Naht"
        res["naht_boundaries"] = hits
        res["naht_abs_variant"] = {
            "naht": bool(naht_abs_any),
            "boundaries": [k for k, b in res["boundaries"].items()
                           if b["a_abs_slope_diff_a1_minus_main"]["sig_pos"]],
            "note": "nicht verdikt-tragend: |dA1| - |dHaupt| > 0 signifikant"}
    else:
        res["verdict_naht"] = "nicht anwendbar (keine A1-Auslesung, nur Hauptausgang)"
        res["naht_boundaries"] = []
    return res


def readings_of(d):
    """Auslesungen eines Dumps: {"a1": E[u] der Suche, "main": E[u] Hauptausgang} bzw. nur main."""
    eu = np.asarray(d["value_eu"], dtype=np.float64) - 0.5
    if "value_eu_main" in d:
        main = np.asarray(d["value_eu_main"], dtype=np.float64) - 0.5
        if np.nanmax(np.abs(eu - main)) > 0.0:
            return {"a1": eu, "main": main}, "a1_and_main"
        return {"main": main}, "main_only_equal_to_value_eu"
    return {"main": eu}, "main_only_no_blocks"


def file_positions(d):
    """Position je Zeile in der sortierten Dateinamenliste und die sortierten Namen."""
    names = [str(x) for x in d["file_names"]]
    sorted_names = sorted(names)
    pos_of = {n: i for i, n in enumerate(sorted_names)}
    order = np.array([pos_of[n] for n in names], dtype=np.int64)
    return order[np.asarray(d["file_index"], dtype=np.int64)], sorted_names


def analyse_dump(d, draws=BOOTSTRAP_DRAWS, seed=BOOTSTRAP_SEED, k=None):
    """Volle Auswertung eines Dumps (dict mit den Feldern). Gibt (Ergebnis, Momente) zurueck."""
    readings, mode = readings_of(d)
    file_pos, sorted_names = file_positions(d)
    n_files = len(sorted_names)
    bm = boundary_moments(d, readings, file_pos, n_files, k)
    idx = bootstrap_index(n_files, draws, seed)
    res = seam_from_moments(bm, _reading_names(readings), idx)
    res["readings_mode"] = mode
    res["n_val_files"] = n_files
    games = game_ids(d["round"], d["margin_eff_final"], d["file_index"])
    res["n_games_reconstructed"] = int(games.max() + 1) if games.size else 0
    return res, bm, sorted_names, list(readings)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--dumps", nargs="+", required=True, help=".npz-Dumps (ein Netz je Datei)")
    ap.add_argument("--out", required=True)
    ap.add_argument("--draws", type=int, default=BOOTSTRAP_DRAWS)
    ap.add_argument("--seed", type=int, default=BOOTSTRAP_SEED)
    args = ap.parse_args()
    from runtime_block import laufzeit_block
    t0, c0 = time.monotonic(), time.process_time()
    print(f"== round_seam_metric Start {datetime.now():%Y-%m-%d %H:%M:%S}", flush=True)
    from config import MARGIN_UTILITY_K

    per_dump, moments, ref_rows, names_ref, readings_ref = {}, None, None, None, None
    poolable = True
    n_games_total = 0
    for i, p in enumerate(args.dumps):
        d = dict(np.load(p, allow_pickle=False))
        for f in ROW_FIELDS + ("file_names", "value_eu"):
            if f not in d:
                raise SystemExit(f"ABBRUCH: {p}: Feld {f} fehlt (Dump ohne --margin-fields?)")
        if str(d.get("value_head_variant", "margin")) != "margin":
            raise SystemExit(f"ABBRUCH: {p}: kein Margin-Netz (value_eu undefiniert)")
        res, bm, sorted_names, rnames = analyse_dump(d, args.draws, args.seed)
        n_games_total += res["n_games_reconstructed"]
        per_dump[Path(p).stem] = res
        rows = {f: np.asarray(d[f]) for f in ROW_FIELDS}
        if ref_rows is None:
            ref_rows, names_ref, readings_ref, moments = rows, sorted_names, rnames, bm
        else:
            same = (sorted_names == names_ref and rnames == readings_ref and all(
                rows[f].shape == ref_rows[f].shape and np.array_equal(
                    rows[f], ref_rows[f], equal_nan=rows[f].dtype.kind == "f") for f in ROW_FIELDS))
            if same and poolable:
                moments = _add_moments(moments, bm)
            else:
                poolable = False
        print(f"   [{i + 1}/{len(args.dumps)}] {Path(p).name}: {res['readings_mode']}, "
              f"Verdikt {res['verdict_naht']}", flush=True)
        for key, b in res["boundaries"].items():
            line = f"      {key}: n={b['n_pairs']}"
            for nm, e in b["readings"].items():
                line += (f" | {nm} Steigung L {e['a_left']['slope']:.3f} R {e['a_right']['slope']:.3f}"
                         f" dR-L {e['a_slope_right_minus_left']['diff']:+.3f}")
            if "a_slope_diff_a1_minus_main" in b:
                s = b["a_slope_diff_a1_minus_main"]
                line += f" | a1-main {s['diff']:+.3f} {s['ci95']}"
            print(line, flush=True)

    pooled = None
    if len(args.dumps) > 1 and poolable:
        idx = bootstrap_index(len(names_ref), args.draws, args.seed)
        pooled = seam_from_moments(moments, readings_ref, idx)
        pooled["dumps"] = [Path(p).stem for p in args.dumps]
        print(f"   gepoolt ({len(args.dumps)} Dumps): Verdikt {pooled['verdict_naht']}", flush=True)

    out = {
        "tool": "tools/round_seam_metric.py",
        "prereg": "PREREG_entity_value_target.md par.4k, Ergaenzungen zu A1 (1), berichtigte Form",
        "created": datetime.now().isoformat(timespec="seconds"),
        "dumps": [Path(p).name for p in args.dumps],
        "n": {"dumps": len(args.dumps), "val_files": len(names_ref),
              "pairs_per_boundary_first_dump": {k: b["n_pairs"] for k, b in
                                                next(iter(per_dump.values()))["boundaries"].items()}},
        "grundmenge": "Paare (Partie, Spieler) des Val-Satzes der Dumps mit letzter Zeile der Runde r "
                      "und erster Zeile der Runde r+1, beide in der par.4l-Grundmenge (mask_vw > 0, "
                      "M* endlich); Spieler = Vorzeichen von M* (zugleich spaeterer Sieger/Verlierer)",
        "einheit": {"n": "Paare je Grenze (je Partie bis zu zwei, eines je Spieler)",
                    "slope/intercept": "OLS u_real auf E[u], dimensionslos bzw. Nutzen",
                    "jump": "Nutzen (Wertebereich von u, (-0,5, 0,5)) je Paar",
                    "c_coef": "OLS Sprung auf E[u] links, dimensionslos"},
        "definitions": {
            "u": f"u(x) = 1/(1+exp(-{MARGIN_UTILITY_K} x)) - 0,5, u_real = u(M*)",
            "readings": "a1 = value_eu - 0,5 (Wert der Suche: Block der Runde in R1-R4, Hauptausgang "
                        "in R5); main = value_eu_main - 0,5 (ohne Bloecke: value_eu - 0,5)",
            "a": "Steigung rechts minus links; a1 minus main gepaart; sig_pos = CI ganz ueber 0",
            "verdict": "Naht = a_slope_diff_a1_minus_main.sig_pos an mindestens einer Grenze "
                       "(Prereg-Wortlaut 'signifikant groesser'); naht_abs_variant nur mitberichtet",
            "ci95": "Perzentil-Bootstrap, Block = Val-Datei, sortierte Dateinamen, gleiche "
                    "Ziehungen fuer alle Groessen und Auslesungen"},
        "bootstrap": {"draws": args.draws, "seed": args.seed, "unit": "file"},
        "per_dump": per_dump,
        "pooled": pooled,
        "pooled_note": None if pooled is not None or len(args.dumps) == 1 else
        "nicht gepoolt: Zeilenfelder, Dateien oder Auslesungen der Dumps verschieden",
        "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=1, n_games=n_games_total),
    }
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    tmp = Path(str(args.out) + ".tmp")
    tmp.write_text(json.dumps(out, indent=1, ensure_ascii=False, default=float) + "\n",
                   encoding="utf-8")
    tmp.replace(args.out)
    print(f"Artefakt: {args.out} ({time.monotonic() - t0:.1f} s)", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
