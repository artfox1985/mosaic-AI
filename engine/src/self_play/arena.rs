//! Arena-Partien und -Einstiege (Heuristik, Netz, Netz gegen Netz, hybrid) (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Spielt EIN Arena-Spiel zwischen zwei Heuristik-MCTS-Konfigurationen.
/// Brett 0 sucht mit `sims[0]` Basis-Simulationen, Brett 1 mit `sims[1]`.
/// Jeder Agent spielt seinen BESTEN Zug (argmax-Visits, keine Temperatur, keine
/// Datenaufzeichnung). Liefert `{scores, winner, steps, total_floor,
/// floor_per_round, long_rows_started, long_rows_completed,
/// long_rows_cleared_unplaceable}`.
#[allow(clippy::too_many_arguments)]
fn play_arena_game<R: Rng + ?Sized>(
    sims: [u32; 2],
    c: f64,
    scoring_ids: Vec<usize>,
    names: [String; 2],
    first_player: usize,
    rng: &mut R,
    // PREREG_search_rng_split.md: siehe `play_one_game`s gleichnamiger
    // Parameter -- der Seed, mit dem der Aufrufer `rng` erzeugt hat.
    game_seed: u64,
    // Partie-Log mitgeben (Default aus). Noetig, weil die SPALTEN-Vollendung
    // -- das eigentliche Ziel -- nur aus dem Log rekonstruierbar ist
    // (`tools/probes/column_build_structural_probe.py::rekonstruiere_partie`).
    // Die Musterreihen-Vollendungsquote aus den Zaehlern ist eine ANDERE
    // Groesse: eine volle Musterreihe legt EINEN Stein, eine volle Spalte
    // braucht SECHS.
    log_games: bool,
) -> Value {
    let mut game = Game::start(names, first_player, scoring_ids, rng);
    let mut steps = 0u32;
    let mut guard = 0u32;
    let t_start = std::time::Instant::now();
    // Seit 2026-10-01: Schrittlimit als Abbruch, Wanduhr nur als Haenger-
    // Alarm, Ergebnis mit `completed` (siehe `MAX_GAME_STEPS`-Abschnitt).
    let hang_alarm_secs = heuristic_arena_hang_alarm_secs(sims[0].max(sims[1]));
    let mut abort: Option<GameAbort> = None;
    loop {
        guard += 1;
        if let Some(a) = game_loop_abort(guard, MAX_GAME_STEPS, t_start, hang_alarm_secs) {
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
                    // Startsetzung mit eigenem, aus `game_seed` abgeleitetem
                    // Strom (Muster `PREREG_search_rng_split.md`, zwei Zeilen
                    // weiter unten fuer die Drafting-Suche schon so gebaut):
                    // der Diagnoseknopf MOSAIC_START_TILE_RANDOM_P0/P1 zieht
                    // daraus, statt den Partie-`rng` zu verschieben. Damit
                    // bleibt die Partie reproduzierbar UND der Zufallsstrom
                    // der Nachziehplatten unberuehrt -- sonst waere die
                    // gepaarte Sonde (Handregel gegen Zufall, gleicher Seed)
                    // an der Wurzel nicht mehr gepaart. Warum der Stromindex
                    // kollisionsfrei ist, steht bei der Konstante selbst
                    // (`shaping.rs::START_TILE_STREAM`).
                    // Bei ungesetztem Knopf wird aus `start_rng` NICHTS
                    // gezogen und der Partie-`rng` nicht angefasst: der Pfad
                    // ist bitidentisch zum Bestand.
                    let mut start_rng = StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(
                        game_seed,
                        crate::net_mcts::START_TILE_STREAM + pi as u64,
                    ));
                    match choose_start_placement_rng(&game.state, pi, Some(&mut start_rng)) {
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
                    } else {
                        let s = dynamic_sims(sims[pi], actions.len());
                        // PREREG_search_rng_split.md: eigener, aus
                        // (game_seed, steps) abgeleiteter RNG statt des
                        // Partie-`rng` -- siehe `play_one_game`-Kommentar.
                        let mut search_rng = StdRng::seed_from_u64(
                            crate::net_mcts::derive_search_seed(game_seed, steps as u64),
                        );
                        // v2: Zielzellen-Vorzug VOR der Suche. Dieselbe Bauform
                        // wie `provocation`s "Vorzugszug: Praeferenz statt
                        // Verbot" -- greift nur, wenn der Vorzug einen LEGALEN
                        // Zug liefert, sonst entscheidet die Suche frei. Kein
                        // Beschneiden der Aktionsmenge: das war gemessen
                        // spielzerstoerend (PREREG_provocation.md par.7/par.9,
                        // Endstand 6-15 statt 47,80).
                        crate::mcts::search_drafting_action(&game.state, s, c, &mut search_rng)
                            .unwrap_or_else(|| actions[0].clone())
                    };
                    // Siehe `drafting_step`-Kommentar: `chosen` stammt aus
                    // `drafting_actions`, ein `Err` waere ein Engine-Bug.
                    game.apply_drafting(&chosen)
                        .unwrap_or_else(|e| panic!("apply_drafting fehlgeschlagen: {e}"));
                    steps += 1;
                } else {
                    break;
                }
            }
            // Heuristik-vs-Heuristik-Arena, kein Netz -- `None` bleibt byte-identisch.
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
    if log_games {
        if let Some(obj) = out.as_object_mut() {
            obj.insert("log".to_string(), json!(game.state.log));
            obj.insert("names".to_string(), json!([
                game.state.players[0].name.clone(),
                game.state.players[1].name.clone(),
            ]));
            obj.insert("game_seed".to_string(), json!(game_seed));
        }
    }
    out
}

/// EINE Konvention fuer die Threadzahl aller Arena-Einstiege.
///
/// **Anlass** (STATUS "v22-Vorbereitung" Punkt 3): bis 2026-08-25 hiess
/// `threads = 0` in `run_heuristic_v1_vs_v2_arena` ALLE KERNE und in
/// `run_net_vs_heuristic_v2_arena` SEQUENZIELL (`num_threads <= 1`).
/// Dieselbe Sonde mit derselben Zahl lief also einmal 12-fach und einmal
/// einfach -- am Lehrer-Test gemessen 19,8 CPU-Minuten in 20,4
/// Wanduhr-Minuten bei 12 Kernen, Faktor 1,0 statt Beschleunigung.
///
/// Konvention ab jetzt, ueberall gleich:
/// * `0` -> globaler rayon-Pool (alle Kerne)
/// * `1` -> sequenziell, kein Pool
/// * `n` -> dedizierter Pool mit n Threads
///
/// Die Self-Play-Einstiege (`num_threads == 0` -> globaler Pool) folgen ihr
/// schon; dort baut `1` einen Pool mit einem Thread statt sequenziell zu
/// laufen -- verhaltensgleich, deshalb bewusst nicht angefasst.
///
/// **Ergebnisneutral, gemessen statt angenommen**: jede Partie haengt an
/// ihrem eigenen abgeleiteten Suchstrom (`PREREG_search_rng_split.md`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ThreadPlan {
    Global,
    Sequenziell,
    Pool(usize),
}

pub(crate) fn thread_plan(num_threads: usize) -> ThreadPlan {
    match num_threads {
        0 => ThreadPlan::Global,
        1 => ThreadPlan::Sequenziell,
        n => ThreadPlan::Pool(n),
    }
}

/// Spielt `n_games` Arena-Partien (rayon-parallel) zwischen zwei MCTS-Konfigs.
/// Brett 0 = Agent A (`sims_a`), Brett 1 = Agent B (`sims_b`). Spiel `i` hat den
/// Startspieler alternierend (`i % 2`), um den Startspieler-Vorteil auszugleichen.
/// Gibt ein geordnetes JSON-Array der Spielergebnisse zurück (Elo rechnet Python).
///
/// `log_games` (Default `false`, 2026-09-12): reicht den gleichnamigen
/// Parameter von [`play_arena_game`] durch -- `log`/`names`/`game_seed` je
/// Partie. Volle Spalten und volle Reihen sind NUR aus dem Log
/// rekonstruierbar (`tools/probes/column_build_structural_probe.py`), und die
/// Startslot-Sonde (`PREREG_start_dome_choice.md` par.4) braucht beide. Reine
/// Zusatzausgabe: bei `false` ist das Ergebnis byte-identisch zum Bestand.
pub fn run_arena_match(
    sims_a: u32,
    sims_b: u32,
    n_games: usize,
    seed: u64,
    num_threads: usize,
    c: f64,
    log_games: bool,
) -> String {
    let play = |i: usize| -> Value {
        let game_seed = seed.wrapping_add((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut rng = StdRng::seed_from_u64(game_seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let first = i % 2;
        let names = ["A".to_string(), "B".to_string()];
        play_arena_game(
            [sims_a, sims_b], c, ids, names, first, &mut rng, game_seed, log_games,
        )
    };

    let all: Vec<Value> = if num_threads == 0 {
        (0..n_games).into_par_iter().map(play).collect()
    } else {
        match rayon::ThreadPoolBuilder::new().num_threads(num_threads).build() {
            Ok(pool) => pool.install(|| (0..n_games).into_par_iter().map(play).collect()),
            Err(_) => (0..n_games).map(play).collect(),
        }
    };
    serde_json::to_string(&Value::Array(all)).unwrap_or_else(|_| "[]".to_string())
}

// ── Netz vs. Heuristik (Arena-Messung) ───────────────────────────────────────

/// Eine Partie Netz gegen Heuristik.
#[allow(clippy::too_many_arguments)]
fn play_net_game<R: Rng + ?Sized>(
    net: &Net,
    net_board: usize,
    net_sims: u32,
    heur_sims: u32,
    c: f64,
    c_puct: f64,
    scoring_ids: Vec<usize>,
    names: [String; 2],
    first_player: usize,
    rng: &mut R,
    game_seed: u64,
    log_games: bool,
    search_config: crate::net_mcts::SearchConfig,
) -> Value {
    // Duenner Wrapper um `unified_game_loop` (PREREG_unified_game_loop.md):
    // Netz-Seite = `NetArenaAgent` MIT Vorzug (EINSEITIG -- die Heuristik-
    // Gegenseite ist ein eigener Agent ohne Bauer-Kette, Prereg §3.4:
    // Seitigkeit ist explizite Konfiguration, kein Pfad-Zufall). Tiling-Netz
    // NUR auf der Netz-Seite (Task #20: der "Netz-Spieler" muss IDENTISCH
    // definiert sein wie in Self-Play (`play_net_self_play_game`) und der
    // reinen Netz-Arena (`play_net_vs_net_game`) -- sonst misst dieser
    // Elo-Verankerungs-/Gating-Pfad einen ANDEREN Spieler als den, der
    // tatsaechlich gated/trainiert wird; die Heuristik-Seite bleibt bewusst
    // ohne Netz). Spaltenbau-Trace nur Netz-Seite (Nutzer 2026-08-13).
    let net_agent =
        NetArenaAgent { net, base_sims: net_sims, c_puct, preference: true, search_config, retained_tree: Default::default() };
    let heur_agent = HeuristicArenaAgent { base_sims: heur_sims, c, variant: crate::mcts::HeuristicVariant::Hv1 };
    let net_player = PlayerLoopConfig {
        agent: &net_agent,
        tiling_net: Some(net),
        envelope_tiling_w: search_config.envelope_tiling_w,
        envelope_profile: search_config.envelope_profile,
        envelope_tiling_value_w: search_config.envelope_tiling_value_w,
        apply_via_chosen_action: true,
        column_build_trace: true,
        return_order_mode: search_config.return_order_mode,
        // par.9c: nur die NETZ-Seite kann ihre Startsetzung suchen, und auch
        // sie nur bei `start_by_search == 1` (sonst `None` = Handregel).
        start_search: StartSearchParams::for_net(
            Some(net), net_sims, &search_config, false, game_seed),
        heuristic_variant: crate::mcts::HeuristicVariant::Hv1,
        // par.16.10: aus der Spec der NETZ-Seite.
        net_tiling_tiebreak: search_config.net_tiling_tiebreak,
        tiling_value_select: search_config.tiling_value_select,
        tiling_policy: search_config.tiling_policy,
        tiling_search_sims: search_config.tiling_search_sims,
        round5_tiling_enumeration: search_config.round5_tiling_enumeration,
    };
    let heur_player = PlayerLoopConfig {
        agent: &heur_agent,
        tiling_net: None,
        envelope_tiling_w: 0.0,
        envelope_profile: crate::envelope::ENVELOPE_PROFILE_DEFAULT,
        envelope_tiling_value_w: 0.0,
        apply_via_chosen_action: false,
        column_build_trace: false,
        // par.4: die Heuristik-Seite dieser Arena bleibt bei Modus 0 (hv1
        // liest den Knopf nicht).
        return_order_mode: 0,
        // par.9c: die Heuristik-Seite behaelt die Handregel IMMER -- diese
        // Arena ist der Elo-Verankerungspfad, ihr Anker darf sich nicht
        // bewegen.
        start_search: None,
        heuristic_variant: crate::mcts::HeuristicVariant::Hv1,
        // par.16.10: die Heuristik-Seite bleibt auf dem Default; sie hat kein
        // Tiling-Netz, der Zweig ist bei ihr strukturell aus (par.16.11).
        net_tiling_tiebreak: crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT,
        tiling_value_select: false,
        tiling_policy: false,
        tiling_search_sims: 0,
        round5_tiling_enumeration: false,
    };
    // `net_board` waehlt das Brett der Netz-Seite (alle Aufrufer nutzen 0).
    let players = if net_board == 0 { [net_player, heur_player] } else { [heur_player, net_player] };
    let cfg = GameLoopConfig {
        // Arena: grosszuegiger Haenger-Alarm statt Abbruch-Wanduhr (siehe
        // `MAX_GAME_STEPS`-Abschnitt); eigene Runde-5-Sims zaehlen mit.
        hang_alarm_secs: net_arena_hang_alarm_secs(
            net_sims.max(heur_sims).max(crate::net_mcts::max_spec_override_sims(&search_config)),
        ),
        max_steps: MAX_GAME_STEPS,
        seed_from_steps: true,
        game_seed,
        move_heartbeat: None,
        labels: None,
        mode: LoopMode::Summary { log_games },
        players,
        preference_hits: None,
        start_state: None,
        // Weg C (par.9c): Arena-Pfad -- die Abweichung ist eine Regel der
        // ERZEUGUNG, nie des Messens.
        deviate_net: None,
        // Weg B (par.9f): dito -- kein Ausflug im Arena-Pfad.
        excursion_branch: None,
        is_excursion: false,
        excursion_deviated: None,
        // Klasse W: nur im Netz-Self-Play.
        dome_dice: None,
        tiebreak_side: None,
        teacher: None,
    };
    let mut result = match unified_game_loop(scoring_ids, names, first_player, rng, cfg) {
        LoopOutput::Summary(v) => v,
        LoopOutput::Records(_) => unreachable!("Summary-Modus konfiguriert"),
    };
    // Zusatzfeld dieses Pfads; serde_jsons Map ist ein BTreeMap (sortierte
    // Schluessel), nachtraegliches Einfuegen ist byte-identisch zum Bestand.
    if let Value::Object(map) = &mut result {
        map.insert("net_board".into(), json!(net_board));
    }
    result
}

/// `n_games` Spiele Netz vs. Heuristik (Netz auf Brett 0, Startspieler alternierend).
/// Lädt das ONNX-Netz einmal. Gibt JSON-Array `[{scores:[netz,heur], winner, …}]`.
///
/// `seeds` (Plattenkopf-Versuch, `PREREG_plate_head.md`, 2026-08-11): optionale
/// EXPLIZITE Pro-Partie-Seed-Liste. Gesetzt -> Partie `i` bekommt `seeds[i]`
/// STATT der abgeleiteten Formel `seed.wrapping_add(i * 0x9E37...)`, und
/// `n_games` folgt der Listenlänge (EINE Quelle der Wahrheit statt zwei
/// Zahlen -- `n_games` und `seeds.len()` --, die auseinanderlaufen könnten;
/// der `n_games`-Parameter wird dann ignoriert). `None` (Default) -> exakt
/// das bisherige Verhalten, byte-identisch (siehe
/// `run_net_vs_net_arena_seeds_deterministically_like_run_net_arena_match`).
/// Der Zweck: die aktiven `scoring_tile_ids` einer Partie sind vollständig
/// durch `game_seed` bestimmt (`sample_valid_scoring_ids` wird als erstes aus
/// genau diesem Seed gezogen) -- mit einer expliziten Liste lassen sich also
/// vorausgewählte Seeds spielen, deren Platten-Kombination man schon kennt.
#[allow(clippy::too_many_arguments)]
pub fn run_net_arena_match(
    model_path: &str,
    net_sims: u32,
    heur_sims: u32,
    n_games: usize,
    seed: u64,
    num_threads: usize,
    c: f64,
    c_puct: f64,
    log_games: bool,
    seeds: Option<Vec<u64>>,
    // PREREG_agent_encapsulation.md par.3/par.4 (Welle 1, Pilot): pro-Seite
    // Suchkonfiguration der Netz-Seite -- Aufloesung Spec-Datei/`None` ->
    // `SearchConfig` passiert in `lib.rs` (Python-Grenze), hier liegt nur
    // noch der fertige Wert.
    search_config: crate::net_mcts::SearchConfig,
) -> Result<String, String> {
    let net = Net::load_auto(model_path).map_err(|e| e.to_string())?;
    let net = std::sync::Arc::new(net);
    // Weg V (Verschraenkung, `net_batcher.rs`): siehe Kommentar in
    // `run_net_self_play` -- No-Op, wenn `MOSAIC_INTERLEAVE_ENABLED` nicht
    // gesetzt ist.
    crate::net_batcher::ensure_batcher_for(&net);
    let n_games = seeds.as_ref().map(|s| s.len()).unwrap_or(n_games);

    let play = |i: usize| -> Value {
        let game_seed = match &seeds {
            Some(s) => s[i],
            None => seed.wrapping_add((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)),
        };
        // Task 7c (Spaltenbau-Kosten-Streuung): dieser Closure laeuft direkt
        // im Rayon-Worker-Thread (kein separat gespawnter Thread wie bei
        // `run_net_self_play`s Watchdog), ein Setzen hier landet also auf dem
        // richtigen Thread. Reset danach, damit ein rayon-recycelter Thread
        // nicht den Seed der VORHERIGEN Partie fuer die naechste `column_build`-
        // Anfrage ausserhalb dieser Funktion mitschleppt.
        crate::plate_builder::set_game_seed(Some(game_seed));
        let mut rng = StdRng::seed_from_u64(game_seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let first = i % 2;
        let names = ["Netz".to_string(), "Heuristik".to_string()];
        let result = play_net_game(
            &net, 0, net_sims, heur_sims, c, c_puct, ids, names, first, &mut rng, game_seed, log_games,
            search_config,
        );
        crate::plate_builder::set_game_seed(None);
        result
    };

    let all: Vec<Value> = match thread_plan(num_threads) {
        ThreadPlan::Sequenziell => (0..n_games).map(play).collect(),
        ThreadPlan::Global => (0..n_games).into_par_iter().map(play).collect(),
        ThreadPlan::Pool(n) => match rayon::ThreadPoolBuilder::new().num_threads(n).build() {
            Ok(pool) => pool.install(|| (0..n_games).into_par_iter().map(play).collect()),
            Err(_) => (0..n_games).map(play).collect(),
        },
    };
    // Review #15: Gegenstueck zu `ensure_batcher_for` oben -- sonst haelt ein
    // Prozess, der diesen Einstieg wiederholt ruft, je Aufruf ein Modell fest.
    // No-Op bei Knopf aus.
    crate::net_batcher::release_batcher_for(&net);
    Ok(serde_json::to_string(&Value::Array(all)).unwrap_or_else(|_| "[]".to_string()))
}

// ── Netz vs. Netz (Generationen-Vergleich) ───────────────────────────────────

/// Spielt EIN Spiel Netz A (Brett 0) vs. Netz B (Brett 1). Beide ziehen per
/// Netz-PUCT mit eigenem Netz/Sims; Tiling/Start für beide per Solver.
#[allow(clippy::too_many_arguments)]
pub(super) fn play_net_vs_net_game<R: Rng + ?Sized>(
    net_a: &Net,
    net_b: &Net,
    sims_a: u32,
    sims_b: u32,
    c_puct_a: f64,
    c_puct_b: f64,
    scoring_ids: Vec<usize>,
    names: [String; 2],
    first_player: usize,
    rng: &mut R,
    // Siehe Kommentar an `play_net_game`s gleichnamigen Parametern.
    game_seed: u64,
    log_games: bool,
    // PREREG_agent_encapsulation.md par.3/par.4 (Welle 1, Pilot): EIGENE
    // Suchkonfiguration je Seite -- genau der Messnutzen, den der bisherige
    // prozessweite OnceLock nicht liefern konnte (Anlass 2, par.1): Champion
    // (eingefroren) gegen Champion+alpha im SELBEN Prozess.
    search_config_a: crate::net_mcts::SearchConfig,
    search_config_b: crate::net_mcts::SearchConfig,
    // K8b (`PREREG_entity_value_metric_validation.md` par.6): `Some` = die Partie
    // setzt auf diesem Zustand auf (Ausspiel ab gespeicherter Stellung), `None` =
    // Bestand (frische Partie), bitgleich.
    start_state: Option<GameState>,
) -> Value {
    // Duenner Wrapper um `unified_game_loop` (PREREG_unified_game_loop.md):
    // BEIDE Seiten `NetArenaAgent` MIT Vorzug (BEIDSEITIG -- Prereg §3.4,
    // explizite Seitigkeits-Konfiguration statt Pfad-Zufall), Tiling-Netz je
    // Brett (Task #20: Board 0 = `net_a`, Board 1 = `net_b`, dieselbe
    // Zuordnung wie beim Drafting), sequenzielle Stapel-Zieh-Aufloesung
    // (`apply_chosen_action`) beidseitig, kein Spaltenbau-Trace (Bestand).
    let agent_a =
        NetArenaAgent { net: net_a, base_sims: sims_a, c_puct: c_puct_a, preference: true, search_config: search_config_a, retained_tree: Default::default() };
    let agent_b =
        NetArenaAgent { net: net_b, base_sims: sims_b, c_puct: c_puct_b, preference: true, search_config: search_config_b, retained_tree: Default::default() };
    let cfg = GameLoopConfig {
        // Arena: grosszuegiger Haenger-Alarm statt Abbruch-Wanduhr (siehe
        // `MAX_GAME_STEPS`-Abschnitt); eigene Runde-5-Sims zaehlen mit.
        hang_alarm_secs: net_arena_hang_alarm_secs(
            sims_a
                .max(sims_b)
                .max(crate::net_mcts::max_spec_override_sims(&search_config_a))
                .max(crate::net_mcts::max_spec_override_sims(&search_config_b)),
        ),
        max_steps: MAX_GAME_STEPS,
        seed_from_steps: true,
        game_seed,
        move_heartbeat: None,
        labels: None,
        mode: LoopMode::Summary { log_games },
        players: [
            PlayerLoopConfig {
                agent: &agent_a,
                tiling_net: Some(net_a),
                envelope_tiling_w: search_config_a.envelope_tiling_w,
                envelope_profile: search_config_a.envelope_profile,
                envelope_tiling_value_w: search_config_a.envelope_tiling_value_w,
                apply_via_chosen_action: true,
                column_build_trace: false,
                return_order_mode: search_config_a.return_order_mode,
                // par.9c: je Seite aus IHRER Spec -- genau der Messnutzen
                // (Champion mit Such-Start gegen Champion mit Handregel im
                // selben Prozess).
                start_search: StartSearchParams::for_net(
                    Some(net_a), sims_a, &search_config_a, false, game_seed),
                heuristic_variant: crate::mcts::HeuristicVariant::Hv1,
                // par.16.10: je Seite aus IHRER Spec -- genau der Messnutzen
                // (Champion mit gegen Champion ohne Stichentscheid im selben
                // Prozess, A/B `tools/night_tiling_tiebreak_ab.sh`).
                net_tiling_tiebreak: search_config_a.net_tiling_tiebreak,
                tiling_value_select: search_config_a.tiling_value_select,
                tiling_policy: search_config_a.tiling_policy,
                tiling_search_sims: search_config_a.tiling_search_sims,
                round5_tiling_enumeration: search_config_a.round5_tiling_enumeration,
            },
            PlayerLoopConfig {
                agent: &agent_b,
                tiling_net: Some(net_b),
                envelope_tiling_w: search_config_b.envelope_tiling_w,
                envelope_profile: search_config_b.envelope_profile,
                envelope_tiling_value_w: search_config_b.envelope_tiling_value_w,
                apply_via_chosen_action: true,
                column_build_trace: false,
                return_order_mode: search_config_b.return_order_mode,
                start_search: StartSearchParams::for_net(
                    Some(net_b), sims_b, &search_config_b, false, game_seed),
                heuristic_variant: crate::mcts::HeuristicVariant::Hv1,
                net_tiling_tiebreak: search_config_b.net_tiling_tiebreak,
                tiling_value_select: search_config_b.tiling_value_select,
                tiling_policy: search_config_b.tiling_policy,
                tiling_search_sims: search_config_b.tiling_search_sims,
                round5_tiling_enumeration: search_config_b.round5_tiling_enumeration,
            },
        ],
        preference_hits: None,
        start_state,
        // Weg C (par.9c): Arena-Pfad -- die Abweichung ist eine Regel der
        // ERZEUGUNG, nie des Messens.
        deviate_net: None,
        // Weg B (par.9f): dito -- kein Ausflug im Arena-Pfad.
        excursion_branch: None,
        is_excursion: false,
        excursion_deviated: None,
        // Klasse W: nur im Netz-Self-Play.
        dome_dice: None,
        tiebreak_side: None,
        teacher: None,
    };
    match unified_game_loop(scoring_ids, names, first_player, rng, cfg) {
        LoopOutput::Summary(v) => v,
        LoopOutput::Records(_) => unreachable!("Summary-Modus konfiguriert"),
    }
}

/// `n_games` Spiele Netz A (Brett 0) vs. Netz B (Brett 1), Startspieler
/// alternierend. Lädt beide ONNX-Netze einmal. Gibt JSON-Array
/// `[{scores:[A,B], winner, …}]`.
///
/// `seeds`: siehe `run_net_arena_match`-Dokumentation -- identisches Muster
/// (explizite Pro-Partie-Liste ersetzt die abgeleitete Formel, `n_games`
/// folgt der Listenlänge, `None` = Bestandsverhalten byte-identisch).
#[allow(clippy::too_many_arguments)]
pub fn run_net_vs_net_arena(
    model_a: &str,
    model_b: &str,
    sims_a: u32,
    sims_b: u32,
    n_games: usize,
    seed: u64,
    num_threads: usize,
    c_puct_a: f64,
    c_puct_b: f64,
    log_games: bool,
    seeds: Option<Vec<u64>>,
    // PREREG_agent_encapsulation.md par.3/par.4 (Welle 1, Pilot): siehe
    // `play_net_vs_net_game`s gleichnamige Parameter. Aufloesung Spec-Datei/
    // `None` -> `SearchConfig` passiert in `lib.rs` (Python-Grenze).
    search_config_a: crate::net_mcts::SearchConfig,
    search_config_b: crate::net_mcts::SearchConfig,
) -> Result<String, String> {
    let net_a = std::sync::Arc::new(Net::load_auto(model_a).map_err(|e| e.to_string())?);
    let net_b = std::sync::Arc::new(Net::load_auto(model_b).map_err(|e| e.to_string())?);
    let n_games = seeds.as_ref().map(|s| s.len()).unwrap_or(n_games);

    let play = |i: usize| -> Value {
        let game_seed = match &seeds {
            Some(s) => s[i],
            None => seed.wrapping_add((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)),
        };
        // Siehe Kommentar in `run_net_arena_match`s `play`-Closure.
        crate::plate_builder::set_game_seed(Some(game_seed));
        let mut rng = StdRng::seed_from_u64(game_seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let first = i % 2;
        let names = ["NetzA".to_string(), "NetzB".to_string()];
        let result = play_net_vs_net_game(
            &net_a, &net_b, sims_a, sims_b, c_puct_a, c_puct_b, ids, names, first, &mut rng, game_seed,
            log_games, search_config_a, search_config_b, None,
        );
        crate::plate_builder::set_game_seed(None);
        result
    };

    let all: Vec<Value> = match thread_plan(num_threads) {
        ThreadPlan::Sequenziell => (0..n_games).map(play).collect(),
        ThreadPlan::Global => (0..n_games).into_par_iter().map(play).collect(),
        ThreadPlan::Pool(n) => match rayon::ThreadPoolBuilder::new().num_threads(n).build() {
            Ok(pool) => pool.install(|| (0..n_games).into_par_iter().map(play).collect()),
            Err(_) => (0..n_games).map(play).collect(),
        },
    };
    Ok(serde_json::to_string(&Value::Array(all)).unwrap_or_else(|_| "[]".to_string()))
}

/// K8b: stellt `dome_tiles_placed_this_round` nach einer Rekonstruktion aus dem einfachen
/// Record wieder her. `serialize.rs::json_to_state` setzt die Zahl aus dem Bool `can_place_dome`
/// auf 0 oder 2 (dort als "fuer die Wurzel unschaedlich" dokumentiert); im echten Spiel steigt sie
/// aber immer zusammen mit `player_tokens_used` (`game.rs::execute_dome_move` und die
/// Stapel-Platzierung rufen `register_dome_placement` und `use_player_token` paarweise, beide
/// werden in `board.rs::reset_dome_placements` gemeinsam auf 0 gesetzt). Spielt man DIESELBE Runde weiter,
/// bietet `generate_dome_moves` (prueft nur die Plattenzahl) sonst einen Kuppelzug an, den
/// `check_dome_commit` an den Plaettchen scheitern laesst (Rauchtest 2026-12-13: Panik in der
/// Schleife). Das Maximum ist auf einem echten Zustand die Identitaet.
pub(crate) fn restore_round_dome_count(state: &mut GameState) {
    for p in state.players.iter_mut() {
        p.dome_tiles_placed_this_round = p.dome_tiles_placed_this_round.max(p.player_tokens_used);
    }
}

/// K8b (`PREREG_entity_value_metric_validation.md` par.6, "Ausgang an den Abweichungen"):
/// spielt eine gespeicherte Drafting-Stellung mit GESETZTEM ersten Zug zu Ende,
/// einmal je Eintrag in `seeds`.
///
/// Aufbau je Seed: (1) Zustand aus `state_json` (mit `*_exact`-Feldern exakt,
/// sonst `json_to_state` mit dem Seed-RNG neu gemischt, wie
/// `net_search_state_json`); (2) `first_action` (Aktions-Dict im Schema von
/// `serialize::action_to_dict`, also das, was `FrozenWorkerEngine.choose`
/// liefert) wird in der Zugliste der Stellung gesucht und ueber
/// `apply_chosen_action_with` angewandt; (3) ab dort spielt der FESTE DRITTE
/// SPIELER (`model_path` plus `search_config`, `sims`, `c_puct`) BEIDE Seiten
/// ueber dieselbe Arena-Schleife wie `run_net_vs_net_arena`
/// ([`play_net_vs_net_game`] mit `start_state`).
///
/// Gemeinsame Zufallszahlen: die Partie haengt nur an `seeds[i]` (Seed-RNG der
/// Rekonstruktion, `plate_builder`-Spielseed, Such-RNG je Entscheid aus
/// Partie-Seed und Schrittzaehler). Zwei Aufrufe mit demselben `seeds`, aber
/// verschiedenem `first_action`, sind damit gepaart: sie trennen sich erst dort,
/// wo der erste Zug die Partie verschieden macht.
///
/// Rueckgabe (JSON-Objekt): `{"mover", "first_action_index", "playouts": [..]}` (`first_action_index` = Platz des Zugs in `drafting_actions`);
/// `mover` ist der Spieler, der den ersten Zug macht (Perspektive der Margin),
/// `playouts[i]` das Summary der Schleife (`scores`, `scores_unclamped`,
/// `winner`, `completed`, `steps`, Reihen-/Spaltenauslastung, Strafleiste).
/// Ist der erste Zug in der Stellung nicht legal oder die Stellung keine
/// Drafting-Entscheidung, ist das ein `Err` (kein stilles Ueberspringen).
/// `log_games` haengt je Partie `log`/`names`/`game_seed` an (Fortsetzung ab der
/// Stellung; die Endwertungszeilen tragen die Punkte je Kriterium).
///
/// Annahme (nicht gemessen): die Zugliste wird auf dem Zustand OHNE die
/// Zusatzknoten (`extended_action_nodes`, `stack_stop_node`) gebildet, wie sie
/// `referee::choose_drafting_action_json` bildet; ein dort gewaehlter Zug ist
/// damit auffindbar. Ab dem zweiten Zug setzt die Schleife die Knoten je nach Netz.
#[allow(clippy::too_many_arguments)]
pub fn run_net_playouts_from_state(
    state_json: &str,
    first_action: &Value,
    model_path: &str,
    sims: u32,
    c_puct: f64,
    seeds: &[u64],
    num_threads: usize,
    log_games: bool,
    search_config: crate::net_mcts::SearchConfig,
) -> Result<String, String> {
    let parsed: Value = serde_json::from_str(state_json).map_err(|e| format!("state_json: JSON-Parse-Fehler: {e}"))?;
    let exact = parsed.get("dome_pool_order_exact").is_some();
    let net = std::sync::Arc::new(Net::load_auto(model_path).map_err(|e| e.to_string())?);
    crate::net_batcher::ensure_batcher_for(&net);

    // Zustand je Seed bauen und den ersten Zug anwenden. Fehler (Zug nicht legal,
    // keine Drafting-Stellung) werden als `Err` aus dem ERSTEN Seed gemeldet.
    let build = |seed: u64| -> Result<(GameState, usize, usize), String> {
        let mut rng = StdRng::seed_from_u64(seed);
        let state = if exact {
            crate::serialize::json_to_state_exact(&parsed)?
        } else {
            crate::serialize::json_to_state(&parsed, &mut rng)?
        };
        if state.phase != Phase::Drafting || state.players.iter().any(|p| p.start_tile_pending) {
            return Err("run_net_playouts_from_state: state ist keine Drafting-Entscheidung".to_string());
        }
        let mover = state.current_player;
        let actions = drafting_actions(&state);
        let first_index = actions
            .iter()
            .position(|a| crate::serialize::action_to_dict(a) == *first_action)
            .ok_or_else(|| {
                format!("run_net_playouts_from_state: erster Zug nicht in der Zugliste ({} Zuege): {first_action}", actions.len())
            })?;
        let chosen = actions[first_index].clone();
        let mut state = state;
        restore_round_dome_count(&mut state);
        // Eindeutige Brett-Namen: die Namen kommen sonst aus dem Record und koennen
        // gleich sein; `plate_points_from_arena.evaluate` ordnet die Endwertungs-
        // Bloecke ueber den Namen zu. Der Name geht nur ins Log, nicht in Netz/Suche.
        state.players[0].name = "Brett0".to_string();
        state.players[1].name = "Brett1".to_string();
        let mut game = Game { state };
        apply_chosen_action_with(&mut game, chosen, Some(&net), search_config.return_order_mode, None)?;
        Ok((game.state, mover, first_index))
    };
    let (_, mover, first_index) = match seeds.first() {
        Some(&s0) => build(s0)?,
        None => return Err("run_net_playouts_from_state: seeds ist leer".to_string()),
    };

    let play = |i: usize| -> Value {
        let game_seed = seeds[i];
        let (state, _, _) = match build(game_seed) {
            Ok(x) => x,
            Err(e) => return json!({ "error": e }),
        };
        crate::plate_builder::set_game_seed(Some(game_seed));
        let mut rng = StdRng::seed_from_u64(game_seed);
        let first = state.current_player;
        // Wird bei `start_state` ignoriert (Namen stecken im Zustand, s. `build`).
        let names = ["Brett0".to_string(), "Brett1".to_string()];
        let result = play_net_vs_net_game(
            &net, &net, sims, sims, c_puct, c_puct, state.scoring_tile_ids.clone(), names, first, &mut rng,
            game_seed, log_games, search_config, search_config, Some(state),
        );
        crate::plate_builder::set_game_seed(None);
        result
    };
    let all: Vec<Value> = match thread_plan(num_threads) {
        ThreadPlan::Sequenziell => (0..seeds.len()).map(play).collect(),
        ThreadPlan::Global => (0..seeds.len()).into_par_iter().map(play).collect(),
        ThreadPlan::Pool(n) => match rayon::ThreadPoolBuilder::new().num_threads(n).build() {
            Ok(pool) => pool.install(|| (0..seeds.len()).into_par_iter().map(play).collect()),
            Err(_) => (0..seeds.len()).map(play).collect(),
        },
    };
    crate::net_batcher::release_batcher_for(&net);
    Ok(serde_json::to_string(&json!({ "mover": mover, "first_action_index": first_index, "playouts": all }))
        .unwrap_or_else(|_| "{}".to_string()))
}

// ── Hybrid-Suche (Task #88, kausaler Kopf-Test) ─────────────────────────────
//
// Forschungsfrage: v12 spielt staerker als v10 -- traegt der Policy- oder der
// Value-Kopf die Staerke? Kausaler Test: EIN Brett sucht mit Priors/Moon-
// Order von `hybrid_policy` UND Blattwert (Value+Points) von `hybrid_value`
// (zwei UNTERSCHIEDLICHE Netze, siehe `net_mcts::make_node`-Kommentar fuer
// die Verdrahtung); das ANDERE Brett bleibt ein normales Einzel-Netz
// (`plain_net`, i.d.R. der feste Referenzgegner v10_best). `hybrid_board`
// (0 oder 1) waehlt, WELCHES Brett die Hybrid-Suche nutzt -- ermoeglicht
// echten Brett-Tausch bei gleichem Seed (Muster aus `tools/paired_gating.py`:
// zwei Aufrufe mit vertauschtem `hybrid_board`/vertauschten sims/c_puct
// heben einen etwaigen Brett-Bias pro Seed-Paar auf), OHNE eine zweite
// gespiegelte Funktion zu brauchen. Reines Diagnose-Werkzeug -- schlank
// gehalten, KEIN Self-Play-/Trainingspfad.

/// Wie `play_net_vs_net_game`, aber EIN Brett (`hybrid_board`, 0 oder 1)
/// zieht per Hybrid-Suche (`net_search_drafting_action_hybrid`): Priors/
/// Moon-Order von `hybrid_policy`, Blattwert von `hybrid_value`. Das andere
/// Brett bleibt eine normale Einzel-Netz-Suche (`plain_net`). `hybrid_policy`/
/// `hybrid_value` DÜRFEN dieselbe Referenz sein (Kontrollzelle, dann Paritaet
/// zu `play_net_vs_net_game`, siehe `net_mcts::make_node`-Kommentar zum
/// `same_net`-Kurzschluss).
#[allow(clippy::too_many_arguments)]
pub(super) fn play_net_vs_net_hybrid_game<R: Rng + ?Sized>(
    hybrid_policy: &Net,
    hybrid_value: &Net,
    plain_net: &Net,
    hybrid_board: usize,
    sims_hybrid: u32,
    sims_plain: u32,
    c_puct_hybrid: f64,
    c_puct_plain: f64,
    scoring_ids: Vec<usize>,
    names: [String; 2],
    first_player: usize,
    rng: &mut R,
    // Seed DIESER Partie -- nur fuer die Ableitung des Startsetzungs-
    // Suchstroms (`search_start_placement_isolated`). Der Aufrufer seedet
    // `rng` aus demselben Wert; er wird hier zusaetzlich gereicht, weil ein
    // `Rng`-Trait-Objekt seinen Seed nicht hergibt.
    game_seed: u64,
) -> Value {
    let mut game = Game::start(names, first_player, scoring_ids, rng);
    let mut steps = 0u32;
    let mut guard = 0u32;
    let t_start = std::time::Instant::now();
    // Seit 2026-10-01: Schrittlimit als Abbruch, Wanduhr nur als Haenger-
    // Alarm, Ergebnis mit `completed` (siehe `MAX_GAME_STEPS`-Abschnitt).
    let hang_alarm_secs = net_arena_hang_alarm_secs(sims_hybrid.max(sims_plain));
    let mut abort: Option<GameAbort> = None;
    loop {
        guard += 1;
        if let Some(a) = game_loop_abort(guard, MAX_GAME_STEPS, t_start, hang_alarm_secs) {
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
                    // `PREREG_start_dome_choice.md` par.9c: dieser Pfad zieht
                    // beide Netze aus der UMGEBUNG (Task #88, Diagnose, kein
                    // Arena-/Self-Play-Pfad, ausserhalb des Wave-1-Scopes von
                    // PREREG_agent_encapsulation.md) -- deshalb hier EIN
                    // gemeinsamer `from_env()`-Knopf statt zweier Specs.
                    // `SearchConfig::from_env()` liest `MOSAIC_START_BY_SEARCH`
                    // frisch; bei 0 (Default) laeuft die Handregel wie bisher,
                    // bitidentisch.
                    let hybrid_cfg = crate::net_mcts::SearchConfig::from_env();
                    let start_net = if pi == hybrid_board { hybrid_policy } else { plain_net };
                    let start_sims = if pi == hybrid_board { sims_hybrid } else { sims_plain };
                    // Eigener Suchstrom wie in Arena und Self-Play
                    // (`search_start_placement_isolated`): auch dieses
                    // Diagnose-Werkzeug vergleicht zwei Arme bei GLEICHEM Seed
                    // (`hybrid_board`-Tausch je Seed-Paar), und aus `rng`
                    // gezogen waere die Versorgung der beiden Arme ab der
                    // ersten Turm-Nachfuellung verschieden.
                    let placement = StartSearchParams::for_net(
                        Some(start_net), start_sims, &hybrid_cfg, false, game_seed,
                    )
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
                    steps += 1;
                } else if game.state.phase == Phase::Drafting {
                    let pi = game.state.current_player;
                    let actions = drafting_actions(&game.state);
                    let chosen = if actions.len() == 1 {
                        actions[0].clone()
                    } else if pi == hybrid_board {
                        // Diagnose-Werkzeug (Task #88, kein Arena-/Self-Play-Pfad,
                        // siehe Modulkommentar) -- AUSSERHALB des Wave-1-Scopes von
                        // PREREG_agent_encapsulation.md, liest daher wie bisher aus
                        // der Umgebung (jetzt ueber `SearchConfig::from_env()`).
                        //
                        // Code-Review 2026-10-02 Befund 22b: die Basis-Sims laufen
                        // jetzt wie an den beiden Agenten-Einstiegen ueber
                        // `r5_adjusted_base_sims`. Wirkung HEUTE keine: `r5_net_sims`
                        // hat bewusst keinen Env-Knopf, `from_env()` liefert immer
                        // `None` (net_mcts.rs Test
                        // `search_config_spec_r5_net_sims_is_optional_and_validated`),
                        // und diese Arena nimmt keine Spec entgegen -- das Feld ist hier
                        // also nicht SETZBAR, statt still ignoriert. Die Verdrahtung
                        // haelt die Stelle gleich, falls die Arena je Specs bekommt.
                        let cfg = crate::net_mcts::SearchConfig::from_env();
                        let base = crate::net_mcts::round_adjusted_base_sims(&game.state, sims_hybrid, &cfg);
                        let s = net_effective_sims(base, actions.len());
                        net_search_drafting_action_hybrid(
                            hybrid_policy, hybrid_value, &game.state, s, c_puct_hybrid, false, rng, &cfg,
                        )
                        .unwrap_or_else(|| actions[0].clone())
                    } else {
                        // Befund 22b wie oben: ohne Spec immer `sims_plain`.
                        let base = crate::net_mcts::round_adjusted_base_sims(
                            &game.state, sims_plain, &crate::net_mcts::SearchConfig::from_env(),
                        );
                        let s = net_effective_sims(base, actions.len());
                        crate::provocation::preference_move(&game.state)
                            .or_else(|| crate::plate_builder::drafting_preference(&game.state))
                            .or_else(|| crate::plate_builder::dome_preference(&game.state))
                            .or_else(|| {
                                net_search_drafting_action(
                                    plain_net, &game.state, s, c_puct_plain, false, rng,
                                    &crate::net_mcts::SearchConfig::from_env(),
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
            // Task #20 bewusst NICHT verdrahtet (Hybrid-Arena, nicht Teil des
            // benannten Aufgabenumfangs) -- siehe `play_net_game`-Kommentar oben.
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

/// `n_games` Spiele Hybrid-Netz (Priors/Moon von `hybrid_policy_path`, Value
/// von `hybrid_value_path`) vs. Einzel-Netz `plain_model_path`, Startspieler
/// alternierend. `hybrid_board` (0 oder 1) legt fest, auf welchem Brett die
/// Hybrid-Suche steht -- fuer echten Brett-Tausch bei identischem `seed`
/// zwei Aufrufe mit vertauschtem `hybrid_board` UND vertauschten sims/c_puct
/// (Muster wie `tools/paired_gating.py::play_pair_block`). Gibt JSON-Array
/// `[{scores:[Brett0,Brett1], winner, …}]` -- exakt dasselbe Format wie
/// `run_net_vs_net_arena`, damit bestehende Auswertungsskripte unveraendert
/// weiterverwendbar sind (Aufrufer muss `hybrid_board` selbst mitfuehren, um
/// `winner` richtig zu interpretieren). Laedt `hybrid_policy`/`hybrid_value`
/// NUR EINMAL gemeinsam, wenn beide Pfade IDENTISCH sind (String-Vergleich)
/// -- das ist die Kontrollzelle (A=B) und garantiert per Konstruktion
/// dieselbe `&Net`-Referenz auf beiden Seiten, also den `same_net`-
/// Kurzschluss in `net_mcts::make_node` (byte-identisch zur Nicht-Hybrid-
/// Suche, siehe dortiger Paritätstest).
#[allow(clippy::too_many_arguments)]
pub fn run_net_vs_net_arena_hybrid(
    hybrid_policy_path: &str,
    hybrid_value_path: &str,
    plain_model_path: &str,
    hybrid_board: usize,
    sims_hybrid: u32,
    sims_plain: u32,
    n_games: usize,
    seed: u64,
    num_threads: usize,
    c_puct_hybrid: f64,
    c_puct_plain: f64,
) -> Result<String, String> {
    let hybrid_policy = std::sync::Arc::new(
        Net::load_auto(hybrid_policy_path).map_err(|e| e.to_string())?,
    );
    let hybrid_value = if hybrid_value_path == hybrid_policy_path {
        hybrid_policy.clone()
    } else {
        std::sync::Arc::new(
            Net::load_auto(hybrid_value_path).map_err(|e| e.to_string())?,
        )
    };
    let plain_net = std::sync::Arc::new(
        Net::load_auto(plain_model_path).map_err(|e| e.to_string())?,
    );
    let hybrid_board = hybrid_board.min(1); // defensiv: nur 0/1 sinnvoll

    let play = |i: usize| -> Value {
        // Ausdrucksgleich zum Bestand, nur benannt: derselbe Wert seedet
        // `rng` und dient als `game_seed` der Startsetzungs-Suche.
        let game_seed = seed.wrapping_add((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut rng = StdRng::seed_from_u64(game_seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let first = i % 2;
        let names = ["NetzA".to_string(), "NetzB".to_string()];
        play_net_vs_net_hybrid_game(
            &hybrid_policy, &hybrid_value, &plain_net, hybrid_board, sims_hybrid, sims_plain,
            c_puct_hybrid, c_puct_plain, ids, names, first, &mut rng, game_seed,
        )
    };

    let all: Vec<Value> = match thread_plan(num_threads) {
        ThreadPlan::Sequenziell => (0..n_games).map(play).collect(),
        ThreadPlan::Global => (0..n_games).into_par_iter().map(play).collect(),
        ThreadPlan::Pool(n) => match rayon::ThreadPoolBuilder::new().num_threads(n).build() {
            Ok(pool) => pool.install(|| (0..n_games).into_par_iter().map(play).collect()),
            Err(_) => (0..n_games).map(play).collect(),
        },
    };
    Ok(serde_json::to_string(&Value::Array(all)).unwrap_or_else(|_| "[]".to_string()))
}

// ── Netzgeführtes Self-Play (AlphaZero-Loop, Stufe 1/2) ──────────────────────
