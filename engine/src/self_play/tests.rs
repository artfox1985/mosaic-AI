use super::*;

/// Zaehlt alle Vorkommen von `color` im GESAMTEN Spielzustand: Beutel,
/// Turm, alle Fabriken (Sun+Mond), Spielerreihen, Strafleiste, verlegte
/// Kuppel-Spaces. Grundlage fuer den Bilanz-Sanity-Check unten (Basis fuer
/// das geplante Beutel-Farbanteil-Feature, siehe stage2_investigation.md).
/// `pub(crate)` (2026-08-03, Task
/// `round_transition_resample::autoplay_to_round5_and_resample`-Tests):
/// wiederverwendet statt dupliziert, Memory
/// `feedback_check_existing_tools_first`.
pub(crate) fn count_color(state: &GameState, color: crate::tile::TileColor) -> usize {
    let mut n = 0;
    n += state.bag.tiles.iter().filter(|&&c| c == color).count();
    n += state.tower.tiles.iter().filter(|&&c| c == color).count();
    for f in &state.factories {
        n += f.sun_tiles.iter().filter(|&&c| c == color).count();
        for stack in &f.moon_stacks {
            n += stack.iter().filter(|&&c| c == color).count();
        }
    }
    n += state.large_factory.sun_tiles.iter().filter(|&&c| c == color).count();
    n += state.large_factory.moon_pool.iter().filter(|&&c| c == color).count();
    for p in &state.players {
        for pl in &p.pattern_lines {
            // Phantom-Fliesen (per Bonuschip virtuell ergaenzt, siehe
            // PatternLine::phantom_count) sind nie real gezogen worden --
            // ausklammern, sonst waere die Zahl kurzzeitig aufgeblaeht,
            // solange die Reihe noch nicht getilt ist.
            let raw = pl.tiles.iter().filter(|&&c| c == color).count();
            let phantom_here = if pl.color == Some(color) { pl.phantom_count.min(raw) } else { 0 };
            n += raw - phantom_here;
        }
        n += p.broken_tiles.iter().filter(|&&c| c == color).count();
        for row in &p.dome_grid.dome_slots {
            for slot in row.iter().flatten() {
                for sp in &slot.spaces {
                    if sp.placed_color == Some(color) {
                        n += 1;
                    }
                }
            }
        }
    }
    n
}

/// Sanity-Check (Nutzer-Anstoss, siehe stage2_investigation.md): Beutel +
/// Turm + alles sichtbar auf dem Spielfeld muss je Farbe IMMER EXAKT der
/// festen Gesamtzahl (`TILES_PER_COLOR`=13) entsprechen -- die
/// Gesamtanzahl je Farbe im Spiel aendert sich nie (Nutzer-Bestaetigung).
/// Frueher nur `>=` geprueft: Bonus-Chip-Komplettierung
/// (`apply_bonus_chips_with`, round_end.rs) schiebt "Phantom"-Fliesen
/// direkt in `pattern_lines[row].tiles`, OHNE sie aus Beutel/Turm zu
/// ziehen -- das ist beabsichtigtes Spieldesign (Chips geben rein
/// virtuelle Fliesen). Frueher wanderten diese Phantome beim Tiling/bei
/// unplatzierbaren Reihen faelschlich als "echte" Fliesen in Turm/
/// Strafleiste (`PatternLine::phantom_count` in `execute_tiling_action`
/// bzw. `process_unplaceable_rows` beruecksichtigt das jetzt). WICHTIG
/// fuer das Beutel-Farbanteil-Feature: der Mechanismus fasst NUR
/// `pattern_lines` an, NIE `bag`/`tower` direkt -- direktes Auslesen von
/// `state.bag.tiles` bleibt exakt korrekt als "was noch wirklich zu
/// ziehen ist".
#[test]
fn tile_color_accounting_invariant_holds_throughout_random_games() {
    use crate::tile::TILES_PER_COLOR;
    let mut rng = StdRng::seed_from_u64(777);
    for gi in 0..25u64 {
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let mut game = Game::start([format!("A{gi}"), format!("B{gi}")], (gi % 2) as usize, ids, &mut rng);
        let mut guard = 0u32;
        loop {
            guard += 1;
            if guard > 3000 {
                break;
            }
            match game.state.phase {
                Phase::StartPlacement | Phase::Drafting => {
                    if game.state.players.iter().any(|p| p.start_tile_pending) {
                        if start_placement_step(&mut game, &mut rng, None).is_none() {
                            break;
                        }
                    } else if game.state.phase == Phase::Drafting {
                        let actions = drafting_actions(&game.state);
                        if actions.is_empty() {
                            break;
                        }
                        let a = actions.choose(&mut rng).cloned().unwrap_or(Action::Pass);
                        // `a` stammt aus `drafting_actions`, ein `Err` waere ein
                        // Engine-Bug -- der Test soll dann fehlschlagen, nicht
                        // still weiterlaufen (verfaelscht sonst die geprueften
                        // Invarianten).
                        game.apply_drafting(&a).expect("apply_drafting sollte hier erfolgreich sein");
                    } else {
                        break;
                    }
                }
                // Task #20 bewusst NICHT verdrahtet (reiner Heuristik-
                // Rollout, kein Netz in diesem Kontext geladen).
                Phase::Tiling => {
                    tiling_step(&mut game, None, &mut rng);
                }
                _ => break,
            }
            for &color in &crate::tile::TileColor::NORMAL {
                let n = count_color(&game.state, color);
                if n != TILES_PER_COLOR {
                    let bag = game.state.bag.tiles.iter().filter(|&&c| c == color).count();
                    let tower = game.state.tower.tiles.iter().filter(|&&c| c == color).count();
                    let fac_sun: usize = game.state.factories.iter().map(|f| f.sun_tiles.iter().filter(|&&c| c == color).count()).sum();
                    let fac_moon: usize = game.state.factories.iter().map(|f| f.moon_stacks.iter().flatten().filter(|&&c| c == color).count()).sum();
                    let lf_sun = game.state.large_factory.sun_tiles.iter().filter(|&&c| c == color).count();
                    let lf_moon = game.state.large_factory.moon_pool.iter().filter(|&&c| c == color).count();
                    for (pi, p) in game.state.players.iter().enumerate() {
                        let pl: usize = p.pattern_lines.iter().map(|l| l.tiles.iter().filter(|&&c| c == color).count()).sum();
                        let broken = p.broken_tiles.iter().filter(|&&c| c == color).count();
                        let dome: usize = p.dome_grid.dome_slots.iter().flatten().flatten()
                            .map(|t| t.spaces.iter().filter(|sp| sp.placed_color == Some(color)).count()).sum();
                        let phantoms: Vec<(usize, usize, usize)> = p.pattern_lines.iter()
                            .filter(|l| l.phantom_count > 0)
                            .map(|l| (l.row_index, l.phantom_count, l.tiles.len()))
                            .collect();
                        eprintln!("  Spieler {pi}: pattern_lines={pl} broken={broken} dome={dome} phantom(row,cnt,tiles_len)={phantoms:?}");
                    }
                    eprintln!(
                        "  bag={bag} tower={tower} fac_sun={fac_sun} fac_moon={fac_moon} lf_sun={lf_sun} lf_moon={lf_moon}"
                    );
                }
                assert!(
                    n == TILES_PER_COLOR,
                    "Spiel {gi}, Schritt {guard}, Phase {:?}: Farbe {color:?} zaehlt {n}, erwartet genau {TILES_PER_COLOR}",
                    game.state.phase,
                );
            }
        }
    }
}

/// Diagnose (Nutzer-Anstoss): koennen zwei Rollout-Wiederholungen ab
/// DEMSELBEN geklonten Zustand ueberhaupt unterschiedliche Beutel-/
/// Kuppelstapel-Ziehungen erleben, wenn sie nur mit unabhaengigem RNG
/// weiterspielen? `draw_with_refill` mischt den Beutel NUR neu, wenn er
/// nicht genug Fliesen fuer die Anfrage hat (state.rs) -- der
/// Kuppelstapel wird NUR EINMAL beim Spielstart gemischt (setup_new_game),
/// nie wieder. Reicht der Vorrat innerhalb des Rollout-Horizonts, wuerden
/// ALLE Wiederholungen dieselbe schon feststehende Reihenfolge
/// durchspielen -- keine echte Zufallsmittelung (Weg-1-Determinisierung
/// waere dann ein No-Op fuer diese beiden Zufallsquellen).
#[test]
fn rollout_repetitions_actually_diverge_in_bag_and_dome_order() {
    let mut base_rng = StdRng::seed_from_u64(555);
    let ids = sample_valid_scoring_ids(3, &mut base_rng);
    let names = ["A".to_string(), "B".to_string()];
    let mut base = Game::start(names, 0, ids, &mut base_rng);
    // Bis zum Start von Runde 1 (Startkacheln legen), damit wir eine
    // echte fruehe Runde-1-Drafting-Entscheidung als Ausgangspunkt haben.
    while base.state.players.iter().any(|p| p.start_tile_pending) {
        if start_placement_step(&mut base, &mut base_rng, None).is_none() {
            break;
        }
    }
    let snapshot = base.state.clone();

    let mut results: Vec<(Vec<crate::tile::TileColor>, Vec<usize>)> = Vec::new();
    for rep_seed in [1001u64, 2002, 3003] {
        let mut rng = StdRng::seed_from_u64(rep_seed);
        let mut g = Game { state: snapshot.clone() };
        // Derselbe Fix wie in mean_rollout_diff: unbekanntes neu auswuerfeln.
        g.state.bag.tiles.shuffle(&mut rng);
        crate::state::determinize_dome_pool(&mut g.state, None, &mut rng);
        let mut guard = 0u32;
        // Bis mindestens EINE Runde weiter (next_round() also mind. 1x
        // durchlaufen) -- entspricht ungefaehr horizon_rounds=2.
        let start_round = g.state.round_number;
        loop {
            guard += 1;
            if guard > 5000 || g.state.round_number > start_round + 1 {
                break;
            }
            match g.state.phase {
                Phase::StartPlacement | Phase::Drafting => {
                    if g.state.players.iter().any(|p| p.start_tile_pending) {
                        if start_placement_step(&mut g, &mut rng, None).is_none() {
                            break;
                        }
                    } else if g.state.phase == Phase::Drafting {
                        let actions = drafting_actions(&g.state);
                        if actions.is_empty() {
                            break;
                        }
                        let a = actions.choose(&mut rng).cloned().unwrap_or(Action::Pass);
                        // Siehe Kommentar oben (gleiches Muster):
                        // `a` stammt aus `drafting_actions`.
                        g.apply_drafting(&a).expect("apply_drafting sollte hier erfolgreich sein");
                    } else {
                        break;
                    }
                }
                // Task #20 bewusst NICHT verdrahtet (reiner Heuristik-
                // Rollout, kein Netz in diesem Kontext geladen).
                Phase::Tiling => {
                    tiling_step(&mut g, None, &mut rng);
                }
                _ => break,
            }
        }
        let dome_ids: Vec<usize> = g.state.dome_tile_pool.iter().map(|t| t.tile_id).collect();
        results.push((g.state.bag.tiles.clone(), dome_ids));
    }

    let all_bag_identical = results.windows(2).all(|w| w[0].0 == w[1].0);
    let all_dome_identical = results.windows(2).all(|w| w[0].1 == w[1].1);
    for (i, (bag, dome)) in results.iter().enumerate() {
        eprintln!("  Rep {i}: bag_len={} dome_pool_ids={:?}", bag.len(), dome);
    }
    // Mit dem Determinisierungs-Fix (shuffle vor Rollout-Fortsetzung)
    // MUESSEN unabhaengige Wiederholungen unterschiedliche Beutel-/
    // Kuppelstapel-Reihenfolgen sehen -- sonst ist Weg 1 (Mittelung ueber
    // ausgewuerfelte Welten) fuer diese beiden Zufallsquellen ein No-Op.
    assert!(!all_bag_identical, "Beutel-Reihenfolge identisch ueber alle Wiederholungen -- Determinisierung wirkungslos");
    assert!(!all_dome_identical, "Kuppelstapel-Reihenfolge identisch ueber alle Wiederholungen -- Determinisierung wirkungslos");
}

/// `resolve_and_apply_stack_draw` muss immer zu einer gueltig platzierten
/// Kachel fuehren: mindestens 1 Pflichtzug, `pending_stack_draw` danach
/// wieder leer, Zug beendet (Token verbraucht, Spieler gewechselt).
#[test]
fn resolve_and_apply_stack_draw_produces_valid_placement() {
    let mut rng = StdRng::seed_from_u64(42);
    let ids = sample_valid_scoring_ids(3, &mut rng);
    let mut state = crate::state::setup_new_game(["A".into(), "B".into()], 0, &mut rng);
    state.scoring_tile_ids = ids;
    for p in state.players.iter_mut() {
        p.start_tile_pending = false;
    }
    assert!(state.dome_tile_pool.len() > 1, "Test braucht einen Pool mit mehreren Kacheln");
    let mut game = Game { state };

    let final_action = resolve_and_apply_stack_draw(&mut game)
        .expect("resolve_and_apply_stack_draw sollte hier erfolgreich sein");
    match final_action {
        Action::ChooseDrawStackSlot(m) => {
            assert!(
                game.state.players[0].dome_grid.dome_slots[m.slot_row][m.slot_col].is_some(),
                "gewaehlte Kachel muss im Raster liegen"
            );
        }
        other => panic!("erwartet Action::ChooseDrawStackSlot, bekommen {other:?}"),
    }
    assert!(game.state.pending_stack_draw.is_empty(), "Zieh-Vorgang muss abgeschlossen sein");
    assert_eq!(game.state.players[0].player_tokens_used, 1, "genau 1 Token verbraucht");
    assert_eq!(game.state.current_player, 1, "Zug muss beendet sein (Spielerwechsel)");
}

/// Spielbereiter Zustand mit gefuelltem Kuppelstapel -- gemeinsame Fixture
/// der drei Stapelzug-Tests darunter (dieselbe Bauform wie
/// `resolve_and_apply_stack_draw_produces_valid_placement`).
fn stack_draw_ready_game(seed: u64) -> Game {
    let mut rng = StdRng::seed_from_u64(seed);
    let ids = sample_valid_scoring_ids(3, &mut rng);
    let mut state = crate::state::setup_new_game(["A".into(), "B".into()], 0, &mut rng);
    state.scoring_tile_ids = ids;
    for p in state.players.iter_mut() {
        p.start_tile_pending = false;
    }
    assert!(state.dome_tile_pool.len() > 3, "Test braucht mehrere Kacheln im Stapel");
    Game { state }
}

/// Test (a) aus dem Bauauftrag (`PREREG_dome_return_order.md` par.12.9):
/// OHNE Tor bleibt der Stapelzug beim Aufloeser -- EIN
/// `apply_chosen_action`-Aufruf beendet den ganzen Zug (Platte liegt,
/// `pending_stack_draw` leer, Spielerwechsel), und die zurueckgegebene
/// Aktion ist die Stufe-1-Wahl. Das ist Zeile fuer Zeile das Verhalten, das
/// `resolve_and_apply_stack_draw_produces_valid_placement` darueber fuer den
/// Bestand festschreibt; der Knoten-Bau darf es nicht verschieben.
#[test]
fn stack_move_stays_with_the_resolver_without_the_gate() {
    let mut game = stack_draw_ready_game(42);
    assert!(!game.state.extended_action_nodes[0], "Fixture-Annahme: Tor aus");

    let resolved = apply_chosen_action(&mut game, Action::DrawStackPeek)
        .expect("Aufloeser muss den Stapelzug hier abschliessen");
    match resolved {
        Action::ChooseDrawStackSlot(m) => assert!(
            game.state.players[0].dome_grid.dome_slots[m.slot_row][m.slot_col].is_some(),
            "gewaehlte Kachel muss im Raster liegen"
        ),
        other => panic!("erwartet Action::ChooseDrawStackSlot, bekommen {other:?}"),
    }
    assert!(game.state.pending_stack_draw.is_empty(), "Zug muss abgeschlossen sein");
    assert!(game.state.pending_return_order.is_none(), "ohne Tor kein Rueckgabeknoten");
    assert_eq!(game.state.current_player, 1, "Spielerwechsel gehoert zum Zugende");
}

/// Test (b): MIT Tor entscheidet die SCHLEIFE. `apply_chosen_action_with`
/// wendet nur den Peek an; Slot, Rueckgabe und Rotation sind danach eigene
/// Entscheide, die die Schleife als eigene Halbzuege sieht -- und weil sie
/// je Schleifendurchlauf genau EINEN Record mit `policy` und
/// `valid_actions` schreibt (self_play.rs, `recording`-Zweig von
/// `unified_game_loop`), traegt jeder Teilzug sein eigenes Policy-Ziel.
/// Der Spielerwechsel faellt erst am Ende.
#[test]
fn stack_move_is_decided_by_the_loop_with_the_gate() {
    let mut game = stack_draw_ready_game(42);
    game.state.extended_action_nodes = [true, true];

    // Drei Peeks: der Rueckgabeknoten braucht mindestens zwei Restplatten,
    // also mindestens drei gezogene.
    for i in 0..3 {
        let resolved = apply_chosen_action(&mut game, Action::DrawStackPeek)
            .expect("Peek muss legal sein");
        assert_eq!(resolved, Action::DrawStackPeek, "die Schleife bekommt nur den Peek zurueck");
        assert_eq!(game.state.pending_stack_draw.len(), i + 1, "je Peek genau eine Platte");
        assert_eq!(game.state.current_player, 0, "der Stapelzug wechselt den Spieler nicht");
    }

    // Stufe 1: der Slot ist ein eigener Entscheid der Schleife.
    let actions = crate::game::drafting_actions(&game.state);
    let slot = actions
        .iter()
        .find(|a| matches!(a, Action::ChooseDrawStackSlot(_)))
        .cloned()
        .expect("Slot-Wahl muss unter den legalen Aktionen stehen");
    apply_chosen_action(&mut game, slot).expect("Slot-Wahl muss legal sein");
    let pending = game
        .state
        .pending_return_order
        .clone()
        .expect("bei zwei Restplatten oeffnet der Rueckgabeknoten");
    assert_eq!(pending.rest_in_draw_order.len(), 2, "zwei Restplatten");
    assert_eq!(game.state.current_player, 0, "kein Wechsel vor der Rotation");

    // Stufe 2: der Rueckgabeknoten -- NUR seine Kandidaten sind legal.
    let actions = crate::game::drafting_actions(&game.state);
    assert!(
        actions.iter().all(|a| matches!(a, Action::ChooseReturnFirst(_))),
        "am offenen Knoten ist nichts anderes erlaubt: {actions:?}"
    );
    assert_eq!(actions.len(), 2, "zwei Kandidaten (Deckel greift erst ab vier Restplatten)");
    apply_chosen_action(&mut game, Action::ChooseReturnFirst(1))
        .expect("zweite Position muss waehlbar sein");
    assert!(game.state.pending_return_order.is_none(), "Knoten geschlossen");
    assert_eq!(game.state.current_player, 0, "auch danach kein Wechsel");
    match game.state.pending_dome_choice.clone().expect("Rotation steht aus") {
        crate::moves::PendingDomeChoice::FromDrawStack { return_order, .. } => assert_eq!(
            return_order[0], pending.rest_in_draw_order[1],
            "die gewaehlte Platte kommt zuerst wieder"
        ),
        other => panic!("erwartet FromDrawStack, bekommen {other:?}"),
    }

    // Stufe 3: die Rotation beendet den Zug.
    let actions = crate::game::drafting_actions(&game.state);
    let rot = actions
        .iter()
        .find(|a| matches!(a, Action::ChooseDomeRotation(_)))
        .cloned()
        .expect("Rotation muss legal sein");
    apply_chosen_action(&mut game, rot).expect("Rotation muss legal sein");
    assert!(game.state.pending_stack_draw.is_empty(), "Zug abgeschlossen");
    assert_eq!(game.state.current_player, 1, "erst jetzt wechselt der Spieler");
}

/// Test (d): der Arena-Loop uebergibt dieselbe Funktion mit Netz und
/// `return_order_mode` der Seite (self_play.rs, `apply_via_chosen_action`).
/// Bei aktivem Tor darf keiner dieser Nebenwege den Aufloeser
/// zurueckholen -- sonst spielte die Arena den Stapelzug anders als das
/// Self-Play. Zweite Zusicherung: die Erzeugungs-Streuung greift nicht mehr
/// (sie sitzt im Aufloeser), die Muenze bleibt also unberuehrt.
#[test]
fn loop_ownership_ignores_return_order_mode_and_the_randomizer() {
    let mut game = stack_draw_ready_game(7);
    game.state.extended_action_nodes = [true, true];
    let randomized = std::cell::Cell::new(false);
    let random = ReturnOrderRandom {
        p: 1.0,
        seed: 12345,
        round_number: game.state.round_number,
        randomized: &randomized,
    };

    let resolved =
        apply_chosen_action_with(&mut game, Action::DrawStackPeek, None, 1, Some(random))
            .expect("Peek muss legal sein");
    assert_eq!(resolved, Action::DrawStackPeek, "Modus 1 holt den Aufloeser nicht zurueck");
    assert_eq!(game.state.pending_stack_draw.len(), 1, "genau ein Peek angewandt");
    assert_eq!(game.state.current_player, 0, "Zug laeuft weiter");
    assert!(!randomized.get(), "die Rueckgabe-Streuung sitzt im Aufloeser und greift nicht mehr");
}

/// Wenn eine Kachel um ein Vielfaches wertvoller ist als alle anderen im
/// Pool (hier kuenstlich uebertrieben: 4 Wild-Spaces + Bonus, real
/// erreichen Katalog-Kacheln das nie -- reine Mechanismus-Pruefung), muss
/// die sequenzielle Aufloesung sie zuverlaessig finden (deterministisch,
/// kein Zufall mehr -- der Erwartungswert-Vergleich nutzt die exakte
/// Rest-Pool-Zusammensetzung, kein Resampling noetig).
#[test]
fn resolve_and_apply_stack_draw_finds_high_value_tile_when_worthwhile() {
    use crate::dome::{DomeSpace, DomeTile};
    let junk = || DomeTile::new(
        0,
        vec![
            DomeSpace::normal(TileColor::Rot),
            DomeSpace::normal(TileColor::Blau),
            DomeSpace::normal(TileColor::Gelb),
            DomeSpace::normal(TileColor::Schwarz),
        ],
        0,
    );
    let jackpot = DomeTile::new(
        1,
        vec![DomeSpace::wild(), DomeSpace::wild(), DomeSpace::wild(), DomeSpace::wild()],
        3,
    );

    let mut rng = StdRng::seed_from_u64(9000);
    let ids = sample_valid_scoring_ids(3, &mut rng);
    let mut state = crate::state::setup_new_game(["A".into(), "B".into()], 0, &mut rng);
    state.scoring_tile_ids = ids;
    for p in state.players.iter_mut() {
        p.start_tile_pending = false;
    }
    // Jackpot ganz unten im Stapel -- nur per Weiterziehen erreichbar.
    state.dome_tile_pool = vec![junk(), junk(), junk(), jackpot.clone()];
    let mut game = Game { state };

    let final_action = resolve_and_apply_stack_draw(&mut game)
        .expect("resolve_and_apply_stack_draw sollte hier erfolgreich sein");
    match final_action {
        Action::ChooseDrawStackSlot(m) => assert_eq!(
            m.chosen_id, jackpot.tile_id,
            "haette die wertvolle Kachel waehlen sollen, es lohnt sich klar weiterzuziehen"
        ),
        other => panic!("erwartet Action::ChooseDrawStackSlot, bekommen {other:?}"),
    }
}

/// Startpositions-Seeding (PREREG_start_position_seeding.md par.3):
/// die vereinheitlichte Schleife muss ab einem deserialisierten
/// MITTELSPIEL-Zustand starten, die Partie zu Ende spielen und dabei
/// deterministisch bleiben. Netzfrei (Heuristik-Agenten) -- die
/// Netz-Verdrahtung darueber ist reines Parameter-Durchreichen; der
/// End-zu-End-Beweis mit Netz ist der registrierte Smoke vor der
/// ersten Generierung.
#[test]
fn unified_loop_starts_from_seeded_state_and_terminates() {
    let mut rng = StdRng::seed_from_u64(321);
    let ids = sample_valid_scoring_ids(3, &mut rng);
    let recs = play_one_game(
        40, SELF_PLAY_C, ids, ["P0".into(), "P1".into()], 0, "seedsrc_g1",
        &mut rng, None, false, None, crate::mcts::HeuristicVariant::Hv1, 321,
    );
    let mid = recs
        .iter()
        .skip(recs.len() / 2)
        .find(|r| r["state"]["phase"] == "drafting")
        .expect("kein Drafting-Zustand in der zweiten Haelfte der Quellpartie");
    let start_round = {
        let mut probe_rng = StdRng::seed_from_u64(654);
        crate::serialize::json_to_state(&mid["state"], &mut probe_rng)
            .expect("json_to_state")
            .round_number
    };
    assert!(start_round >= 2, "Mittelspiel-Zustand erwartet, Runde war {start_round}");

    let run = |seed: u64| -> String {
        let mut r = StdRng::seed_from_u64(seed);
        let mut st_rng = StdRng::seed_from_u64(654);
        let mut state = crate::serialize::json_to_state(&mid["state"], &mut st_rng).unwrap();
        seed_state_fixup(&mut state);
        let agent = HeuristicSelfPlayAgent { base_sims: 40, c: SELF_PLAY_C, variant: crate::mcts::HeuristicVariant::Hv1 };
        let player = PlayerLoopConfig {
            agent: &agent,
            tiling_net: None,
            envelope_tiling_w: 0.0,
            envelope_profile: crate::envelope::ENVELOPE_PROFILE_DEFAULT,
    envelope_tiling_value_w: 0.0,
            apply_via_chosen_action: false,
            column_build_trace: false,
            return_order_mode: 0,
            start_search: None,
            heuristic_variant: crate::mcts::HeuristicVariant::Hv1,
            net_tiling_tiebreak: crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT,
            tiling_value_select: false,
            tiling_policy: false,
            tiling_search_sims: 0,
            round5_tiling_enumeration: false,
        };
        let cfg = GameLoopConfig {
            hang_alarm_secs: 600,
            max_steps: MAX_GAME_STEPS,
            seed_from_steps: false,
            game_seed: seed,
            move_heartbeat: None,
            labels: None,
            mode: LoopMode::Records { game_id: "seeded_g1" },
            players: [player, player],
            preference_hits: None,
            start_state: Some(state),
            deviate_net: None,
            excursion_branch: None,
            is_excursion: false,
            excursion_deviated: None,
            dome_dice: None,
            tiebreak_side: None,
            teacher: None,
        };
        match unified_game_loop(vec![], ["A".into(), "B".into()], 0, &mut r, cfg) {
            LoopOutput::Records(out) => serde_json::to_string(&out).unwrap(),
            LoopOutput::Summary(_) => unreachable!("Records-Modus konfiguriert"),
        }
    };
    let a = run(777);
    let b = run(777);
    assert_eq!(a, b, "Seeded-Lauf muss bei gleichem Seed byte-identisch sein");
    let out: Vec<Value> = serde_json::from_str(&a).unwrap();
    assert!(!out.is_empty(), "Seeded-Partie muss Records erzeugen");
    assert!(
        out.iter().all(|r| r["state"]["round"].as_u64().unwrap() >= start_round as u64),
        "kein Record darf VOR der Startrunde liegen"
    );
    assert!(
        out.last().unwrap().get("winner").is_some(),
        "Partie muss zu Ende gespielt und gestempelt sein"
    );
}

// ── Partie-Abbruch: Schrittlimit statt Wanduhr (2026-10-01) ─────────────

/// Eine reine Heuristik-Partie im SUMMARY-Modus (Arena-Ausgabe) mit
/// waehlbarem Schrittlimit und Haenger-Alarm. Kein Netz noetig.
fn heuristic_summary_game(seed: u64, max_steps: u32, hang_alarm_secs: u64) -> Value {
    let agent = HeuristicArenaAgent { base_sims: 8, c: SELF_PLAY_C, variant: crate::mcts::HeuristicVariant::Hv1 };
    let player = PlayerLoopConfig {
        agent: &agent,
        tiling_net: None,
        envelope_tiling_w: 0.0,
        envelope_profile: crate::envelope::ENVELOPE_PROFILE_DEFAULT,
        envelope_tiling_value_w: 0.0,
        apply_via_chosen_action: false,
        column_build_trace: false,
        return_order_mode: 0,
        start_search: None,
        heuristic_variant: crate::mcts::HeuristicVariant::Hv1,
        net_tiling_tiebreak: crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT,
        tiling_value_select: false,
        tiling_policy: false,
        tiling_search_sims: 0,
        round5_tiling_enumeration: false,
    };
    let cfg = GameLoopConfig {
        hang_alarm_secs,
        max_steps,
        seed_from_steps: true,
        game_seed: seed,
        move_heartbeat: None,
        labels: None,
        mode: LoopMode::Summary { log_games: false },
        players: [player, player],
        preference_hits: None,
        start_state: None,
        deviate_net: None,
        excursion_branch: None,
        is_excursion: false,
        excursion_deviated: None,
        dome_dice: None,
        tiebreak_side: None,
        teacher: None,
    };
    let mut rng = StdRng::seed_from_u64(seed);
    let ids = sample_valid_scoring_ids(3, &mut rng);
    match unified_game_loop(ids, ["A".into(), "B".into()], 0, &mut rng, cfg) {
        LoopOutput::Summary(v) => v,
        LoopOutput::Records(_) => unreachable!("Summary-Modus konfiguriert"),
    }
}

/// Regulaere Partie: `completed == true`, KEIN `abort_reason`, und die
/// Schrittzahl liegt weit unter [`MAX_GAME_STEPS`] (die Konstante darf
/// keine normale Partie beruehren).
#[test]
fn summary_marks_regular_game_completed() {
    let out = heuristic_summary_game(31_001, MAX_GAME_STEPS, 3_600);
    assert_eq!(out["completed"], json!(true), "regulaere Partie muss completed tragen");
    assert!(out.get("abort_reason").is_none(), "kein abort_reason bei regulaerem Ende");
    let steps = out["steps"].as_u64().expect("steps");
    assert!(
        steps * 4 < MAX_GAME_STEPS as u64,
        "Partie mit {steps} Schritten liegt zu nah an MAX_GAME_STEPS={MAX_GAME_STEPS}"
    );
}

/// Schrittlimit greift DETERMINISTISCH: gleicher Seed, gleiches Limit ->
/// byte-gleiches Ergebnis, Abbruch genau nach `max_steps` Schritten,
/// `completed == false` und `abort_reason == "step_limit"`.
#[test]
fn step_limit_aborts_deterministically_and_marks_incomplete() {
    let a = heuristic_summary_game(31_002, 50, 3_600);
    let b = heuristic_summary_game(31_002, 50, 3_600);
    assert_eq!(a, b, "Schrittlimit muss lastunabhaengig dieselbe Partie liefern");
    assert_eq!(a["completed"], json!(false));
    assert_eq!(a["abort_reason"], json!("step_limit"));
    assert_eq!(a["steps"], json!(50), "Abbruch genau nach max_steps Schritten");
}

/// Haenger-Alarm (hier auf 0 s gesetzt, greift also im ersten Durchlauf)
/// macht das Ergebnis als unvollstaendig erkennbar.
#[test]
fn hang_alarm_marks_incomplete() {
    let out = heuristic_summary_game(31_003, MAX_GAME_STEPS, 0);
    assert_eq!(out["completed"], json!(false));
    assert_eq!(out["abort_reason"], json!("hang_alarm"));
}

/// Code-Review 2026-10-02 Befund 20: die Stufe-3-Arena markiert einen
/// Abbruch jetzt wie die anderen Arenen (`completed: false` plus
/// `abort_reason`), statt den Zwischenstand still zu werten. Schrittlimit 0
/// bzw. Alarm 0 s greifen im ersten Durchlauf, also ohne Netzsuche; das
/// Netz wird nur geladen, weil die Signatur es verlangt.
#[test]
fn stage3_arena_marks_aborted_games_incomplete() {
    let net = Net::load_auto(load_test_net_for_gating().as_str()).expect("Champion laedt");
    let play = |max_steps: u32, alarm: u64| {
        let mut rng = StdRng::seed_from_u64(5);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        play_stage3_vs_stage1_game(
            &net, 4, 4, 4, SELF_PLAY_C, 2, 1, 1, 2, 0, 0, ids,
            ["Stufe3".to_string(), "Stufe1".to_string()], 0, 5, max_steps, alarm, &mut rng,
        )
    };
    let cut = play(0, STAGE3_HANG_ALARM_SECS);
    assert_eq!(cut["completed"], json!(false));
    assert_eq!(cut["abort_reason"], json!("step_limit"));
    let hung = play(MAX_GAME_STEPS, 0);
    assert_eq!(hung["completed"], json!(false));
    assert_eq!(hung["abort_reason"], json!("hang_alarm"));
    assert!(STAGE3_HANG_ALARM_SECS > 3_600, "Alarm grosszuegiger als das alte Abbruchlimit");
}

/// Code-Review 2026-10-02 Befund 22d: Self-Play-Records einer
/// abgebrochenen Partie tragen `abort_reason` (wie das Arena-Summary),
/// regulaer beendete Partien bekommen das Feld NICHT (byte-gleich zum
/// Bestand).
#[test]
fn selfplay_records_carry_abort_reason_only_when_aborted() {
    let records = |max_steps: u32| -> Vec<Value> {
        let mut r = StdRng::seed_from_u64(31_005);
        let agent = HeuristicSelfPlayAgent { base_sims: 8, c: SELF_PLAY_C, variant: crate::mcts::HeuristicVariant::Hv1 };
        let player = PlayerLoopConfig {
            agent: &agent,
            tiling_net: None,
            envelope_tiling_w: 0.0,
            envelope_profile: crate::envelope::ENVELOPE_PROFILE_DEFAULT,
            envelope_tiling_value_w: 0.0,
            apply_via_chosen_action: false,
            column_build_trace: false,
            return_order_mode: 0,
            start_search: None,
            heuristic_variant: crate::mcts::HeuristicVariant::Hv1,
            net_tiling_tiebreak: crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT,
            tiling_value_select: false,
            tiling_policy: false,
            tiling_search_sims: 0,
            round5_tiling_enumeration: false,
        };
        let cfg = GameLoopConfig {
            hang_alarm_secs: 3_600,
            max_steps,
            seed_from_steps: true,
            game_seed: 31_005,
            move_heartbeat: None,
            labels: None,
            mode: LoopMode::Records { game_id: "abort_g1" },
            players: [player, player],
            preference_hits: None,
            start_state: None,
            deviate_net: None,
            excursion_branch: None,
            is_excursion: false,
            excursion_deviated: None,
            dome_dice: None,
            tiebreak_side: None,
            teacher: None,
        };
        let ids = sample_valid_scoring_ids(3, &mut r);
        match unified_game_loop(ids, ["A".into(), "B".into()], 0, &mut r, cfg) {
            LoopOutput::Records(out) => out,
            LoopOutput::Summary(_) => unreachable!("Records-Modus konfiguriert"),
        }
    };
    let cut = records(30);
    assert!(!cut.is_empty(), "30 Schritte erzeugen Records");
    for rec in &cut {
        assert_eq!(rec["completed"], json!(false));
        assert_eq!(rec["abort_reason"], json!("step_limit"));
    }
    let full = records(MAX_GAME_STEPS);
    assert_eq!(full.last().unwrap()["completed"], json!(true));
    assert!(full.iter().all(|rec| rec.get("abort_reason").is_none()));
}

/// Code-Review 2026-10-02 Befund 21: einheitliche 0/1-Auswertung. Die von
/// Rezepten und Ketten gesetzten Werte ("1", "0", leer) wirken wie vorher;
/// "false" schaltet NICHT mehr ein, Leerraum wird getrimmt, alles andere
/// ist ungueltig (Aufrufer warnt und nimmt den Default).
#[test]
fn flag01_parser_is_uniform() {
    for default in [false, true] {
        assert_eq!(parse_flag01("1", default), Some(true));
        assert_eq!(parse_flag01("0", default), Some(false));
        assert_eq!(parse_flag01(" 1\n", default), Some(true));
        assert_eq!(parse_flag01(" 0 ", default), Some(false));
        assert_eq!(parse_flag01("", default), Some(default));
        assert_eq!(parse_flag01("  ", default), Some(default));
        for bad in ["false", "true", "on", "2", "yes"] {
            assert_eq!(parse_flag01(bad, default), None, "{bad:?}");
        }
    }
    assert_eq!(crate::round5::parse_node_budget("300"), Some(300));
    assert_eq!(crate::round5::parse_node_budget(" 300 "), Some(300));
    for bad in ["0", "-5", "abc", "2.5"] {
        assert_eq!(crate::round5::parse_node_budget(bad), None, "{bad:?}");
    }
}

/// Reine Pruefung: Schrittlimit gewinnt gegen den gleichzeitig faelligen
/// Alarm (deterministischer Grund zuerst), sonst die Reihenfolge der Faelle.
#[test]
fn game_loop_abort_prefers_step_limit() {
    let t0 = std::time::Instant::now();
    assert_eq!(game_loop_abort(10, 10, t0, 3_600), None);
    assert_eq!(game_loop_abort(11, 10, t0, 3_600), Some(GameAbort::StepLimit));
    assert_eq!(game_loop_abort(5, 10, t0, 0), Some(GameAbort::HangAlarm));
    assert_eq!(game_loop_abort(11, 10, t0, 0), Some(GameAbort::StepLimit));
}

/// `insert_completion_fields`: `completed` immer, `abort_reason` nur bei
/// Abbruch, `"loop_exit"` fuer einen Abbruch ohne Limit-Grund.
#[test]
fn completion_fields_follow_the_contract() {
    let mut done = json!({"scores": [1, 2]});
    insert_completion_fields(&mut done, true, None);
    assert_eq!(done, json!({"scores": [1, 2], "completed": true}));
    let mut cut = json!({});
    insert_completion_fields(&mut cut, false, Some(GameAbort::HangAlarm));
    assert_eq!(cut, json!({"completed": false, "abort_reason": "hang_alarm"}));
    let mut other = json!({});
    insert_completion_fields(&mut other, false, None);
    assert_eq!(other["abort_reason"], json!("loop_exit"));
}

/// Haenger-Alarm der Arena ist ein Vielfaches des alten Limits (bei 400
/// Sims 1.800 s statt 180 s).
#[test]
fn arena_hang_alarm_is_generous() {
    assert_eq!(net_game_timeout_secs(400), 180);
    assert_eq!(net_arena_hang_alarm_secs(400), 1_800);
    assert_eq!(heuristic_arena_hang_alarm_secs(400), 1_200);
}

// ── Review #23c: Panic im Partie-Thread ehrlich melden ──────────────────

#[test]
fn watchdog_reports_done_panic_and_timeout_separately() {
    let deadline = std::time::Duration::from_secs(10);
    match run_with_watchdog(deadline, || 7u32) {
        WatchdogOutcome::Done(v) => assert_eq!(v, 7),
        _ => panic!("fertige Closure muss Done liefern"),
    }
    match run_with_watchdog(deadline, || -> u32 { panic!("kaputt im Test") }) {
        WatchdogOutcome::Panicked(msg) => assert!(msg.contains("kaputt im Test"), "{msg}"),
        WatchdogOutcome::TimedOut => panic!("Panic darf NICHT als Deadline gemeldet werden"),
        WatchdogOutcome::Done(_) => panic!("Panic darf kein Ergebnis liefern"),
    }
    let n = 3;
    match run_with_watchdog(deadline, move || -> u32 { panic!("formatiert {n}") }) {
        WatchdogOutcome::Panicked(msg) => assert!(msg.contains("formatiert 3"), "{msg}"),
        _ => panic!("String-Nutzlast muss als Panic ankommen"),
    }
    let short = std::time::Duration::from_millis(50);
    match run_with_watchdog(short, || {
        std::thread::sleep(std::time::Duration::from_millis(500));
        1u32
    }) {
        WatchdogOutcome::TimedOut => {}
        _ => panic!("langsame Closure muss TimedOut liefern"),
    }
}

#[test]
fn selfplay_abort_counts_summary_only_when_something_aborted() {
    let c = SelfPlayAbortCounts::default();
    assert_eq!(c.summary_line("x"), None);
    c.note_panic();
    c.note_timeout();
    c.note_timeout();
    assert_eq!(
        c.summary_line("v34"),
        Some("[selfplay_aborts] prefix=v34 panics=1 watchdog_timeouts=2".to_string())
    );
}

/// Die Abnahme, die beim ERSTEN Durchreichen des Vorgaengers hv2 GEFEHLT
/// hat: sie laeuft auf dem AUFZEICHNENDEN Pfad. Damals war "v1 gegen
/// v2huelle unterscheidet sich" auf einem ARENA-Pfad geprueft worden --
/// dort sass der einzige Verbraucher der Variante --, und genau der Pfad,
/// fuer den der Umbau gebaut war, blieb ungeprueft. Ein 200-Partien-Korpus
/// war deshalb bitgleich mit v1 (volle Spalten 0,004665140240412135 in
/// BEIDEN Armen).
#[test]
fn hv3_reaches_the_recording_self_play_path() {
    let play = |variant: crate::mcts::HeuristicVariant| -> Vec<Value> {
        let mut rng = StdRng::seed_from_u64(4242);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        play_one_game(
            40, SELF_PLAY_C, ids, ["P0".into(), "P1".into()], 0, "var_g1",
            &mut rng, None, false, None, variant, 4242,
        )
    };
    let hv1 = play(crate::mcts::HeuristicVariant::Hv1);
    let hv3 = play(crate::mcts::HeuristicVariant::Hv3);
    assert!(!hv1.is_empty() && !hv3.is_empty());

    // 1) Gleicher Seed, andere Variante -> ANDERE Partie. Zahlengleichheit
    //    waere hier der Alarm, nicht der Befund.
    assert_ne!(hv1, hv3, "hv3 muss den aufzeichnenden Pfad erreichen");

    // 2) Der Vorzug markiert seine Records als policy-ungueltig, und zwar
    //    NUR im hv3-Arm. Ohne diese Haelfte lehrt der Korpus das Routing
    //    ohne das Urteil dahinter.
    let invalid = |recs: &[Value]| -> usize {
        recs.iter()
            .filter(|r| r.get("policy_target_valid") == Some(&Value::Bool(false)))
            .count()
    };
    assert_eq!(invalid(&hv1), 0, "hv1 kennt keinen Vorzug, darf also nichts markieren");
    assert!(
        invalid(&hv3) > 0,
        "hv3 muss mindestens einen Vorzugszug fahren und ihn markieren"
    );

    // 3) Ein markierter Record traegt trotzdem ein one-hot Policy-Ziel und
    //    seine Value-Labels -- ausgenommen ist nur der Policy-Verlust.
    let marked = hv3
        .iter()
        .find(|r| r.get("policy_target_valid") == Some(&Value::Bool(false)))
        .unwrap();
    let pol = marked.get("policy").unwrap().as_array().unwrap();
    assert_eq!(pol.len(), 1, "Vorzug ist ein Override, also genau ein Eintrag");
    assert_eq!(pol[0].get("prob").unwrap().as_f64().unwrap(), 1.0);
    assert!(marked.get("scores").is_some(), "Value-Labels bleiben erhalten");
}

/// Der hv1-Pfad ist von der Variantenweiche UNBERUEHRT: der neue
/// `variant`-Parameter mit `Hv1` liefert exakt dieselbe Partie wie der
/// Bestandsaufruf. Byte-Vergleich ueber die vollstaendigen Records --
/// das ist die Anker-Zusage auf der Self-Play-Seite.
#[test]
fn hv1_self_play_is_unchanged_by_the_variant_parameter() {
    let play = |variant: crate::mcts::HeuristicVariant| -> Vec<Value> {
        let mut rng = StdRng::seed_from_u64(99);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        play_one_game(
            40, SELF_PLAY_C, ids, ["P0".into(), "P1".into()], 1, "anchor_g1",
            &mut rng, None, false, None, variant, 99,
        )
    };
    let a = play(crate::mcts::HeuristicVariant::Hv1);
    let b = play(crate::mcts::HeuristicVariant::Hv1);
    assert_eq!(a, b, "hv1 muss bei gleichem Seed byte-identisch bleiben");
    assert!(!a.is_empty());
}

#[test]
fn play_one_game_terminates_with_records() {
    let mut rng = StdRng::seed_from_u64(123);
    let ids = sample_valid_scoring_ids(3, &mut rng);
    let recs = play_one_game(
        40,
        SELF_PLAY_C,
        ids,
        ["P0".into(), "P1".into()],
        0,
        "test_g1",
        &mut rng,
        None,
        false,
        None,
        crate::mcts::HeuristicVariant::Hv1,
        123,
    );
    assert!(!recs.is_empty(), "Spiel muss Records erzeugen");
    for r in &recs {
        let o = r.as_object().unwrap();
        for key in ["state", "policy", "valid_actions", "player", "scores", "winner", "game_id"] {
            assert!(o.contains_key(key), "Record fehlt Key {key}");
        }
        // Policy-Wahrscheinlichkeiten summieren ~1.
        let sum: f64 = o["policy"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["prob"].as_f64().unwrap())
            .sum();
        assert!((sum - 1.0).abs() < 1e-6, "Policy-Summe {sum} ≠ 1");
        // Jede Policy-Aktion ist in valid_actions enthalten (Maskenkonsistenz).
        let valid = o["valid_actions"].as_array().unwrap();
        for p in o["policy"].as_array().unwrap() {
            let pa = &p["action"];
            assert!(
                valid.iter().any(|v| env_action_eq(v, pa)),
                "Policy-Aktion {pa} nicht in valid_actions"
            );
        }
    }
}

/// Vergleicht zwei env-Action-Dicts über die Felder, die `action_to_id` liest.
fn env_action_eq(a: &Value, b: &Value) -> bool {
    let keys = [
        "type",
        "factory_index",
        "color",
        "row",
        "display_index",
        "slot_row",
        "slot_col",
        "rotation",
        "pattern_row",
    ];
    keys.iter().all(|k| a.get(k) == b.get(k))
}

#[test]
fn run_self_play_returns_valid_json() {
    let out = run_self_play(2, 30, SELF_PLAY_C, 7, 2, "vtest", None, None);
    let parsed: Value = serde_json::from_str(&out).unwrap();
    assert!(parsed.as_array().unwrap().len() > 0);
}

/// Task #71, Kern-Regressionsschutz Einzelspiel-Flush + Heartbeat: mit
/// gesetzten `progress_path`/`heartbeat_path` muss (a) die JSONL-Datei
/// GENAU eine Zeile je Spiel enthalten (nicht eine Zeile je Chunk), jede
/// Zeile ein valides JSON-Array mit `game_id`, und (b) die Heartbeat-Datei
/// existieren und einen positiven `moves_done`-Zähler enthalten.
#[test]
fn run_self_play_writes_per_game_progress_and_heartbeat() {
    let dir = std::env::temp_dir().join(format!("mosaic_progress_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("Temp-Verzeichnis anlegen");
    let progress_path = dir.join("progress.jsonl");
    let heartbeat_path = dir.join("heartbeat.json");
    let _ = std::fs::remove_file(&progress_path);
    let _ = std::fs::remove_file(&heartbeat_path);

    let out = run_self_play(
        3, 30, SELF_PLAY_C, 123, 2, "vtest_progress",
        Some(progress_path.to_str().unwrap()),
        Some(heartbeat_path.to_str().unwrap()),
    );
    let parsed: Value = serde_json::from_str(&out).unwrap();
    assert!(parsed.as_array().unwrap().len() > 0);

    let jsonl = std::fs::read_to_string(&progress_path).expect("Fortschrittsdatei sollte existieren");
    let lines: Vec<&str> = jsonl.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(lines.len(), 3, "erwartet genau eine JSONL-Zeile je Spiel (3 Spiele)");
    for line in &lines {
        let game: Value = serde_json::from_str(line).expect("jede Zeile muss valides JSON sein");
        let steps = game.as_array().expect("jede Zeile ist ein Array von Step-Records");
        assert!(!steps.is_empty(), "ein Spiel-Eintrag sollte nicht leer sein");
        assert!(steps[0].get("game_id").is_some(), "Step-Records sollten game_id tragen");
    }

    let hb = std::fs::read_to_string(&heartbeat_path).expect("Heartbeat-Datei sollte existieren");
    let hb_json: Value = serde_json::from_str(&hb).expect("Heartbeat-Datei muss valides JSON sein");
    assert!(
        hb_json["moves_done"].as_u64().unwrap_or(0) > 0,
        "Heartbeat sollte einen positiven Zug-Zaehler zeigen: {hb_json}"
    );
    assert_eq!(hb_json["games_done"].as_u64(), Some(3));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn arena_match_produces_results() {
    let out = run_arena_match(40, 60, 4, 99, 2, SELF_PLAY_C, false);
    let games: Value = serde_json::from_str(&out).unwrap();
    let arr = games.as_array().unwrap();
    assert_eq!(arr.len(), 4);
    for g in arr {
        assert!(g["scores"].as_array().unwrap().len() == 2);
        let w = g["winner"].as_u64().unwrap();
        assert!(w == 0 || w == 1);
        assert!(g["steps"].as_u64().unwrap() > 0);
        assert_eq!(g["floor_per_round"].as_array().unwrap().len(), 2);

        // PREREG_long_row_payoff.md par.3/B1: die Vollendungsquote muss
        // aus dem Arena-Artefakt ableitbar sein. Geprueft wird die
        // Buchhaltung, nicht ein Zahlenwert: jede lange Reihe verlaesst
        // ihren Startzustand hoechstens auf zwei Wegen (vollendet oder
        // unplatzierbar geraeumt), der Rest steht am Partie-Ende noch.
        // Ohne diese Ungleichung koennte ein Zaehler doppelt oder an der
        // falschen Stelle hochlaufen und die Quote still verfaelschen.
        for pi in 0..2usize {
            let started = g["long_rows_started"][pi].as_i64().unwrap();
            let done = g["long_rows_completed"][pi].as_i64().unwrap();
            let cleared = g["long_rows_cleared_unplaceable"][pi].as_i64().unwrap();
            assert!(started >= 0 && done >= 0 && cleared >= 0);
            assert!(
                done + cleared <= started,
                "Abgaenge duerfen die Starts nicht uebersteigen:                      {done}+{cleared} > {started}"
            );
        }
    }
    // Ueber vier Partien muss ueberhaupt einmal eine lange Reihe begonnen
    // worden sein -- sonst haengt der Start-Zaehler still auf 0 und der
    // Test oben waere trivial erfuellt.
    let starts: i64 = arr
        .iter()
        .map(|g| {
            g["long_rows_started"][0].as_i64().unwrap()
                + g["long_rows_started"][1].as_i64().unwrap()
        })
        .sum();
    assert!(starts > 0, "kein einziger Start langer Reihen in 4 Partien gezaehlt");
}

#[test]
fn no_tiling_deadlock_across_seeds() {
    // Regression: ein Solver-`End` bei offenen (nur per neuer Kuppelplatte
    // legbaren) Reihen führte früher zu einer end_tiling-Endlosschleife
    // (bis zum 100k-Guard). Eine normale Partie hat wenige hundert Steps.
    for seed in 0..12u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let recs = play_one_game(
            30,
            SELF_PLAY_C,
            ids,
            ["P0".into(), "P1".into()],
            (seed % 2) as usize,
            "seedcheck",
            &mut rng,
            None,
            false,
            None,
            crate::mcts::HeuristicVariant::Hv1,
            seed,
        );
        assert!(
            recs.len() < 3000,
            "Seed {seed}: {} Steps – Deadlock-Verdacht (Tiling-End-Schleife)",
            recs.len()
        );
        // Regression Policy-Leak: jede Policy-Aktion MUSS in valid_actions
        // liegen (sonst Target-Masse auf maskierter Aktion → Policy-Loss-
        // Explosion im Training). Traf früher seltene Tiling-Nicht-Top-Reihen.
        for r in &recs {
            let o = r.as_object().unwrap();
            let valid = o["valid_actions"].as_array().unwrap();
            for p in o["policy"].as_array().unwrap() {
                let pa = &p["action"];
                assert!(
                    valid.iter().any(|v| env_action_eq(v, pa)),
                    "Seed {seed}: Policy-Aktion {pa} nicht in valid_actions (Leak)"
                );
            }
        }
    }
}

/// `action_to_id_direct` (Performance-Fix, Abschnitt D) muss für JEDE
/// gesammelte Drafting-Aktion exakt dieselbe ID liefern wie der
/// bisherige JSON-Umweg (`action_to_id(&action_to_env_dict(...))`) --
/// sonst würde der direkte Pfad die Policy-Zielzuordnung stillschweigend
/// verfälschen (Wiederverwendung des `state_to_features_direct`-
/// Paritätstest-Musters aus features.rs).
#[test]
fn action_to_id_direct_matches_json_path_across_random_games() {
    for seed in 0..8u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = Game {
            state: crate::state::setup_new_game(["P1".into(), "P2".into()], 0, &mut rng),
        };
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        for step in 0..60 {
            if game.state.phase != Phase::Drafting {
                break;
            }
            let actions = drafting_actions(&game.state);
            if actions.is_empty() {
                break;
            }
            for a in &actions {
                let via_json = crate::features::action_to_id(&action_to_env_dict(&game.state, a));
                let direct = action_to_id_direct(&game.state, a);
                assert_eq!(
                    direct, via_json,
                    "seed={seed} step={step}: ID weicht ab fuer {a:?} (direct={direct} json={via_json})"
                );
            }
            let action = actions.choose(&mut rng).unwrap().clone();
            if game.apply_drafting(&action).is_err() {
                break;
            }
        }
    }
}

/// Lädt das lokale Referenz-Checkpoint fürs Gating-Seeding-Verifikat
/// (Task #76) -- Pfad kommt aus `models/champion.txt`, NICHT mehr
/// hartkodiert (Bugfix: zeigte auf `alphazero_v10_best.onnx`, das seit
/// Generationen nicht mehr existiert -- beide Aufrufer skippten dadurch
/// dauerhaft leer-grün, siehe REGEL 0 "nie leer passed"). Fehlt
/// `champion.txt` oder der referenzierte Checkpoint, `panic!`t die
/// Funktion mit klarer Meldung statt still zu überspringen.
///
/// Die `champion.txt`-Aufloesung selbst ist am 2026-08-28 nach
/// `net.rs::test_champion_model_path` gehoben worden (sie wird jetzt von
/// mehreren Modulen gebraucht: Sammel-Faden-Tests, Wurzel-Batching,
/// Netz-Paritaets-Fixture) -- hier bleibt nur noch die Ladeprobe.
fn load_test_net_for_gating() -> String {
    let path = crate::net::test_champion_model_path();
    Net::load_auto(path.to_str().unwrap()).unwrap_or_else(|e| panic!(
        "{path:?} nicht ladbar ({e}) -- Champion-Checkpoint aus models/champion.txt fehlt, \
         Gating-Test darf nicht leer-gruen durchlaufen (Nutzer-Regel: nie leer gruen)."
    ));
    path.to_str().unwrap().to_string()
}

// ── Netz-Paritaets-Fixture (Nutzer-Entscheid 2026-08-28) ────────────────
//
// NACHFOLGER von `tools/parity_probe.py`. Die alte Sonde hat nach jeder
// Wheel-Installation belegt, dass die Default-Knopfstellung das
// Bestandsverhalten BITGLEICH laesst -- ihr Soll-Hash
// (`8c6684ffba06...`) hing aber an einem festen Modellnamen
// (`alphazero_v20_2d_opp_brierbest.onnx`) und ist mit dem Aufraeumen von
// `models/` am 2026-08-28 gegenstandslos geworden: Alt-Champions
// rotieren aus, ein Hash mit Alt-Champion-Abhaengigkeit rottet also mit.
//
// Nutzer-Randbedingung woertlich: "denk dran dass es immer nur einen
// champion gibt und altchampions dementsprechend rausrotieren koennen".
// Deshalb: die Fixture ist an den AMTIERENDEN Champion gebunden
// (`models/champion.txt`) und traegt seinen Namen im Kopf. Wechselt der
// Champion, schlaegt der Test LAUT fehl (nicht still, nicht leer-gruen)
// und nennt den Regenerierungs-Befehl -- die Neuerzeugung ist Schritt 5d
// der Promotions-Checkliste (`docs/promotion_checklist.md`).
//
// ABDECKUNG gegenueber der alten Sonde: die Python-Sonde hashte 6
// Einzelsuchen (`net_search_state_json`, 3 Zustaende x sims 150/400) auf
// Zustaenden aus `evaluations/frozen_eval_set.pkl` -- eine Pickle-Datei,
// die Rust nicht liest. Der Suite-Test spielt stattdessen ganze Partien
// ueber den Default-Netz-Spielpfad (`play_net_self_play_game`), womit
// Drafting-Suche, Tiling-Pfad und Rundenuebergaenge in EINEM Hash
// zusammenkommen (breiter als die alte Sonde, dafuer mit kleinerer
// Sim-Zahl, siehe `NET_PARITY_SIMS`). Der Bezug "fixe Zustaende, fixe
// Seeds, ein Hash" bleibt.

/// Simulationszahl je Zug -- klein gehalten, weil dieser Test im
/// NORMALEN `cargo test`-Lauf mitlaeuft (Praezedenz: die Arena-Tests in
/// diesem Modul fahren ebenfalls mit sims=8). Teil des eingefrorenen
/// Vertrags: eine andere Sim-Zahl darf einen anderen Hash liefern, ohne
/// dass sich am Verhalten etwas geaendert haette.
const NET_PARITY_SIMS: u32 = 8;

/// Partie-Seeds -- `4242 + i` wie in der alten Sonde
/// (`tools/parity_probe.py`, `seed=4242 + i`), damit der Bezug zum
/// Vorgaenger erkennbar bleibt.
const NET_PARITY_GAME_SEEDS: [u64; 3] = [4242, 4243, 4244];

/// Felder, die NICHT in den Hash eingehen. Gleiche Bauform wie
/// `EXCLUDED_FIELDS` der alten Sonde: eine ERLAUBNISLISTE mit festen
/// Namen, kein Muster -- ein NEUES Feld bricht die Fixture weiterhin, und
/// das ist gewollt (dann soll ein Mensch entscheiden, ob es Verhalten
/// oder Label/Diagnose ist).
///
/// Begruendung fuer genau diese zwei, und sie ist gemessen, nicht
/// vermutet: `round_transition_deep.rs` (Modul-Kommentar, Abschnitt
/// "Restbefund") haelt fest, dass `bootstrap_value_after_rounds`/
/// `sample_round_transition_for_round` INNERHALB eines Prozesses exakt
/// reproduzieren, ueber ZWEI Prozessstarts hinweg aber ~1e-4..1e-3
/// abweichen (Verdacht: Summationsreihenfolge in tract-onnx). Eine
/// Fixture wird per Definition in einem ANDEREN Prozess geprueft als
/// erzeugt -- diese beiden Label-Felder muessen also draussen bleiben,
/// sonst waere der Test flatterhaft statt scharf. Sie beeinflussen den
/// gespielten Zug nicht (Praezedenz: derselbe Schnitt in
/// `sync_only_repeatability_after_rng_split` weiter unten).
const NET_PARITY_EXCLUDED_FIELDS: [&str; 10] = [
    // Reine Kopie des verdeckten Vor-Zustands, kein Verhalten. Gegenprobe
    // 2026-12-06: mit Ausschluss unveraenderter Fixture-Hash 4e79cd64bb914d90.
    "state_exact_fields",
    // K8 (g3 par.7, 2026-12-10): Seeds als reine Angabe, kein Verhalten.
    "game_seed",
    "search_seed",
    "round_transition_value",
    "bootstrap_value",
    "root_win_p",
    "root_margin_mean",
    "root_margin_sq_mean",
    "search_sims",
    "tiling_choice",
];

/// K2, Entscheidung 9 (`PREREG_entity_search_generations.md` par.3): eine
/// Netz-Seite mit Tor schreibt fuer den Zustand VOR dem Aufhoeren einen
/// eigenen Record (Policy-Ziel ueber Peek und Stop, ID 414) und danach einen
/// fuer die Wahl. Start mitten im Stapelzug (nach einer Ziehung), damit der
/// Test nicht davon abhaengt, ob der Champion von selbst zieht.
#[test]
fn self_play_records_stop_and_choice_with_gate() {
    let net = Net::load_auto(crate::net::test_champion_model_path().to_str().unwrap())
        .expect("Champion-Netz fehlt (models/champion.txt)");
    assert!(crate::net_mcts::net_supports_stack_stop_node(&net), "Testannahme: Champion bekommt das Tor");
    let mut found_stop_record = 0;
    let mut found_choice_after_stop = 0;
    for seed in 0..12u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let mut game = Game::start(["A".into(), "B".into()], 0, ids.clone(), &mut rng);
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        // Bis zur ersten moeglichen Ziehung zufaellig spielen, dann einmal ziehen.
        let mut ok = false;
        for _ in 0..80 {
            let acts = drafting_actions(&game.state);
            let st = &game.state;
            let pl = &st.players[st.current_player];
            if acts.contains(&Action::DrawStackPeek)
                && st.pending_stack_draw.is_empty()
                && pl.can_place_dome_tile(st.round_number)
                && !pl.dome_grid.empty_slots().is_empty()
                && st.dome_tile_pool.len() >= 4
            {
                ok = game.apply_drafting(&Action::DrawStackPeek).is_ok();
                break;
            }
            let others: Vec<Action> = acts.into_iter().filter(|a| *a != Action::DrawStackPeek).collect();
            let Some(a) = others.choose(&mut rng).cloned() else { break };
            if game.apply_drafting(&a).is_err() {
                break;
            }
        }
        if !ok || game.state.phase != Phase::Drafting {
            continue;
        }
        let (records, _excursion, _deviated) = play_net_self_play_game(
            &net, 8, crate::net_mcts::DEFAULT_C_PUCT, ids, ["A".into(), "B".into()], 0, "k2_records",
            &mut rng, false, true, false, None, None, 0, seed, Some(game.state.clone()),
            crate::net_mcts::SearchConfig::from_env(), false,
        );
        let mut saw_stop = false;
        for r in &records {
            let pol = r.get("policy").and_then(|p| p.as_array()).cloned().unwrap_or_default();
            let types: Vec<String> = pol
                .iter()
                .filter_map(|e| e.get("action").and_then(|a| a.get("type")).and_then(|t| t.as_str()).map(String::from))
                .collect();
            if types.iter().any(|t| t == "dome_stack_stop") {
                // Vor dem Aufhoeren ist die Policy nur ueber Peek und Stop verteilt.
                assert!(
                    types.iter().all(|t| t == "dome_stack_stop" || t == "dome_stack_peek"),
                    "seed {seed}: Policy vor Stop enthaelt {types:?}"
                );
                let id = crate::features::action_to_id(&json!({"type": "dome_stack_stop"}));
                assert_eq!(id, 414);
                saw_stop = true;
                found_stop_record += 1;
            }
            if saw_stop && types.iter().any(|t| t == "choose_draw_stack_slot") {
                found_choice_after_stop += 1;
            }
        }
    }
    eprintln!("k2 records: stop {found_stop_record}, Wahl nach Stop {found_choice_after_stop}");
    assert!(found_stop_record >= 3, "zu wenige Stop-Records: {found_stop_record}");
}

fn net_parity_fixture_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/net_parity_champion.txt")
}

/// UTC-Datum als `YYYY-MM-DD` fuer den Fixture-Kopf -- eigene Rechnung
/// (Hinnant, `civil_from_days`), weil die Engine bewusst keine
/// Datums-Abhaengigkeit hat und dafuer auch keine bekommen soll.
fn utc_date_today() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let z = secs.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = y + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Spielt den festen Partie-Korpus und faltet ihn in EINEN Hash.
///
/// Hash-Verfahren: FNV-1a-64 ueber die aneinandergehaengten Record-JSONs
/// (`crate::fnv1a_64`, dieselbe Funktion wie in der A3-Feature-Fixture).
/// Bewusste Abweichung von der alten Sonde, die SHA256 nahm: die Engine
/// hat keine `sha2`-Abhaengigkeit, und die Aufgabe des Hashes ist
/// Aenderungs-Erkennung, nicht Kryptographie. `serde_json` laeuft hier
/// OHNE `preserve_order` (siehe `engine/Cargo.toml`), die Schluessel-
/// reihenfolge im `to_string()` ist also sortiert und stabil.
///
/// Spielaufbau bewusst OHNE Wurzelrauschen und mit `deterministic=true`
/// (greedy): beides senkt die Zahl der Stellen, an denen eine winzige
/// Gleitkomma-Drift eine Zugwahl kippen koennte, ohne den durchlaufenen
/// Code zu veraendern. `record_rtv=false` spart die teuerste
/// Self-Play-Komponente (~81% der Kosten, siehe `run_self_play_with_net_labels`).
fn net_parity_hash(net: &Net) -> u64 {
    let mut buf = String::new();
    for (i, &seed) in NET_PARITY_GAME_SEEDS.iter().enumerate() {
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let names = ["Netz".to_string(), "Netz".to_string()];
        let (records, _excursion, _deviated) = play_net_self_play_game(
            net,
            NET_PARITY_SIMS,
            crate::net_mcts::DEFAULT_C_PUCT,
            ids,
            names,
            i % 2, // Startspieler wechselt -- beide Seiten kommen vor
            "net_parity",
            &mut rng,
            false, // add_root_noise
            true,  // deterministic
            false, // record_rtv
            None,  // move_heartbeat
            None,  // pcr_full_prob
            0,     // pcr_cheap_sims
            seed,  // game_seed
            None,  // start_state
            crate::net_mcts::SearchConfig::from_env(),
            false, // excursion_run (Weg B, par.9f) -- keine Ausflug-Partie
        );
        assert!(
            !records.is_empty(),
            "Partie mit Seed {seed} lieferte KEINE Records -- die Fixture wuerde \
             sonst ueber Nichts gebildet (Nutzer-Regel: nie leer gruen)"
        );
        for r in &records {
            let mut m = r.as_object().cloned().unwrap_or_default();
            for f in NET_PARITY_EXCLUDED_FIELDS {
                m.remove(f);
            }
            // Seit 2026-09-07 (Pass als eigene Log-Zeile, Nutzer-Auftrag) traegt
            // der Record-Zustand Textzeilen, die keine Zugwahl sind: `state.log`
            // ist Anzeige (letzte 30 Zeilen, serialize.rs), kein Spielverhalten.
            // Der Hash misst Zuege, darum bleibt der Text draussen -- geprueft
            // 2026-09-07 00:45: mit Pass-Zeile aus stimmte der alte Hash Zug
            // fuer Zug (Fixture 71b6e5d4de190682), mit Pass-Zeile an wich nur
            // dieser Text ab.
            if let Some(Value::Object(st)) = m.get_mut("state") {
                st.remove("log");
                // g2-Record-Felder (2026-12-01): reine Zusatzinformation
                // (Zwischenstufe F3), kein Spielverhalten -- draussen, damit
                // der Hash weiter genau die Zuege misst und die Fixture nicht
                // neu erzeugt werden muss (Beleg der Bitgleichheit).
                st.remove("pending_stage");
                st.remove("hidden_bonus_chip_kinds");
                if let Some(Value::Array(players)) = st.get_mut("players") {
                    for p in players.iter_mut() {
                        if let Some(po) = p.as_object_mut() {
                            po.remove("spent_bonus_chips");
                        }
                    }
                }
            }
            buf.push_str(&Value::Object(m).to_string());
            buf.push('\n');
        }
    }
    crate::fnv1a_64(&buf)
}

/// Parst die Fixture: `#`-Kommentare und Leerzeilen raus, sonst je Zeile
/// `<schluessel>\t<wert>` (gleiche Bauform wie die A3-/A4-Fixtures).
fn parse_net_parity_fixture(text: &str) -> std::collections::HashMap<String, String> {
    text.lines()
        .map(str::trim_end)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (k, v) = l
                .split_once('\t')
                .unwrap_or_else(|| panic!("Fixture-Zeile ohne Tab-Trenner: {l:?}"));
            (k.to_string(), v.to_string())
        })
        .collect()
}

/// Regenerator -- OPT-IN ueber `MOSAIC_UPDATE_NET_PARITY_FIXTURE=1`
/// (Muster: `features.rs::maybe_update_fixture`). Schreibt Kopf UND
/// Datenzeilen komplett neu, damit Champion-Name und Datum nie vom
/// Inhalt driften koennen. Gibt `true` zurueck, wenn geschrieben wurde.
fn maybe_update_net_parity_fixture(
    path: &std::path::Path,
    champion: &str,
    hash: u64,
) -> bool {
    if std::env::var("MOSAIC_UPDATE_NET_PARITY_FIXTURE").as_deref() != Ok("1") {
        return false;
    }
    let text = format!(
        "# Netz-Paritaets-Fixture -- GENERIERT, nicht von Hand editieren.\n\
         #\n\
         # Nachfolger von tools/parity_probe.py (Nutzer-Entscheid 2026-08-28): belegt,\n\
         # dass der Netz-Spielpfad bei DEFAULT-Knopfstellung dasselbe Verhalten zeigt\n\
         # wie bei der Erzeugung -- nach jedem Wheel-/Engine-Umbau.\n\
         #\n\
         # Die Fixture folgt dem EINEN amtierenden Champion (models/champion.txt).\n\
         # Wechselt der Champion, verfaellt sie mit ihm und wird neu erzeugt:\n\
         #   MOSAIC_UPDATE_NET_PARITY_FIXTURE=1 cargo test --release \\\n\
         #     net_parity_hash_matches_champion_fixture -- --nocapture\n\
         # (Schritt 5d der Promotions-Checkliste, docs/promotion_checklist.md)\n\
         #\n\
         # Korpus: {n_games} Partien ueber play_net_self_play_game, Seeds {seeds:?},\n\
         # sims={sims}, c_puct=Default, kein Wurzelrauschen, deterministic=true,\n\
         # record_rtv=false, Startspieler alternierend. Nicht gehashte Label-Felder:\n\
         # {excluded:?} (siehe NET_PARITY_EXCLUDED_FIELDS in self_play.rs).\n\
         # Hash-Verfahren: FNV-1a-64 ueber die Record-JSONs.\n\
         champion\t{champion}\n\
         erzeugt\t{datum}\n\
         engine\t{engine}\n\
         hash\t{hash:016x}\n",
        n_games = NET_PARITY_GAME_SEEDS.len(),
        seeds = NET_PARITY_GAME_SEEDS,
        sims = NET_PARITY_SIMS,
        excluded = NET_PARITY_EXCLUDED_FIELDS,
        datum = utc_date_today(),
        engine = env!("CARGO_PKG_VERSION"),
    );
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).expect("Fixture-Verzeichnis anlegen");
    }
    std::fs::write(path, text).expect("Fixture schreiben");
    true
}

/// **Pflicht-Golden-Test (Netz-Paritaet).** Bricht, wenn der
/// Netz-Spielpfad bei Default-Knopfstellung ein anderes Ergebnis liefert
/// als bei der Fixture-Erzeugung -- oder wenn der Champion gewechselt hat
/// (dann ist die Fixture gegenstandslos und wird neu erzeugt, nicht
/// "angepasst").
///
/// Anlass: Nutzer-Entscheid 2026-08-28, die Paritaets-Sonde als
/// FIXTURE-TEST in die Suite zu holen. Der Vorgaenger
/// `tools/parity_probe.py` lief nur, wenn jemand daran dachte, und sein
/// Soll-Hash `8c6684ffba06...` hing an `v20_2d_opp_brierbest` -- mit dem
/// Aufraeumen von `models/` am selben Tag ist er geschlossen worden.
///
/// KEIN stiller Skip an irgendeiner Stelle (Nutzer-Regel "nie leer
/// gruen"): fehlendes Modell -> `panic!` in `test_champion_model_path`,
/// fehlende Fixture -> `panic!` mit Regenerierungs-Befehl,
/// Champion-Wechsel -> `assert_eq!` mit derselben Anleitung.
///
/// GEGENPROBE-PFLICHT (wie bei A3/A4): wer den Waechter zum ersten Mal
/// erzeugt, aendert testweise eine Verhaltenskonstante und sieht nach,
/// dass der Test rot wird -- ein Waechter, von dem niemand gesehen hat,
/// dass er fehlschlagen kann, ist wertlos.
#[test]
fn net_parity_hash_matches_champion_fixture() {
    const REGEN_HINWEIS: &str =
        "MOSAIC_UPDATE_NET_PARITY_FIXTURE=1 cargo test --release \
         net_parity_hash_matches_champion_fixture -- --nocapture \
         (PowerShell: $env:MOSAIC_UPDATE_NET_PARITY_FIXTURE=1; cargo test ...)";

    let champion = crate::net::test_champion_name();
    let model_path = crate::net::test_champion_model_path();
    let net = Net::load_auto(model_path.to_str().unwrap()).unwrap_or_else(|e| {
        panic!(
            "{model_path:?} nicht ladbar ({e}) -- Champion aus models/champion.txt \
             ({champion}) fehlt, der Test darf nicht leer-gruen bestehen \
             (Nutzer-Regel: nie leer gruen)."
        )
    });

    // Laufzeit mitschreiben (Nutzer-Anweisung "Laufzeiten messen, nicht
    // schaetzen") -- dieser Test laeuft im normalen Suite-Lauf mit, sein
    // Budget gehoert also sichtbar gemacht, nicht geschaetzt.
    let t0 = std::time::Instant::now();
    let hash = net_parity_hash(&net);
    let dauer = t0.elapsed();
    eprintln!(
        "net_parity_hash_matches_champion_fixture: champion={champion} hash={hash:016x} \
         partien={} sims={NET_PARITY_SIMS} wanduhr_s={:.1}",
        NET_PARITY_GAME_SEEDS.len(),
        dauer.as_secs_f64()
    );

    let path = net_parity_fixture_path();
    if maybe_update_net_parity_fixture(&path, &champion, hash) {
        eprintln!(
            "Netz-Paritaets-Fixture NEU GESCHRIEBEN ({path:?}): champion={champion} \
             hash={hash:016x}. Zur Abnahme denselben Test OHNE die Umgebungsvariable \
             wiederholen -- er muss dann in einem FRISCHEN Prozess gruen sein."
        );
        return;
    }

    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "{path:?} nicht lesbar ({e}) -- die Netz-Paritaets-Fixture fehlt. Kein \
             stiller Skip (Nutzer-Regel: nie leer gruen). Einmalig erzeugen mit:\n  \
             {REGEN_HINWEIS}"
        )
    });
    let f = parse_net_parity_fixture(&text);
    let want_champion = f.get("champion").unwrap_or_else(|| {
        panic!("{path:?} hat keine 'champion'-Zeile -- Fixture neu erzeugen:\n  {REGEN_HINWEIS}")
    });
    assert_eq!(
        want_champion, &champion,
        "Champion gewechselt (Fixture: {want_champion}, models/champion.txt: {champion}) \
         -> Fixture neu erzeugen:\n  {REGEN_HINWEIS}\nEs gibt immer nur EINEN Champion; \
         Alt-Champions rotieren aus, und ihre Paritaets-Fixture verfaellt mit ihnen. \
         Der Hash des Vorgaengers wird NICHT weitergeschleppt."
    );
    let want_hex = f.get("hash").unwrap_or_else(|| {
        panic!("{path:?} hat keine 'hash'-Zeile -- Fixture neu erzeugen:\n  {REGEN_HINWEIS}")
    });
    let want = u64::from_str_radix(want_hex, 16)
        .unwrap_or_else(|e| panic!("{path:?}: 'hash'-Zeile {want_hex:?} ungueltig ({e})"));
    assert_eq!(
        hash, want,
        "Netz-Paritaet weicht ab (got={hash:016x} want={want:016x}, champion={champion}): \
         der Default-Netz-Spielpfad spielt nicht mehr dieselben Partien wie bei der \
         Fixture-Erzeugung. Vor jeder Anpassung pruefen, in dieser Reihenfolge: \
         (1) steht ein MOSAIC_*-Knopf in der Umgebung? Diese Fixture misst DEFAULT-\
         Verhalten (SearchConfig::from_env). (2) ist eine Engine-Aenderung gewollt \
         verhaltensaendernd? Dann Fixture bewusst neu erzeugen UND im Commit \
         begruenden. (3) sonst ist es ein echter Regressionsbefund -- Ursache klaeren, \
         BEVOR eine Messung weiterlaeuft (laufende Sweep-Arme waeren sonst ueber den \
         Wechsel hinweg nicht mehr vergleichbar)."
    );
}

/// Task #76 (Gepaartes Gating als Standard) -- Verifikat: `run_net_vs_net_arena`
/// seedet je Spiel GENAUSO deterministisch aus `seed + i·const` wie
/// `run_net_arena_match`/`run_arena_match` (siehe deren `play`-Closures,
/// dieselbe Formel `seed.wrapping_add((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))`).
/// Zwei komplett unabhängige Aufrufe mit demselben Seed UND denselben
/// Modellen (hier: dasselbe Netz gegen sich selbst) müssen daher
/// byte-identische Spielfolgen liefern -- Voraussetzung für das
/// gepaarte McNemar-Gating in `evaluations/paired_gating.py` (identische
/// Startbedingungen je Seed-Index über mehrere Prozessaufrufe/Arme hinweg).
#[test]
fn run_net_vs_net_arena_seeds_deterministically_like_run_net_arena_match() {
    let model_path = load_test_net_for_gating();
    let model_path = model_path.as_str();

    let seed = 13_579u64;
    let n_games = 3usize;
    let raw_a = run_net_vs_net_arena(
        model_path, model_path, 8, 8, n_games, seed, 1, crate::net_mcts::DEFAULT_C_PUCT,
        crate::net_mcts::DEFAULT_C_PUCT, false, None, SearchConfig::from_env(), SearchConfig::from_env(),
    )
        .expect("Arena-Lauf A sollte gelingen (Checkpoint existiert laut Vorab-Check)");
    let raw_b = run_net_vs_net_arena(
        model_path, model_path, 8, 8, n_games, seed, 1, crate::net_mcts::DEFAULT_C_PUCT,
        crate::net_mcts::DEFAULT_C_PUCT, false, None, SearchConfig::from_env(), SearchConfig::from_env(),
    )
        .expect("Arena-Lauf B sollte gelingen");
    assert_eq!(
        raw_a, raw_b,
        "run_net_vs_net_arena mit identischem Seed+Modellen muss byte-identische \
         Spielfolgen liefern (Determinismus-Voraussetzung fuers gepaarte Gating)"
    );

    // Zusaetzlich: dieselbe Seed-Ableitungs-Formel wie run_net_arena_match
    // (indirekter Beleg -- ein einzelnes Spiel bei n_games=1 mit Seed S
    // muss IDENTISCH zum ersten Spiel eines n_games=3-Laufs mit Basis-Seed
    // S sein, weil beide `i=0` denselben abgeleiteten Seed ergeben).
    let raw_single = run_net_vs_net_arena(
        model_path, model_path, 8, 8, 1, seed, 1, crate::net_mcts::DEFAULT_C_PUCT,
        crate::net_mcts::DEFAULT_C_PUCT, false, None, SearchConfig::from_env(), SearchConfig::from_env(),
    )
        .expect("Einzelspiel-Lauf sollte gelingen");
    let games_a: Vec<Value> = serde_json::from_str(&raw_a).unwrap();
    let games_single: Vec<Value> = serde_json::from_str(&raw_single).unwrap();
    assert_eq!(
        games_a[0], games_single[0],
        "Spiel i=0 muss unabhaengig von n_games identisch sein (reine Funktion von seed+i)"
    );
}

/// Plattenkopf-Versuch (`PREREG_plate_head.md`, 2026-08-11) -- der
/// eigentliche Zweck des `seeds`-Arguments: mit einer EXPLIZITEN
/// Seed-Liste muss Partie `i` (a) exakt `seeds[i]` als `game_seed`
/// benutzen und (b) folglich die `scoring_tile_ids` tragen, die man aus
/// `StdRng::seed_from_u64(seeds[i])` -> `sample_valid_scoring_ids(3, ..)`
/// vorhersagt -- unabhaengig vom (hier absichtlich falschen) `n_games`-
/// Parameter, der bei gesetzter Liste ignoriert werden muss.
#[test]
fn run_net_arena_match_with_explicit_seeds_predicts_scoring_tiles() {
    // Nutzt bewusst NICHT `load_test_net_for_gating` (haengt an
    // `alphazero_v10_best.onnx`, das im aktuellen Modell-Bestand nicht
    // mehr vorhanden ist, siehe `pcr_full_prob_gates_...`-Test weiter
    // unten fuer denselben Workaround) -- `champion.txt` verweist lokal
    // auf `engine_test.onnx` (ex v21_2d_brierbest, seit 2026-09-06), das existiert.
    let model_path = crate::net::test_model_path("engine_test.onnx");
    let model_path = model_path.to_str().unwrap();
    if let Err(e) = Net::load_auto(model_path) {
        panic!(
            "{model_path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        );
    }

    // Seeds, die absichtlich NICHT in einer i*const-Formel zueinander
    // stehen -- genau der Fall, den die Plattenkopf-Auswahl braucht
    // (vorausgewaehlte, nicht-fortlaufende Seeds).
    let seeds: Vec<u64> = vec![7, 4242, 999_999, 13];
    let expected_ids: Vec<Vec<usize>> = seeds
        .iter()
        .map(|&s| {
            let mut rng = StdRng::seed_from_u64(s);
            sample_valid_scoring_ids(3, &mut rng)
        })
        .collect();

    // n_games=99 ist absichtlich falsch und muss ignoriert werden.
    let raw = run_net_arena_match(
        model_path, 8, 8, 99, 0, 1, crate::mcts::DEFAULT_C,
        crate::net_mcts::DEFAULT_C_PUCT, false, Some(seeds.clone()), SearchConfig::from_env(),
    )
    .expect("Arena-Lauf mit expliziter Seed-Liste sollte gelingen");
    let games: Vec<Value> = serde_json::from_str(&raw).unwrap();

    assert_eq!(
        games.len(),
        seeds.len(),
        "n_games muss aus der Seed-Listenlaenge folgen, nicht aus dem n_games-Parameter"
    );
    for (i, g) in games.iter().enumerate() {
        let ids: Vec<usize> = g["scoring_tile_ids"]
            .as_array()
            .unwrap_or_else(|| panic!("Partie {i}: scoring_tile_ids fehlt"))
            .iter()
            .map(|v| v.as_u64().unwrap() as usize)
            .collect();
        assert_eq!(
            ids, expected_ids[i],
            "Partie {i} (Seed {}): scoring_tile_ids muessen die aus dem \
             expliziten Seed vorhergesagten Platten tragen",
            seeds[i]
        );
    }

    // Und dieselbe Liste ueber run_net_vs_net_arena (denselben Pfad
    // benutzt run_net_vs_net_arena_match auf der Python-Seite) -- gleiche
    // Erwartung, damit AUFTRAG 1 fuer beide Arena-Funktionen belegt ist.
    let raw_vs = run_net_vs_net_arena(
        model_path, model_path, 8, 8, 99, 0, 1,
        crate::net_mcts::DEFAULT_C_PUCT, crate::net_mcts::DEFAULT_C_PUCT, false,
        Some(seeds.clone()), SearchConfig::from_env(), SearchConfig::from_env(),
    )
    .expect("Netz-vs-Netz-Lauf mit expliziter Seed-Liste sollte gelingen");
    let games_vs: Vec<Value> = serde_json::from_str(&raw_vs).unwrap();
    assert_eq!(games_vs.len(), seeds.len());
    for (i, g) in games_vs.iter().enumerate() {
        let ids: Vec<usize> = g["scoring_tile_ids"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap() as usize)
            .collect();
        assert_eq!(ids, expected_ids[i], "run_net_vs_net_arena, Partie {i}");
    }
}

/// PREREG_search_rng_split.md §5, DER entscheidende Test: Suchvolumen darf
/// den Versorgungsstrom nicht mehr beruehren.
///
/// WICHTIG, zwei Korrekturen gegenueber der ersten Fassung (REGEL 0 --
/// Analyse statt Basislinie verschoben, beide empirisch am Code geprueft):
///
/// 1) "dieselbe Partie mit sims=1 und sims=400 spielen" kann NICHT
///    heissen, dass beide Laeufe auch dieselbe ZUGWAHL treffen -- eine
///    staerkere Suche trifft im Allgemeinen ANDERE Entscheidungen, und
///    unterschiedliche Zuege fuehren -- unabhaengig von jedem RNG-Bug --
///    zu unterschiedlichen Strafleisten-/Turm-Inhalten und damit zu einer
///    ECHT unterschiedlichen Beutel-Zusammensetzung nach der naechsten
///    Neumischung. Das waere kein RNG-Fund, nur Spiel-Varianz. Deshalb
///    sind die ECHTEN Zuege hier bewusst sims-UNABHAENGIG fixiert
///    (`actions[0]`) -- die Spielbahn ist dadurch per Konstruktion
///    IDENTISCH zwischen beiden Laeufen. Eine "Schatten-Suche" laeuft
///    ZUSAETZLICH an jeder echten Mehr-Aktionen-Entscheidung, ihr Ergebnis
///    wird VERWORFEN -- sie beeinflusst also nie die Zugwahl, sondern uebt
///    exakt den RNG-verbrauchenden Code-Pfad aus.
///
/// 2) Die Schatten-Suche muss die HEURISTIK sein (`mcts::search_drafting_action`),
///    NICHT die Netz-Gumbel-Suche: am Code nachgeprueft
///    (`net_mcts.rs::sample_gumbel`, root-einmalig ueber die Aktionsmenge;
///    `determinize_hidden_information`, ebenfalls einmalig pro Suche) zieht
///    die Gumbel-Suche eine von `sims` UNABHAENGIGE, feste Anzahl RNG-Werte
///    -- ein erster Testlauf mit der Netz-Suche als Schatten zeigte deshalb
///    KEINE Abweichung, selbst wenn die Schatten-Suche bewusst wieder den
///    GETEILTEN Partie-RNG bekam (Gegenprobe, siehe Commit-Historie) --
///    kein Fund, nur die falsche Sonde. `mcts.rs`s Heuristik-MCTS dagegen
///    zieht PRO SIMULATION mindestens einen `rng.random_range`-Aufruf
///    (Widening-Tie-Break, `expand_and_backprop`) plus `rank_actions_cheap`s
///    `moves.shuffle(rng)` je neu erzeugtem Tiefe->1-Knoten -- ECHT
///    proportional zu `sims`, exakt der in Prereg §1 beschriebene
///    Mechanismus. Gegenprobe unten (`#[ignore]`-freier Vorlauf beim Bau
///    dieses Tests, nicht dauerhaft verankert): mit dem GETEILTEN
///    Partie-RNG statt `search_rng` schlägt dieser Test fehl.
///
/// Bei wirksamem Schnitt muss die -- durch die fixierten Zuege bereits
/// garantiert gleiche -- Fabrikfolge exakt gleich bleiben, GLEICH WELCHES
/// `sims` die heuristische Schatten-Suche bekommt.
#[test]
fn shadow_search_volume_does_not_shift_factory_supply_stream() {
    // Snapshot je Runden-Uebergang: (round_number, alle sun_tiles der
    // kleinen Fabriken + der grossen Fabrik) -- die "Fabrikinhalte je
    // Runde" aus Prereg §5.
    fn drive_and_capture(shadow_sims: u32, game_seed: u64) -> Vec<(u32, Vec<Vec<TileColor>>)> {
        let mut rng = StdRng::seed_from_u64(game_seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let names = ["A".to_string(), "B".to_string()];
        let mut game = Game::start(names, 0, ids, &mut rng);
        let mut snapshots: Vec<(u32, Vec<Vec<TileColor>>)> = Vec::new();
        let mut last_captured_round: Option<u32> = None;
        let mut steps: u32 = 0;
        let mut guard = 0u32;
        loop {
            guard += 1;
            if guard > 20_000 {
                break;
            }
            match game.state.phase {
                Phase::StartPlacement | Phase::Drafting => {
                    if game.state.players.iter().any(|p| p.start_tile_pending) {
                        let first = game.state.current_player;
                        let non_starter = 1 - first;
                        let pi = if game.state.players[non_starter].start_tile_pending {
                            non_starter
                        } else if game.state.players[first].start_tile_pending {
                            first
                        } else {
                            break;
                        };
                        match choose_start_placement(&game.state, pi) {
                            Some((tid, r, c2, rot)) => {
                                let _ = apply_start_placement(&mut game.state, pi, tid, r, c2, rot);
                            }
                            None => break,
                        }
                        steps += 1;
                    } else if game.state.phase == Phase::Drafting {
                        if last_captured_round != Some(game.state.round_number) {
                            let mut snap: Vec<Vec<TileColor>> =
                                game.state.factories.iter().map(|f| f.sun_tiles.clone()).collect();
                            snap.push(game.state.large_factory.sun_tiles.clone());
                            snapshots.push((game.state.round_number, snap));
                            last_captured_round = Some(game.state.round_number);
                        }
                        let actions = drafting_actions(&game.state);
                        // Schatten-Suche: Ergebnis wird VERWORFEN, nur der
                        // RNG-Verbrauch des Suchpfads wird hier geprueft --
                        // exakt derselbe isolierte Such-RNG wie in der
                        // Produktion (`derive_search_seed`), siehe
                        // Funktionskommentar oben.
                        if actions.len() > 1 {
                            let mut search_rng = StdRng::seed_from_u64(
                                crate::net_mcts::derive_search_seed(game_seed, steps as u64),
                            );
                            let s = dynamic_sims(shadow_sims, actions.len());
                            let _ = search_drafting_action(&game.state, s, SELF_PLAY_C, &mut search_rng);
                        }
                        // Echter Zug: FIX, sims-unabhaengig -- garantiert
                        // identische Spielbahn zwischen beiden Laeufen.
                        let chosen = actions[0].clone();
                        game.apply_drafting(&chosen)
                            .unwrap_or_else(|e| panic!("apply_drafting fehlgeschlagen: {e}"));
                        steps += 1;
                    } else {
                        break;
                    }
                }
                Phase::Tiling => {
                    let pi = game.state.current_player;
                    match resolve_tiling_step(&game.state, pi, None) {
                        TilingStep::Place(ta) => {
                            let _ = game.apply_single_tiling(pi, &ta);
                        }
                        TilingStep::Chips { row, chips } => {
                            apply_bonus_chips_with(&mut game.state.players[pi], row, &chips);
                        }
                        TilingStep::End => {
                            let _ = game.apply_tiling(&TilingMove::EndTiling { player: pi }, &mut rng);
                        }
                    }
                    steps += 1;
                }
                _ => break,
            }
        }
        snapshots
    }

    let game_seed = 20260813u64;
    let snaps_1 = drive_and_capture(1, game_seed);
    let snaps_400 = drive_and_capture(400, game_seed);

    assert!(!snaps_1.is_empty(), "kein einziger Rundenwechsel erfasst -- Test taugt so nichts");
    assert_eq!(
        snaps_1.len(),
        snaps_400.len(),
        "unterschiedliche Anzahl Rundenwechsel zwischen Schatten-sims=1 und =400"
    );
    for (a, b) in snaps_1.iter().zip(snaps_400.iter()) {
        assert_eq!(
            a, b,
            "Fabrikinhalte weichen zwischen Schatten-sims=1 und =400 ab -- \
             der Such-RNG-Schnitt (PREREG_search_rng_split.md) ist nicht wirksam"
        );
    }
}

/// PREREG_search_rng_split.md Punkt 7 (Async-Gate-B-Nachprobe):
/// Nachstellung des `wt_async`-Befunds `play_net_self_play_game_sync_only_
/// repeatability` HIER im Hauptbaum (jener Test existiert nur im
/// Worktree, siehe `PREREG_async_search.md` Abschnitt 10 -- Zitat: "Sync
/// weicht von sich selbst ab" wegen des GETEILTEN RNG-Stroms
/// zwischen Suche/Simulation und dem echten Spiel, PLUS separat einer
/// Wall-Clock-Komponente in `round_transition_deep.rs` (Task #71), die
/// dieser Schnitt NICHT behebt und nicht soll).
///
/// `play_net_self_play_game` zweimal REIN SYNCHRON (kein Async-Code, kein
/// Sammel-Faden) mit IDENTISCHEM Seed/Config aufgerufen. Zwei Vergleiche,
/// genau wie im Worktree-Befund:
/// - VOLL (alle Felder inkl. `round_transition_value`/`bootstrap_value`):
///   kann weiterhin abweichen -- das waere die separate, bekannte
///   Wall-Clock-Komponente (Task #71), NICHT dieser Schnitt.
/// - SPIELGESCHEHEN (dieselben Records, `round_transition_value`/
///   `bootstrap_value` vor dem Vergleich entfernt): MUSS nach diesem
/// Schnitt 0 Abweichungen zeigen -- genau das war die im Worktree-Befund
/// benannte Erwartung, sofern der geteilte RNG-Strom die Ursache war.
///
/// `#[ignore]`: teuer (volle Partien, `record_rtv=true` -- die teuerste
/// Self-Play-Konfiguration) UND haengt an einem lokalen Modell-Checkpoint
/// -- gleiche Praezedenz wie die `gate_b_*`-Tests im Worktree.
#[test]
#[ignore]
fn sync_only_repeatability_after_rng_split() {
    let model_path = crate::net::test_model_path("engine_test.onnx");
    let model_path = model_path.to_str().unwrap();
    let net = Net::load_auto(model_path).unwrap_or_else(|e| panic!(
        "{model_path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
    ));

    fn play(net: &Net, seed: u64) -> Vec<Value> {
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let names = ["Netz".to_string(), "Netz".to_string()];
        let (records, _excursion, _deviated) = play_net_self_play_game(
            net, 60, crate::net_mcts::DEFAULT_C_PUCT, ids, names, 0, "gate_b_repro", &mut rng,
            true, false, true, None, None, 0, seed, None, crate::net_mcts::SearchConfig::from_env(),
            false,
        );
        records
    }

    // Spielgeschehen-Teilmenge: additive Trainingsziele ohne Rueckwirkung
    // auf den gespielten Zug entfernt (siehe Funktionskommentar).
    fn strip_labels(records: &[Value]) -> Vec<Value> {
        records
            .iter()
            .map(|r| {
                let mut m = r.as_object().cloned().unwrap_or_default();
                m.remove("round_transition_value");
                m.remove("bootstrap_value");
                Value::Object(m)
            })
            .collect()
    }

    let n_repeats = 4usize;
    let seed = 424242u64;
    let mut full_mismatches = 0usize;
    let mut spielgeschehen_mismatches = 0usize;
    for i in 0..n_repeats {
        let a = play(&net, seed);
        let b = play(&net, seed);
        if a != b {
            full_mismatches += 1;
        }
        if strip_labels(&a) != strip_labels(&b) {
            spielgeschehen_mismatches += 1;
            eprintln!("  Wiederholung {i}: SPIELGESCHEHEN weicht ab (nicht nur Label-Felder)");
        }
    }
    eprintln!(
        "sync_only_repeatability_after_rng_split: {spielgeschehen_mismatches}/{n_repeats} \
         Spielgeschehen-Abweichungen, {full_mismatches}/{n_repeats} volle Abweichungen \
         (letztere duerfen an der bekannten Wall-Clock-Komponente/Task #71 haengen)."
    );
    assert_eq!(
        spielgeschehen_mismatches, 0,
        "Sync-gegen-sich-selbst weicht im SPIELGESCHEHEN ab -- der Such-RNG-Schnitt \
         (PREREG_search_rng_split.md) behebt die im wt_async-Befund dokumentierte \
         Instabilitaet nicht (oder nicht vollstaendig)"
    );
}

/// Task #88 (Hybrid-Suche, kausaler Kopf-Test) -- End-zu-End-Paritaetstest
/// auf Ebene der tatsaechlich fuers 2x2-Design genutzten Arena-Funktion:
/// `run_net_vs_net_arena_hybrid` mit `policy_a_path == value_a_path` (die
/// Kontrollzelle, A=B) SOLLTE byte-identische Spielfolgen liefern wie
/// `run_net_vs_net_arena` mit denselben Modellen/Sims/Seed -- ergaenzt den
/// tieferen `net_mcts::hybrid_search_with_equal_nets_matches_plain_search`-
/// Test (dort: Baum-/Politik-Ebene) um den vollen Spielverlauf inkl.
/// Tiling/Scoring. `value_a_path == policy_a_path` (identischer String)
/// laesst `run_net_vs_net_arena_hybrid` intern EINMAL laden und dieselbe
/// `Arc<Net>`-Referenz fuer beide nutzen (siehe dortiger Kommentar) --
/// genau der `same_net`-Kurzschluss, den `make_node` fuer Byte-Identitaet
/// braucht.
///
/// IGNORIERT (gefunden 2026-08-13, beim Gating-Test-Fix Task 1): dieser
/// Test lief nie wirklich -- `load_test_net_for_gating` zeigte bis eben
/// auf das geloeschte `alphazero_v10_best.onnx` und der Test kehrte davor
/// still zurueck (leer-gruen). Mit dem echten Champion-Pfad FEHLSCHLAEGT
/// die Zusicherung real: `play_net_vs_net_hybrid_game`s Tiling-Zweig
/// (`self_play.rs`, `Phase::Tiling`-Arm dieser Funktion) ruft
/// `resolve_tiling_step(&game.state, pi, None)` UNBEDINGT fuer beide
/// Bretter -- der eigene Kommentar dort ("Task #20 bewusst NICHT
/// verdrahtet ... nicht Teil des benannten Aufgabenumfangs") dokumentiert
/// das als Absicht. `play_net_vs_net_game` (die Nicht-Hybrid-Gegenseite)
/// ruft dagegen `resolve_tiling_step(&game.state, pi, Some(tiling_net))`
/// -- Netz-gefuehrtes Tiling. Byte-Identitaet kann bei dieser Divergenz
/// grundsaetzlich nicht gelten, auch nicht in der A=B-Kontrollzelle.
/// Schliessen der Luecke ist eine eigene Entscheidung (welches Netz
/// fuehrt das Tiling der Hybrid-Seite -- Policy oder Value?) und nicht
/// Teil dieses Fixes; hier nur die Falsch-Annahme sichtbar gemacht statt
/// stillschweigend rot/gruen zu lassen (REGEL 0).
#[ignore = "Praemisse falsch: Tiling-Phase in play_net_vs_net_hybrid_game \
            nutzt bewusst KEIN Netz (Task #20 nicht verdrahtet, self_play.rs \
            Phase::Tiling-Arm), play_net_vs_net_game dagegen schon -- \
            Byte-Identitaet zu run_net_vs_net_arena kann deshalb nicht \
            gelten. Kein stiller Skip: Grund hier dokumentiert statt im \
            Testkoerper versteckt."]
#[test]
fn run_net_vs_net_arena_hybrid_with_equal_models_matches_plain_arena() {
    let model_path = load_test_net_for_gating();
    let model_path = model_path.as_str();

    let seed = 24_680u64;
    let n_games = 3usize;
    let plain = run_net_vs_net_arena(
        model_path, model_path, 8, 8, n_games, seed, 1,
        crate::net_mcts::DEFAULT_C_PUCT, crate::net_mcts::DEFAULT_C_PUCT, false, None,
        SearchConfig::from_env(), SearchConfig::from_env(),
    )
    .expect("Plain-Arena-Lauf sollte gelingen (Checkpoint existiert laut Vorab-Check)");
    let hybrid = run_net_vs_net_arena_hybrid(
        model_path, model_path, model_path, 0, 8, 8, n_games, seed, 1,
        crate::net_mcts::DEFAULT_C_PUCT, crate::net_mcts::DEFAULT_C_PUCT,
    )
    .expect("Hybrid-Arena-Lauf (A=B, hybrid_board=0) sollte gelingen");
    assert_eq!(
        plain, hybrid,
        "run_net_vs_net_arena_hybrid mit hybrid_policy==hybrid_value==plain_model muss \
         byte-identisch zu run_net_vs_net_arena sein (A=B-Kontrollzelle des 2x2-Designs)"
    );

    // Auch bei vertauschtem `hybrid_board` (1 statt 0) bleibt die
    // A=B-Kontrollzelle byte-identisch -- alle drei Modellpfade sind
    // gleich, der `same_net`-Kurzschluss greift unabhaengig davon,
    // welches Brett die (degenerierte) Hybrid-Suche nutzt.
    let hybrid_swapped = run_net_vs_net_arena_hybrid(
        model_path, model_path, model_path, 1, 8, 8, n_games, seed, 1,
        crate::net_mcts::DEFAULT_C_PUCT, crate::net_mcts::DEFAULT_C_PUCT,
    )
    .expect("Hybrid-Arena-Lauf (A=B, hybrid_board=1) sollte gelingen");
    assert_eq!(
        plain, hybrid_swapped,
        "run_net_vs_net_arena_hybrid mit hybrid_board=1 muss bei A=B ebenfalls \
         byte-identisch zu run_net_vs_net_arena sein"
    );
}

/// Task #14 (PCR) -- isolierter Unit-Test fuer den Muenzwurf-Entscheid
/// selbst, OHNE volles Self-Play-Spiel (dessen `round_transition_deep`-
/// Stichproben wall-clock-Deadlines nutzen, siehe `pcr_decide_full`-Doku
/// -- ein voller Spiellauf ist deshalb grundsaetzlich NICHT
/// lauflaengen-/byte-deterministisch, unabhaengig von PCR). Diese
/// Funktion dagegen ist eine reine, RNG-basierte Funktion -- hier IST
/// Byte-Determinismus garantiert und wird geprueft.
#[test]
fn pcr_decide_full_none_when_pcr_off_and_consumes_no_rng() {
    let mut rng = StdRng::seed_from_u64(1);
    let mut rng_control = StdRng::seed_from_u64(1);
    assert_eq!(pcr_decide_full(None, 5, &mut rng), None);
    // Kanarien-Ziehung: wenn `pcr_decide_full` bei PCR AUS `rng` NICHT
    // beruehrt hat, muss `rng` danach exakt im selben Zustand sein wie
    // ein identisch geseedeter Kontroll-RNG, der ueberhaupt nicht
    // aufgerufen wurde.
    let a: f64 = rng.random();
    let b: f64 = rng_control.random();
    assert_eq!(a, b, "PCR aus darf keinen RNG-Wert verbrauchen (sonst verschiebt es moon_order_target/weighted_index)");
}

#[test]
fn pcr_decide_full_single_action_is_always_full_without_rng_draw() {
    let mut rng = StdRng::seed_from_u64(7);
    let mut rng_control = StdRng::seed_from_u64(7);
    // p=0.0 wuerde bei einem ECHTEN Entscheid immer "cheap" ergeben --
    // bei nur 1 legaler Aktion (kein echter Entscheid) trotzdem "voll".
    assert_eq!(pcr_decide_full(Some(0.0), 1, &mut rng), Some(true));
    let a: f64 = rng.random();
    let b: f64 = rng_control.random();
    assert_eq!(a, b, "Ein-Aktion-Kurzschluss darf ebenfalls keinen RNG-Wert verbrauchen");
}

#[test]
fn pcr_decide_full_extremes_are_deterministic_over_many_draws() {
    let mut rng = StdRng::seed_from_u64(99);
    for _ in 0..20 {
        assert_eq!(pcr_decide_full(Some(1.0), 5, &mut rng), Some(true));
    }
    let mut rng2 = StdRng::seed_from_u64(99);
    for _ in 0..20 {
        assert_eq!(pcr_decide_full(Some(0.0), 5, &mut rng2), Some(false));
    }
}

#[test]
fn pcr_decide_full_matches_target_probability_over_many_draws() {
    let mut rng = StdRng::seed_from_u64(2024);
    let n = 20_000;
    let full_count = (0..n).filter(|_| pcr_decide_full(Some(0.25), 5, &mut rng) == Some(true)).count();
    let frac = full_count as f64 / n as f64;
    assert!(
        (frac - 0.25).abs() < 0.02,
        "beobachtete Vollsuche-Quote {frac} weicht bei n={n} zu stark von p=0.25 ab"
    );
}

/// Task #14 (Playout-Cap-Randomization) -- Verhaltenstest direkt auf
/// `run_net_self_play`-Ebene (kein Python noetig fuer diesen Rauchtest).
/// Deckt NICHT Byte-Determinismus ab (siehe `pcr_decide_full`-Tests oben
/// fuer die deterministische Muenzwurf-Logik selbst -- ein volles
/// Self-Play-Spiel ist wegen `round_transition_deep`s wall-clock-
/// Deadlines grundsaetzlich nicht lauflaengendeterministisch, auch OHNE
/// PCR), sondern die additive JSON-Struktur:
/// 1) `pcr_full_prob=None` (Default): kein `policy_target_valid`-Feld im
///    JSON (additiv -- Vor-PCR-Format bleibt strukturell unveraendert).
/// 2) `pcr_full_prob=Some(1.0)` (Muenzwurf faellt IMMER auf voll): jeder
///    echte Entscheid (>1 legale Aktion) bekommt `policy_target_valid=true`
///    UND `root_q`.
/// 3) `pcr_full_prob=Some(0.0)` (Muenzwurf faellt IMMER auf cheap): jeder
///    echte Entscheid bekommt `policy_target_valid=false`, UND `root_q`
///    bleibt trotzdem vorhanden (jede Suche -- voll oder cheap -- hat eine
///    Wurzel). Frueherer Stand hier haette nur "mindestens ein Record"
///    behauptet (vermeintliche ~20%-Root-Q-Luecke) -- diese Behauptung
///    beruhte auf einem Messfehler in einem Ad-hoc-Diagnoseskript, das
///    `tiling_step`-Records (kein `root_q` BY DESIGN) faelschlich
///    mitzaehlte, siehe `play_net_self_play_game`s Root-Q-Kommentar. Nach
///    Korrektur der Messung war die Abdeckung schon vor jeder
///    Code-Aenderung 100% -- die Zusicherung hier ist entsprechend jetzt
///    wieder die strenge ("JEDER", nicht nur "mindestens einer").
#[test]
fn pcr_full_prob_gates_policy_target_valid_and_stays_off_by_default() {
    // Fixture-Historie: v10_best (weg seit NUM_ACTIONS-Wechsel) ->
    // v18_best (inzwischen ebenfalls aus dem Bestand gefallen) -- der Test
    // lief dadurch bis 2026-08-15 still leer-gruen. Jetzt: amtierender
    // Champion, und unten harter Fehler statt Skip.
    let model_path = crate::net::test_model_path("engine_test.onnx");
    let model_path = model_path.to_str().unwrap();
    if let Err(e) = Net::load_auto(model_path) {
        panic!(
            "{model_path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        );
    }

    let seed = 42_042u64;
    // n_games=1 (statt mehr) haelt die Testlaufzeit im Rahmen -- jedes
    // Spiel durchlaeuft `round_transition_deep`s wall-clock-budgetierte
    // Stichproben (mehrere Sekunden je Rundenuebergang), das dominiert
    // die Laufzeit weit staerker als `base_sims`. Fuer die geprueften
    // Struktur-Eigenschaften (Feld vorhanden/fehlt, Wert stimmt) reicht
    // ein einzelnes vollstaendiges Spiel je Variante.
    let n_games = 1usize;
    let base_sims = 40u32; // klein fuers Testtempo -- Sims-Skalierung selbst ist bereits separat getestet (gumbel_top_m_for_budget_*)

    // (1) PCR AUS -- Default (pcr_full_prob=None): kein neues Feld.
    let off_a = run_net_self_play(
        model_path, n_games, base_sims, crate::net_mcts::DEFAULT_C_PUCT, seed, 1, "pcrtest", true, false,
        false, None, None, None, 150, None, 0, SearchConfig::from_env(),
    )
    .expect("PCR-AUS-Lauf sollte gelingen (Checkpoint existiert laut Vorab-Check)");
    let off_games: Vec<Value> = serde_json::from_str(&off_a).unwrap();
    for step in &off_games {
        if let Some(obj) = step.as_object() {
            assert!(
                !obj.contains_key("policy_target_valid"),
                "PCR AUS (pcr_full_prob=None) darf kein policy_target_valid-Feld erzeugen"
            );
        }
    }

    // (2) PCR AN, p=1.0 -- Muenzwurf faellt IMMER auf "voll". JEDER ECHTE
    // Mehr-Aktionen-Entscheid (>1 legale Aktion) muss sowohl
    // `policy_target_valid=true` ALS AUCH `root_q` tragen. WICHTIG: der
    // Ein-Aktion-Kurzschluss setzt `policy_target_valid` ebenfalls auf
    // `true` (siehe `pcr_decide_full`: `n_actions<=1` -> `Some(true)`
    // OHNE Suche), traegt aber NIE `root_q` (by design, keine Suche) --
    // `policy_target_valid==true` ALLEIN ist daher NICHT gleichbedeutend
    // mit "echte Suche fand statt"; erst zusammen mit
    // `valid_actions.len() > 1` ist es das (identische Bedingung wie
    // `pcr_decide_full`s eigener Kurzschluss-Check). Ohne dieses Filter
    // schlaegt die root_q-Zusicherung faelschlich auf Ein-Aktion-
    // Kurzschluss-Records fehl (live beobachtet, 2026-08-02).
    let full = run_net_self_play(
        model_path, n_games, base_sims, crate::net_mcts::DEFAULT_C_PUCT, seed, 1, "pcrtest", true, false,
        false, None, None, Some(1.0), 20, None, 0, SearchConfig::from_env(),
    )
    .expect("PCR p=1.0-Lauf sollte gelingen");
    let full_games: Vec<Value> = serde_json::from_str(&full).unwrap();
    let mut saw_full_decision = false;
    for step in &full_games {
        if let Some(obj) = step.as_object() {
            let n_valid = obj.get("valid_actions").and_then(|v| v.as_array()).map(|a| a.len()).unwrap_or(0);
            if let Some(v) = obj.get("policy_target_valid") {
                assert_eq!(v, &Value::Bool(true), "p=1.0 muss JEDEN echten Entscheid als voll markieren");
                if n_valid > 1 {
                    saw_full_decision = true;
                    assert!(
                        obj.contains_key("root_q"),
                        "JEDER echte (>1 Aktion) Voll-Suche-Record muss root_q tragen (Suche liefert immer eine Wurzel)"
                    );
                }
            }
        }
    }
    assert!(
        saw_full_decision,
        "Testlauf sollte mindestens einen echten Drafting-Entscheid (>1 legale Aktion) enthalten"
    );

    // (3) PCR AN, p=0.0 -- Muenzwurf faellt IMMER auf "cheap". `root_q`
    // ist auch bei einer Cheap-Suche vorhanden (jede Suche -- voll oder
    // cheap -- hat eine Wurzel, JEDER Record muss `root_q` tragen). KEIN
    // `n_valid>1`-Filter noetig wie bei (2): `policy_target_valid=false`
    // kann laut `pcr_decide_full` NIE vom Ein-Aktion-Kurzschluss kommen
    // (der mapped IMMER auf `Some(true)`, nie `Some(false)`) -- jedes
    // `false`-Record ist bereits garantiert ein echter Mehr-Aktionen-
    // Entscheid.
    let cheap = run_net_self_play(
        model_path, n_games, base_sims, crate::net_mcts::DEFAULT_C_PUCT, seed, 1, "pcrtest", true, false,
        false, None, None, Some(0.0), 20, None, 0, SearchConfig::from_env(),
    )
    .expect("PCR p=0.0-Lauf sollte gelingen");
    let cheap_games: Vec<Value> = serde_json::from_str(&cheap).unwrap();
    let mut saw_cheap_decision = false;
    for step in &cheap_games {
        if let Some(obj) = step.as_object() {
            if obj.get("policy_target_valid") == Some(&Value::Bool(false)) {
                saw_cheap_decision = true;
                assert!(
                    obj.contains_key("root_q"),
                    "JEDER Cheap-Suche-Record muss root_q tragen (auch eine Cheap-Suche hat eine Wurzel)"
                );
            }
        }
    }
    assert!(saw_cheap_decision, "Testlauf sollte mindestens eine Cheap-Suche (policy_target_valid=false) enthalten");
}

// ── Task #35: root_child_q-Logging (Ranking-Loss-Vorlauf) ───────────────

/// Isolierter Test des Gatings selbst (KEIN Self-Play-Spiel -- die
/// `net_mcts::set_root_child_q_logging_override_for_test`-Overrides
/// wirken thread-lokal und wuerden einen `run_net_self_play`-Aufruf mit
/// `num_threads=1` NICHT erreichen, weil der intern trotzdem ueber einen
/// frisch gebauten Rayon-Pool laeuft, siehe `run_net_self_play`s
/// `ThreadPoolBuilder::new().num_threads(num_threads).build()` -- der
/// Worker-Thread ist ein ANDERER als der Test-Thread, thread-lokale
/// Overrides vererben sich in Rust nicht zwischen Threads). Deshalb hier
/// direkt gegen `root_child_q_field` getestet, exakt der Funktion, die
/// die Spielschleife pro Record aufruft.
#[test]
fn root_child_q_field_respects_override_and_empty_input() {
    // (1) Leerer Kandidatensatz -> IMMER `None`, unabhaengig vom Override
    // (Ein-Aktion-Kurzschluss/Tiling/leerer Fallback duerfen das Feld nie
    // tragen, selbst wenn das Logging eingeschaltet ist).
    crate::net_mcts::set_root_child_q_logging_override_for_test(Some(true));
    assert_eq!(root_child_q_field(&[]), None, "leerer Kandidatensatz darf nie root_child_q erzeugen");

    // (2) Logging AUS -> `None`, auch bei nicht-leerem Kandidatensatz.
    crate::net_mcts::set_root_child_q_logging_override_for_test(Some(false));
    assert_eq!(
        root_child_q_field(&[0.3, 0.7, 0.5]),
        None,
        "MOSAIC_ROOT_CHILD_Q=0 (bzw. Override AUS) muss das Feld vollstaendig unterdruecken"
    );

    // (3) Logging AN (Default) -> Some(Array) mit exakt den Eingabewerten,
    // in derselben Reihenfolge (positionsbasiertes Zippen mit `policy` in
    // self_play.rs setzt das voraus).
    crate::net_mcts::set_root_child_q_logging_override_for_test(Some(true));
    let vals = [0.3, 0.7, 0.5];
    let field = root_child_q_field(&vals).expect("Logging AN + nicht-leer -> Feld muss vorhanden sein");
    assert_eq!(field, json!([0.3, 0.7, 0.5]));

    crate::net_mcts::set_root_child_q_logging_override_for_test(None);
}

/// End-zu-Ende-Rauchtest ueber ein echtes Self-Play-Spiel (Default-Pfad,
/// KEIN Override -- prueft damit den tatsaechlichen Produktions-Default
/// `MOSAIC_ROOT_CHILD_Q` unveraendert/unwahr, siehe
/// `net_mcts::root_child_q_logging_enabled_env`): das Gating-Kriterium
/// fuer `root_child_q` ist -- wie im PCR-Test oben fuer `root_q` selbst
/// -- die PRAESENZ von `root_q` (nicht `policy.len()>1`!): Runde 5 hat
/// zwar einen echten Mehr-Aktionen-Entscheid (`actions.len()>1`, geht
/// durch `net_drafting_policy`), aber `policy` kollabiert dort by design
/// (alphabeta liefert nur den EINEN optimalen Zug, siehe
/// `net_mcts::net_root_child_stats_and_policy`s Runde-5-Zweig) auf genau
/// 1 Eintrag -- `root_child_q` folgt dieser Laenge (1-elementig, kein
/// echtes Geschwisterpaar), ist aber trotzdem vorhanden, weil `root_q`
/// vorhanden ist. Echte MEHRERE Kandidaten (Runden 1-4, Gumbel-Baum)
/// werden separat geprueft (`saw_multi_sibling_decision`). Ein-Aktion-
/// Kurzschluesse UND Tiling-Schritte (kein `root_q`) muessen das Feld
/// dagegen NIE tragen.
#[test]
fn root_child_q_present_for_real_decisions_absent_for_shortcuts_and_tiling() {
    // Fixture bis 2026-08-15: v18_best (aus dem Bestand gefallen, Test lief
    // still leer-gruen) -- jetzt amtierender Champion + harter Fehler.
    let model_path = crate::net::test_model_path("engine_test.onnx");
    let model_path = model_path.to_str().unwrap();
    if let Err(e) = Net::load_auto(model_path) {
        panic!(
            "{model_path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        );
    }

    let seed = 35_035u64;
    let n_games = 1usize;
    let base_sims = 40u32;
    let out = run_net_self_play(
        model_path, n_games, base_sims, crate::net_mcts::DEFAULT_C_PUCT, seed, 1, "rootchildqtest", true,
        false, false, None, None, None, 150, None, 0, SearchConfig::from_env(),
    )
    .expect("Self-Play-Lauf sollte gelingen (Checkpoint existiert laut Vorab-Check)");
    let games: Vec<Value> = serde_json::from_str(&out).unwrap();

    let mut saw_real_decision = false;
    let mut saw_multi_sibling_decision = false;
    let mut saw_shortcut_or_tiling = false;
    for step in &games {
        let Some(obj) = step.as_object() else { continue };
        let has_root_q = obj.contains_key("root_q");
        let policy_len = obj.get("policy").and_then(|p| p.as_array()).map(|a| a.len()).unwrap_or(0);
        if has_root_q {
            saw_real_decision = true;
            if policy_len > 1 {
                saw_multi_sibling_decision = true;
            }
            let child_q = obj
                .get("root_child_q")
                .and_then(|v| v.as_array())
                .unwrap_or_else(|| panic!("Record mit root_q ohne root_child_q: {obj:?}"));
            assert_eq!(
                child_q.len(),
                policy_len,
                "root_child_q-Laenge ({}) muss policy-Laenge ({}) matchen",
                child_q.len(),
                policy_len
            );
            for v in child_q {
                let q = v.as_f64().expect("root_child_q-Eintrag muss eine Zahl sein");
                assert!(q.is_finite(), "root_child_q enthaelt Nicht-Zahl: {q}");
                assert!(
                    (-0.02..=1.02).contains(&q),
                    "root_child_q={q} ausserhalb des erwarteten [0,1]-Gewinnwahrscheinlichkeitsbereichs"
                );
            }
        } else {
            saw_shortcut_or_tiling = true;
            assert!(
                !obj.contains_key("root_child_q"),
                "Ein-Aktion-Kurzschluss-/Tiling-Record darf kein root_child_q tragen: {obj:?}"
            );
        }
    }
    assert!(saw_real_decision, "Testlauf sollte mindestens einen Record mit root_q enthalten");
    assert!(
        saw_multi_sibling_decision,
        "Testlauf sollte mindestens einen echten Mehr-KANDIDATEN-Entscheid (policy.len()>1, Runden 1-4) \
         enthalten -- sonst waere die Laengenpruefung nur gegen Runde-5s degenerierten 1-Element-Fall getestet"
    );
    assert!(
        saw_shortcut_or_tiling,
        "Testlauf sollte mindestens einen Kurzschluss-/Tiling-Record enthalten"
    );
}

// ── τ-Annealing (PREREG_search_path_remeasurements.md, Messung 3) ───────────

/// Isolierter Test von [`argmax_index`] selbst (KEIN Suchbaum/Self-Play-
/// Spiel noetig -- reine Funktion): gegebene Verteilung -> deterministisch
/// der Index des groessten Eintrags.
#[test]
fn argmax_index_picks_largest_entry() {
    // Eindeutiges Maximum in der Mitte.
    assert_eq!(argmax_index(&[0.1, 0.7, 0.2]), 1);
    // Maximum am Anfang bzw. am Ende.
    assert_eq!(argmax_index(&[5.0, 1.0, 2.0]), 0);
    assert_eq!(argmax_index(&[1.0, 2.0, 9.0]), 2);
    // Gleichstand -> deterministisch der ERSTE Eintrag (nicht der letzte).
    assert_eq!(argmax_index(&[3.0, 3.0, 1.0]), 0);
    assert_eq!(argmax_index(&[0.0, 4.0, 4.0, 4.0]), 1);
    // Einzelner Eintrag.
    assert_eq!(argmax_index(&[42.0]), 0);
    // Realistische Besuchszahlen (visits als f64, wie in
    // `net_drafting_policy`s `weights`).
    assert_eq!(argmax_index(&[12.0, 340.0, 48.0, 0.0]), 1);
}

/// par.5e1, Modus 1 des tau-Stichentscheids (reine Funktion, kein Netz):
/// Besuche entscheiden, bei Gleichstand das hoehere Q; bei vollem
/// Gleichstand der LETZTE Eintrag (wie der `deterministic`-Zweig). Leer -> 0.
#[test]
fn tau_tiebreak_mode1_breaks_visit_ties_by_q() {
    let a = |i: usize| Action::BonusChip(crate::moves::TakeBonusChipMove { factory_id: i });
    let stats = vec![(a(0), 30, 0.40), (a(1), 30, 0.55), (a(2), 12, 0.90)];
    assert_eq!(argmax_index(&[30.0, 30.0, 12.0]), 0, "Bestand: erster Eintrag");
    assert_eq!(visits_then_q_index(&stats), 1, "Gleichstand der Besuche -> hoeheres Q");
    assert_eq!(tau_tiebreak_index(&stats, None, 1), 1);
    // Eindeutiges Besuchsmaximum schlaegt ein hoeheres Q mit weniger Besuchen.
    let stats = vec![(a(0), 31, 0.40), (a(1), 30, 0.55)];
    assert_eq!(tau_tiebreak_index(&stats, None, 1), 0);
    // Voller Gleichstand: der letzte Eintrag (Eigenschaft von max_by).
    let stats = vec![(a(0), 30, 0.5), (a(1), 30, 0.5)];
    assert_eq!(visits_then_q_index(&stats), 1);
    assert_eq!(visits_then_q_index(&[]), 0);
}

/// par.5e1, Modus 2: hoechstes Q unter den Halving-Ueberlebenden
/// (`visits > 0 && visits >= n_min`), Gleichstand mehr Besuche, dann der
/// fruehere Eintrag; ein Nicht-Ueberlebender mit hoeherem Q zaehlt nicht.
/// Ohne Wurzelstatistik oder ohne Ueberlebende Rueckfall auf Modus 1.
#[test]
fn tau_tiebreak_mode2_picks_best_q_among_survivors() {
    use crate::net_mcts::RootOwnStats;
    let a = |i: usize| Action::BonusChip(crate::moves::TakeBonusChipMove { factory_id: i });
    let stats = vec![(a(0), 26, 0.40), (a(1), 25, 0.60), (a(2), 12, 0.95), (a(3), 0, 0.0)];
    let own = RootOwnStats {
        children: vec![
            (a(0), 26, 0.40),
            (a(1), 25, 0.60),
            (a(2), 12, 0.95),
            (a(3), 0, 0.0),
        ],
        n_min: 25,
    };
    // a(2) hat das hoechste Q, ist aber kein Ueberlebender (12 < 25).
    assert_eq!(survivor_best_q_index(&stats, Some(&own)), Some(1));
    assert_eq!(tau_tiebreak_index(&stats, Some(&own), 2), 1);
    // Modus 1 auf denselben Daten: Besuche entscheiden.
    assert_eq!(tau_tiebreak_index(&stats, Some(&own), 1), 0);
    // Q-Gleichstand: mehr Besuche, dann der fruehere Eintrag.
    let own_tie = RootOwnStats {
        children: vec![(a(0), 25, 0.60), (a(1), 26, 0.60), (a(2), 26, 0.60)],
        n_min: 25,
    };
    let stats_tie = vec![(a(0), 25, 0.60), (a(1), 26, 0.60), (a(2), 26, 0.60)];
    assert_eq!(survivor_best_q_index(&stats_tie, Some(&own_tie)), Some(1));
    // Die Rueckgabe ist ein Index in `stats`, gesucht ueber die Aktion.
    let stats_perm = vec![(a(2), 26, 0.60), (a(0), 25, 0.60), (a(1), 26, 0.60)];
    assert_eq!(survivor_best_q_index(&stats_perm, Some(&own_tie)), Some(2));
    // Keine Ueberlebenden (n_min ueber allen Besuchen) -> Rueckfall Modus 1.
    let own_none = RootOwnStats { children: own.children.clone(), n_min: 99 };
    assert_eq!(survivor_best_q_index(&stats, Some(&own_none)), None);
    assert_eq!(tau_tiebreak_index(&stats, Some(&own_none), 2), 0);
    // Keine Wurzelstatistik (Runde-5-Loeser, Wald) -> Rueckfall Modus 1.
    assert_eq!(tau_tiebreak_index(&stats, None, 2), 0);
    // n_min 0 und unbesuchte Kinder: `visits > 0` schliesst sie aus.
    let own_zero = RootOwnStats { children: vec![(a(3), 0, 0.99), (a(0), 26, 0.40)], n_min: 0 };
    assert_eq!(survivor_best_q_index(&stats, Some(&own_zero)), Some(0));
}

/// Default-Paritaet (MOSAIC_TAU_ARGMAX_FROM_MOVE ungesetzt): der
/// τ-Annealing-`else if`-Zweig in `net_drafting_policy` darf NIEMALS
/// erreicht werden, unabhaengig von `move_number` -- die Env-Var wird in
/// der Testumgebung nicht gesetzt, `tau_argmax_from_move()` liefert daher
/// `None` (siehe auch die analoge Parity-Assertion in
/// `net_mcts::tests::env_knoepfe_defaults_sind_bestandsverhalten`).
/// Direkt gegen die Env-Var-Funktion getestet statt gegen ein komplettes
/// Self-Play-Spiel, weil Letzteres (round_transition_deep-Wallclock-
/// Deadlines) grundsaetzlich nicht lauflaengendeterministisch ist, siehe
/// `net_drafting_policy`-Kommentare weiter oben.
#[test]
fn tau_argmax_from_move_defaults_to_off_regardless_of_move_number() {
    assert_eq!(crate::net_mcts::tau_argmax_from_move(), None);
    // Exakt dieselbe Guard-Bedingung wie in `net_drafting_policy`s
    // `else if`-Zweig -- muss fuer JEDEN `move_number`-Wert `false`
    // bleiben, solange die Env-Var ungesetzt ist.
    for move_number in [0u64, 1, 29, 30, 31, 1000] {
        let triggers_argmax =
            crate::net_mcts::tau_argmax_from_move().is_some_and(|n| move_number as usize >= n);
        assert!(
            !triggers_argmax,
            "bei ungesetzter Env-Var muss der τ-Zweig fuer move_number={move_number} unerreichbar bleiben"
        );
    }
}

// ── Aktionsabhaengige Temperatur im Netz-Pfad (PREREG_v25_window.md par.14)

/// (1) Die Staffel `T(n)` selbst -- genau die Werte, die der
/// Heuristik-Pfad seit dem Port von `self_play.py:172` faehrt. Die
/// Stufenkanten sind mitgeprueft (streng groesser, nicht groesser-gleich):
/// an ihnen wuerde ein Tippfehler beim Zentralisieren sitzen.
#[test]
fn action_temp_for_matches_heuristic_staircase() {
    assert_eq!(action_temp_for(60), 0.7);
    assert_eq!(action_temp_for(20), 0.4);
    assert_eq!(action_temp_for(5), 0.15);
    assert_eq!(action_temp_for(51), 0.7);
    assert_eq!(action_temp_for(50), 0.4);
    assert_eq!(action_temp_for(16), 0.4);
    assert_eq!(action_temp_for(15), 0.15);
    assert_eq!(action_temp_for(1), 0.15);
}

/// (2) Knopf AUS = Bestandsverhalten: `action_temp_weights` liefert
/// `None`, der Aufrufer sampelt damit aus den UNVERAENDERTEN rohen
/// Besuchszahlen (Gleichheit auf f64, kein `powf`, keine neue Summe).
#[test]
fn action_temp_off_keeps_raw_visit_weights() {
    let visits: Vec<f64> = vec![37.0, 12.0, 5.0, 1.0, 0.0];
    assert!(action_temp_weights(&visits, visits.len(), 0).is_none());
    // Env-Var in der Testumgebung ungesetzt -> Knopf aus (gleiche
    // Parity-Assertion wie beim τ-Zweig oben).
    assert_eq!(crate::net_mcts::action_temp_mode(), 0);
    let mode = crate::net_mcts::action_temp_mode();
    // Exakt der Ausdruck aus `net_drafting_policy`s `else if let`:
    // `None` -> der Bestandszweig mit `weights`/`total`.
    let (play_weights, play_total) = match action_temp_weights(&visits, visits.len(), mode) {
        Some((w, s)) => (w, s),
        None => (visits.clone(), visits.iter().sum::<f64>()),
    };
    assert_eq!(play_weights, visits, "AUS darf die Gewichte nicht anfassen");
    assert_eq!(play_total, 55.0);
}

/// (3) Knopf AN und wenige Aktionen (`n <= 15`, also `T = 0,15`): der
/// meistbesuchte Zug bekommt RELATIV mehr Masse als bei rohen Besuchen.
/// Mitgeprueft: die milde Stufe (`n > 50`, `T = 0,7`) schaerft weniger,
/// die zurueckgegebene Summe ist die der TRANSFORMIERTEN Gewichte
/// (Vertrag von `weighted_index`), und der argmax bleibt derselbe --
/// deshalb ist die Temperatur im τ-Zweig wirkungslos.
#[test]
fn action_temp_on_sharpens_toward_most_visited_move() {
    let visits: Vec<f64> = vec![30.0, 10.0, 5.0];
    let raw_total: f64 = visits.iter().sum();
    let raw_share = visits[0] / raw_total;
    let (w, s) = action_temp_weights(&visits, visits.len(), 1).expect("Staffel");
    assert_eq!(w.len(), visits.len());
    let sharp_share = w[0] / s;
    assert!(sharp_share > raw_share, "Schaerfung erwartet: {sharp_share} > {raw_share}");
    let recomputed: f64 = w.iter().sum();
    assert_eq!(s, recomputed, "total muss die Summe der transformierten Gewichte sein");
    assert_eq!(argmax_index(&w), argmax_index(&visits));
    let (w_mild, s_mild) = action_temp_weights(&visits, 60, 1).expect("Staffel");
    let mild_share = w_mild[0] / s_mild;
    assert!(
        mild_share > raw_share && mild_share < sharp_share,
        "T=0,7 muss zwischen roh und T=0,15 liegen: {raw_share} < {mild_share} < {sharp_share}"
    );
}

/// (4) Der Getter parst seine Env-Variable und faellt bei Unsinn auf AUS
/// zurueck. Geprueft an der reinen Pruefstelle
/// `net_mcts::sanitize_action_temp`: der Getter selbst cached prozessweit
/// (OnceLock), zwei Werte im selben Testprozess sind ueber ihn nicht
/// pruefbar (gleiches Muster wie `sanitize_deviate_*`).
#[test]
fn action_temp_env_parsing_falls_back_to_off() {
    use crate::net_mcts::sanitize_action_temp;
    assert_eq!(sanitize_action_temp(0.0), Some(0));
    assert_eq!(sanitize_action_temp(1.0), Some(1));
    assert_eq!(sanitize_action_temp(2.0), Some(2));
    for junk in [0.5, 1.5, 3.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(sanitize_action_temp(junk), None, "{junk} ist kein gueltiger Knopfwert");
    }
    // Nicht als Zahl lesbare Werte fangen schon in `read_f64_env` ab
    // (Warnung + Default 0.0), und 0.0 ist AUS.
    assert_eq!(crate::net_mcts::action_temp_mode(), 0);
}

/// (5) Die GLATTE Form (`MOSAIC_ACTION_TEMP=2`, par.14d): die beiden Anker
/// treffen exakt, dazwischen steigt sie streng monoton, ausserhalb ist sie
/// gekappt. Die Zwischenwerte sind die in par.14d registrierte Tabelle --
/// wer die Konstanten verstellt, bricht hier auf, nicht erst in einer
/// Erzeugung ueber acht Stunden.
#[test]
fn action_temp_smooth_interpolates_between_registered_anchors() {
    assert!((action_temp_smooth(2) - 0.2).abs() < 1e-12, "unterer Anker");
    assert!((action_temp_smooth(72) - 0.8).abs() < 1e-12, "oberer Anker");
    // Kappung: unterhalb und oberhalb der Anker bleibt es bei den Grenzen.
    assert_eq!(action_temp_smooth(1), 0.2);
    assert_eq!(action_temp_smooth(0), 0.2, "total, auch fuer das unmoegliche n = 0");
    assert_eq!(action_temp_smooth(151), 0.8);
    // Die Tabelle aus par.14d (drei Nachkommastellen), Anker 2 und 72.
    for (n, want) in [(4usize, 0.316), (10, 0.469), (25, 0.623), (43, 0.714)] {
        let got = action_temp_smooth(n);
        assert!((got - want).abs() < 5e-4, "T({n}) = {got}, erwartet {want}");
    }
    // Streng monoton steigend im offenen Bereich.
    let mut prev = action_temp_smooth(2);
    for n in 3..=72 {
        let t = action_temp_smooth(n);
        assert!(t > prev, "T({n}) = {t} muss ueber T({}) = {prev} liegen", n - 1);
        prev = t;
    }
}

/// (6) Die beiden Modi sind VERSCHIEDEN, und zwar dort, wo die Masse
/// liegt: bei den 70 % der Entscheide mit hoechstens 15 Aktionen gibt die
/// Staffel 0,15, die glatte Form 0,20 bis 0,55. Der Test haelt fest, dass
/// Modus 2 dort WENIGER schaerft als Modus 1 -- also mehr exploriert --,
/// und dass beide denselben argmax lassen.
#[test]
fn action_temp_smooth_explores_more_than_staircase_where_mass_is() {
    let visits: Vec<f64> = vec![30.0, 10.0, 5.0];
    let n = 10; // der gemessene Median der Aktionszahl im Drafting
    let (w1, s1) = action_temp_weights(&visits, n, 1).expect("Staffel");
    let (w2, s2) = action_temp_weights(&visits, n, 2).expect("glatt");
    let share1 = w1[0] / s1;
    let share2 = w2[0] / s2;
    let raw_share = visits[0] / visits.iter().sum::<f64>();
    assert!(
        raw_share < share2 && share2 < share1,
        "glatt muss zwischen roh und Staffel liegen: {raw_share} < {share2} < {share1}"
    );
    assert_eq!(argmax_index(&w2), argmax_index(&visits));
    // Modus 0 bleibt AUS, auch neben den beiden anderen Modi.
    assert!(action_temp_weights(&visits, n, 0).is_none());
}

/// Provokations-Pflichttest 1 (`evaluations/PREREG_provocation.md`,
/// Abschnitt TESTS Punkt 1): ungesetzter Knopf (`Modus::Aus`) darf die
/// Aktionsmenge nie veraendern. Geprueft ueber ECHTE Spielverlaeufe
/// (mehrere Seeds, mehrere Runden) als Ergaenzung zu den adversarialen
/// Unit-Tests in `provocation.rs` (die exakte Identitaet auf
/// handgebauten Kandidatenlisten zeigen): `prune_moves` filtert nur
/// weg, fuegt nie hinzu (siehe dortige Doku) -- ein `Fest`-Lauf auf
/// GENAU DEMSELBEN, unveraenderten Zustand muss deshalb IMMER eine
/// Teilmenge des `Aus`-Laufs sein. Waere "Aus" faelschlich NICHT
/// identisch zum Bestand, wuerde diese Teilmengen-Eigenschaft irgendwann
/// verletzt.
#[test]
fn provocation_default_off_is_always_a_superset_over_seeds_and_rounds() {
    use crate::validation::generate_valid_moves;
    for seed in [101u64, 202, 303, 404, 505] {
        let column = (seed % 6) as usize;
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let mut game =
            Game::start([format!("A{seed}"), format!("B{seed}")], (seed % 2) as usize, ids, &mut rng);
        let start_round = game.state.round_number;
        let mut guard = 0u32;
        loop {
            guard += 1;
            if guard > 4000 || game.state.round_number > start_round + 2 {
                break; // mehrere Rundenuebergaenge abgedeckt, dann Testlaufzeit begrenzen.
            }
            crate::provocation::set_mode_override_for_test(Some(crate::provocation::Modus::Aus));
            match game.state.phase {
                Phase::StartPlacement | Phase::Drafting => {
                    if game.state.players.iter().any(|p| p.start_tile_pending) {
                        if start_placement_step(&mut game, &mut rng, None).is_none() {
                            break;
                        }
                    } else if game.state.phase == Phase::Drafting {
                        let aus = generate_valid_moves(&game.state);
                        crate::provocation::set_mode_override_for_test(Some(
                            crate::provocation::Modus::Fest(column),
                        ));
                        let fest = generate_valid_moves(&game.state);
                        assert!(
                            fest.iter().all(|m| aus.contains(m)),
                            "Seed {seed}, Runde {}: Fest-Ergebnis (Spalte {column}) muss Teilmenge \
                             des Aus-Ergebnisses sein -- sonst hat 'Aus' faelschlich mitbeschnitten",
                            game.state.round_number
                        );
                        crate::provocation::set_mode_override_for_test(Some(
                            crate::provocation::Modus::Aus,
                        ));
                        let actions = drafting_actions(&game.state);
                        if actions.is_empty() {
                            break;
                        }
                        let a = actions.choose(&mut rng).cloned().unwrap_or(Action::Pass);
                        game.apply_drafting(&a).expect("apply_drafting sollte hier erfolgreich sein");
                    } else {
                        break;
                    }
                }
                Phase::Tiling => {
                    tiling_step(&mut game, None, &mut rng);
                }
                _ => break,
            }
        }
    }
    crate::provocation::set_mode_override_for_test(None);
}

/// Provokations-Pflichttest 4 (`evaluations/PREREG_provocation.md`,
/// Abschnitt TESTS Punkt 4): eine vollstaendige Partie mit AKTIVER
/// Spalten-Provokation (hier `Modus::Fest`, ueber die GESAMTE Partie
/// gesetzt) muss `Phase::Final` erreichen -- kein Deadlock, keine Panik.
/// Reiner Heuristik-Zufallsrollout, gleiches Grundmuster wie
/// `tile_color_accounting_invariant_holds_throughout_random_games` oben.
#[test]
fn provocation_with_knob_set_reaches_final_phase_without_deadlock() {
    for (seed, column) in [(61u64, 0usize), (62, 2), (63, 5)] {
        crate::provocation::set_mode_override_for_test(Some(crate::provocation::Modus::Fest(column)));
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let mut game =
            Game::start([format!("A{seed}"), format!("B{seed}")], (seed % 2) as usize, ids, &mut rng);
        let mut guard = 0u32;
        loop {
            if game.state.phase == Phase::Final {
                break;
            }
            guard += 1;
            if guard > 6000 {
                break;
            }
            match game.state.phase {
                Phase::StartPlacement | Phase::Drafting => {
                    if game.state.players.iter().any(|p| p.start_tile_pending) {
                        if start_placement_step(&mut game, &mut rng, None).is_none() {
                            break;
                        }
                    } else if game.state.phase == Phase::Drafting {
                        let actions = drafting_actions(&game.state);
                        if actions.is_empty() {
                            break;
                        }
                        let a = actions.choose(&mut rng).cloned().unwrap_or(Action::Pass);
                        game.apply_drafting(&a).expect("apply_drafting sollte hier erfolgreich sein");
                    } else {
                        break;
                    }
                }
                Phase::Tiling => {
                    tiling_step(&mut game, None, &mut rng);
                }
                // `Phase::End` ist ein Zwischenhalt -- die Endwertung ist
                // ein separater expliziter Aufruf (`game.rs::
                // apply_end_scoring`, setzt danach `Phase::Final`), kein
                // Teil von Drafting/Tiling. Gleiches Muster wie
                // `play_one_game` und alle anderen Arena-Schleifen in
                // dieser Datei (`let _ = game.apply_end_scoring();`).
                Phase::End => {
                    let _ = game.apply_end_scoring();
                }
                _ => break,
            }
        }
        assert_eq!(
            game.state.phase,
            Phase::Final,
            "Seed {seed}, Spalte {column}: Partie mit aktiver Provokation muss Phase::Final \
             erreichen (kein Deadlock, guard={guard})"
        );
        crate::provocation::set_mode_override_for_test(None);
    }
}

// ── Baustein 1: MOSAIC_ASYM_VORZUG (PREREG_asymmetric_curriculum.md) ────

/// Default (Env-Var ungesetzt) muss Bestandsverhalten sein: kein
/// asymmetrischer Vorzug, `play_net_self_play_game` bleibt bei
/// `preference: true` beidseitig.
#[test]
fn asym_preference_active_defaults_to_off() {
    assert!(
        !asym_preference_active(),
        "MOSAIC_ASYM_VORZUG muss bei ungesetzter Env-Var aus sein (Bestandsverhalten)"
    );
}

/// par.3 verlangt zwei Eigenschaften der Seitenwahl: (a) DETERMINISTISCH
/// je Partie-Seed (dieselbe Partie -> dieselbe Zwangsseite bei jedem
/// Aufruf) und (b) ~50/50 ueber den Korpus verteilt. Beides hier direkt
/// an der reinen Funktion geprueft, ohne Env-Var/OnceLock (siehe
/// `net_mcts.rs`-Musterkommentar zu `apply_scoring_shaping_full`: ein
/// Test kann einen einmal gelesenen OnceLock-Cache nicht mehr umstellen).
#[test]
fn asym_preference_side_is_deterministic_and_approaches_50_50() {
    let n = 20_000u64;
    let mut side0 = 0u64;
    for seed in 0..n {
        let a = asym_preference_side(seed);
        let b = asym_preference_side(seed);
        assert_eq!(a, b, "Seed {seed}: Seitenwahl muss deterministisch sein (zweiter Aufruf weicht ab)");
        assert!(a == 0 || a == 1, "Seed {seed}: Seite muss 0 oder 1 sein, war {a}");
        if a == 0 {
            side0 += 1;
        }
    }
    let frac0 = side0 as f64 / n as f64;
    assert!(
        (frac0 - 0.5).abs() < 0.02,
        "Seitenverteilung weicht zu stark von 50/50 ab: Seite 0 = {frac0:.4} ueber {n} Seeds \
         (Ziel par.3: 50/50 ueber den Korpus)"
    );
}

/// Gegenprobe zu oben mit einer ZWEITEN, unabhaengigen Seed-Quelle
/// (typische `wrapping_add(i * 0x9E37...)`-Ableitung wie in
/// `run_net_self_play`/`run_net_self_play`-Aufrufern) -- schliesst aus,
/// dass die 50/50-Naeherung oben nur ein Artefakt fortlaufender
/// Seed-Werte 0..n ist.
#[test]
fn asym_preference_side_50_50_over_derived_game_seeds() {
    let base: u64 = 0x1234_5678_9ABC_DEF0;
    let n = 20_000u64;
    let mut side0 = 0u64;
    for i in 0..n {
        let seed = base.wrapping_add(i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        if asym_preference_side(seed) == 0 {
            side0 += 1;
        }
    }
    let frac0 = side0 as f64 / n as f64;
    assert!(
        (frac0 - 0.5).abs() < 0.02,
        "Seitenverteilung ueber abgeleitete Partie-Seeds weicht zu stark von 50/50 ab: {frac0:.4}"
    );
}

// ── Weg C: Abweichungsregel (PREREG_start_position_seeding.md par.9c) ──

/// Test (1) der Auftragsliste, DEFAULT-AUS-Haelfte: bei ungesetzten
/// Env-Vars ist die Abweichung aus, und dann wird KEINE einzige
/// Zufallszahl gezogen. Der zweite Teil ist hier strukturell und nicht
/// nur statistisch: `deviation_site` steigt bei `prob <= 0.0` VOR dem
/// `StdRng`-Aufbau aus (Fruehausstieg im Funktionsrumpf), es gibt also
/// gar keinen Strom, der sich verschieben koennte -- und der Partie-RNG
/// wird ohnehin nie angefasst, weil die Funktion keinen entgegennimmt.
/// Ohne Netz pruefbar, deshalb kein `#[ignore]`.
#[test]
fn deviation_is_off_by_default_and_draws_no_random_number() {
    assert_eq!(
        deviate_prob(),
        0.0,
        "MOSAIC_DEVIATE_PROB muss ungesetzt 0.0 (= AUS) sein"
    );
    assert_eq!(
        deviate_candidates(),
        6,
        "MOSAIC_DEVIATE_CANDIDATES-Default ist 6"
    );
    for seed in 0..5_000u64 {
        assert_eq!(
            deviation_site(seed, deviate_prob()),
            None,
            "Seed {seed}: bei Default-AUS darf keine Abweichungsstelle entstehen"
        );
    }
}

/// Auftrags-Test (1), STRUKTUR-Haelfte fuer BEIDE Wege zusammen: bei
/// Default-AUS betritt die Spielschleife keinen der beiden
/// Abweichungs-Zweige, es kann also gar keine zusaetzliche Zufallszahl
/// gezogen werden. Geprueft an genau den Praedikaten, die die Schleife
/// auswertet (`deviate_stream` in `unified_game_loop` ist ein
/// `if excursion_deviates_here(..) {..} else if deviate_at == Some(..) {..}
/// else { None }`), nicht an einer Kopie davon.
#[test]
fn both_deviation_paths_are_structurally_inert_when_off() {
    // Weg B: `is_excursion` ist nur im Ausflug-Aufruf `true`, und ein
    // Ausflug entsteht nur bei `MOSAIC_EXCURSION_PROB > 0`.
    for move_number in [1u64, 2, 7, 42, 200] {
        assert!(
            !excursion_deviates_here(false, move_number),
            "move_number={move_number}: ohne Ausflug darf nie erzwungen abgewichen werden"
        );
    }
    assert_eq!(
        excursion_tau_argmax_override(false),
        None,
        "ohne Ausflug bleibt der globale Umschaltpunkt allein zustaendig"
    );
    // Weg C: `deviation_site` liefert bei Default-AUS `None`, und
    // `None == Some(..)` ist immer falsch -- der Vergleich der Schleife
    // kann bei keiner Runde und keinem Index anschlagen.
    let deviate_at: Option<(u32, u64)> = deviation_site(4711, deviate_prob());
    assert_eq!(deviate_at, None, "Default-AUS muss `None` liefern");
    for round in 1..=5u32 {
        for index in 1..=60u64 {
            assert!(
                deviate_at != Some((round, index)),
                "runde={round} index={index}: Default-AUS darf nie treffen"
            );
        }
    }
}

/// Die Ziehung haengt AUSSCHLIESSLICH am Partie-Seed (Determinismus-
/// Anforderung par.9c Punkt 4 / `PREREG_search_rng_split.md`): gleicher
/// Seed -> gleiche Stelle, und ueber viele Seeds ist die Stelle nicht
/// konstant (sonst waere der abgeleitete Strom entartet).
#[test]
fn deviation_site_is_deterministic_per_game_seed_and_spreads() {
    let mut distinct = std::collections::BTreeSet::new();
    for seed in 0..2_000u64 {
        let a = deviation_site(seed, 1.0);
        let b = deviation_site(seed, 1.0);
        assert_eq!(
            a, b,
            "Seed {seed}: Abweichungsstelle muss deterministisch sein"
        );
        let (round, index) = a.expect("prob=1.0 muss immer eine Stelle liefern");
        assert!((1..=5).contains(&round), "Runde ausserhalb 1..5: {round}");
        assert!(index >= 1, "Indizes sind 1-basiert, war {index}");
        distinct.insert((round, index));
    }
    assert!(
        distinct.len() > 50,
        "Abweichungsstelle streut zu wenig ({} verschiedene Paare ueber 2000 Seeds)",
        distinct.len()
    );
}

/// Auftrags-Test (2): die gezogene RUNDE folgt ueber viele Seeds den
/// gemessenen Massen `DEVIATE_ROUND_MASS` (par.9h). Zugleich Beleg, dass
/// die drei Ziehungen in `deviation_site` in der richtigen Reihenfolge
/// stehen -- eine vertauschte Reihenfolge kippte die Rundenverteilung.
/// Toleranz 3 Prozentpunkte bei 20.000 Ziehungen (Auftragsvorgabe; der
/// Standardfehler eines Anteils liegt hier bei rund 0,35 Prozentpunkten,
/// die Toleranz ist also bewusst grosszuegig).
#[test]
fn deviation_round_follows_the_measured_round_mass() {
    let n = 20_000u64;
    let mut counts = [0u64; 5];
    for seed in 0..n {
        let mut rng = StdRng::seed_from_u64(seed);
        let round = deviation_round(&DEVIATE_ROUND_MASS, &mut rng)
            .expect("DEVIATE_ROUND_MASS hat positive Eintraege");
        counts[round as usize - 1] += 1;
    }
    let total: f64 = DEVIATE_ROUND_MASS.iter().sum();
    for (i, &c) in counts.iter().enumerate() {
        let got = c as f64 / n as f64;
        let want = DEVIATE_ROUND_MASS[i] / total;
        assert!(
            (got - want).abs() < 0.03,
            "Runde {}: Anteil {got:.4} weicht zu stark von der Masse {want:.4} ab",
            i + 1
        );
    }
}

/// Auftrags-Test (3): der Index INNERHALB der Runde ist geometrisch
/// verteilt -- der Anteil bei Index 1 liegt nahe `1 - exp(-lambda)`.
/// Geprueft je Runde mit DEREN Rate, damit ein vertauschter
/// `DEVIATE_DECAY`-Index auffaellt. Toleranz 1,5 Prozentpunkte bei
/// 20.000 Ziehungen (rund vier Standardfehler).
#[test]
fn deviation_index_in_round_is_geometric_with_the_round_rate() {
    let n = 20_000u64;
    for (i, &lambda) in DEVIATE_DECAY.iter().enumerate() {
        let mut at_one = 0u64;
        let mut min_seen = u64::MAX;
        for seed in 0..n {
            let mut rng = StdRng::seed_from_u64(seed);
            let idx = deviation_index_in_round(lambda, &mut rng);
            assert!(idx >= 1, "Indizes sind 1-basiert, war {idx}");
            min_seen = min_seen.min(idx);
            if idx == 1 {
                at_one += 1;
            }
        }
        assert_eq!(min_seen, 1, "Runde {}: Index 1 muss vorkommen", i + 1);
        let got = at_one as f64 / n as f64;
        let want = 1.0 - (-lambda).exp();
        assert!(
            (got - want).abs() < 0.015,
            "Runde {}: Anteil bei Index 1 ist {got:.4}, erwartet 1-exp(-{lambda}) = {want:.4}",
            i + 1
        );
    }
}

/// Auftrags-Test (4): Runde 5 hat Masse 0 und wird NIE gezogen.
/// STRUKTURELL geprueft, nicht nur statistisch: `deviation_round`
/// ueberspringt Null-Massen per `continue` und kann sie deshalb weder
/// ueber den Hauptzweig noch ueber den Gleitkomma-Rueckfall liefern
/// (der auf die letzte POSITIVE Masse zeigt) -- genau der Unterschied
/// zu `weighted_index`, dessen Rueckfall die letzte Runde nehmen wuerde.
/// Die Schleife darueber ist die statistische Gegenprobe.
#[test]
fn deviation_round_never_draws_round_five() {
    assert_eq!(
        DEVIATE_ROUND_MASS[4], 0.0,
        "Runde 5 muss Masse 0 haben (Rundenprofil ist dort 0, par.9g)"
    );
    for seed in 0..20_000u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        let round = deviation_round(&DEVIATE_ROUND_MASS, &mut rng).expect("positive Massen");
        assert_ne!(round, 5, "Seed {seed}: Runde 5 hat Masse 0 und darf nie fallen");
    }
    // Auch der Extremfall "nur die letzte Runde traegt Masse" bleibt
    // korrekt -- der Rueckfall zeigt auf die letzte POSITIVE Masse.
    let only_last = [0.0, 0.0, 0.0, 0.0, 1.0];
    let mut rng = StdRng::seed_from_u64(1);
    assert_eq!(deviation_round(&only_last, &mut rng), Some(5));
    let all_zero = [0.0f64; 5];
    let mut rng = StdRng::seed_from_u64(1);
    assert_eq!(
        deviation_round(&all_zero, &mut rng),
        None,
        "ohne positive Masse gibt es keine Runde"
    );
}

/// Die Rate trifft `prob`: von `n` Partien weicht rund `prob * n` ab.
/// Belegt zusammen mit den beiden Verteilungs-Tests darueber, dass die
/// drei Ziehungen in `deviation_site` richtig verdrahtet sind.
#[test]
fn deviation_site_rate_matches_the_knob() {
    let n = 40_000u64;
    let prob = 0.05;
    let mut hits = 0u64;
    for seed in 0..n {
        if deviation_site(seed, prob).is_some() {
            hits += 1;
        }
    }
    let rate = hits as f64 / n as f64;
    assert!(
        (rate - prob).abs() < 0.006,
        "Abweichungsrate {rate:.4} weicht zu stark von MOSAIC_DEVIATE_PROB={prob} ab"
    );
}

/// Test (2) der Auftragsliste: die Env-Pruefung faellt bei Unsinn auf den
/// Default zurueck. Geprueft an den REINEN Sanitizern, nicht an den
/// OnceLock-Gettern -- diese cachen prozessweit, zwei Werte im selben
/// Testprozess sind ueber sie nicht pruefbar (dasselbe Muster und
/// derselbe Grund wie bei den `read_f64_env_*`-Tests in net_mcts.rs).
/// Die EINMALIGKEIT der Warnung ist eine Eigenschaft des `OnceLock`
/// (`get_or_init` laeuft genau einmal), nicht des Sanitizers.
#[test]
fn deviate_env_sanitizers_reject_nonsense_and_keep_valid_values() {
    assert_eq!(sanitize_deviate_prob(0.0), Some(0.0));
    assert_eq!(sanitize_deviate_prob(0.05), Some(0.05));
    assert_eq!(sanitize_deviate_prob(1.0), Some(1.0));
    assert_eq!(sanitize_deviate_prob(-0.1), None);
    assert_eq!(sanitize_deviate_prob(1.5), None);
    assert_eq!(sanitize_deviate_prob(f64::NAN), None);

    assert_eq!(sanitize_deviate_candidates(6.0), Some(6));
    assert_eq!(sanitize_deviate_candidates(2.0), Some(2));
    assert_eq!(sanitize_deviate_candidates(1.0), None);
    assert_eq!(sanitize_deviate_candidates(0.0), None);
    assert_eq!(sanitize_deviate_candidates(f64::NAN), None);
}

/// Test (3) der Auftragsliste: die Kandidatenziehung waehlt AUS den
/// legalen Aktionen (keine erfundenen, keine doppelten) und gibt bei
/// weniger legalen Aktionen als gewuenscht ALLE zurueck. Reine Funktion,
/// kein Netz noetig.
#[test]
fn deviation_candidates_are_drawn_from_the_legal_actions() {
    let actions: Vec<Action> = (0..10u32).map(Action::ChooseDomeRotation).collect();
    let mut rng = StdRng::seed_from_u64(4711);

    let picked = deviation_candidates_from(&actions, 6, &mut rng);
    assert_eq!(
        picked.len(),
        6,
        "genau `want` Kandidaten bei genug legalen Aktionen"
    );
    for a in &picked {
        assert!(actions.contains(a), "gezogene Aktion {a:?} ist nicht legal");
    }
    let unique: std::collections::BTreeSet<u32> = picked
        .iter()
        .map(|a| match a {
            Action::ChooseDomeRotation(r) => *r,
            other => panic!("unerwartete Aktion {other:?}"),
        })
        .collect();
    assert_eq!(
        unique.len(),
        6,
        "Kandidaten muessen paarweise verschieden sein"
    );

    // Weniger legale Aktionen als gewuenscht -> alle, ohne RNG-Verbrauch.
    let few = &actions[..3];
    let mut rng_a = StdRng::seed_from_u64(99);
    let mut rng_b = StdRng::seed_from_u64(99);
    let all = deviation_candidates_from(few, 6, &mut rng_a);
    assert_eq!(
        all,
        few.to_vec(),
        "bei want > len kommen alle Aktionen unveraendert zurueck"
    );
    assert_eq!(
        deviation_candidates_from(few, 3, &mut rng_a),
        few.to_vec(),
        "want == len ebenso"
    );
    assert_eq!(
        rng_a.random::<u64>(),
        rng_b.random::<u64>(),
        "der Alle-Fall darf keine Zufallszahl verbrauchen"
    );

    // Deterministisch bei gleichem Seed.
    let mut r1 = StdRng::seed_from_u64(1234);
    let mut r2 = StdRng::seed_from_u64(1234);
    assert_eq!(
        deviation_candidates_from(&actions, 4, &mut r1),
        deviation_candidates_from(&actions, 4, &mut r2)
    );
}

/// Die Abweichung selbst am ECHTEN Netz: sie spielt eine LEGALE Aktion,
/// ist bei gleichem Seed reproduzierbar, und bei nur einer legalen
/// Aktion greift sie gar nicht (`None` -> der Aufrufer behaelt die Aktion
/// der Suche). Nutzt dasselbe Fixture wie die uebrigen Netz-Tests dieser
/// Datei (`engine_test.onnx`).
#[test]
fn deviation_best_action_plays_a_legal_action_and_is_reproducible() {
    let model_path = crate::net::test_model_path("engine_test.onnx");
    let net = Net::load_auto(model_path.to_str().unwrap()).unwrap_or_else(|e| {
        panic!(
            "{model_path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf \
             nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        )
    });
    let mut rng = StdRng::seed_from_u64(20260907);
    let ids = sample_valid_scoring_ids(3, &mut rng);
    let mut state = crate::state::setup_new_game(["A".into(), "B".into()], 0, &mut rng);
    state.scoring_tile_ids = ids;
    for p in state.players.iter_mut() {
        p.start_tile_pending = false;
    }
    let actions = drafting_actions(&state);
    assert!(
        actions.len() > 6,
        "Test braucht mehr legale Aktionen als Kandidaten, waren {}",
        actions.len()
    );
    let player = state.current_player;

    let mut r1 = StdRng::seed_from_u64(777);
    let a1 = deviation_best_action(&net, &state, &actions, player, 6, None, &mut r1)
        .expect("bei mehr als einer legalen Aktion muss eine Abweichung herauskommen");
    assert!(
        actions.contains(&a1),
        "die abweichende Aktion muss legal sein"
    );

    let mut r2 = StdRng::seed_from_u64(777);
    let a2 = deviation_best_action(&net, &state, &actions, player, 6, None, &mut r2)
        .expect("zweiter Aufruf mit gleichem Seed");
    assert_eq!(
        a1, a2,
        "gleicher Seed -> gleiche Abweichung (Determinismus-Anforderung par.9c)"
    );

    assert_eq!(
        deviation_best_action(&net, &state, &actions[..1], player, 6, None, &mut r1),
        None,
        "bei nur einer legalen Aktion gibt es nichts zu ersetzen"
    );
}

/// Fixture der Ausschluss-Tests (par.9k): geladenes Netz, eine spielbare
/// Drafting-Stellung, ihre legalen Aktionen und der Spieler am Zug --
/// dieselbe Konstruktion wie im Test darueber.
fn deviation_exclude_fixture() -> (Net, GameState, Vec<Action>, usize) {
    let model_path = crate::net::test_model_path("engine_test.onnx");
    let net = Net::load_auto(model_path.to_str().unwrap()).unwrap_or_else(|e| {
        panic!(
            "{model_path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf                  nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        )
    });
    let mut rng = StdRng::seed_from_u64(20260909);
    let ids = sample_valid_scoring_ids(3, &mut rng);
    let mut state = crate::state::setup_new_game(["A".into(), "B".into()], 0, &mut rng);
    state.scoring_tile_ids = ids;
    for p in state.players.iter_mut() {
        p.start_tile_pending = false;
    }
    let actions = drafting_actions(&state);
    assert!(
        actions.len() > 2,
        "Fixture braucht mehr als zwei legale Aktionen, waren {}",
        actions.len()
    );
    let player = state.current_player;
    (net, state, actions, player)
}

/// par.9k: der SUCHZUG darf nie als "Abweichung" herauskommen. Bei genau
/// zwei legalen Aktionen und `exclude = a0` bleibt nur `a1` uebrig -- ueber
/// viele Seeds, denn genau hier hat der Bestand in 11 % der Ausfluege den
/// Suchzug reproduziert (n = 200 Paare, v26-Material).
#[test]
fn deviation_best_action_never_returns_the_excluded_search_move() {
    let (net, state, actions, player) = deviation_exclude_fixture();
    let pair = &actions[..2];
    for seed in 0..200u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        let a = deviation_best_action(&net, &state, pair, player, 6, Some(&pair[0]), &mut rng)
            .expect("nach Ausschluss von a0 bleibt a1 -- es MUSS eine Abweichung geben");
        assert_ne!(a, pair[0], "Seed {seed}: der Suchzug wurde reproduziert");
        assert_eq!(a, pair[1], "Seed {seed}: es gibt nur eine andere Aktion");
    }

    // Zweite Haelfte, damit die Seed-Schleife nicht leerlaeuft: auf der
    // VOLLEN Aktionsliste zieht die Kandidatenziehung wirklich (Pool >
    // `want`), und auch dort darf der ausgeschlossene Zug nie gewinnen.
    for seed in 0..200u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        let a = deviation_best_action(
            &net,
            &state,
            &actions,
            player,
            6,
            Some(&actions[0]),
            &mut rng,
        )
        .expect("bei vielen legalen Aktionen bleibt nach dem Ausschluss reichlich uebrig");
        assert_ne!(
            a, actions[0],
            "Seed {seed}: ausgeschlossene Aktion kam trotzdem zurueck"
        );
        assert!(actions.contains(&a), "Seed {seed}: Aktion muss legal sein");
    }
}

/// par.9k, andere Seite derselben Aenderung: bleibt nach dem Ausschluss
/// KEINE Aktion uebrig, gibt es keine Abweichung (`None`). Der Aufrufer
/// verwirft den Ausflug dann ueber den Dubletten-Waechter in
/// `run_net_self_play`, statt eine Kopie der Hauptpartie zu erzeugen.
#[test]
fn deviation_best_action_is_none_when_the_exclusion_empties_the_pool() {
    let (net, state, actions, player) = deviation_exclude_fixture();
    let mut rng = StdRng::seed_from_u64(4242);

    // Eine einzige legale Aktion, und die ist der Suchzug.
    assert_eq!(
        deviation_best_action(&net, &state, &actions[..1], player, 6, Some(&actions[0]), &mut rng),
        None,
        "eine legale Aktion, ausgeschlossen -> keine Abweichung"
    );

    // Mehrere Eintraege, aber alle gleich dem Suchzug: Pool nach dem
    // Ausschluss leer, obwohl der Laengen-Waechter (`len < 2`) nicht greift.
    let only_search = vec![actions[0].clone(), actions[0].clone()];
    assert_eq!(
        deviation_best_action(
            &net,
            &state,
            &only_search,
            player,
            6,
            Some(&actions[0]),
            &mut rng
        ),
        None,
        "leerer Pool nach Ausschluss -> None (Dubletten-Waechter uebernimmt)"
    );
}

// ── Weg B: Ausflug-Reservoir (PREREG_start_position_seeding.md par.9f) ──

/// Test (1) der Auftragsliste, DEFAULT-AUS-Haelfte: bei ungesetzten
/// Env-Vars ist der Ausflug aus, und dann wird KEINE einzige Zufallszahl
/// gezogen und KEIN Zustand geklont. Der zweite Teil ist strukturell und
/// nicht nur statistisch geprueft (gleiches Muster wie `deviation_is_
/// off_by_default_and_draws_no_random_number` oben): `excursion_gate`
/// steigt bei `prob <= 0.0` VOR dem `StdRng`-Aufbau aus, und
/// `excursion_active` in `unified_game_loop` verknuepft `cfg.excursion_
/// branch.is_some()` per kurzschliessendem `&&` MIT `excursion_gate` --
/// ist Letzteres `false`, wird der komplette Reservoir-Block (inkl.
/// `game.state.clone()`) im Loop-Koerper gar nicht erst betreten (siehe
/// dortiger `if excursion_active && ...`-Guard). Ohne Netz pruefbar,
/// deshalb kein `#[ignore]`.
#[test]
fn excursion_is_off_by_default_and_gate_draws_no_random_number() {
    assert_eq!(
        excursion_prob(),
        0.0,
        "MOSAIC_EXCURSION_PROB muss ungesetzt 0.0 (= AUS) sein"
    );
    for seed in 0..5_000u64 {
        assert!(
            !excursion_gate(seed),
            "Seed {seed}: bei Default-AUS darf kein Ausflug-Gate durchgehen"
        );
    }
}

/// Test (2) der Auftragsliste: das gewichtete Reservoir zieht bei
/// GLEICHEN Gewichten uniform. Deterministisch mit festem Seed pruefbar
/// (der Trial-Index IST der Seed, der Testlauf ist damit reproduzierbar)
/// -- die Uniformitaet selbst ist eine Verteilungsaussage und deshalb
/// nur ueber viele unabhaengige Ziehungen zeigbar, gleiches Prinzip wie
/// `deviation_site_rate_matches_the_knob` oben.
#[test]
fn reservoir_step_is_uniform_at_equal_weights() {
    let n_items = 5usize;
    let n_trials = 60_000u64;
    let mut wins = vec![0u64; n_items];
    for trial in 0..n_trials {
        let mut rng = StdRng::seed_from_u64(trial);
        let mut sum = 0.0f64;
        let mut winner = 0usize;
        for i in 0..n_items {
            let (accept, new_sum) = reservoir_step(sum, 1.0, &mut rng);
            sum = new_sum;
            if accept {
                winner = i;
            }
        }
        wins[winner] += 1;
    }
    let expected = n_trials as f64 / n_items as f64;
    for (i, &w) in wins.iter().enumerate() {
        let rel_dev = (w as f64 - expected).abs() / expected;
        assert!(
            rel_dev < 0.05,
            "Position {i}: {w} Treffer, erwartet ~{expected:.0} (Abweichung {:.1}%) -- \
             das Reservoir zieht bei gleichen Gewichten nicht uniform",
            rel_dev * 100.0
        );
    }
}

/// Test (3) der Auftragsliste: das Rundenprofil wirkt -- Runde 5 hat im
/// Default-Profil Gewicht 0 und wird deshalb NIE gezogen. Strukturell
/// geprueft (nicht nur statistisch, gleiches Prinzip wie Test 1):
/// `reservoir_step` nimmt bei `w <= 0.0` den Fruehausstieg VOR dem
/// `rng.random`-Aufruf, ein Gewicht-0-Kandidat kann also gar nicht
/// gewinnen, unabhaengig vom RNG-Zustand -- und die Gewichtsumme bleibt
/// unveraendert (sonst wuerde ein spaeterer Kandidat falsch normiert).
#[test]
fn round_profile_excludes_round5_from_the_reservoir() {
    let profile = crate::envelope::ENVELOPE_PROFILE_DEFAULT;
    // Faktor (Aktionszahl) ist hier beliebig > 0 -- das Gewicht ist ein
    // PRODUKT, und Rundenprofil 0 macht es unabhaengig davon 0.
    let w_round5 = crate::envelope::profile_weight(&profile, 5) * 40.0;
    assert_eq!(
        w_round5, 0.0,
        "Default-Profil muss Runde 5 Gewicht 0 geben (par.4.1)"
    );
    for seed in 0..2_000u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        // Ein vorheriger positiver Kandidat, damit die Gewichtsumme beim
        // Runde-5-Schritt nicht selbst 0 ist (sonst waere "nie
        // akzeptiert" trivial durch 0/0 statt durch den Guard).
        let (_, sum_before) = reservoir_step(0.0, 3.0, &mut rng);
        let (accept, sum_after) = reservoir_step(sum_before, w_round5, &mut rng);
        assert!(
            !accept,
            "Seed {seed}: Runde-5-Gewicht 0 darf nie akzeptiert werden"
        );
        assert_eq!(
            sum_after, sum_before,
            "Seed {seed}: ein Gewicht-0-Kandidat darf die Gewichtsumme nicht veraendern"
        );
    }
}

// ── PREREG_targeted_branching.md par.7: Abzweig nach der Policy-Diskrepanz ──

/// (a) Knopf aus: `excursion_branch_weight` liefert BITGLEICH den
/// Bestandsausdruck `profile_weight(..) * actions.len() as f64`, egal was
/// als Diskrepanz hereinkommt -- die Default-Byte-Identitaet des Reservoirs
/// haengt genau daran. Dazu: ungesetzt ist der Knopf aus, und nur 0/1 sind
/// gueltige Werte.
#[test]
fn excursion_kl_weight_off_reproduces_the_legacy_weight_bit_for_bit() {
    assert!(
        !excursion_kl_weight_enabled(),
        "MOSAIC_EXCURSION_KL_WEIGHT muss ungesetzt AUS sein"
    );
    assert_eq!(sanitize_excursion_kl_weight(0.0), Some(false));
    assert_eq!(sanitize_excursion_kl_weight(1.0), Some(true));
    assert_eq!(sanitize_excursion_kl_weight(0.5), None);
    assert_eq!(sanitize_excursion_kl_weight(2.0), None);
    assert_eq!(sanitize_excursion_kl_weight(f64::NAN), None);

    let profiles = [crate::envelope::ENVELOPE_PROFILE_DEFAULT, [0.3, 1.7, 0.05, 2.5, 0.9]];
    for profile in &profiles {
        for round in 1..=5u32 {
            for n_actions in [1usize, 2, 7, 38, 113] {
                let legacy = crate::envelope::profile_weight(profile, round) * n_actions as f64;
                for kl in [None, Some(0.0), Some(0.37), Some(f64::NAN)] {
                    let w = excursion_branch_weight(profile, round, n_actions, false, kl);
                    assert_eq!(
                        w.to_bits(),
                        legacy.to_bits(),
                        "Knopf aus: Gewicht muss bitgleich zum Bestand sein \
                         (Runde {round}, n={n_actions}, kl={kl:?})"
                    );
                }
            }
        }
    }
}

/// (b) KL-Funktion: identische Verteilungen -> 0; Handwert
/// `KL([0,5; 0,5] || [0,25; 0,75]) = 0,5*ln 2 + 0,5*ln(2/3) = 0,5*ln(4/3)`;
/// unnormierte Eingaben werden normiert; weniger als zwei IDs -> `None`
/// (wie das Vortest-Werkzeug); Nullmasse im Ziel traegt nichts bei, Null im
/// Prior wird per Epsilon abgefangen (endlich, >= 0).
#[test]
fn policy_kl_is_zero_for_identical_and_matches_a_hand_value() {
    let same = [(0.2, 0.2), (0.5, 0.5), (0.3, 0.3)];
    let kl_same = policy_kl_from_grouped(&same).expect("drei IDs -> Some");
    assert!(kl_same.abs() < 1e-15, "identische Verteilungen muessen KL 0 haben, ist {kl_same}");

    let hand = 0.5 * (4.0f64 / 3.0).ln();
    let kl = policy_kl_from_grouped(&[(0.5, 0.25), (0.5, 0.75)]).expect("zwei IDs -> Some");
    assert!((kl - hand).abs() < 1e-12, "Handwert {hand}, gerechnet {kl}");
    // Normierung: dieselben Verhaeltnisse unnormiert.
    let kl_scaled = policy_kl_from_grouped(&[(3.0, 1.0), (3.0, 3.0)]).unwrap();
    assert!((kl_scaled - hand).abs() < 1e-12, "unnormiert {kl_scaled} statt {hand}");

    assert_eq!(policy_kl_from_grouped(&[(1.0, 1.0)]), None, "eine ID -> None");
    assert_eq!(policy_kl_from_grouped(&[]), None);
    assert_eq!(policy_kl_from_grouped(&[(0.0, 0.5), (0.0, 0.5)]), None, "Zielsumme 0 -> None");

    // Ziel-Masse 0 traegt nichts bei: KL([1;0] || [0,5;0,5]) = ln 2.
    let kl_zero_t = policy_kl_from_grouped(&[(1.0, 0.5), (0.0, 0.5)]).unwrap();
    assert!((kl_zero_t - 2.0f64.ln()).abs() < 1e-12);
    // Prior 0 bei positivem Ziel: Epsilon statt ln(0) -> endlich und gross.
    let kl_zero_p = policy_kl_from_grouped(&[(0.5, 1.0), (0.5, 0.0)]).unwrap();
    assert!(kl_zero_p.is_finite() && kl_zero_p > 10.0, "Epsilon-Fall: {kl_zero_p}");
}

/// (b, Fortsetzung) Zusammenfassen nach Aktions-ID an einem echten Zustand:
/// Ziel und Prior proportional zueinander -> KL 0; Paarung, die nicht
/// passt (Laenge oder Aktion je Index), -> `None`.
#[test]
fn policy_kl_by_id_groups_by_action_id_and_rejects_mismatched_pairs() {
    let mut rng = StdRng::seed_from_u64(20260927);
    let mut state = crate::state::setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
    for p in state.players.iter_mut() {
        p.start_tile_pending = false;
    }
    let actions = drafting_actions(&state);
    let n_ids: std::collections::BTreeSet<usize> =
        actions.iter().map(|a| action_to_id_direct(&state, a)).collect();
    assert!(n_ids.len() >= 2, "Startzustand braucht >= 2 Aktions-IDs fuer diesen Test");

    let policy: Vec<(Action, f64)> = actions.iter().map(|a| (a.clone(), 1.0)).collect();
    let prior: Vec<(Action, f64)> = actions.iter().map(|a| (a.clone(), 0.25)).collect();
    let kl = policy_kl_by_id(&state, &policy, &prior).expect("gepaart -> Some");
    assert!(kl.abs() < 1e-12, "proportionale Verteilungen je ID -> KL 0, ist {kl}");

    assert_eq!(policy_kl_by_id(&state, &policy, &prior[1..]), None, "Laenge weicht ab");
    let mut swapped = prior.clone();
    swapped.swap(0, 1);
    if swapped[0].0 != prior[0].0 {
        assert_eq!(policy_kl_by_id(&state, &policy, &swapped), None, "Aktion je Index weicht ab");
    }
    assert_eq!(policy_kl_by_id(&state, &[], &[]), None);
}

/// (c) Knopf an: Gewicht = Rundenprofil * KL, also proportional zu KL und
/// unabhaengig von der Aktionszahl; Runde 5 bleibt im Default-Profil
/// Gewicht 0 (und wird damit nie gezogen, siehe
/// `round_profile_excludes_round5_from_the_reservoir`); ohne Diskrepanz
/// oder bei KL <= 0 / nicht endlich Gewicht 0.
#[test]
fn excursion_kl_weight_on_is_profile_times_kl() {
    let profile = crate::envelope::ENVELOPE_PROFILE_DEFAULT;
    for round in 1..=4u32 {
        let p = crate::envelope::profile_weight(&profile, round);
        assert!(p > 0.0, "Default-Profil Runde {round} muss > 0 sein");
        let w1 = excursion_branch_weight(&profile, round, 10, true, Some(0.2));
        let w2 = excursion_branch_weight(&profile, round, 10, true, Some(0.4));
        assert!((w1 - p * 0.2).abs() < 1e-15, "Runde {round}: {w1} statt {}", p * 0.2);
        assert!((w2 / w1 - 2.0).abs() < 1e-12, "Runde {round}: nicht proportional zu KL");
        // Aktionszahl faellt weg.
        let w_many = excursion_branch_weight(&profile, round, 90, true, Some(0.2));
        assert_eq!(w_many.to_bits(), w1.to_bits(), "Runde {round}: Aktionszahl darf nicht wirken");
        for bad in [None, Some(0.0), Some(-0.1), Some(f64::NAN), Some(f64::INFINITY)] {
            assert_eq!(
                excursion_branch_weight(&profile, round, 10, true, bad),
                0.0,
                "Runde {round}: ungueltige Diskrepanz {bad:?} muss Gewicht 0 geben"
            );
        }
    }
    assert_eq!(
        excursion_branch_weight(&profile, 5, 10, true, Some(3.0)),
        0.0,
        "Runde 5 muss auch mit Knopf 1 Gewicht 0 haben"
    );
}

/// Record-Feld `branch_kl`: nur bei `Some`, nur am ersten Record; bei
/// `None` bleiben die Records byte-gleich.
#[test]
fn branch_kl_is_stamped_only_on_the_first_record_and_only_when_set() {
    let before = vec![json!({"a": 1}), json!({"b": 2})];
    let mut off = before.clone();
    stamp_branch_kl(&mut off, None);
    assert_eq!(off, before, "None muss die Records byte-gleich lassen");

    let mut on = before.clone();
    stamp_branch_kl(&mut on, Some(0.125));
    assert_eq!(on[0].get("branch_kl"), Some(&json!(0.125)));
    assert!(on[1].get("branch_kl").is_none(), "nur der Abzweig-Record traegt das Feld");

    let mut empty: Vec<Value> = Vec::new();
    stamp_branch_kl(&mut empty, Some(1.0));
    assert!(empty.is_empty());
}

/// K3 (`PREREG_entity_deviation_excursion_benefit.md` par.9): `rel` ist -1
/// vor dem abweichenden Record, 0 an ihm, +1 danach; die Stelle steht auf
/// jedem Record gleich.
#[test]
fn deviation_field_marks_before_at_and_after() {
    let dev = DeviationSite {
        source: "wegc",
        site: BranchSite { move_number: 17, round: 2, round_index: 5 },
        player: 1,
        record_index: 3,
    };
    let rels: Vec<i64> = (0..6).map(|i| deviation_field(&dev, i)["rel"].as_i64().unwrap()).collect();
    assert_eq!(rels, vec![-1, -1, -1, 0, 1, 1]);
    let v = deviation_field(&dev, 0);
    assert_eq!(v["source"], "wegc");
    assert_eq!(v["move"], 17);
    assert_eq!(v["round"], 2);
    assert_eq!(v["index"], 5);
    assert_eq!(v["player"], 1);
}

/// K3 (par.9): `excursion_branch` landet auf JEDEM Ausflugs-Record.
#[test]
fn stamp_excursion_branch_hits_every_record() {
    let mut steps = vec![json!({"a": 1}), json!({"b": 2}), json!({"c": 3})];
    let site = BranchSite { move_number: 9, round: 1, round_index: 9 };
    stamp_excursion_branch(&mut steps, "g42", site);
    for s in &steps {
        assert_eq!(s["excursion_branch"], json!({"main_game_id": "g42", "move": 9, "round": 1, "index": 9}));
    }
    let mut empty: Vec<Value> = Vec::new();
    stamp_excursion_branch(&mut empty, "g42", site);
    assert!(empty.is_empty());
}

/// Auftrags-Test (5): der Ausflug weicht an seinem ERSTEN Halbzug ab und
/// spielt danach argmax.
///
/// Geprueft an genau den beiden Funktionen, die die Schleife und
/// `play_net_self_play_game` auswerten -- `excursion_deviates_here` (der
/// erste Zweig von `deviate_stream` in `unified_game_loop`) und
/// `excursion_tau_argmax_override` (die Quelle von
/// `NetSelfPlayAgent::tau_argmax_override`) --, kombiniert mit der
/// woertlichen Guard-Bedingung aus `net_drafting_policy`
/// (`is_some_and(|n| move_number >= n)`). Ohne Netz und ohne Partie
/// pruefbar, gleiches Prinzip wie der abgeloeste Test dieser Stelle.
///
/// "Relativ zu seinem eigenen Start" bedeutet konkret: `move_number`
/// beginnt bei JEDEM `unified_game_loop`-Aufruf bei 1, auch mit
/// `start_state` (`GameLoopConfig::deviate_net`-Doku) -- der erste
/// Halbzug des Ausflugs ist also `move_number == 1`.
#[test]
fn excursion_deviates_once_at_its_first_move_and_then_plays_argmax() {
    assert_eq!(
        crate::net_mcts::tau_argmax_from_move(),
        None,
        "Testumgebung: MOSAIC_TAU_ARGMAX_FROM_MOVE muss ungesetzt sein"
    );
    // (a) GENAU EINE erzwungene Abweichung, und zwar am ersten Halbzug.
    assert!(
        excursion_deviates_here(true, 1),
        "der Ausflug muss an seinem ersten Halbzug abweichen"
    );
    for move_number in [2u64, 3, 12, 13, 200] {
        assert!(
            !excursion_deviates_here(true, move_number),
            "move_number={move_number}: der Ausflug weicht nur EINMAL ab"
        );
    }
    // (b) Ab genau diesem Halbzug argmax statt Sampling -- also auch
    // schon AN ihm; die Abweichung ersetzt dort ohnehin die gespielte
    // Aktion, gesampelt wird ab da nirgends mehr.
    let excursion_override = excursion_tau_argmax_override(true);
    assert_eq!(excursion_override, Some(1), "Ausflug schaltet ab Halbzug 1");
    for move_number in [1u64, 2, 12, 200] {
        let argmax = excursion_override
            .or_else(crate::net_mcts::tau_argmax_from_move)
            .is_some_and(|n| move_number as usize >= n);
        assert!(
            argmax,
            "move_number={move_number}: der Ausflug muss ab seinem ersten \
             Halbzug greedy spielen (unverzerrtes Wertziel, par.9a/par.17)"
        );
    }
    // (c) Hauptpartie: kein Override, keine erzwungene Abweichung --
    // byte-identisches Bestandsverhalten fuer alle Aufrufer ausser dem
    // Ausflug (der globale Schwellenwert ist hier ungesetzt).
    let main_override = excursion_tau_argmax_override(false);
    assert_eq!(main_override, None);
    for move_number in [1u64, 12, 200] {
        let argmax = main_override
            .or_else(crate::net_mcts::tau_argmax_from_move)
            .is_some_and(|n| move_number as usize >= n);
        assert!(
            !argmax,
            "move_number={move_number}: ohne Override und ohne globalen \
             Schwellenwert darf nie argmax erzwungen werden"
        );
    }
}

/// Die beiden Ausflug-Zufallsstroeme duerfen sich nicht ueberschneiden:
/// der erzwungenen Abweichung ist im Ausflug-Strom ein EIGENER Zaehler
/// reserviert (`EXCURSION_DEVIATION_COUNTER`), sonst zoege sie aus
/// bit-gleichem Seed wie der Reservoir-Zug desselben Halbzugs
/// (Zaehler = `move_number`, und der erzwungene Halbzug ist die 1).
#[test]
fn excursion_seed_counters_do_not_collide() {
    assert_ne!(EXCURSION_DEVIATION_COUNTER, EXCURSION_GAME_SEED_COUNTER);
    assert!(
        EXCURSION_DEVIATION_COUNTER > 100_000,
        "der Zaehler der Reservoir-Zuege ist `move_number` -- der reservierte \
         Wert muss weit ausserhalb realistischer Halbzugzahlen liegen"
    );
    let seed = 4711u64 ^ EXCURSION_SEED_DISTINGUISHER;
    assert_ne!(
        crate::net_mcts::derive_search_seed(seed, EXCURSION_DEVIATION_COUNTER),
        crate::net_mcts::derive_search_seed(seed, EXCURSION_DEVIATION_MOVE),
    );
    // Und Weg B und Weg C ziehen ohnehin aus verschiedenen Stroemen.
    assert_ne!(EXCURSION_SEED_DISTINGUISHER, DEVIATE_SEED_DISTINGUISHER);
}
