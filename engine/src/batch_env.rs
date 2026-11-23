//! Gebuendelte Umgebung fuer PPO (`evaluations/PREREG_ppo_entity_training.md`
//! par.3 Punkt 1, Stufe P0): N Partien in EINEM Python-Objekt, jede Entscheidung
//! als Aktions-ID aus demselben Raum, gegen den der Policy-Kopf trainiert
//! (`features::action_to_id`, 414 IDs). Ausnahme Tiling-Platzierung: ID aus
//! (Musterreihe, Zielzelle 6x6) per `features::tiling_cell_action_id`,
//! phasenueberladen in den Stein-Bereich (sonst kollidierten die Felder eines
//! Kuppel-Slots, weil `action_to_id` den `space_index` nicht kennt). Ebenso die
//! Stapelplatten-Wahl: ID aus (`pending_index`, Slot) per
//! `features::draw_stack_slot_action_id`, ohne den Deckel von `action_to_id`
//! (dort fallen ab 5 gezogenen Platten die Indizes ab 3 zusammen).
//!
//! STAPELZUG IN ZWEI STUFEN (nur hier, nicht in der Engine): im Zieh-Zustand
//! (`pending_stack_draw` nicht leer, keine Rotation/Rueckgabe/Mond offen) sind
//! nur `DrawStackPeek` (405, falls der Stapel nicht leer ist) und "stop"
//! (`features::DRAW_STACK_STOP_ACTION_ID`, 172) legal; nach "stop"
//! (`GameSlot::stack_stopped`) nur die Stapel-Slot-IDs. "stop" aendert den
//! `GameState` nicht. Grund: die Regel deckt die Vorderseiten erst beim
//! Aufhoeren auf (docs/engine_manual.md Abschnitt 4A); der Zwischenstufen-Block
//! zeigt sie darum erst nach "stop" (`pending_stage.rs`). Bietet die Engine im
//! Zieh-Zustand keine Stapelwahl an (kein freier Slot mit legaler Rotation),
//! bleibt ihre Liste unveraendert (`DrawStackPeek` und/oder der
//! `Pass`-Rueckfall), ohne "stop".
//!
//! ABSICHTLICH keine eigene Spiellogik: jede Zustandsaenderung laeuft ueber
//! dieselben Engine-Funktionen wie `PyGame` (py.rs) und die Spielschleife
//! (`self_play.rs`):
//!
//! * Partiestart wie `PyGame::new` (py.rs:164-167): `StdRng::seed_from_u64(seed)`,
//!   `sample_valid_scoring_ids(3, ..)`, `Game::start` auf DEMSELBEN Strom.
//! * Drafting: `game::drafting_actions` (Legalitaet) und `Game::apply_drafting`
//!   (Anwenden), ID per `self_play::action_to_id_direct`, ausser
//!   `ChooseDrawStackSlot` (`draw_stack_slot_id`).
//! * Tiling: `round_end::generate_tiling_actions` plus Chip- und Ende-Regel wie
//!   `self_play.rs::tiling_env_actions` (dort privat, siehe unten), Anwenden per
//!   `Game::apply_single_tiling` / `Game::apply_tiling`.
//! * Startsetzung: `game::apply_start_placement`, zweistufig (Slot, dann
//!   Rotation), dieselbe ID-Bildung wie `net_mcts.rs::start_slot_action_id` /
//!   `start_rotation_action_id`.
//! * Partieende: `Game::apply_end_scoring`, dann `game::determine_winner`
//!   (Reihenfolge wie self_play.rs:6905/6916).
//!
//! BEOBACHTUNG: genau der Eingang, den die Engine einem `PlanesPlusFlat`-Netz
//! gibt (`features::features_for_net` -> `state_to_features_2d_direct`): Planes
//! `[C,6,6]` aus `state_to_planes_direct`, Flachvektor aus
//! `state_to_features_direct`, bei Modellbreite >= 936 plus Angebots-Bedarfs-
//! Block (`supply_demand_values_direct`), bei Modellbreite 1768/1816 plus
//! Zwischenstufen-Block (`pending_stage.rs`, hier MIT der Startsetzungs-Stufe
//! aus `GameSlot::pending_start` und der Stapel-Stufe aus
//! `GameSlot::stack_stopped` und den vor "stop" bekannten gezogenen Platten
//! aus `GameSlot::known_drawn_mask`, die alle nicht im `GameState` stehen), auf die
//! MODELL-Breite gekuerzt wie
//! `net.rs::build_inputs` (nie aufgefuellt). Ego-Perspektive des Spielers am
//! Zug. Zwei Abweichungen: (1) bei der Startsetzung des Nicht-Startspielers
//! wird die Beobachtung auf einer Kopie mit `current_player` = setzender
//! Spieler gebaut, sonst saehe er das Brett aus Sicht des Gegners (siehe
//! Bericht P0). (2) Im Zieh-Zustand VOR "stop" setzt
//! `hide_drawn_plate_identities` in der Kuppelstapel-Maske des Basisvektors
//! die Bits der verdeckt gezogenen Platten auf 1, AUSSER fuer Platten, die der
//! Ziehende aus seinem eigenen Rueckgabeblock gezogen hat (er kennt sie,
//! `GameSlot::known_drawn_mask`); in GENAU diesen Zustaenden (mindestens eine
//! unbekannte gezogene Platte) ist der Flachvektor (alle Breiten) nicht
//! bytegleich zum Engine-Eingang.
//! Tessa und die Suche sind davon unberuehrt (Nutzer-Entscheid 2026-11-23).
//!
//! KEINE Mischstelle: die Umgebung zieht nur aus dem Partie-RNG, und zwar an
//! genau den Stellen, an denen `PyGame` es auch tut (`EndTiling`, Rundenwechsel).
//! Verdeckte Bestaende werden nicht neu gemischt; die Beobachtung enthaelt nur
//! den bestehenden Merkmalsvektor (dessen Sicht-Audit gilt bis auf Abweichung
//! (2) unveraendert).
//!
//! Bezeichner englisch (CLAUDE.md 2026-08-24), Kommentare deutsch.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use rand::rngs::StdRng;
use rand::SeedableRng;
use rayon::prelude::*;
use serde_json::{json, Value};

use crate::features::{state_to_features_direct, state_to_planes_direct, INPUT_SIZE, NUM_PLANES_CHANNELS};
use crate::game::{apply_start_placement, determine_winner, drafting_actions, Game, TilingMove};
use crate::moves::{Action, TakeSource};
use crate::round_end::{can_complete_row_with_chips, generate_tiling_actions, row_has_open_matching_slot, TilingAction};
use crate::scoring::sample_valid_scoring_ids;
use crate::state::{GameState, Phase};
use crate::pending_stage::{
    flat_blocks, EnvStage, PendingStartChoice, PENDING_STAGE_ONLY_INPUT_SIZE,
    PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE,
};
use crate::supply_demand::SUPPLY_DEMAND_INPUT_SIZE;

/// Breite des Aktionsraums (`net_mcts.rs:66`).
const NUM_ACTIONS: usize = crate::net_mcts::NUM_ACTIONS;
/// Werte je Planes-Kanal (6x6-Raster, `features.rs` PLANES_H/PLANES_W).
const PLANE_CELLS: usize = 36;
const ROTATIONS: [u32; 4] = [0, 90, 180, 270];

/// Deckel fuer Entscheidungen (inkl. erzwungener) je Partie. Eine Partie hat
/// erfahrungsgemaess einige hundert Teilentscheide (ungeprueft fuer diese
/// Zaehlung); der Deckel faengt nur Haenger ab und markiert die Partie dann
/// als abgeschnitten (`truncated`), statt endlos zu laufen.
const MAX_DECISIONS_PER_GAME: u32 = 5_000;

/// Phasen-Codes von `observe()` (Python-Spiegel: `tools/ppo/batch_env_api.py`).
pub const PHASE_START_SLOT: i64 = 0;
pub const PHASE_START_ROTATION: i64 = 1;
pub const PHASE_DRAFTING: i64 = 2;
pub const PHASE_TILING: i64 = 3;
pub const PHASE_DONE: i64 = 4;

/// Eine konkrete Engine-Entscheidung hinter einer Aktions-ID.
#[derive(Debug, Clone)]
enum Choice {
    /// Startsetzung Stufe 1: Platte aus der Auslage plus Slot.
    StartSlot { player: usize, tile_id: usize, slot_row: usize, slot_col: usize },
    /// Startsetzung Stufe 2: Rotation der in Stufe 1 gewaehlten Platte.
    StartRotation { rotation: u32 },
    /// Jede Drafting-Aktion (Stein, Kuppel-Slot, Rotation, Stapel, Chip, Pass,
    /// Mond- und Rueckgabeknoten).
    Draft(Action),
    /// Stapelzug: aufhoeren zu ziehen (nur `BatchEnv`, kein Engine-Zug; ID
    /// `features::DRAW_STACK_STOP_ACTION_ID`). Danach sind nur die
    /// Stapel-Slot-Wahlen legal.
    StackStop,
    TilingPlace(TilingAction),
    TilingChips { pattern_row: usize },
    TilingEnd,
}

/// Wer die offene Startsetzung macht (Nicht-Startspieler zuerst), `None`, wenn
/// keine offen ist. Dieselbe Regel wie self_play.rs:2117-2125 und
/// serialize.rs:613-619 (`current_player` ist waehrend der Startsetzung der
/// Startspieler).
fn start_actor(state: &GameState) -> Option<usize> {
    if state.phase != Phase::Drafting {
        return None;
    }
    let first = state.current_player;
    let non_starter = 1 - first;
    if state.players[non_starter].start_tile_pending {
        Some(non_starter)
    } else if state.players[first].start_tile_pending {
        Some(first)
    } else {
        None
    }
}

/// Laeuft ein Stapelzug ohne spaetere offene Stufe? Dieselbe Rangfolge wie
/// `game::drafting_actions_unpinned`: Mond, Rueckgabe und Rotation stehen vor
/// dem Zweig `pending_stack_draw` (Rueckgabe und Rotation sind waehrend des
/// Stapelzugs zugleich mit `pending_stack_draw` gesetzt).
fn in_stack_draw(state: &GameState) -> bool {
    state.phase == Phase::Drafting
        && !state.pending_stack_draw.is_empty()
        && state.pending_moon_order.is_none()
        && state.pending_return_order.is_none()
        && state.pending_dome_choice.is_none()
}

/// Verdeckt im Basisvektor die Identitaet der verdeckt gezogenen Stapelplatten
/// (nur `BatchEnv`, nur im Zieh-Zustand VOR "stop"; Nutzer-Entscheid
/// 2026-11-23 "Ja, nur BatchEnv").
///
/// Die Kuppelstapel-Maske (`features::DOME_POOL_MASK_OFFSET`, 18 Bits je
/// `tile_id`) markiert die Platten IN `dome_tile_pool`. Die Engine nimmt eine
/// gezogene Platte sofort aus dem Pool (`execute_draw_stack_peek`), die Maske
/// verriete also per Differenz, WELCHE Designs gezogen wurden, obwohl der
/// Spieler bis zum Aufhoeren nur die Rueckseiten kennt (docs/engine_manual.md
/// Abschnitt 4A). Ein zaehlender Spieler kennt als Stapelinhalt "alle Designs,
/// die er nicht offen gesehen hat"; verdeckt gezogene Platten gehoeren dazu,
/// bis er aufhoert. Darum werden ihre Bits hier auf 1 gesetzt. Nach "stop" sind
/// die Vorderseiten aufgedeckt, die Maske bleibt dann wie die Engine sie baut.
///
/// Geprueft und UNVERAENDERT gelassen (keine Identitaet, nur Oeffentliches):
/// Wild-Anteil des Pools (Abschnitt 1; Typen sind oeffentlich, die Rueckseiten
/// der gezogenen Platten auch), Stapel-Wissen Abschnitt 15 (Laengen und
/// Typzaehler), Sichtabschnitt P.12/P.13 und Abschnitt 18 (lesen nur EIGENE
/// Rueckgabebloecke, deren Identitaeten der Spieler selbst gewaehlt hat).
/// Ausnahme `known_mask` (Bit = `tile_id`): zieht der Spieler eine Platte aus
/// seinem EIGENEN, bekannten Rueckgabeblock, kennt er deren Identitaet
/// rechtmaessig (er hat die Reihenfolge selbst gewaehlt); ihr Bit bleibt, wie
/// die Engine es baut (0, nicht mehr im Pool), und ihre Vorderseite steht im
/// Zwischenstufen-Block (`pending_stage.rs`, Indizes 516-879). Aus einem
/// FREMDEN Block kennt er nur die Menge; solche Platten bleiben verdeckt
/// (benannte Grenze: Rueckschluss per Ausschluss innerhalb eines fremden
/// Blocks, etwa die letzte Platte eines fremden Blocks, wird NICHT
/// modelliert, konservativ). Empirisch: der Zwillingstest
/// `stack_stop_stage_hides_fronts_until_stop` fand vor diesem Verdecken nur
/// die zwei Masken-Indizes als Abweichung, ueber alle Breiten.
///
/// FOLGE: in genau diesen Zustaenden ist der `BatchEnv`-Eingang NICHT
/// bytegleich zum Engine-Eingang (`features::features_for_net`); Tessa und
/// die Suche sind unveraendert (dort steht das Leck weiter, gemeldet in
/// `PREREG_ppo_entity_training.md`).
fn hide_drawn_plate_identities(f: &mut [f32], state: &GameState, known_mask: u32) {
    use crate::features::{DOME_POOL_MASK_LEN, DOME_POOL_MASK_OFFSET};
    for t in &state.pending_stack_draw {
        if is_known_drawn(known_mask, t.tile_id) {
            continue;
        }
        if t.tile_id < DOME_POOL_MASK_LEN && DOME_POOL_MASK_OFFSET + t.tile_id < f.len() {
            f[DOME_POOL_MASK_OFFSET + t.tile_id] = 1.0;
        }
    }
}

/// Steht `tile_id` in der Bitmaske der bekannten gezogenen Platten?
fn is_known_drawn(known_mask: u32, tile_id: usize) -> bool {
    tile_id < 32 && known_mask & (1u32 << tile_id) != 0
}

/// Herkunft der OBERSTEN Platte von `dome_tile_pool`, VOR einer Ziehung
/// gelesen (Pflege wie `GameState::note_dome_pool_draw_from_top`): `None` =
/// unbekanntes Praefix (oder leerer Pool), sonst der `returner` des aeltesten
/// bekannten Blocks (`state.rs`, `dome_pool_known_blocks` beschreibt das
/// Suffix des Pools; ist das Praefix leer, liegt dessen erste Position oben).
fn top_of_pool_returner(state: &GameState) -> Option<usize> {
    if state.dome_tile_pool.is_empty() || state.dome_pool_unknown_prefix_len() > 0 {
        return None;
    }
    state.dome_pool_known_blocks.first().map(|b| b.returner)
}

fn source_name(s: TakeSource) -> &'static str {
    // Spiegel von `py.rs::parse_source` (py.rs:41-49), damit der Paritaetstest
    // die Quelle 1:1 an `PyGame.apply_stone` reichen kann.
    match s {
        TakeSource::SmallFactorySun => "SMALL_FACTORY_SUN",
        TakeSource::SmallFactoryMoon => "SMALL_FACTORY_MOON",
        TakeSource::LargeFactorySun => "LARGE_FACTORY_SUN",
        TakeSource::LargeFactoryMoon => "LARGE_FACTORY_MOON",
    }
}

/// Aktions-ID ueber den JSON-Pfad (`features::action_to_id`) -- fuer die Typen,
/// fuer die es keinen `action_to_id_direct`-Zweig gibt (Chips, Ende,
/// Start-Slot). Damit steht jede ID-Formel nur an EINER Stelle im Baum.
/// Tiling-Platzierungen laufen NICHT hierueber, sondern ueber `tiling_place_id`.
fn id_from_env(env: &Value) -> usize {
    crate::features::action_to_id(env)
}

/// Zielzelle 6x6 einer Platzierung (Slot-Layout 0 1 / 2 3, board.rs:97;
/// dieselbe Rechnung wie round_end.rs:402-403).
fn tiling_target_cell(ta: &TilingAction) -> (usize, usize) {
    (ta.slot_row * 2 + ta.space_index / 2, ta.slot_col * 2 + ta.space_index % 2)
}

/// Policy-ID einer Tiling-Platzierung: (Musterreihe, Zielzelle), phasenueberladen
/// in den Stein-Bereich (`features::tiling_cell_action_id`).
fn tiling_place_id(ta: &TilingAction) -> usize {
    let (row6, col6) = tiling_target_cell(ta);
    crate::features::tiling_cell_action_id(ta.pattern_row, row6, col6)
}

/// `pending_index` einer Stapelplatten-Wahl: Position von `chosen_id` in der
/// nach `tile_id` sortierten, deduplizierten `pending_stack_draw`-Liste --
/// dieselbe Rechnung wie `self_play.rs::action_to_env_dict` (Feld
/// `pending_index`) und `game::generate_draw_stack_moves`.
fn draw_stack_pending_index(state: &GameState, chosen_id: usize) -> usize {
    let mut ids: Vec<usize> = state.pending_stack_draw.iter().map(|t| t.tile_id).collect();
    ids.sort_unstable();
    ids.dedup();
    ids.iter().position(|&id| id == chosen_id).unwrap_or(0)
}

/// Policy-ID einer Stapelplatten-Wahl: (`pending_index`, Slot) ohne Deckel,
/// phasenueberladen in den Stein-Bereich (`features::draw_stack_slot_action_id`).
fn draw_stack_slot_id(state: &GameState, m: &crate::moves::DrawFromStackMove) -> usize {
    crate::features::draw_stack_slot_action_id(draw_stack_pending_index(state, m.chosen_id), m.slot_row, m.slot_col)
}

/// Engine-Felder einer Entscheidung (fuer Paritaetstest und Diagnose). `env`
/// ist das agent_env-Dict, das `action_to_id` liest; die uebrigen Felder sind
/// die Argumente, die `PyGame` fuer denselben Zug braucht. VOR dem Anwenden
/// aufrufen (Positionen in Fabriken/Auslage verschieben sich danach).
/// AUSNAHME Tiling-Platzierung: deren ID ist NICHT `action_to_id(env)`, sondern
/// `features::tiling_cell_action_id` aus `pattern_row`/`row6`/`col6` (beide
/// Felder stehen im Eintrag, damit der Paritaetstest sie nachrechnen kann).
/// Ebenso die Stapelplatten-Wahl: ID per `features::draw_stack_slot_action_id`
/// aus `env.pending_index`/`slot_row`/`slot_col`, und "stop" (`kind`
/// `stack_stop`, ID `features::DRAW_STACK_STOP_ACTION_ID`; `env.type`
/// `dome_stack_stop` kennt `action_to_id` NICHT, kein Engine-Zug).
fn choice_to_json(state: &GameState, choice: &Choice, player: usize, pending_start: Option<(usize, usize, usize, usize)>) -> Value {
    match choice {
        Choice::StartSlot { player: p, tile_id, slot_row, slot_col } => {
            let d = state.dome_display.iter().position(|t| t.tile_id == *tile_id).unwrap_or(0);
            json!({
                "kind": "start_slot", "player": p, "tile_id": tile_id,
                "slot_row": slot_row, "slot_col": slot_col,
                "env": {"type": "choose_dome_slot", "display_index": d, "slot_row": slot_row, "slot_col": slot_col},
            })
        }
        Choice::StartRotation { rotation } => {
            let (p, t, r, c) = pending_start.unwrap_or((player, usize::MAX, 0, 0));
            json!({
                "kind": "start_rotation", "player": p, "tile_id": t, "slot_row": r, "slot_col": c,
                "rotation": rotation,
                "env": {"type": "choose_dome_rotation", "rotation": rotation},
            })
        }
        Choice::Draft(a) => {
            let env = crate::self_play::action_to_env_dict(state, a);
            let mut v = match a {
                Action::Stone(m) => json!({
                    "kind": "stone",
                    "source": source_name(m.take.source),
                    "color": m.take.color.value(),
                    "row": m.place.row_index,
                    "factory_id": m.take.factory_id,
                    "moon_order": m.take.moon_order.iter().map(|c| c.value()).collect::<Vec<_>>(),
                }),
                Action::ChooseDomeSlot(m) => json!({
                    "kind": "dome_slot", "tile_id": m.dome_tile_id,
                    "slot_row": m.slot_row, "slot_col": m.slot_col,
                }),
                Action::DrawStackPeek => json!({ "kind": "stack_peek" }),
                Action::ChooseDrawStackSlot(m) => json!({
                    "kind": "stack_slot", "chosen_id": m.chosen_id,
                    "slot_row": m.slot_row, "slot_col": m.slot_col,
                    "return_order": m.return_order,
                }),
                Action::ChooseDomeRotation(r) => json!({ "kind": "dome_rotation", "rotation": r }),
                Action::ChooseMoonTop(c) => json!({ "kind": "moon_top", "color": c.value() }),
                Action::ChooseReturnFirst(p) => json!({ "kind": "return_first", "draw_index": p }),
                Action::BonusChip(m) => json!({ "kind": "bonus_chip", "factory_id": m.factory_id }),
                Action::Pass => json!({ "kind": "pass" }),
            };
            v["player"] = json!(player);
            v["env"] = env;
            v
        }
        Choice::TilingPlace(ta) => json!({
            "kind": "tiling", "player": player, "pattern_row": ta.pattern_row,
            "slot_row": ta.slot_row, "slot_col": ta.slot_col, "space_index": ta.space_index,
            "row6": tiling_target_cell(ta).0, "col6": tiling_target_cell(ta).1,
            "env": {"type": "tiling", "player": player, "pattern_row": ta.pattern_row,
                    "slot_row": ta.slot_row, "slot_col": ta.slot_col, "space_index": ta.space_index},
        }),
        Choice::StackStop => json!({
            "kind": "stack_stop", "player": player,
            "env": {"type": "dome_stack_stop"},
        }),
        Choice::TilingChips { pattern_row } => json!({
            "kind": "use_chips", "player": player, "pattern_row": pattern_row,
            "env": {"type": "use_chips", "player": player, "pattern_row": pattern_row},
        }),
        Choice::TilingEnd => json!({
            "kind": "end_tiling", "player": player,
            "env": {"type": "end_tiling"},
        }),
    }
}

/// Eine Partie der Umgebung.
struct GameSlot {
    game: Game,
    /// Partie-RNG, exakt die Rolle von `PyGame::rng` (Start + `EndTiling`).
    rng: StdRng,
    seed: u64,
    first_player: usize,
    /// Offene Startsetzung nach Stufe 1: (Spieler, Platte, Zeile, Spalte).
    pending_start: Option<(usize, usize, usize, usize)>,
    /// Stapelzug nach "stop" (`Choice::StackStop`): Vorderseiten aufgedeckt,
    /// nur noch die Stapel-Slot-Wahlen legal. Jede andere angewandte
    /// Entscheidung setzt es zurueck.
    stack_stopped: bool,
    /// Bitmaske ueber `tile_id` der gezogenen Platten des laufenden Stapelzugs,
    /// deren Identitaet der Ziehende kennt: Platten aus seinem EIGENEN
    /// Rueckgabeblock (`top_of_pool_returner` == Ziehender, VOR dem Ziehen
    /// festgestellt). Zurueckgesetzt, sobald `pending_stack_draw` leer ist
    /// (Wahl abgeschlossen, Rundenwechsel) und vor der ersten Ziehung.
    known_drawn_mask: u32,
    /// Angewandte `DrawStackPeek` (Ziehungen) dieser Partie, beide Sitze.
    stack_draws: u64,
    /// Davon aus einem EIGENEN bekannten Rueckgabeblock des Ziehenden.
    stack_draws_own_block: u64,
    /// Davon aus einem FREMDEN bekannten Rueckgabeblock (bleibt verdeckt).
    stack_draws_foreign_block: u64,
    /// Legale Entscheidungen des aktuellen Zustands, (ID, Entscheidung), in
    /// Engine-Reihenfolge. Teilen sich mehrere Entscheidungen eine ID, gilt
    /// beim Anwenden die ERSTE (siehe `id_collisions`).
    choices: Vec<(usize, Choice)>,
    distinct_ids: usize,
    done: bool,
    truncated: bool,
    error: Option<String>,
    /// +1 Sieger, -1 Verlierer, je Sitz (Index = Spielerindex). 0 bei Abbruch.
    final_rewards: [f32; 2],
    decisions: u32,
    forced: u32,
    /// Summe ueber alle Zustaende: Zahl der Entscheidungen, die eine ID mit
    /// einer frueheren teilten und darum nie waehlbar waren.
    id_collisions: u64,
    /// Anteil von `id_collisions` in der Tiling-Phase (Soll 0 seit der
    /// Zellen-ID, `features::tiling_cell_action_id`).
    tiling_id_collisions: u64,
    /// Anteil von `id_collisions` unter den Stapelplatten-Wahlen (Soll 0 seit
    /// `features::draw_stack_slot_action_id`).
    stack_slot_id_collisions: u64,
    /// Zustaende mit mindestens einer Stapelplatten-Wahl (seit der Stufe
    /// "stop": die Zustaende NACH "stop"), nach Zahl der gezogenen Platten
    /// (`pending_stack_draw.len()`, Index 0..=18). Der Basisvektor kodiert von
    /// den gezogenen Platten nur Anzahl und Typ-Zaehler (features.rs
    /// `sight_values_from_state`); die Vorderseiten stehen in diesen
    /// Zustaenden im Zwischenstufen-Block (Breiten 1768/1816, `pending_stage.rs`).
    stack_slot_states_by_drawn: [u64; crate::features::DRAW_STACK_SLOT_MAX_TILES + 1],
    applied_log: Vec<Value>,
}

impl GameSlot {
    fn new(seed: u64, first_player: usize, extended_nodes: bool) -> Self {
        // Spiegel von `PyGame::new` (py.rs:164-167) mit Namen ("P1", "P2").
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let mut game = Game::start(["P1".to_string(), "P2".to_string()], first_player, ids, &mut rng);
        // Weg A / R3: dieselbe Wirkung wie `unified_game_loop` (self_play.rs:6043-6047)
        // fuer zwei 414er-Netze. `false` = Granularitaet von `PyGame`.
        game.state.extended_action_nodes = [extended_nodes; crate::state::NUM_PLAYERS];
        GameSlot {
            game,
            rng,
            seed,
            first_player,
            pending_start: None,
            stack_stopped: false,
            known_drawn_mask: 0,
            stack_draws: 0,
            stack_draws_own_block: 0,
            stack_draws_foreign_block: 0,
            choices: Vec::new(),
            distinct_ids: 0,
            done: false,
            truncated: false,
            error: None,
            final_rewards: [0.0, 0.0],
            decisions: 0,
            forced: 0,
            id_collisions: 0,
            tiling_id_collisions: 0,
            stack_slot_id_collisions: 0,
            stack_slot_states_by_drawn: [0; crate::features::DRAW_STACK_SLOT_MAX_TILES + 1],
            applied_log: Vec::new(),
        }
    }

    /// Spieler, der die aktuelle Entscheidung trifft (-1 nach Partieende).
    fn to_move(&self) -> i64 {
        if self.done {
            return -1;
        }
        match start_actor(&self.game.state) {
            Some(pi) => pi as i64,
            None => self.game.state.current_player as i64,
        }
    }

    fn phase_code(&self) -> i64 {
        if self.done {
            return PHASE_DONE;
        }
        if start_actor(&self.game.state).is_some() {
            return if self.pending_start.is_some() { PHASE_START_ROTATION } else { PHASE_START_SLOT };
        }
        match self.game.state.phase {
            Phase::Drafting => PHASE_DRAFTING,
            Phase::Tiling => PHASE_TILING,
            _ => PHASE_DONE,
        }
    }

    /// Legale Entscheidungen neu aufbauen.
    fn refresh_choices(&mut self) {
        self.choices.clear();
        self.distinct_ids = 0;
        if self.done {
            return;
        }
        let st = &self.game.state;
        let stack_stopped = self.stack_stopped;
        let out = &mut self.choices;
        if let Some(pi) = start_actor(st) {
            match self.pending_start {
                Some((_p, tile_id, _r, _c)) => {
                    if let Some(tile) = st.dome_display.iter().find(|t| t.tile_id == tile_id) {
                        for rot in ROTATIONS {
                            // Dieselbe Pruefung, die `apply_start_placement` VOR dem
                            // Mutieren macht (game.rs, Befund 1).
                            if tile.check_rotation(rot).is_ok() {
                                let id = crate::self_play::action_to_id_direct(st, &Action::ChooseDomeRotation(rot));
                                out.push((id, Choice::StartRotation { rotation: rot }));
                            }
                        }
                    }
                }
                None => {
                    // Kandidatenmenge wie `self_play.rs` Startsetzung (alle
                    // Auslage-Platten x freie Slots, self_play.rs:2137-2152).
                    let empties = st.players[pi].dome_grid.empty_slots();
                    for (d, tile) in st.dome_display.iter().enumerate() {
                        for &(r, c) in &empties {
                            let id = id_from_env(&json!({
                                "type": "choose_dome_slot", "display_index": d, "slot_row": r, "slot_col": c,
                            }));
                            out.push((id, Choice::StartSlot { player: pi, tile_id: tile.tile_id, slot_row: r, slot_col: c }));
                        }
                    }
                }
            }
        } else {
            match st.phase {
                Phase::Drafting => {
                    let actions = drafting_actions(st);
                    // Stapelzug in zwei Stufen (Modulkopf): im Zieh-Zustand mit
                    // mindestens einer Stapelwahl ersetzt "stop" alle Wahlen;
                    // nach "stop" bleiben nur die Wahlen (kein Peek, kein Pass).
                    let drawing = in_stack_draw(st);
                    let has_stack_choice =
                        drawing && actions.iter().any(|a| matches!(a, Action::ChooseDrawStackSlot(_)));
                    let stopped = stack_stopped && has_stack_choice;
                    for a in actions {
                        let is_stack_choice = matches!(a, Action::ChooseDrawStackSlot(_));
                        if stopped && !is_stack_choice {
                            continue;
                        }
                        if has_stack_choice && !stopped && is_stack_choice {
                            continue;
                        }
                        // Stapelplatten-Wahl: ID ohne Deckel auf `pending_index`
                        // (`features::draw_stack_slot_action_id`), NICHT
                        // `action_to_id_direct` (dort Deckel 4, ab 5 gezogenen
                        // Platten kollidierten die Platten ab Index 3).
                        let id = match &a {
                            Action::ChooseDrawStackSlot(m) => draw_stack_slot_id(st, m),
                            _ => crate::self_play::action_to_id_direct(st, &a),
                        };
                        out.push((id, Choice::Draft(a)));
                    }
                    if has_stack_choice && !stopped {
                        out.push((crate::features::DRAW_STACK_STOP_ACTION_ID, Choice::StackStop));
                    }
                }
                Phase::Tiling => {
                    // Spiegel von `self_play.rs::tiling_env_actions`
                    // (self_play.rs:2410-2450, dort privat): alle Platzierungen,
                    // Chip-Vollendungen, `end_tiling` nur ohne offene Platzierung.
                    let pi = st.current_player;
                    let placements = generate_tiling_actions(st, pi);
                    let has_placements = !placements.is_empty();
                    // ID aus (Musterreihe, Zielzelle 6x6), NICHT `action_to_id`
                    // (dort fehlt `space_index`, mehrere Felder eines Slots
                    // kollidierten); siehe `features::tiling_cell_action_id`.
                    for ta in placements {
                        let id = tiling_place_id(&ta);
                        out.push((id, Choice::TilingPlace(ta)));
                    }
                    let player = &st.players[pi];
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
                            let id = id_from_env(&json!({ "type": "use_chips", "pattern_row": ri }));
                            out.push((id, Choice::TilingChips { pattern_row: ri }));
                        }
                    }
                    if !has_placements {
                        out.push((id_from_env(&json!({ "type": "end_tiling" })), Choice::TilingEnd));
                    }
                }
                _ => {}
            }
        }
        let in_tiling = start_actor(&self.game.state).is_none() && self.game.state.phase == Phase::Tiling;
        if self.choices.iter().any(|(_, c)| matches!(c, Choice::Draft(Action::ChooseDrawStackSlot(_)))) {
            let n = self.game.state.pending_stack_draw.len().min(crate::features::DRAW_STACK_SLOT_MAX_TILES);
            self.stack_slot_states_by_drawn[n] += 1;
        }
        let mut seen = [false; NUM_ACTIONS];
        for (id, c) in self.choices.iter() {
            if *id >= NUM_ACTIONS {
                continue;
            }
            if seen[*id] {
                self.id_collisions += 1;
                if in_tiling {
                    self.tiling_id_collisions += 1;
                }
                if matches!(c, Choice::Draft(Action::ChooseDrawStackSlot(_))) {
                    self.stack_slot_id_collisions += 1;
                }
            } else {
                seen[*id] = true;
                self.distinct_ids += 1;
            }
        }
    }

    fn mark_error(&mut self, msg: String) {
        self.done = true;
        self.truncated = true;
        self.error = Some(msg);
        self.final_rewards = [0.0, 0.0];
        self.choices.clear();
        self.distinct_ids = 0;
    }

    fn finish(&mut self) {
        let _ = self.game.apply_end_scoring();
        let w = determine_winner(&self.game.state);
        self.final_rewards = [0.0, 0.0];
        self.final_rewards[w] = 1.0;
        self.final_rewards[1 - w] = -1.0;
        self.done = true;
        self.choices.clear();
        self.distinct_ids = 0;
    }

    /// Wendet eine Entscheidung an und baut die naechsten Entscheidungen auf.
    fn apply_choice(&mut self, choice: Choice, record: bool) {
        let pi = self.game.state.current_player;
        if record {
            let actor = self.to_move().max(0) as usize;
            self.applied_log.push(choice_to_json(&self.game.state, &choice, actor, self.pending_start));
        }
        // "stop" gilt nur bis zur naechsten Entscheidung (der Stapelwahl).
        self.stack_stopped = matches!(choice, Choice::StackStop);
        // Ziehung: Herkunft der obersten Platte VOR dem Ziehen feststellen
        // (danach hat `note_dome_pool_draw_from_top` den Block schon gekuerzt).
        let is_peek = matches!(choice, Choice::Draft(Action::DrawStackPeek));
        let peek_origin = if is_peek {
            if self.game.state.pending_stack_draw.is_empty() {
                self.known_drawn_mask = 0;
            }
            let top_id = self.game.state.dome_tile_pool.first().map(|t| t.tile_id);
            Some((top_id, top_of_pool_returner(&self.game.state)))
        } else {
            None
        };
        let res: Result<(), String> = match choice {
            Choice::StackStop => {
                if in_stack_draw(&self.game.state) {
                    Ok(())
                } else {
                    Err("Stapel-Stop ohne laufenden Stapelzug".to_string())
                }
            }
            Choice::StartSlot { player, tile_id, slot_row, slot_col } => {
                self.pending_start = Some((player, tile_id, slot_row, slot_col));
                Ok(())
            }
            Choice::StartRotation { rotation } => match self.pending_start.take() {
                Some((p, t, r, c)) => apply_start_placement(&mut self.game.state, p, t, r, c, rotation),
                None => Err("Start-Rotation ohne gewaehlten Slot".to_string()),
            },
            Choice::Draft(a) => self.game.apply_drafting(&a),
            Choice::TilingPlace(ta) => self.game.apply_single_tiling(pi, &ta).map(|_| ()),
            Choice::TilingChips { pattern_row } => self
                .game
                .apply_tiling(&TilingMove::UseChips { player: pi, pattern_row }, &mut self.rng),
            Choice::TilingEnd => self.game.apply_tiling(&TilingMove::EndTiling { player: pi }, &mut self.rng),
        };
        if let Err(e) = res {
            self.mark_error(format!("Engine lehnte legale Entscheidung ab: {e}"));
            return;
        }
        if let Some((top_id, returner)) = peek_origin {
            self.stack_draws += 1;
            match returner {
                Some(r) if r == pi => {
                    self.stack_draws_own_block += 1;
                    if let Some(id) = top_id.filter(|&id| id < 32) {
                        self.known_drawn_mask |= 1u32 << id;
                    }
                }
                Some(_) => self.stack_draws_foreign_block += 1,
                None => {}
            }
        }
        if self.game.state.pending_stack_draw.is_empty() {
            self.known_drawn_mask = 0;
        }
        if self.game.state.phase == Phase::End {
            self.finish();
            return;
        }
        self.refresh_choices();
        if self.choices.is_empty() {
            self.mark_error(format!(
                "Keine legale Entscheidung in Phase {} (Runde {})",
                self.game.state.phase.as_str(),
                self.game.state.round_number
            ));
        }
    }

    /// Erzwungene Entscheidungen (genau eine ID) und, ohne `start_by_policy`,
    /// die Startsetzung per Handregel (`self_play::choose_start_placement`,
    /// wie `PyGame::ai_start_tile_json` im Heuristik-Modus) selbst anwenden.
    fn auto_advance(&mut self, skip_forced: bool, start_by_policy: bool, record: bool) {
        loop {
            if self.done {
                return;
            }
            if self.decisions + self.forced > MAX_DECISIONS_PER_GAME {
                self.mark_error(format!("mehr als {MAX_DECISIONS_PER_GAME} Entscheidungen"));
                return;
            }
            if !start_by_policy {
                if let Some(pi) = start_actor(&self.game.state) {
                    match crate::self_play::choose_start_placement(&self.game.state, pi) {
                        Some((t, r, c, rot)) => {
                            self.pending_start = Some((pi, t, r, c));
                            self.forced += 1;
                            self.apply_choice(Choice::StartRotation { rotation: rot }, record);
                            continue;
                        }
                        None => {
                            self.mark_error("Handregel fand keine Startsetzung".to_string());
                            return;
                        }
                    }
                }
            }
            if skip_forced && self.distinct_ids == 1 {
                let choice = self.choices[0].1.clone();
                self.forced += 1;
                self.apply_choice(choice, record);
                continue;
            }
            return;
        }
    }

    fn reset(&mut self, seed: u64, first_player: usize, extended_nodes: bool, skip_forced: bool, start_by_policy: bool, record: bool) {
        *self = GameSlot::new(seed, first_player, extended_nodes);
        self.refresh_choices();
        if self.choices.is_empty() {
            self.mark_error("Keine legale Entscheidung im Startzustand".to_string());
            return;
        }
        self.auto_advance(skip_forced, start_by_policy, record);
    }

    /// Eine Agenten-Entscheidung. Rueckgabe: ob die Partie in diesem Schritt endete.
    fn step(&mut self, id: usize, skip_forced: bool, start_by_policy: bool, record: bool) -> bool {
        if record {
            self.applied_log.clear();
        }
        if self.done {
            return false;
        }
        let choice = match self.choices.iter().find(|(i, _)| *i == id) {
            Some((_, c)) => c.clone(),
            None => {
                // Wird in `BatchEnv::step` vorab geprueft; hier nur Verteidigung.
                self.mark_error(format!("ID {id} nicht legal"));
                return true;
            }
        };
        self.decisions += 1;
        self.apply_choice(choice, record);
        self.auto_advance(skip_forced, start_by_policy, record);
        self.done
    }

    /// Beobachtung in die vorallokierten Puffer schreiben (Nullen nach Ende).
    fn write_observation(&self, planes: &mut [f32], flat: &mut [f32], mask: &mut [u8]) {
        if self.done {
            return;
        }
        let actor = self.to_move() as usize;
        let cloned;
        let st: &GameState = if actor != self.game.state.current_player {
            // Startsetzung des Nicht-Startspielers: Ego-Sicht des Setzenden.
            let mut s = self.game.state.clone();
            s.current_player = actor;
            cloned = s;
            &cloned
        } else {
            &self.game.state
        };
        let p = state_to_planes_direct(st);
        let n_p = planes.len().min(p.len());
        planes[..n_p].copy_from_slice(&p[..n_p]);
        let mut f = state_to_features_direct(st);
        let drawing_before_stop = in_stack_draw(st) && !self.stack_stopped;
        if drawing_before_stop {
            hide_drawn_plate_identities(&mut f, st, self.known_drawn_mask);
        }
        let stage = EnvStage {
            start: self.pending_start.map(|(_p, tile_id, slot_row, slot_col)| PendingStartChoice {
                tile_id,
                slot_row,
                slot_col,
            }),
            stack_choice_after_stop: self.stack_stopped,
            known_drawn_mask: if drawing_before_stop { self.known_drawn_mask } else { 0 },
        };
        crate::features::append_flat_blocks(&mut f, flat.len(), st, stage);
        let n_f = flat.len().min(f.len());
        flat[..n_f].copy_from_slice(&f[..n_f]);
        for (id, _) in &self.choices {
            if *id < mask.len() {
                mask[*id] = 1;
            }
        }
    }
}

fn f32_to_le_bytes(v: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len() * 4);
    for x in v {
        out.extend_from_slice(&x.to_le_bytes());
    }
    out
}

fn run_in_pool<R: Send>(pool: &Option<rayon::ThreadPool>, f: impl FnOnce() -> R + Send) -> R {
    match pool {
        Some(p) => p.install(f),
        None => f(),
    }
}

/// N Partien in einem Objekt, je Partie EINE Aktions-ID je `step`.
///
/// Ablauf in Python:
///
/// ```text
/// env = mosaic_rust.BatchEnv(256, flat_width=888)
/// env.reset(seeds)
/// planes, flat, mask, to_move, phase, rnd, done = env.observe()
/// planes = np.frombuffer(planes, "<f4").reshape(n, C, 6, 6)   # analog flat, mask (u1)
/// rewards, done, just_finished = env.step(action_ids)          # rewards: [n*2], Sitz 0, Sitz 1
/// ```
///
/// Belohnung: am Partieende +1 fuer den Sieger, -1 fuer den Verlierer, JE SITZ
/// (Spielerindex 0/1), sonst 0. Ein Unentschieden gibt es nicht
/// (`determine_winner` bricht Gleichstand ueber `first_player_next_round`).
#[pyclass]
pub struct BatchEnv {
    slots: Vec<GameSlot>,
    planes_channels: usize,
    flat_width: usize,
    skip_forced: bool,
    extended_nodes: bool,
    start_by_policy: bool,
    record_applied: bool,
    threads: usize,
    pool: Option<rayon::ThreadPool>,
}

impl BatchEnv {
    fn check_index(&self, i: usize) -> PyResult<()> {
        if i >= self.slots.len() {
            return Err(PyValueError::new_err(format!("Partieindex {i} ausserhalb 0..{}", self.slots.len())));
        }
        Ok(())
    }
}

#[pymethods]
impl BatchEnv {
    /// `planes_channels`/`flat_width`: die Eingangsbreiten des MODELLS
    /// (`neural_net.model_input_widths`). Breiter als der Bauer liefert ist ein
    /// Fehler (aufgefuellt wird nie, `net.rs::build_inputs`).
    ///
    /// `skip_forced`: Entscheidungen mit genau einer legalen ID wendet die
    /// Umgebung selbst an. `extended_nodes`: Mond-/Rueckgabeknoten und Stapelzug
    /// als Teilentscheide (wie Self-Play mit 414er-Netz); `false` ist die
    /// Granularitaet von `PyGame` (Paritaetstest). `start_by_policy`: die
    /// Startsetzung ist eine Policy-Entscheidung (sonst Handregel).
    /// `threads`: 0 = globaler rayon-Pool.
    #[new]
    #[pyo3(signature = (n_games, planes_channels=NUM_PLANES_CHANNELS, flat_width=INPUT_SIZE, skip_forced=true,
                        extended_nodes=true, start_by_policy=true, record_applied=false, threads=0))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        n_games: usize,
        planes_channels: usize,
        flat_width: usize,
        skip_forced: bool,
        extended_nodes: bool,
        start_by_policy: bool,
        record_applied: bool,
        threads: usize,
    ) -> PyResult<Self> {
        if n_games == 0 {
            return Err(PyValueError::new_err("n_games muss >= 1 sein"));
        }
        if planes_channels == 0 || planes_channels > NUM_PLANES_CHANNELS {
            return Err(PyValueError::new_err(format!(
                "planes_channels {planes_channels} ausserhalb 1..={NUM_PLANES_CHANNELS}"
            )));
        }
        // Lieferbar: jede Breite bis 888 (gekuerzter Basisvektor) und genau
        // die Breiten, deren Bloecke der Bauer liefert (`pending_stage::flat_blocks`).
        let max_flat = flat_blocks(flat_width).built_width();
        if flat_width == 0 || flat_width > max_flat || (flat_width > INPUT_SIZE && flat_width != max_flat) {
            return Err(PyValueError::new_err(format!(
                "flat_width {flat_width} nicht lieferbar (Bauer: <= {INPUT_SIZE}, mit Angebots-Bedarfs-Block \
                 {SUPPLY_DEMAND_INPUT_SIZE}, mit Zwischenstufen-Block {PENDING_STAGE_ONLY_INPUT_SIZE}, mit beiden \
                 {PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE})"
            )));
        }
        let pool = if threads > 0 {
            Some(
                rayon::ThreadPoolBuilder::new()
                    .num_threads(threads)
                    .build()
                    .map_err(|e| PyValueError::new_err(format!("rayon-Pool: {e}")))?,
            )
        } else {
            None
        };
        // Gueltiger Anfangszustand (Seeds 0..n), damit `observe` vor dem
        // ersten `reset` keine halbgebauten Partien sieht; der Aufrufer setzt
        // seine Seeds danach mit `reset`.
        let slots = (0..n_games)
            .map(|i| {
                let mut s = GameSlot::new(i as u64, 0, extended_nodes);
                s.reset(i as u64, 0, extended_nodes, skip_forced, start_by_policy, record_applied);
                s
            })
            .collect();
        Ok(BatchEnv {
            slots,
            planes_channels,
            flat_width,
            skip_forced,
            extended_nodes,
            start_by_policy,
            record_applied,
            threads,
            pool,
        })
    }

    #[getter]
    fn num_games(&self) -> usize {
        self.slots.len()
    }
    #[getter]
    fn num_actions(&self) -> usize {
        NUM_ACTIONS
    }
    #[getter]
    fn planes_channels(&self) -> usize {
        self.planes_channels
    }
    #[getter]
    fn flat_width(&self) -> usize {
        self.flat_width
    }
    #[getter]
    fn threads(&self) -> usize {
        self.threads
    }
    #[getter]
    fn extended_nodes(&self) -> bool {
        self.extended_nodes
    }

    /// Zusatzbloecke einer Modell-Flachbreite in Puffer-Reihenfolge, z.B.
    /// `["supply_demand", "pending_stage"]` fuer 1816 (`pending_stage::flat_blocks`).
    /// Ein Netz mit Breite w1 kann aus dem Puffer eines Netzes mit Breite w2
    /// per Kuerzung bedient werden, wenn seine Liste ein Praefix der anderen ist.
    #[staticmethod]
    fn flat_blocks_for_width(flat_width: usize) -> Vec<String> {
        let b = flat_blocks(flat_width);
        let mut out = Vec::new();
        if b.supply_demand {
            out.push("supply_demand".to_string());
        }
        if b.pending_stage {
            out.push("pending_stage".to_string());
        }
        out
    }

    /// Flach-Breite, die ein Modell mit diesen Zusatzbloecken hat (Basis 888,
    /// + 48 E4, + 880 Zwischenstufen-Block), Umkehrung von `flat_blocks_for_width`.
    #[staticmethod]
    fn flat_width_with(supply_demand: bool, pending_stage: bool) -> usize {
        crate::pending_stage::FlatBlocks { supply_demand, pending_stage }.built_width()
    }

    /// Phasen-Codes von `observe()` als (Name, Code).
    #[staticmethod]
    fn phase_codes() -> Vec<(String, i64)> {
        vec![
            ("start_slot".into(), PHASE_START_SLOT),
            ("start_rotation".into(), PHASE_START_ROTATION),
            ("drafting".into(), PHASE_DRAFTING),
            ("tiling".into(), PHASE_TILING),
            ("done".into(), PHASE_DONE),
        ]
    }

    /// Alle Partien neu starten. `first_players` optional (Default 0 je Partie).
    #[pyo3(signature = (seeds, first_players=None))]
    fn reset(&mut self, py: Python<'_>, seeds: Vec<u64>, first_players: Option<Vec<usize>>) -> PyResult<()> {
        let n = self.slots.len();
        let indices: Vec<usize> = (0..n).collect();
        self.reset_games(py, indices, seeds, first_players)
    }

    /// Ausgewaehlte Partien neu starten (fuer fortlaufende Rollouts).
    #[pyo3(signature = (indices, seeds, first_players=None))]
    fn reset_games(
        &mut self,
        py: Python<'_>,
        indices: Vec<usize>,
        seeds: Vec<u64>,
        first_players: Option<Vec<usize>>,
    ) -> PyResult<()> {
        if indices.len() != seeds.len() {
            return Err(PyValueError::new_err("indices und seeds muessen gleich lang sein"));
        }
        let fps = match first_players {
            Some(v) => {
                if v.len() != seeds.len() {
                    return Err(PyValueError::new_err("first_players muss so lang wie seeds sein"));
                }
                if let Some(bad) = v.iter().find(|&&f| f >= crate::state::NUM_PLAYERS) {
                    return Err(PyValueError::new_err(format!("Ungueltiger Startspieler {bad}")));
                }
                v
            }
            None => vec![0; seeds.len()],
        };
        let mut todo: Vec<Option<(u64, usize)>> = vec![None; self.slots.len()];
        for (k, &i) in indices.iter().enumerate() {
            self.check_index(i)?;
            if todo[i].is_some() {
                return Err(PyValueError::new_err(format!("Partieindex {i} doppelt")));
            }
            todo[i] = Some((seeds[k], fps[k]));
        }
        let (ext, skip, sbp, rec) = (self.extended_nodes, self.skip_forced, self.start_by_policy, self.record_applied);
        let pool = &self.pool;
        let slots = &mut self.slots;
        py.detach(|| {
            run_in_pool(pool, || {
                slots.par_iter_mut().zip(todo.par_iter()).for_each(|(slot, t)| {
                    if let Some((seed, fp)) = t {
                        slot.reset(*seed, *fp, ext, skip, sbp, rec);
                    }
                });
            })
        });
        Ok(())
    }

    /// Beobachtung aller Partien:
    /// `(planes, flat, mask, to_move, phase, round, done)` --
    /// `planes`: Bytes, little-endian f32, Form `[n, planes_channels, 6, 6]`;
    /// `flat`: Bytes, f32, `[n, flat_width]`; `mask`: Bytes, u8, `[n, 414]`;
    /// `to_move`: Spieler der Entscheidung (-1 nach Ende); `phase`: Codes
    /// `phase_codes()`; `round`: Runde 1-5. Beendete Partien: Nullen, leere Maske.
    #[allow(clippy::type_complexity)]
    fn observe<'py>(
        &self,
        py: Python<'py>,
    ) -> PyResult<(Bound<'py, PyBytes>, Bound<'py, PyBytes>, Bound<'py, PyBytes>, Vec<i64>, Vec<i64>, Vec<i64>, Vec<bool>)> {
        let n = self.slots.len();
        let pw = self.planes_channels * PLANE_CELLS;
        let fw = self.flat_width;
        let slots = &self.slots;
        let pool = &self.pool;
        let (planes_b, flat_b, mask) = py.detach(|| {
            run_in_pool(pool, || {
                let mut planes = vec![0f32; n * pw];
                let mut flat = vec![0f32; n * fw];
                let mut mask = vec![0u8; n * NUM_ACTIONS];
                planes
                    .par_chunks_mut(pw)
                    .zip(flat.par_chunks_mut(fw))
                    .zip(mask.par_chunks_mut(NUM_ACTIONS))
                    .zip(slots.par_iter())
                    .for_each(|(((p, f), m), s)| s.write_observation(p, f, m));
                (f32_to_le_bytes(&planes), f32_to_le_bytes(&flat), mask)
            })
        });
        let to_move: Vec<i64> = self.slots.iter().map(|s| s.to_move()).collect();
        let phase: Vec<i64> = self.slots.iter().map(|s| s.phase_code()).collect();
        let rounds: Vec<i64> = self.slots.iter().map(|s| s.game.state.round_number as i64).collect();
        let done: Vec<bool> = self.slots.iter().map(|s| s.done).collect();
        Ok((
            PyBytes::new(py, &planes_b),
            PyBytes::new(py, &flat_b),
            PyBytes::new(py, &mask),
            to_move,
            phase,
            rounds,
            done,
        ))
    }

    /// Je Partie eine Aktions-ID anwenden (beendete Partien: Wert wird
    /// ignoriert, -1 erlaubt). Eine illegale ID bricht den GANZEN Aufruf ab,
    /// BEVOR irgendeine Partie veraendert wird.
    ///
    /// Rueckgabe `(rewards, done, just_finished)`: `rewards` hat Laenge 2n
    /// (Sitz 0, Sitz 1 je Partie) und ist nur in dem Schritt ungleich 0, in dem
    /// die Partie endet.
    fn step(&mut self, py: Python<'_>, action_ids: Vec<i64>) -> PyResult<(Vec<f32>, Vec<bool>, Vec<bool>)> {
        let n = self.slots.len();
        if action_ids.len() != n {
            return Err(PyValueError::new_err(format!("{} IDs fuer {n} Partien", action_ids.len())));
        }
        for (i, (s, &a)) in self.slots.iter().zip(action_ids.iter()).enumerate() {
            if s.done {
                continue;
            }
            if a < 0 || !s.choices.iter().any(|(id, _)| *id as i64 == a) {
                return Err(PyValueError::new_err(format!(
                    "Partie {i}: Aktions-ID {a} ist nicht legal (Phase-Code {}, legal: {:?})",
                    s.phase_code(),
                    s.choices.iter().map(|(id, _)| *id).collect::<Vec<_>>()
                )));
            }
        }
        let (skip, sbp, rec) = (self.skip_forced, self.start_by_policy, self.record_applied);
        let pool = &self.pool;
        let slots = &mut self.slots;
        let finished: Vec<bool> = py.detach(|| {
            run_in_pool(pool, || {
                slots
                    .par_iter_mut()
                    .zip(action_ids.par_iter())
                    .map(|(s, &a)| if s.done { false } else { s.step(a as usize, skip, sbp, rec) })
                    .collect()
            })
        });
        let mut rewards = vec![0f32; 2 * n];
        for (i, s) in self.slots.iter().enumerate() {
            if finished[i] {
                rewards[2 * i] = s.final_rewards[0];
                rewards[2 * i + 1] = s.final_rewards[1];
            }
        }
        let done: Vec<bool> = self.slots.iter().map(|s| s.done).collect();
        Ok((rewards, done, finished))
    }

    /// Endstaende nach Endwertung (Laenge 2n; bei laufender Partie der
    /// Zwischenstand).
    fn scores(&self) -> Vec<i32> {
        self.slots
            .iter()
            .flat_map(|s| [s.game.state.players[0].score, s.game.state.players[1].score])
            .collect()
    }

    /// Sieger je Partie (-1: laeuft noch oder abgeschnitten).
    fn winners(&self) -> Vec<i64> {
        self.slots
            .iter()
            .map(|s| {
                if !s.done || s.truncated {
                    -1
                } else if s.final_rewards[0] > 0.0 {
                    0
                } else {
                    1
                }
            })
            .collect()
    }

    fn truncated(&self) -> Vec<bool> {
        self.slots.iter().map(|s| s.truncated).collect()
    }

    fn errors(&self) -> Vec<Option<String>> {
        self.slots.iter().map(|s| s.error.clone()).collect()
    }

    fn seeds(&self) -> Vec<u64> {
        self.slots.iter().map(|s| s.seed).collect()
    }

    fn first_players(&self) -> Vec<usize> {
        self.slots.iter().map(|s| s.first_player).collect()
    }

    /// Zaehler je Partie: Agenten-Entscheide, erzwungene, ID-Kollisionen
    /// (gesamt und davon in der Tiling-Phase), Stapel-Ziehungen (gesamt,
    /// davon aus eigenem bzw. fremdem bekannten Rueckgabeblock).
    fn stats_json(&self) -> String {
        json!({
            "decisions": self.slots.iter().map(|s| s.decisions).collect::<Vec<_>>(),
            "forced": self.slots.iter().map(|s| s.forced).collect::<Vec<_>>(),
            "id_collisions": self.slots.iter().map(|s| s.id_collisions).collect::<Vec<_>>(),
            "tiling_id_collisions": self.slots.iter().map(|s| s.tiling_id_collisions).collect::<Vec<_>>(),
            "stack_slot_id_collisions": self.slots.iter().map(|s| s.stack_slot_id_collisions).collect::<Vec<_>>(),
            "stack_slot_states_by_drawn": self.slots.iter().map(|s| s.stack_slot_states_by_drawn.to_vec()).collect::<Vec<_>>(),
            "stack_draws": self.slots.iter().map(|s| s.stack_draws).collect::<Vec<_>>(),
            "stack_draws_own_block": self.slots.iter().map(|s| s.stack_draws_own_block).collect::<Vec<_>>(),
            "stack_draws_foreign_block": self.slots.iter().map(|s| s.stack_draws_foreign_block).collect::<Vec<_>>(),
        })
        .to_string()
    }

    /// Exaktes Zustands-JSON (`serialize::state_to_json_exact`, wie
    /// `PyGame.state_json_exact`, py.rs:274) -- fuer den Paritaetstest.
    fn state_json_exact(&self, i: usize) -> PyResult<String> {
        self.check_index(i)?;
        Ok(crate::serialize::state_to_json_exact(&self.slots[i].game.state, false).to_string())
    }

    /// Legale Entscheidungen von Partie `i` als JSON-Liste `{"id", "kind", ..., "env"}`.
    fn legal_actions_json(&self, i: usize) -> PyResult<String> {
        self.check_index(i)?;
        let s = &self.slots[i];
        let actor = s.to_move().max(0) as usize;
        let list: Vec<Value> = s
            .choices
            .iter()
            .map(|(id, c)| {
                let mut v = choice_to_json(&s.game.state, c, actor, s.pending_start);
                v["id"] = json!(id);
                v
            })
            .collect();
        Ok(Value::Array(list).to_string())
    }

    /// Im letzten `step` (bzw. `reset`) angewandte Entscheidungen von Partie
    /// `i`, inkl. erzwungener (nur mit `record_applied=True`, sonst leer).
    fn last_applied_json(&self, i: usize) -> PyResult<String> {
        self.check_index(i)?;
        Ok(Value::Array(self.slots[i].applied_log.clone()).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::seq::IndexedRandom;

    const STOP_ID: usize = crate::features::DRAW_STACK_STOP_ACTION_ID;

    /// Zufaellige legale IDs bis Partieende; prueft Maske gegen Entscheidungen,
    /// Ende mit Belohnung +1/-1 und keinen Abbruch.
    fn play_random(seed: u64, extended: bool, skip_forced: bool, start_by_policy: bool) -> GameSlot {
        let mut slot = GameSlot::new(0, 0, extended);
        slot.reset(seed, (seed % 2) as usize, extended, skip_forced, start_by_policy, false);
        let mut rng = StdRng::seed_from_u64(seed ^ 0x5EED);
        let mut guard = 0;
        while !slot.done {
            guard += 1;
            assert!(guard < 10_000, "Seed {seed}: Partie endet nicht");
            let mut ids: Vec<usize> = slot.choices.iter().map(|(id, _)| *id).collect();
            ids.sort_unstable();
            ids.dedup();
            assert!(!ids.is_empty(), "Seed {seed}: keine legale ID");
            assert!(ids.iter().all(|&id| id < NUM_ACTIONS), "Seed {seed}: ID ausserhalb des Raums");
            let id = *ids.choose(&mut rng).unwrap();
            slot.step(id, skip_forced, start_by_policy, false);
        }
        slot
    }

    #[test]
    fn random_games_finish_with_wdl_reward() {
        for seed in 0..6u64 {
            for &extended in &[false, true] {
                let slot = play_random(seed, extended, seed % 2 == 0, seed % 3 != 0);
                assert!(!slot.truncated, "Seed {seed} ext={extended}: abgebrochen: {:?}", slot.error);
                assert_eq!(slot.game.state.phase, Phase::Final);
                let r = slot.final_rewards;
                assert!((r[0] == 1.0 && r[1] == -1.0) || (r[0] == -1.0 && r[1] == 1.0), "Belohnung {r:?}");
                let w = determine_winner(&slot.game.state);
                assert_eq!(r[w], 1.0);
            }
        }
    }

    #[test]
    fn same_seed_same_choices_same_state() {
        let a = play_random(11, true, true, true);
        let b = play_random(11, true, true, true);
        assert_eq!(
            crate::serialize::state_to_json_exact(&a.game.state, false),
            crate::serialize::state_to_json_exact(&b.game.state, false)
        );
    }

    #[test]
    fn start_matches_pygame_start_state() {
        // Spiegel von `PyGame::new` (py.rs:164-167): gleicher Seed -> gleicher Zustand.
        let seed = 4242u64;
        let slot = GameSlot::new(seed, 1, false);
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = sample_valid_scoring_ids(3, &mut rng);
        let game = Game::start(["P1".to_string(), "P2".to_string()], 1, ids, &mut rng);
        assert_eq!(
            crate::serialize::state_to_json_exact(&slot.game.state, false),
            crate::serialize::state_to_json_exact(&game.state, false)
        );
    }

    #[test]
    fn drafting_ids_match_json_path() {
        // Maske ueber `action_to_id_direct` gegen den JSON-Pfad
        // `features::action_to_id(action_to_env_dict(..))` (die Trainingsmaske).
        let mut slot = GameSlot::new(0, 0, true);
        slot.reset(7, 0, true, false, true, false);
        let mut rng = StdRng::seed_from_u64(99);
        let mut checked = 0;
        while !slot.done && checked < 400 {
            if slot.phase_code() == PHASE_DRAFTING {
                for (id, c) in &slot.choices {
                    if let Choice::Draft(a) = c {
                        let env = crate::self_play::action_to_env_dict(&slot.game.state, a);
                        // Ausnahme Stapelplatten-Wahl: ID ohne Deckel
                        // (`features::draw_stack_slot_action_id`) aus denselben
                        // env-Feldern, die `action_to_id` liest.
                        let want = match a {
                            Action::ChooseDrawStackSlot(_) => crate::features::draw_stack_slot_action_id(
                                env["pending_index"].as_u64().unwrap() as usize,
                                env["slot_row"].as_u64().unwrap() as usize,
                                env["slot_col"].as_u64().unwrap() as usize,
                            ),
                            _ => crate::features::action_to_id(&env),
                        };
                        assert_eq!(*id, want, "Aktion {a:?}");
                        checked += 1;
                    }
                }
            }
            let ids: Vec<usize> = slot.choices.iter().map(|(id, _)| *id).collect();
            let id = *ids.choose(&mut rng).unwrap();
            slot.step(id, false, true, false);
        }
        assert!(checked > 0);
    }

    /// Tiling-Zellen-ID: (a) keine Kollision in der Tiling-Phase ueber viele
    /// Zufallspartien, (b) jede Platzierungs-ID rechnet auf (Musterreihe,
    /// Zielzelle) ihrer `TilingAction` zurueck. Gegenprobe: die alte
    /// `action_to_id`-Abbildung haette in denselben Zustaenden kollidiert
    /// (sonst waere der Test blind).
    #[test]
    fn tiling_cell_ids_are_collision_free_and_decode_to_target_cell() {
        let mut tiling_states = 0u64;
        let mut placements_checked = 0u64;
        let mut old_id_collisions = 0u64;
        for seed in 0..60u64 {
            let extended = seed % 2 == 0;
            let mut slot = GameSlot::new(0, 0, extended);
            slot.reset(seed, (seed % 2) as usize, extended, false, seed % 3 != 0, false);
            let mut rng = StdRng::seed_from_u64(seed ^ 0x711E);
            let mut guard = 0;
            while !slot.done {
                guard += 1;
                assert!(guard < 10_000, "Seed {seed}: Partie endet nicht");
                if slot.phase_code() == PHASE_TILING {
                    tiling_states += 1;
                    let mut seen = std::collections::HashSet::new();
                    let mut old_seen = std::collections::HashSet::new();
                    for (id, c) in &slot.choices {
                        assert!(seen.insert(*id), "Seed {seed}: Tiling-ID {id} doppelt");
                        if let Choice::TilingPlace(ta) = c {
                            placements_checked += 1;
                            let (pr, r6, c6) = crate::features::tiling_cell_from_action_id(*id)
                                .unwrap_or_else(|| panic!("Seed {seed}: ID {id} nicht im Zellenbereich"));
                            assert_eq!(pr, ta.pattern_row, "Seed {seed}: {ta:?}");
                            assert_eq!((r6, c6), tiling_target_cell(ta), "Seed {seed}: {ta:?}");
                            assert!(*id <= 225, "Seed {seed}: ID {id}");
                            let old = crate::features::action_to_id(&json!({
                                "type": "tiling", "pattern_row": ta.pattern_row,
                                "slot_row": ta.slot_row, "slot_col": ta.slot_col,
                            }));
                            if !old_seen.insert(old) {
                                old_id_collisions += 1;
                            }
                        }
                    }
                }
                let ids: Vec<usize> = slot.choices.iter().map(|(id, _)| *id).collect();
                let id = *ids.choose(&mut rng).unwrap();
                slot.step(id, false, seed % 3 != 0, false);
            }
            assert!(!slot.truncated, "Seed {seed}: abgebrochen: {:?}", slot.error);
            assert_eq!(slot.tiling_id_collisions, 0, "Seed {seed}");
        }
        assert!(tiling_states > 0 && placements_checked > 0);
        assert!(old_id_collisions > 0, "Gegenprobe blind: alte IDs kollidierten nie");
        eprintln!(
            "tiling_cell_ids: {tiling_states} Tiling-Zustaende, {placements_checked} Platzierungen, \
             alte Abbildung haette {old_id_collisions} Kollisionen gehabt"
        );
    }

    /// Prueft die Stapelplatten-Wahlen EINES Zustands (Test unten).
    fn check_stack_slot_state(slot: &GameSlot, by_drawn: &mut [u64], checked: &mut u64, old_coll: &mut u64, ctx: &str) {
        let st = &slot.game.state;
        let mut seen = std::collections::HashSet::new();
        let mut old_seen = std::collections::HashSet::new();
        let mut any = false;
        for (id, c) in &slot.choices {
            if let Choice::Draft(Action::ChooseDrawStackSlot(m)) = c {
                any = true;
                *checked += 1;
                assert!(seen.insert(*id), "{ctx}: Stapel-Slot-ID {id} doppelt");
                let (p, r, cc) = crate::features::draw_stack_slot_from_action_id(*id)
                    .unwrap_or_else(|| panic!("{ctx}: ID {id} nicht im Stapel-Slot-Bereich"));
                let mut ids: Vec<usize> = st.pending_stack_draw.iter().map(|t| t.tile_id).collect();
                ids.sort_unstable();
                ids.dedup();
                assert_eq!(ids[p], m.chosen_id, "{ctx}: {m:?}");
                assert_eq!((r, cc), (m.slot_row, m.slot_col), "{ctx}: {m:?}");
                assert!((10..=171).contains(id), "{ctx}: ID {id}");
                let old = crate::self_play::action_to_id_direct(st, &Action::ChooseDrawStackSlot(m.clone()));
                if !old_seen.insert(old) {
                    *old_coll += 1;
                }
            }
        }
        if any {
            // Phasenueberladung: in diesem Teilzustand liegt keine andere legale
            // ID im Stein-Bereich 10..=273.
            for (id, c) in &slot.choices {
                if !matches!(c, Choice::Draft(Action::ChooseDrawStackSlot(_))) {
                    assert!(!(10..=273).contains(id), "{ctx}: fremde ID {id} ({c:?}) im Stein-Bereich");
                }
            }
            by_drawn[st.pending_stack_draw.len()] += 1;
        }
    }

    /// Stapelplatten-Wahl-ID: (a) keine Kollision, (b) jede ID rechnet auf
    /// (`pending_index` der gewaehlten Platte, Slot) zurueck. Zufallspolitik
    /// zieht selten mehr als ein paar Platten, deshalb wird zusaetzlich je
    /// Partie an der ersten Stelle, an der ein Stapelzug beginnen kann, auf
    /// einer Kopie der GANZE Stapel nacheinander gezogen und jeder Zwischenstand
    /// geprueft. Gegenprobe: die alte `action_to_id`-Abbildung (Deckel 4) haette
    /// in denselben Zustaenden kollidiert (sonst waere der Test blind).
    #[test]
    fn draw_stack_slot_ids_are_collision_free_and_decode_to_pending_index() {
        let mut states_by_drawn = [0u64; crate::features::DRAW_STACK_SLOT_MAX_TILES + 1];
        let mut choices_checked = 0u64;
        let mut old_id_collisions = 0u64;
        let peek_id = crate::features::action_to_id(&json!({"type": "dome_stack_peek"}));
        for seed in 0..60u64 {
            let extended = seed % 2 == 0;
            let mut slot = GameSlot::new(0, 0, extended);
            slot.reset(seed, (seed % 2) as usize, extended, false, true, false);
            let mut rng = StdRng::seed_from_u64(seed ^ 0x57AC);
            let mut guard = 0;
            let mut full_draw_done = false;
            while !slot.done {
                guard += 1;
                assert!(guard < 10_000, "Seed {seed}: Partie endet nicht");
                let ctx = format!("Seed {seed} Zug {guard}");
                check_stack_slot_state(&slot, &mut states_by_drawn, &mut choices_checked, &mut old_id_collisions, &ctx);
                if !full_draw_done
                    && slot.game.state.pending_stack_draw.is_empty()
                    && slot.choices.iter().any(|(id, _)| *id == peek_id)
                {
                    full_draw_done = true;
                    let mut f = slot.fork();
                    while f.choices.iter().any(|(id, _)| *id == peek_id) {
                        f.step(peek_id, false, true, false);
                        assert!(!f.truncated, "{ctx}: Ziehen abgebrochen: {:?}", f.error);
                        let ctx = format!("{ctx} gezogen {}", f.game.state.pending_stack_draw.len());
                        // Die Wahlen stehen erst nach "stop" in der Liste.
                        let mut g = f.fork();
                        if g.choices.iter().any(|(id, _)| *id == STOP_ID) {
                            g.step(STOP_ID, false, true, false);
                        }
                        check_stack_slot_state(&g, &mut states_by_drawn, &mut choices_checked, &mut old_id_collisions, &ctx);
                        assert_eq!(g.stack_slot_id_collisions, 0, "Seed {seed}: Kopie");
                    }
                }
                let ids: Vec<usize> = slot.choices.iter().map(|(id, _)| *id).collect();
                let id = *ids.choose(&mut rng).unwrap();
                slot.step(id, false, true, false);
            }
            assert!(!slot.truncated, "Seed {seed}: abgebrochen: {:?}", slot.error);
            assert_eq!(slot.stack_slot_id_collisions, 0, "Seed {seed}");
        }
        assert!(choices_checked > 0);
        assert!(states_by_drawn[5..].iter().sum::<u64>() > 0, "keine Zustaende mit >= 5 gezogenen Platten");
        assert!(old_id_collisions > 0, "Gegenprobe blind: alte IDs kollidierten nie");
        eprintln!(
            "draw_stack_slot_ids: {choices_checked} Stapel-Wahlen, Zustaende je Zahl gezogener Platten \
             {states_by_drawn:?}, alte Abbildung haette {old_id_collisions} Kollisionen gehabt"
        );
    }

    #[test]
    fn draw_stack_slot_id_roundtrip_covers_range() {
        let mut all = std::collections::HashSet::new();
        for p in 0..crate::features::DRAW_STACK_SLOT_MAX_TILES {
            for r in 0..3 {
                for c in 0..3 {
                    let id = crate::features::draw_stack_slot_action_id(p, r, c);
                    assert!((10..=171).contains(&id));
                    assert_eq!(crate::features::draw_stack_slot_from_action_id(id), Some((p, r, c)));
                    assert!(all.insert(id));
                }
            }
        }
        assert_eq!(all.len(), 162);
        assert_eq!(crate::features::draw_stack_slot_from_action_id(9), None);
        assert_eq!(crate::features::draw_stack_slot_from_action_id(172), None);
    }

    #[test]
    fn tiling_cell_id_roundtrip_covers_range() {
        let mut all = std::collections::HashSet::new();
        for pr in 0..6 {
            for r in 0..6 {
                for c in 0..6 {
                    let id = crate::features::tiling_cell_action_id(pr, r, c);
                    assert!((10..=225).contains(&id));
                    assert_eq!(crate::features::tiling_cell_from_action_id(id), Some((pr, r, c)));
                    assert!(all.insert(id));
                }
            }
        }
        assert_eq!(all.len(), 216);
        assert_eq!(crate::features::tiling_cell_from_action_id(9), None);
        assert_eq!(crate::features::tiling_cell_from_action_id(226), None);
    }

    impl GameSlot {
        /// Unabhaengige Kopie (nur Tests): gleicher Zustand. Der RNG ist NICHT
        /// derselbe Stand (StdRng ist nicht klonbar); er wird nur bei
        /// `EndTiling`/Rundenwechsel gezogen, also nie nach einer ersten
        /// Stufe, fuer die die Kopie gebaut wird.
        fn fork(&self) -> GameSlot {
            GameSlot {
                game: Game { state: self.game.state.clone() },
                rng: StdRng::seed_from_u64(self.seed),
                seed: self.seed,
                first_player: self.first_player,
                pending_start: self.pending_start,
                stack_stopped: self.stack_stopped,
                known_drawn_mask: self.known_drawn_mask,
                stack_draws: self.stack_draws,
                stack_draws_own_block: self.stack_draws_own_block,
                stack_draws_foreign_block: self.stack_draws_foreign_block,
                choices: self.choices.clone(),
                distinct_ids: self.distinct_ids,
                done: self.done,
                truncated: self.truncated,
                error: self.error.clone(),
                final_rewards: self.final_rewards,
                decisions: self.decisions,
                forced: self.forced,
                id_collisions: self.id_collisions,
                tiling_id_collisions: self.tiling_id_collisions,
                stack_slot_id_collisions: self.stack_slot_id_collisions,
                stack_slot_states_by_drawn: self.stack_slot_states_by_drawn,
                applied_log: Vec::new(),
            }
        }

        fn observe_flat(&self, flat_width: usize) -> Vec<f32> {
            let mut p = vec![0f32; NUM_PLANES_CHANNELS * PLANE_CELLS];
            let mut f = vec![0f32; flat_width];
            let mut m = vec![0u8; NUM_ACTIONS];
            self.write_observation(&mut p, &mut f, &mut m);
            f
        }

        /// Steht nach einer ersten Stufe noch eine zweite desselben Spielers aus?
        fn in_pending_stage(&self) -> bool {
            let st = &self.game.state;
            !self.done
                && (self.pending_start.is_some()
                    || self.stack_stopped
                    || st.pending_dome_choice.is_some()
                    || st.pending_return_order.is_some()
                    || st.pending_moon_order.is_some())
        }
    }

    /// Erwarteter Basisvektor (888) der Umgebung: `state_to_features_direct`,
    /// im Zieh-Zustand vor "stop" mit gesetzten Masken-Bits der verdeckt
    /// gezogenen Platten (`hide_drawn_plate_identities`), ausser den aus dem
    /// eigenen Rueckgabeblock gezogenen (`GameSlot::known_drawn_mask`).
    fn expected_env_base(slot: &GameSlot, st: &GameState) -> Vec<f32> {
        let mut f = state_to_features_direct(st);
        for i in hidden_mask_indices(slot, st) {
            f[i] = 1.0;
        }
        f
    }

    /// Indizes der Kuppelstapel-Maske, die `hide_drawn_plate_identities` setzt
    /// (sortiert): unbekannte gezogene Platten im Zieh-Zustand vor "stop".
    fn hidden_mask_indices(slot: &GameSlot, st: &GameState) -> Vec<usize> {
        let mut v = Vec::new();
        if in_stack_draw(st) && !slot.stack_stopped {
            for t in &st.pending_stack_draw {
                if !is_known_drawn(slot.known_drawn_mask, t.tile_id) {
                    v.push(crate::features::DOME_POOL_MASK_OFFSET + t.tile_id);
                }
            }
        }
        v.sort_unstable();
        v
    }

    /// Art einer ersten Stufe, nach der eine zweite folgen kann.
    fn first_stage_kind(c: &Choice) -> Option<&'static str> {
        match c {
            Choice::StartSlot { .. } => Some("start_slot"),
            Choice::Draft(Action::ChooseDomeSlot(_)) => Some("dome_slot"),
            Choice::Draft(Action::ChooseDrawStackSlot(_)) => Some("stack_slot"),
            Choice::StackStop => Some("stack_stop"),
            Choice::Draft(Action::ChooseReturnFirst(_)) => Some("return_first"),
            Choice::Draft(Action::ChooseMoonTop(_)) => Some("moon_top"),
            Choice::Draft(Action::Stone(_)) => Some("stone"),
            _ => None,
        }
    }

    /// Gegenstueck zum Blindheitsbeleg (`tools/probes/hidden_stage_probe.py`):
    /// fuer Zufallszustaende werden ALLE legalen ersten Stufen einzeln
    /// angewandt; jede, nach der eine Zwischenstufe offen ist, muss mit dem
    /// Block (Breite 1768) einen anderen Flachvektor ergeben als jede andere
    /// erste Stufe desselben Zustands. Gezaehlt wird zusaetzlich, wie viele
    /// dieser Paare OHNE Block (888) gleich waeren -- das sind die Faelle, die
    /// der Block erst unterscheidbar macht (muss > 0 sein, sonst ist der Test
    /// blind). Zweitens: bei 888 und 936 ist der Puffer bytegleich zum
    /// Bestandsrezept (Basis bzw. Basis + E4).
    #[test]
    fn pending_block_distinguishes_first_stages_and_keeps_legacy_widths() {
        use crate::pending_stage::PENDING_STAGE_ONLY_INPUT_SIZE as W_PV;
        use std::collections::BTreeMap;
        let mut pairs: BTreeMap<&'static str, (u64, u64)> = BTreeMap::new(); // (Paare, davon ohne Block gleich)
        let mut legacy_checked = 0u64;
        let mut hidden_checked = 0u64;
        for seed in 0..40u64 {
            let mut slot = GameSlot::new(0, 0, true);
            slot.reset(seed, (seed % 2) as usize, true, false, true, false);
            let mut rng = StdRng::seed_from_u64(seed ^ 0xBEEF);
            let mut guard = 0;
            while !slot.done {
                guard += 1;
                assert!(guard < 10_000, "Seed {seed}: Partie endet nicht");
                // Bestandsbreiten: bytegleich zum Rezept vor dem Block -- AUSSER im
                // Zieh-Zustand vor "stop", wo genau die Masken-Bits der verdeckt
                // gezogenen Platten auf 1 stehen (`hide_drawn_plate_identities`).
                let hidden = in_stack_draw(&slot.game.state) && !slot.stack_stopped && !slot.done;
                if guard % 7 == 0 || hidden {
                    let actor = slot.to_move() as usize;
                    let mut st = slot.game.state.clone();
                    st.current_player = actor;
                    let raw = state_to_features_direct(&st);
                    let base = expected_env_base(&slot, &st);
                    let obs = slot.observe_flat(INPUT_SIZE);
                    assert_eq!(obs, base, "Seed {seed}: 888 veraendert");
                    let diff: Vec<usize> = (0..INPUT_SIZE).filter(|&i| obs[i] != raw[i]).collect();
                    if hidden {
                        let want = hidden_mask_indices(&slot, &st);
                        assert_eq!(diff, want, "Seed {seed}: Abweichung vom Engine-Eingang vor stop");
                        hidden_checked += 1;
                    } else {
                        assert!(diff.is_empty(), "Seed {seed}: Abweichung ausserhalb des Zieh-Zustands: {diff:?}");
                    }
                    let mut e4 = base.clone();
                    e4.extend(crate::supply_demand::supply_demand_values_direct(&st));
                    assert_eq!(slot.observe_flat(SUPPLY_DEMAND_INPUT_SIZE), e4, "Seed {seed}: 936 veraendert");
                    let pv = slot.observe_flat(W_PV);
                    assert_eq!(&pv[..INPUT_SIZE], base.as_slice(), "Seed {seed}: Basis vor dem Block veraendert");
                    legacy_checked += 1;
                }
                // Alle ersten Stufen je Art einzeln anwenden.
                let mut by_kind: BTreeMap<&'static str, Vec<(String, Vec<f32>, Vec<f32>)>> = BTreeMap::new();
                for (_id, c) in &slot.choices {
                    let Some(kind) = first_stage_kind(c) else { continue };
                    let mut f = slot.fork();
                    f.apply_choice(c.clone(), false);
                    if !f.in_pending_stage() {
                        continue;
                    }
                    let key = format!("{c:?}");
                    by_kind.entry(kind).or_default().push((key, f.observe_flat(W_PV), f.observe_flat(INPUT_SIZE)));
                }
                for (kind, v) in &by_kind {
                    for i in 0..v.len() {
                        for j in (i + 1)..v.len() {
                            if v[i].0 == v[j].0 {
                                continue;
                            }
                            assert_ne!(
                                v[i].1, v[j].1,
                                "Seed {seed}: {kind}: {} und {} ergeben denselben Eingang",
                                v[i].0, v[j].0
                            );
                            let e = pairs.entry(kind).or_insert((0, 0));
                            e.0 += 1;
                            if v[i].2 == v[j].2 {
                                e.1 += 1;
                            }
                        }
                    }
                }
                let ids: Vec<usize> = slot.choices.iter().map(|(id, _)| *id).collect();
                let id = *ids.choose(&mut rng).unwrap();
                slot.step(id, false, true, false);
            }
        }
        eprintln!(
            "pending_block: {legacy_checked} Bestandsbreiten-Proben (davon {hidden_checked} im Zieh-Zustand vor stop); \
             Paare je Art (gesamt, ohne Block gleich): {pairs:?}"
        );
        assert!(legacy_checked > 0);
        assert!(hidden_checked > 0, "kein Zieh-Zustand vor stop geprueft");
        for kind in ["start_slot", "dome_slot", "stack_slot", "return_first", "moon_top"] {
            let (n, blind) = pairs.get(kind).copied().unwrap_or((0, 0));
            assert!(n > 0, "Art {kind}: keine Paare erzeugt -- Test deckt sie nicht ab");
            if kind != "moon_top" {
                assert!(blind > 0, "Art {kind}: ohne Block nie gleich -- Gegenprobe blind");
            }
        }
    }

    /// Stapelzug in zwei Stufen (Modulkopf, `pending_stage.rs` Abschnitt
    /// "Stufe Stapelwahl nach Aufhoeren"). Je Seed an der ersten Stelle, an
    /// der ein Stapelzug beginnen kann, auf Kopien:
    /// (a) VOR "stop" ist der Eingang (Flach 888/936/1768/1816, Planes, Maske)
    ///     unabhaengig von den Vorderseiten: Zwilling mit einer gezogenen
    ///     Platte, die gegen eine TYPGLEICHE Platte aus dem unbekannten
    ///     Stapelpraefix getauscht ist (gleiche Rueckseiten, gleiche
    ///     Gesamtmenge verdeckter Platten);
    /// (b) NACH "stop" unterscheiden sich die beiden Eingaenge (Breite 1768),
    ///     Flag 151 steht, die gezogenen Platten stehen in `pending_index`-
    ///     Reihenfolge im Block;
    /// (c) im Zieh-Zustand sind nur Peek (405) und "stop" (172) legal, nach
    ///     "stop" nur Stapel-Slot-IDs (10..=171), kein Peek, kein Pass; bei
    ///     leerem Stapel ist "stop" die einzige Wahl;
    /// (d) "stop" aendert die Bestandsbreiten 888/936 nicht (bytegleich) und
    ///     den Zustand nicht.
    #[test]
    fn stack_stop_stage_hides_fronts_until_stop() {
        use crate::pending_stage::{
            FLAG_STACK_CHOICE_AFTER_STOP, PENDING_STAGE_ONLY_INPUT_SIZE as W_PV,
            PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE as W_PV_E4, PLATE_PATTERN_VALUES,
            STACK_DRAWN_PLATES_OFFSET,
        };
        let peek_id = crate::features::action_to_id(&json!({"type": "dome_stack_peek"}));
        assert_eq!(peek_id, 405);
        let widths = [INPUT_SIZE, SUPPLY_DEMAND_INPUT_SIZE, W_PV, W_PV_E4];
        let planes_of = |s: &GameSlot| {
            let mut p = vec![0f32; NUM_PLANES_CHANNELS * PLANE_CELLS];
            let mut f = vec![0f32; INPUT_SIZE];
            let mut m = vec![0u8; NUM_ACTIONS];
            s.write_observation(&mut p, &mut f, &mut m);
            (p, m)
        };
        const STACK_MASK_OFFSET: usize = crate::features::DOME_POOL_MASK_OFFSET;
        let (mut twins, mut empty_stack_checked, mut max_drawn, mut zero_diff_pairs) = (0u64, 0u64, 0usize, 0u64);
        for seed in 0..40u64 {
            let mut slot = GameSlot::new(0, 0, true);
            slot.reset(seed, (seed % 2) as usize, true, false, true, false);
            let mut rng = StdRng::seed_from_u64(seed ^ 0x5701);
            let mut guard = 0;
            let mut probed = false;
            while !slot.done && !probed {
                guard += 1;
                assert!(guard < 10_000, "Seed {seed}: Partie endet nicht");
                if slot.game.state.pending_stack_draw.is_empty() && slot.choices.iter().any(|(id, _)| *id == peek_id) {
                    probed = true;
                    let mut f = slot.fork();
                    // 1 + (seed % 3) Platten ziehen, solange es geht.
                    for _ in 0..(1 + seed % 3) {
                        if f.choices.iter().any(|(id, _)| *id == peek_id) {
                            f.step(peek_id, false, true, false);
                        }
                    }
                    assert!(!f.done && !f.truncated, "Seed {seed}: {:?}", f.error);
                    let ids: Vec<usize> = f.choices.iter().map(|(id, _)| *id).collect();
                    if !ids.contains(&STOP_ID) {
                        continue; // keine Stapelwahl moeglich (kein Slot mit legaler Rotation)
                    }
                    // (c) Zieh-Zustand: nur Peek und "stop".
                    assert!(ids.iter().all(|id| *id == peek_id || *id == STOP_ID), "Seed {seed}: {ids:?}");
                    // (a) Zwilling: gezogene Platte 0 gegen typgleiche Platte im unbekannten Praefix.
                    let mut g = f.fork();
                    let prefix = g.game.state.dome_pool_unknown_prefix_len();
                    let want = g.game.state.pending_stack_draw[0].is_special_type();
                    let j = (1..prefix).find(|&j| g.game.state.dome_tile_pool[j].is_special_type() == want);
                    if let Some(j) = j {
                        let st = &mut g.game.state;
                        let swapped = [st.pending_stack_draw[0].tile_id, st.dome_tile_pool[j].tile_id];
                        std::mem::swap(&mut st.pending_stack_draw[0], &mut st.dome_tile_pool[j]);
                        g.refresh_choices();
                        if g.choices.iter().any(|(id, _)| *id == STOP_ID) {
                            // Vor "stop" KEINE Abweichung in irgendeiner Breite. Die
                            // Kuppelstapel-Maske (features.rs, `DOME_POOL_MASK_OFFSET`)
                            // verriete die zwei getauschten Platten ohne
                            // `hide_drawn_plate_identities`; die Gegenprobe darunter
                            // zeigt, dass der Engine-Eingang sie verraet.
                            for w in widths {
                                let (a, b) = (f.observe_flat(w), g.observe_flat(w));
                                let diff: Vec<(usize, f32, f32)> =
                                    (0..w).filter(|&i| a[i] != b[i]).map(|i| (i, a[i], b[i])).collect();
                                assert!(diff.is_empty(), "Seed {seed}: Breite {w} sieht Vorderseiten vor stop: {diff:?}");
                                zero_diff_pairs += 1;
                            }
                            let (ra, rb) = (state_to_features_direct(&f.game.state), state_to_features_direct(&g.game.state));
                            let raw_diff: Vec<usize> = (0..INPUT_SIZE).filter(|&i| ra[i] != rb[i]).collect();
                            let mut want: Vec<usize> = swapped.iter().map(|id| STACK_MASK_OFFSET + id).collect();
                            want.sort_unstable();
                            assert_eq!(raw_diff, want, "Seed {seed}: Gegenprobe Engine-Eingang");
                            assert_eq!(planes_of(&f), planes_of(&g), "Seed {seed}: Planes/Maske sehen Vorderseiten vor stop");
                            let fv = f.observe_flat(W_PV);
                            assert!(fv[INPUT_SIZE + FLAG_STACK_CHOICE_AFTER_STOP..].iter().all(|x| *x == 0.0), "Seed {seed}");
                            // (b) nach "stop" verschieden.
                            let (mut f2, mut g2) = (f.fork(), g.fork());
                            f2.step(STOP_ID, false, true, false);
                            g2.step(STOP_ID, false, true, false);
                            assert_ne!(f2.observe_flat(W_PV), g2.observe_flat(W_PV), "Seed {seed}: nach stop gleich");
                            assert_ne!(f2.observe_flat(W_PV_E4), g2.observe_flat(W_PV_E4), "Seed {seed}: nach stop gleich (E4)");
                            twins += 1;
                        }
                    }
                    // (b)/(c)/(d) am Original nach "stop".
                    let before_json = crate::serialize::state_to_json_exact(&f.game.state, false);
                    let mut f2 = f.fork();
                    f2.step(STOP_ID, false, true, false);
                    assert_eq!(crate::serialize::state_to_json_exact(&f2.game.state, false), before_json, "Seed {seed}: stop aendert den Zustand");
                    assert!(!f2.choices.is_empty(), "Seed {seed}");
                    for (id, c) in &f2.choices {
                        assert!(matches!(c, Choice::Draft(Action::ChooseDrawStackSlot(_))), "Seed {seed}: nach stop {c:?}");
                        assert!((10..=171).contains(id), "Seed {seed}: ID {id}");
                    }
                    // Nach "stop" wieder bytegleich zum Engine-Eingang, vor "stop"
                    // genau um die verdeckten Masken-Bits verschieden.
                    let raw = state_to_features_direct(&f.game.state);
                    let mut e4 = raw.clone();
                    e4.extend(crate::supply_demand::supply_demand_values_direct(&f.game.state));
                    assert_eq!(f2.observe_flat(INPUT_SIZE), raw, "Seed {seed}: 888 nach stop");
                    assert_eq!(f2.observe_flat(SUPPLY_DEMAND_INPUT_SIZE), e4, "Seed {seed}: 936 nach stop");
                    assert_eq!(f.observe_flat(INPUT_SIZE), expected_env_base(&f, &f.game.state), "Seed {seed}: 888 vor stop");
                    let v = f2.observe_flat(W_PV);
                    assert_eq!(&v[..INPUT_SIZE], raw.as_slice(), "Seed {seed}: Basis nach stop");
                    assert_eq!(v[INPUT_SIZE + FLAG_STACK_CHOICE_AFTER_STOP], 1.0, "Seed {seed}: Flag fehlt");
                    let mut drawn: Vec<usize> = f2.game.state.pending_stack_draw.iter().map(|t| t.tile_id).collect();
                    drawn.sort_unstable();
                    drawn.dedup();
                    max_drawn = max_drawn.max(drawn.len());
                    let pool = crate::dome::build_dome_tile_pool();
                    for k in 0..crate::pending_stage::STACK_DRAWN_MAX_PLATES {
                        let off = INPUT_SIZE + STACK_DRAWN_PLATES_OFFSET + k * PLATE_PATTERN_VALUES;
                        let got = &v[off..off + PLATE_PATTERN_VALUES];
                        if k < drawn.len() {
                            let tile = pool.iter().find(|t| t.tile_id == drawn[k]).unwrap();
                            // Einzelplatten-Referenz: Block eines Zustands mit genau dieser Platte.
                            let st = EnvStage { start: None, stack_choice_after_stop: true, known_drawn_mask: 0 };
                            let mut one = f2.game.state.clone();
                            one.pending_stack_draw = vec![tile.clone()];
                            let want = crate::pending_stage::pending_stage_values(&one, st);
                            let w0 = STACK_DRAWN_PLATES_OFFSET;
                            assert_eq!(got, &want[w0..w0 + PLATE_PATTERN_VALUES], "Seed {seed}: Platte {k}");
                        } else {
                            assert!(got.iter().all(|x| *x == 0.0), "Seed {seed}: Position {k} belegt");
                        }
                    }
                    // Wahl nach stop setzt die Stufe zurueck.
                    let first = f2.choices[0].0;
                    f2.step(first, false, true, false);
                    assert!(!f2.stack_stopped, "Seed {seed}: Stufe nach Wahl nicht zurueckgesetzt");
                    // (c) leerer Stapel: "stop" einzige Wahl.
                    let mut h = f.fork();
                    while h.choices.iter().any(|(id, _)| *id == peek_id) {
                        h.step(peek_id, false, true, false);
                    }
                    let hid: Vec<usize> = h.choices.iter().map(|(id, _)| *id).collect();
                    if hid.contains(&STOP_ID) {
                        assert_eq!(hid, vec![STOP_ID], "Seed {seed}: leerer Stapel");
                        empty_stack_checked += 1;
                        // Ganzer Stapel gezogen: alle Platten im Block (Schranke 13).
                        let n = h.game.state.pending_stack_draw.len();
                        assert!(n <= crate::pending_stage::STACK_DRAWN_MAX_PLATES, "Seed {seed}: {n} gezogen");
                        max_drawn = max_drawn.max(n);
                        h.step(STOP_ID, false, true, false);
                        let v = h.observe_flat(W_PV);
                        let plates = &v[INPUT_SIZE + STACK_DRAWN_PLATES_OFFSET..];
                        assert_eq!(plates.iter().filter(|x| **x == 1.0).count(), 4 * n, "Seed {seed}: {n} Platten");
                    }
                    continue;
                }
                let ids: Vec<usize> = slot.choices.iter().map(|(id, _)| *id).collect();
                let id = *ids.choose(&mut rng).unwrap();
                slot.step(id, false, true, false);
            }
        }
        eprintln!(
            "stack_stop: {twins} Zwillinge, {empty_stack_checked} leere Stapel, max. gezogen {max_drawn}, \
             {zero_diff_pairs} Zwilling-Breiten-Paare ohne Abweichung vor stop"
        );
        assert!(twins >= 10, "nur {twins} Zwillinge");
        assert!(empty_stack_checked > 0);
    }

    #[test]
    fn start_observation_uses_actor_perspective() {
        // Nicht-Startspieler setzt zuerst; die Planes muessen aus SEINER Sicht kommen.
        let mut slot = GameSlot::new(0, 0, true);
        slot.reset(3, 0, true, false, true, false);
        assert_eq!(slot.phase_code(), PHASE_START_SLOT);
        assert_eq!(slot.to_move(), 1);
        let mut p = vec![0f32; NUM_PLANES_CHANNELS * PLANE_CELLS];
        let mut f = vec![0f32; INPUT_SIZE];
        let mut m = vec![0u8; NUM_ACTIONS];
        slot.write_observation(&mut p, &mut f, &mut m);
        let mut s = slot.game.state.clone();
        s.current_player = 1;
        assert_eq!(p, state_to_planes_direct(&s));
        assert!(m.iter().any(|&x| x == 1));
    }

    /// Bekannte gezogene Platten vor "stop" (`pending_stage.rs` Abschnitt
    /// "Bekannte gezogene Platten vor stop"). Im Zufallsspiel ist der Fall
    /// selten (Zaehlung im Test darunter), darum hergestellt: am ersten
    /// Zieh-Anfang je Seed wird der Wissensstand des Pools gesetzt auf
    /// [Praefix 1 | EIGENER Block 2 | FREMDER Block Rest] (Invariante
    /// `dome_pool_knowledge_is_consistent`), dann zwei Ziehungen: x0 aus dem
    /// Praefix (unbekannt), o0 aus dem eigenen Block (bekannt).
    /// (a) Zwilling U: x0 gegen eine TYPGLEICHE Platte des fremden Blocks
    ///     getauscht (der Spieler kennt nur die Vereinigungsmenge) -- Eingang in
    ///     allen Breiten, Planes und Maske gleich.
    /// (b) Zwilling K: o0 gegen eine typgleiche Platte des fremden Blocks
    ///     getauscht -- Eingang in jeder Breite verschieden; o0 steht im
    ///     Block ab Index 516, sein Masken-Bit ist NICHT verdeckt, das von x0
    ///     schon.
    /// (c) Nach "stop" ist der Bereich 516-879 wieder 0; nach der Wahl ist
    ///     die Bitmaske leer.
    #[test]
    fn known_drawn_plates_visible_before_stop() {
        use crate::pending_stage::{
            KNOWN_DRAWN_PLATES_OFFSET, PENDING_STAGE_ONLY_INPUT_SIZE as W_PV,
            PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE as W_PV_E4, PENDING_STAGE_VALUES, PLATE_PATTERN_VALUES,
            STACK_DRAWN_MAX_PLATES,
        };
        use crate::state::{dome_pool_knowledge_is_consistent, KnownPoolBlock};
        const PEEK_ID: usize = 405;
        const MASK: usize = crate::features::DOME_POOL_MASK_OFFSET;
        let widths = [INPUT_SIZE, SUPPLY_DEMAND_INPUT_SIZE, W_PV, W_PV_E4];
        let planes_mask_of = |s: &GameSlot| {
            let mut p = vec![0f32; NUM_PLANES_CHANNELS * PLANE_CELLS];
            let mut f = vec![0f32; INPUT_SIZE];
            let mut m = vec![0u8; NUM_ACTIONS];
            s.write_observation(&mut p, &mut f, &mut m);
            (p, m)
        };
        let (mut twins_u, mut twins_k, mut built) = (0u64, 0u64, 0u64);
        for seed in 0..60u64 {
            let mut slot = GameSlot::new(0, 0, true);
            slot.reset(seed, (seed % 2) as usize, true, false, true, false);
            let mut rng = StdRng::seed_from_u64(seed ^ 0x0C0D);
            let mut guard = 0;
            while !slot.done {
                guard += 1;
                assert!(guard < 10_000, "Seed {seed}");
                let st = &slot.game.state;
                if st.pending_stack_draw.is_empty()
                    && st.dome_tile_pool.len() >= 5
                    && slot.choices.iter().any(|(id, _)| *id == PEEK_ID)
                {
                    break;
                }
                let ids: Vec<usize> = slot.choices.iter().map(|(id, _)| *id).collect();
                slot.step(*ids.choose(&mut rng).unwrap(), false, true, false);
            }
            if slot.done {
                continue;
            }
            let me = slot.game.state.current_player;
            let n = slot.game.state.dome_tile_pool.len();
            slot.game.state.dome_pool_known_blocks =
                vec![KnownPoolBlock { len: 2, returner: me }, KnownPoolBlock { len: n - 3, returner: 1 - me }];
            assert!(dome_pool_knowledge_is_consistent(&slot.game.state));
            slot.refresh_choices();
            let x0 = slot.game.state.dome_tile_pool[0].clone();
            let o0 = slot.game.state.dome_tile_pool[1].clone();
            slot.step(PEEK_ID, false, true, false);
            assert_eq!(slot.known_drawn_mask, 0, "Seed {seed}: Praefix-Platte als bekannt markiert");
            assert_eq!((slot.stack_draws, slot.stack_draws_own_block), (1, 0), "Seed {seed}");
            if !slot.choices.iter().any(|(id, _)| *id == PEEK_ID) {
                continue;
            }
            slot.step(PEEK_ID, false, true, false);
            assert!(!slot.done, "Seed {seed}: {:?}", slot.error);
            assert_eq!(slot.known_drawn_mask, 1u32 << o0.tile_id, "Seed {seed}: eigene Platte nicht bekannt");
            assert_eq!((slot.stack_draws, slot.stack_draws_own_block, slot.stack_draws_foreign_block), (2, 1, 0));
            assert!(in_stack_draw(&slot.game.state) && !slot.stack_stopped);
            built += 1;
            // Eingang des Originals: o0 sichtbar, x0 verdeckt.
            let v = slot.observe_flat(W_PV);
            let raw = state_to_features_direct(&slot.game.state);
            assert_eq!(v[MASK + x0.tile_id], 1.0, "Seed {seed}: x0 nicht verdeckt");
            assert_eq!(v[MASK + o0.tile_id], raw[MASK + o0.tile_id], "Seed {seed}: o0 verdeckt");
            assert_eq!(v[MASK + o0.tile_id], 0.0, "Seed {seed}: o0 noch im Pool?");
            let mut one = slot.game.state.clone();
            one.pending_stack_draw = vec![o0.clone()];
            let st1 = EnvStage { start: None, stack_choice_after_stop: false, known_drawn_mask: 1u32 << o0.tile_id };
            let want = crate::pending_stage::pending_stage_values(&one, st1);
            let k0 = KNOWN_DRAWN_PLATES_OFFSET;
            assert_eq!(&v[INPUT_SIZE + k0..INPUT_SIZE + k0 + PLATE_PATTERN_VALUES], &want[k0..k0 + PLATE_PATTERN_VALUES]);
            assert_eq!(v[INPUT_SIZE + k0..].iter().filter(|x| **x == 1.0).count(), 4, "Seed {seed}: genau eine bekannte Platte");
            assert!(v[INPUT_SIZE..INPUT_SIZE + k0].iter().all(|x| *x == 0.0), "Seed {seed}: Stufe vor 516 belegt");
            assert_eq!(v.len(), INPUT_SIZE + PENDING_STAGE_VALUES);
            let foreign_start = 1; // Pool nach zwei Ziehungen: [o1 | fremder Block]
            let pool_len = slot.game.state.dome_tile_pool.len();
            // (a) Zwilling U.
            let ju = (foreign_start..pool_len)
                .find(|&j| slot.game.state.dome_tile_pool[j].is_special_type() == x0.is_special_type());
            if let Some(j) = ju {
                let mut g = slot.fork();
                let pos = g.game.state.pending_stack_draw.iter().position(|t| t.tile_id == x0.tile_id).unwrap();
                let st = &mut g.game.state;
                std::mem::swap(&mut st.pending_stack_draw[pos], &mut st.dome_tile_pool[j]);
                g.refresh_choices();
                for w in widths {
                    let (a, b) = (slot.observe_flat(w), g.observe_flat(w));
                    let diff: Vec<usize> = (0..w).filter(|&i| a[i] != b[i]).collect();
                    assert!(diff.is_empty(), "Seed {seed}: Breite {w} sieht die unbekannte Platte: {diff:?}");
                }
                assert_eq!(planes_mask_of(&slot), planes_mask_of(&g), "Seed {seed}: Planes/Maske");
                twins_u += 1;
            }
            // (b) Zwilling K.
            let jk = (foreign_start..pool_len)
                .find(|&j| slot.game.state.dome_tile_pool[j].is_special_type() == o0.is_special_type());
            if let Some(j) = jk {
                let mut g = slot.fork();
                let pos = g.game.state.pending_stack_draw.iter().position(|t| t.tile_id == o0.tile_id).unwrap();
                let other = g.game.state.dome_tile_pool[j].tile_id;
                let st = &mut g.game.state;
                std::mem::swap(&mut st.pending_stack_draw[pos], &mut st.dome_tile_pool[j]);
                g.known_drawn_mask = 1u32 << other;
                g.refresh_choices();
                for w in widths {
                    assert_ne!(slot.observe_flat(w), g.observe_flat(w), "Seed {seed}: Breite {w} sieht die bekannte Platte nicht");
                }
                twins_k += 1;
            }
            // (c) nach "stop" ist der Bereich 0, nach der Wahl die Maske leer.
            if slot.choices.iter().any(|(id, _)| *id == STOP_ID) {
                let mut f2 = slot.fork();
                f2.step(STOP_ID, false, true, false);
                let v2 = f2.observe_flat(W_PV);
                assert!(v2[INPUT_SIZE + KNOWN_DRAWN_PLATES_OFFSET..].iter().all(|x| *x == 0.0), "Seed {seed}: nach stop belegt");
                assert_eq!(&v2[..INPUT_SIZE], raw.as_slice(), "Seed {seed}: Basis nach stop");
                let first = f2.choices[0].0;
                f2.step(first, false, true, false);
                if f2.game.state.pending_stack_draw.is_empty() {
                    assert_eq!(f2.known_drawn_mask, 0, "Seed {seed}: Maske nach der Wahl");
                }
            }
            assert!(STACK_DRAWN_MAX_PLATES * PLATE_PATTERN_VALUES + KNOWN_DRAWN_PLATES_OFFSET == PENDING_STAGE_VALUES);
        }
        eprintln!("known_drawn: {built} hergestellte Zustaende, {twins_u} Zwillinge U, {twins_k} Zwillinge K");
        assert!(twins_u >= 10 && twins_k >= 10, "zu wenige Zwillinge: U {twins_u}, K {twins_k}");
    }

    /// Haeufigkeit im Zufallsspiel (Auftrag Punkt 3): Ziehungen aus eigenem
    /// bzw. fremdem bekannten Rueckgabeblock, Grundmenge alle angewandten
    /// `DrawStackPeek` beider Sitze, Einheit Ziehungen. Nur Zaehlung (eprintln),
    /// plus Konsistenz: eigene + fremde <= alle.
    #[test]
    fn known_block_draw_frequency_random_play() {
        let (mut draws, mut own, mut foreign, mut games) = (0u64, 0u64, 0u64, 0u64);
        for seed in 0..200u64 {
            let slot = play_random(seed, true, false, true);
            draws += slot.stack_draws;
            own += slot.stack_draws_own_block;
            foreign += slot.stack_draws_foreign_block;
            games += 1;
            assert!(slot.stack_draws_own_block + slot.stack_draws_foreign_block <= slot.stack_draws);
        }
        eprintln!(
            "known_block_draw_frequency: {games} Zufallspartien, {draws} Ziehungen, \
             davon {own} aus eigenem Block, {foreign} aus fremdem Block"
        );
    }
}
