# -*- coding: utf-8 -*-
"""Zwischenknoten-Sonde: wie oft, wie entschieden, und sieht das Champion-Netz die erste Stufe nicht?

Auftrag: `evaluations/PREREG_entity_input_sight_gaps.md` par.6 (Sonde vor dem Training, kein Training).
Nachfolger von `hidden_stage_probe.py` (aus dem Baum entfernt, Methode aus Commit 44a2ac7d; lief gegen
Tessa v35-b16), jetzt gegen den Champion `g3-b18s2_leafeu` (Flach 920, Planes 79 x 36).

Der Champion-Eingang liest `pending_dome_choice`, `pending_moon_order`, `pending_return_order` nicht
(Prereg par.2 N.1, `features.rs`); der Block `pending_stage` (902 Werte) ist NICHT im 920er Eingang.
Gemessen wird, was das kostet.

Knotenarten (Klassifikation nach Typmenge der legalen Aktionen und dem Record-Feld `state.pending_stage`):
  rot_display   `choose_dome_rotation`, erste Stufe `from_display` (Platte+Slot aus der Auslage)
  rot_stack     `choose_dome_rotation`, erste Stufe `from_draw_stack` (Stapelplatte, Slot, Rueckgabe)
  moon_s1/s2/s3plus  `choose_moon_top`, Stufe = Zahl bereits gewaehlter Steine + 1
  return_first  `choose_return_first` (Rueckgabe-Kopf)
  stack_slot    `choose_draw_stack_slot` (Stapelwahl nach dem Aufhoeren)
  stack_peek_stop  `dome_stack_peek`/`dome_stack_stop` (nur Kontext, keine Zwischenstufe)
  stone         Hauptknoten mit Typ `stone` (Massstab); stone_only = Typmenge genau {stone}
  tiling, start, other_drafting  Rest (Kontext)

Teile
-----
A  Haeufigkeit und Entschiedenheit je Knotenart (alle Records des Korpus).
B  Blinder Netz-Prior (ONNX, Eingang genau wie im Spiel: Planes + 920er Flach) gegen das Suchziel im
   Record: Top1-Uebereinstimmung, Prior-Masse auf dem Such-Argmax, KL(Suchziel || Prior) in nats.
C  Blindheit direkt: derselbe Zustand mit verschiedenen ersten Stufen, die ARENA-Suche
   (`net_search_root_report_states_json_batch`, Spec des Champions) an diesem Knoten; Prior bitgleich
   ja/nein, Wechsel der gewaehlten Aktion ueber die ersten Stufen, q-Verlust der blinden Wahl, jeweils mit
   Seed-Wiederholung als Rauschmassstab. Abdeckung: rot_display, rot_stack, moon (Stufe >= 2),
   return_first; NICHT stack_slot und stack_peek_stop (siehe `part_c.not_covered`).

Kein Eingriff an der Engine: nur bestehende Python-Einstiege des installierten Wheels.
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
sys.path.insert(0, str(REPO / "tools" / "probes"))

NUM_PLANES_VALUES = 79 * 6 * 6
EPS_LIST = (0.0, 0.01, 0.02, 0.05)
B_KINDS = ("rot_display", "rot_stack", "moon_s1", "moon_s2", "moon_s3plus", "return_first", "stack_slot", "stone", "stone_only")
C_KINDS = ("rot_display", "rot_stack", "moon", "return_first")


def log(msg):
    print(msg, flush=True)


# --------------------------------------------------------------------------
# Klassifikation
# --------------------------------------------------------------------------
def kinds_of(rec):
    return frozenset(a.get("type") for a in rec["valid_actions"])


def classify(rec, prev_kinds, moon_run):
    """(kind, moon_stage, has_pending_stage_field). Fallback ohne `pending_stage`: Vorgaenger-Record
    derselben Partie (Records stehen in Partie-Reihenfolge)."""
    st = rec["state"]
    ps = st.get("pending_stage")
    has_ps = bool(ps)
    if st.get("phase") != "drafting":
        return "tiling", None, has_ps
    k = kinds_of(rec)
    if k == {"choose_dome_rotation"}:
        dc = ps.get("dome_choice") if ps else None
        if dc:
            return ("rot_display" if dc.get("kind") == "from_display" else "rot_stack"), None, has_ps
        if prev_kinds and "choose_dome_slot" in prev_kinds:
            return "rot_display", None, has_ps
        if prev_kinds and (prev_kinds & {"choose_draw_stack_slot", "choose_return_first"}):
            return "rot_stack", None, has_ps
        return "rot_unknown", None, has_ps
    if k == {"choose_moon_top"}:
        mo = ps.get("moon_order") if ps else None
        stage = (len(mo.get("top_down", [])) + 1) if mo else moon_run + 1
        return "moon", stage, has_ps
    if k == {"choose_return_first"}:
        return "return_first", None, has_ps
    if k == {"choose_draw_stack_slot"}:
        return "stack_slot", None, has_ps
    if k == {"dome_stack_peek", "dome_stack_stop"}:
        return "stack_peek_stop", None, has_ps
    if "stone" in k:
        return "stone", None, has_ps
    if "start_tile_pending" in k or any(str(t).startswith("start") for t in k):
        return "start", None, has_ps
    return "other_drafting", None, has_ps


def labels_for(kind, stage, rec):
    """Anzeigenamen, unter denen ein Record gezaehlt wird (Gruppen ueberlappen absichtlich)."""
    labs = {kind}
    if kind == "moon":
        labs.add(f"moon_s{stage}" if stage <= 2 else "moon_s3plus")
    if kind == "stone" and kinds_of(rec) == {"stone"}:
        labs.add("stone_only")
    return labs


def entropy(ps):
    s = sum(ps)
    if s <= 0:
        return 0.0
    return -sum((p / s) * math.log(p / s) for p in ps if p > 0)


def summary(xs):
    if not xs:
        return {"n": 0}
    ys = sorted(xs)
    q = lambda f: ys[min(len(ys) - 1, int(f * len(ys)))]
    return {"n": len(xs), "mean": sum(xs) / len(xs), "q10": q(0.1), "q25": q(0.25), "q50": q(0.5),
            "q75": q(0.75), "q90": q(0.9)}


def stable_seed(*parts):
    h = hashlib.sha256("|".join(map(str, parts)).encode()).digest()
    return int.from_bytes(h[:8], "little") >> 1


def agg_policy(rec, action_to_id):
    out = defaultdict(float)
    for p in rec["policy"]:
        out[action_to_id(p["action"])] += float(p["prob"])
    return out


# --------------------------------------------------------------------------
# Teil A (und Sammeln fuer B/C)
# --------------------------------------------------------------------------
class Reservoir:
    def __init__(self, cap, rng):
        self.cap, self.rng, self.seen, self.items = cap, rng, 0, []

    def add(self, item):
        self.seen += 1
        if len(self.items) < self.cap:
            self.items.append(item)
        else:
            j = self.rng.randrange(self.seen)
            if j < self.cap:
                self.items[j] = item


def scan_corpus(files, action_to_id, corpus_io, rng, collect, b_cap, c_cap, tag):
    n_by = Counter()
    n_with_ps = Counter()
    games = set()
    games_by = defaultdict(set)
    n_records = 0
    n_options = defaultdict(Counter)
    top1, ent = defaultdict(list), defaultdict(list)
    n_no_policy = Counter()
    b_res = {k: Reservoir(b_cap, rng) for k in B_KINDS}
    c_res = {k: Reservoir(c_cap, rng) for k in C_KINDS}
    t0 = time.monotonic()
    for fi, f in enumerate(files):
        recs = corpus_io.load_records(f)
        prev_gid, prev_kinds, moon_run, prev_rec = None, None, 0, None
        for idx, r in enumerate(recs):
            gid = r.get("game_id")
            if gid != prev_gid:
                prev_kinds, moon_run, prev_rec = None, 0, None
            games.add(gid)
            kind, stage, has_ps = classify(r, prev_kinds, moon_run)
            n_records += 1
            for lab in labels_for(kind, stage, r):
                n_by[lab] += 1
                games_by[lab].add(gid)
                if has_ps:
                    n_with_ps[lab] += 1
                legal = sorted({action_to_id(x) for x in r["valid_actions"]})
                n_options[lab][len(legal)] += 1
            if kind != "tiling" and kind != "start":
                legal = sorted({action_to_id(x) for x in r["valid_actions"]})
                valid_target = r.get("policy_target_valid") is not False and bool(r.get("policy"))
                if len(legal) >= 2 and valid_target:
                    pol = agg_policy(r, action_to_id)
                    ps_ = [pol[i] for i in legal if pol.get(i, 0) > 0]
                    tot = sum(ps_)
                    if tot > 0:
                        t1 = max(ps_) / tot
                        h = entropy(ps_)
                        for lab in labels_for(kind, stage, r):
                            top1[lab].append(t1)
                            ent[lab].append(h)
                        if collect:
                            sarg = max(legal, key=lambda i: (pol.get(i, 0.0), -i))
                            blab = None
                            if kind == "moon":
                                blab = f"moon_s{stage}" if stage <= 2 else "moon_s3plus"
                            elif kind in B_KINDS:
                                blab = kind
                            item = (r["state"], legal, sarg, {i: pol.get(i, 0.0) / tot for i in legal})
                            if blab in b_res:
                                b_res[blab].add(item)
                            if kind == "stone" and kinds_of(r) == {"stone"}:
                                b_res["stone_only"].add(item)
                elif len(legal) >= 2:
                    n_no_policy[kind] += 1
            if collect and kind in ("rot_display", "rot_stack", "moon", "return_first"):
                ps = r["state"].get("pending_stage")
                ok = bool(ps) and r.get("state_exact_fields") is not None and len(r["valid_actions"]) >= 2
                if kind == "moon" and ok:
                    ok = stage >= 2
                if kind == "rot_display" and ok:
                    ok = prev_rec is not None and any(a["type"] == "choose_dome_slot" for a in prev_rec["valid_actions"])
                if ok:
                    c_res[kind].add((os.path.basename(f), idx, r, prev_rec if kind == "rot_display" else None))
            moon_run = moon_run + 1 if kind == "moon" else 0
            prev_gid, prev_kinds, prev_rec = gid, kinds_of(r), r
        del recs
        if (fi + 1) % 20 == 0 or fi + 1 == len(files):
            log(f"[A {tag}] {fi + 1}/{len(files)} Dateien, {n_records} Records, {len(games)} Partien, "
                f"{time.monotonic() - t0:.0f} s")
    n_games = len(games)
    n_drafting = n_records - n_by["tiling"]
    part_a = {}
    for lab in sorted(n_by):
        tot_opts = sum(n_options[lab].values())
        part_a[lab] = {
            "n_records": n_by[lab],
            "n_games_with_node": len(games_by[lab]),
            "records_per_game": n_by[lab] / n_games,
            "share_of_all_records": n_by[lab] / n_records,
            "share_of_drafting_records": (n_by[lab] / n_drafting) if lab != "tiling" else None,
            "n_records_with_pending_stage_field": n_with_ps[lab],
            "share_with_pending_stage_field": n_with_ps[lab] / n_by[lab],
            "n_legal_options": dict(sorted(n_options[lab].items())),
            "share_exactly_one_option": (n_options[lab][1] / tot_opts) if tot_opts else None,
            "policy_top1_mass_ge2_options": summary(top1[lab]),
            "policy_entropy_nats_ge2_options": summary(ent[lab]),
        }
    totals = {"n_files": len(files), "n_games": n_games, "n_records": n_records, "n_drafting_records": n_drafting,
              "n_records_ge2_options_without_valid_policy_target": dict(n_no_policy)}
    return part_a, totals, b_res, c_res


# --------------------------------------------------------------------------
# Teil B
# --------------------------------------------------------------------------
def run_part_b(b_res, sess, mr, np, flat_width, batch=256):
    from entity_native_margin_parity import widen_features
    agree = defaultdict(lambda: [0, 0])
    mass, kls = defaultdict(list), defaultdict(list)
    n_rows = 0
    t0 = time.monotonic()
    for lab, res in b_res.items():
        items = res.items
        for s0 in range(0, len(items), batch):
            chunk = items[s0:s0 + batch]
            rows, states = [], []
            for st, _, _, _ in chunk:
                js = json.dumps(st)
                planes, sh = mr.state_planes_from_json(js)
                flat = mr.state_features_from_json(js)
                rows.append(np.concatenate([np.asarray(planes, np.float32), np.asarray(flat, np.float32)]))
                states.append(st)
            feats = widen_features(np.stack(rows), states, NUM_PLANES_VALUES, flat_width)
            logits = sess.run(["policy"], {
                "planes": feats[:, :NUM_PLANES_VALUES].reshape(-1, 79, 6, 6).astype(np.float32),
                "state": feats[:, NUM_PLANES_VALUES:].astype(np.float32)})[0]
            for (st, legal, sarg, p_search), lg in zip(chunk, logits):
                sub = lg[legal].astype(np.float64)
                e = np.exp(sub - sub.max())
                pr = e / e.sum()
                narg = legal[int(np.argmax(sub))]
                agree[lab][0] += int(narg == sarg)
                agree[lab][1] += 1
                mass[lab].append(float(pr[legal.index(sarg)]))
                kl = 0.0
                for i, pid in enumerate(legal):
                    p = p_search[pid]
                    if p > 0:
                        kl += p * (math.log(p) - math.log(max(pr[i], 1e-300)))
                kls[lab].append(kl)
                n_rows += 1
            log(f"[B] {lab}: {min(s0 + batch, len(items))}/{len(items)}, {time.monotonic() - t0:.0f} s")
    out = {}
    for lab in B_KINDS:
        if lab in agree:
            a = agree[lab]
            out[lab] = {"n_records": a[1], "n_records_in_pool_seen": b_res[lab].seen,
                        "top1_agreement": a[0] / a[1],
                        "prior_mass_on_search_argmax": summary(mass[lab]),
                        "kl_search_to_prior_nats": summary(kls[lab])}
    return out, n_rows


# --------------------------------------------------------------------------
# Teil C
# --------------------------------------------------------------------------
def union_state(rec):
    u = dict(rec["state"])
    for k, v in rec["state_exact_fields"].items():
        u[k] = v
    u["log_exact"] = []
    return u


def alternatives(kind, rec, prev, rng, cap):
    """Liste (label, patch) mit patch = dict der `pending_*_exact`-Felder; Eintrag 0 ist die tatsaechliche
    erste Stufe. Leere Liste, wenn keine Alternative baubar ist."""
    ps = rec["state"]["pending_stage"]
    exact = rec["state_exact_fields"]
    actual = {k: exact.get(k) for k in ("pending_dome_choice_exact", "pending_moon_order_exact",
                                         "pending_return_order_exact")}
    alts = [("actual", actual)]
    if kind == "rot_display":
        dc = ps["dome_choice"]
        disp = rec["state"].get("dome_display") or []
        ids = [d["id"] for d in disp]
        seen = {(dc["dome_tile_id"], dc["slot_row"], dc["slot_col"])}
        cands = []
        for a in prev["valid_actions"]:
            if a["type"] != "choose_dome_slot":
                continue
            di = a["display_index"]
            if di >= len(ids):
                continue
            key = (ids[di], a["slot_row"], a["slot_col"])
            if key not in seen:
                seen.add(key)
                cands.append(key)
        rng.shuffle(cands)
        for tid, r_, c_ in cands[:cap]:
            p = dict(actual)
            p["pending_dome_choice_exact"] = {"kind": "from_display", "dome_tile_id": tid, "slot_row": r_, "slot_col": c_}
            alts.append((f"disp:{tid}@{r_},{c_}", p))
    elif kind == "rot_stack":
        dc = ps["dome_choice"]
        ro = list(dc["return_order"])
        heads = [x for x in ro if x != ro[0]] if ro else []
        for h in heads[:cap]:
            new = [h] + [x for x in ro if x != h]
            p = dict(actual)
            p["pending_dome_choice_exact"] = {**dc, "return_order": new}
            alts.append((f"head:{h}", p))
    elif kind == "moon":
        mo = ps["moon_order"]
        multiset = list(mo["remaining"]) + list(mo["top_down"])
        n = len(mo["top_down"])
        cands = []
        seen = {tuple(mo["top_down"])}
        for perm in set(itertools.permutations(multiset, n)):
            if perm in seen:
                continue
            seen.add(perm)
            rest = list(multiset)
            for c in perm:
                rest.remove(c)
            cands.append((perm, rest))
        rng.shuffle(cands)
        for perm, rest in cands[:cap]:
            p = dict(actual)
            p["pending_moon_order_exact"] = {"factory_id": mo["factory_id"], "remaining": rest, "top_down": list(perm)}
            alts.append(("top_down:" + "-".join(perm), p))
    elif kind == "return_first":
        ro = ps["return_order"]
        drawn = [t["id"] for t in (rec["state"].get("pending_stack_draw") or [])]
        if ro["chosen_id"] not in drawn:
            return []
        for cid in [x for x in drawn if x != ro["chosen_id"]][:cap]:
            p = dict(actual)
            p["pending_return_order_exact"] = {"chosen_id": cid, "slot_row": ro["slot_row"], "slot_col": ro["slot_col"],
                                               "rest_in_draw_order": [x for x in drawn if x != cid]}
            alts.append((f"chosen:{cid}", p))
    return alts if len(alts) >= 2 else []


def acceptable(children, eps):
    qs = {c["action_id"]: c["q"] for c in children if c.get("q") is not None and (c.get("visits") or 0) > 0}
    if not qs:
        return set()
    qmax = max(qs.values())
    return {a for a, v in qs.items() if v >= qmax - eps}


def run_part_c(c_res, mr, model, spec, sims, threads, rng, n_alts_cap, per_kind, action_to_id, sess, np, flat_width):
    t_c = time.monotonic()
    jobs, meta, c_state = [], {}, {}
    n_build_fail = Counter()
    ci = 0
    for kind in C_KINDS:
        pool = c_res[kind].items
        rng.shuffle(pool)
        taken = 0
        for fname, idx, rec, prev in pool:
            if taken >= per_kind:
                break
            try:
                alts = alternatives(kind, rec, prev, rng, n_alts_cap)
            except Exception:  # noqa: BLE001  (defensiv: nicht baubar zaehlen)
                alts = []
            if not alts:
                n_build_fail[kind] += 1
                continue
            taken += 1
            base = union_state(rec)
            meta[ci] = {"kind": kind, "file": fname, "idx": idx, "alts": [a[0] for a in alts]}
            c_state[ci] = rec["state"]
            for ai, (lab, patch) in enumerate(alts):
                u = dict(base)
                u.update(patch)
                js = json.dumps(u)
                jobs.append(((ci, ai, 0), js, stable_seed("s", fname, idx, ai)))
                if ai == 0:
                    jobs.append(((ci, ai, 1), js, stable_seed("s2", fname, idx, ai)))
            ci += 1
        log(f"[C] {kind}: {taken} Records gebaut (nicht baubar/uebersprungen {n_build_fail[kind]}, Pool {c_res[kind].seen})")
    log(f"[C] {len(jobs)} Suchen, Threads {threads}")
    results = {}
    chunk = 200
    for s0 in range(0, len(jobs), chunk):
        part = jobs[s0:s0 + chunk]
        outs = mr.net_search_root_report_states_json_batch(
            [j[1] for j in part], model, sims, 1.5, [j[2] for j in part], spec, threads)
        for j, o in zip(part, outs):
            results[j[0]] = json.loads(o)
        log(f"[C] {min(s0 + chunk, len(jobs))}/{len(jobs)} Suchen, {time.monotonic() - t_c:.0f} s")

    n_err = sum(1 for v in results.values() if "error" in v)
    err_examples = list({v["error"][:160] for v in results.values() if "error" in v})[:5]
    stats = {k: {"n_records_built": 0, "n_records_with_actual_in_group": 0, "n_eval": 0, "pairs": 0, "pairs_identical": 0, "max_dev": 0.0,
                 "differs": 0, "regret": [], "regret_completed": [], "noise_n": 0, "noise_flip": 0,
                 "must_wrong": {e: 0 for e in EPS_LIST}, "noise_must_wrong": {e: 0 for e in EPS_LIST},
                 "n_alts": [], "sims_effective": Counter(), "ort_dev": []} for k in C_KINDS}
    gate_items = []
    for ci_, m in meta.items():
        s = stats[m["kind"]]
        s["n_records_built"] += 1
        outs = []
        for ai in range(len(m["alts"])):
            res = results.get((ci_, ai, 0))
            if not res or "error" in res or not res.get("children"):
                continue
            outs.append((ai, res))
        if not outs:
            continue
        for _, res in outs[:1]:
            s["sims_effective"][res.get("sims_effective")] += 1
        # nur Alternativen mit DERSELBEN Menge legaler Aktionen sind vergleichbar: die groesste solche Gruppe
        # (bei Gleichstand die mit der tatsaechlichen Stufe, sonst die erste)
        groups = defaultdict(list)
        for ai, r in outs:
            groups[tuple(sorted(c["action_id"] for c in r["children"]))].append((ai, r))
        best = max(groups.values(), key=lambda g: (len(g), any(ai == 0 for ai, _ in g)))
        grp = best
        ref_ai, ref = grp[0]
        ref_ids = sorted(c["action_id"] for c in ref["children"])
        s["n_records_with_actual_in_group"] += int(any(ai == 0 for ai, _ in grp))
        s["n_alts"].append(len(grp))
        if len(grp) < 2:
            continue
        s["n_eval"] += 1
        pri = [{c["action_id"]: c["prior"] for c in r["children"]} for _, r in grp]
        for p in pri[1:]:
            dev = max(abs(p[i] - pri[0][i]) for i in ref_ids)
            s["pairs"] += 1
            s["pairs_identical"] += int(dev == 0.0)
            s["max_dev"] = max(s["max_dev"], dev)
        chosen = [r["chosen_id"] for _, r in grp]
        s["differs"] += int(len(set(chosen)) > 1)
        for (_, r), p in zip(grp, pri):
            blind = max(ref_ids, key=lambda i: p[i])
            qd = {c["action_id"]: c["q"] for c in r["children"]}
            cq = {c["action_id"]: c["completed_q"] for c in r["children"]}
            if r["chosen_id"] in qd and blind in qd and qd[r["chosen_id"]] is not None and qd[blind] is not None:
                s["regret"].append(qd[r["chosen_id"]] - qd[blind])
            if r["chosen_id"] in cq and blind in cq and cq[blind] is not None and cq[r["chosen_id"]] is not None:
                s["regret_completed"].append(cq[r["chosen_id"]] - cq[blind])
        for e in EPS_LIST:
            accs = [acceptable(r["children"], e) for _, r in grp]
            s["must_wrong"][e] += int(len(set.intersection(*accs)) == 0)
        r2 = results.get((ci_, 0, 1))
        r1 = results.get((ci_, 0, 0))
        if r1 and r2 and "error" not in r1 and "error" not in r2 and r1.get("children") and r2.get("children"):
            s["noise_n"] += 1
            s["noise_flip"] += int(r2["chosen_id"] != r1["chosen_id"])
            for e in EPS_LIST:
                a1, a2 = acceptable(r1["children"], e), acceptable(r2["children"], e)
                s["noise_must_wrong"][e] += int(len(a1 & a2) == 0)
        if ref_ai == 0:
            gate_items.append((m["kind"], ci_, ref))
    # Gegenprobe: ORT-Prior (Teil-B-Pfad) auf dem Record-Zustand gegen den Suchprior der tatsaechlichen Stufe
    from entity_native_margin_parity import widen_features
    ort_dev = defaultdict(list)
    for s0 in range(0, len(gate_items), 128):
        chunk = gate_items[s0:s0 + 128]
        rows, states = [], []
        for _, cj, _ in chunk:
            st = c_state[cj]
            js = json.dumps(st)
            planes, _sh = mr.state_planes_from_json(js)
            flat = mr.state_features_from_json(js)
            rows.append(np.concatenate([np.asarray(planes, np.float32), np.asarray(flat, np.float32)]))
            states.append(st)
        feats = widen_features(np.stack(rows), states, NUM_PLANES_VALUES, flat_width)
        lg_all = sess.run(["policy"], {"planes": feats[:, :NUM_PLANES_VALUES].reshape(-1, 79, 6, 6).astype(np.float32),
                                       "state": feats[:, NUM_PLANES_VALUES:].astype(np.float32)})[0]
        for (kd, _, ref), lg in zip(chunk, lg_all):
            ids = sorted(c["action_id"] for c in ref["children"])
            sub = lg[ids].astype(np.float64)
            e = np.exp(sub - sub.max())
            pr = e / e.sum()
            sp = {c["action_id"]: c["prior"] for c in ref["children"]}
            ort_dev[kd].append(float(max(abs(pr[i] - sp[x]) for i, x in enumerate(ids))))
    out = {}
    for k, s in stats.items():
        n_ev = s["n_eval"]
        rg = s["regret"]
        out[k] = {
            "n_records_built": s["n_records_built"],
            "gate_ort_prior_vs_search_prior_max_abs_dev": summary(ort_dev[k]),
            "n_records_evaluated_ge2_alts_same_legal_set": n_ev,
            "n_evaluated_records_whose_group_contains_the_actual_first_stage": s["n_records_with_actual_in_group"],
            "alts_per_record_in_group": summary(s["n_alts"]),
            "sims_effective_seen_at_first_alt": dict(s["sims_effective"]),
            "a_prior_pairs_compared": s["pairs"],
            "a_prior_pairs_bit_identical": s["pairs_identical"],
            "a_prior_max_abs_dev": s["max_dev"],
            "b_share_chosen_action_differs_across_alts": (s["differs"] / n_ev) if n_ev else None,
            "b_noise_seed_repeat_chosen_differs": {"n": s["noise_n"], "share": (s["noise_flip"] / s["noise_n"]) if s["noise_n"] else None},
            "b_q_loss_blind_choice_vs_search_choice": summary(rg),
            "b_q_loss_share_gt_0_01": (sum(1 for x in rg if x > 0.01) / len(rg)) if rg else None,
            "b_completed_q_loss_blind_choice_vs_search_choice": summary(s["regret_completed"]),
            "b_no_single_blind_action_acceptable_in_all_alts_by_eps": {
                str(e): {"n": n_ev, "share": (s["must_wrong"][e] / n_ev) if n_ev else None} for e in EPS_LIST},
            "b_noise_seed_repeat_no_common_acceptable_action_by_eps": {
                str(e): {"n": s["noise_n"], "share": (s["noise_must_wrong"][e] / s["noise_n"]) if s["noise_n"] else None}
                for e in EPS_LIST},
        }
    meta_out = {"n_searches": len(jobs), "n_search_errors": n_err, "error_examples": err_examples,
                "n_not_buildable_or_skipped": dict(n_build_fail), "sims_arg": sims, "alts_cap_per_record": n_alts_cap}
    return out, meta_out, time.monotonic() - t_c


# --------------------------------------------------------------------------
def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--model", default="models/alphazero_g3-b18s2_leafeu.onnx")
    ap.add_argument("--spec", default="models/g3-b18s2.spec.json")
    ap.add_argument("--pattern", nargs="+",
                    default=["data/selfplay_g3-b20s1-dagger-r1b_*.pkl", "data/selfplay_g3-b20s2-dagger-r1b_*.pkl"])
    ap.add_argument("--ref-pattern", nargs="*", default=["data/selfplay_g2-b90s1-policy_*.pkl"],
                    help="Vergleichskorpus nur fuer Teil A (Fenster des Champions, Erzeuger g2-b90s1)")
    ap.add_argument("--ref-every", type=int, default=11, help="jede n-te Datei des Vergleichskorpus")
    ap.add_argument("--max-files", type=int, default=0, help="0 = alle (nur zum Testen)")
    ap.add_argument("--b-cap", type=int, default=2000, help="Records je Knotenart in Teil B (Reservoir)")
    ap.add_argument("--c-pool", type=int, default=400, help="Reservoir je Knotenart fuer Teil C")
    ap.add_argument("--c-per-kind", type=int, default=50, help="Teil-C-Records je Knotenart")
    ap.add_argument("--c-alts", type=int, default=6, help="Alternativen je Record (ohne die tatsaechliche)")
    ap.add_argument("--sims", type=int, default=565, help="Basis-Sims; die Spec verteilt je Knotenart")
    ap.add_argument("--threads", type=int, default=8)
    ap.add_argument("--seed", type=int, default=20261220)
    ap.add_argument("--out", default="evaluations/artifacts/intermediate_node_sight_probe_20261220.json")
    a = ap.parse_args()

    t0, c0 = time.monotonic(), time.process_time()
    from spec_env import apply_spec_env
    spec_report = apply_spec_env(str(REPO / a.spec))
    import numpy as np
    import onnxruntime as ort
    import corpus_io
    import mosaic_rust as mr
    from neural_net import action_to_id
    from runtime_block import laufzeit_block

    rng = random.Random(a.seed)
    files = sorted(f for p in a.pattern for f in glob.glob(str(REPO / p)))
    ref_files = sorted(f for p in a.ref_pattern for f in glob.glob(str(REPO / p)))[::a.ref_every]
    if a.max_files:
        files, ref_files = files[:a.max_files], ref_files[:a.max_files]
    log(f"[probe] Hauptkorpus {len(files)} Dateien, Vergleichskorpus {len(ref_files)} Dateien")

    opts = ort.SessionOptions()
    opts.intra_op_num_threads = 4
    sess = ort.InferenceSession(str(REPO / a.model), sess_options=opts, providers=["CPUExecutionProvider"])
    flat_width = int(sess.get_inputs()[1].shape[1])
    log(f"[probe] ONNX Flach-Breite {flat_width}")

    t_a = time.monotonic()
    part_a, totals, b_res, c_res = scan_corpus(files, action_to_id, corpus_io, rng, True, a.b_cap, a.c_pool, "main")
    t_a_main = time.monotonic() - t_a
    part_a_ref, totals_ref, _, _ = scan_corpus(ref_files, action_to_id, corpus_io, rng, False, 0, 0, "ref") if ref_files else ({}, {}, None, None)

    t_b = time.monotonic()
    part_b, n_b_rows = run_part_b(b_res, sess, mr, np, flat_width)
    t_b = time.monotonic() - t_b

    part_c, c_meta, t_c = run_part_c(c_res, mr, str(REPO / a.model), str(REPO / a.spec), a.sims, a.threads, rng,
                                     a.c_alts, a.c_per_kind, action_to_id, sess, np, flat_width)

    result = {
        "probe": "tools/probes/intermediate_node_sight_probe.py",
        "prereg": "evaluations/PREREG_entity_input_sight_gaps.md par.6",
        "hinweis_last": "Waehrend des Laufs lief andere CPU-Last; die Laufzeit ist GEBREMST und keine Planungsgroesse.",
        "model": a.model, "spec": a.spec, "spec_env": spec_report, "onnx_flat_width": flat_width,
        "corpus_pattern": a.pattern, "corpus_ref_pattern": a.ref_pattern, "ref_every_nth_file": a.ref_every,
        "main_corpus": totals, "ref_corpus": totals_ref,
        "units": {
            "part_a.*.n_records": "Records (Entscheidungen, beide Spieler) je Knotenart; Grundmenge: alle Records der Hauptkorpus-Dateien; Gruppen ueberlappen (moon = moon_s1+s2+s3plus; stone enthaelt stone_only)",
            "part_a.*.records_per_game": "Records je Partie (Grundmenge: Partien des Korpus, beide Spieler zusammen)",
            "part_a.*.share_of_all_records / share_of_drafting_records": "Anteil an allen Records bzw. an den Drafting-Records (phase != tiling)",
            "part_a.*.n_legal_options": "Histogramm: Zahl legaler Aktions-IDs je Record (Grundmenge: Records der Knotenart)",
            "part_a.*.policy_top1_mass_ge2_options / policy_entropy_nats_ge2_options": "Record-Feld `policy` (Suchziel), nach Aktions-ID summiert, auf die legalen IDs normiert; Grundmenge: Records der Knotenart mit >= 2 legalen IDs und gueltigem Policy-Ziel; Einheit Masse (0-1) bzw. nats",
            "part_a.*.n_records_with_pending_stage_field": "Records, deren `state` das Feld `pending_stage` traegt (Zustand-JSON), je Knotenart",
            "part_b.*": "Grundmenge: Reservoir-Stichprobe (Obergrenze b-cap) je Knotenart mit >= 2 legalen IDs und gueltigem Policy-Ziel; Prior = ONNX-Policy-Logits auf den legalen IDs, softmax; Einheiten: top1_agreement Anteil, prior_mass Masse 0-1, kl_search_to_prior nats",
            "part_c.*": "Grundmenge: Reservoir-Stichprobe je Knotenart mit gebauten Alternativen; je Record die tatsaechliche erste Stufe plus bis zu c-alts Alternativen, ARENA-Suche an diesem Knoten; q = Wurzel-Kind-q der Suche (Skala der Suche, Sicht des Ziehenden); Anteile je Record, q-Verlust je Alternative",
        },
        "part_a_frequency_and_decisiveness": part_a,
        "part_a_reference_corpus": part_a_ref,
        "part_b_blind_prior_vs_search": part_b,
        "part_c_first_stage_blindness": {
            "meta": c_meta,
            "per_kind": part_c,
            "not_covered": {
                "stack_slot": "erste Stufe = Zug-/Stopp-Entscheidung und gezogene Platten; keine schwebende Wahl, die sich im Exact-JSON einzeln umschreiben liesse",
                "stack_peek_stop": "keine Zwischenstufe",
                "moon_s1": "keine erste Stufe vorhanden (keine Steine gewaehlt)",
            },
            "alt_construction": {
                "rot_display": "andere (Platte, Slot) aus den choose_dome_slot-Aktionen des Vorgaenger-Records",
                "rot_stack": "andere Rueckgabe-Kopf-Platte in return_order (Rest in Reihenfolge); Platte und Slot unveraendert",
                "moon": "andere Folge gewaehlter Steine gleicher Laenge aus derselben Multimenge (Reststeine entsprechend)",
                "return_first": "andere gezogene Platte als gewaehlte, gleicher Slot; Legalitaet am Slot NICHT geprueft",
            },
        },
        "n_part_b_rows": n_b_rows,
        "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=a.threads, n_units=totals["n_records"], unit="record"),
        "laufzeit_teile_s": {"a_haupt": round(t_a_main, 1), "b": round(t_b, 1), "c": round(t_c, 1)},
    }
    out = REPO / a.out
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, indent=1, ensure_ascii=False, default=str), encoding="utf-8")
    log(f"[probe] geschrieben: {a.out}")


if __name__ == "__main__":
    main()
