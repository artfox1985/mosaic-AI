# -*- coding: utf-8 -*-
"""Abnahme des Neuziehens an Zweierwahlen (PREREG_deviation_diversity_rebuild.md par.5, Bauform-Pruefungen Nr. 1-4).

Liest die zwei Laeufe der Abnahme (B = Knopf aus, N = MOSAIC_DEVIATE_MIN_LEGAL 3, Rezept
models/deviate_redraw_acceptance.recipe.json) und als Referenz dieselben Seeds aus dem Vergleichskorpus
data/compare_g4_nost. Braucht kein Netz.

GRUNDMENGE: die Partien der beiden Laeufe (je 200), gepaart nach `game_seed`; Weg-C-Stellen = Records mit
`deviation.source == "wegc"` und `rel == 0`. EINHEIT: Partien bzw. Stellen.

Pruefungen:
  Nr. 0  B gegen compare_g4_nost (gleiche Seeds): jede Partie Record fuer Record gleich (Wheel-Pruefung).
  Nr. 1  N: keine Weg-C-Stelle mit weniger als 3 legalen Optionen (`len(valid_actions)`; Klasse ohne Wuerfel).
  Nr. 2  N gegen B: jede Partie, deren Stelle in B mindestens 3 Optionen hatte, Record fuer Record gleich
         (Feld `deviation.redraws` gilt als additiv); jede Partie mit Zweierwahl in B hat in N redraws >= 1.
  Nr. 3  N: an keiner Stelle ist der gespielte Zug der Suchzug. Aus den Records NICHT pruefbar: `policy` ist das
         Policy-Ziel, nicht der gespielte Suchzug (Bestand B zeigt dasselbe Muster). Berichtet wird deshalb der
         Abgleich gegen den eindeutigen argmax des Ziels fuer B und N; gesichert ist Nr. 3 durch den unveraenderten
         Ausschluss in `deviation_best_action` und dessen Test.
  Nr. 4  `search_prior_divergence_map.annotate_games` liest N fehlerfrei.
Beschreibend: Partien ohne Abweichung, Verteilung von redraws, Runde der Stelle, Punkte und Margin.

Aufruf: python -X utf8 -u tools/probes/deviate_redraw_acceptance.py --out evaluations/artifacts/deviate_redraw_acceptance.json
"""
from __future__ import annotations

import argparse
import glob
import json
import os
import sys
import time
from collections import Counter
from pathlib import Path

_ROOT = Path(__file__).resolve().parent.parent.parent
for _p in (_ROOT, _ROOT / "engine" / "py", _ROOT / "tools", _ROOT / "tools" / "probes"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

import corpus_io  # noqa: E402
from generator_repro_probe import _first_divergence  # noqa: E402

PREREG = "evaluations/PREREG_deviation_diversity_rebuild.md par.5"
IGNORE = ("game_id",)


def _generation_order(path: str):
    """Dateien in Erzeugungsreihenfolge: Zeitstempel des Laufs, dann die Partienummer `_g<n>` numerisch
    (lexikographisch stuende g1000 vor g20)."""
    stem = Path(path).stem
    head, _, g = stem.rpartition("_g")
    return (head, int(g) if g.isdigit() else 0)


def load_games(pattern: str, limit_seeds: set | None = None) -> dict:
    """Partien je `game_seed`. Mit `limit_seeds` wird abgebrochen, sobald alle gefunden sind: der Vergleichskorpus
    hat 1.443 Dateien, gebraucht werden nur die ersten Seeds (Basis-Seed wie die Abnahme)."""
    games: dict = {}
    for f in sorted(glob.glob(pattern), key=_generation_order):
        for r in corpus_io.load_records(f):
            s = r["game_seed"]
            if limit_seeds is not None and s not in limit_seeds:
                continue
            games.setdefault(s, []).append(r)
        if limit_seeds is not None and len(games) >= len(limit_seeds):
            break
    return games


def wegc_site(game: list):
    for r in game:
        d = r.get("deviation")
        if d and d.get("source") == "wegc" and d.get("rel") == 0:
            return r
    return None


def unique_argmax_action(policy):
    """Aktion mit der eindeutig hoechsten Masse der Suchverteilung (`policy` = Liste von {action, prob}); None bei
    Gleichstand."""
    if not policy:
        return None
    m = max(e["prob"] for e in policy)
    top = [e["action"] for e in policy if e["prob"] == m]
    return top[0] if len(top) == 1 else None


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--acc-dir", default="data/deviate_redraw_acceptance")
    ap.add_argument("--ref-dir", default="data/compare_g4_nost")
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)
    t0 = time.time()

    B = load_games(os.path.join(args.acc_dir, "selfplay_g3-b31s1-policy-nost-accB_*.pkl"))
    N = load_games(os.path.join(args.acc_dir, "selfplay_g3-b31s1-policy-nost-accN_*.pkl"))
    seeds = sorted(set(B) & set(N))
    print(f"B {len(B)} Partien, N {len(N)} Partien, gemeinsam {len(seeds)}", flush=True)
    R = load_games(os.path.join(args.ref_dir, "selfplay_g3-b31s1-policy-nost_*.pkl"), set(B))
    print(f"Referenz compare_g4_nost: {len(R)} Partien mit Seeds aus B", flush=True)

    out: dict = {"prereg": PREREG, "grundmenge": "Partien der Abnahme, gepaart nach game_seed", "n_B": len(B),
                 "n_N": len(N), "n_gepaart": len(seeds), "n_referenz": len(R)}

    # Nr. 0
    div0 = []
    for s in sorted(R):
        d = _first_divergence(R[s], B[s], ignore=IGNORE)
        if d is not None:
            div0.append({"seed": s, "schritt": d[0], "feld": d[1]})
    out["nr0_B_gleich_referenz"] = {"verglichen": len(R), "abweichend": len(div0), "beispiele": div0[:5]}

    # Nr. 1 - 3
    forced_in_N, eq_fail, redraw_missing, eq_ok, played_is_search, sites_N = [], [], [], 0, [], 0
    no_dev = {"B": 0, "N": 0}
    redraws = Counter()
    rounds = {"B": Counter(), "N": Counter()}
    for s in seeds:
        sb, sn = wegc_site(B[s]), wegc_site(N[s])
        if sb is None:
            no_dev["B"] += 1
        else:
            rounds["B"][sb["deviation"]["round"]] += 1
        if sn is None:
            no_dev["N"] += 1
        else:
            sites_N += 1
            rounds["N"][sn["deviation"]["round"]] += 1
            redraws[sn["deviation"].get("redraws")] += 1
            if len(sn["valid_actions"]) < 3:
                forced_in_N.append(s)
            top = unique_argmax_action(sn.get("policy"))
            if top is not None and sn.get("played_action") == top:
                played_is_search.append(s)
        if sb is not None and len(sb["valid_actions"]) >= 3:
            d = _first_divergence(B[s], N[s], ignore=IGNORE)
            if d is None:
                eq_ok += 1
            else:
                eq_fail.append({"seed": s, "schritt": d[0], "feld": d[1]})
        elif sb is not None:
            # Zweierwahl in B: in N entweder neu gezogen (redraws >= 1) oder keine Abweichung
            # (Runde endete vor der neuen Stelle; dann gibt es kein deviation-Feld).
            if sn is not None and not sn["deviation"].get("redraws"):
                redraw_missing.append(s)
    out["nr1_keine_zweierwahl_in_N"] = {"stellen_N": sites_N, "verstoesse": forced_in_N}
    out["nr2_N_gleich_B_bei_auswahl"] = {"gleich": eq_ok, "abweichend": eq_fail[:10], "n_abweichend": len(eq_fail),
                                         "zweierwahl_in_B_ohne_redraw_in_N": redraw_missing}
    played_is_top_B = [s for s in seeds if (x := wegc_site(B[s])) is not None
                       and (t := unique_argmax_action(x.get("policy"))) is not None and x.get("played_action") == t]
    out["nr3_abweichzug_nie_suchzug"] = {
        "pruefbar": False,
        "N_gespielt_gleich_argmax_ziel": played_is_search, "B_gespielt_gleich_argmax_ziel": played_is_top_B,
        "hinweis": "policy ist das Policy-Ziel, nicht der Suchzug; Ausschluss des Suchzugs per Code "
                   "(deviation_best_action exclude) und Test deviation_best_action_never_returns_the_excluded_search_move"}
    try:
        import search_prior_divergence_map as sdm
        flat = [r for s in seeds for r in N[s]]
        sdm.annotate_games(flat)
        out["nr4_annotate_games"] = "fehlerfrei"
    except Exception as e:  # Bauform-Befund, nicht verschlucken
        out["nr4_annotate_games"] = f"FEHLER: {type(e).__name__}: {e}"

    def margin_stats(G):
        pts, mar = [], []
        for s in seeds:
            site = wegc_site(G[s])
            fin = G[s][-1]
            sc = fin.get("scores")
            if not sc:
                continue
            pts.append(sum(sc) / 2)
            if site is not None:
                p = site["deviation"]["player"]
                mar.append(sc[p] - sc[1 - p])
        return {"punkte_mittel_je_seite": sum(pts) / max(len(pts), 1),
                "margin_abweichende_seite_mittel": sum(mar) / max(len(mar), 1), "n_margin": len(mar)}

    out["beschreibend"] = {
        "partien_ohne_abweichung": no_dev,
        "redraws_verteilung_N": {str(k): v for k, v in sorted(redraws.items(), key=lambda kv: str(kv[0]))},
        "runde_der_stelle": {k: dict(sorted(v.items())) for k, v in rounds.items()},
        "B": margin_stats(B), "N": margin_stats(N),
        "nicht_berichtet": "Reihen-, Spalten-, Strafleisten- und Plattenpunkte: Bauform-Abnahme, die Partien sind "
                           "kein Spielstaerke-Vergleich (Vielfalt darf kosten, par.6)",
    }
    gruen = (not div0 and not forced_in_N and not eq_fail and not redraw_missing
             and out["nr4_annotate_games"] == "fehlerfrei" and len(R) == len(B))
    out["bauform_abgenommen"] = gruen
    out["laufzeit"] = {"wanduhr_s": round(time.time() - t0, 1), "cpu_s": round(time.process_time(), 1), "threads": 1,
                       "s_je_partie": None}
    Path(args.out).write_text(json.dumps(out, ensure_ascii=False, indent=2), encoding="utf-8")
    print(json.dumps({k: out[k] for k in out if k.startswith("nr") or k in ("bauform_abgenommen",)},
                     ensure_ascii=False)[:2000], flush=True)
    return 0 if gruen else 1


if __name__ == "__main__":
    raise SystemExit(main())
