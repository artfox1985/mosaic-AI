"""Block-Auswertung einer Wert-Tausch-Arena aus tools/chains/entity_g2_value_swap_arena.ps1.

Gegenstueck zu tools/probes/towers_arena_block_summary.py (dort fest auf das Praefix `towers_a1_`), fuer die
Artefakte `evaluations/artifacts/value_swap_<tag>_s<seed>_*`. Liest je Seed das Arena-Artefakt und die drei
Begleitartefakte (rounds, columns, plate_points) und druckt:
  - Margin je Partie, Seite B minus Seite A, auf BLOCK-Ebene (Blockgroesse 5): Mittel, SE, z, 95-Prozent-Intervall;
    je Seed und gepoolt; dazu Siege, eigene Punkte und Strafleisten-Steine je Seite
  - Netto je Runde und die Randgroessen ueber alle Runden
  - je Seite die Spalten-, Reihen- und Strafleisten-Kennzahlen
  - die gepaarte Plattenpunkt-Differenz mit 95-Prozent-Intervall
  - mit --reference-loss den Anteil einer Bezugsgroesse (z.B. 16,71 Punkte aus W1), den Seite B zurueckgewinnt
Mit --pairs N wird das Arena-Artefakt `_fixed<N>.json` gelesen (Default 200, fuer Kurzlaeufe kleiner). Fehlt ein
Begleitartefakt, druckt das Werkzeug die Margin-Zeilen trotzdem und meldet das Fehlen je Datei.

Ein Urteil druckt das Werkzeug nicht; die Leseregel steht in der jeweiligen Prereg.

Aufruf (aus dem Projektordner):
    python -X utf8 tools/probes/value_swap_block_summary.py w7 --reference-loss 16.71

Reine Auswertung vorhandener Artefakte, kein Messlauf; schreibt nichts.
"""
import argparse
import glob
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from towers_arena_block_summary import (BLOCK_SIZE, ROUND_ALL_METRICS, SIDE_METRICS, load,  # noqa: E402
                                        mean_se_z)


def block_stats(blocks):
    """(Mittel, SE, z); SE und z NaN bei weniger als zwei Bloecken (Kurzlauf)."""
    if len(blocks) < 2:
        return sum(blocks) / len(blocks), float("nan"), float("nan")
    return mean_se_z(blocks)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("tag", help="Arena-Tag, z.B. w7")
    parser.add_argument("--reference-loss", type=float, default=None,
                        help="Bezugsgroesse in Punkten je Partie; gedruckt wird Margin / Bezug")
    parser.add_argument("--pairs", type=int, default=200,
                        help="Paarzahl im Artefakt-Suffix _fixed<N>.json (Default 200; kleiner fuer Kurzlaeufe)")
    args = parser.parse_args()

    pooled = []
    wins = [0, 0]
    for seed in (1, 2):
        prefix = f"evaluations/artifacts/value_swap_{args.tag}_s{seed}"
        pattern = f"{prefix}_*_fixed{args.pairs}.json"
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
        wins[0] += arena["a_wins_total"]
        wins[1] += arena["b_wins_total"]
        runtime = arena["laufzeit"]
        mean, se, z = block_stats(blocks)
        print(f"Seed {seed}: A = {arena['name_a']} ({arena['spec_a']}), B = {arena['name_b']} ({arena['spec_b']})")
        print(f"    n = {len(pairs)} Paare = {len(blocks)} Bloecke, Margin je Partie B-A {mean:.2f} SE {se:.2f} "
              f"z {z:.2f} | Siege A {arena['a_wins_total']} B {arena['b_wins_total']} "
              f"| Punkte A {arena['avg_score_a']:.2f} B {arena['avg_score_b']:.2f} "
              f"| Strafleiste A {arena['avg_floor_a']:.2f} B {arena['avg_floor_b']:.2f}")
        print(f"    laufzeit {runtime} mosaic_env {arena.get('mosaic_env')}")

        rounds_path = f"{prefix}_rounds.json"
        if Path(rounds_path).is_file():
            seen = set()
            for row in load(rounds_path)["reports"][0]["rows"]:
                key = (row["metric"], row["round"])
                if key in seen:
                    continue
                seen.add(key)
                if row["metric"] == "net" or (row["round"] == "all" and row["metric"] in ROUND_ALL_METRICS):
                    print("    %s Runde %s: %.2f z %.2f" % (row["metric"], row["round"], row["mean"], row["z"] or 0))
        else:
            print(f"    Begleitartefakt fehlt: {rounds_path} (Netto je Runde nicht gedruckt)")

        columns_path = f"{prefix}_columns.json"
        if Path(columns_path).is_file():
            sides = load(columns_path)["arme"]["(einarmig)"]["seiten"]
            for name, side in sides.items():
                means = side["kennzahlen_mittel"]
                print(f"    {name}: volle_spalten {side['volle_spalten']:.2f} "
                      + " ".join(f"{key}={means[key]:.2f}" for key in SIDE_METRICS))
        else:
            print(f"    Begleitartefakt fehlt: {columns_path} (Spalten-/Reihen-/Strafleisten-Kennzahlen nicht gedruckt)")

        plates_path = f"{prefix}_plate_points.json"
        if Path(plates_path).is_file():
            plates = list(load(plates_path)["modell_reports"].values())[0]["gepaart"]["felder"]["platten"]
            print("    Plattenpunkte A-B %.2f [%.2f; %.2f]" % (plates["mittel"], *plates["ci95"]))
        else:
            print(f"    Begleitartefakt fehlt: {plates_path} (Plattenpunkte nicht gedruckt)")

    if pooled:
        mean, se, z = block_stats(pooled)
        print(f"gepoolt: {len(pooled)} Bloecke, Margin je Partie B-A {mean:.2f} SE {se:.2f} z {z:.2f} "
              f"95-%-Intervall {mean - 1.96 * se:.2f} bis {mean + 1.96 * se:.2f} | Siege A {wins[0]} B {wins[1]}")
        if args.reference_loss:
            print(f"    Anteil an {args.reference_loss:.2f} Punkten: {mean / args.reference_loss:.3f} "
                  f"(Intervall {(mean - 1.96 * se) / args.reference_loss:.3f} bis "
                  f"{(mean + 1.96 * se) / args.reference_loss:.3f})")


if __name__ == "__main__":
    main()
