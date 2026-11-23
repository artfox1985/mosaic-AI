//! Optionaler Eingangsblock "pending stage" (`PREREG_ppo_entity_training.md`
//! par.8a Punkt 1c): macht die ERSTE Stufe einer zweistufigen Entscheidung im
//! Flachvektor sichtbar.
//!
//! # Warum
//!
//! Zweistufige Entscheidungen (Kuppel aus der Auslage: Platte+Slot, dann
//! Rotation; Stapelplatte: Wahl+Slot, Rueckgabe-Kopf, Rotation; Mondreihenfolge
//! Stein fuer Stein; Startsetzung in `BatchEnv`: Platte+Slot, dann Rotation)
//! bleiben zweistufig. Der Basisvektor (`features::state_to_features_direct`)
//! liest aber `pending_dome_choice`, `pending_moon_order` und
//! `pending_return_order` nicht (nur `pending_stack_draw`, features.rs:522),
//! und die Startsetzung von `BatchEnv` merkt sich ihre erste Stufe ausserhalb
//! des `GameState` (`batch_env.rs`, `GameSlot::pending_start`). Gemessen
//! (`tools/probes/hidden_stage_probe.py`,
//! `evaluations/artifacts/hidden_stage_probe_20261123.json`): der Netz-Prior
//! der Rotation ist ueber alle ersten Stufen bitgleich. Fuer die suchfreie
//! Entity-Linie wird die erste Stufe deshalb hier sichtbar gemacht.
//!
//! # Additivitaet
//!
//! KEIN Teil des 888er-Basisvertrags (`features::INPUT_SIZE`), keine neuen
//! Planes-Kanaele (`NUM_PLANES_CHANNELS` steht im Vertragshash). Der Block
//! haengt nur an, wenn das MODELL ihn per Flach-Breite verlangt, und zwar an
//! genau zwei Breiten ([`flat_blocks`]):
//!
//! | Flach-Breite | Inhalt |
//! |---|---|
//! | 888 | Basis (Bestand) |
//! | 936 | Basis + Angebots-Bedarfs-Block (E4, `supply_demand.rs`) |
//! | 888 + 151 = 1039 | Basis + dieser Block |
//! | 936 + 151 = 1087 | Basis + E4 + dieser Block |
//!
//! Jedes Bestandsmodell (888, 936) bekommt Wert fuer Wert denselben Puffer wie
//! vorher; der Block wird fuer es nicht einmal gerechnet. Weil 1039 >= 936 ist,
//! nimmt `supply_demand::supply_demand_wanted` die Breite 1039 ausdruecklich
//! aus (sonst bekaeme ein Basis+Block-Modell den E4-Block an die Stelle dieses
//! Blocks).
//!
//! # Layout (feste Breite [`PENDING_STAGE_VALUES`] = 151)
//!
//! | Index | Inhalt |
//! |---|---|
//! | 0 | Flag: Startsetzung, Rotation offen (nur `BatchEnv`, `pending_start`) |
//! | 1 | Flag: Kuppel aus der Auslage, Rotation offen (`pending_dome_choice` FromDisplay) |
//! | 2 | Flag: Stapelplatte, Rotation offen (`pending_dome_choice` FromDrawStack) |
//! | 3 | Flag: Stapelplatte, Rueckgabe-Kopf offen (`pending_return_order`) |
//! | 4 | Flag: Mondreihenfolge offen (`pending_moon_order`) |
//! | 5-32 | gewaehlte Platte (Flags 0-3): Farbmuster der 4 Felder in Grundausrichtung (Reihenfolge von `DomeTile::spaces`: oben-links, oben-rechts, unten-links, unten-rechts), je Feld 7er-One-Hot: 5 Farben (`TileColor::NORMAL`), Wild, Spezial |
//! | 33-41 | gewaehlter Slot (Flags 0-3), 3x3-One-Hot, Index `slot_row * 3 + slot_col` |
//! | 42-125 | Restplatten (Flags 2/3): die ersten 3 Eintraege der Liste, je 28 Werte Farbmuster wie oben. Flag 3: `rest_in_draw_order` (Bezugsrahmen der IDs 411..413); Flag 2: die schon entschiedene `return_order` (Index 0 = gewaehlter Kopf) |
//! | 126 | Laenge dieser Liste / 18 (`dome::NUM_DOME_TILE_DESIGNS`) |
//! | 127-130 | Mond (Flag 4): Fabrik, One-Hot ueber `factory_id` 1..4 |
//! | 131-135 | Mond: noch nicht zugeordnete Reststeine je Farbe / 4 (`TILES_PER_SMALL_FACTORY`) |
//! | 136-150 | Mond: bereits gewaehlte Steine, oberster zuerst, bis 3 Positionen x 5-Farben-One-Hot |
//!
//! Ausserhalb einer offenen Zwischenstufe sind alle 151 Werte 0.
//!
//! # Sicht (CLAUDE.md "Symmetrische Defekte", `docs/architecture_reference.md`)
//!
//! Keine Mischstelle, kein RNG. Der Block zeigt nur, was der ENTSCHEIDER selbst
//! gewaehlt hat oder offen sieht: die Auslage ist offen; die Vorderseiten der
//! gezogenen Stapelplatten sind aufgedeckt, sobald er aufhoert zu ziehen
//! (docs/engine_manual.md Abschnitt 4A: "When you stop drawing, the fronts are
//! turned up"), und alle Zwischenstufen nach `ChooseDrawStackSlot` liegen
//! danach; die Rueckgabe-Reihenfolge ist seine eigene Wahl (dem Gegner
//! verborgen, aber der Block steht im Ego-Vektor des Entscheiders); die
//! Mond-Reststeine lagen offen auf der Sonnenseite und sind jetzt in seiner
//! Hand. BENANNTE GRENZE: der Block kennt seinen Entscheider nicht (die
//! Pending-Felder tragen keinen Spieler); er beschreibt die Stufe des Spielers
//! `state.current_player`, denn zwischen zwei Stufen faellt kein
//! `switch_player()`. Ein Aufrufer, der `current_player` kuenstlich dreht
//! (Gegner-Pass der Suche, `net_mcts.rs` "flipped"), zeigt dem Gegner-Blick
//! dieselbe Stufe -- bei einem Netz mit diesem Block in der Suche waere das
//! zu bedenken (heute faehrt kein solches Netz in der Suche).

use crate::dome::{DomeTile, SpaceType, NUM_DOME_TILE_DESIGNS};
use crate::moves::PendingDomeChoice;
use crate::state::{GameState, TILES_PER_SMALL_FACTORY};
use crate::tile::TileColor;

/// Zahl der Stufen-Flags (Indizes 0-4).
pub const PENDING_STAGE_FLAGS: usize = 5;
/// Kategorien je Feld einer Platte: 5 Farben, Wild, Spezial.
pub const PLATE_CELL_CATEGORIES: usize = 7;
/// Werte je Plattenmuster (4 Felder x 7).
pub const PLATE_PATTERN_VALUES: usize = 4 * PLATE_CELL_CATEGORIES;
/// Slots des 3x3-Kuppelrasters.
pub const DOME_SLOT_VALUES: usize = 9;
/// Restplatten-Positionen im Block = Kandidaten des Rueckgabeknotens
/// (`self_play::RETURN_ORDER_MAX_PERMUTED`, game.rs `return_first_candidates`).
pub const REST_PLATE_POSITIONS: usize = 3;
/// Positionen der bereits gewaehlten Mondsteine (eine kleine Fabrik hat 4
/// Steine, mindestens einer geht in die Musterreihe).
pub const MOON_TOP_DOWN_POSITIONS: usize = TILES_PER_SMALL_FACTORY - 1;

pub const FLAG_START_ROTATION: usize = 0;
pub const FLAG_DOME_ROTATION_FROM_DISPLAY: usize = 1;
pub const FLAG_DOME_ROTATION_FROM_STACK: usize = 2;
pub const FLAG_RETURN_ORDER: usize = 3;
pub const FLAG_MOON_ORDER: usize = 4;

pub const PLATE_PATTERN_OFFSET: usize = PENDING_STAGE_FLAGS;
pub const PLATE_SLOT_OFFSET: usize = PLATE_PATTERN_OFFSET + PLATE_PATTERN_VALUES;
pub const REST_PLATES_OFFSET: usize = PLATE_SLOT_OFFSET + DOME_SLOT_VALUES;
pub const REST_COUNT_OFFSET: usize = REST_PLATES_OFFSET + REST_PLATE_POSITIONS * PLATE_PATTERN_VALUES;
pub const MOON_FACTORY_OFFSET: usize = REST_COUNT_OFFSET + 1;
pub const MOON_REMAINING_OFFSET: usize = MOON_FACTORY_OFFSET + crate::state::NUM_SMALL_FACTORIES;
pub const MOON_TOP_DOWN_OFFSET: usize = MOON_REMAINING_OFFSET + 5;

/// Breite des Blocks (151).
pub const PENDING_STAGE_VALUES: usize = MOON_TOP_DOWN_OFFSET + MOON_TOP_DOWN_POSITIONS * 5;

/// Flach-Breite eines Modells mit Basis + diesem Block (888 + 151 = 1039).
pub const PENDING_STAGE_ONLY_INPUT_SIZE: usize = crate::features::INPUT_SIZE + PENDING_STAGE_VALUES;
/// Flach-Breite eines Modells mit Basis + E4 + diesem Block (936 + 151 = 1087).
pub const PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE: usize =
    crate::supply_demand::SUPPLY_DEMAND_INPUT_SIZE + PENDING_STAGE_VALUES;

const _: () = assert!(PENDING_STAGE_VALUES == 151, "Layout im Modulkopf nachziehen");

/// Startsetzung nach Stufe 1, wie `BatchEnv` sie haelt (nicht im `GameState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingStartChoice {
    pub tile_id: usize,
    pub slot_row: usize,
    pub slot_col: usize,
}

/// Welche Zusatzbloecke eine Flach-Breite verlangt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlatBlocks {
    pub supply_demand: bool,
    pub pending_stage: bool,
}

impl FlatBlocks {
    /// Laenge des Puffers, den der Bauer fuer diese Bloecke liefert.
    pub fn built_width(self) -> usize {
        crate::features::INPUT_SIZE
            + if self.supply_demand { crate::supply_demand::SUPPLY_DEMAND_VALUES } else { 0 }
            + if self.pending_stage { PENDING_STAGE_VALUES } else { 0 }
    }
}

/// Verlangt ein Modell mit dieser Flach-Breite den Block? Nur an den zwei
/// exakten Breiten 1039 und 1087 (kein `>=`: ein angeschnittener Block waere
/// eine erfundene Sicht).
pub fn pending_stage_wanted(flat_width: usize) -> bool {
    flat_width == PENDING_STAGE_ONLY_INPUT_SIZE || flat_width == PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE
}

/// Zusatzbloecke einer Modell-Flachbreite (Reihenfolge im Puffer: Basis, E4,
/// dieser Block).
pub fn flat_blocks(flat_width: usize) -> FlatBlocks {
    FlatBlocks {
        supply_demand: crate::supply_demand::supply_demand_wanted(flat_width),
        pending_stage: pending_stage_wanted(flat_width),
    }
}

fn cell_category(space_type: SpaceType, color: Option<TileColor>) -> Option<usize> {
    match space_type {
        SpaceType::Wild => Some(5),
        SpaceType::Special => Some(6),
        SpaceType::Normal => color.and_then(|c| TileColor::NORMAL.iter().position(|x| *x == c)),
    }
}

fn write_pattern(out: &mut [f32], offset: usize, tile: &DomeTile) {
    for (i, sp) in tile.spaces.iter().take(4).enumerate() {
        if let Some(k) = cell_category(sp.space_type, sp.required_color) {
            out[offset + i * PLATE_CELL_CATEGORIES + k] = 1.0;
        }
    }
}

fn write_slot(out: &mut [f32], slot_row: usize, slot_col: usize) {
    if slot_row < 3 && slot_col < 3 {
        out[PLATE_SLOT_OFFSET + slot_row * 3 + slot_col] = 1.0;
    }
}

/// Platte zu einer `tile_id` unter den offenen Platten des Entscheiders:
/// erst die gezogenen Stapelplatten, dann die Auslage.
fn visible_tile(state: &GameState, tile_id: usize) -> Option<&DomeTile> {
    state
        .pending_stack_draw
        .iter()
        .find(|t| t.tile_id == tile_id)
        .or_else(|| state.dome_display.iter().find(|t| t.tile_id == tile_id))
}

fn write_rest_plates(out: &mut [f32], state: &GameState, ids: &[usize]) {
    for (k, id) in ids.iter().take(REST_PLATE_POSITIONS).enumerate() {
        if let Some(t) = visible_tile(state, *id) {
            write_pattern(out, REST_PLATES_OFFSET + k * PLATE_PATTERN_VALUES, t);
        }
    }
    out[REST_COUNT_OFFSET] = ids.len() as f32 / NUM_DOME_TILE_DESIGNS as f32;
}

fn color_index(c: TileColor) -> Option<usize> {
    TileColor::NORMAL.iter().position(|x| *x == c)
}

/// Der Block. Immer genau [`PENDING_STAGE_VALUES`] Werte. `start` ist die
/// erste Stufe der `BatchEnv`-Startsetzung (`None` im Suchpfad, wo die
/// Startsetzung EIN Entscheid ist, `net_mcts.rs::search_start_placement`).
/// Rangfolge wie `game::drafting_actions_unpinned`: Mond vor Rueckgabe vor
/// Rotation (dort schliessen sich die Felder gegenseitig aus bzw. die
/// spaetere Stufe gilt).
pub fn pending_stage_values(state: &GameState, start: Option<PendingStartChoice>) -> Vec<f32> {
    let mut out = vec![0.0f32; PENDING_STAGE_VALUES];
    if let Some(s) = start {
        out[FLAG_START_ROTATION] = 1.0;
        if let Some(t) = state.dome_display.iter().find(|t| t.tile_id == s.tile_id) {
            write_pattern(&mut out, PLATE_PATTERN_OFFSET, t);
        }
        write_slot(&mut out, s.slot_row, s.slot_col);
        return out;
    }
    if let Some(p) = &state.pending_moon_order {
        out[FLAG_MOON_ORDER] = 1.0;
        if (1..=crate::state::NUM_SMALL_FACTORIES).contains(&p.factory_id) {
            out[MOON_FACTORY_OFFSET + p.factory_id - 1] = 1.0;
        }
        for c in &p.remaining {
            if let Some(i) = color_index(*c) {
                out[MOON_REMAINING_OFFSET + i] += 1.0 / TILES_PER_SMALL_FACTORY as f32;
            }
        }
        for (k, c) in p.top_down.iter().take(MOON_TOP_DOWN_POSITIONS).enumerate() {
            if let Some(i) = color_index(*c) {
                out[MOON_TOP_DOWN_OFFSET + k * 5 + i] = 1.0;
            }
        }
        return out;
    }
    if let Some(p) = &state.pending_return_order {
        out[FLAG_RETURN_ORDER] = 1.0;
        if let Some(t) = visible_tile(state, p.chosen_id) {
            write_pattern(&mut out, PLATE_PATTERN_OFFSET, t);
        }
        write_slot(&mut out, p.slot_row, p.slot_col);
        write_rest_plates(&mut out, state, &p.rest_in_draw_order);
        return out;
    }
    match &state.pending_dome_choice {
        Some(PendingDomeChoice::FromDisplay { dome_tile_id, slot_row, slot_col }) => {
            out[FLAG_DOME_ROTATION_FROM_DISPLAY] = 1.0;
            if let Some(t) = state.dome_display.iter().find(|t| t.tile_id == *dome_tile_id) {
                write_pattern(&mut out, PLATE_PATTERN_OFFSET, t);
            }
            write_slot(&mut out, *slot_row, *slot_col);
        }
        Some(PendingDomeChoice::FromDrawStack { chosen_id, slot_row, slot_col, return_order }) => {
            out[FLAG_DOME_ROTATION_FROM_STACK] = 1.0;
            if let Some(t) = visible_tile(state, *chosen_id) {
                write_pattern(&mut out, PLATE_PATTERN_OFFSET, t);
            }
            write_slot(&mut out, *slot_row, *slot_col);
            write_rest_plates(&mut out, state, return_order);
        }
        None => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_and_layout() {
        assert_eq!(PENDING_STAGE_VALUES, 151);
        assert_eq!(PENDING_STAGE_ONLY_INPUT_SIZE, 1039);
        assert_eq!(PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE, 1087);
        assert_eq!(REST_PLATE_POSITIONS, crate::self_play::RETURN_ORDER_MAX_PERMUTED);
        let none = FlatBlocks { supply_demand: false, pending_stage: false };
        assert_eq!(flat_blocks(crate::features::INPUT_SIZE), none);
        assert_eq!(flat_blocks(884), none);
        assert_eq!(flat_blocks(936), FlatBlocks { supply_demand: true, pending_stage: false });
        assert_eq!(flat_blocks(1039), FlatBlocks { supply_demand: false, pending_stage: true });
        assert_eq!(flat_blocks(1087), FlatBlocks { supply_demand: true, pending_stage: true });
        for w in [888usize, 936, 1039, 1087] {
            assert_eq!(flat_blocks(w).built_width(), w);
        }
    }

    #[test]
    fn fresh_state_block_is_zero() {
        use rand::rngs::StdRng;
        use rand::SeedableRng;
        let mut rng = StdRng::seed_from_u64(5);
        let ids = crate::scoring::sample_valid_scoring_ids(3, &mut rng);
        let g = crate::game::Game::start(["A".to_string(), "B".to_string()], 0, ids, &mut rng);
        assert_eq!(pending_stage_values(&g.state, None), vec![0.0; PENDING_STAGE_VALUES]);
    }

    /// Alle 18 Platten haben verschiedene Muster -- sonst waeren zwei erste
    /// Stufen mit verschiedenen Platten im Block ununterscheidbar.
    #[test]
    fn all_plate_patterns_distinct() {
        let pool = crate::dome::build_dome_tile_pool();
        let mut seen = std::collections::HashSet::new();
        for t in &pool {
            let mut v = vec![0.0f32; PENDING_STAGE_VALUES];
            write_pattern(&mut v, PLATE_PATTERN_OFFSET, t);
            let key: Vec<u8> = v.iter().map(|x| *x as u8).collect();
            assert_eq!(v.iter().filter(|x| **x == 1.0).count(), 4, "Platte {}", t.tile_id);
            assert!(seen.insert(key), "Platte {} hat ein doppeltes Muster", t.tile_id);
        }
        assert_eq!(seen.len(), NUM_DOME_TILE_DESIGNS);
    }
}
