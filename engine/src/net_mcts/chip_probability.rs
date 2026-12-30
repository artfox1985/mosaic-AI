//! Wahrscheinlichkeiten statt geratener Farbe fuer Bonusplaettchen (`PREREG_bonus_chip_luck_correction.md` par.6).
//!
//! Die Wurzel raet EINE Verteilung der verdeckten Plaettchen (`determinize.rs`). Deckt die Suche im Baum eines davon auf,
//! kennt sie seine Farbe in Wahrheit nicht. Mit `SearchConfig::chip_probabilities` bekommt das Netz an solchen Stellungen
//! nicht die geratene Farbe, sondern den Durchschnitt ueber alles, was an der Wurzel unbekannt war: im Farbfeld der Fabrik,
//! in der Hand und im Zaehler der verdeckten Arten. Wert und Zugwahl haengen damit nicht mehr vom Raten ab.
//!
//! Die Farben gehen an diesen drei Stellen LINEAR ein und jedes unbekannte Plaettchen ist an jedem Platz gleich
//! wahrscheinlich; der eingesetzte Mittelwert ist darum genau der Durchschnitt der Eingaenge ueber alle Verteilungen.
//!
//! Gilt nur im Drafting. An dessen Ende zaehlt die Farbe beim Legen wirklich, dafuer sorgt `chip_draft_end.rs`.

use super::*;
use crate::dome::BonusChip;
use crate::features::{bonus_chip_kind_from_sig, features_for_net, features_for_net_other_view, BONUS_CHIP_KINDS};

/// Wo ein an der Wurzel unbekanntes Plaettchen in einer Baumstellung liegt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ChipPlace {
    Factory(usize),
    Hand(usize, usize),
    Pool(usize),
}

impl ChipPlace {
    fn chip(self, state: &GameState) -> &BonusChip {
        match self {
            ChipPlace::Factory(i) => state.factories[i].bonus_chip.as_ref().expect("Platz ohne Plaettchen"),
            ChipPlace::Hand(p, i) => &state.players[p].bonus_chips[i],
            ChipPlace::Pool(i) => &state.bonus_chip_pool[i],
        }
    }

    fn put(self, state: &mut GameState, chip: BonusChip) {
        match self {
            ChipPlace::Factory(i) => state.factories[i].bonus_chip = Some(chip),
            ChipPlace::Hand(p, i) => state.players[p].bonus_chips[i] = chip,
            ChipPlace::Pool(i) => state.bonus_chip_pool[i] = chip,
        }
    }
}

/// Prueft das Zusammenspiel mit den anderen Spec-Feldern; `None` = in Ordnung.
pub(super) fn chip_probabilities_config_error(on: bool, chip_chance: bool, implicit_minimax_alpha: f64) -> Option<&'static str> {
    match on {
        true if chip_chance => Some("'chip_probabilities' und 'chip_chance' schliessen einander aus"),
        true if implicit_minimax_alpha != 0.0 => Some("'chip_probabilities' braucht 'implicit_minimax_alpha' 0"),
        _ => None,
    }
}

/// Menge der verdeckten Plaettchen als Bitmaske ueber `chip_id` (20 Stueck).
fn hidden_chip_ids(state: &GameState) -> u32 {
    let in_factories = state.factories.iter().filter(|f| !f.bonus_chip_revealed).filter_map(|f| f.bonus_chip.as_ref());
    state.bonus_chip_pool.iter().chain(in_factories).fold(0, |mask, c| mask | 1 << c.chip_id)
}

/// Merkt fuer die Dauer einer Suche, was an ihrer Wurzel unbekannt ist. Ohne Spec-Feld unveraendert.
pub(super) fn with_unknown_chips(cfg: &SearchConfig, root: &GameState) -> SearchConfig {
    if !cfg.chip_probabilities {
        return *cfg;
    }
    SearchConfig { unknown_chip_ids: hidden_chip_ids(root), ..*cfg }
}

/// Darf der gehaltene Baum weiterverwendet werden? Nicht, wenn seit seiner Wurzel ein Plaettchen aufgedeckt wurde: seine
/// Werte rechnen noch mit Wahrscheinlichkeiten, obwohl die Farbe jetzt feststeht.
pub(super) fn reuse_keeps_chip_knowledge(tree: &RetainedTree, real: &GameState, cfg: &SearchConfig) -> bool {
    !cfg.chip_probabilities || tree.nodes.first().is_some_and(|n| hidden_chip_ids(&n.state) == hidden_chip_ids(real))
}

/// Plaetze aller an der Wurzel unbekannten Plaettchen: zuerst die im Baum aufgedeckten (deren Zahl steht im zweiten
/// Ergebnis), dann die weiter verdeckten.
pub(super) fn unknown_places(state: &GameState, unknown_ids: u32) -> (Vec<ChipPlace>, usize) {
    let unknown = |c: &BonusChip| unknown_ids & (1 << c.chip_id) != 0;
    let mut open = Vec::new();
    let mut hidden = Vec::new();
    for (i, f) in state.factories.iter().enumerate() {
        if f.bonus_chip.as_ref().is_some_and(unknown) {
            if f.bonus_chip_revealed { &mut open } else { &mut hidden }.push(ChipPlace::Factory(i));
        }
    }
    for (p, player) in state.players.iter().enumerate() {
        open.extend((0..player.bonus_chips.len()).filter(|&i| unknown(&player.bonus_chips[i])).map(|i| ChipPlace::Hand(p, i)));
    }
    hidden.extend((0..state.bonus_chip_pool.len()).filter(|&i| unknown(&state.bonus_chip_pool[i])).map(ChipPlace::Pool));
    let n_open = open.len();
    open.extend(hidden);
    (open, n_open)
}

/// Dieselbe Stellung, jedes unbekannte Plaettchen um `shift` Plaetze weitergereicht. Ueber alle `places.len()`
/// Verschiebungen liegt jedes Plaettchen genau einmal an jedem Platz.
pub(super) fn rotated(state: &GameState, places: &[ChipPlace], shift: usize) -> GameState {
    crate::profiling::note_gamestate_clone();
    let mut out = state.clone();
    for (k, place) in places.iter().enumerate() {
        place.put(&mut out, places[(k + shift) % places.len()].chip(state).clone());
    }
    out
}

/// Wie [`features_for_net`], im Baum aufgedeckte Plaettchen als Wahrscheinlichkeiten.
pub(super) fn chip_aware_features(net: &Net, state: &GameState, cfg: &SearchConfig) -> Vec<f32> {
    let mut f = features_for_net(net, state);
    write_probabilities(&mut f, net, state, cfg.unknown_chip_ids);
    f
}

/// Wie [`features_for_net_other_view`], im Baum aufgedeckte Plaettchen als Wahrscheinlichkeiten.
pub(super) fn chip_aware_features_other_view(net: &Net, flipped: &GameState, cfg: &SearchConfig) -> Vec<f32> {
    let mut f = features_for_net_other_view(net, flipped);
    write_probabilities(&mut f, net, flipped, cfg.unknown_chip_ids);
    f
}

fn write_probabilities(f: &mut [f32], net: &Net, state: &GameState, unknown_ids: u32) {
    if unknown_ids == 0 || state.phase != Phase::Drafting {
        return;
    }
    let (places, n_open) = unknown_places(state, unknown_ids);
    if n_open == 0 {
        return;
    }
    let slots = crate::features::chip_feature_slots(net.layout(), f.len());
    let n = places.len() as f32;
    let mut kinds = [0f32; BONUS_CHIP_KINDS];
    let mut share = [0f32; 5];
    for place in &places {
        let chip = place.chip(state);
        if let Some(k) = bonus_chip_kind_from_sig(crate::round_end::chip_sig(chip)) {
            kinds[k] += 1.0;
        }
        for (c, color) in TileColor::NORMAL.iter().enumerate() {
            share[c] += chip.colors.iter().filter(|x| *x == color).count() as f32 / n;
        }
    }
    let mut unknown_in_hand = [0f32; 2];
    for place in &places[..n_open] {
        match *place {
            ChipPlace::Factory(i) => f[slots.factory(i)..][..5].copy_from_slice(&share),
            ChipPlace::Hand(p, _) => unknown_in_hand[p] += 1.0,
            ChipPlace::Pool(_) => {}
        }
    }
    for p in (0..2).filter(|&p| unknown_in_hand[p] > 0.0) {
        let known = state.players[p].bonus_chips.iter().filter(|c| unknown_ids & (1 << c.chip_id) == 0);
        let known: Vec<TileColor> = known.flat_map(|c| c.colors.iter().copied()).collect();
        let start = slots.hand(usize::from(p != state.current_player));
        for (c, color) in TileColor::NORMAL.iter().enumerate() {
            let count = known.iter().filter(|x| *x == color).count() as f32 + unknown_in_hand[p] * share[c];
            f[start + c] = count / crate::features::HAND_CHIP_NORM;
        }
    }
    if let Some(start) = slots.hidden_kinds {
        let still_hidden = 1.0 - n_open as f32 / n;
        for (k, full) in crate::chip_memory::full_pool_kind_counts().iter().enumerate() {
            f[start + k] = if *full > 0 { kinds[k] * still_hidden / *full as f32 } else { 0.0 };
        }
    }
}
