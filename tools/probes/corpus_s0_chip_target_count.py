# -*- coding: utf-8 -*-
"""Zaehlt je Korpus-Klasse die Tiling-Waehler (`tiling_choice.chooser`) und die daraus ableitbaren Chip-Policy-Ziele
(`engine/py/chip_policy_target.chip_policy_distribution`). Stichprobe 20 Dateien je Klasse (Mischung Seed 1).
Auftrag: PREREG_entity_g4_experiment_plan.md par.11d Punkt 1. Aufruf: python -X utf8 tools/probes/corpus_s0_chip_target_count.py <klasse> ...
"""
import sys, glob, collections, random
from pathlib import Path
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT)); sys.path.insert(0, str(ROOT / 'engine' / 'py'))
from corpus_io import load_records
from chip_policy_target import chip_policy_distribution
for cls in sys.argv[1:]:
    allf = sorted(glob.glob(str(ROOT / 'data' / f'selfplay_{cls}_2*.pkl')))
    files = allf[:]; random.Random(1).shuffle(files); files = files[:20]
    chooser = collections.Counter(); n = 0; targets = 0
    for f in files:
        for r in load_records(f):
            n += 1
            tc = r.get('tiling_choice')
            chooser[None if tc is None else tc.get('chooser')] += 1
            if chip_policy_distribution(r) is not None:
                targets += 1
    print(f"{cls}: Dateien {len(files)} von {len(allf)}, Records {n}, chooser {dict(chooser)}, Chip-Ziele {targets}", flush=True)
