# -*- coding: utf-8 -*-
"""Ein trainiertes Modell nachtraeglich auf einen neuen Versionsnamen umbenennen
(Namensregel docs/generation_naming.md: jedes trainierte/gespeicherte Modell traegt `<generation>-bNN`).

Benennt alle Dateien `models/alphazero_<alt>{,_epN,_best,_brierbest}{.pth,.onnx,.onnx.ref.txt}` und die
Trainings-Manifeste `models/manifest_train_<alt>_*.json` um. In jedem `.pth` wird das Feld `version`
auf den neuen Namen gesetzt (Gewichte unveraendert), im Manifest `version` und `cli_args.name`; beide
bekommen `renamed_from` mit dem alten Namen, damit der Lauf rueckverfolgbar bleibt. Bricht ab, wenn
ein Ziel schon existiert. Nichts wird geloescht: die Dateien werden verschoben.

Aufruf:
  python -X utf8 tools/rename_model_version.py --old entity-marginlam03-s1 --new g1-b49
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MODELS = ROOT / "models"


def plan_moves(old: str, new: str) -> list[tuple[Path, Path]]:
    pat = re.compile(rf"^alphazero_{re.escape(old)}((?:_ep\d+|_best|_brierbest)?(?:_leaf\w+)?)(\.pth|\.onnx|\.onnx\.ref\.txt)$")
    moves = []
    for p in sorted(MODELS.iterdir()):
        m = pat.match(p.name)
        if m:
            moves.append((p, MODELS / f"alphazero_{new}{m.group(1)}{m.group(2)}"))
        elif p.name.startswith(f"manifest_train_{old}_") and p.suffix == ".json":
            moves.append((p, MODELS / p.name.replace(f"manifest_train_{old}_", f"manifest_train_{new}_", 1)))
    return moves


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--old", required=True)
    ap.add_argument("--new", required=True)
    ap.add_argument("--dry-run", action="store_true")
    a = ap.parse_args(argv)
    moves = plan_moves(a.old, a.new)
    if not moves:
        raise SystemExit(f"ABBRUCH: keine Dateien zu {a.old}")
    clash = [dst for _, dst in moves if dst.exists()]
    if clash:
        raise SystemExit(f"ABBRUCH: Ziel existiert schon: {[c.name for c in clash]}")
    for src, dst in moves:
        print(f"   {src.name} -> {dst.name}", flush=True)
    if a.dry_run:
        return 0
    import torch
    for src, dst in moves:
        if src.suffix == ".pth":
            ckpt = torch.load(src, map_location="cpu", weights_only=False)
            if isinstance(ckpt, dict):
                ckpt.setdefault("renamed_from", ckpt.get("version") or a.old)
                ckpt["version"] = a.new
            tmp = dst.with_name(dst.name + ".tmp")
            torch.save(ckpt, tmp)
            tmp.replace(dst)
            src.unlink()
        elif src.name.startswith("manifest_train_"):
            d = json.loads(src.read_text(encoding="utf-8"))
            d.setdefault("renamed_from", d.get("version") or a.old)
            d["version"] = a.new
            if isinstance(d.get("cli_args"), dict) and "name" in d["cli_args"]:
                d["cli_args"]["name"] = a.new
            dst.write_text(json.dumps(d, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
            src.unlink()
        else:
            src.rename(dst)
    print(f"umbenannt: {len(moves)} Dateien, {a.old} -> {a.new}", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
