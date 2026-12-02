# -*- coding: utf-8 -*-
"""Pruefung "q je Runde" gegen das skalare q (evaluations/PREREG_entity_value_target.md par.10.31).

Frage: liefert `value_subsample_mask_by_round` mit fuenfmal 0,25 dieselbe Stichprobe im Sinne der
Verteilung wie das skalare `value_subsample_mask` mit q = 0,25, und zieht die mixqr-Form
0,25/0,25/0,5/1/1 auf den ECHTEN Trainingszeilen die vorgesehenen Anteile je Runde? Die Ziehungen
selbst sind verschieden (andere Gruppen, andere Salze); verglichen werden Anteile.

Grundmenge: Monolith des g1-Trainingsfensters (`data/.cache_d4872bcafb95.h5`, 3.609.480 Zeilen), Partien
aus der Zeilenreihenfolge rekonstruiert wie im Training (`margin_dist.reconstruct_game_index`). Zwei
Zaehlweisen: alle Zeilen, und die Zeilen, die der Margin-Wertverlust ueberhaupt zaehlt (wdl_outcome >= 0,
value_weights > 0). Je Epoche 0..3, Seed 1 und 2 (wie die Laeufe). Einheit: Anteil gezaehlter Zeilen je
Runde; dazu Anteil jeder Runde an den gezaehlten Wertzeilen (die Rundenmischung des Verlusts).

Aufruf (aus dem Projektordner):
  python -X utf8 -u tools/probes/subsample_mask_equivalence_probe.py \
      --out evaluations/artifacts/subsample_mask_equivalence.json
"""
from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "engine" / "py"))

import h5py  # noqa: E402
import numpy as np  # noqa: E402
import torch  # noqa: E402

from margin_dist import (reconstruct_game_index, value_subsample_mask,  # noqa: E402
                         value_subsample_mask_by_round)

FORMS = {
    "scalar_q0.25": ("scalar", 0.25),
    "by_round_5x0.25": ("by_round", [0.25] * 5),
    "by_round_mixqr": ("by_round", [0.25, 0.25, 0.5, 1.0, 1.0]),
    "none_q1": ("by_round", [1.0] * 5),
}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--cache", default="data/.cache_d4872bcafb95.h5")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    t0, c0 = time.time(), time.process_time()
    with h5py.File(REPO / args.cache, "r") as f:
        rounds = torch.from_numpy(f["rounds"][:].astype(np.int64))
        m_eff = torch.from_numpy(f["margin_eff_final"][:].astype(np.float32))
        wdl = f["wdl_outcome"][:]
        vw = f["value_weights"][:] if "value_weights" in f else np.ones(len(wdl))
    print(f"{len(rounds):,} Zeilen gelesen, {time.time() - t0:.1f} s", flush=True)
    gi = reconstruct_game_index(rounds, m_eff)
    r = rounds.numpy()
    counted = (np.asarray(wdl).reshape(-1) >= 0) & (np.asarray(vw).reshape(-1) > 0)
    print(f"{int(gi[-1]) + 1:,} Partien, {int(counted.sum()):,} Wertzeilen", flush=True)
    out = {}
    for name, (kind, q) in FORMS.items():
        per = []
        for seed in (1, 2):
            for epoch in range(4):
                if kind == "scalar":
                    w = value_subsample_mask(gi, q, epoch, seed).numpy()
                else:
                    w = value_subsample_mask_by_round(gi, rounds, q, epoch, seed).numpy()
                row = {"seed": seed, "epoch": epoch}
                tot = float((w * counted).sum())
                for k in range(1, 6):
                    s = r == k
                    row[f"R{k}_frac_all"] = float(w[s].mean())
                    row[f"R{k}_frac_counted"] = float(w[s & counted].mean())
                    row[f"R{k}_share_of_loss_rows"] = float((w * (s & counted)).sum() / tot)
                row["frac_counted_total"] = float((w * counted).sum() / counted.sum())
                per.append(row)
        keys = [k for k in per[0] if k not in ("seed", "epoch")]
        out[name] = {"q": q, "mean": {k: float(np.mean([p[k] for p in per])) for k in keys},
                     "min": {k: float(np.min([p[k] for p in per])) for k in keys},
                     "max": {k: float(np.max([p[k] for p in per])) for k in keys}}
        m = out[name]["mean"]
        print(f"{name}: Anteil je Runde " + " ".join(f"R{k} {m[f'R{k}_frac_counted']:.4f}" for k in range(1, 6))
              + " | Mischung " + " ".join(f"R{k} {m[f'R{k}_share_of_loss_rows']:.3f}" for k in range(1, 6)),
              flush=True)
    res = {"tool": "tools/probes/subsample_mask_equivalence_probe.py",
           "prereg": "PREREG_entity_value_target.md par.10.31",
           "grundmenge": f"{args.cache}, Partien rekonstruiert; 'counted' = wdl_outcome >= 0 und value_weights > 0",
           "n": {"rows": int(len(rounds)), "games": int(gi[-1]) + 1, "counted_rows": int(counted.sum()),
                 "rows_per_round": {f"R{k}": int((r == k).sum()) for k in range(1, 6)}},
           "einheit": "Anteil gezaehlter Zeilen je Runde; Anteil der Runde an den gezaehlten Wertzeilen",
           "draws": "Seeds 1, 2 x Epochen 0-3 (8 Masken je Form)",
           "forms": out,
           "laufzeit": {"wanduhr_s": round(time.time() - t0, 2),
                        "cpu_s": round(time.process_time() - c0, 2), "threads": 1, "s_je_partie": None}}
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_text(json.dumps(res, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"-> {args.out} ({time.time() - t0:.1f} s)", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
