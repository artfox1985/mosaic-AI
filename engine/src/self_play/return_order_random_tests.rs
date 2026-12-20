// ── Erzeugungs-Streuung der Rueckgabe-Reihenfolge (par.11) ───────────────────
use super::*;

/// Frischer Partiezustand, in dem ein Stapelzug legal ist: Startkuppeln
/// abgehakt, leeres 3x3-Raster, Runde 1 -- genau das, was
/// `game.rs::validate_draw_stack_peek` prueft (Runde, Token, Raster,
/// Stapel). Bauform wie `return_order_tests::state_with_draw`, nur ohne
/// vorgesetzte `pending_stack_draw`.
fn fresh_stack_state(seed: u64) -> GameState {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut game = Game::start(["A".into(), "B".into()], 0, vec![0, 1, 2], &mut rng);
    for p in game.state.players.iter_mut() {
        p.start_tile_pending = false;
    }
    game.state
}

/// Die Bitidentitaets-Zusage: bei `p <= 0` und bei weniger als
/// [`RETURN_ORDER_MIN_REST`] Restplatten wird KEINE Zufallszahl gezogen.
/// Belegt ueber zwei gleich geseedete Stroeme, von denen nur einer
/// hineingereicht wird -- derselbe Nachweis wie in
/// `an_empty_candidate_selection_draws_nothing`.
/// Dazu, je als Block: Gueltigkeit und Default des Getters (`p` nur in `[0,1]`,
/// ungesetzt 0.0) und der Traeger-Vertrag von `apply_return_order_random`
/// (Bestand ohne Traeger, bei `p = 0` und bei einer Restplatte).
#[test]
fn p_zero_and_short_rests_draw_no_random_number() {
    let mut touched = StdRng::seed_from_u64(77);
    let mut untouched = StdRng::seed_from_u64(77);
    assert_eq!(sample_random_return_order(0.0, &[1, 2, 3], &mut touched), None);
    assert_eq!(sample_random_return_order(-1.0, &[1, 2, 3], &mut touched), None);
    assert_eq!(
        sample_random_return_order(1.0, &[1, 2], &mut touched),
        None,
        "zwei Restplatten sind unter der Schwelle {RETURN_ORDER_MIN_REST} (par.11b)"
    );
    assert_eq!(
        sample_random_return_order(1.0, &[1], &mut touched),
        None,
        "eine Restplatte ist keine Wahl"
    );
    assert_eq!(sample_random_return_order(1.0, &[], &mut touched), None);
    for i in 0..8 {
        assert_eq!(
            touched.random::<u64>(),
            untouched.random::<u64>(),
            "kein Griff in den Zufall erlaubt (Zug {i})"
        );
    }

    // Gueltigkeitspruefung: nur `[0,1]` geht durch. Alles andere faellt im
    // Getter auf den Default 0.0 zurueck, mit EINMALIGER Warnung statt Panik
    // (par.11-Vorgabe, Muster `sanitize_start_slot_random_p`).
    {
        for ok in [0.0, 0.15, 0.5, 1.0] {
            assert_eq!(sanitize_return_order_random_p(ok), Some(ok), "{ok} ist gueltig");
        }
        for bad in [-0.1, 1.000_001, 2.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(sanitize_return_order_random_p(bad), None, "{bad} darf nicht durchgehen");
        }
    }

    // Default AUS: in der Testumgebung ist `MOSAIC_RETURN_ORDER_RANDOM_P` nie
    // gesetzt, der Getter muss 0.0 liefern.
    {
        assert_eq!(return_order_random_p(), 0.0, "Default ist AUS (bitidentischer Bestand)");
    }

    // Der Traeger-Vertrag: `None` (jeder Aufrufer ausser der Erzeugung),
    // `p = 0` und eine einzelne Restplatte lassen den Vec UNVERAENDERT und
    // setzen die Markierung NICHT.
    {
        let order = vec![31usize, 32, 33];
        assert_eq!(apply_return_order_random(order.clone(), None), order, "None = Bestand");
        let cell = std::cell::Cell::new(false);
        assert_eq!(
            apply_return_order_random(
                order.clone(),
                Some(ReturnOrderRandom { p: 0.0, seed: 9, round_number: 1, randomized: &cell }),
            ),
            order,
            "p = 0 aendert nichts"
        );
        assert!(!cell.get(), "p = 0 darf nicht markieren");
        let single = vec![31usize];
        assert_eq!(
            apply_return_order_random(
                single.clone(),
                Some(ReturnOrderRandom { p: 1.0, seed: 9, round_number: 1, randomized: &cell }),
            ),
            single
        );
        assert!(!cell.get(), "eine Restplatte ist keine Wahl -- keine Markierung");
    }
}

/// Bei `p = 1` faellt die Muenze immer, und gemischt wird der GANZE Rest --
/// OHNE den Deckel [`RETURN_ORDER_MAX_PERMUTED`], der nur fuer die
/// `n!`-AUFZAEHLUNG des Modus 1 gilt (par.11: genau der Fall langer
/// Ziehserien). Sechs Restplatten: das Ergebnis ist stets eine Permutation
/// derselben Menge, und ueber die Seeds bewegt sich JEDE Position, auch
/// die hinter Index 3.
/// Dazu, als Block: Reproduzierbarkeit und Streuung des abgeleiteten Seeds.
#[test]
fn p_one_shuffles_the_whole_rest_without_a_cap() {
    let rest = [11usize, 12, 13, 14, 15, 16];
    let mut moved = vec![false; rest.len()];
    let mut seen: Vec<Vec<usize>> = Vec::new();
    for seed in 0..64u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        let got =
            sample_random_return_order(1.0, &rest, &mut rng).expect("p = 1 muss immer mischen");
        let mut sorted = got.clone();
        sorted.sort();
        assert_eq!(sorted, rest.to_vec(), "gemischt wird PERMUTIERT, nicht ausgetauscht");
        for (i, v) in got.iter().enumerate() {
            if *v != rest[i] {
                moved[i] = true;
            }
        }
        seen.push(got);
    }
    assert!(
        moved.iter().all(|m| *m),
        "jede Position muss sich bewegen, auch die hinter dem Modus-1-Deckel \
         RETURN_ORDER_MAX_PERMUTED={RETURN_ORDER_MAX_PERMUTED}: {moved:?}"
    );
    seen.sort();
    seen.dedup();
    assert!(seen.len() > 1, "die Streuung muss wirklich streuen");

    // Reproduzierbarkeit UND Streuung des Seeds -- die beiden Zusagen, auf
    // denen die Wahl des abgeleiteten Stroms steht (par.11): derselbe Seed
    // liefert dieselbe Permutation, verschiedene Partien (`game_seed`) und
    // verschiedene Halbzuege (`move_number`) liefern verschiedene.
    {
        let order = vec![21usize, 22, 23, 24];
        let cell = std::cell::Cell::new(false);
        let run = |seed: u64| -> (Vec<usize>, bool) {
            cell.set(false);
            let out = apply_return_order_random(
                order.clone(),
                Some(ReturnOrderRandom { p: 1.0, seed, round_number: 1, randomized: &cell }),
            );
            (out, cell.get())
        };
        let (a, marked_a) = run(4711);
        let (b, marked_b) = run(4711);
        assert_eq!(a, b, "gleicher Seed -> gleiche Permutation (Partie bleibt reproduzierbar)");
        assert!(marked_a && marked_b, "bei p = 1 muss die Markierung stehen");

        let mut distinct: Vec<Vec<usize>> = Vec::new();
        for game_seed in 0..12u64 {
            for move_number in 1..5u64 {
                let seed = crate::net_mcts::derive_search_seed(
                    game_seed ^ RETURN_ORDER_SEED_DISTINGUISHER,
                    move_number,
                );
                distinct.push(run(seed).0);
            }
        }
        distinct.sort();
        distinct.dedup();
        assert!(
            distinct.len() >= 6,
            "nur {} verschiedene Reihenfolgen aus 48 Seeds -- das ist keine Streuung",
            distinct.len()
        );
        // Der eigene Stromindex darf nicht mit Weg B und Weg C kollidieren.
        assert_ne!(RETURN_ORDER_SEED_DISTINGUISHER, DEVIATE_SEED_DISTINGUISHER);
        assert_ne!(RETURN_ORDER_SEED_DISTINGUISHER, EXCURSION_SEED_DISTINGUISHER);
    }
}

/// Schwelle DREI (par.11b Punkt 1, Nutzer: *"bei 2 macht die reihenfolge
/// wenig sinn. ab 3 kann ich die reihenfolge beeinflussen"*): bei genau
/// ZWEI Restplatten passiert auch bei `p = 1` nichts -- ueber viele Seeds,
/// damit kein Seed das Ergebnis zufaellig trifft. Ab DREI greift sie.
/// Dazu, je als Block: das Rundenfenster (Runde 5 nie, Runden 1-4 gleichberechtigt)
/// und der Fruehausstieg der Runde 5 ohne Zufallsgriff.
#[test]
fn two_rest_tiles_are_never_shuffled_but_three_are() {
    assert_eq!(RETURN_ORDER_MIN_REST, 3, "par.11b legt die Schwelle auf drei fest");
    let pair = vec![41usize, 42];
    let mut any_triple_moved = false;
    for seed in 0..64u64 {
        let cell = std::cell::Cell::new(false);
        assert_eq!(
            apply_return_order_random(
                pair.clone(),
                Some(ReturnOrderRandom { p: 1.0, seed, round_number: 1, randomized: &cell }),
            ),
            pair,
            "zwei Restplatten duerfen nie gestreut werden (Seed {seed})"
        );
        assert!(!cell.get(), "zwei Restplatten duerfen nicht markieren (Seed {seed})");

        let triple = vec![41usize, 42, 43];
        let cell3 = std::cell::Cell::new(false);
        let out = apply_return_order_random(
            triple.clone(),
            Some(ReturnOrderRandom { p: 1.0, seed, round_number: 1, randomized: &cell3 }),
        );
        assert!(cell3.get(), "ab drei Restplatten faellt die Muenze (Seed {seed})");
        let mut sorted = out.clone();
        sorted.sort();
        assert_eq!(sorted, triple, "gestreut wird PERMUTIERT");
        if out != triple {
            any_triple_moved = true;
        }
    }
    assert!(any_triple_moved, "ab drei Restplatten muss sich die Reihenfolge auch bewegen");

    // Rundenfenster (par.11b): Runde [`crate::state::NUM_ROUNDS`] wird NIE
    // gestreut -- dort folgt die Endwertung, eine zurueckgelegte Platte kommt
    // nie wieder an die Reihe. Die Runden 1 bis 4 sind GLEICHBERECHTIGT
    // (keine Bevorzugung frueher Runden, Nutzer-Entscheid par.11b): bei
    // `p = 1` faellt die Muenze in jeder von ihnen.
    {
        assert_eq!(crate::state::NUM_ROUNDS, 5, "das Fenster haengt an NUM_ROUNDS");
        for r in 1..crate::state::NUM_ROUNDS {
            assert!(return_order_round_allowed(r), "Runde {r} gehoert ins Fenster");
        }
        for r in [0u32, crate::state::NUM_ROUNDS, crate::state::NUM_ROUNDS + 1] {
            assert!(!return_order_round_allowed(r), "Runde {r} darf nicht gestreut werden");
        }

        let order = vec![51usize, 52, 53, 54];
        // Runde 5: unveraendert UND unmarkiert, ueber viele Seeds.
        for seed in 0..32u64 {
            let cell = std::cell::Cell::new(false);
            assert_eq!(
                apply_return_order_random(
                    order.clone(),
                    Some(ReturnOrderRandom {
                        p: 1.0,
                        seed,
                        round_number: crate::state::NUM_ROUNDS,
                        randomized: &cell,
                    }),
                ),
                order,
                "Runde {} darf nicht streuen (Seed {seed})",
                crate::state::NUM_ROUNDS
            );
            assert!(!cell.get(), "Runde 5 darf nicht markieren (Seed {seed})");
        }
        // Runden 1 bis 4: jede einzelne streut, keine ist bevorzugt.
        for r in 1..crate::state::NUM_ROUNDS {
            let mut moved = false;
            for seed in 0..32u64 {
                let cell = std::cell::Cell::new(false);
                let out = apply_return_order_random(
                    order.clone(),
                    Some(ReturnOrderRandom { p: 1.0, seed, round_number: r, randomized: &cell }),
                );
                assert!(cell.get(), "Runde {r} muss markieren (Seed {seed})");
                if out != order {
                    moved = true;
                }
            }
            assert!(moved, "Runde {r} hat in 32 Seeds nie gestreut");
        }
    }

    // Der Fruehausstieg der Runde 5 liegt VOR dem RNG-Aufbau
    // (`apply_return_order_random`), es wird dort also gar kein `StdRng`
    // gebaut. Geprueft wird, was von aussen sichtbar ist: derselbe Seed und
    // dieselbe Reihenfolge liefern in Runde 5 den unveraenderten Vec OHNE
    // Markierung, im Fenster dagegen die gefallene Muenze -- der Unterschied
    // haengt also am Rundenfenster, nicht am Zufall.
    {
        let order = vec![61usize, 62, 63];
        let cell = std::cell::Cell::new(false);
        let seed = 20260914u64;
        let out = apply_return_order_random(
            order.clone(),
            Some(ReturnOrderRandom {
                p: 1.0,
                seed,
                round_number: crate::state::NUM_ROUNDS,
                randomized: &cell,
            }),
        );
        assert_eq!(out, order);
        assert!(!cell.get());
        // Gegenprobe: derselbe Seed IM Fenster zieht und mischt.
        let cell_in = std::cell::Cell::new(false);
        let _ = apply_return_order_random(
            order.clone(),
            Some(ReturnOrderRandom { p: 1.0, seed, round_number: 1, randomized: &cell_in }),
        );
        assert!(cell_in.get(), "im Fenster muss derselbe Seed die Muenze fallen lassen");
    }
}

/// Die Record-Markierung ist ADDITIV, und `policy_target_valid` bleibt
/// unberuehrt -- der registrierte Unterschied zur Startkuppel-Streuung
/// (par.11: zufaellig ist hier nur ein Nebenaspekt DERSELBEN Aktion, der
/// Zug `ChooseDrawStackSlot` bleibt derselbe).
#[test]
fn the_record_field_is_additive_and_keeps_the_policy_target() {
    assert_eq!(return_order_randomized_field(false), None, "ohne Muenzwurf kein Feld");
    assert_eq!(return_order_randomized_field(true), Some(json!(true)));
    let mut m = Map::new();
    if let Some(v) = return_order_randomized_field(true) {
        m.insert("return_order_randomized".into(), v);
    }
    assert_eq!(m.len(), 1, "genau EIN Feld kommt dazu");
    assert!(
        !m.contains_key("policy_target_valid"),
        "das Policy-Ziel bleibt gueltig -- anders als bei der Startkuppel"
    );
}

/// Der Durchstich bis zur angewandten Aktion: derselbe Partiezustand
/// einmal OHNE und einmal MIT Traeger. DREI Ziehungen vorab ueber den
/// echten Engine-Pfad, damit die Serie garantiert mindestens vier Platten
/// haelt (die Aufloesung zieht selbst noch eine Pflichtziehung) und nach
/// der Plattenwahl [`RETURN_ORDER_MIN_REST`] uebrig bleiben -- sonst
/// haengt der Durchstich an der Stopp-Regel der Ziehserie, die dieser
/// Test nicht pruefen will. Die Serie selbst ist deterministisch
/// (`execute_draw_stack_peek` zieht per `remove(0)`, ohne RNG), beide
/// Laeufe halten also dieselben Platten.
#[test]
fn the_carrier_reaches_the_applied_return_order() {
    let mut resolved = 0usize;
    let mut saw_a_different_order = false;
    for seed in 0..24u64 {
        let prepared = |s: u64| -> Option<Game> {
            let mut game = Game { state: fresh_stack_state(s) };
            game.apply_drafting(&Action::DrawStackPeek).ok()?;
            game.apply_drafting(&Action::DrawStackPeek).ok()?;
            game.apply_drafting(&Action::DrawStackPeek).ok()?;
            Some(game)
        };
        let (Some(mut plain_game), Some(mut shuffled_game)) = (prepared(seed), prepared(seed))
        else {
            continue;
        };
        let Ok(Action::ChooseDrawStackSlot(a)) =
            resolve_and_apply_stack_draw_with(&mut plain_game, None, 0, None)
        else {
            continue;
        };
        let cell = std::cell::Cell::new(false);
        let Ok(Action::ChooseDrawStackSlot(b)) = resolve_and_apply_stack_draw_with(
            &mut shuffled_game,
            None,
            0,
            Some(ReturnOrderRandom { p: 1.0, seed, round_number: 1, randomized: &cell }),
        ) else {
            continue;
        };
        resolved += 1;
        assert_eq!(a.chosen_id, b.chosen_id, "die Streuung darf die Plattenwahl nicht bewegen");
        assert!(
            a.return_order.len() >= RETURN_ORDER_MIN_REST,
            "Vorbereitung garantiert >= {RETURN_ORDER_MIN_REST} Restplatten, sind {}",
            a.return_order.len()
        );
        let (mut left, mut right) = (a.return_order.clone(), b.return_order.clone());
        left.sort();
        right.sort();
        assert_eq!(left, right, "gemischt wird PERMUTIERT, nicht ausgetauscht");
        assert!(
            cell.get(),
            "bei >= {RETURN_ORDER_MIN_REST} Restplatten, Runde 1 und p = 1 muss markiert werden"
        );
        if a.return_order != b.return_order {
            saw_a_different_order = true;
        }
    }
    assert!(resolved > 0, "kein einziger Stapelzug aufgeloest -- Testaufbau pruefen");
    assert!(
        saw_a_different_order,
        "in keinem Seed kam eine andere Reihenfolge heraus -- der Traeger erreicht die \
         angewandte Aktion nicht"
    );
}
