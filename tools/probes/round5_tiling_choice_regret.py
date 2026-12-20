# -*- coding: utf-8 -*-
"""Vorpruefung Tiling-Wahl in Runde 5 gegen den wahren Endstand
(evaluations/PREREG_entity_g4_experiment_plan.md par.7 Nr. 9).

Frage: wie gut ordnet der Wertkopf des Netzes (g4-Erzeuger g3-b30, beide Seeds) die Abschluesse des
Tilings in RUNDE 5, gemessen am WAHREN eigenen Endstand jedes Abschlusses?

WAS GEMESSEN WIRD (und was nicht): im Spiel gilt S0 (`tiling_value_select`) nur in Runde 1-4
(`engine/src/self_play/tiling_step.rs:60`, `game_loop.rs:887`, `tiling_config_step.rs:19`); in Runde 5 greift
nur `round5_tiling_enumeration` (SR5, Wahl nach Endstand), sonst der Bestand. Die Sonde misst darum NUR den
Wertkopf in der Form, die S0 benutzt (`resolve_tiling_step_value_select`, tiling_resolve.rs:482/505), auf
Runde-5-Abschluessen; sie ist KEIN Abbild des Spielverhaltens in Runde 5.

BEWERTUNG je Abschluss (wie S0, `value_select_win_prob`, tiling_resolve.rs:374): Endzustand des Abschlusses
(`tiling_completion_states_json`, current_player = Besitzer), `features_for_net`, Netz-Wert `value[0]`,
wp = (v + 1) / 2; Wahl = hoechster Wert, bei Gleichstand der zuerst gefundene (`select_completion_by_value`,
tiling_enumeration.rs:214). Der Weg ueber Python: Zustand -> `state_json_to_exact_json` (Seed 0) ->
`net_heads_states_json_batch` (lib.rs:3060; liest `features_for_net` mit Layout und Formel des Netzes).

WAHRER ENDSTAND eines Abschlusses = `points` (Punktzuwachs des Tilings) + Endwertung des fertigen Bretts
(`end_scoring_from_state_json`, lib.rs:2119; dieselbe Rechnung wie
`tiling_enumeration::completion_final_score`, tiling_enumeration.rs:233). Nur die DIFFERENZ zwischen
Abschluessen DERSELBEN Stellung zaehlt (das eigene Tiling in Runde 5 haengt nicht vom Gegner ab).

GRUNDMENGE: Tiling-Beginne der Runde 5 (erster Record mit `state.phase == "tiling"` und `state.round == 5`
je (game_id, player)) aus der Dateiliste; EINHEIT: Stellung. Stellungen mit gerissener Aufzaehlung
(`budget_exhausted`/`cap_hit`) werden gezaehlt und ausgeschlossen, ebenso leere Aufzaehlungen.

Aufruf:
  python -X utf8 -u tools/probes/round5_tiling_choice_regret.py --max-states 3000 \\
      --out evaluations/artifacts/round5_tiling_choice_regret.json
"""
from __future__ import annotations

import argparse
import json
import math
import os
import random
import sys
import time
from pathlib import Path

# Hoechstens 6 Threads (Nutzer-Vorgabe, Nebenlast neben einem Training); VOR dem Import des Wheels setzen.
for _k in ("RAYON_NUM_THREADS", "OMP_NUM_THREADS", "ORT_NUM_THREADS"):
    os.environ.setdefault(_k, "6")

_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))

from corpus_io import load_records  # noqa: E402

DEFAULT_LIST = "data/window_entity_g3_val.txt"
DEFAULT_MODELS = ("models/alphazero_g3-b30s1_leafeu.onnx", "models/alphazero_g3-b30s2_leafeu.onnx")
DEFAULT_LABELS = ("s1", "s2")
PREREG = "PREREG_entity_g4_experiment_plan.md par.7 Nr. 9"


def read_file_list(list_path: Path) -> list[str]:
    out = []
    for line in Path(list_path).read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if line and not line.startswith("#"):
            out.append(line)
    return out


def is_round5_tiling(record: dict) -> bool:
    st = record.get("state") or {}
    return st.get("phase") == "tiling" and st.get("round") == 5


def select_round5_starts(records, seen: set | None = None):
    """Je (game_id, player) nur der ERSTE Runde-5-Tiling-Record (Tiling-Beginn)."""
    seen = seen if seen is not None else set()
    for r in records:
        if not is_round5_tiling(r):
            continue
        key = (r.get("game_id"), r.get("player"))
        if key in seen:
            continue
        seen.add(key)
        yield r


def average_ranks(xs):
    """Mittlere Raenge (Gleichstand = Mittel der belegten Raenge)."""
    order = sorted(range(len(xs)), key=lambda i: xs[i])
    ranks = [0.0] * len(xs)
    i = 0
    while i < len(order):
        j = i
        while j + 1 < len(order) and xs[order[j + 1]] == xs[order[i]]:
            j += 1
        mean_rank = (i + j) / 2.0 + 1.0
        for k in range(i, j + 1):
            ranks[order[k]] = mean_rank
        i = j + 1
    return ranks


def spearman(a, b):
    """Spearman-Korrelation; None, wenn eine Seite konstant ist oder n < 2."""
    if len(a) < 2:
        return None
    ra, rb = average_ranks(a), average_ranks(b)
    ma, mb = sum(ra) / len(ra), sum(rb) / len(rb)
    sa = math.sqrt(sum((x - ma) ** 2 for x in ra))
    sb = math.sqrt(sum((x - mb) ** 2 for x in rb))
    if sa == 0.0 or sb == 0.0:
        return None
    return sum((x - ma) * (y - mb) for x, y in zip(ra, rb)) / (sa * sb)


def board_summary(state: dict, pi: int) -> dict:
    """Lesbare Brettgroessen des Spielers `pi` aus dem Abschluss-Zustand: gelegte Steine (gefuellte Zellen der
    Kuppel), noch gefuellte Musterreihen (= nicht getilte), uebrige Bonuschips, Strafleistenlaenge."""
    p = state["players"][pi]
    cells = 0
    for row in p["dome_grid"]:
        for tile in row:
            if not tile:
                continue
            for sp in tile.get("spaces", []):
                if sp.get("filled") is not None:
                    cells += 1
    rows_left = sum(1 for pl in p["pattern_lines"] if pl.get("tiles"))
    return {"cells": cells, "rows_left": rows_left, "chips": len(p["bonus_chips"]), "floor": len(p["floor"])}


def collect_starts(files, max_states, seed, log=print):
    """Je Datei alle Runde-5-Tiling-Beginne; dann gleichmaessig ueber die Dateien auf `max_states` gekuerzt
    (Quote je Datei, feste Auswahl per `random.Random(seed)`). Rueckgabe: (Liste von Stellungen, Zaehler)."""
    rng = random.Random(seed)
    per_file = []
    n_records = 0
    for fi, path in enumerate(files, 1):
        recs = load_records(path)
        n_records += len(recs)
        starts = list(select_round5_starts(recs))
        per_file.append([(fi - 1, r["game_id"], r["player"], r["state"]) for r in starts])
        log(f"[{fi}/{len(files)}] {Path(path).name}: {len(starts)} Runde-5-Tiling-Beginne", flush=True)
    available = sum(len(x) for x in per_file)
    quota = max(1, math.ceil(max_states / max(1, len(files))))
    chosen = []
    for items in per_file:
        items = list(items)
        rng.shuffle(items)
        chosen.extend(items[:quota])
    if len(chosen) > max_states:
        rng.shuffle(chosen)
        chosen = chosen[:max_states]
    chosen.sort(key=lambda t: (t[0], str(t[1]), t[2]))
    return chosen, {"records_gesehen": n_records, "starts_verfuegbar": available, "quote_je_datei": quota}


def enumerate_position(mr, state: dict, pi: int):
    """Aufzaehlung + wahrer Endstand je Abschluss. Rueckgabe None-frei: dict mit Flags und Items."""
    out = json.loads(mr.tiling_completion_states_json(json.dumps(state), pi, None))
    tile_ids = state["scoring_tile_ids"]
    items = []
    for it in out["items"]:
        sj = json.dumps(it["state"])
        es = json.loads(mr.end_scoring_from_state_json(sj, tile_ids))[f"player_{pi}"]["total"]
        items.append({
            "points": it["points"],
            "end_score": it["points"] + es,
            "board": board_summary(it["state"], pi),
            "exact": None,
            "_state_json": sj,
        })
    return {"completions": out["completions"], "budget_exhausted": out["budget_exhausted"],
            "cap_hit": out["cap_hit"], "items": items}


def attach_net_values(mr, positions, models, labels):
    """Je Netz der Wert `value[0]` (Roh) und wp = (v + 1) / 2 je Abschluss (current_player = Besitzer, also
    kein Spiegeln wie in `value_select_win_prob`). Die Zustaende werden EINMAL ins exakte Format gebracht."""
    flat = []
    for pos in positions:
        for it in pos["items"]:
            flat.append(mr.state_json_to_exact_json(it["_state_json"], 0))
    for model, label in zip(models, labels):
        heads = mr.net_heads_states_json_batch(flat, str(model))
        k = 0
        for pos in positions:
            for it in pos["items"]:
                cp, v = heads[k][0], heads[k][1]
                it.setdefault("net", {})[label] = {"v": v, "wp": (v + 1.0) / 2.0, "cp": cp}
                k += 1


def evaluate_position(pos, pi, label):
    """Kennzahlen EINER Stellung fuer ein Netz."""
    items = pos["items"]
    ends = [it["end_score"] for it in items]
    wps = [it["net"][label]["wp"] for it in items]
    best_end = max(ends)
    fav = 0
    for i, w in enumerate(wps):
        if w > wps[fav]:
            fav = i  # Gleichstand: der zuerst gefundene bleibt (wie `select_completion_by_value`)
    real_choice = len(set(ends)) > 1
    loss = best_end - ends[fav]
    best_idx = next(i for i, e in enumerate(ends) if e == best_end)
    b_fav, b_best = items[fav]["board"], items[best_idx]["board"]
    return {
        "n_comp": len(items), "real_choice": real_choice, "loss": loss, "fav_is_best": loss == 0,
        "spearman": spearman(wps, ends) if real_choice else None,
        "wp_range": max(wps) - min(wps), "distinct_wp": len(set(wps)),
        "d_cells": b_fav["cells"] - b_best["cells"], "d_rows_left": b_fav["rows_left"] - b_best["rows_left"],
        "d_chips": b_fav["chips"] - b_best["chips"],
        "best_end": best_end, "fav_end": ends[fav],
    }


def pct(xs, q):
    if not xs:
        return None
    s = sorted(xs)
    k = (len(s) - 1) * q
    lo, hi = math.floor(k), math.ceil(k)
    return s[lo] + (s[hi] - s[lo]) * (k - lo)


def mean(xs):
    return sum(xs) / len(xs) if xs else None


def median(xs):
    return pct(xs, 0.5)


def file_bootstrap_ci(rows, value_fn, draws, seed):
    """Datei-Bootstrap fuer das Mittel von `value_fn(row)` ueber die Zeilen (Verhaeltnis Summe/Zahl je
    gezogener Dateimenge; Zeilen tragen `file`). 95-%-Perzentil-Intervall."""
    by_file: dict = {}
    for r in rows:
        by_file.setdefault(r["file"], []).append(value_fn(r))
    keys = sorted(by_file)
    if not keys:
        return None
    sums = {k: (sum(v), len(v)) for k, v in by_file.items()}
    rng = random.Random(seed)
    means = []
    for _ in range(draws):
        s = n = 0
        for _ in keys:
            a, c = sums[keys[rng.randrange(len(keys))]]
            s += a
            n += c
        if n:
            means.append(s / n)
    means.sort()
    return {"lo": pct(means, 0.025), "hi": pct(means, 0.975), "draws": draws, "dateien": len(keys)}


def summarize(rows, draws, seed):
    """`rows`: Liste von evaluate_position-Dicts plus `file`. Alle Anteile mit n = Stellungen."""
    n = len(rows)
    if n == 0:
        return {"n_stellungen": 0}
    choice = [r for r in rows if r["real_choice"]]
    losses = [r["loss"] for r in rows]
    closs = [r["loss"] for r in choice]
    sp = [r["spearman"] for r in choice if r["spearman"] is not None]
    lost = [r for r in rows if r["loss"] > 0]
    return {
        "n_stellungen": n,
        "abschluesse_je_stellung": {"median": median([r["n_comp"] for r in rows]),
                                    "p90": pct([r["n_comp"] for r in rows], 0.9),
                                    "max": max(r["n_comp"] for r in rows)},
        "anteil_echte_wahl": {"wert": len(choice) / n, "n": n, "zaehler": len(choice)},
        "favorit_ist_bestabschluss_bei_echter_wahl": {
            "wert": (sum(1 for r in choice if r["fav_is_best"]) / len(choice)) if choice else None,
            "n": len(choice)},
        "verlust_alle_stellungen": {
            "mittel": mean(losses), "ci95_datei_bootstrap": file_bootstrap_ci(rows, lambda r: r["loss"], draws, seed),
            "p90": pct(losses, 0.9), "max": max(losses),
            "anteil_ueber_0": sum(1 for x in losses if x > 0) / n,
            "anteil_ab_3": sum(1 for x in losses if x >= 3) / n, "n": n},
        "verlust_bei_echter_wahl": {
            "mittel": mean(closs),
            "ci95_datei_bootstrap": file_bootstrap_ci(choice, lambda r: r["loss"], draws, seed) if choice else None,
            "p90": pct(closs, 0.9), "max": max(closs) if closs else None,
            "anteil_ueber_0": (sum(1 for x in closs if x > 0) / len(closs)) if closs else None,
            "anteil_ab_3": (sum(1 for x in closs if x >= 3) / len(closs)) if closs else None, "n": len(choice)},
        "spearman_netzwert_gegen_endstand": {"mittel": mean(sp), "n_mit_wert": len(sp), "n_echte_wahl": len(choice),
                                             "n_ohne_streuung": len(choice) - len(sp)},
        "spannweite_netzwert_wp": {"median": median([r["wp_range"] for r in rows]),
                                   "p90": pct([r["wp_range"] for r in rows], 0.9),
                                   "anteil_alle_werte_gleich": sum(1 for r in rows if r["distinct_wp"] == 1) / n},
        "unterschied_favorit_minus_bestabschluss_nur_verlust_ueber_0": {
            "n": len(lost),
            "gelegte_steine_mittel": mean([r["d_cells"] for r in lost]),
            "gefuellte_reihen_uebrig_mittel": mean([r["d_rows_left"] for r in lost]),
            "uebrige_bonuschips_mittel": mean([r["d_chips"] for r in lost]),
        },
    }


def summarize_stock(rows, draws, seed):
    """Bestandswahl `best_first_step_round5` als Massstab: Verlust = bester Endstand (eigene Aufzaehlung)
    minus `bestand.final_score`; nur Stellungen mit Bestandswahl."""
    have = [r for r in rows if r["stock_loss"] is not None]
    n = len(have)
    if not n:
        return {"n_stellungen": 0}
    ls = [r["stock_loss"] for r in have]
    return {"n_stellungen_mit_bestandswahl": n, "n_gesamt": len(rows),
            "verlust_mittel": mean(ls),
            "ci95_datei_bootstrap": file_bootstrap_ci(have, lambda r: r["stock_loss"], draws, seed),
            "p90": pct(ls, 0.9), "max": max(ls),
            "anteil_ueber_0": sum(1 for x in ls if x > 0) / n, "anteil_ab_3": sum(1 for x in ls if x >= 3) / n}


def run_chunk(mr, chunk, models, labels, log):
    """Eine Stellungs-Charge: aufzaehlen, Endstand, Netzwerte (alle Netze), Bestandswahl."""
    positions = []
    excluded = {"gerissen_budget": 0, "gerissen_deckel": 0, "leer": 0}
    for (fidx, gid, pi, state) in chunk:
        pos = enumerate_position(mr, state, pi)
        pos.update({"file": fidx, "game_id": gid, "pi": pi})
        if pos["budget_exhausted"]:
            excluded["gerissen_budget"] += 1
        if pos["cap_hit"]:
            excluded["gerissen_deckel"] += 1
        if pos["budget_exhausted"] or pos["cap_hit"]:
            continue
        if not pos["items"]:
            excluded["leer"] += 1
            continue
        cmp_ = json.loads(mr.round5_enumeration_compare_from_json(json.dumps(state), pi, 1))
        pos["stock"] = cmp_["bestand"]
        pos["enum_final_score"] = cmp_["enumeration"]["final_score"]
        positions.append(pos)
    if positions:
        attach_net_values(mr, positions, models, labels)
    return positions, excluded


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--file-list", default=DEFAULT_LIST)
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--models", nargs=2, default=list(DEFAULT_MODELS))
    ap.add_argument("--labels", nargs=2, default=list(DEFAULT_LABELS))
    ap.add_argument("--max-states", type=int, default=3000)
    ap.add_argument("--seed", type=int, default=20261220, help="Auswahl der Stellungen")
    ap.add_argument("--bootstrap-seed", type=int, default=20261201)
    ap.add_argument("--bootstrap-draws", type=int, default=1000)
    ap.add_argument("--chunk", type=int, default=100, help="Stellungen je Netz-Charge")
    ap.add_argument("--out", default="evaluations/artifacts/round5_tiling_choice_regret.json")
    args = ap.parse_args(argv)

    import mosaic_rust as mr

    for m in args.models:
        if not Path(m).exists():
            raise SystemExit(f"Modell fehlt: {m}")
    t0 = time.perf_counter()
    c0 = time.process_time()
    names = read_file_list(Path(args.file_list))
    files = [Path(args.data_dir) / n for n in names]
    print(f"{len(files)} Dateien aus {args.file_list}; Modelle {args.models}", flush=True)
    chosen, counts = collect_starts(files, args.max_states, args.seed)
    print(f"{len(chosen)} Stellungen gewaehlt (verfuegbar {counts['starts_verfuegbar']})", flush=True)

    labels = list(args.labels)
    rows_by_net = {lb: [] for lb in labels}
    stock_rows = []
    excluded = {"gerissen_budget": 0, "gerissen_deckel": 0, "leer": 0}
    mismatch_enum = 0
    n_used = 0
    for ci in range(0, len(chosen), args.chunk):
        positions, ex = run_chunk(mr, chosen[ci:ci + args.chunk], args.models, labels, print)
        for k in excluded:
            excluded[k] += ex[k]
        for pos in positions:
            n_used += 1
            best_end = max(it["end_score"] for it in pos["items"])
            if pos["enum_final_score"] != best_end:
                mismatch_enum += 1
            st = pos["stock"]
            stock_loss = (best_end - st["final_score"]) if st["has_choice"] else None
            stock_rows.append({"file": pos["file"], "stock_loss": stock_loss})
            for lb in labels:
                r = evaluate_position(pos, pos["pi"], lb)
                r["file"] = pos["file"]
                r["stock_loss"] = stock_loss
                rows_by_net[lb].append(r)
        print(f"{min(ci + args.chunk, len(chosen))}/{len(chosen)} Stellungen gerechnet, verwendet {n_used}, "
              f"ausgeschlossen {excluded}", flush=True)

    results = {}
    for lb in labels:
        results[lb] = summarize(rows_by_net[lb], args.bootstrap_draws, args.bootstrap_seed)
        sub = [r for r in rows_by_net[lb] if r["stock_loss"] is not None]
        results[lb]["verlust_auf_teilmenge_mit_bestandswahl"] = {
            "n": len(sub), "mittel": mean([r["loss"] for r in sub])}
    pooled = [r for lb in labels for r in rows_by_net[lb]]
    results["gepoolt"] = summarize(pooled, args.bootstrap_draws, args.bootstrap_seed)
    results["gepoolt"]["hinweis"] = "beide Netze untereinander gelegt: n = 2 x Stellungen, gleiche Stellungen doppelt"
    results["bestandswahl_best_first_step_round5"] = summarize_stock(stock_rows, args.bootstrap_draws,
                                                                      args.bootstrap_seed)

    wall = time.perf_counter() - t0
    result = {
        "tool": "round5_tiling_choice_regret",
        "prereg": PREREG,
        "args": vars(args),
        "grundmenge": "Tiling-Beginne der Runde 5 (erster Tiling-Record je (game_id, player), state.round == 5) "
                      "aus der Dateiliste; Partien vom g3-Erzeuger g2-b90, NICHT von g3-b30",
        "einheit": "Stellung; Verlust in Punkten Endstand (points + Endwertung des Abschlusses)",
        "zaehler": {**counts, "stellungen_gewaehlt": len(chosen), "stellungen_verwendet": n_used,
                    "ausgeschlossen": excluded,
                    "enum_best_ungleich_compare_binding": mismatch_enum},
        "bewertung": "S0-Form: value[0] des Netzes auf dem Abschluss-Endzustand, wp = (v+1)/2, Gleichstand = "
                     "zuerst gefundener; im Spiel gilt S0 nur in Runde 1-4 (tiling_step.rs:60)",
        "results": results,
        "laufzeit": {"wanduhr_s": wall, "cpu_s": time.process_time() - c0,
                     "threads": int(os.environ.get("RAYON_NUM_THREADS", "6")),
                     "s_je_partie": None, "hinweis": "GEBREMST, lief neben dem Training g3-b31"},
    }
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding="utf-8")
    print(f"Artefakt: {out}  (Wanduhr {wall:.0f} s)", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
