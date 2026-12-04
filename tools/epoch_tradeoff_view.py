# -*- coding: utf-8 -*-
"""Terminal-Grafik: Wert-Brier gegen Policy-Val je Epoche, relativ zu einem Bezugspunkt.

Anlass (Nutzer 2026-12-04): g2-b25 ging an der Policy-besten Epoche in die Arena, mit besserer
Policy und schlechterem Brier als g2-b01. Beide Zahlen standen in einer Tabelle; dass die Bahn
erst nach links (Policy gewinnt) und dann nur noch nach oben laeuft (Wert verliert), sieht man
erst im Bild. Regel dazu: `evaluations/PREREG_entity_g2_window.md` par.5b, "Auswahlregel des
Arena-Stands" (eine Groesse besser, die andere gleich).

Achsen: x = policy_val_loss minus Bezug (links = besser), y = value_val_brier minus Bezug
(unten = besser). Jede Epoche eines Laufs ist ein Zeichen. Felder:

    ZIEL        Policy besser, Brier hoechstens um die Schwelle schlechter
    TAUSCH      Policy besser, Brier ueber der Schwelle
    KEIN GEWINN Policy nicht besser, Brier innerhalb der Schwelle
    SCHLECHTER  Policy nicht besser, Brier ueber der Schwelle

**Die Schwelle ist ein Richtwert, kein Entscheid.** Gelesen wird der Val-Split des Trainings
(`epoch_history`); die registrierte Auswahlregel rechnet gepaart auf dem festen Val-Satz mit
Intervall und erst nach dem Lauf. Default 0,0015 = 90-%-Quantil des Seed-Abstands |s1 - s2|
des Val-Split-Brier je Epoche, gemessen am 2026-12-04 an den g2-Armen mit zwei fertigen Seeds
(b01, b19, b20, b21, b22, b25; n = 28 Epochen-Differenzen aus 6 Seed-Paaren, Grundmenge
`epoch_history` der Trainings-Manifeste, Einheit Brier ueber alle Runden; Median 0,00075,
Maximum 0,0020). Die Epochen eines Arms sind nicht unabhaengig, tragend sind die 6 Paare.
Abgeloest ist damit die fruehere 0,0025 (Seed-Streuung je Runde auf dem Tessa-Val-Satz,
Wertziel par.10.33: andere Grundmenge, andere Einheit).

Quellen je Lauf, in dieser Reihenfolge:
1. Trainings-Manifest mit `epoch_history` (liegt erst NACH dem Training vor),
2. Zwischenstand `models/alphazero_<name>_resume.pth` (traegt `epoch_history` je Epoche;
   wird waehrend des Trainings gelesen, ein gerade geschriebener Stand wird uebersprungen).

Ohne `--reference` ist der Bezug die Brier-beste Epoche des ersten Laufs selbst (Eigenbezug):
das Bild zeigt dann, was die Epochen danach an Policy holen und an Brier kosten.

Beispiele:
    python tools/epoch_tradeoff_view.py --run g2-b27s1_p --watch 120
    python tools/epoch_tradeoff_view.py --reference g2-b01s1_p --run g2-b25s1_p
    python tools/epoch_tradeoff_view.py --reference g2-b25s1_p:2 --run g2-b27s1_p --watch 120
    python tools/epoch_tradeoff_view.py --reference g2-b25s1_p:2 --run g2-b27s1_p g2-b18s1_p

Nur lesend, keine Last ausser dem Laden eines Zwischenstands.
"""
from __future__ import annotations

import argparse
import glob
import json
import os
import sys
import time

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
MODELS_DIR = os.path.join(ROOT, "models")
DEFAULT_BRIER_TOL = 0.0015
POLICY_KEY = "policy_val_loss"
BRIER_KEY = "value_val_brier"
EPOCH_MARKS = "123456789abcdefghijklmnopqrstuvwxyz"
RUN_MARKS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"

ZONE_TARGET = "ZIEL"
ZONE_TRADE = "TAUSCH"
ZONE_NO_GAIN = "KEIN GEWINN"
ZONE_WORSE = "SCHLECHTER"


def de(value: float, digits: int, signed: bool = True) -> str:
    """Zahl mit Dezimalkomma; mit Vorzeichen fuer Abstaende."""
    text = f"{value:+.{digits}f}" if signed else f"{value:.{digits}f}"
    return text.replace(".", ",")


def find_manifest(name: str, models_dir: str = MODELS_DIR) -> str | None:
    """Juengstes Trainings-Manifest eines Laufnamens, oder der Pfad selbst."""
    if os.path.isfile(name):
        return name
    hits = sorted(glob.glob(os.path.join(models_dir, f"manifest_train_{name}_*.json")))
    return hits[-1] if hits else None


def clean_history(raw) -> list[dict]:
    """Nur Epochen mit beiden Messwerten, sortiert nach Epoche."""
    out = []
    for entry in raw or []:
        policy, brier = entry.get(POLICY_KEY), entry.get(BRIER_KEY)
        if policy is None or brier is None or entry.get("epoch") is None:
            continue
        out.append({"epoch": int(entry["epoch"]), "policy": float(policy), "brier": float(brier)})
    return sorted(out, key=lambda e: e["epoch"])


def load_history(name: str, models_dir: str = MODELS_DIR) -> tuple[list[dict], str]:
    """Epochenverlauf eines Laufs und seine Quelle ("manifest", "resume" oder "fehlt")."""
    manifest = find_manifest(name, models_dir)
    if manifest is not None:
        with open(manifest, encoding="utf-8") as fh:
            history = clean_history(json.load(fh).get("epoch_history"))
        if history:
            return history, "manifest"
    resume = os.path.join(models_dir, f"alphazero_{name}_resume.pth")
    if os.path.isfile(resume):
        try:
            import torch  # erst hier: der Manifest-Pfad braucht kein torch
            state = torch.load(resume, map_location="cpu", weights_only=False)
            # Der Zwischenstand buendelt seine Verlaufslisten unter "lists" (train.py, Speicherblock
            # des Zwischenstands); die flache Lage bleibt als Rueckfall lesbar.
            raw = (state.get("lists") or {}).get("epoch_history") or state.get("epoch_history")
            history = clean_history(raw)
            if history:
                return history, "resume"
        except Exception as exc:  # Stand wird gerade geschrieben oder ist unlesbar
            return [], f"resume unlesbar ({type(exc).__name__})"
        return [], "resume ohne fertige Epoche"
    return [], "fehlt"


def pick_reference(history: list[dict], epoch: int | None) -> dict:
    """Bezugspunkt: die genannte Epoche, sonst die Brier-beste (wie `select_by_brier`)."""
    if not history:
        raise ValueError("Bezugslauf ohne Epochenverlauf")
    if epoch is None:
        return min(history, key=lambda e: e["brier"])
    for entry in history:
        if entry["epoch"] == epoch:
            return entry
    raise ValueError(f"Bezugslauf hat keine Epoche {epoch}")


def classify(d_policy: float, d_brier: float, brier_tol: float) -> str:
    policy_better = d_policy < 0.0
    value_held = d_brier <= brier_tol
    if policy_better and value_held:
        return ZONE_TARGET
    if policy_better:
        return ZONE_TRADE
    if value_held:
        return ZONE_NO_GAIN
    return ZONE_WORSE


def to_points(history: list[dict], reference: dict, brier_tol: float) -> list[dict]:
    points = []
    for entry in history:
        d_policy = entry["policy"] - reference["policy"]
        d_brier = entry["brier"] - reference["brier"]
        points.append({"epoch": entry["epoch"], "d_policy": d_policy, "d_brier": d_brier,
                       "zone": classify(d_policy, d_brier, brier_tol)})
    return points


def best_in_target(points: list[dict]) -> dict | None:
    """Policy-beste Epoche im Zielfeld (Punkt 3 der Auswahlregel, hier auf dem Val-Split)."""
    target = [p for p in points if p["zone"] == ZONE_TARGET]
    return min(target, key=lambda p: p["d_policy"]) if target else None


def render(runs: list[dict], brier_tol: float, width: int = 60, height: int = 16) -> str:
    """Zeichnet alle Laeufe in eine Ebene. `runs`: [{"name", "points"}]."""
    all_points = [p for run in runs for p in run["points"]]
    xs = [p["d_policy"] for p in all_points] + [0.0]
    ys = [p["d_brier"] for p in all_points] + [0.0, brier_tol]
    x_pad = max(1e-9, (max(xs) - min(xs)) * 0.06)
    y_pad = max(1e-9, (max(ys) - min(ys)) * 0.08)
    x_min, x_max = min(xs) - x_pad, max(xs) + x_pad
    y_min, y_max = min(ys) - y_pad, max(ys) + y_pad

    def col(x: float) -> int:
        return int(round((x - x_min) / (x_max - x_min) * (width - 1)))

    def row(y: float) -> int:
        return int(round((y_max - y) / (y_max - y_min) * (height - 1)))

    grid = [[" "] * width for _ in range(height)]
    zero_col, zero_row, tol_row = col(0.0), row(0.0), row(brier_tol)
    for r in range(height):
        grid[r][zero_col] = ":"
    for c in range(width):
        grid[zero_row][c] = "."
        if tol_row != zero_row:
            grid[tol_row][c] = "-"
    grid[zero_row][zero_col] = "o"

    single = len(runs) == 1
    for index, run in enumerate(runs):
        for point in run["points"]:
            mark = (EPOCH_MARKS[(point["epoch"] - 1) % len(EPOCH_MARKS)] if single
                    else RUN_MARKS[index % len(RUN_MARKS)])
            r, c = row(point["d_brier"]), col(point["d_policy"])
            grid[r][c] = mark if grid[r][c] in " .:-" else "*"

    lines = ["  Brier - Bezug   (oben = Wert schlechter)"]
    for r in range(height):
        value = y_max - r * (y_max - y_min) / (height - 1)
        note = ""
        if r == tol_row and tol_row != zero_row:
            note = f"  Schwelle {de(brier_tol, 4)}"
        elif r == zero_row:
            note = "  Bezug"
        lines.append(f"  {de(value, 4)} |{''.join(grid[r])}|{note}")
    lines.append("          +" + "-" * width + "+")
    left, right = de(x_min, 3), de(x_max, 3)
    axis = [" "] * width
    for offset, ch in enumerate(left):
        axis[offset] = ch
    for offset, ch in enumerate(right):
        axis[width - len(right) + offset] = ch
    if len(left) + 1 < zero_col < width - len(right) - 1:
        axis[zero_col] = "0"
    lines.append("           " + "".join(axis))
    lines.append("           Policy-Val - Bezug   (links = Policy besser)")
    lines.append(f"  Felder: links unter der Schwelle = {ZONE_TARGET}, links darueber = {ZONE_TRADE}, "
                 f"rechts = {ZONE_NO_GAIN} / {ZONE_WORSE}")
    if single:
        lines.append("  Zeichen = Epoche (1-9, dann a-z); o = Bezugspunkt")
    else:
        legend = ", ".join(f"{RUN_MARKS[i % len(RUN_MARKS)]} = {run['name']}" for i, run in enumerate(runs))
        lines.append(f"  Zeichen = Lauf ({legend}); * = mehrere auf einem Feld; o = Bezugspunkt")
    return "\n".join(lines)


def status_lines(run: dict, brier_tol: float) -> list[str]:
    lines = [f"  {run['name']} (Quelle {run['source']}, {len(run['points'])} Epochen):"]
    for point in run["points"]:
        policy_ok = "ok" if point["d_policy"] < 0 else "--"
        brier_ok = "ok" if point["d_brier"] <= brier_tol else "XX"
        lines.append(f"    Ep {point['epoch']:2d}: Policy {de(point['d_policy'], 4)} {policy_ok}   "
                     f"Brier {de(point['d_brier'], 4)} {brier_ok}   -> {point['zone']}")
    best = best_in_target(run["points"])
    if best is None:
        lines.append(f"    kein Stand im Feld {ZONE_TARGET}")
    else:
        lines.append(f"    bester Stand im Feld {ZONE_TARGET}: Ep {best['epoch']} "
                     f"(Policy {de(best['d_policy'], 4)}, Brier {de(best['d_brier'], 4)})")
    return lines


def build_report(reference_spec: str | None, run_names: list[str], brier_tol: float,
                 models_dir: str = MODELS_DIR, width: int = 60, height: int = 16) -> str:
    """Bild plus Statuszeilen. Ohne `reference_spec` ist der Bezug die Brier-beste Epoche des
    ERSTEN Laufs mit Verlauf (Eigenbezug); bei einem laufenden Training kann er noch wandern."""
    histories = [(name, *load_history(name, models_dir)) for name in run_names]
    if reference_spec:
        ref_name, _, ref_epoch_text = reference_spec.partition(":")
        ref_history, ref_source = load_history(ref_name, models_dir)
        if not ref_history:
            return f"Bezugslauf {ref_name}: kein Epochenverlauf ({ref_source})."
        reference = pick_reference(ref_history, int(ref_epoch_text) if ref_epoch_text else None)
        ref_label = f"Bezug {ref_name} Ep {reference['epoch']}"
    else:
        own = next(((name, history) for name, history, _ in histories if history), None)
        if own is None:
            return "\n".join(f"  {name}: noch kein Epochenverlauf ({source})" for name, _, source in histories)
        ref_name, reference = own[0], pick_reference(own[1], None)
        ref_label = f"Eigenbezug {ref_name} Ep {reference['epoch']} (Brier-beste Epoche bisher)"
    runs, missing = [], []
    for name, history, source in histories:
        if not history:
            missing.append(f"  {name}: noch kein Epochenverlauf ({source})")
            continue
        runs.append({"name": name, "source": source, "points": to_points(history, reference, brier_tol)})
    head = (f"{ref_label} (Policy-Val {de(reference['policy'], 4, False)}, "
            f"Brier {de(reference['brier'], 5, False)}); Grundmenge Val-Split des Trainings; "
            f"Schwelle {de(brier_tol, 4)} ist ein Richtwert")
    parts = [head]
    if runs:
        parts.append(render(runs, brier_tol, width, height))
        for run in runs:
            parts.extend(status_lines(run, brier_tol))
    parts.extend(missing)
    return "\n".join(parts)


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--reference", default=None,
                    help="Laufname oder Manifest-Pfad, optional ':<Epoche>' (Default: Brier-beste Epoche). "
                         "Ohne Angabe: Eigenbezug, die Brier-beste Epoche des ersten Laufs")
    ap.add_argument("--run", nargs="+", required=True, help="ein oder mehrere Laufnamen oder Manifest-Pfade")
    ap.add_argument("--brier-tol", type=float, default=DEFAULT_BRIER_TOL)
    ap.add_argument("--width", type=int, default=60)
    ap.add_argument("--height", type=int, default=16)
    ap.add_argument("--watch", type=float, default=0.0,
                    help="Sekunden zwischen zwei Bildern (0 = einmal zeichnen); liest dann den Zwischenstand")
    args = ap.parse_args(argv)
    while True:
        print(build_report(args.reference, args.run, args.brier_tol, width=args.width, height=args.height),
              flush=True)
        if args.watch <= 0:
            return 0
        time.sleep(args.watch)
        print(f"\n=== {time.strftime('%Y-%m-%dT%H:%M:%S')} ===", flush=True)


if __name__ == "__main__":
    sys.exit(main())
