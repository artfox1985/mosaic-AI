# -*- coding: utf-8 -*-
"""tools/probes/arena_sequential_stop_replay.py -- Wald-Abbruch an Arenen fester Laenge nachspielen.

Registriert: `evaluations/PREREG_entity_value_metric_validation.md` par.6d. Frage: haette der
Abbruch aus `tools/paired_gating.py` (Bernoulli-SPRT auf den informativen Paaren, p0 0,50 gegen
p1 0,65, alpha = beta = 0,05, Blick nach jedem Block zu 5 Paaren) die 13 Arenen fester Laenge aus
par.6c frueher und RICHTIG entschieden? Gerechnet in beide Richtungen (A besser / B besser);
"keiner besser", sobald beide LLR die untere Schranke erreichen. Bezug ist das registrierte
Urteil fester Laenge: Margin B minus A in Punkten je Partie, z ueber die 40 Blockmittel.

Es wird nichts gespielt; gelesen werden nur `blocks` und `per_pair_scores` der Arena-Artefakte.
Die Wanduhr-Ersparnis ist anteilig aus `laufzeit.wanduhr_s` gerechnet (Annahme: gleich lange
Paare). Grundmenge Paare der Arena, Einheit Partien.

Aufruf: python tools/probes/arena_sequential_stop_replay.py <Artefakt-Verzeichnis> [<Ausgabe.json>]
"""
import json, sys, glob, math, time, statistics as st
art = sys.argv[1]
P0, P1 = 0.5, 0.65
UP = math.log(0.95 / 0.05); LO = -UP
WIN, LOSS = math.log(P1 / P0), math.log((1 - P1) / (1 - P0))
TAGS = {"w1_s1": "value_swap_w1_s1", "w1_s2": "value_swap_w1_s2", "w4_s1": "value_swap_w4_s1", "w4_s2": "value_swap_w4_s2",
        "t5_s1": "towers_a1_t5_s1", "t5_s2": "towers_a1_t5_s2", "t6_s1": "towers_a1_t6_s1", "t6_s2": "towers_a1_t6_s2",
        "t7_s1": "towers_a1_t7_s1", "t7_s2": "towers_a1_t7_s2", "t17_s1": "towers_a1_t17_s1", "t17_s2": "towers_a1_t17_s2",
        "t18_s3": "towers_a1_t18_s3"}
tot_games = tot_used = 0; tot_wall = used_wall = 0.0
rows = []
t_start = time.time()
print("paar_seed | Margin B-A (z) fest | Sweeps A:B, Splits | Abbruch nach Paaren | Urteil Abbruch | End-LLR A / B | Partien gespart | eigene Angabe im Artefakt")
for tag, prefix in TAGS.items():
    f = [x for x in glob.glob(f"{art}/{prefix}_g2*fixed200.json")]
    assert len(f) == 1, (tag, f)
    d = json.load(open(f[0], encoding="utf-8"))
    pairs = d["per_pair_scores"]
    # Margin je Block (5 Paare), wie in den Preregs: (b_score - a_score) / 2 je Paar
    diffs = [(p["b_score"] - p["a_score"]) / 2 for p in pairs]
    blocks = [sum(diffs[i:i + 5]) / 5 for i in range(0, len(diffs), 5)]
    m = st.mean(blocks); se = st.stdev(blocks) / math.sqrt(len(blocks))
    stop = None
    for b in d["blocks"]:
        sa, sb = b["pair_a_sweeps_b"], b["pair_b_sweeps_c"]
        llr_a = sa * WIN + sb * LOSS; llr_b = sb * WIN + sa * LOSS
        assert abs(llr_a - b["llr"]) < 1e-9, (tag, llr_a, b["llr"])
        if stop is None:
            if llr_a >= UP: stop = (b["done_pairs"], "A besser")
            elif llr_b >= UP: stop = (b["done_pairs"], "B besser")
            elif llr_a <= LO and llr_b <= LO: stop = (b["done_pairs"], "keiner besser")
    sa, sb = d["pair_a_sweeps_b"], d["pair_b_sweeps_c"]
    n_pairs = d["done_pairs"]; used = stop[0] if stop else n_pairs
    wall = d["laufzeit"]["wanduhr_s"]
    tot_games += 2 * n_pairs; tot_used += 2 * used; tot_wall += wall; used_wall += wall * used / n_pairs
    fc = d.get("sprt_first_crossing")
    rows.append({"paar_seed": tag, "margin_b_minus_a": m, "margin_z": m / se, "sweeps_a": sa, "sweeps_b": sb,
                 "splits": d["pair_splits"], "stop_pairs": used if stop else None,
                 "stop_verdict": stop[1] if stop else "offen am Deckel", "end_llr_a": sa * WIN + sb * LOSS,
                 "end_llr_b": sb * WIN + sa * LOSS, "games_saved": 2 * (n_pairs - used), "games_total": 2 * n_pairs})
    print(f"{tag} | {m:+.2f} ({m/se:+.2f}) | {sa}:{sb}, {d['pair_splits']} | {used if stop else 'nie'} | {stop[1] if stop else 'offen am Deckel'} | "
          f"{sa*WIN+sb*LOSS:+.2f} / {sb*WIN+sa*LOSS:+.2f} | {2*(n_pairs-used)} von {2*n_pairs} | {fc['done_pairs'] if fc else None} {fc['verdict'] if fc else ''}")
print(f"Summe: {tot_used} von {tot_games} Partien gespielt ({tot_used/tot_games:.1%}); Wanduhr anteilig {used_wall:.0f} von {tot_wall:.0f} s ({used_wall/tot_wall:.1%})")
if len(sys.argv) > 2:
    wall = time.time() - t_start
    json.dump({"prereg": "PREREG_entity_value_metric_validation.md par.6d", "regel": {"p0": P0, "p1": P1, "alpha": 0.05, "beta": 0.05},
               "zeilen": rows, "partien_gespielt": tot_used, "partien_gesamt": tot_games,
               "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time(), 1), "threads": 1, "s_je_partie": None}},
              open(sys.argv[2], "w", encoding="utf-8"), indent=1, ensure_ascii=False)
