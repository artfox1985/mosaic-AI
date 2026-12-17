//! Mond-Reihenfolge-Ziel und Hilfen dazu (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Beste Mondreihenfolge der RESTLICHEN Sun-Steine für einen Stein-Zug aus einer
/// kleinen Fabrik (factory_index 0–3). Permutiert die verbleibenden Steine
/// (max. 6 Stichproben), bewertet je Reihenfolge per `solve_round_final_score`
/// und gibt die beste als Farb-Liste zurück. `None` außerhalb des Anwendungsfalls.
pub(super) fn moon_order_target<R: Rng + ?Sized>(
    state: &GameState,
    a: &Action,
    pi: usize,
    rng: &mut R,
) -> Option<Vec<String>> {
    let m = match a {
        Action::Stone(m) => m,
        _ => return None,
    };
    if m.take.source != TakeSource::SmallFactorySun {
        return None;
    }
    let fid = m.take.factory_id?;
    let factory = state.factories.iter().find(|f| f.factory_id == fid)?;
    let color = m.take.color;
    let remaining: Vec<TileColor> = factory
        .sun_tiles
        .iter()
        .copied()
        .filter(|&t| t != color)
        .collect();
    if remaining.is_empty() {
        return None;
    }

    let mut perms = permutations(&remaining);
    if perms.len() > 6 {
        perms.shuffle(rng);
        perms.truncate(6);
    }

    let row = m.place.row_index;
    let mut best_score = i32::MIN;
    let mut best: Option<Vec<TileColor>> = None;
    for perm in perms {
        let mv = Move {
            take: TakeAction {
                source: TakeSource::SmallFactorySun,
                color,
                factory_id: Some(fid),
                moon_order: perm.clone(),
            },
            place: PlaceAction { row_index: row },
        };
        let mut g = Game { state: state.clone() };
        if g.apply_drafting(&Action::Stone(mv)).is_ok() {
            let score = solve_round_final_score(&g.state, pi);
            if score > best_score {
                best_score = score;
                best = Some(perm);
            }
        }
    }
    best.map(|p| p.iter().map(|t| t.value().to_string()).collect())
}

/// Alle Permutationen (rekursiv; nur für sehr kurze Slices genutzt, ≤ 3 Elemente).
fn permutations<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut out = Vec::new();
    for i in 0..items.len() {
        let mut rest = items.to_vec();
        let head = rest.remove(i);
        for mut p in permutations(&rest) {
            p.insert(0, head.clone());
            out.push(p);
        }
    }
    out
}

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
