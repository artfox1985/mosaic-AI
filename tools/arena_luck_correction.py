# -*- coding: utf-8 -*-
"""Glueckskorrektur einer vorhandenen gepaarten Arena nach dem AIVAT-Muster.

`evaluations/PREREG_entity_search_generations.md` par.4h ("Varianzreduktion der Arena
selbst", Punkt b) und par.10.19 (Ergebnis). Nutzer 2026-12-01: Zielgroesse ist die
MARGIN (eigene minus Gegnerpunkte, *"punkte heisst nicht sieg. margin schon"*),
daneben der Sieg.

Methode
-------
Jede Partie eines Arena-Artefakts mit `--log-games` wird aus ihrem Log nachgespielt
(`tools/analyze_game_log.py`, Replayer auf `PyGame` mit `game_seed`). An jedem
Zufallsereignis wird der Wertsprung eines FESTEN Netzes gemessen:

    c_e = M(Zustand nach dem Ereignis) - mean_k M(Ausgang k desselben Ereignisses)

M = Margin-Schaetzung aus den Koepfen `points` und `opp_points`
(VALUE_SCALE * (atanh(points) - atanh(opp_points)), Trainingsziel tanh(Punkte/50),
engine/py/corpus_dataset.py), aus Sicht von Brett 0. Die korrigierte Margin ist
`Margin - sum_e c_e`; fuer den Sieg dasselbe mit P(Sieg) = (value + 1) / 2 (WDL-Kopf).

Zufallsereignisse (Fundstellen im Kopf von par.10.19):
- `start`: Spielaufbau (Beutel, Bonuschips, Kuppelauslage und -stapel, Wertungsplatten;
  state.rs setup_new_game, py.rs PyGame::new). Ausgaenge: frische Partien mit
  anderem Seed, gleichem Startspieler.
- `round`: Rundenuebergang (game.rs next_round -> state.rs setup_new_round /
  fill_factories, inkl. Turm-Nachfuellung draw_with_refill und Auslage-Nachlegen vom
  Stapel). Ausgaenge: Beutel, Bonuschip-Pool und unbekanntes Stapel-Praefix neu
  gemischt (PyGame.resample_hidden), dann derselbe end_tiling-Aufruf.
- `display` / `start_tile`: Nachlegen der Auslage vom Stapel nach einer Auslagen- oder
  Startkuppel (game.rs, `dome_tile_pool.remove(0)` nach dem Nehmen). Ausgaenge:
  unbekanntes Praefix neu gemischt (Typ der obersten Platte fest), derselbe Zug.
- `peek`: eine Platte vom verdeckten Stapel (game.rs execute_draw_stack_peek).
  Ausgaenge wie bei `display`.

Erwartungstreue: je Ereignis ist E[c_e | H_e] = 0, wenn die Ausgaenge aus der wahren
bedingten Verteilung gezogen werden (H_e = alles ausser den beim Ereignis verdeckten
Reihenfolgen) und M fest ist; das Stichprobenmittel ist dafuer ein erwartungstreuer
Schaetzer. Damit hat jede Summe solcher Terme Erwartung 0, gleich welches Netz M liefert
-- ein gutes M senkt nur die Varianz. Bricht der Replay einer Partie ab, zaehlen nur
die Ereignisse VOR dem Abbruch (die Aufnahme haengt dann nur an der Vorgeschichte).

Aufruf (Messlauf, exklusiv auf der CPU, siehe /mosaic-measurement-run):

    python -X utf8 -u tools/arena_luck_correction.py \\
        --artifact evaluations/artifacts/paired_g1k_ab_vs_g1k_s20261711.json \\
        --artifact evaluations/artifacts/paired_g1k_best_vs_brierbest_s20261701.json
"""
from __future__ import annotations

import argparse
import contextlib
import io
import json
import math
import os
import pathlib
import re
import statistics as st
import sys
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))

DEFAULT_MODEL = "models/alphazero_entity-g1k_brierbest.onnx"
VALUE_SCALE = 50.0          # engine/py/neural_net.py VALUE_SCALE, Ziel tanh(Punkte/50)
ATANH_CLIP = 0.999          # tanh-Ausgaben an den Raendern begrenzen (atanh endlich)
BLOCK_PAIRS = 5             # Blockgroesse der Arena (paired_gating.py, Regel "Blockgroesse 5")
MAX_REPLAY_ATTEMPTS = 24    # Deckel der Rueckleg-Reihenfolge-Suche je Partie
STOP_LINE = re.compile(r"^\[R\d+\] .+: hoert auf zu ziehen \(\d+ Platte\(n\) aufgedeckt\)$")

# Arbeitszustand je Prozess (Worker), gesetzt in `_worker_init`.
_W: dict = {}


# ─── Seeds ───────────────────────────────────────────────────────────────────

def splitmix64(x: int) -> int:
    x = (x + 0x9E3779B97F4A7C15) & 0xFFFFFFFFFFFFFFFF
    z = x
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & 0xFFFFFFFFFFFFFFFF
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & 0xFFFFFFFFFFFFFFFF
    return z ^ (z >> 31)


def sample_seed(base: int, game_seed: int, event_idx: int, k: int) -> int:
    """Reproduzierbarer Seed je (Partie, Ereignis, Ausgang). Haengt am game_seed, nicht
    an der Position im Artefakt: beide Partien eines Paares ziehen fuer dasselbe
    Ereignis-Index dieselben Seeds (gemeinsame Zufallszahlen auch in der Korrektur)."""
    return splitmix64(splitmix64(splitmix64(base ^ (game_seed & 0xFFFFFFFFFFFFFFFF)) ^ event_idx) ^ k)


# ─── Netz-Schaetzer ──────────────────────────────────────────────────────────

def _atanh(x: float) -> float:
    return math.atanh(max(-ATANH_CLIP, min(ATANH_CLIP, x)))


def heads_to_p0(row) -> tuple[float, float, float]:
    """[cp, value, points, opp_points] -> (Margin-Schaetzung, P(Sieg), lineare
    Margin-Schaetzung) aus Sicht Brett 0.

    Hauptgroesse ist die Rueckskalierung des Trainingsziels, 50 * atanh(Kopf). Daneben
    (Diagnose, par.10.19) die lineare Form 50 * (points - opp_points): sie ueberzeichnet
    nahe der tanh-Saettigung nicht."""
    cp, value, pts, opp = int(row[0]), row[1], row[2], row[3]
    margin_cp = VALUE_SCALE * (_atanh(pts) - _atanh(opp))
    lin_cp = VALUE_SCALE * (pts - opp)
    win_cp = (value + 1.0) / 2.0
    if cp == 0:
        return margin_cp, win_cp, lin_cp
    return -margin_cp, 1.0 - win_cp, -lin_cp


# ─── Replay mit Aufzeichnung der Zufallsereignisse ───────────────────────────

class _RecordingGame:
    """Duenne Huelle um die `PyGame` des Replayers: schreibt an jedem Zufallsereignis
    den EXAKTEN Zustand davor und danach mit. Alle anderen Aufrufe gehen durch."""

    CHANCE = {"apply_start_tile": "start_tile", "apply_dome": "display", "apply_dome_stack_peek": "peek"}

    def __init__(self, g, owner):
        self._g = g
        self._owner = owner
        owner.events.append({"kind": "start", "round": 1, "pre": None, "post": g.state_json_exact(),
                             "method": None, "args": (), "kwargs": {}})

    def __getattr__(self, name):
        attr = getattr(self._g, name)
        if name not in self.CHANCE and name != "end_tiling":
            return attr

        def wrapper(*args, **kwargs):
            pre = self._g.state_json_exact()
            rn = self._g.round_number()
            res = attr(*args, **kwargs)
            if name == "end_tiling":
                # Nur der Aufruf, der den Rundenuebergang ausloest (Runde 1-4).
                if self._g.round_number() == rn or self._g.is_over():
                    return res
                kind = "round"
            else:
                kind = self.CHANCE[name]
            self._owner.events.append({"kind": kind, "round": rn, "pre": pre,
                                       "post": self._g.state_json_exact(),
                                       "method": name, "args": args, "kwargs": kwargs})
            return res

        return wrapper


def _make_replayer_class(agl):
    class AivatReplayer(agl.Replayer):
        """Replayer mit Ereignis-Aufzeichnung und waehlbarer Rueckleg-Reihenfolge.

        Rueckleg-Reihenfolge: die Arena-Logs nennen sie nicht (nur die Anzahl). Der
        Rueckgabeknoten der Engine bestimmt nur die ERSTE zurueckgelegte Platte, der
        Rest bleibt Ziehreihenfolge (game.rs, Action::ChooseDrawStackSlot, R3). Bei r
        Restplatten gibt es also r Kandidaten; Kandidat 0 ist die Ziehreihenfolge
        selbst (Modus 0, Default). Gewaehlt wird ueber `_W["plan"]`."""

        def __init__(self, *a, **kw):
            self.events: list[dict] = []
            self.return_events: list[dict] = []   # nur Rueckgaben mit >= 2 Platten
            self.n_blocks = 0                     # alle Rueckgaben mit >= 1 Platte
            super().__init__(*a, **kw)
            self.g = _RecordingGame(self.g, self)
            _W["last_rep"] = self   # bei einer Ausnahme aus agl.run bleibt der Teil-Replay greifbar

        def _guard(self, fn, *a, **kw):
            n_before = len(self.events)
            try:
                return fn(*a, **kw)
            except Exception:
                # Ein Ereignis aus dem abweichenden oder abgelehnten Aufruf zaehlt nicht.
                del self.events[n_before:]
                raise

        def apply(self, lines, li, method, *args, **kwargs):
            return self._guard(super().apply, lines, li, method, *args, **kwargs)

        def apply_ambiguous(self, lines, li, method, candidates):
            return self._guard(super().apply_ambiguous, lines, li, method, candidates)

        def end_tiling_cascade(self, lines, li):
            return self._guard(super().end_tiling_cascade, lines, li)

        def resolve_dome(self, lines, li, tile_id, slot_row, slot_col, rotation):
            stj = json.loads(self.g.state_json())
            for mv in stj["valid_moves"]:
                if (mv["type"] == "dome_stack_choose" and mv["chosen_id"] == tile_id
                        and mv["slot_row"] == slot_row and mv["slot_col"] == slot_col
                        and mv["rotation"] == rotation):
                    ro = [int(x) for x in (mv.get("return_order") or [])]
                    block_idx = self.n_blocks
                    if ro:
                        self.n_blocks += 1
                    if len(ro) >= 2:
                        j = len(self.return_events)
                        cand = int(_W.get("plan", {}).get(j, 0))
                        self.return_events.append({"idx": j, "n": len(ro), "cand": cand, "block": block_idx})
                        order = [ro[cand]] + [x for i, x in enumerate(ro) if i != cand]
                        return self.apply(lines, li, "apply_dome_stack_choose", tile_id, slot_row,
                                          slot_col, rotation, return_order=order)
                    return self.apply(lines, li, "apply_dome_stack_choose", tile_id, slot_row,
                                      slot_col, rotation, return_order=ro)
            return super().resolve_dome(lines, li, tile_id, slot_row, slot_col, rotation)

    return AivatReplayer


def _replay_once(game: dict, tmp_dir: str, plan: dict):
    """Ein Replay mit Rueckleg-Plan. Rueckgabe (rep, reach, divergence_or_None); `reach` =
    Zahl der angewandten Engine-Aufrufe (robust auch bei einer Ausnahme mitten im Lauf)."""
    agl = _W["agl"]
    header = {"players": game.get("names") or ["NetzA", "NetzB"],
              "first_player": game.get("first_player", 0),
              "seed": game.get("game_seed", 0)}
    # K2-Zeilen ("hoert auf zu ziehen") kennt der Replayer nicht; im Replay ist das
    # Tor aus, die Wahl folgt direkt auf das Ziehen -- alle uebrigen Zeilen gleich.
    body = [l for l in game["log"] if not STOP_LINE.match(l)]
    path = pathlib.Path(tmp_dir) / "game.log"
    path.write_text("# " + json.dumps(header, ensure_ascii=False) + "\n" + "\n".join(body) + "\n",
                    encoding="utf-8", newline="\n")
    _W["plan"] = plan
    _W["last_rep"] = None
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            rep, _lines, _li, div = agl.run(path, model_path=None, sims=1, c_puct=0.3,
                                            do_oracle=False, limit=None)
    except Exception as e:  # noqa: BLE001 -- Engine lehnt einen Zug ab: wie eine Divergenz
        rep = _W["last_rep"]
        if rep is None:
            raise
        div = f"{type(e).__name__}: {e}"
    return rep, len(rep.action_log), div


def _culprit_candidates(rep) -> list[dict]:
    """Rueckgaben, deren Block beim Abbruch schon angezogen war (Bloecke werden in
    Rueckgabe-Reihenfolge von oben verbraucht, state.rs note_dome_pool_draw_from_top)."""
    try:
        stx = json.loads(rep.g.state_json_exact())
        remaining = len(stx.get("dome_pool_known_blocks_exact") or [])
    except Exception:  # noqa: BLE001 -- Diagnose, kein Abbruchgrund
        remaining = 0
    reached_upto = rep.n_blocks - remaining  # Bloecke < reached_upto sind verbraucht, == reached_upto angezogen
    return [ev for ev in rep.return_events if ev["block"] <= reached_upto]


def replay_game(game: dict) -> tuple:
    """Replay mit Suche ueber die Rueckleg-Reihenfolge. Rueckgabe
    (rep, complete, attempts, reach, divergence)."""
    plan: dict[int, int] = {}
    tried: dict[int, set] = {}
    best = None
    attempts = 0
    with tempfile.TemporaryDirectory() as tmp:
        while attempts < MAX_REPLAY_ATTEMPTS:
            attempts += 1
            rep, li, div = _replay_once(game, tmp, plan)
            if best is None or li > best[1] or div is None:
                best = (rep, li, div)
            if div is None:
                return rep, True, attempts, li, None
            target = None
            for ev in sorted(_culprit_candidates(rep), key=lambda e: e["idx"], reverse=True):
                used = tried.setdefault(ev["idx"], set())
                used.add(ev["cand"])
                untried = [c for c in range(ev["n"]) if c not in used]
                if untried:
                    target = (ev["idx"], untried[0])
                    break
            if target is None:
                break
            j, c = target
            tried[j].add(c)
            plan = {k: v for k, v in plan.items() if k < j}
            plan[j] = c
            for k in [k for k in tried if k > j]:
                del tried[k]
    rep, li, div = best
    return rep, False, attempts, li, div


# ─── Gluecksterme je Partie ──────────────────────────────────────────────────

def _sample_post_states(ev: dict, game: dict, event_idx: int) -> list[str] | None:
    """K Ausgaenge des Ereignisses als exakte Zustaende, oder None, wenn das Ereignis
    am Stapel nichts zu mischen hat (Term exakt 0)."""
    mr = _W["mr"]
    k_out = _W["k"]
    base = _W["seed"]
    gs = int(game.get("game_seed", 0))
    if ev["kind"] == "start":
        names = tuple(game.get("names") or ["NetzA", "NetzB"])
        fp = int(game.get("first_player", 0))
        return [mr.PyGame(names, fp, sample_seed(base, gs, event_idx, k) & 0xFFFFFFFFFFFFFFFF).state_json_exact()
                for k in range(k_out)]
    out = []
    for k in range(k_out):
        s = sample_seed(base, gs, event_idx, k)
        g = mr.PyGame.from_state_json_exact(ev["pre"], s)
        prefix = g.resample_hidden(splitmix64(s ^ 0x5EED), ev["kind"] == "round", True)
        if ev["kind"] != "round" and prefix < 2:
            return None
        if ev["kind"] == "round":
            # `tiling_done` wird nicht serialisiert (serialize.rs, Kommentar "tiling_done:
            # nicht serialisiert"): der Gegner, der sein Tiling schon beendet hatte, beendet
            # es in der wiederhergestellten Partie noch einmal. Ohne Nebenwirkung ausser
            # `current_player` (game.rs Game::end_tiling); erst der zweite Aufruf loest den
            # Rundenuebergang aus.
            g.end_tiling(1 - int(ev["args"][0]))
        getattr(g, ev["method"])(*ev["args"], **ev["kwargs"])
        if ev["kind"] == "round" and g.phase() == "tiling":
            raise RuntimeError("Stichprobe hat den Rundenuebergang nicht ausgeloest")
        out.append(g.state_json_exact())
    return out


def process_game(task: tuple) -> dict:
    gi, game = task
    t0 = time.time()
    a_board = 0 if game.get("board0_name") == _W["name_a"] else 1
    scores = game["scores"]
    rec = {"index": gi, "pair_index": game.get("pair_index"), "block_seed": game.get("block_seed"),
           "orientation": game.get("orientation"), "game_seed": game.get("game_seed"), "a_board": a_board,
           "margin_p0": scores[0] - scores[1], "win_p0": 1.0 if game["winner"] == 0 else 0.0}
    try:
        rep, complete, attempts, li, div = replay_game(game)
    except Exception as e:  # noqa: BLE001 -- Partie faellt aus, Lauf geht weiter
        rec.update({"error": f"{type(e).__name__}: {e}", "complete": False, "n_events": 0,
                    "luck_margin_p0": 0.0, "luck_win_p0": 0.0, "luck_margin_lin_p0": 0.0,
                    "s": time.time() - t0})
        return rec
    rec.update({"complete": complete, "replay_attempts": attempts, "engine_calls_reached": li,
                "n_log_lines": len(game["log"]), "divergence": (div or "")[:300] or None})
    if complete:
        rec["replay_scores_match"] = list(rep.g.scores()) == list(scores)

    events = rep.events
    batch: list[str] = []
    spans = []  # (event_idx, kind, round, start_in_batch, n_samples)
    n_zero = 0
    n_sample_fail = 0
    for ei, ev in enumerate(events):
        try:
            samples = _sample_post_states(ev, game, ei)
        except Exception:  # noqa: BLE001 -- haengt nur am Vorzustand und den Seeds
            n_sample_fail += 1
            continue
        if samples is None:
            n_zero += 1
            continue
        spans.append((ei, ev["kind"], ev["round"], len(batch), len(samples)))
        batch.append(ev["post"])
        batch.extend(samples)
    heads = _W["mr"].net_heads_states_json_batch(batch, _W["model"]) if batch else []
    vals = [heads_to_p0(r) for r in heads]
    luck_m = luck_w = luck_l = 0.0
    by_kind: dict[str, dict] = {}
    for ei, kind, rnd, start, n in spans:
        m_act, w_act = vals[start][0], vals[start][1]
        ms = [v[0] for v in vals[start + 1:start + 1 + n]]
        ws = [v[1] for v in vals[start + 1:start + 1 + n]]
        cm = m_act - sum(ms) / n
        cw = w_act - sum(ws) / n
        cl = vals[start][2] - sum(v[2] for v in vals[start + 1:start + 1 + n]) / n
        luck_m += cm
        luck_w += cw
        luck_l += cl
        d = by_kind.setdefault(kind, {"n": 0, "luck_margin_p0": 0.0, "luck_win_p0": 0.0, "sum_sq_margin": 0.0})
        d["n"] += 1
        d["luck_margin_p0"] += cm
        d["luck_win_p0"] += cw
        d["sum_sq_margin"] += cm * cm
    rec.update({"n_events": len(events), "n_events_scored": len(spans), "n_events_zero": n_zero,
                "n_sample_fail": n_sample_fail,
                "last_event_round": max((e["round"] for e in events), default=0),
                "luck_margin_p0": luck_m, "luck_win_p0": luck_w, "luck_margin_lin_p0": luck_l,
                "by_kind": by_kind,
                "n_net_evals": len(batch), "s": time.time() - t0})
    return rec


def _worker_init(model: str, k: int, seed: int, name_a: str):
    os.environ.setdefault("MOSAIC_ENTITY_NATIVE", "1")
    import mosaic_rust  # noqa: WPS433 -- erst nach dem Env-Knopf laden
    import analyze_game_log as agl
    for need in ("from_state_json_exact",):
        if not hasattr(mosaic_rust.PyGame, need):
            raise SystemExit(f"ABBRUCH: das installierte Wheel kennt PyGame.{need} nicht (par.10.19-Bau fehlt)")
    if not hasattr(mosaic_rust, "net_heads_states_json_batch"):
        raise SystemExit("ABBRUCH: das installierte Wheel kennt net_heads_states_json_batch nicht")
    agl.Replayer = _make_replayer_class(agl)   # `_replay_once` in agl liest den Namen zur Laufzeit
    _W.update({"mr": mosaic_rust, "agl": agl, "model": model, "k": k, "seed": seed, "name_a": name_a})


# ─── Auswertung ──────────────────────────────────────────────────────────────

def _mean_se(xs: list[float]) -> tuple[float, float]:
    if len(xs) < 2:
        return (xs[0] if xs else float("nan")), float("nan")
    return st.fmean(xs), st.stdev(xs) / math.sqrt(len(xs))


def evaluate(games_out: list[dict], name_a: str) -> dict:
    """Gepaarte Auswertung auf Block-Ebene (Bloecke a 5 Paare wie die Arena), aus Sicht
    von Arm A. Zielgroessen: Margin (Punkte) und Sieg (Anteil)."""
    for r in games_out:
        sgn = 1.0 if r["a_board"] == 0 else -1.0
        r["margin_a"] = sgn * r["margin_p0"]
        r["luck_margin_a"] = sgn * r["luck_margin_p0"]
        r["margin_a_corr"] = r["margin_a"] - r["luck_margin_a"]
        r["luck_margin_lin_a"] = sgn * r.get("luck_margin_lin_p0", 0.0)
        r["margin_a_corr_lin"] = r["margin_a"] - r["luck_margin_lin_a"]
        win_a = r["win_p0"] if r["a_board"] == 0 else 1.0 - r["win_p0"]
        luck_w_a = r["luck_win_p0"] if r["a_board"] == 0 else -r["luck_win_p0"]
        r["win_a"], r["luck_win_a"], r["win_a_corr"] = win_a, luck_w_a, win_a - luck_w_a

    pairs: dict[tuple, list[dict]] = {}
    for r in games_out:
        pairs.setdefault((r["block_seed"], r["pair_index"]), []).append(r)
    full_pairs = {k: v for k, v in pairs.items() if len(v) == 2}
    blocks: dict = {}
    for (bs, pi), v in full_pairs.items():
        blocks.setdefault(bs, []).append(v)

    def stat(key: str) -> dict:
        game_vals = [r[key] for r in games_out]
        pair_vals = [st.fmean(r[key] for r in v) for v in full_pairs.values()]
        block_vals = [st.fmean(st.fmean(r[key] for r in v) for v in bl) for bl in blocks.values()]
        gm, gse = _mean_se(game_vals)
        pm, pse = _mean_se(pair_vals)
        bm, bse = _mean_se(block_vals)
        return {"mean": bm, "block_se": bse, "n_blocks": len(block_vals), "pair_se": pse,
                "n_pairs": len(pair_vals), "game_sd": st.stdev(game_vals) if len(game_vals) > 1 else None,
                "n_games": len(game_vals)}

    def crossfit(raw_k: str, luck_k: str) -> dict:
        """Kontrollvariable mit Koeffizient beta statt 1: raw - beta * luck. Erwartungstreu
        fuer JEDES feste beta (E[luck] = 0). beta je Block aus den Paaren der UEBRIGEN
        Bloecke geschaetzt (Kreuzanpassung), damit der Block, auf dem korrigiert wird, sein
        eigenes beta nicht mitbestimmt."""
        per_block = {bs: [(st.fmean(r[raw_k] for r in v), st.fmean(r[luck_k] for r in v)) for v in bl]
                     for bs, bl in blocks.items()}
        block_vals, betas = [], []
        for bs, prs in per_block.items():
            other = [x for b2, p2 in per_block.items() if b2 != bs for x in p2]
            if len(other) < 3 or st.pvariance([o[1] for o in other]) == 0:
                beta = 0.0
            else:
                beta = st.covariance([o[0] for o in other], [o[1] for o in other]) / st.variance([o[1] for o in other])
            betas.append(beta)
            block_vals.append(st.fmean(x - beta * l for x, l in prs))
        m, se = _mean_se(block_vals)
        all_pairs = [x for p2 in per_block.values() for x in p2]
        corr_rl = st.correlation([x for x, _ in all_pairs], [l for _, l in all_pairs]) if len(all_pairs) > 2 else None
        return {"mean": m, "block_se": se, "beta_mean": st.fmean(betas) if betas else None,
                "beta_min": min(betas) if betas else None, "beta_max": max(betas) if betas else None,
                "pair_corr_raw_luck": corr_rl}

    out = {}
    for target, raw_k, corr_k, luck_k in (("margin", "margin_a", "margin_a_corr", "luck_margin_a"),
                                          ("margin_lin", "margin_a", "margin_a_corr_lin", "luck_margin_lin_a"),
                                          ("win", "win_a", "win_a_corr", "luck_win_a")):
        raw, corr, luck = stat(raw_k), stat(corr_k), stat(luck_k)
        cf = crossfit(raw_k, luck_k)
        cf["variance_ratio_block"] = (cf["block_se"] / raw["block_se"]) ** 2 if raw["block_se"] else None
        ratio = (corr["block_se"] / raw["block_se"]) ** 2 if raw["block_se"] else float("nan")
        # Plausibilitaet: Differenz roh-korrigiert ist die Gluecksumme; ihr Mittel
        # muss im Rahmen IHRER Block-SE bei 0 liegen (Erwartung 0 per Konstruktion).
        out[target] = {
            "raw": raw, "corrected": corr, "luck_sum_a": luck, "crossfit_beta": cf,
            "variance_ratio_block": ratio,
            "variance_ratio_game": ((corr["game_sd"] / raw["game_sd"]) ** 2) if raw["game_sd"] else None,
            "games_saved_fraction": (1.0 - ratio) if ratio == ratio else None,
            "equivalent_pairs_raw_for_corrected_se": (raw["n_pairs"] / ratio) if ratio and ratio == ratio else None,
            "luck_mean_over_se": (luck["mean"] / luck["block_se"]) if luck["block_se"] else None,
        }
    # Gluecksumme je Seite (Brett 0) ueber alle Partien, und je Ereignisart.
    lp0 = [r["luck_margin_p0"] for r in games_out]
    m, se = _mean_se(lp0)
    kinds: dict = {}
    for r in games_out:
        for kind, d in (r.get("by_kind") or {}).items():
            kk = kinds.setdefault(kind, {"n_events": 0, "sum_sq": 0.0})
            kk["n_events"] += d["n"]
            kk["sum_sq"] += d.get("sum_sq_margin", 0.0)
    for kind in kinds:
        vals = [((r.get("by_kind") or {}).get(kind) or {}).get("luck_margin_p0", 0.0) for r in games_out]
        km, kse = _mean_se(vals)
        n_ev = kinds[kind]["n_events"]
        kinds[kind] = {"n_events": n_ev,
                       "rms_luck_margin_per_event": math.sqrt(kinds[kind]["sum_sq"] / n_ev) if n_ev else None,
                       "mean_luck_margin_p0_per_game": km,
                       "se": kse, "sd_per_game": st.stdev(vals) if len(vals) > 1 else None}
    out["luck_margin_p0_per_game"] = {"mean": m, "se": se, "n": len(lp0)}
    out["by_kind"] = kinds
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--artifact", action="append", required=True)
    ap.add_argument("--model", default=DEFAULT_MODEL)
    ap.add_argument("--k", type=int, default=16, help="Ausgaenge je Ereignis (Stichprobe)")
    ap.add_argument("--seed", type=int, default=20261219)
    ap.add_argument("--workers", type=int, default=10)
    ap.add_argument("--limit", type=int, default=None, help="nur die ersten N Partien (Rauchprobe)")
    ap.add_argument("--out-dir", default="evaluations/artifacts")
    ap.add_argument("--tag", default="", help="Zusatz im Ausgabenamen")
    args = ap.parse_args()
    os.environ.setdefault("MOSAIC_ENTITY_NATIVE", "1")
    from multiprocessing import get_context

    for art in args.artifact:
        t_wall = time.time()
        t_cpu0 = time.process_time()
        d = json.loads(pathlib.Path(art).read_text(encoding="utf-8"))
        games = d.get("games")
        if not isinstance(games, list) or not games:
            print(f"{art}: keine Partien mit Log (--log-games fehlt?)", flush=True)
            continue
        if args.limit:
            games = games[:args.limit]
        name_a = d["name_a"]
        print(f"{art}: {len(games)} Partien, A={name_a}, B={d['name_b']}, Netz M={args.model}, "
              f"K={args.k}, Seed {args.seed}, {args.workers} Prozesse", flush=True)
        ctx = get_context("spawn")
        results = []
        worker_cpu = 0.0
        with ctx.Pool(args.workers, initializer=_worker_init,
                      initargs=(args.model, args.k, args.seed, name_a)) as pool:
            for i, r in enumerate(pool.imap_unordered(process_game, list(enumerate(games)), chunksize=1), 1):
                results.append(r)
                worker_cpu += r.get("s", 0.0)
                if i % 10 == 0 or i == len(games):
                    n_ok = sum(1 for x in results if x.get("complete"))
                    print(f"  {i}/{len(games)} Partien, voll replayt {n_ok}, "
                          f"{time.time() - t_wall:.0f}s", flush=True)
        results.sort(key=lambda r: r["index"])
        ev = evaluate(results, name_a)
        n_complete = sum(1 for r in results if r.get("complete"))
        n_events = sum(r.get("n_events", 0) for r in results)
        wall = time.time() - t_wall
        out = {
            "artifact": art, "name_a": name_a, "name_b": d["name_b"], "model_m": args.model,
            "k": args.k, "seed": args.seed, "value_scale": VALUE_SCALE, "block_pairs": BLOCK_PAIRS,
            "n_games": len(results), "n_complete_replays": n_complete,
            "n_events_recorded": n_events,
            "n_events_scored": sum(r.get("n_events_scored", 0) for r in results),
            "replay_scores_mismatch": sum(1 for r in results if r.get("replay_scores_match") is False),
            "errors": [r for r in results if r.get("error")][:20],
            "result": ev,
            "mosaic_env": {k: v for k, v in os.environ.items() if k.startswith("MOSAIC_")},
            "laufzeit": {"wanduhr_s": round(wall, 1),
                         "cpu_s": round(time.process_time() - t_cpu0 + worker_cpu, 1),
                         "threads": args.workers, "s_je_partie": round(wall / max(1, len(results)), 3)},
            "games": results,
        }
        stem = pathlib.Path(art).stem
        out_path = pathlib.Path(args.out_dir) / f"luck_correction_{stem}{args.tag}.json"
        out_path.write_text(json.dumps(out, ensure_ascii=False, indent=1), encoding="utf-8")
        mr, mc = ev["margin"]["raw"], ev["margin"]["corrected"]
        wr, wc = ev["win"]["raw"], ev["win"]["corrected"]
        print(f"  Margin A: roh {mr['mean']:+.2f} (Block-SE {mr['block_se']:.2f}) -> korrigiert "
              f"{mc['mean']:+.2f} (Block-SE {mc['block_se']:.2f}), Varianzverhaeltnis "
              f"{ev['margin']['variance_ratio_block']:.3f}", flush=True)
        print(f"  Sieg A:   roh {wr['mean']:.3f} (Block-SE {wr['block_se']:.3f}) -> korrigiert "
              f"{wc['mean']:.3f} (Block-SE {wc['block_se']:.3f}), Varianzverhaeltnis "
              f"{ev['win']['variance_ratio_block']:.3f}", flush=True)
        for tgt in ("margin", "margin_lin", "win"):
            cf = ev[tgt]["crossfit_beta"]
            print(f"  {tgt}: beta=1 Verhaeltnis {ev[tgt]['variance_ratio_block']:.3f}; kreuzangepasst "
                  f"beta~{cf['beta_mean']:.3f} Verhaeltnis {cf['variance_ratio_block']:.3f}, "
                  f"Korrelation roh/Glueck je Paar {cf['pair_corr_raw_luck']:.3f}; "
                  f"Glueck-Mittel/SE {ev[tgt]['luck_mean_over_se']:+.2f}", flush=True)
        print(f"  voll replayt {n_complete}/{len(results)}, {wall:.0f}s -> {out_path}", flush=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
