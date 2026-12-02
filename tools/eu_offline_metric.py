# -*- coding: utf-8 -*-
"""tools/eu_offline_metric.py -- Offline-Metrik fuer E[u] (U-Brier) aus den Dumps von
`tools/checkpoint_val_eval.py --dump-predictions --margin-fields`
(evaluations/PREREG_entity_value_target.md par.4l; Margin-Kopf par.4j, M1 par.10.26).

Definitionen (par.4l, Konvention wie im Code):
  * u(x) = sigmoid(MARGIN_UTILITY_K * x) - 0,5 mit MARGIN_UTILITY_K = 0,25 (config.py:161).
  * u_real = u(M*), M* = `margin_eff_final` des Datensatzes, Sicht des Ziehers. Im Code
    (`corpus_dataset.effective_margin_of_step`) ist M* die geklemmte Endmargin, bei
    Gleichstand +1/-1 nach `winner` (NICHT +-0,5 wie im Text von par.4j/par.4l); dieselbe
    Groesse ist das Trainingsziel des Kopfs (`margin_dist.margin_target_bins`) und das x des
    Netzes (`neural_net.Mosaic2DNet._margin_value`).
  * E[u] Margin-Netz = `eu_calc` aus dem Dump: Rest-Kopf Summe p_k u(m_now + k), End-Kopf
    Summe p_k u(k), p = Softmax der margin_logits in float32, m_now aus dem Datensatz.
    Gegengeprueft gegen den Netzausgang `value_eu` - 0,5 und gegen die float16-Verteilung.
  * WDL-Netz (g1, Arm A): E[u] = isotone Regression u_real auf p = P(Sieg), je Runde,
    kreuzangepasst ueber zwei Datei-Haelften (Fit auf der einen, Vorhersage auf der
    anderen; Dateizuordnung per numpy.random.default_rng(seed).permutation der sortierten
    Dateinamen). Dieselbe Abbildung auf V_P der Margin-Netze als Kontrolle.
  * U-Brier = mittlerer quadratischer Fehler (E[u] - u_real)^2 je Zustand, je Runde R1-R5
    und gepoolt R1-5. Grundmenge Zeilen mit mask_vw > 0 (wdl_outcome >= 0 UND
    value_weights > 0), Seeds gepoolt (Summe/Summe).
  * Skill = 1 - U-Brier / U-Brier der Konstanten (mittleres u_real der Runde, in der
    Stichprobe geschaetzt).
  * Kalibrierung: Steigung und Achsenabschnitt der OLS-Regression u_real auf E[u]
    (1 = kalibriert, < 1 = zu scharf); 10 gleich breite Klassen von E[u] auf (-0,5, 0,5);
    ECE-Analogon = Summe n |mittleres E[u] - mittleres u_real| / N.
  * RPS (nur Margin-Netze) = Summe ueber die Bereiche k von (F(k) - 1[k >= t])^2 mit F der
    kumulierten Verteilung (aus float16) und t dem Zielbereich wie im Training
    (`margin_target_bins`: Rest bzw. Endmargin, gerundet, auf die Raender geklemmt);
    Einheit Punkte (Bereichsbreite 1). NLL = -log p_t (aus float32-log_softmax im Dump).
  * CI: Perzentil-Bootstrap 2,5/97,5, Block = Val-Datei, numpy.random.default_rng(seed)
    .integers(0, F, (draws, F)) ueber die SORTIERTEN Dateinamen, dieselben Ziehungen fuer
    alle Vergleiche (Bauform `tools/margin_m1_analysis.py`). Die isotone Abbildung wird im
    Bootstrap NICHT neu angepasst (Grenze, im Artefakt vermerkt).

Regel (par.4l): eine Margin-Form ist offline tragfaehig, wenn ihr U-Brier in keiner Runde
R1-R5 signifikant schlechter ist als g1 (CI der Differenz ganz ueber 0). Unter tragfaehigen
gewinnt die mit dem niedrigsten gepoolten U-Brier R1-5; ueberlappen die CIs (absolut,
gepoolt R1-5) des Besten mit denen anderer tragfaehiger Formen, entscheidet unter diesen der
gepoolte RPS. Formen = (Klasse rest/end, Epoche).

Aufruf:
    python -X utf8 -u tools/eu_offline_metric.py \\
        --dumps evaluations/artifacts/entity_margin_m1_preds_eu \\
        --old-dumps evaluations/artifacts/entity_margin_m1_preds \\
        --out evaluations/artifacts/entity_margin_m1_eu_metric.json
"""
import argparse
import json
import re
import sys
import time
from datetime import datetime
from pathlib import Path

import numpy as np

_ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "tools"))

from margin_m1_analysis import ci95, reliability  # noqa: E402

ROUNDS = ["R1", "R2", "R3", "R4", "R5"]
POOLED = "R1-5"
# M1b (mixflat, mixE) und M1c (sub4, sub16): weitere Arme derselben Form (par.4j)
ARM_RE = re.compile(r"alphazero_entity-margin(rest|end|mixflat|mixE|sub4|sub16|mixsub4|mixqr|selfregheads|selfregrounds|rblocksleaf|rblocksfeed|vw005|vw01|vw05|vw10|lam03|lam07)-s(\d+)_ep(\d+)$")
A_RE = re.compile(r"alphazero_entity-lamA-s(\d+)_ep(\d+)$")
COMMON_FIELDS = ("outcome", "round", "mask_vw", "file_index", "margin_eff_final", "margin_now")


def utility_k() -> float:
    from config import MARGIN_UTILITY_K
    return float(MARGIN_UTILITY_K)


def utility(x, k=None):
    """u(x) = 1/(1 + exp(-k x)) - 0,5 (par.4j, ENTSCHIEDEN k = 0,25)."""
    k = utility_k() if k is None else k
    x = np.asarray(x, dtype=np.float64)
    return 1.0 / (1.0 + np.exp(-k * x)) - 0.5


def u_brier(pred, u_real) -> float:
    pred = np.asarray(pred, dtype=np.float64)
    u_real = np.asarray(u_real, dtype=np.float64)
    return float(np.mean((pred - u_real) ** 2))


def eu_from_dist(dist, ks, m_now, residual: bool, k=None):
    """E[u] je Zeile: Rest Summe p_k u(m_now + k), End Summe p_k u(k). dist [N, K]."""
    dist = np.asarray(dist, dtype=np.float64)
    ks = np.asarray(ks, dtype=np.float64).reshape(1, -1)
    if residual:
        x = ks + np.asarray(m_now, dtype=np.float64).reshape(-1, 1)
    else:
        x = np.broadcast_to(ks, dist.shape)
    return (dist * utility(x, k)).sum(axis=1)


def target_bin(m_eff, m_now, k_min: int, k_max: int, residual: bool):
    """Zielbereichsindex wie `margin_dist.margin_target_bins` (torch.round = half-to-even
    wie numpy.round)."""
    t = np.asarray(m_eff, dtype=np.float64)
    if residual:
        t = t - np.asarray(m_now, dtype=np.float64)
    return (np.clip(np.round(t), k_min, k_max) - k_min).astype(np.int64)


def rps_rows(dist, t_idx, chunk=20000):
    """RPS je Zeile: Summe_k (F(k) - 1[k >= t])^2."""
    n, kk = dist.shape
    out = np.empty(n, dtype=np.float64)
    ar = np.arange(kk).reshape(1, -1)
    for a in range(0, n, chunk):
        b = min(n, a + chunk)
        cdf = np.cumsum(dist[a:b].astype(np.float64), axis=1)
        step = (ar >= t_idx[a:b].reshape(-1, 1)).astype(np.float64)
        out[a:b] = ((cdf - step) ** 2).sum(axis=1)
    return out


# ---------------------------------------------------------------------------
# Isotone Regression (PAV), sklearn ist im Projekt nicht installiert
# ---------------------------------------------------------------------------

def pav_fit(x, y, w=None):
    """Gewichtete isotone (nicht fallende) Regression per Pool-Adjacent-Violators.
    Gibt (ux, fit) ueber die eindeutigen x-Werte zurueck; Vorhersage per `pav_predict`
    (lineare Interpolation zwischen den Stuetzstellen, ausserhalb geklemmt; Bauform wie
    sklearn IsotonicRegression(out_of_bounds="clip"))."""
    x = np.asarray(x, dtype=np.float64)
    y = np.asarray(y, dtype=np.float64)
    w = np.ones_like(y) if w is None else np.asarray(w, dtype=np.float64)
    order = np.argsort(x, kind="mergesort")
    xs, ys, ws = x[order], y[order], w[order]
    ux, start = np.unique(xs, return_index=True)
    wsum = np.add.reduceat(ws, start)
    ysum = np.add.reduceat(ys * ws, start)
    # Stapel der Bloecke: Mittel, Gewicht, Anzahl Stuetzstellen
    mean = []
    weight = []
    count = []
    for m_i, w_i in zip(ysum / wsum, wsum):
        mean.append(m_i)
        weight.append(w_i)
        count.append(1)
        while len(mean) > 1 and mean[-2] > mean[-1]:
            w_new = weight[-2] + weight[-1]
            m_new = (mean[-2] * weight[-2] + mean[-1] * weight[-1]) / w_new
            c_new = count[-2] + count[-1]
            mean.pop(); weight.pop(); count.pop()
            mean[-1], weight[-1], count[-1] = m_new, w_new, c_new
    fit = np.repeat(np.array(mean), np.array(count))
    return ux, fit


def pav_predict(model, x_new):
    ux, fit = model
    return np.interp(np.asarray(x_new, dtype=np.float64), ux, fit)


def crossfit_isotonic(x, y, rounds, fold):
    """Je Runde 1..5: Fit auf Haelfte 0 -> Vorhersage Haelfte 1 und umgekehrt."""
    pred = np.full(x.shape, np.nan, dtype=np.float64)
    for r in range(1, 6):
        for f_fit in (0, 1):
            s_fit = (rounds == r) & (fold == f_fit)
            s_pred = (rounds == r) & (fold == 1 - f_fit)
            if s_fit.sum() == 0 or s_pred.sum() == 0:
                continue
            pred[s_pred] = pav_predict(pav_fit(x[s_fit], y[s_fit]), x[s_pred])
    return pred


# ---------------------------------------------------------------------------

def per_file_sums(values, file_pos, n_files, sel):
    """Summen je Datei (Position in der sortierten Liste) ueber die Zeilen in sel."""
    return np.bincount(file_pos[sel], weights=values[sel], minlength=n_files)


def ratio_draws(num, den, idx):
    s_num, s_den = num[idx].sum(axis=1), den[idx].sum(axis=1)
    with np.errstate(divide="ignore", invalid="ignore"):
        return np.where(s_den > 0, s_num / s_den, np.nan)


def calibration(pred, u):
    pred = np.asarray(pred, dtype=np.float64)
    u = np.asarray(u, dtype=np.float64)
    vp = np.var(pred)
    slope = float(np.cov(pred, u, bias=True)[0, 1] / vp) if vp > 0 else None
    intercept = None if slope is None else float(u.mean() - slope * pred.mean())
    rel, ece = reliability(pred + 0.5, u + 0.5)
    for row in rel:
        if row.get("n"):
            row["mean_eu"] = row.pop("mean_p") - 0.5
            row["mean_u_real"] = row.pop("win_rate") - 0.5
    return {"slope": slope, "intercept": intercept, "ece": ece, "reliability": rel}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--dumps", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--old-dumps", default=None,
                    help="Dumps des frueheren Laufs (ohne Margin-Felder): Zeilengleichheit und "
                         "p_win-Gleichheit je Checkpoint pruefen")
    ap.add_argument("--reference-g1", default="alphazero_entity-g1k_brierbest")
    ap.add_argument("--draws", type=int, default=1000)
    ap.add_argument("--seed", type=int, default=20261201)
    ap.add_argument("--eu-tol", type=float, default=1e-4,
                    help="Toleranz |value_eu - 0,5 - eu_calc| (float32-Netz gegen Nachrechnung)")
    args = ap.parse_args()
    t0, c0 = time.time(), time.process_time()
    print(f"== eu_offline_metric Start {datetime.now():%Y-%m-%d %H:%M:%S}", flush=True)
    K = utility_k()

    files = sorted(Path(args.dumps).glob("*.npz"))
    if not files:
        raise SystemExit(f"ABBRUCH: keine Dumps in {args.dumps}")
    dumps = {}
    for f in files:
        dumps[f.stem] = dict(np.load(f, allow_pickle=False))
        print(f"   geladen {f.name}", flush=True)
    if args.reference_g1 not in dumps:
        raise SystemExit(f"ABBRUCH: Referenz {args.reference_g1} fehlt")

    # 1. Zeilengleichheit ueber alle Checkpoints
    ref = dumps[args.reference_g1]
    for st, d in dumps.items():
        for k in COMMON_FIELDS + ("file_names",):
            if k not in d:
                raise SystemExit(f"ABBRUCH: {st}: Feld {k} fehlt (Lauf ohne --margin-fields?)")
            a, b = np.asarray(d[k]), np.asarray(ref[k])
            eq = a.shape == b.shape and (np.array_equal(a, b, equal_nan=True)
                                         if a.dtype.kind == "f" else np.array_equal(a, b))
            assert eq, f"Zeilen ungleich: {st} Feld {k}"
    n_rows_total = int(ref["outcome"].shape[0])
    print(f"   Zeilengleichheit: {len(dumps)} Checkpoints x {n_rows_total} Zeilen, Felder "
          f"{list(COMMON_FIELDS)} identisch", flush=True)

    old_check = None
    if args.old_dumps:
        old_check = {}
        for st, d in dumps.items():
            fo = Path(args.old_dumps) / f"{st}.npz"
            if not fo.exists():
                old_check[st] = "fehlt"
                continue
            o = np.load(fo)
            same = all(np.array_equal(o[k], d[k]) for k in ("outcome", "round", "mask_vw",
                                                            "file_index", "file_names"))
            old_check[st] = {"rows_identical": bool(same),
                             "p_win_max_abs_diff": float(np.max(np.abs(
                                 o["p_win"].astype(np.float64) - d["p_win"].astype(np.float64))))}
        print(f"   Abgleich alte Dumps: {old_check}", flush=True)

    # 2. Grundmenge, u_real, Dateipositionen, Haelften
    names = list(ref["file_names"])
    sorted_names = sorted(names)
    n_files = len(names)
    pos_of = {n: i for i, n in enumerate(sorted_names)}
    file_pos = np.array([pos_of[names[i]] for i in ref["file_index"]], dtype=np.int64)
    rounds = ref["round"].astype(int)
    sel_all = (ref["mask_vw"] > 0) & (rounds >= 1) & (rounds <= 5)
    m_eff = ref["margin_eff_final"].astype(np.float64)
    m_now = ref["margin_now"].astype(np.float64)
    outcome = ref["outcome"].astype(np.float64)
    if not np.all(np.isfinite(m_eff[sel_all])) or not np.all(np.isfinite(m_now[sel_all])):
        raise SystemExit("ABBRUCH: M* oder m_now nicht endlich in der Grundmenge")
    sign_mismatch = int(np.sum((m_eff[sel_all] > 0) != (outcome[sel_all] > 0.5)))
    tie_rows = int(np.sum(np.abs(m_eff[sel_all]) == 1.0))
    u_real = utility(m_eff, K)
    rng_fold = np.random.default_rng(args.seed)
    perm = rng_fold.permutation(n_files)
    fold_of_file = np.zeros(n_files, dtype=np.int64)
    fold_of_file[perm[n_files // 2:]] = 1
    fold = fold_of_file[file_pos]
    rng_boot = np.random.default_rng(args.seed)
    idx = rng_boot.integers(0, n_files, size=(args.draws, n_files))
    sel_round = {rs: sel_all & (rounds == i + 1) for i, rs in enumerate(ROUNDS)}
    sel_round[POOLED] = sel_all
    print(f"   Grundmenge {int(sel_all.sum())} Zeilen, Vorzeichen(M*) != Ausgang "
          f"{sign_mismatch}, |M*| == 1 {tie_rows}", flush=True)

    # 3. Vorhersagen je Checkpoint
    per_ckpt = {}
    checks = {}
    for ci, (st, d) in enumerate(sorted(dumps.items())):
        tc = time.time()
        vhv = str(d.get("value_head_variant", "unknown"))
        rec = {"variant": vhv, "rows": {}}
        p_win = d["p_win"].astype(np.float64)
        if vhv == "margin":
            eu = d["eu_calc"].astype(np.float64)
            ks = d["margin_k_range"].astype(np.int64)
            resid = str(d["margin_target"]) == "rest"
            dist = d["margin_dist"]
            eu16 = np.empty_like(eu)
            for a in range(0, n_rows_total, 20000):
                b = min(n_rows_total, a + 20000)
                eu16[a:b] = eu_from_dist(dist[a:b], ks, m_now[a:b], resid, K)
            t_idx = target_bin(m_eff, m_now, int(ks[0]), int(ks[-1]), resid)
            rps = rps_rows(dist, t_idx)
            nll = d["margin_nll"].astype(np.float64)
            vp = d["value_p"].astype(np.float64)
            checks[st] = {
                "target": "rest" if resid else "end",
                "eu_net_minus_calc_max_abs": float(np.max(np.abs(
                    d["value_eu"].astype(np.float64) - 0.5 - eu)[sel_all])),
                "eu_fp16_minus_calc_max_abs": float(np.max(np.abs(eu16 - eu)[sel_all])),
                "value_p_minus_p_win_max_abs": float(np.max(np.abs(vp - p_win)[sel_all])),
                "nll_nonfinite_in_base": int(np.sum(~np.isfinite(nll[sel_all])))}
            if checks[st]["eu_net_minus_calc_max_abs"] > args.eu_tol:
                raise SystemExit(f"ABBRUCH: {st}: value_eu weicht von der Nachrechnung ab "
                                 f"({checks[st]['eu_net_minus_calc_max_abs']:.2e})")
            rec["rows"]["primary"] = eu
            rec["rows"]["iso_vp"] = crossfit_isotonic(vp, u_real, rounds, fold)
            rec["rows"]["rps"] = rps
            rec["rows"]["nll"] = nll
            rec["target"] = "rest" if resid else "end"
        else:
            rec["rows"]["primary"] = crossfit_isotonic(p_win, u_real, rounds, fold)
        per_ckpt[st] = rec
        print(f"   [{ci + 1}/{len(dumps)}] {st} ({vhv}) {time.time() - tc:.1f} s", flush=True)

    # 4. Summen je Datei
    def file_sums(st, key, rs):
        rows = per_ckpt[st]["rows"][key]
        s = sel_round[rs]
        if key in ("primary", "iso_vp"):
            val = (rows - u_real) ** 2
        else:
            val = rows
        return per_file_sums(val, file_pos, n_files, s), per_file_sums(
            np.ones(n_rows_total), file_pos, n_files, s)

    groups = {("g1", 0): [args.reference_g1]}
    for st in per_ckpt:
        m, ma = ARM_RE.search(st), A_RE.search(st)
        if m:
            groups.setdefault((m.group(1), int(m.group(3))), []).append(st)
        elif ma:
            groups.setdefault(("A", int(ma.group(2))), []).append(st)

    def gsums(members, key, rs):
        num = np.zeros(n_files)
        den = np.zeros(n_files)
        for st in members:
            a, b = file_sums(st, key, rs)
            num += a
            den += b
        return num, den

    def diff_block(num_x, den_x, num_r, den_r):
        d = num_x.sum() / den_x.sum() - num_r.sum() / den_r.sum()
        c = ci95(ratio_draws(num_x, den_x, idx) - ratio_draws(num_r, den_r, idx))
        return {"diff": float(d), "ci95": c, "sig_better": bool(c and c[1] < 0),
                "sig_worse": bool(c and c[0] > 0)}

    const = {}
    for rs in ROUNDS + [POOLED]:
        s = sel_round[rs]
        if rs == POOLED:
            # Konstante je Runde, gepoolt (Summe der Runden-Quadratfehler / Zeilen)
            sq = np.zeros(n_rows_total)
            for r in ROUNDS:
                sr = sel_round[r]
                sq[sr] = (u_real[sr] - u_real[sr].mean()) ** 2
            const[rs] = {"n": int(s.sum()), "mean_u_real": float(u_real[s].mean()),
                         "u_brier_const": float(sq[s].mean())}
        else:
            const[rs] = {"n": int(s.sum()), "mean_u_real": float(u_real[s].mean()),
                         "u_brier_const": float(np.var(u_real[s]))}

    table = {}
    for (arm, ep), members in sorted(groups.items()):
        label = "g1" if arm == "g1" else f"{arm}_ep{ep}"
        row = {"checkpoints": sorted(members), "rounds": {}}
        is_margin = per_ckpt[members[0]]["variant"] == "margin"
        for rs in ROUNDS + [POOLED]:
            num, den = gsums(members, "primary", rs)
            ub = float(num.sum() / den.sum())
            r = {"n_rows_pooled": int(den.sum()), "u_brier": ub,
                 "u_brier_ci95": ci95(ratio_draws(num, den, idx)),
                 "skill_vs_const": 1.0 - ub / const[rs]["u_brier_const"]}
            s = sel_round[rs]
            pred_cat = np.concatenate([per_ckpt[m]["rows"]["primary"][s] for m in members])
            u_cat = np.concatenate([u_real[s]] * len(members))
            r["calibration"] = calibration(pred_cat, u_cat)
            if arm != "g1":
                ng, dg = gsums(groups[("g1", 0)], "primary", rs)
                r["vs_g1"] = diff_block(num, den, ng, dg)
            if is_margin:
                ni, di = gsums(members, "iso_vp", rs)
                r["u_brier_iso_vp"] = float(ni.sum() / di.sum())
                r["eu_minus_iso_vp"] = diff_block(num, den, ni, di)
                ng, dg = gsums(groups[("g1", 0)], "primary", rs)
                r["iso_vp_vs_g1"] = diff_block(ni, di, ng, dg)
                for key in ("rps", "nll"):
                    nk, dk = gsums(members, key, rs)
                    r[key] = float(nk.sum() / dk.sum())
                    r[f"{key}_ci95"] = ci95(ratio_draws(nk, dk, idx))
                if ("A", ep) in groups:
                    na, da = gsums(groups[("A", ep)], "primary", rs)
                    r["vs_A_same_epoch"] = diff_block(num, den, na, da)
                if arm not in ("rest", "end") and ("rest", ep) in groups:
                    nr, dr = gsums(groups[("rest", ep)], "primary", rs)
                    r["vs_rest_same_epoch"] = diff_block(num, den, nr, dr)
                    nir, dir_ = gsums(groups[("rest", ep)], "iso_vp", rs)
                    r["iso_vp_vs_rest_same_epoch"] = diff_block(ni, di, nir, dir_)
            row["rounds"][rs] = r
        table[label] = row
        print(f"   Gruppe {label}: U-Brier " + " | ".join(
            f"{rs} {row['rounds'][rs]['u_brier']:.5f}" for rs in ROUNDS + [POOLED]), flush=True)

    # 5. Regel par.4l
    candidates = [k for k in table if k != "g1"]
    viable = {}
    for k in candidates:
        worse = [rs for rs in ROUNDS if table[k]["rounds"][rs]["vs_g1"]["sig_worse"]]
        viable[k] = {"viable": not worse, "rounds_sig_worse": worse,
                     "u_brier_pooled": table[k]["rounds"][POOLED]["u_brier"],
                     "u_brier_pooled_ci95": table[k]["rounds"][POOLED]["u_brier_ci95"],
                     "rps_pooled": table[k]["rounds"][POOLED]["rps"]}
    vk = [k for k in candidates if viable[k]["viable"]]
    rule = {"per_form": viable, "viable_forms": vk}
    if not vk:
        rule["winner"] = None
        rule["verdict"] = "keine Margin-Form offline tragfaehig"
    else:
        best = min(vk, key=lambda k: viable[k]["u_brier_pooled"])
        lo_b, hi_b = viable[best]["u_brier_pooled_ci95"]
        tied = [k for k in vk if k != best and not (viable[k]["u_brier_pooled_ci95"][0] > hi_b
                                                     or viable[k]["u_brier_pooled_ci95"][1] < lo_b)]
        rule["best_by_u_brier"] = best
        rule["overlapping_ci_with_best"] = tied
        paired = {}
        for k in tied:
            arm_b, ep_b = best.split("_ep")
            arm_k, ep_k = k.split("_ep")
            nb, db = gsums(groups[(arm_b, int(ep_b))], "primary", POOLED)
            nk, dk = gsums(groups[(arm_k, int(ep_k))], "primary", POOLED)
            rb, rdb = gsums(groups[(arm_b, int(ep_b))], "rps", POOLED)
            rk, rdk = gsums(groups[(arm_k, int(ep_k))], "rps", POOLED)
            paired[k] = {"u_brier_best_minus_k": diff_block(nb, db, nk, dk),
                         "rps_best_minus_k": diff_block(rb, rdb, rk, rdk)}
        rule["paired_best_vs_overlapping"] = paired
        if tied:
            pool = [best] + tied
            winner = min(pool, key=lambda k: viable[k]["rps_pooled"])
            rule["decided_by"] = "RPS (CIs des gepoolten U-Brier ueberlappen)"
        else:
            winner = best
            rule["decided_by"] = "U-Brier gepoolt R1-5"
        rule["winner"] = winner
        rule["verdict"] = f"tragfaehig: {vk}; Gewinner {winner} ({rule['decided_by']})"

    wall = time.time() - t0
    out = {
        "tool": "tools/eu_offline_metric.py",
        "prereg": "PREREG_entity_value_target.md par.4l (Metrik und Regel), par.4j, par.10.26",
        "created": datetime.now().isoformat(timespec="seconds"),
        "dumps": Path(args.dumps).resolve().relative_to(_ROOT).as_posix()
        if Path(args.dumps).resolve().is_relative_to(_ROOT) else Path(args.dumps).name,
        "n": {"val_files": n_files, "rows_total_per_checkpoint": n_rows_total,
              "rows_base_per_checkpoint": int(sel_all.sum()),
              "rows_base_per_round": {rs: int(sel_round[rs].sum()) for rs in ROUNDS},
              "checkpoints": len(dumps)},
        "grundmenge": "Tessa-Val-Satz (data/window_entity_g1_k12_val.txt), Zeilen mit "
                      "wdl_outcome >= 0 UND value_weights > 0 (mask_vw > 0), Runde 1-5; Seeds "
                      "einer Gruppe gepoolt (Summe/Summe)",
        "einheit": {"u_brier": "quadratischer Nutzenfehler je Zustand, u in (-0,5, 0,5)",
                    "rps": "Summe ueber 111 Bereiche der Breite 1 Punkt (diskretes CRPS, Punkte) "
                           "je Zustand",
                    "nll": "nats je Zustand", "skill": "1 - U-Brier/U-Brier_const",
                    "slope": "OLS u_real auf E[u], dimensionslos"},
        "definitions": {
            "u": f"u(x) = 1/(1+exp(-{K} x)) - 0,5 (config.MARGIN_UTILITY_K)",
            "u_real": "u(margin_eff_final); Gleichstand im Code M* = +-1 nach winner "
                      "(corpus_dataset.effective_margin_of_step), nicht +-0,5 wie im Text par.4l",
            "primary": "Margin-Netz: eu_calc (Rest Summe p_k u(m_now+k), End Summe p_k u(k)); "
                       "WDL-Netz: kreuzangepasste isotone Regression u_real auf p_win je Runde",
            "iso_vp": "dieselbe kreuzangepasste Abbildung auf V_P der Margin-Netze (Kontrolle)",
            "diff": "Arm minus Referenz (negativ = Arm besser); vs_g1 gegen g1 mit isotonem E[u]",
            "eu_minus_iso_vp": "E[u] des Margin-Netzes minus isotones E[u] aus seinem eigenen V_P "
                               "(negativ = die Verteilung traegt mehr als V_P)",
            "ci95": "Perzentil-Bootstrap, Block = Val-Datei, gleiche Ziehungen fuer alle "
                    "Vergleiche; isotone Abbildung im Bootstrap nicht neu angepasst",
            "const": "Konstante = mittleres u_real der Runde (in der Stichprobe); gepoolt R1-5: "
                     "Konstante je Runde",
            "calibration": "slope/intercept OLS u_real auf E[u]; 10 gleich breite Klassen von "
                           "E[u] auf (-0,5, 0,5); ece = Summe n|mean_eu - mean_u_real|/N",
            "fold": "2 Haelften der sortierten Val-Dateien, default_rng(seed).permutation, "
                    "erste F//2 = Haelfte 0",
            "rule": "par.4l: tragfaehig = keine Runde R1-R5 mit vs_g1-CI ganz ueber 0; "
                    "Gewinner = niedrigster U-Brier R1-5; ueberlappen die absoluten CIs des "
                    "gepoolten U-Brier, entscheidet unter den Ueberlappenden der RPS"},
        "bootstrap": {"draws": args.draws, "seed": args.seed, "unit": "file"},
        "isotonic_impl": "eigene PAV (sklearn nicht installiert), lineare Interpolation, geklemmt",
        "row_checks": {"identical_fields_across_checkpoints": list(COMMON_FIELDS),
                       "sign_m_star_vs_outcome_mismatch": sign_mismatch,
                       "abs_m_star_eq_1_rows": tie_rows,
                       "old_dumps": old_check},
        "checkpoint_checks": checks,
        "const": const,
        "table": table,
        "rule_par4l": rule,
        "laufzeit": {"wanduhr_s": round(wall, 2), "cpu_s": round(time.process_time() - c0, 2),
                     "threads": 1, "s_je_checkpoint": round(wall / max(1, len(dumps)), 2),
                     "einheit": "Nachrechnung aus Dumps, ein Prozess, numpy"},
    }
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    tmp = Path(str(args.out) + ".tmp")
    tmp.write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    tmp.replace(args.out)

    print("\n== U-Brier (vs g1: diff [CI95])", flush=True)
    for label, row in table.items():
        cells = []
        for rs in ROUNDS + [POOLED]:
            r = row["rounds"][rs]
            c = r.get("vs_g1")
            cells.append(f"{rs} {r['u_brier']:.5f}" + (
                "" if c is None else f" ({c['diff']:+.5f} [{c['ci95'][0]:+.5f},{c['ci95'][1]:+.5f}])"))
        print(f"   {label}: " + " | ".join(cells), flush=True)
    print(f"Regel par.4l: {rule['verdict']}", flush=True)
    print(f"Artefakt: {args.out} ({wall:.1f} s)", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
