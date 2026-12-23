//! Perspektiv-Test des Kodierers (Netz-Audit, Pruefung (4),
//! `evaluations/PREREG_entity_search_generations.md` Abschnitt "Pruefkanaele").
//!
//! Der Kodierer ist ego-relativ (`features.rs` Abschnitt 5: Reihenfolge
//! `[current_player, 1 - current_player]`). Werden die beiden Spielerbretter
//! samt allem, was am Spielerindex haengt, getauscht und `current_player`
//! umgedreht, sieht der Spieler am Zug dieselbe Stellung. Flachvektor,
//! Ebenen und Buchungswerte muessen dann BITGLEICH sein. Prueft den Kodierer,
//! nicht das Netz.
//!
//! Am Spielerindex haengen in `GameState` (state.rs, Feldliste gelesen
//! 2026-12-03): `players`, `current_player`, `first_player_next_round`,
//! `extended_action_nodes`, `stack_stop_node`, `tiling_done`,
//! `dome_pool_known_blocks[].returner`, `dome_dice_pin.player`; im
//! Spielerbrett `player_id` (board.rs:230). `pending_dome_choice`,
//! `pending_moon_order`, `pending_return_order` tragen keinen Spielerindex
//! (moves.rs:89-151).

#[cfg(test)]
mod tests {
    use crate::features::{state_to_features_direct, state_to_planes_direct};
    use crate::game::{drafting_actions, Game, TilingMove};
    use crate::margin_booked::margin_booked_values_direct;
    use crate::state::{setup_new_game, GameState, Phase};
    use crate::tiling_solver::TilingStep;
    use rand::rngs::StdRng;
    use rand::seq::IndexedRandom;
    use rand::SeedableRng;

    /// Ganze Zufallspartie, Muster `margin_booked.rs` Tests
    /// (`random_full_game_states`): Drafting zufaellig, Tiling ueber den
    /// Heuristik-Loeser.
    fn random_full_game_states(seed: u64) -> Vec<GameState> {
        random_full_game_states_with(seed, false)
    }

    /// `nodes`: Teilzug-Knoten beider Spieler an (Form der g4-Erzeugung), sonst Bestand.
    fn random_full_game_states_with(seed: u64, nodes: bool) -> Vec<GameState> {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = Game { state: setup_new_game(["P1".into(), "P2".into()], 0, &mut rng) };
        if nodes {
            game.state.extended_action_nodes = [true, true];
            game.state.stack_stop_node = [true, true];
        }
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

    /// Dieselbe Stellung mit vertauschten Spielerindizes.
    fn swap_perspective(s: &GameState) -> GameState {
        let mut t = s.clone();
        t.players.swap(0, 1);
        for (i, p) in t.players.iter_mut().enumerate() {
            p.player_id = i;
        }
        t.current_player = 1 - s.current_player;
        t.first_player_next_round = 1 - s.first_player_next_round;
        t.extended_action_nodes.swap(0, 1);
        t.stack_stop_node.swap(0, 1);
        t.tiling_done.swap(0, 1);
        for b in t.dome_pool_known_blocks.iter_mut() {
            b.returner = 1 - b.returner;
        }
        if let Some(pin) = t.dome_dice_pin.as_mut() {
            pin.player = 1 - pin.player;
        }
        t
    }

    fn first_diff(a: &[f32], b: &[f32]) -> Option<(usize, f32, f32)> {
        a.iter().zip(b).enumerate().find(|(_, (x, y))| x.to_bits() != y.to_bits()).map(|(i, (x, y))| (i, *x, *y))
    }

    /// 200 Stellungen: 20 Partien, je 10 gleichmaessig verteilte Zustaende.
    #[test]
    fn encoder_is_invariant_under_player_swap() {
        let mut checked = 0usize;
        let mut failures: Vec<String> = Vec::new();
        let mut control_differs = 0usize;
        for seed in 0..20u64 {
            let states = random_full_game_states(20261203 + seed);
            let n = states.len();
            for k in 0..10 {
                let s = &states[(k * (n - 1)) / 9];
                if s.players.len() != 2 {
                    continue;
                }
                let t = swap_perspective(s);
                checked += 1;
                let tag = format!("Seed {seed}, Zustand {}, Runde {}, Phase {:?}", (k * (n - 1)) / 9, s.round_number, s.phase);
                let (fa, fb) = (state_to_features_direct(s), state_to_features_direct(&t));
                assert_eq!(fa.len(), fb.len());
                if let Some((i, x, y)) = first_diff(&fa, &fb) {
                    failures.push(format!("{tag}: Flachvektor Index {i}: {x} gegen {y}"));
                }
                let (pa, pb) = (state_to_planes_direct(s), state_to_planes_direct(&t));
                if let Some((i, x, y)) = first_diff(&pa, &pb) {
                    failures.push(format!("{tag}: Ebenen Index {i}: {x} gegen {y}"));
                }
                let (ba, bb) = (margin_booked_values_direct(s), margin_booked_values_direct(&t));
                if let Some((i, x, y)) = first_diff(&ba, &bb) {
                    failures.push(format!("{tag}: Buchung Index {i}: {x} gegen {y}"));
                }
                // Gegenprobe: nur die Bretter tauschen, current_player stehen lassen. Dann sieht der
                // Spieler am Zug das GEGNER-Brett als eigenes; der Vektor muss sich aendern, sonst
                // besteht der Test oben trivial.
                let mut u = t.clone();
                u.current_player = s.current_player;
                if first_diff(&fa, &state_to_features_direct(&u)).is_some() {
                    control_differs += 1;
                }
            }
        }
        assert_eq!(checked, 200, "Stellungen geprueft");
        assert!(control_differs >= 190, "Gegenprobe: nur {control_differs} von 200 Vektoren aendern sich");
        assert!(failures.is_empty(), "{} Abweichungen:\n{}", failures.len(), failures.join("\n"));
    }

    /// Eingang der g4-Netze (Breite 1127): loeserfrei mit Formel V2, dazu Zwischenstufen-Block,
    /// Chip-Gedaechtnis und Buchung. Partien mit Teilzug-Knoten, damit offene Teilzuege vorkommen.
    #[test]
    fn g4_input_blocks_are_invariant_under_player_swap() {
        use crate::chip_memory::chip_memory_values_direct;
        use crate::feature_formula::FeatureFormula;
        use crate::features::state_to_features_direct_no_solver_with_formula;
        use crate::pending_stage::{pending_stage_values, EnvStage};
        let blocks = |s: &GameState| {
            [
                ("Flach V2 loeserfrei", state_to_features_direct_no_solver_with_formula(s, FeatureFormula::V2)),
                ("Zwischenstufe", pending_stage_values(s, EnvStage::from_state(s))),
                ("Chip-Gedaechtnis", chip_memory_values_direct(s)),
                ("Buchung", margin_booked_values_direct(s).to_vec()),
            ]
        };
        let (mut checked, mut with_stage) = (0usize, 0usize);
        let mut failures: Vec<String> = Vec::new();
        for seed in 0..12u64 {
            for (i, s) in random_full_game_states_with(20261223 + seed, true).iter().enumerate() {
                let (a, b) = (blocks(s), blocks(&swap_perspective(s)));
                assert_eq!(a.iter().map(|(_, v)| v.len()).sum::<usize>(), 1127, "Eingangsbreite");
                checked += 1;
                with_stage += usize::from(a[1].1.iter().any(|x| *x != 0.0));
                for ((name, x), (_, y)) in a.iter().zip(&b) {
                    if let Some((k, u, v)) = first_diff(x, y) {
                        failures.push(format!("Seed {seed}, Zustand {i}: {name} Index {k}: {u} gegen {v}"));
                    }
                }
            }
        }
        println!("Zustaende {checked}, davon mit offenem Teilzug {with_stage}");
        assert!(with_stage >= 100, "nur {with_stage} von {checked} Zustaenden mit offenem Teilzug");
        assert!(failures.is_empty(), "{} Abweichungen:\n{}", failures.len(), failures[..failures.len().min(20)].join("\n"));
    }
}
