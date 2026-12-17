use super::*;

/// Das S0-Tor fuer GUI und Referee entscheidet wie das der Arena (`game_loop.rs`):
/// Netzseite, Feld gesetzt, Runde 1-4. Ohne Feld, ohne Netz oder in Runde 5 gilt es nie.
/// Das Netz ist hier nur Mechanik-Traeger (das Tor liest es nicht).
#[test]
fn s0_gate_needs_net_field_and_round_1_to_4() {
    let net = Net::load_auto(crate::net::test_champion_model_path().to_str().unwrap())
        .expect("Champion-Netz fehlt (models/champion.txt)");
    let mut rng = StdRng::seed_from_u64(11);
    let mut state = crate::state::setup_new_game(["A".into(), "B".into()], 0, &mut rng);
    let off = crate::net_mcts::SearchConfig::from_env();
    assert!(!off.tiling_value_select, "Bestand: S0 hat keinen Env-Knopf und ist aus");
    let mut on = off;
    on.tiling_value_select = true;
    for round in 1..=4 {
        state.round_number = round;
        assert!(s0_applies(&on, Some(&net), &state), "Runde {round}: an");
        assert!(!s0_applies(&off, Some(&net), &state), "Runde {round}: ohne Feld aus");
        assert!(!s0_applies(&on, None, &state), "Runde {round}: ohne Netz aus");
    }
    state.round_number = 5;
    assert!(!s0_applies(&on, Some(&net), &state), "Runde 5 bleibt Bestand");
}

/// Mit Feld waehlt der Referee-/GUI-Pfad denselben Schritt wie die Arena-Funktion
/// `resolve_tiling_step_value_select`; ohne Feld ist `s0_applies` falsch, und der
/// Aufrufer bleibt auf dem Bestandspfad (2D bitgleich).
#[test]
fn s0_step_equals_arena_value_select_step() {
    let net = Net::load_auto(crate::net::test_champion_model_path().to_str().unwrap())
        .expect("Champion-Netz fehlt (models/champion.txt)");
    let state = super::s2_tiling_tests::tiling_state_with_choices();
    let pi = state.current_player;
    let mut cfg = crate::net_mcts::SearchConfig::from_env();
    cfg.tiling_value_select = true;
    assert!(s0_applies(&cfg, Some(&net), &state), "Stellung liegt in Runde 2");
    let env = crate::envelope::EnvelopeTilingParams::OFF;
    let via_config = resolve_tiling_step_s0(&state, pi, &net, &cfg, &env);
    let (via_arena, d) = resolve_tiling_step_value_select(
        &state, pi, &net, &env, cfg.heuristic_variant, cfg.net_tiling_tiebreak, true,
    );
    assert!(d.completions >= 1, "die Aufzaehlung hat Abschluesse");
    assert_eq!(via_config, via_arena, "compare_stock aendert den Schritt nie");
}
