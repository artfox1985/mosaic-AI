# -*- coding: utf-8 -*-
"""tools/probes/value_tower_move_divergence.py -- K8a Zugabweichung zweier Wert-Tuerme.

Vorregistriert: `evaluations/PREREG_entity_value_metric_validation.md` par.6 (K8a). Auf einer
festen Stichprobe von Drafting-Stellungen aus den Tessa-Val-Partien sucht die Suche einmal mit
Netz A und einmal mit Netz B, gleiches Sim-Budget, gleicher Seed je Stellung. Kennzahl: Anteil
der Stellungen mit verschiedenem gewaehltem Zug, je Runde und gesamt (Grundmenge Stellungen,
Einheit Anteil), Standardfehler mit Partie als Block. Rauschboden: Netz A gegen Netz A mit zwei
verschiedenen Such-Seeds.

ZWEI SUCHWEGE (Begruendung im Artefakt-Feld `spec_uebertragung`):

  1. ENTSCHEID (Kennzahl K8a): `mosaic_rust.FrozenWorkerEngine(modell, spec).choose(...)`
     (engine/src/referee.rs:294-323). Das ist `self_play::net_arena_choose_action` mit der
     Spec ueber den Rust-Spec-Leser (`resolve_search_config`, lib.rs:316) und mit Bauer-Vorzug
     (`vorzug: true`, referee.rs:262), also dieselbe Funktion, die der Arena-Agent je Entscheid
     ruft (self_play.rs:6445-6505, Arena-Agenten mit `vorzug: true` self_play.rs:9078-9080).
     Sie verlangt den exakten Zustand; der einfache Val-Record wird mit
     `state_json_to_exact_json(state, recon_seed)` (lib.rs:2447) EINMAL determinisiert, A, B und
     die Kontrolle sehen dieselbe Welt. Die Kontrolle aendert nur den SUCH-Seed.
  2. WURZELWERT (Nebengroesse): `mosaic_rust.net_search_states_json_batch` (lib.rs:1428) liefert
     `root_value`, sucht aber mit `SearchConfig::from_env()` (net_mcts.rs:10249-10262). Die Spec
     wird dafuer ueber `spec_env.apply_spec_env` in die Umgebung gesetzt; die Felder ohne
     Env-Knopf (spec_env.py:118-156) sind NICHT uebertragbar. `node_kind_net_sims` wird
     nachgebildet, indem jede Stellung mit den Sims ihrer Knotenart gesucht wird (Python-Spiegel
     von net_mcts.rs:8997 aus `net_search_divergence.node_kind_from_valid_actions`);
     `stack_chance` und der Bauer-Vorzug fehlen auf diesem Weg. Der Stapel-Einstieg mischt die
     verdeckten Bestaende aus dem Seed selbst (lib.rs:1458); die Kontrolle mit zweitem Seed
     aendert hier Welt UND Suche.

Die beiden Wege laufen in GETRENNTEN Prozess-Pools: der Entscheid-Pool bekommt KEINE
Spec-Umgebung (wie die Arena, deren Kette nur `MOSAIC_ENTITY_NATIVE` setzt), der
Wurzelwert-Pool die Spec-Umgebung. Die Umgebung wird im Initialisierer jedes Arbeitsprozesses
VOR dem ersten Import von `mosaic_rust` gesetzt (die Getter sind zum Teil OnceLock).

STICHPROBE: Records mit `state.phase == "drafting"`, mehr als einer legalen Aktion
(`valid_actions`; die Arena sucht bei einer Aktion nicht, self_play.rs:6479) und NICHT in der
Rotationsstufe der Kuppelwahl (der einfache Zustand traegt `pending_dome_choice` nicht, die
Engine saehe dort die Kuppelwahl von vorn; Befund am Record: `valid_actions` nur
`choose_dome_rotation`, `state.valid_moves` die Hauptstufe). Je Runde 1-5 gleich viele,
hoechstens `--max-per-game-round` je Partie und Runde (Partie ueber `game_id`), deterministisch
aus `--sample-seed`.

Aufruf (Lauf W1 Seed 1):
  python -u tools/probes/value_tower_move_divergence.py \
      --model-a models/alphazero_g2-b35s1_p2row_ep1_leafeu.onnx \
      --model-b models/alphazero_g2-b35s1_p2row_ep8_leafeu.onnx \
      --spec models/g2-b28s1.spec.json --per-round 100 \
      --out evaluations/artifacts/value_move_divergence_w1_s1.json --nebenlast "..."
"""
from __future__ import annotations

import argparse
import hashlib
import json
import math
import multiprocessing as mp
import os
import random
import sys
import time
from collections import defaultdict
from datetime import datetime
from pathlib import Path

_ROOT = Path(__file__).resolve().parent.parent.parent
for _p in (_ROOT, _ROOT / "tools", _ROOT / "tools" / "probes"):
    if str(_p) not in sys.path:
        sys.path.insert(0, str(_p))

from net_search_divergence import node_kind_from_valid_actions  # noqa: E402

PREREG = "PREREG_entity_value_metric_validation.md par.6 (K8a Zugabweichung)"
ROUNDS = (1, 2, 3, 4, 5)
WINDOW_DEFAULT = "data/window_entity_g1_k12_val.txt"
SEED_DEFAULT = 20261206
SAMPLE_SEED_DEFAULT = 20261206
# Knotenart -> Feld in `node_kind_net_sims`; Runde 5 nimmt `r5_net_sims` bzw. die Basis.
EXCLUDED_KINDS = ("rotation",)


# ---------------------------------------------------------------------------
# Reine Bausteine (ohne Engine, Unit-Tests in tools/tests/test_value_tower_move_divergence.py)
# ---------------------------------------------------------------------------

def is_candidate(rec: dict) -> tuple[bool, str]:
    """Ob ein Record in die Stichprobe darf; zweiter Wert ist der Ausschlussgrund."""
    st = rec.get("state") or {}
    if st.get("phase") != "drafting":
        return False, "keine_drafting_phase"
    if st.get("round") not in ROUNDS:
        return False, "runde_unbekannt"
    # Startplatzierung (g3-Records mit start_by_search tragen sie): der Worker entscheidet sie nicht
    # (referee.rs `choose_drafting_action_json` verlangt start_tile_pending = false).
    if any(p.get("start_placed") is False for p in st.get("players") or []):
        return False, "startplatzierung"
    va = rec.get("valid_actions") or []
    if len(va) <= 1:
        return False, "hoechstens_eine_legale_aktion"
    if node_kind_from_valid_actions(va) in EXCLUDED_KINDS:
        return False, "rotationsstufe"
    if not rec.get("game_id"):
        return False, "ohne_game_id"
    return True, ""


def draw_sample(candidates: list[dict], per_round: int, max_per_game_round: int,
                sample_seed: int) -> list[dict]:
    """Deterministische Stichprobe. `candidates`: dicts mit mindestens `file`, `idx`,
    `game_id`, `round`. Je Runde: Partien sortiert, mit `random.Random(seed, Runde)` gemischt,
    je Partie hoechstens `max_per_game_round` Stellungen (zufaellig aus ihren Kandidaten),
    bis `per_round` erreicht ist. Reicht der Bestand nicht, wird gemeldet (ValueError)."""
    by_round_game: dict[int, dict[str, list[dict]]] = defaultdict(lambda: defaultdict(list))
    for c in candidates:
        by_round_game[c["round"]][c["game_id"]].append(c)
    out = []
    for rnd in ROUNDS:
        games = by_round_game.get(rnd, {})
        rng = random.Random(f"{sample_seed}:{rnd}")
        order = sorted(games)
        rng.shuffle(order)
        picked = []
        for gid in order:
            if len(picked) >= per_round:
                break
            pool = sorted(games[gid], key=lambda c: (c["file"], c["idx"]))
            take = min(max_per_game_round, per_round - len(picked), len(pool))
            picked.extend(rng.sample(pool, take))
        if len(picked) < per_round:
            raise ValueError(f"Runde {rnd}: nur {len(picked)} Stellungen verfuegbar, verlangt {per_round}")
        out.extend(sorted(picked, key=lambda c: (c["file"], c["idx"])))
    return out


def derive_seed(base: int, key: str, purpose: str) -> int:
    """u64-Seed aus Basis, Stellungs-Schluessel und Zweck (stabil ueber Laeufe/Prozesse)."""
    h = hashlib.sha256(f"{base}|{key}|{purpose}".encode("utf-8")).digest()
    return int.from_bytes(h[:8], "little")


def canonical_action(action) -> str:
    return json.dumps(action, sort_keys=True, ensure_ascii=False)


def action_without_moon_order(action):
    if isinstance(action, dict):
        return {k: v for k, v in action.items() if k != "moon_order"}
    return action


def compare_actions(a, b) -> dict:
    """`differ`: volle Aktion verschieden; `moon_order_only`: nur die Mondstein-Reihenfolge."""
    differ = canonical_action(a) != canonical_action(b)
    base_differ = canonical_action(action_without_moon_order(a)) != canonical_action(action_without_moon_order(b))
    return {"differ": differ, "moon_order_only": differ and not base_differ}


def block_fraction(flags: list[bool], blocks: list[str]) -> dict:
    """Anteil mit Standardfehler, Block = Partie (Verhaeltnis-Schaetzer, Cluster-Formel
    SE = sqrt(G/(G-1) * sum_g (k_g - p n_g)^2) / N)."""
    n = len(flags)
    if n == 0:
        return {"n": 0, "n_bloecke": 0, "k": 0, "anteil": None, "se": None}
    k_g: dict[str, int] = defaultdict(int)
    n_g: dict[str, int] = defaultdict(int)
    for f, b in zip(flags, blocks):
        k_g[b] += int(bool(f))
        n_g[b] += 1
    k = sum(k_g.values())
    p = k / n
    g = len(n_g)
    if g < 2:
        se = None
    else:
        ss = sum((k_g[b] - p * n_g[b]) ** 2 for b in n_g)
        se = math.sqrt(g / (g - 1) * ss) / n
    return {"n": n, "n_bloecke": g, "k": k, "anteil": p, "se": se}


def block_mean(values: list[float], blocks: list[str]) -> dict:
    """Mittelwert mit Block-SE (Partie), gleiche Cluster-Formel wie `block_fraction`."""
    pairs = [(v, b) for v, b in zip(values, blocks) if v is not None]
    n = len(pairs)
    if n == 0:
        return {"n": 0, "n_bloecke": 0, "mittel": None, "se": None}
    s_g: dict[str, float] = defaultdict(float)
    n_g: dict[str, int] = defaultdict(int)
    for v, b in pairs:
        s_g[b] += v
        n_g[b] += 1
    m = sum(s_g.values()) / n
    g = len(n_g)
    se = None
    if g >= 2:
        ss = sum((s_g[b] - m * n_g[b]) ** 2 for b in n_g)
        se = math.sqrt(g / (g - 1) * ss) / n
    return {"n": n, "n_bloecke": g, "mittel": m, "se": se}


def summarize(rows: list[dict]) -> dict:
    """Kennzahlen je Runde und gesamt aus den Stellungs-Zeilen."""
    out = {}
    groups = {f"R{r}": [x for x in rows if x["round"] == r] for r in ROUNDS}
    groups["gesamt"] = rows
    for key, rs in groups.items():
        blocks = [x["game_id"] for x in rs]
        cell = {
            "n_stellungen": len(rs),
            "n_partien": len(set(blocks)),
            "k8a_a_gegen_b": block_fraction([x["decision"]["ab"]["differ"] for x in rs], blocks),
            "k8a_a_gegen_b_nur_mondreihenfolge": sum(x["decision"]["ab"]["moon_order_only"] for x in rs),
            "rauschboden_a_gegen_a": block_fraction([x["decision"]["aa"]["differ"] for x in rs], blocks),
            "rauschboden_nur_mondreihenfolge": sum(x["decision"]["aa"]["moon_order_only"] for x in rs),
        }
        with_rv = [x for x in rs if x.get("batch")]
        if with_rv:
            b2 = [x["game_id"] for x in with_rv]
            cell["root_value_abs_diff_a_gegen_b"] = block_mean(
                [abs(x["batch"]["rv_a"] - x["batch"]["rv_b"])
                 if x["batch"]["rv_a"] is not None and x["batch"]["rv_b"] is not None else None
                 for x in with_rv], b2)
            cell["root_value_abs_diff_a_gegen_a2"] = block_mean(
                [abs(x["batch"]["rv_a"] - x["batch"]["rv_a2"])
                 if x["batch"]["rv_a"] is not None and x["batch"]["rv_a2"] is not None else None
                 for x in with_rv], b2)
            cell["stapelweg_zug_a_gegen_b"] = block_fraction([x["batch"]["ab_differ"] for x in with_rv], b2)
            cell["stapelweg_zug_a_gegen_a2"] = block_fraction([x["batch"]["aa_differ"] for x in with_rv], b2)
        out[key] = cell
    return out


# ---------------------------------------------------------------------------
# Arbeitsprozesse
# ---------------------------------------------------------------------------

_ENGINES: dict = {}


def _init_worker(env: dict) -> None:
    os.environ.update(env)


def _decision_task(task: dict) -> dict:
    """Entscheid-Weg: je Stellung A, B (Seed 1) und A (Seed 2) ueber FrozenWorkerEngine."""
    import mosaic_rust as mr  # erst hier: Umgebung steht schon (Initialisierer)
    t0 = time.process_time()
    out = []
    for pos in task["positions"]:
        exact = mr.state_json_to_exact_json(pos["state_json"], pos["recon_seed"])
        res = {}
        for label, model, seed in (("a", task["model_a"], pos["seed1"]),
                                   ("b", task["model_b"], pos["seed1"]),
                                   ("a2", task["model_a"], pos["seed2"])):
            spec = task["spec_b"] if label == "b" else task["spec"]
            key = (model, spec)
            if key not in _ENGINES:
                _ENGINES[key] = mr.FrozenWorkerEngine(model, spec)
            ans = json.loads(_ENGINES[key].choose(exact, task["sims"], task["c_puct"], seed))
            res[label] = ans["action"]
        out.append({"pos": pos["pos"], "actions": res})
    return {"rows": out, "cpu_s": time.process_time() - t0}


def _extract_batch(js: str) -> dict:
    d = json.loads(js)
    ai = d.get("ai_action")
    moves = d.get("moves") or []
    action = moves[ai]["action"] if isinstance(ai, int) and 0 <= ai < len(moves) else None
    chosen_flag = moves[ai].get("chosen") if action is not None else None
    return {"action": action, "root_value": d.get("root_value"), "chosen_flag": chosen_flag,
            "n_moves": len(moves), "round": d.get("round"), "phase": d.get("phase"),
            "num_actions": d.get("num_actions")}


def _batch_task(task: dict) -> dict:
    """Wurzelwert-Weg: EIN Aufruf je (Modell, Sims, Seed-Spalte) ueber den Block."""
    import mosaic_rust as mr
    t0 = time.process_time()
    sjs = [p["state_json"] for p in task["positions"]]
    res = {p["pos"]: {} for p in task["positions"]}
    for label, model, seed_key in (("a", task["model_a"], "seed1"), ("b", task["model_b"], "seed1"),
                                   ("a2", task["model_a"], "seed2")):
        seeds = [p[seed_key] for p in task["positions"]]
        outs = mr.net_search_states_json_batch(sjs, model, task["sims"], task["c_puct"], seeds)
        for p, js in zip(task["positions"], outs):
            res[p["pos"]][label] = _extract_batch(js)
    return {"rows": [{"pos": k, "results": v} for k, v in res.items()], "cpu_s": time.process_time() - t0}


def _chunks(seq: list, size: int) -> list[list]:
    return [seq[i:i + size] for i in range(0, len(seq), size)]


def run_pool(fn, tasks: list[dict], env: dict, threads: int, label: str, t_start: float,
             n_total: int) -> tuple[list[dict], float]:
    rows, cpu = [], 0.0
    done = 0
    ctx = mp.get_context("spawn")
    with ctx.Pool(processes=threads, initializer=_init_worker, initargs=(env,)) as pool:
        for r in pool.imap(fn, tasks):
            rows.extend(r["rows"])
            cpu += r["cpu_s"]
            done += len(r["rows"])
            el = time.time() - t_start
            print(f"[{label}] {done}/{n_total} Stellungen, {el:.0f} s seit Start", flush=True)
    return rows, cpu


# ---------------------------------------------------------------------------
# Hauptprogramm
# ---------------------------------------------------------------------------

def _rel(p) -> str:
    try:
        return Path(p).resolve().relative_to(_ROOT).as_posix()
    except ValueError:
        return Path(p).name


def collect_candidates(window: Path) -> tuple[list[dict], dict, int]:
    import corpus_io
    # Kommentarzeilen (`#`) ueberspringen: die g3-Fensterlisten tragen einen Kopf (build_window_entity_g3.py).
    files = [ln.strip() for ln in window.read_text(encoding="utf-8").splitlines()
             if ln.strip() and not ln.lstrip().startswith("#")]
    cands, excluded = [], defaultdict(int)
    n_records = 0
    for i, fn in enumerate(files):
        recs = corpus_io.load_records(_ROOT / "data" / fn)
        for idx, r in enumerate(recs):
            n_records += 1
            ok, why = is_candidate(r)
            if not ok:
                excluded[why] += 1
                continue
            cands.append({"file": fn, "idx": idx, "game_id": r["game_id"], "round": r["state"]["round"],
                          "node_kind": node_kind_from_valid_actions(r["valid_actions"]),
                          "n_valid": len(r["valid_actions"]),
                          "root_has_stack_peek": any(a.get("type") == "dome_stack_peek" for a in r["valid_actions"])})
        if (i + 1) % 25 == 0 or i + 1 == len(files):
            print(f"[stichprobe] {i + 1}/{len(files)} Dateien gelesen, {len(cands)} Kandidaten", flush=True)
    return cands, dict(excluded), n_records


def attach_states(sample: list[dict]) -> None:
    import corpus_io
    by_file = defaultdict(list)
    for s in sample:
        by_file[s["file"]].append(s)
    for fn, items in by_file.items():
        recs = corpus_io.load_records(_ROOT / "data" / fn)
        for s in items:
            s["state_json"] = json.dumps(recs[s["idx"]]["state"])


def sims_for(pos: dict, spec: dict, base_sims: int) -> int:
    """Nachbildung von `round_adjusted_base_sims` (net_mcts.rs:8875-8885) fuer den
    Wurzelwert-Weg: Runde 1-4 Knotenart aus `node_kind_net_sims`, sonst `round_net_sims`,
    Runde 5 `r5_net_sims` (nur bei Netzsuche in R5), sonst Basis. `net_effective_sims` ist
    die Identitaet (net_mcts.rs:5599, 5618, 5640)."""
    if 1 <= pos["round"] <= 4:
        nk = spec.get("node_kind_net_sims")
        if nk:
            return int(nk[pos["node_kind"]])
        rn = spec.get("round_net_sims")
        if rn:
            return int(rn[pos["round"] - 1])
        return base_sims
    if spec.get("r5_net_sims") and not spec.get("r5_net_solver", 0):
        return int(spec["r5_net_sims"])
    return base_sims


def spec_transfer_report(spec: dict, env_report: dict) -> dict:
    return {
        "frage": "Laesst sich jede Spec-Einstellung ueber MOSAIC_*-Umgebung setzen?",
        "antwort": "NEIN",
        "beleg": [
            "net_mcts.rs:1774-1789 from_env: r5_net_sims, round_net_sims, node_kind_net_sims, "
            "pcr_cheap_node_kinds, tiling_value_select, tiling_policy, stack_chance ohne Env-Knopf, "
            "heuristic_variant fest Hv1",
            "spec_env.py:118-156 UNMAPPED_ON_PURPOSE (dieselbe Liste, mit Grund)",
            "net_search_states_json_batch -> net_search_with_tree -> SearchConfig::from_env() "
            "(lib.rs:1459-1460, net_mcts.rs:10249-10262); kein Bauer-Vorzug auf diesem Weg, die "
            "Arena ruft ihn mit vorzug=true (self_play.rs:6482, 9078-9080)",
        ],
        "nicht_uebertragbare_felder_dieser_spec": env_report.get("uebergangen", []),
        "wirkung_auf_die_drafting_suche": {
            "node_kind_net_sims": "WIRKT (Basis-Sims je Knotenart R1-4, net_mcts.rs:8875-8885); "
                                  "auf dem Wurzelwert-Weg per Sims je Stellung nachgebildet",
            "r5_net_sims": "wirkt in R5; Wert gleich der Basis, auf dem Wurzelwert-Weg per Sims gesetzt",
            "stack_chance": "WIRKT (Zufallsknoten an DrawStackPeek/StopDrawStack, net_mcts.rs:1516-1524); "
                            "auf dem Wurzelwert-Weg NICHT uebertragbar",
            "tiling_value_select": "nur Tiling der Spielschleife (net_mcts.rs:1480-1491), nicht die Drafting-Suche",
            "pcr_cheap_node_kinds": "nur Self-Play-Agent (net_mcts.rs:1464-1479)",
            "heuristik_variante": "nur Heuristik-Pfade (net_mcts.rs:1549-1561)",
            "bauer_vorzug": "kein Spec-Feld; Arena an, Stapel-Einstieg aus",
        },
        "folge": "Die Kennzahl K8a wird darum NICHT auf dem Stapel-Einstieg gemessen, sondern auf "
                 "FrozenWorkerEngine.choose (referee.rs:312-323 -> net_arena_choose_action mit "
                 "Rust-Spec-Leser und Vorzug). Der Stapel-Einstieg liefert nur root_value und eine "
                 "Neben-Zugabweichung; dort fehlen stack_chance und der Vorzug.",
        "env_bericht_apply_spec_env": env_report,
    }


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--model-a", required=True)
    ap.add_argument("--model-b", required=True)
    ap.add_argument("--spec", required=True)
    ap.add_argument("--spec-b", default=None,
                    help="Spec nur fuer Seite B (Default: --spec). Mit abweichender Spec ist der Vergleich "
                         "Spec gegen Spec bei gleichem oder anderem Netz; verlangt --no-root-value, weil der "
                         "Wurzelwert-Weg nur EINE Spec-Umgebung kennt.")
    ap.add_argument("--window", default=WINDOW_DEFAULT)
    ap.add_argument("--per-round", type=int, default=100)
    ap.add_argument("--max-per-game-round", type=int, default=1)
    ap.add_argument("--sample-seed", type=int, default=SAMPLE_SEED_DEFAULT)
    ap.add_argument("--seed", type=int, default=SEED_DEFAULT, help="Basis der Such-/Rekonstruktions-Seeds")
    ap.add_argument("--sims", type=int, default=400)
    ap.add_argument("--c-puct", type=float, default=1.5)
    ap.add_argument("--threads", type=int, default=6, help="Arbeitsprozesse je Pool (Einstiege geben die GIL nicht frei)")
    ap.add_argument("--chunk", type=int, default=5, help="Stellungen je Arbeitspaket")
    ap.add_argument("--inference", choices=("native", "tract"), default="native")
    ap.add_argument("--no-root-value", action="store_true", help="Wurzelwert-Weg auslassen")
    ap.add_argument("--nebenlast", default="", help="Freitext: was neben dem Lauf rechnete (GEBREMST)")
    ap.add_argument("--out", required=True)
    args = ap.parse_args(argv)

    out = Path(args.out)
    if out.exists():
        print(f"FEHLER: {out} existiert schon, wird nicht ueberschrieben.", flush=True)
        return 2
    if args.spec_b is not None and not args.no_root_value:
        print("FEHLER: --spec-b verlangt --no-root-value.", flush=True)
        return 2
    for p in (args.model_a, args.model_b, args.spec, args.spec_b or args.spec):
        if not Path(p).exists():
            print(f"FEHLER: {p} fehlt.", flush=True)
            return 2
    model_a = str(Path(args.model_a).resolve())
    model_b = str(Path(args.model_b).resolve())
    spec_path = str(Path(args.spec).resolve())
    spec = json.loads(Path(spec_path).read_text(encoding="utf-8"))
    spec_b_path = str(Path(args.spec_b).resolve()) if args.spec_b else spec_path

    t_start = time.time()
    cpu_main0 = time.process_time()
    started = datetime.now().isoformat(timespec="seconds")

    cands, excluded, n_records = collect_candidates(_ROOT / args.window)
    sample = draw_sample(cands, args.per_round, args.max_per_game_round, args.sample_seed)
    for i, s in enumerate(sample):
        s["pos"] = i
        key = f"{s['file']}#{s['idx']}"
        s["recon_seed"] = derive_seed(args.seed, key, "recon")
        s["seed1"] = derive_seed(args.seed, key, "search1")
        s["seed2"] = derive_seed(args.seed, key, "search2")
    attach_states(sample)
    print(f"[stichprobe] {len(sample)} Stellungen aus {len(set(s['game_id'] for s in sample))} Partien", flush=True)

    # Umgebungen der beiden Pools. Keine fremden MOSAIC_* aus der Elternumgebung zulassen.
    foreign = {k: v for k, v in os.environ.items() if k.startswith("MOSAIC_") and k != "MOSAIC_ENTITY_NATIVE"}
    if foreign:
        print(f"FEHLER: fremde MOSAIC_*-Umgebung gesetzt, Lauf abgebrochen: {foreign}", flush=True)
        return 2
    native = "1" if args.inference == "native" else "0"
    env_decision = {"MOSAIC_ENTITY_NATIVE": native}
    from spec_env import apply_spec_env
    env_batch_full: dict = {}
    env_report = apply_spec_env(spec, environ=env_batch_full)
    if env_report["unbekannt"]:
        print(f"FEHLER: Spec-Felder weder abgebildet noch begruendet: {env_report['unbekannt']}", flush=True)
        return 2
    env_batch = dict(env_batch_full)
    env_batch["MOSAIC_ENTITY_NATIVE"] = native

    common = {"model_a": model_a, "model_b": model_b, "spec": spec_path, "spec_b": spec_b_path,
              "c_puct": args.c_puct}
    slim = [{k: s[k] for k in ("pos", "state_json", "recon_seed", "seed1", "seed2")} for s in sample]
    dec_tasks = [dict(common, sims=args.sims, positions=ch) for ch in _chunks(slim, args.chunk)]
    t_dec0 = time.time()
    dec_rows, cpu_dec = run_pool(_decision_task, dec_tasks, env_decision, args.threads, "entscheid",
                                 t_start, len(sample))
    t_dec = time.time() - t_dec0

    batch_rows, cpu_batch, t_batch = [], 0.0, 0.0
    if not args.no_root_value:
        by_sims = defaultdict(list)
        for s, sl in zip(sample, slim):
            s["batch_sims"] = sims_for(s, spec, args.sims)
            by_sims[s["batch_sims"]].append(sl)
        b_tasks = []
        for sims, items in sorted(by_sims.items()):
            b_tasks += [dict(common, sims=sims, positions=ch) for ch in _chunks(items, args.chunk)]
        t_b0 = time.time()
        batch_rows, cpu_batch = run_pool(_batch_task, b_tasks, env_batch, args.threads, "wurzelwert",
                                         t_start, len(sample))
        t_batch = time.time() - t_b0

    dec_by = {r["pos"]: r["actions"] for r in dec_rows}
    bat_by = {r["pos"]: r["results"] for r in batch_rows}
    rows, batch_checks = [], defaultdict(int)
    for s in sample:
        acts = dec_by[s["pos"]]
        row = {"pos": s["pos"], "file": s["file"], "idx": s["idx"], "game_id": s["game_id"],
               "round": s["round"], "node_kind": s["node_kind"], "n_valid": s["n_valid"],
               "root_has_stack_peek": s["root_has_stack_peek"],
               "recon_seed": s["recon_seed"], "seed1": s["seed1"], "seed2": s["seed2"],
               "decision": {"a": acts["a"], "b": acts["b"], "a2": acts["a2"],
                            "ab": compare_actions(acts["a"], acts["b"]),
                            "aa": compare_actions(acts["a"], acts["a2"])}}
        if s["pos"] in bat_by:
            br = bat_by[s["pos"]]
            for lab in ("a", "b", "a2"):
                if br[lab]["round"] != s["round"]:
                    batch_checks["runde_abweichend"] += 1
                if br[lab]["chosen_flag"] is not True:
                    batch_checks["chosen_flag_nicht_true"] += 1
                if br[lab]["root_value"] is None:
                    batch_checks["root_value_fehlt"] += 1
            row["batch"] = {"sims": s["batch_sims"],
                            "rv_a": br["a"]["root_value"], "rv_b": br["b"]["root_value"],
                            "rv_a2": br["a2"]["root_value"],
                            "act_a": br["a"]["action"], "act_b": br["b"]["action"], "act_a2": br["a2"]["action"],
                            "ab_differ": compare_actions(br["a"]["action"], br["b"]["action"])["differ"],
                            "aa_differ": compare_actions(br["a"]["action"], br["a2"]["action"])["differ"]}
        rows.append(row)

    wall = time.time() - t_start
    cpu_total = (time.process_time() - cpu_main0) + cpu_dec + cpu_batch
    n_kind = defaultdict(int)
    for s in sample:
        n_kind[f"R{s['round']}:{s['node_kind']}"] += 1

    result = {
        "prereg": PREREG,
        "werkzeug": "tools/probes/value_tower_move_divergence.py",
        "gestartet": started,
        "konfiguration": {
            "model_a": _rel(model_a), "model_b": _rel(model_b), "spec": _rel(spec_path),
            "spec_b": _rel(spec_b_path),
            "spec_inhalt": spec, "spec_b_inhalt": json.loads(Path(spec_b_path).read_text(encoding="utf-8")),
            "sims_basis": args.sims, "c_puct": args.c_puct,
            "inference": args.inference, "seed_basis": args.seed,
            "seed_ableitung": "sha256('<seed>|<datei>#<idx>|recon|search1|search2')[:8] little-endian",
            "chunk": args.chunk, "threads": args.threads,
            "mosaic_env_entscheid_pool": env_decision,
            "mosaic_env_wurzelwert_pool": env_batch if not args.no_root_value else None,
            "mosaic_env_elternprozess": {k: v for k, v in os.environ.items() if k.startswith("MOSAIC_")},
        },
        "stichprobe": {
            "fenster": args.window, "sample_seed": args.sample_seed, "per_round": args.per_round,
            "max_per_game_round": args.max_per_game_round, "n_records_gelesen": n_records,
            "n_kandidaten": len(cands), "ausgeschlossen": excluded,
            "regel": "drafting, >1 legale Aktion (valid_actions), nicht Rotationsstufe, game_id gesetzt",
            "n_stellungen": len(sample), "n_partien": len(set(s["game_id"] for s in sample)),
            "knotenarten_je_runde": dict(sorted(n_kind.items())),
            "anteil_wurzel_mit_stapelblick": sum(s["root_has_stack_peek"] for s in sample) / len(sample),
        },
        "suchwege": {
            "entscheid": "FrozenWorkerEngine(modell, spec).choose(state_json_to_exact_json(state, recon_seed), "
                         "sims_basis, c_puct, seed); = net_arena_choose_action mit Spec und Vorzug",
            "wurzelwert": None if args.no_root_value else
            "net_search_states_json_batch(states, modell, sims_je_knotenart, c_puct, seeds) mit Spec-Umgebung",
        },
        "spec_uebertragung": spec_transfer_report(spec, env_report),
        "kennzahlen_definition": {
            "k8a_a_gegen_b": "Anteil der Stellungen, an denen der gewaehlte Zug (volle Aktion inkl. "
                             "moon_order) von A und B verschieden ist; gleicher Rekonstruktions- und Such-Seed. "
                             "Grundmenge Stellungen, Einheit Anteil, SE mit Partie als Block",
            "rauschboden_a_gegen_a": "dasselbe fuer A mit Such-Seed 1 gegen A mit Such-Seed 2 (gleiche Welt)",
            "_nur_mondreihenfolge": "Zahl der verschiedenen Zuege, die sich NUR in moon_order unterscheiden",
            "root_value_abs_diff_a_gegen_b": "Mittel |root_value_A - root_value_B| auf dem Wurzelwert-Weg "
                                             "(root_value = tree.win_pct/100, lib.rs:1466-1472, Sicht des "
                                             "Ziehenden), Grundmenge Stellungen, Einheit Wahrscheinlichkeit [0,1]",
            "root_value_abs_diff_a_gegen_a2": "dasselbe A gegen A mit Seed 2; ACHTUNG: dort aendert der Seed "
                                              "auch die Rekonstruktion der verdeckten Bestaende",
            "stapelweg_zug_*": "Zugabweichung auf dem Wurzelwert-Weg (ohne stack_chance und Vorzug), Nebengroesse",
        },
        "kennzahlen": summarize(rows),
        "pruefungen_wurzelwert_weg": dict(batch_checks),
        "nebenlast": args.nebenlast or "keine angegeben",
        "laufzeit": {"wanduhr_s": round(wall, 1), "cpu_s": round(cpu_total, 1), "threads": args.threads,
                     "s_je_stellung": round(wall / len(sample), 3),
                     "wanduhr_entscheid_s": round(t_dec, 1), "wanduhr_wurzelwert_s": round(t_batch, 1),
                     "cpu_entscheid_s": round(cpu_dec, 1), "cpu_wurzelwert_s": round(cpu_batch, 1),
                     "gebremst": bool(args.nebenlast),
                     "cpu_hinweis": "Summe process_time der Arbeitspakete plus Hauptprozess (ohne Pool-Start)"},
        "stellungen": rows,
    }
    out.parent.mkdir(parents=True, exist_ok=True)
    tmp = out.with_suffix(out.suffix + ".tmp")
    tmp.write_text(json.dumps(result, indent=1, ensure_ascii=False), encoding="utf-8")
    os.replace(tmp, out)
    k = result["kennzahlen"]
    for key in ("R1", "R2", "R3", "R4", "R5", "gesamt"):
        c = k[key]
        ab, aa = c["k8a_a_gegen_b"], c["rauschboden_a_gegen_a"]
        rv = c.get("root_value_abs_diff_a_gegen_b", {}).get("mittel")
        print(f"{key}: n={c['n_stellungen']} Partien={c['n_partien']} A/B {ab['anteil']:.3f} (SE {ab['se'] or 0:.3f}) "
              f"A/A {aa['anteil']:.3f} (SE {aa['se'] or 0:.3f}) |drv|={rv}", flush=True)
    print(f"Artefakt: {out}  Wanduhr {wall:.1f} s", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
