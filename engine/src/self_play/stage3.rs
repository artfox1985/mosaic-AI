//! Stufe-3-Suche (Negamax, Alpha-Beta, Rollouts) und ihre Arena (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Bewertet `state` aus Sicht von `perspective` (dessen Score minus Gegner-
/// Score) per Alpha-Beta-Minimax mit Netz-Policy-Zugsortierung (ein
/// Forward-Pass je Knoten fuer die Reihenfolge, kein Sims-Budget). Bricht ab
/// bei Rundenende (Phase != Drafting), erschoepfter `depth_remaining` ODER
/// erschoepftem `node_budget` -- an all diesen Punkten liefert `player_total`
/// (derselbe DFS-Solver-Score wie Stufe 1s Blattwert, nur ggf. VOR dem
/// echten Rundenende ausgewertet: "wieviele Punkte, wenn die Runde jetzt
/// endet") die Bewertung.
#[allow(clippy::too_many_arguments)]
fn negamax_value(
    net: &Net,
    state: &GameState,
    depth_remaining: u32,
    alpha_in: f64,
    beta_in: f64,
    perspective: usize,
    node_count: &mut u32,
    node_budget: u32,
) -> f64 {
    *node_count += 1;
    ALPHABETA_NODE_VISITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if state.phase != Phase::Drafting || depth_remaining == 0 || *node_count >= node_budget {
        return crate::profiling::timed(crate::profiling::note_dfs_eval_ns, || {
            player_total(state, perspective) - player_total(state, 1 - perspective)
        });
    }
    let actions = drafting_actions(state);
    if actions.is_empty() {
        return crate::profiling::timed(crate::profiling::note_dfs_eval_ns, || {
            player_total(state, perspective) - player_total(state, 1 - perspective)
        });
    }
    let feats = crate::profiling::timed(crate::profiling::note_features_ns, || {
        crate::features::features_for_net(net, state)
    });
    // Task #81: Batch=1.
    let (logits, _value, _m, _points) =
        crate::profiling::timed_net_eval(1, || {
            net.eval(&feats).unwrap_or_else(|_| {
                (vec![0.0; crate::net_mcts::NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new())
            })
        });
    let mut scored: Vec<(f32, Action)> = actions
        .into_iter()
        .map(|a| {
            let id = action_to_id(&action_to_env_dict(state, &a));
            (crate::net_mcts::policy_logit_for_id(state, &logits, id), a)
        })
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    let maximizing = state.current_player == perspective;
    let mut alpha = alpha_in;
    let mut beta = beta_in;
    let mut best = if maximizing { f64::NEG_INFINITY } else { f64::INFINITY };
    for (_, a) in scored {
        if *node_count >= node_budget {
            break;
        }
        let mut g = Game { state: state.clone() };
        if g.apply_drafting(&a).is_err() {
            continue;
        }
        let val = negamax_value(
            net, &g.state, depth_remaining - 1, alpha, beta, perspective, node_count, node_budget,
        );
        if maximizing {
            if val > best {
                best = val;
            }
            if best > alpha {
                alpha = best;
            }
        } else {
            if val < best {
                best = val;
            }
            if best < beta {
                beta = best;
            }
        }
        if alpha >= beta {
            break; // Beta-/Alpha-Cutoff
        }
    }
    if best.is_finite() {
        best
    } else {
        player_total(state, perspective) - player_total(state, 1 - perspective)
    }
}

/// Waehlt EINE Drafting-Aktion per Alpha-Beta-Minimax (siehe `negamax_value`)
/// -- guenstige Ersatz-Fortsetzungspolitik fuer Stufe-3-Rollouts statt der
/// vollen PUCT-Suche. `depth` begrenzt die Suchtiefe (Plies), `node_budget`
/// ist ein zusaetzliches Sicherheitsnetz gegen pathologische Explosion.
fn alphabeta_choose_action(
    net: &Net,
    state: &GameState,
    actions: &[Action],
    depth: u32,
    node_budget: u32,
) -> Action {
    if actions.len() <= 1 {
        return actions.first().cloned().unwrap_or(Action::Pass);
    }
    ALPHABETA_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let perspective = state.current_player;
    let feats = crate::profiling::timed(crate::profiling::note_features_ns, || {
        crate::features::features_for_net(net, state)
    });
    // Task #81: Batch=1.
    let (logits, _value, _m, _points) =
        crate::profiling::timed_net_eval(1, || {
            net.eval(&feats).unwrap_or_else(|_| {
                (vec![0.0; crate::net_mcts::NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new())
            })
        });
    let mut scored: Vec<(f32, Action)> = actions
        .iter()
        .map(|a| {
            let id = action_to_id(&action_to_env_dict(state, a));
            (crate::net_mcts::policy_logit_for_id(state, &logits, id), a.clone())
        })
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    let mut node_count = 0u32;
    let mut best_action = scored[0].1.clone();
    let mut best_val = f64::NEG_INFINITY;
    let mut alpha = f64::NEG_INFINITY;
    let beta = f64::INFINITY;
    for (_, a) in scored {
        if node_count >= node_budget {
            break;
        }
        let mut g = Game { state: state.clone() };
        if g.apply_drafting(&a).is_err() {
            continue;
        }
        let val = negamax_value(
            net, &g.state, depth.saturating_sub(1), alpha, beta, perspective, &mut node_count, node_budget,
        );
        if val > best_val {
            best_val = val;
            best_action = a;
        }
        if val > alpha {
            alpha = val;
        }
    }
    best_action
}

/// Wendet `first_action` auf eine Kopie von `state` an und spielt danach
/// `n_reps`-mal (je frischer RNG-Ziehung ab diesem Punkt) per Stufe-1-Politik
/// (DFS-Blatt, deterministisch – Champion-Spielstil) bis Spielende fort.
/// Gibt den mittleren Score-Vorsprung (`player` minus Gegner) zurück.
/// `horizon_rounds`: `None` = wie bisher bis Spielende (Disagreement-Studie).
/// `Some(h)` bricht ab, sobald `h` Runden ab der aktuellen gespielt wurden,
/// und wertet den bis dahin ECHT erzielten Score-Vorsprung aus (keine
/// Schätzung -- nur ohne die Wertungsplatten-Endbonuspunkte, die erst am
/// echten Spielende dazukommen). Kappt die Rollout-Kosten drastisch fuer
/// fruehe Runden (siehe stage2_investigation.md, Stufe-3-Kalibrierung: ab
/// Runde 1 muessten sonst im Schnitt alle ~109 restlichen Zuege des GANZEN
/// Spiels durchgespielt werden, mit horizon_rounds=2 nur noch die aktuelle
/// plus eine weitere Runde).
/// `alphabeta`: `None` = Fortsetzung per Stufe-1-PUCT (`net_drafting_policy`,
/// wie bisher). `Some((depth, node_budget))` nutzt stattdessen die guenstigere
/// Alpha-Beta-Minimax-Fortsetzung (`alphabeta_choose_action`) -- Prototyp fuer
/// Stufe-3-Rollouts, siehe Kommentar vor `negamax_value`.
#[allow(clippy::too_many_arguments)]
fn mean_rollout_diff<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    first_action: &Action,
    base_sims: u32,
    c_puct: f64,
    n_reps: usize,
    player: usize,
    horizon_rounds: Option<u32>,
    alphabeta: Option<(u32, u32)>,
    rng: &mut R,
) -> f64 {
    let start_round = state.round_number;
    let mut total = 0.0;
    for _ in 0..n_reps {
        let mut g = Game { state: state.clone() };
        // Determinisierung (Weg 1, siehe evaluations/stage2_investigation.md,
        // Nutzer-Anstoss): das noch UNBEKANNTE -- Beutel-Restbestand und
        // verdeckter Kuppelstapel -- wird je Wiederholung frisch ausgewuerfelt.
        // OHNE das wuerden ALLE Wiederholungen exakt dieselbe, schon
        // feststehende Reihenfolge durchspielen (`draw_with_refill` mischt den
        // Beutel nur bei Unterversorgung neu, der Kuppelstapel wird nur EINMAL
        // beim Spielstart gemischt) -- verifiziert per Test
        // `rollout_repetitions_actually_diverge_in_bag_and_dome_order`, der
        // ohne diesen Fix fehlschlaegt (identischer Beutel/Stapel ueber alle
        // Wiederholungen). Die sichtbare Information (Fabriken, Spielerbretter,
        // Kuppel-Auslage) bleibt unveraendert -- nur das wirklich Verdeckte
        // wird neu resampelt.
        g.state.bag.tiles.shuffle(rng);
        // par.7 Variante A (2026-09-10): bekannte Rueckgabe-Bloecke bleiben
        // Bloecke, nur in sich permutiert -- kein Blickwinkel (Diagnose-
        // Rollout, keine Wurzel eines Spielers). Ohne Bloecke identisch zum
        // fruehreren `dome_tile_pool.shuffle(rng)`.
        crate::state::determinize_dome_pool(&mut g.state, None, rng);
        // `first_action` wurde vom Aufrufer gegen den urspruenglichen
        // (sichtbaren) Zustand als legal ermittelt -- das Reshuffle oben
        // betrifft nur die verdeckte Reihenfolge (Beutel-Rest/Kuppelstapel),
        // NICHT die fuer Legalitaet massgeblichen sichtbaren Felder
        // (Spielerbretter, Fabriken, Token-/Kuppel-Zaehler). Ein `Err` hier
        // waere daher ein Engine-Bug, keine erwartbare Ablehnung.
        g.apply_drafting(first_action)
            .unwrap_or_else(|e| panic!("apply_drafting fehlgeschlagen: {e}"));
        let mut guard = 0u32;
        loop {
            guard += 1;
            if guard > 2000 {
                break;
            }
            if let Some(h) = horizon_rounds {
                if g.state.phase == Phase::Drafting && g.state.round_number >= start_round + h {
                    break;
                }
            }
            match g.state.phase {
                Phase::StartPlacement | Phase::Drafting => {
                    if g.state.players.iter().any(|p| p.start_tile_pending) {
                        if start_placement_step(&mut g, rng, None).is_none() {
                            break;
                        }
                    } else if g.state.phase == Phase::Drafting {
                        let actions = drafting_actions(&g.state);
                        if actions.is_empty() {
                            break;
                        }
                        let a = if actions.len() == 1 {
                            actions[0].clone()
                        } else if let Some((depth, node_budget)) = alphabeta {
                            alphabeta_choose_action(net, &g.state, &actions, depth, node_budget)
                        } else {
                            // `move_number=0`-Platzhalter: `deterministic=true`
                            // hat in `net_drafting_policy` Vorrang vor dem
                            // τ-Annealing-Zweig, der Wert wird hier nie gelesen
                            // (siehe `net_drafting_policy`s `move_number`-Doku).
                            let (a, _, _, _) = net_drafting_policy(
                                net, &g.state, &actions, base_sims, c_puct, rng, false, true, 0, None,
                                &SearchConfig::from_env(),
                            );
                            a
                        };
                        apply_chosen_action(&mut g, a)
                            .unwrap_or_else(|e| panic!("apply_chosen_action fehlgeschlagen: {e}"));
                    } else {
                        break;
                    }
                }
                // Task #20 bewusst NICHT verdrahtet: dies ist ein interner
                // Rollout-SUCH-Kontext (Stufe 3, `mean_rollout_diff` bewertet
                // hypothetische Fortsetzungen fuer die Drafting-Zugwahl von
                // `play_stage3_vs_stage1_game`) -- analog zur Begruendung fuer
                // `round_transition.rs::resolve_to_pre_chance` (siehe dort):
                // Konsistenz der Such-/Rollout-Politik geht vor, `net` bliebe
                // hier zwar verfuegbar, aber ungenutzt.
                Phase::Tiling => {
                    tiling_step(&mut g, None, rng);
                }
                _ => break,
            }
        }
        if g.state.phase == Phase::End {
            let _ = g.apply_end_scoring();
        }
        let opp = 1 - player;
        total += (g.state.players[player].score - g.state.players[opp].score) as f64;
    }
    total / n_reps.max(1) as f64
}

// ── Stufe 3: explizite Zufallsmittelung über Rundengrenzen (Rollouts) ───────
// Begründung siehe `evaluations/stage2_investigation.md`: AlphaZero (Schach/
// Go) hat keine Zufallsknoten im Suchbaum, weil dort kein Zufall zwischen
// Zügen liegt. Backgammon/Scrabble-Programme lösen das nicht durch ein
// größeres Wertenetz, sondern durch explizite Mittelung über den Zufall
// (Rollouts). Stufe 1 hatte (wie Stufe 2, mittlerweile entfernt) null
// Zufallsknoten -- der Suchbaum endet exakt an der Rundengrenze
// (`terminal = phase != Drafting`) und überließ den kompletten Rest
// (Beutel-Nachschub künftiger Runden) frueher dem Wertenetz. Stufe 3 ersetzt
// diese Schätzung durch echte Simulation: die vielversprechendsten
// Kandidatenzüge (Top-K nach Netz-Suche) werden je `n_reps`-mal mit
// unabhängigem Zufall (Beutel-Nachschub) bis Spielende fortgesetzt
// (Stufe-1-Politik als Fortsetzung), der beste mittlere Score-Vorsprung
// gewinnt. Braucht keinen Value-Head (reine Policy+DFS-Simulation), ist aber
// pro Zug deutlich teurer.

/// Diagnose-Zaehler (Trigger-Rate des Rollout-Tiebreaks) fuer die
/// Stufe-3-Kalibrierung -- siehe `run_stage3_vs_stage1_arena`, das sie vor
/// jedem Lauf zuruecksetzt und am Ende ausliest/loggt.
static STAGE3_DECISIONS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static STAGE3_ROLLOUTS_TRIGGERED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Zaehlt besuchte Knoten (`negamax_value`-Aufrufe) bzw. Top-Level-Aufrufe
/// von `alphabeta_choose_action` -- Kalibrierungshilfe fuer depth/node_budget.
pub(crate) static ALPHABETA_NODE_VISITS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub(crate) static ALPHABETA_CALLS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Wählt EINE Drafting-Aktion per Stufe 3: Top-K-Kandidaten (nach Besuchen
/// einer günstigen Vorab-Suche, DFS-Blatt) werden je `n_reps`-mal per
/// Rollout (begrenzt auf `horizon_rounds` Runden statt Spielende) bewertet,
/// bester mittlerer Score-Vorsprung gewinnt. NUR fuer Runde-1/2-Entscheidungen
/// aufgerufen (siehe `play_stage3_vs_stage1_game`) -- ein Besuchsanteil-/
/// Q-Wert-basiertes "nur bei knappen Entscheidungen"-Kriterium (das
/// TD-Gammon/Maven-Muster) wurde gemessen und verworfen: bei ~20-43
/// Kandidaten je Runde verteilt die guenstige Suche Besuche zu duenn, um
/// "knapp" verlaesslich von "eindeutig" zu unterscheiden (94% aller
/// Entscheidungen lagen selbst unter margin=0.30 noch "knapp" -- kein
/// brauchbares Signal). Die Rundenbegrenzung ist der robustere Kosten-Hebel:
/// billig UND genau dort, wo die Mehrrunden-Frage zaehlt (siehe
/// evaluations/stage2_investigation.md, Stufe-3-Kalibrierung). Fällt auf die
/// einzige Aktion zurück, falls nur eine legal ist.
#[allow(clippy::too_many_arguments)]
fn stage3_choose_action<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    actions: &[Action],
    shortlist_sims: u32,
    rollout_sims: u32,
    c_puct: f64,
    top_k: usize,
    n_reps: usize,
    horizon_rounds: u32,
    alphabeta_depth: u32,
    alphabeta_node_budget: u32,
    rng: &mut R,
) -> Action {
    if actions.len() <= 1 {
        return actions.first().cloned().unwrap_or(Action::Pass);
    }
    // Kandidaten-Vorauswahl: guenstige Suche (wie Stufe 1), Top-K nach Besuchen
    // -- nicht ALLE Legalzuege ausrollen, das waere zu teuer.
    let sims = net_effective_sims(shortlist_sims, actions.len());
    // Diagnose-Werkzeug (Stufe-3-Rollout-Shortlisting, siehe Funktionskommentar)
    // -- AUSSERHALB des Wave-1-Scopes von PREREG_agent_encapsulation.md, liest
    // daher wie bisher aus der Umgebung (jetzt ueber `SearchConfig::from_env()`).
    let mut stats = net_root_child_stats(net, state, sims, c_puct, false, rng, &SearchConfig::from_env());
    stats.sort_by(|a, b| b.1.cmp(&a.1)); // absteigend nach Besuchen
    if stats.is_empty() {
        return actions[0].clone();
    }
    STAGE3_DECISIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    STAGE3_ROLLOUTS_TRIGGERED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let player = state.current_player;
    let mut best_action = stats[0].0.clone();
    let mut best_score = f64::NEG_INFINITY;
    let alphabeta = Some((alphabeta_depth, alphabeta_node_budget));
    for (a, _visits, _q) in stats.into_iter().take(top_k.max(1)) {
        let mean_diff = mean_rollout_diff(
            net, state, &a, rollout_sims, c_puct, n_reps, player, Some(horizon_rounds), alphabeta, rng,
        );
        if mean_diff > best_score {
            best_score = mean_diff;
            best_action = a;
        }
    }
    best_action
}

/// Haenger-Alarm (Sekunden) der Stufe-3-Arena (Code-Review 2026-10-02 Befund
/// 20). Bis dahin war 3.600 s die ABBRUCHBEDINGUNG: Stufe 3 macht je Zug
/// deutlich mehr Arbeit (Top-K x n_reps Rollouts), deshalb kein
/// `net_game_timeout_secs`. Jetzt ist sie nur noch Alarm und wird wie in den
/// anderen Arenen um [`ARENA_HANG_ALARM_FACTOR`] grosszuegiger gesetzt als das
/// alte Limit; die eigentliche Abbruchbedingung ist [`MAX_GAME_STEPS`].
pub(super) const STAGE3_HANG_ALARM_SECS: u64 = 3_600 * ARENA_HANG_ALARM_FACTOR;

/// Ein Spiel Stufe 3 (Brett 0) vs. Stufe 1 (Brett 1), dasselbe Netz. Analog zu
/// `play_net_vs_net_game`, nur dass Brett 0 bis einschliesslich Runde
/// `stage3_max_round` `stage3_choose_action` nutzt (danach faellt es auf
/// reine Stufe 1 zurueck -- Kosten-Hebel, siehe stage3_choose_action).
#[allow(clippy::too_many_arguments)]
pub(super) fn play_stage3_vs_stage1_game<R: Rng + ?Sized>(
    net: &Net,
    sims1: u32,
    stage3_shortlist_sims: u32,
    stage3_rollout_sims: u32,
    c_puct: f64,
    top_k: usize,
    n_reps: usize,
    horizon_rounds: u32,
    stage3_max_round: u32,
    alphabeta_depth: u32,
    alphabeta_node_budget: u32,
    scoring_ids: Vec<usize>,
    names: [String; 2],
    first_player: usize,
    game_seed: u64,
    max_steps: u32,
    hang_alarm_secs: u64,
    rng: &mut R,
) -> Value {
    let mut game = Game::start(names, first_player, scoring_ids, rng);
    let mut steps = 0u32;
    let mut guard = 0u32;
    let t_start = std::time::Instant::now();
    // Code-Review 2026-10-02 Befund 20: bis dahin brach diese Schleife nach
    // Wanduhr (3.600 s) ab und gab den Zwischenstand OHNE Markierung in die
    // Wertung -- derselbe Defekt, den der `MAX_GAME_STEPS`-Abschnitt am
    // Modulkopf fuer die anderen Arenen behebt. Jetzt dieselbe Bauform:
    // Schrittlimit als Abbruch, Wanduhr nur als Haenger-Alarm
    // (`STAGE3_HANG_ALARM_SECS`), Ergebnis mit `completed`/`abort_reason`.
    let mut abort: Option<GameAbort> = None;
    loop {
        guard += 1;
        if let Some(a) = game_loop_abort(guard, max_steps, t_start, hang_alarm_secs) {
            report_game_abort(a, game_seed, steps, t_start);
            abort = Some(a);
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
                    let pi = game.state.current_player;
                    let actions = drafting_actions(&game.state);
                    let chosen = if actions.len() == 1 {
                        actions[0].clone()
                    } else if pi == 0 && game.state.round_number <= stage3_max_round {
                        stage3_choose_action(
                            net, &game.state, &actions, stage3_shortlist_sims, stage3_rollout_sims,
                            c_puct, top_k, n_reps, horizon_rounds, alphabeta_depth, alphabeta_node_budget, rng,
                        )
                    } else {
                        let s = net_effective_sims(sims1, actions.len());
                        crate::provocation::preference_move(&game.state)
                            .or_else(|| crate::plate_builder::drafting_preference(&game.state))
                            .or_else(|| crate::plate_builder::dome_preference(&game.state))
                            .or_else(|| {
                                net_search_drafting_action(
                                    net, &game.state, s, c_puct, false, rng, &SearchConfig::from_env(),
                                )
                            })
                            .unwrap_or_else(|| actions[0].clone())
                    };
                    apply_chosen_action(&mut game, chosen)
                        .unwrap_or_else(|e| panic!("apply_chosen_action fehlgeschlagen: {e}"));
                    steps += 1;
                } else {
                    break;
                }
            }
            // Task #20 bewusst NICHT verdrahtet (Stage3-vs-Stage1-Diagnose-
            // Arena, nicht Teil des benannten Aufgabenumfangs).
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
                        let _ = game.apply_tiling(&TilingMove::EndTiling { player: pi }, rng);
                    }
                }
                steps += 1;
            }
            _ => break,
        }
    }
    let completed = game.state.phase == Phase::End;
    if completed {
        let _ = game.apply_end_scoring();
    }
    let p0 = &game.state.players[0];
    let p1 = &game.state.players[1];
    let mut out = json!({
        "scores": [p0.score, p1.score],
        "scores_unclamped": [p0.score_unclamped, p1.score_unclamped],
        "winner": determine_winner(&game.state),
        "steps": steps,
        "total_floor": [p0.total_floor_penalties, p1.total_floor_penalties],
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
        // Aktive Wertungsplatten mitschreiben (2026-07-29): ohne sie liess
        // sich bei keinem Arena-A/B pruefen, ob ein Effekt an der Platten-
        // Konfiguration haengt -- bei Task #16 blieb genau diese Frage offen,
        // und fuer den #21-Doku-Lauf (Endwertungs-Fix) ist sie zentral.
        "scoring_tile_ids": game.state.scoring_tile_ids,
    });
    insert_completion_fields(&mut out, completed, abort);
    out
}

/// `n_games` Spiele Stufe 3 (Brett 0) vs. Stufe 1 (Brett 1), dasselbe Netz,
/// Startspieler alternierend. Gibt JSON-Array `[{scores:[Stufe3,Stufe1],
/// winner, …}]` (Format wie `run_net_vs_net_arena`, Elo/SPRT rechnet
/// `arena.py`).
#[allow(clippy::too_many_arguments)]
pub fn run_stage3_vs_stage1_arena(
    model_path: &str,
    n_games: usize,
    sims1: u32,
    stage3_shortlist_sims: u32,
    stage3_rollout_sims: u32,
    c_puct: f64,
    top_k: usize,
    n_reps: usize,
    horizon_rounds: u32,
    stage3_max_round: u32,
    alphabeta_depth: u32,
    alphabeta_node_budget: u32,
    seed: u64,
    num_threads: usize,
) -> Result<String, String> {
    let net = std::sync::Arc::new(Net::load_auto(model_path).map_err(|e| e.to_string())?);
    use std::sync::atomic::Ordering;
    STAGE3_DECISIONS.store(0, Ordering::Relaxed);
    STAGE3_ROLLOUTS_TRIGGERED.store(0, Ordering::Relaxed);

    let play = |i: usize| -> Value {
        let game_seed = seed.wrapping_add((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut rng = StdRng::seed_from_u64(game_seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let first = i % 2;
        let names = ["Stufe3".to_string(), "Stufe1".to_string()];
        play_stage3_vs_stage1_game(
            &net, sims1, stage3_shortlist_sims, stage3_rollout_sims, c_puct, top_k, n_reps,
            horizon_rounds, stage3_max_round, alphabeta_depth, alphabeta_node_budget, ids, names, first,
            game_seed, MAX_GAME_STEPS, STAGE3_HANG_ALARM_SECS, &mut rng,
        )
    };

    let mut all: Vec<Value> = if num_threads <= 1 {
        (0..n_games).map(play).collect()
    } else {
        match rayon::ThreadPoolBuilder::new().num_threads(num_threads).build() {
            Ok(pool) => pool.install(|| (0..n_games).into_par_iter().map(play).collect()),
            Err(_) => (0..n_games).map(play).collect(),
        }
    };
    // Trigger-Rate des Rollout-Tiebreaks als eigenes Diagnose-Objekt anhaengen
    // (Kalibrierungs-Hilfe, siehe evaluations/stage2_investigation.md) --
    // arena.py liest es separat aus, kein Einfluss auf die Spiel-Auswertung.
    let decisions = STAGE3_DECISIONS.load(Ordering::Relaxed);
    let triggered = STAGE3_ROLLOUTS_TRIGGERED.load(Ordering::Relaxed);
    all.push(json!({
        "stage3_diagnostics": true,
        "decisions": decisions,
        "rollouts_triggered": triggered,
        "trigger_rate": if decisions > 0 { triggered as f64 / decisions as f64 } else { 0.0 },
    }));
    Ok(serde_json::to_string(&Value::Array(all)).unwrap_or_else(|_| "[]".to_string()))
}
