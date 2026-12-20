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

