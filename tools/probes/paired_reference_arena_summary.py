"""Gepaarte Auswertung einer Arena gegen eine Bezugs-Arena mit gleichen Seeds und gleicher Seite A.

Leseregel (PREREG_entity_net_tiling.md par.4i-h-5, Hebel H1/H2; PREREG_entity_solver_target_head.md par.11 Arena 2):
je Block Margin(Kandidat) minus Margin(Bezug), Margin = Seite B minus Seite A in Punkten je Partie, Block = 5 Paare
(10 Partien) innerhalb eines Arena-Seeds; Mittel, SE und z ueber die gepoolten Bloecke aller Seeds. Gepaart wird nach
Blockposition; die Arena-Seeds der Bloecke und der Name von Seite A muessen in beiden Arenen gleich sein, sonst Abbruch.

Daneben die sechs Standard-Kennzahlen (CLAUDE.md, Teil 4): Seite B je Arena und Kandidat minus Bezug (Spalten,
Reihen, Strafleiste, Punkte, Margin), Plattenpunkte je Kriterium (gepaart A minus B je Arena) und Netto je Runde.

Aufruf (aus dem Projektordner), je Seed ein Paar KANDIDAT:BEZUG, Praefixe ohne "_vs_..."/"_s<seed>_...":
    python -X utf8 tools/probes/paired_reference_arena_summary.py \
        --pair g3_b20st2x_t95_p2_g3-b20s1:g3_b20st_t91_p2_g3-b20s1 \
        --pair g3_b20st2x_t96_p2_g3-b20s2:g3_b20st_t92_p2_g3-b20s2 --min-gain 2.0 --out <datei.json>

Reine Auswertung vorhandener Artefakte, kein Messlauf.
"""
import argparse
import glob
import json
import math
import statistics

ARTIFACTS = "evaluations/artifacts"
BLOCK_SIZE = 5
SIDE_METRICS = ("volle_spalten", "spalten_max_hoehe", "spalten_ge4", "spalten_ge3", "zeilen_voll",
                "zeilen_fuellung_summe", "lange_reihen_vollendet", "strafleiste_gesamt", "punkte", "margin")


def load(path):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def one(pattern):
    matches = glob.glob(pattern)
    if len(matches) != 1:
        raise SystemExit(f"erwartet genau eine Datei fuer {pattern}, gefunden {matches}")
    return matches[0]


def mean_se_z(values):
    mean = statistics.mean(values)
    se = statistics.stdev(values) / math.sqrt(len(values))
    return {"mean": mean, "se": se, "z": mean / se if se else None, "n_blocks": len(values)}


def arena_parts(prefix):
    base = f"{ARTIFACTS}/{prefix}"
    arena = load(one(f"{base}_vs_*_fixed200.json"))
    pairs = arena["per_pair_scores"]
    if len(pairs) % BLOCK_SIZE:
        raise SystemExit(f"{prefix}: {len(pairs)} Paare nicht durch {BLOCK_SIZE} teilbar")
    margins = [(p["b_score"] - p["a_score"]) / 2 for p in pairs]
    blocks = [statistics.mean(margins[i:i + BLOCK_SIZE]) for i in range(0, len(margins), BLOCK_SIZE)]
    block_seeds = [pairs[i]["block_seed"] for i in range(0, len(pairs), BLOCK_SIZE)]
    rounds = load(one(f"{base}_s*_rounds.json"))["reports"][0]["rows"]
    net = {}
    for row in rounds:
        if row["metric"] == "net" and row["round"] not in net:
            net[row["round"]] = row["mean"]
    sides = load(one(f"{base}_s*_columns.json"))["arme"]["(einarmig)"]["seiten"]
    side_b = sides[arena["name_b"]]
    side_metrics = {k: (side_b["volle_spalten"] if k == "volle_spalten" else side_b["kennzahlen_mittel"][k])
                    for k in SIDE_METRICS}
    plates = list(load(one(f"{base}_s*_plate_points.json"))["modell_reports"].values())[0]["gepaart"]
    plate_by_criterion = {k: {"a_minus_b": v["mittel"], "n_pairs": v["n_paare"]}
                          for k, v in plates["je_kriterium"].items()}
    return {
        "prefix": prefix, "name_a": arena["name_a"], "name_b": arena["name_b"],
        "sims_a": arena["sims_a"], "sims_b": arena["sims_b"], "n_pairs": len(pairs),
        "margin_b_minus_a": statistics.mean(margins), "blocks": blocks, "block_seeds": block_seeds,
        "net_per_round": net, "side_b": side_metrics,
        "plates_total_a_minus_b": plates["felder"]["platten"]["mittel"],
        "plates_by_criterion": plate_by_criterion, "laufzeit": arena.get("laufzeit"),
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--pair", action="append", required=True, metavar="KANDIDAT:BEZUG")
    parser.add_argument("--min-gain", type=float, default=2.0, help="Mindestgewinn Punkte je Partie")
    parser.add_argument("--min-z", type=float, default=2.0)
    parser.add_argument("--out", help="Ergebnis als JSON")
    args = parser.parse_args()

    runs, pooled = [], []
    for item in args.pair:
        cand_prefix, _, ref_prefix = item.partition(":")
        cand, ref = arena_parts(cand_prefix), arena_parts(ref_prefix)
        if cand["name_a"] != ref["name_a"] or cand["block_seeds"] != ref["block_seeds"]:
            raise SystemExit(f"{item}: Seite A oder Block-Seeds verschieden, keine Paarung moeglich")
        diffs = [c - r for c, r in zip(cand["blocks"], ref["blocks"])]
        pooled += diffs
        run = {"candidate": cand, "reference": ref, "paired_block_diff": mean_se_z(diffs),
               "side_b_diff": {k: cand["side_b"][k] - ref["side_b"][k] for k in SIDE_METRICS},
               "net_per_round_diff": {str(k): cand["net_per_round"][k] - ref["net_per_round"].get(k, 0.0)
                                      for k in cand["net_per_round"]}}
        runs.append(run)
        stat = run["paired_block_diff"]
        print(f"{cand_prefix} gegen {ref_prefix}: Seite A {cand['name_a']}, sims B {cand['sims_b']} gegen {ref['sims_b']}")
        print(f"  Margin B-A je Partie: Kandidat {cand['margin_b_minus_a']:.2f}, Bezug {ref['margin_b_minus_a']:.2f}")
        print(f"  gepaart je Block: {stat['mean']:.2f} SE {stat['se']:.2f} z {stat['z']:.2f} ({stat['n_blocks']} Bloecke)")
        print("  Netto je Runde (B-A), Kandidat minus Bezug: "
              + " ".join(f"R{k} {v:+.2f}" for k, v in run["net_per_round_diff"].items()))
        print("  Seite B, Kandidat | Bezug | Differenz:")
        for key in SIDE_METRICS:
            print(f"    {key}: {cand['side_b'][key]:.3f} | {ref['side_b'][key]:.3f} | {run['side_b_diff'][key]:+.3f}")
        print(f"  Plattenpunkte A-B: Kandidat {cand['plates_total_a_minus_b']:.2f}, Bezug {ref['plates_total_a_minus_b']:.2f}")
        for crit, value in cand["plates_by_criterion"].items():
            ref_value = ref["plates_by_criterion"].get(crit, {}).get("a_minus_b")
            print(f"    {crit}: {value['a_minus_b']:+.2f} (n {value['n_pairs']}) | Bezug "
                  + (f"{ref_value:+.2f}" if ref_value is not None else "-"))
        if cand["laufzeit"]:
            print(f"  laufzeit Kandidat: {cand['laufzeit']}")

    result = {"pooled": mean_se_z(pooled), "min_gain": args.min_gain, "min_z": args.min_z, "runs": runs}
    stat = result["pooled"]
    result["carries"] = stat["mean"] >= args.min_gain and (stat["z"] or 0) >= args.min_z
    print(f"gepoolt: {stat['n_blocks']} Bloecke, Kandidat minus Bezug {stat['mean']:.2f} SE {stat['se']:.2f} "
          f"z {stat['z']:.2f} -> {'TRAEGT' if result['carries'] else 'traegt nicht'} "
          f"(Schwelle +{args.min_gain} und z >= {args.min_z})")
    if args.out:
        with open(args.out, "w", encoding="utf-8") as handle:
            json.dump(result, handle, ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main()
