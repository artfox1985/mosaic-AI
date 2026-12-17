//! Die gemeinsame Partie-Schleife `unified_game_loop` (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// DIE eine Spielschleife hinter den vier oeffentlichen Einstiegen.
/// Struktur je Phase identisch zu den vorherigen vier Kopien; alle
/// pfadspezifischen Unterschiede kommen als [`GameLoopConfig`] herein.
/// `rng` bleibt NUR fuer echte Spielzustands-Ereignisse zustaendig
/// (`Game::start`, `EndTiling`-Refill, Label-Sampling) -- die Suche zieht
/// aus dem je Entscheid abgeleiteten Such-RNG (PREREG_search_rng_split.md).
pub(super) fn unified_game_loop<R: Rng + ?Sized>(
    scoring_ids: Vec<usize>,
    names: [String; 2],
    first_player: usize,
    rng: &mut R,
    mut cfg: GameLoopConfig<'_>,
) -> LoopOutput {
    let mut game = match cfg.start_state.take() {
        // Seeding (par.3): der Zustand ist vollstaendig (inkl.
        // scoring_tile_ids/current_player); `Game` ist ein reiner
        // Zustands-Traeger (game.rs:669), kein weiterer Setup noetig.
        Some(state) => Game { state },
        None => Game::start(names, first_player, scoring_ids, rng),
    };
    // Weg A / R3 (`PREREG_moon_stack_order.md` par.12.6 Bauvorgabe 1,
    // `PREREG_dome_return_order.md` par.12.7): die EINZIGE Stelle, an der die
    // beiden zusaetzlichen Entscheidungsknoten eingeschaltet werden -- je Seite,
    // abhaengig allein von der Policy-Breite IHRES Netzes (aus dem ONNX
    // gelesen). `tiling_net` IST das Netz dieser Seite: jede Netz-Seite tragt es
    // (`Some`), jede Heuristik-Seite `None` (geprueft an allen acht
    // `PlayerLoopConfig`-Konstruktionsstellen). Damit gilt:
    //
    //   * Heuristik-Seite / Elo-Anker -> `false`, kein Knoten, bitidentisch;
    //   * 406er-Netz (Champion v28-b02, Anker-Kader, v29-Arme, v27-b01)
    //     -> `false`, kein Knoten, bitidentisch;
    //   * 414er-Netz -> `true`, Knoten an.
    //
    // Auch bei `start_state` (Seeding) gesetzt: der Zustand kommt aus einem
    // Record und traegt das Feld nicht (`json_to_state` setzt `false`).
    for pi in 0..crate::state::NUM_PLAYERS {
        game.state.extended_action_nodes[pi] = cfg.players[pi]
            .tiling_net
            .is_some_and(crate::net_mcts::net_supports_extended_action_nodes);
        // K2-Tor (Anker-Variante A, `PREREG_entity_search_generations.md` par.3):
        // dieselbe Seitenregel. Heuristik-Seite -> aus (alter zusammengelegter
        // Wahlzug, Anker bitidentisch); Netz mit Zusatzknoten -> an, der
        // Stapelzug laeuft dann ueber die Schleife (`stack_move_decided_by_loop`),
        // "aufhoeren" bekommt eigene Suche und eigenen Record.
        game.state.stack_stop_node[pi] = cfg.players[pi]
            .tiling_net
            .is_some_and(crate::net_mcts::net_supports_stack_stop_node);
    }
    // par.9g: der Diagnose-Zaehler der Mondstapel-Nachsuche ist thread-lokal und
    // ueberlebt die Partie. Hier verworfen, damit die Zahl unten GENAU zu dieser
    // Partie gehoert -- auch wenn ein anderer Pfad (Referee-Worker) ihn gefuellt
    // und nie ausgelesen hat. Bei ausgeschalteter Nachsuche ist das ein
    // Cell-Lesezugriff und sonst nichts.
    let _ = crate::net_mcts::take_moon_order_diag();
    // PREREG_tree_reuse.md: gleiche Begruendung; bei Knopf aus ein Cell-Zugriff.
    let _ = crate::net_mcts::take_tree_reuse_diag();
    // par.4d Arm R2: Beleg-Zaehler je Knotenart, gleiche Begruendung.
    let _ = crate::net_mcts::take_node_sims_diag();
    // Ast W (par.4b): Beleg `[world_check]`, gleiche Begruendung.
    let _ = crate::net_mcts::take_world_check_diag();
    // K6 (par.4 K6b): Zaehler der Stapel-Zufallsknoten, gleiche Begruendung.
    let _ = crate::net_mcts::take_stack_chance_diag();
    // par.4i-d ST: Zaehler der Tiling-Grenze, gleiche Begruendung.
    let _ = crate::net_mcts::take_tiling_leaf_diag();
    // par.4i S0: Tiling-Zaehler je Brett und Runde, nur gefuehrt (und am Ende
    // als `[tiling_s0]` geloggt), wenn eine Seite `tiling_value_select` setzt.
    let tiling_s0_flags = [cfg.players[0].tiling_value_select, cfg.players[1].tiling_value_select];
    let tiling_s0_any = tiling_s0_flags[0] || tiling_s0_flags[1];
    let mut tiling_s0_stats: [[TilingRoundStats; 5]; 2] = [[TilingRoundStats { chips_held: -1, ..Default::default() }; 5]; 2];
    // par.4i-b S1: Zellwahl-Zaehler je Brett und Runde 1-4 (`[Entscheide,
    // davon andere Zelle]`), am Ende als `[tiling_s1]` geloggt, nur wenn eine
    // Seite die Zellwahl WIRKLICH hat (Feld gesetzt UND Netz mit Tor) -- sonst
    // bleibt das Log bitgleich.
    let tiling_s1_flags = [0usize, 1].map(|p| {
        cfg.players[p].tiling_policy
            && cfg.players[p].tiling_search_sims == 0
            && cfg.players[p].tiling_net.is_some_and(crate::net_mcts::net_supports_tiling_policy)
    });
    let tiling_s1_any = tiling_s1_flags[0] || tiling_s1_flags[1];
    let mut tiling_s1_stats: [[[u32; 2]; 4]; 2] = [[[0; 2]; 4]; 2];
    // par.4i S2: dasselbe fuer die Minisuche (`[Entscheide, davon andere
    // Zelle, Vorwaertspaesse]`), Logzeile `[tiling_s2]` nur, wenn eine Seite S2
    // wirklich hat (Sims > 0 UND Netz mit Tor); sonst bleibt das Log bitgleich.
    // Eine Seite mit S2 zaehlt nicht als S1-Seite (S2 hat Vorrang).
    let tiling_s2_sims = [0usize, 1].map(|p| {
        if cfg.players[p].tiling_net.is_some_and(crate::net_mcts::net_supports_tiling_policy) {
            cfg.players[p].tiling_search_sims
        } else {
            0
        }
    });
    let tiling_s2_any = tiling_s2_sims[0] > 0 || tiling_s2_sims[1] > 0;
    let mut tiling_s2_stats: [[[u32; 3]; 4]; 2] = [[[0; 3]; 4]; 2];
    // par.4i-c SR5: Zaehler der Runde-5-Aufzaehlung je Brett, Logzeile
    // `[tiling_r5]` nur, wenn eine Seite das Feld setzt (sonst Log bitgleich).
    let tiling_r5_flags = [cfg.players[0].round5_tiling_enumeration, cfg.players[1].round5_tiling_enumeration];
    let tiling_r5_any = tiling_r5_flags[0] || tiling_r5_flags[1];
    let mut tiling_r5_stats: [Round5EnumerationStats; 2] = [Round5EnumerationStats::default(); 2];
    let mut records: Vec<Map<String, Value>> = Vec::new();
    // Rundenübergangs-Trainingsziel (siehe round_transition.rs): je Runde N
    // ein per Chance-Node-Sampling gemitteltes Blattwert-Paar, gespeichert
    // unter der Rundennummer VOR dem Übergang. Ergänzt `scores`/`winner`
    // additiv (Stempel-Schleife unten), KEIN Ersatz dafür.
    let mut round_transition_values: std::collections::HashMap<u32, [f64; 2]> =
        std::collections::HashMap::new();
    // Punkt 6 (`evaluations/value head tests.txt`): TD-Bootstrap-Ziel
    // zusätzlich zum vollen `round_transition_value`.
    let mut bootstrap_values: std::collections::HashMap<u32, [f64; 2]> =
        std::collections::HashMap::new();
    // τ-Annealing (`net_mcts::tau_argmax_from_move`): fortlaufender
    // 1-BASIERTER Halbzug-Zaehler NUR echter Drafting-Entscheide (beide
    // Spieler zusammen; StartPlacement/Tiling erhoehen ihn nicht) -- Seed-
    // Zaehler der Self-Play-Pfade.
    let mut move_number: u64 = 0;
    // Weg C (`PREREG_start_position_seeding.md` par.9h): 1-BASIERTER Zaehler
    // der echten Drafting-Entscheide INNERHALB der laufenden Runde (beide
    // Spieler zusammen, Rundenwechsel setzt zurueck). Die
    // Eroeffnungsplatzierung zaehlt NICHT mit -- sie laeuft im
    // `start_tile_pending`-Zweig, der auch `move_number` nicht erhoeht, und
    // ist als Abzweigstelle fuer BEIDE Wege ausgeschlossen. Genau die
    // Grundmenge und Einheit, ueber der `DEVIATE_ROUND_MASS`/`DEVIATE_DECAY`
    // gemessen sind. Reiner Zaehler ohne Nebenwirkung: er kostet nichts,
    // wenn kein Knopf aktiv ist (kein RNG-Griff, kein Klon).
    let mut round_move_index: u64 = 0;
    // Runde, auf die sich `round_move_index` gerade bezieht (0 = noch keine).
    let mut round_of_move_index: u32 = 0;
    // Alle-Schritte-Zaehler der Arena-Pfade (StartPlacement+Drafting+Tiling);
    // im Summary-Modus zugleich das `steps`-Ausgabefeld.
    let mut steps = 0u32;
    let mut guard = 0u32;
    let t_start = std::time::Instant::now();
    let recording = matches!(cfg.mode, LoopMode::Records { .. });
    // Weg C (`PREREG_start_position_seeding.md` par.9c/par.9h): AN WELCHER
    // STELLE dieser Partie genau ein Drafting-Zug von der Suche abweicht --
    // als PAAR (Runde, Index innerhalb der Runde), gezogen aus der gemessenen
    // Verteilung (`DEVIATE_ROUND_MASS` x `DEVIATE_DECAY`). Nur der
    // Netz-Self-Play setzt `deviate_net`; bei `None` werden die
    // `MOSAIC_DEVIATE_*`-Getter gar nicht aufgerufen, und bei Default-AUS
    // (`MOSAIC_DEVIATE_PROB=0`) liefert `deviation_site` `None`, OHNE eine
    // einzige Zufallszahl zu ziehen -- weder der Partie-RNG noch ein
    // abgeleiteter Strom wird beruehrt.
    let deviate_at: Option<(u32, u64)> =
        cfg.deviate_net.and_then(|_| deviation_site(cfg.game_seed, deviate_prob()));
    // Weg B (`PREREG_start_position_seeding.md` par.9f): ob DIESE Partie
    // ueberhaupt einen Ausflug-Kandidaten sammelt. Nur der Netz-Self-Play
    // setzt `excursion_branch`; bei `None` wird `excursion_gate` gar nicht
    // erst aufgerufen (kurzschliessendes `&&`), und bei Default-AUS
    // (`MOSAIC_EXCURSION_PROB=0`) liefert `excursion_gate` `false` OHNE eine
    // einzige Zufallszahl zu ziehen -- exakt dasselbe Muster wie `deviate_at`
    // oben.
    let excursion_active: bool = cfg.excursion_branch.is_some() && excursion_gate(cfg.game_seed);
    let excursion_profile: [f64; 5] = excursion_profile_env();
    // PREREG_targeted_branching.md par.7: Abzweig-Gewicht nach der
    // Policy-Diskrepanz statt nach der Aktionszahl (Default aus = Bestand).
    let excursion_kl_mode: bool = excursion_kl_weight_enabled();
    // Laufende Gewichtsumme des gewichteten Reservoir-Samplings (Reservoir-
    // Groesse 1): `S += w_i`, mit Wahrscheinlichkeit `w_i / S` ersetzt der
    // aktuelle Halbzug den bisherigen Kandidaten (siehe Modulkommentar vor
    // `EXCURSION_SEED_DISTINGUISHER`).
    let mut reservoir_weight_sum: f64 = 0.0;
    // K3 (`PREREG_entity_deviation_excursion_benefit.md` par.9): die WIRKLICH
    // gespielte Abweichung dieser Partie (hoechstens eine je Schleifenaufruf),
    // `None` = keine, dann auch kein Record-Feld (Bestand bytegleich).
    let mut deviation_site_rec: Option<DeviationSite> = None;
    // Grund eines vorzeitigen Abbruchs (Schrittlimit/Haenger-Alarm), `None`
    // bei regulaerem Ende. Landet im Summary-Ergebnis als `abort_reason`.
    let mut abort: Option<GameAbort> = None;
    // Klasse W (Bauplan 4.6): Zahl der bisher erzwungenen Platten der
    // Wuerfel-Seite (Record-Feld `forced_domes_before`, Strom-Zaehler), die
    // Kosten des letzten erzwungenen Zugs, die am NAECHSTEN Record landen (F9),
    // und die Tupel der `[dome_dice]`-Zeile. Bei `dome_dice == None` bleiben
    // alle drei unbenutzt.
    let mut forced_domes: u32 = 0;
    let mut pending_dice_cost: Option<Value> = None;
    let mut dice_diag: Vec<String> = Vec::new();
    loop {
        guard += 1;
        if let Some(hb) = cfg.move_heartbeat {
            hb.fetch_add(1, Ordering::Relaxed);
        }
        // Abbruch: deterministisches Schrittlimit, Wanduhr nur noch als
        // Haenger-Alarm (siehe [`MAX_GAME_STEPS`]). Bricht pathologische
        // Nicht-Terminierungen ab, statt den ganzen Lauf zu blockieren --
        // und meldet es laut, statt still einen Zwischenstand zu liefern.
        if let Some(a) = game_loop_abort(guard, cfg.max_steps, t_start, cfg.hang_alarm_secs) {
            report_game_abort(a, cfg.game_seed, steps, t_start);
            abort = Some(a);
            break;
        }
        match game.state.phase {
            Phase::StartPlacement | Phase::Drafting => {
                if game.state.players.iter().any(|p| p.start_tile_pending) {
                    // par.9c: WELCHE Seite setzt, entscheidet die
                    // Nicht-Starter-zuerst-Regel -- dieselbe Herleitung wie im
                    // Arena-Zweig unten und in `start_placement_step`. Hier
                    // vorgezogen, weil die Startsetzungs-Suche eine Eigenschaft
                    // GENAU DIESER Seite ist (`cfg.players[pi]`), nicht der
                    // Partie.
                    let first_now = game.state.current_player;
                    let non_starter_now = 1 - first_now;
                    let pending_pi = if game.state.players[non_starter_now].start_tile_pending {
                        non_starter_now
                    } else if game.state.players[first_now].start_tile_pending {
                        first_now
                    } else {
                        break;
                    };
                    let start_search = cfg.players[pending_pi].start_search;
                    if recording {
                        // Self-Play-Pfade: Startplatzierung MIT Trainings-Record.
                        // Klasse W: Startplatte normal (Nutzer "Start normal"),
                        // nur das Zaehlerfeld kommt dazu.
                        // par.5d: Runde des Record-Zustands (vor dem Schritt).
                        let record_round = game.state.round_number;
                        // DAgger: Startsetzungs-Suche des Lehrers mit eigenem
                        // Strom (Partie-Seed ^ Lehrer-Distinguisher), nur wenn
                        // seine Spec ebenfalls per Suche setzt.
                        let teacher_start = cfg.teacher.and_then(|t| {
                            StartSearchParams::for_net(
                                Some(t.net),
                                t.sims,
                                &t.search_config,
                                t.add_root_noise,
                                cfg.game_seed ^ TEACHER_SEED_DISTINGUISHER,
                            )
                        });
                        match start_placement_step_with_teacher(
                            &mut game,
                            rng,
                            start_slot_random_p(),
                            start_search,
                            teacher_start,
                        ) {
                            Some(mut rec) => {
                                if let Some(dd) = &cfg.dome_dice {
                                    stamp_dome_dice_counters(
                                        &mut rec,
                                        forced_domes,
                                        &mut pending_dice_cost,
                                        record_round,
                                        dd.last_round(),
                                    );
                                }
                                records.push(rec)
                            }
                            None => break,
                        }
                    } else {
                        // Arena-Pfade: Startplatzierung ohne Aufzeichnung
                        // (inkl. der historisch abweichenden Abbruch-Kanten:
                        // `let _ = apply_start_placement` statt `.ok()?`).
                        let pi = pending_pi;
                        // par.9c: bei Knopf 1 und Netz-Seite entscheidet die
                        // Suche; `search_start_placement` liefert `None`, wenn
                        // es keinen legalen Kandidaten gibt -- dann greift der
                        // Bestandspfad darunter, kein stiller Abbruch. Bei
                        // Knopf 0 ist `start_search` `None` und der
                        // `or_else`-Zweig ist der EINZIGE gelaufene Code:
                        // bitidentischer Bestand (kein eigener Strom gezogen,
                        // `rng` unberuehrt -- der Elo-Anker bewegt sich nicht).
                        //
                        // EIGENER Suchstrom statt `rng`: Begruendung und
                        // Schritt-Konvention stehen bei
                        // `search_start_placement_isolated`.
                        let placement = start_search
                            .and_then(|p| {
                                search_start_placement_isolated(&p, &game.state, pi)
                                    .map(|s| s.chosen_placement())
                            })
                            .or_else(|| choose_start_placement(&game.state, pi));
                        match placement {
                            Some((tid, r, c2, rot)) => {
                                let _ = apply_start_placement(&mut game.state, pi, tid, r, c2, rot);
                            }
                            None => break,
                        }
                    }
                    steps += 1;
                } else if game.state.phase == Phase::Drafting {
                    // ZUERST erhoehen, dann verwenden -> der erste Entscheid
                    // dieser Partie ist Zug 1 (1-basiert, Konvention aus
                    // `evaluations/actions_per_round.md`).
                    move_number += 1;
                    // Weg C (par.9h): Index INNERHALB der Runde, gleiche
                    // "erst erhoehen, dann verwenden"-Konvention wie
                    // `move_number`. Rundenwechsel setzt zurueck; der erste
                    // Entscheid einer Runde ist Index 1.
                    if game.state.round_number != round_of_move_index {
                        round_of_move_index = game.state.round_number;
                        round_move_index = 0;
                    }
                    round_move_index += 1;
                    let player = game.state.current_player;
                    let pcfg = &cfg.players[player];
                    // Markierung der Rueckgabe-Streuung. Je Halbzug frisch; gesetzt
                    // entweder vom Knoten-Weg (unten, direkt nach dem Entscheid) oder
                    // vom Aufloeser (`apply_return_order_random`). Sie landet als
                    // Record-Feld `return_order_randomized` und ist die Grundlage der
                    // Policy-Maske im Datensatzbau (PREREG_dome_return_order.md 12.12
                    // Schritt 3): ein gestreuter Entscheid darf kein Policy-Ziel tragen.
                    let return_order_randomized = std::cell::Cell::new(false);
                    let actions = drafting_actions(&game.state);
                    // PREREG_search_rng_split.md: EIN eigener, aus (game_seed,
                    // Zaehler) abgeleiteter RNG fuer den GESAMTEN Entscheid
                    // dieses Halbzugs -- Zaehler-Konvention je Pfad-Familie,
                    // siehe `seed_from_steps`-Doku.
                    let seed_ctr = if cfg.seed_from_steps { steps as u64 } else { move_number };
                    // K8 (`PREREG_entity_g3_window.md` par.7): derselbe Wert geht
                    // als Record-Feld `search_seed` in den Drafting-Record.
                    let search_seed = crate::net_mcts::derive_search_seed(cfg.game_seed, seed_ctr);
                    let mut search_rng = StdRng::seed_from_u64(search_seed);
                    let valid_actions: Option<Vec<Value>> = if recording {
                        Some(actions.iter().map(|a| action_to_env_dict(&game.state, a)).collect())
                    } else {
                        None
                    };
                    let mut d = pcfg.agent.decide(&game.state, &actions, &mut search_rng, move_number);
                    // ── Rueckgabe-Streuung im KNOTEN-Weg (2026-09-19) ──────────────
                    // Der Knopf MOSAIC_RETURN_ORDER_RANDOM_P sass bis hierher
                    // AUSSCHLIESSLICH im Sammelaufloeser (`apply_return_order_random`),
                    // und den betritt seit dem Knoten-Entscheid vom 2026-09-18 keine
                    // Seite mehr mit aktivem Tor -- unter MOSAIC_STACK_DRAW_RESEARCH=1
                    // sogar gar keine. Er war damit in der Erzeugung wirkungslos
                    // (PREREG_dome_return_order.md 12.12, gemessen in
                    // PREREG_v30_window.md par.9). Hier steht er an der Stelle, an der
                    // die Rueckgabe HEUTE entschieden wird.
                    //
                    // Reichweite wie beim Vorbild MOSAIC_START_SLOT_RANDOM_P: nur im
                    // aufzeichnenden Zweig, nur wenn die Aktionsliste SORTENREIN aus
                    // ChooseReturnFirst besteht (game.rs:767-770 fuellt sie so und kehrt
                    // zurueck), nur in den Runden 1..4 und nur ab
                    // RETURN_ORDER_MIN_REST Restplatten -- dieselben drei Bedingungen,
                    // die par.11b fuer den Aufloeser-Weg festgelegt hat.
                    //
                    // Der Zufall kommt aus einem EIGENEN Strom (Muster
                    // PREREG_search_rng_split): derive_search_seed ueber
                    // game_seed ^ RETURN_ORDER_NODE_SEED_DISTINGUISHER und move_number.
                    // Der Partie-RNG bleibt unberuehrt, die Partie also
                    // seed-reproduzierbar, und bei p = 0 wird KEINE Zahl gezogen.
                    if recording
                        && return_order_random_p() > 0.0
                        && actions.len() >= 2
                        && actions.iter().all(|a| matches!(a, Action::ChooseReturnFirst(_)))
                        && return_order_round_allowed(game.state.round_number)
                    {
                        if let Some(pending) = game.state.pending_return_order.as_ref() {
                            if pending.rest_in_draw_order.len() >= RETURN_ORDER_MIN_REST {
                                let mut rng = StdRng::seed_from_u64(
                                    crate::net_mcts::derive_search_seed(
                                        cfg.game_seed ^ RETURN_ORDER_NODE_SEED_DISTINGUISHER,
                                        move_number,
                                    ),
                                );
                                if rng.random::<f64>() < return_order_random_p() {
                                    let idx = rng.random_range(0..actions.len());
                                    d.chosen = actions[idx].clone();
                                    return_order_randomized.set(true);
                                }
                            }
                        }
                    }
                    // Baustein 1 (par.5 "wie oft greift der Bauer"): additiv,
                    // NUR wenn der Aufrufer einen Zaehler bereitstellt. Zaehlt
                    // den ENTSCHEID des Agenten, steht deshalb VOR der
                    // Abweichung unten (die den Vorzug nicht neu bewertet, nur
                    // die gespielte Aktion ersetzt).
                    if let Some(cell) = cfg.preference_hits {
                        if d.preference.is_some() {
                            let mut counts = cell.get();
                            counts[player] += 1;
                            cell.set(counts);
                        }
                    }
                    // Abweichung: GENAU EIN Halbzug je Partie weicht ab.
                    // Ersetzt AUSSCHLIESSLICH die gespielte Aktion --
                    // `d.policy` bleibt die Besuchsverteilung der regulaeren
                    // Suche (die ohnehin gelaufen ist), es entsteht kein
                    // zweiter Datensatzstrom und keine zweite Partie. Muss VOR
                    // der Record-Vorbereitung stehen: `moon_order_target` und
                    // der Spaltenbau-Trace lesen `d.chosen`, und beide sollen
                    // die TATSAECHLICH gespielte Aktion beschreiben.
                    // Zufallsquelle: eigener, aus `game_seed` abgeleiteter
                    // Strom (siehe `deviation_site`) -- die Kandidatenziehung
                    // verschiebt weder den Partie-RNG noch den Such-RNG dieses
                    // Halbzugs, aus dem gleich `moon_order_target` zieht.
                    // WAECHTER (Koordinator 2026-09-07, nach dem Bau-Bericht): greift der
                    // Bauer-/Kuppel-Vorzug, ist `d.policy` ein EIN-HOT-Demonstrationsziel
                    // auf genau die vorgezogene Aktion (`NetSelfPlayAgent::decide`, oben).
                    // Eine Abweichung davon liesse das Ziel auf einen Zug zeigen, der nie
                    // gespielt wurde -- stille Trainingsdaten-Korruption. In diesem Fall
                    // wird NICHT abgewichen; die Partie hat dann keine Abweichung, was
                    // die Rate leicht unter den eingestellten Wert druecken kann (im
                    // Bericht je Lauf sichtbar, weil die `[deviate]`-Zeile fehlt).
                    // GILT AUCH FUER DEN AUSFLUG: greift an seinem ersten
                    // Halbzug der Vorzug, weicht er nicht ab und spielt die
                    // Stellung nur greedy nach. Weil die Vorzugsketten
                    // thread-lokalen Zustand fuehren und der Ausflug in einem
                    // FRISCHEN Thread laeuft, ist das nicht dadurch
                    // ausgeschlossen, dass die Abzweigstelle in der
                    // Hauptpartie vorzugsfrei war.
                    //
                    // ZWEI Quellen, EIN Mechanismus (Umbau 2026-09-07): Weg C
                    // trifft die aus der gemessenen Verteilung gezogene Stelle
                    // (Runde UND Index innerhalb der Runde muessen passen),
                    // Weg B erzwingt sie am ERSTEN Halbzug des Ausflugs. Bei
                    // Gleichstand (nur moeglich, wenn BEIDE Knoepfe aktiv sind
                    // und Weg C zufaellig auf Runde/Index des Ausflug-Starts
                    // faellt) gewinnt der Ausflug -- er ist die Existenzgrund-
                    // lage dieses Partie-Aufrufs. Beide Quellen haben ihren
                    // EIGENEN Zufallsstrom (Distinguisher + Zaehler), damit
                    // sie sich nicht ins Gehege kommen.
                    let deviate_stream: Option<(u64, u64, &'static str)> =
                        if excursion_deviates_here(cfg.is_excursion, move_number) {
                            Some((
                                EXCURSION_SEED_DISTINGUISHER,
                                EXCURSION_DEVIATION_COUNTER,
                                "ausflug",
                            ))
                        } else if deviate_at == Some((game.state.round_number, round_move_index)) {
                            Some((DEVIATE_SEED_DISTINGUISHER, move_number, "wegc"))
                        } else {
                            None
                        };
                    if let Some((distinguisher, seed_counter, quelle)) = deviate_stream {
                        if d.preference.is_none() {
                            // par.7 (Exploiter): das Netz der abweichenden Seite.
                            if let Some(net) = cfg.deviate_net.map(|nets| nets[player]) {
                                let want = deviate_candidates();
                                let mut deviate_rng =
                                    StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(
                                        cfg.game_seed ^ distinguisher,
                                        seed_counter,
                                    ));
                                // par.9k (2026-09-09): der Suchzug ist aus der
                                // Kandidatenmenge AUSGESCHLOSSEN -- fuer BEIDE
                                // Quellen. Eine "Abweichung", die den Suchzug
                                // reproduziert, ist in beiden Faellen keine:
                                // beim Ausflug (Weg B) bricht sie die Zusage
                                // "genau EIN Zug anders" (gemessen 11 % von
                                // 200 Paaren), bei Weg C ersetzt sie `d.chosen`
                                // durch sich selbst und die Partie ist trotz
                                // `[deviate]`-Zeile unabgewichen.
                                let search_action = d.chosen.clone();
                                // Klasse W (par.3b Punkt 5): an einem Wuerfel-
                                // Knoten waehlt die Abweichung aus der
                                // ZUSAMMENGEFASSTEN Wurzelliste ("Platte legen"
                                // als eine Kante). Sonst (Bestand, G-Seite,
                                // Knopf aus) kein Klon, dieselbe Liste wie bisher.
                                let dice_collapsed: Option<(Vec<Action>, Action)> = cfg
                                    .dome_dice
                                    .as_ref()
                                    .filter(|dd| dd.side == player && dome_dice_open_state(&game.state, dd.last_round()))
                                    .map(|_| collapse_plate_actions_for_deviation(&actions, &search_action));
                                let (dev_actions, dev_exclude): (&[Action], &Action) = match &dice_collapsed {
                                    Some((list, excl)) => (list.as_slice(), excl),
                                    None => (actions.as_slice(), &search_action),
                                };
                                let pool_len =
                                    dev_actions.iter().filter(|a| *a != dev_exclude).count();
                                if let Some(a) = deviation_best_action(
                                    net,
                                    &game.state,
                                    dev_actions,
                                    player,
                                    want,
                                    Some(dev_exclude),
                                    &mut deviate_rng,
                                ) {
                                    if quelle == "ausflug" {
                                        if let Some(cell) = cfg.excursion_deviated {
                                            cell.set(true);
                                        }
                                    }
                                    // K3 (par.9): der Record DIESES Entscheids
                                    // wird gleich unten als naechster gepusht,
                                    // sein Index ist also `records.len()`.
                                    if recording {
                                        deviation_site_rec = Some(DeviationSite {
                                            source: if quelle == "ausflug" { "excursion" } else { "wegc" },
                                            site: BranchSite {
                                                move_number,
                                                round: game.state.round_number,
                                                round_index: round_move_index,
                                            },
                                            player,
                                            record_index: records.len(),
                                        });
                                    }
                                    // Zuordnung als Log-Zeile, nicht als
                                    // Record-Feld -- derselbe Praezedenzfall
                                    // wie `[seed_position]`/`[asym_vorzug]`
                                    // (par.6: das Record-Schema hat mehrere
                                    // Python-Konsumenten). Nur bei aktivem
                                    // Knopf, also hoechstens einmal je Partie.
                                    eprintln!(
                                        "[deviate] quelle={} seed={} move={} runde={} index={} \
                                         player={} legal={} candidates={}",
                                        quelle,
                                        cfg.game_seed,
                                        move_number,
                                        game.state.round_number,
                                        round_move_index,
                                        player,
                                        actions.len(),
                                        want.max(2).min(pool_len)
                                    );
                                    d.chosen = a;
                                }
                            }
                        }
                    }
                    // Weg B (par.9f): gewichtetes Reservoir-Sampling der EINEN
                    // Ausflug-Abzweigstelle. Gewicht = Rundenprofil (Value-
                    // Kopf-Unsicherheit) * Zahl der legalen Aktionen an
                    // DIESEM Halbzug. WAECHTER exakt wie beim Weg-C-Block
                    // oben (`d.preference.is_none()`): greift der Bauer-/Kuppel-
                    // Vorzug, ist `d.policy` ein Ein-Hot-Demonstrationsziel --
                    // eine alternative Fortsetzung ab hier waere kein
                    // sinnvoller Ausflug. Klont "Stellung A" -- den Zustand
                    // VOR dieser Wahl, also VOR dem Apply unten.
                    //
                    // PREREG_targeted_branching.md par.7: bei
                    // `MOSAIC_EXCURSION_KL_WEIGHT=1` ersetzt die Policy-
                    // Diskrepanz `d.policy_kl` die Aktionszahl
                    // ([`excursion_branch_weight`]); ohne Diskrepanz (keine
                    // echte Suche) ist das Gewicht 0 -- dieselbe strukturelle
                    // Sperre wie Runde 5, keine Zufallszahl. Bei Knopf 0 rechnet
                    // `excursion_branch_weight` exakt den Bestandsausdruck.
                    if let Some(cell) = cfg.excursion_branch {
                        if excursion_active && d.preference.is_none() {
                            let w = excursion_branch_weight(
                                &excursion_profile,
                                game.state.round_number,
                                actions.len(),
                                excursion_kl_mode,
                                d.policy_kl,
                            );
                            // `w <= 0.0` (z.B. Runde 5 im Default-Profil):
                            // `reservoir_step` selbst waere hier bereits ein
                            // No-Op (struktureller Fruehausstieg, siehe dessen
                            // Doku), der Guard hier spart zusaetzlich den
                            // unbenutzten `StdRng`-Aufbau.
                            if w > 0.0 {
                                let mut reservoir_rng =
                                    StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(
                                        cfg.game_seed ^ EXCURSION_SEED_DISTINGUISHER,
                                        move_number,
                                    ));
                                let (accept, new_sum) =
                                    reservoir_step(reservoir_weight_sum, w, &mut reservoir_rng);
                                reservoir_weight_sum = new_sum;
                                if accept {
                                    // `branch_kl` ist bei Knopf 0 immer `None`
                                    // (`d.policy_kl` wird dann gar nicht
                                    // berechnet), der Abzweig-Record bleibt
                                    // byte-identisch.
                                    cell.set(Some(ExcursionBranch {
                                        state: game.state.clone(),
                                        branch_kl: if excursion_kl_mode { d.policy_kl } else { None },
                                        site: BranchSite {
                                            move_number,
                                            round: game.state.round_number,
                                            round_index: round_move_index,
                                        },
                                        // K3: Record dieses Halbzugs kommt als
                                        // naechster (nur im Records-Modus).
                                        record_index: records.len(),
                                    }));
                                }
                            }
                        }
                    }
                    // DAgger (PREREG_entity_search_generations.md par.6): Lehrer-
                    // Suche auf dem exakten Vor-Zustand, eigener Strom, kein Zug.
                    // Greift der Bauer-Vorzug, ist das Ziel eine Demonstration
                    // (kein Suchziel) und bleibt das des Schuelers.
                    // `MOSAIC_LABEL_DEFERRED=1` (par.10.15): nur vormerken,
                    // das Ziel setzt `apply_teacher_resolution` nach den Partien.
                    let teacher_label: Option<Result<TeacherLabel, usize>> = match &cfg.teacher {
                        Some(t) if recording && d.preference.is_none() => Some(
                            match defer_teacher_job(|| TeacherJob::Drafting {
                                state: game.state.clone(),
                                actions: actions.to_vec(),
                                move_number,
                            }) {
                                Some(j) => Err(j),
                                None => Ok(teacher_drafting_label(
                                    t,
                                    &game.state,
                                    &actions,
                                    cfg.game_seed,
                                    move_number,
                                )),
                            },
                        ),
                        _ => None,
                    };
                    // Record-Vorbereitung VOR dem Apply (moon_order_target
                    // zieht aus dem Such-RNG, `state_to_json` liest den
                    // Vor-Zustand) -- exakt die Bestandsreihenfolge.
                    // `state_exact_fields`: die exakten Zusatzfelder desselben
                    // Vor-Zustands, NEBEN `state` (reines Lesen, kein RNG).
                    let (moon_t, state_json) = if recording {
                        let mt = moon_order_target(&game.state, &d.chosen, player, &mut search_rng);
                        (mt, Some((state_to_json(&game.state, true), state_exact_fields_json(&game.state))))
                    } else {
                        (None, None)
                    };
                    // Spaltenbau-Trace (Nutzer-Ergaenzung 2026-08-13): `[SB]`-
                    // Zeile additiv ueber `log_event`. Muss VOR dem Apply
                    // gebaut (liest den Vor-Zustand), aber NACH dem mutablen
                    // Zugriff geschrieben werden.
                    let trace = if pcfg.column_build_trace {
                        let typ = match &d.chosen {
                            Action::ChooseDomeSlot(_) | Action::ChooseDomeRotation(_) => "Dome",
                            _ => "Drafting",
                        };
                        crate::column_build::trace_line(
                            &game.state, player, typ,
                            d.preference.as_ref().map(|a| a as &dyn std::fmt::Debug),
                            &d.chosen as &dyn std::fmt::Debug,
                        )
                    } else {
                        None
                    };
                    let round_before = game.state.round_number;
                    // par.11: Erzeugungs-Streuung der Rueckgabe-Reihenfolge.
                    // NUR im aufzeichnenden Zweig (`recording`) -- ein
                    // Erzeugungsknopf darf Arena und Gating nicht bewegen,
                    // dieselbe Abgrenzung wie `MOSAIC_START_SLOT_RANDOM_P`,
                    // das nur in `start_placement_step` wirkt. Bei Default 0
                    // bleibt `random` `None`: keine Zufallszahl, kein
                    // Record-Feld, bitidentischer Bestand. Die `Cell` ist je
                    // Halbzug frisch und traegt die Nebenausgabe zum
                    // Record-Bau unten. SEIT 2026-09-19 steht die Deklaration
                    // WEITER OBEN (vor dem Entscheid), weil sie jetzt zwei
                    // Schreiber hat: den Knoten-Weg dort und den Aufloeser hier.
                    let return_random = if recording && return_order_random_p() > 0.0 {
                        Some(ReturnOrderRandom {
                            p: return_order_random_p(),
                            // Eigener Strom neben Weg B und Weg C, Zaehler wie
                            // dort `move_number` (PREREG_search_rng_split.md).
                            seed: crate::net_mcts::derive_search_seed(
                                cfg.game_seed ^ RETURN_ORDER_SEED_DISTINGUISHER,
                                move_number,
                            ),
                            // Runde DIESES Halbzugs -- `round_before` steht
                            // direkt darueber und ist der Vor-Apply-Stand;
                            // die Runde wechselt erst im `EndTiling`, kann
                            // sich innerhalb der Ziehserie also nicht bewegen.
                            round_number: round_before,
                            randomized: &return_order_randomized,
                        })
                    } else {
                        None
                    };
                    // Klasse W (Bauplan 4.3, F1/F7): der Ausloeser wird NACH dem
                    // kompletten Entscheid geprueft (Suche, Rueckgabe-Streuung,
                    // Weg C, Reservoir) -- es zaehlt die TATSAECHLICH gespielte
                    // Aktion. Der Record dieses Halbzugs ist oben schon
                    // vorbereitet (Zustand VOR dem Plattenzug) und bleibt mit
                    // Policy- und Wertziel stehen (F2), markiert als
                    // `dice_trigger`. Der Zaehlerstand fuer `forced_domes_before`
                    // ist der VOR dem Zug.
                    // `MOSAIC_RECORD_PLAYED_ACTION` (par.4c): die gespielte
                    // Aktion als env-dict des Vor-Zustands. Steht NACH allem,
                    // was `d.chosen` ueberschreiben kann (Suche, Rueckgabe-
                    // Streuung im Knoten-Weg, Weg C/Ausflug), und VOR dem
                    // Apply, in das `d.chosen` hineinbewegt wird. Knopf aus:
                    // `None`, kein Aufruf, kein Feld.
                    let played_action = if recording { played_action_field(&game.state, &d.chosen) } else { None };
                    let forced_before_this = forced_domes;
                    let dice_outcome: Option<ForcedDomeOutcome> = match &cfg.dome_dice {
                        Some(dd) if dome_dice_triggers(&game.state, dd.side, player, &d.chosen, dd.last_round()) => {
                            let outcome = apply_forced_dome_move(
                                &mut game,
                                dd,
                                cfg.game_seed,
                                u64::from(forced_domes),
                                move_number,
                            )
                            .unwrap_or_else(|e| panic!("apply_forced_dome_move fehlgeschlagen: {e}"));
                            forced_domes += 1;
                            dice_diag.push(outcome.diag_tuple());
                            Some(outcome)
                        }
                        _ => None,
                    };
                    if dice_outcome.is_some() {
                        // Der Plattenzug ist vollstaendig ausgefuehrt; nichts mehr anzuwenden.
                    } else if pcfg.apply_via_chosen_action {
                        // Sequenzielle Stapel-Zieh-Aufloesung (Netz-Spielpfade,
                        // siehe apply_chosen_action). `PREREG_dome_return_order.md`
                        // par.4: Netz und Modus DIESER Seite -- bei Modus 0
                        // (Default) ist der Aufruf byte-identisch zum Bestand.
                        apply_chosen_action_with(
                            &mut game,
                            d.chosen,
                            pcfg.tiling_net,
                            pcfg.return_order_mode,
                            return_random,
                        )
                        .unwrap_or_else(|e| panic!("apply_chosen_action fehlgeschlagen: {e}"));
                    } else {
                        // Heuristik-Seiten: dieselbe Fehler-Maskierungs-Familie
                        // wie 80f3698 -- `chosen` stammt aus `drafting_actions`,
                        // ein `Err` waere ein Engine-Bug.
                        game.apply_drafting(&d.chosen).unwrap_or_else(|e| {
                            let pl = &game.state.players[game.state.current_player];
                            panic!(
                                "apply_drafting fehlgeschlagen: {e} | chosen={:?} runde={} cur={} \
                                 tokens={} dome_placed={} pending_draw={}",
                                d.chosen, game.state.round_number, game.state.current_player,
                                pl.player_tokens_used, pl.dome_tiles_placed_this_round,
                                game.state.pending_stack_draw.len()
                            )
                        });
                    }
                    // Rundenübergangs-Labels (rtv/bootstrap) -- nur Self-Play-
                    // Pfade mit Netz. `round_before < NUM_ROUNDS` ist BUGFIX,
                    // nicht Optimierung (Runde-5-EndTiling ist deterministisch,
                    // ein Sample dort waere bedeutungslos -- Historie siehe
                    // Prereg/`round_transition.rs`).
                    if let Some(lbl) = &cfg.labels {
                        if game.state.phase == Phase::Tiling && round_before < crate::state::NUM_ROUNDS {
                            if let Some(pre) = crate::round_transition::resolve_to_pre_chance(&game.state) {
                                // Task #85: `record_rtv` gated NUR das teure
                                // rtv-Sampling (~81% der Self-Play-Kosten,
                                // Task #80/#81); `bootstrap_value` laeuft
                                // unabhaengig davon immer mit.
                                //
                                // #13 (`MOSAIC_LABEL_RNG_SPLIT`): bei aktivem
                                // Knopf zieht jede Label-Art aus ihrem eigenen,
                                // aus `cfg.game_seed` abgeleiteten Strom, der
                                // Partie-`rng` bleibt unberuehrt. Ohne Knopf
                                // (`None`) exakt der Bestandsaufruf mit `rng`.
                                let split = label_rng_split_enabled();
                                if lbl.record_rtv {
                                    let v = match split_label_rng(split, cfg.game_seed, round_before, LABEL_STREAM_RTV) {
                                        Some(mut label_stream) => {
                                            sample_rtv_label(lbl, round_before, &pre, &mut label_stream)
                                        }
                                        None => sample_rtv_label(lbl, round_before, &pre, rng),
                                    };
                                    round_transition_values.insert(round_before, v);
                                }
                                let bv = match split_label_rng(split, cfg.game_seed, round_before, LABEL_STREAM_BOOTSTRAP) {
                                    Some(mut label_stream) => sample_bootstrap_label(lbl, &pre, &mut label_stream),
                                    None => sample_bootstrap_label(lbl, &pre, rng),
                                };
                                bootstrap_values.insert(round_before, bv);
                            }
                        }
                    }
                    if recording {
                        let mut m = Map::new();
                        let (state_value, exact_fields) = state_json.expect("recording setzt state_json");
                        m.insert("state".into(), state_value);
                        m.insert(STATE_EXACT_FIELDS_KEY.into(), exact_fields);
                        m.insert("policy".into(), Value::Array(d.policy.unwrap_or_default()));
                        m.insert(
                            "valid_actions".into(),
                            Value::Array(valid_actions.expect("recording setzt valid_actions")),
                        );
                        m.insert(
                            "moon_order_target".into(),
                            moon_t.map(|v| json!(v)).unwrap_or(Value::Null),
                        );
                        m.insert("player".into(), json!(player));
                        // K8 (g3 par.7): Seed des Such-RNG DIESES Entscheids
                        // (`derive_search_seed(game_seed, Zaehler)`), reine Angabe.
                        m.insert("search_seed".into(), json!(search_seed));
                        // Root-Q-Logging (v19-Vorbereitung): additiv, NUR bei
                        // echter Suche vorhanden -- Konsumenten tolerieren das
                        // Fehlen (siehe `net_drafting_policy`-Doku).
                        if let Some(rq) = d.root_q {
                            m.insert("root_q".into(), json!(rq));
                        }
                        // g2-Record-Felder (`PREREG_entity_g2_window.md` par.7),
                        // additiv, nur bei echter Netzsuche: zweiter Wurzelwert
                        // P(Sieg) und Sims-Beleg (Knotenart, Budget, gelaufen).
                        if let Some(p) = d.root_win_p {
                            m.insert("root_win_p".into(), json!(p));
                        }
                        // par.5d: Margin-Momente der Wurzel, nur bei einem Netz
                        // mit `value_m1`/`value_m2`.
                        set_root_margin_fields(&mut m, d.root_margin);
                        if let Some((kind, budget, executed)) = d.search_sims {
                            m.insert(
                                "search_sims".into(),
                                json!({ "node_kind": kind.name(), "budget": budget, "executed": executed }),
                            );
                        }
                        // Task #35: completed-Q je Wurzelkandidat, Gating in
                        // `root_child_q_field` (siehe dortige Doku).
                        if let Some(v) = root_child_q_field(&d.root_child_q) {
                            m.insert("root_child_q".into(), v);
                        }
                        // Task #14 (PCR): additiv, NUR bei aktivem PCR.
                        if let Some(gueltig) = d.policy_target_valid {
                            m.insert("policy_target_valid".into(), json!(gueltig));
                        }
                        // par.11: additiv, NUR wenn die Muenze in DIESEM
                        // Halbzug gefallen ist. `policy_target_valid` bleibt
                        // hier unberuehrt -- der Zug selbst ist nicht
                        // zufaellig, nur ein Nebenaspekt von ihm (siehe
                        // `return_order_randomized_field`).
                        if let Some(v) = return_order_randomized_field(return_order_randomized.get())
                        {
                            m.insert("return_order_randomized".into(), v);
                        }
                        // #16: additiv, NUR wenn der Such-Rueckfall gegriffen
                        // hat (Zufallszug als Eins-Ziel). Eigene Flagge statt
                        // nur `policy_target_valid`, weil die Kette mit
                        // `MOSAIC_IGNORE_POLICY_TARGET_VALID=1` faehrt und
                        // jenes Feld dann nicht maskiert.
                        if let Some(v) = fallback_random_action_field(d.fallback_random_action) {
                            m.insert("fallback_random_action".into(), v);
                        }
                        // Klasse W (Bauplan 4.6, F2/F9): nur bei aktivem Knopf.
                        // par.5d: `round_before` ist die Runde des Record-Zustands
                        // (Vor-Apply-Stand, auch fuer den Platzwahl-Record).
                        // `MOSAIC_RECORD_PLAYED_ACTION` (par.4c), additiv, nur
                        // bei aktivem Knopf. Loest der Wuerfel aus, hat
                        // `apply_forced_dome_move` den Plattenzug selbst
                        // ausgefuehrt (`d.chosen` wurde NICHT angewandt): dann
                        // kein Feld, statt eines Zugs, der so nie lief.
                        if dice_outcome.is_none() {
                            if let Some(pa) = played_action {
                                m.insert("played_action".into(), pa);
                            }
                        }
                        if let Some(dd) = &cfg.dome_dice {
                            stamp_dome_dice_counters(
                                &mut m,
                                forced_before_this,
                                &mut pending_dice_cost,
                                round_before,
                                dd.last_round(),
                            );
                            if dice_outcome.is_some() {
                                m.insert("dice_trigger".into(), json!(true));
                            }
                        }
                        // DAgger: Ziel des Lehrers ersetzt das des Schuelers.
                        match teacher_label {
                            Some(Ok(label)) => apply_teacher_label(&mut m, label),
                            Some(Err(j)) => {
                                m.insert(TEACHER_JOB_KEY.into(), json!(j));
                            }
                            None => {}
                        }
                        records.push(m);
                        // par.3c: der Platzwahl-Record gehoert zu DIESEM Halbzug
                        // (kein eigener Halbzug, kein Zaehler bewegt sich), steht
                        // hinter dem Ausloeser und traegt denselben
                        // `forced_domes_before`. Die Kosten (F9) gehen weiter an
                        // den ersten Record NACH dem Zug, darum hier `None`.
                        if let Some(mut rec) = dice_outcome.as_ref().and_then(|o| o.place_record.clone()) {
                            let last_round = cfg.dome_dice.as_ref().and_then(|dd| dd.last_round());
                            stamp_dome_dice_counters(&mut rec, forced_before_this, &mut None, round_before, last_round);
                            records.push(rec);
                        }
                    }
                    // F9: die Kosten des eben erzwungenen Zugs gehoeren an den
                    // ERSTEN Record NACH ihm (Zustand nach dem Zug), nicht an den
                    // Ausloeser-Record darueber (Zustand davor).
                    if let Some(outcome) = &dice_outcome {
                        debug_assert!(pending_dice_cost.is_none(), "zwei erzwungene Zuege ohne Record dazwischen");
                        pending_dice_cost = Some(outcome.cost_field());
                    }
                    if let Some(line) = trace {
                        game.state.log_event(line);
                    }
                    steps += 1;
                } else {
                    break;
                }
            }
            Phase::Tiling => {
                let pi = game.state.current_player;
                let pcfg = &cfg.players[pi];
                if recording {
                    // Self-Play-Pfade: Tiling MIT Trainings-Record; `tiling_net`
                    // je Spieler-Konfiguration (Task #20, siehe Feld-Doku).
                    // par.5d: Runde VOR dem Schritt (ein `EndTiling` kann die
                    // Runde wechseln, der Record-Zustand ist der davor).
                    let record_round = game.state.round_number;
                    let mut rec = tiling_step_with_variant(
                        &mut game, pcfg.tiling_net, rng, &pcfg.envelope_params(),
                        pcfg.heuristic_variant, pcfg.net_tiling_tiebreak,
                        pcfg.tiling_value_select, pcfg.tiling_policy,
                        pcfg.tiling_search_sims, tiling_search_seed(cfg.game_seed, steps),
                        pcfg.round5_tiling_enumeration,
                    );
                    // Klasse W: Zaehler und ggf. die Kosten des letzten
                    // erzwungenen Zugs (er kann der letzte Drafting-Zug der
                    // Runde gewesen sein, dann ist dies der erste Record danach).
                    if let Some(dd) = &cfg.dome_dice {
                        stamp_dome_dice_counters(
                            &mut rec,
                            forced_domes,
                            &mut pending_dice_cost,
                            record_round,
                            dd.last_round(),
                        );
                    }
                    records.push(rec);
                } else {
                    // Arena-Pfade: Tiling ohne Aufzeichnung. Spaltenbau-Trace:
                    // `tiling_preference` separat (rein lesend) NUR fuer die
                    // Log-Zeile aufgerufen. BERICHTIGUNG (PREREG_asymmetric_
                    // curriculum.md par.2, geprueft): `resolve_tiling_step`
                    // ruft `plate_builder` NICHT auf -- es ist ein reiner
                    // DFS-Solver (`best_first_step_exact_or_valued[_ex]`).
                    // `tiling_preference` hat genau DIESEN einen Aufrufer (die
                    // Log-Zeile hier); der Solver selbst sieht den
                    // Bauer-Vorzug also gar nicht, weder pruefend noch
                    // steuernd.
                    let tiling_preference_candidate = if pcfg.column_build_trace {
                        crate::plate_builder::tiling_preference(&game.state, pi)
                    } else {
                        None
                    };
                    let round_idx = (game.state.round_number.clamp(1, 5) - 1) as usize;
                    // par.4i S0: Runde 1-4, Netzseite mit gesetztem Feld.
                    let s0_net = pcfg
                        .tiling_net
                        .filter(|_| pcfg.tiling_value_select && (1..=4).contains(&game.state.round_number));
                    let sr5_on = pcfg.round5_tiling_enumeration && game.state.round_number >= 5;
                    let step = match s0_net {
                        Some(n) => {
                            let (step, d) = resolve_tiling_step_value_select(
                                &game.state, pi, n, &pcfg.envelope_params(),
                                pcfg.heuristic_variant, pcfg.net_tiling_tiebreak, true,
                            );
                            let s = &mut tiling_s0_stats[pi][round_idx];
                            s.s0_decisions += 1;
                            s.s0_completions_sum += u64::from(d.completions);
                            s.s0_completions_max = s.s0_completions_max.max(d.completions);
                            s.s0_budget_exhausted += u32::from(d.budget_exhausted);
                            s.s0_cap_hit += u32::from(d.cap_hit);
                            s.s0_deviates += u32::from(d.deviates);
                            s.s0_deviates_outcome += u32::from(d.deviates_outcome);
                            s.s0_holds_usable_chips += u32::from(d.holds_usable_chips);
                            step
                        }
                        None if sr5_on => {
                            let (step, d) = resolve_tiling_step_round5_enumeration(
                                &game.state, pi, pcfg.tiling_net, &pcfg.envelope_params(),
                                pcfg.heuristic_variant, pcfg.net_tiling_tiebreak,
                            );
                            let s = &mut tiling_r5_stats[pi];
                            s.decisions += 1;
                            s.completions_sum += u64::from(d.completions);
                            s.budget_exhausted += u32::from(d.budget_exhausted);
                            s.cap_hit += u32::from(d.cap_hit);
                            s.deviates += u32::from(d.deviates);
                            s.escalated += u32::from(d.escalations > 0);
                            s.escalations_sum += u32::from(d.escalations);
                            step
                        }
                        None => resolve_tiling_step_with_variant(
                            &game.state, pi, pcfg.tiling_net, &pcfg.envelope_params(),
                            pcfg.heuristic_variant, pcfg.net_tiling_tiebreak,
                        ),
                    };
                    // par.4i S2 (Vorrang) bzw. par.4i-b S1: nur die ZELLE eines
                    // Platzierungsschritts kommt vom Netz (Runde 1-4, Feld
                    // gesetzt, Tor passiert).
                    let s2_net = s2_tiling_net(pcfg.tiling_net, pcfg.tiling_search_sims, &game.state);
                    let step = match s2_net {
                        Some(n) => {
                            let (step, d) = apply_s2_to_step(
                                &game.state, pi, n, pcfg.tiling_search_sims,
                                tiling_search_seed(cfg.game_seed, steps), step,
                            );
                            if let Some(d) = d {
                                // Runde hier sicher 1-4 (s2_tiling_net).
                                let s = &mut tiling_s2_stats[pi][round_idx.min(3)];
                                s[0] += 1;
                                s[1] += u32::from(d.changed);
                                s[2] += d.evals;
                            }
                            step
                        }
                        None => step,
                    };
                    let step = match s1_tiling_net(pcfg.tiling_net, pcfg.tiling_policy, &game.state)
                        .filter(|_| s2_net.is_none())
                    {
                        Some(n) => {
                            let (step, d) = apply_s1_to_step(&game.state, pi, n, step);
                            if let Some(d) = d {
                                // Runde hier sicher 1-4 (s1_tiling_net), also round_idx < 4.
                                let s = &mut tiling_s1_stats[pi][round_idx.min(3)];
                                s[0] += 1;
                                s[1] += u32::from(d.changed);
                            }
                            step
                        }
                        None => step,
                    };
                    if tiling_s0_any {
                        let s = &mut tiling_s0_stats[pi][round_idx];
                        match &step {
                            TilingStep::Place(_) => {}
                            TilingStep::Chips { chips, .. } => {
                                s.chip_steps += 1;
                                s.chips_spent += chips.len() as u32;
                            }
                            TilingStep::End => {
                                s.chips_held = game.state.players[pi].bonus_chips.len() as i32;
                            }
                        }
                    }
                    let score_before = game.state.players[pi].score;
                    let trace = if pcfg.column_build_trace {
                        crate::column_build::trace_line(
                            &game.state, pi, "Tiling",
                            tiling_preference_candidate.as_ref().map(|a| a as &dyn std::fmt::Debug),
                            &step as &dyn std::fmt::Debug,
                        )
                    } else {
                        None
                    };
                    match step {
                        TilingStep::Place(ta) => {
                            let _ = game.apply_single_tiling(pi, &ta);
                            if tiling_s0_any {
                                tiling_s0_stats[pi][round_idx].points +=
                                    game.state.players[pi].score - score_before;
                            }
                        }
                        TilingStep::Chips { row, chips } => {
                            apply_bonus_chips_with(&mut game.state.players[pi], row, &chips);
                        }
                        TilingStep::End => {
                            let _ = game.apply_tiling(&TilingMove::EndTiling { player: pi }, rng);
                        }
                    }
                    if let Some(line) = trace {
                        game.state.log_event(line);
                    }
                }
                steps += 1;
            }
            _ => break, // Scoring/End/Final → Partie vorbei
        }
    }

    // par.9g Diagnostik: EINE Zeile je Partie, nur wenn die Nachsuche ueberhaupt
    // gelaufen ist. `applied` ist die Zahl der Ausloesungen (Sonnenzug aus kleiner
    // Fabrik mit mindestens zwei EINDEUTIGEN Restreihenfolgen), `changed` davon
    // die, bei denen sie eine andere als die kanonische Reihenfolge gewaehlt hat.
    //
    // Das Verhaeltnis der beiden trennt die zwei Lesarten eines Nullbefunds:
    // changed nahe 0 heisst, die Nachsuche bestaetigt fast immer den Bestand --
    // dann ist nicht der Horizont der Engpass und Weg C (par.10) faellt. Ein
    // hohes changed bei flachem Ergebnis heisst, sie waehlt oft anders und es
    // aendert den Ausgang nicht -- dann bleibt Weg C die naechste Frage.
    //
    // Bei `moon_order_variants != 2` ist `applied` immer 0 und das Log bleibt
    // bitidentisch zum Bestand.
    // Klasse W (Bauplan 4.6): EINE Zeile je W-Partie per eprintln, Muster
    // `[deviate]` -- kein Schemaeingriff. `state.log` bleibt unberuehrt (es ist
    // das Vergleichsobjekt des Kernbeweises, referee.rs::full_log).
    if let Some(dd) = &cfg.dome_dice {
        let gid = match &cfg.mode {
            LoopMode::Records { game_id } => game_id.to_string(),
            LoopMode::Summary { .. } => "-".to_string(),
        };
        eprintln!(
            "[dome_dice] game_id={gid} seed={} side={} forced={} {}",
            cfg.game_seed,
            dd.side,
            forced_domes,
            dice_diag.join(" ")
        );
    }

    let (moon_applied, moon_changed) = crate::net_mcts::take_moon_order_diag();
    if moon_applied > 0 {
        game.state.log_event(format!(
            "[moon_order] applied={moon_applied} changed={moon_changed}"
        ));
    }

    // PREREG_tree_reuse.md par.2 (ENTWURF): EINE Zeile je Partie, nur wenn eine
    // Seite mit Knopf an gesucht hat -- bei Knopf aus bleibt das Log
    // bitidentisch. Je Spieler: Suchen, davon mit Treffer, uebernommene
    // Wurzelbesuche (Summe), neue Simulationen (Summe = Budget).
    let reuse_diag = crate::net_mcts::take_tree_reuse_diag();
    if reuse_diag.iter().any(|d| d.searches > 0) {
        let side = |d: &crate::net_mcts::TreeReuseDiag| {
            format!(
                "searches={} reused={} retained_visits={} new_sims={} miss_no_tree={} miss_no_node={} miss_world={} miss_visible={}",
                d.searches,
                d.reused,
                d.retained_visits,
                d.new_sims,
                d.miss_no_tree,
                d.miss_no_node,
                d.miss_world,
                d.miss_visible
            )
        };
        game.state.log_event(format!(
            "[tree_reuse] p0 {} | p1 {}",
            side(&reuse_diag[0]),
            side(&reuse_diag[1])
        ));
    }

    // par.4d Arm R2 (PREREG_entity_search_generations.md): EINE Zeile je
    // Partie, nur wenn eine Seite `node_kind_net_sims` setzt -- sonst bleibt das
    // Log bitgleich. Inhalt siehe `net_mcts::format_node_sims_line`.
    if let Some(line) = crate::net_mcts::format_node_sims_line(&crate::net_mcts::take_node_sims_diag()) {
        game.state.log_event(line);
    }
    // Ast W (PREREG_entity_search_knobs.md par.4b): EINE Zeile je Partie, nur wenn eine Seite
    // `world_check` setzt -- sonst bleibt das Log bitgleich. Inhalt siehe
    // `net_mcts::format_world_check_line`; die W0-Auswertung liest sie.
    if let Some(line) = crate::net_mcts::format_world_check_line(&crate::net_mcts::take_world_check_diag()) {
        game.state.log_event(line);
    }
    // K6 (PREREG_entity_search_generations.md par.4 K6b): EINE Zeile je
    // Partie, nur wenn eine Seite `stack_chance` setzt -- sonst bleibt das Log
    // bitgleich. Inhalt siehe `net_mcts::format_stack_chance_line`.
    if let Some(line) = crate::net_mcts::format_stack_chance_line(&crate::net_mcts::take_stack_chance_diag()) {
        game.state.log_event(line);
    }
    // par.4i S0: EINE Zeile je Partie, nur wenn eine Seite `tiling_value_select`
    // setzt (sonst bleibt das Log bitgleich). Gefuellt nur auf dem Arena-Pfad
    // (ohne Aufzeichnung); Format siehe `format_tiling_s0_line`.
    if tiling_s0_any && !recording {
        game.state.log_event(format_tiling_s0_line(tiling_s0_flags, &tiling_s0_stats));
    }
    // par.4i-b S1: EINE Zeile je Partie, nur wenn eine Seite die Zellwahl
    // wirklich hat (sonst bleibt das Log bitgleich); nur Arena-Pfad, der
    // Self-Play-Record traegt `tiling_choice.chooser == "s1"` und `s1_changed`.
    if tiling_s1_any && !recording {
        game.state.log_event(format_tiling_s1_line(tiling_s1_flags, &tiling_s1_stats));
    }
    // par.4i-c SR5: EINE Zeile je Partie, nur wenn eine Seite SR5 hat; nur
    // Arena-Pfad, der Self-Play-Record traegt `tiling_choice.chooser == "sr5"`.
    if tiling_r5_any && !recording {
        game.state.log_event(format_tiling_r5_line(tiling_r5_flags, &tiling_r5_stats));
    }
    // par.4i-d ST: EINE Zeile je Partie, nur wenn eine Seite ST an hat (sonst
    // bleibt das Log bitgleich); nur Arena-Pfad. Die Zaehler gehoeren der
    // Drafting-SUCHE, nicht dem Spielzug; sie werden hier ausgelesen und
    // zurueckgesetzt, auch im Aufzeichnungsmodus.
    let tiling_st_diag = crate::net_mcts::take_tiling_leaf_diag();
    if !recording {
        if let Some(line) = crate::net_mcts::format_tiling_leaf_line(&tiling_st_diag) {
            game.state.log_event(line);
        }
    }
    // par.4i S2: EINE Zeile je Partie, nur wenn eine Seite S2 wirklich hat;
    // nur Arena-Pfad, der Self-Play-Record traegt `tiling_choice.chooser == "s2"`.
    if tiling_s2_any && !recording {
        game.state.log_event(format_tiling_s2_line(tiling_s2_sims, &tiling_s2_stats));
    }

    // Variante B (PREREG_round_transition_search_sampling.md par.5 Schritt 1):
    // EINE Zeile je Partie, nur wenn der Knopf ueberhaupt an war. `leaves` sind
    // die vom Netz-Blattpfad bewerteten Blaetter dieser Partie, `pseudo` die
    // pseudo-terminalen darunter (Phase nicht mehr Drafting), `applied` die, an
    // denen der Rundenuebergang wirklich gelaufen ist (die Differenz zu `pseudo`
    // sind Runde-5-Blaetter und Loeser-Abbrueche).
    //
    // Gebraucht wird `pseudo / leaves`: der ANTEIL pseudo-terminaler Blaetter je
    // Suche entscheidet mit ueber die Kosten -- "ist der Anteil klein, ist auch
    // der Effekt klein, und das waere schon hier sichtbar" (par.5). Bei
    // `round_transition_leaf == 0` sind alle drei 0 und das Log bleibt
    // bitidentisch zum Bestand.
    let (rt_leaves, rt_pseudo, rt_applied) =
        crate::net_mcts::take_round_transition_leaf_diag();
    if rt_leaves > 0 {
        game.state.log_event(format!(
            "[rt_leaf] leaves={rt_leaves} pseudo={rt_pseudo} applied={rt_applied}"
        ));
    }

    // Endwertung anwenden, damit Scores die Wertungsplatten enthalten.
    let completed = game.state.phase == Phase::End;
    if completed {
        let _ = game.apply_end_scoring();
    }
    match cfg.mode {
        LoopMode::Records { game_id } => {
            let scores = [game.state.players[0].score, game.state.players[1].score];
            // Fund 7 (B1, Vollaudit 2026-07-21): auch ungeklemmte Scores
            // backfillen.
            let scores_unclamped = [
                game.state.players[0].score_unclamped,
                game.state.players[1].score_unclamped,
            ];
            let winner = determine_winner(&game.state);
            // Klasse W: `dome_dice_side` auf JEDEM Record einer W-Partie (auch
            // Start- und Tiling-Records), nur bei aktivem Knopf.
            let dice_side: Option<usize> = cfg.dome_dice.as_ref().map(|dd| dd.side);
            // par.5e1 Frage 3: `tiebreak_side` ebenso auf JEDEM Record.
            let tiebreak_side: Option<usize> = cfg.tiebreak_side;
            // DAgger: jeder Record ohne Lehrer-Ziel (Tiling, Handregel- oder
            // gestreute Startsetzung, Vorzugs-Demonstration) traegt "student".
            let teacher_on = cfg.teacher.is_some();
            // K3 (par.9): Abzweigstelle eines Ausflugs-Kandidaten. Die Zelle
            // wird nur gelesen (take/set), `run_net_self_play` nimmt sie danach.
            // Nur in der HAUPTPARTIE: die Ausflugs-Schleife zieht bei aktivem
            // Knopf ebenfalls eine Reservoir-Stelle, die nie ausgespielt wird
            // (gefunden an der Probe 2026-12-10, Feld stand auf `_x1`-Records).
            let branch_record_index: Option<usize> = cfg.excursion_branch.filter(|_| !cfg.is_excursion).and_then(|cell| {
                let b = cell.take();
                let idx = b.as_ref().map(|b| b.record_index);
                cell.set(b);
                idx
            });
            LoopOutput::Records(
                records
                    .into_iter()
                    .enumerate()
                    .map(|(i, mut m)| {
                        if let Some(dev) = &deviation_site_rec {
                            m.insert("deviation".into(), deviation_field(dev, i));
                        }
                        if branch_record_index == Some(i) {
                            m.insert("excursion_branch_site".into(), json!(true));
                        }
                        if teacher_on && !m.contains_key("label_source") {
                            m.insert("label_source".into(), json!("student"));
                        }
                        if let Some(side) = dice_side {
                            m.insert("dome_dice_side".into(), json!(side));
                        }
                        if let Some(side) = tiebreak_side {
                            m.insert("tiebreak_side".into(), json!(side));
                        }
                        m.insert("game_id".into(), json!(game_id));
                        // K8 (g3 par.7): Partie-Seed dieses Schleifenaufrufs (im
                        // Ausflug dessen eigener, abgeleiteter Seed), reine Angabe.
                        m.insert("game_seed".into(), json!(cfg.game_seed));
                        m.insert("scores".into(), json!(scores));
                        m.insert("scores_unclamped".into(), json!(scores_unclamped));
                        m.insert("winner".into(), json!(winner));
                        // Erreicht die Partie regulär Phase::End? Nur dann sind
                        // scores/winner ein echtes Endergebnis (inkl.
                        // Wertungsplatten). Downstream (self_play.py) prüft das.
                        m.insert("completed".into(), json!(completed));
                        // Code-Review 2026-10-02 Befund 22d: der Abbruchgrund
                        // stand bisher nur im Arena-Summary. Additiv und NUR im
                        // Abbruchfall (regulaere Records bleiben byte-gleich),
                        // gleiche Werte wie `insert_completion_fields`.
                        if !completed {
                            m.insert("abort_reason".into(), json!(abort_reason_str(abort)));
                        }
                        // Labels additiv, nur fuer Runden mit echtem Übergang --
                        // Python-Seite muss das Fehlen tolerieren.
                        let round =
                            m.get("state").and_then(|s| s.get("round")).and_then(|r| r.as_u64());
                        if let Some(v) = round.and_then(|r| round_transition_values.get(&(r as u32))) {
                            m.insert("round_transition_value".into(), json!(v));
                        }
                        if let Some(v) = round.and_then(|r| bootstrap_values.get(&(r as u32))) {
                            m.insert("bootstrap_value".into(), json!(v));
                        }
                        Value::Object(m)
                    })
                    .collect(),
            )
        }
        LoopMode::Summary { log_games } => {
            let p0 = &game.state.players[0];
            let p1 = &game.state.players[1];
            let mut result = json!({
                "scores": [p0.score, p1.score],
                "scores_unclamped": [p0.score_unclamped, p1.score_unclamped],
                "winner": determine_winner(&game.state),
                "steps": steps,
                "total_floor": [p0.total_floor_penalties, p1.total_floor_penalties],
                // Endstand-Geometrie je Seite (2026-09-19, Nutzer-Entscheid "Endzustand
                // mitschreiben"). GRUND: Tor 2b (volle Spalten) wurde bisher aus dem
                // Partie-LOG rekonstruiert, indem `arena_column_probe.py` die Partie
                // nachspielte. Das ist seit dem Knoten-Umbau vom 2026-09-18 unmoeglich:
                // Arena-Logs tragen keine `#a`-Maschinenzeilen (die schreibt nur der
                // PyGame-Pfad, py.rs:781), also raet der Replayer die
                // Rueckgabe-Reihenfolge kanonisch -- und die Suche waehlt sie seither als
                // eigenen Knoten. Der Kuppelstapel laeuft auseinander, 16 bis 18 Prozent
                // der Partien brechen ab, und die replaybare Teilmenge ist verzerrt
                // (PREREG_v30_window.md par.9: das Vorzeichen des Punkte-Margins dreht).
                // Dieselbe Bauform und derselbe Grund wie bei `long_rows_*` darunter:
                // was aus dem Log nicht rekonstruierbar ist, gehoert ins Artefakt, nicht
                // in eine neue Logzeile (`state.log` ist das Vergleichsobjekt des
                // Kernbeweises, referee.rs::full_log).
                "score_geo": [
                    {
                        "row_fill": crate::scoring::player_scoring_features(p0).row_fill,
                        "col_fill": crate::scoring::player_scoring_features(p0).col_fill,
                    },
                    {
                        "row_fill": crate::scoring::player_scoring_features(p1).row_fill,
                        "col_fill": crate::scoring::player_scoring_features(p1).col_fill,
                    },
                ],
                // Das Kuppelgitter dazu, in derselben Form wie `serialize.rs:296`:
                // die Huellen-Deckung H der Spaltensonde rechnet darauf
                // (`triangle_hull_coverage_probe.occupancy`). Ohne sie waere die
                // Sonde zwar spaltenfaehig, aber nicht mehr vollstaendig.
                "dome_grid": [
                    p0.dome_grid.dome_slots.iter().map(|row| {
                        row.iter().map(|slot| crate::serialize::serialize_dome_tile(slot.as_ref()))
                            .collect::<Vec<_>>()
                    }).collect::<Vec<_>>(),
                    p1.dome_grid.dome_slots.iter().map(|row| {
                        row.iter().map(|slot| crate::serialize::serialize_dome_tile(slot.as_ref()))
                            .collect::<Vec<_>>()
                    }).collect::<Vec<_>>(),
                ],
                "floor_per_round": [p0.floor_penalties_per_round, p1.floor_penalties_per_round],
        // Lange Musterreihen (Index 4/5) -- Pflicht-Kennzahl von
        // PREREG_long_row_payoff.md par.3/B1. Die Vollendungsquote ist
        // `long_rows_completed / long_rows_started`; `..._cleared_unplaceable`
        // ist der teure Abbruch (Steine auf die Strafleiste), der Rest ist am
        // Partie-Ende noch belegt. Aus dem Partie-LOG NICHT rekonstruierbar
        // (`round_end.rs::process_unplaceable_rows` leert stumm), und eine
        // neue Logzeile scheidet aus: `state.log` ist das Vergleichsobjekt
        // des Kernbeweises (`referee.rs::full_log`).
        "long_rows_started": [p0.long_rows_started_total, p1.long_rows_started_total],
        "long_rows_completed": [p0.long_rows_completed_total, p1.long_rows_completed_total],
        "long_rows_cleared_unplaceable": [
            p0.long_rows_cleared_unplaceable_total,
            p1.long_rows_cleared_unplaceable_total,
        ],
                // Aktive Wertungsplatten mitschreiben (2026-07-29): ohne sie
                // liess sich bei keinem Arena-A/B pruefen, ob ein Effekt an
                // der Platten-Konfiguration haengt.
                "scoring_tile_ids": game.state.scoring_tile_ids,
            });
            // STATUS "Partie-Zeitlimit ersetzen" (2026-10-01): bis dahin trug
            // das Arena-Ergebnis kein `completed`, ein abgebrochener
            // Zwischenstand ging ununterscheidbar in die Wertung. Jetzt
            // `completed` immer, `abort_reason` nur bei Abbruch.
            insert_completion_fields(&mut result, completed, abort);
            // Auftrag 2026-08-11: opt-in Log-Export (Default AUS haelt
            // bestehende Aufrufer unveraendert) -- `game_seed`/`names`/
            // `first_player` fuer das exakte Replay in analyze_game_log.py.
            if log_games {
                if let Value::Object(map) = &mut result {
                    map.insert("game_seed".into(), json!(cfg.game_seed));
                    map.insert("first_player".into(), json!(first_player));
                    map.insert(
                        "names".into(),
                        json!([game.state.players[0].name.clone(), game.state.players[1].name.clone()]),
                    );
                    map.insert("log".into(), json!(game.state.log));
                }
            }
            LoopOutput::Summary(result)
        }
    }
}

// ── Spiel-Loop ────────────────────────────────────────────────────────────────
