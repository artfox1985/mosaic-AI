# -*- coding: utf-8 -*-
"""Standwahl der Stufe 1 von g2-b81 / g2-b86 (PREREG_entity_brier_minimum_teacher.md par.4, "STANDWAHL ERSETZT"):
kleinste Summe ueber R1 bis R5 von w_r mal Brier_r, w_r = 1 - Brier_r(Referenz) / Brier_const_r.

Die Gewichte sind FEST: Referenz ist der Hauptkopf von g2-b25sN_p_ep2 auf dem Tessa-Val-Satz, gelesen aus einem
Artefakt von tools/checkpoint_val_eval.py (Default evaluations/artifacts/b31_vs_b25_tessa_val_eval.json).
Nebenspalten: zeilengewichteter Brier R3 bis R5 (alte Regel), alle Runden, nur R5. Aendert nichts.

  python -X utf8 tools/chains/entity_g2_stage1_pick.py 1 --eval evaluations/artifacts/stage1_val_eval_g2-b81s1.json
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ROUNDS = ("R1", "R2", "R3", "R4", "R5")
LATE_ROUNDS = ("R3", "R4", "R5")
DEFAULT_REFERENCE = "evaluations/artifacts/b31_vs_b25_tessa_val_eval.json"


def explained_share_weights(round_brier: dict) -> dict:
    """w_r = 1 - brier_net / brier_const je Runde; Grundmenge Val-Zeilen der Runde, Einheit Anteil."""
    weights = {}
    for r in ROUNDS:
        const = float(round_brier[r]["brier_const"])
        if const <= 0.0:
            raise ValueError(f"{r}: brier_const {const} nicht positiv")
        weights[r] = 1.0 - float(round_brier[r]["brier_net"]) / const
    return weights


def explained_weighted_brier(round_brier: dict, weights: dict) -> float:
    """Summe ueber R1 bis R5 von w_r mal Brier_r (ohne Zeilenzahl, wie registriert)."""
    return sum(float(weights[r]) * float(round_brier[r]["brier_net"]) for r in ROUNDS)


def row_weighted_brier(round_brier: dict, rounds=ROUNDS) -> float:
    """Zeilengewichteter Brier ueber die genannten Runden."""
    rows = sum(int(round_brier[r]["n"]) for r in rounds)
    return sum(int(round_brier[r]["n"]) * float(round_brier[r]["brier_net"]) for r in rounds) / rows


def snapshot_label(path: str) -> tuple:
    """Sortierschluessel und Name eines Standes: _e<E>p<NN> = Epoche E, Anteil NN; _ep<E> = Ende der Epoche E."""
    name = Path(str(path).replace("\\", "/")).name
    m = re.search(r"_e([0-9]+)p([0-9]+)\.pth$", name)
    if m:
        return (int(m.group(1)) - 1 + int(m.group(2)) / 100.0, f"e{m.group(1)}p{m.group(2)}")
    m = re.search(r"_ep([0-9]+)\.pth$", name)
    if m:
        return (float(m.group(1)), f"ep{m.group(1)}")
    return (float("inf"), name)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("seed", type=int, choices=(1, 2))
    ap.add_argument("--eval", required=True, help="Artefakt von checkpoint_val_eval.py mit den Staenden")
    ap.add_argument("--reference", default=DEFAULT_REFERENCE,
                    help="Artefakt mit dem Referenzstand g2-b25s<Seed>_p_ep2 (Gewichte)")
    args = ap.parse_args()
    ref_data = json.loads((ROOT / args.reference).read_text(encoding="utf-8"))
    ref_name = f"alphazero_g2-b25s{args.seed}_p_ep2.pth"
    ref = [c for c in ref_data["checkpoints"] if Path(str(c["path"]).replace("\\", "/")).name == ref_name]
    if len(ref) != 1:
        print(f"Referenz {ref_name} nicht genau einmal in {args.reference}")
        return 2
    weights = explained_share_weights(ref[0]["round_brier"]["all"])
    print("Gewichte R1..R5: " + " ".join(f"{weights[r]:.3f}" for r in ROUNDS)
          + f" (Referenz {ref_name}, n je Runde "
          + " / ".join(str(int(ref[0]["round_brier"]["all"][r]["n"])) for r in ROUNDS) + ")")
    data = json.loads((ROOT / args.eval).read_text(encoding="utf-8"))
    rows = []
    for ck in data["checkpoints"]:
        rb = ck["round_brier"]["all"]
        key, label = snapshot_label(ck["path"])
        rows.append({"key": key, "label": label, "rb": rb,
                     "weighted": explained_weighted_brier(rb, weights),
                     "late": row_weighted_brier(rb, LATE_ROUNDS), "all": row_weighted_brier(rb),
                     "r5": float(rb["R5"]["brier_net"]),
                     "policy": ck["lists"]["all"].get("policy_val_loss")})
    if not rows:
        print("kein Stand im Artefakt")
        return 2
    rows.sort(key=lambda x: x["key"])
    print("Stand | Brier R1..R5 | gewichtet (REGEL) | R3-R5 | alle Runden | R5 | policy_val_loss")
    for x in rows:
        per_round = " ".join(f"{float(x['rb'][r]['brier_net']):.4f}" for r in ROUNDS)
        print(f"  {x['label']} | {per_round} | {x['weighted']:.5f} | {x['late']:.5f} | {x['all']:.5f} | "
              f"{x['r5']:.5f} | {x['policy']}")
    for col, title in (("weighted", "gewichtet (REGEL)"), ("late", "R3-R5"), ("all", "alle Runden"),
                       ("r5", "nur R5")):
        best = min(rows, key=lambda x: (x[col], x["key"]))
        print(f"gewaehlt nach {title}: {best['label']} ({best[col]:.5f})")
    best = min(rows, key=lambda x: (x["weighted"], x["key"]))
    if best["key"] == rows[-1]["key"]:
        print("HINWEIS: das Minimum liegt am LETZTEN Stand; Stufe 1 laut Registrierung um eine Epoche verlaengern")
    return 0


if __name__ == "__main__":
    sys.exit(main())
