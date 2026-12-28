//! Neumischen dessen, was KEIN Spieler kennt (Blatt-Stichprobe, `PREREG_entity_value_metric_validation.md` par.7f).

use super::*;

// Welche Sicht: "niemand weiss es", NICHT die eines Spielers. Darum ist
// `state::determinize_dome_pool` nicht der passende Baustein -- er kennt nur
// "Sicht von Spieler v" (fremde Bloecke seit K8 typtreu neu gezogen) oder
// `None` (auch der eigene Block wird permutiert). Beides wuerde Reihenfolgen
// vernichten, die ein Spieler rechtmaessig kennt. Die Chip-Mischung in
// `net_mcts::determinize_hidden_information_for` ist betrachterunabhaengig
// und passt inhaltlich; sie ist aber privat (und an die Stapel-Sicht eines
// Betrachters gekoppelt), darum hier als kleiner eigener Baustein
// nachgebildet (gleiche Logik, gelesen, nicht geaendert).
//
// Was gemischt wird:
//   * `bag.tiles` komplett (die Reihenfolge kennt niemand; die Farbzaehler
//     sind oeffentlich und bleiben, weil nur permutiert wird);
//   * das unbekannte Praefix des Kuppelstapels (`dome_pool_unknown_prefix_len`);
//     der TYP der obersten Platte ist oeffentlich (P.10,
//     `dome_stack_top_type`) und wird wiederhergestellt
//     (`state::condition_top_plate_type`, seit K9 gleichverteilt unter dem
//     Typ mit Neumischung des Rests; RNG nur, wenn der Typ nicht schon passt);
//   * die verdeckten Bonuschips: Pool plus alle unaufgedeckten Fabrik-Chips,
//     gemeinsam gemischt und auf dieselben Plaetze verteilt.
// Was bleibt:
//   * JEDER bekannte Rueckgabeblock (`dome_pool_known_blocks`) samt
//     Reihenfolge: sein Rueckleger hat sie gewaehlt und kennt sie, die Menge
//     und Lage kennen beide. Auch bei `MOSAIC_DOME_POOL_KNOWLEDGE=0` -- jener
//     Knopf steuert, was die SUCHE beachtet; physisch gewusst ist der Block
//     trotzdem;
//   * aufgedeckte Fabrik-Chips, Turm, Auslage, Fabriken, Bretter, offene
//     Wahlen (`pending_*`, z. B. bereits gezogene Stapelplatten) -- alles
//     oeffentlich oder schon in der Hand eines Spielers.

/// Mischt alles neu, was KEIN Spieler kennt (siehe Abschnittskopf oben).
/// Reihenfolge der Ziehungen: Beutel, Stapel-Praefix, Chips -- fest, damit das
/// Ergebnis je RNG-Seed reproduzierbar bleibt.
pub(super) fn reshuffle_hidden_world<R: Rng + ?Sized>(state: &mut GameState, rng: &mut R) {
    // (1) Beutel.
    state.bag.tiles.shuffle(rng);

    // (2) Unbekanntes Praefix des Kuppelstapels; die bekannten Bloecke dahinter
    // bleiben woertlich stehen.
    let prefix_len = state.dome_pool_unknown_prefix_len().min(state.dome_tile_pool.len());
    if prefix_len > 1 {
        let top_special_before = state.dome_tile_pool.first().map(|t| t.is_special_type());
        state.dome_tile_pool[..prefix_len].shuffle(rng);
        if let Some(want_special) = top_special_before {
            // Nur im Praefix: die Blockgrenzen bleiben unberuehrt, und weil
            // das Praefix nur permutiert wurde, gibt es dort immer eine
            // typgleiche Platte. K9: gleichverteilt unter dem Typ, Rest neu
            // gemischt (`state::condition_top_plate_type`).
            crate::state::condition_top_plate_type(state, want_special, prefix_len, rng);
        }
    }

    // (3) Verdeckte Bonuschips: Pool und unaufgedeckte Fabrik-Chips gemeinsam.
    let orig_pool_len = state.bonus_chip_pool.len();
    let mut hidden_chips: Vec<crate::dome::BonusChip> = state.bonus_chip_pool.drain(..).collect();
    let unrevealed_idxs: Vec<usize> = state
        .factories
        .iter()
        .enumerate()
        .filter(|(_, f)| f.bonus_chip.is_some() && !f.bonus_chip_revealed)
        .map(|(i, _)| i)
        .collect();
    for &idx in &unrevealed_idxs {
        if let Some(chip) = state.factories[idx].bonus_chip.take() {
            hidden_chips.push(chip);
        }
    }
    hidden_chips.shuffle(rng);
    let for_factories = hidden_chips.split_off(orig_pool_len.min(hidden_chips.len()));
    state.bonus_chip_pool = hidden_chips;
    for (idx, chip) in unrevealed_idxs.into_iter().zip(for_factories) {
        state.factories[idx].bonus_chip = Some(chip);
    }
}
