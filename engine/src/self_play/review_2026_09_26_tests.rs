//! Tests zu den Self-Play-Fixes aus der Code-Review-Nachpruefung 2026-09-26
//! (`evaluations/review/code_review_2026-09-26_verification.md` #13, #14, #16).
//! Alle netzfrei: die Knoepfe selbst sind OnceLock-gecacht und darum in einem
//! Testprozess nicht umschaltbar; geprueft werden die Bausteine, die der Knopf
//! zuschaltet, und dass ohne Knopf nichts gezogen bzw. geschrieben wird.
use super::*;
use crate::state::{setup_new_game, KnownPoolBlock};
use rand::rngs::StdRng;
use rand::SeedableRng;

/// Frischer Drafting-Zustand ohne ausstehende Startkuppel (Muster
/// `mcts.rs::tests::drafting_state`).
fn drafting_state(seed: u64) -> GameState {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut s = setup_new_game(["P0".into(), "P1".into()], 0, &mut rng);
    for p in s.players.iter_mut() {
        p.start_tile_pending = false;
    }
    s
}

// ── #13 ─────────────────────────────────────────────────────────────────

/// Der Label-Distinguisher kollidiert mit keinem anderen Strom im Baum.
#[test]
fn label_seed_distinguisher_is_unique() {
    let others: [(&str, u64); 11] = [
        ("RETURN_ORDER_SEED_DISTINGUISHER", RETURN_ORDER_SEED_DISTINGUISHER),
        ("RETURN_ORDER_NODE_SEED_DISTINGUISHER", RETURN_ORDER_NODE_SEED_DISTINGUISHER),
        ("DEVIATE_SEED_DISTINGUISHER", DEVIATE_SEED_DISTINGUISHER),
        ("EXCURSION_SEED_DISTINGUISHER", EXCURSION_SEED_DISTINGUISHER),
        ("asym_preference_side", 0xA5A5_A5A5_A5A5_A5A5),
        ("MOON_ORDER_SEARCH_SEED_DISTINGUISHER", crate::net_mcts::MOON_ORDER_SEARCH_SEED_DISTINGUISHER),
        (
            "ROUND_TRANSITION_LEAF_SEED_DISTINGUISHER",
            crate::round_transition::ROUND_TRANSITION_LEAF_SEED_DISTINGUISHER,
        ),
        ("TIE_MIRROR_SEED_DISTINGUISHER", crate::tie_mirror::TIE_MIRROR_SEED_DISTINGUISHER),
        ("round_transition 0x5EED", 0x5EED),
        ("round_transition 0xBEEF", 0xBEEF),
        ("py.rs debug", 0xDEB0_6DEB_06DE_B06D),
    ];
    for (name, v) in others {
        assert_ne!(LABEL_SEED_DISTINGUISHER, v, "Label-Distinguisher kollidiert mit {name}");
    }
}

// ── Blatt-Stichprobe (PREREG_entity_value_metric_validation.md par.7f) ──

/// Der Distinguisher der Blatt-Stichprobe kollidiert mit keinem anderen Strom.
#[test]
fn leaf_sample_seed_distinguisher_is_unique() {
    let others: [(&str, u64); 15] = [
        ("LABEL_SEED_DISTINGUISHER", LABEL_SEED_DISTINGUISHER),
        ("RETURN_ORDER_SEED_DISTINGUISHER", RETURN_ORDER_SEED_DISTINGUISHER),
        ("RETURN_ORDER_NODE_SEED_DISTINGUISHER", RETURN_ORDER_NODE_SEED_DISTINGUISHER),
        ("DEVIATE_SEED_DISTINGUISHER", DEVIATE_SEED_DISTINGUISHER),
        ("EXCURSION_SEED_DISTINGUISHER", EXCURSION_SEED_DISTINGUISHER),
        ("DOME_DICE_SEED_DISTINGUISHER", DOME_DICE_SEED_DISTINGUISHER),
        ("DOME_DICE_SEARCH_SEED_DISTINGUISHER", DOME_DICE_SEARCH_SEED_DISTINGUISHER),
        ("TEACHER_SEED_DISTINGUISHER", TEACHER_SEED_DISTINGUISHER),
        ("asym_preference_side", 0xA5A5_A5A5_A5A5_A5A5),
        ("MOON_ORDER_SEARCH_SEED_DISTINGUISHER", crate::net_mcts::MOON_ORDER_SEARCH_SEED_DISTINGUISHER),
        (
            "ROUND_TRANSITION_LEAF_SEED_DISTINGUISHER",
            crate::round_transition::ROUND_TRANSITION_LEAF_SEED_DISTINGUISHER,
        ),
        ("TIE_MIRROR_SEED_DISTINGUISHER", crate::tie_mirror::TIE_MIRROR_SEED_DISTINGUISHER),
        ("round_transition 0x5EED", 0x5EED),
        ("round_transition 0xBEEF", 0xBEEF),
        ("py.rs debug", 0xDEB0_6DEB_06DE_B06D),
    ];
    for (name, v) in others {
        assert_ne!(LEAF_SAMPLE_SEED_DISTINGUISHER, v, "Blatt-Distinguisher kollidiert mit {name}");
    }
}

/// Schalter: ungesetzt/leer = 0 (aus), Zahl bis zur Obergrenze, sonst Fehler.
#[test]
fn leaf_sample_k_parses_and_defaults_off() {
    assert_eq!(parse_leaf_sample_k(None), Ok(0));
    assert_eq!(parse_leaf_sample_k(Some("")), Ok(0));
    assert_eq!(parse_leaf_sample_k(Some(" 8 ")), Ok(8));
    assert!(parse_leaf_sample_k(Some("-1")).is_err());
    assert!(parse_leaf_sample_k(Some("2.5")).is_err());
    assert!(parse_leaf_sample_k(Some("1000000")).is_err());
    assert!(leaf_sample_conflict(0, true, true, true).is_none(), "aus: nie ein Konflikt");
    assert!(leaf_sample_conflict(4, false, false, false).is_none());
    assert!(leaf_sample_conflict(4, true, false, false).is_some());
    assert!(leaf_sample_conflict(4, false, false, true).is_some());
}

/// Schalter AN aendert die Hauptpartie nicht: dieselbe Partie mit und ohne
/// installiertem Sampler liefert bytegleiche Records, und das Reservoir ist
/// gefuellt (Kandidaten > 0, Groesse min(k, Kandidaten)). Aufbau wie
/// `net_parity_hash` (Champion-Netz, greedy, ohne Wurzelrauschen). Schalter
/// AUS deckt `net_parity_hash_matches_champion_fixture` ab (kein Sampler
/// installiert = Bestandspfad).
#[test]
fn leaf_sampler_does_not_change_main_game_records() {
    let model_path = crate::net::test_champion_model_path();
    let net = Net::load_auto(model_path.to_str().unwrap())
        .unwrap_or_else(|e| panic!("{model_path:?} nicht ladbar ({e}), Test darf nicht leer gruen bestehen"));
    // Wie `net_parity_hash` im Modul `tests` (NET_PARITY_GAME_SEEDS[0], NET_PARITY_SIMS).
    let seed = 4242u64;
    let play = || {
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let (records, _ex, _dev) = play_net_self_play_game(
            &net,
            8,
            crate::net_mcts::DEFAULT_C_PUCT,
            ids,
            ["Netz".to_string(), "Netz".to_string()],
            0,
            "leaf_sample_parity",
            &mut rng,
            false,
            true,
            false,
            None,
            None,
            0,
            seed,
            None,
            crate::net_mcts::SearchConfig::from_env(),
            false,
        );
        records
    };
    let off = play();
    assert!(!off.is_empty());
    let k = 5usize;
    crate::net_mcts::leaf_sampler_install(k, 12345);
    let on = play();
    let out = crate::net_mcts::leaf_sampler_take().expect("installiert");
    assert_eq!(
        Value::Array(off).to_string(),
        Value::Array(on).to_string(),
        "die Stichprobe darf den Verlauf der Hauptpartie nicht aendern"
    );
    assert!(out.searches_total > 0, "keine scharfe Suche gesehen");
    assert!(out.candidates_total > 0, "keine Kandidaten gesehen");
    assert_eq!(out.samples.len() as u64, (k as u64).min(out.candidates_total));
    for s in &out.samples {
        assert!(s.depth >= 1);
        assert!((0.0..=1.0).contains(&s.value_eu));
        assert_eq!(s.leaf_player, s.state.current_player);
        assert!(s.search_index >= 1 && s.search_index <= out.searches_total);
    }
}

/// Ohne Split wird nichts abgeleitet; mit Split sind die Stroeme je Runde
/// und je Label-Art verschieden und reproduzierbar.
#[test]
fn label_streams_are_separate_and_reproducible() {
    assert!(split_label_rng(false, 7, 1, LABEL_STREAM_RTV).is_none());
    let first = |round: u32, stream: u64| -> u64 {
        split_label_rng(true, 7, round, stream).expect("Split an").random::<u64>()
    };
    assert_eq!(first(1, LABEL_STREAM_RTV), first(1, LABEL_STREAM_RTV));
    assert_ne!(first(1, LABEL_STREAM_RTV), first(1, LABEL_STREAM_BOOTSTRAP));
    assert_ne!(first(1, LABEL_STREAM_BOOTSTRAP), first(2, LABEL_STREAM_RTV));
    assert_ne!(first(1, LABEL_STREAM_RTV), first(2, LABEL_STREAM_RTV));
    // Der Label-Strom ist nicht der Partie-Strom desselben Seeds.
    assert_ne!(first(1, LABEL_STREAM_RTV), StdRng::seed_from_u64(7).random::<u64>());
}

/// Bewerter, der je Aufruf eine Zufallszahl zieht -- steht fuer das
/// Netz-Blatt, dessen Rollouts ebenfalls ziehen.
fn consuming_evaluator(_s: &GameState, r: &mut StdRng) -> [f64; 2] {
    let _ = r.random::<u64>();
    [0.5, 0.5]
}

/// DER #13-Test: zwei Deadlines (sofort abgelaufen / eine Stunde), sonst
/// dieselbe Partie. MIT Split zieht das Label-Sampling aus seinem eigenen
/// Strom, und die naechste Ziehung des Partie-RNG (= der Refill der
/// naechsten Runde) ist in beiden Faellen dieselbe. Gegenprobe OHNE Split
/// (Bestand): dieselbe Ziehung haengt an der Deadline -- genau der Defekt.
#[test]
fn label_split_makes_game_rng_independent_of_label_deadline() {
    use std::time::{Duration, Instant};
    let leaf = crate::round_transition::drive_to_first_round_end(51);
    let pre = crate::round_transition::resolve_to_pre_chance(&leaf).expect("aufloesbar");
    let game_seed = 4242u64;
    let expired = Instant::now;
    let generous = || Instant::now() + Duration::from_secs(3600);

    let next_game_draw_with_split = |deadline: Instant| -> u64 {
        let mut game_rng = StdRng::seed_from_u64(game_seed);
        let _ = game_rng.random::<u64>(); // Vorlauf der Partie
        let mut label_stream =
            split_label_rng(true, game_seed, 1, LABEL_STREAM_BOOTSTRAP).expect("Split an");
        let _ = crate::round_transition::sample_round_transition_value(
            &pre, 8, consuming_evaluator, &mut label_stream, deadline,
        );
        game_rng.random::<u64>()
    };
    assert_eq!(
        next_game_draw_with_split(expired()),
        next_game_draw_with_split(generous()),
        "mit Split darf die Label-Deadline den Partie-RNG nicht verschieben"
    );

    let next_game_draw_legacy = |deadline: Instant| -> u64 {
        let mut game_rng = StdRng::seed_from_u64(game_seed);
        let _ = game_rng.random::<u64>();
        let _ = crate::round_transition::sample_round_transition_value(
            &pre, 8, consuming_evaluator, &mut game_rng, deadline,
        );
        game_rng.random::<u64>()
    };
    assert_ne!(
        next_game_draw_legacy(expired()),
        next_game_draw_legacy(generous()),
        "Gegenprobe: im Bestand verschiebt die Deadline den Partie-RNG (sonst prueft der Test nichts)"
    );
}

// ── #14 ─────────────────────────────────────────────────────────────────

fn color_multiset(tiles: &[crate::tile::TileColor]) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = tiles.iter().map(|t| t.value()).collect();
    v.sort_unstable();
    v
}

fn hidden_chip_ids(s: &GameState) -> Vec<usize> {
    let mut ids: Vec<usize> = s.bonus_chip_pool.iter().map(|c| c.chip_id).collect();
    for f in &s.factories {
        if !f.bonus_chip_revealed {
            if let Some(c) = &f.bonus_chip {
                ids.push(c.chip_id);
            }
        }
    }
    ids.sort_unstable();
    ids
}

/// DER #14-Test: die Neumischung am Abzweig aendert die Beutelreihenfolge,
/// laesst aber alles Oeffentliche und jeden Rueckgabeblock stehen.
#[test]
fn excursion_reshuffle_keeps_public_and_own_knowledge() {
    let mut s = drafting_state(2026);
    // Zwei bekannte Rueckgabebloecke am unteren Stapelende (einer je Spieler).
    assert!(s.dome_tile_pool.len() >= 8, "Stapel zu klein fuer den Test: {}", s.dome_tile_pool.len());
    s.dome_pool_known_blocks =
        vec![KnownPoolBlock { len: 3, returner: 0 }, KnownPoolBlock { len: 2, returner: 1 }];
    // Einen Fabrik-Chip aufdecken (oeffentlich), der Rest bleibt verdeckt.
    let revealed_idx = s.factories.iter().position(|f| f.bonus_chip.is_some()).expect("Fabrik mit Chip");
    s.factories[revealed_idx].bonus_chip_revealed = true;

    let before = s.clone();
    let mut after = s.clone();
    let mut ex_rng = StdRng::seed_from_u64(99);
    reshuffle_hidden_world_for_excursion(&mut after, &mut ex_rng);

    // Beutel: andere Reihenfolge, gleiche Multimenge.
    assert_ne!(after.bag.tiles, before.bag.tiles, "Beutelreihenfolge wurde nicht neu gemischt");
    assert_eq!(color_multiset(&after.bag.tiles), color_multiset(&before.bag.tiles));

    // Kuppelstapel: bekannte Bloecke woertlich, Praefix als Menge, Typ oben.
    let prefix = before.dome_pool_unknown_prefix_len();
    let ids = |p: &[crate::dome::DomeTile]| p.iter().map(|t| t.tile_id).collect::<Vec<_>>();
    assert_eq!(after.dome_tile_pool.len(), before.dome_tile_pool.len());
    assert_eq!(
        ids(&after.dome_tile_pool[prefix..]),
        ids(&before.dome_tile_pool[prefix..]),
        "eigene/fremde Rueckgabebloecke muessen samt Reihenfolge stehen bleiben"
    );
    let mut pre_a = ids(&after.dome_tile_pool[..prefix]);
    let mut pre_b = ids(&before.dome_tile_pool[..prefix]);
    pre_a.sort_unstable();
    pre_b.sort_unstable();
    assert_eq!(pre_a, pre_b);
    assert_eq!(
        after.dome_tile_pool.first().map(|t| t.is_special_type()),
        before.dome_tile_pool.first().map(|t| t.is_special_type()),
        "Typ der obersten Platte ist oeffentlich (P.10)"
    );
    assert_eq!(after.dome_pool_known_blocks, before.dome_pool_known_blocks);

    // Chips: aufgedeckter bleibt, verdeckte als Menge, Plaetze gleich.
    assert_eq!(after.factories[revealed_idx].bonus_chip, before.factories[revealed_idx].bonus_chip);
    assert_eq!(after.bonus_chip_pool.len(), before.bonus_chip_pool.len());
    assert_eq!(hidden_chip_ids(&after), hidden_chip_ids(&before));
    for (fa, fb) in after.factories.iter().zip(before.factories.iter()) {
        assert_eq!(fa.bonus_chip.is_some(), fb.bonus_chip.is_some());
        assert_eq!(fa.bonus_chip_revealed, fb.bonus_chip_revealed);
        // Fabrik-Steine und -Mondstapel unveraendert.
        assert_eq!(fa.sun_tiles, fb.sun_tiles);
        assert_eq!(fa.moon_stacks, fb.moon_stacks);
    }

    // Oeffentliche Sicht (Zaehler, Maske, Auslage, grosse Fabrik, Bretter).
    let ja = state_to_json(&after, true);
    let jb = state_to_json(&before, true);
    for key in [
        "bag_colors", "tower_colors", "dome_pool_mask", "dome_stack_top_type", "dome_display",
        "large_factory", "players", "round", "current_player",
    ] {
        assert_eq!(ja.get(key), jb.get(key), "oeffentliches Feld {key} hat sich veraendert");
    }
}

/// Reproduzierbar je Ausflug-Seed: gleicher RNG-Seed, gleiche Welt.
#[test]
fn excursion_reshuffle_is_deterministic_per_seed() {
    let s = drafting_state(7);
    let run = |seed: u64| {
        let mut st = s.clone();
        reshuffle_hidden_world_for_excursion(&mut st, &mut StdRng::seed_from_u64(seed));
        (
            st.bag.tiles.clone(),
            st.dome_tile_pool.iter().map(|t| t.tile_id).collect::<Vec<_>>(),
            hidden_chip_ids(&st),
        )
    };
    assert_eq!(run(5), run(5));
}

// ── #16 ─────────────────────────────────────────────────────────────────

/// Das Record-Feld existiert NUR beim Rueckfall.
#[test]
fn fallback_field_only_when_fired() {
    assert_eq!(fallback_random_action_field(false), None);
    assert_eq!(fallback_random_action_field(true), Some(json!(true)));
    assert!(!DraftingDecision::plain(Action::Pass).fallback_random_action);
}

/// Heuristik-Self-Play: Rueckfall (Suche liefert keine Statistik, hier
/// erzwungen ueber einen Zustand ausserhalb der Drafting-Phase, in dem
/// `mcts::build_tree` `None` gibt) setzt Flagge UND policy_target_valid=false;
/// eine normale Suche setzt keins von beiden.
#[test]
fn heuristic_decision_flags_only_the_fallback() {
    let agent = HeuristicSelfPlayAgent {
        base_sims: 8,
        c: SELF_PLAY_C,
        variant: crate::mcts::HeuristicVariant::Hv1,
    };

    let leaf = crate::round_transition::drive_to_first_round_end(51);
    assert_ne!(leaf.phase, Phase::Drafting, "Rueckfall-Zustand muss ausserhalb des Drafting liegen");
    let two = vec![Action::Pass, Action::DrawStackPeek];
    let mut rng = StdRng::seed_from_u64(3);
    let (_a, policy, fired) =
        drafting_policy(&leaf, &two, 8, SELF_PLAY_C, 0.5, &mut rng, crate::mcts::HeuristicVariant::Hv1);
    assert!(fired, "leere Suchstatistik muss als Rueckfall gemeldet werden");
    assert_eq!(policy.len(), 1);
    let d = agent.decide(&leaf, &two, &mut StdRng::seed_from_u64(4), 1);
    assert!(d.fallback_random_action);
    assert_eq!(d.policy_target_valid, Some(false));

    let s = drafting_state(11);
    let actions = drafting_actions(&s);
    assert!(actions.len() > 1, "Drafting-Zustand mit echter Wahl erwartet");
    let d = agent.decide(&s, &actions, &mut StdRng::seed_from_u64(4), 1);
    assert!(!d.fallback_random_action, "normale Suche darf die Flagge nicht setzen");
    assert_eq!(d.policy_target_valid, None, "ohne Rueckfall bleibt das Feld weg (Bestand)");
}

/// Ganze Heuristik-Partie ohne Rueckfall: kein Record traegt das Feld
/// (Default-Records byte-identisch zum Bestand).
#[test]
fn default_records_carry_no_fallback_field() {
    let mut rng = StdRng::seed_from_u64(123);
    let ids = sample_valid_scoring_ids(3, &mut rng);
    let recs = play_one_game(
        8, SELF_PLAY_C, ids, ["P0".into(), "P1".into()], 0, "fallback_g1",
        &mut rng, None, false, None, crate::mcts::HeuristicVariant::Hv1, 123,
    );
    assert!(!recs.is_empty());
    assert!(
        recs.iter().all(|r| r.get("fallback_random_action").is_none()),
        "ohne Rueckfall darf kein Record das Feld tragen"
    );
}
