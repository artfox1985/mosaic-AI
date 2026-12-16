"""K9 Entscheidungs-Schieflage des Wert-Turms (`PREREG_entity_value_metric_validation.md` par.6b).

Je Wert-Zeile des Tessa-Val-Satzes r = V_P - y (y = Ausgang aus Sicht der Zeile). Je Runde lineare Regression
von r auf sieben Merkmale der Stellung, jeweils eigene Seite minus Gegner:

    floor        Steine auf der Strafleiste
    lines_1_3    belegte Plaetze in den Musterreihen 1-3
    lines_4_6    belegte Plaetze in den Musterreihen 4-6
    cols_full    volle Spalten (`score_geo.col_fill` >= 6, wie scoring.rs)
    cols_ge4     Spalten mit mindestens 4 Steinen
    cols_ge3     Spalten mit mindestens 3 Steinen
    score        Punktestand

beta_f > 0 heisst: der Turm ueberschaetzt Stellungen mit mehr f. Kennzahl S = Summe_f (beta_f * sd_f)^2 je Runde,
"gesamt" = Mittel ueber R2-R5. Bootstrap ueber Val-Dateien: X'X, X'r und die Merkmalsmomente werden je Datei
summiert; eine Ziehung ist eine gewichtete Summe dieser Matrizen. Alle Staende sehen dieselben Ziehungen, die
Paarvergleiche sind damit gepaart.

Eingang: Dumps von `tools/checkpoint_val_eval.py --dump-predictions` (Felder `p_win`, `outcome`, `round`,
`mask_vw`, `file_index`, `file_names`) und die Val-Dateien selbst (Merkmale aus `state`). Die Zeile j einer Datei
ist der Record j; das Werkzeug prueft es (Zeilenzahl je Datei, Runde und Ausgang je Zeile) und bricht bei einer
Abweichung ab.

Aufruf (aus dem Hauptbaum):

    python -X utf8 -u tools/probes/value_decision_skew.py --dumps data/value_skew_dumps \\
        --data-dir data --out evaluations/artifacts/value_decision_skew.json
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import time
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
sys.path.insert(0, str(HERE.parent.parent))

FEATURES = ("floor", "lines_1_3", "lines_4_6", "cols_full", "cols_ge4", "cols_ge3", "score")
ROUNDS = (1, 2, 3, 4, 5)
SUMMARY_ROUNDS = (2, 3, 4, 5)

# Pruefpaare nach par.6b: (Name, A, B); A ist der Stand mit dem besseren Brier, B spielte in der Arena schlechter.
PAIRS = tuple(
    item
    for s in (1, 2)
    for item in (
        (f"W1_s{s}", f"alphazero_g2-b35s{s}_p2row_ep1", f"alphazero_g2-b35s{s}_p2row_ep8"),
        (f"W3_s{s}", f"alphazero_g2-b38s{s}_ep1", f"alphazero_g2-b38s{s}_ep8"),
        (f"W4_s{s}", f"alphazero_g2-b35s{s}_p2row_ep1", f"alphazero_g2-b38s{s}_ep2"),
    )
)


def side_features(player: dict) -> list[float]:
    lines = player.get("pattern_lines") or []
    fill = [len((pl or {}).get("tiles") or []) for pl in lines]
    fill += [0] * (6 - len(fill))
    cols = ((player.get("score_geo") or {}).get("col_fill")) or []
    return [
        float(len(player.get("floor") or [])),
        float(sum(fill[0:3])),
        float(sum(fill[3:6])),
        float(sum(1 for c in cols if c >= 6)),
        float(sum(1 for c in cols if c >= 4)),
        float(sum(1 for c in cols if c >= 3)),
        float(player.get("score") or 0),
    ]


def record_features(rec: dict) -> tuple[list[float], int]:
    """Merkmale eigene Seite minus Gegner aus Sicht von `rec["player"]`, dazu die Runde des Zustands."""
    st = rec["state"]
    if isinstance(st, str):
        st = json.loads(st)
    me = int(rec["player"])
    own = side_features(st["players"][me])
    opp = side_features(st["players"][1 - me])
    return [a - b for a, b in zip(own, opp)], int(st["round"])


def record_outcome(rec: dict) -> float:
    """Ausgang aus Sicht von `rec["player"]`: 1 Sieg, 0 Niederlage, 0,5 Remis (winner None oder -1)."""
    w = rec.get("winner")
    if w is None or int(w) < 0:
        return 0.5
    return 1.0 if int(w) == int(rec["player"]) else 0.0


def load_file_features(path: str):
    from corpus_io import load_records_fh
    with open(path, "rb") as fh:
        recs = load_records_fh(fh)
    feats, rounds, outcomes = [], [], []
    for rec in recs:
        f, r = record_features(rec)
        feats.append(f)
        rounds.append(r)
        outcomes.append(record_outcome(rec))
    return np.asarray(feats, dtype=np.float64), np.asarray(rounds), np.asarray(outcomes)


def check_alignment(name: str, dump_round, dump_outcome, rec_round, rec_outcome) -> dict:
    """Zeile j des Dumps gegen Record j. Liefert Zaehler; der Aufrufer bricht bei Abweichung ab."""
    n_dump, n_rec = len(dump_round), len(rec_round)
    out = {"file": name, "n_dump": n_dump, "n_records": n_rec, "round_mismatch": None, "outcome_mismatch": None}
    if n_dump != n_rec:
        return out
    out["round_mismatch"] = int(np.sum(np.asarray(dump_round).astype(int) != rec_round))
    out["outcome_mismatch"] = int(np.sum(np.abs(np.asarray(dump_outcome, dtype=float) - rec_outcome) > 1e-6))
    return out


def file_sums(x: np.ndarray, r: np.ndarray, rounds: np.ndarray) -> dict:
    """Je Runde die Summen einer Datei: n, X'X und X'r (mit Achsenabschnitt), Summe x und x^2."""
    out = {}
    for rd in ROUNDS:
        m = rounds == rd
        xx = x[m]
        xa = np.hstack([np.ones((len(xx), 1)), xx])
        out[rd] = {
            "n": float(m.sum()),
            "xtx": xa.T @ xa,
            "xtr": xa.T @ r[m],
            "sx": xx.sum(axis=0),
            "sxx": (xx * xx).sum(axis=0),
        }
    return out


def skew_from_sums(n, xtx, xtr, sx, sxx) -> dict:
    """beta (ohne Achsenabschnitt), sd der Merkmale und S aus aufsummierten Groessen."""
    if n < len(FEATURES) + 2:
        return {"n": int(n), "beta": None, "sd": None, "S": None}
    coef = np.linalg.lstsq(xtx, xtr, rcond=None)[0]
    mean = sx / n
    var = np.maximum(sxx / n - mean * mean, 0.0)
    sd = np.sqrt(var)
    beta = coef[1:]
    return {"n": int(n), "beta": beta, "sd": sd, "S": float(np.sum((beta * sd) ** 2))}


def stack_files(per_file: list[dict]) -> dict:
    """Je Runde die Datei-Summen als Felder mit fuehrender Dateiachse (fuer gewichtete Summen per tensordot)."""
    return {rd: {k: np.stack([np.asarray(pf[rd][k], dtype=np.float64) for pf in per_file])
                 for k in ("n", "xtx", "xtr", "sx", "sxx")} for rd in ROUNDS}


def checkpoint_skew(stacked: dict, weights: np.ndarray) -> dict:
    """Schieflage eines Stands je Runde fuer Dateigewichte (1 = Punktwert, Bootstrap = Ziehungszahl)."""
    res = {}
    for rd in ROUNDS:
        a = stacked[rd]
        res[rd] = skew_from_sums(*(np.tensordot(weights, a[k], axes=1) for k in ("n", "xtx", "xtr", "sx", "sxx")))
    vals = [res[rd]["S"] for rd in SUMMARY_ROUNDS if res[rd]["S"] is not None]
    res["gesamt_S"] = float(np.mean(vals)) if vals else None
    floors = [res[rd]["beta"][0] for rd in SUMMARY_ROUNDS if res[rd]["beta"] is not None]
    res["gesamt_beta_floor"] = float(np.mean(floors)) if floors else None
    return res


def interval(draws) -> dict:
    a = np.asarray([d for d in draws if d is not None], dtype=float)
    if len(a) == 0:
        return {"lo": None, "hi": None, "n": 0}
    return {"lo": float(np.percentile(a, 2.5)), "hi": float(np.percentile(a, 97.5)), "n": int(len(a))}


def excludes_zero(ci: dict, sign: int) -> bool:
    if ci["lo"] is None:
        return False
    return ci["lo"] > 0 if sign > 0 else ci["hi"] < 0


def verdict(point: dict, boot: dict) -> dict:
    """Pruefregel par.6b. `point` und `boot` je Paar: dS = S(B) - S(A), dbf = beta_floor(B) - beta_floor(A)."""
    core_diff = point["W4_s1"]["dS"] - point["W4_s2"]["dS"]
    core_diff_ci = interval([a - b for a, b in zip(boot["W4_s1"]["dS"], boot["W4_s2"]["dS"])])
    floor_ci = interval(boot["W4_s1"]["dbf"])
    rule1 = core_diff > 0 and excludes_zero(core_diff_ci, +1) and point["W4_s1"]["dbf"] > 0 and excludes_zero(floor_ci, +1)
    direction = {k: point[k]["dS"] > 0 for k in ("W1_s1", "W1_s2", "W3_s1", "W3_s2")}
    rule2 = all(direction.values())
    return {
        "regel1_W4": {"dS_s1_minus_dS_s2": core_diff, "ci": core_diff_ci,
                      "dbeta_floor_s1": point["W4_s1"]["dbf"], "ci_floor": floor_ci, "erfuellt": bool(rule1)},
        "regel2_richtung": {"S_B_groesser_S_A": direction, "erfuellt": bool(rule2)},
        "bestanden": bool(rule1 and rule2),
    }


def _jsonable(obj):
    if isinstance(obj, dict):
        return {str(k): _jsonable(v) for k, v in obj.items()}
    if isinstance(obj, (list, tuple)):
        return [_jsonable(v) for v in obj]
    if isinstance(obj, np.ndarray):
        return [float(v) for v in obj]
    if isinstance(obj, (np.floating, np.integer)):
        return obj.item()
    return obj


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--dumps", required=True, help="Verzeichnis mit <stem>.npz")
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--out", required=True)
    ap.add_argument("--boot", type=int, default=1000)
    ap.add_argument("--seed", type=int, default=20261213)
    args = ap.parse_args()
    t0, c0 = time.perf_counter(), time.process_time()

    stems = sorted({s for _, a, b in PAIRS for s in (a, b)})
    dumps = {}
    for s in stems:
        p = Path(args.dumps) / f"{s}.npz"
        if not p.exists():
            raise SystemExit(f"Dump fehlt: {p}")
        dumps[s] = dict(np.load(p, allow_pickle=False))
    names = [str(n) for n in dumps[stems[0]]["file_names"]]
    for s in stems:
        if [str(n) for n in dumps[s]["file_names"]] != names:
            raise SystemExit(f"{s}: andere Val-Dateien als {stems[0]}")
    print(f"[plan] {len(stems)} Staende, {len(names)} Val-Dateien, {args.boot} Ziehungen", flush=True)

    ref = dumps[stems[0]]
    fidx = ref["file_index"].astype(int)
    alignment, per_file = [], {s: [] for s in stems}
    for j, name in enumerate(names):
        feats, rec_rounds, rec_out = load_file_features(os.path.join(args.data_dir, name))
        m = fidx == j
        chk = check_alignment(name, ref["round"][m], ref["outcome"][m], rec_rounds, rec_out)
        alignment.append(chk)
        if chk["n_dump"] != chk["n_records"] or chk["round_mismatch"] or chk["outcome_mismatch"]:
            raise SystemExit(f"Zuordnung Dump zu Record gebrochen: {chk}")
        for s in stems:
            d = dumps[s]
            mm = (d["file_index"].astype(int) == j)
            vw = d["mask_vw"][mm].astype(bool) if "mask_vw" in d else np.ones(int(mm.sum()), bool)
            r = d["p_win"][mm].astype(float) - d["outcome"][mm].astype(float)
            per_file[s].append(file_sums(feats[vw], r[vw], rec_rounds[vw]))
        if (j + 1) % 25 == 0 or j + 1 == len(names):
            print(f"[lesen] {j + 1}/{len(names)} Dateien, {time.perf_counter() - t0:.0f} s", flush=True)

    stacked = {s: stack_files(per_file[s]) for s in stems}
    ones = np.ones(len(names))
    point_by_checkpoint = {s: checkpoint_skew(stacked[s], ones) for s in stems}
    point = {k: {"dS": point_by_checkpoint[b]["gesamt_S"] - point_by_checkpoint[a]["gesamt_S"],
                 "dbf": point_by_checkpoint[b]["gesamt_beta_floor"] - point_by_checkpoint[a]["gesamt_beta_floor"]}
             for k, a, b in PAIRS}

    rng = np.random.default_rng(args.seed)
    boot = {k: {"dS": [], "dbf": []} for k, _, _ in PAIRS}
    for i in range(args.boot):
        w = np.bincount(rng.integers(0, len(names), len(names)), minlength=len(names)).astype(float)
        st = {s: checkpoint_skew(stacked[s], w) for s in stems}
        for k, a, b in PAIRS:
            ok = st[a]["gesamt_S"] is not None and st[b]["gesamt_S"] is not None
            boot[k]["dS"].append(st[b]["gesamt_S"] - st[a]["gesamt_S"] if ok else None)
            boot[k]["dbf"].append(st[b]["gesamt_beta_floor"] - st[a]["gesamt_beta_floor"] if ok else None)
        if (i + 1) % 200 == 0:
            print(f"[bootstrap] {i + 1}/{args.boot}, {time.perf_counter() - t0:.0f} s", flush=True)

    result = {
        "prereg": "evaluations/PREREG_entity_value_metric_validation.md par.6b",
        "werkzeug": "tools/probes/value_decision_skew.py",
        "einheiten": {"beta": "Siegwahrscheinlichkeit je Merkmalseinheit (eigene Seite minus Gegner)",
                      "S": "Summe_f (beta_f * sd_f)^2, Siegwahrscheinlichkeit^2", "gesamt": "Mittel R2-R5",
                      "grundmenge": "Wert-Zeilen (mask_vw) des Tessa-Val-Satzes je Runde"},
        "merkmale": list(FEATURES),
        "paare": [{"name": k, "A": a, "B": b} for k, a, b in PAIRS],
        "zuordnung": {"dateien": len(alignment), "zeilen": int(sum(c["n_dump"] for c in alignment)),
                      "abweichungen": 0},
        "staende": {s: {str(rd): {"n": v[rd]["n"], "S": v[rd]["S"],
                                  "beta": dict(zip(FEATURES, v[rd]["beta"])) if v[rd]["beta"] is not None else None,
                                  "sd": dict(zip(FEATURES, v[rd]["sd"])) if v[rd]["sd"] is not None else None}
                        for rd in ROUNDS} | {"gesamt_S": v["gesamt_S"], "gesamt_beta_floor": v["gesamt_beta_floor"]}
                    for s, v in point_by_checkpoint.items()},
        "paarvergleich": {k: {"dS": point[k]["dS"], "dS_ci": interval(boot[k]["dS"]),
                              "dbeta_floor": point[k]["dbf"], "dbeta_floor_ci": interval(boot[k]["dbf"])}
                          for k, _, _ in PAIRS},
        "verdikt": verdict(point, boot),
        "laufzeit": {"wanduhr_s": round(time.perf_counter() - t0, 1), "cpu_s": round(time.process_time() - c0, 1),
                     "threads": 1, "s_je_partie": None},
    }
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    Path(args.out).write_text(json.dumps(_jsonable(result), ensure_ascii=False, indent=1), encoding="utf-8")
    v = result["verdikt"]
    print(f"[verdikt] Regel 1 (W4) {v['regel1_W4']['erfuellt']}, Regel 2 (Richtung) {v['regel2_richtung']['erfuellt']}, "
          f"bestanden {v['bestanden']}", flush=True)
    print(f"[fertig] {args.out} ({result['laufzeit']['wanduhr_s']} s)", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
