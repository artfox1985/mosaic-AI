# -*- coding: utf-8 -*-
"""K6a: wie oft wird vom Kuppelstapel blind gezogen? (PREREG_entity_search_generations.md par.4)

Liest Self-Play-Records (corpus_io) und zaehlt je Partie und Seite:

* Stapelzug-Episoden: Records mitten im Zug (`state.pending_stack_draw` nicht leer)
  mit genau einer gezogenen Platte; jede Episode laeuft genau einmal durch diese
  Laenge.
* Ziehungen je Episode: groesste Laenge von `pending_stack_draw` innerhalb der
  Episode (jede Ziehung kostet 1 Punkt, `docs/engine_manual.md:83-91`).
* Entscheide mitten im Zug (alle Records mit nicht leerem `pending_stack_draw`):
  genau die Records, deren Policy-Ziel nach K2 zerfaellt (par.3).
* Start-Records (Policy-Eintraege mit `is_start`): die nach K1 verworfen werden.
* Grundmenge: Drafting-Entscheide der Runden 1-4 (alle Records ausser Tiling,
  Startsetzung und Runde 5). Einheit jeder Zahl steht im Ausgabefeld.

Aufruf:
    python -X utf8 -u tools/probes/stack_draw_frequency_probe.py \
        --glob "data/selfplay_v35-b16-policy-s400_*.pkl" --out evaluations/artifacts/stack_draw_frequency_tessa.json
"""
import argparse
import glob
import json
import os
import pathlib
import sys
import time

_ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(_ROOT))
from corpus_io import load_records  # noqa: E402

TILING_TYPES = {"tiling", "end_tiling", "use_chips"}


def _types(rec):
    return {(pe.get("action") or {}).get("type") for pe in rec.get("policy") or []}


def _is_start(rec):
    return any((pe.get("action") or {}).get("is_start") for pe in rec.get("policy") or [])


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--glob", required=True)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    files = sorted(glob.glob(a.glob))
    if not files:
        raise SystemExit(f"keine Dateien fuer {a.glob}")
    t0, c0 = time.monotonic(), time.process_time()
    games = set()
    n_records = n_start = n_draft_r14 = n_mid = n_episodes = n_draws = 0
    episodes_per_game_side = {}
    draws_hist = {}
    open_episode = {}
    for i, f in enumerate(files, 1):
        for rec in load_records(f):
            n_records += 1
            gid = rec.get("game_id")
            games.add(gid)
            st = rec.get("state") or {}
            side = rec.get("player")
            if _is_start(rec):
                n_start += 1
                continue
            types = _types(rec)
            rnd = st.get("round")
            if not (types & TILING_TYPES) and (rnd is None or int(rnd) <= 4):
                n_draft_r14 += 1
            pending = st.get("pending_stack_draw") or []
            key = (gid, side)
            if pending:
                n_mid += 1
                if len(pending) == 1:
                    n_episodes += 1
                    episodes_per_game_side[key] = episodes_per_game_side.get(key, 0) + 1
                    if key in open_episode:
                        m = open_episode.pop(key)
                        draws_hist[m] = draws_hist.get(m, 0) + 1
                        n_draws += m
                    open_episode[key] = 1
                else:
                    open_episode[key] = max(open_episode.get(key, 1), len(pending))
        if i % 25 == 0 or i == len(files):
            print(f"[k6a] {i}/{len(files)} Dateien, {n_records} Records, {n_episodes} Episoden, "
                  f"{time.monotonic() - t0:.0f} s", flush=True)
    for m in open_episode.values():
        draws_hist[m] = draws_hist.get(m, 0) + 1
        n_draws += m
    n_games = len(games)
    out = {
        "glob": a.glob,
        "dateien": len(files),
        "partien": n_games,
        "records": n_records,
        "start_records": n_start,
        "drafting_entscheide_r1_4": n_draft_r14,
        "entscheide_mitten_im_stapelzug": n_mid,
        "anteil_mitten_im_stapelzug_an_drafting_r1_4": round(n_mid / max(n_draft_r14, 1), 4),
        "stapelzug_episoden": n_episodes,
        "episoden_je_partie_beide_seiten": round(n_episodes / max(n_games, 1), 3),
        "ziehungen_gesamt": n_draws,
        "ziehungen_je_episode_mittel": round(n_draws / max(n_episodes, 1), 3),
        "ziehungen_je_episode_verteilung": {str(k): v for k, v in sorted(draws_hist.items())},
        "einheiten": "Records = Entscheidungspunkte; Episoden und Ziehungen je Partie zaehlen beide Seiten",
        "laufzeit": {"wanduhr_s": round(time.monotonic() - t0, 1),
                     "cpu_s": round(time.process_time() - c0, 1), "threads": 1,
                     "s_je_partie": round((time.monotonic() - t0) / max(n_games, 1), 4)},
    }
    pathlib.Path(a.out).parent.mkdir(parents=True, exist_ok=True)
    pathlib.Path(a.out).write_text(json.dumps(out, indent=2, ensure_ascii=False), encoding="utf-8")
    print(json.dumps({k: v for k, v in out.items() if k != "laufzeit"}, ensure_ascii=False, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
