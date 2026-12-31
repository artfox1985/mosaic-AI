use super::*;
use rand::rngs::StdRng;
use rand::SeedableRng;

fn cfg(on: bool) -> SearchConfig {
    SearchConfig { chip_probabilities: on, ..SearchConfig::from_env() }
}

/// Wie [`cfg`], die Suche rechnet am Draftingende das Legen durch und braucht dafuer echte Farben.
fn cfg_with_colors() -> SearchConfig {
    SearchConfig { tiling_leaf_enumeration: true, ..cfg(true) }
}

fn champion() -> Net {
    let path = crate::net::test_champion_model_path();
    Net::load_auto(path.to_str().unwrap()).unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e})"))
}

/// Zahl der Fabriken, auf denen ein verdecktes Plaettchen liegt.
fn hidden_count(state: &GameState) -> usize {
    state.factories.iter().filter(|f| f.bonus_chip.is_some() && !f.bonus_chip_revealed).count()
}

/// Drafting-Stellungen, in denen mindestens ein Zug ein Plaettchen aufdeckt (zufaellig gespielt, ohne Netz).
fn reveal_states(n: usize) -> Vec<(u64, GameState)> {
    let reveals = |state: &GameState, a: &Action| {
        let mut after = Game { state: state.clone() };
        apply_tree_action(&mut after, a, &cfg(false))
            && after.state.phase == Phase::Drafting
            && hidden_count(&after.state) < hidden_count(state)
    };
    let mut out = Vec::new();
    for seed in 0..200u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut g = Game { state: crate::state::setup_new_game(["a".into(), "b".into()], 0, &mut rng) };
        g.state.players.iter_mut().for_each(|p| p.start_tile_pending = false);
        for _ in 0..40 {
            let acts = drafting_actions(&g.state);
            if g.state.phase != Phase::Drafting || acts.is_empty() {
                break;
            }
            if acts.iter().any(|a| reveals(&g.state, a)) {
                out.push((seed, g.state.clone()));
                break;
            }
            let _ = g.apply_drafting(&acts[rng.random_range(0..acts.len())]);
        }
        if out.len() >= n {
            return out;
        }
    }
    panic!("nur {} Teststellungen", out.len());
}

/// Zufaellig weitergespielt ab `root`: alle Folgestellungen bis einschliesslich Draftingende.
fn playout(root: &GameState, seed: u64) -> Vec<GameState> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut g = Game { state: root.clone() };
    let mut out = Vec::new();
    for _ in 0..200 {
        let acts = drafting_actions(&g.state);
        if g.state.phase != Phase::Drafting || acts.is_empty() || g.apply_drafting(&acts[rng.random_range(0..acts.len())]).is_err() {
            break;
        }
        g.state.log.clear();
        out.push(g.state.clone());
    }
    out
}

/// Stellungen unter `root` mit mindestens `min_open` im Baum aufgedeckten Plaettchen, samt Suchkontext.
fn with_open_chips(min_open: usize, terminal: bool) -> Vec<(GameState, SearchConfig)> {
    let mut out = Vec::new();
    for (seed, root) in reveal_states(8) {
        let c = with_unknown_chips(&cfg(true), &root);
        let fits = |s: &GameState| (s.phase != Phase::Drafting) == terminal && unknown_places(s, c.unknown_chip_ids).1 >= min_open;
        out.extend(playout(&root, seed).into_iter().filter(fits).map(|s| (s, c)));
    }
    out
}

/// Der Kern: der Eingang ist an JEDER Stelle der Durchschnitt der Eingaenge ueber alle Verteilungen, fuer beide Blicke.
#[test]
fn input_is_the_average_over_all_distributions() {
    let net = champion();
    let mut states = with_open_chips(1, false);
    let ends = with_open_chips(1, true);
    assert!(ends.len() >= 3, "zu wenige Endstellungen: {}", ends.len());
    states.extend(ends);
    let two_open = states.iter().filter(|(s, c)| unknown_places(s, c.unknown_chip_ids).1 >= 2).count();
    let in_hand = states.iter().filter(|(s, c)| unknown_places(s, c.unknown_chip_ids).0.iter().any(|p| matches!(p, ChipPlace::Hand(..)))).count();
    assert!(states.len() >= 10 && two_open >= 3 && in_hand >= 3, "zu wenige Stellungen: {} {two_open} {in_hand}", states.len());
    for (st, c) in states {
        let mut flipped = st.clone();
        flipped.current_player = 1 - st.current_player;
        type Build = fn(&Net, &GameState) -> Vec<f32>;
        let views: [(&GameState, Vec<f32>, Build); 2] = [
            (&st, chip_aware_features(&net, &st, &c), crate::features::features_for_net),
            (&flipped, chip_aware_features_other_view(&net, &flipped, &c), crate::features::features_for_net_other_view),
        ];
        for (state, got, build) in views {
            let (places, _) = unknown_places(state, c.unknown_chip_ids);
            let mut mean = vec![0f64; got.len()];
            for shift in 0..places.len() {
                for (m, x) in mean.iter_mut().zip(build(&net, &rotated(state, &places, shift))) {
                    *m += f64::from(x) / places.len() as f64;
                }
            }
            for (i, (m, g)) in mean.iter().zip(&got).enumerate() {
                assert!((m - f64::from(*g)).abs() < 1e-5, "Stelle {i}: Durchschnitt {m}, Eingang {g}");
            }
        }
    }
}

/// Wert und Prioren einer Baumstellung haengen nicht mehr davon ab, was geraten wurde; ohne Feld nachweislich schon.
#[test]
fn drafting_nodes_do_not_depend_on_the_guess() {
    let net = champion();
    let spread = |st: &GameState, ids: u32, c: &SearchConfig| {
        let (places, _) = unknown_places(st, ids);
        let nodes = (0..places.len()).map(|s| make_node(&net, None, rotated(st, &places, s), None, None, 0.0, 0, c));
        let values: Vec<f64> = nodes.map(|n| n.leaf_value[0]).collect();
        values.iter().copied().fold(f64::MIN, f64::max) - values.iter().copied().fold(f64::MAX, f64::min)
    };
    let mut raw = 0.0f64;
    for (st, c) in with_open_chips(1, false).into_iter().step_by(4) {
        assert!(spread(&st, c.unknown_chip_ids, &c) < 1e-4);
        raw = raw.max(spread(&st, c.unknown_chip_ids, &cfg(false)));
    }
    assert!(raw > 1e-3, "ohne Feld kein Unterschied, der Test prueft nichts ({raw})");
}

/// Am Draftingende: nach so vielen Besuchen, wie Plaettchen unbekannt sind, ist der Knotenwert der Durchschnitt ueber alle
/// Verschiebungen; weitere Runden aendern ihn nicht.
#[test]
fn draft_end_visits_average_over_the_distributions() {
    let net = champion();
    let mut spread = 0.0f64;
    let mut checked = 0;
    for (st, c) in with_open_chips(1, true) {
        let (places, _) = unknown_places(&st, c.unknown_chip_ids);
        let n = places.len();
        let c = SearchConfig { unknown_chip_ids: c.unknown_chip_ids, ..cfg_with_colors() };
        let leaf = |s: usize| make_node(&net, None, rotated(&st, &places, s), None, None, 0.0, 0, &c).leaf_value[0];
        let values: Vec<f64> = (0..n).map(leaf).collect();
        let mean = values.iter().sum::<f64>() / n as f64;
        let mut nodes = vec![make_node(&net, None, first_chip_draw(st.clone(), &c, 3), None, None, 0.0, 0, &c)];
        for visit in 1..=2 * n {
            next_chip_draw(&net, None, &mut nodes[0], &c, 1);
            backprop_path(&mut nodes, 0);
            if visit % n == 0 {
                assert!((nodes[0].value / visit as f64 - mean).abs() < 1e-6, "nach {visit} Besuchen");
            }
        }
        assert!(nodes[0].chip_draws.len() <= n);
        spread = values.iter().fold(spread, |s, v| s.max((v - mean).abs()));
        checked += 1;
    }
    assert!(checked >= 3, "zu wenige Endstellungen: {checked}");
    assert!(spread > 1e-3, "die Verteilungen unterscheiden sich nicht, der Test prueft nichts ({spread})");
}

/// Im echten Baum wechseln nur Endstellungen die Verteilung, und nur mit Feld.
#[test]
fn tree_redraws_chips_only_at_draft_ends() {
    let net = champion();
    let mut redrawn = 0;
    for (seed, root) in reveal_states(8) {
        // Spaete Stellung derselben Partie, damit der Baum das Draftingende erreicht.
        let line = playout(&root, seed);
        let Some(st) = line.iter().rev().filter(|s| s.phase == Phase::Drafting && hidden_count(s) > 0).nth(1) else { continue };
        for (on, c) in [(true, cfg_with_colors()), (false, cfg(true)), (false, cfg(false))] {
            let t = build_gumbel_tree_inner(&net, None, st, 96, false, &mut StdRng::seed_from_u64(seed), None, &c);
            assert_eq!(t[0].visits, 96, "seed {seed}: Wurzelbesuche == Sims");
            for n in t.iter().filter(|n| !n.chip_draws.is_empty()) {
                assert!(on && n.terminal && n.visits > 1, "seed {seed}: Verteilung an falscher Stelle gewechselt");
                redrawn += 1;
            }
        }
    }
    assert!(redrawn > 0, "keine Endstellung mehrfach bewertet");
}

/// Ein gehaltener Baum gilt nur weiter, solange kein Plaettchen aufgedeckt wurde.
#[test]
fn revealed_chip_ends_tree_reuse() {
    let net = champion();
    let (seed, st) = reveal_states(1).remove(0);
    let root = make_node(&net, None, st.clone(), None, None, 0.0, 0, &cfg(false));
    let tree = RetainedTree { nodes: vec![root] };
    let later = playout(&st, seed);
    let revealed = later.iter().find(|s| hidden_count(s) < hidden_count(&st)).expect("nichts aufgedeckt");
    assert!(reuse_keeps_chip_knowledge(&tree, &st, &cfg(true)));
    assert!(!reuse_keeps_chip_knowledge(&tree, revealed, &cfg(true)));
    assert!(reuse_keeps_chip_knowledge(&tree, revealed, &cfg(false)));
}

/// Die Antwort des Netzes auf den Durchschnitt am Draftingende liegt nahe am Durchschnitt der Antworten: ihr Abstand bleibt
/// unter einem Drittel des Fehlers einer geratenen Verteilung (Leseregel par.5a der Prereg).
#[test]
fn draft_end_average_input_matches_average_answer() {
    let net = champion();
    let (mut soft, mut guess, mut n) = (0.0f64, 0.0f64, 0);
    for (st, c) in with_open_chips(1, true) {
        let (places, _) = unknown_places(&st, c.unknown_chip_ids);
        let value = |state: GameState, c: &SearchConfig| make_node(&net, None, state, None, None, 0.0, 0, c).leaf_value[0];
        let answers: Vec<f64> = (0..places.len()).map(|s| value(rotated(&st, &places, s), &cfg(false))).collect();
        let mean = answers.iter().sum::<f64>() / answers.len() as f64;
        soft += (value(st.clone(), &c) - mean).abs();
        guess += answers.iter().map(|v| (v - mean).abs()).sum::<f64>() / answers.len() as f64;
        n += 1;
    }
    println!("Draftingende: {n} Stellungen, Abstand {:.5}, geraten {:.5}, Verhaeltnis {:.3}", soft / n as f64, guess / n as f64, soft / guess);
    assert!(guess > 0.0 && soft / guess < 1.0 / 3.0, "Verhaeltnis {}", soft / guess);
}
