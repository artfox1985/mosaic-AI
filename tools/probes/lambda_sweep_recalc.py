# -*- coding: utf-8 -*-
"""tools/probes/lambda_sweep_recalc.py -- die zwei offenen Nachrechnungen zum lambda-Sweep
(evaluations/PREREG_entity_g3_window.md par.11 B, Nr. 2 und Nr. 5), OHNE neue Netzauswertung.

Quelle: die Val-Artefakte der Auswahlregel (`arena_epoch_<arm>s<seed>_val_eval.json`, Epochen 1-8 je Arm) und
`lambda_sweep_<g2-b25>s<seed>_epochs_val_eval.json` (alle acht Epochen von g2-b25 = lambda 0,3). Grundmenge je
Checkpoint: Tessa-Val-Satz (150 Dateien), Zeilen mit bekanntem Ausgang je Runde (Felder `rb_R<k>_n`,
`rb_R<k>_sq_net`: Brier des Netzes gegen den REINEN Ausgang, wie `round_brier` im Artefakt). Einheit: Brier
(mittlerer quadratischer Fehler je Zeile). Paarung je Datei (gleicher Dateiname), Bootstrap ueber Dateien,
1.000 Ziehungen, 95-%-Perzentil-Intervall; Brier einer Ziehung = Summe sq / Summe n ueber die gezogenen Dateien.

Nr. 2 (Leseregel "lambda je Runde", Wortlaut par.11 B): D(R) = Brier(lambda) - Brier(0,3) an DERSELBEN Epoche;
DiD = D(frueh) - D(R5), frueh = R1 bzw. R2. Gestuetzt fuer ein Paar (lambda, frueh), wenn das DiD-Intervall in
BEIDEN Seeds die 0 ausschliesst UND D(R5) selbst nicht signifikant schlechter ist (Intervall nicht ganz ueber 0).
Gerechnet fuer alle lambda in {0,15; 0,5; 0,7; 1,0} und alle Epochen 1-8; berichtet wird alles, die Leseregel
legt keine Epoche fest (Vielzahl der Vergleiche steht im Artefakt).

Nr. 5 ("Beimischung noetig" an Epoche 1): g2-b27 (lambda 1,0) Epoche 1 minus g2-b25 (0,3) Epoche 1, Brier R3,
R4, R5. Belegt, wenn 1,0 in mindestens einer der Runden 3-5 in beiden Seeds signifikant schlechter ist
(Regel aus `tools/probes/lambda_sweep_readout.py`, Lesung 2).

    python -X utf8 -u tools/probes/lambda_sweep_recalc.py --out evaluations/artifacts/lambda_sweep_recalc.json
"""
from __future__ import annotations

import argparse
import json
import os
import re
import time
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
ARMS = {0.15: "g2-b08", 0.3: "g2-b25", 0.5: "g2-b17", 0.7: "g2-b18", 1.0: "g2-b27"}
ROUNDS = ("R1", "R2", "R3", "R4", "R5")
STEM_RE = re.compile(r"alphazero_(g2-b\d+)s(\d+)_p_ep(\d+)\.pth$")


def load_round_sums(artifact_dir: Path, seed: int) -> dict:
    """{(arm, epoch): {file: {round: (sq, n)}}} aus allen Val-Artefakten eines Seeds."""
    paths = [artifact_dir / f"arena_epoch_{a}s{seed}_val_eval.json" for a in ARMS.values() if a != "g2-b25"]
    paths.append(artifact_dir / f"lambda_sweep_g2-b25s{seed}_epochs_val_eval.json")
    out: dict = {}
    for p in paths:
        doc = json.loads(p.read_text(encoding="utf-8"))
        fields = doc["per_file_fields"]
        idx = {r: (fields.index(f"rb_{r}_sq_net"), fields.index(f"rb_{r}_n")) for r in ROUNDS}
        for ck in doc["checkpoints"]:
            m = STEM_RE.search(Path(ck["path"].replace("\\", "/")).name)
            if not m or int(m.group(2)) != seed:
                continue
            key = (m.group(1), int(m.group(3)))
            if key in out:
                continue
            out[key] = {f: {r: (float(v[idx[r][0]]), float(v[idx[r][1]])) for r in ROUNDS}
                        for f, v in ck["per_file"].items()}
    return out


def brier_matrix(sums: dict, files: list[str], rnd: str) -> tuple[np.ndarray, np.ndarray]:
    sq = np.array([sums[f][rnd][0] for f in files])
    n = np.array([sums[f][rnd][1] for f in files])
    return sq, n


def summarize(point: float, draws: np.ndarray) -> dict:
    lo, hi = np.percentile(draws, [2.5, 97.5])
    return {"value": point, "ci95": [float(lo), float(hi)],
            "excludes_zero": bool(lo > 0 or hi < 0), "above_zero": bool(lo > 0)}


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--artifact-dir", default="evaluations/artifacts")
    ap.add_argument("--seeds", type=int, nargs="+", default=[1, 2])
    ap.add_argument("--draws", type=int, default=1000)
    ap.add_argument("--rng-seed", type=int, default=20261210)
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    t0, c0 = time.time(), time.process_time()
    rng = np.random.default_rng(args.rng_seed)
    result = {"tool": "tools/probes/lambda_sweep_recalc.py", "prereg": "PREREG_entity_g3_window.md par.11 B",
              "grundmenge": "Tessa-Val-Satz, Zeilen mit bekanntem Ausgang je Runde (rb_*), Paarung je Datei",
              "einheit": "Brier gegen den reinen Ausgang", "draws": args.draws, "seeds": {}}
    for seed in args.seeds:
        sums = load_round_sums(ROOT / args.artifact_dir, seed)
        files = sorted(set.intersection(*[set(v.keys()) for v in sums.values()]))
        nf = len(files)
        boot = rng.integers(0, nf, size=(args.draws, nf))

        def brier_and_draws(arm, ep, rnd):
            sq, n = brier_matrix(sums[(arm, ep)], files, rnd)
            return sq.sum() / n.sum(), sq[boot].sum(1) / n[boot].sum(1), n.sum()

        seed_out = {"n_files": nf, "checkpoints": sorted(f"{a} ep{e}" for a, e in sums), "nr2": {}, "nr5": {}}
        ref = ARMS[0.3]
        for lam, arm in ARMS.items():
            if lam == 0.3:
                continue
            for ep in range(1, 9):
                if (arm, ep) not in sums or (ref, ep) not in sums:
                    continue
                d = {}
                for rnd in ROUNDS:
                    b1, d1, n1 = brier_and_draws(arm, ep, rnd)
                    b0, d0, _ = brier_and_draws(ref, ep, rnd)
                    d[rnd] = (b1 - b0, d1 - d0, int(n1))
                cell = {"D": {r: dict(summarize(d[r][0], d[r][1]), n_rows=d[r][2]) for r in ROUNDS}}
                for early in ("R1", "R2"):
                    cell[f"DiD_{early}_minus_R5"] = summarize(d[early][0] - d["R5"][0], d[early][1] - d["R5"][1])
                seed_out["nr2"][f"lambda {lam} ep{ep}"] = cell
        b27, b25 = ARMS[1.0], ARMS[0.3]
        for rnd in ("R3", "R4", "R5"):
            b1, d1, n1 = brier_and_draws(b27, 1, rnd)
            b0, d0, _ = brier_and_draws(b25, 1, rnd)
            seed_out["nr5"][rnd] = dict(summarize(b1 - b0, d1 - d0), brier_b27_ep1=b1, brier_b25_ep1=b0,
                                        n_rows=int(n1))
        result["seeds"][str(seed)] = seed_out
        print(f"Seed {seed}: {nf} Dateien, {len(sums)} Checkpoints", flush=True)

    # Leseregel Nr. 2 je (lambda, Epoche, frueh): beide Seeds DiD ohne 0 und R5 nicht signifikant schlechter
    verdict2 = {}
    keys = result["seeds"][str(args.seeds[0])]["nr2"].keys()
    for k in keys:
        for early in ("R1", "R2"):
            ok = all(k in result["seeds"][str(s)]["nr2"]
                     and result["seeds"][str(s)]["nr2"][k][f"DiD_{early}_minus_R5"]["excludes_zero"]
                     and not result["seeds"][str(s)]["nr2"][k]["D"]["R5"]["above_zero"] for s in args.seeds)
            same_sign = len({np.sign(result["seeds"][str(s)]["nr2"][k][f"DiD_{early}_minus_R5"]["value"])
                             for s in args.seeds if k in result["seeds"][str(s)]["nr2"]}) == 1
            verdict2[f"{k} {early}"] = bool(ok and same_sign)
    result["nr2_supported_cells"] = [k for k, v in verdict2.items() if v]
    result["nr2_cells_total"] = len(verdict2)
    result["nr5_belegt"] = any(all(result["seeds"][str(s)]["nr5"][r]["above_zero"] for s in args.seeds)
                               for r in ("R3", "R4", "R5"))
    result["laufzeit"] = {"wanduhr_s": round(time.time() - t0, 2), "cpu_s": round(time.process_time() - c0, 2),
                          "threads": 1, "s_je_partie": None,
                          "hinweis": "reine JSON-Rechnung; lief neben den Fit-Partien (GEBREMST moeglich)"}
    Path(args.out).write_text(json.dumps(result, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"Nr. 2: {len(result['nr2_supported_cells'])} von {len(verdict2)} Zellen gestuetzt: "
          f"{result['nr2_supported_cells']}", flush=True)
    print(f"Nr. 5 belegt: {result['nr5_belegt']}", flush=True)


if __name__ == "__main__":
    main()
