//! S3 des Netz-Tilings: Chip-Entscheide und "Aufhoeren" als Policy-Aktionen
//! (`evaluations/PREREG_entity_net_tiling.md` par.4i S3 und par.4i-h-7).
//!
//! GEBAUT, NICHT GESPIELT: kein Spielpfad ruft dieses Modul. Es liefert die
//! Kodierung, die legalen IDs je Stufe und eine reine Prior-Funktion fuer eine
//! spaetere gefuehrte Suche ueber das Tiling (vor allem Runde 5).
//!
//! # Kodierung (angehaengt hinter den 36 Zell-IDs, `NUM_ACTIONS` 451 -> 467)
//!
//! Ein Chip-Entscheid ist heute `TilingStep::Chips { row, chips }`: die Reihe
//! UND die konkrete Chip-Menge (`round_end::chip_allocations`, dedupliziert
//! nach Farbsignatur). Die bestehende ID `395 + row` (`use_chips`) kennt nur
//! die Reihe; welche Chips ausgegeben werden, ist offen. S3 zerlegt den
//! Entscheid in eine Folge von Aktionen, jede mit EINER ID:
//!
//! | Stufe | ID | Anzahl |
//! |---|---|---|
//! | Reihe waehlen | `395 + row` (Bestand, `use_chips`) | 6 |
//! | Chip-Art dazunehmen | `451 + kind` (`features::chip_kind_action_id`) | 15 |
//! | Abschluss: Auswahl einsetzen | `466` (`CHIP_CONFIRM_ACTION_ID`) | 1 |
//! | Aufhoeren | `1` (Bestand, `end_tiling`), legal nur ohne offene Platzierung | 1 |
//!
//! Die Chip-Arten einer Auswahl werden in AUFSTEIGENDER Art-Reihenfolge
//! genannt (kanonisch), damit jede Chip-Menge genau EINE ID-Folge hat. Zwei
//! Chips gleicher Art sind fuer die Regel austauschbar
//! (`chip_allocations` dedupliziert genauso), Art <-> Signatur ist bijektiv
//! (`features::bonus_chip_kind_from_sig`). Der Abschluss ist noetig, weil eine
//! gueltige Auswahl Praefix einer groesseren gueltigen sein kann
//! (`round_end::chips_complete`: bei 2 fehlenden Feldern sind je nach Farben 4,
//! 5 und 6 Chips gueltig); ohne ihn waeren "jetzt einsetzen" und "noch einen
//! Chip dazu" nicht unterscheidbar. "Aufhoeren bei offener Chip-Option" ist
//! KEIN neuer Aktionstyp: es ist `end_tiling` (ID 1), das bei offener
//! Chip-Option legal bleibt, solange keine Platzierung offen ist
//! (`self_play::tiling_env_actions`).
//!
//! # Was das Netz heute NICHT sieht
//!
//! Der Eingang traegt die Chip-Farbzaehler der Haende (5 Werte je Spieler,
//! `features.rs`), die Chip-Abschliessbarkeit je Reihe und das Chip-Gedaechtnis
//! (`chip_memory.rs`), aber NICHT die offene Stufe (gewaehlte Reihe, bisher
//! genommene Chip-Arten) und nicht die Chip-ARTEN der Hand (ein Zweifarben-Chip
//! zaehlt in beiden Farben). Die Stufen [`ChipStage::Kinds`] teilen sich damit
//! den Eingang der Wurzel; die Prior-Funktion maskiert die Logits nur auf die in
//! der Stufe legalen IDs. Ein additiver Eingangsblock ist im Bericht als Entwurf
//! beschrieben, NICHT gebaut.

use crate::board::PlayerBoard;
use crate::features::{
    bonus_chip_kind_from_sig, chip_kind_action_id, chip_kind_of_action_id, CHIP_CONFIRM_ACTION_ID,
};
#[cfg(test)]
use crate::features::CHIP_KIND_ACTION_COUNT;
use crate::net::Net;
use crate::round_end::{chip_allocations, chip_sig, generate_tiling_actions};
use crate::state::GameState;
use crate::tiling_solver::chippable_rows;

/// ID von `end_tiling` (Aufhoeren), Bestand.
pub const STOP_ACTION_ID: usize = 1;

/// Stufe des Chip-Entscheids, fuer die ein Prior gebildet wird.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChipStage<'a> {
    /// Wurzel: Reihe mit Chips komplettieren (`395 + row`) oder aufhoeren (1).
    /// Platzierungen (Zell-IDs) gehoeren NICHT in diese Stufe; wer sie
    /// mitfuehren will, bildet den Prior ueber die Vereinigung selbst.
    Root,
    /// Reihe `row` ist gewaehlt, `partial` sind die bisher genommenen
    /// Chip-Arten (aufsteigend). Legal: naechste Chip-Art oder Abschluss.
    Kinds { row: usize, partial: &'a [usize] },
}

/// Alle Chip-Mengen, die Reihe `row` komplettieren, als aufsteigende
/// Chip-Art-Listen (Multimengen), sortiert und ohne Doppelte. Allokationen mit
/// einem Chip ausserhalb des 15er-Raums entfallen (kommen im Vorrat nicht vor).
pub fn chip_kind_options(player: &PlayerBoard, row: usize) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    for alloc in chip_allocations(player, row) {
        let kinds: Option<Vec<usize>> = alloc
            .iter()
            .map(|&i| player.bonus_chips.get(i).and_then(|c| bonus_chip_kind_from_sig(chip_sig(c))))
            .collect();
        if let Some(mut k) = kinds {
            k.sort_unstable();
            out.push(k);
        }
    }
    out.sort();
    out.dedup();
    out
}

/// ID-Folge eines Chip-Schritts NACH der Reihenwahl: je Chip die Art-ID
/// (aufsteigend), dann der Abschluss. `None`, wenn ein Chip keine Art hat oder
/// ein Index fehlt.
pub fn chip_choice_ids(player: &PlayerBoard, chip_indices: &[usize]) -> Option<Vec<usize>> {
    let mut kinds: Vec<usize> = chip_indices
        .iter()
        .map(|&i| player.bonus_chips.get(i).and_then(|c| bonus_chip_kind_from_sig(chip_sig(c))))
        .collect::<Option<Vec<_>>>()?;
    kinds.sort_unstable();
    let mut ids: Vec<usize> = kinds.into_iter().map(chip_kind_action_id).collect::<Option<Vec<_>>>()?;
    ids.push(CHIP_CONFIRM_ACTION_ID);
    Some(ids)
}

/// Legale naechste IDs nach den bisher genommenen Chip-Arten `partial`: jede
/// Art, die eine Option aus `options` fortsetzt, plus den Abschluss, wenn
/// `partial` selbst eine Option ist. Sortiert, ohne Doppelte.
pub fn next_legal_ids(options: &[Vec<usize>], partial: &[usize]) -> Vec<usize> {
    let mut ids: Vec<usize> = Vec::new();
    for o in options {
        if o.len() >= partial.len() && o[..partial.len()] == *partial {
            if o.len() == partial.len() {
                ids.push(CHIP_CONFIRM_ACTION_ID);
            } else if let Some(id) = chip_kind_action_id(o[partial.len()]) {
                ids.push(id);
            }
        }
    }
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// Legale IDs der Stufe. Wurzel: `395 + row` je chip-komplettierbarer Reihe
/// (`tiling_solver::chippable_rows`, dieselbe Menge wie die `use_chips`-Aktionen
/// in `self_play::tiling_env_actions`) und `end_tiling`, wenn keine Platzierung
/// offen ist.
pub fn legal_chip_ids(state: &GameState, pi: usize, stage: ChipStage<'_>) -> Vec<usize> {
    match stage {
        ChipStage::Root => {
            let mut ids: Vec<usize> = chippable_rows(state, pi).into_iter().map(|r| 395 + r).collect();
            if generate_tiling_actions(state, pi).is_empty() {
                ids.push(STOP_ACTION_ID);
            }
            ids.sort_unstable();
            ids
        }
        ChipStage::Kinds { row, partial } => {
            if !chippable_rows(state, pi).contains(&row) {
                return Vec::new();
            }
            next_legal_ids(&chip_kind_options(&state.players[pi], row), partial)
        }
    }
}

/// Prior ueber die legalen IDs der Stufe: Softmax der Policy-Logits auf den
/// legalen IDs (Maske, andere IDs zaehlen nicht). Rueckgabe `(id, p)` nach ID
/// sortiert, Summe 1. `None`, wenn die Stufe keine legale ID hat, die Logits
/// die Chip-IDs nicht tragen (Breite unter [`crate::net_mcts::NUM_ACTIONS`],
/// also ein 451er-Netz) oder ein benoetigtes Logit nicht endlich ist.
pub fn chip_prior(
    state: &GameState,
    pi: usize,
    logits: &[f32],
    stage: ChipStage<'_>,
) -> Option<Vec<(usize, f64)>> {
    if logits.len() < crate::net_mcts::CHIP_POLICY_MIN_POLICY_WIDTH {
        return None;
    }
    let ids = legal_chip_ids(state, pi, stage);
    if ids.is_empty() {
        return None;
    }
    let xs: Vec<f64> = ids.iter().map(|&i| f64::from(logits[i])).collect();
    if xs.iter().any(|x| !x.is_finite()) {
        return None;
    }
    let m = xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let es: Vec<f64> = xs.iter().map(|x| (x - m).exp()).collect();
    let z: f64 = es.iter().sum();
    Some(ids.into_iter().zip(es.into_iter().map(|e| e / z)).collect())
}

/// Tor der Spec-Seite: das Netz nur, wenn `chip_policy_prior` gesetzt ist UND
/// das Netz das Tor [`crate::net_mcts::net_supports_chip_policy`] passiert
/// (Muster `self_play::s1_tiling_net`). Ohne beides `None`: der Bestand bleibt
/// bitgleich.
pub fn chip_prior_net<'a>(net: Option<&'a Net>, chip_policy_prior: bool) -> Option<&'a Net> {
    net.filter(|n| chip_policy_prior && crate::net_mcts::net_supports_chip_policy(n))
}

/// Chip-Art einer ID, nur fuer Chip-Arten-IDs (Wrapper fuer Aufrufer ohne
/// `features`-Import).
pub fn kind_of_id(id: usize) -> Option<usize> {
    chip_kind_of_action_id(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dome::{build_dome_tile_pool, BonusChip};
    use crate::features::{CHIP_KIND_ACTION_ID_BASE, TILING_CELL_ACTION_COUNT, TILING_CELL_ACTION_ID_BASE};
    use crate::state::setup_new_game;
    use crate::tile::TileColor::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn chip(id: usize, colors: Vec<crate::tile::TileColor>) -> BonusChip {
        BonusChip { chip_id: id, colors }
    }

    /// Spielzustand mit Platte auf Slot (1,0), Reihe 3 (Index 2, Kapazitaet 3)
    /// mit einer Rot-Fliese (2 fehlen) und der Chip-Hand `chips`; Reihe 3 ist
    /// damit chip-komplettierbar, keine Platzierung offen.
    fn state_with_chips(chips: Vec<BonusChip>) -> GameState {
        let mut rng = StdRng::seed_from_u64(7);
        let mut s = setup_new_game(["A".into(), "B".into()], 0, &mut rng);
        let tile = build_dome_tile_pool()[2].clone();
        s.players[0].dome_grid.place_dome_tile(tile, 1, 0).unwrap();
        s.players[0].pattern_lines[2].add_tiles(&[Rot]);
        s.players[0].bonus_chips = chips;
        s.current_player = 0;
        s
    }

    #[test]
    fn ids_are_appended_behind_cells_and_bijective() {
        assert_eq!(CHIP_KIND_ACTION_ID_BASE, TILING_CELL_ACTION_ID_BASE + TILING_CELL_ACTION_COUNT);
        assert_eq!(CHIP_KIND_ACTION_ID_BASE, 451);
        assert_eq!(CHIP_CONFIRM_ACTION_ID, 466);
        assert_eq!(crate::net_mcts::NUM_ACTIONS, CHIP_CONFIRM_ACTION_ID + 1);
        for k in 0..CHIP_KIND_ACTION_COUNT {
            let id = chip_kind_action_id(k).unwrap();
            assert_eq!(chip_kind_of_action_id(id), Some(k));
            assert_eq!(kind_of_id(id), Some(k));
        }
        assert_eq!(chip_kind_action_id(CHIP_KIND_ACTION_COUNT), None);
        assert_eq!(chip_kind_of_action_id(CHIP_CONFIRM_ACTION_ID), None);
        assert_eq!(chip_kind_of_action_id(450), None);
        // Bestands-IDs unveraendert.
        assert_eq!(crate::features::action_to_id(&serde_json::json!({"type":"end_tiling"})), STOP_ACTION_ID);
        assert_eq!(crate::features::action_to_id(&serde_json::json!({"type":"use_chips","pattern_row":2})), 397);
    }

    /// Dieselbe Tabelle steht im Python-Test `tools/tests/test_chip_policy_target.py`
    /// (Spiegel `chip_policy_target.chip_kind_of_colors`).
    #[test]
    fn chip_kind_table_pinned_for_python_mirror() {
        let table: [(&[crate::tile::TileColor], usize); 8] = [
            (&[Blau], 0),
            (&[Gelb], 1),
            (&[Rot], 2),
            (&[Schwarz], 3),
            (&[Tuerkis], 4),
            (&[Blau, Gelb], 5),
            (&[Blau, Rot], 6),
            (&[Schwarz, Tuerkis], 14),
        ];
        for (cols, kind) in table {
            let c = chip(0, cols.to_vec());
            assert_eq!(bonus_chip_kind_from_sig(chip_sig(&c)), Some(kind), "{cols:?}");
        }
    }

    #[test]
    fn options_and_stepwise_walk_match_chip_allocations() {
        let s = state_with_chips(vec![
            chip(0, vec![Blau, Rot]),
            chip(1, vec![Blau, Rot]),
            chip(2, vec![Blau]),
            chip(3, vec![Rot]),
            chip(4, vec![Rot]),
            chip(5, vec![Gelb]),
        ]);
        let p = &s.players[0];
        let allocs = chip_allocations(p, 2);
        let opts = chip_kind_options(p, 2);
        assert!(allocs.len() > 3, "Testaufbau muss mehrere Allokationen haben");
        assert_eq!(opts.len(), allocs.len(), "eine Kodierung je distinkter Allokation");
        // Jede Option ist sortiert und jede Allokation wird von GENAU einer Option getroffen.
        for o in &opts {
            assert!(o.windows(2).all(|w| w[0] <= w[1]));
        }
        for a in &allocs {
            let ids = chip_choice_ids(p, a).unwrap();
            assert_eq!(*ids.last().unwrap(), CHIP_CONFIRM_ACTION_ID);
            let kinds: Vec<usize> = ids[..ids.len() - 1].iter().map(|&i| chip_kind_of_action_id(i).unwrap()).collect();
            assert_eq!(opts.iter().filter(|o| **o == kinds).count(), 1);
        }
        // --- frueher eigener Test `stepwise_walk_reproduces_options_and_resolves_prefix_ambiguity` ---
        // Der Pfad ueber `next_legal_ids` (Art fuer Art bis Abschluss) erreicht
        // genau die Optionen, jede einmal, und Praefix-Optionen sind unterscheidbar.
        {
            let s = state_with_chips(vec![
                chip(0, vec![Rot]),
                chip(1, vec![Rot]),
                chip(2, vec![Rot]),
                chip(3, vec![Rot]),
                chip(4, vec![Gelb]),
            ]);
            let p = &s.players[0];
            let opts = chip_kind_options(p, 2);
            // 2 fehlen: 4 Rot ist gueltig, 4 Rot + Gelb (5 Chips, cb 4 >= 2) auch.
            assert!(opts.contains(&vec![2, 2, 2, 2]) && opts.contains(&vec![1, 2, 2, 2, 2]));
            let mut found: Vec<Vec<usize>> = Vec::new();
            fn walk(opts: &[Vec<usize>], partial: Vec<usize>, found: &mut Vec<Vec<usize>>) {
                for id in next_legal_ids(opts, &partial) {
                    if id == CHIP_CONFIRM_ACTION_ID {
                        found.push(partial.clone());
                    } else {
                        let mut q = partial.clone();
                        q.push(chip_kind_of_action_id(id).unwrap());
                        walk(opts, q, found);
                    }
                }
            }
            walk(&opts, Vec::new(), &mut found);
            found.sort();
            assert_eq!(found, opts);
            // Beim Praefix [2,2,2,2] sind Abschluss UND "noch ein Chip" legal... in
            // kanonischer Reihenfolge (aufsteigend) kommt Gelb (1) VOR Rot, also
            // setzt [1,2,2,2,2] eine andere Folge fort und [2,2,2,2] bleibt Option.
            let after = next_legal_ids(&opts, &[2, 2, 2, 2]);
            assert!(after.contains(&CHIP_CONFIRM_ACTION_ID));
            // Leeres Praefix: nur Arten, die eine Option beginnen.
            let first = next_legal_ids(&opts, &[]);
            assert!(first.iter().all(|&i| chip_kind_of_action_id(i).is_some()));
        }
    }

    #[test]
    fn root_legal_ids_and_prior_over_them() {
        let s = state_with_chips(vec![chip(0, vec![Rot]), chip(1, vec![Rot]), chip(2, vec![Rot]), chip(3, vec![Rot])]);
        assert!(generate_tiling_actions(&s, 0).is_empty());
        let ids = legal_chip_ids(&s, 0, ChipStage::Root);
        assert_eq!(ids, vec![STOP_ACTION_ID, 397], "Reihe 3 (Index 2) und Aufhoeren");
        // Offene Platzierung: Aufhoeren illegal.
        let mut t = s.clone();
        let mut plate = build_dome_tile_pool()[2].clone();
        plate.tile_id = 200;
        t.players[0].dome_grid.place_dome_tile(plate, 0, 0).unwrap();
        t.players[0].pattern_lines[0].add_tiles(&[Rot]);
        assert!(!generate_tiling_actions(&t, 0).is_empty());
        assert!(!legal_chip_ids(&t, 0, ChipStage::Root).contains(&STOP_ACTION_ID));
        // Ohne Chips keine Reihe.
        let mut u = s.clone();
        u.players[0].bonus_chips.clear();
        assert_eq!(legal_chip_ids(&u, 0, ChipStage::Root), vec![STOP_ACTION_ID]);
        // Falsche Reihe in der Kinds-Stufe: keine IDs.
        assert!(legal_chip_ids(&s, 0, ChipStage::Kinds { row: 4, partial: &[] }).is_empty());
        // --- frueher eigener Test `prior_is_softmax_over_legal_ids_and_gated_by_width` ---
        {
            let s = state_with_chips(vec![chip(0, vec![Rot]), chip(1, vec![Rot]), chip(2, vec![Rot]), chip(3, vec![Rot])]);
            let n = crate::net_mcts::NUM_ACTIONS;
            let mut logits = vec![0.0f32; n];
            logits[397] = 2.0;
            logits[STOP_ACTION_ID] = 1.0;
            logits[300] = 50.0; // nicht legal in dieser Stufe, darf nicht zaehlen
            let pr = chip_prior(&s, 0, &logits, ChipStage::Root).unwrap();
            assert_eq!(pr.iter().map(|x| x.0).collect::<Vec<_>>(), vec![1, 397]);
            assert!((pr.iter().map(|x| x.1).sum::<f64>() - 1.0).abs() < 1e-12);
            let e = std::f64::consts::E;
            assert!((pr[1].1 - e / (1.0 + e)).abs() < 1e-9);
            // Kinds-Stufe: nur Rot (2) bzw. nach vier Rot der Abschluss.
            let k0 = chip_prior(&s, 0, &logits, ChipStage::Kinds { row: 2, partial: &[] }).unwrap();
            assert_eq!(k0, vec![(CHIP_KIND_ACTION_ID_BASE + 2, 1.0)]);
            let k4 = chip_prior(&s, 0, &logits, ChipStage::Kinds { row: 2, partial: &[2, 2, 2, 2] }).unwrap();
            assert_eq!(k4, vec![(CHIP_CONFIRM_ACTION_ID, 1.0)]);
            // 451er-Logits: kein Prior, kein Panic.
            assert!(chip_prior(&s, 0, &logits[..451], ChipStage::Root).is_none());
            let mut bad = logits.clone();
            bad[397] = f32::NAN;
            assert!(chip_prior(&s, 0, &bad, ChipStage::Root).is_none());
        }
    }

    /// Alte Netze: Bestandsnetz (Champion-Fixture, < 467 Ausgaenge) passiert das
    /// Tor nicht, auch bei gesetztem Spec-Feld; ohne Feld ohnehin nicht.
    #[test]
    fn narrow_net_does_not_pass_chip_gate() {
        let path = crate::net::test_champion_model_path();
        let net = Net::load_auto(path.to_str().unwrap()).expect("Champion-Netz fehlt");
        let w = net.policy_width().expect("Policy-Breite lesbar");
        assert!(w < crate::net_mcts::CHIP_POLICY_MIN_POLICY_WIDTH, "Testannahme: Fixture ist ein Altnetz ({w})");
        assert!(!crate::net_mcts::net_supports_chip_policy(&net));
        assert!(chip_prior_net(Some(&net), true).is_none());
        assert!(chip_prior_net(Some(&net), false).is_none());
        assert!(chip_prior_net(None, true).is_none());
        // Tore der Vorgaenger bleiben an ihren Schwellen.
        assert_eq!(crate::net_mcts::EXTENDED_NODES_MIN_POLICY_WIDTH, 414);
        assert_eq!(crate::net_mcts::TILING_POLICY_MIN_POLICY_WIDTH, 451);
        assert_eq!(crate::net_mcts::CHIP_POLICY_MIN_POLICY_WIDTH, 467);
    }
}
