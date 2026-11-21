"""Vorpruefung fuer Hebel B: spielt Tessa mit vielen Sims anders als mit 400?

Vorregistriert in evaluations/PREREG_deep_search_disagreement_precheck.md (par.4-6).

Je Zustand aus frozen_v3 (Drafting, Runden 1-4, dieselben Ausschluesse wie
tools/build_frozen_oracle_labels.py) laufen bis zu fuenf Suchen mit Tessa-Modell und
Tessa-Spec, ohne Wurzelrauschen:

  O     tiefe Suche (--deep-sims), Seed = SHA-256 des Zustands (wie die Bestands-Orakel)
  O'    tiefe Suche, gesalzener Seed, nur Teilmenge --floor-n (Rauschboden der tiefen Suche)
  S     Normalsuche (--base-sims), Seed wie O (dieselbe Determinisierung)
  S'    Normalsuche, gesalzener Seed (Rauschboden der Normalsuche)
  S_rep Normalsuche, Seed wie O, Teilmenge --check-n (Gegenprobe b: Determinismus)

Gegenprobe c (Spec wirkt) laeuft als Kindprozess OHNE Spec auf der --check-n-Teilmenge,
weil mehrere Suchknoepfe ihren Env-Wert in einem OnceLock cachen (ein Prozess = eine Spec,
siehe tools/oracle_metrics.py `_apply_spec_env`).

Zug = der von der Suche GEWAEHLTE Zug (`chosen`, Gumbel nach completed-Q), also der Zug, den
Self-Play spielen wuerde. Identitaet ueber `neural_net.action_to_id`. Regret eines Zuges m im
Baum O: q_O(gewaehlt_O) - q_O(m), mit `mcts_q`, Einheit Gewinnerwartung des Spielers am Zug.
Zuege ohne `mcts_q` in O zaehlen als eigener Ausschlussgrund.

Parallel ueber --workers Prozesse; jeder Zustand hat seinen festen Seed, die Reihenfolge der
Abarbeitung aendert also kein Ergebnis.

Aufruf (Rauchtest):
    python -X utf8 -u tools/probes/deep_search_disagreement_probe.py --limit 24 --floor-n 12 --check-n 6 --deep-sims 800 --out evaluations/artifacts/deep_search_disagreement_smoke.json
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import multiprocessing as mp
import os
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
TOOLS = os.path.join(ROOT, "tools")
sys.path.insert(0, os.path.join(ROOT, "engine", "py"))
sys.path.insert(0, TOOLS)
sys.path.insert(0, ROOT)

PREREG = "evaluations/PREREG_deep_search_disagreement_precheck.md"
NOTABLE_REGRET = 0.02


def state_seed(state: dict, salt: int = 0) -> int:
    """Salz 0: identisch zu build_frozen_oracle_labels.state_seed (Bestands-Orakel)."""
    text = json.dumps(state, sort_keys=True, ensure_ascii=True)
    if salt:
        text += f"|salt={salt}"
    h = hashlib.sha256(text.encode("utf-8")).digest()
    return int.from_bytes(h[:8], "big") & 0x7FFFFFFFFFFFFFFF


def eligible_records(records: list[dict]) -> tuple[list[tuple[int, dict]], dict]:
    """Ausschluesse wie tools/build_frozen_oracle_labels.py main(), plus Runde 5."""
    out, counts = [], {"nicht_drafting": 0, "startplatzierung": 0, "pending_rotation": 0, "runde_5": 0}
    for idx, rec in enumerate(records):
        st = rec["state"]
        if st.get("phase") != "drafting":
            counts["nicht_drafting"] += 1
        elif any(not p["start_placed"] for p in st["players"]):
            counts["startplatzierung"] += 1
        elif set(a.get("type") for a in rec["valid_actions"]) == {"choose_dome_rotation"}:
            counts["pending_rotation"] += 1
        elif int(rec["round"]) >= 5:
            counts["runde_5"] += 1
        else:
            out.append((idx, rec))
    return out, counts


# ── Worker ────────────────────────────────────────────────────────────────────

_W = {}


def _worker_init(spec_path: str | None, model_path: str):
    if spec_path:
        from spec_env import apply_spec_env
        bericht = apply_spec_env(spec_path)
        if bericht["unbekannt"]:
            raise SystemExit(f"Spec-Felder ohne Env-Knopf: {bericht['unbekannt']}")
    import mosaic_rust  # erst NACH der Spec (OnceLock-Getter)
    _W["rust"] = mosaic_rust
    _W["model"] = model_path


def _worker_search(task):
    sims, c_puct, states_json, seeds = task
    c0 = time.process_time()
    raw = _W["rust"].net_search_states_json_batch(states_json, _W["model"], sims, c_puct, seeds)
    return raw, time.process_time() - c0


def summarize_result(raw: str, valid_actions: list[dict]) -> dict:
    from neural_net import action_to_id
    res = json.loads(raw)
    moves = res.get("moves") or []
    q, visits, chosen = {}, {}, None
    for m in moves:
        act = m.get("action")
        if act is None:
            continue
        mid = action_to_id(act)
        if m.get("mcts_q") is not None:
            q[mid] = float(m["mcts_q"])
        visits[mid] = int(m.get("mcts_visits") or 0)
        if m.get("chosen"):
            chosen = mid
    return {"chosen": chosen, "q": q, "visits": visits,
            "num_actions": res.get("num_actions"), "recorded_n": len(valid_actions),
            "root_value": res.get("root_value")}


def run_phase(pool, name, items, sims, c_puct, salt, chunk, cpu_acc):
    """items: Liste (record_index, rec). Gibt {record_index: summary} zurueck."""
    tasks, keys = [], []
    for s in range(0, len(items), chunk):
        part = items[s:s + chunk]
        tasks.append((sims, c_puct, [json.dumps(r["state"]) for _, r in part],
                      [state_seed(r["state"], salt) for _, r in part]))
        keys.append(part)
    out, done, t0 = {}, 0, time.monotonic()
    print(f"[{name}] {len(items)} Zustaende @{sims} Sims, Salz {salt}, {len(tasks)} Pakete", flush=True)
    for part, (raws, cpu) in zip(keys, pool.imap(_worker_search, tasks)):
        cpu_acc[0] += cpu
        for (idx, rec), raw in zip(part, raws):
            out[idx] = summarize_result(raw, rec["valid_actions"])
        done += len(part)
        el = time.monotonic() - t0
        print(f"[{name}] {done}/{len(items)}  {el:.0f}s  {done / el if el else 0:.2f} Zustaende/s", flush=True)
    return out, round(time.monotonic() - t0, 1)


# ── Auswertung ────────────────────────────────────────────────────────────────

def regret(oracle: dict, move) -> float | None:
    top = oracle["chosen"]
    if top is None or move is None or top not in oracle["q"] or move not in oracle["q"]:
        return None
    return oracle["q"][top] - oracle["q"][move]


def bootstrap_ci(values: list[float], n_boot: int, seed: int) -> list[float] | None:
    import numpy as np
    if len(values) < 3:
        return None
    rng = np.random.default_rng(seed)
    a = np.asarray(values, dtype=float)
    means = a[rng.integers(0, len(a), size=(n_boot, len(a)))].mean(axis=1)
    return [float(np.quantile(means, 0.025)), float(np.quantile(means, 0.975))]


def block(rows: list[dict], n_boot: int, seed: int, grundmenge: str) -> dict:
    import numpy as np
    out = {"n": len(rows), "grundmenge": grundmenge}
    if not rows:
        return out
    d = [float(r["s_ne_o"]) for r in rows if r["s_ne_o"] is not None]
    reg = [r["regret_s"] for r in rows if r["regret_s"] is not None]
    out.update({
        "D_s400_ungleich_orakel": float(np.mean(d)) if d else None,
        "D_ci95": bootstrap_ci(d, n_boot, seed),
        "R_mittel_regret_s400": float(np.mean(reg)) if reg else None,
        "R_ci95": bootstrap_ci(reg, n_boot, seed + 1),
        "n_regret": len(reg),
        "n_regret_nicht_im_orakelbaum": sum(1 for r in rows if r["s_ne_o"] is not None and r["regret_s"] is None),
        "anteil_regret_ge_0_02": float(np.mean([x >= NOTABLE_REGRET for x in reg])) if reg else None,
    })
    d400 = [float(r["s_ne_s2"]) for r in rows if r.get("s_ne_s2") is not None]
    if d400:
        out["D_400_s400_gegen_s400_gesalzen"] = float(np.mean(d400))
        out["D_400_ci95"] = bootstrap_ci(d400, n_boot, seed + 2)
    fl = [r for r in rows if r.get("o2_ne_o") is not None]
    if fl:
        dd = [float(r["s_ne_o"]) - float(r["o2_ne_o"]) for r in fl if r["s_ne_o"] is not None]
        rr = [r["regret_s"] - r["regret_o2"] for r in fl
              if r["regret_s"] is not None and r["regret_o2"] is not None]
        out["rauschboden"] = {
            "n": len(fl),
            "grundmenge": "Teilmenge mit O' (gemeinsame Zustaende)",
            "D_floor_orakel_gesalzen_ungleich_orakel": float(np.mean([float(r["o2_ne_o"]) for r in fl])),
            "R_floor_mittel_regret_o_gesalzen": (float(np.mean([r["regret_o2"] for r in fl if r["regret_o2"] is not None]))
                                                 if any(r["regret_o2"] is not None for r in fl) else None),
            "D_auf_teilmenge": float(np.mean([float(r["s_ne_o"]) for r in fl if r["s_ne_o"] is not None])),
            "dD_ueberschuss": float(np.mean(dd)) if dd else None,
            "dD_ci95": bootstrap_ci(dd, n_boot, seed + 3),
            "n_dD": len(dd),
            "dR_ueberschuss": float(np.mean(rr)) if rr else None,
            "dR_ci95": bootstrap_ci(rr, n_boot, seed + 4),
            "n_dR": len(rr),
        }
    return out


def reading(pooled: dict) -> dict:
    fl = pooled.get("rauschboden") or {}
    dd, dr = fl.get("dD_ci95"), fl.get("dR_ci95")
    if not dd or not dr:
        return {"verdikt": "NICHT LESBAR", "grund": "Rauschboden fehlt"}
    lo_d, lo_r = dd[0], dr[0]
    if lo_d >= 0.10 and lo_r >= 0.005:
        v = "GO"
    elif lo_d < 0.03 or lo_r < 0.002:
        v = "STOP"
    else:
        v = "NUTZER-ENTSCHEID"
    return {"verdikt": v, "untere_grenze_dD": lo_d, "untere_grenze_dR": lo_r,
            "regel": "par.6: GO bei dD>=0,10 UND dR>=0,005; STOP bei dD<0,03 ODER dR<0,002"}


# ── Hauptteil ─────────────────────────────────────────────────────────────────

def parse_args(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--set", dest="set_pkl", default="evaluations/frozen_eval_set_v3.pkl")
    ap.add_argument("--model", default="models/frozen_champions/v35-b16/model.onnx")
    ap.add_argument("--spec", default="models/frozen_champions/v35-b16/spec.json")
    ap.add_argument("--deep-sims", type=int, default=5000)
    ap.add_argument("--base-sims", type=int, default=400)
    ap.add_argument("--c-puct", type=float, default=1.5)
    ap.add_argument("--floor-n", type=int, default=300)
    ap.add_argument("--check-n", type=int, default=50)
    ap.add_argument("--seed", type=int, default=20261121, help="Auszug der Teilmengen und Bootstrap")
    ap.add_argument("--n-boot", type=int, default=2000)
    ap.add_argument("--workers", type=int, default=6)
    ap.add_argument("--chunk", type=int, default=4)
    ap.add_argument("--limit", type=int, default=0, help="nur die ersten N Zustaende (Rauchtest)")
    ap.add_argument("--out", default="evaluations/artifacts/deep_search_disagreement_precheck.json")
    ap.add_argument("--nospec-child", default=None, help=argparse.SUPPRESS)
    ap.add_argument("--base-from", default=None,
                    help="Zusatzarm par.4b: Artefakt des Hauptlaufs; dann laufen NUR O_rt und O_rt' "
                         "mit --deep-spec, S400/O/O' kommen aus dem Artefakt")
    ap.add_argument("--deep-spec", default="models/v35-b16_rt_leaf_on.spec.json",
                    help="Spec der tiefen Suche im Zusatzarm (Tessa-Spec plus round_transition_leaf: 1)")
    return ap.parse_args(argv)


def load_items(args):
    from corpus_io import load_records
    frozen = load_records(os.path.join(ROOT, args.set_pkl))
    items, counts = eligible_records(frozen["records"])
    if args.limit:
        items = items[:args.limit]
    return frozen, items, counts


def stratified_subset(items, n, seed):
    import numpy as np
    rng = np.random.default_rng(seed)
    by_round = {}
    for it in items:
        by_round.setdefault(int(it[1]["round"]), []).append(it)
    if n >= len(items):
        return list(items)
    picked = []
    for rd, its in sorted(by_round.items()):
        k = round(n * len(its) / len(items))
        sel = rng.choice(len(its), size=min(k, len(its)), replace=False)
        picked += [its[i] for i in sorted(sel)]
    return picked


def child_nospec(args):
    """Gegenprobe c: Normalsuche OHNE Spec auf der Check-Teilmenge, Ergebnis als JSON."""
    _, items, _ = load_items(args)
    check = stratified_subset(items, args.check_n, args.seed + 7)
    cpu = [0.0]
    with mp.get_context("spawn").Pool(args.workers, _worker_init, (None, os.path.join(ROOT, args.model))) as pool:
        res, _ = run_phase(pool, "c ohne Spec", check, args.base_sims, args.c_puct, 0, args.chunk, cpu)
    with open(args.nospec_child, "w", encoding="utf-8") as f:
        json.dump({str(k): {"chosen": v["chosen"], "visits": {str(a): b for a, b in v["visits"].items()}}
                   for k, v in res.items()}, f)


def main(argv=None):
    args = parse_args(argv)
    if args.nospec_child:
        child_nospec(args)
        return
    if args.base_from:
        main_rt(args)
        return
    from runtime_block import laufzeit_block

    wall0, cpu_main0 = time.monotonic(), time.process_time()
    frozen, items, counts = load_items(args)
    print(f"[b-pre] {len(items)} Zustaende (Ausschluesse {counts}), Modell {args.model}, "
          f"Spec {args.spec}, {args.workers} Worker", flush=True)
    floor_items = stratified_subset(items, args.floor_n, args.seed)
    check_items = stratified_subset(items, args.check_n, args.seed + 7)
    model = os.path.join(ROOT, args.model)
    spec = os.path.join(ROOT, args.spec) if args.spec else None
    cpu = [0.0]
    phases_s = {}
    with mp.get_context("spawn").Pool(args.workers, _worker_init, (spec, model)) as pool:
        S, phases_s["S"] = run_phase(pool, "S", items, args.base_sims, args.c_puct, 0, args.chunk, cpu)
        S2, phases_s["S_gesalzen"] = run_phase(pool, "S'", items, args.base_sims, args.c_puct, 1, args.chunk, cpu)
        Srep, phases_s["S_rep"] = run_phase(pool, "S_rep", check_items, args.base_sims, args.c_puct, 0, args.chunk, cpu)
        O, phases_s["O"] = run_phase(pool, "O", items, args.deep_sims, args.c_puct, 0, args.chunk, cpu)
        O2, phases_s["O_gesalzen"] = run_phase(pool, "O'", floor_items, args.deep_sims, args.c_puct, 1, args.chunk, cpu)

    # Gegenprobe c im Kindprozess (eigene Umgebung ohne Spec-Knoepfe)
    tmp = os.path.splitext(os.path.join(ROOT, args.out))[0] + "_nospec_tmp.json"
    env = {k: v for k, v in os.environ.items() if not k.startswith("MOSAIC_")}
    t_c = time.monotonic()
    child = [sys.executable, "-X", "utf8", "-u", os.path.abspath(__file__), "--nospec-child", tmp,
             "--set", args.set_pkl, "--model", args.model, "--base-sims", str(args.base_sims),
             "--c-puct", str(args.c_puct), "--check-n", str(args.check_n), "--seed", str(args.seed),
             "--workers", str(args.workers), "--chunk", str(args.chunk), "--limit", str(args.limit)]
    rc = subprocess.run(child, cwd=ROOT, env=env).returncode
    phases_s["c_ohne_spec"] = round(time.monotonic() - t_c, 1)
    nospec = json.load(open(tmp, encoding="utf-8")) if rc == 0 and os.path.exists(tmp) else None
    if os.path.exists(tmp):
        os.remove(tmp)

    rows = []
    for idx, rec in items:
        o, s = O[idx], S[idx]
        row = {"record_index": idx, "round": int(rec["round"]),
               "o_chosen": o["chosen"], "s_chosen": s["chosen"],
               "s_ne_o": (None if o["chosen"] is None or s["chosen"] is None else s["chosen"] != o["chosen"]),
               "regret_s": regret(o, s["chosen"]),
               "s_ne_s2": (None if S2[idx]["chosen"] is None or s["chosen"] is None
                           else s["chosen"] != S2[idx]["chosen"]),
               "mismatch_o": o["num_actions"] != o["recorded_n"],
               "o_root_value": o["root_value"], "s_root_value": s["root_value"]}
        if idx in O2:
            o2 = O2[idx]
            row["o2_ne_o"] = None if o2["chosen"] is None or o["chosen"] is None else o2["chosen"] != o["chosen"]
            row["regret_o2"] = regret(o, o2["chosen"])
        rows.append(row)

    by_round = {str(rd): block([r for r in rows if r["round"] == rd], args.n_boot, args.seed + 10 * rd,
                               f"frozen_v3, Drafting-Zustaende Runde {rd}") for rd in range(1, 5)}
    pooled = block(rows, args.n_boot, args.seed, "frozen_v3, Drafting-Zustaende Runden 1-4")

    rep_same = [Srep[i]["chosen"] == S[i]["chosen"] and Srep[i]["visits"] == S[i]["visits"] for i in Srep]
    if nospec is not None:
        diff = [str(nospec[str(i)]["chosen"]) != str(S[i]["chosen"])
                or {str(a): b for a, b in S[i]["visits"].items()} != nospec[str(i)]["visits"]
                for i in Srep if str(i) in nospec]
    else:
        diff = None
    checks = {
        "a_root_candidates_mismatch_O": sum(r["mismatch_o"] for r in rows),
        "a_gruen": sum(r["mismatch_o"] for r in rows) == 0,
        "b_determinismus_n": len(rep_same),
        "b_identisch": sum(rep_same),
        "b_gruen": bool(rep_same) and all(rep_same),
        "c_spec_wirkt_n": len(diff) if diff is not None else 0,
        "c_zustaende_mit_unterschied": sum(diff) if diff is not None else None,
        "c_gruen": bool(diff) and any(diff),
        "c_kindprozess_rc": rc,
    }
    lz = laufzeit_block(wall0, cpu_start=cpu_main0, threads=args.workers,
                        n_units=len(items), unit="zustand")
    lz["cpu_s"] = round(lz.get("cpu_s", 0.0) + cpu[0], 1)
    lz["hinweis"] = ("threads = Worker-Prozesse; cpu_s = Hauptprozess plus Summe der Worker-process_time, "
                     "ohne Kindprozess der Gegenprobe c")
    lz["phasen_wanduhr_s"] = phases_s

    out = {
        "prereg": PREREG,
        "args": vars(args),
        "frozen_version": frozen.get("version"),
        "ausschluesse": counts,
        "n_zustaende": len(items),
        "n_rauschboden": len(floor_items),
        "n_check": len(check_items),
        "gegenproben": checks,
        "gepoolt_r1_4": pooled,
        "je_runde": by_round,
        "leseregel": reading(pooled),
        "standard_kennzahlen": {"entfallen": "alle sechs: keine Partien, nur einzelne Zustaende (par.4)"},
        "laufzeit": lz,
        "zeilen": rows,
    }
    path = os.path.join(ROOT, args.out)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        json.dump(out, f, ensure_ascii=False, indent=1)
    print(json.dumps({k: out[k] for k in ("gegenproben", "leseregel")}, ensure_ascii=False, indent=1), flush=True)
    print(json.dumps(pooled, ensure_ascii=False, indent=1), flush=True)
    print(f"[b-pre] geschrieben: {args.out}  ({lz})", flush=True)


def main_rt(args):
    """Zusatzarm par.4b: Lehrer mit `round_transition_leaf = 1`, gegen S400 des Hauptlaufs."""
    import numpy as np
    from runtime_block import laufzeit_block
    wall0, cpu_main0 = time.monotonic(), time.process_time()
    base = json.load(open(os.path.join(ROOT, args.base_from), encoding="utf-8"))
    base_rows = {r["record_index"]: r for r in base["zeilen"]}
    frozen, items, counts = load_items(args)
    if args.limit == 0 and len(items) != base["n_zustaende"]:
        raise SystemExit(f"Grundmenge {len(items)} passt nicht zum Hauptlauf ({base['n_zustaende']})")
    floor_items = stratified_subset(items, args.floor_n, args.seed)
    floor_base = {i for i, r in base_rows.items() if r.get("o2_ne_o") is not None}
    if args.limit == 0 and {i for i, _ in floor_items} != floor_base:
        raise SystemExit("Rauschboden-Teilmenge weicht vom Hauptlauf ab")
    model = os.path.join(ROOT, args.model)
    spec = os.path.join(ROOT, args.deep_spec)
    print(f"[b-rt] {len(items)} Zustaende, Lehrer-Spec {args.deep_spec}, Basis {args.base_from}", flush=True)
    cpu = [0.0]
    phases_s = {}
    with mp.get_context("spawn").Pool(args.workers, _worker_init, (spec, model)) as pool:
        O, phases_s["O_rt"] = run_phase(pool, "O_rt", items, args.deep_sims, args.c_puct, 0, args.chunk, cpu)
        O2, phases_s["O_rt_gesalzen"] = run_phase(pool, "O_rt'", floor_items, args.deep_sims, args.c_puct, 1,
                                                  args.chunk, cpu)
    rows = []
    for idx, rec in items:
        b, o = base_rows[idx], O[idx]
        s_ch, o0 = b["s_chosen"], b["o_chosen"]
        row = {"record_index": idx, "round": int(rec["round"]), "ort_chosen": o["chosen"],
               "s_ne_o": None if o["chosen"] is None or s_ch is None else s_ch != o["chosen"],
               "regret_s": regret(o, s_ch),
               "k_ort_ne_o": None if o["chosen"] is None or o0 is None else o["chosen"] != o0,
               "mismatch_o": o["num_actions"] != o["recorded_n"], "o_root_value": o["root_value"]}
        if idx in O2:
            o2 = O2[idx]
            row["o2_ne_o"] = None if o2["chosen"] is None or o["chosen"] is None else o2["chosen"] != o["chosen"]
            row["regret_o2"] = regret(o, o2["chosen"])
            row["base_o2_ne_o"] = b.get("o2_ne_o")
        rows.append(row)
    by_round = {str(rd): block([r for r in rows if r["round"] == rd], args.n_boot, args.seed + 10 * rd,
                               f"frozen_v3, Drafting-Zustaende Runde {rd}, Lehrer mit round_transition_leaf=1")
                for rd in range(1, 5)}
    pooled = block(rows, args.n_boot, args.seed, "frozen_v3, Drafting-Zustaende Runden 1-4, Lehrer mit round_transition_leaf=1")
    k_all = [float(r["k_ort_ne_o"]) for r in rows if r["k_ort_ne_o"] is not None]
    kf = [r for r in rows if r.get("base_o2_ne_o") is not None and r["k_ort_ne_o"] is not None]
    k_minus_floor = [float(r["k_ort_ne_o"]) - float(r["base_o2_ne_o"]) for r in kf]
    k_block = {
        "K_ort_ungleich_o": float(np.mean(k_all)) if k_all else None, "n": len(k_all),
        "K_ci95": bootstrap_ci(k_all, args.n_boot, args.seed + 5),
        "K_minus_D_floor": float(np.mean(k_minus_floor)) if k_minus_floor else None,
        "K_minus_D_floor_ci95": bootstrap_ci(k_minus_floor, args.n_boot, args.seed + 6),
        "n_teilmenge": len(kf),
        "einheit": "Zug-Anteil; Boden D_floor = O' gegen O aus dem Hauptlauf",
    }
    lese = reading(pooled)
    if lese["verdikt"] == "GO":
        lo = (k_block["K_minus_D_floor_ci95"] or [0])[0]
        if not lo > 0:
            lese = dict(lese, verdikt="NUTZER-ENTSCHEID", grund="GO ueber dD/dR, aber K nicht ueber Boden (par.4b)")
    checks = {
        "a_root_candidates_mismatch_O_rt": sum(r["mismatch_o"] for r in rows),
        "a_gruen": sum(r["mismatch_o"] for r in rows) == 0,
        "knopf_wirkt_zustaende_mit_anderem_zug": sum(1 for r in rows if r["k_ort_ne_o"]),
        "knopf_wirkt_gruen": any(r["k_ort_ne_o"] for r in rows),
    }
    lz = laufzeit_block(wall0, cpu_start=cpu_main0, threads=args.workers, n_units=len(items), unit="zustand")
    lz["cpu_s"] = round(lz.get("cpu_s", 0.0) + cpu[0], 1)
    lz["hinweis"] = "threads = Worker-Prozesse; cpu_s = Hauptprozess plus Summe der Worker-process_time"
    lz["phasen_wanduhr_s"] = phases_s
    out = {"prereg": PREREG, "arm": "par.4b", "args": vars(args), "basis": args.base_from,
           "n_zustaende": len(items), "n_rauschboden": len(floor_items), "gegenproben": checks,
           "gepoolt_r1_4": pooled, "je_runde": by_round, "K": k_block, "leseregel": lese,
           "standard_kennzahlen": {"entfallen": "alle sechs: keine Partien, nur einzelne Zustaende (par.4)"},
           "laufzeit": lz, "zeilen": rows}
    path = os.path.join(ROOT, args.out)
    with open(path, "w", encoding="utf-8") as f:
        json.dump(out, f, ensure_ascii=False, indent=1)
    print(json.dumps({k: out[k] for k in ("gegenproben", "leseregel", "K")}, ensure_ascii=False, indent=1), flush=True)
    print(json.dumps(pooled, ensure_ascii=False, indent=1), flush=True)
    print(f"[b-rt] geschrieben: {args.out}  ({lz})", flush=True)


if __name__ == "__main__":
    main()
