"""g2-b46 (evaluations/PREREG_entity_shared_base_towers.md par.5c): Einfrier-Epoche E aus der
Val-Auswertung von Abschnitt A.

Regel der Prereg: "E ist je Seed die Epoche mit dem kleinsten mittleren Brier R3-R5 auf dem
Tessa-Val-Satz". Gelesen wird das Artefakt von tools/checkpoint_val_eval.py
(`checkpoints[i].round_brier.all.R3..R5.brier_net`); "mittlerer Brier R3-R5" ist hier das
ungewichtete Mittel der drei Runden-Brier (Festlegung des Baus, als offene Frage gemeldet: die
Prereg sagt nicht, ob nach Zeilen gewichtet wird). Kandidaten sind nur die Epochenstaende
`alphazero_<name>_ep<E>.pth`, nicht der Bezug und nicht die Zwischenstaende `_e1pNN`.

Ausgabe: E als einzige Zeile auf stdout (fuer die Kette), die Tabelle auf stderr.
Aufruf: python -X utf8 tools/towers_freeze_epoch.py --artifact <json> --name g2-b46s1_a
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROUNDS = ("R3", "R4", "R5")


def mean_brier_r3_r5(entry: dict) -> float:
    rb = entry["round_brier"]["all"]
    return sum(float(rb[r]["brier_net"]) for r in ROUNDS) / len(ROUNDS)


def freeze_epoch(artifact: dict, name: str) -> tuple[int, list]:
    """(E, [(Epoche, mittlerer Brier)]) ueber die Epochenstaende von `name`. Gleichstand: die
    fruehere Epoche."""
    pat = re.compile(r"alphazero_" + re.escape(name) + r"_ep(\d+)\.pth$")
    rows = []
    for entry in artifact["checkpoints"]:
        m = pat.search(Path(entry["path"]).name)
        if m:
            rows.append((int(m.group(1)), mean_brier_r3_r5(entry)))
    if not rows:
        raise ValueError(f"keine Epochenstaende von {name!r} im Artefakt")
    rows.sort()
    best = min(rows, key=lambda t: (t[1], t[0]))
    return best[0], rows


def main() -> None:
    ap = argparse.ArgumentParser(description="g2-b46: Einfrier-Epoche E aus der Val-Auswertung")
    ap.add_argument("--artifact", required=True)
    ap.add_argument("--name", required=True, help="Version von Abschnitt A, z.B. g2-b46s1_a")
    args = ap.parse_args()
    data = json.loads(Path(args.artifact).read_text(encoding="utf-8"))
    try:
        e, rows = freeze_epoch(data, args.name)
    except ValueError as err:
        raise SystemExit(f"ABBRUCH: {err}")
    for ep, b in rows:
        print(f"   Epoche {ep}: mittlerer Brier R3-R5 {b:.6f}" + ("  <- E" if ep == e else ""),
              file=sys.stderr, flush=True)
    print(e, flush=True)


if __name__ == "__main__":
    main()
