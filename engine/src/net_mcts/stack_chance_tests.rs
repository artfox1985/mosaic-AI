use super::*;
use crate::stack_stop_tests::{state_before_first_draw, unknown_twins};
use crate::state::{KnownPoolBlock, NUM_PLAYERS};
use rand::rngs::StdRng;
use rand::SeedableRng;

fn champion() -> Net {
    let path = crate::net::test_champion_model_path();
    Net::load_auto(path.to_str().unwrap())
        .unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e}) -- nie leer gruen (Nutzer-Regel)"))
}

fn cfg(on: bool) -> SearchConfig {
    SearchConfig { stack_chance: on, ..SearchConfig::from_env() }
}

fn tree(net: &Net, st: &GameState, sims: u32, seed: u64, c: &SearchConfig) -> Vec<Node> {
    let mut rng = StdRng::seed_from_u64(seed);
    build_gumbel_tree_inner(net, None, st, sims, false, &mut rng, None, false, c)
}

/// Zustand nach zwei verdeckten Ziehungen (Wurzel {Ziehen, Aufhoeren}),
/// Zusatzknoten an wie bei einem 414er/415er-Netz.
fn stack_sub_states(n: usize) -> Vec<(u64, GameState)> {
    let mut out = Vec::new();
    for seed in 0..80u64 {
        let Some((a, _)) = unknown_twins(seed) else { continue };
        let mut st = a.state.clone();
        st.extended_action_nodes = [true; NUM_PLAYERS];
        out.push((seed, st));
        if out.len() >= n {
            break;
        }
    }
    assert!(out.len() >= n.min(4), "nur {} Testzustaende", out.len());
    out
}

fn count(nodes: &[Node], kind: fn(&DiceNodeKind) -> bool) -> usize {
    nodes.iter().filter(|n| kind(&n.dice)).count()
}

/// Ohne Feld kein Zufallsknoten; mit Feld Wurzelbesuche == Sims, und es
/// entstehen Zufallsknoten an beiden Kanten.
#[test]
fn k6_root_visits_equal_sims_and_field_off_builds_no_stack_chance_nodes() {
    let net = champion();
    let mut saw_draw = 0usize;
    let mut saw_stop = 0usize;
    for (seed, st) in stack_sub_states(6) {
        let off = tree(&net, &st, 48, seed, &cfg(false));
        assert_eq!(count(&off, is_stack_chance_kind), 0, "seed {seed}: ohne Feld kein K6-Knoten");
        let on = tree(&net, &st, 48, seed, &cfg(true));
        assert_eq!(on[0].visits, 48, "seed {seed}: Wurzelbesuche == Sims");
        saw_draw += count(&on, |k| *k == DiceNodeKind::StackDrawChance);
        saw_stop += count(&on, |k| *k == DiceNodeKind::StackStopChance);
    }
    assert!(saw_draw > 0 && saw_stop > 0, "Zufallsknoten angelegt: Ziehen {saw_draw}, Aufhoeren {saw_stop}");
    // Hauptknoten vor dem ersten Ziehen (Ziehen ist einer von vielen Kandidaten).
    let mut checked = 0;
    for seed in 0..40u64 {
        let Some(g) = state_before_first_draw(seed) else { continue };
        let mut st = g.state.clone();
        st.extended_action_nodes = [true; NUM_PLAYERS];
        let on = tree(&net, &st, 64, seed, &cfg(true));
        assert_eq!(on[0].visits, 64, "seed {seed}: Wurzelbesuche == Sims (Hauptknoten)");
        checked += 1;
        if checked >= 4 {
            break;
        }
    }
    assert!(checked >= 2);
}

/// Ziehen: Ausgaenge tragen den Typ der neuen obersten Platte, und ihre
/// Besuche folgen den Typanteilen deterministisch-proportional
/// (|n_t - p*N| <= 1 je Ausgang).
#[test]
fn k6_draw_outcomes_follow_type_shares() {
    let net = champion();
    let mut nodes_checked = 0usize;
    for (seed, st) in stack_sub_states(6) {
        let on = tree(&net, &st, 200, seed, &cfg(true));
        for (cid, n) in on.iter().enumerate() {
            if n.dice != DiceNodeKind::StackDrawChance || n.visits < 4 {
                continue;
            }
            let weights = stack_draw_outcome_weights(&n.state, n.state.current_player);
            let total: f64 = weights.iter().map(|(_, p)| p).sum();
            assert!((total - 1.0).abs() < 1e-9, "Gewichte summieren zu 1");
            let big_n = n.visits as f64;
            for &c in &on[cid].children {
                let DiceNodeKind::StackDrawOutcome(t) = on[c].dice else { panic!("Kind ist kein Ausgang") };
                assert_eq!(top_of(&on[c].state), t, "Ausgang traegt seinen Typ");
                let p = weights.iter().find(|(w, _)| *w == t).map(|(_, p)| *p).expect("Ausgang mit p > 0");
                let n_t = on[c].visits as f64;
                assert!((n_t - p * big_n).abs() <= 1.0 + 1e-9, "seed {seed}: n_t {n_t} gegen p*N {}", p * big_n);
            }
            nodes_checked += 1;
        }
    }
    assert!(nodes_checked > 0, "kein Zufallsknoten am Ziehen mit >= 4 Besuchen");
}

/// Aufhoeren: die Vorderseiten stammen nur aus der Informationsmenge des
/// Ziehenden -- keine Platte aus seinem eigenen Block, keine sichtbare
/// Platte; Typen je Position bleiben; hoechstens C Ausgaenge.
#[test]
fn k6_stop_outcomes_come_only_from_the_drawers_information_set() {
    let net = champion();
    let mut outcomes = 0usize;
    for (seed, mut st) in stack_sub_states(6) {
        let me = st.current_player;
        let len = st.dome_tile_pool.len();
        if len < 6 {
            continue;
        }
        // Die untersten 3 Platten sind ein EIGENER Rueckgabeblock.
        st.dome_pool_known_blocks = vec![KnownPoolBlock { len: 3, returner: me }];
        assert!(crate::state::dome_pool_knowledge_is_consistent(&st));
        let own: Vec<usize> = st.dome_tile_pool[len - 3..].iter().map(|t| t.tile_id).collect();
        let mut unknown: Vec<usize> = st.dome_tile_pool[..len - 3].iter().map(|t| t.tile_id).collect();
        unknown.extend(st.pending_stack_draw.iter().map(|t| t.tile_id));
        let mut types_before: Vec<bool> = st.pending_stack_draw.iter().map(|t| t.is_special_type()).collect();
        types_before.sort_unstable();
        let on = tree(&net, &st, 200, seed, &cfg(true));
        for n in on.iter().filter(|n| n.dice == DiceNodeKind::StackStopChance) {
            assert!(n.children.len() <= STACK_STOP_OUTCOME_CAP, "hoechstens C Ausgaenge");
        }
        for n in &on {
            let DiceNodeKind::StackStopOutcome(key) = &n.dice else { continue };
            // Nur Ausgaenge des Aufhoerens ohne weitere Ziehung pruefen.
            if n.state.pending_stack_draw.len() != st.pending_stack_draw.len() {
                continue;
            }
            for id in key {
                assert!(!own.contains(id), "seed {seed}: Platte {id} aus dem eigenen Block");
                assert!(unknown.contains(id), "seed {seed}: Platte {id} ausserhalb der unbekannten Menge");
            }
            let mut types: Vec<bool> = n.state.pending_stack_draw.iter().map(|t| t.is_special_type()).collect();
            types.sort_unstable();
            assert_eq!(types, types_before, "seed {seed}: Typen der gezogenen Platten bleiben");
            let pool = &n.state.dome_tile_pool;
            let tail: Vec<usize> = pool[pool.len() - 3..].iter().map(|t| t.tile_id).collect();
            assert_eq!(tail, own, "seed {seed}: eigener Block bleibt woertlich");
            outcomes += 1;
        }
    }
    assert!(outcomes > 0, "kein Ausgang am Aufhoeren geprueft");
}

/// Zwillinge (nur verdeckte Vorderseiten verschieden) bauen mit Feld an
/// denselben Baum: gleiche Wahl, gleiche Wurzelbesuche je Kind; und gleicher
/// Seed = gleicher Baum (Determinismus).
#[test]
fn k6_twins_and_determinism() {
    let net = champion();
    let c = cfg(true);
    let mut checked = 0;
    for seed in 0..60u64 {
        let Some((a, b)) = unknown_twins(seed) else { continue };
        let (mut sa, mut sb) = (a.state.clone(), b.state.clone());
        for st in [&mut sa, &mut sb] {
            st.extended_action_nodes = [true; NUM_PLAYERS];
        }
        let ta = tree(&net, &sa, 64, seed, &c);
        let tb = tree(&net, &sb, 64, seed, &c);
        let ta2 = tree(&net, &sa, 64, seed, &c);
        let shape = |t: &[Node]| -> Vec<(Option<Action>, u32)> {
            t[0].children.iter().map(|&k| (t[k].action.clone(), t[k].visits)).collect()
        };
        assert_eq!(shape(&ta), shape(&tb), "seed {seed}: Zwillinge weichen ab");
        assert_eq!(ta.len(), ta2.len(), "seed {seed}: Determinismus (Knotenzahl)");
        assert_eq!(shape(&ta), shape(&ta2), "seed {seed}: Determinismus (Wurzel)");
        let q = |t: &[Node]| -> Vec<u64> { t[0].children.iter().map(|&k| t[k].value.to_bits()).collect() };
        assert_eq!(q(&ta), q(&ta2), "seed {seed}: Determinismus (Werte)");
        let ca = net_search_drafting_action(&net, &sa, 64, 1.5, false, &mut StdRng::seed_from_u64(seed), &c);
        let cb = net_search_drafting_action(&net, &sb, 64, 1.5, false, &mut StdRng::seed_from_u64(seed), &c);
        assert_eq!(ca, cb, "seed {seed}: Wahl haengt an verdeckten Vorderseiten");
        checked += 1;
        if checked >= 6 {
            break;
        }
    }
    assert!(checked >= 4, "nur {checked}");
}

/// Logzeile: ohne Feld keine Zeile, mit Feld Zaehler der Seite.
#[test]
fn k6_diag_line_only_when_configured() {
    let _ = take_stack_chance_diag();
    assert_eq!(format_stack_chance_line(&take_stack_chance_diag()), None);
    let net = champion();
    let (seed, st) = stack_sub_states(1).remove(0);
    let _ = tree(&net, &st, 48, seed, &cfg(true));
    let d = take_stack_chance_diag();
    let me = st.current_player;
    assert!(d[me].configured && d[me].draw_nodes + d[me].stop_nodes > 0, "{d:?}");
    let line = format_stack_chance_line(&d).expect("Zeile");
    assert!(line.starts_with("[stack_chance] p0 "), "{line}");
}

/// Pflichtfelder einer Spec (Kopie von `SPEC_MIN_FIELDS` der Spec-Tests).
const K6_SPEC_MIN_FIELDS: &str = r#""implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv1""#;

/// Spec-Feld: optional, 0/1, sonst Fehler.
#[test]
fn k6_spec_field_is_optional_and_validated() {
    let dir = std::env::temp_dir().join(format!("k6_spec_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let write = |tag: &str, extra: &str| {
        let p = dir.join(format!("{tag}.spec.json"));
        std::fs::write(&p, format!("{{{K6_SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        p.to_string_lossy().to_string()
    };
    assert!(!SearchConfig::from_spec_file(&write("none", "")).unwrap().stack_chance);
    assert!(SearchConfig::from_spec_file(&write("on", ", \"stack_chance\": 1")).unwrap().stack_chance);
    assert!(!SearchConfig::from_spec_file(&write("off", ", \"stack_chance\": 0")).unwrap().stack_chance);
    for (tag, extra) in [
        ("two", ", \"stack_chance\": 2"),
        ("half", ", \"stack_chance\": 0.5"),
        ("txt", ", \"stack_chance\": \"1\""),
    ] {
        let e = SearchConfig::from_spec_file(&write(tag, extra)).unwrap_err();
        assert!(e.contains("stack_chance"), "{tag}: {e}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// PREREG_tree_reuse.md par.5.6 (b): die vier Fehltreffer-Gruende werden
/// getrennt gezaehlt; ein Treffer meldet keinen Grund.
#[test]
fn take_reuse_start_reports_miss_reason() {
    use super::dome_dice_chance_tests::gumbel_like_node as mk;
    let mut rng = StdRng::seed_from_u64(7);
    let mut real = crate::state::setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
    real.phase = Phase::Drafting;
    let me = real.current_player;
    let cand = |edit: &dyn Fn(&mut GameState)| {
        let mut st = real.clone();
        edit(&mut st);
        // Baumknoten tragen kein Log (der Vergleich leert nur das der echten Kopie).
        st.log.clear();
        let mut n = mk(st, me);
        n.parent = Some(0);
        n.visits = 1;
        n
    };
    let tree = |c: Node| RetainedTree { nodes: vec![mk(real.clone(), me), c] };

    // kein Baum gehalten
    assert_eq!(take_reuse_start(None, &real).1, Some(ReuseMiss::NoTree));
    // nur die Wurzel: kein Kandidat
    let only_root = RetainedTree { nodes: vec![mk(real.clone(), me)] };
    assert_eq!(take_reuse_start(Some(only_root), &real).1, Some(ReuseMiss::NoNode));
    // Treffer
    let (start, miss) = take_reuse_start(Some(tree(cand(&|_| {}))), &real);
    assert!(start.is_some() && miss.is_none(), "miss {miss:?}");
    // Verdecktes weicht ab (Stapel um eine Platte kuerzer), Sichtbares gleich
    let (start, miss) = take_reuse_start(Some(tree(cand(&|s| { s.dome_tile_pool.pop(); }))), &real);
    assert!(start.is_none());
    assert_eq!(miss, Some(ReuseMiss::World));
    // Sichtbares weicht ab (Fabrikzahl)
    let (start, miss) = take_reuse_start(Some(tree(cand(&|s| { s.factories.pop(); }))), &real);
    assert!(start.is_none());
    assert_eq!(miss, Some(ReuseMiss::Visible));
}
