// ═══════════════════════════════════════════════════════════════════════════
// Klasse W: Wuerfel und erzwungener Plattenzug (PREREG_asymmetric_selfplay.md
// par.2/par.3a, Bauplan 4.2-4.7, Tests 8.1 Nr. 6-9, 12-17, 19)
// ═══════════════════════════════════════════════════════════════════════════
use super::*;
use crate::state::dome_pool_knowledge_is_consistent;
use rand::rngs::StdRng;
use rand::SeedableRng;

fn champion_net() -> Net {
    let path = crate::net::test_champion_model_path();
    Net::load_auto(path.to_str().unwrap())
        .unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e}) -- nie leer gruen (Nutzer-Regel)"))
}

fn dice_cfg(net: &Net, side: usize) -> DomeDiceConfig<'_> {
    DomeDiceConfig {
        side,
        net,
        place_sims: 16,
        return_sims: 8,
        c_puct: crate::net_mcts::DEFAULT_C_PUCT,
        search_config: SearchConfig::from_env(),
    }
}

/// Runde 1 nach beiden Startsetzungen (Startspieler 0 am Zug, Stapel 13).
fn round_one_game(seed: u64, extended_nodes: bool) -> Game {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut game = Game::start(
        ["W".into(), "G".into()],
        0,
        sample_valid_scoring_ids(3, &mut rng),
        &mut rng,
    );
    for pi in [1, 0] {
        let (t, r, c, rot) = choose_start_placement(&game.state, pi).unwrap();
        apply_start_placement(&mut game.state, pi, t, r, c, rot).unwrap();
    }
    game.state.extended_action_nodes = [extended_nodes, extended_nodes];
    game
}

/// Wuerfelwurf genau so, wie `apply_forced_dome_move` ihn macht.
fn roll_for(state: &GameState, game_seed: u64, forced_index: u64) -> Option<DiceRoll> {
    let mut rng = StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(
        game_seed ^ DOME_DICE_SEED_DISTINGUISHER,
        forced_index,
    ));
    roll_dome_dice(state, state.extended_action_nodes[state.current_player], return_order_random_p(), None, &mut rng)
}

/// Erster Partie-Seed, dessen Wurf `pred` erfuellt (der Wuerfel ist eine
/// reine Funktion -- so laesst sich ein bestimmter Wurf erzwingen).
fn seed_where(state: &GameState, forced_index: u64, pred: impl Fn(&DiceRoll) -> bool) -> u64 {
    (0u64..100_000)
        .find(|&s| roll_for(state, s, forced_index).is_some_and(|r| pred(&r)))
        .expect("Wurf in 100.000 Seeds nicht gefunden")
}

#[test]
fn dome_dice_knob_parsers() {
    assert_eq!(parse_dome_dice_flag("1"), Some(true));
    assert_eq!(parse_dome_dice_flag(" 0 "), Some(false));
    assert_eq!(parse_dome_dice_flag(""), Some(false));
    assert_eq!(parse_dome_dice_flag("2"), None);
    assert_eq!(parse_dome_dice_flag("true"), None);
    assert_eq!(parse_dome_dice_sims("600"), Some(600));
    assert_eq!(parse_dome_dice_sims("0"), None);
    assert_eq!(parse_dome_dice_sims("-5"), None);
    assert_eq!(parse_dome_dice_sims("x"), None);
    // par.5d: ganze Zahl 1..4.
    assert_eq!(parse_dome_dice_last_round("1"), Some(1));
    assert_eq!(parse_dome_dice_last_round(" 2 "), Some(2));
    assert_eq!(parse_dome_dice_last_round("4"), Some(4));
    assert_eq!(DOME_DICE_LAST_ROUND_DEFAULT, 4);
    for bad in ["0", "5", "-1", "1.5", "", "x"] {
        assert_eq!(parse_dome_dice_last_round(bad), None, "{bad:?}");
    }
}

/// par.5d: die EINE Rundengrenze. `None` und `Some(4)` decken die
/// Plattenrunden 1..4 ab (Bestand); `dome_dice_open_state` verlangt
/// zusaetzlich Runde >= 1 und < 5.
#[test]
fn dice_phase_round_rule() {
    for r in 0..=5u32 {
        assert_eq!(in_dome_dice_phase(r, None), r <= 4);
        assert_eq!(in_dome_dice_phase(r, Some(4)), r <= 4);
        assert_eq!(in_dome_dice_phase(r, Some(1)), r <= 1);
        assert_eq!(in_dome_dice_phase(r, Some(2)), r <= 2);
    }
    let st = round_one_game(9, true).state;
    let mut r2 = st.clone();
    r2.round_number = 2;
    for (s, last, want) in
        [(&st, Some(1), true), (&r2, Some(1), false), (&r2, Some(2), true), (&r2, None, true), (&r2, Some(4), true)]
    {
        assert_eq!(dome_dice_open_state(s, last), want, "Runde {} Grenze {last:?}", s.round_number);
    }
    let w = st.current_player;
    let slot = drafting_actions(&r2).into_iter().find(|a| matches!(a, Action::ChooseDomeSlot(_))).unwrap();
    assert!(!dome_dice_triggers(&r2, w, w, &slot, Some(1)), "nach der Wuerfelphase kein Ausloeser");
    assert!(dome_dice_triggers(&r2, w, w, &slot, Some(2)));
}

/// Test 6 (par.5b): Quelle gleichverteilt ueber die belegten Auslageplaetze
/// und die oberste Stapelplatte; ein leerer Auslageplatz faellt weg.
#[test]
fn dice_source_is_uniform_over_display_slots_and_stack_top() {
    let base = round_one_game(3, true);
    for display_n in [3usize, 2, 1] {
        let mut st = base.state.clone();
        st.dome_display.truncate(display_n);
        assert!(!st.dome_tile_pool.is_empty());
        let mut by_tile: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
        let mut stack = 0usize;
        let n = 8000u64;
        for s in 0..n {
            match roll_for(&st, s, 0).unwrap().source {
                DiceRollSource::Display { tile_id } => *by_tile.entry(tile_id).or_default() += 1,
                DiceRollSource::Stack { depth, depth_max } => {
                    assert_eq!((depth, depth_max), (1, 1), "Stapel heisst oberste Platte");
                    stack += 1;
                }
            }
        }
        assert_eq!(by_tile.len(), display_n);
        let e = n as f64 / (display_n + 1) as f64;
        for k in by_tile.values().copied().chain([stack]) {
            assert!((0.9..1.1).contains(&(k as f64 / e)), "Auslage {display_n}: {k} gegen {e:.0}");
        }
    }
}

/// Test 7 (E6/E7/E8): Rueckfaelle der Quelle.
#[test]
fn dice_source_falls_back_when_display_or_stack_empty() {
    let base = round_one_game(4, true);
    let mut no_display = base.state.clone();
    no_display.dome_display.clear();
    let mut no_stack = base.state.clone();
    no_stack.dome_tile_pool.clear();
    no_stack.dome_pool_known_blocks.clear();
    for s in 0u64..200 {
        assert!(matches!(roll_for(&no_display, s, 0).unwrap().source, DiceRollSource::Stack { .. }));
        assert!(matches!(roll_for(&no_stack, s, 0).unwrap().source, DiceRollSource::Display { .. }));
    }
}

#[test]
fn dice_source_none_when_both_empty() {
    let mut st = round_one_game(5, true).state;
    st.dome_display.clear();
    st.dome_tile_pool.clear();
    st.dome_pool_known_blocks.clear();
    assert!(roll_for(&st, 1, 0).is_none());
}

/// Test 12 (E11): Runde 4 mit einer Platte im Stapel und leerer Auslage.
#[test]
fn round_four_single_stack_plate() {
    let mut st = round_one_game(6, true).state;
    st.round_number = 4;
    st.dome_tile_pool.truncate(1);
    st.dome_pool_known_blocks.clear();
    st.dome_display.clear();
    for s in 0u64..100 {
        let r = roll_for(&st, s, 0).unwrap();
        assert_eq!(r.source, DiceRollSource::Stack { depth: 1, depth_max: 1 });
        assert!(r.return_first.is_none() && r.return_order.is_none(), "kein Rest, keine Rueckgabe");
    }
}

/// Test 8 (par.5b): Stapelquelle = oberste Platte. R1, Stand 5 -> 4 (eine
/// Ziehung, 1 Punkt), Stapel 13 -> 12, keine Rueckgabe, die gelegte Platte
/// ist die vormals oberste; Platzwahl-Record mit dem Zustand VOR der
/// Platzwahl (eine Platte gezogen).
#[test]
fn dice_stack_draw_takes_the_top_plate_for_one_point() {
    let net = champion_net();
    let mut game = round_one_game(7, crate::net_mcts::net_supports_extended_action_nodes(&net));
    let w = game.state.current_player;
    assert_eq!(game.state.dome_tile_pool.len(), 13);
    assert_eq!(game.state.players[w].score, 5, "Startstand 5 (board.rs)");
    let top_id = game.state.dome_tile_pool[0].tile_id;
    let seed = seed_where(&game.state, 0, |r| matches!(r.source, DiceRollSource::Stack { .. }));
    let cfg = dice_cfg(&net, w);
    let out = apply_forced_dome_move(&mut game, &cfg, seed, 0, 1).expect("erzwungener Zug");
    assert_eq!((out.from_stack, out.depth, out.depth_max), (true, 1, 1));
    let rec = out.place_record.as_ref().expect("Platzwahl-Record");
    assert_eq!(rec["state"]["pending_stack_draw"].as_array().map(|a| a.len()), Some(1));
    assert_eq!(rec["dice_place_ids"].as_array().unwrap().len(), out.slots);
    assert_eq!(out.from_prefix + out.from_own_block + out.from_foreign_block, 1);
    assert_eq!(out.paid, 1);
    assert_eq!(game.state.players[w].score, 4);
    assert_eq!(game.state.dome_tile_pool.len(), 12);
    assert!(dome_pool_knowledge_is_consistent(&game.state));
    assert!(game.state.dome_dice_pin.is_none());
    assert!(game.state.pending_stack_draw.is_empty());
    assert_eq!(game.state.current_player, 1 - w, "Zug beendet");
    let placed: Vec<usize> =
        game.state.players[w].dome_grid.dome_slots.iter().flatten().flatten().map(|t| t.tile_id).collect();
    assert!(placed.contains(&top_id), "die oberste Platte liegt");
}

/// Test 13 (E12): letzte Platte, ein einziger Platz -> keine Suche.
#[test]
fn single_slot_skips_the_search() {
    let net = champion_net();
    let mut game = round_one_game(8, true);
    let w = game.state.current_player;
    let filler = game.state.dome_tile_pool[0].clone();
    let empty = game.state.players[w].dome_grid.empty_slots();
    for &(r, c) in &empty[1..] {
        game.state.players[w].dome_grid.dome_slots[r][c] = Some(filler.clone());
    }
    assert_eq!(game.state.players[w].dome_grid.empty_slots().len(), 1);
    let seed = seed_where(&game.state, 0, |r| matches!(r.source, DiceRollSource::Display { .. }));
    let out = apply_forced_dome_move(&mut game, &dice_cfg(&net, w), seed, 0, 1).unwrap();
    assert_eq!(out.slots, 1, "ein Kandidat: Platz ohne Suche angewandt");
    assert!(out.place_record.is_none(), "par.3c: ohne Wahl kein Platzwahl-Record");
    assert!(game.state.players[w].dome_grid.empty_slots().is_empty());
}

/// Test 19 (E18/F1/F7): der Ausloeser liest die TATSAECHLICH gespielte
/// Aktion -- auch eine, die Weg C eingesetzt hat.
#[test]
fn deviation_choosing_plate_triggers_dice() {
    let game = round_one_game(9, true);
    let st = &game.state;
    let w = st.current_player;
    let actions = drafting_actions(st);
    let slot = actions.iter().find(|a| matches!(a, Action::ChooseDomeSlot(_))).unwrap().clone();
    let stone = actions.iter().find(|a| matches!(a, Action::Stone(_))).unwrap().clone();
    assert!(dome_dice_triggers(st, w, w, &slot, None));
    assert!(dome_dice_triggers(st, w, w, &Action::DrawStackPeek, None), "F7: Stapel wie Auslage");
    assert!(!dome_dice_triggers(st, w, w, &stone, None));
    assert!(!dome_dice_triggers(st, 1 - w, w, &slot, None), "nur die Wuerfel-Seite");
    let mut mid = st.clone();
    mid.pending_stack_draw.push(mid.dome_tile_pool[0].clone());
    assert!(!dome_dice_triggers(&mid, w, w, &Action::DrawStackPeek, None), "offener Teilzug loest nicht aus");
    let mut r5 = st.clone();
    r5.round_number = 5;
    assert!(!dome_dice_triggers(&r5, w, w, &slot, None));
}

/// Test 16: Seitenwahl 50:50 und die 2x2-Tafel mit dem Startspieler, der
/// in `run_net_self_play` aus dem Partie-RNG kommt (gleiche Ableitung hier).
#[test]
fn dome_dice_side_balance() {
    let n = 10_000u64;
    let mut table = [[0u32; 2]; 2];
    for i in 0..n {
        let game_seed = 12345u64.wrapping_add(i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut rng = StdRng::seed_from_u64(game_seed);
        let _ids = sample_valid_scoring_ids(3, &mut rng);
        let first = rng.random_range(0..2usize);
        table[dome_dice_side(game_seed)][first] += 1;
    }
    let side0 = table[0][0] + table[0][1];
    assert!((4800..=5200).contains(&side0), "Seite 0 in {side0} von {n}");
    for row in table {
        for cell in row {
            assert!((2350..=2650).contains(&cell), "2x2-Tafel Seite x Startspieler unbalanciert: {table:?}");
        }
    }
    assert_eq!(dome_dice_side(77), dome_dice_side(77), "reproduzierbar");
}

/// Test 15 (Teil 1): alle Distinguisher im Baum sind paarweise verschieden.
#[test]
fn dome_dice_distinguishers_are_unique() {
    let all: [(&str, u64); 15] = [
        ("DOME_DICE_SIDE_DISTINGUISHER", DOME_DICE_SIDE_DISTINGUISHER),
        ("DOME_DICE_SEED_DISTINGUISHER", DOME_DICE_SEED_DISTINGUISHER),
        ("DOME_DICE_SEARCH_SEED_DISTINGUISHER", DOME_DICE_SEARCH_SEED_DISTINGUISHER),
        ("TIEBREAK_SIDE_DISTINGUISHER", TIEBREAK_SIDE_DISTINGUISHER),
        ("LABEL_SEED_DISTINGUISHER", LABEL_SEED_DISTINGUISHER),
        ("RETURN_ORDER_SEED_DISTINGUISHER", RETURN_ORDER_SEED_DISTINGUISHER),
        ("RETURN_ORDER_NODE_SEED_DISTINGUISHER", RETURN_ORDER_NODE_SEED_DISTINGUISHER),
        ("DEVIATE_SEED_DISTINGUISHER", DEVIATE_SEED_DISTINGUISHER),
        ("EXCURSION_SEED_DISTINGUISHER", EXCURSION_SEED_DISTINGUISHER),
        ("asym_preference_side", 0xA5A5_A5A5_A5A5_A5A5),
        ("MOON_ORDER_SEARCH_SEED_DISTINGUISHER", crate::net_mcts::MOON_ORDER_SEARCH_SEED_DISTINGUISHER),
        ("ROUND_TRANSITION_LEAF_SEED_DISTINGUISHER", crate::round_transition::ROUND_TRANSITION_LEAF_SEED_DISTINGUISHER),
        ("TIE_MIRROR_SEED_DISTINGUISHER", crate::tie_mirror::TIE_MIRROR_SEED_DISTINGUISHER),
        ("round_transition 0x5EED", 0x5EED),
        ("py.rs debug", 0xDEB0_6DEB_06DE_B06D),
    ];
    for i in 0..all.len() {
        for j in (i + 1)..all.len() {
            assert_ne!(all[i].1, all[j].1, "{} kollidiert mit {}", all[i].0, all[j].0);
        }
    }
}

// ── par.5d3: eps-Fenster der Platzwahl und Quelle aus dem Prior ──────────

/// eps-Fenster: nur besuchte Plaetze, Q >= Q_best - eps; eps 0 laesst nur
/// die Q-Besten; ohne Besuche leer.
#[test]
fn place_eps_candidates_window() {
    let a = |i: usize| Action::BonusChip(crate::moves::TakeBonusChipMove { factory_id: i });
    let stats = vec![(a(0), 300, 0.60), (a(1), 200, 0.59), (a(2), 50, 0.575), (a(3), 0, 0.99), (a(4), 40, 0.50)];
    assert_eq!(place_eps_candidates(&stats, 0.02), vec![0, 1], "0,575 liegt 0,025 unter dem Besten");
    assert_eq!(place_eps_candidates(&stats, 0.03), vec![0, 1, 2]);
    assert_eq!(place_eps_candidates(&stats, 0.0), vec![0], "eps 0: nur das hoechste Q");
    assert_eq!(place_eps_candidates(&stats, 1.0), vec![0, 1, 2, 4], "unbesucht (Q 0,99) nie");
    let unvisited = vec![(a(0), 0, 0.5), (a(1), 0, 0.4)];
    assert!(place_eps_candidates(&unvisited, 0.5).is_empty());
}

/// Temperatur: klein -> (fast) argmax des Priors, 1 -> der Prior selbst,
/// gross -> (fast) gleichverteilt; 0 und leer -> `None` (Bestand).
#[test]
fn tempered_weights_interpolate_between_argmax_and_uniform() {
    let prior = [0.6, 0.3, 0.1];
    let cold = tempered_weights(&prior, 0.01).unwrap();
    assert!(cold[0] > 0.999, "T klein: argmax, {cold:?}");
    let one = tempered_weights(&prior, 1.0).unwrap();
    for (w, p) in one.iter().zip(prior) {
        assert!((w - p).abs() < 1e-12, "T 1: der Prior selbst, {one:?}");
    }
    let hot = tempered_weights(&prior, 1000.0).unwrap();
    for w in &hot {
        assert!((w - 1.0 / 3.0).abs() < 0.01, "T gross: gleichverteilt, {hot:?}");
    }
    let two = tempered_weights(&prior, 2.0).unwrap();
    assert!(two[0] < one[0] && two[2] > one[2], "T 2 flacher als der Prior");
    assert!((two.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    assert_eq!(tempered_weights(&prior, 0.0), None);
    assert_eq!(tempered_weights(&[], 2.0), None);
    let zero = tempered_weights(&[0.0, 1.0], 1.0).unwrap();
    assert!(zero[0] > 0.0 && zero[0] < 1e-8, "Untergrenze statt Gewicht 0");
}

/// Prior je Option: Auslageplaetze in Reihenfolge (Summe ueber Plaetze und
/// Rotationen der Platte), dann der Stapel (Summe der `DrawStackPeek`).
/// Mit Gewichten zieht der Wuerfel nach ihnen (T klein -> immer die
/// Prior-staerkste Option), ohne bleibt er beim Bestand.
#[test]
fn tempered_source_weights_sum_priors_per_plate() {
    let st = round_one_game(10, true).state;
    assert_eq!(st.dome_display.len(), 3);
    assert!(!st.dome_tile_pool.is_empty());
    let slot = |tile: usize, row: usize, rot: u32| {
        Action::ChooseDomeSlot(crate::moves::PlaceDomeTileMove { dome_tile_id: tile, slot_row: row, slot_col: 0, rotation: rot })
    };
    let t = [st.dome_display[0].tile_id, st.dome_display[1].tile_id, st.dome_display[2].tile_id];
    let priors = vec![
        (slot(t[0], 0, 0), 0.10f32),
        (slot(t[0], 1, 90), 0.10),
        (slot(t[1], 0, 0), 0.05),
        (slot(t[2], 2, 180), 0.05),
        (Action::DrawStackPeek, 0.70),
    ];
    let w = tempered_source_weights(&st, &priors, 1.0).unwrap();
    let want = [0.2, 0.05, 0.05, 0.7];
    assert_eq!(w.len(), 4);
    for (x, y) in w.iter().zip(want) {
        assert!((x - y).abs() < 1e-6, "{w:?}");
    }
    assert_eq!(tempered_source_weights(&st, &priors, 0.0), None);
    // T klein: der Wuerfel nimmt jedes Mal den Stapel (Prior 0,7).
    let cold = tempered_source_weights(&st, &priors, 0.01).unwrap();
    for seed in 0..50u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        let roll = roll_dome_dice(&st, true, 0.0, Some(&cold), &mut rng).unwrap();
        assert!(matches!(roll.source, DiceRollSource::Stack { .. }), "Seed {seed}: {roll:?}");
    }
    // Ohne Gewichte: Bestand, dieselbe Ziehung wie bisher.
    let mut r1 = StdRng::seed_from_u64(3);
    let mut r2 = StdRng::seed_from_u64(3);
    let options = st.dome_display.len() + 1;
    let roll = roll_dome_dice(&st, true, 0.0, None, &mut r1).unwrap();
    let pick = r2.random_range(0..options);
    let want_source = if pick < 3 {
        DiceRollSource::Display { tile_id: st.dome_display[pick].tile_id }
    } else {
        DiceRollSource::Stack { depth: 1, depth_max: 1 }
    };
    assert_eq!(roll.source, want_source);
}

/// Test 15 (Teil 2): der Wurf ist reproduzierbar je (Partie, Index) und je
/// Index verschieden; er liest den Partie-RNG nicht (`roll_dome_dice` und
/// `apply_forced_dome_move` bekommen ihn gar nicht erst).
#[test]
fn dome_dice_roll_is_reproducible_per_index() {
    let st = round_one_game(10, true).state;
    assert_eq!(roll_for(&st, 99, 0), roll_for(&st, 99, 0));
    let distinct: std::collections::HashSet<String> =
        (0u64..8).map(|k| format!("{:?}", roll_for(&st, 99, k))).collect();
    assert!(distinct.len() > 3, "verschiedene Indizes, verschiedene Wuerfe: {distinct:?}");
}

fn play_dice_game(net: &Net, seed: u64, place_sims: Option<u32>) -> Vec<Value> {
    play_dice_game_until(net, seed, place_sims, DOME_DICE_LAST_ROUND_DEFAULT)
}

/// Wie [`play_dice_game`] mit Rundengrenze der Wuerfelphase (par.5d).
fn play_dice_game_until(net: &Net, seed: u64, place_sims: Option<u32>, last_round: u32) -> Vec<Value> {
    let mut rng = StdRng::seed_from_u64(seed);
    let ids = sample_valid_scoring_ids(3, &mut rng);
    let (records, _x, _d) = play_net_self_play_game_with_dice(
        net,
        8,
        crate::net_mcts::DEFAULT_C_PUCT,
        ids,
        ["Netz".to_string(), "Netz".to_string()],
        (seed % 2) as usize,
        "dice_test",
        &mut rng,
        false,
        true,
        false,
        None,
        None,
        0,
        seed,
        None,
        SearchConfig::from_env(),
        false,
        place_sims,
        last_round,
    );
    records
}

const DICE_FIELDS: [&str; 5] =
    ["dome_dice_side", "forced_domes_before", "dice_trigger", "dome_dice_cost", "dice_phase"];

/// Runde des Record-Zustands (`state.round`, dieselbe Quelle wie die
/// Label-Stempel am Partieende).
fn record_round(r: &Value) -> u64 {
    r["state"]["round"].as_u64().expect("state.round")
}

/// Test 14 (4.6) und Test 15 (Teil 3): eine ganze W-Partie. Keine Records
/// fuer Teilschritte (kein W-Record mit offenem Stapelzug oder offener
/// Rotation), `forced_domes_before` monoton und hoechstens 8, je Ausloeser
/// genau ein `dome_dice_cost`, `dome_dice_side` ueberall. Dieselbe Partie
/// zweimal ist byte-gleich.
#[test]
fn forced_dome_move_writes_no_records_and_stamps_fields() {
    let net = champion_net();
    let seed = 4711u64;
    let side = dome_dice_side(seed);
    let records = play_dice_game(&net, seed, Some(16));
    assert!(!records.is_empty());
    assert_eq!(records.last().unwrap()["completed"], json!(true), "Partie regulaer beendet");
    let mut last = 0u64;
    let (mut triggers, mut costs) = (0usize, 0usize);
    for r in &records {
        assert_eq!(r["dome_dice_side"], json!(side));
        // par.5d: Default-Grenze 4 -- Wuerfelphase genau in den Runden 1..4.
        assert_eq!(r["dice_phase"], json!(record_round(r) <= 4), "dice_phase ueberall, Grenze 4");
        let f = r["forced_domes_before"].as_u64().expect("forced_domes_before ueberall");
        assert!(f >= last && f <= 8, "monoton, <= 8: {last} -> {f}");
        last = f;
        if r.get("dice_trigger").is_some() {
            triggers += 1;
            assert_eq!(r["player"], json!(side), "nur die Wuerfel-Seite loest aus");
        }
        if let Some(c) = r.get("dome_dice_cost") {
            costs += 1;
            let c = c.as_array().unwrap();
            assert!(c[1].as_i64().unwrap() <= c[0].as_i64().unwrap(), "bezahlt <= verlangt");
        }
        let st = &r["state"];
        // par.3c: der Platzwahl-Record steht MITTEN im Plattenzug (eigene Pruefung unten).
        if r["player"] == json!(side) && r.get("valid_actions").is_some() && r.get("dice_place").is_none() {
            for a in r["valid_actions"].as_array().unwrap() {
                let t = a["type"].as_str().unwrap_or("");
                assert!(
                    !t.contains("rotation") && !t.contains("draw_stack_slot") && !t.contains("return_first"),
                    "Record der Wuerfel-Seite mit offenem Plattenteilzug: {a} / {st}"
                );
            }
        }
    }
    // par.3c: jeder Platzwahl-Record folgt direkt auf einen Ausloeser, gehoert
    // zur Wuerfel-Seite, traegt dessen `forced_domes_before`, keine Kosten und
    // `dice_place_ids` = die IDs seiner (vom Pin gefilterten) `valid_actions`.
    let mut places = 0usize;
    for (i, r) in records.iter().enumerate() {
        if r.get("dice_place").is_none() {
            continue;
        }
        places += 1;
        assert_eq!(r["dice_place"], json!(true));
        assert_eq!(r["player"], json!(side));
        let prev = &records[i - 1];
        assert_eq!(prev["dice_trigger"], json!(true), "Platzwahl-Record direkt hinter dem Ausloeser");
        assert_eq!(r["forced_domes_before"], prev["forced_domes_before"]);
        assert!(r.get("dome_dice_cost").is_none() && r.get("dice_trigger").is_none());
        let mut ids: Vec<usize> =
            r["valid_actions"].as_array().unwrap().iter().map(crate::features::action_to_id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert!(ids.len() > 1, "Record nur bei echter Platzwahl");
        let got: Vec<usize> =
            r["dice_place_ids"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect();
        assert_eq!(got, ids, "dice_place_ids = Plaetze der Wuerfel-Platte");
        let mass: f64 = r["policy"].as_array().unwrap().iter().map(|e| e["prob"].as_f64().unwrap()).sum();
        assert!((mass - 1.0).abs() < 1e-9);
        for e in r["policy"].as_array().unwrap() {
            assert!(ids.contains(&crate::features::action_to_id(&e["action"])), "Ziel nur ueber die Plaetze");
        }
        assert!(r.get("root_q").is_some(), "echte Suche");
    }
    assert!(places >= 4 && places <= triggers, "Platzwahl-Records {places} bei {triggers} Ausloesern");
    // Der letzte Record (Tiling Runde 5) steht nach allen erzwungenen Zuegen.
    assert_eq!(triggers as u64, last, "ein Ausloeser je erzwungener Platte");
    assert_eq!(triggers, costs, "je erzwungener Platte genau ein Kostenfeld (F9)");
    assert!(triggers >= 6, "eine ganze Partie legt bis zu 8 Platten, waren {triggers}");
    assert_eq!(serde_json::to_string(&records).unwrap(), serde_json::to_string(&play_dice_game(&net, seed, Some(16))).unwrap());
}

/// Test 17 (Teil b): Knopf AUS ist byte-gleich zum Bestandsweg, und kein
/// neues Feld erscheint. Gegen die Bestands-FIXTURE prueft dasselbe
/// `net_parity_hash_matches_champion_fixture` (Default-Knoepfe).
#[test]
fn dice_off_is_byte_identical() {
    assert!(!dome_dice_enabled(), "Test laeuft ohne MOSAIC_DOME_DICE");
    let net = champion_net();
    let seed = 4243u64;
    let off = play_dice_game(&net, seed, None);
    let mut rng = StdRng::seed_from_u64(seed);
    let ids = sample_valid_scoring_ids(3, &mut rng);
    let (bestand, _, _) = play_net_self_play_game(
        &net, 8, crate::net_mcts::DEFAULT_C_PUCT, ids, ["Netz".to_string(), "Netz".to_string()],
        (seed % 2) as usize, "dice_test", &mut rng, false, true, false, None, None, 0, seed, None,
        SearchConfig::from_env(), false,
    );
    assert_eq!(serde_json::to_string(&off).unwrap(), serde_json::to_string(&bestand).unwrap());
    for r in &off {
        for f in DICE_FIELDS {
            assert!(r.get(f).is_none(), "Feld {f} bei Knopf AUS");
        }
    }
}

/// par.5d (Eroeffnungs-Wuerfel), ganze Partie mit Grenze 1: erzwungene
/// Platten, Platzwahl-Records und Ausloeser NUR in Runde 1; danach legt die
/// W-Seite ihre Platten normal (eigene Teilzug-Records, kein Pin, kein
/// weiterer Zaehlerschritt). `dice_phase` auf jedem Record = Runde <= 1. Die
/// Records der Runde 1 sind in den Zug-Feldern dieselben wie mit Grenze 4
/// (gleicher Seed); Grenze 4 ist byte-gleich zum Aufruf ohne Grenze
/// (`forced_dome_move_writes_no_records_and_stamps_fields` vergleicht diesen
/// Weg mit sich selbst, `dice_off_is_byte_identical` den Knopf AUS).
#[test]
fn opening_dice_only_in_round_one() {
    let net = champion_net();
    let seed = 4711u64;
    let side = dome_dice_side(seed);
    let limited = play_dice_game_until(&net, seed, Some(16), 1);
    let full = play_dice_game(&net, seed, Some(16));
    assert_eq!(limited.last().unwrap()["completed"], json!(true));
    let (mut triggers, mut places, mut w_plate_steps_late) = (0u64, 0u64, 0u64);
    for r in &limited {
        let round = record_round(r);
        assert_eq!(r["dome_dice_side"], json!(side));
        assert_eq!(r["dice_phase"], json!(round <= 1), "dice_phase je Runde");
        if r.get("dice_trigger").is_some() {
            assert_eq!(round, 1, "Ausloeser nur in Runde 1");
            triggers += 1;
        }
        if r.get("dice_place").is_some() {
            assert_eq!(round, 1, "Platzwahl-Record nur in Runde 1");
            places += 1;
        }
        if round >= 2 {
            assert_eq!(r["forced_domes_before"], json!(triggers), "nach Runde 1 kein erzwungener Zug");
            // Normaler Plattenzug der W-Seite: ihre Teilzuege (Platz,
            // Rotation) sind eigene Entscheide mit eigenem Record.
            if r["player"] == json!(side) && r.get("valid_actions").is_some() {
                let partial_step = r["valid_actions"].as_array().unwrap().iter().any(|a| {
                    let t = a["type"].as_str().unwrap_or("");
                    t.contains("rotation") || t.contains("draw_stack_slot")
                });
                w_plate_steps_late += u64::from(partial_step);
            }
        }
    }
    assert!(triggers >= 1, "Runde 1 wuerfelt (waren {triggers})");
    assert!(places <= triggers);
    assert!(w_plate_steps_late > 0, "ab Runde 2 legt W Platten als normale Teilzuege");
    // Runde 1 wie bisher: dieselben Zug-Felder wie mit Grenze 4.
    let moves = |recs: &[Value]| -> Vec<String> {
        recs.iter()
            .filter(|r| record_round(r) == 1)
            .map(|r| {
                ["state", "policy", "valid_actions", "player", "dice_trigger", "dice_place", "forced_domes_before"]
                    .iter()
                    .map(|k| r.get(*k).map(|v| v.to_string()).unwrap_or_default())
                    .collect::<Vec<_>>()
                    .join("|")
            })
            .collect()
    };
    assert_eq!(moves(&limited), moves(&full), "Runde 1 identisch zur Grenze 4");
    let full_triggers = full.iter().filter(|r| r.get("dice_trigger").is_some()).count() as u64;
    assert!(full_triggers > triggers, "Grenze 4 wuerfelt auch spaeter ({full_triggers} gegen {triggers})");
}

// ── par.3b: Zufallsknoten im Suchbaum ──────────────────────────────────

/// par.3b1: erzwungene Schritte unter dem Pin laufen ueber `apply_drafting`
/// (Rotation loescht den Pin und wechselt den Spieler, genau wie der Einzelzug);
/// bei echter Wahl, fremdem Pin oder ohne Pin passiert nichts.
#[test]
fn forced_pin_steps_apply_exactly_like_apply_drafting() {
    let game = round_one_game(23, true);
    let w = game.state.current_player;
    let tile = game.state.dome_display[0].tile_id;
    let pin = |rot: u32| crate::moves::DomeDicePin {
        player: w,
        source: crate::moves::DomeDiceSource::Display { tile_id: tile },
        rotation: rot,
        return_first: None,
        return_order: None,
    };
    // Viele Plaetze: echte Wahl, kein Schritt.
    let mut g = Game { state: game.state.clone() };
    g.state.dome_dice_pin = Some(pin(90));
    assert_eq!(apply_forced_pin_steps(&mut g).unwrap(), 0);
    // Nach der Platzwahl: Rotation erzwungen -> wie der Einzelzug.
    let slot = drafting_actions(&g.state)[0].clone();
    g.apply_drafting(&slot).unwrap();
    let mut manual = Game { state: g.state.clone() };
    manual.apply_drafting(&Action::ChooseDomeRotation(90)).unwrap();
    assert_eq!(apply_forced_pin_steps(&mut g).unwrap(), 1);
    assert_eq!(state_to_json(&g.state, true), state_to_json(&manual.state, true));
    assert!(g.state.dome_dice_pin.is_none() && g.state.current_player == 1 - w);
    // Einziger freier Platz: Platz UND Rotation, zwei Schritte.
    let mut one = Game { state: game.state.clone() };
    let filler = one.state.dome_tile_pool[0].clone();
    let empty = one.state.players[w].dome_grid.empty_slots();
    for &(r, c) in &empty[1..] {
        one.state.players[w].dome_grid.dome_slots[r][c] = Some(filler.clone());
    }
    one.state.dome_dice_pin = Some(pin(180));
    assert_eq!(apply_forced_pin_steps(&mut one).unwrap(), 2);
    assert!(one.state.players[w].dome_grid.empty_slots().is_empty());
    assert_eq!(one.state.current_player, 1 - w);
    // Fremder Pin oder kein Pin: nichts.
    let mut other = Game { state: game.state.clone() };
    other.state.dome_dice_pin = Some(crate::moves::DomeDicePin { player: 1 - w, ..pin(0) });
    assert_eq!(apply_forced_pin_steps(&mut other).unwrap(), 0);
    let mut none = Game { state: game.state.clone() };
    assert_eq!(apply_forced_pin_steps(&mut none).unwrap(), 0);
}

fn is_plate_policy_entry(e: &Value) -> bool {
    matches!(e["action"]["type"].as_str(), Some("choose_dome_slot") | Some("dome_stack_peek"))
}

/// par.3b Test (c): waehlt die Wurzel einer W-Suche die Sammelkante
/// "Platte legen", kommt ihr Stellvertreter heraus (immer derselbe, die
/// Suche kennt nur EINE Plattenkante), das Policy-Ziel nennt trotzdem jede
/// Plattenaktion einzeln, und der Ausloeser der Schleife greift: der echte
/// Wuerfel (eigener Strom, `apply_forced_dome_move`) legt die Platte.
#[test]
fn root_choice_of_the_plate_edge_triggers_the_real_dice() {
    let net = champion_net();
    let game0 = round_one_game(21, crate::net_mcts::net_supports_extended_action_nodes(&net));
    let st = &game0.state;
    let w = st.current_player;
    let sc = SearchConfig { dome_dice_side: Some(w), ..SearchConfig::from_env() };
    let actions = drafting_actions(st);
    let plate_valid = actions.iter().filter(|a| is_dome_plate_action(a)).count();
    let mut chosen_plates: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut found: Option<Action> = None;
    for s in 0u64..40 {
        let mut rng = StdRng::seed_from_u64(s);
        let (chosen, policy, _rq, _cq, fallback, _kl) = net_drafting_policy_with_fallback_flag(
            &net, st, &actions, 32, crate::net_mcts::DEFAULT_C_PUCT, &mut rng, true, false, 1, None, &sc,
        );
        assert!(!fallback);
        assert_eq!(
            policy.iter().filter(|e| is_plate_policy_entry(e)).count(),
            plate_valid,
            "Policy-Ziel nennt jede Plattenaktion einzeln"
        );
        let total: f64 = policy.iter().map(|e| e["prob"].as_f64().unwrap()).sum();
        assert!((total - 1.0).abs() < 1e-9);
        if is_dome_plate_action(&chosen) {
            chosen_plates.insert(format!("{chosen:?}"));
            found.get_or_insert(chosen);
        }
    }
    let chosen = found.expect("in 40 Suchen nie 'Platte legen' gewaehlt");
    assert_eq!(chosen_plates.len(), 1, "nur EINE Plattenkante an der Wurzel: {chosen_plates:?}");
    assert!(dome_dice_triggers(st, w, w, &chosen, None), "die Schleife erkennt den Plattenentscheid");
    let mut game = Game { state: st.clone() };
    let dc = DomeDiceConfig { search_config: sc, ..dice_cfg(&net, w) };
    let placed_before = game.state.players[w].dome_tiles_placed_this_round;
    apply_forced_dome_move(&mut game, &dc, 31, 0, 1).expect("echter Wuerfel");
    assert_eq!(game.state.players[w].dome_tiles_placed_this_round, placed_before + 1);
    assert_eq!(game.state.current_player, 1 - w);
    assert!(game.state.dome_dice_pin.is_none());
}

/// par.3b Test (e): in einer W-Partie tragen ALLE Suchen die Wuerfel-Seite
/// (Basis fuer Startsetzung und erzwungenen Zug, beide Agenten, auch der
/// Stoerer); in einer G-Partie (auch G gegen S) keine. Sonst unveraendert.
#[test]
fn side_search_configs_give_every_search_of_a_w_game_the_dice_side() {
    let base = SearchConfig::from_env();
    assert_eq!(base.dome_dice_side, None);
    assert_eq!(side_search_configs(base, None, DOME_DICE_LAST_ROUND_DEFAULT), (base, [base, base]), "G-Partie: Bestand");
    for d in 0..2usize {
        let (b, a) = side_search_configs(base, Some(d), DOME_DICE_LAST_ROUND_DEFAULT);
        assert_eq!((b.dome_dice_side, a[0].dome_dice_side, a[1].dome_dice_side), (Some(d), Some(d), Some(d)));
        let lr = Some(DOME_DICE_LAST_ROUND_DEFAULT);
        assert_eq!(
            (b.dome_dice_last_round, a[0].dome_dice_last_round, a[1].dome_dice_last_round),
            (lr, lr, lr),
            "par.5d: Grenze in allen Suchen"
        );
        assert_eq!(SearchConfig { dome_dice_side: None, dome_dice_last_round: None, ..b }, base, "sonst unveraendert");
        assert_eq!(a, [b, b]);
    }
}

/// par.3b Punkt 5 (Weg C): die Abweichung waehlt aus der zusammengefassten
/// Liste; war der Suchzug eine Platte, faellt "Platte legen" ganz heraus.
#[test]
fn deviation_pool_collapses_plate_actions() {
    let game = round_one_game(22, true);
    let actions = drafting_actions(&game.state);
    let plates: Vec<&Action> = actions.iter().filter(|a| is_dome_plate_action(a)).collect();
    let stone = actions.iter().find(|a| !is_dome_plate_action(a)).unwrap().clone();
    assert!(plates.len() > 3);
    let (list, excl) = collapse_plate_actions_for_deviation(&actions, plates[2]);
    assert_eq!(list.iter().filter(|a| is_dome_plate_action(a)).count(), 1);
    assert_eq!(list.len(), actions.len() - plates.len() + 1);
    assert_eq!(&excl, plates[0], "Plattenzug der Suche -> die ganze Kante faellt heraus");
    let (_, excl) = collapse_plate_actions_for_deviation(&actions, &stone);
    assert_eq!(excl, stone);
    let stones: Vec<Action> = actions.iter().filter(|a| !is_dome_plate_action(a)).cloned().collect();
    assert_eq!(collapse_plate_actions_for_deviation(&stones, &stone), (stones.clone(), stone));
}

/// Messbericht zu par.3b/par.3b1 (kein Gate, nur auf Anweisung): an den
/// Plattenentscheiden der W-Seite (`dice_trigger`-Records) einer Testpartie
/// die Zahl der Wurzelkanten und die Baumform einer W-Suche mit gleichen Sims
/// und gleichem Such-Seed 7, in drei Varianten: A ohne Zufallsknoten, B
/// Zufallsknoten wie in par.3b (ohne Widening, ohne erzwungene Schritte),
/// C mit beiden Massnahmen aus par.3b1. Grundmenge: die Partien werden mit
/// der par.3b-Baumregel erzeugt (Variante B im ganzen Thread), damit Seed 4711
/// genau die 8 Entscheide aus par.3b1 liefert; Seed 4712 ist die zweite
/// Testpartie.
/// `cargo test --release --lib dice_tree_depth_report -- --ignored --nocapture`
#[test]
#[ignore = "Messbericht par.3b/par.3b1, nur auf Anweisung"]
fn dice_tree_depth_report() {
    use crate::net_mcts::{dice_tree_shape, set_dice_tree_features_for_test, DiceTreeFeatures, DiceTreeShape};
    let legacy = DiceTreeFeatures { forced_steps: false, widening: false };
    let net = champion_net();
    let ext = crate::net_mcts::net_supports_extended_action_nodes(&net);
    set_dice_tree_features_for_test(Some(legacy));
    let games: Vec<(u64, Vec<Value>)> =
        [4711u64, 4712].iter().map(|&seed| (seed, play_dice_game(&net, seed, Some(16)))).collect();
    set_dice_tree_features_for_test(None);
    for sims in [100u32, 400] {
        let mut all: Vec<[DiceTreeShape; 3]> = Vec::new();
        for (seed, records) in &games {
            let mut rng = StdRng::seed_from_u64(1);
            let mut rows: Vec<[DiceTreeShape; 3]> = Vec::new();
            for r in records.iter().filter(|r| r.get("dice_trigger").is_some()) {
                let mut st = crate::serialize::json_to_state(&r["state"], &mut rng).expect("Record-Zustand");
                st.extended_action_nodes = [ext, ext];
                let w = st.current_player;
                let on_cfg = SearchConfig { dome_dice_side: Some(w), ..SearchConfig::from_env() };
                let a = dice_tree_shape(&net, &st, sims, 7, &SearchConfig::from_env());
                set_dice_tree_features_for_test(Some(legacy));
                let b = dice_tree_shape(&net, &st, sims, 7, &on_cfg);
                set_dice_tree_features_for_test(None);
                let c = dice_tree_shape(&net, &st, sims, 7, &on_cfg);
                eprintln!(
                    "[dice_tree] partie={seed} sims={sims} runde={} kanten {}/{}/{} | knoten {}/{}/{} | \
                     tiefe mittel {:.2}/{:.2}/{:.2} | halbzug max {}/{}/{} mittel {:.2}/{:.2}/{:.2}",
                    st.round_number, a.root_edges, b.root_edges, c.root_edges, a.nodes, b.nodes, c.nodes,
                    a.mean_depth, b.mean_depth, c.mean_depth, a.max_ply, b.max_ply, c.max_ply,
                    a.mean_ply, b.mean_ply, c.mean_ply
                );
                rows.push([a, b, c]);
            }
            report_dice_tree_means(&format!("partie={seed}"), sims, &rows);
            all.extend(rows);
        }
        report_dice_tree_means("beide Partien", sims, &all);
    }
}

/// Mittelwerte je Variante A/B/C fuer [`dice_tree_depth_report`].
fn report_dice_tree_means(label: &str, sims: u32, rows: &[[crate::net_mcts::DiceTreeShape; 3]]) {
    assert!(!rows.is_empty());
    let n = rows.len() as f64;
    let m = |f: &dyn Fn(&crate::net_mcts::DiceTreeShape) -> f64| -> String {
        (0..3).map(|k| format!("{:.2}", rows.iter().map(|r| f(&r[k])).sum::<f64>() / n)).collect::<Vec<_>>().join("/")
    };
    eprintln!(
        "[dice_tree] SUMME {label} n={} Entscheide, {sims} Sims (A ohne / B par.3b / C par.3b1): \
         Wurzelkanten {}, Knoten {}, max. Knotentiefe {}, mittl. Knotentiefe {}, max. Halbzugtiefe {}, \
         mittl. Halbzugtiefe {}",
        rows.len(),
        m(&|s| s.root_edges as f64),
        m(&|s| s.nodes as f64),
        m(&|s| s.max_depth as f64),
        m(&|s| s.mean_depth),
        m(&|s| s.max_ply as f64),
        m(&|s| s.mean_ply)
    );
}
