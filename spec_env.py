# -*- coding: utf-8 -*-
"""Spec-Felder als Env-Knoepfe setzen -- EINE Abbildung fuer alle Python-Leser.

Eine Spec-Datei beschreibt die Seite eines Spielers (`docs/promotion_checklist.md`:
ein Champion ist Modell PLUS Spec). Die RUST-Seite liest sie selbst und kennt in
`net_mcts.rs::KNOWN_FIELDS` jedes Feld; die Python-Seite kann das nicht, weil die
Knoepfe `OnceLock`-Getter sind und VOR dem Import der Engine stehen muessen. Sie
uebersetzt die Felder darum in Umgebungsvariablen.

ANLASS FUER DIESE SAMMELSTELLE (Durchsicht 2026-09-21, par.8h Fund 6): die
Abbildung stand zweimal wortgleich im Baum (`server.py`, `tools/claude_play.py`),
`tools/oracle_metrics.py` bezog sie ueber einen Import aus `claude_play`, um keine
dritte zu erzeugen -- und ALLE DREI lagen zwoelf Felder hinter `KNOWN_FIELDS`.
Fuenf davon sind echte Suchknoepfe mit eigenem Env-Namen:

    special_unlock_w, special_unlock_beta, moon_order_search_scale,
    round_transition_leaf (seit 2026-12-28 aus der Engine entfernt), net_tiling_tiebreak

**Was das wert war, praezise:** keine registrierte Zahl haengt daran. Die neun
A/B-Specs im Baum, die diese Felder tragen (`models/tiebreak_*.spec.json`,
`rt_leaf_*`, `moon_order_scale*`, `k6_*`), sind ausnahmslos ueber `paired_gating`
gemessen worden, also ueber den Rust-Leser; und die vier Laeufe von
`oracle_metrics` protokollieren als ignoriertes Feld nur `heuristik_variante`.
Es war eine geladene, keine abgefeuerte Waffe: wer eine dieser Specs durch die
GUI oder `oracle_metrics` geschickt haette, haette ZWEI IDENTISCHE ARME gemessen
und es an den Zahlen nicht gesehen.

**Der eigentliche Schutz ist darum nicht diese Datei, sondern
`tools/tests/test_spec_env.py`:** der Test liest `KNOWN_FIELDS` aus dem Rust-Code
und verlangt, dass jedes Feld entweder hier abgebildet oder unten ausdruecklich
als nicht abzubilden begruendet ist. Ein neues Spec-Feld in Rust zwingt damit zu
einer Entscheidung auf der Python-Seite, statt still zwoelf Felder anwachsen zu
lassen.

Liegt im Wurzelverzeichnis (wie `corpus_io.py`) und NICHT unter `tools/`, weil
`server.py` es importiert: `dist/mosaic_release.spec` laesst PyInstaller mit
`pathex=[PROJECT_ROOT]` ueber `run_mosaic.py` laufen, und ein Modul, das erst
ueber ein `sys.path.insert` zur Laufzeit auffindbar waere, landet nicht im
portablen Bundle.

Knopf-Namen und ihre Bedeutung: `engine/src/knob_registry.rs`.
"""
from __future__ import annotations

import json
import os

# Spec-Feld -> Env-Knopf. Reihenfolge wie `net_mcts.rs::KNOWN_FIELDS`.
SPEC_TO_ENV = {
    # K4 (PREREG_round_estimate_leaf_term.md par.3/par.4): OPTIONAL; das Profil
    # ist eine Liste und wird kommasepariert uebergeben.
    "round_est_c": "MOSAIC_ROUND_EST_C",
    "round_est_b_profile": "MOSAIC_ROUND_EST_B_PROFILE",
    # K6 (PREREG_special_tile_yield.md par.13/par.13.1): OPTIONAL, Default 0
    # bzw. 2,0. NACHGETRAGEN 2026-09-21 -- siehe Kopf.
    "special_unlock_w": "MOSAIC_SPECIAL_UNLOCK_W",
    "special_unlock_beta": "MOSAIC_SPECIAL_UNLOCK_BETA",
    # PREREG_dome_return_order.md par.4: OPTIONAL, Default 0 (Ziehreihenfolge).
    "return_order_mode": "MOSAIC_RETURN_ORDER_MODE",
    # PREREG_start_dome_choice.md par.9c: OPTIONAL, Default 0 (Handregel).
    "start_by_search": "MOSAIC_START_BY_SEARCH",
    # PREREG_asymmetric_selfplay.md par.5e1: OPTIONAL, Default 0 (Bestand).
    # Wirkt nur im tau-Zweig der Self-Play-Zugwahl, nie in Arena/GUI.
    "tau_tiebreak_q": "MOSAIC_TAU_TIEBREAK_Q",
    # PREREG_round_transition_search_sampling.md par.16.10: OPTIONAL, Default
    # 1 (an = Bestand), also wieder umgekehrte Polung. NACHGETRAGEN 2026-09-21.
    "net_tiling_tiebreak": "MOSAIC_NET_TILING_TIEBREAK",
    # PREREG_evaluator_pretests.md par.5 (E1) und PREREG_r5_net_vs_solver.md par.2: beide
    # OPTIONAL, Wert 0 oder 1 (kein JSON-Bool -- str(False) waere "False" und der R5-Leser
    # nimmt jeden Text ausser "0" als an). `r5_net_solver` hat umgekehrte Polung: Default 1.
    "single_pass_other_val": "MOSAIC_SINGLE_PASS_OTHER_VAL",
    "r5_net_solver": "MOSAIC_R5_NET_SOLVER",
    # PREREG_r5_net_vs_solver.md par.5a: iterativer Loeser je Seite, OPTIONAL, 0 oder 1, Default 0.
    # Die Env ist nur der Default des Seiten-Felds (round5.rs solver_iterative_env).
    "r5_solver_iterative": "MOSAIC_R5_SOLVER_ITERATIVE",
    # PREREG_tree_reuse.md par.2 (ENTWURF 2026-10-05): Teilbaum-Wiederverwendung je Seite,
    # OPTIONAL, 0 oder 1, Default 0. Die Env ist nur der Default des Seiten-Felds
    # (net_mcts.rs read_tree_reuse_env); wirkt nur im Arena-Agenten.
    "tree_reuse": "MOSAIC_TREE_REUSE",
    # PREREG_tree_reuse.md par.2/par.5.4 (ENTWURF, entschieden 2026-10-06): Runde 5 im Reuse
    # mitnehmen, OPTIONAL, 0 oder 1, Default 1 (umgekehrte Polung wie `r5_net_solver`). Die
    # Env ist nur der Default des Seiten-Felds (net_mcts.rs read_tree_reuse_round5_env);
    # wirkt nur bei `tree_reuse` 1.
    "tree_reuse_round5": "MOSAIC_TREE_REUSE_ROUND5",
}

# In der lebenden Engine ausgebaut, aeltere Wheels lesen den Knopf aber noch (Default dort 0,3, die Netze ab g4 tragen 0).
# Ohne diese Zeile spielte ein Lauf auf einem aelteren Wheel still mit 0,3.
OLDER_WHEEL_ENV = {"floor_shaping_w": "MOSAIC_FLOOR_SHAPING_W"}

# Felder aus `KNOWN_FIELDS`, die BEWUSST keinen Env-Knopf bekommen. Der Test
# verlangt fuer jedes einen Grund; "haben wir vergessen" ist keiner.
UNMAPPED_ON_PURPOSE = {
    # Netzlose Seite: waehlt die Heuristik-Variante des GEGNERS, kein Suchknopf
    # des Netzes. `oracle_metrics` protokolliert es als ignoriertes Feld.
    "heuristik_variante": "Heuristik-Seite, kein Netz-Suchknopf",
    # S1 (PREREG_entity_net_tiling.md par.4i-b): Zellwahl des Netzes im Tiling, je Seite nur ueber die Spec
    # (net_mcts.rs SearchConfig.tiling_policy, ausdruecklich OHNE Env-Knopf), wie tiling_value_select.
    "tiling_policy": "Seiten-Feld der Spec ohne Env-Knopf (S1-Zellwahl im Tiling)",
    # S2 (PREREG_entity_net_tiling.md par.4i): Sims der Minisuche im Tiling, je Seite nur ueber die Spec
    # (net_mcts.rs SearchConfig.tiling_search_sims, ausdruecklich OHNE Env-Knopf), wie tiling_policy.
    "tiling_search_sims": "Seiten-Feld der Spec ohne Env-Knopf (S2-Minisuche im Tiling)",
    # SR5 (PREREG_entity_net_tiling.md par.4i-c): Runde-5-Tiling per Abschluss-Aufzaehlung, je Seite nur ueber
    # die Spec (net_mcts.rs SearchConfig.round5_tiling_enumeration, ausdruecklich OHNE Env-Knopf), wie tiling_value_select.
    "round5_tiling_enumeration": "Seiten-Feld der Spec ohne Env-Knopf (SR5, Runde-5-Tiling per Aufzaehlung)",
    # ST (PREREG_entity_net_tiling.md par.4i-d): die Drafting-Suche zaehlt an der Tiling-Grenze das eigene Tiling auf, je
    # Seite nur ueber die Spec (net_mcts.rs SearchConfig.tiling_leaf_enumeration, ausdruecklich OHNE Env-Knopf).
    "tiling_leaf_enumeration": "Seiten-Feld der Spec ohne Env-Knopf (ST, Tiling-Aufzaehlung im Suchblatt)",
    "tiling_leaf_round5": "Seiten-Feld der Spec ohne Env-Knopf (H2, ST in Runde 5)",
    "round5_exact_leaf": "Seiten-Feld ohne Env-Knopf (PREREG_round5_leaf_exactness.md); wirkt nur ueber den Rust-Spec-Leser",
    # Stilmittel der Erzeugung (par.4.2): sie stehen als CLI-Flag an
    # `self_play.py` bzw. kommen in der GUI aus der Schwierigkeitsstufe. Ein
    # Env-Knopf waere eine zweite Quelle fuer dieselbe Groesse.
    "sims": "Stilmittel der Erzeugung, kommt als CLI-Flag bzw. aus der Stufe",
    # Die naheliegende Variable MOSAIC_R5_NODE_BUDGET wirkt prozessweit (round5.rs node_budget):
    # auch auf die Heuristik-Bahn und das Label 4->5. Eine Spec, die sie setzte, aenderte also
    # mehr als ihre Seite; das Budget gilt darum NUR ueber das Spec-Feld.
    "r5_solver_node_budget": "Seiten-Feld; MOSAIC_R5_NODE_BUDGET wirkt prozessweit (Labels, Heuristik)",
    # PREREG_r5_net_vs_solver.md par.5b (2026-10-01): Netz-Sims nur in Runde 5, je Seite. Es
    # gibt bewusst keinen Env-Knopf (net_mcts.rs SearchConfig::r5_net_sims): ein prozessweiter
    # Wert gaelte fuer beide Seiten und machte das A/B Netz@400 gegen Netz@100 in Runde 5
    # im selben Prozess unmoeglich. Wirkt nur ueber den Rust-Spec-Leser.
    "r5_net_sims": "Seiten-Feld ohne Env-Knopf; wirkt nur ueber den Rust-Spec-Leser",
    # PREREG_entity_search_generations.md par.4d (2026-12-01, Ast R): Netz-Sims je Runde 1-4,
    # je Seite, ohne Env-Knopf aus demselben Grund wie r5_net_sims.
    "round_net_sims": "Seiten-Feld ohne Env-Knopf; wirkt nur ueber den Rust-Spec-Leser",
    # PREREG_entity_early_round_depth.md (2026-12-27): Faktor auf die Sims je Runde 1-4, je Seite.
    "round_sims_factor": "Seiten-Feld ohne Env-Knopf; wirkt nur ueber den Rust-Spec-Leser",
    # PREREG_entity_search_generations.md par.4d Arm R2 (2026-12-01): Netz-Sims je Knotenart
    # in Runde 1-4, je Seite, ohne Env-Knopf aus demselben Grund.
    "node_kind_net_sims": "Seiten-Feld ohne Env-Knopf; wirkt nur ueber den Rust-Spec-Leser",
    # PREREG_entity_search_generations.md par.6b Nachtrag (2026-12-02): Knotenart-Sims auch im
    # PCR-Billigzweig (Wert-Schwarm), je Seite, ohne Env-Knopf aus demselben Grund.
    "pcr_cheap_node_kinds": "Seiten-Feld ohne Env-Knopf; wirkt nur ueber den Rust-Spec-Leser",
    # PREREG_entity_search_generations.md par.4i S0 (2026-12-01): Tiling-Abschluss per Netzwert
    # in Runde 1-4, je Seite, ohne Env-Knopf aus demselben Grund.
    "tiling_value_select": "Seiten-Feld ohne Env-Knopf; wirkt nur ueber den Rust-Spec-Leser",
    "stack_chance": "Seiten-Feld ohne Env-Knopf (K6, PREREG_entity_search_generations.md par.4); wirkt nur ueber den Rust-Spec-Leser",
    "stack_outcome_growth": "Seiten-Feld ohne Env-Knopf (PREREG_stack_outcome_growth.md); wirkt nur ueber den Rust-Spec-Leser",
    "chip_probabilities": "Seiten-Feld ohne Env-Knopf (PREREG_bonus_chip_luck_correction.md); wirkt nur ueber den Rust-Spec-Leser",
    "chip_chance_sims_factor": "Seiten-Feld ohne Env-Knopf (PREREG_bonus_chip_chance_node.md par.5); wirkt nur ueber den Rust-Spec-Leser",
    "chip_chance": "Seiten-Feld ohne Env-Knopf (PREREG_bonus_chip_chance_node.md); wirkt nur ueber den Rust-Spec-Leser",
    "early_stop": "Seiten-Feld ohne Env-Knopf (PREREG_adaptive_sims.md par.7); wirkt nur ueber den Rust-Spec-Leser",
    # PREREG_entity_value_metric_validation.md par.7c (2026-12-07): Blattwert-Skala je Runde, je Seite, nur
    # Messinstrument der Kalibrierungs-Arena g2-b66. Ohne Env-Knopf: ein prozessweiter Wert gaelte fuer beide
    # Seiten (genau der Mangel von MOSAIC_VALUE_CAL_A/B in einer Arena Netz gegen Netz).
    "leaf_value_round_scale": "Seiten-Feld ohne Env-Knopf (Messinstrument par.7c); wirkt nur ueber den Rust-Spec-Leser",
    # PREREG_entity_g3_experiment_plan.md par.12b Stufe 2 (2026-12-13): Arme S und Z-d, je Seite.
    "two_pass_symmetric": "Seiten-Feld ohne Env-Knopf (g3 par.12b, Arm S); wirkt nur ueber den Rust-Spec-Leser",
    "two_pass_max_depth": "Seiten-Feld ohne Env-Knopf (g3 par.12b, Arm Z-d); wirkt nur ueber den Rust-Spec-Leser",
    # PREREG_entity_g4_experiment_plan.md par.11d Nr. 7 (3): Netz ohne Suche je Runde, je Seite.
    "prior_only_rounds": "Seiten-Feld ohne Env-Knopf (g4-Plan par.11d Nr. 7); wirkt nur ueber den Rust-Spec-Leser",
}


# Huelle, zurueckgebaut 2026-12-28 (PREREG_entity_g4_experiment_plan.md par.12u). Bestehende Specs tragen die Felder
# weiter; sie sind wirkungslos, solange die drei Gewichte 0 sind. Dieselbe Regel wie im Rust-Spec-Leser.
REMOVED_ENVELOPE_WEIGHTS = ("envelope_search_c", "envelope_tiling_w", "envelope_tiling_value_w")
REMOVED_ENVELOPE_FIELDS = REMOVED_ENVELOPE_WEIGHTS + (
    "envelope_profile", "envelope_projection_mode", "envelope_flush_w", "envelope_hull_form",
    "special_row6_w", "dead_cell_w", "out_wild_w",
)


# Blatt-Variante B, zurueckgebaut 2026-12-28 (PREREG_round_transition_search_sampling.md par.17.9). Dieselbe Regel:
# 0 ist wirkungslos, alles andere ein Fehler.
REMOVED_ROUND_TRANSITION_LEAF_FIELD = "round_transition_leaf"
# Ausgebaute Altfelder der Suche (PREREG_net_search_design_review.md par.4, par.6). Dieselbe Regel wie im
# Rust-Spec-Leser (net_mcts/removed_search_fields.rs): Gewichte nur mit 0; Felder ohne Wirkung mit jedem Wert.
REMOVED_SEARCH_WEIGHTS = ("chip_policy_prior", "implicit_minimax_alpha", "long_row_init_shaping_w", "score_utility_c")
REMOVED_UNREAD_FIELDS = ("score_utility_b", "root_noise", "action_temp", "tau_argmax_from_move", "deviate_prob", "deviate_candidates")
REMOVED_SEARCH_FIELDS = REMOVED_SEARCH_WEIGHTS + REMOVED_UNREAD_FIELDS

REMOVED_FIELDS = REMOVED_ENVELOPE_FIELDS + (REMOVED_ROUND_TRANSITION_LEAF_FIELD,) + REMOVED_SEARCH_FIELDS


def removed_search_weight_error(spec: dict) -> str | None:
    """Fehlertext, wenn die Spec ein ausgebautes Suchgewicht einschaltet, sonst None."""
    active = {k: spec[k] for k in REMOVED_SEARCH_WEIGHTS if k in spec and spec[k] != 0}
    if not active:
        return None
    return (f"Spec schaltet ausgebaute Suchgewichte ein ({active}); "
            "sie braucht ein aelteres Wheel (PREREG_net_search_design_review.md par.4 und par.6)")


def removed_round_transition_leaf_error(spec: dict) -> str | None:
    """Fehlertext, wenn die Spec die zurueckgebaute Blatt-Variante B einschaltet, sonst None."""
    value = spec.get(REMOVED_ROUND_TRANSITION_LEAF_FIELD, 0)
    if value == 0:
        return None
    return (f"Spec schaltet die zurueckgebaute Blatt-Variante B ein ({REMOVED_ROUND_TRANSITION_LEAF_FIELD}={value}); "
            "sie braucht ein aelteres Wheel (PREREG_round_transition_search_sampling.md par.17.9)")


def removed_envelope_error(spec: dict) -> str | None:
    """Fehlertext, wenn die Spec die zurueckgebaute Huelle einschaltet, sonst None."""
    active = {k: spec[k] for k in REMOVED_ENVELOPE_WEIGHTS if k in spec and spec[k] != 0}
    if not active:
        return None
    return (f"Spec schaltet die zurueckgebaute Huelle ein ({active}); sie braucht das Wheel ihres eingefrorenen "
            "Champions oder ein aelteres (PREREG_entity_g4_experiment_plan.md par.12u)")


def env_text(value) -> str:
    """Spec-Wert als Env-Text. Listen kommasepariert (wie round_est_b_profile)."""
    if isinstance(value, list):
        return ",".join(str(v) for v in value)
    return str(value)


def apply_spec_env(spec, environ=None, respect_existing: bool = False) -> dict:
    """Spec-Felder in Env-Knoepfe uebersetzen und einen Bericht zurueckgeben.

    `spec` ist ein Pfad oder ein bereits geladenes dict. `respect_existing`
    laesst eine schon gesetzte, ABWEICHENDE Umgebung gewinnen (so macht es die
    GUI: ein Knopf, den der Nutzer selbst gesetzt hat, sticht die Spec -- und
    das wird laut gemeldet).

    Der Bericht traegt vier Listen:
      `gesetzt`     -- "ENV=wert", tatsaechlich gesetzt
      `ueberstimmt` -- nur bei `respect_existing`: Umgebung schlaegt Spec
      `uebergangen` -- Felder aus `UNMAPPED_ON_PURPOSE` und zurueckgebaute Felder, mit Grund
      `unbekannt`   -- Felder, die WEDER abgebildet NOCH begruendet sind

    `unbekannt` ist der Fall, um dessentwillen es diese Funktion gibt: still
    uebergangen hiesse, dass ein A/B-Lauf zwei identische Arme misst.
    """
    if environ is None:
        environ = os.environ
    if not isinstance(spec, dict):
        spec = json.loads(open(spec, encoding="utf-8").read())

    error = (removed_envelope_error(spec) or removed_round_transition_leaf_error(spec)
             or removed_search_weight_error(spec))
    if error:
        raise ValueError(error)

    applied, overridden = [], []
    for field, env_name in (SPEC_TO_ENV | OLDER_WHEEL_ENV).items():
        if field not in spec:
            continue
        text = env_text(spec[field])
        if respect_existing and env_name in environ and environ[env_name] != text:
            overridden.append(f"{env_name}={environ[env_name]} (Spec: {text})")
            continue
        environ[env_name] = text
        applied.append(f"{env_name}={text}")

    on_purpose = [f"{k} ({UNMAPPED_ON_PURPOSE[k]})" for k in sorted(spec) if k in UNMAPPED_ON_PURPOSE]
    on_purpose += [f"{k} (Huelle zurueckgebaut, Gewicht 0)" for k in sorted(spec) if k in REMOVED_ENVELOPE_FIELDS]
    if REMOVED_ROUND_TRANSITION_LEAF_FIELD in spec:
        on_purpose.append(f"{REMOVED_ROUND_TRANSITION_LEAF_FIELD} (Blatt-Variante B zurueckgebaut, 0)")
    on_purpose += [f"{k} (ausgebautes Altfeld, ohne Wirkung)" for k in sorted(spec) if k in REMOVED_SEARCH_FIELDS]
    unknown = sorted(k for k in spec
                     if k not in SPEC_TO_ENV and k not in OLDER_WHEEL_ENV and k not in UNMAPPED_ON_PURPOSE and k not in REMOVED_FIELDS)
    return {
        "gesetzt": applied,
        "ueberstimmt": overridden,
        "uebergangen": on_purpose,
        "unbekannt": unknown,
    }
