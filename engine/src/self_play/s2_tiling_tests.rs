//! Netz-Tiling S2 (`PREREG_entity_net_tiling.md` par.4i, Arm g2-b23).
//!
//! Die Suchtests laufen auf dem Champion-Netz (Policy-Breite 415, also OHNE
//! Zell-Logits: die Priors sind dort gleichverteilt, der Blattwert kommt vom
//! Netz). `run_tiling_search` und `apply_s2_to_step` pruefen das Tor nicht
//! selbst, das tut nur `s2_tiling_net`; so sind Suche, Ziel und Determinismus
//! auch ohne ein 451er-Netz pruefbar. Ein Lauf durch die volle Spielschleife
//! MIT aktiver S2 braucht ein 451er-Netz und ist hier nicht abgedeckt.
use super::*;
use crate::round_end::TilingAction;

fn champion() -> Net {
    Net::load_auto(crate::net::test_champion_model_path().to_str().unwrap())
        .expect("Champion-Netz fehlt (models/champion.txt)")
}

/// Tiling-Stellung in Runde 1 mit mindestens zwei legalen Platzierungen fuer
/// Spieler 0: drei Kuppelplatten in Slot-Reihe 0, Musterreihe 0 voll in
/// einer Farbe, die auf mehr als einen Space passt. Findet die Suche keine
/// solche Stellung, ist das ein Testfehler (`panic!`), kein stilles
/// Ueberspringen.
pub(super) fn tiling_state_with_choices() -> GameState {
    find_tiling_state(3, |n| n >= 2)
}

/// Wie oben mit `slots` Kuppelplatten in Slot-Reihe 0; die erste Stellung,
/// deren Zahl legaler Platzierungen `want` erfuellt, sonst `panic!`.
fn find_tiling_state(slots: usize, want: impl Fn(usize) -> bool) -> GameState {
    let pool = crate::dome::build_dome_tile_pool();
    for seed in 0..40u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut s = crate::state::setup_new_game(["A".into(), "B".into()], 0, &mut rng);
        for p in s.players.iter_mut() {
            p.start_tile_pending = false;
        }
        s.phase = Phase::Tiling;
        s.current_player = 0;
        s.round_number = 2;
        for col in 0..slots {
            let tile = pool[(seed as usize * 3 + col) % pool.len()].clone();
            s.players[0].dome_grid.place_dome_tile(tile, 0, col).unwrap();
        }
        for color in crate::tile::TileColor::NORMAL {
            let mut t = s.clone();
            t.players[0].pattern_lines[0].add_tiles(&[color; 6]);
            if slots > 1 {
                t.players[0].pattern_lines[1].add_tiles(&[color; 6]);
            }
            if want(generate_tiling_actions(&t, 0).len()) {
                return t;
            }
        }
    }
    panic!("keine passende Tiling-Stellung gefunden (slots {slots})");
}

/// Die Minisuche waehlt eine legale Zelle; das completed-Q-Ziel liegt nur
/// auf den legalen Platzierungen (je Eintrag von `legal` genau ein Wert,
/// nichts daneben), ist nicht negativ und summiert zu 1; bei gleichem Seed
/// ist das Ergebnis bitgleich. Fuer alle drei registrierten Arme 8/16/32.
#[test]
fn s2_search_picks_legal_cell_with_normalized_target_and_is_deterministic() {
    let net = champion();
    let state = tiling_state_with_choices();
    let legal = generate_tiling_actions(&state, 0);
    for sims in [8u32, 16, 32] {
        let run = |seed: u64| {
            let mut rng = StdRng::seed_from_u64(seed);
            crate::tiling_search::run_tiling_search(&net, &state, 0, sims, &mut rng)
                .expect("Suche liefert ein Ergebnis")
        };
        let r = run(17);
        assert_eq!(r.legal, legal, "Kandidaten = legale Platzierungen, gleiche Reihenfolge");
        assert!(r.chosen < legal.len());
        assert_eq!(r.policy.len(), legal.len(), "Ziel nur ueber die legalen Zellen");
        assert!(r.policy.iter().all(|&p| p.is_finite() && p >= 0.0), "{:?}", r.policy);
        assert!((r.policy.iter().sum::<f64>() - 1.0).abs() < 1e-9, "Summe {:?}", r.policy);
        assert!(r.evals >= 2 && r.evals <= sims + 1, "sims {sims}: evals {}", r.evals);
        assert_eq!(run(17), r, "gleicher Seed, gleiches Ergebnis (sims {sims})");
    }
    // Ausserhalb der legalen Zellen: Zell-IDs des Ziels sind genau die der
    // legalen Platzierungen (illegale Zell-IDs kommen nicht vor).
    let ids: std::collections::BTreeSet<usize> = legal
        .iter()
        .map(|a| crate::features::tiling_cell_action_id(a.slot_row, a.slot_col, a.space_index))
        .collect();
    assert_eq!(ids.len(), legal.len(), "legale Platzierungen haben verschiedene Zell-IDs");
}

/// Ohne Sims, mit `pi` nicht am Zug und ohne Platzierung liefert die Suche
/// nichts (Aufrufer spielt den Bestand); bei genau einer Platzierung
/// One-hot ohne Vorwaertspass.
#[test]
fn s2_search_edge_cases() {
    let net = champion();
    let state = tiling_state_with_choices();
    let mut rng = StdRng::seed_from_u64(1);
    assert!(crate::tiling_search::run_tiling_search(&net, &state, 0, 0, &mut rng).is_none());
    assert!(crate::tiling_search::run_tiling_search(&net, &state, 1, 8, &mut rng).is_none());
    let mut empty = state.clone();
    empty.players[0].pattern_lines[0].tiles.clear();
    empty.players[0].pattern_lines[1].tiles.clear();
    assert!(generate_tiling_actions(&empty, 0).is_empty());
    assert!(crate::tiling_search::run_tiling_search(&net, &empty, 0, 8, &mut rng).is_none());
    // Genau eine Platzierung (eine Kuppelplatte, ein passender Space).
    let one = find_tiling_state(1, |n| n == 1);
    let r = crate::tiling_search::run_tiling_search(&net, &one, 0, 8, &mut rng).unwrap();
    assert_eq!((r.policy.clone(), r.chosen, r.evals), (vec![1.0], 0, 0));
}

/// `apply_s2_to_step`: nur `Place` wird angefasst; die Zelle ist legal, das
/// Ziel fuehrt die GESPIELTE Zelle als ersten Eintrag; der Record-Waehler ist
/// `"s2"` mit `s2_changed`/`s2_sims`/`s2_evals`. Chip- und Endschritte gehen
/// ohne S2-Entscheid durch.
#[test]
fn s2_apply_step_and_tiling_choice_field() {
    let net = champion();
    let state = tiling_state_with_choices();
    let legal = generate_tiling_actions(&state, 0);
    let upstream = legal[0];
    let seed = tiling_search_seed(4711, 3);
    let (step, d) = apply_s2_to_step(&state, 0, &net, 16, seed, TilingStep::Place(upstream));
    let d = d.expect("S2 hat entschieden");
    let TilingStep::Place(cell) = step else { panic!("S2 muss platzieren") };
    assert!(legal.contains(&cell));
    assert_eq!(d.policy[0].0, cell, "gespielte Zelle zuerst");
    assert_eq!(d.policy.len(), legal.len());
    let listed: Vec<TilingAction> = d.policy.iter().map(|(a, _)| *a).collect();
    assert!(legal.iter().all(|a| listed.contains(a)), "jede legale Zelle genau einmal");
    assert!((d.policy.iter().map(|(_, p)| p).sum::<f64>() - 1.0).abs() < 1e-9);
    assert_eq!(d.changed, cell != upstream);
    assert_eq!(d.sims, 16);
    let f = tiling_choice_field(&state.players[0], &step, None, None, Some(&d), None);
    assert_eq!(f["chooser"], json!("s2"));
    assert_eq!(f["s2_changed"], json!(d.changed));
    assert_eq!(f["s2_sims"], json!(16));
    assert_eq!(f["s2_evals"], json!(d.evals));
    // Gleicher Seed -> gleicher Entscheid.
    let (_, d2) = apply_s2_to_step(&state, 0, &net, 16, seed, TilingStep::Place(upstream));
    assert_eq!(d2.as_ref(), Some(&d));
    for other in [TilingStep::End, TilingStep::Chips { row: 1, chips: vec![0] }] {
        let (same, d) = apply_s2_to_step(&state, 0, &net, 16, seed, other.clone());
        assert_eq!(same, other);
        assert!(d.is_none());
    }
}

/// Tor: ohne Sims, ohne Netz, in Runde 5 und mit einem Netz unter 451
/// Ausgaengen gibt es keine S2.
#[test]
fn s2_is_off_without_field_round5_or_narrow_net() {
    let net = champion();
    let mut state = tiling_state_with_choices();
    assert!(s2_tiling_net(Some(&net), 0, &state).is_none(), "ohne Sims aus");
    assert!(s2_tiling_net(None, 16, &state).is_none(), "ohne Netz aus");
    let wide = crate::net_mcts::net_supports_tiling_policy(&net);
    assert_eq!(s2_tiling_net(Some(&net), 16, &state).is_some(), wide, "genau mit Tor an");
    state.round_number = 5;
    assert!(s2_tiling_net(Some(&net), 16, &state).is_none(), "Runde 5 bleibt Bestand");
}

/// Bitgleich zum Bestand: eine ganze Self-Play-Partie mit gesetztem
/// `tiling_search_sims` auf dem 415er-Champion (Tor zu) liefert dieselben
/// Records wie ohne Feld, bei gleichem Seed. Ohne Feld selbst sichert die
/// Paritaets-Fixture (`net_parity_champion.txt`) den Bestand.
#[test]
fn s2_field_on_narrow_net_keeps_records_bit_identical() {
    // Braucht ein Netz OHNE S1-Tor (Policy-Breite 415). Der Champion ist es nur, solange er ein
    // 2D-Netz ist; ein Entity-Champion hat das Tor (Promotion g3-b18s2), dann gibt es hier nichts
    // zu pruefen, und das Bestandsnetz der Fixture-Reihe uebernimmt (nie leer gruen: ohne eines
    // von beiden bricht der Test).
    let net = champion();
    let net = if crate::net_mcts::net_supports_tiling_policy(&net) {
        let narrow = crate::net::test_model_path("alphazero_v35-b16.onnx");
        Net::load_auto(narrow.to_str().unwrap())
            .expect("schmales Bestandsnetz fehlt (alphazero_v35-b16.onnx)")
    } else {
        net
    };
    assert!(
        !crate::net_mcts::net_supports_tiling_policy(&net),
        "Testannahme: das Netz hat kein S1-Tor (sonst pruefte der Test nichts)"
    );
    let play = |cfg: crate::net_mcts::SearchConfig| {
        let mut rng = StdRng::seed_from_u64(2026_12_07);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let (records, _excursion, _deviated) = play_net_self_play_game(
            &net, 8, crate::net_mcts::DEFAULT_C_PUCT, ids, ["A".into(), "B".into()], 0, "s2_bitgleich",
            &mut rng, false, true, false, None, None, 0, 2026_12_07, None, cfg, false,
        );
        serde_json::to_string(&records).unwrap()
    };
    let base = crate::net_mcts::SearchConfig::from_env();
    let with_field = crate::net_mcts::SearchConfig { tiling_search_sims: 16, ..base.clone() };
    assert_eq!(play(base), play(with_field));
}

#[test]
fn tiling_s2_line_format() {
    let mut stats = [[[0u32; 3]; 4]; 2];
    stats[1][0] = [4, 1, 37];
    let line = format_tiling_s2_line([0, 16], &stats);
    assert_eq!(
        line,
        "[tiling_s2] p0 s2=0 r1:0,0,0 r2:0,0,0 r3:0,0,0 r4:0,0,0 | p1 s2=16 r1:4,1,37 r2:0,0,0 r3:0,0,0 r4:0,0,0"
    );
}

/// Der Seed-Strom der Minisuche kollidiert mit keinem anderen Distinguisher
/// (Liste wie `label_seed_distinguisher_is_unique`, Stand 2026-12-07 per
/// Grep nach `DISTINGUISHER` in `engine/src`).
#[test]
fn tiling_search_distinguisher_is_unique() {
    let others: [(&str, u64); 13] = [
        ("RETURN_ORDER_SEED_DISTINGUISHER", RETURN_ORDER_SEED_DISTINGUISHER),
        ("RETURN_ORDER_NODE_SEED_DISTINGUISHER", RETURN_ORDER_NODE_SEED_DISTINGUISHER),
        ("DEVIATE_SEED_DISTINGUISHER", DEVIATE_SEED_DISTINGUISHER),
        ("EXCURSION_SEED_DISTINGUISHER", EXCURSION_SEED_DISTINGUISHER),
        ("LABEL_SEED_DISTINGUISHER", LABEL_SEED_DISTINGUISHER),
        ("TEACHER_SEED_DISTINGUISHER", TEACHER_SEED_DISTINGUISHER),
        ("DOME_DICE_SIDE_DISTINGUISHER", DOME_DICE_SIDE_DISTINGUISHER),
        ("DOME_DICE_SEED_DISTINGUISHER", DOME_DICE_SEED_DISTINGUISHER),
        ("DOME_DICE_SEARCH_SEED_DISTINGUISHER", DOME_DICE_SEARCH_SEED_DISTINGUISHER),
        ("TIEBREAK_SIDE_DISTINGUISHER", TIEBREAK_SIDE_DISTINGUISHER),
        ("MOON_ORDER_SEARCH_SEED_DISTINGUISHER", crate::net_mcts::MOON_ORDER_SEARCH_SEED_DISTINGUISHER),
        ("ROUND_TRANSITION_LEAF_SEED_DISTINGUISHER", crate::round_transition::ROUND_TRANSITION_LEAF_SEED_DISTINGUISHER),
        ("TIE_MIRROR_SEED_DISTINGUISHER", crate::tie_mirror::TIE_MIRROR_SEED_DISTINGUISHER),
    ];
    for (name, v) in others {
        assert_ne!(TILING_SEARCH_SEED_DISTINGUISHER, v, "Tiling-Such-Distinguisher kollidiert mit {name}");
    }
    assert_ne!(TILING_SEARCH_SEED_DISTINGUISHER, 0xA5A5_A5A5_A5A5_A5A5, "lokale Konstante asym_preference_side");
}
