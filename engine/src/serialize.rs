//! Serialisiert den GameState in das JSON-Format der API — Port von
//! engine/serializer.py. Das Frontend rendert nur; keine Spiellogik im Browser.
//!
//! Task #89 (2026-07-25): `json_to_state` (unten) ist die Umkehrung von
//! `state_to_json` -- braucht ein `GameState` fuer einen extern gespeicherten
//! Zustand (z.B. aus `frozen_eval_set.pkl`s `records[i]["state"]`), fuer den
//! es zuvor KEINEN Such-Einstieg gab (siehe `evaluations/STATUS.md`, "Task
//! #89 ... BLOCKIERT"). Siehe Doku-Kommentar direkt bei `json_to_state`.

use rand::seq::SliceRandom;
use rand::Rng;
use rand::SeedableRng;
use serde_json::{json, Map, Value};

use crate::board::{DomeGrid, PatternLine, PlayerBoard, DOME_TILES_PER_ROUND};
use crate::dome::{BonusChip, DomeSpace, DomeTile, SpaceType};
use crate::factory::{Factory, LargeFactory};
use crate::moves::{Action, PendingDomeChoice};
use crate::round_end::{
    can_complete_row_with_chips, generate_tiling_actions, get_pending_tiling_rows,
    row_has_open_matching_slot, TilingAction,
};
use crate::state::{GameState, Phase};
use crate::supply::{Bag, Tower};
use crate::tile::TileColor;
use crate::tiling_solver::solve_round_final_score;
use crate::validation::generate_valid_moves;

/// Zaehlt Vorkommen je Normalfarbe (Reihenfolge `TileColor::NORMAL`) in
/// einem Fliesen-Stapel -- Grundlage fuer die Beutel-/Turm-Farbanteil-
/// Features (siehe features.rs, "was noch zu ziehen ist").
fn color_counts(tiles: &[TileColor]) -> [usize; 5] {
    let mut counts = [0usize; 5];
    for &t in tiles {
        if let Some(i) = TileColor::NORMAL.iter().position(|&c| c == t) {
            counts[i] += 1;
        }
    }
    counts
}

/// Maske je Kuppelplatten-Design (tile_id 0..18): 1, falls das Design noch
/// im verdeckten Stapel liegt -- Nutzer-Anstoss: "dem Netz mitgeben, welche
/// Platten schon aus dem Spiel sind, damit es weiß, was noch im Stapel
/// lauert" (Gemini-Chat-Hinweis, siehe stage2_investigation.md). Die
/// Auslage (`dome_display`) ist bereits an anderer Stelle im JSON codiert
/// (sichtbar), diese Maske betrifft NUR den verdeckten Rest.
fn dome_pool_mask(state: &GameState) -> [u8; crate::dome::NUM_DOME_TILE_DESIGNS] {
    let mut mask = [0u8; crate::dome::NUM_DOME_TILE_DESIGNS];
    for t in &state.dome_tile_pool {
        if t.tile_id < mask.len() {
            mask[t.tile_id] = 1;
        }
    }
    // K2/K3: vor dem Aufhoeren gelten die verdeckt gezogenen Platten (ausser
    // denen aus dem eigenen Rueckgabeblock) als noch im Stapel -- dieselbe
    // Regel wie `features::state_to_features_direct`, damit JSON-Pfad und
    // Python-Zwilling (`neural_net.py::state_to_tensor_python`) gleich bleiben.
    // Die Vorderseiten selbst stehen weiter in `pending_stack_draw`.
    for id in state.hidden_drawn_tile_ids() {
        if id < mask.len() {
            mask[id] = 1;
        }
    }
    mask
}

/// Wild-Anteil der noch verdeckten Stapelplatten (0.5 = neutral, wenn leer)
/// -- explizites Aggregat ergaenzend zu `dome_pool_mask`: die Rueckseite
/// verraet beim Ziehen nur den Typ (Special/Wild, `DomeTile::is_special_type`),
/// nicht die Vorderseite. Relevant z.B. bei der "-3 je offenes Spezialfeld"-
/// Wertungsplatte, um abzuschaetzen ob die naechste gezogene Platte eher
/// Wild oder Special ist (Nutzer-Anstoss). Direkt aus der Maske ableitbar,
/// aber als eigenes Feld spart es Netz/Python-Seite die 18er-Summation.
fn dome_wild_remaining_frac(state: &GameState) -> f64 {
    let total = state.dome_tile_pool.len();
    if total == 0 {
        return 0.5;
    }
    let wild = state.dome_tile_pool.iter().filter(|t| !t.is_special_type()).count();
    wild as f64 / total as f64
}

/// Sichtkonforme Sicht auf den Wissensstand ueber das UNTERE Ende des
/// Kuppelstapels, AUS SICHT VON `state.current_player`
/// (PREREG_dome_stack_information_sets.md par.4/par.15, Nutzer-Entscheid
/// 2026-09-10). Gegenstueck zur Determinisierung
/// [`crate::state::determinize_dome_pool`], nur eben als Merkmalsquelle statt
/// als Sampler -- Variante B (Merkmale fuer den eigenen Rueckgabe-Block)
/// braucht diese Sicht IM RECORD, sonst ist das Merkmal im Training ueberall
/// null.
///
/// Sichtregel, identisch zu der der Determinisierung:
///
/// * das unbekannte Praefix bleibt eine blosse LAENGE (`unknown_prefix`) --
///   dort weiss niemand etwas,
/// * der eigene Block (`returner == current_player`) traegt seine
///   REIHENFOLGE (`types`, oben zuerst) -- der Rueckleger hat sie gewaehlt,
/// * ein fremder Block traegt nur seine MENGE (`special`/`wild`) und seine
///   Laenge; `types` ist dort `null`.
///
/// Bloecke in Stapelreihenfolge von oben nach unten, also aeltester Block
/// zuerst -- genau die Reihenfolge von `dome_pool_known_blocks`.
///
/// Anzeige-seitig ist `current_player` der Spieler am Zug, im Self-Play-Record
/// der Spieler, dessen Entscheidung das Record beschreibt.
fn dome_pool_view(state: &GameState) -> Value {
    dome_pool_view_for(state, state.current_player)
}

/// [`dome_pool_view`] aus Sicht eines AUSDRUECKLICHEN Betrachters `viewer`
/// (Anzeige je menschlichem Sitz, `state_to_view_json`). Mit
/// `viewer == current_player` Byte fuer Byte `dome_pool_view`.
fn dome_pool_view_for(state: &GameState, viewer: usize) -> Value {
    let pool_len = state.dome_tile_pool.len();
    let unknown_prefix = state.dome_pool_unknown_prefix_len();
    let mut start = unknown_prefix.min(pool_len);
    let mut blocks: Vec<Value> = Vec::with_capacity(state.dome_pool_known_blocks.len());
    for b in &state.dome_pool_known_blocks {
        // Saettigung wie in `dome_pool_unknown_prefix_len`: eine verletzte
        // Invariante darf im Release-Bau nicht paniken, der `debug_assert` in
        // `determinize_dome_pool` macht sie im Debug-Bau hoerbar.
        let end = (start + b.len).min(pool_len);
        let slice = &state.dome_tile_pool[start..end];
        let special = slice.iter().filter(|t| t.is_special_type()).count();
        let own = b.returner == viewer;
        let designs = if own {
            let mut design_ids: Vec<usize> = slice.iter().map(|t| t.tile_id).collect();
            design_ids.sort_unstable();
            Value::Array(design_ids.into_iter().map(|i| json!(i)).collect())
        } else {
            Value::Null
        };
        // R2 (P.16): dieselbe Menge UNSORTIERT, also in Stapelreihenfolge.
        let designs_ordered = if own {
            Value::Array(slice.iter().map(|t| json!(t.tile_id)).collect())
        } else {
            Value::Null
        };
        blocks.push(json!({
            "own": own,
            "len": b.len,
            "special": special,
            "wild": slice.len() - special,
            "types": if own {
                Value::Array(
                    slice
                        .iter()
                        .map(|t| json!(if t.is_special_type() { "special" } else { "wild" }))
                        .collect(),
                )
            } else {
                Value::Null
            },
            // Design-Nummern (`DomeTile::tile_id`, 0..17) der Platten dieses
            // Blocks, SORTIERT -- aber NUR fuer den eigenen Block, genau wie
            // `types`. Regel (Nutzer 2026-09-13, docs/engine_manual.md):
            // gezogen wird mit der RUECKSEITE nach oben, die beide Spieler
            // sehen (Typ special/wild, steckt in den Zaehlern); erst wer
            // AUFHOERT zu ziehen, dreht seine Platten um und sieht die
            // Vorderseite. Das Design eines FREMDEN Blocks hat der Betrachter
            // also nie gesehen -- es hier auszugeben waere Netz-sieht-MEHR.
            // Sortiert, weil der Spieler die Reihenfolge im zurueckgelegten
            // Block nicht mehr auseinanderhaelt; `types` traegt sie daneben
            // fuer die oeffentliche Rueckseiten-Folge.
            // Additiv: Alt-Records ohne dieses Feld lesen sich im Encoder als
            // "Merkmal aus" (dieselbe Toleranz wie bei `dome_pool_view` selbst).
            "designs": designs,
            // R2 / Merkmal P.16 (`PREREG_dome_return_order.md` par.12.6
            // Bauvorgabe 1): dieselben Design-Nummern, aber in STAPEL-
            // REIHENFOLGE (Index 0 = kommt zuerst wieder, wie `types`) --
            // additiv NEBEN dem sortierten `designs`. Nur der eigene Block,
            // fremde `null`: die Vorderseite eines fremden Blocks hat der
            // Betrachter nie gesehen (Regel s.o.), und die REIHENFOLGE kennt
            // ohnehin nur der Rueckleger (er hat sie gewaehlt,
            // `state.rs::determinize_dome_pool` laesst sie ihm).
            //
            // Warum ueberhaupt neben `designs`: `designs` ist sortiert, weil
            // par.12.4 die Reihenfolge fuer den EINGANG als unbekannt annahm.
            // R1 hat dann gemessen, dass der Value-Kopf auf die Typfolge
            // reagiert, bei GLEICHER Typfolge aber Spannweite 0 hat (26,3
            // Prozent der Bloecke) -- genau dort setzt dieses Feld an.
            "designs_ordered": designs_ordered,
        }));
        start = end;
    }
    json!({
        "unknown_prefix": unknown_prefix,
        "blocks": blocks,
    })
}

fn space_type_name(t: SpaceType) -> &'static str {
    match t {
        SpaceType::Normal => "NORMAL",
        SpaceType::Wild => "WILD",
        SpaceType::Special => "SPECIAL",
    }
}

fn serialize_space(sp: &DomeSpace) -> Value {
    let filled = if let Some(c) = sp.placed_color {
        Value::String(c.value().to_string())
    } else if sp.placed_special {
        Value::String("special".to_string())
    } else {
        Value::Null
    };
    json!({
        "type": space_type_name(sp.space_type),
        "color": sp.required_color.map(|c| c.value()),
        "filled": filled,
        "locked": sp.is_locked,
    })
}

// `pub(crate)` seit 2026-09-19: das Arena-Artefakt schreibt das Kuppelgitter je Seite
// mit (self_play.rs, Endstand-Geometrie fuer Tor 2b) und braucht dieselbe Form.
pub(crate) fn serialize_dome_tile(tile: Option<&DomeTile>) -> Value {
    match tile {
        None => Value::Null,
        Some(t) => json!({
            "id": t.tile_id,
            "bonus": t.bonus_points,
            "spaces": t.spaces.iter().map(serialize_space).collect::<Vec<_>>(),
        }),
    }
}

fn serialize_chip(chip: Option<&BonusChip>) -> Value {
    match chip {
        None => Value::Null,
        Some(c) => json!({
            "id": c.chip_id,
            "colors": c.colors.iter().map(|c| c.value()).collect::<Vec<_>>(),
        }),
    }
}

fn serialize_factory(f: &Factory) -> Value {
    json!({
        "id": f.factory_id,
        "sun": f.sun_tiles.iter().map(|t| t.value()).collect::<Vec<_>>(),
        "moon": f.moon_stacks.iter()
            .map(|s| s.iter().map(|t| t.value()).collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        "bonus_chip": if f.bonus_chip.is_some() { serialize_chip(f.bonus_chip.as_ref()) } else { Value::Null },
        "chip_revealed": f.bonus_chip_revealed,
    })
}

fn serialize_large_factory(lf: &LargeFactory) -> Value {
    json!({
        "sun": lf.sun_tiles.iter().map(|t| t.value()).collect::<Vec<_>>(),
        "moon": lf.moon_pool.iter().map(|t| t.value()).collect::<Vec<_>>(),
        "marker": lf.has_first_player_marker,
    })
}

fn serialize_player(state: &GameState, pi: usize) -> Value {
    let p = &state.players[pi];
    let round_number = state.round_number;
    let unused: Vec<&BonusChip> = p.bonus_chips.iter().collect();
    let unused_colors: Vec<&'static str> =
        unused.iter().flat_map(|c| c.colors.iter().map(|c| c.value())).collect();
    // Erwartete Rundenpunkte EXAKT per Tiling-Solver (optimale Platzierung der
    // vollen Reihen inkl. Linien über mehrere Reihen) − fixe Strafen.
    let estimated_score = solve_round_final_score(state, pi) - p.score;

    // Erreichbarkeits-Groessen, einmal gerechnet (siehe Kommentar am
    // json!-Block unten).
    let remaining = crate::provocation::remaining_colors(state);
    let f_max = crate::plate_builder::achievable_column_fill(p, &remaining);
    let mut reachable_mask: u64 = 0;
    for r in 0..6usize {
        for c in 0..6usize {
            if crate::column_build::cell_is_completable(p, r, c, &remaining) {
                reachable_mask |= 1u64 << (r * 6 + c);
            }
        }
    }

    // Berechnete Endwertungs-/Geometrie-Features (damit das Netz lernt, wie
    // Endpunkte entstehen — siehe scoring::player_scoring_features).
    let sf = crate::scoring::player_scoring_features(p);
    // Linien-Geometrie (offensives Linien-Bauen — scoring::player_line_features).
    let lf = crate::scoring::player_line_features(p);

    let mut out = json!({
        "id": p.player_id,
        "name": p.name,
        "score": p.score,
        // P.14 (`PREREG_stack_top_feature.md` par.15): hoechste in DIESER
        // Tiling-Phase bereits abgeraeumte Musterreihe, -1 vor der ersten.
        // Additiv aufgenommen, weil der Record es sonst nicht traegt und der
        // Sicht-Arm v29-b03 das Merkmal dann nicht lernen kann (Praezedenz
        // `dome_pool_view` fuer v28-b02: ein Merkmal, das erst NACH der
        // Erzeugung eingebaut wird, fehlt dem ganzen Korpus). Der Direktpfad
        // liest den Wert aus dem Zustand, der Replay-Pfad aus diesem Feld.
        // KEINE Sichtverletzung: der Wert ist am Tisch sichtbar -- abgeraeumte
        // Reihen sind abgeraeumt -- und wird in `Phase::Drafting` ohnehin auf
        // -1 zurueckgesetzt (`game.rs` Z.877).
        "tiled_max_row": p.tiled_max_row,
        "pattern_lines": p.pattern_lines.iter().enumerate().map(|(i, row)| json!({
            "index": i,
            "capacity": row.capacity(),
            "tiles": row.tiles.iter().map(|t| t.value()).collect::<Vec<_>>(),
            "color": row.color.map(|c| c.value()),
            // Anzahl der zuletzt hinzugefügten Fliesen (rechtes Ende von
            // `tiles`), die per Bonuschip virtuell ergänzt wurden --
            // Frontend zeigt sie weiß mit farbigem Rand statt voll gefüllt.
            "phantom_count": row.phantom_count,
        })).collect::<Vec<_>>(),
        "dome_grid": p.dome_grid.dome_slots.iter().map(|row| {
            row.iter().map(|slot| serialize_dome_tile(slot.as_ref())).collect::<Vec<_>>()
        }).collect::<Vec<_>>(),
        "floor": p.broken_tiles.iter().map(|t| t.value()).collect::<Vec<_>>(),
        "marker": p.holds_first_player_marker,
        "tokens_used": p.player_tokens_used,
        "chips_taken": p.bonus_chips_used_this_round,
        "bonus_chips": unused.iter().map(|c| serialize_chip(Some(c))).collect::<Vec<_>>(),
        "start_placed": !p.start_tile_pending,
        "start_tile": Value::Null,
        "can_place_dome": p.can_place_dome_tile(round_number),
        "estimated_score": estimated_score,
        "unused_chip_count": unused.len(),
        "unused_chip_colors": unused_colors,
        // Berechnete Punkte-Features fürs Netz (Endwertung + Geometrie-Fortschritt).
        "scoring_tile_points": sf.tile_points,
        "score_geo": {
            "row_fill": sf.row_fill,
            "col_fill": sf.col_fill,
            "diag_fill": sf.diag_fill,
            "row_colors": sf.row_colors,
            "border_fill": sf.border_fill,
            "corner_fill": sf.corner_fill,
            "wild_filled": sf.wild_filled,
            "wild_total": sf.wild_total,
            "special_empty": sf.special_empty,
            "special_total": sf.special_total,
        },
        // Linien-Geometrie fürs offensive Linien-Bauen.
        "line_geo": {
            "h_hist": lf.h_hist,
            "v_hist": lf.v_hist,
            "cluster_sq": lf.cluster_sq,
            "row_potential": lf.row_potential,
            "col_potential": lf.col_potential,
        },
        // Erreichbarkeit (STATUS "(A) Zwei Erreichbarkeits-Eingabeebenen"):
        // HIER gerechnet und nicht in den Merkmalsbauern, damit die Formel
        // genau EINMAL existiert. Der JSON-Pfad (`features::state_to_features`)
        // und der Python-Zwilling (`neural_net.state_to_tensor`) LESEN diese
        // Felder; nur `state_to_features_direct` rechnet sie selbst, aus
        // denselben Funktionen -- die Paritaetstests in features.rs bewachen
        // genau diese eine Doppelung.
        //
        // `cell_reachable_mask`: Bit r*6+c gesetzt, wenn Zelle (r,c) laut
        // `column_build::cell_is_completable` noch bedienbar ist. Als Maske
        // statt als 36er-Liste, weil das im Self-Play-Korpus 0,27 % statt
        // 3,80 % kostet (gemessen 2026-08-25 an selfplay_v20wdlsw, 1609
        // Datensaetze).
        "cell_reachable_mask": reachable_mask,
        // `col_f_max`: Fuellstand + noch bedienbare leere Zellen je Spalte,
        // gedeckelt bei 6 (`plate_builder::achievable_column_fill`).
        "col_f_max": f_max,
    });
    // Teil e (`PREREG_entity_g2_window.md` par.7), ADDITIV: ausgegebene Chips
    // dieses Spielers, nur wenn es welche gibt (sonst bleibt das JSON der
    // Bestand). Gelesen tolerant in `player_from_json`.
    if !p.spent_bonus_chips.is_empty() {
        if let Some(obj) = out.as_object_mut() {
            obj.insert(
                "spent_bonus_chips".to_string(),
                Value::Array(p.spent_bonus_chips.iter().map(|c| serialize_chip(Some(c))).collect()),
            );
        }
    }
    out
}

/// Vollständiges State-Dict für das Frontend.
pub fn state_to_json(state: &GameState, scoring_confirmed: bool) -> Value {
    // Maschinenzeilen (`#a {...}`, PREREG_action_id_logging.md S2) gehoeren in
    // die GESPEICHERTE Fassung, nicht in die Anzeige (Nutzer-Vorgabe
    // 2026-08-18: "am log der in index.html angezeigt wird brauchst nichts
    // ändern. nur in der gespeicherten variante"). Gefiltert wird VOR dem
    // `take(30)` -- sonst wuerde jede Maschinenzeile einen echten Eintrag aus
    // dem Anzeigefenster draengen.
    let log_sichtbar: Vec<String> = {
        let sichtbar: Vec<&String> =
            state.log.iter().filter(|l| !l.starts_with("#a ")).collect();
        sichtbar.iter().rev().take(30).rev().map(|l| (*l).clone()).collect()
    };
    let players: Vec<Value> = (0..state.players.len())
        .map(|pi| serialize_player(state, pi))
        .collect();

    // Moon-Top-Zählung (Aktion C).
    let mut moon_counts: Map<String, Value> = Map::new();
    let bump = |k: &str, m: &mut Map<String, Value>| {
        let v = m.get(k).and_then(|x| x.as_i64()).unwrap_or(0) + 1;
        m.insert(k.to_string(), json!(v));
    };
    for f in &state.factories {
        for stack in &f.moon_stacks {
            if let Some(top) = stack.last() {
                bump(top.value(), &mut moon_counts);
            }
        }
    }
    for t in &state.large_factory.moon_pool {
        bump(t.value(), &mut moon_counts);
    }
    let mut moon_colors: Vec<String> = moon_counts.keys().cloned().collect();
    moon_colors.sort();

    let can_pass = compute_can_pass(state);

    let mut out = json!({
        "round": state.round_number,
        "scoring_confirmed": scoring_confirmed,
        "phase": state.phase.as_str(),
        "current_player": state.current_player,
        // Ueberlebt (im Gegensatz zu `players[].marker`) die Rundenwertung
        // jeder Runde inkl. Runde 5 (siehe game.rs::determine_winner-Kommentar)
        // -- Frontend braucht das fuer den Punktegleichstand-Tie-Break im
        // Endergebnis-Modal (Nutzer-Fund 2026-07-27: "Unentschieden gewinnt!"
        // trotz Marker bei der KI, weil `marker` zu diesem Zeitpunkt schon
        // geloescht war).
        "first_player_next_round": state.first_player_next_round,
        "scoring_tile_ids": state.scoring_tile_ids,
        "can_pass": can_pass,
        "factories": state.factories.iter().map(serialize_factory).collect::<Vec<_>>(),
        "large_factory": serialize_large_factory(&state.large_factory),
        "moon_top_counts": Value::Object(moon_counts),
        "moon_top_colors": moon_colors,
        "dome_display": state.dome_display.iter().map(|t| serialize_dome_tile(Some(t))).collect::<Vec<_>>(),
        "dome_stack_count": state.dome_tile_pool.len(),
        // Rückseite der OBERSTEN Stapelplatte -- am physischen Tisch für
        // beide Spieler jederzeit sichtbar (Nutzer-Anstoss), nicht erst beim
        // Ziehen. Nur die Vorderseite (Farbanordnung) bleibt bis zum
        // tatsächlichen Ziehen verdeckt.
        "dome_stack_top_type": state.dome_tile_pool.first().map(|t| {
            if t.is_special_type() { "special" } else { "wild" }
        }),
        // Bereits gezogene, aber noch nicht gewählte Platten des laufenden
        // Stapel-Zugs (Aktion A) -- Rückseite zeigt beim Ziehen nur den Typ,
        // hier vereinfacht schon mit voller Vorderseite serialisiert (wie
        // dome_display), sobald mind. 1 gezogen ist.
        "pending_stack_draw": state.pending_stack_draw.iter().map(|t| serialize_dome_tile(Some(t))).collect::<Vec<_>>(),
        "bag_count": state.bag.count(),
        "bag_colors": color_counts(&state.bag.tiles),
        "tower_colors": color_counts(&state.tower.tiles),
        "dome_pool_mask": dome_pool_mask(state),
        "dome_wild_remaining_frac": dome_wild_remaining_frac(state),
        // Wissensstand ueber das untere Stapelende, SICHTKONFORM aus Sicht
        // von `current_player` -- siehe `dome_pool_view` fuer die Sichtregel.
        // Anders als `dome_pool_known_blocks_exact` (state_to_json_exact) ist
        // das KEINE Grundwahrheit, sondern genau das, was der Spieler am Zug
        // legitim weiss; darum darf es hier stehen.
        "dome_pool_view": dome_pool_view(state),
        "players": players,
        "log": log_sichtbar,
        "valid_moves": serialize_valid_moves(state),
        "valid_tiling_rows": serialize_valid_tiling_rows(state),
        "chippable_tiling_rows": serialize_chippable_tiling_rows(state),
    });
    // K2/K3, ADDITIV (`PREREG_entity_search_generations.md` par.3): die zwei
    // neuen Zustandsfelder stehen nur dann im JSON, wenn sie etwas tragen --
    // ohne laufenden Stapelzug mit Tor bleibt das JSON Byte fuer Byte der
    // Bestand (Records, Anker-Probe, Netz-Paritaets-Fixture). Gelesen mit
    // Default in `json_to_state`/`json_to_state_exact`.
    if let Some(obj) = out.as_object_mut() {
        if state.stack_draw_stopped {
            obj.insert("stack_draw_stopped".to_string(), json!(true));
        }
        // Audit-Befund 2026-12-19 (`PREREG_entity_net_tiling.md` par.4i-h-11),
        // ADDITIV: `tiling_done` stand nie im JSON, ein Tiling-Zustand mit
        // einem bereits fertigen Spieler kam als `[false, false]` zurueck
        // (`round_transition::resolve_to_pre_chance` liess den Fertigen dann
        // erneut ziehen). Nur geschrieben, wenn ein Eintrag wahr ist -- sonst
        // bleibt das JSON Byte fuer Byte der Bestand.
        if state.tiling_done.iter().any(|&d| d) {
            obj.insert("tiling_done".to_string(), json!(state.tiling_done));
        }
        if state.stack_faces_hidden() {
            obj.insert("pending_stack_draw_known".to_string(), json!(state.pending_stack_draw_known));
            obj.insert("stack_faces_hidden".to_string(), json!(true));
        }
        // F3 (`PREREG_entity_search_generations.md` par.10, K5-Befunde;
        // `PREREG_entity_g2_window.md` par.7), ADDITIV: die schwebende erste
        // Stufe einer mehrstufigen Wahl (Rotation nach Platte+Slot, Rueckgabe-
        // Kopf, Mondreihenfolge), damit ein spaeterer Encoder den Block
        // `pending_stage.rs` aus dem Record bauen kann. Nur wenn eine Stufe
        // offen ist, sonst bleibt das JSON Byte fuer Byte der Bestand.
        // Sicht: alles ist die EIGENE Wahl des Spielers am Zug bzw. offen
        // (Auslage; gezogene Stapelplatten erst nach dem Aufhoeren, und jede
        // dieser Stufen liegt nach `ChooseDrawStackSlot`; Mondsteine von der
        // offenen Sonnenseite). Zwischen den Stufen faellt kein
        // `switch_player`, der Gegner sieht das Feld in keinem seiner Records.
        // Die Platten stehen als `tile_id`; ihre Vorderseiten stehen im selben
        // JSON in `dome_display` bzw. `pending_stack_draw`. Rueckweg:
        // [`apply_record_pending_stage`].
        if let Some(stage) = pending_stage_record_json(state) {
            obj.insert("pending_stage".to_string(), stage);
        }
        // Teil e (`PREREG_entity_g2_window.md` par.7), ADDITIV: noch NICHT
        // aufgedeckte Bonuschips als Zaehler je Chip-Art
        // ([`hidden_bonus_chip_kind_counts`]). Oeffentlich ableitbar (alle 20
        // minus aufgedeckte Fabrik-Chips, beide Haende, beide Ausgaben), ohne
        // Reihenfolge des Vorrats und ohne Zuordnung zu Fabriken.
        obj.insert("hidden_bonus_chip_kinds".to_string(), json!(hidden_bonus_chip_kind_counts(state)));
    }
    out
}

/// Teil e: Zaehler je Chip-Art (`features::bonus_chip_kind_from_sig`, 15
/// Arten) der noch NICHT aufgedeckten Bonuschips: Vorrat
/// `bonus_chip_pool` plus verdeckte Fabrik-Chips der laufenden Runde. Aus der
/// Wahrheit gezaehlt, aber genau die Menge, die jeder Spieler mit Gedaechtnis
/// kennt (20 aus `dome::build_bonus_chip_pool` minus alles je Aufgedeckte);
/// Reihenfolge und Fabrik-Zuordnung bleiben verborgen. Ein Chip ausserhalb
/// des 15er-Raums (kommt im Vorrat nicht vor) zaehlt nicht.
pub fn hidden_bonus_chip_kind_counts(state: &GameState) -> [u32; crate::features::BONUS_CHIP_KINDS] {
    let mut counts = [0u32; crate::features::BONUS_CHIP_KINDS];
    let hidden_factory = state
        .factories
        .iter()
        .filter(|f| !f.bonus_chip_revealed)
        .filter_map(|f| f.bonus_chip.as_ref());
    for chip in state.bonus_chip_pool.iter().chain(hidden_factory) {
        if let Some(k) = crate::features::bonus_chip_kind_from_sig(crate::round_end::chip_sig(chip)) {
            counts[k] += 1;
        }
    }
    counts
}

/// F3: das additive Record-Feld `pending_stage` (siehe `state_to_json`),
/// `None`, wenn keine Zwischenstufe offen ist. Dieselben Teilformate wie die
/// exakten Felder `pending_dome_choice_exact`, `pending_moon_order_exact`,
/// `pending_return_order_exact` von [`state_to_json_exact`].
fn pending_stage_record_json(state: &GameState) -> Option<Value> {
    if state.pending_dome_choice.is_none()
        && state.pending_moon_order.is_none()
        && state.pending_return_order.is_none()
    {
        return None;
    }
    Some(json!({
        "dome_choice": pending_dome_choice_to_json(&state.pending_dome_choice),
        "moon_order": pending_moon_order_to_json(&state.pending_moon_order),
        "return_order": pending_return_order_to_json(&state.pending_return_order),
    }))
}

/// F3, Rueckweg: setzt die drei schwebenden Wahlen eines aus einem Record
/// rekonstruierten Zustands (`json_to_state` laesst sie bewusst leer,
/// Kategorie 3) aus dem additiven Feld `pending_stage`. Fehlt das Feld
/// (Alt-Record oder keine offene Stufe), bleiben alle drei `None`. Danach
/// liefert `pending_stage::pending_stage_values` fuer den rekonstruierten
/// Zustand denselben Block wie fuer den lebenden (Test
/// `pending_stage_record_field_reconstructs_block`).
///
/// Bewusst NICHT in `json_to_state` eingebaut: dort wuerde es die
/// Kandidatenlisten jeder Suche aendern, die aus einem Record startet
/// (Oracle-Werkzeuge), und das ist eine eigene Entscheidung.
pub fn apply_record_pending_stage(state: &mut GameState, v: &Value) -> Result<(), String> {
    let Some(stage) = v.get("pending_stage").filter(|x| !x.is_null()) else {
        return Ok(());
    };
    state.pending_dome_choice = match stage.get("dome_choice") {
        Some(dc) => pending_dome_choice_from_json(dc)?,
        None => None,
    };
    state.pending_moon_order = pending_moon_order_from_json(stage.get("moon_order"))?;
    state.pending_return_order = pending_return_order_from_json(stage.get("return_order"))?;
    Ok(())
}

fn pending_moon_order_to_json(p: &Option<crate::moves::PendingMoonOrder>) -> Value {
    match p {
        None => Value::Null,
        Some(p) => json!({
            "factory_id": p.factory_id,
            "remaining": p.remaining.iter().map(|c| c.value()).collect::<Vec<_>>(),
            "top_down": p.top_down.iter().map(|c| c.value()).collect::<Vec<_>>(),
        }),
    }
}

fn pending_return_order_to_json(p: &Option<crate::moves::PendingReturnOrder>) -> Value {
    match p {
        None => Value::Null,
        Some(p) => json!({
            "chosen_id": p.chosen_id,
            "slot_row": p.slot_row,
            "slot_col": p.slot_col,
            "rest_in_draw_order": p.rest_in_draw_order,
        }),
    }
}

/// K4 (`PREREG_entity_search_generations.md` par.3): Sicht des Spielers am Zug
/// fuer die ANZEIGE. Wie [`state_to_json`], aber vor dem Aufhoeren
/// ([`GameState::stack_faces_hidden`]) stehen die unbekannten gezogenen
/// Platten in `pending_stack_draw` nur mit Typ (Rueckseite), und `valid_moves`
/// enthaelt keine Wahlzuege. Die Kuppelstapel-Maske ist schon in
/// `state_to_json` sichtkonform (`dome_pool_mask`). `state_to_json` selbst
/// bleibt vollstaendig: der Server liest daraus intern `valid_moves`, und
/// Werkzeuge bauen aus dem JSON Zustaende. Platten aus dem eigenen
/// Rueckgabeblock bleiben sichtbar (der Spieler kennt sie).
///
/// Betrachter `viewer` (Nutzer-Auftrag "verdeck mir noch das json im
/// menschlichem sitz", `PREREG_entity_search_generations.md` par.10.7; Regel
/// `docs/engine_manual.md`, berichtigt 2026-11-30): die Anzeige zeigt, was der
/// Spieler `viewer` am Tisch sieht, nicht nur der Spieler am Zug.
///
/// * `pending_stack_draw` eines ANDEREN Spielers am Zug: nur Rueckseiten
///   (`hidden`, `type`), auch nach dessen Aufhoeren -- der Gegner sieht von
///   gezogenen Platten nur die Typen und spaeter die Vorderseite der GELEGTEN
///   Platte (die steht dann auf dessen Brett). Die eigenen gezogenen Platten
///   wie bisher (vor dem Aufhoeren nur Typ, ausser bekannte aus dem eigenen
///   Block).
/// * `dome_pool_view` aus Sicht von `viewer` (Designs nur fuer seine eigenen
///   Bloecke); `dome_pool_mask` zaehlt die fuer ihn verdeckten gezogenen
///   Platten als ungesehen (gleiche Regel wie K2).
/// * unaufgedeckte Bonuschips in den Fabriken nur als `{"hidden": true}`
///   (ohne `id` und Farben); die Anzeige zeigt dort ohnehin das Schloss.
/// * `valid_moves` leer, solange ein anderer Spieler als `viewer` handelt
///   (bei offener Startsetzung zaehlt deren `player`, nicht `current_player`).
pub fn state_to_view_json(state: &GameState, scoring_confirmed: bool, viewer: usize) -> Value {
    let mut v = state_to_json(state, scoring_confirmed);
    let viewer_moves = viewer == state.current_player;
    let back = |t: &DomeTile| {
        json!({
            "hidden": true,
            "type": if t.is_special_type() { "special" } else { "wild" },
        })
    };
    // Gezogene Platten: fremder Zug -> alle verdeckt; eigener Zug -> wie K4.
    let drawn: Option<Vec<Value>> = if !viewer_moves && !state.pending_stack_draw.is_empty() {
        Some(state.pending_stack_draw.iter().map(back).collect())
    } else if viewer_moves && state.stack_faces_hidden() {
        Some(
            state
                .pending_stack_draw
                .iter()
                .enumerate()
                .map(|(i, t)| {
                    if state.drawn_plate_known(i) {
                        let mut d = serialize_dome_tile(Some(t));
                        if let Some(o) = d.as_object_mut() {
                            o.insert("known".to_string(), json!(true));
                        }
                        d
                    } else {
                        back(t)
                    }
                })
                .collect(),
        )
    } else {
        None
    };
    let Some(obj) = v.as_object_mut() else { return v };
    if let Some(drawn) = drawn {
        obj.insert("pending_stack_draw".to_string(), Value::Array(drawn));
        if let Some(Value::Array(moves)) = obj.get_mut("valid_moves") {
            moves.retain(|m| m.get("type").and_then(|t| t.as_str()) != Some("dome_stack_choose"));
        }
    }
    if !viewer_moves {
        // Fuer den Zuschauer sind ALLE gezogenen Platten ungesehen.
        let mut mask = dome_pool_mask(state);
        for t in &state.pending_stack_draw {
            if t.tile_id < mask.len() {
                mask[t.tile_id] = 1;
            }
        }
        obj.insert("dome_pool_mask".to_string(), json!(mask));
        obj.insert("dome_pool_view".to_string(), dome_pool_view_for(state, viewer));
    }
    if let Some(Value::Array(facs)) = obj.get_mut("factories") {
        for (fv, f) in facs.iter_mut().zip(state.factories.iter()) {
            if f.bonus_chip.is_some() && !f.bonus_chip_revealed {
                if let Some(o) = fv.as_object_mut() {
                    o.insert("bonus_chip".to_string(), json!({ "hidden": true }));
                }
            }
        }
    }
    if let Some(Value::Array(moves)) = obj.get_mut("valid_moves") {
        moves.retain(|m| {
            if m.get("type").and_then(|t| t.as_str()) == Some("start_tile_pending") {
                m.get("player").and_then(|p| p.as_u64()) == Some(viewer as u64)
            } else {
                viewer_moves
            }
        });
    }
    v
}

fn compute_can_pass(state: &GameState) -> bool {
    if state.phase != Phase::Drafting {
        return false;
    }
    let p = &state.players[state.current_player];
    let a_possible = state.round_number < 5
        && !p.start_tile_pending
        && !p.has_used_all_tokens(state.round_number)
        && p.can_place_dome_tile(state.round_number)
        && (!state.dome_display.is_empty() || !state.dome_tile_pool.is_empty());
    let b_possible = state.factories.iter().any(|f| !f.sun_tiles.is_empty())
        || !state.large_factory.sun_tiles.is_empty();
    let c_possible = state.factories.iter().any(|f| !f.moon_top_colors().is_empty())
        || !state.large_factory.moon_colors().is_empty();
    let d_possible = p.can_take_bonus_chip()
        && state
            .factories
            .iter()
            .any(|f| f.bonus_chip_revealed && f.bonus_chip.is_some());
    !(a_possible || b_possible || c_possible || d_possible)
}

fn source_name(src: crate::moves::TakeSource) -> &'static str {
    use crate::moves::TakeSource::*;
    match src {
        SmallFactorySun => "SMALL_FACTORY_SUN",
        SmallFactoryMoon => "SMALL_FACTORY_MOON",
        LargeFactorySun => "LARGE_FACTORY_SUN",
        LargeFactoryMoon => "LARGE_FACTORY_MOON",
    }
}

/// Drafting-Aktion → Anzeige-Move-Dict (für KI-Zug-Rückgabe und Baum-Labels).
/// Bewusst informativ/vollständig (anders als die UI-`valid_moves`-Variante,
/// die z.B. `dome_stack` ohne Slot-Felder liefert).
/// Serialisiert einen [`TilingStep`] fuer die Referee-Worker-Grenze.
///
/// Gegenstueck zu [`action_to_dict`], und aus demselben Grund noetig: seit
/// 2026-08-26 darf auch die PLATZIERUNG von aussen entschieden werden (ein
/// eingefrorenes Heuristik-Artefakt spielt sonst nur seine halbe Identitaet
/// -- `hv2` wirkt gerade im Routing).
///
/// Bewusst flach und benannt statt serde-abgeleitet: dieses Schema geht ueber
/// eine Prozessgrenze zwischen ZWEI Engine-Versionen. Ein abgeleitetes Format
/// aendert sich still mit dem Typ; ein handgeschriebenes bricht sichtbar.
pub fn tiling_step_to_dict(step: &crate::tiling_solver::TilingStep) -> Value {
    use crate::tiling_solver::TilingStep;
    match step {
        TilingStep::Place(ta) => json!({
            "type": "place",
            "pattern_row": ta.pattern_row,
            "slot_row": ta.slot_row,
            "slot_col": ta.slot_col,
            "space_index": ta.space_index,
        }),
        TilingStep::Chips { row, chips } => json!({
            "type": "chips",
            "row": row,
            "chips": chips,
        }),
        TilingStep::End => json!({ "type": "end" }),
    }
}

/// Umkehrung von [`tiling_step_to_dict`]. Fehlende oder unbekannte Felder
/// sind ein FEHLER, kein Default -- ein stillschweigend als `End` gelesener
/// Tippfehler waere ein unsichtbar verkuerzter Zug.
pub fn dict_to_tiling_step(v: &Value) -> Result<crate::tiling_solver::TilingStep, String> {
    use crate::round_end::TilingAction;
    use crate::tiling_solver::TilingStep;
    let obj = v.as_object().ok_or("tiling_step: JSON-Wurzel muss ein Objekt sein")?;
    let typ = obj.get("type").and_then(|x| x.as_str())
        .ok_or("tiling_step: Feld 'type' fehlt oder ist keine Zeichenkette")?;
    let feld = |name: &str| -> Result<usize, String> {
        obj.get(name)
            .and_then(|x| x.as_u64())
            .map(|x| x as usize)
            .ok_or_else(|| format!("tiling_step: Feld '{name}' fehlt oder ist keine Zahl"))
    };
    match typ {
        "place" => Ok(TilingStep::Place(TilingAction {
            pattern_row: feld("pattern_row")?,
            slot_row: feld("slot_row")?,
            slot_col: feld("slot_col")?,
            space_index: feld("space_index")?,
        })),
        "chips" => {
            let chips = obj.get("chips").and_then(|x| x.as_array())
                .ok_or("tiling_step: Feld 'chips' fehlt oder ist keine Liste")?
                .iter()
                .map(|x| x.as_u64().map(|n| n as usize)
                    .ok_or_else(|| "tiling_step: 'chips' enthaelt Nicht-Zahlen".to_string()))
                .collect::<Result<Vec<_>, String>>()?;
            Ok(TilingStep::Chips { row: feld("row")?, chips })
        }
        "end" => Ok(TilingStep::End),
        other => Err(format!("tiling_step: unbekannter Typ '{other}' (place/chips/end)")),
    }
}

pub fn action_to_dict(a: &Action) -> Value {
    match a {
        Action::Stone(m) => json!({
            "type": "stone",
            "source": source_name(m.take.source),
            "factory_id": m.take.factory_id,
            "color": m.take.color.value(),
            "row": m.place.row_index,
            "moon_order": m.take.moon_order.iter().map(|t| t.value()).collect::<Vec<_>>(),
        }),
        Action::ChooseDomeSlot(m) => json!({
            "type": "dome_display",
            "tile_id": m.dome_tile_id,
            "slot_row": m.slot_row,
            "slot_col": m.slot_col,
        }),
        Action::DrawStackPeek => json!({ "type": "dome_stack_peek" }),
        Action::StopDrawStack => json!({ "type": "dome_stack_stop" }),
        Action::ChooseDrawStackSlot(m) => json!({
            "type": "dome_stack",
            "chosen_id": m.chosen_id,
            "slot_row": m.slot_row,
            "slot_col": m.slot_col,
            "return_order": m.return_order,
        }),
        Action::ChooseDomeRotation(rot) => json!({ "type": "dome_rotation", "rotation": rot }),
        // Weg A / R3: UI-/Log-Schema (wie `dome_rotation` oben ein eigener
        // Typname, der NIE in `features::action_to_id` geht -- dort heissen die
        // agent_env-Typen `choose_moon_top`/`choose_return_first`, siehe
        // `KNOWN_ACTION_TYPES`-Doku).
        Action::ChooseMoonTop(c) => json!({ "type": "moon_top", "color": c.value() }),
        Action::ChooseReturnFirst(pos) => json!({ "type": "return_first", "draw_index": pos }),
        Action::BonusChip(m) => json!({ "type": "bonus_chip", "factory_id": m.factory_id }),
        Action::Pass => json!({ "type": "pass" }),
    }
}

/// Tiling-Aktion → Anzeige-Move-Dict.
pub fn tiling_action_to_dict(ta: &TilingAction) -> Value {
    json!({
        "type": "tiling",
        "pattern_row": ta.pattern_row,
        "slot_row": ta.slot_row,
        "slot_col": ta.slot_col,
        "space_index": ta.space_index,
    })
}

/// Aktions-ID im ACTION-SPACE des Policy-Kopfes (`features::action_to_id`,
/// `NUM_ACTIONS` = 414 seit Weg A/R3, damals 406) fuer einen UI-`valid_moves`-Eintrag.
/// PREREG_action_id_logging.md, Stueck S1.
///
/// ZWEI DINGE, die der Leser wissen MUSS (beide geprueft 2026-08-18):
///  - Die ID ist NICHT eindeutig je UI-Eintrag. `moon_order` fliesst nicht ein
///    (net_mcts.rs:1824), und Kuppel-Zuege werden intern in Slot-Wahl und
///    Rotation zerlegt (game.rs::apply_drafting) -- die vier Rotations-
///    Varianten eines Kuppel-Zugs teilen sich also `id`. Deshalb traegt ein
///    rotationsbehafteter Eintrag zusaetzlich `id_rotation`; das PAAR
///    identifiziert den atomaren UI-Zug.
///  - Die Berechnung laeuft ueber `self_play::action_to_id_direct`, also ueber
///    exakt dieselbe Funktion wie in der Suche -- keine zweite Wahrheit.
fn move_action_id(state: &GameState, a: &Action) -> usize {
    crate::self_play::action_to_id_direct(state, a)
}

fn serialize_valid_moves(state: &GameState) -> Value {
    if state.phase != Phase::Drafting {
        return json!([]);
    }

    // Startkachel offen → einziger möglicher Zug (Nicht-Startspieler zuerst).
    let first_player = state.current_player;
    let non_starter = 1 - first_player;
    for &pi in &[non_starter, first_player] {
        if state.players[pi].start_tile_pending {
            return json!([{ "type": "start_tile_pending", "player": pi }]);
        }
    }

    let mut moves: Vec<Value> = Vec::new();

    // Weg A / R3 (2026-09-18): ist eine der beiden neuen Wahlen offen, ist die
    // Liste GENAU ihre Kandidatenliste -- dieselbe Rangfolge wie in
    // `game::drafting_actions`. Ueber die GUI ist dieser Zustand heute nicht
    // erreichbar (`extended_action_nodes` setzt nur `unified_game_loop`); der
    // Zweig steht hier, damit die Anzeige nicht still eine falsche Zugliste
    // zeigt, falls das Tor je auch im GUI-Pfad gesetzt wird.
    if let Some(pending) = &state.pending_moon_order {
        for c in crate::game::moon_top_candidates(pending) {
            moves.push(json!({
                "type": "moon_top",
                "id": move_action_id(state, &Action::ChooseMoonTop(c)),
                "color": c.value(),
            }));
        }
        return Value::Array(moves);
    }
    if let Some(pending) = &state.pending_return_order {
        for pos in crate::game::return_first_candidates(pending) {
            moves.push(json!({
                "type": "return_first",
                "id": move_action_id(state, &Action::ChooseReturnFirst(pos)),
                "draw_index": pos,
                "tile_id": pending.rest_in_draw_order[pos],
            }));
        }
        return Value::Array(moves);
    }

    // Mitten in einem Stapel-Zug (Aktion A): NUR weiterziehen oder eine der
    // gezogenen Platten wählen -- keine andere Aktion (siehe game::drafting_actions).
    if !state.pending_stack_draw.is_empty() {
        if crate::game::can_draw_stack_peek(state) {
            moves.push(json!({
                "type": "dome_stack_peek",
                "id": move_action_id(state, &Action::DrawStackPeek),
            }));
        }
        // K2 (Tor an): vor dem Aufhoeren ist "aufhoeren" der einzige Weg zur
        // Wahl. Die Wahlzuege unten bleiben in DIESER Liste (der Server und
        // die Werkzeuge lesen sie intern; `/api/move/dome_stack_choose` hoert
        // bei Bedarf selbst auf), die Anzeige-Sicht `state_to_view_json`
        // streicht sie vor dem Aufhoeren.
        if crate::game::can_stop_draw_stack(state) {
            moves.push(json!({
                "type": "dome_stack_stop",
                "id": move_action_id(state, &Action::StopDrawStack),
            }));
        }
        // Baustein B: `generate_draw_stack_moves` liefert nur noch Kachel×Slot
        // (Rotation ist eine separate Stufe-2-Suchknoten-Entscheidung, siehe
        // game.rs) -- die UI erwartet weiterhin die volle Kachel×Slot×Rotation-
        // Enumeration in EINEM Zug, daher hier lokal wieder aufgefächert.
        for m in crate::game::generate_draw_stack_moves(state) {
            for &rotation in &[0u32, 90, 180, 270] {
                let full = crate::moves::DrawFromStackMove { rotation, ..m.clone() };
                if crate::game::validate_draw_from_stack(state, &full).is_none() {
                    moves.push(json!({
                        "type": "dome_stack_choose",
                        "id": move_action_id(state, &Action::ChooseDrawStackSlot(full.clone())),
                        "id_rotation": move_action_id(state, &Action::ChooseDomeRotation(rotation)),
                        "chosen_id": full.chosen_id,
                        "slot_row": full.slot_row,
                        "slot_col": full.slot_col,
                        "rotation": full.rotation,
                        "return_order": full.return_order,
                    }));
                }
            }
        }
        return Value::Array(moves);
    }

    // Stein-Züge (Aktion B + globaler Mond-Zug aus generate_valid_moves).
    for m in generate_valid_moves(state) {
        // ID VOR dem json!-Bau, solange `m` noch als `Action` verfuegbar ist.
        let id = move_action_id(state, &Action::Stone(m.clone()));
        moves.push(json!({
            "type": "stone",
            "id": id,
            "source": source_name(m.take.source),
            "factory_id": m.take.factory_id,
            "color": m.take.color.value(),
            "row": m.place.row_index,
            "moon_order": m.take.moon_order.iter().map(|t| t.value()).collect::<Vec<_>>(),
        }));
    }

    // Kuppelplatten aus offener Ablage. Baustein B: `generate_dome_moves`
    // liefert nur noch Kachel×Slot (Rotation ist eine separate Stufe-2-
    // Suchknoten-Entscheidung, siehe game.rs) -- die UI erwartet weiterhin
    // die volle Kachel×Slot×Rotation-Enumeration in EINEM Zug, daher hier
    // lokal wieder aufgefächert.
    for m in crate::game::generate_dome_moves(state) {
        for &rotation in &[0u32, 90, 180, 270] {
            let full = crate::moves::PlaceDomeTileMove { rotation, ..m };
            if crate::game::validate_dome_move(state, &full).is_none() {
                moves.push(json!({
                    "type": "dome_display",
                    "id": move_action_id(state, &Action::ChooseDomeSlot(full)),
                    "id_rotation": move_action_id(state, &Action::ChooseDomeRotation(rotation)),
                    "tile_id": full.dome_tile_id,
                    "slot_row": full.slot_row,
                    "slot_col": full.slot_col,
                    "rotation": full.rotation,
                }));
            }
        }
    }

    // Aktion A: verdeckt vom Stapel ziehen (Schritt 1, startet einen neuen Zieh-Vorgang).
    if crate::game::can_draw_stack_peek(state) {
        moves.push(json!({
            "type": "dome_stack_peek",
            "id": move_action_id(state, &Action::DrawStackPeek),
        }));
    }

    // Bonusplättchen.
    for m in crate::game::generate_bonus_chip_moves(state) {
        moves.push(json!({
            "type": "bonus_chip",
            "id": move_action_id(state, &Action::BonusChip(m)),
            "factory_id": m.factory_id,
        }));
    }

    Value::Array(moves)
}

fn serialize_valid_tiling_rows(state: &GameState) -> Value {
    if state.phase != Phase::Tiling {
        return json!([]);
    }
    let mut result = Vec::new();
    for (pi, player) in state.players.iter().enumerate() {
        let actions = generate_tiling_actions(state, pi);
        let placeable: Vec<usize> = actions.iter().map(|a| a.pattern_row).collect();
        for ri in get_pending_tiling_rows(player) {
            if placeable.contains(&ri) {
                result.push(json!({ "pi": pi, "ri": ri, "placeable": true }));
            }
        }
    }
    Value::Array(result)
}

fn serialize_chippable_tiling_rows(state: &GameState) -> Value {
    if state.phase != Phase::Tiling {
        return json!([]);
    }
    let mut result = Vec::new();
    for (pi, player) in state.players.iter().enumerate() {
        if player.bonus_chips.is_empty() {
            continue;
        }
        let tiled_max = player.tiled_max_row;
        for (ri, row) in player.pattern_lines.iter().enumerate() {
            if row.tiles.is_empty() || row.is_complete() {
                continue;
            }
            if (ri as i32) < tiled_max {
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
                result.push(json!({ "pi": pi, "ri": ri }));
            }
        }
    }
    Value::Array(result)
}

// `serialize_stack_peek` (fuer /api/stack/peek) entfernt, Code-Review
// 2026-09-26 Befund 10: die Route gab die obersten verdeckten Kuppelplatten
// MIT Vorderseite aus, ohne Schalter; kein Aufrufer in `static/` oder `tools/`.

// ═══════════════════════════════════════════════════════════════════════════
// Task #89: json_to_state — Umkehrung von state_to_json
// ═══════════════════════════════════════════════════════════════════════════
//
// Baut aus einem `state_to_json`-Zustandsdict (z.B. `frozen_eval_set.pkl`s
// `records[i]["state"]`) einen `GameState`, auf dem eine echte Netz-Suche
// laufen kann (`net_search_state_json` in lib.rs). `state_to_json` ist KEINE
// bijektive Serialisierung -- drei Kategorien von Abweichungen, jede einzeln
// geprüft und bewusst so gehandhabt:
//
// 1) ECHTE, dem Spiel selbst verdeckte Information (bag/tower/dome_tile_pool/
//    bonus_chip_pool): das JSON trägt hier nur Zähler/Masken (Farb-Histogramme,
//    Design-Präsenz-Maske), nie die exakte Ziehreihenfolge. Rekonstruktion:
//    die exakte, aus den Zählern/Masken ableitbare IDENTITÄTS-MENGE aufbauen,
//    dann mit dem übergebenen RNG neu mischen (Reihenfolge ist für BEIDE
//    Spieler ohnehin verdeckt). Deckt sich mit `net_mcts::
//    determinize_hidden_information` (`DETERMINIZE_ROOT_HIDDEN_INFO`), das an
//    jedem echten Sucheinstieg ohnehin genau diese Felder neu mischt --
//    dieselbe, bereits im Projekt etablierte Philosophie ("die Suche soll
//    kein Wissen nutzen, das ein echter Spieler nicht hat"), hier nur auf den
//    Rekonstruktionsschritt VOR der Suche erweitert. `bonus_chip_pool` ist ein
//    Sonderfall: state_to_json trägt dafür GAR KEINEN Zähler/Maske (im
//    Gegensatz zum Kuppelstapel) -- die exakte IDENTITÄT historisch
//    verworfener (nie abgeholter) Chips ist aus einer einzelnen Momentaufnahme
//    grundsätzlich nicht rekonstruierbar (kein Feld hält sie fest). Die
//    ANZAHL ist aber deterministisch aus der Rundenzahl ableitbar (jede Runde
//    bekommt jede der 4 Fabriken genau einen neuen Chip aus dem Pool,
//    unabhängig von Abholung -- siehe state.rs::fill_factories/
//    setup_new_round; verifiziert per state.rs-Test
//    `setup_new_game_initial_counts`: Runde 1 → 16 = 20-4). Ersatz: zufällige,
//    seed-gesteuerte Auswahl der richtigen ANZAHL aus allen aktuell NICHT
//    sichtbaren Designs (Fabriken + Spielerhände ausgeschlossen) -- diese nie
//    wieder auftauchenden, historisch verworfenen Chips sind für die Suche
//    irrelevant, unabhängig davon, welche konkreten IDs man ihnen zuordnet.
//
// 2) Aus dem JSON VOLLSTÄNDIG ableitbare, aber nicht wörtlich vorhandene
//    Felder: `first_player_next_round` (= der Spieler mit `marker=true`, falls
//    einer; sonst noch offen und daher irrelevant -- wird beim tatsächlichen
//    Nehmen im Suchbaum frisch gesetzt, siehe execution.rs:253). SEIT
//    Code-Review 2026-09-26 Befund 17 nur noch RUECKFALL fuer Alt-JSONs ohne
//    das Feld: die Ableitung war vor der Markennahme falsch ("irrelevant"
//    stimmte nicht, Merkmal P.15 liest es), das Feld wird jetzt woertlich
//    gelesen, siehe `json_to_state`,
//    `monochrome_fallback` der großen Fabrik (jede ECHTE monochrome
//    Notbefüllung setzt dieses Flag, UND `take_from_sun` leert `sun_tiles`
//    beim ersten Zug immer GANZ -- kein Teil-Zustand möglich, siehe
//    factory.rs -- also ist "alle sun_tiles gleichfarbig, solange sun_tiles
//    noch nicht geleert" äquivalent zum Flag).
//
// 3) Nicht exakt rekonstruierbare, aber für die Sucheinstiegs-KORREKTHEIT
//    (Root-Legalität) unschädliche Näherungen -- jede einzeln geprüft:
//    - `dome_tiles_placed_this_round`: nicht direkt serialisiert, nur der
//      fertige `can_place_dome_tile()`-Bool (`"can_place_dome"`). Da die
//      einzige Fallunterscheidung `< DOME_TILES_PER_ROUND` (2) ist, reproduziert
//      0 (falls `can_place_dome=true`) bzw. `DOME_TILES_PER_ROUND` (falls
//      `false`) die WURZEL-Legalität exakt. Erst bei einer tatsächlichen
//      Zwischenzahl 1 UND einer weiteren simulierten Kuppel-Platzierung
//      DERSELBEN Runde tiefer im Suchbaum kann das um höchstens 1 Platzierung
//      zu großzügig sein -- geprüft (game.rs::validate_dome_move/
//      generate_dome_moves lesen `dome_tiles_placed_this_round` ausschließlich
//      über diesen einen Schwellenwert-Vergleich).
//    - `tiled_max_row`: SEIT 2026-09-13 KEINE Luecke mehr -- das Feld steht im
//      Record (`serialize_player`) und wird in `player_from_json` gelesen,
//      Default -1 nur noch fuer Alt-Records ohne das Feld.
//      Der fruehere Text hier behauptete, der harte Default -1 sei "fuer JEDEN
//      `Phase::Drafting`-Zustand exakt richtig". Das ist WIDERLEGT: der
//      Roundtrip-Guard zeigte am 2026-09-13 in Runde 2, Phase drafting, Werte
//      von 1 und 2. Der Wert wird nicht beim EINTRITT in Drafting
//      zurueckgesetzt, sondern erst beim naechsten Uebergang nach Tiling
//      (`game.rs` Z.877). Die frueher hier beschriebene "geprüfte, dokumentierte
//      Ausnahme" (`tiling_solver.rs::chippable_rows` laeuft nicht
//      phasen-gegated und trug einen stehengebliebenen Wert weiter, sichtbar
//      ueber `estimated_score`) entfaellt damit ebenfalls: der rekonstruierte
//      Zustand traegt jetzt denselben Wert wie das Original.
//    - `total_floor_penalties`/`floor_penalties_per_round`/`score_unclamped`:
//      geprüft (grep über `features.rs`) -- werden NIRGENDS für Features,
//      Legalität oder Suche gelesen, nur für Self-Play-Diagnose-Exporte
//      (`self_play.rs`). Defaults (0/leer) sind daher folgenlos.
//    - `pending_dome_choice`: state_to_json serialisiert dieses Feld NICHT
//      (weder direkt noch indirekt -- `serialize_valid_moves` prüft nur
//      `pending_stack_draw`, nie `pending_dome_choice`). Ein Zustand, der real
//      mitten in der Stufe-2-Rotationswahl war, wird als "Stufe 1 noch offen"
//      rekonstruiert -- der JSON-Roundtrip-Test bleibt davon unberührt (das
//      Feld beeinflusst KEIN einziges state_to_json-Ausgabefeld), aber die
//      Wurzel-Kandidatenliste für GENAU diese (seltenen) Zwischenzustände
//      würde bei einer Suche zu großzügig (volle Drafting-Optionen statt nur
//      Rotationswahl). Da `frozen_eval_set.pkl`-Records zusätzlich das
//      SEPARATE `valid_actions`-Feld (aus dem echten Spielzustand, VOR jeder
//      JSON-Serialisierung erzeugt) tragen, kann/sollte der Oracle-Erzeugungs-
//      Code dies gegen die zurückgegebene Root-Kandidatenzahl gegenprüfen und
//      Ausreißer separat zählen (siehe tools/build_frozen_oracle_labels.py).
//
// `tiling_done`: für JEDEN `Phase::Drafting`-Zustand per Konstruktion
// `[false, false]` (wird nur beim Drafting→Tiling-Übergang gesetzt, siehe
// game.rs::check_phase_transition). Im Tiling kann ein Spieler schon fertig
// sein; seit 2026-12-19 steht das Feld dann additiv im JSON
// (`state_to_json`), fehlt es, gilt `[false, false]`.

fn read_tiling_done(v: &Value) -> [bool; 2] {
    let mut out = [false, false];
    if let Some(a) = v.get("tiling_done").and_then(|x| x.as_array()) {
        for (o, x) in out.iter_mut().zip(a) {
            *o = x.as_bool().unwrap_or(false);
        }
    }
    out
}

fn json_err(key: &str) -> String {
    format!("json_to_state: fehlendes/ungültiges Feld '{key}'")
}

fn get_str<'a>(v: &'a Value, key: &str) -> Result<&'a str, String> {
    v.get(key).and_then(|x| x.as_str()).ok_or_else(|| json_err(key))
}
fn get_arr<'a>(v: &'a Value, key: &str) -> Result<&'a Vec<Value>, String> {
    v.get(key).and_then(|x| x.as_array()).ok_or_else(|| json_err(key))
}
fn get_u64(v: &Value, key: &str) -> Result<u64, String> {
    v.get(key).and_then(|x| x.as_u64()).ok_or_else(|| json_err(key))
}
fn get_i64(v: &Value, key: &str) -> Result<i64, String> {
    v.get(key).and_then(|x| x.as_i64()).ok_or_else(|| json_err(key))
}
fn get_i64_arr(v: &Value, key: &str) -> Result<Vec<i64>, String> {
    get_arr(v, key)?.iter().map(|x| x.as_i64().ok_or_else(|| json_err(key))).collect()
}
fn get_bool(v: &Value, key: &str) -> Result<bool, String> {
    v.get(key).and_then(|x| x.as_bool()).ok_or_else(|| json_err(key))
}

fn color_from_json(v: &Value) -> Result<TileColor, String> {
    let s = v.as_str().ok_or_else(|| "json_to_state: Farbe ist kein String".to_string())?;
    TileColor::from_value(s).ok_or_else(|| format!("json_to_state: unbekannte Farbe '{s}'"))
}

fn colors_from_json_array(v: &Value) -> Result<Vec<TileColor>, String> {
    v.as_array()
        .ok_or_else(|| "json_to_state: erwartete Farb-Liste ist kein Array".to_string())?
        .iter()
        .map(color_from_json)
        .collect()
}

pub(crate) fn phase_from_str(s: &str) -> Result<Phase, String> {
    match s {
        "start_placement" => Ok(Phase::StartPlacement),
        "drafting" => Ok(Phase::Drafting),
        "tiling" => Ok(Phase::Tiling),
        "scoring" => Ok(Phase::Scoring),
        "end" => Ok(Phase::End),
        "final" => Ok(Phase::Final),
        _ => Err(format!("json_to_state: unbekannte Phase '{s}'")),
    }
}

fn space_type_from_name(s: &str) -> Result<SpaceType, String> {
    match s {
        "NORMAL" => Ok(SpaceType::Normal),
        "WILD" => Ok(SpaceType::Wild),
        "SPECIAL" => Ok(SpaceType::Special),
        _ => Err(format!("json_to_state: unbekannter Space-Typ '{s}'")),
    }
}

fn dome_space_from_json(v: &Value) -> Result<DomeSpace, String> {
    let space_type = space_type_from_name(get_str(v, "type")?)?;
    let required_color = match v.get("color").and_then(|c| c.as_str()) {
        Some(s) => Some(
            TileColor::from_value(s).ok_or_else(|| format!("json_to_state: unbekannte Farbe '{s}'"))?,
        ),
        None => None,
    };
    let filled = v.get("filled").ok_or_else(|| json_err("filled"))?;
    let (placed_color, placed_special) = if filled.is_null() {
        (None, false)
    } else if let Some(s) = filled.as_str() {
        if s == "special" {
            (None, true)
        } else {
            (
                Some(
                    TileColor::from_value(s)
                        .ok_or_else(|| format!("json_to_state: unbekannte Farbe '{s}'"))?,
                ),
                false,
            )
        }
    } else {
        return Err("json_to_state: 'filled' weder null noch String".to_string());
    };
    let is_locked = get_bool(v, "locked")?;
    Ok(DomeSpace { space_type, required_color, placed_color, placed_special, is_locked })
}

fn dome_tile_from_json(v: &Value) -> Result<DomeTile, String> {
    let tile_id = get_u64(v, "id")? as usize;
    let bonus_points = get_i64(v, "bonus")? as i32;
    let spaces: Vec<DomeSpace> =
        get_arr(v, "spaces")?.iter().map(dome_space_from_json).collect::<Result<_, _>>()?;
    if spaces.len() != 4 {
        return Err(format!("json_to_state: Kuppelplatte {tile_id} hat {} statt 4 Spaces", spaces.len()));
    }
    Ok(DomeTile { tile_id, spaces, bonus_points })
}

fn dome_tile_opt_from_json(v: &Value) -> Result<Option<DomeTile>, String> {
    if v.is_null() {
        Ok(None)
    } else {
        Ok(Some(dome_tile_from_json(v)?))
    }
}

pub(crate) fn bonus_chip_from_json(v: &Value) -> Result<BonusChip, String> {
    let chip_id = get_u64(v, "id")? as usize;
    let colors = colors_from_json_array(v.get("colors").ok_or_else(|| json_err("colors"))?)?;
    Ok(BonusChip { chip_id, colors })
}

fn factory_from_json(v: &Value, factory_id: usize) -> Result<Factory, String> {
    let sun_tiles = colors_from_json_array(v.get("sun").ok_or_else(|| json_err("sun"))?)?;
    let moon_stacks: Vec<Vec<TileColor>> = get_arr(v, "moon")?
        .iter()
        .map(colors_from_json_array)
        .collect::<Result<_, _>>()?;
    let bonus_chip = match v.get("bonus_chip") {
        Some(bc) if !bc.is_null() => Some(bonus_chip_from_json(bc)?),
        _ => None,
    };
    let bonus_chip_revealed = get_bool(v, "chip_revealed")?;
    Ok(Factory { factory_id, sun_tiles, moon_stacks, bonus_chip, bonus_chip_revealed })
}

fn large_factory_from_json(v: &Value) -> Result<LargeFactory, String> {
    let sun_tiles = colors_from_json_array(v.get("sun").ok_or_else(|| json_err("large_factory.sun"))?)?;
    let moon_pool = colors_from_json_array(v.get("moon").ok_or_else(|| json_err("large_factory.moon"))?)?;
    let has_first_player_marker = get_bool(v, "marker")?;
    // `monochrome_fallback` s.o. (Kategorie 2, vollständig ableitbar).
    let monochrome_fallback = !sun_tiles.is_empty() && sun_tiles.iter().all(|&t| t == sun_tiles[0]);
    Ok(LargeFactory { sun_tiles, moon_pool, has_first_player_marker, monochrome_fallback })
}

fn pattern_line_from_json(v: &Value) -> Result<PatternLine, String> {
    let row_index = get_u64(v, "index")? as usize;
    let tiles = colors_from_json_array(v.get("tiles").ok_or_else(|| json_err("tiles"))?)?;
    let color = match v.get("color").and_then(|c| c.as_str()) {
        Some(s) => Some(
            TileColor::from_value(s).ok_or_else(|| format!("json_to_state: unbekannte Farbe '{s}'"))?,
        ),
        None => None,
    };
    let phantom_count = get_u64(v, "phantom_count")? as usize;
    Ok(PatternLine { row_index, tiles, color, phantom_count })
}

fn dome_grid_from_json(v: &Value) -> Result<DomeGrid, String> {
    let rows = v.as_array().ok_or_else(|| "json_to_state: dome_grid ist kein Array".to_string())?;
    if rows.len() != 3 {
        return Err(format!("json_to_state: dome_grid hat {} Zeilen, erwartet 3", rows.len()));
    }
    let mut dome_slots = Vec::with_capacity(3);
    for row in rows {
        let cells = row.as_array().ok_or_else(|| "json_to_state: dome_grid-Zeile ist kein Array".to_string())?;
        if cells.len() != 3 {
            return Err(format!("json_to_state: dome_grid-Zeile hat {} Spalten, erwartet 3", cells.len()));
        }
        let row_out: Vec<Option<DomeTile>> =
            cells.iter().map(dome_tile_opt_from_json).collect::<Result<_, _>>()?;
        dome_slots.push(row_out);
    }
    Ok(DomeGrid { dome_slots })
}

pub(crate) fn player_from_json(v: &Value) -> Result<PlayerBoard, String> {
    let player_id = get_u64(v, "id")? as usize;
    let name = get_str(v, "name")?.to_string();
    let score = get_i64(v, "score")? as i32;
    let pattern_lines: Vec<PatternLine> =
        get_arr(v, "pattern_lines")?.iter().map(pattern_line_from_json).collect::<Result<_, _>>()?;
    let dome_grid = dome_grid_from_json(v.get("dome_grid").ok_or_else(|| json_err("dome_grid"))?)?;
    let broken_tiles = colors_from_json_array(v.get("floor").ok_or_else(|| json_err("floor"))?)?;
    let holds_first_player_marker = get_bool(v, "marker")?;
    let player_tokens_used = get_u64(v, "tokens_used")? as u32;
    let bonus_chips_used_this_round = get_u64(v, "chips_taken")? as u32;
    let bonus_chips: Vec<BonusChip> =
        get_arr(v, "bonus_chips")?.iter().map(bonus_chip_from_json).collect::<Result<_, _>>()?;
    // Teil e: tolerant, fehlt das Feld (Alt-Record oder nichts ausgegeben), leer.
    let spent_bonus_chips: Vec<BonusChip> = match v.get("spent_bonus_chips").and_then(|x| x.as_array()) {
        Some(arr) => arr.iter().map(bonus_chip_from_json).collect::<Result<_, _>>()?,
        None => Vec::new(),
    };
    let start_placed = get_bool(v, "start_placed")?;
    let can_place_dome = get_bool(v, "can_place_dome")?;
    // s.o. Kategorie 3: 0/DOME_TILES_PER_ROUND reproduziert die aktuelle
    // Wurzel-Legalität exakt (einzige Fallunterscheidung ist der Schwellenwert).
    let dome_tiles_placed_this_round = if can_place_dome { 0 } else { DOME_TILES_PER_ROUND };
    // P.14 (`PREREG_stack_top_feature.md` par.15): seit 2026-09-13 schreibt
    // `serialize_player` das Feld, also wird es hier auch GELESEN. Fehlt es
    // (aeltere Records, Frontend-JSON), bleibt der bisherige Default -1 --
    // abwaertskompatibel.
    //
    // Das behebt zugleich die dokumentierte Ausnahme der Kategorie 3 weiter
    // unten: der frueher hart gesetzte Wert -1 war NICHT, wie dort behauptet,
    // "fuer JEDEN Phase::Drafting-Zustand exakt richtig". Der
    // Roundtrip-Guard (`assert_roundtrip_stable`) hat das am 2026-09-13
    // gezeigt: in Runde 2, Phase drafting, trug ein Spieler `tiled_max_row`
    // = 1 bzw. 2. Der Wert wird also NICHT beim Phasenwechsel auf -1
    // zurueckgesetzt, sondern erst beim naechsten Drafting-zu-Tiling-Uebergang
    // (`game.rs` Z.877 laeuft dort, nicht beim Eintritt in Drafting).
    let tiled_max_row = v
        .get("tiled_max_row")
        .and_then(|x| x.as_i64())
        .map(|x| x as i32)
        .unwrap_or(-1);

    Ok(PlayerBoard {
        player_id,
        name,
        score,
        score_unclamped: score, // nur Trainingslabel (self_play.rs), keine Suchabhängigkeit
        pattern_lines,
        dome_grid,
        broken_tiles,
        bonus_chips,
        spent_bonus_chips,
        dome_tiles_placed_this_round,
        tiled_max_row, // seit 2026-09-13 aus dem Record gelesen, Default -1 (s.o.)
        player_tokens_used,
        holds_first_player_marker,
        start_dome_tile: None, // nur Phase::StartPlacement; dort nie erreicht (apply_drafting verlangt start_tile_pending=false)
        start_tile_pending: !start_placed,
        bonus_chips_used_this_round,
        total_floor_penalties: 0, // reine Post-hoc-Statistik, keine Spiellogik liest sie
        floor_penalties_per_round: Vec::new(),
        // Ebenfalls reine Post-hoc-Statistik (Arena-Artefakt, PREREG_long_row_payoff
        // par.3/B1): kein Feature, keine Legalitaet, keine Suche liest sie. Der
        // exakte Pfad unten traegt sie woertlich, die Basisrekonstruktion darf
        // sie deshalb defaulten.
        long_rows_started_total: 0,
        long_rows_completed_total: 0,
        long_rows_cleared_unplaceable_total: 0,
    })
}

/// Obergrenze je Farbzaehler in `bag_colors`/`tower_colors` (Code-Review
/// 2026-10-02 Befund 16). Bewusst die GESAMTZAHL normaler Steine
/// (`tile::NORMAL_TILES`, 65) und nicht `TILES_PER_COLOR` (13): der Deckel
/// soll die Aufblaehung eines Zaehlers zu einer Liste begrenzen, nicht die
/// Steinerhaltung pruefen; ein knapper Deckel koennte sonst ein Alt-Record
/// abweisen, das an einer Erhaltungsfrage haengt, die mit Speicher und
/// Haengern nichts zu tun hat.
const MAX_COLOR_COUNT_IN_JSON: u64 = crate::tile::NORMAL_TILES as u64;

/// Bereichspruefung eines rekonstruierten Zustands (Code-Review 2026-10-02
/// Befund 16). Prueft genau die Groessen, mit denen spaeter INDIZIERT oder
/// gerechnet wird und die das JSON frei waehlen kann: Spielerindex und
/// Spielerzahl, Fabrikzahl, Musterreihen (Zahl, Index, Fuellstand gegen
/// Kapazitaet, Phantome), Strafleiste, Platten-, Chip- und Wertungs-IDs, Runde,
/// `tiled_max_row`. Gueltige Zustaende aus der Engine erfuellen alles per
/// Konstruktion (Fundstellen je Grenze im Kommentar); ein Verstoss wird zum
/// `Err` statt zu einer Panic, die in Python an `except Exception` vorbeiliefe.
fn validate_state_ranges(state: &GameState) -> Result<(), String> {
    use crate::state::{NUM_PLAYERS, NUM_ROUNDS, NUM_SMALL_FACTORIES};
    let num_dome_designs = crate::dome::NUM_DOME_TILE_DESIGNS;
    let num_chips = crate::dome::build_bonus_chip_pool().len();
    let num_scoring = crate::scoring::ALL_SCORING_TILES.len();
    let num_rows = crate::board::PlayerBoard::new(0, "").pattern_lines.len();

    // Runde: `setup_new_game` startet bei 1, `setup_new_round` zaehlt hoch und
    // wird nach Runde NUM_ROUNDS nicht mehr gerufen (state.rs).
    if state.round_number < 1 || state.round_number > NUM_ROUNDS {
        return Err(format!("json_to_state: round {} ausserhalb 1..={NUM_ROUNDS}", state.round_number));
    }
    if state.current_player >= NUM_PLAYERS {
        return Err(format!("json_to_state: current_player {} ausserhalb 0..{NUM_PLAYERS}", state.current_player));
    }
    if state.players.len() != NUM_PLAYERS {
        return Err(format!("json_to_state: {} Spieler, erwartet {NUM_PLAYERS}", state.players.len()));
    }
    // `setup_new_game` legt immer NUM_SMALL_FACTORIES Fabriken an, leere bleiben stehen.
    if state.factories.len() != NUM_SMALL_FACTORIES {
        return Err(format!(
            "json_to_state: {} Fabriken, erwartet {NUM_SMALL_FACTORIES}",
            state.factories.len()
        ));
    }
    if state.scoring_tile_ids.len() > num_scoring {
        return Err(format!("json_to_state: {} Wertungsplatten, hoechstens {num_scoring}", state.scoring_tile_ids.len()));
    }
    if let Some(&id) = state.scoring_tile_ids.iter().find(|&&id| id >= num_scoring) {
        return Err(format!("json_to_state: scoring_tile_id {id} ausserhalb 0..{num_scoring}"));
    }
    let check_dome_id = |id: usize, what: &str| -> Result<(), String> {
        if id >= num_dome_designs {
            return Err(format!("json_to_state: {what}: Kuppelplatte {id} ausserhalb 0..{num_dome_designs}"));
        }
        Ok(())
    };
    let check_chip_id = |id: usize, what: &str| -> Result<(), String> {
        if id >= num_chips {
            return Err(format!("json_to_state: {what}: Bonuschip {id} ausserhalb 0..{num_chips}"));
        }
        Ok(())
    };
    for t in state.dome_display.iter() {
        check_dome_id(t.tile_id, "dome_display")?;
    }
    for t in state.pending_stack_draw.iter() {
        check_dome_id(t.tile_id, "pending_stack_draw")?;
    }
    for f in state.factories.iter() {
        if let Some(c) = &f.bonus_chip {
            check_chip_id(c.chip_id, "factories.bonus_chip")?;
        }
    }
    for (pi, p) in state.players.iter().enumerate() {
        if p.player_id >= NUM_PLAYERS {
            return Err(format!("json_to_state: players[{pi}].id {} ausserhalb 0..{NUM_PLAYERS}", p.player_id));
        }
        // `PlayerBoard::new` legt die Reihen 0..6 an; `capacity()` = index + 1,
        // `spaces_left()` rechnet `capacity - tiles.len()` (board.rs) und liefe
        // bei Ueberfuellung unter null.
        if p.pattern_lines.len() != num_rows {
            return Err(format!(
                "json_to_state: players[{pi}] hat {} Musterreihen, erwartet {num_rows}",
                p.pattern_lines.len()
            ));
        }
        for (ri, line) in p.pattern_lines.iter().enumerate() {
            if line.row_index != ri {
                return Err(format!("json_to_state: players[{pi}].pattern_lines[{ri}].index ist {}", line.row_index));
            }
            if line.tiles.len() > line.capacity() {
                return Err(format!(
                    "json_to_state: players[{pi}].pattern_lines[{ri}] traegt {} Steine bei Kapazitaet {}",
                    line.tiles.len(),
                    line.capacity()
                ));
            }
            if line.phantom_count > line.tiles.len() {
                return Err(format!(
                    "json_to_state: players[{pi}].pattern_lines[{ri}].phantom_count {} > {} Steine",
                    line.phantom_count,
                    line.tiles.len()
                ));
            }
        }
        // Die Strafleiste waechst nur ueber `add_broken`, das bei MAX_BROKEN deckelt (board.rs).
        if p.broken_tiles.len() > crate::board::MAX_BROKEN {
            return Err(format!(
                "json_to_state: players[{pi}].floor traegt {} Steine, hoechstens {}",
                p.broken_tiles.len(),
                crate::board::MAX_BROKEN
            ));
        }
        // -1 = noch nichts getafelt, sonst ein Musterreihen-Index (round_end.rs).
        if p.tiled_max_row < -1 || p.tiled_max_row >= num_rows as i32 {
            return Err(format!("json_to_state: players[{pi}].tiled_max_row {} ausserhalb -1..{num_rows}", p.tiled_max_row));
        }
        for row in p.dome_grid.dome_slots.iter() {
            for t in row.iter().flatten() {
                check_dome_id(t.tile_id, "dome_grid")?;
            }
        }
        for c in p.bonus_chips.iter() {
            check_chip_id(c.chip_id, "players.bonus_chips")?;
        }
    }
    Ok(())
}

/// Baut aus einem Farb-Zähl-Array (`bag_colors`/`tower_colors`, Reihenfolge
/// `TileColor::NORMAL`) eine konkrete, neu gemischte Fliesenliste -- die exakte
/// Reihenfolge ist für beide Spieler ohnehin verdecktes Wissen (s.o. Kategorie 1).
fn color_counts_to_tiles<R: Rng + ?Sized>(counts_json: &[Value], rng: &mut R) -> Result<Vec<TileColor>, String> {
    if counts_json.len() != 5 {
        return Err(format!(
            "json_to_state: Farb-Zähl-Array hat {} Einträge, erwartet 5",
            counts_json.len()
        ));
    }
    let mut tiles = Vec::new();
    for (i, &c) in TileColor::NORMAL.iter().enumerate() {
        let n = counts_json[i]
            .as_u64()
            .ok_or_else(|| "json_to_state: Farb-Zähler ist keine Zahl".to_string())?;
        // Code-Review 2026-10-02 Befund 16: der Zaehler wird hier zu einer
        // Liste AUFGEBLAEHT -- ohne Deckel liefe `[1e18, ...]` in Speicher und
        // Haenger. Deckel siehe `MAX_COLOR_COUNT_IN_JSON`.
        if n > MAX_COLOR_COUNT_IN_JSON {
            return Err(format!(
                "json_to_state: Farb-Zähler {n} ueber dem Deckel {MAX_COLOR_COUNT_IN_JSON}"
            ));
        }
        for _ in 0..n {
            tiles.push(c);
        }
    }
    tiles.shuffle(rng);
    Ok(tiles)
}

/// Umkehrung von [`state_to_json`]: baut aus einem Zustandsdict (exaktes
/// `state_to_json`-Format, z.B. `frozen_eval_set.pkl`s `records[i]["state"]`)
/// einen `GameState`. Siehe den Doku-Block direkt über dieser Funktion für
/// die drei Kategorien von Abweichungen (echte verdeckte Information,
/// vollständig ableitbare Felder, dokumentierte Näherungen) -- JEDE einzeln
/// gegen den Engine-Code geprüft, keine geraten. `rng` treibt ausschließlich
/// die Neumischung der verdeckten Sammlungen (Kategorie 1); derselbe RNG-Strom
/// kann direkt an eine anschließende Suche (die ihrerseits
/// `determinize_hidden_information` aufruft) weitergereicht werden.
pub fn json_to_state<R: Rng + ?Sized>(v: &Value, rng: &mut R) -> Result<GameState, String> {
    let round_number = get_u64(v, "round")? as u32;
    let phase = phase_from_str(get_str(v, "phase")?)?;
    let current_player = get_u64(v, "current_player")? as usize;
    let scoring_tile_ids: Vec<usize> = get_arr(v, "scoring_tile_ids")?
        .iter()
        .map(|x| x.as_u64().map(|n| n as usize).ok_or_else(|| "json_to_state: scoring_tile_ids: keine Zahl".to_string()))
        .collect::<Result<_, _>>()?;

    let factories_json = get_arr(v, "factories")?;
    let factories: Vec<Factory> = factories_json
        .iter()
        .enumerate()
        .map(|(i, f)| factory_from_json(f, i + 1))
        .collect::<Result<_, _>>()?;
    let large_factory = large_factory_from_json(v.get("large_factory").ok_or_else(|| json_err("large_factory"))?)?;

    let dome_display: Vec<DomeTile> =
        get_arr(v, "dome_display")?.iter().map(dome_tile_from_json).collect::<Result<_, _>>()?;
    let pending_stack_draw: Vec<DomeTile> =
        get_arr(v, "pending_stack_draw")?.iter().map(dome_tile_from_json).collect::<Result<_, _>>()?;

    // Verdeckter Kuppelstapel (Kategorie 1): `dome_pool_mask` verrät die exakte
    // IDENTITÄTS-MENGE, Reihenfolge wird neu gewürfelt; die oberste Platte wird
    // danach per Tausch an `dome_stack_top_type` angepasst (einziger
    // Roundtrip-relevanter Rest, s.o.).
    //
    // Wissensstand ueber das untere Stapelende (`dome_pool_known_blocks`,
    // PREREG_dome_stack_information_sets.md par.7 Variante A): bleibt hier
    // LEER, und das ist konsistent statt nachlaessig -- diese Funktion baut
    // den Pool aus einer blossen Maske neu und wuerfelt seine Reihenfolge neu
    // aus; eine Blockgrenze aus dem alten Zustand haette danach keine
    // Bedeutung mehr. Leer = "alles unbekannt" = exaktes Bestandsverhalten.
    // Den echten Wissensstand traegt der exact-Pfad (`json_to_state_exact`,
    // Feld `dome_pool_known_blocks_exact`), der die Reihenfolge woertlich
    // wiederherstellt.
    let mask_json = get_arr(v, "dome_pool_mask")?;
    // K2/K3: vor dem Aufhoeren setzt `dome_pool_mask` auch die Bits verdeckt
    // gezogener Platten (sichtkonform); diese Platten liegen aber in
    // `pending_stack_draw`, nicht im Pool. Ohne Stapelzug mit Tor ist die
    // Schnittmenge leer und der Filter (samt RNG-Verbrauch) der Bestand.
    let mut dome_tile_pool: Vec<DomeTile> = crate::dome::build_dome_tile_pool()
        .into_iter()
        .filter(|t| mask_json.get(t.tile_id).and_then(|m| m.as_u64()).unwrap_or(0) == 1)
        .filter(|t| !pending_stack_draw.iter().any(|p| p.tile_id == t.tile_id))
        .collect();
    dome_tile_pool.shuffle(rng);
    let expect_top_special = match v.get("dome_stack_top_type").and_then(|x| x.as_str()) {
        Some("special") => Some(true),
        Some("wild") => Some(false),
        _ => None,
    };
    if let Some(want_special) = expect_top_special {
        // K9: oberste Platte gleichverteilt unter dem Typ, Rest neu gemischt
        // (vorher Tausch mit der ERSTEN typgleichen Platte, ohne Neumischung).
        let n = dome_tile_pool.len();
        crate::state::condition_top_plate_type_in(&mut dome_tile_pool, want_special, n, rng);
    }

    let bag = Bag { tiles: color_counts_to_tiles(get_arr(v, "bag_colors")?, rng)? };
    let tower = Tower { tiles: color_counts_to_tiles(get_arr(v, "tower_colors")?, rng)? };

    // bonus_chip_pool (Kategorie 1, Sonderfall): kein Zähler/keine Maske im
    // JSON -- Größe deterministisch aus round_number, Identität zufällig aus
    // allen aktuell nicht sichtbaren Designs (s.o. ausführlich dokumentiert).
    let players_json = get_arr(v, "players")?;
    let mut visible_chip_ids: std::collections::HashSet<usize> = std::collections::HashSet::new();
    for f in factories_json {
        if let Some(bc) = f.get("bonus_chip") {
            if let Some(id) = bc.get("id").and_then(|x| x.as_u64()) {
                visible_chip_ids.insert(id as usize);
            }
        }
    }
    for p in players_json {
        // K12 (`PREREG_entity_search_generations.md` par.10.23): ausgegebene
        // Chips (`spent_bonus_chips`, Gedaechtnis seit 3d3e0fcf) sind aus dem
        // Spiel und gehoeren nicht in den ausgewuerfelten Vorrat. Ohne das Feld
        // (Alt-JSON, nichts ausgegeben) ist die Menge und damit der
        // RNG-Verbrauch der Bestand.
        for key in ["bonus_chips", "spent_bonus_chips"] {
            if let Some(arr) = p.get(key).and_then(|x| x.as_array()) {
                for c in arr {
                    if let Some(id) = c.get("id").and_then(|x| x.as_u64()) {
                        visible_chip_ids.insert(id as usize);
                    }
                }
            }
        }
    }
    let target_pool_len = 20usize.saturating_sub(4 * round_number as usize);
    let mut bonus_chip_pool: Vec<BonusChip> = crate::dome::build_bonus_chip_pool()
        .into_iter()
        .filter(|c| !visible_chip_ids.contains(&c.chip_id))
        .collect();
    bonus_chip_pool.shuffle(rng);
    bonus_chip_pool.truncate(target_pool_len.min(bonus_chip_pool.len()));

    let players: Vec<PlayerBoard> = players_json.iter().map(player_from_json).collect::<Result<_, _>>()?;

    // first_player_next_round: Code-Review 2026-09-26 Befund 17. `state_to_json`
    // schreibt das Feld woertlich (Schluessel "first_player_next_round"); es
    // wird jetzt GELESEN, wenn es da ist. Die Ableitung aus der Marke (s.o.,
    // Kategorie 2) stimmte nur, solange jemand die Marke haelt -- vor der
    // Markennahme lieferte der Rueckfall `current_player` statt des
    // Vorrunden-Halters, und das Direktmerkmal P.15 (`features.rs`
    // `current_is_first_next`) las damit einen anderen Wert als der JSON-Pfad
    // des Encoders, der das Feld woertlich nimmt. Haelt jemand die Marke,
    // stimmen Feld und Ableitung ueberein (`execution.rs` setzt beide beim
    // Nehmen). Alt-JSONs OHNE das Feld laufen unveraendert ueber die
    // Ableitung; ein vorhandener Wert ausserhalb 0..NUM_PLAYERS ist ein Fehler
    // (spaeter indiziert `setup_new_round` damit `players`).
    let first_player_next_round = match v.get("first_player_next_round").filter(|x| !x.is_null()) {
        Some(x) => {
            let fp = x
                .as_u64()
                .ok_or_else(|| "json_to_state: first_player_next_round: keine Zahl".to_string())?
                as usize;
            if fp >= crate::state::NUM_PLAYERS {
                return Err(format!("json_to_state: first_player_next_round {fp} ausserhalb 0..{}", crate::state::NUM_PLAYERS));
            }
            fp
        }
        None => players.iter().position(|p| p.holds_first_player_marker).unwrap_or(current_player),
    };

    let log: Vec<String> = get_arr(v, "log")?
        .iter()
        .map(|s| s.as_str().map(|x| x.to_string()).ok_or_else(|| "json_to_state: log-Eintrag kein String".to_string()))
        .collect::<Result<_, _>>()?;

    let state = GameState {
        bag,
        tower,
        factories,
        large_factory,
        players,
        dome_tile_pool,
        dome_pool_known_blocks: Vec::new(), // s.o.: Reihenfolge neu gewuerfelt -> alles unbekannt
        dome_display,
        bonus_chip_pool,
        // K2/K3 additiv: fehlende Felder = nichts bekannt, nicht aufgehoert.
        pending_stack_draw_known: {
            let mut k: Vec<bool> = v
                .get("pending_stack_draw_known")
                .and_then(|x| x.as_array())
                .map(|a| a.iter().map(|b| b.as_bool().unwrap_or(false)).collect())
                .unwrap_or_default();
            k.resize(pending_stack_draw.len(), false);
            k
        },
        stack_draw_stopped: v.get("stack_draw_stopped").and_then(|x| x.as_bool()).unwrap_or(false)
            && !pending_stack_draw.is_empty(),
        pending_stack_draw,
        pending_dome_choice: None, // s.o. Kategorie 3 (dokumentierte Ausnahme)
        // Weg A / R3 (2026-09-18): dieselbe Kategorie-3-Ausnahme wie
        // `pending_dome_choice` -- `state_to_json` serialisiert die beiden
        // anhaengigen Wahlen nicht (der Encoder sieht sie nicht, genau wie die
        // Kuppelrotation), der Rundtrip stellt sie also nicht her. Die EXAKTE
        // Fassung liegt in `state_to_json_exact`/`json_to_state_exact`.
        // `extended_action_nodes` ist KEIN Zustand des Spiels, sondern eine
        // Eigenschaft der SPIELER-Konfiguration: aus einem Record rekonstruiert
        // steht es auf `false`, und `unified_game_loop` setzt es neu.
        pending_moon_order: None,
        pending_return_order: None,
        extended_action_nodes: [false; crate::state::NUM_PLAYERS],
        // K2-Tor: wie `extended_action_nodes` Konfiguration, kein Spielzustand.
        stack_stop_node: [false; crate::state::NUM_PLAYERS],
        // Klasse W: wie `extended_action_nodes` keine Spielregel, sondern
        // Erzeugungs-Konfiguration; `state_to_json` schreibt den Pin nie.
        dome_dice_pin: None,
        scoring_tile_ids,
        round_number,
        current_player,
        first_player_next_round,
        phase,
        log,
        // Fehlt das Feld (Bestand, Drafting, Tiling ohne fertigen Spieler):
        // `[false, false]`, s.o. Sonst additiv gelesen (Audit 2026-12-19).
        tiling_done: read_tiling_done(v),
    };
    // Code-Review 2026-10-02 Befund 16: Bereiche pruefen, bevor irgendein
    // Konsument mit diesen Werten indiziert.
    validate_state_ranges(&state)?;
    Ok(state)
}

// ═══════════════════════════════════════════════════════════════════════════
// Welle 3 Fork A (PREREG_agent_encapsulation.md par.8b, Nutzer-Entscheid
// 2026-08-23): state_to_json_exact / json_to_state_exact
// ═══════════════════════════════════════════════════════════════════════════
//
// Kernbeweis-Diagnose (par.8b): `json_to_state` rekonstruiert die verdeckten
// Sammlungen (Kategorie 1 oben) nur aus Zählern/Masken und würfelt die
// REIHENFOLGE per RNG neu -- korrekt für die Fälle, wo `json_to_state` einen
// extern GESPEICHERTEN Schnappschuss (z.B. `frozen_eval_set.pkl`) rekonstruiert,
// bei dem die exakte Reihenfolge gar nicht festgehalten wurde. Der Referee-/
// Worker-Pfad (`referee.rs`) serialisiert dagegen einen LIVE `GameState` --
// hier IST die exakte Ordnung bekannt, und sie ist nachweislich
// verhaltensrelevant, nicht nur Zieraufwand:
//   - `Bag::draw` (supply.rs) entnimmt `tiles.drain(..k)` -- direkt von vorn,
//     Reihenfolge bestimmt die nächsten gezogenen Farben.
//   - `dome_tile_pool.remove(0)` (game.rs, mehrere Stellen) zieht ebenso
//     direkt von vorn.
//   - `net_mcts::determinize_hidden_information` mischt `dome_tile_pool` UND
//     `bonus_chip_pool` an der Suchwurzel per `slice::shuffle` NEU -- die
//     Fisher-Yates-Swap-INDIZES hängen nur an RNG-Strom+Länge, das
//     ERGEBNIS aber zusätzlich an der Eingangsreihenfolge (dieselbe
//     Swap-Sequenz auf unterschiedlichen Startanordnungen liefert
//     unterschiedliche Endanordnungen). Bei byte-identischem Such-RNG
//     (seit par.8a) bräuchte es also zusätzlich exakt dieselbe
//     Eingangsreihenfolge, um dasselbe Suchergebnis zu erreichen.
//   - `Bag::refill_from_tower` (supply.rs) macht `self.tiles.extend(tower)`
//     GEFOLGT von `self.tiles.shuffle(rng)` -- aus demselben Grund hängt das
//     Ergebnis auch an `tower.tiles`s Reihenfolge, obwohl der Turm selbst nie
//     direkt gezogen wird (Ersteinschätzung "Turm-Ordnung ist irrelevant,
//     weil ohnehin komplett geleert+neu gemischt" war deshalb FALSCH -- der
//     Reshuffle ist ordnungsABHÄNGIG, keine Kanonisierung).
//
// Deshalb: additive, NUR vom Referee-/Worker-Pfad konsumierte Serialisierung
// mit den vier exakten Reihenfolgen zusätzlich zu den bestehenden Zähler-/
// Masken-Feldern. `state_to_json` bleibt dafür BYTE-UNVERÄNDERT (siehe
// Grep-Beleg im Abnahmebericht: Debug-UI/`PyGame`/Trainings-Exporte laufen
// weiterhin über die alte Funktion), `json_to_state` bleibt ebenfalls
// UNANGETASTET (Basislinien-Schutz, Präzedenz `self_play::seed_state_fixup`)
// -- `json_to_state_exact` ruft sie nur auf und überschreibt danach gezielt
// die vier Felder.
//
// par.8d-Ergaenzung (PREREG_agent_encapsulation.md, Koordinator-Zuschnitt
// 2026-08-23): FUENFTES additives Feld `pending_dome_choice_exact` --
// Rundtrip von `state.pending_dome_choice` (Kategorie 3 oben, vorher
// dokumentierte Naeherung "Stufe 1 wieder offen"). Noetig, weil die neue
// PER-ENTSCHEIDUNG-Protokollform (Worker fragt fuer JEDE Drafting-
// Entscheidung einzeln, `referee.rs::choose_drafting_action_json` presst
// die Kuppel-Rotationsstufe nicht mehr atomar in dieselbe Antwort) jetzt
// tatsaechlich einen ZWISCHENZUSTAND ueber die JSON-Grenze traegt (Stufe-1-
// Wahl bereits angewandt, Stufe-2-Rotationswahl steht noch aus) -- die alte
// Naeherung wuerde hier die Root-Kandidatenliste faelschlich wieder auf die
// VOLLEN Drafting-Optionen aufweiten statt nur auf die Rotationswahl.
// PFLICHTFELD wie die vier anderen (harter Fehler bei Fehlen), auch wenn der
// Wert oft `null` ist (kein Zug gerade angefangen).

/// Additive Variante von [`state_to_json`]: identischer Output PLUS vier
/// zusätzliche Top-Level-Felder mit der EXAKTEN Reihenfolge der verdeckten
/// Sammlungen (s.o. Modul-Kommentar für die Begründung, warum das
/// verhaltensrelevant ist) PLUS `pending_dome_choice_exact` (par.8d, fünftes
/// Feld -- Rundtrip des angefangenen Kuppel-/Stapel-Zugs). NUR für
/// `referee::RefereeGame::state_json` gedacht -- verdeckte Ordnung ist
/// verstecktes Wissen und darf bestehende Konsumenten (Debug-UI/
/// `PyGame::state_json`, Trainings-/Diagnose-Exporte) nie erreichen.
pub fn state_to_json_exact(state: &GameState, scoring_confirmed: bool) -> Value {
    let mut v = state_to_json(state, scoring_confirmed);
    let obj = v.as_object_mut().expect("state_to_json liefert immer ein JSON-Objekt");
    // Einfuegen in derselben Reihenfolge wie die Hilfsfunktion sie baut: so
    // bleibt das Ergebnis byte-gleich zum frueheren Inline-Bau, auch falls
    // serde_json je mit `preserve_order` gebaut wird.
    for (k, val) in state_exact_fields_to_json(state) {
        obj.insert(k, val);
    }
    v
}

/// NUR die Zusatzfelder, die [`state_to_json_exact`] ueber [`state_to_json`]
/// hinaus schreibt (alle `*_exact`-Schluessel, die bedingten nur wenn
/// gesetzt). Einzige Quelle der Feldliste. Zweiter Verbraucher: das
/// Self-Play-Record-Feld `state_exact_fields`, das NEBEN `state` steht und
/// nie darin (verdeckte Ordnung darf den Feature-Bau ueber `state` nicht
/// erreichen). `state` vereinigt mit diesem Objekt ist ein gueltiges
/// Eingabe-JSON fuer [`json_to_state_exact`].
pub fn state_exact_fields_to_json(state: &GameState) -> serde_json::Map<String, Value> {
    let mut obj = serde_json::Map::new();
    obj.insert(
        "bag_order_exact".to_string(),
        json!(state.bag.tiles.iter().map(|c| c.value()).collect::<Vec<_>>()),
    );
    obj.insert(
        "tower_order_exact".to_string(),
        json!(state.tower.tiles.iter().map(|c| c.value()).collect::<Vec<_>>()),
    );
    obj.insert(
        "dome_pool_order_exact".to_string(),
        json!(state.dome_tile_pool.iter().map(|t| t.tile_id).collect::<Vec<_>>()),
    );
    obj.insert(
        "bonus_chip_pool_order_exact".to_string(),
        json!(state.bonus_chip_pool.iter().map(|c| c.chip_id).collect::<Vec<_>>()),
    );
    obj.insert("pending_dome_choice_exact".to_string(), pending_dome_choice_to_json(&state.pending_dome_choice));
    // Wissensstand ueber das untere Stapelende (PREREG_dome_stack_information_
    // sets.md par.7 Variante A, 2026-09-10) als GRUNDWAHRHEIT: die Bloecke
    // roh, ohne Blickwinkel, passend zur ebenfalls rohen
    // `dome_pool_order_exact`. Diese Fassung gehoert in DIESE Funktion, weil
    // sie die Referee-/Worker-Grenze bedient, an der der Zustand
    // WIEDERHERGESTELLT und nicht BEURTEILT wird. TOLERANT gelesen (fehlendes
    // Feld -> leer = Bestandsverhalten), damit Alt-JSONs weiter laden.
    //
    // Die SEITENABHAENGIGE Fassung steht seit 2026-09-10 als `dome_pool_view`
    // in `state_to_json` (par.15, Variante B braucht sie im Record). Die
    // beiden widersprechen sich nicht: `dome_pool_view` ist die auf
    // `current_player` verkuerzte Sicht dieser Grundwahrheit.
    obj.insert(
        "dome_pool_known_blocks_exact".to_string(),
        json!(state
            .dome_pool_known_blocks
            .iter()
            .map(|b| json!({ "len": b.len, "returner": b.returner }))
            .collect::<Vec<_>>()),
    );
    // par.8e-Folge (Koordinator-Auftrag 2026-08-24, "Luecke im Pruefverfahren"):
    // ZWEI weitere additive Pflichtfelder, empirisch per erschoepfendem
    // Strukturvergleich (state vs rebuilt, nicht nur JSON vs JSON) gefunden --
    // beide waren im alten JSON-vs-JSON-Vergleich unsichtbar (s.o.
    // `json_to_state_exact_tests::diff_game_states`-Doku-Block).
    //
    // `log_exact`: `state_to_json`s "log"-Feld ist UI-gefenstert (nur die
    // letzten 30 NICHT-Maschinenzeilen, s.o. `log_sichtbar`) -- der volle,
    // ungefensterte `state.log` (bereits als `RefereeGame::full_log()`
    // separat exponiert) geht sonst beim Rueckweg komplett verloren.
    // Weg A / R3 (2026-09-18): die beiden neuen anhaengigen Wahlen und das
    // Spieler-Tor. TOLERANT gelesen (fehlendes Feld -> Default), weil jedes
    // bereits geschriebene Referee-/Seeding-JSON sie nicht hat und ihr Default
    // genau der Bestand ist (nichts anhaengig, Knoten aus). Ein Pflichtfeld
    // wuerde Alt-Nutzlasten hart brechen, ohne etwas zu retten.
    obj.insert("pending_moon_order_exact".to_string(), pending_moon_order_to_json(&state.pending_moon_order));
    obj.insert("pending_return_order_exact".to_string(), pending_return_order_to_json(&state.pending_return_order));
    obj.insert("extended_action_nodes_exact".to_string(), json!(state.extended_action_nodes));
    // K2/K3, additiv: nur wenn gesetzt, sonst bleibt das exakte JSON
    // byte-gleich zum Bestand. Gelesen tolerant in `json_to_state_exact`.
    if state.stack_stop_node.iter().any(|&b| b) {
        obj.insert("stack_stop_node_exact".to_string(), json!(state.stack_stop_node));
    }
    if state.pending_stack_draw_known.iter().any(|&b| b) {
        obj.insert("pending_stack_draw_known_exact".to_string(), json!(state.pending_stack_draw_known));
    }
    // Klasse W (Bauplan 4.1): der Pin NUR, wenn er gesetzt ist -- ohne Pin
    // bleibt das exakte JSON byte-gleich zum Bestand (kein neuer Schluessel).
    // Gelesen tolerant in `json_to_state_exact` (fehlend = `None`).
    if let Some(pin) = &state.dome_dice_pin {
        obj.insert("dome_dice_pin_exact".to_string(), dome_dice_pin_to_json(pin));
    }
    obj.insert("log_exact".to_string(), json!(state.log));
    // `first_player_next_round_exact`: NICHT etwa ein fehlendes Feld --
    // `state_to_json` schreibt `state.first_player_next_round` bereits
    // woertlich unter dem Schluessel "first_player_next_round" (s.o.). Der
    // Fehler sitzt auf der LESE-Seite: `json_to_state` IGNORIERT diesen
    // Schluessel und LEITET das Feld stattdessen aus
    // `players[].holds_first_player_marker` ab (mit Rueckfall auf
    // `current_player`, falls aktuell niemand die Marke haelt) --
    // `diff_allowing_known_gaps` dokumentiert selbst, dass das "nur
    // NAEHERUNGSWEISE, nicht exakt" ist. Sobald zu Rundenbeginn niemand die
    // Marke haelt (Regelfall, siehe Test `roundtrip_exact_random_walk_multi_round`,
    // weicht bereits ab Schritt 2 ab), liefert die Ableitung den FALSCHEN
    // Spieler, sobald `current_player` seit der letzten Markennahme
    // gewechselt hat. Redundanter, aber klarster Fix: den bereits im JSON
    // vorhandenen Wert unter einem eigenen exact-Schluessel spiegeln, damit
    // der exact-Pfad ihn woertlich lesen kann, ohne `json_to_state` selbst
    // anzutasten (Basislinien-Schutz). NACHTRAG Code-Review 2026-09-26 Befund
    // 17: `json_to_state` liest den Schluessel inzwischen selbst; der
    // exact-Schluessel bleibt fuer bestehende exact-JSONs und den Referee.
    obj.insert("first_player_next_round_exact".to_string(), json!(state.first_player_next_round));
    // Vier weitere PlayerBoard-Felder, ebenfalls per erschoepfendem
    // Strukturvergleich empirisch gefunden (Schritt 29 des Random-Walk-Tests,
    // sobald Runde 2 erreicht ist und die erste Tiling-Phase durchlaufen
    // wurde): `json_to_state`s Basisrekonstruktion setzt sie IMMER auf einen
    // Default (`score`/`-1`/`0`/`[]`), unabhaengig vom echten Wert --
    // `total_floor_penalties`/`floor_penalties_per_round` werden von
    // `state_to_json` ueberhaupt nicht ausgegeben (reine Post-hoc-Statistik,
    // s.o. Doku-Kommentar bei `json_to_state`), `score_unclamped` und
    // `tiled_max_row` nur indirekt/gefenstert (`score` bzw. der
    // `can_place_dome`-Vetter existiert dafuer gar nicht -- `tiled_max_row`
    // ist laut alter Doku "fuer Phase::Drafting per Konstruktion -1", was
    // die urspruengliche Analyse als geprueft auswies, aber tatsaechlich nur
    // fuer den FRISCH aus Tiling->Drafting uebergegangenen Fall stimmt, nicht
    // fuer einen STEHENGEBLIEBENEN Wert aus einer bereits abgeschlossenen
    // Tiling-Phase derselben Session -- s.o. json_to_state-Doku Kategorie 3,
    // dort schon als schmale Ausnahme dokumentiert, hier jetzt geschlossen).
    obj.insert(
        "score_unclamped_exact".to_string(),
        json!(state.players.iter().map(|p| p.score_unclamped).collect::<Vec<_>>()),
    );
    obj.insert(
        "total_floor_penalties_exact".to_string(),
        json!(state.players.iter().map(|p| p.total_floor_penalties).collect::<Vec<_>>()),
    );
    obj.insert(
        "floor_penalties_per_round_exact".to_string(),
        json!(state.players.iter().map(|p| p.floor_penalties_per_round.clone()).collect::<Vec<_>>()),
    );
    obj.insert(
        "tiled_max_row_exact".to_string(),
        json!(state.players.iter().map(|p| p.tiled_max_row).collect::<Vec<_>>()),
    );
    // Die drei Zaehler der langen Musterreihen (Arena-Artefakt, s.o.
    // `json_to_state`). Gleiche Klasse wie `total_floor_penalties`: von
    // `state_to_json` nicht ausgegeben, also fuer den JSON-gegen-JSON-Vergleich
    // unsichtbar -- genau die Luecke, die der Doku-Kommentar bei
    // `assert_roundtrip_exact` beschreibt. Hier gleich mitgetragen, damit sie
    // gar nicht erst entsteht. GELESEN werden sie unten TOLERANT (fehlender
    // Schluessel -> Nullen), damit aeltere exact-JSONs weiter laden.
    obj.insert(
        "long_rows_started_exact".to_string(),
        json!(state.players.iter().map(|p| p.long_rows_started_total).collect::<Vec<_>>()),
    );
    obj.insert(
        "long_rows_completed_exact".to_string(),
        json!(state.players.iter().map(|p| p.long_rows_completed_total).collect::<Vec<_>>()),
    );
    obj.insert(
        "long_rows_cleared_unplaceable_exact".to_string(),
        json!(
            state
                .players
                .iter()
                .map(|p| p.long_rows_cleared_unplaceable_total)
                .collect::<Vec<_>>()
        ),
    );
    // `dome_tiles_placed_this_round_exact`: ERSETZT die bisherige
    // "0 oder DOME_TILES_PER_ROUND aus dem can_place_dome-Bool"-Naeherung
    // (Kategorie 3, `player_from_json` unten) UND den `seed_state_fixup`-
    // Behelf (par.8d-Kommentar), der nur den EINEN Unterfall reparierte, in
    // dem die Naeherung zu KLEIN war (0 statt 1 bei bereits angefangenem
    // Kuppelzug). Empirisch (erschoepfender Strukturvergleich,
    // `roundtrip_exact_many_real_games`, seed=1 Schritt 115) gefunden: in
    // Runde 5 ist `can_place_dome_tile()` IMMER false (reiner
    // Runden-Gate, s.o. board.rs), unabhaengig vom echten Platzierungsstand
    // -- die Naeherung liefert dort IMMER `DOME_TILES_PER_ROUND` (2), auch
    // wenn der echte Wert (nach dem Rundenwechsel-Reset) 0 ist, und
    // `seed_state_fixup`s Bedingung (`if ...==0`) greift hier NICHT (der
    // Basiswert ist ja bereits 2, nicht 0) -- also zu GROSS statt zu klein,
    // der bisherige Fixup deckte nur die Gegenrichtung ab. Direkt den echten
    // Wert zu tragen macht beide Behelfe ueberfluessig.
    obj.insert(
        "dome_tiles_placed_this_round_exact".to_string(),
        json!(state.players.iter().map(|p| p.dome_tiles_placed_this_round).collect::<Vec<_>>()),
    );
    obj
}

/// `state.pending_dome_choice` -> JSON (par.8d, fünftes exact-Feld). `null`
/// bei `None`, sonst ein Objekt mit `kind` ("from_display"/"from_draw_stack")
/// plus den jeweiligen `PendingDomeChoice`-Feldern (moves.rs).
fn pending_dome_choice_to_json(choice: &Option<PendingDomeChoice>) -> Value {
    match choice {
        None => Value::Null,
        Some(PendingDomeChoice::FromDisplay { dome_tile_id, slot_row, slot_col }) => json!({
            "kind": "from_display",
            "dome_tile_id": dome_tile_id,
            "slot_row": slot_row,
            "slot_col": slot_col,
        }),
        Some(PendingDomeChoice::FromDrawStack { chosen_id, slot_row, slot_col, return_order }) => json!({
            "kind": "from_draw_stack",
            "chosen_id": chosen_id,
            "slot_row": slot_row,
            "slot_col": slot_col,
            "return_order": return_order,
        }),
    }
}

/// Umkehrung von [`pending_dome_choice_to_json`]. PFLICHTFELD-Aufrufer
/// (`json_to_state_exact`) übergibt hier bereits das per `ok_or_else`
/// erzwungene, vorhandene JSON-Value -- `null` ist ein gültiger WERT
/// (kein angefangener Zug), nur das FEHLEN des Schlüssels selbst ist der
/// harte Fehler (dort geprüft, nicht hier).
fn pending_dome_choice_from_json(v: &Value) -> Result<Option<PendingDomeChoice>, String> {
    if v.is_null() {
        return Ok(None);
    }
    let kind = v
        .get("kind")
        .and_then(|x| x.as_str())
        .ok_or_else(|| "json_to_state_exact: pending_dome_choice_exact.kind fehlt".to_string())?;
    match kind {
        "from_display" => Ok(Some(PendingDomeChoice::FromDisplay {
            dome_tile_id: get_u64(v, "dome_tile_id")? as usize,
            slot_row: get_u64(v, "slot_row")? as usize,
            slot_col: get_u64(v, "slot_col")? as usize,
        })),
        "from_draw_stack" => Ok(Some(PendingDomeChoice::FromDrawStack {
            chosen_id: get_u64(v, "chosen_id")? as usize,
            slot_row: get_u64(v, "slot_row")? as usize,
            slot_col: get_u64(v, "slot_col")? as usize,
            return_order: get_usize_arr(v, "return_order")?,
        })),
        other => Err(format!("json_to_state_exact: unbekannter pending_dome_choice_exact.kind '{other}'")),
    }
}

fn get_usize_arr(v: &Value, key: &str) -> Result<Vec<usize>, String> {
    get_arr(v, key)?
        .iter()
        .map(|x| x.as_u64().map(|n| n as usize).ok_or_else(|| json_err(key)))
        .collect()
}

/// Umkehrung von [`state_to_json_exact`]. Baut wie `json_to_state` einen
/// `GameState`, überschreibt danach aber die vier verdeckten Sammlungen UND
/// Weg A: `pending_moon_order_exact` -> [`crate::moves::PendingMoonOrder`].
/// `None`/fehlend -> `None` (nichts anhaengig).
fn pending_moon_order_from_json(
    v: Option<&Value>,
) -> Result<Option<crate::moves::PendingMoonOrder>, String> {
    let Some(o) = v.filter(|x| !x.is_null()) else { return Ok(None) };
    let colors = |key: &str| -> Result<Vec<TileColor>, String> {
        o.get(key)
            .and_then(|x| x.as_array())
            .ok_or_else(|| format!("json_to_state_exact: pending_moon_order_exact.{key} fehlt"))?
            .iter()
            .map(|c| {
                c.as_str()
                    .and_then(TileColor::from_value)
                    .ok_or_else(|| format!("json_to_state_exact: pending_moon_order_exact.{key} mit unbekannter Farbe"))
            })
            .collect()
    };
    Ok(Some(crate::moves::PendingMoonOrder {
        factory_id: o
            .get("factory_id")
            .and_then(|x| x.as_u64())
            .ok_or_else(|| "json_to_state_exact: pending_moon_order_exact.factory_id fehlt".to_string())?
            as usize,
        remaining: colors("remaining")?,
        top_down: colors("top_down")?,
    }))
}

/// R3: `pending_return_order_exact` -> [`crate::moves::PendingReturnOrder`].
/// Klasse W: exakte Fassung des Pins (`dome_dice_pin_exact`).
fn dome_dice_pin_to_json(pin: &crate::moves::DomeDicePin) -> Value {
    let source = match pin.source {
        crate::moves::DomeDiceSource::Display { tile_id } => json!({ "display": tile_id }),
        crate::moves::DomeDiceSource::Stack { chosen_id } => json!({ "stack": chosen_id }),
    };
    json!({
        "player": pin.player,
        "source": source,
        "rotation": pin.rotation,
        "return_first": pin.return_first,
        "return_order": pin.return_order,
    })
}

/// Gegenstueck zu [`dome_dice_pin_to_json`]; fehlend oder `null` -> `None`.
fn dome_dice_pin_from_json(v: Option<&Value>) -> Result<Option<crate::moves::DomeDicePin>, String> {
    let Some(o) = v.filter(|x| !x.is_null()) else { return Ok(None) };
    let err = |key: &str| format!("json_to_state_exact: dome_dice_pin_exact.{key} fehlt oder ungueltig");
    let player = o.get("player").and_then(|x| x.as_u64()).ok_or_else(|| err("player"))? as usize;
    let rotation = o.get("rotation").and_then(|x| x.as_u64()).ok_or_else(|| err("rotation"))? as u32;
    let src = o.get("source").ok_or_else(|| err("source"))?;
    let source = if let Some(id) = src.get("display").and_then(|x| x.as_u64()) {
        crate::moves::DomeDiceSource::Display { tile_id: id as usize }
    } else if let Some(id) = src.get("stack").and_then(|x| x.as_u64()) {
        crate::moves::DomeDiceSource::Stack { chosen_id: id as usize }
    } else {
        return Err(err("source"));
    };
    let return_first = match o.get("return_first") {
        None | Some(Value::Null) => None,
        Some(x) => Some(x.as_u64().ok_or_else(|| err("return_first"))? as usize),
    };
    let return_order = match o.get("return_order") {
        None | Some(Value::Null) => None,
        Some(x) => Some(
            x.as_array()
                .ok_or_else(|| err("return_order"))?
                .iter()
                .map(|e| e.as_u64().map(|n| n as usize).ok_or_else(|| err("return_order")))
                .collect::<Result<Vec<usize>, String>>()?,
        ),
    };
    Ok(Some(crate::moves::DomeDicePin { player, source, rotation, return_first, return_order }))
}

fn pending_return_order_from_json(
    v: Option<&Value>,
) -> Result<Option<crate::moves::PendingReturnOrder>, String> {
    let Some(o) = v.filter(|x| !x.is_null()) else { return Ok(None) };
    let num = |key: &str| -> Result<usize, String> {
        o.get(key)
            .and_then(|x| x.as_u64())
            .map(|x| x as usize)
            .ok_or_else(|| format!("json_to_state_exact: pending_return_order_exact.{key} fehlt"))
    };
    let rest: Vec<usize> = o
        .get("rest_in_draw_order")
        .and_then(|x| x.as_array())
        .ok_or_else(|| "json_to_state_exact: pending_return_order_exact.rest_in_draw_order fehlt".to_string())?
        .iter()
        .map(|x| {
            x.as_u64().map(|v| v as usize).ok_or_else(|| {
                "json_to_state_exact: rest_in_draw_order-Eintrag keine Zahl".to_string()
            })
        })
        .collect::<Result<_, _>>()?;
    Ok(Some(crate::moves::PendingReturnOrder {
        chosen_id: num("chosen_id")?,
        slot_row: num("slot_row")?,
        slot_col: num("slot_col")?,
        rest_in_draw_order: rest,
    }))
}

/// `pending_dome_choice` (par.8d, fünftes Feld) mit der exakten Fassung aus
/// dem JSON -- alle fünf PFLICHT, harter Fehler bei Fehlen (kein stiller
/// Rückfall auf die Zähler-Rekonstruktion bzw. auf "kein Zug angefangen",
/// Bau-Vorgabe par.8b/par.8d). Der intern erzeugte RNG treibt in
/// `json_to_state` nur noch die gleich darauf überschriebene Erstmischung --
/// jeder deterministische RNG reicht dafür, ein fester Seed genügt (der
/// frühere, domain-getrennte Rekonstruktions-RNG aus par.8a/referee.rs,
/// `RECON_DISTINGUISHER`, entfällt dadurch ersatzlos -- weniger bewegliche
/// Teile, siehe referee.rs).
pub fn json_to_state_exact(v: &Value) -> Result<GameState, String> {
    let mut discard_rng = rand::rngs::StdRng::seed_from_u64(0);
    let mut state = json_to_state(v, &mut discard_rng)?;

    let dome_catalog = crate::dome::build_dome_tile_pool();
    let dome_order = get_usize_arr(v, "dome_pool_order_exact")?;
    state.dome_tile_pool = dome_order
        .iter()
        .map(|&id| {
            dome_catalog
                .get(id)
                .cloned()
                .ok_or_else(|| format!("json_to_state_exact: unbekannte dome_pool_order_exact tile_id {id}"))
        })
        .collect::<Result<_, _>>()?;

    let chip_catalog = crate::dome::build_bonus_chip_pool();
    let chip_order = get_usize_arr(v, "bonus_chip_pool_order_exact")?;
    state.bonus_chip_pool = chip_order
        .iter()
        .map(|&id| {
            chip_catalog
                .get(id)
                .cloned()
                .ok_or_else(|| format!("json_to_state_exact: unbekannte bonus_chip_pool_order_exact chip_id {id}"))
        })
        .collect::<Result<_, _>>()?;

    state.bag.tiles = colors_from_json_array(
        v.get("bag_order_exact").ok_or_else(|| json_err("bag_order_exact"))?,
    )?;
    state.tower.tiles = colors_from_json_array(
        v.get("tower_order_exact").ok_or_else(|| json_err("tower_order_exact"))?,
    )?;

    // Defensiver Konsistenz-Check gegen die schon bestehenden Zähler-/
    // Maskenfelder (billig, faengt einen inkonsistent gebauten Producer
    // frueh statt spaeter mitten in der Suche).
    let bag_count = get_u64(v, "bag_count")? as usize;
    if state.bag.tiles.len() != bag_count {
        return Err(format!(
            "json_to_state_exact: bag_order_exact hat {} Eintraege, bag_count sagt {bag_count}",
            state.bag.tiles.len()
        ));
    }
    // Wissensstand ueber das untere Stapelende (par.7 Variante A). TOLERANT:
    // fehlt der Schluessel (exact-JSON aus einer aelteren Engine), bleibt die
    // Liste leer -- "alles unbekannt", also exaktes Bestandsverhalten. Ein
    // hartes Pflichtfeld wuerde jedes Bestands-JSON unlesbar machen (gleiche
    // Abwaegung wie bei den `long_rows_*_exact`-Zaehlern unten).
    state.dome_pool_known_blocks = match v.get("dome_pool_known_blocks_exact").and_then(|x| x.as_array()) {
        Some(arr) => arr
            .iter()
            .filter_map(|b| {
                let len = b.get("len").and_then(|x| x.as_u64())? as usize;
                let returner = b.get("returner").and_then(|x| x.as_u64())? as usize;
                (len > 0).then_some(crate::state::KnownPoolBlock { len, returner })
            })
            .collect(),
        None => Vec::new(),
    };
    if !crate::state::dome_pool_knowledge_is_consistent(&state) {
        return Err(format!(
            "json_to_state_exact: dome_pool_known_blocks_exact inkonsistent (Bloecke {:?}, Pool {})",
            state.dome_pool_known_blocks,
            state.dome_tile_pool.len()
        ));
    }

    let dome_stack_count = get_u64(v, "dome_stack_count")? as usize;
    if state.dome_tile_pool.len() != dome_stack_count {
        return Err(format!(
            "json_to_state_exact: dome_pool_order_exact hat {} Eintraege, dome_stack_count sagt {dome_stack_count}",
            state.dome_tile_pool.len()
        ));
    }

    // par.8d: fünftes Pflichtfeld -- Schlüssel MUSS vorhanden sein (auch wenn
    // sein WERT `null` ist, s.o. `pending_dome_choice_from_json`-Doku).
    let pending_choice_json =
        v.get("pending_dome_choice_exact").ok_or_else(|| json_err("pending_dome_choice_exact"))?;
    state.pending_dome_choice = pending_dome_choice_from_json(pending_choice_json)?;

    // Weg A / R3 (2026-09-18), tolerant: fehlendes oder `null`-Feld laesst den
    // Default stehen (nichts anhaengig, Knoten aus) -- Begruendung s.o. in
    // `state_to_json_exact`.
    state.pending_moon_order = pending_moon_order_from_json(v.get("pending_moon_order_exact"))?;
    state.pending_return_order =
        pending_return_order_from_json(v.get("pending_return_order_exact"))?;
    if let Some(arr) = v.get("extended_action_nodes_exact").and_then(|x| x.as_array()) {
        for (i, slot) in state.extended_action_nodes.iter_mut().enumerate() {
            *slot = arr.get(i).and_then(|x| x.as_bool()).unwrap_or(false);
        }
    }
    // K2/K3 tolerant: fehlend = Tor aus, nichts bekannt (Bestand).
    if let Some(arr) = v.get("stack_stop_node_exact").and_then(|x| x.as_array()) {
        for (i, slot) in state.stack_stop_node.iter_mut().enumerate() {
            *slot = arr.get(i).and_then(|x| x.as_bool()).unwrap_or(false);
        }
    }
    if let Some(arr) = v.get("pending_stack_draw_known_exact").and_then(|x| x.as_array()) {
        state.pending_stack_draw_known = arr.iter().map(|b| b.as_bool().unwrap_or(false)).collect();
    }
    state.pending_stack_draw_known.resize(state.pending_stack_draw.len(), false);
    // Klasse W: tolerant -- fehlend oder `null` heisst kein Pin (Bestand).
    state.dome_dice_pin = dome_dice_pin_from_json(v.get("dome_dice_pin_exact"))?;

    // par.8e-Folge: sechstes/siebtes Pflichtfeld (s.o. `state_to_json_exact`-
    // Doku) -- `log` woertlich statt UI-gefenstert, `first_player_next_round`
    // woertlich statt (nur naeherungsweise) aus den Marker-Flags abgeleitet.
    let log_exact: Vec<String> = get_arr(v, "log_exact")?
        .iter()
        .map(|s| s.as_str().map(|x| x.to_string()).ok_or_else(|| "json_to_state_exact: log_exact-Eintrag kein String".to_string()))
        .collect::<Result<_, _>>()?;
    state.log = log_exact;
    state.first_player_next_round = get_u64(v, "first_player_next_round_exact")? as usize;

    // Vier weitere Pflichtfelder je Spieler (s.o. `state_to_json_exact`-Doku).
    let score_unclamped_exact = get_i64_arr(v, "score_unclamped_exact")?;
    let total_floor_penalties_exact = get_i64_arr(v, "total_floor_penalties_exact")?;
    let tiled_max_row_exact = get_i64_arr(v, "tiled_max_row_exact")?;
    let floor_penalties_per_round_exact: Vec<Vec<i32>> = get_arr(v, "floor_penalties_per_round_exact")?
        .iter()
        .map(|row| {
            row.as_array()
                .ok_or_else(|| "json_to_state_exact: floor_penalties_per_round_exact-Eintrag ist kein Array".to_string())?
                .iter()
                .map(|x| x.as_i64().map(|n| n as i32).ok_or_else(|| json_err("floor_penalties_per_round_exact")))
                .collect::<Result<Vec<i32>, String>>()
        })
        .collect::<Result<_, _>>()?;
    if score_unclamped_exact.len() != state.players.len()
        || total_floor_penalties_exact.len() != state.players.len()
        || tiled_max_row_exact.len() != state.players.len()
        || floor_penalties_per_round_exact.len() != state.players.len()
    {
        return Err(format!(
            "json_to_state_exact: Spieler-exact-Felder haben {}/{}/{}/{} Eintraege, erwartet {} (players.len)",
            score_unclamped_exact.len(),
            total_floor_penalties_exact.len(),
            tiled_max_row_exact.len(),
            floor_penalties_per_round_exact.len(),
            state.players.len()
        ));
    }
    let dome_tiles_placed_this_round_exact = get_i64_arr(v, "dome_tiles_placed_this_round_exact")?;
    if dome_tiles_placed_this_round_exact.len() != state.players.len() {
        return Err(format!(
            "json_to_state_exact: dome_tiles_placed_this_round_exact hat {} Eintraege, erwartet {} (players.len)",
            dome_tiles_placed_this_round_exact.len(),
            state.players.len()
        ));
    }
    // Tolerant: fehlt der Schluessel (exact-JSON aus einer aelteren Engine)
    // oder hat er die falsche Laenge, bleiben die Zaehler auf 0 -- sie sind
    // reine Statistik, ein Default kann keinen Spielzustand verfaelschen. Ein
    // HARTES Pflichtfeld wuerde dagegen jedes Bestands-JSON unlesbar machen.
    let opt_counter = |key: &str| -> Vec<i64> {
        match v.get(key).and_then(|x| x.as_array()) {
            Some(a) if a.len() == state.players.len() => {
                a.iter().map(|x| x.as_i64().unwrap_or(0)).collect()
            }
            _ => vec![0; state.players.len()],
        }
    };
    let lr_started_exact = opt_counter("long_rows_started_exact");
    let lr_completed_exact = opt_counter("long_rows_completed_exact");
    let lr_cleared_exact = opt_counter("long_rows_cleared_unplaceable_exact");

    for (i, p) in state.players.iter_mut().enumerate() {
        p.score_unclamped = score_unclamped_exact[i] as i32;
        p.total_floor_penalties = total_floor_penalties_exact[i] as i32;
        p.tiled_max_row = tiled_max_row_exact[i] as i32;
        p.floor_penalties_per_round = floor_penalties_per_round_exact[i].clone();
        p.dome_tiles_placed_this_round = dome_tiles_placed_this_round_exact[i] as u32;
        p.long_rows_started_total = lr_started_exact[i] as i32;
        p.long_rows_completed_total = lr_completed_exact[i] as i32;
        p.long_rows_cleared_unplaceable_total = lr_cleared_exact[i] as i32;
    }

    // Kernbeweis-Diagnose (PREREG_agent_encapsulation.md par.8e-Folge,
    // 2026-08-24): `seed_state_fixup` (self_play.rs, weiterhin fuer den
    // SEEDING-Pfad dort in Gebrauch) reparierte nur EINE Richtung der
    // `can_place_dome`-Bool-Naeherung (zu KLEIN bei bereits angefangenem
    // Kuppelzug) -- die empirisch gefundene GEGENRICHTUNG (Runde 5: die
    // Naeherung liefert IMMER `DOME_TILES_PER_ROUND`, auch wenn der echte
    // Wert nach dem Rundenwechsel-Reset 0 ist, s.o. `state_to_json_exact`-
    // Doku) blieb dadurch unentdeckt. `dome_tiles_placed_this_round_exact`
    // oben ersetzt BEIDE Naeherungsrichtungen durch den woertlichen Wert --
    // der Aufruf hier entfaellt ERSATZLOS (nicht mehr noetig, keine
    // Naeherung mehr uebrig, die er reparieren muesste).

    validate_exact_ranges(&state)?;
    Ok(state)
}

/// Bereichspruefung der Felder, die NUR der exact-Pfad setzt (Code-Review
/// 2026-10-02 Befund 16; die Basisfelder prueft `json_to_state` selbst). Die
/// Slot-Koordinaten zeigen in das 3x3-Kuppelraster (`DomeGrid::place_dome_tile`
/// prueft dort `< 3`, andere Leser indizieren direkt), Spielerindizes in
/// `players`, Platten-IDs in den Katalog.
fn validate_exact_ranges(state: &GameState) -> Result<(), String> {
    use crate::state::NUM_PLAYERS;
    let num_dome_designs = crate::dome::NUM_DOME_TILE_DESIGNS;
    let slot_ok = |r: usize, c: usize| r < 3 && c < 3;
    if state.first_player_next_round >= NUM_PLAYERS {
        return Err(format!(
            "json_to_state_exact: first_player_next_round_exact {} ausserhalb 0..{NUM_PLAYERS}",
            state.first_player_next_round
        ));
    }
    for (pi, p) in state.players.iter().enumerate() {
        if p.tiled_max_row < -1 || p.tiled_max_row >= p.pattern_lines.len() as i32 {
            return Err(format!("json_to_state_exact: tiled_max_row_exact[{pi}] = {} ausserhalb", p.tiled_max_row));
        }
        // Negativ im JSON wird beim `as u32` riesig und faellt hier ebenfalls heraus.
        if p.dome_tiles_placed_this_round > crate::board::MAX_DOME_SLOTS as u32 {
            return Err(format!(
                "json_to_state_exact: dome_tiles_placed_this_round_exact[{pi}] = {} ausserhalb",
                p.dome_tiles_placed_this_round
            ));
        }
    }
    if let Some(b) = state.dome_pool_known_blocks.iter().find(|b| b.returner >= NUM_PLAYERS) {
        return Err(format!("json_to_state_exact: dome_pool_known_blocks_exact.returner {} ausserhalb", b.returner));
    }
    match &state.pending_dome_choice {
        None => {}
        Some(PendingDomeChoice::FromDisplay { dome_tile_id, slot_row, slot_col }) => {
            if *dome_tile_id >= num_dome_designs || !slot_ok(*slot_row, *slot_col) {
                return Err(format!(
                    "json_to_state_exact: pending_dome_choice_exact ausserhalb (Platte {dome_tile_id}, Slot {slot_row}/{slot_col})"
                ));
            }
        }
        Some(PendingDomeChoice::FromDrawStack { chosen_id, slot_row, slot_col, .. }) => {
            if *chosen_id >= num_dome_designs || !slot_ok(*slot_row, *slot_col) {
                return Err(format!(
                    "json_to_state_exact: pending_dome_choice_exact ausserhalb (Platte {chosen_id}, Slot {slot_row}/{slot_col})"
                ));
            }
        }
    }
    // `factory_id` ist 1..=NUM_SMALL_FACTORIES (moves.rs `PendingMoonOrder`).
    if let Some(p) = &state.pending_moon_order {
        if p.factory_id < 1 || p.factory_id > crate::state::NUM_SMALL_FACTORIES {
            return Err(format!("json_to_state_exact: pending_moon_order_exact.factory_id {} ausserhalb", p.factory_id));
        }
    }
    if let Some(p) = &state.pending_return_order {
        if p.chosen_id >= num_dome_designs || !slot_ok(p.slot_row, p.slot_col) {
            return Err(format!(
                "json_to_state_exact: pending_return_order_exact ausserhalb (Platte {}, Slot {}/{})",
                p.chosen_id, p.slot_row, p.slot_col
            ));
        }
    }
    if let Some(pin) = &state.dome_dice_pin {
        let id = match pin.source {
            crate::moves::DomeDiceSource::Display { tile_id } => tile_id,
            crate::moves::DomeDiceSource::Stack { chosen_id } => chosen_id,
        };
        // Rotation in Grad, 0/90/180/270 (moves.rs `DomeDicePin`).
        if pin.player >= NUM_PLAYERS || id >= num_dome_designs || pin.rotation % 90 != 0 || pin.rotation >= 360 {
            return Err(format!(
                "json_to_state_exact: dome_dice_pin_exact ausserhalb (Spieler {}, Platte {id}, Rotation {})",
                pin.player, pin.rotation
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod json_to_state_exact_tests {
    use super::*;
    use crate::game::{drafting_actions, Game, TilingMove};
    use crate::state::NUM_ROUNDS;
    use rand::rngs::StdRng;
    use rand::RngExt as _;
    use rand::SeedableRng;

    fn names() -> [String; 2] {
        ["Alpha".into(), "Beta".into()]
    }

    /// Koordinator-Auftrag "warum faengt der alte Test die Verluste nicht":
    /// der BISHERIGE `assert_roundtrip_exact` verglich fuer ALLES ausser den
    /// vier Ordnungsfeldern nur JSON GEGEN JSON
    /// (`state_to_json_exact(rebuilt)` gegen `state_to_json_exact(state)`,
    /// ueber `diff_allowing_known_gaps`) -- NIE `state` direkt gegen
    /// `rebuilt`. Zwei Luecken folgen zwingend aus diesem Aufbau: (1) jedes
    /// `GameState`/`PlayerBoard`-Feld, das `state_to_json` gar nicht ausgibt
    /// (`total_floor_penalties`, `floor_penalties_per_round`,
    /// `start_dome_tile`, `tiling_done`, der UNGEFENSTERTE `log`), ist fuer
    /// BEIDE Seiten des JSON-Vergleichs unsichtbar -- ein Verlust dort kann
    /// dort PRINZIPIELL nie auffallen (der Vergleich ist mit sich selbst
    /// blind, nicht nur zufaellig). (2) jedes Feld, das `state_to_json` nur
    /// GROB/ABGELEITET ausgibt (`can_place_dome`-Bool statt der echten
    /// `dome_tiles_placed_this_round`-Zahl), bleibt unsichtbar, solange der
    /// grobe Wert zufaellig gleich bleibt. `diff_allowing_known_gaps`
    /// ueberspringt `first_player_next_round` zudem EXPLIZIT -- im
    /// dortigen Kommentar steht sogar schon, dass die Ableitung "nur
    /// NAEHERUNGSWEISE, nicht exakt" ist, aber die Ausnahme deckt JEDE
    /// Abweichung zu, nicht nur die dort ursprünglich gemeinten harmlosen.
    ///
    /// Fix: `diff_game_states` unten geht STATT dessen jedes Feld von
    /// `GameState` und `PlayerBoard` einzeln durch, direkt auf den beiden
    /// STRUCTS (nicht ueber eine erneute JSON-Serialisierung von `rebuilt`).
    /// Kein Debug-String-Diff (bei unterschiedlicher `log`-Laenge waere eine
    /// zeilenweise Diff falsch verschoben, siehe Roundtrip-Verlust unten).
    /// `GameState`/`PlayerBoard`/`Factory`/`LargeFactory`/`Bag`/`Tower`
    /// tragen im Bestand kein `PartialEq` -- hier bewusst NICHT nachgeruestet
    /// (Struct-Aenderung ausserhalb des exact-Pfad-Scopes), stattdessen Feld
    /// fuer Feld ueber die ohnehin vorhandenen `PartialEq`-Implementierungen
    /// der Blattwerte (TileColor/DomeTile/PatternLine/DomeGrid/...).
    fn diff_game_states(a: &GameState, b: &GameState, out: &mut Vec<String>) {
        if a.bag.tiles != b.bag.tiles {
            out.push(format!("bag.tiles: {:?} != {:?}", a.bag.tiles, b.bag.tiles));
        }
        if a.tower.tiles != b.tower.tiles {
            out.push(format!("tower.tiles: {:?} != {:?}", a.tower.tiles, b.tower.tiles));
        }
        if a.factories.len() != b.factories.len() {
            out.push(format!("factories.len: {} != {}", a.factories.len(), b.factories.len()));
        } else {
            for (i, (fa, fb)) in a.factories.iter().zip(&b.factories).enumerate() {
                if fa.factory_id != fb.factory_id {
                    out.push(format!("factories[{i}].factory_id: {} != {}", fa.factory_id, fb.factory_id));
                }
                if fa.sun_tiles != fb.sun_tiles {
                    out.push(format!("factories[{i}].sun_tiles: {:?} != {:?}", fa.sun_tiles, fb.sun_tiles));
                }
                if fa.moon_stacks != fb.moon_stacks {
                    out.push(format!("factories[{i}].moon_stacks: {:?} != {:?}", fa.moon_stacks, fb.moon_stacks));
                }
                if fa.bonus_chip != fb.bonus_chip {
                    out.push(format!("factories[{i}].bonus_chip: {:?} != {:?}", fa.bonus_chip, fb.bonus_chip));
                }
                if fa.bonus_chip_revealed != fb.bonus_chip_revealed {
                    out.push(format!(
                        "factories[{i}].bonus_chip_revealed: {} != {}",
                        fa.bonus_chip_revealed, fb.bonus_chip_revealed
                    ));
                }
            }
        }
        {
            let (fa, fb) = (&a.large_factory, &b.large_factory);
            if fa.sun_tiles != fb.sun_tiles {
                out.push(format!("large_factory.sun_tiles: {:?} != {:?}", fa.sun_tiles, fb.sun_tiles));
            }
            if fa.moon_pool != fb.moon_pool {
                out.push(format!("large_factory.moon_pool: {:?} != {:?}", fa.moon_pool, fb.moon_pool));
            }
            if fa.has_first_player_marker != fb.has_first_player_marker {
                out.push(format!(
                    "large_factory.has_first_player_marker: {} != {}",
                    fa.has_first_player_marker, fb.has_first_player_marker
                ));
            }
            if fa.monochrome_fallback != fb.monochrome_fallback {
                out.push(format!(
                    "large_factory.monochrome_fallback: {} != {}",
                    fa.monochrome_fallback, fb.monochrome_fallback
                ));
            }
        }
        if a.players.len() != b.players.len() {
            out.push(format!("players.len: {} != {}", a.players.len(), b.players.len()));
        } else {
            for (i, (pa, pb)) in a.players.iter().zip(&b.players).enumerate() {
                diff_player_board(i, pa, pb, out);
            }
        }
        if a.dome_tile_pool != b.dome_tile_pool {
            out.push(format!(
                "dome_tile_pool: {:?} != {:?}",
                a.dome_tile_pool.iter().map(|t| t.tile_id).collect::<Vec<_>>(),
                b.dome_tile_pool.iter().map(|t| t.tile_id).collect::<Vec<_>>()
            ));
        }
        if a.dome_pool_known_blocks != b.dome_pool_known_blocks {
            out.push(format!(
                "dome_pool_known_blocks: {:?} != {:?}",
                a.dome_pool_known_blocks, b.dome_pool_known_blocks
            ));
        }
        if a.dome_display != b.dome_display {
            out.push(format!(
                "dome_display: {:?} != {:?}",
                a.dome_display.iter().map(|t| t.tile_id).collect::<Vec<_>>(),
                b.dome_display.iter().map(|t| t.tile_id).collect::<Vec<_>>()
            ));
        }
        if a.bonus_chip_pool != b.bonus_chip_pool {
            out.push(format!(
                "bonus_chip_pool: {:?} != {:?}",
                a.bonus_chip_pool.iter().map(|c| c.chip_id).collect::<Vec<_>>(),
                b.bonus_chip_pool.iter().map(|c| c.chip_id).collect::<Vec<_>>()
            ));
        }
        if a.pending_stack_draw != b.pending_stack_draw {
            out.push(format!(
                "pending_stack_draw: {:?} != {:?}",
                a.pending_stack_draw.iter().map(|t| t.tile_id).collect::<Vec<_>>(),
                b.pending_stack_draw.iter().map(|t| t.tile_id).collect::<Vec<_>>()
            ));
        }
        // Weg A / R3 (2026-09-18): die beiden neuen anhaengigen Wahlen und das
        // Spieler-Tor gehoeren in denselben Strukturvergleich -- sonst waere ein
        // verlorener Zwischenzustand im Rundtrip wieder unsichtbar (genau die
        // Luecke aus par.8e).
        if a.pending_moon_order != b.pending_moon_order {
            out.push(format!(
                "pending_moon_order: {:?} != {:?}",
                a.pending_moon_order, b.pending_moon_order
            ));
        }
        if a.pending_return_order != b.pending_return_order {
            out.push(format!(
                "pending_return_order: {:?} != {:?}",
                a.pending_return_order, b.pending_return_order
            ));
        }
        if a.extended_action_nodes != b.extended_action_nodes {
            out.push(format!(
                "extended_action_nodes: {:?} != {:?}",
                a.extended_action_nodes, b.extended_action_nodes
            ));
        }
        // K2/K3: Tor, Aufhoeren-Flag und Herkunft der gezogenen Platten.
        if a.stack_stop_node != b.stack_stop_node {
            out.push(format!("stack_stop_node: {:?} != {:?}", a.stack_stop_node, b.stack_stop_node));
        }
        if a.stack_draw_stopped != b.stack_draw_stopped {
            out.push(format!("stack_draw_stopped: {} != {}", a.stack_draw_stopped, b.stack_draw_stopped));
        }
        if a.pending_stack_draw_known != b.pending_stack_draw_known {
            out.push(format!(
                "pending_stack_draw_known: {:?} != {:?}",
                a.pending_stack_draw_known, b.pending_stack_draw_known
            ));
        }
        if a.pending_dome_choice != b.pending_dome_choice {
            out.push(format!(
                "pending_dome_choice: {:?} != {:?}",
                a.pending_dome_choice, b.pending_dome_choice
            ));
        }
        if a.scoring_tile_ids != b.scoring_tile_ids {
            out.push(format!("scoring_tile_ids: {:?} != {:?}", a.scoring_tile_ids, b.scoring_tile_ids));
        }
        if a.round_number != b.round_number {
            out.push(format!("round_number: {} != {}", a.round_number, b.round_number));
        }
        if a.current_player != b.current_player {
            out.push(format!("current_player: {} != {}", a.current_player, b.current_player));
        }
        if a.first_player_next_round != b.first_player_next_round {
            out.push(format!(
                "first_player_next_round: {} != {}",
                a.first_player_next_round, b.first_player_next_round
            ));
        }
        if a.phase != b.phase {
            out.push(format!("phase: {:?} != {:?}", a.phase, b.phase));
        }
        if a.log != b.log {
            out.push(format!(
                "log: len {} != {} (a.first={:?} b.first={:?})",
                a.log.len(),
                b.log.len(),
                a.log.first(),
                b.log.first()
            ));
        }
        if a.tiling_done != b.tiling_done {
            out.push(format!("tiling_done: {:?} != {:?}", a.tiling_done, b.tiling_done));
        }
    }

    fn diff_player_board(i: usize, a: &PlayerBoard, b: &PlayerBoard, out: &mut Vec<String>) {
        if a.player_id != b.player_id {
            out.push(format!("players[{i}].player_id: {} != {}", a.player_id, b.player_id));
        }
        if a.name != b.name {
            out.push(format!("players[{i}].name: {:?} != {:?}", a.name, b.name));
        }
        if a.score != b.score {
            out.push(format!("players[{i}].score: {} != {}", a.score, b.score));
        }
        if a.score_unclamped != b.score_unclamped {
            out.push(format!("players[{i}].score_unclamped: {} != {}", a.score_unclamped, b.score_unclamped));
        }
        if a.pattern_lines != b.pattern_lines {
            out.push(format!("players[{i}].pattern_lines: {:?} != {:?}", a.pattern_lines, b.pattern_lines));
        }
        if a.dome_grid != b.dome_grid {
            out.push(format!("players[{i}].dome_grid differs"));
        }
        if a.broken_tiles != b.broken_tiles {
            out.push(format!("players[{i}].broken_tiles: {:?} != {:?}", a.broken_tiles, b.broken_tiles));
        }
        if a.bonus_chips != b.bonus_chips {
            out.push(format!("players[{i}].bonus_chips: {:?} != {:?}", a.bonus_chips, b.bonus_chips));
        }
        if a.spent_bonus_chips != b.spent_bonus_chips {
            out.push(format!(
                "players[{i}].spent_bonus_chips: {:?} != {:?}",
                a.spent_bonus_chips, b.spent_bonus_chips
            ));
        }
        if a.dome_tiles_placed_this_round != b.dome_tiles_placed_this_round {
            out.push(format!(
                "players[{i}].dome_tiles_placed_this_round: {} != {}",
                a.dome_tiles_placed_this_round, b.dome_tiles_placed_this_round
            ));
        }
        if a.tiled_max_row != b.tiled_max_row {
            out.push(format!("players[{i}].tiled_max_row: {} != {}", a.tiled_max_row, b.tiled_max_row));
        }
        if a.player_tokens_used != b.player_tokens_used {
            out.push(format!(
                "players[{i}].player_tokens_used: {} != {}",
                a.player_tokens_used, b.player_tokens_used
            ));
        }
        if a.holds_first_player_marker != b.holds_first_player_marker {
            out.push(format!(
                "players[{i}].holds_first_player_marker: {} != {}",
                a.holds_first_player_marker, b.holds_first_player_marker
            ));
        }
        if a.start_dome_tile != b.start_dome_tile {
            out.push(format!("players[{i}].start_dome_tile differs"));
        }
        if a.start_tile_pending != b.start_tile_pending {
            out.push(format!(
                "players[{i}].start_tile_pending: {} != {}",
                a.start_tile_pending, b.start_tile_pending
            ));
        }
        if a.bonus_chips_used_this_round != b.bonus_chips_used_this_round {
            out.push(format!(
                "players[{i}].bonus_chips_used_this_round: {} != {}",
                a.bonus_chips_used_this_round, b.bonus_chips_used_this_round
            ));
        }
        if a.total_floor_penalties != b.total_floor_penalties {
            out.push(format!(
                "players[{i}].total_floor_penalties: {} != {}",
                a.total_floor_penalties, b.total_floor_penalties
            ));
        }
        if a.floor_penalties_per_round != b.floor_penalties_per_round {
            out.push(format!(
                "players[{i}].floor_penalties_per_round: {:?} != {:?}",
                a.floor_penalties_per_round, b.floor_penalties_per_round
            ));
        }
        if (
            a.long_rows_started_total,
            a.long_rows_completed_total,
            a.long_rows_cleared_unplaceable_total,
        ) != (
            b.long_rows_started_total,
            b.long_rows_completed_total,
            b.long_rows_cleared_unplaceable_total,
        ) {
            out.push(format!(
                "players[{i}].long_rows (start/voll/geraeumt): {}/{}/{} != {}/{}/{}",
                a.long_rows_started_total,
                a.long_rows_completed_total,
                a.long_rows_cleared_unplaceable_total,
                b.long_rows_started_total,
                b.long_rows_completed_total,
                b.long_rows_cleared_unplaceable_total
            ));
        }
    }

    /// Roundtrip-Kern (par.8b, Bau-Vorgabe 4a): state → json_exact →
    /// json_to_state_exact muss FELDGLEICH sein -- inklusive der vier
    /// exakten Reihenfolgen (direkter Struct-Vergleich, nicht nur JSON-
    /// Vergleich, damit ein zufällig gleich aussehendes JSON keine Lücke
    /// verdeckt).
    fn assert_roundtrip_exact(state: &GameState, label: &str) {
        let json1 = state_to_json_exact(state, true);
        let rebuilt =
            json_to_state_exact(&json1).unwrap_or_else(|e| panic!("{label}: json_to_state_exact fehlgeschlagen: {e}"));

        assert_eq!(state.bag.tiles, rebuilt.bag.tiles, "{label}: bag.tiles weicht ab");
        assert_eq!(state.tower.tiles, rebuilt.tower.tiles, "{label}: tower.tiles weicht ab");
        assert_eq!(
            state.dome_tile_pool.iter().map(|t| t.tile_id).collect::<Vec<_>>(),
            rebuilt.dome_tile_pool.iter().map(|t| t.tile_id).collect::<Vec<_>>(),
            "{label}: dome_tile_pool-Reihenfolge weicht ab"
        );
        assert_eq!(
            state.bonus_chip_pool.iter().map(|c| c.chip_id).collect::<Vec<_>>(),
            rebuilt.bonus_chip_pool.iter().map(|c| c.chip_id).collect::<Vec<_>>(),
            "{label}: bonus_chip_pool-Reihenfolge weicht ab"
        );

        // ERSCHOEPFENDER direkter Strukturvergleich state vs rebuilt (s.o.
        // Doku-Block) -- das ist der eigentliche, neue Check dieses Auftrags.
        let mut struct_mismatches = Vec::new();
        diff_game_states(state, &rebuilt, &mut struct_mismatches);
        assert!(
            struct_mismatches.is_empty(),
            "{label}: erschoepfender Strukturvergleich (state vs rebuilt) weicht ab:\n{}",
            struct_mismatches.join("\n")
        );

        // Der Rest des Zustands bleibt an dieselben, bereits per
        // json_to_state_tests::diff_allowing_known_gaps dokumentierten
        // Lücken gebunden (estimated_score bei nicht-leeren bonus_chips,
        // first_player_next_round) -- hier über den bestehenden Vergleicher
        // der Schwesterngruppe geprüft (redundant zum Strukturvergleich oben,
        // aber bewusst stehen gelassen: prüft zusätzlich, dass eine erneute
        // JSON-Serialisierung von `rebuilt` stabil bleibt).
        let json2 = state_to_json_exact(&rebuilt, true);
        let mut mismatches = Vec::new();
        json_to_state_tests::diff_allowing_known_gaps(&json1, &json2, "", &mut mismatches);
        assert!(mismatches.is_empty(), "{label}: Roundtrip-JSON weicht ab:\n{}", mismatches.join("\n"));
    }

    #[test]
    fn roundtrip_exact_fresh_game_start_placement() {
        let mut rng = StdRng::seed_from_u64(31);
        let state = crate::state::setup_new_game(names(), 0, &mut rng);
        assert_roundtrip_exact(&state, "frischer Spielstart (start_placement)");
    }

    /// Audit-Befund 2026-12-19: ein Tiling-Zustand mit einem fertigen Spieler
    /// ueberlebt den Rundtrip; ohne fertigen Spieler bleibt das Feld weg
    /// (Bestand Byte fuer Byte).
    #[test]
    fn tiling_done_roundtrips_and_stays_absent_when_false() {
        let mut rng = StdRng::seed_from_u64(31);
        let mut state = crate::state::setup_new_game(names(), 0, &mut rng);
        assert!(state_to_json(&state, true).get("tiling_done").is_none());
        state.phase = Phase::Tiling;
        state.tiling_done = [true, false];
        let json = state_to_json_exact(&state, true);
        let back = json_to_state_exact(&json).expect("Tiling-Zustand laedt");
        assert_eq!(back.tiling_done, [true, false]);
    }

    /// Code-Review 2026-10-02 Befund 16, exact-Pfad: Spielerindex, Slot- und
    /// Platten-Indizes der nur hier gesetzten Felder werden geprueft (`Err`
    /// statt Panic); der unveraenderte Zustand laedt weiter.
    #[test]
    fn json_to_state_exact_rejects_out_of_range_values() {
        let mut rng = StdRng::seed_from_u64(31);
        let state = crate::state::setup_new_game(names(), 0, &mut rng);
        let json = state_to_json_exact(&state, true);
        json_to_state_exact(&json).expect("gueltiger Ausgangszustand laedt");
        let cases: Vec<(&str, &str, Value)> = vec![
            ("Startspieler 2", "first_player_next_round_exact", json!(2)),
            (
                "Slot 3",
                "pending_dome_choice_exact",
                json!({"kind": "from_display", "dome_tile_id": 0, "slot_row": 3, "slot_col": 0}),
            ),
            (
                "Platte 18",
                "pending_dome_choice_exact",
                json!({"kind": "from_draw_stack", "chosen_id": 18, "slot_row": 0, "slot_col": 0, "return_order": []}),
            ),
            (
                "Pin-Spieler 2",
                "dome_dice_pin_exact",
                json!({"player": 2, "source": {"display": 0}, "rotation": 0}),
            ),
            (
                "Pin-Rotation 45",
                "dome_dice_pin_exact",
                json!({"player": 0, "source": {"stack": 0}, "rotation": 45}),
            ),
            ("Mondfabrik 0", "pending_moon_order_exact", json!({"factory_id": 0, "remaining": [], "top_down": []})),
            ("Blockspieler 2", "dome_pool_known_blocks_exact", json!([{"len": 1, "returner": 2}])),
            ("tiled_max_row 9", "tiled_max_row_exact", json!([9, -1])),
            ("negativer Plattenzaehler", "dome_tiles_placed_this_round_exact", json!([-1, 0])),
        ];
        for (what, key, value) in cases {
            let mut j = json.clone();
            j[key] = value;
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| json_to_state_exact(&j).map(|_| ())));
            match res {
                Ok(Err(_)) => {}
                Ok(Ok(())) => panic!("{what}: haette abgewiesen werden muessen"),
                Err(_) => panic!("{what}: Panic statt Err"),
            }
        }
    }

    /// (c) JSON-Roundtrip MIT bekannten Rueckgabe-Bloecken
    /// (PREREG_dome_stack_information_sets.md par.7 Variante A): das neue Feld
    /// `dome_pool_known_blocks_exact` muss ueber die Referee-/Worker-Grenze
    /// kommen -- `diff_game_states` vergleicht es seit demselben Patch mit.
    #[test]
    fn roundtrip_exact_carries_dome_pool_known_blocks() {
        let mut rng = StdRng::seed_from_u64(77);
        let mut state = crate::state::setup_new_game(names(), 0, &mut rng);
        state.note_dome_pool_return(2, 0);
        state.note_dome_pool_return(1, 1);
        assert_roundtrip_exact(&state, "Kuppelstapel mit zwei bekannten Bloecken");

        let json = state_to_json_exact(&state, true);
        let rebuilt = json_to_state_exact(&json).expect("exact-Roundtrip");
        assert_eq!(rebuilt.dome_pool_known_blocks, state.dome_pool_known_blocks);

        // Tolerant: fehlt das Feld (exact-JSON einer aelteren Engine), bleibt
        // die Liste leer = Bestandsverhalten, kein harter Fehler.
        let mut json_old = json.clone();
        json_old.as_object_mut().unwrap().remove("dome_pool_known_blocks_exact");
        let rebuilt_old = json_to_state_exact(&json_old).expect("Alt-JSON muss weiter laden");
        assert!(rebuilt_old.dome_pool_known_blocks.is_empty());

        // `state_to_json` traegt die ROHE Grundwahrheit bewusst NICHT -- nur
        // die auf `current_player` verkuerzte Sicht (`dome_pool_view`, eigener
        // Test unten).
        let plain = state_to_json(&state, true);
        assert!(plain.get("dome_pool_known_blocks_exact").is_none());
        assert!(plain.get("dome_pool_known_blocks").is_none());
    }

    #[test]
    fn roundtrip_exact_random_walk_multi_round() {
        let seed = 3101u64;
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = Game::start(names(), 0, crate::scoring::sample_valid_scoring_ids(3, &mut rng), &mut rng);
        for pi in [1usize, 0usize] {
            let (tile_id, r, c, rot) = crate::self_play::choose_start_placement(&game.state, pi).unwrap();
            crate::game::apply_start_placement(&mut game.state, pi, tile_id, r, c, rot).unwrap();
        }
        let mut n_checked = 0usize;
        let mut n_pending_checked = 0usize;
        let mut steps = 0u32;
        const MAX_STEPS: u32 = 4000;
        while game.state.round_number < NUM_ROUNDS && steps < MAX_STEPS {
            steps += 1;
            match game.state.phase {
                Phase::Drafting => {
                    let actions = drafting_actions(&game.state);
                    if actions.is_empty() {
                        break;
                    }
                    let is_pending = game.state.pending_dome_choice.is_some()
                        || !game.state.pending_stack_draw.is_empty();
                    assert_roundtrip_exact(&game.state, &format!("random_walk Schritt {steps} (drafting)"));
                    n_checked += 1;
                    if is_pending {
                        n_pending_checked += 1;
                    }
                    let idx = rng.random_range(0..actions.len());
                    game.apply_drafting(&actions[idx]).unwrap_or_else(|e| {
                        panic!("random_walk Schritt {steps}: apply_drafting fehlgeschlagen: {e}")
                    });
                }
                Phase::Tiling => {
                    for pi in 0..2 {
                        loop {
                            let acts = game.valid_tiling_actions(pi);
                            let Some(a) = acts.first().copied() else { break };
                            game.apply_single_tiling(pi, &a).unwrap_or_else(|e| {
                                panic!("random_walk Tiling-Platzierung fehlgeschlagen: {e}")
                            });
                        }
                        game.apply_tiling(&TilingMove::EndTiling { player: pi }, &mut rng).unwrap_or_else(|e| {
                            panic!("random_walk EndTiling fehlgeschlagen: {e}")
                        });
                    }
                }
                _ => break,
            }
        }
        assert!(steps < MAX_STEPS, "random_walk: MAX_STEPS erreicht, vermutlich Endlos-Schleife");
        assert!(n_checked > 20, "erwartet viele geprüfte Drafting-Zustände, war {n_checked}");
        assert!(n_pending_checked > 0, "erwartet mind. 1 PendingDomeChoice-/Stapel-Zwischenzustand, war {n_pending_checked}");
    }

    /// Treibt eine Zufallspartie, bis `pending_dome_choice` genau die
    /// gewünschte Variante trägt (`want_from_draw_stack`: false =
    /// `FromDisplay`, true = `FromDrawStack`), dann `assert_roundtrip_exact`
    /// GENAU an dieser Stelle -- gezielter Test statt Zufallstreffer wie bei
    /// `roundtrip_exact_random_walk_multi_round` (par.8d, Bau-Vorgabe:
    /// "mindestens ein Test für den exact-Rundtrip des pending-
    /// Zwischenzustands").
    fn drive_until_pending_variant(seed: u64, want_from_draw_stack: bool) -> Option<Game> {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = Game::start(names(), 0, crate::scoring::sample_valid_scoring_ids(3, &mut rng), &mut rng);
        for pi in [1usize, 0usize] {
            let (tile_id, r, c, rot) = crate::self_play::choose_start_placement(&game.state, pi).unwrap();
            crate::game::apply_start_placement(&mut game.state, pi, tile_id, r, c, rot).unwrap();
        }
        let mut steps = 0u32;
        while game.state.round_number < NUM_ROUNDS && steps < 4000 {
            steps += 1;
            match game.state.phase {
                Phase::Drafting => {
                    let matches_wanted = matches!(
                        &game.state.pending_dome_choice,
                        Some(crate::moves::PendingDomeChoice::FromDrawStack { .. }) if want_from_draw_stack
                    ) || matches!(
                        &game.state.pending_dome_choice,
                        Some(crate::moves::PendingDomeChoice::FromDisplay { .. }) if !want_from_draw_stack
                    );
                    if matches_wanted {
                        return Some(game);
                    }
                    let actions = drafting_actions(&game.state);
                    if actions.is_empty() {
                        return None;
                    }
                    let idx = rng.random_range(0..actions.len());
                    if game.apply_drafting(&actions[idx]).is_err() {
                        return None;
                    }
                }
                Phase::Tiling => {
                    for pi in 0..2 {
                        loop {
                            let acts = game.valid_tiling_actions(pi);
                            let Some(a) = acts.first().copied() else { break };
                            if game.apply_single_tiling(pi, &a).is_err() {
                                return None;
                            }
                        }
                        if game.apply_tiling(&TilingMove::EndTiling { player: pi }, &mut rng).is_err() {
                            return None;
                        }
                    }
                }
                _ => return None,
            }
        }
        None
    }

    #[test]
    fn roundtrip_exact_pending_dome_choice_from_display() {
        let found = (1u64..60).find_map(|seed| drive_until_pending_variant(seed, false));
        let game = found.expect("kein Seed unter 1..60 erreichte einen FromDisplay-Zwischenzustand");
        assert!(matches!(
            game.state.pending_dome_choice,
            Some(crate::moves::PendingDomeChoice::FromDisplay { .. })
        ));
        assert_roundtrip_exact(&game.state, "pending_dome_choice = FromDisplay");
    }

    #[test]
    fn roundtrip_exact_pending_dome_choice_from_draw_stack() {
        let found = (1u64..60).find_map(|seed| drive_until_pending_variant(seed, true));
        let game = found.expect("kein Seed unter 1..60 erreichte einen FromDrawStack-Zwischenzustand");
        assert!(matches!(
            game.state.pending_dome_choice,
            Some(crate::moves::PendingDomeChoice::FromDrawStack { .. })
        ));
        assert_roundtrip_exact(&game.state, "pending_dome_choice = FromDrawStack");
    }

    /// Koordinator-Auftrag par.2: "baue einen ERSCHOEPFENDEN Roundtrip-Check
    /// auf ECHTEN Partie-Zustaenden" -- nicht nur EIN Random-Walk-Seed
    /// (`roundtrip_exact_random_walk_multi_round`), sondern viele echte,
    /// bis zum Spielende (Runde 5, `Phase::End`/Endwertung) durchgespielte
    /// Partien, JEDER Drafting-Entscheidungspunkt gegen `assert_roundtrip_exact`
    /// geprueft -- deckt insbesondere die selteneren Randfaelle ab, die ein
    /// einzelner Seed verfehlen kann (Bonuschips genommen -> `tiled_max_row`
    /// stehengeblieben, Strafleiste bespielt -> `floor_penalties_*`,
    /// monochromer Fallback der grossen Fabrik, Runde-5-Zustaende ohne
    /// Kuppelzuege, Startspielerwechsel mitten in einer Runde).
    #[test]
    fn roundtrip_exact_many_real_games() {
        let mut n_checked = 0usize;
        let mut n_pending_checked = 0usize;
        let mut n_reached_round5 = 0usize;
        for seed in 1u64..=80 {
            let mut rng = StdRng::seed_from_u64(seed.wrapping_mul(97).wrapping_add(1));
            let first_player = (seed % 2) as usize;
            let mut game =
                Game::start(names(), first_player, crate::scoring::sample_valid_scoring_ids(3, &mut rng), &mut rng);
            // Regelwerk: Nicht-Startspieler waehlt zuerst (siehe andere Tests
            // in diesem Modul) -- hier variiert `first_player` mit dem Seed,
            // also die Reihenfolge explizit danach ausrichten statt der
            // festen `[1, 0]`-Reihenfolge der Schwester-Tests (dort immer
            // first_player=0).
            for pi in [1 - first_player, first_player] {
                let (tile_id, r, c, rot) = crate::self_play::choose_start_placement(&game.state, pi).unwrap();
                crate::game::apply_start_placement(&mut game.state, pi, tile_id, r, c, rot).unwrap();
            }
            let mut steps = 0u32;
            const MAX_STEPS: u32 = 4000;
            while game.state.round_number <= NUM_ROUNDS && steps < MAX_STEPS {
                steps += 1;
                match game.state.phase {
                    Phase::Drafting => {
                        let actions = drafting_actions(&game.state);
                        if actions.is_empty() {
                            break;
                        }
                        let is_pending = game.state.pending_dome_choice.is_some()
                            || !game.state.pending_stack_draw.is_empty();
                        assert_roundtrip_exact(&game.state, &format!("many_real_games seed={seed} Schritt {steps} (drafting)"));
                        n_checked += 1;
                        if is_pending {
                            n_pending_checked += 1;
                        }
                        if game.state.round_number >= NUM_ROUNDS {
                            n_reached_round5 += 1;
                        }
                        let idx = rng.random_range(0..actions.len());
                        if game.apply_drafting(&actions[idx]).is_err() {
                            break;
                        }
                    }
                    Phase::Tiling => {
                        for pi in 0..2 {
                            loop {
                                let acts = game.valid_tiling_actions(pi);
                                let Some(a) = acts.first().copied() else { break };
                                if game.apply_single_tiling(pi, &a).is_err() {
                                    break;
                                }
                            }
                            if game.apply_tiling(&TilingMove::EndTiling { player: pi }, &mut rng).is_err() {
                                break;
                            }
                        }
                    }
                    Phase::End => {
                        let _ = game.apply_end_scoring();
                        break;
                    }
                    _ => break,
                }
            }
            assert!(steps < MAX_STEPS, "many_real_games seed={seed}: MAX_STEPS erreicht, vermutlich Endlos-Schleife");
        }
        assert!(n_checked > 500, "erwartet viele geprüfte Drafting-Zustände über 40 Partien, war {n_checked}");
        assert!(n_pending_checked > 10, "erwartet viele PendingDomeChoice-/Stapel-Zwischenzustände, war {n_pending_checked}");
        assert!(n_reached_round5 > 5, "erwartet, dass mehrere der 40 Partien Runde 5 erreichen, war {n_reached_round5}");
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Wertungsplatten-Diagnose (2026-07-26): end_scoring_from_state
// ═══════════════════════════════════════════════════════════════════════════

/// Endwertungs-Details je Spieler für einen extern gespeicherten Zustand
/// (z.B. ein Self-Play-Record `state`-Feld) -- reine additive Lesefunktion
/// für die Wertungsplatten-Diagnose (Nutzer-Verdacht "die KI ignoriert die
/// Wertungsplatten"), berührt keine bestehende Suche/Produktion. Baut per
/// [`json_to_state`] einen `GameState` und ruft für JEDEN Spieler
/// [`crate::scoring::calculate_end_scoring`] mit den übergebenen `tile_ids`
/// auf.
///
/// WICHTIG: `calculate_end_scoring` liest AUSSCHLIESSLICH
/// `PlayerBoard::dome_grid` (siehe scoring.rs: `build_grid`/`collect_spaces`
/// laufen nur über `dome_grid.dome_slots`, nie über Beutel/Turm/Stapel/Phase/
/// etc.). `dome_grid` wird von `dome_grid_from_json` Space-für-Space EXAKT
/// rekonstruiert -- keine der drei oben dokumentierten Näherungskategorien
/// (verdeckte Information, abgeleitete Felder, Wurzel-Legalitäts-Näherungen)
/// betrifft dieses Feld. Das Ergebnis ist also, anders als z.B.
/// `estimated_score`, für JEDEN validen `state_json`-Zustand EXAKT (siehe
/// Test `end_scoring_from_state_is_exact_after_roundtrip` unten) --
/// unabhängig vom übergebenen `rng`, der nur die hier irrelevante Neumischung
/// von bag/tower/dome_tile_pool/bonus_chip_pool treibt.
pub fn end_scoring_from_state<R: Rng + ?Sized>(
    state_json: &Value,
    tile_ids: &[usize],
    rng: &mut R,
) -> Result<Value, String> {
    let state = json_to_state(state_json, rng)?;
    let mut per_player = Map::new();
    for (pi, player) in state.players.iter().enumerate() {
        let res = crate::scoring::calculate_end_scoring(player, tile_ids);
        let details: Vec<Value> = res
            .details
            .iter()
            .map(|d| {
                json!({
                    "id": d.id,
                    "name": d.name,
                    "emoji": d.emoji,
                    "desc": d.description,
                    "score": d.score,
                })
            })
            .collect();
        per_player.insert(
            format!("player_{pi}"),
            json!({ "details": details, "total": res.total }),
        );
    }
    Ok(Value::Object(per_player))
}

#[cfg(test)]
mod end_scoring_from_state_tests {
    use super::*;
    use crate::game::{drafting_actions, Game, TilingMove};
    use crate::scoring::calculate_end_scoring;
    use crate::state::NUM_ROUNDS;
    use rand::rngs::StdRng;
    use rand::RngExt as _;
    use rand::SeedableRng;

    fn names() -> [String; 2] {
        ["Alpha".into(), "Beta".into()]
    }

    /// Treibt ein Zufalls-Spiel bis Runde 5 / Phase::Drafting (wie
    /// `json_to_state_tests::roundtrip_reaches_round5_state`), gibt `None`
    /// zurück, falls dieser Seed das nicht schafft.
    fn drive_to_round5(seed: u64) -> Option<Game> {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = Game::start(names(), 0, crate::scoring::sample_valid_scoring_ids(3, &mut rng), &mut rng);
        for pi in [1usize, 0usize] {
            let (tile_id, r, c, rot) = crate::self_play::choose_start_placement(&game.state, pi).unwrap();
            crate::game::apply_start_placement(&mut game.state, pi, tile_id, r, c, rot).unwrap();
        }
        let mut steps = 0u32;
        while game.state.round_number < NUM_ROUNDS && steps < 4000 {
            steps += 1;
            match game.state.phase {
                Phase::Drafting => {
                    let actions = drafting_actions(&game.state);
                    if actions.is_empty() {
                        break;
                    }
                    let idx = rng.random_range(0..actions.len());
                    if game.apply_drafting(&actions[idx]).is_err() {
                        break;
                    }
                }
                Phase::Tiling => {
                    for pi in 0..2 {
                        loop {
                            let acts = game.valid_tiling_actions(pi);
                            let Some(a) = acts.first().copied() else { break };
                            if game.apply_single_tiling(pi, &a).is_err() {
                                break;
                            }
                        }
                        let _ = game.apply_tiling(&TilingMove::EndTiling { player: pi }, &mut rng);
                    }
                }
                _ => break,
            }
        }
        if game.state.round_number >= NUM_ROUNDS && game.state.phase == Phase::Drafting {
            Some(game)
        } else {
            None
        }
    }

    /// Kern-Nachweis: `end_scoring_from_state` auf dem serialisierten Zustand
    /// muss für JEDEN Spieler EXAKT dieselben Details/Total liefern wie
    /// `calculate_end_scoring` direkt auf dem ORIGINAL-`PlayerBoard` (vor
    /// jeder JSON-Serialisierung) -- das ist der Beweis, dass die
    /// Rekonstruktion für die Wertungsplatten-Diagnose verlustfrei ist.
    #[test]
    fn end_scoring_from_state_is_exact_after_roundtrip() {
        for seed in [3u64, 4, 5, 6, 7, 8, 9, 10] {
            let Some(game) = drive_to_round5(seed) else { continue };
            let tile_ids = game.state.scoring_tile_ids.clone();
            let json1 = state_to_json(&game.state, true);
            let mut rng2 = StdRng::seed_from_u64(seed.wrapping_add(777));
            let got = end_scoring_from_state(&json1, &tile_ids, &mut rng2)
                .unwrap_or_else(|e| panic!("seed {seed}: end_scoring_from_state fehlgeschlagen: {e}"));

            for pi in 0..2 {
                let expected = calculate_end_scoring(&game.state.players[pi], &tile_ids);
                let key = format!("player_{pi}");
                let entry = &got[&key];
                assert_eq!(
                    entry["total"].as_i64().unwrap() as i32,
                    expected.total,
                    "seed {seed} player {pi}: total weicht ab"
                );
                let details = entry["details"].as_array().unwrap();
                assert_eq!(details.len(), expected.details.len(), "seed {seed} player {pi}: Detail-Anzahl");
                // Summe der Details == total (Additivität der Endwertung).
                let sum: i64 = details.iter().map(|d| d["score"].as_i64().unwrap()).sum();
                assert_eq!(sum, expected.total as i64, "seed {seed} player {pi}: Summe der Details != total");
                for (d, e) in details.iter().zip(expected.details.iter()) {
                    assert_eq!(d["id"].as_u64().unwrap() as usize, e.id);
                    assert_eq!(d["score"].as_i64().unwrap() as i32, e.score, "seed {seed} player {pi} tile {}", e.id);
                }
            }
            return; // ein erreichter Runde-5-Zustand reicht für den Nachweis.
        }
        panic!("keiner der Test-Seeds erreichte Runde 5 -- Testaufbau prüfen");
    }

    /// Robustheit: funktioniert auch für einen frischen Spielstart (Runde 1,
    /// leeres Brett) -- alle additiven Platten liefern 0, keine der
    /// "alles-oder-nichts"-Platten greift, kein Panic bei leeren Slots.
    #[test]
    fn end_scoring_from_state_empty_board_all_zero() {
        let mut rng = StdRng::seed_from_u64(42);
        let state = crate::state::setup_new_game(names(), 0, &mut rng);
        let json1 = state_to_json(&state, true);
        let mut rng2 = StdRng::seed_from_u64(43);
        let got = end_scoring_from_state(&json1, &[0, 1, 2, 3, 4, 5, 6, 7], &mut rng2).unwrap();
        for pi in 0..2 {
            let key = format!("player_{pi}");
            let total = got[&key]["total"].as_i64().unwrap();
            // Startbrett: alles leer -- alle additiven/Alles-oder-nichts-Platten
            // liefern 0, NUR "leere Spezialfelder" (id 6) könnte theoretisch
            // negativ sein, aber ein frisches Brett hat noch keine gelegten
            // Kuppelplatten -> auch dort 0 Spezialfelder vorhanden.
            assert_eq!(total, 0, "player {pi}: frisches Brett sollte 0 Punkte ergeben");
        }
    }
}

#[cfg(test)]
mod json_to_state_tests {
    use super::*;
    use crate::game::{drafting_actions, Game, TilingMove};
    use crate::state::{setup_new_game, NUM_ROUNDS};
    use rand::rngs::StdRng;
    use rand::RngExt as _;
    use rand::SeedableRng;

    fn names() -> [String; 2] {
        ["Alpha".into(), "Beta".into()]
    }

    /// Rekursiver Strukturvergleich, der GENAU EINE dokumentierte, geprüfte
    /// Lücke toleriert: `players[i].estimated_score` darf abweichen, aber
    /// AUSSCHLIESSLICH wenn `players[i].bonus_chips` nicht leer ist -- das ist
    /// exakt die `tiled_max_row`-Ausnahme aus dem `json_to_state`-Doku-
    /// Kommentar (Kategorie 3): `tiling_solver::chippable_rows` liest den
    /// nicht-serialisierten, potenziell aus der letzten Tiling-Phase stehen
    /// gebliebenen `tiled_max_row`-Wert NUR, wenn der Spieler einen nicht
    /// verbrauchten Bonuschip hält (sonst früher Return, siehe dortiger
    /// Kommentar). JEDE andere Abweichung bleibt ein harter Fehler.
    pub(super) fn diff_allowing_known_gaps(a: &Value, b: &Value, path: &str, mismatches: &mut Vec<String>) {
        match (a, b) {
            (Value::Object(oa), Value::Object(ob)) => {
                let is_player_obj = oa.contains_key("estimated_score") && oa.contains_key("bonus_chips");
                let bonus_chips_nonempty = is_player_obj
                    && oa.get("bonus_chips").and_then(|v| v.as_array()).map(|a| !a.is_empty()).unwrap_or(false);
                // Wurzelobjekt des EXAKTEN Schemas? Dann stellt
                // `json_to_state_exact` den Wissensstand woertlich wieder her
                // und `dome_pool_view` MUSS uebereinstimmen -- keine Ausnahme.
                let is_exact_root = oa.contains_key("dome_pool_known_blocks_exact")
                    || ob.contains_key("dome_pool_known_blocks_exact");
                let mut keys: Vec<&String> = oa.keys().chain(ob.keys()).collect();
                keys.sort();
                keys.dedup();
                for k in keys {
                    if is_player_obj && k == "estimated_score" && bonus_chips_nonempty {
                        continue; // dokumentierte Ausnahme, s.o.
                    }
                    if k == "hidden_bonus_chip_kinds" && !is_exact_root {
                        // Teil e, dokumentierte Ausnahme (Kategorie 1): die
                        // Basisrekonstruktion `json_to_state` wuerfelt den
                        // Chip-Vorrat aus allen NICHT SICHTBAREN Chips neu und
                        // liest dieses Feld (noch) nicht; der Zaehler des
                        // Nachbaus ist also ein Zufallsstand. Der exakte Pfad
                        // stellt den Vorrat woertlich her und prueft streng.
                        continue;
                    }
                    if k == "dome_pool_view" && !is_exact_root {
                        // Dokumentierte Ausnahme (Kategorie 1): `json_to_state`
                        // baut den verdeckten Stapel aus der blossen
                        // `dome_pool_mask` neu und wuerfelt seine Reihenfolge
                        // neu aus -- eine Blockgrenze aus dem alten Zustand
                        // haette danach keine Bedeutung mehr, also bleibt
                        // `dome_pool_known_blocks` dort ABSICHTLICH leer
                        // (Begruendung in voller Laenge bei `json_to_state`).
                        // Die daraus abgeleitete Sicht weicht damit
                        // zwangslaeufig ab. Der exact-Pfad prueft den
                        // Wissensstand statt dessen direkt auf den Structs
                        // (`diff_game_states`, Feld `dome_pool_known_blocks`).
                        continue;
                    }
                    if k == "first_player_next_round" {
                        // Dokumentierte Ausnahme (Kategorie 2, aber nur
                        // NAEHERUNGSWEISE ableitbar, nicht exakt wie der
                        // Doku-Kommentar bei json_to_state suggeriert):
                        // `json_to_state` leitet dieses Feld aus
                        // `players[].holds_first_player_marker` ab, faellt
                        // aber auf `current_player` zurueck, sobald NIEMAND
                        // die Marke aktuell haelt (z.B. Rundenbeginn, bevor
                        // sie gezogen wurde) -- das muss nicht mit dem
                        // tatsaechlich getrackten Live-Feld uebereinstimmen.
                        // Ohne Einfluss auf Task #89 (Oracle/Suche liest
                        // dieses Feld nirgends), nur `determine_winner`
                        // (self_play.rs, ausschliesslich auf ECHTEN,
                        // beendeten Live-Spielen aufgerufen, nie auf einem
                        // json_to_state-Rekonstrukt) und das Endergebnis-
                        // Modal im Frontend (server.py::state_to_json auf
                        // dem LIVE-GameState, ebenfalls kein Roundtrip)
                        // nutzen es wirklich.
                        continue;
                    }
                    let sub_path = format!("{path}/{k}");
                    match (oa.get(k), ob.get(k)) {
                        (Some(va), Some(vb)) => diff_allowing_known_gaps(va, vb, &sub_path, mismatches),
                        _ => mismatches.push(format!("{sub_path}: Feld fehlt auf einer Seite")),
                    }
                }
            }
            (Value::Array(la), Value::Array(lb)) => {
                if la.len() != lb.len() {
                    mismatches.push(format!("{path}: Array-Länge {} vs {}", la.len(), lb.len()));
                } else {
                    for (i, (x, y)) in la.iter().zip(lb.iter()).enumerate() {
                        diff_allowing_known_gaps(x, y, &format!("{path}[{i}]"), mismatches);
                    }
                }
            }
            _ => {
                if a != b {
                    mismatches.push(format!("{path}: {a} != {b}"));
                }
            }
        }
    }

    /// Roundtrip-Kern: state → json1 → json_to_state → json2, strukturell
    /// gleich (ordnungsunabhängig) bis auf die EINE dokumentierte, geprüfte
    /// Ausnahme oben. Ein eigener RNG-Seed je Aufruf reicht, da die neu
    /// gemischten verdeckten Sammlungen (Kategorie 1 im `json_to_state`-Doku-
    /// Kommentar) laut Analyse KEIN einziges state_to_json-Feld beeinflussen
    /// außer `dome_stack_top_type` (dafür explizit korrigiert).
    fn assert_roundtrip_stable(state: &GameState, seed: u64, label: &str) {
        let json1 = state_to_json(state, true);
        let mut rng = StdRng::seed_from_u64(seed);
        let mut rebuilt = json_to_state(&json1, &mut rng)
            .unwrap_or_else(|e| panic!("{label}: json_to_state fehlgeschlagen: {e}"));
        // F3: die schwebende Zwischenstufe kommt ueber das additive Feld
        // `pending_stage` zurueck (`apply_record_pending_stage`), genau so,
        // wie ein Encoder sie aus einem Record liest.
        apply_record_pending_stage(&mut rebuilt, &json1)
            .unwrap_or_else(|e| panic!("{label}: pending_stage nicht lesbar: {e}"));
        let json2 = state_to_json(&rebuilt, true);
        let mut mismatches = Vec::new();
        diff_allowing_known_gaps(&json1, &json2, "", &mut mismatches);
        assert!(
            mismatches.is_empty(),
            "{label}: Roundtrip-JSON weicht ab (Zustand: round={}, phase={}, pending_dome_choice={}, pending_stack_draw_len={}):\n{}",
            state.round_number,
            state.phase.as_str(),
            state.pending_dome_choice.is_some(),
            state.pending_stack_draw.len(),
            mismatches.join("\n"),
        );
    }

    #[test]
    fn roundtrip_fresh_game_start_placement() {
        let mut rng = StdRng::seed_from_u64(1);
        let state = setup_new_game(names(), 0, &mut rng);
        assert_roundtrip_stable(&state, 999, "frischer Spielstart (start_placement)");
    }

    #[test]
    fn roundtrip_after_start_tiles_placed() {
        let mut rng = StdRng::seed_from_u64(2);
        let mut game = Game::start(names(), 0, crate::scoring::sample_valid_scoring_ids(3, &mut rng), &mut rng);
        for pi in [1usize, 0usize] {
            // Regelwerk: Nicht-Startspieler (hier Spieler 1, da first_player=0) waehlt zuerst.
            let (tile_id, r, c, rot) = crate::self_play::choose_start_placement(&game.state, pi).unwrap();
            crate::game::apply_start_placement(&mut game.state, pi, tile_id, r, c, rot).unwrap();
        }
        assert_roundtrip_stable(&game.state, 1000, "nach Startkuppel-Platzierung (drafting, Runde 1)");
    }

    /// Kompletter Self-Play-Walk über mehrere Runden (zufällige legale Züge,
    /// KEINE MCTS-Maschinerie nötig) -- prüft den Roundtrip an JEDEM
    /// Drafting-Entscheidungspunkt, also explizit auch mitten in
    /// PendingDomeChoice- (Rotationswahl) und Stapel-Zug-Situationen
    /// (`pending_stack_draw` nicht leer), wie vom Auftrag verlangt. Tiling-
    /// Phase-Zustände werden ebenfalls durchlaufen (Runden-Fortschritt), aber
    /// NICHT auf Roundtrip geprüft -- s.o. Doku-Kommentar (`tiled_max_row`-
    /// Ausnahme betrifft dort potenziell `estimated_score`, irrelevant für
    /// den Drafting-only Sucheinstieg).
    fn random_walk(seed: u64) -> (usize, usize) {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = Game::start(names(), 0, crate::scoring::sample_valid_scoring_ids(3, &mut rng), &mut rng);
        for pi in [1usize, 0usize] {
            // Regelwerk: Nicht-Startspieler (hier Spieler 1, da first_player=0) waehlt zuerst.
            let (tile_id, r, c, rot) = crate::self_play::choose_start_placement(&game.state, pi).unwrap();
            crate::game::apply_start_placement(&mut game.state, pi, tile_id, r, c, rot).unwrap();
        }

        let mut n_drafting_checked = 0usize;
        let mut n_pending_situations_checked = 0usize;
        let mut steps = 0u32;
        const MAX_STEPS: u32 = 4000;

        while game.state.round_number < NUM_ROUNDS && steps < MAX_STEPS {
            steps += 1;
            match game.state.phase {
                Phase::Drafting => {
                    let actions = drafting_actions(&game.state);
                    if actions.is_empty() {
                        break;
                    }
                    let is_pending = game.state.pending_dome_choice.is_some()
                        || !game.state.pending_stack_draw.is_empty();
                    assert_roundtrip_stable(
                        &game.state,
                        seed.wrapping_mul(1000).wrapping_add(steps as u64),
                        &format!("random_walk(seed={seed}) Schritt {steps} (drafting)"),
                    );
                    n_drafting_checked += 1;
                    if is_pending {
                        n_pending_situations_checked += 1;
                    }
                    let idx = rng.random_range(0..actions.len());
                    game.apply_drafting(&actions[idx]).unwrap_or_else(|e| {
                        panic!("random_walk(seed={seed}) Schritt {steps}: apply_drafting fehlgeschlagen: {e}")
                    });
                }
                Phase::Tiling => {
                    for pi in 0..2 {
                        loop {
                            let acts = game.valid_tiling_actions(pi);
                            let Some(a) = acts.first().copied() else { break };
                            game.apply_single_tiling(pi, &a).unwrap_or_else(|e| {
                                panic!("random_walk(seed={seed}) Tiling-Platzierung fehlgeschlagen: {e}")
                            });
                        }
                        game.apply_tiling(&TilingMove::EndTiling { player: pi }, &mut rng).unwrap_or_else(|e| {
                            panic!("random_walk(seed={seed}) EndTiling fehlgeschlagen: {e}")
                        });
                    }
                }
                _ => break,
            }
        }
        assert!(steps < MAX_STEPS, "random_walk(seed={seed}): MAX_STEPS erreicht, vermutlich Endlos-Schleife");
        (n_drafting_checked, n_pending_situations_checked)
    }

    #[test]
    fn roundtrip_random_walk_multi_round_seed_a() {
        let (checked, pending) = random_walk(11);
        assert!(checked > 20, "erwartet viele geprüfte Drafting-Zustände, war {checked}");
        assert!(pending > 0, "erwartet mind. 1 PendingDomeChoice-/Stapel-Zwischenzustand, war {pending}");
    }

    #[test]
    fn roundtrip_random_walk_multi_round_seed_b() {
        let (checked, pending) = random_walk(2027);
        assert!(checked > 20, "erwartet viele geprüfte Drafting-Zustände, war {checked}");
        assert!(pending > 0, "erwartet mind. 1 PendingDomeChoice-/Stapel-Zwischenzustand, war {pending}");
    }

    #[test]
    fn roundtrip_random_walk_multi_round_seed_c() {
        let (checked, pending) = random_walk(555);
        assert!(checked > 20, "erwartet viele geprüfte Drafting-Zustände, war {checked}");
        assert!(pending > 0, "erwartet mind. 1 PendingDomeChoice-/Stapel-Zwischenzustand, war {pending}");
    }

    /// json_to_state muss auf einem strukturell VÖLLIG anderen Zustand
    /// (Runde 5: keine Kuppelplatten-Züge mehr, andere Kandidatenmenge) auch
    /// roundtrip-stabil bleiben.
    #[test]
    fn roundtrip_reaches_round5_state() {
        // Mehrere Seeds probieren, bis ein Walk tatsächlich Runde 5 erreicht
        // (manche enden vorher am MAX_STEPS-Deckel bei Pech mit sehr langen
        // Stapel-Zug-Ketten) -- hartes Scheitern nur, wenn KEINER der
        // Versuche Runde 5 erreicht.
        for seed in [3, 4, 5, 6, 7, 8, 9, 10] {
            let mut rng = StdRng::seed_from_u64(seed);
            let mut game =
                Game::start(names(), 0, crate::scoring::sample_valid_scoring_ids(3, &mut rng), &mut rng);
            for pi in [1usize, 0usize] {
                // Regelwerk: Nicht-Startspieler (hier Spieler 1, da first_player=0) waehlt zuerst.
                let (tile_id, r, c, rot) = crate::self_play::choose_start_placement(&game.state, pi).unwrap();
                crate::game::apply_start_placement(&mut game.state, pi, tile_id, r, c, rot).unwrap();
            }
            let mut steps = 0u32;
            while game.state.round_number < NUM_ROUNDS && steps < 4000 {
                steps += 1;
                match game.state.phase {
                    Phase::Drafting => {
                        let actions = drafting_actions(&game.state);
                        if actions.is_empty() {
                            break;
                        }
                        let idx = rng.random_range(0..actions.len());
                        if game.apply_drafting(&actions[idx]).is_err() {
                            break;
                        }
                    }
                    Phase::Tiling => {
                        for pi in 0..2 {
                            loop {
                                let acts = game.valid_tiling_actions(pi);
                                let Some(a) = acts.first().copied() else { break };
                                if game.apply_single_tiling(pi, &a).is_err() {
                                    break;
                                }
                            }
                            let _ = game.apply_tiling(&TilingMove::EndTiling { player: pi }, &mut rng);
                        }
                    }
                    _ => break,
                }
            }
            if game.state.round_number >= NUM_ROUNDS && game.state.phase == Phase::Drafting {
                assert_roundtrip_stable(&game.state, seed.wrapping_add(500), &format!("Runde 5 (seed={seed})"));
                return;
            }
        }
        panic!("keiner der Test-Seeds erreichte Runde 5 in Phase::Drafting -- Testaufbau prüfen");
    }

    /// Code-Review 2026-09-26 Befund 17: `json_to_state` liest
    /// `first_player_next_round`, wenn das Feld da ist -- auch in der Lage, in
    /// der die alte Ableitung falsch war (niemand haelt die Marke, der
    /// Vorrunden-Halter ist NICHT `current_player`). Alt-JSONs ohne das Feld
    /// laufen weiter ueber die Ableitung; ein Wert ausserhalb 0/1 ist ein
    /// Fehler statt eines spaeteren Index-Panics.
    #[test]
    fn json_to_state_reads_first_player_next_round_when_present() {
        let mut rng = StdRng::seed_from_u64(31);
        let mut state = setup_new_game(names(), 0, &mut rng);
        for p in state.players.iter_mut() {
            p.start_tile_pending = false;
            p.holds_first_player_marker = false;
        }
        state.current_player = 0;
        state.first_player_next_round = 1;
        let json = state_to_json(&state, true);
        assert_eq!(json["first_player_next_round"], serde_json::json!(1), "Testvoraussetzung");

        let rebuilt = json_to_state(&json, &mut StdRng::seed_from_u64(1)).expect("Rekonstruktion");
        assert_eq!(rebuilt.first_player_next_round, 1, "Feld woertlich, nicht current_player");

        // Alt-JSON ohne das Feld: Bestandsableitung (niemand haelt die Marke
        // -> current_player).
        let mut old = json.clone();
        old.as_object_mut().unwrap().remove("first_player_next_round");
        let rebuilt_old = json_to_state(&old, &mut StdRng::seed_from_u64(1)).expect("Alt-JSON");
        assert_eq!(rebuilt_old.first_player_next_round, 0);

        // Ungueltige Werte: Fehler, kein Panic.
        for bad in [serde_json::json!(2), serde_json::json!(-1), serde_json::json!("eins")] {
            let mut j = json.clone();
            j["first_player_next_round"] = bad.clone();
            assert!(json_to_state(&j, &mut StdRng::seed_from_u64(1)).is_err(), "{bad} muss abgewiesen werden");
        }
    }

    /// Code-Review 2026-10-02 Befund 16: `json_to_state` weist Zustaende mit
    /// Werten ausserhalb der Bereiche ab, mit denen spaeter indiziert oder
    /// allokiert wird -- als `Err`, nicht als Panic oder Speicherlauf. Der
    /// unveraenderte Ausgangszustand laedt weiter (Gegenprobe).
    #[test]
    fn json_to_state_rejects_out_of_range_values() {
        let mut rng = StdRng::seed_from_u64(77);
        let mut state = setup_new_game(names(), 0, &mut rng);
        for p in state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        let json = state_to_json(&state, true);
        json_to_state(&json, &mut StdRng::seed_from_u64(1)).expect("gueltiger Ausgangszustand laedt");
        let red = serde_json::json!(TileColor::NORMAL[0].value());

        type Mutation = Box<dyn Fn(&mut Value)>;
        let cases: Vec<(&str, Mutation)> = vec![
            ("current_player 2", Box::new(|j| j["current_player"] = serde_json::json!(2))),
            ("round 0", Box::new(|j| j["round"] = serde_json::json!(0))),
            ("round 6", Box::new(|j| j["round"] = serde_json::json!(6))),
            ("ein Spieler zu wenig", Box::new(|j| {
                j["players"].as_array_mut().unwrap().pop();
            })),
            ("drei Spieler", Box::new(|j| {
                let p = j["players"][0].clone();
                j["players"].as_array_mut().unwrap().push(p);
            })),
            ("Spieler-ID 5", Box::new(|j| j["players"][1]["id"] = serde_json::json!(5))),
            ("fuenf Musterreihen", Box::new(|j| {
                j["players"][0]["pattern_lines"].as_array_mut().unwrap().pop();
            })),
            ("Musterreihen-Index verschoben", Box::new(|j| {
                j["players"][0]["pattern_lines"][2]["index"] = serde_json::json!(7)
            })),
            ("tiles > capacity", {
                let red = red.clone();
                Box::new(move |j| {
                    j["players"][0]["pattern_lines"][0]["tiles"] = serde_json::json!([red.clone(), red.clone()]);
                    j["players"][0]["pattern_lines"][0]["color"] = red.clone();
                })
            }),
            ("phantom_count > tiles", Box::new(|j| {
                j["players"][0]["pattern_lines"][3]["phantom_count"] = serde_json::json!(2)
            })),
            ("Strafleiste 5 Steine", {
                let red = red.clone();
                Box::new(move |j| j["players"][0]["floor"] = serde_json::json!(vec![red.clone(); 5]))
            }),
            ("tiled_max_row 6", Box::new(|j| j["players"][0]["tiled_max_row"] = serde_json::json!(6))),
            ("bag_colors 1e18", Box::new(|j| {
                j["bag_colors"] = serde_json::json!([1_000_000_000_000_000_000u64, 0, 0, 0, 0])
            })),
            ("tower_colors 66", Box::new(|j| j["tower_colors"] = serde_json::json!([66, 0, 0, 0, 0]))),
            ("drei Fabriken", Box::new(|j| {
                j["factories"].as_array_mut().unwrap().pop();
            })),
            ("scoring_tile_id 8", Box::new(|j| j["scoring_tile_ids"] = serde_json::json!([0, 8]))),
            ("dome_display-ID 18", Box::new(|j| j["dome_display"][0]["id"] = serde_json::json!(18))),
        ];
        for (what, mutate) in cases {
            let mut j = json.clone();
            mutate(&mut j);
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                json_to_state(&j, &mut StdRng::seed_from_u64(1)).map(|_| ())
            }));
            match res {
                Ok(Err(_)) => {}
                Ok(Ok(())) => panic!("{what}: haette abgewiesen werden muessen"),
                Err(_) => panic!("{what}: Panic statt Err"),
            }
        }
    }
}

/// Sichtkonformer Kuppelstapel-Blick im Zustands-JSON
/// (PREREG_dome_stack_information_sets.md par.4/par.15, Nutzer-Entscheid
/// 2026-09-10). Geprueft wird die SICHTREGEL, nicht der Stapelinhalt: eigener
/// Block mit Reihenfolge, fremder Block nur als Menge, Praefix nur als Laenge.
#[cfg(test)]
mod dome_pool_view_tests {
    use super::*;
    use crate::state::setup_new_game;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn names() -> [String; 2] {
        ["Alpha".into(), "Beta".into()]
    }

    /// Typ-Zeichenketten der Pool-Positionen `[from, to)`, oben zuerst --
    /// dieselbe Ableitung wie in `dome_pool_view`, hier absichtlich zweite
    /// Rechnung statt geteilter Helfer (sonst prueft der Test sich selbst).
    fn types_at(state: &GameState, from: usize, to: usize) -> Vec<String> {
        state.dome_tile_pool[from..to]
            .iter()
            .map(|t| if t.is_special_type() { "special".to_string() } else { "wild".to_string() })
            .collect()
    }

    /// Zwei Rueckgabe-Bloecke wie in state.rs::dome_pool_knowledge_tests:
    /// erst Spieler 0 (2 Platten), dann Spieler 1 (3 Platten). Die Pflege
    /// laeuft ueber dieselbe API, die game.rs:292 nach einer echten Rueckgabe
    /// unter den Stapel aufruft.
    fn state_with_two_blocks() -> GameState {
        let mut rng = StdRng::seed_from_u64(4711);
        let mut state = setup_new_game(names(), 0, &mut rng);
        state.note_dome_pool_return(2, 0);
        state.note_dome_pool_return(3, 1);
        assert!(crate::state::dome_pool_knowledge_is_consistent(&state));
        state
    }

    #[test]
    fn own_block_carries_order_foreign_block_only_counts() {
        let mut state = state_with_two_blocks();
        let prefix = state.dome_pool_unknown_prefix_len();
        let own_types = types_at(&state, prefix, prefix + 2);
        let foreign_types = types_at(&state, prefix + 2, prefix + 5);
        let foreign_special = foreign_types.iter().filter(|t| *t == "special").count();

        // (a) Sicht von Spieler 0: Block 0 ist der eigene.
        state.current_player = 0;
        let v = state_to_json(&state, true);
        let view = v.get("dome_pool_view").expect("Feld dome_pool_view fehlt");
        let blocks = view.get("blocks").and_then(|b| b.as_array()).expect("blocks-Array");
        assert_eq!(blocks.len(), 2, "beide Bloecke muessen erscheinen");

        assert_eq!(blocks[0]["own"], json!(true));
        assert_eq!(blocks[0]["len"], json!(2));
        assert_eq!(
            blocks[0]["types"],
            json!(own_types),
            "der Rueckleger kennt die Reihenfolge seines Blocks (par.4)"
        );

        assert_eq!(blocks[1]["own"], json!(false));
        assert_eq!(blocks[1]["len"], json!(3));
        assert_eq!(
            blocks[1]["types"],
            Value::Null,
            "der Gegner kennt den fremden Block nur als MENGE, nicht als Reihenfolge"
        );
        assert_eq!(blocks[1]["special"], json!(foreign_special));
        assert_eq!(blocks[1]["wild"], json!(3 - foreign_special));

        // (b) Sicht von Spieler 1: genau umgekehrt, gleicher Zustand.
        state.current_player = 1;
        let v2 = state_to_json(&state, true);
        let blocks2 = v2["dome_pool_view"]["blocks"].as_array().expect("blocks-Array");
        assert_eq!(blocks2[0]["own"], json!(false));
        assert_eq!(blocks2[0]["types"], Value::Null);
        assert_eq!(
            blocks2[0]["special"],
            json!(own_types.iter().filter(|t| *t == "special").count())
        );
        assert_eq!(blocks2[1]["own"], json!(true));
        assert_eq!(blocks2[1]["types"], json!(foreign_types));
    }

    #[test]
    fn unknown_prefix_matches_dome_pool_unknown_prefix_len() {
        let mut state = state_with_two_blocks();
        let v = state_to_json(&state, true);
        assert_eq!(
            v["dome_pool_view"]["unknown_prefix"],
            json!(state.dome_pool_unknown_prefix_len())
        );

        // Auch nachdem Ziehungen das Praefix aufgefressen haben: die Sicht
        // liest dieselbe Quelle, kein zweiter Zaehler.
        let prefix = state.dome_pool_unknown_prefix_len();
        for _ in 0..prefix {
            state.note_dome_pool_draw_from_top();
            state.dome_tile_pool.remove(0);
        }
        assert_eq!(state.dome_pool_unknown_prefix_len(), 0);
        let v2 = state_to_json(&state, true);
        assert_eq!(v2["dome_pool_view"]["unknown_prefix"], json!(0));
        assert_eq!(
            v2["dome_pool_view"]["blocks"].as_array().map(|b| b.len()),
            Some(2)
        );
    }

    #[test]
    fn fresh_game_has_no_known_blocks() {
        // Bestandsfall (Spielaufbau, Alt-JSONs): alles unbekannt.
        let mut rng = StdRng::seed_from_u64(5);
        let state = setup_new_game(names(), 0, &mut rng);
        let v = state_to_json(&state, true);
        assert_eq!(v["dome_pool_view"]["blocks"], json!([]));
        assert_eq!(
            v["dome_pool_view"]["unknown_prefix"],
            json!(state.dome_tile_pool.len())
        );
    }
}

#[cfg(test)]
mod chip_memory_tests {
    use super::*;
    use crate::tile::TileColor;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    /// Chips je Partie: verdeckt (Zaehler) + aufgedeckt auf Fabriken + Haende
    /// + Ausgaben = 20 (`dome::build_bonus_chip_pool`).
    fn chip_total(state: &GameState) -> u32 {
        let hidden: u32 = hidden_bonus_chip_kind_counts(state).iter().sum();
        let revealed = state.factories.iter().filter(|f| f.bonus_chip_revealed && f.bonus_chip.is_some()).count();
        let hands: usize = state.players.iter().map(|p| p.bonus_chips.len() + p.spent_bonus_chips.len()).sum();
        hidden + (revealed + hands) as u32
    }

    /// Teil e (`PREREG_entity_g2_window.md` par.7): ein ausgegebener Chip
    /// verlaesst die Hand (Regel) und steht danach in `spent_bonus_chips`
    /// (Gedaechtnis); die Bilanz bleibt 20, und beide Felder ueberleben den
    /// Rundtrip ueber `state_to_json`/`json_to_state`.
    #[test]
    fn spent_chips_are_remembered_and_balance_is_twenty() {
        let mut rng = StdRng::seed_from_u64(7);
        let ids = crate::scoring::sample_valid_scoring_ids(3, &mut rng);
        let g = crate::game::Game::start(["A".to_string(), "B".to_string()], 0, ids, &mut rng);
        let mut st = g.state.clone();
        assert_eq!(chip_total(&st), 20, "Start");
        // Zwei Chips mit Rot aus dem Vorrat in die Hand von Spieler 0.
        let mut taken = Vec::new();
        while taken.len() < 2 {
            let i = st.bonus_chip_pool.iter().position(|c| c.colors.contains(&TileColor::Rot)).expect("Rot im Vorrat");
            taken.push(st.bonus_chip_pool.remove(i));
        }
        st.players[0].bonus_chips = taken.clone();
        assert_eq!(chip_total(&st), 20, "nach dem Nehmen");
        st.players[0].pattern_lines[1].add_tiles(&[TileColor::Rot]);
        assert!(crate::round_end::apply_bonus_chips_with(&mut st.players[0], 1, &[0, 1]));
        assert!(st.players[0].bonus_chips.is_empty(), "Regel: ausgegeben ist weg aus der Hand");
        let mut spent_ids: Vec<usize> = st.players[0].spent_bonus_chips.iter().map(|c| c.chip_id).collect();
        spent_ids.sort_unstable();
        let mut want: Vec<usize> = taken.iter().map(|c| c.chip_id).collect();
        want.sort_unstable();
        assert_eq!(spent_ids, want, "Gedaechtnis");
        assert_eq!(chip_total(&st), 20, "nach dem Ausgeben");
        let json = state_to_json(&st, true);
        assert_eq!(json["players"][0]["spent_bonus_chips"].as_array().map(|a| a.len()), Some(2));
        assert!(json["players"][1].get("spent_bonus_chips").is_none(), "nichts ausgegeben: kein Feld");
        let counts: Vec<u32> = serde_json::from_value(json["hidden_bonus_chip_kinds"].clone()).expect("Zaehler");
        assert_eq!(counts.iter().sum::<u32>(), hidden_bonus_chip_kind_counts(&st).iter().sum::<u32>());
        let rebuilt = json_to_state(&json, &mut rng).expect("Rundtrip");
        assert_eq!(rebuilt.players[0].spent_bonus_chips, st.players[0].spent_bonus_chips);
    }

    /// K12 (`PREREG_entity_search_generations.md` par.10.23): `json_to_state`
    /// wuerfelt den verdeckten Chip-Vorrat aus den nicht sichtbaren Chips aus;
    /// ausgegebene Chips (`spent_bonus_chips`) gehoeren nicht dazu. Ueber 300
    /// Seeds darf kein Chip doppelt vorkommen (Vorrat, Fabriken, Haende,
    /// Ausgaben), und kein ausgegebener Chip im Vorrat liegen.
    #[test]
    fn k12_spent_chips_never_reenter_the_rolled_pool() {
        let mut rng = StdRng::seed_from_u64(7);
        let ids = crate::scoring::sample_valid_scoring_ids(3, &mut rng);
        let g = crate::game::Game::start(["A".to_string(), "B".to_string()], 0, ids, &mut rng);
        let mut st = g.state.clone();
        let mut taken = Vec::new();
        while taken.len() < 2 {
            let i = st.bonus_chip_pool.iter().position(|c| c.colors.contains(&TileColor::Rot)).expect("Rot im Vorrat");
            taken.push(st.bonus_chip_pool.remove(i));
        }
        st.players[0].bonus_chips = taken.clone();
        st.players[0].pattern_lines[1].add_tiles(&[TileColor::Rot]);
        assert!(crate::round_end::apply_bonus_chips_with(&mut st.players[0], 1, &[0, 1]));
        let spent: Vec<usize> = st.players[0].spent_bonus_chips.iter().map(|c| c.chip_id).collect();
        assert_eq!(spent.len(), 2);
        let json = state_to_json(&st, true);
        let mut hits_spent = 0usize;
        for seed in 0u64..300 {
            let rebuilt = json_to_state(&json, &mut StdRng::seed_from_u64(seed)).expect("Rundtrip");
            let mut all: Vec<usize> = rebuilt.bonus_chip_pool.iter().map(|c| c.chip_id).collect();
            all.extend(rebuilt.factories.iter().filter_map(|f| f.bonus_chip.as_ref().map(|c| c.chip_id)));
            for p in &rebuilt.players {
                all.extend(p.bonus_chips.iter().map(|c| c.chip_id));
                all.extend(p.spent_bonus_chips.iter().map(|c| c.chip_id));
            }
            let n = all.len();
            all.sort_unstable();
            all.dedup();
            assert_eq!(all.len(), n, "seed {seed}: kein Chip doppelt");
            hits_spent += rebuilt.bonus_chip_pool.iter().filter(|c| spent.contains(&c.chip_id)).count();
        }
        assert_eq!(hits_spent, 0, "ausgegebene Chips duerfen nie im Vorrat liegen");
    }
}
