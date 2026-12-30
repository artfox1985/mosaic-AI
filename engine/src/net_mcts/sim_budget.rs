//! Simulationsbudgets je Runde und Runde-5-Loeser-Anbindung (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

/// Das Runde-5-Tor der Netz-Sucheinstiege (`PREREG_r5_net_vs_solver.md`
/// par.2): `true` = der Expectiminimax-Loeser (`round5.rs`) entscheidet diesen
/// Drafting-Zug, `false` = die Netzsuche laeuft wie in Runde 1-4.
///
/// Bis 2026-09-26 stand hier an fuenf Stellen `round5::applies(state) &&
/// round5::net_solver_enabled()` -- ein prozessweiter OnceLock, der in einer
/// Arena auf beide Seiten wirkte. Jetzt liest jede Seite ihr eigenes Feld
/// [`SearchConfig::r5_net_solver`]; dessen Env-Default ist derselbe OnceLock,
/// eine Seite ohne Spec-Feld verhaelt sich also wie vorher.
pub(crate) fn r5_solver_takes_over(state: &GameState, search_config: &SearchConfig) -> bool {
    search_config.r5_net_solver && crate::round5::applies(state)
}

/// Warntext, wenn eine Spec `r5_net_sims` setzt, die Seite in Runde 5 aber
/// den Loeser nutzt (`r5_net_solver` an) -- dann ist das Feld wirkungslos
/// (Code-Review 2026-10-02 Befund 22a, siehe [`r5_adjusted_base_sims`]).
pub(crate) fn r5_net_sims_ineffective_warning(
    path: &str,
    r5_net_sims: Option<u32>,
    r5_net_solver: bool,
) -> Option<String> {
    match r5_net_sims {
        Some(n) if r5_net_solver => Some(format!(
            "⚠️  Spec-Datei {path}: 'r5_net_sims' = {n} ist WIRKUNGSLOS, weil r5_net_solver an ist              (Spec-Feld fehlt oder 1, bzw. MOSAIC_R5_NET_SOLVER) -- in Runde 5 entscheidet der              Loeser. Fuer Netzsuche in Runde 5 'r5_net_solver': 0 setzen."
        )),
        _ => None,
    }
}

/// Basis-Sims einer Netz-Entscheidung DIESER Seite
/// (`PREREG_r5_net_vs_solver.md` par.5b, Feld [`SearchConfig::r5_net_sims`]):
/// in Runde 5 (`round5::applies`), wenn die NETZSUCHE dort spielt
/// (`r5_net_solver == false`) und das Feld gesetzt ist, dessen Wert; sonst
/// `base_sims` unveraendert. Bei ungesetztem Feld (Default) ist das immer
/// `base_sims` -- kein weiterer Zustands- oder RNG-Zugriff, byte-identisch.
pub(crate) fn r5_adjusted_base_sims(state: &GameState, base_sims: u32, search_config: &SearchConfig) -> u32 {
    match search_config.r5_net_sims {
        Some(n) if !search_config.r5_net_solver && crate::round5::applies(state) => n,
        _ => base_sims,
    }
}

/// Basis-Sims einer Netz-Entscheidung DIESER Seite mit beiden Rundenfeldern
/// (`PREREG_entity_search_generations.md` par.4d, Feld
/// [`SearchConfig::round_net_sims`]): im Drafting der Runden 1-4 der Wert der
/// Runde, wenn das Feld gesetzt ist; sonst (Runde 5, andere Phase, Feld
/// ungesetzt) [`r5_adjusted_base_sims`] unveraendert. Bei ungesetztem Feld
/// also exakt der Bestand, ohne weiteren Zustands- oder RNG-Zugriff.
///
/// Arm R2 (par.4d, Feld [`SearchConfig::node_kind_net_sims`]): ist es gesetzt,
/// gilt im Drafting der Runden 1-4 statt des Rundenwerts der Wert der
/// Knotenart ([`node_kind_of`] ueber `drafting_actions(state)`, also dieselbe
/// Liste, die die Suche an der Wurzel sieht). Es hat Vorrang vor
/// `round_net_sims`; ungesetzt wird `drafting_actions` nicht aufgerufen.
/// Auf das Ergebnis kommt der Faktor der Runde ([`scale_sims_for_round`], Bestand 1),
/// dann der des Zufallsknotens ([`scale_sims_for_hidden_chips`], Bestand 1).
pub(crate) fn round_adjusted_base_sims(state: &GameState, base_sims: u32, search_config: &SearchConfig) -> u32 {
    if state.phase == Phase::Drafting && (1..=4).contains(&state.round_number) {
        let base = if let Some(per_kind) = search_config.node_kind_net_sims {
            per_kind.get(node_kind_of(&drafting_actions(state)))
        } else if let Some(per_round) = search_config.round_net_sims {
            per_round[(state.round_number - 1) as usize]
        } else {
            base_sims
        };
        let base = scale_sims_for_round(state.round_number as u32, base, search_config);
        return scale_sims_for_hidden_chips(state, base, search_config);
    }
    scale_sims_for_hidden_chips(state, r5_adjusted_base_sims(state, base_sims, search_config), search_config)
}

/// Basis-Sims eines PCR-BILLIGZUGS DIESER Seite (`pcr_decide_full` ==
/// `Some(false)`; im Wert-Schwarm `self_play.py --value-only` jeder echte
/// Entscheid, dort ist `pcr_cheap_sims` = `--sims`).
///
/// Feld [`SearchConfig::pcr_cheap_node_kinds`] aus (Default): `pcr_cheap_sims`
/// an jedem Knoten, ohne Zustandszugriff -- exakt der Bestand.
///
/// Feld an (`PREREG_entity_search_generations.md` par.6b Nachtrag): dieselbe
/// Zuteilung wie [`round_adjusted_base_sims`], nur mit dem Billig-Budget als
/// Hauptentscheid:
///
/// | Lage                                   | Basis-Sims                         |
/// |----------------------------------------|------------------------------------|
/// | Drafting R1-4, Knotenart `main`        | `pcr_cheap_sims`                   |
/// | Drafting R1-4, uebrige Knotenarten     | ihr Wert aus `node_kind_net_sims`  |
/// | Drafting R1-4, `node_kind_net_sims` fehlt | `pcr_cheap_sims`                |
/// | Runde 5 mit Netzsuche                  | `r5_net_sims`, sonst `pcr_cheap_sims` |
/// | sonst                                  | `pcr_cheap_sims`                   |
///
/// `round_net_sims` wirkt im Billigzweig auch mit Feld NICHT: es gibt dort
/// keine Knotenart, die das Billig-Budget tragen koennte, und ein Rundenwert
/// machte aus dem Billigzug eine Voll-Suche. Die Startsetzung laeuft nicht
/// ueber den PCR-Wurf ([`start_placement_base_sims`], unveraendert: `main` der
/// Spec). Die Aktionszahl-Skalierung (`net_effective_sims`) folgt wie bei
/// jeder Entscheidung beim Aufrufer.
pub(crate) fn pcr_cheap_base_sims(state: &GameState, pcr_cheap_sims: u32, search_config: &SearchConfig) -> u32 {
    if !search_config.pcr_cheap_node_kinds {
        return pcr_cheap_sims;
    }
    if state.phase == Phase::Drafting && (1..=4).contains(&state.round_number) {
        return match search_config.node_kind_net_sims {
            Some(per_kind) => {
                NodeKindSims { main: pcr_cheap_sims, ..per_kind }.get(node_kind_of(&drafting_actions(state)))
            }
            None => pcr_cheap_sims,
        };
    }
    r5_adjusted_base_sims(state, pcr_cheap_sims, search_config)
}

/// Basis-Sims der Startsetzungs-Suche DIESER Seite (par.4d): `main` aus
/// [`SearchConfig::node_kind_net_sims`], sonst der Wert von Runde 1 aus
/// [`SearchConfig::round_net_sims`], sonst `base_sims` (Bestand). Spielt die Seite Runde 1 ohne
/// Suche (`prior_player.rs`), 0.
pub(crate) fn start_placement_base_sims(base_sims: u32, search_config: &SearchConfig) -> u32 {
    if plays_prior_only(1, search_config) {
        return 0; // ohne Suche: `search_start_placement` nimmt dann den hoechsten Prior
    }
    let base = match search_config.node_kind_net_sims {
        Some(per_kind) => per_kind.main,
        None => search_config.round_net_sims.map_or(base_sims, |per_round| per_round[0]),
    };
    scale_sims_for_round(1, base, search_config).saturating_mul(search_config.chip_chance_sims_factor[0])
}

/// Groesste Sim-Zahl, die die Spec-Felder DIESER Seite ueber die Basis hinaus
/// setzen koennen (`r5_net_sims`, `round_net_sims`, `node_kind_net_sims`); 0,
/// wenn keines gesetzt ist. Nur fuer Haenger-Alarme gedacht, nicht fuer die
/// Suche selbst.
pub(crate) fn max_spec_override_sims(search_config: &SearchConfig) -> u32 {
    let rounds = search_config.round_net_sims.map_or(0, |r| r.into_iter().max().unwrap_or(0));
    let kinds = search_config.node_kind_net_sims.map_or(0, |k| NodeKind::ALL.iter().map(|&n| k.get(n)).max().unwrap_or(0));
    let early = rounds.max(kinds).saturating_mul(max_round_sims_factor(search_config));
    search_config.r5_net_sims.unwrap_or(0).max(early).saturating_mul(max_chip_chance_sims_factor(search_config))
}

/// Der Loeser-Zug DIESER SEITE, sobald [`r5_solver_takes_over`] greift
/// (`PREREG_r5_net_vs_solver.md` par.5a): Bauform und Budget aus
/// [`SearchConfig::r5_solver_iterative`] / [`SearchConfig::r5_solver_node_budget`].
///
/// Bis 2026-09-26 stand an diesen Stellen `crate::round5::choose_action(state)`.
/// Mit den Default-Feldern (`false`, `round5::node_budget()`) ruft
/// `choose_action_for_side` denselben Kern mit denselben Argumenten
/// (`round5::choose_action_inner(state, chance_nodes_enabled(), node_budget())`),
/// also byte-identisch; kein zusaetzlicher Zustands- oder RNG-Zugriff.
pub(super) fn r5_solver_action(state: &GameState, search_config: &SearchConfig) -> Option<Action> {
    crate::round5::choose_action_for_side(
        state,
        search_config.r5_solver_iterative,
        search_config.r5_solver_node_budget,
    )
}

/// Loeser-Zug plus Wurzel-Q (Gewinnwahrscheinlichkeit aus Sicht des
/// Ziehenden) fuer den Self-Play-Record-Einstieg
/// [`net_root_child_stats_policy_and_prior`].
///
/// Bestandspfad (`r5_solver_iterative == false`) wie bis 2026-09-26: ZUERST der
/// Zug ueber den Loeser, DANN der Wurzelwert aus einem zweiten Lauf
/// `choose_action_with_analysis` (Begruendung siehe dort am Aufrufer). Mit
/// Default-Budget dieselben Aufrufe in derselben Reihenfolge.
///
/// Iterativ: EIN Lauf liefert beides -- der Wurzelwert gehoert dann genau zum
/// gespielten Zug, und ein zweiter Lauf mit bis zu 2000 Knoten waere doppelte
/// Rechenzeit fuer eine Metadatenzahl.
pub(super) fn r5_solver_action_and_root_q(state: &GameState, search_config: &SearchConfig) -> (Option<Action>, Option<f64>) {
    if search_config.r5_solver_iterative {
        let out = crate::round5::choose_action_iterative(state, search_config.r5_solver_node_budget);
        let root_q = out.as_ref().map(|o| crate::round5::margin_to_win_prob(o.value));
        return (out.map(|o| o.action), root_q);
    }
    let chosen = r5_solver_action(state, search_config);
    let root_q = crate::round5::choose_action_with_analysis_for_side(state, false, search_config.r5_solver_node_budget)
        .1
        .get("moves")
        .and_then(|m| m.as_array())
        .and_then(|moves| moves.iter().find(|mv| mv.get("chosen").and_then(Value::as_bool) == Some(true)))
        .and_then(|mv| mv.get("mcts_q"))
        .and_then(Value::as_f64);
    (chosen, root_q)
}
