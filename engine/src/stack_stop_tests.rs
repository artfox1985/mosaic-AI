//! Abnahmen K2/K3/K4 (`evaluations/PREREG_entity_search_generations.md` par.3):
//! eigener Engine-Zug "aufhoeren" (`Action::StopDrawStack`), verdeckte
//! Vorderseiten vor dem Aufhoeren in Zuegen, Netzeingang, Determinisierung und
//! Anzeige, bekannte Platten aus dem eigenen Rueckgabeblock sichtbar.
//!
//! Zwillinge: zwei Zustaende, die sich nur darin unterscheiden, dass eine
//! gezogene Platte gegen eine TYPGLEICHE Platte getauscht ist. Liegt der
//! Tauschpartner im unbekannten Praefix und ist die gezogene Platte unbekannt,
//! muss vor dem Aufhoeren alles gleich sein (U-Zwilling); ist die gezogene
//! Platte aus dem eigenen Rueckgabeblock (bekannt), muss sich der Eingang
//! unterscheiden (K-Zwilling); nach dem Aufhoeren unterscheiden sich beide.

use rand::rngs::StdRng;
use rand::seq::IndexedRandom;
use rand::SeedableRng;
use serde_json::Value;

use crate::features::{features_for_layout, state_to_features, state_to_features_direct, INPUT_SIZE, NUM_PLANES_CHANNELS};
use crate::game::{can_stop_draw_stack, drafting_actions, generate_draw_stack_moves, Game};
use crate::moves::Action;
use crate::net::InputLayout;
use crate::pending_stage::{PENDING_STAGE_ONLY_INPUT_SIZE, PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE};
use crate::serialize::{json_to_state, json_to_state_exact, state_to_json, state_to_json_exact, state_to_view_json};
use crate::state::{GameState, KnownPoolBlock, Phase, NUM_PLAYERS};
use crate::supply_demand::SUPPLY_DEMAND_INPUT_SIZE;

/// Alle Layouts, die ein Netz heute haben kann (Flach 888/936/1790/1838 und
/// Planes+Flat mit denselben Flachbreiten).
fn layouts() -> Vec<InputLayout> {
    let widths = [INPUT_SIZE, SUPPLY_DEMAND_INPUT_SIZE, PENDING_STAGE_ONLY_INPUT_SIZE, PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE];
    let mut out: Vec<InputLayout> = widths.iter().map(|&w| InputLayout::Flat(w)).collect();
    for w in widths {
        out.push(InputLayout::PlanesPlusFlat { c: NUM_PLANES_CHANNELS, h: 6, w: 6, flat: w });
    }
    out
}

fn all_inputs(st: &GameState) -> Vec<Vec<f32>> {
    layouts().into_iter().map(|l| features_for_layout(l, st)).collect()
}

/// Zufallspartie mit Tor an (beide Sitze) bis zu einem Zustand, in dem der
/// Spieler am Zug einen Stapelzug beginnen kann und danach eine Wahl haette.
pub(crate) fn state_before_first_draw(seed: u64) -> Option<Game> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut game = Game { state: crate::state::setup_new_game(["P1".into(), "P2".into()], 0, &mut rng) };
    for p in game.state.players.iter_mut() {
        p.start_tile_pending = false;
    }
    game.state.stack_stop_node = [true; NUM_PLAYERS];
    for _ in 0..200 {
        if game.state.phase != Phase::Drafting {
            return None;
        }
        let st = &game.state;
        let pl = &st.players[st.current_player];
        if st.pending_stack_draw.is_empty()
            && st.pending_dome_choice.is_none()
            && st.dome_tile_pool.len() >= 6
            && crate::game::can_draw_stack_peek(st)
            && pl.can_place_dome_tile(st.round_number)
            && !pl.dome_grid.empty_slots().is_empty()
            && seed % 3 <= st.round_number as u64
        {
            return Some(game);
        }
        let actions: Vec<Action> = drafting_actions(&game.state)
            .into_iter()
            .filter(|a| !matches!(a, Action::DrawStackPeek))
            .collect();
        let a = actions.choose(&mut rng)?.clone();
        game.apply_drafting(&a).ok()?;
    }
    None
}

fn exact(st: &GameState) -> String {
    state_to_json_exact(st, false).to_string()
}

/// U-Zwilling: zwei unbekannte gezogene Platten, Tauschpartner im Praefix.
/// Gibt (Original, Zwilling) zurueck.
pub(crate) fn unknown_twins(seed: u64) -> Option<(Game, Game)> {
    let mut a = state_before_first_draw(seed)?;
    a.apply_drafting(&Action::DrawStackPeek).ok()?;
    a.apply_drafting(&Action::DrawStackPeek).ok()?;
    if !can_stop_draw_stack(&a.state) {
        return None;
    }
    assert!(a.state.stack_faces_hidden());
    assert_eq!(a.state.pending_stack_draw_known, vec![false, false]);
    let want = a.state.pending_stack_draw[0].is_special_type();
    let prefix = a.state.dome_pool_unknown_prefix_len();
    let j = (0..prefix).find(|&j| a.state.dome_tile_pool[j].is_special_type() == want)?;
    let mut b = Game { state: a.state.clone() };
    let st = &mut b.state;
    std::mem::swap(&mut st.pending_stack_draw[0], &mut st.dome_tile_pool[j]);
    Some((a, b))
}

/// K-Zwilling: der Stapel besteht nur aus zwei Bloecken, oben der EIGENE des
/// Ziehenden; die gezogene Platte ist bekannt. Tauschpartner typgleich aus dem
/// fremden Block.
fn known_twins(seed: u64) -> Option<(Game, Game)> {
    let mut a = state_before_first_draw(seed)?;
    let me = a.state.current_player;
    let n = a.state.dome_tile_pool.len();
    a.state.dome_pool_known_blocks =
        vec![KnownPoolBlock { len: 2, returner: me }, KnownPoolBlock { len: n - 2, returner: 1 - me }];
    assert!(crate::state::dome_pool_knowledge_is_consistent(&a.state));
    a.apply_drafting(&Action::DrawStackPeek).ok()?;
    if !can_stop_draw_stack(&a.state) {
        return None;
    }
    assert_eq!(a.state.pending_stack_draw_known, vec![true], "Platte aus dem eigenen Block muss bekannt sein");
    let want = a.state.pending_stack_draw[0].is_special_type();
    // Pool jetzt: [1 eigene | n-2 fremde]; Tauschpartner im fremden Block.
    let j = (1..a.state.dome_tile_pool.len()).find(|&j| a.state.dome_tile_pool[j].is_special_type() == want)?;
    let mut b = Game { state: a.state.clone() };
    let st = &mut b.state;
    std::mem::swap(&mut st.pending_stack_draw[0], &mut st.dome_tile_pool[j]);
    Some((a, b))
}

fn synthetic_logits(width: usize, seed: u64) -> Vec<f32> {
    use rand::RngExt as _;
    let mut r = StdRng::seed_from_u64(seed);
    (0..width).map(|_| r.random_range(-2.0f32..2.0)).collect()
}

#[test]
fn twin_states_differing_in_hidden_drawn_plate_look_alike_before_stop() {
    let mut twins = 0;
    for seed in 0..60u64 {
        let Some((a, b)) = unknown_twins(seed) else { continue };
        twins += 1;
        assert_ne!(exact(&a.state), exact(&b.state), "seed {seed}: Testaufbau, Zwillinge muessen sich unterscheiden");
        // Zugliste.
        assert_eq!(drafting_actions(&a.state), drafting_actions(&b.state), "seed {seed}: Zugliste");
        assert_eq!(drafting_actions(&a.state), vec![Action::DrawStackPeek, Action::StopDrawStack], "seed {seed}");
        // Netzeingang, alle Layouts.
        assert_eq!(all_inputs(&a.state), all_inputs(&b.state), "seed {seed}: Netzeingang sieht Vorderseiten");
        // JSON-Pfad gleich dem Direktpfad, und auch er gleich ueber die Zwillinge.
        assert_eq!(state_to_features(&state_to_json(&a.state, false)), state_to_features_direct(&a.state), "seed {seed}");
        assert_eq!(
            state_to_features(&state_to_json(&a.state, false)),
            state_to_features(&state_to_json(&b.state, false)),
            "seed {seed}: JSON-Pfad"
        );
        // Anzeige.
        assert_eq!(state_to_view_json(&a.state, false, a.state.current_player), state_to_view_json(&b.state, false, b.state.current_player), "seed {seed}: UI-Sicht");
        // Wurzel-Priors mit synthetischen Logits, 415 und 414 breit.
        for width in [415usize, 414] {
            let logits = synthetic_logits(width, seed);
            assert_eq!(
                crate::net_mcts::untried_priors_for_test(&a.state, &logits),
                crate::net_mcts::untried_priors_for_test(&b.state, &logits),
                "seed {seed}: Priors Breite {width}"
            );
        }
        // Determinisierung mit gleichem Seed: dieselbe Welt.
        let cp = a.state.current_player;
        let (mut da, mut db) = (a.state.clone(), b.state.clone());
        crate::net_mcts::determinize_hidden_information_for(&mut da, cp, &mut StdRng::seed_from_u64(seed ^ 77));
        crate::net_mcts::determinize_hidden_information_for(&mut db, cp, &mut StdRng::seed_from_u64(seed ^ 77));
        assert_eq!(exact(&da), exact(&db), "seed {seed}: Determinisierung sieht Vorderseiten");
        // Nach dem Aufhoeren: verschieden.
        let (mut sa, mut sb) = (Game { state: a.state.clone() }, Game { state: b.state.clone() });
        sa.apply_drafting(&Action::StopDrawStack).unwrap();
        sb.apply_drafting(&Action::StopDrawStack).unwrap();
        assert!(!sa.state.stack_faces_hidden());
        assert_ne!(all_inputs(&sa.state)[0], all_inputs(&sb.state)[0], "seed {seed}: nach Stop gleich (888)");
        assert_ne!(all_inputs(&sa.state)[2], all_inputs(&sb.state)[2], "seed {seed}: nach Stop gleich (1790)");
        assert_ne!(drafting_actions(&sa.state), drafting_actions(&sb.state), "seed {seed}: Wahlliste nach Stop gleich");
        assert_ne!(state_to_view_json(&sa.state, false, sa.state.current_player), state_to_view_json(&sb.state, false, sb.state.current_player), "seed {seed}: UI nach Stop");
    }
    assert!(twins >= 15, "zu wenige U-Zwillinge: {twins}");
}

#[test]
fn known_twin_differs_before_stop() {
    let mut twins = 0;
    for seed in 0..60u64 {
        let Some((a, b)) = known_twins(seed) else { continue };
        twins += 1;
        assert_eq!(drafting_actions(&a.state), drafting_actions(&b.state), "seed {seed}: Zugliste ist vorderseitenfrei");
        let (ia, ib) = (all_inputs(&a.state), all_inputs(&b.state));
        for (k, (x, y)) in ia.iter().zip(ib.iter()).enumerate() {
            assert_ne!(x, y, "seed {seed}: Layout {k} sieht die bekannte Platte nicht");
        }
        assert_ne!(state_to_view_json(&a.state, false, a.state.current_player), state_to_view_json(&b.state, false, b.state.current_player), "seed {seed}: UI");
        let view = state_to_view_json(&a.state, false, a.state.current_player);
        assert_eq!(view["pending_stack_draw"][0]["known"], Value::Bool(true), "seed {seed}: bekannte Platte in der Sicht");
        // Determinisierung aus Sicht des Ziehenden laesst die bekannte Platte stehen.
        let cp = a.state.current_player;
        let mut da = a.state.clone();
        crate::net_mcts::determinize_hidden_information_for(&mut da, cp, &mut StdRng::seed_from_u64(seed));
        assert_eq!(da.pending_stack_draw, a.state.pending_stack_draw, "seed {seed}: bekannte Platte ersetzt");
        // Aus fremdem Blick (None) gilt sie als unbekannt; hier ist das
        // unbekannte Praefix leer (der Stapel besteht nur aus Bloecken), also
        // gibt es keinen Tauschpartner, und der Typ bleibt in jedem Fall.
        for s2 in 0..5u64 {
            let mut dn = a.state.clone();
            crate::state::determinize_dome_pool(&mut dn, None, &mut StdRng::seed_from_u64(s2));
            assert_eq!(dn.pending_stack_draw[0].is_special_type(), a.state.pending_stack_draw[0].is_special_type());
        }
    }
    assert!(twins >= 10, "zu wenige K-Zwillinge: {twins}");
}

/// Determinisierung vor dem Aufhoeren: Typ je gezogener Position, Multimenge
/// von Praefix plus gezogenen Platten, Bloecke und Typ der obersten Platte
/// bleiben; ohne verdeckte gezogene Platte (Tor aus) ist sie der Bestand.
#[test]
fn determinization_before_stop_keeps_types_and_redistributes_identities() {
    let mut checked = 0;
    let mut moved = 0;
    for seed in 0..40u64 {
        let Some((a, _)) = unknown_twins(seed) else { continue };
        let st = &a.state;
        let sorted = |v: Vec<usize>| {
            let mut v = v;
            v.sort_unstable();
            v
        };
        let hidden_set = |s: &GameState| {
            let p = s.dome_pool_unknown_prefix_len();
            sorted(s.dome_tile_pool[..p].iter().chain(s.pending_stack_draw.iter()).map(|t| t.tile_id).collect())
        };
        for s2 in 0..10u64 {
            let mut d = st.clone();
            crate::state::determinize_dome_pool(&mut d, Some(st.current_player), &mut StdRng::seed_from_u64(s2));
            assert_eq!(hidden_set(&d), hidden_set(st), "seed {seed}: Multimenge");
            for (x, y) in d.pending_stack_draw.iter().zip(st.pending_stack_draw.iter()) {
                assert_eq!(x.is_special_type(), y.is_special_type(), "seed {seed}: Typ je Position");
            }
            assert_eq!(d.dome_tile_pool[0].is_special_type(), st.dome_tile_pool[0].is_special_type(), "seed {seed}: oberste");
            assert_eq!(d.dome_pool_known_blocks, st.dome_pool_known_blocks);
            if d.pending_stack_draw != st.pending_stack_draw {
                moved += 1;
            }
            checked += 1;
        }
        // Tor aus: gezogene Platten bleiben stehen, RNG-Verbrauch wie das
        // alte Praefix-Mischen.
        let mut off = st.clone();
        off.stack_stop_node = [false; NUM_PLAYERS];
        let mut old = off.clone();
        let mut r1 = StdRng::seed_from_u64(5);
        crate::state::determinize_dome_pool(&mut off, Some(st.current_player), &mut r1);
        assert_eq!(off.pending_stack_draw, st.pending_stack_draw, "seed {seed}: Tor aus darf nichts ziehen");
        let mut r2 = StdRng::seed_from_u64(5);
        old.stack_stop_node = [true; NUM_PLAYERS];
        old.stack_draw_stopped = true; // nach dem Aufhoeren: ebenfalls Bestand
        crate::state::determinize_dome_pool(&mut old, Some(st.current_player), &mut r2);
        assert_eq!(off.dome_tile_pool, old.dome_tile_pool, "seed {seed}: Bestandspfad weicht ab");
        use rand::RngExt as _;
        assert_eq!(r1.random::<u64>(), r2.random::<u64>(), "seed {seed}: RNG-Verbrauch");
    }
    assert!(checked >= 100, "nur {checked}");
    assert!(moved > checked / 4, "Determinisierung tauscht zu selten: {moved}/{checked}");
}

/// Liste nach dem Aufhoeren = alte Wahlzug-Liste (Tor aus), Stop legal genau
/// dann, wenn die alte Liste Wahlen hat; vor dem Aufhoeren nur Peek/Stop/Pass.
#[test]
fn stop_legality_matches_choice_list_and_list_after_stop_is_the_old_one() {
    let (mut pre_states, mut stops) = (0u64, 0u64);
    for seed in 0..30u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = Game { state: crate::state::setup_new_game(["P1".into(), "P2".into()], 0, &mut rng) };
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        game.state.stack_stop_node = [true; NUM_PLAYERS];
        for _ in 0..400 {
            if game.state.phase != Phase::Drafting {
                break;
            }
            let st = &game.state;
            if st.stack_faces_hidden() {
                pre_states += 1;
                let mut old = st.clone();
                old.stack_stop_node = [false; NUM_PLAYERS];
                let old_choices: Vec<Action> =
                    drafting_actions(&old).into_iter().filter(|a| matches!(a, Action::ChooseDrawStackSlot(_))).collect();
                assert_eq!(can_stop_draw_stack(st), !old_choices.is_empty(), "seed {seed}: Stop-Legalitaet");
                assert_eq!(can_stop_draw_stack(st), !generate_draw_stack_moves(st).is_empty());
                let acts = drafting_actions(st);
                assert!(
                    acts.iter().all(|a| matches!(a, Action::DrawStackPeek | Action::StopDrawStack | Action::Pass)),
                    "seed {seed}: vor Stop {acts:?}"
                );
                if can_stop_draw_stack(st) {
                    let mut g2 = Game { state: st.clone() };
                    g2.apply_drafting(&Action::StopDrawStack).unwrap();
                    assert_eq!(drafting_actions(&g2.state), old_choices, "seed {seed}: Liste nach Stop");
                    // Nach dem Aufhoeren kein Peek, keine zweite Stop.
                    assert!(g2.apply_drafting(&Action::DrawStackPeek).is_err());
                    assert!(g2.apply_drafting(&Action::StopDrawStack).is_err());
                    stops += 1;
                }
                // Vor dem Aufhoeren keine Wahl.
                if let Some(c) = old_choices.first() {
                    let mut g3 = Game { state: st.clone() };
                    assert!(g3.apply_drafting(c).is_err(), "seed {seed}: Wahl vor Stop angenommen");
                }
            }
            let actions = drafting_actions(&game.state);
            let Some(a) = actions.choose(&mut rng).cloned() else { break };
            if game.apply_drafting(&a).is_err() {
                break;
            }
            // Nach der Wahl ist das Flag weg.
            if game.state.pending_stack_draw.is_empty() {
                assert!(!game.state.stack_draw_stopped && game.state.pending_stack_draw_known.is_empty());
            }
        }
    }
    assert!(pre_states >= 50 && stops >= 30, "zu wenige Stapelzustaende: {pre_states} / {stops}");
}

/// Tor aus: Stop nie legal, nie angeboten, `apply_drafting` lehnt ab.
#[test]
fn gate_off_never_offers_stop() {
    for seed in 0..10u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = Game { state: crate::state::setup_new_game(["P1".into(), "P2".into()], 0, &mut rng) };
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        for _ in 0..200 {
            if game.state.phase != Phase::Drafting {
                break;
            }
            let acts = drafting_actions(&game.state);
            assert!(!acts.contains(&Action::StopDrawStack), "seed {seed}");
            assert!(Game { state: game.state.clone() }.apply_drafting(&Action::StopDrawStack).is_err());
            assert!(!game.state.stack_faces_hidden());
            let Some(a) = acts.choose(&mut rng).cloned() else { break };
            if game.apply_drafting(&a).is_err() {
                break;
            }
        }
    }
}

/// Paritaet `action_to_id_direct` gegen den JSON-Pfad und Features direkt
/// gegen JSON in Zufallspartien MIT Tor (also mit Stop-Zustaenden).
#[test]
fn id_and_feature_parity_with_gate_on() {
    let mut stop_seen = 0;
    for seed in 0..20u64 {
        let mut rng = StdRng::seed_from_u64(seed ^ 0xA5);
        let mut game = Game { state: crate::state::setup_new_game(["P1".into(), "P2".into()], 0, &mut rng) };
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        game.state.stack_stop_node = [true; NUM_PLAYERS];
        for step in 0..120 {
            if game.state.phase != Phase::Drafting {
                break;
            }
            let acts = drafting_actions(&game.state);
            for a in &acts {
                let via_json = crate::features::action_to_id(&crate::self_play::action_to_env_dict(&game.state, a));
                let direct = crate::self_play::action_to_id_direct(&game.state, a);
                assert_eq!(direct, via_json, "seed {seed} step {step}: {a:?}");
                if matches!(a, Action::StopDrawStack) {
                    assert_eq!(direct, 414);
                    stop_seen += 1;
                }
            }
            let via_json = state_to_features(&state_to_json(&game.state, true));
            assert_eq!(state_to_features_direct(&game.state), via_json, "seed {seed} step {step}: Features");
            // Peek bevorzugt, damit Stapelzuege haeufig sind.
            let a = if acts.contains(&Action::DrawStackPeek) && step % 3 != 0 {
                Action::DrawStackPeek
            } else {
                acts.choose(&mut rng).cloned().unwrap()
            };
            if game.apply_drafting(&a).is_err() {
                break;
            }
        }
    }
    assert!(stop_seen >= 20, "zu wenige Stop-Zustaende: {stop_seen}");
}

/// Serialisierung additiv: Roundtrip exakt und tolerant, Bestand ohne Tor
/// bytegleich (keine neuen Schluessel).
#[test]
fn serialization_roundtrip_of_new_fields() {
    let mut checked = 0;
    for seed in 0..30u64 {
        let Some((a, _)) = known_twins(seed).or_else(|| unknown_twins(seed)) else { continue };
        for stopped in [false, true] {
            let mut st = a.state.clone();
            if stopped {
                let mut g = Game { state: st };
                g.apply_drafting(&Action::StopDrawStack).unwrap();
                st = g.state;
            }
            // exakt
            let v = state_to_json_exact(&st, false);
            let back = json_to_state_exact(&v).expect("exakter Roundtrip");
            assert_eq!(back.stack_stop_node, st.stack_stop_node, "seed {seed}");
            assert_eq!(back.stack_draw_stopped, st.stack_draw_stopped, "seed {seed}");
            assert_eq!(back.pending_stack_draw_known, st.pending_stack_draw_known, "seed {seed}");
            assert_eq!(state_to_json_exact(&back, false), v, "seed {seed}: exaktes JSON");
            // tolerant: Felder zurueck, gezogene Platten nicht doppelt im Pool.
            let w = state_to_json(&st, false);
            let lenient = json_to_state(&w, &mut StdRng::seed_from_u64(1)).expect("toleranter Roundtrip");
            assert_eq!(lenient.stack_draw_stopped, st.stack_draw_stopped, "seed {seed}");
            if st.stack_faces_hidden() {
                assert_eq!(lenient.pending_stack_draw_known, st.pending_stack_draw_known, "seed {seed}");
            }
            let mut pool: Vec<usize> = lenient.dome_tile_pool.iter().map(|t| t.tile_id).collect();
            pool.sort_unstable();
            let mut want: Vec<usize> = st.dome_tile_pool.iter().map(|t| t.tile_id).collect();
            want.sort_unstable();
            assert_eq!(pool, want, "seed {seed}: Pool nach tolerantem Roundtrip");
            checked += 1;
        }
        // Tor aus, kein Stapelzug: keine neuen Schluessel.
        let mut plain = a.state.clone();
        plain.stack_stop_node = [false; NUM_PLAYERS];
        plain.pending_stack_draw.clear();
        plain.pending_stack_draw_known.clear();
        let j = state_to_json(&plain, false);
        for k in ["stack_draw_stopped", "pending_stack_draw_known", "stack_faces_hidden"] {
            assert!(j.get(k).is_none(), "seed {seed}: {k} im Bestands-JSON");
        }
        let je = state_to_json_exact(&plain, false);
        for k in ["stack_stop_node_exact", "pending_stack_draw_known_exact"] {
            assert!(je.get(k).is_none(), "seed {seed}: {k} im Bestands-JSON");
        }
    }
    assert!(checked >= 20, "nur {checked}");
}

/// K4: die Anzeige-Sicht zeigt vor dem Aufhoeren nur Rueckseiten und keine
/// Wahlzuege; `state_to_json` bleibt vollstaendig; nach dem Aufhoeren ist die
/// Sicht gleich `state_to_json`.
#[test]
fn ui_view_hides_fronts_until_stop() {
    let mut checked = 0;
    for seed in 0..30u64 {
        let Some((a, _)) = unknown_twins(seed) else { continue };
        let view = state_to_view_json(&a.state, false, a.state.current_player);
        let full = state_to_json(&a.state, false);
        for t in view["pending_stack_draw"].as_array().unwrap() {
            assert_eq!(t["hidden"], Value::Bool(true), "seed {seed}");
            assert!(t.get("spaces").is_none() && t.get("id").is_none(), "seed {seed}: Vorderseite in der Sicht");
        }
        for t in full["pending_stack_draw"].as_array().unwrap() {
            assert!(t.get("spaces").is_some(), "seed {seed}: state_to_json unvollstaendig");
        }
        let types: Vec<&str> = view["valid_moves"].as_array().unwrap().iter().filter_map(|m| m["type"].as_str()).collect();
        assert!(!types.contains(&"dome_stack_choose"), "seed {seed}: Wahl in der Sicht");
        assert!(types.contains(&"dome_stack_stop"), "seed {seed}: Stop fehlt");
        let mut g = Game { state: a.state.clone() };
        g.apply_drafting(&Action::StopDrawStack).unwrap();
        // Nach dem Stop sieht der Ziehende seine Platten und Zuege wie in
        // `state_to_json` (unaufgedeckte Bonuschips verdeckt die Sicht seit
        // par.10.7 immer, darum feldweise).
        let (vs, fs) = (state_to_view_json(&g.state, false, g.state.current_player), state_to_json(&g.state, false));
        for k in ["pending_stack_draw", "valid_moves", "dome_pool_view", "dome_pool_mask"] {
            assert_eq!(vs[k], fs[k], "seed {seed}: nach Stop, Feld {k}");
        }
        checked += 1;
    }
    assert!(checked >= 15, "nur {checked}");
}

/// Wahl bei gleichem Seed (Netzsuche mit dem Champion, wenige Sims): die
/// U-Zwillinge muessen dieselbe Aktion waehlen.
#[test]
fn net_search_choice_equal_on_unknown_twins() {
    let path = crate::net::test_champion_model_path();
    let net = crate::net::Net::load_auto(path.to_str().unwrap()).expect("Champion-Netz fehlt (models/champion.txt)");
    let cfg = crate::net_mcts::SearchConfig::from_env();
    let mut checked = 0;
    for seed in 0..40u64 {
        let Some((a, b)) = unknown_twins(seed) else { continue };
        let (mut sa, mut sb) = (a.state.clone(), b.state.clone());
        for st in [&mut sa, &mut sb] {
            st.extended_action_nodes = [true; NUM_PLAYERS];
        }
        let ca = crate::net_mcts::net_search_drafting_action(&net, &sa, 24, 1.5, false, &mut StdRng::seed_from_u64(seed), &cfg);
        let cb = crate::net_mcts::net_search_drafting_action(&net, &sb, 24, 1.5, false, &mut StdRng::seed_from_u64(seed), &cfg);
        assert_eq!(ca, cb, "seed {seed}: Wahl haengt an verdeckten Vorderseiten");
        assert!(matches!(ca, Some(Action::DrawStackPeek) | Some(Action::StopDrawStack)), "seed {seed}: {ca:?}");
        checked += 1;
        if checked >= 12 {
            break;
        }
    }
    assert!(checked >= 8, "nur {checked}");
}

/// K2-Rueckfall fuer 414er-Netze: virtuelles Logit fuer "aufhoeren". Bei
/// gleichen Logits ist P(aufhoeren) im neuen Zug genau die Summe, die das Netz
/// im alten zusammengelegten Zug (Tor aus) auf alle Wahlen gelegt haette, und
/// P(weiterziehen) bleibt gleich. Ein 415er-Netz liest dagegen sein echtes
/// Logit 414.
#[test]
fn virtual_stop_logit_equals_old_choice_mass() {
    let mut checked = 0;
    for seed in 0..40u64 {
        let Some((a, _)) = unknown_twins(seed) else { continue };
        let st = &a.state;
        let mut old = st.clone();
        old.stack_stop_node = [false; NUM_PLAYERS];
        let logits = synthetic_logits(414, seed ^ 0x51);
        let new_p = crate::net_mcts::untried_priors_for_test(st, &logits);
        let old_p = crate::net_mcts::untried_priors_for_test(&old, &logits);
        let p_stop: f64 = new_p.iter().filter(|(a, _)| matches!(a, Action::StopDrawStack)).map(|(_, p)| *p as f64).sum();
        let p_choices: f64 =
            old_p.iter().filter(|(a, _)| matches!(a, Action::ChooseDrawStackSlot(_))).map(|(_, p)| *p as f64).sum();
        let peek_new: f64 = new_p.iter().filter(|(a, _)| matches!(a, Action::DrawStackPeek)).map(|(_, p)| *p as f64).sum();
        let peek_old: f64 = old_p.iter().filter(|(a, _)| matches!(a, Action::DrawStackPeek)).map(|(_, p)| *p as f64).sum();
        assert!(p_choices > 0.0, "seed {seed}: Testaufbau");
        assert!((p_stop - p_choices).abs() < 1e-5, "seed {seed}: P(stop) {p_stop} != Summe alt {p_choices}");
        assert!((peek_new - peek_old).abs() < 1e-5, "seed {seed}: P(peek) {peek_new} != {peek_old}");
        // 415 breit: das echte Logit 414 zaehlt, nicht das virtuelle.
        let mut wide = logits.clone();
        wide.push(-30.0);
        let wide_p = crate::net_mcts::untried_priors_for_test(st, &wide);
        let p_stop_wide: f64 =
            wide_p.iter().filter(|(a, _)| matches!(a, Action::StopDrawStack)).map(|(_, p)| *p as f64).sum();
        assert!(p_stop_wide < 1e-6, "seed {seed}: 415er-Netz liest nicht sein eigenes Logit ({p_stop_wide})");
        assert_eq!(crate::net_mcts::policy_logit_for_id(st, &wide, 414), -30.0);
        checked += 1;
    }
    assert!(checked >= 15, "nur {checked}");
}

/// Die Schwelle der Zusatzknoten haengt seit K2 an einer eigenen Konstante:
/// ein 414er-Netz behaelt Mond- und Rueckgabeknoten.
#[test]
fn extended_nodes_threshold_is_frozen_at_414() {
    assert_eq!(crate::net_mcts::EXTENDED_NODES_MIN_POLICY_WIDTH, 414);
    // S1 (2026-12-03): 36 Zell-IDs angehaengt, das Tor oben bleibt bei 414.
    assert_eq!(crate::net_mcts::NUM_ACTIONS, 451);
    let path = crate::net::test_champion_model_path();
    let net = crate::net::Net::load_auto(path.to_str().unwrap()).expect("Champion-Netz fehlt");
    assert!(net.policy_width().is_some_and(|w| w >= 414), "Testannahme: Champion hat >= 414 Ausgaenge");
    assert!(crate::net_mcts::net_supports_extended_action_nodes(&net), "414er-Netz verliert die Zusatzknoten");
    assert!(crate::net_mcts::net_supports_stack_stop_node(&net));
}

// ═══════════════════════════════════════════════════════════════════════════
// K8 (`PREREG_entity_search_generations.md` par.10.4 F1, Regel 2026-11-30):
// in einem FREMDEN Rueckgabeblock kennt der Blickende nur Laenge und
// Typ-Multimenge. Zwei Zustaende, die sich nur in den Designs (oder der
// Reihenfolge) eines fremden Blocks unterscheiden, muessen fuer ihn dieselbe
// Netzeingabe und mit gleichem Seed dieselbe determinisierte Welt ergeben.
// ═══════════════════════════════════════════════════════════════════════════

/// Spielbeginn mit einem eigenen Block (2 Platten, Spieler 0) und einem
/// fremden Block (4 Platten, Spieler 1) am unteren Ende; Blick = Spieler 0 am
/// Zug. Nur Seeds, deren fremder Block beide Typen enthaelt.
fn k8_base(seed: u64) -> Option<GameState> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut s = crate::state::setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
    for p in s.players.iter_mut() {
        p.start_tile_pending = false;
    }
    s.note_dome_pool_return(2, 0);
    s.note_dome_pool_return(4, 1);
    assert_eq!(s.current_player, 0);
    let n = s.dome_tile_pool.len();
    let sp = s.dome_tile_pool[n - 4..].iter().filter(|t| t.is_special_type()).count();
    if sp == 0 || sp == 4 {
        return None;
    }
    Some(s)
}

/// Zwilling 1: eine Platte des fremden Blocks gegen eine TYPGLEICHE Platte
/// des unbekannten Praefix getauscht (andere Design-Menge, gleiche Typfolge).
fn k8_swap_with_prefix(base: &GameState) -> Option<GameState> {
    let mut s = base.clone();
    let n = s.dome_tile_pool.len();
    let p = s.dome_pool_unknown_prefix_len();
    let j = n - 4;
    let want = s.dome_tile_pool[j].is_special_type();
    let k = (0..p).find(|&k| s.dome_tile_pool[k].is_special_type() == want)?;
    s.dome_tile_pool.swap(j, k);
    Some(s)
}

/// Zwilling 2: der fremde Block in anderer Reihenfolge (die Typfolge aendert
/// sich, weil der Block beide Typen enthaelt).
fn k8_rotate_foreign(base: &GameState) -> GameState {
    let mut s = base.clone();
    let n = s.dome_tile_pool.len();
    s.dome_tile_pool[n - 4..].rotate_left(1);
    s
}

fn pool_ids(s: &GameState) -> Vec<usize> {
    s.dome_tile_pool.iter().map(|t| t.tile_id).collect()
}

fn sorted_ids(mut v: Vec<usize>) -> Vec<usize> {
    v.sort_unstable();
    v
}

/// Abnahme (a): Zwillinge sehen fuer Spieler 0 dasselbe und determinisieren
/// gleich (direkt und ueber den Wurzelpfad samt Chip-Mischung).
#[test]
fn k8_twins_differing_in_foreign_block_designs_determinize_alike() {
    let mut twins = 0;
    for seed in 0..40u64 {
        let Some(base) = k8_base(seed) else { continue };
        let mut cands = vec![k8_rotate_foreign(&base)];
        cands.extend(k8_swap_with_prefix(&base));
        for twin in cands {
            twins += 1;
            assert_ne!(exact(&base), exact(&twin), "seed {seed}: Testaufbau, Zwilling muss sich unterscheiden");
            assert_eq!(all_inputs(&base), all_inputs(&twin), "seed {seed}: Netzeingabe sieht den fremden Block");
            for s2 in 0..10u64 {
                let (mut a, mut b) = (base.clone(), twin.clone());
                crate::state::determinize_dome_pool(&mut a, Some(0), &mut StdRng::seed_from_u64(s2));
                crate::state::determinize_dome_pool(&mut b, Some(0), &mut StdRng::seed_from_u64(s2));
                assert_eq!(exact(&a), exact(&b), "seed {seed}/{s2}: Determinisierung sieht den fremden Block");
                let (mut ra, mut rb) = (base.clone(), twin.clone());
                crate::net_mcts::determinize_hidden_information_for(&mut ra, 0, &mut StdRng::seed_from_u64(s2));
                crate::net_mcts::determinize_hidden_information_for(&mut rb, 0, &mut StdRng::seed_from_u64(s2));
                assert_eq!(exact(&ra), exact(&rb), "seed {seed}/{s2}: Wurzelpfad sieht den fremden Block");
                assert_eq!(all_inputs(&ra), all_inputs(&rb), "seed {seed}/{s2}: Netzeingabe der Wurzelwelt");
            }
        }
    }
    assert!(twins >= 30, "zu wenige K8-Zwillinge: {twins}");
}

/// Abnahmen (b) und (d): je fremdem Block Laenge und Typ-Multimenge, eigener
/// Block positionsgleich, Typ der obersten Platte, Gesamt-Multimenge; die
/// Designs und die Typfolge des fremden Blocks werden tatsaechlich neu
/// gezogen.
#[test]
fn k8_foreign_block_keeps_length_and_types_own_block_and_multiset_stay() {
    let (mut checked, mut designs_moved, mut order_moved) = (0, 0, 0);
    for seed in 0..40u64 {
        let Some(base) = k8_base(seed) else { continue };
        let n = base.dome_tile_pool.len();
        let (own, foreign) = (n - 6..n - 4, n - 4..n);
        let types = |s: &GameState, r: std::ops::Range<usize>| -> Vec<bool> {
            s.dome_tile_pool[r].iter().map(|t| t.is_special_type()).collect()
        };
        let n_special = |s: &GameState, r: std::ops::Range<usize>| types(s, r).into_iter().filter(|x| *x).count();
        for s2 in 0..20u64 {
            let mut d = base.clone();
            crate::state::determinize_dome_pool(&mut d, Some(0), &mut StdRng::seed_from_u64(s2));
            assert_eq!(d.dome_pool_known_blocks, base.dome_pool_known_blocks);
            assert_eq!(d.dome_tile_pool.len(), n);
            assert_eq!(d.dome_tile_pool[own.clone()], base.dome_tile_pool[own.clone()], "seed {seed}: eigener Block");
            assert_eq!(n_special(&d, foreign.clone()), n_special(&base, foreign.clone()), "seed {seed}: Typen fremd");
            assert_eq!(n_special(&d, 0..n - 6), n_special(&base, 0..n - 6), "seed {seed}: Typen Praefix");
            assert_eq!(d.dome_tile_pool[0].is_special_type(), base.dome_tile_pool[0].is_special_type(), "oberste");
            assert_eq!(sorted_ids(pool_ids(&d)), sorted_ids(pool_ids(&base)), "seed {seed}: Gesamt-Multimenge");
            if sorted_ids(pool_ids(&d)[foreign.clone()].to_vec()) != sorted_ids(pool_ids(&base)[foreign.clone()].to_vec()) {
                designs_moved += 1;
            }
            if types(&d, foreign.clone()) != types(&base, foreign.clone()) {
                order_moved += 1;
            }
            checked += 1;
        }
    }
    assert!(checked >= 200, "nur {checked}");
    assert!(designs_moved > checked / 2, "Design-Menge des fremden Blocks zu selten neu: {designs_moved}/{checked}");
    assert!(order_moved > checked / 4, "Typfolge des fremden Blocks zu selten neu: {order_moved}/{checked}");
}

/// K8 zusammen mit K2: verdeckte gezogene Platten und ein fremder Block bilden
/// EINE unbekannte Menge. Zwilling: eine verdeckte gezogene Platte gegen eine
/// typgleiche Platte des fremden Blocks getauscht.
#[test]
fn k8_hidden_drawn_plates_and_foreign_block_share_one_unknown_set() {
    let (mut twins, mut checked) = (0, 0);
    for seed in 0..60u64 {
        let Some((g, _)) = unknown_twins(seed) else { continue };
        let mut base = g.state.clone();
        let cp = base.current_player;
        if base.dome_pool_unknown_prefix_len() < 4 {
            continue;
        }
        base.note_dome_pool_return(3, 1 - cp);
        let n = base.dome_tile_pool.len();
        let want = base.pending_stack_draw[0].is_special_type();
        let Some(j) = (n - 3..n).find(|&j| base.dome_tile_pool[j].is_special_type() == want) else { continue };
        let mut twin = base.clone();
        std::mem::swap(&mut twin.pending_stack_draw[0], &mut twin.dome_tile_pool[j]);
        twins += 1;
        let all_ids = |s: &GameState| {
            sorted_ids(s.dome_tile_pool.iter().chain(s.pending_stack_draw.iter()).map(|t| t.tile_id).collect())
        };
        let sp = |s: &GameState| s.dome_tile_pool[n - 3..].iter().filter(|t| t.is_special_type()).count();
        for s2 in 0..10u64 {
            let (mut a, mut b) = (base.clone(), twin.clone());
            crate::state::determinize_dome_pool(&mut a, Some(cp), &mut StdRng::seed_from_u64(s2));
            crate::state::determinize_dome_pool(&mut b, Some(cp), &mut StdRng::seed_from_u64(s2));
            assert_eq!(exact(&a), exact(&b), "seed {seed}/{s2}: Zwilling determinisiert verschieden");
            assert_eq!(all_ids(&a), all_ids(&base), "seed {seed}/{s2}: Gesamt-Multimenge");
            for (x, y) in a.pending_stack_draw.iter().zip(base.pending_stack_draw.iter()) {
                assert_eq!(x.is_special_type(), y.is_special_type(), "seed {seed}: Typ je gezogener Position");
            }
            assert_eq!(sp(&a), sp(&base), "seed {seed}: Typen des fremden Blocks");
            assert_eq!(a.dome_tile_pool[0].is_special_type(), base.dome_tile_pool[0].is_special_type());
            checked += 1;
        }
    }
    assert!(twins >= 5, "zu wenige K2/K8-Zwillinge: {twins}");
    assert!(checked >= 50, "nur {checked}");
}

// ═══════════════════════════════════════════════════════════════════════════
// par.10.7: Anzeige-JSON je Betrachter (`state_to_view_json(.., viewer)`).
// ═══════════════════════════════════════════════════════════════════════════

/// Der Nicht-Ziehende sieht gezogene Platten nur als Rueckseiten, vor UND nach
/// dem Aufhoeren des Ziehenden; die Kuppelstapel-Maske zaehlt sie fuer ihn als
/// ungesehen; seine Zugliste ist leer.
#[test]
fn view_of_non_drawer_hides_drawn_plates_even_after_stop() {
    let mut checked = 0;
    for seed in 0..30u64 {
        let Some((a, _)) = unknown_twins(seed) else { continue };
        let cp = a.state.current_player;
        let other = 1 - cp;
        let mut g = Game { state: a.state.clone() };
        for stopped in [false, true] {
            if stopped {
                g.apply_drafting(&Action::StopDrawStack).unwrap();
            }
            let view = state_to_view_json(&g.state, false, other);
            let drawn = view["pending_stack_draw"].as_array().unwrap();
            assert_eq!(drawn.len(), g.state.pending_stack_draw.len());
            for (t, real) in drawn.iter().zip(g.state.pending_stack_draw.iter()) {
                assert_eq!(t["hidden"], Value::Bool(true), "seed {seed}, stop {stopped}");
                assert!(t.get("id").is_none() && t.get("spaces").is_none(), "seed {seed}: Vorderseite fuer den Gegner");
                assert_eq!(t["type"], Value::from(if real.is_special_type() { "special" } else { "wild" }));
                assert_eq!(view["dome_pool_mask"][real.tile_id], Value::from(1), "seed {seed}: Maske");
            }
            assert_eq!(view["valid_moves"], Value::Array(vec![]), "seed {seed}: Zugliste des Wartenden");
        }
        // Der Ziehende selbst sieht nach dem Stop die Vorderseiten.
        let own = state_to_view_json(&g.state, false, cp);
        assert!(own["pending_stack_draw"][0].get("spaces").is_some(), "seed {seed}: Ziehender nach Stop");
        assert!(!own["valid_moves"].as_array().unwrap().is_empty());
        checked += 1;
    }
    assert!(checked >= 15, "nur {checked}");
}

/// `dome_pool_view` aus Sicht des Betrachters: Designs nur fuer SEINE Bloecke.
#[test]
fn view_dome_pool_view_follows_the_viewer() {
    let mut checked = 0;
    for seed in 0..20u64 {
        let Some(base) = k8_base(seed) else { continue };
        assert_eq!(base.current_player, 0);
        for viewer in [0usize, 1] {
            let view = state_to_view_json(&base, false, viewer);
            let blocks = view["dome_pool_view"]["blocks"].as_array().unwrap();
            assert_eq!(blocks.len(), 2);
            for (b, returner) in blocks.iter().zip([0usize, 1]) {
                let own = returner == viewer;
                assert_eq!(b["own"], Value::Bool(own), "seed {seed}, viewer {viewer}");
                assert_eq!(b["designs"].is_null(), !own, "seed {seed}, viewer {viewer}: designs");
                assert_eq!(b["designs_ordered"].is_null(), !own);
                assert_eq!(b["types"].is_null(), !own);
            }
        }
        // Betrachter am Zug: dieselbe Sicht wie `state_to_json` (Records).
        assert_eq!(state_to_view_json(&base, false, 0)["dome_pool_view"], state_to_json(&base, false)["dome_pool_view"]);
        checked += 1;
    }
    assert!(checked >= 5, "nur {checked}");
}

/// Unaufgedeckte Bonuschips ohne Identitaet; aufgedeckte unveraendert;
/// `state_to_json` bleibt vollstaendig.
#[test]
fn view_hides_unrevealed_bonus_chips() {
    let (mut hidden, mut revealed) = (0, 0);
    for seed in 0..10u64 {
        let Some(base) = k8_base(seed) else { continue };
        for viewer in [0usize, 1] {
            let view = state_to_view_json(&base, false, viewer);
            let full = state_to_json(&base, false);
            for (i, f) in base.factories.iter().enumerate() {
                let (vc, fc) = (&view["factories"][i]["bonus_chip"], &full["factories"][i]["bonus_chip"]);
                match (&f.bonus_chip, f.bonus_chip_revealed) {
                    (Some(_), false) => {
                        assert_eq!(vc, &serde_json::json!({ "hidden": true }), "seed {seed}");
                        assert!(fc.get("id").is_some(), "state_to_json muss vollstaendig bleiben");
                        hidden += 1;
                    }
                    _ => {
                        assert_eq!(vc, fc);
                        revealed += 1;
                    }
                }
            }
        }
    }
    assert!(hidden >= 10, "zu wenige verdeckte Chips geprueft: {hidden} (offen/leer {revealed})");
}

/// Offene Startsetzung: die Zugliste gehoert dem Setzenden (`player`), nicht
/// `current_player`.
#[test]
fn view_start_placement_moves_belong_to_the_placing_player() {
    let mut rng = StdRng::seed_from_u64(1);
    let st = crate::state::setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
    let full = state_to_json(&st, false);
    let entry = &full["valid_moves"][0];
    assert_eq!(entry["type"], Value::from("start_tile_pending"));
    let placer = entry["player"].as_u64().unwrap() as usize;
    assert_eq!(state_to_view_json(&st, false, placer)["valid_moves"], full["valid_moves"]);
    assert_eq!(state_to_view_json(&st, false, 1 - placer)["valid_moves"], Value::Array(vec![]));
}

/// DAgger-Lehrer, Abnahme 2 (`PREREG_entity_search_generations.md` par.6): an
/// einem Stapelzug-Zustand VOR dem Aufhoeren ist das Lehrer-Ziel eine
/// Verteilung (Summe 1) nur ueber Weiterziehen/Aufhoeren, und es haengt nicht
/// an den verdeckten Vorderseiten (U-Zwillinge, gleicher Seed, gleiches Ziel).
#[test]
fn dagger_teacher_label_before_stop_is_peek_or_stop_only() {
    let path = crate::net::test_champion_model_path();
    let net = crate::net::Net::load_auto(path.to_str().unwrap()).expect("Champion-Netz fehlt (models/champion.txt)");
    let t = crate::self_play::TeacherConfig {
        net: &net,
        sims: 24,
        search_config: crate::net_mcts::SearchConfig::from_env(),
        c_puct: 1.5,
        add_root_noise: true,
        deterministic: false,
    };
    let mut checked = 0;
    for seed in 0..40u64 {
        let Some((a, b)) = unknown_twins(seed) else { continue };
        let (mut sa, mut sb) = (a.state.clone(), b.state.clone());
        for st in [&mut sa, &mut sb] {
            st.extended_action_nodes = [true; NUM_PLAYERS];
        }
        let actions = drafting_actions(&sa);
        assert!(actions.len() >= 2, "seed {seed}: kein echter Entscheid");
        assert!(
            actions.iter().all(|x| matches!(x, Action::DrawStackPeek | Action::StopDrawStack)),
            "seed {seed}: vor dem Aufhoeren andere Aktionen {actions:?}"
        );
        let la = crate::self_play::teacher_drafting_label(&t, &sa, &actions, seed, 7);
        let lb = crate::self_play::teacher_drafting_label(&t, &sb, &drafting_actions(&sb), seed, 7);
        let mut sum = 0.0;
        for e in &la.policy {
            let ty = e["action"]["type"].as_str().expect("type");
            assert!(ty == "dome_stack_peek" || ty == "dome_stack_stop", "seed {seed}: {ty}");
            sum += e["prob"].as_f64().expect("prob");
        }
        assert!((sum - 1.0).abs() < 1e-6, "seed {seed}: Summe {sum}");
        assert!(la.root_q.is_some(), "seed {seed}: echte Suche ohne root_q");
        assert_eq!(la.policy, lb.policy, "seed {seed}: Lehrer-Ziel haengt an verdeckten Vorderseiten");
        checked += 1;
        if checked >= 10 {
            break;
        }
    }
    assert!(checked >= 6, "nur {checked}");
}
