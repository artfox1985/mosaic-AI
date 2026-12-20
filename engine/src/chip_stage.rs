//! S3 des Netz-Tilings: Eingangsblock "offene Chip-Stufe"
//! (`evaluations/PREREG_entity_net_tiling.md` par.4i-h-7, BAU-STAND S3).
//!
//! GEBAUT, vom Bestand NICHT gelesen: ein Modell bekommt den Block nur, wenn seine
//! Flach-Breite genau eine bekannte Breite plus [`CHIP_STAGE_VALUES`] ist
//! ([`chip_stage_base_width`]); jede heutige Breite bleibt Wert fuer Wert unveraendert.
//!
//! # Warum eine Funktion mit Stufe statt Zustand allein
//!
//! Die offene Stufe (gewaehlte Reihe, bisher genommene Chip-Arten) gibt es im
//! `GameState` nicht: ein Chips-Schritt ist dort EINE Aktion (`TilingStep::Chips`,
//! `UseChips`). Die Stufe ist daher ein Zusatzargument des Merkmalsbaus
//! ([`ChipStageView`], `features::features_for_layout_with_chip_stage`), das die
//! gefuehrte Suche pro Teilschritt mitgibt. Ohne Stufe (Suchpfad heute,
//! `features_for_layout`) kodiert der Block nur die Hand: Reihe und genommene Arten
//! sind 0.
//!
//! # Layout (36 Werte, GANZ HINTEN)
//!
//! | Index | Inhalt |
//! |---|---|
//! | 0-5 | gewaehlte Reihe, One-hot (Musterreihe 0..5), ohne Stufe 0 |
//! | 6-20 | bisher genommene Chip-Arten, 15 Zaehler (`features::bonus_chip_kind_from_sig`), je / 2 |
//! | 21-35 | Chip-Arten der Hand des Entscheiders, 15 Zaehler, je / 2 |
//!
//! Normierung / 2: jede Art kommt im Vorrat hoechstens zweimal vor
//! (`chip_memory::full_pool_kind_counts`, Test unten), ein Zaehler ist also
//! 0, 0,5 oder 1. Die Hand-Zaehler ersetzen fuer diese Stufe die farbgemischten
//! Chip-Farbzaehler des Basisvektors (ein Zweifarben-Chip zaehlt dort in beiden
//! Farben); die Basiswerte bleiben unberuehrt. Sicht: nur die EIGENE Hand und
//! eigene Auswahl, nichts Verdecktes.
//!
//! # Breiten
//!
//! Der Block steht hinter allen anderen Bloecken. Mit der offenen
//! Rundenabrechnung (`margin_booked.rs`, auch "ganz hinten", Spalten werden von
//! `entity_infer::margin_now_from_flat` und `input_rescale` an der Modellbreite
//! gelesen) ist er NICHT kombinierbar: solche Breiten erkennt
//! [`chip_stage_base_width`] nicht (None), ein Modell damit bekommt den Block
//! nicht. Die Python-Seite bricht beim Zusammentreffen der Knoepfe ab.

use crate::features::{bonus_chip_kind_from_sig, BONUS_CHIP_KINDS};
use crate::state::GameState;

/// Musterreihen (One-hot).
pub const CHIP_STAGE_ROWS: usize = 6;
/// Breite des Blocks (36).
pub const CHIP_STAGE_VALUES: usize = CHIP_STAGE_ROWS + 2 * BONUS_CHIP_KINDS;
/// Erste Stelle der Reihen-One-hot.
pub const ROW_OFFSET: usize = 0;
/// Erste Stelle der genommenen Chip-Arten.
pub const TAKEN_OFFSET: usize = CHIP_STAGE_ROWS;
/// Erste Stelle der Hand-Chip-Arten.
pub const HAND_OFFSET: usize = CHIP_STAGE_ROWS + BONUS_CHIP_KINDS;
/// Teiler der Zaehler (hoechstens 2 je Art im Vorrat).
pub const KIND_NORM: f32 = 2.0;

const _: () = assert!(CHIP_STAGE_VALUES == 36, "Layout im Modulkopf nachziehen");

/// Offene Chip-Stufe eines Entscheiders: gewaehlte Reihe und bisher genommene
/// Chip-Arten (Arten 0..15, Reihenfolge egal).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChipStageView<'a> {
    /// Spieler, dessen Hand und Auswahl der Block zeigt.
    pub pi: usize,
    /// Gewaehlte Musterreihe (0..5).
    pub row: usize,
    /// Bisher genommene Chip-Arten.
    pub taken: &'a [usize],
}

/// Die 36 Werte. `stage = None`: nur die Hand des Spielers am Zug.
pub fn chip_stage_values(state: &GameState, stage: Option<ChipStageView<'_>>) -> [f32; CHIP_STAGE_VALUES] {
    let mut out = [0f32; CHIP_STAGE_VALUES];
    let pi = stage.map_or(state.current_player, |s| s.pi).min(state.players.len().saturating_sub(1));
    for chip in &state.players[pi].bonus_chips {
        if let Some(k) = bonus_chip_kind_from_sig(crate::round_end::chip_sig(chip)) {
            out[HAND_OFFSET + k] += 1.0 / KIND_NORM;
        }
    }
    if let Some(s) = stage {
        if s.row < CHIP_STAGE_ROWS {
            out[ROW_OFFSET + s.row] = 1.0;
        }
        for &k in s.taken {
            if k < BONUS_CHIP_KINDS {
                out[TAKEN_OFFSET + k] += 1.0 / KIND_NORM;
            }
        }
    }
    out
}

/// Ist `w` eine Flach-Breite, die heute ein Modell tragen kann (Bestandsbreite
/// oder Breite der S4-Variante ohne Loeser-Werte)?
fn is_known_width(w: usize) -> bool {
    crate::features::solver_free_legacy_width(w).is_some()
        || crate::pending_stage::flat_blocks(w).built_width() == w
}

/// Ist `flat_width` eine bekannte Breite plus [`CHIP_STAGE_VALUES`], so die
/// bekannte Breite, sonst `None`. Eine bereits bekannte Breite hat Vorrang
/// (bleibt `None`, Bestand bitgleich); Breiten mit der offenen
/// Rundenabrechnung werden nicht erkannt (Modulkopf).
pub fn chip_stage_base_width(flat_width: usize) -> Option<usize> {
    let base = flat_width.checked_sub(CHIP_STAGE_VALUES)?;
    if is_known_width(flat_width) || crate::margin_booked::margin_booked_wanted_for_model(base) {
        return None;
    }
    is_known_width(base).then_some(base)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dome::BonusChip;
    use crate::state::setup_new_game;
    use crate::tile::TileColor::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn state() -> GameState {
        let mut rng = StdRng::seed_from_u64(3);
        let mut s = setup_new_game(["A".into(), "B".into()], 0, &mut rng);
        s.current_player = 1;
        s.players[1].bonus_chips = vec![
            BonusChip { chip_id: 0, colors: vec![Rot] },
            BonusChip { chip_id: 1, colors: vec![Rot] },
            BonusChip { chip_id: 2, colors: vec![Blau, Rot] },
        ];
        s.players[0].bonus_chips = vec![BonusChip { chip_id: 3, colors: vec![Gelb] }];
        s
    }

    #[test]
    fn layout_constants_pool_norm_and_widths() {
        assert_eq!((ROW_OFFSET, TAKEN_OFFSET, HAND_OFFSET, CHIP_STAGE_VALUES), (0, 6, 21, 36));
        let max = crate::chip_memory::full_pool_kind_counts().iter().copied().max().unwrap();
        assert_eq!(max as f32, KIND_NORM, "KIND_NORM = groesste Zahl je Art im Vorrat");
        // --- frueher eigener Test `existing_widths_are_untouched_and_new_widths_unique` ---
        {
            let known: Vec<usize> = (0..4000).filter(|&w| is_known_width(w)).collect();
            assert!(known.contains(&888) && known.contains(&936) && known.contains(&918) && known.contains(&796));
            for &w in &known {
                assert_eq!(chip_stage_base_width(w), None, "Bestandsbreite {w}");
                // Die Breite mit Block darf keine Bestandsbreite sein (sonst verdeckt).
                assert!(!known.contains(&(w + CHIP_STAGE_VALUES)), "{w} + 36 ist selbst eine Bestandsbreite");
            }
            for (base, w) in [(888usize, 924usize), (936, 972), (918, 954), (966, 1002), (796, 832), (844, 880)] {
                assert_eq!(chip_stage_base_width(w), Some(base), "{w}");
            }
            // Mit offener Rundenabrechnung (890 + 36, 920 + 36, ...): nicht erkannt.
            for b in [890usize, 938, 920, 968, 798, 846, 828, 876] {
                assert_eq!(chip_stage_base_width(b + CHIP_STAGE_VALUES), None, "{b}");
            }
            assert_eq!(chip_stage_base_width(10), None);
            assert_eq!(chip_stage_base_width(1000), None);
        }
    }

    #[test]
    fn block_values_with_and_without_stage() {
        let s = state();
        let v = chip_stage_values(&s, None);
        // Rot (Art 2) zweimal, Blau+Rot (Art 6) einmal; Spieler 1 am Zug.
        let mut want = [0f32; 36];
        want[HAND_OFFSET + 2] = 1.0;
        want[HAND_OFFSET + 6] = 0.5;
        assert_eq!(v, want);
        // --- frueher eigener Test `block_with_stage_marks_row_taken_kinds_and_uses_the_stage_player` ---
        {
            let s = state();
            let v = chip_stage_values(&s, Some(ChipStageView { pi: 0, row: 3, taken: &[1, 1, 4] }));
            assert_eq!(v[ROW_OFFSET + 3], 1.0);
            assert_eq!(v[..6].iter().sum::<f32>(), 1.0);
            assert_eq!(v[TAKEN_OFFSET + 1], 1.0);
            assert_eq!(v[TAKEN_OFFSET + 4], 0.5);
            assert_eq!(v[HAND_OFFSET + 1], 0.5, "Hand von Spieler 0: ein Gelb");
            assert_eq!(v[HAND_OFFSET + 2], 0.0);
            // Gleiche Eingabe, gleiche Ausgabe; Reihenfolge der genommenen Arten egal.
            let w = chip_stage_values(&s, Some(ChipStageView { pi: 0, row: 3, taken: &[4, 1, 1] }));
            assert_eq!(v, w);
        }
    }

    /// Dasselbe Beispiel steht im Python-Test `tools/tests/test_chip_stage_features.py`.
    #[test]
    fn pinned_vector_for_python_mirror() {
        let s = state();
        let v = chip_stage_values(&s, Some(ChipStageView { pi: 1, row: 2, taken: &[2, 2] }));
        let mut want = [0f32; 36];
        want[2] = 1.0;
        want[TAKEN_OFFSET + 2] = 1.0;
        want[HAND_OFFSET + 2] = 1.0;
        want[HAND_OFFSET + 6] = 0.5;
        assert_eq!(v, want);
    }

    #[test]
    fn features_with_block_extend_the_unchanged_base_vector() {
        use crate::net::InputLayout::Flat;
        let s = state();
        let base = crate::features::features_for_layout(Flat(888), &s);
        let with = crate::features::features_for_layout(Flat(924), &s);
        assert_eq!(base.len(), 888);
        assert_eq!(with.len(), 924);
        assert_eq!(&with[..888], &base[..], "Basis Wert fuer Wert gleich");
        assert_eq!(&with[888..], &chip_stage_values(&s, None)[..]);
        // E4 darunter: 936 + 36.
        let e4 = crate::features::features_for_layout(Flat(936), &s);
        let e4s = crate::features::features_for_layout(Flat(972), &s);
        assert_eq!(&e4s[..936], &e4[..]);
        assert_eq!(&e4s[936..], &chip_stage_values(&s, None)[..]);
        // Mit Stufe.
        let st = crate::features::features_for_layout_with_chip_stage(
            Flat(924), &s, Some(ChipStageView { pi: 1, row: 2, taken: &[2] }));
        assert_eq!(&st[..888], &base[..]);
        assert_eq!(st[888 + 2], 1.0);
        // Ohne Block-Breite aendert die Stufe nichts (kein Block, gleicher Puffer).
        let no_block = crate::features::features_for_layout_with_chip_stage(
            Flat(888), &s, Some(ChipStageView { pi: 1, row: 2, taken: &[2] }));
        assert_eq!(no_block, base);
    }
}
