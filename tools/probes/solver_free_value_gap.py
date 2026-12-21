# -*- coding: utf-8 -*-
"""Netz-Tiling (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): Abstand eines loeserfreien Netzes zum
Netz mit echten Loeser-Werten, mit denselben Kennzahlen wie die fruehere Treue-Sonde des D3-Moduls (zurueckgebaut, E7).

Frage (Nutzer 2026-12-17, nach dem Arena-Zwischenstand D3 gegen Loeser): ist der Wertfehler des Moduls
(g3-b24sN_t1rb gegen g3-b18sN: Wert-RMS 0,16) so gross wie der Abstand eines Netzes, das die 92 Werte nie hatte
(g3-b20sN gegen g3-b18sN)? Gleiche Stichprobe wie Teil A der frueheren Treue-Sonde (zurueckgebaut, E7; Hilfen jetzt in
`probe_val_data.py`; Val-Liste, Seed, n),
gleiche Kennzahlen (`head_comparison`/`finish_head_sums`): Anteil gleicher Top-1-Zuege auf Zeilen mit
`pol_w` > 0, Policy-KL, Wertabstand (Mittel |Delta| und RMS der Ausgabe `value`) auf allen Zeilen.
Grundmenge: Zeilen der Stichprobe; Einheit: Zeile.

Das loeserfreie Netz bekommt dieselben Zeilen ohne die 92 Spalten (`tiling_module.free_indices`, dieselbe
Reihenfolge wie `neural_net.drop_solver_values`); das Referenznetz die volle 920er-Zeile.

Aufruf:
  python -X utf8 -u tools/probes/solver_free_value_gap.py --free g3-b20s1 --base g3-b18s1 --device cuda \\
      --out evaluations/artifacts/solver_free_value_gap_g3-b20s1.json
"""
from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "probes"))
import probe_val_data as pvd  # noqa: E402


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--free", required=True, help="loeserfreies Netz (Flachbreite 828), z.B. g3-b20s1")
    ap.add_argument("--base", required=True, help="Netz mit echten Loeser-Werten (920), z.B. g3-b18s1")
    ap.add_argument("--val-list", default="data/window_entity_g3_val.txt")
    ap.add_argument("--n", type=int, default=20000)
    ap.add_argument("--seed", type=int, default=20261216)
    ap.add_argument("--batch", type=int, default=512)
    ap.add_argument("--device", default="cpu", choices=["cpu", "cuda"])
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)

    rec = pvd.apply_recipe_env("b16")
    sys.path.insert(0, str(ROOT / "engine" / "py"))
    sys.path.insert(0, str(ROOT))
    import numpy as np
    import torch
    import neural_net
    import tiling_module as tm

    t0, c0 = time.monotonic(), time.process_time()
    dev = torch.device(args.device)
    base, _ = neural_net.build_model_from_checkpoint(pvd.load_ckpt(args.base))
    free, _ = neural_net.build_model_from_checkpoint(pvd.load_ckpt(args.free))
    base.eval().to(dev)
    free.eval().to(dev)
    full_w, free_w = int(base.input_size), int(free.input_size)
    if free_w != full_w - tm.N_SOLVER:
        raise SystemExit(f"ABBRUCH: Breite {args.free} {free_w}, erwartet {full_w - tm.N_SOLVER}")
    free_idx = torch.tensor(tm.free_indices(full_w), dtype=torch.long, device=dev)
    print(f"   {args.free} ({free_w}) gegen {args.base} ({full_w})", flush=True)

    ds = pvd.val_dataset(args.val_list, rec)
    rng = np.random.default_rng(args.seed)
    rows = np.sort(rng.choice(len(ds), size=min(args.n, len(ds)), replace=False)).tolist()
    print(f"   Val-Satz {len(ds):,} Zeilen, Stichprobe {len(rows):,}", flush=True)

    sums, done = None, 0
    for planes, states, masks, pol_w, _outcome, _rnds in pvd.batches(ds, rows, args.batch, dev):
        with torch.no_grad():
            ref = dict(zip(base.output_names(), base(planes, states)))
            got = dict(zip(free.output_names(), free(planes, states.index_select(1, free_idx))))
            sums = pvd.add_sums(sums, pvd.head_comparison(ref, got, masks, pol_w))
        done += int(states.shape[0])
        print(f"   Val {done:,}/{len(rows):,}", flush=True)

    wall_s = time.monotonic() - t0
    result = {
        "kopf": "Abstand loeserfreies Netz gegen Netz mit echten Loeser-Werten (par.4i-h-5)",
        "loeserfrei": args.free, "referenz": args.base, "val_liste": args.val_list,
        "n_stichprobe": len(rows), "seed": args.seed,
        "loeserfrei_gegen_referenz": pvd.finish_head_sums(sums),
        "laufzeit": {"wanduhr_s": round(wall_s, 1), "cpu_s": round(time.process_time() - c0, 1),
                     "threads": torch.get_num_threads(), "device": args.device,
                     "s_je_zustand": round(wall_s / max(len(rows), 1), 4)},
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, indent=2, ensure_ascii=False), encoding="utf-8")
    r = result["loeserfrei_gegen_referenz"]
    print(f"   Top-1 gleich {r['top1_uebereinstimmung']:.4f}, Wert-RMS {r['wert_abstand_rms']:.4f}; "
          f"geschrieben: {out} ({result['laufzeit']['wanduhr_s']} s)", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
