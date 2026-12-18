//! Gezielte Diagnose-Sonde (PREREG_agent_encapsulation.md par.8e-Folge,
//! "Kernbeweis" seed 910002, Runde 2, Kachel 4 -> Slot (2,1), Rotations-
//! Divergenz): prueft am EXAKT isolierten Entscheidungspunkt (Zustand per
//! Python/RefereeGame::state_json() eingefroren, siehe
//! isolate_rotation_decision.py) zwei Dinge:
//!  1. Ist der exact-JSON-Rundtrip (state_to_json_exact -> json_to_state_exact
//!     -> state_to_json_exact) an DIESER Stellung wirklich verlustfrei
//!     (JSON-Wert-Gleichheit vor/nach)? Wenn nein: welches Feld weicht ab.
//!  2. Q/Visits/Prior je Rotationskandidat + gewaehlte Aktion, bei
//!     WIEDERHOLTEM Aufruf mit demselben (state, seed) -- Determinismus-
//!     Selbstcheck der Suche auf dem rekonstruierten Zustand.
//!
//! Aufruf: cargo run --release --example rotation_divergence_910002_probe -- \
//!   <target_rotation_state.json> <model.onnx>

use mosaic_rust::game::drafting_actions;
use mosaic_rust::net::Net;
use mosaic_rust::net_mcts::{net_effective_sims, net_root_child_stats_and_policy, net_search_drafting_action, SearchConfig};
use mosaic_rust::serialize::{action_to_dict, json_to_state_exact, state_to_json_exact};
use rand::rngs::StdRng;
use rand::SeedableRng;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let capture_path = args.get(1).expect("Arg 1: Pfad zu target_rotation_state.json");
    let model_path = args.get(2).expect("Arg 2: Pfad zum .onnx-Modell");

    let raw = std::fs::read_to_string(capture_path).expect("capture-Datei lesbar");
    let outer: serde_json::Value = serde_json::from_str(&raw).expect("capture JSON parsebar");
    let state_json_str = outer["state_json"].as_str().expect("state_json ist ein String");
    let seed: u64 = outer["seed"].as_u64().expect("seed ist u64");
    println!("geladen: seed={seed}, current_player={}, board_a={}", outer["current_player"], outer["board_a"]);

    let inner: serde_json::Value = serde_json::from_str(state_json_str).expect("state_json innen parsebar");

    // ── TEST 1: Rundtrip-Verlustfreiheit an GENAU dieser Stellung ──
    let mut state1 = json_to_state_exact(&inner).expect("json_to_state_exact");
    let rehydrated = state_to_json_exact(&state1, true);

    if inner == rehydrated {
        println!("TEST1 RUNDTRIP: IDENTISCH (state_to_json_exact(json_to_state_exact(x)) == x)");
    } else {
        println!("TEST1 RUNDTRIP: ABWEICHUNG GEFUNDEN");
        diff_json("$", &inner, &rehydrated);
    }

    // ── TEST 1b: gezielte Gegenprobe -- serialize.rs:823 rekonstruiert
    // `dome_tiles_placed_this_round` NUR aus dem `can_place_dome`-Bool (0 oder
    // DOME_TILES_PER_ROUND), nie als echte Zwischenzahl 1 (dokumentierte
    // Naeherung, serialize.rs:597-606, Kategorie 3). An DIESER Stellung ist
    // `tokens_used=1` (Log: "[Plaettchen 2/2]", der Spieler hat sein erstes
    // Kuppelplaettchen dieser Runde schon gelegt) -- die REKONSTRUIERTE
    // `dome_tiles_placed_this_round` sollte also 1 sein, nicht 0/2. Patch
    // testweise auf den aus `tokens_used` abgeleiteten Wert (identisches
    // Muster zu `self_play::seed_state_fixup`, der GENAU diese Luecke fuer
    // den Seeding-Pfad behebt -- referee.rs/json_to_state_exact rufen ihn
    // NICHT auf) und vergleiche die Suche VOR/NACH dem Patch.
    let cur_player = state1.current_player;
    let true_dome_tiles_placed = state1.players[cur_player].player_tokens_used.min(2);
    println!(
        "\nTEST1b GEGENPROBE: current_player={cur_player} player_tokens_used={} \
         dome_tiles_placed_this_round(rekonstruiert)={} vs. abgeleitet-korrekt={true_dome_tiles_placed}",
        state1.players[cur_player].player_tokens_used,
        state1.players[cur_player].dome_tiles_placed_this_round,
    );

    // ── TEST 2: Determinismus-Selbstcheck der Suche auf dem rekonstruierten Zustand ──
    // NEUE HYPOTHESE (dieser Agent, 2026-08-24): RefereeGame::drafting_decide_and_apply_inprocess
    // nutzt den Netz-Cache der LEBENDEN RefereeGame-Instanz (frueh geladen), waehrend
    // FrozenWorkerEngine::new() (Worker-Pfad) EINE EIGENE, ZWEITE Net::load_auto()-Instanz
    // DESSELBEN .onnx-Files haelt -- zwei UNABHAENGIGE tract-Ladevorgaenge. Lade das Modell
    // hier bewusst ZWEIMAL (net_a, net_b) und vergleiche die Suche auf BEIDEN Instanzen mit
    // identischem (state1, seed) -- prueft, ob zwei unabhaengige Ladevorgaenge DESSELBEN Files
    // bitgleiche Suchergebnisse liefern.
    let net_a = Net::load_auto(model_path).expect("Net::load_auto (Instanz A)");
    let net_b = Net::load_auto(model_path).expect("Net::load_auto (Instanz B)");
    // `long_row_init_shaping_w: 0.0` = Bestandsverhalten (Term aus) --
    // diese Sonde ist ein Byte-Identitaets-Nachweis, ihr Suchverhalten
    // MUSS unveraendert bleiben.
    let search_config = SearchConfig {
        implicit_minimax_alpha: 0.0,
        long_row_init_shaping_w: 0.0,
        score_utility_c: 0.0,
        score_utility_b: 20.0,
        score_utility_root_margin: None,
        envelope_search_c: 0.0,
        envelope_tiling_w: 0.0,
        envelope_profile: mosaic_rust::envelope::ENVELOPE_PROFILE_DEFAULT,
        envelope_tiling_value_w: 0.0,
        envelope_projection_mode: 0,
        envelope_flush_w: 0.0,
        envelope_hull_form: 1,
        special_row6_w: 0.0,
        // par.12c: beide Zell-Knoepfe aus -- diese Sonde ist ein
        // Byte-Identitaets-Nachweis (siehe Kommentar oben).
        dead_cell_w: 0.0,
        out_wild_w: 0.0,
        // K4 (PREREG_round_estimate_leaf_term.md par.3): Rundenschaetzer-Term
        // aus, aus demselben Grund wie die Zell-Knoepfe darueber.
        round_est_c: 0.0,
        round_est_b_profile: mosaic_rust::net_mcts::ROUND_EST_B_PROFILE_DEFAULT,
        // K6 (PREREG_special_tile_yield.md par.13.1): Spezial-Freischaltungs-
        // Term aus, aus demselben Grund wie K4 darueber.
        special_unlock_w: 0.0,
        special_unlock_beta: mosaic_rust::net_mcts::SPECIAL_UNLOCK_BETA_DEFAULT,
        // PREREG_dome_return_order.md par.4: Rueckgabe in Ziehreihenfolge
        // (Modus 0), aus demselben Grund wie die Knoepfe darueber.
        return_order_mode: 0,
        start_by_search: 0,
        // PREREG_moon_stack_order.md par.4: hier steht BEWUSST der Default 1
        // (Fan-out an) und nicht 0 -- der Bestand dieses Knopfs ist der
        // eingeschaltete Zustand, und diese Sonde ist ein
        // Byte-Identitaets-Nachweis.
        moon_order_variants: mosaic_rust::net_mcts::MOON_ORDER_VARIANTS_DEFAULT,
        // par.9: wird bei `moon_order_variants != 2` nie gelesen -- der
        // Default steht hier nur, damit das Struct-Literal vollstaendig ist.
        moon_order_search_sims: mosaic_rust::net_mcts::MOON_ORDER_SEARCH_SIMS_DEFAULT,
        // par.11 Weg C3: aus, aus demselben Grund -- diese Sonde ist ein
        // Byte-Identitaets-Nachweis und darf keinen Knopf mitfuehren.
        moon_order_search_scale: mosaic_rust::net_mcts::MOON_ORDER_SEARCH_SCALE_DEFAULT,
        // PREREG_asymmetric_selfplay.md par.5e1: Stichentscheid der tau-Zugwahl
        // aus (Bestand), aus demselben Grund wie die Knoepfe darueber.
        tau_tiebreak_q: mosaic_rust::net_mcts::TAU_TIEBREAK_Q_DEFAULT,
        // Variante B des Rundenuebergangs (PREREG_round_transition_search_
        // sampling.md par.9): AUS, aus demselben Grund wie die Knoepfe darueber.
        // Der Pro-Suche-Kontext ist `None` -- er entsteht ohnehin erst an der
        // Wurzel einer Suche und nie in einem Struct-Literal.
        round_transition_leaf: mosaic_rust::net_mcts::ROUND_TRANSITION_LEAF_DEFAULT,
        round_transition_leaf_ctx: None,
        // Netz-Stichentscheid im Tiling (PREREG_round_transition_search_
        // sampling.md par.16.10): hier steht BEWUSST der Default 1 und nicht
        // 0 -- der Bestand dieses Knopfs ist der eingeschaltete Zustand,
        // gleiche Lage wie bei `moon_order_variants` darueber, und diese
        // Sonde ist ein Byte-Identitaets-Nachweis.
        net_tiling_tiebreak: mosaic_rust::tiling_solver::NET_TILING_TIEBREAK_DEFAULT,
        // E1 (PREREG_evaluator_pretests.md par.5a): Einpass-Konsum AUS und
        // Runde-5-Loeser AN (PREREG_r5_net_vs_solver.md par.2) -- beides der
        // Bestand, aus demselben Grund wie die Knoepfe darueber.
        single_pass_other_val: mosaic_rust::net_mcts::SINGLE_PASS_OTHER_VAL_DEFAULT,
        two_pass_symmetric: false,
        two_pass_max_depth: None,
        world_check: mosaic_rust::net_mcts::WORLD_CHECK_OFF,
        world_check_delta_q: None,
        world_check_worlds: mosaic_rust::net_mcts::WORLD_CHECK_WORLDS_DEFAULT,
        world_check_sims_frac: mosaic_rust::net_mcts::WORLD_CHECK_SIMS_FRAC_DEFAULT,
        world_check_node_kinds: None,
        r5_net_solver: mosaic_rust::round5::NET_SOLVER_DEFAULT,
        // Loeser-Bauform und -Budget (PREREG_r5_net_vs_solver.md par.5a): Bestand.
        // Das Budget ueber den Env-Getter, weil der Loeser es bis 2026-09-26 dort
        // las -- so bleibt die Sonde auch mit gesetztem MOSAIC_R5_NODE_BUDGET gleich.
        r5_solver_iterative: mosaic_rust::round5::SOLVER_ITERATIVE_DEFAULT,
        r5_solver_node_budget: mosaic_rust::round5::node_budget(),
        // Eigene Runde-5-Sims (PREREG_r5_net_vs_solver.md par.5b): Bestand = ungesetzt.
        r5_net_sims: None,
        round_net_sims: None,
        node_kind_net_sims: None,
        // Knotenart-Sims im PCR-Billigzweig (PREREG_entity_search_generations.md
        // par.6b Nachtrag): Bestand = aus.
        pcr_cheap_node_kinds: false,
        // Netz-Tiling S0 (PREREG_entity_search_generations.md par.4i): Bestand = aus.
        tiling_value_select: false,
        // Netz-Tiling S1 (PREREG_entity_net_tiling.md par.4i-b): Bestand = aus.
        tiling_policy: false,
        chip_policy_prior: false,
        // Netz-Tiling S2 (PREREG_entity_net_tiling.md par.4i): Bestand = aus.
        tiling_search_sims: 0,
        round5_tiling_enumeration: false,
        tiling_leaf_enumeration: false,
        tiling_leaf_round5: false,
        tiling_leaf_ctx: None,
        // Strafleisten-Gewicht je Seite (PREREG_entity_search_generations.md par.4f
        // Arm H2): Bestand = der Env-Wert, wie frueher im Blattwert gelesen.
        floor_shaping_w: mosaic_rust::net_mcts::floor_shaping_weight(),
        // K6 (PREREG_entity_search_generations.md par.4 K6b): Bestand = aus.
        stack_chance: false,
        // Blattwert-Skala je Runde (Kalibrierungs-Arena par.7c): aus, Bestand.
        leaf_value_round_scale: None,
        // Teilbaum-Wiederverwendung (PREREG_tree_reuse.md par.2): Bestand = aus.
        tree_reuse: false,
        // Runde 5 im Reuse (PREREG_tree_reuse.md par.5.4): Default an, bei
        // `tree_reuse: false` darueber wirkungslos.
        tree_reuse_round5: mosaic_rust::net_mcts::TREE_REUSE_ROUND5_DEFAULT,
        // Anker-Variante, aus demselben Grund wie die Knoepfe darueber.
        heuristic_variant: mosaic_rust::mcts::HeuristicVariant::Hv1,
        // Stilmittel der Schwierigkeitsstufen (PREREG_difficulty_levels.md
        // par.12c Schritt 1b) -- alle AUS, aus demselben Grund wie die Knoepfe
        // darueber: diese Sonde ist ein Byte-Identitaets-Nachweis.
        sims: None,
        root_noise: None,
        action_temp: 0,
        tau_argmax_from_move: 0,
        deviate_prob: 0.0,
        deviate_candidates: 6,
        // Klasse W: Bestand (kein Zufallsknoten).
        dome_dice_side: None,
        dome_dice_last_round: None,
    };
    let actions = drafting_actions(&state1);
    println!(
        "Kandidaten (Reihenfolge aus drafting_actions, n={}):",
        actions.len()
    );
    for (i, a) in actions.iter().enumerate() {
        println!("  [{i}] {}", action_to_dict(a));
    }
    let effective_sims = net_effective_sims(400, actions.len());
    println!("effective_sims={effective_sims} (base=400, n_actions={})", actions.len());

    for trial in 0..2u32 {
        let use_net = if trial == 0 { &net_a } else { &net_b };
        let mut rng_stats = StdRng::seed_from_u64(seed);
        let (stats, completed_q_policy, root_q, completed_q_raw) =
            net_root_child_stats_and_policy(use_net, &state1, effective_sims, 1.5, false, &mut rng_stats, &search_config);
        let mut rng_choice = StdRng::seed_from_u64(seed);
        let chosen = net_search_drafting_action(use_net, &state1, effective_sims, 1.5, false, &mut rng_choice, &search_config);

        println!("-- trial {trial}, Netz-Instanz {} (frischer StdRng::seed_from_u64({seed}) je Aufruf) --", if trial == 0 { "A" } else { "B (unabhaengig geladen)" });
        println!("  root_q={root_q:?}");
        println!("  gewaehlt (net_search_drafting_action): {}", chosen.map(|a| action_to_dict(&a)).unwrap_or(serde_json::Value::Null));
        println!("  root_child_stats (Action, visits, Q):");
        for (a, visits, q) in &stats {
            println!("    {} visits={visits} q={q:.6}", action_to_dict(a));
        }
        println!("  completed_q_policy (Action, softmax-Politik):");
        for (a, p) in &completed_q_policy {
            println!("    {} p={p:.6}", action_to_dict(a));
        }
        println!("  completed_q_raw (Action, roh):");
        for (a, q) in &completed_q_raw {
            println!("    {} q={q:.6}", action_to_dict(a));
        }
    }

    // ── TEST 3: entscheidende Gegenprobe -- Suche NACH dem Patch aus TEST1b ──
    println!("\n=== TEST 3: Suche NACH Patch dome_tiles_placed_this_round={cur_player}->{true_dome_tiles_placed} ===");
    state1.players[cur_player].dome_tiles_placed_this_round = true_dome_tiles_placed;
    let mut rng_stats2 = StdRng::seed_from_u64(seed);
    let (stats2, _cqp2, root_q2, _cqr2) =
        net_root_child_stats_and_policy(&net_a, &state1, effective_sims, 1.5, false, &mut rng_stats2, &search_config);
    let mut rng_choice2 = StdRng::seed_from_u64(seed);
    let chosen2 = net_search_drafting_action(&net_a, &state1, effective_sims, 1.5, false, &mut rng_choice2, &search_config);
    println!("  root_q={root_q2:?}");
    println!("  gewaehlt NACH Patch: {}", chosen2.map(|a| action_to_dict(&a)).unwrap_or(serde_json::Value::Null));
    println!("  root_child_stats NACH Patch (Action, visits, Q):");
    for (a, visits, q) in &stats2 {
        println!("    {} visits={visits} q={q:.6}", action_to_dict(a));
    }
}

/// Rekursiver strukturierter JSON-Diff -- meldet JEDEN abweichenden Pfad
/// (nicht nur den ersten), damit die genaue Feld-Ursache sichtbar wird.
fn diff_json(path: &str, a: &serde_json::Value, b: &serde_json::Value) {
    use serde_json::Value;
    match (a, b) {
        (Value::Object(ma), Value::Object(mb)) => {
            let mut keys: Vec<&String> = ma.keys().chain(mb.keys()).collect();
            keys.sort();
            keys.dedup();
            for k in keys {
                let av = ma.get(k).unwrap_or(&Value::Null);
                let bv = mb.get(k).unwrap_or(&Value::Null);
                if av != bv {
                    diff_json(&format!("{path}.{k}"), av, bv);
                }
            }
        }
        (Value::Array(aa), Value::Array(ba)) => {
            if aa.len() != ba.len() {
                println!("  DIFF {path}: Array-Laenge {} vs {}", aa.len(), ba.len());
                println!("    A={a}");
                println!("    B={b}");
                return;
            }
            for (i, (av, bv)) in aa.iter().zip(ba.iter()).enumerate() {
                if av != bv {
                    diff_json(&format!("{path}[{i}]"), av, bv);
                }
            }
        }
        _ => {
            if a != b {
                println!("  DIFF {path}: A={a} B={b}");
            }
        }
    }
}
