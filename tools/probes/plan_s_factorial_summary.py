"""Auswertung von g3 Plan S (2^(4-1), Generator D = ABC) nach PREREG_entity_g3_experiment_plan.md par.5 und par.6.

Liest je Plan-S-Seed die sieben Arena-Artefakte (S2-S8, Tags t20-t26 fuer Seed 1, t27-t33 fuer Seed 2) und ihre
Begleitartefakte (rounds, columns, plate_points). S1 traegt auf beiden Seiten dieselbe Spec; sein Effekt ist per
Aufbau 0 (Margin 0, Sieganteil 0,5) und wird nicht gespielt (par.5).

Messgroessen (par.6):
  - Faktoren B, C, D: Margin Seite B minus Seite A, Punkte je Partie, Block-Ebene (Blockgroesse 5).
  - Faktor A (M4): Sieganteil von Seite B je Block; Margin nur berichtet (par.6, par.8 Nr. 8).
  - Haupteffekt: Mittel der vier Laeufe mit Stufe "an" minus Mittel der vier mit "aus". TRAEGT bei z >= 2,
    VERLIERT bei z <= -2, sonst kein Effekt nachgewiesen.
  - Fehler (par.6, "Fehler in Plan S"): SE aus den Block-SE der Arenen (Wurzel der Summe der Quadrate, je /4).
    Zusaetzlich berichtet, ohne Verdikt: SE aus dem Kontrast je Block (die sieben Laeufe eines Seeds teilen den
    Arena-Seed und damit die Startbedingungen, entity_g3_plan_s.ps1).
  - Zweifach-Wechselwirkungen nur in den vermengten Paaren AB=CD, AC=BD, AD=BC.

Daneben die sechs Standard-Kennzahlen (CLAUDE.md) je Lauf, B minus A, gepoolt ueber beide Seeds, und je Faktor
der Haupteffekt darauf (Beschreibung, kein Verdikt).

Aufruf (aus dem Projektordner):
    python -X utf8 tools/probes/plan_s_factorial_summary.py
Reine Auswertung vorhandener Artefakte, kein Messlauf. Schreibt evaluations/artifacts/plan_s_factorial_summary.json.
"""
import argparse
import json
import math
import statistics
import time

BLOCK_SIZE = 5
ART = "evaluations/artifacts"
# Lauf: (A Blattwert, B Einpass, C Reuse, D Profil), 1 = an (par.5, Tabelle)
DESIGN = {
    "S1": (0, 0, 0, 0), "S2": (1, 0, 0, 1), "S3": (0, 1, 0, 1), "S4": (1, 1, 0, 0),
    "S5": (0, 0, 1, 1), "S6": (1, 0, 1, 0), "S7": (0, 1, 1, 0), "S8": (1, 1, 1, 1),
}
FACTORS = ("A", "B", "C", "D")
# Lauf -> Spec-Kennung und Tag je Seed (tools/chains/entity_g3_plan_s.ps1)
RUNS = {"S2": ("g2-b94", 20), "S3": ("g2-b95", 21), "S4": ("g2-b96", 22), "S5": ("g2-b97", 23),
        "S6": ("g2-b98", 24), "S7": ("g2-b99", 25), "S8": ("g2-b100", 26)}
SEEDS = {1: (20261341, 0), 2: (20261342, 7)}  # Arena-Seed, Tag-Versatz
COLUMN_KEYS = ("spalten_max_hoehe", "spalten_ge4", "spalten_ge3", "zeilen_voll", "zeilen_fuellung_summe",
               "spezialfelder_belegt", "strafleiste_gesamt", "punkte")
ROUND_KEYS = ("net", "floor_tiles", "long_draft_tiles", "short_draft_tiles", "rows_completed", "floor_drafts")


def load(path):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def mean_se(values):
    m = statistics.mean(values)
    se = statistics.stdev(values) / math.sqrt(len(values)) if len(values) > 1 else float("nan")
    return m, se


def paths(run, seed):
    spec, tag = RUNS[run]
    arena_seed, offset = SEEDS[seed]
    t = tag + offset
    stem = f"{ART}/plan_s_t{t}_{spec}s{seed}"
    return {"tag": f"t{t}", "name": f"{spec}s{seed}", "arena": f"{stem}_vs_g2-b90s{seed}_s{arena_seed}_fixed200.json",
            "rounds": f"{stem}_rounds.json", "columns": f"{stem}_columns.json", "plates": f"{stem}_plate_points.json"}


def block_series(arena):
    """Margin je Partie (B minus A) und Sieganteil von B je Block, in Paar-Reihenfolge."""
    # Achtung: die Zaehler in arena["blocks"] sind KUMULIERT (done_pairs 5, 10, 15, ...), darum kommen die Siege
    # hier aus per_pair_scores: a_wins_pair = Siege von A in den zwei Partien des Paars (0..2).
    pairs = sorted(arena["per_pair_scores"], key=lambda p: p["pair_index"])
    b_total = sum(2 - p["a_wins_pair"] for p in pairs)
    if b_total != arena["b_wins_total"]:
        raise SystemExit(f"Siege B aus per_pair_scores {b_total} != b_wins_total {arena['b_wins_total']} "
                         f"(Remis oder Feldbedeutung anders als angenommen)")
    margins, wins = [], []
    for i in range(0, len(pairs), BLOCK_SIZE):
        chunk = pairs[i:i + BLOCK_SIZE]
        margins.append(statistics.mean((p["b_score"] - p["a_score"]) / 2 for p in chunk))
        wins.append(statistics.mean((2 - p["a_wins_pair"]) / 2 for p in chunk))
    return margins, wins


def contrast(values_by_run, factor_index):
    """Mittel 'an' minus Mittel 'aus' je Block; values_by_run[run] = Liste je Block (S1 = 0)."""
    n = len(next(iter(values_by_run.values())))
    out = []
    for b in range(n):
        on = [values_by_run[r][b] for r, lv in DESIGN.items() if lv[factor_index] == 1]
        off = [values_by_run[r][b] for r, lv in DESIGN.items() if lv[factor_index] == 0]
        out.append(statistics.mean(on) - statistics.mean(off))
    return out


def interaction_contrast(values_by_run, i, j):
    n = len(next(iter(values_by_run.values())))
    out = []
    for b in range(n):
        plus = [values_by_run[r][b] for r, lv in DESIGN.items() if lv[i] == lv[j]]
        minus = [values_by_run[r][b] for r, lv in DESIGN.items() if lv[i] != lv[j]]
        out.append(statistics.mean(plus) - statistics.mean(minus))
    return out


def registered_effect(run_stats, factor_index):
    """Haupteffekt aus den Laufmitteln, SE aus den Block-SE (par.6): sqrt(sum se^2)/4, S1 mit SE 0."""
    on = [r for r, lv in DESIGN.items() if lv[factor_index] == 1]
    off = [r for r, lv in DESIGN.items() if lv[factor_index] == 0]
    eff = statistics.mean(run_stats[r][0] for r in on) - statistics.mean(run_stats[r][0] for r in off)
    se = math.sqrt(sum(run_stats[r][1] ** 2 for r in on + off)) / 4
    return eff, se, eff / se if se > 0 else float("nan")


def verdict(z):
    if z >= 2:
        return "TRAEGT"
    if z <= -2:
        return "VERLIERT"
    return "kein Effekt nachgewiesen"


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--out", default=f"{ART}/plan_s_factorial_summary.json")
    args = ap.parse_args()
    t0, c0 = time.time(), time.process_time()

    per_seed = {}
    for seed in (1, 2):
        margins, wins, runs_meta = {}, {}, {}
        for run in RUNS:
            p = paths(run, seed)
            arena = load(p["arena"])
            if arena.get("done_pairs") != 200 or not arena.get("fixed_length"):
                raise SystemExit(f"{p['arena']}: done_pairs {arena.get('done_pairs')}, fixed_length "
                                 f"{arena.get('fixed_length')} (erwartet 200 / True)")
            m, w = block_series(arena)
            margins[run], wins[run] = m, w
            runs_meta[run] = {"tag": p["tag"], "name": p["name"], "artefakt": p["arena"],
                              "siege_b": arena["b_wins_total"], "siege_a": arena["a_wins_total"],
                              "laufzeit": arena.get("laufzeit")}
        n_blocks = len(margins["S2"])
        margins["S1"] = [0.0] * n_blocks
        wins["S1"] = [0.5] * n_blocks
        per_seed[seed] = {"margins": margins, "wins": wins, "meta": runs_meta, "n_blocks": n_blocks}

    def pooled(key):
        return {run: per_seed[1][key][run] + per_seed[2][key][run] for run in DESIGN}

    report = {"prereg": "evaluations/PREREG_entity_g3_experiment_plan.md par.5, par.6",
              "grundmenge": "Bloecke zu 5 Paaren (10 Partien), 40 je Seed, gepoolt 80; je Lauf Seite B = Spec des "
                            "Laufs, Seite A = g2-b90sN; Netz g2-b87sN",
              "einheit": {"margin": "Punkte je Partie, B minus A", "sieganteil": "Anteil Siege von B je Block"},
              "laeufe": {}, "haupteffekte": {}, "wechselwirkungen": {}, "kennzahlen": {}}

    # Je Lauf: Margin und Sieganteil je Seed und gepoolt
    for metric, key in (("margin", "margins"), ("sieganteil", "wins")):
        series = pooled(key)
        for run in RUNS:
            entry = report["laeufe"].setdefault(run, {"seeds": {s: per_seed[s]["meta"][run] for s in (1, 2)}})
            for seed in (1, 2):
                m, se = mean_se(per_seed[seed][key][run])
                entry.setdefault(metric, {})[f"s{seed}"] = {"mittel": m, "se": se,
                                                            "z": (m - (0.5 if key == "wins" else 0)) / se}
            m, se = mean_se(series[run])
            entry[metric]["gepoolt"] = {"mittel": m, "se": se, "z": (m - (0.5 if key == "wins" else 0)) / se,
                                        "n_bloecke": len(series[run])}

    # Haupteffekte
    for fi, f in enumerate(FACTORS):
        key, metric = ("wins", "sieganteil") if f == "A" else ("margins", "margin")
        series = pooled(key)
        run_stats = {r: mean_se(series[r]) if r != "S1" else (series[r][0], 0.0) for r in DESIGN}
        eff, se, z = registered_effect(run_stats, fi)
        paired = contrast(series, fi)
        pm, pse = mean_se(paired)
        seeds = {}
        for seed in (1, 2):
            ss = per_seed[seed][key]
            rs = {r: mean_se(ss[r]) if r != "S1" else (ss[r][0], 0.0) for r in DESIGN}
            e, s_, zz = registered_effect(rs, fi)
            seeds[f"s{seed}"] = {"effekt": e, "se": s_, "z": zz}
        entry = {"messgroesse": metric, "effekt": eff, "se": se, "z": z, "verdikt": verdict(z),
                 "je_seed": seeds, "gepaart_je_block": {"effekt": pm, "se": pse, "z": pm / pse}}
        if f == "A":
            ms = pooled("margins")
            mstats = {r: mean_se(ms[r]) if r != "S1" else (0.0, 0.0) for r in DESIGN}
            e, s_, zz = registered_effect(mstats, fi)
            entry["margin_berichtet"] = {"effekt": e, "se": s_, "z": zz}
        report["haupteffekte"][f] = entry

    # Vermengte Zweifach-Wechselwirkungen auf der Margin
    ms = pooled("margins")
    for (i, j), alias in (((0, 1), "AB=CD"), ((0, 2), "AC=BD"), ((0, 3), "AD=BC")):
        signs = {r: (1 if lv[i] == lv[j] else -1) for r, lv in DESIGN.items()}
        stats = {r: mean_se(ms[r]) if r != "S1" else (0.0, 0.0) for r in DESIGN}
        eff = (statistics.mean(stats[r][0] for r in DESIGN if signs[r] == 1)
               - statistics.mean(stats[r][0] for r in DESIGN if signs[r] == -1))
        se = math.sqrt(sum(stats[r][1] ** 2 for r in DESIGN)) / 4
        pm, pse = mean_se(interaction_contrast(ms, i, j))
        report["wechselwirkungen"][alias] = {"effekt": eff, "se": se, "z": eff / se,
                                             "gepaart_je_block": {"effekt": pm, "se": pse, "z": pm / pse}}

    # Sechs Standard-Kennzahlen je Lauf (gepoolt ueber die Seeds: Mittel der zwei Seed-Werte, je 400 Partien)
    for run in RUNS:
        kz = {"seiten": {}, "differenz_b_minus_a": {}, "runden": {}, "platten_je_kriterium": {}}
        acc = {}
        for seed in (1, 2):
            p = paths(run, seed)
            col = load(p["columns"])["arme"]["(einarmig)"]["seiten"]
            a_name, b_name = f"g2-b90s{seed}", p["name"]
            for side, nm in (("A", a_name), ("B", b_name)):
                for k in COLUMN_KEYS + ("volle_spalten", "margin"):
                    v = col[nm]["volle_spalten"] if k == "volle_spalten" else col[nm]["kennzahlen_mittel"][k]
                    acc.setdefault((side, k), []).append(v)
            rows = load(p["rounds"])["reports"][0]["rows"]
            for row in rows:
                if row["metric"] in ROUND_KEYS:
                    acc.setdefault(("R", row["metric"], row["round"]), []).append(row["mean"])
            pl = list(load(p["plates"])["modell_reports"].values())[0]
            for side, nm in (("A", a_name), ("B", b_name)):
                for crit, val in pl["modelle"][nm]["je_kriterium"].items():
                    v = val.get("mittel") if isinstance(val, dict) else val
                    acc.setdefault(("P", side, crit), []).append(v)
        for key, vals in acc.items():
            v = statistics.mean(x for x in vals if x is not None) if any(x is not None for x in vals) else None
            if key[0] in ("A", "B"):
                kz["seiten"].setdefault(key[0], {})[key[1]] = v
            elif key[0] == "R":
                kz["runden"].setdefault(key[1], {})[f"R{key[2]}"] = v
            else:
                kz["platten_je_kriterium"].setdefault(key[1], {})[key[2]] = v
        for k in COLUMN_KEYS + ("volle_spalten",):
            kz["differenz_b_minus_a"][k] = kz["seiten"]["B"][k] - kz["seiten"]["A"][k]
        report["kennzahlen"][run] = kz

    # Haupteffekt je Faktor auf den Differenzen der Kennzahlen (Beschreibung, kein Verdikt)
    eff_kz = {}
    for fi, f in enumerate(FACTORS):
        eff_kz[f] = {}
        for k in COLUMN_KEYS + ("volle_spalten",):
            vals = {r: (report["kennzahlen"][r]["differenz_b_minus_a"][k] if r != "S1" else 0.0) for r in DESIGN}
            on = [vals[r] for r, lv in DESIGN.items() if lv[fi] == 1]
            off = [vals[r] for r, lv in DESIGN.items() if lv[fi] == 0]
            eff_kz[f][k] = statistics.mean(on) - statistics.mean(off)
    report["kennzahlen_haupteffekte"] = eff_kz

    report["laufzeit"] = {"wanduhr_s": round(time.time() - t0, 2), "cpu_s": round(time.process_time() - c0, 2),
                          "threads": 1, "s_je_partie": None}
    with open(args.out, "w", encoding="utf-8") as handle:
        json.dump(report, handle, ensure_ascii=False, indent=1)

    print("Lauf  Tag(s1/s2)  Margin s1   s2     gepoolt (SE, z)        Sieganteil B gepoolt")
    for run in RUNS:
        e = report["laeufe"][run]
        tags = "/".join(per_seed[s]["meta"][run]["tag"] for s in (1, 2))
        mg, w = e["margin"], e["sieganteil"]["gepoolt"]
        print(f"{run}  {tags:9s}  {mg['s1']['mittel']:+6.2f}  {mg['s2']['mittel']:+6.2f}   "
              f"{mg['gepoolt']['mittel']:+6.2f} ({mg['gepoolt']['se']:.2f}, {mg['gepoolt']['z']:+.2f})   "
              f"{w['mittel']:.4f} (z {w['z']:+.2f})")
    print("\nHaupteffekte (par.6; SE aus Block-SE; daneben gepaart je Block)")
    for f, e in report["haupteffekte"].items():
        s1, s2 = e["je_seed"]["s1"], e["je_seed"]["s2"]
        print(f"{f} [{e['messgroesse']}] {e['effekt']:+.4f} SE {e['se']:.4f} z {e['z']:+.2f} -> {e['verdikt']}; "
              f"s1 z {s1['z']:+.2f}, s2 z {s2['z']:+.2f}; gepaart z {e['gepaart_je_block']['z']:+.2f}")
        if "margin_berichtet" in e:
            mb = e["margin_berichtet"]
            print(f"   A auf der Margin (berichtet): {mb['effekt']:+.2f} SE {mb['se']:.2f} z {mb['z']:+.2f}")
    print("\nVermengte Wechselwirkungen (Margin)")
    for a, e in report["wechselwirkungen"].items():
        print(f"{a}: {e['effekt']:+.2f} SE {e['se']:.2f} z {e['z']:+.2f}; gepaart z {e['gepaart_je_block']['z']:+.2f}")
    print(f"\nArtefakt: {args.out}")


if __name__ == "__main__":
    main()
