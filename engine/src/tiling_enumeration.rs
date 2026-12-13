//! Aufzaehlung aller Tiling-Abschluesse eines Spielers (Regelmechanik, kein Loeser).
//!
//! Die Aufzaehlung laeuft ueber `round_end.rs` (`generate_tiling_actions`,
//! `chip_allocations`, `execute_full_tiling`, `apply_bonus_chips_with`) und
//! bewertet NICHTS: sie liefert die Menge der erreichbaren Abschluesse samt
//! erstem Schritt und fertigem Brett. Wer waehlt, steht ausserhalb:
//!
//! * **S0** (`PREREG_entity_search_generations.md` par.4i, Runde 1-4): Wahl per
//!   Netzwert, [`select_completion_by_value`] (Aufrufer
//!   `self_play::resolve_tiling_step_value_select`).
//! * **SR5** (`PREREG_entity_net_tiling.md` par.4i-c, Runde 5): Wahl nach dem
//!   hoechsten eigenen ENDSTAND, ohne Netz (folgt im naechsten Schritt).
//!
//! Umgezogen am 2026-12-14 aus `tiling_solver.rs` (Bauplan SR5 Punkt 1), Verhalten
//! unveraendert; die Budgets haben ihren Wert behalten.

use crate::round_end::{chip_allocations, generate_tiling_actions};
use crate::state::GameState;
use crate::tile::TileColor;
use crate::tiling_solver::{apply_step, chippable_rows, TilingOutcome, TilingStep, MAX_DEPTH};

// ── S0: alle Abschluesse fuer die Netzwahl (PREREG_entity_search_generations.md par.4i) ──
//
// Eigene Aufzaehlung NEBEN `collect_tilings`/`top_k_tilings`, die unveraendert
// bleiben (der Anker hv1 und `solve_round_final_score` haengen am Bestand).
// Zwei Unterschiede zu `collect_tilings`:
//
// 1. "Aufhoeren mit uebrigen Chips" ist ein Abschluss. `collect_tilings`
//    schreibt ein Blatt nur, wenn GAR KEIN Schritt mehr legal ist; solange eine
//    Reihe per Chips komplettierbar bleibt, kommt der Abschluss "Chips
//    behalten" dort nicht vor. Regel (`docs/engine_manual.md` "Spending
//    Bonuschips"): Chips sind freiwillig und bleiben ueber Runden. Die Engine
//    erlaubt `EndTiling`, sobald keine PLATZIERUNG mehr offen ist
//    (`game.rs` `end_tiling`: `valid_tiling_actions` = `generate_tiling_actions`,
//    nur Platzierungen). Genau an diesen Knoten wird hier ein Abschluss
//    notiert, und die Chip-Schritte werden trotzdem weiter verfolgt.
// 2. Zustands-Gedaechtnis statt Blatt-Dedup am Ende: derselbe Zwischenzustand
//    (andere Reihenfolge derselben Schritte) wird nur einmal expandiert. Der
//    Schluessel ([`CompletionKey`]) traegt alles, was die Tiling-Zukunft und
//    den Netzwert bestimmt: Belegung jeder Kuppelzelle (Farbe, Spezialmarker,
//    Sperre), Musterreihen (Laenge, Farbe, Phantomzahl), Chip-Bestand nach
//    Farbsignatur (unabhaengig von `chip_id` und Reihenfolge), Sperrgrenze
//    `tiled_max_row` und Punktestand.
//
// Budget: [`VALUE_SELECT_NODE_BUDGET`] angewandte Schritte und
// [`VALUE_SELECT_MAX_COMPLETIONS`] verschiedene Abschluesse. Reisst eines, ist
// die Menge unvollstaendig (Zaehler in [`CompletionEnumeration`]); gewaehlt
// wird dann unter den gefundenen. KEIN Anspruch auf Vollstaendigkeit unter
// Budgetbruch.

/// Obergrenze angewandter Schritte je Aufzaehlung (S0). Zehnmal das
/// `NODE_BUDGET` des Bestands, weil hier auch die Chip-Halte-Zweige und alle
/// Chip-Allokationen verfolgt werden; das Zustands-Gedaechtnis haelt die
/// tatsaechliche Zahl klein (gezaehlt in `nodes_used`).
pub const VALUE_SELECT_NODE_BUDGET: u32 = 20_000;
/// Obergrenze verschiedener Abschluesse je Aufzaehlung (S0); jeder kostet
/// einen Netz-Vorwaertspass.
pub const VALUE_SELECT_MAX_COMPLETIONS: usize = 512;

/// Zustandsschluessel einer Tiling-Stellung des Spielers fuer S0 (siehe
/// Abschnittskopf). Zwei Stellungen mit gleichem Schluessel haben dieselben
/// legalen Fortsetzungen und dasselbe eigene Brett.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CompletionKey {
    cells: Vec<(Option<TileColor>, bool, bool)>,
    lines: Vec<(usize, Option<TileColor>, usize)>,
    chips: Vec<Vec<u8>>,
    tiled_max_row: i32,
    score: i32,
}

/// [`CompletionKey`] des Spielers `pi` in `state`.
pub fn completion_key(state: &GameState, pi: usize) -> CompletionKey {
    let p = &state.players[pi];
    let mut cells = Vec::with_capacity(36);
    for sr in 0..3 {
        for sc in 0..3 {
            match &p.dome_grid.dome_slots[sr][sc] {
                Some(slot) => {
                    for si in 0..4 {
                        cells.push(
                            slot.spaces
                                .get(si)
                                .map_or((None, false, false), |sp| (sp.placed_color, sp.placed_special, sp.is_locked)),
                        );
                    }
                }
                None => cells.extend_from_slice(&[(None, false, false); 4]),
            }
        }
    }
    let lines = p.pattern_lines.iter().map(|l| (l.tiles.len(), l.color, l.phantom_count)).collect();
    let mut chips: Vec<Vec<u8>> = p
        .bonus_chips
        .iter()
        .map(|c| {
            let mut v: Vec<u8> = c.colors.iter().map(|&col| col as u8).collect();
            v.sort_unstable();
            v
        })
        .collect();
    chips.sort();
    CompletionKey { cells, lines, chips, tiled_max_row: p.tiled_max_row, score: p.score }
}

/// Ergebnis von [`enumerate_tiling_completions`]: die verschiedenen
/// Abschluesse (Reihenfolge = Fundreihenfolge der Tiefensuche) und die
/// Budget-Zaehler.
pub struct CompletionEnumeration {
    pub completions: Vec<TilingOutcome>,
    /// Angewandte Schritte (Budget-Verbrauch).
    pub nodes_used: u32,
    /// `VALUE_SELECT_NODE_BUDGET` gerissen: Menge evtl. unvollstaendig.
    pub budget_exhausted: bool,
    /// `VALUE_SELECT_MAX_COMPLETIONS` gerissen: Menge evtl. unvollstaendig.
    pub cap_hit: bool,
}

/// Alle erreichbaren Abschluesse der Tiling-Phase von `pi` ab `state`
/// (S0, Abschnittskopf oben), EINSCHLIESSLICH "aufhoeren mit uebrigen Chips"
/// und "keine Chips einsetzen". `first_step` ist der erste Schritt dorthin,
/// `TilingStep::End`, wenn der Abschluss "jetzt aufhoeren" ist (nur moeglich,
/// wenn keine Platzierung offen ist). Chip-Schritte laufen ueber ALLE
/// `chip_allocations` (dort nach Farbsignatur dedupliziert). `points` =
/// Punktzuwachs des Spielers bis zum Abschluss.
pub fn enumerate_tiling_completions(state: &GameState, pi: usize) -> CompletionEnumeration {
    enumerate_tiling_completions_with_budget(state, pi, VALUE_SELECT_NODE_BUDGET, VALUE_SELECT_MAX_COMPLETIONS)
}

/// Wie [`enumerate_tiling_completions`], mit ausdruecklichen Deckeln
/// (`node_budget` angewandte Schritte, `max_completions` Abschluesse). Mit den
/// Konstanten [`VALUE_SELECT_NODE_BUDGET`] und [`VALUE_SELECT_MAX_COMPLETIONS`]
/// ist es genau [`enumerate_tiling_completions`]; groessere Deckel braucht die
/// Sonde der Stufe SR5 (`tools/probes/round5_enumeration_probe.py`), um bei
/// gerissenem Budget den Endstand-Abstand zur vollstaendigen Menge zu messen.
pub fn enumerate_tiling_completions_with_budget(
    state: &GameState,
    pi: usize,
    node_budget: u32,
    max_completions: usize,
) -> CompletionEnumeration {
    let mut out = CompletionEnumeration {
        completions: Vec::new(),
        nodes_used: 0,
        budget_exhausted: false,
        cap_hit: false,
    };
    let mut visited: std::collections::HashSet<CompletionKey> = std::collections::HashSet::new();
    visited.insert(completion_key(state, pi));
    let base_score = state.players[pi].score;
    let budget = (node_budget, max_completions);
    enumerate_rec(state, pi, base_score, None, 0, budget, &mut visited, &mut out);
    out
}

#[allow(clippy::too_many_arguments)]
fn enumerate_rec(
    state: &GameState,
    pi: usize,
    base_score: i32,
    first: Option<&TilingStep>,
    depth: u32,
    budget: (u32, usize),
    visited: &mut std::collections::HashSet<CompletionKey>,
    out: &mut CompletionEnumeration,
) {
    if out.budget_exhausted || out.cap_hit || depth >= MAX_DEPTH {
        return;
    }
    let places = generate_tiling_actions(state, pi);
    if places.is_empty() {
        // `EndTiling` ist hier legal: das ist ein Abschluss.
        if out.completions.len() >= budget.1 {
            out.cap_hit = true;
            return;
        }
        out.completions.push(TilingOutcome {
            points: state.players[pi].score - base_score,
            first_step: first.cloned().unwrap_or(TilingStep::End),
            final_state: state.clone(),
        });
    }
    let mut steps: Vec<TilingStep> = places.into_iter().map(TilingStep::Place).collect();
    for row in chippable_rows(state, pi) {
        for chips in chip_allocations(&state.players[pi], row) {
            steps.push(TilingStep::Chips { row, chips });
        }
    }
    for step in steps {
        if out.nodes_used >= budget.0 {
            out.budget_exhausted = true;
            return;
        }
        out.nodes_used += 1;
        if let Some((next, _pts)) = apply_step(state, pi, &step) {
            if !visited.insert(completion_key(&next, pi)) {
                continue;
            }
            let f = first.unwrap_or(&step).clone();
            enumerate_rec(&next, pi, base_score, Some(&f), depth + 1, budget, visited, out);
            if out.cap_hit {
                return;
            }
        }
    }
}

/// Wahl unter den Abschluessen per Bewertung (S0): hoechster Wert, bei
/// Gleichstand der zuerst gefundene (`>` wie `select_best_tiling_candidate`).
/// Rueckgabe: Index des gewaehlten Abschlusses und sein Wert; `None` bei
/// leerer Menge.
pub fn select_completion_by_value(
    completions: &[TilingOutcome],
    evaluator: &dyn Fn(&GameState) -> f64,
) -> Option<(usize, f64)> {
    let mut best: Option<(usize, f64)> = None;
    for (i, c) in completions.iter().enumerate() {
        let v = evaluator(&c.final_state);
        if best.is_none_or(|(_, bv)| v > bv) {
            best = Some((i, v));
        }
    }
    best
}
