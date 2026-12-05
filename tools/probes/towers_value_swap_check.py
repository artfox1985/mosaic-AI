# -*- coding: utf-8 -*-
"""Prueft, dass sich zwei Tuerme-Staende NUR im Wert-Turm (S3) unterscheiden
(evaluations/PREREG_entity_value_metric_validation.md par.2, Voraussetzung der Wert-Tausch-Arena).

Grundmenge: alle Tensoren aus `model_state` beider Checkpoints. Ausserhalb der Praefixe
`VALUE_TOWER_PREFIXES` (engine/py/entity_towers_net.py) muss jeder Tensor in beiden Staenden
vorhanden und bitgleich sein; innerhalb S3 wird nur gezaehlt (gleich / verschieden / nur in einem
Stand, z.B. bei anderer Turmbreite). Exit 1, wenn ausserhalb S3 etwas abweicht.

Aufruf:
    python -X utf8 tools/probes/towers_value_swap_check.py --a g2-b35s1_p2row_ep1 --b g2-b35s1_p2row_ep8
"""
import argparse
import json
import sys
from pathlib import Path

import torch

_ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "engine" / "py"))

from entity_towers_net import VALUE_TOWER_PREFIXES  # noqa: E402


def load_state(version: str):
    path = _ROOT / "models" / f"alphazero_{version}.pth"
    ckpt = torch.load(path, map_location="cpu", weights_only=False)
    return ckpt["model_state"]


def compare(state_a, state_b):
    outside_diff, counts = [], {"outside_equal": 0, "value_equal": 0, "value_different": 0,
                                "value_one_sided": 0}
    for key in sorted(set(state_a) | set(state_b)):
        in_value = key.startswith(VALUE_TOWER_PREFIXES)
        both = key in state_a and key in state_b
        equal = (both and state_a[key].shape == state_b[key].shape
                 and torch.equal(state_a[key], state_b[key]))
        if in_value:
            counts["value_one_sided" if not both else
                   "value_equal" if equal else "value_different"] += 1
        elif equal:
            counts["outside_equal"] += 1
        else:
            outside_diff.append(key)
    return counts, outside_diff


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--a", required=True, help="Stand A, z.B. g2-b35s1_p2row_ep1")
    ap.add_argument("--b", required=True, help="Stand B")
    ap.add_argument("--out", default=None)
    args = ap.parse_args()
    counts, outside_diff = compare(load_state(args.a), load_state(args.b))
    ok = not outside_diff and counts["value_different"] + counts["value_one_sided"] > 0
    print(f"{args.a} gegen {args.b}: ausserhalb S3 gleich {counts['outside_equal']}, "
          f"abweichend {len(outside_diff)}; in S3 gleich {counts['value_equal']}, verschieden "
          f"{counts['value_different']}, einseitig {counts['value_one_sided']} -> "
          f"{'OK' if ok else 'NICHT OK'}", flush=True)
    for key in outside_diff[:20]:
        print(f"  abweichend ausserhalb S3: {key}", flush=True)
    if args.out:
        Path(args.out).write_text(json.dumps(
            {"tool": "tools/probes/towers_value_swap_check.py", "a": args.a, "b": args.b,
             "units": "Tensoren aus model_state", "counts": counts,
             "outside_different": outside_diff, "ok": ok}, indent=1), encoding="utf-8")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
