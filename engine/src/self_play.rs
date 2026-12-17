//! Self-Play-Datengenerierung in Rust — Port von `self_play.py` (MCTS-Modus).
//!
//! Spielt komplette Partien auf der Rust-Engine (Drafting per MCTS, Tiling per
//! exaktem DFS-Solver) und liefert je Zug einen Trainings-Record im **selben**
//! Format wie `self_play.py` (state = `serialize_state`-kompatibles JSON,
//! `policy`/`valid_actions` im **agent_env-Schema**, `moon_order_target`,
//! `scores`, `winner`, `player`, `game_id`). Ein schlankes Python-`self_play.py`
//! pickled die Records — `train.py` und das Pickle-Format bleiben unverändert.
//!
//! Wichtig: `policy`/`valid_actions` folgen dem agent_env-Schema
//! (`factory_index`, `display_index`, `color`, `row`, `pattern_row`, …), weil
//! `agents/neural_net.py::action_to_id` genau diese Keys liest — NICHT dem
//! `serialize::action_to_dict`-Schema (`factory_id`, `tile_id`).

use std::fs::{File, OpenOptions};
use std::io::{BufWriter, Write};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use rand::rngs::StdRng;
use rand::seq::{IndexedRandom, SliceRandom};
use rand::{Rng, RngExt, SeedableRng};
use rayon::prelude::*;
use serde_json::{json, Map, Value};

use crate::dome::SpaceType;
use crate::features::action_to_id;
use crate::game::{
    apply_start_placement, determine_winner, drafting_actions, execute_draw_from_stack, Game,
    TilingMove,
};
use crate::mcts::{dynamic_sims, player_total, root_child_stats_with_variant, search_drafting_action};
use crate::net::Net;
use crate::net_mcts::{
    net_effective_sims, net_root_child_stats, net_search_drafting_action,
    net_search_drafting_action_hybrid, SearchConfig,
};
use crate::moves::{Action, DrawFromStackMove, Move, PlaceAction, TakeAction, TakeSource};
use crate::round_end::{
    apply_bonus_chips_with, can_complete_row_with_chips, generate_tiling_actions,
    row_has_open_matching_slot,
};
use crate::scoring::{sample_valid_scoring_ids, scoring_progress};
use crate::serialize::state_to_json;
use crate::state::{GameState, Phase};
use crate::tile::TileColor;
use crate::tiling_solver::{
    best_first_step_exact_or_valued, best_first_step_exact_or_valued_envelope, solve_round_final_score,
    TilingStep,
};

mod action_choice;
mod action_dict;
mod arena;
mod asym_preference;
mod deviate;
mod diagnostics;
mod dome_dice;
mod drafting_agents;
mod excursion;
mod game_abort;
mod game_loop;
mod label_sampling;
mod leaf_sample;
mod loop_config;
mod moon_order;
mod net_drafting_policy;
mod net_game;
mod played_action;
mod return_order;
mod round_transition;
mod stack_draw;
mod stage3;
mod start_placement;
mod start_placement_step;
mod tau_tiebreak;
mod teacher;
mod tiling_config_step;
mod tiling_resolve;
mod tiling_step;
mod tiling_variants;
mod timeouts;
mod watchdog;

use action_choice::*;
pub(crate) use action_dict::*;
pub use arena::*;
pub(crate) use asym_preference::*;
pub(crate) use deviate::*;
pub use diagnostics::*;
pub(crate) use dome_dice::*;
pub(crate) use drafting_agents::*;
pub(crate) use excursion::*;
use game_abort::*;
use game_loop::*;
pub(crate) use label_sampling::*;
pub(crate) use leaf_sample::*;
use loop_config::*;
use moon_order::*;
pub(crate) use net_drafting_policy::*;
use net_game::*;
pub(crate) use played_action::*;
pub(crate) use return_order::*;
pub(crate) use round_transition::*;
pub(crate) use stack_draw::*;
pub use stage3::*;
pub(crate) use start_placement::*;
pub(crate) use start_placement_step::*;
pub(crate) use tau_tiebreak::*;
pub(crate) use teacher::*;
pub(crate) use tiling_config_step::*;
pub(crate) use tiling_resolve::*;
use tiling_step::*;
pub(crate) use tiling_variants::*;
pub(crate) use timeouts::*;
use watchdog::*;

/// Standard-UCT-Konstante der Self-Play-Suche (= `py.rs::AI_C`).
pub const SELF_PLAY_C: f64 = 0.3;

/// Temperatur für die AUFGEZEICHNETE Policy-Target (scharf → Destillation der
/// Heuristik-Wahl). Entkoppelt von der Play-Temperatur (die fürs Sampeln der
/// gespielten Aktion sorgt und die Zustandsvielfalt erhält). Niedriger = schärfer.
pub const TARGET_TEMP: f64 = 0.15;

/// Spielt EINE komplette Partie und gibt die Trainings-Records zurück.
/// `net`: `None` = ursprüngliches Verhalten (rein heuristische Partie, keine
/// `round_transition_value`-Labels -- alle bestehenden Aufrufstellen
/// unverändert). `Some(net)`: die Partie wird WEITERHIN komplett von der
/// Heuristik entschieden (`drafting_step`/`tiling_step` unverändert), aber
/// zusätzlich werden die Rundenübergänge per `sample_round_transition_for_round`
/// (Netz-Chance-Node-Sampling, siehe `round_transition.rs`/
/// `round_transition_deep.rs`) gelabelt -- lässt den Value-Head über die
/// GESAMTE bestehende Heuristik-Self-Play-Menge hinweg vom rauschärmeren
/// Ziel profitieren, ohne dass das Netz je eine Spielentscheidung trifft
/// (kein Vertrauen in dessen aktuelle Suchqualität nötig).
/// `record_rtv` (Task #85, rtv-Ablation Phase 2): schaltet NUR das teure
/// `round_transition_value`-Sampling ab (~81% der Self-Play-Kosten, siehe
/// Task #80/#81 -- Evidenz in `evaluations/STATUS.md`: rtv traegt im
/// aktuellen Setup keine messbare Spielstaerke bei, `v13_nortv_best` ist
/// nach Champion-Gating gegen `v12b_lr` neuer Champion). `bootstrap_value`
/// bleibt UNABHAENGIG von diesem Schalter erhalten (eigene, separat
/// gemessene Kostenkategorie, nicht Teil dieser Ablation) -- wirkt nur,
/// wenn `net` ohnehin `Some` ist (bei `net: None` war rtv schon vorher nie
/// aktiv).
#[allow(clippy::too_many_arguments)]
pub fn play_one_game<R: Rng + ?Sized>(
    base_sims: u32,
    c: f64,
    scoring_ids: Vec<usize>,
    names: [String; 2],
    first_player: usize,
    game_id: &str,
    rng: &mut R,
    net: Option<&Net>,
    record_rtv: bool,
    move_heartbeat: Option<&AtomicU64>,
    // STATUS "(2) Heuristik-Variante bis ins Self-Play durchreichen": bis
    // 2026-08-25 war hier `hv1` fest verdrahtet, waehrend nur die Arena die
    // Variante als Parameter nahm -- ein hv2-Lehrer-Korpus war damit gar nicht
    // erzeugbar. Bestandsaufrufer uebergeben `Hv1` und bleiben bit-identisch.
    variant: crate::mcts::HeuristicVariant,
    // PREREG_search_rng_split.md: der Seed, mit dem DIESER Aufrufer `rng`
    // erzeugt hat (siehe dortige Formel `seed.wrapping_add(i*0x9E37...)`).
    // Zusammen mit einem lokalen Zugindex (`move_idx` unten) baut
    // `drafting_step`s Suche daraus einen EIGENEN RNG
    // (`net_mcts::derive_search_seed`) statt weiterhin `rng` selbst zu
    // verbrauchen -- die Suche verschiebt den echten Partie-RNG-Strom damit
    // nicht mehr (siehe Prereg §2/§5). `rng` bleibt NUR fuer echte
    // Spielzustands-Ereignisse (`Game::start` hier, `apply_tiling`s
    // `EndTiling` in `tiling_step`) zustaendig.
    game_seed: u64,
) -> Vec<Value> {
    // Duenner Wrapper um `unified_game_loop` (PREREG_unified_game_loop.md):
    // HeuristicSelfPlayAgent beidseitig (Temperatur-Sampling + Policy-
    // Record), KEIN Tiling-Netz (Task #20: die Zuege bleiben auch bei
    // `net: Some(..)` komplett Heuristik-gesteuert -- das Netz labelt NUR
    // die Rundenuebergaenge, ohne Profiling-Kategorien), `apply_drafting`
    // statt `apply_chosen_action` (Bestand dieses Pfads), Timeout mit
    // EXTRA-Zuschlag nur bei aktivem Label-Sampling (Bugfix-Historie siehe
    // urspruenglicher Kommentar in round_transition_deep.rs).
    let agent = HeuristicSelfPlayAgent { base_sims, c, variant };
    let player = PlayerLoopConfig {
        agent: &agent,
        tiling_net: None,
        envelope_tiling_w: 0.0,
        envelope_profile: crate::envelope::ENVELOPE_PROFILE_DEFAULT,
        envelope_tiling_value_w: 0.0,
        apply_via_chosen_action: false,
        column_build_trace: false,
        // par.4: Heuristik-Self-Play -- der Stapelzug wird hier gar nicht
        // aufgeloest (`apply_via_chosen_action: false`), der Knopf bleibt aus.
        return_order_mode: 0,
        // par.9c: Heuristik-Self-Play legt die Startkuppel per Handregel,
        // auch bei Knopf 1 -- hier zieht kein Netz.
        start_search: None,
        heuristic_variant: variant,
        // par.16.10: Default = Bestand. Ohne `tiling_net` gibt es hier
        // ohnehin keinen Evaluator, der Zweig ist strukturell aus.
        net_tiling_tiebreak: crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT,
        tiling_value_select: false,
        tiling_policy: false,
        tiling_search_sims: 0,
        round5_tiling_enumeration: false,
    };
    let cfg = GameLoopConfig {
        // Self-Play: Bestandswert als Haenger-Alarm (siehe `MAX_GAME_STEPS`-Abschnitt).
        hang_alarm_secs: heuristic_game_timeout_secs(base_sims)
            + if net.is_some() { crate::round_transition_deep::EXTRA_GAME_TIMEOUT_SECS } else { 0 },
        max_steps: MAX_GAME_STEPS,
        seed_from_steps: false,
        game_seed,
        move_heartbeat,
        labels: net.map(|n| LabelSamplingConfig { net: n, record_rtv, profiled: false }),
        mode: LoopMode::Records { game_id },
        players: [player, player],
        preference_hits: None,
        start_state: None,
        // Weg C (par.9c): der Heuristik-Self-Play weicht nicht ab -- die
        // Abweichung filtert per NETZBEWERTUNG des Folgezustands, dieser
        // Pfad hat dafuer keinen Drafting-Netzpfad.
        deviate_net: None,
        // Weg B (par.9f): kein Ausflug-Tracking ausserhalb des Netz-Self-Play,
        // und dieser Aufruf IST kein Ausflug.
        excursion_branch: None,
        is_excursion: false,
        excursion_deviated: None,
        // Klasse W: nur im Netz-Self-Play.
        dome_dice: None,
        tiebreak_side: None,
        teacher: None,
    };
    match unified_game_loop(scoring_ids, names, first_player, rng, cfg) {
        LoopOutput::Records(r) => r,
        LoopOutput::Summary(_) => unreachable!("Records-Modus konfiguriert"),
    }
}

/// Spielt `n_games` Partien (rayon-parallel) und gibt ALLE Step-Records flach als
/// JSON-Array-String zurück. Je Spiel ein deterministisch aus `seed` abgeleiteter
/// RNG, zufälliger Startspieler und konfliktfreie Wertungsplatten.
/// `progress_path`/`heartbeat_path` (Task #71, Einzelspiel-Flush + Heartbeat,
/// siehe Modul-Kommentar dort): beide optional, `None` = Verhalten exakt wie
/// vorher (kein Fortschritts-Tracking).
pub fn run_self_play(
    n_games: usize,
    base_sims: u32,
    c: f64,
    seed: u64,
    num_threads: usize,
    prefix: &str,
    progress_path: Option<&str>,
    heartbeat_path: Option<&str>,
) -> String {
    run_self_play_with_variant(
        n_games, base_sims, c, seed, num_threads, prefix, progress_path, heartbeat_path,
        crate::mcts::HeuristicVariant::Hv1,
    )
}

/// Wie [`run_self_play`], mit ausdruecklicher Heuristik-Variante.
///
/// Die Bestandssignatur oben bleibt BEWUSST unveraendert (`engine/examples/`
/// ruft sie auf, und der pre-push-Hook kompiliert die Beispiele mit).
///
/// Warum dieser Einstieg die Variante ueberhaupt braucht: er ist der
/// `--mode mcts`-Pfad OHNE Label-Netz. Bis 2026-09-12 nahm er sie nicht
/// entgegen, ein `--heuristik-variante hv3` ohne `--model` haette also still
/// ein hv1-Korpus erzeugt -- genau die Bauform, an der am 2026-08-26 ein
/// falscher Befund entstand.
#[allow(clippy::too_many_arguments)]
pub fn run_self_play_with_variant(
    n_games: usize,
    base_sims: u32,
    c: f64,
    seed: u64,
    num_threads: usize,
    prefix: &str,
    progress_path: Option<&str>,
    heartbeat_path: Option<&str>,
    variant: crate::mcts::HeuristicVariant,
) -> String {
    let progress_file = open_progress_file(progress_path);
    let move_counter = Arc::new(AtomicU64::new(0));
    let games_counter = Arc::new(AtomicU64::new(0));
    let (hb_stop, hb_handle) = start_heartbeat_reporter(
        heartbeat_path.map(String::from),
        Arc::clone(&move_counter),
        Arc::clone(&games_counter),
    );

    let play = |i: usize| -> Vec<Value> {
        let per_game_seed = seed.wrapping_add((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut rng = StdRng::seed_from_u64(per_game_seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let first = rng.random_range(0..2usize);
        let names = ["Spieler 1".to_string(), "Spieler 2".to_string()];
        let gid = format!("{prefix}_g{}", i + 1);
        // `net: None` -- rtv wird hier ohnehin nie berechnet (siehe `play_one_game`s
        // `net`-Gate), `record_rtv` daher irrelevant, aber als Parameter Pflicht.
        // Keine `set_game_shaping_weight`-Streuung hier: `net` ist `None`,
        // also liest NICHTS in diesem Pfad `apply_scoring_shaping`/`net_leaf_eval`
        // -- die Streuung waere in dieser Funktion tote Verdrahtung (verschoben
        // nach `run_net_self_play`, wo sie tatsaechlich einen Netz-Blattwert
        // erreicht).
        let steps = play_one_game(
            base_sims, c, ids, names, first, &gid, &mut rng, None, false, Some(&move_counter),
            variant, per_game_seed,
        );
        if !steps.is_empty() {
            games_counter.fetch_add(1, Ordering::Relaxed);
            append_game_progress(&progress_file, &steps);
        }
        steps
    };

    // num_threads == 0 → globaler rayon-Pool (alle Kerne); sonst dedizierter Pool.
    let all: Vec<Vec<Value>> = if num_threads == 0 {
        (0..n_games).into_par_iter().map(play).collect()
    } else {
        match rayon::ThreadPoolBuilder::new().num_threads(num_threads).build() {
            Ok(pool) => pool.install(|| (0..n_games).into_par_iter().map(play).collect()),
            Err(_) => (0..n_games).map(play).collect(), // Fallback: seriell
        }
    };
    stop_heartbeat_reporter(hb_stop, hb_handle);

    let flat: Vec<Value> = all.into_iter().flatten().collect();
    serde_json::to_string(&Value::Array(flat)).unwrap_or_else(|_| "[]".to_string())
}

/// Self-Play mit Netz-Labels: die Heuristik SPIELT, ein Netz LABELT
/// (Bootstrap/rtv).
#[allow(clippy::too_many_arguments)]
pub fn run_self_play_with_net_labels(
    model_path: &str,
    n_games: usize,
    base_sims: u32,
    c: f64,
    seed: u64,
    num_threads: usize,
    prefix: &str,
    record_rtv: bool,
    progress_path: Option<&str>,
    heartbeat_path: Option<&str>,
) -> Result<String, String> {
    run_self_play_with_net_labels_with_variant(
        model_path, n_games, base_sims, c, seed, num_threads, prefix, record_rtv, progress_path,
        heartbeat_path, crate::mcts::HeuristicVariant::Hv1,
    )
}

/// Wie [`run_self_play_with_net_labels`], aber mit waehlbarer
/// Heuristik-Variante -- die Voraussetzung fuer ein hv3-Lehrer-Korpus. Die
/// Heuristik SPIELT, ein Netz LABELT (Bootstrap/rtv); die Variante betrifft
/// nur die Spielseite.
///
/// Die Bestandssignatur oben bleibt BEWUSST unveraendert: `engine/examples/`
/// ruft sie auf, und der pre-push-Hook kompiliert die Beispiele mit; eine
/// geaenderte Signatur braeche den Push, obwohl `cargo build` gruen waere
/// (CLAUDE.md, wiederkehrende Falle).
#[allow(clippy::too_many_arguments)]
pub fn run_self_play_with_net_labels_with_variant(
    model_path: &str,
    n_games: usize,
    base_sims: u32,
    c: f64,
    seed: u64,
    num_threads: usize,
    prefix: &str,
    record_rtv: bool,
    progress_path: Option<&str>,
    heartbeat_path: Option<&str>,
    variant: crate::mcts::HeuristicVariant,
) -> Result<String, String> {
    let net = Net::load_auto(model_path).map_err(|e| e.to_string())?;
    let net = std::sync::Arc::new(net);
    let progress_file = open_progress_file(progress_path);
    let move_counter = Arc::new(AtomicU64::new(0));
    let games_counter = Arc::new(AtomicU64::new(0));
    let (hb_stop, hb_handle) = start_heartbeat_reporter(
        heartbeat_path.map(String::from),
        Arc::clone(&move_counter),
        Arc::clone(&games_counter),
    );

    let play = |i: usize| -> Vec<Value> {
        let per_game_seed = seed.wrapping_add((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        // Keine `set_game_shaping_weight`-Streuung hier (verschoben nach
        // `run_net_self_play`, siehe dortiger Kommentar). Bei DEFAULT
        // (`MOSAIC_WERTUNG_STREUUNG_MAX=0`) exakt aequivalent. HINWEIS: anders
        // als bei `run_self_play` ist das hier kein reiner No-Op-Fund -- die
        // Drafting-Entscheidungen bleiben heuristisch, aber die Rundenuebergaenge
        // werden per `round_transition_deep.rs` ueber `net_leaf_eval` bewertet
        // (`round_transition_deep.rs:496/577/606/635/719`), und `net_leaf_eval`
        // liest `scoring_shaping_weights()` -> `GAME_WEIGHT`. Bei gesetztem
        // `MOSAIC_WERTUNG_STREUUNG_MAX>0` haette die Streuung hier also die
        // aufgezeichneten `round_transition_value`-Labels beeinflusst, nicht nur
        // die Zugwahl. Entfernt trotzdem wie beauftragt (Heuristik-Generator,
        // Drafting/Spielverlauf unberuehrt); der Nicht-Default-Fall ist nicht
        // Teil der aktuellen Self-Play-Pipeline (die nutzt `run_net_self_play`).
        let mut rng = StdRng::seed_from_u64(per_game_seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let first = rng.random_range(0..2usize);
        let names = ["Spieler 1".to_string(), "Spieler 2".to_string()];
        let gid = format!("{prefix}_g{}", i + 1);
        let steps = play_one_game(
            base_sims, c, ids, names, first, &gid, &mut rng, Some(&net), record_rtv, Some(&move_counter),
            variant, per_game_seed,
        );
        if !steps.is_empty() {
            games_counter.fetch_add(1, Ordering::Relaxed);
            append_game_progress(&progress_file, &steps);
        }
        steps
    };

    let all: Vec<Vec<Value>> = if num_threads == 0 {
        (0..n_games).into_par_iter().map(play).collect()
    } else {
        match rayon::ThreadPoolBuilder::new().num_threads(num_threads).build() {
            Ok(pool) => pool.install(|| (0..n_games).into_par_iter().map(play).collect()),
            Err(_) => (0..n_games).map(play).collect(),
        }
    };
    stop_heartbeat_reporter(hb_stop, hb_handle);

    let flat: Vec<Value> = all.into_iter().flatten().collect();
    Ok(serde_json::to_string(&Value::Array(flat)).unwrap_or_else(|_| "[]".to_string()))
}

// ── Arena (Agent-vs-Agent-Turnier) ───────────────────────────────────────────

/// Netzgeführtes Self-Play: `n_games` Partien (rayon-parallel), Netz vs. sich
/// selbst, rohe Visit-Targets. Gibt alle Step-Records flach als JSON-Array
/// zurück. `progress_path`/`heartbeat_path`: siehe `run_self_play`-
/// Dokumentation (Task #71) -- dies ist der Pfad des v12-Batches
/// (`--mode network`), daher hier die primäre Zielfunktion für den Fix.
/// `record_rtv` (Task #85, rtv-Ablation Phase 2): siehe `play_one_game`-
/// Dokumentation. Default AUS auf `self_play.py`-CLI-Ebene (`--rtv`-Flag
/// reaktiviert) -- erwarteter Durchsatzgewinn ~3x (rtv war laut Task #80
/// ~81% der Self-Play-Kosten dieses Pfads).
/// `pcr_full_prob`/`pcr_cheap_sims` (Task #14, Playout-Cap-Randomization):
/// siehe `play_net_self_play_game`-Dokumentation -- reine Durchreichung,
/// `pcr_full_prob=None` (Default in `lib.rs`s pyo3-Signatur) ist byte-
/// identisch zum Vor-PCR-Verhalten.
#[allow(clippy::too_many_arguments)]
pub fn run_net_self_play(
    model_path: &str,
    n_games: usize,
    base_sims: u32,
    c_puct: f64,
    seed: u64,
    num_threads: usize,
    prefix: &str,
    add_root_noise: bool,
    deterministic: bool,
    record_rtv: bool,
    progress_path: Option<&str>,
    heartbeat_path: Option<&str>,
    pcr_full_prob: Option<f64>,
    pcr_cheap_sims: u32,
    // Startpositions-Seeding (PREREG_start_position_seeding.md par.3):
    // JSONL-Zeilen des kuratierten Stellungssatzes (je Zeile ein Objekt mit
    // `state` + `game_id` als Quell-Kennung). `None` = Bestandsverhalten.
    // Zuordnung Partie i -> Stellung (offset+i) mod n (par.6: zyklisch,
    // damit ein Teil-Lauf gleichverteilt bleibt und die Stall-Regel
    // greift). `seed_positions_offset` traegt den GLOBALEN Partiezaehler
    // des Aufrufers: self_play.py fuehrt Laeufe in Chunks aus (je Chunk
    // ein frischer Prozess, i zaehlt dort ab 0) -- ohne Offset saehe jeder
    // Chunk dieselben ersten Stellungen.
    seed_positions: Option<Vec<String>>,
    seed_positions_offset: usize,
    // PREREG_agent_encapsulation.md par.3/par.4 Punkt 4: EIN Spec fuer beide
    // Seiten (beide Seiten SIND dasselbe Netz) -- Aufloesung Spec-Datei/
    // `None` -> `SearchConfig` passiert in `lib.rs` (Python-Grenze).
    search_config: crate::net_mcts::SearchConfig,
) -> Result<String, String> {
    // Code-Review 2026-10-02 Befund 22c: die SUCHE liest `single_pass_other_val`
    // aus der Spec (Feld der Seite), die LABEL-Pfade (TD-Bootstrap,
    // Runden-Uebergang, `net_mcts::net_leaf_eval`) aus der Umgebung
    // (`MOSAIC_SINGLE_PASS_OTHER_VAL`). Bewusst KEIN Verhaltenswechsel (das
    // v34/v35-Rezept setzt beide gleich); weichen sie ab, wird es hier laut.
    if let Some(msg) = crate::net_mcts::single_pass_split_warning(
        search_config.single_pass_other_val,
        crate::net_mcts::single_pass_other_val_env(),
    ) {
        eprintln!("{msg}");
    }
    // Klasse W, F8 (`PREREG_asymmetric_selfplay.md` par.3a): Ausflug und Wuerfel
    // nie zusammen. Ein Ausflug erbt die Wuerfel-Seite nicht (Bauplan 11a F8) und
    // liefe als G-G-Fortsetzung einer W-Partie weiter. Harter Fehler VOR dem
    // Lauf statt `debug_assert`: der Release-Bau der Erzeugung muss es merken,
    // und `self_play.py` lehnt die Kombination schon vorher ab -- hier landet
    // nur, wer die Umgebungsvariablen von Hand setzt.
    if dome_dice_enabled() && excursion_prob() > 0.0 {
        return Err(format!(
            "MOSAIC_DOME_DICE=1 und MOSAIC_EXCURSION_PROB={} schliessen sich aus (F8, \
             PREREG_asymmetric_selfplay.md par.3a): Ausfluege bleiben in der G-G-Klasse.",
            excursion_prob()
        ));
    }
    // par.5e1 Frage 3: Seitenknopf des Stichentscheids, Kombinationen VOR dem Lauf.
    if let Some(msg) = tiebreak_side_conflict(
        tau_tiebreak_side_enabled(),
        search_config.tau_tiebreak_q,
        dome_dice_enabled(),
        excursion_prob() > 0.0,
    ) {
        return Err(msg);
    }
    // DAgger-Lehrer (PREREG_entity_search_generations.md par.6): Knoepfe und
    // verbotene Kombinationen VOR dem Lauf.
    let teacher_path = teacher_model_path();
    let teacher_spec = teacher_spec_path();
    let teacher_sims_opt = teacher_sims()?;
    if let Some(msg) = teacher_conflict(
        teacher_path.is_some(),
        teacher_spec.is_some(),
        teacher_sims_opt.is_some(),
        dome_dice_enabled(),
        excursion_prob() > 0.0,
        pcr_full_prob.is_some(),
    ) {
        return Err(msg);
    }
    // Blatt-Stichprobe (PREREG_entity_value_metric_validation.md par.7f Stufe 2):
    // ungueltiger Wert und verbotene Kombinationen VOR dem Lauf.
    let leaf_k = leaf_sample_k_checked()?;
    if let Some(msg) = leaf_sample_conflict(
        leaf_k,
        dome_dice_enabled(),
        tau_tiebreak_side_enabled(),
        teacher_path.is_some(),
    ) {
        return Err(msg);
    }
    let teacher_search_config: Option<crate::net_mcts::SearchConfig> = match (&teacher_path, &teacher_spec) {
        (None, _) => None,
        (Some(_), None) => Some(crate::net_mcts::SearchConfig::from_env()),
        (Some(_), Some(p)) => Some(
            crate::net_mcts::SearchConfig::from_spec_file(p).map_err(|e| format!("MOSAIC_LABEL_SPEC={p}: {e}"))?,
        ),
    };
    let seed_positions: Option<Vec<(String, Value)>> = match seed_positions {
        None => None,
        Some(lines) => {
            let mut v: Vec<(String, Value)> = Vec::new();
            for (ln, line) in lines.iter().enumerate() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                let val: Value = serde_json::from_str(line)
                    .map_err(|e| format!("Seed-Positions-Zeile {}: {e}", ln + 1))?;
                let source = val.get("game_id").and_then(|x| x.as_str()).unwrap_or("?").to_string();
                let state = val
                    .get("state")
                    .cloned()
                    .ok_or_else(|| format!("Seed-Positions-Zeile {}: kein 'state'-Feld", ln + 1))?;
                v.push((source, state));
            }
            if v.is_empty() {
                return Err("Seed-Positions-Datei ohne verwertbare Eintraege".into());
            }
            // Fail-fast VOR dem Lauf: jede Stellung muss deserialisierbar
            // sein -- ein Fehler mitten im Rayon-Lauf wuerde sonst nur als
            // leeres Einzelspiel auffallen.
            let mut check_rng = StdRng::seed_from_u64(0xC0FFEE);
            for (i, (src, val)) in v.iter().enumerate() {
                crate::serialize::json_to_state(val, &mut check_rng)
                    .map_err(|e| format!("Seed-Position {i} ({src}) nicht ladbar: {e}"))?;
            }
            Some(v)
        }
    };
    let net = std::sync::Arc::new(Net::load_auto(model_path).map_err(|e| e.to_string())?);
    // Weg V (Verschraenkung, `net_batcher.rs`): registriert EINMAL je Lauf
    // einen Sammel-Faden fuer dieses `Arc<Net>`, FALLS
    // `MOSAIC_INTERLEAVE_ENABLED=1` gesetzt ist -- No-Op sonst (Default),
    // `net_leaf_eval`/`make_node` bleiben dann unveraendert synchron.
    crate::net_batcher::ensure_batcher_for(&net);
    // DAgger: Lehrer-Netz EINMAL je Lauf laden, Aktionsraum gegen den Schueler
    // pruefen (eigener Sammel-Faden bei aktivem Weg V).
    let teacher_net: Option<std::sync::Arc<Net>> = match &teacher_path {
        None => None,
        Some(p) => {
            let t = Net::load_auto(p).map_err(|e| format!("MOSAIC_LABEL_MODEL={p}: {e}"))?;
            if let Some(msg) = teacher_width_conflict(&net, &t) {
                return Err(msg);
            }
            Some(std::sync::Arc::new(t))
        }
    };
    if let Some(t) = &teacher_net {
        crate::net_batcher::ensure_batcher_for(t);
        eprintln!(
            "[dagger] Lehrer {} sims={} spec={}",
            teacher_path.as_deref().unwrap_or("?"),
            teacher_sims_opt.unwrap_or(base_sims),
            teacher_spec.as_deref().unwrap_or("<env>")
        );
    }
    let teacher_sims_value = teacher_sims_opt.unwrap_or(base_sims);
    let progress_file = open_progress_file(progress_path);
    let move_counter = Arc::new(AtomicU64::new(0));
    let games_counter = Arc::new(AtomicU64::new(0));
    let (hb_stop, hb_handle) = start_heartbeat_reporter(
        heartbeat_path.map(String::from),
        Arc::clone(&move_counter),
        Arc::clone(&games_counter),
    );

    // Perspektiven-/OOD-Audit (siehe net_mcts.rs-Modulkommentar zu
    // `PERSPECTIVE_DIVERGENCE_STATS`) -- vor diesem Self-Play-Lauf
    // zuruecksetzen, damit der angehaengte Snapshot NUR diesen Lauf abbildet.
    crate::net_mcts::perspective_divergence_reset();

    // Präemptiver Per-Spiel-Watchdog (siehe `run_with_watchdog`-Doku): der
    // interne kooperative Timeout von `play_net_self_play_game` bekommt per
    // `WATCHDOG_MARGIN_SECS` immer zuerst die Chance, sauber abzubrechen --
    // erst wenn das nicht einmal das schafft (Hänger tief in einem
    // EINZELNEN Zug, siehe Kommentar oben), greift dieser harte Deckel.
    let watchdog_sims = base_sims
        // DAgger: die Lehrer-Suchen laufen im selben Partie-Thread.
        + teacher_net.as_ref().map_or(0, |_| teacher_sims_value);
    let watchdog_deadline = std::time::Duration::from_secs(
        net_game_timeout_secs(watchdog_sims) + crate::round_transition_deep::EXTRA_GAME_TIMEOUT_SECS + WATCHDOG_MARGIN_SECS,
    );
    // Review #23c: Panics und Deadline-Abbrueche dieses Laufs getrennt zaehlen.
    let abort_counts = SelfPlayAbortCounts::default();
    // par.10.15: vorgemerkte Lehrer-Suchen je Partie-Index (Seed, Spiegelmuenze, Liste).
    let defer_teacher = teacher_net.is_some() && teacher_deferred_enabled();
    type DeferredGame = (u64, bool, Vec<TeacherJob>);
    let deferred_store: Mutex<std::collections::HashMap<usize, DeferredGame>> =
        Mutex::new(std::collections::HashMap::new());
    // Blatt-Stichprobe (par.7f Stufe 2): Blatt-Records je Partie-Index, am Ende
    // nach Index sortiert als EIN Diagnose-Objekt angehaengt. Bei k = 0 leer.
    let leaf_store: Mutex<Vec<(usize, Vec<Value>)>> = Mutex::new(Vec::new());
    let play = |i: usize| -> Vec<Value> {
        let per_game_seed = seed.wrapping_add((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut rng = StdRng::seed_from_u64(per_game_seed);
        // Seeding-Zweig (par.3): Stellung statt Frischstart. `json_to_state`
        // verbraucht den Partie-RNG fuer die Neumischung der VERDECKTEN
        // Sammlungen (serialize.rs:873ff) -- dieselbe Stellung bekommt so je
        // Partie andere verdeckte Zuege, deterministisch je per_game_seed.
        let (ids, first, start_state) = match &seed_positions {
            Some(list) => {
                let idx = (seed_positions_offset + i) % list.len();
                let (source, val) = &list[idx];
                match crate::serialize::json_to_state(val, &mut rng) {
                    Ok(mut st) => {
                        seed_state_fixup(&mut st);
                        let ids = st.scoring_tile_ids.clone();
                        let first = st.current_player;
                        eprintln!(
                            "[seed_position] game_id={prefix}_g{} seed={per_game_seed} idx={idx} source={source}",
                            i + 1
                        );
                        (ids, first, Some(st))
                    }
                    Err(e) => {
                        // Vorab-Validierung hat alle Stellungen geprueft --
                        // hier zu landen waere ein Programmfehler; Partie
                        // leer verwerfen statt den Lauf zu reissen.
                        eprintln!("[seed_position] FEHLER idx={idx} ({source}): {e}");
                        return Vec::new();
                    }
                }
            }
            None => {
                let ids = sample_valid_scoring_ids(3, &mut rng);
                let first = rng.random_range(0..2usize);
                (ids, first, None)
            }
        };
        let names = ["Netz".to_string(), "Netz".to_string()];
        let gid = format!("{prefix}_g{}", i + 1);
        let net = std::sync::Arc::clone(&net);
        // Weg B (par.9f): EIGENER Klon, VOR der `move`-Closure unten geklont --
        // die Closure zieht `net` (den Klon direkt darueber) vollstaendig in
        // ihre Umgebung (Rust `move`-Semantik: ALLE referenzierten Variablen
        // werden per Wert erfasst, unabhaengig davon, ob im Rumpf nur `&net`
        // steht). Nach dem `run_with_watchdog`-Aufruf unten waere `net` selbst
        // also nicht mehr verfuegbar -- `net_ex` sichert den Ausflug-eigenen
        // Zugriff dagegen vorher ab.
        let net_ex = std::sync::Arc::clone(&net);
        // Blatt-Stichprobe: eigener Klon fuer das Ausspielen (gleicher Grund).
        let net_leaf = std::sync::Arc::clone(&net);
        // DAgger: Klon des Lehrer-Netzes fuer den Partie-Thread (Ausflug: keiner).
        let teacher_thread: Option<std::sync::Arc<Net>> = teacher_net.as_ref().map(std::sync::Arc::clone);
        let teacher_cfg_thread = teacher_search_config;
        let gid_thread = gid.clone();
        let move_counter_thread = Arc::clone(&move_counter);
        // Spiegelknopf (PREREG_tie_mirror.md par.2): EINE Muenze je Partie, aus
        // `per_game_seed` abgeleitet (eigener Distinguisher, der Partie-`rng`
        // bleibt unberuehrt). Hier in der aeusseren Closure geworfen, damit
        // der Ausflug unten DENSELBEN Wert uebernimmt (dieselbe Welt, derselbe
        // Stil). `p = 0` (Default): kein Wurf, `false`, kein Record-Feld.
        let tie_p = crate::tie_mirror::tie_mirror_p();
        let tie_mirrored = crate::tie_mirror::tie_mirror_coin(tie_p, per_game_seed);
        let defer_teacher_here = defer_teacher;
        let result = run_with_watchdog(watchdog_deadline, move || {
            // Thread-lokal wie `GAME_WEIGHT`/`PARTIE_SEED` darunter: MUSS im
            // gespawnten Partie-Thread gesetzt werden.
            crate::tie_mirror::set_game_tie_mirror(tie_mirrored);
            // Plattengewicht JE PARTIE streuen (Nutzer-Auftrag: *"dann ziehen
            // die spiele mal mehr und mal weniger richtung wertungsplatten"*).
            // Aus dem Partie-Seed abgeleitet, also reproduzierbar. MUSS hier
            // gesetzt werden, NICHT in der aeusseren `play`-Closure: `run_with_
            // watchdog` spawnt einen NEUEN Thread (`std::thread::spawn`, siehe
            // dortige Definition) fuer genau diese Closure -- `GAME_WEIGHT`
            // ist thread-lokal, ein Setzen im Rayon-Thread der aeusseren
            // Closure wuerde auf dem falschen Thread landen und nie gelesen.
            // `MOSAIC_WERTUNG_STREUUNG_MAX=0` (Default) laesst es aus und das
            // Bestandsverhalten unberuehrt. Verschoben aus `run_self_play`/
            // `run_self_play_with_net_labels` (dort war es tote bzw.
            // fehlplatzierte Verdrahtung, siehe deren Kommentare) -- hier ist
            // `net_leaf_eval` der tatsaechliche Blattbewerter dieses gesamten
            // Suchpfads (Drafting UND Rundenuebergaenge), die Streuung erreicht
            // ihn also wirklich.
            let streuung_max = crate::net_mcts::scoring_scatter_max();
            crate::net_mcts::set_game_shaping_weight(if streuung_max > 0.0 {
                Some(crate::net_mcts::game_weight_from_seed(per_game_seed, streuung_max))
            } else {
                None
            });
            // PREREG_ownership_corpus.md §3.1-Nachruestung: `plate_builder::
            // PARTIE_SEED` ist wie `GAME_WEIGHT` oben thread-lokal -- MUSS
            // HIER gesetzt werden (nicht in der aeusseren `play`-Closure),
            // aus demselben Grund (`run_with_watchdog` spawnt einen NEUEN OS-
            // Thread fuer genau diese Closure). Kein Reset auf `None` noetig:
            // dieser Thread ist NEU (ein frischer `std::thread::spawn` je
            // Partie, siehe `run_with_watchdog`-Doku), es gibt keine
            // Folge-Partie, die ihn wiederverwenden koennte -- anders als bei
            // rayon-Worker-Threads (siehe die ausfuehrlichen Leck-Warnungen in
            // column_build.rs) ist ein "vorher"-Zustand hier strukturell
            // ausgeschlossen. Ohne diesen Aufruf bliebe `PARTIE_SEED` auf
            // `None` -- `column_build::choose_column`s/`plate_builder::waehle_
            // kandidat`s Seed-Streuung wuerde dann nie greifen (Bestands-
            // verhalten des jeweiligen "kein Seed"-Zweigs: stabil kleinste
            // Spalte/kleinster Index statt gestreut).
            crate::plate_builder::set_game_seed(Some(per_game_seed));
            // par.10.15: Lehrer-Suchen in diesem Partie-Faden nur vormerken.
            if defer_teacher_here {
                DEFERRED_TEACHER_JOBS.with(|c| *c.borrow_mut() = Some(Vec::new()));
            }
            // Blatt-Stichprobe (par.7f Stufe 2): Reservoir in DIESEM Partie-Faden,
            // eigener Strom aus dem Partie-Seed. Bei k = 0 nichts abgeleitet.
            if leaf_k > 0 {
                crate::net_mcts::leaf_sampler_install(
                    leaf_k,
                    crate::net_mcts::derive_search_seed(
                        per_game_seed ^ LEAF_SAMPLE_SEED_DISTINGUISHER,
                        LEAF_SAMPLE_RESERVOIR_COUNTER,
                    ),
                );
            }
            // Task #32 (`profiling.rs`-Modulkopf "Task #32"): "total_selfplay"
            // -- die GANZE Spielschleife dieser einen Partie (einziger
            // Aufrufer von `play_net_self_play_game`).
            let played = crate::profiling::selfplay_profile::timed(
                crate::profiling::selfplay_profile::SelfplayCat::TotalSelfplay,
                || {
                    let teacher = match (teacher_thread.as_deref(), teacher_cfg_thread) {
                        (Some(tn), Some(tc)) => Some(TeacherConfig {
                            net: tn,
                            sims: teacher_sims_value,
                            search_config: tc,
                            c_puct,
                            add_root_noise,
                            deterministic,
                        }),
                        _ => None,
                    };
                    play_net_self_play_game_teacher(
                        &net, base_sims, c_puct, ids, names, first, &gid_thread, &mut rng, add_root_noise,
                        deterministic, record_rtv, Some(&move_counter_thread), pcr_full_prob, pcr_cheap_sims,
                        per_game_seed, start_state, search_config, false,
                        teacher,
                    )
                },
            );
            let jobs = DEFERRED_TEACHER_JOBS.with(|c| c.borrow_mut().take()).unwrap_or_default();
            // `None` bei k = 0 (nichts installiert).
            let leaves = crate::net_mcts::leaf_sampler_take();
            (played, jobs, leaves)
        });
        let mut leaf_outcome: Option<crate::net_mcts::LeafSampleOutcome> = None;
        let (mut steps, excursion_branch) = match result {
            WatchdogOutcome::Done(((v, b, _), jobs, leaves)) => {
                if !jobs.is_empty() {
                    if let Ok(mut store) = deferred_store.lock() {
                        store.insert(i, (per_game_seed, tie_mirrored, jobs));
                    }
                }
                leaf_outcome = leaves;
                (v, b)
            }
            WatchdogOutcome::Panicked(msg) => {
                // Review #23c: eine Panic ist ein Programmfehler, keine
                // Zeitueberschreitung -- eigene Zeile, eigener Zaehler.
                abort_counts.note_panic();
                eprintln!(
                    "⚠️  [Panic] Spiel {gid} (seed={per_game_seed}) brach mit einer Panic ab -- \
                     verworfen: {msg}"
                );
                (Vec::new(), None)
            }
            WatchdogOutcome::TimedOut => {
                abort_counts.note_timeout();
                eprintln!(
                    "⚠️  [Watchdog] Spiel {gid} ueberschritt die harte {watchdog_deadline:?}-Deadline -- \
                     als unvollstaendig verworfen (verwaister Thread laeuft im Hintergrund weiter)."
                );
                (Vec::new(), None)
            }
        };
        // Spiegelknopf: additives Record-Feld `tie_mirrored` auf JEDEM Record
        // der Partie, nur bei `p > 0` (sonst byte-gleich zum Bestand). VOR dem
        // Fortschritts-Log, damit Datei und Rueckgabe dieselben Records tragen.
        crate::tie_mirror::stamp_tie_mirrored(&mut steps, tie_p, tie_mirrored);
        // Nur GENUTZTE Spiele (nicht der leere Watchdog-Abbruch-Fall) zaehlen
        // fuers Fortschritts-Tracking -- ein leeres Ergebnis traegt nichts
        // zur Ziel-Spielezahl bei (`_group_by_game` in self_play.py ueberspringt
        // es ohnehin, siehe dortige Gruppierung anhand von `game_id`-Steps).
        if !steps.is_empty() {
            games_counter.fetch_add(1, Ordering::Relaxed);
            // par.10.15: bei vorgemerkten Lehrer-Labels erst NACH dem Einsetzen
            // schreiben (sonst truege die Wiederaufnahme-Datei Schueler-Ziele).
            if !defer_teacher {
                append_game_progress(&progress_file, &steps);
            }
        }
        // Weg B (`PREREG_start_position_seeding.md` par.9f): der Ausflug
        // laeuft NACH der Hauptpartie, im GLEICHEN Thread dieser rayon-
        // Closure (letztes Argument `true` = `excursion_run`: EINE erzwungene
        // Abweichung an seinem ersten Halbzug, danach argmax bis zum echten
        // Partieende) -- die Parallelisierung ueber `into_par_iter` (unten)
        // bleibt unberuehrt, der Ausflug ist Teil derselben Aufgabe `i`.
        // `excursion_branch` ist nur bei aktivem `MOSAIC_EXCURSION_PROB` UND
        // erfolgreichem Bernoulli-Gate `Some` (`excursion_gate`) -- Default
        // AUS spawnt hier keinen einzigen Ausflug. Offene Frage (par.9f,
        // NICHT entschieden): ob ein Ausflug als eigene Partie im
        // Fenster-Manifest zaehlt -- deshalb hier bewusst NICHT in
        // `games_counter` gezaehlt (der die Ziel-Partiezahl `n_games`
        // trackt), nur additiv in den flachen Record-Strom gefaltet.
        if let Some(ExcursionBranch { state: mut branch_state, branch_kl, site: branch_site, record_index: _ }) =
            excursion_branch
        {
            // Eigener, aus `per_game_seed` abgeleiteter Ausflug-Seed
            // (Determinismus-Vorgabe) -- unabhaengig vom Hauptpartie-Strom,
            // reservierter Zaehler (siehe `EXCURSION_GAME_SEED_COUNTER`-Doku).
            let excursion_seed = crate::net_mcts::derive_search_seed(
                per_game_seed ^ EXCURSION_SEED_DISTINGUISHER,
                EXCURSION_GAME_SEED_COUNTER,
            );
            let mut ex_rng = StdRng::seed_from_u64(excursion_seed);
            // #14 (`MOSAIC_EXCURSION_RESHUFFLE`): was keiner der beiden Spieler
            // kennt, wird am Abzweig mit `ex_rng` neu gemischt (Begruendung am
            // Abschnittskopf von `reshuffle_hidden_world_for_excursion`). Aus
            // (Default): kein Aufruf, `ex_rng` unberuehrt, byte-identisch.
            if excursion_reshuffle_enabled() {
                reshuffle_hidden_world_for_excursion(&mut branch_state, &mut ex_rng);
            }
            let ex_ids = branch_state.scoring_tile_ids.clone();
            let ex_first = branch_state.current_player;
            let ex_names = ["Netz".to_string(), "Netz".to_string()];
            let ex_gid = format!("{gid}_x1");
            let ex_gid_thread = ex_gid.clone();
            let move_counter_ex = Arc::clone(&move_counter);
            let ex_result = run_with_watchdog(watchdog_deadline, move || {
                // Thread-lokales Setup MUSS hier passieren (siehe Kommentar
                // an der Hauptpartie oben, gleicher Grund: `run_with_watchdog`
                // spawnt einen NEUEN Thread) -- eigener Ausflug-Seed statt
                // `per_game_seed`.
                // Spiegelknopf: der Ausflug uebernimmt den Wert der Hauptpartie
                // (keine eigene Muenze aus `excursion_seed`).
                crate::tie_mirror::set_game_tie_mirror(tie_mirrored);
                let streuung_max = crate::net_mcts::scoring_scatter_max();
                crate::net_mcts::set_game_shaping_weight(if streuung_max > 0.0 {
                    Some(crate::net_mcts::game_weight_from_seed(excursion_seed, streuung_max))
                } else {
                    None
                });
                crate::plate_builder::set_game_seed(Some(excursion_seed));
                crate::profiling::selfplay_profile::timed(
                    crate::profiling::selfplay_profile::SelfplayCat::TotalSelfplay,
                    || {
                        play_net_self_play_game(
                            &net_ex, base_sims, c_puct, ex_ids, ex_names, ex_first, &ex_gid_thread,
                            &mut ex_rng, add_root_noise, deterministic, record_rtv,
                            Some(&move_counter_ex), pcr_full_prob, pcr_cheap_sims, excursion_seed,
                            Some(branch_state), search_config, true,
                        )
                    },
                )
            });
            let ex_result = match ex_result {
                WatchdogOutcome::Done(v) => Some(v),
                WatchdogOutcome::Panicked(msg) => {
                    abort_counts.note_panic();
                    eprintln!(
                        "⚠️  [Panic] Ausflug {ex_gid} (seed={excursion_seed}) brach mit einer Panic ab -- \
                         verworfen: {msg}"
                    );
                    // Bereits gemeldet; `Some(..)`-Zweige unten greifen nicht.
                    Some((Vec::new(), None, false))
                }
                WatchdogOutcome::TimedOut => {
                    abort_counts.note_timeout();
                    None
                }
            };
            match ex_result {
                // Der Ausflug zaehlt NUR, wenn seine erzwungene Abweichung
                // wirklich zustande kam. Faellt sie aus -- Vorzugs-Waechter
                // greift, oder `deviation_best_action` findet keinen Kandidaten
                // (weniger als zwei legale Aktionen, oder nach dem Ausschluss
                // des Suchzugs bleibt keine uebrig, par.9k) --, hat der Ausflug die
                // Abzweigstellung bloss greedy nachgespielt. Da die Hauptpartie
                // in den Weg-B-Klassen ebenfalls greedy laeuft, waere das eine
                // exakte DUBLETTE ihrer Fortsetzung: dieselben Zuege, dieselben
                // Wertziele, nur unter anderer `game_id`. Solche Kopien blaehen
                // den Korpus und taeuschen dem Value-Kopf Evidenz vor, die es
                // nicht gibt -- deshalb verworfen, mit Zeile im Log.
                Some((ex_steps, _, true)) if !ex_steps.is_empty() => {
                    eprintln!(
                        "[excursion] game_id={ex_gid} seed={excursion_seed} records={}",
                        ex_steps.len()
                    );
                    // Spiegelknopf: dasselbe Record-Feld wie die Hauptpartie.
                    let mut ex_steps = ex_steps;
                    // PREREG_targeted_branching.md par.7: `branch_kl` am
                    // Abzweig-Record (erster Record des Ausflugs), NUR bei
                    // aktivem KL-Knopf (`branch_kl` sonst `None`, kein Feld).
                    stamp_branch_kl(&mut ex_steps, branch_kl);
                    // K3 (par.9): Abzweigstelle der Hauptpartie auf jedem Record.
                    stamp_excursion_branch(&mut ex_steps, &gid, branch_site);
                    crate::tie_mirror::stamp_tie_mirrored(&mut ex_steps, tie_p, tie_mirrored);
                    append_game_progress(&progress_file, &ex_steps);
                    steps.extend(ex_steps);
                }
                Some((ex_steps, _, false)) if !ex_steps.is_empty() => {
                    eprintln!(
                        "[excursion] game_id={ex_gid} VERWORFEN: Abweichung kam nicht zustande                          (Vorzug oder zu wenige Aktionen), {} Records waeren eine Dublette                          der Hauptpartie",
                        ex_steps.len()
                    );
                }
                Some(_) => {}
                None => {
                    eprintln!(
                        "⚠️  [Watchdog] Ausflug {ex_gid} ueberschritt die harte {watchdog_deadline:?}-Deadline -- \
                         verworfen (verwaister Thread laeuft im Hintergrund weiter)."
                    );
                }
            }
        }
        // Blatt-Stichprobe (PREREG_entity_value_metric_validation.md par.7f
        // Stufe 2): NACH der Hauptpartie (und dem Ausflug), im selben rayon-
        // Faden. Je Blatt: Klon, Neumischung dessen, was KEIN Spieler kennt
        // (`reshuffle_hidden_world_for_excursion`, eigener Strom je Blatt),
        // dann dieselbe Partieform wie die Hauptpartie: dasselbe Netz, dieselbe
        // `search_config`, dieselben `base_sims`, `c_puct`, `add_root_noise`,
        // `deterministic`, PCR-Werte; `excursion_run = false` (KEINE erzwungene
        // Abweichung, anders als der Ausflug), kein Gegner, kein rtv-Label. Im
        // Ausspiel-Faden ist kein Sampler installiert: keine Rekursion.
        if leaf_k > 0 {
            match leaf_outcome.take() {
                None => {
                    eprintln!(
                        "⚠️  [leaf_sample] game_id={gid}: Hauptpartie ohne Reservoir (Panic oder \
                         Watchdog), ihre Blaetter sind verloren."
                    );
                }
                Some(outcome) => {
                    let source_completed = steps
                        .last()
                        .and_then(|r| r.get("completed"))
                        .and_then(|c| c.as_bool())
                        .unwrap_or(false);
                    let mut leaf_records: Vec<Value> = Vec::with_capacity(outcome.samples.len());
                    for (li, sample) in outcome.samples.iter().enumerate() {
                        let playout_seed = crate::net_mcts::derive_search_seed(
                            per_game_seed ^ LEAF_SAMPLE_SEED_DISTINGUISHER,
                            1 + li as u64,
                        );
                        let mk = |res: Option<([i32; 2], [i32; 2], Value, bool)>, why: Option<&str>| {
                            leaf_sample_record(
                                &gid,
                                li,
                                sample,
                                outcome.candidates_total,
                                outcome.searches_total,
                                source_completed,
                                playout_seed,
                                res,
                                why,
                            )
                        };
                        if let Some(why) = leaf_playout_skip_reason(&sample.state) {
                            leaf_records.push(mk(None, Some(why)));
                            continue;
                        }
                        let mut leaf_rng = StdRng::seed_from_u64(playout_seed);
                        let mut leaf_state = sample.state.clone();
                        reshuffle_hidden_world_for_excursion(&mut leaf_state, &mut leaf_rng);
                        leaf_state.log.clear();
                        let leaf_ids = leaf_state.scoring_tile_ids.clone();
                        let leaf_first = leaf_state.current_player;
                        let leaf_gid = format!("{gid}_leaf{li}");
                        let net_leaf_thread = std::sync::Arc::clone(&net_leaf);
                        let move_counter_leaf = Arc::clone(&move_counter);
                        let leaf_result = run_with_watchdog(watchdog_deadline, move || {
                            // Thread-lokales Setup wie beim Ausflug (frischer Faden).
                            crate::tie_mirror::set_game_tie_mirror(tie_mirrored);
                            let streuung_max = crate::net_mcts::scoring_scatter_max();
                            crate::net_mcts::set_game_shaping_weight(if streuung_max > 0.0 {
                                Some(crate::net_mcts::game_weight_from_seed(playout_seed, streuung_max))
                            } else {
                                None
                            });
                            crate::plate_builder::set_game_seed(Some(playout_seed));
                            let (records, _branch, _deviated) = play_net_self_play_game(
                                &net_leaf_thread,
                                base_sims,
                                c_puct,
                                leaf_ids,
                                ["Netz".to_string(), "Netz".to_string()],
                                leaf_first,
                                &leaf_gid,
                                &mut leaf_rng,
                                add_root_noise,
                                deterministic,
                                false, // record_rtv: nur der Ausgang wird gebraucht
                                Some(&move_counter_leaf),
                                pcr_full_prob,
                                pcr_cheap_sims,
                                playout_seed,
                                Some(leaf_state),
                                search_config,
                                false, // excursion_run: Partieform der Hauptpartie
                            );
                            playout_outcome(&records)
                        });
                        let rec = match leaf_result {
                            WatchdogOutcome::Done(Some(res)) => mk(Some(res), None),
                            WatchdogOutcome::Done(None) => mk(None, Some("playout_without_records")),
                            WatchdogOutcome::Panicked(msg) => {
                                abort_counts.note_panic();
                                eprintln!("⚠️  [leaf_sample] {gid} Blatt {li}: Panic im Ausspielen: {msg}");
                                mk(None, Some("playout_panic"))
                            }
                            WatchdogOutcome::TimedOut => {
                                abort_counts.note_timeout();
                                eprintln!(
                                    "⚠️  [leaf_sample] {gid} Blatt {li}: harte Deadline {watchdog_deadline:?} \
                                     ueberschritten (verwaister Thread laeuft weiter)."
                                );
                                mk(None, Some("playout_watchdog_timeout"))
                            }
                        };
                        leaf_records.push(rec);
                    }
                    eprintln!(
                        "[leaf_sample] game_id={gid} leaves={} candidates={} searches={}",
                        leaf_records.len(),
                        outcome.candidates_total,
                        outcome.searches_total
                    );
                    if let Ok(mut store) = leaf_store.lock() {
                        store.push((i, leaf_records));
                    }
                }
            }
        }
        steps
    };

    let pool = if num_threads == 0 {
        None
    } else {
        rayon::ThreadPoolBuilder::new().num_threads(num_threads).build().ok()
    };
    let mut all: Vec<Vec<Value>> = if num_threads == 0 {
        (0..n_games).into_par_iter().map(play).collect()
    } else {
        match &pool {
            Some(pool) => pool.install(|| (0..n_games).into_par_iter().map(play).collect()),
            None => (0..n_games).map(play).collect(),
        }
    };
    // par.10.15: vorgemerkte Lehrer-Suchen aller Partien gesammelt ausfuehren
    // (nur der Lehrer-Gewichtssatz ist jetzt heiss), dann einsetzen und erst
    // danach in die Wiederaufnahme-Datei schreiben.
    if defer_teacher {
        if let (Some(tn), Some(tc)) = (teacher_net.as_deref(), teacher_search_config) {
            let store = deferred_store.into_inner().unwrap_or_default();
            let jobs: Vec<(usize, usize, u64, bool, &TeacherJob)> = store
                .iter()
                .flat_map(|(gi, (seed, tie, list))| {
                    list.iter().enumerate().map(move |(j, job)| (*gi, j, *seed, *tie, job))
                })
                .collect();
            let streuung_max = crate::net_mcts::scoring_scatter_max();
            let resolve = |&(gi, j, seed, tie, job): &(usize, usize, u64, bool, &TeacherJob)| {
                // Dieselben faden-lokalen Partie-Einstellungen wie im Partie-Faden.
                crate::tie_mirror::set_game_tie_mirror(tie);
                crate::net_mcts::set_game_shaping_weight(if streuung_max > 0.0 {
                    Some(crate::net_mcts::game_weight_from_seed(seed, streuung_max))
                } else {
                    None
                });
                crate::plate_builder::set_game_seed(Some(seed));
                let t = TeacherConfig {
                    net: tn,
                    sims: teacher_sims_value,
                    search_config: tc,
                    c_puct,
                    add_root_noise,
                    deterministic,
                };
                let res = resolve_teacher_job(&t, job, seed);
                move_counter.fetch_add(1, Ordering::Relaxed);
                (gi, j, res)
            };
            let resolved: Vec<(usize, usize, TeacherResolution)> = match &pool {
                Some(pool) => pool.install(|| jobs.par_iter().map(resolve).collect()),
                None if num_threads == 0 => jobs.par_iter().map(resolve).collect(),
                None => jobs.iter().map(resolve).collect(),
            };
            let mut by_game: std::collections::HashMap<usize, std::collections::HashMap<usize, TeacherResolution>> =
                std::collections::HashMap::new();
            for (gi, j, res) in resolved {
                by_game.entry(gi).or_default().insert(j, res);
            }
            for (gi, steps) in all.iter_mut().enumerate() {
                if let Some(mut res_map) = by_game.remove(&gi) {
                    for rec in steps.iter_mut() {
                        if let Value::Object(m) = rec {
                            if let Some(j) = m.get(TEACHER_JOB_KEY).and_then(|v| v.as_u64()) {
                                match res_map.remove(&(j as usize)) {
                                    Some(res) => apply_teacher_resolution(m, res),
                                    None => {
                                        m.remove(TEACHER_JOB_KEY);
                                    }
                                }
                            }
                        }
                    }
                }
                if !steps.is_empty() {
                    append_game_progress(&progress_file, steps);
                }
            }
        }
    }
    stop_heartbeat_reporter(hb_stop, hb_handle);
    // Review #23c: EINE Summenzeile je Aufruf, nur wenn etwas abgebrochen ist
    // (sonst bleibt stderr wie bisher). Bewusst KEIN Diagnose-Record im
    // Rueckgabe-Array: `self_play.py` filtert nur die ihm bekannten
    // Diagnose-Records heraus (`perspective_divergence_diagnostics`,
    // `batcher_diagnostics`), ein neuer wuerde als Pseudo-Partie gruppiert.
    // Der Weg ins Manifest braucht deshalb zuerst den Python-Konsumenten.
    if let Some(line) = abort_counts.summary_line(prefix) {
        eprintln!("{line}");
    }
    let mut flat: Vec<Value> = all.into_iter().flatten().collect();
    // Blatt-Stichprobe (par.7f Stufe 2): EIN Diagnose-Objekt mit allen
    // Blatt-Records des Aufrufs, nach Partie-Index sortiert (deterministisch
    // unabhaengig von der rayon-Reihenfolge). Nur bei k > 0; self_play.py
    // filtert es aus dem Partie-Strom und schreibt `data/leafsample/leafsample_*.pkl`.
    if leaf_k > 0 {
        let mut per_game = leaf_store.into_inner().unwrap_or_default();
        per_game.sort_by_key(|(gi, _)| *gi);
        let records: Vec<Value> = per_game.into_iter().flat_map(|(_, recs)| recs).collect();
        flat.push(json!({
            "leaf_sample_records": true,
            "leaf_sample_k": leaf_k,
            "records": records,
        }));
    }
    // Audit-Objekt anhaengen -- gleiches Muster wie `stage3_diagnostics`
    // weiter unten (arena.py/self_play.py lesen es separat aus, kein
    // Einfluss auf die Trainingsdaten-Auswertung).
    flat.push(json!({
        "perspective_divergence_diagnostics": true,
        "by_round": crate::net_mcts::perspective_divergence_snapshot(),
    }));
    // Verschraenkungs-Messung (PREREG_gpu_inference_path.md §19): "berichte den
    // TATSAECHLICH erreichten mittleren Batch" -- Knopf aus (Default) heisst
    // `lookup` findet nichts, dieses Objekt wird dann gar nicht angehaengt
    // (kein Einfluss auf Bestandsverhalten/Trainingsdaten-Auswertung, gleiche
    // additive Konvention wie `perspective_divergence_diagnostics` oben).
    if let Some(batcher) = crate::net_batcher::lookup(&net) {
        flat.push(json!({
            "batcher_diagnostics": true,
            "batches": batcher.stats.batches.load(Ordering::Relaxed),
            "rows": batcher.stats.rows.load(Ordering::Relaxed),
            "mean_batch": batcher.stats.mean_batch(),
            "max_batch_seen": batcher.stats.max_batch_seen.load(Ordering::Relaxed),
        }));
    }
    // Review #15: erst NACH dem Auslesen der Batcher-Statistik abmelden.
    crate::net_batcher::release_batcher_for(&net);
    if let Some(t) = &teacher_net {
        crate::net_batcher::release_batcher_for(t);
    }
    Ok(serde_json::to_string(&Value::Array(flat)).unwrap_or_else(|_| "[]".to_string()))
}

// ── Alpha-Beta-Minimax als guenstige Rollout-Fortsetzungspolitik ────────────
// Hintergrund (siehe evaluations/stage2_investigation.md, Stufe-3-Kalibrierung):
// Profiling zeigte 1,8 Mio. Blattauswertungen fuer nur 2 Spiele -- Feature-
// Extraktion, Netz-Forward-Pass und DFS-Solver je etwa gleich teuer (~31-35%),
// keiner davon dominant. Der PUCT-Sims-Ansatz braucht so viele Auswertungen,
// weil er fuer VERRAUSCHTE Blattwerte gebaut ist (viele Simulationen, um
// Rauschen wegzumitteln) -- unser DFS-Blatt ist aber EXAKT. Referenz
// (domwil.co.uk/posts/azul-ai): ein echtes Azul-KI-Projekt nutzt gar keine
// MCTS, sondern Alpha-Beta-Minimax mit Zugsortierung + einer guenstigen
// statischen "Score, wenn die Runde JETZT endet"-Bewertung (identisch zu
// unserem `player_total`/DFS-Solver) -- 42-54x weniger besuchte Knoten als
// reines Minimax. Hier als guenstigere Fortsetzungspolitik NUR fuer Stufe-3-
// Rollouts prototypisiert (NICHT fuer Stufe 1 selbst, das bleibt PUCT).

#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod stack_draw_depth_probe;
#[cfg(test)]
mod stack_draw_depth_columns;
#[cfg(test)]
mod stack_draw_reservation_check;
#[cfg(test)]
mod return_order_tests;
#[cfg(test)]
mod return_order_random_tests;
#[cfg(test)]
mod start_slot_tests;
#[cfg(test)]
mod review_2026_09_26_tests;
#[cfg(test)]
mod dome_dice_tests;
#[cfg(test)]
mod tau_tiebreak_tests;
#[cfg(test)]
mod dagger_teacher_tests;
#[cfg(test)]
mod s1_tiling_tests;
#[cfg(test)]
mod state_exact_fields_tests;
#[cfg(test)]
mod s2_tiling_tests;
#[cfg(test)]
mod sr5_tests;
#[cfg(test)]
mod tiling_config_step_tests;
