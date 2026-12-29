"""Wie viele Stellungen je Sekunde rechnet die Grafikkarte mit einem Entity-Netz, je nach Buendelgroesse?

Vorab-Frage zu `evaluations/PREREG_gpu_inference_path.md` (Wiedervorlage 2026-12-29): Obergrenze, bevor irgendein Suchumbau
beginnt. Gemessen wird der volle Weg eines Buendels: Eingaben vom Hauptspeicher auf die Karte, Vorwaertslauf, alle Ausgaenge
zurueck. Eager torch, ein Strom; ONNX Runtime kann davon abweichen. Eingaben sind Zufallswerte in den echten Formen.
"""
from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path

import torch

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT), str(ROOT / "engine" / "py"), str(ROOT / "tools" / "probes")]
from entity_native_margin_parity import build_model_from_checkpoint_with_round_blocks  # noqa: E402


def tensors(out) -> list[torch.Tensor]:
    if isinstance(out, torch.Tensor):
        return [out]
    if isinstance(out, dict):
        out = out.values()
    return [t for item in out if item is not None for t in tensors(item)]


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--checkpoint", required=True)
    ap.add_argument("--batches", default="2,8,16,32,64,128,256,512")
    ap.add_argument("--seconds", type=float, default=2.0)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    t0, c0 = time.monotonic(), time.process_time()
    ckpt = torch.load(str(ROOT / args.checkpoint), map_location="cpu", weights_only=False)
    model, _ = build_model_from_checkpoint_with_round_blocks(ckpt)
    model = model.eval().cuda()
    channels, flat = model.conv.in_channels, model.input_size
    rows = []
    for half in (False, True):
        for batch in (int(b) for b in args.batches.split(",")):
            planes = torch.rand(batch, channels, 6, 6).pin_memory()
            state = torch.rand(batch, flat).pin_memory()

            def step() -> None:
                with torch.inference_mode(), torch.autocast("cuda", torch.float16, enabled=half):
                    out = model(planes.cuda(non_blocking=True), state.cuda(non_blocking=True))
                    flat_out = torch.cat([t.float().reshape(-1) for t in tensors(out)])
                flat_out.cpu()

            for _ in range(20):
                step()
            n, start = 0, time.perf_counter()
            while time.perf_counter() - start < args.seconds:
                step()
                n += 1
            secs = time.perf_counter() - start
            rows.append({"half": half, "batch": batch, "ms_je_buendel": secs * 1e3 / n, "stellungen_je_s": n * batch / secs})
            print(rows[-1], flush=True)
    report = {"checkpoint": args.checkpoint, "karte": torch.cuda.get_device_name(0), "einheit": "Stellungen je Sekunde, ein Strom, "
              "mit Hin- und Rueckweg", "zeilen": rows,
              "laufzeit": {"wanduhr_s": round(time.monotonic() - t0, 1), "cpu_s": round(time.process_time() - c0, 1),
                           "threads": 1, "s_je_partie": None}}
    Path(args.out).write_text(json.dumps(report, indent=2, ensure_ascii=False), encoding="utf-8")


if __name__ == "__main__":
    main()
