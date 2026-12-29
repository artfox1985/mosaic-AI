//! Farbzaehler der Startkachel-Heuristik (aus self_play.rs ausgelagert). Das Mond-Ziel, das hier
//! je Zug berechnet wurde, ist am 2026-12-30 entfernt: kein Netz lernte es mehr.

use super::*;

// Baustein B (zweistufiger Kuppel-Suchknoten): das frühere
// `dome_slot_rotation_target` (Klassifikations-Label für `dome_slot_head`/
// `dome_rotation_head`, Baustein A) ist entfallen -- Kachel+Slot (Stufe 1)
// und Rotation (Stufe 2) sind jetzt eigenständige `drafting_step`-Aufrufe
// (siehe `game.rs::PendingDomeChoice`) und bekommen dadurch automatisch je
// einen EIGENEN Policy-Record aus dem normalen Selfplay-Loop, ohne
// Sonderbehandlung.

// ── Startkachel-Heuristik (Port von py.rs::ai_start_tile_json) ────────────────

pub(super) fn color_index(c: TileColor) -> Option<usize> {
    TileColor::NORMAL.iter().position(|&x| x == c)
}

/// Zählt Sun-Steine je Normalfarbe über alle Fabriken + große Fabrik.
pub(super) fn sun_color_counts(state: &GameState) -> [usize; 5] {
    let mut counts = [0usize; 5];
    let mut bump = |c: TileColor| {
        if let Some(i) = color_index(c) {
            counts[i] += 1;
        }
    };
    for f in &state.factories {
        for &t in &f.sun_tiles {
            bump(t);
        }
    }
    for &t in &state.large_factory.sun_tiles {
        bump(t);
    }
    counts
}
