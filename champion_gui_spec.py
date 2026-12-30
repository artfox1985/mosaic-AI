# -*- coding: utf-8 -*-
"""Champion-Spec fuer die GUI: Fundort, Seiten-Felder, Laufzeit-Umgebung.

Anlass (Promotion g3-b18s2, `PREREG_entity_g4_experiment_plan.md` par.11 Nr. 3): ein
Entity-Champion traegt Spec-Felder, die es NUR im Rust-Spec-Leser gibt (`spec_env.py`:
`UNMAPPED_ON_PURPOSE`, "Seiten-Feld ohne Env-Knopf"): Knotenart-Sims, S0, K6 `stack_chance`,
PCR-Billigzweig. Der Env-Weg von `server.py` erreicht sie nicht. Die GUI lud deshalb einen
Entity-Champion mit einer Spec, die nur halb ankam, und spielte einen anderen Agenten als
den in den Arenen gemessenen.

Der Weg, der sie erreicht, existiert in der Engine seit par.12c (`PyGame.load_search_spec`);
der Server rief ihn bisher nie. Dieser Baustein entscheidet, WANN er gerufen wird, damit
`server.py` nur eine Zeile traegt:

- **Nur mit Seiten-Feldern.** Eine Spec ohne eines der Felder (Tessa, v34-b01, jede Spec bis
  g2) bleibt auf dem Env-Weg, bitgleich zu vorher.
- **Nicht verdrahtete Felder werden laut gemeldet**, nicht still hingenommen (S1/S2/SR5 wirken
  in `py.rs::ai_tiling_step` nicht; nur S0 ist verdrahtet).
- **Native Entity-Inferenz** (`MOSAIC_ENTITY_NATIVE=1`): alle Entity-Arenen liefen so
  (`tools/chains/entity_*_arena.ps1`), Default der Engine ist AUS (`net.rs::entity_native_enabled`).
  Fuer Flach-/2D-Netze ist der Knopf wirkungslos (`net.rs`: nur bei Entity-ONNX), die Setzung ist
  also nur fuer einen Champion mit Seiten-Feldern noetig und wird auch nur dann gemacht.
"""
from __future__ import annotations

import os
from pathlib import Path

# Spec-Felder, die nur der Rust-Spec-Leser kennt (Seiten-Felder ohne Env-Knopf). Ihr Vorkommen
# kennzeichnet einen Entity-Champion. `tools/tests/test_champion_gui_spec.py` haelt die Liste
# gegen `spec_env.UNMAPPED_ON_PURPOSE` (jedes "Seiten-Feld ..." dort muss hier stehen).
SIDE_FIELDS = (
    "tiling_policy",
    "chip_policy_prior",
    "tiling_search_sims",
    "round5_tiling_enumeration",
    "tiling_leaf_enumeration",
    "tiling_leaf_round5",
    "round5_exact_leaf",
    "r5_solver_node_budget",
    "r5_net_sims",
    "round_net_sims",
    "round_sims_factor",
    "node_kind_net_sims",
    "pcr_cheap_node_kinds",
    "tiling_value_select",
    "stack_chance",
    "chip_chance",
    "early_stop",
    "leaf_value_round_scale",
    "two_pass_symmetric",
    "two_pass_max_depth",
    "prior_only_rounds",
)

# Seiten-Felder, die `py.rs::ai_tiling_step` NICHT liest (nur S0 ist verdrahtet). Wert ist der
# Test "Feld ist eingeschaltet".
GUI_UNWIRED = {
    "tiling_policy": lambda v: bool(v),
    "tiling_search_sims": lambda v: bool(v) and v > 0,
    "round5_tiling_enumeration": lambda v: bool(v),
    # S3 (PREREG_entity_net_tiling.md par.4i-h-7): geparst, aber von keinem Spielpfad gelesen.
    "chip_policy_prior": lambda v: bool(v),
    # Netz ohne Suche (g4-Plan par.11d Nr. 7): greift in `net_search_drafting_action` (Arena, Self-Play),
    # die GUI sucht ueber `net_search_with_tree` (py.rs).
    "prior_only_rounds": lambda v: bool(v),
}

# Endungen, die der Modellname traegt, die Spec-Datei aber nicht (Export-Varianten).
NAME_SUFFIXES = ("_brierbest", "_best", "_leafeu")


def name_candidates(name: str) -> list[str]:
    """`g3-b18s2_leafeu` -> [`g3-b18s2_leafeu`, `g3-b18s2`]; ein Name ohne Endung bleibt allein."""
    out = [name]
    base = name
    changed = True
    while changed:
        changed = False
        for suffix in NAME_SUFFIXES:
            if base.endswith(suffix):
                base = base[: -len(suffix)]
                changed = True
    if base != name:
        out.append(base)
    return out


def find_champion_spec(models_dir: Path, name: str) -> Path | None:
    """`models/<name>.spec.json` (auch ohne Export-Endung), sonst das eingefrorene Artefakt
    `models/frozen_champions/<name oder name ohne Endung>/spec.json`. Kein dritter Ort."""
    cands = name_candidates(name)
    for n in cands:
        direct = models_dir / f"{n}.spec.json"
        if direct.exists():
            return direct
    for n in cands:
        frozen = models_dir / "frozen_champions" / n / "spec.json"
        if frozen.exists():
            return frozen
    return None


def side_fields(spec: dict) -> list[str]:
    return [k for k in SIDE_FIELDS if k in spec]


def unwired_in_gui(spec: dict) -> list[str]:
    """Eingeschaltete Seiten-Felder, die die GUI nicht liest."""
    out = []
    for k, on in GUI_UNWIRED.items():
        if k in spec:
            try:
                if on(spec[k]):
                    out.append(f"{k}={spec[k]!r}")
            except TypeError:
                out.append(f"{k}={spec[k]!r}")
    return out


def needs_side_spec(spec: dict) -> bool:
    """Soll die GUI die Spec per `PyGame.load_search_spec` laden (statt nur per Env)?"""
    return bool(side_fields(spec))


def node_kind(st: dict) -> str:
    """Knotenart der Stellung, dieselbe Zuordnung wie `net_mcts/node_sims_diag.rs::node_kind_of`,
    abgelesen am Zustands-JSON (`state_json`). Gemischte Zugarten: Hauptentscheid."""
    stage = st.get("pending_stage") or {}
    if stage.get("dome_choice"):
        return "rotation"
    if stage.get("moon_order"):
        return "moon_order"
    if stage.get("return_order") or st.get("pending_stack_draw"):
        return "stack_sub"
    types = {v.get("type") for v in st.get("valid_moves") or []}
    return "slot_only" if types == {"dome_display"} else "main"


def arena_sims(st: dict, spec: dict, base_sims: int) -> int:
    """Sims dieses Netz-Entscheids wie in der Arena (`sim_budget.rs::round_adjusted_base_sims`):
    Runde 1-4 nach Knotenart (`node_kind_net_sims`) oder Runde (`round_net_sims`), mal `round_sims_factor`; Runde 5 `r5_net_sims`, sonst `base_sims`.

    Noetig, weil die Einstiege `ai_step_net_json`/`ai_debug_net_json` (py.rs) diese Spec-Felder
    NICHT einrechnen; dort spielte jeder Knoten mit dem uebergebenen Wert."""
    if st.get("phase") != "drafting":
        return base_sims
    if (st.get("round") or 1) <= 4:
        base = (spec.get("node_kind_net_sims") or {}).get(node_kind(st))
        return _early_round_sims(spec, st.get("round") or 1, base, base_sims)
    if spec.get("r5_net_solver") == 0 and spec.get("r5_net_sims"):
        return int(spec["r5_net_sims"])
    return base_sims


def _early_round_sims(spec: dict, rnd: int, kind_sims: int | None, base_sims: int) -> int:
    """Runde 1-4: Knotenart vor `round_net_sims` vor Basis, mal `round_sims_factor`."""
    if kind_sims is None:
        kind_sims = (spec.get("round_net_sims") or [base_sims] * 4)[rnd - 1]
    return int(kind_sims) * int((spec.get("round_sims_factor") or [1] * 4)[rnd - 1])


def arena_start_sims(spec: dict, base_sims: int) -> int:
    """Startsetzung wie `sim_budget.rs::start_placement_base_sims`: `main` der Spec, sonst Basis, mal Faktor der Runde 1."""
    return _early_round_sims(spec, 1, (spec.get("node_kind_net_sims") or {}).get("main"), base_sims)


def apply_entity_runtime_env(spec: dict, environ=None) -> list[str]:
    """Native Entity-Inferenz anschalten (wie die Arenen), nur fuer einen Champion mit
    Seiten-Feldern und nur, wo der Nutzer den Knopf nicht selbst gesetzt hat."""
    if environ is None:
        environ = os.environ
    if not needs_side_spec(spec) or "MOSAIC_ENTITY_NATIVE" in environ:
        return []
    environ["MOSAIC_ENTITY_NATIVE"] = "1"
    return ["MOSAIC_ENTITY_NATIVE=1"]


def apply_entity_native_for_spec_files(paths, environ=None) -> list[str]:
    """Wie [`apply_entity_runtime_env`], fuer Werkzeuge mit Spec-DATEIEN (Referee, Golden Probe):
    traegt EINE der Specs Seiten-Felder, laeuft der Prozess mit nativer Entity-Inferenz, und
    Worker-Kinder erben sie. Fehlende/unlesbare Dateien und `None` werden uebergangen."""
    import json
    for p in paths:
        if not p:
            continue
        try:
            spec = json.loads(Path(p).read_text(encoding="utf-8"))
        except (OSError, ValueError):
            continue
        if isinstance(spec, dict):
            hit = apply_entity_runtime_env(spec, environ)
            if hit:
                return hit
    return []
