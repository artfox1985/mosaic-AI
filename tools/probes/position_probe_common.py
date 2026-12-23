# -*- coding: utf-8 -*-
"""Gemeinsame Bausteine der Stellungs-Sonden `excursion_move_choice.py` und `foreign_position_baseline.py`.

Beide Sonden fragen an gespeicherten EXAKTEN Zustaenden: Referenzsuche, Netzurteil, Folgezustand einer Aktion.
Die Engine-Einstiege, die sie brauchen (alle in `engine/src/lib.rs`):

- `net_search_root_report_states_json_batch(states, model, sims, c_puct, seeds, spec, threads)`: Wurzelbericht
  der Arena-Suche; Kinder im `serialize::action_to_dict`-Schema mit `action_id`, `visits`, `prior`; bei genau
  einer legalen Aktion KEINE Kinder (`root_report_one`, lib.rs).
- `apply_action_states_json_batch(states, actions, threads)`: Folgezustand; die Aktion muss im
  `action_to_dict`-Schema stehen (`engine/src/apply_action_batch.rs`).
- `state_json_to_exact_json(state_json, seed)`: Bruecke fuer Records ohne exakte Felder.

**Zwei Schemata, eine Abbildung.** Records tragen Aktionen im agent_env-Schema (`action_to_env_dict`:
`factory_index`, `display_index`, `pending_index`), die Engine-Einstiege das `action_to_dict`-Schema
(`factory_id`, `tile_id`, `return_order`). Beide sind nicht ineinander umrechenbar, ohne den Zustand zu kennen.
`map_env_action` bildet darum ueber die Netz-ID ab (`neural_net.action_to_id`, Gegenstueck der Engine-ID
`action_to_id_direct`), bei Steinen zusaetzlich ueber `moon_order` (Varianten teilen sich eine ID,
`action_dict.rs`). Ist die Abbildung nicht eindeutig, liefert sie `None`, und die Sonde zaehlt die Stelle als
nicht abbildbar. Dass die beiden ID-Funktionen uebereinstimmen, PRUEFT `id_sets_agree` je Stellung am Bestand
der legalen Aktionen (nicht angenommen).

**Netzurteil ohne Suche: Einzelblick** (`net_glance_states_json_batch`, `engine/src/net_mcts/net_glance.rs`):
Siegwahrscheinlichkeit des Netzes aus Sicht des Ziehenden (`Node::win_p_leaf`, bei Margin-Netzen `value_p`) und der
Prior jeder legalen Aktion im `action_to_dict`-Schema, ausgelesen am Wurzelknoten, den die Suche anlegt. Er ersetzt
den ersten Bau (Wurzelbericht mit allen Sims-Budgets 1): der listete im Rauchtest 2026-12-23 je Stellung 3 Kinder
zu wenig, und sein `root_win_p` enthaelt den Wert des besuchten Kinds.
"""
from __future__ import annotations

import json
import math
import os
import sys
import time

import numpy as np

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
for _p in (ROOT, os.path.join(ROOT, "engine", "py")):
    if _p not in sys.path:
        sys.path.insert(0, _p)

KL_EPS = 1e-9
BOOT_N = 1000
SPEC_BUDGET_KEYS = ("node_kind_net_sims", "r5_net_sims")


# ---------------------------------------------------------------- Zustand und Aktionen

def union_state_json(rec: dict) -> str:
    """`state` plus `state_exact_fields` plus `log_exact: []` (wie `self_play.rs::union_of`)."""
    u = dict(rec["state"])
    for k, v in rec["state_exact_fields"].items():
        if k in u:
            raise ValueError(f"Zusatzschluessel {k} steht schon in state")
        u[k] = v
    u["log_exact"] = []
    return json.dumps(u)


def is_drafting_decision(rec: dict) -> bool:
    """Drafting-Record ohne Startsetzung (Phase steht in `state.phase`, nicht im Record)."""
    st = rec.get("state") or {}
    if st.get("phase") != "drafting":
        return False
    moves = st.get("valid_moves") or []
    return not any(m.get("type") == "start_tile_pending" for m in moves)


def action_key(action: dict) -> str:
    return json.dumps(action, sort_keys=True, ensure_ascii=True)


def env_action_id(env_action: dict) -> int:
    from neural_net import action_to_id  # engine/py; spaet importiert, damit Tests ohne torch laufen
    return int(action_to_id(env_action))


def map_env_action(env_action: dict, children: list[dict], id_fn=env_action_id) -> dict | None:
    """agent_env-Aktion -> Kind des Wurzelberichts (Engine-Schema). Eindeutig oder `None`."""
    aid = id_fn(env_action)
    hits = [c for c in children if int(c["action_id"]) == aid]
    if env_action.get("type") == "stone" and len(hits) > 1:
        mo = list(env_action.get("moon_order") or [])
        hits = [c for c in hits if list(c["action"].get("moon_order") or []) == mo]
    return hits[0] if len(hits) == 1 else None


def id_sets_agree(valid_env: list[dict], children: list[dict], id_fn=env_action_id) -> bool:
    """Gleiche Menge Netz-IDs in den Record-Aktionen und den Berichtskindern."""
    return {id_fn(a) for a in valid_env} == {int(c["action_id"]) for c in children}


def mover_win_p(win_p: float | None, current_player: int, mover: int) -> float | None:
    """Siegwahrscheinlichkeit aus Sicht von `mover` (der Bericht spricht aus Sicht von `current_player`)."""
    if win_p is None:
        return None
    return float(win_p) if current_player == mover else 1.0 - float(win_p)


# ---------------------------------------------------------------- Verteilungen

def visit_dist(children: list[dict]) -> dict[str, float]:
    tot = sum(int(c["visits"]) for c in children)
    if tot <= 0:
        return {}
    return {action_key(c["action"]): int(c["visits"]) / tot for c in children}


def prior_dist(children: list[dict]) -> dict[str, float]:
    tot = sum(max(0.0, float(c["prior"])) for c in children)
    if tot <= 0:
        return {}
    return {action_key(c["action"]): max(0.0, float(c["prior"])) / tot for c in children}


def kl(p: dict[str, float], q: dict[str, float], eps: float = KL_EPS) -> float:
    """KL(p || q) in nats; q mit Untergrenze eps (Prior ist ueber alle Kinder positiv, eps faengt nur Rundung)."""
    out = 0.0
    for k, pk in p.items():
        if pk > 0:
            out += pk * (math.log(pk) - math.log(max(q.get(k, 0.0), eps)))
    return out


def tempered_draw(weights: list[float], temperature: float, rng: np.random.Generator) -> int:
    """Index-Ziehung proportional zu w^(1/T); T = inf heisst gleichverteilt."""
    w = np.asarray(weights, dtype=float)
    if len(w) == 0:
        raise ValueError("leere Gewichte")
    if math.isinf(temperature):
        p = np.ones_like(w)
    else:
        w = np.clip(w, 1e-300, None)
        lw = np.log(w) / temperature
        p = np.exp(lw - lw.max())
    p = p / p.sum()
    return int(rng.choice(len(w), p=p))


# ---------------------------------------------------------------- Statistik

def bootstrap_mean(values, groups, n_boot: int = BOOT_N, seed: int = 20261223) -> dict:
    """Mittelwert mit 95-%-Perzentil-CI, Ziehung ueber Gruppen (Datei der Herkunft)."""
    vals = np.asarray(values, dtype=float)
    keep = ~np.isnan(vals)
    vals = vals[keep]
    grp = np.asarray(groups)[keep]
    if len(vals) == 0:
        return {"n": 0, "n_groups": 0, "mean": None, "ci95": [None, None]}
    uniq, inv = np.unique(grp, return_inverse=True)
    sums = np.bincount(inv, weights=vals, minlength=len(uniq))
    cnts = np.bincount(inv, minlength=len(uniq)).astype(float)
    rng = np.random.default_rng(seed)
    boots = np.empty(n_boot)
    for b in range(n_boot):
        idx = rng.integers(0, len(uniq), len(uniq))
        boots[b] = sums[idx].sum() / max(cnts[idx].sum(), 1.0)
    return {"n": int(len(vals)), "n_groups": int(len(uniq)), "mean": float(vals.mean()),
            "ci95": [float(np.percentile(boots, 2.5)), float(np.percentile(boots, 97.5))]}


# ---------------------------------------------------------------- Engine

def derive_specs(base_spec_path: str, out_dir: str, tag: str, ref_factor: int) -> dict[str, str]:
    """Zwei Specs aus der Erzeuger-Spec: `arm` (unveraendert) und `ref` (alle Sims-Budgets mal `ref_factor`).
    Baumwiederverwendung aus, wie in `single_pass_target_quality_probe.write_arm_specs`. Der Einzelblick nimmt
    `arm`, damit sein Prior der ist, den die Rezept-Suche an der Wurzel sieht."""
    with open(base_spec_path, encoding="utf-8") as fh:
        base = json.load(fh)
    os.makedirs(out_dir, exist_ok=True)
    out = {}
    for variant in ("arm", "ref"):
        spec = dict(base)
        spec["tree_reuse"] = 0
        spec["tree_reuse_round5"] = 0
        if variant == "ref":
            f = lambda v: int(v) * ref_factor  # noqa: E731
            if "node_kind_net_sims" in base:
                spec["node_kind_net_sims"] = {k: f(v) for k, v in base["node_kind_net_sims"].items()}
            if "r5_net_sims" in base:
                spec["r5_net_sims"] = f(base["r5_net_sims"])
        p = os.path.join(out_dir, f"{tag}_{variant}.spec.json")
        with open(p, "w", encoding="utf-8") as fh:
            json.dump(spec, fh, indent=2)
        out[variant] = p.replace("\\", "/")
    return out


def run_reports(mr, states: list[str], model: str, spec: str, sims: int, seeds: list[int], threads: int,
                chunk: int, label: str, t_all: float) -> list[dict]:
    out: list[dict] = []
    t0 = time.time()
    for i in range(0, len(states), chunk):
        res = mr.net_search_root_report_states_json_batch(
            states[i:i + chunk], model, sims, 1.5, seeds[i:i + chunk], spec, threads)
        out.extend(json.loads(r) for r in res)
        print(f"[{label}] {len(out)}/{len(states)}, {time.time() - t0:.1f} s (gesamt {time.time() - t_all:.1f} s)",
              flush=True)
    return out


def apply_actions(mr, states: list[str], actions: list[dict], threads: int) -> list[dict]:
    res = mr.apply_action_states_json_batch(states, [json.dumps(a) for a in actions], threads)
    return [json.loads(r) for r in res]


def run_glance(mr, states: list[str], model: str, spec: str, seeds: list[int], threads: int, chunk: int,
               label: str, t_all: float) -> list[dict]:
    out: list[dict] = []
    t0 = time.time()
    for i in range(0, len(states), chunk):
        res = mr.net_glance_states_json_batch(states[i:i + chunk], model, seeds[i:i + chunk], spec, threads)
        out.extend(json.loads(r) for r in res)
        print(f"[{label}] {len(out)}/{len(states)}, {time.time() - t0:.1f} s (gesamt {time.time() - t_all:.1f} s)",
              flush=True)
    return out


def glance_actions(g: dict) -> list[dict] | None:
    """Alle legalen Aktionen des Einzelblicks (`action`, `action_id`, `prior`); `None` bei Fehler oder wenn eine
    Aktion keinen Prior hat."""
    if "error" in g or int(g.get("n_prior_missing", 1)) != 0:
        return None
    acts = g.get("actions") or []
    return acts if len(acts) == int(g["n_actions"]) else None


def glance_prior_dist(g: dict) -> dict[str, float]:
    return prior_dist(glance_actions(g) or [])


def runtime_block(t_start: float, cpu_start: float, threads: int, n_units: int, unit: str, throttled: bool) -> dict:
    wall = time.time() - t_start
    return {"wanduhr_s": round(wall, 1), "cpu_s": round(time.process_time() - cpu_start, 1), "threads": threads,
            f"s_je_{unit}": round(wall / max(1, n_units), 3), "gebremst": bool(throttled),
            "hinweis": "threads 0 = alle Kerne (rayon-Global); cpu_s = process_time dieses Prozesses"}


def guard_env() -> None:
    """Specs sollen allein gelten: kein MOSAIC_* ausser MOSAIC_ENTITY_NATIVE (wie die Vorbild-Sonde)."""
    os.environ.setdefault("MOSAIC_ENTITY_NATIVE", "1")
    stray = sorted(k for k in os.environ if k.startswith("MOSAIC_") and k != "MOSAIC_ENTITY_NATIVE")
    if stray:
        raise SystemExit(f"MOSAIC_*-Variablen gesetzt (Specs sollen allein gelten): {stray}")
