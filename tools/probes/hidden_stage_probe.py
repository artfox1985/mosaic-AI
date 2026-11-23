# -*- coding: utf-8 -*-
"""Verdeckte zweite Stufen: wie oft und wie teuer waehlt das Netz blind?

Mehrere Entscheidungen sind bewusst ZWEISTUFIG (Nutzer-Entscheid, gegen die
kombinatorische Explosion der Suche): Kuppel aus der Auslage (`ChooseDomeSlot`
setzt nur `pending_dome_choice`, game.rs:1199-1209, dann `ChooseDomeRotation`),
Stapelplatte (`ChooseDrawStackSlot`, ggf. Rueckgabeknoten, dann Rotation),
Mondreihenfolge (`pending_moon_order`), Rueckgabe (`pending_return_order`).
Der Netzeingang (features.rs) liest keines der drei `pending_*`-Felder
(grep `pending_dome_choice|pending_moon_order|pending_return_order` in
features.rs: 0 Treffer). Die Sonde misst, wie oft solche Knoten vorkommen, wie
entschieden die Suche dort ist, wie gut der blinde Netz-Prior die Suche trifft
und -- fuer die Kuppel-Rotation -- ob die beste Rotation ueberhaupt von der
verdeckten ersten Stufe abhaengt.

Teile
-----
A  Korpus-Scan (alle Dateien): Haeufigkeit, Optionszahl, Policy-Ziel
   (top-1-Masse, Entropie in nats) je Knotenart.
B  Netz-Prior ohne Suche (onnxruntime auf `state_features_from_json` +
   `state_planes_from_json`, Muster return_order_sensitivity_r1.py): top-1 des
   Priors ueber die legalen IDs gegen den argmax des Record-Policy-Ziels.
   Grundmenge: Records mit >= 2 legalen IDs.
C  Blindheits-Test Kuppel-Rotation: Record-Zustand -> exact-JSON
   (`state_json_to_exact_json`, eine Determinisierung je Record), dann je
   alternativer erster Stufe `pending_dome_choice_exact` setzen und
   `net_search_state_json` (Tessa @sims) NUR an diesem Knoten rechnen.
   (a) Prior je Rotation bitgleich ueber die Alternativen?  (b) Unterscheidet
   sich die gewaehlte Rotation der Suche je Alternative?

Kein Eingriff an der Engine: nur bestehende Pyfunktionen.
"""
from __future__ import annotations

import argparse
import glob
import hashlib
import itertools
import json
import math
import os
import random
import sys
import time
from collections import Counter, defaultdict
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
sys.path.insert(0, str(REPO / "engine" / "py"))
sys.path.insert(0, str(REPO / "tools"))

ROT_IDS = (391, 392, 393, 394)


def _setup_env(spec_path):
    # Spec-Knoepfe sind OnceLock-Getter: VOR dem Engine-Import setzen.
    from spec_env import apply_spec_env
    return apply_spec_env(spec_path)


# --------------------------------------------------------------------------
# Klassifikation
# --------------------------------------------------------------------------
def kinds_of(rec):
    return frozenset(a.get("type") for a in rec["valid_actions"])


def classify(rec, prev_kinds, moon_run):
    """Knotenart eines Records. `prev_kinds` = Typmenge des vorigen Records
    derselben Partie (Records stehen in Partie-Reihenfolge), `moon_run` =
    Zahl unmittelbar vorausgehender Mond-Records derselben Partie."""
    k = kinds_of(rec)
    phase = rec["state"].get("phase")
    if phase != "drafting":
        return "tiling", None
    if k == {"choose_dome_rotation"}:
        if prev_kinds and "choose_dome_slot" in prev_kinds:
            return "rot_display", None
        if prev_kinds and (prev_kinds & {"choose_draw_stack_slot", "choose_return_first"}):
            return "rot_stack", None
        return "rot_unknown", None
    if k == {"choose_moon_top"}:
        return "moon_top", moon_run + 1
    if k == {"choose_return_first"}:
        return "return_first", None
    if "dome" in k:
        return "start", None
    if "choose_draw_stack_slot" in k:
        return "stack_slot", None
    if "stone" in k:
        return "stone", None
    return "other_drafting", None


def agg_policy(rec, action_to_id):
    out = defaultdict(float)
    for p in rec["policy"]:
        out[action_to_id(p["action"])] += float(p["prob"])
    return out


def entropy(ps):
    s = sum(ps)
    if s <= 0:
        return 0.0
    return -sum((p / s) * math.log(p / s) for p in ps if p > 0)


def quantiles(xs, qs=(0.1, 0.25, 0.5, 0.75, 0.9)):
    if not xs:
        return {}
    ys = sorted(xs)
    return {f"q{int(q*100)}": ys[min(len(ys) - 1, int(q * len(ys)))] for q in qs}


def summary(xs):
    if not xs:
        return {"n": 0}
    return {"n": len(xs), "mean": sum(xs) / len(xs), **quantiles(xs)}


def run_prior_batch(items, sess, mr, np, agree, prior_on_sarg, batch=512):
    """Teil B: Netz-Prior (ohne Suche) ueber die legalen IDs gegen den argmax
    des Record-Policy-Ziels. items: (label, state, legal_ids, search_argmax)."""
    for s0 in range(0, len(items), batch):
        chunk = items[s0:s0 + batch]
        F, P, sh = [], [], None
        for _, st, _, _ in chunk:
            js = json.dumps(st)
            F.append(mr.state_features_from_json(js))
            p, sh = mr.state_planes_from_json(js)
            P.append(p)
        logits = sess.run(["policy"], {"state": np.asarray(F, np.float32),
                                       "planes": np.asarray(P, np.float32).reshape(-1, *sh)})[0]
        for (lab, _, legal, sarg), lg in zip(chunk, logits):
            sub = lg[legal]
            narg = legal[int(np.argmax(sub))]
            e = np.exp(sub - sub.max())
            pr = e / e.sum()
            agree[lab][0] += int(narg == sarg)
            agree[lab][1] += 1
            prior_on_sarg[lab].append(float(pr[legal.index(sarg)]))


# --------------------------------------------------------------------------
# Teil C: Worker
# --------------------------------------------------------------------------
_W = {}


def _worker_init(spec, model, sims):
    _setup_env(spec)
    import mosaic_rust as mr
    _W.update(mr=mr, model=model, sims=sims)


def _worker_search(job):
    """job = (key, exact_json_str, seed) -> (key, moves-kompakt | Fehler)."""
    key, js, seed = job
    mr = _W["mr"]
    try:
        out = json.loads(mr.net_search_state_json(js, _W["model"], _W["sims"], 1.5, seed))
    except Exception as e:  # noqa: BLE001  (defensiv: Fehler zaehlen, nicht abbrechen)
        return key, {"error": str(e)[:200]}
    moves = []
    for m in out.get("moves", []):
        a = m.get("action") or {}
        moves.append({"type": a.get("type"), "rotation": a.get("rotation"),
                      "net_prob": m.get("net_prob"), "q": m.get("mcts_q"),
                      "visits": m.get("mcts_visits"), "chosen": bool(m.get("chosen"))})
    return key, {"moves": moves, "root_value": out.get("root_value")}


def stable_seed(*parts):
    h = hashlib.sha256("|".join(map(str, parts)).encode()).digest()
    return int.from_bytes(h[:8], "little") >> 1


def blind_order_consistent(cand_results):
    """Gibt es EINE feste Rotations-Rangfolge (blinde Policy: erste legale
    Rotation der Rangfolge), die in jeder Alternative eine akzeptable Rotation
    trifft? cand_results: Liste (legal_rotations:set, acceptable:set|int)."""
    norm = [(legal, acc if isinstance(acc, (set, frozenset)) else {acc}) for legal, acc in cand_results]
    for order in itertools.permutations((0, 90, 180, 270)):
        if all(next(r for r in order if r in legal) in acc for legal, acc in norm):
            return True
    return False


EPS_LIST = (0.0, 0.01, 0.02, 0.05)


def acceptable(o, eps):
    qmax = max(o["q"].values())
    return {r for r, v in o["q"].items() if v >= qmax - eps}


# --------------------------------------------------------------------------
def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--pattern", default="data/selfplay_v35-b16-policy-s400_*.pkl")
    ap.add_argument("--model", default="models/alphazero_v35-b16_brierbest.onnx")
    ap.add_argument("--spec", default="models/v35-b16_brierbest.spec.json")
    ap.add_argument("--max-files", type=int, default=0, help="0 = alle")
    ap.add_argument("--prior-files", type=int, default=400, help="Dateien fuer Teil B")
    ap.add_argument("--stone-keep", type=float, default=0.2, help="Stichprobenquote stone/stack_slot in Teil B")
    ap.add_argument("--c-records", type=int, default=300)
    ap.add_argument("--c-alts", type=int, default=8)
    ap.add_argument("--sims", type=int, default=400)
    ap.add_argument("--workers", type=int, default=11)
    ap.add_argument("--seed", type=int, default=20261123)
    ap.add_argument("--out", default="evaluations/artifacts/hidden_stage_probe_20261123.json")
    a = ap.parse_args()

    t0, c0 = time.monotonic(), time.process_time()
    spec_report = _setup_env(a.spec)
    import numpy as np
    import onnxruntime as ort
    import corpus_io
    import mosaic_rust as mr
    from neural_net import action_to_id
    from runtime_block import laufzeit_block

    rng = random.Random(a.seed)
    files = sorted(glob.glob(str(REPO / a.pattern)))
    if a.max_files:
        files = files[: a.max_files]
    prior_files = set(files[: a.prior_files])
    print(f"[hs] {len(files)} Dateien, Teil B auf {len(prior_files)}", flush=True)

    opts = ort.SessionOptions()
    opts.intra_op_num_threads = 4
    sess = ort.InferenceSession(str(REPO / a.model), sess_options=opts, providers=["CPUExecutionProvider"])

    # ---- Teil A + Sammeln fuer B/C -------------------------------------
    n_by_kind = Counter()
    games = set()
    n_records = 0
    n_options = defaultdict(Counter)
    top1_mass = defaultdict(list)
    ent = defaultdict(list)
    start_rot_top1, start_rot_ent, start_policy_len = [], [], Counter()
    games_by_kind = defaultdict(set)
    b_items = []        # (kind, state, legal_ids, search_argmax)
    c_pool = []         # (file, idx, rec, prev_rec), Reservoir
    c_seen = 0
    agree = defaultdict(lambda: [0, 0])
    prior_on_sarg = defaultdict(list)
    t_b_acc = 0.0
    t_a = time.monotonic()
    for fi, f in enumerate(files):
        recs = corpus_io.load_records(f)
        prev_gid, prev_kinds, moon_run, prev_rec = None, None, 0, None
        for idx, r in enumerate(recs):
            gid = r.get("game_id")
            if gid != prev_gid:
                prev_kinds, moon_run, prev_rec = None, 0, None
            games.add(gid)
            kind, stage = classify(r, prev_kinds, moon_run)
            n_records += 1
            label = kind if kind != "moon_top" else f"moon_top_s{min(stage, 4)}"
            for lab in {kind, label}:
                n_by_kind[lab] += 1
                games_by_kind[lab].add(gid)
            legal = sorted({action_to_id(x) for x in r["valid_actions"]})
            if kind == "start":
                # Joint-Record (Platte, Slot, Rotation); ID kollabiert die Rotation.
                start_policy_len[len(r["policy"])] += 1
                by_combo = defaultdict(lambda: defaultdict(float))
                for p in r["policy"]:
                    ac = p["action"]
                    by_combo[(ac.get("display_index"), ac.get("slot_row"), ac.get("slot_col"))][ac.get("rotation")] += p["prob"]
                if by_combo:
                    best = max(by_combo.values(), key=lambda d: sum(d.values()))
                    tot = sum(best.values())
                    if tot > 0:
                        start_rot_top1.append(max(best.values()) / tot)
                        start_rot_ent.append(entropy(list(best.values())))
                n_options[kind][len(r["valid_actions"])] += 1
            else:
                for lab in {kind, label}:
                    n_options[lab][len(legal)] += 1
                if len(legal) >= 2 and r["policy"]:
                    pol = agg_policy(r, action_to_id)
                    ps = list(pol.values())
                    tot = sum(ps)
                    for lab in {kind, label}:
                        top1_mass[lab].append(max(ps) / tot)
                        ent[lab].append(entropy(ps))
                    if f in prior_files and kind != "tiling":
                        keep = True
                        if kind in ("stone", "stack_slot", "other_drafting"):
                            keep = rng.random() < a.stone_keep
                        if keep:
                            sarg = max(pol.items(), key=lambda kv: (kv[1], -kv[0]))[0]
                            b_items.append((label, r["state"], legal, sarg))
                if kind == "rot_display" and len(legal) >= 2 and prev_rec is not None:
                    # Reservoir-Stichprobe (Speicher: Zustaende nicht alle halten)
                    c_seen += 1
                    if len(c_pool) < a.c_records:
                        c_pool.append((f, idx, r, prev_rec))
                    else:
                        j = rng.randrange(c_seen)
                        if j < a.c_records:
                            c_pool[j] = (f, idx, r, prev_rec)
            moon_run = moon_run + 1 if kind == "moon_top" else 0
            prev_gid, prev_kinds, prev_rec = gid, kinds_of(r), r
        tb = time.monotonic()
        run_prior_batch(b_items, sess, mr, np, agree, prior_on_sarg)
        b_items.clear()
        t_b_acc += time.monotonic() - tb
        if (fi + 1) % 20 == 0:
            print(f"[hs A] {fi+1}/{len(files)} Dateien, {n_records} Records, {time.monotonic()-t_a:.0f} s", flush=True)
    n_games = len(games)
    n_drafting = n_records - n_by_kind["tiling"]

    part_a = {}
    for lab in sorted(n_by_kind):
        part_a[lab] = {
            "n_records": n_by_kind[lab],
            "records_per_game": n_by_kind[lab] / n_games,
            "share_of_all_records": n_by_kind[lab] / n_records,
            "share_of_drafting_records": (n_by_kind[lab] / n_drafting) if lab != "tiling" else None,
            "n_legal_options": dict(sorted(n_options[lab].items())),
            "share_exactly_one_option": (n_options[lab][1] / sum(n_options[lab].values())) if n_options[lab] else None,
            "policy_top1_mass_ge2": summary(top1_mass[lab]),
            "policy_entropy_nats_ge2": summary(ent[lab]),
        }
    part_a["start"] = dict(part_a.get("start", {}), **{
        "note": "Startsetzung steht im Korpus als EIN Joint-Record (Platte x Slot x Rotation); "
                "rotation_* = Verteilung der Rotationen innerhalb der Platte-Slot-Kombination mit der groessten Masse",
        "policy_entries_per_record": dict(sorted(start_policy_len.items())),
        "rotation_top1_mass": summary(start_rot_top1),
        "rotation_entropy_nats": summary(start_rot_ent),
    })
    print(f"[hs A] fertig: {n_records} Records, {n_games} Partien, {time.monotonic()-t_a:.0f} s; "
          f"Teil B {sum(v[1] for v in agree.values())} Records ({t_b_acc:.0f} s darin), Teil C Pool {c_seen}", flush=True)

    t_b = time.monotonic()
    part_b = {lab: {"n": v[1], "top1_agreement": v[0] / v[1],
                    "prior_mass_on_search_argmax": summary(prior_on_sarg[lab])}
              for lab, v in sorted(agree.items())}

    # ---- Teil C ----------------------------------------------------------
    t_c = time.monotonic()
    sample = c_pool
    jobs, meta = [], {}
    n_state_mismatch = 0
    for ci, (f, idx, r, prev) in enumerate(sample):
        st = r["state"]
        same_state = all(st.get(k) == prev["state"].get(k) for k in set(st) | set(prev["state"]))
        n_state_mismatch += int(not same_state)
        prev_pol = agg_policy(prev, action_to_id)
        slots = [x for x in prev["valid_actions"] if x["type"] == "choose_dome_slot"]
        # Alternativen nach Masse der ERSTEN Stufe (Suche am Vorgaenger-Record), Gleichstand zufaellig
        rng.shuffle(slots)
        slots.sort(key=lambda x: -prev_pol.get(action_to_id(x), 0.0))
        alts = slots[: a.c_alts]
        exact = json.loads(mr.state_json_to_exact_json(json.dumps(st), stable_seed("det", f, idx)))
        disp = st["dome_display"]
        rec_pol = {x["action"].get("rotation"): x["prob"] for x in r["policy"]}
        meta[ci] = {"file": os.path.basename(f), "idx": idx, "same_state_as_stage1": same_state,
                    "record_policy_rotation": rec_pol, "alts": []}
        sseed = stable_seed("search", f, idx)
        for ai, cand in enumerate(alts):
            e = dict(exact)
            e["pending_dome_choice_exact"] = {"kind": "from_display",
                                              "dome_tile_id": disp[cand["display_index"]]["id"],
                                              "slot_row": cand["slot_row"], "slot_col": cand["slot_col"]}
            meta[ci]["alts"].append({"display_index": cand["display_index"], "slot_row": cand["slot_row"],
                                     "slot_col": cand["slot_col"],
                                     "stage1_mass": prev_pol.get(action_to_id(cand), 0.0)})
            js = json.dumps(e)
            jobs.append(((ci, ai, 0), js, sseed))
            if ai == 0:
                # Rauschbaseline: dieselbe Alternative mit anderem Such-Seed
                jobs.append(((ci, ai, 1), js, stable_seed("search2", f, idx)))
    print(f"[hs C] {len(sample)} Records, {len(jobs)} Suchen, {a.workers} Worker", flush=True)
    results = {}
    import multiprocessing as mp
    with mp.get_context("spawn").Pool(a.workers, initializer=_worker_init,
                                     initargs=(str(REPO / a.spec), str(REPO / a.model), a.sims)) as pool:
        for k, (key, res) in enumerate(pool.imap_unordered(_worker_search, jobs, chunksize=2)):
            results[key] = res
            if (k + 1) % 100 == 0:
                el = time.monotonic() - t_c
                print(f"[hs C] {k+1}/{len(jobs)} Suchen, {el:.0f} s", flush=True)

    # Auswertung C
    n_err = sum(1 for v in results.values() if "error" in v)
    per_rec = []
    prior_identical = prior_compared = 0
    max_prior_dev = 0.0
    n_must_wrong = n_must_wrong_plaus = n_plaus_recs = 0
    n_chosen_differs = n_chosen_differs_plaus = 0
    cand_mismatch = cand_total = cand_mismatch_plaus = cand_total_plaus = 0
    regrets, regrets_plaus = [], []
    noise_flip = noise_n = noise_qargmax_flip = 0
    noise_dq = []
    eps_must = {e: [0, 0] for e in EPS_LIST}        # [must_wrong, n] alle Alternativen
    eps_must_pl = {e: [0, 0] for e in EPS_LIST}     # nur plausible (Stufe-1-Masse >= 0.05)
    eps_tessa = {e: [0, 0] for e in EPS_LIST}       # Tessa-Blindwahl ausserhalb der akzeptablen Menge, je Alternative
    eps_tessa_pl = {e: [0, 0] for e in EPS_LIST}
    ort_check_dev = []
    for ci in meta:
        alts_out = []
        for ai, am in enumerate(meta[ci]["alts"]):
            res = results.get((ci, ai, 0))
            if not res or "error" in res or not res["moves"]:
                continue
            mv = [m for m in res["moves"] if m["type"] == "choose_dome_rotation"]
            if not mv:
                continue
            prior = {m["rotation"]: m["net_prob"] for m in mv}
            q = {m["rotation"]: m["q"] for m in mv}
            ch = next((m["rotation"] for m in mv if m["chosen"]), None)
            alts_out.append({**am, "legal": sorted(prior), "prior": prior, "q": q, "chosen": ch})
            if ai == 0:
                res2 = results.get((ci, ai, 1))
                if res2 and "moves" in res2 and res2["moves"]:
                    ch2 = next((m["rotation"] for m in res2["moves"] if m["chosen"]), None)
                    q2 = {m["rotation"]: m["q"] for m in res2["moves"]}
                    noise_n += 1
                    noise_flip += int(ch2 != ch)
                    noise_qargmax_flip += int(max(q2, key=q2.get) != max(q, key=q.get))
                    noise_dq.extend(abs(q2[r_] - q[r_]) for r_ in q if r_ in q2)
        if len(alts_out) < 2:
            per_rec.append({**meta[ci], "alts_out": alts_out})
            continue
        # (a) Prior bitgleich auf gleicher Legal-Menge
        ref = alts_out[0]
        for o in alts_out[1:]:
            if o["legal"] == ref["legal"]:
                prior_compared += 1
                dev = max(abs(o["prior"][r_] - ref["prior"][r_]) for r_ in ref["legal"])
                max_prior_dev = max(max_prior_dev, dev)
                prior_identical += int(dev == 0.0)
        # Gegenprobe: Prior der Suche (direkter Pfad) gegen ORT auf dem Record-JSON (Trainingspfad)
        st = sample[ci][2]["state"]
        js = json.dumps(st)
        lg = sess.run(["policy"], {"state": np.asarray([mr.state_features_from_json(js)], np.float32),
                                   "planes": np.asarray([mr.state_planes_from_json(js)[0]], np.float32).reshape(1, *mr.state_planes_from_json(js)[1])})[0][0]
        ids = [391 + r_ // 90 for r_ in ref["legal"]]
        sub = lg[ids]
        e_ = np.exp(sub - sub.max())
        pr = e_ / e_.sum()
        ort_check_dev.append(float(max(abs(pr[i] - ref["prior"][r_]) for i, r_ in enumerate(ref["legal"]))))
        # (b)
        plaus = [o for o in alts_out if o["stage1_mass"] >= 0.05]
        chosen_set = {o["chosen"] for o in alts_out}
        must = not blind_order_consistent([(set(o["legal"]), o["chosen"]) for o in alts_out])
        n_chosen_differs += int(len(chosen_set) > 1)
        n_must_wrong += int(must)
        if len(plaus) >= 2:
            n_plaus_recs += 1
            n_chosen_differs_plaus += int(len({o["chosen"] for o in plaus}) > 1)
            n_must_wrong_plaus += int(not blind_order_consistent([(set(o["legal"]), o["chosen"]) for o in plaus]))
        for e in EPS_LIST:
            eps_must[e][0] += int(not blind_order_consistent([(set(o["legal"]), acceptable(o, e)) for o in alts_out]))
            eps_must[e][1] += 1
            if len(plaus) >= 2:
                eps_must_pl[e][0] += int(not blind_order_consistent([(set(o["legal"]), acceptable(o, e)) for o in plaus]))
                eps_must_pl[e][1] += 1
            for o in alts_out:
                blind = max(o["legal"], key=lambda r_: o["prior"][r_])
                miss = int(blind not in acceptable(o, e))
                eps_tessa[e][0] += miss
                eps_tessa[e][1] += 1
                if o["stage1_mass"] >= 0.05:
                    eps_tessa_pl[e][0] += miss
                    eps_tessa_pl[e][1] += 1
        for o in alts_out:
            blind = max(o["legal"], key=lambda r_: o["prior"][r_])
            mis = int(blind != o["chosen"])
            reg = o["q"][o["chosen"]] - o["q"][blind]
            cand_total += 1
            cand_mismatch += mis
            regrets.append(reg)
            if o["stage1_mass"] >= 0.05:
                cand_total_plaus += 1
                cand_mismatch_plaus += mis
                regrets_plaus.append(reg)
        per_rec.append({**meta[ci], "alts_out": alts_out, "must_be_wrong": must})
    n_eval = sum(1 for p in per_rec if len(p.get("alts_out", [])) >= 2)
    part_c = {
        "grundmenge": "Kuppel-Rotations-Records aus der Auslage (rot_display) mit >= 2 legalen Rotationen, Zufallsstichprobe",
        "n_records_sampled": len(sample), "n_records_pool": c_seen,
        "n_records_evaluated_ge2_alts": n_eval,
        "n_searches": len(jobs), "n_search_errors": n_err,
        "sims": a.sims, "alts_per_record_cap": a.c_alts,
        "alt_selection": "erste Stufen (choose_dome_slot des Vorgaenger-Records) absteigend nach Masse des Stage-1-Policy-Ziels, Gleichstand zufaellig",
        "record_state_equals_stage1_state_mismatches": n_state_mismatch,
        "a_prior_identical_pairs": prior_identical, "a_prior_compared_pairs": prior_compared,
        "a_prior_max_abs_dev": max_prior_dev,
        "a_ort_record_json_vs_search_prior_max_abs_dev": summary(ort_check_dev),
        "b_share_chosen_rotation_differs_across_alts": n_chosen_differs / n_eval if n_eval else None,
        "b_share_must_be_wrong_any_blind_order": n_must_wrong / n_eval if n_eval else None,
        "b_plausible_n_records": n_plaus_recs,
        "b_plausible_share_chosen_differs": n_chosen_differs_plaus / n_plaus_recs if n_plaus_recs else None,
        "b_plausible_share_must_be_wrong": n_must_wrong_plaus / n_plaus_recs if n_plaus_recs else None,
        "b_tessa_blind_argmax_mismatch_alts": {"n": cand_total, "share": cand_mismatch / cand_total if cand_total else None},
        "b_tessa_blind_argmax_mismatch_alts_plausible": {"n": cand_total_plaus, "share": cand_mismatch_plaus / cand_total_plaus if cand_total_plaus else None},
        "b_q_regret_blind_vs_chosen": summary(regrets),
        "b_q_regret_blind_vs_chosen_plausible": summary(regrets_plaus),
        "b_q_regret_share_gt_0_01": (sum(1 for x in regrets if x > 0.01) / len(regrets)) if regrets else None,
        "noise_seed_repeat_flip": {"n": noise_n, "share": noise_flip / noise_n if noise_n else None},
        "noise_seed_repeat_q_argmax_flip": {"n": noise_n, "share": noise_qargmax_flip / noise_n if noise_n else None},
        "noise_seed_repeat_abs_dq": summary(noise_dq),
        "q_tolerance_criterion": "akzeptabel = Rotationen mit q >= q_max - eps (q der Suche an DIESER Alternative); "
                                 "must_be_wrong = keine feste Rotations-Rangfolge trifft in allen Alternativen eine akzeptable Rotation",
        "must_be_wrong_by_eps": {str(e): {"n": v[1], "share": v[0] / v[1] if v[1] else None} for e, v in eps_must.items()},
        "must_be_wrong_by_eps_plausible": {str(e): {"n": v[1], "share": v[0] / v[1] if v[1] else None} for e, v in eps_must_pl.items()},
        "tessa_blind_outside_acceptable_by_eps": {str(e): {"n": v[1], "share": v[0] / v[1] if v[1] else None} for e, v in eps_tessa.items()},
        "tessa_blind_outside_acceptable_by_eps_plausible": {str(e): {"n": v[1], "share": v[0] / v[1] if v[1] else None} for e, v in eps_tessa_pl.items()},
        "records": per_rec,
    }
    print(f"[hs C] fertig, {time.monotonic()-t_c:.0f} s", flush=True)

    result = {
        "probe": "tools/probes/hidden_stage_probe.py",
        "model": a.model, "spec": a.spec, "spec_env": spec_report,
        "corpus_pattern": a.pattern, "n_files": len(files), "n_games": n_games, "n_records": n_records,
        "n_drafting_records": n_drafting,
        "units": {"records_per_game": "Records je Partie (beide Spieler)",
                  "policy": "Record-Feld `policy` (Gumbel-verbessertes Suchziel, nach Aktions-ID summiert)",
                  "entropy": "nats", "q": "mcts_q der Suche (Wertskala der Suche, Sicht des Ziehenden)"},
        "part_a_frequency_and_decisiveness": part_a,
        "part_b_blind_prior_vs_search": part_b,
        "part_c_dome_rotation_blindness": part_c,
        "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=a.workers, n_units=n_records, unit="record"),
        "laufzeit_teile_s": {"a_inkl_b": round(t_b - t_a, 1), "b": round(t_b_acc, 1), "c": round(time.monotonic() - t_c, 1)},
    }
    out = REPO / a.out
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, indent=1, ensure_ascii=False, default=str), encoding="utf-8")
    print(f"[hs] geschrieben: {a.out}", flush=True)


if __name__ == "__main__":
    main()
