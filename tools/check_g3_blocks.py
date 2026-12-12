# -*- coding: utf-8 -*-
"""Prueft die Datei-Bloecke einer g3-Liste: vorhanden, lesbar, Zeilenzahl stimmig (Fahrplan
PREREG_entity_g3_experiment_plan.md par.10.3). Gleiche Schluesselbildung wie der Bau
(`tools/build_cache_incremental.py::_block_path`); die Umgebung des Baus setzt das Werkzeug selbst (G3_BUILD_ENV).
Exit 0 nur, wenn jeder Block da und lesbar ist.

    python -X utf8 tools/check_g3_blocks.py data/window_entity_g3_26k_train.txt
"""
import os
import sys

# Umgebung des Block-Baus (tools/chains/entity_g3_cache_blocks_main.ps1), VOR dem Import gesetzt: config bindet
# die Eingangsbreite beim Import. Nur Defaults; eine gesetzte Umgebung (z.B. Chip-Gedaechtnis) bleibt.
G3_BUILD_ENV = {
    "MOSAIC_CACHE_MARGIN_DIST": "1", "MOSAIC_FEATURES_FROM_RUST": "1", "MOSAIC_IGNORE_POLICY_TARGET_VALID": "1",
    "MOSAIC_MARGIN_NOW_BOOKED": "1", "MOSAIC_MASK_DICE_PHASE_VALUE": "1", "MOSAIC_MOON_TARGET_SOURCE": "label",
    "MOSAIC_CACHE_ROOT_MARGIN_MOMENTS": "1",
}
for _key, _value in G3_BUILD_ENV.items():
    os.environ.setdefault(_key, _value)

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path[:0] = [os.path.join(ROOT, "tools"), os.path.join(ROOT, "engine", "py"), ROOT]

import h5py  # noqa: E402
import numpy as np  # noqa: E402
from build_cache_incremental import _block_path  # noqa: E402

BUILD_KWARGS = dict(encoder="2d", value_target_variant="nortv", conjunction_head=False)


def main() -> int:
    list_path = sys.argv[1]
    names = [ln.strip() for ln in open(list_path, encoding="utf-8-sig")
             if ln.strip() and not ln.startswith("#")]
    ok = defect = missing = rows = with_moment = 0
    findings = []
    for name in names:
        path = _block_path("data", name, BUILD_KWARGS)
        if not os.path.exists(path):
            missing += 1
            findings.append(("fehlt", name))
            continue
        try:
            with h5py.File(path, "r") as h5:
                moment = h5["root_margin_mean"][:]
                n_states = h5["states"].shape[0]
                if len(moment) != n_states:
                    raise ValueError(f"root_margin_mean {len(moment)} gegen states {n_states}")
                rows += n_states
                with_moment += int((~np.isnan(moment)).sum())
                ok += 1
        except Exception as exc:  # defekter oder halb geschriebener Block
            defect += 1
            findings.append(("defekt", name, str(exc)[:80]))
    chip = os.environ.get("MOSAIC_CHIP_MEMORY_FEATURES", "0")
    print(f"{list_path}: chip={chip} Dateien={len(names)} ok={ok} defekt={defect} fehlt={missing} "
          f"Zeilen={rows} mit_Moment={with_moment}", findings[:5], flush=True)
    return 0 if ok == len(names) else 1


if __name__ == "__main__":
    sys.exit(main())
