# -*- coding: utf-8 -*-
"""Fit der Blattwert-Skala je Runde fuer die Kalibrierungs-Arena g2-b66
(evaluations/PREREG_entity_value_metric_validation.md par.7c). NUR Messinstrument, kein Rezept.

Eingabe: je Seite EIN Dump von `tools/checkpoint_val_eval.py --dump-predictions` (Felder wie
`tools/probes/value_tower_metrics.py` FIELDS). Korrigiert wird die Groesse, die die Suche als Blattwert
liest: `value_eu` = 0,5 + E[u] in [0, 1] (`engine/src/net_mcts.rs` `value_to_win_prob` am E[u]-Export).

Je Dump und Runde R1-R5, Grundmenge wie `slope_eu` in `value_tower_metric_sweep.py` (Zeilen mit
mask_vw > 0, endlichem M*, endlichem margin_nll und endlichem value_eu), Einheit Val-Zeile:
  * Datei-Split: die Val-Dateien werden nach Namen sortiert; gerade Positionen = Haelfte A (Fit),
    ungerade = Haelfte B (Pruefung). Deterministisch, kein Zufall.
  * Fit auf A: s_r = OLS-Steigung von u(M*) auf E[u] = value_eu - 0,5 (mit Achsenabschnitt, dieselbe
    Definition wie `slope_eu`). Die Engine staucht um 0,5: v' = 0,5 + s_r * (v - 0,5), also
    E[u]' = s_r * E[u]. Der Achsenabschnitt des Fits wird berichtet, aber NICHT korrigiert (par.7c legt
    eine reine Stauchung um 0,5 fest).
  * Pruefung auf B: Steigung vorher und nachher (nachher = vorher / s_r, Soll 1) und der quadratische
    Fehler (E[u] - u(M*))^2 vorher und nachher mit dem auf A gefitteten Faktor.
Die Faktoren stehen damit VOR der Arena fest. Mit `--base-spec` schreibt das Werkzeug je Dump eine NEUE
Spec `models/<name>.spec.json` = Basis-Spec plus `leaf_value_round_scale` (auf `--digits` Stellen gerundet;
eine vorhandene Datei wird nicht ueberschrieben).

Reihenfolge (kein halber Stand bei Abbruch): (1) VOR jeder Rechnung pruefen, dass keine Ziel-Spec
`models/<name>.spec.json` schon liegt, jede Basis-Spec lesbar ist und keine das Feld schon traegt;
(2) alle Dumps fitten; (3) das Artefakt `--out` schreiben; (4) erst danach die Specs. Jeder Abbruch in
(1) oder (2) hinterlaesst also weder Artefakt noch Spec.

Schutz gegen die falsche Groesse: die Arena w7 liest den HAUPTKOPF (Export ohne Rundenbloecke A1). Bei
Netzen MIT Rundenbloecken ist `value_eu` im Dump dagegen der Wert, den die Suche dieses Netzes liest
(A1: Block der Runde in R1-R4), und `tools/checkpoint_val_eval.py` schreibt dann zusaetzlich die
Kontrollfelder `value_p_main`, `value_eu_main`, `value_p_block`, `value_eu_block` (nur befuellt, wenn
das Netz `margin_round_logits` ausgibt; leere Listen werden nicht gespeichert). Traegt ein Dump eines
dieser Felder, bricht das Werkzeug ab, ausser mit `--allow-round-blocks`. Das Artefakt haelt je Seite
fest, ob der Dump Rundenbloecke traegt (`round_block_fields_in_dump`, `dump_has_round_blocks`).

Aufruf:
    python -X utf8 -u tools/probes/leaf_value_round_scale_fit.py \\
        --dumps g2-b66s1=<dir>/alphazero_g2-b35s1_p2row_ep8.npz g2-b66s2=<dir>/alphazero_g2-b35s2_p2row_ep8.npz \\
        --base-spec models/g2-b28s1.spec.json models/g2-b28s2.spec.json \\
        --out evaluations/artifacts/leaf_value_round_scale_fit_g2-b66.json
"""
import argparse
import json
import sys
import time
from datetime import datetime
from pathlib import Path

import numpy as np

_ROOT = Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(_ROOT / "tools"))

from round_seam_metric import file_positions, utility  # noqa: E402

ROUNDS = (1, 2, 3, 4, 5)
FIELDS = ("value_eu", "margin_eff_final", "margin_nll", "round", "mask_vw", "file_index", "file_names")
SPEC_FIELD = "leaf_value_round_scale"
# Felder, die checkpoint_val_eval.py NUR bei Netzen mit Rundenbloecken in den Dump schreibt
# (Ausgang `margin_round_logits` vorhanden; leere Listen werden nicht gespeichert).
ROUND_BLOCK_FIELDS = ("value_p_main", "value_eu_main", "value_p_block", "value_eu_block")
# Grenzen des Rust-Spec-Lesers (net_mcts.rs LEAF_VALUE_ROUND_SCALE_MAX).
SCALE_MAX = 4.0


def ols(x, y):
    """(Steigung, Achsenabschnitt) von y auf x; NaN bei konstantem x."""
    xm, ym = float(x.mean()), float(y.mean())
    xc = x - xm
    den = float((xc * xc).sum())
    if den <= 0:
        return float("nan"), float("nan")
    slope = float((xc * (y - ym)).sum() / den)
    return slope, ym - slope * xm


def fit_dump(path: Path, allow_round_blocks: bool = False):
    with np.load(path, allow_pickle=False) as z:
        missing = [k for k in FIELDS if k not in z]
        if missing:
            raise SystemExit(f"{path.name}: Felder fehlen {missing}")
        block_fields = [k for k in ROUND_BLOCK_FIELDS if k in z]
        if block_fields and not allow_round_blocks:
            raise SystemExit(
                f"{path.name}: Dump traegt Rundenblock-Felder {block_fields}; `value_eu` ist dann der "
                f"Wert der Suche DIESES Netzes (A1: Block der Runde), nicht der Hauptkopf, den die "
                f"Arena w7 liest. Abbruch (bewusst uebergehen: --allow-round-blocks).")
        d = {k: z[k] for k in FIELDS}
    file_pos, names = file_positions(d)
    eu = np.asarray(d["value_eu"], dtype=np.float64)
    m_star = np.asarray(d["margin_eff_final"], dtype=np.float64)
    nll = np.asarray(d["margin_nll"], dtype=np.float64)
    rounds = np.asarray(d["round"])
    keep = ((np.asarray(d["mask_vw"]) > 0) & np.isfinite(m_star) & np.isfinite(nll) & np.isfinite(eu))
    x_all = eu - 0.5
    y_all = utility(np.where(np.isfinite(m_star), m_star, 0.0))
    half_a = (file_pos % 2) == 0
    per_round, factors = {}, []
    for r in ROUNDS:
        s_all = keep & (rounds == r)
        a, b = s_all & half_a, s_all & ~half_a
        if a.sum() < 100 or b.sum() < 100:
            raise SystemExit(f"{path.name} R{r}: zu wenige Zeilen (A {int(a.sum())}, B {int(b.sum())})")
        slope_a, icpt_a = ols(x_all[a], y_all[a])
        slope_b, icpt_b = ols(x_all[b], y_all[b])
        slope_full, _ = ols(x_all[s_all], y_all[s_all])
        if not (np.isfinite(slope_a) and 0.0 < slope_a <= SCALE_MAX):
            raise SystemExit(f"{path.name} R{r}: Faktor {slope_a} ausserhalb (0, {SCALE_MAX}]")
        xb, yb = x_all[b], y_all[b]
        scaled = slope_a * xb
        clipped = float(np.mean((0.5 + scaled < 0.0) | (0.5 + scaled > 1.0)))
        per_round[f"R{r}"] = {
            "n_rows_fit_a": int(a.sum()), "n_rows_check_b": int(b.sum()),
            "n_files_fit_a": int(np.unique(file_pos[a]).size),
            "n_files_check_b": int(np.unique(file_pos[b]).size),
            "factor": slope_a, "intercept_fit_a": icpt_a,
            "slope_eu_all_rows": slope_full,
            "check_b": {
                "slope_before": slope_b, "slope_after": slope_b / slope_a,
                "intercept_before": icpt_b,
                "sq_err_before": float(np.mean((xb - yb) ** 2)),
                "sq_err_after": float(np.mean((scaled - yb) ** 2)),
                "share_clipped_after": clipped,
            },
        }
        factors.append(slope_a)
    return {"dump": path.name, "n_val_files": len(names),
            "round_block_fields_in_dump": block_fields, "dump_has_round_blocks": bool(block_fields),
            "rounds": per_round, "factors": factors}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--dumps", required=True, nargs="+", help="<name>=<dump.npz>, z.B. g2-b66s1=...")
    ap.add_argument("--base-spec", nargs="*", default=None,
                    help="je Dump eine Basis-Spec (gleiche Reihenfolge); schreibt models/<name>.spec.json")
    ap.add_argument("--digits", type=int, default=4, help="Rundung der Faktoren in der Spec")
    ap.add_argument("--allow-round-blocks", action="store_true",
                    help="Dumps von Netzen MIT Rundenbloecken zulassen (value_eu ist dann der Block der "
                         "Runde, nicht der Hauptkopf der Arena w7); Standard: Abbruch")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()
    t0, c0 = time.time(), time.process_time()
    pairs = []
    for item in args.dumps:
        if "=" not in item:
            raise SystemExit(f"--dumps erwartet <name>=<pfad>, bekam {item}")
        name, path = item.split("=", 1)
        pairs.append((name, Path(path)))
    names = [n for n, _ in pairs]
    if len(set(names)) != len(names):
        raise SystemExit(f"--dumps: Namen doppelt {names}")
    if args.base_spec is not None and len(args.base_spec) != len(pairs):
        raise SystemExit("--base-spec braucht genau eine Spec je Dump")
    # (1) Vorpruefung VOR jeder Rechnung: Ziel-Specs frei, Basis-Specs ohne das Feld.
    base_specs = {}
    if args.base_spec is not None:
        for i, (name, _) in enumerate(pairs):
            target = _ROOT / "models" / f"{name}.spec.json"
            if target.exists():
                raise SystemExit(f"{target} liegt schon (nicht ueberschreiben)")
            base = Path(args.base_spec[i])
            spec = json.loads(base.read_text(encoding="utf-8"))
            if SPEC_FIELD in spec:
                raise SystemExit(f"{base}: traegt schon {SPEC_FIELD}")
            base_specs[name] = (base, spec, target)
    # (2) Alle Fits; ein Abbruch hier hinterlaesst nichts.
    sides = {}
    for name, path in pairs:
        print(f"=== {datetime.now():%H:%M:%S} {name}: {path.name}", flush=True)
        res = fit_dump(path, allow_round_blocks=args.allow_round_blocks)
        spec_factors = [round(float(f), args.digits) for f in res["factors"]]
        res["spec_factors"] = spec_factors
        for r, f in zip(ROUNDS, spec_factors):
            c = res["rounds"][f"R{r}"]["check_b"]
            print(f"    R{r}: s = {f:.4f}  B: Steigung {c['slope_before']:.3f} -> {c['slope_after']:.3f}, "
                  f"quadr. Fehler {c['sq_err_before']:.5f} -> {c['sq_err_after']:.5f}", flush=True)
        if name in base_specs:
            res["base_spec"] = base_specs[name][0].as_posix()
            res["spec_written"] = f"models/{name}.spec.json"
        sides[name] = res
    out = {
        "tool": "tools/probes/leaf_value_round_scale_fit.py",
        "prereg": "evaluations/PREREG_entity_value_metric_validation.md par.7c",
        "created": datetime.now().isoformat(timespec="seconds"),
        "args": {"dumps": [f"{n}={p.name}" for n, p in pairs], "base_spec": args.base_spec, "digits": args.digits,
                 "allow_round_blocks": args.allow_round_blocks},
        "units": {
            "grundmenge": "Val-Zeilen mit mask_vw > 0, endlichem M*, margin_nll und value_eu, je Runde",
            "einheit": "Val-Zeile; Datei-Split nach sortiertem Dateinamen, gerade Position = A (Fit), ungerade = B",
            "factor": "OLS-Steigung u(M*) auf E[u] = value_eu - 0,5 auf Haelfte A (dimensionslos)",
            "sq_err": "Mittel von (E[u] - u(M*))^2 auf Haelfte B, nachher mit s_r * E[u]",
            "engine": "v' = 0,5 + s_r * (v - 0,5), v = value_eu, Runde des bewerteten Zustands",
        },
        "sides": sides,
        "laufzeit": {"wanduhr_s": round(time.time() - t0, 1), "cpu_s": round(time.process_time() - c0, 1),
                     "threads": 1, "s_je_partie": None},
    }
    # (3) Artefakt, (4) erst danach die Specs.
    Path(args.out).write_text(json.dumps(out, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"=== geschrieben: {args.out} ({out['laufzeit']['wanduhr_s']} s)", flush=True)
    for name, (base, spec, target) in base_specs.items():
        spec[SPEC_FIELD] = sides[name]["spec_factors"]
        with open(target, "x", encoding="utf-8") as fh:  # "x": nie ueberschreiben
            fh.write(json.dumps(spec, indent=2) + "\n")
        print(f"    Spec geschrieben: models/{name}.spec.json", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
