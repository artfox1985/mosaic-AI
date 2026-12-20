# -*- coding: utf-8 -*-
"""Vorderseiten-Sonde: sieht das Champion-Netz am Knoten "Stapelwahl nach dem Aufhoeren", WELCHE Platten gezogen wurden?

Auftrag: `evaluations/PREREG_entity_input_sight_gaps.md` par.2 / par.6a, Befund N.2. Nachfolger der Knotenart
`stack_slot` aus `intermediate_node_sight_probe.py` (dort ausdruecklich NICHT abgedeckt).

Knoten: Record mit Typmenge der legalen Aktionen genau {choose_draw_stack_slot} (Stapelwahl nach dem Aufhoeren;
`state.stack_draw_stopped` wahr, `pending_stack_draw` nicht leer, kein `pending_stage`).

ZWILLING (was er aendert, und nur das):
  Eine der gezogenen Platten D[j] (Design a) wird gegen eine Platte b getauscht, die im UNBEKANNTEN Praefix des
  verdeckten Stapels liegt (`dome_pool_order_exact[:dome_pool_view.unknown_prefix]`, also nicht in einem
  bekannten Rueckgabeblock) und DIESELBE RUECKSEITE hat (`bonus > 0` gleich: beide Spezial oder beide Wild,
  also gleiche Typ-Zaehler, gleiche oberste-Platte-Typ-Angabe, gleicher Wild-Anteil). Danach gilt im Zwilling:
    - `state.pending_stack_draw[j]` = Vorderseite von b (Katalog aus den Records des Korpus, `catalog_*`),
    - `state.dome_pool_mask`: Bit a = 1, Bit b = 0 (nach dem Aufhoeren zeigt die Maske nur den Stapel),
    - `state_exact_fields.dome_pool_order_exact`: b an seiner Stelle durch a ersetzt (selbe Position, selbe Rueckseite).
  Alles andere (Auslage, Bretter, Beutel, Chips, Runde, Spieler, bekannte Bloecke) bleibt Byte fuer Byte.
  Die abgeleiteten Felder werden nicht von Hand fortgeschrieben, sondern von der ENGINE neu hergeleitet:
  `state_json_to_exact_json(patched)` (Wheel: json_to_state -> state_to_json_exact) liefert das JSON, aus dem
  die Merkmale gebaut werden; die Handpatches (Maske, gezogene Platte) werden dagegen geprueft
  (`consistency` im Artefakt). Kontrolle: dasselbe Rueckschreiben am UNVERAENDERTEN Zustand muss die Merkmale des
  Records bitgleich lassen (`control_reexport_original`), sonst wuerde die Rueckschreibung selbst messen.
  Die Wahlaktionen des Zwillings werden von der Engine neu erzeugt (Legalitaet je Platte und Slot kann sich
  aendern); `pending_index` ist ein Rang nach `tile_id` (action_dict.rs), der Tausch kann ihn verschieben.

Teile
-----
A  Eingang: je Paar Zahl und Indizes der abweichenden Flachwerte (920) und Planes-Werte (79 x 6 x 6).
B  Prior: ONNX-Policy (Eingang wie im Spiel) am Original und am Zwilling. Zwei Ebenen: ID-Ebene (Aktions-ID)
   und PLATTEN-Ebene (Schluessel = (Platte, Slot); die getauschte Platte heisst im Original a und im Zwilling b,
   beide tragen dasselbe Etikett "swapped"). Verglichen wird auf der Menge, die beide Seiten legal haben.
C  Suche: Arena-Suche (Spec des Champions) am Original gegen Zwilling, dazu Kontrolle Seed-Rauschen
   (Original mit zweitem Such-Seed). Wahl wird auf Plattenebene verglichen.
Z  Zusatz-Zaehlung ueber alle `stack_slot`-Records der gelesenen Dateien.

Kein Eingriff an der Engine: nur bestehende Python-Einstiege des installierten Wheels.
"""
from __future__ import annotations

import re
import argparse
import copy
import glob
import json
import math
import os
import random
import subprocess
import sys
import time
from collections import Counter, defaultdict
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
for p in (REPO, REPO / "engine" / "py", REPO / "tools", REPO / "tools" / "probes"):
    sys.path.insert(0, str(p))

from intermediate_node_sight_probe import (EPS_LIST, NUM_PLANES_VALUES, kinds_of, stable_seed,  # noqa: E402
                                           summary, union_state)

MASK_OFFSET = 8  # DOME_POOL_MASK_OFFSET (features.rs)
MASK_LEN = 18


def log(msg):
    print(msg, flush=True)


def process_snapshot():
    """Lastlage: laufende python/cargo/rustc-Prozesse (Name, Kommandozeile gekuerzt)."""
    try:
        out = subprocess.run(
            ["powershell", "-NoProfile", "-Command",
             "Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python|cargo|rustc|maturin' } | "
             "ForEach-Object { '{0}|{1}|{2}' -f $_.ProcessId, $_.Name, $_.CommandLine }"],
            capture_output=True, text=True, encoding="utf-8", timeout=60).stdout
    except Exception as e:  # noqa: BLE001
        return [f"nicht lesbar: {e}"]
    rows = []
    for ln in out.splitlines():
        if ln.strip():
            pid, name, cmd = (ln.split("|", 2) + ["", ""])[:3]
            # Oeffentliches Repo: den Pfad des Interpreters weglassen, nur die Argumente behalten.
            cmd = re.sub(r'^"?[A-Za-z]:\\\S*?python(\.exe)?"?\s*', "python ", cmd)
            rows.append({"pid": pid, "name": name, "cmd": cmd[:140]})
    return rows


def is_special(tile_json):
    return (tile_json.get("bonus") or 0) > 0


# --------------------------------------------------------------------------
# Korpus
# --------------------------------------------------------------------------
def scan(files, corpus_io):
    cands, catalog_variants = [], defaultdict(Counter)
    n_rec = 0
    t0 = time.monotonic()
    for fi, f in enumerate(files):
        recs = corpus_io.load_records(f)
        for idx, r in enumerate(recs):
            n_rec += 1
            st = r["state"]
            for t in list(st.get("dome_display") or []) + list(st.get("pending_stack_draw") or []):
                if all(sp.get("filled") is None for sp in t["spaces"]):
                    catalog_variants[t["id"]][json.dumps(t, sort_keys=True)] += 1
            if kinds_of(r) == {"choose_draw_stack_slot"} and st.get("stack_draw_stopped") and st.get("pending_stack_draw"):
                cands.append((os.path.basename(f), idx, r))
        del recs
        if (fi + 1) % 10 == 0 or fi + 1 == len(files):
            log(f"[scan] {fi + 1}/{len(files)} Dateien, {n_rec} Records, {len(cands)} stack_slot, {time.monotonic() - t0:.0f} s")
    return cands, catalog_variants, n_rec


def partners_for(rec, catalog):
    """Je gezogener Platte j: Liste moeglicher Tauschpartner-IDs (gleiche Rueckseite, im unbekannten Praefix,
    nicht selbst gezogen, im Katalog vorhanden)."""
    st, ex = rec["state"], rec["state_exact_fields"]
    draw = st["pending_stack_draw"]
    order = ex["dome_pool_order_exact"]
    n_unknown = (st.get("dome_pool_view") or {}).get("unknown_prefix", len(order))
    prefix = order[:n_unknown]
    drawn_ids = {t["id"] for t in draw}
    out = []
    for t in draw:
        sp = is_special(t)
        out.append([b for b in prefix if b not in drawn_ids and b in catalog and is_special(catalog[b]) == sp])
    return out


def build_twin(rec, j, b, catalog):
    st = copy.deepcopy(rec["state"])
    ex = copy.deepcopy(rec["state_exact_fields"])
    a = st["pending_stack_draw"][j]["id"]
    st["pending_stack_draw"][j] = copy.deepcopy(catalog[b])
    mask = st["dome_pool_mask"]
    mask[a], mask[b] = 1, 0
    order = ex["dome_pool_order_exact"]
    order[order.index(b)] = a
    return st, ex, a


def to_union(st, ex):
    u = dict(st)
    u.update(ex)
    u["log_exact"] = []
    return u


# --------------------------------------------------------------------------
# Merkmale und Aktionskarte
# --------------------------------------------------------------------------
def features_920(js, mr, np, widen_features, flat_width, state_for_widen):
    planes, _ = mr.state_planes_from_json(js)
    flat = mr.state_features_from_json(js)
    row = np.concatenate([np.asarray(planes, np.float32), np.asarray(flat, np.float32)])[None, :]
    return widen_features(row, [state_for_widen], NUM_PLANES_VALUES, flat_width)[0]


def softmax_sub(lg, ids, np):
    sub = lg[ids].astype(np.float64)
    e = np.exp(sub - sub.max())
    return e / e.sum()


def action_key(child, label_of_tile):
    """(Platten-Etikett, slot_row, slot_col) aus dem Aktions-Dict eines Kindes."""
    a = child["action"]
    return (label_of_tile(a), a.get("slot_row"), a.get("slot_col"))


def tile_of_action(a):
    for k in ("chosen_id", "tile_id", "dome_tile_id"):
        if k in a:
            return a[k]
    return None


def kl(p, q, keys):
    s = 0.0
    for k in keys:
        pk = p.get(k, 0.0)
        if pk > 0:
            s += pk * (math.log(pk) - math.log(max(q.get(k, 0.0), 1e-12)))
    return s


# --------------------------------------------------------------------------
def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--model", default="models/alphazero_g3-b18s2_leafeu.onnx")
    ap.add_argument("--spec", default="models/g3-b18s2.spec.json")
    ap.add_argument("--pattern", nargs="+",
                    default=["data/selfplay_g2-b90s1-policy_*.pkl", "data/selfplay_g2-b90s2-policy_*.pkl"])
    ap.add_argument("--every", type=int, default=8, help="jede n-te Datei je Muster")
    ap.add_argument("--max-pairs-ab", type=int, default=1000)
    ap.add_argument("--c-budget-s", type=float, default=900.0, help="Wanduhr-Deckel fuer Teil C")
    ap.add_argument("--c-chunk", type=int, default=40, help="Paare je Suchbatch in Teil C")
    ap.add_argument("--sims", type=int, default=565)
    ap.add_argument("--b-sims", type=int, default=8, help="Mini-Suche nur um die legalen Aktionen des Zwillings zu erhalten")
    ap.add_argument("--threads", type=int, default=8)
    ap.add_argument("--seed", type=int, default=20261220)
    ap.add_argument("--max-files", type=int, default=0)
    ap.add_argument("--out", default="evaluations/artifacts/stack_front_sight_probe_20261220.json")
    a = ap.parse_args()

    t0, c0 = time.monotonic(), time.process_time()
    load_before = process_snapshot()
    from spec_env import apply_spec_env
    spec_report = apply_spec_env(str(REPO / a.spec))
    import numpy as np
    import onnxruntime as ort
    import corpus_io
    import mosaic_rust as mr
    from entity_native_margin_parity import widen_features
    from runtime_block import laufzeit_block

    rng = random.Random(a.seed)
    files = []
    for pat in a.pattern:
        files += sorted(glob.glob(str(REPO / pat)))[::a.every]
    if a.max_files:
        files = files[:a.max_files]
    log(f"[probe] {len(files)} Dateien")

    opts = ort.SessionOptions()
    opts.intra_op_num_threads = 4
    sess = ort.InferenceSession(str(REPO / a.model), sess_options=opts, providers=["CPUExecutionProvider"])
    flat_width = int(sess.get_inputs()[1].shape[1])
    log(f"[probe] ONNX Flach-Breite {flat_width}")

    t_scan = time.monotonic()
    cands, cat_var, n_rec = scan(files, corpus_io)
    t_scan = time.monotonic() - t_scan
    catalog = {i: json.loads(c.most_common(1)[0][0]) for i, c in cat_var.items()}
    catalog_info = {"n_designs_found": len(catalog), "designs_with_more_than_one_variant":
                    {str(i): len(c) for i, c in cat_var.items() if len(c) > 1}}
    log(f"[probe] Katalog {len(catalog)} Designs, {len(cands)} stack_slot-Records")

    # ---- Z: Zusatzzaehlung ueber ALLE stack_slot-Records -----------------------------------------------
    n_drawn_hist, over4_ids, with_any_partner, with_partner_every = Counter(), 0, 0, 0
    partner_counts = []
    for _, _, r in cands:
        draw = r["state"]["pending_stack_draw"]
        n_drawn_hist[len(draw)] += 1
        if len({t["id"] for t in draw}) > 4:
            over4_ids += 1
        pl = partners_for(r, catalog)
        with_any_partner += int(any(pl))
        with_partner_every += int(all(pl))
        partner_counts.extend(len(x) for x in pl)
    n_cand = len(cands)
    part_z = {
        "n_stack_slot_records": n_cand,
        "n_drawn_plates_histogram": dict(sorted(n_drawn_hist.items())),
        "n_records_with_more_than_4_distinct_drawn_plates": over4_ids,
        "n_records_with_at_least_one_drawn_plate_having_same_back_partner_in_unknown_prefix": with_any_partner,
        "n_records_where_every_drawn_plate_has_such_a_partner": with_partner_every,
        "partners_per_drawn_plate": summary(partner_counts),
        "n_drawn_plates_total": len(partner_counts),
        "share_of_drawn_plates_with_partner": (sum(1 for x in partner_counts if x) / len(partner_counts)) if partner_counts else None,
    }

    # ---- Zwillinge bauen -------------------------------------------------------------------------------
    rng.shuffle(cands)
    pairs = []
    for fname, idx, r in cands:
        pl = partners_for(r, catalog)
        js_ = [j for j, x in enumerate(pl) if x]
        if not js_:
            continue
        j = rng.choice(js_)
        b = rng.choice(pl[j])
        pairs.append({"file": fname, "idx": idx, "rec": r, "j": j, "b": b})
        if len(pairs) >= a.max_pairs_ab:
            break
    log(f"[probe] {len(pairs)} Paare gebaut (von {n_cand} Records)")

    # ---- A und B ---------------------------------------------------------------------------------------
    t_ab = time.monotonic()
    diff_flat_idx, diff_planes_idx = Counter(), Counter()
    n_flat_diff, n_planes_diff = [], []
    n_blind, n_mask_only = 0, 0
    consistency = Counter()
    control_bad = 0
    patched_vs_reexport_bad = 0
    control_noise_idx = Counter()
    ctrl_n = 0
    prepared = []  # (pair, orig_union, twin_union, feats_o, feats_t, label_fn)
    for pi, p in enumerate(pairs):
        r = p["rec"]
        tst, tex, orig_id = build_twin(r, p["j"], p["b"], catalog)
        p["a_id"] = orig_id
        o_union, t_union = to_union(r["state"], r["state_exact_fields"]), to_union(tst, tex)
        # Rueckschreibung durch die Engine
        o_re = json.loads(mr.state_json_to_exact_json(json.dumps(o_union), 1))
        t_re = json.loads(mr.state_json_to_exact_json(json.dumps(t_union), 1))
        # Pruefung der Handpatches gegen die Engine-Herleitung
        consistency["pairs"] += 1
        consistency["mask_equal"] += int(t_re["dome_pool_mask"] == tst["dome_pool_mask"])
        consistency["pending_stack_draw_equal"] += int(t_re["pending_stack_draw"] == tst["pending_stack_draw"])
        consistency["stack_draw_stopped_kept"] += int(bool(t_re.get("stack_draw_stopped")))
        consistency["top_type_equal"] += int(t_re.get("dome_stack_top_type") == r["state"].get("dome_stack_top_type"))
        consistency["wild_frac_equal"] += int(t_re.get("dome_wild_remaining_frac") == r["state"].get("dome_wild_remaining_frac"))
        # Merkmale: Original aus dem Record, Original aus Rueckschreibung (Kontrolle), Zwilling aus Rueckschreibung
        f_rec = features_920(json.dumps(r["state"]), mr, np, widen_features, flat_width, r["state"])
        f_ore = features_920(json.dumps(o_re), mr, np, widen_features, flat_width, o_re)
        f_twin = features_920(json.dumps(tst), mr, np, widen_features, flat_width, tst)  # Zwilling: gepatchter state
        f_twin_re = features_920(json.dumps(t_re), mr, np, widen_features, flat_width, t_re)
        ctrl_n += 1
        noise_idx = set(np.nonzero(f_rec != f_ore)[0].tolist())
        control_bad += int(bool(noise_idx))
        control_noise_idx.update(i - NUM_PLANES_VALUES for i in noise_idx)
        resid = [i for i in np.nonzero(f_twin != f_twin_re)[0].tolist() if i not in noise_idx]
        patched_vs_reexport_bad += int(bool(resid))
        d = np.nonzero(f_rec != f_twin)[0]
        dp = d[d < NUM_PLANES_VALUES]
        df = d[d >= NUM_PLANES_VALUES] - NUM_PLANES_VALUES
        n_planes_diff.append(int(len(dp)))
        n_flat_diff.append(int(len(df)))
        for i in dp:
            diff_planes_idx[int(i)] += 1
        for i in df:
            diff_flat_idx[int(i)] += 1
        if len(d) == 0:
            n_blind += 1
        elif len(dp) == 0 and all(MASK_OFFSET <= i < MASK_OFFSET + MASK_LEN for i in df):
            n_mask_only += 1
        p["f_o"], p["f_t"] = f_rec, f_twin
        p["o_union"], p["t_union"] = o_union, t_union
        p["t_state_reexport"] = t_re
        if (pi + 1) % 200 == 0:
            log(f"[A] {pi + 1}/{len(pairs)} Paare, {time.monotonic() - t_ab:.0f} s")

    part_a = {
        "n_pairs": len(pairs),
        "n_pairs_zero_differences_blind": n_blind,
        "n_pairs_only_mask_bits_differ": n_mask_only,
        "n_pairs_other_differences": len(pairs) - n_blind - n_mask_only,
        "flat_values_differing_per_pair": summary(n_flat_diff),
        "planes_values_differing_per_pair": summary(n_planes_diff),
        "flat_index_histogram_pairs_where_index_differs": {str(k): v for k, v in sorted(diff_flat_idx.items())},
        "planes_index_histogram_pairs_where_index_differs": {str(k): v for k, v in sorted(diff_planes_idx.items())},
        "flat_indices_are_relative_to_flat_start": True,
        "mask_flat_index_range": [MASK_OFFSET, MASK_OFFSET + MASK_LEN - 1],
        "control_reexport_original": {"n": ctrl_n, "n_features_not_bit_equal_to_record": control_bad,
                                      "flat_indices_that_differ_in_control": {str(k): v for k, v in sorted(control_noise_idx.items())},
                                      "note": "Rueckschreibung (json_to_state) verliert Information in diesen Indizes; deshalb werden die Zwilling-Merkmale aus dem gepatchten `state` gebaut, nicht aus der Rueckschreibung"},
        "patched_twin_vs_reexported_twin": {"n": ctrl_n, "n_pairs_differ_outside_control_noise": patched_vs_reexport_bad},
        "consistency_handpatch_vs_engine": dict(consistency),
    }
    log(f"[A] blind {n_blind}, nur Maske {n_mask_only}, sonst {len(pairs) - n_blind - n_mask_only}")

    # ---- B: legale Aktionen der Zwillinge ueber Mini-Suche, Prior aus ONNX ---------------------------------
    model = str(REPO / a.model)
    spec = str(REPO / a.spec)
    jobs = []
    for pi, p in enumerate(pairs):
        jobs.append(json.dumps(p["o_union"]))
        jobs.append(json.dumps(p["t_union"]))
    seeds = [stable_seed("b", i) for i in range(len(jobs))]
    mini = []
    for s0 in range(0, len(jobs), 200):
        outs = mr.net_search_root_report_states_json_batch(jobs[s0:s0 + 200], model, a.b_sims, 1.5,
                                                           seeds[s0:s0 + 200], spec, a.threads)
        mini.extend(json.loads(o) for o in outs)
        log(f"[B] Mini-Suchen {min(s0 + 200, len(jobs))}/{len(jobs)}, {time.monotonic() - t_ab:.0f} s")
    id_stats = {"n": 0, "same_legal_id_set": 0, "same_legal_plate_set": 0, "max_dev": [], "top1_differs": 0, "kl": [],
                "swapped_plate_id_changes": 0, "n_single_option": 0, "n_error": 0}
    pl_stats = {"n": 0, "max_dev": [], "top1_differs": 0, "kl": [], "swapped_mass_orig": [], "swapped_mass_twin": []}
    pl_identical = 0
    for pi, p in enumerate(pairs):
        mo, mt = mini[2 * pi], mini[2 * pi + 1]
        if "error" in mo or "error" in mt:
            id_stats["n_error"] += 1
            continue
        if not mo.get("children") or not mt.get("children"):
            id_stats["n_single_option"] += 1
            continue
        a_id, b_id = p["a_id"], p["b"]
        ch_o, ch_t = mo["children"], mt["children"]
        ids_o = sorted(c["action_id"] for c in ch_o)
        ids_t = sorted(c["action_id"] for c in ch_t)
        id_stats["n"] += 1
        # Platten-Etiketten: im Original ist a die getauschte Platte, im Zwilling b
        lab_o = lambda act, a_=a_id: "swapped" if tile_of_action(act) == a_ else tile_of_action(act)
        lab_t = lambda act, b_=b_id: "swapped" if tile_of_action(act) == b_ else tile_of_action(act)
        key_o = {c["action_id"]: action_key(c, lab_o) for c in ch_o}
        key_t = {c["action_id"]: action_key(c, lab_t) for c in ch_t}
        # ONNX-Prior
        lg_o = sess.run(["policy"], {"planes": p["f_o"][:NUM_PLANES_VALUES].reshape(1, 79, 6, 6).astype(np.float32),
                                     "state": p["f_o"][NUM_PLANES_VALUES:].reshape(1, -1).astype(np.float32)})[0][0]
        lg_t = sess.run(["policy"], {"planes": p["f_t"][:NUM_PLANES_VALUES].reshape(1, 79, 6, 6).astype(np.float32),
                                     "state": p["f_t"][NUM_PLANES_VALUES:].reshape(1, -1).astype(np.float32)})[0][0]
        pr_o = dict(zip(ids_o, softmax_sub(lg_o, ids_o, np).tolist()))
        pr_t = dict(zip(ids_t, softmax_sub(lg_t, ids_t, np).tolist()))
        # ID-Ebene
        if ids_o == ids_t:
            id_stats["same_legal_id_set"] += 1
            id_stats["max_dev"].append(max(abs(pr_o[i] - pr_t[i]) for i in ids_o))
            id_stats["top1_differs"] += int(max(ids_o, key=lambda i: pr_o[i]) != max(ids_t, key=lambda i: pr_t[i]))
            id_stats["kl"].append(kl(pr_o, pr_t, ids_o))
        sw_o = next((c["action_id"] for c in ch_o if key_o[c["action_id"]][0] == "swapped"), None)
        sw_t = next((c["action_id"] for c in ch_t if key_t[c["action_id"]][0] == "swapped"), None)
        id_stats["swapped_plate_id_changes"] += int(sw_o != sw_t)
        # Plattenebene
        pk_o = {key_o[i]: pr_o[i] for i in ids_o}
        pk_t = {key_t[i]: pr_t[i] for i in ids_t}
        if set(pk_o) == set(pk_t) and len(pk_o) == len(ids_o) and len(pk_t) == len(ids_t):
            id_stats["same_legal_plate_set"] += 1
            pl_stats["n"] += 1
            keys = sorted(pk_o, key=str)
            pl_stats["max_dev"].append(max(abs(pk_o[k] - pk_t[k]) for k in keys))
            pl_stats["top1_differs"] += int(max(keys, key=lambda k: pk_o[k]) != max(keys, key=lambda k: pk_t[k]))
            pl_stats["kl"].append(kl(pk_o, pk_t, keys))
            pl_stats["swapped_mass_orig"].append(sum(v for k, v in pk_o.items() if k[0] == "swapped"))
            pl_stats["swapped_mass_twin"].append(sum(v for k, v in pk_t.items() if k[0] == "swapped"))
            pl_identical += int(pl_stats["max_dev"][-1] == 0.0)
        p["key_o"], p["key_t"] = key_o, key_t
    t_ab = time.monotonic() - t_ab

    def share(x, n):
        return x / n if n else None

    part_b = {
        "n_pairs_in": len(pairs),
        "n_pairs_single_legal_option_or_error": id_stats["n_single_option"] + id_stats["n_error"],
        "n_pairs_evaluated": id_stats["n"],
        "id_level": {
            "n_pairs_same_legal_id_set": id_stats["same_legal_id_set"],
            "max_abs_prior_dev_over_legal_ids": summary(id_stats["max_dev"]),
            "share_pairs_max_dev_gt_1e-6": share(sum(1 for x in id_stats["max_dev"] if x > 1e-6), len(id_stats["max_dev"])),
            "share_pairs_top1_differs": share(id_stats["top1_differs"], id_stats["same_legal_id_set"]),
            "kl_orig_to_twin_nats": summary(id_stats["kl"]),
            "n_pairs_swapped_plate_has_different_action_id": id_stats["swapped_plate_id_changes"],
        },
        "plate_level": {
            "n_pairs_same_legal_plate_slot_set": pl_stats["n"],
            "max_abs_prior_dev_over_plate_slot_keys": summary(pl_stats["max_dev"]),
            "share_pairs_max_dev_gt_1e-6": share(sum(1 for x in pl_stats["max_dev"] if x > 1e-6), len(pl_stats["max_dev"])),
            "share_pairs_top1_differs": share(pl_stats["top1_differs"], pl_stats["n"]),
            "kl_orig_to_twin_nats": summary(pl_stats["kl"]),
            "prior_mass_on_swapped_plate_original": summary(pl_stats["swapped_mass_orig"]),
            "prior_mass_on_swapped_plate_twin": summary(pl_stats["swapped_mass_twin"]),
            "n_pairs_bit_identical_plate_level": pl_identical,
        },
        "what_was_compared": "ID-Ebene: ONNX-Softmax je Seite ueber die eigenen legalen Aktions-IDs, verglichen auf Paaren mit gleicher ID-Menge. "
                             "Plattenebene: dieselben Softmax-Werte, aber je Aktion neu gekeyt auf (Platten-Etikett, Slot); die getauschte Platte heisst "
                             "im Original a, im Zwilling b, beide 'swapped'; verglichen auf Paaren mit gleicher (Platte, Slot)-Menge.",
    }
    log(f"[B] fertig, {t_ab:.0f} s (A+B)")

    # ---- C: Suche ------------------------------------------------------------------------------------------
    t_c = time.monotonic()
    order = list(range(len(pairs)))
    rng.shuffle(order)
    cst = {"n": 0, "chosen_differs_plate": 0, "chosen_differs_id": 0, "noise_n": 0, "noise_flip": 0,
           "same_plate_set": 0, "n_single": 0, "n_err": 0,
           "twin_no_common_acc": {e: 0 for e in EPS_LIST}, "noise_no_common_acc": {e: 0 for e in EPS_LIST},
           "prior_dev": [], "sims_eff": Counter(), "swapped_chosen_orig": 0, "swapped_chosen_twin": 0}
    done = 0
    for s0 in range(0, len(order), a.c_chunk):
        if time.monotonic() - t_c > a.c_budget_s:
            break
        idxs = order[s0:s0 + a.c_chunk]
        jb, sd = [], []
        for pi in idxs:
            p = pairs[pi]
            jb += [json.dumps(p["o_union"]), json.dumps(p["t_union"]), json.dumps(p["o_union"])]
            sd += [stable_seed("c", p["file"], p["idx"], 0), stable_seed("c", p["file"], p["idx"], 0),
                   stable_seed("c2", p["file"], p["idx"], 0)]
        outs = [json.loads(o) for o in mr.net_search_root_report_states_json_batch(jb, model, a.sims, 1.5, sd, spec, a.threads)]
        for k, pi in enumerate(idxs):
            p = pairs[pi]
            ro, rt, rn = outs[3 * k], outs[3 * k + 1], outs[3 * k + 2]
            done += 1
            if any("error" in x for x in (ro, rt, rn)):
                cst["n_err"] += 1
                continue
            if not ro.get("children") or not rt.get("children"):
                cst["n_single"] += 1
                continue
            a_id, b_id = p["a_id"], p["b"]
            lab_o = lambda act, a_=a_id: "swapped" if tile_of_action(act) == a_ else tile_of_action(act)
            lab_t = lambda act, b_=b_id: "swapped" if tile_of_action(act) == b_ else tile_of_action(act)
            ko = {c["action_id"]: action_key(c, lab_o) for c in ro["children"]}
            kt = {c["action_id"]: action_key(c, lab_t) for c in rt["children"]}
            kn = {c["action_id"]: action_key(c, lab_o) for c in rn["children"]}
            if set(ko.values()) != set(kt.values()) or len(set(ko.values())) != len(ko) or len(set(kt.values())) != len(kt):
                continue
            cst["same_plate_set"] += 1
            cst["n"] += 1
            cst["sims_eff"][ro.get("sims_effective")] += 1
            plate_o, plate_t = ko[ro["chosen_id"]], kt[rt["chosen_id"]]
            cst["chosen_differs_plate"] += int(plate_o != plate_t)
            cst["chosen_differs_id"] += int(ro["chosen_id"] != rt["chosen_id"])
            cst["swapped_chosen_orig"] += int(plate_o[0] == "swapped")
            cst["swapped_chosen_twin"] += int(plate_t[0] == "swapped")
            po = {ko[c["action_id"]]: c["prior"] for c in ro["children"]}
            pt = {kt[c["action_id"]]: c["prior"] for c in rt["children"]}
            cst["prior_dev"].append(max(abs(po[x] - pt[x]) for x in po))
            cst["noise_n"] += 1
            cst["noise_flip"] += int(kn[rn["chosen_id"]] != plate_o)

            def acc(rep, kmap, eps):
                qs = {kmap[c["action_id"]]: c["q"] for c in rep["children"] if c.get("q") is not None and (c.get("visits") or 0) > 0}
                if not qs:
                    return set()
                m = max(qs.values())
                return {x for x, v in qs.items() if v >= m - eps}
            for e in EPS_LIST:
                ao, at, an = acc(ro, ko, e), acc(rt, kt, e), acc(rn, kn, e)
                cst["twin_no_common_acc"][e] += int(len(ao & at) == 0)
                cst["noise_no_common_acc"][e] += int(len(ao & an) == 0)
        log(f"[C] {done}/{len(order)} Paare, {cst['n']} auswertbar, {time.monotonic() - t_c:.0f} s")
    t_c = time.monotonic() - t_c
    n = cst["n"]
    part_c = {
        "n_pairs_searched": done,
        "n_pairs_evaluated_same_plate_slot_set": n,
        "n_pairs_single_option": cst["n_single"], "n_pairs_error": cst["n_err"],
        "sims_arg": a.sims, "sims_effective_seen": dict(cst["sims_eff"]),
        "twin_chosen_plate_differs": {"n": n, "count": cst["chosen_differs_plate"], "share": share(cst["chosen_differs_plate"], n)},
        "twin_chosen_action_id_differs": {"n": n, "count": cst["chosen_differs_id"], "share": share(cst["chosen_differs_id"], n)},
        "noise_seed_repeat_chosen_differs": {"n": cst["noise_n"], "count": cst["noise_flip"], "share": share(cst["noise_flip"], cst["noise_n"])},
        "search_prior_max_abs_dev_orig_vs_twin_plate_level": summary(cst["prior_dev"]),
        "share_pairs_search_prior_dev_gt_1e-6": share(sum(1 for x in cst["prior_dev"] if x > 1e-6), len(cst["prior_dev"])),
        "twin_no_common_acceptable_action_by_eps": {str(e): {"n": n, "count": cst["twin_no_common_acc"][e], "share": share(cst["twin_no_common_acc"][e], n)} for e in EPS_LIST},
        "noise_no_common_acceptable_action_by_eps": {str(e): {"n": cst["noise_n"], "count": cst["noise_no_common_acc"][e], "share": share(cst["noise_no_common_acc"][e], cst["noise_n"])} for e in EPS_LIST},
        "swapped_plate_chosen": {"original": cst["swapped_chosen_orig"], "twin": cst["swapped_chosen_twin"], "n": n},
    }

    load_after = process_snapshot()
    result = {
        "probe": "tools/probes/stack_front_sight_probe.py",
        "prereg": "evaluations/PREREG_entity_input_sight_gaps.md par.2/par.6a (Befund N.2)",
        "model": a.model, "spec": a.spec, "spec_env": spec_report, "onnx_flat_width": flat_width,
        "corpus": {"pattern": a.pattern, "every_nth_file": a.every, "n_files": len(files), "n_records": n_rec,
                   "hinweis": "Der in der Vorlage genutzte Korpus selfplay_g3-b20s{1,2}-dagger-r1b_* liegt im Baum nicht mehr (data/ traegt nur noch die Manifeste); "
                              "ersatzweise g2-b90s{1,2}-policy (Champion-Fenster, Entity-Format mit state_exact_fields)."},
        "catalog": catalog_info,
        "last_lage": {"vor_start": load_before, "nach_ende": load_after,
                      "hinweis": "Keine Arena/Self-Play/Training-Prozesse beim Start; die gelisteten python-Prozesse sind Nebenlast (Laufzeit GEBREMST, keine Planungsgroesse)."},
        "units": {
            "part_z": "Grundmenge: stack_slot-Records (Einheit Record = Entscheidung) der gelesenen Dateien; Platten = Eintraege in state.pending_stack_draw",
            "part_a/b": "Grundmenge: Paare (ein Zwilling je Record, ein zufaellig gewaehlter Tausch); Einheit Paar",
            "part_c": "Grundmenge: Paare mit gleicher (Platte, Slot)-Menge am Original und Zwilling; Einheit Paar; Suche = Arena-Suche der Spec",
        },
        "part_a_input": part_a,
        "part_b_prior": part_b,
        "part_c_search": part_c,
        "part_z_counts": part_z,
        "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=a.threads, n_units=len(pairs), unit="paar"),
        "laufzeit_teile_s": {"scan": round(t_scan, 1), "a_b": round(t_ab, 1), "c": round(t_c, 1)},
    }
    out = REPO / a.out
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, indent=1, ensure_ascii=False, default=str), encoding="utf-8")
    log(f"[probe] geschrieben: {a.out}")


if __name__ == "__main__":
    main()
