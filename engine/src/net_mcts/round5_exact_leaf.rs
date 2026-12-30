//! Runde 5, Ende des Draftings: ausgerechneter Endstand statt Netzwert (Spec-Feld `round5_exact_leaf`, Default aus;
//! `PREREG_round5_leaf_exactness.md` par.6).
//!
//! Danach folgen nur noch Legen und Endwertung, kein Zufall und kein Einfluss des Gegners. Jede Seite wird darum fuer sich
//! fertig gelegt, mit derselben Aufzaehlung und Wahl wie der Spielzug (`enumerate_round5_adaptive`,
//! `select_completion_by_final_score`), und mit den Funktionen des Spiels abgerechnet.
//!
//! NICHT `round5::player_total_exact`: dem Blattwert des Runde-5-Loesers fehlt die Strafe fuer Reihen, die erst DURCH das
//! Legen ihren Platz verlieren (`game.rs::execute_end_tiling`), er setzt Plaettchen nur gierig ein und kennt die
//! Untergrenze von 0 Punkten nicht.
//!
//! Der Knoten bekommt den Nutzen der Marge auf der Skala des Margin-Kopfs (`sigmoid(MARGIN_UTILITY_K * Marge)`,
//! Gleichstand als +-1 fuer den Halter des Startspielersteins, wie das Wertziel). Zustands-Korrekturen des Blatts
//! (Strafleisten-Term u.a.) entfallen: der Endstand enthaelt sie schon.

use super::*;

/// Endstand von `pi`, wenn er in Runde 5 so legt wie im Spiel; `None`, wenn die Aufzaehlung nichts findet.
fn final_score(state: &GameState, pi: usize) -> Option<i32> {
    let mut base = state.clone();
    base.current_player = pi;
    let (enumeration, _) = crate::self_play::enumerate_round5_adaptive(&base, pi);
    let (best, _) = crate::tiling_enumeration::select_completion_by_final_score(&enumeration.completions, pi)?;
    let done = &enumeration.completions[best].final_state;
    let mut player = done.players[pi].clone();
    crate::round_end::process_unplaceable_rows(&mut player, &mut done.tower.clone());
    let penalty = crate::round_end::score_penalty(&mut player);
    player.apply_score(penalty);
    player.apply_score(crate::scoring::calculate_end_scoring(&player, &done.scoring_tile_ids).total);
    Some(player.score)
}

/// Endstaende beider Spieler am Ende des Draftings der Runde 5.
pub(super) fn final_scores(state: &GameState) -> Option<[i32; 2]> {
    Some([final_score(state, 0)?, final_score(state, 1)?])
}

/// Wert des Endstands je Spieler, Summe 1.
pub(super) fn utility_of_margin(margin_p0: f64, tiebreak_holder: usize) -> [f64; 2] {
    let decided = if margin_p0 != 0.0 {
        margin_p0
    } else if tiebreak_holder == 0 {
        1.0
    } else {
        -1.0
    };
    let p0 = 1.0 / (1.0 + (-f64::from(crate::entity_infer::MARGIN_UTILITY_K) * decided).exp());
    [p0, 1.0 - p0]
}

/// Ersetzt die Werte des Grenzknotens; `false`, wenn kein Endstand vorliegt (der Aufrufer nimmt dann den Bestand).
/// Die Punkteprognosen (`points_forecast`) bleiben die des Netzes.
pub(super) fn apply_round5_exact_leaf(node: &mut Node) -> bool {
    let Some(scores) = final_scores(&node.state) else {
        return false;
    };
    let margin = f64::from(scores[0] - scores[1]);
    let value = utility_of_margin(margin, node.state.first_player_next_round);
    node.leaf_value = value;
    node.own_leaf_value = value;
    node.im_value = value;
    node.win_p_leaf = if value[0] > 0.5 { [1.0, 0.0] } else { [0.0, 1.0] };
    if node.margin_leaf.is_some() {
        node.margin_leaf = Some(MarginMomentsLeaf { m1: [margin, -margin], m2: [margin * margin; 2] });
    }
    let mover = node.state.current_player;
    node.raw_value = Some((2.0 * value[mover] - 1.0) as f32);
    node.other_raw_value = Some((2.0 * value[1 - mover] - 1.0) as f32);
    true
}
