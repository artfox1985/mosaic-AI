//! Mosaic-AI Rust-Kern (Engine + MCTS + Self-Play), via PyO3 nach Python exportiert.
//!
//! Stand: Toolchain-Gerüst. Vorerst nur Smoke-Test-Funktionen; Engine/MCTS/Self-Play
//! folgen schrittweise (siehe Plan: Phase 2–4).

// `engine_config_json` ist ein einziges `json!`-Literal mit rund 80 Feldern; seit den
// Knoepfen vom 2026-09-12 (round_estimate, Rueckgabe-Reihenfolge) reisst es das Default-
// Rekursionslimit (128) der Makro-Expansion. Das Attribut ist die vom Compiler empfohlene
// Loesung und aendert nichts am erzeugten Code. 512 seit den DAgger-Knoepfen
// (2026-11-30); der Wert bleibt nach deren Rueckbau (2026-12-19) unveraendert, nicht neu gemessen.
#![recursion_limit = "512"]

use pyo3::prelude::*;
use serde_json::json;

// Reiner Rust-Kern (PyO3-frei, mit `cargo test` testbar).
/// Gebuendelte Umgebung fuer PPO (PREREG_ppo_entity_training.md par.3 Punkt 1).
pub mod board;
pub mod chip_memory;
pub mod chip_policy;
pub mod chip_stage;
pub mod dome;
pub mod entity_infer;
pub mod entity_row_info;
pub mod envelope;
pub mod execution;
pub mod factory;
pub mod feature_formula;
pub mod features;
pub mod game;
/// hv3-Bewertung: das hv2-Rezept auf dem heutigen Motor (Port aus dem mit
/// Commit 65b48af entfernten `heuristic_v2.rs`).
pub mod heuristic_v3;
pub mod input_rescale;
pub mod knob_registry;
pub mod margin_booked;
pub mod mcts;
pub mod moves;
pub mod net;
pub mod net_batcher;
pub mod net_mcts;
// Weg B (PREREG_gpu_inference_path.md §11, `net.rs::eval_batch`-Rangfolge):
// nur compiliert, wenn `ort` als optionale Abhaengigkeit ueber dieses
// Feature aktiv ist (siehe `Cargo.toml`) -- ein Bau ohne das Feature (jeder
// heutige Wheel-Bau) sieht dieses Modul ueberhaupt nicht.
#[cfg(feature = "ort_cuda_probe")]
pub mod net_ort;
pub mod pending_stage;
pub mod plate_builder;
/// hv3-Routing: die Dreiecks-Huelle als Zielzellenkarte (Port der hv2-Teile,
/// die mit Commit 65b48af aus `plate_builder.rs` entfernt wurden).
pub mod plate_builder_v3;
pub mod profiling;
pub mod color_supply;
pub mod provocation;
pub mod py;
pub mod referee;
pub mod round5;
pub mod seed_streams;
pub mod shaping;
pub mod round_end;
pub mod round_transition;
pub mod round_transition_deep;
pub mod round_transition_resample;
pub mod scoring;
pub mod search_common;
pub mod self_play;
pub mod serialize;
#[cfg(test)]
mod stack_stop_tests;
pub mod column_build;
pub mod state;
pub mod supply;
pub mod supply_demand;
mod perspective_invariance;
pub mod tie_mirror;
pub mod tiling_enumeration;
pub mod tiling_search;
pub mod tiling_solver;
pub mod tile;
pub mod validation;

/// Version des Rust-Kerns (CARGO_PKG_VERSION) — für den Import-Smoke-Test.
#[pyfunction]
fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Trivialer Round-Trip-Test: prüft, dass Python ↔ Rust Argumente/Rückgaben durchreicht.
#[pyfunction]
fn ping(x: i64) -> i64 {
    x + 1
}

/// Self-Play-Datengeneration (MCTS-Modus) komplett in Rust.
///
/// Spielt `n_games` Partien rayon-parallel (GIL freigegeben) und liefert ALLE
/// Step-Records flach als JSON-Array-String zurück (Python: `json.loads`).
/// `num_threads=0` nutzt alle Kerne. Jeder Step folgt dem `self_play.py`-Format.
/// `progress_path`/`heartbeat_path` (Task #71, optional): siehe
/// `self_play::run_self_play`-Dokumentation -- Einzelspiel-Flush (JSONL, eine
/// Zeile je fertigem Spiel) + periodischer Zug-/Spiel-Herzschlag für den
/// Chunk-Supervisor in `self_play.py`.
/// `heuristik_variante` (2026-09-12, hv3-Port): NICHT kosmetisch. Dieser
/// Einstieg ist der `--mode mcts`-Pfad OHNE Label-Netz, und bis hierher nahm
/// er die Variante gar nicht entgegen -- ein `--heuristik-variante hv3` ohne
/// `--model` haette still ein hv1-Korpus erzeugt. Genau diese Bauform hat am
/// 2026-08-26 einen falschen Befund produziert (Flag vergessen, Default hv1,
/// Korpus bitgleich). Unbekannte Werte werden ABGEWIESEN.
#[pyfunction]
#[pyo3(signature = (n_games, base_sims=300, c=0.3, seed=None, num_threads=0, prefix="vrust".to_string(), progress_path=None, heartbeat_path=None, heuristik_variante="hv1".to_string()))]
#[allow(clippy::too_many_arguments)]
fn self_play_games(
    py: Python<'_>,
    n_games: usize,
    base_sims: u32,
    c: f64,
    seed: Option<u64>,
    num_threads: usize,
    prefix: String,
    progress_path: Option<String>,
    heartbeat_path: Option<String>,
    heuristik_variante: String, // konvention-ok: Schluesselwort-Name der pyo3-Signatur (Protokoll, siehe self_play.py)
) -> PyResult<String> {
    let seed = seed.unwrap_or_else(rand::random);
    let variant = resolve_heuristic_variant(&heuristik_variante)?;
    Ok(py.detach(move || {
        crate::self_play::run_self_play_with_variant(
            n_games, base_sims, c, seed, num_threads, &prefix,
            progress_path.as_deref(), heartbeat_path.as_deref(), variant,
        )
    }))
}

/// EINE Aufloesung des Spec-/CLI-Variantennamens fuer beide Self-Play-
/// Einstiege. Zwei Kopien derselben Namensliste waeren zwei Wahrheiten.
///
/// Gueltig: `hv1` (Elo-Anker) und `hv3` (das hv2-Rezept auf dem HEUTIGEN
/// Motor, `heuristic_v3.rs` + `plate_builder_v3.rs`, also MIT dem
/// Phantom-Abzug A2). `hv2` selbst bleibt abgewiesen -- das Artefakt
/// models/frozen_heuristics/hv2_generator ist die einzige hv2-Quelle und
/// laeuft auf seinem mitgelieferten Wheel.
fn resolve_heuristic_variant(name: &str) -> PyResult<crate::mcts::HeuristicVariant> {
    let lower = name.to_ascii_lowercase();
    if let Some(v) = crate::mcts::HeuristicVariant::from_name(&lower) {
        return Ok(v);
    }
    // UMBENENNUNG 2026-08-28: die Alt-Namen sind hier KEIN Sonderfall,
    // sondern ein harter Fehler MIT Hinweis -- die einzige Stelle, die noch
    // beide Dialekte kennt, ist der Treiber an der Grenze zu einem alten
    // Artefakt-Wheel (tools/frozen_name_dialect.py).
    let hint = match lower.as_str() {
        "v1" => " Das ist der Name VOR der Umbenennung am 2026-08-28; er heisst jetzt 'hv1'.",
        "v2huelle" | "hv2" => {
            " hv2 wurde am 2026-08-26 aus dem Quellstand entfernt              (PREREG_heuristic_v2_long_rows.md par.19); die damit erzeugten Korpora liegen              unveraendert in data/, und das Erzeuger-Artefakt laeuft auf seinem              mitgelieferten Wheel weiter. Auf dem HEUTIGEN Motor heisst dasselbe Rezept              'hv3' -- mit Phantom-Abzug A2, also NICHT zugbgleich."
        }
        _ => "",
    };
    Err(pyo3::exceptions::PyValueError::new_err(format!(
        "heuristik_variante {name:?} ist in diesem Build nicht spielbar -- erlaubt: hv1, hv3.{hint}"
    )))
}

/// Wie `self_play_games`, aber zusätzlich mit `round_transition_value`-
/// Labels aus einem geladenen Netz (siehe `self_play::play_one_game`s
/// `net`-Parameter): Spielentscheidungen bleiben VOLLSTÄNDIG heuristisch,
/// nur die vier Rundenübergänge werden zusätzlich per Netz-Chance-Node-
/// Sampling (`round_transition.rs`/`round_transition_deep.rs`) bewertet --
/// lässt den Value-Head vom rauschärmeren Ziel profitieren, ohne dass das
/// Netz je eine Spielentscheidung trifft. `progress_path`/`heartbeat_path`:
/// siehe `self_play_games` (Task #71). `record_rtv` (Task #85, rtv-Ablation
/// Phase 2): Default `false` -- das teure `round_transition_value`-Sampling
/// (~81% der Self-Play-Kosten, Task #80/#81) ist damit standardmässig AUS,
/// per `self_play.py --rtv` reaktivierbar. `bootstrap_value` bleibt davon
/// unberührt.
#[pyfunction]
#[pyo3(signature = (model_path, n_games, base_sims=300, c=0.3, seed=None, num_threads=0, prefix="vrust_netlabel".to_string(), record_rtv=false, progress_path=None, heartbeat_path=None, heuristik_variante="hv1".to_string()))]
#[allow(clippy::too_many_arguments)]
fn self_play_games_with_net_labels(
    py: Python<'_>,
    model_path: String,
    n_games: usize,
    base_sims: u32,
    c: f64,
    seed: Option<u64>,
    num_threads: usize,
    prefix: String,
    record_rtv: bool,
    progress_path: Option<String>,
    heartbeat_path: Option<String>,
    heuristik_variante: String,
) -> PyResult<String> {
    let seed = seed.unwrap_or_else(rand::random);
    // Der Parameter bleibt, obwohl nur noch ein Wert gueltig ist: der
    // Kampagnen-Aufruf (`self_play.py --heuristik-variante`) traegt ihn, und
    // ein still ignoriertes Argument ist genau die Bauform, an der am
    // 2026-08-26 ein falscher Befund entstanden ist (Flag vergessen, Default
    // hv1, Korpus bitgleich). Unbekannte Werte werden ABGEWIESEN.
    //
    // UMBENENNUNG 2026-08-28: die Variante heisst `hv1` (vorher `v1`), passend
    // zum Korpus-Tag `selfplay_hv2_*` und zur Konvention "h = Heuristik". Der
    // Alt-Name ist hier KEIN Sonderfall mehr, sondern ein harter Fehler mit
    // Hinweis -- die einzige Stelle, die noch beide Dialekte kennt, ist der
    // Treiber an der Grenze zu einem alten Artefakt-Wheel
    // (tools/frozen_name_dialect.py).
    //
    // Seit 2026-09-12 ist `hv3` der zweite gueltige Wert: das hv2-Rezept auf
    // dem HEUTIGEN Motor (`heuristic_v3.rs` + `plate_builder_v3.rs`), also mit
    // dem Phantom-Abzug A2. Die Namensliste steht an EINER Stelle
    // ([`resolve_heuristic_variant`]) -- zwei Kopien waeren zwei Wahrheiten.
    let variant = resolve_heuristic_variant(&heuristik_variante)?;
    py.detach(move || {
        crate::self_play::run_self_play_with_net_labels_with_variant(
            &model_path, n_games, base_sims, c, seed, num_threads, &prefix, record_rtv,
            progress_path.as_deref(), heartbeat_path.as_deref(), variant,
        )
    })
    .map_err(pyo3::exceptions::PyValueError::new_err)
}

/// Arena-Match (Heuristik-MCTS vs. Heuristik-MCTS) komplett in Rust.
///
/// Spielt `n_games` Partien rayon-parallel (GIL freigegeben): Brett 0 nutzt
/// `sims_a`, Brett 1 `sims_b`; Startspieler alternierend. Gibt ein geordnetes
/// JSON-Array `[{scores, winner, steps, total_floor, floor_per_round}, …]`
/// zurück (Elo/Statistik rechnet Python). `num_threads=0` = alle Kerne.
/// `log_games` (Default `false`, 2026-09-12, `PREREG_start_dome_choice.md`
/// par.4): haengt je Partie `log`/`names`/`game_seed` an -- dieselbe
/// Zusatzausgabe wie bei `net_arena_match`, noetig fuer volle Spalten und
/// volle Reihen. Bei `false` byte-identisch zum Bestand.
#[pyfunction]
#[pyo3(signature = (sims_a, sims_b, n_games, seed=None, num_threads=0, c=0.3, log_games=false))]
fn arena_match(
    py: Python<'_>,
    sims_a: u32,
    sims_b: u32,
    n_games: usize,
    seed: Option<u64>,
    num_threads: usize,
    c: f64,
    log_games: bool,
) -> String {
    let seed = seed.unwrap_or_else(rand::random);
    py.detach(move || {
        crate::self_play::run_arena_match(sims_a, sims_b, n_games, seed, num_threads, c, log_games)
    })
}

/// Geschwister-Ranking-Diagnose (siehe `self_play::sibling_ranking_diagnostic`
/// fuer die volle Begruendung): Kendall-Tau zwischen trainiertem Netz-Value
/// und exaktem DFS-Solver ueber Geschwister-Nachfolgezustaende, aggregiert
/// nach Runde 1/2. Gibt JSON `{"round_1": {...}, "round_2": {...}}` zurueck.
#[pyfunction]
#[pyo3(signature = (model_path, n_states_per_round=100, max_children=20, walk_sims=80, seed=None))]
fn sibling_ranking_diagnostic(
    py: Python<'_>,
    model_path: String,
    n_states_per_round: usize,
    max_children: usize,
    walk_sims: u32,
    seed: Option<u64>,
) -> PyResult<String> {
    let seed = seed.unwrap_or_else(rand::random);
    py.detach(move || {
        crate::self_play::sibling_ranking_diagnostic(&model_path, n_states_per_round, max_children, walk_sims, seed)
    })
    .map_err(pyo3::exceptions::PyValueError::new_err)
}

/// Bindungs-Check fuer Fund 6 (siehe `self_play::draw_stack_peek_impact_
/// diagnostic`): Peek-Haeufigkeit + Netz-Wertspanne ueber alle moeglichen
/// Plattenidentitaeten, aggregiert nach Runde.
#[pyfunction]
#[pyo3(signature = (model_path, n_games=30, walk_sims=80, seed=None))]
fn draw_stack_peek_impact_diagnostic(
    py: Python<'_>,
    model_path: String,
    n_games: usize,
    walk_sims: u32,
    seed: Option<u64>,
) -> PyResult<String> {
    let seed = seed.unwrap_or_else(rand::random);
    py.detach(move || crate::self_play::draw_stack_peek_impact_diagnostic(&model_path, n_games, walk_sims, seed))
        .map_err(pyo3::exceptions::PyValueError::new_err)
}

/// Noise-Floor-Test für eine beliebige Runde (siehe
/// `self_play::value_noise_floor_diagnostic`, `evaluations/value head
/// tests.txt` Punkt 1): braucht KEIN Netz -- reine Heuristik-Rollout-
/// Varianzzerlegung des Value-Ziels selbst. `target_round` wählt die Runde
/// (Standard 1, auch 2/3 für die Runde-für-Runde-Einordnung sinnvoll).
#[pyfunction]
#[pyo3(signature = (n_states=300, k_rollouts=10, walk_sims=80, rollout_sims=60, target_round=1, seed=None))]
#[allow(clippy::too_many_arguments)]
fn value_noise_floor_diagnostic(
    py: Python<'_>,
    n_states: usize,
    k_rollouts: usize,
    walk_sims: u32,
    rollout_sims: u32,
    target_round: u32,
    seed: Option<u64>,
) -> PyResult<String> {
    let seed = seed.unwrap_or_else(rand::random);
    py.detach(move || {
        crate::self_play::value_noise_floor_diagnostic(
            n_states,
            k_rollouts,
            walk_sims,
            rollout_sims,
            target_round,
            seed,
        )
    })
    .map_err(pyo3::exceptions::PyValueError::new_err)
}

/// PREREG_agent_encapsulation.md par.3/par.4/par.6a (Welle 1, Pilot):
/// loest den optionalen `spec`-Pfad (JSON-Datei, Schema
/// `{"implicit_minimax_alpha": <Zahl>}`, `models/<name>.spec.json`) zu einer
/// `SearchConfig` auf. `None` -> `SearchConfig::from_env()`
/// (Bestandsverhalten, byte-identisch). Unbekannte Felder/fehlende Datei/
/// fehlendes Feld sind ein harter Fehler (siehe `SearchConfig::from_spec_file`).
pub(crate) fn resolve_search_config(spec: Option<String>) -> PyResult<crate::net_mcts::SearchConfig> {
    match spec {
        None => Ok(crate::net_mcts::SearchConfig::from_env()),
        Some(path) => {
            crate::net_mcts::SearchConfig::from_spec_file(&path).map_err(pyo3::exceptions::PyValueError::new_err)
        }
    }
}

/// Arena-Match Netz vs. Heuristik-MCTS (Netz auf Brett 0). Lädt das ONNX-Netz
/// einmal, spielt `n_games` (Startspieler alternierend) und gibt ein JSON-Array
/// `[{scores:[netz,heur], winner, steps, total_floor, floor_per_round}]` zurück.
/// `log_games` (Default `false`, 2026-08-11): haengt je Partie `game_seed`/
/// `first_player`/`names`/`log` an -- `log` ist die vollstaendige
/// `GameState::log`-Zeilenliste (identischer Wortlaut wie die Server-Logs
/// `static/log/game_*.log`, siehe `state.rs::log_event`/`execution.rs`/
/// `game.rs`/`round_end.rs` -- dieselben Funktionen erzeugen beide). Reine
/// Zusatzausgabe (kein neuer Suchpfad, kein RNG-Verbrauch): bei `false`
/// bleibt das Ergebnis wie zuvor.
/// `seeds` (Plattenkopf-Versuch, `PREREG_plate_head.md`, 2026-08-11): siehe
/// `self_play::run_net_arena_match`-Dokumentation -- gesetzt, spielt Partie
/// `i` exakt `seeds[i]` (statt der abgeleiteten Formel) und `n_games` folgt
/// der Listenlänge. `None` (Default) = Bestandsverhalten, byte-identisch.
/// `spec` (PREREG_agent_encapsulation.md par.3/par.4, Welle 1): optionaler
/// Pfad zu einer Such-Spec-Datei (`models/<name>.spec.json`) NUR fuer die
/// Netz-Seite -- die Heuristik-Seite bleibt spec-frei (par.6a Entscheid 3,
/// Anker eingefroren). `None` (Default) = `SearchConfig::from_env()`,
/// byte-identisches Bestandsverhalten.
#[pyfunction]
#[pyo3(signature = (model_path, net_sims=100, heur_sims=100, n_games=50, seed=None, num_threads=1, c=0.3, c_puct=1.5, log_games=false, seeds=None, spec=None))]
#[allow(clippy::too_many_arguments)]
fn net_arena_match(
    py: Python<'_>,
    model_path: String,
    net_sims: u32,
    heur_sims: u32,
    n_games: usize,
    seed: Option<u64>,
    num_threads: usize,
    c: f64,
    c_puct: f64,
    log_games: bool,
    seeds: Option<Vec<u64>>,
    spec: Option<String>,
) -> PyResult<String> {
    let seed = seed.unwrap_or_else(rand::random);
    let search_config = resolve_search_config(spec)?;
    py.detach(move || {
        crate::self_play::run_net_arena_match(
            &model_path, net_sims, heur_sims, n_games, seed, num_threads, c, c_puct, log_games, seeds,
            search_config,
        )
    })
    .map_err(pyo3::exceptions::PyValueError::new_err)
}

/// Arena-Match Netz A (Brett 0) vs. Netz B (Brett 1). Lädt beide ONNX-Netze,
/// spielt `n_games` (Startspieler alternierend) und gibt ein JSON-Array
/// `[{scores:[A,B], winner, steps, total_floor, floor_per_round}]` zurück.
/// `log_games` (Default `false`, 2026-08-11): siehe `net_arena_match`-
/// Dokumentation -- identisches Zusatzfeld-Set, derselbe Spielpfad-Typ.
/// `seeds`: siehe `net_arena_match`-Dokumentation, identisches Muster (nutzt
/// denselben Seed-Ableitungspfad wie dort, siehe
/// `self_play::run_net_vs_net_arena`-Dokumentation).
/// `spec_a`/`spec_b` (PREREG_agent_encapsulation.md par.3/par.4, Welle 1,
/// PILOT): optionale Pfade zu Such-Spec-Dateien (`models/<name>.spec.json`),
/// UNABHAENGIG je Seite -- genau der Messnutzen, den der bisherige
/// prozessweite `MOSAIC_IMPLICIT_MINIMAX_A`-OnceLock nicht liefern konnte
/// (par.1 Anlass 2): Champion (eingefroren) gegen Champion+alpha im SELBEN
/// Prozess, NETZ-GEGEN-NETZ. `None` je Seite = `SearchConfig::from_env()`,
/// byte-identisches Bestandsverhalten.
#[pyfunction]
#[pyo3(signature = (model_a, model_b, sims_a=200, sims_b=200, n_games=50, seed=None, num_threads=1, c_puct_a=1.5, c_puct_b=1.5, log_games=false, seeds=None, spec_a=None, spec_b=None))]
#[allow(clippy::too_many_arguments)]
fn net_vs_net_arena_match(
    py: Python<'_>,
    model_a: String,
    model_b: String,
    sims_a: u32,
    sims_b: u32,
    n_games: usize,
    seed: Option<u64>,
    num_threads: usize,
    c_puct_a: f64,
    c_puct_b: f64,
    log_games: bool,
    seeds: Option<Vec<u64>>,
    spec_a: Option<String>,
    spec_b: Option<String>,
) -> PyResult<String> {
    let seed = seed.unwrap_or_else(rand::random);
    let search_config_a = resolve_search_config(spec_a)?;
    let search_config_b = resolve_search_config(spec_b)?;
    py.detach(move || {
        crate::self_play::run_net_vs_net_arena(
            &model_a, &model_b, sims_a, sims_b, n_games, seed, num_threads, c_puct_a, c_puct_b, log_games, seeds,
            search_config_a, search_config_b,
        )
    })
    .map_err(pyo3::exceptions::PyValueError::new_err)
}

/// K8b (`PREREG_entity_value_metric_validation.md` par.6): spielt EINE gespeicherte
/// Drafting-Stellung mit gesetztem ersten Zug je Eintrag in `seeds` zu Ende; der
/// feste dritte Spieler (`model_path` plus `spec`, `sims`) zieht beide Seiten.
/// Rueckgabe-JSON und Annahmen: `self_play::run_net_playouts_from_state`.
/// `first_action_json` ist das Aktions-Dict, wie es `FrozenWorkerEngine.choose`
/// unter `action` liefert. `num_threads`: wie die Arena (0 = alle Kerne, 1 =
/// sequenziell, n = eigener Pool). Rein additiv, kein Bestandspfad beruehrt.
#[pyfunction]
#[pyo3(signature = (state_json, first_action_json, model_path, sims, c_puct, seeds, spec=None, num_threads=1, log_games=false))]
#[allow(clippy::too_many_arguments)]
fn net_playouts_from_state_json(
    py: Python<'_>,
    state_json: String,
    first_action_json: String,
    model_path: String,
    sims: u32,
    c_puct: f64,
    seeds: Vec<u64>,
    spec: Option<String>,
    num_threads: usize,
    log_games: bool,
) -> PyResult<String> {
    let first_action: serde_json::Value = serde_json::from_str(&first_action_json)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("first_action_json: {e}")))?;
    let search_config = resolve_search_config(spec)?;
    py.detach(move || {
        crate::self_play::run_net_playouts_from_state(
            &state_json, &first_action, &model_path, sims, c_puct, &seeds, num_threads, log_games, search_config,
        )
    })
    .map_err(pyo3::exceptions::PyValueError::new_err)
}

/// Task #88 (Hybrid-Suche, kausaler Kopf-Test): Arena-Match Hybrid-Netz
/// (Priors/Moon-Order von `hybrid_policy`, Blattwert von `hybrid_value`) vs.
/// Einzel-Netz `plain_model`. `hybrid_board` (0 oder 1) waehlt, auf welchem
/// Brett die Hybrid-Suche steht -- fuer echten Brett-Tausch bei identischem
/// `seed` zwei Aufrufe mit vertauschtem `hybrid_board` UND vertauschten
/// sims/c_puct (Muster wie `tools/paired_gating.py`). `hybrid_policy`/
/// `hybrid_value` DÜRFEN identisch sein (Kontrollzelle, dann byte-identisch
/// zu `net_vs_net_arena_match`, siehe `self_play::run_net_vs_net_arena_hybrid`-
/// Kommentar). Gibt dasselbe JSON-Array-Format wie `net_vs_net_arena_match`
/// zurück (Aufrufer muss `hybrid_board` selbst mitfuehren, um `winner`
/// richtig zuzuordnen). Reines Diagnose-Werkzeug, kein Produktionspfad.
#[pyfunction]
#[pyo3(signature = (hybrid_policy, hybrid_value, plain_model, hybrid_board=0, sims_hybrid=200, sims_plain=200, n_games=50, seed=None, num_threads=1, c_puct_hybrid=1.5, c_puct_plain=1.5))]
#[allow(clippy::too_many_arguments)]
fn net_vs_net_arena_match_hybrid(
    py: Python<'_>,
    hybrid_policy: String,
    hybrid_value: String,
    plain_model: String,
    hybrid_board: usize,
    sims_hybrid: u32,
    sims_plain: u32,
    n_games: usize,
    seed: Option<u64>,
    num_threads: usize,
    c_puct_hybrid: f64,
    c_puct_plain: f64,
) -> PyResult<String> {
    let seed = seed.unwrap_or_else(rand::random);
    py.detach(move || {
        crate::self_play::run_net_vs_net_arena_hybrid(
            &hybrid_policy, &hybrid_value, &plain_model, hybrid_board, sims_hybrid, sims_plain, n_games,
            seed, num_threads, c_puct_hybrid, c_puct_plain,
        )
    })
    .map_err(pyo3::exceptions::PyValueError::new_err)
}

/// Netzgeführtes Self-Play (AlphaZero-Loop, Stufe 1: DFS-Blatt, saubere
/// Visit-Targets). Gibt alle Step-Records als JSON-Array zurück (Format wie
/// self_play_games). `num_threads=0` = alle Kerne. `progress_path`/
/// `heartbeat_path`: siehe `self_play_games` (Task #71) -- dies ist der Pfad
/// des `--mode network`-v12-Batches, daher die primäre Zielfunktion.
/// `record_rtv` (Task #85, rtv-Ablation Phase 2): Default `false` -- das
/// teure `round_transition_value`-Sampling (~81% der Self-Play-Kosten laut
/// Task #80/#81-Profiling) ist damit standardmässig AUS (erwarteter
/// Durchsatzgewinn ~3x), per `self_play.py --rtv` reaktivierbar. Begründet
/// durch die #84/#85-Gating-Evidenz (`evaluations/STATUS.md`): `v13_nortv_best`
/// (Training ohne rtv-Override) schlägt den vorherigen Champion `v12b_lr_best`
/// signifikant (171:129). `bootstrap_value` bleibt unabhängig davon erhalten.
/// `pcr_full_prob`/`pcr_cheap_sims` (Task #14, Playout-Cap-Randomization,
/// 2026-08-02): siehe `self_play.rs::play_net_self_play_game`-Dokumentation.
/// Default `pcr_full_prob=None` = AUS -- byte-identisch zum Vor-PCR-Verhalten
/// (kein neuer RNG-Verbrauch, kein neues JSON-Feld). `pcr_cheap_sims=150`
/// (KataGo-Groessenordnung fuer eine guenstige Suche) wirkt NUR, wenn
/// `pcr_full_prob` gesetzt ist.
/// `spec` (PREREG_agent_encapsulation.md par.3/par.4, Punkt 4, Welle 1):
/// optionaler Pfad zu einer Such-Spec-Datei, EIN Spec fuer beide Seiten
/// (beide Seiten SIND dasselbe Netz). `None` (Default) =
/// `SearchConfig::from_env()`, byte-identisches Bestandsverhalten.
#[pyfunction]
#[pyo3(signature = (model_path, n_games, base_sims=400, c_puct=1.5, seed=None, num_threads=0, prefix="netgen".to_string(), add_root_noise=true, deterministic=false, record_rtv=false, progress_path=None, heartbeat_path=None, pcr_full_prob=None, pcr_cheap_sims=150, seed_positions_path=None, seed_positions_offset=0, spec=None))]
#[allow(clippy::too_many_arguments)]
fn net_self_play_games(
    py: Python<'_>,
    model_path: String,
    n_games: usize,
    base_sims: u32,
    c_puct: f64,
    seed: Option<u64>,
    num_threads: usize,
    prefix: String,
    add_root_noise: bool,
    deterministic: bool,
    record_rtv: bool,
    progress_path: Option<String>,
    heartbeat_path: Option<String>,
    pcr_full_prob: Option<f64>,
    pcr_cheap_sims: u32,
    seed_positions_path: Option<String>,
    seed_positions_offset: usize,
    spec: Option<String>,
) -> PyResult<String> {
    let seed = seed.unwrap_or_else(rand::random);
    let search_config = resolve_search_config(spec)?;
    // Startpositions-Seeding (PREREG_start_position_seeding.md par.3):
    // JSONL-Datei hier lesen, Zeilen an run_net_self_play reichen (das
    // Parsen + die Fail-fast-Validierung passieren dort). None = Bestand.
    let seed_positions = match seed_positions_path {
        None => None,
        Some(p) => Some(
            std::fs::read_to_string(&p)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("{p}: {e}")))?
                .lines()
                .map(str::to_string)
                .collect::<Vec<_>>(),
        ),
    };
    py.detach(move || {
        crate::self_play::run_net_self_play(
            &model_path, n_games, base_sims, c_puct, seed, num_threads, &prefix, add_root_noise, deterministic,
            record_rtv, progress_path.as_deref(), heartbeat_path.as_deref(), pcr_full_prob, pcr_cheap_sims,
            seed_positions, seed_positions_offset, search_config,
        )
    })
    .map_err(pyo3::exceptions::PyValueError::new_err)
}

/// Arena-Match Stufe 3 (Brett 0, Top-K-Kandidaten + gemittelte Rollouts über
/// den Beutel-Zufall) vs. Stufe 1 (Brett 1, reine Netz-PUCT + DFS-Blatt),
/// dasselbe Netz. Siehe `evaluations/stage2_investigation.md`: Stufe 3
/// braucht keinen Value-Head, mittelt stattdessen explizit über künftige
/// Runden statt sie zu schätzen.
/// Defaults kalibriert aus gemessener Verzweigungsbreite/Zugzahl (siehe
/// evaluations/stage2_investigation.md, Stufe-3-Kalibrierung): top_k=2,
/// n_reps=3, horizon_rounds=2 (statt bis Spielende) haelt die Rollout-Kosten
/// gerade fuer teure Runde-1/2-Entscheidungen in einem praktikablen Rahmen.
/// `stage3_max_round=2`: Stufe 3 nur in Runde 1-2 einsetzen (dort zaehlt die
/// Mehrrunden-Frage am meisten), danach auf reine Stufe 1 zurueckfallen --
/// ein Besuchsanteil-/Q-Wert-basiertes "nur bei knappen Entscheidungen"-
/// Kriterium wurde gemessen und verworfen (bei 20-43 Kandidaten je Runde zu
/// verrauscht, siehe stage3_choose_action). `alphabeta_depth`/
/// `alphabeta_node_budget`: die Rollout-Fortsetzung nutzt jetzt Alpha-Beta-
/// Minimax mit Netz-Policy-Zugsortierung statt der vollen PUCT-Suche (Profiling
/// zeigte 1,8 Mio. Blattauswertungen fuer 2 Spiele, DFS-Solver/Netz/Features
/// je ~1/3 der Zeit -- Referenz domwil.co.uk/posts/azul-ai: Alpha-Beta mit
/// Zugsortierung braucht 42-54x weniger Knoten als reines Minimax, weil
/// unser DFS-Blatt EXAKT ist, nicht verrauscht wie ein Value-Netz).
#[pyfunction]
#[pyo3(signature = (model_path, n_games=50, sims1=200, stage3_shortlist_sims=100, stage3_rollout_sims=50, c_puct=1.5, top_k=2, n_reps=3, horizon_rounds=2, stage3_max_round=2, alphabeta_depth=2, alphabeta_node_budget=100, seed=None, num_threads=0))]
#[allow(clippy::too_many_arguments)]
fn stage3_vs_stage1_arena_match(
    py: Python<'_>,
    model_path: String,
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
    seed: Option<u64>,
    num_threads: usize,
) -> PyResult<String> {
    let seed = seed.unwrap_or_else(rand::random);
    py.detach(move || {
        crate::self_play::run_stage3_vs_stage1_arena(
            &model_path, n_games, sims1, stage3_shortlist_sims, stage3_rollout_sims, c_puct, top_k,
            n_reps, horizon_rounds, stage3_max_round, alphabeta_depth, alphabeta_node_budget, seed, num_threads,
        )
    })
    .map_err(pyo3::exceptions::PyValueError::new_err)
}

/// Diagnose (nur mit `--features clone_profiling` aussagekräftig, sonst
/// immer 0): setzt die Zeit-/Zaehler-Statistik aus `profiling.rs` zurueck --
/// vor einem zu profilierenden Testlauf aufrufen (siehe stage2_investigation.md).
#[pyfunction]
fn profiling_reset() {
    crate::profiling::reset_all();
    crate::self_play::ALPHABETA_CALLS.store(0, std::sync::atomic::Ordering::Relaxed);
    crate::self_play::ALPHABETA_NODE_VISITS.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// Liest die aktuelle Zeit-/Zaehler-Statistik aus `profiling.rs`: wie viel
/// Zeit ging in Feature-Extraktion, Netz-Forward-Pass, DFS-Solver-Aufrufe
/// (jeweils Aufrufe + Gesamt-Nanosekunden), plus GameState-Klon-Zaehler.
/// Nur mit `--features clone_profiling` aussagekraeftig.
#[pyfunction]
fn profiling_snapshot() -> String {
    json!({
        "features_count": crate::profiling::features_count(),
        "features_ns": crate::profiling::features_ns(),
        "net_eval_count": crate::profiling::net_eval_count(),
        "net_eval_ns": crate::profiling::net_eval_ns(),
        "dfs_eval_count": crate::profiling::dfs_eval_count(),
        "dfs_eval_ns": crate::profiling::dfs_eval_ns(),
        "gamestate_clone_count": crate::profiling::gamestate_clone_count(),
        "alphabeta_calls": crate::self_play::ALPHABETA_CALLS.load(std::sync::atomic::Ordering::Relaxed),
        "alphabeta_node_visits": crate::self_play::ALPHABETA_NODE_VISITS.load(std::sync::atomic::Ordering::Relaxed),
        // Task #80: Self-Play-Kostenprofil (Gumbel-Zugsuche vs. rtv- vs.
        // Bootstrap-Labels), siehe `play_net_self_play_game`.
        "gumbel_move_count": crate::profiling::gumbel_move_count(),
        "gumbel_move_ns": crate::profiling::gumbel_move_ns(),
        "rtv_count": crate::profiling::rtv_count(),
        "rtv_ns": crate::profiling::rtv_ns(),
        "bootstrap_count": crate::profiling::bootstrap_count(),
        "bootstrap_ns": crate::profiling::bootstrap_ns(),
        // Task #81: Netz-Eval-Anteil je Kategorie (Amdahl-Split fuer den
        // geplanten GPU-Batcher, Task #82) -- `*_net_eval_ns` ist die in der
        // jeweiligen Kategorie enthaltene Netz-Forward-Pass-Zeit (Teilmenge von
        // z.B. `gumbel_move_ns`), `*_net_eval_calls` die Aufrufzahl,
        // `*_net_eval_instances` Aufrufe x Batchgroesse (1 fuer `Net::eval`, 2
        // fuer `eval_pair`) -- ergibt die Evals/s-Nachfrage an den GPU-Batcher.
        "gumbel_net_eval_ns": crate::profiling::gumbel_net_eval_ns(),
        "gumbel_net_eval_calls": crate::profiling::gumbel_net_eval_calls(),
        "gumbel_net_eval_instances": crate::profiling::gumbel_net_eval_instances(),
        "rtv_net_eval_ns": crate::profiling::rtv_net_eval_ns(),
        "rtv_net_eval_calls": crate::profiling::rtv_net_eval_calls(),
        "rtv_net_eval_instances": crate::profiling::rtv_net_eval_instances(),
        "bootstrap_net_eval_ns": crate::profiling::bootstrap_net_eval_ns(),
        "bootstrap_net_eval_calls": crate::profiling::bootstrap_net_eval_calls(),
        "bootstrap_net_eval_instances": crate::profiling::bootstrap_net_eval_instances(),
    })
    .to_string()
}

/// Task #32 (`profiling.rs`-Modulkopf "Task #32", `evaluations/STATUS.md`
/// Abschnitt "Task #32"): setzt das env-gegatete Self-Play-Zeitprofil
/// zurück -- vor einem zu profilierenden `net_self_play_games`-Lauf
/// aufrufen (`MOSAIC_PROFILE_SELFPLAY=1` muss gesetzt sein, sonst bleibt
/// ohnehin alles bei 0). UNABHÄNGIG von `profiling_reset`/`reset_all` oben
/// (andere Zähler, anderes Gate -- Env statt `clone_profiling`-Feature).
#[pyfunction]
fn selfplay_profile_reset() {
    crate::profiling::selfplay_profile::reset();
}

/// Liest den aktuellen Self-Play-Zeitprofil-Snapshot (Task #32) als JSON:
/// alle fünf Basiskategorien (`net_inference`, `round5_alphabeta`,
/// `tiling_solver`, `bootstrap_value`, `total_selfplay`) in Nanosekunden +
/// Aufrufzahl + Prozentanteil an `total_selfplay_ns`, PLUS die drei
/// Überschneidungs-Zusatzzähler und die daraus vorgerechneten
/// überschneidungsfreien Restgrößen `round5_bookkeeping_ns`/
/// `bootstrap_nonnet_ns` -- siehe `profiling.rs::selfplay_profile`-
/// Modulkopf-Doku für die vollständige Kategorisierungs-Regel. Bleibt bei
/// `MOSAIC_PROFILE_SELFPLAY` nicht gesetzt komplett bei 0 (`"enabled":
/// false` im Snapshot zeigt das an).
#[pyfunction]
fn selfplay_profile_json() -> String {
    crate::profiling::selfplay_profile::snapshot_json()
}

/// Eigene Entity-Inferenz gegen tract (2026-11-30, `entity_infer.rs`):
/// Paritaet und Durchsatz auf vorgegebenen Merkmalszeilen.
///
/// `features`: `n_rows` zusammenhaengende Merkmalspuffer (Planes-Teil mit
/// `NUM_PLANES_VALUES` Werten, dann der Flach-Teil), wie `Net::eval` sie
/// erwartet. Paritaet: jede Zeile einzeln (Batch 1) und in Bloecken zu 32,
/// max. absolute Abweichung je Kopf. Durchsatz: je Batchgroesse in
/// `batch_sizes` mindestens `min_seconds` Wanduhr je Pfad, einthreadig,
/// Zeilen zyklisch. Rueckgabe JSON. Laedt das Netz mit erzwungener nativer
/// Inferenz (`Net::load_auto_forcing_native`), unabhaengig von `MOSAIC_ENTITY_NATIVE`.
#[pyfunction]
#[pyo3(signature = (model_path, features, n_rows, batch_sizes, min_seconds=2.0))]
fn entity_infer_compare_json(
    py: Python<'_>,
    model_path: String,
    features: Vec<f32>,
    n_rows: usize,
    batch_sizes: Vec<usize>,
    min_seconds: f64,
) -> PyResult<String> {
    use pyo3::exceptions::PyValueError;
    let net = crate::net::Net::load_auto_forcing_native(&model_path).map_err(|e| PyValueError::new_err(e.to_string()))?;
    let len = net.input_size().max(crate::features::NUM_PLANES_VALUES + crate::features::INPUT_SIZE);
    if n_rows == 0 || features.len() != n_rows * len {
        return Err(PyValueError::new_err(format!(
            "features: {} Werte, erwartet n_rows * {len} = {}",
            features.len(),
            n_rows * len
        )));
    }
    py.detach(move || {
        let rows: Vec<&[f32]> = features.chunks_exact(len).collect();
        let nat = net.native().expect("erzwungen nativ");
        // Paritaet je Kopf.
        let mut worst = [0.0f64; 4];
        let mut sum_abs = [0.0f64; 4];
        let mut count = [0u64; 4];
        let mut accumulate = |want: &crate::net::ExRow, got: &crate::net::ExRow| {
            for (h, (u, v)) in [(&want.0, &got.0), (&want.1, &got.1), (&want.3, &got.3), (&want.4, &got.4)]
                .into_iter()
                .enumerate()
            {
                for (p, q) in u.iter().zip(v.iter()) {
                    let d = (*p as f64 - *q as f64).abs();
                    worst[h] = if d.is_nan() { f64::INFINITY } else { worst[h].max(d) };
                    sum_abs[h] += d;
                    count[h] += 1;
                }
            }
        };
        for r in &rows {
            let want = net.eval_batch_ex_tract(&[r]).map_err(|e| e.to_string())?.remove(0);
            let got = net.eval_batch_ex(&[r]).map_err(|e| e.to_string())?.remove(0);
            accumulate(&want, &got);
        }
        let mut worst_b32 = 0.0f32;
        for chunk in rows.chunks(32) {
            let want = net.eval_batch_ex_tract(chunk).map_err(|e| e.to_string())?;
            let got = net.eval_batch_ex(chunk).map_err(|e| e.to_string())?;
            worst_b32 = worst_b32.max(crate::net::max_abs_diff_rows(&want, &got));
        }
        let names = ["policy_logits", "value", "points", "opp_points"];
        let parity: serde_json::Map<String, serde_json::Value> = names
            .iter()
            .enumerate()
            .map(|(h, n)| {
                (
                    n.to_string(),
                    serde_json::json!({
                        "max_abs": worst[h],
                        "mean_abs": if count[h] > 0 { sum_abs[h] / count[h] as f64 } else { 0.0 },
                        "n_values": count[h],
                    }),
                )
            })
            .collect();
        // Durchsatz.
        let mut bench = Vec::new();
        for &b in &batch_sizes {
            if b == 0 || b > crate::net::EVAL_BATCH_MAX_N {
                continue;
            }
            let mut res = serde_json::Map::new();
            for path_name in ["tract", "native"] {
                let start = std::time::Instant::now();
                let mut evals = 0usize;
                let mut i = 0usize;
                let mut calls = 0usize;
                let mut batch: Vec<&[f32]> = Vec::with_capacity(b);
                while start.elapsed().as_secs_f64() < min_seconds || calls < 3 {
                    batch.clear();
                    for _ in 0..b {
                        batch.push(rows[i % rows.len()]);
                        i += 1;
                    }
                    if path_name == "tract" {
                        net.eval_batch_ex_tract(&batch).map_err(|e| e.to_string())?;
                    } else {
                        let _ = crate::net::native_rows_for(nat, net.layout(), &batch).map_err(|e| e.to_string())?;
                    }
                    evals += b;
                    calls += 1;
                }
                let secs = start.elapsed().as_secs_f64();
                res.insert(
                    path_name.to_string(),
                    serde_json::json!({
                        "evals_per_s": evals as f64 / secs,
                        "us_per_eval": secs * 1e6 / evals as f64,
                        "calls": calls,
                        "seconds": secs,
                    }),
                );
            }
            bench.push(serde_json::json!({"batch": b, "paths": res}));
        }
        Ok::<String, String>(
            serde_json::json!({
                "model": model_path,
                "native": nat.describe(),
                "n_rows": n_rows,
                "parity_batch1": parity,
                "parity_batch32_max_abs": worst_b32,
                "bench_single_thread": bench,
            })
            .to_string(),
        )
    })
    .map_err(PyValueError::new_err)
}

/// Ast M, Stufe M2 (`PREREG_entity_value_target.md`): native Entity-Ausgaben je Zeile,
/// inklusive der Wertgroessen des Margin-Kopfs, fuer die Paritaet gegen PyTorch
/// (`tools/probes/entity_native_margin_parity.py`). Laedt mit erzwungener nativer
/// Inferenz (`Net::load_auto_forcing_native`, mit Lade-Selbstpruefung gegen tract).
/// `features` wie bei [`entity_infer_compare_json`]. Rueckgabe JSON: `native` (Beschreibung),
/// `rows` je Zeile `policy`, `value`, `points`, `opp_points` (oder null), `margin` (null oder
/// `value_p`, `value_eu`, `value_p_main`, `value_eu_main`, `round_block`) und `tract_value`
/// (derselbe Ausgang `value` aus tract, Batch 1).
#[pyfunction]
#[pyo3(signature = (model_path, features, n_rows))]
fn entity_native_eval_json(py: Python<'_>, model_path: String, features: Vec<f32>, n_rows: usize) -> PyResult<String> {
    use pyo3::exceptions::PyValueError;
    let net = crate::net::Net::load_auto_forcing_native(&model_path).map_err(|e| PyValueError::new_err(e.to_string()))?;
    let len = net.input_size().max(crate::features::NUM_PLANES_VALUES + crate::features::INPUT_SIZE);
    if n_rows == 0 || features.len() != n_rows * len {
        return Err(PyValueError::new_err(format!(
            "features: {} Werte, erwartet n_rows * {len} = {}",
            features.len(),
            n_rows * len
        )));
    }
    py.detach(move || {
        let rows: Vec<&[f32]> = features.chunks_exact(len).collect();
        let nat = net.native().expect("erzwungen nativ");
        let mut out_rows = Vec::with_capacity(rows.len());
        for r in &rows {
            let o = crate::net::native_outputs_for(nat, net.layout(), &[r]).map_err(|e| e.to_string())?.remove(0);
            let tract = net.eval_batch_ex_tract(&[r]).map_err(|e| e.to_string())?.remove(0);
            let margin = o.margin.map(|m| {
                serde_json::json!({
                    "value_p": m.value_p,
                    "value_eu": m.value_eu,
                    "value_p_main": m.value_p_main,
                    "value_eu_main": m.value_eu_main,
                    "round_block": m.round_block,
                })
            });
            out_rows.push(serde_json::json!({
                "policy": o.policy,
                "value": o.value,
                "points": o.points,
                "opp_points": o.opp_points,
                "margin": margin,
                "tract_value": tract.1.first().copied(),
            }));
        }
        Ok::<String, String>(
            serde_json::json!({"model": model_path, "native": nat.describe(), "rows": out_rows}).to_string(),
        )
    })
    .map_err(PyValueError::new_err)
}

/// ONNX-Inferenz für die Phase-B-Paritätsprüfung: lädt das Netz, wertet den
/// Feature-Vektor aus und gibt (policy_logits, value, moon_logits, points)
/// zurück -- passend zur Referenzdatei aus `export_onnx.py`. Task #11 Phase 2
/// (M3.5): `Net::load_auto` statt `Net::load(path, features.len())` -- das
/// erzwungene `InputLayout::Flat(features.len())` brach für Zwei-Input-2D-
/// Modelle bereits beim Laden (Shape-Mismatch mit dem echten Graphen). Für
/// Flach-Modelle byte-identisch (siehe `examples/net_load_auto_backcompat.rs`);
/// für 2D-Modelle erwartet `features` weiterhin EINEN zusammenhängenden
/// Puffer (Planes-Teil gefolgt vom Flat-Teil, siehe `net.rs::Net::build_inputs`).
/// Bei einem Margin-Netz mit Ausgang `value_p` ist `value` seit 2026-12-02
/// zweibreit (`[value, value_p]`, `net.rs` `ExRow`-Doku).
#[pyfunction]
fn onnx_eval(
    path: String,
    features: Vec<f32>,
) -> PyResult<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>)> {
    let net = crate::net::Net::load_auto(&path)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
    net.eval(&features)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))
}

/// A2 (Laufzeit-Vertragsstempel, `docs/DESIGN_conventions_as_
/// checks.md` Abschnitt "A2"): die kanonische Zeichenkette, aus der
/// [`contract_hash`] gebildet wird. ÖFFENTLICH als eigener Schritt (statt
/// direkt in `contract_hash` verdrahtet), damit ein Rust-Test die Herleitung
/// unabhängig von der Hash-Funktion selbst belegen kann.
///
/// Enthält exakt die Vertragsgrößen, die ein warm gestartetes/geladenes Netz
/// betreffen: `INPUT_SIZE` (`features.rs`), `NUM_PLANES_CHANNELS`
/// (`features.rs`), `NUM_ACTIONS` (`net_mcts.rs`, = Policy-Kopf-Breite) und
/// die ONNX-Kopfliste, WIE `net.rs` SIE INTERPRETIERT: seit K7 (2026-11-30)
/// werden ALLE Koepfe NAMENTLICH gesucht (`net.rs::detect_core_outputs`,
/// `detect_opp_head`, `detect_own_head`); `policy`, `value`, `points` sind
/// Pflicht, `moon` (Kennzeichen `?`), `opp_points` und `ownership` optional.
/// Vor K7 las `net.rs` die ersten vier Outputs rein positionell. Deshalb hier
/// als feste Liste `["policy","value","moon?","points","opp_points","ownership"]` nachgebildet --
/// ändert sich diese Interpretation in `net.rs` (andere Positionsreihenfolge,
/// ein weiterer positionell gelesener Kopf, ein anderer Name), MUSS diese
/// Liste mitgeändert werden, sonst zeigt der Hash einen Vertrag an, den
/// `net.rs` tatsächlich nicht mehr einhält.
fn contract_canonical_string() -> String {
    // A10 (PREREG_code_cleanup_closeout.md par.3 Punkt 8, Review 2026-09-11):
    // seit 2026-09-11 auch die Planes-Geometrie (`net.rs` schneidet die
    // Planes/Flat-Grenze an NUM_PLANES_CHANNELS * PLANES_H * PLANES_W) und der
    // Kopf `ownership`, den `net.rs::detect_own_head` genauso NAMENTLICH sucht
    // wie `opp_points`. Vorher waere eine Umbenennung des Ownership-Kopfs bei
    // unveraendertem Hash still zu einer leeren Ownership-Spalte geworden.
    // Der Hash wechselt damit einmalig (alt c65768636c0560a7); Kanten gegen
    // aeltere Artefakte laufen Cross-Aera (Regel 2026-08-29).
    // K7 (PREREG_entity_search_generations.md par.6, 2026-11-30): `net.rs` liest
    // auch die Kernausgaenge per NAME (`CoreOutputs`), `moon` ist optional
    // (Kennzeichen `?`). Positionell nur noch bei einem ONNX ganz ohne Namen.
    let heads = ["policy", "value", "moon?", "points", "opp_points", "ownership"];
    format!(
        "INPUT_SIZE={};NUM_PLANES_CHANNELS={};PLANES_H={};PLANES_W={};NUM_ACTIONS={};HEADS={}",
        crate::features::INPUT_SIZE,
        crate::features::NUM_PLANES_CHANNELS,
        crate::features::PLANES_H,
        crate::features::PLANES_W,
        crate::net_mcts::NUM_ACTIONS,
        heads.join(",")
    )
}

/// FNV-1a (64-bit) über einen ASCII/UTF-8-String -- öffentlich dokumentierter
/// Drei-Zeilen-Algorithmus (Offset-Basis + Primzahl, keine Bibliothek nötig),
/// bewusst NICHT `std::collections::hash_map::DefaultHasher` (SipHash):
/// dessen konkreter Algorithmus ist laut Standardbibliotheks-Doku "nicht
/// festgelegt" und darf sich zwischen Rust-Versionen ändern -- unbrauchbar
/// für einen Vertragsstempel, den ein EXTERNES Werkzeug (z.B. ein Python-
/// Skript, das nur die Quellkonstanten liest, ohne die Rust-DLL zu laden)
/// unabhängig nachrechnen soll. FNV-1a ist dagegen in beiden Sprachen mit
/// derselben Konstantenfolge trivial identisch nachbaubar. `pub(crate)`, weil
/// A3 (`features.rs`s Feature-Golden-Hash-Test) denselben Algorithmus
/// wiederverwendet, statt einen zweiten zu bauen (gleiche Begründung: kein
/// bitgenauer/instabiler Hash für einen Golden-Test).
pub(crate) fn fnv1a_64(s: &str) -> u64 {
    const FNV_OFFSET_BASIS: u64 = 0xcbf29ce484222325;
    const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = FNV_OFFSET_BASIS;
    for byte in s.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

/// A2-Vertragsstempel: FNV-1a-64-Hash (siehe [`fnv1a_64`]) über
/// [`contract_canonical_string`], als 16-stelliger Hex-String -- so über
/// `engine_config_json()`s Feld `contract_hash` exponiert. Ein Werkzeug kann
/// damit das INSTALLIERTE Binary fragen, welchen Eingabe-/Kopf-Vertrag es
/// tatsächlich implementiert, statt sich auf einen `grep` über den
/// Quellstand zu verlassen (der ein älteres installiertes Wheel nicht sehen
/// würde -- genau der Ist-Betrieb-Vorfall, der A2 motiviert, siehe
/// Design-Dokument Abschnitt "A2").
pub(crate) fn contract_hash() -> String {
    format!("{:016x}", fnv1a_64(&contract_canonical_string()))
}

/// Snapshot der aktiv wirksamen Rust-Suchkonstanten als JSON -- für
/// `self_play.py`s Lauf-Manifest (#64 Teil 1, Phase 2a, 2026-07-22): ein
/// Self-Play-Lauf soll rückwirkend rekonstruierbar sein (welche Engine-
/// Konfiguration hat DIESE Daten erzeugt), ohne den Rust-Quellcode zum
/// jeweiligen Commit-Stand extra auschecken zu müssen. Reines Auslesen
/// bestehender `pub`/`pub(crate)`-Konstanten aus `net_mcts.rs`/
/// `round_transition.rs`/`round_transition_deep.rs` -- kein Spielzustand
/// nötig, keine neue Suchlogik. A2-Ergänzung (`DESIGN_conventions_as_
/// checks.md`): `input_size`/`num_planes_channels`/`contract_hash` --
/// alle drei rein additiv (bestehende Schlüssel unverändert), betreffen NUR
/// dieses `engine_config_json()`, nicht `net_search_state_json`/`_trace`
/// (die Paritäts-Probe hasht ausschließlich Letztere, bleibt also unberührt).
#[pyfunction]
fn engine_config_json() -> String {
    use crate::net_mcts::{
        ACTIVE_LEAF, DECOUPLE_NET_SIMS_FROM_ACTIONS, DETERMINIZE_ROOT_HIDDEN_INFO,
        FLOOR_SHAPING_WEIGHT, GUMBEL_TOP_M, LeafEval, MIRROR_OTHER_VAL, NUM_ACTIONS,
        POINTS_UTILITY_WEIGHT, POLICY_MASS_CUTOFF, ROUND_TRANSITION_SAMPLING,
        SHUFFLE_STACK_PEEK_IN_SEARCH, USE_GUMBEL_SEARCH, VALUE_OPP_EPSILON,
        aggr_lambda, points_utility_w, value_cal_a, value_cal_b,
    };
    let active_leaf = match ACTIVE_LEAF {
        LeafEval::Net => "Net",
        LeafEval::Dfs => "Dfs",
    };
    json!({
        "engine_version": env!("CARGO_PKG_VERSION"),
        // A2 (siehe Funktions-Doku oben): Laufzeit-Vertragsstempel.
        "input_size": crate::features::INPUT_SIZE,
        "num_planes_channels": crate::features::NUM_PLANES_CHANNELS,
        "contract_hash": contract_hash(),
        "num_actions": NUM_ACTIONS,
        "active_leaf": active_leaf,
        "use_gumbel_search": USE_GUMBEL_SEARCH,
        "gumbel_top_m": GUMBEL_TOP_M,
        "gumbel_c_scale": crate::net_mcts::gumbel_c_scale(),
        "decouple_net_sims_from_actions": DECOUPLE_NET_SIMS_FROM_ACTIONS,
        "floor_shaping_weight": FLOOR_SHAPING_WEIGHT,
        "points_utility_weight": POINTS_UTILITY_WEIGHT,
        // Task #28 (PREREG_task28_aggression.md): LAUFZEIT-Nachfolger von
        // `points_utility_weight` (siehe dortiger Kommentar) -- INITIAL aus
        // `MOSAIC_POINTS_UTILITY_W`/`MOSAIC_AGGR_LAMBDA` gelesen, danach per
        // `set_aggression_params` (GUI-Regler) jederzeit neu setzbar (Atomic-
        // Zellen, siehe `net_mcts.rs`). Beide 0.0, solange weder Env-Var
        // noch Regler gesetzt wurden (byte-identisches Bestandsverhalten).
        "points_utility_w": points_utility_w(),
        "aggr_lambda": aggr_lambda(),
        "value_opp_epsilon": VALUE_OPP_EPSILON,
        // Task #30 (`evaluations/STATUS.md` Abschnitt "Task #30"): monotone
        // Logit-Skalen-Korrektur des Value-Kopf-Outputs. Aus
        // `MOSAIC_VALUE_CAL_A`/`MOSAIC_VALUE_CAL_B` gelesen, einmalig gecacht.
        // Defaults 0.0/1.0, solange die Env-Vars nicht gesetzt sind
        // (byte-identisches Bestandsverhalten).
        "value_cal_a": value_cal_a(),
        "value_cal_b": value_cal_b(),
        // K1 (PREREG_saturating_score_utility.md par.14.3): Env-Defaults der
        // beiden Knoepfe, damit sie im Lauf-Manifest sichtbar sind. Pro Seite
        // ueberschreibbar per Spec-Datei (dann steht der Spec-Wert dort).
        "score_utility_c": crate::net_mcts::SearchConfig::from_env().score_utility_c,
        "score_utility_b": crate::net_mcts::SearchConfig::from_env().score_utility_b,
        // K3 (PREREG_geometric_envelope.md par.8): Env-Defaults der drei Knoepfe.
        "envelope_search_c": crate::net_mcts::SearchConfig::from_env().envelope_search_c,
        "envelope_tiling_w": crate::net_mcts::SearchConfig::from_env().envelope_tiling_w,
        "envelope_profile": crate::net_mcts::SearchConfig::from_env().envelope_profile.to_vec(),
        "envelope_tiling_value_w": crate::net_mcts::SearchConfig::from_env().envelope_tiling_value_w,
        // par.8.7/8.9: Projektions-Modus (prozessweit, MOSAIC_ENVELOPE_PROJECTED) und
        // w_r -- muessen im Lauf-Manifest stehen (Lehre vom Stack-Draw-Knopf, v24 par.6c).
        "envelope_projection_mode": crate::net_mcts::SearchConfig::from_env().envelope_projection_mode,
        "envelope_reach_w": crate::envelope::reach_weight(),
        "envelope_slot_w": crate::envelope::slot_weight(),
        "envelope_flush_w": crate::net_mcts::SearchConfig::from_env().envelope_flush_w,
        // par.8.15 Teil B: Huellenform des Such-Terms (1 Dreieck, 2 plus zweite Zelle Zeile 6).
        "envelope_hull_form": crate::net_mcts::SearchConfig::from_env().envelope_hull_form,
        // K5 (PREREG_special_tile_yield.md par.9): Gewicht der Regel "eine
        // Spezialfliese in Reihe 6" in der K3-P-Projektion.
        "special_row6_w": crate::net_mcts::SearchConfig::from_env().special_row6_w,
        // par.12c: K3-D (tote Huellenzellen) und die Jokerfeld-Regel (Zellen
        // ausserhalb der Huelle auf bereits gelegten Kuppelplatten).
        "dead_cell_w": crate::net_mcts::SearchConfig::from_env().dead_cell_w,
        "out_wild_w": crate::net_mcts::SearchConfig::from_env().out_wild_w,
        // K4 (PREREG_round_estimate_leaf_term.md par.3/par.4): Gewicht und
        // Runden-Skala des Rundenschaetzer-Terms am Netz-Blattwert.
        "round_est_c": crate::net_mcts::SearchConfig::from_env().round_est_c,
        "round_est_b_profile": crate::net_mcts::SearchConfig::from_env().round_est_b_profile.to_vec(),
        // K6 (PREREG_special_tile_yield.md par.13/par.13.1): Gewicht und
        // Exponent des Spezial-Freischaltungs-Fortschritts am Netz-Blattwert.
        // Gehoert ins Lauf-Manifest aus demselben Grund wie K4 darueber -- ein
        // fehlendes Flag ist sonst ein stiller Default.
        "special_unlock_w": crate::net_mcts::SearchConfig::from_env().special_unlock_w,
        "special_unlock_beta": crate::net_mcts::SearchConfig::from_env().special_unlock_beta,
        // PREREG_dome_return_order.md par.4: Rueckgabe-Reihenfolge der nicht
        // gewaehlten Kuppelplatten (0 Ziehreihenfolge, 1 netzbewertet,
        // 2 Handregel) -- gehoert ins Lauf-Manifest, sonst ist ein
        // fehlendes Flag ein stiller Default.
        "return_order_mode": crate::net_mcts::SearchConfig::from_env().return_order_mode,
        // PREREG_dome_return_order.md par.11: Wahrscheinlichkeit, mit der die
        // ERZEUGUNG die Rueckgabe-Reihenfolge streut (0 = Bestand). Muss aus
        // demselben Grund ins Manifest wie `return_order_mode` darueber -- an
        // einem Korpus waere sonst nachtraeglich nicht feststellbar, ob er die
        // Varianz traegt, wegen der er erzeugt wurde. Kein Spec-Feld, deshalb
        // der Getter aus `self_play` statt `SearchConfig` (gleiche Bauform wie
        // `stack_draw_research` unten, samt derselben OnceLock-Warnung:
        // Variable setzen, DANN lesen).
        "return_order_random_p": crate::self_play::return_order_random_p(),
        // PREREG_tie_mirror.md par.2: Wahrscheinlichkeit je Partie, dass die
        // ERZEUGUNG die Gleichstandsregeln (Huellenwahl, Tiling-Zelle) nach
        // rechts kippt (0 = Bestand). Aus demselben Grund im Manifest wie
        // `return_order_random_p` darueber; kein Spec-Feld, Getter aus
        // `tie_mirror` mit derselben OnceLock-Regel (Variable setzen, DANN lesen).
        "tie_mirror_p": crate::tie_mirror::tie_mirror_p(),
        // Klasse W (PREREG_asymmetric_selfplay.md par.2/par.3a): Wuerfel-Knopf,
        // Sim-Budget der Platzsuche und die Quellenregel des Wuerfels (par.5b).
        // Env-Knoepfe, keine Spec-Felder: ein Rezept kann sie
        // je Klasse ueber `expect_engine_config` pruefen. OnceLock-Regel wie oben.
        "dome_dice": u8::from(crate::self_play::dome_dice_enabled()),
        "dome_dice_sims": crate::self_play::dome_dice_sims(),
        // par.5d3 Punkt 2: die gueltige Regel (bei MOSAIC_DOME_DICE_PRIOR_TEMP > 0
        // `prior_tempered_...`, sonst der Bestand `uniform_...`).
        "dome_dice_source_rule": crate::self_play::dome_dice_source_rule(),
        // par.5d3: eps-Fenster der Platzwahl und Temperatur der Quellenregel
        // (0 = Bestand). Gelesen auch ohne Klasse W (dann ohne Wirkung).
        "dome_dice_place_eps": crate::self_play::dome_dice_place_eps(),
        "dome_dice_prior_temp": crate::self_play::dome_dice_prior_temp(),
        // par.5d (Eroeffnungs-Wuerfel): letzte Wuerfelrunde. Wie in der Erzeugung
        // NUR bei `dome_dice = 1` gelesen; sonst null (ohne Klasse W ohne Wirkung).
        "dome_dice_last_round": crate::self_play::dome_dice_enabled()
            .then(crate::self_play::dome_dice_last_round),
        // par.3b: wie die Suchen einer W-Partie die W-Platten modellieren
        // (Regelname); trennt im Manifest
        // Laeufe vor und nach dem Zufallsknoten.
        "dome_dice_tree_rule": crate::net_mcts::DOME_DICE_TREE_RULE,
        // par.3b1: Exponent des Progressive Widening am Zufallsknoten
        // (hoechstens ceil(N^x) Ausgaenge bei N Durchgaengen).
        "dome_dice_outcome_widening_exponent": crate::net_mcts::DICE_OUTCOME_WIDENING_EXPONENT,
        // Code-Review 2026-09-26 #13: eigener Label-Strom (rtv/Bootstrap) statt
        // Partie-RNG. Aendert Self-Play-Bytes, darum im Manifest; OnceLock-Regel
        // wie oben (Variable setzen, DANN lesen).
        "label_rng_split": crate::self_play::label_rng_split_enabled(),
        // Code-Review 2026-09-26 #14: Neumischung der verdeckten Welt am
        // Ausflug-Abzweig (Weg B). Gleiche Begruendung und OnceLock-Regel.
        "excursion_reshuffle": crate::self_play::excursion_reshuffle_enabled(),
        // PREREG_entity_value_metric_validation.md par.7f: Blatt-Stichprobe der
        // Suche (k Blaetter je Partie, 0 = aus). Ungueltiger Wert -> 0 hier,
        // run_net_self_play lehnt ihn ab.
        "leaf_sample_k": crate::self_play::leaf_sample_k(),
        // PREREG_targeted_branching.md par.7: Abzweig-Gewicht des Ausflugs
        // (0 = Rundenprofil x Aktionszahl, Bestand; 1 = Rundenprofil x
        // KL(Ziel || Prior)). Aendert, WELCHE Stellen der Ausflug-Korpus
        // enthaelt, darum im Manifest; OnceLock-Regel wie oben. Als Zahl
        // gemeldet, weil die Variable als Zahl gesetzt wird.
        "excursion_kl_weight": u8::from(crate::self_play::excursion_kl_weight_enabled()),
        // PREREG_moon_stack_order.md par.4: Fan-out ueber die Reihenfolge der
        // Mondsteine nach einem Sonnenzug (1 = Bestand, 0 = nur die kanonische
        // Reihenfolge). Aus demselben Grund im Manifest wie `return_order_mode`
        // darueber -- ein fehlendes Flag ist ein stiller Default, und hier ist
        // der stille Default AN.
        "moon_order_variants": crate::net_mcts::SearchConfig::from_env().moon_order_variants,
        // PREREG_moon_stack_order.md par.9: Budget der Mondstapel-Nachsuche JE
        // VARIANTE. Wirkt nur bei `moon_order_variants == 2`, gehoert aber aus
        // demselben Grund ins Manifest wie der Knopf darueber -- ein Lauf mit
        // Wert 2 waere sonst nachtraeglich nicht von einem anderen Budget zu
        // unterscheiden.
        "moon_order_search_sims": crate::net_mcts::SearchConfig::from_env().moon_order_search_sims,
        "moon_order_search_scale": crate::net_mcts::SearchConfig::from_env().moon_order_search_scale,
        // PREREG_asymmetric_selfplay.md par.5e1: Stichentscheid der tau-Zugwahl
        // (0 = Bestand). Aendert die GESPIELTEN Zuege der Erzeugung, darum im
        // Manifest; Env-Default der Seiten ohne Spec-Feld, wie der Knopf darueber.
        "tau_tiebreak_q": crate::net_mcts::SearchConfig::from_env().tau_tiebreak_q,
        // par.5e1 Frage 3: Seitenknopf (eine Seite je Partie mit dem Modus darueber,
        // Record-Feld `tiebreak_side`). Als Zahl wie `excursion_kl_weight`.
        "tau_tiebreak_side": u8::from(crate::self_play::tau_tiebreak_side_enabled()),
        // PREREG_entity_g2_generation_sims.md par.4c: Record-Feld `played_action`
        // (MOSAIC_RECORD_PLAYED_ACTION=1). Der Rezept-Waechter
        // des Zugvergleichs verlangt `true`; ein Wheel ohne den Schluessel
        // bricht dort vor dem ersten Spiel ab.
        "record_played_action": crate::self_play::record_played_action_enabled(),
        // PREREG_round_transition_search_sampling.md par.9: Variante B des
        // Rundenuebergangs (Tiling im Suchblatt, EINE Neubefuellung). Gehoert aus
        // demselben Grund ins Manifest wie die Knoepfe darueber -- er aendert die
        // BEWERTUNG jedes Rundenende-Blattes, ein Lauf mit und einer ohne waeren
        // nachtraeglich nicht zu unterscheiden.
        "round_transition_leaf": crate::net_mcts::SearchConfig::from_env().round_transition_leaf,
        // PREREG_round_transition_search_sampling.md par.16.10: Netz-
        // Stichentscheid im Tiling (1 = Bestand, 0 = exakte Punkte
        // entscheiden). Gehoert aus demselben Grund ins Manifest wie
        // `moon_order_variants` darueber -- der stille Default ist AN, und ein
        // Lauf mit abgeschaltetem Zweig waere sonst nachtraeglich nicht von
        // einem Bestandslauf zu unterscheiden.
        "net_tiling_tiebreak": crate::net_mcts::SearchConfig::from_env().net_tiling_tiebreak,
        // E1 (PREREG_evaluator_pretests.md par.5): der Env-Default, den Seiten ohne
        // Spec-Feld und die Label-Pfade lesen; der alte Schluessel bleibt fuer Diffs
        // gegen Alt-Manifeste stehen.
        "mirror_other_val": MIRROR_OTHER_VAL,
        "single_pass_other_val": crate::net_mcts::single_pass_other_val_env(),
        // R5-Schalter (PREREG_r5_net_vs_solver.md par.2): Env-Default der Seiten ohne Spec-Feld.
        "r5_net_solver": crate::round5::net_solver_enabled(),
        // Loeser-Bauform und -Budget (PREREG_r5_net_vs_solver.md par.5a): ebenfalls
        // Env-Defaults der Seiten ohne Spec-Feld. Das Budget stand bisher in keinem
        // Manifest, obwohl `MOSAIC_R5_NODE_BUDGET` jede Runde-5-Entscheidung und das
        // 4->5-Label aendert.
        "r5_solver_iterative": crate::round5::solver_iterative_env(),
        "r5_solver_node_budget": crate::round5::node_budget(),
        // PREREG_tree_reuse.md par.2: Env-Default der Seiten ohne Spec-Feld.
        "tree_reuse": crate::net_mcts::read_tree_reuse_env(),
        // PREREG_tree_reuse.md par.2/par.5.4: ebenso, Runde 5 im Reuse (Default an).
        "tree_reuse_round5": crate::net_mcts::read_tree_reuse_round5_env(),
        "shuffle_stack_peek_in_search": SHUFFLE_STACK_PEEK_IN_SEARCH,
        // Ablation der Spezialfeld-Kanaele (PREREG_special_tile_yield.md par.6 P1,
        // Arm v29-b02). Gehoert ins Lauf-Manifest, weil er den EINGANG des Netzes
        // aendert -- ein Trainingslauf, der ihn stillschweigend an oder aus hatte,
        // waere sonst nachtraeglich nicht unterscheidbar. Er steht zusaetzlich im
        // Cache-Schluessel, das ist die andere Haelfte desselben Schutzes.
        "special_planes_off": crate::features::special_planes_off(),
        // Nutzer-Anweisung 2026-09-13 ("dann muss der knopf rein ins manifest"):
        // die beiden Stapelzug-Knoepfe standen bis heute in KEINEM Lauf-Manifest,
        // obwohl `PREREG_chance_nodes.md` Z.1126 `MOSAIC_STACK_DRAW_RESEARCH=1`
        // fuer Sockel UND Schwarm vorschreibt. Dadurch war an den v27- und
        // v28-Korpora nicht mehr feststellbar, ob sie mit oder ohne ihn
        // entstanden sind (`data/manifest_v27-b01-policy_20260910_234958.json`
        // fuehrt ihn nicht). Genau der Fall, den der Kommentar bei
        // `return_order_mode` oben beschreibt: ein fehlendes Flag ist ein
        // stiller Default. Ironischerweise berief sich die Aufnahme der
        // Huellen-Knoepfe schon auf die "Lehre vom Stack-Draw-Knopf", waehrend
        // der Knopf selbst weiter fehlte.
        //
        // ACHTUNG OnceLock: beide Getter cachen beim ERSTEN Aufruf. Wer
        // `engine_config_json()` aufruft, BEVOR er die Umgebungsvariable setzt,
        // friert damit auch den Wert ein, den die Suche danach benutzt -- das
        // Manifest zeigt dann zwar die Wahrheit dieses Prozesses, aber nicht die
        // Absicht des Aufrufers. Reihenfolge also: Variable setzen, dann lesen.
        "stack_draw_research": crate::self_play::stack_draw_research(),
        "stack_draw_reservation": crate::self_play::stack_draw_reservation(),
        "determinize_root_hidden_info": DETERMINIZE_ROOT_HIDDEN_INFO,
        "round_transition_sampling": ROUND_TRANSITION_SAMPLING,
        "policy_mass_cutoff": POLICY_MASS_CUTOFF,
        "round_transition_n_samples_search": crate::round_transition::N_SAMPLES_SEARCH,
        "bootstrap_horizon_rounds": crate::round_transition_deep::BOOTSTRAP_HORIZON_ROUNDS,
        // A1 (PREREG_code_cleanup_closeout.md par.3 Punkt 1): Stand des
        // prozessweiten Zaehlers fehlgeschlagener Netz-Auswertungen ZUM
        // ZEITPUNKT DES AUFRUFS. Anders als alle Felder darueber ist das kein
        // Konfigurationswert, sondern eine Laufzeit-Beobachtung -- ein
        // Manifest, das VOR dem Lauf geschrieben wird, sieht hier 0; der
        // aussagekraeftige Zeitpunkt ist NACH dem Lauf (Arena-/Self-Play-
        // Artefakt, Feld `net_eval_failures`). > 0 heisst: die Suche hat an so
        // vielen Aufrufen mit einem leeren Netz-Ergebnis gearbeitet.
        "net_eval_failures": crate::net_mcts::net_eval_failures(),
    })
    .to_string()
}

/// Registratur aller `MOSAIC_*`-Laufzeit-Knoepfe als JSON (Architektur-
/// Fahrplan Punkt 3) -- duenner Wrapper um `knob_registry::registry_json`
/// (dort die Tabelle + der Waechter-Test), gleiches Export-Muster wie
/// [`engine_config_json`]. Anders als `engine_config_json` liest diese
/// Funktion KEINE Laufzeitwerte -- sie liefert die deklarierte Tabelle
/// (Name, Default, Status, Kurzzweck, Prereg-Verweis).
#[pyfunction]
fn knob_registry_json() -> String {
    crate::knob_registry::registry_json()
}

/// GUI-Aggressivitäts-Regler (Task #28, `PREREG_task28_aggression.md` Punkt 4
/// + `evaluations/STATUS.md` Abschnitt "Task #28 DURCHGEFUEHRT"): setzt die
/// beiden Laufzeit-Parameter des Score-/Denial-Utility-Blends SOFORT neu
/// (nächste PUCT-Blattauswertung sieht den neuen Wert, kein Server-/Prozess-
/// Neustart nötig) — dünner Wrapper um `net_mcts::set_aggression_params`,
/// das die Werte defensiv klemmt (`w` in `[0,1]`, `lambda_aggr` in `[0,5]`,
/// nicht-endliche Eingaben fallen auf `0.0` zurück, siehe dortige Doku).
/// Wirkt nur bei einem geladenen Netz MIT `opp_points`-Kopf — bei einem
/// Legacy-Modell ohne den Kopf verhält sich jeder `w>0` wie `w=0` (Additiv-
/// Regel, einmalige Warnung auf stderr, siehe `net_mcts::blended_leaf_win_
/// prob_with`-Doku). Persistiert NICHT über einen Serverneustart hinweg —
/// nach einem Neustart gelten wieder die `MOSAIC_POINTS_UTILITY_W`/
/// `MOSAIC_AGGR_LAMBDA`-Env-Var-Defaults (Server-seitig dokumentiert in
/// `server.py`).
#[pyfunction]
fn set_aggression_params(w: f64, lambda_aggr: f64) {
    crate::net_mcts::set_aggression_params(w, lambda_aggr);
}

/// Gegenstück zu [`set_aggression_params`]: liest die aktuell aktiven
/// `(w, lambda_aggr)`-Werte (nach Klemmung) — für den GET-Endpunkt der GUI
/// (`server.py::get_aggression`), damit der Regler beim Öffnen der
/// Einstellungen den tatsächlichen Serverzustand anzeigt statt eines
/// hart kodierten Defaults.
#[pyfunction]
fn get_aggression_params() -> (f64, f64) {
    crate::net_mcts::get_aggression_params()
}

/// Liest den Denial-Tie-Break-Debug-Zaehler (`net_mcts::denial_tiebreak_
/// stats`) aus Python -- Stufe-1-Instrument aus
/// `evaluations/PREREG_denial_tiebreak.md` (Abschnitt "E3b", "Feuerrate
/// messen"), ohne Log-Parsing. War bislang NICHT nach Python gebunden
/// (Engine-Task E3b, 2026-08-08) -- der Zaehler existierte schon (E3), aber
/// nur ueber Rust-interne Tests erreichbar. `(fired, total)`: `fired` =
/// Anzahl der Suchentscheidungen, bei denen der Tie-Break tatsaechlich eine
/// ANDERE Aktion als die Gumbel-Basisaktion gewaehlt hat, `total` = Anzahl
/// aller ausgewerteten Entscheidungen. E3 (`MOSAIC_DENIAL_TIEBREAK_EPS`) und
/// E3b (`MOSAIC_DENIAL_UNCERT_Z`) teilen sich denselben prozessweiten
/// Zaehler -- die beiden Mechanismen sind gegenseitig exklusiv (siehe
/// `net_mcts::apply_denial_tiebreak`s Abbruch bei beiden `>0`), ein
/// gemeinsamer Zaehler vermischt also nie Ergebnisse zweier Mechanismen.
#[pyfunction]
fn denial_tiebreak_stats() -> (u64, u64) {
    crate::net_mcts::denial_tiebreak_stats()
}

/// K1-Zaehler `(blaetter, marge_geklammert, einheit_geklammert)`
/// (PREREG_saturating_score_utility.md par.14: Klammer-Anteil wird gezaehlt
/// und berichtet). Prozessweit, Muster `denial_tiebreak_stats`.
#[pyfunction]
fn score_utility_stats() -> (u64, u64, u64) {
    crate::net_mcts::score_utility_stats()
}

/// Setzt die K1-Zaehler zurueck (vor einem zu messenden Lauf).
#[pyfunction]
fn reset_score_utility_stats() {
    crate::net_mcts::reset_score_utility_stats()
}

/// A1 (`PREREG_code_cleanup_closeout.md` par.3 Punkt 1): Zahl der
/// fehlgeschlagenen Netz-Auswertungen dieses Prozesses. GRUNDMENGE ist der
/// AUFRUF (ein gescheitertes `eval_batch_ex` ueber n Zeilen zaehlt 1), EINHEIT
/// sind Aufrufe. Jeder gezaehlte Fall bedeutet ein LEERES Netz-Ergebnis
/// (Blattwert 0,5, Priors gleichverteilt) -- Arena und Self-Play fuehren den
/// Wert als `net_eval_failures` im Artefakt und melden ihn laut, wenn er > 0
/// ist. Prozessweit, Muster `score_utility_stats`.
#[pyfunction]
fn net_eval_failures() -> u64 {
    crate::net_mcts::net_eval_failures()
}

/// Setzt den A1-Zaehler zurueck (vor einem zu messenden Lauf).
#[pyfunction]
fn reset_net_eval_failures() {
    crate::net_mcts::reset_net_eval_failures()
}

/// Setzt den Denial-Tie-Break-Debug-Zaehler zurueck -- vor einem zu
/// messenden Lauf aufrufen (Feuerrate-Messung, siehe
/// `evaluations/PREREG_denial_tiebreak.md` Abschnitt "E3b", Stufe 1).
#[pyfunction]
fn reset_denial_tiebreak_stats() {
    crate::net_mcts::reset_denial_tiebreak_stats();
}

/// Zaehlmodus-Snapshot des Stoerungs-Bausteins v2
/// (`evaluations/PREREG_opponent_disruption_v2.md` §5.2, Stufe 1):
/// `(total, fenster, stoerbar)` -- ausgewertete Wurzelentscheidungen, davon
/// mit gleichwertigem Alternativzug, davon mit gleichwertigem Alternativzug,
/// der den Gegner staerker stoert OHNE mehr Strafleiste zu kosten.
///
/// Reiner Zaehler: der Modus veraendert die gespielte Aktion NICHT (siehe
/// `net_mcts::color_denial_probe_with`). Prozessglobale Atomics -- in einem
/// Worker-KIND gefuehrte Zaehler sind vom Elternprozess aus unsichtbar; der
/// Treiber `tools/color_denial_probe.py` prueft darum `total > 0`
/// (gleiche Falle wie bei `denial_tiebreak_stats`, siehe
/// `tools/e3b_firing_rate.py`).
#[pyfunction]
fn color_denial_probe_stats() -> (u64, u64, u64) {
    crate::net_mcts::color_denial_probe_stats()
}

/// Setzt die drei Zaehler des Stoerfenster-Zaehlmodus zurueck -- vor einem
/// zu messenden Lauf aufrufen.
#[pyfunction]
fn reset_color_denial_probe_stats() {
    crate::net_mcts::reset_color_denial_probe_stats();
}

/// Task #89 (Oracle-Metriken): Netz-Suche auf einem EXTERN gespeicherten
/// Zustand statt `PyGame::state` -- der bisher fehlende Such-Einstieg (siehe
/// `evaluations/STATUS.md`, "Task #89 ... BLOCKIERT", Commit `373acc1`).
/// `state_json` ist ein `state_to_json`-Zustandsdict, wie es in Self-Play-
/// Records und `evaluations/frozen_eval_set.pkl`s `records[i]["state"]`
/// steht (Python: `json.dumps(record["state"])`). Baut den `GameState` per
/// `serialize::json_to_state` (siehe dortiger Doku-Kommentar für die
/// Rekonstruktions-Details/Näherungen), lädt das Netz und ruft dieselbe
/// Maschinerie wie `PyGame::ai_debug_net_json` (`py.rs`) auf --
/// `net_search_with_tree` mit `add_root_noise=false` (deterministische
/// Analyse, keine Self-Play-Exploration). Gibt dasselbe Analyse-Dict zurück
/// (`moves` = Wurzelkandidaten mit `action_id`/`mcts_visits`/`mcts_q`/
/// `net_prob`(_norm), `ai_action` = Index der besten Aktion in `moves`),
/// ergänzt um ein explizites Top-Level-Feld `root_value` (= Root-Q, gleiche
/// Zahl wie `tree.win_pct/100`, hier nur bequemer benannt). Gibt für
/// Nicht-Drafting-Zustände (z.B. Phase::Tiling) `moves: []`/`ai_action: null`
/// zurück (identisches Verhalten zu `net_search_with_tree` selbst) --
/// Aufrufer sollte vorab auf `state["phase"] == "drafting"` filtern.
/// `seed` steuert sowohl die Rekonstruktions-Neumischung der verdeckten
/// Sammlungen (`json_to_state`) als auch die anschließende
/// `DETERMINIZE_ROOT_HIDDEN_INFO`-Mischung der Suche selbst (derselbe
/// RNG-Strom, analog zum Determinisierungs-Muster in `net_mcts.rs`) -- fest
/// pro Zustand (z.B. hash-abgeleitet) macht die Oracle-Erzeugung
/// reproduzierbar.
#[pyfunction]
#[pyo3(signature = (state_json, model_path, sims=500, c_puct=1.5, seed=None))]
fn net_search_state_json(
    state_json: String,
    model_path: String,
    sims: u32,
    c_puct: f64,
    seed: Option<u64>,
) -> PyResult<String> {
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    let seed = seed.unwrap_or_else(rand::random);
    let mut rng = StdRng::seed_from_u64(seed);

    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    // 2026-09-10 (PREREG_dome_stack_information_sets.md par.12/par.15): traegt
    // das JSON die exakten Felder (`PyGame::state_json_exact`), wird der
    // Zustand EXAKT rekonstruiert -- verdeckte Reihenfolgen und
    // Wissensbloecke inklusive, die Determinisierung laeuft dann wie im Spiel.
    // Das Frontend-JSON (Maske) geht weiter den alten Weg mit Neumischung;
    // dessen RNG-Verbrauch bleibt unveraendert.
    let state = if parsed.get("dome_pool_order_exact").is_some() {
        crate::serialize::json_to_state_exact(&parsed).map_err(PyValueError::new_err)?
    } else {
        crate::serialize::json_to_state(&parsed, &mut rng).map_err(PyValueError::new_err)?
    };

    let net = crate::net::Net::load_auto(&model_path)
        .map_err(|e| PyValueError::new_err(format!("Netz konnte nicht geladen werden: {e}")))?;

    let (_chosen, analysis) =
        crate::net_mcts::net_search_with_tree(&net, &state, sims, c_puct, false, &mut rng, None, false);

    // Nicht-Drafting-Zustände: `net_search_with_tree` liefert `Value::Null`
    // (kein Baum gebaut) -- durch ein leeres, aber strukturgleiches Dict
    // ersetzen, damit Aufrufer nicht zwischen "null" und "leere moves-Liste"
    // unterscheiden müssen.
    let mut analysis = if analysis.is_null() {
        json!({ "has_net": true, "simulations": sims, "moves": [], "ai_action": serde_json::Value::Null })
    } else {
        analysis
    };
    if let Some(obj) = analysis.as_object_mut() {
        let root_value = obj
            .get("tree")
            .and_then(|t| t.get("win_pct"))
            .and_then(|w| w.as_f64())
            .map(|w| w / 100.0);
        obj.insert("root_value".to_string(), json!(root_value));
        obj.insert("phase".to_string(), json!(state.phase.as_str()));
        obj.insert("round".to_string(), json!(state.round_number));
    }
    Ok(analysis.to_string())
}

/// Stapelvariante von [`net_search_state_json`] (2026-09-02, PREREG_reanalyze_label_depth.md
/// par.A4, Teil A2): EIN Netz-Ladevorgang fuer viele Zustaende. Der Einzel-Einstieg laedt das
/// ONNX-Netz bei JEDEM Aufruf neu (`Net::load_auto`), was einen Zustand auf mehrere Sekunden
/// bringt -- fuer 200.000 Draft-Zustaende unbrauchbar. Hier wird das Netz einmal geladen und
/// dann je Zustand exakt dieselbe Maschinerie wie im Einzel-Einstieg gefahren (eigener
/// `StdRng` je Zustand aus `seeds[i]`, `add_root_noise=false`, kein Trace). Rueckgabe: je
/// Zustand derselbe Analyse-JSON-String wie bei `net_search_state_json` (inkl. `root_value`,
/// `phase`, `round`), in Eingabereihenfolge. Rein additiv: keine Aenderung an Suche, RNG-Strom
/// oder Bestandsfunktionen. `seeds` muss so lang sein wie `states_json`.
#[pyfunction]
#[pyo3(signature = (states_json, model_path, sims=400, c_puct=1.5, seeds=None))]
fn net_search_states_json_batch(
    states_json: Vec<String>,
    model_path: String,
    sims: u32,
    c_puct: f64,
    seeds: Option<Vec<u64>>,
) -> PyResult<Vec<String>> {
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;
    let seeds: Vec<u64> = match seeds {
        Some(v) => {
            if v.len() != states_json.len() {
                return Err(PyValueError::new_err(format!(
                    "seeds ({}) und states_json ({}) sind verschieden lang",
                    v.len(),
                    states_json.len()
                )));
            }
            v
        }
        None => (0..states_json.len()).map(|_| rand::random()).collect(),
    };
    let net = crate::net::Net::load_auto(&model_path)
        .map_err(|e| PyValueError::new_err(format!("Netz konnte nicht geladen werden: {e}")))?;
    let mut out = Vec::with_capacity(states_json.len());
    for (sj, seed) in states_json.iter().zip(seeds.iter()) {
        let mut rng = StdRng::seed_from_u64(*seed);
        let parsed: serde_json::Value = serde_json::from_str(sj)
            .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
        let state = crate::serialize::json_to_state(&parsed, &mut rng).map_err(PyValueError::new_err)?;
        let (_chosen, analysis) =
            crate::net_mcts::net_search_with_tree(&net, &state, sims, c_puct, false, &mut rng, None, false);
        let mut analysis = if analysis.is_null() {
            json!({ "has_net": true, "simulations": sims, "moves": [], "ai_action": serde_json::Value::Null })
        } else {
            analysis
        };
        if let Some(obj) = analysis.as_object_mut() {
            let root_value = obj
                .get("tree")
                .and_then(|t| t.get("win_pct"))
                .and_then(|w| w.as_f64())
                .map(|w| w / 100.0);
            obj.insert("root_value".to_string(), json!(root_value));
            obj.insert("phase".to_string(), json!(state.phase.as_str()));
            obj.insert("round".to_string(), json!(state.round_number));
        }
        out.push(analysis.to_string());
    }
    Ok(out)
}

/// Stapel-Einstieg fuer das SELF-PLAY-Policy-Ziel (2026-09-02, PREREG_reanalyze_label_depth.md
/// par.A4, Teil A2): ruft je Zustand genau `self_play::net_drafting_policy` -- dieselbe Funktion,
/// die im Netz-Self-Play das `policy`-Feld der Records schreibt (Gumbel-verbesserte Policy ueber
/// ALLE legalen Drafting-Aktionen, `completed_q_policy`), nur mit `sims` statt dem Erzeugungs-
/// Budget, OHNE Wurzelrauschen (Reanalyze ist Analyse, keine Exploration) und mit
/// `deterministic=true` (die Zugwahl wird verworfen, nur das Ziel zaehlt; der tau-Zweig ist damit
/// unerreichbar). `SearchConfig::from_env()` wie im Self-Play ohne Spec. Rueckgabe je Zustand ein
/// JSON-String `{"policy": [{"action": ..., "prob": ...}, ...], "root_q": f64|null,
/// "n_actions": usize}`; `policy` ist leer fuer Zustaende ohne oder mit nur einer legalen
/// Drafting-Aktion (dort schreibt das Self-Play One-Hot, hier soll der Aufrufer das Original
/// stehen lassen). Netz einmal je Prozess geladen. Rein additiv.
#[pyfunction]
#[pyo3(signature = (states_json, model_path, sims=400, c_puct=1.5, seeds=None))]
fn net_drafting_policy_states_json_batch(
    states_json: Vec<String>,
    model_path: String,
    sims: u32,
    c_puct: f64,
    seeds: Option<Vec<u64>>,
) -> PyResult<Vec<String>> {
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;
    let seeds: Vec<u64> = match seeds {
        Some(v) => {
            if v.len() != states_json.len() {
                return Err(PyValueError::new_err(format!(
                    "seeds ({}) und states_json ({}) sind verschieden lang",
                    v.len(),
                    states_json.len()
                )));
            }
            v
        }
        None => (0..states_json.len()).map(|_| rand::random()).collect(),
    };
    let net = crate::net::Net::load_auto(&model_path)
        .map_err(|e| PyValueError::new_err(format!("Netz konnte nicht geladen werden: {e}")))?;
    let search_config = crate::net_mcts::SearchConfig::from_env();
    let mut out = Vec::with_capacity(states_json.len());
    for (sj, seed) in states_json.iter().zip(seeds.iter()) {
        let mut rng = StdRng::seed_from_u64(*seed);
        let parsed: serde_json::Value = serde_json::from_str(sj)
            .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
        let state = crate::serialize::json_to_state(&parsed, &mut rng).map_err(PyValueError::new_err)?;
        let actions = crate::game::drafting_actions(&state);
        if state.phase != crate::state::Phase::Drafting || actions.len() < 2 {
            out.push(json!({ "policy": [], "root_q": serde_json::Value::Null, "n_actions": actions.len() }).to_string());
            continue;
        }
        let (_chosen, policy, root_q, _child_q) = crate::self_play::net_drafting_policy(
            &net, &state, &actions, sims, c_puct, &mut rng, false, true, 0, None, &search_config,
        );
        out.push(json!({ "policy": policy, "root_q": root_q, "n_actions": actions.len() }).to_string());
    }
    Ok(out)
}

/// Wie [`net_search_state_json`], aber mit `collect_trace=true` (Task #95)
/// -- liefert zusätzlich `value_debug` (Root-Value-Breakdown) und
/// `gumbel_trace` (Top-m-Auswahl + jede Sequential-Halving-Phase mit
/// `q`/`sigma_q`/`score`/`eliminated` je Kandidat, siehe `GumbelTrace` in
/// `net_mcts.rs`) im Analyse-Dict. Rein additiv: eigene Funktion statt eines
/// neuen Parameters an `net_search_state_json`, damit bestehende Aufrufer
/// (Task #89, `tools/scoring_tile_sensitivity.py` etc.) unverändert bleiben.
/// Für Task #5 (Gumbel-Rang-Invarianz vs. Wertungsplatten, 2026-07-27): der
/// bisher fehlende Such-Einstieg, der einen strukturierten Gumbel-Trace auf
/// einem BELIEBIGEN extern gespeicherten Zustand erlaubt (bisher nur über
/// `PyGame::ai_debug_net_json` auf dem LIVE-Server-Zustand verfügbar). Kostet
/// wie beim bestehenden `collect_trace=true`-Pfad einen zusätzlichen Netz-
/// Forward-Pass (`compute_root_value_debug`), sonst keine Änderung an
/// Auswahl/Backprop/RNG-Verbrauch (Paritätstest siehe `net_mcts.rs`-
/// Testmodul, `gumbel_trace_collection_does_not_change_search`).
#[pyfunction]
#[pyo3(signature = (state_json, model_path, sims=500, c_puct=1.5, seed=None, spec=None))]
fn net_search_state_json_trace(
    state_json: String,
    model_path: String,
    sims: u32,
    c_puct: f64,
    seed: Option<u64>,
    spec: Option<String>,
) -> PyResult<String> {
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    let seed = seed.unwrap_or_else(rand::random);
    let mut rng = StdRng::seed_from_u64(seed);

    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    let state = crate::serialize::json_to_state(&parsed, &mut rng).map_err(PyValueError::new_err)?;

    let net = crate::net::Net::load_auto(&model_path)
        .map_err(|e| PyValueError::new_err(format!("Netz konnte nicht geladen werden: {e}")))?;

    // `spec` (Promotion g3-b18s2): die Spec der gemessenen Seite statt der Umgebung, damit
    // Seiten-Felder ohne Env-Knopf (Knotenart-Sims, K6, ...) in der Sonde wirken. Ohne `spec`
    // genau der Bestandsaufruf (`from_env`), bitgleich.
    let (_chosen, analysis) = match spec {
        None => crate::net_mcts::net_search_with_tree(&net, &state, sims, c_puct, false, &mut rng, None, true),
        Some(path) => crate::net_mcts::net_search_with_tree_with_config(
            &net, &state, sims, c_puct, false, &mut rng, None, true,
            resolve_search_config(Some(path))?,
        ),
    };

    let mut analysis = if analysis.is_null() {
        json!({
            "has_net": true, "simulations": sims, "moves": [], "ai_action": serde_json::Value::Null,
            "value_debug": serde_json::Value::Null, "gumbel_trace": serde_json::Value::Null,
        })
    } else {
        analysis
    };
    if let Some(obj) = analysis.as_object_mut() {
        let root_value = obj
            .get("tree")
            .and_then(|t| t.get("win_pct"))
            .and_then(|w| w.as_f64())
            .map(|w| w / 100.0);
        obj.insert("root_value".to_string(), json!(root_value));
        obj.insert("phase".to_string(), json!(state.phase.as_str()));
        obj.insert("round".to_string(), json!(state.round_number));
    }
    Ok(analysis.to_string())
}

/// PREREG_agent_encapsulation.md par.8 (Welle 3): DIE Entscheidungsfunktion
/// des gefrorenen Worker-Prozesses -- "Stellung rein, Zug raus". Nimmt einen
/// extern gespeicherten Zustand (Schema wie `net_search_state_json`, siehe
/// dortige Doku) UND EINEN EXPLIZITEN Seed (kein `None`-Zufall: der Referee
/// gibt `RefereeGame::pending_search_seed()` vor, damit Such-RNG-Ableitung
/// mit dem In-Process-Pfad denselben `derive_search_seed(game_seed, steps)`-
/// Ursprung teilt), ruft `self_play::net_arena_choose_action` -- GENAU die
/// Funktion, die auch `NetArenaAgent::decide` (die echte Arena-/Referee-
/// In-Process-Seite) verwendet, keine zweite Auswahl-Logik -- und gibt die
/// gewaehlte Aktion im `serialize::action_to_dict`-Schema zurueck (== dem
/// Schema, gegen das `RefereeGame::drafting_apply_external` matcht).
///
/// NUR fuer Drafting-Entscheidungen (harter Fehler sonst) -- Start-
/// platzierung und Tiling loest der Referee-Prozess selbst auf
/// (`RefereeGame::advance_to_decision`), nicht der Worker (par.8:
/// "Regel-Autoritaet" bleibt bei der aktuellen Engine).
///
/// KERNBEWEIS-FIX FORK A (PREREG_agent_encapsulation.md par.8b, Nutzer-
/// Entscheid 2026-08-23): `referee::choose_drafting_action_json`
/// rekonstruiert den Zustand jetzt ueber `serialize::json_to_state_exact`
/// -- `state_json` MUSS deshalb die fuenf `*_exact`-Felder tragen (vier
/// Reihenfolgen PLUS `pending_dome_choice_exact`, par.8d,
/// `serialize::state_to_json_exact`/`RefereeGame::state_json`), harter
/// Fehler sonst. Ein `state_json` aus der ALTEN, einfachen `state_to_json`
/// (z.B. ein historischer `frozen_eval_set.pkl`-Schnappschuss ohne diese
/// Felder) wird deshalb NICHT mehr akzeptiert -- der fruehere, domain-
/// getrennte Rekonstruktions-RNG (par.8a-Fix, `seed ^ RECON_DISTINGUISHER`)
/// ist damit ersatzlos entfallen (er loeste nur die Vorbelastung EINER
/// RNG-basierten Neumischung, die es fuer diese vier Felder jetzt nicht mehr
/// gibt). Der Such-RNG (`rng` in `net_arena_choose_action`) startet weiterhin
/// FRISCH aus `seed`, byte-identisch zum In-Process-Pfad (`RefereeGame::
/// drafting_decide_and_apply_inprocess`).
///
/// `value`: roher Netz-Wert (Value-Kopf, EIN Forward-Pass auf dem
/// VOR-Zug-Zustand) -- KEIN durchsuchtes Root-Q, rein informativ.
///
/// PER-ENTSCHEIDUNG-Protokoll (par.8d, PREREG_agent_encapsulation.md): trifft
/// GENAU EINE Drafting-Entscheidung je Aufruf -- kein `rot_seed`-Parameter
/// mehr (par.8c-Fix entfaellt ersatzlos, siehe
/// `referee::choose_drafting_action_json`-Doku).
#[pyfunction]
#[pyo3(signature = (state_json, model_path, sims, c_puct, seed, spec=None))]
fn net_arena_choice_state_json(
    state_json: String,
    model_path: String,
    sims: u32,
    c_puct: f64,
    seed: u64,
    spec: Option<String>,
) -> PyResult<String> {
    // EINMALIGES Laden (kein Cache) -- fuer Stapelaufrufe (z.B. beim Bau von
    // `golden_probe.json`) ausreichend. Der WORKER-Prozess (viele Zuege
    // hintereinander) nutzt stattdessen `referee::FrozenWorkerEngine`
    // (Modell+Spec EINMAL geladen, siehe dortiger Performance-Kommentar) --
    // dieselbe Auswahl-Logik (`referee::choose_drafting_action_json`), keine
    // zweite Kopie.
    let net = crate::net::Net::load_auto(&model_path)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("Netz konnte nicht geladen werden: {e}")))?;
    let search_config = resolve_search_config(spec)?;
    let action = crate::referee::choose_drafting_action_json(&net, &search_config, &state_json, sims, c_puct, seed)?;
    // `value` bewusst NICHT ueber einen zusaetzlichen `net.eval`-Aufruf: der
    // globale `features::state_to_features`-Helfer liefert IMMER das flache
    // 708er-Legacy-Layout (siehe `PyGame::features`-Dokumentation), waehrend
    // 2D-Modelle (u.a. v21_2d_brierbest) ein Modell-eigenes Layout erwarten
    // -- ein Fehlversuch hat das GEMESSEN (Panic "range end index 2736 out
    // of range for slice of length 708" beim Aufbau von golden_probe.json,
    // 2026-08-23). `value` bleibt deshalb bis auf Weiteres `null`
    // (rein informatives Feld, siehe Doku oben -- der Referee validiert nur
    // `action`).
    let value: Option<f32> = None;
    Ok(json!({ "action": action, "value": value }).to_string())
}

/// Wurzelbericht der ARENA-Suche auf gespeicherten Drafting-Zustaenden (PREREG_entity_g3_experiment_plan.md
/// par.12a, Sonde Zielqualitaet). Stapelvariante: Netz und Spec einmal geladen, je Zustand eigener Seed.
///
/// Dieselbe Maschinerie wie `net_arena_choice_state_json` (`referee::choose_drafting_action_json` ->
/// `self_play::net_arena_choose_action_with_tree`): Zustand ueber `json_to_state_exact` (die `*_exact`-Felder
/// sind Pflicht), `resolve_search_config(spec)` (damit greifen `single_pass_other_val` und die Sims-Zuteilung der
/// Spec), Sims ueber `round_adjusted_base_sims` und `net_effective_sims`, frischer `StdRng` aus dem Seed, und die
/// Suche selbst ist `net_mcts::net_search_root_report` (Rumpf von `net_search_drafting_action`, zusaetzlich mit
/// Wurzelauslesung). Beleg der Gleichheit: Test `root_report_chosen_equals_arena_choice`.
///
/// Rueckgabe je Zustand ein JSON-String: `{"round", "n_actions", "sims_effective", "chosen", "chosen_id",
/// "preference", "root_q", "root_win_p", "children": [{"action_id", "action", "visits", "q", "completed_q",
/// "prior", "untried"}]}`. `preference` ist der Bauer-Vorzug (die Arena haette dann OHNE Suche diesen Zug
/// gespielt; `chosen` bleibt der Suchzug). Bei nur einer legalen Aktion: `children` leer, `chosen` diese
/// Aktion. Fehler je Zustand: `{"error": "..."}`. `threads` 0 = alle Kerne, sonst eigener rayon-Pool.
#[pyfunction]
#[pyo3(signature = (states_json, model_path, sims, c_puct, seeds, spec=None, threads=0))]
fn net_search_root_report_states_json_batch(
    states_json: Vec<String>,
    model_path: String,
    sims: u32,
    c_puct: f64,
    seeds: Vec<u64>,
    spec: Option<String>,
    threads: usize,
) -> PyResult<Vec<String>> {
    use pyo3::exceptions::PyValueError;
    if seeds.len() != states_json.len() {
        return Err(PyValueError::new_err(format!(
            "seeds ({}) und states_json ({}) sind verschieden lang",
            seeds.len(),
            states_json.len()
        )));
    }
    let net = crate::net::Net::load_auto(&model_path)
        .map_err(|e| PyValueError::new_err(format!("Netz konnte nicht geladen werden: {e}")))?;
    let search_config = resolve_search_config(spec)?;
    let one = |sj: &String, seed: &u64| -> String {
        match root_report_one(&net, &search_config, sj, sims, c_puct, *seed) {
            Ok(v) => v.to_string(),
            Err(e) => json!({ "error": e }).to_string(),
        }
    };
    use rayon::prelude::*;
    let out: Vec<String> = if threads == 0 {
        states_json.par_iter().zip(seeds.par_iter()).map(|(s, d)| one(s, d)).collect()
    } else {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .map_err(|e| PyValueError::new_err(format!("rayon-Pool: {e}")))?;
        pool.install(|| states_json.par_iter().zip(seeds.par_iter()).map(|(s, d)| one(s, d)).collect())
    };
    Ok(out)
}

/// par.12b Stufe 1 (`PREREG_entity_g3_experiment_plan.md`): Blattwerte der Wurzel und aller Kinder je Drafting-Zustand
/// in beiden Pass-Modi, ohne Suche (`net_mcts::leaf_children_report`). Rein additiv. Rueckgabe je Zustand ein
/// JSON-String oder `{"error": ...}`; `seed` je Zustand = `seeds[i]` (nur fuer den RNG-Parameter von `make_node`).
#[pyfunction]
#[pyo3(signature = (states_json, model_path, seeds, spec=None, threads=0))]
fn net_leaf_children_states_json_batch(
    states_json: Vec<String>,
    model_path: String,
    seeds: Vec<u64>,
    spec: Option<String>,
    threads: usize,
) -> PyResult<Vec<String>> {
    use pyo3::exceptions::PyValueError;
    if seeds.len() != states_json.len() {
        return Err(PyValueError::new_err("seeds und states_json sind verschieden lang"));
    }
    let net = crate::net::Net::load_auto(&model_path)
        .map_err(|e| PyValueError::new_err(format!("Netz konnte nicht geladen werden: {e}")))?;
    let search_config = resolve_search_config(spec)?;
    let one = |sj: &String, seed: &u64| -> String {
        match crate::net_mcts::leaf_children_report(&net, &search_config, sj, *seed) {
            Ok(v) => v.to_string(),
            Err(e) => json!({ "error": e }).to_string(),
        }
    };
    use rayon::prelude::*;
    let out: Vec<String> = if threads == 0 {
        states_json.par_iter().zip(seeds.par_iter()).map(|(s, d)| one(s, d)).collect()
    } else {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .map_err(|e| PyValueError::new_err(format!("rayon-Pool: {e}")))?;
        pool.install(|| states_json.par_iter().zip(seeds.par_iter()).map(|(s, d)| one(s, d)).collect())
    };
    Ok(out)
}

/// Ein Zustand von [`net_search_root_report_states_json_batch`]; eigene Funktion, damit der Test sie ohne
/// Python-Laufzeit aufrufen kann.
pub(crate) fn root_report_one(
    net: &crate::net::Net,
    search_config: &crate::net_mcts::SearchConfig,
    state_json: &str,
    sims: u32,
    c_puct: f64,
    seed: u64,
) -> Result<serde_json::Value, String> {
    use rand::rngs::StdRng;
    use rand::SeedableRng;
    let parsed: serde_json::Value =
        serde_json::from_str(state_json).map_err(|e| format!("state_json: JSON-Parse-Fehler: {e}"))?;
    let state = crate::serialize::json_to_state_exact(&parsed)?;
    if state.phase != crate::state::Phase::Drafting || state.players.iter().any(|p| p.start_tile_pending) {
        return Err("kein Drafting-Entscheid".to_string());
    }
    let actions = crate::game::drafting_actions(&state);
    let mut rng = StdRng::seed_from_u64(seed);
    let preference = crate::self_play::builder_drafting_preference(&state);
    let id_of = |a: &crate::moves::Action| crate::self_play::action_to_id_direct(&state, a);
    if actions.len() == 1 {
        let a = &actions[0];
        return Ok(json!({
            "round": state.round_number, "n_actions": 1, "sims_effective": 0,
            "chosen": crate::serialize::action_to_dict(a), "chosen_id": id_of(a),
            "preference": preference.as_ref().map(crate::serialize::action_to_dict),
            "root_q": serde_json::Value::Null, "root_win_p": serde_json::Value::Null, "children": [],
        }));
    }
    let base = crate::net_mcts::round_adjusted_base_sims(&state, sims, search_config);
    let s = crate::net_mcts::net_effective_sims(base, actions.len());
    let rep = crate::net_mcts::net_search_root_report(net, &state, s, c_puct, &mut rng, search_config)?;
    let chosen = rep.chosen.clone().unwrap_or_else(|| actions[0].clone());
    let children: Vec<serde_json::Value> = rep
        .children
        .iter()
        .map(|c| {
            json!({
                "action_id": id_of(&c.action), "action": crate::serialize::action_to_dict(&c.action),
                "visits": c.visits, "q": c.q, "completed_q": c.completed_q, "prior": c.prior, "untried": c.untried,
            })
        })
        .collect();
    Ok(json!({
        "round": state.round_number, "n_actions": actions.len(), "sims_effective": s,
        "chosen": crate::serialize::action_to_dict(&chosen), "chosen_id": id_of(&chosen),
        "preference": preference.as_ref().map(crate::serialize::action_to_dict),
        "root_q": rep.root_q, "root_win_p": rep.root_win_p, "children": children,
    }))
}

/// Drafting-Entscheidung einer NETZLOSEN Heuristik-Seite fuer einen extern
/// gespeicherten Zustand -- das Gegenstueck zu
/// [`net_arena_choice_state_json`] fuer eingefrorene Heuristik-Artefakte.
///
/// Eine Heuristik hat kein ONNX; ihr Verhalten steckt vollstaendig im Wheel.
/// Der bestehende Worker-Pfad verlangte ein `model_path` und war fuer sie
/// damit verschlossen (Nutzer-Auftrag 2026-08-26: gefrorene Agenten sollen
/// gegeneinander spielen, nicht nur Korpora erzeugen).
///
/// Die VARIANTE kommt aus der Spec-Datei, nicht aus einem Parameter. Das ist
/// der Punkt der Kapselung: ein Artefakt, das sich selbst beschreibt, kann
/// nicht mehr versehentlich als etwas anderes gespielt werden. `spec=None`
/// faellt auf `SearchConfig::from_env()` und damit auf `hv1` zurueck --
/// zulaessig fuer den Anker, aber ein Artefakt gehoert MIT seiner Spec
/// gefahren.
///
/// Gleiche Zusagen wie beim Netz-Gegenstueck: `state_json` muss die
/// `*_exact`-Felder tragen, der Seed ist explizit (der Referee gibt
/// `pending_search_seed()` vor), Rueckgabe im `action_to_dict`-Schema, gegen
/// das `RefereeGame::drafting_apply_external` matcht, und NUR
/// Drafting-Entscheidungen (harter Fehler sonst).
#[pyfunction]
#[pyo3(signature = (state_json, sims, c_puct, seed, spec=None))]
fn heuristic_arena_choice_state_json(
    state_json: String,
    sims: u32,
    c_puct: f64,
    seed: u64,
    spec: Option<String>,
) -> PyResult<String> {
    let search_config = resolve_search_config(spec)?;
    let action = crate::referee::choose_heuristic_drafting_action_json(
        &search_config, &state_json, sims, c_puct, seed,
    )?;
    Ok(json!({ "action": action, "value": Option::<f32>::None }).to_string())
}

/// Tiling-Schritt eines gefrorenen Agenten fuer einen extern gespeicherten
/// Zustand. Rueckgabe im Schema, gegen das `RefereeGame::tiling_apply_external`
/// prueft.
///
/// Die Variante kommt aus der Spec, das Tiling-Netz (falls die Variante eines
/// braucht) aus dem Artefakt. Ohne diesen Einstieg kachelt eine gefrorene
/// Heuristik im Referee-Pfad als `hv1` -- also als etwas anderes, als sie ist.
#[pyfunction]
#[pyo3(signature = (state_json, spec=None, model_path=None))]
fn tiling_choice_state_json(
    state_json: String,
    spec: Option<String>,
    model_path: Option<String>,
) -> PyResult<String> {
    let search_config = resolve_search_config(spec)?;
    let net = match model_path {
        Some(p) => Some(crate::net::Net::load_auto(&p).map_err(|e| {
            pyo3::exceptions::PyValueError::new_err(format!("Netz konnte nicht geladen werden: {e}"))
        })?),
        None => None,
    };
    let step = crate::referee::choose_tiling_step_json(&search_config, &state_json, net.as_ref())?;
    Ok(step.to_string())
}

/// Offline-Sonde S0-Vergleich (`tools/probes/tiling_choice_compare.py`): je
/// Tiling-Stellung der Runden 1-4 waehlt jedes Netz per S0 einen Abschluss ueber
/// DIESELBE Aufzaehlung (`enumerate_tiling_completions`, einmal je Stellung);
/// berichtet werden Abschluss, Punkte, Chips, belegte Zellen und getilte Reihen.
///
/// Gewaehlt wird wie in `self_play::resolve_tiling_step_value_select`
/// (`select_completion_by_value` mit `value_select_win_prob`). S0 ersetzt in
/// Runde 1-4 alle Loeser-Zweige; Huelle (`EnvelopeTilingParams::OFF`), Variante
/// (`Hv1`) und Stichentscheid (`NET_TILING_TIEBREAK_DEFAULT`) wirken nur auf den
/// mitgerechneten Bestand (`solver`), nicht auf die S0-Wahl. Der Bestand wird je
/// Netz gerechnet (der Stichentscheid liest das Netz); `solver` auf oberster
/// Ebene ist der des ersten Netzes.
///
/// WICHTIG: das ist der Abschluss am TILING-BEGINN. Das Spiel fragt je Schritt
/// neu an; die Neuplanung ist konsistent (siehe `resolve_tiling_step_value_select`),
/// der hier berichtete Abschluss ist also das, was S0 anpeilt.
///
/// Ausgabe: JSON-Liste, je Zustand `round`, `player`, `completions`,
/// `budget_exhausted`, `cap_hit`, `empty`, `solver` (Debug-String des
/// Bestands-Schritts), `nets` (je Netz: `first_step`, `points`, `chips_before`,
/// `chips_after`, `holds_usable_chips`, `placed_cells` [slot_row, slot_col,
/// space_index], `rows_tiled`, `solver_first_step`, `same_as_solver_first_step`)
/// und `same_completion` (Matrix `[i][j]`, CompletionKey-Gleichheit; bei
/// leerer Aufzaehlung alle `true`).
///
/// `rows_tiled`: Musterreihe `r` zaehlt als getilt, wenn sie im Ausgangszustand
/// Fliesen hielt und im Abschluss leer ist (Platzierung leert die Reihe; Chips
/// allein fuegen nur Phantom-Fliesen hinzu und leeren nie).
#[pyfunction]
fn tiling_s0_compare_batch_json(states_json: Vec<String>, model_paths: Vec<String>) -> PyResult<String> {
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    use crate::tiling_enumeration::{completion_key, enumerate_tiling_completions, select_completion_by_value};

    let mut nets = Vec::with_capacity(model_paths.len());
    for p in &model_paths {
        nets.push(
            crate::net::Net::load_auto(p)
                .map_err(|e| PyValueError::new_err(format!("Netz {p} konnte nicht geladen werden: {e}")))?,
        );
    }
    let mut out_rows: Vec<serde_json::Value> = Vec::with_capacity(states_json.len());
    for (idx, sj) in states_json.iter().enumerate() {
        let parsed: serde_json::Value = serde_json::from_str(sj)
            .map_err(|e| PyValueError::new_err(format!("Zustand {idx}: JSON-Parse-Fehler: {e}")))?;
        let mut rng = StdRng::seed_from_u64(0);
        let state = crate::serialize::json_to_state(&parsed, &mut rng)
            .map_err(|e| PyValueError::new_err(format!("Zustand {idx}: {e}")))?;
        if state.phase != crate::state::Phase::Tiling || !(1..=4).contains(&state.round_number) {
            return Err(PyValueError::new_err(format!(
                "Zustand {idx}: erwartet Phase Tiling in Runde 1-4, gefunden {:?} in Runde {}",
                state.phase, state.round_number
            )));
        }
        let pi = state.current_player;
        if pi >= state.players.len() {
            return Err(PyValueError::new_err(format!("Zustand {idx}: player {pi} ausserhalb")));
        }
        let enumeration = enumerate_tiling_completions(&state, pi);
        let env = crate::envelope::EnvelopeTilingParams::OFF;
        let variant = crate::mcts::HeuristicVariant::Hv1;
        let tiebreak = crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT;
        let before = &state.players[pi];
        let chips_before = before.bonus_chips.len();

        let mut chosen_idx: Vec<Option<usize>> = Vec::with_capacity(nets.len());
        let mut net_rows: Vec<serde_json::Value> = Vec::with_capacity(nets.len());
        let mut solver_first: Option<String> = None;
        for (ni, net) in nets.iter().enumerate() {
            let stock = crate::self_play::resolve_tiling_step_with_variant(&state, pi, Some(net), &env, variant, tiebreak);
            let stock_str = format!("{stock:?}");
            if ni == 0 {
                solver_first = Some(stock_str.clone());
            }
            let evaluator = |s: &crate::state::GameState| crate::self_play::value_select_win_prob(net, s, pi);
            let pick = select_completion_by_value(&enumeration.completions, &evaluator).map(|(i, _)| i);
            chosen_idx.push(pick);
            let Some(i) = pick else {
                net_rows.push(json!({
                    "first_step": serde_json::Value::Null,
                    "empty": true,
                    "solver_first_step": stock_str,
                }));
                continue;
            };
            let c = &enumeration.completions[i];
            let after = &c.final_state.players[pi];
            let mut placed_cells: Vec<[usize; 3]> = Vec::new();
            for sr in 0..3 {
                for sc in 0..3 {
                    if let Some(slot_after) = &after.dome_grid.dome_slots[sr][sc] {
                        let slot_before = before.dome_grid.dome_slots[sr][sc].as_ref();
                        for (si, sp) in slot_after.spaces.iter().enumerate() {
                            let was = slot_before
                                .and_then(|s| s.spaces.get(si))
                                .is_some_and(|b| b.placed_color.is_some() || b.placed_special);
                            let now = sp.placed_color.is_some() || sp.placed_special;
                            if now && !was {
                                placed_cells.push([sr, sc, si]);
                            }
                        }
                    }
                }
            }
            let rows_tiled: Vec<usize> = (0..before.pattern_lines.len())
                .filter(|&r| {
                    !before.pattern_lines[r].tiles.is_empty()
                        && after.pattern_lines.get(r).is_some_and(|l| l.tiles.is_empty())
                })
                .collect();
            let first_str = format!("{:?}", c.first_step);
            net_rows.push(json!({
                "first_step": first_str,
                "empty": false,
                "points": c.points,
                "chips_before": chips_before,
                "chips_after": after.bonus_chips.len(),
                "holds_usable_chips": crate::self_play::holds_usable_chips(after),
                "placed_cells": placed_cells,
                "rows_tiled": rows_tiled,
                "solver_first_step": stock_str,
                "same_as_solver_first_step": c.first_step == stock,
            }));
        }
        let same_completion: Vec<Vec<bool>> = chosen_idx
            .iter()
            .map(|a| {
                chosen_idx
                    .iter()
                    .map(|b| match (a, b) {
                        (Some(x), Some(y)) => {
                            completion_key(&enumeration.completions[*x].final_state, pi)
                                == completion_key(&enumeration.completions[*y].final_state, pi)
                        }
                        (None, None) => true,
                        _ => false,
                    })
                    .collect()
            })
            .collect();
        out_rows.push(json!({
            "round": state.round_number,
            "player": pi,
            "completions": enumeration.completions.len(),
            "budget_exhausted": enumeration.budget_exhausted,
            "cap_hit": enumeration.cap_hit,
            "empty": enumeration.completions.is_empty(),
            "solver": solver_first,
            "nets": net_rows,
            "same_completion": same_completion,
        }));
    }
    Ok(serde_json::Value::Array(out_rows).to_string())
}

/// Startsetzung eines gefrorenen Agenten. Rueckgabe im Schema, gegen das
/// `RefereeGame::start_placement_apply_external` prueft.
///
/// `pi` kommt aus `RefereeGame::pending_start_placement_player()`, NICHT aus
/// `current_player()`: in dieser Phase kann der Nicht-Starter zuerst dran sein.
/// `game_seed` aus `RefereeGame::game_seed()` -- `hv2` waehlt unter
/// mehreren Kandidaten seed-basiert.
/// `model_path`/`sims` (`PREREG_start_dome_choice.md` par.9c): nur noetig,
/// wenn die Spec `start_by_search == 1` traegt -- dann sucht diese Seite ihre
/// Startsetzung mit dem angegebenen Netz. Beide weggelassen (jeder
/// Bestandsaufrufer, u.a. `tools/frozen_referee_match.py`) = Handregel wie
/// bisher, kein Netzladen.
#[pyfunction]
#[pyo3(signature = (state_json, pi, game_seed, spec=None, model_path=None, sims=None))]
fn start_placement_choice_state_json(
    state_json: String,
    pi: usize,
    game_seed: u64,
    spec: Option<String>,
    model_path: Option<String>,
    sims: Option<u32>,
) -> PyResult<String> {
    let search_config = resolve_search_config(spec)?;
    // Netz NUR laden, wenn der Knopf es ueberhaupt braucht -- ein ~9 MB ONNX
    // je Startsetzung waere sonst reine Ladezeit (dieselbe Falle wie in
    // `FrozenWorkerEngine::tiling`).
    let net = match (search_config.start_by_search, &model_path) {
        (1, Some(p)) => Some(
            crate::net::Net::load_auto(p)
                .map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?,
        ),
        _ => None,
    };
    let p = crate::referee::choose_start_placement_json(
        &search_config,
        &state_json,
        pi,
        game_seed,
        net.as_ref(),
        sims.unwrap_or(crate::referee::START_SEARCH_DEFAULT_SIMS),
    )?;
    Ok(p.to_string())
}

/// Wertungsplatten-Endwertung für einen extern gespeicherten Zustand (z.B.
/// ein Self-Play-Record `state`-Feld, `json.dumps(record["state"])`) --
/// reine additive Lesefunktion für die Wertungsplatten-Diagnose (2026-07-26,
/// Nutzer-Verdacht "die KI ignoriert die Wertungsplatten"), berührt keine
/// bestehende Suche/Produktion. Siehe `serialize::end_scoring_from_state`
/// für die exakte Begründung, warum das Ergebnis (anders als z.B.
/// `estimated_score`) für JEDEN validen Zustand EXAKT ist (nicht nur eine
/// Näherung). Gibt `{"player_0": {"details":[{id,name,emoji,desc,score},…],
/// "total": N}, "player_1": {…}}` zurück.
#[pyfunction]
#[pyo3(signature = (state_json, tile_ids, seed=None))]
fn end_scoring_from_state_json(
    state_json: String,
    tile_ids: Vec<usize>,
    seed: Option<u64>,
) -> PyResult<String> {
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    let mut rng = StdRng::seed_from_u64(seed.unwrap_or(0));
    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    let result = crate::serialize::end_scoring_from_state(&parsed, &tile_ids, &mut rng)
        .map_err(PyValueError::new_err)?;
    Ok(result.to_string())
}

/// E4-Export (`evaluations/PREREG_evaluator_pretests.md` par.5a/par.5c): je
/// legalem Steinzug des Spielers am Zug die Folge auf der Zielmusterreihe --
/// reine LESEFUNKTION, aendert nichts an Suche, Self-Play oder Wertung.
///
/// Warum in Rust: die Regel "wie viele Steine nimmt ein Zug" (Sonne nimmt alle
/// einer Farbe, Aktion C nimmt die obersten einer Farbe ueber ALLE Mondbereiche,
/// Startspielerstein, Strafleiste mit Turm-Ueberlauf) wird NICHT nachgebaut
/// (CLAUDE.md Regel 0, Ausloeser 3). Jeder Zug laeuft auf einem KLON durch
/// `execution::execute_move`, genau die Ausfuehrung, die auch
/// `Game::apply_drafting` fuer einen Steinzug benutzt (game.rs, Zweig
/// `Action::Stone` ohne Mondknoten). NICHT ueber `apply_drafting` selbst: das
/// schliesst nach dem letzten Zug der Phase `check_phase_transition` an und
/// schiebt unplatzierbare Reihen auf die Strafleiste
/// (`process_unplaceable_rows`) -- das waere eine FOLGE des Phasenwechsels,
/// nicht des Zugs, und verfaelschte `tiles_into_row`/`overflow_to_floor`.
/// Mondknoten (Weg A) sind im rekonstruierten Zustand ohnehin aus
/// (`json_to_state` setzt `extended_action_nodes = false`).
///
/// Legale Zuege: `game::drafting_actions` (dieselbe Quelle wie Suche und
/// Self-Play), gefiltert auf `Action::Stone`. Sonnenzuege aus kleinen Fabriken
/// kommen dort je Mondreihenfolge mehrfach vor; die Reihenfolge aendert nur den
/// Mondstapel, nicht die Musterreihe -- es bleibt je (Quelle, Fabrik, Farbe,
/// Reihe) der ERSTE Eintrag.
///
/// Ausgabe: JSON-Array, je Zug
/// `{player, source, factory_id, color, row, action, tiles_taken,
///   tiles_into_row, overflow_to_floor, floor_slots_filled, to_tower,
///   row_fill_before, row_capacity, row_full_after, took_first_player_marker}`.
/// * `source`: Schreibweise wie `py.rs::parse_source` (`SMALL_FACTORY_SUN`, ...);
///   `factory_id` `null` bei grosser Fabrik und Aktion C.
/// * `row`: 0..5 Musterreihe, `-1` = direkt auf die Strafleiste. Dann sind
///   `row_fill_before`, `row_capacity`, `row_full_after` `null` und
///   `tiles_into_row = 0`.
/// * `overflow_to_floor`: Steine DIESES Zugs, die nicht in der Reihe landen
///   (Strafleiste plus, falls sie voll ist, Turm) =
///   `floor_slots_filled + to_tower`. Beim direkten Strafleisten-Zug alle.
/// * `tiles_taken = tiles_into_row + overflow_to_floor` (Erhaltung; gemessen
///   als Summe der drei Zuwaechse, nicht nachgerechnet).
/// * `action`: `self_play::action_to_env_dict` des Zugs, damit Python gegen
///   `valid_actions`/`policy` eines Records joinen kann.
/// * Nicht-Drafting-Phase oder ausstehende Startkuppel: leeres Array.
///
/// Rueckweg JSON -> Zustand: `serialize::json_to_state`. Fuer die Steinzahl
/// verliert er nichts: Fabriken (Sonne, Mondstapel in Reihenfolge), grosse
/// Fabrik samt Marker, Musterreihen samt `phantom_count`, Strafleiste und
/// Turm-Farbzaehler stehen woertlich im Record; neu gemischt werden nur
/// Beutel, Kuppelstapel und verdeckte Chips, die ein Steinzug nicht liest.
/// ABER: `pending_dome_choice`, `pending_moon_order` und
/// `pending_return_order` serialisiert `state_to_json` nicht (serialize.rs,
/// Kategorie 3). Ein Record mitten in einer solchen Wahl wird als "Drafting
/// frei" rekonstruiert und liefert hier Steinzuege, die im echten Zustand
/// NICHT legal waren. Solche Records erkennt der Aufrufer an ihrem
/// `valid_actions`-Feld (aus dem echten Zustand): enthaelt es keinen
/// Steinzug, ist das Ergebnis hier zu verwerfen.
#[pyfunction]
fn stone_move_outcomes_from_json(state_json: String) -> PyResult<String> {
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    // Fester Seed: der RNG mischt nur verdeckte Sammlungen, die kein Steinzug
    // liest -- das Ergebnis haengt nicht von ihm ab.
    let mut rng = StdRng::seed_from_u64(0);
    let state = crate::serialize::json_to_state(&parsed, &mut rng).map_err(PyValueError::new_err)?;
    Ok(serde_json::Value::Array(stone_move_outcomes(&state)).to_string())
}

/// Schreibweise der Quelle wie `py.rs::parse_source`.
fn take_source_name(source: crate::moves::TakeSource) -> &'static str {
    use crate::moves::TakeSource;
    match source {
        TakeSource::SmallFactorySun => "SMALL_FACTORY_SUN",
        TakeSource::SmallFactoryMoon => "SMALL_FACTORY_MOON",
        TakeSource::LargeFactorySun => "LARGE_FACTORY_SUN",
        TakeSource::LargeFactoryMoon => "LARGE_FACTORY_MOON",
    }
}

/// Rumpf von [`stone_move_outcomes_from_json`] auf einem fertigen Zustand
/// (testbar ohne Python). Beschreibung der Felder dort.
pub(crate) fn stone_move_outcomes(state: &crate::state::GameState) -> Vec<serde_json::Value> {
    use crate::moves::{Action, TakeSource};
    use crate::tile::TileColor;

    if state.phase != crate::state::Phase::Drafting
        || state.players.iter().any(|p| p.start_tile_pending)
    {
        return Vec::new();
    }
    let pi = state.current_player;
    let mut seen: Vec<(TakeSource, Option<usize>, TileColor, i32)> = Vec::new();
    let mut out: Vec<serde_json::Value> = Vec::new();
    for action in crate::game::drafting_actions(state) {
        let Action::Stone(m) = &action else { continue };
        let key = (m.take.source, m.take.factory_id, m.take.color, m.place.row_index);
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);

        let row = m.place.row_index;
        let row_idx = usize::try_from(row).ok();
        let mut probe = state.clone();
        let row_fill_before = row_idx.map(|r| probe.players[pi].pattern_lines[r].tiles.len());
        let row_capacity = row_idx.map(|r| probe.players[pi].pattern_lines[r].capacity());
        let floor_before = probe.players[pi].broken_tiles.len();
        let tower_before = probe.tower.tiles.len();
        let marker_before = probe.players[pi].holds_first_player_marker;

        crate::execution::execute_move(&mut probe, m);

        let row_fill_after = row_idx.map(|r| probe.players[pi].pattern_lines[r].tiles.len());
        let tiles_into_row = match (row_fill_before, row_fill_after) {
            (Some(b), Some(a)) => a.saturating_sub(b),
            _ => 0,
        };
        let floor_slots_filled = probe.players[pi].broken_tiles.len().saturating_sub(floor_before);
        let to_tower = probe.tower.tiles.len().saturating_sub(tower_before);
        let overflow_to_floor = floor_slots_filled + to_tower;
        let row_full_after = row_idx.map(|r| probe.players[pi].pattern_lines[r].is_complete());
        let took_marker = !marker_before && probe.players[pi].holds_first_player_marker;

        out.push(json!({
            "player": pi,
            "source": take_source_name(m.take.source),
            "factory_id": m.take.factory_id,
            "color": m.take.color.value(),
            "row": row,
            "action": crate::self_play::action_to_env_dict(state, &action),
            "tiles_taken": tiles_into_row + overflow_to_floor,
            "tiles_into_row": tiles_into_row,
            "overflow_to_floor": overflow_to_floor,
            "floor_slots_filled": floor_slots_filled,
            "to_tower": to_tower,
            "row_fill_before": row_fill_before,
            "row_capacity": row_capacity,
            "row_full_after": row_full_after,
            "took_first_player_marker": took_marker,
        }));
    }
    out
}

/// Vollendbarkeit der Plattengeometrien fuer einen extern gespeicherten Zustand
/// -- reine LESEFUNKTION fuer `PREREG_reachability_target.md` par.5 (Sperre vor
/// dem Zielwechsel: traegt das Vollendbarkeits-Label ueberhaupt Information, oder
/// ist es nahezu konstant?).
///
/// Der Label-Bauer sitzt in `neural_net.py`, das Praedikat in
/// `column_build.rs` (`pub(crate)`) -- dieser Wrapper ist die einzige Bruecke.
/// Additiv, aendert nichts an Suche, Self-Play oder Wertung.
///
/// Vorratsgroesse ist `color_supply::still_reachable_colors`, dieselbe, die auch
/// das Sicherheitsnetz des Spaltenbauers benutzt (`column_build.rs:643`) -- sie
/// zaehlt ueber die BRETTER beider Spieler und die Strafleisten, nutzt also nur
/// beobachtbare Information und kein verdecktes Beutelwissen.
///
/// Liefert JSON: `{columns:[bool;6], rows:[bool;6], diagonals:[bool;2],
/// col_fill:[u32;6], row_fill:[u32;6], diag_fill:[u32;2]}`. Die
/// Fuellstaende kommen mit, damit die Sperre nach Fortschritt aufschluesseln
/// kann, ohne den Zustand ein zweites Mal zu parsen.
#[pyfunction]
#[pyo3(signature = (state_json, player, seed=None))]
fn plate_completability_json(
    state_json: String,
    player: usize,
    seed: Option<u64>,
) -> PyResult<String> {
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    let mut rng = StdRng::seed_from_u64(seed.unwrap_or(0));
    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    let state = crate::serialize::json_to_state(&parsed, &mut rng).map_err(PyValueError::new_err)?;
    if player >= state.players.len() {
        return Err(PyValueError::new_err(format!("player {player} existiert nicht")));
    }
    let p = &state.players[player];
    let erreichbar = crate::color_supply::still_reachable_colors(&state, player);
    let feats = crate::scoring::player_scoring_features(p);

    // Zeilen/Diagonalen ueber dieselbe ZELL-Funktion wie die Spalten -- eine
    // Geometrie ist vollendbar, wenn alle ihre offenen Zellen es sind.
    let zelle_ok = |r: usize, c: usize| crate::column_build::cell_is_completable(p, r, c, &erreichbar);
    let spalten: Vec<bool> = (0..6)
        .map(|c| crate::column_build::column_is_completable(p, c, &erreichbar))
        .collect();
    let zeilen: Vec<bool> = (0..6).map(|r| (0..6).all(|c| zelle_ok(r, c))).collect();
    let diagonalen = vec![
        (0..6).all(|i| zelle_ok(i, i)),
        (0..6).all(|i| zelle_ok(i, 5 - i)),
    ];

    // Offene Zellen je Spalte, mit Farbbedarf und Vorratspuffer -- dieselbe
    // Rechnung wie `cell_is_completable` (column_build.rs:563), nur mit
    // ausgewiesenem Abstand statt Boolean. Verbraucher:
    // `PREREG_human_game_oracle_gap.md` par.4 (Farbbedarf der offenen Zellen)
    // und `PREREG_reachability_target.md` par.12 Arm P (Puffer =
    // erreichbar - Bedarf, bindende Zelle = Minimum ueber die Kette).
    // `color_idx` folgt `color_supply::color_index`, also `TileColor::NORMAL`.
    let col_open_cells: Vec<Vec<serde_json::Value>> = (0..6usize)
        .map(|c| {
            (0..6usize)
                .filter_map(|r| {
                    let Some(sp) = p.dome_grid.get_space(r, c) else {
                        return Some(serde_json::json!({"r": r, "kind": "empty_slot"}));
                    };
                    if sp.is_filled() {
                        return None;
                    }
                    match sp.space_type {
                        crate::dome::SpaceType::Wild => {
                            Some(serde_json::json!({"r": r, "kind": "wild"}))
                        }
                        crate::dome::SpaceType::Special => {
                            Some(serde_json::json!({"r": r, "kind": "special"}))
                        }
                        crate::dome::SpaceType::Normal => {
                            let Some(need) = sp.required_color else {
                                return Some(serde_json::json!({"r": r, "kind": "normal_frei"}));
                            };
                            let zeile = &p.pattern_lines[r];
                            let schon =
                                if zeile.color == Some(need) { zeile.tiles.len() as i64 } else { 0 };
                            let Some(i) = crate::color_supply::color_index(need) else {
                                return Some(serde_json::json!({"r": r, "kind": "normal_frei"}));
                            };
                            let benoetigt = (r as i64 + 1) - schon;
                            Some(serde_json::json!({
                                "r": r,
                                "kind": "normal",
                                "color_idx": i,
                                "need": benoetigt,
                                "buffer": erreichbar[i] - benoetigt,
                            }))
                        }
                    }
                })
                .collect()
        })
        .collect();

    Ok(serde_json::json!({
        "columns": spalten,
        "rows": zeilen,
        "diagonals": diagonalen,
        "col_fill": feats.col_fill.to_vec(),
        "row_fill": feats.row_fill.to_vec(),
        "diag_fill": feats.diag_fill.to_vec(),
        "verbleibend": erreichbar.to_vec(),
        "col_open_cells": col_open_cells,
    })
    .to_string())
}

/// Pfad-A-Eingangsgroessen des Wertungs-Shapings fuer einen extern
/// gespeicherten Zustand -- reine LESEFUNKTION fuer
/// `PREREG_shaping_scale_per_round.md` par.6 (Saettigungspruefung: Verteilung
/// von `E` je Pfad und je Runde, VOR jeder Zeile Umbau-Code). Pfad B ist
/// bereits gemessen (par.3a); dieser Export liefert die noch fehlende
/// Pfad-A-Seite.
///
/// Ausgegeben werden exakt die Groessen, die in `apply_scoring_shaping_full`
/// (`shaping.rs`) in `bei(x) = tanh(x / WERTUNG_SHAPING_SCALE)`
/// eingehen, mit den Laufzeit-Alphas (`scoring_shaping_alphas()`, Default 2)
/// und `round_gain = 0` (die Prereg registriert ROUND_GAIN fest auf 0):
/// `wertung_e[k]` je Kriterium 0..8 (unabhaengig davon, ob die Platte liegt --
/// `active_tile_ids` sagt, welche liegen), `unlock_beta` (k6-Bonusanteil,
/// zahlt ungegatet), `floor_penalty` (Strafleisten-Gegenterm) und
/// `tiling_potenzial` (Rundenend-Solverscore minus aktueller Score).
#[pyfunction]
#[pyo3(signature = (state_json, player, seed=None))]
fn scoring_shaping_e_json(state_json: String, player: usize, seed: Option<u64>) -> PyResult<String> {
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    let mut rng = StdRng::seed_from_u64(seed.unwrap_or(0));
    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    let state = crate::serialize::json_to_state(&parsed, &mut rng).map_err(PyValueError::new_err)?;
    if player >= state.players.len() {
        return Err(PyValueError::new_err(format!("player {player} existiert nicht")));
    }
    let p = &state.players[player];
    let alphas = crate::net_mcts::scoring_shaping_alphas();

    let wertung_e: Vec<f64> = (0..8usize)
        .map(|k| {
            crate::scoring::scoring_progress_per_criterion(p, &[k], &alphas, state.round_number, 0.0)
        })
        .collect();
    let unlock_beta = crate::scoring::unlock_progress_beta(p, &state.scoring_tile_ids, alphas[6]);
    let floor_penalty = crate::round_end::projected_unplaceable_penalty(p) as f64;
    let tiling_potenzial =
        (crate::tiling_solver::solve_round_final_score(&state, player) - p.score) as f64;

    Ok(serde_json::json!({
        "round": state.round_number,
        "active_tile_ids": state.scoring_tile_ids.iter().map(|&id| id as u64).collect::<Vec<_>>(),
        "wertung_e": wertung_e,
        "unlock_beta": unlock_beta,
        "floor_penalty": floor_penalty,
        "tiling_potenzial": tiling_potenzial,
    })
    .to_string())
}

/// Aufgabe 2026-08-23 (Vierer-Vergleich R5-Loeser-Kalibrierung,
/// `PREREG_r5_solver_split.md` par.3d): wertet die E_k-Plattenpunkte
/// (`scoring::expected_plate_points_conj`) fuer BEIDE Spieler aus einem
/// EXTERN (Torch, ausserhalb der Suche) berechneten rohen Ownership-Kopf-
/// Ausgang aus -- reine Formel-Auswertung, kein Netz-Forward-Pass und keine
/// Suche hier. Existiert additiv NEBEN `apply_ownership_shaping_full`
/// (net_mcts.rs), weil dort nur der GESHAPTE Suchwert (tanh-gedaempfter
/// Shift) rauskommt, nicht die rohen E_k selbst -- fuer den Vierer-Vergleich
/// wird aber der rohe erwartete Punktestand je Kriterium gebraucht.
///
/// `ownership` muss 140 breit sein (2*(36 Feldwahrsch. + 34 Konjunktions-
/// Atome), siehe `net_mcts.rs::apply_ownership_shaping_full`-Kommentar zur
/// Vektor-Aufteilung) -- ein schmalerer Kopf ist hier ein HARTER Fehler
/// (kein stiller Produktform-Rueckfall wie im Suchpfad): der Aufruf-Kontext
/// braucht Gewissheit, dass der Konjunktionspfad tatsaechlich griff, nicht
/// nur "griff, falls der Kopf breit genug war".
///
/// Layout (identisch zu `apply_ownership_shaping_full`): `ownership[0:36]`
/// = p_own des ZIEHENDEN Spielers (`state.current_player`), `[36:72]` =
/// p_own des anderen, `[72:106]` = p_conj des ziehenden, `[106:140]` =
/// p_conj des anderen. `player` im Rueckgabe-JSON ist der ABSOLUTE
/// Spielerindex (0/1), nicht "ego/gegner".
#[pyfunction]
fn ownership_ek_plate_points_json(state_json: String, ownership: Vec<f64>) -> PyResult<String> {
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    let mut rng = StdRng::seed_from_u64(0);
    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    let state = crate::serialize::json_to_state(&parsed, &mut rng).map_err(PyValueError::new_err)?;

    let need = 2 * (crate::scoring::OWNERSHIP_FIELDS + crate::scoring::CONJUNCTION_ATOMS);
    if ownership.len() < need {
        return Err(PyValueError::new_err(format!(
            "ownership ist {} breit, braucht >= {need} fuer den Konjunktionspfad -- \
             kein stiller Rueckfall in dieser Sonde (anders als im Suchpfad)",
            ownership.len()
        )));
    }

    let mut e_per_player: Vec<Vec<f64>> = Vec::with_capacity(2);
    for i in 0..2usize {
        let base = if i == state.current_player { 0 } else { crate::scoring::OWNERSHIP_FIELDS };
        let mut p_own = [0.0f64; crate::scoring::OWNERSHIP_FIELDS];
        for (f, slot) in p_own.iter_mut().enumerate() {
            *slot = crate::net_mcts::sigmoid(ownership[base + f]);
        }
        let cbase = 2 * crate::scoring::OWNERSHIP_FIELDS
            + if i == state.current_player { 0 } else { crate::scoring::CONJUNCTION_ATOMS };
        let mut p_conj = [0.0f64; crate::scoring::CONJUNCTION_ATOMS];
        for (a, slot) in p_conj.iter_mut().enumerate() {
            *slot = crate::net_mcts::sigmoid(ownership[cbase + a]);
        }
        let e = crate::scoring::expected_plate_points_conj(
            &state.players[i], &p_own, &p_conj, &state.scoring_tile_ids,
        );
        e_per_player.push(e.to_vec());
    }

    Ok(serde_json::json!({
        "current_player": state.current_player,
        "active_tile_ids": state.scoring_tile_ids.iter().map(|&id| id as u64).collect::<Vec<_>>(),
        "e_k_player0": e_per_player[0],
        "e_k_player1": e_per_player[1],
    })
    .to_string())
}

/// Statischer Wertungsplatten-Katalog für die Auswahl-UI (Port von
/// `/api/scoring_tiles`): `{tiles:[{id,name,description,emoji,excludes}],
/// exclusive_pairs:[[a,b],…]}`. Braucht keinen Spielzustand.
/// Teil A der Rust-Datenschicht (`PREREG_rust_data_layer.md` par.2): der
/// FLACHE Merkmalsvektor aus einem Zustands-JSON (`serialize::state_to_json`),
/// genau die Funktion, die auch der Spielpfad benutzt.
///
/// Zweck ist, den Python-Zwilling (`neural_net.py::state_to_tensor`) vom
/// PRODUKTIVEN Pfad abzuloesen und zum Test-Orakel zu machen. Bis das
/// Bit-Identitaets-Tor bestanden ist, ist der Aufruf ein Opt-in
/// (`MOSAIC_FEATURES_FROM_RUST=1`); geprueft wird er von
/// `tools/probes/feature_parity_rust_python.py`.
///
/// Liefert `INPUT_SIZE` Werte. Kein Zustandsaufbau, keine Determinisierung --
/// der JSON-Pfad liest das Dict direkt.
///
/// `formula` (Default 1 = Bestand, bitgleich): 2 waehlt die Merkmalsformel 2
/// (`feature_formula.rs`); jeder andere Wert ist ein Fehler.
#[pyfunction]
#[pyo3(signature = (state_json, formula=1))]
fn state_features_from_json(state_json: String, formula: i64) -> PyResult<Vec<f32>> {
    use pyo3::exceptions::PyValueError;
    let formula = crate::feature_formula::FeatureFormula::from_number(formula).map_err(PyValueError::new_err)?;
    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    let f = crate::features::state_to_features_with_formula(&parsed, formula);
    if f.len() != crate::features::INPUT_SIZE {
        return Err(PyValueError::new_err(format!(
            "state_to_features lieferte {} Werte, INPUT_SIZE ist {}",
            f.len(),
            crate::features::INPUT_SIZE
        )));
    }
    Ok(f)
}

/// SR5-Sonde (`PREREG_entity_net_tiling.md` par.4i-c Schritt 1, Bauplan par.4i-f):
/// fuer EINE Runde-5-Tiling-Stellung (State-JSON eines Records, Phase `tiling`,
/// `round` 5) den Bestand gegen die Abschluss-Aufzaehlung vergleichen. Reine
/// LESEFUNKTION: kein Netz, keine Spielschleife, kein Knopf.
///
/// `player`: Brett, das tilt (Default: `current_player` des Zustands).
/// `big_factor`: Vielfaches der Deckel fuer die dritte Rechnung (Default 10).
///
/// Rueckgabe: JSON-String mit
/// * `bestand`: Wahl von `tiling_solver::best_first_step_round5` (ohne Netz-,
///   Spaltenbau- und Praeferenz-Zweige des Spielpfads): `first_step`
///   (Debug-Text), `final_score` (Rundenpunkte plus Endwertung), `points`,
///   `leaves`, `leaf_cap_hit` (Blaetter = `MAX_TILING_LEAVES`), `steps`
///   (angewandte Schritte, Delta von `TILING_BUDGET_STATS`), `budget_exhausted`
///   (`NODE_BUDGET` gerissen), `wall_s`;
/// * `enumeration`: Wahl der Aufzaehlung mit den Standard-Deckeln: dieselben
///   Felder, dazu `completions`, `steps` (= `nodes_used`), `budget_exhausted`,
///   `cap_hit`, `complete` (keine der zwei Marken), `node_budget`, `max_completions`;
/// * `enumeration_big`: dasselbe mit `big_factor`-fachen Deckeln;
/// * `bestand.has_choice`: `false`, wenn der Bestand kein Blatt findet (dann
///   `first_step`/`final_score`/`points` `null`, `gain` und `gain_big` `null`,
///   `same_step` `false`);
/// * `same_step`: Bestand und Aufzaehlung spielen denselben ersten Schritt;
/// * `gain`: `enumeration.final_score - bestand.final_score`; `gain_big`:
///   `enumeration_big.final_score - bestand.final_score`;
///   `gap_big_vs_enumeration`: `enumeration_big.final_score - enumeration.final_score`.
///
/// Die Prozess-Zaehler `TILING_BUDGET_STATS` werden NICHT zurueckgesetzt, nur
/// als Delta gelesen; ein paralleler Aufrufer im selben Prozess verfaelscht
/// `bestand.steps` (die Sonde ruft einzeln).
#[pyfunction]
#[pyo3(signature = (state_json, player=None, big_factor=10))]
fn round5_enumeration_compare_from_json(
    state_json: String,
    player: Option<usize>,
    big_factor: u32,
) -> PyResult<String> {
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;
    use std::sync::atomic::Ordering::Relaxed;
    use std::time::Instant;

    use crate::tiling_enumeration::{
        completion_final_score, enumerate_tiling_completions_with_budget, select_completion_by_final_score,
        VALUE_SELECT_MAX_COMPLETIONS, VALUE_SELECT_NODE_BUDGET,
    };
    use crate::tiling_solver::{round5_best_outcome, MAX_TILING_LEAVES, TILING_BUDGET_STATS};

    if big_factor == 0 {
        return Err(PyValueError::new_err("big_factor muss >= 1 sein"));
    }
    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    // Fester Seed: der RNG mischt nur verdeckte Sammlungen, die das Tiling nicht liest.
    let mut rng = StdRng::seed_from_u64(0);
    let state = crate::serialize::json_to_state(&parsed, &mut rng).map_err(PyValueError::new_err)?;
    if state.phase != crate::state::Phase::Tiling || state.round_number < 5 {
        return Err(PyValueError::new_err(format!(
            "erwartet Phase Tiling in Runde 5, gefunden {:?} in Runde {}",
            state.phase, state.round_number
        )));
    }
    let pi = player.unwrap_or(state.current_player);
    if pi >= state.players.len() {
        return Err(PyValueError::new_err(format!("player {pi} ausserhalb 0..{}", state.players.len())));
    }

    // Bestand.
    let nodes_before = TILING_BUDGET_STATS.nodes_used.load(Relaxed);
    let exhausted_before = TILING_BUDGET_STATS.exhausted.load(Relaxed);
    let t0 = Instant::now();
    let best = round5_best_outcome(&state, pi);
    let bestand_wall = t0.elapsed().as_secs_f64();
    let bestand_steps = TILING_BUDGET_STATS.nodes_used.load(Relaxed).saturating_sub(nodes_before);
    let bestand_exhausted = TILING_BUDGET_STATS.exhausted.load(Relaxed) > exhausted_before;
    // Ohne Blatt (z.B. nichts zu legen) hat der Bestand KEINE Wahl: im Spielpfad
    // faellt `best_first_step_exact` dann auf `best_first_step_inner` zurueck. Die
    // Sonde bekommt `null` und rechnet diese Stellung nicht in den Gewinn ein.

    let run_enum = |node_budget: u32, max_completions: usize| -> serde_json::Value {
        let t = Instant::now();
        let e = enumerate_tiling_completions_with_budget(&state, pi, node_budget, max_completions);
        let wall = t.elapsed().as_secs_f64();
        let chosen = select_completion_by_final_score(&e.completions, pi);
        let (step, score, points) = match chosen {
            Some((i, v)) => (
                Some(format!("{:?}", e.completions[i].first_step)),
                Some(v),
                Some(e.completions[i].points),
            ),
            None => (None, None, None),
        };
        json!({
            "first_step": step,
            "final_score": score,
            "points": points,
            "completions": e.completions.len(),
            "steps": e.nodes_used,
            "budget_exhausted": e.budget_exhausted,
            "cap_hit": e.cap_hit,
            "complete": !e.budget_exhausted && !e.cap_hit,
            "node_budget": node_budget,
            "max_completions": max_completions,
            "wall_s": wall,
        })
    };
    let en = run_enum(VALUE_SELECT_NODE_BUDGET, VALUE_SELECT_MAX_COMPLETIONS);
    let big = run_enum(
        VALUE_SELECT_NODE_BUDGET.saturating_mul(big_factor),
        VALUE_SELECT_MAX_COMPLETIONS.saturating_mul(big_factor as usize),
    );
    // Rechnung der Bestandswahl ueber dieselbe Funktion wie die Aufzaehlung (Gegenprobe).
    if let Some((o, sc, _)) = &best {
        debug_assert_eq!(completion_final_score(o, pi), *sc);
    }
    let b_step: Option<String> = best.as_ref().map(|(o, _, _)| format!("{:?}", o.first_step));
    let b_score: Option<i64> = best.as_ref().map(|(_, sc, _)| i64::from(*sc));
    let b_leaves = best.as_ref().map_or(0, |(_, _, l)| *l);
    let diff = |a: &serde_json::Value| match (a["final_score"].as_i64(), b_score) {
        (Some(x), Some(y)) => Some(x - y),
        _ => None,
    };
    let out = json!({
        "player": pi,
        "bestand": {
            "first_step": b_step,
            "final_score": b_score,
            "points": best.as_ref().map(|(o, _, _)| o.points),
            "has_choice": best.is_some(),
            "leaves": b_leaves,
            "leaf_cap_hit": b_leaves >= MAX_TILING_LEAVES,
            "steps": bestand_steps,
            "budget_exhausted": bestand_exhausted,
            "wall_s": bestand_wall,
        },
        "same_step": b_step.is_some() && en["first_step"].as_str() == b_step.as_deref(),
        "gain": diff(&en),
        "gain_big": diff(&big),
        "gap_big_vs_enumeration": match (big["final_score"].as_i64(), en["final_score"].as_i64()) {
            (Some(x), Some(y)) => Some(x - y),
            _ => None,
        },
        "enumeration": en,
        "enumeration_big": big,
    });
    Ok(out.to_string())
}

/// Abschnitt 17 des Encoders (Tiling-Projektion, Variante C, Arm `v29-b07`,
/// `PREREG_round_transition_search_sampling.md` par.18) als EIGENER Block:
/// je Spieler in Zugreihenfolge 36 Zellen "wird im Tiling dieser Runde neu
/// gefuellt" plus 9 Slots "wird in dieser Runde vollendet", also 90 Werte.
///
/// Warum der Block einzeln exportiert wird: der Python-Zwilling
/// (`neural_net.py::state_to_tensor_python`) kann ihn nicht nachbauen -- er
/// braucht den exakten Tiling-Loeser, und ein Nachbau waere eine ZWEITE
/// Wahrheitsquelle fuer eine Spielregel (par.18.3 Punkt 4). Der Zwilling ruft
/// deshalb GENAU DIESE Funktion; sie liefert bitgleich das, was
/// `features::state_to_features` an den Vektor haengt (dieselbe
/// `json_to_state`-Route mit Seed 0, dieselbe Projektion).
///
/// Rein additiv: kein Spielpfad liest diesen Export, er setzt keinen Knopf.
#[pyfunction]
fn tiling_projection_values_from_json(state_json: String) -> PyResult<Vec<f32>> {
    use pyo3::exceptions::PyValueError;
    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    let f = crate::features::tiling_projection_values_from_json(&parsed);
    if f.len() != crate::features::TILING_PROJECTION_VALUES {
        return Err(PyValueError::new_err(format!(
            "Tiling-Projektion lieferte {} Werte, erwartet {}",
            f.len(),
            crate::features::TILING_PROJECTION_VALUES
        )));
    }
    Ok(f)
}

/// E4-Encoder-Abschnitt (Angebots-Bedarfs-Block, `supply_demand.rs`) als
/// EIGENER Block: 48 Werte, die ein E4-Modell (Flach-Breite 936) hinter dem
/// 888er-Basisvektor erwartet.
///
/// Warum einzeln: wie bei Abschnitt 17 darf der Python-Zwilling die Regel
/// "wie viele Steine nimmt ein Zug, wohin laufen sie" nicht nachbauen
/// (`PREREG_evaluator_pretests.md` par.5a). Der Zwilling ruft GENAU DIESE
/// Funktion, und sie ist bitgleich zu dem, was die Suche ueber
/// `features::features_for_layout` anhaengt (Test
/// `features_for_layout_appends_supply_demand_only_for_e4_width`).
///
/// Rein additiv: kein Spielpfad liest diesen Export, er setzt keinen Knopf.
/// `state_features_from_json` bleibt bei 888 Werten (Basisvertrag).
#[pyfunction]
fn supply_demand_values_from_json(state_json: String) -> PyResult<Vec<f32>> {
    use pyo3::exceptions::PyValueError;
    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    let f = crate::supply_demand::supply_demand_values_from_json(&parsed);
    if f.len() != crate::supply_demand::SUPPLY_DEMAND_VALUES {
        return Err(PyValueError::new_err(format!(
            "Angebots-Bedarfs-Block lieferte {} Werte, erwartet {}",
            f.len(),
            crate::supply_demand::SUPPLY_DEMAND_VALUES
        )));
    }
    Ok(f)
}

/// Ast C (Chip-Gedaechtnis, `chip_memory.rs`,
/// `PREREG_entity_search_generations.md` par.4m) als EIGENER Block: 30 Werte
/// (15 Chip-Arten noch verdeckt, 15 ausgegeben von beiden Spielern zusammen,
/// je Art auf den vollen Vorrat normiert), die ein Modell mit Chip-Breite
/// (918, 966, 1820, 1868) ganz hinten im Flachvektor erwartet.
///
/// Liest die Record-Felder `hidden_bonus_chip_kinds` und `spent_bonus_chips`
/// (seit 3d3e0fcf); fehlt `hidden_bonus_chip_kinds`, ist der Record aelter
/// und der Aufruf scheitert laut (ValueError) statt Nullen zu liefern.
/// Bitgleich zum Suchpfad (`features::append_flat_blocks`), Test
/// `chip_memory::tests::json_path_matches_direct_path`.
///
/// Rein additiv: kein Spielpfad liest diesen Export, er setzt keinen Knopf.
/// `state_features_from_json` bleibt bei 888 Werten (Basisvertrag).
#[pyfunction]
fn chip_memory_values_from_json(state_json: String) -> PyResult<Vec<f32>> {
    use pyo3::exceptions::PyValueError;
    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    crate::chip_memory::chip_memory_values_from_json(&parsed)
        .map_err(|e| PyValueError::new_err(format!("Chip-Gedaechtnis: {e}")))
}

/// Offene Rundenabrechnung als verbuchter Stand (`margin_booked.rs`,
/// `PREREG_entity_search_generations.md` par.6c, Knopf `MOSAIC_MARGIN_NOW_BOOKED`)
/// als EIGENER Block: 2 Werte `[d_ego / 100, d_opp / 100]` (gebuchter Abzug der
/// naechsten Abrechnung, Ego = `current_player`), die ein Modell mit
/// Buchungs-Breite (890, 938, 920, 968 und die Zwischenstufen-Breiten + 2) ganz
/// hinten im Flachvektor erwartet. Bitgleich zum Suchpfad
/// (`features::append_flat_blocks`), Test
/// `margin_booked::tests::json_path_matches_direct_path`.
///
/// Rein additiv: kein Spielpfad liest diesen Export, er setzt keinen Knopf.
#[pyfunction]
fn margin_booked_values_from_json(state_json: String) -> PyResult<Vec<f32>> {
    use pyo3::exceptions::PyValueError;
    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    crate::margin_booked::margin_booked_values_from_json(&parsed)
        .map_err(|e| PyValueError::new_err(format!("Rundenabrechnung: {e}")))
}

/// Gebuchte Abzuege der offenen Rundenabrechnung NACH SPIELERINDEX (je <= 0,
/// geklemmt gegen den angezeigten Stand, `margin_booked.rs`
/// `pending_settlement_deduction`), fuer das Cache-Feld `margin_now` unter
/// `MOSAIC_MARGIN_NOW_BOOKED=1` (`corpus_dataset.margin_now_of_step`). Dieselbe
/// Rechnung wie [`margin_booked_values_from_json`]; Python baut die Regel nicht nach.
#[pyfunction]
fn pending_settlement_deductions_from_json(state_json: String) -> PyResult<Vec<i32>> {
    use pyo3::exceptions::PyValueError;
    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    crate::margin_booked::pending_settlement_deductions_from_json(&parsed)
        .map(|d| d.to_vec())
        .map_err(|e| PyValueError::new_err(format!("Rundenabrechnung: {e}")))
}

/// Teil A der Rust-Datenschicht: der PLANES-Block aus einem Zustands-JSON,
/// als flache Liste plus Form `(C, H, W)` -- C-Major/NCHW, also Kanal `c`,
/// Zeile `r`, Spalte `w` bei Index `c*36 + r*6 + w` (dieselbe Linearisierung,
/// die `net.rs` erwartet).
///
/// Anders als beim Flachvektor gibt es in Rust KEINEN JSON-Pfad fuer die
/// Planes: der Zustand wird ueber `json_to_state` rekonstruiert und dann
/// `state_to_planes_direct` gerufen. Das ist exakt die Route, die
/// `examples/planes_parity.rs` seit Task #11 Phase 2 fuer den Vergleich gegen
/// Python benutzt; der feste Seed 0 ist dort begruendet -- die RNG treibt in
/// `json_to_state` nur das Neumischen verdeckter Bestaende, und die Planes
/// lesen davon nichts (nur `dome_grid` und `scoring_tile_ids`).
///
/// `formula` (Default 1 = Bestand, bitgleich): 2 waehlt die Merkmalsformel 2
/// (`feature_formula.rs`, Kanal 76 mit `still_reachable_colors`).
#[pyfunction]
#[pyo3(signature = (state_json, formula=1))]
fn state_planes_from_json(state_json: String, formula: i64) -> PyResult<(Vec<f32>, (usize, usize, usize))> {
    use pyo3::exceptions::PyValueError;
    let formula = crate::feature_formula::FeatureFormula::from_number(formula).map_err(PyValueError::new_err)?;
    use rand::rngs::StdRng;
    use rand::SeedableRng;
    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    let mut rng = StdRng::seed_from_u64(0);
    let state = crate::serialize::json_to_state(&parsed, &mut rng).map_err(PyValueError::new_err)?;
    let planes = crate::features::state_to_planes_direct_with_formula(&state, formula);
    let shape = (crate::features::NUM_PLANES_CHANNELS, 6usize, 6usize);
    if planes.len() != shape.0 * shape.1 * shape.2 {
        return Err(PyValueError::new_err(format!(
            "state_to_planes_direct lieferte {} Werte, erwartet {}",
            planes.len(),
            shape.0 * shape.1 * shape.2
        )));
    }
    Ok((planes, shape))
}

#[pyfunction]
fn scoring_tiles_json() -> String {
    use crate::scoring::{exclusion_partner, ALL_SCORING_TILES, MUTUALLY_EXCLUSIVE_PAIRS};
    let tiles: Vec<_> = ALL_SCORING_TILES
        .iter()
        .map(|t| {
            json!({
                "id": t.id,
                "name": t.name,
                "description": t.description,
                "emoji": t.emoji,
                "excludes": exclusion_partner(t.id),
            })
        })
        .collect();
    let pairs: Vec<_> = MUTUALLY_EXCLUSIVE_PAIRS.iter().map(|&(a, b)| json!([a, b])).collect();
    json!({ "tiles": tiles, "exclusive_pairs": pairs }).to_string()
}

/// PREREG_deterministic_labels.md §2 Stufe 1 (Feuerraten-Messung, reine
/// Diagnose): Rohzahlen der Not-Deckel-Zaehler aus `round_transition.rs`/
/// `round_transition_deep.rs` seit dem letzten `reset_not_deckel_diagnostics`
/// (oder Prozessstart), Muster wie `net_batcher.rs`s `BatcherStats`. Global
/// ueber den GANZEN Prozess (alle rayon-Self-Play-Worker), da diese
/// Zaehler prozessweite `static`s sind -- fuer eine saubere Messung VOR dem
/// eigentlichen Probe-Lauf zuruecksetzen.
#[pyfunction]
fn not_deckel_diagnostics_json() -> String {
    crate::round_transition::NOT_DECKEL_STATS.snapshot_json().to_string()
}

/// Setzt alle Stufe-1-Not-Deckel-Zaehler auf 0 -- rein additiv, betrifft
/// keinen Suchpfad (siehe `not_deckel_diagnostics_json`-Doku).
/// Knotenbudget-Statistik von `tiling_solver::top_k_tilings`
/// (PREREG_heuristic_v2_long_rows.md par.17). Prozessweit; vor einer Messung
/// per `reset_tiling_budget_stats` zuruecksetzen.
#[pyfunction]
fn tiling_budget_stats_json() -> String {
    crate::tiling_solver::TILING_BUDGET_STATS.snapshot_json().to_string()
}

#[pyfunction]
fn reset_tiling_budget_stats() {
    crate::tiling_solver::TILING_BUDGET_STATS.reset();
}

#[pyfunction]
fn reset_not_deckel_diagnostics() {
    crate::round_transition::NOT_DECKEL_STATS.reset();
}

/// Python-Modul `mosaic_rust`.
/// Task #20: bis zu `k` VOLLSTAENDIGE Tiling-Abschluesse eines Zustands, je mit
/// Rundenpunkten und dem resultierenden Zustand als JSON.
///
/// Zweck: die netz-gefuehrte Tiling-Auswahl (Punkte x Value) braucht die
/// FERTIGEN Bretter -- das Netz bewertet den Zustand, aus dem die naechste Runde
/// startet. Der bestehende Solver liefert nur einen Schritt und nur dessen Score.
///
/// Erste Nutzung ist eine MESSUNG: streuen die Value-Werte unter den Kandidaten
/// ueberhaupt genug, damit eine Multiplikation je einen Punktabstand kippt?
/// Ist die Spreizung winzig, erledigt sich das Feature ohne Arena-Lauf.
///
/// `json_to_state` mischt verdeckte Information neu (siehe dessen Doku) -- fuer
/// die Tiling-Phase ohne Belang, dort werden keine verdeckten Bestaende
/// angefasst. Der Seed wird trotzdem durchgereicht, damit Laeufe reproduzierbar
/// bleiben.
/// Trainings-Zustand -> exact-Schema (par.3b.9, Relabeling-Bruecke):
/// `json_to_state` rekonstruiert den Zustand und DETERMINISIERT dabei die
/// verdeckte Information per Seed (Beutel-/Turm-/Pool-Ordnungen), dann
/// serialisiert `state_to_json_exact` in das Schema, das der
/// frozen_champion_worker hart verlangt. Das Ergebnis ist der Zustand unter
/// EINER Determinisierung -- dieselbe Klasse wie
/// `determinize_root_hidden_info` der Suche, kein Orakelwissen. Additiv,
/// kein Bestandsverhalten beruehrt.
#[pyfunction]
#[pyo3(signature = (state_json, seed=None))]
fn state_json_to_exact_json(state_json: String, seed: Option<u64>) -> PyResult<String> {
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;
    let mut rng = StdRng::seed_from_u64(seed.unwrap_or(0));
    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    let state = crate::serialize::json_to_state(&parsed, &mut rng).map_err(PyValueError::new_err)?;
    Ok(crate::serialize::state_to_json_exact(&state, false).to_string())
}

#[pyfunction]
#[pyo3(signature = (state_json, player, k=8, seed=None))]
fn tiling_candidates_json(
    state_json: String,
    player: usize,
    k: usize,
    seed: Option<u64>,
) -> PyResult<String> {
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    let mut rng = StdRng::seed_from_u64(seed.unwrap_or(0));
    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    let state = crate::serialize::json_to_state(&parsed, &mut rng).map_err(PyValueError::new_err)?;
    if player >= state.players.len() {
        return Err(PyValueError::new_err(format!(
            "player {player} ausserhalb (nur {} Spieler)",
            state.players.len()
        )));
    }

    let cands = crate::tiling_solver::top_k_tilings(&state, player, k);
    let out: Vec<serde_json::Value> = cands
        .into_iter()
        .map(|o| {
            serde_json::json!({
                "points": o.points,
                "end_scoring": crate::scoring::calculate_end_scoring(
                    &o.final_state.players[player],
                    &o.final_state.scoring_tile_ids,
                ).total,
                "state": crate::serialize::state_to_json(&o.final_state, true),
            })
        })
        .collect();
    Ok(serde_json::Value::Array(out).to_string())
}

/// Endzustaende aller Tiling-Abschluesse von `pi` als Zustands-JSON (Arm D3,
/// `PREREG_entity_net_tiling.md` par.4i-h-5; Sonde `tools/probes/tiling_module_fidelity.py`
/// Abschnitt E). Form und Felder: `tiling_enumeration::completion_states_json` (Besitzer hat
/// gelegt, `EndTiling` steht aus, `current_player` = `pi`; Zustand wie das `state`-Feld der
/// Korpus-Records), dazu `first_step`, `points` und die Budget-Flags. Erwartet Phase Tiling;
/// `max_items` kuerzt die Liste gleichmaessig (`None` = alle). Fester Seed 0 fuer den Zustands-
/// Parser: der RNG mischt nur verdeckte Sammlungen, die das Tiling nicht liest.
#[pyfunction]
#[pyo3(signature = (state_json, pi=None, max_items=None))]
fn tiling_completion_states_json(state_json: String, pi: Option<usize>, max_items: Option<usize>) -> PyResult<String> {
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    let mut rng = StdRng::seed_from_u64(0);
    let state = crate::serialize::json_to_state(&parsed, &mut rng).map_err(PyValueError::new_err)?;
    if state.phase != crate::state::Phase::Tiling {
        return Err(PyValueError::new_err(format!("erwartet Phase Tiling, gefunden {:?}", state.phase)));
    }
    let pi = pi.unwrap_or(state.current_player);
    crate::tiling_enumeration::completion_states_json(&state, pi, max_items)
        .map(|v| v.to_string())
        .map_err(PyValueError::new_err)
}

/// Task #20-Validierung: einen TILING-Zustand ueber den Rundenuebergang in die
/// naechste DRAFTING-Stellung weiterschalten, mit gesetztem Zufalls-Seed.
///
/// Noetig, weil eine Tiefensuche in der Tiling-Phase strukturell nichts liefert
/// -- die Referenz fuer "welcher Tiling-Abschluss ist wirklich besser" laesst
/// sich erst danach erheben. Derselbe Seed fuer alle Kandidaten einer Stellung
/// macht den Vergleich GEPAART: der Nachfuell-Wurf ist dann identisch, der
/// einzige Unterschied ist das Brett.
#[pyfunction]
#[pyo3(signature = (state_json, seed))]
fn advance_after_tiling_json(state_json: String, seed: u64) -> PyResult<String> {
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    let mut rng = StdRng::seed_from_u64(seed);
    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    let state = crate::serialize::json_to_state(&parsed, &mut rng).map_err(PyValueError::new_err)?;
    let pre = crate::round_transition::resolve_to_pre_chance(&state)
        .ok_or_else(|| PyValueError::new_err("Zustand ist nicht in Phase::Tiling"))?;
    let next = crate::round_transition::advance_one_chance(&pre, &mut rng)
        .ok_or_else(|| PyValueError::new_err("Rundenuebergang fehlgeschlagen"))?;
    Ok(crate::serialize::state_to_json(&next, true).to_string())
}

/// Netz-Cache von [`net_heads_states_json_batch`]: EIN Netz je Prozess (Pfad als
/// Schluessel), damit ein Werkzeug je Partie hunderte Zustaende bewerten kann,
/// ohne das ONNX jedes Mal neu zu laden (`onnx_eval` laedt bei jedem Aufruf).
static NET_HEADS_CACHE: std::sync::Mutex<Option<(String, std::sync::Arc<crate::net::Net>)>> =
    std::sync::Mutex::new(None);

/// Glueckskorrektur nach dem AIVAT-Muster (`PREREG_entity_search_generations.md`
/// par.10.19, Werkzeug `tools/arena_luck_correction.py`): die rohen Koepfe eines
/// FESTEN Netzes auf vielen EXAKTEN Zustaenden (`PyGame.state_json_exact`).
///
/// Je Zustand `[current_player, value, points, opp_points]`, alle aus der
/// EGO-Sicht von `current_player` (die Eingabe haengt an ihm,
/// `features::features_for_net`). Skalen wie im Netz: `value` = 2*P(Sieg)-1
/// beim WDL-Kopf, `points`/`opp_points` tanh-Skala (Trainingsziel
/// tanh(Punkte/VALUE_SCALE), engine/py/corpus_dataset.py). Fehlt ein Kopf: NaN.
/// Keine Suche, kein Shaping, keine Kalibrierung -- genau die Netzausgaben.
///
/// Laedt ueber `Net::load_auto` (nativ, wenn `MOSAIC_ENTITY_NATIVE=1` gesetzt
/// ist) und haelt das Netz im Prozess-Cache. Rein additiv: kein Spielpfad ruft
/// das, kein Knopf, kein RNG.
#[pyfunction]
#[pyo3(signature = (states_json, model_path))]
fn net_heads_states_json_batch(states_json: Vec<String>, model_path: String) -> PyResult<Vec<Vec<f64>>> {
    use pyo3::exceptions::PyValueError;
    let net = {
        let mut guard = NET_HEADS_CACHE
            .lock()
            .map_err(|_| PyValueError::new_err("net_heads_states_json_batch: Netz-Cache vergiftet"))?;
        match guard.as_ref() {
            Some((path, net)) if *path == model_path => net.clone(),
            _ => {
                let net = std::sync::Arc::new(
                    crate::net::Net::load_auto(&model_path)
                        .map_err(|e| PyValueError::new_err(format!("Netz konnte nicht geladen werden: {e}")))?,
                );
                *guard = Some((model_path.clone(), net.clone()));
                net
            }
        }
    };
    let mut feats: Vec<Vec<f32>> = Vec::with_capacity(states_json.len());
    let mut players: Vec<usize> = Vec::with_capacity(states_json.len());
    for (i, sj) in states_json.iter().enumerate() {
        let parsed: serde_json::Value = serde_json::from_str(sj)
            .map_err(|e| PyValueError::new_err(format!("states_json[{i}]: JSON-Parse-Fehler: {e}")))?;
        if parsed.get("dome_pool_order_exact").is_none() {
            return Err(PyValueError::new_err(format!(
                "states_json[{i}]: keine exakten Felder (erwartet: PyGame.state_json_exact)"
            )));
        }
        let state = crate::serialize::json_to_state_exact(&parsed)
            .map_err(|e| PyValueError::new_err(format!("states_json[{i}]: {e}")))?;
        players.push(state.current_player);
        feats.push(crate::features::features_for_net(&net, &state));
    }
    let first = |v: &[f32]| v.first().map(|x| *x as f64).unwrap_or(f64::NAN);
    let mut out: Vec<Vec<f64>> = Vec::with_capacity(feats.len());
    for chunk in feats.chunks(crate::net::EVAL_BATCH_MAX_N) {
        let rows: Vec<&[f32]> = chunk.iter().map(|f| f.as_slice()).collect();
        let res = net
            .eval_batch_ex(&rows)
            .map_err(|e| PyValueError::new_err(format!("Netzauswertung fehlgeschlagen: {e}")))?;
        for (_policy, value, _moon, points, opp_points, _ownership) in res {
            let cp = players[out.len()];
            out.push(vec![cp as f64, first(&value), first(&points), first(&opp_points)]);
        }
    }
    Ok(out)
}

/// Sichttor par.10 der `PREREG_round_transition_search_sampling.md` (Fahrplan
/// Nr. 34): der einzige Python-Einstieg in den BLATT-Uebergang der Variante B.
///
/// Gemessen wird GENAU die gebaute Funktion
/// [`crate::round_transition::round_transition_leaf_state`] (Knopf
/// `MOSAIC_ROUND_TRANSITION_LEAF`, par.17.2), kein Nachbau: der Rueckgabewert
/// traegt neben dem Zustand NACH dem Uebergang die Farbzusammensetzung VOR der
/// Ziehung, erhoben mit [`crate::round_transition::resolve_to_pre_chance`]
/// (rng-frei und deterministisch, derselbe Aufruf, den die gemessene Funktion
/// als erstes selbst macht). `advance_after_tiling_json` direkt oberhalb taugt
/// dafuer NICHT: ihm fehlen der Betrachter der Wurzel, die Mischregel
/// `determinize_dome_pool` und der stellungsgebundene Seed.
///
/// ADDITIV und rein diagnostisch -- kein Spielpfad liest diese Funktion, sie
/// setzt keinen Knopf, und sie URTEILT nicht: die Bilanz ("die Fuellung nimmt
/// nur Steine aus Beutel, Turm und Rundenende-Abraum, und Beutel plus Turm
/// fallen um genau die gezogenen Steine") rechnet
/// `tools/probes/round_transition_leaf_sight_gate.py` aus den Farblisten.
///
/// Farblisten statt Zaehl-Arrays, weil das Tor eine Multimengen-Bilanz zieht
/// und `bunt` (Wild) in `serialize::color_counts` gar nicht vorkommt.
///
/// `seed` treibt nur die `json_to_state`-Rekonstruktion der verdeckten
/// REIHENFOLGEN (die Zusammensetzung von Beutel und Turm liegt im Record
/// exakt fest, `bag_colors`/`tower_colors`); `salt` ist das Suchsalz aus
/// par.17.2, `viewer` der Wurzelspieler.
#[pyfunction]
#[pyo3(signature = (state_json, viewer, salt, seed=None))]
fn round_transition_leaf_fill_diag_json(
    state_json: String,
    viewer: usize,
    salt: u64,
    seed: Option<u64>,
) -> PyResult<String> {
    use crate::tile::TileColor;
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn color_names(tiles: &[TileColor]) -> Vec<&'static str> {
        tiles.iter().map(|c| c.value()).collect()
    }

    /// Rundenende-Abraum: was beim Abschluss noch auf den Brettern liegt
    /// (Musterreihen-Reste und Strafleiste) und laut par.10 als Quelle der
    /// Fuellung zugelassen ist.
    fn board_leftovers(state: &crate::state::GameState) -> Vec<TileColor> {
        let mut out: Vec<TileColor> = Vec::new();
        for p in &state.players {
            for l in &p.pattern_lines {
                out.extend(l.tiles.iter().copied());
            }
            out.extend(p.broken_tiles.iter().copied());
        }
        out
    }

    /// Alles, was in den Fabriken liegt (Sonne UND Mond, kleine UND grosse) --
    /// dieselbe Grundmenge wie `drawn_tiles` im Rust-Test
    /// `leaf_fill_takes_only_tiles_from_bag_and_tower`.
    fn factory_tiles(state: &crate::state::GameState) -> Vec<TileColor> {
        let mut out = state.large_factory.sun_tiles.clone();
        out.extend(state.large_factory.moon_pool.iter().copied());
        for f in &state.factories {
            out.extend(f.sun_tiles.iter().copied());
            for s in &f.moon_stacks {
                out.extend(s.iter().copied());
            }
        }
        out
    }

    let mut rng = StdRng::seed_from_u64(seed.unwrap_or(0));
    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    let leaf = crate::serialize::json_to_state(&parsed, &mut rng).map_err(PyValueError::new_err)?;
    if viewer >= leaf.players.len() {
        return Err(PyValueError::new_err(format!(
            "viewer {viewer} ausserhalb (nur {} Spieler)",
            leaf.players.len()
        )));
    }
    let pre = crate::round_transition::resolve_to_pre_chance(&leaf)
        .ok_or_else(|| PyValueError::new_err("Loeser kam nicht durch (kein pre-chance-Zustand)"))?;
    let next = crate::round_transition::round_transition_leaf_state(&leaf, viewer, salt)
        .ok_or_else(|| PyValueError::new_err("round_transition_leaf_state liefert None"))?;

    Ok(json!({
        "viewer": viewer,
        "salt": salt,
        "leaf": {
            "round": leaf.round_number,
            "phase": leaf.phase.as_str(),
            "bag": color_names(&leaf.bag.tiles),
            "tower": color_names(&leaf.tower.tiles),
            "factory_tiles": color_names(&factory_tiles(&leaf)),
        },
        "pre_chance": {
            "round": pre.state().round_number,
            "phase": pre.state().phase.as_str(),
            "bag": color_names(&pre.state().bag.tiles),
            "tower": color_names(&pre.state().tower.tiles),
            "board_leftovers": color_names(&board_leftovers(pre.state())),
            "factory_tiles": color_names(&factory_tiles(pre.state())),
        },
        "next": {
            "round": next.round_number,
            "phase": next.phase.as_str(),
            "bag": color_names(&next.bag.tiles),
            "tower": color_names(&next.tower.tiles),
            "board_leftovers": color_names(&board_leftovers(&next)),
            "fill": color_names(&factory_tiles(&next)),
        },
    })
    .to_string())
}

/// PREREG_r4_value_calibration.md, Vorbedingung -- der VORWÄRTS-Weg zur
/// Runde-4-Ende-Ground-Truth, und seit 2026-09-21 der einzige.
///
/// Daneben stand bis dahin eine RÜCKWÄRTS-Variante
/// (`resample_round_transition_json`), die die Fabrik-Neubefüllung eines
/// Runde-5-Starts invertierte. Sie ist entfernt: **87,6 % der echten
/// Runde-5-Starts haben einen leeren Turm** (Befund 2026-08-03, 9.000-Partien-
/// Korpus), und ihre Ausschlussregel für mehrdeutig invertierbare Zustände
/// hätte damit fast das ganze PREREG-Substrat verworfen. Schon seit dem
/// PREREG-Redesign vom 2026-08-03 hatte sie keinen Aufrufer mehr
/// (`PREREG_code_cleanup_closeout.md` par.8g Punkt 10).
///
/// Setzt beim echten "letzten R4-Record"
/// (`round==4`, `phase=="tiling"`, PREREG "Positions-Substrat") an, wo
/// Beutel/Turm noch als EXAKTE Multisets bekannt sind (kein
/// Zähler-Rekonstruktions-Verlust) -- keine Inversion, keine
/// Ausschlussregel, der natürliche Beutel-leer→Turm-Reshuffle-Pfad läuft
/// beim Resampling einfach mit.
///
/// Nutzt ausschließlich bestehende Bausteine (`round_transition::
/// resolve_to_pre_chance` + `advance_one_chance`), siehe
/// `round_transition_resample::autoplay_to_round5_and_resample` für die
/// vollständige Doku (RNG-Freiheit des deterministischen Vorlaufs dort
/// explizit geprüft, nicht nur behauptet).
///
/// Rückgabe: EIN JSON-OBJEKT (bewusst kein bloßes Array, um den
/// R4-Ende-Zustand nicht implizit als "Element 0" zu verstecken):
/// ```json
/// {
///   "r4_end_state": <state_to_json des deterministisch erreichten
///                     Runde-4-Ende-Zustands -- round==4, phase=="tiling",
///                     EIN EndTiling-Aufruf steht noch aus; Strafen/
///                     Boden-Abwürfe NOCH NICHT angewendet, siehe
///                     autoplay_to_round5_and_resample-Doku>,
///   "r5_samples": [<state_to_json>, ... n_samples Runde-5-Start-Zustände]
/// }
/// ```
/// `r4_end_state` ist für den Python-seitigen Konsistenz-Check gedacht
/// (PREREG "Konsistenz der beiden Seiten": muss modulo Befüllung zum ersten
/// echten Runde-5-Record der Partie passen).
#[pyfunction]
#[pyo3(signature = (r4_state_json, n_samples, seed))]
fn autoplay_to_round5_and_resample_json(
    r4_state_json: &str,
    n_samples: u32,
    seed: u64,
) -> PyResult<String> {
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    let mut recon_rng = StdRng::seed_from_u64(seed);
    let parsed: serde_json::Value = serde_json::from_str(r4_state_json)
        .map_err(|e| PyValueError::new_err(format!("r4_state_json: JSON-Parse-Fehler: {e}")))?;
    let state = crate::serialize::json_to_state(&parsed, &mut recon_rng).map_err(PyValueError::new_err)?;

    let (r4_end_state, samples) =
        crate::round_transition_resample::autoplay_to_round5_and_resample(&state, n_samples, seed)
            .map_err(PyValueError::new_err)?;

    let out = json!({
        "r4_end_state": crate::serialize::state_to_json(&r4_end_state, true),
        "r5_samples": samples
            .iter()
            .map(|s| crate::serialize::state_to_json(s, true))
            .collect::<Vec<_>>(),
    });
    Ok(out.to_string())
}

/// Verallgemeinerung von [`autoplay_to_round5_and_resample_json`] auf jeden
/// Rundenuebergang 1->2 bis 4->5 (PREREG_luck_adjusted_value_targets.md par.4).
/// Eingabe: ein Record-Zustand (`state_to_json`-Maske) in Phase Tiling der
/// Runde 1..4; das Verdeckte wird wie im Bestand mit `seed` rekonstruiert.
/// Rueckgabe: `{"end_state": <Zustand vor dem letzten EndTiling>,
/// "samples": [<Zustand zu Beginn der Folgerunde>, ...]}`.
#[pyfunction]
#[pyo3(signature = (state_json, n_samples, seed))]
fn autoplay_to_next_round_and_resample_json(
    state_json: &str,
    n_samples: u32,
    seed: u64,
) -> PyResult<String> {
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    let mut recon_rng = StdRng::seed_from_u64(seed);
    let parsed: serde_json::Value = serde_json::from_str(state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    let state = crate::serialize::json_to_state(&parsed, &mut recon_rng).map_err(PyValueError::new_err)?;

    let (end_state, samples) =
        crate::round_transition_resample::autoplay_to_next_round_and_resample(&state, n_samples, seed)
            .map_err(PyValueError::new_err)?;

    let out = json!({
        "end_state": crate::serialize::state_to_json(&end_state, true),
        "samples": samples
            .iter()
            .map(|s| crate::serialize::state_to_json(s, true))
            .collect::<Vec<_>>(),
    });
    Ok(out.to_string())
}

/// `PREREG_bootstrap_horizon.md`, "Stufe 0" (2026-08-23, Nutzer-Freigabe
/// "im kleinen testen/debuggen"): reine Label-Diagnose ohne Training, ohne
/// Aenderung an Records/Cache/Selbstspiel-Pfad. Berechnet fuer EINEN
/// uebergebenen Zustand BEIDE Value-Label-Varianten und gibt zusaetzlich
/// die Rechenzeit je Variante zurueck:
///
/// - **Bestand** (a): `round_transition_deep::bootstrap_value_after_rounds`
///   mit dem produktiven `BOOTSTRAP_HORIZON_ROUNDS`-Wert (Horizont 2,
///   Abschluss per `net_leaf_eval`) -- exakt derselbe Aufruf wie
///   `self_play.rs`s Bootstrap-Label-Pfad (`play_net_self_play_game`).
/// - **Anker** (b): `self_play::sample_round_transition_for_round` --
///   exakt derselbe Aufruf wie `self_play.rs`s "rtv"
///   (`round_transition_value`)-Label-Pfad: rekursive
///   `continue_through_round{2,3,4}`-Kette bis zum Runde-5-Freebie
///   (`round5::exact_round5_outcome`, exakt); fuer `round_before==4`
///   (Uebergang 4->5) ist das bereits der Freebie selbst, kein Netz-
///   Rollout noetig.
///
/// KEINE Python-Reimplementation der Label-Logik -- beide Zweige rufen die
/// echten, in `self_play.rs`/`round_transition_deep.rs` produktiv
/// genutzten Funktionen unveraendert auf (nur `sample_round_transition_for_round`
/// wurde dafuer von privat auf `pub(crate)` gehoben, siehe dortiger
/// Kommentar -- keine Verhaltensaenderung).
///
/// `state_json` muss ein Zustand in Phase `Tiling` sein (irgendein Schritt
/// INNERHALB der Rundenend-Tiling-Phase genuegt -- `resolve_to_pre_chance`
/// loest den Rest deterministisch auf, siehe dortige Doku/Tests: das
/// Ergebnis haengt nicht vom genauen Tiling-Unterschritt ab). `round_before`
/// wird aus `state.round_number` gelesen (1..=4 sinnvoll -- Runde 5 hat
/// keinen weiteren Rundenuebergang, siehe Aufrufer-Bedingung in
/// `self_play.rs`).
///
/// Rueckgabe (JSON-Objekt):
/// ```json
/// {
///   "round_before": <u32>,
///   "bootstrap_value": [p0, p1],
///   "bootstrap_time_ms": <f64>,
///   "bootstrap_horizon": <u32>,
///   "anchor_value": [p0, p1],
///   "anchor_time_ms": <f64>
/// }
/// ```
/// `pN` = Gewinnwahrscheinlichkeit aus Sicht von Spieler N (wie
/// `net_leaf_eval`/`exact_round5_outcome`, [0,1]-Skala).
///
/// `horizon` (2026-08-24, `PREREG_bootstrap_horizon.md` Stufe 1): der
/// Bootstrap-Horizont dieses Aufrufs. Ohne Angabe gilt
/// `BOOTSTRAP_HORIZON_ROUNDS`, das Bestandsverhalten der Stufe-0-Sonde ist
/// damit unveraendert. Mit Angabe laesst sich derselbe Zustand bei
/// verschiedenen Horizonten timen -- genau das Paar, das das Stufe-1-Gate
/// braucht, und ohne Eingriff in den Self-Play-Pfad (kein Paritaets-Risiko).
#[pyfunction]
#[pyo3(signature = (state_json, model_path, seed=None, horizon=None))]
fn bootstrap_horizon_stage0_probe_json(
    state_json: String,
    model_path: String,
    seed: Option<u64>,
    horizon: Option<u32>,
) -> PyResult<String> {
    use pyo3::exceptions::PyValueError;
    use rand::rngs::StdRng;
    use rand::SeedableRng;
    use std::time::Instant;

    let seed = seed.unwrap_or_else(rand::random);
    let mut rng = StdRng::seed_from_u64(seed);

    let parsed: serde_json::Value = serde_json::from_str(&state_json)
        .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
    let state = crate::serialize::json_to_state(&parsed, &mut rng).map_err(PyValueError::new_err)?;
    let round_before = state.round_number;

    let pre = crate::round_transition::resolve_to_pre_chance(&state).ok_or_else(|| {
        PyValueError::new_err(
            "Zustand ist nicht in Phase::Tiling (oder Rundenende-Aufloesung fehlgeschlagen) -- \
             resolve_to_pre_chance lieferte None",
        )
    })?;

    let net = crate::net::Net::load_auto(&model_path)
        .map_err(|e| PyValueError::new_err(format!("Netz konnte nicht geladen werden: {e}")))?;

    let horizon = horizon.unwrap_or(crate::round_transition_deep::BOOTSTRAP_HORIZON_ROUNDS);
    let t0 = Instant::now();
    let bootstrap_value =
        crate::round_transition_deep::bootstrap_value_after_rounds(&pre, &net, horizon, &mut rng);
    let bootstrap_time_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let t1 = Instant::now();
    let anchor_value =
        crate::self_play::sample_round_transition_for_round(round_before, &pre, &net, &mut rng);
    let anchor_time_ms = t1.elapsed().as_secs_f64() * 1000.0;

    let out = json!({
        "round_before": round_before,
        "bootstrap_value": bootstrap_value,
        "bootstrap_time_ms": bootstrap_time_ms,
        "bootstrap_horizon": horizon,
        "anchor_value": anchor_value,
        "anchor_time_ms": anchor_time_ms,
    });
    Ok(out.to_string())
}

#[pymodule]
fn mosaic_rust(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(version, m)?)?;
    m.add_function(wrap_pyfunction!(ping, m)?)?;
    m.add_function(wrap_pyfunction!(self_play_games, m)?)?;
    m.add_function(wrap_pyfunction!(self_play_games_with_net_labels, m)?)?;
    m.add_function(wrap_pyfunction!(arena_match, m)?)?;
    m.add_function(wrap_pyfunction!(scoring_tiles_json, m)?)?;
    m.add_function(wrap_pyfunction!(state_features_from_json, m)?)?;
    m.add_function(wrap_pyfunction!(tiling_projection_values_from_json, m)?)?;
    m.add_function(wrap_pyfunction!(round5_enumeration_compare_from_json, m)?)?;
    m.add_function(wrap_pyfunction!(tiling_s0_compare_batch_json, m)?)?;
    m.add_function(wrap_pyfunction!(supply_demand_values_from_json, m)?)?;
    m.add_function(wrap_pyfunction!(chip_memory_values_from_json, m)?)?;
    m.add_function(wrap_pyfunction!(margin_booked_values_from_json, m)?)?;
    m.add_function(wrap_pyfunction!(pending_settlement_deductions_from_json, m)?)?;
    m.add_function(wrap_pyfunction!(state_planes_from_json, m)?)?;
    m.add_function(wrap_pyfunction!(not_deckel_diagnostics_json, m)?)?;
    m.add_function(wrap_pyfunction!(reset_not_deckel_diagnostics, m)?)?;
    m.add_function(wrap_pyfunction!(tiling_budget_stats_json, m)?)?;
    m.add_function(wrap_pyfunction!(reset_tiling_budget_stats, m)?)?;
    m.add_function(wrap_pyfunction!(onnx_eval, m)?)?;
    m.add_function(wrap_pyfunction!(net_arena_match, m)?)?;
    m.add_function(wrap_pyfunction!(sibling_ranking_diagnostic, m)?)?;
    m.add_function(wrap_pyfunction!(draw_stack_peek_impact_diagnostic, m)?)?;
    m.add_function(wrap_pyfunction!(value_noise_floor_diagnostic, m)?)?;
    m.add_function(wrap_pyfunction!(net_vs_net_arena_match, m)?)?;
    m.add_function(wrap_pyfunction!(net_vs_net_arena_match_hybrid, m)?)?;
    m.add_function(wrap_pyfunction!(net_playouts_from_state_json, m)?)?;
    m.add_function(wrap_pyfunction!(net_self_play_games, m)?)?;
    m.add_function(wrap_pyfunction!(stage3_vs_stage1_arena_match, m)?)?;
    m.add_function(wrap_pyfunction!(profiling_reset, m)?)?;
    m.add_function(wrap_pyfunction!(profiling_snapshot, m)?)?;
    m.add_function(wrap_pyfunction!(engine_config_json, m)?)?;
    m.add_function(wrap_pyfunction!(knob_registry_json, m)?)?;
    m.add_function(wrap_pyfunction!(set_aggression_params, m)?)?;
    m.add_function(wrap_pyfunction!(get_aggression_params, m)?)?;
    m.add_function(wrap_pyfunction!(denial_tiebreak_stats, m)?)?;
    m.add_function(wrap_pyfunction!(reset_denial_tiebreak_stats, m)?)?;
    m.add_function(wrap_pyfunction!(score_utility_stats, m)?)?;
    m.add_function(wrap_pyfunction!(reset_score_utility_stats, m)?)?;
    m.add_function(wrap_pyfunction!(net_eval_failures, m)?)?;
    m.add_function(wrap_pyfunction!(reset_net_eval_failures, m)?)?;
    m.add_function(wrap_pyfunction!(color_denial_probe_stats, m)?)?;
    m.add_function(wrap_pyfunction!(reset_color_denial_probe_stats, m)?)?;
    m.add_function(wrap_pyfunction!(net_search_state_json, m)?)?;
    m.add_function(wrap_pyfunction!(net_search_state_json_trace, m)?)?;
    m.add_function(wrap_pyfunction!(net_search_states_json_batch, m)?)?;
    m.add_function(wrap_pyfunction!(net_drafting_policy_states_json_batch, m)?)?;
    m.add_function(wrap_pyfunction!(tiling_candidates_json, m)?)?;
    m.add_function(wrap_pyfunction!(advance_after_tiling_json, m)?)?;
    m.add_function(wrap_pyfunction!(net_heads_states_json_batch, m)?)?;
    m.add_function(wrap_pyfunction!(round_transition_leaf_fill_diag_json, m)?)?;
    m.add_function(wrap_pyfunction!(autoplay_to_round5_and_resample_json, m)?)?;
    m.add_function(wrap_pyfunction!(autoplay_to_next_round_and_resample_json, m)?)?;
    m.add_function(wrap_pyfunction!(bootstrap_horizon_stage0_probe_json, m)?)?;
    m.add_function(wrap_pyfunction!(end_scoring_from_state_json, m)?)?;
    m.add_function(wrap_pyfunction!(stone_move_outcomes_from_json, m)?)?;
    m.add_function(wrap_pyfunction!(plate_completability_json, m)?)?;
    m.add_function(wrap_pyfunction!(state_json_to_exact_json, m)?)?;
    m.add_function(wrap_pyfunction!(scoring_shaping_e_json, m)?)?;
    m.add_function(wrap_pyfunction!(ownership_ek_plate_points_json, m)?)?;
    m.add_function(wrap_pyfunction!(selfplay_profile_reset, m)?)?;
    m.add_function(wrap_pyfunction!(selfplay_profile_json, m)?)?;
    m.add_function(wrap_pyfunction!(entity_infer_compare_json, m)?)?;
    m.add_function(wrap_pyfunction!(entity_native_eval_json, m)?)?;
    m.add_function(wrap_pyfunction!(net_arena_choice_state_json, m)?)?;
    m.add_function(wrap_pyfunction!(net_search_root_report_states_json_batch, m)?)?;
    m.add_function(wrap_pyfunction!(net_leaf_children_states_json_batch, m)?)?;
    m.add_function(wrap_pyfunction!(heuristic_arena_choice_state_json, m)?)?;
    m.add_function(wrap_pyfunction!(tiling_choice_state_json, m)?)?;
    m.add_function(wrap_pyfunction!(tiling_completion_states_json, m)?)?;
    m.add_function(wrap_pyfunction!(start_placement_choice_state_json, m)?)?;
    m.add_class::<crate::py::PyGame>()?;
    m.add_class::<crate::referee::RefereeGame>()?;
    m.add_class::<crate::referee::FrozenWorkerEngine>()?;
    Ok(())
}

#[cfg(test)]
mod contract_stamp_tests {
    use super::*;

    /// A2-Golden-Waechter (`docs/DESIGN_conventions_as_checks.md`
    /// Abschnitt "A2"): haelt den HEUTIGEN Vertragshash als Literal fest.
    /// Aendert sich `INPUT_SIZE`, `NUM_PLANES_CHANNELS`, `NUM_ACTIONS` ODER
    /// die in `contract_canonical_string` nachgebildete ONNX-Kopf-
    /// Interpretation von `net.rs`, wird dieser Test ROT --
    /// KONSEQUENZ: Bestandschampions (bereits trainierte/gegatete .onnx-
    /// Checkpoints) bekommen dann andere Eingaben/Kopf-Zuordnungen als die,
    /// mit denen sie trainiert/gegatet wurden -- vor einem bewussten Update
    /// dieses Literals pruefen, ob genau das beabsichtigt ist (neue
    /// Modellgeneration) oder ein Versehen (siehe Design-Dokument Abschnitt
    /// "A2" fuer die zwei realen Vorfaelle, die diesen Waechter motivieren).
    /// **Neu gesetzt 2026-08-25** (vorher `a169ebf0a4451e08`), Anlass:
    /// STATUS.md "(A) Zwei Erreichbarkeits-Eingabeebenen" --
    /// `INPUT_SIZE` 708 -> 714 (+6 `col_f_max`) und
    /// `NUM_PLANES_CHANNELS` 76 -> 77 (+1 Ebene Erreichbarkeit).
    ///
    /// Die Frage, die dieser Waechter stellt -- "bekommen Bestandschampions
    /// andere Eingaben?" -- ist GEMESSEN beantwortet und nicht hergeleitet:
    /// `tools/parity_probe.py` nach Wheel-Neubau liefert unveraendert
    /// `8c6684ffba06cf3e...` ("Defaults sind byte-identisch zum Bestand").
    /// Der Champion rechnet also bitgleich weiter. Der Grund ist baulich:
    /// beide neuen Groessen haengen am ENDE ihres Blocks, und
    /// `net::split_planes_flat_batch_src` kuerzt den Planes-Block auf die
    /// MODELL-Breite und liest den Flat-Block ab der QUELL-Grenze -- die
    /// zusaetzliche Ebene und die sechs Werte fallen fuer ein Altmodell
    /// weg, der Rest bleibt Wert fuer Wert derselbe.
    ///
    /// Damit ist zugleich der Beleg erbracht, den die Kompatibilitaets-
    /// Schicht bis dahin schuldig war: bis 2026-08-25 war nur gezeigt, dass
    /// sie bei GLEICHER Breite nichts bricht.
    ///
    /// **Neu gesetzt 2026-08-27** (vorher `a3f61f246d9bbf5c`), Anlass:
    /// `evaluations/PREREG_special_tile_yield.md` par.4a --
    /// `NUM_PLANES_CHANNELS` 77 -> 79 (+2 Ebenen: ausstehender
    /// Spezialfeld-Ertrag `pattern_row + 1`, Abstand zur Ausloesung 0..3).
    /// `INPUT_SIZE` bleibt 714, `NUM_ACTIONS` bleibt 406, die Kopf-Liste
    /// bleibt unveraendert -- die Rotlaerm-Ursache ist ausschliesslich die
    /// Kanalzahl.
    ///
    /// ADDITIV wie der Schritt davor: beide Ebenen haengen am ENDE des
    /// Planes-Blocks, und `net::split_planes_flat_batch_src` kuerzt den
    /// Planes-Block auf die MODELL-Breite (`c*h*w` aus dem geladenen ONNX,
    /// `net.rs::build_inputs`/`net_ort.rs::build_ort_inputs`), waehrend der
    /// Flat-Block ab `features::NUM_PLANES_VALUES` gelesen wird. Ein
    /// 77-Kanal-Altmodell sieht dadurch Wert fuer Wert dieselben Eingaben
    /// wie vorher und spielt bitgleich weiter; das v22-Training benutzt 79.
    ///
    /// **Neu gesetzt 2026-09-05** (vorher `efd564d87bac2722`), Anlass:
    /// `evaluations/PREREG_stack_top_feature.md` par.10 (Sicht-Arm v24-b04) --
    /// `INPUT_SIZE` 714 -> 744 (+30 Flachwerte am ENDE: Plattentyp der
    /// obersten Stapelplatte und der drei Auslage-Platten 8, Strafleisten-
    /// Farben 10, Phantom-Anteil je Musterreihe 12). `NUM_PLANES_CHANNELS`
    /// bleibt 79, `NUM_ACTIONS` 406, Kopf-Liste unveraendert. Additiv wie die
    /// Schritte davor: `net.rs::build_inputs` kuerzt den Flat-Block auf die
    /// MODELL-Breite (Flat(n) und PlanesPlusFlat); der Champion `v23-b01_k3p10`
    /// (714) spielt bitgleich weiter -- belegt durch
    /// `net_parity_hash_matches_champion_fixture`, das im selben Lauf GRUEN
    /// blieb, in dem dieser Waechter rot wurde. Der eingefrorene Champion
    /// traegt den alten Hash im Manifest; sein Referee-Handshake ist ab jetzt
    /// eine Cross-Aera-Messung (Aera-Regel 2026-08-29).
    ///
    /// **Neu gesetzt 2026-09-12** (vorher `c65768636c0560a7`), Anlass:
    /// `evaluations/PREREG_code_cleanup_closeout.md` par.3 Punkt 8 (A10) --
    /// der Vertragsstring nennt jetzt auch `PLANES_H`/`PLANES_W` (6/6) und den
    /// Kopf `ownership`, den `net.rs::detect_own_head` namentlich sucht. Kein
    /// Wert im Eingabe- oder Ausgabevertrag hat sich geaendert; der Hash
    /// wechselt, weil er MEHR abdeckt. Bestandschampions spielen bitgleich
    /// weiter (Netz-Paritaets-Fixture im selben Lauf gegengeprueft, s. dort).
    ///
    /// **Neu gesetzt 2026-09-13** (vorher `39648b95bbba1acf`, davor
    /// `20b442a8164f748d`), Anlass: `PREREG_stack_top_feature.md` par.17 und
    /// `PREREG_v29_window.md` par.6c (Sicht-Arm v29-b03) -- `INPUT_SIZE`
    /// 755 -> 794 (+39 Flachwerte am ENDE: Abschnitt 16 in `features.rs`,
    /// die Sichtpunkte P.3, P.7, P.9 und P.11 bis P.15).
    /// `NUM_PLANES_CHANNELS` bleibt 79, `NUM_ACTIONS` 406, Kopf-Liste
    /// unveraendert.
    ///
    /// Additiv wie die Schritte davor, und diesmal an beiden Zweigen
    /// nachgelesen: `net.rs::build_inputs` kuerzt den Flat-Block auf die
    /// MODELL-Breite -- im Flat-Fall an Z.425, im PlanesPlusFlat-Fall (der
    /// des 2D-Champions) ueber `split_planes_flat_batch_src` an Z.982, wo
    /// der Flat-Block ab der QUELL-Grenze gelesen und auf `flat_len`
    /// begrenzt wird. Der Champion `v28-b02_brierbest` (755) sieht die 39
    /// neuen Werte also nie und spielt bitgleich weiter.
    ///
    /// **Die Netz-Paritaets-Fixture wechselt trotzdem** (`self_play.rs`
    /// par.17-Notiz): sie hasht die RECORDS, nicht die Netz-Eingaben, und
    /// Abschnitt 16 bringt mit `dome_pool_view.blocks[].designs` ein neues
    /// Record-Feld mit. Das ist ein Serialisierungs-Artefakt, keine
    /// Verhaltensaenderung -- dieselbe Lage wie bei der Anker-Drift am
    /// 2026-09-12.
    ///
    /// **Neu gesetzt 2026-09-17** (vorher `39994362fba145a6`), Anlass:
    /// `PREREG_round_transition_search_sampling.md` par.18 (Variante C, Arm
    /// `v29-b07`) -- `INPUT_SIZE` 794 -> 884 (+90 Flachwerte am ENDE: Abschnitt
    /// 17 in `features.rs`, je Spieler 36 Zellen "wird in dieser Runde getilt"
    /// plus 9 Slots "wird vollendet"). `NUM_PLANES_CHANNELS` bleibt 79,
    /// `NUM_ACTIONS` 406, Kopf-Liste unveraendert; Kuerzung auf die
    /// MODELL-Breite wie oben, Bestandschampions spielen bitgleich weiter.
    ///
    /// Der neue Wert ist NACHGERECHNET, nicht abgeschrieben: FNV-1a-64 ueber
    /// `INPUT_SIZE=884;NUM_PLANES_CHANNELS=79;PLANES_H=6;PLANES_W=6;NUM_ACTIONS=406;HEADS=policy,value,moon,points,opp_points,ownership`
    /// ergibt `cfd94509f0aab102`; dieselbe Rechnung mit 794 reproduziert den
    /// alten Literal `39994362fba145a6` (Gegenprobe des Verfahrens).
    ///
    /// Die **Netz-Paritaets-Fixture bleibt diesmal GUELTIG**: Variante C legt
    /// KEIN Record-Feld an, und eine reine Encoder-Verlaengerung bewegt den
    /// Record-Hash nachweislich nicht (`PREREG_stack_top_feature.md` par.17a,
    /// dritter Beleg).
    ///
    /// **Neu gesetzt 2026-09-18** (vorher `cfd94509f0aab102`), Anlass: Weg A
    /// und R3/R2 in EINEM Zug (`PREREG_moon_stack_order.md` par.12.6,
    /// `PREREG_dome_return_order.md` par.12.7) -- `NUM_ACTIONS` 406 -> 414
    /// (5 IDs `choose_moon_top` + 3 IDs `choose_return_first`, hinten
    /// angehaengt) und `INPUT_SIZE` 884 -> 888 (+4 Flachwerte am ENDE:
    /// Abschnitt 18 in `features.rs`, die geordneten Designs des obersten
    /// eigenen Rueckgabeblocks). `NUM_PLANES_CHANNELS` bleibt 79, die
    /// Kopf-Liste unveraendert.
    ///
    /// **Bestandsnetze bleiben spielbar, und zwar aus zwei getrennten
    /// Gruenden** (additive Regel `project_2d_encoder_must_be_additive`):
    /// eingangsseitig kuerzt `Net::build_inputs` auf die vom MODELL deklarierte
    /// Breite (884 bzw. 755 bzw. 744), ausgangsseitig bekommt eine Seite die
    /// beiden neuen Entscheidungsknoten nur, wenn ihr Netz mindestens
    /// `NUM_ACTIONS` Policy-Ausgaenge hat (`net_mcts::
    /// net_supports_extended_action_nodes` ueber `Net::policy_width`, gesetzt in
    /// `self_play::unified_game_loop`). Ein 406er-Netz spielt also weiter die
    /// kanonische Mondreihenfolge und die Rueckgabe nach `return_order_mode` --
    /// Zug fuer Zug wie vorher.
    ///
    /// Auch dieser Wert ist NACHGERECHNET (Python, FNV-1a-64, 2026-09-18):
    /// `INPUT_SIZE=888;NUM_PLANES_CHANNELS=79;PLANES_H=6;PLANES_W=6;NUM_ACTIONS=414;HEADS=policy,value,moon,points,opp_points,ownership`
    /// ergibt `6ef829e564c58bd5`. Gegenprobe des Verfahrens im selben Lauf:
    /// 884/406 reproduziert `cfd94509f0aab102`, 794/406 reproduziert
    /// `39994362fba145a6`.
    ///
    /// Die **Netz-Paritaets-Fixture wechselt diesmal**: `designs_ordered`
    /// (R2/P.16) ist ein neues RECORD-Feld, und die Fixture hasht Records
    /// (dieselbe Lage wie bei Abschnitt 16). Verhaltensaenderung ist das keine.
    ///
    /// **Neu gesetzt 2026-11-30** (vorher `6ef829e564c58bd5`), Anlass: K2
    /// (`PREREG_entity_search_generations.md` par.3), `NUM_ACTIONS` 414 -> 415
    /// (eine ID `dome_stack_stop` hinten angehaengt), sonst nichts. NACHGERECHNET
    /// (Python, FNV-1a-64, 2026-11-30):
    /// `INPUT_SIZE=888;NUM_PLANES_CHANNELS=79;PLANES_H=6;PLANES_W=6;NUM_ACTIONS=415;HEADS=policy,value,moon,points,opp_points,ownership`
    /// ergibt `b0a3c90f88afa9de`; Gegenprobe mit 414 reproduziert
    /// `6ef829e564c58bd5`. 414er-Netze bleiben spielbar: die Zusatzknoten
    /// haengen an `net_mcts::EXTENDED_NODES_MIN_POLICY_WIDTH` (414), und
    /// "aufhoeren" bekommt ein virtuelles Logit (`net_mcts::policy_logit_for_id`).
    ///
    /// **Neu gesetzt 2026-11-30, zweites Mal** (vorher `b0a3c90f88afa9de`),
    /// Anlass: K7 (`PREREG_entity_search_generations.md` par.6) -- `net.rs`
    /// liest die Kernausgaenge per NAME, `moon` ist optional; Kopfliste
    /// `moon` -> `moon?`, sonst nichts. NACHGERECHNET (Python, FNV-1a-64,
    /// 2026-11-30):
    /// `INPUT_SIZE=888;NUM_PLANES_CHANNELS=79;PLANES_H=6;PLANES_W=6;NUM_ACTIONS=415;HEADS=policy,value,moon?,points,opp_points,ownership`
    /// ergibt `0977bda618894b9d`; Gegenprobe mit der alten Kopfliste
    /// reproduziert `b0a3c90f88afa9de`. Tessa liest bitgleich (alle ihre
    /// Ausgaenge tragen Namen, Indizes 0..3 unveraendert).
    ///
    /// **Neu gesetzt 2026-12-03** (vorher `0977bda618894b9d`), Anlass: S1 des
    /// Netz-Tilings (`PREREG_entity_net_tiling.md` par.4i-b), `NUM_ACTIONS`
    /// 415 -> 451 (36 Zell-IDs `features::tiling_cell_action_id` hinten
    /// angehaengt), sonst nichts. Kanonische Zeichenkette:
    /// `INPUT_SIZE=888;NUM_PLANES_CHANNELS=79;PLANES_H=6;PLANES_W=6;NUM_ACTIONS=451;HEADS=policy,value,moon?,points,opp_points,ownership`
    /// (FNV-1a-64, Literal unten; Gegenprobe mit 415 reproduziert
    /// `0977bda618894b9d`). 415er-Netze bleiben spielbar: die Suche fragt die
    /// Zell-IDs nie ab, und die S1-Zellwahl haengt an
    /// `net_mcts::TILING_POLICY_MIN_POLICY_WIDTH` (451).
    ///
    /// **Neu gesetzt 2026-12-17** (vorher `38924f14344daf15`), Anlass: S3 des
    /// Netz-Tilings (`PREREG_entity_net_tiling.md` par.4i-h-7), `NUM_ACTIONS`
    /// 451 -> 467 (15 Chip-Arten-IDs und die Abschluss-ID hinten angehaengt),
    /// sonst nichts (Gegenprobe mit 451 reproduziert `38924f14344daf15`).
    /// 451er-Netze bleiben spielbar: der Chip-Prior haengt am Tor
    /// `net_mcts::CHIP_POLICY_MIN_POLICY_WIDTH` (467).
    #[test]
    fn contract_hash_matches_pinned_literal() {
        assert_eq!(
            contract_hash(),
            "a1741081e1b02a96",
            "A2-Vertragshash hat sich veraendert -- Bestandschampions bekommen \
             andere Eingaben (siehe Testdoku)"
        );
    }

    /// Gegenprobe-Beleg (nicht Teil der eigentlichen Pruefung, sondern
    /// Dokumentation): der Hash haengt tatsaechlich von den Vertragsgroessen
    /// ab -- ein anderer `NUM_ACTIONS`-Wert aendert die kanonische
    /// Zeichenkette (und damit den Hash) nachweislich.
    #[test]
    fn contract_canonical_string_reflects_current_constants() {
        let s = contract_canonical_string();
        assert!(s.contains(&format!("INPUT_SIZE={}", crate::features::INPUT_SIZE)));
        assert!(s.contains(&format!("NUM_PLANES_CHANNELS={}", crate::features::NUM_PLANES_CHANNELS)));
        assert!(s.contains(&format!("NUM_ACTIONS={}", crate::net_mcts::NUM_ACTIONS)));
        assert!(s.contains("HEADS=policy,value,moon?,points,opp_points"));
    }

    /// `engine_config_json()` muss den IDENTISCHEN Hash exponieren, den
    /// [`contract_hash`] direkt liefert -- die JSON-Extraktion ist reines
    /// Auslesen, keine zweite Berechnung.
    #[test]
    fn engine_config_json_exposes_matching_contract_hash() {
        let json_str = engine_config_json();
        let parsed: serde_json::Value = serde_json::from_str(&json_str).expect("gueltiges JSON");
        assert_eq!(parsed["contract_hash"].as_str(), Some(contract_hash().as_str()));
        assert_eq!(parsed["input_size"].as_u64(), Some(crate::features::INPUT_SIZE as u64));
        assert_eq!(
            parsed["num_planes_channels"].as_u64(),
            Some(crate::features::NUM_PLANES_CHANNELS as u64)
        );
    }
}

/// E4-Export (`stone_move_outcomes_from_json`): ein kleines Brett mit bekannter
/// Folge, einmal ueber den Rumpf und einmal ueber den JSON-Rueckweg.
#[cfg(test)]
mod stone_move_outcomes_tests {
    use super::*;
    use crate::board::PatternLine;
    use crate::tile::TileColor;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    /// Spieler 0 am Zug; Fabrik 0 traegt Blau x3 + Rot x1; alle Musterreihen
    /// leer bis auf Reihe 2 (Kapazitaet 3) mit einem Blau; Strafleiste leer.
    fn known_board() -> (crate::state::GameState, usize) {
        let mut rng = StdRng::seed_from_u64(17);
        let mut s = crate::state::setup_new_game(["P0".into(), "P1".into()], 0, &mut rng);
        for p in s.players.iter_mut() {
            p.start_tile_pending = false;
        }
        s.phase = crate::state::Phase::Drafting;
        s.current_player = 0;
        s.factories[0].sun_tiles = vec![TileColor::Blau, TileColor::Blau, TileColor::Blau, TileColor::Rot];
        let fid = s.factories[0].factory_id;
        let p = &mut s.players[0];
        p.pattern_lines = (0..6).map(PatternLine::new).collect();
        p.pattern_lines[2].tiles = vec![TileColor::Blau];
        p.pattern_lines[2].color = Some(TileColor::Blau);
        p.broken_tiles.clear();
        (s, fid)
    }

    fn find<'a>(out: &'a [serde_json::Value], fid: usize, color: &str, row: i64) -> Vec<&'a serde_json::Value> {
        out.iter()
            .filter(|e| {
                e["source"] == "SMALL_FACTORY_SUN"
                    && e["factory_id"].as_u64() == Some(fid as u64)
                    && e["color"] == color
                    && e["row"].as_i64() == Some(row)
            })
            .collect()
    }

    fn check_known_board(out: &[serde_json::Value], fid: usize) {
        // (Reihe, in die Reihe, Ueberlauf, Reihe voll, Fuellstand vorher)
        let expected: [(i64, u64, u64, Option<bool>, Option<u64>); 5] = [
            (0, 1, 2, Some(true), Some(0)),
            (1, 2, 1, Some(true), Some(0)),
            (2, 2, 1, Some(true), Some(1)),
            (3, 3, 0, Some(false), Some(0)),
            (-1, 0, 3, None, None),
        ];
        for (row, into, overflow, full, fill_before) in expected {
            let hits = find(out, fid, "blau", row);
            assert_eq!(hits.len(), 1, "Blau aus F{fid} in Reihe {row}: genau EIN Eintrag erwartet, {}", hits.len());
            let e = hits[0];
            assert_eq!(e["player"].as_u64(), Some(0));
            assert_eq!(e["tiles_taken"].as_u64(), Some(3), "Reihe {row}: Sonne nimmt alle drei Blau");
            assert_eq!(e["tiles_into_row"].as_u64(), Some(into), "Reihe {row}: tiles_into_row");
            assert_eq!(e["overflow_to_floor"].as_u64(), Some(overflow), "Reihe {row}: overflow_to_floor");
            assert_eq!(e["row_full_after"].as_bool(), full, "Reihe {row}: row_full_after");
            assert_eq!(e["row_fill_before"].as_u64(), fill_before, "Reihe {row}: row_fill_before");
            assert_eq!(e["took_first_player_marker"].as_bool(), Some(false));
            assert_eq!(e["action"]["type"], "stone");
        }
        // Rot passt nicht in die Blau-Reihe 2 -- kein Eintrag.
        assert!(find(out, fid, "rot", 2).is_empty(), "Rot in die Blau-Reihe waere illegal");
        // Rot in die leere Reihe 0: ein Stein, kein Ueberlauf.
        let rot0 = find(out, fid, "rot", 0);
        assert_eq!(rot0.len(), 1);
        assert_eq!(rot0[0]["tiles_into_row"].as_u64(), Some(1));
        assert_eq!(rot0[0]["overflow_to_floor"].as_u64(), Some(0));
    }

    #[test]
    fn known_board_on_state() {
        let (s, fid) = known_board();
        let before = s.clone();
        let out = stone_move_outcomes(&s);
        check_known_board(&out, fid);
        // Der Eingabezustand bleibt unberuehrt (Zuege laufen auf Klonen).
        assert_eq!(crate::serialize::state_to_json(&s, true), crate::serialize::state_to_json(&before, true));
    }

    #[test]
    fn known_board_through_record_json() {
        let (s, fid) = known_board();
        let record_state = crate::serialize::state_to_json(&s, true).to_string();
        let raw = stone_move_outcomes_from_json(record_state).expect("Export");
        let parsed: serde_json::Value = serde_json::from_str(&raw).expect("JSON");
        let out = parsed.as_array().expect("Array").clone();
        check_known_board(&out, fid);
    }

    #[test]
    fn non_drafting_state_yields_empty_list() {
        let leaf = crate::round_transition::drive_to_first_round_end(51);
        assert_ne!(leaf.phase, crate::state::Phase::Drafting);
        assert!(stone_move_outcomes(&leaf).is_empty());
    }
}

/// SR5-Sonde (`round5_enumeration_compare_from_json`): Einstieg ueber den
/// JSON-Rueckweg einer Runde-5-Tiling-Stellung, die Felder der Ausgabe und die
/// Fehlerfaelle.
#[cfg(test)]
mod round5_enumeration_compare_tests {
    use super::*;
    use crate::dome::{build_dome_tile_pool, BonusChip};
    use crate::state::{setup_new_game, Phase};
    use crate::tile::TileColor::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn round5_state() -> crate::state::GameState {
        let mut rng = StdRng::seed_from_u64(7);
        let mut s = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
        for p in s.players.iter_mut() {
            p.start_tile_pending = false;
        }
        s.phase = Phase::Tiling;
        s.round_number = 5;
        s.current_player = 0;
        let tile = build_dome_tile_pool()[2].clone();
        s.players[0].dome_grid.place_dome_tile(tile, 1, 0).unwrap();
        s.players[0].pattern_lines[2].add_tiles(&[Rot, Rot]);
        s.players[0].pattern_lines[3].add_tiles(&[Blau, Blau, Blau]);
        s.players[0].bonus_chips = vec![
            BonusChip { chip_id: 0, colors: vec![Blau, Rot] },
            BonusChip { chip_id: 1, colors: vec![Blau] },
            BonusChip { chip_id: 2, colors: vec![Rot] },
        ];
        s
    }

    #[test]
    fn compare_reports_both_ways_and_the_big_budget() {
        let json = crate::serialize::state_to_json(&round5_state(), true).to_string();
        let out: serde_json::Value =
            serde_json::from_str(&round5_enumeration_compare_from_json(json, None, 10).unwrap()).unwrap();
        let b = &out["bestand"];
        let e = &out["enumeration"];
        let big = &out["enumeration_big"];
        assert_eq!(out["player"], 0);
        assert!(b["final_score"].is_i64() && b["steps"].is_u64() && b["wall_s"].is_f64());
        assert!(b["leaves"].as_u64().unwrap() >= 1);
        assert_eq!(e["complete"], serde_json::json!(true));
        assert_eq!(e["node_budget"], 20_000);
        assert_eq!(big["node_budget"], 200_000);
        assert_eq!(big["max_completions"], 5_120);
        // Vollstaendige Aufzaehlung ist nie schlechter als der Bestand; die grosse gleich der kleinen.
        assert!(out["gain"].as_i64().unwrap() >= 0);
        assert_eq!(out["gap_big_vs_enumeration"], 0);
        assert_eq!(e["final_score"], big["final_score"]);
        assert_eq!(out["same_step"].as_bool(), Some(e["first_step"] == b["first_step"]));
    }

    #[test]
    fn compare_rejects_other_phases_rounds_and_bad_arguments() {
        let mut s = round5_state();
        s.round_number = 4;
        let j4 = crate::serialize::state_to_json(&s, true).to_string();
        assert!(round5_enumeration_compare_from_json(j4, None, 10).is_err());
        let mut d = round5_state();
        d.phase = Phase::Drafting;
        let jd = crate::serialize::state_to_json(&d, true).to_string();
        assert!(round5_enumeration_compare_from_json(jd, None, 10).is_err());
        let j = crate::serialize::state_to_json(&round5_state(), true).to_string();
        assert!(round5_enumeration_compare_from_json(j.clone(), Some(2), 10).is_err());
        assert!(round5_enumeration_compare_from_json(j.clone(), None, 0).is_err());
        assert!(round5_enumeration_compare_from_json("{".into(), None, 10).is_err());
        // Brett 1 hat nichts zu legen: der Bestand hat keine Wahl, die Aufzaehlung nur "aufhoeren".
        let out: serde_json::Value =
            serde_json::from_str(&round5_enumeration_compare_from_json(j, Some(1), 2).unwrap()).unwrap();
        assert_eq!(out["bestand"]["has_choice"], serde_json::json!(false));
        assert!(out["bestand"]["final_score"].is_null() && out["gain"].is_null());
        assert_eq!(out["same_step"], serde_json::json!(false));
        assert_eq!(out["enumeration"]["completions"], 1);
    }
}

/// S0-Vergleichssonde (`tiling_s0_compare_batch_json`): Fehlerpfade und das
/// Ausgabeschema ohne Netz (leere Modellliste; die Netzwahl selbst ist
/// `self_play::resolve_tiling_step_value_select`, dort getestet).
#[cfg(test)]
mod tiling_s0_compare_tests {
    use super::*;
    use crate::dome::build_dome_tile_pool;
    use crate::state::{setup_new_game, Phase};
    use crate::tile::TileColor::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn round_state(round: u32) -> crate::state::GameState {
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
        s
    }

    #[test]
    fn s0_compare_rejects_bad_json_and_wrong_phase_or_round() {
        assert!(tiling_s0_compare_batch_json(vec!["{".into()], vec![]).is_err());
        let r5 = crate::serialize::state_to_json(&round_state(5), true).to_string();
        assert!(tiling_s0_compare_batch_json(vec![r5], vec![]).is_err());
        let mut d = round_state(2);
        d.phase = Phase::Drafting;
        let jd = crate::serialize::state_to_json(&d, true).to_string();
        let ok = crate::serialize::state_to_json(&round_state(2), true).to_string();
        // Ein kaputter Zustand an zweiter Stelle bricht den ganzen Stapel (der Fehlertext nennt den
        // Index; PyErr::to_string braucht im Test keinen Interpreter, darum nur is_err).
        assert!(tiling_s0_compare_batch_json(vec![ok, jd], vec![]).is_err());
        assert!(tiling_s0_compare_batch_json(vec![], vec!["gibt_es_nicht.onnx".into()]).is_err());
    }

    #[test]
    fn completion_states_binding_rejects_bad_input_and_returns_items() {
        assert!(tiling_completion_states_json("{".into(), None, None).is_err());
        let mut d = round_state(2);
        d.phase = Phase::Drafting;
        let jd = crate::serialize::state_to_json(&d, true).to_string();
        assert!(tiling_completion_states_json(jd, None, None).is_err());
        let j = crate::serialize::state_to_json(&round_state(3), true).to_string();
        let out: serde_json::Value =
            serde_json::from_str(&tiling_completion_states_json(j.clone(), Some(0), Some(2)).unwrap()).unwrap();
        assert!(out["completions"].as_u64().unwrap() >= 1);
        assert!(!out["items"].as_array().unwrap().is_empty() && out["items"].as_array().unwrap().len() <= 2);
        assert!(tiling_completion_states_json(j, Some(5), None).is_err());
    }

    #[test]
    fn s0_compare_schema_without_nets() {
        let j = crate::serialize::state_to_json(&round_state(3), true).to_string();
        let out: serde_json::Value =
            serde_json::from_str(&tiling_s0_compare_batch_json(vec![j], vec![]).unwrap()).unwrap();
        let r = &out[0];
        assert_eq!(r["round"], 3);
        assert_eq!(r["player"], 0);
        assert!(r["completions"].as_u64().unwrap() >= 1);
        assert_eq!(r["empty"], serde_json::json!(false));
        assert_eq!(r["nets"].as_array().unwrap().len(), 0);
        assert_eq!(r["same_completion"].as_array().unwrap().len(), 0);
    }
}
