use super::*;
use crate::self_play::{is_dome_plate_action, DiceRollSource};
use rand::rngs::StdRng;
use rand::SeedableRng;

fn champion() -> Net {
    let path = crate::net::test_champion_model_path();
    Net::load_auto(path.to_str().unwrap())
        .unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e}) -- nie leer gruen (Nutzer-Regel)"))
}

/// Runde 1 nach beiden Startsetzungen, Startspieler 0 am Zug.
fn w_state(seed: u64, net: Option<&Net>) -> GameState {
    let mut rng = StdRng::seed_from_u64(seed);
    let ids = crate::scoring::sample_valid_scoring_ids(3, &mut rng);
    let mut game = Game::start(["W".into(), "G".into()], 0, ids, &mut rng);
    for pi in [1, 0] {
        let (t, r, c, rot) = crate::self_play::choose_start_placement(&game.state, pi).unwrap();
        crate::game::apply_start_placement(&mut game.state, pi, t, r, c, rot).unwrap();
    }
    let ext = net.is_some_and(net_supports_extended_action_nodes);
    game.state.extended_action_nodes = [ext, ext];
    game.state.log.clear();
    assert_eq!(game.state.phase, Phase::Drafting);
    assert_eq!(game.state.round_number, 1);
    game.state
}

fn cfg(side: Option<usize>) -> SearchConfig {
    SearchConfig { dome_dice_side: side, ..SearchConfig::from_env() }
}

fn synthetic_logits(seed: u64) -> Vec<f32> {
    let mut r = StdRng::seed_from_u64(seed);
    (0..NUM_ACTIONS).map(|_| r.random_range(-2.0f32..2.0)).collect()
}

fn sorted_debug<T: std::fmt::Debug>(v: impl Iterator<Item = T>) -> Vec<String> {
    let mut out: Vec<String> = v.map(|e| format!("{e:?}")).collect();
    out.sort();
    out
}

fn lse(xs: &[f64]) -> f64 {
    let m = xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    m + xs.iter().map(|x| (x - m).exp()).sum::<f64>().ln()
}

/// Test (a), Teil 1 (reine Funktion): am W-Knoten genau EINE Plattenkante
/// plus die unveraenderten Steinzuege; Prior = Summe der Einzelpriors, ihr
/// Logarithmus = logsumexp der ersetzten Logits minus Normierung;
/// Stellvertreter = hoechster Einzelprior. G-Seite, gesetzter Pin, offener
/// Teilzug und `None` bleiben Bestand.
#[test]
fn collapse_replaces_plate_actions_by_one_edge_with_summed_prior() {
    let st = w_state(11, None);
    let w = st.current_player;
    let logits = synthetic_logits(5);
    let moon = [0f32; 5];
    let run = |s: &GameState, side: Option<usize>| {
        build_untried_actions_dice(s, &logits, &moon, true, MOON_ORDER_VARIANTS_DEFAULT, side, None)
    };
    let (plain, n_plain, m_plain) = run(&st, None);
    assert!(m_plain.is_none());
    let plate_plain: Vec<(Action, f32)> =
        plain.iter().filter(|(a, _)| is_dome_plate_action(a)).cloned().collect();
    assert!(plate_plain.len() > 3, "Runde 1: Auslage x Plaetze plus Stapel, waren {}", plate_plain.len());
    let (dice, n_dice, members) = run(&st, Some(w));
    assert_eq!(n_plain, n_dice, "Basis-Aktionszahl unveraendert");
    let members = members.expect("W-Knoten fasst zusammen");
    let plate_dice: Vec<&(Action, f32)> = dice.iter().filter(|(a, _)| is_dome_plate_action(a)).collect();
    assert_eq!(plate_dice.len(), 1, "genau eine Plattenkante");
    assert_eq!(dice.len(), plain.len() - plate_plain.len() + 1);
    let sum: f64 = plate_plain.iter().map(|(_, p)| *p as f64).sum();
    assert!((plate_dice[0].1 as f64 - sum).abs() < 1e-6, "Prior {} gegen Summe {sum}", plate_dice[0].1);
    assert_eq!(
        sorted_debug(plain.iter().filter(|(a, _)| !is_dome_plate_action(a))),
        sorted_debug(dice.iter().filter(|(a, _)| !is_dome_plate_action(a))),
        "Steinzuege unveraendert"
    );
    assert_eq!(sorted_debug(members.iter()), sorted_debug(plate_plain.iter()), "ersetzte Aktionen mit Einzelpriors");
    let best = plate_plain.iter().map(|(_, p)| *p).fold(f32::MIN, f32::max);
    assert_eq!(
        members.iter().find(|(a, _)| *a == plate_dice[0].0).unwrap().1,
        best,
        "Stellvertreter = hoechster Prior"
    );
    // Gumbel an der Wurzel: ln(Prior) = logsumexp(ersetzte Logits) - logsumexp(alle legalen IDs).
    let mut all_ids: Vec<usize> =
        drafting_actions(&st).iter().map(|a| crate::self_play::action_to_id_direct(&st, a)).collect();
    all_ids.sort_unstable();
    all_ids.dedup();
    let plate_logits: Vec<f64> = plate_plain
        .iter()
        .map(|(a, _)| logits[crate::self_play::action_to_id_direct(&st, a)] as f64)
        .collect();
    let all_logits: Vec<f64> = all_ids.iter().map(|&i| logits[i] as f64).collect();
    let expect = lse(&plate_logits) - lse(&all_logits);
    assert!(((plate_dice[0].1 as f64).ln() - expect).abs() < 1e-4, "Logit = logsumexp der ersetzten Logits");

    // Bestand an allen Nicht-W-Knoten.
    let mut pinned = st.clone();
    pinned.dome_dice_pin = Some(crate::moves::DomeDicePin {
        player: w,
        source: crate::moves::DomeDiceSource::Display { tile_id: st.dome_display[0].tile_id },
        rotation: 0,
        return_first: None,
        return_order: None,
    });
    let mut g = Game { state: st.clone() };
    g.apply_drafting(&Action::DrawStackPeek).unwrap();
    let peeking = g.state;
    for (label, s, side) in [
        ("G-Seite", st.clone(), Some(1 - w)),
        ("Pin gesetzt", pinned, Some(w)),
        ("Stapelzug offen", peeking, Some(w)),
    ] {
        let (x, _, m) = run(&s, side);
        let (y, _, _) = run(&s, None);
        assert!(m.is_none(), "{label}: keine Zusammenfassung");
        assert_eq!(format!("{x:?}"), format!("{y:?}"), "{label}: Kandidaten wie im Bestand");
    }
}

/// Test (a), Teil 2 (echtes Netz): die Wurzel einer W-Suche hat genau eine
/// Plattenkante; die Wurzel der G-Seite ist unveraendert, und in ihrem Baum
/// fasst jeder W-Knoten zusammen (die G-Suche kennt die Regel auch).
#[test]
fn w_root_has_one_plate_edge_and_g_root_is_unchanged() {
    let net = champion();
    let st = w_state(12, Some(&net));
    let w = st.current_player;
    let mut rng = StdRng::seed_from_u64(1);
    let nodes = build_gumbel_tree_inner(&net, None, &st, 64, false, &mut rng, None, false, &cfg(Some(w)));
    let root_actions: Vec<Action> = nodes[0]
        .children
        .iter()
        .filter_map(|&c| nodes[c].action.clone())
        .chain(nodes[0].untried.iter().map(|(a, _)| a.clone()))
        .collect();
    assert_eq!(root_actions.iter().filter(|a| is_dome_plate_action(a)).count(), 1);
    let members = nodes[0].dice_members.as_ref().expect("Wurzel fasst zusammen");
    assert!(members.len() > 3);
    for &c in &nodes[0].children {
        if nodes[c].action.as_ref().is_some_and(is_dome_plate_action) {
            assert_eq!(nodes[c].dice, DiceNodeKind::Chance);
            let sum: f64 = members.iter().map(|(_, p)| *p as f64).sum();
            assert!((nodes[c].prior as f64 - sum).abs() < 1e-6);
        }
    }

    // G am Zug (gleiche Stellung, anderer Spieler): Wurzelkandidaten wie im Bestand.
    let mut st_g = st.clone();
    st_g.current_player = 1 - w;
    let mk = |c: &SearchConfig| {
        let mut r = StdRng::seed_from_u64(2);
        make_node(&net, None, st_g.clone(), None, None, None, 0.0, 1 - w, &mut r, c)
    };
    let (on, off) = (mk(&cfg(Some(w))), mk(&cfg(None)));
    assert!(on.dice_members.is_none());
    assert_eq!(format!("{:?}", on.untried), format!("{:?}", off.untried), "G-Wurzel unveraendert");

    // Im G-Baum: jeder offene W-Knoten fasst zusammen, Zufallsknoten entstehen.
    let mut rng = StdRng::seed_from_u64(3);
    let g_nodes = build_gumbel_tree_inner(&net, None, &st_g, 400, false, &mut rng, None, false, &cfg(Some(w)));
    let mut w_open = 0usize;
    for n in &g_nodes {
        if n.dice == DiceNodeKind::Decision && !n.terminal && dome_dice_chance_applies(&n.state, Some(w), None) {
            let plates = n
                .children
                .iter()
                .filter_map(|&c| g_nodes[c].action.as_ref())
                .chain(n.untried.iter().map(|(a, _)| a))
                .filter(|a| is_dome_plate_action(a))
                .count();
            if n.dice_members.is_some() {
                w_open += 1;
                assert!(plates <= 1, "W-Knoten mit {plates} Plattenkanten");
            } else {
                assert_eq!(plates, 0, "W-Knoten ohne Zusammenfassung, aber mit Platten");
            }
        }
    }
    let chance = g_nodes.iter().filter(|n| n.dice == DiceNodeKind::Chance).count();
    assert!(w_open > 0, "der G-Baum erreicht W-Knoten");
    assert!(chance > 0, "der G-Baum legt Zufallsknoten an ({w_open} offene W-Knoten)");
}

/// par.5d (Eroeffnungs-Wuerfel), reine Funktion: die Zusammenfassung zur
/// Plattenkante gilt nur bis zur Rundengrenze. Runde 1 mit Grenze 1: wie
/// ohne Grenze. Runde 2 mit Grenze 1: Kandidaten exakt wie im Bestand
/// (`dice_side = None`). Runde 2 mit Grenze 2 bzw. 4: wieder zusammengefasst.
#[test]
fn collapse_respects_dice_last_round() {
    let st1 = w_state(11, None);
    let w = st1.current_player;
    let logits = synthetic_logits(5);
    let moon = [0f32; 5];
    let run = |s: &GameState, side: Option<usize>, last: Option<u32>| {
        build_untried_actions_dice(s, &logits, &moon, true, MOON_ORDER_VARIANTS_DEFAULT, side, last)
    };
    let (a, _, ma) = run(&st1, Some(w), Some(1));
    let (b, _, mb) = run(&st1, Some(w), None);
    assert!(ma.is_some(), "Runde 1 liegt in der Wuerfelphase (Grenze 1)");
    assert_eq!(format!("{a:?}|{ma:?}"), format!("{b:?}|{mb:?}"), "Grenze 1 in Runde 1 wie ohne Grenze");

    let mut st2 = st1.clone();
    st2.round_number = 2;
    let (x, _, mx) = run(&st2, Some(w), Some(1));
    let (y, _, _) = run(&st2, None, None);
    assert!(mx.is_none(), "Runde 2 nach Grenze 1: keine Plattenkante");
    assert_eq!(format!("{x:?}"), format!("{y:?}"), "Runde 2 nach Grenze 1: Kandidaten wie im Bestand");
    assert!(x.iter().filter(|(a, _)| is_dome_plate_action(a)).count() > 1, "alle Plattenaktionen einzeln");
    for last in [Some(2), Some(4), None] {
        let (_, _, m) = run(&st2, Some(w), last);
        assert!(m.is_some(), "Runde 2 mit Grenze {last:?}: zusammengefasst");
    }
    assert!(!dome_dice_chance_applies(&st2, Some(w), Some(1)));
    assert!(dome_dice_chance_applies(&st2, Some(w), Some(2)));
}

/// par.5d, echtes Netz: eine W-Suche in Runde 2 mit Grenze 1 legt KEINEN
/// Zufallsknoten und keine Plattenkante an und ist Knoten fuer Knoten der
/// Baum ohne Wuerfel-Modell (gleicher Such-Seed); mit Grenze 2 fasst die
/// Wurzel wieder zusammen (Positivkontrolle).
#[test]
fn w_tree_after_last_round_has_no_chance_nodes() {
    let net = champion();
    let mut st = w_state(12, Some(&net));
    st.round_number = 2;
    let w = st.current_player;
    let tree = |c: &SearchConfig| {
        let mut rng = StdRng::seed_from_u64(1);
        build_gumbel_tree_inner(&net, None, &st, 64, false, &mut rng, None, false, c)
    };
    let shape = |nodes: &[Node]| -> Vec<String> {
        nodes.iter().map(|n| format!("{:?}|{:?}|{}|{:?}", n.parent, n.action, n.visits, n.dice)).collect()
    };
    let limited = SearchConfig { dome_dice_last_round: Some(1), ..cfg(Some(w)) };
    let nodes = tree(&limited);
    assert!(nodes.iter().all(|n| n.dice == DiceNodeKind::Decision), "kein Zufallsknoten nach der Wuerfelphase");
    assert!(nodes.iter().all(|n| n.dice_members.is_none()), "keine Plattenkante nach der Wuerfelphase");
    let root_plates = nodes[0]
        .children
        .iter()
        .filter_map(|&c| nodes[c].action.clone())
        .chain(nodes[0].untried.iter().map(|(a, _)| a.clone()))
        .filter(is_dome_plate_action)
        .count();
    assert!(root_plates > 1, "W-Wurzel in Runde 2: Plattenaktionen einzeln, waren {root_plates}");
    assert_eq!(shape(&nodes), shape(&tree(&cfg(None))), "Baum wie ohne Wuerfel-Modell");

    let open = SearchConfig { dome_dice_last_round: Some(2), ..cfg(Some(w)) };
    let nodes = tree(&open);
    assert!(nodes[0].dice_members.is_some(), "Grenze 2: Runde 2 liegt in der Wuerfelphase");
}

/// Test (b), OHNE Widening (par.3b-Stand, je Thread abgeschaltet): der
/// Zufallsknoten wuerfelt je Besuch neu und passt in der Verteilung zu
/// `roll_dome_dice` (Runde 1, Rueckgabe-Streuung aus: Quelle gleichverteilt
/// ueber Auslageplaetze und oberste Stapelplatte, Rotation 1/4); gleiche
/// Wuerfe teilen sich einen Ausgang, jeder Ausgang traegt den Pin seines
/// Wurfs.
#[test]
fn chance_node_rolls_per_visit_and_shares_equal_outcomes() {
    assert_eq!(crate::self_play::return_order_random_p(), 0.0, "Test laeuft ohne Rueckgabe-Streuung");
    set_dice_tree_features_for_test(Some(DiceTreeFeatures { forced_steps: true, widening: false }));
    let net = champion();
    let st = w_state(13, Some(&net));
    let w = st.current_player;
    let c = cfg(Some(w));
    let mut rng = StdRng::seed_from_u64(4);
    let mut nodes = vec![make_node(&net, None, st.clone(), None, None, None, 0.0, w, &mut rng, &c)];
    let pos = nodes[0].untried.iter().position(|(a, _)| is_dome_plate_action(a)).unwrap();
    let (act, prior) = nodes[0].untried.remove(pos);
    let cid = push_dice_chance_node(&mut nodes, 0, act, prior);
    let (display_n, pool_n) = (st.dome_display.len(), st.dome_tile_pool.len());
    let n_draws = 6400usize;
    let mut per_outcome: HashMap<usize, usize> = HashMap::new();
    for _ in 0..n_draws {
        let (oid, _) = dice_chance_step(&net, None, &mut nodes, cid, &mut rng, &c).expect("Wurf");
        *per_outcome.entry(oid).or_default() += 1;
    }
    // Gleiche Wuerfe teilen Kinder: jeder Ausgang hat einen eigenen Wurf.
    let keys: Vec<String> = nodes[cid]
        .children
        .iter()
        .map(|&o| match &nodes[o].dice {
            DiceNodeKind::Outcome(r) => format!("{r:?}"),
            other => panic!("Kind des Zufallsknotens ist {other:?}"),
        })
        .collect();
    let distinct: std::collections::HashSet<&String> = keys.iter().collect();
    assert_eq!(distinct.len(), keys.len(), "kein Wurf doppelt angelegt");
    assert!(pool_n > 0 && display_n > 0);
    let all = 4 * (display_n + 1);
    assert!(keys.len() <= all && keys.len() + 4 >= all, "fast alle {all} Ausgaenge gesehen: {}", keys.len());
    // Randverteilungen gegen die Regeln des Wuerfels.
    let mut display = 0usize;
    let mut by_tile: HashMap<usize, usize> = HashMap::new();
    let mut by_rot = [0usize; 4];
    for &o in &nodes[cid].children {
        let DiceNodeKind::Outcome(r) = &nodes[o].dice else { unreachable!() };
        let k = per_outcome.get(&o).copied().unwrap_or(0);
        by_rot[(r.rotation / 90) as usize] += k;
        match r.source {
            DiceRollSource::Display { tile_id } => {
                display += k;
                *by_tile.entry(tile_id).or_default() += k;
            }
            DiceRollSource::Stack { depth, depth_max } => {
                assert_eq!((depth, depth_max), (1, 1), "Stapel heisst oberste Platte");
            }
        }
        // Ausgang = Zustand nach dem Wurf: Pin gesetzt, W weiter am Zug.
        let pin = nodes[o].state.dome_dice_pin.as_ref().expect("Pin am Ausgang");
        assert_eq!((pin.player, pin.rotation), (w, r.rotation));
        assert_eq!(nodes[o].state.current_player, w);
        assert_eq!(nodes[o].player_who_acted, w);
    }
    // Jede Option (Auslageplatz oder Stapel) 1/(Auslage + 1).
    let e = n_draws as f64 / (display_n + 1) as f64;
    for (t, k) in &by_tile {
        assert!((0.85..1.15).contains(&(*k as f64 / e)), "Platte {t}: {k} gegen {e:.0}");
    }
    let stack = n_draws - display;
    assert!((0.85..1.15).contains(&(stack as f64 / e)), "Stapel: {stack} gegen {e:.0}");
    for (i, k) in by_rot.iter().enumerate() {
        assert!((0.9..1.1).contains(&(*k as f64 / (n_draws as f64 / 4.0))), "Rotation {}: {k}", i * 90);
    }
    set_dice_tree_features_for_test(None);
}

/// par.3b1, Widening: die ERSTEN Ausgaenge eines Zufallsknotens (frischer
/// Knoten, Widening an) sind reine Wuerfe und folgen den Wuerfelregeln.
#[test]
fn first_outcomes_under_widening_follow_the_dice_rules() {
    assert_eq!(crate::self_play::return_order_random_p(), 0.0);
    let st = w_state(17, None);
    let w = st.current_player;
    let mut rng = StdRng::seed_from_u64(8);
    let root = Node { dice_members: Some(Vec::new()), ..gumbel_like_node(st.clone(), w) };
    let mut nodes = vec![root];
    let act = drafting_actions(&st).into_iter().find(|a| is_dome_plate_action(a)).unwrap();
    let cid = push_dice_chance_node(&mut nodes, 0, act, 1.0);
    let display_n = st.dome_display.len();
    assert!(display_n > 0 && !st.dome_tile_pool.is_empty());
    let n = 6400usize;
    let (mut display, mut by_rot) = (0usize, [0usize; 4]);
    for _ in 0..n {
        match dice_chance_choice(&nodes, cid, &mut rng, true).expect("Wurf") {
            DiceChoice::New(r) => {
                by_rot[(r.rotation / 90) as usize] += 1;
                match r.source {
                    DiceRollSource::Display { .. } => display += 1,
                    DiceRollSource::Stack { depth, depth_max } => assert_eq!((depth, depth_max), (1, 1)),
                }
            }
            DiceChoice::Existing(_) => panic!("frischer Zufallsknoten hat keinen Ausgang"),
        }
    }
    let want = display_n as f64 / (display_n + 1) as f64;
    let got = display as f64 / n as f64;
    assert!((got - want).abs() < 0.04, "Quelle Auslage {got:.3} gegen {want:.3}");
    for k in by_rot {
        assert!((0.9..1.1).contains(&(k as f64 / (n as f64 / 4.0))));
    }
}

/// par.3b1, Widening: hoechstens `ceil(sqrt(N))` Ausgaenge nach N
/// Durchgaengen, zu jedem Zeitpunkt; Wiederbesuch proportional zu den
/// bisherigen Besuchen.
#[test]
fn assigned_plate_has_exactly_one_outcome() {
    // par.3d: e = 0 -> genau ein Ausgang, egal wie viele Durchgaenge.
    for n in [0u32, 1, 2, 4, 5, 150] {
        assert_eq!(dice_outcome_limit(n), 1, "n = {n}");
    }
    let net = champion();
    let st = w_state(18, Some(&net));
    let w = st.current_player;
    let c = cfg(Some(w));
    let mut rng = StdRng::seed_from_u64(9);
    let mut nodes = vec![make_node(&net, None, st, None, None, None, 0.0, w, &mut rng, &c)];
    let pos = nodes[0].untried.iter().position(|(a, _)| is_dome_plate_action(a)).unwrap();
    let (act, prior) = nodes[0].untried.remove(pos);
    let cid = push_dice_chance_node(&mut nodes, 0, act, prior);
    for _ in 0..200 {
        descend_and_backprop(&net, None, &mut nodes, cid, &mut rng, &c);
        assert_eq!(nodes[cid].children.len(), 1, "zugewiesene Platte: ein Ausgang");
    }
    let only = nodes[cid].children[0];
    assert_eq!(nodes[only].visits, nodes[cid].visits, "alle Durchgaenge auf dem einen Ausgang");
    // Wiederbesuch: mit einem vorhandenen Ausgang wird nie neu gewuerfelt.
    for _ in 0..200 {
        match dice_chance_choice(&nodes, cid, &mut rng, true).unwrap() {
            DiceChoice::Existing(o) => assert_eq!(o, only),
            DiceChoice::New(_) => panic!("Grenze 1 erreicht, kein neuer Wurf"),
        }
    }
}

/// par.3b1, erzwungene Schritte: im W-Baum gibt es keinen Knoten mehr, an
/// dem die W-Seite unter ihrem Pin genau EINE Aktion hat (Rotation,
/// gewuerfelter Rueckgabekopf, einziger Platz) -- diese Schritte laufen ohne
/// Knoten und ohne Netzaufruf. Ohne die Massnahme gibt es solche Knoten.
#[test]
fn forced_pin_steps_leave_no_single_action_nodes_in_the_tree() {
    let net = champion();
    let st = w_state(19, Some(&net));
    let w = st.current_player;
    let forced_single = |nodes: &[Node]| {
        nodes
            .iter()
            .filter(|n| {
                !n.terminal
                    && n.state.dome_dice_pin.as_ref().is_some_and(|p| p.player == n.state.current_player)
                    && drafting_actions(&n.state).len() == 1
            })
            .count()
    };
    let mut rng = StdRng::seed_from_u64(10);
    let on = build_gumbel_tree_inner(&net, None, &st, 200, false, &mut rng, None, false, &cfg(Some(w)));
    assert_eq!(forced_single(&on), 0);
    assert!(on.iter().any(|n| matches!(n.dice, DiceNodeKind::Outcome(_))), "Ausgaenge vorhanden");
    set_dice_tree_features_for_test(Some(DiceTreeFeatures { forced_steps: false, widening: true }));
    let mut rng = StdRng::seed_from_u64(10);
    let off = build_gumbel_tree_inner(&net, None, &st, 200, false, &mut rng, None, false, &cfg(Some(w)));
    set_dice_tree_features_for_test(None);
    assert!(forced_single(&off) > 0, "ohne die Massnahme belegen Rotationsknoten eigene Knoten");
}

/// Minimaler Wurzelknoten ohne Netz (fuer reine Auswahltests).
pub(super) fn gumbel_like_node(state: GameState, player: usize) -> Node {
    Node {
        parent: None,
        children: Vec::new(),
        untried: Vec::new(),
        action: None,
        player_who_acted: player,
        visits: 0,
        value: 0.0,
        prior: 0.0,
        state,
        terminal: false,
        leaf_value: [0.5, 0.5],
        n_actions: 0,
        points_forecast: None,
        opp_points_forecast: None,
        raw_value: None,
        other_raw_value: None,
        im_value: [0.5, 0.5],
        own_leaf_value: [0.5, 0.5],
        own_value_sum: 0.0,
        win_p_leaf: [0.5, 0.5],
        win_p_sum: 0.0,
        margin_leaf: None,
        margin_m1_sum: 0.0,
        margin_m2_sum: 0.0,
        margin_n: 0,
        halving_min_visits: 0,
        dice: DiceNodeKind::Decision,
        dice_members: None,
    }
}

/// Test (b), Wert: ueber echte Durchgaenge (`descend_and_backprop` ab dem
/// Zufallsknoten) ist sein Wert der Besuchsmittelwert seiner Ausgaenge, und
/// sein impliziter Minimax-Wert der besuchsgewichtete Mittelwert.
#[test]
fn chance_node_value_is_the_visit_mean_over_outcomes() {
    let net = champion();
    let st = w_state(14, Some(&net));
    let w = st.current_player;
    let c = cfg(Some(w));
    let mut rng = StdRng::seed_from_u64(5);
    let mut nodes = vec![make_node(&net, None, st, None, None, None, 0.0, w, &mut rng, &c)];
    let pos = nodes[0].untried.iter().position(|(a, _)| is_dome_plate_action(a)).unwrap();
    let (act, prior) = nodes[0].untried.remove(pos);
    let cid = push_dice_chance_node(&mut nodes, 0, act, prior);
    for _ in 0..150 {
        descend_and_backprop(&net, None, &mut nodes, cid, &mut rng, &c);
    }
    let ch = &nodes[cid];
    assert_eq!(ch.player_who_acted, w);
    let n_sum: u32 = ch.children.iter().map(|&o| nodes[o].visits).sum();
    let v_sum: f64 = ch.children.iter().map(|&o| nodes[o].value).sum();
    assert_eq!(ch.visits, n_sum, "jeder Durchgang endet an genau einem Ausgang");
    assert!(ch.visits >= 140, "fast alle Durchgaenge gezaehlt: {}", ch.visits);
    assert!((ch.value - v_sum).abs() < 1e-9, "Wert = Summe der Ausgangswerte");
    assert!(
        ch.children.len() <= dice_outcome_limit(ch.visits) && !ch.children.is_empty(),
        "Ausgaenge unter der Grenze: {} bei {} Besuchen",
        ch.children.len(),
        ch.visits
    );
    let mut im = [0.0f64; 2];
    for &o in &ch.children {
        for (p, slot) in im.iter_mut().enumerate() {
            *slot += nodes[o].visits as f64 * nodes[o].im_value[p];
        }
    }
    for p in 0..2 {
        assert!((ch.im_value[p] - im[p] / n_sum as f64).abs() < 1e-9, "im_value = Erwartungswert");
    }
    // Der Wurzel kommt jeder Durchgang ueber den Zufallsknoten zugute.
    assert_eq!(nodes[0].visits, ch.visits);
}

/// Test (d): Policy-Ziel der Wurzel. Die Masse der Sammelkante geht nach
/// dem Prior auf die einzelnen Plattenaktions-IDs und summiert zu ihr;
/// completed-Q traegt je ID den Wert der Kante, der Prior je ID den
/// Einzelprior. Die drei Listen bleiben 1:1 zippbar, das Ziel summiert zu 1.
#[test]
fn root_policy_target_splits_plate_mass_by_prior() {
    let net = champion();
    let st = w_state(15, Some(&net));
    let w = st.current_player;
    let mut rng = StdRng::seed_from_u64(6);
    let nodes = build_gumbel_tree_inner(&net, None, &st, 64, false, &mut rng, None, false, &cfg(Some(w)));
    let members = nodes[0].dice_members.clone().expect("Wurzel fasst zusammen");
    let policy = root_completed_q_policy(&nodes);
    let prior = root_prior_raw(&nodes);
    let cq = root_completed_q_raw(&nodes);
    assert_eq!(policy.len(), prior.len());
    assert_eq!(policy.len(), cq.len());
    for i in 0..policy.len() {
        assert_eq!(policy[i].0, prior[i].0);
        assert_eq!(policy[i].0, cq[i].0);
    }
    let n_entries = nodes[0].children.len() + nodes[0].untried.len();
    assert_eq!(policy.len(), n_entries - 1 + members.len());
    assert!((policy.iter().map(|(_, p)| p).sum::<f64>() - 1.0).abs() < 1e-9);
    // Index der Kante in `children` + `untried`.
    let edge_idx = nodes[0]
        .children
        .iter()
        .map(|&c| nodes[c].action.clone().unwrap())
        .chain(nodes[0].untried.iter().map(|(a, _)| a.clone()))
        .position(|a| is_dome_plate_action(&a))
        .unwrap();
    let mass = improved_policy(&nodes, 0)[edge_idx];
    let edge_q = completed_q_per_candidate(&nodes, 0)[edge_idx].1;
    let total_prior: f64 = members.iter().map(|(_, p)| *p as f64).sum();
    let plate: Vec<usize> = (0..policy.len()).filter(|&i| is_dome_plate_action(&policy[i].0)).collect();
    assert_eq!(sorted_debug(plate.iter().map(|&i| &policy[i].0)), sorted_debug(members.iter().map(|(a, _)| a)));
    let split_sum: f64 = plate.iter().map(|&i| policy[i].1).sum();
    assert!((split_sum - mass).abs() < 1e-12, "Teile {split_sum} summieren zur Masse {mass}");
    for &i in &plate {
        let own = members.iter().find(|(a, _)| *a == policy[i].0).unwrap().1 as f64;
        assert!((policy[i].1 - mass * own / total_prior).abs() < 1e-12, "Anteil nach Prior");
        assert_eq!(prior[i].1, own, "Einzelprior");
        assert_eq!(cq[i].1, edge_q, "completed-Q der Kante");
    }
    // Die Zugwahl-Statistik behaelt EINE Zeile fuer die Kante.
    let stats = root_child_stats_from_nodes(&nodes);
    assert!(stats.iter().filter(|(a, _, _)| is_dome_plate_action(a)).count() <= 1);
}

/// `push_dice_split` als reine Funktion, mit Nicht-Platte und ohne Mitglieder.
#[test]
fn push_dice_split_by_prior_copy_and_own_prior() {
    let st = w_state(16, None);
    let plates: Vec<Action> = drafting_actions(&st).into_iter().filter(is_dome_plate_action).take(3).collect();
    let stone = drafting_actions(&st).into_iter().find(|a| !is_dome_plate_action(a)).unwrap();
    let members: Vec<(Action, f32)> = plates.iter().cloned().zip([0.1f32, 0.3, 0.6]).collect();
    let mut out = Vec::new();
    push_dice_split(&mut out, Some(&members), &plates[1], 0.5, DiceSplit::ByPrior);
    let got: Vec<f64> = out.iter().map(|(_, v)| *v).collect();
    for (g, want) in got.iter().zip([0.05, 0.15, 0.3]) {
        assert!((g - want).abs() < 1e-6, "{got:?}");
    }
    out.clear();
    push_dice_split(&mut out, Some(&members), &plates[0], 0.7, DiceSplit::Copy);
    assert!(out.len() == 3 && out.iter().all(|(_, v)| *v == 0.7));
    out.clear();
    push_dice_split(&mut out, Some(&members), &plates[0], 1.0, DiceSplit::OwnPrior);
    assert_eq!(out.iter().map(|(_, v)| *v as f32).collect::<Vec<_>>(), vec![0.1f32, 0.3, 0.6]);
    out.clear();
    push_dice_split(&mut out, Some(&members), &stone, 0.2, DiceSplit::ByPrior);
    push_dice_split(&mut out, None, &plates[0], 0.4, DiceSplit::ByPrior);
    assert_eq!(out, vec![(stone, 0.2), (plates[0].clone(), 0.4)], "nur die Sammelkante wird aufgeteilt");
}
