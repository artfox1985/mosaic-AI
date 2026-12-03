# -*- coding: utf-8 -*-
"""Netz-Audit, Pruefung (3) "Zielpruefungen Z1-Z3" (PREREG_entity_search_generations.md, Abschnitt
"Pruefkanaele", Punkt (3) samt Absatz "Grundmenge geaendert": 200 Partien aus dem g2-Fenster).

Rechnet die Trainingsziele einer seed-gezogenen Partie-Stichprobe aus dem Spielverlauf neu und haelt sie
gegen das, was der Lader daraus macht (dieselben Ableitungsfunktionen wie `engine/py/corpus_dataset.py`,
wo sie als Funktion existieren; wo der Lader inline rechnet, eine zeilengetreue Nachbildung mit Fundstelle):

Z1  M* (`margin_eff_final`, `corpus_dataset.effective_margin_of_step`), `wdl_outcome` und die
    Gleichstandsregel gegen die ENGINE-Endwertung: der letzte Tiling-Record der Runde 5 (Aktion
    `end_tiling`) wird ueber das Wheel als Spiel wiederhergestellt (`state_json_to_exact_json`,
    `PyGame.from_state_json_exact`), das Tiling beider Seiten beendet (Rundenabrechnung), die Endwertung
    angewandt (`PyGame.end_scoring_json`), Sieger nach `game.rs::determine_winner` (Gleichstand:
    `first_player_next_round` des Endzustands, docs/engine_manual.md Abschnitt 6).
Z2  `m_now` ohne und mit Buchung (`corpus_dataset.margin_now_of_step` unter
    `MOSAIC_MARGIN_NOW_BOOKED` aus/an) gegen die Engine (`pending_settlement_deductions_from_json`
    direkt, Gegenroute `margin_booked_values_from_json`), Ego-Invariante `player == current_player`,
    Phasenregel, Konstanz im Tiling, und an JEDER Rundenabrechnung die tatsaechliche Abrechnung der
    Engine (Stand danach = max(Stand + Abzug, 0), margin_booked.rs Test
    `booking_equals_the_actual_settlement`).
Z3  Policy-Ziele: Rohsumme 1 (Toleranz 1e-4), Ladersumme 1, Masse auf illegalen Zuegen 0 (gegen
    `valid_actions` des Records und fuer Steinzuege gegen `stone_move_outcomes_from_json`), Entropie je
    Klasse, Knotenart und Runde, Anteil `policy_target_valid` False je Klasse gegen das Erzeugungsrezept
    und das Policy-Gewicht `pol_w` des Laders unter der Trainings-Umgebung.

Jede Abweichung wird einzeln gelistet (Datei, Partie, Zug, Feld, Soll, Ist), je Pruefung hoechstens
`--max-listed-per-check` Eintraege (die Zaehlung bleibt vollstaendig).

Umgebung: vor dem Import des Laders werden die `env`-Eintraege des Trainingsrezepts gesetzt
(Default models/entity_g2_train.recipe.json; dort u.a. MOSAIC_IGNORE_POLICY_TARGET_VALID und
MOSAIC_MARGIN_NOW_BOOKED), denn `neural_net._IGNORE_PTV` wird beim Import gebunden.

Aufruf (aus dem Projektordner, exklusiv: Lader und Wheel erzeugen Rechenlast):
    python -X utf8 -u tools/probes/target_audit.py
    python -X utf8 -u tools/probes/target_audit.py --file-list data/window_entity_g2.txt \\
        --n-games 200 --seed 20261203
    # optional zusaetzlich gegen einen gebauten Cache (Zeilenfolge = Dateiliste des Caches):
    python -X utf8 -u tools/probes/target_audit.py --cache-file data/.cache_xxx.h5 \\
        --cache-order-list data/window_entity_g2_train.txt

Artefakt: evaluations/artifacts/target_audit_<fenstername>.json (Fenstername = Stamm der Dateiliste).
"""
from __future__ import annotations

import argparse
import json
import math
import os
import random
import re
import sys
import time
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

DEFAULT_FILE_LIST = "data/window_entity_g2.txt"
DEFAULT_TRAIN_RECIPE = "models/entity_g2_train.recipe.json"
DEFAULT_SEED = 20261203
POLICY_SUM_TOL = 1e-4          # Prereg (3): "Summe 1 (Toleranz 1e-4)"
ILLEGAL_MASS_TOL = 1e-6        # Soll 0; float32-Rest nach Normierung
CACHE_POLICY_TOL = 2e-3        # Cache haelt policies als float16 (corpus_dataset.py:2179-2181)
FILE_RE = re.compile(r"^selfplay_(?P<cls>.+?)_\d{8}_\d{4}_g\d+\.pkl$")

# Fundstellen der Gegenrechnungen (geprueft beim Bau 2026-12-03 durch Lesen der Dateien).
SOURCES = {
    "loader_m_star": "engine/py/corpus_dataset.py:442-463 (effective_margin_of_step)",
    "loader_m_now": "engine/py/corpus_dataset.py:466-487 (margin_now_of_step)",
    "loader_wdl_outcome": "engine/py/corpus_dataset.py:1697-1698, 1804-1805, 1909-1910, 1928-1929 (inline)",
    "loader_policy_target": "engine/py/corpus_dataset.py:1951-1960 (inline), Schaerfung neural_net.py:1567",
    "loader_mask": "engine/py/corpus_dataset.py:1962-1975 (inline, Policy-IDs immer in der Maske)",
    "loader_pol_w": "engine/py/corpus_dataset.py:1998-2128 (inline), _IGNORE_PTV neural_net.py:9",
    "loader_value_weight": "engine/py/corpus_dataset.py:408-419 (dice_phase_value_weight)",
    "booking_knob": "engine/py/margin_booked_features.py:52-58, 113-120",
    "engine_deduction": "engine/src/margin_booked.rs:159-175 (roh, ohne Klemmung), 198-216 (JSON-Pfad)",
    "engine_booked_values": "engine/src/margin_booked.rs:181-187, 219-231 (Ego = current_player)",
    "engine_settlement_rule": "engine/src/margin_booked.rs:331-357 (Test), docs/engine_manual.md:183-187",
    "engine_winner": "engine/src/game.rs:736-751 (determine_winner), docs/engine_manual.md:228-230",
    "engine_end_tiling": "engine/src/game.rs:1504-1517, 1521ff (execute_end_tiling)",
    "tiling_done_not_serialized": "engine/src/serialize.rs:1152-1154",
    "record_stamping": "engine/src/self_play.rs:7857-7861 (Endwertung), 7914-7920 (scores/winner/completed)",
    "ego_invariant": "engine/src/self_play.rs:2102-2108 (player == state.current_player fuer jeden Record)",
    "pcr_value_only": "engine/src/self_play.rs:6354, 6416, 9811-9812; self_play.py:1913-1918",
    "tiling_record": "engine/src/self_play.rs:3083-3116 (Policy = One-hot, end_tiling)",
    "wheel_exports": "engine/src/lib.rs:1861 stone_move_outcomes_from_json, 2312 margin_booked_values_from_json, "
                     "2326 pending_settlement_deductions_from_json, 2445 state_json_to_exact_json; "
                     "engine/src/py.rs:324 from_state_json_exact, 785 end_tiling, 837 end_scoring_json",
    "expectation_value_only_masked": "evaluations/PREREG_entity_g2_window.md:53-54 (Schwarm: Policy maskiert)",
}


# --------------------------------------------------------------------------------------------------------
# Reine Logik (ohne Lader, ohne Wheel; tools/tests/test_target_audit.py)
# --------------------------------------------------------------------------------------------------------

def read_file_list(path: Path) -> list[str]:
    """Ein Basename je Zeile, `#`-Kommentare und Leerzeilen ignoriert (Format von
    tools/build_window_entity_g2.py `read_list`)."""
    with open(path, encoding="utf-8") as fh:
        return [ln.strip() for ln in fh if ln.strip() and not ln.lstrip().startswith("#")]


def class_of(basename: str) -> str:
    m = FILE_RE.match(os.path.basename(basename))
    return m.group("cls") if m else "unknown"


def policy_target(entries, action_to_id, num_actions: int, sharpen: float):
    """Nachbildung von corpus_dataset.py:1951-1960: Masse je Aktions-ID addieren, auf Summe 1
    normieren (nur bei Summe > 0), dann p^sharpen und erneut normieren. Rueckgabe (np.ndarray float32,
    Rohsumme der `prob`-Felder)."""
    import numpy as np
    t = np.zeros(num_actions, dtype=np.float32)
    raw = 0.0
    for pe in entries:
        t[action_to_id(pe["action"])] += pe["prob"]
        raw += float(pe["prob"])
    s = t.sum()
    if s > 0:
        t /= s
    if sharpen != 1.0:
        t = np.power(t, sharpen, dtype=np.float32)
        s2 = t.sum()
        if s2 > 0:
            t /= s2
    return t, raw


def entropy_nats(t) -> float:
    """Shannon-Entropie in nats ueber die positiven Eintraege."""
    import numpy as np
    p = np.asarray(t, dtype=np.float64)
    p = p[p > 0]
    return float(-(p * np.log(p)).sum()) if p.size else 0.0


def illegal_mass(t, legal_ids) -> float:
    """Zielmasse auf IDs ausserhalb `legal_ids`."""
    import numpy as np
    t = np.asarray(t, dtype=np.float64)
    keep = np.zeros(t.shape[0], dtype=bool)
    for i in legal_ids:
        keep[int(i)] = True
    return float(t[~keep].sum())


def loader_wdl_outcome(step) -> float:
    """Nachbildung von corpus_dataset.py:1697-1698/1804-1805/1909-1910/1928-1929: 1/0 nach `winner`
    bei abgeschlossener Partie, sonst -1 (auch ohne `scores`/`winner`)."""
    completed = step.get("completed", True) is not False
    if "scores" in step and "winner" in step:
        if completed:
            return 1.0 if int(step["winner"]) == int(step["player"]) else 0.0
        return -1.0
    return -1.0


def loader_policy_weight(step, ignore_ptv: bool, asym_masked=None, file_policy_carrier: bool = True) -> float:
    """Nachbildung von corpus_dataset.py:1998-2128 (pol_w). `asym_masked(step) -> bool` steht fuer
    `asymmetric_policy_masked(step, eps, mask_dice_trigger)` (corpus_dataset.py:381-405)."""
    phase = step["state"].get("phase")
    is_start = any(pe["action"].get("is_start") for pe in step["policy"])
    start_by_search = bool(step.get("start_by_search")) and step.get("policy_target_valid") is not False
    w = 1.0 if (phase == "drafting" and not is_start) or start_by_search else 0.0
    if not file_policy_carrier:
        w = 0.0
    if step.get("policy_target_valid") is False and not ignore_ptv:
        w = 0.0
    if step.get("return_order_randomized") is True:
        w = 0.0
    if step.get("fallback_random_action") is True:
        w = 0.0
    if step.get("policy_from_revealed_fronts") is True:
        w = 0.0
    if asym_masked is not None and asym_masked(step):
        w = 0.0
    return w


def node_kind_of(step) -> str:
    """Knotenart eines Records: `search_sims.node_kind` (self_play.rs:7539-7545, Namen
    net_mcts.rs:8811-8818), sonst aus Phase/Record-Typ abgeleitet."""
    st = step.get("state") or {}
    if st.get("phase") == "tiling" or "tiling_choice" in step:
        return "tiling"
    if any((pe.get("action") or {}).get("is_start") for pe in step.get("policy") or []):
        return "start"
    if step.get("dice_place"):
        return "dice_place"
    ss = step.get("search_sims")
    if isinstance(ss, dict) and ss.get("node_kind"):
        return str(ss["node_kind"])
    return "drafting_ohne_suche"


def engine_winner(scores, first_player_next_round) -> int:
    """game.rs:736-751: hoeherer geklemmter Stand, bei Gleichstand `first_player_next_round`."""
    s0, s1 = int(scores[0]), int(scores[1])
    if s0 > s1:
        return 0
    if s1 > s0:
        return 1
    return int(first_player_next_round)


def expected_m_star(scores, winner: int, player: int) -> float:
    """M* aus Engine-Stand und Engine-Sieger (Definition corpus_dataset.py:442-463, unabhaengig
    nachgerechnet): Differenz aus Sicht von `player`, Gleichstand +1/-1 nach Sieger."""
    m = float(scores[player]) - float(scores[1 - player])
    if m == 0.0:
        return 1.0 if winner == player else -1.0
    return m


def settled_score(before: int, deduction: int) -> int:
    """Stand nach der Rundenabrechnung ohne ausstehende Tiling-Punkte: max(S + d, 0)
    (margin_booked.rs:331-357, docs/engine_manual.md:183-187)."""
    return max(int(before) + int(deduction), 0)


def match_recipe_class(cls: str, recipe_classes: dict) -> tuple[str | None, dict | None]:
    """Laengste Rezept-`version`, die Praefix des Klassennamens ist (Dateien wie
    `v35-b16-policy-s400-k12` tragen hinter der Version einen Korrektur-Suffix)."""
    best = None
    for version, info in recipe_classes.items():
        if cls == version or cls.startswith(version + "-"):
            if best is None or len(version) > len(best):
                best = version
    return (best, recipe_classes[best]) if best else (None, None)


def group_games(recs):
    """Records nach `game_id` gruppieren, Reihenfolge erhalten. Rueckgabe (dict gid -> Records,
    gids in Reihenfolge des ersten Auftretens, Menge der gids, deren Records NICHT zusammenhaengend
    stehen)."""
    games: dict = {}
    first_seen: list = []
    broken: set = set()
    prev = None
    started = False
    for r in recs:
        gid = r.get("game_id")
        if gid not in games:
            games[gid] = []
            first_seen.append(gid)
        elif started and gid != prev:
            broken.add(gid)
        games[gid].append(r)
        prev, started = gid, True
    return games, first_seen, broken


def sample_games(files: list[str], n_games: int, per_file: int, seed: int, load_fn, progress=None):
    """Seed-gezogene Partien: Dateiliste mischen, je Datei hoechstens `per_file` Partien (seed-gezogen
    aus den `game_id` der Datei), bis `n_games` erreicht sind. `load_fn(basename) -> list[dict]`.
    Rueckgabe Liste von (basename, game_id, records_der_partie, contiguous)."""
    rng = random.Random(seed)
    order = list(files)
    rng.shuffle(order)
    out = []
    for b in order:
        if len(out) >= n_games:
            break
        recs = load_fn(b)
        games, first_seen, broken = group_games(recs)
        k = min(per_file, len(first_seen), n_games - len(out))
        for gid in rng.sample(sorted(first_seen, key=lambda g: (g is None, str(g))), k):
            out.append((b, gid, games[gid], gid not in broken))
        if progress:
            progress(len(out), b)
    return out


class Deviations:
    """Sammelt Abweichungen einzeln, mit Kappung je Pruefung (Zaehlung vollstaendig)."""

    def __init__(self, cap: int):
        self.cap = cap
        self.items: list[dict] = []
        self.counts: Counter = Counter()

    def add(self, check: str, field: str, file: str, game, record_index, want, got, step=None, note=None):
        self.counts[check] += 1
        if self.cap and self.counts[check] > self.cap:
            return
        st = (step or {}).get("state") or {}
        item = {"pruefung": check, "feld": field, "datei": file, "partie": game, "zug": record_index,
                "runde": st.get("round"), "phase": st.get("phase"), "soll": want, "ist": got}
        if note:
            item["hinweis"] = note
        self.items.append(item)

    def capped(self) -> dict:
        return {k: v - self.cap for k, v in self.counts.items() if self.cap and v > self.cap}


def metric(value, n: int, base: str, unit: str) -> dict:
    """Kennzahl mit n, Grundmenge und Einheit (CLAUDE.md Regel 0, Zusatz 2)."""
    return {"wert": value, "n": n, "grundmenge": base, "einheit": unit}


def share(k: int, n: int):
    return round(k / n, 6) if n else None


def finite_equal(a: float, b: float) -> bool:
    if isinstance(a, float) and isinstance(b, float) and math.isnan(a) and math.isnan(b):
        return True
    return float(a) == float(b)


# --------------------------------------------------------------------------------------------------------
# Umgebung, Rezepte
# --------------------------------------------------------------------------------------------------------

def apply_train_env(recipe_path: Path) -> dict:
    """Setzt die `env`-Eintraege des Trainingsrezepts VOR dem Import des Laders. Ein bereits anders
    gesetzter Wert ist ein harter Fehler (sonst prueft das Werkzeug eine andere Zieldefinition)."""
    d = json.loads(recipe_path.read_text(encoding="utf-8"))
    env = {str(k): str(v) for k, v in (d.get("env") or {}).items()}
    # Das Traeger-Manifest ist keine Zieldefinition: es nullt beim Zusammenfuegen des Fenster-Caches das
    # Policy-Gewicht ganzer Dateien (build_cache_parallel.merge, mask_parts), die Ziele selbst bleiben gleich.
    # Es wird darum NICHT gesetzt und im Artefakt nur genannt (Feld env, Schluessel "_skipped").
    skipped = env.pop("MOSAIC_CARRIER_MANIFEST", None)
    for k, v in env.items():
        cur = os.environ.get(k)
        if cur is not None and cur != v:
            raise SystemExit(f"ABBRUCH: {k}={cur!r} gesetzt, Trainingsrezept verlangt {v!r}.")
        os.environ[k] = v
    if os.environ.get("MOSAIC_CARRIER_MANIFEST"):
        raise SystemExit("ABBRUCH: MOSAIC_CARRIER_MANIFEST gesetzt; Traeger-Manifest wird nicht nachgebildet.")
    if skipped is not None:
        env["_skipped"] = f"MOSAIC_CARRIER_MANIFEST={skipped} (keine Zieldefinition, nicht gesetzt)"
    return env


def load_selfplay_recipe_classes(models_dir: Path) -> dict:
    """{version: {"rezept", "klasse", "value_only", "pcr_full_prob"}} aus allen models/*.recipe.json mit
    tool self_play."""
    out = {}
    for f in sorted(models_dir.glob("*.recipe.json")):
        try:
            d = json.loads(f.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            continue
        if d.get("tool") != "self_play":
            continue
        common = d.get("common") or {}
        for cname, c in (d.get("classes") or {}).items():
            v = c.get("version")
            if not v:
                continue
            out[v] = {"rezept": f.name, "klasse": cname,
                      "value_only": bool(c.get("value_only", common.get("value_only", False))),
                      "pcr_full_prob": c.get("pcr_full_prob", common.get("pcr_full_prob"))}
    return out


# --------------------------------------------------------------------------------------------------------
# Engine-Rekonstruktion
# --------------------------------------------------------------------------------------------------------

def engine_settle(mr, state: dict, seed: int = 0) -> dict:
    """Stellt den Zustand eines Tiling-Records als Spiel her und beendet das Tiling beider Seiten.

    `tiling_done` wird nicht serialisiert (serialize.rs:1152-1154): nach `end_tiling(p)` steht die
    Partie beim Gegner; der hat sein Tiling im Original schon beendet (sonst waere der Record nicht der
    letzte der Runde) und kann darum ebenfalls beenden, erst dann laeuft die Abrechnung
    (game.rs:1504-1517). Der Seed treibt nur Neumischen verdeckter Bestaende und die Turm-Nachfuellung
    (py.rs:311-323), keine Punkte (HERLEITUNG). Rueckgabe {before, after, phase_after, end: {...}|None}."""
    exact = mr.state_json_to_exact_json(json.dumps(state), seed)
    g = mr.PyGame.from_state_json_exact(exact, seed)
    before = list(g.scores())
    p = int(g.current_player())
    g.end_tiling(p)
    if g.phase() == "tiling":
        g.end_tiling(1 - p)
    after = list(g.scores())
    res = {"before": before, "after": after, "phase_after": g.phase(), "end": None}
    if g.phase() == "end":
        es = json.loads(g.end_scoring_json())
        final_scores = list(g.scores())
        fpnr = json.loads(g.state_json()).get("first_player_next_round")
        res["end"] = {"scores": final_scores, "first_player_next_round": fpnr,
                      "plates": {pi: {k: v.get("score") for k, v in d.items() if isinstance(v, dict)}
                                 for pi, d in es.get("end_scoring", {}).items()},
                      "plate_totals": {pi: d.get("total") for pi, d in es.get("end_scoring", {}).items()}}
    return res


# --------------------------------------------------------------------------------------------------------
# Hauptlauf
# --------------------------------------------------------------------------------------------------------

def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--file-list", default=DEFAULT_FILE_LIST)
    ap.add_argument("--data-dir", default="data")
    ap.add_argument("--n-games", type=int, default=200)
    ap.add_argument("--games-per-file", type=int, default=1,
                    help="hoechstens so viele Partien je Datei (Default 1: breite Streuung ueber Dateien)")
    ap.add_argument("--seed", type=int, default=DEFAULT_SEED)
    ap.add_argument("--train-recipe", default=DEFAULT_TRAIN_RECIPE)
    ap.add_argument("--no-train-env", action="store_true", help="Umgebung NICHT aus dem Trainingsrezept setzen")
    ap.add_argument("--max-listed-per-check", type=int, default=5000, help="0 = ohne Kappung")
    ap.add_argument("--no-engine-stone-check", action="store_true",
                    help="Steinzug-Legalitaet nicht gegen stone_move_outcomes_from_json pruefen")
    ap.add_argument("--cache-file", default=None)
    ap.add_argument("--cache-order-list", default=None,
                    help="Dateiliste in der Zeilenfolge des Caches (Pflicht mit --cache-file)")
    ap.add_argument("--out", default=None)
    args = ap.parse_args()

    t_wall, t_cpu = time.time(), time.process_time()
    os.chdir(ROOT)
    sys.path.insert(0, str(ROOT))
    sys.path.insert(0, str(ROOT / "engine" / "py"))

    train_env = {} if args.no_train_env else apply_train_env(ROOT / args.train_recipe)
    if args.cache_file and not args.cache_order_list:
        raise SystemExit("ABBRUCH: --cache-file verlangt --cache-order-list.")

    # Lader und Wheel erst JETZT importieren (Umgebung steht).
    import numpy as np
    import mosaic_rust as mr
    from corpus_io import load_records
    import neural_net as nn_mod
    from neural_net import action_to_id, POLICY_TARGET_SHARPEN_EXPONENT
    from config import NUM_ACTIONS
    import corpus_dataset as cd
    from margin_booked_features import pending_settlement_deductions, margin_booked_values
    from file_cache_key import _aggr_own_q_eps_key, _mask_dice_trigger_key

    ignore_ptv = bool(nn_mod._IGNORE_PTV)
    eps_raw = _aggr_own_q_eps_key()
    aggr_eps = None if eps_raw is None else float(eps_raw)
    mask_dice_trigger = _mask_dice_trigger_key()

    def asym(step):
        return cd.asymmetric_policy_masked(step, aggr_eps, mask_dice_trigger)

    def m_now_with(step, booked: bool) -> float:
        old = os.environ.get("MOSAIC_MARGIN_NOW_BOOKED")
        os.environ["MOSAIC_MARGIN_NOW_BOOKED"] = "1" if booked else "0"
        try:
            return float(cd.margin_now_of_step(step))
        finally:
            if old is None:
                os.environ.pop("MOSAIC_MARGIN_NOW_BOOKED", None)
            else:
                os.environ["MOSAIC_MARGIN_NOW_BOOKED"] = old

    booked_in_training = os.environ.get("MOSAIC_MARGIN_NOW_BOOKED") == "1"
    recipe_classes = load_selfplay_recipe_classes(ROOT / "models")

    list_path = ROOT / args.file_list
    if not list_path.exists():
        raise SystemExit(f"ABBRUCH: Dateiliste {args.file_list} fehlt (wird von tools/build_window_entity_g2.py gebaut).")
    files = read_file_list(list_path)
    window_name = list_path.stem
    data_dir = ROOT / args.data_dir

    def load_fn(b):
        return load_records(str(data_dir / b))

    print(f"Fenster {args.file_list}: {len(files)} Dateien; Stichprobe {args.n_games} Partien, "
          f"je Datei hoechstens {args.games_per_file}, Seed {args.seed}", flush=True)
    print(f"Trainings-Env: {train_env}; ignore_ptv={ignore_ptv}, Buchung im Training={booked_in_training}, "
          f"Schaerfung={POLICY_TARGET_SHARPEN_EXPONENT}", flush=True)

    def sample_progress(n, b):
        print(f"  Stichprobe {n}/{args.n_games} (zuletzt {b})", flush=True)

    sample = sample_games(files, args.n_games, args.games_per_file, args.seed, load_fn, sample_progress)

    dev = Deviations(args.max_listed_per_check)
    c = Counter()                                   # Zaehler fuer Kennzahlen
    per_class = defaultdict(Counter)                # Z3 je Klasse
    entropy = defaultdict(list)                     # (klasse, knotenart, runde, menge) -> [H]
    settle_by_round = defaultdict(Counter)
    plate_points = defaultdict(list)
    sample_meta = []

    for gi, (b, gid, recs, contiguous) in enumerate(sample, 1):
        cls = class_of(b)
        version, rinfo = match_recipe_class(cls, recipe_classes)
        value_only = bool(rinfo and rinfo["value_only"])
        n_dev_before = sum(dev.counts.values())
        c["games"] += 1
        c["records"] += len(recs)
        if not contiguous:
            dev.add("Z0.game_contiguous", "game_id", b, gid, None, "zusammenhaengend", "verstreut")

        # ---- Z1: Partie-Konstanten -------------------------------------------------------------------
        stamps = {(json.dumps(r.get("scores")), r.get("winner"), r.get("completed", True)) for r in recs}
        if len(stamps) != 1:
            dev.add("Z1.stamp_constant", "scores/winner/completed", b, gid, None, "gleich in allen Records",
                    sorted(map(str, stamps)))
        r0 = recs[-1]
        completed = r0.get("completed", True) is not False
        if not completed:
            c["games_incomplete"] += 1
            dev.add("Z1.completed", "completed", b, gid, len(recs) - 1, True, False, r0,
                    note=r0.get("abort_reason"))
        rec_scores, rec_winner = r0.get("scores"), r0.get("winner")
        if rec_scores is not None and rec_winner is not None and rec_scores[0] != rec_scores[1]:
            if int(rec_winner) != (0 if rec_scores[0] > rec_scores[1] else 1):
                dev.add("Z1.winner_vs_scores", "winner", b, gid, None,
                        0 if rec_scores[0] > rec_scores[1] else 1, rec_winner)

        # ---- Rundenabrechnungen ueber die Engine (Z1 Endwertung, Z2 Abrechnung) ----------------------
        last_tiling_idx: dict = {}
        for i, r in enumerate(recs):
            st = r.get("state") or {}
            if st.get("phase") == "tiling":
                last_tiling_idx[int(st.get("round") or 0)] = i
        end_info = None
        for rnd, i in sorted(last_tiling_idx.items()):
            r = recs[i]
            act = (r.get("policy") or [{}])[0].get("action") or {}
            if act.get("type") != "end_tiling":
                dev.add("Z2.settlement_record", "policy.action.type", b, gid, i, "end_tiling", act.get("type"), r)
                continue
            c["settle_attempts"] += 1
            try:
                d = pending_settlement_deductions(r["state"])
                eng = engine_settle(mr, r["state"])
            except Exception as e:  # noqa: BLE001  (jede Rekonstruktions-Panne wird gezaehlt, nicht versteckt)
                c["settle_failed"] += 1
                dev.add("Z2.settlement_reconstruct", "engine", b, gid, i, "rekonstruierbar", f"{type(e).__name__}: {e}", r)
                continue
            settle_by_round[rnd]["n"] += 1
            for pi in (0, 1):
                c["settle_player_checks"] += 1
                want = settled_score(eng["before"][pi], d[pi])
                if eng["after"][pi] != want:
                    dev.add("Z2.settlement_engine", f"players[{pi}].score nach Abrechnung", b, gid, i, want,
                            eng["after"][pi], r, note=f"vorher {eng['before'][pi]}, gebucht {d[pi]}")
                if d[pi] != 0:
                    settle_by_round[rnd]["nonzero"] += 1
                if eng["before"][pi] + d[pi] < 0:
                    settle_by_round[rnd]["clamped"] += 1
                if int(r["state"]["players"][pi]["score"]) != eng["before"][pi]:
                    dev.add("Z2.score_roundtrip", f"players[{pi}].score", b, gid, i,
                            int(r["state"]["players"][pi]["score"]), eng["before"][pi], r)
            if rnd == 5:
                end_info = eng.get("end")
                if end_info is None:
                    dev.add("Z1.engine_end", "phase", b, gid, i, "end", eng["phase_after"], r)
        if completed and 5 not in last_tiling_idx:
            dev.add("Z1.engine_end", "Tiling-Record Runde 5", b, gid, None, "vorhanden", "fehlt")

        # Z1 gegen die Engine-Endwertung
        eng_winner = None
        if end_info is not None:
            c["games_engine_end"] += 1
            es = end_info["scores"]
            eng_winner = engine_winner(es, end_info["first_player_next_round"])
            for pi, pts in (end_info.get("plates") or {}).items():
                for pid, sc in pts.items():
                    plate_points[(cls, str(pid))].append(sc)
            if rec_scores is not None and list(rec_scores) != list(es):
                dev.add("Z1.scores_engine", "scores", b, gid, len(recs) - 1, es, rec_scores, r0)
            if rec_winner is not None and int(rec_winner) != eng_winner:
                dev.add("Z1.winner_engine", "winner", b, gid, len(recs) - 1, eng_winner, rec_winner, r0,
                        note="Gleichstand" if es[0] == es[1] else None)
            if es[0] == es[1]:
                c["games_tie"] += 1

        # ---- je Record ---------------------------------------------------------------------------------
        tiling_d = defaultdict(set)
        for i, step in enumerate(recs):
            st = step.get("state") or {}
            rnd = int(st.get("round") or 0)
            phase = st.get("phase")
            p = int(step["player"])

            # Z1: M* und wdl_outcome des Laders gegen Engine-Endwertung
            got_m = float(cd.effective_margin_of_step(step))
            got_wdl = loader_wdl_outcome(step)
            c["z1_records"] += 1
            if end_info is not None and completed:
                c["z1_records_engine"] += 1
                want_m = expected_m_star(end_info["scores"], eng_winner, p)
                if not finite_equal(got_m, want_m):
                    dev.add("Z1.m_star", "margin_eff_final", b, gid, i, want_m, got_m, step)
                want_wdl = 1.0 if eng_winner == p else 0.0
                if got_wdl != want_wdl:
                    dev.add("Z1.wdl_outcome", "wdl_outcome", b, gid, i, want_wdl, got_wdl, step)
                if (got_m > 0) != (got_wdl == 1.0):
                    dev.add("Z1.sign_m_star_vs_wdl", "margin_eff_final/wdl_outcome", b, gid, i,
                            "Vorzeichen M* = Sieg", [got_m, got_wdl], step)
            elif not completed:
                if not math.isnan(got_m) or got_wdl != -1.0:
                    dev.add("Z1.incomplete_masked", "margin_eff_final/wdl_outcome", b, gid, i, ["nan", -1.0],
                            [got_m, got_wdl], step)
            if cd.dice_phase_value_weight(step) == 0.0:
                per_class[cls]["value_weight_zero"] += 1

            # Z2: Ego, m_now ungebucht/gebucht, Gegenroute, Phasenregel
            if p != int(st.get("current_player", -1)):
                dev.add("Z2.ego_invariant", "player vs state.current_player", b, gid, i, st.get("current_player"), p, step)
            d = pending_settlement_deductions(st)
            vals = margin_booked_values(st)
            cp = int(st.get("current_player", 0))
            if [round(vals[0] * 100), round(vals[1] * 100)] != [d[cp], d[1 - cp]]:
                dev.add("Z2.booked_routes", "margin_booked_values*100 vs Abzug", b, gid, i,
                        [d[cp], d[1 - cp]], [vals[0] * 100, vals[1] * 100], step)
            if phase not in ("drafting", "tiling") and (d[0] or d[1]):
                dev.add("Z2.phase_rule", "Abzug ausserhalb Drafting/Tiling", b, gid, i, [0, 0], d, step)
            if phase == "tiling":
                tiling_d[rnd].add(tuple(d))
            players = st["players"]
            want_unb = float(players[p]["score"]) - float(players[1 - p]["score"])
            want_b = want_unb + float(d[p]) - float(d[1 - p])
            got_unb, got_b = m_now_with(step, False), m_now_with(step, True)
            c["z2_records"] += 1
            if d[0] or d[1]:
                c["z2_records_booking_nonzero"] += 1
            if got_unb != want_unb:
                dev.add("Z2.m_now_unbooked", "margin_now (ohne Buchung)", b, gid, i, want_unb, got_unb, step)
            if got_b != want_b:
                dev.add("Z2.m_now_booked", "margin_now (mit Buchung)", b, gid, i, want_b, got_b, step)

            # Z3: Policy-Ziel
            entries = step.get("policy") or []
            pol_w = loader_policy_weight(step, ignore_ptv, asym)
            kind = node_kind_of(step)
            pc = per_class[cls]
            pc["records"] += 1
            n_valid = len(step.get("valid_actions") or [])
            is_drafting_rec = phase == "drafting" and kind not in ("start", "tiling")
            if is_drafting_rec:
                pc["drafting"] += 1
                if n_valid >= 2:
                    pc["drafting_multi"] += 1
            ptv = step.get("policy_target_valid")
            if ptv is False:
                pc["ptv_false"] += 1
                if is_drafting_rec:
                    pc["ptv_false_drafting"] += 1
            if pol_w > 0:
                pc["pol_w_pos"] += 1
                if is_drafting_rec and n_valid >= 2:
                    pc["pol_w_pos_drafting_multi"] += 1
            # Erwartung aus dem Rezept
            if rinfo is not None and is_drafting_rec and not step.get("fallback_random_action"):
                if value_only:
                    # pcr_decide_full mit p = 0 (self_play.rs:9811-9812): Mehrfach-Zug -> False.
                    if n_valid >= 2 and ptv is not False:
                        dev.add("Z3.ptv_vs_recipe", "policy_target_valid", b, gid, i, False, ptv, step,
                                note=f"value_only ({rinfo['rezept']}:{rinfo['klasse']}), valid_actions {n_valid}")
                    if n_valid >= 2 and pol_w > 0:
                        dev.add("Z3.pol_w_value_only", "pol_w (Lader)", b, gid, i, 0.0, pol_w, step,
                                note=f"ignore_ptv={ignore_ptv}; Erwartung {SOURCES['expectation_value_only_masked']}")
                elif ptv is False and not (step.get("start_slot_randomized") or step.get("start_tile_randomized")):
                    dev.add("Z3.ptv_vs_recipe", "policy_target_valid", b, gid, i, "nicht False (Policy-Klasse)",
                            ptv, step, note=f"{rinfo['rezept']}:{rinfo['klasse']}")
            if not entries:
                if pol_w > 0:
                    dev.add("Z3.policy_empty", "policy", b, gid, i, "nicht leer", [], step)
                continue
            if any((not isinstance(pe.get("prob"), (int, float))) or not math.isfinite(float(pe["prob"]))
                   or float(pe["prob"]) < 0 for pe in entries):
                dev.add("Z3.policy_prob_invalid", "policy.prob", b, gid, i, "endlich, >= 0",
                        [pe.get("prob") for pe in entries], step)
                continue
            t, raw = policy_target(entries, action_to_id, NUM_ACTIONS, POLICY_TARGET_SHARPEN_EXPONENT)
            t_raw, _ = policy_target(entries, action_to_id, NUM_ACTIONS, 1.0)
            c["z3_records"] += 1
            if pol_w > 0:
                c["z3_records_trained"] += 1
            if abs(raw - 1.0) > POLICY_SUM_TOL:
                dev.add("Z3.policy_raw_sum", "sum(policy.prob)", b, gid, i, 1.0, raw, step)
            ts = float(t.sum())
            if pol_w > 0 and abs(ts - 1.0) > POLICY_SUM_TOL:
                dev.add("Z3.policy_target_sum", "Ladersumme", b, gid, i, 1.0, ts, step)
            valid = step.get("valid_actions")
            if valid is None:
                valid = st.get("valid_moves", [])   # Rueckfall wie der Lader (corpus_dataset.py:1963)
            legal = {action_to_id(a) for a in valid}
            if step.get("dice_place_ids") is not None:
                legal = {int(x) for x in step["dice_place_ids"]}
            im = illegal_mass(t_raw, legal)
            if im > ILLEGAL_MASS_TOL:
                dev.add("Z3.policy_illegal_mass", "Masse ausserhalb valid_actions", b, gid, i, 0.0, im, step,
                        note="der Lader nimmt Policy-IDs in die Maske auf (corpus_dataset.py:1966-1972)")
            valid_keys = {json.dumps(a, sort_keys=True) for a in valid}
            missing = [pe["action"] for pe in entries if json.dumps(pe["action"], sort_keys=True) not in valid_keys]
            if missing and step.get("dice_place_ids") is None:
                dev.add("Z3.policy_action_not_in_valid", "policy.action", b, gid, i, "in valid_actions",
                        missing[:5], step, note=f"{len(missing)} Eintraege")
            # Steinzuege gegen die Engine
            if not args.no_engine_stone_check and phase == "drafting" and any(
                    (a or {}).get("type") == "stone" for a in valid):
                c["z3_stone_checked"] += 1
                eng_ids = {action_to_id(o["action"]) for o in json.loads(mr.stone_move_outcomes_from_json(json.dumps(st)))}
                rec_ids = {action_to_id(a) for a in valid if a.get("type") == "stone"}
                if eng_ids != rec_ids:
                    dev.add("Z3.stone_legal_engine", "valid_actions (Stein-IDs)", b, gid, i,
                            sorted(eng_ids), sorted(rec_ids), step,
                            note=f"nur Engine {sorted(eng_ids - rec_ids)}, nur Record {sorted(rec_ids - eng_ids)}")
                stone_ids = {action_to_id(pe["action"]) for pe in entries if pe["action"].get("type") == "stone"}
                bad = stone_ids - eng_ids
                if bad:
                    dev.add("Z3.policy_illegal_engine", "Stein-Masse auf Engine-illegalen IDs", b, gid, i, 0.0,
                            float(sum(t_raw[j] for j in bad)), step, note=f"IDs {sorted(bad)}")
            h, h_raw = entropy_nats(t), entropy_nats(t_raw)
            entropy[(cls, kind, rnd, "alle")].append((h, h_raw))
            if pol_w > 0:
                entropy[(cls, kind, rnd, "pol_w>0")].append((h, h_raw))

        for rnd, ds in tiling_d.items():
            if len(ds) > 1:
                dev.add("Z2.tiling_constant", "Abzug im Tiling", b, gid, None, "konstant je Runde",
                        sorted(ds), note=f"Runde {rnd}")

        sample_meta.append({"datei": b, "partie": gid, "klasse": cls, "rezept_version": version,
                            "value_only": value_only, "records": len(recs)})
        print(f"[{gi}/{len(sample)}] {b} Partie {gid}: {len(recs)} Records, "
              f"Abweichungen +{sum(dev.counts.values()) - n_dev_before} (gesamt {sum(dev.counts.values())}), "
              f"{time.time() - t_wall:.0f}s", flush=True)

    # ---- optional: Cache --------------------------------------------------------------------------------
    cache_report = None
    if args.cache_file:
        cache_report = compare_cache(args, sample, data_dir, load_fn, dev, np, cd, action_to_id, NUM_ACTIONS,
                                     POLICY_TARGET_SHARPEN_EXPONENT, ignore_ptv, asym, m_now_with,
                                     booked_in_training)

    # ---- Kennzahlen -------------------------------------------------------------------------------------
    rec_base = f"Records der Stichprobe ({c['games']} Partien)"
    ent_out = []
    for (cls, kind, rnd, subset), vals in sorted(entropy.items(), key=lambda kv: tuple(map(str, kv[0]))):
        hs = sorted(v[0] for v in vals)
        hr = sorted(v[1] for v in vals)
        ent_out.append({"klasse": cls, "knotenart": kind, "runde": rnd, "menge": subset, "n": len(vals),
                        "einheit": "nats je Record (Lader-Ziel nach Schaerfung bzw. roh)",
                        "mittel": round(sum(hs) / len(hs), 4), "median": round(hs[len(hs) // 2], 4),
                        "anteil_null": share(sum(1 for x in hs if x == 0.0), len(hs)),
                        "mittel_roh": round(sum(hr) / len(hr), 4)})
    class_out = {}
    for cls, pc in sorted(per_class.items()):
        version, rinfo = match_recipe_class(cls, recipe_classes)
        class_out[cls] = {
            "rezept": rinfo, "rezept_version": version,
            "records": pc["records"], "drafting": pc["drafting"], "drafting_mehrfach": pc["drafting_multi"],
            "ptv_false": metric(share(pc["ptv_false_drafting"], pc["drafting"]), pc["drafting"],
                                f"Drafting-Records der Klasse {cls} (ohne Start/Tiling)", "Anteil policy_target_valid False"),
            "pol_w_pos_drafting_mehrfach": metric(share(pc["pol_w_pos_drafting_multi"], pc["drafting_multi"]),
                                                  pc["drafting_multi"],
                                                  f"Drafting-Records mit >= 2 valid_actions, Klasse {cls}",
                                                  "Anteil pol_w > 0 unter der Trainings-Umgebung"),
            "wertgewicht_null": metric(share(pc["value_weight_zero"], pc["records"]), pc["records"],
                                       f"alle Records der Klasse {cls}", "Anteil dice_phase_value_weight 0"),
        }
    plates_out = {f"{k[0]}|Platte {k[1]}": metric(round(sum(v) / len(v), 3), len(v),
                                                  f"Spieler-Endwertungen der Klasse {k[0]} (Engine-Rekonstruktion)",
                                                  "Punkte je Spieler und Partie")
                  for k, v in sorted(plate_points.items())}

    wall = time.time() - t_wall
    stem = window_name
    out_path = Path(args.out) if args.out else ROOT / "evaluations" / "artifacts" / f"target_audit_{stem}.json"
    result = {
        "auftrag": "Netz-Audit Pruefung (3) Zielpruefungen Z1-Z3, PREREG_entity_search_generations.md "
                   "Abschnitt Pruefkanaele (3) mit Absatz 'Grundmenge geaendert'",
        "aufruf": sys.argv,
        "fenster": {"file_list": args.file_list, "dateien": len(files), "fenstername": stem},
        "stichprobe": {"seed": args.seed, "n_partien": c["games"], "je_datei_hoechstens": args.games_per_file,
                       "n_records": c["records"],
                       "grundmenge": "Partien aus der Dateiliste; Dateien seed-gemischt ohne Zuruecklegen, je Datei "
                                     "hoechstens --games-per-file Partien seed-gezogen aus den game_id",
                       "partien": sample_meta},
        "umgebung": {"train_recipe": None if args.no_train_env else args.train_recipe, "env": train_env,
                     "ignore_policy_target_valid": ignore_ptv, "buchung_im_training": booked_in_training,
                     "aggr_own_q_eps": aggr_eps, "mask_dice_trigger": mask_dice_trigger,
                     "policy_target_sharpen": POLICY_TARGET_SHARPEN_EXPONENT, "num_actions": NUM_ACTIONS},
        "toleranzen": {"policy_summe": POLICY_SUM_TOL, "illegale_masse": ILLEGAL_MASS_TOL,
                       "cache_policy_abs": CACHE_POLICY_TOL},
        "z1": {
            "partien_mit_engine_endwertung": metric(c["games_engine_end"], c["games"], "Partien der Stichprobe", "Partien"),
            "partien_unvollstaendig": metric(c["games_incomplete"], c["games"], "Partien der Stichprobe", "Partien"),
            "partien_gleichstand": metric(c["games_tie"], c["games_engine_end"],
                                          "Partien mit Engine-Endwertung", "Partien mit geklemmtem Gleichstand"),
            "records_gegen_engine": metric(c["z1_records_engine"], c["z1_records"], rec_base, "Records"),
            "punkte_je_wertungsplatte": plates_out,
        },
        "z2": {
            "records": metric(c["z2_records"], c["z2_records"], rec_base, "Records"),
            "records_buchung_ungleich_0": metric(c["z2_records_booking_nonzero"], c["z2_records"], rec_base,
                                                 "Records mit Abzug != 0 bei mindestens einem Spieler"),
            "abrechnungen_geprueft": metric(c["settle_player_checks"], c["settle_player_checks"],
                                            "letzte Tiling-Records je Runde x 2 Spieler", "Spieler-Abrechnungen"),
            "abrechnungen_nicht_rekonstruierbar": metric(c["settle_failed"], c["settle_attempts"],
                                                         "letzte Tiling-Records je Runde mit Aktion end_tiling",
                                                         "Records"),
            "abrechnungen_je_runde": {str(k): dict(v) for k, v in sorted(settle_by_round.items())},
        },
        "z3": {
            "records_mit_policy": metric(c["z3_records"], c["records"], rec_base, "Records"),
            "records_trainiert": metric(c["z3_records_trained"], c["z3_records"], "Records mit Policy",
                                        "Records mit pol_w > 0 (Trainings-Umgebung)"),
            "steinzuege_gegen_engine": metric(c["z3_stone_checked"], c["z3_records"], "Records mit Policy",
                                              "Drafting-Records mit Steinzug in valid_actions"),
            "je_klasse": class_out,
            "entropie": ent_out,
        },
        "cache": cache_report,
        "abweichungen_je_pruefung": dict(sorted(dev.counts.items())),
        "abweichungen_gekappt": dev.capped(),
        "abweichungen": dev.items,
        "quellen": SOURCES,
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - t_cpu, 1), "threads": 1,
                     "s_je_partie": round(wall / c["games"], 3) if c["games"] else None,
                     "hinweis": "sequentiell; Laden der Stichproben-Dateien eingerechnet"},
    }
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(result, indent=1, ensure_ascii=False, default=str), encoding="utf-8")
    total = sum(dev.counts.values())
    print(f"Fertig: {c['games']} Partien, {c['records']} Records, {total} Abweichungen "
          f"({dict(sorted(dev.counts.items()))}); Artefakt {out_path.relative_to(ROOT)}", flush=True)
    return 0


def compare_cache(args, sample, data_dir, load_fn, dev, np, cd, action_to_id, num_actions, sharpen,
                  ignore_ptv, asym, m_now_with, booked_in_training) -> dict:
    """Vergleicht die Stichproben-Records mit den Zeilen eines gebauten Caches. Zeilenfolge: die Dateien von
    `--cache-order-list` hintereinander, je Datei alle Records in Dateireihenfolge (corpus_dataset.py:1597-1640,
    ein Record = eine Zeile). Der Versatz einer Datei braucht die Record-Zahl aller Dateien davor; die werden
    dafuer geladen (teuer, nur mit --cache-file). In den C.*-Abweichungen ist "zug" der Record-Index in der
    DATEI, nicht in der Partie."""
    import h5py
    order = read_file_list(ROOT / args.cache_order_list)
    pos = {b: i for i, b in enumerate(order)}
    wanted = {b for b, *_ in sample if b in pos}
    rep = {"cache_file": args.cache_file, "order_list": args.cache_order_list,
           "stichproben_dateien_im_cache": len(wanted), "zeilen_verglichen": 0}
    if not wanted:
        rep["hinweis"] = "keine Stichproben-Datei in der Cache-Dateiliste"
        return rep
    last = max(pos[b] for b in wanted)
    offsets, off = {}, 0
    for i, b in enumerate(order[: last + 1]):
        offsets[b] = off
        off += len(load_fn(b))
        if (i + 1) % 100 == 0:
            print(f"  Cache-Versatz: {i + 1}/{last + 1} Dateien gezaehlt", flush=True)
    with h5py.File(args.cache_file, "r") as hf:
        attrs = {k: (v.decode() if isinstance(v, bytes) else v) for k, v in hf.attrs.items()
                 if k in ("mosaic_files_n", "mosaic_files_first", "mosaic_files_last")}
        rep["cache_attrs"] = {k: (int(v) if k == "mosaic_files_n" else str(v)) for k, v in attrs.items()}
        if attrs.get("mosaic_files_n") is not None and int(attrs["mosaic_files_n"]) != len(order):
            dev.add("C.cache_order", "mosaic_files_n", args.cache_file, None, None, len(order),
                    int(attrs["mosaic_files_n"]))
        n_rows = hf["policy_weights"].shape[0]
        for b, gid, recs, _ in sample:
            if b not in wanted:
                continue
            all_recs = load_fn(b)
            base = offsets[b]
            if base + len(all_recs) > n_rows:
                dev.add("C.cache_rows", "Zeilenzahl", b, gid, None, f">= {base + len(all_recs)}", n_rows)
                continue
            sl = slice(base, base + len(all_recs))
            polw = hf["policy_weights"][sl]
            wdl = hf["wdl_outcome"][sl].reshape(-1)
            pol = hf["policies"][sl] if "policies" in hf else None
            mef = hf["margin_eff_final"][sl] if "margin_eff_final" in hf else None
            mnow = hf["margin_now"][sl] if "margin_now" in hf else None
            for j, step in enumerate(all_recs):
                if step.get("game_id") != gid:
                    continue
                rep["zeilen_verglichen"] += 1
                w = loader_policy_weight(step, ignore_ptv, asym)
                if float(polw[j]) != w:
                    dev.add("C.policy_weights", "policy_weights", b, gid, j, w, float(polw[j]), step)
                if float(wdl[j]) != loader_wdl_outcome(step):
                    dev.add("C.wdl_outcome", "wdl_outcome", b, gid, j, loader_wdl_outcome(step), float(wdl[j]), step)
                if mef is not None and not finite_equal(float(mef[j]), float(cd.effective_margin_of_step(step))):
                    dev.add("C.margin_eff_final", "margin_eff_final", b, gid, j,
                            float(cd.effective_margin_of_step(step)), float(mef[j]), step)
                if mnow is not None:
                    want = m_now_with(step, booked_in_training)
                    if float(mnow[j]) != want:
                        dev.add("C.margin_now", "margin_now", b, gid, j, want, float(mnow[j]), step)
                if pol is not None and step.get("policy"):
                    t, _ = policy_target(step["policy"], action_to_id, num_actions, sharpen)
                    diff = float(np.abs(pol[j].astype(np.float32) - t).max())
                    if diff > CACHE_POLICY_TOL:
                        dev.add("C.policies", "policies (max abs)", b, gid, j, 0.0, diff, step)
    return rep


if __name__ == "__main__":
    sys.exit(main())
