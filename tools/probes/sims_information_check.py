# -*- coding: utf-8 -*-
"""Information oder Rauschen: bringt die doppelte Sims-Zahl einen BESSEREN Wurzelwert?
(evaluations/PREREG_entity_g2_generation_sims.md par.4d)

Zwei Lehrer-Laeufe auf DENSELBEN Stellungen (gleicher Schueler, gleiche Seeds, Lehrer mit
niedriger bzw. hoher Sims-Zahl, Rezept models/entity_g2_tessa_move_agreement.recipe.json).
Je Stellung mit Lehrer-Label und mehr als einer Aktion:

* Brier des Wurzelwerts gegen den Partieausgang aus Sicht des Ziehenden, fuer `root_q`
  (Suchwert mit Korrekturen/Kalibrierung) und `root_win_p` (reiner Blattwert der Suche),
  niedrig gegen hoch, GEPAART je Stellung; diff = Brier(niedrig) - Brier(hoch), positiv = die
  hohe Sims-Zahl sagt den Ausgang besser vorher (Information).
* |Wert(hoch) - Wert(niedrig)| (wie weit sich der Wert durch die Verdopplung bewegt) und die
  Uebereinstimmung des Lehrer-Zugs (`teacher_action`) niedrig gegen hoch.

Lesart (vor dem Lauf registriert, par.4d): bewegt sich der Wert, ohne dass der Brier besser wird,
ist die zusaetzliche Abweichung Rauschen; wird der Brier signifikant besser, ist es Information.
Runde 5 dient als Kontrolle, wenn die Spec dort fuer beide Laeufe dieselben Sims setzt.

Grundmenge: Lehrer-Records beider Laeufe zur selben Stellung (Partie-Schluessel und Index der
Drafting-Records), Ausgang bekannt; Einheit Brier je Stellung bzw. Wert in [0,1]; CI
Datei-Bootstrap (1000 Ziehungen, Seed 20261201, Block = Datei des niedrigen Laufs).

Modus `--target u` (Margin-Netze mit Blattwert E[u], PREREG_entity_search_generations.md par.6c
Nr. 4): dort ist `root_q` 0,5 + E[u] (Nutzen der Endmargin), KEINE Siegwahrscheinlichkeit
(Suchblatt liest den Ausgang `value` = 2 E[u] - 1). `root_win_p` war bis 2026-12-02 ebenfalls
0,5 + E[u]; seit der Engine-Aenderung vom 2026-12-02 liest `net_mcts.rs` `leaf_win_prob` bei
Netzen mit dem Zusatzausgang `value_p` diesen, `root_win_p` ist dann P(Sieg) und der U-Brier
von `root_win_p` die falsche Groesse (fuer neue Records gilt dort der Brier gegen den Sieg;
WIEDERVORLAGE: Auswahl je Feld noch nicht gebaut). Der
Brier gegen den Sieg ist dann die falsche Groesse; gemessen wird der U-Brier
(PREREG_entity_value_target.md par.4l): (Wert - 0,5 - u_real)^2 mit u_real = sigmoid(K M*) - 0,5,
K = config.MARGIN_UTILITY_K, M* = Endmargin aus den GEKLEMMTEN `scores` aus Sicht des
Ziehenden, Gleichstand nach `winner` auf +-1, unbekannt bei fehlendem `scores`/`winner` oder
`completed` False (dieselbe Definition wie corpus_dataset.effective_margin_of_step,
engine/py/corpus_dataset.py:442-463; hier ohne torch-Import nachgebaut, Test
tools/tests/test_sims_information_check.py). Einheit: quadratischer Nutzenfehler je Stellung.
Default `--target win` ist das bisherige Verhalten, unveraendert.

Aufruf:
  python -X utf8 -u tools/probes/sims_information_check.py --data-dir data/probe_tessa_agreement \\
      --low-version v35-b16-agree-s100-t400 --high-version v35-b16-agree-s100-t800 \\
      --out evaluations/artifacts/tessa_sims_information_400_vs_800.json
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import time
from collections import defaultdict
from pathlib import Path

import numpy as np

_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "tools"))
sys.path.insert(0, str(_ROOT / "tools" / "probes"))

from swarm_move_agreement import _canon, group_games, is_drafting, load_run  # noqa: E402

BOOTSTRAP_DRAWS = 1000
BOOTSTRAP_SEED = 20261201
VALUE_FIELDS = ("root_q", "root_win_p")
TARGETS = ("win", "u")


def outcome_of(rec: dict):
    """1 = Ziehender gewinnt, 0 = verliert, None = unbekannt/Gleichstand ohne Sieger."""
    w, p = rec.get("winner"), rec.get("player")
    if w is None or p is None or w not in (0, 1):
        return None
    return 1.0 if int(w) == int(p) else 0.0


def effective_margin(rec: dict):
    """M* in Punkten aus Sicht des Ziehenden, wie corpus_dataset.effective_margin_of_step
    (engine/py/corpus_dataset.py:442-463): geklemmte `scores`, Gleichstand -> +1, wenn
    `winner` der Ziehende ist, sonst -1. None statt NaN, wenn `scores`/`winner` fehlen oder
    `completed` False ist."""
    if "scores" not in rec or "winner" not in rec or rec.get("player") is None:
        return None
    if rec.get("completed", True) is False:
        return None
    p = int(rec["player"])
    m = float(rec["scores"][p]) - float(rec["scores"][1 - p])
    if m == 0.0:
        return 1.0 if int(rec["winner"]) == p else -1.0
    return m


def utility_k() -> float:
    from config import MARGIN_UTILITY_K
    return float(MARGIN_UTILITY_K)


def realized_utility(rec: dict, k: float):
    """u_real = 1 / (1 + exp(-k M*)) - 0,5 (PREREG_entity_value_target.md par.4l), None bei
    unbekanntem M*."""
    m = effective_margin(rec)
    if m is None:
        return None
    return 1.0 / (1.0 + float(np.exp(-k * m))) - 0.5


def target_of(rec: dict, target: str, k: float | None):
    """Ziel je Stellung: `win` = Ausgang 0/1 (outcome_of), `u` = u_real."""
    if target == "win":
        return outcome_of(rec)
    if target == "u":
        return realized_utility(rec, k)
    raise ValueError(f"target {target!r}, erlaubt {TARGETS}")


def paired_rows(games_low: dict, games_high: dict, target: str = "win",
                k: float | None = None) -> tuple[list[dict], dict]:
    """Je Stellung eine Zeile mit beiden Lehrer-Werten; prueft Zustandsgleichheit.
    `target` waehlt das Ziel `y` (siehe target_of); die Werte bleiben in [0,1]."""
    if target == "u" and k is None:
        raise ValueError("target u braucht k (MARGIN_UTILITY_K)")
    rows, skipped = [], defaultdict(int)
    if set(games_low) != set(games_high):
        raise SystemExit(f"ABBRUCH: Partiemengen verschieden ({len(games_low)} gegen {len(games_high)})")
    for key in sorted(games_low):
        dl = [r for r in games_low[key]["records"] if is_drafting(r)]
        dh = [r for r in games_high[key]["records"] if is_drafting(r)]
        if len(dl) != len(dh):
            raise SystemExit(f"ABBRUCH: Partie {key} hat {len(dl)} gegen {len(dh)} Drafting-Records")
        for a, b in zip(dl, dh):
            if json.dumps(a["state"], sort_keys=True) != json.dumps(b["state"], sort_keys=True):
                raise SystemExit(f"ABBRUCH: Partie {key}: Zustaende verschieden, Laeufe nicht gepaart")
            if a.get("label_source") != "teacher" or b.get("label_source") != "teacher":
                skipped["no_teacher_label"] += 1
                continue
            if len(a.get("valid_actions") or []) < 2:
                skipped["single_action"] += 1
                continue
            y = target_of(a, target, k)
            if y is None:
                skipped["no_outcome"] += 1
                continue
            row = {"file": games_low[key]["file"], "round": int(a["state"]["round"]), "y": y,
                   "kind": (a.get("search_sims") or {}).get("node_kind", "unknown")}
            ok = True
            for f in VALUE_FIELDS:
                if a.get(f) is None or b.get(f) is None:
                    ok = False
                    break
                row[f"{f}_low"], row[f"{f}_high"] = float(a[f]), float(b[f])
            if not ok:
                skipped["missing_value"] += 1
                continue
            ta, tb = a.get("teacher_action"), b.get("teacher_action")
            row["action_same"] = None if ta is None or tb is None else float(_canon(ta) == _canon(tb))
            rows.append(row)
    return rows, dict(skipped)


def summarize(rows: list[dict], files: list[str], target: str = "win") -> dict:
    """Je Zelle Brier niedrig/hoch und gepaarte Differenz. Bei target `u` wird der Wert vor
    dem Quadrat um 0,5 verschoben (0,5 + E[u] -> E[u]), also U-Brier; abs_move ist davon
    unberuehrt."""
    offset = 0.5 if target == "u" else 0.0
    fidx = {f: i for i, f in enumerate(files)}
    nf = len(files)
    rng = np.random.default_rng(BOOTSTRAP_SEED)
    draws = rng.integers(0, nf, size=(BOOTSTRAP_DRAWS, nf))

    def boot_mean(vals, fi):
        s = np.bincount(fi, weights=vals, minlength=nf)
        c = np.bincount(fi, minlength=nf).astype(float)
        bs, bc = s[draws].sum(1), c[draws].sum(1)
        ok = bc > 0
        b = bs[ok] / bc[ok]
        mean = float(vals.mean()) if vals.size else None
        ci = [float(np.percentile(b, 2.5)), float(np.percentile(b, 97.5))] if b.size else None
        return {"mean": mean, "ci95": ci, "sig_pos": bool(ci and ci[0] > 0), "sig_neg": bool(ci and ci[1] < 0)}

    cells = defaultdict(list)
    for r in rows:
        for c in ("all", f"R{r['round']}", f"kind:{r['kind']}"):
            cells[c].append(r)
    out = {}
    for c, rs in sorted(cells.items()):
        fi = np.array([fidx[r["file"]] for r in rs])
        y = np.array([r["y"] for r in rs])
        e = {"n": len(rs)}
        for f in VALUE_FIELDS:
            lo = np.array([r[f"{f}_low"] for r in rs])
            hi = np.array([r[f"{f}_high"] for r in rs])
            bl, bh = (lo - offset - y) ** 2, (hi - offset - y) ** 2
            mv = np.abs(hi - lo)
            e[f] = {"brier_low": float(bl.mean()), "brier_high": float(bh.mean()),
                    "diff_low_minus_high": boot_mean(bl - bh, fi),
                    "abs_move": {"mean": float(mv.mean()), "P50": float(np.percentile(mv, 50)),
                                 "P90": float(np.percentile(mv, 90)), "frac_gt_0.05": float((mv > 0.05).mean()),
                                 "frac_gt_0.10": float((mv > 0.10).mean())}}
        same = [(r["action_same"], fidx[r["file"]]) for r in rs if r["action_same"] is not None]
        if same:
            e["teacher_action_same"] = {"n": len(same), **boot_mean(np.array([s for s, _ in same]),
                                                                  np.array([i for _, i in same]))}
        out[c] = e
    return out


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--data-dir", required=True)
    ap.add_argument("--low-version", required=True)
    ap.add_argument("--high-version", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--target", choices=TARGETS, default="win",
                    help="win = Brier gegen den Sieg (Bestand); u = U-Brier gegen u_real fuer "
                         "Margin-Netze mit Blattwert E[u]")
    a = ap.parse_args(argv)
    k = utility_k() if a.target == "u" else None
    t0, c0 = time.monotonic(), time.process_time()
    low = load_run(a.data_dir, a.low_version)
    high = load_run(a.data_dir, a.high_version)
    if not low or not high:
        raise SystemExit("ABBRUCH: ein Lauf ohne Dateien")
    gl, gh = group_games(low), group_games(high)
    rows, skipped = paired_rows(gl, gh, target=a.target, k=k)
    files = sorted({g["file"] for g in gl.values()})
    res = summarize(rows, files, target=a.target)
    for c in ("all", "R1", "R2", "R3", "R4", "R5"):
        if c in res:
            e = res[c]
            d = e["root_win_p"]["diff_low_minus_high"]
            dq = e["root_q"]["diff_low_minus_high"]
            print(f"  {c}: n {e['n']:6d} | {'U-' if a.target == 'u' else ''}Brier root_win_p niedrig {e['root_win_p']['brier_low']:.5f} hoch "
                  f"{e['root_win_p']['brier_high']:.5f} diff {d['mean']:+.5f} {d['ci95']} | root_q diff "
                  f"{dq['mean']:+.5f} {dq['ci95']} | Wert bewegt >0,05 {e['root_win_p']['abs_move']['frac_gt_0.05']:.3f}"
                  f" | gleicher Lehrerzug {e.get('teacher_action_same', {}).get('mean')}", flush=True)
    from runtime_block import laufzeit_block
    if a.target == "u":
        base_set = ("Lehrer-Records beider Laeufe zur selben Stellung (Zustand gleich geprueft), mehr als "
                 "eine Aktion, M* bekannt (scores und winner vorhanden, completed nicht False)")
        einheit = (f"U-Brier je Stellung: (Wert - 0,5 - u_real)^2, u_real = sigmoid({k} M*) - 0,5 aus Sicht "
                   "des Ziehenden, Wertebereich von u (-0,5; 0,5); abs_move = |Wert hoch - Wert niedrig| "
                   "in Einheiten von 0,5 + E[u]; teacher_action_same = Anteil gleicher Lehrer-Zuege")
    else:
        base_set = ("Lehrer-Records beider Laeufe zur selben Stellung (Zustand gleich geprueft), mehr als "
                 "eine Aktion, Ausgang bekannt (winner 0/1)")
        einheit = ("Brier je Stellung (Wert in [0,1] gegen Ausgang 0/1 aus Sicht des Ziehenden); abs_move = "
                   "|Wert hoch - Wert niedrig|; teacher_action_same = Anteil gleicher Lehrer-Zuege")
    out = {"tool": "tools/probes/sims_information_check.py", "prereg": "PREREG_entity_g2_generation_sims.md par.4d",
           "low_version": a.low_version, "high_version": a.high_version, "target": a.target,
           "margin_utility_k": k,
           "n": {"rows": len(rows), "games": len(gl), "files": len(files), "skipped": skipped},
           "grundmenge": base_set,
           "einheit": einheit,
           "definitions": {"diff_low_minus_high": "Brier(niedrig) - Brier(hoch), positiv = hohe Sims-Zahl besser; "
                                                  "CI Datei-Bootstrap 1000 Ziehungen Seed 20261201",
                           "root_q": "Suchwert mit Korrekturen und Kalibrierung (Record-Feld, [0,1])",
                           "root_win_p": ("reiner Blattwert-Mittelwert der Suche ohne Korrekturen ([0,1]); "
                                          "ab Engine-Aenderung 2026-12-02 bei Netzen mit Ausgang "
                                          "value_p = P(Sieg), sonst (value+1)/2")},
           "results": res,
           "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=1, n_games=len(gl))}
    Path(a.out).parent.mkdir(parents=True, exist_ok=True)
    Path(a.out).write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"-> {a.out}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
