# -*- coding: utf-8 -*-
"""tools/probes/net_search_divergence.py -- wie oft und wie weit weicht die Suche vom rohen
Netz ab, am selben Entscheid, je Sims-Stufe (Klasse), je Runde 1-5 und je Knotenart.

Vorregistriert: `evaluations/PREREG_entity_search_generations.md` par.6b, Absatz
"Haeufigkeit grosser Unterschiede". Zweck (Nutzer): abschaetzen, ob die Sims-Zahl gross
genug ist. Lesart dort: wo grosse Unterschiede haeufig sind, traegt die Suche Information,
die das Netz nicht hat; wo sie selten sind, kopiert die Suche das Netz.

MESSGROESSEN (je Entscheid, Definitionen stehen zusaetzlich im Artefakt):
  (a) Wert: |P_Wurzel - P_Netz|. P_Wurzel = Record-Feld `root_q` ([0,1], Sicht des
      Ziehenden, MIT Zustands-Korrekturen und Kalibrierung der Suche); zweite Lesart mit
      `root_win_p` (gleiche Suche, Blattwert OHNE Korrekturen, net_mcts.rs `leaf_win_prob`,
      Besuchsmittel `win_p_sum / visits`). ACHTUNG Quelle von `root_win_p` je Wheel: bis
      2026-12-02 (value + 1) / 2 bei JEDEM Netz; ab der Engine-Aenderung vom 2026-12-02 bei
      Netzen mit dem Margin-Zusatzausgang `value_p` dieser Ausgang = P(Sieg), sonst
      unveraendert (value + 1) / 2. Beim E[u]-Erzeuger sind P_Netz (0,5 + E[u]) und
      `root_win_p` (P(Sieg)) aus dem neuen Wheel also VERSCHIEDENE Groessen; der Vergleich
      |root_win_p - P_Netz| und der U-Brier von `root_win_p` gelten nur fuer Records aus dem
      alten Wheel (WIEDERVORLAGE: Lesart fuer neue Records offen). P_Netz = (value + 1) / 2
      des rohen Netzes auf demselben Zustand
      (WDL: value = 2 softmax(wdl)[1] - 1, neural_net.py:2106-2109, also P(Sieg);
      Margin-Kopf: value = 2 (0,5 + E[u]) - 1, also der Suchwert, KEINE P(Sieg)).
      Anteile > 0,05 / > 0,10 / > 0,20, dazu P50/P90/P99.
  (b) Zugwahl: Anteil der Entscheide, bei denen der Zug der Suche nicht der
      Prior-Favorit ist. Der GESPIELTE Zug steht nicht im Record; ERSATZGROESSE ist
      argmax(Record-`policy`) gegen argmax(Prior). Traegt ein Record das additive Feld
      `played_action` (geplanter Knopf MOSAIC_RECORD_PLAYED_ACTION), wird zusaetzlich
      der gespielte Zug gegen den Prior-Favoriten gezaehlt (eigene Groesse, eigenes n).
  (c) Policy: KL(Suchpolicy || Prior) in nats, P50/P90/P99. Suchpolicy = Record-`policy`
      (verbesserte Zielverteilung aus completed Q, net_mcts.rs:9849
      `root_completed_q_policy`, NICHT die Besuche), je Aktions-ID summiert und auf die
      legalen IDs normiert. Prior = Softmax der Netz-Logits ueber die legalen IDs (wie
      die Suche: maskierte Softmax ueber die eindeutigen legalen IDs, net_mcts.rs:3686-3707),
      geglaettet: q' = (q + eps) / (1 + eps K), K = Zahl legaler IDs, eps = --kl-eps.

GRUNDMENGE: Records mit echter Suche (`root_q` vorhanden) UND mehr als einer legalen
Aktions-ID (Maske des Val-Caches). Einheit: Anteil bzw. Wert je Entscheid. n je Zelle.

MARGIN-NETZE (PREREG_entity_search_generations.md par.6c Nr. 4): der .pth-Checkpoint traegt
den Auslese-Puffer `margin_leaf_mode` aus dem Training (lam03-Rezept: "p",
models/entity_margin_lamvar.recipe.json); `value` ist dann 2 P(Sieg) - 1, waehrend die Suche
mit dem E[u]-Export (`export_onnx.py --margin-leaf-mode eu`) 0,5 + E[u] in `root_q` und
`root_win_p` schreibt (bis 2026-12-02 las `leaf_win_prob` dafuer `value`; seit der Engine-
Aenderung vom 2026-12-02 traegt `root_win_p` bei Netzen mit Ausgang `value_p` P(Sieg), siehe
Kopf (a)). Ohne Umstellung waeren P_net und
P_Wurzel verschiedene Groessen. `--margin-leaf-mode eu` stellt den Puffer nach dem Laden um
(dieselbe Operation wie export_onnx.py `_apply_margin_leaf_mode`, nur Auslesung); Default
`keep` = Bestand. `--u-brier` (verlangt Blattwert eu) rechnet zusaetzlich je Zelle den
U-Brier (PREREG_entity_value_target.md par.4l) von Netz, `root_win_p` und `root_q` gegen
u_real = sigmoid(K M*) - 0,5 (M* wie corpus_dataset.effective_margin_of_step, Baustein
sims_information_check.realized_utility) und die gepaarten Differenzen Netz minus Suche
(positiv = Suche besser), CI Datei-Bootstrap. Das ist die par.6b-Frage "liegt die Suche beim
Wert vor dem Netz" auf der Skala des Margin-Netzes; der Block `root_q_compare` von
tools/checkpoint_val_eval.py misst dagegen den Brier gegen den Sieg.

DATENWEG (Zeilengleichheit Record <-> Netzauswertung):
  * Zustaende, Masken, Runden kommen aus dem Val-Cache, genau wie in
    `tools/checkpoint_val_eval.py` (gleiche Umgebung aus dem Train-Manifest, gleicher
    Fenster-Schluessel, Datei-Zuordnung `file_row_ranges`). Jeder Record ergibt genau eine
    Cache-Zeile (Bauschleife corpus_dataset.py:1621ff, Append je Record ohne Auslassung).
  * Die Record-Felder (`root_q`, `root_win_p`, `policy`, `search_sims`, `played_action`)
    liest das Werkzeug direkt aus der .pkl (`corpus_io.load_records`); Zeile = Dateistart
    + Record-Index.
  * Abnahme je Zeile, sonst Abbruch: Cache-`root_q_mask` == (Record hat `root_q`),
    |Cache-`root_q` - (2 root_q - 1)| <= 1e-5 (Cache-Bau corpus_dataset.py:1633-1639),
    Cache-`rounds` == Record-`state.round` (corpus_dataset.py:2119). Zusaetzlich berichtet:
    Abweichung Record-policy gegen Cache-Policy-Ziel (Toleranz 2e-3 wegen Speicherform).

POLICY-BREITE 414 GEGEN 415: ID 414 = `dome_stack_stop` ("aufhoeren zu ziehen", K2;
features.rs:2144 DOME_STACK_STOP_ACTION_ID, config.py:77-79 NUM_ACTIONS 415,
neural_net.py:1088-1090). Ein 414er-Netz hat dafuer keinen Ausgang; die Suche gibt ihm ein
VIRTUELLES Logit = logsumexp ueber die nach dem Aufhoeren legalen Wahl-IDs
(net_mcts.rs:103-142 `policy_logit_for_id`/`virtual_stop_logit`). Diese Liste haengt an
`generate_draw_stack_moves` (game.rs:513ff, mit Rotationsfilter) und ist hier nicht
nachgebaut. Behandlung per --narrow-stop:
  * `exclude` (Default): Entscheide, bei denen eine legale ID keinen Netz-Ausgang hat,
    fallen aus (b) und (c) heraus (in (a) bleiben sie); gezaehlt als
    `n_prior_undefined`.
  * `zero`: Prior 0 fuer die fehlende ID (Logit -inf), Softmax ueber den Rest; KL dann
    nur dank Glaettung endlich und an diesen Knoten nach oben verzerrt.

Aufruf Tessa-Vorstufe (PREREG_entity_g2_generation_sims.md par.4b), exklusiv wie jede netzgestuetzte
Sonde:
    python -X utf8 -u tools/probes/net_search_divergence.py \\
        --data-dir data/probe_tessa_sims --val-list data/probe_tessa_sims/val_all.txt \\
        --classes simsprobe-s100 simsprobe-s200 simsprobe-s400 \\
        --class-prefix selfplay_v35-b16- \\
        --checkpoint models/alphazero_v35-b16_brierbest.pth \\
        --train-manifest models/manifest_train_v35-b16_20261009_041044.json \\
        --out evaluations/artifacts/tessa_sims_probe_divergence.json
"""
from __future__ import annotations

import argparse
import fnmatch
import glob
import json
import os
import sys
import time
from datetime import datetime
from pathlib import Path

import numpy as np

_ROOT = Path(__file__).resolve().parent.parent.parent
for _p in (_ROOT, _ROOT / "engine" / "py", _ROOT / "tools"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

PREREG = "PREREG_entity_search_generations.md par.6b (Haeufigkeit grosser Unterschiede)"
BOOTSTRAP_SEED_DEFAULT = 20261201
BOOTSTRAP_DRAWS_DEFAULT = 1000
VALUE_THRESHOLDS = (0.05, 0.10, 0.20)
QUANTILES = (0.50, 0.90, 0.99)
KL_EPS_DEFAULT = 1e-6
ROOT_Q_CACHE_TOL = 1e-5
POLICY_CACHE_TOL = 2e-3
# Aktions-ID "aufhoeren zu ziehen" (features.rs:2144, neural_net.py:1088-1090)
STOP_ACTION_ID = 414
NODE_KINDS = ("main", "rotation", "moon_order", "stack_sub", "slot_only")
ROUND_KEYS = ("R1", "R2", "R3", "R4", "R5")


# ---------------------------------------------------------------------------
# Reine Bausteine (ohne torch/Projekt-Importe, Unit-Tests)
# ---------------------------------------------------------------------------

def node_kind_from_valid_actions(valid_actions) -> str:
    """Python-Spiegel von `net_mcts.rs::node_kind_of` (net_mcts.rs:8747) ueber die
    `type`-Felder der legalen Aktionen. Nur Rueckfall fuer Records ohne `search_sims`."""
    types = [a.get("type") for a in (valid_actions or []) if isinstance(a, dict)]
    if not types:
        return "unknown"

    def only(*allowed):
        return all(t in allowed for t in types)
    if only("choose_dome_rotation"):
        return "rotation"
    if only("choose_moon_top"):
        return "moon_order"
    if (only("dome_stack_peek", "dome_stack_stop") or only("choose_draw_stack_slot")
            or only("choose_return_first")):
        return "stack_sub"
    if only("choose_dome_slot"):
        return "slot_only"
    return "main"


def search_policy_vector(policy_entries, id_of, width: int) -> np.ndarray:
    """Record-`policy` -> Vektor je Aktions-ID (Masse gleicher IDs summiert, wie der
    Cache-Bau corpus_dataset.py:1932-1936), NICHT normiert."""
    v = np.zeros(width, dtype=np.float64)
    for pe in policy_entries or []:
        v[id_of(pe["action"])] += float(pe["prob"])
    return v


def masked_softmax(logits: np.ndarray, legal: np.ndarray) -> np.ndarray:
    """Softmax ueber die Positionen `legal` (bool) mit endlichem Logit; Rest 0.
    float64. Alle legalen Logits -inf -> Nullvektor."""
    out = np.zeros(logits.shape[0], dtype=np.float64)
    x = logits.astype(np.float64)
    ok = legal & np.isfinite(x)
    if not ok.any():
        return out
    m = x[ok].max()
    e = np.exp(x[ok] - m)
    out[ok] = e / e.sum()
    return out


def prior_from_logits(logits: np.ndarray, legal: np.ndarray, narrow_stop: str):
    """Prior ueber die legalen IDs aus Netz-Logits der Breite W <= len(legal).

    Rueckgabe (prior | None, missing_ids). Legale IDs >= W haben keinen Netz-Ausgang
    (414er-Netz: nur ID 414). `exclude`: Prior undefiniert (None); `zero`: Logit -inf."""
    width = legal.shape[0]
    w = logits.shape[0]
    missing = [int(i) for i in np.nonzero(legal)[0] if i >= w]
    if missing and narrow_stop == "exclude":
        return None, missing
    full = np.full(width, -np.inf, dtype=np.float64)
    full[:min(w, width)] = logits[:width].astype(np.float64)
    return masked_softmax(full, legal), missing


def kl_search_prior(p: np.ndarray, q: np.ndarray, legal: np.ndarray, eps: float) -> float:
    """KL(p || q') in nats ueber die legalen IDs, q' = (q + eps) / (1 + eps K).
    p ist auf die legalen IDs normiert (Summe 1), q ebenso (Summe 1 oder 0)."""
    k = int(legal.sum())
    pl = p[legal]
    ql = (q[legal] + eps) / (q[legal].sum() + eps * k)
    nz = pl > 0
    return float(np.sum(pl[nz] * np.log(pl[nz] / ql[nz])))


def argmax_set(v: np.ndarray, legal: np.ndarray, rel_tol: float = 1e-9) -> set:
    """IDs, deren Wert innerhalb rel_tol (relativ zum Maximum) am Maximum liegt."""
    idx = np.nonzero(legal)[0]
    if idx.size == 0:
        return set()
    m = v[idx].max()
    return {int(i) for i in idx if v[i] >= m - rel_tol * max(abs(m), 1e-300)}


def compute_decision(rec: dict, legal: np.ndarray, logits: np.ndarray, p_net: float,
                     round_no: int, file_idx: int, id_of, narrow_stop: str,
                     kl_eps: float, u_real: float | None = None) -> tuple[dict | None, str]:
    """Kennzahlen eines Entscheids. Rueckgabe (zeile | None, grund).

    grund: "ok", "no_search" (kein root_q), "single_option" (<= 1 legale ID).
    `u_real` (nur mit --u-brier): realisierter Nutzen, landet unveraendert in der Zeile."""
    rq = rec.get("root_q")
    if rq is None:
        return None, "no_search"
    n_legal = int(legal.sum())
    if n_legal <= 1:
        return None, "single_option"
    width = legal.shape[0]
    p_raw = search_policy_vector(rec.get("policy"), id_of, width)
    mass_total = float(p_raw.sum())
    mass_outside = float(p_raw[~legal].sum())
    p = np.where(legal, p_raw, 0.0)
    s = p.sum()
    if s > 0:
        p = p / s
    q, missing = prior_from_logits(logits, legal, narrow_stop)
    ss = rec.get("search_sims")
    if isinstance(ss, dict) and ss.get("node_kind"):
        kind, kind_src = str(ss["node_kind"]), "search_sims"
    else:
        kind, kind_src = node_kind_from_valid_actions(rec.get("valid_actions")), "derived"
    derived_kind = node_kind_from_valid_actions(rec.get("valid_actions"))
    row = {
        "file_idx": file_idx, "round": int(round_no), "kind": kind, "kind_src": kind_src,
        "kind_derived_agrees": derived_kind == kind,
        "n_legal": n_legal,
        "p_net": float(p_net), "root_q": float(rq),
        "abs_dq": abs(float(rq) - float(p_net)),
        "signed_dq": float(rq) - float(p_net),
        "root_win_p": None, "abs_dw": None,
        "policy_mass_outside_mask": mass_outside / mass_total if mass_total > 0 else 0.0,
        "prior_defined": q is not None, "missing_ids": missing,
        "mismatch_argmax": None, "kl": None, "mismatch_played": None,
        "budget": ss.get("budget") if isinstance(ss, dict) else None,
        "u_real": None if u_real is None else float(u_real),
    }
    wp = rec.get("root_win_p")
    if wp is not None:
        row["root_win_p"] = float(wp)
        row["abs_dw"] = abs(float(wp) - float(p_net))
    if q is not None and q.sum() > 0 and s > 0:
        s_set = argmax_set(p, legal)
        q_set = argmax_set(q, legal)
        row["mismatch_argmax"] = not (s_set & q_set)
        row["kl"] = kl_search_prior(p, q, legal, kl_eps)
        pa = rec.get("played_action")
        if pa is not None:
            pid = int(pa) if isinstance(pa, (int, np.integer)) else id_of(pa)
            row["mismatch_played"] = pid not in q_set
    return row, "ok"


def quantiles(x) -> dict:
    x = np.asarray([v for v in x if v is not None], dtype=np.float64)
    if x.size == 0:
        return {f"P{int(round(qq * 100))}": None for qq in QUANTILES}
    return {f"P{int(round(qq * 100))}": float(np.quantile(x, qq)) for qq in QUANTILES}


def bootstrap_fraction(k_per_file: np.ndarray, n_per_file: np.ndarray,
                       draws: np.ndarray) -> dict:
    """Datei-Block-Bootstrap eines Anteils: je Ziehung Summe k / Summe n ueber die
    gezogenen Dateien (draws: B x F Indizes). Ziehungen mit n = 0 entfallen."""
    k = k_per_file[draws].sum(axis=1).astype(np.float64)
    n = n_per_file[draws].sum(axis=1).astype(np.float64)
    ok = n > 0
    if not ok.any():
        return {"ci95": None, "n_draws_valid": 0}
    fr = k[ok] / n[ok]
    return {"ci95": [float(np.percentile(fr, 2.5)), float(np.percentile(fr, 97.5))],
            "n_draws_valid": int(ok.sum())}


def fraction_with_ci(rows: list, flag, n_files: int, draws: np.ndarray) -> dict:
    """Anteil `flag(row) is True` unter den Zeilen mit `flag(row) is not None`."""
    k_f = np.zeros(n_files, dtype=np.int64)
    n_f = np.zeros(n_files, dtype=np.int64)
    for r in rows:
        v = flag(r)
        if v is None:
            continue
        n_f[r["file_idx"]] += 1
        k_f[r["file_idx"]] += int(bool(v))
    n = int(n_f.sum())
    out = {"n": n, "k": int(k_f.sum()), "frac": (float(k_f.sum()) / n) if n else None}
    out.update(bootstrap_fraction(k_f, n_f, draws) if n else {"ci95": None, "n_draws_valid": 0})
    return out


def bootstrap_mean(vals: np.ndarray, file_idx: np.ndarray, n_files: int,
                   draws: np.ndarray) -> dict:
    """Mittelwert mit Datei-Block-Bootstrap (je Ziehung Summe/Anzahl ueber die gezogenen
    Dateien), CI 2,5/97,5-Perzentil."""
    s = np.bincount(file_idx, weights=vals, minlength=n_files)
    c = np.bincount(file_idx, minlength=n_files).astype(np.float64)
    bs, bc = s[draws].sum(axis=1), c[draws].sum(axis=1)
    ok = bc > 0
    b = bs[ok] / bc[ok]
    ci = [float(np.percentile(b, 2.5)), float(np.percentile(b, 97.5))] if b.size else None
    return {"mean": float(vals.mean()) if vals.size else None, "ci95": ci,
            "sig_pos": bool(ci and ci[0] > 0), "sig_neg": bool(ci and ci[1] < 0)}


def u_brier_stats(rows: list, n_files: int, draws: np.ndarray) -> dict:
    """U-Brier (Wert - 0,5 - u_real)^2 fuer Netz, root_win_p und root_q auf denselben
    Zeilen (u_real und root_win_p vorhanden), dazu Netz minus Suche gepaart.
    Positiv = die Suche sagt den realisierten Nutzen besser vorher."""
    rs = [r for r in rows if r.get("u_real") is not None and r.get("root_win_p") is not None]
    if not rs:
        return {"n": 0}
    u = np.array([r["u_real"] for r in rs], dtype=np.float64)
    fi = np.array([r["file_idx"] for r in rs], dtype=np.int64)
    sq = {f: (np.array([r[f] for r in rs], dtype=np.float64) - 0.5 - u) ** 2
          for f in ("p_net", "root_win_p", "root_q")}
    return {"n": len(rs),
            "u_brier_net": float(sq["p_net"].mean()),
            "u_brier_root_win_p": float(sq["root_win_p"].mean()),
            "u_brier_root_q": float(sq["root_q"].mean()),
            "u_brier_const": float(np.mean((u - u.mean()) ** 2)),
            "diff_net_minus_root_win_p": bootstrap_mean(sq["p_net"] - sq["root_win_p"], fi, n_files, draws),
            "diff_net_minus_root_q": bootstrap_mean(sq["p_net"] - sq["root_q"], fi, n_files, draws)}


def cell_stats(rows: list, n_files: int, draws: np.ndarray, n_games: int) -> dict:
    """Alle Kennzahlen einer Zelle (Liste von Entscheid-Zeilen einer Klasse)."""
    n = len(rows)
    if n == 0:
        return {"n": 0}
    out = {"n": n, "n_files": len({r["file_idx"] for r in rows})}
    value = {}
    for field, label in (("abs_dq", "root_q"), ("abs_dw", "root_win_p")):
        vals = [r[field] for r in rows if r[field] is not None]
        blk = {"n": len(vals), "quantiles_abs": quantiles(vals)}
        if field == "abs_dq":
            blk["mean_signed_root_minus_net"] = float(np.mean([r["signed_dq"] for r in rows]))
        for t in VALUE_THRESHOLDS:
            fr = fraction_with_ci(rows, lambda r, f=field, t=t: None if r[f] is None else r[f] > t,
                                  n_files, draws)
            # Einheit "Entscheide je Partie und Seite" (par.6b): k / (Partien x 2)
            fr["per_game_side"] = fr["k"] / (2.0 * n_games) if n_games else None
            blk[f"gt_{t:.2f}"] = fr
        value[label] = blk
    out["value"] = value
    out["move_mismatch_policy_argmax"] = fraction_with_ci(
        rows, lambda r: r["mismatch_argmax"], n_files, draws)
    out["move_mismatch_played"] = fraction_with_ci(
        rows, lambda r: r["mismatch_played"], n_files, draws)
    kls = [r["kl"] for r in rows if r["kl"] is not None]
    out["kl_search_prior"] = {"n": len(kls), "quantiles": quantiles(kls),
                              "mean": float(np.mean(kls)) if kls else None}
    out["n_prior_undefined"] = sum(1 for r in rows if not r["prior_defined"])
    out["n_missing_net_output_ids"] = sum(1 for r in rows if r["missing_ids"])
    out["mean_n_legal"] = float(np.mean([r["n_legal"] for r in rows]))
    if any(r.get("u_real") is not None for r in rows):
        out["u_brier"] = u_brier_stats(rows, n_files, draws)
    return out


def aggregate_class(rows: list, n_files: int, draws: np.ndarray, n_games: int) -> dict:
    """Klasse -> {Runde | all} -> {Knotenart | all} -> Kennzahlen."""
    kinds = sorted({r["kind"] for r in rows}, key=lambda k: (k not in NODE_KINDS, k))
    out = {}
    for rk in ROUND_KEYS + ("all",):
        rr = rows if rk == "all" else [r for r in rows if r["round"] == int(rk[1:])]
        sub = {"all": cell_stats(rr, n_files, draws, n_games)}
        for k in kinds:
            sub[k] = cell_stats([r for r in rr if r["kind"] == k], n_files, draws, n_games)
        out[rk] = sub
    return out


# ---------------------------------------------------------------------------
# Hauptlauf
# ---------------------------------------------------------------------------

def _rel(p) -> str:
    try:
        return Path(p).resolve().relative_to(_ROOT).as_posix()
    except ValueError:
        return Path(p).name


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--checkpoint", required=True, help=".pth des rohen Netzes")
    ap.add_argument("--train-manifest", required=True,
                    help="Trainings-Manifest: MOSAIC_*-Umgebung und Rezept des Val-Caches "
                         "(wie tools/checkpoint_val_eval.py)")
    ap.add_argument("--data-dir", default=None,
                    help="setzt MOSAIC_DATA_DIR (relativ zur Projektwurzel), z.B. "
                         "data/probe_tessa_sims")
    ap.add_argument("--val-list", default=None, help="Dateiliste (Basenames)")
    ap.add_argument("--files", nargs="*", default=[],
                    help="Glob-Muster (Basenames) in DATA_DIR, zusaetzlich zur --val-list")
    ap.add_argument("--classes", nargs="+", required=True)
    ap.add_argument("--class-prefix", default="",
                    help="Datei gehoert zur Klasse k, wenn ihr Basename mit <prefix><k>_ beginnt")
    ap.add_argument("--out", required=True)
    ap.add_argument("--narrow-stop", choices=["exclude", "zero"], default="exclude")
    ap.add_argument("--kl-eps", type=float, default=KL_EPS_DEFAULT)
    ap.add_argument("--batch-size", type=int, default=2048)
    ap.add_argument("--device", default=None, choices=["cuda", "cpu"])
    ap.add_argument("--threads", type=int, default=None, help="torch.set_num_threads")
    ap.add_argument("--bootstrap-draws", type=int, default=BOOTSTRAP_DRAWS_DEFAULT)
    ap.add_argument("--bootstrap-seed", type=int, default=BOOTSTRAP_SEED_DEFAULT)
    ap.add_argument("--allow-build", action="store_true",
                    help="fehlenden Val-Cache bauen lassen (Default: Abbruch)")
    ap.add_argument("--margin-leaf-mode", choices=["keep", "p", "eu"], default="keep",
                    help="Margin-Netz: Auslese-Puffer margin_leaf_mode nach dem Laden setzen "
                         "(eu = Skala der Suche mit E[u]-Export); keep = Bestand")
    ap.add_argument("--u-brier", action="store_true",
                    help="zusaetzlich U-Brier Netz gegen Suche je Zelle (verlangt Blattwert eu)")
    args = ap.parse_args(argv)
    args.margin_fields = False  # fuer checkpoint_val_eval.resolve_env_and_recipe

    t_wall0, t_cpu0 = time.monotonic(), time.process_time()
    print(f"== net_search_divergence ({PREREG}) Start {datetime.now():%Y-%m-%d %H:%M:%S}",
          flush=True)
    os.chdir(_ROOT)
    if args.data_dir:
        have = os.environ.get("MOSAIC_DATA_DIR")
        if have is not None and have != args.data_dir:
            raise SystemExit(f"ABBRUCH: MOSAIC_DATA_DIR={have!r} widerspricht --data-dir "
                             f"{args.data_dir!r}")
        os.environ["MOSAIC_DATA_DIR"] = args.data_dir

    # 1. Umgebung VOR jedem Projekt-Import (gleiche Regel wie checkpoint_val_eval)
    import checkpoint_val_eval as cve
    env_report, recipe, recipe_source, _manifest = cve.resolve_env_and_recipe(args)
    data_encoder = "2d" if recipe["encoder"] == "entity" else recipe["encoder"]

    import torch
    from config import DATA_DIR, NUM_ACTIONS
    import corpus_dataset
    from corpus_io import load_records
    from neural_net import (action_to_id, build_model_from_checkpoint, named_outputs,
                            unpack_masks_batch, unpack_planes_batch)
    from runtime_block import laufzeit_block  # konvention-ok: Artefakt-Feldname aus CLAUDE.md

    if args.threads:
        torch.set_num_threads(args.threads)
    device = torch.device(args.device or ("cuda" if torch.cuda.is_available() else "cpu"))
    print(f"   Geraet {device.type}, torch-Threads {torch.get_num_threads()}, "
          f"DATA_DIR {_rel(DATA_DIR)}", flush=True)

    # 2. Dateien
    have_files = {os.path.basename(f): f for f in glob.glob(str(DATA_DIR / "*.pkl"))}
    wanted = list(cve.read_list(args.val_list)) if args.val_list else []
    for pat in args.files:
        wanted += [n for n in sorted(have_files) if fnmatch.fnmatch(n, pat)]
    wanted = sorted(set(wanted))
    missing = [n for n in wanted if n not in have_files]
    if missing or not wanted:
        raise SystemExit(f"ABBRUCH: {len(missing)} Dateien fehlen in DATA_DIR (z.B. "
                         f"{missing[:3]}) oder Liste leer")
    val_files = sorted(have_files[n] for n in wanted)
    class_of = {}
    for k in args.classes:
        pre = f"{args.class_prefix}{k}_"
        for f in val_files:
            b = os.path.basename(f)
            if b.startswith(pre):
                if b in class_of:
                    raise SystemExit(f"ABBRUCH: {b} faellt in zwei Klassen")
                class_of[b] = k
    files_of = {k: [os.path.basename(f) for f in val_files
                    if class_of.get(os.path.basename(f)) == k] for k in args.classes}
    print(f"   {len(val_files)} Dateien; je Klasse { {k: len(v) for k, v in files_of.items()} }; "
          f"ohne Klasse {len(val_files) - len(class_of)}", flush=True)

    # 3. Val-Cache wie checkpoint_val_eval (gleicher Schluessel, gleiche Zeilen)
    wk = corpus_dataset.window_cache_key(
        str(DATA_DIR), val_files, value_target_variant=recipe["value_target_variant"],
        encoder=data_encoder, conjunction_head=bool(recipe.get("conjunction_head", False)),
        moon_target_source=recipe["moon_target_source"])
    if len(wk.files) != len(val_files):
        raise SystemExit("ABBRUCH: MOSAIC_DATA_EXCLUDE nimmt Dateien der Liste heraus.")
    cache_path = DATA_DIR / f".cache_{wk.key}.h5"
    if not cache_path.exists() and not args.allow_build:
        raise SystemExit(f"ABBRUCH: Val-Cache {_rel(cache_path)} fehlt (Schluessel {wk.key}); "
                         f"Neubau nur mit --allow-build.")
    t_data0 = time.monotonic()
    ds = corpus_dataset.MosaicDataset(str(DATA_DIR), files=val_files,
                                      value_target_variant=recipe["value_target_variant"],
                                      encoder=data_encoder,
                                      conjunction_head=bool(recipe.get("conjunction_head", False)),
                                      moon_target_source=recipe["moon_target_source"])
    ranges, align_report = cve.file_row_ranges(val_files, ds, {**recipe, "encoder": data_encoder},
                                               DATA_DIR)
    print(f"   Val-Cache {_rel(cache_path)}: {len(ds):,} Zeilen, "
          f"{time.monotonic() - t_data0:.1f} s", flush=True)

    # 4. Netz
    ckpt = torch.load(str(args.checkpoint), map_location=device)
    model, enc = build_model_from_checkpoint(ckpt)
    if enc != data_encoder:
        raise SystemExit(f"ABBRUCH: Netz-Encoder {enc!r} != Datenpfad {data_encoder!r}")
    leaf_mode_effective = None
    if hasattr(model, "margin_leaf_mode"):
        from neural_net import MARGIN_LEAF_MODES
        if args.margin_leaf_mode != "keep":
            model.margin_leaf_mode.fill_(MARGIN_LEAF_MODES.index(args.margin_leaf_mode))
        leaf_mode_effective = MARGIN_LEAF_MODES[int(model.margin_leaf_mode)]
        print(f"   Margin-Netz, Blattwert {leaf_mode_effective!r} (--margin-leaf-mode "
              f"{args.margin_leaf_mode})", flush=True)
    elif args.margin_leaf_mode != "keep":
        raise SystemExit("ABBRUCH: --margin-leaf-mode ohne Margin-Kopf im Checkpoint")
    u_k = None
    if args.u_brier:
        if leaf_mode_effective != "eu":
            raise SystemExit("ABBRUCH: --u-brier verlangt ein Margin-Netz mit Blattwert eu "
                             "(--margin-leaf-mode eu)")
        sys.path.insert(0, str(_ROOT / "tools" / "probes"))
        from sims_information_check import realized_utility, utility_k
        u_k = utility_k()
    model.to(device)
    model.eval()
    value_variant = getattr(model, "value_head_variant", None)
    policy_width = None

    # 5. Datei fuer Datei
    rows_by_class = {k: [] for k in args.classes}
    games_by_class = {k: set() for k in args.classes}
    file_index = {k: {n: i for i, n in enumerate(v)} for k, v in files_of.items()}
    counts = {"records": 0, "no_search": 0, "single_option": 0, "ok": 0}
    checks = {"root_q_mask_mismatch": 0, "root_q_value_max_abs": 0.0, "round_mismatch": 0,
              "policy_vs_cache_max_abs": 0.0, "policy_vs_cache_over_tol": 0,
              "policy_mass_outside_mask_max": 0.0, "kind_derived_disagree": 0,
              "missing_net_output_ids": {}}
    t_loop0 = time.monotonic()
    with torch.no_grad():
        for j, (name, start, stop) in enumerate(ranges):
            cls = class_of.get(name)
            if cls is None:
                continue
            recs = load_records(str(DATA_DIR / name))
            if len(recs) != stop - start:
                raise SystemExit(f"ABBRUCH: {name}: {len(recs)} Records, Cache-Bereich "
                                 f"{stop - start} Zeilen")
            counts["records"] += len(recs)
            for r in recs:
                if r.get("game_id"):
                    games_by_class[cls].add(r["game_id"])
            # Abnahme auf ALLEN Zeilen der Datei: root_q-Praesenz und Runde
            idx_all = torch.arange(start, stop, dtype=torch.long)
            c_rqm = ds.root_q_mask[idx_all].numpy() > 0
            c_rq = ds.root_q[idx_all].numpy().astype(np.float64)
            c_rd = ds.rounds[idx_all].numpy().astype(np.int64)
            sel = []
            for i, r in enumerate(recs):
                has = r.get("root_q") is not None
                if has != bool(c_rqm[i]):
                    checks["root_q_mask_mismatch"] += 1
                if has:
                    checks["root_q_value_max_abs"] = max(
                        checks["root_q_value_max_abs"], abs(c_rq[i] - (2.0 * float(r["root_q"]) - 1.0)))
                    sel.append(i)
                if int(r["state"].get("round", 0)) != int(c_rd[i]):
                    checks["round_mismatch"] += 1
            if (checks["root_q_mask_mismatch"] or checks["round_mismatch"]
                    or checks["root_q_value_max_abs"] > ROOT_Q_CACHE_TOL):
                raise SystemExit(f"ABBRUCH: Zeilenzuordnung Record/Cache bricht in {name}: {checks}")
            counts["no_search"] += len(recs) - len(sel)
            fi = file_index[cls][name]
            for b0 in range(0, len(sel), args.batch_size):
                part = sel[b0:b0 + args.batch_size]
                idx = torch.as_tensor([start + i for i in part], dtype=torch.long)
                batch = ds.get_batch(idx)
                if data_encoder == "2d":
                    planes, rest = batch[0], batch[1:]
                else:
                    planes, rest = None, batch
                states, targets_p, masks = rest[0], rest[1], rest[3]
                if ds.bitpacked:
                    masks = unpack_masks_batch(masks)
                    if planes is not None:
                        planes = unpack_planes_batch(planes)
                states = states.to(device).float()
                if planes is not None:
                    outp = model(planes.to(device).float(), states)
                else:
                    outp = model(states)
                heads = named_outputs(model, outp)
                logits = heads["policy"].float().cpu().numpy()
                p_net = ((heads["value"].float().view(-1) + 1.0) * 0.5).cpu().numpy()
                policy_width = logits.shape[1]
                masks_np = masks.float().numpy() > 0.5
                tp = targets_p.float().numpy()
                for bi, i in enumerate(part):
                    rec = recs[i]
                    legal = masks_np[bi]
                    if legal.shape[0] != NUM_ACTIONS:
                        raise SystemExit(f"ABBRUCH: Maskenbreite {legal.shape[0]} != NUM_ACTIONS "
                                         f"{NUM_ACTIONS}")
                    row, why = compute_decision(rec, legal, logits[bi], float(p_net[bi]),
                                                int(c_rd[i]), fi, action_to_id,
                                                args.narrow_stop, args.kl_eps,
                                                u_real=(realized_utility(rec, u_k)
                                                        if u_k is not None else None))
                    if row is None:
                        counts[why] += 1
                        continue
                    counts["ok"] += 1
                    # Kontrolle Record-policy gegen Cache-Policy-Ziel (normiert)
                    pv = search_policy_vector(rec.get("policy"), action_to_id, NUM_ACTIONS)
                    if pv.sum() > 0:
                        d = float(np.abs(pv / pv.sum() - tp[bi]).max())
                        checks["policy_vs_cache_max_abs"] = max(checks["policy_vs_cache_max_abs"], d)
                        checks["policy_vs_cache_over_tol"] += int(d > POLICY_CACHE_TOL)
                    checks["policy_mass_outside_mask_max"] = max(
                        checks["policy_mass_outside_mask_max"], row["policy_mass_outside_mask"])
                    checks["kind_derived_disagree"] += int(not row["kind_derived_agrees"])
                    for mid in row["missing_ids"]:
                        key = str(mid)
                        checks["missing_net_output_ids"][key] = checks["missing_net_output_ids"].get(key, 0) + 1
                    rows_by_class[cls].append(row)
            print(f"   Datei {j + 1}/{len(ranges)} {name}: {len(recs)} Records, {len(sel)} mit "
                  f"Suche, {time.monotonic() - t_loop0:.1f} s", flush=True)

    unexpected = [k for k in checks["missing_net_output_ids"] if int(k) != STOP_ACTION_ID]
    if unexpected:
        raise SystemExit(f"ABBRUCH: legale IDs ohne Netz-Ausgang ausser {STOP_ACTION_ID}: "
                         f"{unexpected} (Policy-Breite {policy_width})")

    # 6. Auswertung je Klasse, Bootstrap mit Datei als Block (je Klasse eigene Ziehungen,
    # fuer alle Zellen der Klasse dieselben)
    results = {}
    for k in args.classes:
        nf = len(files_of[k])
        if nf == 0:
            results[k] = {"n": 0}
            continue
        rng = np.random.default_rng(args.bootstrap_seed)
        draws = rng.integers(0, nf, size=(args.bootstrap_draws, nf))
        n_games = len(games_by_class[k])
        results[k] = {"n_files": nf, "n_games": n_games,
                      "cells": aggregate_class(rows_by_class[k], nf, draws, n_games)}
        allc = results[k]["cells"]["all"]["all"]
        if allc.get("n"):
            print(f"   {k}: n={allc['n']}, |dq|>0,10 {allc['value']['root_q']['gt_0.10']['frac']:.4f}, "
                  f"Zug!=Prior {allc['move_mismatch_policy_argmax']['frac']}, "
                  f"KL P50 {allc['kl_search_prior']['quantiles']['P50']}", flush=True)

    n_total = sum(len(v) for v in rows_by_class.values())
    lz = laufzeit_block(t_wall0, cpu_start=t_cpu0, threads=torch.get_num_threads(),
                        n_units=n_total or None, unit="entscheid")
    lz["device"] = device.type
    artifact = {
        "tool": "tools/probes/net_search_divergence.py",
        "prereg": PREREG,
        "created": datetime.now().isoformat(timespec="seconds"),
        **cve.git_state(),
        "args": {k: v for k, v in vars(args).items() if k != "margin_fields"},
        "checkpoint": {"path": _rel(args.checkpoint), "sha256": cve.sha256_of(args.checkpoint),
                       "policy_width": policy_width, "value_head": value_variant,
                       "margin_leaf_mode_effective": leaf_mode_effective},
        "env_report": env_report, "recipe": recipe, "recipe_source": recipe_source,
        "val_cache": {"path": _rel(cache_path), "key": wk.key, "rows": len(ds)},
        "file_alignment": align_report,
        "classes": {k: v for k, v in files_of.items()},
        "n": n_total,
        "grundmenge": ("Records mit echter Suche (Feld root_q vorhanden) UND mehr als einer "
                       "legalen Aktions-ID (Maske des Val-Caches: valid_actions plus "
                       "Policy-IDs, corpus_dataset.py:1943-1956); je Klasse x Runde x Knotenart"),
        "einheit": ("Anteil der Entscheide bzw. Wert je Entscheid; per_game_side = Zahl der "
                    "Entscheide ueber der Schwelle je (Partie x Seite)"),
        "counts": counts,
        "checks": checks,
        "definitions": {
            "P_net": ("(value + 1) / 2 des rohen Netzes auf dem Cache-Zustand. WDL-Netz: "
                      "P(Sieg) aus Sicht des Ziehenden (neural_net.py:2106-2109). Margin-Netz: "
                      "0,5 + E[u], der Wert, den die Suche liest, KEINE P(Sieg)."),
            "root_q": ("Record-Feld, [0,1], Wurzel-Mittel der Blattwerte aus Sicht des "
                       "Ziehenden (Wurzel player_who_acted = current_player, net_mcts.rs:7632; "
                       "Backprop net_mcts.rs:5614-5620), MIT Zustands-Korrekturen und "
                       "Kalibrierung der Suche; im Wald Summe/Summe (net_mcts.rs:9776-9785)."),
            "root_win_p": ("Record-Feld derselben Suche, Blattwert OHNE Korrekturen und "
                           "Kalibrierung (net_mcts.rs leaf_win_prob). Bis 2026-12-02 (value+1)/2, "
                           "gleiche Skala wie P_net, Differenz = reiner Sucheffekt. Ab der "
                           "Engine-Aenderung 2026-12-02 bei Netzen mit Ausgang value_p dieser "
                           "Ausgang = P(Sieg), dann NICHT die Skala von P_net (Margin-E[u]: "
                           "0,5 + E[u])."),
            "value.<root_q|root_win_p>.gt_T": ("Anteil |P_Wurzel - P_net| > T; ci95 = "
                                               "Datei-Block-Bootstrap"),
            "value.*.quantiles_abs": "P50/P90/P99 von |P_Wurzel - P_net| (numpy linear)",
            "move_mismatch_policy_argmax": (
                "ERSATZGROESSE fuer die Zugwahl: Anteil der Entscheide, bei denen die "
                "argmax-Menge der Record-policy (Toleranz relativ 1e-9) die argmax-Menge des "
                "Priors nicht schneidet. Der gespielte Zug steht nicht im Record "
                "(Zugwahl im tau-Zweig ueber tau_tiebreak_index/survivor_best_q_index, "
                "self_play.rs:599-627), Record-policy ist die completed-Q-Zielverteilung "
                "(net_mcts.rs:9849), nicht die Zugwahl."),
            "move_mismatch_played": ("Gespielter Zug (Record-Feld played_action, falls "
                                     "vorhanden) nicht in der argmax-Menge des Priors; n = "
                                     "Entscheide mit dem Feld"),
            "kl_search_prior": ("KL(Suchpolicy || Prior) in nats ueber die legalen IDs, Prior "
                                f"geglaettet q' = (q + eps) / (1 + eps K), eps = {args.kl_eps}"),
            "prior": ("Softmax der Netz-Logits ueber die legalen IDs der Cache-Maske "
                      "(wie net_mcts.rs:3686-3707); ohne Dirichlet-Rauschen"),
            "narrow_stop": (f"Modus {args.narrow_stop!r}: legale ID {STOP_ACTION_ID} "
                            "(dome_stack_stop) ohne Netz-Ausgang bei Policy-Breite 414; die Suche "
                            "nutzt ein virtuelles Logit (net_mcts.rs:103-142), hier nicht "
                            "nachgebaut. exclude = Entscheid aus (b)/(c) heraus "
                            "(n_prior_undefined), zero = Prior 0."),
            "node_kind": ("Record-Feld search_sims.node_kind (self_play.rs, Record-Schreibstelle \"search_sims\"), sonst "
                          "Spiegel von net_mcts.rs::node_kind_of ueber valid_actions; "
                          "checks.kind_derived_disagree zaehlt Abweichungen beider"),
            "round": "Cache-Feld rounds = state.round (corpus_dataset.py:2119)",
            "u_brier": ("nur mit --u-brier: (Wert - 0,5 - u_real)^2 je Entscheid fuer P_net, "
                        "root_win_p, root_q; u_real = sigmoid(K M*) - 0,5, K = "
                        f"config.MARGIN_UTILITY_K = {u_k}, M* aus geklemmten scores, Gleichstand "
                        "nach winner +-1 (corpus_dataset.effective_margin_of_step); Grundmenge "
                        "die Zellzeilen mit u_real und root_win_p; diff_* = Netz minus Suche, "
                        "positiv = Suche besser, CI Datei-Bootstrap; u_brier_const = Varianz "
                        "von u_real in der Zelle"),
            "bootstrap": (f"{args.bootstrap_draws} Ziehungen, Seed {args.bootstrap_seed}, Block = "
                          "Datei, je Klasse eigene Ziehungen (fuer alle Zellen der Klasse "
                          "dieselben), CI = 2,5/97,5-Perzentil"),
            "pairing": ("Die Klassen (Sims-Stufen) bewerten je ihre EIGENEN Stellungen; ein "
                        "Vergleich zwischen Stufen ist nicht gepaart."),
            "standard_metrics": ("Die sechs Standard-Kennzahlen (CLAUDE.md) gehoeren zu den "
                                 "erzeugenden Self-Play-Laeufen, nicht zu dieser Sonde ueber "
                                 "aufgezeichnete Entscheide; hier nicht gerechnet."),
        },
        "results": results,
        "laufzeit": lz,
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(cve.json_safe(artifact), indent=1, ensure_ascii=False),
                   encoding="utf-8")
    print(f"== fertig: {_rel(out)}, n={n_total}, {lz['wanduhr_s']} s", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
