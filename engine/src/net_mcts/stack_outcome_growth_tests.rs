use super::stack_chance_tests::{champion, count, stack_sub_states, tree};
use super::*;

fn growth_config() -> SearchConfig {
    SearchConfig { stack_chance: true, stack_outcome_growth: true, ..SearchConfig::from_env() }
}

/// Zahl der Ziehungen, die nach `visits` Besuchen hoechstens da sind: `ceil(sqrt(visits - 1))`.
fn allowed(visits: u32) -> usize {
    (0..).find(|k: &usize| k * k + 1 >= visits as usize).unwrap()
}

#[test]
fn allowed_draws_grow_with_the_visits() {
    let got: Vec<usize> = [1, 2, 3, 5, 6, 10, 11, 101].iter().map(|&n| allowed(n)).collect();
    assert_eq!(got, [0, 1, 2, 2, 3, 3, 4, 10]);
}

/// Der Ablauf Besuch fuer Besuch, ohne Netz: erst verdeckt, dann waechst die Zahl nach der Regel und die Besuche bleiben gleich verteilt.
#[test]
fn visits_follow_the_rule_step_by_step() {
    use super::dome_dice_chance_tests::gumbel_like_node as mk;
    let mut rng = <rand::rngs::StdRng as rand::SeedableRng>::seed_from_u64(1);
    let st = crate::state::setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
    let mut nodes = vec![mk(st.clone(), 0)];
    for n in 1..=120u32 {
        match next_stop_visit(&nodes, 0) {
            StopVisit::Hidden => assert_eq!(n, 1, "nur der erste Besuch bleibt verdeckt"),
            StopVisit::Draw => {
                let id = nodes.len();
                nodes.push(mk(st.clone(), 0));
                nodes[id].visits = 1;
                nodes[0].children.push(id);
            }
            StopVisit::Deepen(c) => nodes[c].visits += 1,
        }
        nodes[0].visits = n;
        assert_eq!(nodes[0].children.len(), allowed(n), "nach {n} Besuchen");
        let sum: u32 = nodes[0].children.iter().map(|&c| nodes[c].visits).sum();
        assert_eq!(sum + 1, n, "jeder Besuch ausser dem ersten landet auf einer Ziehung");
    }
}

/// Im echten Baum: Wurzelbesuche gleich Sims, nie mehr Ziehungen als erlaubt, und ein einmal besuchter Knoten traegt den verdeckten Wert.
#[test]
fn search_tree_keeps_the_rule_and_starts_hidden() {
    let net = champion();
    let (mut hidden_only, mut widest, mut grown) = (0usize, 0usize, 0usize);
    for (seed, st) in stack_sub_states(6) {
        let nodes = tree(&net, &st, 200, seed, &growth_config());
        assert_eq!(nodes[0].visits, 200, "seed {seed}: Wurzelbesuche == Sims");
        for n in nodes.iter().filter(|n| n.dice == DiceNodeKind::StackStopChance) {
            assert!(n.children.len() <= allowed(n.visits), "seed {seed}: {} Ziehungen bei {} Besuchen", n.children.len(), n.visits);
            widest = widest.max(n.children.len());
            if n.visits == 1 {
                assert!(n.children.is_empty(), "seed {seed}: erster Besuch deckt nichts auf");
                let parent = &nodes[n.parent.expect("Elternknoten")];
                assert_eq!(n.value, parent.leaf_value[n.player_who_acted], "seed {seed}: Wert der verdeckten Stellung");
                hidden_only += 1;
            } else {
                assert!(!n.children.is_empty(), "seed {seed}: ab dem zweiten Besuch gibt es eine Ziehung");
                let kids = n.children.iter().map(|&c| nodes[c].value / nodes[c].visits as f64);
                let mean = kids.sum::<f64>() / n.children.len() as f64;
                assert!((n.value / n.visits as f64 - mean).abs() < 1e-9, "seed {seed}: Wert ist das Mittel der Ziehungen");
                grown += 1;
            }
        }
    }
    assert!(hidden_only > 0 && grown > 0, "beide Faelle gesehen: {hidden_only}, {grown}");
    assert!(widest > 1, "groesste Zahl an Ziehungen {widest}");
}

/// Ohne das neue Feld bleibt der Baum der bisherige mit fester Grenze.
#[test]
fn without_the_field_the_fixed_limit_stays() {
    let net = champion();
    let (seed, st) = stack_sub_states(1).remove(0);
    let fixed = SearchConfig { stack_outcome_growth: false, ..growth_config() };
    let nodes = tree(&net, &st, 200, seed, &fixed);
    assert!(count(&nodes, |k| *k == DiceNodeKind::StackStopChance) > 0);
    for n in nodes.iter().filter(|n| n.dice == DiceNodeKind::StackStopChance) {
        assert!(!n.children.is_empty() && n.children.len() <= STACK_STOP_OUTCOME_CAP);
    }
}
