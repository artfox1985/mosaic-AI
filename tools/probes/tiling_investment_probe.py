"""T-V-Vorpruefung fuer Seitenarm T (evaluations/PREREG_entity_attention_architecture.md par.5b,
"Bauplan T-V"): verbaut der kurzfristig punktbeste Tiling-Zug in Runde 1-3 Moeglichkeiten, die
bis Spielende mehr wert sind?

Wahrheitsquelle sind Fortsetzungen bis Spielende, kein Value-Kopf: je Kandidat M gekoppelte
Partien ab dem Zustand nach dem Tiling, beide Seiten dasselbe Netz mit Suche (wie in der Arena:
ohne Wurzelrauschen, meistbesuchter Zug). Gekoppelt heisst: je Kandidat ein Engine-Aufruf mit
derselben Seed-Basis, also derselbe Partie-Seed fuer Fortsetzung i (self_play.rs:9466).

Phasen (einzeln aufrufbar, wiederaufnehmbar):
  select   Tiling-Entscheide aus dem Korpus ziehen, Kandidaten bestimmen -> <out>/decisions.jsonl
  playout  je Entscheid und Kandidat M Fortsetzungen -> <out>/playouts.jsonl (Zeile je Kandidat,
           bereits vorhandene Zeilen werden uebersprungen)
  report   Test je Entscheid (exakter Vorzeichen-Permutationstest, Bonferroni ueber die
           Alternativen), Leseregel, Artefakt <out>/report.json

Aufruf (aus dem Repo-Wurzelverzeichnis), Pilot laut Bauplan:
  python -X utf8 -u tools/probes/tiling_investment_probe.py select --out evaluations/artifacts/tiling_investment_pilot --n-ambiguous 20
  python -X utf8 -u tools/probes/tiling_investment_probe.py playout --out evaluations/artifacts/tiling_investment_pilot --m 8
  python -X utf8 -u tools/probes/tiling_investment_probe.py report --out evaluations/artifacts/tiling_investment_pilot
"""
from __future__ import annotations

import argparse
import glob
import json
import math
import os
import random
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
TOOLS = os.path.dirname(HERE)
ROOT = os.path.dirname(TOOLS)
sys.path.insert(0, TOOLS)
sys.path.insert(0, ROOT)

for _stream in (sys.stdout, sys.stderr):
    if hasattr(_stream, "reconfigure"):
        _stream.reconfigure(encoding="utf-8", errors="replace")

import mosaic_rust  # noqa: E402
from corpus_io import load_records  # noqa: E402
from runtime_block import laufzeit_block  # noqa: E402

DEFAULT_CORPUS = "data/selfplay_v35-b16-policy-s400_*.pkl"
DEFAULT_MODEL = "models/alphazero_v35-b16_brierbest.onnx"
DEFAULT_SPEC = "models/v35-b16_brierbest.spec.json"


# ---------------------------------------------------------------- select

def first_tiling_records(records):
    """Je (Partie, Runde, Spieler) der erste Tiling-Record, Runden 1-3."""
    seen = set()
    out = []
    for r in records:
        st = r.get("state") or {}
        if st.get("phase") != "tiling":
            continue
        rnd = st.get("round")
        if rnd not in (1, 2, 3):
            continue
        key = (r.get("game_id"), rnd, r.get("player"))
        if key in seen:
            continue
        seen.add(key)
        out.append(r)
    return out


def chips_left(cand, player):
    try:
        return len(cand["state"]["players"][player]["bonus_chips"])
    except (KeyError, IndexError, TypeError):
        return None


def chip_remainder(cand, player):
    """Rest-Hand als sortierte Liste von Farbmengen (z. B. ["blau", "gelb+rot"])."""
    try:
        hand = cand["state"]["players"][player]["bonus_chips"]
    except (KeyError, IndexError, TypeError):
        return None
    out = []
    for c in hand:
        cols = c.get("colors") if isinstance(c, dict) else c
        out.append("+".join(sorted(str(x) for x in (cols or []))))
    return sorted(out)


def board_signature(state, player):
    """Kuppel-Belegung plus Chip-Rest eines Spielers: identifiziert ein Tiling-Ergebnis."""
    try:
        pl = state["players"][player]
    except (KeyError, IndexError, TypeError):
        return None
    slots = []
    for row in pl.get("dome_grid") or []:
        for slot in row:
            if not slot:
                slots.append(None)
                continue
            slots.append((slot.get("id"), tuple(sp.get("filled") for sp in slot.get("spaces", []))))
    rest = []
    for c in pl.get("bonus_chips") or []:
        cols = c.get("colors") if isinstance(c, dict) else c
        rest.append("+".join(sorted(str(x) for x in (cols or []))))
    return (tuple(slots), tuple(sorted(rest)))


def played_signature(records_of_game, rnd, player):
    """Signatur des GESPIELTEN Tilings: erster Record der Folgerunde (vor jeder Chip-Aufnahme,
    die erst nach dem Leeren einer Fabrik moeglich ist)."""
    for r in records_of_game:
        st = r.get("state") or {}
        if st.get("round") == rnd + 1:
            return board_signature(st, player)
    return None


def pick_candidates(cands, player, ref=None):
    """Kandidatenklassen (Bauplan T-V, Fassung 2026-11-22 nach Nutzer: "zum schluss gewinnt
    derjenige mit den hoeheren punkten. die endwertung gehoert beruecksichtigt"):
      ref      der GESPIELTE Zug (Aufrufer uebergibt ihn); ohne Angabe das Punktmaximum
      total    bestes points + end_scoring (Endwertung des Bretts nach dem Tiling, so wie sie
               jetzt stuende), falls verschieden von ref
      endgame  bestes end_scoring allein, falls verschieden von ref und total
      chips_*  drei Chip-Klassen, siehe Kommentar im Funktionskoerper
    Rueckgabe: Liste (Index, Klasse), ref zuerst; leere Liste ohne Kandidaten."""
    if not cands:
        return []
    if ref is None:
        top = max(c["points"] for c in cands)
        ref = next(i for i, c in enumerate(cands) if c["points"] == top)
    chosen = [(ref, "ref")]
    used = {ref}

    def best(idx, key):
        idx = [i for i in idx if i not in used]
        return max(idx, key=key) if idx else None

    allidx = range(len(cands))
    i = best(allidx, lambda j: (cands[j]["points"] + cands[j]["end_scoring"], cands[j]["points"]))
    if i is not None and cands[i]["points"] + cands[i]["end_scoring"] > cands[ref]["points"] + cands[ref]["end_scoring"]:
        chosen.append((i, "total")); used.add(i)
    i = best(allidx, lambda j: (cands[j]["end_scoring"], cands[j]["points"]))
    if i is not None and cands[i]["end_scoring"] > cands[ref]["end_scoring"]:
        chosen.append((i, "endgame")); used.add(i)
    # Chip-Klassen (Nutzer 2026-11-22: "die kunst liegt wirklich in der frage wann verwend ich
    # welche bonuschips fuer das maximieren der (end)punkte"):
    #   chips_colors  gleiche Punkte + Endwertung und gleich viele Chips wie ref, aber andere
    #                 Rest-Hand (WELCHE Chips ausgegeben werden; z. B. 2 passende statt 3 beliebige
    #                 fuehrt zu anderer Anzahl, gleiche Anzahl mit anderen Farben landet hier)
    #   chips_keep    bestes Punkte + Endwertung unter den Kandidaten mit MEHR Chips uebrig als ref
    #   chips_save    bestes Punkte + Endwertung unter den Kandidaten mit der groessten Rest-Hand
    #                 (moeglichst nichts ausgeben), falls verschieden von chips_keep
    ref_chips = chips_left(cands[ref], player)
    ref_rest = chip_remainder(cands[ref], player)
    tot = lambda j: (cands[j]["points"] + cands[j]["end_scoring"], cands[j]["points"])
    if ref_chips is not None:
        same = [j for j in allidx
                if cands[j]["points"] == cands[ref]["points"]
                and cands[j]["end_scoring"] == cands[ref]["end_scoring"]
                and chips_left(cands[j], player) == ref_chips
                and chip_remainder(cands[j], player) != ref_rest]
        i = best(same, tot)
        if i is not None:
            chosen.append((i, "chips_colors")); used.add(i)
        more = [j for j in allidx if (chips_left(cands[j], player) or -1) > ref_chips]
        i = best(more, tot)
        if i is not None:
            chosen.append((i, "chips_keep")); used.add(i)
        if more:
            top_hand = max(chips_left(cands[j], player) for j in more)
            save = [j for j in more if chips_left(cands[j], player) == top_hand]
            i = best(save, tot)
            if i is not None:
                chosen.append((i, "chips_save")); used.add(i)
    return chosen


def cmd_select(args):
    t0, c0 = time.monotonic(), time.process_time()
    os.makedirs(args.out, exist_ok=True)
    files = sorted(glob.glob(args.corpus))
    if not files:
        raise SystemExit(f"keine Korpusdateien: {args.corpus}")
    rng = random.Random(args.seed)
    rng.shuffle(files)
    path = os.path.join(args.out, "decisions.jsonl")
    if os.path.exists(path):
        raise SystemExit(f"{path} existiert schon; select laeuft nur einmal je Ausgabeordner")
    n_seen = n_amb = n_unique = n_unmatched = 0
    per_round = {1: [0, 0], 2: [0, 0], 3: [0, 0]}  # [gesehen, mehrdeutig]
    with open(path, "w", encoding="utf-8") as fh:
        for fi, f in enumerate(files):
            all_recs = load_records(f)
            by_game = {}
            for x in all_recs:
                by_game.setdefault(x.get("game_id"), []).append(x)
            recs = first_tiling_records(all_recs)
            rng.shuffle(recs)
            for r in recs:
                st, pl = r["state"], int(r["player"])
                cands = json.loads(mosaic_rust.tiling_candidates_json(
                    json.dumps(st), pl, args.k, args.seed))
                n_seen += 1
                per_round[st["round"]][0] += 1
                # Referenz = der GESPIELTE Zug (Tessa waehlt nach Punkte x P(Sieg) und spart
                # dabei Chips, die das blosse Punktmaximum verschwenden wuerde; geprueft
                # 2026-11-22 an 9 von 9 Faellen). Nicht gefunden -> Entscheid nicht verwertbar.
                sig = played_signature(by_game.get(r["game_id"], []), st["round"], pl)
                ref_idx = next((j for j, c in enumerate(cands)
                                if board_signature(c["state"], pl) == sig), None) if sig else None
                if ref_idx is None:
                    n_unmatched += 1
                    continue
                chosen = pick_candidates(cands, pl, ref=ref_idx)
                if len(chosen) < 2:
                    n_unique += 1
                    continue
                n_amb += 1
                per_round[st["round"]][1] += 1
                fh.write(json.dumps({
                    "decision_id": f"{r['game_id']}_r{st['round']}_p{pl}",
                    "game_id": r["game_id"], "round": st["round"], "player": pl,
                    "n_candidates_total": len(cands),
                    "candidates": [
                        {"role": "ref" if cls == "ref" else "alt", "class": cls, "rank": i,
                         "points": cands[i]["points"], "end_scoring": cands[i]["end_scoring"],
                         "chips_left": chips_left(cands[i], pl),
                         "chip_remainder": chip_remainder(cands[i], pl), "state": cands[i]["state"]}
                        for i, cls in chosen
                    ],
                }) + "\n")
                fh.flush()
                if n_amb >= args.n_ambiguous:
                    break
            print(f"[select] Datei {fi + 1}/{len(files)}: {n_seen} Entscheide gesehen, "
                  f"{n_amb} mit Alternative, {n_unique} ohne, {n_unmatched} gespielter Zug nicht unter den Kandidaten", flush=True)
            if n_amb >= args.n_ambiguous:
                break
    meta = {
        "phase": "select", "corpus": args.corpus, "seed": args.seed, "k": args.k,
        "n_unmatched_played": n_unmatched, "n_seen": n_seen, "n_ambiguous": n_amb,
        "n_unique": n_unique,
        "per_round_seen_ambiguous": {str(k): v for k, v in per_round.items()},
        "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=1, n_units=n_seen, unit="entscheid"),
    }
    with open(os.path.join(args.out, "select_meta.json"), "w", encoding="utf-8") as fh:
        json.dump(meta, fh, indent=2, ensure_ascii=False)
    print(f"[select] fertig: {n_amb} mehrdeutige von {n_seen} Entscheiden", flush=True)


# ---------------------------------------------------------------- playout

def game_outcomes(raw_json, player):
    """Je Partie (game_id) Margin und Sieg aus Sicht von `player`, in Partie-Reihenfolge."""
    recs = json.loads(raw_json)
    games = {}
    order = []
    for r in recs:
        gid = r.get("game_id")
        # Der letzte Eintrag der Rueckgabe ist ein Diagnose-Block
        # (by_round, perspective_divergence_diagnostics) ohne game_id/scores.
        if gid is None:
            continue
        if gid not in games:
            order.append(gid)
        games[gid] = r
    out = []
    for gid in order:
        r = games[gid]
        sc = r.get("scores_unclamped") or r.get("scores")
        margin = sc[player] - sc[1 - player]
        # `winner` ist immer 0 oder 1: bei Punktgleichstand entscheidet die Startspielerfliese
        # (game.rs:686-701, determine_winner); ein Remis gibt es im Record nicht.
        out.append({"game_id": gid, "margin": margin, "win": 1.0 if r.get("winner") == player else 0.0,
                    "scores": sc, "completed": r.get("completed", True)})
    return out


def cmd_playout(args):
    t0, c0 = time.monotonic(), time.process_time()
    dec_path = os.path.join(args.out, "decisions.jsonl")
    out_path = os.path.join(args.out, "playouts.jsonl")
    done = set()
    if os.path.exists(out_path):
        with open(out_path, encoding="utf-8") as fh:
            for line in fh:
                row = json.loads(line)
                done.add((row["decision_id"], row["rank"]))
    with open(dec_path, encoding="utf-8") as fh:
        decisions = [json.loads(line) for line in fh]
    n_games = 0
    with open(out_path, "a", encoding="utf-8") as out_fh:
        for di, d in enumerate(decisions):
            base_seed = args.seed + di * 1_000_003
            for c in d["candidates"]:
                if (d["decision_id"], c["rank"]) in done:
                    continue
                tc = time.monotonic()
                with tempfile.NamedTemporaryFile("w", suffix=".jsonl", delete=False,
                                                 encoding="utf-8") as tf:
                    tf.write(json.dumps({"game_id": f"{d['decision_id']}_c{c['rank']}",
                                         "state": c["state"]}) + "\n")
                    seed_path = tf.name
                try:
                    raw = mosaic_rust.net_self_play_games(
                        model_path=args.model, n_games=args.m, base_sims=args.sims, c_puct=1.5,
                        seed=base_seed, num_threads=args.threads, prefix="tv",
                        add_root_noise=False, deterministic=True,
                        seed_positions_path=seed_path, seed_positions_offset=0, spec=args.spec,
                    )
                finally:
                    os.unlink(seed_path)
                res = game_outcomes(raw, d["player"])
                n_games += len(res)
                out_fh.write(json.dumps({
                    "decision_id": d["decision_id"], "round": d["round"], "player": d["player"],
                    "rank": c["rank"], "role": c["role"], "class": c.get("class"), "points": c["points"],
                    "end_scoring": c.get("end_scoring"), "chips_left": c.get("chips_left"),
                    "base_seed": base_seed, "m": args.m, "sims": args.sims,
                    "outcomes": res, "wall_s": round(time.monotonic() - tc, 2),
                }) + "\n")
                out_fh.flush()
                print(f"[playout] Entscheid {di + 1}/{len(decisions)} {d['decision_id']} "
                      f"Kandidat rank={c['rank']} ({c['role']}, {c['points']} P): "
                      f"{len(res)} Partien, mittl. Margin "
                      f"{sum(x['margin'] for x in res) / max(1, len(res)):+.2f}, "
                      f"{time.monotonic() - tc:.1f} s", flush=True)
    meta = {"phase": "playout", "model": args.model, "spec": args.spec, "sims": args.sims,
            "m": args.m, "seed": args.seed, "games_this_call": n_games,
            "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=args.threads, n_games=n_games)}
    with open(os.path.join(args.out, f"playout_meta_{int(time.time())}.json"), "w",
              encoding="utf-8") as fh:
        json.dump(meta, fh, indent=2, ensure_ascii=False)


# ---------------------------------------------------------------- report

def one_sided_sign_flip_p(diffs, max_exact=16, n_mc=20000, seed=0):
    """Einseitiges p fuer "mittlere gepaarte Differenz > 0": Vorzeichen-Permutationstest.
    Unter H0 ist jede Differenz symmetrisch um 0; p = Anteil der Vorzeichenkombinationen, deren
    Summe mindestens so gross ist wie die beobachtete. Exakt bis n = max_exact (2^n Kombinationen),
    darueber Monte Carlo mit festem Seed. Kein Verteilungsmodell noetig."""
    n = len(diffs)
    if n == 0:
        return 1.0
    obs = sum(diffs)
    absd = [abs(x) for x in diffs]
    if n <= max_exact:
        hits = 0
        for mask in range(1 << n):
            tot = sum(absd[i] if (mask >> i) & 1 else -absd[i] for i in range(n))
            if tot >= obs - 1e-12:
                hits += 1
        return hits / (1 << n)
    rng = random.Random(seed)
    hits = 0
    for _ in range(n_mc):
        tot = sum(x if rng.random() < 0.5 else -x for x in absd)
        if tot >= obs - 1e-12:
            hits += 1
    return (hits + 1) / (n_mc + 1)


def cmd_report(args):
    t0, c0 = time.monotonic(), time.process_time()
    rows = {}
    with open(os.path.join(args.out, "playouts.jsonl"), encoding="utf-8") as fh:
        for line in fh:
            r = json.loads(line)
            rows.setdefault(r["decision_id"], []).append(r)
    decisions = []
    for did, cands in rows.items():
        ref = next((c for c in cands if c["role"] == "ref"), None)
        alts = [c for c in cands if c["role"] == "alt"]
        if ref is None or not alts:
            continue
        ref_m = [o["margin"] for o in ref["outcomes"]]
        best = None
        tests = []
        for a in alts:
            cand_m = [o["margin"] for o in a["outcomes"]]
            n = min(len(ref_m), len(cand_m))
            diffs = [cand_m[i] - ref_m[i] for i in range(n)]
            p = one_sided_sign_flip_p(diffs)
            mean = sum(diffs) / n if n else float("nan")
            win_diff = (sum(o["win"] for o in a["outcomes"][:n])
                        - sum(o["win"] for o in ref["outcomes"][:n])) / max(1, n)
            tests.append({"rank": a["rank"], "class": a.get("class"), "points_gap": ref["points"] - a["points"],
                          "end_scoring_gain": (a.get("end_scoring") or 0) - (ref.get("end_scoring") or 0),
                          "mean_margin_gain": mean, "win_rate_gain": win_diff, "p_one_sided": p, "n": n})
        alpha = args.alpha / len(tests)
        sig = [t for t in tests if t["p_one_sided"] < alpha and t["mean_margin_gain"] > 0]
        if sig:
            best = max(sig, key=lambda t: t["mean_margin_gain"])
        decisions.append({"decision_id": did, "round": ref["round"], "alpha_bonferroni": alpha,
                          "tests": tests, "investment_found": bool(sig),
                          "best": best})
    n = len(decisions)
    found = [d for d in decisions if d["investment_found"]]
    share = len(found) / n if n else float("nan")
    mean_gain = (sum(d["best"]["mean_margin_gain"] for d in found) / len(found)) if found else 0.0
    per_round = {}
    for d in decisions:
        pr = per_round.setdefault(str(d["round"]), {"n": 0, "found": 0})
        pr["n"] += 1
        pr["found"] += int(d["investment_found"])
    all_gaps = [t["points_gap"] for d in decisions for t in d["tests"]]
    verdict = ("POSITIV" if n and share >= args.share_threshold and mean_gain >= args.gain_threshold
               else "NEGATIV (T endet ohne Bau)" if n else "KEINE DATEN")
    report = {
        "n_ambiguous_decisions_evaluated": n, "investment_found": len(found),
        "share_found": share, "mean_margin_gain_where_found": mean_gain,
        "per_round": per_round,
        "points_gap_alt_vs_ref": {"mean": sum(all_gaps) / len(all_gaps) if all_gaps else None,
                                  "max": max(all_gaps) if all_gaps else None},
        "rule": {"alpha": args.alpha, "share_threshold": args.share_threshold,
                 "gain_threshold_points": args.gain_threshold},
        "verdict_proposed_rule": verdict,
        "decisions": decisions,
        "laufzeit": laufzeit_block(t0, cpu_start=c0, threads=1, n_units=n, unit="entscheid"),
    }
    with open(os.path.join(args.out, "report.json"), "w", encoding="utf-8") as fh:
        json.dump(report, fh, indent=2, ensure_ascii=False)
    print(f"[report] {n} mehrdeutige Entscheide ausgewertet, Investition gefunden in "
          f"{len(found)} ({share:.1%}), mittlerer Margin-Gewinn dort {mean_gain:+.2f} P; "
          f"je Runde {per_round}; Verdikt nach Vorschlagsregel: {verdict}", flush=True)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("select")
    s.add_argument("--out", required=True)
    s.add_argument("--corpus", default=DEFAULT_CORPUS)
    s.add_argument("--seed", type=int, default=20265101)
    s.add_argument("--k", type=int, default=64,
                   help="Kandidaten nach Dedup (Sammler haelt hoechstens 400 Blaetter, tiling_solver.rs:912)")
    s.add_argument("--n-ambiguous", dest="n_ambiguous", type=int, default=20)
    p = sub.add_parser("playout")
    p.add_argument("--out", required=True)
    p.add_argument("--model", default=DEFAULT_MODEL)
    p.add_argument("--spec", default=DEFAULT_SPEC)
    p.add_argument("--sims", type=int, default=400)
    p.add_argument("--m", type=int, default=8)
    p.add_argument("--threads", type=int, default=10)
    p.add_argument("--seed", type=int, default=20265201)
    r = sub.add_parser("report")
    r.add_argument("--out", required=True)
    r.add_argument("--alpha", type=float, default=0.05)
    r.add_argument("--share-threshold", dest="share_threshold", type=float, default=0.10)
    r.add_argument("--gain-threshold", dest="gain_threshold", type=float, default=1.0)
    args = ap.parse_args()
    {"select": cmd_select, "playout": cmd_playout, "report": cmd_report}[args.cmd](args)


if __name__ == "__main__":
    main()
