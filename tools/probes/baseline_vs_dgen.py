"""Auswertung der Basislinie (PREREG_foreign_position_baseline.md par.7): Aufschlag(X) minus D_gen.

Aufschlag(X) - D_gen = Fehler_g3(X) - Fehler_g2(F0), der F0-Fehler von g3-b31 kuerzt sich. CI per Bootstrap ueber
Dateien (10.000 Ziehungen), gepaart, wo beide Seiten aus denselben Dateien stammen (P1, P3), sonst ungepaart.
Aufruf: python -X utf8 tools/probes/baseline_vs_dgen.py evaluations/artifacts/foreign_position_baseline_remote.json
"""
import json, sys
import numpy as np
a = json.load(open(sys.argv[1], encoding="utf-8"))
Z = a["zeilen"]
B = 10000
def table(net, stage, m):
    d = {}
    for r in Z[net]:
        if r["stage"] == stage and r.get(m) is not None and not (isinstance(r[m], float) and np.isnan(r[m])):
            d.setdefault(r["file"], []).append(r[m])
    return d
rng = np.random.default_rng(20261224)
for m in ("value_brier", "policy_kl", "move_agree"):
    g2 = table("g2-b90", "F0", m)
    for st in ("F1", "F2", "F3", "P1", "P3"):
        g3 = table("g3-b31", st, m)
        files = sorted(set(g3) | set(g2)); paired = bool(set(g3) & set(g2))
        def stat(fs3, fs2):
            s3 = np.concatenate([g3[f] for f in fs3 if f in g3]); s2 = np.concatenate([g2[f] for f in fs2 if f in g2])
            return s3.mean() - s2.mean()
        k3, k2 = sorted(g3), sorted(g2)
        boots = np.empty(B)
        for b in range(B):
            if paired:
                fs = [files[i] for i in rng.integers(0, len(files), len(files))]; boots[b] = stat(fs, fs)
            else:
                boots[b] = stat([k3[i] for i in rng.integers(0, len(k3), len(k3))], [k2[i] for i in rng.integers(0, len(k2), len(k2))])
        lo, hi = np.percentile(boots, [2.5, 97.5])
        print(f"{m:12s} {st} {'gepaart' if paired else 'ungepaart'} n3={sum(map(len,g3.values()))} n2={sum(map(len,g2.values()))} diff={stat(k3,k2):+.5f} CI[{lo:+.5f};{hi:+.5f}]")
