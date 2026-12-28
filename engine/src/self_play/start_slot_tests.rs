// ── Erzwungener Startslot (PREREG_start_dome_choice.md par.4) ────────────────
use super::*;
use crate::features::action_to_id;

/// Frischer Partiezustand mit gefuelltem Kuppel-Display und leerem
/// 3x3-Raster -- dieselbe Bauform wie die uebrigen Tests der Datei.
fn fresh_state(seed: u64) -> GameState {
    let mut rng = StdRng::seed_from_u64(seed);
    let ids = sample_valid_scoring_ids(3, &mut rng);
    let mut state = crate::state::setup_new_game(["A".into(), "B".into()], 0, &mut rng);
    state.scoring_tile_ids = ids;
    state
}

/// Der Knopf haelt den SLOT fest -- fuer jeden der neun Slots liegt die
/// Startplatte danach genau dort.
#[test]
fn a_forced_slot_places_the_start_tile_in_that_slot() {
    for seed in [1u64, 7, 42] {
        let state = fresh_state(seed);
        for pi in 0..2 {
            for idx in 0..9usize {
                let forced = (idx / 3, idx % 3);
                let (_tile, r, c, _rot) = choose_start_placement_with_slot(&state, pi, Some(forced))
                    .expect("auf dem leeren Raster gibt es fuer jeden Slot Kandidaten");
                assert_eq!((r, c), forced, "Seed {seed}, Spieler {pi}, Slot {idx}");
            }
        }
    }
}

// ── Streuung der Startslots (PREREG_start_dome_choice.md par.9b) ─────────

/// Die Grenzen des Knopfs: nur `[0,1]` ist gueltig, alles andere faellt
/// auf den Default zurueck (Warnung im Getter).
/// Dazu, als Block: Default-AUS des Getters.
#[test]
fn start_slot_random_p_accepts_only_probabilities() {
    for ok in [0.0, 0.15, 0.5, 1.0] {
        assert_eq!(sanitize_start_slot_random_p(ok), Some(ok), "{ok} ist gueltig");
    }
    for bad in [-0.1, 1.000_001, f64::NAN, f64::INFINITY] {
        assert_eq!(sanitize_start_slot_random_p(bad), None, "{bad} darf nicht durchgehen");
    }

    // Default-AUS: ungesetzt ist der Knopf `0.0`.
    {
        assert_eq!(
            start_slot_random_p(),
            0.0,
            "MOSAIC_START_SLOT_RANDOM_P muss ungesetzt 0.0 (= AUS) sein"
        );
    }
}

/// Die Bitidentitaets-Bedingung, strukturell geprueft: bei `p = 0` nimmt
/// die Streuung KEINEN Zug aus dem Partie-RNG -- zwei gleich geseedete
/// Stroeme liefern danach dieselbe Zahlenfolge.
#[test]
fn p_zero_consumes_no_random_number() {
    let empties: Vec<(usize, usize)> = (0..9).map(|i| (i / 3, i % 3)).collect();
    let mut touched = StdRng::seed_from_u64(4711);
    let mut untouched = StdRng::seed_from_u64(4711);
    assert_eq!(sample_random_start_slot(0.0, &empties, &mut touched), None);
    // Auch ein negativer (ungueltiger, hier direkt gereichter) Wert darf
    // nichts ziehen -- der Fruehausstieg prueft `p > 0`, nicht `p != 0`.
    assert_eq!(sample_random_start_slot(-1.0, &empties, &mut touched), None);
    // Und eine leere Slotmenge ebenso wenig.
    assert_eq!(sample_random_start_slot(1.0, &[], &mut touched), None);
    for i in 0..16 {
        assert_eq!(
            touched.random::<u64>(),
            untouched.random::<u64>(),
            "Zufallsstrom bei p = 0 verschoben (Zug {i})"
        );
    }
}

/// `p = 1` liefert IMMER einen freien Slot, und ueber viele Ziehungen
/// kommt jeder der neun Slots vor (gleichverteilt gezogen).
/// Dazu, als Block: eine Teilmenge freier Slots wird nur aus dieser Teilmenge gezogen.
#[test]
fn p_one_always_draws_a_free_slot_and_covers_the_grid() {
    let empties: Vec<(usize, usize)> = (0..9).map(|i| (i / 3, i % 3)).collect();
    let mut rng = StdRng::seed_from_u64(2026);
    let mut counts = [0u32; 9];
    let n = 9_000;
    for _ in 0..n {
        let slot = sample_random_start_slot(1.0, &empties, &mut rng)
            .expect("p = 1 zieht immer einen Slot");
        assert!(empties.contains(&slot), "{slot:?} ist kein freier Slot");
        counts[slot.0 * 3 + slot.1] += 1;
    }
    for (idx, &c) in counts.iter().enumerate() {
        // Grobe Schranke (Erwartung 1000 je Slot): der Test soll die
        // Gleichverteilung belegen, nicht sie scharf schaetzen.
        assert!(
            (800..1200).contains(&c),
            "Slot {idx} kam {c} von {n} Mal -- das ist nicht gleichverteilt"
        );
    }

    // Eine Teilmenge freier Slots wird auch nur aus dieser Teilmenge
    // gezogen -- die Streuung erfindet keinen belegten Slot.
    {
        let empties = [(0usize, 1usize), (2, 2)];
        let mut rng = StdRng::seed_from_u64(7);
        for _ in 0..200 {
            if let Some(slot) = sample_random_start_slot(0.5, &empties, &mut rng) {
                assert!(empties.contains(&slot), "{slot:?} liegt ausserhalb der freien Slots");
            }
        }
    }
}

/// Frischer `Game` fuer den Record-Test -- dieselbe Bauform wie
/// [`fresh_state`], nur als Traeger.
fn fresh_game(seed: u64) -> crate::game::Game {
    crate::game::Game { state: fresh_state(seed) }
}

/// Der Record-Vertrag (par.9b): bei `p = 0` traegt der Start-Record
/// WEDER `start_slot_randomized` NOCH `policy_target_valid` -- byte-gleich
/// zum Bestand. Bei `p = 1` traegt er beide, und die Setzung liegt im
/// gezogenen Slot statt im Bestandsslot der Handregel.
#[test]
fn a_randomized_start_placement_marks_its_record() {
    // Bestandsslot derselben Ausgangsstellung, ohne Streuung ermittelt.
    let reference = fresh_game(31);
    // Spielerwahl exakt wie im Schritt selbst: der Nicht-Startspieler legt
    // zuerst (Engine erzwingt das).
    let first = reference.state.current_player;
    let non_starter = 1 - first;
    let pi = if reference.state.players[non_starter].start_tile_pending { non_starter } else { first };
    let (_, br, bc, _) = choose_start_placement(&reference.state, pi).expect("Bestandswahl");

    let mut rng = StdRng::seed_from_u64(123);
    let mut legacy_game = fresh_game(31);
    // `None` = keine Startsetzungs-Suche (par.9c, Knopf 0) -- der
    // Bestandspfad dieses Tests bleibt damit unveraendert.
    let rec = start_placement_step_with_random_p(&mut legacy_game, &mut rng, 0.0, None)
        .expect("Startsetzung muss gelingen");
    assert!(!rec.contains_key("start_slot_randomized"), "p = 0 darf nicht markieren");
    assert!(!rec.contains_key("policy_target_valid"), "p = 0 darf das Policy-Ziel nicht entwerten");
    assert_eq!(
        (
            rec["policy"][0]["action"]["slot_row"].as_u64().unwrap() as usize,
            rec["policy"][0]["action"]["slot_col"].as_u64().unwrap() as usize,
        ),
        (br, bc),
        "p = 0 muss die Bestandswahl der Handregel liefern"
    );

    // Mehrere Seeds, damit mindestens einer einen ANDEREN Slot zieht --
    // die Ziehung darf denselben Slot treffen, das ist kein Fehler.
    let mut saw_other_slot = false;
    for seed in 0..12u64 {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = fresh_game(31);
        let rec = start_placement_step_with_random_p(&mut game, &mut rng, 1.0, None)
            .expect("Startsetzung muss gelingen");
        assert_eq!(
            rec.get("start_slot_randomized"),
            Some(&json!(true)),
            "p = 1 muss die gestreute Setzung markieren"
        );
        assert_eq!(
            rec.get("policy_target_valid"),
            Some(&json!(false)),
            "eine gestreute Setzung ist kein Policy-Ziel"
        );
        let action = rec["policy"][0]["action"].clone();
        let slot = (
            action["slot_row"].as_u64().unwrap() as usize,
            action["slot_col"].as_u64().unwrap() as usize,
        );
        assert!(
            !game.state.players[pi].dome_grid.empty_slots().contains(&slot),
            "der aufgezeichnete Slot muss nach der Setzung belegt sein"
        );
        if slot != (br, bc) {
            saw_other_slot = true;
        }
    }
    assert!(
        saw_other_slot,
        "ueber zwoelf Seeds muss die Streuung mindestens einmal einen anderen Slot als den \
         Bestandsslot ({br},{bc}) treffen"
    );
}

/// K1 (`PREREG_entity_search_generations.md` par.3): beide Start-Records
/// gehoeren dem SETZENDEN Spieler -- `player` und `state.current_player`
/// (die Ego-Sicht, aus der das Training die Merkmale baut). Erste Setzung:
/// der Nicht-Starter; `valid_moves` nennt weiter den tatsaechlich
/// Setzenden, und alles ausser `current_player`/`dome_pool_view` ist der
/// echte Zustand. Zweite Setzung: der Starter, Zustand byte-gleich zu
/// `state_to_json`.
#[test]
fn start_records_belong_to_the_placing_player() {
    let mut rng = StdRng::seed_from_u64(7);
    let mut game = fresh_game(53);
    let starter = game.state.current_player;
    let non_starter = 1 - starter;
    assert!(game.state.players[non_starter].start_tile_pending, "Testvoraussetzung");

    let before_first = state_to_json(&game.state, true);
    let rec = start_placement_step_with_random_p(&mut game, &mut rng, 0.0, None).expect("erste Setzung");
    assert_eq!(rec["player"], json!(non_starter), "erste Setzung: Record des Nicht-Starters");
    assert_eq!(rec["state"]["current_player"], json!(non_starter), "Ego-Sicht des Setzenden");
    assert_eq!(
        rec["state"]["valid_moves"],
        json!([{ "type": "start_tile_pending", "player": non_starter }]),
        "valid_moves nennt den tatsaechlich Setzenden"
    );
    let mut rest = rec["state"].clone();
    let mut truth = before_first.clone();
    for k in ["current_player", "dome_pool_view"] {
        rest.as_object_mut().unwrap().remove(k);
        truth.as_object_mut().unwrap().remove(k);
    }
    assert_eq!(rest, truth, "ausser der Sicht ist der Record-Zustand der echte");
    assert_eq!(game.state.current_player, starter, "der Spielstand selbst bleibt unberuehrt");

    let before_second = state_to_json(&game.state, true);
    let rec2 = start_placement_step_with_random_p(&mut game, &mut rng, 0.0, None).expect("zweite Setzung");
    assert_eq!(rec2["player"], json!(starter), "zweite Setzung: Record des Starters");
    assert_eq!(rec2["state"], before_second, "Starter setzt: Zustand wie im Bestand");
}

// ── Startsetzung als Suchentscheid (PREREG_start_dome_choice.md par.9c) ──

/// Der Suchstrom der Startsetzung wird ABGELEITET (`derive_search_seed`),
/// nicht aus dem Partie-`rng` gezogen -- sonst verschoebe die Suche jede
/// spaetere bedingte Ziehung der Partie (Turm-Recycling, monochromer
/// Redraw) und die Partie waere aus ihrem eigenen Log nicht mehr
/// nachspielbar. Dieser Test haelt die ZAEHLER-Konvention fest, auf der
/// die Ableitung im Arena-Zweig von `unified_game_loop` steht: die erste
/// Startsetzung ist Schritt 0 (der Gegner steht noch aus), die zweite
/// Schritt 1 -- dieselbe Unterscheidung wie im Referee (referee.rs:152),
/// dort allerdings direkt auf dem Schritt-Zaehler. Hier liegen beide auf
/// einem eigenen Stromindex, damit sie mit keinem Drafting-Zaehler
/// zusammenfallen koennen.
#[test]
fn start_placement_search_seed_steps_are_zero_then_one() {
    let mut rng = StdRng::seed_from_u64(4711);
    let ids = sample_valid_scoring_ids(3, &mut rng);
    let names = ["A".to_string(), "B".to_string()];
    let first = 0usize;
    let mut game = Game::start(names, first, ids, &mut rng);
    // Der NICHT-Starter legt zuerst (game.rs::apply_start_placement).
    let pi = 1 - first;
    assert_eq!(
        if game.state.players[1 - pi].start_tile_pending { 0 } else { 1 },
        0,
        "erste Setzung: der Gegner steht noch aus -> Schritt 0"
    );
    let (tid, r, c, rot) =
        choose_start_placement(&game.state, pi).expect("legale Startsetzung erwartet");
    apply_start_placement(&mut game.state, pi, tid, r, c, rot).expect("Setzung muss greifen");
    let pi2 = first;
    assert_eq!(
        if game.state.players[1 - pi2].start_tile_pending { 0 } else { 1 },
        1,
        "zweite Setzung: der Gegner hat gelegt -> Schritt 1"
    );
    // Eigener Stromindex (`START_SEARCH_STREAM`, 1<<41): beide
    // Startsetzungen unterscheiden sich voneinander UND von den
    // Drafting-Zaehlern (`steps`/`move_number`, die bei 0/1/2 beginnen).
    // Die Konstante wird GELESEN, nicht abgeschrieben -- sonst pruefte der
    // Test eine Zahl, die der Code gar nicht mehr benutzt.
    let stream = crate::net_mcts::START_SEARCH_STREAM;
    assert!(
        stream > crate::net_mcts::START_TILE_STREAM + 1,
        "der Suchstrom muss oberhalb des groessten Streu-Index liegen"
    );
    let game_seed = 20261048u64;
    let s0 = crate::net_mcts::derive_search_seed(game_seed, stream);
    let s1 = crate::net_mcts::derive_search_seed(game_seed, stream + 1);
    assert_ne!(s0, s1, "beide Startsetzungen brauchen verschiedene Suchstroeme");
    for ctr in 0..3u64 {
        let d = crate::net_mcts::derive_search_seed(game_seed, ctr);
        assert_ne!(d, s0, "Startsetzung 0 kollidiert mit Drafting-Zaehler {ctr}");
        assert_ne!(d, s1, "Startsetzung 1 kollidiert mit Drafting-Zaehler {ctr}");
    }
}

/// Die Suche liefert eine Setzung AUS DER KANDIDATENMENGE -- kein
/// erfundener Slot, keine belegte Zelle, keine Platte ausserhalb der
/// Auslage. Das ist die Legalitaets-Zusage, auf die sich
/// `RefereeGame::start_placement_apply_external` verlaesst (es prueft
/// gegen genau diese Menge).
#[test]
fn searched_start_placement_is_a_legal_candidate() {
    let path = crate::net::test_model_path("engine_test.onnx");
    let path = path.to_str().unwrap().to_string();
    let net = Net::load_auto(&path).unwrap_or_else(|e| {
        panic!("{path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht                     leer-gruen bestehen (Nutzer-Regel: nie leer gruen).")
    });
    let cfg = crate::net_mcts::SearchConfig::from_env();
    for seed in [7u64, 8, 9] {
        let state = fresh_state(seed);
        let first = state.current_player;
        let non_starter = 1 - first;
        let pi = if state.players[non_starter].start_tile_pending { non_starter } else { first };
        let legal = start_placement_kandidaten(&state, pi);
        assert!(!legal.is_empty(), "Testvoraussetzung: legale Startsetzungen vorhanden");
        let mut rng = StdRng::seed_from_u64(seed);
        // Kleines Budget: der Test prueft Legalitaet und Vertrag, nicht
        // Spielstaerke -- 24 Sims halten ihn unter einer Sekunde.
        let s = crate::net_mcts::search_start_placement(&net, &state, pi, 24, false, &mut rng, &cfg)
            .expect("Suche muss eine Setzung liefern");
        let (tid, r, c, rot) = s.chosen_placement();
        assert!(
            legal.iter().any(|(_, t, rr, cc, ro)| (*t, *rr, *cc, *ro) == (tid, r, c, rot)),
            "gesuchte Setzung ({tid},{r},{c},{rot}) steht nicht in den {} Kandidaten",
            legal.len()
        );
        assert_eq!(s.candidates.len(), legal.len(), "Kandidatenmenge muss vollstaendig sein");
        assert!(s.total_visits() > 0, "bei Budget > 0 muss mindestens ein Kandidat besucht sein");
        // Gumbel-Auslese: nur die Top-m werden ueberhaupt expandiert.
        let besucht = s.candidates.iter().filter(|k| k.visits > 0).count();
        assert!(
            besucht <= crate::net_mcts::gumbel_top_m_for_budget(24),
            "mehr Kandidaten besucht als die Gumbel-Wurzelbreite erlaubt"
        );
    }
}

/// Der RECORD-Vertrag (par.9c): `start_by_search` und
/// `policy_target_valid` stehen NUR bei gesuchter Setzung im Record, und
/// das Policy-Ziel ist dann eine Verteilung ueber mehrere Kandidaten
/// statt eines One-Hot. Bei Knopf 0 (`None`) ist der Record byte-gleich
/// zum Bestand -- genau dieselbe Zusage wie in
/// `a_randomized_start_placement_marks_its_record`.
/// Dazu, als Block: Knopf 0 bzw. kein Netz ergibt keine Such-Parameter, Knopf 1 mit Netz schon.
#[test]
fn searched_start_record_carries_the_contract_fields() {
    let path = crate::net::test_model_path("engine_test.onnx");
    let path = path.to_str().unwrap().to_string();
    let net = Net::load_auto(&path).unwrap_or_else(|e| {
        panic!("{path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht                     leer-gruen bestehen (Nutzer-Regel: nie leer gruen).")
    });
    let mut cfg = crate::net_mcts::SearchConfig::from_env();
    cfg.start_by_search = 1;
    let params = StartSearchParams::for_net(Some(&net), 32, &cfg, false, 41)
        .expect("Knopf 1 mit Netz muss Such-Parameter ergeben");

    // Bestand (Knopf 0): keines der beiden Felder.
    let mut rng = StdRng::seed_from_u64(99);
    let mut legacy = fresh_game(41);
    let legacy_rec = start_placement_step_with_random_p(&mut legacy, &mut rng, 0.0, None)
        .expect("Startsetzung muss gelingen");
    assert!(!legacy_rec.contains_key("start_by_search"));
    assert!(!legacy_rec.contains_key("policy_target_valid"));
    assert_eq!(legacy_rec["policy"][0]["action"]["type"], json!("dome"));

    // Knopf 1: beide Felder, andere Aktionsform, Verteilung statt One-Hot.
    let mut rng = StdRng::seed_from_u64(99);
    let mut game = fresh_game(41);
    let rec = start_placement_step_with_random_p(&mut game, &mut rng, 0.0, Some(params))
        .expect("Startsetzung muss gelingen");
    assert_eq!(rec.get("start_by_search"), Some(&json!(true)));
    assert_eq!(rec.get("policy_target_valid"), Some(&json!(true)));
    let policy = rec["policy"].as_array().expect("policy ist ein Feld");
    assert!(!policy.is_empty(), "Policy-Ziel darf nicht leer sein");
    let sum: f64 = policy.iter().map(|e| e["prob"].as_f64().unwrap_or(0.0)).sum();
    assert!((sum - 1.0).abs() < 1e-9, "Besuchsverteilung muss auf 1 normiert sein, ist {sum}");
    // Die Aktions-IDs muessen TRENNEN -- das ist der ganze Grund fuer die
    // `choose_dome_slot`-Form (der Record-Schluessel `dome` faellt in
    // `action_to_id` auf 405, siehe net_mcts.rs::start_slot_action_id).
    for entry in policy {
        let a = &entry["action"];
        assert_eq!(a["type"], json!("choose_dome_slot"));
        assert_eq!(a["is_start"], json!(true));
        let id = action_to_id(a);
        assert!((328..=354).contains(&id), "Start-Aktion muss in der Slot-Familie liegen, ist {id}");
    }
    let valids = rec["valid_actions"].as_array().expect("valid_actions ist ein Feld");
    assert!(
        valids.iter().all(|a| a["type"] == json!("choose_dome_slot")),
        "die Maske muss dieselbe Aktionsform tragen wie das Ziel"
    );

    // Knopf 0 = KEINE Aenderung am Aufrufpfad: `StartSearchParams::for_net`
    // liefert `None`, egal ob ein Netz da ist. Damit steht strukturell fest,
    // dass bei Default-Knopfstellung KEIN Suchaufruf entstehen KANN -- die
    // Bedingung steht nur an dieser einen Stelle (siehe Doku der Funktion).
    {
        let mut cfg = crate::net_mcts::SearchConfig::from_env();
        cfg.start_by_search = 0;
        let path = crate::net::test_model_path("engine_test.onnx");
        let path = path.to_str().unwrap().to_string();
        let net = Net::load_auto(&path).unwrap_or_else(|e| {
            panic!("{path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht                     leer-gruen bestehen (Nutzer-Regel: nie leer gruen).")
        });
        assert!(
            StartSearchParams::for_net(Some(&net), 64, &cfg, false, 1).is_none(),
            "Knopf 0 darf auch MIT Netz keine Such-Parameter ergeben"
        );
        cfg.start_by_search = 1;
        assert!(
            StartSearchParams::for_net(None, 64, &cfg, false, 1).is_none(),
            "ohne Netz (Heuristik-Seite) darf auch Knopf 1 keine Such-Parameter ergeben --              sonst bewegte sich der Elo-Anker"
        );
        assert!(
            StartSearchParams::for_net(Some(&net), 64, &cfg, false, 1).is_some(),
            "Knopf 1 MIT Netz muss suchen"
        );
    }
}

/// Kern des Auftrags 2026-09-12: die Startsetzungs-SUCHE fasst den
/// Partie-RNG NICHT an. Gemessen am direktesten Ende -- nach der Setzung
/// muessen die naechsten Ziehungen aus `rng` bei Knopf 1 dieselben sein
/// wie bei Knopf 0.
///
/// Warum das die tragende Eigenschaft ist: aus `rng` gezogen verschoebe
/// die Suche jede spaetere BEDINGTE Ziehung der Partie (Beutel-Nachfuellen
/// aus dem Turm, monochromer Redraw der grossen Fabrik). Die Partie waere
/// dann aus ihrem eigenen Log nicht mehr nachspielbar, und eine gepaarte
/// Arena waere ab der ersten Turm-Nachfuellung entpaart -- genau der
/// Befund, mit dem der Aufzeichnungs-Zweig hier umgebaut wurde.
///
/// Mehrere Ziehungen statt einer: ein verschobener Strom kann in EINEM
/// Wert zufaellig uebereinstimmen, in acht nicht.
#[test]
fn the_start_search_leaves_the_game_rng_untouched() {
    let path = crate::net::test_model_path("engine_test.onnx");
    let path = path.to_str().unwrap().to_string();
    let net = Net::load_auto(&path).unwrap_or_else(|e| {
        panic!("{path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht                     leer-gruen bestehen (Nutzer-Regel: nie leer gruen).")
    });
    let mut cfg = crate::net_mcts::SearchConfig::from_env();
    cfg.start_by_search = 1;
    let params = StartSearchParams::for_net(Some(&net), 32, &cfg, false, 41)
        .expect("Knopf 1 mit Netz muss Such-Parameter ergeben");

    // Knopf 0: der Bestandspfad, der den Partie-RNG nie angefasst hat.
    let mut rng_off = StdRng::seed_from_u64(99);
    let mut game_off = fresh_game(41);
    start_placement_step_with_random_p(&mut game_off, &mut rng_off, 0.0, None)
        .expect("Startsetzung muss gelingen");

    // Knopf 1: dieselbe Ausgangsstellung, derselbe RNG-Seed, aber gesucht.
    let mut rng_on = StdRng::seed_from_u64(99);
    let mut game_on = fresh_game(41);
    let rec = start_placement_step_with_random_p(&mut game_on, &mut rng_on, 0.0, Some(params))
        .expect("Startsetzung muss gelingen");
    assert_eq!(
        rec.get("start_by_search"),
        Some(&json!(true)),
        "Testvoraussetzung: es muss wirklich gesucht worden sein, sonst ist der Test leer gruen"
    );

    let after_off: Vec<u64> = (0..8).map(|_| rng_off.next_u64()).collect();
    let after_on: Vec<u64> = (0..8).map(|_| rng_on.next_u64()).collect();
    assert_eq!(
        after_off, after_on,
        "die Startsetzungs-Suche hat aus dem Partie-RNG gezogen -- ab der ersten \
         Turm-Nachfuellung spielt diese Partie anderes Material als der Arm ohne Suche"
    );
}
