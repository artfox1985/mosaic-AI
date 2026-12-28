//! Record-Feld `deviation` der Weg-C-Abweichung.

use super::*;

/// Stelle eines Halbzugs in der Partie (K3, `PREREG_entity_deviation_excursion_benefit.md` par.9). `move_number`: 1-basiert,
/// nur echte Drafting-Entscheide, beide Spieler zusammen; `round_index`:
/// Drafting-Entscheid innerhalb der Runde, 1-basiert, beide Spieler.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct MoveSite {
    pub(super) move_number: u64,
    pub(super) round: u32,
    pub(super) round_index: u64,
}

/// K3 (par.9): eine WIRKLICH gespielte Abweichung (Weg C). `record_index` = Zahl der Records VOR dem abweichenden
/// Entscheid, also der Index seines eigenen Records.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct DeviationSite {
    pub(super) source: &'static str,
    pub(super) site: MoveSite,
    pub(super) player: usize,
    pub(super) record_index: usize,
    /// Zahl der Neuziehungen der Weg-C-Stelle (`MOSAIC_DEVIATE_MIN_LEGAL`);
    /// `None` bei Knopf aus, dann fehlt das Feld im Record
    /// (Bestand byte-gleich).
    pub(super) redraws: Option<u32>,
}

/// Record-Feld `deviation` fuer den Record mit Index `i` (K3, par.9). `rel`:
/// -1 vor dem abweichenden Entscheid, 0 sein Record, +1 danach.
pub(super) fn deviation_field(dev: &DeviationSite, i: usize) -> Value {
    let rel: i64 = match i.cmp(&dev.record_index) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    };
    let mut v = json!({
        "source": dev.source,
        "move": dev.site.move_number,
        "round": dev.site.round,
        "index": dev.site.round_index,
        "player": dev.player,
        "rel": rel,
    });
    if let Some(n) = dev.redraws {
        v["redraws"] = json!(n);
    }
    v
}
