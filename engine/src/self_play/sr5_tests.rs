//! par.4i-c SR5 (`PREREG_entity_net_tiling.md`): Runde-5-Wahl per Aufzaehlung
//! nach hoechstem Endstand, Knopf je Seite.
use super::*;
use crate::dome::{build_dome_tile_pool, BonusChip};
use crate::state::{setup_new_game, Phase};
use crate::tile::TileColor::*;

fn round_state(round: u32) -> GameState {
    let mut rng = StdRng::seed_from_u64(7);
    let mut s = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
    for p in s.players.iter_mut() {
        p.start_tile_pending = false;
    }
    s.phase = Phase::Tiling;
    s.round_number = round;
    s.current_player = 0;
    let tile = build_dome_tile_pool()[2].clone();
    s.players[0].dome_grid.place_dome_tile(tile, 1, 0).unwrap();
    s.players[0].pattern_lines[2].add_tiles(&[Rot, Rot]);
    s.players[0].pattern_lines[3].add_tiles(&[Blau, Blau, Blau]);
    s.players[0].bonus_chips = vec![
        BonusChip { chip_id: 0, colors: vec![Blau, Rot] },
        BonusChip { chip_id: 1, colors: vec![Blau, Rot] },
        BonusChip { chip_id: 2, colors: vec![Blau] },
        BonusChip { chip_id: 3, colors: vec![Rot] },
    ];
    s
}

fn step_action_json(pi: usize, step: &TilingStep) -> Value {
    match step {
        TilingStep::Place(ta) => tiling_place_env(pi, ta),
        TilingStep::Chips { row, .. } => json!({ "type": "use_chips", "player": pi, "pattern_row": row }),
        TilingStep::End => json!({ "type": "end_tiling" }),
    }
}

fn record(state: &GameState, on: bool) -> Map<String, Value> {
    let mut game = Game { state: state.clone() };
    let mut rng = StdRng::seed_from_u64(1);
    tiling_step_with_variant(
        &mut game, None, &mut rng, &crate::envelope::EnvelopeTilingParams::OFF,
        crate::mcts::HeuristicVariant::Hv1, crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT,
        false, false, 0, 0, on,
    )
}

/// Knopf an, Runde 5: gespielt wird der erste Schritt des Abschlusses mit dem
/// hoechsten Endstand, der Record traegt `chooser == "sr5"` und die Zaehler.
#[test]
fn sr5_plays_first_step_of_highest_final_score_completion() {
    let s = round_state(5);
    let e = crate::tiling_enumeration::enumerate_tiling_completions(&s, 0);
    let (best, _) = crate::tiling_enumeration::select_completion_by_final_score(&e.completions, 0).unwrap();
    let want = e.completions[best].first_step.clone();
    let (step, d) = resolve_tiling_step_round5_enumeration(
        &s, 0, None, &crate::envelope::EnvelopeTilingParams::OFF,
        crate::mcts::HeuristicVariant::Hv1, crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT,
    );
    assert_eq!(step, want);
    assert_eq!(d.completions as usize, e.completions.len());
    assert!(!d.budget_exhausted && !d.cap_hit);
    let rec = record(&s, true);
    assert_eq!(rec["policy"][0]["action"], step_action_json(0, &want));
    let tc = &rec["tiling_choice"];
    assert_eq!(tc["chooser"], json!("sr5"));
    assert_eq!(tc["sr5_completions"], json!(e.completions.len()));
    assert_eq!(tc["sr5_budget_exhausted"], json!(false));
    assert_eq!(tc["sr5_cap_hit"], json!(false));
    assert_eq!(tc["sr5_deviates"], json!(d.deviates));
}

/// Knopf aus = Bestand, bitgleich: gleicher Schritt wie
/// `resolve_tiling_step_with_variant`, Waehler `"solver"`, kein `sr5_*`-Feld.
#[test]
fn sr5_off_is_stock_behaviour() {
    let s = round_state(5);
    let stock = resolve_tiling_step_with_variant(
        &s, 0, None, &crate::envelope::EnvelopeTilingParams::OFF,
        crate::mcts::HeuristicVariant::Hv1, crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT,
    );
    let rec = record(&s, false);
    assert_eq!(rec["policy"][0]["action"], step_action_json(0, &stock));
    assert_eq!(rec["tiling_choice"]["chooser"], json!("solver"));
    assert!(rec["tiling_choice"].get("sr5_completions").is_none());
}

/// Der Knopf wirkt nur in Runde 5: in Runde 4 bleibt der Bestand.
#[test]
fn sr5_does_not_act_before_round_5() {
    let s = round_state(4);
    let rec = record(&s, true);
    assert_eq!(rec["tiling_choice"]["chooser"], json!("solver"));
}

/// Logzeile `[tiling_r5]`: Format fest, damit der Leser der Sonde nicht driftet.
#[test]
fn tiling_r5_line_format() {
    let mut stats = [Round5EnumerationStats::default(); 2];
    stats[1] = Round5EnumerationStats {
        decisions: 3, completions_sum: 41, budget_exhausted: 1, cap_hit: 2, deviates: 1, escalated: 2, escalations_sum: 3,
    };
    assert_eq!(
        format_tiling_r5_line([false, true], &stats),
        "[tiling_r5] p0 r5=0 0,0,0,0,0,0,0 | p1 r5=1 3,41,1,2,1,2,3"
    );
}

/// Adaptives Budget: reicht das Grundbudget, keine Stufe und dieselbe Menge wie
/// die Bestandsaufzaehlung.
#[test]
fn sr5_adaptive_no_escalation_when_base_suffices() {
    let s = round_state(5);
    let plain = crate::tiling_enumeration::enumerate_tiling_completions(&s, 0);
    assert!(!plain.budget_exhausted && !plain.cap_hit);
    let (e, stages) = enumerate_round5_adaptive(&s, 0);
    assert_eq!(stages, 0);
    assert_eq!(e.completions.len(), plain.completions.len());
}

/// Adaptives Budget: ein zu kleines Grundbudget (Deckel 1) reisst und wird
/// stufenweise erhoeht, bis die Menge vollstaendig ist; das Ergebnis gleicht
/// der vollstaendigen Aufzaehlung (gleiche Zahl, gleicher Bester).
#[test]
fn sr5_adaptive_escalates_until_complete() {
    let s = round_state(5);
    let full = crate::tiling_enumeration::enumerate_tiling_completions(&s, 0);
    assert!(full.completions.len() > 1, "Testzustand braucht mehrere Abschluesse");
    let (e, stages) = enumerate_completions_escalating(&s, 0, 20_000, 1, 10, 3);
    assert!(stages >= 1);
    assert!(!e.budget_exhausted && !e.cap_hit);
    assert_eq!(e.completions.len(), full.completions.len());
    let best = |c: &[crate::tiling_solver::TilingOutcome]| {
        crate::tiling_enumeration::select_completion_by_final_score(c, 0).map(|(i, v)| (c[i].first_step.clone(), v))
    };
    assert_eq!(best(&e.completions), best(&full.completions));
}

/// Notnagel gestrichen (par.4i-h-4): mit Platzierung ist der erste
/// regelgerechte Schritt die erste Platzierung, ohne `End`.
#[test]
fn s0_first_legal_step_without_solver() {
    let s = super::s2_tiling_tests::tiling_state_with_choices();
    let places = crate::round_end::generate_tiling_actions(&s, 0);
    assert_eq!(first_legal_tiling_step(&s, 0), TilingStep::Place(places[0].clone()));
    let mut t = s.clone();
    for (i, line) in t.players[0].pattern_lines.iter_mut().enumerate() {
        *line = crate::board::PatternLine::new(i);
    }
    if crate::round_end::generate_tiling_actions(&t, 0).is_empty() {
        assert_eq!(first_legal_tiling_step(&t, 0), TilingStep::End);
    }
}

/// Leere Menge: die erhoehte Stufe findet Abschluesse und waehlt per Wert,
/// ohne Loeser; die Marke steht, `completions` zaehlt die erhoehte Menge.
#[test]
fn s0_empty_set_escalates_and_picks_by_value() {
    let s = super::s2_tiling_tests::tiling_state_with_choices();
    let eval = |st: &GameState| f64::from(st.players[0].score);
    let mut diag = ValueSelectDecision::default();
    let step = s0_empty_set_step(&s, 0, &eval, &mut diag);
    assert!(diag.empty_set_escalated && !diag.empty_set_first_legal);
    assert!(diag.completions > 0);
    let full = crate::tiling_enumeration::enumerate_tiling_completions(&s, 0);
    let (best, _) = crate::tiling_enumeration::select_completion_by_value(&full.completions, &eval).unwrap();
    assert_eq!(step, full.completions[best].first_step);
}

/// Adaptives Budget: der Notdeckel greift, die Marken bleiben gesetzt.
#[test]
fn sr5_adaptive_stops_at_max_escalations() {
    let s = round_state(5);
    let (e, stages) = enumerate_completions_escalating(&s, 0, 20_000, 1, 1, 2);
    assert_eq!(stages, 2);
    assert!(e.cap_hit);
}
