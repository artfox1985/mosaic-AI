# -*- coding: utf-8 -*-
"""Arm D3 (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): welche der 92 Werte tragen den Wertabstand?

Gesamtnetz (Checkpoint der Stufe 1, mit eingesetzten Rundenbloecken) gegen sein Basisnetz mit ECHTEN Werten, an
denselben Val-Zeilen wie `tiling_module_fidelity.py` Teil A (gleiche Stichprobe bei gleichem --seed/--n). Varianten
des eingesetzten 92er-Vektors:
  modul        alle 92 vom Modul (= Gesamtnetz)
  echt_est     estimated_score echt (Spalten 0-1 der 92), Projektion vom Modul
  echt_proj    Projektion echt (Spalten 2-91), estimated_score vom Modul
  echt         alle echt (= Basisnetz, Abstand 0 als Gegenprobe)
  mittel_proj  Projektion = Spaltenmittel der echten Werte der Stichprobe, estimated_score echt
Kennzahlen je Variante: RMS des Wertabstands (Ausgang `value`) auf allen Zeilen, Anteil abweichender Top-1-Zuege auf
Zeilen mit pol_w > 0. Grundmenge: Zeilen der Stichprobe; Einheit: Zeile.

    python -X utf8 -u tools/probes/tiling_module_value_ablation.py --combined g3-b24s1_t1rb --n 5000 --out <json>
"""
import argparse
import importlib.util
import json
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
_spec = importlib.util.spec_from_file_location("tmf", ROOT / "tools" / "probes" / "tiling_module_fidelity.py")
tmf = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(tmf)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--combined", required=True)
    ap.add_argument("--val-list", default="data/window_entity_g3_val.txt")
    ap.add_argument("--n", type=int, default=5000)
    ap.add_argument("--seed", type=int, default=20261216)
    ap.add_argument("--batch", type=int, default=512)
    ap.add_argument("--device", default="cuda", choices=["cpu", "cuda"])
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    rec = tmf.apply_recipe_env("b16")
    sys.path[:0] = [str(ROOT / "engine" / "py"), str(ROOT)]
    import numpy as np
    import torch
    import tiling_module as tm
    t0, c0 = time.monotonic(), time.process_time()
    dev = torch.device(a.device)
    comb, base = tm.combined_from_checkpoint(tmf.load_ckpt(a.combined))
    comb.to(dev)
    ds = tmf.val_dataset(a.val_list, rec)
    rng = np.random.default_rng(a.seed)
    rows = np.sort(rng.choice(len(ds), size=min(a.n, len(ds)), replace=False)).tolist()
    est = slice(0, 2)
    proj = slice(2, tm.N_SOLVER)
    # Spaltenmittel der echten Projektion ueber die Stichprobe (erster Durchlauf)
    acc, cnt = None, 0
    for _planes, states, *_ in tmf.batches(ds, rows, a.batch, dev):
        o = states.index_select(1, comb._solver_idx)
        acc = o.sum(0) if acc is None else acc + o.sum(0)
        cnt += o.shape[0]
    mean92 = acc / cnt
    names = ("modul", "echt_est", "echt_proj", "echt", "mittel_proj")
    sq = {k: 0.0 for k in names}
    dis = {k: 0 for k in names}
    n_rows, n_pol = 0, 0
    with torch.no_grad():
        for planes, states, masks, pol_w, _outcome, _r in tmf.batches(ds, rows, a.batch, dev):
            x_free, oracle = comb.split_input(states)
            pred = comb.tiling_module.forward_with_hidden(comb.module_input(planes, x_free))[0][:, :tm.N_SOLVER]
            ref = dict(zip(base.output_names(), base(planes, states)))
            neg = (masks - 1.0) * 1e9
            ref_top = (ref["policy"] + neg).argmax(1)
            sel = pol_w.reshape(-1) > 0
            for k in names:
                y = pred.clone()
                if k in ("echt_est", "echt", "mittel_proj"):
                    y[:, est] = oracle[:, est]
                if k in ("echt_proj", "echt"):
                    y[:, proj] = oracle[:, proj]
                if k == "mittel_proj":
                    y[:, proj] = mean92[proj].expand(y.shape[0], -1)
                out = dict(zip(base.output_names(), base(planes, comb.assemble(x_free, y))))
                sq[k] += float(((out["value"] - ref["value"]).reshape(-1) ** 2).sum())
                dis[k] += int(((out["policy"] + neg).argmax(1) != ref_top)[sel].sum())
            n_rows += int(states.shape[0])
            n_pol += int(sel.sum())
    res = {"kopf": "D3 Wertabstand nach Wertgruppe (par.4i-h-5)", "gesamtnetz": a.combined, "n_zeilen": n_rows,
           "n_policy_zeilen": n_pol, "grundmenge": "Stichprobe des Val-Satzes wie tiling_module_fidelity Teil A",
           "einheit": "Zeile",
           "varianten": {k: {"wert_abstand_rms": (sq[k] / n_rows) ** 0.5, "top1_abweichend": dis[k] / max(n_pol, 1)}
                         for k in names},
           "laufzeit": {"wanduhr_s": round(time.monotonic() - t0, 1), "cpu_s": round(time.process_time() - c0, 1),
                        "threads": torch.get_num_threads(), "s_je_partie": None}}
    Path(a.out).write_text(json.dumps(res, indent=1, ensure_ascii=False), encoding="utf-8")
    for k in names:
        v = res["varianten"][k]
        print(f"{k:12s} rms {v['wert_abstand_rms']:.4f}  zuege {v['top1_abweichend']:.4f}", flush=True)


if __name__ == "__main__":
    main()
