//! Stichprobe beim Rundenübergang (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Bewertet den Rundenübergang `round_before -> round_before+1` per
/// mehrstufigem Chance-Node-Sampling (siehe `round_transition.rs`/
/// `round_transition_deep.rs`) -- gemeinsame Logik für `play_net_self_play_game`
/// (Netz entscheidet UND bewertet) und `play_one_game` (Heuristik entscheidet,
/// Netz bewertet NUR die Übergänge zusätzlich, siehe dortiger Aufruf).
/// Runde 4->5: exakter Freebie (`round5::exact_round5_outcome`, kein Netz-
/// Rauschen). Runde 1-3: rekursive `continue_through_round{2,3,4}`-Ketten aus
/// `round_transition_deep.rs`, additive (nicht kombinatorische) Kosten.
///
/// `pub(crate)` (statt privat) NUR wegen `PREREG_bootstrap_horizon.md`
/// Stufe 0 (2026-08-23): `lib.rs::bootstrap_horizon_stage0_probe_json`
/// nutzt exakt diese Funktion als "Anker"-Label-Pfad wieder (kein
/// Python-Reimplement der rtv-Rekursionskette) -- sonst unveraendert,
/// keine Verhaltensaenderung an bestehenden Aufrufstellen.
pub(crate) fn sample_round_transition_for_round<R: Rng + ?Sized>(
    round_before: u32,
    pre: &crate::round_transition::PreChanceState,
    net: &Net,
    rng: &mut R,
) -> [f64; 2] {
    use crate::round_transition_deep as rtd;
    match round_before {
        r if r == crate::state::NUM_ROUNDS - 1 => {
            let deadline = std::time::Instant::now() + crate::round_transition::TIME_BUDGET_TRAIN_ROUND4;
            crate::round_transition::sample_round_transition_value(
                pre,
                crate::round_transition::N_SAMPLES_TRAIN,
                |s, _rng| crate::round5::exact_round5_outcome(s),
                rng,
                deadline,
            )
        }
        3 => {
            let deadline = std::time::Instant::now() + rtd::TIME_BUDGET_TRAIN_ROUND3;
            crate::round_transition::sample_round_transition_value(
                pre,
                rtd::N_SAMPLES_TRAIN_ROUND3,
                |s, rng| rtd::continue_through_round4(net, s, rng),
                rng,
                deadline,
            )
        }
        2 => {
            let deadline = std::time::Instant::now() + rtd::TIME_BUDGET_TRAIN_ROUND2;
            crate::round_transition::sample_round_transition_value(
                pre,
                rtd::N_SAMPLES_TRAIN_ROUND2,
                |s, rng| rtd::continue_through_round3(net, s, rng),
                rng,
                deadline,
            )
        }
        1 => {
            let deadline = std::time::Instant::now() + rtd::TIME_BUDGET_TRAIN_ROUND1;
            crate::round_transition::sample_round_transition_value(
                pre,
                rtd::N_SAMPLES_TRAIN_ROUND1,
                |s, rng| rtd::continue_through_round2(net, s, rng),
                rng,
                deadline,
            )
        }
        _ => {
            // Verteidigung: sollte durch `round_before < NUM_ROUNDS` (Aufrufer-
            // Bedingung) nie erreicht werden.
            let deadline = std::time::Instant::now() + crate::round_transition::TIME_BUDGET_TRAIN;
            crate::round_transition::sample_round_transition_value(
                pre,
                crate::round_transition::N_SAMPLES_TRAIN,
                |s, _rng| crate::net_mcts::net_leaf_eval(net, s),
                rng,
                deadline,
            )
        }
    }
}
