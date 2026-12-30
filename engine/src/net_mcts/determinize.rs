//! Determinisierung verdeckter Information und Wald-Aggregation (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

/// Wurzel-Determinisierung (Nutzer-Vorschlag, 2026-07-20 -- Ersatz für die
/// frühere In-Tree-Neumischung bei jedem simulierten `DrawStackPeek`, ausgebaut
/// 2026-12-30): statt bei JEDEM simulierten Peek/Chip-Reveal neu zu mischen
/// (gemessen schlechter, 17 % -> 9 % Siege bei 150 Sims, also MEHR
/// Such-Varianz als Bias-Korrektur -- und für den
/// Kuppelstapel-Fall ohnehin irrelevant, siehe Bindungs-Check: der
/// Value-Head sieht `pending_stack_draw` architektonisch nie), wird hier
/// EINMAL pro Zugsuche (`build_net_tree`s Wurzel-Erzeugung) eine plausible,
/// fixierte "Stichwelt" gezogen -- `dome_tile_pool` UND die noch
/// unaufgedeckten Bonuschips (`bonus_chip_pool` + noch nicht enthüllte
/// Fabrik-Chips) werden einmalig neu gemischt, danach läuft die GESAMTE
/// Suche deterministisch auf dieser einen Welt. Kein zusätzliches
/// In-Tree-Rauschen (jeder Knoten bleibt intern konsistent) -- nur der
/// klassische, weit mildere Determinisierungs-Fehler (die Suche vertraut
/// EINER plausiblen Stichprobe statt der echten, aber unbekannten Welt).
/// Anders als beim Kuppelstapel (bewiesen irrelevant) sieht der Value-Head
/// aufgedeckte Bonuschip-Werte tatsächlich als Feature (`features.rs`,
/// `bonus_chip_revealed`) -- hier könnte Orakel-Wissen also durchaus
/// greifen.
///
/// GETESTET (2026-07-20, v9b_domeonly + Struktur-Fixes + Floor-Shaping
/// W=0.3, 150 Sims, n=100, KEIN Early-Stop): 12:88 (12% Siege), Score 19.2
/// vs. 40.5, Floor 19.2 vs. 13.7 -- KEINE Verbesserung ggü. der Baseline
/// ohne Determinisierung (17%), tendenziell sogar leicht schlechter (wenn
/// auch deutlich milder als der In-Tree-Fix, der von 17%→9% stürzte). Da
/// der Kuppelstapel-Anteil bewiesen irrelevant ist, kann die Ursache nur im
/// Bonuschip-Anteil liegen oder schlicht Stichproben-Rauschen sein (n=100,
/// ~5 Prozentpunkte liegen im selben Band wie andere Wiederholungen dieser
/// Session) -- kein separater Bonuschip-Bindungs-Check bisher gefahren.
///
/// NUTZER-ENTSCHEIDUNG (2026-07-20): TROTZDEM aktiv gelassen. Anders als
/// der In-Tree-Fix (klarer, großer Rückschritt 17%→9%, dort zu Recht
/// verworfen) ist der Effekt hier klein und im Rauschband dieser Session --
/// es geht nicht nur um gemessenen Vorteil, sondern auch um KORREKTHEIT:
/// die Suche soll kein Wissen nutzen, das ein echter Spieler nicht hat.
/// Dies ist der Minimalfix für das Orakel-Wissen-Problem (Fund 6), bewusst
/// als Standardverhalten beibehalten, unabhängig vom (unklaren) Arena-Delta.
pub const DETERMINIZE_ROOT_HIDDEN_INFO: bool = true;

/// Determinisiert den Kuppelstapel (seit 2026-09-10 nur noch den fuer den
/// Wurzelspieler UNBEKANNTEN Teil, siehe `state::determinize_dome_pool`) und
/// mischt alle noch unaufgedeckten Bonuschip-Werte
/// (Fabrik-Chips mit `!bonus_chip_revealed` + `bonus_chip_pool`) einmalig
/// neu -- siehe `DETERMINIZE_ROOT_HIDDEN_INFO`-Kommentar. Bereits
/// AUFGEDECKTE Fabrik-Chips sind öffentliches Wissen und bleiben
/// unangetastet. Gleiches Muster wie `round_transition_deep::
/// simulate_one_round`s Kuppelstapel-Determinisierung, hier auf beide
/// verdeckten Informationsquellen erweitert und auf Wurzel-Ebene (einmal
/// pro Suche) statt pro Runde angewendet.
pub(super) fn determinize_hidden_information<R: Rng + ?Sized>(state: &mut GameState, rng: &mut R) {
    // PREREG_dome_stack_information_sets.md par.7 Variante A (Korrektheits-Fix
    // 2026-09-10): NICHT mehr der ganze Stapel. Der Suchende ist
    // `state.current_player` -- beide Aufrufstellen lesen unmittelbar nach
    // diesem Aufruf `root_player = root_state.current_player`
    // (build_gumbel_tree_inner, build_net_tree). Sein eigener Rueckgabe-Block
    // bleibt darum stehen; fremde Bloecke seit K8 typtreu neu gezogen.
    let viewer = state.current_player;
    determinize_hidden_information_for(state, viewer, rng)
}

/// Rumpf von [`determinize_hidden_information`] mit EXPLIZITEM Betrachter.
///
/// Gebaut 2026-09-12 (`PREREG_start_dome_choice.md` par.9c): bei der
/// Startsetzung ist der Suchende NICHT zwingend `state.current_player` --
/// der Nicht-Starter legt zuerst (`game.rs::apply_start_placement`), waehrend
/// `current_player` schon der Startspieler ist. Wer hier `current_player`
/// nimmt, determinisiert aus der Sicht der FALSCHEN Seite. Die
/// Bestandsaufrufer gehen ueber den Wrapper darueber und sind damit
/// byte-identisch.
pub(crate) fn determinize_hidden_information_for<R: Rng + ?Sized>(
    state: &mut GameState,
    viewer: usize,
    rng: &mut R,
) {
    // Self-Play-Kostenprofil (profiling.rs, Kategorie Determinize).
    crate::profiling::selfplay_profile::timed(crate::profiling::selfplay_profile::SelfplayCat::Determinize, || {
        determinize_hidden_information_for_body(state, viewer, rng)
    })
}

fn determinize_hidden_information_for_body<R: Rng + ?Sized>(state: &mut GameState, viewer: usize, rng: &mut R) {
    crate::state::determinize_dome_pool(state, Some(viewer), rng);

    let orig_pool_len = state.bonus_chip_pool.len();
    let mut hidden_chips: Vec<crate::dome::BonusChip> = state.bonus_chip_pool.drain(..).collect();
    let unrevealed_idxs: Vec<usize> = state
        .factories
        .iter()
        .enumerate()
        .filter(|(_, f)| f.bonus_chip.is_some() && !f.bonus_chip_revealed)
        .map(|(i, _)| i)
        .collect();
    for &idx in &unrevealed_idxs {
        if let Some(chip) = state.factories[idx].bonus_chip.take() {
            hidden_chips.push(chip);
        }
    }
    hidden_chips.shuffle(rng);
    let remaining = hidden_chips.split_off(orig_pool_len.min(hidden_chips.len()));
    state.bonus_chip_pool = hidden_chips;
    for (idx, chip) in unrevealed_idxs.into_iter().zip(remaining.into_iter()) {
        state.factories[idx].bonus_chip = Some(chip);
    }
}

/// Rohe `(Action, Besuche, Q)`-Statistik der Wurzelkinder EINES Baums --
/// gelesen von [`net_root_child_stats_policy_prior_and_own`].
pub(super) fn root_child_stats_from_nodes(nodes: &[Node]) -> Vec<(Action, u32, f64)> {
    nodes[0]
        .children
        .iter()
        .filter_map(|&cid| {
            let node = &nodes[cid];
            let q = if node.visits > 0 { node.value / node.visits as f64 } else { 0.0 };
            node.action.clone().map(|a| (a, node.visits, q))
        })
        .collect()
}
