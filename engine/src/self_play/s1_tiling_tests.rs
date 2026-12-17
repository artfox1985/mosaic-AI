use super::*;
use crate::features::{tiling_cell_action_id, TILING_CELL_ACTION_ID_BASE};
use crate::round_end::TilingAction;

fn place(pattern_row: usize, slot_col: usize, space_index: usize) -> TilingAction {
    TilingAction { pattern_row, slot_row: pattern_row / 2, slot_col, space_index }
}

/// argmax liest NUR die Zell-IDs der legalen Platzierungen: eine illegale
/// Zelle mit hoeherem Logit gewinnt nie; Gleichstand -> erste; NaN und
/// fehlende Logits (schmales Netz) zaehlen nicht.
#[test]
fn argmax_tiling_cell_picks_only_legal_cells() {
    let legal = vec![place(2, 0, 0), place(2, 1, 1), place(2, 2, 0)];
    let mut logits = vec![0.0f32; crate::net_mcts::NUM_ACTIONS];
    // Illegale Zelle (Reihe 2, Spalte 5) mit dem hoechsten Logit.
    logits[TILING_CELL_ACTION_ID_BASE + 2 * 6 + 5] = 100.0;
    logits[tiling_cell_action_id(1, 1, 1)] = 3.0;
    logits[tiling_cell_action_id(1, 2, 0)] = 2.0;
    assert_eq!(argmax_tiling_cell(&legal, &logits), Some(1));
    // Auch die alte Tiling-ID (274..) wird nicht gelesen.
    logits[274 + 2 * 9 + 3] = 1000.0;
    assert_eq!(argmax_tiling_cell(&legal, &logits), Some(1));
    // Gleichstand: erste in der Reihenfolge von `legal`.
    let flat = vec![0.5f32; crate::net_mcts::NUM_ACTIONS];
    assert_eq!(argmax_tiling_cell(&legal, &flat), Some(0));
    // NaN wird uebersprungen.
    let mut nan = flat.clone();
    nan[tiling_cell_action_id(1, 0, 0)] = f32::NAN;
    assert_eq!(argmax_tiling_cell(&legal, &nan), Some(1));
    // 415er-Logits: keine Zell-ID lesbar -> None (Rueckfall auf den Bestand).
    let narrow = vec![1.0f32; TILING_CELL_ACTION_ID_BASE];
    assert_eq!(argmax_tiling_cell(&legal, &narrow), None);
    assert_eq!(argmax_tiling_cell(&[], &logits), None);
}

/// Ohne Feld, in Runde 5 und mit einem Netz unter 451 Ausgaengen gibt es
/// KEINE S1-Zellwahl: der Schritt geht unveraendert durch (Bestand).
#[test]
fn s1_is_off_without_field_round5_or_narrow_net() {
    let net = Net::load_auto(crate::net::test_champion_model_path().to_str().unwrap())
        .expect("Champion-Netz fehlt (models/champion.txt)");
    let mut rng = StdRng::seed_from_u64(7);
    let mut state = crate::state::setup_new_game(["A".into(), "B".into()], 0, &mut rng);
    state.round_number = 2;
    assert!(s1_tiling_net(Some(&net), false, &state).is_none(), "ohne Feld aus");
    assert!(s1_tiling_net(None, true, &state).is_none(), "ohne Netz aus");
    let wide = crate::net_mcts::net_supports_tiling_policy(&net);
    assert_eq!(
        s1_tiling_net(Some(&net), true, &state).is_some(),
        wide,
        "mit Feld genau dann an, wenn das Tor passiert"
    );
    if !wide {
        // Bestandsnetz (415): trotz Feld kein S1.
        assert!(net.policy_width().is_some_and(|w| w < crate::net_mcts::TILING_POLICY_MIN_POLICY_WIDTH));
    }
    state.round_number = 5;
    assert!(s1_tiling_net(Some(&net), true, &state).is_none(), "Runde 5 bleibt Bestand");
    // Chip- und Endschritte gehen unveraendert und ohne S1-Entscheid durch.
    state.round_number = 2;
    let (end, d) = apply_s1_to_step(&state, state.current_player, &net, TilingStep::End);
    assert_eq!(end, TilingStep::End);
    assert!(d.is_none());
    let chips = TilingStep::Chips { row: 1, chips: vec![0] };
    let (same, d) = apply_s1_to_step(&state, state.current_player, &net, chips.clone());
    assert_eq!(same, chips);
    assert!(d.is_none());
}

#[test]
fn tiling_s1_line_format() {
    let mut stats = [[[0u32; 2]; 4]; 2];
    stats[1][2] = [5, 2];
    let line = format_tiling_s1_line([false, true], &stats);
    assert_eq!(
        line,
        "[tiling_s1] p0 s1=0 r1:0,0 r2:0,0 r3:0,0 r4:0,0 | p1 s1=1 r1:0,0 r2:0,0 r3:5,2 r4:0,0"
    );
}
