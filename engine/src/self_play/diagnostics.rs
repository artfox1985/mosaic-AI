//! Diagnosen: Kendall-tau, Geschwister-Ranking, Stapel-Peek, Wert-Rauschboden (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Kendall-Tau (unnormalisiert, Tau-a) zwischen zwei parallelen Werte-Listen
/// -- Anteil konkordanter minus diskordanter Paare, [-1,1]. Bei `n<2` (kein
/// Paar möglich) `0.0` (neutral, nicht "perfekt übereinstimmend").
fn kendall_tau(pairs: &[(f64, f64)]) -> f64 {
    let n = pairs.len();
    if n < 2 {
        return 0.0;
    }
    let mut concordant = 0i64;
    let mut discordant = 0i64;
    for i in 0..n {
        for j in (i + 1)..n {
            let (xa, ya) = pairs[i];
            let (xb, yb) = pairs[j];
            let dx = xa - xb;
            let dy = ya - yb;
            let sign = dx * dy;
            if sign > 0.0 {
                concordant += 1;
            } else if sign < 0.0 {
                discordant += 1;
            }
        }
    }
    let total = (concordant + discordant) as f64;
    if total <= 0.0 {
        0.0
    } else {
        (concordant - discordant) as f64 / total
    }
}

/// Geschwister-Ranking-Diagnose (Nutzer-Auftrag nach externem Kollegen-
/// Vorschlag, 2026-07-20, siehe `evaluations/Bugfixes.txt` Punkt 3): PUCT
/// braucht keine absolute Kalibrierung des Value-Heads, sondern die
/// richtige RANGFOLGE unter den Kindern eines Knotens ("Geschwister") --
/// das ist eine andere, praxisnähere Frage als das bisher gemessene globale
/// Val-R². Läuft die Netz-eigene Suche (`net_search_drafting_action`,
/// dieselbe Zustandsverteilung wie die echte Live-Suche, kein künstlicher
/// Random-Walk) ein Spiel weit, sammelt dabei bis zu `n_states_per_round`
/// Runde-1/2-Drafting-Entscheidungspunkte ein. Für jeden gesammelten
/// Zustand: alle (bzw. bis zu `max_children`, zufällig gezogen falls mehr)
/// legalen Nachfolgezustände sowohl per trainiertem Netz-Value als auch per
/// exaktem DFS-Solver (Ground Truth, `crate::mcts::evaluate` -- absolute
/// Pro-Spieler-Werte, unabhängig davon wer gerade am Zug ist, funktioniert
/// daher unverändert für JEDEN Nachfolgezustand) auswerten, Kendall-Tau
/// zwischen beiden Rangfolgen berechnen. Aggregiert nach Runde als JSON
/// zurückgegeben.
///
/// Netz-Ranking bewusst NICHT über den (im Live-Suche-Blattwert genutzten,
/// separat als nicht hilfreich getesteten, siehe `MIRROR_OTHER_VAL`-
/// Kommentar) Flip-Klon für die Gegner-Perspektive -- stattdessen der
/// native, garantiert In-Distribution Ein-Forward-Pass auf dem tatsächlichen
/// Nachfolgezustand (dessen `current_player` nach dem Zug auf den GEGNER
/// zeigt): Ranking nach `1 - value_to_win_prob(...)` (höher = besser für
/// den ziehenden Spieler) ist ordnungsäquivalent zur Gegner-Sicht, keine
/// zusätzliche Annahme nötig.
pub fn sibling_ranking_diagnostic(
    model_path: &str,
    n_states_per_round: usize,
    max_children: usize,
    walk_sims: u32,
    seed: u64,
) -> Result<String, String> {
    let net = Net::load_auto(model_path).map_err(|e| e.to_string())?;
    let mut rng = StdRng::seed_from_u64(seed);
    let target_rounds = [1u32, 2u32];
    let mut taus: std::collections::HashMap<u32, Vec<f64>> = std::collections::HashMap::new();
    let mut sib_counts: std::collections::HashMap<u32, Vec<usize>> = std::collections::HashMap::new();

    let mut game_idx = 0u64;
    loop {
        let need_more = target_rounds
            .iter()
            .any(|r| taus.get(r).map(|v| v.len()).unwrap_or(0) < n_states_per_round);
        if !need_more || game_idx > 300 {
            break;
        }
        game_idx += 1;

        let names = ["A".to_string(), "B".to_string()];
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let mut rng_game =
            StdRng::seed_from_u64(seed.wrapping_add(game_idx.wrapping_mul(0x9E37_79B9_7F4A_7C15)));
        let mut game = Game::start(names, 0, ids, &mut rng_game);
        let t_start = std::time::Instant::now();
        let mut guard = 0u32;
        while guard < 2000 && t_start.elapsed().as_secs() < 120 {
            guard += 1;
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
                    } else if game.state.phase == Phase::Drafting {
                        let round = game.state.round_number;
                        let need_this_round = target_rounds.contains(&round)
                            && taus.get(&round).map(|v| v.len()).unwrap_or(0) < n_states_per_round;
                        let actions = drafting_actions(&game.state);
                        if need_this_round && actions.len() > 1 {
                            let mover = game.state.current_player;
                            let sampled: Vec<_> = if actions.len() > max_children {
                                let mut idxs: Vec<usize> = (0..actions.len()).collect();
                                idxs.shuffle(&mut rng);
                                idxs.truncate(max_children);
                                idxs.into_iter().map(|i| actions[i].clone()).collect()
                            } else {
                                actions.clone()
                            };
                            let mut pairs: Vec<(f64, f64)> = Vec::new();
                            for act in &sampled {
                                let mut g2 = Game { state: game.state.clone() };
                                if g2.apply_drafting(act).is_ok() {
                                    let feats = crate::features::features_for_net(&net, &g2.state);
                                    let net_mover_val = net
                                        .eval(&feats)
                                        .map(|(_, v, _, _)| {
                                            1.0 - (v.first().copied().unwrap_or(0.0) as f64 + 1.0) / 2.0
                                        })
                                        .unwrap_or(0.5);
                                    let dfs_mover_val = crate::mcts::evaluate(&g2.state, 0)[mover];
                                    pairs.push((net_mover_val, dfs_mover_val));
                                }
                            }
                            if pairs.len() >= 2 {
                                let tau = kendall_tau(&pairs);
                                taus.entry(round).or_default().push(tau);
                                sib_counts.entry(round).or_default().push(pairs.len());
                            }
                        }
                        if actions.is_empty() {
                            break;
                        }
                        let s = net_effective_sims(walk_sims, actions.len());
                        match net_search_drafting_action(
                            &net, &game.state, s, 1.5, false, &mut rng_game, &SearchConfig::from_env(),
                        ) {
                            Some(act) => {
                                apply_chosen_action(&mut game, act)?;
                            }
                            None => break,
                        }
                    } else {
                        break;
                    }
                }
                // Task #20 bewusst NICHT verdrahtet (Sibling-Ranking-
                // Diagnose-Walk, nicht Teil des benannten Aufgabenumfangs).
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
                            let _ = game.apply_tiling(&TilingMove::EndTiling { player: pi }, &mut rng_game);
                        }
                    }
                }
                _ => break,
            }
        }
    }

    let mut result = serde_json::Map::new();
    for &round in &target_rounds {
        let round_taus = taus.get(&round).cloned().unwrap_or_default();
        let n = round_taus.len();
        let mean = if n > 0 { round_taus.iter().sum::<f64>() / n as f64 } else { 0.0 };
        let avg_sib = sib_counts
            .get(&round)
            .map(|v| v.iter().sum::<usize>() as f64 / v.len().max(1) as f64)
            .unwrap_or(0.0);
        result.insert(
            format!("round_{round}"),
            json!({ "n_states": n, "mean_kendall_tau": mean, "avg_siblings": avg_sib }),
        );
    }
    Ok(serde_json::to_string(&Value::Object(result)).unwrap_or_else(|_| "{}".to_string()))
}

/// Bindungs-Check für Fund 6 (Nutzer-Auftrag, 2026-07-20): BEVOR mehr Arbeit
/// in die Kuppelstapel-Determinisierung fließt -- der `SHUFFLE_STACK_PEEK_
/// IN_SEARCH`-Test (17%→9% Siege, siehe net_mcts.rs) deutet schon darauf
/// hin, dass die durch Neumischen eingeführte Varianz größer war als der
/// eigentliche Orakel-Bias. Misst direkt: (a) wie oft `DrawStackPeek` unter
/// den legalen Aktionen ist bzw. von der Netz-Suche tatsächlich GESPIELT
/// wird, (b) an tatsächlich gespielten Peek-Entscheidungen die Wertspanne
/// (max-min) des Netz-Blattwerts über ALLE aktuell im `dome_tile_pool`
/// verbleibenden Platten-Identitäten (statt der einen echten) -- kleine
/// Spanne/seltene Peeks == der Orakel-Bias ist marginal, Fund 6 gehört ans
/// Ende der Liste. Läuft die Netz-eigene Suche ein Spiel weit (realistische
/// Zustandsverteilung, `walk_sims` moderat), aggregiert nach Runde.
pub fn draw_stack_peek_impact_diagnostic(
    model_path: &str,
    n_games: usize,
    walk_sims: u32,
    seed: u64,
) -> Result<String, String> {
    let net = Net::load_auto(model_path).map_err(|e| e.to_string())?;
    let mut rng = StdRng::seed_from_u64(seed);
    let mut total_decisions: std::collections::HashMap<u32, u64> = std::collections::HashMap::new();
    let mut peek_offered: std::collections::HashMap<u32, u64> = std::collections::HashMap::new();
    let mut peek_chosen: std::collections::HashMap<u32, u64> = std::collections::HashMap::new();
    let mut value_spreads: std::collections::HashMap<u32, Vec<f64>> = std::collections::HashMap::new();

    for game_idx in 0..n_games {
        let names = ["A".to_string(), "B".to_string()];
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let mut rng_game = StdRng::seed_from_u64(
            seed.wrapping_add((game_idx as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)),
        );
        let mut game = Game::start(names, 0, ids, &mut rng_game);
        let t_start = std::time::Instant::now();
        let mut guard = 0u32;
        while guard < 2000 && t_start.elapsed().as_secs() < 120 {
            guard += 1;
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
                    } else if game.state.phase == Phase::Drafting {
                        let round = game.state.round_number;
                        let actions = drafting_actions(&game.state);
                        if actions.is_empty() {
                            break;
                        }
                        *total_decisions.entry(round).or_insert(0) += 1;
                        let offers_peek = actions.contains(&Action::DrawStackPeek);
                        if offers_peek {
                            *peek_offered.entry(round).or_insert(0) += 1;
                        }
                        let s = net_effective_sims(walk_sims, actions.len());
                        let chosen = match net_search_drafting_action(
                            &net, &game.state, s, 1.5, false, &mut rng_game, &SearchConfig::from_env(),
                        ) {
                            Some(act) => act,
                            None => break,
                        };
                        if chosen == Action::DrawStackPeek {
                            *peek_chosen.entry(round).or_insert(0) += 1;
                            let pool = game.state.dome_tile_pool.clone();
                            let mover = game.state.current_player;
                            if pool.len() >= 2 {
                                let mut vals: Vec<f64> = Vec::new();
                                for tile in &pool {
                                    let mut hypo = game.state.clone();
                                    hypo.players[mover].apply_score(-1);
                                    hypo.pending_stack_draw.push(tile.clone());
                                    let feats = crate::features::features_for_net(&net, &hypo);
                                    if let Ok((_, v, _, _)) = net.eval(&feats) {
                                        vals.push((v.first().copied().unwrap_or(0.0) as f64 + 1.0) / 2.0);
                                    }
                                }
                                if vals.len() >= 2 {
                                    let lo = vals.iter().cloned().fold(f64::INFINITY, f64::min);
                                    let hi = vals.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
                                    value_spreads.entry(round).or_default().push(hi - lo);
                                }
                            }
                        }
                        apply_chosen_action(&mut game, chosen)?;
                    } else {
                        break;
                    }
                }
                // Task #20 bewusst NICHT verdrahtet (Draw-Stack-Peek-Impact-
                // Diagnose, nicht Teil des benannten Aufgabenumfangs).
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
                            let _ = game.apply_tiling(&TilingMove::EndTiling { player: pi }, &mut rng_game);
                        }
                    }
                }
                _ => break,
            }
        }
    }

    let mut result = serde_json::Map::new();
    for round in 1..=5u32 {
        let total = *total_decisions.get(&round).unwrap_or(&0);
        let offered = *peek_offered.get(&round).unwrap_or(&0);
        let chosen = *peek_chosen.get(&round).unwrap_or(&0);
        let spreads = value_spreads.get(&round).cloned().unwrap_or_default();
        let n_spread = spreads.len();
        let mean_spread = if n_spread > 0 { spreads.iter().sum::<f64>() / n_spread as f64 } else { 0.0 };
        let max_spread = spreads.iter().cloned().fold(0.0f64, f64::max);
        result.insert(
            format!("round_{round}"),
            json!({
                "total_decisions": total,
                "peek_offered": offered,
                "peek_chosen": chosen,
                "peek_chosen_rate": if total > 0 { chosen as f64 / total as f64 } else { 0.0 },
                "n_value_spread_samples": n_spread,
                "mean_value_spread": mean_spread,
                "max_value_spread": max_spread,
            }),
        );
    }
    Ok(serde_json::to_string(&Value::Object(result)).unwrap_or_else(|_| "{}".to_string()))
}

/// Noise-Floor-Test für eine beliebige Runde (`evaluations/value head
/// tests.txt`, Punkt 1 -- externer Kollegen-Vorschlag, "wichtigster Test,
/// weil er den Lösungsraum halbiert"; ursprünglich nur für Runde 1, auf
/// Nutzer-Wunsch 2026-07-21 auf `target_round` verallgemeinert, um
/// Runde 2/3 vergleichbar zu prüfen): wie viel Value-R² ist in
/// `target_round` ÜBERHAUPT erreichbar, selbst wenn ein Head das Ziel
/// perfekt lernen würde? Sampelt `n_states` realistische
/// `target_round`-Entscheidungspunkte per Heuristik-Walk (KEINE Netz-
/// Abhängigkeit -- das Ziel ist eine Eigenschaft des LABELS, nicht eines
/// bestimmten Modells) und spielt je Zustand `k_rollouts`
/// unabhängige Heuristik-Fortsetzungen bis Spielende (Beutel/Kuppelstapel
/// je Wiederholung neu gemischt, gleiches Determinisierungs-Muster wie
/// `mean_rollout_diff`, verifiziert per
/// `rollout_repetitions_actually_diverge_in_bag_and_dome_order`).
///
/// Label = aktuelle Value-Zielformel (VALUE_SCHEMA_VERSION=15, Fund 7):
/// `tanh((own_unclamped - opp_unclamped) / VALUE_SCALE)`, aus der Sicht des
/// Spielers, der am gesampelten Zustand am Zug ist.
///
/// Varianzzerlegung (Einweg-Zufallseffekte-Modell/ANOVA, NICHT die naive
/// Varianz der Rollout-Mittelwerte -- Bias-Fix, 2026-07-20, Nutzer-Anstoss
/// nach dem ersten Lauf dieser Diagnose): die beobachtete Varianz der
/// Rollout-MITTELWERTE über die Zustände schätzt `Var(E[y|s]) +
/// E[Var(y|s)]/k_rollouts`, NICHT `Var(E[y|s])` allein -- jeder Mittelwert
/// ist selbst nur aus `k_rollouts` Stichproben geschätzt, der
/// Standardfehler dieser Schätzung geht sonst fälschlich als erklärbare
/// Signal-Varianz durch. Korrektur: `Var(E[y|s])_korrigiert =
/// Var(Mittelwerte)_beobachtet - E[Var(y|s)]/k_rollouts` (kann durch
/// Stichprobenrauschen leicht negativ ausfallen, wenn der wahre Wert nahe
/// 0 liegt -- für die R²-Berechnung bei 0 gekappt). Maximal erreichbares
/// R² = `Var(E[y|s])_korrigiert / Var(y)`. Deckel ~0.05-0.1: Runde-1-
/// Rauschen ist eine Eigenschaft des Ziels selbst (kein Lern-/Feature-
/// Problem lösbar) -- das Ziel müsste geändert werden (z.B. TD-/
/// Rundenübergangs-Bootstrap-Labels). Deckel 0.3+: echtes, noch nicht
/// ausgeschöpftes Lernpotenzial. Der Korrekturterm skaliert mit
/// `1/k_rollouts` -- NICHT mit `n_states` -- ein größeres `k_rollouts`
/// (statt mehr Zustände) macht die Schätzung präziser.
pub fn value_noise_floor_diagnostic(
    n_states: usize,
    k_rollouts: usize,
    walk_sims: u32,
    rollout_sims: u32,
    target_round: u32,
    seed: u64,
) -> Result<String, String> {
    // Phase 1 (billig, sequenziell): `n_states` `target_round`-
    // Entscheidungspunkte per Heuristik-Walk sammeln -- höchstens 1 je
    // Partie (Diversität über verschiedene Trajektorien statt mehrfach aus
    // derselben, analog `sibling_ranking_diagnostic`).
    let mut rng = StdRng::seed_from_u64(seed);
    let mut sampled_states: Vec<GameState> = Vec::with_capacity(n_states);
    let mut game_idx = 0u64;
    while sampled_states.len() < n_states && game_idx < (n_states as u64) * 6 + 20 {
        game_idx += 1;
        let names = ["A".to_string(), "B".to_string()];
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let mut rng_game =
            StdRng::seed_from_u64(seed.wrapping_add(game_idx.wrapping_mul(0x9E37_79B9_7F4A_7C15)));
        let mut game = Game::start(names, 0, ids, &mut rng_game);
        let t_start = std::time::Instant::now();
        let mut guard = 0u32;
        let mut collected_this_game = false;
        while guard < 500 && t_start.elapsed().as_secs() < 60 {
            guard += 1;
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
                    } else if game.state.phase == Phase::Drafting {
                        let actions = drafting_actions(&game.state);
                        if actions.is_empty() {
                            break;
                        }
                        if !collected_this_game && game.state.round_number == target_round && actions.len() > 1 {
                            collected_this_game = true;
                            sampled_states.push(game.state.clone());
                            if sampled_states.len() >= n_states {
                                break;
                            }
                        }
                        // Hauptspiel per Heuristik weiterführen (Walk zum
                        // nächsten realistischen Zustand), unabhängig davon
                        // ob dieser Schritt gesampelt wurde.
                        let s = dynamic_sims(walk_sims, actions.len());
                        let a = search_drafting_action(&game.state, s, 1.5, &mut rng)
                            .unwrap_or_else(|| actions[0].clone());
                        game.apply_drafting(&a)?;
                    } else {
                        break;
                    }
                }
                // Task #20 bewusst NICHT verdrahtet (reiner Heuristik-Walk,
                // kein Netz in diesem Kontext geladen).
                Phase::Tiling => {
                    tiling_step(&mut game, None, &mut rng);
                }
                _ => break,
            }
        }
    }

    // Phase 2 (teuer, RAYON-PARALLEL über die Zustände): je Zustand
    // `k_rollouts` unabhängige Heuristik-Fortsetzungen bis Spielende
    // (Beutel/Kuppelstapel je Wiederholung neu gemischt, gleiches
    // Determinisierungs-Muster wie `mean_rollout_diff`, verifiziert per
    // `rollout_repetitions_actually_diverge_in_bag_and_dome_order`).
    // Deterministisch trotz Parallelität: jeder Zustands-Index bekommt
    // seinen EIGENEN, vom Index abgeleiteten RNG-Strom.
    let results: Vec<(f64, f64)> = sampled_states
        .par_iter()
        .enumerate()
        .filter_map(|(idx, sample_state)| {
            let mut rng = StdRng::seed_from_u64(seed.wrapping_add((idx as u64).wrapping_mul(0xD1B5_4A32_D192_ED03)));
            let player = sample_state.current_player;
            let opp = 1 - player;
            let mut ys: Vec<f64> = Vec::with_capacity(k_rollouts);
            for _ in 0..k_rollouts {
                let mut g2 = Game { state: sample_state.clone() };
                g2.state.bag.tiles.shuffle(&mut rng);
                // par.7 Variante A, wie in `mean_rollout_diff`.
                crate::state::determinize_dome_pool(&mut g2.state, None, &mut rng);
                let mut rguard = 0u32;
                loop {
                    rguard += 1;
                    if rguard > 4000 {
                        break;
                    }
                    match g2.state.phase {
                        Phase::StartPlacement | Phase::Drafting => {
                            if g2.state.players.iter().any(|p| p.start_tile_pending) {
                                if start_placement_step(&mut g2, &mut rng, None).is_none() {
                                    break;
                                }
                            } else if g2.state.phase == Phase::Drafting {
                                let acts = drafting_actions(&g2.state);
                                if acts.is_empty() {
                                    break;
                                }
                                let a = if acts.len() == 1 {
                                    acts[0].clone()
                                } else {
                                    let s = dynamic_sims(rollout_sims, acts.len());
                                    search_drafting_action(&g2.state, s, 1.5, &mut rng)
                                        .unwrap_or_else(|| acts[0].clone())
                                };
                                let _ = g2.apply_drafting(&a);
                            } else {
                                break;
                            }
                        }
                        // Task #20 bewusst NICHT verdrahtet (reiner Heuristik-
                        // Rollout, kein Netz in diesem Kontext geladen).
                        Phase::Tiling => {
                            tiling_step(&mut g2, None, &mut rng);
                        }
                        _ => break,
                    }
                }
                if g2.state.phase == Phase::End {
                    let _ = g2.apply_end_scoring();
                }
                let own = g2.state.players[player].score_unclamped as f64;
                let opp_s = g2.state.players[opp].score_unclamped as f64;
                ys.push(((own - opp_s) / crate::mcts::VALUE_SCALE).tanh());
            }
            if ys.len() < 2 {
                return None;
            }
            let n = ys.len() as f64;
            let mean = ys.iter().sum::<f64>() / n;
            // UNVERZERRTE Stichprobenvarianz (÷(k-1), Bessel-Korrektur) --
            // wird unten fuer die Between-States-Bias-Korrektur gebraucht
            // (siehe Kommentar dort). Mit ÷k allein waere dieser Schaetzer
            // selbst schon leicht nach unten verzerrt.
            let var = ys.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0);
            Some((mean, var))
        })
        .collect();
    let (state_means, state_vars): (Vec<f64>, Vec<f64>) = results.into_iter().unzip();

    let n = state_means.len();
    if n < 2 {
        return Err(format!("Zu wenige auswertbare Runde-1-Zustände gesammelt ({n}/{n_states})"));
    }
    let grand_mean = state_means.iter().sum::<f64>() / n as f64;
    // Beobachtete Varianz der ROLLOUT-MITTELWERTE ueber die Zustaende --
    // schaetzt NICHT direkt Var(E[y|s]) (den erklaerbaren Anteil), sondern
    // Var(E[y|s]) + E[Var(y|s)]/k, weil jeder Mittelwert selbst nur aus
    // k_rollouts Stichproben geschaetzt ist (Standardfehler der
    // Mittelwertbildung geht mit rein). Ohne Korrektur wuerde dieser
    // "Rausch-Aufschlag" faelschlich als erklaerbare Signal-Varianz
    // gezaehlt -- Bug im ersten Lauf dieser Diagnose (2026-07-20, vom
    // Nutzer angestossen), hier behoben.
    let var_between_raw = state_means.iter().map(|m| (m - grand_mean).powi(2)).sum::<f64>() / (n as f64 - 1.0);
    let var_within_mean = state_vars.iter().sum::<f64>() / n as f64;
    // Bias-Korrektur (Einweg-Zufallseffekte-Modell, analog ANOVA):
    // Var(E[y|s])_korrigiert = Var(Mittelwerte)_beobachtet - E[Var(y|s)]/k.
    // Kann durch Stichprobenrauschen leicht negativ ausfallen, wenn der
    // wahre Wert nahe 0 liegt -- fuer die R²-Berechnung bei 0 gekappt
    // (eine Varianz kann nicht negativ sein), der ungekappte Wert bleibt
    // im JSON sichtbar (wichtig fuer die Einordnung "nahe Null" vs.
    // "eindeutig positiv").
    let var_between_corrected = var_between_raw - var_within_mean / k_rollouts as f64;
    let var_between_corrected_clamped = var_between_corrected.max(0.0);
    let var_total = var_between_corrected_clamped + var_within_mean;
    let max_r2 = if var_total > 1e-12 { var_between_corrected_clamped / var_total } else { f64::NAN };
    // Unkorrigierter Wert (Bug des ersten Laufs) bleibt zum Vergleich im
    // JSON -- NICHT als max_achievable_r2 verwenden, siehe Kommentar oben.
    let var_total_naive = var_between_raw + var_within_mean;
    let max_r2_naive_biased =
        if var_total_naive > 1e-12 { var_between_raw / var_total_naive } else { f64::NAN };

    Ok(json!({
        "target_round": target_round,
        "n_states": n,
        "k_rollouts": k_rollouts,
        "var_between_states_raw_biased": var_between_raw,
        "var_between_states_corrected": var_between_corrected,
        "var_within_state_mean": var_within_mean,
        "max_achievable_r2_naive_biased": max_r2_naive_biased,
        "var_total": var_total,
        "max_achievable_r2": max_r2,
    })
    .to_string())
}
