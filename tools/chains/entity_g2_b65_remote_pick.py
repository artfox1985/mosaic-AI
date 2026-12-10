# -*- coding: utf-8 -*-
"""Bester Stand von g2-b65sN nach der registrierten Regel (PREREG_entity_shared_base_towers.md par.10,
"URFORM-STAENDE NACH A1"): kleinster zeilengewichteter Brier ueber R3 bis R5 auf dem Tessa-Val-Satz.

Liest evaluations/artifacts/towers_val_eval_<Lauf>.json (tools/checkpoint_val_eval.py), druckt je Stand n und
Brier je Runde und nennt die gewaehlte Epoche. Aendert nichts.

  python -X utf8 tools/chains/entity_g2_b65_remote_pick.py 1
  python -X utf8 tools/chains/entity_g2_b65_remote_pick.py 2 --run g2-b44a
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


def weighted_late_brier(round_brier: dict) -> tuple[float, int]:
    """Zeilengewichteter Brier ueber R3 bis R5; Grundmenge Val-Zeilen, Einheit Brier."""
    rows = sum(int(round_brier[r]["n"]) for r in LATE_ROUNDS)
    total = sum(int(round_brier[r]["n"]) * float(round_brier[r]["brier_net"]) for r in LATE_ROUNDS)
    return total / rows, rows


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("seed", type=int, choices=(1, 2))
    ap.add_argument("--run", default="g2-b65", help="Laufname ohne Seed (Default g2-b65)")
    args = ap.parse_args()
    name = f"{args.run}s{args.seed}"
    path = ROOT / "evaluations" / "artifacts" / f"towers_val_eval_{name}.json"
    if not path.exists():
        print(f"fehlt: {path.relative_to(ROOT)}")
        return 2
    data = json.loads(path.read_text(encoding="utf-8"))
    epoch_rx = re.compile(r"alphazero_" + re.escape(name) + r"_ep([0-9]+)\.pth$")
    candidates = []
    print(f"{name}: Stand | n R3-R5 | Brier R1..R5 | Brier R3-R5 gewichtet | policy_val_loss")
    for ck in data["checkpoints"]:
        m = epoch_rx.search(str(ck["path"]).replace("\\", "/"))
        rb = ck["round_brier"]["all"]
        late, rows = weighted_late_brier(rb)
        per_round = " ".join(f"{float(rb[r]['brier_net']):.4f}" for r in ROUNDS)
        label = f"ep{m.group(1)}" if m else "(kein Epochenstand: " + Path(str(ck["path"])).name + ")"
        policy = ck["lists"]["all"].get("policy_val_loss")
        print(f"  {label} | {rows} | {per_round} | {late:.5f} | {policy}")
        if m:
            candidates.append((late, int(m.group(1))))
    if not candidates:
        print("kein Epochenstand im Artefakt")
        return 2
    best_brier, best_epoch = min(candidates)
    print(f"gewaehlt: Epoche {best_epoch} (Brier R3-R5 gewichtet {best_brier:.5f}); "
          f"A1-Quelle {name}_ep{best_epoch}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
