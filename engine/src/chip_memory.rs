//! Ast C: Chip-Gedaechtnis im Netzeingang
//! (`evaluations/PREREG_entity_search_generations.md` par.4m).
//!
//! # Was der Block zeigt
//!
//! 30 Werte in zwei Bloecken zu je 15 Chip-Arten
//! (`features::bonus_chip_kind_from_sig`, [`crate::features::BONUS_CHIP_KINDS`]):
//!
//! | Index | Inhalt |
//! |---|---|
//! | 0-14 | noch NICHT aufgedeckte Chips je Art (Vorrat plus verdeckte Fabrik-Chips der laufenden Runde), aus dem Offenen hergeleitet (`serialize::hidden_bonus_chip_kind_counts`) |
//! | 15-29 | AUSGEGEBENE Chips je Art, beide Spieler summiert (`PlayerBoard::spent_bonus_chips`), ohne Zuordnung, wer welchen Chip ausgegeben hat |
//!
//! Normierung je Art auf die Zahl dieser Art im vollen Vorrat
//! (`dome::build_bonus_chip_pool`, [`full_pool_kind_counts`]); eine Art, die im
//! Vorrat nicht vorkommt (5 der 10 Paare), steht immer auf 0. Block 2 ist aus
//! Block 1, den Haenden und dem Aufgedeckten herleitbar; er steht trotzdem
//! explizit drin (par.4m: das Netz soll die Differenz nicht selbst rechnen).
//!
//! # Sicht (CLAUDE.md "Symmetrische Defekte", `docs/architecture_reference.md`)
//!
//! Keine Mischstelle, kein RNG, keine Ego-Drehung (beide Bloecke sind fuer
//! beide Spieler gleich, der Gegner-Pass der Suche sieht denselben Block).
//! Der Block enthaelt nur, was jeder Spieler mit Gedaechtnis rechtmaessig
//! weiss: ein Chip liegt verdeckt auf seiner Fabrik und wird aufgedeckt,
//! sobald sie leer ist (docs/engine_manual.md Abschnitt 2, "Bonuschips");
//! genommen werden nur AUFGEDECKTE Chips (Abschnitt 4, Aktion D), also ist die
//! Art jedes Chips in einer Hand bei der Nahme offen gewesen (der Basisvektor
//! zeigt die Haende beider Spieler ohnehin, `features.rs` Abschnitt Spieler,
//! Chip-Farbzaehler). Ausgegeben wird nur aus der Hand; die Summe der Ausgaben
//! ist damit "alles Genommene minus Hand". Die verdeckte Menge ist "voller
//! Vorrat minus Aufgedecktes auf den Fabriken minus beide Haende minus beide
//! Ausgaben", und GENAU so wird sie seit 2026-12-20 gerechnet (nicht mehr aus
//! dem verdeckten Bestand gezaehlt). Dass die Herleitung der wahren Menge
//! gleicht, bewacht `hidden_counts_follow_from_public_information` ueber ganze
//! Zufallspartien.
//! Reihenfolge des Vorrats und Zuordnung der verdeckten Chips zu Fabriken
//! bleiben verborgen (nur Zaehler je Art). Eine Determinisierung der Suche
//! (`net_mcts.rs`, Mischen von Vorrat und verdeckten Fabrik-Chips) aendert die
//! Multimenge nicht und damit den Block nicht.
//!
//! # Additivitaet
//!
//! Kein Teil des 888er-Basisvertrags (`features::INPUT_SIZE`, Vertragshash
//! unveraendert), keine Planes-Kanaele. Wie E4 und der Zwischenstufen-Block
//! entscheidet die ENGINE an der Flach-Breite des geladenen Modells, nicht an
//! einem Knopf ([`chip_memory_wanted`], `pending_stage::flat_blocks`). Der
//! Knopf `MOSAIC_CHIP_MEMORY_FEATURES` wirkt nur in Python (Cache-Bau,
//! Training, `config.INPUT_SIZE`), Muster `MOSAIC_SUPPLY_DEMAND_FEATURES`.
//! Der Block haengt GANZ HINTEN, hinter Basis, E4 und Zwischenstufen-Block:
//!
//! | Flach-Breite | Inhalt |
//! |---|---|
//! | 888 + 30 = 918 | Basis + dieser Block |
//! | 936 + 30 = 966 | Basis + E4 + dieser Block |
//! | 1790 + 30 = 1820 | Basis + Zwischenstufen-Block + dieser Block |
//! | 1838 + 30 = 1868 | Basis + E4 + Zwischenstufen-Block + dieser Block |
//!
//! Jede bisherige Breite (888, 936, 1790, 1838) bekommt Wert fuer Wert
//! denselben Puffer wie vorher, und der Block wird fuer sie nicht gerechnet
//! (Test `features::tests::flat_blocks_without_chip_memory_or_margin_booked_are_unchanged`).
//!
//! Nachtrag par.6c: hinter diesem Block kann noch die offene Rundenabrechnung
//! stehen (2 Werte, `margin_booked.rs`, Breiten 920/968/1822/1870); erkannt wird
//! sie VOR diesem Block (`pending_stage::flat_blocks`).
//!
//! # Record-Pfad
//!
//! [`chip_memory_values_from_json`] liest die Record-Felder
//! `hidden_bonus_chip_kinds` (oben im Zustand) und `spent_bonus_chips` (je
//! Spieler, nur geschrieben, wenn nicht leer; `serialize.rs` `player_to_json`).
//! Beide stehen seit 3d3e0fcf in den Records (par.4m). Fehlt
//! `hidden_bonus_chip_kinds`, ist der Record aelter, und die Funktion meldet
//! einen Fehler statt Nullen zu erfinden. Gleichheit mit dem Direktpfad:
//! Test `json_path_matches_direct_path`.

use std::sync::OnceLock;

use serde_json::Value;

use crate::features::{bonus_chip_kind_from_sig, BONUS_CHIP_KINDS, INPUT_SIZE};
use crate::state::GameState;

/// Breite des Blocks (30).
pub const CHIP_MEMORY_VALUES: usize = 2 * BONUS_CHIP_KINDS;
/// Erste Stelle des Blocks "noch verdeckt" (Index 0).
pub const HIDDEN_KINDS_OFFSET: usize = 0;
/// Erste Stelle des Blocks "ausgegeben, beide Spieler" (Index 15).
pub const SPENT_KINDS_OFFSET: usize = BONUS_CHIP_KINDS;

/// Die vier Flach-Breiten mit diesem Block (Tabelle im Modulkopf).
pub const CHIP_MEMORY_WIDTHS: [usize; 4] = [
    INPUT_SIZE + CHIP_MEMORY_VALUES,
    crate::supply_demand::SUPPLY_DEMAND_INPUT_SIZE + CHIP_MEMORY_VALUES,
    crate::pending_stage::PENDING_STAGE_ONLY_INPUT_SIZE + CHIP_MEMORY_VALUES,
    crate::pending_stage::PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE + CHIP_MEMORY_VALUES,
];

const _: () = assert!(CHIP_MEMORY_VALUES == 30, "Layout im Modulkopf nachziehen");

/// Verlangt ein Modell mit dieser Flach-Breite den Block? Nur an den vier
/// exakten Breiten aus [`CHIP_MEMORY_WIDTHS`] (kein `>=`: ein angeschnittener
/// Block waere eine erfundene Sicht).
pub fn chip_memory_wanted(flat_width: usize) -> bool {
    CHIP_MEMORY_WIDTHS.contains(&flat_width)
}

/// Zahl je Chip-Art im vollen Vorrat (`dome::build_bonus_chip_pool`, 20 Chips:
/// 5 Einzelfarben und 5 Paare je zweimal). Einmal gerechnet.
pub fn full_pool_kind_counts() -> &'static [u32; BONUS_CHIP_KINDS] {
    static COUNTS: OnceLock<[u32; BONUS_CHIP_KINDS]> = OnceLock::new();
    COUNTS.get_or_init(|| {
        let mut counts = [0u32; BONUS_CHIP_KINDS];
        for chip in crate::dome::build_bonus_chip_pool() {
            if let Some(k) = bonus_chip_kind_from_sig(crate::round_end::chip_sig(&chip)) {
                counts[k] += 1;
            }
        }
        counts
    })
}

/// Zaehler je Art -> normierte Werte (Zaehler / Zahl im vollen Vorrat; Art
/// ausserhalb des Vorrats -> 0).
fn write_normalized(out: &mut [f32], offset: usize, counts: &[u32; BONUS_CHIP_KINDS]) {
    let full = full_pool_kind_counts();
    for k in 0..BONUS_CHIP_KINDS {
        debug_assert!(
            full[k] > 0 || counts[k] == 0,
            "Chip-Art {k} kommt im Vorrat nicht vor, wird aber gezaehlt ({})",
            counts[k]
        );
        out[offset + k] = if full[k] > 0 { counts[k] as f32 / full[k] as f32 } else { 0.0 };
    }
}

/// Ausgegebene Chips beider Spieler, Zaehler je Art.
fn spent_kind_counts(state: &GameState) -> [u32; BONUS_CHIP_KINDS] {
    let mut counts = [0u32; BONUS_CHIP_KINDS];
    for chip in state.players.iter().flat_map(|p| p.spent_bonus_chips.iter()) {
        if let Some(k) = bonus_chip_kind_from_sig(crate::round_end::chip_sig(chip)) {
            counts[k] += 1;
        }
    }
    counts
}

/// Der Block aus dem `GameState` (Suchpfad, `features::append_flat_blocks`).
pub fn chip_memory_values_direct(state: &GameState) -> Vec<f32> {
    let mut out = vec![0.0f32; CHIP_MEMORY_VALUES];
    write_normalized(&mut out, HIDDEN_KINDS_OFFSET, &crate::serialize::hidden_bonus_chip_kind_counts(state));
    write_normalized(&mut out, SPENT_KINDS_OFFSET, &spent_kind_counts(state));
    out
}

/// Der Block aus einem Record-Zustand (`serialize::state_to_json`), fuer den
/// Python-Encoder (`lib.rs` `chip_memory_values_from_json`). Fehler, wenn
/// `hidden_bonus_chip_kinds` fehlt oder nicht 15 nichtnegative Ganzzahlen
/// traegt, oder wenn ein ausgegebener Chip nicht lesbar ist.
pub fn chip_memory_values_from_json(v: &Value) -> Result<Vec<f32>, String> {
    let hidden_arr = v
        .get("hidden_bonus_chip_kinds")
        .and_then(|x| x.as_array())
        .ok_or_else(|| "hidden_bonus_chip_kinds fehlt (Record aelter als 3d3e0fcf?)".to_string())?;
    if hidden_arr.len() != BONUS_CHIP_KINDS {
        return Err(format!(
            "hidden_bonus_chip_kinds: {} Eintraege, erwartet {BONUS_CHIP_KINDS}",
            hidden_arr.len()
        ));
    }
    let mut hidden = [0u32; BONUS_CHIP_KINDS];
    for (k, x) in hidden_arr.iter().enumerate() {
        hidden[k] = x
            .as_u64()
            .ok_or_else(|| format!("hidden_bonus_chip_kinds[{k}] ist keine nichtnegative Ganzzahl"))?
            as u32;
    }
    let players = v.get("players").and_then(|x| x.as_array()).ok_or_else(|| "players fehlt".to_string())?;
    let mut spent = [0u32; BONUS_CHIP_KINDS];
    for (pi, p) in players.iter().enumerate() {
        // Nur geschrieben, wenn nicht leer (serialize.rs, player_to_json).
        let Some(arr) = p.get("spent_bonus_chips").and_then(|x| x.as_array()) else {
            continue;
        };
        for chip_json in arr {
            let chip = crate::serialize::bonus_chip_from_json(chip_json)
                .map_err(|e| format!("players[{pi}].spent_bonus_chips: {e}"))?;
            if let Some(k) = bonus_chip_kind_from_sig(crate::round_end::chip_sig(&chip)) {
                spent[k] += 1;
            }
        }
    }
    let mut out = vec![0.0f32; CHIP_MEMORY_VALUES];
    write_normalized(&mut out, HIDDEN_KINDS_OFFSET, &hidden);
    write_normalized(&mut out, SPENT_KINDS_OFFSET, &spent);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{drafting_actions, Game, TilingMove};
    use crate::serialize::state_to_json;
    use crate::state::{setup_new_game, Phase};
    use crate::tiling_solver::TilingStep;
    use rand::rngs::StdRng;
    use rand::seq::IndexedRandom;
    use rand::SeedableRng;

    /// Ganze Zufallspartie ueber alle Runden: Drafting zufaellig, Tiling ueber
    /// den Heuristik-Loeser (`self_play::resolve_tiling_step`, gibt auch
    /// Chip-Vollendungen aus). Sammelt jeden Zustand.
    fn random_full_game_states(seed: u64) -> Vec<GameState> {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = Game { state: setup_new_game(["P1".into(), "P2".into()], 0, &mut rng) };
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        let mut out = vec![game.state.clone()];
        for _ in 0..4000 {
            match game.state.phase {
                Phase::Drafting => {
                    let actions = drafting_actions(&game.state);
                    let Some(a) = actions.choose(&mut rng).cloned() else { break };
                    game.apply_drafting(&a).expect("Aktion aus drafting_actions");
                }
                Phase::Tiling => {
                    let pi = game.state.current_player;
                    match crate::self_play::resolve_tiling_step(&game.state, pi, None) {
                        TilingStep::Place(ta) => {
                            game.apply_single_tiling(pi, &ta).expect("Loeser-Zug");
                        }
                        TilingStep::Chips { row, chips } => {
                            crate::round_end::apply_bonus_chips_with(&mut game.state.players[pi], row, &chips);
                        }
                        TilingStep::End => {
                            game.apply_tiling(&TilingMove::EndTiling { player: pi }, &mut rng).expect("EndTiling");
                        }
                    }
                }
                _ => break,
            }
            out.push(game.state.clone());
        }
        out
    }

    fn kind_of(chip: &crate::dome::BonusChip) -> usize {
        bonus_chip_kind_from_sig(crate::round_end::chip_sig(chip)).expect("Chip im 15er-Raum")
    }

    #[test]
    fn widths_and_layout() {
        assert_eq!(CHIP_MEMORY_VALUES, 30);
        assert_eq!(CHIP_MEMORY_WIDTHS, [918, 966, 1820, 1868]);
        for w in [888usize, 936, 1790, 1838, 884, 917, 919] {
            assert!(!chip_memory_wanted(w), "Breite {w}");
        }
        let full = full_pool_kind_counts();
        assert_eq!(full.iter().sum::<u32>(), 20);
        assert_eq!(full.iter().filter(|&&c| c == 2).count(), 10);
        assert_eq!(full.iter().filter(|&&c| c == 0).count(), 5);
        // --- frueher eigener Test `fresh_game_shows_full_pool_hidden_and_nothing_spent` ---
        {
            let mut rng = StdRng::seed_from_u64(1);
            let s = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
            let v = chip_memory_values_direct(&s);
            let full = full_pool_kind_counts();
            for k in 0..BONUS_CHIP_KINDS {
                let want = if full[k] > 0 { 1.0 } else { 0.0 };
                assert_eq!(v[HIDDEN_KINDS_OFFSET + k], want, "Art {k}: zu Beginn liegt der volle Vorrat verdeckt");
                assert_eq!(v[SPENT_KINDS_OFFSET + k], 0.0, "Art {k}: zu Beginn nichts ausgegeben");
            }
        }
    }

    /// Sichtbeweis: die verdeckte Menge folgt aus OEFFENTLICHER Information
    /// (voller Vorrat minus Aufgedecktes auf den Fabriken minus beide Haende
    /// minus beide Ausgaben), in jedem Zustand ganzer Zufallspartien. Dazu:
    /// die Partien geben tatsaechlich Chips aus (sonst prueft Block 2 nichts).
    #[test]
    fn hidden_counts_follow_from_public_information() {
        let full = full_pool_kind_counts();
        let mut states_seen = 0usize;
        let mut states_with_spent = 0usize;
        let mut final_rounds = Vec::new();
        for seed in 0..12u64 {
            let states = random_full_game_states(1000 + seed);
            final_rounds.push(states.last().map(|s| s.round_number).unwrap_or(0));
            for s in &states {
                // Merkmal (aus dem Offenen hergeleitet) gegen die wahre
                // verdeckte Menge: gleich, solange es keine weitere Senke gibt.
                let public = crate::serialize::hidden_bonus_chip_kind_counts(s);
                let truth = crate::serialize::hidden_bonus_chip_kind_counts_from_truth(s);
                for k in 0..BONUS_CHIP_KINDS {
                    assert_eq!(
                        public[k], truth[k],
                        "seed {seed}, Runde {}, Phase {:?}, Art {k}: oeffentlich hergeleitet {} != wahr verdeckt {}",
                        s.round_number, s.phase, public[k], truth[k]
                    );
                }
                // Keine Saettigung in echten Partien: Offenes uebersteigt nie den Vorrat.
                let mut open = [0u32; BONUS_CHIP_KINDS];
                for f in s.factories.iter().filter(|f| f.bonus_chip_revealed) {
                    if let Some(c) = &f.bonus_chip {
                        open[kind_of(c)] += 1;
                    }
                }
                for p in &s.players {
                    for c in p.bonus_chips.iter().chain(p.spent_bonus_chips.iter()) {
                        open[kind_of(c)] += 1;
                    }
                }
                for k in 0..BONUS_CHIP_KINDS {
                    assert!(open[k] <= full[k], "seed {seed}: Art {k} offen {} > Vorrat {}", open[k], full[k]);
                }
                states_seen += 1;
                if s.players.iter().any(|p| !p.spent_bonus_chips.is_empty()) {
                    states_with_spent += 1;
                }
            }
        }
        assert!(states_seen > 1000, "zu wenige Zustaende: {states_seen}");
        assert!(states_with_spent > 0, "keine Partie hat Chips ausgegeben, Block 2 ungeprueft");
        assert!(final_rounds.iter().any(|&r| r >= 5), "keine Partie erreicht Runde 5: {final_rounds:?}");
    }

    #[test]
    fn json_path_matches_direct_path_and_rejects_bad_records() {
        let mut checked = 0usize;
        for seed in 0..6u64 {
            for s in random_full_game_states(2000 + seed) {
                let direct = chip_memory_values_direct(&s);
                let via_json = chip_memory_values_from_json(&state_to_json(&s, true)).expect("Record-Pfad");
                assert_eq!(direct, via_json, "seed {seed}, Runde {}, Phase {:?}", s.round_number, s.phase);
                assert!(direct.iter().all(|x| (0.0..=1.0).contains(x)), "Wertebereich [0, 1]");
                checked += 1;
            }
        }
        assert!(checked > 500, "zu wenige Zustaende: {checked}");
        // --- frueher eigener Test `json_path_rejects_records_without_hidden_kinds` ---
        {
            let mut rng = StdRng::seed_from_u64(3);
            let s = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
            let mut j = state_to_json(&s, true);
            j.as_object_mut().unwrap().remove("hidden_bonus_chip_kinds");
            assert!(chip_memory_values_from_json(&j).is_err());
            let mut j2 = state_to_json(&s, true);
            j2["hidden_bonus_chip_kinds"] = serde_json::json!([1, 2, 3]);
            assert!(chip_memory_values_from_json(&j2).is_err());
        }
    }

}
