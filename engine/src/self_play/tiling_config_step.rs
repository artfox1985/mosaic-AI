//! S0 ausserhalb der Spielschleife: Tiling-Schritt nach den Spec-Feldern einer Seite (GUI und Referee).
//!
//! Anlass (Promotion g3-b18s2, `PREREG_entity_g4_experiment_plan.md` par.11 Nr. 2):
//! `tiling_value_select` (S0) wirkte nur in der vereinheitlichten Spielschleife
//! (`PlayerLoopConfig`). `py.rs::ai_tiling_step` (GUI) und der Referee
//! (`referee.rs`) lasen das Feld nicht, die GUI spielte also fuer einen Champion
//! mit S0 ein anderes Tiling als in den Arenen gemessen. Beide rufen jetzt DIESE
//! Funktion; sie ist der einzige Ort, der S0 fuer sie entscheidet.
//!
//! Default (Feld 0) heisst: ein Aufruf des Bestandspfads, den der Aufrufer ohnehin
//! nutzt. Wer S0 nicht will, ruft diese Funktion gar nicht erst (siehe
//! [`s0_applies`]), der 2D-Pfad bleibt dadurch bitgleich.

use super::*;

/// Gilt S0 fuer diesen Zustand? Wie in `game_loop.rs` (Arena-Pfad): Netzseite,
/// Feld gesetzt, Runde 1-4. Runde 5 bleibt Bestand.
pub(crate) fn s0_applies(cfg: &crate::net_mcts::SearchConfig, net: Option<&Net>, state: &GameState) -> bool {
    net.is_some() && cfg.tiling_value_select && (1..=4).contains(&state.round_number)
}

/// Gilt SR5 (`round5_tiling_enumeration`) fuer diesen Zustand? Dasselbe Tor wie im
/// Arena-Pfad (`tiling_step.rs`): Feld gesetzt, ab Runde 5, kein Netz noetig. Der Schritt
/// selbst ist [`resolve_tiling_step_round5_enumeration`].
pub(crate) fn round5_enumeration_applies(cfg: &crate::net_mcts::SearchConfig, state: &GameState) -> bool {
    cfg.round5_tiling_enumeration && state.round_number >= 5
}

/// S0-Schritt fuer `pi`. Nur aufrufen, wenn [`s0_applies`] gilt. Ohne
/// Bestandsvergleich (`compare_stock` false): der Vergleich ist reine Diagnose
/// der Arena und entscheidet nie.
pub(crate) fn resolve_tiling_step_s0(
    state: &GameState,
    pi: usize,
    net: &Net,
    cfg: &crate::net_mcts::SearchConfig,
    envelope: &crate::envelope::EnvelopeTilingParams,
) -> TilingStep {
    resolve_tiling_step_value_select(
        state, pi, net, envelope, cfg.heuristic_variant, cfg.net_tiling_tiebreak, false,
    )
    .0
}
