"""Block-Auswertung einer gepaarten Arena (Artefakt-Praefix `towers_a1_`, g2-Linie; frueher Name
`towers_arena_block_summary.py`, umbenannt E3 2026-12-20, weil es geteiltes Auswertungswerkzeug ist).

Liest je Seed das Arena-Artefakt und die drei Begleitartefakte (rounds, columns, plate_points) und druckt:
  - Margin je Partie, Seite B minus Seite A, auf BLOCK-Ebene (Blockgroesse 5): Mittel, SE, z; je Seed und gepoolt
  - Netto je Runde und die Randgroessen ueber alle Runden (Strafleiste, Spezialpunkte, vertikal, horizontal)
  - je Seite die Spalten-, Reihen- und Strafleisten-Kennzahlen und das Punkteniveau
  - die gepaarte Plattenpunkt-Differenz mit 95-Prozent-Intervall
  - das Urteil nach der registrierten Regel (PREREG_entity_shared_base_towers.md par.10):
    gepoolt z >= 2 TRAEGT, z <= -2 VERLIERT, sonst OFFEN

Aufruf (aus dem Projektordner):
    python -X utf8 tools/probes/arena_block_summary.py t4 g2-b54
    python -X utf8 tools/probes/arena_block_summary.py t5 g2-b53 --base g2-b38 --base-suffix _ep2
    python -X utf8 tools/probes/arena_block_summary.py t17 g2-b87 --extra t18:3

Reine Auswertung vorhandener Artefakte, kein Messlauf; schreibt nichts.
"""
import argparse
import glob
import json
import math
import statistics

BLOCK_SIZE = 5
ROUND_ALL_METRICS = ("floor_tiles", "special_points", "tiling_vertical", "tiling_horizontal")
SIDE_METRICS = ("spalten_max_hoehe", "spalten_ge4", "spalten_ge3", "zeilen_voll", "zeilen_fuellung_summe",
                "spezialfelder_belegt", "punkte", "strafleiste_gesamt")


def mean_se_z(values):
    mean = statistics.mean(values)
    se = statistics.stdev(values) / math.sqrt(len(values))
    return mean, se, mean / se


def load(path):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("tag", help="Arena-Tag, z.B. t4")
    parser.add_argument("candidate", help="Seite B ohne Seed-Suffix, z.B. g2-b54")
    parser.add_argument("--base", default="g2-b28", help="Seite A ohne Seed-Suffix")
    parser.add_argument("--base-suffix", default="",
                        help="Suffix der Seite A hinter dem Seed, z.B. _ep2 (Seite ohne Bloecke, -NoBlocksSide A)")
    parser.add_argument("--extra", action="append", default=[], metavar="TAG:SEED",
                        help="weiterer Lauf desselben Vergleichs, der mitgepoolt wird, z.B. t18:3 (dritter Seed)")
    args = parser.parse_args()

    runs = [(args.tag, 1), (args.tag, 2)]
    for item in args.extra:
        extra_tag, _, extra_seed = item.partition(":")
        if not extra_tag or not extra_seed.isdigit():
            raise SystemExit(f"--extra erwartet TAG:SEED, bekam {item!r}")
        runs.append((extra_tag, int(extra_seed)))

    pooled = []
    for run_tag, seed in runs:
        prefix = f"evaluations/artifacts/towers_a1_{run_tag}_s{seed}"
        pattern = f"{prefix}_{args.base}s{seed}{args.base_suffix}_vs_{args.candidate}s{seed}_*fixed200.json"
        matches = glob.glob(pattern)
        if not matches:
            print(f"Seed {seed}: Arena-Artefakt fehlt (noch nicht fertig oder nur .partial.json): {pattern}")
            continue
        if len(matches) > 1:
            raise SystemExit(f"Seed {seed}: mehrere Arena-Artefakte passen auf {pattern}: {matches}")
        arena = load(matches[0])
        pairs = arena["per_pair_scores"]
        if len(pairs) % BLOCK_SIZE:
            raise SystemExit(f"Seed {seed}: {len(pairs)} Paare sind nicht durch {BLOCK_SIZE} teilbar")
        pair_margin = [(p["b_score"] - p["a_score"]) / 2 for p in pairs]
        blocks = [sum(pair_margin[i:i + BLOCK_SIZE]) / BLOCK_SIZE for i in range(0, len(pair_margin), BLOCK_SIZE)]
        pooled += blocks
        runtime = arena["laufzeit"]
        print(f"Seed {seed}: n = {len(pairs)} Paare = {len(blocks)} Bloecke, Margin je Partie B-A "
              "%.2f SE %.2f z %.2f" % mean_se_z(blocks),
              f"| wanduhr_s {runtime['wanduhr_s']} s_je_partie {runtime['s_je_partie']:.2f}")

        seen = set()
        for row in load(f"{prefix}_rounds.json")["reports"][0]["rows"]:
            key = (row["metric"], row["round"])
            if key in seen:
                continue
            seen.add(key)
            if row["metric"] == "net" or (row["round"] == "all" and row["metric"] in ROUND_ALL_METRICS):
                print("    %s Runde %s: %.2f z %.2f" % (row["metric"], row["round"], row["mean"], row["z"] or 0))

        sides = load(f"{prefix}_columns.json")["arme"]["(einarmig)"]["seiten"]
        for name, side in sides.items():
            means = side["kennzahlen_mittel"]
            print(f"    {name}: volle_spalten {side['volle_spalten']:.2f} "
                  + " ".join(f"{key}={means[key]:.2f}" for key in SIDE_METRICS))

        plates = list(load(f"{prefix}_plate_points.json")["modell_reports"].values())[0]["gepaart"]["felder"]["platten"]
        print("    Plattenpunkte A-B %.2f [%.2f; %.2f]" % (plates["mittel"], *plates["ci95"]))

    if pooled:
        mean, se, z = mean_se_z(pooled)
        verdict = "TRAEGT" if z >= 2 else "VERLIERT" if z <= -2 else "OFFEN"
        print(f"gepoolt: {len(pooled)} Bloecke, Margin je Partie B-A {mean:.2f} SE {se:.2f} z {z:.2f} -> {verdict}")


if __name__ == "__main__":
    main()
