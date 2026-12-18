// Die Shaping-Terme liegen seit 2026-08-27 in `shaping.rs` (Schritt A);
// ihre Tests sind hier geblieben und gehoeren bei Gelegenheit hinterher.
use crate::shaping::*;
use crate::scoring::scoring_progress;

use super::*;
use crate::state::setup_new_game;
use rand::rngs::StdRng;
use rand::seq::IndexedRandom;
use rand::SeedableRng;

fn names() -> [String; 2] {
    ["P1".into(), "P2".into()]
}

/// Review #11: die Paar-Zerlegung der Sammel-Faden-Antwort reicht ALLE
/// sechs Spalten durch, insbesondere `opp_points` (Index 4), und lehnt eine
/// Antwort mit falscher Zeilenzahl ab.
#[test]
fn split_batched_pair_keeps_opp_points_column() {
    let row = |k: f32| (vec![k], vec![k + 0.1], vec![k + 0.2], vec![k + 0.3], vec![k + 0.4], vec![k + 0.5]);
    let (a, b) = split_batched_pair(vec![row(1.0), row(2.0)]).expect("zwei Zeilen");
    assert_eq!(a, row(1.0));
    assert_eq!(b, row(2.0));
    assert_eq!(a.4, vec![1.4f32], "opp_points der Mover-Zeile darf nicht leer werden");
    assert_eq!(b.4, vec![2.4f32], "opp_points der Gegner-Zeile darf nicht leer werden");
    assert!(split_batched_pair(vec![row(1.0)]).is_none());
    assert!(split_batched_pair(vec![row(1.0), row(2.0), row(3.0)]).is_none());
}

/// Weg A (`PREREG_moon_stack_order.md` par.12.2 Punkt 1): das Tor des
/// Mondknotens ist als "mindestens zwei VERSCHIEDENE Farben" gebaut
/// (`game::moon_order_has_real_choice`), die Prereg schreibt aber
/// `unique_moon_orders(remaining).len() >= 2`. Beide Formulierungen muessen
/// FUER JEDE Multimenge dasselbe sagen -- sonst haette der Knoten ein
/// anderes Tor als der Fan-out, den er ersetzt. Dieser Test ist der Beleg;
/// er steht hier, weil `unique_moon_orders` nur hier sichtbar ist.
#[test]
fn moon_order_choice_predicate_matches_unique_moon_orders() {
    use TileColor::{Blau, Gelb, Rot, Schwarz, Tuerkis};
    let cases: Vec<Vec<TileColor>> = vec![
        vec![],
        vec![Blau],
        vec![Blau, Blau],
        vec![Blau, Rot],
        vec![Blau, Blau, Blau],
        vec![Blau, Blau, Rot],
        vec![Blau, Rot, Gelb],
        vec![Blau, Blau, Blau, Blau],
        vec![Blau, Blau, Rot, Rot],
        vec![Schwarz, Tuerkis, Tuerkis],
        vec![Rot, Gelb, Schwarz, Tuerkis],
    ];
    for rest in cases {
        let per_permutation = unique_moon_orders(&rest).len() >= 2;
        let per_colours = crate::game::moon_order_has_real_choice(&rest);
        assert_eq!(
            per_permutation, per_colours,
            "Tor weicht ab fuer {:?}: Permutationen={} Farben-Praedikat={}",
            rest.iter().map(|c| c.value()).collect::<Vec<_>>(),
            per_permutation,
            per_colours
        );
    }
    // Und die Gegenprobe zur Wild-Sperre: `Wild` ist in den fuenf
    // Aktions-IDs nicht kodierbar, also faellt das Praedikat auf `false`,
    // obwohl es zwei Permutationen gaebe.
    let mit_wild = vec![TileColor::Wild, Blau];
    assert!(unique_moon_orders(&mit_wild).len() >= 2);
    assert!(!crate::game::moon_order_has_real_choice(&mit_wild));
}

/// PREREG_search_rng_split.md §5-Vorlauf: `derive_search_seed` selbst muss
/// (a) deterministisch sein (gleiche Eingaben -> gleicher Seed) und (b)
/// unterschiedliche `move_index`-Werte auf unterschiedliche Seeds
/// streuen (keine Treppe in den unteren Bits, siehe Funktionskommentar).
#[test]
fn derive_search_seed_is_deterministic_and_spreads_move_index() {
    assert_eq!(derive_search_seed(42, 0), derive_search_seed(42, 0));
    assert_eq!(derive_search_seed(42, 7), derive_search_seed(42, 7));
    let s0 = derive_search_seed(42, 0);
    let s1 = derive_search_seed(42, 1);
    let s2 = derive_search_seed(42, 2);
    assert_ne!(s0, s1);
    assert_ne!(s1, s2);
    assert_ne!(s0, s2);
    // Verschiedene game_seed bei gleichem move_index ebenfalls verschieden.
    assert_ne!(derive_search_seed(42, 3), derive_search_seed(43, 3));
}

/// TEIL E, NETZ-Haelfte (`PREREG_chance_nodes.md`): schlaegt der GELERNTE
/// Blattwert den EXAKTEN in Runde 5? Dieselbe Skala wie die Loeser-Haelfte
/// -- Uebereinstimmung mit einer tiefen Referenzsuche (20.000 Knoten), auf
/// identischen Stellungen, weitergespielt mit der Orakel-Wahl.
///
/// KEINE Arena: der Loeser sitzt in BEIDEN Bahnen, ein Wechsel hebt sonst
/// beide Seiten und die Siegquote bleibt blind (Symmetrie-Fallstrick, im
/// PREREG vermerkt).
///
/// Der Netz-Zug wird ueber `build_net_tree` + `select_final_root_child`
/// geholt -- genau der Rumpf, den `net_search_drafting_action` bei k=1
/// (Default) ausfuehrt, also der Produktionspfad ohne den Runde-5-
/// Ruecksprung. Ueber `MOSAIC_R5_NET_SOLVER` waere das nicht testbar
/// (OnceLock, ein Wert je Prozess).
#[test]
#[ignore]
fn part_e_net_half_oracle_agreement_probe() {
    use crate::round_transition::drive_to_round_start;
    use rand::rngs::StdRng;
    use rand::SeedableRng;
    use std::time::{Duration, Instant};

    let path = crate::net::test_model_path("engine_test.onnx");
    let net = Net::load_auto(path.to_str().unwrap()).unwrap_or_else(|e| panic!(
        "{path:?} nicht ladbar ({e}) -- Sonden-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    ));
    const ORACLE: u64 = 20_000;
    const SIMS: u32 = 400;
    const C_PUCT: f64 = 1.5;

    let mut rng = StdRng::seed_from_u64(20260810);
    let mut total = 0usize;
    let mut solver_agree = 0usize;
    let mut net_agree = 0usize;
    let mut both_same = 0usize;
    for seed in [101u64, 202, 303, 404, 505, 606, 707, 808] {
        let mut state = drive_to_round_start(seed, 5);
        let mut guard = 0u32;
        while state.phase == Phase::Drafting && guard < 200 {
            guard += 1;
            let oracle = match crate::round5::choose_action_deadlined(
                &state,
                false,
                ORACLE,
                Instant::now() + Duration::from_secs(120),
            ) {
                Some(a) => a,
                None => break,
            };
            let solver = crate::round5::choose_action(&state);
            let nodes = build_net_tree(
                &net, None, &state, SIMS, C_PUCT, false, &mut rng, None, None, &SearchConfig::from_env(),
            );
            let net_choice = select_final_root_child(&nodes).and_then(|b| nodes[b].action.clone());

            total += 1;
            if solver.as_ref() == Some(&oracle) {
                solver_agree += 1;
            }
            if net_choice.as_ref() == Some(&oracle) {
                net_agree += 1;
            }
            if solver.is_some() && solver == net_choice {
                both_same += 1;
            }

            let mut g = Game { state };
            if g.apply_drafting(&oracle).is_err() {
                break;
            }
            state = g.state;
        }
    }
    let pc = |x: usize| if total > 0 { 100.0 * x as f64 / total as f64 } else { 0.0 };
    println!("TEIL E NETZ-HAELFTE: Orakel = {ORACLE} Knoten, {total} Entscheidungen");
    println!("  Loeser@200  : {solver_agree}/{total} = {:.1}%", pc(solver_agree));
    println!("  Netz@{SIMS}   : {net_agree}/{total} = {:.1}%", pc(net_agree));
    println!("  beide gleich: {both_same}/{total} = {:.1}%", pc(both_same));
}

#[test]
fn unique_moon_orders_dedups_repeated_colors() {
    // 3 verschiedene Farben -> alle 6 Permutationen eindeutig.
    let all_diff = [TileColor::Blau, TileColor::Gelb, TileColor::Rot];
    assert_eq!(unique_moon_orders(&all_diff).len(), 6);

    // 2x dieselbe Farbe + 1 andere -> nur 3 unterscheidbare Reihenfolgen
    // (die beiden Rot-Fliesen sind ununterscheidbar).
    let two_same = [TileColor::Rot, TileColor::Rot, TileColor::Blau];
    let orders = unique_moon_orders(&two_same);
    assert_eq!(orders.len(), 3);
    for o in &orders {
        let mut sorted = o.clone();
        sorted.sort_by_key(|c| c.value());
        let mut expected = two_same.to_vec();
        expected.sort_by_key(|c| c.value());
        assert_eq!(sorted, expected);
    }

    // Alle 3 gleich -> nur 1 mögliche Reihenfolge.
    let all_same = [TileColor::Schwarz, TileColor::Schwarz, TileColor::Schwarz];
    assert_eq!(unique_moon_orders(&all_same).len(), 1);

    // 1 Restfliese -> genau 1 Reihenfolge.
    assert_eq!(unique_moon_orders(&[TileColor::Tuerkis]).len(), 1);

    // 0 Restfliesen -> 1 leere Reihenfolge (kein Stapel nötig).
    assert_eq!(unique_moon_orders(&[]), vec![Vec::<TileColor>::new()]);
}

#[test]
fn env_knoepfe_defaults_sind_bestandsverhalten() {
    // PREREG_search_path_remeasurements: ohne gesetzte Env-Vars muessen
    // beide Laufzeit-Knoepfe exakt die bisherigen Konstanten liefern
    // (Paritaets-Bedingung; die Env-Vars sind in der Testumgebung
    // nicht gesetzt, OnceLock cached den Default).
    assert_eq!(floor_shaping_weight(), FLOOR_SHAPING_WEIGHT);
    // E2 (PREREG_aggression_style_measurement.md, MOSAIC_FLOOR_SHAPING_OPP_BIAS):
    // ungesetzt -> 1.0 -> alle Aufrufstellen nehmen den `opp_bias==1.0`-
    // Zweig, byte-identisch zum Bestand vor E2.
    assert_eq!(floor_shaping_opp_bias(), FLOOR_SHAPING_OPP_BIAS);
    assert_eq!(gumbel_top_m_for_budget(150), 9);
    assert_eq!(gumbel_top_m_for_budget(400), GUMBEL_TOP_M);
    // τ-Annealing (Messung 3, MOSAIC_TAU_ARGMAX_FROM_MOVE): ungesetzt ->
    // None -> self_play::net_drafting_policy nimmt weiterhin IMMER den
    // weighted_index-Sampling-Zweig (kein argmax-Zweig erreichbar).
    assert_eq!(tau_argmax_from_move(), None);
    // Denial-Tie-Break (PREREG_denial_tiebreak.md, MOSAIC_DENIAL_TIEBREAK_EPS):
    // ungesetzt -> 0.0 -> `apply_denial_tiebreak_with`s Fruehausstieg greift
    // IMMER, `select_final_root_child` bleibt exakt `gumbel_final_root_action`.
    assert_eq!(denial_tiebreak_eps(), 0.0);
    // E3b (PREREG_denial_tiebreak.md, Abschnitt "E3b"): beide neuen Knoepfe
    // ungesetzt -> `MOSAIC_DENIAL_UNCERT_Z` liefert 0.0 (AUS, `apply_denial_
    // tiebreak_uncert_with`s Fruehausstieg greift IMMER), `MOSAIC_DENIAL_
    // MIN_VISIT_FRAC` liefert den PREREG-Default 0.5 (nur wirksam, wenn z>0).
    assert_eq!(denial_uncert_z(), 0.0);
    assert_eq!(denial_min_visit_frac(), 0.5);
    // ISMCTS-k (PREREG_ismcts_determinizations.md, MOSAIC_NUM_
    // DETERMINIZATIONS): ungesetzt -> liefert exakt die Konstante
    // `NUM_DETERMINIZATIONS` (heute 1) -- alle vier Sucheinstiege bleiben
    // im `<= 1`-Einzelbaum-Codepfad, byte-identisch zum Bestand.
    assert_eq!(num_determinizations(), NUM_DETERMINIZATIONS);
}

#[test]
fn gumbel_top_m_for_budget_unchanged_at_400_and_600_sims() {
    // Task #14: bei den bisherigen Standard-Suchbudgets (Arena/Self-Play,
    // s. `DECOUPLE_NET_SIMS_FROM_ACTIONS`-Kommentar) MUSS die neue
    // budgetabhaengige Formel exakt dieselbe Wurzelbreite liefern wie die
    // alte fixe Konstante -- sonst waere die Aenderung nicht additiv.
    assert_eq!(gumbel_top_m_for_budget(400), GUMBEL_TOP_M);
    assert_eq!(gumbel_top_m_for_budget(600), GUMBEL_TOP_M);
    // Auch knapp unterhalb/oberhalb bleibt es beim Ceiling (16*16=256 ist
    // die kleinste Sim-Zahl, bei der round(sims/16) ueberhaupt >= 16
    // wird -- alles ab da wird gekappt).
    assert_eq!(gumbel_top_m_for_budget(256), GUMBEL_TOP_M);
    assert_eq!(gumbel_top_m_for_budget(1000), GUMBEL_TOP_M);

    // Untere Clamp-Grenze: sehr kleine (z.B. PCR-Cheap-)Budgets duerfen
    // nie unter 4 Kandidaten fallen.
    assert_eq!(gumbel_top_m_for_budget(1), 4);
    assert_eq!(gumbel_top_m_for_budget(32), 4);

    // Dazwischen: proportional zum Budget (Sequential-Halving-Argument
    // im Funktionskommentar), gerundet.
    assert_eq!(gumbel_top_m_for_budget(150), 9); // round(150/16) = 9.375 -> 9
    assert_eq!(gumbel_top_m_for_budget(64), 4); // round(64/16) = 4 (untere Grenze exakt getroffen)
    assert_eq!(gumbel_top_m_for_budget(128), 8); // round(128/16) = 8
}

#[test]
fn plackett_luce_probs_sum_to_one_over_all_unique_orders() {
    let remaining = [TileColor::Blau, TileColor::Gelb, TileColor::Rot];
    let orders = unique_moon_orders(&remaining);
    // Beliebige, nicht-uniforme Scores.
    let scores = [2.0f32, -1.0, 0.5, 3.0, -2.0];
    let total: f64 = orders.iter().map(|o| plackett_luce_prob(&scores, o)).sum();
    assert!((total - 1.0).abs() < 1e-9, "Summe war {total}, erwartet 1.0");

    // Auch mit Farbwiederholung (3 Order statt 6) muss die Summe 1 bleiben.
    let remaining2 = [TileColor::Rot, TileColor::Rot, TileColor::Blau];
    let orders2 = unique_moon_orders(&remaining2);
    let total2: f64 = orders2.iter().map(|o| plackett_luce_prob(&scores, o)).sum();
    assert!((total2 - 1.0).abs() < 1e-9, "Summe war {total2}, erwartet 1.0");
}

#[test]
fn plackett_luce_prefers_higher_scored_color_first() {
    // Score für Rot (Index 2) klar am höchsten -> P(Rot zuerst) muss die
    // größte Einzelwahrscheinlichkeit unter den Permutationen sein, die
    // mit Rot beginnen, gegenüber denen, die mit Blau beginnen.
    let scores = [0.0f32, 0.0, 5.0, 0.0, 0.0]; // Rot dominiert klar
    let p_rot_first = plackett_luce_prob(&scores, &[TileColor::Rot, TileColor::Blau]);
    let p_blau_first = plackett_luce_prob(&scores, &[TileColor::Blau, TileColor::Rot]);
    assert!(p_rot_first > p_blau_first, "{p_rot_first} sollte > {p_blau_first} sein");
    assert!(p_rot_first > 0.9, "bei Score-Differenz 5.0 sollte P(Rot zuerst) dominieren");
}

#[test]
fn build_untried_actions_truncates_long_tail_for_peaked_policy() {
    // Genau EINE legale Aktions-ID stark bevorzugen -> praktisch die gesamte
    // Masse liegt auf ihr (+ ggf. ihren Moon-Order-Varianten), der Rest ist
    // Long Tail und sollte komplett verworfen werden.
    let mut rng = StdRng::seed_from_u64(11);
    let state = setup_new_game(names(), 0, &mut rng);
    let base_actions = drafting_actions(&state);
    assert!(base_actions.len() > 5, "Testvoraussetzung: früher Zustand mit vielen legalen Zügen");
    let spike_id = action_to_id(&action_to_env_dict(&state, &base_actions[0]));

    let mut logits = vec![-10.0f32; NUM_ACTIONS];
    logits[spike_id] = 10.0;
    let moon_scores = [0.0f32; 5];

    let (acts, n_base) = build_untried_actions(&state, &logits, &moon_scores, false, MOON_ORDER_VARIANTS_DEFAULT);
    assert!(!acts.is_empty());
    assert!(
        acts.len() < n_base,
        "Kappung sollte bei stark geneigter Verteilung deutlich weniger Kandidaten \
         behalten als Basis-Aktionen: {} Kandidaten vs. {} Basis-Aktionen",
        acts.len(),
        n_base
    );
    let total: f64 = acts.iter().map(|(_, p)| *p as f64).sum();
    assert!(total >= POLICY_MASS_CUTOFF && total <= 1.0 + 1e-4);
}

#[test]
fn build_untried_actions_priors_reach_cutoff_and_expand_moon_orders() {
    let mut rng = StdRng::seed_from_u64(42);
    let state = setup_new_game(names(), 0, &mut rng);
    let logits = vec![0.1f32; NUM_ACTIONS];
    let moon_scores = [1.0f32, 0.5, -0.5, 2.0, 0.0];

    let (acts, n_base) = build_untried_actions(&state, &logits, &moon_scores, false, MOON_ORDER_VARIANTS_DEFAULT);
    assert!(!acts.is_empty());

    // Kandidaten sind auf den POLICY_MASS_CUTOFF-Präfix gekappt (Long Tail
    // verworfen) – die Summe muss also mindestens den Cutoff erreichen
    // (der Schritt, der ihn überschreitet, wird noch mitgenommen), aber
    // nie mehr als 1.0 (Moon-Order-Aufteilung erzeugt/verliert keine Masse).
    let total: f64 = acts.iter().map(|(_, p)| *p as f64).sum();
    assert!(
        total >= POLICY_MASS_CUTOFF && total <= 1.0 + 1e-4,
        "Summe der (gekappten) Priors war {total}, erwartet in [{POLICY_MASS_CUTOFF}, 1.0]"
    );

    // Mindestens eine SmallFactorySun-Basis-Aktion mit ≥2 Restfliesen sollte
    // beim Spielstart existieren (4 Fabriken × 4 Fliesen) -> Expansion
    // muss stattgefunden haben (mehr Kandidaten als Basis-Aktionen).
    let has_multi_order = state.factories.iter().any(|f| {
        f.sun_colors().iter().any(|&c| {
            f.sun_tiles.iter().filter(|&&t| t != c).count() >= 2
        })
    });
    if has_multi_order {
        assert!(
            acts.len() > n_base,
            "Erwartete Moon-Order-Expansion (mehr Kandidaten als Basis-Aktionen): {} vs {}",
            acts.len(),
            n_base
        );
    }

    // Für jede expandierte SmallFactorySun-Gruppe: die Prior-Summe der
    // Varianten muss der Basis-ID-Wahrscheinlichkeit entsprechen (Prüfung
    // über Gruppierung nach (color,row,factory), da die ID selbst nicht
    // direkt zugänglich ist -> stattdessen Gesamtsumme je Gruppe > 0).
    use std::collections::HashMap as Map;
    let mut groups: Map<(String, i32, Option<usize>), f64> = Map::new();
    for (act, p) in &acts {
        if let Action::Stone(m) = act {
            if m.take.source == TakeSource::SmallFactorySun {
                let key = (m.take.color.value().to_string(), m.place.row_index, m.take.factory_id);
                *groups.entry(key).or_insert(0.0) += *p as f64;
            }
        }
    }
    assert!(!groups.is_empty(), "keine SmallFactorySun-Gruppen gefunden");
    for (_, sum) in &groups {
        assert!(*sum > 0.0);
    }
}

/// Baut einen frischen Zustand OHNE offene Startplatten-Pflicht (sonst
/// blockiert `validate_dome_move`/`has_unplaced_start_tile` jede
/// `Action::ChooseDomeSlot`-Kandidatengenerierung -- siehe game.rs).
fn state_with_dome_moves_available(seed: u64) -> GameState {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut state = setup_new_game(names(), 0, &mut rng);
    for p in state.players.iter_mut() {
        p.start_tile_pending = false;
    }
    state
}

#[test]
fn build_untried_actions_dome_slot_candidates_get_independent_direct_priors() {
    // Baustein B: ChooseDomeSlot-Kandidaten (Kachel+Slot) haben seit der
    // Zerlegung in game.rs JEWEILS eine eigene, nicht kollabierte Policy-ID
    // (siehe features.rs::action_to_id) -- keine Faktorisierung mehr noetig.
    // Ein geboosteter Logit fuer GENAU EINE ID darf also NUR deren eigenen
    // Prior anheben, keine Geschwister-Kandidaten.
    let state = state_with_dome_moves_available(7);
    let base_actions = drafting_actions(&state);
    let dome_candidates: Vec<&Action> =
        base_actions.iter().filter(|a| matches!(a, Action::ChooseDomeSlot(_))).collect();
    assert!(dome_candidates.len() > 1, "Testvoraussetzung: mehrere ChooseDomeSlot-Kandidaten");

    let target_id = crate::self_play::action_to_id_direct(&state, dome_candidates[0]);
    let mut logits = vec![0.1f32; NUM_ACTIONS];
    logits[target_id] = 5.0;
    let moon_scores = [0f32; 5];

    let (acts, _n) = build_untried_actions(&state, &logits, &moon_scores, false, MOON_ORDER_VARIANTS_DEFAULT);

    let target_p = acts
        .iter()
        .find(|(a, _)| matches!(a, Action::ChooseDomeSlot(_)) && crate::self_play::action_to_id_direct(&state, a) == target_id)
        .map(|(_, p)| *p)
        .expect("geboostete ID sollte im Kandidatenergebnis auftauchen");
    for (a, p) in &acts {
        if matches!(a, Action::ChooseDomeSlot(_)) && crate::self_play::action_to_id_direct(&state, a) != target_id {
            assert!(
                target_p > *p,
                "geboosteter Kandidat sollte strikt hoeheren Prior haben als \
                 ungeboostete Geschwister: {target_p} vs {p}"
            );
        }
    }
}

#[test]
fn build_untried_actions_draw_stack_candidates_carry_positive_mass() {
    // DrawStack-Kandidaten existieren nur waehrend eines laufenden
    // Stapel-Zugs (`pending_stack_draw` nichtleer) -- direkt konstruieren
    // statt durch echtes Ziehen zu spielen (kein bestehender Test-
    // Helfer dafuer, siehe game.rs::generate_draw_stack_moves-Doc).
    let mut state = state_with_dome_moves_available(3);
    let pending: Vec<_> = state.dome_tile_pool.iter().take(2).cloned().collect();
    assert!(pending.len() >= 2, "Testvoraussetzung: genug Platten im verdeckten Stapel");
    state.pending_stack_draw = pending;

    let base_actions = drafting_actions(&state);
    let draw_stack_count =
        base_actions.iter().filter(|a| matches!(a, Action::ChooseDrawStackSlot(_))).count();
    assert!(draw_stack_count > 1, "Testvoraussetzung: mehrere ChooseDrawStackSlot-Kandidaten");

    let logits = vec![0.1f32; NUM_ACTIONS];
    let moon_scores = [0f32; 5];
    let (acts, _n) = build_untried_actions(&state, &logits, &moon_scores, false, MOON_ORDER_VARIANTS_DEFAULT);

    let draw_stack_sum: f64 = acts
        .iter()
        .filter(|(a, _)| matches!(a, Action::ChooseDrawStackSlot(_)))
        .map(|(_, p)| *p as f64)
        .sum();
    assert!(draw_stack_sum > 0.0, "ChooseDrawStackSlot-Kandidaten sollten positive Prior-Masse tragen");
}

// ── Gumbel AlphaZero: Kern-Mathematik (Phase 1) ─────────────────────────

fn gumbel_test_state(current_player: usize) -> GameState {
    let mut rng = StdRng::seed_from_u64(0);
    let mut s = setup_new_game(names(), 0, &mut rng);
    s.current_player = current_player;
    s
}

/// Minimaler Testknoten -- nur die für Gumbel-Mathematik relevanten
/// Felder (`prior`/`visits`/`value`/`leaf_value`/`state.current_player`)
/// sind aussagekräftig, der Rest ist Fuellwerk.
fn gumbel_test_node(prior: f32, visits: u32, value: f64, current_player: usize) -> Node {
    Node {
        parent: None,
        children: Vec::new(),
        untried: Vec::new(),
        action: None,
        player_who_acted: 0,
        visits,
        value,
        prior,
        state: gumbel_test_state(current_player),
        terminal: false,
        leaf_value: [0.0, 0.0],
        n_actions: 0,
        points_forecast: None,
        opp_points_forecast: None,
        raw_value: None,
        other_raw_value: None,
        // Default deckungsgleich mit `leaf_value` (Blatt-Fall) -- Tests,
        // die `im_value` explizit brauchen, setzen es nach dem Aufruf.
        im_value: [0.0, 0.0],
        own_leaf_value: [0.0, 0.0],
        own_value_sum: value,
        win_p_leaf: [0.0, 0.0],
        win_p_sum: value,
        margin_leaf: None,
        margin_m1_sum: 0.0,
        margin_m2_sum: 0.0,
        margin_n: 0,
        halving_min_visits: 0,
        dice: DiceNodeKind::Decision,
        dice_members: None,
    }
}

// ── Blatt-Stichprobe (PREREG_entity_value_metric_validation.md par.7f) ──

/// Algorithmus R: bei bekannter Kandidatenzahl N >= k kommt genau k
/// heraus, bei N < k genau N; je Seed deterministisch.
#[test]
fn leaf_reservoir_slot_fills_k_and_is_deterministic() {
    fn run(n: u64, k: usize, seed: u64) -> Vec<u64> {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut res: Vec<u64> = Vec::new();
        for seen in 1..=n {
            if let Some(slot) = reservoir_slot(res.len(), k, seen, &mut rng) {
                if slot == res.len() {
                    res.push(seen);
                } else {
                    res[slot] = seen;
                }
            }
        }
        res
    }
    assert_eq!(run(1000, 10, 7).len(), 10);
    assert_eq!(run(4, 10, 7).len(), 4, "weniger Kandidaten als k: alle");
    assert_eq!(run(1000, 10, 7), run(1000, 10, 7), "gleicher Seed, gleiches Reservoir");
    assert_ne!(run(1000, 10, 7), run(1000, 10, 8), "anderer Seed, anderes Reservoir");
    // Grobe Gleichverteilung: Anteil der zweiten Haelfte nahe 1/2
    // (2000 Wiederholungen x k = 10, Erwartung 10.000 von 20.000).
    let mut late = 0u64;
    for s in 0..2000u64 {
        late += run(200, 10, 1000 + s).iter().filter(|&&c| c > 100).count() as u64;
    }
    assert!((9_000..=11_000).contains(&late), "zweite Haelfte {late} von 20000");
}

/// Ein kleiner Baum: Wurzel (Spieler 0) -> A (Spieler 1) -> Zufallsknoten
/// -> Ausgang B (Spieler 1). Kandidaten sind A und B (nicht die Wurzel,
/// nicht der Zufallsknoten); Tiefe in Kanten, Sicht = Spieler am Zug des
/// Knotens, value_eu = (raw + 1) / 2.
#[test]
fn leaf_sampler_depth_and_perspective_on_small_tree() {
    let mut root = gumbel_test_node(1.0, 10, 5.0, 0);
    root.raw_value = Some(0.9);
    let mut a = gumbel_test_node(0.5, 6, 3.0, 1);
    a.parent = Some(0);
    a.raw_value = Some(-0.5);
    a.other_raw_value = Some(0.4);
    a.leaf_value = [0.7, 0.3];
    a.terminal = true;
    let mut chance = gumbel_test_node(0.5, 3, 1.0, 1);
    chance.parent = Some(1);
    chance.raw_value = Some(-0.5); // Kopie des Elternwerts wie push_dice_chance_node
    chance.dice = DiceNodeKind::Chance;
    let mut b = gumbel_test_node(0.0, 2, 1.0, 1);
    b.parent = Some(2);
    b.raw_value = Some(0.2);
    b.dice = DiceNodeKind::StackDrawOutcome(StackTop::Wild);
    let mut no_net = gumbel_test_node(0.0, 1, 0.0, 0);
    no_net.parent = Some(0);
    let nodes = vec![root, a, chance, b, no_net];

    leaf_sampler_install(10, 99);
    leaf_sampler_offer_tree(&nodes, false); // nicht scharf: nichts
    leaf_sampler_arm(17);
    leaf_sampler_offer_tree(&nodes, false);
    leaf_sampler_disarm();
    let out = leaf_sampler_take().expect("installiert");
    assert!(leaf_sampler_take().is_none(), "take entfernt den Sampler");
    assert_eq!(out.searches_total, 1);
    assert_eq!(out.candidates_total, 2, "nur A und B");
    assert_eq!(out.samples.len(), 2);
    let sa = &out.samples[0];
    assert_eq!(sa.depth, 1);
    assert_eq!(sa.leaf_player, 1);
    assert_eq!(sa.root_player, 0);
    assert_eq!(sa.tree_kind, "decision");
    assert!(sa.drafting_ended);
    assert!((sa.value_eu - 0.25).abs() < 1e-12);
    assert!((sa.leaf_value_shaped - 0.3).abs() < 1e-12, "Blattwert aus Sicht des Spielers am Zug");
    assert_eq!(sa.other_value_source, "flipped_pass");
    assert_eq!(sa.other_raw_value, Some(0.4));
    assert!((sa.other_value_eu.expect("Zweipass") - 0.7).abs() < 1e-6);
    assert_eq!(sa.visits, 6);
    assert_eq!(sa.search_root_visits, 10);
    assert_eq!(sa.move_number, 17);
    assert_eq!(sa.search_index, 1);
    let sb = &out.samples[1];
    assert_eq!(sb.depth, 3, "Zufallsknoten zaehlt als Kante");
    assert_eq!(sb.tree_kind, "stack_draw_outcome");
    assert!((sb.value_eu - 0.6).abs() < 1e-6);
    // Knoten ohne abgelegten geflippten Pass im Zweipass-Fall: kein Wert, Grund.
    assert_eq!(sb.other_value_source, "flipped_pass_missing");
    assert_eq!(sb.other_raw_value, None);
    assert_eq!(sb.other_value_eu, None);
    // Ohne Installation: kein Sampler, kein Effekt.
    leaf_sampler_arm(1);
    leaf_sampler_offer_tree(&nodes, false);
    assert!(leaf_sampler_take().is_none());
}

/// Zweiter Blattwert an einem echten Baum (`PREREG_entity_leaf_value_calibration.md`
/// par.6.3): im Zweipass-Fall (`single_pass_other_val = false`) ist die Quelle
/// "flipped_pass" und `other_value_eu` bitgleich zu dem, was die Suche am
/// Knoten fuer den anderen Spieler fuehrt (`win_p_leaf[1 - leaf_player]` =
/// `leaf_win_prob` des geflippten Passes; das Testnetz hat kein `value_p`,
/// geprueft), und mindestens ein Blatt ist KEINE Nullsumme (echter zweiter
/// Pass). Im Einpass-Fall "one_minus_mover" mit `other = 1 - mover`.
/// Die Partie-unabhaengigen Felder (`raw_value`, `value_eu`) sind in beiden
/// Modi aus demselben Mover-Pass.
#[test]
fn leaf_sampler_other_value_source_and_value_on_real_tree() {
    let net = load_test_net();
    let mut rng = StdRng::seed_from_u64(2026_12_08);
    let off = search_config_off();
    let on = SearchConfig { single_pass_other_val: true, ..search_config_off() };
    let mut checked_two = 0usize;
    let mut non_zero_sum = 0usize;
    let mut checked_one = 0usize;
    for gi in 0..6u64 {
        let Some(state) = random_drafting_state(gi, 12, &mut rng) else { continue };
        for (cfg, single) in [(&off, false), (&on, true)] {
            let mut t = StdRng::seed_from_u64(300 + gi);
            let nodes = build_gumbel_tree_inner(&net, None, &state, 32, false, &mut t, None, true, cfg);
            assert!(nodes.len() > 1, "Spiel {gi}: Testaufbau, der Baum muss expandieren");
            // Reservoir groesser als jeder Baum: alle Kandidaten in Knotenreihenfolge.
            leaf_sampler_install(100_000, 1);
            leaf_sampler_arm(1);
            leaf_sampler_offer_tree(&nodes, single);
            let out = leaf_sampler_take().expect("installiert");
            let cand: Vec<usize> = (1..nodes.len()).filter(|&i| is_leaf_sample_candidate(&nodes[i])).collect();
            assert_eq!(out.samples.len(), cand.len(), "Spiel {gi}: alle Kandidaten gezogen");
            for (s, &i) in out.samples.iter().zip(cand.iter()) {
                let node = &nodes[i];
                let other = 1 - s.leaf_player;
                assert_eq!(s.raw_value.to_bits(), node.raw_value.unwrap().to_bits());
                let o_eu = s.other_value_eu.expect("Netzblatt hat einen zweiten Wert");
                if single {
                    assert_eq!(s.other_value_source, "one_minus_mover", "Spiel {gi} Knoten {i}");
                    assert!((s.value_eu + o_eu - 1.0).abs() < 1e-12, "Spiel {gi} Knoten {i}: Einpass ist Nullsumme");
                    assert!(node.other_raw_value.is_none(), "Einpass legt keinen geflippten Pass ab");
                    checked_one += 1;
                } else {
                    assert_eq!(s.other_value_source, "flipped_pass", "Spiel {gi} Knoten {i}");
                    assert_eq!(s.other_raw_value, node.other_raw_value);
                    assert_eq!(
                        o_eu.to_bits(),
                        node.win_p_leaf[other].to_bits(),
                        "Spiel {gi} Knoten {i}: Wert der Suche fuer den anderen Spieler"
                    );
                    assert_eq!(s.value_eu.to_bits(), node.win_p_leaf[s.leaf_player].to_bits());
                    if (s.value_eu + o_eu - 1.0).abs() > 1e-6 {
                        non_zero_sum += 1;
                    }
                    checked_two += 1;
                }
            }
        }
    }
    assert!(checked_two >= 20 && checked_one >= 20, "zu wenige Blaetter ({checked_two}, {checked_one})");
    assert!(non_zero_sum > 0, "Zweipass: kein Blatt mit echtem zweiten Pass (alle Nullsumme)");
}

#[test]
fn sample_gumbel_is_reproducible_with_fixed_seed() {
    let mut rng_a = StdRng::seed_from_u64(42);
    let mut rng_b = StdRng::seed_from_u64(42);
    let a: Vec<f64> = (0..20).map(|_| sample_gumbel(&mut rng_a)).collect();
    let b: Vec<f64> = (0..20).map(|_| sample_gumbel(&mut rng_b)).collect();
    assert_eq!(a, b, "gleicher Seed muss dieselbe Gumbel-Folge liefern");
    // Sanity: nicht alle Werte identisch (echte Ziehung, keine Konstante).
    assert!(a.iter().any(|&x| (x - a[0]).abs() > 1e-6));
}

#[test]
fn gumbel_sigma_matches_formula_directly() {
    let q = 0.7;
    let max_n = 30u32;
    let expected = (GUMBEL_C_VISIT + max_n as f64) * gumbel_c_scale() * q;
    assert!((gumbel_sigma(q, max_n) - expected).abs() < 1e-12);
}

#[test]
fn v_mix_falls_back_to_node_own_value_when_no_child_visited() {
    // Wurzel mit eigenem Blattwert 0.42 (Mover-Perspektive, current_player=0),
    // ein Kind, aber NIE besucht (visits=0) -- v_mix muss exakt auf den
    // eigenen Blattwert zurueckfallen (kein NaN, keine Division durch 0).
    let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
    root.leaf_value = [0.42, 0.58];
    let child = gumbel_test_node(0.5, 0, 0.0, 1);
    let nodes = vec![root, child];
    let mut nodes = nodes;
    nodes[0].children.push(1);
    assert!((v_mix(&nodes, 0) - 0.42).abs() < 1e-12);
}

#[test]
fn v_mix_matches_hand_computed_example_with_two_visited_children() {
    // Wurzel: eigener Blattwert 0.5 (current_player=0). Zwei Kinder:
    // Kind A prior=0.6 visits=4 value_sum=2.4 (Q=0.6), Kind B prior=0.2
    // visits=2 value_sum=1.6 (Q=0.8). N_total = 4+2 = 6.
    // weighted_Q = (0.6*0.6 + 0.2*0.8) / (0.6+0.2) = (0.36+0.16)/0.8 = 0.65
    // v_mix = (0.5 + 6*0.65) / (1+6) = (0.5 + 3.9) / 7 = 0.62857142857...
    let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
    root.leaf_value = [0.5, 0.5];
    let child_a = gumbel_test_node(0.6, 4, 2.4, 1);
    let child_b = gumbel_test_node(0.2, 2, 1.6, 1);
    let mut nodes = vec![root, child_a, child_b];
    nodes[0].children.push(1);
    nodes[0].children.push(2);
    let expected = (0.5 + 6.0 * 0.65) / 7.0;
    assert!((v_mix(&nodes, 0) - expected).abs() < 1e-9, "v_mix={} expected={}", v_mix(&nodes, 0), expected);
}

#[test]
fn completed_q_uses_own_q_for_visited_and_v_mix_for_unvisited() {
    let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
    root.leaf_value = [0.5, 0.5];
    let child_a = gumbel_test_node(0.6, 4, 2.4, 1); // Q=0.6, besucht
    let mut nodes = vec![root, child_a];
    nodes[0].children.push(1);
    nodes[0].untried.push((Action::Pass, 0.1));
    nodes[0].untried.push((Action::Pass, 0.05));
    let cq = completed_q_per_candidate(&nodes, 0);
    assert_eq!(cq.len(), 3, "1 Kind + 2 untried");
    assert!((cq[0].1 - 0.6).abs() < 1e-9, "besuchtes Kind behaelt eigenes Q");
    let vmix = v_mix(&nodes, 0);
    assert!((cq[1].1 - vmix).abs() < 1e-12, "unbesucht #1 bekommt v_mix");
    assert!((cq[2].1 - vmix).abs() < 1e-12, "unbesucht #2 bekommt v_mix");
    assert!((cq[1].1 - cq[2].1).abs() < 1e-12, "alle unbesuchten Kandidaten teilen denselben v_mix");
}

// ── PREREG_implicit_minimax_backup.md par.1: Implicit-Minimax-Backups ──

#[test]
fn mix_q_with_implicit_minimax_is_identity_at_alpha_zero() {
    // Abnahmekriterium: alpha=0.0 muss q_mc BYTE-IDENTISCH zurueckgeben
    // (exakter Vergleich, keine Epsilon-Toleranz).
    assert_eq!(mix_q_with_implicit_minimax(0.37, 0.91, 0.0), 0.37);
    assert_eq!(mix_q_with_implicit_minimax(0.0, 1.0, 0.0), 0.0);
}

#[test]
fn mix_q_with_implicit_minimax_blends_at_nonzero_alpha() {
    // alpha=0.5: Q = 0.5*q_mc + 0.5*v_im -- Hand-Rechnung.
    let got = mix_q_with_implicit_minimax(0.2, 0.8, 0.5);
    assert!((got - 0.5).abs() < 1e-12, "got={got}, erwartet 0.5");
}

#[test]
fn update_im_value_backup_picks_the_movers_best_visited_child_full_vector() {
    // Wurzel zieht Spieler 0 (mover). Zwei besuchte Kinder mit
    // unterschiedlichem im_value[0] -- die Wurzel muss den VOLLEN Vektor
    // des fuer Spieler 0 besseren Kindes uebernehmen (nicht nur die
    // eigene Komponente, siehe `update_im_value_backup`-Doku: der Zug
    // legt beide Spielerwerte fest, nicht nur den des Ziehers).
    let root = gumbel_test_node(0.0, 0, 0.0, 0);
    let mut child_a = gumbel_test_node(0.5, 1, 0.0, 1);
    child_a.im_value = [0.2, 0.8];
    let mut child_b = gumbel_test_node(0.5, 1, 0.0, 1);
    child_b.im_value = [0.9, 0.1];
    let mut nodes = vec![root, child_a, child_b];
    nodes[0].children.push(1);
    nodes[0].children.push(2);
    update_im_value_backup(&mut nodes, 0);
    assert_eq!(nodes[0].im_value, [0.9, 0.1], "Spieler 0 (Zieher an der Wurzel) waehlt Kind B (0.9 > 0.2)");
}

#[test]
fn update_im_value_backup_ignores_unvisited_children() {
    let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
    root.im_value = [0.5, 0.5];
    let mut child_unvisited = gumbel_test_node(0.5, 0, 0.0, 1); // visits=0
    child_unvisited.im_value = [0.99, 0.01]; // waere fuer Spieler 0 die beste Wahl -- darf NICHT zaehlen
    let mut nodes = vec![root, child_unvisited];
    nodes[0].children.push(1);
    update_im_value_backup(&mut nodes, 0);
    assert_eq!(
        nodes[0].im_value,
        [0.5, 0.5],
        "unbesuchtes Kind darf den Minimax nicht beeinflussen -- Wurzelwert bleibt der Blattwert"
    );
}

#[test]
fn backprop_path_updates_visits_value_and_im_value_together() {
    // End-zu-Ende-Test des additiven Backup-Kerns: EIN Aufruf muss
    // Bestandsverhalten (`visits`/`value`) UND die neue `im_value`-
    // Fortpflanzung entlang desselben Pfads leisten. Bestandskonvention
    // (unveraendert, siehe `backprop_path`): `value` ist der Blattwert
    // DES BESUCHTEN BLATTS (hier: `child`), NICHT der jeweils eigene
    // `leaf_value` jedes Vorfahrenknotens -- root.leaf_value bleibt daher
    // in dieser Rechnung ungenutzt (nur fuer root's EIGENE Knotenerzeugung
    // relevant, hier irrelevant, siehe Kommentar unten).
    let mut root = gumbel_test_node(0.0, 0, 0.0, 0); // player_who_acted default 0
    root.leaf_value = [0.9, 0.1]; // bewusst ANDERS als child, um die Bestandskonvention zu belegen
    root.im_value = [0.9, 0.1];
    let mut child = gumbel_test_node(0.5, 0, 0.0, 1);
    child.player_who_acted = 0; // root's Mover hat diesen Zug gewaehlt
    child.leaf_value = [0.3, 0.7];
    child.im_value = [0.3, 0.7];
    let mut nodes = vec![root, child];
    nodes[0].children.push(1);
    nodes[1].parent = Some(0); // gumbel_test_node setzt parent immer auf None
    backprop_path(&mut nodes, 1);
    assert_eq!(nodes[1].visits, 1);
    assert!((nodes[1].value - 0.3).abs() < 1e-12, "Kind-Backprop: value[player_who_acted=0]=0.3");
    assert_eq!(nodes[1].im_value, [0.3, 0.7], "Blatt ohne eigene Kinder: im_value bleibt der Blattwert");
    assert_eq!(nodes[0].visits, 1);
    assert!(
        (nodes[0].value - 0.3).abs() < 1e-12,
        "Wurzel-Backprop verwendet DES BLATTS leaf_value[player_who_acted=0]=0.3, NICHT root.leaf_value"
    );
    assert_eq!(
        nodes[0].im_value,
        [0.3, 0.7],
        "Wurzel hat genau ein besuchtes Kind -- dessen im_value wird trivial uebernommen"
    );
}

#[test]
fn completed_q_per_candidate_mixed_matches_plain_at_alpha_zero() {
    // Abnahmekriterium 4b (Byte-/Ergebnis-Identitaet bei alpha=0).
    let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
    root.leaf_value = [0.5, 0.5];
    let mut child_a = gumbel_test_node(0.6, 4, 2.4, 1); // Q_MC=0.6
    child_a.im_value = [0.99, 0.01]; // deutlich abweichend -- darf bei alpha=0 NICHT wirken
    let mut nodes = vec![root, child_a];
    nodes[0].children.push(1);
    nodes[0].untried.push((Action::Pass, 0.1));
    let plain = completed_q_per_candidate(&nodes, 0);
    let mixed = completed_q_per_candidate_mixed(&nodes, 0, 0.0);
    assert_eq!(plain, mixed, "alpha=0.0 muss byte-identisch zur ungemischten Funktion sein");
}

#[test]
fn completed_q_per_candidate_mixed_differs_from_plain_at_nonzero_alpha() {
    // Abnahmekriterium 4a (Wirkungsnachweis): bei alpha=0.5 UND
    // im_value != Q_MC muss sich die gemischte Selektions-Q sichtbar vom
    // reinen Q_MC unterscheiden.
    let mut root = gumbel_test_node(0.0, 0, 0.0, 0); // Wurzel-Mover = Spieler 0
    root.leaf_value = [0.5, 0.5];
    let mut child_a = gumbel_test_node(0.6, 4, 2.4, 1); // Q_MC=0.6
    child_a.im_value = [0.9, 0.1]; // Perspektive Spieler 0 (Wurzel-Mover): 0.9
    let mut nodes = vec![root, child_a];
    nodes[0].children.push(1);
    let plain = completed_q_per_candidate(&nodes, 0);
    let mixed = completed_q_per_candidate_mixed(&nodes, 0, 0.5);
    assert!((plain[0].1 - 0.6).abs() < 1e-12);
    let expected_mixed = 0.5 * 0.6 + 0.5 * 0.9;
    assert!((mixed[0].1 - expected_mixed).abs() < 1e-12, "mixed={} expected={}", mixed[0].1, expected_mixed);
    assert!((mixed[0].1 - plain[0].1).abs() > 1e-9, "Mischung muss die Selektions-Q sichtbar veraendern");
}

// ── PREREG_denial_tiebreak.md (Task E3): Perspektiv-Logik ───────────────

#[test]
fn opp_points_forecast_uses_own_opp_head_when_child_mover_equals_root_player() {
    // Zug wechselt NICHT (Kind-Zieher == root_player, z.B. ein
    // Mehrschritt-Zug ohne switch_player()): das Kind bewertet mit
    // `points_forecast` weiterhin root_player's EIGENE Punkte -- der
    // Gegner-Wert steckt im Kind-eigenen `opp_points_forecast`.
    let root_player = 0;
    let mut root = gumbel_test_node(0.0, 0, 0.0, root_player);
    root.opp_points_forecast = Some(0.0); // nur fuer den Kopf-Praesenz-Check relevant
    let mut child = gumbel_test_node(0.5, 1, 0.5, root_player); // Kind-Zieher == root_player
    child.points_forecast = Some(0.9); // waere root_player's EIGENE Punkte -- NICHT verwenden
    child.opp_points_forecast = Some(0.3); // root_player's GEGNER -- das gesuchte Ergebnis
    let nodes = vec![root, child];
    let got = opp_points_forecast_from_root_perspective(&nodes, root_player, 1).expect("Wert vorhanden");
    assert!((got - 0.3).abs() < 1e-6, "got={got}, erwartet 0.3 (opp_points_forecast des Kindes)");
}

#[test]
fn opp_points_forecast_uses_own_points_head_when_child_mover_is_the_opponent() {
    // Normalfall: Zug wechselt (Kind-Zieher == 1-root_player). Das Kind
    // bewertet mit seinem EIGENEN `points_forecast` bereits die Punkte
    // SEINES Ziehers, also des Wurzel-GEGNERS -- direkt verwenden.
    let root_player = 0;
    let mut root = gumbel_test_node(0.0, 0, 0.0, root_player);
    root.opp_points_forecast = Some(0.0);
    let mut child = gumbel_test_node(0.5, 1, 0.5, 1 - root_player); // Kind-Zieher == Gegner
    child.points_forecast = Some(0.4); // Gegners EIGENE Punkte -- das gesuchte Ergebnis
    child.opp_points_forecast = Some(0.9); // waere hier faelschlich root_player's EIGENE Punkte
    let nodes = vec![root, child];
    let got = opp_points_forecast_from_root_perspective(&nodes, root_player, 1).expect("Wert vorhanden");
    assert!((got - 0.4).abs() < 1e-6, "got={got}, erwartet 0.4 (points_forecast des Kindes)");
}

#[test]
fn opp_points_forecast_is_none_when_the_needed_head_is_missing_on_the_child() {
    // Zug wechselt (braucht `points_forecast`), aber genau der fehlt am
    // Kind -- KEIN Rueckfall auf `opp_points_forecast` (der waere hier
    // die FALSCHE Perspektive), stattdessen `None`.
    let root_player = 0;
    let root = gumbel_test_node(0.0, 0, 0.0, root_player);
    let mut child = gumbel_test_node(0.5, 1, 0.5, 1 - root_player);
    child.points_forecast = None;
    child.opp_points_forecast = Some(0.7);
    let nodes = vec![root, child];
    assert_eq!(opp_points_forecast_from_root_perspective(&nodes, root_player, 1), None);
}

// ── PREREG_denial_tiebreak.md (Task E3): Tie-Break-Kern ─────────────────
//
// Alle Kern-Tests bauen dieselbe Zwei-Kind-Wurzel (Normalfall: Kinder
// wechseln den Zieher, siehe `opp_points_forecast_uses_own_points_head_
// when_child_mover_is_the_opponent` oben) und variieren nur `eps`/die
// Kandidaten-Werte -- `apply_denial_tiebreak_with` ist der reine,
// env-freie Entscheidungskern (siehe dessen Doku), direkt testbar.
//
// Gemeinsamer Zaehler-Zugriff (`note_denial_tiebreak`/`denial_tiebreak_
// stats`) ist prozessweit -- ein Mutex serialisiert wenigstens diese
// Testgruppe untereinander, gleiches Kompromiss-Muster wie
// `AGGRESSION_TEST_LOCK` weiter unten.
static DENIAL_TIEBREAK_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Baut Wurzel (current_player=0, opp-Kopf vorhanden) + zwei Kinder
/// (current_player=1, Normalfall) mit fest verdrahteten `(Q, points_
/// forecast)`-Paaren -- `nodes[1]`/`nodes[2]` sind Kandidat A/B.
fn denial_tiebreak_test_nodes(q_a: f64, opp_a: f32, q_b: f64, opp_b: f32) -> Vec<Node> {
    let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
    root.opp_points_forecast = Some(0.0); // Kopf-Praesenz-Check
    root.children = vec![1, 2];
    let mut child_a = gumbel_test_node(0.5, 10, q_a * 10.0, 1);
    child_a.points_forecast = Some(opp_a);
    let mut child_b = gumbel_test_node(0.5, 10, q_b * 10.0, 1);
    child_b.points_forecast = Some(opp_b);
    vec![root, child_a, child_b]
}

#[test]
fn denial_tiebreak_eps_zero_returns_baseline_unchanged_byte_identical() {
    let _guard = DENIAL_TIEBREAK_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_denial_tiebreak_stats();
    // B waere bei jedem eps>0 der Gewinner (gleiches Q, viel niedrigere
    // Gegner-Punkte) -- bei eps=0.0 MUSS trotzdem exakt `baseline`
    // zurueckkommen (Bestandsverhalten, kein Vergleich stattgefunden).
    let nodes = denial_tiebreak_test_nodes(0.6, 0.5, 0.6, 0.1);
    assert_eq!(apply_denial_tiebreak_with(&nodes, 1, 0.0), 1);
    assert_eq!(denial_tiebreak_stats(), (0, 0), "eps=0.0 darf die Zaehler nicht anfassen");
    reset_denial_tiebreak_stats();
}

#[test]
fn denial_tiebreak_swaps_to_lower_opp_points_inside_the_window() {
    let _guard = DENIAL_TIEBREAK_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_denial_tiebreak_stats();
    // A: Q=0.60 (Basis), Gegner-Punkte 0.5. B: Q=0.58 (innerhalb eps=0.05
    // um 0.60), Gegner-Punkte 0.1 (niedriger) -- B muss gewinnen.
    let nodes = denial_tiebreak_test_nodes(0.6, 0.5, 0.58, 0.1);
    assert_eq!(apply_denial_tiebreak_with(&nodes, 1, 0.05), 2);
    assert_eq!(denial_tiebreak_stats(), (1, 1), "ein Feuern von einer Gesamtauswertung");
    reset_denial_tiebreak_stats();
}

#[test]
fn denial_tiebreak_ignores_candidates_outside_the_window() {
    let _guard = DENIAL_TIEBREAK_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_denial_tiebreak_stats();
    // Wie oben, aber B liegt mit Q=0.50 ausserhalb des eps=0.05-Fensters
    // um 0.60 -- trotz niedrigerer Gegner-Punkte bleibt die Basis A.
    let nodes = denial_tiebreak_test_nodes(0.6, 0.5, 0.50, 0.1);
    assert_eq!(apply_denial_tiebreak_with(&nodes, 1, 0.05), 1);
    assert_eq!(denial_tiebreak_stats(), (0, 1), "kein Feuern, aber EINE Gesamtauswertung");
    reset_denial_tiebreak_stats();
}

#[test]
fn denial_tiebreak_single_child_returns_baseline_unchanged() {
    let _guard = DENIAL_TIEBREAK_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_denial_tiebreak_stats();
    let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
    root.opp_points_forecast = Some(0.0);
    root.children = vec![1];
    let mut only_child = gumbel_test_node(0.5, 10, 6.0, 1);
    only_child.points_forecast = Some(0.9);
    let nodes = vec![root, only_child];
    assert_eq!(apply_denial_tiebreak_with(&nodes, 1, 0.5), 1, "einziger Kandidat bleibt Basis");
    assert_eq!(denial_tiebreak_stats(), (0, 1));
    reset_denial_tiebreak_stats();
}

#[test]
fn denial_tiebreak_missing_opp_head_is_inert_and_does_not_touch_counters() {
    let _guard = DENIAL_TIEBREAK_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_denial_tiebreak_stats();
    let mut nodes = denial_tiebreak_test_nodes(0.6, 0.5, 0.58, 0.1);
    nodes[0].opp_points_forecast = None; // Legacy-Netz ohne opp_points-Kopf
    assert_eq!(apply_denial_tiebreak_with(&nodes, 1, 0.05), 1, "inert -> Basis unveraendert");
    assert_eq!(denial_tiebreak_stats(), (0, 0), "kein Kopf -> gar keine Auswertung gezaehlt");
    reset_denial_tiebreak_stats();
}

// ── PREREG_denial_tiebreak.md, Abschnitt "E3b": reines Qualifikations-
// kriterium (`denial_uncert_qualifies`) -- Tests (a)-(e) aus dem
// Implementierungsauftrag, direkt auf der reinen Funktion (kein Node-
// Fixture noetig, kein Env-/Zaehler-Zugriff).

#[test]
fn denial_uncert_qualifies_rejects_candidate_with_too_few_visits() {
    // (a) Besuchs-Gate greift VOR dem Unsicherheits-Fenster: n_a=40 <
    // 0.5*100=50 -- disqualifiziert, OBWOHL q_a==q_b (das Fenster selbst
    // waere trivial erfuellt).
    assert!(!denial_uncert_qualifies(40.0, 0.6, 100.0, 0.6, 1.0, 0.5));
}

#[test]
fn denial_uncert_qualifies_accepts_candidate_inside_the_se_window() {
    // (b) n_a=n_b=100 (Besuchs-Gate erfuellt), q_a=0.55, q_b=0.6, z=1.0:
    // Q_pool=(0.55+0.6)/2=0.575, SE=sqrt(0.575*0.425*(1/100+1/100))
    // =sqrt(0.0048875)=0.069911..., q_b-q_a=0.05 <= 1.0*SE -- qualifiziert.
    assert!(denial_uncert_qualifies(100.0, 0.55, 100.0, 0.6, 1.0, 0.5));
}

#[test]
fn denial_uncert_qualifies_rejects_candidate_outside_the_se_window() {
    // (c) Gleiche Besuchszahlen wie (b), aber q_a=0.4 (deutlich
    // schlechter): Q_pool=0.5, SE=sqrt(0.5*0.5*0.02)=0.070711...,
    // q_b-q_a=0.2 liegt klar ausserhalb -- nicht qualifiziert.
    assert!(!denial_uncert_qualifies(100.0, 0.4, 100.0, 0.6, 1.0, 0.5));
}

#[test]
fn denial_uncert_qualifies_with_z_zero_only_the_winner_itself_qualifies() {
    // (d) z=0.0 kollabiert das Fenster auf `q_b-q_a<=0`: ein schwaecherer
    // Kandidat (q_a<q_b) qualifiziert NIE, nur der Sieger im Vergleich mit
    // sich selbst (q_a==q_b) -- "aus", exakt wie bei E3s eps=0.
    assert!(!denial_uncert_qualifies(100.0, 0.55, 100.0, 0.6, 0.0, 0.5));
    assert!(denial_uncert_qualifies(100.0, 0.6, 100.0, 0.6, 0.0, 0.5));
}

#[test]
fn denial_uncert_qualifies_handles_zero_visits_and_zero_se_edge_cases() {
    // (e) N=0: `1/n_a`/`1/n_b` waere undefiniert -- Randfall-Regel greift
    // (nur EXAKTE Q-Gleichheit qualifiziert). `min_visit_frac=0.0`, damit
    // das Besuchs-Gate selbst hier nicht schon vorher blockiert (n_a=0 >=
    // 0.0*n_b ist immer wahr).
    assert!(
        !denial_uncert_qualifies(0.0, 0.5, 100.0, 0.6, 1.0, 0.0),
        "n_a=0, Q ungleich -> nicht qualifiziert"
    );
    assert!(
        denial_uncert_qualifies(0.0, 0.6, 100.0, 0.6, 1.0, 0.0),
        "n_a=0, Q gleich -> qualifiziert"
    );
    assert!(
        denial_uncert_qualifies(100.0, 0.5, 0.0, 0.5, 1.0, 0.0),
        "n_b=0, Q gleich -> qualifiziert"
    );
    // SE=0 auch ueber den Q_pool-Rand erreichbar (n_a=n_b=100, beide Q=1.0
    // -> Q_pool exakt 1.0 -> SE=0), NICHT ueber N=0 -- andere Ursache,
    // gleiche Randfall-Regel.
    assert!(
        denial_uncert_qualifies(100.0, 1.0, 100.0, 1.0, 1.0, 0.5),
        "Q_pool=1.0 => SE=0, aber Q gleich -> qualifiziert"
    );
}

// ── PREREG_denial_tiebreak.md, Abschnitt "E3b": Konfigurations-Konflikt
// (E3 UND E3b gleichzeitig aktiv) -- reine Guard-Funktion, bewusst OHNE
// die echten `denial_tiebreak_eps()`/`denial_uncert_z()`-OnceLocks
// anzufassen (siehe deren Doku-Warnung vor Test-Kontamination).

#[test]
#[should_panic(expected = "MOSAIC_DENIAL_TIEBREAK_EPS")]
fn denial_tiebreak_config_panics_when_both_mechanisms_are_set() {
    assert_denial_tiebreak_config_not_conflicting(0.01, 1.0);
}

#[test]
fn denial_tiebreak_config_allows_either_mechanism_alone_or_neither() {
    assert_denial_tiebreak_config_not_conflicting(0.0, 0.0); // beide aus
    assert_denial_tiebreak_config_not_conflicting(0.01, 0.0); // nur E3
    assert_denial_tiebreak_config_not_conflicting(0.0, 1.0); // nur E3b
    // Kein Panic bis hierher = Testerfolg.
}

// ── PREREG_denial_tiebreak.md, Abschnitt "E3b": `apply_denial_tiebreak_
// uncert_with` End-zu-End auf echten `Node`-Fixtures (Verdrahtung von
// Besuchs-Gate + SE-Fenster + Perspektiven-Logik + Debug-Zaehler) --
// gleiches Lock-/Reset-Muster wie die E3-Kern-Tests oben.

/// Wie `denial_tiebreak_test_nodes`, aber mit KONFIGURIERBAREN
/// Besuchszahlen je Kandidat (E3b braucht das Besuchs-Gate, E3 nicht --
/// dort waren die Besuche daher auf einen festen Wert verdrahtet).
fn denial_tiebreak_uncert_test_nodes(
    q_a: f64,
    n_a: u32,
    opp_a: f32,
    q_b: f64,
    n_b: u32,
    opp_b: f32,
) -> Vec<Node> {
    let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
    root.opp_points_forecast = Some(0.0); // Kopf-Praesenz-Check
    root.children = vec![1, 2];
    let mut child_a = gumbel_test_node(0.5, n_a, q_a * n_a as f64, 1);
    child_a.points_forecast = Some(opp_a);
    let mut child_b = gumbel_test_node(0.5, n_b, q_b * n_b as f64, 1);
    child_b.points_forecast = Some(opp_b);
    vec![root, child_a, child_b]
}

#[test]
fn denial_tiebreak_uncert_z_zero_returns_baseline_unchanged_byte_identical() {
    let _guard = DENIAL_TIEBREAK_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_denial_tiebreak_stats();
    // B waere bei jedem z>0 (weites Fenster, gleiche Besuche) der Gewinner
    // (gleiches Q, viel niedrigere Gegner-Punkte) -- bei z=0.0 MUSS
    // trotzdem exakt `baseline` zurueckkommen, keine Zaehler-Buchung.
    let nodes = denial_tiebreak_uncert_test_nodes(0.6, 100, 0.5, 0.6, 100, 0.1);
    assert_eq!(apply_denial_tiebreak_uncert_with(&nodes, 1, 0.0, 0.5), 1);
    assert_eq!(denial_tiebreak_stats(), (0, 0), "z=0.0 darf die Zaehler nicht anfassen");
    reset_denial_tiebreak_stats();
}

#[test]
fn denial_tiebreak_uncert_swaps_to_lower_opp_points_inside_the_se_window() {
    let _guard = DENIAL_TIEBREAK_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_denial_tiebreak_stats();
    // A (Basis): Q=0.6, N=100, Gegner-Punkte 0.5. B: Q=0.55 (innerhalb des
    // z=1.0-SE-Fensters, siehe `denial_uncert_qualifies_accepts_candidate_
    // inside_the_se_window`), N=100 (Besuchs-Gate erfuellt), Gegner-Punkte
    // 0.1 -- B muss gewinnen.
    let nodes = denial_tiebreak_uncert_test_nodes(0.6, 100, 0.5, 0.55, 100, 0.1);
    assert_eq!(apply_denial_tiebreak_uncert_with(&nodes, 1, 1.0, 0.5), 2);
    assert_eq!(denial_tiebreak_stats(), (1, 1), "ein Feuern von einer Gesamtauswertung");
    reset_denial_tiebreak_stats();
}

#[test]
fn denial_tiebreak_uncert_visit_gate_excludes_low_visit_candidate() {
    let _guard = DENIAL_TIEBREAK_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_denial_tiebreak_stats();
    // B haette (gleiches Q wie A, niedrigere Gegner-Punkte) OHNE
    // Besuchs-Gate gewonnen -- aber N(B)=40 < 0.5*N(A)=50, das Gate
    // blockiert VOR dem SE-Fenster (siehe `denial_uncert_qualifies_
    // rejects_candidate_with_too_few_visits`).
    let nodes = denial_tiebreak_uncert_test_nodes(0.6, 100, 0.5, 0.6, 40, 0.1);
    assert_eq!(apply_denial_tiebreak_uncert_with(&nodes, 1, 1.0, 0.5), 1);
    assert_eq!(denial_tiebreak_stats(), (0, 1), "kein Feuern, aber EINE Gesamtauswertung");
    reset_denial_tiebreak_stats();
}

#[test]
fn denial_tiebreak_uncert_missing_opp_head_is_inert_and_does_not_touch_counters() {
    let _guard = DENIAL_TIEBREAK_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_denial_tiebreak_stats();
    let mut nodes = denial_tiebreak_uncert_test_nodes(0.6, 100, 0.5, 0.55, 100, 0.1);
    nodes[0].opp_points_forecast = None; // Legacy-Netz ohne opp_points-Kopf
    assert_eq!(apply_denial_tiebreak_uncert_with(&nodes, 1, 1.0, 0.5), 1, "inert -> Basis unveraendert");
    assert_eq!(denial_tiebreak_stats(), (0, 0), "kein Kopf -> gar keine Auswertung gezaehlt");
    reset_denial_tiebreak_stats();
}

// ── PREREG_opponent_disruption_v2.md §5.2: Stoerfenster-Zaehlmodus ──────
//
// Aufbau aller drei Tests: Wurzel mit Spieler 0 am Zug, der GEGNER
// (Spieler 1) hat eine begonnene Rot-Reihe mit 2 offenen Plaetzen
// (akuter Bedarf Rot = 2, Blau = 0). Fabrik 1 bietet 2x Rot und 1x Blau.
// Basiszug nimmt Blau (stoert nicht), Kandidat nimmt Rot (stoert).

static COLOR_DENIAL_PROBE_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn probe_stone(state: &GameState, color: crate::tile::TileColor, row: i32) -> Action {
    Action::Stone(crate::moves::Move {
        take: crate::moves::TakeAction {
            source: TakeSource::SmallFactorySun,
            color,
            factory_id: Some(state.factories[0].factory_id),
            moon_order: Vec::new(),
        },
        place: crate::moves::PlaceAction { row_index: row },
    })
}

/// Wurzel + zwei Kinder mit identischem Q/Besuch (Fenster qualifiziert
/// sicher), Basiszug `nodes[1]` = Blau, Kandidat `nodes[2]` = Rot in
/// Reihe `kandidat_row`.
fn probe_test_nodes(kandidat_row: i32) -> Vec<Node> {
    use crate::tile::TileColor::{Blau, Rot};
    let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
    root.state.factories[0].sun_tiles = vec![Rot, Rot, Blau];
    // Gegner (Spieler 1): begonnene Rot-Reihe der Kapazitaet 3 -> 2 offen.
    root.state.players[1].pattern_lines[2].color = Some(Rot);
    root.state.players[1].pattern_lines[2].tiles = vec![Rot];
    let basis_action = probe_stone(&root.state, Blau, 5);
    let kandidat_action = probe_stone(&root.state, Rot, kandidat_row);
    root.children = vec![1, 2];
    let mut basis = gumbel_test_node(0.5, 10, 6.0, 1); // Q = 0.6
    basis.action = Some(basis_action);
    let mut kandidat = gumbel_test_node(0.5, 10, 6.0, 1); // Q = 0.6, gleichwertig
    kandidat.action = Some(kandidat_action);
    vec![root, basis, kandidat]
}

#[test]
fn color_denial_probe_z_zero_counts_nothing() {
    let _guard = COLOR_DENIAL_PROBE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_color_denial_probe_stats();
    let nodes = probe_test_nodes(5);
    color_denial_probe_with(&nodes, 1, 0.0, 0.5);
    assert_eq!(color_denial_probe_stats(), (0, 0, 0), "z=0 darf keinen Zaehler anfassen");
    reset_color_denial_probe_stats();
}

#[test]
fn color_denial_probe_counts_windows_and_disruptability() {
    let _guard = COLOR_DENIAL_PROBE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_color_denial_probe_stats();
    // Kandidat legt 2x Rot in Reihe 6 (Kapazitaet 6, leer) -> kein
    // Ueberlauf, Stoerwirkung min(2, Bedarf 2) = 2 > Basis 0.
    let nodes = probe_test_nodes(5);
    color_denial_probe_with(&nodes, 1, 1.0, 0.5);
    assert_eq!(color_denial_probe_stats(), (1, 1, 1), "Fenster offen UND stoerbar");
    reset_color_denial_probe_stats();
}

#[test]
fn color_denial_probe_rejects_disruption_move_that_fills_the_floor_line() {
    let _guard = COLOR_DENIAL_PROBE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_color_denial_probe_stats();
    // GEGENPROBE zum Test darueber -- einzige Aenderung: Zielreihe 1
    // (Kapazitaet 1) statt 6. Dieselben 2 Rot-Fliesen erzeugen jetzt 1
    // Ueberlauf gegen 0 des Basiszugs; der Ueberlauf-Filter (PREREG §3,
    // korrigiert in §9.6) muss den Kandidaten verwerfen. Das Fenster
    // bleibt offen -- nur `stoerbar` faellt weg.
    let nodes = probe_test_nodes(0);
    color_denial_probe_with(&nodes, 1, 1.0, 0.5);
    assert_eq!(
        color_denial_probe_stats(),
        (1, 1, 0),
        "Ueberlauf-Kandidat darf NICHT als stoerbar zaehlen"
    );
    reset_color_denial_probe_stats();
}

#[test]
fn improved_policy_sums_to_one_and_matches_hand_example() {
    // Wurzel mit einem besuchten Kind (prior=0.5, Q=0.6, visits=3) und
    // zwei unbesuchten Kandidaten (prior=0.3, prior=0.2). max_N=3.
    let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
    root.leaf_value = [0.4, 0.6];
    let child = gumbel_test_node(0.5, 3, 1.8, 1); // Q = 1.8/3 = 0.6
    let mut nodes = vec![root, child];
    nodes[0].children.push(1);
    nodes[0].untried.push((Action::Pass, 0.3));
    nodes[0].untried.push((Action::Pass, 0.2));

    let policy = improved_policy(&nodes, 0);
    assert_eq!(policy.len(), 3);
    let total: f64 = policy.iter().sum();
    assert!((total - 1.0).abs() < 1e-9, "Policy muss zu 1.0 summieren, ist {total}");

    // Von Hand nachrechnen: max_N=3, vmix = (0.4 + 3*0.6)/(1+3) = 2.2/4 = 0.55
    let vmix_expected = (0.4 + 3.0 * 0.6) / 4.0;
    let score_child = 0.5f64.ln() + gumbel_sigma(0.6, 3);
    let score_u1 = 0.3f64.ln() + gumbel_sigma(vmix_expected, 3);
    let score_u2 = 0.2f64.ln() + gumbel_sigma(vmix_expected, 3);
    let expected = softmax_f64(&[score_child, score_u1, score_u2]);
    for (a, b) in policy.iter().zip(expected.iter()) {
        assert!((a - b).abs() < 1e-6, "policy={policy:?} expected={expected:?}");
    }
}

#[test]
fn gumbel_select_child_can_pick_a_strongly_preferred_unvisited_candidate_over_existing_children() {
    // Paket 2 (mctx-treue Tiefe-≥1-Auswahl, 2026-07-22): anders als die
    // alte Auswahl (nur ueber `nodes[nid].children`, ein separater
    // Widening-Cap entschied, WANN neue Kandidaten ueberhaupt entstehen
    // duerfen) muss die Auswahl jetzt auch einen bislang UNBESUCHTEN
    // Kandidaten (hoher Prior, N=0) waehlen koennen, selbst wenn ein Kind
    // schon 200 Besuche hat -- `N(a)/(1+ΣN)` bestraft den vielbesuchten
    // Kandidaten irgendwann so stark, dass ein hochpriorisierter, nie
    // besuchter Kandidat gewinnt.
    let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
    root.leaf_value = [0.5, 0.5];
    let child = gumbel_test_node(0.3, 200, 100.0, 1); // Q = 100/200 = 0.5, stark besucht
    let mut nodes = vec![root, child];
    nodes[0].children.push(1);
    nodes[0].untried.push((Action::Pass, 0.65)); // deutlich hoeherer Prior, N=0

    let idx = gumbel_select_child(&nodes, 0, &SearchConfig::from_env());
    assert_eq!(
        idx, 1,
        "Kombi-Index 1 (= der einzige untried-Kandidat, nach 1 Kind) haette gewaehlt werden muessen, war {idx}"
    );
}

/// PREREG_agent_encapsulation.md par.4 Punkt 4 (Pilot-Migration): der
/// KRONZEUGE-Test, der mit dem alten prozessweiten OnceLock unmoeglich
/// war (siehe Kommentar an `read_f64_env_implicit_minimax_a_default_and_
/// parsing` oben) -- ZWEI `SearchConfig`-Werte mit unterschiedlichem
/// `implicit_minimax_alpha` liefern im SELBEN Prozess, auf DEMSELBEN
/// Knotensatz, unterschiedliche `gumbel_select_child`-Ergebnisse. Baut
/// eine Situation, in der die Implicit-Minimax-Beimischung tatsaechlich
/// etwas aendert: ein besuchtes Kind mit hohem `value/visits`, aber
/// niedrigem `im_value` (die Minimax-Rueckpropagation "weiss" bereits,
/// dass der Zweig fuer den Zieher schlecht endet) -- bei `alpha=0` zaehlt
/// nur `value/visits`, bei hohem `alpha` dominiert `im_value`.
#[test]
fn search_config_with_different_alpha_in_same_process_yields_different_selection() {
    let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
    root.leaf_value = [0.5, 0.5];
    // Kind A: hoher MC-Q (0.9), aber niedriger im_value (0.1) -- Minimax
    // hat den Zweig schon als schlecht erkannt.
    let mut child_a = gumbel_test_node(0.5, 10, 9.0, 1); // Q = 9/10 = 0.9
    child_a.im_value = [0.1, 0.9];
    // Kind B: niedriger MC-Q (0.5), aber hoher im_value (0.9).
    let mut child_b = gumbel_test_node(0.5, 10, 5.0, 1); // Q = 5/10 = 0.5
    child_b.im_value = [0.9, 0.1];
    let mut nodes = vec![root, child_a, child_b];
    nodes[0].children.push(1);
    nodes[0].children.push(2);

    let cfg_off = SearchConfig { implicit_minimax_alpha: 0.0, ..search_config_off() };
    let cfg_on = SearchConfig { implicit_minimax_alpha: 1.0, ..search_config_off() };
    let idx_off = gumbel_select_child(&nodes, 0, &cfg_off);
    let idx_on = gumbel_select_child(&nodes, 0, &cfg_on);
    assert_ne!(
        idx_off, idx_on,
        "zwei SearchConfig-Werte im selben Prozess muessen unterschiedliche Selektion ergeben \
         (idx_off={idx_off} idx_on={idx_on}) -- genau das war mit dem alten OnceLock nicht pruefbar"
    );
}

// `SearchConfig::from_env()` liest den ECHTEN Produktions-Env-Namen
// (`MOSAIC_IMPLICIT_MINIMAX_A`, anders als `read_f64_env_*`-Tests, die
// bewusst synthetische Namen nutzen) UND cacht NICHTS mehr (siehe
// `SearchConfig::from_env`-Doku) -- ein Mutex serialisiert die beiden
// folgenden Tests untereinander, gleiches Kompromiss-Muster wie
// `DENIAL_TIEBREAK_TEST_LOCK`/`AGGRESSION_TEST_LOCK`.
static SEARCH_CONFIG_ENV_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Alle Knoepfe aus, env-unabhaengig (Bestandsverhalten) -- fuer Tests,
/// die eine Config brauchen, ohne die Umgebung zu lesen.
fn search_config_off() -> SearchConfig {
    SearchConfig {
        implicit_minimax_alpha: 0.0,
        long_row_init_shaping_w: 0.0,
        score_utility_c: 0.0,
        score_utility_b: SCORE_UTILITY_B_DEFAULT,
        score_utility_root_margin: None,
        envelope_search_c: 0.0,
        envelope_tiling_w: 0.0,
        envelope_profile: crate::envelope::ENVELOPE_PROFILE_DEFAULT,
        envelope_tiling_value_w: 0.0,
        envelope_projection_mode: 0,
        envelope_flush_w: 0.0,
        envelope_hull_form: 1,
        special_row6_w: 0.0,
        dead_cell_w: 0.0,
        out_wild_w: 0.0,
        round_est_c: 0.0,
        round_est_b_profile: ROUND_EST_B_PROFILE_DEFAULT,
        special_unlock_w: 0.0,
        special_unlock_beta: SPECIAL_UNLOCK_BETA_DEFAULT,
        return_order_mode: 0,
        start_by_search: 0,
        // AUSNAHME von "nichts ist an": der BESTAND dieses Knopfs IST
        // der eingeschaltete Zustand (PREREG_moon_stack_order.md par.4,
        // Fan-out seit 2026-07-01 ohne Knopf). `0` waere hier eine
        // Verhaltensaenderung, kein Nullpunkt.
        moon_order_variants: MOON_ORDER_VARIANTS_DEFAULT,
        // Wird bei `moon_order_variants != 2` nie gelesen; der Default
        // steht hier trotzdem, damit der Helfer die Umgebung nicht
        // braucht.
        moon_order_search_sims: MOON_ORDER_SEARCH_SIMS_DEFAULT,
        moon_order_search_scale: MOON_ORDER_SEARCH_SCALE_DEFAULT,
        tau_tiebreak_q: TAU_TIEBREAK_Q_DEFAULT,
        round_transition_leaf: ROUND_TRANSITION_LEAF_DEFAULT,
        round_transition_leaf_ctx: None,
        // ZWEITE AUSNAHME von "nichts ist an" (wie `moon_order_variants`
        // darueber): der BESTAND dieses Knopfs IST der eingeschaltete
        // Zustand (par.16.10, bis 2026-09-17 die Konstante
        // `NET_TILING_TIEBREAK_ENABLED = true`). `0` waere hier eine
        // Verhaltensaenderung, kein Nullpunkt.
        net_tiling_tiebreak: crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT,
        // E1 aus = zwei Vorwaertspaesse, Bestand.
        single_pass_other_val: SINGLE_PASS_OTHER_VAL_DEFAULT,
        two_pass_symmetric: false,
        two_pass_max_depth: None,
        world_check: WORLD_CHECK_OFF,
        world_check_delta_q: None,
        world_check_worlds: WORLD_CHECK_WORLDS_DEFAULT,
        world_check_sims_frac: WORLD_CHECK_SIMS_FRAC_DEFAULT,
        world_check_node_kinds: None,
        // DRITTE AUSNAHME von "nichts ist an": der Bestand des
        // Runde-5-Schalters ist der Loeser (an), `false` waere hier eine
        // Verhaltensaenderung.
        r5_net_solver: crate::round5::NET_SOLVER_DEFAULT,
        // Loeser-Bauform und -Budget (par.5a): Bestand, als Konstanten
        // statt Env-Getter, aus demselben Grund wie die Stilmittel unten.
        r5_solver_iterative: crate::round5::SOLVER_ITERATIVE_DEFAULT,
        r5_solver_node_budget: crate::round5::NODE_BUDGET,
        // par.5b: Bestand = Sims der Partie auch in Runde 5.
        r5_net_sims: None,
        round_net_sims: None,
        node_kind_net_sims: None,
        pcr_cheap_node_kinds: false,
        tiling_value_select: false,
        tiling_policy: false,
        chip_policy_prior: false,
        tiling_search_sims: 0,
        round5_tiling_enumeration: false,
        tiling_leaf_enumeration: false,
        tiling_leaf_round5: false,
        tiling_leaf_ctx: None,
        floor_shaping_w: FLOOR_SHAPING_WEIGHT,
        // par.4 K6b: Bestand = kein Zufallsknoten am blinden Ziehen.
        stack_chance: false,
        leaf_value_round_scale: None,
        // PREREG_tree_reuse.md: Bestand = kein Halten des Baums.
        tree_reuse: false,
        // Default (an) als Konstante statt Env-Getter, gleiche Begruendung
        // wie bei den Stilmitteln unten; bei `tree_reuse: false` darueber
        // wirkungslos, die Konfiguration bleibt also "nichts ist an".
        tree_reuse_round5: TREE_REUSE_ROUND5_DEFAULT,
        heuristic_variant: crate::mcts::HeuristicVariant::Hv1,
        // Stilmittel (Schritt 1b) ebenfalls AUS. Bewusst LITERALE statt
        // der Env-Getter: dieser Helfer beschreibt eine Konfiguration, in
        // der nichts an ist, und darf nicht von der Umgebung abhaengen.
        sims: None,
        root_noise: None,
        action_temp: 0,
        tau_argmax_from_move: 0,
        deviate_prob: 0.0,
        deviate_candidates: 6,
        // Klasse W: Bestand (kein Zufallsknoten).
        dome_dice_side: None,
        dome_dice_last_round: None,
    }
}

// ── Langreihen-Initiierungs-Additiv (PREREG_long_row_payoff.md par.3/B1) ──

/// `long_rows_started` ist eine STUFENFUNKTION: ein Stein zaehlt genauso
/// wie eine fast volle Reihe. Genau das unterscheidet den Term vom
/// urspruenglich entworfenen Fortschritts-Term -- par.2a hat gemessen,
/// dass die Luecke im BEGINNEN sitzt, nicht im Fuellen.
#[test]
fn long_rows_started_is_a_step_function_not_a_ramp() {
    use crate::tile::TileColor;
    let mut p = crate::board::PlayerBoard::new(0, "P");
    assert_eq!(long_rows_started(&p), 0.0, "leeres Brett: keine begonnene lange Reihe");

    // EIN Stein in Musterreihe 5 (Index 4).
    p.pattern_lines[4].tiles.push(TileColor::Rot);
    assert_eq!(long_rows_started(&p), 1.0);

    // Dieselbe Reihe fast voll -> UNVERAENDERT 1.0 (kein Rampenanteil).
    for _ in 0..3 {
        p.pattern_lines[4].tiles.push(TileColor::Rot);
    }
    assert_eq!(
        long_rows_started(&p), 1.0,
        "Fuellstand darf den Term NICHT bewegen -- sonst waere es der              verworfene Fortschritts-Term"
    );

    // Zweite lange Reihe (Index 5) begonnen -> 2.0.
    p.pattern_lines[5].tiles.push(TileColor::Blau);
    assert_eq!(long_rows_started(&p), 2.0);

    // Kurze Reihen zaehlen NICHT mit.
    p.pattern_lines[0].tiles.push(TileColor::Gelb);
    p.pattern_lines[2].tiles.push(TileColor::Gelb);
    assert_eq!(long_rows_started(&p), 2.0, "nur Musterreihe 5/6 zaehlen");
}

/// Der Term ist NULLSUMMEN: `delta(ego=1) == -delta(ego=0)`. Darauf
/// stuetzt sich die Anwendungsstelle, die nur EIN `tanh` rechnet und das
/// Ergebnis negiert (IEEE754-Negation ist exakt).
#[test]
fn long_row_init_delta_is_zero_sum_between_egos() {
    use crate::tile::TileColor;
    let mut state = crate::game::Game::start(
        ["A".into(), "B".into()], 0, vec![0, 1, 2], &mut rand::rngs::StdRng::seed_from_u64(7),
    ).state;
    state.players[0].pattern_lines[4].tiles.push(TileColor::Rot);
    state.players[0].pattern_lines[5].tiles.push(TileColor::Rot);
    let d0 = long_row_init_delta(&state, 0);
    let d1 = long_row_init_delta(&state, 1);
    assert_eq!(d0, 2.0 / LONG_ROW_INIT_SHAPING_SCALE);
    assert_eq!(d1, -d0, "Nullsummen-Eigenschaft haelt");
}

/// Die Skala ist bewusst 10 und NICHT 50: der maximale Blattwert-Shift
/// soll dem Floor-Term entsprechen (PREREG_floor_shaping_scale.md par.2).
/// Bricht dieser Test, wurde die Konstante geaendert, ohne die
/// Begruendung nachzuziehen.
#[test]
fn long_row_init_scale_matches_floor_term_shift_magnitude() {
    let max_arg = 2.0 / LONG_ROW_INIT_SHAPING_SCALE;
    let shift = 0.3 * max_arg.tanh();
    let floor_max_shift = 0.3 * (10.0f64 / FLOOR_SHAPING_SCALE).tanh();
    assert!(
        (shift - floor_max_shift).abs() < 1e-9,
        "max. Shift {shift} soll dem Floor-Term {floor_max_shift} entsprechen"
    );
}

/// Abnahme (a): Default-Pfad -- `MOSAIC_IMPLICIT_MINIMAX_A` ungesetzt
/// ergibt `alpha=0.0`.
#[test]
fn search_config_from_env_defaults_to_zero_alpha() {
    let _guard = SEARCH_CONFIG_ENV_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    std::env::remove_var("MOSAIC_IMPLICIT_MINIMAX_A");
    let cfg = SearchConfig::from_env();
    assert_eq!(cfg.implicit_minimax_alpha, 0.0);
}

/// `from_env()` liest wirklich frisch (kein Cache) -- gesetzter Knopf
/// wirkt sofort, im selben Prozess.
#[test]
fn search_config_from_env_reads_set_value() {
    let _guard = SEARCH_CONFIG_ENV_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let name = "MOSAIC_IMPLICIT_MINIMAX_A";
    let prev = std::env::var(name).ok();
    std::env::set_var(name, "0.3");
    let cfg = SearchConfig::from_env();
    assert_eq!(cfg.implicit_minimax_alpha, 0.3);
    match prev {
        Some(v) => std::env::set_var(name, v),
        None => std::env::remove_var(name),
    }
}

/// Eine Spec, die eine NICHT MEHR SPIELBARE Variante verlangt, muss hart
/// scheitern. Das ist dieselbe Zusage wie vorher, nur unter neuer Lage:
/// bis zum 2026-08-26 hiess sie "die Spec muss ANKOMMEN" (Anlass: ein
/// Erzeugerlauf, dessen Aufruf `hv2` nicht mitnahm, worauf der Default
/// `hv1` still einsprang und ein falscher Befund entstand). Seit B4a gibt
/// es den zweiten Zweig nicht mehr -- ein stilles Durchwinken als `hv1`
/// waere GENAU derselbe Fehler, nur an einer neuen Stelle.
///
/// Das Artefakt selbst bleibt lauffaehig: es bringt sein eigenes Wheel
/// mit (`models/frozen_heuristics/hv2_generator/`).
#[test]
fn search_config_from_spec_file_rejects_hv2_variant() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_hv2_{}.json", std::process::id()));
    std::fs::write(&path, r#"{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv2"}"#).unwrap();
    let result = SearchConfig::from_spec_file(path.to_str().unwrap());
    assert!(result.is_err(), "eine hv2-Spec darf in diesem Build NICHT still als hv1 laufen");
    let msg = result.unwrap_err();
    assert!(msg.contains("nicht mehr spielbar"), "Fehlermeldung muss den Grund nennen: {msg}");
    assert!(msg.contains("mitgelieferten Wheel"), "Fehlermeldung muss den Ausweg nennen: {msg}");
    assert!(msg.contains("hv3"), "Fehlermeldung muss auf den heutigen Nachbau zeigen: {msg}");
    std::fs::remove_file(&path).ok();
}

/// Gegenprobe zur Abweisung oben: `hv3` -- das hv2-Rezept auf dem
/// HEUTIGEN Motor (`heuristic_v3.rs`/`plate_builder_v3.rs`, mit
/// Phantom-Abzug A2) -- wird angenommen UND landet als solche in der
/// Config. Ein stilles Durchwinken als `hv1` waere hier derselbe Fehler
/// wie 2026-08-26, nur mit umgekehrtem Vorzeichen.
#[test]
fn search_config_from_spec_file_accepts_hv3() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_hv3_{}.json", std::process::id()));
    std::fs::write(&path, r#"{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv3"}"#).unwrap();
    let result = SearchConfig::from_spec_file(path.to_str().unwrap());
    std::fs::remove_file(&path).ok();
    let cfg = result.expect("hv3 muss angenommen werden");
    assert_eq!(cfg.heuristic_variant, crate::mcts::HeuristicVariant::Hv3);
    assert!(cfg.heuristic_variant.is_hv3());
}

// ── Variante B des Rundenuebergangs (PREREG_round_transition_search_
// sampling.md par.9/par.10, Knopf MOSAIC_ROUND_TRANSITION_LEAF) ───────────

/// Spec-Minimalrumpf der Tests unten: genau die PFLICHTFELDER. Alles
/// Optionale fehlt absichtlich -- so prueft jeder Test mit, dass eine Spec
/// ohne das neue Feld weiter laedt.
const SPEC_MIN_FIELDS: &str = r#""implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv1""#;

/// Eine Spec OHNE `round_transition_leaf` laedt weiter und beschreibt den
/// Bestand (Default 0) -- die Zusage, an der die eingefrorenen Artefakte
/// haengen. Mit dem Feld kommt der Wert an; ein anderer Wert als 0/1 ist ein
/// harter Fehler (kein stilles Durchwinken, gleiche Disziplin wie bei
/// `envelope_hull_form`).
#[test]
fn search_config_spec_round_transition_leaf_is_optional_and_validated() {
    let dir = std::env::temp_dir();
    let write = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_rtleaf_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        path
    };
    let p_missing = write("missing", "");
    let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap())
        .expect("eine Spec ohne das Feld muss weiter laden");
    std::fs::remove_file(&p_missing).ok();
    assert_eq!(cfg.round_transition_leaf, ROUND_TRANSITION_LEAF_DEFAULT);
    assert_eq!(cfg.round_transition_leaf, 0, "der Default IST der Bestand");
    assert!(cfg.round_transition_leaf_ctx.is_none(), "der Kontext kommt nie aus der Spec");

    let p_on = write("on", r#", "round_transition_leaf": 1"#);
    let cfg_on = SearchConfig::from_spec_file(p_on.to_str().unwrap()).expect("1 ist gueltig");
    std::fs::remove_file(&p_on).ok();
    assert_eq!(cfg_on.round_transition_leaf, ROUND_TRANSITION_LEAF_ON);

    let p_bad = write("bad", r#", "round_transition_leaf": 2"#);
    let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap())
        .expect_err("2 muss hart abgewiesen werden");
    std::fs::remove_file(&p_bad).ok();
    assert!(msg.contains("round_transition_leaf"), "Fehlermeldung nennt das Feld: {msg}");
}

/// par.5e1 (`PREREG_asymmetric_selfplay.md`): eine Spec OHNE
/// `tau_tiebreak_q` laedt weiter und nimmt den Env-Default, im Testprozess
/// (ohne `MOSAIC_TAU_TIEBREAK_Q`) also den Bestand 0; 1 und 2 kommen an;
/// 3, 1.5 und Text sind harte Fehler.
#[test]
fn search_config_spec_tau_tiebreak_q_is_optional_and_validated() {
    let dir = std::env::temp_dir();
    let write = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_tautb_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        path
    };
    let p_missing = write("missing", "");
    let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap())
        .expect("eine Spec ohne das Feld muss weiter laden");
    std::fs::remove_file(&p_missing).ok();
    assert_eq!(cfg.tau_tiebreak_q, TAU_TIEBREAK_Q_DEFAULT);
    assert_eq!(cfg.tau_tiebreak_q, 0, "der Default IST der Bestand");
    for (tag, v) in [("one", TAU_TIEBREAK_Q_VISITS_THEN_Q), ("two", TAU_TIEBREAK_Q_SURVIVORS)] {
        let p = write(tag, &format!(r#", "tau_tiebreak_q": {v}"#));
        let c = SearchConfig::from_spec_file(p.to_str().unwrap()).expect("1 und 2 sind gueltig");
        std::fs::remove_file(&p).ok();
        assert_eq!(c.tau_tiebreak_q, v);
    }
    for (tag, extra) in [
        ("three", r#", "tau_tiebreak_q": 3"#),
        ("frac", r#", "tau_tiebreak_q": 1.5"#),
        ("text", r#", "tau_tiebreak_q": "x""#),
    ] {
        let p = write(tag, extra);
        let msg = SearchConfig::from_spec_file(p.to_str().unwrap()).expect_err("muss hart abgewiesen werden");
        std::fs::remove_file(&p).ok();
        assert!(msg.contains("tau_tiebreak_q"), "Fehlermeldung nennt das Feld: {msg}");
    }
}

/// Env-Text des Knopfs: 0/1/2 (auch mit Leerraum), leer = Default, alles
/// andere ungueltig (der Leser faellt dann mit Warnung auf 0 zurueck).
#[test]
fn tau_tiebreak_q_env_text_is_sanitized() {
    assert_eq!(sanitize_tau_tiebreak_q(""), Some(0));
    assert_eq!(sanitize_tau_tiebreak_q(" 0 "), Some(0));
    assert_eq!(sanitize_tau_tiebreak_q("1"), Some(1));
    assert_eq!(sanitize_tau_tiebreak_q("2"), Some(2));
    assert_eq!(sanitize_tau_tiebreak_q("3"), None);
    assert_eq!(sanitize_tau_tiebreak_q("-1"), None);
    assert_eq!(sanitize_tau_tiebreak_q("1.0"), None);
    assert_eq!(sanitize_tau_tiebreak_q("ja"), None);
}

/// Tor (c) des Knopf-Auftrags zu `net_tiling_tiebreak`
/// (`PREREG_round_transition_search_sampling.md` par.16.10/16.11): eine Spec
/// OHNE das Feld laedt weiter und beschreibt den BESTAND -- und der ist hier
/// die `1`, nicht die `0` (umgekehrte Polung gegenueber den Nachbarn, bis
/// 2026-09-17 war es die harte Konstante `NET_TILING_TIEBREAK_ENABLED =
/// true`). `0` kommt an, `2` und `"x"` sind harte Fehler.
#[test]
fn search_config_spec_net_tiling_tiebreak_is_optional_and_validated() {
    use crate::tiling_solver::{NET_TILING_TIEBREAK_DEFAULT, NET_TILING_TIEBREAK_OFF};
    let dir = std::env::temp_dir();
    let write = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_tiebreak_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        path
    };
    let p_missing = write("missing", "");
    let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap())
        .expect("eine Spec ohne das Feld muss weiter laden");
    std::fs::remove_file(&p_missing).ok();
    assert_eq!(cfg.net_tiling_tiebreak, NET_TILING_TIEBREAK_DEFAULT);
    assert_eq!(cfg.net_tiling_tiebreak, 1, "der Default IST der Bestand (Zweig AN)");

    let p_off = write("off", r#", "net_tiling_tiebreak": 0"#);
    let cfg_off = SearchConfig::from_spec_file(p_off.to_str().unwrap()).expect("0 ist gueltig");
    std::fs::remove_file(&p_off).ok();
    assert_eq!(cfg_off.net_tiling_tiebreak, NET_TILING_TIEBREAK_OFF);

    for (tag, extra) in [
        ("zwei", r#", "net_tiling_tiebreak": 2"#),
        ("text", r#", "net_tiling_tiebreak": "x""#),
    ] {
        let p_bad = write(tag, extra);
        let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap())
            .expect_err("ungueltiger Wert muss hart abgewiesen werden");
        std::fs::remove_file(&p_bad).ok();
        assert!(
            msg.contains("net_tiling_tiebreak"),
            "Fehlermeldung nennt das Feld ({tag}): {msg}"
        );
    }
}

/// par.4f Arm H2 (`PREREG_entity_search_generations.md`): `floor_shaping_w`
/// ist optional; fehlt es, gilt der Env-Wert (`floor_shaping_weight`, ohne
/// gesetzte Variable `FLOOR_SHAPING_WEIGHT`), bitgleich zu `from_env`.
/// `0` und `0.6` kommen an, negative Werte und Text sind harte Fehler.
#[test]
fn search_config_spec_floor_shaping_w_is_optional_and_validated() {
    assert_eq!(SearchConfig::from_env().floor_shaping_w.to_bits(), floor_shaping_weight().to_bits());
    let dir = std::env::temp_dir();
    let write = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_fsw_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        path
    };
    let p_missing = write("missing", "");
    let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap()).expect("ohne Feld laedt");
    std::fs::remove_file(&p_missing).ok();
    assert_eq!(cfg.floor_shaping_w.to_bits(), floor_shaping_weight().to_bits(), "ohne Feld Env-Wert");
    for (tag, extra, want) in [
        ("null", r#", "floor_shaping_w": 0"#, 0.0),
        ("hoch", r#", "floor_shaping_w": 0.6"#, 0.6),
    ] {
        let p = write(tag, extra);
        let c = SearchConfig::from_spec_file(p.to_str().unwrap()).expect("gueltiger Wert");
        std::fs::remove_file(&p).ok();
        assert_eq!(c.floor_shaping_w, want, "{tag}");
    }
    for (tag, extra) in [
        ("neg", r#", "floor_shaping_w": -0.1"#),
        ("text", r#", "floor_shaping_w": "x""#),
    ] {
        let p_bad = write(tag, extra);
        let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap())
            .expect_err("ungueltiger Wert muss hart abgewiesen werden");
        std::fs::remove_file(&p_bad).ok();
        assert!(msg.contains("floor_shaping_w"), "Fehlermeldung nennt das Feld ({tag}): {msg}");
    }
}

/// par.4i S0 (`PREREG_entity_search_generations.md`): `tiling_value_select`
/// ist optional, fehlt es, gilt der Bestand (`false`, wie `from_env` und
/// `default`); `1` kommt an, `2`, `0.5` und `"x"` sind harte Fehler.
#[test]
fn search_config_spec_tiling_value_select_is_optional_and_validated() {
    assert!(!SearchConfig::from_env().tiling_value_select, "kein Env-Knopf, Bestand aus");
    let dir = std::env::temp_dir();
    let write = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_tvs_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        path
    };
    let p_missing = write("missing", "");
    let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap()).expect("ohne Feld laedt");
    std::fs::remove_file(&p_missing).ok();
    assert!(!cfg.tiling_value_select, "ohne Feld Bestand");
    let p_on = write("on", r#", "tiling_value_select": 1"#);
    let cfg_on = SearchConfig::from_spec_file(p_on.to_str().unwrap()).expect("1 ist gueltig");
    std::fs::remove_file(&p_on).ok();
    assert!(cfg_on.tiling_value_select);
    let p_off = write("off", r#", "tiling_value_select": 0"#);
    let cfg_off = SearchConfig::from_spec_file(p_off.to_str().unwrap()).expect("0 ist gueltig");
    std::fs::remove_file(&p_off).ok();
    assert!(!cfg_off.tiling_value_select);
    for (tag, extra) in [
        ("zwei", r#", "tiling_value_select": 2"#),
        ("halb", r#", "tiling_value_select": 0.5"#),
        ("text", r#", "tiling_value_select": "x""#),
    ] {
        let p_bad = write(tag, extra);
        let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap()).expect_err("hart abweisen");
        std::fs::remove_file(&p_bad).ok();
        assert!(msg.contains("tiling_value_select"), "Fehlermeldung nennt das Feld ({tag}): {msg}");
    }
}

/// par.7c (`PREREG_entity_value_metric_validation.md`): `leaf_value_round_scale`
/// ist optional. Fehlt es oder sind alle fuenf Faktoren 1,0, steht `None` im
/// Feld und die Konfiguration ist GLEICH der ohne Feld (Bestand); echte
/// Faktoren kommen an; falsche Laenge, 0, negativ, zu gross, Text, keine
/// Liste und die Kombination mit `round_transition_leaf` 1 sind harte Fehler.
#[test]
fn search_config_spec_leaf_value_round_scale_is_optional_and_validated() {
    assert_eq!(SearchConfig::from_env().leaf_value_round_scale, None, "kein Env-Knopf, Bestand aus");
    assert_eq!(search_config_off().leaf_value_round_scale, None);
    let dir = std::env::temp_dir();
    let write = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_lvrs_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        path
    };
    let p_missing = write("missing", "");
    let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap()).expect("ohne Feld laedt");
    std::fs::remove_file(&p_missing).ok();
    assert_eq!(cfg.leaf_value_round_scale, None, "ohne Feld Bestand");
    let p_ones = write("ones", r#", "leaf_value_round_scale": [1, 1.0, 1, 1.0, 1]"#);
    let cfg_ones = SearchConfig::from_spec_file(p_ones.to_str().unwrap()).expect("lauter Einsen laden");
    std::fs::remove_file(&p_ones).ok();
    assert_eq!(cfg_ones, cfg, "lauter Einsen = Konfiguration ohne Feld");
    let p_set = write("set", r#", "leaf_value_round_scale": [0.625, 0.554, 0.629, 0.754, 0.921]"#);
    let cfg_set = SearchConfig::from_spec_file(p_set.to_str().unwrap()).expect("gueltige Faktoren");
    std::fs::remove_file(&p_set).ok();
    assert_eq!(cfg_set.leaf_value_round_scale, Some([0.625, 0.554, 0.629, 0.754, 0.921]));
    assert_eq!(SearchConfig { leaf_value_round_scale: None, ..cfg_set }, cfg, "sonst unveraendert");
    for (tag, extra) in [
        ("vier", r#", "leaf_value_round_scale": [1, 1, 1, 1]"#),
        ("sechs", r#", "leaf_value_round_scale": [1, 1, 1, 1, 1, 1]"#),
        ("null", r#", "leaf_value_round_scale": [1, 0, 1, 1, 1]"#),
        ("negativ", r#", "leaf_value_round_scale": [1, -0.5, 1, 1, 1]"#),
        ("gross", r#", "leaf_value_round_scale": [1, 4.5, 1, 1, 1]"#),
        ("text", r#", "leaf_value_round_scale": [1, "x", 1, 1, 1]"#),
        ("zahl", r#", "leaf_value_round_scale": 0.8"#),
        ("rtleaf", r#", "leaf_value_round_scale": [0.8, 1, 1, 1, 1], "round_transition_leaf": 1"#),
    ] {
        let p_bad = write(tag, extra);
        let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap()).expect_err("hart abweisen");
        std::fs::remove_file(&p_bad).ok();
        assert!(msg.contains("leaf_value_round_scale"), "Fehlermeldung nennt das Feld ({tag}): {msg}");
    }
    // Lauter Einsen plus Variante B ist KEIN Konflikt (Feld wirkt nicht).
    let p_ok = write("rtleaf_ones", r#", "leaf_value_round_scale": [1, 1, 1, 1, 1], "round_transition_leaf": 1"#);
    let cfg_ok = SearchConfig::from_spec_file(p_ok.to_str().unwrap()).expect("Einsen plus Variante B laden");
    std::fs::remove_file(&p_ok).ok();
    assert_eq!(cfg_ok.leaf_value_round_scale, None);
}

/// Kern der Blattwert-Skala: `None` gibt die Eingabe BITGLEICH zurueck
/// (auch Werte ausserhalb [0, 1] und NaN-freie Randwerte, also wirklich kein
/// Rechenschritt); Formel fuer s = 0,5 und s = 2,0 samt Klemmung; die Runde
/// waehlt den Faktor (ausserhalb 1..5 der Rand); innerhalb einer Runde bleibt
/// die Ordnung erhalten.
#[test]
fn scale_leaf_value_for_round_default_formula_round_choice_and_order() {
    // Default: bitgleich, fuer jede Runde.
    for v in [[0.0, 1.0], [0.123456789, 0.87654321], [0.5, 0.5], [1.5, -0.25], [f64::MIN_POSITIVE, 1.0 - f64::EPSILON]] {
        for r in 0..=7u32 {
            let out = scale_leaf_value_for_round(v, r, None);
            assert_eq!(out[0].to_bits(), v[0].to_bits());
            assert_eq!(out[1].to_bits(), v[1].to_bits());
        }
    }
    // Formel: s = 0,5 staucht um 0,5, s = 2,0 streckt und klemmt.
    let half = Some([0.5; 5]);
    assert_eq!(scale_leaf_value_for_round([0.9, 0.1], 1, half), [0.5 + 0.5 * (0.9 - 0.5), 0.5 + 0.5 * (0.1 - 0.5)]);
    assert_eq!(scale_leaf_value_for_round([0.5, 1.0], 3, half), [0.5, 0.75]);
    assert_eq!(scale_leaf_value_for_round([0.0, 0.5], 5, half), [0.25, 0.5]);
    let double = Some([2.0; 5]);
    assert_eq!(scale_leaf_value_for_round([0.6, 0.4], 2, double), [0.5 + 2.0 * (0.6 - 0.5), 0.5 + 2.0 * (0.4 - 0.5)]);
    assert_eq!(scale_leaf_value_for_round([0.9, 0.1], 2, double), [1.0, 0.0], "geklemmt");
    assert_eq!(scale_leaf_value_for_round([0.75, 0.25], 2, double), [1.0, 0.0], "genau am Rand");
    // Rundenwahl: jede Runde ihren Faktor, 0 und > 5 den Rand.
    let per_round = Some([0.5, 0.6, 0.7, 0.8, 0.9]);
    for (r, s) in [(1u32, 0.5), (2, 0.6), (3, 0.7), (4, 0.8), (5, 0.9), (0, 0.5), (6, 0.9), (99, 0.9)] {
        let out = scale_leaf_value_for_round([0.8, 0.3], r, per_round);
        assert_eq!(out, [0.5 + s * (0.8 - 0.5), 0.5 + s * (0.3 - 0.5)], "Runde {r}");
    }
    // Ordnung innerhalb einer Runde: streng monoton ohne Klemmung (s <= 1),
    // schwach monoton mit Klemmung (s > 1).
    let mut rng = StdRng::seed_from_u64(2026_12_07);
    for _ in 0..2000 {
        let a: f64 = rng.random();
        let b: f64 = rng.random();
        let r: u32 = rng.random_range(1..=5);
        let s_small: f64 = rng.random_range(0.05..=1.0);
        let s_big: f64 = rng.random_range(1.0..=4.0);
        let small = scale_leaf_value_for_round([a, b], r, Some([s_small; 5]));
        let big = scale_leaf_value_for_round([a, b], r, Some([s_big; 5]));
        if a < b {
            assert!(small[0] < small[1], "streng monoton: {a} {b} s {s_small}");
            assert!(big[0] <= big[1], "schwach monoton: {a} {b} s {s_big}");
        }
        for x in small.iter().chain(big.iter()) {
            assert!((0.0..=1.0).contains(x));
        }
    }
}

/// Wirkort am echten Netz: mit dem Feld ist der Blattwert des Knotens genau
/// `scale_leaf_value_for_round(Blattwert ohne Feld)`, wenn keine
/// Zustands-Korrektur dazwischenliegt (`floor_shaping_w` 0, sonst
/// `search_config_off`); der zweite Wurzelwert `win_p_leaf` und `raw_value`
/// bleiben unberuehrt; `None` und eine zweite Konstruktion ohne Feld sind
/// bitgleich. Braucht das Champion-Modell, darum `#[ignore]` wie die anderen
/// Netz-Tests.
#[test]
#[ignore]
fn leaf_value_round_scale_acts_on_node_leaf_value_on_real_net() {
    let off = SearchConfig { floor_shaping_w: 0.0, ..search_config_off() };
    let scale = [0.625, 0.554, 0.629, 0.754, 0.921];
    let on = SearchConfig { leaf_value_round_scale: Some(scale), ..off };
    let mut rng = StdRng::seed_from_u64(2026_12_07);
    let mut states = Vec::new();
    for t in 0..400u64 {
        if states.len() >= 12 {
            break;
        }
        if let Some(st) = random_drafting_state(t, (t % 25) as u32, &mut rng) {
            states.push(st);
        }
    }
    assert!(states.len() >= 8, "zu wenige Stellungen: {}", states.len());
    let path = crate::net::test_champion_model_path();
    let net = Net::load_auto(path.to_str().unwrap()).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    let mut moved = 0usize;
    for st in &states {
        let mover = st.current_player;
        let mut r1 = StdRng::seed_from_u64(7);
        let mut r2 = StdRng::seed_from_u64(7);
        let mut r3 = StdRng::seed_from_u64(7);
        let base = make_node(&net, None, st.clone(), None, None, None, 0.0, 1 - mover, &mut r1, &off);
        let again = make_node(&net, None, st.clone(), None, None, None, 0.0, 1 - mover, &mut r2, &off);
        let scaled = make_node(&net, None, st.clone(), None, None, None, 0.0, 1 - mover, &mut r3, &on);
        for p in 0..2 {
            assert_eq!(base.leaf_value[p].to_bits(), again.leaf_value[p].to_bits(), "Bestand deterministisch");
            assert_eq!(base.win_p_leaf[p].to_bits(), scaled.win_p_leaf[p].to_bits(), "win_p_leaf unberuehrt");
        }
        assert_eq!(base.raw_value, scaled.raw_value, "raw_value unberuehrt");
        let expected = scale_leaf_value_for_round(base.leaf_value, st.round_number, Some(scale));
        assert_eq!(scaled.leaf_value, expected, "Runde {}", st.round_number);
        assert_eq!(scaled.own_leaf_value, expected, "Zweitakkumulator sieht denselben Wert");
        if scaled.leaf_value != base.leaf_value {
            moved += 1;
        }
    }
    assert!(moved >= states.len() / 2, "die Skala muss den Blattwert sichtbar bewegen: {moved}");
}

/// par.4i-b S1 (`PREREG_entity_net_tiling.md`): `tiling_policy` ist
/// optional, fehlt es, gilt der Bestand (`false`); `1` kommt an, `2`,
/// `0.5` und `"x"` sind harte Fehler. Unabhaengig von `tiling_value_select`.
#[test]
fn search_config_spec_tiling_policy_is_optional_and_validated() {
    assert!(!SearchConfig::from_env().tiling_policy, "kein Env-Knopf, Bestand aus");
    let dir = std::env::temp_dir();
    let write = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_tpol_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        path
    };
    let p_missing = write("missing", "");
    let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap()).expect("ohne Feld laedt");
    std::fs::remove_file(&p_missing).ok();
    assert!(!cfg.tiling_policy, "ohne Feld Bestand");
    let p_on = write("on", r#", "tiling_policy": 1"#);
    let cfg_on = SearchConfig::from_spec_file(p_on.to_str().unwrap()).expect("1 ist gueltig");
    std::fs::remove_file(&p_on).ok();
    assert!(cfg_on.tiling_policy);
    assert!(!cfg_on.tiling_value_select, "S1-Feld setzt S0 nicht mit");
    // Bis auf das Feld identisch zur Spec ohne Feld.
    assert_eq!(SearchConfig { tiling_policy: false, ..cfg_on }, cfg, "sonst unveraendert");
    let p_off = write("off", r#", "tiling_policy": 0"#);
    let cfg_off = SearchConfig::from_spec_file(p_off.to_str().unwrap()).expect("0 ist gueltig");
    std::fs::remove_file(&p_off).ok();
    assert!(!cfg_off.tiling_policy);
    for (tag, extra) in [
        ("zwei", r#", "tiling_policy": 2"#),
        ("halb", r#", "tiling_policy": 0.5"#),
        ("text", r#", "tiling_policy": "x""#),
    ] {
        let p_bad = write(tag, extra);
        let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap()).expect_err("hart abweisen");
        std::fs::remove_file(&p_bad).ok();
        assert!(msg.contains("tiling_policy"), "Fehlermeldung nennt das Feld ({tag}): {msg}");
    }
}

/// par.4i-h-7 S3: `chip_policy_prior` ist optional, fehlt es, gilt der Bestand;
/// `1` kommt an, `2`, `0.5` und `"x"` sind harte Fehler; sonst nichts anders.
#[test]
fn search_config_spec_chip_policy_prior_is_optional_and_validated() {
    assert!(!SearchConfig::from_env().chip_policy_prior, "kein Env-Knopf, Bestand aus");
    let dir = std::env::temp_dir();
    let write = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_cpp_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        path
    };
    let p_missing = write("missing", "");
    let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap()).expect("ohne Feld laedt");
    std::fs::remove_file(&p_missing).ok();
    assert!(!cfg.chip_policy_prior, "ohne Feld Bestand");
    let p_on = write("on", r#", "chip_policy_prior": 1"#);
    let cfg_on = SearchConfig::from_spec_file(p_on.to_str().unwrap()).expect("1 ist gueltig");
    std::fs::remove_file(&p_on).ok();
    assert!(cfg_on.chip_policy_prior);
    assert!(!cfg_on.tiling_policy, "S3-Feld setzt S1 nicht mit");
    assert_eq!(SearchConfig { chip_policy_prior: false, ..cfg_on }, cfg, "sonst unveraendert");
    for (tag, extra) in [
        ("zwei", r#", "chip_policy_prior": 2"#),
        ("halb", r#", "chip_policy_prior": 0.5"#),
        ("text", r#", "chip_policy_prior": "x""#),
    ] {
        let p_bad = write(tag, extra);
        let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap()).expect_err("hart abweisen");
        std::fs::remove_file(&p_bad).ok();
        assert!(msg.contains("chip_policy_prior"), "Fehlermeldung nennt das Feld ({tag}): {msg}");
    }
}

/// par.4i-c SR5 (`PREREG_entity_net_tiling.md`): `round5_tiling_enumeration`
/// ist optional, fehlt es, gilt der Bestand (`false`); `1` kommt an, `2`,
/// `0.5` und `"x"` sind harte Fehler. Unabhaengig von `tiling_value_select`.
#[test]
fn search_config_spec_round5_tiling_enumeration_is_optional_and_validated() {
    assert!(!SearchConfig::from_env().round5_tiling_enumeration, "kein Env-Knopf, Bestand aus");
    let dir = std::env::temp_dir();
    let write = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_sr5_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        path
    };
    let p_missing = write("missing", "");
    let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap()).expect("ohne Feld laedt");
    std::fs::remove_file(&p_missing).ok();
    assert!(!cfg.round5_tiling_enumeration, "ohne Feld Bestand");
    let p_on = write("on", r#", "round5_tiling_enumeration": 1"#);
    let cfg_on = SearchConfig::from_spec_file(p_on.to_str().unwrap()).expect("1 ist gueltig");
    std::fs::remove_file(&p_on).ok();
    assert!(cfg_on.round5_tiling_enumeration);
    assert!(!cfg_on.tiling_value_select, "SR5-Feld setzt S0 nicht mit");
    assert_eq!(SearchConfig { round5_tiling_enumeration: false, ..cfg_on }, cfg, "sonst unveraendert");
    let p_off = write("off", r#", "round5_tiling_enumeration": 0"#);
    let cfg_off = SearchConfig::from_spec_file(p_off.to_str().unwrap()).expect("0 ist gueltig");
    std::fs::remove_file(&p_off).ok();
    assert!(!cfg_off.round5_tiling_enumeration);
    for (tag, extra) in [
        ("zwei", r#", "round5_tiling_enumeration": 2"#),
        ("halb", r#", "round5_tiling_enumeration": 0.5"#),
        ("text", r#", "round5_tiling_enumeration": "x""#),
    ] {
        let p_bad = write(tag, extra);
        let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap()).expect_err("hart abweisen");
        std::fs::remove_file(&p_bad).ok();
        assert!(msg.contains("round5_tiling_enumeration"), "Fehlermeldung nennt das Feld ({tag}): {msg}");
    }
}

/// par.4i-d ST: `tiling_leaf_enumeration` ist ein optionales Spec-Feld
/// (0 oder 1 als Zahl), Default aus, ohne Env-Knopf; `0.5` und `"x"` sind harte
/// Fehler. Unabhaengig von S0 und SR5; der Kontext kommt nie aus der Spec.
#[test]
fn search_config_spec_tiling_leaf_enumeration_is_optional_and_validated() {
    assert!(!SearchConfig::from_env().tiling_leaf_enumeration, "kein Env-Knopf, Bestand aus");
    let dir = std::env::temp_dir();
    let write = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_st_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        path
    };
    let p_missing = write("missing", "");
    let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap()).expect("ohne Feld laedt");
    std::fs::remove_file(&p_missing).ok();
    assert!(!cfg.tiling_leaf_enumeration, "ohne Feld Bestand");
    assert!(cfg.tiling_leaf_ctx.is_none());
    let p_on = write("on", r#", "tiling_leaf_enumeration": 1"#);
    let cfg_on = SearchConfig::from_spec_file(p_on.to_str().unwrap()).expect("1 ist gueltig");
    std::fs::remove_file(&p_on).ok();
    assert!(cfg_on.tiling_leaf_enumeration);
    assert!(cfg_on.tiling_leaf_ctx.is_none(), "der Kontext kommt nie aus der Spec");
    assert!(!cfg_on.tiling_value_select && !cfg_on.round5_tiling_enumeration, "ST setzt S0/SR5 nicht mit");
    assert_eq!(SearchConfig { tiling_leaf_enumeration: false, ..cfg_on }, cfg, "sonst unveraendert");
    let p_off = write("off", r#", "tiling_leaf_enumeration": 0"#);
    let cfg_off = SearchConfig::from_spec_file(p_off.to_str().unwrap()).expect("0 ist gueltig");
    std::fs::remove_file(&p_off).ok();
    assert!(!cfg_off.tiling_leaf_enumeration);
    for (tag, extra) in [
        ("zwei", r#", "tiling_leaf_enumeration": 2"#),
        ("halb", r#", "tiling_leaf_enumeration": 0.5"#),
        ("text", r#", "tiling_leaf_enumeration": "x""#),
    ] {
        let p_bad = write(tag, extra);
        let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap()).expect_err("hart abweisen");
        std::fs::remove_file(&p_bad).ok();
        assert!(msg.contains("tiling_leaf_enumeration"), "Fehlermeldung nennt das Feld ({tag}): {msg}");
    }
}

/// Ein Runde-1-Blatt (Phase Tiling) mit mindestens zwei Abschluessen des
/// Besitzers `owner`; sucht ueber Seeds, bricht hart ab, wenn keins existiert.
fn tiling_leaf_with_choices(owner: usize) -> GameState {
    for seed in 11..80u64 {
        let leaf = crate::round_transition::drive_to_first_round_end(seed);
        if leaf.phase != Phase::Tiling {
            continue;
        }
        let mut base = leaf.clone();
        base.current_player = owner;
        if crate::tiling_enumeration::enumerate_tiling_completions(&base, owner).completions.len() >= 2 {
            return leaf;
        }
    }
    panic!("kein Tiling-Blatt mit mindestens zwei Abschluessen gefunden");
}

/// ST aus: Knoten und Zaehler bitgleich zum Bestand, auch wenn ein Kontext
/// gesetzt ist; und ST an ohne Kontext (die Suchtreiber setzen ihn) ist
/// ebenfalls der Bestand, ohne Zaehler. Der Setzer ist eine Identitaet.
#[test]
fn tiling_leaf_off_or_without_context_is_bit_identical() {
    let net = load_test_net();
    let leaf = tiling_leaf_with_choices(0);
    let off = search_config_off();
    let same = with_tiling_leaf_context(&off, 1, 1);
    assert_eq!(same, off, "bei Knopf aus ist der Kontext-Setzer eine Identitaet");
    let _ = take_tiling_leaf_diag();
    let mut r1 = StdRng::seed_from_u64(9);
    let plain = make_node(&net, None, leaf.clone(), None, None, None, 0.0, 0, &mut r1, &off);
    let ctx_only = SearchConfig { tiling_leaf_ctx: Some(TilingLeafCtx { owner: 0 }), ..off };
    let mut r2 = StdRng::seed_from_u64(9);
    let a = make_node(&net, None, leaf.clone(), None, None, None, 0.0, 0, &mut r2, &ctx_only);
    let on_no_ctx = SearchConfig { tiling_leaf_enumeration: true, ..off };
    let mut r3 = StdRng::seed_from_u64(9);
    let b = make_node(&net, None, leaf.clone(), None, None, None, 0.0, 0, &mut r3, &on_no_ctx);
    assert_eq!(plain.leaf_value, a.leaf_value, "Kontext ohne Knopf aendert nichts");
    assert_eq!(plain.leaf_value, b.leaf_value, "Knopf ohne Kontext aendert nichts");
    assert_eq!(take_tiling_leaf_diag(), [TilingLeafDiag::default(); 2], "nicht einmal gezaehlt");
}

/// ST an: der Grenzknoten nimmt das MAXIMUM der Baumbewertung ueber die
/// Abschluesse des Besitzers (jeder Abschluss als Blatt bewertet), und der
/// Gegenwert ist der desselben Abschlusses. Beide Besitzer. Zaehler stimmen.
#[test]
fn tiling_leaf_takes_the_maximum_over_the_own_completions() {
    let net = load_test_net();
    let off = search_config_off();
    for owner in [0usize, 1] {
        let leaf = tiling_leaf_with_choices(owner);
        let mut base = leaf.clone();
        base.current_player = owner;
        let en = crate::tiling_enumeration::enumerate_tiling_completions(&base, owner);
        assert!(!en.budget_exhausted && !en.cap_hit);
        // Erwartung: jeder Abschluss als EINZELNER Blattknoten, Maximum je Besitzer.
        let mut rng = StdRng::seed_from_u64(3);
        let vals: Vec<[f64; 2]> = en
            .completions
            .iter()
            .map(|c| {
                make_node(&net, None, c.final_state.clone(), None, None, None, 0.0, 0, &mut rng, &off).leaf_value
            })
            .collect();
        let (best_i, _) = vals
            .iter()
            .enumerate()
            .fold((0usize, f64::MIN), |(bi, bv), (i, v)| if v[owner] > bv { (i, v[owner]) } else { (bi, bv) });
        let cfg = SearchConfig { tiling_leaf_enumeration: true, tiling_leaf_ctx: Some(TilingLeafCtx { owner }), ..off };
        let _ = take_tiling_leaf_diag();
        let node = make_node(&net, None, leaf.clone(), None, None, None, 0.0, 0, &mut rng, &cfg);
        let plain = make_node(&net, None, leaf.clone(), None, None, None, 0.0, 0, &mut rng, &off);
        for p in 0..2 {
            // Batch gegen Einzelaufruf: Paritaet bis auf Rundung (net.rs eval_batch_matches_n_single_evals).
            assert!(
                (node.leaf_value[p] - vals[best_i][p]).abs() < 1e-4,
                "owner {owner} Spieler {p}: {} gegen {}", node.leaf_value[p], vals[best_i][p]
            );
        }
        for v in &vals {
            assert!(node.leaf_value[owner] + 1e-4 >= v[owner], "Maximum ueber alle Abschluesse");
        }
        assert_eq!(node.im_value, node.leaf_value, "im_value startet wie leaf_value");
        assert_eq!(node.state.current_player, plain.state.current_player, "Knotenzustand bleibt der Bestand");
        assert!(node.terminal);
        let d = take_tiling_leaf_diag();
        assert!(!d[owner].configured, "configured setzt nur der Suchtreiber");
        let r = d[owner].rounds[0];
        assert_eq!(r.nodes, 1);
        assert_eq!(r.completions, en.completions.len() as u64);
        assert_eq!((r.fallback_empty, r.fallback_budget, r.fallback_eval), (0, 0, 0));
        assert_eq!(d[1 - owner], TilingLeafDiag::default(), "der andere Besitzer bleibt leer");
    }
}

/// Runde 5 bleibt Bestand (S0-Semantik Runde 1-4, SR5 hat Runde 5), ebenso
/// ein Knoten im Drafting: kein Eingriff, keine Zaehlung.
#[test]
fn tiling_leaf_leaves_round_five_and_drafting_nodes_alone() {
    let net = load_test_net();
    let off = search_config_off();
    let cfg = SearchConfig { tiling_leaf_enumeration: true, tiling_leaf_ctx: Some(TilingLeafCtx { owner: 0 }), ..off };
    let mut leaf = tiling_leaf_with_choices(0);
    leaf.round_number = 5;
    let _ = take_tiling_leaf_diag();
    let mut r1 = StdRng::seed_from_u64(5);
    let a = make_node(&net, None, leaf.clone(), None, None, None, 0.0, 0, &mut r1, &off);
    let mut r2 = StdRng::seed_from_u64(5);
    let b = make_node(&net, None, leaf, None, None, None, 0.0, 0, &mut r2, &cfg);
    assert_eq!(a.leaf_value, b.leaf_value, "Runde 5: Bestand");
    let mut rng = StdRng::seed_from_u64(6);
    let st = (0..20u64).find_map(|t| random_drafting_state(t, 4, &mut rng)).expect("Drafting-Stellung");
    let mut r3 = StdRng::seed_from_u64(5);
    let c = make_node(&net, None, st.clone(), None, None, None, 0.0, 0, &mut r3, &off);
    let mut r4 = StdRng::seed_from_u64(5);
    let d = make_node(&net, None, st, None, None, None, 0.0, 0, &mut r4, &cfg);
    assert_eq!(c.leaf_value, d.leaf_value, "Drafting-Knoten: Bestand");
    assert_eq!(take_tiling_leaf_diag(), [TilingLeafDiag::default(); 2], "nichts gezaehlt");
}

/// H2: `tiling_leaf_round5` ist ein optionales Spec-Feld (0 oder 1 als Zahl),
/// Default aus, und 1 ist nur zusammen mit `tiling_leaf_enumeration` 1 gueltig.
#[test]
fn search_config_spec_tiling_leaf_round5_is_optional_and_needs_st() {
    assert!(!SearchConfig::from_env().tiling_leaf_round5, "kein Env-Knopf, Bestand aus");
    let dir = std::env::temp_dir();
    let write = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_h2_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        path
    };
    let load = |tag: &str, extra: &str| {
        let p = write(tag, extra);
        let r = SearchConfig::from_spec_file(p.to_str().unwrap());
        std::fs::remove_file(&p).ok();
        r
    };
    let base = load("missing", "").expect("ohne Feld laedt");
    assert!(!base.tiling_leaf_round5);
    let st_only = load("st", r#", "tiling_leaf_enumeration": 1"#).expect("ST allein");
    assert!(!st_only.tiling_leaf_round5, "ST setzt H2 nicht mit");
    let both = load("both", r#", "tiling_leaf_enumeration": 1, "tiling_leaf_round5": 1"#).expect("beide");
    assert!(both.tiling_leaf_enumeration && both.tiling_leaf_round5);
    assert_eq!(SearchConfig { tiling_leaf_round5: false, ..both }, st_only, "sonst unveraendert");
    assert!(!load("zero", r#", "tiling_leaf_round5": 0"#).expect("0 ohne ST ist gueltig").tiling_leaf_round5);
    let msg = load("alone", r#", "tiling_leaf_round5": 1"#).expect_err("1 ohne ST abweisen");
    assert!(msg.contains("tiling_leaf_round5") && msg.contains("tiling_leaf_enumeration"), "{msg}");
    for (tag, extra) in [
        ("zwei", r#", "tiling_leaf_enumeration": 1, "tiling_leaf_round5": 2"#),
        ("halb", r#", "tiling_leaf_enumeration": 1, "tiling_leaf_round5": 0.5"#),
        ("text", r#", "tiling_leaf_enumeration": 1, "tiling_leaf_round5": "x""#),
    ] {
        let msg = load(tag, extra).expect_err("hart abweisen");
        assert!(msg.contains("tiling_leaf_round5"), "Fehlermeldung nennt das Feld ({tag}): {msg}");
    }
}

/// H2: ein Runde-5-Grenzknoten mit mindestens zwei Abschluessen des Besitzers.
fn round5_tiling_leaf_with_choices(owner: usize) -> GameState {
    let mut leaf = tiling_leaf_with_choices(owner);
    leaf.round_number = 5;
    let mut base = leaf.clone();
    base.current_player = owner;
    let (en, _) = crate::self_play::enumerate_round5_adaptive(&base, owner);
    assert!(!en.completions.is_empty(), "Testzustand braucht Abschluesse");
    leaf
}

/// H2 aus: ein Runde-5-Tiling-Blatt bleibt der Bestand, auch mit ST an und
/// Kontext; Zaehler Runde 5 bleiben leer.
#[test]
fn tiling_leaf_round5_off_leaves_round_five_alone() {
    let net = load_test_net();
    let off = search_config_off();
    let cfg = SearchConfig { tiling_leaf_enumeration: true, tiling_leaf_ctx: Some(TilingLeafCtx { owner: 0 }), ..off };
    let leaf = round5_tiling_leaf_with_choices(0);
    let _ = take_tiling_leaf_diag();
    let mut r1 = StdRng::seed_from_u64(5);
    let a = make_node(&net, None, leaf.clone(), None, None, None, 0.0, 0, &mut r1, &off);
    let mut r2 = StdRng::seed_from_u64(5);
    let b = make_node(&net, None, leaf, None, None, None, 0.0, 0, &mut r2, &cfg);
    assert_eq!(a.leaf_value, b.leaf_value);
    assert_eq!(a.raw_value, b.raw_value);
    assert_eq!(take_tiling_leaf_diag(), [TilingLeafDiag::default(); 2], "nichts gezaehlt");
}

/// H2 an: der Runde-5-Knoten nimmt die Werte des Abschlusses mit dem hoechsten
/// eigenen Endstand (SR5-Wahl), einzeln bewertet wie ein Blatt. Beide Besitzer.
#[test]
fn tiling_leaf_round5_takes_the_best_final_score_completion() {
    let net = load_test_net();
    let off = search_config_off();
    for owner in [0usize, 1] {
        let leaf = round5_tiling_leaf_with_choices(owner);
        let mut base = leaf.clone();
        base.current_player = owner;
        let (en, _) = crate::self_play::enumerate_round5_adaptive(&base, owner);
        let (best_i, _) = crate::tiling_enumeration::select_completion_by_final_score(&en.completions, owner).unwrap();
        let mut rng = StdRng::seed_from_u64(3);
        let expect =
            make_node(&net, None, en.completions[best_i].final_state.clone(), None, None, None, 0.0, 0, &mut rng, &off);
        let cfg = SearchConfig {
            tiling_leaf_enumeration: true,
            tiling_leaf_round5: true,
            tiling_leaf_ctx: Some(TilingLeafCtx { owner }),
            ..off
        };
        let _ = take_tiling_leaf_diag();
        let node = make_node(&net, None, leaf.clone(), None, None, None, 0.0, 0, &mut rng, &cfg);
        for p in 0..2 {
            assert!(
                (node.leaf_value[p] - expect.leaf_value[p]).abs() < 1e-4,
                "owner {owner} Spieler {p}: {} gegen {}", node.leaf_value[p], expect.leaf_value[p]
            );
        }
        assert_eq!(node.im_value, node.leaf_value);
        assert!(node.terminal);
        let d = take_tiling_leaf_diag();
        let r = d[owner].round5;
        assert_eq!((r.nodes, r.completions), (1, 1), "ein Knoten, eine bewertete Zeile");
        assert_eq!((r.fallback_empty, r.fallback_budget, r.fallback_eval), (0, 0, 0));
        assert_eq!(d[owner].rounds, [TilingLeafRound::default(); 4], "R1-R4 unberuehrt");
        assert_eq!(d[1 - owner], TilingLeafDiag::default());
    }
}

/// Drei Zuege vor dem Ende des Draftings (zufaelliges Spiel), damit eine
/// kleine Suche die Tiling-Grenze erreicht.
fn late_drafting_state(seed_tag: u64) -> GameState {
    let mut rng = StdRng::seed_from_u64(seed_tag);
    let ids = crate::scoring::sample_valid_scoring_ids(3, &mut rng);
    let mut game = Game::start([format!("A{seed_tag}"), format!("B{seed_tag}")], (seed_tag % 2) as usize, ids, &mut rng);
    for p in game.state.players.iter_mut() {
        p.start_tile_pending = false;
    }
    let mut history: Vec<GameState> = Vec::new();
    while game.state.phase == Phase::Drafting {
        history.push(game.state.clone());
        let actions = drafting_actions(&game.state);
        let a = actions.choose(&mut rng).unwrap().clone();
        let _ = game.apply_drafting(&a);
    }
    history[history.len() - 3].clone()
}

/// Suche mit ST: erreicht die Tiling-Grenze (Ankuenfte, Grenzknoten, Abschluesse
/// gezaehlt), der Suchtreiber setzt `configured`, die Logzeile folgt dem
/// festen Format; ohne Knopf bleiben Zaehler und Zeile leer.
#[test]
fn tiling_leaf_search_counts_arrivals_and_formats_the_line() {
    let net = load_test_net();
    let off = search_config_off();
    let on = SearchConfig { tiling_leaf_enumeration: true, ..off };
    let state = late_drafting_state(31);
    let _ = take_tiling_leaf_diag();
    let mut r_off = StdRng::seed_from_u64(1);
    let _ = net_search_drafting_action(&net, &state, 48, 1.5, false, &mut r_off, &off);
    assert_eq!(take_tiling_leaf_diag(), [TilingLeafDiag::default(); 2], "Knopf aus: nichts gezaehlt");
    assert_eq!(format_tiling_leaf_line(&[TilingLeafDiag::default(); 2]), None);

    let mut r_on = StdRng::seed_from_u64(1);
    let _ = net_search_drafting_action(&net, &state, 48, 1.5, false, &mut r_on, &on);
    let d = take_tiling_leaf_diag();
    let me = state.current_player;
    assert!(d[me].configured && !d[1 - me].configured);
    let round_idx = (state.round_number - 1) as usize;
    let r = d[me].rounds[round_idx];
    assert_eq!(r.searches, 1);
    assert!(r.sims > 0, "Sims gezaehlt");
    assert!(r.arrivals > 0, "die Suche muss die Tiling-Grenze erreichen");
    assert!(r.nodes > 0 && r.completions >= r.nodes, "mindestens ein Abschluss je Grenzknoten");
    assert!(r.arrivals <= r.sims);
    let line = format_tiling_leaf_line(&d).expect("Zeile bei ST an");
    assert!(line.starts_with("[tiling_st] "), "{line}");
    assert!(line.contains(&format!("p{} st=0", 1 - me)), "{line}");
    assert!(line.contains(&format!("p{me} st=1 r1:")), "{line}");
}

/// Format der Logzeile fest, damit der Leser der Kostensonde nicht driftet.
#[test]
fn tiling_leaf_line_format() {
    let mut d = [TilingLeafDiag::default(); 2];
    d[1].configured = true;
    d[1].rounds[0] = TilingLeafRound {
        searches: 3, sims: 120, arrivals: 17, nodes: 9, completions: 41, fallback_empty: 1,
        fallback_budget: 2, fallback_eval: 0, argmax_differs: 4, enum_us: 5_500, eval_us: 12_999,
        truncated: 0, escalations: 0,
    };
    assert_eq!(
        format_tiling_leaf_line(&d).unwrap(),
        "[tiling_st] p0 st=0 | p1 st=1 r1:3,120,17,9,41,1,2,0,4,5,12 r2:0,0,0,0,0,0,0,0,0,0,0 \
         r3:0,0,0,0,0,0,0,0,0,0,0 r4:0,0,0,0,0,0,0,0,0,0,0"
    );
}

// ── E1 Einpass-Konsum (PREREG_evaluator_pretests.md par.5a) und
// Runde-5-Schalter je Seite (PREREG_r5_net_vs_solver.md par.2) ──────────

/// Die Bestandswerte beider Knoepfe: E1 aus (zwei Paesse, wie die
/// abgeloeste Konstante), Runde-5-Loeser an. `search_config_off` traegt
/// genau diese Werte -- sonst waeren alle Paritaetstests, die ihn benutzen,
/// still auf einen anderen Pfad gewandert.
#[test]
fn single_pass_and_r5_defaults_are_the_stock_behaviour() {
    assert!(!SINGLE_PASS_OTHER_VAL_DEFAULT);
    assert_eq!(MIRROR_OTHER_VAL, SINGLE_PASS_OTHER_VAL_DEFAULT, "Alias darf nicht driften");
    assert!(crate::round5::NET_SOLVER_DEFAULT);
    let off = search_config_off();
    assert!(!off.single_pass_other_val);
    assert!(off.r5_net_solver);
}

/// Beide Spec-Felder sind OPTIONAL. Fehlen sie, gilt der Env-Default (hier:
/// die Getter, die auch `from_env` liest); 0 und 1 kommen an; 2, Text und
/// JSON-Bool sind harte Fehler (JSON-Bool, weil `spec_env.py` daraus
/// "True"/"False" machen wuerde, siehe Kommentar in `from_spec_file`).
#[test]
fn search_config_spec_single_pass_and_r5_fields_are_optional_and_validated() {
    let dir = std::env::temp_dir();
    let write = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_e1r5_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        path
    };
    let p_missing = write("missing", "");
    let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap())
        .expect("eine Spec ohne die Felder muss weiter laden");
    std::fs::remove_file(&p_missing).ok();
    assert_eq!(cfg.single_pass_other_val, single_pass_other_val_env());
    assert_eq!(cfg.r5_net_solver, crate::round5::net_solver_enabled());

    let p_set = write("set", r#", "single_pass_other_val": 1, "r5_net_solver": 0"#);
    let cfg_set = SearchConfig::from_spec_file(p_set.to_str().unwrap()).expect("1 und 0 sind gueltig");
    std::fs::remove_file(&p_set).ok();
    assert!(cfg_set.single_pass_other_val);
    assert!(!cfg_set.r5_net_solver);

    let p_rev = write("rev", r#", "single_pass_other_val": 0, "r5_net_solver": 1"#);
    let cfg_rev = SearchConfig::from_spec_file(p_rev.to_str().unwrap()).expect("0 und 1 sind gueltig");
    std::fs::remove_file(&p_rev).ok();
    assert!(!cfg_rev.single_pass_other_val);
    assert!(cfg_rev.r5_net_solver);

    for field in ["single_pass_other_val", "r5_net_solver"] {
        for (tag, value) in [("zwei", "2"), ("text", r#""x""#), ("bool", "true")] {
            let p_bad = write(&format!("{field}_{tag}"), &format!(r#", "{field}": {value}"#));
            let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap())
                .expect_err("ungueltiger Wert muss hart abgewiesen werden");
            std::fs::remove_file(&p_bad).ok();
            assert!(msg.contains(field), "Fehlermeldung nennt das Feld ({field}/{tag}): {msg}");
        }
    }
}

/// `PREREG_r5_net_vs_solver.md` par.5a: Bauform und Budget des
/// Runde-5-Loesers je Seite. Beide OPTIONAL; fehlen sie, gelten die
/// Env-Defaults (also bei ungesetzter Umgebung der Bestand: aus, 200).
/// Gesetzt kommen sie an; ungueltige Werte sind harte Fehler.
#[test]
fn search_config_spec_r5_solver_fields_are_optional_and_validated() {
    assert!(!search_config_off().r5_solver_iterative);
    assert_eq!(search_config_off().r5_solver_node_budget, crate::round5::NODE_BUDGET);
    let dir = std::env::temp_dir();
    let write = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_r5it_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        path
    };
    let p_missing = write("missing", "");
    let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap())
        .expect("eine Spec ohne die Felder muss weiter laden");
    std::fs::remove_file(&p_missing).ok();
    assert_eq!(cfg.r5_solver_iterative, crate::round5::solver_iterative_env());
    assert_eq!(cfg.r5_solver_node_budget, crate::round5::node_budget());

    let p_set = write("set", r#", "r5_solver_iterative": 1, "r5_solver_node_budget": 2000"#);
    let cfg_set = SearchConfig::from_spec_file(p_set.to_str().unwrap()).expect("gueltige Werte");
    std::fs::remove_file(&p_set).ok();
    assert!(cfg_set.r5_solver_iterative);
    assert_eq!(cfg_set.r5_solver_node_budget, 2000);

    let bad = [
        ("r5_solver_iterative", "2"),
        ("r5_solver_iterative", "true"),
        ("r5_solver_node_budget", "0"),
        ("r5_solver_node_budget", "1.5"),
        ("r5_solver_node_budget", r#""2000""#),
    ];
    for (k, (field, value)) in bad.iter().enumerate() {
        let p_bad = write(&format!("bad{k}"), &format!(r#", "{field}": {value}"#));
        let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap())
            .expect_err("ungueltiger Wert muss hart abgewiesen werden");
        std::fs::remove_file(&p_bad).ok();
        assert!(msg.contains(field), "Fehlermeldung nennt das Feld ({field}={value}): {msg}");
    }
}

#[test]
fn single_pass_split_warns_only_on_mismatch() {
    // Code-Review 2026-10-02 Befund 22c.
    assert!(single_pass_split_warning(true, true).is_none());
    assert!(single_pass_split_warning(false, false).is_none());
    assert!(single_pass_split_warning(true, false).is_some());
    assert!(single_pass_split_warning(false, true).is_some());
}

#[test]
fn r5_net_sims_with_solver_on_warns_but_loads() {
    // Code-Review 2026-10-02 Befund 22a: Warntext nur, wenn das Feld
    // gesetzt UND der Loeser an ist; geladen wird die Spec trotzdem.
    assert!(r5_net_sims_ineffective_warning("x", Some(400), true).is_some());
    assert!(r5_net_sims_ineffective_warning("x", Some(400), false).is_none());
    assert!(r5_net_sims_ineffective_warning("x", None, true).is_none());
    let path = std::env::temp_dir()
        .join(format!("mosaic_test_spec_r5sims_solver_on_{}.json", std::process::id()));
    std::fs::write(&path, format!(r#"{{{SPEC_MIN_FIELDS}, "r5_net_solver": 1, "r5_net_sims": 400}}"#))
        .unwrap();
    let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("Spec laedt weiter");
    std::fs::remove_file(&path).ok();
    assert!(cfg.r5_net_solver);
    assert_eq!(cfg.r5_net_sims, Some(400));
}

/// `PREREG_r5_net_vs_solver.md` par.5b: `r5_net_sims` ist OPTIONAL (fehlt
/// es, bleibt es `None` = Bestand, unabhaengig von der Umgebung, weil es
/// keinen Env-Knopf hat), gesetzt kommt es an, ungueltige Werte sind harte
/// Fehler.
#[test]
fn search_config_spec_r5_net_sims_is_optional_and_validated() {
    let dir = std::env::temp_dir();
    let write = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_r5sims_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        path
    };
    let p_missing = write("missing", "");
    let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap())
        .expect("eine Spec ohne das Feld muss weiter laden");
    std::fs::remove_file(&p_missing).ok();
    assert_eq!(cfg.r5_net_sims, None);
    assert_eq!(SearchConfig::from_env().r5_net_sims, None, "kein Env-Knopf");

    let p_set = write("set", r#", "r5_net_solver": 0, "r5_net_sims": 400"#);
    let cfg_set = SearchConfig::from_spec_file(p_set.to_str().unwrap()).expect("gueltiger Wert");
    std::fs::remove_file(&p_set).ok();
    assert_eq!(cfg_set.r5_net_sims, Some(400));

    for (k, value) in ["0", "1.5", r#""400""#, "true"].iter().enumerate() {
        let p_bad = write(&format!("bad{k}"), &format!(r#", "r5_net_sims": {value}"#));
        let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap())
            .expect_err("ungueltiger Wert muss hart abgewiesen werden");
        std::fs::remove_file(&p_bad).ok();
        assert!(msg.contains("r5_net_sims"), "Fehlermeldung nennt das Feld ({value}): {msg}");
    }
}

/// E1: bei `single_pass_other_val = true` laeuft an KEINER Blattstelle ein
/// geflippter zweiter Pass (`net_leaf_eval_with`, `make_node`, gebuendelte
/// Wurzel-Expansion), und der Blattwert ist per Konstruktion eine
/// Nullsumme `v0 + v1 == 1`. Bei `false` (Bestand) laeuft er je Blatt.
/// Der Mover-Wert ist in beiden Modi derselbe Pass (Toleranz wie
/// `eval_pair` gegen zwei Einzelaufrufe, 1e-5).
#[test]
fn single_pass_leaf_skips_the_flipped_pass_and_is_zero_sum() {
    let net = load_test_net();
    let mut rng = StdRng::seed_from_u64(20260926);
    let off = search_config_off();
    let on = SearchConfig { single_pass_other_val: true, ..search_config_off() };
    let mut checked = 0usize;
    for gi in 0..8u64 {
        let Some(state) = random_drafting_state(gi, 12, &mut rng) else { continue };
        let cp = state.current_player;

        take_other_pass_calls();
        let v_on = net_leaf_eval_with(&net, &state, true);
        assert_eq!(take_other_pass_calls(), 0, "Spiel {gi}: Einpass darf keinen zweiten Pass rechnen");
        assert!((v_on[0] + v_on[1] - 1.0).abs() < 1e-12, "Spiel {gi}: v0 + v1 != 1: {v_on:?}");

        let v_off = net_leaf_eval_with(&net, &state, false);
        assert_eq!(take_other_pass_calls(), 1, "Spiel {gi}: Bestand rechnet genau einen geflippten Pass");
        assert!(
            (v_on[cp] - v_off[cp]).abs() < 1e-5,
            "Spiel {gi}: Mover-Wert muss in beiden Modi derselbe sein: {v_on:?} gegen {v_off:?}"
        );

        let mut r_on = StdRng::seed_from_u64(gi);
        let _ = make_node(&net, None, state.clone(), None, None, None, 0.0, cp, &mut r_on, &on);
        assert_eq!(take_other_pass_calls(), 0, "Spiel {gi}: make_node mit Knopf an ohne zweiten Pass");
        let mut r_off = StdRng::seed_from_u64(gi);
        let _ = make_node(&net, None, state.clone(), None, None, None, 0.0, cp, &mut r_off, &off);
        assert_eq!(take_other_pass_calls(), 1, "Spiel {gi}: make_node im Bestand mit genau einem");

        // Ganzer Baum inkl. gebuendelter Wurzel-Expansion.
        let mut t_on = StdRng::seed_from_u64(100 + gi);
        let nodes = build_gumbel_tree_inner(&net, None, &state, 32, false, &mut t_on, None, true, &on);
        assert!(nodes.len() > 1, "Spiel {gi}: Testaufbau, der Baum muss expandieren");
        assert_eq!(take_other_pass_calls(), 0, "Spiel {gi}: Suche mit Knopf an ohne zweiten Pass");
        let mut t_off = StdRng::seed_from_u64(100 + gi);
        let _ = build_gumbel_tree_inner(&net, None, &state, 32, false, &mut t_off, None, true, &off);
        assert!(take_other_pass_calls() > 0, "Spiel {gi}: Suche im Bestand rechnet zweite Paesse");
        checked += 1;
    }
    assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
}

/// par.12b Stufe 2, Arm S: `symmetric_pair` ist die nullsummen-konsistente
/// Mittelung, und `make_node` mit `two_pass_symmetric` rechnet weiter genau
/// EINEN geflippten Pass (Kosten wie Z), liefert aber Summe exakt 1 und den
/// Mover-Wert `(V_mover + 1 - V_other) / 2` der Bestandswerte.
#[test]
fn two_pass_symmetric_leaf_is_zero_sum_average_of_both_passes() {
    let (m, o) = symmetric_pair(0.70, 0.40);
    assert!((m - 0.65).abs() < 1e-15 && (m + o - 1.0).abs() < 1e-15, "{m} {o}");
    let net = load_test_net();
    let mut rng = StdRng::seed_from_u64(20261213);
    let off = search_config_off();
    let sym = SearchConfig { two_pass_symmetric: true, ..search_config_off() };
    let mut checked = 0usize;
    for gi in 0..8u64 {
        let Some(state) = random_drafting_state(gi, 12, &mut rng) else { continue };
        let cp = state.current_player;
        take_other_pass_calls();
        let n_off = make_node(&net, None, state.clone(), None, None, None, 0.0, cp, &mut StdRng::seed_from_u64(gi), &off);
        assert_eq!(take_other_pass_calls(), 1);
        let n_sym = make_node(&net, None, state.clone(), None, None, None, 0.0, cp, &mut StdRng::seed_from_u64(gi), &sym);
        assert_eq!(take_other_pass_calls(), 1, "Spiel {gi}: S rechnet wie Z genau einen zweiten Pass");
        let lv = n_sym.leaf_value;
        assert!((lv[0] + lv[1] - 1.0).abs() < 1e-12, "Spiel {gi}: Summe != 1: {lv:?}");
        let v = n_off.leaf_value;
        let expect_mover = 0.5 * (v[cp] + 1.0 - v[1 - cp]);
        assert!((lv[cp] - expect_mover).abs() < 1e-9, "Spiel {gi}: {lv:?} gegen {expect_mover}");
        checked += 1;
    }
    assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked})");
}

/// par.12b Stufe 2, Arm Z-d: `child_ply` zaehlt Laeufe gleichen Akteurs, und
/// `make_node_at` rechnet den zweiten Pass genau bis Tiefe d. d = 0 verhaelt
/// sich unterhalb der Wurzel wie Einpass (gleicher Blattwert, kein Pass), d
/// sehr gross wie Z (bitgleich zum Bestand).
#[test]
fn two_pass_max_depth_limits_second_pass_by_ply() {
    let net = load_test_net();
    let mut rng = StdRng::seed_from_u64(20261214);
    let off = search_config_off();
    let on = SearchConfig { single_pass_other_val: true, ..search_config_off() };
    let d = |n: u32| SearchConfig { two_pass_max_depth: Some(n), ..search_config_off() };
    let mut checked = 0usize;
    for gi in 0..8u64 {
        let Some(state) = random_drafting_state(gi, 12, &mut rng) else { continue };
        let cp = state.current_player;
        let mk = |cfg: &SearchConfig, ply: u32| {
            take_other_pass_calls();
            let n = make_node_at(
                &net, None, state.clone(), Some(0), None, None, 0.0, cp, &mut StdRng::seed_from_u64(gi), cfg, ply,
            );
            (n.leaf_value, take_other_pass_calls())
        };
        let (v_two, c_two) = mk(&off, 3);
        let (v_one, c_one) = mk(&on, 3);
        assert_eq!((c_two, c_one), (1, 0));
        for ply in 1..=4u32 {
            // d = 0: ab Tiefe 1 Einpass.
            assert_eq!(mk(&d(0), ply), (v_one, 0), "Spiel {gi}: d=0 Tiefe {ply}");
            // d = 2: Tiefe 1 und 2 zwei Paesse, tiefer Einpass.
            let want = if ply <= 2 { (v_two, 1) } else { (v_one, 0) };
            assert_eq!(mk(&d(2), ply), want, "Spiel {gi}: d=2 Tiefe {ply}");
            // d gross: wie Z.
            assert_eq!(mk(&d(1000), ply), (v_two, 1), "Spiel {gi}: d=1000 Tiefe {ply}");
        }
        checked += 1;
    }
    assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked})");
}

/// par.12b Stufe 2: im ganzen Baum ist `two_pass_max_depth` sehr gross
/// bitgleich zum Bestand (gleiche Besuche je Knoten), `Some(0)` rechnet nur
/// an der Wurzel einen zweiten Pass, und `child_ply` zaehlt Akteurslaeufe.
#[test]
fn two_pass_max_depth_tree_matches_stock_and_depth_zero_is_root_only() {
    let net = load_test_net();
    let mut rng = StdRng::seed_from_u64(20261215);
    let off = search_config_off();
    let huge = SearchConfig { two_pass_max_depth: Some(1000), ..search_config_off() };
    let zero = SearchConfig { two_pass_max_depth: Some(0), ..search_config_off() };
    let mut checked = 0usize;
    for gi in 0..6u64 {
        let Some(state) = random_drafting_state(gi, 12, &mut rng) else { continue };
        let visits = |nodes: &[Node]| nodes.iter().map(|n| n.visits).collect::<Vec<_>>();
        let a = build_gumbel_tree_inner(&net, None, &state, 32, false, &mut StdRng::seed_from_u64(100 + gi), None, true, &off);
        let b = build_gumbel_tree_inner(&net, None, &state, 32, false, &mut StdRng::seed_from_u64(100 + gi), None, true, &huge);
        assert_eq!(visits(&a), visits(&b), "Spiel {gi}: d gross muss den Bestand ergeben");
        take_other_pass_calls();
        let z = build_gumbel_tree_inner(&net, None, &state, 32, false, &mut StdRng::seed_from_u64(100 + gi), None, true, &zero);
        assert!(z.len() > 1);
        assert_eq!(take_other_pass_calls(), 1, "Spiel {gi}: d=0 nur die Wurzel hat einen zweiten Pass");
        // child_ply auf dem Baum von `a`: Wurzelkinder 1, Wechsel des Akteurs zaehlt.
        for i in 1..a.len() {
            let p = a[i].parent.unwrap();
            let ply = child_ply(&a, p, a[i].player_who_acted);
            if p == 0 {
                assert_eq!(ply, 1);
            } else {
                let pp = child_ply(&a, a[p].parent.unwrap(), a[p].player_who_acted);
                assert_eq!(ply, pp + u32::from(a[i].player_who_acted != a[p].player_who_acted));
            }
        }
        checked += 1;
    }
    assert!(checked >= 3, "zu wenige auswertbare Stichproben ({checked})");
}

/// par.12b Stufe 2: Spec-Felder `two_pass_symmetric` / `two_pass_max_depth`
/// sind optional (ohne sie Bestand), werden geprueft, und die Kombination
/// mit `single_pass_other_val` 1 ist ein harter Fehler.
#[test]
fn search_config_spec_two_pass_fields_are_optional_validated_and_exclusive() {
    let dir = std::env::temp_dir();
    let write = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_twopass_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        path
    };
    let load = |tag: &str, extra: &str| {
        let p = write(tag, extra);
        let r = SearchConfig::from_spec_file(p.to_str().unwrap());
        std::fs::remove_file(&p).ok();
        r
    };
    let base = load("missing", "").expect("ohne Felder Bestand");
    assert!(!base.two_pass_symmetric);
    assert_eq!(base.two_pass_max_depth, None);
    let s = load("s", r#", "two_pass_symmetric": 1, "single_pass_other_val": 0"#).expect("S gueltig");
    assert!(s.two_pass_symmetric && s.two_pass_max_depth.is_none());
    let zd = load("zd", r#", "two_pass_max_depth": 2, "single_pass_other_val": 0"#).expect("Z-d gueltig");
    assert_eq!(zd.two_pass_max_depth, Some(2));
    assert!(!zd.two_pass_symmetric);
    assert_eq!(SearchConfig { two_pass_max_depth: None, ..zd }, SearchConfig { single_pass_other_val: false, ..base.clone() });
    for (tag, extra) in [
        ("s_e1", r#", "two_pass_symmetric": 1, "single_pass_other_val": 1"#),
        ("d_e1", r#", "two_pass_max_depth": 2, "single_pass_other_val": 1"#),
        ("neg", r#", "two_pass_max_depth": -1"#),
        ("frac", r#", "two_pass_max_depth": 1.5"#),
        ("text", r#", "two_pass_max_depth": "x""#),
        ("s_zwei", r#", "two_pass_symmetric": 2"#),
    ] {
        let msg = load(tag, extra).expect_err("muss hart abgewiesen werden");
        assert!(msg.contains("two_pass_"), "Fehlermeldung nennt das Feld ({tag}): {msg}");
    }
}

/// Review-Befund #8 (`PREREG_moon_stack_order.md` par.13): die
/// Mondstapel-Nachsuche sucht auf einem Zustand, in dem der GEGNER am Zug
/// ist, aber FUER den Ziehenden. Mit ausdruecklichem Betrachter bleibt
/// dessen eigener Rueckgabe-Block in echter Reihenfolge, der fremde wird in
/// sich gemischt; der Alt-Pfad (`None` = `current_player`) tat genau das
/// Umgekehrte. Beide Rollen (Ziehender 0 und 1), also auch der gespiegelte
/// Zustand.
#[test]
fn moon_post_search_determinizes_for_the_mover_not_for_the_player_to_move() {
    for mover in 0..2usize {
        let mut rng = StdRng::seed_from_u64(11 + mover as u64);
        let mut base = setup_new_game(names(), 0, &mut rng);
        base.note_dome_pool_return(3, mover);
        base.note_dome_pool_return(3, 1 - mover);
        assert!(crate::state::dome_pool_knowledge_is_consistent(&base));
        // `next` in `moon_order_post_search`: der Gegner ist am Zug.
        base.current_player = 1 - mover;
        let n = base.dome_tile_pool.len();
        let own = n - 6..n - 3;
        let foreign = n - 3..n;
        let ids = |s: &GameState| s.dome_tile_pool.iter().map(|t| t.tile_id).collect::<Vec<_>>();
        let own_before = ids(&base)[own.clone()].to_vec();
        let foreign_before = ids(&base)[foreign.clone()].to_vec();

        let (mut foreign_mixed_new, mut own_mixed_old) = (0usize, 0usize);
        for seed in 0u64..200 {
            let mut s = base.clone();
            let mut r = StdRng::seed_from_u64(seed);
            determinize_root_for(&mut s, Some(mover), &mut r);
            let after = ids(&s);
            assert_eq!(
                &after[own.clone()],
                &own_before[..],
                "Ziehender {mover}, seed {seed}: eigener Block muss in echter Reihenfolge bleiben"
            );
            if after[foreign.clone()] != foreign_before[..] {
                foreign_mixed_new += 1;
            }

            let mut t = base.clone();
            let mut r = StdRng::seed_from_u64(seed);
            determinize_root_for(&mut t, None, &mut r);
            let after_old = ids(&t);
            assert_eq!(
                &after_old[foreign.clone()],
                &foreign_before[..],
                "Ziehender {mover}, seed {seed}: der Alt-Pfad sieht den Gegnerblock als Orakel"
            );
            if after_old[own.clone()] != own_before[..] {
                own_mixed_old += 1;
            }
        }
        assert!(foreign_mixed_new > 0, "Ziehender {mover}: der fremde Block muss gemischt werden");
        assert!(own_mixed_old > 0, "Ziehender {mover}: Kontrolle, der Alt-Pfad mischte den eigenen");
    }
}

/// Bitidentitaet des Bestands: `determinize_root_for(None)` ist Zug fuer
/// Zug `determinize_hidden_information` -- gleicher Zustand UND gleicher
/// RNG-Verbrauch. Daran haengt, dass jede Suche ausser der
/// Mondstapel-Nachsuche unveraendert bleibt.
#[test]
fn determinize_root_for_none_is_the_stock_determinization() {
    let mut rng = StdRng::seed_from_u64(5);
    let mut base = setup_new_game(names(), 0, &mut rng);
    base.note_dome_pool_return(2, 0);
    base.note_dome_pool_return(3, 1);
    for cp in 0..2usize {
        base.current_player = cp;
        for seed in 0u64..20 {
            let mut a = base.clone();
            let mut ra = StdRng::seed_from_u64(seed);
            determinize_hidden_information(&mut a, &mut ra);
            let next_a: u64 = ra.random();
            let mut b = base.clone();
            let mut rb = StdRng::seed_from_u64(seed);
            determinize_root_for(&mut b, None, &mut rb);
            let next_b: u64 = rb.random();
            assert_eq!(format!("{a:?}"), format!("{b:?}"), "cp {cp}, seed {seed}: Zustand");
            assert_eq!(next_a, next_b, "cp {cp}, seed {seed}: RNG-Verbrauch");
            // `Some(current_player)` ist derselbe Betrachter.
            let mut c = base.clone();
            let mut rc = StdRng::seed_from_u64(seed);
            determinize_root_for(&mut c, Some(cp), &mut rc);
            assert_eq!(format!("{a:?}"), format!("{c:?}"), "cp {cp}, seed {seed}: Some(cp) == None");
        }
    }
}

/// `PREREG_r5_net_vs_solver.md` par.2: das Runde-5-Tor haengt am Feld der
/// Seite. Feld an (Bestand) -> der Loeser uebernimmt in Runde 5; Feld aus
/// -> das Tor ist zu, `round5::applies` allein reicht nicht mehr. In
/// Runde 1-4 ist das Tor in beiden Stellungen zu.
#[test]
fn r5_switch_gates_the_solver_per_side() {
    use crate::round_transition::drive_to_round_start;
    let r5 = drive_to_round_start(101, 5);
    assert!(crate::round5::applies(&r5), "Testaufbau: Runde-5-Drafting");
    let on = search_config_off();
    let off = SearchConfig { r5_net_solver: false, ..search_config_off() };
    assert!(r5_solver_takes_over(&r5, &on));
    assert!(!r5_solver_takes_over(&r5, &off));
    let r4 = drive_to_round_start(101, 4);
    assert!(!crate::round5::applies(&r4));
    assert!(!r5_solver_takes_over(&r4, &on));
    assert!(!r5_solver_takes_over(&r4, &off));
}

/// `PREREG_r5_net_vs_solver.md` par.5b: `r5_net_sims` ersetzt die
/// Basis-Sims NUR in Runde 5 UND nur, wenn die Netzsuche dort spielt
/// (`r5_net_solver == false`). Ungesetzt ist es in jeder Lage `base_sims`
/// (Bestand), ebenso in Runde 1-4 und bei eingeschaltetem Loeser.
#[test]
fn r5_net_sims_applies_only_in_round5_with_net_search() {
    use crate::round_transition::drive_to_round_start;
    let r5 = drive_to_round_start(101, 5);
    let r4 = drive_to_round_start(101, 4);
    assert!(crate::round5::applies(&r5) && !crate::round5::applies(&r4), "Testaufbau");

    let default = search_config_off();
    assert_eq!(default.r5_net_sims, None, "Default muss ungesetzt sein");
    for st in [&r5, &r4] {
        assert_eq!(r5_adjusted_base_sims(st, 100, &default), 100);
    }
    let net_r5 = SearchConfig { r5_net_solver: false, r5_net_sims: Some(400), ..search_config_off() };
    assert_eq!(r5_adjusted_base_sims(&r5, 100, &net_r5), 400, "Runde 5, Netzsuche: Feld greift");
    assert_eq!(r5_adjusted_base_sims(&r4, 100, &net_r5), 100, "Runde 4: Feld wirkungslos");
    let solver_r5 = SearchConfig { r5_net_solver: true, r5_net_sims: Some(400), ..search_config_off() };
    assert_eq!(r5_adjusted_base_sims(&r5, 100, &solver_r5), 100, "Loeser an: Feld wirkungslos");
}

/// `PREREG_entity_search_generations.md` par.4d (Ast R): `round_net_sims`
/// ersetzt die Basis-Sims im Drafting der Runden 1-4 durch den Wert der
/// Runde; ungesetzt ist es in jeder Runde exakt der Bestand
/// (`r5_adjusted_base_sims`). Runde 5 bleibt beim Bestand bzw. bei
/// `r5_net_sims`; die Startsetzung bekommt den Wert von Runde 1.
#[test]
fn round_net_sims_replaces_base_only_in_rounds_1_to_4() {
    use crate::round_transition::drive_to_round_start;
    // Runde 1: frischer Partiezustand (drive_to_round_start beginnt erst am
    // Ende von Runde 1), Startsetzung als erledigt markiert.
    let r1 = {
        use rand::SeedableRng;
        let mut rng = rand::rngs::StdRng::seed_from_u64(101);
        let mut s = crate::state::setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
        for p in s.players.iter_mut() {
            p.start_tile_pending = false;
        }
        s
    };
    let mut states: Vec<GameState> = vec![r1];
    states.extend((2..=5).map(|r| drive_to_round_start(101, r)));
    for (i, st) in states.iter().enumerate() {
        assert_eq!(st.round_number as usize, i + 1, "Testaufbau");
        assert_eq!(st.phase, Phase::Drafting, "Testaufbau");
    }
    let default = search_config_off();
    assert_eq!(default.round_net_sims, None, "Default muss ungesetzt sein");
    assert_eq!(SearchConfig::from_env().round_net_sims, None, "kein Env-Knopf");
    for st in &states {
        assert_eq!(round_adjusted_base_sims(st, 400, &default), r5_adjusted_base_sims(st, 400, &default));
        assert_eq!(round_adjusted_base_sims(st, 400, &default), 400);
    }
    assert_eq!(start_placement_base_sims(400, &default), 400);
    assert_eq!(max_spec_override_sims(&default), 0);

    let set = SearchConfig { round_net_sims: Some([50, 150, 700, 701]), ..search_config_off() };
    for (st, want) in states.iter().zip([50, 150, 700, 701, 400]) {
        assert_eq!(round_adjusted_base_sims(st, 400, &set), want, "Runde {}", st.round_number);
    }
    assert_eq!(start_placement_base_sims(400, &set), 50, "Startsetzung = Runde 1");
    assert_eq!(max_spec_override_sims(&set), 701);
    // Runde 5 mit Netzsuche und eigenem r5-Feld: das r5-Feld gilt weiter.
    let both = SearchConfig { r5_net_solver: false, r5_net_sims: Some(900), ..set };
    assert_eq!(round_adjusted_base_sims(&states[4], 400, &both), 900);
    assert_eq!(round_adjusted_base_sims(&states[2], 400, &both), 700);
    assert_eq!(max_spec_override_sims(&both), 900);
    // Ausserhalb des Draftings (Tiling) greift das Feld nicht.
    let mut tiling = states[1].clone();
    tiling.phase = Phase::Tiling;
    assert_eq!(round_adjusted_base_sims(&tiling, 400, &set), 400);
}

/// par.4d Arm R2: die Zuordnung je Knotenart, eine Liste je Art plus die
/// Grenzfaelle (gemischte Listen sind Hauptentscheid).
#[test]
fn node_kind_of_classifies_each_kind() {
    let slot = |id: usize| Action::ChooseDomeSlot(crate::moves::PlaceDomeTileMove {
        dome_tile_id: id, slot_row: 0, slot_col: 1, rotation: 0,
    });
    let stack_slot = |id: usize| Action::ChooseDrawStackSlot(crate::moves::DrawFromStackMove {
        chosen_id: id, slot_row: 1, slot_col: 1, rotation: 0, return_order: vec![],
    });
    let cases: Vec<(Vec<Action>, NodeKind)> = vec![
        (vec![Action::ChooseDomeRotation(0), Action::ChooseDomeRotation(90)], NodeKind::Rotation),
        (vec![Action::ChooseMoonTop(TileColor::Rot), Action::ChooseMoonTop(TileColor::Blau)], NodeKind::MoonOrder),
        (vec![Action::DrawStackPeek, Action::StopDrawStack], NodeKind::StackSub),
        (vec![stack_slot(3), stack_slot(4)], NodeKind::StackSub),
        (vec![Action::ChooseReturnFirst(0), Action::ChooseReturnFirst(1)], NodeKind::StackSub),
        (vec![slot(1), slot(2)], NodeKind::SlotOnly),
        // Gemischt: Platte aus der Auslage ODER Stapel-Blick = Hauptentscheid.
        (vec![slot(1), Action::DrawStackPeek], NodeKind::Main),
        // Tor aus: weiterziehen ODER waehlen = Hauptentscheid (nicht in der
        // Teilknoten-Definition von par.4d).
        (vec![Action::DrawStackPeek, stack_slot(3)], NodeKind::Main),
        (vec![Action::Pass], NodeKind::Main),
        (vec![], NodeKind::Main),
    ];
    for (actions, want) in cases {
        assert_eq!(node_kind_of(&actions), want, "{actions:?}");
    }
    for kind in NodeKind::ALL {
        assert_eq!(NodeKind::from_name(kind.name()), Some(kind));
        assert_eq!(NodeKind::ALL[kind.index()], kind);
    }
    assert_eq!(NodeKind::from_name("rotations"), None);
}

/// par.4d Arm R2: `node_kind_net_sims` ersetzt in Runde 1-4 die Basis durch
/// den Wert der Knotenart der legalen Liste (an echten Zustaenden einer
/// Zufallspartie, die alle Teilstufen betritt), hat Vorrang vor
/// `round_net_sims`, laesst Runde 5 und Tiling unberuehrt; die Startsetzung
/// bekommt `main`. Ungesetzt: Bestand.
#[test]
fn node_kind_net_sims_replaces_base_per_node_kind_in_rounds_1_to_4() {
    use crate::round_transition::drive_to_round_start;
    let per_kind = NodeKindSims { main: 565, rotation: 64, moon_order: 96, stack_sub: 200, slot_only: 401 };
    let set = SearchConfig { node_kind_net_sims: Some(per_kind), ..search_config_off() };
    let both = SearchConfig { round_net_sims: Some([50, 150, 700, 700]), ..set };
    let default = search_config_off();
    assert_eq!(default.node_kind_net_sims, None, "Default muss ungesetzt sein");
    assert_eq!(SearchConfig::from_env().node_kind_net_sims, None, "kein Env-Knopf");
    assert_eq!(start_placement_base_sims(400, &set), 565, "Startsetzung = main");
    assert_eq!(start_placement_base_sims(400, &both), 565, "Vorrang vor round_net_sims");
    assert_eq!(max_spec_override_sims(&set), 565);

    let mut seen = [0usize; 5];
    for seed in 0..12u64 {
        let mut rng = rand::rngs::StdRng::seed_from_u64(900 + seed);
        let mut st = crate::state::setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
        for p in st.players.iter_mut() {
            p.start_tile_pending = false;
        }
        st.extended_action_nodes = [true; 2];
        st.stack_stop_node = [true; 2];
        let mut g = Game { state: st };
        let mut steps = 0;
        while g.state.phase == Phase::Drafting && steps < 400 {
            steps += 1;
            let actions = drafting_actions(&g.state);
            let kind = node_kind_of(&actions);
            seen[kind.index()] += 1;
            assert_eq!(round_adjusted_base_sims(&g.state, 400, &set), per_kind.get(kind), "{actions:?}");
            assert_eq!(round_adjusted_base_sims(&g.state, 400, &both), per_kind.get(kind));
            assert_eq!(round_adjusted_base_sims(&g.state, 400, &default), 400);
            // Platten- und Stapelzuege bevorzugen, damit die Teilstufen vorkommen.
            let plate: Vec<&Action> = actions.iter().filter(|a| !matches!(a, Action::Stone(_))).collect();
            let pick = if !plate.is_empty() && rng.random_range(0..10) < 7 {
                plate[rng.random_range(0..plate.len())].clone()
            } else {
                actions[rng.random_range(0..actions.len())].clone()
            };
            g.apply_drafting(&pick).expect("legale Aktion");
        }
    }
    for kind in [NodeKind::Main, NodeKind::Rotation, NodeKind::MoonOrder, NodeKind::StackSub] {
        assert!(seen[kind.index()] > 0, "Testaufbau: Knotenart {} nie erreicht ({seen:?})", kind.name());
    }

    // Runde 5 und Tiling: Feld wirkungslos.
    let r5 = drive_to_round_start(101, 5);
    assert_eq!(round_adjusted_base_sims(&r5, 400, &set), 400);
    let mut tiling = drive_to_round_start(101, 2);
    tiling.phase = Phase::Tiling;
    assert_eq!(round_adjusted_base_sims(&tiling, 400, &set), 400);
}

/// par.4d Arm R2: die Logzeile erscheint nur, wenn eine Seite das Feld
/// setzt, und nennt je belegter Zelle Suchen, Budget und gelaufene Sims.
#[test]
fn node_sims_diag_line_only_when_configured() {
    let _ = take_node_sims_diag();
    let mut d = [NodeSimsDiag::default(); 2];
    d[1].cells[0][NodeKind::Rotation.index()] = NodeSimsCell { searches: 2, budget: 128, executed: 128 };
    assert_eq!(format_node_sims_line(&d), None, "ohne gesetztes Feld keine Zeile");
    d[0].configured = true;
    d[0].cells[3][NodeKind::Main.index()] = NodeSimsCell { searches: 1, budget: 565, executed: 565 };
    assert_eq!(
        format_node_sims_line(&d).as_deref(),
        Some("[node_sims] p0 cfg r4.main=1:565:565 | p1 base r1.rotation=2:128:128")
    );
}

/// par.4d Arm R2: `node_kind_net_sims` ist OPTIONAL, verlangt genau die
/// fuenf Schluessel mit ganzen Zahlen 1..1000000 und schliesst
/// `round_net_sims` aus.
#[test]
fn search_config_spec_node_kind_net_sims_is_optional_and_validated() {
    let dir = std::env::temp_dir();
    let write = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_nodesims_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        path
    };
    let p_missing = write("missing", "");
    let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap()).expect("ohne Feld laedt");
    std::fs::remove_file(&p_missing).ok();
    assert_eq!(cfg.node_kind_net_sims, None);

    let ok = r#"{"main": 565, "rotation": 64, "moon_order": 96, "stack_sub": 200, "slot_only": 400}"#;
    let p_set = write("set", &format!(r#", "node_kind_net_sims": {ok}"#));
    let cfg_set = SearchConfig::from_spec_file(p_set.to_str().unwrap()).expect("gueltiger Wert");
    std::fs::remove_file(&p_set).ok();
    assert_eq!(
        cfg_set.node_kind_net_sims,
        Some(NodeKindSims { main: 565, rotation: 64, moon_order: 96, stack_sub: 200, slot_only: 400 })
    );

    let bad = [
        format!(r#", "node_kind_net_sims": 400"#),
        format!(r#", "node_kind_net_sims": {{"main": 565, "rotation": 64, "moon_order": 96, "stack_sub": 200}}"#),
        format!(r#", "node_kind_net_sims": {{"main": 565, "rotation": 64, "moon_order": 96, "stack_sub": 200, "slot_only": 400, "x": 1}}"#),
        format!(r#", "node_kind_net_sims": {{"main": 0, "rotation": 64, "moon_order": 96, "stack_sub": 200, "slot_only": 400}}"#),
        format!(r#", "node_kind_net_sims": {{"main": 1.5, "rotation": 64, "moon_order": 96, "stack_sub": 200, "slot_only": 400}}"#),
        format!(r#", "node_kind_net_sims": {ok}, "round_net_sims": [50, 150, 700, 700]"#),
    ];
    for (k, extra) in bad.iter().enumerate() {
        let p_bad = write(&format!("bad{k}"), extra);
        let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap())
            .expect_err("ungueltiger Wert muss hart abgewiesen werden");
        std::fs::remove_file(&p_bad).ok();
        assert!(msg.contains("node_kind_net_sims"), "Fehlermeldung nennt das Feld ({extra}): {msg}");
    }
}

/// par.6b Nachtrag (`PREREG_entity_search_generations.md`): ohne
/// `pcr_cheap_node_kinds` sucht ein PCR-Billigzug an JEDEM Knoten mit
/// `pcr_cheap_sims` (Bestand, auch bei gesetzten Knotenart- und R5-Feldern);
/// mit Feld traegt das Billig-Budget nur den Hauptentscheid, die
/// Teilknoten behalten ihren Spec-Wert, Runde 5 bekommt `r5_net_sims`.
/// Startsetzung unveraendert `main` der Spec.
#[test]
fn pcr_cheap_base_sims_allocates_node_kinds_only_with_field() {
    use crate::round_transition::drive_to_round_start;
    const CHEAP: u32 = 100;
    let per_kind = NodeKindSims { main: 565, rotation: 64, moon_order: 96, stack_sub: 200, slot_only: 401 };
    let plain = SearchConfig {
        node_kind_net_sims: Some(per_kind),
        r5_net_solver: false,
        r5_net_sims: Some(400),
        ..search_config_off()
    };
    let on = SearchConfig { pcr_cheap_node_kinds: true, ..plain };
    assert!(!search_config_off().pcr_cheap_node_kinds, "Default muss aus sein");
    assert!(!SearchConfig::from_env().pcr_cheap_node_kinds, "kein Env-Knopf");
    assert_eq!(start_placement_base_sims(CHEAP, &on), 565, "Startsetzung wie Bestand: main der Spec");
    assert_eq!(start_placement_base_sims(CHEAP, &plain), 565);

    // Runde 1-4 an echten Zustaenden (Aufbau wie im node_kind_net_sims-Test).
    let mut seen = [0usize; 5];
    for seed in 0..12u64 {
        let mut rng = rand::rngs::StdRng::seed_from_u64(900 + seed);
        let mut st = crate::state::setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
        for p in st.players.iter_mut() {
            p.start_tile_pending = false;
        }
        st.extended_action_nodes = [true; 2];
        st.stack_stop_node = [true; 2];
        let mut g = Game { state: st };
        let mut steps = 0;
        while g.state.phase == Phase::Drafting && steps < 400 {
            steps += 1;
            let actions = drafting_actions(&g.state);
            let kind = node_kind_of(&actions);
            seen[kind.index()] += 1;
            assert_eq!(pcr_cheap_base_sims(&g.state, CHEAP, &plain), CHEAP, "ohne Feld Bestand");
            let want = if kind == NodeKind::Main { CHEAP } else { per_kind.get(kind) };
            assert_eq!(pcr_cheap_base_sims(&g.state, CHEAP, &on), want, "{actions:?}");
            let plate: Vec<&Action> = actions.iter().filter(|a| !matches!(a, Action::Stone(_))).collect();
            let pick = if !plate.is_empty() && rng.random_range(0..10) < 7 {
                plate[rng.random_range(0..plate.len())].clone()
            } else {
                actions[rng.random_range(0..actions.len())].clone()
            };
            g.apply_drafting(&pick).expect("legale Aktion");
        }
    }
    for kind in [NodeKind::Main, NodeKind::Rotation, NodeKind::MoonOrder, NodeKind::StackSub] {
        assert!(seen[kind.index()] > 0, "Testaufbau: Knotenart {} nie erreicht ({seen:?})", kind.name());
    }

    // Runde 5: mit Feld `r5_net_sims`, ohne Feld das Billig-Budget; ohne
    // `r5_net_sims` oder mit Loeser auch mit Feld das Billig-Budget.
    let r5 = drive_to_round_start(101, 5);
    assert!(crate::round5::applies(&r5), "Testaufbau");
    assert_eq!(pcr_cheap_base_sims(&r5, CHEAP, &plain), CHEAP);
    assert_eq!(pcr_cheap_base_sims(&r5, CHEAP, &on), 400);
    let on_no_r5 = SearchConfig { r5_net_sims: None, ..on };
    assert_eq!(pcr_cheap_base_sims(&r5, CHEAP, &on_no_r5), CHEAP);
    let on_solver = SearchConfig { r5_net_solver: true, ..on };
    assert_eq!(pcr_cheap_base_sims(&r5, CHEAP, &on_solver), CHEAP);

    // Tiling: Billig-Budget. Ohne Knotenart-Feld: Runde 1-4 Billig-Budget,
    // auch wenn `round_net_sims` gesetzt ist (kein Rundenwert im Billigzweig).
    let mut tiling = drive_to_round_start(101, 2);
    assert_eq!(pcr_cheap_base_sims(&tiling, CHEAP, &on), per_kind_or_cheap(&tiling, &per_kind, CHEAP));
    tiling.phase = Phase::Tiling;
    assert_eq!(pcr_cheap_base_sims(&tiling, CHEAP, &on), CHEAP);
    let r2 = drive_to_round_start(101, 2);
    let rounds_only = SearchConfig {
        pcr_cheap_node_kinds: true,
        round_net_sims: Some([50, 150, 700, 700]),
        ..search_config_off()
    };
    assert_eq!(pcr_cheap_base_sims(&r2, CHEAP, &rounds_only), CHEAP);
    assert_eq!(round_adjusted_base_sims(&r2, CHEAP, &rounds_only), 150, "Gegenprobe Voll-Suche");
}

/// Erwartung des Billigzweigs mit Feld an einem Drafting-Zustand der Runden
/// 1-4: `main` -> Billig-Budget, sonst der Knotenart-Wert.
fn per_kind_or_cheap(state: &GameState, per_kind: &NodeKindSims, cheap: u32) -> u32 {
    match node_kind_of(&drafting_actions(state)) {
        NodeKind::Main => cheap,
        kind => per_kind.get(kind),
    }
}

/// par.6b Nachtrag: `pcr_cheap_node_kinds` ist optional (fehlt = Bestand
/// aus), `0`/`1` kommen an, `2`, `0.5` und `"x"` sind harte Fehler.
#[test]
fn search_config_spec_pcr_cheap_node_kinds_is_optional_and_validated() {
    let dir = std::env::temp_dir();
    let write = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_pcrkinds_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        path
    };
    for (tag, extra, want) in [
        ("missing", "", false),
        ("on", r#", "pcr_cheap_node_kinds": 1"#, true),
        ("off", r#", "pcr_cheap_node_kinds": 0"#, false),
    ] {
        let p = write(tag, extra);
        let cfg = SearchConfig::from_spec_file(p.to_str().unwrap()).expect("gueltige Spec laedt");
        std::fs::remove_file(&p).ok();
        assert_eq!(cfg.pcr_cheap_node_kinds, want, "{tag}");
    }
    for (tag, extra) in [
        ("zwei", r#", "pcr_cheap_node_kinds": 2"#),
        ("halb", r#", "pcr_cheap_node_kinds": 0.5"#),
        ("text", r#", "pcr_cheap_node_kinds": "x""#),
    ] {
        let p_bad = write(tag, extra);
        let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap()).expect_err("hart abweisen");
        std::fs::remove_file(&p_bad).ok();
        assert!(msg.contains("pcr_cheap_node_kinds"), "Fehlermeldung nennt das Feld ({tag}): {msg}");
    }
}

// ── Zweiter Wurzelwert aus `value_p` (Ast M V2, PREREG_entity_g2_window.md par.7) ──

/// `leaf_win_prob`: Zeile ohne `value_p` (WDL und jedes andere Netz) ->
/// `(value + 1) / 2`, bitgleich zum Bestand; Zeile `[value, value_p]`
/// (Margin-Kopf) -> `value_p`. Der Suchwert (`value_to_win_prob`,
/// `blended_leaf_win_prob_with`) liest in beiden Faellen nur `value[0]`.
#[test]
fn leaf_win_prob_reads_value_p_only_when_present() {
    for v in [-0.73f32, 0.0, 0.41, 1.0] {
        assert_eq!(leaf_win_prob(&[v]).to_bits(), value_to_win_prob(&[v]).to_bits(), "ohne value_p bitgleich");
    }
    assert_eq!(leaf_win_prob(&[]).to_bits(), value_to_win_prob(&[]).to_bits(), "leere Zeile wie Bestand");
    // E[u]-Export: value = 2 (0,5 + E[u]) - 1 = 0,2, also (value + 1) / 2 = 0,6; P(Sieg) 0,83.
    let row = [0.2f32, 0.83];
    assert_eq!(leaf_win_prob(&row), 0.83f32 as f64);
    assert_ne!(leaf_win_prob(&row), value_to_win_prob(&row));
    assert_eq!(value_to_win_prob(&row).to_bits(), value_to_win_prob(&[0.2]).to_bits(), "Suchwert liest value[0]");
    assert_eq!(
        blended_leaf_win_prob_with(&row, &[], &[], 0.0, 0.0, 0.0, 1.0).to_bits(),
        blended_leaf_win_prob_with(&[0.2], &[], &[], 0.0, 0.0, 0.0, 1.0).to_bits(),
        "Blattwert der Suche unberuehrt"
    );
}

/// Echte Netze: beim WDL-Champion (Tessa, kein `value_p`) ist die Zeile
/// einbreit und `win_p_leaf` des Ziehenden = `(raw_value + 1) / 2` bitgleich;
/// beim Erzeuger lam03a1-s2 mit Blattwert E[u] ist die Zeile zweibreit,
/// `win_p_leaf` = `value_p` (Toleranz 1e-5: `make_node` rechnet im Batch-2-Plan,
/// der Vergleich im Batch-1-Plan) und weicht von `(value + 1) / 2` = 0,5 + E[u]
/// ab. `root_win_p` ist das Besuchsmittel dieser `win_p_leaf` (Backprop
/// unveraendert), traegt also beim Margin-Netz P(Sieg).
#[test]
#[ignore]
fn win_p_leaf_source_per_net_kind_on_real_nets() {
    let cfg = search_config_off();
    let mut rng = StdRng::seed_from_u64(2026_12_02);
    let mut states = Vec::new();
    for t in 0..400u64 {
        if states.len() >= 12 {
            break;
        }
        if let Some(st) = random_drafting_state(t, (t % 25) as u32, &mut rng) {
            states.push(st);
        }
    }
    assert!(states.len() >= 8, "zu wenige Stellungen: {}", states.len());
    let wdl_path = crate::net::test_champion_model_path();
    let wdl = Net::load_auto(wdl_path.to_str().unwrap()).unwrap_or_else(|e| panic!("{wdl_path:?}: {e}"));
    let margin_path = crate::net::test_model_path("alphazero_g1-b54_leafeu.onnx");
    let margin = Net::load_auto(margin_path.to_str().unwrap()).unwrap_or_else(|e| panic!("{margin_path:?}: {e}"));
    let mut differs = 0usize;
    for st in &states {
        let mover = st.current_player;
        let node = make_node(&wdl, None, st.clone(), None, None, None, 0.0, 1 - mover, &mut rng, &cfg);
        let raw = node.raw_value.expect("Netzblatt hat raw_value");
        assert_eq!(node.win_p_leaf[mover].to_bits(), value_to_win_prob(&[raw]).to_bits(), "WDL bitgleich");
        let (_, wdl_value, _, _, _, _) = wdl.eval_ex(&crate::features::features_for_net(&wdl, st)).expect("eval_ex");
        assert_eq!(wdl_value.len(), 1, "WDL-Zeile ohne value_p");

        let (_, value, _, _, _, _) =
            margin.eval_ex(&crate::features::features_for_net(&margin, st)).expect("eval_ex");
        assert_eq!(value.len(), 2, "Margin-Zeile [value, value_p]");
        let node = make_node(&margin, None, st.clone(), None, None, None, 0.0, 1 - mover, &mut rng, &cfg);
        // par.5d: beide Netze ohne `value_m1`/`value_m2` -> keine Margin-Momente.
        assert_eq!(node.margin_leaf, None, "Bestandsnetz ohne Momente");
        let got = node.win_p_leaf[mover];
        assert!((got - value[1] as f64).abs() < 1e-5, "win_p_leaf {got} gegen value_p {}", value[1]);
        let eu = value_to_win_prob(&[node.raw_value.expect("raw_value")]);
        if (got - eu).abs() > 1e-3 {
            differs += 1;
        }
    }
    assert!(differs > 0, "value_p und 0,5 + E[u] nie verschieden -- liest win_p_leaf wirklich value_p?");
}

// ── Form-Feld: Margin-Momente (PREREG_entity_shared_base_towers.md par.5d) ──

/// `leaf_margin_moments`: nur eine vierbreite Zeile `[value, value_p,
/// value_m1, value_m2]` traegt Momente; `[value]` und `[value, value_p]`
/// (jedes Bestandsnetz) -> `None`. `leaf_win_prob` und der Suchwert lesen
/// die vierbreite Zeile wie die zweibreite.
#[test]
fn leaf_margin_moments_read_only_when_present() {
    assert_eq!(leaf_margin_moments(&[]), None);
    assert_eq!(leaf_margin_moments(&[0.2]), None);
    assert_eq!(leaf_margin_moments(&[0.2, 0.83]), None);
    let row = [0.2f32, 0.83, 4.5, 61.25];
    assert_eq!(leaf_margin_moments(&row), Some((4.5, 61.25)));
    assert_eq!(leaf_win_prob(&row).to_bits(), leaf_win_prob(&[0.2, 0.83]).to_bits(), "value_p unberuehrt");
    assert_eq!(value_to_win_prob(&row).to_bits(), value_to_win_prob(&[0.2]).to_bits(), "Suchwert liest value[0]");
    assert_eq!(
        blended_leaf_win_prob_with(&row, &[], &[], 0.0, 0.0, 0.0, 1.0).to_bits(),
        blended_leaf_win_prob_with(&[0.2], &[], &[], 0.0, 0.0, 0.0, 1.0).to_bits(),
        "Blattwert der Suche unberuehrt"
    );
}

/// Perspektive von `net_margin_leaf`: ohne geflippten Pass ist der Gegner
/// E[x] mit negiertem Vorzeichen und E[x^2] derselbe Wert; mit geflipptem
/// Pass dessen Zeile. Ordnung nach Spielerindex wie `win_p_leaf`. Fehlen die
/// Momente im Mover- ODER im geflippten Pass: kein Beitrag.
#[test]
fn net_margin_leaf_sign_and_perspective() {
    let mover = Some((3.0, 40.0));
    // E1 (kein geflippter Pass), Ziehender 0 bzw. 1.
    assert_eq!(
        net_margin_leaf(mover, None, 0),
        Some(MarginMomentsLeaf { m1: [3.0, -3.0], m2: [40.0, 40.0] })
    );
    assert_eq!(
        net_margin_leaf(mover, None, 1),
        Some(MarginMomentsLeaf { m1: [-3.0, 3.0], m2: [40.0, 40.0] })
    );
    // Geflippter Pass: Gegner-Zeile unveraendert uebernommen.
    assert_eq!(
        net_margin_leaf(mover, Some(Some((-2.5, 38.0))), 0),
        Some(MarginMomentsLeaf { m1: [3.0, -2.5], m2: [40.0, 38.0] })
    );
    assert_eq!(
        net_margin_leaf(mover, Some(Some((-2.5, 38.0))), 1),
        Some(MarginMomentsLeaf { m1: [-2.5, 3.0], m2: [38.0, 40.0] })
    );
    // Kein Beitrag ohne Momente.
    assert_eq!(net_margin_leaf(None, None, 0), None);
    assert_eq!(net_margin_leaf(None, Some(Some((1.0, 2.0))), 0), None);
    assert_eq!(net_margin_leaf(mover, Some(None), 1), None);
}

/// Wurzelmittel mit Zaehler: Besuche ohne Beitrag (Blatt ohne Momente)
/// zaehlen in `visits`, aber nicht in `margin_n`; das Mittel ist Summe /
/// Zaehler, nicht Summe / visits. Perspektive je Knoten ueber
/// `player_who_acted`. `win_p_sum` und `value` laufen unveraendert. Ohne
/// jeden Beitrag `None`.
#[test]
fn root_margin_mean_divides_by_contributing_visits() {
    let leaf = MarginMomentsLeaf { m1: [5.0, -5.0], m2: [30.0, 30.0] };
    let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
    root.player_who_acted = 1;
    root.win_p_sum = 0.0;
    let mut with = gumbel_test_node(0.5, 0, 0.0, 1);
    with.parent = Some(0);
    with.player_who_acted = 0;
    with.win_p_sum = 0.0;
    with.win_p_leaf = [0.7, 0.3];
    with.margin_leaf = Some(leaf);
    let mut without = gumbel_test_node(0.5, 0, 0.0, 1);
    without.parent = Some(0);
    without.player_who_acted = 0;
    without.win_p_sum = 0.0;
    without.win_p_leaf = [0.4, 0.6];
    let mut nodes = vec![root, with, without];
    nodes[0].children = vec![1, 2];
    backprop_path(&mut nodes, 1);
    backprop_path(&mut nodes, 1);
    backprop_path(&mut nodes, 2);
    assert_eq!(nodes[0].visits, 3);
    assert_eq!(nodes[0].margin_n, 2, "nur Besuche mit Beitrag");
    assert_eq!(nodes[1].margin_n, 2);
    assert_eq!(nodes[2].margin_n, 0);
    // Wurzel: Sicht von Spieler 1 (player_who_acted), Kind 1: Spieler 0.
    assert_eq!(
        root_margin_moments(nodes[0].margin_m1_sum, nodes[0].margin_m2_sum, u64::from(nodes[0].margin_n)),
        Some((-5.0, 30.0))
    );
    assert_eq!(
        root_margin_moments(nodes[1].margin_m1_sum, nodes[1].margin_m2_sum, u64::from(nodes[1].margin_n)),
        Some((5.0, 30.0))
    );
    assert_eq!(
        root_margin_moments(nodes[2].margin_m1_sum, nodes[2].margin_m2_sum, u64::from(nodes[2].margin_n)),
        None
    );
    // Bestandsakkumulator unveraendert: alle drei Besuche.
    assert!((nodes[0].win_p_sum - (0.3 + 0.3 + 0.6)).abs() < 1e-12);
    assert_eq!(root_margin_moments(0.0, 0.0, 0), None);
}

/// par.4d: `round_net_sims` ist OPTIONAL (fehlt es, `None` = Bestand),
/// gesetzt kommt es an, alles ausser genau vier ganzen Zahlen in
/// 1..1000000 ist ein harter Fehler.
#[test]
fn search_config_spec_round_net_sims_is_optional_and_validated() {
    let dir = std::env::temp_dir();
    let write = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_roundsims_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        path
    };
    let p_missing = write("missing", "");
    let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap())
        .expect("eine Spec ohne das Feld muss weiter laden");
    std::fs::remove_file(&p_missing).ok();
    assert_eq!(cfg.round_net_sims, None);

    let p_set = write("set", r#", "round_net_sims": [50, 150, 700, 700]"#);
    let cfg_set = SearchConfig::from_spec_file(p_set.to_str().unwrap()).expect("gueltiger Wert");
    std::fs::remove_file(&p_set).ok();
    assert_eq!(cfg_set.round_net_sims, Some([50, 150, 700, 700]));

    for (k, value) in ["400", "[50, 150, 700]", "[50, 150, 700, 700, 1]", "[0, 1, 1, 1]", "[1.5, 1, 1, 1]", r#"["50", 1, 1, 1]"#]
        .iter()
        .enumerate()
    {
        let p_bad = write(&format!("bad{k}"), &format!(r#", "round_net_sims": {value}"#));
        let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap())
            .expect_err("ungueltiger Wert muss hart abgewiesen werden");
        std::fs::remove_file(&p_bad).ok();
        assert!(msg.contains("round_net_sims"), "Fehlermeldung nennt das Feld ({value}): {msg}");
    }
}

/// Dasselbe am echten Einstieg: mit Feld aus liefert
/// `net_root_child_stats_and_policy` in Runde 5 eine Netzsuche (Politik
/// ueber alle Wurzelkandidaten, Wurzel-Q aus dem Baum), mit Feld an den
/// Loeser-Eintrag (genau eine Aktion).
#[test]
fn r5_switch_off_searches_round5_with_the_net() {
    use crate::round_transition::drive_to_round_start;
    let net = load_test_net();
    let state = drive_to_round_start(202, 5);
    assert!(crate::round5::applies(&state), "Testaufbau: Runde-5-Drafting");
    assert!(drafting_actions(&state).len() >= 2, "Testaufbau: mindestens zwei legale Zuege");

    let off = SearchConfig { r5_net_solver: false, ..search_config_off() };
    let mut r_off = StdRng::seed_from_u64(7);
    let (stats_off, policy_off, root_q_off, _) =
        net_root_child_stats_and_policy(&net, &state, 32, 1.5, false, &mut r_off, &off);
    assert!(policy_off.len() >= 2, "Feld aus: Politik ueber die Wurzelkandidaten, nicht One-Hot");
    assert!(!stats_off.is_empty());
    assert!(root_q_off.is_some());

    let on = search_config_off();
    let mut r_on = StdRng::seed_from_u64(7);
    let (stats_on, policy_on, _, _) =
        net_root_child_stats_and_policy(&net, &state, 32, 1.5, false, &mut r_on, &on);
    assert!(stats_on.len() <= 1, "Feld an: Loeser-Eintrag");
    assert_eq!(stats_on.len(), policy_on.len());
}

/// Tor (a) des Bauauftrags: **Knopf 0 laesst alles bitidentisch.** Drei
/// Teilzusagen, die zusammen die Bitidentitaet ausmachen:
///  1. der Kontext-Setzer ist eine Identitaet und zieht KEINE Zufallszahl
///     (der Suchstrom verschiebt sich nicht),
///  2. ein gesetzter Kontext aendert bei Knopf 0 den Blattwert NICHT
///     (der Zweig in `make_node` bleibt unbetreten),
///  3. die Diagnose-Zaehler bleiben auf 0 (keine Kosten, keine Spur).
#[test]
fn round_transition_leaf_off_is_bit_identical_and_draws_no_rng() {
    let off = search_config_off();
    assert_eq!(off.round_transition_leaf, ROUND_TRANSITION_LEAF_DEFAULT);

    let mut rng_a = StdRng::seed_from_u64(4711);
    let mut rng_b = StdRng::seed_from_u64(4711);
    let same = with_round_transition_leaf_context(&off, 1, &mut rng_a);
    assert_eq!(same, off, "bei Knopf 0 ist der Kontext-Setzer eine Identitaet");
    let (a, b): (u64, u64) = (rng_a.random(), rng_b.random());
    assert_eq!(a, b, "bei Knopf 0 darf keine Zahl aus dem Suchstrom gezogen werden");

    let net = load_test_net();
    let leaf = crate::round_transition::drive_to_first_round_end(11);
    assert_eq!(leaf.phase, Phase::Tiling, "Voraussetzung: pseudo-terminales Blatt");
    let _ = take_round_transition_leaf_diag();

    let mut r1 = StdRng::seed_from_u64(9);
    let plain = make_node(&net, None, leaf.clone(), None, None, None, 0.0, 0, &mut r1, &off);
    let with_ctx = SearchConfig {
        round_transition_leaf_ctx: Some(RoundTransitionLeafCtx { viewer: 0, salt: 12345 }),
        ..off
    };
    let mut r2 = StdRng::seed_from_u64(9);
    let ignored = make_node(&net, None, leaf.clone(), None, None, None, 0.0, 0, &mut r2, &with_ctx);
    assert_eq!(
        plain.leaf_value, ignored.leaf_value,
        "bei Knopf 0 darf ein gesetzter Kontext den Blattwert nicht beruehren"
    );
    assert_eq!(
        take_round_transition_leaf_diag(),
        (0, 0, 0),
        "bei Knopf 0 wird nicht einmal gezaehlt"
    );
}

/// Tor (b): bei Knopf 1 bewertet das Blatt den Zustand der NAECHSTEN Runde.
/// Geprueft wird die Verdrahtung EXAKT (nicht "irgendwie anders"): der
/// Blattwert ist `net_leaf_eval` auf genau dem Zustand, den
/// `round_transition::round_transition_leaf_state` liefert -- und der traegt
/// Rundenzaehler +1 und gefuellte Fabriken.
#[test]
fn round_transition_leaf_on_evaluates_the_next_round_state() {
    let net = load_test_net();
    let leaf = crate::round_transition::drive_to_first_round_end(11);
    let ctx = RoundTransitionLeafCtx { viewer: 0, salt: 0xABCD_EF01 };
    let cfg = SearchConfig {
        round_transition_leaf: ROUND_TRANSITION_LEAF_ON,
        round_transition_leaf_ctx: Some(ctx),
        ..search_config_off()
    };
    let next = crate::round_transition::round_transition_leaf_state(&leaf, ctx.viewer, ctx.salt)
        .expect("ein Runde-1-Blatt muss aufloesbar sein");
    assert_eq!(next.round_number, leaf.round_number + 1, "Rundenzaehler +1");
    assert_eq!(next.phase, Phase::Drafting, "nach dem Uebergang wird wieder gedraftet");
    assert!(
        next.factories.iter().any(|f| !f.sun_tiles.is_empty()),
        "die Fabriken muessen neu befuellt sein"
    );

    let _ = take_round_transition_leaf_diag();
    let mut rng = StdRng::seed_from_u64(9);
    let node = make_node(&net, None, leaf.clone(), None, None, None, 0.0, 0, &mut rng, &cfg);
    assert_eq!(
        node.leaf_value,
        net_leaf_eval(&net, &next),
        "der Blattwert MUSS der Netzwert des Zustands nach dem Uebergang sein"
    );
    assert_eq!(
        take_round_transition_leaf_diag(),
        (1, 1, 1),
        "ein Blatt, pseudo-terminal, Uebergang ausgefuehrt"
    );
}

/// Der Kontext-Setzer zieht bei Knopf 1 GENAU EINE Zahl (par.4.2: der
/// Hauptstrom verschiebt sich um einen Zug, nicht um "je Blatt eine"), und
/// der Betrachter ist der uebergebene Wurzelspieler.
#[test]
fn round_transition_leaf_context_draws_exactly_one_number() {
    let on = SearchConfig {
        round_transition_leaf: ROUND_TRANSITION_LEAF_ON,
        ..search_config_off()
    };
    let mut rng_a = StdRng::seed_from_u64(2024);
    let mut rng_b = StdRng::seed_from_u64(2024);
    let cfg = with_round_transition_leaf_context(&on, 1, &mut rng_a);
    let expected_salt: u64 = rng_b.random();
    let ctx = cfg.round_transition_leaf_ctx.expect("bei Knopf 1 muss ein Kontext stehen");
    assert_eq!(ctx.salt, expected_salt, "das Salz ist die ERSTE Zahl des Stroms");
    assert_eq!(ctx.viewer, 1, "Betrachter ist der Wurzelspieler");
    let (a, b): (u64, u64) = (rng_a.random(), rng_b.random());
    assert_eq!(a, b, "genau eine Zahl gezogen, nicht mehr");
}

/// UMBENENNUNG 2026-08-28: die ALTEN Namen (`v1`, `v2huelle`) sind hier
/// ebenfalls harte Fehler -- der Live-Parser kennt nur noch `hv1`. Wo ein
/// altes Artefakt-Wheel den Alt-Namen braucht, uebersetzt der Treiber an
/// der Prozessgrenze (`tools/frozen_name_dialect.py`), NICHT dieser
/// Parser: zwei Namen an derselben Stelle waeren zwei Wahrheiten.
///
/// Die Fehlermeldung muss den neuen Namen NENNEN. Ein blosses "unbekannt"
/// waere fuer genau den Aufrufer nutzlos, der die Umbenennung nicht
/// mitbekommen hat.
#[test]
fn search_config_from_spec_file_rejects_pre_rename_names() {
    for (old, new) in [("v1", "hv1"), ("v2huelle", "hv2")] {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_old_{old}_{}.json", std::process::id()));
        std::fs::write(
            &path,
            format!(
                r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "{old}"}}"#
            ),
        )
        .unwrap();
        let result = SearchConfig::from_spec_file(path.to_str().unwrap());
        std::fs::remove_file(&path).ok();
        let msg = result.expect_err("Alt-Name muss abgewiesen werden");
        assert!(msg.contains("2026-08-28"), "Meldung muss die Umbenennung nennen: {msg}");
        assert!(msg.contains(new), "Meldung muss den neuen Namen nennen: {msg}");
    }
}

/// Der GUELTIGE Name wird angenommen -- ohne diese Gegenprobe belegen die
/// Abweisungs-Tests oben nur, dass alles scheitert.
#[test]
fn search_config_from_spec_file_accepts_hv1() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_hv1_{}.json", std::process::id()));
    std::fs::write(&path, r#"{"implicit_minimax_alpha": 0.25, "long_row_init_shaping_w": 0.3, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv1"}"#).unwrap();
    let result = SearchConfig::from_spec_file(path.to_str().unwrap());
    std::fs::remove_file(&path).ok();
    let cfg = result.expect("hv1 muss angenommen werden");
    assert_eq!(cfg.heuristic_variant, crate::mcts::HeuristicVariant::Hv1);
    assert_eq!(cfg.implicit_minimax_alpha, 0.25);
    assert_eq!(cfg.long_row_init_shaping_w, 0.3);
    assert_eq!(cfg.score_utility_c, 0.0);
    assert_eq!(cfg.score_utility_b, 20.0);
    assert_eq!(cfg.score_utility_root_margin, None, "x0 kommt nie aus einer Spec");
    assert_eq!(cfg.envelope_search_c, 0.0);
    assert_eq!(cfg.envelope_tiling_w, 0.0);
    assert_eq!(cfg.envelope_profile, crate::envelope::ENVELOPE_PROFILE_DEFAULT);
    assert_eq!(cfg.envelope_tiling_value_w, 0.0);
    assert_eq!(cfg.envelope_projection_mode, 0);
}

/// Promotion 2026-09-04: der Projektions-Modus ist Spec-Feld; ein Wert
/// jenseits von `PROJECTION_MODE_MAX` wird abgelehnt (seit K3-P2, 2026-09-05,
/// ist 4 gueltig -- geprueft wird `MAX + 1`), und 4 wird angenommen.
#[test]
fn search_config_from_spec_file_rejects_projection_mode_out_of_range() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_projmode_{}.json", std::process::id()));
    let too_big = crate::envelope::PROJECTION_MODE_MAX + 1;
    std::fs::write(&path, format!(r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": {too_big}, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv1"}}"#)).unwrap();
    let result = SearchConfig::from_spec_file(path.to_str().unwrap());
    std::fs::remove_file(&path).ok();
    assert!(result.expect_err("Modus jenseits MAX muss scheitern").contains("envelope_projection_mode"));
    // K3-P2: Modus 4 ist gueltig und landet unveraendert in der Config.
    std::fs::write(&path, r#"{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 4, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv1"}"#).unwrap();
    let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("Modus 4 (K3-P2) ist gueltig");
    std::fs::remove_file(&path).ok();
    assert_eq!(cfg.envelope_projection_mode, 4);
}

/// K3 par.8.15 Teil B: `envelope_hull_form` ist Pflichtfeld und nur 1
/// (Dreieck) oder 2 (plus zweite Zelle der Zeile 6) gueltig.
#[test]
fn search_config_from_spec_file_validates_envelope_hull_form() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_hullform_{}.json", std::process::id()));
    let spec = |form: &str| {
        format!(
            r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0{form}, "special_row6_w": 0.0, "heuristik_variante": "hv1"}}"#
        )
    };
    // Fehlt ganz -> Pflichtfeld-Fehler.
    std::fs::write(&path, spec("")).unwrap();
    let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
        .expect_err("Spec ohne envelope_hull_form muss scheitern");
    assert!(msg.contains("envelope_hull_form"), "{msg}");
    // 0 und MAX + 1 sind ungueltig.
    for bad in [0u8, crate::envelope::HULL_FORM_MAX + 1] {
        std::fs::write(&path, spec(format!(", \"envelope_hull_form\": {bad}").as_str())).unwrap();
        let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect_err("Form ausserhalb 1..2 muss scheitern");
        assert!(msg.contains("envelope_hull_form"), "{msg}");
    }
    // 1 und 2 kommen unveraendert an.
    for good in [1u8, 2u8] {
        std::fs::write(&path, spec(format!(", \"envelope_hull_form\": {good}").as_str())).unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("1 und 2 sind gueltig");
        assert_eq!(cfg.envelope_hull_form, good);
    }
    std::fs::remove_file(&path).ok();
}

/// A3 (`PREREG_code_cleanup_closeout.md` par.3 Punkt 3): `score_utility_b`
/// ist Pflichtfeld UND muss `> 0` sein -- `b = 0` macht den Utility-Term
/// zur Vorzeichenfunktion (NaN bei `x == x0`), `b < 0` dreht sein
/// Vorzeichen. Aufbau wie
/// `search_config_from_spec_file_validates_envelope_hull_form`.
#[test]
fn search_config_from_spec_file_validates_score_utility_b() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_scoreb_{}.json", std::process::id()));
    let spec = |b: &str| {
        format!(
            r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": {b}, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv1"}}"#
        )
    };
    for bad in ["0.0", "-1.0"] {
        std::fs::write(&path, spec(bad)).unwrap();
        let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect_err("score_utility_b <= 0 muss scheitern");
        assert!(msg.contains("score_utility_b"), "{msg}");
    }
    // Der Default-Wert der lebenden Specs kommt unveraendert an.
    std::fs::write(&path, spec("20.0")).unwrap();
    let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("20 ist gueltig");
    assert_eq!(cfg.score_utility_b, SCORE_UTILITY_B_DEFAULT);
    std::fs::remove_file(&path).ok();
}

/// A3, Env-Haelfte: der Env-Weg darf keinen Prozess stuerzen und faellt
/// auf den Default zurueck. Geprueft wird die REINE Funktion (kein
/// `std::env::set_var`, das gegen parallel laufende Tests racet).
#[test]
fn sanitized_score_utility_b_falls_back_on_non_positive() {
    assert_eq!(sanitized_score_utility_b(20.0), 20.0);
    assert_eq!(sanitized_score_utility_b(0.5), 0.5);
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            sanitized_score_utility_b(bad),
            SCORE_UTILITY_B_DEFAULT,
            "{bad} muss auf den Default zurueckfallen"
        );
    }
}

/// A1 (`PREREG_code_cleanup_closeout.md` par.3 Punkt 1): der Zaehler der
/// Netz-Auswertungsfehler laesst sich zuruecksetzen und zaehlt jeden
/// gemeldeten Fehlschlag. Ein Netz-Mock existiert in diesem Testmodul
/// nicht (die Netz-Tests laden echte ONNX-Artefakte, siehe
/// `MOSAIC_FROZEN_STATES_JSON`-Tests), darum wird die Meldefunktion
/// direkt gerufen -- genau das tun die elf `unwrap_or_else`-Stellen.
/// Geprueft wird die DIFFERENZ, nicht der Absolutwert: der Zaehler ist
/// prozessweit und `cargo test` laeuft mehrfaedig.
#[test]
fn net_eval_failure_counter_counts_and_resets() {
    reset_net_eval_failures();
    let before = net_eval_failures();
    note_net_eval_failure();
    note_net_eval_failure();
    let after = net_eval_failures();
    assert!(
        after >= before + 2,
        "zwei gemeldete Fehlschlaege muessen den Zaehler um mindestens 2 heben ({before} -> {after})"
    );
}

/// K5 par.9: `special_row6_w` ist Pflichtfeld, muss `>= 0` sein und
/// kommt unveraendert an.
#[test]
fn search_config_from_spec_file_validates_special_row6_w() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_row6_{}.json", std::process::id()));
    let spec = |row6: &str| {
        format!(
            r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0, "envelope_hull_form": 2{row6}, "heuristik_variante": "hv1"}}"#
        )
    };
    std::fs::write(&path, spec("")).unwrap();
    let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
        .expect_err("Spec ohne special_row6_w muss scheitern");
    assert!(msg.contains("special_row6_w"), "{msg}");
    std::fs::write(&path, spec(", \"special_row6_w\": -0.5")).unwrap();
    let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
        .expect_err("negatives Gewicht muss scheitern");
    assert!(msg.contains("special_row6_w"), "{msg}");
    std::fs::write(&path, spec(", \"special_row6_w\": 0.5")).unwrap();
    let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("0,5 ist gueltig");
    assert_eq!(cfg.special_row6_w, 0.5);
    std::fs::remove_file(&path).ok();
}

/// par.12c: `dead_cell_w` und `out_wild_w` sind die beiden OPTIONALEN
/// Spec-Felder -- fehlen sie, laedt die Spec mit Default 0 (so tragen die
/// eingefrorenen Artefakte und die lebenden `models/*.spec.json` sie
/// nicht, und der Such-Term ueberspringt ihren Zweig). Stehen sie drin,
/// kommen sie unveraendert an; negativ ist ein Fehler.
#[test]
fn search_config_from_spec_file_takes_cell_knobs_as_optional_fields() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_cellknobs_{}.json", std::process::id()));
    let spec = |extra: &str| {
        format!(
            r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0{extra}, "heuristik_variante": "hv1"}}"#
        )
    };
    // Beide Felder fehlen: laedt, beide 0 (Bestandsverhalten).
    std::fs::write(&path, spec("")).unwrap();
    let cfg = SearchConfig::from_spec_file(path.to_str().unwrap())
        .expect("Spec ohne die beiden Zell-Knoepfe muss weiter laden");
    assert_eq!((cfg.dead_cell_w, cfg.out_wild_w), (0.0, 0.0));
    // Beide gesetzt: kommen unveraendert an.
    std::fs::write(&path, spec(", \"dead_cell_w\": 1.0, \"out_wild_w\": 0.5")).unwrap();
    let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("gueltige Werte");
    assert_eq!((cfg.dead_cell_w, cfg.out_wild_w), (1.0, 0.5));
    // Negativ ist ein Fehler, je Feld.
    for bad in ["dead_cell_w", "out_wild_w"] {
        std::fs::write(&path, spec(format!(", \"{bad}\": -0.25").as_str())).unwrap();
        let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect_err("negatives Gewicht muss scheitern");
        assert!(msg.contains(bad), "{msg}");
    }
    std::fs::remove_file(&path).ok();
}

/// K4 (`PREREG_round_estimate_leaf_term.md` par.3/par.6a): `round_est_c`
/// und `round_est_b_profile` sind OPTIONALE Spec-Felder -- fehlen sie,
/// laedt die Spec mit C = 0 und dem gemessenen Default-Profil (so tragen
/// die eingefrorenen Artefakte und die lebenden `models/*.spec.json` sie
/// nicht, und der Blatt-Term ueberspringt seinen Zweig). Stehen sie drin,
/// kommen sie unveraendert an; negatives C und ein Nenner <= 0 sind
/// Fehler, eine falsche Profillaenge auch.
#[test]
fn search_config_from_spec_file_takes_round_estimate_knobs_as_optional_fields() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_roundest_{}.json", std::process::id()));
    let spec = |extra: &str| {
        format!(
            r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0{extra}, "heuristik_variante": "hv1"}}"#
        )
    };
    // Beide Felder fehlen: laedt, C = 0 und gemessenes Default-Profil.
    std::fs::write(&path, spec("")).unwrap();
    let cfg = SearchConfig::from_spec_file(path.to_str().unwrap())
        .expect("Spec ohne die K4-Felder muss weiter laden");
    assert_eq!(cfg.round_est_c, 0.0);
    assert_eq!(cfg.round_est_b_profile, ROUND_EST_B_PROFILE_DEFAULT);
    // Beide gesetzt: kommen unveraendert an.
    std::fs::write(
        &path,
        spec(", \"round_est_c\": 0.5, \"round_est_b_profile\": [4.0, 9.0, 11.0, 13.0]"),
    )
    .unwrap();
    let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("gueltige Werte");
    assert_eq!(cfg.round_est_c, 0.5);
    assert_eq!(cfg.round_est_b_profile, [4.0, 9.0, 11.0, 13.0]);
    // Negatives C ist ein Fehler.
    std::fs::write(&path, spec(", \"round_est_c\": -0.25")).unwrap();
    let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
        .expect_err("negatives C muss scheitern");
    assert!(msg.contains("round_est_c"), "{msg}");
    // Nenner 0 und negativer Nenner sind Fehler (tanh-Nenner).
    for bad in ["[3.0, 8.0, 0.0, 12.0]", "[3.0, -8.0, 10.0, 12.0]"] {
        std::fs::write(&path, spec(&format!(", \"round_est_b_profile\": {bad}"))).unwrap();
        let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect_err("Nenner <= 0 muss scheitern");
        assert!(msg.contains("round_est_b_profile"), "{msg}");
    }
    // Falsche Laenge ist ein Fehler (genau vier Zahlen, Runde 1..4).
    std::fs::write(&path, spec(", \"round_est_b_profile\": [3.0, 8.0, 10.0]")).unwrap();
    let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
        .expect_err("drei Zahlen muessen scheitern");
    assert!(msg.contains("genau 4 Zahlen"), "{msg}");
    std::fs::remove_file(&path).ok();
}

/// `PREREG_moon_stack_order.md` par.4: `moon_order_variants` ist ein
/// OPTIONALES Spec-Feld -- mit dem Unterschied zu allen Nachbarn, dass
/// der Default `1` ist und nicht `0`. Die Zusage, die dieser Test haelt:
/// die EINGEFRORENEN Artefakt-Specs tragen das Feld nicht und muessen
/// weiter laden UND weiter den Fan-out fahren -- ein fehlendes Feld, das
/// auf `0` fiele, wuerde jede Elo-Kante gegen ein Artefakt still auf ein
/// anderes Suchverhalten umstellen. Erlaubt sind nur 0 und 1.
#[test]
fn search_config_from_spec_file_takes_moon_order_variants_as_optional_field() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_moonorder_{}.json", std::process::id()));
    let spec = |extra: &str| {
        format!(
            r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0{extra}, "heuristik_variante": "hv1"}}"#
        )
    };
    std::fs::write(&path, spec("")).unwrap();
    let cfg = SearchConfig::from_spec_file(path.to_str().unwrap())
        .expect("Spec ohne moon_order_variants muss weiter laden");
    assert_eq!(
        cfg.moon_order_variants, MOON_ORDER_VARIANTS_DEFAULT,
        "fehlendes Feld muss den BESTAND (Fan-out an) ergeben, nicht 0"
    );
    assert_eq!(MOON_ORDER_VARIANTS_DEFAULT, 1);
    // par.9: `2` (Nachsuche statt Fan-out) ist seit 2026-09-14 gueltig.
    for want in [0u8, 1, 2] {
        std::fs::write(&path, spec(&format!(", \"moon_order_variants\": {want}"))).unwrap();
        let cfg =
            SearchConfig::from_spec_file(path.to_str().unwrap()).expect("gueltiger Wert");
        assert_eq!(cfg.moon_order_variants, want);
    }
    for bad in ["3", "-1", "0.5"] {
        std::fs::write(&path, spec(&format!(", \"moon_order_variants\": {bad}"))).unwrap();
        let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect_err("ungueltiger Wert muss scheitern");
        assert!(msg.contains("moon_order_variants"), "{msg}");
    }
    std::fs::remove_file(&path).ok();
}

/// `PREREG_moon_stack_order.md` par.4, Env-Haelfte: ungesetzt und
/// ungueltig ergeben beide den BESTAND (`1`), gesetzte `0`/`1` kommen an.
/// Kein Panik-Pfad -- gleiche Disziplin wie [`read_f64_env`]. Der Lock
/// haelt den Zugriff auf die echte Variable gegen parallele Tests.
#[test]
fn read_moon_order_variants_env_defaults_to_fan_out_and_rejects_invalid() {
    let _guard = SEARCH_CONFIG_ENV_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let name = "MOSAIC_MOON_ORDER_VARIANTS";
    let prev = std::env::var(name).ok();
    std::env::remove_var(name);
    assert_eq!(read_moon_order_variants_env(), MOON_ORDER_VARIANTS_DEFAULT);
    // par.9: `2` (Nachsuche statt Fan-out) ist seit 2026-09-14 gueltig.
    for want in [0u8, 1, 2] {
        std::env::set_var(name, want.to_string());
        assert_eq!(read_moon_order_variants_env(), want);
    }
    for bad in ["3", "255", "-1", "1.5", "nein", "", "   "] {
        std::env::set_var(name, bad);
        assert_eq!(
            read_moon_order_variants_env(),
            MOON_ORDER_VARIANTS_DEFAULT,
            "{bad:?} muss auf den Bestand zurueckfallen, ohne zu paniken"
        );
    }
    match prev {
        Some(v) => std::env::set_var(name, v),
        None => std::env::remove_var(name),
    }
}

/// `PREREG_moon_stack_order.md` par.4: bei `moon_order_variants == 0`
/// entsteht je Basis-Aktion GENAU EIN Kandidat, und die Kandidatenliste
/// ist Aktion fuer Aktion die von `game::drafting_actions` -- also die
/// kanonische Restreihenfolge, die auch der Heuristik-Pfad spielt
/// (`validation.rs::generate_valid_moves`). `skip_cutoff = true`, damit
/// der POLICY_MASS_CUTOFF die Liste nicht zusaetzlich kappt und der Test
/// wirklich ueber die Fan-out-Frage entscheidet.
#[test]
fn build_untried_actions_moon_order_variants_off_yields_canonical_order_only() {
    let mut rng = StdRng::seed_from_u64(42);
    let state = setup_new_game(names(), 0, &mut rng);
    let logits = vec![0.1f32; NUM_ACTIONS];
    let moon_scores = [1.0f32, 0.5, -0.5, 2.0, 0.0];

    let (acts_off, n_base) = build_untried_actions(&state, &logits, &moon_scores, true, 0);
    assert_eq!(
        acts_off.len(),
        n_base,
        "bei variants=0 darf kein einziger Zug aufgefaechert werden"
    );
    let canonical = crate::game::drafting_actions(&state);
    assert_eq!(canonical.len(), n_base);
    for a in &canonical {
        assert!(
            acts_off.iter().any(|(x, _)| x == a),
            "kanonische Aktion fehlt in der Kandidatenliste: {a:?}"
        );
    }

    // Gegenprobe auf demselben Zustand: der BESTAND faechert auf. Ohne
    // diesen Teil koennte der Test auch gruen sein, weil es gar nichts
    // aufzufaechern gibt.
    let (acts_on, n_base_on) =
        build_untried_actions(&state, &logits, &moon_scores, true, MOON_ORDER_VARIANTS_DEFAULT);
    assert_eq!(n_base_on, n_base);
    // Gleiche Vorbedingung wie in
    // `build_untried_actions_priors_reach_cutoff_and_expand_moon_orders`:
    // es muss ueberhaupt etwas zum Auffaechern geben.
    let has_multi_order = state.factories.iter().any(|f| {
        f.sun_colors().iter().any(|&c| f.sun_tiles.iter().filter(|&&t| t != c).count() >= 2)
    });
    if has_multi_order {
        assert!(
            acts_on.len() > acts_off.len(),
            "Bestand (variants=1) muss mehr Kandidaten liefern als variants=0: {} vs {}",
            acts_on.len(),
            acts_off.len()
        );
    }
}

/// `PREREG_moon_stack_order.md` par.4, Default-Zusage: der ungesetzte
/// Knopf und der ausdrueckliche Wert `1` liefern DIESELBE Kandidatenliste
/// samt Priors -- und diese Liste behaelt die volle Basis-Masse (die
/// Aufteilung ueber die Permutationen erzeugt und verliert nichts).
#[test]
fn build_untried_actions_moon_order_variants_default_is_the_fan_out_bestand() {
    let mut rng = StdRng::seed_from_u64(7);
    let state = setup_new_game(names(), 0, &mut rng);
    let logits: Vec<f32> = (0..NUM_ACTIONS).map(|i| (i % 13) as f32 * 0.07).collect();
    let moon_scores = [0.3f32, -1.2, 0.8, 0.0, 1.9];

    let (acts_default, n_default) =
        build_untried_actions(&state, &logits, &moon_scores, true, MOON_ORDER_VARIANTS_DEFAULT);
    let (acts_one, n_one) = build_untried_actions(&state, &logits, &moon_scores, true, 1);
    assert_eq!(n_default, n_one);
    assert_eq!(acts_default.len(), acts_one.len());
    for ((a, pa), (b, pb)) in acts_default.iter().zip(acts_one.iter()) {
        assert_eq!(a, b);
        assert_eq!(pa.to_bits(), pb.to_bits(), "Priors muessen bitgleich sein");
    }

    // Masse-Erhaltung gegen den ausgeschalteten Fan-out: dieselbe
    // Gesamtmasse, nur anders verteilt.
    let (acts_off, _) = build_untried_actions(&state, &logits, &moon_scores, true, 0);
    let sum_on: f64 = acts_default.iter().map(|(_, p)| *p as f64).sum();
    let sum_off: f64 = acts_off.iter().map(|(_, p)| *p as f64).sum();
    assert!(
        (sum_on - sum_off).abs() < 1e-4,
        "Prior-Gesamtmasse muss gleich bleiben: an {sum_on}, aus {sum_off}"
    );
}

// ── Stufe 3: Nachsuche statt Fan-out (PREREG_moon_stack_order.md par.9) ──

/// Ein `SmallFactorySun`-Zug aus der Kandidatenliste von `state`, bei dem
/// es ueberhaupt etwas zu entscheiden gibt (mindestens ZWEI eindeutige
/// Reihenfolgen der Reststeine). `None`, wenn der Aufbau keinen hergibt.
fn some_multi_order_sun_move(state: &GameState) -> Option<Move> {
    crate::game::drafting_actions(state).into_iter().find_map(|a| match a {
        Action::Stone(m)
            if m.take.source == TakeSource::SmallFactorySun
                && unique_moon_orders(&m.take.moon_order).len() >= 2 =>
        {
            Some(m)
        }
        _ => None,
    })
}

/// Ein Startaufbau, der GARANTIERT einen mehrdeutigen Sonnenzug enthaelt
/// -- sonst waeren die Stufe-3-Tests still leer (die Fabrikbefuellung ist
/// zufaellig; bei einem einzigen festen Seed haengt es am Wuerfel, ob es
/// ueberhaupt etwas zu entscheiden gibt).
fn state_with_multi_order_sun_move(first_seed: u64) -> (GameState, Move) {
    for offset in 0..64u64 {
        let mut rng = StdRng::seed_from_u64(first_seed + offset);
        let mut state = setup_new_game(names(), 0, &mut rng);
        // `setup_new_game` laesst beide Startkuppeln offen
        // (`state.rs:519`), und `game.rs::apply_drafting` prallt daran
        // hart ab. Die Handregel aufloesen, sonst ist jeder
        // Kandidaten-Folgezustand ein `Err` -- gleicher Handgriff wie in
        // [`search_start_placement`] fuer die zweite Setzung.
        // ZWEI Durchlaeufe, und das ist kein Schoenheitsfehler: die
        // Startsetzung hat eine Reihenfolgeregel -- der Nicht-Startspieler
        // legt zuerst (`game.rs:586-589`, sonst `Err`). Ein einzelner
        // Durchlauf von Spieler 0 aufwaerts scheitert deshalb still, sobald
        // Spieler 0 der Startspieler ist; `start_tile_pending` bleibt
        // stehen, der Seed wird verworfen, und nach 64 Versuchen sieht es
        // aus wie ein Befund ueber das Spiel statt wie ein Bug im Helfer.
        for _ in 0..2 {
            for pi in 0..state.players.len() {
                if state.players[pi].start_tile_pending {
                    if let Some((t, r, c, rot)) =
                        crate::self_play::choose_start_placement(&state, pi)
                    {
                        let _ = crate::game::apply_start_placement(&mut state, pi, t, r, c, rot);
                    }
                }
            }
        }
        if state.players.iter().any(|p| p.start_tile_pending) {
            continue;
        }
        if let Some(m) = some_multi_order_sun_move(&state) {
            return (state, m);
        }
    }
    panic!("64 Startaufbauten ohne mehrdeutigen Sonnenzug -- das waere ein Befund, kein Zufall");
}

/// par.9, Kern der Bauform: bei `moon_order_variants == 2` faechert die
/// ZUGAUSWAHL nicht auf -- die Kandidatenliste ist Aktion fuer Aktion und
/// Prior fuer Prior GENAU die von `0`. Nur so misst der spaetere A/B
/// "2 gegen 0" die Reihenfolge allein, ohne Verdraengung im
/// Wurzelfenster.
#[test]
fn build_untried_actions_moon_order_post_search_does_not_fan_out() {
    let (state, _m) = state_with_multi_order_sun_move(11);
    let logits: Vec<f32> = (0..NUM_ACTIONS).map(|i| (i % 17) as f32 * 0.05).collect();
    let moon_scores = [0.9f32, -0.4, 1.7, 0.2, -1.1];

    let (acts_zero, n_zero) = build_untried_actions(&state, &logits, &moon_scores, true, 0);
    let (acts_two, n_two) = build_untried_actions(
        &state,
        &logits,
        &moon_scores,
        true,
        MOON_ORDER_VARIANTS_POST_SEARCH,
    );
    assert_eq!(n_two, n_zero);
    assert_eq!(
        acts_two.len(),
        acts_zero.len(),
        "Wert 2 darf genau so wenig auffaechern wie Wert 0"
    );
    for ((a, pa), (b, pb)) in acts_two.iter().zip(acts_zero.iter()) {
        assert_eq!(a, b);
        assert_eq!(pa.to_bits(), pb.to_bits(), "Priors muessen bitgleich sein");
    }

    // Gegenprobe, damit der Test nicht gruen ist, weil es nichts
    // aufzufaechern gibt: der Bestand (1) liefert auf DEMSELBEN Zustand
    // mehr Kandidaten.
    let (acts_one, _) =
        build_untried_actions(&state, &logits, &moon_scores, true, MOON_ORDER_VARIANTS_DEFAULT);
    assert!(
        acts_one.len() > acts_zero.len(),
        "Bestand (1) muss auffaechern: {} gegen {}",
        acts_one.len(),
        acts_zero.len()
    );
}

/// par.9, Auflage "Bitidentitaet bei 0 und 1": das Tor der Nachsuche ist
/// AUSSCHLIESSLICH bei Wert 2 offen. Es ist eine eigene reine Funktion,
/// damit genau diese Zusage ohne Netz pruefbar ist -- ist es zu, zieht
/// [`moon_order_post_search`] weder eine Zufallszahl noch ruft es das
/// Netz.
#[test]
fn moon_order_post_search_gate_opens_only_for_value_two() {
    let (_state, m) = state_with_multi_order_sun_move(23);
    let act = Action::Stone(m.clone());

    for v in [0u8, MOON_ORDER_VARIANTS_DEFAULT] {
        let cfg = SearchConfig { moon_order_variants: v, ..search_config_off() };
        assert!(
            !moon_order_post_search_applies(&cfg, Some(&act)),
            "Wert {v} darf die Nachsuche nicht betreten"
        );
    }
    let cfg2 = SearchConfig {
        moon_order_variants: MOON_ORDER_VARIANTS_POST_SEARCH,
        ..search_config_off()
    };
    assert!(moon_order_post_search_applies(&cfg2, Some(&act)));

    // Budget 0 schaltet sie ab, auch bei Wert 2.
    let cfg2_off = SearchConfig { moon_order_search_sims: 0, ..cfg2 };
    assert!(!moon_order_post_search_applies(&cfg2_off, Some(&act)));

    // Keine Aktion und ein Zug ohne Reihenfolge-Entscheid bleiben aussen
    // vor -- dieselbe Bedingung wie der Fan-out.
    assert!(!moon_order_post_search_applies(&cfg2, None));
    let mut single = m;
    single.take.moon_order.truncate(1);
    assert!(!moon_order_post_search_applies(&cfg2, Some(&Action::Stone(single))));
}

/// par.11 Weg C3: der Skalenfaktor faellt mit der Restlaenge der Runde und
/// ist an beiden Raendern geklammert.
///
/// Getestet wird die reine Rechnung, nicht die Suche: `0,5 + r/21` auf
/// `[0,5; 1,5]`. Die obere Klammer ist keine Kosmetik -- die grosse Fabrik
/// nimmt ueber die Runde Reste auf, `r` kann die Anfangskapazitaet also
/// ueberschreiten.
#[test]
fn moon_order_scale_factor_falls_with_the_round_and_is_clamped() {
    let f = |r: usize| (0.5 + r as f64 / MOON_ORDER_ROUND_CAPACITY as f64).clamp(0.5, 1.5);
    assert_eq!(MOON_ORDER_ROUND_CAPACITY, 21, "4 x 4 + 5 laut state.rs");
    // Rundenbeginn: volle Kapazitaet -> Faktor 1,5 (Obergrenze exakt erreicht).
    assert!((f(21) - 1.5).abs() < 1e-12);
    // Rundenende: nichts mehr da -> Untergrenze.
    assert!((f(0) - 0.5).abs() < 1e-12);
    // Monoton fallend ueber die Runde.
    let mut vorher = f(21);
    for r in (0..21).rev() {
        let jetzt = f(r);
        assert!(jetzt <= vorher, "Faktor muss mit r fallen: r={r}");
        vorher = jetzt;
    }
    // Ueber der Kapazitaet (Reste in der grossen Fabrik) bleibt es bei 1,5.
    assert!((f(40) - 1.5).abs() < 1e-12);
    // Mittelwert ueber die Runde liegt nahe 1 -- das ist die Zusage, dass
    // der A/B die VERTEILUNG misst und nicht die MENGE der Rechenzeit.
    let mittel: f64 = (0..=21).map(f).sum::<f64>() / 22.0;
    assert!((mittel - 1.0).abs() < 0.03, "Mittelwert {mittel} zu weit von 1");
}

/// par.9g: der Diagnose-Zaehler wird beim Auslesen ZURUECKGESETZT.
///
/// Das ist die tragende Eigenschaft, nicht das Zaehlen selbst: der Zaehler
/// ist thread-lokal und ein Worker spielt viele Partien hintereinander.
/// Ohne Reset wuerde die Zeile einer Partie die Ausloesungen aller frueheren
/// mitzaehlen, und die Kennzahl "changed je Partie" waere um den Faktor der
/// bereits gespielten Partien zu gross -- ein stiller Messfehler genau der
/// Art, die `unified_game_loop` mit dem Verwerfen am Partieanfang zusaetzlich
/// absichert.
#[test]
fn moon_order_diagnostics_reset_on_read() {
    // Startwert kann von anderen Tests desselben Threads stammen: erst leeren.
    let _ = take_moon_order_diag();
    assert_eq!(take_moon_order_diag(), (0, 0), "nach dem Leeren muss (0,0) stehen");

    MOON_ORDER_DIAG.with(|c| c.set((7, 3)));
    assert_eq!(take_moon_order_diag(), (7, 3), "der gesetzte Stand kommt zurueck");
    assert_eq!(take_moon_order_diag(), (0, 0), "und ist danach verbraucht");
}

/// par.9, Kern der Nachsuche: sie waehlt TATSAECHLICH eine Reihenfolge,
/// und zwar die mit dem KLEINSTEN Wert des Folgezustands (der Wert gilt
/// aus Sicht des Gegners, der dort am Zug ist). Der Bewerter ist hier
/// eingesetzt statt gelernt -- er bevorzugt die Reihenfolge, deren
/// OBERSTER Stein (letztes Element, `factory.rs::place_on_moon`
/// "letzter = oben") eine bestimmte Farbe hat.
#[test]
fn choose_moon_order_with_picks_the_order_the_evaluator_prefers() {
    let (state, m) = state_with_multi_order_sun_move(5);
    let variants = unique_moon_orders(&m.take.moon_order);
    assert!(variants.len() >= 2);
    // Gleichverteilter Prior: die Wahl haengt dann NUR am Bewerter.
    let flat = [0f32; 5];

    // Jede der vorhandenen Ziel-Oberflaechen muss erreichbar sein.
    let mut tops: Vec<TileColor> = Vec::new();
    for seq in &variants {
        let top = *seq.last().expect("Variante ist nie leer");
        if !tops.contains(&top) {
            tops.push(top);
        }
    }
    assert!(tops.len() >= 2, "die Varianten muessen verschiedene Oberste haben");

    for want_top in tops {
        let chosen = choose_moon_order_with(&state, &m, &flat, |next, _rank| {
            // Der Folgezustand traegt den frisch gelegten Stapel in der
            // Fabrik des Zugs -- liegt `want_top` oben, ist der Wert
            // niedrig (= gut fuer uns, schlecht fuer den Gegner).
            let fid = m.take.factory_id.expect("kleiner Sonnenzug hat eine factory_id");
            let f = next
                .factories
                .iter()
                .find(|f| f.factory_id == fid)
                .expect("Fabrik muss im Folgezustand existieren");
            let top = f.moon_stacks.last().and_then(|s| s.last()).copied();
            Some(if top == Some(want_top) { 0.1 } else { 0.9 })
        })
        .expect("bei zwei eindeutigen Reihenfolgen muss eine gewaehlt werden");
        assert_eq!(
            chosen.last().copied(),
            Some(want_top),
            "die Nachsuche muss die vom Bewerter bevorzugte Reihenfolge nehmen"
        );
        // Multimengen-Treue: es wird nur UMGEORDNET, nichts ersetzt.
        let mut a: Vec<&str> = chosen.iter().map(|c| c.value()).collect();
        let mut b: Vec<&str> = m.take.moon_order.iter().map(|c| c.value()).collect();
        a.sort_unstable();
        b.sort_unstable();
        assert_eq!(a, b);
    }

    // Bei Wertgleichheit entscheidet der Prior: gewaehlt wird die
    // Variante, die die Vorordnung nach vorn stellt (stabile Sortierung,
    // striktes `<` beim Vergleich).
    let want_on_tie = {
        // Dieselbe stabile Absteigend-Sortierung wie in
        // `choose_moon_order_with`; bei Gleichstand bleibt die
        // Ausgangsreihenfolge von `unique_moon_orders` erhalten.
        let mut v = variants.clone();
        v.sort_by(|a, b| {
            plackett_luce_prob(&flat, b)
                .partial_cmp(&plackett_luce_prob(&flat, a))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        v[0].clone()
    };
    let tie = choose_moon_order_with(&state, &m, &flat, |_next, _rank| Some(0.5))
        .expect("auch bei Gleichstand muss eine Reihenfolge herauskommen");
    assert_eq!(tie, want_on_tie);

    // Nicht bewertbar (alle `None`) -> keine Wahl, der Aufrufer behaelt
    // die kanonische Reihenfolge.
    assert!(choose_moon_order_with(&state, &m, &flat, |_next, _rank| None).is_none());
}

/// par.9: das Budget-Feld `moon_order_search_sims` ist OPTIONAL. Eine
/// eingefrorene Spec ohne das Feld muss weiter laden und denselben
/// Default tragen; `0` (Nachsuche aus) ist gueltig, Bruchzahlen und
/// negative Werte sind es nicht.
#[test]
fn search_config_from_spec_file_takes_moon_order_search_sims_as_optional_field() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_moonsims_{}.json", std::process::id()));
    let spec = |extra: &str| {
        format!(
            r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0{extra}, "heuristik_variante": "hv1"}}"#
        )
    };
    std::fs::write(&path, spec("")).unwrap();
    let cfg = SearchConfig::from_spec_file(path.to_str().unwrap())
        .expect("Spec ohne moon_order_search_sims muss weiter laden");
    assert_eq!(cfg.moon_order_search_sims, MOON_ORDER_SEARCH_SIMS_DEFAULT);
    assert_eq!(MOON_ORDER_SEARCH_SIMS_DEFAULT, 256);
    for want in [0u32, 1, 64, 256, 1000] {
        std::fs::write(&path, spec(&format!(", \"moon_order_search_sims\": {want}"))).unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("gueltiges Budget");
        assert_eq!(cfg.moon_order_search_sims, want);
    }
    for bad in ["-1", "0.5", "1000000"] {
        std::fs::write(&path, spec(&format!(", \"moon_order_search_sims\": {bad}"))).unwrap();
        let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect_err("ungueltiges Budget muss scheitern");
        assert!(msg.contains("moon_order_search_sims"), "{msg}");
    }
    std::fs::remove_file(&path).ok();
}

/// par.9, Env-Haelfte des Budgets: ungesetzt, leer und ungueltig ergeben
/// alle den Default, gueltige Zahlen kommen an. Kein Panik-Pfad.
#[test]
fn read_moon_order_search_sims_env_defaults_and_rejects_invalid() {
    let _guard = SEARCH_CONFIG_ENV_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let name = "MOSAIC_MOON_ORDER_SEARCH_SIMS";
    let prev = std::env::var(name).ok();
    std::env::remove_var(name);
    assert_eq!(read_moon_order_search_sims_env(), MOON_ORDER_SEARCH_SIMS_DEFAULT);
    for want in [0u32, 32, 256, 4096] {
        std::env::set_var(name, want.to_string());
        assert_eq!(read_moon_order_search_sims_env(), want);
    }
    for bad in ["-1", "1.5", "nein", "", "   "] {
        std::env::set_var(name, bad);
        assert_eq!(
            read_moon_order_search_sims_env(),
            MOON_ORDER_SEARCH_SIMS_DEFAULT,
            "{bad:?} muss auf den Default zurueckfallen, ohne zu paniken"
        );
    }
    match prev {
        Some(v) => std::env::set_var(name, v),
        None => std::env::remove_var(name),
    }
}

/// `PREREG_dome_return_order.md` par.4: `return_order_mode` ist ein
/// OPTIONALES Spec-Feld -- fehlt es, laedt die Spec mit Modus 0
/// (Ziehreihenfolge, bitidentisch zum Bestand). Steht es drin, kommt es
/// unveraendert an; alles ausserhalb 0..2 und jede gebrochene Zahl ist
/// ein Fehler.
#[test]
fn search_config_from_spec_file_takes_return_order_mode_as_optional_field() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_returnorder_{}.json", std::process::id()));
    let spec = |extra: &str| {
        format!(
            r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0{extra}, "heuristik_variante": "hv1"}}"#
        )
    };
    std::fs::write(&path, spec("")).unwrap();
    let cfg = SearchConfig::from_spec_file(path.to_str().unwrap())
        .expect("Spec ohne return_order_mode muss weiter laden");
    assert_eq!(cfg.return_order_mode, 0);
    for want in [0u8, 1, 2] {
        std::fs::write(&path, spec(&format!(", \"return_order_mode\": {want}"))).unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("gueltiger Modus");
        assert_eq!(cfg.return_order_mode, want);
    }
    for bad in ["3", "-1", "1.5"] {
        std::fs::write(&path, spec(&format!(", \"return_order_mode\": {bad}"))).unwrap();
        let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect_err("ungueltiger Modus muss scheitern");
        assert!(msg.contains("return_order_mode"), "{msg}");
    }
    std::fs::remove_file(&path).ok();
}

/// `PREREG_start_dome_choice.md` par.9c: `start_by_search` ist ein
/// OPTIONALES Spec-Feld. Die Zusage, die dieser Test haelt: die
/// EINGEFRORENEN Artefakt-Specs tragen es nicht und muessen weiter
/// laden -- sonst waere jede Elo-Kante gegen ein Artefakt tot. Erlaubt
/// sind nur 0 und 1.
#[test]
fn search_config_from_spec_file_takes_start_by_search_as_optional_field() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_startsearch_{}.json", std::process::id()));
    let spec = |extra: &str| {
        format!(
            r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0{extra}, "heuristik_variante": "hv1"}}"#
        )
    };
    std::fs::write(&path, spec("")).unwrap();
    let cfg = SearchConfig::from_spec_file(path.to_str().unwrap())
        .expect("Spec ohne start_by_search muss weiter laden");
    assert_eq!(cfg.start_by_search, 0, "fehlendes Feld = Handregel");
    for want in [0u8, 1] {
        std::fs::write(&path, spec(&format!(", \"start_by_search\": {want}"))).unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("gueltiger Wert");
        assert_eq!(cfg.start_by_search, want);
    }
    for bad in ["2", "-1", "0.5"] {
        std::fs::write(&path, spec(&format!(", \"start_by_search\": {bad}"))).unwrap();
        let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect_err("ungueltiger Wert muss scheitern");
        assert!(msg.contains("start_by_search"), "{msg}");
    }
    std::fs::remove_file(&path).ok();
}

/// Default-AUS: ungesetzt liefert der Knopf 0 (Handregel). Zusammen mit
/// `StartSearchParams::for_net` (self_play.rs) steht damit fest, dass
/// ohne gesetzten Knopf KEIN Suchpfad erreichbar ist.
#[test]
fn start_by_search_is_off_by_default() {
    assert_eq!(read_start_by_search_env(), 0);
}

/// Die beiden ID-Helfer der Startsetzung muessen EXAKT das liefern, was
/// `features::action_to_id` fuer dieselbe Aktion liefert -- sonst
/// zoegen Prior und Trainingsziel an verschiedenen Stellen des
/// 406er-Vektors. Gleiches Absicherungsmuster wie
/// `action_to_id_direct_matches_json_path_across_random_games`.
///
/// Die zweite Haelfte des Tests war der BEFUND, der die
/// `choose_dome_slot`-Form noetig machte: der Record-Schluessel
/// `"type": "dome"` fiel in `action_to_id` auf den Fallback 405, fuer
/// JEDEN Slot und JEDE Rotation gleich. Seit dem Waechter vom 2026-09-12
/// (features.rs: expliziter Zweig je Aktionstyp, harter Fehler statt
/// Rueckfall) bildet `"dome"` auf dieselben IDs ab wie
/// `choose_dome_slot`; der Test haelt jetzt diese Gleichheit fest.
#[test]
fn start_action_ids_match_action_to_id() {
    for d in 0..3usize {
        for r in 0..3usize {
            for c in 0..3usize {
                let via_json = action_to_id(&json!({
                    "type": "choose_dome_slot",
                    "display_index": d, "slot_row": r, "slot_col": c,
                }));
                assert_eq!(via_json, start_slot_action_id(d, r, c), "d={d} r={r} c={c}");
                assert!((328..=354).contains(&via_json));
            }
        }
    }
    for (i, rot) in [0u32, 90, 180, 270].iter().enumerate() {
        let via_json = action_to_id(&json!({"type": "choose_dome_rotation", "rotation": rot}));
        assert_eq!(via_json, start_rotation_action_id(*rot), "rot={rot}");
        assert_eq!(via_json, 391 + i);
    }
    // Historie (2026-09-12): `"dome"` hatte in `action_to_id` KEINEN Zweig
    // und fiel auf den Rueckfall 405 -- alle 27 Slot-Varianten auf EINER
    // ID, und zwar auf der von `dome_stack_peek`. Seit dem Waechter in
    // features.rs hat `"dome"` einen expliziten Zweig mit DERSELBEN
    // ID-Bildung wie `choose_dome_slot`; der Test haelt jetzt genau diese
    // Gleichheit fest (die `choose_dome_slot`-Form des Such-Records bleibt
    // richtig, sie ist nur nicht mehr die einzige, die trennt).
    let mut separated = std::collections::BTreeSet::new();
    for d in 0..3usize {
        for r in 0..3usize {
            for c in 0..3usize {
                let id = action_to_id(&json!({
                    "type": "dome", "is_start": true,
                    "display_index": d, "slot_row": r, "slot_col": c, "rotation": 90,
                }));
                assert_eq!(id, start_slot_action_id(d, r, c), "dome d={d} r={r} c={c}");
                separated.insert(id);
            }
        }
    }
    assert_eq!(
        separated.len(),
        27,
        "der Record-Schluessel 'dome' muss jeden (Platte, Slot) trennen -- 405 fuer alle war \
         der Defekt vom 2026-09-12"
    );
}

/// K4 par.3, reine Formel (Muster
/// `envelope::search_shift_is_zero_when_off_or_in_round_five_and_bounded_by_c`):
/// `C = 0` ergibt exakt 0, Runde 5 ergibt exakt 0, gleiche Schaetzer
/// ergeben exakt 0, der Betrag bleibt unter `C`, und der Seitentausch
/// dreht genau das Vorzeichen (Nullsumme per Konstruktion).
#[test]
fn round_estimate_shift_is_zero_when_off_or_in_round_five_and_bounded_by_c() {
    let p = ROUND_EST_B_PROFILE_DEFAULT;
    assert_eq!(round_estimate_shift_from(9.0, -3.0, 2, 0.0, &p), 0.0, "C = 0");
    assert_eq!(round_estimate_shift_from(9.0, -3.0, 5, 1.0, &p), 0.0, "Runde 5");
    assert_eq!(round_estimate_shift_from(9.0, -3.0, 6, 1.0, &p), 0.0, "jenseits Runde 5");
    assert_eq!(round_estimate_shift_from(4.0, 4.0, 3, 1.0, &p), 0.0, "E-Differenz 0");
    let s = round_estimate_shift_from(9.0, -3.0, 3, 0.2, &p);
    assert!(s > 0.0 && s < 0.2, "{s}");
    let mirrored = round_estimate_shift_from(-3.0, 9.0, 3, 0.2, &p);
    assert!((s + mirrored).abs() < 1e-12, "Antisymmetrie beim Seitentausch");
    // Die Skala ist RUNDENABHAENGIG (par.4: P90 waechst um Faktor 4 ueber
    // R1-R4) -- dieselbe Punktedifferenz wirkt frueh staerker als spaet.
    let r1 = round_estimate_shift_from(3.0, 0.0, 1, 1.0, &p);
    let r4 = round_estimate_shift_from(3.0, 0.0, 4, 1.0, &p);
    assert!(r1 > r4, "r1={r1} r4={r4}");
    assert_eq!(
        round_estimate_shift_from(3.0, 0.0, 0, 1.0, &p),
        r1,
        "Runde 0 wird wie Runde 1 gelesen"
    );
    // Exakte Formel je Runde, gegen die vier Werte aus par.4 Variante (a).
    for (round, b) in [(1u32, 3.0), (2, 8.0), (3, 10.0), (4, 12.0)] {
        let want = 0.5 * (6.0f64 / b).tanh();
        let got = round_estimate_shift_from(6.0, 0.0, round, 0.5, &p);
        assert!((got - want).abs() < 1e-12, "Runde {round}: {got} statt {want}");
    }
}

/// K4 am ZUSTAND: der Schaetzer je Seite ist genau der Rundenanteil aus
/// `mcts.rs::player_total` OHNE `scoring_progress` (par.3), mit dem
/// Vorzeichen, das `projected_unplaceable_penalty` selbst traegt; bei
/// `C = 0` liefert der Zustands-Einstieg exakt 0 (kein Rechenpfad).
#[test]
fn round_estimate_points_matches_player_total_parts_and_is_off_at_c_zero() {
    let mut rng = StdRng::seed_from_u64(20260912);
    let mut checked = 0;
    for gi in 0..8u64 {
        let Some(state) = random_drafting_state(gi, 15, &mut rng) else { continue };
        assert_eq!(
            round_estimate_shift_state(&state, 0.0, &ROUND_EST_B_PROFILE_DEFAULT),
            0.0,
            "Spiel {gi}: C = 0 muss exakt 0 ergeben"
        );
        for pi in 0..2usize {
            let p = &state.players[pi];
            let want = f64::from(
                crate::tiling_solver::solve_round_final_score(&state, pi) - p.score
                    + crate::round_end::projected_unplaceable_penalty(p),
            );
            assert!(
                (round_estimate_points(&state, pi) - want).abs() < 1e-12,
                "Spiel {gi}, Seite {pi}: Schaetzer weicht von der par.3-Formel ab"
            );
        }
        // Der Zustands-Einstieg verrechnet genau diese beiden Werte, in
        // dieser Reihenfolge, mit der Runde aus dem Zustand.
        let want = round_estimate_shift_from(
            round_estimate_points(&state, 0),
            round_estimate_points(&state, 1),
            state.round_number,
            0.3,
            &ROUND_EST_B_PROFILE_DEFAULT,
        );
        let got = round_estimate_shift_state(&state, 0.3, &ROUND_EST_B_PROFILE_DEFAULT);
        assert!((got - want).abs() < 1e-12, "Spiel {gi}: {got} statt {want}");
        checked += 1;
    }
    assert!(checked > 0, "kein Drafting-Zustand erzeugt -- Test darf nicht leer gruen sein");
}

/// K6 par.13.1, REINE Formel (Muster
/// `round_estimate_shift_is_zero_when_off_or_in_round_five_and_bounded_by_c`):
/// `w = 0` ergibt exakt 0 (Bau-Tor par.13.2 Punkt 1, Bitidentitaet bei 0),
/// gleicher Fortschritt ergibt exakt 0, der Seitentausch dreht genau das
/// Vorzeichen (NULLSUMME per Konstruktion, par.13.1), und die Norm ist
/// exakt 18.
#[test]
fn special_unlock_shift_is_zero_when_off_and_is_antisymmetric() {
    // (a) Aus heisst aus -- auch bei maximaler Fortschrittsdifferenz.
    assert_eq!(special_unlock_shift_from(36.0, 0.0, 0.0), 0.0, "w = 0");
    assert_eq!(special_unlock_shift_from(0.0, 36.0, 0.0), 0.0, "w = 0, andere Seite");
    // Gleicher Fortschritt: nichts zu verschieben.
    assert_eq!(special_unlock_shift_from(7.5, 7.5, 0.5), 0.0, "U-Differenz 0");
    // (c) Nullsumme: shift(ich) = -shift(gegner).
    let s = special_unlock_shift_from(12.0, 3.0, 0.5);
    let mirrored = special_unlock_shift_from(3.0, 12.0, 0.5);
    assert!(s > 0.0, "{s}");
    assert!((s + mirrored).abs() < 1e-12, "Antisymmetrie beim Seitentausch: {s} / {mirrored}");
    // Exakte Formel und Norm 18 (par.13.1): w * (u0 - u1) / 18.
    assert_eq!(SPECIAL_UNLOCK_NORM, 18.0);
    assert!((special_unlock_shift_from(18.0, 0.0, 1.0) - 1.0).abs() < 1e-12);
    for (u0, u1, w) in [(12.0, 3.0, 0.5), (2.0, 9.0, 0.25), (36.0, 0.0, 1.0)] {
        let want = w * (u0 - u1) / 18.0;
        let got = special_unlock_shift_from(u0, u1, w);
        assert!((got - want).abs() < 1e-12, "({u0}, {u1}, {w}): {got} statt {want}");
    }
}

/// K6 am ZUSTAND: der Fortschritt je Seite ist genau
/// `scoring::unlock_progress_beta` mit den AKTIVEN Wertungsplatten des
/// Zustands, und bei `w = 0` liefert der Zustands-Einstieg exakt 0 -- kein
/// Rechenpfad, kein Brettdurchlauf (Bau-Tor par.13.2 Punkt 1).
#[test]
fn special_unlock_shift_state_uses_board_progress_and_is_off_at_w_zero() {
    let mut rng = StdRng::seed_from_u64(20260917);
    let mut checked = 0;
    for gi in 0..8u64 {
        let Some(state) = random_drafting_state(gi, 15, &mut rng) else { continue };
        assert_eq!(
            special_unlock_shift_state(&state, 0.0, SPECIAL_UNLOCK_BETA_DEFAULT),
            0.0,
            "Spiel {gi}: w = 0 muss exakt 0 ergeben"
        );
        let want = special_unlock_shift_from(
            crate::scoring::unlock_progress_beta(
                &state.players[0], &state.scoring_tile_ids, SPECIAL_UNLOCK_BETA_DEFAULT,
            ),
            crate::scoring::unlock_progress_beta(
                &state.players[1], &state.scoring_tile_ids, SPECIAL_UNLOCK_BETA_DEFAULT,
            ),
            0.5,
        );
        let got = special_unlock_shift_state(&state, 0.5, SPECIAL_UNLOCK_BETA_DEFAULT);
        assert!((got - want).abs() < 1e-12, "Spiel {gi}: {got} statt {want}");
        // Nullsumme am Zustand: die Gegenseite bekommt exakt das Negative
        // (der Blattpfad rechnet `today_value[1] - shift`).
        let spiegel = special_unlock_shift_from(
            crate::scoring::unlock_progress_beta(
                &state.players[1], &state.scoring_tile_ids, SPECIAL_UNLOCK_BETA_DEFAULT,
            ),
            crate::scoring::unlock_progress_beta(
                &state.players[0], &state.scoring_tile_ids, SPECIAL_UNLOCK_BETA_DEFAULT,
            ),
            0.5,
        );
        assert!((got + spiegel).abs() < 1e-12, "Spiel {gi}: Nullsumme verletzt");
        checked += 1;
    }
    assert!(checked > 0, "kein Drafting-Zustand erzeugt -- Test darf nicht leer gruen sein");
    // Und der Knopf ist in der Nullkonfiguration aus (Default-Zusage).
    assert_eq!(search_config_off().special_unlock_w, 0.0);
    assert_eq!(search_config_off().special_unlock_beta, SPECIAL_UNLOCK_BETA_DEFAULT);
}

/// K6 (`PREREG_special_tile_yield.md` par.13.1): `special_unlock_w` und
/// `special_unlock_beta` sind OPTIONALE Spec-Felder -- fehlen sie, laedt
/// die Spec mit `w = 0` (Zweig unbetreten) und `beta = 2,0`. Stehen sie
/// drin, kommen sie unveraendert an; negative und nicht-numerische Werte
/// sind Fehler (Bau-Tor par.13.2 Punkt 1, Testauflage (d)).
#[test]
fn search_config_from_spec_file_takes_special_unlock_knobs_as_optional_fields() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_k6_{}.json", std::process::id()));
    let spec = |extra: &str| {
        format!(
            r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0{extra}, "heuristik_variante": "hv1"}}"#
        )
    };
    // Beide Felder fehlen: laedt, w = 0 und beta = Default.
    std::fs::write(&path, spec("")).unwrap();
    let cfg = SearchConfig::from_spec_file(path.to_str().unwrap())
        .expect("Spec ohne die K6-Felder muss weiter laden");
    assert_eq!(cfg.special_unlock_w, 0.0);
    assert_eq!(cfg.special_unlock_beta, SPECIAL_UNLOCK_BETA_DEFAULT);
    // Beide gesetzt: kommen unveraendert an.
    std::fs::write(&path, spec(", \"special_unlock_w\": 0.5, \"special_unlock_beta\": 1.5")).unwrap();
    let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("gueltige Werte");
    assert_eq!(cfg.special_unlock_w, 0.5);
    assert_eq!(cfg.special_unlock_beta, 1.5);
    // Nur `w` gesetzt: `beta` faellt auf den Default zurueck.
    std::fs::write(&path, spec(", \"special_unlock_w\": 0.25")).unwrap();
    let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("nur w gesetzt");
    assert_eq!(cfg.special_unlock_w, 0.25);
    assert_eq!(cfg.special_unlock_beta, SPECIAL_UNLOCK_BETA_DEFAULT);
    // Negative Werte sind Fehler (beide Felder).
    for bad in [", \"special_unlock_w\": -0.25", ", \"special_unlock_beta\": -1.0"] {
        std::fs::write(&path, spec(bad)).unwrap();
        let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect_err("negativer Wert muss scheitern");
        assert!(msg.contains("special_unlock"), "{msg}");
        assert!(msg.contains(">= 0"), "{msg}");
    }
    // Nicht-numerische Werte sind Fehler.
    for bad in [", \"special_unlock_w\": \"0.5\"", ", \"special_unlock_beta\": null"] {
        std::fs::write(&path, spec(bad)).unwrap();
        let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect_err("nicht-numerischer Wert muss scheitern");
        assert!(msg.contains("ist keine Zahl"), "{msg}");
    }
    std::fs::remove_file(&path).ok();
}

/// K3: das Profil muss genau fuenf Zahlen haben.
#[test]
fn search_config_from_spec_file_rejects_short_envelope_profile() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_k3profile_{}.json", std::process::id()));
    std::fs::write(&path, r#"{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.5], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv1"}"#).unwrap();
    let result = SearchConfig::from_spec_file(path.to_str().unwrap());
    std::fs::remove_file(&path).ok();
    let msg = result.expect_err("Profil mit 2 Zahlen muss scheitern");
    assert!(msg.contains("genau 5 Zahlen"), "{msg}");
}

/// K3-Knoepfe aus der Umgebung: Defaults (aus, aus, b01-Profil) und ein
/// gesetztes Profil.
#[test]
fn search_config_from_env_envelope_defaults_and_profile() {
    let _guard = SEARCH_CONFIG_ENV_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    for n in ["MOSAIC_ENVELOPE_SEARCH_C", "MOSAIC_ENVELOPE_TILING_W", "MOSAIC_ENVELOPE_PROFILE"] {
        std::env::remove_var(n);
    }
    let cfg = SearchConfig::from_env();
    assert_eq!(cfg.envelope_search_c, 0.0);
    assert_eq!(cfg.envelope_tiling_w, 0.0);
    assert_eq!(cfg.envelope_profile, crate::envelope::ENVELOPE_PROFILE_DEFAULT);
    std::env::set_var("MOSAIC_ENVELOPE_PROFILE", "1, 0.75, 0.5, 0.25, 0");
    assert_eq!(SearchConfig::from_env().envelope_profile, [1.0, 0.75, 0.5, 0.25, 0.0]);
    std::env::set_var("MOSAIC_ENVELOPE_PROFILE", "1,0.5");
    assert_eq!(read_envelope_profile_env(), crate::envelope::ENVELOPE_PROFILE_DEFAULT, "zu kurz -> Default");
    std::env::remove_var("MOSAIC_ENVELOPE_PROFILE");
}

/// K1: eine Spec OHNE die beiden Score-Utility-Felder wird abgelehnt
/// (Pflichtfeld-Regel, gleiche Zusage wie fuer `long_row_init_shaping_w`).
#[test]
fn search_config_from_spec_file_requires_score_utility_fields() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_k1missing_{}.json", std::process::id()));
    std::fs::write(&path, r#"{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "heuristik_variante": "hv1"}"#).unwrap();
    let result = SearchConfig::from_spec_file(path.to_str().unwrap());
    std::fs::remove_file(&path).ok();
    let msg = result.expect_err("Spec ohne score_utility_c muss scheitern");
    assert!(msg.contains("score_utility_c"), "Meldung muss das fehlende Feld nennen: {msg}");
}

/// K1-Knoepfe aus der Umgebung: Defaults `c = 0` (aus) und `b = 20`.
#[test]
fn search_config_from_env_score_utility_defaults() {
    let _guard = SEARCH_CONFIG_ENV_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    std::env::remove_var("MOSAIC_SCORE_UTILITY_C");
    std::env::remove_var("MOSAIC_SCORE_UTILITY_B");
    let cfg = SearchConfig::from_env();
    assert_eq!(cfg.score_utility_c, 0.0);
    assert_eq!(cfg.score_utility_b, SCORE_UTILITY_B_DEFAULT);
    assert_eq!(cfg.score_utility_root_margin, None);
}

/// K1-Knoepfe aus der Umgebung: gesetzte Werte kommen an (kein Cache).
#[test]
fn search_config_from_env_score_utility_reads_set_values() {
    let _guard = SEARCH_CONFIG_ENV_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let prev_c = std::env::var("MOSAIC_SCORE_UTILITY_C").ok();
    let prev_b = std::env::var("MOSAIC_SCORE_UTILITY_B").ok();
    std::env::set_var("MOSAIC_SCORE_UTILITY_C", "0.2");
    std::env::set_var("MOSAIC_SCORE_UTILITY_B", "10");
    let cfg = SearchConfig::from_env();
    assert_eq!(cfg.score_utility_c, 0.2);
    assert_eq!(cfg.score_utility_b, 10.0);
    for (name, prev) in [("MOSAIC_SCORE_UTILITY_C", prev_c), ("MOSAIC_SCORE_UTILITY_B", prev_b)] {
        match prev {
            Some(v) => std::env::set_var(name, v),
            None => std::env::remove_var(name),
        }
    }
}

/// K1 par.14.3, Paritaets-Gate Teil 1: `u(x0) = 0` (ein Blatt, das genau
/// die Wurzelerwartung haelt, behaelt exakt den heutigen Blattwert) und
/// Antisymmetrie um `x0`.
#[test]
fn score_utility_term_is_zero_at_root_margin_and_antisymmetric() {
    for x0 in [-30.0, 0.0, 12.5] {
        assert_eq!(score_utility_term(x0, x0, 0.2, 20.0), 0.0);
        for d in [0.5, 7.0, 30.0, 400.0] {
            let plus = score_utility_term(x0 + d, x0, 0.2, 20.0);
            let minus = score_utility_term(x0 - d, x0, 0.2, 20.0);
            assert!((plus + minus).abs() < 1e-12, "u({x0}+{d}) + u({x0}-{d}) = {}", plus + minus);
            assert!(plus > 0.0 && plus <= 0.2, "u in (0, c]: {plus}");
        }
    }
}

/// par.14.1, Zahlenbeispiel: +7 Punkte (eine Spalte) bei b = 20 und
/// c = 0,2 ergeben 0,043; +30 Punkte "0,127" -- exakt sind es 0,1251
/// (0,2 * 2/pi * atan(1,5)); die Prereg-Zahl ist gerundet, deshalb
/// Toleranz 0,002. Nie mehr als 0,2.
#[test]
fn score_utility_term_matches_prereg_examples() {
    let u7 = score_utility_term(7.0, 0.0, 0.2, 20.0);
    let u30 = score_utility_term(30.0, 0.0, 0.2, 20.0);
    let u_inf = score_utility_term(1.0e9, 0.0, 0.2, 20.0);
    assert!((u7 - 0.043).abs() < 0.001, "u(+7) = {u7}");
    assert!((u30 - 0.1251).abs() < 0.0005, "u(+30) = {u30}");
    assert!((u_inf - 0.2).abs() < 1e-6 && u_inf <= 0.2, "Saettigung bei c: {u_inf}");
}

/// Margen-Ruecktransformation: `50 * atanh(p)` je Kopf, Differenz in
/// Punkten; Klammerung bei |p| > 0,995 wird gemeldet; fehlender Kopf
/// ergibt `None`.
#[test]
fn score_margin_points_matches_points_to_pts_and_flags_clamp() {
    let (x, clamped) = score_margin_points(&[0.2], &[-0.1]).unwrap();
    let expect = 50.0 * (0.2f32 as f64).atanh() - 50.0 * (-0.1f32 as f64).atanh();
    assert!((x - expect).abs() < 1e-12, "{x} vs {expect}");
    assert!(!clamped);
    let (_, clamped) = score_margin_points(&[0.999], &[0.0]).unwrap();
    assert!(clamped, "|p| > m_max muss als geklammert zaehlen");
    assert_eq!(score_margin_points(&[0.2], &[]), None);
    assert_eq!(score_margin_points(&[], &[0.2]), None);
}

/// Paritaets-Gate Teil 2: `with_root_margin` bei `c == 0` ist die
/// unveraenderte Kopie (`x0` bleibt `None`); bei `c != 0` wird `x0` aus
/// dem Wurzel-Forecast gesetzt und auf Spieler-0-Perspektive gedreht.
#[test]
fn with_root_margin_is_identity_when_c_is_zero_and_flips_for_player_one() {
    let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
    root.points_forecast = Some(0.2);
    root.opp_points_forecast = Some(-0.1);
    let off = search_config_off();
    assert_eq!(with_root_margin(&off, &root), off);
    let on = SearchConfig { score_utility_c: 0.2, ..off };
    let (x_ego, _) = score_margin_points(&[0.2], &[-0.1]).unwrap();
    root.state.current_player = 0;
    assert_eq!(with_root_margin(&on, &root).score_utility_root_margin, Some(x_ego));
    root.state.current_player = 1;
    assert_eq!(with_root_margin(&on, &root).score_utility_root_margin, Some(-x_ego));
    root.opp_points_forecast = None;
    assert_eq!(with_root_margin(&on, &root).score_utility_root_margin, None, "ohne Kopf kein x0");
}

/// `apply_score_utility`: Nullsummen-Additiv, Perspektivdrehung fuer
/// Spieler 1, Klammerung auf [0, 1] mit Zaehlung; ohne `x0` unveraendert.
#[test]
fn apply_score_utility_is_zero_sum_perspective_aware_and_clamped() {
    let mut state = gumbel_test_node(0.0, 0, 0.0, 0).state;
    let cfg_no_x0 = SearchConfig { score_utility_c: 0.2, ..search_config_off() };
    assert_eq!(apply_score_utility([0.4, 0.6], &state, &[0.5], &[0.0], &cfg_no_x0), [0.4, 0.6]);
    let cfg = SearchConfig { score_utility_root_margin: Some(0.0), ..cfg_no_x0 };
    let (x, _) = score_margin_points(&[0.5], &[0.0]).unwrap();
    let u = score_utility_term(x, 0.0, 0.2, 20.0);
    assert!(u > 0.0);
    state.current_player = 0;
    let v0 = apply_score_utility([0.4, 0.6], &state, &[0.5], &[0.0], &cfg);
    assert!((v0[0] - (0.4 + u)).abs() < 1e-12 && (v0[1] - (0.6 - u)).abs() < 1e-12, "{v0:?}");
    state.current_player = 1;
    let v1 = apply_score_utility([0.4, 0.6], &state, &[0.5], &[0.0], &cfg);
    assert!((v1[0] - (0.4 - u)).abs() < 1e-12 && (v1[1] - (0.6 + u)).abs() < 1e-12, "{v1:?}");
    state.current_player = 0;
    let before = score_utility_stats();
    let vc = apply_score_utility([0.95, 0.05], &state, &[0.5], &[0.0], &cfg);
    assert_eq!(vc, [1.0, 0.0], "Klammerung auf [0, 1]");
    let after = score_utility_stats();
    assert_eq!(after.0 - before.0, 1);
    assert_eq!(after.2 - before.2, 1, "Einheits-Klammerung muss gezaehlt werden");
}

/// Ein unbekannter Variantenname ist ein harter Fehler, kein Rueckfall
/// auf `hv1`. Ein stiller Rueckfall saehe wie der gewollte Lauf aus und
/// waere der Bestandslauf -- genau der Messfehler vom 2026-08-26.
#[test]
fn search_config_from_spec_file_rejects_unknown_variant() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_badvariant_{}.json", std::process::id()));
    std::fs::write(&path, r#"{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv2_tippfehler"}"#).unwrap();
    let result = SearchConfig::from_spec_file(path.to_str().unwrap());
    assert!(result.is_err(), "unbekannte Variante muss abgewiesen werden");
    assert!(result.unwrap_err().contains("nicht mehr spielbar"));
    std::fs::remove_file(&path).ok();
}

/// Ein FEHLENDES Pflichtfeld ist ebenfalls ein Fehler -- eine Spec legt
/// das Verhalten VOLLSTAENDIG fest (Welle-1-Regel).
#[test]
fn search_config_from_spec_file_requires_variant_field() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_novariant_{}.json", std::process::id()));
    std::fs::write(&path, r#"{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0}"#).unwrap();
    let result = SearchConfig::from_spec_file(path.to_str().unwrap());
    assert!(result.is_err(), "fehlende heuristik_variante muss abgewiesen werden");
    std::fs::remove_file(&path).ok();
}

/// Abnahme (c): unbekanntes Feld ist ein harter Fehler (kein stilles
/// Ignorieren -- sonst maskiert ein Tippfehler eine ganze Messung).
#[test]
fn search_config_from_spec_file_rejects_unknown_field() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("mosaic_test_spec_unknown_field_{}.json", std::process::id()));
    std::fs::write(&path, r#"{"implicit_minimax_alpha": 0.2, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "tpyo_feld": 1.0}"#).unwrap();
    let result = SearchConfig::from_spec_file(path.to_str().unwrap());
    assert!(result.is_err(), "unbekanntes Feld muss einen Fehler ergeben, nicht still ignoriert werden");
    std::fs::remove_file(&path).ok();
}

/// Abnahme (c): fehlende Datei ist ein Fehler.
#[test]
fn search_config_from_spec_file_rejects_missing_file() {
    let result = SearchConfig::from_spec_file("does_not_exist_mosaic_spec_probe.json");
    assert!(result.is_err(), "fehlende Spec-Datei muss einen Fehler ergeben");
}

#[test]
fn root_completed_q_policy_pairs_each_action_with_its_own_probability() {
    // Wurzel mit einem besuchten Kind (Action::Pass) und zwei unbesuchten
    // Kandidaten (Action::DrawStackPeek, Action::ChooseDomeRotation(1)) --
    // prueft, dass `root_completed_q_policy` dieselben Zahlen wie
    // `improved_policy` liefert UND korrekt der jeweils richtigen Aktion
    // zuordnet (children zuerst, dann untried, wie `completed_q_per_candidate`).
    let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
    root.leaf_value = [0.4, 0.6];
    let mut child = gumbel_test_node(0.5, 3, 1.8, 1); // Q = 0.6
    child.action = Some(Action::Pass);
    let mut nodes = vec![root, child];
    nodes[0].children.push(1);
    nodes[0].untried.push((Action::DrawStackPeek, 0.3));
    nodes[0].untried.push((Action::ChooseDomeRotation(1), 0.2));

    let numeric = improved_policy(&nodes, 0);
    let paired = root_completed_q_policy(&nodes);
    assert_eq!(paired.len(), 3);

    let total: f64 = paired.iter().map(|(_, p)| p).sum();
    assert!((total - 1.0).abs() < 1e-9, "Policy muss zu 1.0 summieren, ist {total}");

    assert_eq!(paired[0].0, Action::Pass);
    assert!((paired[0].1 - numeric[0]).abs() < 1e-12);
    assert_eq!(paired[1].0, Action::DrawStackPeek);
    assert!((paired[1].1 - numeric[1]).abs() < 1e-12);
    assert_eq!(paired[2].0, Action::ChooseDomeRotation(1));
    assert!((paired[2].1 - numeric[2]).abs() < 1e-12);
}

#[test]
fn root_completed_q_raw_reports_own_q_for_visited_and_vmix_for_unvisited_in_policy_order() {
    // Task #35 (Ranking-Loss-Vorlauf): gleicher Baum wie im
    // `root_completed_q_policy`-Test oben, aber diesmal wird die ROHE
    // completed-Q gegen die Handrechnung geprueft (nicht die Softmax-
    // Politik) -- UND dass die Aktions-Reihenfolge exakt der von
    // `root_completed_q_policy` entspricht (Voraussetzung dafuer, dass
    // sich `policy`- und `root_child_q`-JSON-Felder in self_play.rs rein
    // positionsbasiert zippen lassen).
    let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
    root.leaf_value = [0.4, 0.6];
    let mut child = gumbel_test_node(0.5, 3, 1.8, 1); // Q = 1.8/3 = 0.6, besucht
    child.action = Some(Action::Pass);
    let mut nodes = vec![root, child];
    nodes[0].children.push(1);
    nodes[0].untried.push((Action::DrawStackPeek, 0.3));
    nodes[0].untried.push((Action::ChooseDomeRotation(1), 0.2));

    let raw = root_completed_q_raw(&nodes);
    let policy = root_completed_q_policy(&nodes);
    assert_eq!(raw.len(), 3);
    assert_eq!(raw.len(), policy.len());
    for i in 0..raw.len() {
        assert_eq!(raw[i].0, policy[i].0, "Aktions-Reihenfolge muss zu root_completed_q_policy passen");
    }

    // Von Hand: besuchtes Kind traegt sein eigenes Q, unbesuchte Kandidaten
    // TEILEN sich denselben v_mix = (v(root) + N_total*mean_visited_q)/(1+N_total)
    // = (0.4 + 3*0.6)/4 = 0.55 (siehe `v_mix`-Kommentar).
    let vmix_expected = (0.4 + 3.0 * 0.6) / 4.0;
    assert_eq!(raw[0].0, Action::Pass);
    assert!((raw[0].1 - 0.6).abs() < 1e-12, "besuchtes Kind sollte eigenes Q=0.6 tragen, war {}", raw[0].1);
    assert_eq!(raw[1].0, Action::DrawStackPeek);
    assert!((raw[1].1 - vmix_expected).abs() < 1e-12);
    assert_eq!(raw[2].0, Action::ChooseDomeRotation(1));
    assert!((raw[2].1 - vmix_expected).abs() < 1e-12);
    // Q-Werte sind KEINE Wahrscheinlichkeiten -- keine Summe-zu-1-Erwartung
    // (anders als `root_completed_q_policy`).
}

// ── ISMCTS-Mehrfach-Determinisierung (Task #65) ─────────────────────────

#[test]
fn average_completed_q_policy_averages_matching_actions_across_worlds() {
    // Zwei synthetische "Welten" mit identischem Kandidatensatz (Pass
    // besucht, DrawStackPeek/ChooseDomeRotation(1) unbesucht), aber
    // unterschiedlichen Besuchs-/Wertstatistiken -- prueft, dass
    // `average_completed_q_policy` exakt das arithmetische Mittel der
    // Pro-Welt-`root_completed_q_policy`-Ausgaben liefert (Aktions-
    // Schluessel, siehe `NUM_DETERMINIZATIONS`-Kommentar).
    fn make_world(child_visits: u32, child_value: f64, root_leaf: [f64; 2]) -> Vec<Node> {
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
        root.leaf_value = root_leaf;
        let mut child = gumbel_test_node(0.5, child_visits, child_value, 1);
        child.action = Some(Action::Pass);
        let mut nodes = vec![root, child];
        nodes[0].children.push(1);
        nodes[0].untried.push((Action::DrawStackPeek, 0.3));
        nodes[0].untried.push((Action::ChooseDomeRotation(1), 0.2));
        nodes
    }

    let world1 = make_world(3, 1.8, [0.4, 0.6]); // Q_pass = 0.6
    let world2 = make_world(5, 2.0, [0.5, 0.5]); // Q_pass = 0.4
    let p1 = root_completed_q_policy(&world1);
    let p2 = root_completed_q_policy(&world2);
    let forest = vec![world1, world2];

    let averaged = average_completed_q_policy(&forest);
    assert_eq!(averaged.len(), 3);
    let total: f64 = averaged.iter().map(|(_, p)| p).sum();
    assert!((total - 1.0).abs() < 1e-9, "gemittelte Politik muss zu 1.0 summieren, ist {total}");

    for i in 0..3 {
        assert_eq!(averaged[i].0, p1[i].0, "Aktions-Reihenfolge sollte der ersten Welt folgen");
        assert_eq!(averaged[i].0, p2[i].0, "beide Welten sollten denselben Kandidatensatz haben");
        let expected = (p1[i].1 + p2[i].1) / 2.0;
        assert!(
            (averaged[i].1 - expected).abs() < 1e-9,
            "Aktion {:?}: gemittelt={} erwartet={}",
            averaged[i].0,
            averaged[i].1,
            expected
        );
    }
}

#[test]
fn average_completed_q_raw_averages_raw_q_without_renormalizing_to_one() {
    // Task #35: gleiche zwei Welten wie im
    // `average_completed_q_policy`-Mittelungstest oben, diesmal auf der
    // ROHEN completed-Q -- prueft (a) arithmetisches Mittel je Aktion,
    // (b) KEINE Renormierung (Summe muss NICHT 1 sein, anders als bei der
    // Softmax-Politik), (c) Aktions-Reihenfolge identisch zu
    // `average_completed_q_policy` (Voraussetzung fuer positionsbasiertes
    // Zippen von `policy`/`root_child_q` im Self-Play-JSON).
    fn make_world(child_visits: u32, child_value: f64, root_leaf: [f64; 2]) -> Vec<Node> {
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
        root.leaf_value = root_leaf;
        let mut child = gumbel_test_node(0.5, child_visits, child_value, 1);
        child.action = Some(Action::Pass);
        let mut nodes = vec![root, child];
        nodes[0].children.push(1);
        nodes[0].untried.push((Action::DrawStackPeek, 0.3));
        nodes[0].untried.push((Action::ChooseDomeRotation(1), 0.2));
        nodes
    }

    let world1 = make_world(3, 1.8, [0.4, 0.6]); // Q_pass = 0.6
    let world2 = make_world(5, 2.0, [0.5, 0.5]); // Q_pass = 0.4
    let r1 = root_completed_q_raw(&world1);
    let r2 = root_completed_q_raw(&world2);
    let forest = vec![world1, world2];

    let averaged_raw = average_completed_q_raw(&forest);
    let averaged_policy = average_completed_q_policy(&forest);
    assert_eq!(averaged_raw.len(), 3);
    assert_eq!(averaged_raw.len(), averaged_policy.len());

    for i in 0..3 {
        assert_eq!(averaged_raw[i].0, r1[i].0);
        assert_eq!(averaged_raw[i].0, r2[i].0);
        assert_eq!(
            averaged_raw[i].0, averaged_policy[i].0,
            "root_child_q und policy muessen dieselbe Aktions-Reihenfolge haben (Index-Zip in self_play.rs)"
        );
        let expected = (r1[i].1 + r2[i].1) / 2.0;
        assert!(
            (averaged_raw[i].1 - expected).abs() < 1e-9,
            "Aktion {:?}: gemittelt={} erwartet={}",
            averaged_raw[i].0,
            averaged_raw[i].1,
            expected
        );
    }
    // Von Hand: v_mix1 = (0.4+3*0.6)/4 = 0.55, v_mix2 = (0.5+5*0.4)/6 = 0.41666...
    // gemittelte Summe = 0.5 (Pass) + 2*0.483333.. (die zwei unbesuchten,
    // teilen sich je Welt denselben v_mix) = 1.46666.. -- explizit WEIT
    // weg von 1.0, zum Nachweis, dass hier (anders als bei der
    // Softmax-Politik) keine Renormierung stattfindet.
    let vmix1 = (0.4 + 3.0 * 0.6) / 4.0;
    let vmix2 = (0.5 + 5.0 * 0.4) / 6.0;
    let expected_sum = (0.6 + 0.4) / 2.0 + 2.0 * ((vmix1 + vmix2) / 2.0);
    let sum: f64 = averaged_raw.iter().map(|(_, q)| q).sum();
    let sum_policy: f64 = averaged_policy.iter().map(|(_, p)| p).sum();
    assert!((sum_policy - 1.0).abs() < 1e-9, "Kontrollwert: Softmax-Politik MUSS zu 1 summieren");
    assert!((sum - expected_sum).abs() < 1e-9, "Summe={sum} erwartet={expected_sum}");
    assert!((sum - 1.0).abs() > 0.1, "rohe completed-Q darf (anders als die Politik) nicht auf 1.0 renormiert sein, Summe={sum}");
}

#[test]
fn aggregate_root_child_stats_sums_visits_and_weighted_averages_q_across_worlds() {
    // Zwei Welten, beide besuchen Action::Pass als Wurzelkind mit
    // unterschiedlichen Besuchs-/Wertsummen -- Erwartung: Besuche werden
    // SUMMIERT (treibt Self-Plays besuchsbasierte Stichprobe ueber die
    // Welten-SUMME), Q = Sigma(Value)/Sigma(Besuche) -- NICHT das
    // einfache arithmetische Mittel der Pro-Welt-Q-Werte.
    fn make_world(child_visits: u32, child_value: f64) -> Vec<Node> {
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
        root.leaf_value = [0.5, 0.5];
        let mut child = gumbel_test_node(0.5, child_visits, child_value, 1);
        child.action = Some(Action::Pass);
        let mut nodes = vec![root, child];
        nodes[0].children.push(1);
        nodes
    }
    let world1 = make_world(3, 1.8); // Q=0.6
    let world2 = make_world(5, 2.0); // Q=0.4
    let forest = vec![world1, world2];

    let stats = aggregate_root_child_stats(&forest);
    assert_eq!(stats.len(), 1);
    let (act, visits, q) = &stats[0];
    assert_eq!(*act, Action::Pass);
    assert_eq!(*visits, 8, "Besuche muessen SUMMIERT werden (3+5)");
    let expected_q = (1.8 + 2.0) / 8.0;
    assert!(
        (q - expected_q).abs() < 1e-9,
        "Q={q} erwartet={expected_q} (gewichteter Mittelwert, nicht einfacher Mittelwert der Pro-Welt-Qs)"
    );
}

#[test]
fn split_sims_across_worlds_puts_remainder_on_first_world() {
    assert_eq!(split_sims_across_worlds(150, 3), vec![50, 50, 50]);
    assert_eq!(split_sims_across_worlds(151, 3), vec![51, 50, 50]);
    assert_eq!(split_sims_across_worlds(8, 1), vec![8]);
    assert_eq!(split_sims_across_worlds(7, 5), vec![3, 1, 1, 1, 1]);
}

/// Laedt das aktuelle Produktions-Modell fuer die beiden folgenden
/// Perspektiven-/Vorzeichen-Tests (`evaluations/value head tests.txt`,
/// Punkt 2, "klassische Vorzeichen-Unit-Tests"). Ueberspringt sich
/// selbst (statt zu failen), falls die Datei lokal fehlt -- `models/`
/// ist per `.gitignore` nicht Teil des Checkouts, ein frischer Klon
/// haette also sonst einen harten Testfehler ohne jeden eigenen Fehler.
/// Teil-2-Sonde zu `evaluations/PREREG_gpu_offloading.md`: **wie viele
/// Blaetter je Sekunde kann die CPU erzeugen, wenn die Inferenz nichts
/// mehr kostet?** Diese Zahl setzt den erreichbaren Batch (Little:
/// Batch = Erzeugungsrate x GPU-Latenz) und war bisher ungemessen --
/// ohne sie waere die Batchgroesse beim Bau geraten.
///
/// KEIN Eingriff in die Suche. Statt eines Null-Evaluators im Suchpfad
/// werden zwei getrennt messbare Groessen verrechnet:
///   Baumzeit = Gesamtzeit einer Suche - (Zahl der Evals x Zeit je Eval)
/// Der Umbau eines Suchpfads fuer eine MESSUNG waere das schlechtere
/// Werkzeug: er koennte still etwas anderes messen als das Original.
///
/// VORBEHALT, der ins Protokoll gehoert: laeuft parallel eine Arena, sind
/// beide Absolutwerte durch Kernkonkurrenz nach unten verzerrt. Das
/// VERHAELTNIS Baum/Inferenz ist robuster, weil beide Seiten gleich
/// betroffen sind. Vor dem Bau auf leerer Maschine wiederholen.
#[test]
#[ignore]
fn part2_leaf_generation_rate_probe() {
    use std::time::Instant;
    // Eigener Lader: `load_test_net()` zeigt auf `v10_best`, das es nicht
    // mehr gibt (NUM_ACTIONS-Wechsel hat Alt-Checkpoints entwertet). Hier
    // wird der aktuelle Champion gebraucht, weil die Messung seine
    // Eval-Kosten betrifft.
    let path = crate::net::test_model_path("engine_test.onnx");
    let net = Net::load_auto(path.to_str().unwrap()).unwrap_or_else(|e| panic!(
        "{path:?} nicht ladbar ({e}) -- Sonden-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    ));
    let mut seed_rng = StdRng::seed_from_u64(7);
    let state = random_drafting_state(7, 12, &mut seed_rng)
        .expect("kein Drafting-Zustand erzeugbar -- Sonden-Aufbau defekt, nicht still ueberspringen");

    // (1) Zeit je Eval, einzeln und als Paar (der Suchpfad nutzt beides).
    // Dispatch PRO NETZ -- der Champion ist 2D und braucht den
    // kombinierten Planes+Flat-Puffer, nicht den 708er-Flachvektor.
    let feats = crate::features::features_for_net(&net, &state);
    for _ in 0..20 {
        let _ = net.eval(&feats);
    }
    let reps = 200;
    let t0 = Instant::now();
    for _ in 0..reps {
        let _ = net.eval(&feats);
    }
    let per_eval_single = t0.elapsed().as_secs_f64() / reps as f64;

    let t0 = Instant::now();
    for _ in 0..reps {
        let _ = net.eval_pair(&feats, &feats);
    }
    let per_eval_pair = t0.elapsed().as_secs_f64() / (2 * reps) as f64;

    // (2) Gesamtzeit einer vollen Suche und ihre Eval-Zahl.
    let sims = 400u32;
    let mut rng = StdRng::seed_from_u64(4242);
    let t0 = Instant::now();
    let nodes = build_net_tree(
        &net, None, &state, sims, 1.5, false, &mut rng, None, None, &SearchConfig::from_env(),
    );
    let total = t0.elapsed().as_secs_f64();
    let n_nodes = nodes.len() as f64;

    let infer = n_nodes * per_eval_single;
    let tree = (total - infer).max(1e-9);
    let leaves_per_s_now = n_nodes / total;
    let leaves_per_s_free = n_nodes / tree;

    println!("TEIL 2 -- Blatt-Erzeugungsrate");
    println!("  Zeit je Eval: einzeln {:.3} ms, im Paar {:.3} ms",
             per_eval_single * 1e3, per_eval_pair * 1e3);
    println!("  Suche {sims} Sims: {n_nodes:.0} Knoten in {:.3} s", total);
    println!("  davon Inferenz {:.3} s ({:.0} %), Baumarbeit {:.3} s ({:.0} %)",
             infer, 100.0 * infer / total, tree, 100.0 * tree / total);
    println!("  Blaetter/s HEUTE (1 Thread):            {leaves_per_s_now:>9.0}");
    println!("  Blaetter/s bei KOSTENLOSER Inferenz:    {leaves_per_s_free:>9.0}");
    for threads in [11usize, 12] {
        let demand = leaves_per_s_free * threads as f64;
        println!("  -> {threads} Threads: Nachfrage {demand:>9.0} Evals/s");
    }
    // Little: erreichbarer Batch = Erzeugungsrate x GPU-Latenz.
    // GPU-Latenz bei Batch B = B / Evals_pro_s(B); gemessene Kennlinie:
    // Batch 128 -> 41.959/s (3,05 ms), 512 -> 162.635/s (3,15 ms).
    for (b, rate) in [(128.0, 41_959.0), (512.0, 162_635.0)] {
        let latency = b / rate;
        let inflight = leaves_per_s_free * 11.0 * latency;
        println!("  -> bei Batch {b:.0} (Latenz {:.2} ms): {inflight:.0} Blaetter gleichzeitig unterwegs",
                 latency * 1e3);
    }
}

/// Bis 2026-08-15 zeigte dieser Lader auf `alphazero_v10_best.onnx`, das es
/// seit dem NUM_ACTIONS-Wechsel nicht mehr gibt, und gab bei Abwesenheit
/// still `None` -- alle neun abhaengigen Tests liefen seither LEER-GRUEN,
/// ohne je zu pruefen (Architektur-Fahrplan Punkt 2, Inventar 2026-08-15).
/// Jetzt: amtierender Champion + harter Fehler statt Skip (Nutzer-Regel:
/// nie leer gruen; Praezedenz `self_play.rs::load_test_net_for_gating`).
fn load_test_net() -> Net {
    let path = crate::net::test_model_path("engine_test.onnx");
    Net::load_auto(path.to_str().unwrap()).unwrap_or_else(|e| panic!(
        "{path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    ))
}

/// par.12a (PREREG_entity_g3_experiment_plan.md): der Wurzelbericht waehlt auf jedem Zustand
/// dieselbe Aktion wie die Arena-Wahl (`referee::choose_drafting_action_json`), in beiden
/// Pass-Modi (`single_pass_other_val` 0 und 1), und die Besuche summieren sich zu den Sims.
#[test]
fn root_report_chosen_equals_arena_choice() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/net_k7_nomoon.onnx");
    let net = Net::load_auto(path.to_str().unwrap())
        .unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e}) -- Fixture fehlt, nie leer gruen"));
    let mut rng = StdRng::seed_from_u64(20261213);
    let mut n_checked = 0usize;
    for single_pass in [false, true] {
        let mut cfg = SearchConfig::from_env();
        cfg.single_pass_other_val = single_pass;
        for t in 0..40u64 {
            let Some(state) = random_drafting_state(t, 2 + (t % 7) as u32, &mut rng) else { continue };
            if drafting_actions(&state).len() < 2 {
                continue;
            }
            let sj = crate::serialize::state_to_json_exact(&state, true).to_string();
            let seed = 1000 + t;
            let arena = crate::referee::choose_drafting_action_json(&net, &cfg, &sj, 32, 1.5, seed)
                .unwrap_or_else(|e| panic!("Arena-Wahl: {e:?}"));
            let rep = crate::root_report_one(&net, &cfg, &sj, 32, 1.5, seed).expect("Wurzelbericht");
            assert_eq!(rep["chosen"], arena, "Zustand t={t}, single_pass={single_pass}");
            let visits: u64 = rep["children"].as_array().unwrap().iter().map(|c| c["visits"].as_u64().unwrap()).sum();
            assert!(visits > 0, "Wurzelkinder ohne Besuche");
            n_checked += 1;
        }
    }
    assert!(n_checked >= 20, "zu wenige Zustaende geprueft: {n_checked}");
    eprintln!("root_report_chosen_equals_arena_choice: {n_checked} Zustand/Modus-Paare gleich");
}

/// K8b (`PREREG_entity_value_metric_validation.md` par.6): der Ausspiel-Einstieg ab gespeicherter
/// Stellung spielt zu Ende (`completed`), ist je Seed reproduzierbar, setzt den ersten Zug wirklich
/// (der Ziehende ist der Spieler der Stellung) und weist einen nicht legalen ersten Zug hart ab.
#[test]
fn playout_from_state_completes_is_deterministic_and_rejects_illegal_first_move() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/net_k7_nomoon.onnx");
    let model = path.to_str().unwrap().to_string();
    Net::load_auto(&model).unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e}) -- Fixture fehlt, nie leer gruen"));
    let mut rng = StdRng::seed_from_u64(20261215);
    let cfg = SearchConfig::from_env();
    let mut n_checked = 0usize;
    for t in 0..12u64 {
        let Some(state) = random_drafting_state(t, 3 + (t % 5) as u32, &mut rng) else { continue };
        let acts = drafting_actions(&state);
        if acts.len() < 2 {
            continue;
        }
        let sj = crate::serialize::state_to_json_exact(&state, true).to_string();
        let seeds = [500 + t, 900 + t];
        let run = |a: &Action| {
            let d = crate::serialize::action_to_dict(a);
            crate::self_play::run_net_playouts_from_state(&sj, &d, &model, 8, 1.5, &seeds, 1, false, cfg)
                .map(|s| serde_json::from_str::<serde_json::Value>(&s).unwrap())
        };
        let r0 = run(&acts[0]).expect("Ausspiel Zug 0");
        let r0b = run(&acts[0]).expect("Ausspiel Zug 0 (Wiederholung)");
        assert_eq!(r0, r0b, "t={t}: dasselbe Paar (Zug, Seeds) muss dasselbe Ergebnis liefern");
        assert_eq!(r0["mover"].as_u64().unwrap() as usize, state.current_player);
        let pl = r0["playouts"].as_array().unwrap();
        assert_eq!(pl.len(), 2);
        for p in pl {
            assert_eq!(p["completed"], serde_json::json!(true), "t={t}: Ausspiel nicht zu Ende gespielt: {p}");
            assert!(p["scores"].is_array() && p["scores_unclamped"].is_array());
        }
        run(&acts[1]).expect("Ausspiel Zug 1");
        // Nicht legaler erster Zug: eine Aktion, die in der Liste nicht steht.
        let bogus = serde_json::json!({ "type": "pass_bogus_k8b" });
        let err = crate::self_play::run_net_playouts_from_state(&sj, &bogus, &model, 8, 1.5, &seeds, 1, false, cfg);
        assert!(err.is_err(), "t={t}: unbekannter erster Zug muss ein Fehler sein");
        n_checked += 1;
    }
    assert!(n_checked >= 4, "zu wenige Stellungen geprueft: {n_checked}");
    eprintln!("playout_from_state: {n_checked} Stellungen geprueft");
}

/// K8b: die Rekonstruktion aus dem einfachen Record verliert die Plattenzahl der Runde
/// (`json_to_state`: 0 bei `can_place_dome`); `restore_round_dome_count` stellt die Invariante
/// Plattenzahl = verbrauchte Plaettchen wieder her und ist auf einem echten Zustand die Identitaet.
#[test]
fn restore_round_dome_count_repairs_reconstruction_and_keeps_real_states() {
    let mut rng = StdRng::seed_from_u64(20261213);
    let mut n_checked = 0usize;
    for t in 0..12u64 {
        let Some(mut state) = random_drafting_state(t, 2 + (t % 4) as u32, &mut rng) else { continue };
        if state.round_number >= 5 {
            continue;
        }
        for p in state.players.iter_mut() {
            p.player_tokens_used = 1;
            p.dome_tiles_placed_this_round = 1;
        }
        let mut real = state.clone();
        crate::self_play::restore_round_dome_count(&mut real);
        assert!(real.players.iter().all(|p| p.dome_tiles_placed_this_round == 1), "t={t}: echter Zustand unveraendert");
        let js = crate::serialize::state_to_json(&state, true);
        let mut rec = crate::serialize::json_to_state(&js, &mut StdRng::seed_from_u64(t)).expect("Rekonstruktion");
        if rec.players.iter().all(|p| p.dome_tiles_placed_this_round == 1) {
            continue; // Raster voll: die Rekonstruktion setzt 2, nichts zu reparieren
        }
        crate::self_play::restore_round_dome_count(&mut rec);
        for (i, p) in rec.players.iter().enumerate() {
            assert_eq!(p.player_tokens_used, 1);
            assert!(p.dome_tiles_placed_this_round >= 1, "t={t} p{i}: Plattenzahl unter den Plaettchen");
        }
        n_checked += 1;
    }
    assert!(n_checked >= 4, "zu wenige Stellungen geprueft: {n_checked}");
}

/// Ast W (`PREREG_entity_search_knobs.md` par.4b): die Spec-Felder sind optional (ohne sie
/// Bestand mit den registrierten Defaults), `world_check` 1 verlangt die Schwelle, ungueltige
/// Werte sind harte Fehler.
#[test]
fn search_config_spec_world_check_fields_are_optional_and_validated() {
    let dir = std::env::temp_dir();
    let load = |tag: &str, extra: &str| {
        let path = dir.join(format!("mosaic_test_spec_worldcheck_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
        let r = SearchConfig::from_spec_file(path.to_str().unwrap());
        std::fs::remove_file(&path).ok();
        r
    };
    let base = load("missing", "").expect("ohne Felder Bestand");
    assert_eq!(base.world_check, WORLD_CHECK_OFF);
    assert_eq!(base.world_check_delta_q, None);
    assert_eq!(base.world_check_worlds, 2);
    assert_eq!(base.world_check_sims_frac, 0.5);
    let shadow = load("shadow", r#", "world_check": 2"#).expect("W0 ohne Schwelle gueltig");
    assert_eq!(shadow.world_check, WORLD_CHECK_SHADOW);
    assert_eq!(SearchConfig { world_check: WORLD_CHECK_OFF, ..shadow }, base);
    let on = load("on", r#", "world_check": 1, "world_check_delta_q": 0.02, "world_check_worlds": 3, "world_check_sims_frac": 0.25"#)
        .expect("W1 mit Schwelle gueltig");
    assert_eq!((on.world_check, on.world_check_delta_q, on.world_check_worlds), (WORLD_CHECK_ON, Some(0.02), 3));
    assert_eq!(on.world_check_sims_frac, 0.25);
    assert_eq!(on.world_check_node_kinds, None);
    let kinds = load("kinds", r#", "world_check": 1, "world_check_delta_q": 0.02, "world_check_node_kinds": ["main", "stack_sub"]"#)
        .expect("Knotenarten gueltig");
    assert_eq!(kinds.world_check_node_kinds, Some([true, false, false, true, false]));
    for (tag, extra) in [
        ("on_no_thr", r#", "world_check": 1"#),
        ("mode3", r#", "world_check": 3"#),
        ("thr0", r#", "world_check": 1, "world_check_delta_q": 0"#),
        ("thr_text", r#", "world_check": 1, "world_check_delta_q": "x""#),
        ("k0", r#", "world_check_worlds": 0"#),
        ("k_frac", r#", "world_check_worlds": 1.5"#),
        ("frac0", r#", "world_check_sims_frac": 0"#),
        ("kinds_empty", r#", "world_check_node_kinds": []"#),
        ("kinds_unknown", r#", "world_check_node_kinds": ["main", "egal"]"#),
    ] {
        let msg = load(tag, extra).expect_err("muss hart abgewiesen werden");
        assert!(msg.contains("world_check"), "Fehlermeldung nennt das Feld ({tag}): {msg}");
    }
}

/// Ast W: die auf die Finalisten beschraenkte Wurzel sucht nur diese zwei Zuege (beide besucht).
#[test]
fn world_check_root_filter_restricts_root_to_finalists() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/net_k7_nomoon.onnx");
    let net = Net::load_auto(path.to_str().unwrap()).unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e})"));
    let cfg = SearchConfig::from_env();
    let mut rng = StdRng::seed_from_u64(20261213);
    let mut n_checked = 0usize;
    for t in 0..10u64 {
        let Some(state) = random_drafting_state(t, 2 + (t % 4) as u32, &mut rng) else { continue };
        let acts = drafting_actions(&state);
        if acts.len() < 3 {
            continue;
        }
        let keep = [acts[acts.len() - 1].clone(), acts[0].clone()];
        let tree = build_gumbel_tree_inner_for(
            &net, None, &state, 12, false, &mut rng, None, BATCH_ROOT_EXPANSION, &cfg, None, None, None,
            Some(&keep),
        );
        let roots: Vec<Action> = tree[0].children.iter().filter_map(|&c| tree[c].action.clone()).collect();
        assert_eq!(roots.len(), 2, "t={t}: genau die zwei Finalisten als Wurzelkinder: {roots:?}");
        assert!(roots.iter().all(|a| keep.contains(a)));
        assert!(tree[0].children.iter().all(|&c| tree[c].visits > 0), "t={t}: beide Finalisten besucht");
        assert!(tree[0].untried.is_empty());
        n_checked += 1;
    }
    assert!(n_checked >= 4, "zu wenige Stellungen geprueft: {n_checked}");
}

/// Ast W: ohne Feld und mit Schwelle, die nie ausloest, ist die Zugwahl gleich dem Bestand;
/// der Schatten (W0) spielt ebenfalls den Bestandszug (Zusatzwelten nach dem fertigen Zug)
/// und belegt je Suche ein Paar; aktiv mit Schwelle 1 loest jede gepruefte Suche aus.
#[test]
fn world_check_off_and_shadow_keep_the_move_and_shadow_records_entries() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/net_k7_nomoon.onnx");
    let net = Net::load_auto(path.to_str().unwrap()).unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e})"));
    let base = SearchConfig::from_env();
    assert_eq!(base.world_check, WORLD_CHECK_OFF);
    let never = SearchConfig { world_check: WORLD_CHECK_ON, world_check_delta_q: Some(1e-300), ..base };
    let shadow = SearchConfig { world_check: WORLD_CHECK_SHADOW, ..base };
    let always = SearchConfig { world_check: WORLD_CHECK_ON, world_check_delta_q: Some(1.0), ..base };
    // Keine Knotenart freigegeben, die vorkommt (Rotation erzeugt `random_drafting_state` nicht als
    // einzige Aktionsart): loest nie aus.
    let no_kind = SearchConfig { world_check_node_kinds: Some([false, true, false, false, false]), ..always };
    let mut gen = StdRng::seed_from_u64(20261214);
    let (mut n_states, mut n_shadow, mut n_always) = (0usize, 0usize, 0usize);
    let _ = take_world_check_diag();
    for t in 0..12u64 {
        let Some(state) = random_drafting_state(t, 3 + (t % 5) as u32, &mut gen) else { continue };
        if drafting_actions(&state).len() < 2 {
            continue;
        }
        let run = |cfg: &SearchConfig| {
            let mut rng = StdRng::seed_from_u64(7000 + t);
            net_search_drafting_action(&net, &state, 24, 1.5, false, &mut rng, cfg)
        };
        let a_base = run(&base);
        assert!(take_world_check_diag().iter().all(|d| d.mode == WORLD_CHECK_OFF && d.entries.is_empty()));
        assert_eq!(run(&never), a_base, "t={t}: nie ausloesende Schwelle aendert den Zug");
        let d_never = take_world_check_diag();
        assert!(d_never.iter().flat_map(|d| d.entries.iter()).all(|e| !e.fired && e.extra_sims == 0));
        assert_eq!(run(&shadow), a_base, "t={t}: der Schatten spielt den Bestandszug");
        let d_shadow = take_world_check_diag();
        let p = state.current_player;
        assert_eq!(d_shadow[p].mode, WORLD_CHECK_SHADOW);
        for e in &d_shadow[p].entries {
            assert!(e.fired && e.extra_sims > 0 && e.delta_q >= 0.0);
            assert_eq!(u32::from(e.round), state.round_number);
        }
        n_shadow += d_shadow[p].entries.len();
        let a_no_kind = run(&no_kind);
        let d_no_kind = take_world_check_diag();
        if d_no_kind[p].entries.iter().all(|e| e.kind != NodeKind::Rotation) {
            assert_eq!(a_no_kind, a_base, "t={t}: nicht freigegebene Knotenart aendert den Zug");
            assert!(d_no_kind[p].entries.iter().all(|e| !e.fired));
        }
        let _ = run(&always);
        let d_always = take_world_check_diag();
        assert!(d_always[p].entries.iter().all(|e| e.fired));
        n_always += d_always[p].entries.len();
        n_states += 1;
    }
    assert!(n_states >= 4, "zu wenige Stellungen: {n_states}");
    assert!(n_shadow >= 1 && n_always >= 1, "keine gepruefte Suche: Schatten {n_shadow}, aktiv {n_always}");
    let line = format_world_check_line(&[
        WorldCheckDiag { mode: WORLD_CHECK_SHADOW, entries: vec![WorldCheckEntry {
            round: 2, kind: NodeKind::Main, delta_q: 0.0123456, fired: true, flipped: true, extra_sims: 24 }] },
        WorldCheckDiag::default(),
    ])
    .expect("Zeile, sobald eine Seite das Feld setzt");
    assert_eq!(line, "[world_check] p0 mode=2 n=1 fired=1 flipped=1 xsims=24 r2.main:0.01235:1:1 | p1 mode=0 n=0 fired=0 flipped=0 xsims=0");
    assert!(format_world_check_line(&[WorldCheckDiag::default(), WorldCheckDiag::default()]).is_none());
}

/// par.12b Stufe 1: der Blattwert-Einstieg liefert je Wurzel alle Kinder, beide Modi teilen den Mover-Pass
/// (gleicher `raw_value`), nur der Zwei-Pass-Modus hat einen geflippten Rohwert, und im Einpass-Modus ist die
/// Summe der Blattwerte bei `from_env` (ohne Zustands-Korrekturen) 1.
#[test]
fn leaf_children_report_modes_share_mover_pass() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/net_k7_nomoon.onnx");
    let net = Net::load_auto(path.to_str().unwrap())
        .unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e}) -- Fixture fehlt, nie leer gruen"));
    let mut rng = StdRng::seed_from_u64(20261214);
    let cfg = SearchConfig::from_env();
    let mut n_checked = 0usize;
    for t in 0..20u64 {
        let Some(state) = random_drafting_state(t, 2 + (t % 7) as u32, &mut rng) else { continue };
        let n_actions = drafting_actions(&state).len();
        let sj = crate::serialize::state_to_json_exact(&state, true).to_string();
        let rep = leaf_children_report(&net, &cfg, &sj, 7 + t).expect("Blattbericht");
        assert_eq!(rep["children"].as_array().unwrap().len(), n_actions);
        assert_eq!(rep["two"]["raw_value"], rep["one"]["raw_value"], "Mover-Pass t={t}");
        assert!(rep["two"]["other_raw_value"].is_number() || rep["two"]["other_raw_value"].is_null());
        assert!(rep["one"]["other_raw_value"].is_null(), "Einpass hat keinen geflippten Rohwert");
        for c in rep["children"].as_array().unwrap().iter().filter(|c| c["ok"] == true) {
            assert_eq!(c["two"]["raw_value"].is_number(), c["one"]["raw_value"].is_number());
        }
        n_checked += 1;
    }
    assert!(n_checked >= 10, "zu wenige Zustaende: {n_checked}");
}

/// K7 (`PREREG_entity_search_generations.md` par.6): ein mit `export_onnx`
/// erzeugtes kleines Netz OHNE Mondkopf (auch ohne ownership/endgame;
/// Erzeuger `tools/build_nomoon_test_onnx.py`) laedt, wertet aus und sucht
/// ohne Panik. Der Mond-Leser faellt auf Nullen zurueck, Plackett-Luce
/// verteilt die Mondreihenfolgen damit gleichmaessig.
#[test]
fn k7_net_without_moon_loads_and_searches() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/net_k7_nomoon.onnx");
    let net = Net::load_auto(path.to_str().unwrap())
        .unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e}) -- Fixture fehlt, nie leer gruen"));
    assert!(!net.has_moon_head(), "Fixture darf keinen moon-Ausgang haben");
    assert!(!net.has_own_head());
    assert!(net.has_opp_head());
    // Die Fixture ist mit 415 Ausgaengen erzeugt (vor S1, 2026-12-03:
    // NUM_ACTIONS 451); sie bleibt als schmales Netz gueltig.
    const FIXTURE_POLICY_WIDTH: usize = 415;
    assert_eq!(net.policy_width(), Some(FIXTURE_POLICY_WIDTH));

    let mut rng = StdRng::seed_from_u64(2026_11_30);
    let state = (0..20u64)
        .find_map(|t| random_drafting_state(t, 3, &mut rng))
        .expect("Drafting-Stellung");
    let feats = crate::features::features_for_net(&net, &state);
    let (policy, value, moon, points) = net.eval(&feats).expect("eval");
    assert_eq!(policy.len(), FIXTURE_POLICY_WIDTH);
    assert_eq!(value.len(), 1);
    assert!(moon.is_empty(), "ohne Mondkopf ist der Mond-Vektor leer");
    assert_eq!(points.len(), 1, "points per Name gelesen, nicht der Ausgang auf Index 2");
    let refs: Vec<&[f32]> = vec![feats.as_slice(); 3];
    let rows = net.eval_batch_ex(&refs).expect("eval_batch_ex");
    assert_eq!(rows.len(), 3);
    for r in &rows {
        assert!(r.2.is_empty() && r.5.is_empty());
        assert_eq!((r.3.len(), r.4.len()), (1, 1));
    }

    assert_eq!(net_moon_scores(&net, &state), [0.0f32; 5]);
    let seq = [TileColor::Rot, TileColor::Blau, TileColor::Gelb];
    let perm = [TileColor::Gelb, TileColor::Rot, TileColor::Blau];
    assert_eq!(plackett_luce_prob(&[0.0; 5], &seq), plackett_luce_prob(&[0.0; 5], &perm));

    let priors = drafting_action_priors(&net, &state);
    assert!(!priors.is_empty());
    let total: f32 = priors.iter().map(|(_, p)| *p).sum();
    // Summe <= 1, nicht == 1: der Prior-Cutoff in `build_untried_actions`
    // laesst Masse kleiner Kandidaten weg (gemessen hier 0,95).
    assert!(priors.iter().all(|(_, p)| p.is_finite() && *p >= 0.0) && total > 0.0 && total <= 1.0 + 1e-3,
            "Summe {total}");
    let action = net_search_drafting_action(&net, &state, 16, 1.5, false, &mut rng,
                                            &SearchConfig::from_env());
    assert!(action.is_some(), "Suchschritt ohne Mondkopf liefert einen Zug");
}

/// Eigene Entity-Inferenz (`entity_infer.rs`, 2026-11-30) gegen tract auf
/// dem getrackten Entity-Fixture: Drafting-Stellungen aus Zufallspartien,
/// Einzel- und Batch-Pfad. Toleranz 1e-4 absolut (Fixture klein, d=8).
#[test]
fn entity_native_matches_tract_on_fixture_states() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/net_k7_nomoon.onnx");
    let net = Net::load_auto_forcing_native(path.to_str().unwrap())
        .unwrap_or_else(|e| panic!("{path:?}: native Inferenz nicht ladbar ({e}) -- nie leer gruen"));
    assert!(net.native_active());
    let mut rng = StdRng::seed_from_u64(2026_11_30_1);
    let mut feats_all: Vec<Vec<f32>> = Vec::new();
    for t in 0..400u64 {
        if feats_all.len() >= 120 {
            break;
        }
        if let Some(st) = random_drafting_state(t, (t % 25) as u32, &mut rng) {
            feats_all.push(crate::features::features_for_net(&net, &st));
        }
    }
    assert!(feats_all.len() >= 60, "zu wenige Stellungen: {}", feats_all.len());
    let mut worst = 0.0f32;
    for f in &feats_all {
        let got = net.eval_ex(f).expect("nativ");
        let want = net.eval_batch_ex_tract(&[f.as_slice()]).expect("tract").remove(0);
        worst = worst.max(crate::net::max_abs_diff_rows(&[want], &[got]));
    }
    let refs: Vec<&[f32]> = feats_all.iter().take(7).map(|v| v.as_slice()).collect();
    let got_b = net.eval_batch_ex(&refs).expect("nativ batch");
    let want_b = net.eval_batch_ex_tract(&refs).expect("tract batch");
    worst = worst.max(crate::net::max_abs_diff_rows(&want_b, &got_b));
    let ((pa, va, _, _), (pb, vb, _, _)) = net.eval_pair(&feats_all[0], &feats_all[1]).expect("pair");
    let (p0, v0, _, _) = net.eval(&feats_all[0]).expect("eval");
    let (p1, v1, _, _) = net.eval(&feats_all[1]).expect("eval");
    assert!(pa.iter().zip(&p0).chain(pb.iter().zip(&p1)).all(|(a, b)| (a - b).abs() < 1e-5));
    assert!((va[0] - v0[0]).abs() < 1e-6 && (vb[0] - v1[0]).abs() < 1e-6);
    assert!(worst < 1e-4, "max. Abweichung nativ/tract {worst} auf {} Stellungen", feats_all.len());
}

/// Ein Suchschritt laeuft mit der eigenen Entity-Inferenz.
#[test]
fn entity_native_search_step_runs() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/net_k7_nomoon.onnx");
    let net = Net::load_auto_forcing_native(path.to_str().unwrap())
        .unwrap_or_else(|e| panic!("{path:?}: native Inferenz nicht ladbar ({e}) -- nie leer gruen"));
    let mut rng = StdRng::seed_from_u64(77);
    let state = (0..20u64).find_map(|t| random_drafting_state(t, 4, &mut rng)).expect("Drafting-Stellung");
    let action = net_search_drafting_action(&net, &state, 32, 1.5, false, &mut rng, &SearchConfig::from_env());
    assert!(action.is_some(), "Suchschritt mit nativer Inferenz liefert einen Zug");
}

/// Spielt ein paar zufaellige Drafting-Zuege aus `Game::start` heraus
/// (kein Tiling -- reicht fuer die Value-Head-Perspektiventests unten,
/// die nur reale, unterschiedliche Drafting-Stellungen brauchen).
/// Gibt `None`, falls die Drafting-Phase vor Ablauf der Schritte endet.
fn random_drafting_state<R: Rng + ?Sized>(seed_tag: u64, steps: u32, rng: &mut R) -> Option<GameState> {
    let ids = crate::scoring::sample_valid_scoring_ids(3, rng);
    let mut game = Game::start(
        [format!("A{seed_tag}"), format!("B{seed_tag}")],
        (seed_tag % 2) as usize,
        ids,
        rng,
    );
    // Startkuppel-Platzierung überspringen -- seit dem R5-Gate
    // (Vollaudit 2026-07-21) lehnt apply_drafting sonst alles ab.
    for p in game.state.players.iter_mut() {
        p.start_tile_pending = false;
    }
    for _ in 0..steps {
        if game.state.phase != Phase::Drafting {
            return None;
        }
        let actions = drafting_actions(&game.state);
        if actions.is_empty() {
            return None;
        }
        let a = actions.choose(rng).unwrap().clone();
        let _ = game.apply_drafting(&a);
    }
    (game.state.phase == Phase::Drafting).then_some(game.state)
}

/// Laedt das Modell fuer den `BATCH_ROOT_EXPANSION`-Paritaetstest unten
/// -- `load_test_net()` (oben) haengt an `alphazero_v10_best.onnx`, das
/// im aktuellen Modell-Bestand nicht mehr vorhanden ist (gleicher Befund
/// wie bei den Task-#14-PCR-Tests in `self_play.rs`/den `eval_batch`-
/// Tests in `net.rs`). Bewusst der AMTIERENDE Champion (nicht ein flaches
/// Modell) -- das ist der eigentliche Zielpunkt dieses Perf-Auftrags (die
/// 1,46x-2D-Inferenzkosten druecken), der Paritaetstest soll also genau
/// die Champion-Architektur (`PlanesPlusFlat`-Layout, ZWEI ONNX-Graph-
/// Inputs) abdecken, nicht nur den einfacheren flachen Pfad.
///
/// Aufloesung ueber `models/champion.txt` statt hartem Namen
/// (Nutzer-Randbedingung 2026-08-28: "es gibt immer nur einen Champion,
/// Alt-Champions koennen rausrotieren") -- hier stand bis dahin
/// `alphazero_v19_2d_best.onnx`, also ein Alt-Champion zweier
/// Generationen zurueck. Der Test prueft MECHANIK (batched vs.
/// sequenzielle Wurzelexpansion desselben Netzes gegen sich selbst);
/// welches Netz das ist, ist fuer die Zusicherung unerheblich, solange
/// es die 2D-Architektur traegt.
fn load_batching_test_net() -> Net {
    let path = crate::net::test_champion_model_path();
    Net::load_auto(path.to_str().unwrap()).unwrap_or_else(|e| panic!(
        "{path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    ))
}

/// Perf-Auftrag (2026-08-02) -- Kernabsicherung fuer `BATCH_ROOT_EXPANSION`:
/// `build_gumbel_tree_inner` mit `batch_root_expansion=true` muss bei
/// IDENTISCHEM Seed (a) dieselbe Gesamt-Besuchszahl an der Wurzel
/// liefern (Sim-Buchhaltung unveraendert, siehe
/// `batched_expand_root_candidates`-Doku), (b) pro Wurzelkind dieselbe
/// Besuchszahl (Kontrollfluss/RNG bis zur Kandidatenauswahl ist in
/// beiden Pfaden identischer Code, siehe Kommentar an der Aufrufstelle)
/// und (c) dieselben Q-Werte wie der unbatchte Pfad liefern.
///
/// GEMESSENES ERGEBNIS (2026-08-02, gegen `v19_2d_best` UND zusaetzlich
/// gegen ein flaches Modell `v18_best` von Hand geprueft, sims=400,
/// m_prime=16): root_q UND alle 16 Wurzelkind-Q-Werte sind
/// BIT-IDENTISCH (`f64::to_bits()`-Vergleich, nicht nur "innerhalb
/// Toleranz") zwischen batched und unbatcht -- kein messbarer
/// Gleitkomma-Summationsreihenfolge-Effekt in der Praxis, obwohl
/// theoretisch moeglich (siehe `BATCH_ROOT_EXPANSION`-Doku). Die
/// Toleranz unten (1e-4) bleibt trotzdem als Sicherheitsmarge stehen
/// (kein Anspruch auf Bit-Identitaet ueber alle Hardware-/tract-
/// Versionen hinweg, gleiches Vorsichtsprinzip wie
/// `net::eval_pair_matches_two_single_evals`s 1e-5) -- der eigentliche
/// Befund (bit-identisch HEUTE) gehoert in den Auftragsbericht, nicht in
/// eine ueberscharfe Assertion, die auf einer anderen Maschine flackern
/// koennte.
#[test]
fn batched_root_expansion_matches_sequential_within_tolerance() {
    let net = load_batching_test_net();
    let mut state_rng = StdRng::seed_from_u64(2026_08_02);
    let Some(state) = random_drafting_state(1, 0, &mut state_rng) else {
        panic!("random_drafting_state(steps=0) sollte immer den frischen Runde-1-Zustand liefern");
    };

    let sims = 400u32; // Produktions-Standard -- ergibt m_prime=GUMBEL_TOP_M=16, deckt den vollen eval_batch-Bereich ab.
    let mut rng_unbatched = StdRng::seed_from_u64(555_555);
    let nodes_unbatched = build_gumbel_tree_inner(
        &net, None, &state, sims, false, &mut rng_unbatched, None, false, &SearchConfig::from_env(),
    );
    let mut rng_batched = StdRng::seed_from_u64(555_555);
    let nodes_batched = build_gumbel_tree_inner(
        &net, None, &state, sims, false, &mut rng_batched, None, true, &SearchConfig::from_env(),
    );

    assert_eq!(
        nodes_unbatched[0].visits, nodes_batched[0].visits,
        "Gesamtbesuchszahl an der Wurzel muss identisch sein (gleiche Sim-Buchhaltung)"
    );
    let root_q_u = nodes_unbatched[0].value / (nodes_unbatched[0].visits.max(1) as f64);
    let root_q_b = nodes_batched[0].value / (nodes_batched[0].visits.max(1) as f64);
    assert!(
        (root_q_u - root_q_b).abs() < 1e-4,
        "root_q weicht zu stark ab: unbatcht={root_q_u} batched={root_q_b}"
    );

    let stats_u = root_child_stats_from_nodes(&nodes_unbatched);
    let stats_b = root_child_stats_from_nodes(&nodes_batched);
    assert_eq!(stats_u.len(), stats_b.len(), "gleiche Anzahl besuchter Wurzelkinder erwartet");
    // Nach der Aktion selbst abgeglichen (nicht nach Position): die
    // Kandidaten-EXPANSIONSREIHENFOLGE ist identisch (siehe oben), aber
    // `nodes[0].children`s finale Reihenfolge unterscheidet sich
    // zwischen "alle Kandidaten zuerst" (batched) und "je Kandidat
    // interleaved mit seinen Tiefenbesuchen" (unbatcht).
    let map_b: std::collections::HashMap<String, (u32, f64)> =
        stats_b.iter().map(|(a, v, q)| (format!("{a:?}"), (*v, *q))).collect();
    let mut total_visits_u = 0u32;
    let mut total_visits_b_matched = 0u32;
    for (a, v_u, q_u) in &stats_u {
        total_visits_u += v_u;
        let key = format!("{a:?}");
        let (v_b, q_b) = *map_b.get(&key).unwrap_or(&(0, 0.0));
        assert_eq!(*v_u, v_b, "Besuchszahl fuer Aktion {key} weicht ab");
        total_visits_b_matched += v_b;
        if *v_u > 0 {
            assert!(
                (q_u - q_b).abs() < 1e-4,
                "Q fuer Aktion {key} weicht zu stark ab: unbatcht={q_u} batched={q_b}"
            );
        }
    }
    assert_eq!(total_visits_u, total_visits_b_matched, "Summe der Kind-Besuche muss uebereinstimmen");
}

/// Interleavte Latenz-Nachmessung `BATCH_ROOT_EXPANSION` an/aus (Perf-
/// Auftrag 2026-08-02, Deliverable 4), direkt ueber
/// `build_gumbel_tree_inner` (umgeht die Compile-Zeit-Konstante, siehe
/// deren Doku) statt zweier getrennter Prozesslaeufe mit manuellem
/// Konstanten-Umschalten -- INTERLEAVED innerhalb DESSELBEN Prozesses
/// haelt Lastschwankungen (auf dieser Maschine liefen beim ersten Lauf
/// parallel die PCR-A/B-Kampagnen) beiderseits gleich, macht das
/// VERHAELTNIS robust (gleiches Messdesign-Prinzip wie
/// `examples/latency_2d_vs_flat.rs`). Gemessenes Ergebnis (2026-08-02,
/// `v19_2d_best`, sims=400, n=60, unter erheblicher Fremdlast durch die
/// PCR-Kampagnen -- absolute Zeiten dadurch stark aufgeblaeht, ~750ms
/// statt der ~2-4ms einer unbelasteten Maschine, aber das VERHAELTNIS
/// bleibt aussagekraeftig): `ratio(on/off) ≈ 1.01` -- KEIN messbarer
/// Geschwindigkeitsgewinn (siehe Auftragsbericht fuer die Einordnung:
/// die gebuendelten `m_prime<=16` Erstexpansionen sind nur ein kleiner
/// Bruchteil der insgesamt `sims` Netz-Aufrufe pro Zug).
/// `#[ignore]`: kein Teil des normalen `cargo test`-Laufs (reine
/// Zeitmessung, kein Korrektheits-Test -- der ist
/// `batched_root_expansion_matches_sequential_within_tolerance` oben),
/// manuell via `cargo test --release batch_root_expansion_latency_bench
/// -- --ignored --nocapture` startbar, z.B. fuer eine Nachmessung ohne
/// Fremdlast.
#[test]
#[ignore]
fn batch_root_expansion_latency_bench() {
    let net = load_batching_test_net();
    let mut state_rng = StdRng::seed_from_u64(2026_08_02);
    let Some(state) = random_drafting_state(1, 0, &mut state_rng) else {
        panic!("random_drafting_state(steps=0) sollte immer den frischen Runde-1-Zustand liefern");
    };
    let sims = 400u32;
    const WARMUP: usize = 5;
    const RUNS: usize = 60;

    for i in 0..WARMUP {
        let mut rng = StdRng::seed_from_u64(i as u64);
        let _ = build_gumbel_tree_inner(
            &net, None, &state, sims, false, &mut rng, None, false, &SearchConfig::from_env(),
        );
        let _ = build_gumbel_tree_inner(
            &net, None, &state, sims, false, &mut rng, None, true, &SearchConfig::from_env(),
        );
    }

    let mut times_off = Vec::with_capacity(RUNS);
    let mut times_on = Vec::with_capacity(RUNS);
    for i in 0..RUNS {
        let mut rng_off = StdRng::seed_from_u64(1000 + i as u64);
        let t = std::time::Instant::now();
        let _ = build_gumbel_tree_inner(
            &net, None, &state, sims, false, &mut rng_off, None, false, &SearchConfig::from_env(),
        );
        times_off.push(t.elapsed().as_secs_f64() * 1000.0);

        let mut rng_on = StdRng::seed_from_u64(1000 + i as u64);
        let t = std::time::Instant::now();
        let _ = build_gumbel_tree_inner(
            &net, None, &state, sims, false, &mut rng_on, None, true, &SearchConfig::from_env(),
        );
        times_on.push(t.elapsed().as_secs_f64() * 1000.0);
    }
    let median = |v: &mut Vec<f64>| -> f64 {
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        v[v.len() / 2]
    };
    let m_off = median(&mut times_off.clone());
    let m_on = median(&mut times_on.clone());
    eprintln!(
        "BATCH_ROOT_EXPANSION off med={m_off:.3}ms  on med={m_on:.3}ms  ratio(on/off)={:.3}  n={RUNS} sims={sims}",
        m_on / m_off
    );
}

#[test]
fn build_determinized_forest_with_n_equals_1_matches_single_tree_stats_and_policy() {
    // (a) NUM_DETERMINIZATIONS<=1 ist byte-identisch zum Alt-Verhalten --
    // die drei Produktions-Einstiege routen bei <=1 zwar NICHT durch die
    // Forest-/Aggregations-Maschinerie (siehe deren Code, bewusst
    // unveraendert), aber selbst WENN man `build_determinized_forest`
    // mit n=1 aufruft, muss das aggregierte Ergebnis exakt dem direkten
    // `build_net_tree`-Aufruf mit identischem RNG-Seed entsprechen --
    // Sicherheitsnetz, falls ein zukuenftiges Refactoring den
    // <=1-Sonderfall an den Aufrufstellen versehentlich entfernt.
    let net = load_test_net();
    let mut rng_state = StdRng::seed_from_u64(777);
    let state = random_drafting_state(1, 10, &mut rng_state).expect("Testzustand sollte auswertbar sein");

    let mut rng_a = StdRng::seed_from_u64(999);
    let nodes = build_net_tree(
        &net, None, &state, 8, DEFAULT_C_PUCT, false, &mut rng_a, None, None, &SearchConfig::from_env(),
    );
    let direct_stats = root_child_stats_from_nodes(&nodes);
    let direct_policy = root_completed_q_policy(&nodes);

    let mut rng_b = StdRng::seed_from_u64(999);
    let forest = build_determinized_forest(
        &net, None, &state, 8, DEFAULT_C_PUCT, false, 1, &mut rng_b, &SearchConfig::from_env(),
    );
    assert_eq!(forest.len(), 1, "n=1 sollte genau einen Baum liefern");
    let forest_stats = aggregate_root_child_stats(&forest);
    let forest_policy = average_completed_q_policy(&forest);

    assert_eq!(direct_stats.len(), forest_stats.len());
    for ((a1, v1, q1), (a2, v2, q2)) in direct_stats.iter().zip(forest_stats.iter()) {
        assert_eq!(a1, a2, "Aktionsreihenfolge muss uebereinstimmen");
        assert_eq!(v1, v2, "Besuche muessen bei n=1 identisch sein");
        assert!((q1 - q2).abs() < 1e-12, "Q muss bei n=1 identisch sein: {q1} vs {q2}");
    }
    assert_eq!(direct_policy.len(), forest_policy.len());
    for ((a1, p1), (a2, p2)) in direct_policy.iter().zip(forest_policy.iter()) {
        assert_eq!(a1, a2, "Aktionsreihenfolge muss uebereinstimmen");
        assert!((p1 - p2).abs() < 1e-9, "completed-Q-Politik muss bei n=1 identisch sein: {p1} vs {p2}");
    }
}

#[test]
fn build_determinized_forest_draws_three_different_determinizations_at_n_equals_3() {
    // (b) Kernanforderung Task #65: bei n=3 muessen drei GENUIN
    // unterschiedliche Determinisierungen gezogen werden (nicht dieselbe
    // Welt dreimal) -- `dome_tile_pool`-Reihenfolge NACH der Wurzel-
    // Determinisierung ist der direkteste Zeuge dafuer (siehe
    // `determinize_hidden_information`, `DETERMINIZE_ROOT_HIDDEN_INFO`
    // ist Standard `true`). Gleicher RNG-Strom (ein einziges `rng`,
    // wie `build_determinized_forest` es an `build_net_tree` weiterreicht)
    // muss trotzdem drei verschiedene Ziehungen liefern.
    let net = load_test_net();
    let mut rng = StdRng::seed_from_u64(2468);
    let state = random_drafting_state(2, 10, &mut rng).expect("Testzustand sollte auswertbar sein");
    assert!(
        state.dome_tile_pool.len() >= 3,
        "Testvoraussetzung: genug Platten im verdeckten Stapel fuer eine aussagekraeftige Mischung"
    );

    let forest = build_determinized_forest(
        &net, None, &state, 6, DEFAULT_C_PUCT, false, 3, &mut rng, &SearchConfig::from_env(),
    );
    assert_eq!(forest.len(), 3);
    let pools: Vec<Vec<usize>> = forest
        .iter()
        .map(|nodes| nodes[0].state.dome_tile_pool.iter().map(|t| t.tile_id).collect())
        .collect();
    assert_ne!(pools[0], pools[1], "Welt 1 und 2 sollten unterschiedliche dome_tile_pool-Reihenfolgen ziehen");
    assert_ne!(pools[1], pools[2], "Welt 2 und 3 sollten unterschiedliche dome_tile_pool-Reihenfolgen ziehen");
    assert_ne!(pools[0], pools[2], "Welt 1 und 3 sollten unterschiedliche dome_tile_pool-Reihenfolgen ziehen");
}

#[test]
fn hybrid_search_with_equal_nets_matches_plain_search() {
    // Task #88 (Hybrid-Suche, kausaler Kopf-Test) -- WICHTIGSTER Korrekt-
    // heitstest fuer den neuen Hybrid-Codepfad: `net_policy` UND `net_value`
    // als DIESELBE Referenz muss den `same_net`-Kurzschluss in `make_node`
    // greifen lassen (siehe dortiger Kommentar) -- das Ergebnis muss dann
    // BYTE-IDENTISCH zur normalen (Nicht-Hybrid) Suche sein, sonst haette
    // jede kuenftige 2x2-Messung keinen sauberen A=B-Referenzpunkt. Prueft
    // volle Wurzel-Statistik (Besuche, Q), completed-Q-Politik UND die
    // finale Zugwahl, ueber mehrere zufaellige Stellungen und Sims-Budgets.
    let net = load_test_net();
    let mut setup_rng = StdRng::seed_from_u64(4242);
    let mut checked = 0;
    for gi in 0..6u64 {
        let Some(state) = random_drafting_state(gi, 12, &mut setup_rng) else { continue };
        for &sims in &[8u32, 24] {
            let mut rng_plain = StdRng::seed_from_u64(1000 + gi);
            let nodes_plain = build_net_tree(
                &net, None, &state, sims, DEFAULT_C_PUCT, false, &mut rng_plain, None, None,
                &SearchConfig::from_env(),
            );
            let stats_plain = root_child_stats_from_nodes(&nodes_plain);
            let policy_plain = root_completed_q_policy(&nodes_plain);
            let action_plain =
                select_final_root_child(&nodes_plain).and_then(|i| nodes_plain[i].action.clone());

            let mut rng_hybrid = StdRng::seed_from_u64(1000 + gi);
            let nodes_hybrid = build_net_tree(
                &net,
                Some(&net),
                &state,
                sims,
                DEFAULT_C_PUCT,
                false,
                &mut rng_hybrid,
                None,
                None,
                &SearchConfig::from_env(),
            );
            let stats_hybrid = root_child_stats_from_nodes(&nodes_hybrid);
            let policy_hybrid = root_completed_q_policy(&nodes_hybrid);
            let action_hybrid =
                select_final_root_child(&nodes_hybrid).and_then(|i| nodes_hybrid[i].action.clone());

            assert_eq!(
                nodes_plain.len(),
                nodes_hybrid.len(),
                "Spiel {gi} sims={sims}: Baumgroesse weicht ab"
            );
            assert_eq!(stats_plain.len(), stats_hybrid.len());
            for ((a1, v1, q1), (a2, v2, q2)) in stats_plain.iter().zip(stats_hybrid.iter()) {
                assert_eq!(a1, a2, "Spiel {gi} sims={sims}: Aktionsreihenfolge weicht ab");
                assert_eq!(v1, v2, "Spiel {gi} sims={sims}: Besuche weichen ab (A={a1:?})");
                assert_eq!(
                    q1, q2,
                    "Spiel {gi} sims={sims}: Q nicht byte-identisch (A={a1:?}): {q1} vs {q2}"
                );
            }
            assert_eq!(policy_plain.len(), policy_hybrid.len());
            for ((a1, p1), (a2, p2)) in policy_plain.iter().zip(policy_hybrid.iter()) {
                assert_eq!(a1, a2, "Spiel {gi} sims={sims}: Policy-Aktionsreihenfolge weicht ab");
                assert_eq!(
                    p1, p2,
                    "Spiel {gi} sims={sims}: completed-Q-Politik nicht byte-identisch (A={a1:?}): {p1} vs {p2}"
                );
            }
            assert_eq!(action_plain, action_hybrid, "Spiel {gi} sims={sims}: finale Zugwahl weicht ab");
            checked += 1;
        }
    }
    assert!(checked >= 6, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
}

#[test]
fn gumbel_trace_collection_does_not_change_search() {
    // Task #95 (Anforderung 3) -- WICHTIGSTER Korrektheitstest fuer den
    // neuen Debug-Trace: `collect_trace=true` (also `trace=Some(..)` an
    // `build_gumbel_tree`) darf die eigentliche Suche NICHT veraendern --
    // gleicher RNG-Seed muss exakt denselben Baum (Groesse, Besuche, Q je
    // Knoten) UND dieselbe finale Zugwahl liefern wie `trace=None`.
    // Gleiches Muster wie `hybrid_search_with_equal_nets_matches_plain_search`
    // (A=B-Referenzpunkt fuer einen additiven Codepfad).
    let net = load_test_net();
    let mut setup_rng = StdRng::seed_from_u64(9595);
    let mut checked = 0;
    for gi in 0..6u64 {
        let Some(state) = random_drafting_state(gi, 12, &mut setup_rng) else { continue };
        for &sims in &[8u32, 24] {
            let mut rng_plain = StdRng::seed_from_u64(2000 + gi);
            let nodes_plain = build_net_tree(
                &net, None, &state, sims, DEFAULT_C_PUCT, false, &mut rng_plain, None, None,
                &SearchConfig::from_env(),
            );

            let mut rng_traced = StdRng::seed_from_u64(2000 + gi);
            let mut trace = GumbelTrace::default();
            let nodes_traced = build_net_tree(
                &net,
                None,
                &state,
                sims,
                DEFAULT_C_PUCT,
                false,
                &mut rng_traced,
                None,
                Some(&mut trace),
                &SearchConfig::from_env(),
            );

            assert_eq!(
                nodes_plain.len(),
                nodes_traced.len(),
                "Spiel {gi} sims={sims}: Baumgroesse weicht ab, obwohl nur Trace-Sammlung aktiviert wurde"
            );
            for (np, nt) in nodes_plain.iter().zip(nodes_traced.iter()) {
                assert_eq!(np.visits, nt.visits, "Spiel {gi} sims={sims}: Besuchszahl weicht ab");
                assert_eq!(np.value, nt.value, "Spiel {gi} sims={sims}: akkumulierter Wert weicht ab");
                assert_eq!(np.action, nt.action, "Spiel {gi} sims={sims}: Knoten-Aktion weicht ab");
                assert_eq!(np.prior, nt.prior, "Spiel {gi} sims={sims}: Prior weicht ab");
            }
            let action_plain =
                select_final_root_child(&nodes_plain).and_then(|i| nodes_plain[i].action.clone());
            let action_traced =
                select_final_root_child(&nodes_traced).and_then(|i| nodes_traced[i].action.clone());
            assert_eq!(action_plain, action_traced, "Spiel {gi} sims={sims}: finale Zugwahl weicht ab");

            // Trace selbst muss sinnvoll befuellt sein (sonst waere der
            // Paritaetstest trivial, weil gar kein Trace-Code lief).
            assert!(!trace.top_m.is_empty(), "Spiel {gi} sims={sims}: Top-m-Trace ist leer");
            assert!(!trace.finalists.is_empty(), "Spiel {gi} sims={sims}: Finalisten-Trace ist leer");
            assert!(trace.root_value.is_some(), "Spiel {gi} sims={sims}: Root-Value-Debug fehlt");

            checked += 1;
        }
    }
    assert!(checked >= 6, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
}

#[test]
fn net_leaf_eval_is_invariant_to_which_player_is_flagged_current() {
    // Kernbehauptung des Kollegen-Verdachts (Perspektivfehler): flippt man
    // NUR `current_player` an einem ansonsten identischen Zustand, MUSS
    // `net_leaf_eval` (das intern ohnehin beide Perspektiven per zwei
    // Forward-Pässen auswertet und fest auf [Spieler0, Spieler1] einsortiert)
    // exakt dasselbe Ergebnis liefern -- unabhaengig davon, wer gerade
    // "current_player" ist. Ein Perspektiv-/Plumbing-Bug wuerde diese
    // Invariante brechen.
    let net = load_test_net();
    let mut rng = StdRng::seed_from_u64(2026);
    let mut checked = 0;
    for gi in 0..10u64 {
        let Some(state) = random_drafting_state(gi, 15, &mut rng) else { continue };
        let mut flipped = state.clone();
        flipped.current_player = 1 - flipped.current_player;
        let a = net_leaf_eval(&net, &state);
        let b = net_leaf_eval(&net, &flipped);
        assert!(
            (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9,
            "Spiel {gi}: net_leaf_eval haengt faelschlich von state.current_player ab -- a={a:?} b={b:?}"
        );
        checked += 1;
    }
    assert!(checked >= 5, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
}

#[test]
#[ignore = "Schwelle stammt aus der v10-Aera; seit dem Fixture-Wechsel auf den v21-Champion (2026-08-15) erst neu kalibrieren -- lief zuvor still leer-gruen, weil v10_best fehlte"]
fn net_leaf_eval_sign_mostly_agrees_with_exact_dfs_ground_truth() {
    // "Terminalnahe Zustaende mit bekanntem Sieger" (Kollegen-Vorschlag)
    // verallgemeinert: `mcts::evaluate` ist an JEDEM Drafting-Zustand ein
    // exaktes Ground-Truth-Urteil (Rundenscore + Wertungsplatten-
    // Fortschritt, dieselbe Grundlage wie das Runde-5-Alpha-Beta). Prueft
    // NICHT Genauigkeit (die ist bekanntermassen schwach, siehe Runde-1-R²
    // in STATUS.md) -- nur, ob das Netz MEHRHEITLICH auf der richtigen
    // Seite der 50%-Linie liegt. Ein echter Perspektivfehler wuerde die
    // Uebereinstimmungsrate weit unter 50% druecken (systematische
    // Umkehrung), reines Value-Rauschen bleibt darueber.
    let net = load_test_net();
    let mut rng = StdRng::seed_from_u64(4242);
    let (mut agree, mut total) = (0usize, 0usize);
    for gi in 0..40u64 {
        let Some(state) = random_drafting_state(gi, 25, &mut rng) else { continue };
        let net_vals = net_leaf_eval(&net, &state);
        let dfs_vals = crate::mcts::evaluate(&state, 0);
        // Nur werten, wenn beide Seiten ueberhaupt eine Praeferenz zeigen --
        // bei einem Gleichstand ist "Vorzeichen" nicht definiert.
        if (net_vals[0] - net_vals[1]).abs() < 1e-6 || (dfs_vals[0] - dfs_vals[1]).abs() < 1e-6 {
            continue;
        }
        total += 1;
        if (net_vals[0] > net_vals[1]) == (dfs_vals[0] > dfs_vals[1]) {
            agree += 1;
        }
    }
    assert!(total >= 10, "zu wenige auswertbare Stichproben ({total}) -- Testaufbau pruefen");
    let rate = agree as f64 / total as f64;
    eprintln!("  ℹ️  Vorzeichen-Uebereinstimmung Netz vs. DFS: {:.1}% ({agree}/{total})", rate * 100.0);
    assert!(
        rate > 0.5,
        "Vorzeichen-Uebereinstimmung Netz vs. exaktem DFS nur {:.0}% ({agree}/{total}) -- \
         das ist nicht besser als Zufall und deutet auf einen Perspektivfehler hin, nicht nur \
         auf gewöhnliches Value-Rauschen",
        rate * 100.0
    );
}

// ── Task #78 (v12c Value-Shrinkage, Platzhalter-Kalibrierung) ───────────

#[test]
fn value_shrink_per_round_table_is_monotone_and_normalized() {
    assert_eq!(VALUE_SHRINK_PER_ROUND.len(), 5);
    for w in VALUE_SHRINK_PER_ROUND.iter() {
        assert!(*w > 0.0 && *w <= 1.0, "Gewicht ausserhalb (0,1]: {w}");
    }
    for pair in VALUE_SHRINK_PER_ROUND.windows(2) {
        assert!(
            pair[1] >= pair[0] - 1e-12,
            "Tabelle muss monoton nicht-fallend sein: {:?}",
            VALUE_SHRINK_PER_ROUND
        );
    }
    assert!(
        (VALUE_SHRINK_PER_ROUND[4] - 1.0).abs() < 1e-9,
        "Runde 5 muss auf 1.0 normiert sein (keine Daempfung in der letzten Runde)"
    );
    assert!(
        VALUE_SHRINK_PER_ROUND[0] < VALUE_SHRINK_PER_ROUND[4],
        "Runde 1 muss strikt kleiner sein als Runde 5"
    );
}

#[test]
fn value_shrink_weight_maps_round_number_and_clamps_out_of_range() {
    assert_eq!(value_shrink_weight(1), VALUE_SHRINK_PER_ROUND[0]);
    assert_eq!(value_shrink_weight(2), VALUE_SHRINK_PER_ROUND[1]);
    assert_eq!(value_shrink_weight(5), VALUE_SHRINK_PER_ROUND[4]);
    // Verteidigung: Runde 0 oder >5 sollte in der Praxis nie vorkommen,
    // klemmt aber statt zu paniken.
    assert_eq!(value_shrink_weight(0), VALUE_SHRINK_PER_ROUND[0]);
    assert_eq!(value_shrink_weight(99), VALUE_SHRINK_PER_ROUND[4]);
}

#[test]
fn apply_value_shrink_matches_current_toggle_state() {
    // Task #78, robust gegen den A/B-Toggle-Flip (2026-07-23): dieser Test
    // muss bei `VALUE_SHRINK_ENABLED=false` UND `=true` gruen bleiben --
    // waehrend des Phase-B-Nachweislaufs wird die Konstante temporaer auf
    // `true` gesetzt (`cargo test --release` muss dabei gruen bleiben,
    // siehe `evaluations/STATUS.md` "v12c"-Abschnitt), danach je nach
    // Ergebnis wieder zurueckgesetzt. Bei AUS: reine Identitaet (byte-
    // identisch zum Vor-Task-#78-Verhalten). Bei AN: Runde 5 bleibt
    // Identitaet (w_5=1.0 per Normierung), fruehere Runden werden
    // sichtbar Richtung 0.5 gezogen.
    let v = [0.9, 0.05];
    if VALUE_SHRINK_ENABLED {
        assert_ne!(apply_value_shrink(v, 1), v, "bei AN muss Runde 1 sichtbar geschrumpft werden");
        let r5 = apply_value_shrink(v, 5);
        assert!(
            (r5[0] - v[0]).abs() < 1e-9 && (r5[1] - v[1]).abs() < 1e-9,
            "Runde 5 bleibt (bis auf Gleitkomma-Rauschen) Identitaet (w_5=1.0): {r5:?} vs {v:?}"
        );
    } else {
        assert_eq!(apply_value_shrink(v, 1), v);
        assert_eq!(apply_value_shrink(v, 5), v);
        assert_eq!(apply_value_shrink([0.0, 1.0], 3), [0.0, 1.0]);
    }
}

#[test]
fn round1_weight_pulls_harder_toward_half_than_round5_weight() {
    // Direkter Formel-Test (unabhaengig vom ENABLED-Toggle): mit Runde-1-
    // Gewicht muss der geschrumpfte Wert naeher an 0.5 liegen als mit
    // Runde-5-Gewicht, fuer denselben Rohwert.
    let w1 = value_shrink_weight(1);
    let w5 = value_shrink_weight(5);
    for v in [0.9, 0.1, 0.99, 0.55] {
        let shrunk1 = 0.5 + w1 * (v - 0.5);
        let shrunk5 = 0.5 + w5 * (v - 0.5);
        assert!(
            (shrunk1 - 0.5).abs() < (shrunk5 - 0.5).abs(),
            "v={v}: Runde 1 (w={w1}, ->{shrunk1}) sollte staerker Richtung 0.5 \
             gezogen werden als Runde 5 (w={w5}, ->{shrunk5})"
        );
    }
}

#[test]
fn floor_shaping_additive_is_unaffected_by_shrink_when_applied_after_it() {
    // Konstruierter Vergleich (Task #78): reproduziert exakt die
    // Reihenfolge aus `make_node` -- `apply_value_shrink` (echte
    // Produktionsfunktion) laeuft VOR dem Floor-Additiv. Das reine
    // Floor-Signal (hier durch einen repraesentativen `floor_shift`-Wert
    // ersetzt, wie ihn `floor_shaping_delta(&state).tanh() *
    // FLOOR_SHAPING_WEIGHT` liefern wuerde) darf durch den Shrink-Schritt
    // NICHT gedaempft werden, weil es danach unveraendert additiv
    // aufaddiert wird -- Kontrast zur (falschen) umgekehrten Reihenfolge.
    let base = [0.5f64, 0.5f64]; // neutraler Netz-Rohwert vor Floor-Korrektur
    let floor_shift = 0.12;
    let round1_w = value_shrink_weight(1); // staerkster Schrumpf-Fall, Worst-Case

    // Richtige Reihenfolge (wie in make_node): erst schrumpfen (hier
    // manuell mit dem Runde-1-Gewicht erzwungen, unabhaengig vom
    // ENABLED-Toggle, um die Formel selbst zu pruefen), dann Floor addieren.
    let shrunk_base = [0.5 + round1_w * (base[0] - 0.5), 0.5 + round1_w * (base[1] - 0.5)];
    let correct_order = [
        (shrunk_base[0] + floor_shift).clamp(0.0, 1.0),
        (shrunk_base[1] - floor_shift).clamp(0.0, 1.0),
    ];
    assert!(
        (correct_order[0] - shrunk_base[0] - floor_shift).abs() < 1e-9,
        "Floor-Beitrag muss exakt +floor_shift bleiben, unabhaengig vom Schrumpfgewicht"
    );
    assert!(
        (correct_order[1] - shrunk_base[1] + floor_shift).abs() < 1e-9,
        "Floor-Beitrag muss exakt -floor_shift bleiben, unabhaengig vom Schrumpfgewicht"
    );

    // Kontrast: die (falsche) umgekehrte Reihenfolge -- erst Floor
    // addieren, DANACH schrumpfen -- wuerde das exakte Floor-Signal
    // sichtbar daempfen. Zeigt, warum die gewaehlte Reihenfolge wichtig ist.
    let wrong_order_p0 = 0.5 + round1_w * ((base[0] + floor_shift).clamp(0.0, 1.0) - 0.5);
    let wrong_order_contribution = wrong_order_p0 - (0.5 + round1_w * (base[0] - 0.5));
    assert!(
        wrong_order_contribution.abs() < floor_shift - 1e-9,
        "Erwartete Daempfung bei falscher Reihenfolge (Floor vor Shrink) nicht beobachtet -- \
         Testannahme pruefen"
    );
}

// ── Floor-Shaping-Opp-Bias (Eskalationsstufe E2, PREREG_aggression_
// stilmessung.md) ────────────────────────────────────────────────────────

#[test]
fn floor_shaping_delta_ego_bias_one_matches_legacy_delta() {
    // `opp_bias=1.0` muss fuer ego=0 exakt (bit-identisch) den alten,
    // symmetrischen `floor_shaping_delta`-Wert liefern -- die Formel
    // own-1.0*opp reduziert sich exakt auf own-opp (Multiplikation mit
    // 1.0 rundet nie).
    let mut rng = StdRng::seed_from_u64(2026);
    let mut checked = 0;
    for gi in 0..8u64 {
        let Some(state) = random_drafting_state(gi, 12, &mut rng) else { continue };
        let legacy = floor_shaping_delta(&state);
        assert_eq!(
            floor_shaping_delta_ego(&state, 0, 1.0),
            legacy,
            "Spiel {gi}: ego=0, opp_bias=1.0 muss bit-identisch zu floor_shaping_delta sein"
        );
        // ego=1 bei bias=1.0 muss exakt der gespiegelte (own/opp vertauschte)
        // Wert sein -- own=theirs, opp=mine, also theirs-mine = -(mine-theirs).
        assert_eq!(
            floor_shaping_delta_ego(&state, 1, 1.0),
            -legacy,
            "Spiel {gi}: ego=1, opp_bias=1.0 muss exakt -floor_shaping_delta sein"
        );
        checked += 1;
    }
    assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
}

#[test]
fn floor_shaping_delta_ego_bias_two_doubles_opp_term() {
    // `opp_bias=2.0`: der GEGNER-Anteil geht doppelt gewichtet ein, der
    // EIGENE Anteil bleibt unveraendert -- direkter Formel-Nachweis
    // gegen die rohen Strafsummen (`floor_penalties` ueber die
    // oeffentlich sichtbare Board-Query, hier via `broken_penalty`/
    // `projected_unplaceable_penalty` nachgebaut, analog
    // `floor_shaping_delta`-Definition).
    let mut rng = StdRng::seed_from_u64(2027);
    let mut checked = 0;
    for gi in 0..8u64 {
        let Some(state) = random_drafting_state(gi, 15, &mut rng) else { continue };
        let mine = (state.players[0].broken_penalty()
            + crate::round_end::projected_unplaceable_penalty(&state.players[0])) as f64;
        let theirs = (state.players[1].broken_penalty()
            + crate::round_end::projected_unplaceable_penalty(&state.players[1])) as f64;
        let expected_ego0 = (mine - 2.0 * theirs) / FLOOR_SHAPING_SCALE;
        let expected_ego1 = (theirs - 2.0 * mine) / FLOOR_SHAPING_SCALE;
        assert!(
            (floor_shaping_delta_ego(&state, 0, 2.0) - expected_ego0).abs() < 1e-12,
            "Spiel {gi}: ego=0, opp_bias=2.0 -- own-2*opp erwartet"
        );
        assert!(
            (floor_shaping_delta_ego(&state, 1, 2.0) - expected_ego1).abs() < 1e-12,
            "Spiel {gi}: ego=1, opp_bias=2.0 -- own-2*opp (vertauscht) erwartet"
        );
        checked += 1;
    }
    assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
}

#[test]
fn floor_shaping_opp_bias_default_is_env_knob_pattern() {
    // Gleiches Muster wie `floor_shaping_weight` -- ohne gesetzte Env-Var
    // liefert der Laufzeit-Knopf exakt die Compile-Konstante.
    assert_eq!(floor_shaping_opp_bias(), FLOOR_SHAPING_OPP_BIAS);
    assert_eq!(FLOOR_SHAPING_OPP_BIAS, 1.0);
}

// ── Wertungsplatten-Shaping (Task #93) ──────────────────────────────────

#[test]
fn plate_shaping_delta_matches_scoring_progress_difference() {
    // Direkter Formel-Test: `plate_shaping_delta` muss exakt der (skalierten)
    // Differenz der stetigen Wertungsplatten-Fortschritts-Heuristik
    // entsprechen, die `mcts.rs::player_total` schon lange fuer die
    // DFS-Blattbewertung nutzt -- keine eigene Neuimplementierung, reine
    // Wiederverwendung.
    let mut rng = StdRng::seed_from_u64(93);
    let mut checked = 0;
    for gi in 0..8u64 {
        let Some(state) = random_drafting_state(gi, 14, &mut rng) else { continue };
        let expected = (scoring_progress(&state.players[0], &state.scoring_tile_ids)
            - scoring_progress(&state.players[1], &state.scoring_tile_ids))
            / PLATE_SHAPING_SCALE;
        assert!(
            (plate_shaping_delta(&state) - expected).abs() < 1e-12,
            "Spiel {gi}: plate_shaping_delta weicht von der erwarteten Formel ab"
        );
        checked += 1;
    }
    assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
}

#[test]
fn plate_shaping_disabled_is_exact_identity() {
    // Kern-Paritätstest (Task #93): bei `PLATE_SHAPING_ENABLED=false`
    // (Standard) muss `apply_plate_shaping` die Eingabe UNVERÄNDERT
    // zurückgeben -- der Additiv-Block wird komplett übersprungen (siehe
    // Funktionskommentar), nicht nur numerisch neutralisiert. Geprüft über
    // mehrere reale Stellungen (unterschiedliche Plattenfortschritte) UND
    // synthetische Extremwerte, damit auch ein grosses `plate_shaping_delta`
    // bei ENABLED=false garantiert folgenlos bleibt.
    let mut rng = StdRng::seed_from_u64(931);
    let mut checked = 0;
    for gi in 0..8u64 {
        let Some(state) = random_drafting_state(gi, 16, &mut rng) else { continue };
        for v in [[0.5f64, 0.5f64], [0.9, 0.2], [0.0, 1.0], [1.0, 0.0]] {
            let out = apply_plate_shaping(v, &state, None);
            if PLATE_SHAPING_ENABLED {
                // Falls der Toggle (Mess-Wheel-Arm) aktiv ist, muss das
                // Ergebnis weiterhin ein gueltiges [0,1]-Paar bleiben.
                assert!(out[0].is_finite() && (0.0..=1.0).contains(&out[0]));
                assert!(out[1].is_finite() && (0.0..=1.0).contains(&out[1]));
            } else {
                assert_eq!(
                    out, v,
                    "Spiel {gi}: PLATE_SHAPING_ENABLED=false muss byte-identisch zur \
                     Eingabe bleiben (v={v:?})"
                );
            }
        }
        checked += 1;
    }
    assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
}

#[test]
fn plate_shaping_marginal_isolates_parent_baseline() {
    // Marginal-Delta-Fix (Task #8, 2026-07-27): `plate_shaping_marginal`
    // muss GENAU `plate_shaping_delta(state) - plate_shaping_delta(parent)`
    // sein -- unabhaengig davon, wie GROSS die gemeinsame Baseline ist
    // (das war der Kern des Fixes: die alte Version wandte tanh auf den
    // ABSOLUTEN Wert an, wo eine grosse gemeinsame Baseline die kleine
    // Geschwister-Differenz via tanh'(baseline)->0 daempfte). Kein
    // Elternknoten (Wurzel) -> exakt 0.0.
    let mut rng = StdRng::seed_from_u64(834);
    let mut checked = 0;
    for gi in 0..8u64 {
        let Some(parent) = random_drafting_state(gi, 10, &mut rng) else { continue };
        let Some(child) = random_drafting_state(gi + 100, 11, &mut rng) else { continue };
        let expected = plate_shaping_delta(&child) - plate_shaping_delta(&parent);
        assert!(
            (plate_shaping_marginal(&child, Some(&parent)) - expected).abs() < 1e-12,
            "Spiel {gi}: marginal weicht von delta(child)-delta(parent) ab"
        );
        assert_eq!(
            plate_shaping_marginal(&child, None),
            0.0,
            "Spiel {gi}: ohne Elternknoten (Wurzel) muss marginal exakt 0 sein"
        );
        checked += 1;
    }
    assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
}

#[test]
#[cfg(not(feature = "plate_shaping"))]
fn plate_shaping_disabled_search_matches_pre_task93_tree() {
    // End-zu-Ende-Parität auf Baum-Ebene: solange `PLATE_SHAPING_ENABLED`
    // (Standard) `false` ist, muss `build_net_tree` exakt dieselben
    // Wurzel-Statistiken/Politik/Zugwahl liefern wie vor Task #93 -- da
    // `apply_plate_shaping` bei ENABLED=false reine Identität ist (siehe
    // `plate_shaping_disabled_is_exact_identity`), reicht hier der
    // Determinismus-Nachweis: zwei Läufe mit identischem Seed müssen
    // uebereinstimmen. Im Mess-Wheel-Arm (`--features plate_shaping`) ist
    // dieser Test KEIN Paritätsnachweis und wird per `#[cfg]` gar nicht
    // erst gebaut (2026-09-06, Nutzer: "#[cfg] statt if" -- der fruehere
    // Laufzeit-Skip war ein Dauer-Fehlalarm der Konventions-Regel 5).
    let net = load_test_net();
    let mut setup_rng = StdRng::seed_from_u64(9300);
    let mut checked = 0;
    for gi in 0..4u64 {
        let Some(state) = random_drafting_state(gi, 12, &mut setup_rng) else { continue };
        let mut rng_a = StdRng::seed_from_u64(2000 + gi);
        let nodes_a = build_net_tree(
            &net, None, &state, 16, DEFAULT_C_PUCT, false, &mut rng_a, None, None, &SearchConfig::from_env(),
        );
        let stats_a = root_child_stats_from_nodes(&nodes_a);
        let policy_a = root_completed_q_policy(&nodes_a);

        let mut rng_b = StdRng::seed_from_u64(2000 + gi);
        let nodes_b = build_net_tree(
            &net, None, &state, 16, DEFAULT_C_PUCT, false, &mut rng_b, None, None, &SearchConfig::from_env(),
        );
        let stats_b = root_child_stats_from_nodes(&nodes_b);
        let policy_b = root_completed_q_policy(&nodes_b);

        assert_eq!(stats_a, stats_b, "Spiel {gi}: Wurzel-Statistiken nicht deterministisch/identisch");
        assert_eq!(policy_a, policy_b, "Spiel {gi}: completed-Q-Politik nicht deterministisch/identisch");
        checked += 1;
    }
    assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
}

// ═══════════════════════════════════════════════════════════════════
// Wertungsplatten-EGO-Shaping (Nutzer-Auftrag 2026-08-10, siehe
// Modul-Kommentar bei `apply_scoring_shaping` oben) -- eigener Block,
// getrennt vom Task-#93-Plattenshaping-Block oben (andere Formel/
// Perspektive/Verdrahtung, siehe dortiger Unterschieds-Kommentar).
// ═══════════════════════════════════════════════════════════════════

#[test]
fn scoring_shaping_defaults_reproduce_existing_behavior() {
    // Grundvoraussetzung fuer JEDEN Neutralitaets-Nachweis unten: die
    // Compile-Konstanten UND die (in dieser Test-Umgebung ungesetzten)
    // Env-Var-Getter muessen exakt den "Additiv aus"-Zustand liefern.
    assert_eq!(WERTUNG_SHAPING_WEIGHT, 0.0);
    assert_eq!(WERTUNG_SHAPING_ALPHA, 2.0);
    assert_eq!(
        scoring_shaping_weight(),
        0.0,
        "Test-Voraussetzung: MOSAIC_WERTUNG_SHAPING_W darf hier nicht gesetzt sein"
    );
    assert_eq!(
        scoring_shaping_alphas(),
        [2.0; 8],
        "Test-Voraussetzung: MOSAIC_WERTUNG_ALPHA darf hier nicht gesetzt sein"
    );
    // Runden-Verstaerkung ist standardmaessig AUS -- sonst waere der
    // Blattwert rundenabhaengig, ohne dass jemand einen Knopf gedreht hat.
    assert_eq!(
        scoring_round_gain(),
        0.0,
        "Test-Voraussetzung: MOSAIC_WERTUNG_ROUND_GAIN darf hier nicht gesetzt sein"
    );
}

#[test]
fn apply_scoring_shaping_with_zero_weight_is_exact_identity() {
    // Kern-Neutralitaetsnachweis auf reiner Formel-Ebene (Ersatz fuer die
    // Python-Paritaetsprobe, die hier nicht laufen darf -- sie prueft das
    // INSTALLIERTE Wheel, Installieren ist waehrend des laufenden
    // Cache-Neubaus/Trainings gesperrt): bei `w=0.0` MUSS `value`
    // unveraendert zurueckkommen -- kein `scoring_progress_alpha`-Aufruf,
    // kein `tanh`, keine Rundung. Ueber mehrere reale Stellungen UND
    // synthetische Extremwerte, gleiches Muster wie
    // `plate_shaping_disabled_is_exact_identity`.
    let mut rng = StdRng::seed_from_u64(8110);
    let mut checked = 0;
    for gi in 0..8u64 {
        let Some(state) = random_drafting_state(gi, 16, &mut rng) else { continue };
        for v in [[0.5f64, 0.5f64], [0.9, 0.2], [0.0, 1.0], [1.0, 0.0]] {
            let out = apply_scoring_shaping_full(v, &state, &[0.0; 8], &[2.0; 8], 0.0, 0.0, 0.0, false);
            assert_eq!(out, v, "Spiel {gi}: w=0.0 muss byte-identisch zur Eingabe bleiben (v={v:?})");
            // Auch bei einem exotischen `alpha` darf `w=0.0` NICHTS
            // veraendern -- der Fruehausstieg greift VOR jedem
            // `alpha`-Gebrauch.
            let out2 = apply_scoring_shaping_full(v, &state, &[0.0; 8], &[7.0; 8], 0.0, 0.0, 0.0, false);
            assert_eq!(out2, v);
        }
        checked += 1;
    }
    assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
}

#[test]
fn scoring_shaping_disabled_by_default_is_exact_identity() {
    // Gleicher Nachweis wie oben, aber ueber den tatsaechlichen
    // Env-Var-lesenden Wrapper `apply_scoring_shaping` (genau die
    // Funktion, die `net_leaf_eval`/`make_node` aufrufen) -- in dieser
    // Test-Umgebung ist `MOSAIC_WERTUNG_SHAPING_W` ungesetzt, also muss
    // dies exakt dem Default-Pfad entsprechen.
    let mut rng = StdRng::seed_from_u64(8111);
    let mut checked = 0;
    for gi in 0..8u64 {
        let Some(state) = random_drafting_state(gi, 16, &mut rng) else { continue };
        for v in [[0.5f64, 0.5f64], [0.9, 0.2], [0.0, 1.0], [1.0, 0.0]] {
            assert_eq!(apply_scoring_shaping(v, &state), v);
        }
        checked += 1;
    }
    assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
}

#[test]
fn net_leaf_eval_matches_pre_scoring_shaping_path_when_weight_is_zero() {
    // Staerkster verfuegbarer Neutralitaets-Nachweis: rekonstruiert den
    // `net_leaf_eval`-Rechenweg exakt bis VOR den neuen
    // `apply_scoring_shaping`-Aufruf (Mover-/Gegner-Forward-Pass +
    // `blended_leaf_win_prob` + `apply_value_shrink`, alles unveraendert)
    // und vergleicht bit-genau gegen den TATSAECHLICHEN
    // `net_leaf_eval`-Output. Gleiches Muster wie der Alt-Pfad-Nachweis
    // aus Task #28 fuer den `blended_leaf_win_prob`-Blend (dessen
    // netzgebundene Haelfte ist am 2026-09-20 entfallen, weil ihr Modell
    // nicht mehr im Baum liegt; PREREG_code_cleanup_closeout par.8g).
    let net = load_test_net();
    assert_eq!(
        scoring_shaping_weight(),
        0.0,
        "Test-Voraussetzung: MOSAIC_WERTUNG_SHAPING_W darf hier nicht gesetzt sein"
    );

    let mut rng = StdRng::seed_from_u64(8100);
    let mut checked = 0;
    for gi in 0..10u64 {
        let Some(state) = random_drafting_state(gi, 14, &mut rng) else { continue };
        let actual = net_leaf_eval(&net, &state);

        // Alt-Pfad (Stand VOR diesem Additiv): identische Vorstufe, aber
        // OHNE den anschliessenden `apply_scoring_shaping`-Aufruf.
        let feats = crate::features::features_for_net(&net, &state);
        let mut flipped = state.clone();
        flipped.current_player = 1 - state.current_player;
        let other_feats = crate::features::features_for_net(&net, &flipped);
        let (
            (_l, value, _m, points, opp_points, _own),
            (_ol, o_value, _om, o_points, o_opp_points, _o_own),
        ) = net.eval_pair_ex(&feats, &other_feats).expect("eval_pair_ex (Alt-Pfad)");
        let mover_val = blended_leaf_win_prob(&value, &points, &opp_points);
        let other_val = blended_leaf_win_prob(&o_value, &o_points, &o_opp_points);
        let raw = if state.current_player == 0 { [mover_val, other_val] } else { [other_val, mover_val] };
        let expected = apply_value_shrink(raw, state.round_number);

        assert_eq!(actual, expected, "Spiel {gi}: net_leaf_eval weicht bei w=0 vom Alt-Pfad ab");
        checked += 1;
    }
    assert!(checked >= 6, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
}

#[test]
fn apply_scoring_shaping_with_is_per_player_absolute_not_ego_only() {
    // Nutzer-Korrektur 2026-08-11: "ego-only" (nur der ziehende Spieler
    // bekommt einen Zuschlag) war eine FALSCHE Lesart der urspruenglichen
    // Vorgabe -- beide Spieler bekommen unabhaengig je einen Zuschlag aus
    // ihrem EIGENEN Brett (`state.players[i]`), sonst wuerde die Suche
    // annehmen, der GEGNER ignoriere die Wertungsplatten (dieselbe
    // Self-Play-Blindheit wie ausserhalb der Suche). Beweist drei
    // Eigenschaften in einem Test:
    //   1. die EXAKTE Formel je Spieler-Index `i`:
    //      `clamp(value[i] + w * tanh(scoring_progress_alpha(players[i],
    //      scoring_tile_ids, alpha) / WERTUNG_SHAPING_SCALE), 0, 1)`.
    //   2. Index 0 haengt AUSSCHLIESSLICH von `players[0]` ab -- ein
    //      Tausch von `players[1]` (Gegnerbrett) darf Index 0 NICHT
    //      veraendern (kein Cross-Term zwischen den Spielern).
    //   3. UMKEHRUNG (das war die vom Nutzer explizit verlangte
    //      Ergaenzung): derselbe Tausch MUSS Index 1 veraendern, sofern
    //      sich `scoring_progress_alpha` fuer `players[1]` tatsaechlich
    //      unterscheidet -- der Gegner-Fortschritt fliesst also SEHR
    //      wohl in den Blattwert ein, nur eben ausschliesslich ueber
    //      SEINEN EIGENEN Index, nicht in Index 0.
    let w = 0.4;
    let alpha = 1.5;
    let mut rng = StdRng::seed_from_u64(5551);
    let mut checked = 0;
    let mut index1_changed = 0;
    for gi in 0..8u64 {
        let Some(state_a) = random_drafting_state(gi, 12, &mut rng) else { continue };
        let Some(state_b) = random_drafting_state(gi + 500, 13, &mut rng) else { continue };
        let mut hybrid = state_a.clone();
        hybrid.players[1] = state_b.players[1].clone();

        for s in [&state_a, &hybrid] {
            let v = [0.5, 0.5];
            let out = apply_scoring_shaping_full(v, s, &[w; 8], &[alpha; 8], 0.0, 0.0, 0.0, false);
            for i in 0..2 {
                // Seit der Zusammenfuehrung (2026-08-11) traegt der Term ALLE
                // acht Kriterien: die gegateten sieben plus den
                // Spezialfeld-Anteil mit `alphas[6]` als Exponent. Die
                // Erwartung muss beides spiegeln, sonst prueft der Test eine
                // Formel, die es nicht mehr gibt.
                let alphas = [alpha; 8];
                let pts = crate::scoring::scoring_progress_per_criterion(
                    &s.players[i], &s.scoring_tile_ids, &alphas, s.round_number, 0.0,
                ) + crate::scoring::unlock_progress_beta(
                    &s.players[i], &s.scoring_tile_ids, alpha,
                );
                let expected = (v[i] + w * (pts / WERTUNG_SHAPING_SCALE).tanh()).clamp(0.0, 1.0);
                assert!(
                    (out[i] - expected).abs() < 1e-12,
                    "Spiel {gi}: Index {i} weicht von der Formel ab (out={out:?})"
                );
            }
        }

        let out_a = apply_scoring_shaping_full([0.5, 0.5], &state_a, &[w; 8], &[alpha; 8], 0.0, 0.0, 0.0, false);
        let out_hybrid = apply_scoring_shaping_full([0.5, 0.5], &hybrid, &[w; 8], &[alpha; 8], 0.0, 0.0, 0.0, false);
        // (2) Index 0 unveraendert -- `players[0]` ist zwischen `state_a`
        // und `hybrid` identisch geblieben.
        assert_eq!(
            out_a[0], out_hybrid[0],
            "Spiel {gi}: Index 0 haengt faelschlich vom GEGNERBRETT ab"
        );
        // (3) Index 1 reagiert -- nur zaehlen/pruefen, wenn die beiden
        // Bretter tatsaechlich unterschiedlichen Fortschritt haben
        // (sonst waere eine Gleichheit kein Gegenbeweis, nur Zufall).
        let ges = |st: &GameState| {
            let a = [alpha; 8];
            crate::scoring::scoring_progress_per_criterion(
                &st.players[1], &st.scoring_tile_ids, &a, st.round_number, 0.0)
            + crate::scoring::unlock_progress_beta(&st.players[1], &st.scoring_tile_ids, alpha)
        };
        let pts_a1 = ges(&state_a);
        let pts_b1 = ges(&hybrid);
        if (pts_a1 - pts_b1).abs() > 1e-9 {
            assert_ne!(
                out_a[1], out_hybrid[1],
                "Spiel {gi}: Index 1 MUSS auf den Brett-Tausch reagieren (per-Spieler-absolut, nicht ego-only)"
            );
            index1_changed += 1;
        }
        checked += 1;
    }
    assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");

    // Teil 3 DETERMINISTISCH, nicht aus Zufallsstellungen (Aenderung
    // 2026-08-11): seit Kriterium 6 aus `scoring_progress_alpha` heraus ist
    // (es haelt `unlock_progress_beta`, sonst Doppelzaehlung), liefert die
    // Funktion auf FRUEHEN Drafting-Stellungen fuer beide Seiten 0 -- alle
    // konjunktiven Kriterien brauchen Kuppelfuellung, und die gibt es dort
    // noch nicht. Der Zufallsaufbau konnte die Eigenschaft damit nicht mehr
    // belegen (`index1_changed` blieb 0, der Waechter des Tests hat das
    // korrekt gemeldet statt still durchzulaufen). Statt den Waechter
    // aufzuweichen: dieselbe Aussage deterministisch, Muster wie im
    // Nachbartest `..._both_sides_gain_no_antisymmetry`.
    let mut rng2 = StdRng::seed_from_u64(70012);
    let mut det = setup_new_game(names(), 0, &mut rng2);
    det.scoring_tile_ids = vec![4]; // linear, positiv fuer jedes n>0
    det.players[0] = board_with_border_fill(3);
    det.players[1] = board_with_border_fill(2);
    let mut det_swapped = det.clone();
    det_swapped.players[1] = board_with_border_fill(5); // NUR Gegnerbrett anders

    let o1 = apply_scoring_shaping_full([0.5, 0.5], &det, &[w; 8], &[alpha; 8], 0.0, 0.0, 0.0, false);
    let o2 = apply_scoring_shaping_full([0.5, 0.5], &det_swapped, &[w; 8], &[alpha; 8], 0.0, 0.0, 0.0, false);
    assert_eq!(o1[0], o2[0], "Index 0 darf nicht vom Gegnerbrett abhaengen");
    assert_ne!(
        o1[1], o2[1],
        "Index 1 MUSS auf den Gegnerbrett-Tausch reagieren (per-Spieler-absolut, nicht ego-only)"
    );
    assert!(o2[1] > o1[1], "mehr Gegnerfortschritt muss Index 1 ERHOEHEN, nicht senken");
    let _ = index1_changed;
}

#[test]
fn apply_scoring_shaping_with_both_sides_gain_no_antisymmetry() {
    // Waechter gegen eine Rueckkehr zur `apply_plate_shaping`-Form
    // (`[+shift, -shift]`): wenn BEIDE Spieler Wertungsplatten-
    // Fortschritt haben, muessen BEIDE Indizes STEIGEN (nicht einer rauf,
    // der andere runter) -- die Zuschlaege sind unabhaengig und typisch
    // beide positiv, nicht komplementaer. Deterministischer Aufbau (statt
    // zufaellig gesuchter Stellungen, die haeufig nur auf EINER Seite
    // Fortschritt haben) ueber `board_with_border_fill` -- Kriterium 4
    // ist linear, aber positiv fuer JEDES `n>0`, das reicht hier.
    let mut rng = StdRng::seed_from_u64(70011);
    let mut state = setup_new_game(names(), 0, &mut rng);
    state.players[0] = board_with_border_fill(3);
    state.players[1] = board_with_border_fill(2);
    state.scoring_tile_ids = vec![4];

    let p0 = crate::scoring::scoring_progress_alpha(&state.players[0], &state.scoring_tile_ids, 2.0);
    let p1 = crate::scoring::scoring_progress_alpha(&state.players[1], &state.scoring_tile_ids, 2.0);
    assert!(p0 > 0.0 && p1 > 0.0, "Testaufbau: beide Seiten brauchen echten Fortschritt (p0={p0}, p1={p1})");

    let out = apply_scoring_shaping_full([0.5, 0.5], &state, &[0.5; 8], &[2.0; 8], 0.0, 0.0, 0.0, false);
    assert!(out[0] > 0.5, "Index 0 sollte steigen (p0={p0}), war {}", out[0]);
    assert!(out[1] > 0.5, "Index 1 sollte steigen (p1={p1}), war {}", out[1]);
}

/// Baut ein `PlayerBoard` mit EXAKT `n` gefuellten Zellen in der 6x6-
/// Zeile 0 (`n` in 0..=6) -- Zeile 0 ist zur Gaenze Rand (`r==0`), also
/// liefert Kriterium 4 (`border_fill`, LINEAR/kein Exponent in
/// `scoring_progress_alpha`) fuer dieses Brett exakt `n` zurueck. Nutzt
/// bis zu 3 Slots (`sr=0`, `sc=0..2`, je 2 Zellen ueber `si` in
/// `{0,1}` -- siehe `build_grid`s Index-Mapping).
fn board_with_border_fill(n: usize) -> crate::board::PlayerBoard {
    let mut p = crate::board::PlayerBoard::new(0, "P");
    let pool = crate::dome::build_dome_tile_pool();
    let mut remaining = n;
    for sc in 0..3usize {
        if remaining == 0 {
            break;
        }
        let mut t = pool[sc].clone();
        for (si, sp) in t.spaces.iter_mut().enumerate() {
            if si / 2 != 0 || remaining == 0 {
                continue;
            }
            match sp.space_type {
                crate::dome::SpaceType::Special => {
                    sp.is_locked = false;
                    sp.placed_special = true;
                }
                crate::dome::SpaceType::Wild => sp.placed_color = Some(TileColor::Rot),
                crate::dome::SpaceType::Normal => sp.placed_color = sp.required_color,
            }
            remaining -= 1;
        }
        p.dome_grid.place_dome_tile(t, 0, sc).unwrap();
    }
    assert_eq!(remaining, 0, "Testaufbau: nicht genug Platz fuer n={n} (max. 6)");
    p
}

#[test]
fn apply_scoring_shaping_with_rejects_difference_form_same_margin_different_level() {
    // Waechter gegen die AUSDRUECKLICH VERBOTENE `mine-minus-theirs`-Form
    // (stehende Nutzer-Anforderung: "ohne Differenzrechnung ... sonst ist
    // 55 vs. 50 schlechter als 30 vs. 15"). Kriterium 4 (`border_fill`)
    // ist LINEAR -- ideal, um einen EXAKTEN Vorsprung zu konstruieren:
    // Paar "low" hat Vorsprung 1-0=1, Paar "high" hat Vorsprung 5-4=1 --
    // GLEICHER Vorsprung, aber unterschiedliches Niveau. Eine
    // `mine-minus-theirs`-Formel waere fuer beide Paare IDENTISCH (der
    // Vorsprung ist ja gleich); die tatsaechliche (absolute, je Spieler
    // unabhaengige) Formel muss UNTERSCHIEDLICHE Werte liefern.
    let mut rng = StdRng::seed_from_u64(70012);
    let mut low = setup_new_game(names(), 0, &mut rng);
    low.players[0] = board_with_border_fill(1);
    low.players[1] = board_with_border_fill(0);
    low.scoring_tile_ids = vec![4];

    let mut high = setup_new_game(names(), 0, &mut rng);
    high.players[0] = board_with_border_fill(5);
    high.players[1] = board_with_border_fill(4);
    high.scoring_tile_ids = vec![4];

    // Vorbedingung: gleicher Vorsprung in beiden Paaren.
    let margin_low = crate::scoring::scoring_progress_alpha(&low.players[0], &low.scoring_tile_ids, 2.0)
        - crate::scoring::scoring_progress_alpha(&low.players[1], &low.scoring_tile_ids, 2.0);
    let margin_high = crate::scoring::scoring_progress_alpha(&high.players[0], &high.scoring_tile_ids, 2.0)
        - crate::scoring::scoring_progress_alpha(&high.players[1], &high.scoring_tile_ids, 2.0);
    assert!(
        (margin_low - margin_high).abs() < 1e-9,
        "Testaufbau: Vorsprung sollte in beiden Faellen 1 sein (low={margin_low}, high={margin_high})"
    );

    let out_low = apply_scoring_shaping_full([0.5, 0.5], &low, &[0.5; 8], &[2.0; 8], 0.0, 0.0, 0.0, false);
    let out_high = apply_scoring_shaping_full([0.5, 0.5], &high, &[0.5; 8], &[2.0; 8], 0.0, 0.0, 0.0, false);
    assert!(
        (out_low[0] - out_high[0]).abs() > 1e-6,
        "gleicher Vorsprung, unterschiedliches Niveau MUSS unterschiedliche Werte liefern \
         (Differenzform-Verdacht): low={out_low:?} high={out_high:?}"
    );
}

#[test]
fn apply_scoring_shaping_with_clamps_extreme_shifts_to_unit_interval() {
    // `tanh` allein haelt den Shift schon in `(-w, w)`, aber bei grossem
    // `w` (> 0.5) kann `value[i] + shift` trotzdem ausserhalb `[0,1]`
    // rutschen -- muss wie die bestehende Floor-/Platten-Additiv-Logik
    // geklemmt werden.
    let mut rng = StdRng::seed_from_u64(8112);
    let Some(state) = random_drafting_state(0, 16, &mut rng) else {
        panic!("Testaufbau: random_drafting_state lieferte keinen Zustand");
    };
    let out_hi = apply_scoring_shaping_full([0.95, 0.05], &state, &[5.0; 8], &[2.0; 8], 0.0, 0.0, 0.0, false);
    let out_lo = apply_scoring_shaping_full([0.05, 0.95], &state, &[5.0; 8], &[2.0; 8], 0.0, 0.0, 0.0, false);
    for v in out_hi.iter().chain(out_lo.iter()) {
        assert!((0.0..=1.0).contains(v), "Shift muss auf [0,1] geklemmt sein, war {v}");
    }
}

// ── Baustein 3: MOSAIC_WERTUNG_SCALE_PROFILE (PREREG_shaping_scale_per_round.md) ──

/// Default (Env-Var ungesetzt) muss aus sein.
#[test]
fn scoring_scale_profile_active_defaults_to_off() {
    assert!(
        !scoring_scale_profile_active(),
        "MOSAIC_WERTUNG_SCALE_PROFILE muss bei ungesetzter Env-Var aus sein (Bestandsverhalten)"
    );
}

/// (a) `scoring_scale_for_round` reproduziert bei inaktivem Profil in
/// JEDER Runde exakt die alte feste Konstante -- unabhaengig von der
/// Runde. Alte Konstante hier bewusst als Literal nachgebaut, nicht aus
/// `WERTUNG_SHAPING_SCALE` gelesen (REGEL 0: der Test darf eine falsche
/// Aenderung an der Konstante nicht mitfeiern).
#[test]
fn scoring_scale_for_round_is_always_the_old_constant_with_inactive_profile() {
    const ALTE_KONSTANTE: f64 = 50.0;
    for r in 1..=5u32 {
        assert_eq!(
            scoring_scale_for_round(r, false),
            ALTE_KONSTANTE,
            "Runde {r}: inaktives Profil muss immer den flachen Nenner 50 liefern"
        );
    }
    // Auch ausserhalb 1..5 (Clamp-Pfad) bei inaktivem Profil unveraendert.
    assert_eq!(scoring_scale_for_round(0, false), ALTE_KONSTANTE);
    assert_eq!(scoring_scale_for_round(9, false), ALTE_KONSTANTE);
}

/// (b) Aktives Profil liefert je Runde `50 * profil_r` aus par.4 und
/// weicht damit von der flachen Konstante ab (ausser evtl. bei
/// Rundungszufall, hier durch die konkreten par.4-Werte ausgeschlossen).
#[test]
fn scoring_scale_for_round_follows_par4_with_active_profile() {
    let expected = [4.15, 8.6, 16.35, 25.75, 41.25];
    for (idx, &e) in expected.iter().enumerate() {
        let r = (idx + 1) as u32;
        let got = scoring_scale_for_round(r, true);
        assert!(
            (got - e).abs() < 1e-9,
            "Runde {r}: erwartet SCALE_r={e} (par.4), war {got}"
        );
        assert_ne!(got, WERTUNG_SHAPING_SCALE, "Runde {r}: aktives Profil darf nicht auf dem flachen Nenner liegen");
    }
}

/// Clamp-Pfad bei aktivem Profil: Runde 0/9 muessen auf Runde 1/5 fallen
/// (gleiche Klemmung wie die bestehende `t`-Berechnung im Wertungs-Pfad).
#[test]
fn scoring_scale_for_round_clamps_outside_1_to_5() {
    assert_eq!(scoring_scale_for_round(0, true), scoring_scale_for_round(1, true));
    assert_eq!(scoring_scale_for_round(9, true), scoring_scale_for_round(5, true));
}

/// (a) FORMEL-BELEG: `apply_scoring_shaping_full` mit `scale_profile_active
/// = false` reproduziert bitgleich die ALTE Formel `tanh(pts/50)` -- exakt
/// derselbe Aufbau wie der bestehende Formel-Beleg-Test oben, nur mit der
/// ausdruecklichen Behauptung "Default aendert nichts".
#[test]
fn apply_scoring_shaping_full_with_inactive_profile_reproduces_old_formula_bit_exactly() {
    const ALTE_KONSTANTE: f64 = 50.0;
    let mut rng = StdRng::seed_from_u64(20260819200);
    let Some(state) = random_drafting_state(11, 16, &mut rng) else {
        panic!("Testaufbau: random_drafting_state lieferte keinen Zustand");
    };
    let w = 0.4;
    let alpha = 1.5;
    let v = [0.5, 0.5];
    let out = apply_scoring_shaping_full(v, &state, &[w; 8], &[alpha; 8], 0.0, 0.0, 0.0, false);
    for i in 0..2 {
        let alphas = [alpha; 8];
        let pts = crate::scoring::scoring_progress_per_criterion(
            &state.players[i], &state.scoring_tile_ids, &alphas, state.round_number, 0.0,
        ) + crate::scoring::unlock_progress_beta(
            &state.players[i], &state.scoring_tile_ids, alpha,
        );
        let expected = (v[i] + w * (pts / ALTE_KONSTANTE).tanh()).clamp(0.0, 1.0);
        assert!(
            (out[i] - expected).abs() < 1e-12,
            "Index {i}: inaktives Profil muss bitgleich tanh(pts/50) liefern (out={out:?})"
        );
    }
}

/// (b) Aktives Profil AENDERT das Ergebnis gegenueber inaktivem Profil,
/// wenn ein Wertungsplatten-Gewicht > 0 gesetzt ist. DETERMINISTISCHER
/// Aufbau statt Zufallsstellung (gleiches Muster wie Teil 3 des
/// Geschwister-Tests oben, `board_with_border_fill` + Kriterium 4 --
/// linear, garantiert positiv fuer JEDES `n>0`, unabhaengig von der
/// Runde -- eine Zufallsstellung koennte zufaellig 0 Fortschritt haben
/// und den Test scheinlos gruen machen).
#[test]
fn apply_scoring_shaping_full_with_active_profile_changes_the_result() {
    let mut rng = StdRng::seed_from_u64(70099);
    let mut state = setup_new_game(names(), 0, &mut rng);
    state.round_number = 3;
    state.scoring_tile_ids = vec![4]; // linear, positiv fuer jedes n>0
    state.players[0] = board_with_border_fill(3);
    state.players[1] = board_with_border_fill(2);
    let w = 0.4;
    let alpha = 1.5;
    let v = [0.5, 0.5];
    let out_aus = apply_scoring_shaping_full(v, &state, &[w; 8], &[alpha; 8], 0.0, 0.0, 0.0, false);
    let out_an = apply_scoring_shaping_full(v, &state, &[w; 8], &[alpha; 8], 0.0, 0.0, 0.0, true);
    assert_ne!(
        out_aus, out_an,
        "aktives Profil muss das Ergebnis gegenueber dem flachen Default veraendern (Runde 3, w={w})"
    );
}

/// par.6a-Praezisierung, geprueft: der Strafleisten-Term (`floor_w`) und
/// der Tiling-Term (`tiling_w`) bleiben auf dem FLACHEN Nenner, auch wenn
/// das Profil aktiv ist -- alle Wertungsplatten-Gewichte hier auf 0, NUR
/// `floor_w`/`tiling_w` gesetzt, damit der Test ausschliesslich deren
/// Pfad trifft. ZWEI Belege: (1) profil AN/AUS darf den Output nicht
/// unterscheiden, (2) der Output bei aktivem Profil muss trotzdem exakt
/// der FLACHEN Formel entsprechen -- (2) bleibt auch dann aussagekraeftig,
/// wenn `projected_unplaceable_penalty`/`tiling_potenzial` fuer diese
/// konkrete Zufallsstellung 0 sein sollten (Praezedenz: `PREREG_shaping_
/// scale_per_round.md` par.6a Fund 2 -- beide sind in Self-Play-Stichproben
/// oft 0), weil die Formel unabhaengig vom Wert geprueft wird.
#[test]
fn apply_scoring_shaping_full_floor_and_tiling_term_stay_on_flat_denominator_with_active_profile() {
    const ALTE_KONSTANTE: f64 = 50.0;
    let mut rng = StdRng::seed_from_u64(20260819202);
    let Some(mut state) = random_drafting_state(15, 16, &mut rng) else {
        panic!("Testaufbau: random_drafting_state lieferte keinen Zustand");
    };
    state.round_number = 3;
    let v = [0.5, 0.5];
    let floor_w = 0.3;
    let tiling_w = 0.2;
    let out_aus = apply_scoring_shaping_full(v, &state, &[0.0; 8], &[2.0; 8], 0.0, floor_w, tiling_w, false);
    let out_an = apply_scoring_shaping_full(v, &state, &[0.0; 8], &[2.0; 8], 0.0, floor_w, tiling_w, true);
    assert_eq!(
        out_aus, out_an,
        "Strafleisten-/Tiling-Term duerfen sich NICHT aendern, wenn nur das Profil umgeschaltet wird \
         (par.6a: beide bleiben auf dem flachen Nenner)"
    );
    for i in 0..2 {
        let floor_pts = crate::round_end::projected_unplaceable_penalty(&state.players[i]) as f64;
        let tiling_pts = tiling_potenzial(&state, i);
        let expected = (v[i]
            + floor_w * (floor_pts / ALTE_KONSTANTE).tanh()
            + tiling_w * (tiling_pts / ALTE_KONSTANTE).tanh())
        .clamp(0.0, 1.0);
        assert!(
            (out_an[i] - expected).abs() < 1e-12,
            "Index {i}: Strafleisten-/Tiling-Term bei AKTIVEM Profil muessen trotzdem exakt der \
             flachen Formel tanh(x/50) folgen (out_an={out_an:?})"
        );
    }
}

// ═══════════════════════════════════════════════════════════════════
// Freischalt-Shaping (Nutzer-Auftrag 2026-08-10, `watchlist_v20_
// zwischenlese.md` Abschnitt 2) -- eigener Block, gleiches Muster wie
// das Wertungsplatten-EGO-Shaping oben, aber eigener Knopf/eigene Formel
// (`unlock_progress_beta`, siehe dortiger Modul-Kommentar).
// ═══════════════════════════════════════════════════════════════════

#[test]
fn alte_unlock_knoepfe_sind_zurueckgebaut() {
    // Seit der Zusammenfuehrung 2026-08-11 gibt es NUR NOCH ein Gewicht
    // (`MOSAIC_WERTUNG_SHAPING_W`) und alpha[6] als Spezialfeld-Exponent.
    // Die alten Getter sind entfernt -- ein still wirkungsloser Regler ist
    // gefaehrlicher als ein fehlender, weil jemand ihn setzt, ein H0 liest
    // und auf den Term schliesst. Wer die alten Variablen setzt, bekommt
    // jetzt eine Meldung auf stderr (siehe `scoring_shaping_alphas`).
    //
    // Die Compile-Konstanten bleiben als Dokumentation der Default-Werte.
    assert_eq!(UNLOCK_SHAPING_WEIGHT, 0.0);
    assert_eq!(UNLOCK_SHAPING_BETA, 2.0);
    // Und der zusammengefuehrte Term ist bei Default-Gewicht inert:
    let mut rng = StdRng::seed_from_u64(4711);
    let state = setup_new_game(names(), 0, &mut rng);
    let v = [0.42, 0.58];
    assert_eq!(apply_scoring_shaping(v, &state), v,
               "bei MOSAIC_WERTUNG_SHAPING_W=0 muss der Blattwert unveraendert bleiben");
}

#[test]
fn merged_shaping_is_exact_identity_by_default() {
    let mut rng = StdRng::seed_from_u64(9111);
    let mut checked = 0;
    for gi in 0..8u64 {
        let Some(state) = random_drafting_state(gi, 16, &mut rng) else { continue };
        for v in [[0.5f64, 0.5f64], [0.9, 0.2], [0.0, 1.0], [1.0, 0.0]] {
            // Nach der Zusammenfuehrung 2026-08-11 gibt es keinen eigenen
            // Unlock-Aufruf mehr -- geprueft wird der EINE Term, der jetzt
            // alle acht Kriterien traegt.
            assert_eq!(apply_scoring_shaping(v, &state), v);
        }
        checked += 1;
    }
    assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
}

/// Punkt 5 (Verdrahtung der Partie-Streuung, verschoben nach
/// `run_net_self_play`): `set_game_shaping_weight`/`partie_gewicht_
/// aus_seed` haengen an KEINEM env-var-OnceLock (anders als
/// `scoring_scatter_max()` selbst) -- hier direkt pruefbar, ohne die
/// uebliche Cache-nach-erstem-Zugriff-Falle.
#[test]
fn set_game_shaping_weight_overrides_default_but_only_on_the_setting_thread() {
    // (1) Gesetzt auf DIESEM Thread veraendert apply_scoring_shaping die
    // sonst bei Default (alle acht Gewichte 0) unveraenderte Blattbewertung.
    let mut rng = StdRng::seed_from_u64(55001);
    let mut changed = 0;
    let mut checked = 0;
    for gi in 0..8u64 {
        let Some(state) = random_drafting_state(gi, 16, &mut rng) else { continue };
        if state.scoring_tile_ids.is_empty() {
            continue;
        }
        let v = [0.5, 0.5];
        set_game_shaping_weight(None);
        let baseline = apply_scoring_shaping(v, &state);
        set_game_shaping_weight(Some(0.7));
        let overridden = apply_scoring_shaping(v, &state);
        set_game_shaping_weight(None); // aufraeumen, sonst leckt's in Folgetests auf diesem Thread
        if overridden != baseline {
            changed += 1;
        }
        checked += 1;
    }
    assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
    assert!(changed >= 1, "GAME_WEIGHT-Override veraenderte in keinem Fall die Blattbewertung");

    // (2) Thread-Lokalitaet: gesetzt auf einem ANDEREN (Watchdog-artigen)
    // Thread bleibt der AUFRUFENDE Thread unberuehrt -- exakt die
    // Voraussetzung, unter der `run_net_self_play` die Streuung INNERHALB
    // der `run_with_watchdog`-Closure setzen muss (self_play.rs, dortiger
    // Kommentar), nicht in der aeusseren Rayon-Closure: ein Setzen auf dem
    // falschen Thread waere unbemerkt wirkungslos.
    let mut rng2 = StdRng::seed_from_u64(55002);
    let Some(state2) = random_drafting_state(0, 16, &mut rng2) else {
        panic!("Testaufbau: random_drafting_state lieferte keinen Zustand");
    };
    set_game_shaping_weight(None);
    let before = apply_scoring_shaping([0.5, 0.5], &state2);
    std::thread::spawn(|| {
        set_game_shaping_weight(Some(0.9));
    })
    .join()
    .unwrap();
    let after = apply_scoring_shaping([0.5, 0.5], &state2);
    assert_eq!(
        before, after,
        "GAME_WEIGHT eines FREMDEN Threads darf den aufrufenden Thread nicht beeinflussen"
    );
}

#[test]
fn net_leaf_eval_matches_pre_unlock_shaping_path_when_weight_is_zero() {
    // Gleiches Muster wie `net_leaf_eval_matches_pre_wertung_shaping_
    // path_when_weight_is_zero`: rekonstruiert `net_leaf_eval` bis
    // EINSCHLIESSLICH des (bei Default ebenfalls inerten) Wertungsplatten-
    // EGO-Shaping, aber OHNE den neuen `apply_unlock_shaping`-Aufruf, und
    // vergleicht bit-genau gegen den tatsaechlichen Output.
    let net = load_test_net();

    let mut rng = StdRng::seed_from_u64(9100);
    let mut checked = 0;
    for gi in 0..10u64 {
        let Some(state) = random_drafting_state(gi, 14, &mut rng) else { continue };
        let actual = net_leaf_eval(&net, &state);

        let feats = crate::features::features_for_net(&net, &state);
        let mut flipped = state.clone();
        flipped.current_player = 1 - state.current_player;
        let other_feats = crate::features::features_for_net(&net, &flipped);
        let (
            (_l, value, _m, points, opp_points, _own),
            (_ol, o_value, _om, o_points, o_opp_points, _o_own),
        ) = net.eval_pair_ex(&feats, &other_feats).expect("eval_pair_ex (Alt-Pfad)");
        let mover_val = blended_leaf_win_prob(&value, &points, &opp_points);
        let other_val = blended_leaf_win_prob(&o_value, &o_points, &o_opp_points);
        let raw = if state.current_player == 0 { [mover_val, other_val] } else { [other_val, mover_val] };
        let expected = apply_scoring_shaping(apply_value_shrink(raw, state.round_number), &state);

        assert_eq!(actual, expected, "Spiel {gi}: net_leaf_eval weicht bei w=0 vom Alt-Pfad ab");
        checked += 1;
    }
    assert!(checked >= 6, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
}

// ═══════════════════════════════════════════════════════════════════
// Task #28 (`evaluations/PREREG_task28_aggression.md`): Score-/Denial-
// Utility -- Engine-Seite (Utility-Blend, Laufzeit-Parameter, ONNX-
// Vertrag-Erkennung).
// ═══════════════════════════════════════════════════════════════════

// ── Byte-Identitaet bei w=0 (Default) gegen den Alt-Pfad ──

/// Gleicher Nachweis auf `blended_leaf_win_prob`-Ebene direkt (ohne
/// Netz/State) -- egal was in `points`/`opp_points` steht, bei `w=0`
/// muss IMMER `value_to_win_prob(value)` herauskommen (Early-Out, kein
/// zusaetzlicher Rechenpfad).
#[test]
fn blended_leaf_win_prob_with_w_zero_ignores_points_and_opp_entirely() {
    let value = vec![0.3f32];
    let wr = value_to_win_prob(&value);
    assert_eq!(blended_leaf_win_prob_with(&value, &[], &[], 0.0, 0.0, 0.0, 1.0), wr);
    assert_eq!(blended_leaf_win_prob_with(&value, &[0.9], &[], 0.0, 0.0, 0.0, 1.0), wr);
    assert_eq!(blended_leaf_win_prob_with(&value, &[0.9], &[-0.7], 0.0, 5.0, 0.0, 1.0), wr);
    assert_eq!(blended_leaf_win_prob_with(&value, &[0.9], &[-0.7], 0.0, 0.0, 0.0, 1.0), wr);
}

/// `w>0`, aber `opp_points` leer (Legacy-Modell ohne den Kopf) -> muss
/// sich wie `w=0` verhalten (Additiv-Regel, PREREG Punkt 4), NICHT wie
/// der `w>0`-Blend mit `opp_raw=0`.
#[test]
fn blended_leaf_win_prob_with_missing_opp_head_falls_back_to_legacy() {
    let value = vec![0.3f32];
    let points = vec![0.6f32];
    let wr = value_to_win_prob(&value);
    let via_missing_opp = blended_leaf_win_prob_with(&value, &points, &[], 0.5, 1.0, 0.0, 1.0);
    assert_eq!(via_missing_opp, wr, "fehlender opp-Kopf muss exakt den w=0-Legacy-Pfad liefern");
}

// ── Reine Blend-Formel (`opp_aware_points_utility`, kein Netz/ONNX) ──

#[test]
fn opp_aware_points_utility_clamps_to_valid_tanh_range() {
    // Extreme Eingaben (own+eps*opp weit ausserhalb [-1,1]) muessen auf
    // den gueltigen Tanh-Bereich geklammert werden, BEVOR auf [0,1]
    // reskaliert wird -- sonst koennte `u` selbst ausserhalb [0,1] liegen.
    let u_hi = opp_aware_points_utility(10.0, 10.0, 0.0);
    let u_lo = opp_aware_points_utility(-10.0, -10.0, 0.0);
    assert_eq!(u_hi, 1.0);
    assert_eq!(u_lo, 0.0);
}

#[test]
fn opp_aware_points_utility_zero_inputs_yield_midpoint() {
    assert_eq!(opp_aware_points_utility(0.0, 0.0, 0.0), 0.5);
    assert_eq!(opp_aware_points_utility(0.0, 0.0, 2.0), 0.5);
}

#[test]
fn opp_aware_points_utility_higher_lambda_lowers_utility_for_positive_opp() {
    // Kernanspruch der PREREG ("Denial"): bei POSITIVEM `opp_raw`
    // (Gegner steht gut) muss ein hoeheres `lambda_aggr` die Utility
    // SENKEN (staerkerer Abzug) -- Wirkrichtung des Denial-Hebels.
    let pts_raw = 0.2;
    let opp_raw = 0.5;
    let u_low_lambda = opp_aware_points_utility(pts_raw, opp_raw, 0.0);
    let u_mid_lambda = opp_aware_points_utility(pts_raw, opp_raw, 1.0);
    let u_high_lambda = opp_aware_points_utility(pts_raw, opp_raw, 2.0);
    assert!(u_low_lambda > u_mid_lambda, "u(lambda=0) sollte > u(lambda=1) sein");
    assert!(u_mid_lambda > u_high_lambda, "u(lambda=1) sollte > u(lambda=2) sein");
}

#[test]
fn opp_aware_points_utility_negative_opp_with_lambda_raises_utility() {
    // Symmetrisch: NEGATIVER `opp_raw` (Gegner steht schlecht) + Denial-
    // Abzug (`-lambda_aggr*opp_raw`) muss die Utility ANHEBEN.
    let u_no_lambda = opp_aware_points_utility(0.0, -0.5, 0.0);
    let u_with_lambda = opp_aware_points_utility(0.0, -0.5, 1.0);
    assert!(u_with_lambda > u_no_lambda);
}

#[test]
fn opp_aware_points_utility_matches_hand_calculation() {
    // Schema 20 (VALUE_OPP_EPSILON = 0, Nutzer-Entscheid 2026-08-10):
    // own_pts = 0.4 + 0.0*0.2 = 0.4; combined = 0.4 - 0.5*0.2 = 0.30;
    // u = (0.30+1)*0.5 = 0.65.
    // VORHER (eps=0.1): own_pts 0.42 -> combined 0.32 -> u 0.66. Die
    // Differenz IST die entfernte Verunreinigung -- der Test haelt sie
    // sichtbar, statt sie stillschweigend nachzuziehen.
    let u = opp_aware_points_utility(0.4, 0.2, 0.5);
    assert!((u - 0.65).abs() < 1e-12, "u={u}, erwartet 0.65");
}

/// End-zu-Ende der VOLLEN `w>0`+opp-vorhanden-Blend-Formel ueber
/// `blended_leaf_win_prob_with` (nicht nur den `opp_aware_points_utility`-
/// Kern) -- deckt zusaetzlich den `(1-w)*wr + w*u_pts`-Aussenblend ab.
#[test]
fn blended_leaf_win_prob_with_full_blend_matches_hand_calculation() {
    // wr = value_to_win_prob([0.0]) = 0.5. points=[0.4], opp=[0.2],
    // lambda_aggr=0.5 -> u_pts=0.65 (siehe Test oben, Schema 20). w=0.5 ->
    // 0.5*0.5 + 0.5*0.65 = 0.575. (Vor Schema 20: 0.58.)
    let value = vec![0.0f32];
    let points = vec![0.4f32];
    let opp_points = vec![0.2f32];
    let u = blended_leaf_win_prob_with(&value, &points, &opp_points, 0.5, 0.5, 0.0, 1.0);
    // Toleranz 1e-6 statt 1e-12 -- `value`/`points` sind `f32`-Vektoren
    // (wie reale ONNX-Outputs), die Konvertierung nach `f64` fuer die
    // Blend-Arithmetik ist nicht bit-exakt zur reinen `f64`-Handrechnung.
    assert!((u - 0.575).abs() < 1e-6, "u={u}, erwartet 0.575");
}

// ── Env-Var-Parsing (`read_f64_env`) -- eindeutige, synthetische
// Var-Namen je Test (NICHT die echten `MOSAIC_POINTS_UTILITY_W`/
// `MOSAIC_AGGR_LAMBDA`, um den Prozess-weiten `OnceLock`-Cache anderer
// Tests nicht zu beeinflussen UND um Races zwischen parallel laufenden
// Tests auf demselben Env-Var-Namen auszuschliessen). ──

#[test]
fn read_f64_env_missing_var_yields_default() {
    let name = "MOSAIC_TEST_ENV_MISSING_28A";
    std::env::remove_var(name);
    assert_eq!(read_f64_env(name, 0.0), 0.0);
    assert_eq!(read_f64_env(name, 3.5), 3.5);
}

#[test]
fn read_f64_env_valid_value_is_parsed() {
    let name = "MOSAIC_TEST_ENV_VALID_28B";
    std::env::set_var(name, "1.25");
    assert_eq!(read_f64_env(name, 0.0), 1.25);
    std::env::remove_var(name);
}

#[test]
fn read_f64_env_negative_and_whitespace_values_are_parsed() {
    let name = "MOSAIC_TEST_ENV_NEG_28C";
    std::env::set_var(name, "  -2.0  ");
    assert_eq!(read_f64_env(name, 0.0), -2.0);
    std::env::remove_var(name);
}

#[test]
fn read_f64_env_invalid_value_falls_back_to_default_no_panic() {
    let name = "MOSAIC_TEST_ENV_INVALID_28D";
    std::env::set_var(name, "not_a_number");
    // Darf nicht paniken -- Default zurueck, das Testende erreicht zu
    // haben ist bereits Teil des Nachweises.
    assert_eq!(read_f64_env(name, 0.7), 0.7);
    std::env::remove_var(name);
}

#[test]
fn read_f64_env_empty_value_falls_back_to_default_no_panic() {
    let name = "MOSAIC_TEST_ENV_EMPTY_28E";
    std::env::set_var(name, "");
    assert_eq!(read_f64_env(name, 1.1), 1.1);
    std::env::remove_var(name);
}

/// Die gecachten Laufzeit-Getter selbst muessen (in dieser Test-Umgebung,
/// in der die ECHTEN `MOSAIC_*`-Namen nie gesetzt werden) auf ihren
/// dokumentierten Default `0.0` zurueckfallen.
#[test]
fn points_utility_w_and_aggr_lambda_default_to_zero() {
    assert_eq!(points_utility_w(), 0.0);
    assert_eq!(aggr_lambda(), 0.0);
}

// ── `set_aggression_params`/`get_aggression_params` (Task #28 GUI-Regler)
// -- ANDERS als die reine Env-Var-Lese-Tests oben (`read_f64_env_*`,
// eindeutige SYNTHETISCHE Var-Namen je Test) schreiben diese Tests auf
// die ECHTEN Prozess-weiten `points_utility_w`/`aggr_lambda`-Zellen --
// das ist der ganze Punkt des Atomic-Umbaus (Live-Regler). Das ist mit
// `cargo test`s Standard-Parallelitaet (mehrere Tests im selben
// Prozess/mehreren Threads) NICHT frei von Interferenz: ein anderer,
// parallel laufender Test, der `points_utility_w()`/`aggr_lambda()`
// liest (z.B. `points_utility_w_and_aggr_lambda_default_to_zero` oben),
// kann waehrend des Test-Fensters hier einen zwischenzeitlich gesetzten
// Nicht-Default-Wert sehen. `AGGRESSION_TEST_LOCK` serialisiert
// wenigstens die Tests IN DIESER GRUPPE untereinander, UND jeder Test
// stellt den Default (0.0, 0.0) am Ende wieder her (best effort) -- ein
// vollstaendiger Ausschluss gegenueber ALLEN anderen Tests im Binary
// waere nur mit globaler Serialisierung (`--test-threads=1`) oder einem
// Mutex um wirklich jeden Lesezugriff moeglich; beides wuerde ueber
// dieses additive Feature hinausgehen. Falls dieser Test-Block spaeter
// sporadisch fehlschlaegt (Flakiness durch echte Parallelitaet), ist das
// der bekannte Kompromiss, kein neuer Bug.
static AGGRESSION_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn set_aggression_params_round_trips_valid_values() {
    let _guard = AGGRESSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_aggression_params(0.1, 2.0);
    assert_eq!(get_aggression_params(), (0.1, 2.0));
    assert_eq!(points_utility_w(), 0.1);
    assert_eq!(aggr_lambda(), 2.0);
    set_aggression_params(0.0, 0.0);
}

#[test]
fn set_aggression_params_clamps_w_to_zero_one() {
    let _guard = AGGRESSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_aggression_params(-3.5, 0.0);
    assert_eq!(get_aggression_params(), (0.0, 0.0), "w<0 muss auf 0.0 geklemmt werden");
    set_aggression_params(7.0, 0.0);
    assert_eq!(get_aggression_params(), (1.0, 0.0), "w>1 muss auf 1.0 geklemmt werden");
    set_aggression_params(0.0, 0.0);
}

#[test]
fn set_aggression_params_clamps_lambda_aggr_to_zero_five() {
    let _guard = AGGRESSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    set_aggression_params(0.0, -1.0);
    assert_eq!(get_aggression_params(), (0.0, 0.0), "lambda_aggr<0 muss auf 0.0 geklemmt werden");
    set_aggression_params(0.0, 42.0);
    assert_eq!(get_aggression_params(), (0.0, 5.0), "lambda_aggr>5 muss auf 5.0 geklemmt werden");
    set_aggression_params(0.0, 0.0);
}

#[test]
fn set_aggression_params_non_finite_inputs_fall_back_to_zero() {
    let _guard = AGGRESSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // NaN wuerde `f64::clamp` unveraendert durchlassen (siehe dessen
    // Doku) -- `set_aggression_params` muss das explizit abfangen, sonst
    // koennte ein kaputter GUI-Request die Suche mit NaN vergiften.
    set_aggression_params(f64::NAN, f64::INFINITY);
    assert_eq!(get_aggression_params(), (0.0, 0.0));
    set_aggression_params(f64::NEG_INFINITY, f64::NAN);
    assert_eq!(get_aggression_params(), (0.0, 0.0));
}

#[test]
fn set_aggression_params_boundary_values_are_kept_unclamped() {
    let _guard = AGGRESSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // Randwerte selbst (0.0/1.0 fuer w, 0.0/5.0 fuer lambda_aggr) sind
    // gueltig und duerfen NICHT durch die Klemme veraendert werden.
    set_aggression_params(1.0, 5.0);
    assert_eq!(get_aggression_params(), (1.0, 5.0));
    set_aggression_params(0.0, 0.0);
    assert_eq!(get_aggression_params(), (0.0, 0.0));
}

// ── Task #30: monotone Value-Skalen-Korrektur (`calibrate_win_prob_with`) ──

/// Die gecachten Laufzeit-Getter muessen (in dieser Test-Umgebung, in der
/// `MOSAIC_VALUE_CAL_A`/`MOSAIC_VALUE_CAL_B` nie gesetzt werden) auf ihre
/// dokumentierten Defaults `0.0`/`1.0` zurueckfallen (Identitaet).
#[test]
fn value_cal_a_and_b_default_to_identity() {
    assert_eq!(value_cal_a(), 0.0);
    assert_eq!(value_cal_b(), 1.0);
}

/// (a,b)=(0,1) muss fuer JEDES `p` in `(0,1)` exakte Identitaet liefern
/// (Early-Out, kein Logit-/Sigmoid-Roundtrip -- byte-identisch, nicht nur
/// "numerisch nah dran").
#[test]
fn calibrate_win_prob_with_identity_at_default_params() {
    for p in [0.0001, 0.05, 0.3, 0.5, 0.5000001, 0.7, 0.9999] {
        assert_eq!(
            calibrate_win_prob_with(p, 0.0, 1.0),
            p,
            "p={p}: (a,b)=(0,1) muss EXAKTE Identitaet sein (Early-Out)"
        );
    }
}

/// Randfaelle `p=0.0`/`p=1.0` muessen ebenfalls exakt (nicht nur
/// naeherungsweise) durchgereicht werden -- der Early-Out greift VOR dem
/// Clamp, ein Clamp-dann-Sigmoid-Pfad wuerde hier `EPS`/`1-EPS` statt
/// `0.0`/`1.0` liefern.
#[test]
fn calibrate_win_prob_with_identity_at_exact_boundaries() {
    assert_eq!(calibrate_win_prob_with(0.0, 0.0, 1.0), 0.0);
    assert_eq!(calibrate_win_prob_with(1.0, 0.0, 1.0), 1.0);
}

/// `B>1` muss die Kalibrierung um `p=0.5` "strecken" (schärfer machen):
/// fuer `p>0.5` ist `p' > p` (Logit>0 wird verstaerkt).
#[test]
fn calibrate_win_prob_with_b_greater_than_one_stretches_above_half() {
    let p = 0.6;
    let p_stretched = calibrate_win_prob_with(p, 0.0, 2.0);
    assert!(p_stretched > p, "b=2.0 sollte p=0.6 anheben, war {p_stretched}");
}

/// Symmetrisches Gegenstueck unterhalb 0.5: `B>1` senkt `p<0.5` weiter ab.
#[test]
fn calibrate_win_prob_with_b_greater_than_one_stretches_below_half() {
    let p = 0.4;
    let p_stretched = calibrate_win_prob_with(p, 0.0, 2.0);
    assert!(p_stretched < p, "b=2.0 sollte p=0.4 senken, war {p_stretched}");
}

/// `B<1` (Stauchung Richtung 0.5) ist das Gegenteil: `p=0.6` -> naeher an
/// 0.5 heran, nicht davon weg.
#[test]
fn calibrate_win_prob_with_b_less_than_one_shrinks_toward_half() {
    let p = 0.6;
    let p_shrunk = calibrate_win_prob_with(p, 0.0, 0.5);
    assert!(p_shrunk < p && p_shrunk > 0.5, "b=0.5 sollte p=0.6 Richtung 0.5 stauchen, war {p_shrunk}");
}

/// `A` verschiebt den Logit additiv -- bei `b=1.0` muss `A>0` JEDES `p`
/// anheben (positiver Shift), unabhaengig vom Ausgangswert.
#[test]
fn calibrate_win_prob_with_positive_a_shifts_up() {
    for p in [0.1, 0.3, 0.5, 0.7, 0.9] {
        let shifted = calibrate_win_prob_with(p, 1.0, 1.0);
        assert!(shifted > p, "p={p}: a=1.0 sollte anheben, war {shifted}");
    }
}

/// Symmetrisches Gegenstueck: `A<0` senkt JEDES `p`.
#[test]
fn calibrate_win_prob_with_negative_a_shifts_down() {
    for p in [0.1, 0.3, 0.5, 0.7, 0.9] {
        let shifted = calibrate_win_prob_with(p, -1.0, 1.0);
        assert!(shifted < p, "p={p}: a=-1.0 sollte senken, war {shifted}");
    }
}

/// Kern-Eigenschaft (PREREG-Anspruch: "aendert die Ordnung per Definition
/// NICHT"): fuer `b>0` ist `calibrate_win_prob_with` STRENG MONOTON in `p`
/// -- Stichproben-Property-Test ueber zufaellig gezogene `(p1,p2,a,b)`-
/// Quadrupel (deterministischer Seed, reproduzierbar).
#[test]
fn calibrate_win_prob_with_preserves_order_for_random_pairs_and_params() {
    let mut rng = StdRng::seed_from_u64(30001);
    let mut checked = 0;
    for _ in 0..500 {
        let p1: f64 = rng.random_range(1e-4..(1.0 - 1e-4));
        let p2: f64 = rng.random_range(1e-4..(1.0 - 1e-4));
        if (p1 - p2).abs() < 1e-9 {
            continue; // gleiche Werte sind kein Ordnungs-Test
        }
        let a: f64 = rng.random_range(-3.0..3.0);
        let b: f64 = rng.random_range(0.05..5.0); // b>0 -- Voraussetzung fuer Monotonie
        let c1 = calibrate_win_prob_with(p1, a, b);
        let c2 = calibrate_win_prob_with(p2, a, b);
        let same_order = (p1 < p2) == (c1 < c2);
        assert!(
            same_order,
            "Ordnung verletzt: p1={p1} p2={p2} a={a} b={b} -> c1={c1} c2={c2}"
        );
        checked += 1;
    }
    assert!(checked >= 400, "zu wenige gueltige Stichproben ({checked}) -- Testaufbau pruefen");
}

/// Env-Var-Parsing fuer die beiden neuen Namen -- reine `read_f64_env`-
/// Weiterverwendung (die generische Parsing-Logik ist bereits oben
/// getestet), hier nur der Vertrag "richtiger Default-Wert je Var".
#[test]
fn read_f64_env_value_cal_a_default_and_parsing() {
    let name = "MOSAIC_TEST_ENV_CAL_A_30A";
    std::env::remove_var(name);
    assert_eq!(read_f64_env(name, 0.0), 0.0);
    std::env::set_var(name, "0.75");
    assert_eq!(read_f64_env(name, 0.0), 0.75);
    std::env::remove_var(name);
}

#[test]
fn read_f64_env_value_cal_b_default_and_parsing() {
    let name = "MOSAIC_TEST_ENV_CAL_B_30B";
    std::env::remove_var(name);
    assert_eq!(read_f64_env(name, 1.0), 1.0);
    std::env::set_var(name, "1.5");
    assert_eq!(read_f64_env(name, 1.0), 1.5);
    std::env::remove_var(name);
}

#[test]
fn read_f64_env_value_cal_invalid_falls_back_to_documented_default() {
    let name_a = "MOSAIC_TEST_ENV_CAL_A_INVALID_30C";
    std::env::set_var(name_a, "nope");
    assert_eq!(read_f64_env(name_a, 0.0), 0.0);
    std::env::remove_var(name_a);

    let name_b = "MOSAIC_TEST_ENV_CAL_B_INVALID_30D";
    std::env::set_var(name_b, "nope");
    assert_eq!(read_f64_env(name_b, 1.0), 1.0);
    std::env::remove_var(name_b);
}

/// PREREG_implicit_minimax_backup.md par.1: gleiches Muster wie die
/// `read_f64_env_value_cal_*`-Tests oben -- reiner `read_f64_env`-
/// Vertragstest mit synthetischem Namen. HISTORISCHE ANMERKUNG: frueher
/// stand hier ein Hinweis, dass die prozessweit gecachte OnceLock-
/// Variante nicht mit wechselnden Werten im selben Testprozess pruefbar
/// war -- genau DAS war Anlass 2 fuer die Migration nach `SearchConfig`
/// (PREREG_agent_encapsulation.md par.1/par.4 Punkt 4). Der Kronzeuge
/// dafuer ist jetzt
/// `search_config_with_different_alpha_in_same_process_yields_different_selection`
/// oben (zwei `SearchConfig`-Werte, ein Prozess, unterschiedliche
/// Selektion). Die reinen Mischformeln selbst bleiben zusaetzlich ueber
/// `mix_q_with_implicit_minimax`/`completed_q_per_candidate_mixed`
/// getestet (etabliertes Trennungsmuster von `calibrate_win_prob_with`).
#[test]
fn read_f64_env_implicit_minimax_a_default_and_parsing() {
    let name = "MOSAIC_TEST_ENV_IMPLICIT_MINIMAX_A_1";
    std::env::remove_var(name);
    assert_eq!(read_f64_env(name, 0.0), 0.0);
    std::env::set_var(name, "0.2");
    assert_eq!(read_f64_env(name, 0.0), 0.2);
    std::env::remove_var(name);
}

// ── Task #30 x Task #28 Interaktion: Korrektur wirkt auf `wr`, NICHT auf
// `pts`/`opp` ──

/// Bei `w=0` (Task #28 Blend aus) muss `blended_leaf_win_prob_with` mit
/// aktiver Kalibrierung (`a,b != 0,1`) exakt `calibrate_win_prob_with(
/// value_to_win_prob(value), a, b)` liefern -- die Kalibrierung greift
/// unabhaengig vom Task-#28-Blend-Status.
#[test]
fn blended_leaf_win_prob_with_applies_calibration_to_wr_when_w_is_zero() {
    let value = vec![0.3f32];
    let expected = calibrate_win_prob_with(value_to_win_prob(&value), 0.5, 2.0);
    let actual = blended_leaf_win_prob_with(&value, &[], &[], 0.0, 0.0, 0.5, 2.0);
    assert_eq!(actual, expected);
}

/// Voller `w>0`+opp-vorhanden-Blend MIT aktiver Kalibrierung: die
/// Korrektur darf NUR in `wr` einfliessen, `pts`/`u_pts` (also
/// `opp_aware_points_utility`, das `points`/`opp_points` konsumiert)
/// bleiben unangetastet -- Nachweis per Handrechnung.
#[test]
fn blended_leaf_win_prob_with_calibration_affects_only_wr_not_points_or_opp() {
    let value = vec![0.0f32]; // value_to_win_prob -> 0.5
    let points = vec![0.4f32];
    let opp_points = vec![0.2f32];
    let a = 0.5;
    let b = 1.5;
    // Erwartung: wr_calibrated statt rohem wr=0.5, u_pts unveraendert
    // (0.66, siehe `opp_aware_points_utility_matches_hand_calculation`).
    let wr_calibrated = calibrate_win_prob_with(0.5, a, b);
    let u_pts = opp_aware_points_utility(0.4, 0.2, 0.5);
    let w = 0.5;
    let expected = (1.0 - w) * wr_calibrated + w * u_pts;
    let actual = blended_leaf_win_prob_with(&value, &points, &opp_points, w, 0.5, a, b);
    // Toleranz 1e-6 statt 1e-9 -- `value`/`points`/`opp_points` sind
    // `f32`-Vektoren (wie reale ONNX-Outputs), die Konvertierung nach
    // `f64` fuer die Blend-/Kalibrierungs-Arithmetik ist nicht bit-exakt
    // zur reinen `f64`-Handrechnung (gleiche Begruendung wie beim
    // bestehenden `blended_leaf_win_prob_with_full_blend_matches_hand_
    // calculation`-Test).
    assert!(
        (actual - expected).abs() < 1e-6,
        "actual={actual} expected={expected} (wr_calibrated={wr_calibrated}, u_pts={u_pts})"
    );
    // Gegenprobe: wenn die Korrektur faelschlich AUCH auf u_pts wirken
    // wuerde, kaeme ein anderer Wert heraus -- schliesst das explizit aus.
    let wrong_if_points_were_calibrated =
        (1.0 - w) * wr_calibrated + w * calibrate_win_prob_with(u_pts, a, b);
    assert!(
        (actual - wrong_if_points_were_calibrated).abs() > 1e-6,
        "u_pts darf NICHT kalibriert werden -- actual={actual} sollte von \
         wrong_if_points_were_calibrated={wrong_if_points_were_calibrated} abweichen"
    );
}

/// Reiner Formel-Nachweis, dass Default-Kalibrierung (0,1) den bereits
/// bestehenden `w>0`-Hand-Rechnungs-Test (`blended_leaf_win_prob_with_
/// full_blend_matches_hand_calculation`) unveraendert reproduziert --
/// zusaetzliche Absicherung, dass die neuen Parameter am Ende der
/// Signatur additiv sind (keine Verschiebung bestehender Positional-
/// Argumente).
#[test]
fn blended_leaf_win_prob_with_default_calibration_matches_pre_task30_result() {
    let value = vec![0.0f32];
    let points = vec![0.4f32];
    let opp_points = vec![0.2f32];
    let u = blended_leaf_win_prob_with(&value, &points, &opp_points, 0.5, 0.5, 0.0, 1.0);
    // Schema 20: 0.575 statt 0.58 -- die Aenderung liegt im Epsilon, NICHT
    // in der Task-#30-Kalibrierung, die dieser Test absichert (A=0/B=1
    // bleibt die Identitaet).
    assert!((u - 0.575).abs() < 1e-6, "u={u}, erwartet 0.575 (Kalibrierung A=0/B=1 = Identitaet)");
}

// ── Backend-Entscheidungsgleichheits-Helfer (`evaluations/
// PREREG_gpu_inference_path.md`): urspruenglich fuer die Weg-A-
// Wirkungsmessung tract<->torch gebaut (Weg A ist 2026-08-15 entfernt,
// gemessen verworfen -- PREREG §9); weiterverwendet von den Weg-B-
// (`ort_cuda_*`) und Weg-V-Tests (`interleaved_*`) unten.

/// Reproduziert `build_gumbel_tree_inner`s Score-/Sortier-Schritt (siehe
/// dortige Zeilen ~3644-3676: `score(a) = g(a) + ln(prior(a))`, `g(a) ~
/// Gumbel(0,1)`, absteigend sortiert, Top-`m_prime` behalten) OHNE den
/// Rest der Baumsuche -- reicht fuer die reine "welche Aktionen landen
/// in der Top-m-Menge"-Frage. `acts` MUSS bereits in der von
/// `build_untried_actions` gelieferten Reihenfolge sein (nach Prior
/// absteigend) -- die Ziehreihenfolge des Gumbel-Rauschens haengt
/// GENAU DAVON ab (Treue zum Original, siehe Funktionskommentar dort).
fn gumbel_topm_set<R: Rng + ?Sized>(acts: &[(Action, f32)], m_prime: usize, rng: &mut R) -> Vec<Action> {
    let mut scored: Vec<(f64, usize)> = acts
        .iter()
        .enumerate()
        .map(|(i, &(_, p))| {
            let g = sample_gumbel(rng);
            (g + (p as f64).max(1e-9).ln(), i)
        })
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    scored.into_iter().take(m_prime).map(|(_, i)| acts[i].0.clone()).collect()
}

/// Policy-Logits, maskiert auf die EINDEUTIGEN legalen Aktions-IDs (exakt
/// dieselbe Maskierung wie `build_untried_actions`s `unique_ids`, siehe
/// dortiger Kommentar) -- fuer die REINE, rauschfreie Argmax-Frage
/// (Metrik 1). Gibt die (id, logit)-Paare absteigend nach Logit sortiert
/// zurueck.
fn legal_logits_sorted(state: &GameState, logits: &[f32]) -> Vec<(usize, f32)> {
    let base_actions = drafting_actions(state);
    let mut ids: Vec<usize> =
        base_actions.iter().map(|a| crate::self_play::action_to_id_direct(state, a)).collect();
    ids.sort_unstable();
    ids.dedup();
    let mut pairs: Vec<(usize, f32)> =
        ids.iter().map(|&id| (id, logits.get(id).copied().unwrap_or(f32::NEG_INFINITY))).collect();
    pairs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    pairs
}

// ── Weg B (`evaluations/PREREG_gpu_inference_path.md` §11), Nutzer-Auftrag
// "fang an" 2026-08-12, Schritt 2 -- ausdruecklich verlangt, weil leicht
// uebersehen: die 0-von-1148 der (2026-08-15 entfernten) Weg-A-Messung
// (tract<->torch) und die unten folgende (synchron<->verschraenkt, beide
// tract) decken KEIN weiteres Backend ab. ORT-CUDA ist ein EIGENER
// Inferenz-Mechanismus (eigener Graph-Optimierer, eigene CUDA-Kernels)
// und braucht seinen EIGENEN Nachweis. Wiederverwendet dieselben Helfer
// (`legal_logits_sorted`, `gumbel_topm_set`) wie oben.

/// Entscheidungsgleichheit tract<->ORT-CUDA: Argmax + Gumbel-Top-m auf
/// denselben 1148 Zustaenden wie die fruehere Weg-A-Wirkungsmessung,
/// das eingefrorene Champion-Modell (`test_champion_model_path`; bis 2026-09-06
/// hart `alphazero_v20_2d_opp_brierbest.onnx`, ausrotiert), ZUSAETZLICH
/// die maximale Rohwert-Abweichung je Kopf.
///
/// KEIN Urteil hier -- nur Zahlen. Weicht die Entscheidung ab: BERICHTEN,
/// NICHT die Toleranz anpassen (Auftragstext) -- bei ORT ist eine
/// Abweichung plausibler als bei torch (anderer Graph-Optimierer als
/// tract UND als PyTorch), also keine Erwartung von exakt 0 vorwegnehmen,
/// nur ehrlich zaehlen.
///
/// `#[cfg(feature = "ort_cuda_probe")]` + `#[ignore]`: braucht die
/// optionale `ort`-Abhaengigkeit UND die ORT-CUDA-Provider-/Torch-CUDA-12-
/// Laufzeit-DLLs neben dem Testbinary (Handkopie, siehe
/// `evaluations/PREREG_gpu_inference_path.md` §11) -- kein regulaerer
/// `cargo test`-Lauf erfuellt das automatisch, deshalb zusaetzlich
/// `#[ignore]` obwohl das Feature schon gate-haelt (das Feature gate haelt
/// nur das KOMPILIEREN ab, nicht die Laufzeit-DLL-Verfuegbarkeit).
/// Aufruf: `cargo test --release --lib --features ort_cuda_probe -- --ignored net_mcts::tests::ort_cuda_matches_tract_gumbel_root_selection --nocapture`
#[cfg(feature = "ort_cuda_probe")]
#[test]
#[ignore]
fn ort_cuda_matches_tract_gumbel_root_selection() {
    use crate::net::Net;

    let states_path = std::env::var("MOSAIC_FROZEN_STATES_JSON").unwrap_or_else(|_| panic!(
        "MOSAIC_FROZEN_STATES_JSON nicht gesetzt -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    ));
    let raw = std::fs::read_to_string(&states_path).unwrap_or_else(|e| panic!(
        "{states_path} nicht lesbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    ));
    let records: Vec<Value> = serde_json::from_str(&raw).expect("JSON-Array erwartet");
    assert!(!records.is_empty(), "leere Zustandsliste -- Export fehlgeschlagen?");

    let onnx_path = crate::net::test_champion_model_path();
    let net = Net::load_auto(onnx_path.to_str().unwrap()).unwrap_or_else(|e| panic!(
        "{onnx_path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    ));

    let m_for_400_sims = gumbel_top_m_for_budget(400);
    println!("gumbel_top_m_for_budget(400) = {m_for_400_sims}");

    let mut n_total = 0usize;
    let mut n_argmax_mismatch = 0usize;
    let mut n_topm_mismatch = 0usize;
    let mut argmax_mismatch_gaps: Vec<(usize, f32, f32)> = Vec::new();
    let mut max_abs = [0f32; 4]; // policy, value, moon, points -- gleiche Reihenfolge wie net.rs::eval_batch

    let chunk_size = crate::net::EVAL_BATCH_MAX_N;
    for chunk in records.chunks(chunk_size) {
        let mut states: Vec<GameState> = Vec::with_capacity(chunk.len());
        let mut record_indices: Vec<usize> = Vec::with_capacity(chunk.len());
        for entry in chunk {
            let record_index = entry["record_index"].as_u64().unwrap() as usize;
            let mut rng = StdRng::seed_from_u64(record_index as u64);
            match crate::serialize::json_to_state(&entry["state"], &mut rng) {
                Ok(s) => {
                    states.push(s);
                    record_indices.push(record_index);
                }
                Err(e) => eprintln!("  ⚠️  record #{record_index}: json_to_state fehlgeschlagen ({e}) -- ausgelassen."),
            }
        }
        if states.is_empty() {
            continue;
        }
        let feats: Vec<Vec<f32>> = states.iter().map(|s| crate::features::features_for_net(&net, s)).collect();
        let refs: Vec<&[f32]> = feats.iter().map(|v| v.as_slice()).collect();

        let tract_out = net.eval_batch(&refs).expect("tract eval_batch");
        let ort_out = crate::net_ort::eval_batch_via_ort_cuda(&net, &refs)
            .expect("ORT-CUDA-Rundlauf (CUDA-Session muss aufbaubar sein -- siehe PREREG §11 fuer die DLL-Handkopie)");
        assert_eq!(tract_out.len(), states.len());
        assert_eq!(ort_out.len(), states.len());

        for i in 0..states.len() {
            let state = &states[i];
            let record_index = record_indices[i];
            let (policy_t, value_t, moon_t, points_t) = &tract_out[i];
            let (policy_o, value_o, moon_o, points_o) = &ort_out[i];

            // ── Max. Rohwert-Abweichung je Kopf ──
            for (idx, (a, b)) in [(policy_t, policy_o), (value_t, value_o), (moon_t, moon_o), (points_t, points_o)]
                .iter()
                .enumerate()
            {
                for (x, y) in a.iter().zip(b.iter()) {
                    let d = (x - y).abs();
                    if d > max_abs[idx] {
                        max_abs[idx] = d;
                    }
                }
            }

            // ── Metrik 1: Argmax (rauschfrei) ──
            let sorted_t = legal_logits_sorted(state, policy_t);
            let sorted_o = legal_logits_sorted(state, policy_o);
            assert_eq!(sorted_t.len(), sorted_o.len(), "record #{record_index}: unterschiedliche Legal-ID-Menge?!");
            assert!(!sorted_t.is_empty(), "record #{record_index}: keine legalen Aktionen an einer Drafting-Wurzel?!");
            n_total += 1;
            if sorted_t[0].0 != sorted_o[0].0 {
                n_argmax_mismatch += 1;
                let gap_t = if sorted_t.len() > 1 { sorted_t[0].1 - sorted_t[1].1 } else { f32::INFINITY };
                let gap_o = if sorted_o.len() > 1 { sorted_o[0].1 - sorted_o[1].1 } else { f32::INFINITY };
                argmax_mismatch_gaps.push((record_index, gap_t, gap_o));
            }

            // ── Metrik 2: Gumbel-Top-m-Menge ──
            let mut moon_arr_t = [0f32; 5];
            for (j, s) in moon_t.iter().take(5).enumerate() {
                moon_arr_t[j] = *s;
            }
            let mut moon_arr_o = [0f32; 5];
            for (j, s) in moon_o.iter().take(5).enumerate() {
                moon_arr_o[j] = *s;
            }
            let (acts_t, _) = build_untried_actions(state, policy_t, &moon_arr_t, true, MOON_ORDER_VARIANTS_DEFAULT);
            let (acts_o, _) = build_untried_actions(state, policy_o, &moon_arr_o, true, MOON_ORDER_VARIANTS_DEFAULT);
            assert_eq!(
                acts_t.len(),
                acts_o.len(),
                "record #{record_index}: unterschiedliche Kandidatenzahl nach Moon-Expansion?!"
            );
            let n_root = acts_t.len();
            let m_prime = m_for_400_sims.min(n_root);

            let seed = 900_000_000u64 + record_index as u64;
            let mut rng_t = StdRng::seed_from_u64(seed);
            let mut rng_o = StdRng::seed_from_u64(seed);
            let set_t = gumbel_topm_set(&acts_t, m_prime, &mut rng_t);
            let set_o = gumbel_topm_set(&acts_o, m_prime, &mut rng_o);
            let sets_match = set_t.len() == set_o.len() && set_t.iter().all(|a| set_o.contains(a));
            if !sets_match {
                n_topm_mismatch += 1;
            }
        }
    }

    let argmax_rate = n_argmax_mismatch as f64 / n_total as f64;
    let topm_rate = n_topm_mismatch as f64 / n_total as f64;
    println!("\n=== Entscheidungsgleichheit tract<->ORT-CUDA (Weg B) ===");
    println!("Stellungen verarbeitet: {n_total}");
    println!("Argmax-Abweichung:      {n_argmax_mismatch}/{n_total} ({:.4}%)", argmax_rate * 100.0);
    println!("Top-{m_for_400_sims}-Mengen-Abweichung: {n_topm_mismatch}/{n_total} ({:.4}%)", topm_rate * 100.0);
    if argmax_mismatch_gaps.is_empty() {
        println!("Keine Argmax-Abweichungen -- keine Logit-Abstaende zu berichten.");
    } else {
        println!("Logit-Abstaende (Platz1-Platz2) in den Argmax-Abweichungsfaellen (tract | ORT-CUDA):");
        for (idx, gap_t, gap_o) in &argmax_mismatch_gaps {
            println!("  record #{idx}: tract={gap_t:.6}  ort_cuda={gap_o:.6}");
        }
    }
    println!("\nMax. Rohwert-Abweichung je Kopf (tract vs. ORT-CUDA):");
    for (name, m) in ["policy", "value", "moon", "points"].iter().zip(max_abs.iter()) {
        println!("  {name}: {m:.8}");
    }
}

/// Wie [`gumbel_topm_set`], aber gibt die VOLLSTAENDIGE (nicht auf
/// `m_prime` gekuerzte) nach Score absteigend sortierte Liste zurueck --
/// gleiche RNG-Verbrauchsreihenfolge (dieselbe `.enumerate()`-Iteration
/// ueber `acts`), also fuer denselben Seed bit-identisch zu den ersten
/// `m_prime` Eintraegen, die `gumbel_topm_set` liefern wuerde. Gebraucht
/// fuer die Rang-/Abstands-Diagnose unten (PREREG §14, Nutzer-Auftrag
/// 2026-08-12): `gumbel_topm_set` selbst gibt nur die MENGE zurueck, keine
/// Raenge/Scores.
/// PREREG §15 (Nutzer-Auftrag 2026-08-12, Zuordnungs-Hypothese): Rueckgabe
/// jetzt `(score, g, idx)` statt `(score, idx)` -- EXAKT dasselbe Tupel-
/// Layout wie das echte Produktions-`scored` in
/// `build_gumbel_tree_inner` (net_mcts.rs:3719 `Vec<(f64, f64, usize)>`),
/// damit sich `g` (der rohe Gumbel-Zug) UND `ln(prior)` (aus `score - g`
/// rekonstruierbar) je Kandidat einzeln berichten lassen -- fuer die
/// Frage "bekommen zwei tauschende Kandidaten unterschiedliche
/// Zufallszahlen" reicht die reine Score-Summe nicht.
// Diagnose-Helfer der Rangfolge-Messkette (PREREG_gpu_inference_path §15/§16);
// nur von #[ignore]-/Feature-Tests gerufen, im Normallauf bewusst ungenutzt.
#[allow(dead_code)]
fn gumbel_scored_sorted<R: Rng + ?Sized>(acts: &[(Action, f32)], rng: &mut R) -> Vec<(f64, f64, usize)> {
    let mut scored: Vec<(f64, f64, usize)> = acts
        .iter()
        .enumerate()
        .map(|(i, &(_, p))| {
            let g = sample_gumbel(rng);
            (g + (p as f64).max(1e-9).ln(), g, i)
        })
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    scored
}

/// PREREG §14 (Nutzer-Auftrag 2026-08-12): NUR der eine abweichende
/// Zustand aus §13 (1/1148 bei ausgeschaltetem TF32) -- welcher, an
/// welcher Rangstelle die Mengen auseinandergehen, der Score-Abstand am
/// Schnitt in BEIDEN Backends, und zum Vergleich dieselbe Abstandsgroesse
/// ueber die 1147 NICHT abweichenden Zustaende (Median, 10%-Quantil).
/// KEINE Deutung hier -- nur die vier angeforderten Zahlen, `println!`.
///
/// `#[cfg(feature = "ort_cuda_probe")]` + `#[ignore]`: gleiche
/// Voraussetzungen wie `ort_cuda_matches_tract_gumbel_root_selection`
/// (`ort`-Feature, ORT-CUDA-Provider-/Torch-CUDA-12-DLLs neben dem
/// Testbinary, `MOSAIC_FROZEN_STATES_JSON`).
/// Aufruf: `cargo test --release --lib --features ort_cuda_probe -- --ignored net_mcts::tests::ort_cuda_single_deviation_gap_diagnostic --nocapture`
#[cfg(feature = "ort_cuda_probe")]
#[test]
#[ignore]
fn ort_cuda_single_deviation_gap_diagnostic() {
    use crate::net::Net;

    let states_path = std::env::var("MOSAIC_FROZEN_STATES_JSON").unwrap_or_else(|_| panic!(
        "MOSAIC_FROZEN_STATES_JSON nicht gesetzt -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    ));
    let raw = std::fs::read_to_string(&states_path).unwrap_or_else(|e| panic!(
        "{states_path} nicht lesbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    ));
    let records: Vec<Value> = serde_json::from_str(&raw).expect("JSON-Array erwartet");
    assert!(!records.is_empty());

    let onnx_path = crate::net::test_champion_model_path();
    let net = Net::load_auto(onnx_path.to_str().unwrap()).unwrap_or_else(|e| panic!(
        "{onnx_path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    ));

    let m_for_400_sims = gumbel_top_m_for_budget(400);

    // Je Zustand mit echtem Schnitt (0 < m_prime < n_root): der
    // Rang-m_prime/m_prime+1-Score-Abstand in TRACTS eigener Rangfolge
    // (Referenzgroesse fuer die Populationsverteilung, Punkt 4) UND ob
    // die Top-m_prime-MENGE zwischen den Backends abweicht.
    struct Rec {
        record_index: usize,
        round: u32,
        n_root: usize,
        m_prime: usize,
        gap_tract: f64,
        gap_ort: f64,
        deviates: bool,
    }
    let mut recs: Vec<Rec> = Vec::new();
    let mut n_no_real_cutoff = 0usize;

    let chunk_size = crate::net::EVAL_BATCH_MAX_N;
    for chunk in records.chunks(chunk_size) {
        let mut states: Vec<GameState> = Vec::with_capacity(chunk.len());
        let mut record_indices: Vec<usize> = Vec::with_capacity(chunk.len());
        for entry in chunk {
            let record_index = entry["record_index"].as_u64().unwrap() as usize;
            let mut rng = StdRng::seed_from_u64(record_index as u64);
            match crate::serialize::json_to_state(&entry["state"], &mut rng) {
                Ok(s) => {
                    states.push(s);
                    record_indices.push(record_index);
                }
                Err(e) => eprintln!("  ⚠️  record #{record_index}: json_to_state fehlgeschlagen ({e}) -- ausgelassen."),
            }
        }
        if states.is_empty() {
            continue;
        }
        let feats: Vec<Vec<f32>> = states.iter().map(|s| crate::features::features_for_net(&net, s)).collect();
        let refs: Vec<&[f32]> = feats.iter().map(|v| v.as_slice()).collect();

        let tract_out = net.eval_batch(&refs).expect("tract eval_batch");
        let ort_out = crate::net_ort::eval_batch_via_ort_cuda(&net, &refs)
            .expect("ORT-CUDA-Rundlauf (CUDA-Session muss aufbaubar sein)");

        for i in 0..states.len() {
            let state = &states[i];
            let record_index = record_indices[i];
            let (policy_t, _v_t, moon_t, _pt_t) = &tract_out[i];
            let (policy_o, _v_o, moon_o, _pt_o) = &ort_out[i];

            let mut moon_arr_t = [0f32; 5];
            for (j, s) in moon_t.iter().take(5).enumerate() {
                moon_arr_t[j] = *s;
            }
            let mut moon_arr_o = [0f32; 5];
            for (j, s) in moon_o.iter().take(5).enumerate() {
                moon_arr_o[j] = *s;
            }
            let (acts_t, _) = build_untried_actions(state, policy_t, &moon_arr_t, true, MOON_ORDER_VARIANTS_DEFAULT);
            let (acts_o, _) = build_untried_actions(state, policy_o, &moon_arr_o, true, MOON_ORDER_VARIANTS_DEFAULT);
            assert_eq!(acts_t.len(), acts_o.len(), "record #{record_index}: unterschiedliche Kandidatenzahl nach Moon-Expansion?!");
            let n_root = acts_t.len();
            let m_prime = m_for_400_sims.min(n_root);
            if m_prime == 0 || m_prime >= n_root {
                // Kein echter Schnitt moeglich (alle Kandidaten passen
                // sowieso hinein) -- keine "16./17. Stelle" zu berichten,
                // ausgelassen fuer die Abstandsmessung.
                n_no_real_cutoff += 1;
                continue;
            }

            let seed = 900_000_000u64 + record_index as u64;
            let mut rng_t = StdRng::seed_from_u64(seed);
            let mut rng_o = StdRng::seed_from_u64(seed);
            let sorted_t = gumbel_scored_sorted(&acts_t, &mut rng_t);
            let sorted_o = gumbel_scored_sorted(&acts_o, &mut rng_o);

            let top_t: Vec<Action> = sorted_t[..m_prime].iter().map(|&(_, _, idx)| acts_t[idx].0.clone()).collect();
            let top_o: Vec<Action> = sorted_o[..m_prime].iter().map(|&(_, _, idx)| acts_o[idx].0.clone()).collect();
            let deviates = !(top_t.len() == top_o.len() && top_t.iter().all(|a| top_o.contains(a)));

            let gap_tract = sorted_t[m_prime - 1].0 - sorted_t[m_prime].0;
            let gap_ort = sorted_o[m_prime - 1].0 - sorted_o[m_prime].0;

            if deviates {
                // ── Punkt 1+2: welcher Zustand, an welcher Rangstelle ──
                let extra_t: Vec<&Action> = top_t.iter().filter(|a| !top_o.contains(a)).collect();
                let extra_o: Vec<&Action> = top_o.iter().filter(|a| !top_t.contains(a)).collect();
                println!("\n=== EINZIGER ABWEICHENDER ZUSTAND ===");
                println!("record_index: {record_index}");
                println!("Runde: {}", state.round_number);
                println!("Kandidaten nach Moon-Expansion (n_root): {n_root}");
                println!("m_prime (Schnitt bei 400 Sims): {m_prime}");
                // PREREG §15 (Zuordnungs-Hypothese, Nutzer-Auftrag
                // 2026-08-12): fuer JEDE tauschende Aktion zusaetzlich (a)
                // ihre POSITION in `acts_t`/`acts_o` (= der `.enumerate()`-
                // Index, an dem `net_mcts.rs:3722-3726` den Gumbel-Zug
                // zieht) und (b) den ROHEN gezogenen Gumbel-Wert `g` (nicht
                // nur die Score-Summe) -- direkte Antwort auf "gleiche
                // Aufzaehlungsreihenfolge? gleiche Zufallszahl?".
                let pos_in = |acts: &[(Action, f32)], target: &Action| -> Option<usize> {
                    acts.iter().position(|(a, _)| a == target)
                };
                let rank_score_g = |sorted: &[(f64, f64, usize)], acts: &[(Action, f32)], target: &Action| -> Option<(usize, f64, f64)> {
                    sorted
                        .iter()
                        .position(|&(_, _, idx)| &acts[idx].0 == target)
                        .map(|p| (p + 1, sorted[p].0, sorted[p].1))
                };
                println!("Nur in tracts Top-{m_prime} (faellt bei ORT heraus):");
                for a in &extra_t {
                    let idx_t = pos_in(&acts_t, a);
                    let idx_o = pos_in(&acts_o, a);
                    let (rank_t, score_t, g_t) = rank_score_g(&sorted_t, &acts_t, a).unwrap();
                    let (rank_o, score_o, g_o) = rank_score_g(&sorted_o, &acts_o, a).unwrap();
                    println!("  {a:?}");
                    println!("    Position in acts_t (0-idx): {idx_t:?}   Position in acts_o (0-idx): {idx_o:?}");
                    println!("    tract:    Rang={rank_t} Score={score_t:.6} g={g_t:.6} ln(prior)={:.6}", score_t - g_t);
                    println!("    ORT-CUDA: Rang={rank_o} Score={score_o:.6} g={g_o:.6} ln(prior)={:.6}", score_o - g_o);
                }
                println!("Nur in ORT-CUDAs Top-{m_prime} (kommt neu herein):");
                for a in &extra_o {
                    let idx_t = pos_in(&acts_t, a);
                    let idx_o = pos_in(&acts_o, a);
                    let (rank_t, score_t, g_t) = rank_score_g(&sorted_t, &acts_t, a).unwrap();
                    let (rank_o, score_o, g_o) = rank_score_g(&sorted_o, &acts_o, a).unwrap();
                    println!("  {a:?}");
                    println!("    Position in acts_t (0-idx): {idx_t:?}   Position in acts_o (0-idx): {idx_o:?}");
                    println!("    tract:    Rang={rank_t} Score={score_t:.6} g={g_t:.6} ln(prior)={:.6}", score_t - g_t);
                    println!("    ORT-CUDA: Rang={rank_o} Score={score_o:.6} g={g_o:.6} ln(prior)={:.6}", score_o - g_o);
                }
                // ── Punkt 3 (urspruenglicher Auftrag): die gumbel-
                // perturbierten SCORES der beiden konkurrierenden
                // Kandidaten an der Schnittstelle (Rang m_prime und
                // m_prime+1), in BEIDEN Backends, plus deren Abstand. ──
                println!(
                    "tract:    Rang{m_prime}-Score={:.6}  Rang{}-Score={:.6}  Abstand={:.6}",
                    sorted_t[m_prime - 1].0,
                    m_prime + 1,
                    sorted_t[m_prime].0,
                    gap_tract
                );
                println!(
                    "ORT-CUDA: Rang{m_prime}-Score={:.6}  Rang{}-Score={:.6}  Abstand={:.6}",
                    sorted_o[m_prime - 1].0,
                    m_prime + 1,
                    sorted_o[m_prime].0,
                    gap_ort
                );
            }

            recs.push(Rec { record_index, round: state.round_number, n_root, m_prime, gap_tract, gap_ort, deviates });
        }
    }

    let n_total = recs.len();
    let n_deviating = recs.iter().filter(|r| r.deviates).count();
    println!("\n=== ZUSAMMENFASSUNG ===");
    println!("Zustaende mit echtem Schnitt (0 < m_prime < n_root): {n_total} (ausgelassen ohne echten Schnitt: {n_no_real_cutoff})");
    println!("davon abweichend: {n_deviating}");

    // ── Punkt 4: Verteilung des Rang-m_prime/m_prime+1-Abstands ueber
    // die NICHT abweichenden Zustaende (tracts eigene Rangfolge als
    // durchgehende Referenzgroesse) -- Median und 10%-Quantil. ──
    let mut gaps_non_deviating: Vec<f64> = recs.iter().filter(|r| !r.deviates).map(|r| r.gap_tract).collect();
    gaps_non_deviating.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let quantile = |sorted: &[f64], q: f64| -> f64 {
        if sorted.is_empty() {
            return f64::NAN;
        }
        let pos = q * (sorted.len() - 1) as f64;
        let lo = pos.floor() as usize;
        let hi = pos.ceil() as usize;
        if lo == hi {
            sorted[lo]
        } else {
            sorted[lo] + (sorted[hi] - sorted[lo]) * (pos - lo as f64)
        }
    };
    let median_non_dev = quantile(&gaps_non_deviating, 0.5);
    let p10_non_dev = quantile(&gaps_non_deviating, 0.1);
    println!(
        "Rang-Schnitt-Abstand (tract) ueber {} NICHT abweichende Zustaende: Median={:.6}  10%-Quantil={:.6}",
        gaps_non_deviating.len(),
        median_non_dev,
        p10_non_dev
    );

    for r in recs.iter().filter(|r| r.deviates) {
        println!(
            "\nAbweichender Zustand record#{}: Runde={} n_root={} m_prime={} gap_tract={:.6} gap_ort={:.6}",
            r.record_index, r.round, r.n_root, r.m_prime, r.gap_tract, r.gap_ort
        );
    }
}

/// PREREG §16 (Nutzer-Auftrag 2026-08-12): Verteilungsvergleich statt
/// Punktvergleich, MIT SELBSTKONTROLLE. §15 zeigte: Punktgleichheit ist
/// fuer keinen Backend-Wechsel erreichbar (die Gumbel-Zuordnung haengt an
/// der prior-abhaengigen Aufzaehlungsreihenfolge, eine Stoerung ab ~1e-6
/// kann benachbarte Kandidaten tauschen). Gumbel-Top-m ist aber ohnehin
/// eine STOCHASTISCHE Auswahl -- die Frage ist, ob ein Backend-Wechsel
/// wie ein Seed-Wechsel wirkt (Menge aus derselben Verteilung) oder wie
/// etwas anderes.
///
/// ## Stichprobe (Auswahl OHNE Rosinen) -- GEAENDERT nach Pilotlauf
///
/// Nur Zustaende mit einem ECHTEN Schnitt (`m_prime < n_root`, wie in §14
/// definiert) tragen ueberhaupt stochastische Information (bei
/// `m_prime >= n_root` ist die Top-m-Menge IMMER die volle
/// Kandidatenmenge, unabhaengig vom Seed) -- ein STRUKTURELLER, nicht
/// ergebnisabhaengiger Filter (455 von 1148 in dieser Sitzung GEPRUEFT).
///
/// URSPRUENGLICHER Plan: eine Zufallsstichprobe von `N_STATES=60` aus
/// diesen 455 (fester Seed `SAMPLE_SEED`, `rand::seq::index::sample` ohne
/// Zuruecklegen) -- am unteren Rand des im Auftrag genannten Rahmens
/// (50-100). Ein Pilotlauf damit ergab bei ALLEN DREI Vergleichen EXAKT
/// dieselbe Zahl (0,2100 max / 0,0117 Mittel, `n=7571`) -- kein
/// Messfehler: bei einer Basisrate von 1/455 (~0,22%, §14) liegt der
/// Erwartungswert an Treffern bei `N=60` bei nur ~0,13, die Stichprobe
/// verfehlt das seltene Vertauschungs-Ereignis mit sehr hoher
/// Wahrscheinlichkeit komplett -- und dann sind alle Kandidatenlisten-
/// Reihenfolgen ueber alle Arme hinweg identisch (§15), Vergleich 1/2
/// werden numerisch zur Selbstkontrolle.
///
/// DESHALB (eigene Entscheidung, nicht vorgegeben): die VOLLE Menge der
/// 455 Real-Schnitt-Zustaende verwendet, KEINE Stichprobe mehr --
/// deterministisch, keine Stichproben-Glücksfrage, und mit `K=200`/
/// Zustand immer noch schnell (Pilotlauf bei `N=60`: 3,7s).
///
/// ## K und die Seed-Aufteilung
///
/// `K=200` (wie im Auftrag vorgeschlagen), aber ALLE DREI Vergleiche
/// nutzen dieselbe Aufloesung: `K/2=100` DISJUNKTE Seeds je Seite (Seeds
/// 0..99 vs. 100..199 je Zustand) -- nicht `K` gegen `K`. Begruendung:
/// die Selbstkontrolle (Vergleich 3) braucht zwei disjunkte Stichproben
/// AUS DERSELBEN Verteilung, um die reine Stichproben-Rauschgrenze BEI
/// GEGEBENER Seitengroesse zu bestimmen -- fuer einen fairen Vergleich
/// ("dieselbe Aufloesung", Auftragstext) muessen die Vergleiche 1/2
/// GENAU DIESELBE Seitengroesse (100) und denselben Aufbau (disjunkte
/// Seed-Haelften) verwenden, sonst waere die Rauschgrenze fuer eine
/// andere Aufloesung gemessen als die Vergleiche selbst. Seite A ist in
/// ALLEN DREI Vergleichen dieselbe Berechnung (tract/synchron, Seeds
/// 0..99) -- Seite B unterscheidet sich: ORT-CUDA (Vgl. 1), verschraenkt
/// (Vgl. 2), tract/synchron erneut mit den ANDEREN 100 Seeds (Vgl. 3,
/// Selbstkontrolle).
///
/// ## Die drei Vergleiche (je Zustand, je Kandidat: Haeufigkeit ueber die
/// jeweilige 100er-Seed-Haelfte, dann `|Differenz|`, ueber ALLE
/// Zustand-Kandidat-Paare der Stichprobe zu Max/Mittel aggregiert)
///
/// 1. tract (Seeds 0..99) gegen ORT-CUDA (Seeds 100..199).
/// 2. synchron/tract (Seeds 0..99) gegen verschraenkt/tract via
///    `net_batcher.rs` (Seeds 100..199).
/// 3. SELBSTKONTROLLE: tract (Seeds 0..99) gegen tract (Seeds 100..199)
///    -- DIESELBE Policy-Ausgabe, nur disjunkte Seeds. Reine
///    Stichproben-Rauschgrenze, ohne jede Backend-/Pfad-Differenz.
///
/// KEINE Deutung hier, ob innerhalb/ausserhalb der Selbstkontrolle
/// akzeptabel ist -- nur die drei Masse und die Grenze selbst, `println!`.
///
/// `#[cfg(feature = "ort_cuda_probe")]` + `#[ignore]`: gleiche
/// Voraussetzungen wie die anderen ORT-CUDA-Tests (Feature, DLLs neben
/// dem Testbinary, `MOSAIC_FROZEN_STATES_JSON`).
/// Aufruf: `cargo test --release --lib --features ort_cuda_probe -- --ignored net_mcts::tests::ort_cuda_topm_distribution_vs_selfcontrol --nocapture`
#[cfg(feature = "ort_cuda_probe")]
#[test]
#[ignore]
fn ort_cuda_topm_distribution_vs_selfcontrol() {
    use crate::net::Net;
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};

    let states_path = std::env::var("MOSAIC_FROZEN_STATES_JSON").unwrap_or_else(|_| panic!(
        "MOSAIC_FROZEN_STATES_JSON nicht gesetzt -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    ));
    let raw = std::fs::read_to_string(&states_path).unwrap_or_else(|e| panic!(
        "{states_path} nicht lesbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    ));
    let records: Vec<Value> = serde_json::from_str(&raw).expect("JSON-Array erwartet");
    assert!(!records.is_empty());

    let onnx_path = crate::net::test_champion_model_path();
    let net = Arc::new(Net::load_auto(onnx_path.to_str().unwrap()).unwrap_or_else(|e| panic!(
        "{onnx_path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    )));

    // EIGENE ENTSCHEIDUNG, NACHTRAEGLICH GEAENDERT (siehe Bericht): ein
    // Pilotlauf mit `N_STATES=60` (Zufallsstichprobe, Seed `SAMPLE_SEED`)
    // ergab bei allen drei Vergleichen EXAKT dieselbe Zahl (0,2100 max /
    // 0,0117 Mittel) -- kein Messfehler, sondern die erwartete Folge der
    // in §14 gemessenen Basisrate: NUR 1 von 455 Zustaenden zeigt je
    // ueberhaupt eine Rang-Vertauschung (~0,22%), der Erwartungswert bei
    // N=60 liegt bei ~0,13 Treffern -- eine Stichprobe verfehlt das
    // seltene Ereignis mit sehr hoher Wahrscheinlichkeit komplett, und
    // dann sind Vergleich 1/2 numerisch nichts anderes als die
    // Selbstkontrolle (dieselben Aktionslisten-Reihenfolgen in allen
    // Armen, siehe §15). Deshalb HIER die VOLLE Menge der 455
    // Real-Schnitt-Zustaende verwendet, NICHT eine Stichprobe daraus --
    // deterministisch, keine Stichproben-Glücksfrage mehr, und mit
    // K=200/Zustand immer noch schnell (Pilotlauf: 3,7s bei N=60, siehe
    // Bericht). `N_STATES=60` bleibt unten als Konstante zur
    // Nachvollziehbarkeit des Pilotlaufs stehen, wird aber NICHT mehr
    // fuer die Stichprobenziehung verwendet (`eligible.len()` bestimmt
    // jetzt die tatsaechliche Menge).
    #[allow(dead_code)]
    const N_STATES_PILOT: usize = 60; // Pilotlauf-Dokumentation, siehe Kommentar oben.
    const K_HALF: usize = 100; // 100 gegen 100 = K=200 gesamt, siehe Funktionskommentar.

    let m_for_400_sims = gumbel_top_m_for_budget(400);

    // ── Schritt 1: tract-Screening ueber ALLE Zustaende -- n_root/m_prime
    // sind backend-unabhaengig (haengen nur am Zustand, siehe §14/§15),
    // ein Backend reicht zur Bestimmung, welche Zustaende einen echten
    // Schnitt haben. ──
    let mut all_states: Vec<GameState> = Vec::with_capacity(records.len());
    let mut all_record_indices: Vec<usize> = Vec::with_capacity(records.len());
    for entry in &records {
        let record_index = entry["record_index"].as_u64().unwrap() as usize;
        let mut rng = StdRng::seed_from_u64(record_index as u64);
        match crate::serialize::json_to_state(&entry["state"], &mut rng) {
            Ok(s) => {
                all_states.push(s);
                all_record_indices.push(record_index);
            }
            Err(e) => eprintln!("  ⚠️  record #{record_index}: json_to_state fehlgeschlagen ({e}) -- ausgelassen."),
        }
    }
    let all_feats: Vec<Vec<f32>> =
        all_states.iter().map(|s| crate::features::features_for_net(&net, s)).collect();

    let mut eligible: Vec<usize> = Vec::new();
    let chunk_size = crate::net::EVAL_BATCH_MAX_N;
    let mut offset = 0usize;
    for chunk in all_feats.chunks(chunk_size) {
        let refs: Vec<&[f32]> = chunk.iter().map(|v| v.as_slice()).collect();
        let out = net.eval_batch(&refs).expect("tract-Screening eval_batch");
        for (j, (policy, _v, moon, _pt)) in out.iter().enumerate() {
            let i = offset + j;
            let state = &all_states[i];
            let mut moon_arr = [0f32; 5];
            for (k, s) in moon.iter().take(5).enumerate() {
                moon_arr[k] = *s;
            }
            let (acts, _) = build_untried_actions(state, policy, &moon_arr, true, MOON_ORDER_VARIANTS_DEFAULT);
            let n_root = acts.len();
            let m_prime = m_for_400_sims.min(n_root);
            if m_prime < n_root {
                eligible.push(i);
            }
        }
        offset += chunk.len();
    }
    println!("Zustaende mit echtem Schnitt (Screening): {}/{}", eligible.len(), all_states.len());
    assert!(
        !eligible.is_empty(),
        "keine Zustaende mit echtem Schnitt gefunden -- Stichproben-Aufbau defekt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    );

    // ── Schritt 2: VOLLE eligible Menge (siehe Entscheidung oben, statt
    // einer Zufalls-Teilmenge) -- `sample_all_idx` ist die GESAMTE
    // `eligible`-Menge, sortiert nach Original-Index. ──
    let mut sample_all_idx: Vec<usize> = eligible.clone();
    sample_all_idx.sort_unstable();

    let states: Vec<GameState> = sample_all_idx.iter().map(|&i| all_states[i].clone()).collect();
    let record_indices: Vec<usize> = sample_all_idx.iter().map(|&i| all_record_indices[i]).collect();
    let feats: Vec<Vec<f32>> = sample_all_idx.iter().map(|&i| all_feats[i].clone()).collect();
    println!(
        "Volle Real-Schnitt-Menge (keine Stichprobe mehr, siehe Entscheidung): {} Zustaende (erste 5 record_indices: {:?})",
        states.len(),
        &record_indices[..5.min(record_indices.len())]
    );

    // ── Schritt 3: die vier Arme, NUR fuer die Stichprobe. ──
    // Arm "tract"/"synchron" (Batch=1 je Zustand -- dieselbe Berechnung
    // dient als Seite A in ALLEN DREI Vergleichen, siehe Funktions-
    // Kommentar).
    let mut tract_policy: Vec<Vec<f32>> = Vec::with_capacity(states.len());
    let mut tract_moon: Vec<Vec<f32>> = Vec::with_capacity(states.len());
    for f in &feats {
        let (p, _v, m, _pt) = net.eval_batch(&[f.as_slice()]).expect("eval_batch(1)").remove(0);
        tract_policy.push(p);
        tract_moon.push(m);
    }

    // Arm "ORT-CUDA".
    let refs: Vec<&[f32]> = feats.iter().map(|v| v.as_slice()).collect();
    let ort_out = crate::net_ort::eval_batch_via_ort_cuda(&net, &refs)
        .expect("ORT-CUDA-Rundlauf (CUDA-Session muss aufbaubar sein)");

    // Arm "verschraenkt" (Sammel-Faden, N_THREADS gleichzeitige Aufrufer)
    // -- exakt dasselbe Muster wie
    // `interleaved_matches_synchronous_gumbel_root_selection`.
    std::env::set_var("MOSAIC_INTERLEAVE_ENABLED", "1");
    std::env::set_var("MOSAIC_INTERLEAVE_BATCH_MAX", crate::net::EVAL_BATCH_MAX_N.to_string());
    std::env::set_var("MOSAIC_INTERLEAVE_FILL_TIMEOUT_US", "200");
    crate::net_batcher::ensure_batcher_for(&net);
    let batcher = crate::net_batcher::lookup(&net).expect("Sammel-Faden sollte registriert sein");

    const N_THREADS: usize = 32;
    let idx_queue: Arc<Mutex<VecDeque<usize>>> = Arc::new(Mutex::new((0..states.len()).collect()));
    let inter_results: Arc<Mutex<Vec<Option<(Vec<f32>, Vec<f32>)>>>> =
        Arc::new(Mutex::new(vec![None; states.len()]));
    let feats_arc = Arc::new(feats.clone());
    let mut handles = Vec::new();
    for _ in 0..N_THREADS {
        let idx_queue = Arc::clone(&idx_queue);
        let inter_results = Arc::clone(&inter_results);
        let batcher = Arc::clone(&batcher);
        let feats_arc = Arc::clone(&feats_arc);
        handles.push(std::thread::spawn(move || loop {
            let idx = idx_queue.lock().unwrap().pop_front();
            let Some(idx) = idx else { break };
            let row = batcher.eval_rows(&[feats_arc[idx].as_slice()]).expect("eval_rows");
            let (p, _v, m, _pt, _opp, _own) = row.into_iter().next().unwrap();
            inter_results.lock().unwrap()[idx] = Some((p, m));
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    let inter_results = Arc::try_unwrap(inter_results).unwrap().into_inner().unwrap();
    println!(
        "Sammel-Faden: {} Batches, {} Zeilen, mittlerer Batch = {:.2}",
        batcher.stats.batches.load(std::sync::atomic::Ordering::Relaxed),
        batcher.stats.rows.load(std::sync::atomic::Ordering::Relaxed),
        batcher.stats.mean_batch()
    );

    // ── Schritt 4: je Zustand die Kandidatenlisten je Arm + m_prime,
    // dann je Vergleich die Haeufigkeitsdifferenz ueber die Stichprobe. ──
    struct DiffAgg {
        max: f64,
        sum: f64,
        n: usize,
    }
    impl DiffAgg {
        fn new() -> Self {
            DiffAgg { max: 0.0, sum: 0.0, n: 0 }
        }
        fn push(&mut self, d: f64) {
            if d > self.max {
                self.max = d;
            }
            self.sum += d;
            self.n += 1;
        }
        fn mean(&self) -> f64 {
            if self.n == 0 {
                f64::NAN
            } else {
                self.sum / self.n as f64
            }
        }
    }

    /// Haeufigkeit je Aktion (in `canon`-Reihenfolge) ueber die Seeds in
    /// `seed_range` (relativ zu `base_seed`, absolute Seeds =
    /// `base_seed + s`).
    fn freqs_over_seeds(
        acts: &[(Action, f32)],
        m_prime: usize,
        canon: &[Action],
        base_seed: u64,
        seed_range: std::ops::Range<u64>,
    ) -> Vec<f64> {
        let k = seed_range.end - seed_range.start;
        let mut counts = vec![0u32; canon.len()];
        for s in seed_range {
            let mut rng = StdRng::seed_from_u64(base_seed + s);
            let set = gumbel_topm_set(acts, m_prime, &mut rng);
            for a in &set {
                if let Some(pos) = canon.iter().position(|c| c == a) {
                    counts[pos] += 1;
                }
            }
        }
        counts.into_iter().map(|c| c as f64 / k as f64).collect()
    }

    let mut agg_tract_vs_ort = DiffAgg::new();
    let mut agg_sync_vs_inter = DiffAgg::new();
    let mut agg_selfcontrol = DiffAgg::new();
    // Zusatz-Transparenz: ueber wie viele der Zustaende unterscheidet
    // sich die Kandidatenlisten-REIHENFOLGE (die eigentliche Ursache
    // laut §15) zwischen den Armen UEBERHAUPT, in DIESER Batch-
    // Zusammensetzung (455 Zustaende in EINEM ORT-Aufruf, ~30er-Batches
    // beim Sammel-Faden)? Beantwortet, ob das Aggregat unten
    // "Reihenfolge nie verschieden" widerspiegelt oder "Reihenfolge oft
    // verschieden, aber die Frequenz-Differenz trotzdem klein".
    let mut n_states_order_diff_ort = 0usize;
    let mut n_states_order_diff_inter = 0usize;

    for i in 0..states.len() {
        let state = &states[i];
        let record_index = record_indices[i];

        let mut moon_arr_tract = [0f32; 5];
        for (j, s) in tract_moon[i].iter().take(5).enumerate() {
            moon_arr_tract[j] = *s;
        }
        let (o_policy, _o_v, o_moon, _o_pt) = &ort_out[i];
        let mut moon_arr_ort = [0f32; 5];
        for (j, s) in o_moon.iter().take(5).enumerate() {
            moon_arr_ort[j] = *s;
        }
        let (inter_policy, inter_moon) = inter_results[i].clone().expect("jede Zeile beantwortet");
        let mut moon_arr_inter = [0f32; 5];
        for (j, s) in inter_moon.iter().take(5).enumerate() {
            moon_arr_inter[j] = *s;
        }

        let (acts_tract, _) = build_untried_actions(state, &tract_policy[i], &moon_arr_tract, true, MOON_ORDER_VARIANTS_DEFAULT);
        let (acts_ort, _) = build_untried_actions(state, o_policy, &moon_arr_ort, true, MOON_ORDER_VARIANTS_DEFAULT);
        let (acts_inter, _) = build_untried_actions(state, &inter_policy, &moon_arr_inter, true, MOON_ORDER_VARIANTS_DEFAULT);
        let n_root = acts_tract.len();
        assert_eq!(acts_ort.len(), n_root, "record #{record_index}: ORT-Kandidatenzahl weicht ab?!");
        assert_eq!(acts_inter.len(), n_root, "record #{record_index}: verschraenkte Kandidatenzahl weicht ab?!");
        let m_prime = m_for_400_sims.min(n_root);
        assert!(
            m_prime < n_root,
            "record #{record_index}: Screening sagte echten Schnitt zu, jetzt keiner mehr -- Bug"
        );

        let order_diff_ort: usize = (0..n_root).filter(|&k| acts_tract[k].0 != acts_ort[k].0).count();
        let order_diff_inter: usize = (0..n_root).filter(|&k| acts_tract[k].0 != acts_inter[k].0).count();
        if order_diff_ort > 0 {
            n_states_order_diff_ort += 1;
        }
        if order_diff_inter > 0 {
            n_states_order_diff_inter += 1;
        }
        if record_index == 320 {
            println!(
                "record#320 (bekannt aus §14/§15): n_root={n_root} order_diff(tract,ort)={order_diff_ort} order_diff(tract,inter)={order_diff_inter} -- in DIESER Batch-Zusammensetzung"
            );
        }
        let canon: Vec<Action> = acts_tract.iter().map(|(a, _)| a.clone()).collect();
        let base_seed = 900_000_000u64 + record_index as u64 * 1_000_000u64;

        let f_tract_a = freqs_over_seeds(&acts_tract, m_prime, &canon, base_seed, 0..K_HALF as u64);
        let f_tract_b =
            freqs_over_seeds(&acts_tract, m_prime, &canon, base_seed, K_HALF as u64..2 * K_HALF as u64);
        let f_ort_b = freqs_over_seeds(&acts_ort, m_prime, &canon, base_seed, K_HALF as u64..2 * K_HALF as u64);
        let f_inter_b =
            freqs_over_seeds(&acts_inter, m_prime, &canon, base_seed, K_HALF as u64..2 * K_HALF as u64);

        for j in 0..canon.len() {
            agg_tract_vs_ort.push((f_tract_a[j] - f_ort_b[j]).abs());
            agg_sync_vs_inter.push((f_tract_a[j] - f_inter_b[j]).abs());
            agg_selfcontrol.push((f_tract_a[j] - f_tract_b[j]).abs());
        }

        // Zusatz-Transparenz (nicht im Auftrag verlangt, aber ohne sie
        // waere der einzige BEKANNTE Einzelfall aus §14/§15 im Aggregat
        // unsichtbar): den EINEN bekannten Vertauschungs-Zustand
        // `record_index=320` NAMENTLICH mit seinen eigenen Werten
        // ausweisen, statt ihn im Pool aus 50000+ Paaren verschwinden zu
        // lassen. KEINE Deutung -- nur die Zahlen fuer genau diese zwei
        // Aktionen.
        if record_index == 320 {
            println!("\n--- Zusatz (nicht aggregiert): bekannter Zustand record_index=320 einzeln ---");
            for j in 0..canon.len() {
                let d_ort = (f_tract_a[j] - f_ort_b[j]).abs();
                let d_inter = (f_tract_a[j] - f_inter_b[j]).abs();
                let d_self = (f_tract_a[j] - f_tract_b[j]).abs();
                if d_ort > 0.01 || d_inter > 0.01 || d_self > 0.01 {
                    println!(
                        "  {:?}: f_tract_a={:.4} f_tract_b={:.4} f_ort_b={:.4} f_inter_b={:.4}  |diff tract/ort|={:.4} |diff sync/inter|={:.4} |diff selfcontrol|={:.4}",
                        canon[j], f_tract_a[j], f_tract_b[j], f_ort_b[j], f_inter_b[j], d_ort, d_inter, d_self
                    );
                }
            }
        }
    }

    println!(
        "\nKandidatenlisten-REIHENFOLGE unterschiedlich (tract vs. ORT): {n_states_order_diff_ort}/{} Zustaende",
        states.len()
    );
    println!(
        "Kandidatenlisten-REIHENFOLGE unterschiedlich (tract vs. verschraenkt): {n_states_order_diff_inter}/{} Zustaende",
        states.len()
    );
    println!(
        "\n=== VERTEILUNGSVERGLEICH (N={} Zustaende, K/2={K_HALF} Seeds je Seite) ===",
        states.len()
    );
    println!("{:<38} {:>10} {:>12} {:>8}", "Vergleich", "max|diff|", "mittel|diff|", "n Paare");
    println!(
        "{:<38} {:>10.4} {:>12.4} {:>8}",
        "tract vs. ORT-CUDA", agg_tract_vs_ort.max, agg_tract_vs_ort.mean(), agg_tract_vs_ort.n
    );
    println!(
        "{:<38} {:>10.4} {:>12.4} {:>8}",
        "synchron vs. verschraenkt (tract)", agg_sync_vs_inter.max, agg_sync_vs_inter.mean(), agg_sync_vs_inter.n
    );
    println!(
        "{:<38} {:>10.4} {:>12.4} {:>8}",
        "SELBSTKONTROLLE (tract vs. tract)", agg_selfcontrol.max, agg_selfcontrol.mean(), agg_selfcontrol.n
    );
    println!(
        "\ntract-vs-ORT max innerhalb Selbstkontrolle-max? {} ({:.4} vs. {:.4})",
        agg_tract_vs_ort.max <= agg_selfcontrol.max,
        agg_tract_vs_ort.max,
        agg_selfcontrol.max
    );
    println!(
        "synchron-vs-verschraenkt max innerhalb Selbstkontrolle-max? {} ({:.4} vs. {:.4})",
        agg_sync_vs_inter.max <= agg_selfcontrol.max,
        agg_sync_vs_inter.max,
        agg_selfcontrol.max
    );
    println!(
        "tract-vs-ORT Mittel innerhalb Selbstkontrolle-Mittel? {} ({:.4} vs. {:.4})",
        agg_tract_vs_ort.mean() <= agg_selfcontrol.mean(),
        agg_tract_vs_ort.mean(),
        agg_selfcontrol.mean()
    );
    println!(
        "synchron-vs-verschraenkt Mittel innerhalb Selbstkontrolle-Mittel? {} ({:.4} vs. {:.4})",
        agg_sync_vs_inter.mean() <= agg_selfcontrol.mean(),
        agg_sync_vs_inter.mean(),
        agg_selfcontrol.mean()
    );
}

// ── Weg V (Verschraenkung, `net_batcher.rs`), Nutzer-Auftrag 2026-08-12
// "dann leg los" -- ABNAHME Punkte 2+3. Wiederverwendet die Helfer
// `legal_logits_sorted`/`gumbel_topm_set` von oben statt sie neu zu bauen.

/// ABNAHME Punkt 2: ENTSCHEIDUNGSGLEICHHEIT synchron<->verschraenkt, mit
/// derselben Messkette wie `ort_cuda_matches_tract_gumbel_root_selection`
/// (Argmax + Gumbel-Top-m auf denselben 1148 Zustaenden), aber "synchron"
/// (EIN `Net::eval_batch(&[feats])`-Aufruf je Zustand, heutiges Verhalten)
/// gegen "verschraenkt" (derselbe `eval_batch`-Vertrag, aber ueber den
/// registrierten Sammel-Faden UND mit `N_THREADS` GLEICHZEITIGEN
/// Aufrufern, die ihre Zeilen tatsaechlich miteinander mischen koennen).
/// Gleiches Backend (tract) auf beiden Seiten -- der einzige Unterschied
/// ist die Batch-KOMPOSITION, nicht die Inferenz-Maschinerie (KEIN
/// Cross-Framework-Vorbehalt noetig, nur der schon existierende "tract
/// ist ueber verschiedene Batch-Plaene nicht bitgleich"-Praezedenzfall,
/// `net.rs:840`).
///
/// Berichtet nebenbei den TATSAECHLICH erreichten mittleren Batch
/// (`Batcher::stats`) -- ABNAHME Punkt 3s zweite Haelfte, hier OHNE
/// synthetische Baumarbeit zwischen zwei Anfragen (`N_THREADS` Faeden
/// senden so schnell wie moeglich hintereinander) -- das ist also der
/// MECHANISCH ERREICHBARE Batch bei Sattelung, NICHT die realistische
/// Zahl unter echter Baumarbeit (die liefert
/// `interleaved_throughput_vs_synchronous` unten).
///
/// `#[ignore]`: braucht das lokale ONNX UND die exportierte JSON-Datei.
/// KEIN Python/Torch noetig (reiner tract-Vergleich).
#[test]
#[ignore]
fn interleaved_matches_synchronous_gumbel_root_selection() {
    use crate::net::Net;
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};

    let states_path = std::env::var("MOSAIC_FROZEN_STATES_JSON").unwrap_or_else(|_| panic!(
        "MOSAIC_FROZEN_STATES_JSON nicht gesetzt -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    ));
    let raw = std::fs::read_to_string(&states_path).unwrap_or_else(|e| panic!(
        "{states_path} nicht lesbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    ));
    let records: Vec<Value> = serde_json::from_str(&raw).expect("JSON-Array erwartet");
    assert!(!records.is_empty());

    let onnx_path = crate::net::test_champion_model_path();
    let net = Arc::new(Net::load_auto(onnx_path.to_str().unwrap()).unwrap_or_else(|e| panic!(
        "{onnx_path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    )));

    let mut states: Vec<GameState> = Vec::with_capacity(records.len());
    let mut record_indices: Vec<usize> = Vec::with_capacity(records.len());
    for entry in &records {
        let record_index = entry["record_index"].as_u64().unwrap() as usize;
        let mut rng = StdRng::seed_from_u64(record_index as u64);
        match crate::serialize::json_to_state(&entry["state"], &mut rng) {
            Ok(s) => {
                states.push(s);
                record_indices.push(record_index);
            }
            Err(e) => eprintln!("  ⚠️  record #{record_index}: json_to_state fehlgeschlagen ({e}) -- ausgelassen."),
        }
    }
    let feats: Vec<Vec<f32>> = states.iter().map(|s| crate::features::features_for_net(&net, s)).collect();

    // ── ARM 1: synchron (heutiges Verhalten, Batch=1 je Zustand) ──
    let mut sync_policy: Vec<Vec<f32>> = Vec::with_capacity(states.len());
    let mut sync_moon: Vec<Vec<f32>> = Vec::with_capacity(states.len());
    for f in &feats {
        let (p, _v, m, _pt) = net.eval_batch(&[f.as_slice()]).expect("eval_batch(1)").remove(0);
        sync_policy.push(p);
        sync_moon.push(m);
    }

    // ── ARM 2: verschraenkt (Sammel-Faden, N_THREADS gleichzeitige Aufrufer) ──
    std::env::set_var("MOSAIC_INTERLEAVE_ENABLED", "1");
    std::env::set_var("MOSAIC_INTERLEAVE_BATCH_MAX", crate::net::EVAL_BATCH_MAX_N.to_string());
    std::env::set_var("MOSAIC_INTERLEAVE_FILL_TIMEOUT_US", "200");
    crate::net_batcher::ensure_batcher_for(&net);
    let batcher = crate::net_batcher::lookup(&net).expect("Sammel-Faden sollte registriert sein");

    const N_THREADS: usize = 32;
    let idx_queue: Arc<Mutex<VecDeque<usize>>> = Arc::new(Mutex::new((0..states.len()).collect()));
    let inter_results: Arc<Mutex<Vec<Option<(Vec<f32>, Vec<f32>)>>>> =
        Arc::new(Mutex::new(vec![None; states.len()]));
    let feats_arc = Arc::new(feats);

    let mut handles = Vec::new();
    for _ in 0..N_THREADS {
        let idx_queue = Arc::clone(&idx_queue);
        let inter_results = Arc::clone(&inter_results);
        let batcher = Arc::clone(&batcher);
        let feats_arc = Arc::clone(&feats_arc);
        handles.push(std::thread::spawn(move || loop {
            let idx = idx_queue.lock().unwrap().pop_front();
            let Some(idx) = idx else { break };
            let row = batcher.eval_rows(&[feats_arc[idx].as_slice()]).expect("eval_rows");
            let (p, _v, m, _pt, _opp, _own) = row.into_iter().next().unwrap();
            inter_results.lock().unwrap()[idx] = Some((p, m));
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    let inter_results = Arc::try_unwrap(inter_results).unwrap().into_inner().unwrap();

    println!(
        "Sammel-Faden (Saettigung, keine Baumarbeit zwischen Anfragen): {} Batches, {} Zeilen, mittlerer Batch = {:.2}",
        batcher.stats.batches.load(std::sync::atomic::Ordering::Relaxed),
        batcher.stats.rows.load(std::sync::atomic::Ordering::Relaxed),
        batcher.stats.mean_batch()
    );

    // ── Vergleich: Argmax + Gumbel-Top-m, wie im Policy-Tor-Test ──
    let m_for_400_sims = gumbel_top_m_for_budget(400);
    let mut n_total = 0usize;
    let mut n_argmax_mismatch = 0usize;
    let mut n_topm_mismatch = 0usize;

    for i in 0..states.len() {
        let state = &states[i];
        let (inter_policy, inter_moon) = inter_results[i].clone().expect("jede Zeile sollte beantwortet sein");

        let sorted_sync = legal_logits_sorted(state, &sync_policy[i]);
        let sorted_inter = legal_logits_sorted(state, &inter_policy);
        assert_eq!(sorted_sync.len(), sorted_inter.len(), "record #{}: unterschiedliche Legal-ID-Menge?!", record_indices[i]);
        if sorted_sync.is_empty() {
            continue;
        }
        n_total += 1;
        if sorted_sync[0].0 != sorted_inter[0].0 {
            n_argmax_mismatch += 1;
        }

        let mut moon_arr_sync = [0f32; 5];
        for (j, s) in sync_moon[i].iter().take(5).enumerate() {
            moon_arr_sync[j] = *s;
        }
        let mut moon_arr_inter = [0f32; 5];
        for (j, s) in inter_moon.iter().take(5).enumerate() {
            moon_arr_inter[j] = *s;
        }
        let (acts_sync, _) = build_untried_actions(state, &sync_policy[i], &moon_arr_sync, true, MOON_ORDER_VARIANTS_DEFAULT);
        let (acts_inter, _) = build_untried_actions(state, &inter_policy, &moon_arr_inter, true, MOON_ORDER_VARIANTS_DEFAULT);
        assert_eq!(acts_sync.len(), acts_inter.len(), "record #{}: unterschiedliche Kandidatenzahl?!", record_indices[i]);
        let n_root = acts_sync.len();
        let m_prime = m_for_400_sims.min(n_root);

        let seed = 900_000_000u64 + record_indices[i] as u64;
        let mut rng_a = StdRng::seed_from_u64(seed);
        let mut rng_b = StdRng::seed_from_u64(seed);
        let set_sync = gumbel_topm_set(&acts_sync, m_prime, &mut rng_a);
        let set_inter = gumbel_topm_set(&acts_inter, m_prime, &mut rng_b);
        let matches = set_sync.len() == set_inter.len() && set_sync.iter().all(|a| set_inter.contains(a));
        if !matches {
            n_topm_mismatch += 1;
        }
    }

    println!("\n=== Entscheidungsgleichheit synchron<->verschraenkt (Weg V) ===");
    println!("Stellungen verarbeitet: {n_total}");
    println!(
        "Argmax-Abweichung:      {n_argmax_mismatch}/{n_total} ({:.4}%)",
        n_argmax_mismatch as f64 / n_total as f64 * 100.0
    );
    println!(
        "Top-{m_for_400_sims}-Mengen-Abweichung: {n_topm_mismatch}/{n_total} ({:.4}%)",
        n_topm_mismatch as f64 / n_total as f64 * 100.0
    );
}

/// Realistische "Baumarbeit" zwischen zwei Blattanfragen EINES Fadens --
/// HERGELEITET (NICHT frisch gemessen fuer dieses Modell/diese Maschine),
/// aus `evaluations/selfplay_time_profile.json`: Netz-Anteil 61,96% der
/// Gesamtzeit (4845457676500ns) ueber 1.314.962 Netz-Aufrufe ->
/// `(1-0.6196)*4845457676500/1314962 ≈ 1.401.723ns ≈ 1,40ms` "Rest" je
/// Netz-Aufruf (Tiling+Bootstrap+R5+Rest-Kategorien zusammen). Diese
/// Herleitung selbst ist in dieser Sitzung NICHT nachgemessen worden
/// (andere Maschine/anderes Modell als hier) -- als Naeherung markiert.
const SYNTHETIC_TREE_WORK: std::time::Duration = std::time::Duration::from_micros(1402);

/// Busy-Spin (bewusst KEIN `thread::sleep`) fuer ungefaehr `dur`: reale
/// Baumarbeit (Tiling-Solver, Board-Updates) ist CPU-gebunden und
/// konkurriert dadurch mit ANDEREN Faeden um Kerne -- ein `sleep` wuerde
/// den Kern freigeben und damit die Kernkonkurrenz-Dynamik verfaelschen,
/// die genau hier nachgebildet werden soll. Kalibrierung ist grob
/// (Wall-Clock-Polling), fuer den Zweck (Duty-Verhaeltnis nachbilden,
/// nicht Zyklen zaehlen) ausreichend.
fn busy_spin(dur: std::time::Duration) {
    let t0 = std::time::Instant::now();
    let mut x: u64 = 0xDEAD_BEEF;
    while t0.elapsed() < dur {
        x = x.wrapping_add(1).wrapping_mul(2654435761);
    }
    std::hint::black_box(x);
}

/// ABNAHME Punkt 3: Evals/s verschraenkt gegen synchron, bei einer
/// realistischen Fadenzahl -- UND der tatsaechlich erreichte mittlere
/// Batch UNTER ECHTER (synthetischer, aber kalibrierter) Baumarbeit
/// zwischen den Anfragen (`SYNTHETIC_TREE_WORK`) -- das ist die Zahl, die
/// `interleave_concurrency_probe.rs` offenlassen musste (dortige Faeden
/// taten zwischen zwei Anfragen NICHTS, Bestfall fuer die Fuellung).
///
/// ZWEI Arme, gleiche Zustaende/Merkmale, gleiche Fadenzahl (der fruehere
/// Arm 3, verschraenkt + Torch/CUDA-IPC, ist mit Weg A am 2026-08-15
/// entfernt worden -- gemessen verworfen, PREREG §9):
/// 1. **Synchron** (heutiges Verhalten): `Net::eval_batch(&[feats])`
///    direkt, kein Sammel-Faden.
/// 2. **Verschraenkt, tract**: derselbe Aufruf ueber den Sammel-Faden --
///    isoliert die Wirkung der Buendel-MECHANIK allein.
///
/// `#[ignore]`: braucht das lokale ONNX-Modell.
#[test]
#[ignore]
fn interleaved_throughput_vs_synchronous() {
    use crate::net::Net;
    use std::sync::Arc;
    use std::time::Instant;

    let onnx_path = crate::net::test_champion_model_path();
    let net = Arc::new(Net::load_auto(onnx_path.to_str().unwrap()).unwrap_or_else(|e| panic!(
        "{onnx_path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    )));

    // Ein paar echte Drafting-Zustaende (kein frozen-Set noetig hier --
    // reiner Durchsatz-/Batch-Test, keine Entscheidungs-Analyse).
    let mut rng = StdRng::seed_from_u64(20260812);
    let mut pool: Vec<Vec<f32>> = Vec::new();
    for tag in 0..64u64 {
        if let Some(s) = random_drafting_state(tag, 5 + (tag % 7) as u32, &mut rng) {
            pool.push(crate::features::features_for_net(&net, &s));
        }
    }
    assert!(
        !pool.is_empty(),
        "keine Drafting-Zustaende erzeugbar -- Test-Aufbau defekt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    );
    let pool = Arc::new(pool);

    const N_THREADS: usize = 11; // heutige Selfplay-Konvention (siehe Bericht).
    const ITERS_PER_THREAD: usize = 60;

    // ── Arm 1: synchron ──
    let t0 = Instant::now();
    let handles: Vec<_> = (0..N_THREADS)
        .map(|tid| {
            let net = Arc::clone(&net);
            let pool = Arc::clone(&pool);
            std::thread::spawn(move || {
                for it in 0..ITERS_PER_THREAD {
                    let f = &pool[(tid * 7 + it) % pool.len()];
                    let _ = net.eval_batch(&[f.as_slice()]).expect("eval_batch(1)");
                    busy_spin(SYNTHETIC_TREE_WORK);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let sync_elapsed = t0.elapsed();
    let total_evals = (N_THREADS * ITERS_PER_THREAD) as f64;
    let sync_rate = total_evals / sync_elapsed.as_secs_f64();

    // ── Arm 2: verschraenkt, tract ──
    std::env::set_var("MOSAIC_INTERLEAVE_ENABLED", "1");
    std::env::set_var("MOSAIC_INTERLEAVE_BATCH_MAX", crate::net::EVAL_BATCH_MAX_N.to_string());
    std::env::set_var("MOSAIC_INTERLEAVE_FILL_TIMEOUT_US", "200");
    crate::net_batcher::ensure_batcher_for(&net);
    let batcher = crate::net_batcher::lookup(&net).expect("Sammel-Faden sollte registriert sein");
    let batches_before = batcher.stats.batches.load(std::sync::atomic::Ordering::Relaxed);
    let rows_before = batcher.stats.rows.load(std::sync::atomic::Ordering::Relaxed);

    let t1 = Instant::now();
    let handles: Vec<_> = (0..N_THREADS)
        .map(|tid| {
            let batcher = Arc::clone(&batcher);
            let pool = Arc::clone(&pool);
            std::thread::spawn(move || {
                for it in 0..ITERS_PER_THREAD {
                    let f = &pool[(tid * 7 + it) % pool.len()];
                    let _ = batcher.eval_rows(&[f.as_slice()]).expect("eval_rows");
                    busy_spin(SYNTHETIC_TREE_WORK);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let inter_tract_elapsed = t1.elapsed();
    let inter_tract_rate = total_evals / inter_tract_elapsed.as_secs_f64();
    let batches_delta = batcher.stats.batches.load(std::sync::atomic::Ordering::Relaxed) - batches_before;
    let rows_delta = batcher.stats.rows.load(std::sync::atomic::Ordering::Relaxed) - rows_before;
    let mean_batch_tract = if batches_delta > 0 { rows_delta as f64 / batches_delta as f64 } else { 0.0 };

    println!("\n=== Durchsatz verschraenkt<->synchron (Weg V), N={N_THREADS} Faeden, {ITERS_PER_THREAD} Iters/Faden ===");
    println!("Synchron            : {sync_rate:.1} Evals/s ({sync_elapsed:?})");
    println!(
        "Verschraenkt (tract) : {inter_tract_rate:.1} Evals/s ({inter_tract_elapsed:?}), mittlerer Batch = {mean_batch_tract:.2} ({batches_delta} Batches, {rows_delta} Zeilen)"
    );
}

// ═══════════════════════════════════════════════════════════════════
// Ownership-Verbraucher Teil 1 (`evaluations/PREREG_ownership_consumer.md`
// §2/§6) -- Tor B (Bestandsschutz) und der Formel-Beleg.
// ═══════════════════════════════════════════════════════════════════

/// Synthetische Ownership-LOGITS: `-20` ueberall (sigmoid ~ 2e-9),
/// `+20` (sigmoid ~ 1) auf den Feldern von Spalte `spalte` in der
/// EGO-Haelfte `[0:36]`. `-20` als Grundwert statt 0: bei p=0,5 wuerde
/// jede der uebrigen fuenf Spalten ueber `0,5^6 * 7` einen Untergrund von
/// zusammen ~0,55 Punkten erzeugen und den Formel-Beleg verwaessern.
fn synth_ownership_column(breite: usize, spalte: usize) -> Vec<f32> {
    let mut v = vec![-20.0f32; breite];
    for r in 0..6 {
        v[crate::scoring::ownership_index_for_grid(r, spalte)] = 20.0;
    }
    v
}

/// TOR B, Teil 1: bei ungesetztem `MOSAIC_OWNERSHIP_W` (Default 0,0) ist
/// der Verbraucher tot -- `apply_ownership_shaping` gibt den Blattwert
/// BIT-GENAU unveraendert zurueck, egal was der Kopf sagt und egal, ob er
/// 72 oder 140 breit ist. Muster von
/// `merged_shaping_is_exact_identity_by_default`.
#[test]
fn ownership_shaping_is_exact_identity_by_default() {
    assert_eq!(
        ownership_weight(),
        0.0,
        "Test-Voraussetzung: MOSAIC_OWNERSHIP_W darf hier nicht gesetzt sein"
    );
    let mut rng = StdRng::seed_from_u64(20260816);
    let mut checked = 0;
    for gi in 0..8u64 {
        let Some(state) = random_drafting_state(gi, 16, &mut rng) else { continue };
        for breite in [0usize, 71, 72, 140] {
            let own = if breite == 0 { Vec::new() } else { synth_ownership_column(breite, 2) };
            for v in [[0.5f64, 0.5f64], [0.9, 0.2], [0.0, 1.0], [1.0, 0.0]] {
                assert_eq!(
                    apply_ownership_shaping(v, &state, &own),
                    v,
                    "Spiel {gi}, Kopfbreite {breite}: w_own=0 muss exakte Identitaet sein"
                );
            }
        }
        checked += 1;
    }
    assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
}

/// TOR B, Teil 2 (Paritaetsprobe): `net_leaf_eval` liefert bei Default
/// denselben Wert wie der Pfad OHNE den neuen `apply_ownership_shaping`-
/// Aufruf -- bit-genau, gegen einen von Hand nachgebauten Alt-Pfad.
/// Gleiches Muster wie
/// `net_leaf_eval_matches_pre_unlock_shaping_path_when_weight_is_zero`.
#[test]
fn net_leaf_eval_matches_pre_ownership_shaping_path_when_weight_is_zero() {
    assert_eq!(ownership_weight(), 0.0, "Test-Voraussetzung: MOSAIC_OWNERSHIP_W ungesetzt");
    let net = load_test_net();
    assert!(net.has_own_head(), "Test-Voraussetzung: der Champion traegt einen ownership-Output");

    let mut rng = StdRng::seed_from_u64(20260817);
    let mut checked = 0;
    for gi in 0..10u64 {
        let Some(state) = random_drafting_state(gi, 14, &mut rng) else { continue };
        let actual = net_leaf_eval(&net, &state);

        let feats = crate::features::features_for_net(&net, &state);
        let mut flipped = state.clone();
        flipped.current_player = 1 - state.current_player;
        let other_feats = crate::features::features_for_net(&net, &flipped);
        let (
            (_l, value, _m, points, opp_points, own),
            (_ol, o_value, _om, o_points, o_opp_points, _o_own),
        ) = net.eval_pair_ex(&feats, &other_feats).expect("eval_pair_ex (Alt-Pfad)");
        // Der Kopf IST da und wird auch gelesen -- der Test darf nicht
        // deshalb gruen sein, weil gar nichts durchkommt.
        assert_eq!(
            own.len(),
            2 * crate::scoring::OWNERSHIP_FIELDS,
            "Spiel {gi}: ownership kommt nicht (in erwarteter Breite) durch die Inferenzkette"
        );
        let mover_val = blended_leaf_win_prob(&value, &points, &opp_points);
        let other_val = blended_leaf_win_prob(&o_value, &o_points, &o_opp_points);
        let raw = if state.current_player == 0 { [mover_val, other_val] } else { [other_val, mover_val] };
        let expected = apply_scoring_shaping(apply_value_shrink(raw, state.round_number), &state);

        assert_eq!(actual, expected, "Spiel {gi}: net_leaf_eval weicht bei w_own=0 vom Alt-Pfad ab");
        checked += 1;
    }
    assert!(checked >= 6, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
}

/// Robuste Kopf-Erkennung (Auftragspunkt 2): ein FEHLENDER oder zu
/// SCHMALER Kopf darf bei `w_own > 0` nicht panisch werden, sondern
/// verhaelt sich wie Gewicht 0 -- der 72er-Kopf des amtierenden Champions
/// UND der 140er der Sweep-Checkpoints muessen dagegen BEIDE steuern
/// koennen (identisch, weil nur die ersten 72 Werte gelesen werden).
#[test]
fn ownership_shaping_tolerates_missing_and_too_narrow_head() {
    let mut rng = StdRng::seed_from_u64(20260818);
    let Some(mut state) = random_drafting_state(3, 16, &mut rng) else {
        panic!("Testaufbau: random_drafting_state lieferte keinen Zustand");
    };
    state.scoring_tile_ids = vec![1];
    let v = [0.5f64, 0.5f64];
    let gew = [1.0f64; 8];
    let scale = [WERTUNG_SHAPING_SCALE; 8];

    for zu_schmal in [Vec::new(), vec![0.0f32; 35], vec![0.0f32; 71]] {
        assert_eq!(
            apply_ownership_shaping_full(v, &state, &zu_schmal, 0.5, &gew, false, &scale),
            v,
            "Kopfbreite {} muss sich wie w_own=0 verhalten (kein Panic, kein Teil-Shift)",
            zu_schmal.len()
        );
    }

    let out72 = apply_ownership_shaping_full(v, &state, &synth_ownership_column(72, 2), 0.5, &gew, false, &scale);
    let out140 = apply_ownership_shaping_full(v, &state, &synth_ownership_column(140, 2), 0.5, &gew, false, &scale);
    assert_ne!(out72, v, "ein brauchbarer 72er-Kopf muss den Blattwert bewegen");
    assert_eq!(out72, out140, "72er- und 140er-Kopf muessen denselben Shift liefern (nur [0:72] wird gelesen)");
}

/// FORMEL-BELEG (Auftrag: "sonst ist die Formel nur behauptet"): mit
/// einem KUENSTLICHEN Ownership-Vektor -- eine Spalte sicher, alles
/// andere sicher leer -- und nur Kriterium 1 gezogen muss der Shift exakt
/// `w_own * gew_1 * tanh(7 / 50)` sein, und er darf NUR bei dem Spieler
/// landen, dem die Ego-Haelfte `[0:36]` gehoert.
#[test]
fn ownership_shaping_returns_exactly_the_prereg_formula_and_the_right_half() {
    let mut rng = StdRng::seed_from_u64(20260819);
    let Some(mut state) = random_drafting_state(5, 16, &mut rng) else {
        panic!("Testaufbau: random_drafting_state lieferte keinen Zustand");
    };
    // Nur die Vertikale gezogen -- sonst rechnete der Untergrund anderer
    // Kriterien mit und der Beleg waere nicht mehr exakt.
    state.scoring_tile_ids = vec![1];

    let w_own = 0.4f64;
    let gew = [1.0f64; 8];
    let scale = [WERTUNG_SHAPING_SCALE; 8];
    let own = synth_ownership_column(72, 2);
    let v = [0.5f64, 0.5f64];
    let out = apply_ownership_shaping_full(v, &state, &own, w_own, &gew, false, &scale);

    let expected_shift = w_own * (7.0f64 / WERTUNG_SHAPING_SCALE).tanh();
    let ego = state.current_player;
    let gegner = 1 - ego;
    assert!(
        (out[ego] - (v[ego] + expected_shift)).abs() < 1e-6,
        "Ego-Shift weicht von w_own*tanh(7/50)={expected_shift} ab: out={out:?}"
    );
    // Die Gegner-Haelfte `[36:72]` steht auf -20 (sicher leer) -> E_1 = 0
    // -> tanh(0) = 0 -> kein Shift.
    assert!(
        (out[gegner] - v[gegner]).abs() < 1e-9,
        "Gegner-Haelfte war leer, darf keinen Shift bekommen: out={out:?}"
    );

    // Gegenprobe der Perspektive: dieselbe Spalte in die GEGNER-Haelfte
    // gelegt muss den Shift auf den anderen Spieler drehen.
    let mut own_gegner = vec![-20.0f32; 72];
    for r in 0..6 {
        own_gegner[crate::scoring::OWNERSHIP_FIELDS + crate::scoring::ownership_index_for_grid(r, 2)] = 20.0;
    }
    let out2 = apply_ownership_shaping_full(v, &state, &own_gegner, w_own, &gew, false, &scale);
    assert!(
        (out2[gegner] - (v[gegner] + expected_shift)).abs() < 1e-6,
        "Gegner-Shift weicht ab: out2={out2:?}"
    );
    assert!((out2[ego] - v[ego]).abs() < 1e-9, "Ego darf jetzt keinen Shift bekommen: out2={out2:?}");

    // Kriteriengewicht 0 schaltet das Kriterium vollstaendig ab.
    let mut gew_aus = [1.0f64; 8];
    gew_aus[1] = 0.0;
    assert_eq!(
        apply_ownership_shaping_full(v, &state, &own, w_own, &gew_aus, false, &scale),
        v,
        "gew_1=0 muss Kriterium 1 vollstaendig abschalten"
    );
}

/// Die beiden neuen Knoepfe stehen bei ungesetzter Umgebung auf ihren
/// dokumentierten Defaults -- `w_own=0` (aus) und `gew` alle 1,0 (der
/// Hauptschalter ist `w_own`, nicht die Kriteriengewichte).
#[test]
fn ownership_knobs_default_to_off_weight_and_unit_criteria() {
    assert_eq!(ownership_weight(), 0.0);
    assert_eq!(ownership_weights(), [1.0; 8]);
}

// ── Baustein 2: MOSAIC_OWNERSHIP_SCALE (PREREG_reachability_target.md par.6) ──

/// (a) Default: `ownership_scale()` liefert je Kriterium die alte feste
/// Konstante `WERTUNG_SHAPING_SCALE` (50.0) -- byte-identisches
/// Bestandsverhalten, ungesetzte Env-Var.
#[test]
fn ownership_scale_defaults_to_scoring_shaping_scale_per_criterion() {
    assert_eq!(ownership_scale(), [WERTUNG_SHAPING_SCALE; 8]);
}

/// (a) Formel-Beleg mit dem Default-Nenner reproduziert exakt dieselbe
/// alte Formel `tanh(E/50)` wie vor Baustein 2 (alte Konstante hier
/// explizit nachgebaut, nicht aus `ownership_scale()` gelesen -- sonst
/// waere der Test gegen sich selbst blind fuer eine falsche Aenderung an
/// der Konstante).
#[test]
fn ownership_shaping_full_with_default_denominator_reproduces_old_formula_bit_exactly() {
    const ALTE_KONSTANTE: f64 = 50.0;
    let mut rng = StdRng::seed_from_u64(20260819100);
    let Some(mut state) = random_drafting_state(7, 16, &mut rng) else {
        panic!("Testaufbau: random_drafting_state lieferte keinen Zustand");
    };
    state.scoring_tile_ids = vec![1];
    let w_own = 0.4f64;
    let gew = [1.0f64; 8];
    let own = synth_ownership_column(72, 2);
    let v = [0.5f64, 0.5f64];

    let scale_default = [ALTE_KONSTANTE; 8];
    let out = apply_ownership_shaping_full(v, &state, &own, w_own, &gew, false, &scale_default);
    // Die alte Formel wird ueber DIESELBE Pipeline nachgebaut (sigmoid ->
    // expected_plate_points -> tanh(e/50) mit der expliziten alten
    // Konstante, NICHT ueber ownership_scale()). Ein analytisches E=7,0
    // taugt hier nicht als Erwartung: der synthetische Kopf liefert
    // sigmoid(+-20) = 1 - 2e-9 je Zelle, das Sechser-Produkt drueckt E um
    // ~9e-8 unter 7,0 -- der erste Wurf dieses Tests scheiterte daran mit
    // einer Abweichung von 3e-9 bei Toleranz 1e-12.
    let ego = state.current_player;
    let mut p_own = [0.0f64; crate::scoring::OWNERSHIP_FIELDS];
    for (f, slot) in p_own.iter_mut().enumerate() {
        // Ego-Haelfte liegt bei [0:36], und `ego == current_player`.
        *slot = sigmoid(own[f] as f64);
    }
    let e = crate::scoring::expected_plate_points(&state.players[ego], &p_own, &state.scoring_tile_ids);
    let expected_shift: f64 =
        w_own * (0..8).map(|k| gew[k] * (e[k] / ALTE_KONSTANTE).tanh()).sum::<f64>();
    assert!(
        (out[ego] - (v[ego] + expected_shift)).abs() < 1e-15,
        "Default-Nenner muss bitgleich die alte Formel tanh(E/50) reproduzieren: out={out:?}, erwartet={}",
        v[ego] + expected_shift
    );
}

/// (b) Ein gesetzter (nicht-uniformer) Nenner je Kriterium AENDERT das
/// Ergebnis gegenueber dem flachen Default -- direkt an der reinen
/// Funktion geprueft (kein Env-Var/OnceLock-Umweg, siehe Testkommentar
/// oben bei `apply_scoring_shaping_full`).
#[test]
fn ownership_scale_je_kriterium_aendert_den_shift_gegenueber_flachem_default() {
    let mut rng = StdRng::seed_from_u64(20260819101);
    let Some(mut state) = random_drafting_state(9, 16, &mut rng) else {
        panic!("Testaufbau: random_drafting_state lieferte keinen Zustand");
    };
    state.scoring_tile_ids = vec![1];
    let w_own = 0.4f64;
    let gew = [1.0f64; 8];
    let own = synth_ownership_column(72, 2);
    let v = [0.5f64, 0.5f64];

    let scale_flat = [WERTUNG_SHAPING_SCALE; 8];
    let mut scale_k1_eng = [WERTUNG_SHAPING_SCALE; 8];
    scale_k1_eng[1] = 1.0; // par.6: gemessener Nenner fuer k1 ~1 statt 50

    let out_flat = apply_ownership_shaping_full(v, &state, &own, w_own, &gew, false, &scale_flat);
    let out_eng = apply_ownership_shaping_full(v, &state, &own, w_own, &gew, false, &scale_k1_eng);
    assert_ne!(
        out_flat, out_eng,
        "ein engerer Nenner fuer Kriterium 1 muss den Shift gegenueber dem flachen Default veraendern"
    );
}


// ═══════════════════════════════════════════════════════════════════════
// Sammel-Faden-Waechter (Review #11) und Startsetzungs-Priors
// ═══════════════════════════════════════════════════════════════════════

fn champion_net_for_aggr() -> Net {
    let path = crate::net::test_champion_model_path();
    Net::load_auto(path.to_str().unwrap())
        .unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e}) -- nie leer gruen (Nutzer-Regel)"))
}

/// Review #11: die Paar-Zerlegung behaelt `opp_points`; bei `w != 0` gibt
/// `try_batched_pair_ex` vor jedem Registry-Zugriff `None`.
#[test]
fn batched_pair_keeps_opp_points() {
    // Liest den prozessweiten Blend (Bestandsseite): gegen die
    // `set_aggression_params`-Tests serialisieren.
    let _guard = AGGRESSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let row = |k: f32| (vec![k], vec![k + 0.1], vec![k + 0.2], vec![k + 0.3], vec![k + 0.4], vec![k + 0.5]);
    let (a, b) = split_batched_pair(vec![row(1.0), row(2.0)]).expect("zwei Zeilen");
    assert_eq!((a.4.clone(), b.4.clone()), (vec![1.4f32], vec![2.4f32]));
    assert!(batched_pair_allowed(0.0));
    assert!(!batched_pair_allowed(0.1));
    let net = champion_net_for_aggr();
    let f = vec![0.0f32; 4];
    assert!(try_batched_pair_ex(&net, &f, &f, 0.1).is_none(), "w der Seite != 0 -> synchroner Pfad");
}

/// K1 (`PREREG_entity_search_generations.md` par.3): die Priors der
/// Startsetzung kommen aus der Sicht des SETZENDEN Spielers. Erste Setzung
/// (Nicht-Starter legt, `current_player` = Starter): Merkmale und Priors
/// gleich denen eines Zustands mit `current_player = Setzender`, und die
/// Merkmale sind NICHT die des unveraenderten Zustands (sonst waere der
/// Test leer gruen). Zweite Setzung (Starter legt): Ego-Sicht = Zustand.
#[test]
fn start_placement_priors_use_the_placing_players_view() {
    let net = champion_net_for_aggr();
    let mut rng = StdRng::seed_from_u64(11);
    let ids = crate::scoring::sample_valid_scoring_ids(3, &mut rng);
    let mut game = Game::start(["A".into(), "B".into()], 0, ids, &mut rng);
    let starter = game.state.current_player;
    let non_starter = 1 - starter;
    assert!(game.state.players[non_starter].start_tile_pending, "Testvoraussetzung");

    let to_candidates = |state: &GameState, pi: usize| -> Vec<StartPlacementCandidate> {
        crate::self_play::start_placement_kandidaten(state, pi)
            .iter()
            .map(|&(_s, tile_id, r, c, rot)| StartPlacementCandidate {
                tile_id,
                display_index: state.dome_display.iter().position(|t| t.tile_id == tile_id).unwrap_or(0),
                slot_row: r,
                slot_col: c,
                rotation: rot,
                prior: 0.0,
                visits: 0,
                q: 0.0,
            })
            .collect()
    };

    // Erste Setzung: der Nicht-Starter.
    let mut by_hand = game.state.clone();
    by_hand.current_player = non_starter;
    let ego = start_placement_ego_state(&game.state, non_starter);
    assert_eq!(ego.current_player, non_starter);
    let f_ego = crate::features::features_for_net(&net, &ego);
    assert_eq!(f_ego, crate::features::features_for_net(&net, &by_hand), "Ego-Sicht = Zustand mit current_player = Setzender");
    assert_ne!(
        f_ego,
        crate::features::features_for_net(&net, &game.state),
        "die Sicht des Setzenden muss sich von der des Starters unterscheiden"
    );
    let cands = to_candidates(&game.state, non_starter);
    assert!(!cands.is_empty(), "Testvoraussetzung: Kandidaten vorhanden");
    assert_eq!(
        start_placement_priors(&net, &game.state, non_starter, &cands),
        start_placement_priors_from_ego(&net, &by_hand, &cands),
        "Priors des Nicht-Starters aus dessen Sicht"
    );

    // Zweite Setzung: der Starter; Ego-Sicht ist der Zustand selbst.
    let (t, r, c, rot) = crate::self_play::choose_start_placement(&game.state, non_starter).expect("Setzung");
    crate::game::apply_start_placement(&mut game.state, non_starter, t, r, c, rot).expect("Setzung greift");
    assert!(matches!(start_placement_ego_state(&game.state, starter), std::borrow::Cow::Borrowed(_)));
    let cands = to_candidates(&game.state, starter);
    assert_eq!(
        start_placement_priors(&net, &game.state, starter, &cands),
        start_placement_priors_from_ego(&net, &game.state, &cands),
        "Priors des Starters: Bestand"
    );
}


