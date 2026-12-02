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

/// Standard-UCT-Konstante der Self-Play-Suche (= `py.rs::AI_C`).
pub const SELF_PLAY_C: f64 = 0.3;

/// Temperatur für die AUFGEZEICHNETE Policy-Target (scharf → Destillation der
/// Heuristik-Wahl). Entkoppelt von der Play-Temperatur (die fürs Sampeln der
/// gespielten Aktion sorgt und die Zustandsvielfalt erhält). Niedriger = schärfer.
pub const TARGET_TEMP: f64 = 0.15;

/// Boden-Wallclock für den Hänger-Schutz, unabhängig von der Sim-Zahl — sehr
/// niedrige Sims (Tests, kleine Debug-Läufe) sollen trotzdem nie unter dieses
/// Minimum fallen.
const MIN_GAME_TIMEOUT_SECS: u64 = 30;

/// Hänger-Schutz-Wallclock für reine Heuristik-Partien (`play_one_game`,
/// `play_arena_game`), SKALIERT mit der tatsächlich verwendeten Sim-Zahl statt
/// eines fixen Werts — ein fixer Wert (früher 30s, kalibriert auf niedrige
/// Sim-Zahlen, "normal 1-4s") reißt bei jeder künftigen Erhöhung der Sims
/// wieder: bei 400 Sims plus den seit diesem Zyklus zusätzlichen
/// Blattbewertungskosten (Wertungsplatten-/Unplaceable-Penalty-Projektion pro
/// Knoten) wurden Partien vereinzelt vor Rundenende abgebrochen, scores/winner
/// sind dann kein echtes Endergebnis. Faktor 0.3s/Sim kalibriert so, dass bei
/// 400 Sims wie zuletzt 120s Puffer herauskommen.
fn heuristic_game_timeout_secs(sims: u32) -> u64 {
    ((sims as u64 * 3) / 10).max(MIN_GAME_TIMEOUT_SECS)
}

/// Hänger-Schutz-Wallclock für netzbeteiligte Partien (`play_net_game`,
/// `play_net_vs_net_game`, `play_net_self_play_game`) — jede Simulation
/// braucht eine ONNX-Inferenz, das ist deutlich langsamer als reine
/// Heuristik-Suche, daher ein höherer Faktor pro Sim als bei
/// `heuristic_game_timeout_secs`. SKALIERT mit der Sim-Zahl aus demselben
/// Grund: bei 30s fix wurden Self-Play-Partien bei 400 Sims systematisch vor
/// Rundenende (Runde 3-4 von 5) abgeschnitten — die aufgezeichneten
/// scores/winner solcher Partien sind dann KEIN echtes Endergebnis
/// (Wertungsplatten werden nur bei Phase::End angewendet), was das gesamte
/// Punkte-Marge-Value-Target korrumpiert. Faktor 0.45s/Sim kalibriert so, dass
/// bei 400 Sims wie zuletzt 180s Puffer herauskommen.
fn net_game_timeout_secs(sims: u32) -> u64 {
    ((sims as u64 * 9) / 20).max(MIN_GAME_TIMEOUT_SECS)
}

// ── Partie-Abbruch: Schrittlimit statt Wanduhr (STATUS "Partie-Zeitlimit
// ersetzen", Nutzer 2026-10-01) ─────────────────────────────────────────────
//
// Bis 2026-10-01 brach die Arena-Partie bei Wanduhr >= `net_game_timeout_secs`
// ab (bei 400 Sims 180 s) und ging OHNE Markierung mit dem Zwischenstand in
// die Wertung. Eine Wanduhr als Abbruchbedingung ist lastabhaengig: dieselbe
// Partie endet unter CPU-Nebenlast frueher als ohne, das Ergebnis haengt also
// an der Maschine statt am Seed. Neu:
//
//   1. Die EIGENTLICHE Abbruchbedingung ist ein deterministisches
//      Schrittlimit ([`MAX_GAME_STEPS`]) -- gleicher Seed, gleiche Partie,
//      gleicher Abbruchpunkt, unabhaengig von der Last.
//   2. Die Wanduhr bleibt nur als Haenger-Alarm: in den Arena-Pfaden
//      [`ARENA_HANG_ALARM_FACTOR`]-mal grosszuegiger als das alte Limit
//      ([`net_arena_hang_alarm_secs`], [`heuristic_arena_hang_alarm_secs`]).
//      Greift er, ist das Ergebnis als unvollstaendig markiert (`completed:
//      false`, `abort_reason: "hang_alarm"`) und `tools/paired_gating.py`
//      bricht den Lauf ab, statt die Partie zu werten.
//   3. Die Self-Play-Pfade behalten ihre bisherigen Wanduhr-Werte: dort sind
//      sie mit `EXTRA_GAME_TIMEOUT_SECS` bereits grosszuegig (Netz) bzw. bei
//      Heuristik-Partien ein Vielfaches der Normaldauer, jedes Ergebnis traegt
//      schon `completed`, und der praeemptive Watchdog
//      (`run_with_watchdog`, Deadline = alter Wert + `WATCHDOG_MARGIN_SECS`)
//      ist an genau diesen Wert gekoppelt -- ein groesserer Schleifen-Alarm
//      dort wuerde nie greifen, weil der Watchdog vorher abbricht.

/// Deterministisches Schrittlimit je Partie: Zahl der Schleifendurchlaeufe
/// (Startsetzung, Drafting-Entscheide inkl. der Zusatzknoten fuer Kuppel/
/// Rueckgabe, Tiling-Einzelschritte), also dieselbe Zaehlung wie das
/// Summary-Feld `steps` plus der eine Abschluss-Durchlauf.
///
/// Begruendung der Groesse, GEPRUEFT 2026-10-01: in allen 20
/// `evaluations/artifacts/ab_*.json` (v32/v33-Aera, 5.440 Partien,
/// Grundmenge Arena-Partien, Einheit `steps` je Partie) liegt `steps` zwischen
/// 169 und 230. 2.000 ist rund das 8,7-Fache des Maximums: weit genug weg,
/// dass keine regulaere Partie es je erreicht (also kein Zug sich bei Default
/// aendert), und eng genug, dass eine Endlosschleife ohne Fortschritt nach
/// Sekundenbruchteilen statt nach 100.000 Durchlaeufen endet. Das alte Limit
/// 100.000 stammt aus der Zeit vor jeder Messung und war faktisch nie die
/// greifende Bedingung -- die Wanduhr war es.
pub(crate) const MAX_GAME_STEPS: u32 = 2_000;

/// Faktor des Arena-Haenger-Alarms gegenueber dem alten Wanduhr-Limit.
/// Beleg (`docs/measured_runtimes.md`, Zeile "Tor 1, Seed 20261500"): 200
/// Paare @400 Sims, "rund 180 s je Block zu 5 Paaren". Ein Block sind zwei
/// NACHEINANDER laufende Rust-Aufrufe mit je 5 parallelen Partien
/// (`tools/paired_gating.py::play_pair_block`). HERLEITUNG daraus, nicht je
/// Partie gemessen: eine Partie dauert im Mittel rund 90 s Wanduhr, das alte
/// 180-s-Limit lag also nur Faktor 2 darueber -- die laengste Partie eines
/// Blocks unter Nebenlast kommt dem nahe. Faktor 10 legt den Alarm (1.800 s
/// bei 400 Sims) so weit darueber, dass er einen echten Haenger meldet, nicht
/// eine langsame Partie unter Last.
const ARENA_HANG_ALARM_FACTOR: u64 = 10;

/// Haenger-Alarm (Sekunden) netzbeteiligter Arena-Partien, siehe
/// [`ARENA_HANG_ALARM_FACTOR`]. `sims` ist das Maximum aller Sim-Zahlen,
/// die in der Partie vorkommen (inkl. eigener Runde-5-Sims einer Seite).
fn net_arena_hang_alarm_secs(sims: u32) -> u64 {
    net_game_timeout_secs(sims).saturating_mul(ARENA_HANG_ALARM_FACTOR)
}

/// Wie [`net_arena_hang_alarm_secs`] fuer die reine Heuristik-Arena.
fn heuristic_arena_hang_alarm_secs(sims: u32) -> u64 {
    heuristic_game_timeout_secs(sims).saturating_mul(ARENA_HANG_ALARM_FACTOR)
}

/// Warum eine Partie-Schleife VOR `Phase::End` endete. `as_str` ist der Wert
/// des Summary-Feldes `abort_reason`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GameAbort {
    /// [`MAX_GAME_STEPS`] (bzw. das Limit der Konfiguration) erreicht.
    StepLimit,
    /// Wanduhr-Haenger-Alarm hat gegriffen.
    HangAlarm,
}

impl GameAbort {
    fn as_str(self) -> &'static str {
        match self {
            GameAbort::StepLimit => "step_limit",
            GameAbort::HangAlarm => "hang_alarm",
        }
    }
}

/// Die eine Abbruchpruefung aller Partie-Schleifen (am Anfang jedes
/// Durchlaufs, NACH dem Hochzaehlen von `guard`). Schrittlimit zuerst: es ist
/// deterministisch und soll bei gleichzeitigem Erreichen gewinnen.
fn game_loop_abort(
    guard: u32,
    max_steps: u32,
    t_start: std::time::Instant,
    hang_alarm_secs: u64,
) -> Option<GameAbort> {
    if guard > max_steps {
        Some(GameAbort::StepLimit)
    } else if t_start.elapsed().as_secs() >= hang_alarm_secs {
        Some(GameAbort::HangAlarm)
    } else {
        None
    }
}

/// Laute Zeile, wenn eine Partie abgebrochen wurde (beide Ursachen sind im
/// Normalbetrieb nie erreicht, siehe [`MAX_GAME_STEPS`]).
fn report_game_abort(abort: GameAbort, game_seed: u64, steps: u32, t_start: std::time::Instant) {
    eprintln!(
        "⚠️  [game_abort] reason={} game_seed={game_seed} steps={steps} elapsed_s={:.1} -- \
         Partie UNVOLLSTAENDIG (completed=false), darf nicht gewertet werden.",
        abort.as_str(),
        t_start.elapsed().as_secs_f64()
    );
}

/// Schreibt die Vollstaendigkeits-Felder in ein Arena-Ergebnis: `completed`
/// IMMER (true nur bei `Phase::End`), `abort_reason` nur bei unvollstaendiger
/// Partie (`"step_limit"`, `"hang_alarm"`, oder `"loop_exit"`, wenn die
/// Schleife aus einem anderen Grund vor `Phase::End` endete).
fn insert_completion_fields(result: &mut Value, completed: bool, abort: Option<GameAbort>) {
    if let Value::Object(map) = result {
        map.insert("completed".into(), json!(completed));
        if !completed {
            map.insert("abort_reason".into(), json!(abort_reason_str(abort)));
        }
    }
}

/// Wert von `abort_reason` einer unvollstaendigen Partie: der Grund aus
/// [`GameAbort`], sonst `"loop_exit"` (Schleife endete aus anderem Grund vor
/// `Phase::End`). Gemeinsam fuer Arena-Summary und Self-Play-Records.
fn abort_reason_str(abort: Option<GameAbort>) -> &'static str {
    abort.map(GameAbort::as_str).unwrap_or("loop_exit")
}

// ── Fortschritts-Tracking: Einzelspiel-Flush + Heartbeat (Task #71) ─────────
// Wurzel-Problem (siehe self_play.py-Modulkommentar zum Chunk-Hänger-
// Supervisor): ein Chunk lief bisher komplett in EINEM Rust-Aufruf, der ALLE
// `n_games` Partien rayon-parallel spielt und erst am Ende (`.collect()`)
// irgendetwas zurückgibt -- ein harter Kill (Timeout) verwirft deshalb bis zu
// `chunk`-1 bereits fertige Partien, und der Supervisor kann "langsam unter
// Last" nicht von "tot" unterscheiden (beides sieht von außen gleich aus:
// keine Rückgabe). Fix, minimal-invasiv (Dateiformat der finalen .pkl bleibt
// UNVERÄNDERT): optional (beide Pfade `None` = Verhalten exakt wie vorher)
// schreibt JEDES fertige Spiel sofort eine Zeile in eine JSONL-Zwischendatei
// (`progress_path`), UND ein Hintergrund-Thread aktualisiert periodisch eine
// kleine Herzschlag-Datei (`heartbeat_path`) mit Zug-/Spielzählern -- der
// Python-Supervisor beobachtet deren mtime statt eines starren
// Chunk-Gesamttimeouts.

/// Öffnet (falls `progress_path` gesetzt) die JSONL-Zwischendatei im
/// Append-Modus. `None` (kein Pfad) hält das Verhalten identisch zu vorher
/// (kein Fortschritts-Tracking, z.B. Diagnose-/Arena-Aufrufe).
fn open_progress_file(progress_path: Option<&str>) -> Option<Arc<Mutex<BufWriter<File>>>> {
    progress_path.map(|p| {
        let f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(p)
            .unwrap_or_else(|e| panic!("Fortschritts-Datei '{p}' konnte nicht geoeffnet werden: {e}"));
        Arc::new(Mutex::new(BufWriter::new(f)))
    })
}

/// Schreibt EIN fertiges Spiel (dessen Step-Records) als eine JSONL-Zeile --
/// Thread-sicher (Mutex, mehrere rayon-Worker schreiben gleichzeitig
/// unterschiedliche Spiele fertig) und geflusht (minimiert das Zeitfenster
/// für eine unvollständige Zeile bei einem harten Kill mitten im Schreiben).
/// Best-effort: ein Schreibfehler (volle Platte etc.) darf den Self-Play-Lauf
/// selbst nicht abbrechen, nur diesen einen Fortschritts-Eintrag verlieren.
fn append_game_progress(file: &Option<Arc<Mutex<BufWriter<File>>>>, steps: &[Value]) {
    if let Some(f) = file {
        if let Ok(line) = serde_json::to_string(steps) {
            if let Ok(mut guard) = f.lock() {
                let _ = writeln!(guard, "{line}");
                let _ = guard.flush();
            }
        }
    }
}

/// Startet (falls `heartbeat_path` gesetzt) einen Hintergrund-Thread, der
/// alle 2s den aktuellen Zug-/Spielzähler in eine kleine JSON-Datei schreibt
/// -- der Supervisor (self_play.py) killt einen Chunk nur noch, wenn deren
/// mtime für eine Weile stillsteht (unterscheidet "läuft noch, nur langsam
/// unter Last" von "hängt/ist tot"), statt bei jedem trägen, aber lebenden
/// Chunk vorschnell abzubrechen. `move_counter` wird aus den per-Zug-Schleifen
/// in `play_one_game`/`play_net_self_play_game` inkrementiert (feinere
/// Granularität als nur "Spiel fertig" -- ein einzelnes Spiel kann bei hohen
/// Sim-Zahlen selbst deutlich länger als die 120s-Herzschlag-Toleranz
/// brauchen). Rückgabe: Stop-Flag + Thread-Handle, MUSS nach dem parallelen
/// Batch über `stop_heartbeat_reporter` aufgeräumt werden.
fn start_heartbeat_reporter(
    heartbeat_path: Option<String>,
    move_counter: Arc<AtomicU64>,
    games_counter: Arc<AtomicU64>,
) -> (Arc<AtomicBool>, Option<std::thread::JoinHandle<()>>) {
    let stop = Arc::new(AtomicBool::new(false));
    let handle = heartbeat_path.map(|hp| {
        let stop2 = Arc::clone(&stop);
        std::thread::spawn(move || {
            let write_once = |last: &mut (u64, u64)| {
                let cur = (move_counter.load(Ordering::Relaxed), games_counter.load(Ordering::Relaxed));
                if cur != *last {
                    let body = format!("{{\"moves_done\":{},\"games_done\":{}}}", cur.0, cur.1);
                    let _ = std::fs::write(&hp, body);
                    *last = cur;
                }
            };
            let mut last = (u64::MAX, u64::MAX); // erzwingt einen initialen Schreibvorgang
            loop {
                write_once(&mut last);
                if stop2.load(Ordering::Relaxed) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
            // Letzter Schreibvorgang nach dem Stop-Signal -- der finale Stand
            // (z.B. "alle Spiele fertig") muss sichtbar sein, auch wenn der
            // Supervisor genau in diesem Moment liest.
            write_once(&mut last);
        })
    });
    (stop, handle)
}

/// Signalisiert dem Heartbeat-Thread das Ende des Batches und wartet auf
/// dessen (kurzen) letzten Schreibvorgang -- verhindert einen verwaisten
/// Thread, wenn derselbe Prozess mehrere Self-Play-Aufrufe nacheinander macht.
fn stop_heartbeat_reporter(stop: Arc<AtomicBool>, handle: Option<std::thread::JoinHandle<()>>) {
    stop.store(true, Ordering::Relaxed);
    if let Some(h) = handle {
        let _ = h.join();
    }
}

// ── agent_env-Action-Serializer ──────────────────────────────────────────────

/// `factory_index` einer Stein-Aktion (Port der Logik aus
/// `agents/agent_env.py::_drafting_actions`): 0–3 = kleine Fabriken,
/// 4 = große Fabrik (Sun), 5 = globaler Mond (Aktion C, `factory_id=None`).
fn factory_index(state: &GameState, t: &TakeAction) -> i64 {
    match t.source {
        TakeSource::LargeFactorySun => 4,
        TakeSource::SmallFactoryMoon | TakeSource::LargeFactoryMoon => match t.factory_id {
            Some(fid) => factory_pos(state, fid),
            None => 5,
        },
        TakeSource::SmallFactorySun => match t.factory_id {
            Some(fid) => factory_pos(state, fid),
            None => 0,
        },
    }
}

fn factory_pos(state: &GameState, fid: usize) -> i64 {
    state
        .factories
        .iter()
        .position(|f| f.factory_id == fid)
        .map(|i| i as i64)
        .unwrap_or(0)
}

/// Mappt eine Engine-`Action` auf das agent_env-Dict (Schlüssel, die
/// `action_to_id` liest).
pub(crate) fn action_to_env_dict(state: &GameState, a: &Action) -> Value {
    match a {
        Action::Stone(m) => json!({
            "type": "stone",
            "factory_index": factory_index(state, &m.take),
            "color": m.take.color.value(),
            "row": m.place.row_index,
            // Nur Debug-/Introspektions-Info — action_to_id liest dieses Feld
            // NICHT (Moon-Order-Varianten teilen sich bewusst dieselbe ID; die
            // Suche kombiniert ihre Priors separat, siehe net_mcts.rs).
            "moon_order": m.take.moon_order.iter().map(|c| c.value()).collect::<Vec<_>>(),
        }),
        Action::ChooseDomeSlot(m) => {
            let d_idx = state
                .dome_display
                .iter()
                .position(|t| t.tile_id == m.dome_tile_id)
                .unwrap_or(0);
            json!({
                "type": "choose_dome_slot",
                "display_index": d_idx,
                "slot_row": m.slot_row,
                "slot_col": m.slot_col,
            })
        }
        Action::DrawStackPeek => json!({ "type": "dome_stack_peek" }),
        // K2: "aufhoeren zu ziehen", parameterlos (ID 414).
        Action::StopDrawStack => json!({ "type": "dome_stack_stop" }),
        Action::ChooseDrawStackSlot(m) => {
            // Position von `chosen_id` in der deduplizierten Pending-Liste --
            // exakt dieselbe Dedup-Reihenfolge wie `generate_draw_stack_moves`
            // (game.rs), damit `pending_index` konsistent zur Kandidaten-
            // generierung ist. `chosen_id` selbst fliesst NICHT in die ID ein
            // (wie bisher) -- `pending_index` ist nur eine grobe, beschraenkte
            // Ersatzdimension dafuer (siehe action_to_id/choose_draw_stack_slot).
            let mut ids: Vec<usize> =
                state.pending_stack_draw.iter().map(|t| t.tile_id).collect();
            ids.sort_unstable();
            ids.dedup();
            let pending_index = ids.iter().position(|&id| id == m.chosen_id).unwrap_or(0);
            json!({
                "type": "choose_draw_stack_slot",
                "slot_row": m.slot_row,
                "slot_col": m.slot_col,
                "pending_index": pending_index,
            })
        }
        Action::ChooseDomeRotation(rot) => json!({ "type": "choose_dome_rotation", "rotation": rot }),
        // Weg A (`PREREG_moon_stack_order.md` par.12.2 Punkt 3): die Farbe ist
        // der einzige Parameter -- welche Stufe des Knotens gerade laeuft,
        // steht NICHT im Dict (dieselbe ID-Familie fuer alle Stufen, wie bei
        // `choose_dome_rotation` fuer beide Kuppelpfade).
        Action::ChooseMoonTop(c) => json!({ "type": "choose_moon_top", "color": c.value() }),
        // R3 (`PREREG_dome_return_order.md` par.12.1): Position in der
        // ZIEHREIHENFOLGE der zurueckzulegenden Platten.
        Action::ChooseReturnFirst(pos) => {
            json!({ "type": "choose_return_first", "draw_index": pos })
        }
        Action::BonusChip(m) => json!({
            "type": "bonus_chip",
            "factory_index": factory_pos(state, m.factory_id),
        }),
        Action::Pass => json!({ "type": "pass" }),
    }
}

/// Direkter `Action → ID`-Match ohne JSON-Umweg (Performance, externer
/// Hinweis Abschnitt D, 2026-07-20) -- identische Logik zu
/// `features::action_to_id(&action_to_env_dict(state, a))`, nur ohne den
/// serde_json-Objektbau + String-Matching im heißesten Suchpfad
/// (`net_mcts::build_untried_actions`, pro legaler Aktion pro Knoten
/// aufgerufen). NUR für Drafting-Phase-Aktionen (alle `Action`-Varianten
/// decken das ab) -- Tiling-Phase-IDs (`end_tiling`/`tiling`/`use_chips` in
/// `action_to_id`) werden hier nicht gebraucht, `build_untried_actions`
/// läuft nur auf Drafting-Knoten. Parität mit dem JSON-Pfad wird per Test
/// abgesichert (`action_to_id_direct_matches_json_path_across_random_games`).
pub(crate) fn action_to_id_direct(state: &GameState, a: &Action) -> usize {
    match a {
        Action::Pass => 0,
        Action::Stone(m) => {
            let c_id: i64 = match m.take.color {
                TileColor::Blau => 0,
                TileColor::Gelb => 1,
                TileColor::Rot => 2,
                TileColor::Schwarz => 3,
                TileColor::Tuerkis => 4,
                TileColor::Wild => -1,
            }
            .max(0);
            let r_id = m.place.row_index as i64 + 1;
            let f_idx = factory_index(state, &m.take);
            (10 + c_id * 48 + r_id * 6 + f_idx).clamp(0, 273) as usize
        }
        Action::ChooseDomeSlot(m) => {
            let d_idx =
                state.dome_display.iter().position(|t| t.tile_id == m.dome_tile_id).unwrap_or(0);
            328 + d_idx * 9 + m.slot_row * 3 + m.slot_col
        }
        Action::ChooseDrawStackSlot(m) => {
            let mut ids: Vec<usize> = state.pending_stack_draw.iter().map(|t| t.tile_id).collect();
            ids.sort_unstable();
            ids.dedup();
            let pending_index = ids.iter().position(|&id| id == m.chosen_id).unwrap_or(0);
            let p_idx = pending_index.min((crate::features::MAX_PENDING_STACK_TILES - 1) as usize);
            355 + p_idx * 9 + m.slot_row * 3 + m.slot_col
        }
        Action::ChooseDomeRotation(rot) => 391 + ((*rot / 90) as usize).min(3),
        // Weg A / R3 -- Spiegel der beiden neuen Zweige in
        // `features::action_to_id` (Paritaet bewacht von
        // `action_to_id_direct_matches_json_path_across_random_games`).
        Action::ChooseMoonTop(c) => {
            let c_id = TileColor::NORMAL.iter().position(|x| x == c).unwrap_or(0);
            406 + c_id
        }
        Action::ChooseReturnFirst(pos) => 411 + (*pos).min(RETURN_ORDER_MAX_PERMUTED - 1),
        Action::BonusChip(m) => (401 + factory_pos(state, m.factory_id)) as usize,
        Action::DrawStackPeek => 405,
        Action::StopDrawStack => crate::features::DOME_STACK_STOP_ACTION_ID,
    }
}

// ── Policy-Extraktion (Port von SelfPlayMixin.search_and_get_policy) ──────────

/// Gewichtete Policy aus der Wurzelkind-Statistik:
/// `visits^(1/temp) * max(q,1e-6)^2`, normalisiert. Liefert die gewählte Aktion
/// (per Gewichten gesampelt), die Policy-Einträge (agent_env-Schema) und ob
/// der Zufalls-Rueckfall gegriffen hat (#16, dritter Wert; einziger Aufrufer
/// ist `HeuristicSelfPlayAgent::decide`).
fn drafting_policy<R: Rng + ?Sized>(
    state: &GameState,
    actions: &[Action],
    base_sims: u32,
    c: f64,
    play_temp: f64,
    rng: &mut R,
    variant: crate::mcts::HeuristicVariant,
) -> (Action, Vec<Value>, bool) {
    let sims = dynamic_sims(base_sims, actions.len());
    // `Hv1` laeuft ueber dieselbe Suche wie zuvor (`root_child_stats`
    // delegiert mit `Hv1`) -- der Anker bleibt unberuehrt.
    let stats = root_child_stats_with_variant(state, sims, c, rng, variant); // Vec<(Action, visits, q)>

    if stats.is_empty() {
        // #16: Rueckfall -- das Policy-Ziel ist eine Eins auf einem
        // ZUFAELLIGEN Zug, kein Suchergebnis. Gemeldet ueber den dritten Wert.
        let a = actions.choose(rng).cloned().unwrap_or(Action::Pass);
        let entry = json!({ "action": action_to_env_dict(state, &a), "prob": 1.0 });
        return (a, vec![entry], true);
    }

    // Gewichte für eine Temperatur: visits^(1/temp)·q², mit reinem-Visits-Fallback.
    let weights_for = |t: f64| -> (Vec<f64>, f64) {
        let inv = 1.0 / t.max(1e-6);
        let mut w: Vec<f64> = stats
            .iter()
            .map(|(_, v, q)| (*v as f64).powf(inv) * q.max(1e-6).powi(2))
            .collect();
        let mut s: f64 = w.iter().sum();
        if !(s > 0.0) {
            w = stats.iter().map(|(_, v, _)| (*v as f64).powf(inv)).collect();
            s = w.iter().sum();
        }
        (w, s)
    };

    // TARGET (aufgezeichnet): scharf via TARGET_TEMP → Destillation der besten
    // Heuristik-Züge, damit das Netz eine lernbar-scharfe Policy bekommt.
    let (tw, ts) = weights_for(TARGET_TEMP);
    let policy: Vec<Value> = if ts > 0.0 {
        stats
            .iter()
            .zip(tw.iter())
            .map(|((a, _, _), w)| json!({ "action": action_to_env_dict(state, a), "prob": w / ts }))
            .collect()
    } else {
        vec![json!({ "action": action_to_env_dict(state, &stats[0].0), "prob": 1.0 })]
    };

    // PLAY: moderate Temperatur → gespielte Aktion sampeln (Zustandsvielfalt).
    let (pw, ps) = weights_for(play_temp);
    let idx = if ps > 0.0 { weighted_index(&pw, ps, rng) } else { 0 };
    (stats[idx].0.clone(), policy, false)
}

/// Sampelt einen Index proportional zu `weights` (Summe = `total`).
fn weighted_index<R: Rng + ?Sized>(weights: &[f64], total: f64, rng: &mut R) -> usize {
    let mut r = rng.random_range(0.0..total.max(f64::MIN_POSITIVE));
    for (i, w) in weights.iter().enumerate() {
        r -= w;
        if r <= 0.0 {
            return i;
        }
    }
    weights.len().saturating_sub(1)
}

/// Deterministisches Gegenstueck zu [`weighted_index`] (τ-Annealing,
/// `evaluations/PREREG_search_path_remeasurements.md` Messung 3): liefert den
/// Index des GROESSTEN Eintrags in `weights` -- bei Gleichstand den ERSTEN
/// (stabil, reproduzierbar, kein RNG-Verbrauch). Reine Funktion ohne Netz-/
/// Env-/RNG-Zugriff, direkt ohne Suchbaum testbar. Leeres `weights` gibt `0`
/// zurueck (der einzige Aufrufer `net_drafting_policy` garantiert an dieser
/// Stelle bereits nicht-leere `stats`/`weights` -- der leere Fall ist dort
/// VOR der idx-Berechnung per Fruehausstieg abgefangen).
fn argmax_index(weights: &[f64]) -> usize {
    let mut best_i = 0usize;
    let mut best_v = f64::NEG_INFINITY;
    for (i, &w) in weights.iter().enumerate() {
        if w > best_v {
            best_v = w;
            best_i = i;
        }
    }
    best_i
}

/// Zugwahl "Besuche, dann Q": `max_by` ueber `(visits, Q)` (Fund 2, B2,
/// Vollaudit 2026-07-21, gleiches Muster wie `net_mcts::best_root_child`). Bei
/// vollem Gleichstand (gleiche Besuche UND gleiches Q) gewinnt der LETZTE
/// Eintrag (Eigenschaft von `Iterator::max_by`). Einzige Quelle fuer den
/// `deterministic`-Zweig und fuer Modus 1 des tau-Stichentscheids
/// (`PREREG_asymmetric_selfplay.md` par.5e1), damit beide nicht auseinanderlaufen.
/// Leeres `stats` -> `0`.
fn visits_then_q_index(stats: &[(Action, u32, f64)]) -> usize {
    stats
        .iter()
        .enumerate()
        .max_by(|(_, (_, v1, q1)), (_, (_, v2, q2))| {
            v1.cmp(v2).then(q1.partial_cmp(q2).unwrap_or(std::cmp::Ordering::Equal))
        })
        .map(|(i, _)| i)
        .unwrap_or(0)
}

/// Modus 2 des tau-Stichentscheids (par.5e1): unter den Halving-Ueberlebenden
/// (`own.children` mit `visits > 0 && visits >= own.n_min`, dieselbe Menge wie
/// `RootOwnStats::own_q_gap`) das Kind mit dem hoechsten Q (`Q_own`, ohne
/// Seiten-Blend gleich dem Such-Q); Gleichstand: mehr Besuche, dann der
/// fruehere Eintrag. Rueckgabe = Index in `stats` (Suche ueber die Aktion).
/// `None` ohne Wurzelstatistik (Runde-5-Loeser, Mehrwelten-Wald), ohne
/// Ueberlebende oder wenn die Aktion nicht in `stats` steht.
fn survivor_best_q_index(
    stats: &[(Action, u32, f64)],
    own: Option<&crate::net_mcts::RootOwnStats>,
) -> Option<usize> {
    let own = own?;
    let best = own
        .children
        .iter()
        .filter(|(_, v, _, _)| *v > 0 && *v >= own.n_min)
        .reduce(|b, c| if c.2 > b.2 || (c.2 == b.2 && c.1 > b.1) { c } else { b })?;
    stats.iter().position(|(a, _, _)| *a == best.0)
}

/// Index der GESPIELTEN Aktion im tau-Zweig fuer die Modi 1 und 2 von
/// `SearchConfig::tau_tiebreak_q` (par.5e1). Modus 0 ruft diese Funktion NICHT
/// (Bestand bleibt `argmax_index`). Modus 2 faellt ohne Ueberlebende auf Modus 1
/// zurueck. Kein RNG, kein Netz.
fn tau_tiebreak_index(
    stats: &[(Action, u32, f64)],
    own: Option<&crate::net_mcts::RootOwnStats>,
    mode: u8,
) -> usize {
    if mode == crate::net_mcts::TAU_TIEBREAK_Q_SURVIVORS {
        if let Some(i) = survivor_best_q_index(stats, own) {
            return i;
        }
    }
    visits_then_q_index(stats)
}

/// Aktionsabhaengige Temperatur `T(n)` der Zugwahl: je weniger legale
/// Aktionen zur Wahl stehen, desto schaerfer wird gesampelt. Port von
/// `self_play.py:172`; `n` ist die Zahl der LEGALEN AKTIONEN
/// (`actions.len()`), nicht die Zahl der Wurzelkinder der Suche.
///
/// EINZIGE Quelle der Staffel fuer beide Pfade: den Heuristik-Pfad
/// (`HeuristicSelfPlayAgent::decide` -> `drafting_policy`s `play_temp`) und,
/// hinter dem Knopf `MOSAIC_ACTION_TEMP`, den Netz-Pfad
/// (`net_drafting_policy`, `evaluations/PREREG_v25_window.md` par.14, Arme
/// S2/S5). Vorher stand die Staffel als Literal-Kette im Heuristik-Agenten;
/// zentralisiert, damit "genau dieselbe Staffel" eine Eigenschaft des Codes
/// ist und nicht eine Zusage in einem Kommentar. Werte unveraendert.
fn action_temp_for(n: usize) -> f64 {
    if n > 50 {
        0.7
    } else if n > 15 {
        0.4
    } else {
        0.15
    }
}

/// Untere und obere Temperatur der GLATTEN Form sowie ihre Anker auf der
/// Aktionszahl (`MOSAIC_ACTION_TEMP=2`, `evaluations/PREREG_v25_window.md`
/// par.14d). Die Anker sind GEMESSEN, nicht gewaehlt: aus 8.025
/// DRAFTING-Entscheiden (`phase == "drafting"`, sieben b06-Chargen) ist der
/// Median 10 und die Dezilfolge 2/3/4/6/10/16/25/43/72. `2` ist das erste,
/// `72` das neunte Dezil.
///
/// **BERICHTIGUNG 2026-09-07:** hier standen zuerst Median 4 und die Dezile
/// 1/1/2/3/4/8/15/30/64. Diese Zahlen stammen aus einer Messung ueber ALLE
/// Records, also Drafting UND Tiling -- und der Knopf wirkt ausschliesslich im
/// Drafting (`net_drafting_policy`). Die Tiling-Entscheide mit ihren wenigen
/// Aktionen haben den Median halbiert. Nachgemessen: mit Tiling 4, ohne 10.
const ACTION_TEMP_SMOOTH_LO: f64 = 0.2;
const ACTION_TEMP_SMOOTH_HI: f64 = 0.8;
const ACTION_TEMP_SMOOTH_N_LO: f64 = 2.0;
const ACTION_TEMP_SMOOTH_N_HI: f64 = 72.0;

/// Glatte aktionsabhaengige Temperatur (`MOSAIC_ACTION_TEMP=2`): logarithmisch
/// von [`ACTION_TEMP_SMOOTH_LO`] bei [`ACTION_TEMP_SMOOTH_N_LO`] Aktionen bis
/// [`ACTION_TEMP_SMOOTH_HI`] bei [`ACTION_TEMP_SMOOTH_N_HI`], ausserhalb
/// gekappt. Nutzer-Vorgabe 2026-09-07 (par.14d).
///
/// LOGARITHMISCH und nicht linear, weil die gemessene Verteilung stark schief
/// ist: 70 % der Entscheide haben hoechstens 15 Aktionen. Linear laege fast
/// alles am unteren Ende und die Kurve waere praktisch eine Stufe.
///
/// Die Kopplung an die Aktionszahl hat einen inhaltlichen Grund, nicht nur
/// einen statistischen (Nutzer 2026-09-07): eine hohe Aktionszahl entsteht
/// nur, solange Kuppelplatten gelegt und rotiert werden koennen. Sie zeigt
/// also an, dass die Plattenwahl noch offen ist -- und genau dort ist die
/// Entscheidung folgenreich und Exploration wertvoll.
///
/// `n = 0` kann in der Zugwahl nicht vorkommen (ohne legale Aktion gibt es
/// keine Entscheidung); `max(1)` haelt die Funktion trotzdem total, statt sich
/// auf den Aufrufer zu verlassen. Reine Funktion, direkt unit-testbar.
fn action_temp_smooth(n: usize) -> f64 {
    let n = n.max(1) as f64;
    let span = ACTION_TEMP_SMOOTH_N_HI.ln() - ACTION_TEMP_SMOOTH_N_LO.ln();
    let t = (n.ln() - ACTION_TEMP_SMOOTH_N_LO.ln()) / span;
    (ACTION_TEMP_SMOOTH_LO + (ACTION_TEMP_SMOOTH_HI - ACTION_TEMP_SMOOTH_LO) * t)
        .clamp(ACTION_TEMP_SMOOTH_LO, ACTION_TEMP_SMOOTH_HI)
}

/// Zugwahl-Gewichte des NETZ-Pfads unter aktionsabhaengiger Temperatur
/// (`evaluations/PREREG_v25_window.md` par.14, Arme S2/S5): `visits^(1/T(n))`
/// statt der rohen Besuchszahlen, zusammen mit deren Summe -- [`weighted_index`]
/// verlangt als `total` die Summe GENAU der Gewichte, aus denen gezogen wird.
///
/// `mode` ist der Knopfwert `MOSAIC_ACTION_TEMP`: `1` = Staffel des
/// Heuristik-Pfads ([`action_temp_for`]), `2` = glatte Form
/// ([`action_temp_smooth`], par.14d).
///
/// `mode = 0` (Default des Knopfs `MOSAIC_ACTION_TEMP`) gibt sofort
/// `None` zurueck: der Aufrufer sampelt dann unveraendert aus den rohen
/// Besuchszahlen, ohne eine einzige zusaetzliche Fliesskomma-Operation und
/// ohne zusaetzliche Zufallszahl. Das ist die Bitidentitaet bei AUS.
///
/// `None` auch, wenn die transformierte Summe unbrauchbar wird (nicht endlich
/// oder nicht > 0) -- dann faellt die Zugwahl auf die rohen Besuche zurueck,
/// gleiche Schutzrichtung wie `drafting_policy`s Visits-Fallback in
/// `weights_for`. Ein Ueberlauf ist bei realistischen Besuchszahlen nicht zu
/// erwarten (`1/T <= 6,67` bei der Staffel, `<= 5,0` bei der glatten Form; es
/// braeuchte `visits > 1e46`): Vorsicht, kein
/// beobachteter Fall.
///
/// Reine Funktion -- der Knopfzustand kommt als Parameter, kein Env-Zugriff,
/// kein Netz, kein Suchbaum; deshalb direkt unit-testbar.
fn action_temp_weights(visits: &[f64], n_actions: usize, mode: u8) -> Option<(Vec<f64>, f64)> {
    let temp = match mode {
        1 => action_temp_for(n_actions),
        2 => action_temp_smooth(n_actions),
        _ => return None,
    };
    let inv = 1.0 / temp;
    let w: Vec<f64> = visits.iter().map(|v| v.powf(inv)).collect();
    let s: f64 = w.iter().sum();
    (s.is_finite() && s > 0.0).then_some((w, s))
}

// ── Stapel-Zieh-Aufloesung (Aktion A: weiterziehen oder aufhoeren?) ─────────
//
// Regelwerk (Nutzer-Fund): beim Ziehen zeigt die RUECKSEITE nur den TYP der
// Platte (Special vs. Wild, siehe DomeTile::is_special_type) -- die
// Vorderseite (Farbanordnung) sieht man erst, wenn man beschliesst
// aufzuhoeren. Das ist ein echter sequenzieller Stopp-Prozess: Platte
// ziehen (−1 Pkt), Typ pruefen, weiterziehen-oder-aufhoeren entscheiden,
// wiederholen. Erst beim Aufhoeren werden alle gezogenen Platten
// aufgedeckt und eine gewaehlt.
//
// Deshalb ist `Action::DrawStackPeek` jetzt eine ECHTE Engine-Aktion (siehe
// game.rs) statt eines vorab berechneten `num_drawn` -- diese Funktion
// fuehrt den kompletten Vorgang aus (mehrere echte apply_drafting-Aufrufe),
// per Ein-Schritt-Erwartungswert-Vergleich: "aufhoeren" nutzt die exakte
// Bewertung der bereits gezogenen (Front bekannt), "weiterziehen" nur den
// TYP-Durchschnitt ueber den echten Rest-Stapel (Menge bekannt via
// dome_pool_mask-Feature, Reihenfolge nicht -- kein Vorgriff auf konkrete
// Farben ungezogener Karten, sonst waere das kein fairer Spielzug mehr).
// Kein Rollout/Resampling noetig: die Restbestands-TYP-Verteilung ist exakt
// bekannt, nur die Reihenfolge nicht -- der Durchschnitt ueber den echten
// Rest-Pool IST bereits der korrekte Erwartungswert.
//
// Fuer die Heuristik-MCTS (Stufe 1) wird das bewusst NICHT nachgebaut (siehe
// mcts.rs::move_priority) -- nur der Netz-Pfad nutzt diese Funktion.

/// Beste erreichbare Bewertung einer (schon gezogenen) Platte über alle
/// freien Slots × Rotationen: Wertungsplatten-Fortschritt + eigene
/// Bonuspunkte (werden später beim Füllen des Spezialfelds real ausgezahlt)
/// + Wild-Spaces (akzeptieren jede Farbe → Flexibilität, unabhängig davon
/// welche Farbe der Spieler noch braucht). OHNE Punktkosten -- die werden
/// separat als Gesamtzahl gezogener Karten geführt, nicht pro Kandidat.
/// Gibt (Score, slot_row, slot_col, rotation) zurück.
fn best_eval_for_tile(state: &GameState, tile: &crate::dome::DomeTile) -> (f64, usize, usize, u32) {
    let pi = state.current_player;
    let mut best = (f64::NEG_INFINITY, 0usize, 0usize, 0u32);
    for (sr, sc) in state.players[pi].dome_grid.empty_slots() {
        for &rotation in &[0u32, 90, 180, 270] {
            let mut g = Game { state: state.clone() };
            g.state.pending_stack_draw = vec![tile.clone()];
            // Nur diese eine Platte ist "gezogen" -- kein Rest, return_order
            // bleibt leer (triviale einzige gueltige Reihenfolge).
            let mv = DrawFromStackMove {
                chosen_id: tile.tile_id,
                slot_row: sr,
                slot_col: sc,
                rotation,
                return_order: Vec::new(),
            };
            if execute_draw_from_stack(&mut g.state, &mv).is_ok() {
                let progress = scoring_progress(&g.state.players[pi], &g.state.scoring_tile_ids);
                let placed = g.state.players[pi].dome_grid.dome_slots[sr][sc].as_ref();
                let bonus = placed.map_or(0, |t| t.bonus_points) as f64;
                let wild_count = placed.map_or(0, |t| {
                    t.spaces.iter().filter(|s| s.space_type == SpaceType::Wild).count()
                }) as f64;
                let score = progress + bonus + wild_count;
                if score > best.0 {
                    best = (score, sr, sc, rotation);
                }
            }
        }
    }
    best
}

/// Durchschnittlicher TYP-Basiswert (Bonus + Wild-Anzahl) über den echten
/// Rest-Stapel -- das ist alles, was die Rückseite vor dem nächsten Zug
/// verrät (keine Farbanordnung).
fn avg_remaining_type_value(state: &GameState) -> f64 {
    if state.dome_tile_pool.is_empty() {
        return f64::NEG_INFINITY;
    }
    let sum: f64 = state
        .dome_tile_pool
        .iter()
        .map(|t| {
            t.bonus_points as f64
                + t.spaces.iter().filter(|s| s.space_type == SpaceType::Wild).count() as f64
        })
        .sum();
    sum / state.dome_tile_pool.len() as f64
}

// ── Rueckgabe-Reihenfolge der Kuppelplatten ──────────────────────────────────
//
// `PREREG_dome_return_order.md` par.1/par.4. Wer beim verdeckten Ziehen
// mehrere Kuppelplatten zieht, behaelt eine und legt die uebrigen in
// BELIEBIGER Reihenfolge unter den Stapel zurueck -- ein legaler Freiheitsgrad,
// den der Bestand nicht nutzt (kanonisch die Ziehreihenfolge).
//
// WELCHE POSITION VON `return_order` LIEGT OBEN? Die ERSTE. Belegt am Code,
// nicht hergeleitet:
//   * gezogen wird vom KOPF des Vec: `state.dome_tile_pool.remove(0)`
//     (game.rs:187, `execute_draw_stack_peek`) -- Index 0 ist also "oben";
//   * zurueckgelegt wird ans ENDE: `state.dome_tile_pool.push(t)` in der
//     Schleife `for id in &m.return_order` (game.rs:290-295,
//     `execute_draw_from_stack`) -- der Block landet ganz UNTEN, und INNERHALB
//     des Blocks bekommt `return_order[0]` den kleinsten Index;
//   * derselbe Block wird von `state.rs::note_dome_pool_return` als EIN
//     `KnownPoolBlock` am Vec-Ende vermerkt, und
//     `state.rs::determinize_dome_pool` laesst ihn fuer seinen Rueckleger
//     UNVERAENDERT -- die gewaehlte Reihenfolge ueberlebt also in dessen
//     eigener Suche (Variante A).
// Folge: `return_order[0]` kommt von den zurueckgelegten Platten als ERSTE
// wieder ans Tageslicht. "Beste Platte nach oben" heisst darum: beste Platte
// an Position 0, NICHT zuletzt zurueckgelegt.

/// Hoechstzahl an Restplatten, ueber die Modus 1 wirklich permutiert -- 3,
/// also hoechstens `3! = 6` Kandidaten (die Kostenzusage aus par.4). Eine
/// Ziehserie kann laenger werden (`MAX_STACK_PEEKS = 20`), und `n!` waere
/// dort keine Wahl mehr, sondern ein Haenger. Permutiert wird der KOPF der
/// Ziehreihenfolge, weil genau er zuerst wieder oben liegt; der Schwanz
/// bleibt in Ziehreihenfolge.
pub(crate) const RETURN_ORDER_MAX_PERMUTED: usize = 3;

/// Alle Permutationen von `items`, lexikographisch nach INDEX -- die erste
/// ist damit immer die Eingabereihenfolge (= Ziehreihenfolge), worauf sich
/// die Gleichstandsregel von [`best_scored_index`] stuetzt. Leere oder
/// einelementige Eingabe ergibt genau EINE Reihenfolge.
fn order_permutations(items: &[usize]) -> Vec<Vec<usize>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut out = Vec::new();
    for i in 0..items.len() {
        let mut rest: Vec<usize> = Vec::with_capacity(items.len() - 1);
        rest.extend_from_slice(&items[..i]);
        rest.extend_from_slice(&items[i + 1..]);
        for mut tail in order_permutations(&rest) {
            let mut one = Vec::with_capacity(items.len());
            one.push(items[i]);
            one.append(&mut tail);
            out.push(one);
        }
    }
    out
}

/// Kandidaten-Reihenfolgen fuer Modus 1: die Permutationen des Kopfes
/// (hoechstens [`RETURN_ORDER_MAX_PERMUTED`] Platten), jeweils mit
/// unveraendertem Schwanz. Erster Kandidat = Ziehreihenfolge.
fn return_order_candidates(drawn_rest: &[usize]) -> Vec<Vec<usize>> {
    let head_len = drawn_rest.len().min(RETURN_ORDER_MAX_PERMUTED);
    let (head, tail) = drawn_rest.split_at(head_len);
    order_permutations(head)
        .into_iter()
        .map(|mut p| {
            p.extend_from_slice(tail);
            p
        })
        .collect()
}

/// Gewinner aus Kandidatenwerten: groesster Wert, bei GLEICHSTAND der erste.
/// Weil Kandidat 0 die Ziehreihenfolge ist, faellt ein Gleichstand damit auf
/// den Bestand zurueck (par.4). Leere Eingabe -> 0 (der Aufrufer hat dann
/// ohnehin nur die Ziehreihenfolge). Ein `NaN` ueberholt nie einen echten
/// Wert (`>` ist gegen `NaN` immer falsch); steht es an Position 0, bleibt es
/// stehen -- und das ist wieder die Ziehreihenfolge, also derselbe sichere
/// Rueckfall wie beim Gleichstand.
fn best_scored_index(values: &[f64]) -> usize {
    let mut best = 0usize;
    for (i, v) in values.iter().enumerate().skip(1) {
        if *v > values[best] {
            best = i;
        }
    }
    best
}

/// Handregel-Wert EINER zurueckzulegenden Platte fuer ihren Rueckleger
/// (Modus 2, par.4: "Farbtreffer fuer offene Musterreihen, Spezialfelder").
/// Bewusst einfach und NICHT gefittet -- je Feld der Platte:
///
/// * `Special` zaehlt 2 (das Spezialfeld zahlt beim Freischalten Bonuspunkte
///   aus, `dome.rs::try_unlock_special`),
/// * `Wild` zaehlt 1 (nimmt jede Farbe an, also Flexibilitaet -- dieselbe
///   Gewichtung wie in [`best_eval_for_tile`], wo Wild-Felder einzeln zaehlen),
/// * `Normal` zaehlt 1, wenn der Rueckleger eine Musterreihe hat, die auf
///   genau diese Farbe gebunden ist (`line.color == Some(c)`) -- gleich, ob
///   sie noch fuellt oder schon voll ist: in beiden Faellen sucht diese Farbe
///   eine Zielzelle.
///
/// Kein Netz, kein RNG, kein Klon des Zustands -- damit auch fuer die
/// Heuristik-Seiten brauchbar (par.4; der Anker bleibt trotzdem bei Modus 0).
fn return_order_tile_score(state: &GameState, pi: usize, tile: &crate::dome::DomeTile) -> i64 {
    let lines = &state.players[pi].pattern_lines;
    let mut score = 0i64;
    for space in &tile.spaces {
        match space.space_type {
            SpaceType::Special => score += 2,
            SpaceType::Wild => score += 1,
            SpaceType::Normal => {
                if let Some(c) = space.required_color {
                    if lines.iter().any(|l| l.color == Some(c)) {
                        score += 1;
                    }
                }
            }
        }
    }
    score
}

/// Die Rueckgabe-Reihenfolge fuer den laufenden Stapelzug
/// (`PREREG_dome_return_order.md` par.4).
///
/// `state` ist der Zustand VOR dem Zug (`pending_stack_draw` gefuellt),
/// `chosen_id` die behaltene Platte. Zurueck kommt immer eine gueltige
/// Permutation der uebrigen gezogenen Platten (`game.rs:244-256` prueft das
/// als Multiset).
///
/// * Modus 0: Ziehreihenfolge. Bitidentisch zum Bestand -- kein Klon, kein
///   Netzaufruf, keine Zufallszahl.
/// * Modus 1: je Kandidat (hoechstens sechs, siehe
///   [`return_order_candidates`]) der Folgezustand auf einem KLON ueber
///   dieselben zwei `apply_drafting`-Stufen wie der echte Zug, damit
///   `execute_draw_from_stack` den Block per `note_dome_pool_return` in
///   GENAU dieser Reihenfolge eintraegt; bewertet mit
///   [`crate::net_mcts::net_leaf_eval`], Eintrag des RUECKLEGERS. Ohne Netz
///   (`net == None`) faellt der Modus auf die Ziehreihenfolge zurueck.
/// * Modus 2: absteigend nach [`return_order_tile_score`], STABIL -- bei
///   gleichem Wert bleibt die Ziehreihenfolge stehen. Beste Platte an
///   Position 0 (siehe Modul-Kommentar oben: Position 0 kommt zuerst wieder).
///
/// **Perspektive in Modus 1** (am Code geprueft, nicht geraten):
/// `net_leaf_eval` liefert `[Gewinnwahrscheinlichkeit Brett 0, Brett 1]`
/// (net_mcts.rs: `raw = if state.current_player == 0 { [mover_val, other_val] }
/// else { [other_val, mover_val] }`), unabhaengig davon, wer im Folgezustand
/// am Zug ist -- genau das Muster von [`deviation_best_action`]. Deshalb
/// `[returner]` und nicht `net_tiling_tiebreak_value`: dessen
/// `debug_assert_eq!(final_state.current_player, pi)` waere hier VERLETZT, weil
/// der Stapelzug den Spieler wechselt (`switch_player` im letzten
/// `DrawStack`-Aufruf) -- nach der Rueckgabe ist der GEGNER am Zug.
///
/// **Reichweite seit 2026-09-18** (`PREREG_dome_return_order.md` par.12.9):
/// der Entscheider sitzt allein im Aufloeser. Eine Seite mit aktivem
/// Knoten-Tor erreicht ihn nicht mehr -- dort waehlt der Rueckgabeknoten, und
/// `return_order_mode` ist fuer sie ohne Wirkung. Unter
/// `MOSAIC_STACK_DRAW_RESEARCH=1` gilt das schon fuer jede Seite.
pub(crate) fn choose_return_order(
    state: &GameState,
    chosen_id: usize,
    slot_row: usize,
    slot_col: usize,
    rotation: u32,
    mode: u8,
    net: Option<&Net>,
) -> Vec<usize> {
    let drawn_rest: Vec<usize> = state
        .pending_stack_draw
        .iter()
        .filter(|t| t.tile_id != chosen_id)
        .map(|t| t.tile_id)
        .collect();
    // Nichts zu waehlen: keine oder genau eine Restplatte.
    if mode == 0 || drawn_rest.len() < 2 {
        return drawn_rest;
    }
    let returner = state.current_player;
    match mode {
        1 => {
            let Some(net) = net else { return drawn_rest };
            let candidates = return_order_candidates(&drawn_rest);
            let mut values: Vec<f64> = Vec::with_capacity(candidates.len());
            for cand in &candidates {
                let mut probe = Game { state: state.clone() };
                // K2 (Tor an, vor dem Aufhoeren): die Probe hoert erst auf,
                // sonst lehnt `apply_drafting` die Wahl ab. Bei Tor aus No-Op.
                if crate::game::can_stop_draw_stack(&probe.state) {
                    let _ = probe.apply_drafting(&Action::StopDrawStack);
                }
                let mv = DrawFromStackMove {
                    chosen_id,
                    slot_row,
                    slot_col,
                    // Platzhalter wie im echten Zug: Stufe 1 traegt die
                    // Rotation nicht, Stufe 2 setzt sie.
                    rotation: 0,
                    return_order: cand.clone(),
                };
                let ok = probe.apply_drafting(&Action::ChooseDrawStackSlot(mv)).is_ok()
                    && probe.apply_drafting(&Action::ChooseDomeRotation(rotation)).is_ok();
                // Ein `Err` waere ein Engine-Bug (die Reihenfolge ist per
                // Konstruktion eine gueltige Permutation) und schliesst den
                // Kandidaten aus, statt die Partie zu reissen -- dieselbe
                // Disziplin wie in `deviation_best_action`.
                values.push(if ok {
                    crate::net_mcts::net_leaf_eval(net, &probe.state)[returner]
                } else {
                    f64::NEG_INFINITY
                });
            }
            candidates[best_scored_index(&values)].clone()
        }
        _ => {
            // Modus 2. `sort_by_key` ist STABIL (Rust-Vertrag), der
            // Schluessel ist negiert -- absteigend nach Wert, bei Gleichstand
            // bleibt die Ziehreihenfolge stehen.
            let mut ranked = drawn_rest;
            let score_of = |id: usize| -> i64 {
                state
                    .pending_stack_draw
                    .iter()
                    .find(|t| t.tile_id == id)
                    .map_or(0, |t| return_order_tile_score(state, returner, t))
            };
            ranked.sort_by_key(|&id| -score_of(id));
            ranked
        }
    }
}

// ── Erzeugungs-Streuung der Rueckgabe-Reihenfolge ────────────────────────────
//
// `PREREG_dome_return_order.md` par.11 ("DER WEG AUS DEM HENNE-EI",
// Nutzer-Vorschlag 2026-09-14). Der ENTSCHEIDER-Knopf `return_order_mode`
// (par.4) war bei der v29-Erzeugung aus; im Korpus steht darum konstant die
// Ziehreihenfolge, und ein A/B an so einem Netz kann die Wirkung der
// Reihenfolge gar nicht zeigen (par.10). Dieser Knopf dreht die Richtung um:
// er verbessert den Entscheider NICHT, sondern legt dem Netz ueberhaupt erst
// Beispiele hin, aus denen die Wirkung lernbar ist -- dieselbe Bauform wie
// die Startkuppel-Streuung (`MOSAIC_START_SLOT_RANDOM_P`,
// `sample_random_start_slot` weiter unten).
//
// DREI Unterschiede zur Startkuppel, alle drei aus par.11:
//   1. KEIN Permutations-Deckel. `RETURN_ORDER_MAX_PERMUTED = 3` existiert
//      nur, weil das AUFZAEHLEN der Kandidaten `n!` kostet (Kommentar oben).
//      Eine EINZELNE Zufallspermutation zaehlt nichts auf -- gemischt wird
//      der ganze Rest, auch bei langen Ziehserien (`MAX_STACK_PEEKS = 20`).
//   2. `policy_target_valid` bleibt UNBERUEHRT. Bei der Startkuppel war die
//      gewaehlte AKTION zufaellig, deshalb dort `policy_target_valid = false`.
//      Hier ist nur ein Nebenaspekt DERSELBEN Aktion zufaellig: der Zug
//      `ChooseDrawStackSlot` bleibt derselbe, und die Reihenfolge hat gar
//      keine Policy-Dimension (par.2, `features.rs:1444-1470` kodiert sie
//      nicht). Policy-Ziel und Value-Labels bleiben gueltig -- genau sie sind
//      der Zweck der Streuung.
//   3. Der Zufall kommt NICHT aus dem Partie-RNG, sondern aus einem je
//      Halbzug abgeleiteten Strom (`derive_search_seed`, siehe
//      [`RETURN_ORDER_SEED_DISTINGUISHER`]) -- Begruendung dort.

/// Stromindex der Rueckgabe-Streuung (`PREREG_search_rng_split.md`-Muster).
/// EIGENER Wert, weder [`DEVIATE_SEED_DISTINGUISHER`] noch
/// [`EXCURSION_SEED_DISTINGUISHER`]: alle drei ziehen mit demselben Zaehler
/// (`move_number`), ein geteilter Distinguisher wuerde ihre Zuege koppeln.
///
/// WARUM DIESER WEG UND NICHT DER PARTIE-RNG (der Bau-Entscheid, par.11 laesst
/// beides zu): `unified_game_loop`s eigene Doku legt fest, dass der Partie-RNG
/// NUR fuer echte Spielzustands-Ereignisse zustaendig ist (`Game::start`,
/// `EndTiling`-Refill, Label-Sampling) und jede Entscheidungs-Zufallszahl aus
/// dem je Entscheid abgeleiteten Strom kommt. Das hat hier drei konkrete
/// Folgen:
///   * die Partie bleibt seed-reproduzierbar (Seed + Halbzug bestimmen die
///     Permutation vollstaendig, auch ueber `rayon`-Parallelitaet hinweg);
///   * der Partie-Strom verschiebt sich AUCH BEI `p > 0` nicht -- Aufbau,
///     Nachfuellen und Labels laufen Zug fuer Zug wie im Bestandsarm, der
///     einzige Unterschied zwischen den Armen ist die Reihenfolge selbst;
///   * keine oeffentliche Signatur muss einen RNG tragen. Herunter wandert ein
///     `u64`, herauf eine `Cell<bool>` -- und die Nebenausgabe braucht der
///     Record ohnehin, gleich woher der Zufall kaeme.
/// Verschiedene Partien liefern verschiedene Permutationen (verschiedener
/// `game_seed`), verschiedene Halbzuege derselben Partie ebenfalls
/// (verschiedener `move_number`) -- das ist die Streuung, um die es geht.
const RETURN_ORDER_SEED_DISTINGUISHER: u64 = 0x2E70_2DE2_5EED_C0DE;

/// Eigener Strom fuer die Streuung im KNOTEN-Weg (2026-09-19). MUSS von
/// [`RETURN_ORDER_SEED_DISTINGUISHER`] verschieden sein: beide koennen im selben
/// Halbzug nicht feuern, aber ein gemeinsamer Wert haette dieselbe Muenze fuer
/// zwei verschiedene Entscheide -- die Auflage aus `net_mcts.rs` zu den
/// Distinguishern ist "ein EIGENER Wert je Verbraucher".
const RETURN_ORDER_NODE_SEED_DISTINGUISHER: u64 = 0x2E70_4E0D_5EED_C0DE;

/// Alles, was die Rueckgabe-Streuung EINES Halbzugs braucht (par.11).
///
/// `None` an der Aufrufstelle heisst "Bestand" -- so bei JEDEM Aufrufer
/// ausser dem aufzeichnenden Zweig von [`unified_game_loop`]. Der Knopf ist
/// ein reiner ERZEUGUNGS-Knopf: Arena, Gating, Referee und `py.rs` bauen ihn
/// nie, lesen ihn nicht und bleiben damit Bestand (gleiche Abgrenzung wie bei
/// `MOSAIC_START_SLOT_RANDOM_P`, das nur in `start_placement_step` wirkt).
#[derive(Clone, Copy)]
pub(crate) struct ReturnOrderRandom<'a> {
    /// Wahrscheinlichkeit JE RUECKGABE mit mindestens
    /// [`RETURN_ORDER_MIN_REST`] Restplatten.
    ///
    /// **OFFEN, par.11b Punkt 2/3 ist NICHT gebaut:** registriert ist "Muenze
    /// EINMAL JE PARTIE, Gelegenheit per gleichgewichtetem Reservoir".
    /// Gebaut ist weiterhin die Muenze JE RUECKGABE -- die Begruendung steht
    /// bei [`return_order_round_allowed`] darunter (Reservoir-Sperre).
    p: f64,
    /// Seed dieses Halbzugs: `derive_search_seed(game_seed ^ DISTINGUISHER,
    /// move_number)` mit [`RETURN_ORDER_SEED_DISTINGUISHER`].
    seed: u64,
    /// Runde dieses Halbzugs (`game.state.round_number`, 1-basiert). Gestreut
    /// wird nur im Fenster aus par.11b, siehe [`return_order_round_allowed`].
    round_number: u32,
    /// Nebenausgabe an den Record-Bau (`Cell`-Muster wie `preference_hits` und
    /// `excursion_deviated`): `true`, sobald die Muenze GEFALLEN ist -- nicht
    /// erst, wenn die gezogene Permutation von der Ziehreihenfolge abweicht.
    /// Markiert wird die BEHANDLUNG, nicht ihr Ergebnis; eine Ziehung darf die
    /// Ziehreihenfolge treffen, genau wie die Startslot-Ziehung den
    /// Bestandsslot treffen darf.
    randomized: &'a std::cell::Cell<bool>,
}

/// Gueltigkeitspruefung von `MOSAIC_RETURN_ORDER_RANDOM_P` -- `None` =
/// ungueltig. Eigene reine Funktion wie [`sanitize_start_slot_random_p`],
/// damit die Pruefung isoliert testbar bleibt (der Getter darunter cached
/// prozessweit).
fn sanitize_return_order_random_p(raw: f64) -> Option<f64> {
    (0.0..=1.0).contains(&raw).then_some(raw)
}

/// Erzeugungsknopf `MOSAIC_RETURN_ORDER_RANDOM_P`
/// (`PREREG_dome_return_order.md` par.11/par.11b): Wahrscheinlichkeit je
/// Rueckgabe mit mindestens [`RETURN_ORDER_MIN_REST`] Restplatten IN DEN
/// RUNDEN 1 BIS 4 ([`return_order_round_allowed`]), dass die Reihenfolge der
/// zurueckgelegten Kuppelplatten gleichverteilt gemischt wird.
///
/// **Die Muenze faellt je RUECKGABE, nicht je Partie** -- par.11b Punkt 2/3
/// ist NICHT gebaut, Begruendung bei [`return_order_round_allowed`].
///
/// Default `0.0` = AUS = bitidentisches Bestandsverhalten, und zwar im starken
/// Sinn: bei `0.0` wird der Traeger [`ReturnOrderRandom`] gar nicht erst
/// gebaut, es wird KEINE Zufallszahl gezogen und KEIN Record-Feld geschrieben.
/// Ausserhalb `[0,1]` -> Default mit EINMALIGER Warnung (OnceLock), kein
/// Panik-Abbruch -- gleiche Disziplin wie [`start_slot_random_p`].
pub(crate) fn return_order_random_p() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let raw = crate::net_mcts::read_f64_env("MOSAIC_RETURN_ORDER_RANDOM_P", 0.0);
        sanitize_return_order_random_p(raw).unwrap_or_else(|| {
            eprintln!(
                "⚠️  MOSAIC_RETURN_ORDER_RANDOM_P={raw} liegt nicht in [0,1] -- Streuung der \
                 Rueckgabe-Reihenfolge bleibt AUS (0.0)."
            );
            0.0
        })
    })
}

/// Mindestzahl der Restplatten, ab der gestreut wird (par.11b Punkt 1,
/// Nutzer 2026-09-14: *"bei 2 macht die reihenfolge wenig sinn. ab 3 kann ich
/// die reihenfolge beeinflussen"*). Bei genau zwei Restplatten gibt es zwar
/// zwei Permutationen, aber keine Reihenfolge, die der Spieler gestalten
/// koennte -- die Streuung waere dort reines Rauschen.
///
/// Die Diagnostikzeile von par.5 zaehlt weiterhin ab ZWEI Restplatten
/// (andere Grundmenge, siehe `resolve_and_apply_stack_draw_with`).
const RETURN_ORDER_MIN_REST: usize = 3;

/// Rundenfenster der Streuung (par.11b): gestreut wird NUR in den Runden 1
/// bis 4, Runde [`crate::state::NUM_ROUNDS`] ist ausgeschlossen.
///
/// Der Grund ist MECHANIK, keine Abwaegung (Nutzer 2026-09-14: *"in runde 5
/// macht es keinen sinn, da gibt es keine mehr"*): die Rueckgabereihenfolge
/// steuert, WANN eine Platte wiederkommt; nach der letzten Runde folgt die
/// Endwertung, eine zurueckgelegte Platte kommt nie wieder an die Reihe. Eine
/// Streuung dort waere Schaden ohne Lerngewinn.
///
/// **KEINE Gewichtung der Runden 1 bis 4** (Nutzer-Entscheid par.11b): sie
/// sind gleichberechtigt, das Netz soll die Kosten selbst abschaetzen lernen.
///
/// **UND HIER STEHT DIE SPERRE zu par.11b Punkt 2/3** ("einmal je Partie,
/// Gelegenheit per gleichgewichtetem Reservoir"): das ist im Rueckgabe-Pfad
/// mit einem Reservoir NICHT erreichbar. Das Reservoir des Ausflugs
/// funktioniert, weil sein Kandidat ein ZUSTANDS-KLON ist
/// (`cell.set(Some(game.state.clone()))`) und erst NACH der Partie verbraucht
/// wird -- ein spaeterer Kandidat darf den frueheren kostenlos verdraengen,
/// weil noch nichts geschehen ist. Die Rueckgabe-Streuung wirkt dagegen
/// SOFORT auf den Kuppelstapel, und die Partie laeuft aus dem gestreuten
/// Zustand weiter: ein spaeterer Reservoir-Gewinner kann den frueheren nicht
/// mehr verdraengen. Eine gleichverteilte Wahl EINER Gelegenheit setzt die
/// Gesamtzahl der Gelegenheiten voraus, die erst am Partieende feststeht.
/// Deshalb bleibt die Muenze vorerst JE RUECKGABE -- Nutzer-Entscheid
/// ausstehend, statt hier still eine andere Semantik zu bauen.
fn return_order_round_allowed(round_number: u32) -> bool {
    (1..crate::state::NUM_ROUNDS).contains(&round_number)
}

/// Kern der Streuung als REINE Funktion: `p` und der RNG kommen von aussen,
/// damit der Test beide Enden ohne `std::env::set_var` fahren kann (Muster
/// [`sample_random_start_slot`]).
///
/// Vertrag (die Bitidentitaets-Bedingung des Knopfs): bei `p <= 0.0` oder
/// weniger als [`RETURN_ORDER_MIN_REST`] Restplatten wird VOR jeder Ziehung
/// ausgestiegen -- kein `rng`-Griff, `None` heisst "Bestand steht". Erst bei
/// `p > 0` faellt die
/// Muenze (ein `f64`-Zug); faellt sie, wird der GANZE Rest gemischt
/// (`SliceRandom::shuffle`, kein Deckel). Die Ausgabe ist per Konstruktion
/// eine Permutation der Eingabe und damit eine gueltige `return_order`
/// (`game.rs:244-256` prueft sie als Multiset).
fn sample_random_return_order<R: Rng + ?Sized>(
    p: f64,
    order: &[usize],
    rng: &mut R,
) -> Option<Vec<usize>> {
    if !(p > 0.0) || order.len() < RETURN_ORDER_MIN_REST {
        return None;
    }
    if rng.random::<f64>() >= p {
        return None;
    }
    let mut shuffled = order.to_vec();
    shuffled.shuffle(rng);
    Some(shuffled)
}

/// Die Streuung als EIN Handgriff ueber dem Ergebnis von
/// [`choose_return_order`]: `order` kommt herein, die (eventuell) gestreute
/// Fassung geht hinaus, und die Nebenausgabe `randomized` wird NUR gesetzt,
/// wenn die Muenze gefallen ist.
///
/// Dass die Streuung NACH dem Entscheider sitzt und nicht in ihm, ist Absicht:
/// sie ist von `return_order_mode` unabhaengig und ueberschreibt jeden Modus
/// gleich. Bei `random = None` (jeder Aufrufer ausser der Erzeugung) und bei
/// `p = 0` passiert nichts -- derselbe Vec geht unveraendert hinaus.
///
/// OFFEN GELASSEN, weil par.11 dazu nichts sagt: ob die Streuung mit Modus 1/2
/// KOMBINIERT sinnvoll ist. Gebaut ist die allgemeine Form (sie ueberschreibt
/// jeden Modus); die Erzeugung faehrt Modus 0, dort stellt sich die Frage
/// nicht.
fn apply_return_order_random(
    order: Vec<usize>,
    random: Option<ReturnOrderRandom<'_>>,
) -> Vec<usize> {
    let Some(r) = random else { return order };
    // Rundenfenster VOR dem RNG-Aufbau (par.11b): in Runde NUM_ROUNDS wird
    // weder gestreut noch gezogen noch markiert -- der Halbzug bleibt dort
    // bitidentisch zum Bestand, auch bei `p > 0`.
    if !return_order_round_allowed(r.round_number) {
        return order;
    }
    let mut rng = StdRng::seed_from_u64(r.seed);
    match sample_random_return_order(r.p, &order, &mut rng) {
        Some(shuffled) => {
            r.randomized.set(true);
            shuffled
        }
        None => order,
    }
}

/// Additive Record-Markierung der Streuung (par.11): `None` = kein Feld, der
/// Record ist dann byte-gleich zum Bestand. Eigener Schluessel neben
/// `start_slot_randomized`/`start_tile_randomized`, damit eine Sonde die
/// Streuquellen nicht verwechselt.
///
/// **`policy_target_valid` wird hier NICHT angefasst** -- der Unterschied zur
/// Startkuppel, siehe Modul-Kommentar oben Punkt 2.
fn return_order_randomized_field(randomized: bool) -> Option<Value> {
    randomized.then(|| json!(true))
}

/// Führt einen kompletten Stapel-Zug (Aktion A) aus: mind. 1 Pflichtzug,
/// danach per Ein-Schritt-Erwartungswert-Vergleich weiterziehen oder
/// aufhören, abschließend die beste gezogene Platte in den besten Slot legen.
/// Mehrere echte `apply_drafting`-Aufrufe -- der Zug ist erst danach beendet
/// (switch_player passiert im letzten `DrawStack`-Aufruf).
///
/// Bestandsaufrufer: Rueckgabe in Ziehreihenfolge, kein Netz
/// (`return_order_mode = 0`) -- bitidentisch. Wer den Knopf aus
/// `PREREG_dome_return_order.md` par.4 verdrahten will, nimmt
/// [`resolve_and_apply_stack_draw_with`].
// Ohne Aufrufer, seit der Knopf `MOSAIC_RETURN_ORDER_MODE` alle Pfade auf
// `resolve_and_apply_stack_draw_with` gelegt hat. Sie bleibt als benannter
// Einstieg stehen, weil die Registratur und drei Modulkommentare sie
// namentlich fuehren (`knob_registry.rs` Z.156, `referee.rs` Z.430,
// `py.rs` Z.1039, `net_mcts.rs` Z.658) -- ein Loeschen liesse diese
// Verweise ins Leere zeigen und ist ein eigener Entscheid, keine
// Aufraeumarbeit im Vorbeigehen.
#[allow(dead_code)]
fn resolve_and_apply_stack_draw(game: &mut Game) -> Result<Action, String> {
    resolve_and_apply_stack_draw_with(game, None, 0, None)
}

/// Wie [`resolve_and_apply_stack_draw`], zusaetzlich mit dem Netz DIESER
/// SEITE und ihrem `return_order_mode` (`PREREG_dome_return_order.md` par.4).
/// `net` wird ausschliesslich in Modus 1 gelesen; bei Modus 0 ist der Ablauf
/// byte-identisch zum Bestand (kein Klon, kein Vorwaertspass, keine
/// Zufallszahl).
///
/// `random` ist die ERZEUGUNGS-Streuung aus par.11 (siehe
/// [`ReturnOrderRandom`]): `None` bei jedem Aufrufer ausser dem
/// aufzeichnenden Zweig von [`unified_game_loop`], und auch dort nur, wenn
/// `MOSAIC_RETURN_ORDER_RANDOM_P > 0` ist.
fn resolve_and_apply_stack_draw_with(
    game: &mut Game,
    net: Option<&Net>,
    return_order_mode: u8,
    random: Option<ReturnOrderRandom<'_>>,
) -> Result<Action, String> {
    game.apply_drafting(&Action::DrawStackPeek)?;
    // Terminierung: `can_draw_stack_peek` wird false, sobald
    // `state.dome_tile_pool` leer ist (`validate_draw_stack_peek`,
    // game.rs) -- jeder Redraw entnimmt per `dome_tile_pool.remove(0)`
    // GENAU eine Platte (execute_draw_stack_peek), der Pool schrumpft also
    // strikt monoton und ist von Haus aus endlich (<= 18 Platten). Die
    // Schleife terminiert daher beweisbar von selbst, auch seit R6 die
    // punktbasierte Budget-Schranke entfernt hat (Regelbuch-Audit
    // 2026-07-21: Weiterziehen darf jetzt beliebig oft wiederholt werden).
    // Deckel unten ist reine Gürtel+Hosenträger-Absicherung (Nacht-Hänger
    // 2026-07-22 hat gezeigt, dass "beweisbar endlich" allein keine
    // ausreichende Grundlage mehr ist, siehe fill_large_factory-Fix in
    // state.rs) -- sollte in der Praxis nie greifen.
    const MAX_STACK_PEEKS: u32 = 20;
    let mut peeks: u32 = 0;
    loop {
        let cost_so_far = game.state.pending_stack_draw.len() as f64;
        let stop_value = game
            .state
            .pending_stack_draw
            .iter()
            .map(|t| best_eval_for_tile(&game.state, t).0)
            .fold(f64::NEG_INFINITY, f64::max)
            - cost_so_far;
        if !crate::game::can_draw_stack_peek(&game.state) || peeks >= MAX_STACK_PEEKS {
            break;
        }
        if stack_draw_reservation() {
            // REPARIERTE FASSUNG (STATUS.md "Reparatur der Blindzieh-Stopp-Regel",
            // PREREG_stack_draw_reservation_rule.md par.5b). Der Bestand
            // vergleicht `avg_remaining_type_value` (Typmittelwert in [1,3])
            // gegen `best_eval_for_tile` (absolutes Brettniveau, mit
            // Kriterium 6 stark negativ) -- zwei Einheiten in einem Vergleich.
            // Hier stattdessen beide Seiten mit DERSELBEN Funktion und die
            // erwartete VERBESSERUNG statt des Niveaus:
            //     weiterziehen, solange E[max(V_next − V_hand, 0)] > 1 Punkt
            // Erwartungswert nur ueber die Pool-Platten des Typs, den die
            // sichtbare Rueckseite ansagt (`dome_tile_pool.first()`,
            // serialize.rs:270 -- das Signal ist gratis und wurde bisher
            // nicht genutzt).
            let v_hand = stop_value + cost_so_far; // versunkene Kosten heraus
            let Some(top) = game.state.dome_tile_pool.first() else { break };
            let typ = top.is_special_type();
            let mut summe = 0.0f64;
            let mut n = 0usize;
            for t in game.state.dome_tile_pool.iter().filter(|t| t.is_special_type() == typ) {
                summe += (best_eval_for_tile(&game.state, t).0 - v_hand).max(0.0);
                n += 1;
            }
            if n == 0 || summe / n as f64 <= 1.0 {
                break;
            }
        } else {
            let continue_estimate = avg_remaining_type_value(&game.state) - (cost_so_far + 1.0);
            if continue_estimate <= stop_value {
                break;
            }
        }
        game.apply_drafting(&Action::DrawStackPeek)?;
        peeks += 1;
    }

    let (chosen_id, sr, sc, rotation) = game
        .state
        .pending_stack_draw
        .iter()
        .map(|t| {
            let (score, sr, sc, rot) = best_eval_for_tile(&game.state, t);
            (score, t.tile_id, sr, sc, rot)
        })
        .max_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(_, id, sr, sc, rot)| (id, sr, sc, rot))
        .expect("pending_stack_draw darf hier nicht leer sein (mind. 1 Pflichtzug oben)");
    // Reihenfolge der Restplatten: bei `return_order_mode == 0` kanonisch die
    // Ziehreihenfolge wie beim Suchbaum-Pfad
    // (game.rs::generate_draw_stack_moves) -- keine gelernte Policy-Dimension
    // (wie moon_order/num_drawn). Modus 1/2 waehlen sie stattdessen am ENDE
    // der Ziehserie (PREREG_dome_return_order.md par.4); der Suchbaum bleibt
    // unveraendert.
    let mut return_order =
        choose_return_order(&game.state, chosen_id, sr, sc, rotation, return_order_mode, net);
    // par.11: die ERZEUGUNGS-Streuung sitzt NACH dem Entscheider und
    // ueberschreibt sein Ergebnis mit Wahrscheinlichkeit `p` durch eine
    // gleichverteilte Permutation DESSELBEN Multisets (also weiter eine
    // gueltige `return_order`). Der ganze Block bleibt bei `random == None`
    // -- jedem Aufrufer ausser der Erzeugung -- unbetreten: keine
    // Zufallszahl, nicht einmal der Klon fuer den Vergleich.
    if random.is_some() {
        let before = return_order.clone();
        return_order = apply_return_order_random(return_order, random);
        if return_order != before {
            // Zweite Diagnostik-Zeile neben der von par.5 unten, NUR bei
            // tatsaechlich veraenderter Reihenfolge. `before` ist das Ergebnis
            // des Entscheiders (bei Modus 0 die Ziehreihenfolge), `after` das
            // Gestreute; Schluessel englisch wie `drawn=`/`chosen=` in der
            // Zeile darunter, damit ein Parser beide gleich liest. Die
            // Record-Markierung haengt dagegen an der gefallenen Muenze, nicht
            // an der Abweichung -- siehe `ReturnOrderRandom::randomized`.
            game.state.log_event(format!(
                "[return_order] random before={before:?} after={return_order:?}"
            ));
        }
    }
    // Diagnostik fuer par.5 (Grundmenge: Rueckgaben mit >= 2 Restplatten,
    // Einheit: Rueckgaben), nur bei tatsaechlicher ABWEICHUNG. Der ganze
    // Block bleibt bei Modus 0 unbetreten -- dort ist `return_order` per
    // Konstruktion die Ziehreihenfolge, und der Vergleich wuerde nur eine
    // zweite Liste bauen, die der Bestand nie gebaut hat.
    if return_order_mode != 0 {
        let drawn_order: Vec<usize> = game
            .state
            .pending_stack_draw
            .iter()
            .filter(|t| t.tile_id != chosen_id)
            .map(|t| t.tile_id)
            .collect();
        if return_order != drawn_order {
            game.state.log_event(format!(
                "[return_order] mode={return_order_mode} drawn={drawn_order:?} chosen={return_order:?}"
            ));
        }
    }
    // Baustein B: zwei echte `apply_drafting`-Aufrufe (Stufe 1 Slot, Stufe 2
    // Rotation) statt eines einzelnen `DrawStack` -- die zurückgegebene
    // Aktion ist die Stufe-1-Wahl (traegt chosen_id/slot_row/slot_col, wie
    // von den Aufrufern/Tests unten gelesen), die Rotation ist zu diesem
    // Zeitpunkt bereits angewendet.
    // R3-RUECKFALL (`PREREG_dome_return_order.md` par.12.1/12.7/12.9). Seit dem
    // Nutzer-Entscheid 2026-09-18 ("dann a") erreicht dieser Aufloeser eine
    // Seite mit aktivem Tor GAR NICHT MEHR: `apply_chosen_action_with`
    // schickt sie ueber die Schleife, die den Rueckgabeknoten als eigenen
    // Entscheid mit Besuchsverteilung spielt. Umgekehrt oeffnet
    // `apply_drafting` den Knoten nur bei aktivem Tor -- der folgende Block ist
    // ueber `apply_chosen_action_with` also unerreichbar und stand am
    // 2026-09-18 nur noch fuer direkte Aufrufer des Aufloesers
    // (`resolve_and_apply_stack_draw`, Tests). Er BLEIBT als Absicherung:
    // schliesst den Knoten mit genau der Wahl des Entscheiders oben
    // (`choose_return_order`), Endzustand identisch zum Weg ohne Knoten.
    // Loeschen ist ein eigener Entscheid, keine Aufraeumarbeit im Vorbeigehen.
    let return_head = return_order.first().copied();
    let mv = DrawFromStackMove { chosen_id, slot_row: sr, slot_col: sc, rotation: 0, return_order };
    let final_action = Action::ChooseDrawStackSlot(mv);
    // K2: erreicht dieser Aufloeser eine Seite mit Tor (direkte Aufrufer, die
    // Schleife schickt solche Seiten nicht hierher), hoert er vor der Wahl auf.
    // Bei Tor aus ist `can_stop_draw_stack` false und der Ablauf der Bestand.
    if crate::game::can_stop_draw_stack(&game.state) {
        game.apply_drafting(&Action::StopDrawStack)?;
    }
    game.apply_drafting(&final_action)?;
    if let Some(pending) = game.state.pending_return_order.clone() {
        // Position des vom Entscheider gewaehlten Kopfes in der
        // Ziehreihenfolge. Modus 0 waehlt Position 0, Modus 1 permutiert genau
        // den gedeckelten Kopf (`RETURN_ORDER_MAX_PERMUTED`) und ist damit immer
        // ausdrueckbar; Modus 2 (Handregel ohne Netz, Diagnoseknopf) koennte
        // theoretisch eine Platte JENSEITS des Deckels nach vorne ziehen -- dann
        // bleibt es bei Position 0, dem kanonischen Kopf. Kein stiller
        // Zustandsschaden: jede Position ergibt eine gueltige Reihenfolge.
        let cand = crate::game::return_first_candidates(&pending);
        let pos = return_head
            .and_then(|id| pending.rest_in_draw_order.iter().position(|&x| x == id))
            .filter(|p| cand.contains(p))
            .unwrap_or(0);
        game.apply_drafting(&Action::ChooseReturnFirst(pos))?;
    }
    game.apply_drafting(&Action::ChooseDomeRotation(rotation))?;
    Ok(final_action)
}

/// Wendet eine gewählte Drafting-Aktion an. Bei `Action::DrawStackPeek`
/// (Start eines Stapel-Zugs) übernimmt `resolve_and_apply_stack_draw` das
/// komplette Peek-Entscheiden-Wählen-Prozedere (mehrere echte
/// `apply_drafting`-Aufrufe) -- der Aufrufer sieht danach den fertig
/// abgeschlossenen Zustand (Zug beendet). Alle anderen Aktionen einmalig
/// normal angewendet. Gibt bei Erfolg die TATSÄCHLICH final ausgeführte
/// Aktion zurück (bei DrawStackPeek also das konkrete `DrawStack`, nicht den
/// Peek selbst) -- für Aufrufer, die den echten Zug anzeigen/loggen müssen.
/// Zentraler Einhängepunkt für jede Stelle, die eine gewählte Drafting-Aktion
/// tatsächlich ausführt.
///
/// Gibt `Err` weiter, statt es zu verschlucken: `a` stammt zwar immer aus
/// `drafting_actions()` (also zum Zeitpunkt der Wahl "legal"), aber bei
/// zweistufigen Zügen (Kuppel/Stapel-Rotation) kann sich der Rundenzustand
/// zwischen Stufe 1 und Stufe 2 durch einen Engine-Bug ändern (siehe
/// `validate_draw_from_stack`-Kommentar zur Kuppel-Rundenkappe) -- ein
/// stilles `let _ =` würde dem Aufrufer dann `applied: true` für einen nie
/// angewendeten Zug vortäuschen und Server-/Trainingszustand entsynchronisieren.
/// `MOSAIC_STACK_DRAW_RESEARCH` (2026-08-10, Nutzer-Auftrag): schaltet die
/// Sammelauflösung des Stapelzugs ab. Default `false` = bit-identisches
/// Bestandsverhalten.
///
/// WARUM: die Suche ZERLEGT den Stapelzug bereits -- `DrawStackPeek` wird in
/// der Expansion über `apply_drafting` angewandt, und die Folgeentscheidungen
/// sind eigene Aktionen mit eigenen Kindern (`ChooseDrawStackSlot`,
/// `ChooseDomeRotation`, siehe `net_mcts.rs`-Kommentare). Die Wurzelaktion
/// `DrawStackPeek` ist EIN Peek -- genau das, was das Netz sanktioniert hat.
/// `resolve_and_apply_stack_draw` zieht danach in eigener Schleife bis zu
/// 20-mal weiter (je −1 Pkt) und wählt Platte, Slot und Rotation selbst. Die
/// Suche hat damit eine Fortsetzung bewertet, die nicht ausgeführt wird --
/// KOSTEN und ERGEBNIS weichen beide vom Bewerteten ab, und dadurch ist auch
/// der Vergleich der Wurzelaktion "Ziehen" gegen die anderen Wurzelzüge auf
/// falscher Grundlage getroffen.
///
/// Mit Knopf AN wird nur der eine Peek angewandt; der Aufrufer sucht danach
/// neu (die Aufruf-Schleifen tun das ohnehin je Aktion, und bei nicht-leerem
/// `pending_stack_draw` sind laut `game.rs` NUR Stapel-Folgeaktionen legal).
/// Nebeneffekt, bewusst: die −1 Pkt stehen dann schon im Score, wenn die
/// nächste Suche läuft -- das Netz sieht die Kosten in seinen eigenen Köpfen,
/// statt dass `best_eval_for_tile` sie per `cost_so_far` von Hand gegenrechnet.
/// Reparierte Blindzieh-Stopp-Regel (`PREREG_stack_draw_reservation_rule.md`
/// par.5b). Default AUS = bit-identisches Bestandsverhalten; `=1` schaltet die
/// einheitentreue Fassung scharf. Als Knopf und nicht als Ersatz, damit die
/// Arena beide Arme fahren kann -- der Bestand ist der Elo-Bezug.
pub(crate) fn stack_draw_reservation() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        std::env::var("MOSAIC_STACK_DRAW_RESERVATION")
            .map(|v| !v.is_empty() && v != "0")
            .unwrap_or(false)
    })
}

pub(crate) fn stack_draw_research() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        std::env::var("MOSAIC_STACK_DRAW_RESEARCH")
            .map(|v| !v.is_empty() && v != "0")
            .unwrap_or(false)
    })
}

pub(crate) fn apply_chosen_action(game: &mut Game, a: Action) -> Result<Action, String> {
    apply_chosen_action_with(game, a, None, 0, None)
}

/// Wie [`apply_chosen_action`], zusaetzlich mit dem Netz DIESER SEITE und
/// ihrem `return_order_mode` (`PREREG_dome_return_order.md` par.4). Beides
/// wird ausschliesslich in der Stapelzug-Aufloesung gelesen; `(None, 0)` ist
/// byte-identisch zum Bestand, und genau das setzt
/// [`apply_chosen_action`] fuer jeden Aufrufer, der den Knopf nicht traegt.
///
/// VERDRAHTET ist der Knopf an drei Stellen -- `unified_game_loop`
/// (`PlayerLoopConfig::return_order_mode`, also Netz-Self-Play und beide
/// Netz-Arenen), `referee.rs::drafting_decide_and_apply_inprocess` und
/// `py.rs::ai_drafting_net_step`. NICHT verdrahtet ist der Worker-Pfad des
/// Referees (`drafting_apply_external`): dort liegt kein Netz im Prozess, die
/// Aktion kommt fertig von aussen.
///
/// `random` ist die ERZEUGUNGS-Streuung der Rueckgabe-Reihenfolge (par.11,
/// [`ReturnOrderRandom`]) und steht NUR im aufzeichnenden Zweig von
/// `unified_game_loop` auf `Some`. Referee und `py.rs` geben `None` -- ein
/// Erzeugungsknopf darf Arena, Gating und GUI nicht bewegen, dieselbe
/// Abgrenzung wie bei `MOSAIC_START_SLOT_RANDOM_P`.
///
/// **ZWEITES Tor neben dem Knopf (Nutzer-Entscheid 2026-09-18 "dann a",
/// `PREREG_dome_return_order.md` par.12.9):** spielt die Seite am Zug mit den
/// zusaetzlichen Entscheidungsknoten
/// ([`crate::game::stack_move_decided_by_loop`]), uebernimmt die SCHLEIFE den
/// Stapelzug -- hier wird dann nur der eine Peek angewandt, und die naechste
/// Runde der Schleife entscheidet `ChooseDrawStackSlot`, den Rueckgabeknoten und
/// `ChooseDomeRotation` je mit eigener Suche, eigener Besuchsverteilung und
/// eigenem Record. Wirkung wie [`stack_draw_research`], aber je SEITE und an
/// die Policy-Breite des Netzes gebunden statt an eine Umgebungsvariable.
/// Steht das Tor aus, ist die Zeile unveraendert der Bestand: derselbe
/// Aufloeser-Aufruf, kein zusaetzlicher Lesevorgang im heissen Pfad ausser
/// einem Bool-Zugriff.
///
/// Zwei Folgen, beide in par.12.9 registriert: `return_order_mode` (Modus 1/2)
/// und die Erzeugungs-Streuung `random` wirken bei aktivem Tor NICHT mehr, weil
/// beide ausschliesslich im Aufloeser sitzen -- an ihre Stelle tritt der
/// Rueckgabeknoten selbst. Unter `MOSAIC_STACK_DRAW_RESEARCH=1` (v29- und
/// v30-Erzeugung) gilt das schon heute fuer JEDE Seite.
pub(crate) fn apply_chosen_action_with(
    game: &mut Game,
    a: Action,
    net: Option<&Net>,
    return_order_mode: u8,
    random: Option<ReturnOrderRandom<'_>>,
) -> Result<Action, String> {
    match a {
        Action::DrawStackPeek
            if !stack_draw_research() && !crate::game::stack_move_decided_by_loop(&game.state) =>
        {
            resolve_and_apply_stack_draw_with(game, net, return_order_mode, random)
        }
        other => {
            game.apply_drafting(&other)?;
            Ok(other)
        }
    }
}

// ── Moon-Order-Target (Port von self_play.py:194-240) ─────────────────────────

/// Beste Mondreihenfolge der RESTLICHEN Sun-Steine für einen Stein-Zug aus einer
/// kleinen Fabrik (factory_index 0–3). Permutiert die verbleibenden Steine
/// (max. 6 Stichproben), bewertet je Reihenfolge per `solve_round_final_score`
/// und gibt die beste als Farb-Liste zurück. `None` außerhalb des Anwendungsfalls.
fn moon_order_target<R: Rng + ?Sized>(
    state: &GameState,
    a: &Action,
    pi: usize,
    rng: &mut R,
) -> Option<Vec<String>> {
    let m = match a {
        Action::Stone(m) => m,
        _ => return None,
    };
    if m.take.source != TakeSource::SmallFactorySun {
        return None;
    }
    let fid = m.take.factory_id?;
    let factory = state.factories.iter().find(|f| f.factory_id == fid)?;
    let color = m.take.color;
    let remaining: Vec<TileColor> = factory
        .sun_tiles
        .iter()
        .copied()
        .filter(|&t| t != color)
        .collect();
    if remaining.is_empty() {
        return None;
    }

    let mut perms = permutations(&remaining);
    if perms.len() > 6 {
        perms.shuffle(rng);
        perms.truncate(6);
    }

    let row = m.place.row_index;
    let mut best_score = i32::MIN;
    let mut best: Option<Vec<TileColor>> = None;
    for perm in perms {
        let mv = Move {
            take: TakeAction {
                source: TakeSource::SmallFactorySun,
                color,
                factory_id: Some(fid),
                moon_order: perm.clone(),
            },
            place: PlaceAction { row_index: row },
        };
        let mut g = Game { state: state.clone() };
        if g.apply_drafting(&Action::Stone(mv)).is_ok() {
            let score = solve_round_final_score(&g.state, pi);
            if score > best_score {
                best_score = score;
                best = Some(perm);
            }
        }
    }
    best.map(|p| p.iter().map(|t| t.value().to_string()).collect())
}

/// Alle Permutationen (rekursiv; nur für sehr kurze Slices genutzt, ≤ 3 Elemente).
fn permutations<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    let mut out = Vec::new();
    for i in 0..items.len() {
        let mut rest = items.to_vec();
        let head = rest.remove(i);
        for mut p in permutations(&rest) {
            p.insert(0, head.clone());
            out.push(p);
        }
    }
    out
}

// Baustein B (zweistufiger Kuppel-Suchknoten): das frühere
// `dome_slot_rotation_target` (Klassifikations-Label für `dome_slot_head`/
// `dome_rotation_head`, Baustein A) ist entfallen -- Kachel+Slot (Stufe 1)
// und Rotation (Stufe 2) sind jetzt eigenständige `drafting_step`-Aufrufe
// (siehe `game.rs::PendingDomeChoice`) und bekommen dadurch automatisch je
// einen EIGENEN Policy-Record aus dem normalen Selfplay-Loop, ohne
// Sonderbehandlung.

// ── Startkachel-Heuristik (Port von py.rs::ai_start_tile_json) ────────────────

fn color_index(c: TileColor) -> Option<usize> {
    TileColor::NORMAL.iter().position(|&x| x == c)
}

/// Zählt Sun-Steine je Normalfarbe über alle Fabriken + große Fabrik.
fn sun_color_counts(state: &GameState) -> [usize; 5] {
    let mut counts = [0usize; 5];
    let mut bump = |c: TileColor| {
        if let Some(i) = color_index(c) {
            counts[i] += 1;
        }
    };
    for f in &state.factories {
        for &t in &f.sun_tiles {
            bump(t);
        }
    }
    for &t in &state.large_factory.sun_tiles {
        bump(t);
    }
    counts
}

/// Heuristik-Wahl der Startkuppel für Spieler `pi` (Farb-Häufigkeit + Eckbonus):
/// liefert `(tile_id, slot_row, slot_col, rotation)`. `None`, wenn kein Display
/// oder kein freier Slot. Gemeinsam genutzt von Self-Play und Arena.
/// Alle bewerteten Startkuppel-Kandidaten `(score, tile_id, slot_r, slot_c,
/// rotation)` in fester Reihenfolge: Platte aussen, Slot in der Mitte,
/// Rotation zuinnerst. Herausgezogen, damit die Varianten-Fassung unten
/// dieselbe Bewertung benutzt statt sie nachzubilden.
// `pub(crate)` seit 2026-08-26: der Referee prueft eine EXTERN entschiedene
// Startsetzung gegen genau diese Kandidatenmenge. Reine
// Sichtbarkeits-Erweiterung.
pub(crate) fn start_placement_kandidaten(
    state: &GameState,
    pi: usize,
) -> Vec<(f64, usize, usize, usize, u32)> {
    let mut out = Vec::new();
    if state.dome_display.is_empty() {
        return out;
    }
    let empties = state.players[pi].dome_grid.empty_slots();
    if empties.is_empty() {
        return out;
    }
    let counts = sun_color_counts(state);
    for tile in &state.dome_display {
        for &(r, c) in &empties {
            let corner = if (r == 0 || r == 2) && (c == 0 || c == 2) { 0.5 } else { 0.0 };
            for &rot in &[0u32, 90, 180, 270] {
                let spaces = match tile.rotated_spaces(rot) {
                    Ok(s) => s,
                    Err(_) => continue,
                };
                let mut score = corner;
                for sp in &spaces {
                    score += match sp.space_type {
                        SpaceType::Normal => sp
                            .required_color
                            .and_then(color_index)
                            .map(|i| counts[i] as f64)
                            .unwrap_or(0.0),
                        SpaceType::Wild => *counts.iter().max().unwrap_or(&0) as f64,
                        SpaceType::Special => 0.0,
                    };
                }
                out.push((score, tile.tile_id, r, c, rot));
            }
        }
    }
    out
}

/// Slot-Index `row * 3 + col` des 3x3-Kuppelrasters (`board.rs::empty_slots`
/// laeuft `r` in 0..3 aussen, `c` in 0..3 innen) -> `(row, col)`.
///
/// REINE Funktion, absichtlich getrennt vom Env-Leser darunter: so laesst sich
/// die Umrechnung testen, ohne `std::env::set_var` gegen die parallel
/// laufenden Tests der Datei zu setzen.
fn parse_start_slot(raw: &str) -> Option<(usize, usize)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    match trimmed.parse::<usize>() {
        Ok(v) if v < 9 => Some((v / 3, v % 3)),
        _ => None,
    }
}

/// Warn-Merker je Spieler: ein ungueltiger Knopfwert soll EINMAL melden, nicht
/// in jeder Partie eines Arena-Laufs.
static START_SLOT_WARNED: [std::sync::atomic::AtomicBool; 2] = [
    std::sync::atomic::AtomicBool::new(false),
    std::sync::atomic::AtomicBool::new(false),
];

/// Diagnose-Knopf `MOSAIC_START_SLOT_P0` / `..._P1`
/// (`PREREG_start_dome_choice.md` par.4, Stufe 0): erzwingt den SLOT der
/// Startkuppel fuer den jeweiligen Spieler. Platte und Rotation waehlt weiter
/// die Handregel, nur unter dieser Einschraenkung.
///
/// UNGESETZT = Bestand, bitidentisch. Ungueltige Werte -> einmalige Warnung
/// und Bestand. Duenne Huelle um [`parse_start_slot`]; gelesen wird JE
/// PARTIE (kein `OnceLock`), damit ein Treiber die neun Slots in EINEM Prozess
/// nacheinander fahren kann.
fn forced_start_slot(pi: usize) -> Option<(usize, usize)> {
    if pi > 1 {
        return None;
    }
    // Zwei Literal-Aufrufe statt eines Namens in einer Variablen: der
    // Lesestellen-Scanner der Registratur (knob_registry.rs) erkennt nur
    // `env::var("MOSAIC_...")` mit dem Namen auf derselben Zeile.
    let (name, raw) = if pi == 0 {
        ("MOSAIC_START_SLOT_P0", std::env::var("MOSAIC_START_SLOT_P0").ok()?)
    } else {
        ("MOSAIC_START_SLOT_P1", std::env::var("MOSAIC_START_SLOT_P1").ok()?)
    };
    if raw.trim().is_empty() {
        return None;
    }
    match parse_start_slot(&raw) {
        Some(rc) => Some(rc),
        None => {
            if !START_SLOT_WARNED[pi].swap(true, std::sync::atomic::Ordering::Relaxed) {
                eprintln!(
                    "[start_slot] {name}={raw:?} ist kein Slot-Index 0..8 -- Knopf ignoriert, \
                     Bestandswahl bleibt."
                );
            }
            None
        }
    }
}

/// Gueltigkeitspruefung von `MOSAIC_START_SLOT_RANDOM_P` -- `None` = ungueltig.
/// Eigene reine Funktion (gleiches Muster wie `sanitize_deviate_prob` und
/// `sanitize_excursion_prob`), damit die Pruefung isoliert testbar bleibt: der
/// Getter darunter cached prozessweit (OnceLock).
fn sanitize_start_slot_random_p(raw: f64) -> Option<f64> {
    (0.0..=1.0).contains(&raw).then_some(raw)
}

/// Erzeugungsknopf `MOSAIC_START_SLOT_RANDOM_P`
/// (`PREREG_start_dome_choice.md` par.9b, `PREREG_v29_window.md` par.6b):
/// Wahrscheinlichkeit JE PARTIE UND JE SPIELER, dass der Slot der Startkuppel
/// gleichverteilt aus den freien Slots gezogen wird statt von der Handregel zu
/// kommen. Zweck ist NICHT, einen besseren Slot zu lernen (Stufe 0 par.9: der
/// Bestandsslot ist der beste), sondern den Zustandsraum abzudecken, den ein
/// Gegner mit anderer Regel erzeugt.
///
/// Default `0.0` = AUS = byte-identisches Bestandsverhalten, und zwar im
/// starken Sinn: bei `0.0` wird KEINE einzige Zufallszahl gezogen (siehe
/// [`sample_random_start_slot`]s Fruehausstieg), der Zufallsstrom der Partie
/// verschiebt sich also nicht. Ausserhalb `[0,1]` -> Default mit EINMALIGER
/// Warnung (OnceLock).
fn start_slot_random_p() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let raw = crate::net_mcts::read_f64_env("MOSAIC_START_SLOT_RANDOM_P", 0.0);
        sanitize_start_slot_random_p(raw).unwrap_or_else(|| {
            eprintln!(
                "⚠️  MOSAIC_START_SLOT_RANDOM_P={raw} liegt nicht in [0,1] -- Startslot-Streuung \
                 bleibt AUS (0.0)."
            );
            0.0
        })
    })
}

/// Kern der Startslot-Streuung als REINE Funktion: `p` und der RNG kommen von
/// aussen, damit der Test beide Enden ohne `std::env::set_var` fahren kann.
///
/// Vertrag (die Bitidentitaets-Bedingung des Knopfs): bei `p <= 0.0` oder
/// leerer Slotmenge wird VOR jeder Ziehung ausgestiegen -- kein `rng`-Griff,
/// der Strom der Partie bleibt Zug fuer Zug der alte. Erst bei `p > 0` faellt
/// die Muenze (ein `f64`-Zug), und nur wenn sie faellt, kommt der
/// gleichverteilte Index dazu (ein zweiter Zug).
fn sample_random_start_slot<R: Rng + ?Sized>(
    p: f64,
    empties: &[(usize, usize)],
    rng: &mut R,
) -> Option<(usize, usize)> {
    if !(p > 0.0) || empties.is_empty() {
        return None;
    }
    if rng.random::<f64>() >= p {
        return None;
    }
    Some(empties[rng.random_range(0..empties.len())])
}

/// Reine Auswertung des Knopfwerts von `MOSAIC_START_TILE_RANDOM_P0/P1`:
/// `Some(true)` = streuen, `Some(false)` = Bestand, `None` = ungueltig.
///
/// Getrennt vom Env-Leser darunter aus demselben Grund wie
/// [`parse_start_slot`]: so laesst sich die Auswertung testen, ohne
/// `std::env::set_var` gegen die parallel laufenden Tests der Datei zu setzen.
fn parse_start_tile_random(raw: &str) -> Option<bool> {
    match raw.trim().parse::<u8>() {
        Ok(0) => Some(false),
        Ok(1) => Some(true),
        _ => None,
    }
}

/// Warn-Merker je Spieler: ein ungueltiger Knopfwert soll EINMAL melden.
static START_TILE_RANDOM_WARNED: [std::sync::atomic::AtomicBool; 2] = [
    std::sync::atomic::AtomicBool::new(false),
    std::sync::atomic::AtomicBool::new(false),
];

/// Diagnose-Knopf `MOSAIC_START_TILE_RANDOM_P0` / `..._P1`
/// (`PREREG_start_dome_choice.md` par.9a Punkt 1): waehlt PLATTE und ROTATION
/// der Startkuppel gleichverteilt aus den Kandidaten des Slots, statt sie nach
/// Farbzaehlern zu bewerten. Der SLOT bleibt der, den die Handregel gewaehlt
/// haette (also (0,0), oder der erzwungene Slot aus `MOSAIC_START_SLOT_P0/P1`).
///
/// UNGESETZT = Bestand, bitidentisch: der Zweig wird gar nicht betreten, es
/// wird keine Zufallszahl gezogen. Ungueltige Werte -> einmalige Warnung und
/// Bestand. Gelesen wird JE STARTSETZUNG (kein `OnceLock`), damit ein Treiber
/// beide Arme in EINEM Prozess nacheinander fahren kann.
fn random_start_tile_enabled(pi: usize) -> bool {
    if pi > 1 {
        return false;
    }
    // Zwei Literal-Aufrufe statt eines Namens in einer Variablen -- siehe
    // `forced_start_slot`: der Lesestellen-Scanner der Registratur erkennt nur
    // `env::var("MOSAIC_...")` mit dem Namen auf derselben Zeile.
    let (name, raw) = if pi == 0 {
        ("MOSAIC_START_TILE_RANDOM_P0", std::env::var("MOSAIC_START_TILE_RANDOM_P0"))
    } else {
        ("MOSAIC_START_TILE_RANDOM_P1", std::env::var("MOSAIC_START_TILE_RANDOM_P1"))
    };
    let Ok(raw) = raw else {
        return false;
    };
    if raw.trim().is_empty() {
        return false;
    }
    match parse_start_tile_random(&raw) {
        Some(v) => v,
        None => {
            if !START_TILE_RANDOM_WARNED[pi].swap(true, std::sync::atomic::Ordering::Relaxed) {
                eprintln!(
                    "[start_tile] {name}={raw:?} ist kein 0/1 -- Knopf ignoriert, \
                     Bestandswahl bleibt."
                );
            }
            false
        }
    }
}

/// Kern der Platten-/Rotations-Streuung als REINE Funktion: Kandidatenmenge,
/// Slot und RNG kommen von aussen, damit der Test ohne `std::env::set_var`
/// laeuft.
///
/// Gezogen wird GLEICHVERTEILT aus genau den Kandidaten dieses Slots (bis zu
/// 3 Platten x 4 Rotationen = 12). Die Bewertung `k.0` wird bewusst ignoriert
/// -- sie ist der Gegenstand der Messung, nicht ihr Werkzeug. Leere Auswahl ->
/// `None` und KEIN rng-Griff.
fn sample_random_start_tile<R: Rng + ?Sized>(
    candidates: &[(f64, usize, usize, usize, u32)],
    slot: (usize, usize),
    rng: &mut R,
) -> Option<(usize, usize, usize, u32)> {
    let in_slot: Vec<&(f64, usize, usize, usize, u32)> = candidates
        .iter()
        .filter(|k| k.2 == slot.0 && k.3 == slot.1)
        .collect();
    if in_slot.is_empty() {
        return None;
    }
    let pick = in_slot[rng.random_range(0..in_slot.len())];
    Some((pick.1, pick.2, pick.3, pick.4))
}

pub(crate) fn choose_start_placement(state: &GameState, pi: usize) -> Option<(usize, usize, usize, u32)> {
    choose_start_placement_rng(state, pi, None::<&mut StdRng>)
}

/// Wie [`choose_start_placement`], aber mit optionalem Partie-RNG.
///
/// `rng = None` ist der Bestand und der Default aller Aufrufer, die den
/// Diagnoseknopf nicht sehen sollen (Referee, Rundenuebergang, `py.rs`). Nur
/// wo ein RNG durchgereicht wird UND `MOSAIC_START_TILE_RANDOM_P0/P1` gesetzt
/// ist, wird Platte und Rotation gestreut -- der Slot bleibt der der
/// Handregel, denn `base` ist deren Wahl (samt ihres Rueckfalls bei belegtem
/// erzwungenem Slot).
pub(crate) fn choose_start_placement_rng<R: Rng + ?Sized>(
    state: &GameState,
    pi: usize,
    rng: Option<&mut R>,
) -> Option<(usize, usize, usize, u32)> {
    let forced = forced_start_slot(pi);
    let base = choose_start_placement_with_slot(state, pi, forced)?;
    match rng {
        // Der Knopf wird NUR gelesen, wenn ueberhaupt ein RNG da ist; bei
        // ungesetztem Knopf faellt kein Zug und die Rueckgabe ist `base`,
        // also Ausdruck fuer Ausdruck der Bestand.
        Some(r) if random_start_tile_enabled(pi) => {
            let candidates = start_placement_kandidaten(state, pi);
            Some(sample_random_start_tile(&candidates, (base.1, base.2), r).unwrap_or(base))
        }
        _ => Some(base),
    }
}

/// Kern der Startkuppel-Wahl. `forced_slot = None` ist der Bestand.
///
/// Mit erzwungenem Slot bleibt die BEWERTUNG dieselbe -- gewaehlt wird das
/// beste `(Platte, Rotation)` unter den Kandidaten dieses Slots. Ist der Slot
/// nicht frei (dann liefert `start_placement_kandidaten` fuer ihn nichts),
/// faellt die Wahl auf den Bestand zurueck, statt die Partie abzubrechen.
pub(crate) fn choose_start_placement_with_slot(
    state: &GameState,
    pi: usize,
    forced_slot: Option<(usize, usize)>,
) -> Option<(usize, usize, usize, u32)> {
    // Strikt groesser und feste Reihenfolge -- bei Gleichstand gewinnt der
    // ZUERST gepruefte Kandidat. Byte-identisch zum Bestand, das ist der
    // Elo-Anker.
    let mut best: Option<(f64, usize, usize, usize, u32)> = None;
    for k in start_placement_kandidaten(state, pi) {
        if let Some((fr, fc)) = forced_slot {
            if k.2 != fr || k.3 != fc {
                continue;
            }
        }
        if best.map_or(true, |(b, ..)| k.0 > b) {
            best = Some(k);
        }
    }
    if best.is_none() && forced_slot.is_some() {
        return choose_start_placement_with_slot(state, pi, None);
    }
    best.map(|(_, t, r, c, rot)| (t, r, c, rot))
}

/// Wie [`choose_start_placement`], aber fuer `hv3` mit gestreuter ECKE.
///
/// **Warum:** der Bestandspfad vergleicht mit striktem `>` in fester
/// Reihenfolge, und der Eck-Bonus ist fuer alle vier Ecken derselbe `0.5` --
/// Gleichstaende sind damit der Normalfall und werden systematisch nach oben
/// links aufgeloest. Gemessen 2026-08-24: 28 von 35 vollen Spalten lagen links
/// (S0 16, S1 12, S5 1). Fuer ein Lehr-Korpus ist das die falsche Art
/// Determinismus; das Netz lernte "Spalten baut man links".
///
/// **Was gestreut wird:** die ECKE, per Partie-Seed. Innerhalb der gewaehlten
/// Ecke entscheidet danach unveraendert die Bewertung ueber Platte und
/// Rotation -- die Streuung wechselt also die Seite, nicht die Qualitaet der
/// Wahl. Gibt es dort keinen Kandidaten, faellt sie auf den Bestandspfad
/// zurueck.
///
/// **Anker unberuehrt:** `Hv1` delegiert Ausdruck fuer Ausdruck. Der Seed kommt
/// als Parameter statt aus einer Thread-lokalen Zelle -- `choose_start_placement`
/// ist geteilter Code, und ein prozess- oder threadweiter Zustand waere in einer
/// Partie hv1 GEGEN hv3 genau die Fehlerquelle, vor der die Kampagne mehrfach
/// stand.
pub(crate) fn choose_start_placement_with_variant(
    state: &GameState,
    pi: usize,
    variant: crate::mcts::HeuristicVariant,
    game_seed: u64,
) -> Option<(usize, usize, usize, u32)> {
    if !variant.is_hv3() {
        return choose_start_placement(state, pi);
    }
    let all = start_placement_kandidaten(state, pi);
    if all.is_empty() {
        return None;
    }
    // Seed je Partie UND Spieler -- sonst waehlen beide Seiten dieselbe Ecke
    // und die Spiegelung faende wieder nicht statt.
    const CORNERS: [(usize, usize); 4] = [(0, 0), (0, 2), (2, 0), (2, 2)];
    let pick = (game_seed
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(pi as u64 + 1)
        >> 17) as usize
        % CORNERS.len();
    let (want_r, want_c) = CORNERS[pick];
    let best_in_corner = all
        .iter()
        .filter(|k| k.2 == want_r && k.3 == want_c)
        .fold(None::<&(f64, usize, usize, usize, u32)>, |acc, k| match acc {
            Some(b) if b.0 >= k.0 => Some(b),
            _ => Some(k),
        });
    match best_in_corner {
        Some(&(_, t, r, c, rot)) => Some((t, r, c, rot)),
        None => choose_start_placement(state, pi),
    }
}

// ── Einzelschritte ────────────────────────────────────────────────────────────

/// Zustand eines Start-Records aus der Ego-Sicht des SETZENDEN Spielers `pi`
/// (Korrektur K1, `PREREG_entity_search_generations.md` par.3).
///
/// WARUM der Zustand und nicht nur `player`: das Training baut die Merkmale
/// aus `step["state"]` und liest dort `current_player` als Ego
/// (`engine/py/neural_net.py::state_to_tensor`, `state_to_planes`; ebenso
/// die Ownership-Reihenfolge in `corpus_dataset.py`), das Wertziel dagegen
/// aus `step["player"]`. Beide muessen denselben Spieler meinen; die
/// Invariante `player == state.current_player` gilt damit weiter fuer JEDEN
/// Record-Typ. Dieselbe Sicht nimmt die Suche fuer ihre Priors
/// (`net_mcts.rs::start_placement_ego_state`) und `BatchEnv` fuer seine
/// Beobachtung (`batch_env.rs::write_observation`).
///
/// `valid_moves` kommt aus dem ECHTEN Zustand: sie nennt den Spieler, der
/// tatsaechlich setzen muss (`serialize.rs::serialize_valid_moves` leitet die
/// Reihenfolge aus `current_player` ab und naennte in der Ego-Sicht den
/// Falschen). Der Record-Zustand ist eine Sicht, kein Spielstand: wer ihn per
/// `json_to_state` laedt und daraus weiterspielt, bekaeme die
/// Setzreihenfolge vertauscht. Setzt der Startspieler, ist der Zustand der
/// unveraenderte, Bestand byte-gleich.
fn start_record_state_json(state: &GameState, pi: usize) -> Value {
    if state.current_player == pi {
        return state_to_json(state, true);
    }
    let ego = crate::net_mcts::start_placement_ego_state(state, pi);
    let mut j = state_to_json(&ego, true);
    let true_moves = state_to_json(state, true)
        .get("valid_moves")
        .cloned()
        .unwrap_or(Value::Null);
    if let Some(obj) = j.as_object_mut() {
        obj.insert("valid_moves".into(), true_moves);
    }
    j
}

/// Startkuppel-Platzierung (nur Runde 1). Platziert per Farb-/Reihen-Heuristik
/// und nimmt einen one-hot-`dome`-Record auf. Nicht-Startspieler legt zuerst
/// (Engine erzwingt das). `player` = der SETZENDE Spieler, und der Zustand
/// im Record ist dessen Ego-Sicht ([`start_record_state_json`]; Korrektur K1,
/// `PREREG_entity_search_generations.md` par.3). Bis zum 2026-11-30 trug der
/// erste Start-Record `player` = `current_player` = Startspieler, obwohl der
/// Nicht-Starter legte.
///
/// EINZIGE Wirkstelle des Erzeugungsknopfs `MOSAIC_START_SLOT_RANDOM_P`
/// (par.9b): dieser Schritt laeuft NUR im aufzeichnenden Zweig der
/// vereinheitlichten Schleife (`unified_game_loop`, `recording`), also im
/// Self-Play. Die Arena-Pfade legen die Startkuppel ohne Record ueber
/// `choose_start_placement` bzw. (seit par.9c) ueber die Suche.
///
/// `start_search` (par.9c): `Some(..)` = diese Seite laesst ihre Startsetzung
/// SUCHEN statt sie per Handregel zu legen. `None` (Default, Knopf 0, und
/// jede Heuristik-Seite) = bitidentischer Bestand -- kein Netzaufruf, keine
/// Zufallszahl, derselbe Record wie zuvor.
fn start_placement_step<R: Rng + ?Sized>(
    game: &mut Game,
    rng: &mut R,
    start_search: Option<StartSearchParams<'_>>,
) -> Option<Map<String, Value>> {
    start_placement_step_with_random_p(game, rng, start_slot_random_p(), start_search)
}

/// Rumpf von [`start_placement_step`] mit von aussen gereichter Streu-Dosis --
/// nur damit der Test beide Enden (`0.0` und `1.0`) ohne
/// `std::env::set_var` fahren kann; der Getter liest prozessweit per OnceLock.
fn start_placement_step_with_random_p<R: Rng + ?Sized>(
    game: &mut Game,
    rng: &mut R,
    random_p: f64,
    start_search: Option<StartSearchParams<'_>>,
) -> Option<Map<String, Value>> {
    start_placement_step_with_teacher(game, rng, random_p, start_search, None)
}

/// Rumpf von [`start_placement_step_with_random_p`] mit DAgger-Lehrer
/// (`teacher_start`, Seed bereits mit `TEACHER_SEED_DISTINGUISHER` gemischt).
/// Nur wenn der SCHUELER per Suche gesetzt hat (also ein Policy-Ziel entsteht),
/// sucht der Lehrer zusaetzlich auf demselben Zustand; Policy und
/// Kandidatenmaske kommen dann von ihm, `label_source: "teacher"`. Gespielt
/// wird die Setzung des Schuelers. Ohne Lehrer-Treffer bleibt der Record
/// unveraendert (die Schleife stempelt dort `label_source: "student"`).
fn start_placement_step_with_teacher<R: Rng + ?Sized>(
    game: &mut Game,
    rng: &mut R,
    random_p: f64,
    start_search: Option<StartSearchParams<'_>>,
    teacher_start: Option<StartSearchParams<'_>>,
) -> Option<Map<String, Value>> {
    let first = game.state.current_player;
    let non_starter = 1 - first;
    let pi = if game.state.players[non_starter].start_tile_pending {
        non_starter
    } else if game.state.players[first].start_tile_pending {
        first
    } else {
        return None;
    };
    // K1 (`PREREG_entity_search_generations.md` par.3): der Record gehoert dem
    // SETZENDEN Spieler. Bis zum 2026-11-30 stand hier `current_player`
    // (= Startspieler), auch wenn der Nicht-Starter legte.
    let recorded_player = pi;

    if game.state.dome_display.is_empty() {
        return None;
    }
    let empties = game.state.players[pi].dome_grid.empty_slots();
    if empties.is_empty() {
        return None;
    }

    // Vollständige Aktionsmenge (agent_env: alle Display × Slots × 4 Rotationen).
    let mut valid_actions = Vec::new();
    for (d_idx, _tile) in game.state.dome_display.iter().enumerate() {
        for &(r, c) in &empties {
            for &rot in &[0u32, 90, 180, 270] {
                valid_actions.push(json!({
                    "type": "dome",
                    "display_index": d_idx,
                    "slot_row": r,
                    "slot_col": c,
                    "rotation": rot,
                    "is_start": true,
                }));
            }
        }
    }

    // Slotwahl (par.9b): der Diagnoseknopf MOSAIC_START_SLOT_P0/P1 hat
    // VORRANG -- ist er gesetzt, faellt keine Muenze und es wird keine
    // Zufallszahl gezogen (die Stufe-0-Sonde bleibt exakt reproduzierbar).
    // Sonst entscheidet die Streuung; bei p = 0 steigt sie VOR dem ersten
    // rng-Griff aus, der Zufallsstrom der Partie ist dann Zug fuer Zug der
    // alte (Bitidentitaet des Bestands).
    let forced_slot = forced_start_slot(pi);
    let randomized_slot = match forced_slot {
        Some(_) => None,
        None => sample_random_start_slot(random_p, &empties, rng),
    };
    // par.9c: die SUCHE entscheidet nur, wenn weder der Diagnoseknopf noch
    // die Streuung schon einen Slot festgelegt haben -- beide sind
    // Erzeugungs-/Messvorgaben und haben Vorrang (Auftrag 2026-09-12).
    // `search` ist `None` bei Knopf 0 UND auf jeder Heuristik-Seite: dann
    // laeuft der Block unten byte-gleich zum Bestand.
    //
    // Die Suche zieht aus ihrem EIGENEN Strom
    // (`search_start_placement_isolated`), nicht aus `rng`: der Partie-RNG
    // traegt nur Spielzustands-Ereignisse (PREREG_search_rng_split.md). Bei
    // Knopf 0 wird gar kein Strom erzeugt -- `rng` steht danach exakt dort,
    // wo er ohne die Suche stuende.
    let search = match (forced_slot, randomized_slot, start_search) {
        (None, None, Some(p)) => search_start_placement_isolated(&p, &game.state, pi),
        _ => None,
    };

    // Heuristik-Wahl (Farb-Häufigkeit + Eckbonus) — gemeinsamer Helfer.
    // Platte und Rotation kommen weiter aus der Handregel, nur eingeschraenkt
    // auf den gezogenen Slot; belegter Slot faellt dort auf den Bestand
    // zurueck (`choose_start_placement_with_slot`). Mit
    // `forced_slot.or(randomized_slot) == forced_start_slot(pi)` ist der
    // Aufruf byte-gleich zum frueheren `choose_start_placement`.
    let base = match &search {
        Some(s) => s.chosen_placement(),
        None => choose_start_placement_with_slot(&game.state, pi, forced_slot.or(randomized_slot))?,
    };
    // par.9a Punkt 1: der Diagnoseknopf MOSAIC_START_TILE_RANDOM_P0/P1 streut
    // PLATTE und ROTATION innerhalb des Slots, den die Handregel (bzw. der
    // Slotknopf oder die Streuung) festgelegt hat. In eine GESUCHTE Setzung
    // greift er nicht -- dort gibt es keine Handregel, deren Wert zu messen
    // waere. Ungesetzt wird der Zweig nicht betreten: kein Zug aus `rng`,
    // `base` bleibt Ausdruck fuer Ausdruck der Bestand.
    let randomized_tile = match &search {
        None if random_start_tile_enabled(pi) => sample_random_start_tile(
            &start_placement_kandidaten(&game.state, pi),
            (base.1, base.2),
            rng,
        ),
        _ => None,
    };
    let (tile_id, r, c, rot) = randomized_tile.unwrap_or(base);
    let d_idx = game
        .state
        .dome_display
        .iter()
        .position(|t| t.tile_id == tile_id)
        .unwrap_or(0);

    let state_json = start_record_state_json(&game.state, pi);
    let chosen_env = json!({
        "type": "dome",
        "display_index": d_idx,
        "slot_row": r,
        "slot_col": c,
        "rotation": rot,
        "is_start": true,
    });
    // par.9c: bei gesuchter Setzung ERSETZEN Besuchsverteilung und
    // Kandidatenmenge das One-Hot bzw. die `"type":"dome"`-Maske.
    //
    // WARUM eine ANDERE Aktionsform (`choose_dome_slot` statt `dome`), obwohl
    // der Record sonst gleich bleibt: `features.rs::action_to_id` (und der
    // Python-Spiegel `neural_net.py::action_to_id`) kennt `"dome"` NICHT und
    // faellt auf `405` -- alle bis zu 108 Startaktionen landeten auf EINER ID,
    // und zwar ausgerechnet auf der von `dome_stack_peek`. Als Policy-ZIEL mit
    // Gewicht 1 (siehe corpus_dataset.py) waere das aktiv schaedlich. Mit der
    // zweistufigen Kuppel-Kodierung, die der Kopf fuer Kuppelzuege im Drafting
    // ohnehin lernt, trennen die Slots (328..354); die vier Rotationen
    // derselben (Platte, Slot) fallen zusammen und ihre Besuchsmasse addiert
    // sich (`t_policy[id] += prob`) -- gewollt, das ist genau die Aufteilung
    // des Aktionsraums. Der Bestandspfad (Handregel/Streuung) behaelt
    // `"type":"dome"` unveraendert.
    // DAgger: Lehrer-Suche nur, wo der Schueler gesucht hat (Policy-Ziel).
    // Mit `MOSAIC_LABEL_DEFERRED=1` nur vorgemerkt (par.10.15): der Record
    // traegt dann zunaechst das Ziel des Schuelers plus Platzhalter, das
    // Lehrer-Ziel setzt `apply_teacher_resolution` nach den Partien ein.
    let deferred_job = match (&search, &teacher_start) {
        (Some(_), Some(_)) => defer_teacher_job(|| TeacherJob::Start { state: game.state.clone(), pi }),
        _ => None,
    };
    let teacher_search = match (&search, teacher_start) {
        (Some(_), Some(tp)) if deferred_job.is_none() => crate::net_mcts::with_search_diagnostics_isolated(|| {
            search_start_placement_isolated(&tp, &game.state, pi)
        }),
        _ => None,
    };
    let label_search = teacher_search.as_ref().or(search.as_ref());
    let (policy_json, valid_json) = match label_search {
        None => (json!([{ "action": chosen_env, "prob": 1.0 }]), Value::Array(valid_actions)),
        Some(s) => start_search_label_json(s),
    };

    apply_start_placement(&mut game.state, pi, tile_id, r, c, rot).ok()?;

    let mut m = Map::new();
    m.insert("state".into(), state_json);
    m.insert("policy".into(), policy_json);
    m.insert("valid_actions".into(), valid_json);
    m.insert("moon_order_target".into(), Value::Null);
    m.insert("player".into(), json!(recorded_player));
    // par.9b: eine GESTREUTE Setzung ist kein Policy-Ziel -- sonst lernt der
    // Kopf, die Zufallswahl zu imitieren. Die Value-Labels bleiben gueltig,
    // genau sie sind der Zweck der Streuung. Beide Felder sind ADDITIV: bei
    // p = 0 wird keines geschrieben, der Record ist byte-gleich zum Bestand.
    // `start_slot_randomized` steht zusaetzlich zum bereits von den
    // Drafting-Records bekannten `policy_target_valid`, damit eine Sonde die
    // gestreuten Setzungen zaehlen kann, ohne sie mit den anderen Quellen von
    // `policy_target_valid = false` (PCR, v2-Vorzug) zu verwechseln.
    if randomized_slot.is_some() {
        m.insert("policy_target_valid".into(), json!(false));
        m.insert("start_slot_randomized".into(), json!(true));
    }
    // Dieselbe Begruendung fuer die gestreute PLATTE/ROTATION (par.9a Punkt 1):
    // ein Policy-Ziel auf einer Zufallswahl ist schlechter als der heutige
    // Handregel-Klon. Eigener Schluessel neben `start_slot_randomized`, damit
    // eine Sonde die beiden Streuquellen nicht verwechselt. Bei ungesetztem
    // Knopf wird kein Feld geschrieben -- der Record bleibt byte-gleich.
    if randomized_tile.is_some() {
        m.insert("policy_target_valid".into(), json!(false));
        m.insert("start_tile_randomized".into(), json!(true));
    }
    // par.9c: der Record-Vertrag der GESUCHTEN Setzung. Beide Felder stehen
    // NUR bei Knopf 1 und gesuchter Setzung -- bei Knopf 0 ist der Record
    // byte-gleich zum Bestand. `start_by_search` ist der Schluessel, an dem
    // `corpus_dataset.py` das Policy-Gewicht 1 vergibt (alle uebrigen
    // Start-Records behalten Gewicht 0).
    if search.is_some() {
        m.insert("start_by_search".into(), json!(true));
        m.insert("policy_target_valid".into(), json!(true));
    }
    if teacher_search.is_some() {
        m.insert("label_source".into(), json!("teacher"));
    }
    if let Some(j) = deferred_job {
        m.insert(TEACHER_JOB_KEY.into(), json!(j));
    }
    Some(m)
}

/// Policy-Ziel und Kandidatenmaske einer gesuchten Startsetzung (aus
/// `start_placement_step_with_teacher` herausgezogen, 2026-12-01, damit die
/// nachgelagerten Lehrer-Labels denselben Bau benutzen; unveraendert).
fn start_search_label_json(s: &crate::net_mcts::StartPlacementSearch) -> (Value, Value) {
    let start_action = |k: &crate::net_mcts::StartPlacementCandidate| -> Value {
        json!({
            "type": "choose_dome_slot",
            "display_index": k.display_index,
            "slot_row": k.slot_row,
            "slot_col": k.slot_col,
            "rotation": k.rotation,
            "tile_id": k.tile_id,
            "is_start": true,
        })
    };
    let total = s.total_visits();
    let policy: Vec<Value> = if total > 0 {
        s.candidates
            .iter()
            .filter(|k| k.visits > 0)
            .map(|k| json!({ "action": start_action(k), "prob": k.visits as f64 / total as f64 }))
            .collect()
    } else {
        // Kein Besuch zustande gekommen (Budget 0): One-Hot auf die
        // gewaehlte Setzung, dieselbe Konvention wie der
        // Ein-Aktion-Kurzschluss im Drafting.
        vec![json!({ "action": start_action(&s.candidates[s.chosen]), "prob": 1.0 })]
    };
    let valids: Vec<Value> = s.candidates.iter().map(start_action).collect();
    (Value::Array(policy), Value::Array(valids))
}

/// par.9c: alles, was die Startsetzungs-Suche EINER Seite braucht.
///
/// `None` an der Aufrufstelle heisst "diese Seite legt per Handregel" -- der
/// Bestand. Gesetzt wird es ausschliesslich fuer NETZ-Seiten mit
/// `search_config.start_by_search == 1`; Heuristik-Seiten (hv1/hv2, der
/// Elo-Anker) bekommen es NIE, sonst bewegte sich der Anker.
#[derive(Clone, Copy)]
pub(crate) struct StartSearchParams<'a> {
    pub net: &'a Net,
    /// Sim-Budget der Suche (wie beim Drafting die Basis; die Skalierung
    /// macht `net_effective_sims` in der Suche selbst).
    pub base_sims: u32,
    pub search_config: SearchConfig,
    /// Gumbel-Wurzel-Noise: `true` nur in der ERZEUGUNG (Self-Play), damit
    /// die Arena-Pfade bei festem Seed deterministisch bleiben.
    pub add_root_noise: bool,
    /// Partie-Seed, aus dem [`search_start_placement_isolated`] den EIGENEN
    /// Suchstrom ableitet (`derive_search_seed`, PREREG_search_rng_split.md).
    ///
    /// Er steht hier und nicht als Parameter von `start_placement_step`, weil
    /// sonst acht Aufrufstellen, die gar nicht suchen (`None`), einen Seed
    /// mitschleppen muessten, den sie nie benutzen. Der Wert MUSS der
    /// `game_seed` derselben Partie sein -- alle Aufrufer bauen ihn aus
    /// `GameLoopConfig::game_seed` bzw. dem `game_seed`-Parameter ihrer
    /// Partie-Funktion.
    pub game_seed: u64,
}

impl<'a> StartSearchParams<'a> {
    /// Baut die Parameter, WENN diese Seite ein Netz ist UND ihr Spec-/
    /// Env-Knopf auf 1 steht. Genau EINE Stelle, an der die Bedingung
    /// geschrieben steht -- die sechs Aufrufer lesen sie hier ab, statt sie
    /// jeweils neu zu formulieren.
    pub fn for_net(
        net: Option<&'a Net>,
        base_sims: u32,
        search_config: &SearchConfig,
        add_root_noise: bool,
        game_seed: u64,
    ) -> Option<Self> {
        if search_config.start_by_search != 1 {
            return None;
        }
        net.map(|net| StartSearchParams {
            net,
            base_sims,
            search_config: *search_config,
            add_root_noise,
            game_seed,
        })
    }
}

/// Startsetzungs-Suche auf einem EIGENEN, aus dem Partie-Seed abgeleiteten
/// Zufallsstrom -- der Partie-`rng` wird nicht angefasst.
///
/// WARUM (PREREG_search_rng_split.md, Vertrag im Doc-Kommentar von
/// [`unified_game_loop`]: `rng` traegt NUR Spielzustands-Ereignisse): die Suche
/// zieht reichlich (`net_mcts::determinize_hidden_information_for` plus jede
/// Simulation). Aus `rng` gezogen verschob sie jede spaetere bedingte Ziehung
/// der Partie -- Beutel-Nachfuellen aus dem Turm (`supply.rs::refill_from_tower`)
/// und den monochromen Redraw der grossen Fabrik. Die Partie war damit aus
/// ihrem EIGENEN Log nicht mehr nachspielbar
/// (`arena_columns_paired_gating_v28-b02_startsearch_vs_v28-b02_s48.json`:
/// 190 von 190 Partien divergent, die erste ab Runde 4 -- genau dort recycelt
/// der Turm zum ersten Mal), und eine gepaarte Arena war ab derselben Stelle
/// entpaart.
///
/// EINE Funktion fuer alle Pfade (Self-Play mit Record, Arena, Diagnose), damit
/// die Stromwahl nicht an drei Stellen getrennt geschrieben steht.
/// `start_step` folgt der Referee-Konvention (referee.rs): die beiden
/// Startsetzungen sind Schritt 0 und 1, der Nicht-Starter legt zuerst -- steht
/// die Setzung des Gegners noch aus, ist dies Schritt 0, sonst Schritt 1.
pub(crate) fn search_start_placement_isolated(
    params: &StartSearchParams<'_>,
    state: &GameState,
    pi: usize,
) -> Option<crate::net_mcts::StartPlacementSearch> {
    let start_step: u64 = if state.players[1 - pi].start_tile_pending { 0 } else { 1 };
    let mut start_rng = StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(
        params.game_seed,
        crate::net_mcts::START_SEARCH_STREAM + start_step,
    ));
    crate::net_mcts::search_start_placement(
        params.net,
        state,
        pi,
        params.base_sims,
        params.add_root_noise,
        &mut start_rng,
        &params.search_config,
    )
}

/// Legale Tiling-Aktionen im agent_env-Schema (für `valid_actions` = Trainings-
/// maske): ALLE platzierbaren Steine (jede pending Reihe) + optionale `use_chips`
/// + `end_tiling`. WICHTIG: NICHT auf die oberste Reihe filtern — der DFS-Solver
/// darf jede pending Reihe wählen (Engine erlaubt freie Reihenfolge, bis eine
/// spätere gelegt wird). Ein Top-Reihen-Filter ließe eine vom Solver gewählte
/// Aktion einer anderen Reihe außerhalb der Maske liegen → Policy-Leak →
/// explodierender Policy-Loss im Training.
fn tiling_env_actions(state: &GameState, pi: usize) -> Vec<Value> {
    let mut actions = Vec::new();
    let tiling_actions = generate_tiling_actions(state, pi);
    let has_placements = !tiling_actions.is_empty();

    for a in &tiling_actions {
        actions.push(json!({
            "type": "tiling",
            "player": pi,
            "pattern_row": a.pattern_row,
            "slot_row": a.slot_row,
            "slot_col": a.slot_col,
            "space_index": a.space_index,
        }));
    }

    // Chip-Komplettierung: der DFS-Solver kann Chips auch bei noch offenen
    // Platzierungen wählen — daher stets als legale Aktion mitführen (Maske).
    let player = &state.players[pi];
    let tiled_max = player.tiled_max_row;
    for (ri, row) in player.pattern_lines.iter().enumerate() {
        if row.is_complete() || (ri as i32) < tiled_max {
            continue;
        }
        if !can_complete_row_with_chips(player, ri) {
            continue;
        }
        let color = match row.color {
            Some(c) => c,
            None => continue,
        };
        if row_has_open_matching_slot(player, ri, color) {
            actions.push(json!({ "type": "use_chips", "player": pi, "pattern_row": ri }));
        }
    }

    // end_tiling nur, wenn keine zwingende Platzierung offen ist (Engine-Regel).
    if !has_placements {
        actions.push(json!({ "type": "end_tiling" }));
    }
    actions
}

/// Task #20: Netz-Blattwert eines Tiling-ABSCHLUSSES (`TilingOutcome::final_state`)
/// aus Sicht von `pi`, als reine Gewinnwahrscheinlichkeit `(v+1)/2` -- KEIN
/// `points`-Blending wie `net_mcts::blended_leaf_win_prob` (die Messung in
/// `tiling_candidate_spread.json`, auf der `net_tiling_tiebreak`
/// beruht, hat exakt diese Formel benutzt, siehe `tools/tiling_candidate_spread.py`).
///
/// PERSPEKTIVE, verifiziert statt angenommen: `top_k_tilings`/`apply_step`
/// (tiling_solver.rs) klonen den Zustand ohne `current_player` je anzufassen
/// -- `final_state.current_player` bleibt also der `current_player` des
/// UEBERGEBENEN Tiling-Zustands. JEDER Aufrufer von `resolve_tiling_step`
/// (self_play.rs, py.rs) liest `pi` selbst wiederum aus
/// `game.state.current_player` (kein einziger Aufruf mit externem `pi`,
/// siehe alle `resolve_tiling_step(&game.state, pi)`-Stellen) -- `pi` und
/// `final_state.current_player` sind damit strukturell IMMER gleich, ein
/// Spiegeln (`1.0 - wp`) waere hier nie noetig. `debug_assert_eq!` unten haelt
/// diese Annahme wach, `if`-Zweig bleibt als defensive Absicherung, falls ein
/// kuenftiger Aufrufer diese Invariante bricht.
///
/// `pub(crate)`, weil `py.rs::ai_tiling_step` (der echte Netz-Tiling-Zug im
/// Python-Bindungspfad, `PyGame` mit `self.net`) dieselbe Formel braucht --
/// eine zweite, driftende Implementierung waere hier riskanter als eine
/// Modulgrenze zu ueberschreiten.
/// par.8.6: vorhergesagte ENDMARGE (Punkte, ego zu `pi`) am Endzustand eines
/// Tiling-Kandidaten aus Punkte- und Gegnerpunkte-Kopf,
/// `50 * atanh(p_own) - 50 * atanh(p_opp)` (`net_mcts::score_margin_points`,
/// dieselbe Ruecktransformation wie K1). `None` bei einem Netz ohne einen
/// der beiden Koepfe -- dann zaehlt der Term 0 (`adjusted_tiling_score_with_value`).
/// Perspektive: `final_state.current_player == pi` strukturell (siehe
/// `net_tiling_tiebreak_value`), die Koepfe sind also `pi`s eigene.
pub(crate) fn net_tiling_margin_value(net: &Net, final_state: &GameState, pi: usize) -> Option<f64> {
    debug_assert_eq!(final_state.current_player, pi);
    let feats = crate::features::features_for_net(net, final_state);
    let (_logits, _value, _moon, points, opp_points, _own) = net.eval_ex(&feats).ok()?;
    crate::net_mcts::score_margin_points(&points, &opp_points).map(|(m, _)| m)
}

pub(crate) fn net_tiling_tiebreak_value(net: &Net, final_state: &GameState, pi: usize) -> f64 {
    debug_assert_eq!(
        final_state.current_player, pi,
        "final_state.current_player sollte strukturell immer pi sein, siehe Doku"
    );
    let feats = crate::features::features_for_net(net, final_state);
    let (_logits, value, _moon, points) = net
        .eval(&feats)
        .unwrap_or_else(|_| (Vec::new(), vec![0.0], Vec::new(), Vec::new()));
    let v = value.first().copied().unwrap_or(0.0) as f64;
    let wp = (v + 1.0) / 2.0;

    // PUNKTE-KOPF im Tiling-Stichentscheid (Nutzer 2026-08-12: *"der point head
    // sollte hier eigentlich nochmal helfen"*). Default 0,0 = Bestandsverhalten.
    //
    // Vorher wurde `points` hier destrukturiert und WEGGEWORFEN (`_points`) --
    // der Kopf lag an dieser Stelle bereits vor und blieb ungenutzt.
    //
    // WARUM ER HIER PASST, anders als in der Drafting-Blattbewertung: dort ist
    // die Frage "wer gewinnt", und der WDL-Value-Kopf ist deren DIREKTES Ziel --
    // eine Margen-Vorhersage ist dort nur ein Stellvertreter, und gemessen war
    // sie staerkeneutral (372 von 400 Partien anders, Siegquote gleich). Hier
    // lautet die Frage "welche Platzierung bringt mehr ENDPUNKTE", und genau das
    // prognostiziert `points_forecast` (`neural_net.py:525`:
    // `tanh(eigen/SCALE) - EPSILON*tanh(gegner/SCALE)`, also der Endpunktestand).
    // Der Kopf ist zur Frage passend statt Stellvertreter.
    //
    // Skala: `points` ist wie `value` ein tanh-Ausgang in [-1,1], also dieselbe
    // `(x+1)/2`-Abbildung und damit dimensional mischbar.
    let w = tiling_punkte_weight();
    let roh = if w != 0.0 {
        match points.first().copied() {
            Some(p) => {
                let pp = (p as f64 + 1.0) / 2.0;
                (1.0 - w) * wp + w * pp
            }
            // Alt-Checkpoint ohne Punkte-Kopf: stillschweigend auf reines
            // `value` zurueckfallen waere ein blinder Fleck, deshalb einmalig
            // laut. Gleiches Muster wie `warn_missing_opp_head_once` in
            // `net_mcts.rs`.
            None => {
                warne_fehlenden_punkte_kopf_einmal();
                wp
            }
        }
    } else {
        wp
    };
    if final_state.current_player == pi { roh } else { 1.0 - roh }
}

/// Gewicht des Punkte-Kopfes im Tiling-Stichentscheid. Default **0,0** = aus,
/// dann ist der Ausdruck exakt der Bestand (reines `value`).
///
/// Bewusst ein BLEND und kein Ersatz: der Value-Kopf traegt nachgewiesen die
/// Staerke (2x2-Zuordnung, 57,5 % gegen 49,2 %), er soll also nicht verdraengt
/// werden. Gesucht ist der Anteil, mit dem die Punkte-Vorhersage die WAHL
/// zwischen Platzierungen verschiebt, ohne die Bewertung zu ersetzen.
pub(crate) fn tiling_punkte_weight() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| crate::net_mcts::read_f64_env("MOSAIC_TILING_PUNKTE_W", 0.0))
}

fn warne_fehlenden_punkte_kopf_einmal() {
    static EINMAL: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    EINMAL.get_or_init(|| {
        eprintln!(
            "WARNUNG: MOSAIC_TILING_PUNKTE_W ist gesetzt, aber dieses Modell hat              keinen points-Kopf -- der Tiling-Stichentscheid laeuft auf reinem              value weiter (Bestandsverhalten)."
        );
    });
}

/// Optimaler Tiling-Schritt. Standardpfad: reiner exakter DFS-Solver
/// (`best_first_step_exact`). Während des Tilings werden keine neuen
/// Kuppelplatten gelegt (Regel) -- eine volle Musterreihe ohne bereits
/// belegten passenden Slot bleibt liegen (ggf. später per Strafleiste
/// abgerechnet, siehe `process_unplaceable_rows`), statt am Tiling-Ende
/// künstlich eine neue Platte zu installieren. Gemeinsam genutzt von
/// Self-Play und Arena.
///
/// `net: None` (Heuristik-Spieler / kein Netz geladen) -> exakt das alte
/// Verhalten, `best_first_step_exact_or_valued` faellt sofort darauf zurück.
/// `net: Some(..)` -> Task #20-Stichentscheid IN RUNDEN 2-4 hinter
/// `net_tiling_tiebreak` (siehe dort), sonst ebenfalls unveraendert
/// -- die vollständige Anwendungsbedingung (Toggle + Rundenfenster) lebt
/// zentral in `best_first_step_exact_or_valued`, damit sie nicht an jeder
/// Aufrufstelle erneut dupliziert wird.
/// Ownership-Verbraucher Teil 2 (`PREREG_ownership_consumer.md` §3): die
/// WURZEL-Ownership-Karte des Tiling-Zustands, bereits zu den 36 marginalen
/// Feldwerten verrechnet, oder `None` = Pol aus.
///
/// WOHER DIE WURZELKARTE KOMMT -- geprueft, nicht angenommen. Der Vertrag
/// sagt "liegt nach der Suche vor"; am Code stimmt das NICHT: `net_leaf_eval`
/// (net_mcts.rs) liest die Karte zwar bei jeder Blattauswertung, verbraucht
/// sie aber sofort in `apply_ownership_shaping` und legt sie nirgends ab; es
/// gibt keinen Kanal, der ein Suchergebnis in die Tiling-Phase traegt (die
/// Suche laeuft ohnehin auf DRAFTING-Zustaenden, die Wurzel hier ist ein
/// Tiling-Zustand). Der einzige Netz-Zugang im Tiling-Pfad ist das
/// `net: Option<&Net>` dieses Moduls (self_play.rs) bzw. `self.net`
/// (py.rs::ai_tiling_step).
///
/// Also EIN zusaetzlicher Vorwaertspass je Tiling-Zug, und zwar auf dem
/// WURZEL-Zustand. Die harte Kostenbedingung des Vertrags ("kein Netz-Aufruf
/// je Kandidat") bleibt damit eingehalten -- und die Groessenordnung stimmt:
/// derselbe Zug bezahlt im Bestand bereits bis zu `MAX_TILING_LEAVES` (400)
/// Vorwaertspaesse, sobald der Evaluator aktiv ist (`net_tiling_tiebreak_value`
/// je Kandidat). Bei ausgeschaltetem Knopf faellt auch dieser eine Pass weg.
///
/// Zwei Bremsen VOR dem Netz-Aufruf, beide reine Kostengates:
///   1. `ownership_tiling_weight() == 0` (Default) -> `None`, kein Pass.
///   2. Runde ausserhalb des Plattenzweig-Fensters -> der Solver wuerde die
///      Karte gar nicht lesen. Das Fenster kommt aus
///      `tiling_solver::plate_branch_applies`, damit hier keine zweite,
///      still verstimmbare Kopie von `1..=4` entsteht.
pub(crate) fn ownership_tiling_marginals(
    net: &Net,
    state: &GameState,
    pi: usize,
) -> Option<[f64; crate::scoring::OWNERSHIP_FIELDS]> {
    if crate::tiling_solver::ownership_tiling_weight() == 0.0
        || !crate::tiling_solver::plate_branch_applies(state.round_number)
    {
        return None;
    }
    let feats = crate::features::features_for_net(net, state);
    let (_logits, _value, _moon, _points, _opp, ownership) = net.eval_ex(&feats).ok()?;
    let need = 2 * crate::scoring::OWNERSHIP_FIELDS;
    if ownership.len() < need {
        warne_unbrauchbaren_ownership_kopf_einmal(ownership.len());
        return None;
    }
    // PERSPEKTIVE wie am Blatt (`net_mcts::apply_ownership_shaping_full`):
    // `[0:36]` gehoert `state.current_player`, `[36:72]` dem anderen. `pi` ist
    // hier strukturell `state.current_player` (siehe `net_tiling_tiebreak_value`s
    // Perspektiv-Nachweis), der Zweig bleibt trotzdem defensiv stehen.
    let base = if pi == state.current_player { 0 } else { crate::scoring::OWNERSHIP_FIELDS };
    let mut p_own = [0.0f64; crate::scoring::OWNERSHIP_FIELDS];
    for (f, slot) in p_own.iter_mut().enumerate() {
        *slot = crate::net_mcts::sigmoid(ownership[base + f] as f64);
    }
    Some(crate::tiling_solver::ownership_marginals(
        &state.players[pi],
        &p_own,
        &state.scoring_tile_ids,
    ))
}

/// Laut scheitern statt still nichts tun -- gleiches Muster wie
/// `warne_fehlenden_punkte_kopf_einmal` oben und
/// `net_mcts::warn_ownership_head_unusable_once` am Blatt. Eigene Meldung,
/// weil hier ein ANDERER Knopf gesetzt ist: wer nur den Tiling-Pol angeschaltet
/// hat, soll nicht nach `MOSAIC_OWNERSHIP_W` suchen muessen.
fn warne_unbrauchbaren_ownership_kopf_einmal(len: usize) {
    static EINMAL: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    EINMAL.get_or_init(|| {
        eprintln!(
            "⚠️  MOSAIC_OWNERSHIP_TILING_W ist gesetzt, aber der Ownership-Kopf des geladenen \
             Netzes ist unbrauchbar (Laenge {len}, gebraucht werden mindestens {min} Werte \
             = 2 x 36 Felder). Der Tiling-Ownership-Pol verhaelt sich wie w=0. Diese Meldung \
             erscheint nur einmal je Prozess.",
            min = 2 * crate::scoring::OWNERSHIP_FIELDS
        );
    });
}

pub(crate) fn resolve_tiling_step(state: &GameState, pi: usize, net: Option<&Net>) -> TilingStep {
    resolve_tiling_step_with(state, pi, net, &crate::envelope::EnvelopeTilingParams::OFF)
}

/// Wie [`resolve_tiling_step`], mit ausdruecklichem Knopf `net_tiling_tiebreak`
/// (par.16.10). Der Wrapper oben reicht den Default durch, ist also
/// bitidentisch zum Bestand.
pub(crate) fn resolve_tiling_step_tiebreak(
    state: &GameState,
    pi: usize,
    net: Option<&Net>,
    net_tiling_tiebreak: u32,
) -> TilingStep {
    resolve_tiling_step_with_variant(
        state, pi, net, &crate::envelope::EnvelopeTilingParams::OFF,
        crate::mcts::HeuristicVariant::Hv1, net_tiling_tiebreak,
    )
}

/// Wie [`resolve_tiling_step`], zusaetzlich mit `W_TILE` und Profil der
/// Seite (K3 (d), par.8.3). `envelope_tiling_w == 0.0` ist byte-identisch
/// zum Bestand; die Heuristik-Pfade rufen den Wrapper oben.
pub(crate) fn resolve_tiling_step_with(
    state: &GameState,
    pi: usize,
    net: Option<&Net>,
    envelope: &crate::envelope::EnvelopeTilingParams,
) -> TilingStep {
    resolve_tiling_step_with_variant(
        state, pi, net, envelope, crate::mcts::HeuristicVariant::Hv1,
        crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT,
    )
}

/// Wie [`resolve_tiling_step_with`], mit ausdruecklicher Heuristik-Variante.
///
/// `hv3` routet die Platzierung ZUERST in die Zielzellen der Dreiecks-Huelle
/// (`plate_builder_v3::tiling_preference`) und faellt sonst auf den
/// Bestandspfad durch.
///
/// **Das ist die Haelfte, die ein Bewertungsterm nicht erreichen kann.**
/// `best_first_step_inner` waehlt nach reinen Sofortpunkten
/// (`tiling_solver.rs:49-56`, dort ausdruecklich als Befund vermerkt) und
/// wuerfe jede Draft-seitige Absicht wieder weg. `PREREG_provocation.md` nennt
/// denselben Punkt als Kernbefund: "der Engpass ist die PLATZIERBARKEIT, nicht
/// die Plattenbewertung".
///
/// **Der Anker bleibt unberuehrt:** `Hv1` laeuft Zeile fuer Zeile wie zuvor,
/// und der Vorzug haengt an der VARIANTE statt an
/// `MOSAIC_SPALTENBAU`/`MOSAIC_PLATTENBAU`. Beide Knoepfe sind prozessweit und
/// damit fuer eine Partie hv1 GEGEN hv3 unbrauchbar -- sie gaelten fuer beide
/// Seiten oder fuer keine.
pub(crate) fn resolve_tiling_step_with_variant(
    state: &GameState,
    pi: usize,
    net: Option<&Net>,
    envelope: &crate::envelope::EnvelopeTilingParams,
    variant: crate::mcts::HeuristicVariant,
    net_tiling_tiebreak: u32,
) -> TilingStep {
    if variant.is_hv3() {
        if let Some(step) = crate::plate_builder_v3::tiling_preference(state, pi) {
            return step;
        }
    }
    match net {
        Some(n) => {
            // Ownership-Pol Teil 2: EINMAL je Zug, VOR der Kandidatenschleife.
            let own = ownership_tiling_marginals(n, state, pi);
            let evaluator = |final_state: &GameState| net_tiling_tiebreak_value(n, final_state, pi);
            let margin_evaluator =
                |final_state: &GameState| net_tiling_margin_value(n, final_state, pi);
            best_first_step_exact_or_valued_envelope(
                state, pi, Some(&evaluator), own.as_ref(), envelope, Some(&margin_evaluator),
                net_tiling_tiebreak,
            )
        }
        // Ohne Netz gibt es keine Ownership-Karte -- der Pol ist auf allen
        // Heuristik-Pfaden strukturell aus, nicht nur per Knopf.
        None => best_first_step_exact_or_valued(state, pi, None),
    }
}

// ── Netz-Tiling S0 (PREREG_entity_search_generations.md par.4i) ──────────────

/// Netzwert eines Tiling-Abschlusses fuer S0: Siegwahrscheinlichkeit
/// `(value + 1) / 2` aus Sicht von `pi`. `value` ist der Ausgang namens
/// `value` (K7-Namensleser `CoreOutputs` in `net.rs`); beim WDL-Kopf ist er
/// `2 * softmax(value_wdl_logits)[1] - 1` (`neural_net.py` `Mosaic2DNet.forward`,
/// nativ `entity_infer.rs` `ValueKind`), also ist `(v + 1) / 2` = P(Sieg).
/// Bewusst OHNE den Punkte-Kopf-Blend von [`net_tiling_tiebreak_value`]
/// (`MOSAIC_TILING_PUNKTE_W`): S0 soll den Wertkopf allein pruefen.
///
/// Margin-Kopf (Ast M, Stufe M2, `PREREG_entity_value_target.md` par.4k (6) und
/// "Pflichtpunkte fuer M2"): dort ist `value` = 2 V - 1 mit V nach dem im Netz
/// eingebackenen Blattwert (`margin_leaf_mode`: P(x > 0) oder 0,5 + E[u]), bei A1 aus
/// dem Block der Runde (R1..R4) bzw. dem Hauptausgang (R5); `(v + 1) / 2` ist dann
/// genau V, KEINE Umrechnung in P(Sieg). Das ist dieselbe Groesse, die das Suchblatt
/// liest (`net_mcts.rs` `value_to_win_prob`, vor Kalibrierung und Blend), in tract
/// (der Graph waehlt Block und Blattwert) wie nativ (`entity_infer.rs`
/// `margin_forward`). Test: `entity_infer::tests::s0_reads_the_round_block_of_the_leaf`.
///
/// WELCHER ZUSTAND bewertet wird: das Brett NACH dem eigenen Abschluss, noch in
/// der Tiling-Phase, `current_player == pi`, VOR `EndTiling` (also vor der
/// Abrechnung unplatzierbarer Reihen und der Strafleiste) und, falls `pi`
/// zuerst legt, vor dem Tiling des Gegners. Derselbe Zustand, den der
/// Bestands-Stichentscheid bewertet (`TilingOutcome::final_state`). Warum das
/// fair ist: alle Kandidaten eines Entscheids teilen den Gegner-Teil des
/// Zustands (das Tiling des Gegners haengt nicht vom eigenen Abschluss ab,
/// beide Bretter sind getrennt), verglichen werden also nur Unterschiede des
/// eigenen Abschlusses. Die Abrechnung nach `EndTiling` ist deterministisch und
/// aus dem Brett ablesbar; ihren Preis muss der Wertkopf tragen (das ist Teil
/// dessen, was S0 pruefen soll).
///
/// BEWUSST `value[0]` und NICHT der Margin-Zusatzausgang `value_p` (seit
/// 2026-12-02 als zweiter Wert der `value`-Zeile gelesen, `net::value_p_of`):
/// S0 waehlt mit dem SUCHWERT, beim E[u]-Export also 0,5 + E[u]; nur der zweite
/// Wurzelwert `root_win_p` (`net_mcts::leaf_win_prob`) liest P(Sieg).
pub(crate) fn value_select_win_prob(net: &Net, final_state: &GameState, pi: usize) -> f64 {
    let feats = crate::features::features_for_net(net, final_state);
    let v = match net.eval(&feats) {
        Ok((_logits, value, _moon, _points)) => value.first().copied().unwrap_or(0.0) as f64,
        Err(_) => 0.0,
    };
    let wp = (v + 1.0) / 2.0;
    if final_state.current_player == pi { wp } else { 1.0 - wp }
}

/// Zaehler EINES S0-Entscheids (ein Tiling-Schritt der S0-Seite).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ValueSelectDecision {
    /// Zahl der verschiedenen Abschluesse (= Netz-Vorwaertspaesse).
    pub completions: u32,
    pub budget_exhausted: bool,
    pub cap_hit: bool,
    /// Der Bestand (`resolve_tiling_step_with_variant` mit denselben
    /// Seiten-Knoepfen) haette einen anderen ersten Schritt gespielt.
    pub deviates: bool,
    /// ... und S0s gewaehlter Abschluss ist vom Bestandsschritt aus NICHT mehr
    /// erreichbar (echte Abweichung im Ergebnis, nicht nur in der Reihenfolge).
    pub deviates_outcome: bool,
    /// Der gewaehlte Abschluss behaelt mindestens einen Chip, obwohl noch eine
    /// Reihe per Chips komplettierbar und platzierbar waere.
    pub holds_usable_chips: bool,
}

/// S0-Entscheid fuer den Tiling-Schritt von `pi` (Runde 1-4, Netzseite):
/// alle Abschluesse aufzaehlen (`tiling_solver::enumerate_tiling_completions`),
/// je Abschluss EIN Vorwaertspass ([`value_select_win_prob`]), Wahl des
/// hoechsten Werts, gespielt wird dessen ERSTER Schritt.
///
/// Warum nur der erste Schritt und nicht der ganze Abschluss: die Spielschleife
/// fragt je Tiling-Schritt neu an und haelt zwischen den Schritten keinen
/// Zustand. Die Neuplanung ist konsistent: der gewaehlte Abschluss ist vom
/// Folgezustand aus weiter erreichbar und bekommt denselben Wert (gleiches
/// Brett, gleiche Merkmale), das Maximum ueber die Teilmenge kann ihn also nur
/// bei Gleichstand (erster gefundener gewinnt) oder unter Budgetbruch
/// verlieren. Preis: die Aufzaehlung laeuft je Schritt erneut.
///
/// Ersetzt fuer Runde 1-4 ALLE Zweige von
/// `tiling_solver::best_first_step_exact_or_valued_envelope` (Spaltenbau- und
/// Vorzugs-Routing, Plattengewicht, Huelle, Netz-Stichentscheid). Der Bestand
/// wird nur zum Zaehlen der Abweichung mitgerechnet (`deviates`).
pub(crate) fn resolve_tiling_step_value_select(
    state: &GameState,
    pi: usize,
    net: &Net,
    envelope: &crate::envelope::EnvelopeTilingParams,
    variant: crate::mcts::HeuristicVariant,
    net_tiling_tiebreak: u32,
) -> (TilingStep, ValueSelectDecision) {
    let enumeration = crate::tiling_solver::enumerate_tiling_completions(state, pi);
    let mut diag = ValueSelectDecision {
        completions: enumeration.completions.len() as u32,
        budget_exhausted: enumeration.budget_exhausted,
        cap_hit: enumeration.cap_hit,
        ..Default::default()
    };
    let bestand = resolve_tiling_step_with_variant(state, pi, Some(net), envelope, variant, net_tiling_tiebreak);
    let evaluator = |s: &GameState| value_select_win_prob(net, s, pi);
    let Some((best, _value)) =
        crate::tiling_solver::select_completion_by_value(&enumeration.completions, &evaluator)
    else {
        // Leere Menge (nur unter Budgetbruch denkbar): Bestand spielen.
        return (bestand, diag);
    };
    let chosen = &enumeration.completions[best];
    let step = chosen.first_step.clone();
    let chosen_player = &chosen.final_state.players[pi];
    diag.holds_usable_chips = !chosen_player.bonus_chips.is_empty()
        && (0..chosen_player.pattern_lines.len()).any(|ri| {
            let row = &chosen_player.pattern_lines[ri];
            !row.tiles.is_empty()
                && !row.is_complete()
                && (ri as i32) >= chosen_player.tiled_max_row
                && crate::round_end::can_complete_row_with_chips(chosen_player, ri)
                && row.color.is_some_and(|c| crate::round_end::row_has_open_matching_slot(chosen_player, ri, c))
        });
    if step != bestand {
        diag.deviates = true;
        let chosen_key = crate::tiling_solver::completion_key(&chosen.final_state, pi);
        let reachable = match &bestand {
            TilingStep::End => crate::tiling_solver::completion_key(state, pi) == chosen_key,
            other => {
                let mut next = state.clone();
                let ok = match other {
                    TilingStep::Place(ta) => crate::round_end::execute_full_tiling(&mut next, pi, ta).is_ok(),
                    TilingStep::Chips { row, chips } => apply_bonus_chips_with(&mut next.players[pi], *row, chips),
                    TilingStep::End => unreachable!(),
                };
                ok && crate::tiling_solver::enumerate_tiling_completions(&next, pi)
                    .completions
                    .iter()
                    .any(|c| crate::tiling_solver::completion_key(&c.final_state, pi) == chosen_key)
            }
        };
        diag.deviates_outcome = !reachable;
    }
    (step, diag)
}

/// Je Partie und Brett gesammelte Tiling-Zaehler, nur gefuehrt, wenn eine Seite
/// `tiling_value_select` setzt (dann eine Logzeile `[tiling_s0]` je Partie,
/// sonst bleibt das Log bitgleich). Index `[runde - 1]`, Runde 1-5.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct TilingRoundStats {
    /// Punktzuwachs aus Platzierungen (Score-Differenz je `Place`-Schritt,
    /// inklusive Spezialfeld-Bonus, ohne Strafleiste).
    pub points: i32,
    /// Zahl der Chip-Schritte und der dabei eingesetzten Chips.
    pub chip_steps: u32,
    pub chips_spent: u32,
    /// Chips in der Hand beim `EndTiling` dieses Spielers (-1 = nicht erreicht).
    pub chips_held: i32,
    /// S0-Entscheide dieser Runde (nur S0-Seite) und ihre Zaehler.
    pub s0_decisions: u32,
    pub s0_completions_sum: u64,
    pub s0_completions_max: u32,
    pub s0_budget_exhausted: u32,
    pub s0_cap_hit: u32,
    pub s0_deviates: u32,
    pub s0_deviates_outcome: u32,
    pub s0_holds_usable_chips: u32,
}

/// Logzeile `[tiling_s0]` einer Partie (Format: je Brett `p<i>` die Flagge
/// `s0=0|1`, dann je Runde `r<n>:pts,chip_steps,chips_spent,chips_held,
/// dec,comp_sum,comp_max,budget,cap,dev,dev_outcome,hold`).
pub(crate) fn format_tiling_s0_line(flags: [bool; 2], stats: &[[TilingRoundStats; 5]; 2]) -> String {
    let side = |p: usize| -> String {
        let rounds: Vec<String> = (0..5)
            .map(|r| {
                let s = &stats[p][r];
                format!(
                    "r{}:{},{},{},{},{},{},{},{},{},{},{},{}",
                    r + 1,
                    s.points,
                    s.chip_steps,
                    s.chips_spent,
                    s.chips_held,
                    s.s0_decisions,
                    s.s0_completions_sum,
                    s.s0_completions_max,
                    s.s0_budget_exhausted,
                    s.s0_cap_hit,
                    s.s0_deviates,
                    s.s0_deviates_outcome,
                    s.s0_holds_usable_chips
                )
            })
            .collect();
        format!("p{p} s0={} {}", u8::from(flags[p]), rounds.join(" "))
    };
    format!("[tiling_s0] {} | {}", side(0), side(1))
}

/// Tiling-Zug per exaktem DFS-Solver (one-hot Policy auf den optimalen Schritt).
/// `net`: siehe `resolve_tiling_step` -- `None` fuer alle Heuristik-Pfade
/// (byte-identisch zum Vor-Task-#20-Verhalten), `Some(&Net)` nur fuer die
/// echten Netz-Spielpfade (`play_net_self_play_game`).
fn tiling_step<R: Rng + ?Sized>(
    game: &mut Game,
    net: Option<&Net>,
    rng: &mut R,
) -> Map<String, Value> {
    tiling_step_with(game, net, rng, &crate::envelope::EnvelopeTilingParams::OFF)
}

/// Wie [`tiling_step`], mit `W_TILE`/Profil der Seite (K3 (d)); der
/// Wrapper oben (0,0) bleibt fuer alle Heuristik-Pfade byte-identisch.
fn tiling_step_with<R: Rng + ?Sized>(
    game: &mut Game,
    net: Option<&Net>,
    rng: &mut R,
    envelope: &crate::envelope::EnvelopeTilingParams,
) -> Map<String, Value> {
    tiling_step_with_variant(
        game, net, rng, envelope, crate::mcts::HeuristicVariant::Hv1,
        crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT, false,
    )
}

/// Wie [`tiling_step_with`], mit ausdruecklicher Heuristik-Variante, dem
/// Stichentscheid-Knopf dieser Seite (par.16.10) und S0 (par.4i,
/// `tiling_value_select`: Runde 1-4 mit Netz per
/// [`resolve_tiling_step_value_select`], dessen Zaehler hier verworfen werden).
#[allow(clippy::too_many_arguments)]
fn tiling_step_with_variant<R: Rng + ?Sized>(
    game: &mut Game,
    net: Option<&Net>,
    rng: &mut R,
    envelope: &crate::envelope::EnvelopeTilingParams,
    variant: crate::mcts::HeuristicVariant,
    net_tiling_tiebreak: u32,
    tiling_value_select: bool,
) -> Map<String, Value> {
    let pi = game.state.current_player;
    let state_json = state_to_json(&game.state, true);
    let valid_actions = tiling_env_actions(&game.state, pi);
    let s0_net = net.filter(|_| tiling_value_select && (1..=4).contains(&game.state.round_number));
    let (step, s0_diag) = match s0_net {
        Some(n) => {
            let (step, d) =
                resolve_tiling_step_value_select(&game.state, pi, n, envelope, variant, net_tiling_tiebreak);
            (step, Some(d))
        }
        None => (resolve_tiling_step_with_variant(&game.state, pi, net, envelope, variant, net_tiling_tiebreak), None),
    };
    let tiling_choice = tiling_choice_field(&game.state.players[pi], &step, s0_diag.as_ref());

    let chosen_env: Value = match &step {
        TilingStep::Place(ta) => json!({
            "type": "tiling",
            "player": pi,
            "pattern_row": ta.pattern_row,
            "slot_row": ta.slot_row,
            "slot_col": ta.slot_col,
            "space_index": ta.space_index,
        }),
        TilingStep::Chips { row, .. } => {
            json!({ "type": "use_chips", "player": pi, "pattern_row": row })
        }
        TilingStep::End => json!({ "type": "end_tiling" }),
    };

    match &step {
        TilingStep::Place(ta) => {
            let _ = game.apply_single_tiling(pi, ta);
        }
        TilingStep::Chips { row, chips } => {
            apply_bonus_chips_with(&mut game.state.players[pi], *row, chips);
        }
        TilingStep::End => {
            let _ = game.apply_tiling(&TilingMove::EndTiling { player: pi }, rng);
        }
    }

    let mut m = Map::new();
    m.insert("state".into(), state_json);
    m.insert("policy".into(), json!([{ "action": chosen_env, "prob": 1.0 }]));
    m.insert("valid_actions".into(), Value::Array(valid_actions));
    m.insert("moon_order_target".into(), Value::Null);
    m.insert("player".into(), json!(pi));
    m.insert("tiling_choice".into(), tiling_choice);
    m
}

/// Record-Feld `tiling_choice` eines Tiling-Schritts (`PREREG_entity_g2_window.md`
/// par.7, Lehrmaterial fuer Netz-Tiling S1-S3, `PREREG_entity_search_generations.md`
/// par.4i). Additiv; die Zielzelle eines `Place`-Schritts (`pattern_row`,
/// `slot_row`, `slot_col`, `space_index`) steht schon in `policy[0].action`
/// und wird hier nicht verdoppelt. Inhalt:
///
/// * `chooser`: `"s0"`, wenn der S0-Waehler (`tiling_value_select`, Runde 1-4,
///   Netzseite) den Schritt bestimmt hat, sonst `"solver"` (Bestand:
///   `resolve_tiling_step_with_variant`, auch der S0-Rueckfall bei leerer
///   Abschlussmenge).
/// * `s0_completions`, `s0_holds_usable_chips`, `s0_budget_exhausted`,
///   `s0_cap_hit`: nur bei S0 (Zaehler aus [`ValueSelectDecision`]).
/// * `chips`: nur bei Chip-Schritten, je verbrauchtem Chip `chip_id`, `sig`
///   (Farb-Bitmaske, `round_end::chip_sig`) und `kind` (0..15,
///   `features::bonus_chip_kind_from_sig`, `null` ausserhalb des Raums).
///
/// `player` ist der Spieler VOR dem Schritt (die Chip-Indizes zeigen in
/// seine Hand vor dem Verbrauch).
fn tiling_choice_field(
    player: &crate::board::PlayerBoard,
    step: &TilingStep,
    s0: Option<&ValueSelectDecision>,
) -> Value {
    let mut f = Map::new();
    let s0_decided = s0.is_some_and(|d| d.completions > 0);
    f.insert("chooser".into(), json!(if s0_decided { "s0" } else { "solver" }));
    if let Some(d) = s0.filter(|_| s0_decided) {
        f.insert("s0_completions".into(), json!(d.completions));
        f.insert("s0_holds_usable_chips".into(), json!(d.holds_usable_chips));
        f.insert("s0_budget_exhausted".into(), json!(d.budget_exhausted));
        f.insert("s0_cap_hit".into(), json!(d.cap_hit));
    }
    if let TilingStep::Chips { chips, .. } = step {
        let list: Vec<Value> = chips
            .iter()
            .filter_map(|&i| player.bonus_chips.get(i))
            .map(|c| {
                let sig = crate::round_end::chip_sig(c);
                json!({
                    "chip_id": c.chip_id,
                    "sig": sig,
                    "kind": crate::features::bonus_chip_kind_from_sig(sig),
                })
            })
            .collect();
        f.insert("chips".into(), Value::Array(list));
    }
    Value::Object(f)
}

// ── Unified game loop (PREREG_unified_game_loop.md) ──────────────────────────
//
// EINE parametrisierte Schleife + Spieler-Abstraktion hinter den vier
// bisherigen Kopien (`play_one_game`, `play_net_game`, `play_net_vs_net_game`,
// `play_net_self_play_game`). Motivierende Fehlerklasse (Prereg §1): der
// Bauer-Vorzug war in zwei Kopien verdrahtet (einmal einseitig, einmal
// beidseitig) und im Produktionspfad zunaechst gar nicht -- Divergenz
// zwischen Kopien derselben Schleife ist die Grundeigenschaft von Kopien.
// Die oeffentlichen Einstiege bleiben duenne Wrapper (API-Kompatibilitaet zu
// py.rs/lib.rs und allen Tools). Abnahme: Golden-Records (Gate-B-Methodik)
// je Pfad bit-identisch -- jede Abweichung ist ein Refactor-Fehler, siehe
// Prereg §3 und das Abnahme-Protokoll dort.

/// Bauer-Vorzugskette (Provokation/Spaltenbau/Plattenbauer) -- die EINE
/// kanonische Reihenfolge fuer alle Vorzugs-Stellen. Bei unbesetzten
/// Knoepfen (`MOSAIC_SPALTENBAU`/`MOSAIC_PLATTENBAU` unset) liefern alle
/// drei Glieder `None` (dokumentiertes No-Op-Verhalten der Module selbst).
fn builder_drafting_preference(state: &GameState) -> Option<Action> {
    crate::provocation::preference_move(state)
        .or_else(|| crate::plate_builder::drafting_preference(state))
        .or_else(|| crate::plate_builder::dome_preference(state))
}

/// Nach-Korrektur fuer Seeding-Startzustaende (PREREG_start_position_seeding
/// par.3, Befund 2026-08-22): `json_to_state` rekonstruiert
/// `dome_tiles_placed_this_round` aus dem abgeleiteten `can_place_dome`-Bool
/// als 0 oder 2 -- bei einer bereits gelegten Kuppel (echter Zaehler 1)
/// UNTERTREIBT das, der geseedete Spieler darf eine Kuppel zu viel beginnen
/// und `execute_dome_move` reisst dann am Token-Verbrauch
/// (`use_player_token`, board.rs:366). Fix BEWUSST nur hier und nicht in
/// `json_to_state`: an dessen Bestandsverhalten haengen Paritaetssonde und
/// Frozen-Set-Messungen (Basislinien-Schutz). Wiederhergestellt wird die
/// Engine-Selbstspiel-Invariante tokens == gelegte Kuppeln (Peeks kommen im
/// Netz-Selbstspiel praktisch nicht vor, Review-Befund 3: 0 Peeks in 56
/// Partien; falls doch, ist die Korrektur konservativ-legal, nie zu locker).
///
/// ZWEITER Aufrufer (Kernbeweis-Diagnose, PREREG_agent_encapsulation.md
/// par.8e-Folge, 2026-08-24, empirisch belegt): `serialize::json_to_state_exact`
/// hat GENAU dieselbe Untertreibungs-Luecke -- an einer mitten in der
/// Stufe-2-Rotationswahl eingefrorenen Stellung (seed 910002, Runde 2,
/// Kachel 4 -> Slot (2,1), zweite Kuppel dieser Runde, tokens_used=1)
/// rekonstruiert sie `dome_tiles_placed_this_round=0` statt 1 -- die dadurch
/// im Suchbaum ILLEGAL verfuegbare dritte Kuppel-Platzierung derselben Runde
/// (dokumentierte Naeherungsgrenze, serialize.rs:597-606 Kategorie 3, "hoechstens
/// 1 Platzierung zu grosszuegig tiefer im Suchbaum") kippt die Rotationswahl
/// messbar (Rotation 90 statt 0 im WORKER-Pfad, waehrend der In-Process-Pfad
/// mit der korrekten Zwischenzahl 0 waehlt -- Kontrollexperiment: identischer
/// Zustand+Suchseed, NUR dieses eine Feld auf den `tokens_used`-abgeleiteten
/// Wert gepatcht, kippt `net_search_drafting_action` zurueck auf Rotation 0).
/// `pub(crate)` dafuer noetig (vorher modul-privat).
pub(crate) fn seed_state_fixup(st: &mut GameState) {
    for p in st.players.iter_mut() {
        if p.dome_tiles_placed_this_round == 0 {
            p.dome_tiles_placed_this_round =
                p.player_tokens_used.min(crate::board::DOME_TILES_PER_ROUND);
        }
    }
}

/// `MOSAIC_ASYM_VORZUG` -- Baustein 1, `PREREG_asymmetric_curriculum.md` par.3
/// (Arm S, "asymmetrisches Self-Play"). Default **0/aus** = Bestandsverhalten:
/// `play_net_self_play_game` gibt weiterhin BEIDEN Seiten `vorzug: true`
/// (par.2, `players: [player, player]`). Gesetzt (nicht leer und `!= "0"`,
/// gleiches Muster wie `stack_draw_research`): je Partie bekommt GENAU EINE
/// Seite den Bauer-Vorzug (`vorzug: true`), die andere `vorzug: false` --
/// Seitenwahl deterministisch aus dem Partie-Seed, siehe
/// [`asym_preference_side`]. `dome_preference` faehrt in derselben Kette mit
/// (par.4(1): NICHT getrennt schaltbar, das ist Absicht).
fn asym_preference_active() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        std::env::var("MOSAIC_ASYM_VORZUG")
            .map(|v| !v.is_empty() && v != "0")
            .unwrap_or(false)
    })
}

/// Deterministische Seitenwahl fuer `MOSAIC_ASYM_VORZUG`: welche Spielerseite
/// (0 oder 1) bekommt in DIESER Partie den Bauer-Vorzug. Reproduzierbar
/// (dieselbe Partie ergibt dieselbe Seite) und ueber viele Partien 50/50
/// verteilt (Ziel aus par.3).
///
/// Wiederverwendet den bereits GEPRUEFTEN SplitMix64-Finalizer aus
/// [`crate::net_mcts::game_weight_from_seed`] (net_mcts.rs:1164, Vorbild
/// laut Auftrag) statt einer zweiten Kopie derselben Mischung -- XOR mit
/// einem Distinguisher-Konstante VOR dem Mischen, damit die Seitenwahl NICHT
/// bit-fuer-bit mit einer gleichzeitig aktiven `MOSAIC_WERTUNG_STREUUNG_MAX`-
/// Ableitung DESSELBEN Partie-Seeds korreliert (beide Knoepfe koennten in
/// derselben Partie aktiv sein).
fn asym_preference_side(game_seed: u64) -> usize {
    const DISTINGUISHER: u64 = 0xA5A5_A5A5_A5A5_A5A5;
    let w = crate::net_mcts::game_weight_from_seed(game_seed ^ DISTINGUISHER, 1.0);
    if w < 0.5 {
        0
    } else {
        1
    }
}

// ── Klasse W: Wuerfel-Kuppelplatten (asymmetrisches Self-Play) ──────────────
//
// `PREREG_asymmetric_selfplay.md` par.2 (Klasse festgelegt 2026-10-01) und
// par.3a (Bau-Fragen F1-F9 entschieden 2026-10-03), Bauplan
// `evaluations/asymmetric_selfplay_build_plan.md` Abschnitt 4. Kurzform:
//
// * Eine Seite je Partie ist die Wuerfel-Seite ([`dome_dice_side`], Hash aus
//   dem Partie-Seed, der Partie-RNG bleibt unberuehrt).
// * WANN sie eine Platte legt, entscheidet weiter ihre normale Suche (F1).
//   Waehlt diese `ChooseDomeSlot` oder `DrawStackPeek` (F7: beide gleich) und
//   ist kein Teilzug offen, ersetzt [`apply_forced_dome_move`] die gespielte
//   Aktion: Quelle, Platte bzw. Stapeltiefe und Rotation wuerfelt
//   [`roll_dome_dice`], den PLATZ sucht eine eigene Suche mit
//   `MOSAIC_DOME_DICE_SIMS` Simulationen, deterministisch ohne Root-Noise (F6).
// * Der erzwungene Zug laeuft innerhalb EINER Schleifeniteration: kein Record
//   fuer seine Teilschritte, `move_number`/`round_move_index` unveraendert.
// * Alle Zufallszahlen kommen aus eigenen, aus dem Partie-Seed abgeleiteten
//   Stroemen (PREREG_search_rng_split.md), Zaehler = Index der erzwungenen
//   Platte in der Partie (Bauplan 4.4 Schritt 1).
// * Knopf AUS (Default) heisst: kein Getter-Ergebnis wird je gelesen ausser dem
//   Schalter selbst, kein Strom gebaut, kein Record-Feld geschrieben.

/// Strom der Seitenwahl (Bauplan 4.7). Eigener Wert je Verbraucher, Pruefung in
/// `dome_dice_distinguishers_are_unique`.
pub(crate) const DOME_DICE_SIDE_DISTINGUISHER: u64 = 0xD1CE_51DE_5EED_C0DE;
/// Strom des Wuerfels selbst (Quelle, Platte/Tiefe, Rotation, Rueckgabe-Muenze).
pub(crate) const DOME_DICE_SEED_DISTINGUISHER: u64 = 0xD1CE_D1CE_5EED_C0DE;
/// Strom der Platz- und Rueckgabesuchen des erzwungenen Zugs.
pub(crate) const DOME_DICE_SEARCH_SEED_DISTINGUISHER: u64 = 0xD1CE_5EA2_5EED_C0DE;

/// Quellenregel des Wuerfels (Nutzer 2026-10-03 nach den Sonden, Prereg par.5b:
/// *"mach die muenze fuer die platten wahl von [0-3] mit auslage 1, 2, 3 und
/// stapel"*): gleichverteilt ueber die belegten Auslageplaetze und die oberste
/// Stapelplatte (Tiefe 1, 1 Punkt). Tiefe Stapelziehungen streut bereits ein
/// anderer Knopf. Ersetzt die Muenze plus Tiefen-Obergrenzen R2 7 / R3 3
/// (par.2). Im Lauf-Manifest gemeldet (`engine_config_json` ->
/// `dome_dice_source_rule`).
pub(crate) const DOME_DICE_SOURCE_RULE: &str = "uniform_over_display_slots_and_stack_top";

/// Quellenregel bei `MOSAIC_DOME_DICE_PRIOR_TEMP > 0` (Prereg par.5d3 Punkt 2):
/// dieselben Optionen wie [`DOME_DICE_SOURCE_RULE`], gezogen nach
/// softmax(log prior / T) ueber die Plattenpriors des Netzes je Option
/// ([`tempered_source_weights`]). Im Manifest ueber [`dome_dice_source_rule`].
pub(crate) const DOME_DICE_SOURCE_RULE_PRIOR_TEMPERED: &str = "prior_tempered_over_display_slots_and_stack_top";

/// Untergrenze eines Plattenpriors vor dem Logarithmus (eine Option ohne
/// Prior-Masse bliebe sonst bei jeder Temperatur unziehbar).
pub(crate) const DOME_DICE_PRIOR_FLOOR: f64 = 1e-9;

/// Gueltige Quellenregel dieses Prozesses (Manifest `dome_dice_source_rule`).
pub(crate) fn dome_dice_source_rule() -> &'static str {
    if dome_dice_prior_temp() > 0.0 {
        DOME_DICE_SOURCE_RULE_PRIOR_TEMPERED
    } else {
        DOME_DICE_SOURCE_RULE
    }
}

/// Nicht-negative endliche Zahl mit Obergrenze `max`, sonst `None` (reine
/// Pruefung fuer `MOSAIC_DOME_DICE_PLACE_EPS` und `MOSAIC_DOME_DICE_PRIOR_TEMP`).
fn parse_nonneg_f64_upto(raw: &str, max: f64) -> Option<f64> {
    raw.trim().parse::<f64>().ok().filter(|v| v.is_finite() && (0.0..=max).contains(v))
}

/// Liest einen Zahlen-Knopf der Klasse W; ungesetzt oder leer = 0 (Bestand),
/// ungueltig -> 0 mit Warnung (die Aufrufer cachen per OnceLock).
fn read_dice_f64_env(name: &str, max: f64) -> f64 {
    match std::env::var(name) {
        Err(_) => 0.0,
        Ok(raw) if raw.trim().is_empty() => 0.0,
        Ok(raw) => parse_nonneg_f64_upto(&raw, max).unwrap_or_else(|| {
            eprintln!("WARNUNG: {name}={raw:?} ist keine Zahl in [0, {max}] -- 0 (Bestand) gilt.");
            0.0
        }),
    }
}

/// Prereg par.5d3 Punkt 1, `MOSAIC_DOME_DICE_PLACE_EPS` (Default 0 = Bestand):
/// Spielraum an Siegwahrscheinlichkeit der Platzwahl der Wuerfel-Seite. Bei
/// > 0 wird unter den besuchten Plaetzen mit `Q >= Q_best - eps`
/// ([`place_eps_candidates`]) gleichverteilt aus dem Wuerfelstrom gezogen.
pub(crate) fn dome_dice_place_eps() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_dice_f64_env("MOSAIC_DOME_DICE_PLACE_EPS", 1.0))
}

/// Prereg par.5d3 Punkt 2, `MOSAIC_DOME_DICE_PRIOR_TEMP` (Default 0 = Bestand,
/// Quelle gleichverteilt): Temperatur T der Quellenregel `prior_tempered`.
pub(crate) fn dome_dice_prior_temp() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_dice_f64_env("MOSAIC_DOME_DICE_PRIOR_TEMP", 1000.0))
}

/// Gewichte je Wuerfeloption bei Temperatur `temp` (par.5d3 Punkt 2), Reihenfolge
/// wie in [`roll_dome_dice`]: die belegten Auslageplaetze, dann (falls der
/// Stapel nicht leer ist) die oberste Stapelplatte. Prior je Option = Summe der
/// Priors aller Plattenaktionen dieser Platte (`ChooseDomeSlot` mit ihrer
/// `dome_tile_id`, ueber alle Plaetze und Rotationen) bzw. aller
/// `DrawStackPeek`; Gewicht = softmax(ln(max(prior, Untergrenze)) / T),
/// numerisch im Log-Raum. `None` bei `temp <= 0`, ohne Optionen oder ohne
/// endliche Gewichte (dann zieht der Wuerfel gleichverteilt).
pub(crate) fn tempered_source_weights(state: &GameState, plate_priors: &[(Action, f32)], temp: f64) -> Option<Vec<f64>> {
    if !(temp > 0.0) {
        return None;
    }
    let mut prior: Vec<f64> = state
        .dome_display
        .iter()
        .map(|t| {
            plate_priors
                .iter()
                .filter(|(a, _)| matches!(a, Action::ChooseDomeSlot(m) if m.dome_tile_id == t.tile_id))
                .map(|(_, p)| f64::from(*p))
                .sum()
        })
        .collect();
    if !state.dome_tile_pool.is_empty() {
        prior.push(
            plate_priors.iter().filter(|(a, _)| matches!(a, Action::DrawStackPeek)).map(|(_, p)| f64::from(*p)).sum(),
        );
    }
    tempered_weights(&prior, temp)
}

/// softmax(ln(max(p, Untergrenze)) / T) ueber `prior`, im Log-Raum (reine
/// Funktion, Kern von [`tempered_source_weights`]).
pub(crate) fn tempered_weights(prior: &[f64], temp: f64) -> Option<Vec<f64>> {
    if prior.is_empty() || !(temp > 0.0) {
        return None;
    }
    let logs: Vec<f64> = prior.iter().map(|p| p.max(DOME_DICE_PRIOR_FLOOR).ln() / temp).collect();
    let top = logs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if !top.is_finite() {
        return None;
    }
    let w: Vec<f64> = logs.iter().map(|l| (l - top).exp()).collect();
    let s: f64 = w.iter().sum();
    (s.is_finite() && s > 0.0).then(|| w.iter().map(|x| x / s).collect())
}

/// Ein Index nach normierten Gewichten, EINE Gleitkommazahl aus `rng`.
fn weighted_pick_normalized<R: Rng + ?Sized>(weights: &[f64], rng: &mut R) -> usize {
    let mut r: f64 = rng.random::<f64>();
    for (i, w) in weights.iter().enumerate() {
        if r < *w {
            return i;
        }
        r -= w;
    }
    weights.len().saturating_sub(1)
}

/// Prereg par.5d3 Punkt 1: Indizes (in `stats`) der besuchten Plaetze mit
/// `Q >= Q_best - eps`, `Q_best` = hoechstes Q unter den besuchten. `stats` =
/// (Aktion, Besuche, Q) der Platzsuche. Leer, wenn kein Platz besucht wurde.
pub(crate) fn place_eps_candidates(stats: &[(Action, u32, f64)], eps: f64) -> Vec<usize> {
    let best = stats.iter().filter(|(_, v, _)| *v > 0).map(|(_, _, q)| *q).fold(f64::NEG_INFINITY, f64::max);
    if !best.is_finite() {
        return Vec::new();
    }
    stats
        .iter()
        .enumerate()
        .filter(|(_, (_, v, q))| *v > 0 && *q >= best - eps)
        .map(|(i, _)| i)
        .collect()
}

/// Default von `MOSAIC_DOME_DICE_SIMS` (Prereg par.2 Punkt 4: 600 Sims).
pub(crate) const DOME_DICE_SIMS_DEFAULT: u32 = 600;

/// Default von `MOSAIC_DOME_DICE_LAST_ROUND` (Prereg par.5d): die letzte
/// Plattenrunde, also wuerfeln in ALLEN Plattenrunden 1..4 wie vor par.5d.
pub(crate) const DOME_DICE_LAST_ROUND_DEFAULT: u32 = crate::state::NUM_ROUNDS - 1;

/// Einheitliche Auswertung eines 0/1-Knopfs (Code-Review 2026-10-02 Befund
/// 21): getrimmt; `"1"` an, `"0"` aus, leer = `default`; alles andere ist
/// ungueltig (`None`). Vorher werteten die Knoepfe uneinheitlich aus (jeder
/// nicht-leere Wert ausser `"0"` schaltete ein, auch `"false"`; oder ohne Trim).
/// Die Werte, die Rezepte und Ketten setzen (`"1"`, `"0"`, ungesetzt), wirken
/// unveraendert.
pub(crate) fn parse_flag01(raw: &str, default: bool) -> Option<bool> {
    match raw.trim() {
        "1" => Some(true),
        "0" => Some(false),
        "" => Some(default),
        _ => None,
    }
}

/// Liest einen 0/1-Knopf ueber [`parse_flag01`]; ungesetzt = `default`, ein
/// ungueltiger Wert faellt LAUT (eine Zeile auf stderr) auf `default` zurueck,
/// Muster [`dome_dice_enabled`]. Die Aufrufer cachen per OnceLock, die Warnung
/// erscheint also einmal je Prozess.
pub(crate) fn read_flag01_env(name: &str, default: bool) -> bool {
    match std::env::var(name) {
        Err(_) => default,
        Ok(raw) => parse_flag01(&raw, default).unwrap_or_else(|| {
            eprintln!(
                "⚠️  {name}={raw:?} ist weder 0 noch 1 -- Default {} gilt.",
                u8::from(default)
            );
            default
        }),
    }
}

/// `MOSAIC_DOME_DICE` als reine Pruefung: `"1"` an, `"0"` oder leer aus,
/// alles andere ungueltig (`None`).
fn parse_dome_dice_flag(raw: &str) -> Option<bool> {
    match raw.trim() {
        "1" => Some(true),
        "0" | "" => Some(false),
        _ => None,
    }
}

/// Erzeugungsknopf `MOSAIC_DOME_DICE` (0/1, Default 0 = Bestand): schaltet die
/// Klasse W im Netz-Self-Play ein. Ungueltig -> AUS mit EINMALIGER Warnung
/// (OnceLock, Muster [`return_order_random_p`]).
pub(crate) fn dome_dice_enabled() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_DOME_DICE") {
        Err(_) => false,
        Ok(raw) => parse_dome_dice_flag(&raw).unwrap_or_else(|| {
            eprintln!("⚠️  MOSAIC_DOME_DICE={raw:?} ist weder 0 noch 1 -- Klasse W bleibt AUS.");
            false
        }),
    })
}

/// `MOSAIC_DOME_DICE_SIMS` als reine Pruefung: positive ganze Zahl, sonst `None`.
fn parse_dome_dice_sims(raw: &str) -> Option<u32> {
    raw.trim().parse::<u32>().ok().filter(|&n| n > 0)
}

/// Sim-Budget der Platzsuche der Wuerfel-Seite (Default 600). Ungueltig ->
/// Default mit EINMALIGER Warnung.
pub(crate) fn dome_dice_sims() -> u32 {
    static CELL: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_DOME_DICE_SIMS") {
        Err(_) => DOME_DICE_SIMS_DEFAULT,
        Ok(raw) => parse_dome_dice_sims(&raw).unwrap_or_else(|| {
            eprintln!(
                "⚠️  MOSAIC_DOME_DICE_SIMS={raw:?} ist keine positive ganze Zahl -- Default \
                 {DOME_DICE_SIMS_DEFAULT}."
            );
            DOME_DICE_SIMS_DEFAULT
        }),
    })
}

/// `MOSAIC_DOME_DICE_LAST_ROUND` als reine Pruefung: ganze Zahl 1..4 (die
/// Plattenrunden), sonst `None`.
fn parse_dome_dice_last_round(raw: &str) -> Option<u32> {
    raw.trim().parse::<u32>().ok().filter(|n| (1..=DOME_DICE_LAST_ROUND_DEFAULT).contains(n))
}

/// Eroeffnungs-Wuerfel (Prereg par.5d): letzte Runde, in der die Wuerfel-Seite
/// wuerfelt (Default 4 = alle Plattenrunden, Bestand). Ungueltig -> Default mit
/// EINMALIGER Warnung (Muster [`dome_dice_sims`]). Gelesen nur bei
/// `MOSAIC_DOME_DICE=1` (`play_net_self_play_game`); die Wirkung traegt danach
/// `SearchConfig::dome_dice_last_round`, Regel in [`in_dome_dice_phase`].
pub(crate) fn dome_dice_last_round() -> u32 {
    static CELL: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_DOME_DICE_LAST_ROUND") {
        Err(_) => DOME_DICE_LAST_ROUND_DEFAULT,
        Ok(raw) => parse_dome_dice_last_round(&raw).unwrap_or_else(|| {
            eprintln!(
                "⚠️  MOSAIC_DOME_DICE_LAST_ROUND={raw:?} ist keine ganze Zahl 1..{DOME_DICE_LAST_ROUND_DEFAULT} \
                 -- Default {DOME_DICE_LAST_ROUND_DEFAULT}."
            );
            DOME_DICE_LAST_ROUND_DEFAULT
        }),
    })
}

/// DIE Rundengrenze der Wuerfelphase (Prereg par.5d, Eroeffnungs-Wuerfel): liegt
/// Runde `round_number` in der Wuerfelphase einer W-Partie mit Grenze
/// `last_round`? `None` = keine Grenze (Default, alle Runden bis
/// [`DOME_DICE_LAST_ROUND_DEFAULT`]). Einzige Stelle der Regel; Verbraucher:
/// [`dome_dice_open_state`] (Ausloeser der echten Partie, Weg-C-Zusammenfassung
/// und ueber `net_mcts::dome_dice_chance_applies` die Plattenkante im Baum) und
/// das Record-Feld `dice_phase` ([`stamp_dome_dice_counters`]). Runde 5 hat keine
/// Plattenzuege; ob dort gewuerfelt werden kann, entscheidet zusaetzlich
/// `dome_dice_open_state`.
pub(crate) fn in_dome_dice_phase(round_number: u32, last_round: Option<u32>) -> bool {
    round_number <= last_round.unwrap_or(DOME_DICE_LAST_ROUND_DEFAULT)
}

/// Welche Seite (0/1) ist in DIESER Partie die Wuerfel-Seite (Bauplan 4.7):
/// Hash aus `game_seed ^ DOME_DICE_SIDE_DISTINGUISHER` ueber den bereits
/// genutzten SplitMix64-Finalizer (shaping.rs:344), Muster
/// [`asym_preference_side`]. Der Partie-RNG wird nicht beruehrt. Mit dem
/// Startspieler (Partie-RNG, `run_net_self_play`) ist die Seite NICHT per
/// Konstruktion balanciert; `dome_dice_side_balance` prueft die 2x2-Tafel.
pub(crate) fn dome_dice_side(game_seed: u64) -> usize {
    let w = crate::net_mcts::game_weight_from_seed(game_seed ^ DOME_DICE_SIDE_DISTINGUISHER, 1.0);
    usize::from(w >= 0.5)
}

/// Gewuerfelte Quelle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DiceRollSource {
    /// Diese offene Platte der Auslage.
    Display { tile_id: usize },
    /// `depth` Platten ziehen und die letzte behalten; `depth_max` ist die
    /// Obergrenze, aus der gewuerfelt wurde (Diagnose).
    Stack { depth: usize, depth_max: usize },
}

/// Ergebnis EINES Wuerfelwurfs (Bauplan 4.2), vollstaendig VOR jeder Suche.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DiceRoll {
    pub(crate) source: DiceRollSource,
    /// 0/90/180/270.
    pub(crate) rotation: u32,
    /// Knotentor an: vorab gewuerfelter Rueckgabekopf (F4), `None` = Suche.
    pub(crate) return_first: Option<usize>,
    /// Knotentor aus: gestreute volle Rueckgabe-Reihenfolge, `None` = Ziehreihenfolge.
    pub(crate) return_order: Option<Vec<usize>>,
}

/// Der Wuerfel als REINE Funktion von Zustand und Strom (Bauplan 4.2). Feste
/// Ziehreihenfolge: (1) Quelle (`random_range(0..optionen)`) gleichverteilt
/// ueber die belegten Auslageplaetze und, wenn der Stapel nicht leer ist, die
/// oberste Stapelplatte ([`DOME_DICE_SOURCE_RULE`]); ein leerer Auslageplatz
/// faellt weg, als wuerde ein Vierer-Wuerfel dort neu geworfen; (2) Rotation
/// (`random_range(0..4)`). Die Rueckgabe-Muenze (F4) faellt nur bei mindestens
/// [`RETURN_ORDER_MIN_REST`] Restplatten, mit Tiefe 1 also nie; sie bleibt fuer
/// den allgemeinen Stapelfall stehen.
///
/// Beide Quellen leer -> `None`; laut Bauplan Abschnitt 2 (HERLEITUNG) bei
/// offener Pflicht unerreichbar, [`apply_forced_dome_move`] macht daraus einen
/// Fehler (die Schleife bricht dann mit `panic!` ab, kein stiller Rueckfall).
///
/// `gate_on` = `extended_action_nodes` der Wuerfel-Seite: an -> Kopf als
/// Position (`ChooseReturnFirst`), aus -> volle Reihenfolge fuer
/// `ChooseDrawStackSlot` (Muster [`sample_random_return_order`]).
///
/// `source_weights` (par.5d3 Punkt 2, `prior_tempered`): `None` = Bestand,
/// gleichverteilt mit `random_range(0..optionen)`; `Some(w)` mit einem
/// normierten Gewicht je Option ([`tempered_source_weights`]) = Ziehung nach
/// diesen Gewichten mit EINER Gleitkommazahl. Passt die Laenge nicht, gilt der
/// Bestand (darf nicht vorkommen, `debug_assert`).
pub(crate) fn roll_dome_dice<R: Rng + ?Sized>(
    state: &GameState,
    gate_on: bool,
    return_p: f64,
    source_weights: Option<&[f64]>,
    rng: &mut R,
) -> Option<DiceRoll> {
    let display_n = state.dome_display.len();
    let options = display_n + usize::from(!state.dome_tile_pool.is_empty());
    if options == 0 {
        return None;
    }
    debug_assert!(source_weights.is_none_or(|w| w.len() == options), "Gewichte je Wuerfeloption");
    let pick = match source_weights {
        Some(w) if w.len() == options => weighted_pick_normalized(w, rng),
        _ => rng.random_range(0..options),
    };
    let source = if pick < display_n {
        DiceRollSource::Display { tile_id: state.dome_display[pick].tile_id }
    } else {
        DiceRollSource::Stack { depth: 1, depth_max: 1 }
    };
    let rotation = [0u32, 90, 180, 270][rng.random_range(0..4usize)];
    let mut return_first = None;
    let mut return_order = None;
    if let DiceRollSource::Stack { depth, .. } = source {
        // Rest in Ziehreihenfolge: die obersten `depth - 1` Platten (gezogen wird
        // mit `remove(0)`, game.rs:231; behalten wird die d-te).
        let rest: Vec<usize> = state.dome_tile_pool[..depth - 1].iter().map(|t| t.tile_id).collect();
        if return_p > 0.0 && rest.len() >= RETURN_ORDER_MIN_REST && return_order_round_allowed(state.round_number) {
            if gate_on {
                if rng.random::<f64>() < return_p {
                    let n = rest.len().min(RETURN_ORDER_MAX_PERMUTED);
                    return_first = Some(rng.random_range(0..n));
                }
            } else {
                return_order = sample_random_return_order(return_p, &rest, rng);
            }
        }
    }
    Some(DiceRoll { source, rotation, return_first, return_order })
}

/// Was der Wuerfel-Zug zum Spielen braucht (nur im Netz-Self-Play gebaut,
/// `play_net_self_play_game_with_dice`).
#[derive(Clone, Copy)]
pub(crate) struct DomeDiceConfig<'a> {
    /// Wuerfel-Seite dieser Partie ([`dome_dice_side`]).
    pub(crate) side: usize,
    pub(crate) net: &'a Net,
    /// Sims der Platzsuche (`MOSAIC_DOME_DICE_SIMS`).
    pub(crate) place_sims: u32,
    /// Sims der Rueckgabesuche, falls die Muenze NICHT gefallen ist: die
    /// Sockel-Sims der Partie (Bauplan 4.4 Schritt 6).
    pub(crate) return_sims: u32,
    pub(crate) c_puct: f64,
    /// Traegt auch die Rundengrenze der Wuerfelphase
    /// (`SearchConfig::dome_dice_last_round`, par.5d), siehe [`Self::last_round`].
    pub(crate) search_config: SearchConfig,
}

impl DomeDiceConfig<'_> {
    /// Rundengrenze der Wuerfelphase dieser Partie (par.5d). Bewusst aus der
    /// `SearchConfig` gelesen statt als eigenes Feld: Schleife und Baum sehen so
    /// dieselbe Zahl.
    pub(crate) fn last_round(&self) -> Option<u32> {
        self.search_config.dome_dice_last_round
    }
}

/// Ergebnis eines erzwungenen Plattenzugs (Diagnose und Record-Feld F9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ForcedDomeOutcome {
    pub(crate) round: u32,
    /// `true` = Stapel, `false` = Auslage.
    pub(crate) from_stack: bool,
    /// Verlangte Tiefe d (0 bei Auslage).
    pub(crate) depth: usize,
    pub(crate) depth_max: usize,
    /// Wie viele der gezogenen Positionen aus dem unbekannten Praefix, dem
    /// eigenen und fremden bekannten Block kamen (Stand VOR dem ersten Peek,
    /// state.rs:169-188).
    pub(crate) from_prefix: usize,
    pub(crate) from_own_block: usize,
    pub(crate) from_foreign_block: usize,
    /// Tatsaechlich bezahlte Punkte (Zahlung gedeckelt, board.rs `apply_paid_cost`).
    pub(crate) paid: i32,
    pub(crate) rotation: u32,
    /// Zahl der Wurzelkandidaten der Platzsuche (1 = keine Suche, E12).
    pub(crate) slots: usize,
    /// Rueckgabe: "none" (kein Knoten, keine Wahl), "random" (Muenze gefallen),
    /// "search" (Knoten per Suche), "single" (Knoten mit einem Kandidaten).
    pub(crate) return_mode: &'static str,
    /// par.3c: der Platzwahl-Record (Zustand unmittelbar vor der Platzwahl,
    /// Ziel der Platzsuche, `dice_place`/`dice_place_ids`), `None`, wenn es nur
    /// einen Platz gab (keine Suche, kein Entscheid). Die Schleife schiebt ihn
    /// hinter den Ausloeser-Record und stempelt `forced_domes_before`.
    pub(crate) place_record: Option<Map<String, Value>>,
}

impl ForcedDomeOutcome {
    /// Ein Tupel der `[dome_dice]`-Zeile (Bauplan 4.6).
    fn diag_tuple(&self) -> String {
        format!(
            "(r{},{},d={},max={},pre={},own={},foreign={},paid={},rot={},slots={},ret={})",
            self.round,
            if self.from_stack { "stack" } else { "display" },
            self.depth,
            self.depth_max,
            self.from_prefix,
            self.from_own_block,
            self.from_foreign_block,
            self.paid,
            self.rotation,
            self.slots,
            self.return_mode
        )
    }

    /// Record-Feld `dome_dice_cost` (F9): `[verlangte Tiefe, bezahlte Punkte]`.
    /// Bei Auslage-Quelle `[0, 0]` (ENTSCHEID beim Bau: das Feld steht nach
    /// JEDEM erzwungenen Zug, damit die Zahl der Felder gleich der Zahl der
    /// erzwungenen Platten ist und eine Auswertung nicht zwischen "Auslage" und
    /// "Feld fehlt" unterscheiden muss).
    fn cost_field(&self) -> Value {
        json!([self.depth, self.paid])
    }
}

/// Record-Felder der Klasse W, die je Record verschieden sind (Bauplan 4.6):
/// `forced_domes_before` immer, `dome_dice_cost` nur am ersten Record nach
/// einem erzwungenen Zug (`pending` wird dabei verbraucht). Aufgerufen nur bei
/// aktivem Knopf; `dome_dice_side` stempelt die Schleife am Partieende.
/// par.5d: `dice_phase` immer, `true` genau dann, wenn die Runde des
/// Record-Zustands `round_number` in der Wuerfelphase liegt
/// ([`in_dome_dice_phase`] mit der Grenze `last_round`).
fn stamp_dome_dice_counters(
    m: &mut Map<String, Value>,
    forced_before: u32,
    pending: &mut Option<Value>,
    round_number: u32,
    last_round: Option<u32>,
) {
    m.insert("forced_domes_before".into(), json!(forced_before));
    m.insert("dice_phase".into(), json!(in_dome_dice_phase(round_number, last_round)));
    if let Some(cost) = pending.take() {
        m.insert("dome_dice_cost".into(), cost);
    }
}

/// Herkunft der obersten `depth` Pool-Positionen aus Sicht von `player`, VOR dem
/// Ziehen: (Praefix, eigener Block, fremder Block). Gezogen wird erst das
/// unbekannte Praefix, dann der aelteste Block von oben (state.rs:178-188).
fn classify_drawn_positions(state: &GameState, player: usize, depth: usize) -> (usize, usize, usize) {
    let prefix = state.dome_pool_unknown_prefix_len();
    let (mut pre, mut own, mut foreign) = (0usize, 0usize, 0usize);
    for i in 0..depth {
        if i < prefix {
            pre += 1;
            continue;
        }
        let mut off = i - prefix;
        for b in &state.dome_pool_known_blocks {
            if off < b.len {
                if b.returner == player {
                    own += 1;
                } else {
                    foreign += 1;
                }
                break;
            }
            off -= b.len;
        }
    }
    (pre, own, foreign)
}

/// Ausgaben einer Suche des erzwungenen Zugs, die der Platzwahl-Record (par.3c)
/// braucht: Policy-Ziel, Wurzel-Q, completed-Q je Kandidat, Rueckfall-Flagge.
type DiceSearchTargets = (Vec<Value>, Option<f64>, Vec<f64>, bool, Option<f64>);

/// Eine Suche ueber `drafting_actions(state)` (schon vom Pin gefiltert),
/// deterministisch und ohne Root-Noise (F6). Bei nur einer Aktion keine Suche
/// (dritter Wert `None`). Sonst liefert sie die Ziele der Suche mit
/// ([`DiceSearchTargets`]); ob daraus ein Record wird, entscheidet der Aufrufer
/// (nur die Platzwahl schreibt einen, par.3c).
fn dice_search_choice(
    game: &Game,
    cfg: &DomeDiceConfig<'_>,
    sims: u32,
    seed: u64,
    move_number: u64,
) -> (Action, usize, Option<DiceSearchTargets>, Vec<(Action, u32, f64)>) {
    let actions = drafting_actions(&game.state);
    if actions.len() == 1 {
        return (actions[0].clone(), 1, None, Vec::new());
    }
    let mut rng = StdRng::seed_from_u64(seed);
    let _ = crate::net_mcts::take_last_root_win_p();
    // par.5d3 Punkt 1: derselbe Rumpf wie `net_drafting_policy_with_fallback_flag`
    // (gleiche Suche, gleicher RNG-Verbrauch), zusaetzlich die Wurzelstatistik
    // (Aktion, Besuche, Q) fuer das eps-Fenster der Platzwahl.
    let (chosen, policy, root_q, child_q, fallback, _kl, _gap, _disruptor, stats) = net_drafting_policy_with_stats(
        cfg.net,
        &game.state,
        &actions,
        sims,
        cfg.c_puct,
        &mut rng,
        false, // add_root_noise (F6)
        true,  // deterministic: argmax der Besuche, Gleichstand nach Q (F6)
        move_number,
        None,
        &cfg.search_config,
    );
    let root_win_p = crate::net_mcts::take_last_root_win_p();
    (chosen, actions.len(), Some((policy, root_q, child_q, fallback, root_win_p)), stats)
}

/// par.3c: der Platzwahl-Record der gewuerfelten Platte. `state` ist der
/// Zustand unmittelbar VOR der Platzwahl (Ziehungen ausgefuehrt, Pin gesetzt;
/// der Pin selbst steht nicht in `state_to_json`). `valid_actions` ist die
/// vom Pin gefilterte Liste, `dice_place_ids` dieselben Aktionen als
/// Policy-IDs (sortiert, eindeutig) -- die Maske im Training
/// (`corpus_dataset.py`, `restrict_mask_to_dice_place_ids`) laesst den
/// Policy-Verlust nur ueber diese IDs laufen. Felder sonst wie im
/// Drafting-Record der Schleife (`root_q`, `root_child_q`, Rueckfall-Flagge);
/// Wertziele stempelt die Schleife am Partieende wie bei jedem Record.
fn dice_place_record(state: &GameState, targets: &DiceSearchTargets) -> Map<String, Value> {
    let (policy, root_q, child_q, fallback, root_win_p) = targets;
    let actions = drafting_actions(state);
    let mut ids: Vec<usize> = actions.iter().map(|a| action_to_id_direct(state, a)).collect();
    ids.sort_unstable();
    ids.dedup();
    let mut m = Map::new();
    m.insert("state".into(), state_to_json(state, true));
    m.insert("policy".into(), Value::Array(policy.clone()));
    m.insert("valid_actions".into(), Value::Array(actions.iter().map(|a| action_to_env_dict(state, a)).collect()));
    m.insert("moon_order_target".into(), Value::Null);
    m.insert("player".into(), json!(state.current_player));
    if let Some(rq) = root_q {
        m.insert("root_q".into(), json!(rq));
    }
    if let Some(p) = root_win_p {
        m.insert("root_win_p".into(), json!(p));
    }
    if let Some(v) = root_child_q_field(child_q) {
        m.insert("root_child_q".into(), v);
    }
    // Rueckfall wie in `NetSelfPlayAgent::decide`: Ziel ungueltig plus Flagge.
    if *fallback {
        m.insert("policy_target_valid".into(), json!(false));
    }
    if let Some(v) = fallback_random_action_field(*fallback) {
        m.insert("fallback_random_action".into(), v);
    }
    m.insert("dice_place".into(), json!(true));
    m.insert("dice_place_ids".into(), json!(ids));
    m
}

/// Der erzwungene Plattenzug der Wuerfel-Seite (Bauplan 4.4), komplett
/// innerhalb EINER Schleifeniteration. Alle Teilzuege direkt ueber
/// `game.apply_drafting`, NICHT ueber `apply_chosen_action_with` (dessen
/// Peek-Zweig koennte den Sammelaufloeser starten, self_play.rs
/// `apply_chosen_action_with`). Schreibt selbst keinen Record (seit par.3c
/// liefert es den Platzwahl-Record in `ForcedDomeOutcome::place_record` an die
/// Schleife), beruehrt weder `move_number` noch den Partie-RNG; `move_number` geht nur an die Suche
/// (wirkungslos bei `deterministic = true`, siehe
/// `net_drafting_policy_with_fallback_flag`).
///
/// Vorbedingung (vom Aufrufer geprueft): die Wuerfel-Seite ist am Zug, Runde
/// 1..4, kein Teilzug offen, kein Pin gesetzt.
pub(crate) fn apply_forced_dome_move(
    game: &mut Game,
    cfg: &DomeDiceConfig<'_>,
    game_seed: u64,
    forced_index: u64,
    move_number: u64,
) -> Result<ForcedDomeOutcome, String> {
    let player = game.state.current_player;
    debug_assert_eq!(player, cfg.side);
    debug_assert!(game.state.dome_dice_pin.is_none());
    let round = game.state.round_number;
    let gate_on = game.state.extended_action_nodes[player];
    // (1) Wuerfeln aus dem eigenen Strom, Zaehler = Index der erzwungenen Platte.
    let mut dice_rng =
        StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(game_seed ^ DOME_DICE_SEED_DISTINGUISHER, forced_index));
    // par.5d3 Punkt 2: bei Temperatur > 0 die Plattenpriors EINES Forward-Passes
    // am Zustand (kein RNG-Zug); bei 0 (Default) wird nichts gerechnet.
    let prior_temp = dome_dice_prior_temp();
    let source_weights = if prior_temp > 0.0 {
        let priors = crate::net_mcts::dome_plate_priors(cfg.net, &game.state);
        tempered_source_weights(&game.state, &priors, prior_temp)
    } else {
        None
    };
    let roll = roll_dome_dice(&game.state, gate_on, return_order_random_p(), source_weights.as_deref(), &mut dice_rng)
        .ok_or_else(|| "Wuerfel: Auslage und Stapel leer bei offener Pflicht".to_string())?;
    // (2)-(4) Quelle ausfuehren, Pin mit Rotation und (falls gefallen)
    // Rueckgabe setzen -- derselbe Helfer wie im Zufallsknoten der Suche
    // (par.3b), damit Baum und echter Zug dieselben Teilzuege machen.
    let score_before = game.state.players[player].score;
    let (from_stack, depth, depth_max, (from_prefix, from_own_block, from_foreign_block)) = match roll.source {
        DiceRollSource::Display { .. } => (false, 0, 0, (0, 0, 0)),
        DiceRollSource::Stack { depth, depth_max } => {
            (true, depth, depth_max, classify_drawn_positions(&game.state, player, depth))
        }
    };
    apply_dice_roll(game, &roll)?;
    let paid = score_before - game.state.players[player].score;
    // (5) Platzsuche (eigener Strom, Zaehler 2k).
    let search_seed = |ctr: u64| {
        crate::net_mcts::derive_search_seed(game_seed ^ DOME_DICE_SEARCH_SEED_DISTINGUISHER, ctr)
    };
    let (mut place, slots, targets, place_stats) =
        dice_search_choice(game, cfg, cfg.place_sims, search_seed(forced_index * 2), move_number);
    debug_assert!(matches!(place, Action::ChooseDomeSlot(_) | Action::ChooseDrawStackSlot(_)));
    // par.5d3 Punkt 1: Platz aus dem eps-Fenster, gleichverteilt aus dem
    // WUERFELstrom (hinter dem Wurf). Bei eps 0 (Default) kein Zug, kein Feld.
    // Das Policy-Ziel des Platzwahl-Records bleibt die Suche.
    let place_eps = dome_dice_place_eps();
    let mut eps_pick: Option<usize> = None;
    if place_eps > 0.0 && slots > 1 {
        let cands = place_eps_candidates(&place_stats, place_eps);
        if !cands.is_empty() {
            let k = dice_rng.random_range(0..cands.len());
            place = place_stats[cands[k]].0.clone();
            eps_pick = Some(cands.len());
        }
    }
    // par.3c: Platzwahl-Record aus dem Zustand VOR der Platzwahl, nur bei einer
    // echten Suche (mehr als ein Platz).
    let place_record = targets.as_ref().map(|t| {
        let mut m = dice_place_record(&game.state, t);
        if let Some(n) = eps_pick {
            m.insert("dice_place_eps_pick".into(), json!(n));
        }
        m
    });
    game.apply_drafting(&place)?;
    // (6) Rueckgabeknoten, nur falls er sich oeffnet (game.rs `return_order_node_applies`).
    let return_mode = if game.state.pending_return_order.is_some() {
        if roll.return_first.is_some() {
            let (a, _, _, _) = dice_search_choice(game, cfg, cfg.return_sims, 0, move_number);
            game.apply_drafting(&a)?;
            "random"
        } else {
            let (a, n, _, _) =
                dice_search_choice(game, cfg, cfg.return_sims, search_seed(forced_index * 2 + 1), move_number);
            game.apply_drafting(&a)?;
            if n == 1 { "single" } else { "search" }
        }
    } else if roll.return_order.is_some() {
        "random"
    } else {
        "none"
    };
    // (7) Rotation: der Pin laesst genau eine Aktion zu; sie loescht ihn und
    // wechselt den Spieler (game.rs `ChooseDomeRotation`).
    game.apply_drafting(&Action::ChooseDomeRotation(roll.rotation))?;
    debug_assert!(game.state.dome_dice_pin.is_none());
    Ok(ForcedDomeOutcome {
        round,
        from_stack,
        depth,
        depth_max,
        from_prefix,
        from_own_block,
        from_foreign_block,
        paid,
        rotation: roll.rotation,
        slots,
        return_mode,
        place_record,
    })
}

/// Schritte (2)-(4) eines Wuerfelwurfs OHNE Suche (Bauplan 4.4): bei
/// Stapelquelle `depth` Ziehungen ueber `apply_drafting` (Kosten -1 je Peek wie
/// im echten Zug), dann den Pin mit Quelle, Rotation und (falls gefallen)
/// Rueckgabe setzen. Gemeinsamer Kern von [`apply_forced_dome_move`] (echter
/// Zug) und dem Zufallsknoten der Netz-Suche (`net_mcts::dice_chance_step`,
/// `PREREG_asymmetric_selfplay.md` par.3b). Vorbedingung wie dort: die
/// Wuerfel-Seite ist am Zug, kein Teilzug offen, kein Pin gesetzt.
pub(crate) fn apply_dice_roll(game: &mut Game, roll: &DiceRoll) -> Result<(), String> {
    let player = game.state.current_player;
    let source = match roll.source {
        DiceRollSource::Display { tile_id } => crate::moves::DomeDiceSource::Display { tile_id },
        DiceRollSource::Stack { depth, .. } => {
            for _ in 0..depth {
                game.apply_drafting(&Action::DrawStackPeek)?;
            }
            // K2 (Tor an): die Tiefe hat der Wuerfel festgelegt, also hier auch
            // aufhoeren. Bei Tor aus ist `can_stop_draw_stack` false (Bestand).
            if crate::game::can_stop_draw_stack(&game.state) {
                game.apply_drafting(&Action::StopDrawStack)?;
            }
            // Die d-te gezogene Platte (push-Reihenfolge, game.rs:233).
            let chosen_id = game
                .state
                .pending_stack_draw
                .get(depth.wrapping_sub(1))
                .ok_or_else(|| format!("Wuerfel: Tiefe {depth} ohne gezogene Platte"))?
                .tile_id;
            crate::moves::DomeDiceSource::Stack { chosen_id }
        }
    };
    game.state.dome_dice_pin = Some(crate::moves::DomeDicePin {
        player,
        source,
        rotation: roll.rotation,
        return_first: roll.return_first,
        return_order: roll.return_order.clone(),
    });
    Ok(())
}

/// Hoechstzahl erzwungener Schritte in [`apply_forced_pin_steps`]: ein
/// W-Plattenzug hat nach der Platzwahl hoechstens Rueckgabekopf und Rotation
/// (plus bei einem einzigen Platz die Platzwahl selbst), die Schranke ist reine
/// Absicherung gegen eine Endlosschleife.
const FORCED_PIN_STEPS_MAX: usize = 8;

/// par.3b1 (Nutzer-Entscheid 2026-10-03): erzwungene Ein-Aktions-Schritte
/// innerhalb eines festgenagelten W-Plattenzugs direkt anwenden. Solange der
/// Pin dem Spieler am Zug gehoert und `drafting_actions` genau EINE Aktion
/// anbietet (Platz bei einem einzigen freien Platz, gewuerfelter Rueckgabekopf,
/// Rotation), wird sie ueber `apply_drafting` angewandt -- Kosten,
/// Spielerwechsel und Pin-Loeschung passieren also genau dort, wo sie im
/// echten Zug passieren. Mehr als eine Aktion (eine echte Platz- oder
/// Rueckgabewahl) oder kein Pin: Halt. Rueckgabe: Zahl der angewandten Schritte.
/// Verbraucher ist die Suche (`net_mcts::apply_tree_action`), die damit fuer
/// diese Schritte weder Baumknoten noch Netzaufruf braucht.
pub(crate) fn apply_forced_pin_steps(game: &mut Game) -> Result<usize, String> {
    let mut applied = 0usize;
    while applied < FORCED_PIN_STEPS_MAX {
        let st = &game.state;
        let pinned_mover = st.dome_dice_pin.as_ref().is_some_and(|p| p.player == st.current_player);
        if !pinned_mover || st.phase != Phase::Drafting {
            break;
        }
        let actions = drafting_actions(st);
        if actions.len() != 1 {
            break;
        }
        game.apply_drafting(&actions[0])?;
        applied += 1;
    }
    Ok(applied)
}

/// Zustandsteil des Ausloesers (Bauplan 4.3): Runde 1..4 und in der
/// Wuerfelphase ([`in_dome_dice_phase`], par.5d), kein Teilzug offen, kein
/// Pin. Gemeinsam fuer [`dome_dice_triggers`] (echte Partie) und die
/// Zusammenfassung der Plattenaktionen im Suchbaum (`net_mcts`, par.3b), damit
/// Baum und Schleife denselben Knoten als Wuerfel-Entscheid erkennen.
/// `last_round = None` oder `Some(4)`: Bestand (alle Plattenrunden).
pub(crate) fn dome_dice_open_state(state: &GameState, last_round: Option<u32>) -> bool {
    (1..crate::state::NUM_ROUNDS).contains(&state.round_number)
        && in_dome_dice_phase(state.round_number, last_round)
        && state.pending_stack_draw.is_empty()
        && state.pending_dome_choice.is_none()
        && state.pending_return_order.is_none()
        && state.pending_moon_order.is_none()
        && state.dome_dice_pin.is_none()
}

/// Plattenaktion im Sinne der Klasse W (F7: Auslage und Stapel gleich).
pub(crate) fn is_dome_plate_action(a: &Action) -> bool {
    matches!(a, Action::ChooseDomeSlot(_) | Action::DrawStackPeek)
}

/// Loest der Entscheid `chosen` der Spielerseite `player` den Wuerfel aus
/// (Bauplan 4.3, F1/F7)? Reine Pruefung auf dem Zustand VOR dem Apply.
/// par.3b: waehlt die Suche an der Wurzel die Sammelkante "Platte legen",
/// liefert sie deren Stellvertreter-Aktion (eine echte Plattenaktion,
/// `net_mcts::build_untried_actions_dice`); sie loest hier aus wie jede
/// andere Plattenaktion. par.5d: nach der Wuerfelphase (`last_round`) loest
/// nichts mehr aus, der Plattenzug der W-Seite ist dann ein normaler Zug.
pub(crate) fn dome_dice_triggers(
    state: &GameState,
    side: usize,
    player: usize,
    chosen: &Action,
    last_round: Option<u32>,
) -> bool {
    player == side && is_dome_plate_action(chosen) && dome_dice_open_state(state, last_round)
}

/// Weg C unter Klasse W (par.3b Punkt 5): die Abweichung waehlt aus der
/// Kandidatenliste der Wurzel, und dort sind an einem Wuerfel-Knoten alle
/// Plattenaktionen EINE Kante. Liefert die zusammengefasste Liste (alle
/// Plattenaktionen durch die ERSTE ersetzt, an deren Stelle) und den
/// auszuschliessenden Suchzug in derselben Abbildung (war er eine Platte, faellt
/// damit "Platte legen" als Ganzes heraus, sonst kaeme die Abweichung auf
/// denselben Wuerfelzug hinaus). Ohne Plattenaktion: Liste und Suchzug
/// unveraendert.
fn collapse_plate_actions_for_deviation(actions: &[Action], search_action: &Action) -> (Vec<Action>, Action) {
    let Some(rep) = actions.iter().find(|a| is_dome_plate_action(a)).cloned() else {
        return (actions.to_vec(), search_action.clone());
    };
    let mut out: Vec<Action> = Vec::with_capacity(actions.len());
    for a in actions {
        if !is_dome_plate_action(a) {
            out.push(a.clone());
        } else if *a == rep {
            out.push(rep.clone());
        }
    }
    let exclude = if is_dome_plate_action(search_action) { rep } else { search_action.clone() };
    (out, exclude)
}

// ── Klasse S: Stoerer-Seite (asymmetrisches Self-Play) ───────────────────────
//
// `PREREG_asymmetric_selfplay.md` par.3 und par.3a (FS1-FS4), Bauplan
// `evaluations/asymmetric_selfplay_build_plan.md` 4.7-4.9 und 6.2. Kurzform:
//
// * Eine Seite je Partie ist der Stoerer ([`aggr_side_for`]): allein ein Hash
//   aus dem Partie-Seed, mit Klasse W zusammen die GEGENSEITE der
//   Wuerfel-Seite (4.9: `policy-dice-aggr` = W gegen S, keine zwei
//   unabhaengigen Muenzen).
// * Der Stoerer bekommt eine eigene Kopie der `SearchConfig` mit Seiten-Blend
//   ([`aggr_search_config`], `net_mcts::LeafBlend::Aggressor`); die G-Seite
//   spielt mit der unveraenderten Config (FS1). Startsetzung und Tiling bleiben
//   unvermischt (FS4: `search_start_placement` streift die Felder ab, die
//   `PlayerLoopConfig` der S-Seite bekommt die Basis-Config).
// * Records beider Seiten bleiben. Jeder Record einer S-Partie traegt
//   `aggr_side`, jeder Drafting-Record der S-Seite mit echter Suche
//   `own_q_gap` (FS3). Die eps-Schwelle wirkt erst im Training
//   (`engine/py/corpus_dataset.py`, `MOSAIC_AGGR_OWN_Q_EPS`).
// * Modus B (par.5c, `MOSAIC_AGGR_SIDE_EPS`): KEIN Blend am Blatt; die Suche
//   fuehrt Gegnerpunkte je Knoten mit, und an der Wurzel waehlt der Stoerer
//   unter den Halving-Ueberlebenden mit `Q_own >= Q_best - eps` den Zug mit den
//   wenigsten prognostizierten Gegnerpunkten
//   (`net_mcts::RootOwnStats::disruptor_pick`). Zusaetzliche Record-Felder
//   `aggr_opp_drop_pts` und `aggr_switched`.
// * Knopf AUS (Default): keine Seitenwahl, keine Config-Kopie, kein Feld.

/// Strom der Stoerer-Seitenwahl (Bauplan 4.7). Eigener Wert, Pruefung in
/// `dome_dice_distinguishers_are_unique`.
pub(crate) const AGGR_SIDE_DISTINGUISHER: u64 = 0xA661_51DE_5EED_C0DE;

/// Default von `MOSAIC_AGGR_SIDE_W`: FS2 (Nutzer 2026-10-03) "fest w = 0,1"
/// -- der gemessene Betriebspunkt aus `net_mcts::set_aggression_params`.
pub(crate) const AGGR_SIDE_W_DEFAULT: f64 = 0.1;

/// `MOSAIC_AGGR_SIDE` als reine Pruefung: `"1"` an, `"0"` oder leer aus,
/// alles andere ungueltig (`None`).
fn parse_aggr_side_flag(raw: &str) -> Option<bool> {
    match raw.trim() {
        "1" => Some(true),
        "0" | "" => Some(false),
        _ => None,
    }
}

/// Erzeugungsknopf `MOSAIC_AGGR_SIDE` (0/1, Default 0 = Bestand): schaltet
/// die Klasse S im Netz-Self-Play ein. Ungueltig -> AUS mit EINMALIGER
/// Warnung (OnceLock, Muster [`dome_dice_enabled`]).
pub(crate) fn aggr_side_enabled() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_AGGR_SIDE") {
        Err(_) => false,
        Ok(raw) => parse_aggr_side_flag(&raw).unwrap_or_else(|| {
            eprintln!("⚠️  MOSAIC_AGGR_SIDE={raw:?} ist weder 0 noch 1 -- Klasse S bleibt AUS.");
            false
        }),
    })
}

/// `MOSAIC_AGGR_SIDE_W` als reine Pruefung: endliche Zahl in [0, 1]
/// (Bereich wie `net_mcts::set_aggression_params`), sonst `None`.
fn parse_aggr_side_w(raw: &str) -> Option<f64> {
    raw.trim().parse::<f64>().ok().filter(|w| w.is_finite() && (0.0..=1.0).contains(w))
}

/// `MOSAIC_AGGR_SIDE_LAMBDA` als reine Pruefung: endliche Zahl in [0, 5]
/// (Bereich wie `net_mcts::set_aggression_params`), sonst `None`.
fn parse_aggr_side_lambda(raw: &str) -> Option<f64> {
    raw.trim().parse::<f64>().ok().filter(|l| l.is_finite() && (0.0..=5.0).contains(l))
}

/// Mischgewicht `w` des Stoerers. Ungesetzt -> [`AGGR_SIDE_W_DEFAULT`];
/// ungueltig -> `None` mit EINMALIGER Warnung -- `run_net_self_play` lehnt
/// den Lauf dann ab, statt einen falsch etikettierten Korpus zu erzeugen.
pub(crate) fn aggr_side_w() -> Option<f64> {
    static CELL: std::sync::OnceLock<Option<f64>> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_AGGR_SIDE_W") {
        Err(_) => Some(AGGR_SIDE_W_DEFAULT),
        Ok(raw) => {
            let v = parse_aggr_side_w(&raw);
            if v.is_none() {
                eprintln!("⚠️  MOSAIC_AGGR_SIDE_W={raw:?} ist keine Zahl in [0, 1].");
            }
            v
        }
    })
}

/// Gegnerpunkte-Abzug `lambda` des Stoerers. BEWUSST OHNE Default: der Wert
/// ist die Laufvariable des Pilots S4 (FS2, z. B. 0 / 0,5 / 1 / 2) und
/// noch nicht festgelegt -- eine eingebaute Zahl waere eine Konstante auf
/// einer Reihe, deren Punkte fehlen. Ungesetzt oder ungueltig -> `None`;
/// bei `MOSAIC_AGGR_SIDE=1` lehnt `run_net_self_play` dann ab.
pub(crate) fn aggr_side_lambda() -> Option<f64> {
    static CELL: std::sync::OnceLock<Option<f64>> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_AGGR_SIDE_LAMBDA") {
        Err(_) => None,
        Ok(raw) => {
            let v = parse_aggr_side_lambda(&raw);
            if v.is_none() {
                eprintln!("⚠️  MOSAIC_AGGR_SIDE_LAMBDA={raw:?} ist keine Zahl in [0, 5].");
            }
            v
        }
    })
}

/// `MOSAIC_AGGR_SIDE_EPS` als reine Pruefung: endliche Zahl in [0, 1] (ein
/// Budget an Siegwahrscheinlichkeit, `PREREG_asymmetric_selfplay.md` par.5c),
/// sonst `None`.
fn parse_aggr_side_eps(raw: &str) -> Option<f64> {
    raw.trim().parse::<f64>().ok().filter(|e| e.is_finite() && (0.0..=1.0).contains(e))
}

/// Budget `eps` des Stoerers in Modus B ("lexikografischer Stoerer an der
/// Wurzel", par.5c). BEWUSST OHNE Default (Laufvariable der Sonde S4b).
/// Ungesetzt -> `None` (dann Blend-Modus); ungueltig -> `None` mit EINMALIGER
/// Warnung, `aggr_side_params` lehnt dann ab (die Variable ist gesetzt).
pub(crate) fn aggr_side_eps() -> Option<f64> {
    static CELL: std::sync::OnceLock<Option<f64>> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_AGGR_SIDE_EPS") {
        Err(_) => None,
        Ok(raw) => {
            let v = parse_aggr_side_eps(&raw);
            if v.is_none() {
                eprintln!("⚠️  MOSAIC_AGGR_SIDE_EPS={raw:?} ist keine Zahl in [0, 1].");
            }
            v
        }
    })
}

/// Welcher Stoerer-Modus gilt laut Umgebung? `None` = Klasse S aus;
/// `"lexicographic_root"` = Modus B (`MOSAIC_AGGR_SIDE_EPS` gesetzt, par.5c);
/// `"leaf_blend"` = Blend am Blatt (par.3a). Fuers Lauf-Manifest
/// (`lib.rs::engine_config_json`, Feld `aggr_side_mode`); ob die Werte
/// gueltig sind, sagt [`aggr_side_params`].
pub(crate) fn aggr_side_mode() -> Option<&'static str> {
    if !aggr_side_enabled() {
        return None;
    }
    Some(if std::env::var_os("MOSAIC_AGGR_SIDE_EPS").is_some() { "lexicographic_root" } else { "leaf_blend" })
}

/// Werte des Stoerers einer Partie (aus den Knoepfen). `eps: Some` = Modus B
/// (par.5c, dann `w = lambda = 0`, am Blatt wird nicht gemischt); `None` =
/// Blend am Blatt (par.3a).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct AggrSideParams {
    pub(crate) w: f64,
    pub(crate) lambda: f64,
    pub(crate) eps: Option<f64>,
}

/// Ein Knopf, wie ihn [`resolve_aggr_side_params`] sieht: `set` = die
/// Variable steht in der Umgebung, `value` = ihr geprueftes Ergebnis (bei
/// `MOSAIC_AGGR_SIDE_W` ungesetzt der Default).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct AggrKnob {
    pub(crate) set: bool,
    pub(crate) value: Option<f64>,
}

/// Reiner Kern von [`aggr_side_params`] (ohne Umgebung, direkt testbar).
/// Ist `eps` gesetzt: Modus B; dann ist `lambda` VERBOTEN (par.5c: kein
/// lambda, kein w) und ein ausdruecklich gesetztes `w` ebenso; ein
/// ungueltiges `eps` ist ein Fehler. Ohne `eps`: Bestand (Blend, `lambda`
/// Pflicht).
pub(crate) fn resolve_aggr_side_params(
    enabled: bool,
    w: AggrKnob,
    lambda: AggrKnob,
    eps: AggrKnob,
) -> Result<Option<AggrSideParams>, String> {
    if !enabled {
        return Ok(None);
    }
    if eps.set {
        let e = eps.value.ok_or("MOSAIC_AGGR_SIDE_EPS ist ungueltig (erlaubt [0, 1], PREREG_asymmetric_selfplay.md par.5c)")?;
        if lambda.set {
            return Err("MOSAIC_AGGR_SIDE_EPS (Modus B, lexikografisch an der Wurzel) und MOSAIC_AGGR_SIDE_LAMBDA \
                        (Blend am Blatt) schliessen sich aus -- LAMBDA entfernen (par.5c)"
                .into());
        }
        if w.set {
            return Err("MOSAIC_AGGR_SIDE_EPS (Modus B) mischt nicht am Blatt -- ein gesetztes MOSAIC_AGGR_SIDE_W \
                        waere wirkungslos und ist darum verboten; W entfernen (par.5c)"
                .into());
        }
        return Ok(Some(AggrSideParams { w: 0.0, lambda: 0.0, eps: Some(e) }));
    }
    let w = w.value.ok_or("MOSAIC_AGGR_SIDE=1, aber MOSAIC_AGGR_SIDE_W ist ungueltig (erlaubt [0, 1])")?;
    let lambda = lambda.value.ok_or(
        "MOSAIC_AGGR_SIDE=1 verlangt MOSAIC_AGGR_SIDE_LAMBDA in [0, 5] (kein Default, Pilot S4 / FS2) \
         oder MOSAIC_AGGR_SIDE_EPS (Modus B, par.5c)",
    )?;
    Ok(Some(AggrSideParams { w, lambda, eps: None }))
}

/// Die Knoepfe zusammen gelesen: `Ok(None)` = Klasse S aus (Bestand),
/// `Ok(Some)` = an mit gueltigen Werten, `Err` = an, aber ein Wert fehlt, ist
/// ungueltig oder die Kombination ist verboten ([`resolve_aggr_side_params`]).
pub(crate) fn aggr_side_params() -> Result<Option<AggrSideParams>, String> {
    let knob = |name: &str, value: Option<f64>| AggrKnob { set: std::env::var_os(name).is_some(), value };
    resolve_aggr_side_params(
        aggr_side_enabled(),
        knob("MOSAIC_AGGR_SIDE_W", aggr_side_w()),
        knob("MOSAIC_AGGR_SIDE_LAMBDA", aggr_side_lambda()),
        knob("MOSAIC_AGGR_SIDE_EPS", aggr_side_eps()),
    )
}

/// Welche Seite (0/1) ist in DIESER Partie der Stoerer (Bauplan 4.7/4.9)?
/// Ohne Klasse W: Hash aus `game_seed ^ AGGR_SIDE_DISTINGUISHER`, Muster
/// [`dome_dice_side`]. Mit Klasse W (`dice_side = Some(d)`): `1 - d` -- in
/// `policy-dice-aggr` stehen sich W und S gegenueber, nie zwei unabhaengige
/// Muenzen. Der Partie-RNG wird nicht beruehrt.
pub(crate) fn aggr_side_for(game_seed: u64, dice_side: Option<usize>) -> usize {
    match dice_side {
        Some(d) => 1 - d,
        None => {
            let w = crate::net_mcts::game_weight_from_seed(game_seed ^ AGGR_SIDE_DISTINGUISHER, 1.0);
            usize::from(w >= 0.5)
        }
    }
}

/// Die `SearchConfig` der Stoerer-Seite: Kopie der Basis mit gesetztem
/// Seiten-Blend (FS1). Alle anderen Felder unveraendert. Modus B (par.5c,
/// `p.eps = Some`): `w = lambda = 0` (am Blatt kein Blend, die Suche ist die
/// normale Suche des Stoerers) plus `aggr_eps` fuer die Zugwahl an der Wurzel.
pub(crate) fn aggr_search_config(base: &SearchConfig, side: usize, p: AggrSideParams) -> SearchConfig {
    match p.eps {
        Some(eps) => SearchConfig {
            aggr_w: Some(0.0),
            aggr_lambda: Some(0.0),
            aggr_player: Some(side),
            aggr_eps: Some(eps),
            ..*base
        },
        None => SearchConfig {
            aggr_w: Some(p.w),
            aggr_lambda: Some(p.lambda),
            aggr_player: Some(side),
            aggr_eps: None,
            ..*base
        },
    }
}

/// Die Such-Konfigurationen EINER Netz-Self-Play-Partie (Klassen W und S):
/// erstens die Basis fuer alles ausser den Drafting-Agenten (Startsetzung,
/// Platz- und Rueckgabesuchen des erzwungenen Zugs), zweitens je Spieler die
/// des Drafting-Agenten. par.3b: mit Klasse W (`dice_side = Some(d)`) tragen
/// ALLE `dome_dice_side = Some(d)`, auch der Stoerer-Agent (Kopie der Basis).
/// par.5d: dazu ALLE `dome_dice_last_round = Some(dice_last_round)`, damit Baum
/// und Schleife dieselbe Rundengrenze sehen.
/// Ohne W und S: Basis und beide Agenten sind `base` unveraendert (Bestand).
pub(crate) fn side_search_configs(
    base: SearchConfig,
    dice_side: Option<usize>,
    dice_last_round: u32,
    aggr: Option<AggrSideParams>,
    aggr_side: Option<usize>,
) -> (SearchConfig, [SearchConfig; 2]) {
    let base = match dice_side {
        Some(d) => SearchConfig { dome_dice_side: Some(d), dome_dice_last_round: Some(dice_last_round), ..base },
        None => base,
    };
    let agent = |player: usize| match (aggr, aggr_side) {
        (Some(p), Some(s)) if s == player => aggr_search_config(&base, s, p),
        _ => base,
    };
    (base, [agent(0), agent(1)])
}

// ── Stichentscheid-Seite (PREREG_asymmetric_selfplay.md par.5e1 Frage 3) ─────
//
// Asymmetrisches Self-Play statt Arena (die Arena betritt den tau-Zweig nie,
// par.5e1 "GEAENDERT"): bei `MOSAIC_TAU_TIEBREAK_SIDE=1` spielt je Partie EINE
// Seite mit dem `tau_tiebreak_q`-Modus der Spec bzw. Umgebung, die andere mit
// Modus 0 (Bestand). Seite = Hash aus `game_seed` (Muster [`aggr_side_for`]);
// der Partie-RNG wird weder bei AUS noch bei AN beruehrt. Jeder Record einer
// solchen Partie traegt `tiebreak_side`. Knopf AUS (Default): keine Seitenwahl,
// keine Config-Aenderung, kein Feld. Nicht zusammen mit Klasse W, Klasse S oder
// Ausfluegen (`tiebreak_side_conflict`).

/// Strom der Stichentscheid-Seitenwahl. Eigener Wert, Pruefung in
/// `dome_dice_distinguishers_are_unique`.
pub(crate) const TIEBREAK_SIDE_DISTINGUISHER: u64 = 0x71E8_5EED_B4EA_C0DE;

/// Erzeugungsknopf `MOSAIC_TAU_TIEBREAK_SIDE` (0/1, Default 0 = Bestand).
/// Ungueltig -> AUS mit EINMALIGER Warnung (Parser wie `MOSAIC_AGGR_SIDE`).
pub(crate) fn tau_tiebreak_side_enabled() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_TAU_TIEBREAK_SIDE") {
        Err(_) => false,
        Ok(raw) => parse_aggr_side_flag(&raw).unwrap_or_else(|| {
            eprintln!("WARNUNG: MOSAIC_TAU_TIEBREAK_SIDE={raw:?} ist weder 0 noch 1 -- Seitenknopf bleibt AUS.");
            false
        }),
    })
}

/// Welche Seite (0/1) spielt in DIESER Partie mit dem Stichentscheid-Modus?
/// Hash aus `game_seed ^ TIEBREAK_SIDE_DISTINGUISHER`, 50:50 ueber die Seeds.
pub(crate) fn tiebreak_side_for(game_seed: u64) -> usize {
    let w = crate::net_mcts::game_weight_from_seed(game_seed ^ TIEBREAK_SIDE_DISTINGUISHER, 1.0);
    usize::from(w >= 0.5)
}

/// Seitenzuordnung des Stichentscheids (reine Funktion). `enabled = false`:
/// Identitaet (Bestand). `enabled = true`: der Modus kommt aus `base`
/// (Spec bzw. `MOSAIC_TAU_TIEBREAK_Q`); Basis und alle Agenten bekommen Modus
/// 0, nur der Agent der Seite `side` den Modus. `side = None` bei `enabled`
/// (kein Seitenwurf in dieser Partie) laesst beide Agenten auf 0.
pub(crate) fn tiebreak_side_configs(
    base: SearchConfig,
    agents: [SearchConfig; 2],
    enabled: bool,
    side: Option<usize>,
) -> (SearchConfig, [SearchConfig; 2]) {
    if !enabled {
        return (base, agents);
    }
    let mode = base.tau_tiebreak_q;
    let with = |c: SearchConfig, m: u8| SearchConfig { tau_tiebreak_q: m, ..c };
    let off = crate::net_mcts::TAU_TIEBREAK_Q_DEFAULT;
    let agent = |p: usize| with(agents[p], if side == Some(p) { mode } else { off });
    (with(base, off), [agent(0), agent(1)])
}

/// Verbotene Kombinationen des Seitenknopfs, VOR dem Lauf geprueft (reine
/// Funktion). `None` = in Ordnung. Ein Seitenlauf mit Modus 0 waere ein falsch
/// etikettierter Korpus (Feld da, kein Unterschied); W, S und Ausflug wuerden
/// den Vergleich der beiden Seiten konfundieren bzw. die Seite nicht erben.
pub(crate) fn tiebreak_side_conflict(
    enabled: bool,
    mode: u8,
    dome_dice: bool,
    aggr_side: bool,
    excursion: bool,
) -> Option<String> {
    if !enabled {
        return None;
    }
    if mode == crate::net_mcts::TAU_TIEBREAK_Q_DEFAULT {
        return Some(
            "MOSAIC_TAU_TIEBREAK_SIDE=1 verlangt einen Stichentscheid-Modus 1 oder 2 \
             (MOSAIC_TAU_TIEBREAK_Q bzw. Spec-Feld tau_tiebreak_q); mit 0 waeren beide Seiten gleich \
             (PREREG_asymmetric_selfplay.md par.5e1)"
                .into(),
        );
    }
    if dome_dice || aggr_side {
        return Some(
            "MOSAIC_TAU_TIEBREAK_SIDE=1 schliesst MOSAIC_DOME_DICE=1 und MOSAIC_AGGR_SIDE=1 aus: \
             par.5e1 misst G gegen G mit nur einem Unterschied"
                .into(),
        );
    }
    if excursion {
        return Some(
            "MOSAIC_TAU_TIEBREAK_SIDE=1 und MOSAIC_EXCURSION_PROB > 0 schliessen sich aus (wie F8): \
             ein Ausflug erbte die Seite nicht"
                .into(),
        );
    }
    None
}

// ── Exploiter-Gegner: zwei Netze je Partie (PREREG_asymmetric_selfplay.md par.7) ──
//
// Bei gesetztem `MOSAIC_OPPONENT_MODEL` spielt je Partie EINE Seite mit dem
// Gegner-Netz (E), die andere mit dem `--model`-Netz (G). Seite = Hash aus dem
// Partie-Seed (Muster [`tiebreak_side_for`]); der Partie-RNG wird weder bei AUS
// noch bei AN beruehrt (Bauplan evaluations/exploiter_build_plan.md D2). Jede
// Stelle, an der die Partie ein Netz befragt (Drafting-Suche inkl. Runde 5,
// Startsetzung, Tiling, Rueckgabe-Reihenfolge, Weg C, Bootstrap-Label), nimmt
// das Netz der Seite, um die es geht (Bauplan 2b). Jeder Record traegt
// `opponent_side` und `net_label`; `MOSAIC_RECORD_SIDES` waehlt, welche Seite
// Records schreibt. Knopf AUS (Default): kein zweites Netz, keine Seitenwahl,
// kein Feld, kein Filter.

/// Strom der Exploiter-Seitenwahl. Eigener Wert, Pruefung in
/// `dome_dice_distinguishers_are_unique`.
pub(crate) const OPPONENT_SIDE_DISTINGUISHER: u64 = 0x0E8F_101E_5EED_51DE;

/// Welche Seite eines Laufs schreibt Records (`MOSAIC_RECORD_SIDES`)?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RecordSides {
    /// Beide Seiten (Default, Bestand).
    Both,
    /// Nur die `--model`-Seite.
    Primary,
    /// Nur die Gegner-Netz-Seite.
    Opponent,
}

impl RecordSides {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            RecordSides::Both => "both",
            RecordSides::Primary => "primary",
            RecordSides::Opponent => "opponent",
        }
    }
}

/// Parser fuer `MOSAIC_RECORD_SIDES` (getrimmt, leer = `both`). Unbekannt ->
/// `None`; der Lauf lehnt dann ab ([`record_sides`]), statt still beide Seiten
/// zu schreiben.
pub(crate) fn parse_record_sides(raw: &str) -> Option<RecordSides> {
    match raw.trim() {
        "" | "both" => Some(RecordSides::Both),
        "primary" => Some(RecordSides::Primary),
        "opponent" => Some(RecordSides::Opponent),
        _ => None,
    }
}

/// `MOSAIC_RECORD_SIDES` (OnceLock, Variable VOR dem ersten Lesen setzen).
/// Ungesetzt = `both`; ungueltig = `Err` (run_net_self_play lehnt ab).
pub(crate) fn record_sides() -> Result<RecordSides, String> {
    static CELL: std::sync::OnceLock<Result<RecordSides, String>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| match std::env::var("MOSAIC_RECORD_SIDES") {
        Err(_) => Ok(RecordSides::Both),
        Ok(raw) => parse_record_sides(&raw).ok_or_else(|| {
            format!("MOSAIC_RECORD_SIDES={raw:?} ist weder both, primary noch opponent")
        }),
    })
    .clone()
}

/// `MOSAIC_OPPONENT_MODEL` (OnceLock): Pfad des Gegner-Netzes, leer oder
/// ungesetzt = `None` (Knopf aus, Bestand).
pub(crate) fn opponent_model_path() -> Option<String> {
    static CELL: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| {
        std::env::var("MOSAIC_OPPONENT_MODEL")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    })
    .clone()
}

/// Parser fuer `MOSAIC_OPPONENT_SIMS` (par.7c): leer = `None` (= `--sims`,
/// Bestand), sonst eine ganze Zahl >= 1; alles andere `Err`.
pub(crate) fn parse_opponent_sims(raw: &str) -> Result<Option<u32>, String> {
    let t = raw.trim();
    if t.is_empty() {
        return Ok(None);
    }
    match t.parse::<u32>() {
        Ok(n) if n >= 1 => Ok(Some(n)),
        _ => Err(format!("MOSAIC_OPPONENT_SIMS={raw:?} ist keine ganze Zahl >= 1")),
    }
}

/// `MOSAIC_OPPONENT_SIMS` (OnceLock): Sims ALLER Suchen der Gegner-Netz-Seite
/// (Drafting, Startsetzung; Runde 5 nach Spec ueber `r5_adjusted_base_sims`).
/// Ungesetzt/leer = `Ok(None)` = `--sims` (Bestand); ungueltig = `Err`
/// (run_net_self_play lehnt ab).
pub(crate) fn opponent_sims() -> Result<Option<u32>, String> {
    static CELL: std::sync::OnceLock<Result<Option<u32>, String>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| match std::env::var("MOSAIC_OPPONENT_SIMS") {
        Err(_) => Ok(None),
        Ok(raw) => parse_opponent_sims(&raw),
    })
    .clone()
}

/// Sims je Spielerindex (par.7c): ohne Gegner beide `base_sims`; mit Gegner die
/// Gegner-Seite `sims`, die andere `base_sims`. Reine Funktion.
pub(crate) fn side_sims(base_sims: u32, opponent: Option<(usize, u32)>) -> [u32; 2] {
    side_assign(base_sims, opponent)
}

/// Welche Seite (0/1) spielt in DIESER Partie das Gegner-Netz? Hash aus
/// `game_seed ^ OPPONENT_SIDE_DISTINGUISHER`, 50:50 ueber die Seeds.
pub(crate) fn opponent_side_for(game_seed: u64) -> usize {
    let w = crate::net_mcts::game_weight_from_seed(game_seed ^ OPPONENT_SIDE_DISTINGUISHER, 1.0);
    usize::from(w >= 0.5)
}

/// Netz (oder beliebiger Wert) je Spielerindex: ohne Gegner beide `primary`,
/// mit Gegner `(side, opp)` die Seite `side` mit `opp`. Generisch, damit die
/// Zuordnung ohne Netz testbar ist.
pub(crate) fn side_assign<T: Copy>(primary: T, opponent: Option<(usize, T)>) -> [T; 2] {
    let mut out = [primary, primary];
    if let Some((side, opp)) = opponent {
        out[side] = opp;
    }
    out
}

/// `net_label` eines Records von Spieler `player` bei Gegner-Seite `opponent_side`.
pub(crate) fn net_label_for(player: usize, opponent_side: usize) -> &'static str {
    if player == opponent_side {
        "opponent"
    } else {
        "primary"
    }
}

/// Bleibt ein Record von Spieler `player` unter dem Seitenfilter stehen?
pub(crate) fn record_keep(player: usize, opponent_side: usize, sides: RecordSides) -> bool {
    match sides {
        RecordSides::Both => true,
        RecordSides::Opponent => player == opponent_side,
        RecordSides::Primary => player != opponent_side,
    }
}

/// Seitenfilter auf die Records EINER Partie. Ein Record ohne `player` ist ein
/// Programmfehler (jeder Record-Typ schreibt das Feld) -> panic; der Watchdog
/// faengt das als Panic und verwirft die Partie gezaehlt, statt still einen
/// Record falscher Seite durchzulassen oder zu verlieren.
pub(crate) fn filter_record_sides(records: Vec<Value>, opponent_side: usize, sides: RecordSides) -> Vec<Value> {
    if sides == RecordSides::Both {
        return records;
    }
    records
        .into_iter()
        .filter(|r| {
            let player = r
                .get("player")
                .and_then(|p| p.as_u64())
                .unwrap_or_else(|| panic!("Record ohne `player` im Seitenfilter: {r}"));
            record_keep(player as usize, opponent_side, sides)
        })
        .collect()
}

/// Verbotene Kombinationen des Gegner-Netzes, VOR dem Lauf geprueft (reine
/// Funktion, Bauplan D5). `None` = in Ordnung.
pub(crate) fn opponent_conflict(
    opponent: bool,
    sides: RecordSides,
    opponent_sims_set: bool,
    dome_dice: bool,
    aggr_side: bool,
    tiebreak_side: bool,
    excursion: bool,
    record_rtv: bool,
) -> Option<String> {
    if !opponent {
        if opponent_sims_set {
            return Some(
                "MOSAIC_OPPONENT_SIMS verlangt MOSAIC_OPPONENT_MODEL (PREREG_asymmetric_selfplay.md par.7c)".into(),
            );
        }
        if sides != RecordSides::Both {
            return Some(format!(
                "MOSAIC_RECORD_SIDES={} verlangt MOSAIC_OPPONENT_MODEL: ohne Gegner-Netz gibt es keine \
                 Seiten zu filtern (PREREG_asymmetric_selfplay.md par.7)",
                sides.as_str()
            ));
        }
        return None;
    }
    if dome_dice || aggr_side || tiebreak_side {
        return Some(
            "MOSAIC_OPPONENT_MODEL schliesst MOSAIC_DOME_DICE=1, MOSAIC_AGGR_SIDE=1 und \
             MOSAIC_TAU_TIEBREAK_SIDE=1 aus: die Exploiter-Partie hat genau einen Unterschied, das Netz \
             (PREREG_asymmetric_selfplay.md par.7)"
                .into(),
        );
    }
    if excursion {
        return Some(
            "MOSAIC_OPPONENT_MODEL und MOSAIC_EXCURSION_PROB > 0 schliessen sich aus (wie F8): \
             ein Ausflug erbte die Seite nicht"
                .into(),
        );
    }
    if record_rtv {
        return Some(
            "MOSAIC_OPPONENT_MODEL und record_rtv schliessen sich aus: das rtv-Label ist nicht je Seite \
             gebaut (evaluations/exploiter_build_plan.md D5)"
                .into(),
        );
    }
    None
}

/// Gegner-Netz EINER Partie: Netz, Seite, Seitenfilter.
#[derive(Clone, Copy)]
pub(crate) struct OpponentConfig<'n> {
    pub net: &'n Net,
    pub side: usize,
    pub record_sides: RecordSides,
    /// par.7c: Sims der Gegner-Seite (Default = `base_sims`, Bestand).
    pub sims: u32,
}

// ── DAgger-Lehrer: Policy-Ziele eines zweiten Netzes (PREREG_entity_search_generations.md par.6) ──
//
// Bei gesetztem `MOSAIC_LABEL_MODEL` spielt der Schueler (`--model`, `--spec`,
// `--sims`) jede Partie unveraendert. An jeder Drafting-Entscheidung, fuer die
// das Self-Play einen Policy-Record schreibt (inkl. Stapelzug-Teilschritte,
// Mond- und Rueckgabeknoten), sucht ZUSAETZLICH der Lehrer auf dem exakten
// Partiezustand, mit seiner eigenen `SearchConfig`, seinen Sims und seinem
// K2-Tor; der Record traegt dann Lehrer-Policy, Lehrer-`root_q` und
// Lehrer-`root_child_q` und das Feld `label_source: "teacher"`. Wertziele
// (Partieausgang, Bootstrap-Label) bleiben die der Schueler-Partie, Tiling
// bleibt unveraendert (`label_source: "student"`). Die gesuchte Startsetzung
// (`start_by_search`) bekommt ebenso das Lehrer-Ziel.
//
// Die Lehrer-Suche zieht aus einem EIGENEN Strom
// (`derive_search_seed(game_seed ^ TEACHER_SEED_DISTINGUISHER, move_number)`),
// der Partie- und der Such-RNG des Schuelers werden nie beruehrt; die
// thread-lokalen Such-Diagnosezaehler (sie landen im Partie-Log) werden um die
// Lehrer-Suche herum gesichert und zurueckgesetzt
// (`net_mcts::with_search_diagnostics_isolated`). Damit ist der Zugverlauf mit
// Lehrer byte-gleich dem ohne (Test `dagger_teacher_tests`). Die
// Determinisierung der Lehrer-Suche ist dieselbe wie die jeder Suche: aus der
// Sicht des Ziehenden (K8), keine eigene Mischstelle.
//
// Knopf AUS (Default): kein zweites Netz, kein Feld, keine Suche.

/// Strom der Lehrer-Suche. Eigener Wert, Pruefung in
/// `teacher_seed_distinguisher_is_unique`.
pub(crate) const TEACHER_SEED_DISTINGUISHER: u64 = 0x7EAC_4E25_5EED_C0DE;

/// `MOSAIC_LABEL_MODEL` (OnceLock): ONNX des Lehrers, leer/ungesetzt = aus.
pub(crate) fn teacher_model_path() -> Option<String> {
    static CELL: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| {
        std::env::var("MOSAIC_LABEL_MODEL").ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
    })
    .clone()
}

/// `MOSAIC_LABEL_SPEC` (OnceLock): Such-Spec des Lehrers, leer/ungesetzt =
/// `SearchConfig::from_env()` (dieselbe Regel wie `--spec` ohne Wert).
pub(crate) fn teacher_spec_path() -> Option<String> {
    static CELL: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| {
        std::env::var("MOSAIC_LABEL_SPEC").ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
    })
    .clone()
}

/// `MOSAIC_LABEL_SIMS` (OnceLock): Sims der Lehrer-Suchen, leer = `--sims`;
/// ungueltig = `Err` (Parser wie `MOSAIC_OPPONENT_SIMS`).
pub(crate) fn teacher_sims() -> Result<Option<u32>, String> {
    static CELL: std::sync::OnceLock<Result<Option<u32>, String>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| match std::env::var("MOSAIC_LABEL_SIMS") {
        Err(_) => Ok(None),
        Ok(raw) => parse_opponent_sims(&raw).map_err(|e| e.replace("MOSAIC_OPPONENT_SIMS", "MOSAIC_LABEL_SIMS")),
    })
    .clone()
}

// ── DAgger: Lehrer-Labels NACH den Partien (par.10.15) ──────────────────────
//
// `PREREG_entity_search_generations.md` par.10.15: im DAgger-Lauf liegen zwei
// Gewichtssaetze im Prozess (g1 rund 9 MB, Tessa rund 11,5 MB f32), und jeder
// Partie-Faden wechselt zwischen Schueler- und Lehrer-Suche. Gemessen ist ein
// Netzaufruf dabei je Netz rund 2,4-mal so teuer wie allein (10 Faeden); mit
// demselben Netz zweimal geladen ebenfalls, also kein Netz-, sondern ein
// Speicherbefund (HERLEITUNG: zwei Gewichtssaetze passen nicht gemeinsam in
// den L3 eines CCX, 16 MB beim Ryzen 5 3600X). Abhilfe ohne Zugaenderung: die
// Lehrer-Suchen werden waehrend der Partie nur VORGEMERKT (exakter Zustand
// geklont) und nach ALLEN Partien des Aufrufs gesammelt ausgefuehrt, so dass in
// jeder Phase nur ein Gewichtssatz heiss ist. Der Lehrer zieht aus einem eigenen,
// aus Partie-Seed und Halbzug abgeleiteten Strom und spielt keinen Zug; sein
// Ergebnis haengt also nicht davon ab, WANN er sucht (Abnahme: Records bytegleich
// mit und ohne Knopf).

/// `MOSAIC_LABEL_DEFERRED=1` (OnceLock): Lehrer-Labels gesammelt nach den
/// Partien statt im Partie-Faden. Default AUS (Bestand). Nur mit
/// `MOSAIC_LABEL_MODEL` wirksam.
pub(crate) fn teacher_deferred_enabled() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| matches!(std::env::var("MOSAIC_LABEL_DEFERRED").ok().as_deref().map(str::trim), Some("1")))
}

thread_local! {
    /// Test-Override fuer [`record_played_action_enabled`], thread-lokal (Muster
    /// `net_mcts::ROOT_CHILD_Q_OVERRIDE`): ein Test darf den prozessweit
    /// gecachten Env-Wert nicht fuer parallel laufende Tests festlegen.
    static RECORD_PLAYED_ACTION_OVERRIDE: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// `MOSAIC_RECORD_PLAYED_ACTION=1` (`PREREG_entity_g2_window.md` par.4c,
/// Zugvergleich Tessa @100 gegen @400, `tools/probes/swarm_move_agreement.py`):
/// zwei additive Record-Felder am Drafting-Record der Spielschleife,
/// `played_action` (die tatsaechlich angewandte Aktion, env-dict des
/// Vor-Zustands) und `teacher_action` (die Aktion, die die Lehrer-Suche
/// gespielt haette; nur auf Records mit Lehrer-Ziel). Nur `=1` schaltet ein;
/// Default AUS, dann sind die Records byte-identisch zum Bestand. Weder Zug
/// noch Ziel noch RNG-Verbrauch haengen am Knopf (reines Mitschreiben).
pub(crate) fn record_played_action_enabled() -> bool {
    RECORD_PLAYED_ACTION_OVERRIDE.with(|c| c.get()).unwrap_or_else(record_played_action_enabled_env)
}

fn record_played_action_enabled_env() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        matches!(std::env::var("MOSAIC_RECORD_PLAYED_ACTION").ok().as_deref().map(str::trim), Some("1"))
    })
}

#[cfg(test)]
pub(crate) fn set_record_played_action_override_for_test(v: Option<bool>) {
    RECORD_PLAYED_ACTION_OVERRIDE.with(|c| c.set(v));
}

/// Record-Feld `played_action`: `Some(env-dict)` nur bei aktivem Knopf
/// ([`record_played_action_enabled`]), sonst `None` (Bestand ohne Feld, und
/// `action_to_env_dict` wird gar nicht erst aufgerufen).
fn played_action_field(state: &GameState, a: &Action) -> Option<Value> {
    if record_played_action_enabled() {
        Some(action_to_env_dict(state, a))
    } else {
        None
    }
}

/// Vorgemerkte Lehrer-Suche einer Partie (exakter Zustand VOR dem Zug).
#[derive(Clone)]
pub(crate) enum TeacherJob {
    Drafting { state: GameState, actions: Vec<Action>, move_number: u64 },
    Start { state: GameState, pi: usize },
}

/// Ergebnis einer vorgemerkten Lehrer-Suche.
pub(crate) enum TeacherResolution {
    Drafting(TeacherLabel),
    /// `Some((policy, valid_actions))`, `None` = Lehrer setzt nicht per Suche.
    Start(Option<(Value, Value)>),
}

/// Platzhalter-Feld am Record: Index der vorgemerkten Lehrer-Suche in der
/// Liste dieser Partie. Wird beim Einsetzen des Labels entfernt.
pub(crate) const TEACHER_JOB_KEY: &str = "__teacher_job";

thread_local! {
    /// `Some`, solange im Partie-Faden vorgemerkt wird (DAgger, Knopf an).
    static DEFERRED_TEACHER_JOBS: std::cell::RefCell<Option<Vec<TeacherJob>>> =
        const { std::cell::RefCell::new(None) };
}

/// Merkt eine Lehrer-Suche vor, falls in diesem Faden vorgemerkt wird;
/// Rueckgabe = Index in der Partie-Liste, `None` = sofort suchen (Bestand).
fn defer_teacher_job(make: impl FnOnce() -> TeacherJob) -> Option<usize> {
    DEFERRED_TEACHER_JOBS.with(|c| {
        let mut c = c.borrow_mut();
        c.as_mut().map(|v| {
            v.push(make());
            v.len() - 1
        })
    })
}

/// Fuehrt eine vorgemerkte Lehrer-Suche aus (dieselben Funktionen wie im
/// Partie-Faden, derselbe Strom aus `game_seed`).
pub(crate) fn resolve_teacher_job(t: &TeacherConfig<'_>, job: &TeacherJob, game_seed: u64) -> TeacherResolution {
    match job {
        TeacherJob::Drafting { state, actions, move_number } => {
            TeacherResolution::Drafting(teacher_drafting_label(t, state, actions, game_seed, *move_number))
        }
        TeacherJob::Start { state, pi } => {
            let tp = StartSearchParams::for_net(
                Some(t.net),
                t.sims,
                &t.search_config,
                t.add_root_noise,
                game_seed ^ TEACHER_SEED_DISTINGUISHER,
            );
            let res = tp.and_then(|tp| {
                crate::net_mcts::with_search_diagnostics_isolated(|| search_start_placement_isolated(&tp, state, *pi))
            });
            TeacherResolution::Start(res.as_ref().map(start_search_label_json))
        }
    }
}

/// Setzt das Ergebnis in den Record mit dem Platzhalter ein (wie im Partie-Faden).
pub(crate) fn apply_teacher_resolution(m: &mut Map<String, Value>, res: TeacherResolution) {
    m.remove(TEACHER_JOB_KEY);
    match res {
        TeacherResolution::Drafting(label) => apply_teacher_label(m, label),
        TeacherResolution::Start(Some((policy, valid))) => {
            m.insert("policy".into(), policy);
            m.insert("valid_actions".into(), valid);
            m.insert("label_source".into(), json!("teacher"));
        }
        TeacherResolution::Start(None) => {}
    }
}

/// Verbotene Kombinationen des Lehrers, VOR dem Lauf geprueft (reine
/// Funktion). Begruendung je Zeile: Gegner-Netz (wessen Records labelt der
/// Lehrer?), Wuerfel (erzwungene Platzwahl-Records ohne Suche des Agenten),
/// Stoerer (Policy-Ziel der Stoerer-Seite ist kein Lehrer-Ziel), Ausflug (eigene
/// Partie, eigener Seed; nicht gebaut), PCR (Muenzwurf des Schuelers markiert
/// das Ziel, nicht das des Lehrers). `None` = in Ordnung.
pub(crate) fn teacher_conflict(
    teacher: bool,
    spec_set: bool,
    sims_set: bool,
    opponent: bool,
    dome_dice: bool,
    aggr_side: bool,
    excursion: bool,
    pcr: bool,
) -> Option<String> {
    if !teacher {
        if spec_set || sims_set {
            return Some("MOSAIC_LABEL_SPEC/MOSAIC_LABEL_SIMS verlangen MOSAIC_LABEL_MODEL (DAgger-Lehrer)".into());
        }
        return None;
    }
    if opponent {
        return Some("MOSAIC_LABEL_MODEL und MOSAIC_OPPONENT_MODEL schliessen sich aus".into());
    }
    if dome_dice || aggr_side {
        return Some("MOSAIC_LABEL_MODEL schliesst MOSAIC_DOME_DICE=1 und MOSAIC_AGGR_SIDE=1 aus".into());
    }
    if excursion {
        return Some("MOSAIC_LABEL_MODEL und MOSAIC_EXCURSION_PROB > 0 schliessen sich aus (Ausflug nicht gebaut)".into());
    }
    if pcr {
        return Some("MOSAIC_LABEL_MODEL und PCR (pcr_full_prob) schliessen sich aus".into());
    }
    None
}

/// Passt der Aktionsraum des Lehrers zu dem des Schuelers? Der Record-Zustand
/// entsteht in der Schueler-Partie; Zusatzknoten und K2-Tor haengen an der
/// Netzbreite (`net_supports_extended_action_nodes`/`_stack_stop_node`). Ein
/// Lehrer mit anderem Tor saehe an Stapel-, Mond- und Rueckgabestellen andere
/// legale Aktionen als der Record, sein Ziel liesse sich nicht abbilden.
/// Tessa (414, virtuelles Stop-Logit) und ein 415er-Netz haben dasselbe Tor.
pub(crate) fn teacher_width_conflict(student: &Net, teacher: &Net) -> Option<String> {
    let s = (
        crate::net_mcts::net_supports_extended_action_nodes(student),
        crate::net_mcts::net_supports_stack_stop_node(student),
    );
    let t = (
        crate::net_mcts::net_supports_extended_action_nodes(teacher),
        crate::net_mcts::net_supports_stack_stop_node(teacher),
    );
    (s != t).then(|| {
        format!(
            "DAgger-Lehrer passt nicht zum Schueler: Zusatzknoten/K2-Tor Schueler {s:?}, Lehrer {t:?} \
             (Policy-Breiten {:?} / {:?})",
            student.policy_width(),
            teacher.policy_width()
        )
    })
}

/// Lehrer EINER Partie: Netz, Sims, eigene Suchkonfiguration und die
/// Wurzel-Knoepfe des Laufs (Rauschen/deterministisch wie beim Schueler, damit
/// das Ziel unter demselben Erzeugungsregime entsteht wie ein normales Ziel).
#[derive(Clone, Copy)]
pub(crate) struct TeacherConfig<'n> {
    pub net: &'n Net,
    pub sims: u32,
    pub search_config: SearchConfig,
    pub c_puct: f64,
    pub add_root_noise: bool,
    pub deterministic: bool,
}

/// Lehrer-Ziel einer Drafting-Entscheidung.
#[derive(Debug, Clone)]
pub(crate) struct TeacherLabel {
    pub policy: Vec<Value>,
    pub root_q: Option<f64>,
    /// Zweiter Wurzelwert des Lehrers (`root_win_p`, siehe
    /// `net_mcts::take_last_root_win_p`).
    pub root_win_p: Option<f64>,
    pub root_child_q: Vec<f64>,
    /// Such-Rueckfall des Lehrers (Ziel = Eins auf Zufallszug).
    pub fallback: bool,
    /// Die Aktion, die die Lehrer-Suche gespielt haette (erster Rueckgabewert
    /// von `net_drafting_policy_with_own_gap`, also nach derselben Zugwahl-
    /// Regel wie beim Schueler: tau-argmax ab `MOSAIC_TAU_ARGMAX_FROM_MOVE`
    /// mit dem Stichentscheid der Lehrer-Spec, sonst gesampelt; im Rueckfall
    /// der Zufallszug), als env-dict des Vor-Zustands. `None` bei nur einer
    /// legalen Aktion (kein Entscheid). Geschrieben wird es nur bei
    /// `MOSAIC_RECORD_PLAYED_ACTION=1` (`apply_teacher_label`).
    pub chosen: Option<Value>,
}

/// Lehrer-Suche auf dem exakten Partiezustand `state` (vor dem Zug), mit den
/// legalen Aktionen `actions` des Records. Der Zustand wird geklont und das
/// Tor beider Sitze nach der Lehrer-Breite gesetzt (bei passender Breite, die
/// `run_net_self_play` vorab erzwingt, ein No-Op); weichen die legalen
/// Aktionen trotzdem ab, ist das ein Programmfehler (panic, der Watchdog
/// verwirft die Partie gezaehlt).
pub(crate) fn teacher_drafting_label(
    t: &TeacherConfig<'_>,
    state: &GameState,
    actions: &[Action],
    game_seed: u64,
    move_number: u64,
) -> TeacherLabel {
    let mut st = state.clone();
    let ext = crate::net_mcts::net_supports_extended_action_nodes(t.net);
    let stop = crate::net_mcts::net_supports_stack_stop_node(t.net);
    st.extended_action_nodes = [ext; crate::state::NUM_PLAYERS];
    st.stack_stop_node = [stop; crate::state::NUM_PLAYERS];
    let teacher_actions = drafting_actions(&st);
    assert!(
        teacher_actions == actions,
        "DAgger: legale Aktionen des Lehrers weichen vom Record ab ({} gegen {})",
        teacher_actions.len(),
        actions.len()
    );
    if actions.len() == 1 {
        let a = &actions[0];
        return TeacherLabel {
            policy: vec![json!({ "action": action_to_env_dict(state, a), "prob": 1.0 })],
            root_q: None,
            root_win_p: None,
            root_child_q: Vec::new(),
            fallback: false,
            chosen: None,
        };
    }
    let mut rng = StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(
        game_seed ^ TEACHER_SEED_DISTINGUISHER,
        move_number,
    ));
    let sims = crate::net_mcts::round_adjusted_base_sims(&st, t.sims, &t.search_config);
    let ((chosen, policy, root_q, root_child_q, fallback, _kl, _gap, _dis), root_win_p) =
        crate::net_mcts::with_search_diagnostics_isolated(|| {
            let _ = crate::net_mcts::take_last_root_win_p();
            let out = net_drafting_policy_with_own_gap(
                t.net, &st, actions, sims, t.c_puct, &mut rng, t.add_root_noise, t.deterministic,
                move_number, None, &t.search_config,
            );
            (out, crate::net_mcts::take_last_root_win_p())
        });
    // `chosen` wird immer mitgegeben (eine env-dict-Umwandlung je Entscheid,
    // kein RNG-Zug); ob es im Record landet, entscheidet `apply_teacher_label`.
    let chosen = Some(action_to_env_dict(state, &chosen));
    TeacherLabel { policy, root_q, root_win_p, root_child_q, fallback, chosen }
}

/// Lehrer-Ziel in einen Drafting-Record schreiben: Policy, `root_q`,
/// `root_child_q` und die Rueckfall-Felder kommen vom Lehrer (die des Schuelers
/// werden entfernt), `label_source: "teacher"`. Alle uebrigen Felder
/// (Zustand, Maske, Mondziel, Streu-Markierungen) bleiben die der Partie.
/// Bei `MOSAIC_RECORD_PLAYED_ACTION=1` zusaetzlich `teacher_action` (die
/// Aktion, die der Lehrer gespielt haette), sonst kein Feld (Bestand). Der
/// nachgelagerte Pfad (`MOSAIC_LABEL_DEFERRED=1`) laeuft ueber
/// `apply_teacher_resolution` ebenfalls hier hindurch.
fn apply_teacher_label(m: &mut Map<String, Value>, label: TeacherLabel) {
    m.insert("policy".into(), Value::Array(label.policy));
    m.remove("root_q");
    if let Some(rq) = label.root_q {
        m.insert("root_q".into(), json!(rq));
    }
    m.remove("root_win_p");
    if let Some(p) = label.root_win_p {
        m.insert("root_win_p".into(), json!(p));
    }
    m.remove("root_child_q");
    if let Some(v) = root_child_q_field(&label.root_child_q) {
        m.insert("root_child_q".into(), v);
    }
    m.remove("policy_target_valid");
    m.remove("fallback_random_action");
    if label.fallback {
        m.insert("policy_target_valid".into(), json!(false));
    }
    if let Some(v) = fallback_random_action_field(label.fallback) {
        m.insert("fallback_random_action".into(), v);
    }
    m.insert("label_source".into(), json!("teacher"));
    if record_played_action_enabled() {
        if let Some(a) = label.chosen {
            m.insert("teacher_action".into(), a);
        }
    }
}

// ── Weg C: Abweichungsregel der Self-Play-Erzeugung ──────────────────────────
//
// `PREREG_start_position_seeding.md` par.9c (Quelle: KataGo, Wu 2019,
// arXiv:1902.10565, Anhang D -- dort woertlich zitiert). In einem Anteil der
// Partien weicht GENAU EIN Drafting-Zug von dem ab, was die Suche gespielt
// haette: an einer zufaelligen, exponentiell verteilten Halbzugstelle werden
// mehrere legale Aktionen GLEICHVERTEILT gezogen, jede bekommt EINE
// Netzbewertung ihres Folgezustands, und die beste davon wird gespielt.
// Danach laeuft die Partie ganz normal weiter.
//
// Was hier ausdruecklich NICHT passiert (Abgrenzung zu den Wegen A und B der
// Prereg): es entsteht KEINE zweite Partie und KEIN zweiter Datensatzstrom.
// Das Policy-Ziel des Records an dieser Stelle bleibt die Besuchsverteilung
// der regulaeren Suche -- die laeuft ohnehin, nur die GESPIELTE Aktion wird
// ersetzt. Zweck laut Paper: Trainingsdaten darueber, wie man auf Zuege
// antwortet, die eine volle Suche nie spielen wuerde.
//
// Der Unterschied zur Temperatur (par.9c Punkt 3): breit ziehen, billig
// filtern. Ein offensichtlich schlechter Zug faellt an der Netzbewertung
// heraus; verrauscht wird nur die Auswahl, nicht die Qualitaet.

/// Distinguisher fuer den Abweichungs-Strom. Der Seed der Abweichung darf
/// nicht bit-fuer-bit mit `derive_search_seed(game_seed, move_number)` der
/// SUCHE desselben Halbzugs zusammenfallen -- gleiches Muster und gleicher
/// Grund wie der `DISTINGUISHER` in [`asym_preference_side`] oben.
const DEVIATE_SEED_DISTINGUISHER: u64 = 0x0DE7_1A7E_5EED_C0DE;

/// Gueltigkeitspruefung von `MOSAIC_DEVIATE_PROB` -- `None` = ungueltig.
/// Als eigene reine Funktion, damit die Pruefung isoliert testbar bleibt: der
/// Getter darunter cached prozessweit (OnceLock), zwei Werte im selben
/// Testprozess sind ueber ihn nicht pruefbar (bekanntes Muster, siehe
/// `net_mcts::read_f64_env`-Tests).
fn sanitize_deviate_prob(raw: f64) -> Option<f64> {
    (0.0..=1.0).contains(&raw).then_some(raw)
}

/// Gueltigkeitspruefung von `MOSAIC_DEVIATE_CANDIDATES` -- `None` = ungueltig.
/// Unter 2 Kandidaten gibt es nichts zu filtern (der einzige gezogene Zug
/// waere automatisch der "beste"), das ist keine Abweichungsregel mehr.
fn sanitize_deviate_candidates(raw: f64) -> Option<usize> {
    (raw.is_finite() && raw >= 2.0).then(|| raw.round() as usize)
}

/// Wahrscheinlichkeit je Partie, dass ueberhaupt abgewichen wird
/// (`MOSAIC_DEVIATE_PROB`). Default `0.0` = AUS = byte-identisches
/// Bestandsverhalten, und zwar im starken Sinn: bei `0.0` wird KEINE einzige
/// Zufallszahl zusaetzlich gezogen (siehe [`deviation_site`]s Fruehausstieg),
/// der Zufallsstrom der Partie verschiebt sich also nicht. KataGo faehrt 0,05.
/// Ausserhalb `[0,1]` -> Default mit EINMALIGER Warnung (OnceLock).
pub(crate) fn deviate_prob() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let raw = crate::net_mcts::read_f64_env("MOSAIC_DEVIATE_PROB", 0.0);
        sanitize_deviate_prob(raw).unwrap_or_else(|| {
            eprintln!("⚠️  MOSAIC_DEVIATE_PROB={raw} liegt nicht in [0,1] -- Abweichung bleibt AUS (0.0).");
            0.0
        })
    })
}

/// Zahl der gleichverteilt gezogenen Kandidaten je Abweichung
/// (`MOSAIC_DEVIATE_CANDIDATES`, Default `6`).
///
/// KataGo zieht je Abweichung "between 3 and 10 moves"; wir nehmen EINEN
/// festen Wert. Begruendung: die Paper-Spanne ist selbst eine Ziehung, also
/// eine zweite Zufallsquelle, die den Determinismus-Nachweis verbreitert,
/// ohne dem Zweck etwas hinzuzufuegen -- gebraucht wird "breit ziehen, billig
/// filtern", und das leistet jede feste Breite in diesem Bereich. Ein fester
/// Wert macht ausserdem die Kosten je Abweichung exakt vorhersagbar (genau
/// `n` Netzbewertungen) und die Ziehung ohne Netz testbar. 6 liegt in der
/// Mitte der Paper-Spanne; dass eine gezogene Breite messbar besser waere,
/// wird hier nicht behauptet und ist nicht gemessen.
/// `< 2`/nicht endlich -> Default mit EINMALIGER Warnung.
pub(crate) fn deviate_candidates() -> usize {
    static CELL: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let raw = crate::net_mcts::read_f64_env("MOSAIC_DEVIATE_CANDIDATES", 6.0);
        sanitize_deviate_candidates(raw).unwrap_or_else(|| {
            eprintln!(
                "⚠️  MOSAIC_DEVIATE_CANDIDATES={raw} ist < 2 oder unlesbar -- verwende Default 6."
            );
            6
        })
    })
}

/// Rundenmassen der Abweichungsstelle (`PREREG_start_position_seeding.md`
/// par.9h): Rundenprofil mal gemessene Aktionsmasse der Runde, normiert auf
/// Summe 1. Index 0 = Runde 1.
///
/// HERKUNFT DIESER ZEHN ZAHLEN (eigene Messung 2026-09-07, zusammen mit
/// [`DEVIATE_DECAY`] darunter; Sonde
/// `tools/probes/action_count_profile_probe.py`, Artefakt
/// `evaluations/artifacts/action_count_profile.json`):
/// - **Grundmenge:** Records mit `phase == "drafting"` OHNE die
///   Eroeffnungsplatzierung (Nutzer-Vorgabe 2026-09-07 "den eroeffnungszug
///   lass aussen vor"; erkennbar daran, dass der einzige Aktionstyp `dome`
///   ist).
/// - **Einheit:** `len(valid_actions)` je Entscheidung.
/// - **n = 501.914** Entscheide aus **4.000 Partien** des Korpus
///   `v23-b01-policy` (Netz-Self-Play mit aktiver Policy).
///
/// Runde 5 hat Masse 0, weil das Rundenprofil dort 0 ist (dort rechnet
/// ohnehin der exakte Loeser) -- [`deviation_round`] schliesst
/// Null-Massen STRUKTURELL aus, nicht nur statistisch.
///
/// Ersetzt seit 2026-09-07 die Exponentialverteilung mit Mittelwert 30
/// (Knopf ersatzlos entfallen, Name im Registry-Eintrag von
/// `MOSAIC_DEVIATE_PROB`): fuer die 30 gab es keine Herleitung, diese zehn
/// Zahlen sind gemessen.
const DEVIATE_ROUND_MASS: [f64; 5] = [0.448, 0.280, 0.189, 0.083, 0.0];

/// Geometrischer Zerfall der Aktionszahl INNERHALB der Runde, je Runde
/// (`PREREG_start_position_seeding.md` par.9h). Index 0 = Runde 1.
///
/// Herkunft: dieselbe Messung wie [`DEVIATE_ROUND_MASS`] (Grundmenge,
/// Einheit und n stehen dort). Die Rate kommt je Runde aus einer Regression
/// auf den LOGARITHMUS der Median-Aktionszahl je Index; R2 liegt zwischen
/// 0,966 und 0,990.
///
/// Die Form ist weitgehend SPIELERUNABHAENGIG (Gegenprobe an zwei weiteren
/// Korpora, je 4.000 Partien): hv2 (Heuristik) liefert 0,1650 / 0,1604 /
/// 0,1438 / 0,1604 / 0,2526 bei Massen 0,417 / 0,291 / 0,206 / 0,086; der
/// argmax-Wertkorpus weicht nur in Runde 1 ab (lambda 0,1016, R2 0,698).
/// Runde 5 ist ueber alle drei Korpora stabil bei 0,252 bis 0,255 -- sie
/// wird ueber die Masse 0 aber ohnehin nie gezogen; ihr Eintrag steht nur
/// da, damit die beiden Tabellen dieselbe Form haben.
const DEVIATE_DECAY: [f64; 5] = [0.1676, 0.1530, 0.1485, 0.1483, 0.2518];

/// Zieht die RUNDE der Abweichungsstelle proportional zu `mass`
/// (1-basierte Rundennummer). Reine Funktion, isoliert testbar.
///
/// Runden mit Masse `<= 0` werden UEBERSPRUNGEN, nicht nur unwahrscheinlich
/// gemacht: der `continue` schliesst sie strukturell aus. Das ist der
/// Unterschied zu [`weighted_index`], dessen Rueckfall-Zweig
/// (`weights.len()-1`) bei Gleitkomma-Rest ausgerechnet die LETZTE Runde
/// liefern wuerde -- und die hat hier Masse 0.
///
/// `None` nur bei durchweg nicht-positiven Massen (kann mit
/// [`DEVIATE_ROUND_MASS`] nicht vorkommen, ist aber als Parameter moeglich).
fn deviation_round<R: Rng + ?Sized>(mass: &[f64; 5], rng: &mut R) -> Option<u32> {
    let total: f64 = mass.iter().filter(|w| **w > 0.0).sum();
    if !(total > 0.0) {
        return None;
    }
    let mut r = rng.random::<f64>() * total;
    let mut last_positive: Option<usize> = None;
    for (i, &w) in mass.iter().enumerate() {
        if w <= 0.0 {
            continue;
        }
        last_positive = Some(i);
        r -= w;
        if r <= 0.0 {
            return Some(i as u32 + 1);
        }
    }
    // Gleitkomma-Rest: die letzte Runde MIT positiver Masse gewinnt.
    last_positive.map(|i| i as u32 + 1)
}

/// Zieht den 1-BASIERTEN Index der Abweichungsstelle INNERHALB der Runde,
/// geometrisch mit Rate `decay`. Reine Funktion, isoliert testbar.
///
/// `floor(Exp(rate)) + 1` ist genau die geometrische Verteilung auf
/// `{1,2,3,...}` mit `P(X = 1) = 1 - exp(-rate)` -- dieselbe
/// Inversionsmethode wie in der abgeloesten Exponential-Fassung: `u ~
/// U[0,1)`, `1-u` liegt in `(0,1]`, `ln` davon ist nie `-inf`.
///
/// Ein Index JENSEITS des Rundenendes ist zulaessig und bedeutet: diese
/// Partie weicht nicht ab (par.9h). Der Aufrufer prueft das nicht, die
/// Spielschleife trifft die Stelle dann schlicht nie. Groessenordnung
/// (HERGELEITET aus den Konstanten, nicht gemessen): `exp(-rate * indizes)`,
/// bei Rate 0,168 und typisch 26 Indizes rund 1 %.
fn deviation_index_in_round<R: Rng + ?Sized>(decay: f64, rng: &mut R) -> u64 {
    debug_assert!(decay > 0.0, "Zerfallsrate muss positiv sein, war {decay}");
    let u: f64 = rng.random::<f64>();
    let x = -(1.0 - u).ln() / decay;
    (x.floor().max(0.0) as u64).saturating_add(1)
}

/// WO in DIESER Partie abgewichen wird: `Some((runde, index_in_runde))`,
/// `None` = gar nicht. Reine Funktion von `(game_seed, prob)` -- ohne Netz,
/// ohne Spielzustand, ohne fremden RNG, deshalb isoliert testbar.
///
/// `index_in_runde` zaehlt wie `round_move_index` in [`unified_game_loop`]:
/// echte Drafting-Entscheide INNERHALB der Runde, 1-basiert, beide Spieler
/// zusammen, OHNE die Eroeffnungsplatzierung (sie laeuft im
/// `start_tile_pending`-Zweig und erhoeht keinen der beiden Zaehler) --
/// exakt die Grundmenge und Einheit, ueber der [`DEVIATE_ROUND_MASS`] und
/// [`DEVIATE_DECAY`] gemessen sind.
///
/// DETERMINISMUS (`PREREG_search_rng_split.md`-Muster): alle drei Ziehungen
/// (ob / welche Runde / welcher Index) kommen aus EINEM aus `game_seed`
/// ABGELEITETEN Strom -- `derive_search_seed` auf den mit
/// [`DEVIATE_SEED_DISTINGUISHER`] verxorten Seed, Zaehler `0` (der Zaehler
/// der Suche ist `move_number` und 1-basiert, die 0 ist also frei). Der
/// Partie-RNG bleibt damit auch bei AKTIVER Abweichung voellig unberuehrt;
/// ein Lauf mit gleichem Seed bleibt reproduzierbar, und was sich
/// unterscheidet, ist ausschliesslich die gespielte Aktion.
///
/// `prob <= 0.0` (Default): `None` OHNE jede Ziehung -- der Fruehausstieg
/// steht VOR dem `StdRng`-Aufbau. Das ist die wichtigste Eigenschaft dieser
/// Aenderung (Bestand bleibt bitidentisch).
///
/// Erreicht die Partie die gezogene Runde nicht oder endet die Runde vor dem
/// gezogenen Index, weicht diese Partie NICHT ab -- zulaessig und gewollt
/// (par.9h, rund 1 %).
fn deviation_site(game_seed: u64, prob: f64) -> Option<(u32, u64)> {
    if !(prob > 0.0) {
        return None;
    }
    let mut rng = StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(
        game_seed ^ DEVIATE_SEED_DISTINGUISHER,
        0,
    ));
    if rng.random::<f64>() >= prob {
        return None;
    }
    let round = deviation_round(&DEVIATE_ROUND_MASS, &mut rng)?;
    let index = deviation_index_in_round(DEVIATE_DECAY[round as usize - 1], &mut rng);
    Some((round, index))
}

/// Zieht `want` VERSCHIEDENE legale Aktionen gleichverteilt (ohne
/// Zuruecklegen). Gibt es hoechstens `want` legale Aktionen, kommen ALLE
/// zurueck -- in Bestandsreihenfolge und OHNE RNG-Verbrauch (es gibt dann
/// nichts zu ziehen). Reine Funktion ohne Netz und ohne Spielzustand, damit
/// die Ziehung isoliert testbar ist.
///
/// Teil-Fisher-Yates auf einem Indexvektor statt `choose_multiple`: gebraucht
/// wird nur `random_range` (dieselbe Grundoperation wie [`weighted_index`]),
/// und die Zahl der Ziehungen liegt mit `want` exakt fest.
fn deviation_candidates_from<R: Rng + ?Sized>(
    actions: &[Action],
    want: usize,
    rng: &mut R,
) -> Vec<Action> {
    if want >= actions.len() {
        return actions.to_vec();
    }
    let mut idx: Vec<usize> = (0..actions.len()).collect();
    for i in 0..want {
        let j = i + rng.random_range(0..(idx.len() - i));
        idx.swap(i, j);
    }
    idx.truncate(want);
    idx.into_iter().map(|i| actions[i].clone()).collect()
}

/// Die Abweichung selbst: Kandidaten ziehen, je EINE Netzbewertung ihres
/// FOLGEZUSTANDS, die beste Aktion zurueckgeben. `None`, wenn es nichts zu
/// entscheiden gibt (`actions.len() < 2`) oder kein Kandidat anwendbar war --
/// der Aufrufer behaelt dann die Aktion der Suche.
///
/// Perspektive: [`crate::net_mcts::net_leaf_eval`] liefert
/// `[Gewinnwahrscheinlichkeit Brett 0, Brett 1]`, unabhaengig davon, wer im
/// Folgezustand am Zug ist (belegt durch
/// `net_mcts::tests::net_leaf_eval_is_invariant_to_which_player_is_flagged_current`).
/// Bewertet wird deshalb der Eintrag des ABWEICHENDEN Spielers.
///
/// Der Folgezustand entsteht ueber [`apply_chosen_action`] auf einem Klon --
/// genau der Apply-Pfad der Netz-Spielpfade (`apply_via_chosen_action`),
/// damit der bewertete Zustand derselbe ist, der bei dieser Wahl auch
/// wirklich entstuende. Ein `Err` waere ein Engine-Bug (`actions` kommt aus
/// `drafting_actions`) und UEBERSPRINGT den Kandidaten, statt die Partie zu
/// reissen.
///
/// `want` wird auf `>= 2` angehoben: `deviate_candidates` laesst kleinere
/// Werte gar nicht erst durch, aber die Funktion soll auch bei direktem
/// Aufruf nicht in die "ein Kandidat ist automatisch der beste"-Entartung
/// laufen.
///
/// `exclude` (2026-09-09, `PREREG_start_position_seeding.md` par.9k): die
/// Aktion, VON DER abgewichen werden soll -- der Zug der Suche. Sie wird VOR
/// der Ziehung aus der Kandidatenmenge entfernt, sonst kann die "Abweichung"
/// genau den Suchzug reproduzieren. Gemessen am v26-Material war das in 11 %
/// der Ausfluege der Fall (n = 200 Paare), womit die Zusage aus par.9i
/// ("genau EIN Zug anders") nur fuer 89 % galt. Bleibt nach dem Ausschluss
/// keine Aktion uebrig, kommt `None` zurueck -- beim Ausflug greift dann der
/// Dubletten-Waechter in `run_net_self_play` und verwirft ihn.
///
/// **Bit-Identitaet zum Bestand gilt hier NICHT.** Die Ziehlogik und der
/// RNG-Aufruf sind unveraendert, aber sie laufen auf der um eine Aktion
/// verkuerzten Liste: sobald der Suchzug gezogen worden WAERE, faellt die
/// Ziehung anders aus, und damit auch der Rest der Partie. Das ist
/// beabsichtigt und in par.9k registriert; die Erzeugung nach dem Einfrieren
/// von v27-b01 darf sich an dieser Stelle aendern. Mit `exclude = None`
/// (nur Tests) ist das Verhalten unveraendert.
fn deviation_best_action<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    actions: &[Action],
    player: usize,
    want: usize,
    exclude: Option<&Action>,
    rng: &mut R,
) -> Option<Action> {
    if actions.len() < 2 {
        return None;
    }
    // Kandidatenmenge OHNE den Suchzug. `exclude = None` laesst `actions`
    // unangetastet (Bestandsverhalten, kein Klon der Liste).
    let filtered: Vec<Action>;
    let pool: &[Action] = match exclude {
        None => actions,
        Some(x) => {
            filtered = actions.iter().filter(|a| *a != x).cloned().collect();
            &filtered
        }
    };
    if pool.is_empty() {
        return None;
    }
    let candidates = deviation_candidates_from(pool, want.max(2), rng);
    let mut best: Option<(f64, Action)> = None;
    for a in candidates {
        let mut probe = Game {
            state: state.clone(),
        };
        if apply_chosen_action(&mut probe, a.clone()).is_err() {
            continue;
        }
        let v = crate::net_mcts::net_leaf_eval(net, &probe.state)[player];
        let better = match &best {
            None => true,
            Some((bv, _)) => v > *bv,
        };
        if better {
            best = Some((v, a));
        }
    }
    best.map(|(_, a)| a)
}

// ── Weg B: Ausflug-Reservoir der Self-Play-Erzeugung ─────────────────────────
//
// `PREREG_start_position_seeding.md` par.9/par.9a/par.9b/par.9f. Ein AUSFLUG
// ist KEINE Abweichung IN der Hauptpartie (das ist Weg C oben), sondern eine
// ZWEITE, vollstaendige Partie: an GENAU EINER Stelle wird der Zustand
// geklont ("Stellung A"), die Hauptpartie laeuft von dort UNBEIRRT weiter,
// und vom Klon laeuft (NACH der Hauptpartie, im selben Thread, siehe
// `run_net_self_play`) eine eigene Partie bis zum regulaeren Ende.
//
// UMBAU 2026-09-07 (Nutzer-Auftrag): der Ausflug SAMPELT NICHT MEHR. Er
// weicht an seinem ERSTEN Halbzug GENAU EINMAL ab (`deviation_best_action`,
// dieselbe Funktion wie Weg C) und spielt danach greedy bis zum echten
// Partieende. Vorher sampelte er zwoelf (den Default seines eigenen
// tau-Knopfs, ersatzlos entfallen -- der Name steht im Registry-Eintrag von
// `MOSAIC_EXCURSION_PROB`)
// Halbzuege ab seinem Start -- das verfehlte den Zweck: das Value-Ziel des
// Ausflugs soll der Wert der abgewichenen Stellung unter GUTEM Spiel sein
// (par.9a/par.17), und jeder gesampelte Halbzug nach der Abzweigung verzerrt
// genau das. Der Knopf ist ersatzlos entfallen, siehe
// `EXCURSION_TAU_ARGMAX_FROM_MOVE`.
//
// Die Abzweigstelle wird waehrend der Hauptschleife per GEWICHTETEM
// Reservoir-Sampling gezogen (Nutzer-Spezifikation 2026-09-07 09:20):
// Gewicht = Rundenprofil (Value-Kopf-Unsicherheit, `envelope::profile_weight`)
// * Zahl der legalen Aktionen an diesem Halbzug. Sequenzielles Verfahren
// (Reservoir-Groesse 1): `S += w_i`, mit Wahrscheinlichkeit `w_i / S` wird
// der aktuelle Kandidat ersetzt -- das liefert am Ende exakt eine Ziehung
// proportional zu den Gewichten ueber die GANZE Partie, ohne die Gesamtsumme
// vorher zu kennen (die Aktionszahl ist erst beim Spielen bekannt).

/// Distinguisher fuer den Ausflug-Strom (Bernoulli-Gate UND Reservoir-Zuege).
/// EIGENER Wert, nicht `DEVIATE_SEED_DISTINGUISHER`: Weg B und Weg C sind
/// unabhaengige Knoepfe und koennen gleichzeitig aktiv sein, ihre
/// Zufallsstroeme duerfen sich deshalb nicht ueberschneiden.
const EXCURSION_SEED_DISTINGUISHER: u64 = 0xE7CB_5104_5EED_C0DE;

/// Reservierter Zaehlerwert fuer die Ableitung des Ausflug-EIGENEN
/// `game_seed` aus dem `partie_seed` der Hauptpartie (`run_net_self_play`s
/// `play`-Abschluss) -- kollidiert nicht mit dem Bernoulli-Gate (Zaehler `0`)
/// oder den Reservoir-Zuegen je Halbzug (Zaehler = `move_number`, bleibt
/// weit unter diesem Wert -- realistische Partien haben < 200 Halbzuege).
const EXCURSION_GAME_SEED_COUNTER: u64 = u64::MAX;

/// Gueltigkeitspruefung von `MOSAIC_EXCURSION_PROB` -- `None` = ungueltig.
/// Eigene reine Funktion (gleiches Muster wie `sanitize_deviate_prob`), damit
/// die Pruefung isoliert testbar bleibt.
fn sanitize_excursion_prob(raw: f64) -> Option<f64> {
    (0.0..=1.0).contains(&raw).then_some(raw)
}

/// Wahrscheinlichkeit je Partie, dass ueberhaupt ein Ausflug entsteht
/// (`MOSAIC_EXCURSION_PROB`). Default `0.0` = AUS = byte-identisches
/// Bestandsverhalten -- bei `0.0` wird KEINE einzige Zufallszahl gezogen und
/// KEIN Zustand geklont (siehe `excursion_gate`s Fruehausstieg). Ausserhalb
/// `[0,1]` -> Default mit EINMALIGER Warnung (OnceLock).
fn excursion_prob() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let raw = crate::net_mcts::read_f64_env("MOSAIC_EXCURSION_PROB", 0.0);
        sanitize_excursion_prob(raw).unwrap_or_else(|| {
            eprintln!(
                "⚠️  MOSAIC_EXCURSION_PROB={raw} liegt nicht in [0,1] -- Ausflug bleibt AUS (0.0)."
            );
            0.0
        })
    })
}

/// Halbzug, an dem der Ausflug seine EINE erzwungene Abweichung setzt --
/// sein ERSTER (`move_number` beginnt bei JEDEM `unified_game_loop`-Aufruf
/// bei 1, auch mit `start_state`, siehe `GameLoopConfig::deviate_net`-Doku).
///
/// Warum genau hier (Nutzer-Auftrag 2026-09-07): der Zweck des Ausflugs ist
/// ein UNVERZERRTES Wertziel fuer die abgewichene Stellung (par.9a/par.17).
/// Jeder GESAMPELTE Halbzug nach der Abzweigung verzerrt genau das -- die
/// abgeloeste Fassung sampelte zwoelf Halbzuege (Default ihres eigenen
/// tau-Knopfs: ungemessen, nur aus einer KataGo-Analogie) und hat damit dem
/// Wertziel zwoelf Zufallszuege beigemischt. Neu: EINE Abweichung, danach
/// bestes Spiel.
const EXCURSION_DEVIATION_MOVE: u64 = 1;

/// Umschaltpunkt, den der Ausflug seinem eigenen `NetSelfPlayAgent` als
/// `tau_argmax_override` mitgibt: ab seinem ERSTEN Halbzug argmax statt
/// Sampling (`net_drafting_policy`s Guard ist `move_number >= n`).
///
/// EIGENE Konstante neben [`EXCURSION_DEVIATION_MOVE`], obwohl beide `1`
/// sind: die eine sagt, WO abgewichen wird, die andere, ab wann NICHT MEHR
/// gesampelt wird. Zusammen ergeben sie die beauftragte Bauform "einmal
/// abweichen, danach greedy bis zum echten Partieende".
///
/// Ersetzt den frueheren Ausflug-tau-Knopf (ersatzlos entfallen, Name im
/// Registry-Eintrag von `MOSAIC_EXCURSION_PROB`). Der
/// Umschaltpunkt ist damit KEIN Knopf mehr, sondern folgt aus dem Zweck;
/// unabhaengig vom globalen `MOSAIC_TAU_ARGMAX_FROM_MOVE` (Weg A, wirkt auf
/// die HAUPTPARTIE) bleibt er wie zuvor.
const EXCURSION_TAU_ARGMAX_FROM_MOVE: usize = 1;

/// Reservierter Zaehlerwert fuer den Zufallsstrom der ERZWUNGENEN
/// Ausflug-Abweichung (Kandidatenziehung in [`deviation_best_action`]).
///
/// Eigener Zaehler, weil der Ausflug im Ausflug-Strom
/// ([`EXCURSION_SEED_DISTINGUISHER`]) sonst mit dem Reservoir-Zug desselben
/// Halbzugs kollidierte (Zaehler = `move_number`, der erzwungene Halbzug ist
/// die 1): zwei verschiedene Ziehungen aus bit-gleichem Seed. Kollidiert
/// auch nicht mit [`EXCURSION_GAME_SEED_COUNTER`] (`u64::MAX`).
const EXCURSION_DEVIATION_COUNTER: u64 = u64::MAX - 1;

/// Weg B: `tau_argmax_override` fuer den Ausflug-eigenen
/// `NetSelfPlayAgent`. `true` (nur der Ausflug-Aufruf in
/// `run_net_self_play`) -> ab Halbzug 1 argmax; `false` (alle uebrigen
/// Aufrufer) -> `None` und damit byte-identisches Bestandsverhalten (das
/// globale `MOSAIC_TAU_ARGMAX_FROM_MOVE` entscheidet weiter allein).
/// Eigene Funktion, damit die Verdrahtung ohne Netz und ohne Partie
/// testbar ist.
fn excursion_tau_argmax_override(is_excursion: bool) -> Option<usize> {
    is_excursion.then_some(EXCURSION_TAU_ARGMAX_FROM_MOVE)
}

/// Weg B: greift an DIESEM Halbzug die erzwungene Ausflug-Abweichung?
/// Genau einmal je Ausflug (`move_number == `[`EXCURSION_DEVIATION_MOVE`]),
/// nie in der Hauptpartie. Eigene Funktion aus demselben Grund wie
/// [`excursion_tau_argmax_override`].
fn excursion_deviates_here(is_excursion: bool, move_number: u64) -> bool {
    is_excursion && move_number == EXCURSION_DEVIATION_MOVE
}

/// Rundenprofil der Abzweig-Gewichte (`MOSAIC_EXCURSION_PROFILE`, Default
/// `envelope::ENVELOPE_PROFILE_DEFAULT`) -- gleiche Fuenf-Kommazahlen-Form
/// und Validierung wie `net_mcts::read_envelope_profile_env`, aber ein
/// EIGENER Knopf: dieses Profil gewichtet die Reservoir-Abzweigstelle, jenes
/// shaped Suche/Tiling -- unabhaengige Zwecke trotz gleicher Default-Kurve
/// (par.8.5: dort ist das Profil die Verlaesslichkeit des Value-Kopfs je
/// Runde, genau die Groesse, die hier "wo braucht das Training mehr Daten"
/// beantworten soll).
fn excursion_profile_env() -> [f64; 5] {
    static CELL: std::sync::OnceLock<[f64; 5]> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let Ok(raw) = std::env::var("MOSAIC_EXCURSION_PROFILE") else {
            return crate::envelope::ENVELOPE_PROFILE_DEFAULT;
        };
        let parsed: Vec<f64> = raw.split(',').filter_map(|s| s.trim().parse::<f64>().ok()).collect();
        if parsed.len() == 5 && raw.split(',').count() == 5 && parsed.iter().all(|v| v.is_finite()) {
            let mut out = [0.0; 5];
            out.copy_from_slice(&parsed);
            return out;
        }
        eprintln!(
            "⚠️  MOSAIC_EXCURSION_PROFILE={raw:?} ignoriert -- erwartet genau 5 Kommazahlen \
             (Runde 1..5); Default {:?} gilt.",
            crate::envelope::ENVELOPE_PROFILE_DEFAULT
        );
        crate::envelope::ENVELOPE_PROFILE_DEFAULT
    })
}

/// Weg B (par.9f): ob DIESE Partie per Bernoulli einen Ausflug bekommt.
/// `prob <= 0.0` (Default): `false` OHNE jede Ziehung -- exakt derselbe
/// Fruehausstieg wie [`deviation_site`] (Determinismus-Vorgabe: bei
/// `MOSAIC_EXCURSION_PROB=0` bleibt der Partie-RNG UND jeder abgeleitete
/// Strom vollstaendig unberuehrt). Eigener, aus `game_seed` abgeleiteter
/// Strom, Zaehler `0` -- der Zaehler der Reservoir-Zuege ist `move_number`
/// und faengt bei 1 an, die 0 ist also frei (gleiches Muster wie
/// `deviation_site`).
fn excursion_gate(game_seed: u64) -> bool {
    let prob = excursion_prob();
    if !(prob > 0.0) {
        return false;
    }
    let mut rng = StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(
        game_seed ^ EXCURSION_SEED_DISTINGUISHER,
        0,
    ));
    rng.random::<f64>() < prob
}

// ── Weg B: Abzweig nach der Policy-Diskrepanz (PREREG_targeted_branching.md par.7) ──
//
// Nutzer 2026-09-27 ("Mach die policy Diskrepanz", "Ja aendere das"): das
// Reservoir-Gewicht der Abzweigstelle wird bei `MOSAIC_EXCURSION_KL_WEIGHT=1`
// Rundenprofil x `KL(Ziel || Prior)` statt Rundenprofil x Aktionszahl. Die
// Aktionszahl FAELLT dann weg (par.7: beides zu multiplizieren bevorzugte
// Stellen mit vielen Zuegen doppelt). Vortest: par.6a, Policy-Diskrepanz
// A +0,0292.
//
// Definition wie im Vortest-Werkzeug `tools/probes/targeted_branching_pretest.py`
// (dort `flush_buf`): Ziel = completed-Q-Politik des Records, nach Aktions-ID
// zusammengefasst und normiert; Prior = Softmax der Netz-Logits auf denselben
// IDs; `KL = sum_{t>0} t * (ln max(t, 1e-12) - ln max(p, 1e-12))`. Beide
// Groessen liegen in der Suche ohnehin vor (`net_mcts::
// net_root_child_stats_policy_and_prior`), keine zweite Netzauswertung.
//
// KEINE neue Zufallsstelle: das Gewicht aendert nur, WELCHE Stelle das
// bestehende Reservoir zieht (derselbe Strom `EXCURSION_SEED_DISTINGUISHER`,
// Zaehler `move_number`); `docs/architecture_reference.md` bleibt unberuehrt.
//
// DEFAULT AUS = BYTE-IDENTISCH: `excursion_branch_weight` rechnet bei Knopf 0
// exakt den Bestandsausdruck `profile_weight(..) * actions.len() as f64`, die
// Diskrepanz wird gar nicht berechnet (`net_drafting_policy_with_fallback_flag`),
// und `branch_kl` bleibt `None` (kein Record-Feld).

/// Ausflug-Abzweigstelle samt der Policy-Diskrepanz an ihr. Inhalt der
/// Reservoir-Zelle (`GameLoopConfig::excursion_branch`).
struct ExcursionBranch {
    /// "Stellung A": der Zustand VOR der Wahl an der Abzweigstelle.
    state: GameState,
    /// `KL(Ziel || Prior)` an der Abzweigstelle der HAUPTPARTIE -- genau der
    /// Wert, mit dem das Reservoir gewichtet hat. `Some` nur bei
    /// `MOSAIC_EXCURSION_KL_WEIGHT=1`; landet als Record-Feld `branch_kl` am
    /// ersten Record des Ausflugs ([`stamp_branch_kl`]).
    branch_kl: Option<f64>,
}

/// Gueltigkeitspruefung von `MOSAIC_EXCURSION_KL_WEIGHT`: `0` -> aus, `1` ->
/// an, alles andere ungueltig (`None`). Kein Mischfaktor: par.7 registriert
/// genau die zwei Gewichte "Profil x Aktionszahl" und "Profil x KL".
fn sanitize_excursion_kl_weight(raw: f64) -> Option<bool> {
    if raw == 0.0 {
        Some(false)
    } else if raw == 1.0 {
        Some(true)
    } else {
        None
    }
}

/// `MOSAIC_EXCURSION_KL_WEIGHT` (PREREG_targeted_branching.md par.7): `1` =
/// Abzweig-Gewicht Rundenprofil x Policy-Diskrepanz, `0`/ungesetzt = Bestand
/// (Rundenprofil x Aktionszahl). Ungueltig (nicht parsbar oder weder 0 noch
/// 1) -> AUS mit EINMALIGER Warnung. Prozessweit gecacht (OnceLock), Variable
/// VOR dem ersten Lesen setzen.
pub(crate) fn excursion_kl_weight_enabled() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let Ok(raw) = std::env::var("MOSAIC_EXCURSION_KL_WEIGHT") else {
            return false;
        };
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return false;
        }
        match trimmed.parse::<f64>().ok().and_then(sanitize_excursion_kl_weight) {
            Some(on) => on,
            None => {
                eprintln!(
                    "⚠️  MOSAIC_EXCURSION_KL_WEIGHT={raw:?} ignoriert -- erwartet 0 oder 1; \
                     Abzweig-Gewicht bleibt Rundenprofil x Aktionszahl."
                );
                false
            }
        }
    })
}

/// Epsilon gegen `ln(0)` -- derselbe Wert wie `np.clip(.., 1e-12, None)` im
/// Vortest-Werkzeug.
const POLICY_KL_EPS: f64 = 1e-12;

/// `KL(Ziel || Prior)` ueber bereits nach Aktions-ID zusammengefasste Paare
/// `(Ziel-Masse, Prior-Masse)`. Beide Seiten werden hier auf Summe 1
/// normiert (wie `t = t / t.sum()` und die Softmax im Werkzeug). `None` bei
/// weniger als zwei IDs (das Werkzeug laesst solche Zustaende aus), bei
/// nicht positiver Summe einer Seite oder nicht endlichem Ergebnis. Das
/// Ergebnis ist auf `>= 0` geklemmt (mathematisch ist KL >= 0; nur das
/// Epsilon-Klemmen und Rundung koennten es minimal darunter druecken).
fn policy_kl_from_grouped(pairs: &[(f64, f64)]) -> Option<f64> {
    if pairs.len() < 2 {
        return None;
    }
    let target_sum: f64 = pairs.iter().map(|&(t, _)| t).sum();
    let prior_sum: f64 = pairs.iter().map(|&(_, p)| p).sum();
    if !(target_sum > 0.0) || !(prior_sum > 0.0) {
        return None;
    }
    let mut kl = 0.0f64;
    for &(t_raw, p_raw) in pairs {
        let t = t_raw / target_sum;
        if t > 0.0 {
            let p = p_raw / prior_sum;
            kl += t * (t.max(POLICY_KL_EPS).ln() - p.max(POLICY_KL_EPS).ln());
        }
    }
    kl.is_finite().then_some(kl.max(0.0))
}

/// Policy-Diskrepanz an der Wurzel einer Suche: `policy` (completed-Q-Ziel)
/// und `prior` sind 1:1 per Index gepaart (`net_mcts::
/// net_root_child_stats_policy_and_prior`, beide ueber `children ∪ untried`).
/// Fasst beide nach Aktions-ID zusammen ([`action_to_id_direct`], dieselbe ID
/// wie `features::action_to_id` im Werkzeug -- Mondstein-Varianten teilen
/// eine ID) und rechnet [`policy_kl_from_grouped`]. `None`, wenn die Paarung
/// nicht passt (Laenge oder Aktion je Index) -- dann lieber kein Gewicht als
/// ein falsch gepaartes.
fn policy_kl_by_id(state: &GameState, policy: &[(Action, f64)], prior: &[(Action, f64)]) -> Option<f64> {
    if policy.is_empty() || policy.len() != prior.len() {
        return None;
    }
    // BTreeMap: feste Summationsreihenfolge je ID, das Ergebnis ist damit
    // unabhaengig von der Kandidatenreihenfolge im Baum reproduzierbar.
    let mut by_id: std::collections::BTreeMap<usize, (f64, f64)> = std::collections::BTreeMap::new();
    for ((a_t, t), (a_p, p)) in policy.iter().zip(prior.iter()) {
        if a_t != a_p {
            return None;
        }
        let entry = by_id.entry(action_to_id_direct(state, a_t)).or_insert((0.0, 0.0));
        entry.0 += *t;
        entry.1 += *p;
    }
    let pairs: Vec<(f64, f64)> = by_id.into_values().collect();
    policy_kl_from_grouped(&pairs)
}

/// Reservoir-Gewicht EINES Halbzugs fuer die Ausflug-Abzweigstelle.
/// `kl_mode == false` (Default): EXAKT der Bestandsausdruck
/// `profile_weight(profile, round) * n_actions as f64` -- gleiche Operanden,
/// gleiche Reihenfolge, bitgleiches Ergebnis. `kl_mode == true`:
/// `profile_weight(profile, round) * kl`; ohne gueltige Diskrepanz (keine
/// echte Suche: eine legale Aktion, Rueckfall, Runde-5-Loeser) oder bei
/// `kl <= 0` Gewicht `0.0` -- `reservoir_step` zieht dann keine Zufallszahl,
/// dieselbe strukturelle Sperre wie Runde 5 im Default-Profil.
fn excursion_branch_weight(
    profile: &[f64; 5],
    round: u32,
    n_actions: usize,
    kl_mode: bool,
    policy_kl: Option<f64>,
) -> f64 {
    if !kl_mode {
        return crate::envelope::profile_weight(profile, round) * n_actions as f64;
    }
    match policy_kl {
        Some(kl) if kl.is_finite() && kl > 0.0 => crate::envelope::profile_weight(profile, round) * kl,
        _ => 0.0,
    }
}

/// Record-Feld `branch_kl` (Muster `fallback_random_action_field`): `Some`
/// nur bei gesetzter Diskrepanz, sonst `None` = kein Feld.
fn branch_kl_field(branch_kl: Option<f64>) -> Option<Value> {
    branch_kl.map(|kl| json!(kl))
}

/// Setzt `branch_kl` auf den ABZWEIG-Record des Ausflugs: den ersten Record
/// seiner Partie. Der Ausflug startet in der geklonten Drafting-Stellung
/// (`start_state`, Startsetzung erledigt), sein erster Record ist also der
/// Halbzug-1-Record an genau dieser Stellung. Bei `None` (Knopf aus) kein
/// Zugriff, die Records bleiben byte-identisch.
fn stamp_branch_kl(steps: &mut [Value], branch_kl: Option<f64>) {
    let Some(v) = branch_kl_field(branch_kl) else { return };
    if let Some(Value::Object(m)) = steps.first_mut() {
        m.insert("branch_kl".into(), v);
    }
}

// ── #14: der Ausflug erbt die verdeckte Welt nicht mehr ──────────────────────
//
// ANLASS (`evaluations/review/code_review_2026-09-26_verification.md` #14,
// Nutzer-Entscheid "Takte es ein"): der Ausflug startet als roher Klon der
// Abzweigstellung (`unified_game_loop`, `cell.set(Some(game.state.clone()))`).
// Beutelreihenfolge, unbekannter Teil des Kuppelstapels und verdeckte
// Bonuschips sind damit dieselben wie in der Hauptpartie: `Bag::draw` nimmt
// ohne RNG vom Anfang (supply.rs), erst eine Turm-Nachfuellung mischt. Haupt-
// und Ausflugspartie teilen so die verdeckte ZUKUNFT, nicht nur den Vorlauf --
// ihre Wertziele sind staerker gekoppelt, als der gemeinsame Vorlauf erklaert.
//
// FIX (Knopf `MOSAIC_EXCURSION_RESHUFFLE`, Default aus): am Abzweig wird mit
// dem Ausflug-RNG (`ex_rng`) neu gemischt, was KEINER der beiden Spieler kennt.
// Welche Sicht: "niemand weiss es", NICHT die eines Spielers. Darum ist
// `state::determinize_dome_pool` nicht der passende Baustein -- er kennt nur
// "Sicht von Spieler v" (fremde Bloecke seit K8 typtreu neu gezogen) oder
// `None` (auch der eigene Block wird permutiert). Beides wuerde Reihenfolgen
// vernichten, die ein Spieler rechtmaessig kennt. Die Chip-Mischung in
// `net_mcts::determinize_hidden_information_for` ist betrachterunabhaengig
// und passt inhaltlich; sie ist aber privat (und an die Stapel-Sicht eines
// Betrachters gekoppelt), darum hier als kleiner eigener Baustein
// nachgebildet (gleiche Logik, gelesen, nicht geaendert).
//
// Was gemischt wird:
//   * `bag.tiles` komplett (die Reihenfolge kennt niemand; die Farbzaehler
//     sind oeffentlich und bleiben, weil nur permutiert wird);
//   * das unbekannte Praefix des Kuppelstapels (`dome_pool_unknown_prefix_len`);
//     der TYP der obersten Platte ist oeffentlich (P.10,
//     `dome_stack_top_type`) und wird wiederhergestellt
//     (`state::condition_top_plate_type`, seit K9 gleichverteilt unter dem
//     Typ mit Neumischung des Rests; RNG nur, wenn der Typ nicht schon passt);
//   * die verdeckten Bonuschips: Pool plus alle unaufgedeckten Fabrik-Chips,
//     gemeinsam gemischt und auf dieselben Plaetze verteilt.
// Was bleibt:
//   * JEDER bekannte Rueckgabeblock (`dome_pool_known_blocks`) samt
//     Reihenfolge: sein Rueckleger hat sie gewaehlt und kennt sie, die Menge
//     und Lage kennen beide. Auch bei `MOSAIC_DOME_POOL_KNOWLEDGE=0` -- jener
//     Knopf steuert, was die SUCHE beachtet; physisch gewusst ist der Block
//     trotzdem;
//   * aufgedeckte Fabrik-Chips, Turm, Auslage, Fabriken, Bretter, offene
//     Wahlen (`pending_*`, z. B. bereits gezogene Stapelplatten) -- alles
//     oeffentlich oder schon in der Hand eines Spielers.
//
// DEFAULT AUS = BYTE-IDENTISCH: ohne Knopf wird die Funktion nicht
// aufgerufen, `ex_rng` bleibt unberuehrt.

/// `MOSAIC_EXCURSION_RESHUFFLE`: `"1"` schaltet die Neumischung am Abzweig
/// ein, `"0"`/leer/ungesetzt aus, alles andere aus mit Warnung ([`read_flag01_env`],
/// Code-Review 2026-10-02 Befund 21; vorher schaltete JEDER nicht-leere Wert
/// ausser `"0"` ein, auch `"false"`). Default aus. Prozessweit gecacht
/// (OnceLock), Variable VOR dem ersten Lesen setzen.
pub(crate) fn excursion_reshuffle_enabled() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_flag01_env("MOSAIC_EXCURSION_RESHUFFLE", false))
}

/// Mischt am Ausflug-Abzweig alles neu, was KEIN Spieler kennt (siehe
/// Abschnittskopf #14). Reihenfolge der Ziehungen: Beutel, Stapel-Praefix,
/// Chips -- fest, damit der Ausflug je `excursion_seed` reproduzierbar bleibt.
fn reshuffle_hidden_world_for_excursion<R: Rng + ?Sized>(state: &mut GameState, rng: &mut R) {
    // (1) Beutel.
    state.bag.tiles.shuffle(rng);

    // (2) Unbekanntes Praefix des Kuppelstapels; die bekannten Bloecke dahinter
    // bleiben woertlich stehen.
    let prefix_len = state.dome_pool_unknown_prefix_len().min(state.dome_tile_pool.len());
    if prefix_len > 1 {
        let top_special_before = state.dome_tile_pool.first().map(|t| t.is_special_type());
        state.dome_tile_pool[..prefix_len].shuffle(rng);
        if let Some(want_special) = top_special_before {
            // Nur im Praefix: die Blockgrenzen bleiben unberuehrt, und weil
            // das Praefix nur permutiert wurde, gibt es dort immer eine
            // typgleiche Platte. K9: gleichverteilt unter dem Typ, Rest neu
            // gemischt (`state::condition_top_plate_type`).
            crate::state::condition_top_plate_type(state, want_special, prefix_len, rng);
        }
    }

    // (3) Verdeckte Bonuschips: Pool und unaufgedeckte Fabrik-Chips gemeinsam.
    let orig_pool_len = state.bonus_chip_pool.len();
    let mut hidden_chips: Vec<crate::dome::BonusChip> = state.bonus_chip_pool.drain(..).collect();
    let unrevealed_idxs: Vec<usize> = state
        .factories
        .iter()
        .enumerate()
        .filter(|(_, f)| f.bonus_chip.is_some() && !f.bonus_chip_revealed)
        .map(|(i, _)| i)
        .collect();
    for &idx in &unrevealed_idxs {
        if let Some(chip) = state.factories[idx].bonus_chip.take() {
            hidden_chips.push(chip);
        }
    }
    hidden_chips.shuffle(rng);
    let for_factories = hidden_chips.split_off(orig_pool_len.min(hidden_chips.len()));
    state.bonus_chip_pool = hidden_chips;
    for (idx, chip) in unrevealed_idxs.into_iter().zip(for_factories) {
        state.factories[idx].bonus_chip = Some(chip);
    }
}

/// EIN Schritt des gewichteten Reservoir-Samplings (Reservoir-Groesse 1,
/// sequenzielles Verfahren): gegeben die bisherige Gewichtsumme
/// `weight_sum_before` und das Gewicht `w` des aktuellen Kandidaten, zieht
/// hoechstens EINE Zufallszahl aus `rng` und entscheidet, ob der aktuelle
/// Kandidat den bisherigen ersetzt. Gibt `(ersetzen?, neue Gewichtsumme)`
/// zurueck.
///
/// `w <= 0.0` ersetzt NIE und zieht KEINE Zufallszahl -- ein Kandidat mit
/// Gewicht 0 (z.B. Runde 5 im Default-Profil) kann per Konstruktion nicht
/// gewinnen, das ist strukturell und nicht nur statistisch garantiert.
///
/// Korrektheit des Verfahrens: verarbeitet man Elemente sequenziell und
/// ersetzt bei jedem Element `i` den aktuellen Kandidaten mit
/// Wahrscheinlichkeit `w_i / (w_1+...+w_i)`, ist die Endverteilung exakt
/// proportional zu den Gewichten -- Standardbeweis per Induktion ueber `i`
/// (Basisfall `i=1`: Wahrscheinlichkeit 1, trivial korrekt; Induktionsschritt:
/// ein bereits korrekt verteilter Kandidat bleibt mit Wahrscheinlichkeit
/// `1 - w_i/S_i` erhalten, skaliert seine Gewinnwahrscheinlichkeit also exakt
/// auf `w_j/S_i` fuer `j<i`). Reine Funktion, isoliert testbar -- gleiches
/// Prinzip wie [`deviation_site`].
fn reservoir_step<R: Rng + ?Sized>(weight_sum_before: f64, w: f64, rng: &mut R) -> (bool, f64) {
    if w <= 0.0 {
        return (false, weight_sum_before);
    }
    let weight_sum = weight_sum_before + w;
    let accept = rng.random::<f64>() < w / weight_sum;
    (accept, weight_sum)
}

/// Ergebnis eines Drafting-Entscheids eines [`DraftingAgent`].
struct DraftingDecision {
    chosen: Action,
    /// Policy-Target fuer den Trainings-Record -- `Some` NUR bei
    /// aufzeichnenden Zugquellen (Self-Play-Pfade), `None` in Arena-Pfaden
    /// (dort wird nichts aufgezeichnet).
    policy: Option<Vec<Value>>,
    /// Wurzel-Q der Netz-Suche (nur `NetSelfPlayAgent`, sonst `None`).
    root_q: Option<f64>,
    /// Zweiter Wurzelwert P(Sieg) derselben Suche (`root_win_p`,
    /// `net_mcts::take_last_root_win_p`); `Some` genau dann, wenn `root_q`
    /// aus einer Suche ueber `net_root_child_stats_policy_prior_and_own` kommt.
    root_win_p: Option<f64>,
    /// Sims-Beleg dieser Suche (`PREREG_entity_g2_window.md` par.7):
    /// Knotenart (`net_mcts::node_kind_of`), Budget, gelaufene
    /// Wurzel-Simulationen. Nur `NetSelfPlayAgent` mit echter Suche.
    search_sims: Option<(crate::net_mcts::NodeKind, u32, u64)>,
    /// completed-Q je Wurzelkandidat (nur `NetSelfPlayAgent`, sonst leer).
    root_child_q: Vec<f64>,
    /// Wird als `policy_target_valid` in den Record geschrieben. `None` = Feld
    /// fehlt (Bestandsverhalten, Ziel gilt als gueltig). Zwei Quellen, die sich
    /// nie ueberschneiden: der PCR-Muenzwurf im `NetSelfPlayAgent` (nur
    /// `--mode network`) und der v2-Vorzug im `HeuristicSelfPlayAgent` (nur
    /// `--mode mcts`). Frueher `pcr_is_full` -- der Name log, seit der zweite
    /// Schreiber dazukam.
    policy_target_valid: Option<bool>,
    /// Vorzugs-Kandidat der Bauer-Kette, falls einer existierte -- fuer den
    /// Spaltenbau-Trace des Arena-Pfads (`column_build_trace`).
    vorzug: Option<Action>,
    /// #16 (Code-Review 2026-09-26): `true` GENAU DANN, wenn die Suche keine
    /// brauchbare Besuchsverteilung lieferte und der Zug eine rein zufaellige
    /// legale Aktion ist (Rueckfall in [`drafting_policy`] bzw.
    /// [`net_drafting_policy_with_fallback_flag`]). Das Policy-Ziel ist dann
    /// eine Eins auf diesem Zufallszug. Wird als Record-Feld
    /// `fallback_random_action: true` geschrieben -- NUR in diesem Fall, sonst
    /// fehlt das Feld (byte-identisch zum Bestand).
    fallback_random_action: bool,
    /// PREREG_targeted_branching.md par.7: Policy-Diskrepanz
    /// `KL(completed-Q-Ziel || Prior)` an der Wurzel der Suche dieses
    /// Entscheids. `Some` NUR bei `MOSAIC_EXCURSION_KL_WEIGHT=1` UND echter
    /// Netzsuche (`NetSelfPlayAgent`, mehr als eine legale Aktion, kein
    /// Vorzug, kein Rueckfall); sonst `None`. Wird NICHT in den Record
    /// geschrieben -- nur das Abzweig-Gewicht liest es (und der Abzweig-Record
    /// des Ausflugs traegt es als `branch_kl`).
    policy_kl: Option<f64>,
    /// Klasse S (`PREREG_asymmetric_selfplay.md` par.3, FS3): `own_q_gap` der
    /// Stoerer-Suche -- `max_c Q_own(c) - Q_own(Suchzug)` ueber die Wurzelkinder
    /// mit mindestens N_min Besuchen (`net_mcts::RootOwnStats::own_q_gap`).
    /// `Some` NUR bei gesetztem Seiten-Blend und echter Suche (mehr als eine
    /// legale Aktion, kein Vorzug, kein Rueckfall, kein Runde-5-Loeser); wird
    /// dann als Record-Feld `own_q_gap` geschrieben. Bezugszug ist der Zug DER
    /// SUCHE (vor einer Weg-C-Abweichung), weil das Policy-Ziel des Records aus
    /// dieser Suche stammt.
    own_q_gap: Option<f64>,
    /// Klasse S, Modus B (`PREREG_asymmetric_selfplay.md` par.5c):
    /// `(aggr_opp_drop_pts, aggr_switched)` der lexikografischen Wurzelwahl
    /// (`net_mcts::DisruptorPick`). `Some` NUR in Modus B bei echter Suche mit
    /// Einzelbaum und belegten Gegnerpunkten; dann als Record-Felder
    /// `aggr_opp_drop_pts` und `aggr_switched` geschrieben.
    aggr_disruptor: Option<(f64, bool)>,
}

impl DraftingDecision {
    /// Arena-Entscheid ohne Aufzeichnungs-Nebenprodukte.
    fn plain(chosen: Action) -> Self {
        DraftingDecision {
            chosen,
            policy: None,
            root_q: None,
            root_win_p: None,
            search_sims: None,
            root_child_q: Vec::new(),
            policy_target_valid: None,
            vorzug: None,
            fallback_random_action: false,
            policy_kl: None,
            own_q_gap: None,
            aggr_disruptor: None,
        }
    }
}

/// #16: Record-Feld des Such-Rueckfalls. `Some(true)` nur bei ausgeloestem
/// Rueckfall, sonst `None` = kein Feld (Muster
/// `return_order_randomized_field`).
fn fallback_random_action_field(fired: bool) -> Option<Value> {
    fired.then(|| json!(true))
}

/// Zugquelle EINES Spielers fuer die Drafting-Phase der vereinheitlichten
/// Schleife (Prereg §2: Heuristik-MCTS / Netz-Suche / Netz-Suche+Vorzug als
/// Trait-Objekt). Die Schleife reicht den bereits abgeleiteten Such-RNG
/// (`derive_search_seed`, PREREG_search_rng_split.md) und den 1-basierten
/// Halbzug-Zaehler (`move_number`, nur fuer τ-Annealing relevant) herein.
trait DraftingAgent {
    fn decide(
        &self,
        state: &GameState,
        actions: &[Action],
        search_rng: &mut StdRng,
        move_number: u64,
    ) -> DraftingDecision;
}

/// Heuristik-MCTS mit aktionsabhaengiger Temperatur + Policy-Aufzeichnung
/// (Port self_play.py:172) -- die Zugquelle von `play_one_game`.
struct HeuristicSelfPlayAgent {
    base_sims: u32,
    c: f64,
    /// Heuristik-Variante fuer die DRAFTING-Entscheidung -- dieselbe Rolle wie
    /// in `HeuristicArenaAgent`. Bis 2026-08-25 fehlte dieses Feld beim
    /// Vorgaenger hv2, und der Lehrer kam im Self-Play deshalb gar nicht an:
    /// die Variante erreichte nur den Tiling-Schritt, ein `v2huelle`-Korpus war
    /// bitgleich mit `v1`.
    variant: crate::mcts::HeuristicVariant,
}

impl DraftingAgent for HeuristicSelfPlayAgent {
    fn decide(
        &self,
        state: &GameState,
        actions: &[Action],
        search_rng: &mut StdRng,
        _move_number: u64,
    ) -> DraftingDecision {
        // hv3-Vorzug ZUERST: Praeferenz statt Verbot, greift nur bei einem
        // LEGALEN Zug, sonst entscheidet die Suche frei. Ein Beschneiden der
        // Aktionsmenge war gemessen spielzerstoerend (PREREG_provocation.md
        // par.7/par.9, Endstand 6-15 statt 47,80).
        //
        // Der Vorzug bleibt ein Override und wandert NICHT als Prior in die
        // Suche -- das waere ein Agent, den niemand gemessen hat, und die
        // Suche koennte genau die Spaltenvollendungen wieder wegoptimieren,
        // fuer die der Korpus da ist.
        let preferred = if self.variant.is_hv3() {
            crate::plate_builder_v3::drafting_preference(state).filter(|a| actions.contains(a))
        } else {
            None
        };
        if let Some(a) = preferred {
            // Das Policy-Ziel waere hier eine reine Eins auf dem erzwungenen
            // Zug -- ein Ziel, das nicht aus der Suche stammt. Der Record
            // traegt es, wird aber als policy-ungueltig markiert; die
            // Value-Labels bleiben gueltig (dieselbe Bauform wie beim
            // PCR-Muenzwurf des Netz-Agenten).
            let entry = json!({ "action": action_to_env_dict(state, &a), "prob": 1.0 });
            return DraftingDecision {
                policy: Some(vec![entry]),
                policy_target_valid: Some(false),
                vorzug: Some(a.clone()), // konvention-ok: Bestandsfeld von DraftingDecision
                ..DraftingDecision::plain(a)
            };
        }
        let n = actions.len();
        // Aktionsabhängige Temperatur (Port self_play.py:172) -- seit
        // PREREG_v25_window.md par.14 in `action_temp_for` zentralisiert,
        // damit Heuristik- und Netz-Pfad (Knopf `MOSAIC_ACTION_TEMP`)
        // nachweislich dieselbe Staffel fahren. Werte unveraendert:
        // n > 50 -> 0,7; n > 15 -> 0,4; sonst 0,15.
        let temp = action_temp_for(n);
        let (chosen, policy, fallback) = if n == 1 {
            let a = actions[0].clone();
            let entry = json!({ "action": action_to_env_dict(state, &a), "prob": 1.0 });
            (a, vec![entry], false)
        } else {
            drafting_policy(state, actions, self.base_sims, self.c, temp, search_rng, self.variant)
        };
        DraftingDecision {
            policy: Some(policy),
            // #16: beim Rueckfall ist das Ziel eine Eins auf dem Zufallszug --
            // als policy-ungueltig markieren (Muster Startkuppel-Streuung:
            // `policy_target_valid=false` PLUS eigene Flagge, weil die Kette
            // mit `MOSAIC_IGNORE_POLICY_TARGET_VALID=1` faehrt). Ohne Rueckfall
            // `None` wie bisher.
            policy_target_valid: fallback.then_some(false),
            fallback_random_action: fallback,
            ..DraftingDecision::plain(chosen)
        }
    }
}

/// Heuristik-MCTS-Arena-Gegner (argmax, keine Aufzeichnung, KEIN Vorzug --
/// die Heuristik-Seite von `play_net_game` kennt die Bauer-Knoepfe nicht).
struct HeuristicArenaAgent {
    base_sims: u32,
    c: f64,
    /// Heuristik-Variante fuer die DRAFTING-Entscheidung. `Hv1` an jeder
    /// Bestandsstelle (die Konstruktoren setzen es dort explizit).
    variant: crate::mcts::HeuristicVariant,
}

/// Die Drafting-Entscheidung der Heuristik-Arena-Seite -- als FREIE Funktion,
/// damit der Worker-Pfad sie aufrufen kann, ohne sie nachzubauen.
///
/// Gegenstueck zu [`net_arena_choose_action`] und aus demselben Grund
/// herausgeloest: `net_arena_choice_state_json` ruft ausdruecklich "GENAU die
/// Funktion, die auch `NetArenaAgent::decide` verwendet, keine zweite
/// Auswahl-Logik". Fuer die Heuristik gab es diese Funktion bis 2026-08-26
/// nicht -- die Logik lag im `decide`-Rumpf und war damit nur ueber den
/// Agenten erreichbar. Ein eingefrorenes Heuristik-Artefakt braucht sie aber
/// von aussen (Nutzer-Auftrag: gefrorene Agenten spielen gegeneinander).
///
/// Reine Extraktion, kein Verhaltenswechsel: derselbe Rumpf, derselbe
/// `dynamic_sims`-Aufruf, dieselbe Reihenfolge (v2-Vorzug ZUERST, dann Suche).
pub(crate) fn heuristic_arena_choose_action(
    state: &GameState,
    actions: &[Action],
    search_rng: &mut StdRng,
    base_sims: u32,
    c: f64,
    variant: crate::mcts::HeuristicVariant,
) -> Action {
    if actions.len() == 1 {
        return actions[0].clone();
    }
    let s = dynamic_sims(base_sims, actions.len());
    // hv3-Vorzug ZUERST -- Praeferenz statt Verbot, greift nur bei einem
    // LEGALEN Zug, sonst entscheidet die Suche frei. Bei `Hv1` ist der
    // `unwrap_or_else`-Zweig der EINZIGE gelaufene Code: bitidentischer
    // Bestand, kein zusaetzlicher Aufruf, keine Zufallszahl.
    let preferred = if variant.is_hv3() {
        crate::plate_builder_v3::drafting_preference(state).filter(|a| actions.contains(a))
    } else {
        None
    };
    preferred.unwrap_or_else(|| {
        crate::mcts::search_drafting_action_with_variant(state, s, c, search_rng, variant)
            .unwrap_or_else(|| actions[0].clone())
    })
}

impl DraftingAgent for HeuristicArenaAgent {
    fn decide(
        &self,
        state: &GameState,
        actions: &[Action],
        search_rng: &mut StdRng,
        _move_number: u64,
    ) -> DraftingDecision {
        DraftingDecision::plain(heuristic_arena_choose_action(
            state, actions, search_rng, self.base_sims, self.c, self.variant,
        ))
    }
}

/// Netz-Gumbel-Suche fuer Arena-Partien (argmax, keine Aufzeichnung).
/// `vorzug` ist die EXPLIZITE Seitigkeits-Konfiguration des Bauer-Vorzugs
/// (Prereg §3.4): `play_net_game` setzt ihn NUR auf der Netz-Seite
/// (einseitig -- die Heuristik-Gegenseite ist ohnehin ein anderer Agent),
/// `play_net_vs_net_game` auf BEIDEN Seiten (beidseitig). Kein Pfad-Zufall
/// mehr, sondern Konstruktor-Argument.
struct NetArenaAgent<'n> {
    net: &'n Net,
    base_sims: u32,
    c_puct: f64,
    vorzug: bool,
    /// PREREG_agent_encapsulation.md par.3/par.4 (Welle 1, Pilot): pro-Seite
    /// Suchkonfiguration (Welle 1: nur `implicit_minimax_alpha`). Aufloesung
    /// Spec-Datei -> `SearchConfig` bzw. `None` -> `SearchConfig::from_env()`
    /// passiert BEIM AUFRUFER (`play_net_game`/`play_net_vs_net_game`), hier
    /// liegt nur noch der fertige Wert.
    search_config: crate::net_mcts::SearchConfig,
    /// `PREREG_tree_reuse.md` par.2 (ENTWURF): der Suchbaum des letzten
    /// eigenen Entscheids, gehalten fuer die naechste Suche dieser Seite. Lebt
    /// so lange wie der Agent, also eine Partie. Bei `search_config.tree_reuse
    /// == false` bleibt er `None` und wird nie beruehrt (Bestand).
    retained_tree: std::cell::RefCell<Option<crate::net_mcts::RetainedTree>>,
}

impl DraftingAgent for NetArenaAgent<'_> {
    fn decide(
        &self,
        state: &GameState,
        actions: &[Action],
        search_rng: &mut StdRng,
        _move_number: u64,
    ) -> DraftingDecision {
        let vorzug_kandidat = if actions.len() == 1 {
            None
        } else if self.vorzug {
            builder_drafting_preference(state)
        } else {
            None
        };
        let chosen = if self.search_config.tree_reuse {
            // PREREG_tree_reuse.md par.2: derselbe Auswahlweg, nur mit dem
            // gehaltenen Baum dieser Seite.
            let mut retained = self.retained_tree.borrow_mut();
            net_arena_choose_action_with_tree(
                self.net,
                state,
                actions,
                search_rng,
                self.base_sims,
                self.c_puct,
                self.vorzug,
                &self.search_config,
                Some(&mut *retained),
            )
        } else {
            net_arena_choose_action(
                self.net, state, actions, search_rng, self.base_sims, self.c_puct, self.vorzug, &self.search_config,
            )
        };
        DraftingDecision { vorzug: vorzug_kandidat, ..DraftingDecision::plain(chosen) }
    }
}

/// PREREG_agent_encapsulation.md par.8 (Welle 3): DIE Auswahl-Logik hinter
/// `NetArenaAgent::decide`, als eigenstaendige Funktion -- damit sie sowohl
/// von der Live-Schleife (`unified_game_loop`) als auch von
/// `RefereeGame::drafting_decide_and_apply_inprocess` (`referee.rs`) mit
/// GARANTIERT identischem Verhalten aufgerufen wird (keine zweite Kopie der
/// Bauer-Vorzug/Ein-Aktion-Kurzschluss/Sims-Skalierungs-Logik). Reiner
/// Auszug, KEIN Verhaltensunterschied zum bisherigen `decide`-Koerper.
pub(crate) fn net_arena_choose_action(
    net: &Net,
    state: &GameState,
    actions: &[Action],
    search_rng: &mut StdRng,
    base_sims: u32,
    c_puct: f64,
    vorzug: bool,
    search_config: &SearchConfig,
) -> Action {
    net_arena_choose_action_with_tree(
        net, state, actions, search_rng, base_sims, c_puct, vorzug, search_config, None,
    )
}

/// Rumpf von [`net_arena_choose_action`] mit optionalem gehaltenem Suchbaum
/// (`PREREG_tree_reuse.md` par.2, ENTWURF). `retained == None` ist der Bestand
/// Zeile fuer Zeile (`net_search_drafting_action`); `Some` nimmt den Reuse-
/// Einstieg `net_mcts::net_search_drafting_action_reuse`, der den Baum
/// verbraucht und ersetzt. Ein-Aktion-Kurzschluss und Bauer-Vorzug suchen nicht
/// und lassen den Baum stehen; der naechste Entscheid sucht seinen Treffer ueber
/// den Zustand (`net_mcts::take_reuse_start`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn net_arena_choose_action_with_tree(
    net: &Net,
    state: &GameState,
    actions: &[Action],
    search_rng: &mut StdRng,
    base_sims: u32,
    c_puct: f64,
    preference: bool,
    search_config: &SearchConfig,
    retained: Option<&mut Option<crate::net_mcts::RetainedTree>>,
) -> Action {
    if actions.len() == 1 {
        return actions[0].clone();
    }
    let preference_candidate = if preference { builder_drafting_preference(state) } else { None };
    // par.5b (`PREREG_r5_net_vs_solver.md`): eigene Runde-5-Sims dieser Seite,
    // par.4d (`PREREG_entity_search_generations.md`): eigene Sims je Runde 1-4;
    // bei ungesetzten Feldern exakt `base_sims` (Bestand).
    let base = crate::net_mcts::round_adjusted_base_sims(state, base_sims, search_config);
    let s = net_effective_sims(base, actions.len());
    preference_candidate
        .or_else(|| {
            // par.4d Arm R2: Beleg je Knotenart (Budget `s`, gelaufene
            // Simulationen als Differenz des thread-lokalen Zaehlers). Reine
            // Zaehlung; ausgegeben nur, wenn eine Seite `node_kind_net_sims` setzt.
            let before = crate::net_mcts::search_simulations_executed();
            let chosen = match retained {
                None => net_search_drafting_action(net, state, s, c_puct, false, search_rng, search_config),
                Some(tree) => crate::net_mcts::net_search_drafting_action_reuse(
                    net, state, s, c_puct, search_rng, search_config, tree,
                ),
            };
            let executed = crate::net_mcts::search_simulations_executed() - before;
            crate::net_mcts::note_node_sims(state, actions, search_config, s, executed);
            chosen
        })
        .unwrap_or_else(|| actions[0].clone())
}

/// Netz-Suche des Produktions-Self-Plays: Policy-Targets (Gumbel completed-Q),
/// Root-Q-/root_child_q-Logging, PCR-Muenzwurf, τ-Annealing UND Bauer-Vorzug.
/// `vorzug` explizit wie bei [`NetArenaAgent`] -- `play_net_self_play_game`
/// setzt ihn beidseitig (beide Seiten SIND das Netz, PREREG_ownership_corpus.md
/// §3.1). Der Vorzugs-Kandidat wird BEWUSST VOR dem Ein-Aktion-Kurzschluss
/// berechnet (Bestandsreihenfolge seit 5992f38 -- die Bauer-Module fuehren
/// thread-lokalen Entscheidungs-Zustand, die Aufruf-Reihenfolge bleibt
/// deshalb exakt erhalten). Bei Uebersteuerung ist das Policy-Ziel ein
/// DEMONSTRATIONS-Target: ein-hot auf die uebersteuernde Aktion (prob=1.0),
/// exakt dieselbe Konvention wie der Ein-Aktion-Kurzschluss; `root_q`/
/// `root_child_q` bleiben leer (keine echte Suche gelaufen), beide Felder
/// sind als optional dokumentiert.
struct NetSelfPlayAgent<'n> {
    net: &'n Net,
    base_sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    deterministic: bool,
    pcr_full_prob: Option<f64>,
    pcr_cheap_sims: u32,
    vorzug: bool,
    /// PREREG_agent_encapsulation.md par.3/par.4 (Welle 1, Pilot): siehe
    /// `NetArenaAgent`s gleichnamiges Feld -- Self-Play (item 3 der Prereg-
    /// Spezifikation) nutzt EIN Spec fuer beide Seiten (beide Seiten SIND
    /// dasselbe Netz).
    search_config: crate::net_mcts::SearchConfig,
    /// Weg B (`PREREG_start_position_seeding.md` par.9f): Ausflug-eigener
    /// τ-Umschaltpunkt, RELATIV zu diesem Agenten (siehe
    /// [`excursion_tau_argmax_override`]). Beim Ausflug `Some(1)` -- ab
    /// seinem ersten Halbzug argmax. `None` (alle uebrigen Aufrufer) ->
    /// `net_drafting_policy` faellt auf das GLOBALE
    /// `MOSAIC_TAU_ARGMAX_FROM_MOVE` zurueck (Weg A, byte-identisches
    /// Bestandsverhalten).
    tau_argmax_override: Option<usize>,
}

impl DraftingAgent for NetSelfPlayAgent<'_> {
    fn decide(
        &self,
        state: &GameState,
        actions: &[Action],
        search_rng: &mut StdRng,
        move_number: u64,
    ) -> DraftingDecision {
        // Task #14 (PCR): pro echtem Entscheid (>1 legale Aktion) EIN
        // Muenzwurf aus `search_rng` -- nur gezogen, wenn PCR aktiv ist
        // (siehe `pcr_decide_full`-Doku; `None` laesst den RNG unberuehrt).
        let pcr_is_full: Option<bool> = pcr_decide_full(self.pcr_full_prob, actions.len(), search_rng);
        // par.5b (`PREREG_r5_net_vs_solver.md`): eigene Runde-5-Sims ersetzen
        // die VOLLEN Sims; ein PCR-Billigzug bleibt billig. Dasselbe fuer die
        // Sims je Runde 1-4 (par.4d, `round_net_sims`). Bei ungesetzten
        // Feldern exakt `self.base_sims` (Bestand). Billigzug: ohne Spec-Feld
        // `pcr_cheap_node_kinds` exakt `self.pcr_cheap_sims` (Bestand), mit
        // Feld das Billig-Budget nur am Hauptentscheid, Teilknoten und Runde 5
        // nach Spec (`PREREG_entity_search_generations.md` par.6b Nachtrag).
        let effective_sims = match pcr_is_full {
            Some(false) => crate::net_mcts::pcr_cheap_base_sims(state, self.pcr_cheap_sims, &self.search_config),
            _ => crate::net_mcts::round_adjusted_base_sims(state, self.base_sims, &self.search_config),
        };
        let vorzug_kandidat = if self.vorzug { builder_drafting_preference(state) } else { None };
        // Sechster Wert (PREREG_targeted_branching.md par.7): Policy-Diskrepanz,
        // nur aus einer echten Suche und nur bei aktivem Knopf `Some`.
        // Siebter Wert (Klasse S): `own_q_gap`, nur bei Seiten-Blend und echter Suche.
        // Achter Wert (Klasse S, Modus B, par.5c): die lexikografische Wurzelwahl.
        let mut root_win_p = None;
        let mut search_sims = None;
        let (chosen, policy, root_q, root_child_q, fallback, policy_kl, own_q_gap, disruptor) = if actions.len() == 1 {
            let a = actions[0].clone();
            let e = json!({ "action": action_to_env_dict(state, &a), "prob": 1.0 });
            (a, vec![e], None, Vec::new(), false, None, None, None)
        } else if let Some(a) = vorzug_kandidat.clone() {
            let e = json!({ "action": action_to_env_dict(state, &a), "prob": 1.0 });
            (a, vec![e], None, Vec::new(), false, None, None, None)
        } else {
            // g2-Record-Felder (`PREREG_entity_g2_window.md` par.7): zweiter
            // Wurzelwert und Sims-Beleg je Knotenart. Reines Auslesen, kein
            // RNG-Zug, kein Einfluss auf Zug oder Ziel.
            let _ = crate::net_mcts::take_last_root_win_p();
            let sims_before = crate::net_mcts::search_simulations_executed();
            // Task #80/#81: Kostenprofil-Kategorie (a) -- Gumbel-Suche der
            // tatsaechlich gespielten Zuege; `timed()` ist ohne
            // `clone_profiling`-Feature ein No-Op (siehe profiling.rs).
            let out = crate::profiling::with_category(crate::profiling::Category::Gumbel, || {
                crate::profiling::timed(crate::profiling::note_gumbel_move_ns, || {
                    net_drafting_policy_with_own_gap(
                        self.net, state, actions, effective_sims, self.c_puct, search_rng,
                        self.add_root_noise, self.deterministic, move_number,
                        self.tau_argmax_override, &self.search_config,
                    )
                })
            });
            root_win_p = crate::net_mcts::take_last_root_win_p();
            search_sims = Some((
                crate::net_mcts::node_kind_of(actions),
                net_effective_sims(effective_sims, actions.len()),
                crate::net_mcts::search_simulations_executed() - sims_before,
            ));
            out
        };
        DraftingDecision {
            chosen,
            policy: Some(policy),
            root_q,
            root_win_p,
            search_sims,
            root_child_q,
            // #16: beim Such-Rueckfall ist das Ziel ungueltig, unabhaengig vom
            // PCR-Wurf (Muster Startkuppel-Streuung). Ohne Rueckfall exakt der
            // Bestandswert `pcr_is_full`.
            policy_target_valid: if fallback { Some(false) } else { pcr_is_full },
            vorzug: vorzug_kandidat,
            fallback_random_action: fallback,
            policy_kl,
            own_q_gap,
            aggr_disruptor: disruptor.map(|p| (p.opp_drop_pts, p.switched)),
        }
    }
}

/// Rundenuebergangs-Label-Konfiguration (rtv/bootstrap) der vereinheitlichten
/// Schleife -- `Some` NUR in den Self-Play-Pfaden mit Netz (`play_one_game`
/// mit `net: Some(..)`, `play_net_self_play_game`). `profiled` schaltet die
/// Task-#80/#81-Kostenkategorien zu (nur der Produktionspfad hatte sie).
struct LabelSamplingConfig<'n> {
    net: &'n Net,
    record_rtv: bool,
    profiled: bool,
    /// Exploiter-Gegner (PREREG_asymmetric_selfplay.md par.7, Bauplan D4):
    /// `Some` = die Records der Gegner-Seite (`GameLoopConfig::opponent_side`) bekommen ein EIGENES
    /// Bootstrap-Label aus dem Netz dieser Seite. `None` = Bestand (EIN Label je
    /// Runde fuer beide Seiten aus `net`).
    opponent: Option<OpponentLabels<'n>>,
}

/// Bootstrap-Label der Gegner-Netz-Seite. Zieht IMMER aus dem abgeleiteten
/// Label-Strom ([`label_rng`]) mit demselben Seed wie das Primaer-Label unter
/// `MOSAIC_LABEL_RNG_SPLIT` (gemeinsame Zufallszahlen: bei gleichen Gewichten
/// gleiche Werte); der Partie-RNG wird nie beruehrt. `needed = false` (die
/// Gegner-Seite schreibt keine Records): kein Sampling.
#[derive(Clone, Copy)]
struct OpponentLabels<'n> {
    net: &'n Net,
    needed: bool,
}

// ── #13: eigener Zufallsstrom fuer das Label-Sampling ────────────────────────
//
// ANLASS (`evaluations/review/code_review_2026-09-26_verification.md` #13):
// rtv- und Bootstrap-Labels zogen aus dem PARTIE-`rng`. Ihre Schleifen haben
// Wanduhr-Deckel (`round_transition.rs::sample_round_transition_value`,
// `round_transition_deep.rs`), und die "ehrlichen Deckel" machen zwar den
// WERT bei Feuern deterministisch, nicht aber die ANZAHL der gezogenen
// Zufallszahlen. Danach treibt derselbe `rng` den `EndTiling`-Refill der
// naechsten Runde: feuert ein Deckel (Nebenlast, Drosselung), wird die Partie
// ab Runde 2 eine andere. Mechanismus am Code belegt (Review #13), die
// Wirkung ist Herleitung.
//
// FIX: hinter `MOSAIC_LABEL_RNG_SPLIT` zieht das Label-Sampling aus einem
// EIGENEN, aus dem Partie-Seed abgeleiteten Strom (Muster
// `PREREG_search_rng_split.md`: `derive_search_seed(game_seed ^ DISTINGUISHER,
// counter)`). Je Runde und je Label-Art ein frischer Strom -- auch ein
// feuernder rtv-Deckel verschiebt so die Bootstrap-Ziehung derselben Runde
// nicht. Der Partie-`rng` sieht bei aktivem Knopf KEINE Label-Ziehung mehr;
// sein Verbrauch haengt damit nicht mehr an der Wanduhr.
//
// DEFAULT AUS = BYTE-IDENTISCH: ohne Knopf laufen exakt dieselben Aufrufe mit
// demselben `rng` wie vorher (die Helfer unten sind reine Auszuege). Mit Knopf
// aendern sich die Self-Play-Bytes (andere Label-Stichproben UND ein anderer
// Refill-Strom ab Runde 2), darum Knopf statt stiller Umstellung.

/// Stromindex des Label-Samplings. EIGENER Wert, gegen alle Distinguisher im
/// Baum gegrept (Stand 2026-09-26: `RETURN_ORDER_SEED_DISTINGUISHER`,
/// `RETURN_ORDER_NODE_SEED_DISTINGUISHER`, `DEVIATE_SEED_DISTINGUISHER`,
/// `EXCURSION_SEED_DISTINGUISHER`, die lokale Konstante in
/// `asym_preference_side`, `net_mcts::MOON_ORDER_SEARCH_SEED_DISTINGUISHER`,
/// `round_transition::ROUND_TRANSITION_LEAF_SEED_DISTINGUISHER`,
/// `tie_mirror::TIE_MIRROR_SEED_DISTINGUISHER` sowie die kurzen XOR-Werte
/// `0x5EED`/`0xBEEF` in `round_transition.rs` und `0xDEB0_6DEB_06DE_B06D` in
/// `py.rs`). Bewacht von `label_seed_distinguisher_is_unique`.
const LABEL_SEED_DISTINGUISHER: u64 = 0x1ABE_15A3_5EED_C0DE;

/// Label-Art im Zaehler-Argument: rtv und Bootstrap bekommen je Runde
/// getrennte Stroeme (`counter = runde * LABEL_STREAMS_PER_ROUND + art`).
const LABEL_STREAM_RTV: u64 = 0;
const LABEL_STREAM_BOOTSTRAP: u64 = 1;
const LABEL_STREAMS_PER_ROUND: u64 = 2;

/// `MOSAIC_LABEL_RNG_SPLIT`: `"1"` schaltet den eigenen Label-Strom ein,
/// `"0"`/leer/ungesetzt aus, alles andere aus mit Warnung ([`read_flag01_env`],
/// Code-Review 2026-10-02 Befund 21; vorher schaltete JEDER nicht-leere Wert
/// ausser `"0"` ein). Default aus (= Bestand, byte-identisch).
/// Prozessweit gecacht (OnceLock): die Variable MUSS vor dem ersten Lesen
/// gesetzt sein, gleiche Regel wie `return_order_random_p`.
pub(crate) fn label_rng_split_enabled() -> bool {
    #[cfg(test)]
    if let Some(v) = LABEL_RNG_SPLIT_OVERRIDE.with(|c| c.get()) {
        return v;
    }
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_flag01_env("MOSAIC_LABEL_RNG_SPLIT", false))
}

#[cfg(test)]
thread_local! {
    /// Test-Override fuer [`label_rng_split_enabled`] -- thread-lokal, Muster
    /// `ROOT_CHILD_Q_OVERRIDE` (net_mcts.rs): die Exploiter-Tests (par.7) brauchen
    /// den Label-Strom AN, ohne die prozessweite OnceLock-Variable fuer alle
    /// parallelen Test-Threads festzulegen.
    static LABEL_RNG_SPLIT_OVERRIDE: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Nur Tests: setzt (oder mit `None` loescht) den Label-Strom-Schalter fuer DIESEN Thread.
#[cfg(test)]
pub(crate) fn set_label_rng_split_for_test(v: Option<bool>) {
    LABEL_RNG_SPLIT_OVERRIDE.with(|c| c.set(v));
}

/// Der abgeleitete Label-Strom EINER Label-Ziehung (Runde `round`, Art
/// `stream`). Reine Funktion von `(game_seed, round, stream)`.
fn label_rng(game_seed: u64, round: u32, stream: u64) -> StdRng {
    StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(
        game_seed ^ LABEL_SEED_DISTINGUISHER,
        (round as u64) * LABEL_STREAMS_PER_ROUND + stream,
    ))
}

/// `Some(strom)` bei aktivem Split, sonst `None` (dann nimmt der Aufrufer den
/// Partie-`rng`, Bestand). Bei `split = false` wird nichts abgeleitet.
fn split_label_rng(split: bool, game_seed: u64, round: u32, stream: u64) -> Option<StdRng> {
    split.then(|| label_rng(game_seed, round, stream))
}

/// rtv-Label einer Runde -- reiner Auszug aus `unified_game_loop` (dieselben
/// Aufrufe, dieselbe Profiling-Klammer), damit er mit Partie- ODER Label-Strom
/// laufen kann.
fn sample_rtv_label<R: Rng + ?Sized>(
    lbl: &LabelSamplingConfig<'_>,
    round_before: u32,
    pre: &crate::round_transition::PreChanceState,
    rng: &mut R,
) -> [f64; 2] {
    if lbl.profiled {
        crate::profiling::with_category(crate::profiling::Category::Rtv, || {
            crate::profiling::timed(crate::profiling::note_rtv_ns, || {
                sample_round_transition_for_round(round_before, pre, lbl.net, rng)
            })
        })
    } else {
        sample_round_transition_for_round(round_before, pre, lbl.net, rng)
    }
}

/// Bootstrap-Label einer Runde -- reiner Auszug wie [`sample_rtv_label`].
fn sample_bootstrap_label<R: Rng + ?Sized>(
    lbl: &LabelSamplingConfig<'_>,
    pre: &crate::round_transition::PreChanceState,
    rng: &mut R,
) -> [f64; 2] {
    if lbl.profiled {
        crate::profiling::with_category(crate::profiling::Category::Bootstrap, || {
            crate::profiling::timed(crate::profiling::note_bootstrap_ns, || {
                crate::round_transition_deep::bootstrap_value_after_rounds(
                    pre, lbl.net,
                    crate::round_transition_deep::BOOTSTRAP_HORIZON_ROUNDS,
                    rng,
                )
            })
        })
    } else {
        crate::round_transition_deep::bootstrap_value_after_rounds(
            pre, lbl.net,
            crate::round_transition_deep::BOOTSTRAP_HORIZON_ROUNDS,
            rng,
        )
    }
}

/// Ausgabe-Modus der Schleife.
enum LoopMode<'a> {
    /// Trainings-Records je Schritt inkl. Endergebnis-Stempel
    /// (`play_one_game`, `play_net_self_play_game`).
    Records { game_id: &'a str },
    /// EIN Summary-JSON je Partie (`play_net_game`, `play_net_vs_net_game`);
    /// `log_games=true` haengt `game_seed`/`first_player`/`names`/`log` an
    /// (Log-Paritaet zu server.py/analyze_game_log.py, Auftrag 2026-08-11).
    Summary { log_games: bool },
}

/// Konfiguration EINES Spielers (Brett-Index = Array-Index in
/// [`GameLoopConfig::players`]).
#[derive(Clone, Copy)]
struct PlayerLoopConfig<'a> {
    agent: &'a dyn DraftingAgent,
    /// Netz fuer die Tiling-Phase (`resolve_tiling_step`) -- `None` = reiner
    /// DFS-Solver. Task #20: in `play_net_game` NUR die Netz-Seite, in
    /// `play_net_vs_net_game`/`play_net_self_play_game` beide, in
    /// `play_one_game` keine (dessen Zuege bleiben komplett Heuristik).
    tiling_net: Option<&'a Net>,
    /// K3 (d), `PREREG_geometric_envelope.md` par.8.3: `W_TILE` und Profil
    /// dieser SEITE fuer den Tiling-Entscheid (aus ihrer `SearchConfig`;
    /// Heuristik-Seiten 0,0 = Bestandspfad). Pro Seite, damit ein Netz mit
    /// gegen dasselbe Netz ohne Gelaender messbar ist (kein Spiegelmatch).
    envelope_tiling_w: f64,
    envelope_profile: [f64; 5],
    /// par.8.6: `W_VAL` dieser Seite (Value-Anteil im Tiling-Score).
    envelope_tiling_value_w: f64,
    /// `true` -> `apply_chosen_action` (sequenzielle Stapel-Zieh-Aufloesung,
    /// Netz-Spielpfade), `false` -> `game.apply_drafting` (Heuristik-Seiten;
    /// dort reicht die Einzelaktion, Folge-Entscheidungen kommen ueber den
    /// naechsten Schleifendurchlauf -- Nutzer-Vorgabe, siehe Historie in
    /// `play_net_game`).
    apply_via_chosen_action: bool,
    /// `[SB]`-Trace-Zeilen ins Spiel-Log (Nutzer-Ergaenzung 2026-08-13) --
    /// bisher NUR die Netz-Seite von `play_net_game`; `trace_line` selbst
    /// ist No-Op ohne `MOSAIC_SPALTENBAU_TRACE`/`MOSAIC_SPALTENBAU`.
    column_build_trace: bool,
    /// `PREREG_dome_return_order.md` par.4: Rueckgabe-Reihenfolge der nicht
    /// gewaehlten Kuppelplatten DIESER SEITE (0 Ziehreihenfolge, 1
    /// netzbewertet, 2 Heuristik). Aus ihrer `SearchConfig`; die
    /// Heuristik-Seiten stehen auf 0 (der Anker liest den Knopf nicht, par.4).
    /// Nur wirksam, wo `apply_via_chosen_action` gilt -- die Heuristik-Seiten
    /// gehen ueber `game.apply_drafting` und loesen den Stapelzug gar nicht
    /// hier auf. Modus 1 braucht zusaetzlich `tiling_net`, das Netz dieser
    /// Seite.
    return_order_mode: u8,
    /// `PREREG_start_dome_choice.md` par.9c: Startsetzung DIESER SEITE per
    /// Suche statt per Handregel. `None` = Bestand (Handregel) -- so bei
    /// jeder Heuristik-Seite UND bei jeder Netz-Seite mit
    /// `start_by_search == 0` (Default). Gebaut ueber
    /// [`StartSearchParams::for_net`], damit die Bedingung nur an EINER
    /// Stelle steht.
    start_search: Option<StartSearchParams<'a>>,
    /// Heuristik-Variante fuer die TILING-Aufloesung DIESER SEITE
    /// (`resolve_tiling_step_with_variant`). An allen Bestands-Konstruktions-
    /// stellen `Hv1`; nur der hv3-Self-Play setzt `Hv3`.
    heuristic_variant: crate::mcts::HeuristicVariant,
    /// `PREREG_round_transition_search_sampling.md` par.16.10: Netz-
    /// Stichentscheid im Tiling DIESER SEITE (aus ihrer `SearchConfig`).
    /// [`crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT`] (= 1) ist der
    /// Bestand -- die Heuristik-Seiten stehen ebenfalls darauf, bei ihnen ist
    /// der Zweig ohnehin strukturell aus (`tiling_net: None`, also kein
    /// Evaluator, siehe Anker-Befund in par.16.11). Pro Seite, damit ein Netz
    /// MIT gegen dasselbe Netz OHNE Stichentscheid messbar ist.
    net_tiling_tiebreak: u32,
    /// `PREREG_entity_search_generations.md` par.4i S0: Tiling-Abschluss DIESER
    /// SEITE per Netzwert ([`resolve_tiling_step_value_select`]) in Runde 1-4,
    /// aus ihrer `SearchConfig::tiling_value_select`. `false` = Bestand; wirkt
    /// nur mit `tiling_net`. Heuristik-Seiten und Pfade ohne Spec stehen auf
    /// `false`.
    tiling_value_select: bool,
}

impl PlayerLoopConfig<'_> {
    /// Tiling-Knoepfe dieser Seite als Buendel (par.8.3/8.6).
    fn envelope_params(&self) -> crate::envelope::EnvelopeTilingParams {
        crate::envelope::EnvelopeTilingParams {
            w_tile: self.envelope_tiling_w,
            w_val: self.envelope_tiling_value_w,
            profile: self.envelope_profile,
        }
    }
}

/// Gesamt-Konfiguration der vereinheitlichten Schleife.
struct GameLoopConfig<'a> {
    /// Haenger-ALARM: Wanduhr-Deckel je Partie (seit 2026-10-01 nicht mehr
    /// die eigentliche Abbruchbedingung, siehe [`MAX_GAME_STEPS`]). Arena-
    /// Wrapper: [`net_arena_hang_alarm_secs`]; Self-Play-Wrapper: die
    /// Bestandswerte (`heuristic_game_timeout_secs`/`net_game_timeout_secs`,
    /// ggf. + `EXTRA_GAME_TIMEOUT_SECS`), weil der Watchdog daran haengt.
    hang_alarm_secs: u64,
    /// Deterministisches Schrittlimit; alle Produktions-Wrapper setzen
    /// [`MAX_GAME_STEPS`], nur Tests setzen kleinere Werte.
    max_steps: u32,
    /// Such-Seed-Zaehler-Konvention (PREREG_search_rng_split.md):
    /// `true` -> Alle-Schritte-Zaehler `steps` (StartPlacement+Drafting+
    /// Tiling, Arena-Pfade), `false` -> 1-basierter Nur-Drafting-Zaehler
    /// `move_number` (Self-Play-Pfade). Historisch gewachsene Differenz --
    /// hier als explizite Konfiguration getragen, damit die Golden-Records
    /// beider Familien bit-identisch bleiben.
    seed_from_steps: bool,
    /// Seed, mit dem der Aufrufer den Partie-`rng` erzeugt hat (Basis der
    /// `derive_search_seed`-Ableitung; im Summary-Modus zusaetzlich
    /// Log-Metadatum).
    game_seed: u64,
    /// Task #71: Zug-Heartbeat (nur Self-Play-Pfade, sonst `None`).
    move_heartbeat: Option<&'a AtomicU64>,
    /// Rundenuebergangs-Labels (rtv/bootstrap), siehe [`LabelSamplingConfig`].
    labels: Option<LabelSamplingConfig<'a>>,
    mode: LoopMode<'a>,
    players: [PlayerLoopConfig<'a>; 2],
    /// Baustein 1 (`PREREG_asymmetric_curriculum.md` par.5): optionaler
    /// Zaehler, wie oft die Bauer-Vorzugskette ([`builder_drafting_preference`])
    /// je Seite tatsaechlich einen Kandidaten geliefert hat (`DraftingDecision::
    /// vorzug.is_some()`), Index = Spielerindex. `None` (alle Aufrufer ausser
    /// `play_net_self_play_game` unter `MOSAIC_ASYM_VORZUG`) = kein Zaehlen,
    /// keine Nebenwirkung -- byte-identisches Bestandsverhalten. `Cell` statt
    /// `AtomicU64`-Paar: die Schleife laeuft sequenziell in EINEM Thread (kein
    /// Rayon-Zugriff auf denselben Zaehler), gleiche Wahl wie `GAME_WEIGHT`
    /// in net_mcts.rs.
    preference_hits: Option<&'a std::cell::Cell<[u64; 2]>>,
    /// Startpositions-Seeding (`PREREG_start_position_seeding.md` par.3):
    /// `Some(state)` -> die Partie beginnt an DIESEM (bereits
    /// deserialisierten) Zustand statt bei `Game::start`;
    /// `scoring_ids`/`names`/`first_player` der Schleife werden dann
    /// ignoriert, sie stecken im Zustand. `None` (alle Bestandsaufrufer)
    /// = byte-identisches Bestandsverhalten.
    start_state: Option<GameState>,
    /// Weg C (`PREREG_start_position_seeding.md` par.9c): Netz, mit dem die
    /// Kandidaten der EINEN Abweichung je Partie bewertet werden. `Some(net)`
    /// NUR im Netz-Self-Play (`play_net_self_play_game`) -- die Arena-Pfade
    /// und der Heuristik-Self-Play setzen `None` und lesen die
    /// `MOSAIC_DEVIATE_*`-Knoepfe damit gar nicht erst. Auch im Self-Play ist
    /// der Default (`MOSAIC_DEVIATE_PROB=0`) byte-identisch zum Bestand,
    /// siehe [`deviation_site`].
    ///
    /// Zaehlung bei geseedetem Start (`start_state`): `move_number` UND
    /// `round_move_index` beginnen auch dort bei 1, die Abweichungsstelle
    /// zaehlt also ab dem ERSTEN Zug der Fortsetzung, nicht ab dem Anfang
    /// der Ursprungspartie. Bei `round_move_index` heisst das ausserdem:
    /// eine mitten in einer Runde geseedete Fortsetzung zaehlt ihre erste
    /// Entscheidung als Index 1, nicht als den Index, den sie in der
    /// Ursprungspartie haette.
    ///
    /// Je Spielerindex ein Netz (Exploiter-Gegner, PREREG_asymmetric_selfplay.md
    /// par.7): die Kandidaten bewertet das Netz der Seite, die gerade abweicht.
    /// Ohne Gegner tragen beide Eintraege dasselbe Netz (Bestand).
    deviate_net: Option<[&'a Net; 2]>,
    /// Weg B (`PREREG_start_position_seeding.md` par.9f): ist DIESER Aufruf
    /// selbst ein Ausflug? `true` NUR fuer den Ausflug-Aufruf in
    /// `run_net_self_play` -- dann weicht die Schleife an Halbzug
    /// [`EXCURSION_DEVIATION_MOVE`] ERZWUNGEN ab (siehe
    /// [`excursion_deviates_here`]), unabhaengig von `MOSAIC_DEVIATE_PROB`.
    /// `false` (alle uebrigen Aufrufer) = byte-identisches
    /// Bestandsverhalten: der Zweig wird nie betreten, es wird keine
    /// Zufallszahl gezogen.
    is_excursion: bool,
    /// Weg B: meldet zurueck, ob die erzwungene Abweichung TATSAECHLICH
    /// stattgefunden hat. Sie kann ausfallen -- der Vorzugs-Waechter greift
    /// (`d.vorzug.is_some()`), oder `deviation_best_action` findet keinen
    /// Kandidaten (weniger als zwei legale Aktionen, oder nach dem Ausschluss
    /// des Suchzugs bleibt keine uebrig, par.9k). Dann spielt der Ausflug die
    /// Abzweigstellung nur GREEDY nach; weil die Hauptpartie in den
    /// Weg-B-Klassen ebenfalls greedy laeuft (`--tau-argmax-from-move 1`),
    /// waere sein Ergebnis eine exakte DUBLETTE ihrer Fortsetzung. Solche
    /// Ausfluege verwirft der Aufrufer, statt den Korpus mit Kopien zu
    /// fuellen. `None` fuer alle Nicht-Ausflug-Aufrufe.
    excursion_deviated: Option<&'a std::cell::Cell<bool>>,
    /// Weg B (`PREREG_start_position_seeding.md` par.9f): Nebenausgabe des
    /// per gewichtetem Reservoir-Sampling gezogenen Ausflug-Kandidaten
    /// (Cell-Muster wie `preference_hits` oben). Die Schleife BESCHREIBT die
    /// Zelle waehrend des Samplings (siehe `EXCURSION_SEED_DISTINGUISHER`-
    /// Kommentar), der Aufrufer LIEST sie NACH `unified_game_loop`s
    /// Rueckkehr aus (`.take()`). `Some(cell)` NUR im Netz-Self-Play
    /// (`play_net_self_play_game`) -- Arena-Pfade und Heuristik-Self-Play
    /// setzen `None` und lesen die `MOSAIC_EXCURSION_*`-Knoepfe damit gar
    /// nicht erst. Auch im Self-Play ist der Default
    /// (`MOSAIC_EXCURSION_PROB=0`) byte-identisch zum Bestand, siehe
    /// [`excursion_gate`]. Seit PREREG_targeted_branching.md par.7 traegt die
    /// Zelle neben der Stellung die Policy-Diskrepanz der Abzweigstelle
    /// ([`ExcursionBranch`]).
    excursion_branch: Option<&'a std::cell::Cell<Option<ExcursionBranch>>>,
    /// Klasse W (`PREREG_asymmetric_selfplay.md` par.2): `Some` NUR im
    /// Netz-Self-Play bei `MOSAIC_DOME_DICE=1` (und nie im Ausflug, F8). `None`
    /// (alle uebrigen Aufrufer und Default AUS) = byte-identischer Bestand:
    /// kein Ausloeser, kein Record-Feld, keine Diagnosezeile.
    dome_dice: Option<DomeDiceConfig<'a>>,
    /// Klasse S (`PREREG_asymmetric_selfplay.md` par.3/par.3a): Spielerindex
    /// der Stoerer-Seite, `Some` NUR im Netz-Self-Play bei
    /// `MOSAIC_AGGR_SIDE=1` (nie im Ausflug). Die Schleife stempelt daraus
    /// `aggr_side` auf JEDEN Record der Partie; der Seiten-Blend selbst sitzt in
    /// der `SearchConfig` des Stoerer-Agenten. `None` = Bestand, kein Feld.
    aggr_side: Option<usize>,
    /// Stichentscheid-Seite (`PREREG_asymmetric_selfplay.md` par.5e1 Frage 3):
    /// Spielerindex der Seite mit `tau_tiebreak_q`-Modus, `Some` NUR im
    /// Netz-Self-Play bei `MOSAIC_TAU_TIEBREAK_SIDE=1`. Die Schleife stempelt
    /// daraus `tiebreak_side` auf JEDEN Record der Partie; der Modus selbst sitzt
    /// in der `SearchConfig` des Agenten. `None` = Bestand, kein Feld.
    tiebreak_side: Option<usize>,
    /// Exploiter-Gegner (PREREG_asymmetric_selfplay.md par.7): Spielerindex der
    /// Gegner-Netz-Seite, `Some` NUR im Netz-Self-Play bei gesetztem
    /// `MOSAIC_OPPONENT_MODEL`. Die Schleife stempelt daraus `opponent_side` und
    /// je Record `net_label`; die Netze selbst sitzen in `players` und
    /// `deviate_net`. `None` = Bestand, kein Feld.
    opponent_side: Option<usize>,
    /// DAgger-Lehrer (PREREG_entity_search_generations.md par.6): `Some` NUR im
    /// Netz-Self-Play bei gesetztem `MOSAIC_LABEL_MODEL`. Dann bekommt jeder
    /// Drafting-Record (und der gesuchte Start-Record) das Ziel des Lehrers und
    /// jeder Record `label_source`. `None` = Bestand, keine Suche, kein Feld.
    teacher: Option<TeacherConfig<'a>>,
}

/// Ausgabe der vereinheitlichten Schleife (je [`LoopMode`]-Variante).
enum LoopOutput {
    Records(Vec<Value>),
    Summary(Value),
}

/// DIE eine Spielschleife hinter den vier oeffentlichen Einstiegen.
/// Struktur je Phase identisch zu den vorherigen vier Kopien; alle
/// pfadspezifischen Unterschiede kommen als [`GameLoopConfig`] herein.
/// `rng` bleibt NUR fuer echte Spielzustands-Ereignisse zustaendig
/// (`Game::start`, `EndTiling`-Refill, Label-Sampling) -- die Suche zieht
/// aus dem je Entscheid abgeleiteten Such-RNG (PREREG_search_rng_split.md).
fn unified_game_loop<R: Rng + ?Sized>(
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
    // K6 (par.4 K6b): Zaehler der Stapel-Zufallsknoten, gleiche Begruendung.
    let _ = crate::net_mcts::take_stack_chance_diag();
    // par.4i S0: Tiling-Zaehler je Brett und Runde, nur gefuehrt (und am Ende
    // als `[tiling_s0]` geloggt), wenn eine Seite `tiling_value_select` setzt.
    let tiling_s0_flags = [cfg.players[0].tiling_value_select, cfg.players[1].tiling_value_select];
    let tiling_s0_any = tiling_s0_flags[0] || tiling_s0_flags[1];
    let mut tiling_s0_stats: [[TilingRoundStats; 5]; 2] = [[TilingRoundStats { chips_held: -1, ..Default::default() }; 5]; 2];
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
    // Exploiter-Gegner (par.7, Bauplan D4): Bootstrap-Label aus dem Netz der
    // Gegner-Seite, gestempelt nur auf deren Records. Ohne Gegner bleibt die
    // Map leer (Bestand).
    let mut bootstrap_values_opponent: std::collections::HashMap<u32, [f64; 2]> =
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
                    let mut search_rng = StdRng::seed_from_u64(
                        crate::net_mcts::derive_search_seed(cfg.game_seed, seed_ctr),
                    );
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
                        if d.vorzug.is_some() {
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
                        if d.vorzug.is_none() {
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
                    // oben (`d.vorzug.is_none()`): greift der Bauer-/Kuppel-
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
                        if excursion_active && d.vorzug.is_none() {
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
                        Some(t) if recording && d.vorzug.is_none() => Some(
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
                    let (moon_t, state_json) = if recording {
                        let mt = moon_order_target(&game.state, &d.chosen, player, &mut search_rng);
                        (mt, Some(state_to_json(&game.state, true)))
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
                            d.vorzug.as_ref().map(|a| a as &dyn std::fmt::Debug),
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
                                // par.7 (Exploiter, Bauplan D4): Label der Gegner-Seite
                                // aus IHREM Netz, immer aus dem abgeleiteten Strom mit
                                // demselben Seed wie oben (Partie-RNG unberuehrt).
                                if let Some(opp) = lbl.opponent.filter(|o| o.needed) {
                                    let opp_lbl = LabelSamplingConfig {
                                        net: opp.net,
                                        record_rtv: false,
                                        profiled: lbl.profiled,
                                        opponent: None,
                                    };
                                    let mut label_stream = label_rng(cfg.game_seed, round_before, LABEL_STREAM_BOOTSTRAP);
                                    let bv_opp = sample_bootstrap_label(&opp_lbl, &pre, &mut label_stream);
                                    bootstrap_values_opponent.insert(round_before, bv_opp);
                                }
                            }
                        }
                    }
                    if recording {
                        let mut m = Map::new();
                        m.insert("state".into(), state_json.expect("recording setzt state_json"));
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
                        // Klasse S (par.3, FS3): nur Drafting-Records der
                        // Stoerer-Seite mit echter Suche tragen das Feld (sonst
                        // ist `d.own_q_gap` `None`, Bestand ohne Feld).
                        if let Some(gap) = d.own_q_gap {
                            m.insert("own_q_gap".into(), json!(gap));
                        }
                        // Klasse S, Modus B (par.5c): nur wo die lexikografische
                        // Wurzelwahl gegriffen hat (sonst Bestand ohne Feld).
                        if let Some((drop, switched)) = d.aggr_disruptor {
                            m.insert("aggr_opp_drop_pts".into(), json!(drop));
                            m.insert("aggr_switched".into(), json!(switched));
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
                        pcfg.tiling_value_select,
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
                    let vorzug_kandidat_tiling = if pcfg.column_build_trace {
                        crate::plate_builder::tiling_preference(&game.state, pi)
                    } else {
                        None
                    };
                    let round_idx = (game.state.round_number.clamp(1, 5) - 1) as usize;
                    // par.4i S0: Runde 1-4, Netzseite mit gesetztem Feld.
                    let s0_net = pcfg
                        .tiling_net
                        .filter(|_| pcfg.tiling_value_select && (1..=4).contains(&game.state.round_number));
                    let step = match s0_net {
                        Some(n) => {
                            let (step, d) = resolve_tiling_step_value_select(
                                &game.state, pi, n, &pcfg.envelope_params(),
                                pcfg.heuristic_variant, pcfg.net_tiling_tiebreak,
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
                        None => resolve_tiling_step_with_variant(
                            &game.state, pi, pcfg.tiling_net, &pcfg.envelope_params(),
                            pcfg.heuristic_variant, pcfg.net_tiling_tiebreak,
                        ),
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
                            vorzug_kandidat_tiling.as_ref().map(|a| a as &dyn std::fmt::Debug),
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
                "searches={} reused={} retained_visits={} new_sims={}",
                d.searches, d.reused, d.retained_visits, d.new_sims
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
            // Klasse S: `aggr_side` ebenso auf JEDEM Record einer S-Partie.
            let aggr_side: Option<usize> = cfg.aggr_side;
            // par.5e1 Frage 3: `tiebreak_side` ebenso auf JEDEM Record.
            let tiebreak_side: Option<usize> = cfg.tiebreak_side;
            // par.7 (Exploiter): `opponent_side` auf JEDEM Record, `net_label` aus
            // dem `player` des Records; dessen Bootstrap-Label kommt bei der
            // Gegner-Seite aus deren Netz (Bauplan D4).
            let opponent_side: Option<usize> = cfg.opponent_side;
            // DAgger: jeder Record ohne Lehrer-Ziel (Tiling, Handregel- oder
            // gestreute Startsetzung, Vorzugs-Demonstration) traegt "student".
            let teacher_on = cfg.teacher.is_some();
            LoopOutput::Records(
                records
                    .into_iter()
                    .map(|mut m| {
                        if teacher_on && !m.contains_key("label_source") {
                            m.insert("label_source".into(), json!("student"));
                        }
                        if let Some(side) = dice_side {
                            m.insert("dome_dice_side".into(), json!(side));
                        }
                        if let Some(side) = aggr_side {
                            m.insert("aggr_side".into(), json!(side));
                        }
                        if let Some(side) = tiebreak_side {
                            m.insert("tiebreak_side".into(), json!(side));
                        }
                        // `Some(true)` = Record der Gegner-Netz-Seite.
                        let is_opponent_record: Option<bool> = opponent_side.map(|side| {
                            let player = m
                                .get("player")
                                .and_then(|p| p.as_u64())
                                .unwrap_or_else(|| panic!("Record ohne `player` in einer Exploiter-Partie"))
                                as usize;
                            m.insert("opponent_side".into(), json!(side));
                            m.insert("net_label".into(), json!(net_label_for(player, side)));
                            player == side
                        });
                        m.insert("game_id".into(), json!(game_id));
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
                        let bootstrap_source = if is_opponent_record == Some(true) {
                            &bootstrap_values_opponent
                        } else {
                            &bootstrap_values
                        };
                        if let Some(v) = round.and_then(|r| bootstrap_source.get(&(r as u32))) {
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
    };
    let cfg = GameLoopConfig {
        // Self-Play: Bestandswert als Haenger-Alarm (siehe `MAX_GAME_STEPS`-Abschnitt).
        hang_alarm_secs: heuristic_game_timeout_secs(base_sims)
            + if net.is_some() { crate::round_transition_deep::EXTRA_GAME_TIMEOUT_SECS } else { 0 },
        max_steps: MAX_GAME_STEPS,
        seed_from_steps: false,
        game_seed,
        move_heartbeat,
        labels: net.map(|n| LabelSamplingConfig { net: n, record_rtv, profiled: false, opponent: None }),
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
        aggr_side: None,
        tiebreak_side: None,
        opponent_side: None,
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
        let partie_seed = seed.wrapping_add((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut rng = StdRng::seed_from_u64(partie_seed);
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
            variant, partie_seed,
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
        let partie_seed = seed.wrapping_add((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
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
        let mut rng = StdRng::seed_from_u64(partie_seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let first = rng.random_range(0..2usize);
        let names = ["Spieler 1".to_string(), "Spieler 2".to_string()];
        let gid = format!("{prefix}_g{}", i + 1);
        let steps = play_one_game(
            base_sims, c, ids, names, first, &gid, &mut rng, Some(&net), record_rtv, Some(&move_counter),
            variant, partie_seed,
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
        NetArenaAgent { net, base_sims: net_sims, c_puct, vorzug: true, search_config, retained_tree: Default::default() };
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
        aggr_side: None,
        tiebreak_side: None,
        opponent_side: None,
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
fn play_net_vs_net_game<R: Rng + ?Sized>(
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
) -> Value {
    // Duenner Wrapper um `unified_game_loop` (PREREG_unified_game_loop.md):
    // BEIDE Seiten `NetArenaAgent` MIT Vorzug (BEIDSEITIG -- Prereg §3.4,
    // explizite Seitigkeits-Konfiguration statt Pfad-Zufall), Tiling-Netz je
    // Brett (Task #20: Board 0 = `net_a`, Board 1 = `net_b`, dieselbe
    // Zuordnung wie beim Drafting), sequenzielle Stapel-Zieh-Aufloesung
    // (`apply_chosen_action`) beidseitig, kein Spaltenbau-Trace (Bestand).
    let agent_a =
        NetArenaAgent { net: net_a, base_sims: sims_a, c_puct: c_puct_a, vorzug: true, search_config: search_config_a, retained_tree: Default::default() };
    let agent_b =
        NetArenaAgent { net: net_b, base_sims: sims_b, c_puct: c_puct_b, vorzug: true, search_config: search_config_b, retained_tree: Default::default() };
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
            },
        ],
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
        aggr_side: None,
        tiebreak_side: None,
        opponent_side: None,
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
            log_games, search_config_a, search_config_b,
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
fn play_net_vs_net_hybrid_game<R: Rng + ?Sized>(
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

/// Drafting-Policy aus der Netz-Suche: Trainingsziel = Gumbels completed-Q-
/// Softmax `π'(a) = softmax(ln(prior(a)) + σ(completedQ(a)))` über ALLE
/// Wurzelkandidaten (`net_mcts::net_root_child_stats_and_policy`, ersetzt
/// die vorherige rohe Visit-Verteilung N/ΣN, siehe STATUS.md "Gumbel
/// AlphaZero", Punkt 4 -- unbesuchte Kandidaten tragen jetzt via `v_mix`
/// echte Wahrscheinlichkeitsmasse statt Null). Die tatsächlich GESPIELTE
/// Aktion bleibt bewusst UNVERÄNDERT besuchsbasiert (τ=1, Sampling; plus
/// Dirichlet-Wurzel-Noise im PUCT-Legacy-Pfad) -- AUSSER
/// `deterministic=true`: dann wird wie in der Arena immer der meistbesuchte
/// Zug gespielt. Nur das aufgezeichnete Policy-Ziel ändert sich, nicht die
/// Selbstspiel-Trajektorie/Explorationsvielfalt.
/// Zwei Knoepfe koennen die ZUGWAHL (und nur sie) davon abbringen, beide
/// Default AUS: `MOSAIC_TAU_ARGMAX_FROM_MOVE` (argmax ab Halbzug N) und
/// `MOSAIC_ACTION_TEMP` (aktionsabhaengige Temperatur `visits^(1/T(n))`,
/// PREREG_v25_window.md par.14) -- Reihenfolge und Begruendung an der
/// `idx`-Berechnung unten.
/// Rückgabe seit dem Root-Q-Logging (v19-Vorbereitung, siehe
/// `net_mcts::net_root_child_stats_and_policy`-Doku): drittes Element ist
/// der Wurzel-Q-Wert der Suche (`Some`, außer bei leerer/fehlgeschlagener
/// Suche) -- additiv, ändert weder die gewählte Aktion noch das Policy-Ziel.
/// VIERTES Element (Task #35, Ranking-Loss-Vorlauf): completed-Q je
/// Wurzelkandidat, EXAKT dieselbe Reihenfolge/Länge wie das zweite
/// Rückgabeelement (`policy`) -- siehe
/// `net_mcts::net_root_child_stats_and_policy`-Doku für Perspektive/Skala.
/// Leerer Vektor im Fallback-Zweig unten (kein Kandidatensatz).
/// `move_number`: fortlaufender 1-basierter Halbzug-Zaehler DIESER Partie
/// (beide Spieler zusammen gezaehlt, siehe `play_net_self_play_game`s
/// `move_number`-Deklaration) -- einziger Zweck ist die τ-Annealing-
/// Schwellenpruefung (`net_mcts::tau_argmax_from_move`) unten. Beim ZWEITEN
/// Aufrufer (`mean_rollout_diff`, `deterministic=true`) wird `0` als
/// bedeutungsloser Platzhalter uebergeben -- der `deterministic`-Zweig hat
/// dort ohnehin Vorrang, der τ-Zweig ist unerreichbar.
///
/// Duenner Wrapper um [`net_drafting_policy_with_fallback_flag`] (#16), der
/// die Rueckfall-Meldung verwirft -- fuer die Aufrufer, die kein Record
/// schreiben (`lib.rs::net_drafting_policy_states_json_batch`, die
/// Stufe-1-Fortsetzung). Gleiche Aufrufe, gleicher RNG-Verbrauch.
#[allow(clippy::too_many_arguments)]
pub(crate) fn net_drafting_policy<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    actions: &[Action],
    base_sims: u32,
    c_puct: f64,
    rng: &mut R,
    add_root_noise: bool,
    deterministic: bool,
    move_number: u64,
    tau_argmax_override: Option<usize>,
    search_config: &crate::net_mcts::SearchConfig,
) -> (Action, Vec<Value>, Option<f64>, Vec<f64>) {
    let (chosen, policy, root_q, child_q, _fallback, _policy_kl) = net_drafting_policy_with_fallback_flag(
        net, state, actions, base_sims, c_puct, rng, add_root_noise, deterministic, move_number,
        tau_argmax_override, search_config,
    );
    (chosen, policy, root_q, child_q)
}

/// Rumpf von [`net_drafting_policy`] mit FUENFTEM Rueckgabewert (#16): `true`
/// genau dann, wenn der Zufalls-Rueckfall gegriffen hat (leere/nutzlose
/// Suchstatistik, Zug = zufaellige legale Aktion, Policy-Ziel = Eins darauf).
/// Einziger Aufrufer mit Record ist `NetSelfPlayAgent::decide`.
///
/// SECHSTER Rueckgabewert (PREREG_targeted_branching.md par.7): die
/// Policy-Diskrepanz `KL(completed-Q-Ziel || Prior)` an der Wurzel dieser
/// Suche ([`policy_kl_by_id`]). NUR berechnet, wenn
/// `MOSAIC_EXCURSION_KL_WEIGHT=1` ([`excursion_kl_weight_enabled`]), sonst
/// `None` -- reine Arithmetik auf Werten, die die Suche ohnehin liefert (kein
/// Netzaufruf, kein RNG-Zug), Zugwahl und Policy-Ziel bleiben unberuehrt.
/// `None` auch im Rueckfall-Zweig (keine brauchbare Suche).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn net_drafting_policy_with_fallback_flag<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    actions: &[Action],
    base_sims: u32,
    c_puct: f64,
    rng: &mut R,
    add_root_noise: bool,
    deterministic: bool,
    move_number: u64,
    tau_argmax_override: Option<usize>,
    search_config: &crate::net_mcts::SearchConfig,
) -> (Action, Vec<Value>, Option<f64>, Vec<f64>, bool, Option<f64>) {
    // Duenner Wrapper (Klasse S): derselbe Rumpf, derselbe RNG-Verbrauch, der
    // siebte Wert (`own_q_gap`) und der achte (Modus-B-Wurzelwahl) werden
    // verworfen.
    let (chosen, policy, root_q, child_q, fallback, policy_kl, _own_q_gap, _disruptor) = net_drafting_policy_with_own_gap(
        net, state, actions, base_sims, c_puct, rng, add_root_noise, deterministic, move_number,
        tau_argmax_override, search_config,
    );
    (chosen, policy, root_q, child_q, fallback, policy_kl)
}

/// Rumpf von [`net_drafting_policy_with_fallback_flag`] mit SIEBTEM
/// Rueckgabewert (Klasse S, `PREREG_asymmetric_selfplay.md` par.3a FS3):
/// `own_q_gap` des Suchzugs (`stats[idx]`, VOR der Mondstapel-Nachsuche, die
/// nur die Reihenfolge der Mondsteine aendert), aus der Eigenwert-Statistik
/// der Wurzel (`net_mcts::RootOwnStats`). `None` ohne Seiten-Blend, im
/// Rueckfall-Zweig und wo die Suche keinen Einzelbaum liefert (Runde-5-
/// Loeser, Mehrwelten-Wald). Reines Auslesen, Zugwahl und Policy-Ziel
/// unberuehrt.
///
/// Klasse S, Modus B (`PREREG_asymmetric_selfplay.md` par.5c, nur bei
/// `search_config.aggr_eps = Some`): NACH der unveraenderten Zugwahl
/// (gleicher RNG-Verbrauch) ersetzt die lexikografische Wurzelwahl
/// (`net_mcts::RootOwnStats::disruptor_pick`) den Index; `own_q_gap` gilt dann
/// dem TATSAECHLICH gewaehlten Zug. Achter Rueckgabewert: die Wahl selbst
/// (`None` ausserhalb von Modus B und wo sie nicht greift -- dann bleibt die
/// Bestandswahl). Das Policy-Ziel bleibt die Suche.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn net_drafting_policy_with_own_gap<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    actions: &[Action],
    base_sims: u32,
    c_puct: f64,
    rng: &mut R,
    add_root_noise: bool,
    deterministic: bool,
    move_number: u64,
    tau_argmax_override: Option<usize>,
    search_config: &crate::net_mcts::SearchConfig,
) -> (
    Action,
    Vec<Value>,
    Option<f64>,
    Vec<f64>,
    bool,
    Option<f64>,
    Option<f64>,
    Option<crate::net_mcts::DisruptorPick>,
) {
    // Duenner Wrapper (par.5d3): derselbe Rumpf, derselbe RNG-Verbrauch, die
    // Wurzelstatistik (neunter Wert) wird verworfen.
    let (chosen, policy, root_q, child_q, fallback, policy_kl, own_q_gap, disruptor, _stats) =
        net_drafting_policy_with_stats(
            net, state, actions, base_sims, c_puct, rng, add_root_noise, deterministic, move_number,
            tau_argmax_override, search_config,
        );
    (chosen, policy, root_q, child_q, fallback, policy_kl, own_q_gap, disruptor)
}

/// Rumpf von [`net_drafting_policy_with_own_gap`] mit NEUNTEM Rueckgabewert
/// (`PREREG_asymmetric_selfplay.md` par.5d3 Punkt 1): die Wurzelstatistik der
/// Suche `(Aktion, Besuche, Q)` in Kinderreihenfolge (im Rueckfall-Zweig die
/// unbrauchbare Statistik, wie sie kam). Reines Durchreichen, Zugwahl, Ziele
/// und RNG-Verbrauch unveraendert. Einziger Verbraucher mit Statistik:
/// `dice_search_choice` (eps-Fenster der Platzwahl der Wuerfel-Seite).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn net_drafting_policy_with_stats<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    actions: &[Action],
    base_sims: u32,
    c_puct: f64,
    rng: &mut R,
    add_root_noise: bool,
    deterministic: bool,
    move_number: u64,
    // Weg B (`PREREG_start_position_seeding.md` par.9f): `Some(k)` ersetzt
    // das GLOBALE `net_mcts::tau_argmax_from_move()` fuer DIESEN Aufruf --
    // der Ausflug braucht einen vom Hauptpartie-Umschaltpunkt (Weg A)
    // UNABHAENGIGEN, relativ zu seinem eigenen `move_number` gezaehlten
    // Schwellenwert. `None` (alle Bestandsaufrufer) = byte-identisch: exakt
    // dieselbe globale Env-Var-Abfrage wie vor diesem Parameter.
    tau_argmax_override: Option<usize>,
    search_config: &crate::net_mcts::SearchConfig,
) -> (
    Action,
    Vec<Value>,
    Option<f64>,
    Vec<f64>,
    bool,
    Option<f64>,
    Option<f64>,
    Option<crate::net_mcts::DisruptorPick>,
    Vec<(Action, u32, f64)>,
) {
    let sims = net_effective_sims(base_sims, actions.len());
    // PREREG_targeted_branching.md par.7: dieselbe Suche wie ueber
    // `net_root_child_stats_and_policy` (dessen Rumpf das IST), zusaetzlich die
    // Wurzel-Priors als fuenfter Wert -- reines Auslesen, kein RNG-Zug.
    let (stats, completed_q_policy, root_q, root_child_q, root_prior, root_own) =
        crate::net_mcts::net_root_child_stats_policy_prior_and_own(
            net, state, sims, c_puct, add_root_noise, rng, search_config,
        );
    let total: f64 = stats.iter().map(|(_, v, _)| *v as f64).sum();
    if stats.is_empty() || !(total > 0.0) {
        // BUGFIX (2026-08-02): dieser Fallback (leere/nutzlose `stats` -- der
        // Baum konnte keine brauchbare Besuchsverteilung liefern, Zugwahl
        // faellt auf eine rein zufaellige legale Aktion zurueck) warf bisher
        // ein eventuell bereits von `net_root_child_stats_and_policy`
        // erfolgreich berechnetes `Some(root_q)` weg und gab hartkodiert
        // `None` zurueck. `root_q` (Wurzel-Gewinnwahrscheinlichkeit) ist von
        // der Policy-/Zugwahl-Frage UNABHAENGIG: `nodes[0].value/visits`
        // (bzw. Runde-5-`mcts_q`) ist unabhaengig davon gueltig, ob die
        // KIND-Statistiken fuer eine sinnvolle Zugauswahl ausreichen --
        // daher jetzt durchgereicht statt verworfen. `stats`/`total`/die
        // Zugwahl selbst bleiben unveraendert (Sicherheitsregel: KEINE
        // Aenderung an der tatsaechlich gespielten Aktion).
        //
        // Einordnung (2026-08-02, nach diesem Fix erneut gemessen): ein
        // frueherer Rauchtest waehrend Task #14 hatte faelschlich eine
        // "~20%-Root-Q-Luecke" gemeldet -- das Diagnose-Skript zaehlte
        // `tiling_step`-Records (haben ebenfalls "policy"/"valid_actions",
        // durchlaufen aber NIE `net_drafting_policy`, `root_q` fehlt dort BY
        // DESIGN) faelschlich als "Mehr-Aktionen-Drafting-Entscheide" mit.
        // Nach Korrektur der Messung (Tiling-/StartPlacement-Records korrekt
        // ausgeschlossen) lag die Root-Q-Abdeckung fuer ECHTE Mehr-Aktionen-
        // Drafting-Entscheide SCHON VOR diesem Fix bei 100% (863/863 direkt
        // instrumentierte `net_drafting_policy`-Aufrufe, `v19_2d_best`) --
        // dieser Fallback-Zweig wurde in der Praxis nie beobachtet
        // (`stats.is_empty()||!(total>0.0)` scheint bei laufender Suche
        // faktisch nie einzutreten). Der Fix bleibt trotzdem drin (echte,
        // harmlose Korrektheits-Verbesserung fuer den theoretischen Fall,
        // Praezedenzfall Memory `feedback_correctness_over_measured_benefit`
        // -- Korrektheits-Fixes bleiben auch bei flachem/keinem gemessenen
        // Effekt), aber die urspruenglich gemeldete ~20%-Zahl war ein
        // Messfehler in der eigenen Diagnose, kein reales Engine-Verhalten.
        //
        // #16 (Code-Review 2026-09-26): das Policy-Ziel hier ist eine Eins auf
        // einem ZUFALLSZUG. Gemeldet ueber den fuenften Wert; der Aufrufer
        // schreibt daraus die Record-Flagge `fallback_random_action`.
        let a = actions.choose(rng).cloned().unwrap_or(Action::Pass);
        return (
            a.clone(),
            vec![json!({ "action": action_to_env_dict(state, &a), "prob": 1.0 })],
            root_q,
            Vec::new(),
            true,
            // par.7: keine brauchbare Suche -> keine Diskrepanz (Gewicht 0).
            None,
            // Klasse S: kein Suchzug -> kein `own_q_gap`.
            None,
            // Modus B: keine Wurzelwahl.
            None,
            // par.5d3: die (unbrauchbare) Statistik, wie sie kam.
            stats,
        );
    }
    // Task #35: `root_child_q` MUSS exakt dieselbe Reihenfolge/Länge wie
    // `completed_q_policy` haben (beide kommen aus derselben Baum-/Wald-
    // Traversierung, siehe `net_mcts::root_completed_q_raw`/-`policy`-Doku)
    // -- debug_assert statt stillem Vertrauen, damit ein künftiger
    // Refactor-Bug sofort in Tests auffällt statt als stille
    // Trainingsdaten-Korruption (falsch gepaarte Geschwister-Q-Werte).
    debug_assert_eq!(
        completed_q_policy.len(),
        root_child_q.len(),
        "root_child_q muss dieselbe Laenge wie completed_q_policy haben"
    );
    debug_assert!(
        completed_q_policy.iter().zip(root_child_q.iter()).all(|((a1, _), (a2, _))| a1 == a2),
        "root_child_q muss aktionsweise exakt zu completed_q_policy passen (gleiche Reihenfolge)"
    );
    let policy: Vec<Value> = completed_q_policy
        .iter()
        .map(|(a, p)| json!({ "action": action_to_env_dict(state, a), "prob": p }))
        .collect();
    let child_q: Vec<f64> = root_child_q.iter().map(|(_, q)| *q).collect();
    let weights: Vec<f64> = stats.iter().map(|(_, v, _)| *v as f64).collect();
    let idx = if deterministic {
        // Fund 2 (B2, Vollaudit 2026-07-21): Tie-Break visits, dann Q --
        // gleiches Muster wie net_mcts::best_root_child. Nacktes
        // max_by(visits) ließe bei Gleichstand den LETZTEN Eintrag
        // (= niedrigster Prior) gewinnen. Seit par.5e1 als
        // `visits_then_q_index` ausgelagert (wortgleicher Rumpf), weil Modus 1
        // des tau-Stichentscheids dieselbe Ordnung braucht.
        visits_then_q_index(&stats)
    } else if tau_argmax_override
        .or_else(crate::net_mcts::tau_argmax_from_move)
        .is_some_and(|n| move_number as usize >= n)
    {
        // τ-Annealing (PREREG_search_path_remeasurements.md, Messung 3):
        // `MOSAIC_TAU_ARGMAX_FROM_MOVE=N` gesetzt UND dieser Halbzug (>=N) --
        // ab hier wird der argmax der Besuchsverteilung gespielt statt
        // gesampelt. NUR die Zugwahl aendert sich: `policy`/`root_q`/
        // `child_q` oben sind bereits fertig berechnet (completed-Q-Softmax-
        // Zielverteilung fuer das Training) und bleiben UNVERAENDERT -- exakt
        // wie im `deterministic`-Zweig oben, der dieselben Werte unangetastet
        // laesst. RNG-Verbrauch: der `weighted_index`-Zug (ein
        // `rng.random_range`-Aufruf) entfaellt in diesem Zweig -- das
        // verschiebt den RNG-Strom nachfolgender Ziehungen (z.B.
        // `moon_order_target`) gegenueber dem Default-Lauf, ist aber
        // unschaedlich: dieser Zweig ist nur erreichbar, wenn die Env-Var
        // explizit gesetzt ist (Nicht-Default). Bei AUS (Default, `None`)
        // bleibt dieser `else if` immer falsch -- Parität gilt nur fuer
        // Default AUS, siehe `net_mcts::tau_argmax_from_move`-Doku.
        //
        // Stichentscheid (`PREREG_asymmetric_selfplay.md` par.5e/par.5e1,
        // `search_config.tau_tiebreak_q`): 0 = Bestand, `argmax_index` der
        // Besuche (Gleichstand = ERSTER Eintrag in Kinderreihenfolge, ohne Q),
        // der neue Zweig wird nicht betreten. 1 = Besuche, dann Q (Ordnung des
        // `deterministic`-Zweigs); 2 = hoechstes Q unter den Halving-
        // Ueberlebenden, ohne Ueberlebende wie 1. Wie bei der Temperatur unten
        // aendert das NUR die gespielte Aktion: `policy`, `root_q`, `child_q`
        // sind oben fertig, kein RNG-Zug in keinem Modus.
        match search_config.tau_tiebreak_q {
            crate::net_mcts::TAU_TIEBREAK_Q_DEFAULT => argmax_index(&weights),
            mode => tau_tiebreak_index(&stats, root_own.as_ref(), mode),
        }
    } else if let Some((tempered, tempered_total)) =
        action_temp_weights(&weights, actions.len(), crate::net_mcts::action_temp_mode())
    {
        // Aktionsabhaengige Temperatur (PREREG_v25_window.md par.14, Arme
        // S2/S5, Knopf `MOSAIC_ACTION_TEMP`): gesampelt wird aus
        // `visits^(1/T(n))` statt aus den rohen Besuchen, mit der Staffel des
        // Heuristik-Pfads (`action_temp_for`, n = `actions.len()`).
        //
        // REIHENFOLGE (bewusst NICHT geaendert): `deterministic` und der
        // τ-Zweig oben haben Vorrang. Ist der Umschaltpunkt erreicht, wird
        // argmax gespielt -- und dort ist die Temperatur ohnehin wirkungslos,
        // weil `x^(1/T)` fuer `x >= 0` und `T > 0` streng monoton steigt: die
        // Rangfolge der Gewichte und damit `argmax_index` (Gleichstand: erster
        // Eintrag) bleiben gleich. Deshalb wird sie dort gar nicht erst
        // berechnet.
        //
        // TRAININGSZIEL UNBERUEHRT: `policy` stammt oben aus
        // `completed_q_policy` (Gumbels completed-Q-Softmax aus
        // `net_root_child_stats_and_policy`) und wird aus `weights` NICHT
        // gespeist; `root_q`/`child_q` ebenso wenig. Die Temperatur veraendert
        // ausschliesslich die GESPIELTE Aktion -- exakt wie der
        // `deterministic`- und der τ-Zweig.
        //
        // RNG: es bleibt bei GENAU EINEM `weighted_index`-Zug wie im
        // Bestandszweig darunter, der Zufallsstrom verschiebt sich also nicht
        // (anders als im τ-Zweig, der den Zug ganz entfallen laesst).
        weighted_index(&tempered, tempered_total, rng)
    } else {
        weighted_index(&weights, total, rng)
    };
    // Klasse S, Modus B (par.5c, repariert par.5c2): die lexikografische
    // Wurzelwahl ersetzt den oben gezogenen Index -- NACH der Zugwahl, damit der
    // Zufallsstrom derselbe bleibt, und GEGEN diesen Index als Bezugszug (nur
    // Abweichungen nach unten). Greift nur mit Einzelbaum-Statistik (`root_own`)
    // und wenn die gewaehlte Aktion in `stats` steht; sonst bleibt der Bestandsindex.
    //
    // par.5e1: `root_own` ist seit dem tau-Stichentscheid (Modus 2) auch OHNE
    // Seiten-Blend gefuellt. Stoerer-Wahl und `own_q_gap` (Record-Feld) bleiben
    // an `aggr_player` gebunden, sonst bekaeme ein Modus-2-Lauf ohne Klasse S
    // ein neues Record-Feld. Mit gesetztem `aggr_player` ist `aggr_own` exakt
    // das bisherige `root_own`, ohne war `root_own` bisher immer `None`.
    let aggr_own = root_own.as_ref().filter(|_| search_config.aggr_player.is_some());
    let disruptor = match (search_config.aggr_eps, aggr_own) {
        (Some(eps), Some(own)) => own
            .disruptor_pick(eps, &stats[idx].0)
            .and_then(|p| stats.iter().position(|(a, _, _)| *a == p.action).map(|i| (i, p))),
        _ => None,
    };
    let (idx, disruptor) = match disruptor {
        Some((i, p)) => (i, Some(p)),
        None => (idx, None),
    };
    // `PREREG_moon_stack_order.md` par.9 (Stufe 3): die Mondstapel-Reihenfolge
    // ist bei `moon_order_variants == 2` kein Alternativzug mehr, sondern ein
    // FOLGESCHRITT der Zugwahl -- sie wird hier, nach dem Sampling,
    // nachgesucht. Bei 0 und 1 ist der Aufruf ein Early-Out (kein Netzaufruf,
    // keine Zufallszahl, `rng` unberuehrt), der Zufallsstrom dieser Schleife
    // verschiebt sich also nicht. Das TRAININGSZIEL bleibt unberuehrt:
    // `policy` kommt aus `completed_q_policy`, und die Aktions-ID kodiert die
    // Reihenfolge ohnehin nicht (par.6; der Aktionsraum blieb damals 406 -- seit Weg A,
    // par.12.6, hat die Reihenfolge eigene IDs, dann laeuft dieser Zweig aber gar nicht).
    // Klasse S: `own_q_gap` des Suchzugs, bevor die Nachsuche ihn verschiebt
    // (in Modus B der Zug der Wurzelwahl, also der tatsaechlich gespielte).
    let own_q_gap = aggr_own.and_then(|o| o.own_q_gap(&stats[idx].0));
    let chosen = crate::net_mcts::moon_order_post_search(
        net,
        None,
        state,
        Some(stats[idx].0.clone()),
        c_puct,
        rng,
        search_config,
    )
    .unwrap_or_else(|| stats[idx].0.clone());
    // PREREG_targeted_branching.md par.7: Policy-Diskrepanz nur bei aktivem
    // Knopf. Bei Knopf 0 wird nichts berechnet (der Getter ist ein
    // OnceLock-Lesezugriff) -- byte-identischer Bestand.
    let policy_kl = if excursion_kl_weight_enabled() {
        policy_kl_by_id(state, &completed_q_policy, &root_prior)
    } else {
        None
    };
    (chosen, policy, root_q, child_q, false, policy_kl, own_q_gap, disruptor, stats)
}

/// Task #35 (Ranking-Loss-Vorlauf): entscheidet, ob das additive
/// `root_child_q`-JSON-Feld fuer einen Drafting-Record geschrieben werden
/// soll, und baut bei "ja" den `Value`. `None` (Feld fehlt komplett) wenn
/// entweder (a) kein echter Kandidatensatz vorliegt (`root_child_q.is_empty()`
/// -- Ein-Aktion-Kurzschluss, Tiling-Schritt, oder der seltene leere-Stats-
/// Fallback in `net_drafting_policy`) oder (b) das Logging per Env-Var/Test-
/// Override abgeschaltet ist (`net_mcts::root_child_q_logging_enabled`,
/// Default AN, `MOSAIC_ROOT_CHILD_Q=0` schaltet ab). Eigene, kleine, reine
/// Funktion statt Inline-Code im Spielloop -- damit sich das Gating isoliert
/// unit-testen laesst, OHNE ein komplettes Self-Play-Spiel zu durchlaufen
/// (volle Spiele sind wegen `round_transition_deep`s wall-clock-Deadlines
/// grundsaetzlich nicht lauflaengendeterministisch, siehe
/// `net_drafting_policy`-Kommentare weiter oben).
fn root_child_q_field(root_child_q: &[f64]) -> Option<Value> {
    if root_child_q.is_empty() || !crate::net_mcts::root_child_q_logging_enabled() {
        return None;
    }
    Some(json!(root_child_q))
}

/// Bewertet den Rundenübergang `round_before -> round_before+1` per
/// mehrstufigem Chance-Node-Sampling (siehe `round_transition.rs`/
/// `round_transition_deep.rs`) -- gemeinsame Logik für `play_net_self_play_game`
/// (Netz entscheidet UND bewertet) und `play_one_game` (Heuristik entscheidet,
/// Netz bewertet NUR die Übergänge zusätzlich, siehe dortiger Aufruf).
/// Runde 4->5: exakter Freebie (`round5::exact_round5_outcome`, kein Netz-
/// Rauschen). Runde 1-3: rekursive `continue_through_round{2,3,4}`-Ketten aus
/// `round_transition_deep.rs`, additive (nicht kombinatorische) Kosten.
///
/// `pub(crate)` (statt privat) NUR wegen `PREREG_bootstrap_horizon.md`
/// Stufe 0 (2026-08-23): `lib.rs::bootstrap_horizon_stage0_probe_json`
/// nutzt exakt diese Funktion als "Anker"-Label-Pfad wieder (kein
/// Python-Reimplement der rtv-Rekursionskette) -- sonst unveraendert,
/// keine Verhaltensaenderung an bestehenden Aufrufstellen.
pub(crate) fn sample_round_transition_for_round<R: Rng + ?Sized>(
    round_before: u32,
    pre: &crate::round_transition::PreChanceState,
    net: &Net,
    rng: &mut R,
) -> [f64; 2] {
    use crate::round_transition_deep as rtd;
    match round_before {
        r if r == crate::state::NUM_ROUNDS - 1 => {
            let deadline = std::time::Instant::now() + crate::round_transition::TIME_BUDGET_TRAIN_ROUND4;
            crate::round_transition::sample_round_transition_value(
                pre,
                crate::round_transition::N_SAMPLES_TRAIN,
                |s, _rng| crate::round5::exact_round5_outcome(s),
                rng,
                deadline,
            )
        }
        3 => {
            let deadline = std::time::Instant::now() + rtd::TIME_BUDGET_TRAIN_ROUND3;
            crate::round_transition::sample_round_transition_value(
                pre,
                rtd::N_SAMPLES_TRAIN_ROUND3,
                |s, rng| rtd::continue_through_round4(net, s, rng),
                rng,
                deadline,
            )
        }
        2 => {
            let deadline = std::time::Instant::now() + rtd::TIME_BUDGET_TRAIN_ROUND2;
            crate::round_transition::sample_round_transition_value(
                pre,
                rtd::N_SAMPLES_TRAIN_ROUND2,
                |s, rng| rtd::continue_through_round3(net, s, rng),
                rng,
                deadline,
            )
        }
        1 => {
            let deadline = std::time::Instant::now() + rtd::TIME_BUDGET_TRAIN_ROUND1;
            crate::round_transition::sample_round_transition_value(
                pre,
                rtd::N_SAMPLES_TRAIN_ROUND1,
                |s, rng| rtd::continue_through_round2(net, s, rng),
                rng,
                deadline,
            )
        }
        _ => {
            // Verteidigung: sollte durch `round_before < NUM_ROUNDS` (Aufrufer-
            // Bedingung) nie erreicht werden.
            let deadline = std::time::Instant::now() + crate::round_transition::TIME_BUDGET_TRAIN;
            crate::round_transition::sample_round_transition_value(
                pre,
                crate::round_transition::N_SAMPLES_TRAIN,
                |s, _rng| crate::net_mcts::net_leaf_eval(net, s),
                rng,
                deadline,
            )
        }
    }
}

/// Ein netzgeführtes Self-Play-Spiel. Wie `play_one_game`, aber Drafting per
/// Netz-PUCT (Priors vom Netz, Blatt per `leaf`) mit rohen Visit-Targets.
/// `record_rtv` (Task #85, rtv-Ablation Phase 2): siehe `play_one_game`s
/// gleichnamiger Parameter -- gated NUR das `round_transition_value`-Sampling
/// (~81% der Self-Play-Kosten laut Task #80/#81-Profiling), `bootstrap_value`
/// bleibt unabhaengig davon erhalten.
///
/// `pcr_full_prob`/`pcr_cheap_sims` (Task #14, Playout-Cap-Randomization,
/// 2026-08-02, KataGo-Vorbild): additiv, Default (aus `run_net_self_play`)
/// `pcr_full_prob=None` = AUS, dann BYTE-IDENTISCHES Verhalten zu vorher --
/// kein Münzwurf, kein neues JSON-Feld, jeder Drafting-Zug bekommt wie
/// bisher eine Voll-Suche mit `base_sims`. Ist `pcr_full_prob=Some(p)`
/// gesetzt, wird je ECHTEM Drafting-Entscheid (`actions.len() > 1`, exakt
/// dieselbe Bedingung wie die bestehende Ein-Aktion-Kurzschluss-Zeile) EIN
/// Münzwurf aus `rng` gezogen (also aus dem PARTIE-EIGENEN, per Spiel-Seed
/// deterministischen RNG-Strom -- gleiches Muster wie `moon_order_target`/
/// `weighted_index` weiter unten, keine separate/neue Zufallsquelle): mit
/// Wahrscheinlichkeit `p` eine Voll-Suche (`base_sims`, Policy-Ziel wie
/// bisher verlaesslich), sonst eine guenstige Suche (`pcr_cheap_sims`,
/// Policy-Ziel MINDERER Qualitaet -- markiert per additivem
/// `"policy_target_valid": false`-Feld im Record, siehe unten).
///
/// WICHTIG (Qualitaets-Tradeoff, KataGo-Praezedenz): die guenstige
/// Cheap-Suche liefert einen schwaecheren Policy-Ziel-Vektor (weniger Sims
/// -> flacheres Sequential-Halving, siehe `gumbel_top_m_for_budget`) als
/// eine Voll-Suche -- das ist ein BEWUSST akzeptierter Tradeoff, kein Bug:
/// die einzelne Cheap-Zug-Qualitaet sinkt, aber die Anzahl an
/// Value-Samples (Spielausgang-Labels, die JEDE Position bekommt,
/// unabhaengig von Voll- oder Cheap-Suche -- `root_q`/`scores`/`winner`
/// bleiben in BEIDEN Zweigen vorhanden) pro Wall-Clock-Stunde steigt
/// deutlich, weil Cheap-Suchen viel billiger sind als Voll-Suchen. KataGo
/// hat dieselbe Abwaegung getroffen (mehr, aber im Schnitt etwas
/// schwaechere Selbstspiel-Positionen schlagen weniger, aber staerkere).
/// `root_q` selbst ist von dieser Qualitaetsfrage KONZEPTIONELL nicht
/// betroffen: JEDE Suche (voll oder cheap) hat eine Wurzel,
/// `net_drafting_policy` liefert `root_q` in beiden Faellen ueber
/// `net_mcts::net_root_child_stats_and_policy` (siehe dortige Root-Q-Logik).
/// **Fund + Korrektur (2026-08-02):** ein erster Rauchtest waehrend dieses
/// Auftrags MELDETE eine vermeintliche ~20%-Root-Q-Luecke bei Mehr-Aktionen-
/// Drafting-Entscheiden -- das war jedoch ein MESSFEHLER im Diagnose-Skript
/// selbst, kein Engine-Verhalten: es zaehlte `tiling_step`-Records (haben
/// ebenfalls "policy"/"valid_actions", durchlaufen aber NIE
/// `net_drafting_policy` -- `root_q` fehlt dort BY DESIGN, ca. 27% aller
/// Records laut STATUS.md-Kennzahlen vom 2026-07-28) faelschlich als
/// "Mehr-Aktionen-Drafting-Entscheide" mit. Nach Korrektur (Tiling-/
/// StartPlacement-Records sauber ausgeschlossen, per Aktionstyp
/// unterschieden -- Tiling: `"type"` ∈ {"tiling","use_chips","end_tiling"},
/// StartPlacement: alle Eintraege `"is_start":true`) lag die Root-Q-
/// Abdeckung fuer ECHTE Mehr-Aktionen-Drafting-Entscheide SCHON VOR jeder
/// Code-Aenderung bei 100% -- direkt bestaetigt durch 863 instrumentierte
/// `net_drafting_policy`-Aufrufe (0 mit `root_q=None`), UND nach Korrektur
/// des Diagnose-Skripts (4 Spiele, `v19_2d_best`, `base_sims=600`): PCR AUS
/// 434/434 (100%); PCR AN (`p=0.25`, `cheap=150`) 424/424 (100%; davon 86
/// voll, 338 cheap, je 100%).
///
/// `net_drafting_policy`s eigener Fallback (`stats.is_empty() ||
/// !(total > 0.0)`, greift wenn der Baum keine brauchbare Kind-
/// Besuchsverteilung liefert und die Zugwahl auf eine zufaellige legale
/// Aktion zurueckfaellt) warf trotzdem bis 2026-08-02 ein eventuell bereits
/// berechnetes `Some(root_q)` weg -- BEHOBEN (siehe dortiger Kommentar),
/// bleibt als Korrektheits-Fix drin, obwohl der Zweig in der Praxis nie
/// beobachtet wurde (Memory `feedback_correctness_over_measured_benefit`).
/// Die tatsaechlich gespielte Aktion war und bleibt davon unberuehrt. Nur
/// der EIN-Aktion-Kurzschluss (keine echte Suche) liefert weiterhin IMMER
/// `None`, das ist by design.
/// Task #14 (Playout-Cap-Randomization, 2026-08-02): reiner Muenzwurf-
/// Entscheid fuer EINEN Drafting-Zug, ausgelagert aus
/// `play_net_self_play_game`s Zug-Schleife, damit er ISOLIERT (ohne volles
/// Self-Play-Spiel) unit-testbar ist -- ein komplettes Spiel ist wegen der
/// wall-clock-deadline-basierten `round_transition_deep`-Stichproben nicht
/// lauflaengen-deterministisch (unabhaengig von PCR, siehe Aufrufstellen-
/// Kommentar), ein isolierter Funktionsaufruf mit einem lokal geseedeten RNG
/// dagegen schon.
///
/// - `pcr_full_prob=None` (PCR aus): `None` zurueck, `rng` bleibt UNBERUEHRT
///   (kein Aufruf von `rng.random()`) -- Voraussetzung fuer additive/
///   byte-identische Nebenwirkung bei PCR aus.
/// - `n_actions <= 1` (kein echter Entscheid -- das einzige legale Ziel ist
///   ohnehin exakt): `Some(true)`, ebenfalls OHNE `rng`-Verbrauch (gleiche
///   Kurzschluss-Bedingung wie die Ein-Aktion-Zeile im Aufrufer).
/// - Sonst: genau EIN `rng.random::<f64>()`-Aufruf, `Some(true)` mit
///   Wahrscheinlichkeit `p`, sonst `Some(false)`.
fn pcr_decide_full<R: Rng + ?Sized>(pcr_full_prob: Option<f64>, n_actions: usize, rng: &mut R) -> Option<bool> {
    pcr_full_prob.map(|p| n_actions <= 1 || rng.random::<f64>() < p)
}

/// Bestands-Einstieg ohne Lehrer: [`play_net_self_play_game_teacher`] mit
/// `teacher = None`.
#[allow(clippy::too_many_arguments)]
fn play_net_self_play_game<R: Rng + ?Sized>(
    net: &Net,
    base_sims: u32,
    c_puct: f64,
    scoring_ids: Vec<usize>,
    names: [String; 2],
    first_player: usize,
    game_id: &str,
    rng: &mut R,
    add_root_noise: bool,
    deterministic: bool,
    record_rtv: bool,
    move_heartbeat: Option<&AtomicU64>,
    pcr_full_prob: Option<f64>,
    pcr_cheap_sims: u32,
    game_seed: u64,
    start_state: Option<GameState>,
    search_config: crate::net_mcts::SearchConfig,
    excursion_run: bool,
    opponent_net: Option<&Net>,
) -> (Vec<Value>, Option<ExcursionBranch>, bool) {
    play_net_self_play_game_teacher(
        net, base_sims, c_puct, scoring_ids, names, first_player, game_id, rng, add_root_noise,
        deterministic, record_rtv, move_heartbeat, pcr_full_prob, pcr_cheap_sims, game_seed,
        start_state, search_config, excursion_run, opponent_net, None,
    )
}

/// Rumpf von [`play_net_self_play_game`] mit DAgger-Lehrer (par.6).
#[allow(clippy::too_many_arguments)]
fn play_net_self_play_game_teacher<R: Rng + ?Sized>(
    net: &Net,
    base_sims: u32,
    c_puct: f64,
    scoring_ids: Vec<usize>,
    names: [String; 2],
    first_player: usize,
    game_id: &str,
    rng: &mut R,
    add_root_noise: bool,
    deterministic: bool,
    record_rtv: bool,
    move_heartbeat: Option<&AtomicU64>,
    pcr_full_prob: Option<f64>,
    pcr_cheap_sims: u32,
    // PREREG_search_rng_split.md: siehe `play_one_game`s gleichnamiger
    // Parameter -- der Seed, mit dem der Aufrufer `rng` erzeugt hat
    // (`run_net_self_play`s `partie_seed`). Zusammen mit `move_number`
    // (bereits vorhandener 1-basierter Halbzug-Zaehler, siehe dessen
    // Deklaration unten) baut jeder echte Drafting-Entscheid daraus einen
    // EIGENEN Such-RNG statt weiterhin den Partie-`rng` zu verbrauchen.
    game_seed: u64,
    // Startpositions-Seeding (PREREG_start_position_seeding.md par.3):
    // `None` = Bestandsverhalten (Partie ab `Game::start`).
    start_state: Option<GameState>,
    // PREREG_agent_encapsulation.md par.3/par.4 Punkt 4: EIN Spec fuer beide
    // Seiten (beide Seiten SIND dasselbe Netz).
    search_config: crate::net_mcts::SearchConfig,
    // Weg B (`PREREG_start_position_seeding.md` par.9f, Bauform seit dem
    // Umbau 2026-09-07): `true` NUR fuer den Ausflug-eigenen Aufruf
    // (`run_net_self_play`s `play`-Abschluss). Der Ausflug bekommt damit
    // BEIDES auf einmal, weil beides zusammengehoert:
    //   1. `tau_argmax_override = Some(1)` -- ab seinem ersten Halbzug
    //      argmax statt Sampling, unabhaengig vom GLOBALEN
    //      `MOSAIC_TAU_ARGMAX_FROM_MOVE` (Weg A, wirkt auf die Hauptpartie);
    //   2. `GameLoopConfig::is_excursion = true` -- an genau diesem ersten
    //      Halbzug EINE erzwungene Abweichung (`deviation_best_action`).
    // EIN Parameter statt zweier, damit die beiden Haelften nicht
    // auseinanderlaufen koennen. `false` fuer die Hauptpartie und alle
    // uebrigen Aufrufer = byte-identisches Bestandsverhalten.
    excursion_run: bool,
    // Exploiter-Gegner (PREREG_asymmetric_selfplay.md par.7): das geladene
    // Gegner-Netz des Laufs, `None` = Bestand (alle Tests, der Ausflug, der
    // Paritaets-Hash). Seite und Seitenfilter werden HIER bestimmt.
    opponent_net: Option<&Net>,
    // DAgger-Lehrer (par.6): `None` = Bestand; nie im Ausflug (Ablehnung
    // in `run_net_self_play`).
    teacher: Option<TeacherConfig<'_>>,
) -> (Vec<Value>, Option<ExcursionBranch>, bool) {
    // par.7: Seite aus dem Partie-Seed (kein RNG-Zug), Filter aus der Umgebung.
    // Ein ungueltiger Filter ist in `run_net_self_play` VOR dem Lauf abgelehnt;
    // hier bleibt dann `both`. Nie im Ausflug (Ablehnung dort).
    let opponent = opponent_net.filter(|_| !excursion_run).map(|net| OpponentConfig {
        net,
        side: opponent_side_for(game_seed),
        record_sides: record_sides().unwrap_or(RecordSides::Both),
        // par.7c: ungueltig ist in `run_net_self_play` VOR dem Lauf abgelehnt.
        sims: opponent_sims().ok().flatten().unwrap_or(base_sims),
    });
    // Klasse W (`PREREG_asymmetric_selfplay.md` par.2): der Knopf wird HIER
    // gelesen, die Schleife bekommt nur das Ergebnis. Nie im Ausflug (F8: die
    // Kombination ist verboten, `run_net_self_play` lehnt sie ab; der Ausflug
    // erbte die Wuerfel-Seite ohnehin nicht, Bauplan 11a F8).
    let dome_dice_place_sims = (dome_dice_enabled() && !excursion_run).then(dome_dice_sims);
    // par.5d: die Rundengrenze nur lesen, wenn Klasse W in dieser Partie an ist.
    let dome_dice_last_round_value =
        if dome_dice_place_sims.is_some() { dome_dice_last_round() } else { DOME_DICE_LAST_ROUND_DEFAULT };
    // Klasse S (par.3/par.3a): ebenso hier gelesen, nie im Ausflug (Ablehnung
    // der Kombination in `run_net_self_play`, Begruendung dort). Ungueltige
    // Werte lehnt `run_net_self_play` VOR dem Lauf ab; hier bleibt dann nur
    // der Bestand (`None`).
    let aggr = if excursion_run { None } else { aggr_side_params().ok().flatten() };
    play_net_self_play_game_with_teacher(
        net, base_sims, c_puct, scoring_ids, names, first_player, game_id, rng, add_root_noise,
        deterministic, record_rtv, move_heartbeat, pcr_full_prob, pcr_cheap_sims, game_seed,
        start_state, search_config, excursion_run, dome_dice_place_sims, dome_dice_last_round_value, aggr,
        opponent, teacher.filter(|_| !excursion_run),
    )
}

/// Bestands-Einstieg ohne Lehrer (Tests, Ausflug): [`play_net_self_play_game_with_teacher`]
/// mit `teacher = None`.
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn play_net_self_play_game_with_dice<R: Rng + ?Sized>(
    net: &Net,
    base_sims: u32,
    c_puct: f64,
    scoring_ids: Vec<usize>,
    names: [String; 2],
    first_player: usize,
    game_id: &str,
    rng: &mut R,
    add_root_noise: bool,
    deterministic: bool,
    record_rtv: bool,
    move_heartbeat: Option<&AtomicU64>,
    pcr_full_prob: Option<f64>,
    pcr_cheap_sims: u32,
    game_seed: u64,
    start_state: Option<GameState>,
    search_config: crate::net_mcts::SearchConfig,
    excursion_run: bool,
    dome_dice_place_sims: Option<u32>,
    dome_dice_last_round: u32,
    aggr: Option<AggrSideParams>,
    opponent: Option<OpponentConfig<'_>>,
) -> (Vec<Value>, Option<ExcursionBranch>, bool) {
    play_net_self_play_game_with_teacher(
        net, base_sims, c_puct, scoring_ids, names, first_player, game_id, rng, add_root_noise,
        deterministic, record_rtv, move_heartbeat, pcr_full_prob, pcr_cheap_sims, game_seed,
        start_state, search_config, excursion_run, dome_dice_place_sims, dome_dice_last_round, aggr,
        opponent, None,
    )
}

/// Rumpf von [`play_net_self_play_game`] mit dem Wuerfel-Parameter explizit
/// (Tests setzen ihn ohne Umgebungsvariable). `dome_dice_place_sims`: `None` =
/// Klasse W aus (Bestand), `Some(n)` = an, Platzsuche mit `n` Sims.
/// `dome_dice_last_round` (par.5d): letzte Wuerfelrunde, nur bei W an
/// wirksam ([`DOME_DICE_LAST_ROUND_DEFAULT`] = Bestand). `aggr`:
/// `None` = Klasse S aus (Bestand), `Some` = Stoerer mit diesen Werten.
/// `opponent` (par.7): `None` = beide Seiten `net` (Bestand); `Some` = die
/// Seite `side` spielt mit `opponent.net`, Records nach `record_sides` gefiltert.
#[allow(clippy::too_many_arguments)]
fn play_net_self_play_game_with_teacher<R: Rng + ?Sized>(
    net: &Net,
    base_sims: u32,
    c_puct: f64,
    scoring_ids: Vec<usize>,
    names: [String; 2],
    first_player: usize,
    game_id: &str,
    rng: &mut R,
    add_root_noise: bool,
    deterministic: bool,
    record_rtv: bool,
    move_heartbeat: Option<&AtomicU64>,
    pcr_full_prob: Option<f64>,
    pcr_cheap_sims: u32,
    game_seed: u64,
    start_state: Option<GameState>,
    search_config: crate::net_mcts::SearchConfig,
    excursion_run: bool,
    dome_dice_place_sims: Option<u32>,
    dome_dice_last_round: u32,
    aggr: Option<AggrSideParams>,
    opponent: Option<OpponentConfig<'_>>,
    // DAgger-Lehrer (par.6): `None` = Bestand.
    teacher: Option<TeacherConfig<'_>>,
) -> (Vec<Value>, Option<ExcursionBranch>, bool) {
    // par.7 (Exploiter, Bauplan 2b): Netz JE SPIELERINDEX. Ohne Gegner beide
    // `net` (Bestand); jede Netzstelle unten nimmt `nets[seite]`.
    let nets: [&Net; 2] = side_assign(net, opponent.map(|o| (o.side, o.net)));
    // Duenner Wrapper um `unified_game_loop` (PREREG_unified_game_loop.md):
    // EIN NetSelfPlayAgent fuer beide Seiten (beide Seiten SIND das Netz),
    // Vorzug BEIDSEITIG (PREREG_ownership_corpus.md §3.1, seit 5992f38 --
    // explizite Konfiguration statt Pfad-Zufall), Tiling-Netz beidseitig
    // (Task #20, Wirkung haengt an `net_tiling_tiebreak` +
    // Rundenfenster in `best_first_step_exact_or_valued`), Labels
    // (rtv/bootstrap) MIT Task-#80/#81-Profiling-Kategorien (`profiled`),
    // Timeout mit `EXTRA_GAME_TIMEOUT_SECS`-Zuschlag (Bugfix-Historie siehe
    // round_transition_deep.rs).
    //
    // Baustein 1 (`MOSAIC_ASYM_VORZUG`, PREREG_asymmetric_curriculum.md
    // par.3): bei INAKTIVEM Knopf bleibt es exakt beim Bestand -- EIN Agent
    // fuer beide Seiten, `vorzug: true` beidseitig. Bei AKTIVEM Knopf
    // bekommt GENAU EINE Seite (deterministisch aus `game_seed`, siehe
    // [`asym_preference_side`]) `vorzug: true`, die andere `vorzug: false` --
    // dafuer sind ZWEI eigene Agenten-Instanzen noetig, weil `vorzug` ein
    // Konstruktor-Argument von `NetSelfPlayAgent` ist, kein Laufzeit-Parameter
    // von `decide`.
    let asym = asym_preference_active();
    let vorzug_seite = if asym { Some(asym_preference_side(game_seed)) } else { None };
    let vorzug_p0 = vorzug_seite.map(|s| s == 0).unwrap_or(true);
    let vorzug_p1 = vorzug_seite.map(|s| s == 1).unwrap_or(true);
    // Weg B: `Some(1)` genau dann, wenn dieser Aufruf ein Ausflug ist --
    // sonst `None` (globales Verhalten, byte-identisch zum Bestand).
    let tau_argmax_override = excursion_tau_argmax_override(excursion_run);
    // Klasse W/S: Seiten je Partie (Bauplan 4.9). Die Stoerer-Seite ist mit W
    // die Gegenseite der Wuerfel-Seite. Ohne beide Knoepfe: beide `None`, beide
    // Agenten bekommen `search_config` unveraendert (Bestand).
    let dice_side: Option<usize> = dome_dice_place_sims.map(|_| dome_dice_side(game_seed));
    let aggr_side: Option<usize> = aggr.map(|_| aggr_side_for(game_seed, dice_side));
    // par.3b: ALLE Suchen dieser Partie kennen die Wuerfel-Seite (beide
    // Agenten, Startsetzung, Platz- und Rueckgabesuche des erzwungenen Zugs).
    // Ohne Klasse W ist `search_config` unveraendert (Feld bleibt `None`).
    let (search_config, agent_configs) =
        side_search_configs(search_config, dice_side, dome_dice_last_round, aggr, aggr_side);
    // par.5e1 Frage 3: Stichentscheid-Seite. Bei AUS (Default) ist
    // `tiebreak_side_configs` die Identitaet und `tiebreak_side` `None`; kein
    // RNG-Zug in keinem Fall (Seite aus dem Hash von `game_seed`). Nie im
    // Ausflug (`run_net_self_play` lehnt die Kombination ab).
    let tiebreak_on = tau_tiebreak_side_enabled() && !excursion_run;
    let tiebreak_side: Option<usize> = tiebreak_on.then(|| tiebreak_side_for(game_seed));
    let (search_config, agent_configs) =
        tiebreak_side_configs(search_config, agent_configs, tiebreak_on, tiebreak_side);
    let agent_config =|player: usize| -> crate::net_mcts::SearchConfig { agent_configs[player] };
    // par.7c: Sims je Seite (Gegner-Seite `opponent.sims`, sonst `base_sims`).
    let sims: [u32; 2] = side_sims(base_sims, opponent.map(|o| (o.side, o.sims)));
    let agent0 = NetSelfPlayAgent {
        net: nets[0],
        base_sims: sims[0],
        c_puct,
        add_root_noise,
        deterministic,
        pcr_full_prob,
        pcr_cheap_sims,
        vorzug: vorzug_p0,
        search_config: agent_config(0),
        tau_argmax_override,
    };
    let agent1 = NetSelfPlayAgent {
        net: nets[1],
        base_sims: sims[1],
        c_puct,
        add_root_noise,
        deterministic,
        pcr_full_prob,
        pcr_cheap_sims,
        vorzug: vorzug_p1,
        search_config: agent_config(1),
        tau_argmax_override,
    };
    let player0 = PlayerLoopConfig {
        agent: &agent0,
        tiling_net: Some(nets[0]),
        envelope_tiling_w: search_config.envelope_tiling_w,
        envelope_profile: search_config.envelope_profile,
        envelope_tiling_value_w: search_config.envelope_tiling_value_w,
        apply_via_chosen_action: true,
        column_build_trace: false,
        return_order_mode: search_config.return_order_mode,
        // par.9c, Traegerprinzip: was die Arena spielt, erzeugt das
        // Self-Play. `add_root_noise` folgt dem Drafting-Knopf dieses Laufs
        // -- die Erzeugung darf an der Wurzel streuen, die Arena nicht.
        start_search: StartSearchParams::for_net(
            Some(nets[0]), sims[0], &search_config, add_root_noise, game_seed),
        heuristic_variant: crate::mcts::HeuristicVariant::Hv1,
        // par.16.10, Traegerprinzip wie bei `start_search`: was die Arena
        // spielt, erzeugt das Self-Play.
        net_tiling_tiebreak: search_config.net_tiling_tiebreak,
        tiling_value_select: search_config.tiling_value_select,
    };
    let player1 = PlayerLoopConfig {
        agent: &agent1,
        tiling_net: Some(nets[1]),
        envelope_tiling_w: search_config.envelope_tiling_w,
        envelope_profile: search_config.envelope_profile,
        envelope_tiling_value_w: search_config.envelope_tiling_value_w,
        apply_via_chosen_action: true,
        column_build_trace: false,
        return_order_mode: search_config.return_order_mode,
        start_search: StartSearchParams::for_net(
            Some(nets[1]), sims[1], &search_config, add_root_noise, game_seed),
        heuristic_variant: crate::mcts::HeuristicVariant::Hv1,
        net_tiling_tiebreak: search_config.net_tiling_tiebreak,
        tiling_value_select: search_config.tiling_value_select,
    };
    // par.5: Greif-Zaehler nur angelegt und verdrahtet, wenn der Knopf aktiv
    // ist -- sonst exakt dieselbe Nebenwirkungsfreiheit wie vorher.
    let greif_counter = std::cell::Cell::new([0u64; 2]);
    // Weg B (par.9f): Reservoir-Zelle IMMER angelegt und verdrahtet -- wie
    // `deviate_net: Some(nets)` unten ist dieser Aufruf der EINZIGE Pfad mit
    // Ausflug, die eigentliche Abschaltung (Default AUS) passiert INNEN
    // (`excursion_gate`s Fruehausstieg bei `MOSAIC_EXCURSION_PROB<=0`), nicht
    // hier ueber einen Bool-Parameter.
    let excursion_cell: std::cell::Cell<Option<ExcursionBranch>> = std::cell::Cell::new(None);
    // Weg B (Umbau 2026-09-07): nur fuer den Ausflug-Aufruf selbst -- er meldet
    // hierher zurueck, ob seine erzwungene Abweichung wirklich zustande kam.
    let excursion_deviated: std::cell::Cell<bool> = std::cell::Cell::new(false);
    let cfg = GameLoopConfig {
        // Self-Play: Bestandswert als Haenger-Alarm; der Watchdog in
        // `run_net_self_play` liegt `WATCHDOG_MARGIN_SECS` darueber. par.7c:
        // nach der groesseren Sims-Zahl beider Seiten (ohne Gegner = Bestand).
        hang_alarm_secs: net_game_timeout_secs(sims[0].max(sims[1]) + teacher.map_or(0, |t| t.sims))
            + crate::round_transition_deep::EXTRA_GAME_TIMEOUT_SECS,
        max_steps: MAX_GAME_STEPS,
        seed_from_steps: false,
        game_seed,
        move_heartbeat,
        // par.7 (Bauplan D4): das Gegner-Label nur, wenn die Gegner-Seite
        // Records schreibt.
        labels: Some(LabelSamplingConfig {
            net,
            record_rtv,
            profiled: true,
            opponent: opponent.map(|o| OpponentLabels {
                net: o.net,
                needed: o.record_sides != RecordSides::Primary,
            }),
        }),
        mode: LoopMode::Records { game_id },
        players: [player0, player1],
        preference_hits: if asym { Some(&greif_counter) } else { None },
        start_state,
        // Weg C (par.9c): der EINZIGE Pfad mit Abweichung. Default AUS
        // (`MOSAIC_DEVIATE_PROB=0`) ist byte-identisch zum Bestand. par.7:
        // je Seite das Netz dieser Seite.
        deviate_net: Some(nets),
        excursion_branch: Some(&excursion_cell),
        // Weg B (Umbau 2026-09-07): NUR der Ausflug-Aufruf selbst erzwingt
        // an seinem ersten Halbzug eine Abweichung -- die Hauptpartie nicht.
        is_excursion: excursion_run,
        excursion_deviated: if excursion_run { Some(&excursion_deviated) } else { None },
        // Klasse W: Seite per Hash aus dem Partie-Seed, Platzsuche mit eigenem
        // Budget, Rueckgabesuche mit den Sockel-Sims dieser Partie.
        dome_dice: dome_dice_place_sims.map(|place_sims| DomeDiceConfig {
            side: dome_dice_side(game_seed),
            net,
            place_sims,
            return_sims: base_sims,
            c_puct,
            search_config,
        }),
        // Klasse S: nur das Stempelfeld; Startsetzung und Tiling der S-Seite
        // laufen ueber `PlayerLoopConfig` mit der Basis-Config (FS4).
        aggr_side,
        // par.5e1: nur das Stempelfeld; der Modus sitzt in `agent_configs`.
        tiebreak_side,
        // par.7: nur das Stempelfeld; die Netze sitzen in `players`/`deviate_net`.
        opponent_side: opponent.map(|o| o.side),
        teacher,
    };
    let out = match unified_game_loop(scoring_ids, names, first_player, rng, cfg) {
        LoopOutput::Records(r) => r,
        LoopOutput::Summary(_) => unreachable!("Records-Modus konfiguriert"),
    };
    // par.7: Seitenfilter VOR der Rueckgabe, also auch vor Fortschrittsdatei und
    // Spiegel-Stempel in `run_net_self_play`. Ohne Gegner unveraendert.
    let out = match opponent {
        Some(o) => filter_record_sides(out, o.side, o.record_sides),
        None => out,
    };
    // par.5 (Sperre): "wie oft greift der Bauer" muss je Seite ausgewiesen
    // werden. ENTSCHEIDUNG eprintln statt Record-Feld (Begruendung im
    // Abschlussbericht dieses Auftrags): das Trainings-Record-Schema hat
    // mehrere Python-Konsumenten (self_play.py/neural_net.py/train.py), ein
    // zusaetzliches Feld auf JEDEM Step-Record waere ein Format-Eingriff mit
    // unklarer Downstream-Wirkung. Additiv NUR bei aktivem Knopf, ein
    // Prozess-Log statt eines Korpus-Feldes.
    if asym {
        let counts = greif_counter.get();
        let seite = vorzug_seite.unwrap_or(usize::MAX);
        eprintln!(
            "[asym_vorzug] game_id={game_id} seed={game_seed} zwangsseite={seite} greift_p0={} greift_p1={}",
            counts[0], counts[1]
        );
    }
    // Dritter Rueckgabewert: taugt dieser Ausflug? Fuer Nicht-Ausflug-Aufrufe
    // bedeutungslos (immer `false`), der Aufrufer wertet ihn nur beim Ausflug aus.
    (out, excursion_cell.take(), excursion_deviated.get())
}

/// Zusätzliche Sicherheitsmarge (über `net_game_timeout_secs +
/// EXTRA_GAME_TIMEOUT_SECS` hinaus) für den präemptiven Thread-Watchdog
/// unten -- gibt dem KOOPERATIVEN Timeout in `play_net_self_play_game`
/// (dessen eigener `guard`/`t_start.elapsed()`-Check) immer zuerst die
/// Chance, sauber mit einem `completed: false`-Teilresultat zurückzukehren
/// (besser als ein komplett leeres Ergebnis).
const WATCHDOG_MARGIN_SECS: u64 = 60;

/// Führt `f` mit einer HARTEN Wallclock-Deadline aus, präemptiv statt
/// kooperativ: `f` läuft in einem eigenen OS-Thread; überschreitet es
/// `deadline`, wartet der Aufrufer NICHT weiter -- er bekommt `None` und
/// macht sofort mit dem nächsten Spiel weiter.
///
/// Hintergrund (Root-Cause-Fix 2026-07-22, siehe `fill_large_factory` in
/// state.rs): `play_net_self_play_game`s eigener Hänger-Schutz
/// (`guard`/`t_start.elapsed()` in dessen Zug-Schleife) ist rein
/// KOOPERATIV -- er wird nur ZWISCHEN zwei Zügen geprüft. Hängt ein
/// EINZELNER Zug in einer tiefer liegenden, unbegrenzten Schleife (wie es
/// bei `fill_large_factory` der Fall war, aufgerufen aus
/// `setup_new_round`/`next_round` beim Rundenübergang, oder ebenso aus
/// `round_transition_deep::bootstrap_value_after_rounds`s Sampling), kommt
/// die Zug-Schleife nie wieder zu ihrer eigenen Deadline-Prüfung zurück --
/// der kooperative Timeout greift dann nicht, exakt der beobachtete Hänger
/// (1 nativer Thread spinnt auf 100%, alle anderen rayon-Worker idle,
/// Python-Hauptthread parkt in `WaitOnAddress` auf das `.collect()` der
/// gesamten Partie-Menge). Dieser Watchdog ist die einzige WIRKLICH
/// präemptive Absicherung: er schützt auch gegen künftige, heute noch
/// unbekannte unbegrenzte Schleifen tief im Aufrufbaum, ohne dass jede
/// einzelne Funktion selbst einen Deadline-Parameter durchreichen muss.
///
/// Trade-off: der gespawnte Thread wird NICHT abgebrochen (Rust/OS-Threads
/// sind nicht sicher von außen killbar) -- er läuft verwaist weiter, bis er
/// selbst terminiert oder der Prozess endet, und bindet bis dahin einen
/// CPU-Kern. Das ist bewusst hingenommen: besser 1 verwaister Kern als der
/// gesamte Chunk/Batch, der laut Beobachtung sonst komplett blockiert.
///
/// Review-Befund #23c (2026-10-01): bis dahin lieferte diese Funktion
/// `Option<T>`, und eine PANIC im Partie-Thread sah genauso aus wie eine
/// ueberschrittene Deadline -- der Thread endete, `tx` fiel ungesendet, und
/// `recv_timeout` kehrte (sofort!) mit `Disconnected` zurueck, was als
/// `None` und damit als "[Watchdog] ... Deadline" gemeldet wurde. Panicende
/// Partien fielen so still und falsch etikettiert aus den Korpora. Jetzt
/// faengt der Thread die Panic (`catch_unwind`) und reicht ihre Meldung als
/// [`WatchdogOutcome::Panicked`] zurueck; nur ein echtes Ueberschreiten ist
/// [`WatchdogOutcome::TimedOut`]. Der Standard-Panic-Hook druckt die Panic
/// weiterhin selbst nach stderr (mit Ort), `catch_unwind` aendert daran nichts.
fn run_with_watchdog<F, T>(deadline: std::time::Duration, f: F) -> WatchdogOutcome<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    let (tx, rx) = std::sync::mpsc::channel::<Result<T, String>>();
    std::thread::spawn(move || {
        // `AssertUnwindSafe`: nach einer Panic wird KEIN Zustand der Closure
        // weiterverwendet -- die Partie wird verworfen, ihre thread-lokalen
        // Groessen sterben mit diesem frischen Thread.
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
            .map_err(|payload| panic_payload_message(&*payload));
        let _ = tx.send(result);
    });
    match rx.recv_timeout(deadline) {
        Ok(Ok(v)) => WatchdogOutcome::Done(v),
        Ok(Err(msg)) => WatchdogOutcome::Panicked(msg),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => WatchdogOutcome::TimedOut,
        // Der Thread endete, ohne zu senden, obwohl `catch_unwind` jede
        // abwickelnde Panic faengt -- bleibt nur ein Abbruch ohne Abwicklung
        // (z. B. eine Panic in einem Destruktor waehrend der Abwicklung). Als
        // Panic gemeldet, nicht als Deadline: es ging keine Zeit verloren.
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            WatchdogOutcome::Panicked("Partie-Thread endete ohne Ergebnis und ohne fangbare Panic".into())
        }
    }
}

/// Ergebnis von [`run_with_watchdog`]: fertig, Panic im Partie-Thread, oder
/// harte Deadline ueberschritten (Review #23c: die beiden letzten sind
/// verschiedene Fehler und werden getrennt gemeldet und gezaehlt).
enum WatchdogOutcome<T> {
    Done(T),
    Panicked(String),
    TimedOut,
}

/// Zaehler der verworfenen Partien eines `run_net_self_play`-Aufrufs, getrennt
/// nach Ursache (Review #23c). Hauptpartien und Ausfluege zusammen.
#[derive(Default)]
struct SelfPlayAbortCounts {
    panics: AtomicU64,
    timeouts: AtomicU64,
}

impl SelfPlayAbortCounts {
    fn note_panic(&self) {
        self.panics.fetch_add(1, Ordering::Relaxed);
    }
    fn note_timeout(&self) {
        self.timeouts.fetch_add(1, Ordering::Relaxed);
    }
    /// Summenzeile fuer stderr, `None` wenn nichts abgebrochen ist.
    fn summary_line(&self, prefix: &str) -> Option<String> {
        let p = self.panics.load(Ordering::Relaxed);
        let t = self.timeouts.load(Ordering::Relaxed);
        if p == 0 && t == 0 {
            return None;
        }
        Some(format!("[selfplay_aborts] prefix={prefix} panics={p} watchdog_timeouts={t}"))
    }
}

/// Lesbarer Text einer Panic-Nutzlast (`panic!("...")` liefert `&str` oder
/// `String`, alles andere ist selten und wird nur benannt).
fn panic_payload_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = payload.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = payload.downcast_ref::<String>() {
        s.clone()
    } else {
        "<Panic-Nutzlast ohne Text>".to_string()
    }
}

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
    // Klasse S: ungueltige oder fehlende Werte VOR dem Lauf ablehnen (eine
    // S-Klasse, die still als G-G liefe, waere ein falsch etikettierter
    // Korpus). Ausflug + Stoerer wie F8 abgelehnt: der Ausflug erbte die
    // Stoerer-Seite nicht (`play_net_self_play_game` liest den Knopf mit
    // `excursion_run = true` gar nicht) und liefe als G-G-Fortsetzung einer
    // S-Partie weiter; die Ausfluege bleiben in der G-G-Klasse `value-excursion`
    // (Prereg par.4). Der Bauplan nennt fuer S keine Ausnahme (4.8: Ablehnung
    // der Kombination mit `--excursion-prob > 0`).
    // par.5e1 Frage 3: Seitenknopf des Stichentscheids, Kombinationen VOR dem Lauf.
    if let Some(msg) = tiebreak_side_conflict(
        tau_tiebreak_side_enabled(),
        search_config.tau_tiebreak_q,
        dome_dice_enabled(),
        aggr_side_enabled(),
        excursion_prob() > 0.0,
    ) {
        return Err(msg);
    }
    aggr_side_params()?;
    if aggr_side_enabled() && excursion_prob() > 0.0 {
        return Err(format!(
            "MOSAIC_AGGR_SIDE=1 und MOSAIC_EXCURSION_PROB={} schliessen sich aus (wie F8, \
             PREREG_asymmetric_selfplay.md par.3a): Ausfluege bleiben in der G-G-Klasse.",
            excursion_prob()
        ));
    }
    // par.7 (Exploiter-Gegner): Seitenfilter und verbotene Kombinationen VOR dem
    // Lauf (Bauplan D5); ein ungueltiger Filter ist ein harter Fehler.
    let opponent_path = opponent_model_path();
    let sides = record_sides()?;
    let opp_sims = opponent_sims()?;
    if let Some(msg) = opponent_conflict(
        opponent_path.is_some(),
        sides,
        opp_sims.is_some(),
        dome_dice_enabled(),
        aggr_side_enabled(),
        tau_tiebreak_side_enabled(),
        excursion_prob() > 0.0,
        record_rtv,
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
        opponent_path.is_some(),
        dome_dice_enabled(),
        aggr_side_enabled(),
        excursion_prob() > 0.0,
        pcr_full_prob.is_some(),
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
    // par.7: das Gegner-Netz EINMAL je Lauf laden (eigenes `Arc`, eigener
    // Sammel-Faden bei aktivem Weg V). `None` = Bestand.
    let opponent_net: Option<std::sync::Arc<Net>> = match &opponent_path {
        None => None,
        Some(p) => Some(std::sync::Arc::new(
            Net::load_auto(p).map_err(|e| format!("MOSAIC_OPPONENT_MODEL={p}: {e}"))?,
        )),
    };
    if let Some(opp) = &opponent_net {
        crate::net_batcher::ensure_batcher_for(opp);
    }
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
    // par.7c: nach der groesseren Sims-Zahl (Gegner-Seite kann tiefer suchen).
    let watchdog_sims = base_sims.max(opp_sims.unwrap_or(base_sims))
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
    let play = |i: usize| -> Vec<Value> {
        let partie_seed = seed.wrapping_add((i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut rng = StdRng::seed_from_u64(partie_seed);
        // Seeding-Zweig (par.3): Stellung statt Frischstart. `json_to_state`
        // verbraucht den Partie-RNG fuer die Neumischung der VERDECKTEN
        // Sammlungen (serialize.rs:873ff) -- dieselbe Stellung bekommt so je
        // Partie andere verdeckte Zuege, deterministisch je partie_seed.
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
                            "[seed_position] game_id={prefix}_g{} seed={partie_seed} idx={idx} source={source}",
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
        // par.7: Klon des Gegner-Netzes fuer den Partie-Thread (Ausflug: keiner).
        let opponent_thread: Option<std::sync::Arc<Net>> = opponent_net.as_ref().map(std::sync::Arc::clone);
        // DAgger: Klon des Lehrer-Netzes fuer den Partie-Thread (Ausflug: keiner).
        let teacher_thread: Option<std::sync::Arc<Net>> = teacher_net.as_ref().map(std::sync::Arc::clone);
        let teacher_cfg_thread = teacher_search_config;
        let gid_thread = gid.clone();
        let move_counter_thread = Arc::clone(&move_counter);
        // Spiegelknopf (PREREG_tie_mirror.md par.2): EINE Muenze je Partie, aus
        // `partie_seed` abgeleitet (eigener Distinguisher, der Partie-`rng`
        // bleibt unberuehrt). Hier in der aeusseren Closure geworfen, damit
        // der Ausflug unten DENSELBEN Wert uebernimmt (dieselbe Welt, derselbe
        // Stil). `p = 0` (Default): kein Wurf, `false`, kein Record-Feld.
        let tie_p = crate::tie_mirror::tie_mirror_p();
        let tie_mirrored = crate::tie_mirror::tie_mirror_coin(tie_p, partie_seed);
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
                Some(crate::net_mcts::game_weight_from_seed(partie_seed, streuung_max))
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
            crate::plate_builder::set_game_seed(Some(partie_seed));
            // par.10.15: Lehrer-Suchen in diesem Partie-Faden nur vormerken.
            if defer_teacher_here {
                DEFERRED_TEACHER_JOBS.with(|c| *c.borrow_mut() = Some(Vec::new()));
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
                        partie_seed, start_state, search_config, false,
                        opponent_thread.as_deref(), teacher,
                    )
                },
            );
            let jobs = DEFERRED_TEACHER_JOBS.with(|c| c.borrow_mut().take()).unwrap_or_default();
            (played, jobs)
        });
        let (mut steps, excursion_branch) = match result {
            WatchdogOutcome::Done(((v, b, _), jobs)) => {
                if !jobs.is_empty() {
                    if let Ok(mut store) = deferred_store.lock() {
                        store.insert(i, (partie_seed, tie_mirrored, jobs));
                    }
                }
                (v, b)
            }
            WatchdogOutcome::Panicked(msg) => {
                // Review #23c: eine Panic ist ein Programmfehler, keine
                // Zeitueberschreitung -- eigene Zeile, eigener Zaehler.
                abort_counts.note_panic();
                eprintln!(
                    "⚠️  [Panic] Spiel {gid} (seed={partie_seed}) brach mit einer Panic ab -- \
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
        if let Some(ExcursionBranch { state: mut branch_state, branch_kl }) = excursion_branch {
            // Eigener, aus `partie_seed` abgeleiteter Ausflug-Seed
            // (Determinismus-Vorgabe) -- unabhaengig vom Hauptpartie-Strom,
            // reservierter Zaehler (siehe `EXCURSION_GAME_SEED_COUNTER`-Doku).
            let excursion_seed = crate::net_mcts::derive_search_seed(
                partie_seed ^ EXCURSION_SEED_DISTINGUISHER,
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
                // `partie_seed`.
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
                            None, // par.7: Ausflug ohne Gegner (abgelehnt, Bauplan D5)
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
    if let Some(opp) = &opponent_net {
        crate::net_batcher::release_batcher_for(opp);
    }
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
/// (DFS-Blatt, deterministisch — Champion-Spielstil) bis Spielende fort.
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
const STAGE3_HANG_ALARM_SECS: u64 = 3_600 * ARENA_HANG_ALARM_FACTOR;

/// Ein Spiel Stufe 3 (Brett 0) vs. Stufe 1 (Brett 1), dasselbe Netz. Analog zu
/// `play_net_vs_net_game`, nur dass Brett 0 bis einschliesslich Runde
/// `stage3_max_round` `stage3_choose_action` nutzt (danach faellt es auf
/// reine Stufe 1 zurueck -- Kosten-Hebel, siehe stage3_choose_action).
#[allow(clippy::too_many_arguments)]
fn play_stage3_vs_stage1_game<R: Rng + ?Sized>(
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

#[cfg(test)]
pub(crate) mod tests {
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
                aggr_side: None,
                tiebreak_side: None,
                opponent_side: None,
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
            aggr_side: None,
            tiebreak_side: None,
            opponent_side: None,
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
                aggr_side: None,
                tiebreak_side: None,
                opponent_side: None,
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
                "Seed {seed}: {} Steps — Deadlock-Verdacht (Tiling-End-Schleife)",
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
    const NET_PARITY_EXCLUDED_FIELDS: [&str; 5] =
        ["round_transition_value", "bootstrap_value", "root_win_p", "search_sims", "tiling_choice"];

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
                crate::net_mcts::SearchConfig::from_env(), false, None,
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
                None, // opponent (par.7): Bestand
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
                None, // opponent (par.7): Bestand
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
                (a(0), 26, 0.40, None),
                (a(1), 25, 0.60, None),
                (a(2), 12, 0.95, None),
                (a(3), 0, 0.0, None),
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
            children: vec![(a(0), 25, 0.60, None), (a(1), 26, 0.60, None), (a(2), 26, 0.60, None)],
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
        let own_zero = RootOwnStats { children: vec![(a(3), 0, 0.99, None), (a(0), 26, 0.40, None)], n_min: 0 };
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
            let spalte = (seed % 6) as usize;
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
                                crate::provocation::Modus::Fest(spalte),
                            ));
                            let fest = generate_valid_moves(&game.state);
                            assert!(
                                fest.iter().all(|m| aus.contains(m)),
                                "Seed {seed}, Runde {}: Fest-Ergebnis (Spalte {spalte}) muss Teilmenge \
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
        for (seed, spalte) in [(61u64, 0usize), (62, 2), (63, 5)] {
            crate::provocation::set_mode_override_for_test(Some(crate::provocation::Modus::Fest(spalte)));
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
                "Seed {seed}, Spalte {spalte}: Partie mit aktiver Provokation muss Phase::Final \
                 erreichen (kein Deadlock, guard={guard})"
            );
            crate::provocation::set_mode_override_for_test(None);
        }
    }

    // ── Baustein 1: MOSAIC_ASYM_VORZUG (PREREG_asymmetric_curriculum.md) ────

    /// Default (Env-Var ungesetzt) muss Bestandsverhalten sein: kein
    /// asymmetrischer Vorzug, `play_net_self_play_game` bleibt bei
    /// `vorzug: true` beidseitig.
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
}

// ANHANG fuer engine/src/self_play.rs -- ans DATEIENDE haengen.
// PREREG_stack_draw_reservation_rule.md par.6b: netzfreier Beleg fuer den
// Mechanismus hinter par.4c.
//
// Die Korpus-Messung (par.4c) konnte zwei Dinge nicht: sie sah nur Ziehungen,
// die tatsaechlich Punkte kosteten (bei Punktestand 0 ist die Ziehung gratis
// und damit unsichtbar), und ihre Zustaende stammten aus dem Spiel eines
// bestimmten Netzes. Dieser Test raeumt beides ab: der Punktestand wird hoch
// gesetzt, damit die WAHRE Tiefe sichtbar wird, und die Bretter werden
// konstruiert statt gespielt.
//
// Gemessen wird je Fall die Zahl der Ziehungen, die
// `resolve_and_apply_stack_draw` ausfuehrt -- ablesbar am Punkteverbrauch,
// weil `apply_paid_cost` (game.rs:182) die einzige Aufrufstelle im Drafting
// ist.

#[cfg(test)]
mod stack_draw_depth_probe {
    use super::*;
    use crate::dome::SpaceType;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    /// Punktestand, mit dem die Fälle starten -- hoch genug, dass der
    /// Null-Boden (`apply_paid_cost` zahlt nur den vorhandenen Rest) die
    /// Ziehtiefe NICHT abschneidet. Genau diese Deckelung macht die
    /// Korpus-Zahlen aus par.4c zu Untergrenzen.
    const START_SCORE: i32 = 60;

    /// Baut einen ziehbereiten Zustand: Wertungsplatten gesetzt,
    /// Startkuppel-Pflicht erledigt, Spieler 0 am Zug.
    pub(super) fn ziehbereites_spiel(scoring_ids: Vec<usize>, seed: u64) -> Game {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut state = crate::state::setup_new_game(["A".into(), "B".into()], 0, &mut rng);
        state.scoring_tile_ids = scoring_ids;
        for p in state.players.iter_mut() {
            p.start_tile_pending = false;
            p.score = START_SCORE;
        }
        assert!(state.dome_tile_pool.len() > 1, "Test braucht einen Pool mit mehreren Platten");
        Game { state }
    }

    /// Legt `n_platten` Platten aus dem Stapel auf freie Slots von Spieler 0
    /// und fuellt davon `n_gefuellt` Spezialfelder. Rueckgabe: wie viele
    /// Spezialfelder danach LEER sind (= `special_empty`, die Groesse, an der
    /// Kriterium 6 haengt).
    pub(super) fn brett_vorbereiten(game: &mut Game, n_platten: usize, n_gefuellt: usize) -> usize {
        let mut gelegt = 0usize;
        'slots: for sr in 0..3 {
            for sc in 0..3 {
                if gelegt >= n_platten {
                    break 'slots;
                }
                if game.state.players[0].dome_grid.dome_slots[sr][sc].is_some() {
                    continue;
                }
                // Special-Platten bevorzugt -- nur sie tragen zu
                // `special_empty` bei.
                let idx = game
                    .state
                    .dome_tile_pool
                    .iter()
                    .position(|t| t.is_special_type())
                    .unwrap_or(0);
                let tile = game.state.dome_tile_pool.remove(idx);
                if game.state.players[0].dome_grid.place_dome_tile(tile, sr, sc).is_ok() {
                    gelegt += 1;
                }
            }
        }
        let mut noch_zu_fuellen = n_gefuellt;
        for sr in 0..3 {
            for sc in 0..3 {
                let Some(slot) = game.state.players[0].dome_grid.dome_slots[sr][sc].as_mut() else {
                    continue;
                };
                let Some(si) = slot.special_space_idx() else { continue };
                if noch_zu_fuellen > 0 && !slot.spaces[si].is_filled() {
                    slot.spaces[si].placed_special = true;
                    noch_zu_fuellen -= 1;
                }
            }
        }
        let p = &game.state.players[0];
        let mut leer = 0usize;
        for sr in 0..3 {
            for sc in 0..3 {
                if let Some(slot) = p.dome_grid.dome_slots[sr][sc].as_ref() {
                    leer += slot
                        .spaces
                        .iter()
                        .filter(|sp| sp.space_type == SpaceType::Special && !sp.is_filled())
                        .count();
                }
            }
        }
        leer
    }

    /// Zieht EINEN Stapelzug durch und gibt die Zahl der Ziehungen zurueck.
    pub(super) fn ziehtiefe(mut game: Game) -> (usize, usize, f64) {
        let vorher = game.state.players[0].score;
        let leer = {
            let p = &game.state.players[0];
            let mut n = 0usize;
            for sr in 0..3 {
                for sc in 0..3 {
                    if let Some(slot) = p.dome_grid.dome_slots[sr][sc].as_ref() {
                        n += slot
                            .spaces
                            .iter()
                            .filter(|sp| sp.space_type == SpaceType::Special && !sp.is_filled())
                            .count();
                    }
                }
            }
            n
        };
        let niveau = crate::scoring::scoring_progress(
            &game.state.players[0],
            &game.state.scoring_tile_ids,
        );
        resolve_and_apply_stack_draw(&mut game).expect("Stapelzug muss aufloesen");
        let tiefe = (vorher - game.state.players[0].score) as usize;
        (tiefe, leer, niveau)
    }

    /// Die eigentliche Sonde: dieselben Bretter einmal MIT und einmal OHNE
    /// Wertungsplatte 6 (Code-Index 6, Spezialfelder), ueber mehrere Grade der
    /// Brett-Fuellung. Erwartung aus par.1c/par.4c: ohne Platte 6 immer Tiefe
    /// 1, mit Platte 6 tiefer, solange das Brettniveau negativ ist.
    ///
    /// Nutzer-Freigabe 2026-08-25: die Plattenwahl darf hier frei gesetzt
    /// werden, die Fokus-Regel "nur k1" gilt fuer diesen Diagnose-Test nicht.
    #[test]
    fn ziehtiefe_haengt_an_wertungsplatte_6_und_am_brettniveau() {
        // Die beiden Arme unterscheiden sich in GENAU EINER Groesse: welche
        // Seite des Paares (6, 3) im Spiel ist. Kriterium 6 = Spezialfelder
        // (das einzige negative), Kriterium 3 = mehrfarbige Felder. 0 und 4
        // sind in beiden Armen identisch.
        //
        // KORREKTUR beim Bau: der erste Entwurf verglich [0,4,6] gegen
        // [0,4,1] -- ungueltig, denn (4, 1) ist selbst ein Ausschlusspaar
        // (`MUTUALLY_EXCLUSIVE_PAIRS`, scoring.rs:60-65). Der Test prueft die
        // Gueltigkeit jetzt selbst, statt sie anzunehmen.
        let mit: Vec<usize> = vec![0, 4, 6];
        let ohne: Vec<usize> = vec![0, 4, 3];

        for satz in [&mit, &ohne] {
            for &id in satz.iter() {
                if let Some(partner) = crate::scoring::exclusion_partner(id) {
                    assert!(
                        !satz.contains(&partner),
                        "ungueltiger Plattensatz {satz:?}: {id} und {partner} schliessen sich aus"
                    );
                }
            }
        }

        println!("\n{:<10}{:>10}{:>12}{:>12}{:>10}", "Platten", "Spez. leer", "Niveau", "Tiefe m.6", "o. 6");
        let mut tiefen_mit = Vec::new();
        let mut tiefen_ohne = Vec::new();
        for (n_platten, n_gefuellt) in [(0usize, 0usize), (2, 0), (4, 0), (4, 2), (4, 4), (6, 6), (8, 8)] {
            let mut g_mit = ziehbereites_spiel(mit.clone(), 42);
            let leer = brett_vorbereiten(&mut g_mit, n_platten, n_gefuellt);
            let (t_mit, _, niveau) = ziehtiefe(g_mit);

            let mut g_ohne = ziehbereites_spiel(ohne.clone(), 42);
            brett_vorbereiten(&mut g_ohne, n_platten, n_gefuellt);
            let (t_ohne, _, _) = ziehtiefe(g_ohne);

            println!("{n_platten:<10}{leer:>10}{niveau:>12.2}{t_mit:>12}{t_ohne:>10}");
            tiefen_mit.push(t_mit);
            tiefen_ohne.push(t_ohne);
        }

        // Qualitative Zusicherungen -- bewusst schwach gehalten, die Tabelle
        // oben ist das eigentliche Ergebnis.
        assert!(
            tiefen_ohne.iter().all(|&t| t >= 1),
            "jede Aufloesung braucht mindestens den Pflicht-Peek"
        );
        assert!(
            tiefen_mit.iter().max() > tiefen_ohne.iter().max(),
            "mit Wertungsplatte 6 muss mindestens ein Fall tiefer ziehen als jeder Fall ohne \
             (par.4c: 92 % Tiefe 1 ohne Platte 6, tiefe Serien nur mit ihr)"
        );
    }
}

#[cfg(test)]
mod stack_draw_depth_columns {
    //! PREREG_stack_draw_reservation_rule.md par.6d: stellt der Spaltenbau die
    //! Pathologie aus par.6b von selbst ab?
    //!
    //! Nutzer-Frage 2026-08-25: der Messkorpus aus par.4c stammt von einem
    //! Spieler, der KEINE Spalten schliesst. Fuer den Mechanismus ist das egal
    //! (par.6b arbeitet auf konstruierten Brettern), fuer das URTEIL nicht --
    //! deshalb hier dieselbe Sonde, aber mit Kriterium 1 (vertikale Reihen,
    //! Gewicht 7) im Plattensatz und mit teilgefuellten Spalten.
    //!
    //! Erwartung: `scoring_progress` steigt beim Spaltenbau schnell (Gewicht 7,
    //! quadratisch im Fuellstand), das Niveau wird also frueher positiv, und
    //! die tiefen Ziehungen hoeren von selbst auf.
    use super::stack_draw_depth_probe::*;
    use super::*;

    /// Fuellt bis zu `n` Zellen der Rasterspalte `spalte` bei Spieler 0 --
    /// je Zelle mit der Farbe, die sie fordert (Wild nimmt die erste beste).
    /// Rueckgabe: wie viele Zellen tatsaechlich gefuellt wurden.
    fn spalte_fuellen(game: &mut Game, spalte: usize, n: usize) -> usize {
        let mut gefuellt = 0usize;
        for r in 0..6 {
            if gefuellt >= n {
                break;
            }
            let farbe = {
                let Some(sp) = game.state.players[0].dome_grid.get_space(r, spalte) else {
                    continue;
                };
                if sp.is_filled() {
                    continue;
                }
                match sp.space_type {
                    crate::dome::SpaceType::Normal => match sp.required_color {
                        Some(f) => f,
                        None => continue,
                    },
                    crate::dome::SpaceType::Wild => crate::tile::TileColor::NORMAL[0],
                    crate::dome::SpaceType::Special => continue,
                }
            };
            if game.state.players[0].dome_grid.place_tile(r, spalte, farbe).is_ok() {
                gefuellt += 1;
            }
        }
        gefuellt
    }

    /// Legt `n` Platten in POOL-Reihenfolge (kein Special-Vorzug, anders als
    /// `brett_vorbereiten`) und fuellt danach so viele Spezialfelder, dass
    /// genau `leer_lassen` leer bleiben. Damit ist `special_empty` eine
    /// KONTROLLIERTE Konstante statt eine Folge der Plattenwahl -- das war die
    /// Schwaeche des ersten Durchlaufs.
    fn brett_gemischt(game: &mut Game, n_platten: usize, leer_lassen: usize) -> usize {
        let mut gelegt = 0usize;
        'slots: for sr in 0..3 {
            for sc in 0..3 {
                if gelegt >= n_platten {
                    break 'slots;
                }
                if game.state.players[0].dome_grid.dome_slots[sr][sc].is_some() {
                    continue;
                }
                if game.state.dome_tile_pool.is_empty() {
                    break 'slots;
                }
                let tile = game.state.dome_tile_pool.remove(0);
                if game.state.players[0].dome_grid.place_dome_tile(tile, sr, sc).is_ok() {
                    gelegt += 1;
                }
            }
        }
        // alle Spezialfelder einsammeln, dann alle bis auf `leer_lassen` fuellen
        let mut adressen = Vec::new();
        for sr in 0..3 {
            for sc in 0..3 {
                if let Some(slot) = game.state.players[0].dome_grid.dome_slots[sr][sc].as_ref() {
                    if let Some(si) = slot.special_space_idx() {
                        if !slot.spaces[si].is_filled() {
                            adressen.push((sr, sc, si));
                        }
                    }
                }
            }
        }
        let zu_fuellen = adressen.len().saturating_sub(leer_lassen);
        for &(sr, sc, si) in adressen.iter().take(zu_fuellen) {
            if let Some(slot) = game.state.players[0].dome_grid.dome_slots[sr][sc].as_mut() {
                slot.spaces[si].placed_special = true;
            }
        }
        adressen.len().min(leer_lassen)
    }

    /// Faire Fassung: `special_empty` fest auf 2, Plattenwahl ohne Vorzug,
    /// variiert wird NUR der Spalten-Fuellstand. Beantwortet die Frage aus
    /// par.6d ohne die Konfundierung des ersten Durchlaufs.
    #[test]
    fn spaltenfuellstand_gegen_festes_spezialfeld_defizit() {
        let mit_spalten: Vec<usize> = vec![0, 1, 6];
        let ohne_spalten: Vec<usize> = vec![0, 4, 6];
        println!(
            "
{:<14}{:>12}{:>12}{:>12}{:>12}{:>12}",
            "Spalte voll", "Spez. leer", "Niveau k1", "Tiefe k1", "Niveau k4", "Tiefe k4"
        );
        for n_spalte in [0usize, 2, 3, 4, 5, 6] {
            let mut g1 = ziehbereites_spiel(mit_spalten.clone(), 42);
            let leer1 = brett_gemischt(&mut g1, 6, 2);
            let voll1 = spalte_fuellen(&mut g1, 0, n_spalte);
            let (t1, _, niveau1) = ziehtiefe(g1);

            let mut g4 = ziehbereites_spiel(ohne_spalten.clone(), 42);
            brett_gemischt(&mut g4, 6, 2);
            spalte_fuellen(&mut g4, 0, n_spalte);
            let (t4, _, niveau4) = ziehtiefe(g4);

            println!(
                "{voll1:<14}{leer1:>12}{niveau1:>12.2}{t1:>12}{niveau4:>12.2}{t4:>12}"
            );
        }
    }

    #[test]
    fn spaltenbau_beendet_die_tiefen_ziehungen_von_selbst() {
        // Beide Arme tragen Kriterium 6 (die Ursache der tiefen Ziehungen).
        // Sie unterscheiden sich darin, ob der Fortschritt beim Spaltenbau
        // ueberhaupt BELOHNT wird: Kriterium 1 (vertikale Reihen, Gewicht 7)
        // gegen Kriterium 4 (aeussere Felder, Gewicht 1 je Randfliese).
        // (4, 1) ist ein Ausschlusspaar, beide gehen also nicht zugleich.
        let mit_spalten: Vec<usize> = vec![0, 1, 6];
        let ohne_spalten: Vec<usize> = vec![0, 4, 6];
        for satz in [&mit_spalten, &ohne_spalten] {
            for &id in satz.iter() {
                if let Some(partner) = crate::scoring::exclusion_partner(id) {
                    assert!(!satz.contains(&partner), "ungueltiger Plattensatz {satz:?}");
                }
            }
        }

        println!(
            "\n{:<12}{:>12}{:>12}{:>14}{:>12}{:>14}",
            "Platten", "Spalte voll", "Niveau k1", "Tiefe k1", "Niveau k4", "Tiefe k4"
        );
        let mut tiefen_k1 = Vec::new();
        for (n_platten, n_spalte) in
            [(4usize, 0usize), (4, 2), (4, 4), (6, 4), (6, 6), (8, 6)]
        {
            let mut g1 = ziehbereites_spiel(mit_spalten.clone(), 42);
            brett_vorbereiten(&mut g1, n_platten, 0);
            let voll1 = spalte_fuellen(&mut g1, 0, n_spalte);
            let (t1, _, niveau1) = ziehtiefe(g1);

            let mut g4 = ziehbereites_spiel(ohne_spalten.clone(), 42);
            brett_vorbereiten(&mut g4, n_platten, 0);
            spalte_fuellen(&mut g4, 0, n_spalte);
            let (t4, _, niveau4) = ziehtiefe(g4);

            println!(
                "{n_platten:<12}{voll1:>12}{niveau1:>12.2}{t1:>14}{niveau4:>12.2}{t4:>14}"
            );
            tiefen_k1.push(t1);
        }

        assert!(
            tiefen_k1.iter().all(|&t| t >= 1),
            "jede Aufloesung braucht mindestens den Pflicht-Peek"
        );
    }
}

#[cfg(test)]
mod stack_draw_reservation_check {
    //! Wirkung und Kosten der reparierten Regel
    //! (`PREREG_stack_draw_reservation_rule.md`, STATUS "Reparatur der
    //! Blindzieh-Stopp-Regel"). Netzfrei, konstruierte Bretter -- dieselben
    //! wie in par.6b, damit die Zahlen nebeneinander stehen.
    //!
    //! Der Knopf wird per `set_var` im Test gesetzt; weil
    //! `stack_draw_reservation()` seinen Wert in einem `OnceLock` festhaelt,
    //! kann EIN Testlauf nur EINEN Arm sehen. Deshalb misst dieser Test nur
    //! den Arm, der gerade eingestellt ist, und gibt ihn mit aus -- der
    //! Vergleich entsteht aus zwei Laeufen, nicht aus einem.
    use super::stack_draw_depth_probe::*;
    use std::time::Instant;

    #[test]
    fn tiefe_und_kosten_der_aktiven_fassung() {
        let arm = if super::stack_draw_reservation() { "REPARIERT" } else { "BESTAND" };
        println!("\nArm: {arm}  (MOSAIC_STACK_DRAW_RESERVATION)");
        println!("{:<10}{:>12}{:>10}{:>14}", "Platten", "Spez. leer", "Tiefe", "Zeit je Zug");
        for (n_platten, n_gefuellt) in [(2usize, 2usize), (4, 2), (4, 4), (6, 6)] {
            let mut g = ziehbereites_spiel(vec![0, 4, 6], 42);
            let leer = brett_vorbereiten(&mut g, n_platten, n_gefuellt);
            let t0 = Instant::now();
            let (tiefe, _, _) = ziehtiefe(g);
            let dt = t0.elapsed();
            println!("{n_platten:<10}{leer:>12}{tiefe:>10}{:>13.1?}", dt);
        }
    }
}

// ── Rueckgabe-Reihenfolge (PREREG_dome_return_order.md par.4) ────────────────
#[cfg(test)]
mod return_order_tests {
    use super::*;
    use crate::dome::{DomeSpace, DomeTile};
    use crate::tile::TileColor;

    /// Platte mit drei Normalfeldern einer Farbe und einem vierten Feld
    /// (`special = true` -> Spezialfeld, sonst Jokerfeld) -- genau der Aufbau
    /// der echten Platten (`dome.rs::build_dome_tile_pool`: 3 Normal + 1
    /// Sonderfeld).
    fn tile(id: usize, color: TileColor, special: bool) -> DomeTile {
        let sonder = if special { DomeSpace::special() } else { DomeSpace::wild() };
        DomeTile::new(
            id,
            vec![
                DomeSpace::normal(color),
                DomeSpace::normal(color),
                DomeSpace::normal(color),
                sonder,
            ],
            if special { 3 } else { 0 },
        )
    }

    /// Zustand mit gefuelltem `pending_stack_draw` und EINER gebundenen
    /// Musterreihe des Spielers am Zug.
    fn state_with_draw(drawn: Vec<DomeTile>, bound_color: TileColor) -> GameState {
        let mut rng = StdRng::seed_from_u64(11);
        let mut game = Game::start(["A".into(), "B".into()], 0, vec![0, 1, 2], &mut rng);
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        let pi = game.state.current_player;
        // Reihe 2 (Index 1) auf `bound_color` binden, noch nicht voll.
        game.state.players[pi].pattern_lines[1].add_tiles(&[bound_color]);
        game.state.pending_stack_draw = drawn;
        game.state
    }

    /// (c) Der Permutations-Helfer: drei Platten -> genau sechs VERSCHIEDENE
    /// Reihenfolgen, eine Platte -> genau eine. Die erste ist immer die
    /// Eingabe- (= Zieh-)Reihenfolge, worauf die Gleichstandsregel baut.
    #[test]
    fn order_permutations_counts_and_starts_with_the_draw_order() {
        let three = order_permutations(&[7, 8, 9]);
        assert_eq!(three.len(), 6, "3! = 6 Reihenfolgen");
        assert_eq!(three[0], vec![7, 8, 9], "erste Reihenfolge = Ziehreihenfolge");
        let mut seen: Vec<Vec<usize>> = three.clone();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), 6, "alle sechs muessen verschieden sein");
        assert_eq!(order_permutations(&[7]), vec![vec![7]], "1! = 1");
        assert_eq!(order_permutations(&[]), vec![Vec::<usize>::new()], "0! = 1");
        // Der Deckel: mehr als RETURN_ORDER_MAX_PERMUTED Restplatten
        // permutieren nur den Kopf, der Schwanz bleibt in Ziehreihenfolge.
        let capped = return_order_candidates(&[1, 2, 3, 4, 5]);
        assert_eq!(capped.len(), 6, "hoechstens 3! Kandidaten");
        assert!(capped.iter().all(|c| c[3..] == [4, 5]), "Schwanz bleibt stehen");
        assert_eq!(capped[0], vec![1, 2, 3, 4, 5], "Kandidat 0 = Ziehreihenfolge");
    }

    /// Gleichstands-Helfer (der einzige Teil von Modus 1, der ohne Netz
    /// pruefbar ist): groesster Wert gewinnt, bei Gleichstand der ERSTE
    /// Kandidat -- und Kandidat 0 ist die Ziehreihenfolge.
    #[test]
    fn best_scored_index_prefers_the_first_candidate_on_a_tie() {
        assert_eq!(best_scored_index(&[0.5, 0.5, 0.5]), 0, "Gleichstand -> Ziehreihenfolge");
        assert_eq!(best_scored_index(&[0.5, 0.9, 0.7]), 1);
        assert_eq!(best_scored_index(&[0.9, 0.9, 0.2]), 0, "erster der beiden Besten");
        assert_eq!(best_scored_index(&[]), 0);
        assert_eq!(best_scored_index(&[0.1, f64::NAN]), 0, "NaN ueberholt nie");
        assert_eq!(
            best_scored_index(&[f64::NAN, 0.1]),
            0,
            "NaN an Position 0 -> Ziehreihenfolge bleibt (sicherer Rueckfall)"
        );
        // Ein ausgefallener Kandidat traegt NEG_INFINITY und kann nie gewinnen.
        assert_eq!(best_scored_index(&[f64::NEG_INFINITY, 0.4]), 1);
    }

    /// (a) Modus 0 gibt exakt die Ziehreihenfolge zurueck -- fuer jede
    /// Kombination aus Restplatten. Das ist die Bitidentitaets-Zusage aus
    /// par.4: kein Klon, kein Netzaufruf, keine Zufallszahl.
    #[test]
    fn mode_zero_returns_the_draw_order() {
        let drawn = vec![
            tile(101, TileColor::Blau, false),
            tile(102, TileColor::Rot, true),
            tile(103, TileColor::Gelb, false),
        ];
        let state = state_with_draw(drawn, TileColor::Gelb);
        let (sr, sc) = state.players[state.current_player].dome_grid.empty_slots()[0];
        for chosen in [101usize, 102, 103] {
            let want: Vec<usize> = state
                .pending_stack_draw
                .iter()
                .filter(|t| t.tile_id != chosen)
                .map(|t| t.tile_id)
                .collect();
            assert_eq!(
                choose_return_order(&state, chosen, sr, sc, 0, 0, None),
                want,
                "Modus 0 muss die Ziehreihenfolge liefern (chosen={chosen})"
            );
        }
    }

    /// (b) Modus 2 an einem konstruierten Zustand mit ZWEI Restplatten, von
    /// denen eine offensichtlich passt: der Rueckleger sammelt Gelb, also
    /// bedienen die drei Gelb-Felder der einen Platte seine offene
    /// Musterreihe, die Blau-Felder der anderen nicht. Die passende muss
    /// OBEN liegen, und oben ist Position 0 (game.rs:187 zieht per
    /// `remove(0)`, game.rs:290 legt per `push` ans Ende -- innerhalb des
    /// Blocks kommt `return_order[0]` also zuerst wieder).
    #[test]
    fn mode_two_puts_the_matching_tile_on_top() {
        // Ziehreihenfolge bewusst UNGUENSTIG: die passende Platte kommt als
        // letzte, Modus 2 muss sie nach vorne ziehen.
        let drawn = vec![
            tile(201, TileColor::Rot, false),  // behalten
            tile(202, TileColor::Blau, false), // passt nicht (keine Blau-Reihe)
            tile(203, TileColor::Gelb, false), // passt (Reihe auf Gelb gebunden)
        ];
        let state = state_with_draw(drawn, TileColor::Gelb);
        let (sr, sc) = state.players[state.current_player].dome_grid.empty_slots()[0];
        assert_eq!(
            choose_return_order(&state, 201, sr, sc, 0, 2, None),
            vec![203, 202],
            "die passende Platte gehoert an Position 0 (= kommt zuerst wieder)"
        );
        // Gegenprobe: ist die Reihe auf BLAU gebunden, dreht sich die
        // Rangfolge -- und die Ziehreihenfolge bleibt stehen.
        let drawn = vec![
            tile(201, TileColor::Rot, false),
            tile(202, TileColor::Blau, false),
            tile(203, TileColor::Gelb, false),
        ];
        let state = state_with_draw(drawn, TileColor::Blau);
        assert_eq!(
            choose_return_order(&state, 201, sr, sc, 0, 2, None),
            vec![202, 203],
            "jetzt passt die erste Platte -- Ziehreihenfolge bleibt"
        );
    }

    /// Die Handregel selbst: Spezialfeld zaehlt 2, Jokerfeld 1, ein
    /// Normalfeld nur bei gebundener Musterreihe derselben Farbe.
    #[test]
    fn tile_score_counts_special_wild_and_matching_rows() {
        let state = state_with_draw(Vec::new(), TileColor::Gelb);
        let pi = state.current_player;
        // 3x Gelb (Treffer) + Spezialfeld = 3 + 2.
        assert_eq!(return_order_tile_score(&state, pi, &tile(1, TileColor::Gelb, true)), 5);
        // 3x Gelb (Treffer) + Jokerfeld = 3 + 1.
        assert_eq!(return_order_tile_score(&state, pi, &tile(2, TileColor::Gelb, false)), 4);
        // 3x Blau (kein Treffer) + Jokerfeld = 0 + 1.
        assert_eq!(return_order_tile_score(&state, pi, &tile(3, TileColor::Blau, false)), 1);
    }

    /// Ohne Netz faellt Modus 1 auf die Ziehreihenfolge zurueck (statt eine
    /// Partie zu reissen) -- das ist der Pfad der netzlosen Aufrufer.
    #[test]
    fn mode_one_without_a_net_falls_back_to_the_draw_order() {
        let drawn = vec![
            tile(301, TileColor::Rot, false),
            tile(302, TileColor::Blau, false),
            tile(303, TileColor::Gelb, false),
        ];
        let state = state_with_draw(drawn, TileColor::Gelb);
        let (sr, sc) = state.players[state.current_player].dome_grid.empty_slots()[0];
        assert_eq!(choose_return_order(&state, 301, sr, sc, 0, 1, None), vec![302, 303]);
    }
}

// ── Erzeugungs-Streuung der Rueckgabe-Reihenfolge (par.11) ───────────────────
#[cfg(test)]
mod return_order_random_tests {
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

    /// Gueltigkeitspruefung: nur `[0,1]` geht durch. Alles andere faellt im
    /// Getter auf den Default 0.0 zurueck, mit EINMALIGER Warnung statt Panik
    /// (par.11-Vorgabe, Muster `sanitize_start_slot_random_p`).
    #[test]
    fn return_order_random_p_accepts_only_probabilities() {
        for ok in [0.0, 0.15, 0.5, 1.0] {
            assert_eq!(sanitize_return_order_random_p(ok), Some(ok), "{ok} ist gueltig");
        }
        for bad in [-0.1, 1.000_001, 2.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(sanitize_return_order_random_p(bad), None, "{bad} darf nicht durchgehen");
        }
    }

    /// Default AUS: in der Testumgebung ist `MOSAIC_RETURN_ORDER_RANDOM_P` nie
    /// gesetzt, der Getter muss 0.0 liefern.
    #[test]
    fn return_order_random_p_is_off_by_default() {
        assert_eq!(return_order_random_p(), 0.0, "Default ist AUS (bitidentischer Bestand)");
    }

    /// Die Bitidentitaets-Zusage: bei `p <= 0` und bei weniger als
    /// [`RETURN_ORDER_MIN_REST`] Restplatten wird KEINE Zufallszahl gezogen.
    /// Belegt ueber zwei gleich geseedete Stroeme, von denen nur einer
    /// hineingereicht wird -- derselbe Nachweis wie in
    /// `an_empty_candidate_selection_draws_nothing`.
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
    }

    /// Bei `p = 1` faellt die Muenze immer, und gemischt wird der GANZE Rest --
    /// OHNE den Deckel [`RETURN_ORDER_MAX_PERMUTED`], der nur fuer die
    /// `n!`-AUFZAEHLUNG des Modus 1 gilt (par.11: genau der Fall langer
    /// Ziehserien). Sechs Restplatten: das Ergebnis ist stets eine Permutation
    /// derselben Menge, und ueber die Seeds bewegt sich JEDE Position, auch
    /// die hinter Index 3.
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
    }

    /// Reproduzierbarkeit UND Streuung des Seeds -- die beiden Zusagen, auf
    /// denen die Wahl des abgeleiteten Stroms steht (par.11): derselbe Seed
    /// liefert dieselbe Permutation, verschiedene Partien (`game_seed`) und
    /// verschiedene Halbzuege (`move_number`) liefern verschiedene.
    #[test]
    fn the_same_seed_repeats_and_different_seeds_spread() {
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

    /// Der Traeger-Vertrag: `None` (jeder Aufrufer ausser der Erzeugung),
    /// `p = 0` und eine einzelne Restplatte lassen den Vec UNVERAENDERT und
    /// setzen die Markierung NICHT.
    #[test]
    fn no_carrier_and_p_zero_leave_everything_alone() {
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

    /// Schwelle DREI (par.11b Punkt 1, Nutzer: *"bei 2 macht die reihenfolge
    /// wenig sinn. ab 3 kann ich die reihenfolge beeinflussen"*): bei genau
    /// ZWEI Restplatten passiert auch bei `p = 1` nichts -- ueber viele Seeds,
    /// damit kein Seed das Ergebnis zufaellig trifft. Ab DREI greift sie.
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
    }

    /// Rundenfenster (par.11b): Runde [`crate::state::NUM_ROUNDS`] wird NIE
    /// gestreut -- dort folgt die Endwertung, eine zurueckgelegte Platte kommt
    /// nie wieder an die Reihe. Die Runden 1 bis 4 sind GLEICHBERECHTIGT
    /// (keine Bevorzugung frueher Runden, Nutzer-Entscheid par.11b): bei
    /// `p = 1` faellt die Muenze in jeder von ihnen.
    #[test]
    fn round_five_is_never_shuffled_and_rounds_one_to_four_are_equal() {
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

    /// Der Fruehausstieg der Runde 5 liegt VOR dem RNG-Aufbau
    /// (`apply_return_order_random`), es wird dort also gar kein `StdRng`
    /// gebaut. Geprueft wird, was von aussen sichtbar ist: derselbe Seed und
    /// dieselbe Reihenfolge liefern in Runde 5 den unveraenderten Vec OHNE
    /// Markierung, im Fenster dagegen die gefallene Muenze -- der Unterschied
    /// haengt also am Rundenfenster, nicht am Zufall.
    #[test]
    fn round_five_draws_no_random_number() {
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
}

// ── Erzwungener Startslot (PREREG_start_dome_choice.md par.4) ────────────────
#[cfg(test)]
mod start_slot_tests {
    use super::*;

    /// Frischer Partiezustand mit gefuelltem Kuppel-Display und leerem
    /// 3x3-Raster -- dieselbe Bauform wie die uebrigen Tests der Datei.
    fn fresh_state(seed: u64) -> GameState {
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let mut state = crate::state::setup_new_game(["A".into(), "B".into()], 0, &mut rng);
        state.scoring_tile_ids = ids;
        state
    }

    #[test]
    fn parse_start_slot_maps_index_to_row_and_column() {
        assert_eq!(parse_start_slot("0"), Some((0, 0)));
        assert_eq!(parse_start_slot("4"), Some((1, 1)));
        assert_eq!(parse_start_slot("8"), Some((2, 2)));
        assert_eq!(parse_start_slot(" 5 "), Some((1, 2)));
    }

    #[test]
    fn parse_start_slot_rejects_out_of_range_and_garbage() {
        for raw in ["9", "-1", "", "   ", "abc", "1.5", "07x"] {
            assert_eq!(parse_start_slot(raw), None, "{raw:?} darf kein Slot sein");
        }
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

    /// Ohne Knopf bleibt die Wahl die Bestandswahl: `None` ist derselbe
    /// Durchlauf wie vor dem Umbau (bestes Kandidatentupel, Gleichstand an den
    /// zuerst geprueften Kandidaten).
    #[test]
    fn without_the_knob_the_choice_is_the_legacy_choice() {
        for seed in [1u64, 7, 42, 2026] {
            let state = fresh_state(seed);
            for pi in 0..2 {
                let mut best: Option<(f64, usize, usize, usize, u32)> = None;
                for k in start_placement_kandidaten(&state, pi) {
                    if best.map_or(true, |(b, ..)| k.0 > b) {
                        best = Some(k);
                    }
                }
                let legacy = best.map(|(_, t, r, c, rot)| (t, r, c, rot));
                assert_eq!(choose_start_placement_with_slot(&state, pi, None), legacy);
                // Und der Bestand ist unter den neun erzwungenen Waehlen
                // enthalten -- der Knopf schraenkt ein, er erfindet nichts.
                let (_, lr, lc, _) = legacy.expect("Bestandswahl existiert");
                assert_eq!(
                    choose_start_placement_with_slot(&state, pi, Some((lr, lc))),
                    legacy,
                    "der erzwungene Bestands-Slot muss dieselbe Platzierung liefern"
                );
            }
        }
    }

    /// Der erzwungene Slot darf die BEWERTUNG nicht aendern: die gewaehlte
    /// Platzierung ist die bestbewertete unter den Kandidaten dieses Slots,
    /// und ihr Wert liegt nie ueber dem der freien Wahl.
    #[test]
    fn a_forced_slot_keeps_the_hand_rule_scoring() {
        let state = fresh_state(99);
        let pi = 0usize;
        let candidates = start_placement_kandidaten(&state, pi);
        let free_best = candidates.iter().fold(f64::NEG_INFINITY, |m, k| m.max(k.0));
        for idx in 0..9usize {
            let forced = (idx / 3, idx % 3);
            let (tile_id, r, c, rot) =
                choose_start_placement_with_slot(&state, pi, Some(forced)).expect("Kandidaten da");
            let in_slot: Vec<_> = candidates.iter().filter(|k| (k.2, k.3) == forced).collect();
            let best_value = in_slot.iter().fold(f64::NEG_INFINITY, |m, k| m.max(k.0));
            let chosen = in_slot
                .iter()
                .find(|k| (k.1, k.2, k.3, k.4) == (tile_id, r, c, rot))
                .expect("gewaehlte Platzierung muss ein Kandidat dieses Slots sein");
            assert_eq!(chosen.0, best_value, "Slot {idx}: nicht der beste Kandidat des Slots");
            assert!(best_value <= free_best, "Slot {idx}: Einschraenkung darf nicht besser werden");
        }
    }

    /// Ist der erzwungene Slot besetzt, faellt die Wahl auf den Bestand
    /// zurueck statt die Partie mit `None` abzubrechen.
    #[test]
    fn an_occupied_forced_slot_falls_back_to_the_legacy_choice() {
        let mut state = fresh_state(5);
        let pi = 0usize;
        // Slot (0,0) belegen -- irgendeine Platte aus dem Display. Die Engine
        // laesst den Nicht-Startspieler zuerst legen (game.rs:587), deshalb
        // hier zuvor dessen Aussteh-Flag raeumen.
        state.players[1 - pi].start_tile_pending = false;
        let (tile_id, _r, _c, rot) =
            choose_start_placement_with_slot(&state, pi, Some((0, 0))).expect("Kandidat da");
        crate::game::apply_start_placement(&mut state, pi, tile_id, 0, 0, rot)
            .expect("Startsetzung muss legal sein");
        assert!(!state.players[pi].dome_grid.empty_slots().contains(&(0, 0)));
        assert_eq!(
            choose_start_placement_with_slot(&state, pi, Some((0, 0))),
            choose_start_placement_with_slot(&state, pi, None),
            "besetzter Slot -> Bestandswahl"
        );
    }

    // ── Streuung der Startslots (PREREG_start_dome_choice.md par.9b) ─────────

    /// Die Grenzen des Knopfs: nur `[0,1]` ist gueltig, alles andere faellt
    /// auf den Default zurueck (Warnung im Getter).
    #[test]
    fn start_slot_random_p_accepts_only_probabilities() {
        for ok in [0.0, 0.15, 0.5, 1.0] {
            assert_eq!(sanitize_start_slot_random_p(ok), Some(ok), "{ok} ist gueltig");
        }
        for bad in [-0.1, 1.000_001, f64::NAN, f64::INFINITY] {
            assert_eq!(sanitize_start_slot_random_p(bad), None, "{bad} darf nicht durchgehen");
        }
    }

    /// Default-AUS: ungesetzt ist der Knopf `0.0`.
    #[test]
    fn start_slot_random_p_is_off_by_default() {
        assert_eq!(
            start_slot_random_p(),
            0.0,
            "MOSAIC_START_SLOT_RANDOM_P muss ungesetzt 0.0 (= AUS) sein"
        );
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
    }

    /// Eine Teilmenge freier Slots wird auch nur aus dieser Teilmenge
    /// gezogen -- die Streuung erfindet keinen belegten Slot.
    #[test]
    fn the_draw_stays_inside_the_given_free_slots() {
        let empties = [(0usize, 1usize), (2, 2)];
        let mut rng = StdRng::seed_from_u64(7);
        for _ in 0..200 {
            if let Some(slot) = sample_random_start_slot(0.5, &empties, &mut rng) {
                assert!(empties.contains(&slot), "{slot:?} liegt ausserhalb der freien Slots");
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

    /// Knopf 0 = KEINE Aenderung am Aufrufpfad: `StartSearchParams::for_net`
    /// liefert `None`, egal ob ein Netz da ist. Damit steht strukturell fest,
    /// dass bei Default-Knopfstellung KEIN Suchaufruf entstehen KANN -- die
    /// Bedingung steht nur an dieser einen Stelle (siehe Doku der Funktion).
    #[test]
    fn start_by_search_off_yields_no_search_params() {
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

    // ── Streuung von Platte und Rotation (par.9a Punkt 1) ────────────────────

    /// Spielerwahl exakt wie in `start_placement_step`: der Nicht-Startspieler
    /// legt zuerst (die Engine erzwingt das).
    fn pending_player(state: &GameState) -> usize {
        let first = state.current_player;
        let non_starter = 1 - first;
        if state.players[non_starter].start_tile_pending { non_starter } else { first }
    }

    /// Der Knopf nimmt nur `0` und `1`; alles andere ist ungueltig (Warnung im
    /// Env-Leser, Bestand bleibt).
    #[test]
    fn parse_start_tile_random_accepts_only_zero_and_one() {
        assert_eq!(parse_start_tile_random("0"), Some(false));
        assert_eq!(parse_start_tile_random("1"), Some(true));
        assert_eq!(parse_start_tile_random(" 1 "), Some(true));
        for raw in ["", "   ", "2", "-1", "ja", "0.0", "true"] {
            assert_eq!(parse_start_tile_random(raw), None, "{raw:?} darf nicht durchgehen");
        }
    }

    /// Default-AUS: ungesetzt ist der Knopf fuer BEIDE Spieler aus, und ein
    /// Spielerindex ausserhalb 0..1 schaltet ihn ebenfalls nicht ein.
    #[test]
    fn start_tile_random_is_off_by_default() {
        assert!(!random_start_tile_enabled(0), "MOSAIC_START_TILE_RANDOM_P0 muss ungesetzt AUS sein");
        assert!(!random_start_tile_enabled(1), "MOSAIC_START_TILE_RANDOM_P1 muss ungesetzt AUS sein");
        assert!(!random_start_tile_enabled(2), "es gibt nur zwei Spieler");
    }

    /// Die Bitidentitaets-Bedingung, strukturell geprueft: bei ungesetztem
    /// Knopf liefert der RNG-Pfad dieselbe Setzung wie der Bestand UND nimmt
    /// keinen Zug aus dem gereichten Strom.
    #[test]
    fn unset_knob_keeps_the_legacy_choice_and_draws_nothing() {
        for seed in [3u64, 11, 29] {
            let state = fresh_state(seed);
            let pi = pending_player(&state);
            let legacy = choose_start_placement(&state, pi).expect("Bestandswahl");
            let mut touched = StdRng::seed_from_u64(4711);
            let mut untouched = StdRng::seed_from_u64(4711);
            assert_eq!(
                choose_start_placement_rng(&state, pi, Some(&mut touched)),
                Some(legacy),
                "ungesetzter Knopf muss die Bestandswahl liefern (Seed {seed})"
            );
            for i in 0..16 {
                assert_eq!(
                    touched.random::<u64>(),
                    untouched.random::<u64>(),
                    "Zufallsstrom bei ungesetztem Knopf verschoben (Seed {seed}, Zug {i})"
                );
            }
        }
    }

    /// Gesetzter Knopf (hier ueber den reinen Kern gefahren, ohne
    /// `std::env::set_var`): die Ziehung bleibt IM SLOT und liefert immer
    /// einen echten Kandidaten -- nie eine erfundene Platte oder Rotation.
    #[test]
    fn a_random_start_tile_stays_inside_the_given_slot() {
        let state = fresh_state(31);
        let pi = pending_player(&state);
        let candidates = start_placement_kandidaten(&state, pi);
        assert!(!candidates.is_empty(), "Testvoraussetzung: Kandidaten vorhanden");
        let slot = (0usize, 0usize);
        let mut rng = StdRng::seed_from_u64(2026);
        for _ in 0..200 {
            let (tid, r, c, rot) = sample_random_start_tile(&candidates, slot, &mut rng)
                .expect("im freien Slot (0,0) gibt es Kandidaten");
            assert_eq!((r, c), slot, "die Ziehung hat den Slot verlassen");
            assert!(
                candidates.iter().any(|k| (k.1, k.2, k.3, k.4) == (tid, r, c, rot)),
                "({tid},{r},{c},{rot}) ist kein Kandidat"
            );
        }
    }

    /// Nicht entartet: ueber viele Ziehungen kommt JEDER Kandidat des Slots
    /// vor (bis zu 3 Platten x 4 Rotationen), grob gleich haeufig. Ohne diesen
    /// Test koennte eine Ziehung, die immer denselben Kandidaten liefert, still
    /// als "Zufallsarm" durchgehen -- und die Sonde maesse den Bestand unter
    /// falschem Etikett.
    #[test]
    fn the_random_start_tile_covers_every_candidate_of_the_slot() {
        let state = fresh_state(31);
        let pi = pending_player(&state);
        let candidates = start_placement_kandidaten(&state, pi);
        let slot = (0usize, 0usize);
        let im_slot: Vec<(usize, usize, usize, u32)> = candidates
            .iter()
            .filter(|k| (k.2, k.3) == slot)
            .map(|k| (k.1, k.2, k.3, k.4))
            .collect();
        assert!(im_slot.len() > 1, "Testvoraussetzung: mehr als ein Kandidat im Slot");
        let mut counts: std::collections::HashMap<(usize, usize, usize, u32), u32> =
            std::collections::HashMap::new();
        let mut rng = StdRng::seed_from_u64(5);
        let n = 200 * im_slot.len() as u32;
        for _ in 0..n {
            let pick = sample_random_start_tile(&candidates, slot, &mut rng).expect("Kandidat da");
            *counts.entry(pick).or_insert(0) += 1;
        }
        assert_eq!(
            counts.len(),
            im_slot.len(),
            "nicht jeder Kandidat des Slots wurde gezogen -- die Ziehung ist entartet"
        );
        // Grobe Schranke um die Erwartung 200 je Kandidat: der Test belegt die
        // Gleichverteilung, er schaetzt sie nicht.
        for (k, &c) in &counts {
            assert!((120..280).contains(&c), "{k:?} kam {c} von {n} Mal -- nicht gleichverteilt");
        }
    }

    /// Kein Kandidat im Slot (belegtes Raster oder leere Menge) -> `None` und
    /// KEIN rng-Griff; die Aufrufer fallen dann auf die Bestandswahl zurueck.
    #[test]
    fn an_empty_candidate_selection_draws_nothing() {
        let state = fresh_state(31);
        let pi = pending_player(&state);
        let candidates = start_placement_kandidaten(&state, pi);
        let mut touched = StdRng::seed_from_u64(77);
        let mut untouched = StdRng::seed_from_u64(77);
        assert_eq!(sample_random_start_tile(&[], (0, 0), &mut touched), None);
        // (9,9) ist kein Slot des 3x3-Rasters -- die Auswahl bleibt leer.
        assert_eq!(sample_random_start_tile(&candidates, (9, 9), &mut touched), None);
        for i in 0..8 {
            assert_eq!(
                touched.random::<u64>(),
                untouched.random::<u64>(),
                "leere Auswahl darf keinen Zufall ziehen (Zug {i})"
            );
        }
    }
}

/// Tests zu den Self-Play-Fixes aus der Code-Review-Nachpruefung 2026-09-26
/// (`evaluations/review/code_review_2026-09-26_verification.md` #13, #14, #16).
/// Alle netzfrei: die Knoepfe selbst sind OnceLock-gecacht und darum in einem
/// Testprozess nicht umschaltbar; geprueft werden die Bausteine, die der Knopf
/// zuschaltet, und dass ohne Knopf nichts gezogen bzw. geschrieben wird.
#[cfg(test)]
mod review_2026_09_26_tests {
    use super::*;
    use crate::state::{setup_new_game, KnownPoolBlock};
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    /// Frischer Drafting-Zustand ohne ausstehende Startkuppel (Muster
    /// `mcts.rs::tests::drafting_state`).
    fn drafting_state(seed: u64) -> GameState {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut s = setup_new_game(["P0".into(), "P1".into()], 0, &mut rng);
        for p in s.players.iter_mut() {
            p.start_tile_pending = false;
        }
        s
    }

    // ── #13 ─────────────────────────────────────────────────────────────────

    /// Der Label-Distinguisher kollidiert mit keinem anderen Strom im Baum.
    #[test]
    fn label_seed_distinguisher_is_unique() {
        let others: [(&str, u64); 11] = [
            ("RETURN_ORDER_SEED_DISTINGUISHER", RETURN_ORDER_SEED_DISTINGUISHER),
            ("RETURN_ORDER_NODE_SEED_DISTINGUISHER", RETURN_ORDER_NODE_SEED_DISTINGUISHER),
            ("DEVIATE_SEED_DISTINGUISHER", DEVIATE_SEED_DISTINGUISHER),
            ("EXCURSION_SEED_DISTINGUISHER", EXCURSION_SEED_DISTINGUISHER),
            ("asym_preference_side", 0xA5A5_A5A5_A5A5_A5A5),
            ("MOON_ORDER_SEARCH_SEED_DISTINGUISHER", crate::net_mcts::MOON_ORDER_SEARCH_SEED_DISTINGUISHER),
            (
                "ROUND_TRANSITION_LEAF_SEED_DISTINGUISHER",
                crate::round_transition::ROUND_TRANSITION_LEAF_SEED_DISTINGUISHER,
            ),
            ("TIE_MIRROR_SEED_DISTINGUISHER", crate::tie_mirror::TIE_MIRROR_SEED_DISTINGUISHER),
            ("round_transition 0x5EED", 0x5EED),
            ("round_transition 0xBEEF", 0xBEEF),
            ("py.rs debug", 0xDEB0_6DEB_06DE_B06D),
        ];
        for (name, v) in others {
            assert_ne!(LABEL_SEED_DISTINGUISHER, v, "Label-Distinguisher kollidiert mit {name}");
        }
    }

    /// Ohne Split wird nichts abgeleitet; mit Split sind die Stroeme je Runde
    /// und je Label-Art verschieden und reproduzierbar.
    #[test]
    fn label_streams_are_separate_and_reproducible() {
        assert!(split_label_rng(false, 7, 1, LABEL_STREAM_RTV).is_none());
        let first = |round: u32, stream: u64| -> u64 {
            split_label_rng(true, 7, round, stream).expect("Split an").random::<u64>()
        };
        assert_eq!(first(1, LABEL_STREAM_RTV), first(1, LABEL_STREAM_RTV));
        assert_ne!(first(1, LABEL_STREAM_RTV), first(1, LABEL_STREAM_BOOTSTRAP));
        assert_ne!(first(1, LABEL_STREAM_BOOTSTRAP), first(2, LABEL_STREAM_RTV));
        assert_ne!(first(1, LABEL_STREAM_RTV), first(2, LABEL_STREAM_RTV));
        // Der Label-Strom ist nicht der Partie-Strom desselben Seeds.
        assert_ne!(first(1, LABEL_STREAM_RTV), StdRng::seed_from_u64(7).random::<u64>());
    }

    /// Bewerter, der je Aufruf eine Zufallszahl zieht -- steht fuer das
    /// Netz-Blatt, dessen Rollouts ebenfalls ziehen.
    fn consuming_evaluator(_s: &GameState, r: &mut StdRng) -> [f64; 2] {
        let _ = r.random::<u64>();
        [0.5, 0.5]
    }

    /// DER #13-Test: zwei Deadlines (sofort abgelaufen / eine Stunde), sonst
    /// dieselbe Partie. MIT Split zieht das Label-Sampling aus seinem eigenen
    /// Strom, und die naechste Ziehung des Partie-RNG (= der Refill der
    /// naechsten Runde) ist in beiden Faellen dieselbe. Gegenprobe OHNE Split
    /// (Bestand): dieselbe Ziehung haengt an der Deadline -- genau der Defekt.
    #[test]
    fn label_split_makes_game_rng_independent_of_label_deadline() {
        use std::time::{Duration, Instant};
        let leaf = crate::round_transition::drive_to_first_round_end(51);
        let pre = crate::round_transition::resolve_to_pre_chance(&leaf).expect("aufloesbar");
        let game_seed = 4242u64;
        let expired = Instant::now;
        let generous = || Instant::now() + Duration::from_secs(3600);

        let next_game_draw_with_split = |deadline: Instant| -> u64 {
            let mut game_rng = StdRng::seed_from_u64(game_seed);
            let _ = game_rng.random::<u64>(); // Vorlauf der Partie
            let mut label_stream =
                split_label_rng(true, game_seed, 1, LABEL_STREAM_BOOTSTRAP).expect("Split an");
            let _ = crate::round_transition::sample_round_transition_value(
                &pre, 8, consuming_evaluator, &mut label_stream, deadline,
            );
            game_rng.random::<u64>()
        };
        assert_eq!(
            next_game_draw_with_split(expired()),
            next_game_draw_with_split(generous()),
            "mit Split darf die Label-Deadline den Partie-RNG nicht verschieben"
        );

        let next_game_draw_legacy = |deadline: Instant| -> u64 {
            let mut game_rng = StdRng::seed_from_u64(game_seed);
            let _ = game_rng.random::<u64>();
            let _ = crate::round_transition::sample_round_transition_value(
                &pre, 8, consuming_evaluator, &mut game_rng, deadline,
            );
            game_rng.random::<u64>()
        };
        assert_ne!(
            next_game_draw_legacy(expired()),
            next_game_draw_legacy(generous()),
            "Gegenprobe: im Bestand verschiebt die Deadline den Partie-RNG (sonst prueft der Test nichts)"
        );
    }

    // ── #14 ─────────────────────────────────────────────────────────────────

    fn color_multiset(tiles: &[crate::tile::TileColor]) -> Vec<&'static str> {
        let mut v: Vec<&'static str> = tiles.iter().map(|t| t.value()).collect();
        v.sort_unstable();
        v
    }

    fn hidden_chip_ids(s: &GameState) -> Vec<usize> {
        let mut ids: Vec<usize> = s.bonus_chip_pool.iter().map(|c| c.chip_id).collect();
        for f in &s.factories {
            if !f.bonus_chip_revealed {
                if let Some(c) = &f.bonus_chip {
                    ids.push(c.chip_id);
                }
            }
        }
        ids.sort_unstable();
        ids
    }

    /// DER #14-Test: die Neumischung am Abzweig aendert die Beutelreihenfolge,
    /// laesst aber alles Oeffentliche und jeden Rueckgabeblock stehen.
    #[test]
    fn excursion_reshuffle_keeps_public_and_own_knowledge() {
        let mut s = drafting_state(2026);
        // Zwei bekannte Rueckgabebloecke am unteren Stapelende (einer je Spieler).
        assert!(s.dome_tile_pool.len() >= 8, "Stapel zu klein fuer den Test: {}", s.dome_tile_pool.len());
        s.dome_pool_known_blocks =
            vec![KnownPoolBlock { len: 3, returner: 0 }, KnownPoolBlock { len: 2, returner: 1 }];
        // Einen Fabrik-Chip aufdecken (oeffentlich), der Rest bleibt verdeckt.
        let revealed_idx = s.factories.iter().position(|f| f.bonus_chip.is_some()).expect("Fabrik mit Chip");
        s.factories[revealed_idx].bonus_chip_revealed = true;

        let before = s.clone();
        let mut after = s.clone();
        let mut ex_rng = StdRng::seed_from_u64(99);
        reshuffle_hidden_world_for_excursion(&mut after, &mut ex_rng);

        // Beutel: andere Reihenfolge, gleiche Multimenge.
        assert_ne!(after.bag.tiles, before.bag.tiles, "Beutelreihenfolge wurde nicht neu gemischt");
        assert_eq!(color_multiset(&after.bag.tiles), color_multiset(&before.bag.tiles));

        // Kuppelstapel: bekannte Bloecke woertlich, Praefix als Menge, Typ oben.
        let prefix = before.dome_pool_unknown_prefix_len();
        let ids = |p: &[crate::dome::DomeTile]| p.iter().map(|t| t.tile_id).collect::<Vec<_>>();
        assert_eq!(after.dome_tile_pool.len(), before.dome_tile_pool.len());
        assert_eq!(
            ids(&after.dome_tile_pool[prefix..]),
            ids(&before.dome_tile_pool[prefix..]),
            "eigene/fremde Rueckgabebloecke muessen samt Reihenfolge stehen bleiben"
        );
        let mut pre_a = ids(&after.dome_tile_pool[..prefix]);
        let mut pre_b = ids(&before.dome_tile_pool[..prefix]);
        pre_a.sort_unstable();
        pre_b.sort_unstable();
        assert_eq!(pre_a, pre_b);
        assert_eq!(
            after.dome_tile_pool.first().map(|t| t.is_special_type()),
            before.dome_tile_pool.first().map(|t| t.is_special_type()),
            "Typ der obersten Platte ist oeffentlich (P.10)"
        );
        assert_eq!(after.dome_pool_known_blocks, before.dome_pool_known_blocks);

        // Chips: aufgedeckter bleibt, verdeckte als Menge, Plaetze gleich.
        assert_eq!(after.factories[revealed_idx].bonus_chip, before.factories[revealed_idx].bonus_chip);
        assert_eq!(after.bonus_chip_pool.len(), before.bonus_chip_pool.len());
        assert_eq!(hidden_chip_ids(&after), hidden_chip_ids(&before));
        for (fa, fb) in after.factories.iter().zip(before.factories.iter()) {
            assert_eq!(fa.bonus_chip.is_some(), fb.bonus_chip.is_some());
            assert_eq!(fa.bonus_chip_revealed, fb.bonus_chip_revealed);
            // Fabrik-Steine und -Mondstapel unveraendert.
            assert_eq!(fa.sun_tiles, fb.sun_tiles);
            assert_eq!(fa.moon_stacks, fb.moon_stacks);
        }

        // Oeffentliche Sicht (Zaehler, Maske, Auslage, grosse Fabrik, Bretter).
        let ja = state_to_json(&after, true);
        let jb = state_to_json(&before, true);
        for key in [
            "bag_colors", "tower_colors", "dome_pool_mask", "dome_stack_top_type", "dome_display",
            "large_factory", "players", "round", "current_player",
        ] {
            assert_eq!(ja.get(key), jb.get(key), "oeffentliches Feld {key} hat sich veraendert");
        }
    }

    /// Reproduzierbar je Ausflug-Seed: gleicher RNG-Seed, gleiche Welt.
    #[test]
    fn excursion_reshuffle_is_deterministic_per_seed() {
        let s = drafting_state(7);
        let run = |seed: u64| {
            let mut st = s.clone();
            reshuffle_hidden_world_for_excursion(&mut st, &mut StdRng::seed_from_u64(seed));
            (
                st.bag.tiles.clone(),
                st.dome_tile_pool.iter().map(|t| t.tile_id).collect::<Vec<_>>(),
                hidden_chip_ids(&st),
            )
        };
        assert_eq!(run(5), run(5));
    }

    // ── #16 ─────────────────────────────────────────────────────────────────

    /// Das Record-Feld existiert NUR beim Rueckfall.
    #[test]
    fn fallback_field_only_when_fired() {
        assert_eq!(fallback_random_action_field(false), None);
        assert_eq!(fallback_random_action_field(true), Some(json!(true)));
        assert!(!DraftingDecision::plain(Action::Pass).fallback_random_action);
    }

    /// Heuristik-Self-Play: Rueckfall (Suche liefert keine Statistik, hier
    /// erzwungen ueber einen Zustand ausserhalb der Drafting-Phase, in dem
    /// `mcts::build_tree` `None` gibt) setzt Flagge UND policy_target_valid=false;
    /// eine normale Suche setzt keins von beiden.
    #[test]
    fn heuristic_decision_flags_only_the_fallback() {
        let agent = HeuristicSelfPlayAgent {
            base_sims: 8,
            c: SELF_PLAY_C,
            variant: crate::mcts::HeuristicVariant::Hv1,
        };

        let leaf = crate::round_transition::drive_to_first_round_end(51);
        assert_ne!(leaf.phase, Phase::Drafting, "Rueckfall-Zustand muss ausserhalb des Drafting liegen");
        let two = vec![Action::Pass, Action::DrawStackPeek];
        let mut rng = StdRng::seed_from_u64(3);
        let (_a, policy, fired) =
            drafting_policy(&leaf, &two, 8, SELF_PLAY_C, 0.5, &mut rng, crate::mcts::HeuristicVariant::Hv1);
        assert!(fired, "leere Suchstatistik muss als Rueckfall gemeldet werden");
        assert_eq!(policy.len(), 1);
        let d = agent.decide(&leaf, &two, &mut StdRng::seed_from_u64(4), 1);
        assert!(d.fallback_random_action);
        assert_eq!(d.policy_target_valid, Some(false));

        let s = drafting_state(11);
        let actions = drafting_actions(&s);
        assert!(actions.len() > 1, "Drafting-Zustand mit echter Wahl erwartet");
        let d = agent.decide(&s, &actions, &mut StdRng::seed_from_u64(4), 1);
        assert!(!d.fallback_random_action, "normale Suche darf die Flagge nicht setzen");
        assert_eq!(d.policy_target_valid, None, "ohne Rueckfall bleibt das Feld weg (Bestand)");
    }

    /// Ganze Heuristik-Partie ohne Rueckfall: kein Record traegt das Feld
    /// (Default-Records byte-identisch zum Bestand).
    #[test]
    fn default_records_carry_no_fallback_field() {
        let mut rng = StdRng::seed_from_u64(123);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let recs = play_one_game(
            8, SELF_PLAY_C, ids, ["P0".into(), "P1".into()], 0, "fallback_g1",
            &mut rng, None, false, None, crate::mcts::HeuristicVariant::Hv1, 123,
        );
        assert!(!recs.is_empty());
        assert!(
            recs.iter().all(|r| r.get("fallback_random_action").is_none()),
            "ohne Rueckfall darf kein Record das Feld tragen"
        );
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Klasse W: Wuerfel und erzwungener Plattenzug (PREREG_asymmetric_selfplay.md
// par.2/par.3a, Bauplan 4.2-4.7, Tests 8.1 Nr. 6-9, 12-17, 19)
// ═══════════════════════════════════════════════════════════════════════════
#[cfg(test)]
mod dome_dice_tests {
    use super::*;
    use crate::state::dome_pool_knowledge_is_consistent;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn champion_net() -> Net {
        let path = crate::net::test_champion_model_path();
        Net::load_auto(path.to_str().unwrap())
            .unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e}) -- nie leer gruen (Nutzer-Regel)"))
    }

    fn dice_cfg(net: &Net, side: usize) -> DomeDiceConfig<'_> {
        DomeDiceConfig {
            side,
            net,
            place_sims: 16,
            return_sims: 8,
            c_puct: crate::net_mcts::DEFAULT_C_PUCT,
            search_config: SearchConfig::from_env(),
        }
    }

    /// Runde 1 nach beiden Startsetzungen (Startspieler 0 am Zug, Stapel 13).
    fn round_one_game(seed: u64, extended_nodes: bool) -> Game {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = Game::start(
            ["W".into(), "G".into()],
            0,
            sample_valid_scoring_ids(3, &mut rng),
            &mut rng,
        );
        for pi in [1, 0] {
            let (t, r, c, rot) = choose_start_placement(&game.state, pi).unwrap();
            apply_start_placement(&mut game.state, pi, t, r, c, rot).unwrap();
        }
        game.state.extended_action_nodes = [extended_nodes, extended_nodes];
        game
    }

    /// Wuerfelwurf genau so, wie `apply_forced_dome_move` ihn macht.
    fn roll_for(state: &GameState, game_seed: u64, forced_index: u64) -> Option<DiceRoll> {
        let mut rng = StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(
            game_seed ^ DOME_DICE_SEED_DISTINGUISHER,
            forced_index,
        ));
        roll_dome_dice(state, state.extended_action_nodes[state.current_player], return_order_random_p(), None, &mut rng)
    }

    /// Erster Partie-Seed, dessen Wurf `pred` erfuellt (der Wuerfel ist eine
    /// reine Funktion -- so laesst sich ein bestimmter Wurf erzwingen).
    fn seed_where(state: &GameState, forced_index: u64, pred: impl Fn(&DiceRoll) -> bool) -> u64 {
        (0u64..100_000)
            .find(|&s| roll_for(state, s, forced_index).is_some_and(|r| pred(&r)))
            .expect("Wurf in 100.000 Seeds nicht gefunden")
    }

    #[test]
    fn dome_dice_knob_parsers() {
        assert_eq!(parse_dome_dice_flag("1"), Some(true));
        assert_eq!(parse_dome_dice_flag(" 0 "), Some(false));
        assert_eq!(parse_dome_dice_flag(""), Some(false));
        assert_eq!(parse_dome_dice_flag("2"), None);
        assert_eq!(parse_dome_dice_flag("true"), None);
        assert_eq!(parse_dome_dice_sims("600"), Some(600));
        assert_eq!(parse_dome_dice_sims("0"), None);
        assert_eq!(parse_dome_dice_sims("-5"), None);
        assert_eq!(parse_dome_dice_sims("x"), None);
        // par.5d: ganze Zahl 1..4.
        assert_eq!(parse_dome_dice_last_round("1"), Some(1));
        assert_eq!(parse_dome_dice_last_round(" 2 "), Some(2));
        assert_eq!(parse_dome_dice_last_round("4"), Some(4));
        assert_eq!(DOME_DICE_LAST_ROUND_DEFAULT, 4);
        for bad in ["0", "5", "-1", "1.5", "", "x"] {
            assert_eq!(parse_dome_dice_last_round(bad), None, "{bad:?}");
        }
    }

    /// par.5d: die EINE Rundengrenze. `None` und `Some(4)` decken die
    /// Plattenrunden 1..4 ab (Bestand); `dome_dice_open_state` verlangt
    /// zusaetzlich Runde >= 1 und < 5.
    #[test]
    fn dice_phase_round_rule() {
        for r in 0..=5u32 {
            assert_eq!(in_dome_dice_phase(r, None), r <= 4);
            assert_eq!(in_dome_dice_phase(r, Some(4)), r <= 4);
            assert_eq!(in_dome_dice_phase(r, Some(1)), r <= 1);
            assert_eq!(in_dome_dice_phase(r, Some(2)), r <= 2);
        }
        let st = round_one_game(9, true).state;
        let mut r2 = st.clone();
        r2.round_number = 2;
        for (s, last, want) in
            [(&st, Some(1), true), (&r2, Some(1), false), (&r2, Some(2), true), (&r2, None, true), (&r2, Some(4), true)]
        {
            assert_eq!(dome_dice_open_state(s, last), want, "Runde {} Grenze {last:?}", s.round_number);
        }
        let w = st.current_player;
        let slot = drafting_actions(&r2).into_iter().find(|a| matches!(a, Action::ChooseDomeSlot(_))).unwrap();
        assert!(!dome_dice_triggers(&r2, w, w, &slot, Some(1)), "nach der Wuerfelphase kein Ausloeser");
        assert!(dome_dice_triggers(&r2, w, w, &slot, Some(2)));
    }

    /// Test 6 (par.5b): Quelle gleichverteilt ueber die belegten Auslageplaetze
    /// und die oberste Stapelplatte; ein leerer Auslageplatz faellt weg.
    #[test]
    fn dice_source_is_uniform_over_display_slots_and_stack_top() {
        let base = round_one_game(3, true);
        for display_n in [3usize, 2, 1] {
            let mut st = base.state.clone();
            st.dome_display.truncate(display_n);
            assert!(!st.dome_tile_pool.is_empty());
            let mut by_tile: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
            let mut stack = 0usize;
            let n = 8000u64;
            for s in 0..n {
                match roll_for(&st, s, 0).unwrap().source {
                    DiceRollSource::Display { tile_id } => *by_tile.entry(tile_id).or_default() += 1,
                    DiceRollSource::Stack { depth, depth_max } => {
                        assert_eq!((depth, depth_max), (1, 1), "Stapel heisst oberste Platte");
                        stack += 1;
                    }
                }
            }
            assert_eq!(by_tile.len(), display_n);
            let e = n as f64 / (display_n + 1) as f64;
            for k in by_tile.values().copied().chain([stack]) {
                assert!((0.9..1.1).contains(&(k as f64 / e)), "Auslage {display_n}: {k} gegen {e:.0}");
            }
        }
    }

    /// Test 7 (E6/E7/E8): Rueckfaelle der Quelle.
    #[test]
    fn dice_source_falls_back_when_display_or_stack_empty() {
        let base = round_one_game(4, true);
        let mut no_display = base.state.clone();
        no_display.dome_display.clear();
        let mut no_stack = base.state.clone();
        no_stack.dome_tile_pool.clear();
        no_stack.dome_pool_known_blocks.clear();
        for s in 0u64..200 {
            assert!(matches!(roll_for(&no_display, s, 0).unwrap().source, DiceRollSource::Stack { .. }));
            assert!(matches!(roll_for(&no_stack, s, 0).unwrap().source, DiceRollSource::Display { .. }));
        }
    }

    #[test]
    fn dice_source_none_when_both_empty() {
        let mut st = round_one_game(5, true).state;
        st.dome_display.clear();
        st.dome_tile_pool.clear();
        st.dome_pool_known_blocks.clear();
        assert!(roll_for(&st, 1, 0).is_none());
    }

    /// Test 12 (E11): Runde 4 mit einer Platte im Stapel und leerer Auslage.
    #[test]
    fn round_four_single_stack_plate() {
        let mut st = round_one_game(6, true).state;
        st.round_number = 4;
        st.dome_tile_pool.truncate(1);
        st.dome_pool_known_blocks.clear();
        st.dome_display.clear();
        for s in 0u64..100 {
            let r = roll_for(&st, s, 0).unwrap();
            assert_eq!(r.source, DiceRollSource::Stack { depth: 1, depth_max: 1 });
            assert!(r.return_first.is_none() && r.return_order.is_none(), "kein Rest, keine Rueckgabe");
        }
    }

    /// Test 8 (par.5b): Stapelquelle = oberste Platte. R1, Stand 5 -> 4 (eine
    /// Ziehung, 1 Punkt), Stapel 13 -> 12, keine Rueckgabe, die gelegte Platte
    /// ist die vormals oberste; Platzwahl-Record mit dem Zustand VOR der
    /// Platzwahl (eine Platte gezogen).
    #[test]
    fn dice_stack_draw_takes_the_top_plate_for_one_point() {
        let net = champion_net();
        let mut game = round_one_game(7, crate::net_mcts::net_supports_extended_action_nodes(&net));
        let w = game.state.current_player;
        assert_eq!(game.state.dome_tile_pool.len(), 13);
        assert_eq!(game.state.players[w].score, 5, "Startstand 5 (board.rs)");
        let top_id = game.state.dome_tile_pool[0].tile_id;
        let seed = seed_where(&game.state, 0, |r| matches!(r.source, DiceRollSource::Stack { .. }));
        let cfg = dice_cfg(&net, w);
        let out = apply_forced_dome_move(&mut game, &cfg, seed, 0, 1).expect("erzwungener Zug");
        assert_eq!((out.from_stack, out.depth, out.depth_max), (true, 1, 1));
        let rec = out.place_record.as_ref().expect("Platzwahl-Record");
        assert_eq!(rec["state"]["pending_stack_draw"].as_array().map(|a| a.len()), Some(1));
        assert_eq!(rec["dice_place_ids"].as_array().unwrap().len(), out.slots);
        assert_eq!(out.from_prefix + out.from_own_block + out.from_foreign_block, 1);
        assert_eq!(out.paid, 1);
        assert_eq!(game.state.players[w].score, 4);
        assert_eq!(game.state.dome_tile_pool.len(), 12);
        assert!(dome_pool_knowledge_is_consistent(&game.state));
        assert!(game.state.dome_dice_pin.is_none());
        assert!(game.state.pending_stack_draw.is_empty());
        assert_eq!(game.state.current_player, 1 - w, "Zug beendet");
        let placed: Vec<usize> =
            game.state.players[w].dome_grid.dome_slots.iter().flatten().flatten().map(|t| t.tile_id).collect();
        assert!(placed.contains(&top_id), "die oberste Platte liegt");
    }

    /// Test 13 (E12): letzte Platte, ein einziger Platz -> keine Suche.
    #[test]
    fn single_slot_skips_the_search() {
        let net = champion_net();
        let mut game = round_one_game(8, true);
        let w = game.state.current_player;
        let filler = game.state.dome_tile_pool[0].clone();
        let empty = game.state.players[w].dome_grid.empty_slots();
        for &(r, c) in &empty[1..] {
            game.state.players[w].dome_grid.dome_slots[r][c] = Some(filler.clone());
        }
        assert_eq!(game.state.players[w].dome_grid.empty_slots().len(), 1);
        let seed = seed_where(&game.state, 0, |r| matches!(r.source, DiceRollSource::Display { .. }));
        let out = apply_forced_dome_move(&mut game, &dice_cfg(&net, w), seed, 0, 1).unwrap();
        assert_eq!(out.slots, 1, "ein Kandidat: Platz ohne Suche angewandt");
        assert!(out.place_record.is_none(), "par.3c: ohne Wahl kein Platzwahl-Record");
        assert!(game.state.players[w].dome_grid.empty_slots().is_empty());
    }

    /// Test 19 (E18/F1/F7): der Ausloeser liest die TATSAECHLICH gespielte
    /// Aktion -- auch eine, die Weg C eingesetzt hat.
    #[test]
    fn deviation_choosing_plate_triggers_dice() {
        let game = round_one_game(9, true);
        let st = &game.state;
        let w = st.current_player;
        let actions = drafting_actions(st);
        let slot = actions.iter().find(|a| matches!(a, Action::ChooseDomeSlot(_))).unwrap().clone();
        let stone = actions.iter().find(|a| matches!(a, Action::Stone(_))).unwrap().clone();
        assert!(dome_dice_triggers(st, w, w, &slot, None));
        assert!(dome_dice_triggers(st, w, w, &Action::DrawStackPeek, None), "F7: Stapel wie Auslage");
        assert!(!dome_dice_triggers(st, w, w, &stone, None));
        assert!(!dome_dice_triggers(st, 1 - w, w, &slot, None), "nur die Wuerfel-Seite");
        let mut mid = st.clone();
        mid.pending_stack_draw.push(mid.dome_tile_pool[0].clone());
        assert!(!dome_dice_triggers(&mid, w, w, &Action::DrawStackPeek, None), "offener Teilzug loest nicht aus");
        let mut r5 = st.clone();
        r5.round_number = 5;
        assert!(!dome_dice_triggers(&r5, w, w, &slot, None));
    }

    /// Test 16: Seitenwahl 50:50 und die 2x2-Tafel mit dem Startspieler, der
    /// in `run_net_self_play` aus dem Partie-RNG kommt (gleiche Ableitung hier).
    #[test]
    fn dome_dice_side_balance() {
        let n = 10_000u64;
        let mut table = [[0u32; 2]; 2];
        for i in 0..n {
            let game_seed = 12345u64.wrapping_add(i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let mut rng = StdRng::seed_from_u64(game_seed);
            let _ids = sample_valid_scoring_ids(3, &mut rng);
            let first = rng.random_range(0..2usize);
            table[dome_dice_side(game_seed)][first] += 1;
        }
        let side0 = table[0][0] + table[0][1];
        assert!((4800..=5200).contains(&side0), "Seite 0 in {side0} von {n}");
        for row in table {
            for cell in row {
                assert!((2350..=2650).contains(&cell), "2x2-Tafel Seite x Startspieler unbalanciert: {table:?}");
            }
        }
        assert_eq!(dome_dice_side(77), dome_dice_side(77), "reproduzierbar");
    }

    /// Test 15 (Teil 1): alle Distinguisher im Baum sind paarweise verschieden.
    #[test]
    fn dome_dice_distinguishers_are_unique() {
        let all: [(&str, u64); 17] = [
            ("DOME_DICE_SIDE_DISTINGUISHER", DOME_DICE_SIDE_DISTINGUISHER),
            ("OPPONENT_SIDE_DISTINGUISHER", OPPONENT_SIDE_DISTINGUISHER),
            ("DOME_DICE_SEED_DISTINGUISHER", DOME_DICE_SEED_DISTINGUISHER),
            ("DOME_DICE_SEARCH_SEED_DISTINGUISHER", DOME_DICE_SEARCH_SEED_DISTINGUISHER),
            ("AGGR_SIDE_DISTINGUISHER", AGGR_SIDE_DISTINGUISHER),
            ("TIEBREAK_SIDE_DISTINGUISHER", TIEBREAK_SIDE_DISTINGUISHER),
            ("LABEL_SEED_DISTINGUISHER", LABEL_SEED_DISTINGUISHER),
            ("RETURN_ORDER_SEED_DISTINGUISHER", RETURN_ORDER_SEED_DISTINGUISHER),
            ("RETURN_ORDER_NODE_SEED_DISTINGUISHER", RETURN_ORDER_NODE_SEED_DISTINGUISHER),
            ("DEVIATE_SEED_DISTINGUISHER", DEVIATE_SEED_DISTINGUISHER),
            ("EXCURSION_SEED_DISTINGUISHER", EXCURSION_SEED_DISTINGUISHER),
            ("asym_preference_side", 0xA5A5_A5A5_A5A5_A5A5),
            ("MOON_ORDER_SEARCH_SEED_DISTINGUISHER", crate::net_mcts::MOON_ORDER_SEARCH_SEED_DISTINGUISHER),
            ("ROUND_TRANSITION_LEAF_SEED_DISTINGUISHER", crate::round_transition::ROUND_TRANSITION_LEAF_SEED_DISTINGUISHER),
            ("TIE_MIRROR_SEED_DISTINGUISHER", crate::tie_mirror::TIE_MIRROR_SEED_DISTINGUISHER),
            ("round_transition 0x5EED", 0x5EED),
            ("py.rs debug", 0xDEB0_6DEB_06DE_B06D),
        ];
        for i in 0..all.len() {
            for j in (i + 1)..all.len() {
                assert_ne!(all[i].1, all[j].1, "{} kollidiert mit {}", all[i].0, all[j].0);
            }
        }
    }

    // ── par.5d3: eps-Fenster der Platzwahl und Quelle aus dem Prior ──────────

    /// eps-Fenster: nur besuchte Plaetze, Q >= Q_best - eps; eps 0 laesst nur
    /// die Q-Besten; ohne Besuche leer.
    #[test]
    fn place_eps_candidates_window() {
        let a = |i: usize| Action::BonusChip(crate::moves::TakeBonusChipMove { factory_id: i });
        let stats = vec![(a(0), 300, 0.60), (a(1), 200, 0.59), (a(2), 50, 0.575), (a(3), 0, 0.99), (a(4), 40, 0.50)];
        assert_eq!(place_eps_candidates(&stats, 0.02), vec![0, 1], "0,575 liegt 0,025 unter dem Besten");
        assert_eq!(place_eps_candidates(&stats, 0.03), vec![0, 1, 2]);
        assert_eq!(place_eps_candidates(&stats, 0.0), vec![0], "eps 0: nur das hoechste Q");
        assert_eq!(place_eps_candidates(&stats, 1.0), vec![0, 1, 2, 4], "unbesucht (Q 0,99) nie");
        let unvisited = vec![(a(0), 0, 0.5), (a(1), 0, 0.4)];
        assert!(place_eps_candidates(&unvisited, 0.5).is_empty());
    }

    /// Temperatur: klein -> (fast) argmax des Priors, 1 -> der Prior selbst,
    /// gross -> (fast) gleichverteilt; 0 und leer -> `None` (Bestand).
    #[test]
    fn tempered_weights_interpolate_between_argmax_and_uniform() {
        let prior = [0.6, 0.3, 0.1];
        let cold = tempered_weights(&prior, 0.01).unwrap();
        assert!(cold[0] > 0.999, "T klein: argmax, {cold:?}");
        let one = tempered_weights(&prior, 1.0).unwrap();
        for (w, p) in one.iter().zip(prior) {
            assert!((w - p).abs() < 1e-12, "T 1: der Prior selbst, {one:?}");
        }
        let hot = tempered_weights(&prior, 1000.0).unwrap();
        for w in &hot {
            assert!((w - 1.0 / 3.0).abs() < 0.01, "T gross: gleichverteilt, {hot:?}");
        }
        let two = tempered_weights(&prior, 2.0).unwrap();
        assert!(two[0] < one[0] && two[2] > one[2], "T 2 flacher als der Prior");
        assert!((two.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        assert_eq!(tempered_weights(&prior, 0.0), None);
        assert_eq!(tempered_weights(&[], 2.0), None);
        let zero = tempered_weights(&[0.0, 1.0], 1.0).unwrap();
        assert!(zero[0] > 0.0 && zero[0] < 1e-8, "Untergrenze statt Gewicht 0");
    }

    /// Prior je Option: Auslageplaetze in Reihenfolge (Summe ueber Plaetze und
    /// Rotationen der Platte), dann der Stapel (Summe der `DrawStackPeek`).
    /// Mit Gewichten zieht der Wuerfel nach ihnen (T klein -> immer die
    /// Prior-staerkste Option), ohne bleibt er beim Bestand.
    #[test]
    fn tempered_source_weights_sum_priors_per_plate() {
        let st = round_one_game(10, true).state;
        assert_eq!(st.dome_display.len(), 3);
        assert!(!st.dome_tile_pool.is_empty());
        let slot = |tile: usize, row: usize, rot: u32| {
            Action::ChooseDomeSlot(crate::moves::PlaceDomeTileMove { dome_tile_id: tile, slot_row: row, slot_col: 0, rotation: rot })
        };
        let t = [st.dome_display[0].tile_id, st.dome_display[1].tile_id, st.dome_display[2].tile_id];
        let priors = vec![
            (slot(t[0], 0, 0), 0.10f32),
            (slot(t[0], 1, 90), 0.10),
            (slot(t[1], 0, 0), 0.05),
            (slot(t[2], 2, 180), 0.05),
            (Action::DrawStackPeek, 0.70),
        ];
        let w = tempered_source_weights(&st, &priors, 1.0).unwrap();
        let want = [0.2, 0.05, 0.05, 0.7];
        assert_eq!(w.len(), 4);
        for (x, y) in w.iter().zip(want) {
            assert!((x - y).abs() < 1e-6, "{w:?}");
        }
        assert_eq!(tempered_source_weights(&st, &priors, 0.0), None);
        // T klein: der Wuerfel nimmt jedes Mal den Stapel (Prior 0,7).
        let cold = tempered_source_weights(&st, &priors, 0.01).unwrap();
        for seed in 0..50u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            let roll = roll_dome_dice(&st, true, 0.0, Some(&cold), &mut rng).unwrap();
            assert!(matches!(roll.source, DiceRollSource::Stack { .. }), "Seed {seed}: {roll:?}");
        }
        // Ohne Gewichte: Bestand, dieselbe Ziehung wie bisher.
        let mut r1 = StdRng::seed_from_u64(3);
        let mut r2 = StdRng::seed_from_u64(3);
        let options = st.dome_display.len() + 1;
        let roll = roll_dome_dice(&st, true, 0.0, None, &mut r1).unwrap();
        let pick = r2.random_range(0..options);
        let want_source = if pick < 3 {
            DiceRollSource::Display { tile_id: st.dome_display[pick].tile_id }
        } else {
            DiceRollSource::Stack { depth: 1, depth_max: 1 }
        };
        assert_eq!(roll.source, want_source);
    }

    /// Test 15 (Teil 2): der Wurf ist reproduzierbar je (Partie, Index) und je
    /// Index verschieden; er liest den Partie-RNG nicht (`roll_dome_dice` und
    /// `apply_forced_dome_move` bekommen ihn gar nicht erst).
    #[test]
    fn dome_dice_roll_is_reproducible_per_index() {
        let st = round_one_game(10, true).state;
        assert_eq!(roll_for(&st, 99, 0), roll_for(&st, 99, 0));
        let distinct: std::collections::HashSet<String> =
            (0u64..8).map(|k| format!("{:?}", roll_for(&st, 99, k))).collect();
        assert!(distinct.len() > 3, "verschiedene Indizes, verschiedene Wuerfe: {distinct:?}");
    }

    fn play_dice_game(net: &Net, seed: u64, place_sims: Option<u32>) -> Vec<Value> {
        play_dice_game_until(net, seed, place_sims, DOME_DICE_LAST_ROUND_DEFAULT)
    }

    /// Wie [`play_dice_game`] mit Rundengrenze der Wuerfelphase (par.5d).
    fn play_dice_game_until(net: &Net, seed: u64, place_sims: Option<u32>, last_round: u32) -> Vec<Value> {
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let (records, _x, _d) = play_net_self_play_game_with_dice(
            net,
            8,
            crate::net_mcts::DEFAULT_C_PUCT,
            ids,
            ["Netz".to_string(), "Netz".to_string()],
            (seed % 2) as usize,
            "dice_test",
            &mut rng,
            false,
            true,
            false,
            None,
            None,
            0,
            seed,
            None,
            SearchConfig::from_env(),
            false,
            place_sims,
            last_round,
            None,
            None, // opponent (par.7): Bestand
        );
        records
    }

    const DICE_FIELDS: [&str; 5] =
        ["dome_dice_side", "forced_domes_before", "dice_trigger", "dome_dice_cost", "dice_phase"];

    /// Runde des Record-Zustands (`state.round`, dieselbe Quelle wie die
    /// Label-Stempel am Partieende).
    fn record_round(r: &Value) -> u64 {
        r["state"]["round"].as_u64().expect("state.round")
    }

    /// Test 14 (4.6) und Test 15 (Teil 3): eine ganze W-Partie. Keine Records
    /// fuer Teilschritte (kein W-Record mit offenem Stapelzug oder offener
    /// Rotation), `forced_domes_before` monoton und hoechstens 8, je Ausloeser
    /// genau ein `dome_dice_cost`, `dome_dice_side` ueberall. Dieselbe Partie
    /// zweimal ist byte-gleich.
    #[test]
    fn forced_dome_move_writes_no_records_and_stamps_fields() {
        let net = champion_net();
        let seed = 4711u64;
        let side = dome_dice_side(seed);
        let records = play_dice_game(&net, seed, Some(16));
        assert!(!records.is_empty());
        assert_eq!(records.last().unwrap()["completed"], json!(true), "Partie regulaer beendet");
        let mut last = 0u64;
        let (mut triggers, mut costs) = (0usize, 0usize);
        for r in &records {
            assert_eq!(r["dome_dice_side"], json!(side));
            // par.5d: Default-Grenze 4 -- Wuerfelphase genau in den Runden 1..4.
            assert_eq!(r["dice_phase"], json!(record_round(r) <= 4), "dice_phase ueberall, Grenze 4");
            let f = r["forced_domes_before"].as_u64().expect("forced_domes_before ueberall");
            assert!(f >= last && f <= 8, "monoton, <= 8: {last} -> {f}");
            last = f;
            if r.get("dice_trigger").is_some() {
                triggers += 1;
                assert_eq!(r["player"], json!(side), "nur die Wuerfel-Seite loest aus");
            }
            if let Some(c) = r.get("dome_dice_cost") {
                costs += 1;
                let c = c.as_array().unwrap();
                assert!(c[1].as_i64().unwrap() <= c[0].as_i64().unwrap(), "bezahlt <= verlangt");
            }
            let st = &r["state"];
            // par.3c: der Platzwahl-Record steht MITTEN im Plattenzug (eigene Pruefung unten).
            if r["player"] == json!(side) && r.get("valid_actions").is_some() && r.get("dice_place").is_none() {
                for a in r["valid_actions"].as_array().unwrap() {
                    let t = a["type"].as_str().unwrap_or("");
                    assert!(
                        !t.contains("rotation") && !t.contains("draw_stack_slot") && !t.contains("return_first"),
                        "Record der Wuerfel-Seite mit offenem Plattenteilzug: {a} / {st}"
                    );
                }
            }
        }
        // par.3c: jeder Platzwahl-Record folgt direkt auf einen Ausloeser, gehoert
        // zur Wuerfel-Seite, traegt dessen `forced_domes_before`, keine Kosten und
        // `dice_place_ids` = die IDs seiner (vom Pin gefilterten) `valid_actions`.
        let mut places = 0usize;
        for (i, r) in records.iter().enumerate() {
            if r.get("dice_place").is_none() {
                continue;
            }
            places += 1;
            assert_eq!(r["dice_place"], json!(true));
            assert_eq!(r["player"], json!(side));
            let prev = &records[i - 1];
            assert_eq!(prev["dice_trigger"], json!(true), "Platzwahl-Record direkt hinter dem Ausloeser");
            assert_eq!(r["forced_domes_before"], prev["forced_domes_before"]);
            assert!(r.get("dome_dice_cost").is_none() && r.get("dice_trigger").is_none());
            let mut ids: Vec<usize> =
                r["valid_actions"].as_array().unwrap().iter().map(crate::features::action_to_id).collect();
            ids.sort_unstable();
            ids.dedup();
            assert!(ids.len() > 1, "Record nur bei echter Platzwahl");
            let got: Vec<usize> =
                r["dice_place_ids"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect();
            assert_eq!(got, ids, "dice_place_ids = Plaetze der Wuerfel-Platte");
            let mass: f64 = r["policy"].as_array().unwrap().iter().map(|e| e["prob"].as_f64().unwrap()).sum();
            assert!((mass - 1.0).abs() < 1e-9);
            for e in r["policy"].as_array().unwrap() {
                assert!(ids.contains(&crate::features::action_to_id(&e["action"])), "Ziel nur ueber die Plaetze");
            }
            assert!(r.get("root_q").is_some(), "echte Suche");
        }
        assert!(places >= 4 && places <= triggers, "Platzwahl-Records {places} bei {triggers} Ausloesern");
        // Der letzte Record (Tiling Runde 5) steht nach allen erzwungenen Zuegen.
        assert_eq!(triggers as u64, last, "ein Ausloeser je erzwungener Platte");
        assert_eq!(triggers, costs, "je erzwungener Platte genau ein Kostenfeld (F9)");
        assert!(triggers >= 6, "eine ganze Partie legt bis zu 8 Platten, waren {triggers}");
        assert_eq!(serde_json::to_string(&records).unwrap(), serde_json::to_string(&play_dice_game(&net, seed, Some(16))).unwrap());
    }

    /// Test 17 (Teil b): Knopf AUS ist byte-gleich zum Bestandsweg, und kein
    /// neues Feld erscheint. Gegen die Bestands-FIXTURE prueft dasselbe
    /// `net_parity_hash_matches_champion_fixture` (Default-Knoepfe).
    #[test]
    fn dice_off_is_byte_identical() {
        assert!(!dome_dice_enabled(), "Test laeuft ohne MOSAIC_DOME_DICE");
        let net = champion_net();
        let seed = 4243u64;
        let off = play_dice_game(&net, seed, None);
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let (bestand, _, _) = play_net_self_play_game(
            &net, 8, crate::net_mcts::DEFAULT_C_PUCT, ids, ["Netz".to_string(), "Netz".to_string()],
            (seed % 2) as usize, "dice_test", &mut rng, false, true, false, None, None, 0, seed, None,
            SearchConfig::from_env(), false,
            None, // opponent (par.7): Bestand
        );
        assert_eq!(serde_json::to_string(&off).unwrap(), serde_json::to_string(&bestand).unwrap());
        for r in &off {
            for f in DICE_FIELDS {
                assert!(r.get(f).is_none(), "Feld {f} bei Knopf AUS");
            }
        }
    }

    /// par.5d (Eroeffnungs-Wuerfel), ganze Partie mit Grenze 1: erzwungene
    /// Platten, Platzwahl-Records und Ausloeser NUR in Runde 1; danach legt die
    /// W-Seite ihre Platten normal (eigene Teilzug-Records, kein Pin, kein
    /// weiterer Zaehlerschritt). `dice_phase` auf jedem Record = Runde <= 1. Die
    /// Records der Runde 1 sind in den Zug-Feldern dieselben wie mit Grenze 4
    /// (gleicher Seed); Grenze 4 ist byte-gleich zum Aufruf ohne Grenze
    /// (`forced_dome_move_writes_no_records_and_stamps_fields` vergleicht diesen
    /// Weg mit sich selbst, `dice_off_is_byte_identical` den Knopf AUS).
    #[test]
    fn opening_dice_only_in_round_one() {
        let net = champion_net();
        let seed = 4711u64;
        let side = dome_dice_side(seed);
        let limited = play_dice_game_until(&net, seed, Some(16), 1);
        let full = play_dice_game(&net, seed, Some(16));
        assert_eq!(limited.last().unwrap()["completed"], json!(true));
        let (mut triggers, mut places, mut w_plate_steps_late) = (0u64, 0u64, 0u64);
        for r in &limited {
            let round = record_round(r);
            assert_eq!(r["dome_dice_side"], json!(side));
            assert_eq!(r["dice_phase"], json!(round <= 1), "dice_phase je Runde");
            if r.get("dice_trigger").is_some() {
                assert_eq!(round, 1, "Ausloeser nur in Runde 1");
                triggers += 1;
            }
            if r.get("dice_place").is_some() {
                assert_eq!(round, 1, "Platzwahl-Record nur in Runde 1");
                places += 1;
            }
            if round >= 2 {
                assert_eq!(r["forced_domes_before"], json!(triggers), "nach Runde 1 kein erzwungener Zug");
                // Normaler Plattenzug der W-Seite: ihre Teilzuege (Platz,
                // Rotation) sind eigene Entscheide mit eigenem Record.
                if r["player"] == json!(side) && r.get("valid_actions").is_some() {
                    let partial_step = r["valid_actions"].as_array().unwrap().iter().any(|a| {
                        let t = a["type"].as_str().unwrap_or("");
                        t.contains("rotation") || t.contains("draw_stack_slot")
                    });
                    w_plate_steps_late += u64::from(partial_step);
                }
            }
        }
        assert!(triggers >= 1, "Runde 1 wuerfelt (waren {triggers})");
        assert!(places <= triggers);
        assert!(w_plate_steps_late > 0, "ab Runde 2 legt W Platten als normale Teilzuege");
        // Runde 1 wie bisher: dieselben Zug-Felder wie mit Grenze 4.
        let moves = |recs: &[Value]| -> Vec<String> {
            recs.iter()
                .filter(|r| record_round(r) == 1)
                .map(|r| {
                    ["state", "policy", "valid_actions", "player", "dice_trigger", "dice_place", "forced_domes_before"]
                        .iter()
                        .map(|k| r.get(*k).map(|v| v.to_string()).unwrap_or_default())
                        .collect::<Vec<_>>()
                        .join("|")
                })
                .collect()
        };
        assert_eq!(moves(&limited), moves(&full), "Runde 1 identisch zur Grenze 4");
        let full_triggers = full.iter().filter(|r| r.get("dice_trigger").is_some()).count() as u64;
        assert!(full_triggers > triggers, "Grenze 4 wuerfelt auch spaeter ({full_triggers} gegen {triggers})");
    }

    // ── par.3b: Zufallsknoten im Suchbaum ──────────────────────────────────

    /// par.3b1: erzwungene Schritte unter dem Pin laufen ueber `apply_drafting`
    /// (Rotation loescht den Pin und wechselt den Spieler, genau wie der Einzelzug);
    /// bei echter Wahl, fremdem Pin oder ohne Pin passiert nichts.
    #[test]
    fn forced_pin_steps_apply_exactly_like_apply_drafting() {
        let game = round_one_game(23, true);
        let w = game.state.current_player;
        let tile = game.state.dome_display[0].tile_id;
        let pin = |rot: u32| crate::moves::DomeDicePin {
            player: w,
            source: crate::moves::DomeDiceSource::Display { tile_id: tile },
            rotation: rot,
            return_first: None,
            return_order: None,
        };
        // Viele Plaetze: echte Wahl, kein Schritt.
        let mut g = Game { state: game.state.clone() };
        g.state.dome_dice_pin = Some(pin(90));
        assert_eq!(apply_forced_pin_steps(&mut g).unwrap(), 0);
        // Nach der Platzwahl: Rotation erzwungen -> wie der Einzelzug.
        let slot = drafting_actions(&g.state)[0].clone();
        g.apply_drafting(&slot).unwrap();
        let mut manual = Game { state: g.state.clone() };
        manual.apply_drafting(&Action::ChooseDomeRotation(90)).unwrap();
        assert_eq!(apply_forced_pin_steps(&mut g).unwrap(), 1);
        assert_eq!(state_to_json(&g.state, true), state_to_json(&manual.state, true));
        assert!(g.state.dome_dice_pin.is_none() && g.state.current_player == 1 - w);
        // Einziger freier Platz: Platz UND Rotation, zwei Schritte.
        let mut one = Game { state: game.state.clone() };
        let filler = one.state.dome_tile_pool[0].clone();
        let empty = one.state.players[w].dome_grid.empty_slots();
        for &(r, c) in &empty[1..] {
            one.state.players[w].dome_grid.dome_slots[r][c] = Some(filler.clone());
        }
        one.state.dome_dice_pin = Some(pin(180));
        assert_eq!(apply_forced_pin_steps(&mut one).unwrap(), 2);
        assert!(one.state.players[w].dome_grid.empty_slots().is_empty());
        assert_eq!(one.state.current_player, 1 - w);
        // Fremder Pin oder kein Pin: nichts.
        let mut other = Game { state: game.state.clone() };
        other.state.dome_dice_pin = Some(crate::moves::DomeDicePin { player: 1 - w, ..pin(0) });
        assert_eq!(apply_forced_pin_steps(&mut other).unwrap(), 0);
        let mut none = Game { state: game.state.clone() };
        assert_eq!(apply_forced_pin_steps(&mut none).unwrap(), 0);
    }

    fn is_plate_policy_entry(e: &Value) -> bool {
        matches!(e["action"]["type"].as_str(), Some("choose_dome_slot") | Some("dome_stack_peek"))
    }

    /// par.3b Test (c): waehlt die Wurzel einer W-Suche die Sammelkante
    /// "Platte legen", kommt ihr Stellvertreter heraus (immer derselbe, die
    /// Suche kennt nur EINE Plattenkante), das Policy-Ziel nennt trotzdem jede
    /// Plattenaktion einzeln, und der Ausloeser der Schleife greift: der echte
    /// Wuerfel (eigener Strom, `apply_forced_dome_move`) legt die Platte.
    #[test]
    fn root_choice_of_the_plate_edge_triggers_the_real_dice() {
        let net = champion_net();
        let game0 = round_one_game(21, crate::net_mcts::net_supports_extended_action_nodes(&net));
        let st = &game0.state;
        let w = st.current_player;
        let sc = SearchConfig { dome_dice_side: Some(w), ..SearchConfig::from_env() };
        let actions = drafting_actions(st);
        let plate_valid = actions.iter().filter(|a| is_dome_plate_action(a)).count();
        let mut chosen_plates: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut found: Option<Action> = None;
        for s in 0u64..40 {
            let mut rng = StdRng::seed_from_u64(s);
            let (chosen, policy, _rq, _cq, fallback, _kl) = net_drafting_policy_with_fallback_flag(
                &net, st, &actions, 32, crate::net_mcts::DEFAULT_C_PUCT, &mut rng, true, false, 1, None, &sc,
            );
            assert!(!fallback);
            assert_eq!(
                policy.iter().filter(|e| is_plate_policy_entry(e)).count(),
                plate_valid,
                "Policy-Ziel nennt jede Plattenaktion einzeln"
            );
            let total: f64 = policy.iter().map(|e| e["prob"].as_f64().unwrap()).sum();
            assert!((total - 1.0).abs() < 1e-9);
            if is_dome_plate_action(&chosen) {
                chosen_plates.insert(format!("{chosen:?}"));
                found.get_or_insert(chosen);
            }
        }
        let chosen = found.expect("in 40 Suchen nie 'Platte legen' gewaehlt");
        assert_eq!(chosen_plates.len(), 1, "nur EINE Plattenkante an der Wurzel: {chosen_plates:?}");
        assert!(dome_dice_triggers(st, w, w, &chosen, None), "die Schleife erkennt den Plattenentscheid");
        let mut game = Game { state: st.clone() };
        let dc = DomeDiceConfig { search_config: sc, ..dice_cfg(&net, w) };
        let placed_before = game.state.players[w].dome_tiles_placed_this_round;
        apply_forced_dome_move(&mut game, &dc, 31, 0, 1).expect("echter Wuerfel");
        assert_eq!(game.state.players[w].dome_tiles_placed_this_round, placed_before + 1);
        assert_eq!(game.state.current_player, 1 - w);
        assert!(game.state.dome_dice_pin.is_none());
    }

    /// par.3b Test (e): in einer W-Partie tragen ALLE Suchen die Wuerfel-Seite
    /// (Basis fuer Startsetzung und erzwungenen Zug, beide Agenten, auch der
    /// Stoerer); in einer G-Partie (auch G gegen S) keine. Sonst unveraendert.
    #[test]
    fn side_search_configs_give_every_search_of_a_w_game_the_dice_side() {
        let base = SearchConfig::from_env();
        assert_eq!(base.dome_dice_side, None);
        assert_eq!(side_search_configs(base, None, DOME_DICE_LAST_ROUND_DEFAULT, None, None), (base, [base, base]), "G-Partie: Bestand");
        let p = AggrSideParams { w: 0.1, lambda: 1.0, eps: None };
        for d in 0..2usize {
            let (b, a) = side_search_configs(base, Some(d), DOME_DICE_LAST_ROUND_DEFAULT, None, None);
            assert_eq!((b.dome_dice_side, a[0].dome_dice_side, a[1].dome_dice_side), (Some(d), Some(d), Some(d)));
            let lr = Some(DOME_DICE_LAST_ROUND_DEFAULT);
            assert_eq!(
                (b.dome_dice_last_round, a[0].dome_dice_last_round, a[1].dome_dice_last_round),
                (lr, lr, lr),
                "par.5d: Grenze in allen Suchen"
            );
            assert_eq!(SearchConfig { dome_dice_side: None, dome_dice_last_round: None, ..b }, base, "sonst unveraendert");
            assert_eq!(a, [b, b]);
            let (b, a) = side_search_configs(base, Some(d), DOME_DICE_LAST_ROUND_DEFAULT, Some(p), Some(1 - d));
            assert_eq!((b.aggr_player, b.dome_dice_side), (None, Some(d)));
            assert_eq!((a[1 - d].aggr_player, a[1 - d].dome_dice_side), (Some(1 - d), Some(d)), "Stoerer kennt W");
            assert_eq!((a[d].aggr_player, a[d].dome_dice_side), (None, Some(d)));
        }
        let (b, a) = side_search_configs(base, None, DOME_DICE_LAST_ROUND_DEFAULT, Some(p), Some(0));
        assert!(b.dome_dice_side.is_none() && a.iter().all(|c| c.dome_dice_side.is_none()), "G gegen S");
        assert!(b.dome_dice_last_round.is_none() && a.iter().all(|c| c.dome_dice_last_round.is_none()));
        assert_eq!(a[0].aggr_player, Some(0));
    }

    /// par.3b Punkt 5 (Weg C): die Abweichung waehlt aus der zusammengefassten
    /// Liste; war der Suchzug eine Platte, faellt "Platte legen" ganz heraus.
    #[test]
    fn deviation_pool_collapses_plate_actions() {
        let game = round_one_game(22, true);
        let actions = drafting_actions(&game.state);
        let plates: Vec<&Action> = actions.iter().filter(|a| is_dome_plate_action(a)).collect();
        let stone = actions.iter().find(|a| !is_dome_plate_action(a)).unwrap().clone();
        assert!(plates.len() > 3);
        let (list, excl) = collapse_plate_actions_for_deviation(&actions, plates[2]);
        assert_eq!(list.iter().filter(|a| is_dome_plate_action(a)).count(), 1);
        assert_eq!(list.len(), actions.len() - plates.len() + 1);
        assert_eq!(&excl, plates[0], "Plattenzug der Suche -> die ganze Kante faellt heraus");
        let (_, excl) = collapse_plate_actions_for_deviation(&actions, &stone);
        assert_eq!(excl, stone);
        let stones: Vec<Action> = actions.iter().filter(|a| !is_dome_plate_action(a)).cloned().collect();
        assert_eq!(collapse_plate_actions_for_deviation(&stones, &stone), (stones.clone(), stone));
    }

    /// Messbericht zu par.3b/par.3b1 (kein Gate, nur auf Anweisung): an den
    /// Plattenentscheiden der W-Seite (`dice_trigger`-Records) einer Testpartie
    /// die Zahl der Wurzelkanten und die Baumform einer W-Suche mit gleichen Sims
    /// und gleichem Such-Seed 7, in drei Varianten: A ohne Zufallsknoten, B
    /// Zufallsknoten wie in par.3b (ohne Widening, ohne erzwungene Schritte),
    /// C mit beiden Massnahmen aus par.3b1. Grundmenge: die Partien werden mit
    /// der par.3b-Baumregel erzeugt (Variante B im ganzen Thread), damit Seed 4711
    /// genau die 8 Entscheide aus par.3b1 liefert; Seed 4712 ist die zweite
    /// Testpartie.
    /// `cargo test --release --lib dice_tree_depth_report -- --ignored --nocapture`
    #[test]
    #[ignore = "Messbericht par.3b/par.3b1, nur auf Anweisung"]
    fn dice_tree_depth_report() {
        use crate::net_mcts::{dice_tree_shape, set_dice_tree_features_for_test, DiceTreeFeatures, DiceTreeShape};
        let legacy = DiceTreeFeatures { forced_steps: false, widening: false };
        let net = champion_net();
        let ext = crate::net_mcts::net_supports_extended_action_nodes(&net);
        set_dice_tree_features_for_test(Some(legacy));
        let games: Vec<(u64, Vec<Value>)> =
            [4711u64, 4712].iter().map(|&seed| (seed, play_dice_game(&net, seed, Some(16)))).collect();
        set_dice_tree_features_for_test(None);
        for sims in [100u32, 400] {
            let mut all: Vec<[DiceTreeShape; 3]> = Vec::new();
            for (seed, records) in &games {
                let mut rng = StdRng::seed_from_u64(1);
                let mut rows: Vec<[DiceTreeShape; 3]> = Vec::new();
                for r in records.iter().filter(|r| r.get("dice_trigger").is_some()) {
                    let mut st = crate::serialize::json_to_state(&r["state"], &mut rng).expect("Record-Zustand");
                    st.extended_action_nodes = [ext, ext];
                    let w = st.current_player;
                    let on_cfg = SearchConfig { dome_dice_side: Some(w), ..SearchConfig::from_env() };
                    let a = dice_tree_shape(&net, &st, sims, 7, &SearchConfig::from_env());
                    set_dice_tree_features_for_test(Some(legacy));
                    let b = dice_tree_shape(&net, &st, sims, 7, &on_cfg);
                    set_dice_tree_features_for_test(None);
                    let c = dice_tree_shape(&net, &st, sims, 7, &on_cfg);
                    eprintln!(
                        "[dice_tree] partie={seed} sims={sims} runde={} kanten {}/{}/{} | knoten {}/{}/{} | \
                         tiefe mittel {:.2}/{:.2}/{:.2} | halbzug max {}/{}/{} mittel {:.2}/{:.2}/{:.2}",
                        st.round_number, a.root_edges, b.root_edges, c.root_edges, a.nodes, b.nodes, c.nodes,
                        a.mean_depth, b.mean_depth, c.mean_depth, a.max_ply, b.max_ply, c.max_ply,
                        a.mean_ply, b.mean_ply, c.mean_ply
                    );
                    rows.push([a, b, c]);
                }
                report_dice_tree_means(&format!("partie={seed}"), sims, &rows);
                all.extend(rows);
            }
            report_dice_tree_means("beide Partien", sims, &all);
        }
    }

    /// Mittelwerte je Variante A/B/C fuer [`dice_tree_depth_report`].
    fn report_dice_tree_means(label: &str, sims: u32, rows: &[[crate::net_mcts::DiceTreeShape; 3]]) {
        assert!(!rows.is_empty());
        let n = rows.len() as f64;
        let m = |f: &dyn Fn(&crate::net_mcts::DiceTreeShape) -> f64| -> String {
            (0..3).map(|k| format!("{:.2}", rows.iter().map(|r| f(&r[k])).sum::<f64>() / n)).collect::<Vec<_>>().join("/")
        };
        eprintln!(
            "[dice_tree] SUMME {label} n={} Entscheide, {sims} Sims (A ohne / B par.3b / C par.3b1): \
             Wurzelkanten {}, Knoten {}, max. Knotentiefe {}, mittl. Knotentiefe {}, max. Halbzugtiefe {}, \
             mittl. Halbzugtiefe {}",
            rows.len(),
            m(&|s| s.root_edges as f64),
            m(&|s| s.nodes as f64),
            m(&|s| s.max_depth as f64),
            m(&|s| s.mean_depth),
            m(&|s| s.max_ply as f64),
            m(&|s| s.mean_ply)
        );
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Klasse S: Stoerer-Seite (PREREG_asymmetric_selfplay.md par.3/par.3a,
// Bauplan 4.7-4.9 und 6.2, Tests 8.2 Nr. 1 und 5)
// ═══════════════════════════════════════════════════════════════════════════
#[cfg(test)]
mod aggr_side_tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn champion_net() -> Net {
        let path = crate::net::test_champion_model_path();
        Net::load_auto(path.to_str().unwrap())
            .unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e}) -- nie leer gruen (Nutzer-Regel)"))
    }

    const PARAMS: AggrSideParams = AggrSideParams { w: 0.1, lambda: 1.0, eps: None };

    fn play(net: &Net, seed: u64, place_sims: Option<u32>, aggr: Option<AggrSideParams>) -> Vec<Value> {
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let (records, _x, _d) = play_net_self_play_game_with_dice(
            net, 8, crate::net_mcts::DEFAULT_C_PUCT, ids, ["Netz".to_string(), "Netz".to_string()],
            (seed % 2) as usize, "aggr_test", &mut rng, false, true, false, None, None, 0, seed, None,
            SearchConfig::from_env(), false, place_sims, DOME_DICE_LAST_ROUND_DEFAULT, aggr,
            None, // opponent (par.7): Bestand
        );
        records
    }

    #[test]
    fn aggr_side_knob_parsers() {
        assert_eq!(parse_aggr_side_flag("1"), Some(true));
        assert_eq!(parse_aggr_side_flag(" 0 "), Some(false));
        assert_eq!(parse_aggr_side_flag(""), Some(false));
        assert_eq!(parse_aggr_side_flag("yes"), None);
        assert_eq!(parse_aggr_side_w("0.1"), Some(0.1));
        assert_eq!(parse_aggr_side_w("0"), Some(0.0));
        assert_eq!(parse_aggr_side_w("1.5"), None);
        assert_eq!(parse_aggr_side_w("nan"), None);
        assert_eq!(parse_aggr_side_lambda("2"), Some(2.0));
        assert_eq!(parse_aggr_side_lambda("5.1"), None);
        assert_eq!(parse_aggr_side_lambda("-0.5"), None);
        assert_eq!(parse_aggr_side_lambda("x"), None);
        // Testprozess ohne Knopf: Klasse S aus, kein lambda-Default.
        assert!(!aggr_side_enabled(), "Test laeuft ohne MOSAIC_AGGR_SIDE");
        assert_eq!(aggr_side_params(), Ok(None));
        assert_eq!(aggr_side_lambda(), None);
        assert_eq!(aggr_side_w(), Some(AGGR_SIDE_W_DEFAULT));
    }

    /// Bauplan 4.7/4.9: ohne W ein Hash (50:50, reproduzierbar, unabhaengig
    /// von der Wuerfel-Seite), mit W immer die Gegenseite.
    #[test]
    fn aggr_side_selection_balance_and_dice_pairing() {
        let n = 10_000u64;
        let mut side1 = 0u32;
        let mut same_as_dice = 0u32;
        for i in 0..n {
            let game_seed = 777u64.wrapping_add(i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let s = aggr_side_for(game_seed, None);
            side1 += s as u32;
            same_as_dice += u32::from(s == dome_dice_side(game_seed));
            let d = dome_dice_side(game_seed);
            assert_eq!(aggr_side_for(game_seed, Some(d)), 1 - d, "W gegen S: nie dieselbe Seite");
        }
        assert!((4800..=5200).contains(&side1), "Seite 1 in {side1} von {n}");
        assert!((4700..=5300).contains(&same_as_dice), "eigene Muenze, nicht die der Wuerfel-Seite: {same_as_dice}");
        assert_eq!(aggr_side_for(5, None), aggr_side_for(5, None));
    }

    /// Test 8.2 Nr. 1 (Teil Schleife): Klasse S aus ist byte-gleich zum
    /// Bestandsweg, kein neues Feld.
    #[test]
    fn aggr_off_selfplay_is_byte_identical() {
        let net = champion_net();
        let seed = 5150u64;
        let off = play(&net, seed, None, None);
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let (bestand, _, _) = play_net_self_play_game(
            &net, 8, crate::net_mcts::DEFAULT_C_PUCT, ids, ["Netz".to_string(), "Netz".to_string()],
            (seed % 2) as usize, "aggr_test", &mut rng, false, true, false, None, None, 0, seed, None,
            SearchConfig::from_env(), false,
            None, // opponent (par.7): Bestand
        );
        assert_eq!(serde_json::to_string(&off).unwrap(), serde_json::to_string(&bestand).unwrap());
        for r in &off {
            assert!(r.get("aggr_side").is_none() && r.get("own_q_gap").is_none());
        }
    }

    /// Test 8.2 Nr. 5: `aggr_side` auf JEDEM Record, `own_q_gap` nur auf
    /// Drafting-Records der Stoerer-Seite (und dort auf jedem mit echter
    /// Suche), nie auf der G-Seite. Dieselbe Partie zweimal ist byte-gleich.
    #[test]
    fn own_q_gap_only_on_aggressor_records() {
        let net = champion_net();
        let seed = 2026u64;
        let side = aggr_side_for(seed, None);
        let records = play(&net, seed, None, Some(PARAMS));
        assert_eq!(records.last().unwrap()["completed"], json!(true));
        let mut gaps = 0usize;
        for r in &records {
            assert_eq!(r["aggr_side"], json!(side), "aggr_side fehlt oder falsch");
            if let Some(g) = r.get("own_q_gap") {
                gaps += 1;
                assert_eq!(r["player"], json!(side), "own_q_gap nur auf der Stoerer-Seite");
                assert!(g.as_f64().unwrap().is_finite());
                assert!(r.get("root_q").is_some(), "own_q_gap nur bei echter Suche (root_q vorhanden)");
            }
        }
        assert!(gaps >= 10, "eine Partie hat viele echte Stoerer-Suchen, gefunden {gaps}");
        assert_eq!(
            serde_json::to_string(&records).unwrap(),
            serde_json::to_string(&play(&net, seed, None, Some(PARAMS))).unwrap(),
            "reproduzierbar"
        );
    }

    // ── Modus B: lexikografischer Stoerer an der Wurzel (par.5c) ─────────────

    const PARAMS_B: AggrSideParams = AggrSideParams { w: 0.0, lambda: 0.0, eps: Some(0.02) };

    #[test]
    fn aggr_side_eps_parser() {
        assert_eq!(parse_aggr_side_eps("0.02"), Some(0.02));
        assert_eq!(parse_aggr_side_eps(" 0 "), Some(0.0));
        assert_eq!(parse_aggr_side_eps("1"), Some(1.0));
        assert_eq!(parse_aggr_side_eps("1.01"), None);
        assert_eq!(parse_aggr_side_eps("-0.01"), None);
        assert_eq!(parse_aggr_side_eps("nan"), None);
        assert_eq!(parse_aggr_side_eps("inf"), None);
        assert_eq!(parse_aggr_side_eps(""), None);
        // Testprozess ohne Knopf.
        assert_eq!(aggr_side_eps(), None);
        assert_eq!(aggr_side_mode(), None, "Klasse S aus");
    }

    /// Kombinationen der Knoepfe: EPS -> Modus B; EPS mit LAMBDA oder mit
    /// gesetztem W -> Fehler; ungueltiges EPS -> Fehler; ohne EPS Bestand.
    #[test]
    fn aggr_side_params_combinations() {
        let unset = AggrKnob { set: false, value: None };
        let w_default = AggrKnob { set: false, value: Some(AGGR_SIDE_W_DEFAULT) };
        let set = |v: f64| AggrKnob { set: true, value: Some(v) };
        let bad = AggrKnob { set: true, value: None };
        // Aus: alles egal.
        assert_eq!(resolve_aggr_side_params(false, set(0.5), set(1.0), set(0.02)), Ok(None));
        // Modus B.
        assert_eq!(
            resolve_aggr_side_params(true, w_default, unset, set(0.02)),
            Ok(Some(AggrSideParams { w: 0.0, lambda: 0.0, eps: Some(0.02) }))
        );
        assert!(resolve_aggr_side_params(true, w_default, set(1.0), set(0.02)).unwrap_err().contains("LAMBDA"));
        assert!(resolve_aggr_side_params(true, w_default, bad, set(0.02)).is_err(), "auch ein ungueltiges LAMBDA ist gesetzt");
        assert!(resolve_aggr_side_params(true, set(0.1), unset, set(0.02)).unwrap_err().contains("_W"));
        assert!(resolve_aggr_side_params(true, w_default, unset, bad).unwrap_err().contains("EPS"));
        // Bestand (Blend).
        assert_eq!(
            resolve_aggr_side_params(true, w_default, set(1.0), unset),
            Ok(Some(AggrSideParams { w: AGGR_SIDE_W_DEFAULT, lambda: 1.0, eps: None }))
        );
        assert_eq!(
            resolve_aggr_side_params(true, set(0.3), set(2.0), unset),
            Ok(Some(AggrSideParams { w: 0.3, lambda: 2.0, eps: None }))
        );
        assert!(resolve_aggr_side_params(true, w_default, unset, unset).is_err(), "Blend ohne lambda");
        assert!(resolve_aggr_side_params(true, bad, set(1.0), unset).is_err(), "ungueltiges W");
        // Config der Stoerer-Seite: Modus B mischt nicht, traegt eps.
        let base = SearchConfig::from_env();
        let b = aggr_search_config(&base, 1, PARAMS_B);
        assert_eq!((b.aggr_w, b.aggr_lambda, b.aggr_player, b.aggr_eps), (Some(0.0), Some(0.0), Some(1), Some(0.02)));
        let blend = aggr_search_config(&base, 0, PARAMS);
        assert_eq!((blend.aggr_w, blend.aggr_lambda, blend.aggr_player, blend.aggr_eps), (Some(0.1), Some(1.0), Some(0), None));
        // Auch ein von Hand gebautes Modus-B-Paar mit w != 0 mischt nicht.
        let odd = aggr_search_config(&base, 0, AggrSideParams { w: 0.5, lambda: 2.0, eps: Some(0.1) });
        assert_eq!((odd.aggr_w, odd.aggr_lambda), (Some(0.0), Some(0.0)));
    }

    /// Zugwahl in Modus B (Champion-Netz): der gespielte Zug ist die
    /// lexikografische Wahl aus derselben Suche (gleicher Seed, gleicher
    /// Baum); mit eps = 0 der eigene Bestzug, mit eps = 1 der Ueberlebende mit
    /// den wenigsten Gegnerpunkten; `own_q_gap` gilt dem gespielten Zug und
    /// liegt <= eps. Ohne `aggr_eps` kein achter Wert.
    #[test]
    fn disruptor_move_choice_on_champion() {
        let net = champion_net();
        let ext = crate::net_mcts::net_supports_extended_action_nodes(&net);
        let mut rng = StdRng::seed_from_u64(31);
        let mut checked = 0usize;
        for gi in 0..10u64 {
            // Startsetzung wie `dome_dice_tests::round_one_game`, dann ein paar
            // Zufallszuege bis zu einem spaeteren Entscheid.
            let mut r = StdRng::seed_from_u64(100 + gi);
            let mut game = Game::start(["A".into(), "B".into()], 0, sample_valid_scoring_ids(3, &mut r), &mut r);
            for pi in [1, 0] {
                let (t, row, col, rot) = choose_start_placement(&game.state, pi).unwrap();
                apply_start_placement(&mut game.state, pi, t, row, col, rot).unwrap();
            }
            game.state.extended_action_nodes = [ext, ext];
            for _ in 0..(gi % 4) {
                if game.state.phase != Phase::Drafting {
                    break;
                }
                let acts = drafting_actions(&game.state);
                let a = acts[rng.random_range(0..acts.len())].clone();
                game.apply_drafting(&a).expect("legaler Zug");
            }
            if game.state.phase != Phase::Drafting {
                continue;
            }
            let state = game.state.clone();
            let actions = drafting_actions(&state);
            if actions.len() < 3 {
                continue;
            }
            let s = state.current_player;
            let base = SearchConfig { moon_order_variants: 1, ..SearchConfig::from_env() };
            for eps in [0.0, 1.0] {
                let cfg = SearchConfig { aggr_w: Some(0.0), aggr_lambda: Some(0.0), aggr_player: Some(s), aggr_eps: Some(eps), ..base };
                let sims = net_effective_sims(64, actions.len());
                let mut r1 = StdRng::seed_from_u64(gi);
                let (_, _, _, _, _, own) = crate::net_mcts::net_root_child_stats_policy_prior_and_own(
                    &net, &state, sims, crate::net_mcts::DEFAULT_C_PUCT, false, &mut r1, &cfg,
                );
                let Some(own) = own else { continue };
                let mut r2 = StdRng::seed_from_u64(gi);
                let (chosen, _, _, _, fallback, _, gap, pick) = net_drafting_policy_with_own_gap(
                    // tau-argmax ab Halbzug 0 wie in der Erzeugung (v35-Rezept 1): der
                    // Bezugszug ist der Besuchs-argmax und damit ein Ueberlebender.
                    &net, &state, &actions, 64, crate::net_mcts::DEFAULT_C_PUCT, &mut r2, false, false, 0, Some(0), &cfg,
                );
                assert!(!fallback);
                let pick = pick.expect("Modus B mit Einzelbaum und Kopf: Wahl vorhanden");
                assert_eq!(
                    Some(&pick),
                    own.disruptor_pick(eps, &pick.base_action).as_ref(),
                    "Spiel {gi}: derselbe Baum, Bezugszug = Bestands-Wahl"
                );
                assert_eq!(chosen, pick.action, "Spiel {gi}: gespielt wird die Wurzelwahl");
                assert_eq!(gap, own.own_q_gap(&chosen), "own_q_gap des gespielten Zugs");
                let surv: Vec<&(Action, u32, f64, Option<f64>)> =
                    own.children.iter().filter(|c| c.1 > 0 && c.1 >= own.n_min).collect();
                let c = surv.iter().find(|c| c.0 == chosen).expect("Ueberlebender");
                let b = surv.iter().find(|c| c.0 == pick.base_action).expect("Bezugszug ueberlebt");
                // par.5c2: nie eigen-besser als der Bezugszug, hoechstens eps schlechter.
                assert!(c.2 <= b.2 && c.2 >= b.2 - eps - 1e-12, "Spiel {gi}: Q im Band");
                if eps == 0.0 {
                    assert_eq!(c.2, b.2);
                } else {
                    let min_opp = surv.iter().filter(|x| x.2 <= b.2).filter_map(|x| x.3).fold(f64::INFINITY, f64::min);
                    assert_eq!(c.3, Some(min_opp), "Spiel {gi}: wenigste Gegnerpunkte");
                }
                checked += 1;
            }
            // Ohne aggr_eps (Blend-Modus mit w = 0): keine Wurzelwahl.
            let blend = SearchConfig { aggr_w: Some(0.0), aggr_lambda: Some(0.0), aggr_player: Some(s), aggr_eps: None, ..base };
            let mut r3 = StdRng::seed_from_u64(gi);
            let out = net_drafting_policy_with_own_gap(
                &net, &state, &actions, 64, crate::net_mcts::DEFAULT_C_PUCT, &mut r3, false, false, 0, None, &blend,
            );
            assert!(out.7.is_none());
        }
        assert!(checked >= 6, "zu wenige Stichproben ({checked})");
    }

    /// Modus B in der Partie: `aggr_opp_drop_pts`/`aggr_switched` nur auf
    /// Drafting-Records der Stoerer-Seite mit echter Suche, `own_q_gap <= eps`
    /// dort per Konstruktion, `aggr_side` auf jedem Record; reproduzierbar.
    #[test]
    fn disruptor_fields_only_on_aggressor_records() {
        let net = champion_net();
        let seed = 2027u64;
        let side = aggr_side_for(seed, None);
        let records = play(&net, seed, None, Some(PARAMS_B));
        assert_eq!(records.last().unwrap()["completed"], json!(true));
        let (mut picks, mut switched) = (0usize, 0usize);
        for r in &records {
            assert_eq!(r["aggr_side"], json!(side));
            if let Some(d) = r.get("aggr_opp_drop_pts") {
                picks += 1;
                assert_eq!(r["player"], json!(side), "nur die Stoerer-Seite");
                assert!(r.get("root_q").is_some(), "nur bei echter Suche");
                assert!(d.as_f64().unwrap() >= 0.0);
                let sw = r["aggr_switched"].as_bool().expect("aggr_switched neben aggr_opp_drop_pts");
                switched += usize::from(sw);
                if !sw {
                    assert_eq!(d.as_f64().unwrap(), 0.0, "ohne Wechsel kein Abstand");
                }
                // par.5c2: `own_q_gap` misst gegen den Q-Bestzug, die Wahl aber gegen den
                // Bezugszug der Bestands-Wahl -- `<= eps` gilt deshalb NICHT mehr per
                // Konstruktion; geprueft wird nur, dass das Feld neben der Wahl steht.
                assert!(r["own_q_gap"].as_f64().is_some(), "own_q_gap neben der Wurzelwahl");
            } else {
                assert!(r.get("aggr_switched").is_none());
            }
        }
        assert!(picks >= 10, "eine Partie hat viele echte Stoerer-Suchen, gefunden {picks}");
        eprintln!("[disruptor] Partie {seed}: {picks} Wurzelwahlen, davon {switched} gewechselt");
        assert_eq!(
            serde_json::to_string(&records).unwrap(),
            serde_json::to_string(&play(&net, seed, None, Some(PARAMS_B))).unwrap(),
            "reproduzierbar"
        );
    }

    /// `policy-dice-aggr` (Bauplan 4.9): W und S auf verschiedenen Seiten, beide
    /// Feldsaetze nebeneinander.
    #[test]
    fn dice_and_aggr_sit_on_opposite_sides() {
        let net = champion_net();
        let seed = 4711u64;
        let records = play(&net, seed, Some(16), Some(PARAMS));
        let d = dome_dice_side(seed);
        for r in &records {
            assert_eq!(r["dome_dice_side"], json!(d));
            assert_eq!(r["aggr_side"], json!(1 - d));
            if r.get("own_q_gap").is_some() {
                assert_eq!(r["player"], json!(1 - d));
            }
            if r.get("dice_trigger").is_some() {
                assert_eq!(r["player"], json!(d));
            }
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Stichentscheid der tau-Zugwahl (PREREG_asymmetric_selfplay.md par.5e/par.5e1)
// ═══════════════════════════════════════════════════════════════════════════
#[cfg(test)]
mod tau_tiebreak_tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;
    use std::collections::BTreeMap;

    fn champion_net() -> Net {
        let path = crate::net::test_champion_model_path();
        Net::load_auto(path.to_str().unwrap())
            .unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e}) -- nie leer gruen (Nutzer-Regel)"))
    }

    // ── Seitenknopf MOSAIC_TAU_TIEBREAK_SIDE (par.5e1 Frage 3), ohne Netz ─────

    /// Die Seite ist ein Hash des Partie-Seeds: reproduzierbar, rund 50:50,
    /// eine eigene Muenze (nicht die des Stoerers), und der Testprozess laeuft
    /// ohne Knopf (Bestand).
    #[test]
    fn tiebreak_side_is_balanced_reproducible_and_off_by_default() {
        assert!(!tau_tiebreak_side_enabled(), "Test laeuft ohne MOSAIC_TAU_TIEBREAK_SIDE");
        let n = 10_000u64;
        let (mut side1, mut same_as_aggr) = (0u32, 0u32);
        for i in 0..n {
            let game_seed = 20261740u64.wrapping_add(i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let s = tiebreak_side_for(game_seed);
            assert!(s <= 1);
            assert_eq!(s, tiebreak_side_for(game_seed), "reproduzierbar");
            side1 += s as u32;
            same_as_aggr += u32::from(s == aggr_side_for(game_seed, None));
        }
        assert!((4800..=5200).contains(&side1), "Seite 1 in {side1} von {n}");
        assert!((4700..=5300).contains(&same_as_aggr), "eigene Muenze: {same_as_aggr}");
    }

    /// Zuordnung: AUS ist die Identitaet; AN gibt nur dem Agenten der Seite den
    /// Modus der Basis, Basis und Gegenseite bekommen 0, sonst bleibt jedes Feld.
    #[test]
    fn tiebreak_side_configs_assign_mode_to_one_side_only() {
        use crate::net_mcts::{TAU_TIEBREAK_Q_DEFAULT as OFF, TAU_TIEBREAK_Q_SURVIVORS as M2};
        let base = SearchConfig { tau_tiebreak_q: M2, ..SearchConfig::from_env() };
        let agents = [base, base];
        assert_eq!(tiebreak_side_configs(base, agents, false, None), (base, agents), "AUS: Bestand");
        assert_eq!(tiebreak_side_configs(base, agents, false, Some(1)), (base, agents), "AUS ignoriert die Seite");
        for side in 0..2usize {
            let (b, a) = tiebreak_side_configs(base, agents, true, Some(side));
            assert_eq!(b.tau_tiebreak_q, OFF, "Basis (Startsetzung usw.) ohne Modus");
            assert_eq!(a[side].tau_tiebreak_q, M2, "Seite {side} mit Modus");
            assert_eq!(a[1 - side].tau_tiebreak_q, OFF, "Gegenseite Bestand");
            assert_eq!(SearchConfig { tau_tiebreak_q: M2, ..a[1 - side] }, base, "sonst unveraendert");
            assert_eq!(a[side], base);
        }
        let (b, a) = tiebreak_side_configs(base, agents, true, None);
        assert_eq!((b.tau_tiebreak_q, a[0].tau_tiebreak_q, a[1].tau_tiebreak_q), (OFF, OFF, OFF));
    }

    /// Verbotene Kombinationen des Seitenknopfs; AUS ist immer in Ordnung.
    #[test]
    fn tiebreak_side_conflicts_are_rejected() {
        assert_eq!(tiebreak_side_conflict(false, 0, true, true, true), None, "AUS: nichts zu pruefen");
        assert_eq!(tiebreak_side_conflict(true, 1, false, false, false), None);
        assert_eq!(tiebreak_side_conflict(true, 2, false, false, false), None);
        assert!(tiebreak_side_conflict(true, 0, false, false, false).is_some(), "Modus 0");
        assert!(tiebreak_side_conflict(true, 1, true, false, false).is_some(), "mit Klasse W");
        assert!(tiebreak_side_conflict(true, 1, false, true, false).is_some(), "mit Klasse S");
        assert!(tiebreak_side_conflict(true, 2, false, false, true).is_some(), "mit Ausflug");
    }

    /// Erzeugungs-Sims (models/v35.recipe.json `sims`).
    const SIMS: u32 = 100;
    /// Partie-Seeds 4711..=4730 (par.5e1: 20 Partien).
    const GAME_SEEDS: std::ops::RangeInclusive<u64> = 4711..=4730;
    /// Such-Seed der Analysesuche je Zustand (par.5e1).
    const SEARCH_SEED: u64 = 7;

    /// Eine Netz-Self-Play-Partie in Erzeugungsbedingungen (Root-Noise, nicht
    /// deterministisch, `SearchConfig::from_env()`), OHNE Wuerfel und ohne
    /// Stoerer. Labels (rtv) aus: sie aendern keine Stellung, nur Kosten.
    fn play_generation_game(net: &Net, seed: u64) -> Vec<Value> {
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let (records, _x, _d) = play_net_self_play_game_with_dice(
            net,
            SIMS,
            crate::net_mcts::DEFAULT_C_PUCT,
            ids,
            ["Netz".to_string(), "Netz".to_string()],
            (seed % 2) as usize,
            "tie_report",
            &mut rng,
            true,
            false,
            false,
            None,
            None,
            0,
            seed,
            None,
            SearchConfig::from_env(),
            false,
            None,
            DOME_DICE_LAST_ROUND_DEFAULT,
            None,
            None, // opponent (par.7): Bestand
        );
        records
    }

    /// Ergebnis der Analysesuche an EINEM Entscheid.
    struct TieOutcome {
        round: u32,
        /// Einzelbaum-Statistik vorhanden (sonst Runde-5-Loeser, Wald oder
        /// leere Suche: dann zaehlen (a)-(c) nicht).
        tree: bool,
        /// (a) mindestens zwei Wurzelkinder auf der maximalen Besuchszahl.
        tie_at_max: bool,
        /// (b) Bestand (`argmax_index`) != Modus 1 (Besuche, dann Q).
        differs_mode1: bool,
        /// (c) Bestand != Modus 2 (hoechstes Q unter den Ueberlebenden).
        differs_mode2: bool,
        /// (c) Q(Modus 2) - Q(Bestand), Gewinnwahrscheinlichkeit, nur bei Abweichung.
        q_gain_mode2: Option<f64>,
        /// Modus 2 haette mangels Ueberlebender auf Modus 1 zurueckgegriffen.
        no_survivors: bool,
    }

    /// Analysesuche @SIMS mit Such-Seed 7 an einem Drafting-Record. `None`, wenn
    /// der Record nicht zur Grundmenge gehoert (kein `root_q` oder <= 1 Aktion).
    fn analyze_record(net: &Net, ext: bool, r: &Value) -> Option<TieOutcome> {
        let n_actions = r.get("valid_actions").and_then(Value::as_array).map(|v| v.len()).unwrap_or(0);
        if r.get("root_q").is_none() || n_actions <= 1 {
            return None;
        }
        let mut state_rng = StdRng::seed_from_u64(1);
        let mut st = crate::serialize::json_to_state(&r["state"], &mut state_rng).expect("Record-Zustand");
        st.extended_action_nodes = [ext, ext];
        assert_eq!(st.phase, Phase::Drafting, "Records mit root_q sind Drafting-Entscheide");
        // Modus 2 als Schalter fuer das AUSLESEN der Halving-Ueberlebenden: die
        // Suche selbst liest `tau_tiebreak_q` nicht (net_mcts.rs
        // `net_root_child_stats_policy_prior_and_own`).
        let cfg = SearchConfig {
            tau_tiebreak_q: crate::net_mcts::TAU_TIEBREAK_Q_SURVIVORS,
            ..SearchConfig::from_env()
        };
        let sims = net_effective_sims(crate::net_mcts::round_adjusted_base_sims(&st, SIMS, &cfg), n_actions);
        let mut search_rng = StdRng::seed_from_u64(SEARCH_SEED);
        let (stats, _policy, _root_q, _child_q, _prior, own) = crate::net_mcts::net_root_child_stats_policy_prior_and_own(
            net,
            &st,
            sims,
            crate::net_mcts::DEFAULT_C_PUCT,
            true,
            &mut search_rng,
            &cfg,
        );
        let total: u64 = stats.iter().map(|(_, v, _)| u64::from(*v)).sum();
        let mut out = TieOutcome {
            round: st.round_number,
            tree: false,
            tie_at_max: false,
            differs_mode1: false,
            differs_mode2: false,
            q_gain_mode2: None,
            no_survivors: false,
        };
        let Some(own) = own.filter(|_| !stats.is_empty() && total > 0) else {
            return Some(out);
        };
        out.tree = true;
        let max_v = stats.iter().map(|(_, v, _)| *v).max().unwrap_or(0);
        out.tie_at_max = stats.iter().filter(|(_, v, _)| *v == max_v).count() >= 2;
        // Genau die drei Zugwahlen des tau-Zweigs (Bestand, Modus 1, Modus 2).
        let weights: Vec<f64> = stats.iter().map(|(_, v, _)| *v as f64).collect();
        let base = argmax_index(&weights);
        let mode1 = tau_tiebreak_index(&stats, Some(&own), crate::net_mcts::TAU_TIEBREAK_Q_VISITS_THEN_Q);
        let mode2 = tau_tiebreak_index(&stats, Some(&own), crate::net_mcts::TAU_TIEBREAK_Q_SURVIVORS);
        out.no_survivors = survivor_best_q_index(&stats, Some(&own)).is_none();
        out.differs_mode1 = mode1 != base;
        out.differs_mode2 = mode2 != base;
        if out.differs_mode2 {
            let q_of = |a: &Action| own.children.iter().find(|c| c.0 == *a).map(|c| c.2);
            if let (Some(q2), Some(qb)) = (q_of(&stats[mode2].0), q_of(&stats[base].0)) {
                out.q_gain_mode2 = Some(q2 - qb);
            }
        }
        Some(out)
    }

    /// Eine `[tie_report]`-Zeile ueber eine Teilmenge der Entscheide.
    fn report_tie_line(label: &str, rows: &[&TieOutcome]) {
        let n = rows.len();
        let tree: Vec<&&TieOutcome> = rows.iter().filter(|o| o.tree).collect();
        let n_tree = tree.len();
        let share = |k: usize| if n_tree > 0 { k as f64 / n_tree as f64 } else { f64::NAN };
        let a = tree.iter().filter(|o| o.tie_at_max).count();
        let b = tree.iter().filter(|o| o.differs_mode1).count();
        let c = tree.iter().filter(|o| o.differs_mode2).count();
        let no_surv = tree.iter().filter(|o| o.no_survivors).count();
        let mut gains: Vec<f64> = tree.iter().filter_map(|o| o.q_gain_mode2).collect();
        gains.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
        let mean = if gains.is_empty() { f64::NAN } else { gains.iter().sum::<f64>() / gains.len() as f64 };
        let median = match gains.len() {
            0 => f64::NAN,
            k if k % 2 == 1 => gains[k / 2],
            k => (gains[k / 2 - 1] + gains[k / 2]) / 2.0,
        };
        eprintln!(
            "[tie_report] {label}: n={n} Entscheide (Grundmenge: Drafting-Records mit root_q und > 1 Aktion), \
             davon mit Einzelbaum n_baum={n_tree} (Nenner der Anteile), ohne Baum {} | \
             (a) Gleichstand auf max. Besuchen {a}/{n_tree} = {:.4} | \
             (b) Bestand != Besuche-dann-Q {b}/{n_tree} = {:.4} | \
             (c) Bestand != hoechstes Q der Ueberlebenden {c}/{n_tree} = {:.4}, \
             Q-Differenz (Gewinnwahrscheinlichkeit) mittel {mean:.4} median {median:.4} (n={}) | \
             ohne Ueberlebende {no_surv}",
            n - n_tree,
            share(a),
            share(b),
            share(c),
            gains.len()
        );
    }

    /// Messbericht par.5e1 Frage 1 (kein Gate, nur auf Anweisung): wie oft
    /// liegen die Wurzelkinder der Erzeugung bei den Besuchen gleichauf, und wie
    /// oft weicht die Bestands-Zugwahl des tau-Zweigs (`argmax_index`, erster
    /// Eintrag) von "Besuche, dann Q" (Modus 1) bzw. "hoechstes Q unter den
    /// Halving-Ueberlebenden" (Modus 2) ab? 20 Partien des Champions (Seeds
    /// 4711..=4730, 100 Sims, Root-Noise, `SearchConfig::from_env()`, ohne
    /// Wuerfel), je Drafting-Entscheid mit `root_q` und > 1 Aktion EINE Suche
    /// @100 mit Such-Seed 7 und Root-Noise. Je Runde und als Summe.
    ///
    /// Erzeugungsnaehe haengt an der Umgebung: die Kette setzt die Env-Knoepfe
    /// des Rezepts (`MOSAIC_TAU_ARGMAX_FROM_MOVE=1` usw.). `r5_net_sims` hat
    /// keinen Env-Knopf; Runde 5 sucht hier darum mit 100 statt den 400 der
    /// Erzeugungs-Spec. Der Test schlaegt nicht fehl, er berichtet.
    /// `cargo test --release --lib tie_frequency_report -- --ignored --nocapture`
    #[test]
    #[ignore = "Messbericht par.5e1 Frage 1, nur auf Anweisung"]
    fn tie_frequency_report() {
        let t0 = std::time::Instant::now();
        let net = champion_net();
        let ext = crate::net_mcts::net_supports_extended_action_nodes(&net);
        eprintln!(
            "[tie_report] Start: {} Partien, {SIMS} Sims, Such-Seed {SEARCH_SEED}, tau ab Halbzug {:?}, Netz {:?}",
            GAME_SEEDS.count(),
            crate::net_mcts::tau_argmax_from_move(),
            crate::net::test_champion_model_path()
        );
        let games: Vec<(u64, Vec<Value>)> = GAME_SEEDS
            .into_par_iter()
            .map(|seed| {
                let records = play_generation_game(&net, seed);
                eprintln!(
                    "[tie_report] Partie {seed} fertig: {} Records, {:.0} s seit Start",
                    records.len(),
                    t0.elapsed().as_secs_f64()
                );
                (seed, records)
            })
            .collect();
        let t_games = t0.elapsed().as_secs_f64();
        let records: Vec<&Value> = games.iter().flat_map(|(_, rs)| rs.iter()).collect();
        let done = AtomicU64::new(0);
        let outcomes: Vec<TieOutcome> = records
            .par_iter()
            .filter_map(|r| {
                let out = analyze_record(&net, ext, r);
                if out.is_some() {
                    let k = done.fetch_add(1, Ordering::Relaxed) + 1;
                    if k % 100 == 0 {
                        eprintln!("[tie_report] {k} Entscheide analysiert, {:.0} s seit Start", t0.elapsed().as_secs_f64());
                    }
                }
                out
            })
            .collect();
        let mut by_round: BTreeMap<u32, Vec<&TieOutcome>> = BTreeMap::new();
        for o in &outcomes {
            by_round.entry(o.round).or_default().push(o);
        }
        for (round, rows) in &by_round {
            report_tie_line(&format!("Runde {round}"), rows);
        }
        let all: Vec<&TieOutcome> = outcomes.iter().collect();
        report_tie_line("SUMME", &all);
        eprintln!(
            "[tie_report] laufzeit: wanduhr_s={:.1} (Partien {t_games:.1}), threads={}, Partien={}, s_je_partie={:.1}",
            t0.elapsed().as_secs_f64(),
            rayon::current_num_threads(),
            games.len(),
            t_games / games.len().max(1) as f64
        );
    }
}

// ── Exploiter-Gegner: zwei Netze je Partie (PREREG_asymmetric_selfplay.md par.7) ──
#[cfg(test)]
mod opponent_net_tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn load(path: std::path::PathBuf) -> Net {
        Net::load_auto(path.to_str().unwrap())
            .unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e}) -- nie leer gruen (Nutzer-Regel)"))
    }

    fn champion_net() -> Net {
        load(crate::net::test_champion_model_path())
    }

    fn test_net() -> Net {
        load(crate::net::test_model_path("engine_test.onnx"))
    }

    /// `PREREG_entity_search_generations.md` par.4d Arm R2 am echten
    /// Arena-Einstieg: mit `node_kind_net_sims` und Basis 16 sucht die Seite an
    /// einem Hauptentscheid (Rundenstart 1-4) und an einem Rotationsknoten genau
    /// so wie ohne Feld mit Basis = Wert der Knotenart (gleiche Wahl, gleicher
    /// RNG-Stand danach). Der Beleg-Zaehler traegt je Suche Knotenart, Budget
    /// und die gelaufenen Simulationen ein, und die gelaufenen sind das Budget.
    #[test]
    fn node_kind_net_sims_reach_the_arena_search_and_are_counted() {
        use crate::net_mcts::{node_kind_of, take_node_sims_diag, NodeKind, NodeKindSims};
        use crate::round_transition::drive_to_round_start;
        let net = test_net();
        let plain = SearchConfig::from_env();
        assert_eq!(plain.node_kind_net_sims, None, "Testaufbau: Bestand ohne Feld");
        let per_kind = NodeKindSims { main: 24, rotation: 6, moon_order: 7, stack_sub: 9, slot_only: 11 };
        let with = SearchConfig { node_kind_net_sims: Some(per_kind), ..plain };
        let mut states = Vec::new();
        for r in 2..=4 {
            let st = drive_to_round_start(5, r);
            // Rotationsknoten: eine Kuppel-Slotwahl anwenden, danach ist nur die
            // Rotation offen.
            let slot = drafting_actions(&st).into_iter().find(|a| matches!(a, Action::ChooseDomeSlot(_)));
            if let Some(a) = slot {
                let mut g = crate::game::Game { state: st.clone() };
                g.apply_drafting(&a).expect("legale Slotwahl");
                states.push(g.state);
            }
            states.push(st);
        }
        let mut kinds_seen = std::collections::HashSet::new();
        for st in &states {
            let actions = drafting_actions(st);
            if actions.len() <= 1 {
                continue;
            }
            let kind = node_kind_of(&actions);
            kinds_seen.insert(kind);
            let run = |sims: u32, cfg: &SearchConfig| {
                let mut rng = StdRng::seed_from_u64(77);
                let a = net_arena_choose_action(&net, st, &actions, &mut rng, sims, 1.5, false, cfg);
                (a, (0..4).map(|_| rng.next_u64()).collect::<Vec<u64>>())
            };
            let _ = take_node_sims_diag();
            let got = run(16, &with);
            let diag = take_node_sims_diag();
            assert_eq!(got, run(per_kind.get(kind), &plain), "{kind:?}: Arena-Suche bekam nicht den Wert der Knotenart");
            let p = st.current_player;
            let cell = diag[p].cells[st.round_number as usize - 1][kind.index()];
            assert!(diag[p].configured, "Seite mit Feld muss als cfg markiert sein");
            assert_eq!(cell.searches, 1, "{kind:?}: genau eine Suche gezaehlt");
            assert_eq!(cell.budget, u64::from(per_kind.get(kind)), "{kind:?}: Budget");
            assert_eq!(cell.executed, cell.budget, "{kind:?}: gelaufene Simulationen = Budget");
        }
        assert!(kinds_seen.contains(&NodeKind::Main) && kinds_seen.contains(&NodeKind::Rotation),
            "Testaufbau: Haupt- und Rotationsknoten noetig ({kinds_seen:?})");
    }

    /// `PREREG_entity_search_generations.md` par.4d (Ast R) am echten
    /// Arena-Einstieg (`net_arena_choose_action`, auch Referee): mit
    /// `round_net_sims` und Basis 16 sucht die Seite in Runde r genau so wie
    /// ohne Feld mit Basis = Rundenwert (gleiche Wahl, gleicher RNG-Stand
    /// danach); ohne Feld ist der Lauf mit sich selbst bitgleich (Bestand).
    /// Am Self-Play-Einstieg (`NetSelfPlayAgent::decide`) ebenso, dort mit
    /// sichtbarer Wirkung auf Policy-Ziel und root_q. Die Startsetzungs-Suche
    /// bekommt den Wert von Runde 1.
    #[test]
    fn round_net_sims_reach_the_arena_search_per_round() {
        use crate::round_transition::drive_to_round_start;
        let net = test_net();
        let plain = SearchConfig::from_env();
        assert_eq!(plain.round_net_sims, None, "Testaufbau: Bestand ohne Feld");
        let per_round = [8u32, 12, 24, 20];
        let with = SearchConfig { round_net_sims: Some(per_round), ..plain };
        let r1 = {
            let mut rng = StdRng::seed_from_u64(5);
            let mut s = crate::state::setup_new_game(["A".into(), "B".into()], 0, &mut rng);
            s.scoring_tile_ids = sample_valid_scoring_ids(3, &mut rng);
            for p in s.players.iter_mut() {
                p.start_tile_pending = false;
            }
            s
        };
        let mut states = vec![r1];
        states.extend((2..=4).map(|r| drive_to_round_start(5, r)));
        let mut differs_from_base = 0;
        for st in &states {
            let r = st.round_number as usize;
            let actions = drafting_actions(st);
            assert!(actions.len() > 1, "Testaufbau: Runde {r} braucht eine echte Entscheidung");
            let run = |sims: u32, cfg: &SearchConfig| {
                let mut rng = StdRng::seed_from_u64(77);
                let a = net_arena_choose_action(&net, st, &actions, &mut rng, sims, 1.5, false, cfg);
                (a, (0..4).map(|_| rng.next_u64()).collect::<Vec<u64>>())
            };
            assert_eq!(run(16, &plain), run(16, &plain), "Runde {r}: ohne Feld nicht deterministisch");
            assert_eq!(run(16, &with), run(per_round[r - 1], &plain), "Runde {r}: Arena-Suche bekam nicht den Rundenwert");
            // Self-Play-Einstieg: Policy-Ziel und root_q haengen an den Besuchen,
            // damit ist dort sichtbar, DASS die Sims-Zahl sich aendert.
            let decide = |sims: u32, cfg: &SearchConfig| {
                let agent = NetSelfPlayAgent {
                    net: &net,
                    base_sims: sims,
                    c_puct: 1.5,
                    add_root_noise: false,
                    deterministic: true,
                    pcr_full_prob: None,
                    pcr_cheap_sims: 0,
                    vorzug: false, // konvention-ok: Bestandsfeld von NetSelfPlayAgent, nicht neu benannt
                    search_config: *cfg,
                    tau_argmax_override: None,
                };
                let mut rng = StdRng::seed_from_u64(77);
                let d = agent.decide(st, &actions, &mut rng, 1);
                (d.chosen, d.policy, d.root_q)
            };
            let base = decide(16, &plain);
            let got = decide(16, &with);
            assert_eq!(got, decide(per_round[r - 1], &plain), "Runde {r}: Self-Play-Suche bekam nicht den Rundenwert");
            differs_from_base += usize::from(got != base);
        }
        assert!(differs_from_base > 0, "kein Rundenwert hat die Suche veraendert -- Test waere leer gruen");

        // Startsetzung: Wert von Runde 1, Besuchssumme wie ohne Feld mit Basis 8.
        // Aufbau wie net_mcts.rs `start_placement_search_ignores_aggr_blend`
        // (Champion-Netz, Game::start); mit dem kleinen Testnetz bleiben alle
        // Besuche 0 und der Vergleich waere leer.
        let champion = champion_net();
        let mut rng = StdRng::seed_from_u64(5);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let st0 = crate::game::Game::start(["A".into(), "B".into()], 0, ids, &mut rng).state;
        let start_for = |pi: usize, sims: u32, cfg: &SearchConfig| {
            let mut rng = StdRng::seed_from_u64(3);
            crate::net_mcts::search_start_placement(&champion, &st0, pi, sims, false, &mut rng, cfg)
        };
        // Die Seite, deren Setzung die Suche wirklich expandiert (Besuche > 0).
        let pi = (0..2)
            .find(|&p| start_for(p, 32, &plain).is_some_and(|s| s.total_visits() > 0))
            .expect("Testaufbau: keine Seite mit expandierender Startsuche");
        let start = |sims: u32, cfg: &SearchConfig| start_for(pi, sims, cfg).expect("Startsuche");
        // Vergleich ueber die ganze Kandidatenliste (Prior, Besuche, Q, Wahl).
        let a = format!("{:?}", start(32, &with));
        assert_eq!(a, format!("{:?}", start(per_round[0], &plain)), "Startsetzung bekam nicht den Wert von Runde 1");
        assert_ne!(a, format!("{:?}", start(32, &plain)), "Basis 32 muss anders suchen -- sonst leer gruen");
    }

    /// Eine Partie mit kleinem Budget, deterministisch, ohne Wurzelrauschen,
    /// Label-Strom AN (wie im Rezept, `label_rng_split`).
    fn play(primary: &Net, opponent: Option<(&Net, usize, RecordSides)>, seed: u64) -> Vec<Value> {
        set_label_rng_split_for_test(Some(true));
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let (records, _x, _d) = play_net_self_play_game_with_dice(
            primary, 8, crate::net_mcts::DEFAULT_C_PUCT, ids, ["Netz".to_string(), "Netz".to_string()],
            (seed % 2) as usize, "opp_test", &mut rng, false, true, false, None, None, 0, seed, None,
            SearchConfig::from_env(), false, None, DOME_DICE_LAST_ROUND_DEFAULT, None,
            opponent.map(|(net, side, record_sides)| OpponentConfig { net, side, record_sides, sims: 8 }),
        );
        set_label_rng_split_for_test(None);
        assert!(!records.is_empty(), "Partie ohne Records");
        records
    }

    fn strip(records: &[Value]) -> Vec<Value> {
        records
            .iter()
            .map(|r| {
                let mut r = r.clone();
                if let Some(m) = r.as_object_mut() {
                    m.remove("opponent_side");
                    m.remove("net_label");
                }
                r
            })
            .collect()
    }

    fn player_of(r: &Value) -> usize {
        r["player"].as_u64().expect("player") as usize
    }

    // ── ohne Netz ──────────────────────────────────────────────────────────

    #[test]
    fn record_sides_parser_and_defaults() {
        assert_eq!(parse_record_sides("both"), Some(RecordSides::Both));
        assert_eq!(parse_record_sides(" primary "), Some(RecordSides::Primary));
        assert_eq!(parse_record_sides("opponent"), Some(RecordSides::Opponent));
        assert_eq!(parse_record_sides(""), Some(RecordSides::Both));
        assert_eq!(parse_record_sides("Opponent"), None);
        assert_eq!(parse_record_sides("e"), None);
        for s in [RecordSides::Both, RecordSides::Primary, RecordSides::Opponent] {
            assert_eq!(parse_record_sides(s.as_str()), Some(s));
        }
        assert_eq!(record_sides(), Ok(RecordSides::Both), "Test laeuft ohne MOSAIC_RECORD_SIDES");
        assert_eq!(opponent_model_path(), None, "Test laeuft ohne MOSAIC_OPPONENT_MODEL");
    }

    /// Seite 50:50, 2x2-Tafel mit dem Startspieler (Ableitung wie in
    /// `run_net_self_play`), reproduzierbar, eine eigene Muenze.
    #[test]
    fn opponent_side_is_balanced_and_reproducible() {
        let n = 10_000u64;
        let mut table = [[0u32; 2]; 2];
        let mut same_as_tiebreak = 0u32;
        for i in 0..n {
            let game_seed = 12345u64.wrapping_add(i.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            let mut rng = StdRng::seed_from_u64(game_seed);
            let _ids = sample_valid_scoring_ids(3, &mut rng);
            let first = rng.random_range(0..2usize);
            let s = opponent_side_for(game_seed);
            table[s][first] += 1;
            same_as_tiebreak += u32::from(s == tiebreak_side_for(game_seed));
        }
        let side0 = table[0][0] + table[0][1];
        assert!((4800..=5200).contains(&side0), "Seite 0 in {side0} von {n}");
        for row in table {
            for cell in row {
                assert!((2350..=2650).contains(&cell), "2x2-Tafel Seite x Startspieler unbalanciert: {table:?}");
            }
        }
        assert!((4800..=5200).contains(&same_as_tiebreak), "keine eigene Muenze: {same_as_tiebreak}");
        assert_eq!(opponent_side_for(77), opponent_side_for(77));
    }

    #[test]
    fn side_assign_and_labels() {
        assert_eq!(side_assign(1, None), [1, 1]);
        assert_eq!(side_assign(1, Some((0, 2))), [2, 1]);
        assert_eq!(side_assign(1, Some((1, 2))), [1, 2]);
        assert_eq!(net_label_for(1, 1), "opponent");
        assert_eq!(net_label_for(0, 1), "primary");
        for side in 0..2 {
            for player in 0..2 {
                assert!(record_keep(player, side, RecordSides::Both));
                assert_eq!(record_keep(player, side, RecordSides::Opponent), player == side);
                assert_eq!(record_keep(player, side, RecordSides::Primary), player != side);
            }
        }
    }

    #[test]
    fn filter_record_sides_keeps_exactly_one_side() {
        let recs: Vec<Value> = (0..6).map(|i| json!({ "player": i % 2, "i": i })).collect();
        let opp = filter_record_sides(recs.clone(), 1, RecordSides::Opponent);
        let prim = filter_record_sides(recs.clone(), 1, RecordSides::Primary);
        assert_eq!(opp.iter().map(|r| r["i"].as_u64().unwrap()).collect::<Vec<_>>(), vec![1, 3, 5]);
        assert_eq!(prim.iter().map(|r| r["i"].as_u64().unwrap()).collect::<Vec<_>>(), vec![0, 2, 4]);
        assert_eq!(filter_record_sides(recs.clone(), 1, RecordSides::Both), recs);
    }

    #[test]
    #[should_panic(expected = "Record ohne `player`")]
    fn filter_record_sides_panics_without_player() {
        let _ = filter_record_sides(vec![json!({ "x": 1 })], 0, RecordSides::Opponent);
    }

    #[test]
    fn opponent_conflicts_are_rejected() {
        let b = RecordSides::Both;
        assert_eq!(opponent_conflict(false, b, false, true, true, true, true, true), None, "AUS: Bestand, nichts geprueft");
        assert!(opponent_conflict(false, RecordSides::Opponent, false, false, false, false, false, false).is_some());
        assert!(opponent_conflict(false, RecordSides::Primary, false, false, false, false, false, false).is_some());
        assert!(opponent_conflict(false, b, true, false, false, false, false, false).unwrap().contains("OPPONENT_SIMS"));
        assert_eq!(opponent_conflict(true, b, false, false, false, false, false, false), None);
        assert_eq!(opponent_conflict(true, b, true, false, false, false, false, false), None);
        assert_eq!(opponent_conflict(true, RecordSides::Opponent, false, false, false, false, false, false), None);
        assert!(opponent_conflict(true, b, false, true, false, false, false, false).unwrap().contains("DOME_DICE"));
        assert!(opponent_conflict(true, b, false, false, true, false, false, false).is_some());
        assert!(opponent_conflict(true, b, false, false, false, true, false, false).is_some());
        assert!(opponent_conflict(true, b, false, false, false, false, true, false).unwrap().contains("EXCURSION"));
        assert!(opponent_conflict(true, b, false, false, false, false, false, true).unwrap().contains("rtv"));
    }

    // ── par.7c: Sims der Gegner-Seite ──────────────────────────────────────

    #[test]
    fn opponent_sims_parser_default_and_side_assignment() {
        assert_eq!(parse_opponent_sims(""), Ok(None));
        assert_eq!(parse_opponent_sims(" 200 "), Ok(Some(200)));
        assert!(parse_opponent_sims("0").is_err());
        assert!(parse_opponent_sims("-5").is_err());
        assert!(parse_opponent_sims("2.5").is_err());
        assert!(parse_opponent_sims("x").is_err());
        assert_eq!(opponent_sims(), Ok(None), "Test laeuft ohne MOSAIC_OPPONENT_SIMS");
        assert_eq!(side_sims(100, None), [100, 100], "Bestand");
        assert_eq!(side_sims(100, Some((0, 200))), [200, 100]);
        assert_eq!(side_sims(100, Some((1, 200))), [100, 200], "G-Seite behaelt --sims");
    }

    fn play_with_sims(primary: &Net, base_sims: u32, opponent: &Net, side: usize, opp_sims: u32, seed: u64) -> Vec<Value> {
        set_label_rng_split_for_test(Some(true));
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let (records, _x, _d) = play_net_self_play_game_with_dice(
            primary, base_sims, crate::net_mcts::DEFAULT_C_PUCT, ids, ["Netz".to_string(), "Netz".to_string()],
            (seed % 2) as usize, "opp_test", &mut rng, false, true, false, None, None, 0, seed, None,
            SearchConfig::from_env(), false, None, DOME_DICE_LAST_ROUND_DEFAULT, None,
            Some(OpponentConfig { net: opponent, side, record_sides: RecordSides::Both, sims: opp_sims }),
        );
        set_label_rng_split_for_test(None);
        records
    }

    /// (1) Gegner-Sims = `--sims` ist byte-gleich zur Partie ohne eigenen Wert
    /// (Default). (2) Rollentausch bei gleichen Gewichten: Seite s mit 16 Sims
    /// (Gegner) und die andere mit 8 (`--sims`) ergibt dieselbe Partie wie
    /// `--sims` 16 mit dem Gegner auf Seite 1-s bei 8 -- das gilt nur, wenn
    /// GENAU die Gegner-Seite die eigenen Sims bekommt (Drafting UND
    /// Startsetzung). (3) Die Sims wirken ueberhaupt (16 statt 8 aendert die Partie).
    #[test]
    fn opponent_sims_apply_to_the_opponent_side_only() {
        let a = champion_net();
        let b = champion_net();
        let seed = 41u64;
        for side in 0..2 {
            let base = play(&a, Some((&b, side, RecordSides::Both)), seed);
            assert_eq!(play_with_sims(&a, 8, &b, side, 8, seed), base, "Seite {side}: Default muss byte-gleich sein");
            let deeper = play_with_sims(&a, 8, &b, side, 16, seed);
            let swapped = play_with_sims(&b, 16, &a, 1 - side, 8, seed);
            assert_eq!(strip(&deeper), strip(&swapped), "Seite {side}: Sims sitzen nicht auf der Gegner-Seite");
            assert_ne!(strip(&deeper), strip(&base), "Seite {side}: 16 Sims auf der Gegner-Seite ohne Wirkung");
        }
    }

    // ── mit Netz ───────────────────────────────────────────────────────────

    /// N1: Gegner = zweites Laden DESSELBEN Netzes -> die Partie ist byte-gleich
    /// zum Bestand bis auf die zwei Stempelfelder (Seite per Hash, Gegner-Label
    /// aus demselben abgeleiteten Strom). Felder auf jedem Record, `net_label`
    /// passt zu `player`.
    #[test]
    fn same_weights_reproduce_the_baseline() {
        let net = champion_net();
        let twin = champion_net();
        for seed in [11u64, 12] {
            let base = play(&net, None, seed);
            assert!(base.iter().all(|r| r.get("opponent_side").is_none() && r.get("net_label").is_none()),
                "Bestand ohne Felder");
            for side in 0..2 {
                let with = play(&net, Some((&twin, side, RecordSides::Both)), seed);
                assert_eq!(strip(&with), base, "Seed {seed}, Seite {side}: Partie weicht vom Bestand ab");
                for r in &with {
                    assert_eq!(r["opponent_side"], json!(side));
                    assert_eq!(r["net_label"], json!(net_label_for(player_of(r), side)));
                }
            }
        }
    }

    /// N2: Rollentausch mit zwei VERSCHIEDENEN Netzen. Partie(primaer A, Gegner B
    /// auf Seite s) und Partie(primaer B, Gegner A auf Seite 1-s) lassen jeden
    /// Spieler mit demselben Netz spielen; sie muessen bis auf `net_label` gleich
    /// sein. Nimmt irgendeine Netzstelle (Bauplan 2b) das Primaernetz statt das
    /// der Seite, laufen die Partien auseinander.
    #[test]
    fn role_swap_gives_the_same_game() {
        let a = test_net();
        let b = champion_net();
        for seed in [21u64, 22] {
            let base_a = play(&a, None, seed);
            for s in 0..2 {
                let g1 = play(&a, Some((&b, s, RecordSides::Both)), seed);
                let g2 = play(&b, Some((&a, 1 - s, RecordSides::Both)), seed);
                assert_eq!(strip(&g1), strip(&g2), "Seed {seed}, Seite {s}: Rollentausch aendert die Partie");
                assert_ne!(strip(&g1), base_a, "Seed {seed}: das Gegner-Netz hat nichts bewirkt");
            }
        }
    }

    /// N3: der Seitenfilter liefert genau die Records einer Seite, und beide
    /// Haelften zusammen sind `both`.
    #[test]
    fn record_sides_split_the_both_records() {
        let a = test_net();
        let b = champion_net();
        let seed = 31u64;
        let side = 1usize;
        let both = play(&a, Some((&b, side, RecordSides::Both)), seed);
        let opp = play(&a, Some((&b, side, RecordSides::Opponent)), seed);
        let prim = play(&a, Some((&b, side, RecordSides::Primary)), seed);
        assert!(!opp.is_empty() && !prim.is_empty());
        assert!(opp.iter().all(|r| player_of(r) == side && r["net_label"] == json!("opponent")));
        assert!(prim.iter().all(|r| player_of(r) != side && r["net_label"] == json!("primary")));
        let want_opp: Vec<Value> = both.iter().filter(|r| player_of(r) == side).cloned().collect();
        let want_prim: Vec<Value> = both.iter().filter(|r| player_of(r) != side).cloned().collect();
        assert_eq!(opp, want_opp);
        assert_eq!(prim, want_prim);
    }
}

#[cfg(test)]
mod dagger_teacher_tests {
    //! DAgger-Lehrer (`PREREG_entity_search_generations.md` par.6): Abnahme 1
    //! (Zugfolge mit und ohne Lehrer gleich) und die Form der Lehrer-Ziele.
    //! Abnahme 2 (Stapelzug vor dem Aufhoeren) steht in `stack_stop_tests.rs`.
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn champion_net() -> Net {
        let path = crate::net::test_champion_model_path();
        Net::load_auto(path.to_str().unwrap())
            .unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e}) -- nie leer gruen (Nutzer-Regel)"))
    }

    /// Suchkonfiguration mit gesuchter Startsetzung, damit auch der Start-Record
    /// ein Lehrer-Ziel bekommt.
    fn start_search_config() -> SearchConfig {
        let mut c = SearchConfig::from_env();
        c.start_by_search = 1;
        c
    }

    fn teacher_of(net: &Net, sims: u32) -> TeacherConfig<'_> {
        TeacherConfig {
            net,
            sims,
            search_config: start_search_config(),
            c_puct: crate::net_mcts::DEFAULT_C_PUCT,
            add_root_noise: true,
            deterministic: false,
        }
    }

    /// Eine Partie mit Wurzelrauschen und gesampelter Zugwahl (das Regime der
    /// Erzeugung), Label-Strom AN wie im Rezept.
    fn play(student: &Net, teacher: Option<TeacherConfig<'_>>, seed: u64) -> Vec<Value> {
        set_label_rng_split_for_test(Some(true));
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let (records, _x, _d) = play_net_self_play_game_with_teacher(
            student, 8, crate::net_mcts::DEFAULT_C_PUCT, ids, ["Netz".to_string(), "Netz".to_string()],
            (seed % 2) as usize, "dagger_test", &mut rng, true, false, false, None, None, 0, seed, None,
            start_search_config(), false, None, DOME_DICE_LAST_ROUND_DEFAULT, None, None, teacher,
        );
        set_label_rng_split_for_test(None);
        assert!(!records.is_empty(), "Partie ohne Records");
        records
    }

    const LABEL_FIELDS: [&str; 8] = [
        "policy",
        "root_q",
        "root_win_p",
        "root_child_q",
        "policy_target_valid",
        "fallback_random_action",
        "label_source",
        // par.4c: nur bei MOSAIC_RECORD_PLAYED_ACTION=1 vorhanden, ein Lehrer-Feld.
        "teacher_action",
    ];

    fn strip_labels(records: &[Value]) -> Vec<Value> {
        records
            .iter()
            .map(|r| {
                let mut r = r.clone();
                let m = r.as_object_mut().expect("Record ist ein Objekt");
                for k in LABEL_FIELDS {
                    m.remove(k);
                }
                r
            })
            .collect()
    }

    /// Drafting-Record: Maske ohne Tiling- und Start-Aktionen.
    fn is_drafting_record(r: &Value) -> bool {
        let va = r["valid_actions"].as_array().expect("valid_actions");
        !va.is_empty()
            && va.iter().all(|a| {
                let t = a["type"].as_str().unwrap_or("");
                t != "tiling" && t != "use_chips" && t != "end_tiling" && a.get("is_start").is_none()
            })
    }

    /// Abnahme 1: Lehrer = zweites Laden desselben Netzes mit DOPPELTEN Sims.
    /// Die Partie (Zustaende, Masken, Mondziele, Ergebnis, Bootstrap-Labels) ist
    /// byte-gleich zur Partie ohne Lehrer; nur die Label-Felder unterscheiden
    /// sich, und zwar tatsaechlich (16 statt 8 Sims aendern Ziele).
    #[test]
    fn teacher_does_not_change_the_game() {
        let student = champion_net();
        let teacher_net = champion_net();
        for seed in [51u64, 52] {
            let base = play(&student, None, seed);
            assert!(base.iter().all(|r| r.get("label_source").is_none()), "Bestand ohne label_source");
            let with = play(&student, Some(teacher_of(&teacher_net, 16)), seed);
            assert_eq!(with.len(), base.len(), "Seed {seed}: andere Record-Zahl");
            assert_eq!(strip_labels(&with), strip_labels(&base), "Seed {seed}: Lehrer veraendert die Partie");
            let mut teacher_records = 0usize;
            let mut differing = 0usize;
            for (w, b) in with.iter().zip(base.iter()) {
                let src = w["label_source"].as_str().expect("label_source auf jedem Record");
                if is_drafting_record(w) {
                    assert_eq!(src, "teacher", "Seed {seed}: Drafting-Record ohne Lehrer-Ziel");
                }
                if src == "teacher" {
                    teacher_records += 1;
                    if w["policy"] != b["policy"] {
                        differing += 1;
                    }
                } else {
                    assert_eq!(src, "student");
                    assert_eq!(w["policy"], b["policy"], "Seed {seed}: Schueler-Record mit fremdem Ziel");
                }
            }
            eprintln!(
                "[dagger_test] seed={seed} records={} teacher={teacher_records} policy_differs={differing}",
                with.len()
            );
            assert!(teacher_records > 50, "Seed {seed}: nur {teacher_records} Lehrer-Records");
            assert!(differing > 0, "Seed {seed}: Lehrer mit 16 Sims aendert kein einziges Ziel");
            assert!(
                with.iter().any(|r| r.get("start_by_search").is_some() && r["label_source"] == json!("teacher")),
                "Seed {seed}: gesuchte Startsetzung ohne Lehrer-Ziel"
            );
        }
    }

    /// par.10.15 (`MOSAIC_LABEL_DEFERRED`): vorgemerkte Lehrer-Suchen, NACH der
    /// Partie ausgefuehrt und eingesetzt, ergeben dieselben Records wie die
    /// Suche im Partie-Faden (Drafting und gesuchte Startsetzung).
    #[test]
    fn deferred_teacher_labels_equal_inline_labels() {
        let student = champion_net();
        let teacher_net = champion_net();
        for seed in [53u64, 54] {
            let inline = play(&student, Some(teacher_of(&teacher_net, 16)), seed);
            DEFERRED_TEACHER_JOBS.with(|c| *c.borrow_mut() = Some(Vec::new()));
            let mut deferred = play(&student, Some(teacher_of(&teacher_net, 16)), seed);
            let jobs = DEFERRED_TEACHER_JOBS.with(|c| c.borrow_mut().take()).expect("vorgemerkt");
            assert!(jobs.len() > 50, "Seed {seed}: nur {} vorgemerkte Suchen", jobs.len());
            assert!(jobs.iter().any(|j| matches!(j, TeacherJob::Start { .. })), "Seed {seed}: keine Start-Suche");
            let t = teacher_of(&teacher_net, 16);
            let mut applied = 0usize;
            for rec in deferred.iter_mut() {
                let m = rec.as_object_mut().expect("Record ist ein Objekt");
                if let Some(j) = m.get(TEACHER_JOB_KEY).and_then(|v| v.as_u64()) {
                    set_label_rng_split_for_test(Some(true));
                    let res = resolve_teacher_job(&t, &jobs[j as usize], seed);
                    set_label_rng_split_for_test(None);
                    apply_teacher_resolution(m, res);
                    applied += 1;
                }
            }
            assert_eq!(applied, jobs.len(), "Seed {seed}: Platzhalter und Liste uneinig");
            assert_eq!(deferred, inline, "Seed {seed}: nachgelagerte Lehrer-Labels weichen ab");
        }
    }

    /// Jedes Lehrer-Ziel ist eine Verteilung (Summe 1, nichtnegativ) ueber
    /// Aktionen aus der Maske des Records.
    #[test]
    fn teacher_policies_are_distributions_over_the_record_mask() {
        let student = champion_net();
        let teacher_net = champion_net();
        let records = play(&student, Some(teacher_of(&teacher_net, 16)), 61);
        let mut checked = 0usize;
        for r in records.iter().filter(|r| r["label_source"] == json!("teacher")) {
            let mask: Vec<&Value> = r["valid_actions"].as_array().expect("Maske").iter().collect();
            let pol = r["policy"].as_array().expect("Policy");
            assert!(!pol.is_empty());
            let mut sum = 0.0;
            for e in pol {
                let p = e["prob"].as_f64().expect("prob");
                assert!(p >= 0.0, "negative Wahrscheinlichkeit");
                sum += p;
                assert!(mask.contains(&&e["action"]), "Lehrer-Aktion ausserhalb der Maske: {}", e["action"]);
            }
            assert!((sum - 1.0).abs() < 1e-6, "Summe {sum}");
            checked += 1;
        }
        assert!(checked > 50, "nur {checked}");
    }

    #[test]
    fn teacher_seed_distinguisher_is_unique() {
        let others: [(&str, u64); 13] = [
            ("LABEL_SEED_DISTINGUISHER", LABEL_SEED_DISTINGUISHER),
            ("RETURN_ORDER_SEED_DISTINGUISHER", RETURN_ORDER_SEED_DISTINGUISHER),
            ("RETURN_ORDER_NODE_SEED_DISTINGUISHER", RETURN_ORDER_NODE_SEED_DISTINGUISHER),
            ("DEVIATE_SEED_DISTINGUISHER", DEVIATE_SEED_DISTINGUISHER),
            ("EXCURSION_SEED_DISTINGUISHER", EXCURSION_SEED_DISTINGUISHER),
            ("DOME_DICE_SEED_DISTINGUISHER", DOME_DICE_SEED_DISTINGUISHER),
            ("DOME_DICE_SEARCH_SEED_DISTINGUISHER", DOME_DICE_SEARCH_SEED_DISTINGUISHER),
            ("OPPONENT_SIDE_DISTINGUISHER", OPPONENT_SIDE_DISTINGUISHER),
            ("asym_preference_side", 0xA5A5_A5A5_A5A5_A5A5),
            ("MOON_ORDER_SEARCH_SEED_DISTINGUISHER", crate::net_mcts::MOON_ORDER_SEARCH_SEED_DISTINGUISHER),
            (
                "ROUND_TRANSITION_LEAF_SEED_DISTINGUISHER",
                crate::round_transition::ROUND_TRANSITION_LEAF_SEED_DISTINGUISHER,
            ),
            ("TIE_MIRROR_SEED_DISTINGUISHER", crate::tie_mirror::TIE_MIRROR_SEED_DISTINGUISHER),
            ("py.rs debug", 0xDEB0_6DEB_06DE_B06D),
        ];
        for (name, v) in others {
            assert_ne!(TEACHER_SEED_DISTINGUISHER, v, "Lehrer-Distinguisher kollidiert mit {name}");
        }
    }

    #[test]
    fn teacher_conflicts_and_width_check() {
        assert_eq!(teacher_conflict(false, false, false, true, true, true, true, true), None, "AUS: Bestand");
        assert!(teacher_conflict(false, true, false, false, false, false, false, false).is_some());
        assert!(teacher_conflict(false, false, true, false, false, false, false, false).is_some());
        assert_eq!(teacher_conflict(true, true, true, false, false, false, false, false), None);
        assert!(teacher_conflict(true, false, false, true, false, false, false, false).unwrap().contains("OPPONENT"));
        assert!(teacher_conflict(true, false, false, false, true, false, false, false).is_some());
        assert!(teacher_conflict(true, false, false, false, false, true, false, false).is_some());
        assert!(teacher_conflict(true, false, false, false, false, false, true, false).unwrap().contains("EXCURSION"));
        assert!(teacher_conflict(true, false, false, false, false, false, false, true).unwrap().contains("PCR"));
        assert_eq!(teacher_model_path(), None, "Test laeuft ohne MOSAIC_LABEL_MODEL");
        assert_eq!(teacher_sims(), Ok(None), "Test laeuft ohne MOSAIC_LABEL_SIMS");
        // Breite: der 414er-Champion passt zu sich selbst, nicht zum 406er-Testnetz.
        let champ = champion_net();
        let narrow = Net::load_auto(crate::net::test_model_path("engine_test.onnx").to_str().unwrap())
            .expect("engine_test.onnx -- nie leer gruen");
        assert_eq!(teacher_width_conflict(&champ, &champion_net()), None);
        assert!(teacher_width_conflict(&champ, &narrow).is_some());
        assert!(teacher_width_conflict(&narrow, &champ).is_some());
    }

    // ── par.4c: MOSAIC_RECORD_PLAYED_ACTION (played_action / teacher_action) ──

    /// Beide Felder aus einem Record entfernen (Vergleich gegen Knopf aus).
    fn strip_played_teacher(records: &[Value]) -> Vec<Value> {
        records
            .iter()
            .map(|r| {
                let mut r = r.clone();
                let m = r.as_object_mut().expect("Record ist ein Objekt");
                m.remove("played_action");
                m.remove("teacher_action");
                r
            })
            .collect()
    }

    /// Partie mit gesetztem Test-Override (thread-lokal; `play` laeuft im
    /// Test-Faden, kein Rayon-Pool dazwischen).
    fn play_with_knob(student: &Net, teacher: Option<TeacherConfig<'_>>, seed: u64, on: bool) -> Vec<Value> {
        set_record_played_action_override_for_test(Some(on));
        let records = play(student, teacher, seed);
        set_record_played_action_override_for_test(None);
        records
    }

    /// Knopf AUS: kein Record traegt eines der Felder, und die Record-JSON ist
    /// byte-gleich zu den Knopf-AN-Records nach Entfernen der beiden Felder --
    /// das Mitschreiben aendert weder Zug noch Ziel noch RNG-Verbrauch. Mit und
    /// ohne Lehrer.
    #[test]
    fn record_played_action_off_is_byte_identical_and_on_is_additive() {
        let student = champion_net();
        let teacher_net = champion_net();
        for (seed, with_teacher) in [(71u64, false), (72u64, true)] {
            let t = || if with_teacher { Some(teacher_of(&teacher_net, 16)) } else { None };
            let off = play_with_knob(&student, t(), seed, false);
            let on = play_with_knob(&student, t(), seed, true);
            assert!(
                off.iter().all(|r| r.get("played_action").is_none() && r.get("teacher_action").is_none()),
                "Seed {seed}: Knopf aus, aber Feld vorhanden"
            );
            assert_eq!(on.len(), off.len(), "Seed {seed}: andere Record-Zahl");
            let stripped = strip_played_teacher(&on);
            assert_eq!(
                serde_json::to_string(&stripped).unwrap(),
                serde_json::to_string(&off).unwrap(),
                "Seed {seed}: Knopf an veraendert mehr als die zwei Felder"
            );
            let played = on.iter().filter(|r| r.get("played_action").is_some()).count();
            assert!(played > 50, "Seed {seed}: nur {played} Records mit played_action");
            if with_teacher {
                assert!(
                    on.iter().any(|r| r.get("teacher_action").is_some()),
                    "Seed {seed}: Lehrer an, aber kein teacher_action"
                );
            } else {
                assert!(on.iter().all(|r| r.get("teacher_action").is_none()), "Seed {seed}: teacher_action ohne Lehrer");
            }
        }
    }

    /// Knopf AN: `played_action` steht auf JEDEM Drafting-Record der Schleife
    /// (Maske ohne Tiling-/Start-Aktionen), nie auf Tiling- oder Start-Records,
    /// und ist eine Aktion der Record-Maske; bei nur einer legalen Aktion genau
    /// diese. `teacher_action` steht genau auf den Lehrer-Records mit mehr als
    /// einer legalen Aktion und ist ebenfalls in der Maske.
    ///
    /// GRENZE: ob `played_action` der ANGEWANDTE Zug ist, prueft dieser Test
    /// nur fuer Ein-Aktions-Records; fuer echte Entscheide folgt es aus der
    /// Bauform (berechnet aus `d.chosen` nach Rueckgabe-Streuung und Weg C,
    /// unmittelbar vor dem Apply, in das `d.chosen` hineinbewegt wird).
    #[test]
    fn record_played_action_on_marks_drafting_records_with_mask_actions() {
        let student = champion_net();
        let teacher_net = champion_net();
        let on = play_with_knob(&student, Some(teacher_of(&teacher_net, 16)), 73, true);
        let (mut drafting, mut single, mut teacher_multi) = (0usize, 0usize, 0usize);
        for r in &on {
            let mask = r["valid_actions"].as_array().expect("valid_actions");
            if is_drafting_record(r) && r.get("dice_trigger").is_none() {
                drafting += 1;
                let pa = r.get("played_action").expect("Drafting-Record ohne played_action");
                assert!(mask.contains(pa), "played_action ausserhalb der Maske: {pa}");
                if mask.len() == 1 {
                    single += 1;
                    assert_eq!(pa, &mask[0], "Ein-Aktions-Record: played_action ist nicht die einzige Aktion");
                }
            } else {
                assert!(r.get("played_action").is_none(), "played_action auf Nicht-Drafting-Record");
            }
            let is_teacher = r["label_source"] == json!("teacher");
            if is_teacher && is_drafting_record(r) && mask.len() > 1 {
                teacher_multi += 1;
                let ta = r.get("teacher_action").expect("Lehrer-Record mit Entscheid ohne teacher_action");
                assert!(mask.contains(ta), "teacher_action ausserhalb der Maske: {ta}");
            } else {
                assert!(r.get("teacher_action").is_none(), "teacher_action ohne Lehrer-Entscheid");
            }
        }
        assert!(drafting > 50, "nur {drafting} Drafting-Records");
        assert!(single > 0, "kein Ein-Aktions-Record, Gegenprobe leer");
        assert!(teacher_multi > 50, "nur {teacher_multi} Lehrer-Entscheide");
    }

    /// `teacher_action` ist der Zug, den die Lehrer-Suche gespielt haette: der
    /// erste Rueckgabewert derselben Suche (gleicher Strom aus
    /// `game_seed ^ TEACHER_SEED_DISTINGUISHER` und Halbzug, gleiche Sims), und
    /// die Policy des Labels ist die derselben Suche. Zusaetzlich: Knopf aus ->
    /// `apply_teacher_label` schreibt kein Feld, Knopf an -> genau `chosen`;
    /// derselbe Weg fuer den nachgelagerten Pfad (`apply_teacher_resolution`).
    /// Zustaende aus Records rekonstruiert (`json_to_state`, verdeckter Bestand
    /// neu gemischt) -- fuer den Vergleich gleichgueltig, Label und Referenz
    /// rechnen auf DEMSELBEN Zustand.
    #[test]
    fn teacher_action_is_the_teacher_search_choice() {
        let student = champion_net();
        let teacher_net = champion_net();
        let t = teacher_of(&teacher_net, 16);
        let records = play(&student, None, 74);
        let mut recon_rng = StdRng::seed_from_u64(7);
        let mut checked = 0usize;
        for (i, r) in records.iter().enumerate() {
            if !is_drafting_record(r) || r["valid_actions"].as_array().map_or(0, |v| v.len()) < 2 {
                continue;
            }
            let Ok(state) = crate::serialize::json_to_state(&r["state"], &mut recon_rng) else { continue };
            if state.phase != Phase::Drafting {
                continue;
            }
            let mut st = state.clone();
            st.extended_action_nodes =
                [crate::net_mcts::net_supports_extended_action_nodes(t.net); crate::state::NUM_PLAYERS];
            st.stack_stop_node = [crate::net_mcts::net_supports_stack_stop_node(t.net); crate::state::NUM_PLAYERS];
            let actions = drafting_actions(&st);
            if actions.len() < 2 {
                continue;
            }
            let (game_seed, move_number) = (74u64, (i as u64) + 1);
            let label = teacher_drafting_label(&t, &st, &actions, game_seed, move_number);
            // Referenz: dieselbe Suche, nachgerechnet.
            let mut rng = StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(
                game_seed ^ TEACHER_SEED_DISTINGUISHER,
                move_number,
            ));
            let sims = crate::net_mcts::round_adjusted_base_sims(&st, t.sims, &t.search_config);
            let (ref_chosen, ref_policy, ..) = crate::net_mcts::with_search_diagnostics_isolated(|| {
                net_drafting_policy_with_own_gap(
                    t.net, &st, &actions, sims, t.c_puct, &mut rng, t.add_root_noise, t.deterministic,
                    move_number, None, &t.search_config,
                )
            });
            assert_eq!(label.policy, ref_policy, "Label-Policy stammt nicht aus derselben Suche");
            assert_eq!(
                label.chosen,
                Some(action_to_env_dict(&st, &ref_chosen)),
                "teacher_action ist nicht der Suchzug des Lehrers"
            );
            // Schreiben: Knopf aus -> kein Feld, Knopf an -> genau `chosen`.
            set_record_played_action_override_for_test(Some(false));
            let mut m_off = Map::new();
            apply_teacher_label(&mut m_off, label.clone());
            assert!(m_off.get("teacher_action").is_none(), "Knopf aus, aber teacher_action");
            set_record_played_action_override_for_test(Some(true));
            let mut m_on = Map::new();
            apply_teacher_label(&mut m_on, label.clone());
            assert_eq!(m_on.get("teacher_action"), label.chosen.as_ref());
            // Nachgelagerter Pfad: ueber `apply_teacher_resolution` dasselbe Feld.
            let mut m_def = Map::new();
            m_def.insert(TEACHER_JOB_KEY.into(), json!(0));
            apply_teacher_resolution(&mut m_def, TeacherResolution::Drafting(label.clone()));
            set_record_played_action_override_for_test(None);
            assert_eq!(m_def, m_on, "nachgelagerter Pfad schreibt andere Felder");
            checked += 1;
            if checked >= 5 {
                break;
            }
        }
        assert!(checked >= 3, "nur {checked} rekonstruierbare Drafting-Entscheide");
    }

    /// Ein-Aktions-Entscheid: kein Lehrer-Zug (`chosen` = `None`), auch bei
    /// Knopf an kein `teacher_action`.
    #[test]
    fn teacher_label_without_decision_has_no_chosen() {
        let label = TeacherLabel {
            policy: vec![json!({ "action": { "type": "pass" }, "prob": 1.0 })],
            root_q: None,
            root_win_p: None,
            root_child_q: Vec::new(),
            fallback: false,
            chosen: None,
        };
        set_record_played_action_override_for_test(Some(true));
        let mut m = Map::new();
        apply_teacher_label(&mut m, label);
        set_record_played_action_override_for_test(None);
        assert!(m.get("teacher_action").is_none());
        assert_eq!(m["label_source"], json!("teacher"));
    }
}
