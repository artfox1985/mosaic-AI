use super::chip_chance_tests::{champion, reveal_states};
use super::*;
use rand::rngs::StdRng;
use rand::SeedableRng;

fn cfg(on: bool) -> SearchConfig {
    SearchConfig { chip_luck_correction: on, ..SearchConfig::from_env() }
}

fn tree(net: &Net, st: &GameState, seed: u64, on: bool) -> Vec<Node> {
    build_gumbel_tree_inner(net, None, st, 96, false, &mut StdRng::seed_from_u64(seed), None, &cfg(on))
}

fn child_after(net: &Net, before: &GameState, act: &Action, c: &SearchConfig) -> Node {
    let mut g = Game { state: before.clone() };
    assert!(apply_tree_action(&mut g, act, c));
    g.state.log.clear();
    let mut child = make_node(net, None, g.state, Some(0), Some(act.clone()), 1.0, before.current_player, c);
    attach_chip_luck(net, None, before, &mut child, c, 1);
    child
}

/// Der Kern: welches Plaettchen auch geraten wurde, der korrigierte erste Wert des Zugs ist derselbe.
#[test]
fn first_value_does_not_depend_on_the_guess() {
    let (net, c) = (champion(), cfg(true));
    let mut spread_raw = 0.0f64;
    let mut checked = 0;
    for (seed, st) in reveal_states(6) {
        let on_node = SearchConfig { chip_chance: true, ..SearchConfig::from_env() };
        let act = drafting_actions(&st).into_iter().find(|a| chip_reveal_factories(&st, a, &on_node).len() == 1);
        let Some(act) = act else { continue };
        let f = chip_reveal_factories(&st, &act, &on_node)[0];
        let mut corrected: Vec<[f64; 2]> = Vec::new();
        let mut raw: Vec<f64> = Vec::new();
        for (colors, _) in hidden_chip_kinds(&st, &[]) {
            let mut guess = st.clone();
            put_kind(&mut guess, f, &colors, &[]);
            let child = child_after(&net, &guess, &act, &c);
            let luck = child.chip_luck.expect("aufdeckender Zug ohne Korrektur");
            corrected.push([0, 1].map(|p| child.leaf_value[p] + luck.value[p]));
            raw.push(child.leaf_value[0]);
        }
        for v in &corrected {
            for p in 0..2 {
                assert!((v[p] - corrected[0][p]).abs() < 1e-4, "seed {seed}: Wert haengt am geratenen Plaettchen: {corrected:?}");
            }
        }
        let (lo, hi) = raw.iter().fold((f64::MAX, f64::MIN), |(l, h), &x| (l.min(x), h.max(x)));
        spread_raw = spread_raw.max(hi - lo);
        checked += 1;
    }
    assert!(checked >= 3, "zu wenige Stellungen: {checked}");
    assert!(spread_raw > 1e-3, "ohne Korrektur kein Unterschied, der Test prueft nichts ({spread_raw})");
}

/// Im echten Baum: Korrekturen entstehen genau an aufdeckenden Zuegen, der Wert setzt sich aus den Kindern, dem eigenen
/// Blattwert und der Korrektur zusammen. Ohne Feld gibt es keine.
#[test]
fn tree_values_carry_the_correction_upwards() {
    let net = champion();
    let mut corrected = 0;
    for (seed, st) in reveal_states(6) {
        let t = tree(&net, &st, seed, true);
        assert_eq!(t[0].visits, 96, "seed {seed}: Wurzelbesuche == Sims");
        for n in t.iter().skip(1) {
            let parent = &t[n.parent.unwrap()];
            let uncertain = hidden_chip_kinds(&parent.state, &[]).len() > 1;
            assert_eq!(n.chip_luck.is_some(), uncertain && !newly_revealed(&parent.state, &n.state).is_empty(), "seed {seed}");
            let p = n.player_who_acted;
            let below: u32 = n.children.iter().map(|&c| t[c].visits).sum();
            let from_children: f64 =
                n.children.iter().map(|&c| if t[c].player_who_acted == p { t[c].value } else { f64::NAN }).sum();
            let own = f64::from(n.visits - below) * n.leaf_value[p];
            let luck = n.chip_luck.map_or(0.0, |l| f64::from(n.visits) * l.value[p]);
            if from_children.is_finite() {
                assert!((n.value - own - from_children - luck).abs() < 1e-9, "seed {seed}: Wert geht nicht auf");
            }
            corrected += usize::from(n.chip_luck.is_some());
        }
        assert!(tree(&net, &st, seed, false).iter().all(|n| n.chip_luck.is_none()));
    }
    assert!(corrected > 0, "keine Korrektur im Baum");
}

#[test]
fn becoming_the_root_removes_the_correction() {
    let net = champion();
    let (seed, st) = reveal_states(1).remove(0);
    let mut t = tree(&net, &st, seed, true);
    let n = t.iter_mut().find(|n| n.chip_luck.is_some() && n.visits > 0).expect("keine Korrektur im Baum");
    let (value, visits, p) = (n.value, f64::from(n.visits), n.player_who_acted);
    let luck = n.chip_luck.unwrap();
    settle_chip_luck(n);
    assert!(n.chip_luck.is_none());
    assert!((n.value - (value - visits * luck.value[p])).abs() < 1e-12);
}

#[test]
fn conflicting_spec_fields_are_rejected() {
    assert!(chip_luck_config_error(true, false, 0.0).is_none());
    assert!(chip_luck_config_error(false, true, 0.3).is_none());
    assert!(chip_luck_config_error(true, true, 0.0).is_some());
    assert!(chip_luck_config_error(true, false, 0.3).is_some());
}
