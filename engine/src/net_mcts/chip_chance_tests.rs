use super::*;
use crate::tile::TileColor;
use rand::rngs::StdRng;
use rand::SeedableRng;

pub(super) fn champion() -> Net {
    let path = crate::net::test_champion_model_path();
    Net::load_auto(path.to_str().unwrap()).unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e})"))
}

fn cfg(on: bool) -> SearchConfig {
    SearchConfig { chip_chance: on, ..SearchConfig::from_env() }
}

fn tree(net: &Net, st: &GameState, seed: u64, on: bool) -> Vec<Node> {
    build_gumbel_tree_inner(net, None, st, 96, false, &mut StdRng::seed_from_u64(seed), None, &cfg(on))
}

/// Drafting-Stellungen, in denen mindestens ein Zug ein Plaettchen aufdeckt (zufaellig gespielt, ohne Netz).
pub(super) fn reveal_states(n: usize) -> Vec<(u64, GameState)> {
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
            if acts.iter().any(|a| !chip_reveal_factories(&g.state, a, &cfg(true)).is_empty()) {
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

fn shape(t: &[Node]) -> Vec<(Option<Action>, u32, u64)> {
    t.iter().map(|n| (n.action.clone(), n.visits, n.value.to_bits())).collect()
}

/// Massstab des Nutzers: die Suche haengt nicht daran, welche Verteilung sie geraten hat. Andere Verteilung des
/// Verdeckten, gleicher Such-Seed: bitgleicher Baum. Ohne Feld gibt es keinen Knoten dieser Art.
#[test]
fn tree_does_not_depend_on_the_guessed_chips() {
    let net = champion();
    let mut chance_nodes = 0;
    for (seed, a) in reveal_states(6) {
        let mut b = a.clone();
        let slots: Vec<usize> =
            (0..b.factories.len()).filter(|&i| b.factories[i].bonus_chip.is_some() && !b.factories[i].bonus_chip_revealed).collect();
        b.bonus_chip_pool.reverse();
        for (i, &f) in slots.iter().enumerate().take(b.bonus_chip_pool.len()) {
            std::mem::swap(b.factories[f].bonus_chip.as_mut().unwrap(), &mut b.bonus_chip_pool[i]);
        }
        let (ta, tb) = (tree(&net, &a, seed, true), tree(&net, &b, seed, true));
        assert_eq!(shape(&ta), shape(&tb), "seed {seed}: Baum haengt an der geratenen Verteilung");
        assert_eq!(ta[0].visits, 96, "seed {seed}: Wurzelbesuche == Sims");
        chance_nodes += ta.iter().filter(|n| matches!(n.dice, DiceNodeKind::ChipRevealChance(_))).count();
        let off = tree(&net, &a, seed, false);
        assert!(off.iter().all(|n| !matches!(n.dice, DiceNodeKind::ChipRevealChance(_))));
    }
    assert!(chance_nodes > 0, "kein Zufallsknoten angelegt");
}

/// Ausgaenge: Besuche summieren zum Knoten, der Wert ist ihr Besuchsmittel, das Verdeckte bleibt als Menge erhalten.
#[test]
fn outcomes_partition_visits_and_keep_the_hidden_multiset() {
    let net = champion();
    let mut checked = 0;
    for (seed, st) in reveal_states(6) {
        let t = tree(&net, &st, seed, true);
        for n in &t {
            let DiceNodeKind::ChipRevealChance(revealed) = &n.dice else { continue };
            let visits: u32 = n.children.iter().map(|&c| t[c].visits).sum();
            let value: f64 = n.children.iter().map(|&c| t[c].value).sum();
            assert_eq!(visits, n.visits, "seed {seed}");
            assert!((value - n.value).abs() < 1e-9, "seed {seed}: Wert ist nicht das Besuchsmittel");
            for &c in &n.children {
                let DiceNodeKind::ChipRevealOutcome(key) = &t[c].dice else { panic!("Kind ist kein Ausgang") };
                let mut before = hidden_chip_kinds(&n.state, &[]);
                for (colors, &f) in key.iter().zip(revealed) {
                    assert_eq!(&t[c].state.factories[f].bonus_chip.as_ref().unwrap().colors, colors);
                    assert!(t[c].state.factories[f].bonus_chip_revealed);
                    before.iter_mut().find(|(k, _)| k == colors).expect("Farbsatz war nicht verdeckt").1 -= 1;
                }
                before.retain(|(_, n)| *n > 0);
                assert_eq!(before, hidden_chip_kinds(&t[c].state, &[]), "seed {seed}: Verdecktes veraendert");
                checked += 1;
            }
        }
    }
    assert!(checked > 0);
}

/// Nach einem vollen Umlauf stimmen die Anteile genau, und schon die erste Ziehung folgt der Haeufigkeit.
#[test]
fn draws_follow_the_hidden_shares() {
    let kinds = vec![(vec![TileColor::Blau], 3), (vec![TileColor::Rot], 1)];
    let mut rng = StdRng::seed_from_u64(1);
    let mut visits = [0u32; 2];
    for _ in 0..12 {
        visits[draw_kind(&kinds, &visits.clone(), &mut rng)] += 1;
    }
    assert_eq!(visits, [9, 3]);
    let first = (0..4000).filter(|_| draw_kind(&kinds, &[0, 0], &mut rng) == 0).count();
    assert!((2850..3150).contains(&first), "{first} von 4000 statt rund 3000");
}

/// Die schnelle Vorfrage darf keine aufdeckende Kante uebersehen: Vergleich mit dem Ausprobieren jedes Zugs, entlang
/// zufaelliger Partien und mit offener Mondreihenfolge als eigenem Zug.
#[test]
fn quick_check_never_misses_a_reveal() {
    let (mut reveals, mut moon_choices) = (0, 0);
    for seed in 0..40u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut g = Game { state: crate::state::setup_new_game(["a".into(), "b".into()], 0, &mut rng) };
        g.state.players.iter_mut().for_each(|p| p.start_tile_pending = false);
        g.state.extended_action_nodes = [seed % 2 == 0; 2];
        for _ in 0..60 {
            let acts = drafting_actions(&g.state);
            if g.state.phase != Phase::Drafting || acts.is_empty() {
                break;
            }
            for a in &acts {
                let mut after = Game { state: g.state.clone() };
                if !apply_tree_action(&mut after, a, &cfg(true)) {
                    continue;
                }
                moon_choices += usize::from(matches!(a, Action::ChooseMoonTop(_)));
                let hidden = |s: &GameState| s.factories.iter().filter(|f| f.bonus_chip.is_some() && !f.bonus_chip_revealed).count();
                if after.state.phase == Phase::Drafting && hidden(&after.state) < hidden(&g.state) {
                    reveals += 1;
                    assert!(may_empty_hidden_factory(&g.state, a), "seed {seed}: {a:?} deckt auf, Vorfrage sagt nein");
                }
            }
            let _ = g.apply_drafting(&acts[rng.random_range(0..acts.len())]);
        }
    }
    assert!(reveals > 50 && moon_choices > 0, "zu wenig geprueft: {reveals} Aufdeckungen, {moon_choices} Mondwahlen");
}
