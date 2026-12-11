# -*- coding: utf-8 -*-
"""Huellenprofil w_e je Traeger aus einem checkpoint_val_eval-Dump (Faktor D von Plan S,
evaluations/PREREG_entity_g3_experiment_plan.md par.5 und par.10.3 Phase 1 Nr. 2).

Definition (engine/src/envelope.rs:31-40, PREREG_geometric_envelope.md par.8.5):
    rho(r) = Spearman(Wertkopf, Endmarge) in Runde r, Seite am Zug
    w_e(r) = (rho(5) - rho(r)) / (rho(5) - rho(1))      # R1 = 1, R5 = 0
Der Erzeuger des Bestandsprofils (value_head_reliability_probe.py, Commit d55382ee^) rechnete auf
frozen_v3 (360 Stellungen je Runde, Wert = Ausgabe 1 des Netzes, Marge = scores_unclamped[Spieler] -
scores_unclamped[Gegner], Spieler am Zug, Mittelraenge bei Gleichstand). Dieses Werkzeug rechnet
dieselbe Rangkorrelation auf den Stellungen der Fit-Partien eines Traegers.

Eingabe: je Traeger EIN Dump von `tools/checkpoint_val_eval.py --dump-predictions` (Felder wie
`tools/probes/value_offset_game_bootstrap.py`); die .pkl-Dateien des Dumps muessen in --data-dir
liegen (Partie-Kennung und scores_unclamped kommen aus den Records).

Grundmenge je Traeger und Runde: Dump-Zeilen mit mask_vw > 0 UND endlichem Wert UND endlicher Marge
(dieselbe Auswahl wie leaf_value_round_scale_fit.py). Einheit: Zeile = Stellung (Record) aus Sicht der
Seite am Zug. Intervall: 95-Prozent-Perzentil-Bootstrap, Block = PARTIE; je Ziehung dieselbe
Partienauswahl fuer alle fuenf Runden, damit w_e (Kombination aus drei Runden) konsistent streut.

Wertgroessen (Variante `eu` ist die Hauptauswertung):
  * eu        : value_eu = 0,5 + E[u], was die Suche als Blattwert liest (bei Rundenblock-Netzen in
                R1-R4 der Block der Runde); Spearman ist monoton-invariant, die Skala ist egal.
  * eu_main   : value_eu_main (Hauptkopf), nur wenn der Dump es traegt (Kontrolle).
  * p         : value_p (V_P, Siegwahrscheinlichkeit des Margin-Kopfs), nur wenn im Dump (Kontrolle).
Margen:
  * unclamped : scores_unclamped[Spieler] - scores_unclamped[Gegner] aus dem Record (Bestandsdefinition).
  * mstar     : margin_eff_final des Datensatzes (geklemmte Endmarge, bei Gleichstand +-1 nach winner;
                eu_offline_metric.py:8-12); Kontrolle.

Aufruf:
    python -X utf8 -u tools/probes/envelope_profile_fit.py \\
        --dumps g2-b87s1=<dir>/alphazero_g2-b87s1.npz g2-b87s2=<dir>/alphazero_g2-b87s2.npz \\
        --out evaluations/artifacts/envelope_profile_g2-b87.json
"""
import argparse
import json
import sys
import time
from datetime import datetime
from pathlib import Path

import numpy as np

_ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(_ROOT / "tools"))
sys.path.insert(0, str(_ROOT))

from corpus_io import load_records_fh  # noqa: E402
from runtime_block import laufzeit_block  # noqa: E402

ROUNDS = (1, 2, 3, 4, 5)
REQUIRED = ("value_eu", "margin_eff_final", "round", "mask_vw", "file_index", "file_names", "outcome")
VALUE_FIELDS = {"eu": "value_eu", "eu_main": "value_eu_main", "p": "value_p"}
PRIMARY = ("eu", "unclamped")
DEFAULT_PROFILE = [1.0, 0.92, 0.67, 0.33, 0.0]  # engine/src/envelope.rs:40 (Traeger v23-b01)
DEFAULT_RHO = [0.143, 0.201, 0.390, 0.641, 0.881]  # PREREG_geometric_envelope.md par.8.5


def rank_mid(x):
    """Mittelraenge (1-basiert) wie scipy.stats.rankdata(method='average')."""
    _, inv, cnt = np.unique(x, return_inverse=True, return_counts=True)
    mid = np.cumsum(cnt) - (cnt - 1) / 2.0
    return mid[inv]


def spearman(a, b):
    if a.size < 3 or np.ptp(a) == 0 or np.ptp(b) == 0:
        return float("nan")
    return float(np.corrcoef(rank_mid(a), rank_mid(b))[0, 1])


def profile_from_rho(rho):
    """w_e(r) = (rho(5) - rho(r)) / (rho(5) - rho(1)); NaN bei rho(5) == rho(1)."""
    den = rho[4] - rho[0]
    if not np.isfinite(den) or den == 0:
        return [float("nan")] * 5
    return [float((rho[4] - rho[i]) / den) for i in range(5)]


def load_rows(d, data_dir: Path):
    """Partie-Index und ungeklemmte Marge je Dump-Zeile aus den Records (Zeilen einer Datei stehen
    in Record-Reihenfolge, wie in value_offset_game_bootstrap.game_ids_for_dump) plus Abgleich."""
    names = [str(x) for x in d["file_names"]]
    file_index = np.asarray(d["file_index"], dtype=np.int64)
    rounds = np.asarray(d["round"], dtype=np.int64)
    outcome = np.asarray(d["outcome"], dtype=np.float64)
    n = file_index.size
    game_of_row = np.full(n, -1, dtype=np.int64)
    margin = np.full(n, np.nan)
    gid_index = {}
    rep = {"round_mismatch_rows": 0, "outcome_checked_rows": 0, "outcome_mismatch_rows": 0}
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
            game_of_row[row] = gid_index.setdefault(rec["game_id"], len(gid_index))
            p = rec.get("player")
            sc = rec.get("scores_unclamped")
            if sc is not None and p in (0, 1):
                margin[row] = float(sc[p] - sc[1 - p])
            if int(rec["state"]["round"]) != int(rounds[row]):
                rep["round_mismatch_rows"] += 1
            w = rec.get("winner")
            if w in (0, 1) and p in (0, 1) and outcome[row] in (0.0, 1.0):
                rep["outcome_checked_rows"] += 1
                if float(w == p) != outcome[row]:
                    rep["outcome_mismatch_rows"] += 1
        if (i + 1) % 10 == 0:
            print(f"   Zuordnung {i + 1}/{len(names)} Dateien", flush=True)
    if rep["round_mismatch_rows"]:
        raise SystemExit(f"ABBRUCH: {rep['round_mismatch_rows']} Zeilen mit abweichender Runde")
    rep.update({"n_files": len(names), "n_games": len(gid_index), "n_rows": int(n)})
    return game_of_row, margin, rep


def fit_variant(value, margin, keep, rounds, games, n_games, draws, rng):
    """rho je Runde und w_e: Punktwerte plus Partie-Bootstrap (gleiche Ziehung fuer alle Runden)."""
    sel = {}
    for r in ROUNDS:
        idx = np.flatnonzero(keep & (rounds == r))
        sel[r] = (value[idx], margin[idx], games[idx])
    point_rho = [spearman(sel[r][0], sel[r][1]) for r in ROUNDS]
    boot_rho = np.full((draws, 5), np.nan)
    for b in range(draws):
        counts = np.bincount(rng.integers(0, n_games, n_games), minlength=n_games)
        for k, r in enumerate(ROUNDS):
            v, m, g = sel[r]
            idx = np.repeat(np.arange(v.size), counts[g])
            boot_rho[b, k] = spearman(v[idx], m[idx])
    boot_w = np.array([profile_from_rho(row) for row in boot_rho])

    def ci(col):
        ok = col[np.isfinite(col)]
        if ok.size < 0.9 * col.size:
            return [None, None]
        return [float(np.percentile(ok, 2.5)), float(np.percentile(ok, 97.5))]

    w_point = profile_from_rho(point_rho)
    out = {"n_rows_per_round": {f"R{r}": int(sel[r][0].size) for r in ROUNDS},
           "n_games_per_round": {f"R{r}": int(np.unique(sel[r][2]).size) for r in ROUNDS},
           "rho": {f"R{r}": {"value": point_rho[k], "ci95": ci(boot_rho[:, k])}
                   for k, r in enumerate(ROUNDS)},
           "w_e": {f"R{r}": {"value": w_point[k], "ci95": ci(boot_w[:, k])} for k, r in enumerate(ROUNDS)},
           "w_e_list": [round(x, 4) for x in w_point],
           "w_e_list_clipped_0_1": [round(min(1.0, max(0.0, x)), 4) for x in w_point],
           "monotone_rho": bool(all(point_rho[i] < point_rho[i + 1] for i in range(4)))}
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--dumps", required=True, nargs="+", help="<name>=<dump.npz>")
    ap.add_argument("--data-dir", default="data", help="Verzeichnis der .pkl-Dateien des Dumps")
    ap.add_argument("--draws", type=int, default=1000)
    ap.add_argument("--seed", type=int, default=20261211)
    ap.add_argument("--note", default="", help="Freitext ins Artefakt (z.B. Lastlage)")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    t0, c0 = time.monotonic(), time.process_time()
    result = {
        "tool": "tools/probes/envelope_profile_fit.py",
        "prereg": "evaluations/PREREG_entity_g3_experiment_plan.md par.5 und par.10.3 Phase 1 Nr. 2 "
                  "(Faktor D); Definition PREREG_geometric_envelope.md par.8.5, engine/src/envelope.rs:31-40",
        "created": datetime.now().isoformat(timespec="seconds"),
        "args": vars(args),
        "units": {
            "grundmenge": "Dump-Zeilen (Stellungen der Fit-Partien, Zwei-Pass-Klasse) mit mask_vw > 0, "
                          "endlichem Wert und endlicher Marge, je Runde R1-R5",
            "einheit": "Zeile = Stellung (Record) aus Sicht der Seite am Zug; n je Runde in "
                       "n_rows_per_round, Partien in n_games_per_round",
            "rho": "Spearman (Mittelraenge) Wert gegen Endmarge je Runde",
            "w_e": "(rho(5) - rho(r)) / (rho(5) - rho(1)); Runde 5 ist 0 per Definition und Auflage par.4.1",
            "ci95": f"Perzentil-Bootstrap, Block = Partie, {args.draws} Ziehungen, Seed {args.seed}; je "
                    "Ziehung dieselbe Partienauswahl fuer alle Runden; w_e je Ziehung neu aus den "
                    "Ziehungs-rho gerechnet",
            "primaer": "Variante eu x unclamped (Wert = value_eu, was die Suche liest; Marge = "
                       "scores_unclamped-Differenz, Bestandsdefinition)",
        },
        "bestand_v23_b01": {"rho": DEFAULT_RHO, "w_e": DEFAULT_PROFILE,
                            "quelle": "PREREG_geometric_envelope.md par.8.5 / envelope.rs:40; frozen_v3, "
                                      "360 Stellungen je Runde"},
        "sides": {},
    }
    data_dir = Path(args.data_dir)
    n_games_total = 0
    for spec in args.dumps:
        name, path = spec.split("=", 1)
        print(f"== {name}: {path}", flush=True)
        with np.load(path, allow_pickle=False) as z:
            missing = [k for k in REQUIRED if k not in z.files]
            if missing:
                raise SystemExit(f"{path}: Felder fehlen {missing}")
            d = {k: z[k] for k in REQUIRED}
            values = {key: z[f].astype(np.float64) for key, f in VALUE_FIELDS.items() if f in z.files}
        games, margin_unc, rep = load_rows(d, data_dir)
        n_games = rep["n_games"]
        n_games_total += n_games
        rounds = d["round"].astype(np.int64)
        m_star = d["margin_eff_final"].astype(np.float64)
        base = (d["mask_vw"] > 0)
        rng = np.random.default_rng(args.seed)
        side = {"dump": path, "alignment": rep, "variants_available_values": sorted(values),
                "n_rows_total_per_round": {f"R{r}": int((rounds == r).sum()) for r in ROUNDS},
                "variants": {}}
        combos = [(v, "unclamped") for v in values] + [("eu", "mstar")]
        for v, mk in combos:
            marg = margin_unc if mk == "unclamped" else m_star
            keep = base & np.isfinite(values[v]) & np.isfinite(marg)
            tv = time.monotonic()
            res = fit_variant(values[v], marg, keep, rounds, games, n_games, args.draws, rng)
            side["variants"][f"{v}_{mk}"] = res
            print(f"   {v}/{mk}: rho " + " / ".join(f"{res['rho'][f'R{r}']['value']:.3f}" for r in ROUNDS)
                  + " | w_e " + " / ".join(f"{x:.2f}" for x in res["w_e_list"])
                  + f" | n " + "/".join(str(res["n_rows_per_round"][f"R{r}"]) for r in ROUNDS)
                  + f" ({time.monotonic() - tv:.0f} s)", flush=True)
        side["primary"] = side["variants"][f"{PRIMARY[0]}_{PRIMARY[1]}"]
        result["sides"][name] = side
    result["laufzeit"] = laufzeit_block(t0, cpu_start=c0, threads=1, n_games=n_games_total)
    result["laufzeit"]["hinweis"] = args.note or "neben laufender Self-Play-Erzeugung (Nebenlast, GEBREMST)"
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, ensure_ascii=False, indent=1) + "\n", encoding="utf-8", newline="\n")
    print(f"geschrieben: {out} ({time.monotonic() - t0:.1f} s)", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
