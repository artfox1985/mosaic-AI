# -*- coding: utf-8 -*-
"""Abnahme duenne Policy-Ziele (engine/py/sparse_policies.py; Fahrplan
PREREG_entity_search_generations.md par.6c) auf einem echten Trainings-Cache.

Prueft (1) alle Zeilen: die duenne Darstellung im geladenen `MosaicDataset` ist bitgleich zum dichten
Feld `policies` der HDF5-Datei (blockweise verglichen); (2) `get_batch` liefert an der Policy-Stelle
fuer zufaellige Zeilen dieselben Tensoren wie die Datei; (3) Speicher dicht gegen duenn und die
Ladezeit des Felds dicht (`hf['policies'][:]`) gegen duenn (`compact_policies`).

Grundmenge: alle Zeilen des Caches; Einheit Bytes bzw. Sekunden. Umgebung aus dem Trainings-Manifest
(wie tools/probes/round_block_probe.py), damit der Cache-Schluessel stimmt.

Aufruf:
  python -X utf8 -u tools/probes/sparse_policies_check.py \
      --train-manifest models/manifest_train_entity-marginlam03-s1_20261202_061411.json \
      --out evaluations/artifacts/sparse_policies_check.json
"""
from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path
from types import SimpleNamespace

_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "engine" / "py"))
sys.path.insert(0, str(_ROOT / "tools"))


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--train-manifest", required=True)
    ap.add_argument("--train-list", default="data/window_entity_g1_k12_train.txt")
    ap.add_argument("--batch-rows", type=int, default=50000)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    t0, c0 = time.monotonic(), time.process_time()
    from checkpoint_val_eval import resolve_env_and_recipe
    env_report, _, _, manifest = resolve_env_and_recipe(
        SimpleNamespace(train_manifest=args.train_manifest, margin_fields=True))
    import h5py
    import numpy as np
    import torch
    import corpus_dataset
    from config import DATA_DIR
    from runtime_block import laufzeit_block
    from sparse_policies import SparsePolicies, compact_policies

    cli = manifest["cli_args"]
    from probes.round_block_probe import _files_in_data
    files = _files_in_data(args.train_list, DATA_DIR)  # gleiche Pfadform wie die Sonde
    t_ds = time.monotonic()
    ds = corpus_dataset.MosaicDataset(str(DATA_DIR), files=files,
                                      value_target_variant=cli["value_target_variant"], encoder="2d",
                                      conjunction_head=False, cache_file=cli["cache_file"],
                                      moon_target_source=cli.get("moon_target_source"))
    ds_s = time.monotonic() - t_ds
    sp = ds.policies
    if not isinstance(sp, SparsePolicies):
        raise SystemExit("ABBRUCH: Datensatz haelt keine duennen Policies (MOSAIC_POLICIES_DENSE gesetzt?)")
    cache = _ROOT / cli["cache_file"]
    mism_rows = 0
    with h5py.File(cache, "r") as hf:
        src = hf["policies"]
        n, a = src.shape
        step = int(src.chunks[0]) * 4 if src.chunks else 100000
        for start in range(0, n, step):
            d = torch.from_numpy(src[start:start + step])
            s = sp[torch.arange(start, min(start + step, n))]
            if s.dtype != d.dtype:
                raise SystemExit(f"ABBRUCH: dtype {s.dtype} gegen {d.dtype}")
            mism_rows += int((s != d).any(dim=1).sum())
            if (start // step) % 10 == 0:
                print(f"   Vergleich {min(start + step, n):,}/{n:,} Zeilen, Abweichungen {mism_rows}", flush=True)
        rng = np.random.default_rng(20261202)
        idx = np.sort(rng.choice(n, size=min(args.batch_rows, n), replace=False))
        batch = ds.get_batch(torch.from_numpy(idx))
        pos = 2 if ds.encoder == "2d" else 1  # planes vorn, dann states, policies
        batch_equal = bool(torch.equal(batch[pos], torch.from_numpy(src[idx])))
        t1 = time.monotonic()
        dense = src[:]
        dense_s = time.monotonic() - t1
        dense_bytes = int(dense.nbytes)
        del dense
        t2 = time.monotonic()
        sp2 = compact_policies(src)
        sparse_s = time.monotonic() - t2
    nnz = int(sp.indices.numel())
    res = {"tool": "tools/probes/sparse_policies_check.py",
           "prereg": "PREREG_entity_search_generations.md par.6c (Bau duenne Policy-Ziele)",
           "cache": cli["cache_file"], "env": env_report,
           "n": {"rows": int(n), "actions": int(a), "nonzero_entries": nnz, "get_batch_rows": int(idx.size)},
           "grundmenge": "alle Zeilen des Caches; get_batch: Zufallsstichprobe Seed 20261202",
           "einheit": "Zeilen mit Abweichung; Bytes; Sekunden",
           "rows_mismatch": mism_rows, "get_batch_policies_equal": batch_equal,
           "nonzero_per_row_mean": nnz / n,
           "bytes": {"dense": dense_bytes, "sparse": int(sp.nbytes()),
                     "ratio": round(sp.nbytes() / dense_bytes, 5)},
           "load_s": {"dataset_total_with_sparse": round(ds_s, 1), "policies_dense_read": round(dense_s, 1),
                      "policies_sparse_convert": round(sparse_s, 1)},
           "same_as_dataset": bool(torch.equal(sp2.indptr, sp.indptr) and torch.equal(sp2.values, sp.values)),
           "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=torch.get_num_threads(), n_games=None)}
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_text(json.dumps(res, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps({k: res[k] for k in ("rows_mismatch", "get_batch_policies_equal", "bytes", "load_s",
                                          "nonzero_per_row_mean", "same_as_dataset")}, indent=1), flush=True)
    return 0 if mism_rows == 0 and batch_equal else 1


if __name__ == "__main__":
    raise SystemExit(main())
