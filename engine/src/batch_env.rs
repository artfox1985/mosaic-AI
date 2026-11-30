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
//! STAPELZUG IN ZWEI STUFEN: im Zieh-Zustand (`pending_stack_draw` nicht leer,
//! keine Rotation/Rueckgabe/Mond offen) sind nur `DrawStackPeek` (405, falls
//! der Stapel nicht leer ist) und "stop" (`features::DRAW_STACK_STOP_ACTION_ID`,
//! 172) legal; nach "stop" nur die Stapel-Slot-IDs. Grund: die Regel deckt die
//! Vorderseiten erst beim Aufhoeren auf (docs/engine_manual.md Abschnitt 4A);
//! der Zwischenstufen-Block zeigt sie darum erst nach "stop" (`pending_stage.rs`).
//! Bietet die Engine im Zieh-Zustand keine Stapelwahl an (kein freier Slot mit
//! legaler Rotation), gibt es kein "stop" (`DrawStackPeek` und/oder der
//! `Pass`-Rueckfall). SEIT K2 (2026-11-30, `PREREG_entity_search_generations.md`
//! par.3) ist "stop" der ENGINE-Zug `Action::StopDrawStack` (Engine-ID 414): die
//! Umgebung setzt fuer ihre Sitze das Tor `GameState::stack_stop_node` und zeigt
//! den Zug nach aussen weiter unter 172 (Maske Breite 414, ID-Strom und
//! Beobachtung bytegleich zum Stand davor, Test
//! `env_observation_mask_and_id_stream_parity_k2`). Vorher war "stop" eine
//! eigene Umgebungs-Stufe ohne Engine-Zug.
//!
//! CHIP-VOLLENDUNG IN STUFEN (nur hier, nicht in der Engine; Nutzer-Entscheid
//! 2026-11-24 "das sollte nicht gierig gewaehlt werden"): die Engine waehlt bei
//! `TilingMove::UseChips` die Chips gierig (`round_end::greedy_chip_alloc`).
//! Hier waehlt die Policy erst die Reihe (ID 395 + Reihe, legal wie bisher:
//! `can_complete_row_with_chips` findet genau dann eine Allokation, wenn es
//! irgendeine gueltige gibt, Test `greedy_finds_allocation_iff_any_exists`),
//! dann die Chips EINZELN (`GameSlot::pending_chips`, IDs
//! `features::chip_pick_action_id`, eine ID je Chip-Art = Farbsignatur). Legal
//! ist je Schritt jede Art aus der Resthand, mit der die Auswahl noch zu einer
//! gueltigen Allokation ergaenzt werden kann (`round_end::chip_selection_completable`).
//! Ist die Auswahl gueltig und nicht mehr erweiterbar, wird sie sofort
//! angewandt; ist sie gueltig und noch erweiterbar (z.B. 2 farbgleiche bei
//! einem fehlenden Feld, dazu waere ein dritter beliebiger erlaubt), ist
//! zusaetzlich "Abschluss" (`features::CHIP_FINISH_ACTION_ID`) legal.
//! Angewandt wird ueber `round_end::apply_bonus_chips_with` (dieselbe
//! Regelpruefung), je Art die Chips mit den kleinsten Hand-Indizes; stimmt die
//! Auswahl mit der gierigen ueberein, ist der Folgezustand bytegleich zu
//! `apply_bonus_chips_to_row`. Tessa, Suche, Loeser, `action_to_id` und
//! `NUM_ACTIONS` sind unberuehrt.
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
//!   `Game::apply_single_tiling` / `Game::apply_tiling`; Chip-Allokation per
//!   `round_end::apply_bonus_chips_with` (Abschnitt oben).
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
//! Block (`supply_demand_values_direct`), bei Modellbreite 1790/1838 plus
//! Zwischenstufen-Block (`pending_stage.rs`, hier MIT der Startsetzungs-Stufe
//! aus `GameSlot::pending_start` und der Stapel-Stufe aus
//! `GameState::stack_draw_stopped`, den vor "stop" bekannten gezogenen Platten
//! aus `GameState::known_drawn_mask` und der Chip-Stufe aus
//! `GameSlot::pending_chips`; Start- und Chip-Stufe stehen nicht im `GameState`), auf die
//! MODELL-Breite gekuerzt wie
//! `net.rs::build_inputs` (nie aufgefuellt). Ego-Perspektive des Spielers am
//! Zug. Zwei Abweichungen: (1) bei der Startsetzung des Nicht-Startspielers
//! wird die Beobachtung auf einer Kopie mit `current_player` = setzender
//! Spieler gebaut, sonst saehe er das Brett aus Sicht des Gegners (siehe
//! Bericht P0). (2) Im Zieh-Zustand VOR "stop" stehen in der
//! Kuppelstapel-Maske des Basisvektors die Bits der verdeckt gezogenen Platten
//! auf 1, AUSSER fuer Platten, die der Ziehende aus seinem eigenen
//! Rueckgabeblock gezogen hat. Seit K2 macht das der Engine-Feature-Bauer
//! selbst (`features::state_to_features_direct`, umgezogen aus der frueheren
//! `hide_drawn_plate_identities` hier), fuer jede Seite mit gesetztem Tor
//! `stack_stop_node`; der Umgebungs-Eingang ist damit bytegleich zum
//! Engine-Eingang derselben Seite.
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
use crate::board::PlayerBoard;
use crate::features::{bonus_chip_kind_from_sig, bonus_chip_kind_sig, chip_pick_action_id, BONUS_CHIP_KINDS, CHIP_FINISH_ACTION_ID};
use crate::round_end::{
    apply_bonus_chips_with, can_complete_row_with_chips, chip_selection_completable, chip_sig, chips_complete,
    generate_tiling_actions, greedy_chip_alloc, row_has_open_matching_slot, TilingAction,
};
use crate::tile::TileColor;
use crate::scoring::sample_valid_scoring_ids;
use crate::state::{GameState, Phase};
use crate::pending_stage::{
    flat_blocks, EnvStage, PendingChipChoice, PendingStartChoice, PENDING_STAGE_ONLY_INPUT_SIZE,
    PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE,
};
use crate::supply_demand::SUPPLY_DEMAND_INPUT_SIZE;

/// Breite der Umgebungs-Maske: FEST 414 (K2, Entscheidung 7). Der Engine-Raum
/// ist seit K2 415 breit (`net_mcts::NUM_ACTIONS`), aber "aufhoeren" (414)
/// erscheint hier unter der phasenueberladenen ID 172, alle anderen IDs sind
/// < 414. PPO-Checkpoints und der Python-Spiegel bleiben damit gueltig.
const NUM_ACTIONS: usize = 414;
const _: () = assert!(crate::features::DRAW_STACK_STOP_ACTION_ID < NUM_ACTIONS);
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
    /// Seit K2 einschliesslich `Action::StopDrawStack` ("aufhoeren", hier unter
    /// ID `features::DRAW_STACK_STOP_ACTION_ID`), das vorher ein eigener
    /// Umgebungs-Fall `StackStop` ohne Engine-Zug war.
    Draft(Action),
    TilingPlace(TilingAction),
    /// Chip-Vollendung Stufe 1: Reihe waehlen (ID 395 + Reihe, wie
    /// `action_to_id`). Aendert den `GameState` nicht, oeffnet die
    /// Chip-Zwischenstufe (`GameSlot::pending_chips`).
    TilingChips { pattern_row: usize },
    /// Chip-Zwischenstufe: einen Chip der Art `kind` (`features::bonus_chip_kind_from_sig`)
    /// zur Auswahl nehmen (ID `features::chip_pick_action_id`).
    ChipPick { kind: usize },
    /// Chip-Zwischenstufe: die gewaehlte (gueltige, noch erweiterbare) Auswahl
    /// anwenden (ID `features::CHIP_FINISH_ACTION_ID`).
    ChipFinish,
    TilingEnd,
}

/// Chip-Zwischenstufe nach der Reihenwahl (nur `BatchEnv`, nicht im
/// `GameState`): Zielreihe und die bisher gewaehlten Chips als Zaehler je
/// Chip-Art. Derselbe Typ geht als `EnvStage::chips` in den Zwischenstufen-Block.
type PendingChips = PendingChipChoice;

/// Chip-Art jedes Chips der Hand (Index wie `player.bonus_chips`); `None` fuer
/// eine Signatur ausserhalb der 15 Arten (kommt im Vorrat nicht vor).
fn hand_chip_kinds(player: &PlayerBoard) -> Vec<Option<usize>> {
    player.bonus_chips.iter().map(|c| bonus_chip_kind_from_sig(chip_sig(c))).collect()
}

/// Traegt eine Chip-Art die Reihenfarbe (zweifarbige zaehlen, wenn eine der
/// beiden passt; docs/engine_manual.md "Spending Bonuschips")?
fn kind_carries(kind: usize, color: TileColor) -> bool {
    bonus_chip_kind_sig(kind).map(|m| m & (1u8 << (color as u8)) != 0).unwrap_or(false)
}

/// Optionen der Chip-Zwischenstufe: (legale Chip-Arten fuer den naechsten
/// Einzelschritt, ist die bisherige Auswahl schon eine gueltige Allokation).
/// Legal ist eine Art genau dann, wenn noch ein Chip dieser Art in der Hand
/// liegt (abzueglich der gewaehlten) und die Auswahl danach noch zu einer
/// gueltigen Allokation ergaenzt werden kann (`round_end::chip_selection_completable`,
/// dieselbe Regel wie `round_end::chips_complete`). `None`, wenn die Reihe
/// nicht (mehr) per Chips komplettierbar ist.
fn chip_stage_options(player: &PlayerBoard, pc: &PendingChips) -> Option<(Vec<usize>, bool)> {
    let row = player.pattern_lines.get(pc.pattern_row)?;
    let color = match row.color {
        Some(c) if !row.tiles.is_empty() => c,
        _ => return None,
    };
    let missing = row.spaces_left();
    if missing == 0 || (pc.pattern_row as i32) < player.tiled_max_row {
        return None;
    }
    let mut hand = [0usize; BONUS_CHIP_KINDS];
    for k in hand_chip_kinds(player).into_iter().flatten() {
        hand[k] += 1;
    }
    let (mut s, mut cb, mut rest, mut rest_cb) = (0usize, 0usize, 0usize, 0usize);
    for k in 0..BONUS_CHIP_KINDS {
        let c = pc.chosen[k] as usize;
        if c > hand[k] {
            return None;
        }
        let carries = kind_carries(k, color);
        s += c;
        rest += hand[k] - c;
        if carries {
            cb += c;
            rest_cb += hand[k] - c;
        }
    }
    let mut legal = Vec::new();
    for k in 0..BONUS_CHIP_KINDS {
        if hand[k] <= pc.chosen[k] as usize {
            continue;
        }
        let carr = kind_carries(k, color) as usize;
        if chip_selection_completable(s + 1, cb + carr, missing, rest - 1, rest_cb - carr) {
            legal.push(k);
        }
    }
    Some((legal, chips_complete(s, cb, missing)))
}

/// Hand-Indizes einer Auswahl: je Chip-Art die `chosen[k]` Chips mit den
/// KLEINSTEN Indizes. Genau so verbraucht die gierige Regel
/// (`round_end::greedy_chip_indices` nimmt stets die ersten passenden Chips der
/// Resthand), d.h. stimmt die Auswahl als Mehrfachmenge mit der gierigen
/// ueberein, ist auch der Folgezustand (Resthand samt Reihenfolge und
/// `chip_id`) derselbe.
fn chip_selection_indices(player: &PlayerBoard, chosen: &[u8; BONUS_CHIP_KINDS]) -> Vec<usize> {
    let mut left = *chosen;
    let mut out = Vec::new();
    for (i, k) in hand_chip_kinds(player).into_iter().enumerate() {
        if let Some(k) = k {
            if left[k] > 0 {
                left[k] -= 1;
                out.push(i);
            }
        }
    }
    out
}

/// Auswahl als Zaehler je Chip-Art aus Hand-Indizes (fuer den Vergleich mit
/// der gierigen Allokation).
fn chip_counts_of(player: &PlayerBoard, indices: &[usize]) -> [u8; BONUS_CHIP_KINDS] {
    let kinds = hand_chip_kinds(player);
    let mut out = [0u8; BONUS_CHIP_KINDS];
    for &i in indices {
        if let Some(Some(k)) = kinds.get(i) {
            out[*k] += 1;
        }
    }
    out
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

/// FRUEHER: `hide_drawn_plate_identities` (nur `BatchEnv`, Nutzer-Entscheid
/// 2026-11-23 "Ja, nur BatchEnv"). Seit K2 (2026-11-30) im Engine-Feature-Bauer
/// (`features::state_to_features_direct` ueber
/// `GameState::hidden_drawn_tile_ids`), damit Suche und Umgebung denselben
/// Eingang sehen. Die Begruendung unten gilt unveraendert fuer die Engine-Stelle.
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
/// Vor K2 war der Umgebungs-Eingang in genau diesen Zustaenden NICHT bytegleich
/// zum Engine-Eingang; seit K2 ist er es fuer jede Seite mit Tor.
///
/// Steht `tile_id` in der Bitmaske der bekannten gezogenen Platten? (Tests.)
#[cfg(test)]
fn is_known_drawn(known_mask: u32, tile_id: usize) -> bool {
    tile_id < 32 && known_mask & (1u32 << tile_id) != 0
}

/// Herkunft der OBERSTEN Platte von `dome_tile_pool`, VOR einer Ziehung
/// gelesen. Seit K2 in der Engine (`GameState::dome_pool_top_returner`, dort
/// fuehrt `execute_draw_stack_peek` die Herkunft je gezogener Platte); hier nur
/// noch fuer die Zaehler `stack_draws_own_block`/`stack_draws_foreign_block`.
fn top_of_pool_returner(state: &GameState) -> Option<usize> {
    state.dome_pool_top_returner()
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
///
/// Chip-Zwischenstufe: `kind` `chip_pick` (ID `features::chip_pick_action_id`,
/// Feld `chip_kind` und `colors`) und `chip_finish` (ID
/// `features::CHIP_FINISH_ACTION_ID`), beide mit der Zielreihe aus
/// `pending_chips`; `env.type` `chip_pick`/`chip_finish` kennt `action_to_id`
/// NICHT. Wird dabei eine Allokation angewandt, haengt `GameSlot::apply_choice`
/// an den Protokolleintrag `applied_chips` an (Reihe, Hand-Indizes VOR dem
/// Anwenden, `greedy` = gleich der gierigen Allokation).
fn choice_to_json(
    state: &GameState,
    choice: &Choice,
    player: usize,
    pending_start: Option<(usize, usize, usize, usize)>,
    pending_chips: Option<PendingChips>,
) -> Value {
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
                // Seit K2 ein Engine-Zug; dasselbe Protokoll-Schema wie der
                // fruehere Umgebungs-Fall `StackStop` (env.type `dome_stack_stop`).
                Action::StopDrawStack => json!({ "kind": "stack_stop" }),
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
        Choice::TilingChips { pattern_row } => json!({
            "kind": "use_chips", "player": player, "pattern_row": pattern_row,
            "env": {"type": "use_chips", "player": player, "pattern_row": pattern_row},
        }),
        Choice::ChipPick { kind } => {
            let colors: Vec<&str> = TileColor::NORMAL
                .iter()
                .filter(|c| bonus_chip_kind_sig(*kind).map(|m| m & (1u8 << (**c as u8)) != 0).unwrap_or(false))
                .map(|c| c.value())
                .collect();
            json!({
                "kind": "chip_pick", "player": player, "chip_kind": kind, "colors": colors,
                "pattern_row": pending_chips.map(|p| p.pattern_row),
                "env": {"type": "chip_pick", "chip_kind": kind},
            })
        }
        Choice::ChipFinish => json!({
            "kind": "chip_finish", "player": player,
            "pattern_row": pending_chips.map(|p| p.pattern_row),
            "env": {"type": "chip_finish"},
        }),
        Choice::TilingEnd => json!({
            "kind": "end_tiling", "player": player,
            "env": {"type": "end_tiling"},
        }),
    }
}

/// Phasen-Bits der Tessa-Maske (`GameSlot::tessa_phase_mask`).
const TESSA_PHASE_START: u8 = 1;
const TESSA_PHASE_DRAFTING: u8 = 2;
const TESSA_PHASE_TILING: u8 = 4;
const TESSA_ALL_PHASES: u8 = TESSA_PHASE_START | TESSA_PHASE_DRAFTING | TESSA_PHASE_TILING;

/// Eine Partie der Umgebung.
struct GameSlot {
    game: Game,
    /// Partie-RNG, exakt die Rolle von `PyGame::rng` (Start + `EndTiling`).
    rng: StdRng,
    seed: u64,
    first_player: usize,
    /// Offene Startsetzung nach Stufe 1: (Spieler, Platte, Zeile, Spalte).
    pending_start: Option<(usize, usize, usize, usize)>,
    /// Chip-Zwischenstufe nach der Reihenwahl (`Choice::TilingChips`): Zielreihe
    /// und gewaehlte Chips; nur noch Chip-Einzelwahlen (und ggf. Abschluss)
    /// legal. `None`, sobald die Allokation angewandt ist.
    pending_chips: Option<PendingChips>,
    /// Angewandte Chip-Einzelwahlen (`Choice::ChipPick`, inkl. erzwungener).
    chip_picks: u64,
    /// Angewandte Abschluss-Aktionen (`Choice::ChipFinish`).
    chip_finishes: u64,
    /// Angewandte Chip-Allokationen (Reihen per Chips komplettiert).
    chip_allocations_applied: u64,
    /// Davon Allokationen, die als Mehrfachmenge NICHT der gierigen
    /// (`round_end::greedy_chip_alloc`) entsprechen.
    chip_allocations_non_greedy: u64,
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
    /// Zustaenden im Zwischenstufen-Block (Breiten 1790/1838, `pending_stage.rs`).
    stack_slot_states_by_drawn: [u64; crate::features::DRAW_STACK_SLOT_MAX_TILES + 1],
    applied_log: Vec<Value>,
    /// Sitze, die Tessa (Netz-Suche wie in der Arena, [`TessaSide`]) spielt.
    /// Ihre Entscheidungen laufen NUR ueber `GameSlot::tessa_decide`, nie ueber
    /// `auto_advance` oder `step`. Beide Sitze: nur fuer den Gleichheitstest gegen
    /// `run_net_vs_net_arena`.
    tessa_seats: [bool; 2],
    /// Phasen, in denen Tessa ihren Sitz spielt (Bit 0 Startsetzung, 1 Drafting, 2 Tiling;
    /// Default alle). In den uebrigen Phasen entscheidet an diesem Sitz `step` (Diagnose
    /// "Phasentausch", `PREREG_ppo_entity_training.md` par.5, P3c).
    tessa_phase_mask: [u8; 2],
    /// Zahl der Tessa-Entscheidungen dieser Partie; Zaehler ihres Suchstroms
    /// (`derive_search_seed(seed, tessa_decisions)`). Spielt Tessa beide Sitze,
    /// ist er gleich dem `steps`-Zaehler des `unified_game_loop`.
    tessa_decisions: u64,
}

/// Tessas Seite in einer gemischten Partie (`PREREG_ppo_entity_training.md` par.5, P3):
/// Netz, Spec und Sims wie in `self_play::play_net_vs_net_game`. Jede Entscheidung
/// laeuft ueber DIESELBEN Funktionen wie dort im `unified_game_loop`, Arena-Zweig:
/// Startsetzung `StartSearchParams::for_net` + `search_start_placement_isolated`,
/// Rueckfall Handregel (self_play.rs:6205-6213); Drafting `net_arena_choose_action`
/// mit Vorzug (der Weg von `NetArenaAgent::decide` bei `tree_reuse` aus,
/// self_play.rs:5489) und `apply_chosen_action_with` (6573-6585, ohne Streuung);
/// Tiling `resolve_tiling_step_with_variant` (Hv1, Netz, Huelle und Stichentscheid
/// aus der Spec) und dessen Anwendung (6805-6815). Abweichungen vom Arena-Pfad:
/// (1) der Suchstrom zaehlt nur Tessas eigene Entscheidungen (die Schleife zaehlt
/// alle Halbzuege beider Seiten, `steps`); das aendert den Zufallsstrom, nicht die
/// Spielweise. (2) `tree_reuse` wird abgelehnt (Tessas Spec hat ihn aus).
///
/// Netzlose Seite (`net == None`, `load_heuristic`, `PREREG_critic_excursions.md` par.3a):
/// die Heuristik genau so, wie das Anker-Artefakt im Referee spielt (Worker
/// `tools/frozen_champion_worker.py`): Startsetzung `choose_start_placement_with_variant`
/// (referee.rs, `choose_start_placement_json`), Drafting `heuristic_arena_choose_action`
/// mit `sims`/`c_puct` als Basis-Sims und c (referee.rs `choose_heuristic_drafting_action_json`)
/// und Anwendung ueber `apply_drafting` (Referee-Zweig ohne `apply_via_chosen_action`),
/// Tiling `resolve_tiling_step_with_variant` ohne Netz mit `EnvelopeTilingParams::OFF`
/// (referee.rs `choose_tiling_step_json`). Variante und Stichentscheid aus der Spec.
pub(crate) struct TessaSide {
    net: Option<std::sync::Arc<crate::net::Net>>,
    search_config: crate::net_mcts::SearchConfig,
    sims: u32,
    c_puct: f64,
    /// `net_supports_extended_action_nodes` ihres Netzes, wie die Schleife je
    /// Seite setzt (self_play.rs:6043-6047).
    extended_nodes: bool,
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
        // K2: die Umgebung trennt "aufhoeren" und "waehlen" fuer JEDEN Sitz
        // (vorher als eigene Umgebungs-Stufe, jetzt ueber den Engine-Zug).
        game.state.stack_stop_node = [true; crate::state::NUM_PLAYERS];
        GameSlot {
            game,
            rng,
            seed,
            first_player,
            pending_start: None,
            pending_chips: None,
            chip_picks: 0,
            chip_finishes: 0,
            chip_allocations_applied: 0,
            chip_allocations_non_greedy: 0,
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
            tessa_seats: [false; 2],
            tessa_phase_mask: [TESSA_ALL_PHASES; 2],
            tessa_decisions: 0,
        }
    }

    /// Stapelzug nach "stop": Vorderseiten aufgedeckt, nur noch die
    /// Stapel-Slot-Wahlen legal. Seit K2 Engine-Zustand
    /// (`GameState::stack_draw_stopped`); "nach stop" heisst wie frueher: der
    /// Zieh-Zustand laeuft noch (keine spaetere Stufe offen).
    fn stack_stopped(&self) -> bool {
        in_stack_draw(&self.game.state) && self.game.state.stack_draw_stopped
    }

    /// Bitmaske ueber `tile_id` der gezogenen Platten, deren Identitaet der
    /// Ziehende vor "stop" kennt (eigener Rueckgabeblock). Seit K2 aus dem
    /// Engine-Zustand (`GameState::known_drawn_mask`).
    #[cfg(test)]
    fn known_drawn_mask(&self) -> u32 {
        self.game.state.known_drawn_mask()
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
                    // Stapelzug in zwei Stufen (Modulkopf): seit K2 liefert die
                    // Engine selbst im Zieh-Zustand nur Peek und "aufhoeren"
                    // (Tor `stack_stop_node`), nach "aufhoeren" nur die Wahlen.
                    for a in drafting_actions(st) {
                        // Stapelplatten-Wahl: ID ohne Deckel auf `pending_index`
                        // (`features::draw_stack_slot_action_id`), NICHT
                        // `action_to_id_direct` (dort Deckel 4, ab 5 gezogenen
                        // Platten kollidierten die Platten ab Index 3).
                        // "aufhoeren": phasenueberladen 172 statt Engine-ID 414.
                        let id = match &a {
                            Action::ChooseDrawStackSlot(m) => draw_stack_slot_id(st, m),
                            Action::StopDrawStack => crate::features::DRAW_STACK_STOP_ACTION_ID,
                            _ => crate::self_play::action_to_id_direct(st, &a),
                        };
                        out.push((id, Choice::Draft(a)));
                    }
                }
                Phase::Tiling if self.pending_chips.is_some() => {
                    // Chip-Zwischenstufe: NUR Einzelwahlen und ggf. Abschluss.
                    let pc = self.pending_chips.expect("geprueft");
                    if let Some((legal, valid)) = chip_stage_options(&st.players[st.current_player], &pc) {
                        for k in legal {
                            out.push((chip_pick_action_id(k), Choice::ChipPick { kind: k }));
                        }
                        if valid {
                            out.push((CHIP_FINISH_ACTION_ID, Choice::ChipFinish));
                        }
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
                        // Legalitaet ueber die GIERIGE Allokation
                        // (`can_complete_row_with_chips`): sie findet genau dann
                        // eine, wenn es irgendeine gueltige gibt (Test
                        // `greedy_finds_allocation_iff_any_exists`), schliesst also
                        // keine Reihe aus, die nur nicht-gierig komplettierbar waere.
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
            self.applied_log.push(choice_to_json(&self.game.state, &choice, actor, self.pending_start, self.pending_chips));
        }
        // Ziehung: Herkunft der obersten Platte VOR dem Ziehen feststellen
        // (danach hat `note_dome_pool_draw_from_top` den Block schon gekuerzt).
        // Seit K2 fuehrt die Engine die Herkunft selbst
        // (`GameState::pending_stack_draw_known`); hier nur noch die Zaehler.
        let is_peek = matches!(choice, Choice::Draft(Action::DrawStackPeek));
        let peek_origin = if is_peek { Some(top_of_pool_returner(&self.game.state)) } else { None };
        let res: Result<(), String> = match choice {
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
            Choice::TilingChips { pattern_row } => {
                // Stufe 1: nur die Zielreihe merken, kein Engine-Zug.
                if self.game.state.phase != Phase::Tiling || self.pending_chips.is_some() {
                    Err("Chip-Reihenwahl ausserhalb der Tiling-Phase oder in offener Chip-Stufe".to_string())
                } else {
                    self.pending_chips = Some(PendingChips { pattern_row, chosen: [0; BONUS_CHIP_KINDS] });
                    Ok(())
                }
            }
            Choice::ChipPick { kind } => match self.pending_chips.as_mut() {
                Some(pc) if (pc.chosen[kind] as usize) < u8::MAX as usize => {
                    pc.chosen[kind] += 1;
                    self.chip_picks += 1;
                    // Gueltig und nicht mehr erweiterbar: sofort anwenden (eine
                    // Abschluss-Aktion waere die einzige legale Entscheidung).
                    let pc = *pc;
                    match chip_stage_options(&self.game.state.players[pi], &pc) {
                        Some((legal, true)) if legal.is_empty() => self.apply_chip_selection(pi, record),
                        Some((_, _)) => Ok(()),
                        None => Err("Chip-Stufe ohne komplettierbare Reihe".to_string()),
                    }
                }
                _ => Err("Chip-Einzelwahl ohne offene Chip-Stufe".to_string()),
            },
            Choice::ChipFinish => {
                self.chip_finishes += 1;
                self.apply_chip_selection(pi, record)
            }
            Choice::TilingEnd => self.game.apply_tiling(&TilingMove::EndTiling { player: pi }, &mut self.rng),
        };
        if let Err(e) = res {
            self.mark_error(format!("Engine lehnte legale Entscheidung ab: {e}"));
            return;
        }
        if let Some(returner) = peek_origin {
            self.stack_draws += 1;
            match returner {
                Some(r) if r == pi => self.stack_draws_own_block += 1,
                Some(_) => self.stack_draws_foreign_block += 1,
                None => {}
            }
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

    /// Wendet die Auswahl der offenen Chip-Stufe an (`round_end::apply_bonus_chips_with`,
    /// dieselbe Regelpruefung wie die Engine) und schliesst die Stufe. Mit
    /// `record` haengt es `applied_chips` an den letzten Protokolleintrag.
    fn apply_chip_selection(&mut self, pi: usize, record: bool) -> Result<(), String> {
        let pc = self.pending_chips.take().ok_or_else(|| "keine offene Chip-Stufe".to_string())?;
        let player = &self.game.state.players[pi];
        let indices = chip_selection_indices(player, &pc.chosen);
        let greedy = greedy_chip_alloc(player, pc.pattern_row).map(|g| chip_counts_of(player, &g)) == Some(pc.chosen);
        let label = crate::round_end::chips_label(player, &indices);
        if !apply_bonus_chips_with(&mut self.game.state.players[pi], pc.pattern_row, &indices) {
            return Err(format!("Chip-Auswahl {:?} komplettiert Reihe {} nicht", pc.chosen, pc.pattern_row + 1));
        }
        // Logzeile wie `Game::apply_tiling` (game.rs, Zweig `UseChips`).
        let name = self.game.state.players[pi].name.clone();
        self.game.state.log_event(format!(
            "🎴 {name} komplettiert Reihe {} vollständig mit Bonus-Chips ({label})!",
            pc.pattern_row + 1
        ));
        self.chip_allocations_applied += 1;
        if !greedy {
            self.chip_allocations_non_greedy += 1;
        }
        if record {
            if let Some(last) = self.applied_log.last_mut() {
                last["applied_chips"] = json!({
                    "pattern_row": pc.pattern_row, "indices": indices, "greedy": greedy,
                });
            }
        }
        Ok(())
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
            // Tessas Sitz entscheidet alles selbst (auch Einzelaktionen,
            // `net_arena_choose_action` kuerzt sie wie in der Arena ab).
            if self.tessa_to_move() {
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
        self.reset_with_tessa(seed, first_player, extended_nodes, skip_forced, start_by_policy, record, None);
    }

    /// Wie `reset`, mit Tessa auf den Sitzen `tessa.0` (Erweiterungsknoten dieser
    /// Sitze nach `tessa.1`, also nach IHREM Netz, wie die Schleife je Seite).
    #[allow(clippy::too_many_arguments)]
    fn reset_with_tessa(
        &mut self,
        seed: u64,
        first_player: usize,
        extended_nodes: bool,
        skip_forced: bool,
        start_by_policy: bool,
        record: bool,
        tessa: Option<([bool; 2], bool, [u8; 2])>,
    ) {
        *self = GameSlot::new(seed, first_player, extended_nodes);
        if let Some((seats, ext, mask)) = tessa {
            self.tessa_seats = seats;
            self.tessa_phase_mask = mask;
            for (pi, on) in seats.iter().enumerate() {
                if *on {
                    self.game.state.extended_action_nodes[pi] = ext;
                    // K2-Tor wie die Schleife je Seite (Netz mit Zusatzknoten:
                    // an, Heuristik: aus). Entscheidet `step` das Drafting an
                    // diesem Sitz (Phasenmaske ohne Drafting), bleibt die
                    // Umgebungs-Granularitaet (an).
                    self.game.state.stack_stop_node[pi] = ext || mask[pi] & TESSA_PHASE_DRAFTING == 0;
                }
            }
        }
        self.refresh_choices();
        if self.choices.is_empty() {
            self.mark_error("Keine legale Entscheidung im Startzustand".to_string());
            return;
        }
        self.auto_advance(skip_forced, start_by_policy, record);
    }

    /// Unabhaengige Kopie mit frisch gesetztem Partie-RNG (`StdRng` ist nicht
    /// klonbar). Zieht der Zustand danach aus dem RNG (`EndTiling`, Rundenwechsel),
    /// ist das NICHT der Strom des Originals -- genau das will die Vorausschau
    /// (`successors`): sie darf die echte Zukunft nicht sehen.
    fn fork_with_rng(&self, rng_seed: u64) -> GameSlot {
        GameSlot {
            game: Game { state: self.game.state.clone() },
            rng: StdRng::seed_from_u64(rng_seed),
            seed: self.seed,
            first_player: self.first_player,
            pending_start: self.pending_start,
            pending_chips: self.pending_chips,
            chip_picks: self.chip_picks,
            chip_finishes: self.chip_finishes,
            chip_allocations_applied: self.chip_allocations_applied,
            chip_allocations_non_greedy: self.chip_allocations_non_greedy,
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
            tessa_seats: self.tessa_seats,
            tessa_phase_mask: self.tessa_phase_mask,
            tessa_decisions: self.tessa_decisions,
        }
    }

    /// Kopie in einer ausgewuerfelten Welt (`PREREG_coupled_sibling_rollouts.md` par.3 R0):
    /// das fuer den Ziehenden Verdeckte wird mit `world_seed` determinisiert
    /// (`determinize_hidden_information_for`, dieselbe Funktion wie Tessas Suchwurzel und
    /// `successors`), der Partie-RNG mit `world_seed` neu gesetzt. Gleicher `world_seed` =
    /// gleiche Welt und gleicher Zufallsstrom, also gekoppelte Geschwister. `None` in den
    /// Zustaenden, die auch `successors` ausschliesst: Partieende, Startsetzung, laufender
    /// Stapelzug (dort mischt die Determinisierung die gezogenen Platten nicht), Chip-Stufe.
    /// Das Original bleibt per `&self` unveraendert.
    fn clone_world(&self, world_seed: u64) -> Option<GameSlot> {
        let st = &self.game.state;
        if self.done
            || start_actor(st).is_some()
            || in_stack_draw(st)
            || self.stack_stopped()
            || self.pending_chips.is_some()
            || self.pending_start.is_some()
        {
            return None;
        }
        let actor = st.current_player;
        let mut det_rng = StdRng::seed_from_u64(world_seed);
        let mut base = self.fork_with_rng(world_seed ^ 0x1A_7E_57_00_D1CE);
        crate::net_mcts::determinize_hidden_information_for(&mut base.game.state, actor, &mut det_rng);
        Some(base)
    }

    /// 1-Ply-Vorausschau (`PREREG_ppo_entity_training.md` par.5, P3b): je
    /// verschiedener legaler ID die Folgepartie nach dieser Entscheidung samt
    /// erzwungener Folgeentscheidungen (wie `step`). Vorher wird EINE Kopie aus
    /// Sicht des Ziehenden determinisiert (`determinize_hidden_information_for`,
    /// dieselbe Funktion wie Tessas Suchwurzel) und ihr RNG neu gesetzt; alle
    /// Kandidaten starten von dieser Kopie (gemeinsame Zufallszahlen).
    /// `None` in den ausgeschlossenen Zustaenden: Partieende, Startsetzung,
    /// laufender Stapelzug (dort mischt die Determinisierung die gezogenen Platten
    /// nicht, par.8a Punkt 1f), Chip-Stufe, Tessa am Zug.
    fn successors(&self, det_seed: u64, skip_forced: bool, start_by_policy: bool) -> Option<Vec<(usize, GameSlot)>> {
        if self.tessa_to_move() {
            return None;
        }
        let base = self.clone_world(det_seed)?;
        let mut ids: Vec<usize> = Vec::new();
        for (id, _) in &self.choices {
            if !ids.contains(id) {
                ids.push(*id);
            }
        }
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            let mut c = base.fork_with_rng(det_seed ^ 0x1A_7E_57_00_D1CE);
            c.applied_log = Vec::new();
            c.step(id, skip_forced, start_by_policy, false);
            out.push((id, c));
        }
        Some(out)
    }

    /// Ist Tessa am Zug?
    /// P5-Potential des Sitzes `pi` (siehe `BatchEnv::potentials`). Mit `pending_penalty`
    /// kommt die Strafe dazu, die am Rundenende sicher abgezogen wird: `broken_penalty()`
    /// der liegenden Strafsteine plus -2 fuer den gehaltenen Startspielerstein (beides wie
    /// `round_end::score_penalty`). Damit trifft die Strafe den Entscheid, der sie
    /// verursacht, statt im Median 6 eigene Entscheide spaeter am Rundenende
    /// (`PREREG_ppo_entity_training.md` par.5, P5). Die Summe der Belohnungen bleibt der
    /// Endstand, weil die Strafsteine am Rundenende abgerechnet und geleert werden.
    ///
    /// Mit `round_estimate` (schliesst `pending_penalty` ein) kommt statt der reinen Strafe die
    /// Rundenprojektion der Engine dazu: `solve_round_final_score - score` (= `estimated_score`
    /// der Anzeige, tiling_solver.rs `compute_plain`: Strafe plus maximale Tiling-Punkte der
    /// vollen Musterreihen, wenn die Runde JETZT endete) plus
    /// `projected_unplaceable_penalty` (wie `net_mcts::round_estimate_points`). Am Rundenende
    /// ist sie realisiert und faellt auf 0 zurueck; die Telesumme bleibt der Endstand.
    ///
    /// `hull_w` (Punkte je Stein, 0 = aus): Huellenterm `hull_w * 62 * H(brett)` mit dem
    /// Huellenmass der Einhuellenden in der Form `Row6Pair` (`envelope::envelope_score_in`, K3,
    /// `PREREG_geometric_envelope.md` par.8.1/8.15: bestpassendes Dreieck, links ab Spalte 1
    /// oder rechts ab Spalte 6, plus die zweite Zelle der Rasterzeile 6 (Nutzer 2026-11-25:
    /// "nimm die zweite spalte mit hinzu"), Steine innen minus Steine aussen, je mit
    /// Zellenkosten `r + 1`).
    /// Ein Stein im Dreieck bringt sofort `hull_w * (r + 1)`, einer ausserhalb kostet so viel.
    /// Am Partieende faellt der Term weg wie das ganze Potential: der Endstand entscheidet,
    /// der Ausbruch aus dem Dreieck fuer Wertungsplatten bleibt also erlaubt.
    fn potential(&self, pi: usize, alpha: f64, pending_penalty: bool, round_estimate: bool, hull_w: f64) -> f64 {
        let st = &self.game.state;
        let p = &st.players[pi];
        let mut v = p.score_unclamped as f64;
        if self.done {
            return v;
        }
        let ids = &st.scoring_tile_ids;
        v += crate::scoring::scoring_progress_alpha(p, ids, alpha);
        if ids.contains(&6) {
            v += crate::scoring::calculate_end_scoring(p, &[6]).total as f64;
        }
        if round_estimate {
            v += f64::from(
                crate::tiling_solver::solve_round_final_score(st, pi) - p.score
                    + crate::round_end::projected_unplaceable_penalty(p),
            );
        } else if pending_penalty {
            v += Self::pending_penalty(p) as f64;
        }
        if hull_w != 0.0 {
            let form = crate::envelope::HullForm::Row6Pair;
            v += hull_w * crate::envelope::hull_total_cost(form) * crate::envelope::envelope_score_in(p, form);
        }
        v
    }

    /// Am Rundenende faellige Strafe (negativ), wie `round_end::score_penalty` sie abzieht.
    fn pending_penalty(p: &crate::board::PlayerBoard) -> i32 {
        p.broken_penalty() + if p.holds_first_player_marker { crate::board::FIRST_PLAYER_MARKER_PENALTY } else { 0 }
    }

    fn tessa_to_move(&self) -> bool {
        let Some(pi) = usize::try_from(self.to_move()).ok() else { return false };
        if !self.tessa_seats[pi] {
            return false;
        }
        let st = &self.game.state;
        let bit = if start_actor(st).is_some() {
            TESSA_PHASE_START
        } else {
            match st.phase {
                Phase::Drafting => TESSA_PHASE_DRAFTING,
                Phase::Tiling => TESSA_PHASE_TILING,
                _ => return false,
            }
        };
        self.tessa_phase_mask[pi] & bit != 0
    }

    /// Eine Entscheidung Tessas (siehe [`TessaSide`]) bestimmen und anwenden, danach
    /// erzwungene Entscheidungen der anderen Seite wie nach `step`. Rueckgabe: ob
    /// die Partie in diesem Schritt endete. Fehler, wenn Tessa nicht am Zug ist.
    fn tessa_decide(&mut self, t: &TessaSide, skip_forced: bool, start_by_policy: bool, record: bool) -> Result<bool, String> {
        if record {
            self.applied_log.clear();
        }
        if self.done {
            return Ok(false);
        }
        if !self.tessa_to_move() {
            return Err(format!("Tessa nicht am Zug (am Zug: {}, Tessa: {:?})", self.to_move(), self.tessa_seats));
        }
        let seat = self.to_move() as usize;
        // Zwischenstufen der UMGEBUNG (nicht der Engine): die oeffnet nur `step`. Mit Phasenmaske
        // uebernimmt Tessa nur an Phasengrenzen, und jede dieser Stufen schliesst innerhalb ihrer
        // Phase; einen laufenden Engine-Stapelzug (erweiterte Knoten, seit K2 auch "aufhoeren")
        // fuehrt Tessa selbst weiter.
        if self.pending_start.is_some() || self.pending_chips.is_some() {
            return Err("Tessa in einer Zwischenstufe der Umgebung".to_string());
        }
        let ctr = self.tessa_decisions;
        self.tessa_decisions += 1;
        self.decisions += 1;
        // Wie `run_net_vs_net_arena` je Partie (self_play.rs, `play`-Closure): der
        // Bauer-Vorzug liest den Partie-Seed thread-lokal. Hier je Entscheidung
        // gesetzt und zurueckgesetzt, weil die Partien ueber die Pool-Threads wandern.
        crate::plate_builder::set_game_seed(Some(self.seed));
        let res = self.tessa_apply(t, seat, ctr);
        crate::plate_builder::set_game_seed(None);
        if let Err(e) = res {
            self.mark_error(format!("Tessa-Entscheidung fehlgeschlagen: {e}"));
            return Ok(true);
        }
        if self.game.state.phase == Phase::End {
            self.finish();
            return Ok(true);
        }
        self.refresh_choices();
        if self.choices.is_empty() {
            self.mark_error(format!(
                "Keine legale Entscheidung nach Tessa in Phase {} (Runde {})",
                self.game.state.phase.as_str(),
                self.game.state.round_number
            ));
            return Ok(true);
        }
        self.auto_advance(skip_forced, start_by_policy, record);
        Ok(self.done)
    }

    /// Tessas Entscheidung bestimmen und auf den Zustand anwenden (ohne Umgebungs-Buchhaltung).
    fn tessa_apply(&mut self, t: &TessaSide, seat: usize, ctr: u64) -> Result<(), String> {
        use crate::tiling_solver::TilingStep;
        let Some(net) = t.net.as_ref() else {
            return self.heuristic_apply(t, seat, ctr);
        };
        if start_actor(&self.game.state).is_some() {
            let params =
                crate::self_play::StartSearchParams::for_net(Some(&**net), t.sims, &t.search_config, false, self.seed);
            let placement = params
                .and_then(|p| {
                    crate::self_play::search_start_placement_isolated(&p, &self.game.state, seat)
                        .map(|s| s.chosen_placement())
                })
                .or_else(|| crate::self_play::choose_start_placement(&self.game.state, seat));
            match placement {
                Some((tid, r, c, rot)) => apply_start_placement(&mut self.game.state, seat, tid, r, c, rot),
                None => Err("keine Startsetzung".to_string()),
            }
        } else {
            match self.game.state.phase {
                Phase::Drafting => {
                    let actions = drafting_actions(&self.game.state);
                    let mut search_rng =
                        StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(self.seed, ctr));
                    let chosen = crate::self_play::net_arena_choose_action(
                        net,
                        &self.game.state,
                        &actions,
                        &mut search_rng,
                        t.sims,
                        t.c_puct,
                        true,
                        &t.search_config,
                    );
                    crate::self_play::apply_chosen_action_with(
                        &mut self.game,
                        chosen,
                        Some(&**net),
                        t.search_config.return_order_mode,
                        None,
                    )
                    .map(|_| ())
                }
                Phase::Tiling => {
                    let envelope = crate::envelope::EnvelopeTilingParams {
                        w_tile: t.search_config.envelope_tiling_w,
                        w_val: t.search_config.envelope_tiling_value_w,
                        profile: t.search_config.envelope_profile,
                    };
                    let step = crate::self_play::resolve_tiling_step_with_variant(
                        &self.game.state,
                        seat,
                        Some(&**net),
                        &envelope,
                        crate::mcts::HeuristicVariant::Hv1,
                        t.search_config.net_tiling_tiebreak,
                    );
                    // Anwendung wie self_play.rs:6805-6815 (dort ohne Fehlerpruefung;
                    // hier wird ein Fehler gemeldet statt verschluckt).
                    match step {
                        TilingStep::Place(ta) => self.game.apply_single_tiling(seat, &ta).map(|_| ()),
                        TilingStep::Chips { row, chips } => {
                            if apply_bonus_chips_with(&mut self.game.state.players[seat], row, &chips) {
                                Ok(())
                            } else {
                                Err(format!("Chips {chips:?} komplettieren Reihe {} nicht", row + 1))
                            }
                        }
                        TilingStep::End => {
                            self.game.apply_tiling(&TilingMove::EndTiling { player: seat }, &mut self.rng)
                        }
                    }
                }
                _ => Err(format!("Tessa am Zug in Phase {}", self.game.state.phase.as_str())),
            }
        }
    }

    /// Entscheidung der netzlosen Seite (siehe [`TessaSide`]): dieselben drei Funktionen,
    /// mit denen das Anker-Artefakt im Referee entscheidet. Der Suchstrom zaehlt wie bei
    /// Tessa nur die eigenen Entscheidungen (`derive_search_seed(seed, ctr)`).
    fn heuristic_apply(&mut self, t: &TessaSide, seat: usize, ctr: u64) -> Result<(), String> {
        use crate::tiling_solver::TilingStep;
        let variant = t.search_config.heuristic_variant;
        if start_actor(&self.game.state).is_some() {
            match crate::self_play::choose_start_placement_with_variant(&self.game.state, seat, variant, self.seed) {
                Some((tid, r, c, rot)) => apply_start_placement(&mut self.game.state, seat, tid, r, c, rot),
                None => Err("keine Startsetzung".to_string()),
            }
        } else {
            match self.game.state.phase {
                Phase::Drafting => {
                    let actions = drafting_actions(&self.game.state);
                    let mut search_rng =
                        StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(self.seed, ctr));
                    let chosen = crate::self_play::heuristic_arena_choose_action(
                        &self.game.state, &actions, &mut search_rng, t.sims, t.c_puct, variant,
                    );
                    self.game.apply_drafting(&chosen)
                }
                Phase::Tiling => {
                    let step = crate::self_play::resolve_tiling_step_with_variant(
                        &self.game.state,
                        seat,
                        None,
                        &crate::envelope::EnvelopeTilingParams::OFF,
                        variant,
                        t.search_config.net_tiling_tiebreak,
                    );
                    match step {
                        TilingStep::Place(ta) => self.game.apply_single_tiling(seat, &ta).map(|_| ()),
                        TilingStep::Chips { row, chips } => {
                            if apply_bonus_chips_with(&mut self.game.state.players[seat], row, &chips) {
                                Ok(())
                            } else {
                                Err(format!("Chips {chips:?} komplettieren Reihe {} nicht", row + 1))
                            }
                        }
                        TilingStep::End => {
                            self.game.apply_tiling(&TilingMove::EndTiling { player: seat }, &mut self.rng)
                        }
                    }
                }
                _ => Err(format!("Heuristik am Zug in Phase {}", self.game.state.phase.as_str())),
            }
        }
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

    /// Naechste Entscheidung des netzlosen Tiling-Loesers als Aktions-ID dieser
    /// Umgebung, oder -1 (keine Tiling-Entscheidung offen, oder der Loeser-Schritt
    /// ist hier nicht legal). Loeser = `best_first_step_exact_or_valued(state, pi,
    /// None)`, derselbe Aufruf wie die Heuristik-Pfade (`self_play.rs`
    /// `resolve_tiling_step_with_variant`, Zweig ohne Netz). Ein `Chips`-Schritt
    /// wird in die Stufen dieser Umgebung zerlegt: zuerst die Reihe
    /// (`use_chips`), dann je fehlender Chip-Art ein `ChipPick`, zuletzt
    /// `ChipFinish`. Der Zustand aendert sich in der Chip-Stufe nicht, der Loeser
    /// liefert dort also denselben Schritt wie beim Oeffnen.
    fn solver_tiling_id(&self) -> i64 {
        use crate::tiling_solver::{best_first_step_exact_or_valued, TilingStep};
        let st = &self.game.state;
        if self.done || start_actor(st).is_some() || st.phase != Phase::Tiling {
            return -1;
        }
        let pi = st.current_player;
        let step = best_first_step_exact_or_valued(st, pi, None);
        let id: i64 = match (self.pending_chips, step) {
            (Some(pc), TilingStep::Chips { row, chips }) if row == pc.pattern_row => {
                let target = chip_counts_of(&st.players[pi], &chips);
                if (0..BONUS_CHIP_KINDS).any(|k| pc.chosen[k] > target[k]) {
                    return -1;
                }
                match (0..BONUS_CHIP_KINDS).find(|&k| pc.chosen[k] < target[k]) {
                    Some(k) => chip_pick_action_id(k) as i64,
                    None => CHIP_FINISH_ACTION_ID as i64,
                }
            }
            (Some(_), _) => return -1,
            (None, TilingStep::Place(ta)) => tiling_place_id(&ta) as i64,
            (None, TilingStep::Chips { row, .. }) => {
                id_from_env(&json!({ "type": "use_chips", "pattern_row": row })) as i64
            }
            (None, TilingStep::End) => id_from_env(&json!({ "type": "end_tiling" })) as i64,
        };
        if self.choices.iter().any(|(i, _)| *i as i64 == id) {
            id
        } else {
            -1
        }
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
        // Seit K2 verdeckt der Engine-Feature-Bauer die gezogenen Platten selbst,
        // und die Stapel-Stufe kommt aus dem `GameState` (`EnvStage::from_state`).
        let mut f = state_to_features_direct(st);
        let stage = EnvStage {
            start: self.pending_start.map(|(_p, tile_id, slot_row, slot_col)| PendingStartChoice {
                tile_id,
                slot_row,
                slot_col,
            }),
            chips: self.pending_chips,
            ..EnvStage::from_state(st)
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
    /// Tessas Seite fuer gemischte Partien (`load_tessa`, `reset_games(tessa_seats=..)`).
    tessa: Option<TessaSide>,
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
            tessa: None,
        })
    }

    /// Tessas Seite laden (P3, `PREREG_ppo_entity_training.md` par.5): ONNX-Netz
    /// (`Net::load_auto`), Spec (`lib::resolve_search_config`, wie die Arena), Sims
    /// und c_puct wie `tools/paired_gating.py` (Default 1,5). Danach mit
    /// `reset_games(..., tessa_seats=...)` den Sitz je Partie setzen und Tessas
    /// Entscheidungen ueber `tessa_step` ausfuehren.
    #[pyo3(signature = (model, spec=None, sims=400, c_puct=1.5))]
    fn load_tessa(&mut self, model: String, spec: Option<String>, sims: u32, c_puct: f64) -> PyResult<()> {
        let search_config = crate::resolve_search_config(spec)?;
        if search_config.tree_reuse {
            return Err(PyValueError::new_err("tree_reuse wird in BatchEnv nicht unterstuetzt (Tessas Spec hat ihn aus)"));
        }
        let net = crate::net::Net::load_auto(&model).map_err(|e| PyValueError::new_err(format!("{model}: {e}")))?;
        let extended_nodes = crate::net_mcts::net_supports_extended_action_nodes(&net);
        self.tessa = Some(TessaSide { net: Some(std::sync::Arc::new(net)), search_config, sims, c_puct, extended_nodes });
        Ok(())
    }

    /// Netzlose Heuristik-Seite statt Tessa laden (`PREREG_critic_excursions.md` par.3a):
    /// Spec wie das Anker-Artefakt (`models/frozen_heuristics/hv4_anchor/spec.json`), Sims
    /// und c wie `tools/anchor_arena.py` (150, 0,3). Danach wie Tessa ueber
    /// `reset_games(..., tessa_seats=...)` und `tessa_step`. Keine Erweiterungsknoten
    /// (Heuristik-Seite im Arena-Pfad: `false`, self_play.rs `unified_game_loop`).
    #[pyo3(signature = (spec=None, sims=150, c=0.3))]
    fn load_heuristic(&mut self, spec: Option<String>, sims: u32, c: f64) -> PyResult<()> {
        let search_config = crate::resolve_search_config(spec)?;
        self.tessa = Some(TessaSide { net: None, search_config, sims, c_puct: c, extended_nodes: false });
        Ok(())
    }

    /// Partie `src` in Slot `dst` kopieren, in einer mit `world_seed` ausgewuerfelten Welt
    /// (`GameSlot::clone_world`, `PREREG_coupled_sibling_rollouts.md` par.3 R0). Gleicher
    /// `world_seed` = gleiche Welt: so spielen Geschwister-Zweige gekoppelt. `False`, wenn der
    /// Zustand von `src` keinen Klon zulaesst (Partieende, Startsetzung, Stapelzug,
    /// Chip-Stufe); `dst` bleibt dann unveraendert. `src` bleibt immer unveraendert.
    fn clone_into(&mut self, src: usize, dst: usize, world_seed: u64) -> PyResult<bool> {
        self.check_index(src)?;
        self.check_index(dst)?;
        if src == dst {
            return Err(PyValueError::new_err(format!("clone_into: src und dst sind beide {src}")));
        }
        match self.slots[src].clone_world(world_seed) {
            Some(c) => {
                self.slots[dst] = c;
                Ok(true)
            }
            None => Ok(false),
        }
    }

    /// Wie `clone_into`, aber die Quelle ist Partie `src` einer ANDEREN Umgebung `other` (der
    /// Rollout-Lehrer in `tools/ppo/ppo_train.py` parkt Stellungen der Trainings-Umgebung in einer
    /// eigenen, damit deren Schleife unveraendert bleibt). Dieselbe Umgebung als `other` scheitert
    /// am Ausleihen (dafuer `clone_into`).
    fn clone_from_env(&mut self, other: PyRef<'_, BatchEnv>, src: usize, dst: usize, world_seed: u64) -> PyResult<bool> {
        other.check_index(src)?;
        self.check_index(dst)?;
        match other.slots[src].clone_world(world_seed) {
            Some(c) => {
                self.slots[dst] = c;
                Ok(true)
            }
            None => Ok(false),
        }
    }

    /// Tessa-Sitze der Partien `indices` loeschen: beide Seiten werden danach ueber `step` /
    /// `step_subset` gespielt. Fuer Rollouts zur Spielzeit (`PREREG_play_time_rollouts.md` par.3):
    /// `clone_world` uebernimmt `tessa_seats`, im Rollout spielt aber das eigene Netz beide Seiten.
    fn clear_tessa_seats(&mut self, indices: Vec<usize>) -> PyResult<()> {
        for &i in &indices {
            self.check_index(i)?;
        }
        for &i in &indices {
            self.slots[i].tessa_seats = [false; 2];
        }
        Ok(())
    }

    /// Ueberlaeuft Entscheidung `ids[k]` in Partie `indices[k]`? Arm G von
    /// `PREREG_entity_closeout_arms.md`: auf einer Kopie angewendet, Ueberlauf = die Strafleiste
    /// des Ziehenden haelt danach MEHR Steine (`broken_tiles`; der Startspieler-Marker ist ein
    /// eigenes Feld und zaehlt nicht). Keine Regel-Auslegung, die Engine wendet den Zug selbst an.
    /// `false`, wenn die ID in der Partie nicht legal ist. Das Original bleibt unveraendert.
    fn drafting_overflow(&self, indices: Vec<usize>, ids: Vec<usize>) -> PyResult<Vec<bool>> {
        if indices.len() != ids.len() {
            return Err(PyValueError::new_err("drafting_overflow: indices und ids verschieden lang"));
        }
        let mut out = Vec::with_capacity(indices.len());
        for (&i, &id) in indices.iter().zip(ids.iter()) {
            self.check_index(i)?;
            let slot = &self.slots[i];
            let Some((_, choice)) = slot.choices.iter().find(|(cid, _)| *cid == id) else {
                out.push(false);
                continue;
            };
            let pi = slot.game.state.current_player;
            let before = slot.game.state.players[pi].broken_tiles.len();
            let mut fork = slot.fork_with_rng(0);
            fork.apply_choice(choice.clone(), false);
            out.push(fork.game.state.players[pi].broken_tiles.len() > before);
        }
        Ok(out)
    }

    /// 1-Ply-Vorausschau (P3b, `GameSlot::successors`) fuer die Partien `indices`.
    /// Rueckgabe `(counts, ids, planes, flat, sign, terminal)`: je Partie die Zahl ihrer
    /// Kandidaten (0 = Zustand ohne Vorausschau), dann je Kandidat in dieser Reihenfolge
    /// die ID, die Beobachtung der Folgestellung (Bytes wie `observe`, Ego-Sicht des dort
    /// Ziehenden), `sign` = +1, wenn dort wieder der Ziehende am Zug ist, sonst -1, und
    /// `terminal` = Ergebnis fuer den Ziehenden (+1/-1), wenn die Partie endete, sonst NaN.
    /// `salt` geht in den Determinisierungs-Seed (Partie-Seed, Entscheidungszaehler).
    #[allow(clippy::type_complexity)]
    #[pyo3(signature = (indices, salt=0))]
    fn lookahead_observations<'py>(
        &self,
        py: Python<'py>,
        indices: Vec<usize>,
        salt: u64,
    ) -> PyResult<(Vec<usize>, Vec<i64>, Bound<'py, PyBytes>, Bound<'py, PyBytes>, Vec<f32>, Vec<f32>)> {
        for &i in &indices {
            self.check_index(i)?;
        }
        let pw = self.planes_channels * PLANE_CELLS;
        let fw = self.flat_width;
        let (skip, sbp) = (self.skip_forced, self.start_by_policy);
        let slots = &self.slots;
        let pool = &self.pool;
        type Cand = (i64, Vec<f32>, Vec<f32>, f32, f32);
        let per_game: Vec<Result<Vec<Cand>, String>> = py.detach(|| {
            run_in_pool(pool, || {
                indices
                    .par_iter()
                    .map(|&i| {
                        let s = &slots[i];
                        let det_seed = crate::net_mcts::derive_search_seed(
                            s.seed ^ salt,
                            u64::from(s.decisions) + u64::from(s.forced),
                        );
                        let actor = s.game.state.current_player;
                        let Some(succ) = s.successors(det_seed, skip, sbp) else { return Ok(Vec::new()) };
                        let mut out = Vec::with_capacity(succ.len());
                        for (id, c) in succ {
                            if c.truncated {
                                return Err(format!("Partie {i}, Kandidat {id}: {:?}", c.error));
                            }
                            let mut p = vec![0f32; pw];
                            let mut f = vec![0f32; fw];
                            let mut m = vec![0u8; NUM_ACTIONS];
                            let (sign, term) = if c.done {
                                (1.0, c.final_rewards[actor])
                            } else {
                                c.write_observation(&mut p, &mut f, &mut m);
                                (if c.to_move() as usize == actor { 1.0 } else { -1.0 }, f32::NAN)
                            };
                            out.push((id as i64, p, f, sign, term));
                        }
                        Ok(out)
                    })
                    .collect()
            })
        });
        let mut counts = Vec::with_capacity(indices.len());
        let (mut ids, mut planes, mut flat, mut sign, mut term) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for r in per_game {
            let cands = r.map_err(PyValueError::new_err)?;
            counts.push(cands.len());
            for (id, p, f, sg, t) in cands {
                ids.push(id);
                planes.extend_from_slice(&p);
                flat.extend_from_slice(&f);
                sign.push(sg);
                term.push(t);
            }
        }
        Ok((counts, ids, PyBytes::new(py, &f32_to_le_bytes(&planes)), PyBytes::new(py, &f32_to_le_bytes(&flat)), sign, term))
    }

    /// P5-Potential je Sitz (`PREREG_ppo_entity_training.md` par.5, P5), Laenge 2n:
    /// eigene Punkte UNGEKLEMMT (`PlayerBoard::score_unclamped`) plus Plattenpotential,
    /// bei beendeter Partie nur die Punkte (dann inkl. Endwertung). Plattenpotential: fuer die
    /// Alles-oder-nichts-Kriterien der Fuellgrad mit Exponent `alpha`
    /// (`scoring::scoring_progress_alpha`, nur gelesen; `scoring_progress` als Elo-Anker bleibt
    /// unberuehrt), fuer Spezialfelder (dort 0) ihr echter aktueller Endwertungsbeitrag.
    /// `pending_penalty`: zusaetzlich die am Rundenende sicher faellige Strafe;
    /// `round_estimate`: statt dessen die Rundenprojektion der Engine (Strafe plus Tiling-Punkte
    /// der vollen Musterreihen plus Strafe unplatzierbarer Reihen); `hull_w`: Huellenterm in
    /// Punkten je Stein (`GameSlot::potential`).
    #[pyo3(signature = (alpha=1.0, pending_penalty=false, round_estimate=false, hull_w=0.0))]
    fn potentials(&self, alpha: f64, pending_penalty: bool, round_estimate: bool, hull_w: f64) -> Vec<f32> {
        self.slots
            .iter()
            .flat_map(|s| [0, 1].map(|pi| s.potential(pi, alpha, pending_penalty, round_estimate, hull_w) as f32))
            .collect()
    }

    /// Endstaende UNGEKLEMMT je Sitz (Laenge 2n; bei laufender Partie der Zwischenstand).
    fn scores_unclamped(&self) -> Vec<i32> {
        self.slots
            .iter()
            .flat_map(|s| [s.game.state.players[0].score_unclamped, s.game.state.players[1].score_unclamped])
            .collect()
    }

    /// Je Partie: ist Tessa am Zug (Sitz und Phasenmaske)?
    fn tessa_to_move_all(&self) -> Vec<bool> {
        self.slots.iter().map(|s| !s.done && s.tessa_to_move()).collect()
    }

    /// Ob Tessas Netz die Erweiterungsknoten traegt (None: nicht geladen).
    #[getter]
    fn tessa_extended_nodes(&self) -> Option<bool> {
        self.tessa.as_ref().map(|t| t.extended_nodes)
    }

    /// Tessas Entscheidung in den Partien `indices` (in jeder muss Tessa am Zug
    /// sein; sonst Fehler, BEVOR eine Partie veraendert wird). Parallel ueber den
    /// Pool. Rueckgabe wie `step`, aber nur fuer `indices`:
    /// `(rewards [2*len], done [len], just_finished [len])`.
    fn tessa_step(&mut self, py: Python<'_>, indices: Vec<usize>) -> PyResult<(Vec<f32>, Vec<bool>, Vec<bool>)> {
        let t = self.tessa.as_ref().ok_or_else(|| PyValueError::new_err("Tessa nicht geladen (load_tessa)"))?;
        let mut sel = vec![false; self.slots.len()];
        for &i in &indices {
            if i >= self.slots.len() {
                return Err(PyValueError::new_err(format!("Partieindex {i} ausserhalb 0..{}", self.slots.len())));
            }
            if sel[i] {
                return Err(PyValueError::new_err(format!("Partieindex {i} doppelt")));
            }
            sel[i] = true;
            let s = &self.slots[i];
            if s.done || !s.tessa_to_move() {
                return Err(PyValueError::new_err(format!(
                    "Partie {i}: Tessa nicht am Zug (am Zug {}, Tessa {:?}, done {})",
                    s.to_move(),
                    s.tessa_seats,
                    s.done
                )));
            }
        }
        let (skip, sbp, rec) = (self.skip_forced, self.start_by_policy, self.record_applied);
        let pool = &self.pool;
        let slots = &mut self.slots;
        let results: Vec<Option<Result<bool, String>>> = py.detach(|| {
            run_in_pool(pool, || {
                slots
                    .par_iter_mut()
                    .zip(sel.par_iter())
                    .map(|(s, &on)| if on { Some(s.tessa_decide(t, skip, sbp, rec)) } else { None })
                    .collect()
            })
        });
        let mut rewards = Vec::with_capacity(2 * indices.len());
        let mut done = Vec::with_capacity(indices.len());
        let mut finished = Vec::with_capacity(indices.len());
        for &i in &indices {
            let f = match &results[i] {
                Some(Ok(f)) => *f,
                Some(Err(e)) => return Err(PyValueError::new_err(format!("Partie {i}: {e}"))),
                None => unreachable!("ausgewaehlte Partie ohne Ergebnis"),
            };
            let s = &self.slots[i];
            rewards.push(if f { s.final_rewards[0] } else { 0.0 });
            rewards.push(if f { s.final_rewards[1] } else { 0.0 });
            done.push(s.done);
            finished.push(f);
        }
        Ok((rewards, done, finished))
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
    /// `["supply_demand", "pending_stage"]` fuer 1838 (`pending_stage::flat_blocks`).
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
    /// + 48 E4, + 902 Zwischenstufen-Block), Umkehrung von `flat_blocks_for_width`.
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
        self.reset_games(py, indices, seeds, first_players, None, None)
    }

    /// Ausgewaehlte Partien neu starten (fuer fortlaufende Rollouts).
    /// `tessa_seats`: je Partie Tessas Sitz (0/1), 2 = beide (nur Gleichheitstest)
    /// oder -1 (keine Tessa); braucht
    /// `load_tessa`. Tessas Sitz entscheidet nur ueber `tessa_step`.
    #[pyo3(signature = (indices, seeds, first_players=None, tessa_seats=None, tessa_phase_masks=None))]
    fn reset_games(
        &mut self,
        py: Python<'_>,
        indices: Vec<usize>,
        seeds: Vec<u64>,
        first_players: Option<Vec<usize>>,
        tessa_seats: Option<Vec<i64>>,
        tessa_phase_masks: Option<Vec<[u8; 2]>>,
    ) -> PyResult<()> {
        if indices.len() != seeds.len() {
            return Err(PyValueError::new_err("indices und seeds muessen gleich lang sein"));
        }
        let tessa_ext = self.tessa.as_ref().map(|t| t.extended_nodes);
        if let Some(m) = &tessa_phase_masks {
            if m.len() != seeds.len() {
                return Err(PyValueError::new_err("tessa_phase_masks muss so lang wie seeds sein"));
            }
            if m.iter().flatten().any(|&b| b & !TESSA_ALL_PHASES != 0) {
                return Err(PyValueError::new_err("Tessa-Phasenmaske: nur Bits 1 (Start), 2 (Drafting), 4 (Tiling)"));
            }
        }
        let seats: Vec<Option<([bool; 2], bool, [u8; 2])>> = match tessa_seats {
            None => vec![None; seeds.len()],
            Some(v) => {
                if v.len() != seeds.len() {
                    return Err(PyValueError::new_err("tessa_seats muss so lang wie seeds sein"));
                }
                let mut out = Vec::with_capacity(v.len());
                for &s in &v {
                    out.push(match s {
                        -1 => None,
                        0..=2 => match tessa_ext {
                            Some(ext) => Some((
                                [s == 0 || s == 2, s == 1 || s == 2],
                                ext,
                                tessa_phase_masks.as_ref().map(|m| m[out.len()]).unwrap_or([TESSA_ALL_PHASES; 2]),
                            )),
                            None => return Err(PyValueError::new_err("tessa_seats ohne load_tessa")),
                        },
                        _ => return Err(PyValueError::new_err(format!("Ungueltiger Tessa-Sitz {s}"))),
                    });
                }
                out
            }
        };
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
        let mut todo: Vec<Option<(u64, usize, Option<([bool; 2], bool, [u8; 2])>)>> = vec![None; self.slots.len()];
        for (k, &i) in indices.iter().enumerate() {
            self.check_index(i)?;
            if todo[i].is_some() {
                return Err(PyValueError::new_err(format!("Partieindex {i} doppelt")));
            }
            todo[i] = Some((seeds[k], fps[k], seats[k]));
        }
        let (ext, skip, sbp, rec) = (self.extended_nodes, self.skip_forced, self.start_by_policy, self.record_applied);
        let pool = &self.pool;
        let slots = &mut self.slots;
        py.detach(|| {
            run_in_pool(pool, || {
                slots.par_iter_mut().zip(todo.par_iter()).for_each(|(slot, t)| {
                    if let Some((seed, fp, tessa)) = t {
                        slot.reset_with_tessa(*seed, *fp, ext, skip, sbp, rec, *tessa);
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

    /// Wie `observe`, aber nur fuer die Partien `indices`, in dieser Reihenfolge (Zeile k =
    /// Partie `indices[k]`). Fuer Sonden, die viele Partien geparkt halten
    /// (`PREREG_coupled_sibling_rollouts.md` R1): sonst kostet jede Beobachtung alle Slots.
    #[allow(clippy::type_complexity)]
    fn observe_subset<'py>(
        &self,
        py: Python<'py>,
        indices: Vec<usize>,
    ) -> PyResult<(Bound<'py, PyBytes>, Bound<'py, PyBytes>, Bound<'py, PyBytes>, Vec<i64>, Vec<i64>, Vec<i64>, Vec<bool>)> {
        for &i in &indices {
            self.check_index(i)?;
        }
        let n = indices.len();
        let pw = self.planes_channels * PLANE_CELLS;
        let fw = self.flat_width;
        let sel: Vec<&GameSlot> = indices.iter().map(|&i| &self.slots[i]).collect();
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
                    .zip(sel.par_iter())
                    .for_each(|(((p, f), m), s)| s.write_observation(p, f, m));
                (f32_to_le_bytes(&planes), f32_to_le_bytes(&flat), mask)
            })
        });
        Ok((
            PyBytes::new(py, &planes_b),
            PyBytes::new(py, &flat_b),
            PyBytes::new(py, &mask),
            sel.iter().map(|s| s.to_move()).collect(),
            sel.iter().map(|s| s.phase_code()).collect(),
            sel.iter().map(|s| s.game.state.round_number as i64).collect(),
            sel.iter().map(|s| s.done).collect(),
        ))
    }

    /// Nur die Partien `indices` ziehen, je mit `action_ids[k]`; alle anderen bleiben stehen
    /// (geparkte Stellungen der R1-Sonde, `PREREG_coupled_sibling_rollouts.md`). Jede Partie
    /// hoechstens einmal, keine beendete, keine mit Tessa am Zug, jede ID legal; sonst bricht
    /// der Aufruf ab, BEVOR eine Partie veraendert wird. Rueckgabe: je Index, ob die Partie in
    /// diesem Schritt endete.
    fn step_subset(&mut self, py: Python<'_>, indices: Vec<usize>, action_ids: Vec<i64>) -> PyResult<Vec<bool>> {
        if indices.len() != action_ids.len() {
            return Err(PyValueError::new_err(format!("{} Indizes, {} IDs", indices.len(), action_ids.len())));
        }
        let n = self.slots.len();
        let mut act = vec![-1i64; n];
        for (&i, &a) in indices.iter().zip(action_ids.iter()) {
            self.check_index(i)?;
            if act[i] != -1 {
                return Err(PyValueError::new_err(format!("Partie {i} doppelt in indices")));
            }
            let s = &self.slots[i];
            if s.done || s.tessa_to_move() {
                return Err(PyValueError::new_err(format!("Partie {i}: beendet oder Tessa am Zug")));
            }
            if a < 0 || !s.choices.iter().any(|(id, _)| *id as i64 == a) {
                return Err(PyValueError::new_err(format!(
                    "Partie {i}: Aktions-ID {a} ist nicht legal (Phase-Code {})", s.phase_code())));
            }
            act[i] = a;
        }
        let (skip, sbp, rec) = (self.skip_forced, self.start_by_policy, self.record_applied);
        let pool = &self.pool;
        let slots = &mut self.slots;
        let finished: Vec<bool> = py.detach(|| {
            run_in_pool(pool, || {
                slots
                    .par_iter_mut()
                    .zip(act.par_iter())
                    .map(|(s, &a)| if a < 0 { false } else { s.step(a as usize, skip, sbp, rec) })
                    .collect()
            })
        });
        Ok(indices.iter().map(|&i| finished[i]).collect())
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
            if s.tessa_to_move() {
                // Tessas Zug laeuft ueber `tessa_step`; hier nur -1 erlaubt (uebersprungen).
                if a != -1 {
                    return Err(PyValueError::new_err(format!(
                        "Partie {i}: Tessa am Zug, ID muss -1 sein (war {a}); Tessas Zug ueber tessa_step"
                    )));
                }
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
                    .map(|(s, &a)| if s.done || a < 0 { false } else { s.step(a as usize, skip, sbp, rec) })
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

    /// Strafleisten-Strafpunkte je Sitz ueber die ganze Partie (Laenge 2n,
    /// `PlayerBoard::total_floor_penalties`, wie `total_floor` der Arena-Records,
    /// self_play.rs).
    fn floor_penalties(&self) -> Vec<i32> {
        self.slots
            .iter()
            .flat_map(|s| [s.game.state.players[0].total_floor_penalties, s.game.state.players[1].total_floor_penalties])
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
    /// davon aus eigenem bzw. fremdem bekannten Rueckgabeblock), Chip-Stufe
    /// (Einzelwahlen, Abschluesse, angewandte Allokationen, davon nicht gierig).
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
            "chip_picks": self.slots.iter().map(|s| s.chip_picks).collect::<Vec<_>>(),
            "chip_finishes": self.slots.iter().map(|s| s.chip_finishes).collect::<Vec<_>>(),
            "chip_allocations_applied": self.slots.iter().map(|s| s.chip_allocations_applied).collect::<Vec<_>>(),
            "chip_allocations_non_greedy": self.slots.iter().map(|s| s.chip_allocations_non_greedy).collect::<Vec<_>>(),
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
                let mut v = choice_to_json(&s.game.state, c, actor, s.pending_start, s.pending_chips);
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

    /// Partie-Log von Partie `i` (`GameState::log`, derselbe Wortlaut wie die
    /// Arena mit `log_games`, `state.rs::log_event`); Namen der Sitze "P1"/"P2".
    /// Lesen der Standard-Kennzahlen mit den Bestandswerkzeugen
    /// (`plate_points_from_arena.py`, `analyze_game_log.py`).
    fn game_log(&self, i: usize) -> PyResult<Vec<String>> {
        self.check_index(i)?;
        Ok(self.slots[i].game.state.log.clone())
    }

    /// Je angefragter Partie die Aktions-ID, die der netzlose Tiling-Loeser als
    /// naechstes waehlen wuerde, sonst -1 (`GameSlot::solver_tiling_id`).
    /// Grundlage fuer den Loeser-Arm und die Abweichungs-Zaehlung
    /// (`PREREG_ppo_entity_training.md` par.5, P1-Tiling-Befund).
    fn solver_tiling_ids(&self, py: Python<'_>, indices: Vec<usize>) -> PyResult<Vec<i64>> {
        for &i in &indices {
            self.check_index(i)?;
        }
        let pool = &self.pool;
        let slots = &self.slots;
        Ok(py.detach(|| run_in_pool(pool, || indices.par_iter().map(|&i| slots[i].solver_tiling_id()).collect())))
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

    /// K2-Paritaet (`PREREG_entity_search_generations.md` par.3, Entscheidung 7):
    /// Beobachtung (Planes, Flachvektor in allen vier Breiten), Maske und
    /// ID-Strom einer Zufallspartie je Seed, gefaltet in EINEN FNV-1a-Hash.
    /// Der Sollwert ist VOR dem Umbau von `Choice::StackStop` auf den
    /// Engine-Zug `StopDrawStack` gemessen; der Umbau darf ihn nicht bewegen.
    fn env_parity_hash(seed: u64, extended: bool, skip_forced: bool) -> u64 {
        use crate::pending_stage::{PENDING_STAGE_ONLY_INPUT_SIZE as W_PV, PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE as W_PV_E4};
        let widths = [INPUT_SIZE, SUPPLY_DEMAND_INPUT_SIZE, W_PV, W_PV_E4];
        let mut slot = GameSlot::new(0, 0, extended);
        slot.reset(seed, (seed % 2) as usize, extended, skip_forced, true, false);
        let mut rng = StdRng::seed_from_u64(seed ^ 0x9A71);
        let mut buf: Vec<u8> = Vec::new();
        let mut guard = 0;
        while !slot.done {
            guard += 1;
            assert!(guard < 10_000, "Seed {seed}: Partie endet nicht");
            for w in widths {
                let mut p = vec![0f32; NUM_PLANES_CHANNELS * PLANE_CELLS];
                let mut f = vec![0f32; w];
                let mut m = vec![0u8; 414];
                slot.write_observation(&mut p, &mut f, &mut m);
                if w == INPUT_SIZE {
                    buf.extend(f32_to_le_bytes(&p));
                    buf.extend_from_slice(&m);
                }
                buf.extend(f32_to_le_bytes(&f));
            }
            let mut ids: Vec<usize> = slot.choices.iter().map(|(id, _)| *id).collect();
            for id in &ids {
                buf.extend((*id as u32).to_le_bytes());
            }
            ids.sort_unstable();
            ids.dedup();
            let id = *ids.choose(&mut rng).unwrap();
            buf.extend((id as u32).to_le_bytes());
            buf.push(0xFF);
            slot.step(id, skip_forced, true, false);
        }
        buf.extend(f32_to_le_bytes(&slot.final_rewards));
        assert!(slot.stack_draws > 0, "Seed {seed}: die Partie zieht nie vom Stapel, der Hash prueft dann nichts");
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in buf {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        h
    }

    #[test]
    fn env_observation_mask_and_id_stream_parity_k2() {
        let mut got: Vec<(u64, bool, bool, u64)> = Vec::new();
        for seed in [3u64, 11, 27, 40, 58] {
            for (extended, skip_forced) in [(true, false), (false, true)] {
                got.push((seed, extended, skip_forced, env_parity_hash(seed, extended, skip_forced)));
            }
        }
        eprintln!("env_parity_hashes = {got:?}");
        // Gemessen 2026-11-30 auf dem Stand df1177c4 (vor dem Umbau).
        let want: [u64; 10] = [
            9534118118989636457,
            5728404737642626230,
            6935012510741189784,
            7976224052668469004,
            18378390471031294996,
            12991471875733002995,
            15874755072842212377,
            13533924302650414438,
            11726770298975608457,
            9481986022350314736,
        ];
        let hashes: Vec<u64> = got.iter().map(|g| g.3).collect();
        assert_eq!(hashes, want, "BatchEnv-Beobachtung/Maske/ID-Strom weicht vom Stand vor K2 ab");
    }

    /// Loeser-Arm (`solver_tiling_id`): spielt Sitz 0 sein Tiling nur ueber die
    /// Loeser-IDs, muss sein Brett nach jeder Tiling-Phase genau so aussehen, als
    /// haette die Engine die Loeser-Schritte direkt angewandt (Heuristik-Pfad).
    /// Ausserdem: in keiner Tiling-Entscheidung von Sitz 0 fehlt eine Loeser-ID.
    #[test]
    fn solver_tiling_ids_reproduce_direct_solver_tiling() {
        use crate::tiling_solver::{best_first_step_exact_or_valued, TilingStep};
        let mut compared = 0;
        let mut chip_stages = 0;
        for seed in 0..24u64 {
            let mut slot = GameSlot::new(0, 0, true);
            slot.reset(seed, (seed % 2) as usize, true, false, false, false);
            let mut rng = StdRng::seed_from_u64(seed ^ 0x7111);
            // Referenz: Zustand bei Beginn der Tiling-Phase von Sitz 0.
            let mut reference: Option<GameState> = None;
            let mut guard = 0;
            while !slot.done {
                guard += 1;
                assert!(guard < 20_000, "Seed {seed}: Partie endet nicht");
                let st = &slot.game.state;
                let solver_turn = start_actor(st).is_none() && st.phase == Phase::Tiling && st.current_player == 0;
                if solver_turn && reference.is_none() && slot.pending_chips.is_none() {
                    reference = Some(st.clone());
                }
                let id = if solver_turn {
                    let id = slot.solver_tiling_id();
                    assert!(id >= 0, "Seed {seed}: keine Loeser-ID (Runde {})", st.round_number);
                    if slot.pending_chips.is_some() {
                        chip_stages += 1;
                    }
                    id as usize
                } else {
                    let mut ids: Vec<usize> = slot.choices.iter().map(|(id, _)| *id).collect();
                    ids.sort_unstable();
                    ids.dedup();
                    *ids.choose(&mut rng).unwrap()
                };
                let ends_tiling = solver_turn && slot.choices.iter().any(|(i, c)| *i == id && matches!(c, Choice::TilingEnd));
                if ends_tiling {
                    // Referenz bis "End" mit den direkten Loeser-Schritten fortschreiben.
                    let mut r = reference.take().expect("Referenz gesetzt");
                    let mut g = Game { state: r.clone() };
                    loop {
                        match best_first_step_exact_or_valued(&g.state, 0, None) {
                            TilingStep::Place(ta) => {
                                g.apply_single_tiling(0, &ta).expect("Loeser-Platzierung legal");
                            }
                            TilingStep::Chips { row, chips } => {
                                assert!(apply_bonus_chips_with(&mut g.state.players[0], row, &chips));
                            }
                            TilingStep::End => break,
                        }
                    }
                    r = g.state;
                    let want = crate::serialize::state_to_json_exact(&r, false)["players"][0].clone();
                    let got = crate::serialize::state_to_json_exact(&slot.game.state, false)["players"][0].clone();
                    assert!(!want.is_null(), "Serialisierung ohne players");
                    assert_eq!(got, want, "Seed {seed} Runde {}: Brett weicht vom direkten Loeser ab", r.round_number);
                    compared += 1;
                }
                slot.step(id, false, false, false);
            }
            assert!(!slot.truncated, "Seed {seed}: abgeschnitten ({:?})", slot.error);
        }
        assert!(compared >= 24 * 4, "zu wenige Tiling-Phasen verglichen: {compared}");
        eprintln!("Loeser-Arm: {compared} Tiling-Phasen verglichen, {chip_stages} Chip-Stufen-Entscheide");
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

    /// Die ausstehende Strafe des P5-Potentials ist genau das, was am Rundenende abgezogen
    /// wird: zuletzt vor dem Rundenende gesehene Strafsteine <= abgerechnete Strafe (im
    /// Schritt, der die Runde schliesst, koennen noch Ueberlaeufe dazukommen), und in der
    /// Mehrzahl der Runden exakt gleich.
    #[test]
    fn pending_penalty_matches_round_end_floor_penalty() {
        let (mut rounds, mut exact) = (0usize, 0usize);
        for seed in 0..8u64 {
            let mut slot = GameSlot::new(0, 0, true);
            slot.reset(seed, (seed % 2) as usize, true, false, false, false);
            let mut rng = StdRng::seed_from_u64(seed ^ 0xF100);
            let mut last = [0i32; 2];
            let mut guard = 0;
            while !slot.done {
                guard += 1;
                assert!(guard < 10_000);
                let r_before = slot.game.state.round_number;
                for pi in 0..2 {
                    last[pi] = slot.game.state.players[pi].broken_penalty();
                    let d = slot.potential(pi, 1.0, true, false, 0.0) - slot.potential(pi, 1.0, false, false, 0.0);
                    assert!((d - GameSlot::pending_penalty(&slot.game.state.players[pi]) as f64).abs() < 1e-9, "{d}");
                }
                let mut ids: Vec<usize> = slot.choices.iter().map(|(id, _)| *id).collect();
                ids.sort_unstable();
                ids.dedup();
                let id = *ids.choose(&mut rng).unwrap();
                slot.step(id, false, false, false);
                if slot.done || slot.game.state.round_number != r_before {
                    for pi in 0..2 {
                        let pl = &slot.game.state.players[pi];
                        let booked = *pl.floor_penalties_per_round.last().unwrap();
                        assert!(booked >= -last[pi], "Seed {seed}: gebucht {booked}, gesehen {}", -last[pi]);
                        rounds += 1;
                        exact += usize::from(booked == -last[pi]);
                    }
                }
            }
            assert_eq!(slot.potential(0, 1.0, true, false, 0.5), slot.game.state.players[0].score_unclamped as f64);
            assert_eq!(slot.potential(0, 1.0, false, true, 0.5), slot.game.state.players[0].score_unclamped as f64);
        }
        assert!(exact * 2 > rounds, "nur {exact} von {rounds} Rundenenden exakt");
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
        // Seit K2 setzt die Umgebung das Tor `stack_stop_node` fuer beide Sitze
        // (Konfiguration, kein Spielzustand); sonst muss alles gleich sein.
        assert_eq!(slot.game.state.stack_stop_node, [true; crate::state::NUM_PLAYERS]);
        let mut env_state = slot.game.state.clone();
        env_state.stack_stop_node = [false; crate::state::NUM_PLAYERS];
        assert_eq!(
            crate::serialize::state_to_json_exact(&env_state, false),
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
            self.fork_with_rng(self.seed)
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
                    || self.stack_stopped()
                    || self.pending_chips.is_some()
                    || st.pending_dome_choice.is_some()
                    || st.pending_return_order.is_some()
                    || st.pending_moon_order.is_some())
        }
    }

    /// Engine-Eingang OHNE K2-Tor (`stack_stop_node` aus), also der Bestand
    /// ohne Verdecken: die Referenz, gegen die die Tests unten das Verdecken
    /// vor "stop" messen. Seit K2 verdeckt `state_to_features_direct` selbst,
    /// sobald das Tor an ist.
    fn engine_features_without_gate(st: &GameState) -> Vec<f32> {
        let mut s = st.clone();
        s.stack_stop_node = [false; crate::state::NUM_PLAYERS];
        state_to_features_direct(&s)
    }

    /// Erwarteter Basisvektor (888) der Umgebung: `state_to_features_direct`,
    /// im Zieh-Zustand vor "stop" mit gesetzten Masken-Bits der verdeckt
    /// gezogenen Platten (`hide_drawn_plate_identities`), ausser den aus dem
    /// eigenen Rueckgabeblock gezogenen (`GameSlot::known_drawn_mask`).
    fn expected_env_base(slot: &GameSlot, st: &GameState) -> Vec<f32> {
        let mut f = engine_features_without_gate(st);
        for i in hidden_mask_indices(slot, st) {
            f[i] = 1.0;
        }
        f
    }

    /// Indizes der Kuppelstapel-Maske, die `hide_drawn_plate_identities` setzt
    /// (sortiert): unbekannte gezogene Platten im Zieh-Zustand vor "stop".
    fn hidden_mask_indices(slot: &GameSlot, st: &GameState) -> Vec<usize> {
        let mut v = Vec::new();
        if in_stack_draw(st) && !slot.stack_stopped() {
            for t in &st.pending_stack_draw {
                if !is_known_drawn(slot.known_drawn_mask(), t.tile_id) {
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
            Choice::Draft(Action::StopDrawStack) => Some("stack_stop"),
            Choice::Draft(Action::ChooseReturnFirst(_)) => Some("return_first"),
            Choice::Draft(Action::ChooseMoonTop(_)) => Some("moon_top"),
            Choice::Draft(Action::Stone(_)) => Some("stone"),
            Choice::TilingChips { .. } => Some("chip_row"),
            Choice::ChipPick { .. } => Some("chip_pick"),
            _ => None,
        }
    }

    /// Gegenstueck zum Blindheitsbeleg (`tools/probes/hidden_stage_probe.py`):
    /// fuer Zufallszustaende werden ALLE legalen ersten Stufen einzeln
    /// angewandt; jede, nach der eine Zwischenstufe offen ist, muss mit dem
    /// Block (Breite 1790) einen anderen Flachvektor ergeben als jede andere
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
                let hidden = in_stack_draw(&slot.game.state) && !slot.stack_stopped() && !slot.done;
                if guard % 7 == 0 || hidden {
                    let actor = slot.to_move() as usize;
                    let mut st = slot.game.state.clone();
                    st.current_player = actor;
                    let raw = engine_features_without_gate(&st);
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
        for kind in ["start_slot", "dome_slot", "stack_slot", "return_first", "moon_top", "chip_row", "chip_pick"] {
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
    /// (a) VOR "stop" ist der Eingang (Flach 888/936/1790/1838, Planes, Maske)
    ///     unabhaengig von den Vorderseiten: Zwilling mit einer gezogenen
    ///     Platte, die gegen eine TYPGLEICHE Platte aus dem unbekannten
    ///     Stapelpraefix getauscht ist (gleiche Rueckseiten, gleiche
    ///     Gesamtmenge verdeckter Platten);
    /// (b) NACH "stop" unterscheiden sich die beiden Eingaenge (Breite 1790),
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
                            // Gegenprobe am Engine-Eingang OHNE Tor (Bestand): er verraet die
                            // zwei getauschten Platten. MIT Tor (seit K2) ist er gleich.
                            let (ra, rb) = (engine_features_without_gate(&f.game.state), engine_features_without_gate(&g.game.state));
                            assert_eq!(
                                state_to_features_direct(&f.game.state),
                                state_to_features_direct(&g.game.state),
                                "Seed {seed}: Engine-Eingang mit Tor sieht Vorderseiten vor stop"
                            );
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
                    // Seit K2 ist "stop" ein Engine-Zug: er setzt NUR
                    // `stack_draw_stopped` (und eine Logzeile), sonst nichts.
                    let mut before = f.game.state.clone();
                    let mut f2 = f.fork();
                    f2.step(STOP_ID, false, true, false);
                    assert!(f2.game.state.stack_draw_stopped, "Seed {seed}: stop setzt das Flag nicht");
                    let mut after = f2.game.state.clone();
                    after.stack_draw_stopped = false;
                    after.log.clear();
                    before.log.clear();
                    assert_eq!(
                        crate::serialize::state_to_json_exact(&after, false),
                        crate::serialize::state_to_json_exact(&before, false),
                        "Seed {seed}: stop aendert mehr als das Flag"
                    );
                    assert!(!f2.choices.is_empty(), "Seed {seed}");
                    for (id, c) in &f2.choices {
                        assert!(matches!(c, Choice::Draft(Action::ChooseDrawStackSlot(_))), "Seed {seed}: nach stop {c:?}");
                        assert!((10..=171).contains(id), "Seed {seed}: ID {id}");
                    }
                    // Nach "stop" wieder bytegleich zum Engine-Eingang, vor "stop"
                    // genau um die verdeckten Masken-Bits verschieden.
                    let raw = engine_features_without_gate(&f.game.state);
                    assert_eq!(raw, state_to_features_direct(&f2.game.state), "Seed {seed}: Engine-Eingang nach stop");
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
                            let st = EnvStage { start: None, stack_choice_after_stop: true, chips: None, known_drawn_mask: 0 };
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
                    assert!(!f2.stack_stopped(), "Seed {seed}: Stufe nach Wahl nicht zurueckgesetzt");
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
            assert_eq!(slot.known_drawn_mask(), 0, "Seed {seed}: Praefix-Platte als bekannt markiert");
            assert_eq!((slot.stack_draws, slot.stack_draws_own_block), (1, 0), "Seed {seed}");
            if !slot.choices.iter().any(|(id, _)| *id == PEEK_ID) {
                continue;
            }
            slot.step(PEEK_ID, false, true, false);
            assert!(!slot.done, "Seed {seed}: {:?}", slot.error);
            assert_eq!(slot.known_drawn_mask(), 1u32 << o0.tile_id, "Seed {seed}: eigene Platte nicht bekannt");
            assert_eq!((slot.stack_draws, slot.stack_draws_own_block, slot.stack_draws_foreign_block), (2, 1, 0));
            assert!(in_stack_draw(&slot.game.state) && !slot.stack_stopped());
            built += 1;
            // Eingang des Originals: o0 sichtbar, x0 verdeckt.
            let v = slot.observe_flat(W_PV);
            let raw = engine_features_without_gate(&slot.game.state);
            assert_eq!(v[MASK + x0.tile_id], 1.0, "Seed {seed}: x0 nicht verdeckt");
            assert_eq!(v[MASK + o0.tile_id], raw[MASK + o0.tile_id], "Seed {seed}: o0 verdeckt");
            assert_eq!(v[MASK + o0.tile_id], 0.0, "Seed {seed}: o0 noch im Pool?");
            let mut one = slot.game.state.clone();
            one.pending_stack_draw = vec![o0.clone()];
            let st1 = EnvStage { start: None, stack_choice_after_stop: false, chips: None, known_drawn_mask: 1u32 << o0.tile_id };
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
                // Die Herkunft haengt seit K2 an der POSITION
                // (`pending_stack_draw_known`): `other` erbt "bekannt" von o0.
                assert!(g.game.state.drawn_plate_known(pos));
                assert_eq!(g.known_drawn_mask(), 1u32 << other);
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
                    assert_eq!(f2.known_drawn_mask(), 0, "Seed {seed}: Maske nach der Wahl");
                }
            }
            assert!(STACK_DRAWN_MAX_PLATES * PLATE_PATTERN_VALUES + KNOWN_DRAWN_PLATES_OFFSET == crate::pending_stage::FLAG_CHIP_SELECTION);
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

    // ── Chip-Einzelwahl (Chip-Zwischenstufe) ─────────────────────────────────

    /// Zufaellige Hand (Teilmenge des Vorrats in Zufallsreihenfolge) und eine
    /// unvollstaendige Reihe mit mindestens einem Stein.
    fn random_chip_player(rng: &mut StdRng, max_hand: usize) -> (PlayerBoard, usize) {
        use rand::seq::SliceRandom;
        use rand::RngExt;
        let mut pool = crate::dome::build_bonus_chip_pool();
        pool.shuffle(rng);
        let n = rng.random_range(0..=max_hand);
        let mut p = PlayerBoard::new(0, "P");
        p.bonus_chips = pool.into_iter().take(n).collect();
        let row = rng.random_range(1..6usize); // Kapazitaet row+1 >= 2
        let filled = rng.random_range(1..=row);
        let color = *TileColor::NORMAL.choose(rng).unwrap();
        p.pattern_lines[row].add_tiles(&vec![color; filled]);
        (p, row)
    }

    /// Alle Auswahlen (Zaehler je Chip-Art), die ueber Einzelschritte als
    /// gueltige Allokation erreichbar sind, plus Zahl der Knoten, an denen eine
    /// gueltige Auswahl noch erweitert werden durfte.
    fn reachable_chip_outcomes(p: &PlayerBoard, row: usize) -> (std::collections::BTreeSet<[u8; BONUS_CHIP_KINDS]>, u64) {
        let mut out = std::collections::BTreeSet::new();
        let mut seen = std::collections::HashSet::new();
        let mut extendable_valid = 0u64;
        let mut stack = vec![PendingChips { pattern_row: row, chosen: [0; BONUS_CHIP_KINDS] }];
        while let Some(pc) = stack.pop() {
            if !seen.insert(pc.chosen) {
                continue;
            }
            let Some((legal, valid)) = chip_stage_options(p, &pc) else { continue };
            if valid {
                out.insert(pc.chosen);
                if !legal.is_empty() {
                    extendable_valid += 1;
                }
            }
            for k in legal {
                let mut q = pc;
                q.chosen[k] += 1;
                stack.push(q);
            }
        }
        (out, extendable_valid)
    }

    /// Befund 1: die gierige Allokation findet GENAU DANN eine, wenn es
    /// irgendeine gueltige gibt (`chip_allocations`, vollstaendige Aufzaehlung
    /// bis 14 Chips). Die Reihen-Legalitaet ueber `can_complete_row_with_chips`
    /// schliesst also keine nur nicht-gierig komplettierbare Reihe aus.
    #[test]
    fn greedy_finds_allocation_iff_any_exists() {
        let mut rng = StdRng::seed_from_u64(0xC41F);
        let (mut states, mut completable, mut multi) = (0u64, 0u64, 0u64);
        for _ in 0..20_000 {
            let (p, row) = random_chip_player(&mut rng, 12);
            let allocs = crate::round_end::chip_allocations(&p, row);
            let greedy = greedy_chip_alloc(&p, row);
            assert_eq!(greedy.is_some(), !allocs.is_empty(), "Hand {:?}, Reihe {row}", p.bonus_chips);
            states += 1;
            completable += (!allocs.is_empty()) as u64;
            multi += (allocs.len() > 1) as u64;
        }
        eprintln!("greedy_iff_any: {states} Zustaende, {completable} komplettierbar, {multi} mit > 1 Allokation");
        assert!(completable > 1000 && multi > 100, "Stichprobe zu duenn");
    }

    /// Ueber Einzelschritte erreichbare Allokationen = `chip_allocations` bis
    /// auf Duplikate (gleiche Mehrfachmenge von Chip-Arten), an vielen
    /// Zustaenden; jede erreichbare Auswahl komplettiert die Reihe ueber
    /// `apply_bonus_chips_with`. Befund 2: gezaehlt, wie oft eine gueltige
    /// Auswahl noch erweitert werden darf (dann ist "Abschluss" noetig).
    #[test]
    fn chip_steps_reach_exactly_chip_allocations() {
        let mut rng = StdRng::seed_from_u64(0xC42F);
        let (mut states, mut outcomes, mut non_greedy, mut extendable) = (0u64, 0u64, 0u64, 0u64);
        for _ in 0..5_000 {
            let (p, row) = random_chip_player(&mut rng, 10);
            let want: std::collections::BTreeSet<[u8; BONUS_CHIP_KINDS]> = crate::round_end::chip_allocations(&p, row)
                .iter()
                .map(|a| chip_counts_of(&p, a))
                .collect();
            let (got, ext) = reachable_chip_outcomes(&p, row);
            assert_eq!(got, want, "Hand {:?}, Reihe {row}", p.bonus_chips);
            let greedy = greedy_chip_alloc(&p, row).map(|g| chip_counts_of(&p, &g));
            for c in &got {
                let idx = chip_selection_indices(&p, c);
                assert_eq!(chip_counts_of(&p, &idx), *c);
                let mut q = p.clone();
                assert!(apply_bonus_chips_with(&mut q, row, &idx), "Auswahl {c:?} nicht anwendbar");
                assert!(q.pattern_lines[row].is_complete());
                if Some(*c) == greedy {
                    // Gleiche Mehrfachmenge -> gleicher Folgezustand wie die gierige Regel.
                    let mut g = p.clone();
                    assert!(crate::round_end::apply_bonus_chips_to_row(&mut g, row));
                    assert_eq!(format!("{:?}", g.bonus_chips), format!("{:?}", q.bonus_chips));
                } else {
                    non_greedy += 1;
                }
            }
            states += 1;
            outcomes += got.len() as u64;
            extendable += ext;
        }
        eprintln!(
            "chip_steps: {states} Zustaende, {outcomes} erreichbare Allokationen (davon {non_greedy} nicht gierig), \
             {extendable} gueltige, noch erweiterbare Auswahlen"
        );
        assert!(non_greedy > 0 && extendable > 0);
    }

    /// Gegenfall `tiling_solver::tests::greedy_chip_alloc_tradeoff_in_contention`:
    /// gierig verbrennt Reihe 3 beide Doppel-Chips [blau,rot], danach ist Reihe
    /// 4 nicht mehr zahlbar. In `BatchEnv` ist die bessere Allokation waehlbar:
    /// Reihe 3 mit [rot] + [blau,rot], dann Reihe 4 mit [blau] + [blau,rot].
    #[test]
    fn contention_case_better_allocation_is_choosable() {
        use crate::dome::BonusChip;
        use crate::tile::TileColor::{Blau, Rot};
        let mut slot = GameSlot::new(7, 0, false);
        {
            let s = &mut slot.game.state;
            for p in s.players.iter_mut() {
                p.start_tile_pending = false;
            }
            s.phase = Phase::Tiling;
            s.current_player = 0;
            let tile = crate::dome::build_dome_tile_pool()[2].clone();
            let p = &mut s.players[0];
            p.dome_grid.place_dome_tile(tile, 1, 0).unwrap();
            p.pattern_lines[2].add_tiles(&[Rot, Rot]);
            p.pattern_lines[3].add_tiles(&[Blau, Blau, Blau]);
            p.bonus_chips = vec![
                BonusChip { chip_id: 0, colors: vec![Blau, Rot] },
                BonusChip { chip_id: 1, colors: vec![Blau, Rot] },
                BonusChip { chip_id: 2, colors: vec![Blau] },
                BonusChip { chip_id: 3, colors: vec![Rot] },
            ];
        }
        slot.refresh_choices();
        let kind = |c: &[TileColor]| {
            bonus_chip_kind_from_sig(c.iter().fold(0u8, |m, x| m | (1u8 << (*x as u8)))).unwrap()
        };
        let (k_r, k_b, k_br) = (kind(&[Rot]), kind(&[Blau]), kind(&[Blau, Rot]));
        let ids = |s: &GameSlot| s.choices.iter().map(|(id, _)| *id).collect::<Vec<_>>();
        // Reihe 3 (idx 2) waehlen: nur Chip-Einzelwahlen danach, Block zeigt Zielreihe.
        assert!(ids(&slot).contains(&397), "Reihe 3 per Chips legal: {:?}", ids(&slot));
        slot.step(397, false, true, true);
        assert_eq!(slot.pending_chips.map(|p| p.pattern_row), Some(2));
        let w = crate::pending_stage::PENDING_STAGE_ONLY_INPUT_SIZE;
        let f = slot.observe_flat(w);
        let b = INPUT_SIZE;
        assert_eq!(f[b + crate::pending_stage::FLAG_CHIP_SELECTION], 1.0);
        assert_eq!(f[b + crate::pending_stage::CHIP_TARGET_ROW_OFFSET + 2], 1.0);
        let mut picks = ids(&slot);
        picks.sort_unstable();
        let mut want = vec![chip_pick_action_id(k_r), chip_pick_action_id(k_b), chip_pick_action_id(k_br)];
        want.sort_unstable();
        assert_eq!(picks, want, "alle drei Arten waehlbar (blau als 3-beliebig-Anteil)");
        slot.step(chip_pick_action_id(k_r), false, true, true);
        let f = slot.observe_flat(w);
        assert_eq!(f[b + crate::pending_stage::CHIP_CHOSEN_OFFSET + k_r], 0.5, "ein [rot] gewaehlt");
        slot.step(chip_pick_action_id(k_br), false, true, true);
        // {rot, blau+rot} ist gueltig, darf aber noch erweitert werden: Abschluss legal.
        assert!(ids(&slot).contains(&CHIP_FINISH_ACTION_ID), "{:?}", ids(&slot));
        slot.step(CHIP_FINISH_ACTION_ID, false, true, true);
        assert!(slot.pending_chips.is_none());
        assert_eq!(slot.applied_log.last().unwrap()["applied_chips"]["greedy"], json!(false));
        assert!(slot.game.state.players[0].pattern_lines[2].is_complete());
        // Reihe 4 (idx 3) ist jetzt noch zahlbar: [blau] + [blau,rot].
        assert!(ids(&slot).contains(&398), "Reihe 4 per Chips legal: {:?}", ids(&slot));
        slot.step(398, false, true, true);
        slot.step(chip_pick_action_id(k_b), false, true, true);
        slot.step(chip_pick_action_id(k_br), false, true, true);
        // Gueltig und Hand leer: sofort angewandt, ohne Abschluss.
        assert!(slot.pending_chips.is_none());
        assert!(slot.game.state.players[0].pattern_lines[3].is_complete());
        assert!(slot.game.state.players[0].bonus_chips.is_empty());
        assert_eq!(slot.chip_allocations_applied, 2);
        assert_eq!(slot.chip_allocations_non_greedy, 1, "Reihe 4 mit dem Rest ist zugleich die gierige Wahl");
        assert_eq!(slot.chip_finishes, 1);
        assert_eq!(slot.chip_picks, 4);
        assert!(!slot.done && slot.error.is_none());
    }

    /// Zufallspartien: die Chip-Stufe tritt auf, nicht-gierige Allokationen
    /// werden angewandt, keine Partie bricht ab, in der Stufe sind nur
    /// Chip-IDs legal, und ausserhalb der Stufe ist der Chip-Teil des Blocks 0.
    #[test]
    fn chip_stage_in_random_games() {
        let (mut applied, mut non_greedy, mut picks, mut stage_states) = (0u64, 0u64, 0u64, 0u64);
        let w = crate::pending_stage::PENDING_STAGE_ONLY_INPUT_SIZE;
        let chip_block = INPUT_SIZE + crate::pending_stage::FLAG_CHIP_SELECTION..w;
        for seed in 0..60u64 {
            let mut slot = GameSlot::new(0, 0, true);
            slot.reset(seed, (seed % 2) as usize, true, false, true, false);
            let mut rng = StdRng::seed_from_u64(seed ^ 0xC0C0);
            while !slot.done {
                let f = slot.observe_flat(w);
                if slot.pending_chips.is_some() {
                    stage_states += 1;
                    assert_eq!(f[INPUT_SIZE + crate::pending_stage::FLAG_CHIP_SELECTION], 1.0);
                    for (id, c) in &slot.choices {
                        assert!(matches!(c, Choice::ChipPick { .. } | Choice::ChipFinish), "{c:?}");
                        assert!((226..=241).contains(id));
                    }
                } else {
                    assert!(f[chip_block.clone()].iter().all(|x| *x == 0.0), "Seed {seed}: Chip-Block ausserhalb der Stufe");
                }
                let ids: Vec<usize> = slot.choices.iter().map(|(id, _)| *id).collect();
                let id = *ids.choose(&mut rng).unwrap();
                slot.step(id, false, true, false);
            }
            assert!(!slot.truncated, "Seed {seed}: {:?}", slot.error);
            assert_eq!(slot.tiling_id_collisions, 0);
            applied += slot.chip_allocations_applied;
            non_greedy += slot.chip_allocations_non_greedy;
            picks += slot.chip_picks;
        }
        eprintln!(
            "chip_stage_random: {stage_states} Stufen-Zustaende, {picks} Einzelwahlen, {applied} Allokationen, \
             davon {non_greedy} nicht gierig"
        );
        assert!(applied > 0 && non_greedy > 0);
    }

    #[test]
    fn chip_kind_ids_roundtrip() {
        let mut sigs = std::collections::HashSet::new();
        for k in 0..BONUS_CHIP_KINDS {
            let sig = bonus_chip_kind_sig(k).unwrap();
            assert_eq!(bonus_chip_kind_from_sig(sig), Some(k));
            assert!(sigs.insert(sig));
            let id = chip_pick_action_id(k);
            assert!((226..=240).contains(&id));
            assert_eq!(crate::features::chip_kind_from_action_id(id), Some(k));
        }
        assert_eq!(bonus_chip_kind_sig(BONUS_CHIP_KINDS), None);
        assert_eq!(crate::features::chip_kind_from_action_id(225), None);
        assert_eq!(crate::features::chip_kind_from_action_id(CHIP_FINISH_ACTION_ID), None);
        // Jeder Chip des Vorrats hat eine Art; 10 verschiedene Arten.
        let pool: std::collections::HashSet<usize> = crate::dome::build_bonus_chip_pool()
            .iter()
            .map(|c| bonus_chip_kind_from_sig(chip_sig(c)).expect("Art"))
            .collect();
        assert_eq!(pool.len(), 10);
    }

    /// P3-Abnahme (`PREREG_ppo_entity_training.md` par.5): Tessa auf BEIDEN Sitzen
    /// ueber `tessa_decide` spielt Partie fuer Partie dasselbe wie
    /// `self_play::run_net_vs_net_arena` mit demselben Netz auf beiden Seiten (Seed,
    /// Startspieler 0, Sims klein). Verglichen: Endstand, Sieger und das ganze
    /// Partie-Log (Namen angeglichen). Damit ist Tessas Seite in der gemischten
    /// Partie derselbe Code-Weg wie in der Arena; dort zaehlt ihr Suchstrom nur
    /// ihre eigenen Entscheidungen (siehe `TessaSide`).
    /// Netzlose Seite (`load_heuristic`, PREREG_critic_excursions.md par.3a): auf beiden
    /// Sitzen spielt sie Partien ohne Fehler zu Ende, und derselbe Seed ergibt dieselbe
    /// Partie (der Suchstrom haengt nur an Partie-Seed und Entscheidungszaehler).
    #[test]
    fn heuristic_side_finishes_and_is_deterministic() {
        let t = TessaSide {
            net: None,
            search_config: crate::net_mcts::SearchConfig::from_env(),
            sims: 8,
            c_puct: 0.3,
            extended_nodes: false,
        };
        for seed in [5u64, 2026, 900_001] {
            let play = || {
                let mut slot = GameSlot::new(0, 0, false);
                slot.reset_with_tessa(seed, (seed % 2) as usize, true, true, true, false,
                                      Some(([true, true], false, [TESSA_ALL_PHASES; 2])));
                let mut guard = 0;
                while !slot.done {
                    guard += 1;
                    assert!(guard < 2_000, "Seed {seed}: Partie endet nicht");
                    slot.tessa_decide(&t, true, true, false).expect("Heuristik am Zug");
                }
                assert!(!slot.truncated, "Seed {seed}: {:?}", slot.error);
                (slot.game.state.players[0].score, slot.game.state.players[1].score, slot.game.state.log.clone())
            };
            let (a, b) = (play(), play());
            assert_eq!(a, b, "Seed {seed}: nicht deterministisch");
        }
    }

    #[test]
    fn tessa_on_both_seats_reproduces_net_vs_net_arena() {
        let path = crate::net::test_champion_model_path();
        let model = path.to_str().unwrap().to_string();
        let net = crate::net::Net::load_auto(&model)
            .unwrap_or_else(|e| panic!("{model}: {e} -- Test darf nicht leer gruen laufen"));
        let ext = crate::net_mcts::net_supports_extended_action_nodes(&net);
        let net = std::sync::Arc::new(net);
        // Env-Defaults UND die Champion-Spec (Startsuche an, Stichentscheid, Huelle aus):
        // erst die Spec deckt den Startsetzungs-Zweig `search_start_placement_isolated` ab.
        let spec = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../models/{}.spec.json", crate::net::test_champion_name()));
        let spec_cfg = crate::net_mcts::SearchConfig::from_spec_file(spec.to_str().unwrap())
            .unwrap_or_else(|e| panic!("{spec:?}: {e} -- Test darf nicht leer gruen laufen"));
        assert_eq!(spec_cfg.start_by_search, 1, "Champion-Spec soll die Startsuche einschalten");
        let runs = [(crate::net_mcts::SearchConfig::from_env(), [11u64, 2026]), (spec_cfg, [777_001, 4242])];
        for (cfg, seeds) in runs {
            let t = TessaSide { net: Some(net.clone()), search_config: cfg, sims: 8, c_puct: 1.5, extended_nodes: ext };
            for seed in seeds {
                let raw = crate::self_play::run_net_vs_net_arena(
                    &model, &model, 8, 8, 1, 0, 1, 1.5, 1.5, true, Some(vec![seed]), cfg, cfg,
                )
                .expect("Arena");
                let games: Vec<Value> = serde_json::from_str(&raw).unwrap();
                let arena = &games[0];
                let mut slot = GameSlot::new(0, 0, true);
                slot.reset_with_tessa(seed, 0, true, true, true, false, Some(([true, true], ext, [TESSA_ALL_PHASES; 2])));
                let mut guard = 0;
                while !slot.done {
                    guard += 1;
                    assert!(guard < 2_000, "Seed {seed}: Partie endet nicht");
                    slot.tessa_decide(&t, true, true, false).expect("Tessa am Zug");
                }
                assert!(!slot.truncated, "Seed {seed}: {:?}", slot.error);
                let st = &slot.game.state;
                assert_eq!(arena["scores"], json!([st.players[0].score, st.players[1].score]), "Seed {seed}: Endstand");
                assert_eq!(arena["winner"], json!(determine_winner(st)), "Seed {seed}: Sieger");
                let log_env: Vec<String> = st.log.iter().map(|l| l.replace("P1", "NetzA").replace("P2", "NetzB")).collect();
                let log_arena: Vec<String> = serde_json::from_value(arena["log"].clone()).expect("Arena-Log");
                assert_eq!(log_env.len(), log_arena.len(), "Seed {seed}: Log-Laenge");
                for (k, (a, b)) in log_env.iter().zip(log_arena.iter()).enumerate() {
                    assert_eq!(a, b, "Seed {seed}: Log-Zeile {k}");
                }
            }
        }
    }

    /// P3b-Abnahme (`PREREG_ppo_entity_training.md` par.5): `successors` liefert je
    /// verschiedener legaler ID genau eine Folgepartie; in den ausgeschlossenen
    /// Zustaenden (Startsetzung, Stapelzug, Chip-Stufe) keine. Fuer Entscheidungen
    /// ohne Zufallszug (kein Ziehen, kein Rundenwechsel bis zur Folgestellung) ist die
    /// Sicht des Ziehenden auf die Folgestellung (Flachvektor und Planes) GLEICH der nach
    /// `step` auf der echten Partie: die Determinisierung aendert nur, was er nicht sieht. Das Original bleibt
    /// per `&self` unveraendert.
    #[test]
    fn successors_match_real_step_on_visible_information() {
                let (mut checked, mut compared, mut excluded) = (0usize, 0usize, 0usize);
        for seed in 0..12u64 {
            let mut slot = GameSlot::new(0, 0, true);
            slot.reset(seed, (seed % 2) as usize, true, true, true, false);
            let mut rng = StdRng::seed_from_u64(seed ^ 0xA11);
            let mut guard = 0;
            while !slot.done {
                guard += 1;
                assert!(guard < 5_000);
                let st = &slot.game.state;
                let must_exclude = start_actor(st).is_some()
                    || in_stack_draw(st)
                    || slot.stack_stopped()
                    || slot.pending_chips.is_some();
                match slot.successors(seed.wrapping_mul(31).wrapping_add(guard), true, true) {
                    None => {
                        assert!(must_exclude, "Seed {seed}: Vorausschau ohne Grund ausgeschlossen");
                        excluded += 1;
                    }
                    Some(succ) => {
                        assert!(!must_exclude, "Seed {seed}: Vorausschau in ausgeschlossenem Zustand");
                        let mut ids: Vec<usize> = slot.choices.iter().map(|(i, _)| *i).collect();
                        ids.sort_unstable();
                        ids.dedup();
                        let mut got: Vec<usize> = succ.iter().map(|(i, _)| *i).collect();
                        got.sort_unstable();
                        assert_eq!(got, ids, "Seed {seed}: Kandidaten = verschiedene legale IDs");
                        checked += 1;
                        for (id, c) in &succ {
                            assert!(!c.truncated, "Seed {seed}, ID {id}: {:?}", c.error);
                            let choice = slot.choices.iter().find(|(i, _)| i == id).unwrap().1.clone();
                            let actor = st.current_player;
                            let view = |g: &GameSlot| {
                                let mut v = g.game.state.clone();
                                v.current_player = actor;
                                let mut f = state_to_features_direct(&v);
                                f.extend(state_to_planes_direct(&v));
                                f
                            };
                            let mut real = slot.fork();
                            real.step(*id, true, true, false);
                            // Zufallsmomente erkennen, ohne sie aufzuzaehlen: derselbe Zug auf einer
                            // Kopie mit anderem RNG; weicht die Sicht ab, hat der Zug gezogen
                            // (Stapel, Rundenwechsel, Neuziehen einer Manufaktur). Dazu das Aufdecken
                            // verdeckter Bonus-Chips: die hat die Determinisierung gemischt, ihre
                            // Farbe steht erst nach dem Aufdecken im Vektor (features.rs `chip_mask`).
                            let mut real2 = slot.fork_with_rng(slot.seed ^ 0x5EED_2);
                            real2.step(*id, true, true, false);
                            // Verdeckte Chips auf Manufakturen: aufgedeckt ODER vom Nehmenden
                            // eingesammelt, beides ein Zug ins Verdeckte.
                            let hidden_chips =
                                |g: &GameState| g.factories.iter().filter(|f| f.bonus_chip.is_some() && !f.bonus_chip_revealed).count();
                            let random = matches!(choice, Choice::Draft(Action::DrawStackPeek) | Choice::TilingEnd)
                                || hidden_chips(&real.game.state) != hidden_chips(st)
                                || real.done != real2.done
                                || (!real.done && view(&real) != view(&real2));
                            let same_round = !c.done
                                && !real.done
                                && c.game.state.round_number == st.round_number
                                && real.game.state.round_number == st.round_number
                                && !in_stack_draw(&c.game.state)
                                && !in_stack_draw(&real.game.state);
                            if !random && same_round {
                                assert_eq!(c.to_move(), real.to_move(), "Seed {seed}, ID {id}: Zugrecht");
                                // Sicht des ZIEHENDEN auf die Folgestellung: sie darf sich nicht
                                // aendern. (Die Sicht des Gegners darf es: die Determinisierung aus
                                // Sicht des Ziehenden mischt dessen Rueckgabeblock in sich, den der
                                // Gegner kennt, der Ziehende nicht; Abschnitte 15/18 des Vektors.)
                                let (oc, orl) = (view(c), view(&real));
                                let diff: Vec<(usize, f32, f32)> =
                                    (0..oc.len()).filter(|&k| oc[k] != orl[k]).map(|k| (k, oc[k], orl[k])).collect();
                                assert!(diff.is_empty(), "Seed {seed}, ID {id}: Beobachtung weicht ab an {diff:?}");
                                compared += 1;
                            }
                        }
                    }
                }
                let mut ids: Vec<usize> = slot.choices.iter().map(|(i, _)| *i).collect();
                ids.sort_unstable();
                ids.dedup();
                let id = *ids.choose(&mut rng).unwrap();
                slot.step(id, true, true, false);
            }
        }
        assert!(checked > 500 && compared > 5_000 && excluded > 100, "zu wenig abgedeckt: {checked} / {compared} / {excluded}");
    }

    /// P3c-Abnahme (`PREREG_ppo_entity_training.md` par.5): mit Phasenmaske spielt Tessa ihren
    /// Sitz NUR in den Phasen der Maske; in den anderen nimmt `step` an diesem Sitz IDs an. Sitz 0
    /// Tessa nur im Tiling, Sitz 1 Tessa ueberall; die uebrigen Entscheide zufaellig. Keine
    /// Partie bricht ab (auch nicht an den Phasengrenzen).
    #[test]
    fn tessa_phase_mask_limits_tessa_to_masked_phases() {
        let path = crate::net::test_champion_model_path();
        let model = path.to_str().unwrap().to_string();
        let net = crate::net::Net::load_auto(&model).unwrap_or_else(|e| panic!("{model}: {e}"));
        let ext = crate::net_mcts::net_supports_extended_action_nodes(&net);
        let t = TessaSide {
            net: Some(std::sync::Arc::new(net)),
            search_config: crate::net_mcts::SearchConfig::from_env(),
            sims: 4,
            c_puct: 1.5,
            extended_nodes: ext,
        };
        let (mut tessa_tiling0, mut policy_drafting0) = (0usize, 0usize);
        for seed in [5u64, 6, 7] {
            let mut slot = GameSlot::new(0, 0, true);
            slot.reset_with_tessa(seed, (seed % 2) as usize, true, true, true, false,
                Some(([true, true], ext, [TESSA_PHASE_TILING, TESSA_ALL_PHASES])));
            let mut rng = StdRng::seed_from_u64(seed);
            let mut guard = 0;
            while !slot.done {
                guard += 1;
                assert!(guard < 5_000, "Seed {seed}: Partie endet nicht");
                let pi = slot.to_move() as usize;
                let st = &slot.game.state;
                let tiling = start_actor(st).is_none() && st.phase == Phase::Tiling;
                if slot.tessa_to_move() {
                    assert!(pi == 1 || tiling, "Seed {seed}: Tessa ausserhalb ihrer Maske am Zug");
                    if pi == 0 {
                        tessa_tiling0 += 1;
                    }
                    slot.tessa_decide(&t, true, true, false).expect("Tessa am Zug");
                } else {
                    assert!(pi == 0 && !tiling, "Seed {seed}: Policy-Zug an Tessas Stelle (Sitz {pi}, Tiling {tiling})");
                    policy_drafting0 += 1;
                    let mut ids: Vec<usize> = slot.choices.iter().map(|(i, _)| *i).collect();
                    ids.sort_unstable();
                    ids.dedup();
                    let id = *ids.choose(&mut rng).unwrap();
                    slot.step(id, true, true, false);
                }
            }
            assert!(!slot.truncated, "Seed {seed}: {:?}", slot.error);
        }
        assert!(tessa_tiling0 > 20 && policy_drafting0 > 50, "{tessa_tiling0} / {policy_drafting0}");
    }

    /// Spielt eine Partie ab `slot` mit einem aus `play_seed` gezogenen Zugstrom zu Ende und
    /// gibt Endstand und Log zurueck (Testhelfer fuer `clone_world`).
    fn play_out(mut slot: GameSlot, play_seed: u64) -> (i32, i32, bool, Vec<String>) {
        let mut rng = StdRng::seed_from_u64(play_seed);
        let mut guard = 0;
        while !slot.done {
            guard += 1;
            assert!(guard < 5_000, "Partie endet nicht");
            let mut ids: Vec<usize> = slot.choices.iter().map(|(i, _)| *i).collect();
            ids.sort_unstable();
            ids.dedup();
            let id = *ids.choose(&mut rng).unwrap();
            slot.step(id, true, true, false);
        }
        let st = &slot.game.state;
        (st.players[0].score, st.players[1].score, slot.truncated,
         st.log.clone())
    }

    /// Laeuft eine Zufallspartie ab und ruft `f` an jedem `every`-ten Entscheid auf.
    fn for_states(seed: u64, every: usize, mut f: impl FnMut(&GameSlot, u64)) {
        let mut slot = GameSlot::new(0, 0, true);
        slot.reset(seed, (seed % 2) as usize, true, true, true, false);
        let mut rng = StdRng::seed_from_u64(seed ^ 0xC10E);
        let mut k = 0usize;
        while !slot.done {
            k += 1;
            assert!(k < 5_000);
            if k % every == 0 {
                f(&slot, k as u64);
            }
            let mut ids: Vec<usize> = slot.choices.iter().map(|(i, _)| *i).collect();
            ids.sort_unstable();
            ids.dedup();
            let id = *ids.choose(&mut rng).unwrap();
            slot.step(id, true, true, false);
        }
    }

    /// R0 Test 1 (`PREREG_coupled_sibling_rollouts.md` par.3): zwei Klone mit gleichem
    /// `world_seed` und gleichen Zuegen ergeben dieselbe Partie; ein anderer `world_seed`
    /// wuerfelt (mindestens irgendwo) eine andere Welt aus.
    #[test]
    fn clone_world_same_seed_same_game() {
        let (mut checked, mut excluded, mut differs) = (0usize, 0usize, 0usize);
        for seed in 0..8u64 {
            for_states(seed, 9, |slot, k| {
                let w = seed.wrapping_mul(1_000_003).wrapping_add(k);
                let Some(a) = slot.clone_world(w) else { excluded += 1; return };
                let b = slot.clone_world(w).expect("gleicher Zustand, gleiches Urteil");
                assert_eq!(format!("{:?}", a.game.state), format!("{:?}", b.game.state), "Seed {seed}/{k}: Welt");
                if let Some(c) = slot.clone_world(w ^ 0x5EED) {
                    if format!("{:?}", c.game.state) != format!("{:?}", a.game.state) {
                        differs += 1;
                    }
                }
                let (ra, rb) = (play_out(a, w ^ 7), play_out(b, w ^ 7));
                assert!(!ra.2, "Seed {seed}/{k}: Klon abgebrochen");
                assert_eq!(ra, rb, "Seed {seed}/{k}: gleiche Welt, gleiche Zuege, andere Partie");
                checked += 1;
            });
        }
        assert!(checked > 100 && excluded > 5 && differs > checked / 4,
                "zu wenig abgedeckt: {checked} / {excluded} / {differs}");
    }

    /// R0 Test 2: ein Klon (und das Ausspielen des Klons) aendert das Original nicht.
    #[test]
    fn clone_world_leaves_original_untouched() {
        let mut checked = 0usize;
        for seed in 20..26u64 {
            for_states(seed, 13, |slot, k| {
                let before = (format!("{:?}", slot.game.state), format!("{:?}", slot.choices), slot.done);
                if let Some(c) = slot.clone_world(seed ^ k) {
                    let _ = play_out(c, k);
                    checked += 1;
                }
                let after = (format!("{:?}", slot.game.state), format!("{:?}", slot.choices), slot.done);
                assert_eq!(before, after, "Seed {seed}/{k}: Original veraendert");
            });
        }
        assert!(checked > 40, "zu wenig abgedeckt: {checked}");
    }

    /// R0 Test 3: die Sicht des Ziehenden (Flachvektor und Planes, Ego-Sicht) auf den Klon
    /// ist gleich der auf das Original; die Auswuerfelung aendert nur, was er nicht sieht.
    /// Dazu dieselben legalen Entscheidungen.
    #[test]
    fn clone_world_keeps_actor_view() {
        let mut checked = 0usize;
        for seed in 40..50u64 {
            for_states(seed, 5, |slot, k| {
                let Some(c) = slot.clone_world(seed.wrapping_mul(97) ^ k) else { return };
                let actor = slot.game.state.current_player;
                let view = |g: &GameSlot| {
                    let mut v = g.game.state.clone();
                    v.current_player = actor;
                    let mut f = state_to_features_direct(&v);
                    f.extend(state_to_planes_direct(&v));
                    f
                };
                let (vc, vo) = (view(&c), view(slot));
                let diff: Vec<usize> = (0..vc.len()).filter(|&i| vc[i] != vo[i]).collect();
                assert!(diff.is_empty(), "Seed {seed}/{k}: Sicht weicht ab an {diff:?}");
                assert_eq!(format!("{:?}", c.choices), format!("{:?}", slot.choices), "Seed {seed}/{k}: legale Entscheidungen");
                checked += 1;
            });
        }
        assert!(checked > 300, "zu wenig abgedeckt: {checked}");
    }
}
