# -*- coding: utf-8 -*-
"""Lader-Durchsatz und Lader-Paritaet auf einem echten Trainings-Cache (Lader-Umbau 2026-12-03:
train.py --loader-threads / --prefetch-batches, engine/py/batch_prefetch.py).

Teil 1, Paritaet: die ersten `--parity-batches` Batches einer Epoche, Bestandspfad (Batch im
Hauptthread, Entpacken wie train.py) gegen Prefetch-Pfad (Hintergrund-Thread, Entpacken dort,
Intra-Op-Threads = --threads-arm), gleicher Seed. Vergleich je Feld mit torch.equal und dtype.

Teil 2, Durchsatz: je Arm `--batches` Batches mit einem Trainingsschritt in der Bauform von
train.py::_train_one_epoch (Entpacken, `.to(device)`, Vorwaerts-/Rueckwaertspass des Netzes aus
`--checkpoint`, Optimierer-Schritt, `loss.item()` je Batch als Synchronisationspunkt). Der Verlust
ist ein Ersatz (Summe der Ausgabe-Mittel), damit der Schritt alle Koepfe beruehrt; er bildet die
Rechenlast nach, nicht die Trainingszahlen. Die Gewichte werden je Arm neu geladen.

Grundmenge: Trainingszeilen des Caches, Batchfolge aus RandomSampler(Seed --seed), Batchgroesse
config.BATCH_SIZE, drop_last. Einheit: Sekunden je 1.000 Batches (Wanduhr und CPU-Zeit des
Prozesses). n: --batches je Arm. Unter Nebenlast gemessene Arme markiert --load-note.

Aufruf (Beispiel; die Umgebung kommt aus dem Trainings-Manifest wie bei
tools/probes/sparse_policies_check.py, damit der Cache-Schluessel stimmt):
  python -X utf8 -u tools/probes/loader_throughput_probe.py \
      --train-manifest models/manifest_train_g1-b56_20261202_200115.json \
      --train-list data/window_entity_g1_k12_train.txt \
      --checkpoint models/alphazero_g1-b58.pth \
      --out evaluations/artifacts/loader_throughput_exclusive.json --load-note exklusiv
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

# Arm-Name -> (loader_threads oder None, prefetch_batches)
ARMS = {
    "base": (None, 0),
    "threads2": (2, 0),
    "prefetch4": (None, 4),
    "prefetch4_threads2": (2, 4),
    "prefetch4_threads1": (1, 4),
}


def _build_loader(ds, batch_size):
    """Wie train.py mit --fast-loader."""
    import torch
    from torch.utils.data import BatchSampler, DataLoader, RandomSampler

    class _BatchView(torch.utils.data.Dataset):
        def __init__(self, d):
            self.d = d

        def __len__(self):
            return len(self.d)

        def __getitem__(self, indices):
            return self.d.get_batch(indices)

    return DataLoader(_BatchView(ds), batch_size=None,
                      sampler=BatchSampler(RandomSampler(ds), batch_size, drop_last=True),
                      pin_memory=torch.cuda.is_available())


def _batches(ds, batch_size, prefetch, threads, unpack_in_thread):
    import torch
    from batch_prefetch import prefetch_batches
    loader = _build_loader(ds, batch_size)
    if prefetch > 0:
        return prefetch_batches(loader, prefetch, unpack_bitpacked=unpack_in_thread,
                                pin=torch.cuda.is_available(), worker_threads=threads)
    return iter(loader)


def _parity(ds, batch_size, n_batches, seed, threads):
    import torch
    from neural_net import unpack_masks_batch, unpack_planes_batch
    before = torch.get_num_threads()

    def collect(prefetch, thr):
        torch.manual_seed(seed)
        if thr is not None:
            torch.set_num_threads(thr)
        out = []
        try:
            gen = _batches(ds, batch_size, prefetch, thr, unpack_in_thread=ds.bitpacked)
            for i, b in enumerate(gen):
                if i >= n_batches:
                    break
                b = list(b)
                if prefetch == 0 and ds.bitpacked:
                    b[0] = unpack_planes_batch(b[0])
                    b[4] = unpack_masks_batch(b[4])
                out.append(tuple(t.clone() for t in b))
            if hasattr(gen, "close"):
                gen.close()
        finally:
            torch.set_num_threads(before)
        return out

    ref = collect(0, None)
    new = collect(4, threads)
    mism = []
    for i, (a, b) in enumerate(zip(ref, new)):
        if len(a) != len(b):
            mism.append({"batch": i, "field": None, "why": "Tupel-Laenge"})
            continue
        for j, (x, y) in enumerate(zip(a, b)):
            if x.dtype != y.dtype or x.shape != y.shape or not torch.equal(x, y):
                mism.append({"batch": i, "field": j, "why": f"{x.dtype}/{tuple(x.shape)} gegen {y.dtype}/{tuple(y.shape)}"})
    return {"batches_compared": min(len(ref), len(new)), "batches_ref": len(ref), "batches_new": len(new),
            "fields": len(ref[0]) if ref else 0, "mismatches": mism[:20], "n_mismatches": len(mism),
            "equal": bool(not mism and len(ref) == len(new))}


def _time_arm(name, ds, ckpt, batch_size, n_batches, seed, device):
    import torch
    from neural_net import build_model_from_checkpoint, unpack_masks_batch, unpack_planes_batch
    threads, prefetch = ARMS[name]
    before = torch.get_num_threads()
    model, _ = build_model_from_checkpoint(ckpt)
    model.to(device).train()
    opt = torch.optim.Adam(model.parameters(), lr=1e-9)
    torch.manual_seed(seed)
    if threads is not None:
        torch.set_num_threads(threads)
    pre_unpacked = prefetch > 0 and bool(ds.bitpacked)
    t0, c0 = time.monotonic(), time.process_time()
    done = 0
    try:
        gen = _batches(ds, batch_size, prefetch, threads, unpack_in_thread=pre_unpacked)
        for b in gen:
            if done >= n_batches:
                break
            planes, states, masks = b[0], b[1], b[4]
            if ds.bitpacked and not pre_unpacked:
                planes = unpack_planes_batch(planes)
                masks = unpack_masks_batch(masks)
            planes = planes.to(device).float()
            states = states.to(device).float()
            masks = masks.to(device).float()
            _rest = [t.to(device) for t in b[2:4]] + [t.to(device) for t in b[5:]]
            opt.zero_grad()
            out = model(planes, states)
            outs = out if isinstance(out, (tuple, list)) else (out,)
            loss = sum(o.float().mean() for o in outs if torch.is_tensor(o) and o.requires_grad)
            loss = loss + 0.0 * masks.mean()
            loss.backward()
            opt.step()
            loss.item()
            done += 1
            if done % 200 == 0:
                print(f"   {name}: {done}/{n_batches} Batches, {time.monotonic() - t0:.1f} s", flush=True)
        if hasattr(gen, "close"):
            gen.close()
        eff_threads = torch.get_num_threads()
    finally:
        torch.set_num_threads(before)
    wall, cpu = time.monotonic() - t0, time.process_time() - c0
    return {"arm": name, "loader_threads": threads, "prefetch_batches": prefetch, "batches": done,
            "s_per_1000_batches_wall": round(wall / done * 1000, 2) if done else None,
            "s_per_1000_batches_cpu": round(cpu / done * 1000, 2) if done else None,
            "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(cpu, 1), "threads": eff_threads,
                         "s_je_batch": round(wall / done, 5) if done else None}}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--train-manifest", required=True)
    ap.add_argument("--train-list", required=True)
    ap.add_argument("--cache-file", default=None,
                    help="Monolith ausdruecklich (Vorrang vor cli_args.cache_file des Manifests). Ohne ihn "
                         "sucht MosaicDataset den Cache ueber den Fenster-Schluessel und BAUT ihn, falls er "
                         "fehlt -- vor dem Start pruefen, dass er liegt.")
    ap.add_argument("--checkpoint", required=True, help="Netz fuer den Trainingsschritt (z.B. models/alphazero_g1-b58.pth)")
    ap.add_argument("--arms", default=",".join(ARMS), help=f"Komma-Liste aus {sorted(ARMS)}")
    ap.add_argument("--batches", type=int, default=1000)
    ap.add_argument("--parity-batches", type=int, default=500)
    ap.add_argument("--threads-arm", type=int, default=2, help="Intra-Op-Threads im Paritaets-Arm")
    ap.add_argument("--seed", type=int, default=4242)
    ap.add_argument("--load-note", required=True, help="z.B. 'exklusiv' oder 'neben Self-Play 10 Threads'")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    arms = [a.strip() for a in args.arms.split(",") if a.strip()]
    unknown = [a for a in arms if a not in ARMS]
    if unknown:
        raise SystemExit(f"ABBRUCH: unbekannte Arme {unknown}")
    if args.batches < 1 or args.parity_batches < 0:
        raise SystemExit("ABBRUCH: --batches >= 1, --parity-batches >= 0")
    t0, c0 = time.monotonic(), time.process_time()
    from checkpoint_val_eval import resolve_env_and_recipe
    env_report, _, _, manifest = resolve_env_and_recipe(
        SimpleNamespace(train_manifest=args.train_manifest, margin_fields=True))
    import torch
    import corpus_dataset
    from config import BATCH_SIZE, DATA_DIR
    from probes.round_block_probe import _files_in_data
    from runtime_block import laufzeit_block

    cli = dict(manifest["cli_args"])
    if args.cache_file:
        cli["cache_file"] = args.cache_file
    files = _files_in_data(args.train_list, DATA_DIR)
    t_ds = time.monotonic()
    ds = corpus_dataset.MosaicDataset(str(DATA_DIR), files=files,
                                      value_target_variant=cli["value_target_variant"], encoder="2d",
                                      conjunction_head=False, cache_file=cli["cache_file"],
                                      moon_target_source=cli.get("moon_target_source"))
    ds_s = time.monotonic() - t_ds
    print(f"Datensatz: {len(ds):,} Zeilen in {ds_s:.1f} s, bitgepackt={ds.bitpacked}", flush=True)
    device = torch.device("cuda" if torch.cuda.is_available() else "cpu")
    ckpt = torch.load(args.checkpoint, map_location="cpu", weights_only=False)

    parity = None
    if args.parity_batches:
        print(f"Paritaet: {args.parity_batches} Batches, Bestand gegen prefetch4/threads{args.threads_arm}", flush=True)
        parity = _parity(ds, BATCH_SIZE, args.parity_batches, args.seed, args.threads_arm)
        print(f"   gleich: {parity['equal']} ({parity['n_mismatches']} Abweichungen)", flush=True)

    results = []
    for name in arms:
        print(f"Arm {name}: {args.batches} Batches", flush=True)
        r = _time_arm(name, ds, ckpt, BATCH_SIZE, args.batches, args.seed, device)
        print(f"   {r['s_per_1000_batches_wall']} s je 1.000 Batches (cpu {r['s_per_1000_batches_cpu']})", flush=True)
        results.append(r)

    res = {"tool": "tools/probes/loader_throughput_probe.py",
           "anlass": "Lader-Umbau 2026-12-03 (train.py --loader-threads/--prefetch-batches)",
           "cache": cli["cache_file"], "checkpoint": args.checkpoint, "env": env_report,
           "load_note": args.load_note, "device": str(device),
           "n": {"rows": len(ds), "batches_per_arm": args.batches, "batch_size": BATCH_SIZE},
           "grundmenge": "Trainingszeilen des Caches, Batchfolge RandomSampler(Seed), drop_last",
           "einheit": "Sekunden je 1.000 Batches (Wanduhr bzw. Prozess-CPU)",
           "parity": parity, "arms": results, "dataset_load_s": round(ds_s, 1),
           "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=torch.get_num_threads(),
                                      n_units=sum(r["batches"] for r in results), unit="batch")}
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_text(json.dumps(res, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    return 0 if (parity is None or parity["equal"]) else 1


if __name__ == "__main__":
    raise SystemExit(main())
