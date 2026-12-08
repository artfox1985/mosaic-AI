# -*- coding: utf-8 -*-
"""tools/probes/round_margin_distribution_count.py -- Auszaehlung der Rundenmargin vor dem Bau von
g2-b87 (evaluations/PREREG_entity_round_result_heads.md par.4, par.5, par.11).

WAS: auf dem Tessa-Val-Satz (data/window_entity_g1_k12_val.txt, dieselbe Grundmenge wie
`round_block_probe.py --val-list`) je Runde R1..R5:
  1. die Rundenmargin je PARTIE (ganze Runde, ab dem ersten Record der Runde r bis zum ersten
     Record der Runde r+1);
  2. die Rest-Margin der Runde AB DEM ZUSTAND der Zeile (das, was ein Block der Runde r an einer
     Zeile mitten in der Runde vorhersagen muss) -- die Groesse, die das Stufe-1-Ziel braucht;
  3. Korrelation Rundenergebnis r gegen Rest-Margin ab Runde r+1 (je Partie aus Sicht einer festen
     Seite, und je Zeile in der Bauform der Faltung).

DEFINITION (dieselbe wie das Lehrer-Ziel `teacher_next_round`, engine/py/margin_form_teacher.py
`teacher_reference`): M* und m_now stehen aus Sicht des Spielers der Zeile i; j = erster Record der
Runde r+1 derselben Partie (`next_round_rows`), s = sign(M*_i) * sign(M*_j). Dann
    Rest_i = M*_i - m_now_i = s * Rest_j + (s * round(m_now_j) - round(m_now_i)).
Die Verschiebung `shift_i = s * round(m_now_j) - round(m_now_i)` (Spalte 1 des Verweises) ist genau
die Rest-Margin der Runde r AB der Zeile i, aus Sicht des Spielers von i. Das ist Groesse 2.
R5 hat keine Folgerunde; dort ist "Rundenmargin" hier die Rest-Margin bis Partie-Ende (inklusive
Endwertung) und wird nur zum Vergleich ausgezaehlt (kein Block in R5).

Liest nur (Val-Cache ueber den Fenster-Schluessel; fehlt er, Abbruch statt Neubau).
Aufruf:
    python -X utf8 -u tools/probes/round_margin_distribution_count.py
"""
from __future__ import annotations

import argparse
import json
import sys
import time
from datetime import datetime
from pathlib import Path
from types import SimpleNamespace

import numpy as np

_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))
sys.path.insert(0, str(_ROOT / "engine" / "py"))
sys.path.insert(0, str(_ROOT / "tools"))
sys.path.insert(0, str(_ROOT / "tools" / "probes"))

PREREG = "PREREG_entity_round_result_heads.md par.4, par.5, par.11 (g2-b87)"
QUANTILES = (0.005, 0.025, 0.5, 0.975, 0.995)
CLIP_BOUNDS = (20, 30, 55)
N_ROUNDS = 5


def describe(x) -> dict:
    """Verteilungskennzahlen einer Stichprobe (Punkte)."""
    x = np.asarray(x, dtype=np.float64)
    if x.size == 0:
        return {"n": 0}
    out = {"n": int(x.size), "min": float(x.min()), "max": float(x.max()),
           "mean": float(x.mean()), "sd": float(x.std(ddof=1)) if x.size > 1 else 0.0,
           "quantiles": {f"{q * 100:g}%": float(np.quantile(x, q)) for q in QUANTILES}}
    out["frac_outside"] = {f"[-{b},{b}]": float(np.mean(np.abs(x) > b)) for b in CLIP_BOUNDS}
    return out


def clip_fraction_table(x, bounds=range(10, 41)) -> dict:
    """Anteil |x| > b fuer ganze b (Grundlage des Bereichsvorschlags)."""
    x = np.abs(np.asarray(x, dtype=np.float64))
    return {int(b): float(np.mean(x > b)) for b in bounds} if x.size else {}


def smallest_symmetric_bound(x, max_clip: float) -> int | None:
    """Kleinste ganze Grenze b mit Anteil(|x| > b) <= max_clip (Ziele, die am Rand geklemmt
    wuerden)."""
    x = np.abs(np.asarray(x, dtype=np.float64))
    if x.size == 0:
        return None
    b = 0
    while np.mean(x > b) > max_clip:
        b += 1
    return int(b)


def pearson_with_variance(x, y) -> dict:
    """Pearson r, n, Streuungen und Streuung der Summe mit und ohne Kovarianz."""
    x = np.asarray(x, dtype=np.float64)
    y = np.asarray(y, dtype=np.float64)
    n = int(x.size)
    if n < 3:
        return {"n": n}
    vx, vy = x.var(ddof=1), y.var(ddof=1)
    cov = float(np.cov(x, y, ddof=1)[0, 1])
    r = cov / np.sqrt(vx * vy) if vx > 0 and vy > 0 else float("nan")
    return {"n": n, "pearson_r": float(r), "se_r_if_independent": float((1 - r * r) / np.sqrt(n - 1)),
            "sd_x": float(np.sqrt(vx)), "sd_y": float(np.sqrt(vy)), "cov": cov,
            "sd_sum_with_cov": float(np.sqrt(vx + vy + 2 * cov)),
            "sd_sum_independent": float(np.sqrt(vx + vy))}


def round_margin_rows(game_index, rounds, margin_now, margin_eff_final):
    """Je Zeile (j, s, shift) wie `margin_form_teacher.teacher_reference(source='next_round')`:
    j = erste Zeile der Runde r+1 derselben Partie oder -1, s = Vorzeichen des Perspektivwechsels,
    shift = s * round(m_now_j) - round(m_now_i) = Rest-Margin der Runde ab der Zeile.
    Ruft dieselben Bausteine (`next_round_rows`) und dieselbe Rundung auf wie der Bestand."""
    import torch
    from margin_form_teacher import next_round_rows
    j = next_round_rows(game_index, rounds)
    n = j.numel()
    has = j >= 0
    m_now = torch.round(torch.as_tensor(margin_now).reshape(-1).double())
    m_star = torch.as_tensor(margin_eff_final).reshape(-1).double()
    sign = torch.ones(n, dtype=torch.long)
    jj = j[has]
    both = torch.isfinite(m_star[has]) & torch.isfinite(m_star[jj])
    s_has = torch.where(both & ((m_star[has] > 0) != (m_star[jj] > 0)),
                        torch.full_like(jj, -1), torch.ones_like(jj))
    sign[has] = s_has
    shift = torch.zeros(n, dtype=torch.long)
    shift[has] = (s_has.double() * m_now[jj] - m_now[has]).long()
    return j.numpy(), sign.numpy(), shift.numpy()


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--val-list", default="data/window_entity_g1_k12_val.txt")
    ap.add_argument("--train-manifest", default="models/manifest_train_g2-b25s1_p_20261203_163844.json",
                    help="Umgebung (MOSAIC_*) wie die Basis von g2-b87 (g2-b25s1 Epoche 2)")
    ap.add_argument("--recipe", default="models/entity_g2_b25.recipe.json")
    ap.add_argument("--recipe-class", default="base")
    ap.add_argument("--threads", type=int, default=4)
    ap.add_argument("--max-clip", type=float, default=0.005,
                    help="hoechstens dieser Anteil der Stufe-1-Ziele darf am Rand geklemmt werden")
    ap.add_argument("--out", default="evaluations/artifacts/round_margin_distribution_count.json")
    args = ap.parse_args()

    t0, c0 = time.monotonic(), time.process_time()
    print(f"== round_margin_distribution_count ({PREREG}) Start {datetime.now():%Y-%m-%d %H:%M:%S}",
          flush=True)
    from checkpoint_val_eval import rel, resolve_env_and_recipe
    env_report, _, _, manifest = resolve_env_and_recipe(
        SimpleNamespace(train_manifest=args.train_manifest, margin_fields=True))
    from round_block_probe import _files_in_data, recipe_settings
    st = recipe_settings(args.recipe, args.recipe_class, manifest)
    import torch
    torch.set_num_threads(int(args.threads))
    import corpus_dataset
    from config import DATA_DIR
    from runtime_block import laufzeit_block

    val_files = _files_in_data(args.val_list, DATA_DIR)
    wk = corpus_dataset.window_cache_key(str(DATA_DIR), val_files,
                                         value_target_variant=st["value_target_variant"],
                                         encoder="2d", conjunction_head=False,
                                         moon_target_source=st["moon_target_source"])
    if len(wk.files) != len(val_files):
        raise SystemExit("ABBRUCH: MOSAIC_DATA_EXCLUDE nimmt Val-Dateien heraus")
    val_cache = Path(DATA_DIR) / f".cache_{wk.key}.h5"
    if not val_cache.exists():
        raise SystemExit(f"ABBRUCH: Val-Cache {rel(val_cache)} fehlt (kein Neubau)")
    print(f"   Val-Cache {rel(val_cache)}, {len(val_files)} Dateien; lade ...", flush=True)
    dsv = corpus_dataset.MosaicDataset(str(DATA_DIR), files=val_files,
                                       value_target_variant=st["value_target_variant"], encoder="2d",
                                       conjunction_head=False,
                                       moon_target_source=st["moon_target_source"])
    if getattr(dsv, "margin_eff_final", None) is None:
        raise SystemExit("ABBRUCH: Val-Datensatz ohne margin_eff_final")
    print(f"   {len(dsv):,} Zeilen geladen ({time.monotonic() - t0:.0f} s)", flush=True)

    from margin_dist import reconstruct_game_index
    rounds = dsv.rounds.view(-1).long().numpy()
    outcome = dsv.wdl_outcome.view(-1).float().numpy()
    m_star = dsv.margin_eff_final.view(-1).double().numpy()
    m_now_raw = dsv.margin_now.view(-1).double().numpy()
    m_now = np.round(m_now_raw)
    vw = (dsv.value_weights.view(-1).float().numpy() if dsv.value_weights is not None
          else np.ones(len(dsv), dtype=np.float32))
    gi_t = dsv.game_index if dsv.game_index is not None else reconstruct_game_index(
        dsv.rounds, dsv.margin_eff_final)
    gi = torch.as_tensor(gi_t).view(-1).long().numpy()
    j, sign, shift = round_margin_rows(gi, rounds, m_now_raw, m_star)
    n_rows = int(rounds.size)
    n_games = int(gi.max()) + 1 if n_rows else 0
    non_integer_m_now = int(np.sum(np.abs(m_now_raw - m_now) > 1e-6))
    print(f"   Partien (rekonstruiert, margin_dist.reconstruct_game_index) {n_games:,}; m_now nicht "
          f"ganzzahlig in {non_integer_m_now} Zeilen", flush=True)

    valid_row = np.isfinite(m_star) & (outcome >= 0)
    block_row = valid_row & (vw > 0)
    rest = m_star - m_now  # Rest-Margin bis Partie-Ende aus Sicht der Zeile

    # ---- Partie-Ebene: Rundenstarts ----
    grp = gi * 8 + rounds
    starts = np.flatnonzero(np.r_[True, grp[1:] != grp[:-1]])
    g_s, r_s = gi[starts], rounds[starts]
    # Feste Seite je Partie: Spieler am ersten Record der Partie (Vorzeichen von M* dort).
    first_of_game = np.flatnonzero(np.r_[True, gi[1:] != gi[:-1]])
    first_row = np.empty(n_games, dtype=np.int64)
    first_row[gi[first_of_game]] = first_of_game
    side_sign = np.where(np.sign(m_star) == np.sign(m_star[first_row[gi]]), 1.0, -1.0)

    per_round_game = {}
    corr_game = {}
    corr_row = {}
    game_round_margin = {}   # (Partie, Runde) -> Rundenmargin aus fester Seite
    game_rest_from = {}      # (Partie, Runde) -> Rest-Margin ab Rundenstart aus fester Seite
    for a in starts:
        g, r = int(gi[a]), int(rounds[a])
        if not np.isfinite(m_star[a]):
            continue
        game_rest_from[(g, r)] = side_sign[a] * rest[a]
        if j[a] >= 0:
            game_round_margin[(g, r)] = side_sign[a] * float(shift[a])
        elif r == N_ROUNDS:
            game_round_margin[(g, r)] = side_sign[a] * rest[a]
    # Kontrolle: Summe der Rundenmargins R1..R5 = M* - m_now(erster Record) je vollstaendiger Partie.
    tele_ok = tele_n = 0
    for g in range(n_games):
        if all((g, r) in game_round_margin for r in range(1, N_ROUNDS + 1)):
            tele_n += 1
            a = first_row[g]
            total = sum(game_round_margin[(g, r)] for r in range(1, N_ROUNDS + 1))
            tele_ok += int(abs(total - side_sign[a] * rest[a]) < 1e-6)
    print(f"   Kontrolle Teleskop: {tele_ok:,} von {tele_n:,} vollstaendigen Partien (R1-R5 mit "
          f"Rundenstart) summieren exakt auf M* - m_now(erster Record)", flush=True)

    for r in range(1, N_ROUNDS + 1):
        xs = [v for (g, rr), v in game_round_margin.items() if rr == r]
        per_round_game[f"R{r}"] = describe(xs)
        per_round_game[f"R{r}"]["clip_table_abs_gt_b"] = clip_fraction_table(xs)
        if r < N_ROUNDS:
            pairs = [(game_round_margin[(g, r)], game_rest_from[(g, r + 1)])
                     for (g, rr) in game_round_margin if rr == r and (g, r + 1) in game_rest_from]
            if pairs:
                x, y = np.array(pairs).T
                corr_game[f"R{r}"] = pearson_with_variance(x, y)
    # ---- Zeilen-Ebene: Rest der Runde ab dem Zustand (Stufe-1-Ziel) ----
    per_round_row = {}
    for r in range(1, N_ROUNDS + 1):
        sel = block_row & (rounds == r)
        if r < N_ROUNDS:
            has = sel & (j >= 0)
            x = shift[has].astype(np.float64)
            # Faltungsbauform: Rundenrest ab i (Sicht i) gegen s * Rest_j (Sicht i)
            y = sign[has] * rest[j[has]]
            ok = np.isfinite(y)
            corr_row[f"R{r}"] = pearson_with_variance(x[ok], y[ok])
            per_round_row[f"R{r}"] = describe(x)
            per_round_row[f"R{r}"]["n_rows_round"] = int(sel.sum())
            per_round_row[f"R{r}"]["n_rows_without_next_round"] = int((sel & (j < 0)).sum())
            per_round_row[f"R{r}"]["clip_table_abs_gt_b"] = clip_fraction_table(x)
            per_round_row[f"R{r}"]["smallest_bound_max_clip"] = smallest_symmetric_bound(x, args.max_clip)
            per_round_row[f"R{r}"]["identity_rest_eq_shift_plus_s_rest_j_max_abs_dev"] = float(
                np.nanmax(np.abs(rest[has] - (shift[has] + sign[has] * rest[j[has]]))) if has.any() else 0.0)
        else:
            per_round_row[f"R{r}"] = describe(rest[sel])
            per_round_row[f"R{r}"]["note"] = "R5: Rest bis Partie-Ende inklusive Endwertung (kein Block)"
        print(f"   R{r}: Zeilen {per_round_row[f'R{r}'].get('n', 0):,}, SD Zeile "
              f"{per_round_row[f'R{r}'].get('sd', float('nan')):.2f}, SD Partie "
              f"{per_round_game[f'R{r}'].get('sd', float('nan')):.2f}"
              + (f", r(Partie) {corr_game[f'R{r}']['pearson_r']:+.3f}, r(Zeile) "
                 f"{corr_row[f'R{r}']['pearson_r']:+.3f}" if r < N_ROUNDS else ""), flush=True)

    all_block_x = shift[block_row & (rounds <= 4) & (j >= 0)]
    proposal_bounds = {f"R{r}": per_round_row[f"R{r}"]["smallest_bound_max_clip"] for r in range(1, 5)}
    common = smallest_symmetric_bound(all_block_x, args.max_clip)
    worst = max(v for v in proposal_bounds.values() if v is not None)
    out = {
        "tool": "tools/probes/round_margin_distribution_count.py",
        "prereg": PREREG,
        "created": datetime.now().isoformat(timespec="seconds"),
        "val_list": args.val_list, "val_cache": rel(val_cache), "env": env_report,
        "train_manifest_for_env": args.train_manifest,
        "grundmenge": {
            "games": "Tessa-Val-Satz, 150 Dateien; Partien rekonstruiert mit "
                     "margin_dist.reconstruct_game_index (wie teacher_reference); Rundenmargin je "
                     "Partie, die den ersten Record der Runde r UND den der Runde r+1 traegt, M* "
                     "endlich; aus Sicht des Spielers am ersten Record der Partie (feste Seite)",
            "rows": "Zeilen der Runde r mit wdl_outcome >= 0, M* endlich, value_weights > 0 "
                    "(Blockgrundmenge von round_block_probe.py) und mit Folgerunde (j >= 0); aus "
                    "Sicht des Spielers der Zeile"},
        "einheit": "Punkte (ganze Punkte; m_now gerundet wie margin_dist/teacher_reference); "
                   "Pearson dimensionslos",
        "definition": {
            "round_rest_from_row": "shift_i = s * round(m_now_j) - round(m_now_i), j = erster Record "
                                   "der Runde r+1 derselben Partie, s = sign(M*_i) * sign(M*_j); "
                                   "identisch mit Spalte 1 von margin_form_teacher.teacher_reference "
                                   "(die Verschiebung, die teacher_next_round benutzt)",
            "round_margin_game": "shift am ersten Record der Runde r (ganze Runde); R5: M* - m_now am "
                                 "ersten Record von R5 (inklusive Endwertung)",
            "m_now": "corpus_dataset.margin_now_of_step: angezeigter Stand plus (MOSAIC_MARGIN_NOW_BOOKED=1) "
                     "gebuchte Abzuege der naechsten Rundenabrechnung",
            "rest_from_next_round": "M*_j - m_now_j am ersten Record der Runde r+1 (Partie: feste Seite; "
                                    "Zeile: s * Rest_j, Sicht der Zeile i)"},
        "n": {"val_rows": n_rows, "games_reconstructed": n_games,
              "telescoping_games_ok": tele_ok, "telescoping_games_complete": tele_n,
              "m_now_non_integer_rows": non_integer_m_now},
        "round_margin_per_game": per_round_game,
        "round_rest_from_row": per_round_row,
        "correlation_round_vs_rest_after_per_game": corr_game,
        "correlation_round_rest_vs_rest_after_per_row": corr_row,
        "proposal": {
            "max_clip": args.max_clip,
            "smallest_bound_per_round_rows": proposal_bounds,
            "smallest_bound_all_block_rows": common,
            "worst_round_bound": worst,
            "note": "Vorschlag, Festlegung durch den Koordinator: Bereich -b..b mit b = worst_round_bound "
                    "fuer alle vier Bloecke (eine Bauform, kein Rundenschalter), Klassen 2b+1"},
        "laufzeit": {**laufzeit_block(t0, cpu_start=c0, threads=torch.get_num_threads(), n_games=n_games),
                     "gebremst": True,
                     "gebremst_grund": "Nebenlast GPU-Training und CPU-Self-Play auf derselben Maschine"},
    }
    Path(args.out).parent.mkdir(parents=True, exist_ok=True)
    tmp = Path(str(args.out) + ".tmp")
    tmp.write_text(json.dumps(out, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    tmp.replace(args.out)
    print(f"Artefakt: {args.out} ({time.monotonic() - t0:.0f} s); Vorschlag Grenzen je Runde "
          f"{proposal_bounds}, gemeinsam {common}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
