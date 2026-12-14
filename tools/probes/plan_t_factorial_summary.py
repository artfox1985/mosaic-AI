"""Auswertung von g3 Plan T (2^(4-1), Generator E = ACD) nach PREREG_entity_g3_experiment_plan.md par.3 und par.6.

Faktoren: A Fenster (26.000 / 52.000), C Form-Ziel, D Chip-Gedaechtnis, E Weight Decay. Acht Zellen g3-b01..b08, je
Trainings-Seed 1 und 2; je Trainings-Seed zwei Arena-Seeds (tools/chains/entity_g3_plan_t_arena.ps1), Seite A =
g2-b87sN, Seite B = Kandidat g3-bXXsN, 200 Paare fester Laenge, zwei Paesse (Artefaktname _p2_).

Messgroesse (par.6): Margin Seite B minus Seite A, Punkte je Partie, Block-Ebene (Blockgroesse 5 Paare, innerhalb
eines Arena-Seeds). Haupteffekt: Mittel der vier Zellen mit Stufe "an" minus Mittel der vier mit "aus". TRAEGT bei
z >= 2, VERLIERT bei z <= -2, sonst kein Effekt nachgewiesen. Ausnahme Faktor D: umgekehrte Beweislast (par.3):
Chip-Eingang wird Standard ab g4, sofern z > -2; bei z <= -2 entscheidet der Nutzer.

Fehler (par.6, "Fehler in Plan T"):
  - se_block: Wurzel der Summe der Quadrate der Block-SE der acht Zellen, je /4.
  - se_seed: Seed-Streuung zwischen den zwei Trainings jeder Zelle (acht Freiheitsgrade); nur mit BEIDEN
    Trainings-Seeds berechenbar. Varianz je Training = Mittel(d^2)/2 (d = Differenz der Zell-Mittel s1 minus s2),
    Varianz des Effekts = diese Varianz / 4.
  - se_registriert: Wurzel(se_block^2 + se_seed^2), woertlich "Block-SE PLUS Seed-Streuung". ANMERKUNG: die
    Differenz d enthaelt das Block-Rauschen schon; se_seed allein ist daher die vollstaendigere Schaetzung, die
    Summe ist konservativ. Beide stehen im Artefakt. Mit nur einem Trainings-Seed gibt es keine Seed-Streuung;
    dann gilt se_block als vorlaeufig.
  - se_tau: Wurzel(se_block^2 + tau^2/(2 S)), tau^2 0,34 (PREREG_arena_seed_variance.md par.3), S = Zahl der
    Trainings-Seeds (Herleitung: Varianz je Zell-Mittel tau^2/S, acht Zellen, Faktor 1/16).
  - se_gepaart: SE des Kontrasts je Block (die Zellen eines Arena-Seeds teilen Startbedingungen und Bloecke); ohne
    Verdikt, wie in Plan S.
Zweifach-Wechselwirkungen nur in den vermengten Paaren AC=DE, AD=CE, AE=CD.

Daneben die sechs Standard-Kennzahlen je Zelle (B minus A, gepoolt ueber alle Arenen) und je Faktor der
Haupteffekt darauf (Beschreibung, kein Verdikt).

Aufruf (aus dem Projektordner):
    python -X utf8 tools/probes/plan_t_factorial_summary.py [--seeds 1|2|1,2]
Reine Auswertung vorhandener Artefakte, kein Messlauf. Schreibt evaluations/artifacts/plan_t_factorial_summary_s<seeds>.json.
"""
import argparse
import json
import math
import os
import statistics
import time

BLOCK_SIZE = 5
ART = "evaluations/artifacts"
PASSES = "p2"
TAU2 = 0.34
# Zelle: (A Fenster 52.000, C Form-Ziel, D Chip, E Weight Decay), 1 = an (par.3, Tabelle; E = ACD geprueft)
DESIGN = {
    "b01": (0, 0, 0, 0), "b02": (1, 0, 0, 1), "b03": (0, 1, 0, 1), "b04": (1, 1, 0, 0),
    "b05": (0, 0, 1, 1), "b06": (1, 0, 1, 0), "b07": (0, 1, 1, 0), "b08": (1, 1, 1, 1),
}
FACTORS = ("A", "C", "D", "E")
TAG_BASE = {1: 34, 2: 42}                        # Tag der Zelle b01 je Trainings-Seed
ARENA_SEEDS = {1: (20261351, 20261352), 2: (20261353, 20261354)}
INTERACTIONS = (("AC=DE", 0, 1), ("AD=CE", 0, 2), ("AE=CD", 0, 3))
COLUMN_KEYS = ("spalten_max_hoehe", "spalten_ge4", "spalten_ge3", "zeilen_voll", "zeilen_fuellung_summe",
               "spezialfelder_belegt", "strafleiste_gesamt", "punkte", "margin")
ROUND_KEYS = ("net", "floor_tiles", "long_draft_tiles", "short_draft_tiles", "rows_completed", "floor_drafts")
EFFECT_KEYS = COLUMN_KEYS + ("volle_spalten",)


def load(path):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def mean_se(values):
    m = statistics.mean(values)
    se = statistics.stdev(values) / math.sqrt(len(values)) if len(values) > 1 else float("nan")
    return m, se


def paths(cell, seed, arena_seed):
    tag = TAG_BASE[seed] + int(cell[1:]) - 1
    name = f"g3-{cell}s{seed}"
    stem = f"{ART}/plan_t_t{tag}_{PASSES}_{name}_s{arena_seed}"
    return {"tag": f"t{tag}", "name": name, "ref": f"g2-b87s{seed}",
            "arena": f"{ART}/plan_t_t{tag}_{PASSES}_{name}_vs_g2-b87s{seed}_s{arena_seed}_fixed200.json",
            "rounds": f"{stem}_rounds.json", "columns": f"{stem}_columns.json", "plates": f"{stem}_plate_points.json"}


def missing_files(seed):
    out = []
    for cell in DESIGN:
        for arena_seed in ARENA_SEEDS[seed]:
            p = paths(cell, seed, arena_seed)
            out += [p[k] for k in ("arena", "rounds", "columns", "plates") if not os.path.exists(p[k])]
    return out


def block_margins(arena):
    """Margin je Block (B minus A, Punkte je Partie) in Paar-Reihenfolge; Bloecke zu 5 Paaren."""
    pairs = sorted(arena["per_pair_scores"], key=lambda p: p["pair_index"])
    b_total = sum(2 - p["a_wins_pair"] for p in pairs)
    if b_total != arena["b_wins_total"]:
        raise SystemExit(f"Siege B aus per_pair_scores {b_total} != b_wins_total {arena['b_wins_total']}")
    return [statistics.mean((p["b_score"] - p["a_score"]) / 2 for p in pairs[i:i + BLOCK_SIZE])
            for i in range(0, len(pairs), BLOCK_SIZE)]


def on_off(vals, fi):
    on = [vals[c] for c, lv in DESIGN.items() if lv[fi] == 1]
    off = [vals[c] for c, lv in DESIGN.items() if lv[fi] == 0]
    return statistics.mean(on) - statistics.mean(off)


def sign_diff(vals, i, j):
    plus = [vals[c] for c, lv in DESIGN.items() if lv[i] == lv[j]]
    minus = [vals[c] for c, lv in DESIGN.items() if lv[i] != lv[j]]
    return statistics.mean(plus) - statistics.mean(minus)


def effect_block(series, contrast_fn):
    """Effekt aus den Zell-Mitteln; se_block (Wurzel der Summe der Block-SE^2 /4); se_gepaart (Kontrast je Block)."""
    stats = {c: mean_se(series[c]) for c in DESIGN}
    eff = contrast_fn({c: stats[c][0] for c in DESIGN})
    se_block = math.sqrt(sum(stats[c][1] ** 2 for c in DESIGN)) / 4
    n = len(next(iter(series.values())))
    per_block = [contrast_fn({c: series[c][b] for c in DESIGN}) for b in range(n)]
    pm, pse = mean_se(per_block)
    return eff, se_block, pm, pse


def effect_report(series, contrast_fn, per_seed_series, n_seeds):
    eff, se_block, pm, pse = effect_block(series, contrast_fn)
    out = {"effekt": eff, "se_block": se_block, "z_block": eff / se_block,
           "se_tau": math.sqrt(se_block ** 2 + TAU2 / (2 * n_seeds))}
    out["z_tau"] = eff / out["se_tau"]
    out["gepaart_je_block"] = {"effekt": pm, "se": pse, "z": pm / pse}
    if n_seeds == 2:
        cell_means = {s: {c: statistics.mean(per_seed_series[s][c]) for c in DESIGN} for s in (1, 2)}
        d2 = [(cell_means[1][c] - cell_means[2][c]) ** 2 for c in DESIGN]
        se_seed = math.sqrt(statistics.mean(d2) / 8)
        out["se_seed"] = se_seed
        out["z_seed"] = eff / se_seed
        out["se_registriert"] = math.sqrt(se_block ** 2 + se_seed ** 2)
        out["z_registriert"] = eff / out["se_registriert"]
        out["je_seed"] = {f"s{s}": effect_block(per_seed_series[s], contrast_fn)[0] for s in (1, 2)}
    else:
        out["se_registriert"] = se_block
        out["z_registriert"] = out["z_block"]
        out["hinweis"] = "nur ein Trainings-Seed: keine Seed-Streuung schaetzbar, se_block ist vorlaeufig"
    return out


def verdict(z, factor):
    if factor == "D":
        return "kein Verlust (z > -2): Standard ab g4" if z > -2 else "VERLIERT (z <= -2): an den Nutzer"
    return "TRAEGT" if z >= 2 else "VERLIERT" if z <= -2 else "kein Effekt nachgewiesen"


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--seeds", default=None, help="Trainings-Seeds, z.B. 1 oder 1,2 (Default: alle vollstaendigen)")
    ap.add_argument("--out", default=None)
    args = ap.parse_args()
    t0, c0 = time.time(), time.process_time()

    if args.seeds:
        seeds = tuple(int(s) for s in args.seeds.split(","))
    else:
        seeds = tuple(s for s in (1, 2) if not missing_files(s))
        for s in (1, 2):
            if s not in seeds:
                print(f"Trainings-Seed {s} unvollstaendig, uebersprungen: {len(missing_files(s))} Artefakte fehlen")
    if not seeds:
        raise SystemExit("kein vollstaendiger Trainings-Seed")
    for s in seeds:
        miss = missing_files(s)
        if miss:
            raise SystemExit(f"Trainings-Seed {s}: {len(miss)} Artefakte fehlen, z.B. {miss[0]}")
    out_path = args.out or f"{ART}/plan_t_factorial_summary_s{''.join(str(s) for s in seeds)}.json"

    series = {s: {c: [] for c in DESIGN} for s in seeds}     # Margin je Block, Arena-Seeds hintereinander
    arena_meta, scores = {}, {}
    for s in seeds:
        for cell in DESIGN:
            for arena_seed in ARENA_SEEDS[s]:
                p = paths(cell, s, arena_seed)
                arena = load(p["arena"])
                if arena.get("done_pairs") != 200 or not arena.get("fixed_length"):
                    raise SystemExit(f"{p['arena']}: done_pairs {arena.get('done_pairs')}, fixed_length "
                                     f"{arena.get('fixed_length')} (erwartet 200 / True)")
                series[s][cell] += block_margins(arena)
                arena_meta.setdefault(cell, {})[f"s{s}_{arena_seed}"] = {
                    "tag": p["tag"], "artefakt": p["arena"], "siege_b": arena["b_wins_total"],
                    "siege_a": arena["a_wins_total"], "laufzeit": arena.get("laufzeit")}
                scores.setdefault(cell, {"A": [], "B": []})["A"].append(arena["avg_score_a"])
                scores[cell]["B"].append(arena["avg_score_b"])
    pooled = {c: [x for s in seeds for x in series[s][c]] for c in DESIGN}
    n_seeds = len(seeds)

    report = {"prereg": "evaluations/PREREG_entity_g3_experiment_plan.md par.3, par.6",
              "trainings_seeds": list(seeds),
              "grundmenge": f"Bloecke zu {BLOCK_SIZE} Paaren ({2 * BLOCK_SIZE} Partien), 40 je Arena-Seed, "
                            f"{len(pooled['b01'])} je Zelle gepoolt; Seite B = g3-bXXsN, Seite A = g2-b87sN; "
                            f"Pass-Einstellung {PASSES} (zwei Paesse)",
              "einheit": {"margin": "Punkte je Partie, B minus A", "punkte": "eigene Punkte je Partie"},
              "tau2": TAU2, "laeufe": {}, "haupteffekte": {}, "wechselwirkungen": {}, "kennzahlen": {}}

    for cell in DESIGN:
        m, se = mean_se(pooled[cell])
        entry = {"stufen_ACDE": "".join(map(str, DESIGN[cell])),
                 "margin": {"mittel": m, "se": se, "z": m / se, "n_bloecke": len(pooled[cell])},
                 "punkte_a": statistics.mean(scores[cell]["A"]), "punkte_b": statistics.mean(scores[cell]["B"]),
                 "je_trainings_seed": {}, "arenen": arena_meta[cell]}
        for s in seeds:
            ms, ses = mean_se(series[s][cell])
            entry["je_trainings_seed"][f"s{s}"] = {"mittel": ms, "se": ses, "z": ms / ses}
        report["laeufe"][f"g3-{cell}"] = entry

    for fi, f in enumerate(FACTORS):
        e = effect_report(pooled, lambda v, fi=fi: on_off(v, fi), series, n_seeds)
        e["verdikt"] = verdict(e["z_registriert"], f)
        report["haupteffekte"][f] = e
    for alias, i, j in INTERACTIONS:
        report["wechselwirkungen"][alias] = effect_report(pooled, lambda v, i=i, j=j: sign_diff(v, i, j),
                                                          series, n_seeds)

    # Sechs Standard-Kennzahlen je Zelle (gepoolt: Mittel ueber Trainings-Seeds und Arena-Seeds)
    for cell in DESIGN:
        acc = {}
        for s in seeds:
            for arena_seed in ARENA_SEEDS[s]:
                p = paths(cell, s, arena_seed)
                col = load(p["columns"])["arme"]["(einarmig)"]["seiten"]
                for side, nm in (("A", p["ref"]), ("B", p["name"])):
                    for k in EFFECT_KEYS:
                        v = col[nm]["volle_spalten"] if k == "volle_spalten" else col[nm]["kennzahlen_mittel"][k]
                        acc.setdefault(("S", side, k), []).append(v)
                for row in load(p["rounds"])["reports"][0]["rows"]:
                    if row["metric"] in ROUND_KEYS:
                        acc.setdefault(("R", row["metric"], row["round"]), []).append(row["mean"])
                pl = list(load(p["plates"])["modell_reports"].values())[0]
                for side, nm in (("A", p["ref"]), ("B", p["name"])):
                    for crit, val in pl["modelle"][nm]["je_kriterium"].items():
                        acc.setdefault(("P", side, crit), []).append(val.get("mittel") if isinstance(val, dict) else val)
        kz = {"seiten": {}, "differenz_b_minus_a": {}, "runden": {}, "platten_je_kriterium": {},
              "platten_differenz_b_minus_a": {}}
        for key, vals in acc.items():
            vals = [x for x in vals if x is not None]
            v = statistics.mean(vals) if vals else None
            if key[0] == "S":
                kz["seiten"].setdefault(key[1], {})[key[2]] = v
            elif key[0] == "R":
                kz["runden"].setdefault(key[1], {})[f"R{key[2]}"] = v
            else:
                kz["platten_je_kriterium"].setdefault(key[1], {})[key[2]] = v
        for k in EFFECT_KEYS:
            kz["differenz_b_minus_a"][k] = kz["seiten"]["B"][k] - kz["seiten"]["A"][k]
        # "margin" ist je Seite aus eigener Sicht (A = -B); B minus A zaehlte sie doppelt. Registriert ist die
        # Margin von Seite B (Punkte je Partie, B minus A).
        kz["differenz_b_minus_a"]["margin"] = kz["seiten"]["B"]["margin"]
        for crit, vb in kz["platten_je_kriterium"]["B"].items():
            va = kz["platten_je_kriterium"]["A"].get(crit)
            kz["platten_differenz_b_minus_a"][crit] = None if va is None or vb is None else vb - va
        report["kennzahlen"][f"g3-{cell}"] = kz

    # Haupteffekt je Faktor auf den Differenzen der Kennzahlen (Beschreibung, kein Verdikt)
    cells = list(DESIGN)
    report["kennzahlen_haupteffekte"] = {}
    for fi, f in enumerate(FACTORS):
        eff = {k: on_off({c: report["kennzahlen"][f"g3-{c}"]["differenz_b_minus_a"][k] for c in cells}, fi)
               for k in EFFECT_KEYS}
        crits = report["kennzahlen"]["g3-b01"]["platten_differenz_b_minus_a"]
        eff["platten"] = {}
        for crit in crits:
            vals = {c: report["kennzahlen"][f"g3-{c}"]["platten_differenz_b_minus_a"].get(crit) for c in cells}
            eff["platten"][crit] = None if any(v is None for v in vals.values()) else on_off(vals, fi)
        eff["runden_net"] = {}
        for rnd in report["kennzahlen"]["g3-b01"]["runden"]["net"]:
            eff["runden_net"][rnd] = on_off({c: report["kennzahlen"][f"g3-{c}"]["runden"]["net"][rnd] for c in cells}, fi)
        report["kennzahlen_haupteffekte"][f] = eff

    report["laufzeit"] = {"wanduhr_s": round(time.time() - t0, 2), "cpu_s": round(time.process_time() - c0, 2),
                          "threads": 1, "s_je_partie": None}
    with open(out_path, "w", encoding="utf-8") as handle:
        json.dump(report, handle, ensure_ascii=False, indent=1)

    print("Zelle    ACDE  Margin  SE    z      Punkte A / B   (je Seed: Margin)")
    for cell, e in report["laeufe"].items():
        m = e["margin"]
        per = "  ".join(f"s{s} {e['je_trainings_seed'][f's{s}']['mittel']:+.2f}" for s in seeds)
        print(f"{cell}  {e['stufen_ACDE']}  {m['mittel']:+6.2f}  {m['se']:.2f}  {m['z']:+5.2f}  "
              f"{e['punkte_a']:.2f} / {e['punkte_b']:.2f}   {per}")
    print("\nHaupteffekte (par.6): Effekt | se_block z | se_gepaart z | se_tau z | se_seed z | se_registriert z -> Verdikt")
    for f, e in report["haupteffekte"].items():
        seed_part = f" | {e['se_seed']:.3f} {e['z_seed']:+.2f}" if "se_seed" in e else " | (kein se_seed)"
        print(f"{f} {e['effekt']:+.3f} | {e['se_block']:.3f} {e['z_block']:+.2f} | "
              f"{e['gepaart_je_block']['se']:.3f} {e['gepaart_je_block']['z']:+.2f} | "
              f"{e['se_tau']:.3f} {e['z_tau']:+.2f}{seed_part} | {e['se_registriert']:.3f} "
              f"{e['z_registriert']:+.2f} -> {e['verdikt']}")
    print("\nVermengte Wechselwirkungen (Margin)")
    for a, e in report["wechselwirkungen"].items():
        print(f"{a}: {e['effekt']:+.3f} | se_block {e['se_block']:.3f} z {e['z_block']:+.2f} | gepaart z "
              f"{e['gepaart_je_block']['z']:+.2f} | se_registriert {e['se_registriert']:.3f} z {e['z_registriert']:+.2f}")
    print(f"\nArtefakt: {out_path}")


if __name__ == "__main__":
    main()
