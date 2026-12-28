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
//!   hoechsten eigenen ENDSTAND, [`select_completion_by_final_score`], ohne Netz
//!   (Aufrufer `self_play::resolve_tiling_step_round5_enumeration` und der
//!   Python-Einstieg der Sonde `lib.rs::round5_enumeration_compare_from_json`).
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

/// Eigener ENDSTAND des Spielers `pi` am Abschluss `c` in Runde 5: Rundenpunkte
/// des Tilings plus Endwertung des fertigen Bretts minus die Strafe der Reihen,
/// die durch diesen Abschluss keinen Platz mehr haben
/// ([`unplaceable_row_penalty`]). `tiling_solver::round5_best_outcome` (Bestand)
/// rechnet diese Strafe nicht mit.
pub fn completion_final_score(c: &TilingOutcome, pi: usize) -> i32 {
    c.points
        + crate::scoring::calculate_end_scoring(&c.final_state.players[pi], &c.final_state.scoring_tile_ids).total
        + unplaceable_row_penalty(&c.final_state, pi)
}

/// Strafe (<= 0), die der Rundenabschluss nach diesem Abschluss zusaetzlich
/// verbucht: Musterreihen ohne Platz wandern auf die Strafleiste, und welche das
/// sind, haengt vom Abschluss ab. Gerechnet mit der Funktion des Spielpfads
/// (`process_unplaceable_rows`) auf Kopien; die uebrige Strafleiste ist in jedem
/// Abschluss gleich und bleibt aussen vor.
fn unplaceable_row_penalty(state: &GameState, pi: usize) -> i32 {
    if crate::round_end::find_unplaceable_rows(&state.players[pi]).is_empty() {
        return 0;
    }
    let mut player = state.players[pi].clone();
    let before = player.broken_penalty();
    crate::round_end::process_unplaceable_rows(&mut player, &mut state.tower.clone());
    player.broken_penalty() - before
}

/// SR5-Wahl (`PREREG_entity_net_tiling.md` par.4i-c): hoechster eigener Endstand
/// ([`completion_final_score`]) unter den Abschluessen. Bei GLEICHSTAND gewinnt der
/// zuerst gefundene (`>` wie [`select_completion_by_value`]; der Bestand
/// `best_first_step_round5` nimmt dagegen per `max_by_key` den LETZTEN Gleichstand).
/// Rueckgabe: Index und Endstand; `None` bei leerer Menge.
pub fn select_completion_by_final_score(completions: &[TilingOutcome], pi: usize) -> Option<(usize, i32)> {
    let mut best: Option<(usize, i32)> = None;
    for (i, c) in completions.iter().enumerate() {
        let v = completion_final_score(c, pi);
        if best.is_none_or(|(_, bv)| v > bv) {
            best = Some((i, v));
        }
    }
    best
}

/// Endzustaende aller Abschluesse von `pi` als Zustands-JSON (Binding
/// `lib.rs::tiling_completion_states_json`; Leser: Sonde
/// `tools/probes/round5_tiling_choice_regret.py`; Ursprung Arm D3, `PREREG_entity_net_tiling.md`
/// par.4i-h-5).
///
/// FORM = die, die S0 dem Netz zeigt: `value_select_win_prob` bekommt
/// `completion.final_state` (Besitzer hat gelegt, `EndTiling` steht aus, der Gegner ist
/// nicht gelegt) und baut daraus `features_for_net`; der ST-Kommentar in
/// `net_mcts.rs` nennt dieselbe Form (`current_player` = Besitzer). `current_player`
/// wird hier auf `pi` gesetzt, wie es ST vor der Aufzaehlung tut; im Spiel ist es dort
/// schon `pi` (`resolve_tiling_step_value_select` ruft mit `state.current_player`).
/// Der Zustand ist `state_to_json(.., true)`, dieselbe Fassung wie das `state`-Feld der
/// Korpus- und Blatt-Records (`self_play.rs`), nicht die `_exact`-Fassung.
///
/// Ausgabe: `{"player", "round", "completions" (Zahl), "nodes_used", "budget_exhausted",
/// "cap_hit", "items": [{"first_step" (Debug-Text des `TilingStep`), "points"
/// (Punktzuwachs bis zum Abschluss), "state"}]}`, `items` in Fundreihenfolge der
/// Aufzaehlung. `max_items` kuerzt die Liste auf gleichmaessig gestreute Eintraege
/// (Zaehler `completions` bleibt die volle Zahl); `None` = alle.
pub fn completion_states_json(state: &GameState, pi: usize, max_items: Option<usize>) -> Result<serde_json::Value, String> {
    if pi >= state.players.len() {
        return Err(format!("player {pi} ausserhalb 0..{}", state.players.len()));
    }
    let mut base = state.clone();
    base.current_player = pi;
    let e = enumerate_tiling_completions(&base, pi);
    let total = e.completions.len();
    let keep: Vec<usize> = match max_items {
        Some(m) if m > 0 && m < total => (0..m).map(|k| k * total / m).collect(),
        Some(0) => Vec::new(),
        _ => (0..total).collect(),
    };
    let items: Vec<serde_json::Value> = keep
        .into_iter()
        .map(|i| {
            let c = &e.completions[i];
            serde_json::json!({
                "first_step": format!("{:?}", c.first_step),
                "points": c.points,
                "state": crate::serialize::state_to_json(&c.final_state, true),
            })
        })
        .collect();
    Ok(serde_json::json!({
        "player": pi,
        "round": state.round_number,
        "completions": total,
        "nodes_used": e.nodes_used,
        "budget_exhausted": e.budget_exhausted,
        "cap_hit": e.cap_hit,
        "items": items,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dome::{build_dome_tile_pool, BonusChip};
    use crate::state::{setup_new_game, Phase};
    use crate::tile::TileColor::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    /// Runde-5-Tiling-Stellung mit zwei Reihen, die nur mit Chips voll werden
    /// (Aufbau wie `tiling_solver::tests::chip_contention_state`, dort privat).
    fn round5_chip_state() -> GameState {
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
            BonusChip { chip_id: 1, colors: vec![Blau, Rot] },
            BonusChip { chip_id: 2, colors: vec![Blau] },
            BonusChip { chip_id: 3, colors: vec![Rot] },
        ];
        s
    }

    fn outcome(state: &GameState, points: i32, first_step: TilingStep) -> TilingOutcome {
        TilingOutcome { points, first_step, final_state: state.clone() }
    }

    /// Umzug unveraendert: der Standard-Aufruf ist der Budget-Aufruf mit den
    /// Konstanten, und ein Knotenbudget von 1 reisst die Marke.
    #[test]
    fn default_call_is_budget_call_with_constants() {
        let s = round5_chip_state();
        let a = enumerate_tiling_completions(&s, 0);
        let b = enumerate_tiling_completions_with_budget(&s, 0, VALUE_SELECT_NODE_BUDGET, VALUE_SELECT_MAX_COMPLETIONS);
        assert_eq!(a.completions.len(), b.completions.len());
        assert_eq!(a.nodes_used, b.nodes_used);
        assert_eq!((a.budget_exhausted, a.cap_hit), (b.budget_exhausted, b.cap_hit));
        assert!(!a.budget_exhausted && !a.cap_hit);
        let tiny = enumerate_tiling_completions_with_budget(&s, 0, 1, VALUE_SELECT_MAX_COMPLETIONS);
        assert!(tiny.budget_exhausted);
        let capped = enumerate_tiling_completions_with_budget(&s, 0, VALUE_SELECT_NODE_BUDGET, 1);
        assert!(capped.cap_hit);
        assert_eq!(capped.completions.len(), 1);
    }

    /// Auf einer echten Stellung: die Wahl ist das Maximum der Aufzaehlung, und
    /// bei vollstaendiger Menge nicht schlechter als der Bestand
    /// (`round5_best_outcome`); die Bestandswahl rechnet dieselbe Formel.
    #[test]
    fn final_score_selection_basic_and_enumeration_maximum() {
        let s = round5_chip_state();
        let e = enumerate_tiling_completions(&s, 0);
        assert!(!e.budget_exhausted && !e.cap_hit);
        let (i, v) = select_completion_by_final_score(&e.completions, 0).unwrap();
        let max = e.completions.iter().map(|c| completion_final_score(c, 0)).max().unwrap();
        assert_eq!(v, max);
        assert_eq!(completion_final_score(&e.completions[i], 0), max);
        // Der zuerst gefundene unter den Besten.
        assert!(e.completions[..i].iter().all(|c| completion_final_score(c, 0) < max));
        let (b, b_score, leaves) = crate::tiling_solver::round5_best_outcome(&s, 0).unwrap();
        assert!(leaves >= 1);
        assert_eq!(completion_final_score(&b, 0), b_score);
        assert!(v >= b_score, "vollstaendige Aufzaehlung darf nicht unter dem Bestand liegen: {v} < {b_score}");
        // --- frueher eigener Test `final_score_selection_takes_highest_and_first_on_ties` ---
        // SR5-Wahl: hoechster Endstand gewinnt (Punkte unterscheiden die Abschluesse,
        // die Endwertung ist auf demselben Brett gleich), Gleichstand: der zuerst
        // gefundene.
        {
            let s = round5_chip_state();
            let end = crate::scoring::calculate_end_scoring(&s.players[0], &s.scoring_tile_ids).total;
            let cs = vec![
                outcome(&s, 2, TilingStep::End),
                outcome(&s, 5, TilingStep::Chips { row: 2, chips: vec![0] }),
                outcome(&s, 5, TilingStep::Chips { row: 3, chips: vec![1] }),
                outcome(&s, 1, TilingStep::End),
            ];
            assert_eq!(select_completion_by_final_score(&cs, 0), Some((1, 5 + end)));
            assert_eq!(select_completion_by_final_score(&[], 0), None);
            assert_eq!(completion_final_score(&cs[0], 0), 2 + end);
        }
    }

    /// Ein Abschluss, der eine Musterreihe ohne Platz zuruecklaesst, zaehlt ihre
    /// Strafe mit: bei gleichen Rundenpunkten gewinnt der andere.
    #[test]
    fn final_score_counts_the_penalty_of_rows_without_space() {
        let mut rng = StdRng::seed_from_u64(11);
        let clean = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
        let mut clean = clean;
        let pool = build_dome_tile_pool();
        for sc in 0..3 {
            // [Tuerkis, Schwarz, Rot, Wild]: die obere Zellreihe nimmt kein Rot.
            let mut t = pool[11].clone();
            t.tile_id = 100 + sc;
            clean.players[0].dome_grid.place_dome_tile(t, 0, sc).unwrap();
        }
        let mut blocked = clean.clone();
        blocked.players[0].pattern_lines[0].add_tiles(&[Rot]);
        let end = crate::scoring::calculate_end_scoring(&clean.players[0], &clean.scoring_tile_ids).total;

        assert_eq!(completion_final_score(&outcome(&blocked, 2, TilingStep::End), 0), 2 + end - 1);
        let tie = vec![outcome(&blocked, 2, TilingStep::End), outcome(&clean, 2, TilingStep::End)];
        assert_eq!(select_completion_by_final_score(&tie, 0), Some((1, 2 + end)));
        let more_points = vec![outcome(&blocked, 4, TilingStep::End), outcome(&clean, 2, TilingStep::End)];
        assert_eq!(select_completion_by_final_score(&more_points, 0), Some((0, 3 + end)));
        // Die Reihe bleibt im Abschluss selbst liegen, nur die Rechnung nimmt die Strafe vorweg.
        assert_eq!(blocked.players[0].broken_tiles.len(), 0);
    }

    /// Binding-Inneres: Zahl und Reihenfolge wie die Aufzaehlung, Form = `final_state` mit
    /// `current_player` = Besitzer, Merkmale aus dem JSON gleich den direkten Merkmalen des
    /// Endzustands (das, was `features_for_net` in S0 bekommt), Kuerzung gestreut.
    #[test]
    fn completion_states_json_matches_enumeration_and_s0_form() {
        let mut s = round5_chip_state();
        s.current_player = 1; // Besitzer ist `pi`, nicht der Zustand: wird gesetzt
        let e = enumerate_tiling_completions(&s, 0);
        let j = completion_states_json(&s, 0, None).unwrap();
        let items = j["items"].as_array().unwrap();
        assert_eq!(j["completions"].as_u64().unwrap() as usize, e.completions.len());
        assert_eq!(items.len(), e.completions.len());
        assert_eq!((j["budget_exhausted"].as_bool(), j["cap_hit"].as_bool()), (Some(false), Some(false)));
        assert_eq!(j["nodes_used"].as_u64().unwrap(), u64::from(e.nodes_used));
        assert_eq!((j["player"].as_u64(), j["round"].as_u64()), (Some(0), Some(5)));
        for (it, c) in items.iter().zip(e.completions.iter()) {
            assert_eq!(it["points"].as_i64().unwrap(), i64::from(c.points));
            assert_eq!(it["first_step"].as_str().unwrap(), format!("{:?}", c.first_step));
            let st = &it["state"];
            assert_eq!(st["current_player"].as_u64(), Some(0), "Besitzer am Zug");
            let mut want = c.final_state.clone();
            want.current_player = 0;
            let direct = crate::features::state_to_features_direct(&want);
            let via = crate::features::state_to_features(st);
            assert_eq!(direct, via, "JSON-Merkmale weichen von den direkten Merkmalen des Endzustands ab");
        }
        // Kuerzung: gleichmaessig gestreut, erster Eintrag bleibt, Zaehler voll.
        let m = 3.min(e.completions.len());
        let cut = completion_states_json(&s, 0, Some(m)).unwrap();
        assert_eq!(cut["items"].as_array().unwrap().len(), m);
        assert_eq!(cut["completions"].as_u64().unwrap() as usize, e.completions.len());
        assert_eq!(cut["items"][0]["first_step"], items[0]["first_step"]);
        assert_eq!(completion_states_json(&s, 0, Some(0)).unwrap()["items"].as_array().unwrap().len(), 0);
        assert!(completion_states_json(&s, 2, None).is_err());
    }
}
