//! Offene Rundenabrechnung als verbuchter Stand fuer den Margin-Kopf
//! (`evaluations/PREREG_entity_search_generations.md` par.6c, Absatz "Bau vor
//! dem g2-Training: offene Rundenabrechnung in den verbuchten Stand").
//!
//! # Was gebucht wird
//!
//! Der Margin-Kopf (Ast M) sagt den Rest M* - m_now voraus. Bisher ist m_now die
//! Differenz der ANGEZEIGTEN Punktestaende. Was die naechste Rundenabrechnung
//! schon SICHER abzieht, gehoert nach dieser Stelle in m_now, nicht in den
//! geschaetzten Rest (Regel: `docs/engine_manual.md` "Round-End Settlement"):
//!
//! * belegte Strafleiste, -1/-2/-3/-4 je Platz (`board.rs` `BROKEN_PENALTIES`),
//! * Startspielerstein -2, wenn der Spieler ihn haelt
//!   (`board.rs` `FIRST_PLAYER_MARKER_PENALTY`),
//! * echte Fliesen aus heute schon unplatzierbaren Musterreihen
//!   (`round_end::find_unplaceable_rows`), die beim Rundenende auf die
//!   Strafleiste wandern; zusammen mit den belegten Plaetzen hoechstens 4
//!   (`MAX_BROKEN`), Ueberzaehliges geht in den Turm und kostet nichts.
//!
//! # Reihenfolge der Abrechnung in der Engine (gelesen, game.rs)
//!
//! 1. Drafting -> Tiling (`game.rs` `check_phase_transition`, Z.1417-1438):
//!    unplatzierbare Reihen -> Strafleiste (`process_unplaceable_rows`), KEINE
//!    Punkte.
//! 2. Tiling: jede gelegte Fliese schreibt ihre Punkte SOFORT gut
//!    (`round_end.rs` `execute_full_tiling`, Z.311 `apply_score(pts)`), dazu
//!    Spezialfelder (Z.385). Diese Punkte sind >= 0.
//! 3. Rundenende (`game.rs` `execute_end_tiling`, Z.1521-1549): noch einmal
//!    `process_unplaceable_rows`, dann je Spieler `score_penalty` (Strafleiste
//!    plus Startspielerstein als EINE Summe, `round_end.rs` Z.447-458) und EIN
//!    `apply_score(pen)`, das bei 0 klemmt (`board.rs` `apply_score`,
//!    `score = max(score + delta, 0)`).
//!
//! Die Untergrenze 0 greift also EINMAL je Abrechnung, auf die Summe aller
//! Abzuege, und zwar NACH den Tiling-Punkten der Runde. Der wahre Stand nach
//! der Abrechnung ist `max(S + T + pen, 0)` mit S = angezeigter Stand jetzt,
//! T >= 0 = noch ausstehende Tiling-Punkte dieser Runde, pen <= 0 = Abzug.
//!
//! # Buchung OHNE Klemmung (Nutzer-Entscheid 2026-12-02)
//!
//! Gebucht wird der rohe Abzug `d = pen`, also `m_now`-Anteil `S + pen`, auch wenn
//! das unter 0 liegt. Begruendung: verbucht ist nur, was feststeht. S (bereits
//! geklemmte Vergangenheit) und pen (sichere Abzuege) stehen fest; OB die
//! Untergrenze 0 am Rundenende greift, haengt an den noch ausstehenden
//! Tiling-Punkten T und ist damit ein kuenftiges, unsicheres Ereignis. Es gehoert
//! in den geschaetzten Rest: dort ist die Klemmung immer ein nichtnegativer
//! Aufschlag `max(0, -(S + T + pen))`, den der Kopf ueber alle Zustaende mit hohem
//! Abzug lernt. Die fruehere Fassung `max(pen, -S)` nahm die Klemmung vorweg und
//! buchte damit Unsicheres. Ein Stand unter 0 in m_now stoert nicht: m_now ist eine
//! Differenz, und die Auslese `E[u] = sum p_k u(m_now + k)` braucht keinen Stand
//! ueber 0; das Ziel M* bleibt der GEKLEMMTE Endstand
//! (`corpus_dataset.effective_margin_of_step`).
//!
//! # Sicher heisst: nur durch eigene kuenftige Zuege groesser
//!
//! Heute unplatzierbare Reihen bleiben es: ihre Kuppelreihe hat keinen freien
//! Plattenplatz mehr (`find_unplaceable_rows`), und offene passende Felder
//! entstehen nicht neu. Eine volle Reihe darf im Tiling nur auf ihre eigenen
//! zwei Felder der Kuppelzeile (`row_has_open_matching_slot`, `space_row =
//! row_idx % 2`), die Nachbarreihe kann sie ihr also nicht wegnehmen
//! (HERLEITUNG aus dem Code, Test `booked_penalty_matches_settlement_over_random_games`).
//! Im Drafting kann der Abzug nur noch WACHSEN (weitere Fliesen auf die
//! Strafleiste oder in eine unplatzierbare Reihe, Startspielerstein nehmen);
//! das sind kuenftige Zuege und bleiben Rest
//! (Test `booked_penalty_matches_settlement_over_random_games`).
//!
//! # Phasen
//!
//! Gebucht wird nur in `Phase::Drafting` und `Phase::Tiling`. In allen anderen
//! Phasen ist entweder nichts offen (Startsetzung vor Runde 1) oder die
//! Abrechnung schon im Stand (`End`/`Final` nach Runde 5; nach Runde 1-4 steht
//! der naechste Zustand wieder im Drafting mit leerer Strafleiste und ohne
//! Startspielerstein, `score_penalty` raeumt ihn). Dort ist der Wert 0 und m_now
//! unveraendert. Runde 5 wird wie jede andere Runde gebucht.
//!
//! # Abgrenzung zur Suche
//!
//! `net_mcts.rs` `floor_penalties` rechnet Strafleiste und
//! `projected_unplaceable_penalty` fuer die Suchkorrektur. Diese Datei aendert
//! daran NICHTS. Zwei Unterschiede: hier zaehlt der Startspielerstein mit, und
//! die unplatzierbaren Reihen zaehlen ihre ECHTEN Fliesen (ohne Phantome aus
//! Bonuschips), wie `process_unplaceable_rows` sie tatsaechlich verschiebt;
//! `projected_unplaceable_penalty` zaehlt `tiles.len()` mit Phantomen.
//!
//! # Netzeingang (breitenerkannt, Muster Ast C `chip_memory.rs`)
//!
//! Zwei Werte ganz hinten im Flachvektor, HINTER dem Chip-Gedaechtnis:
//! `[d_ego / 100, d_opp / 100]`, Ego = `state.current_player` wie der
//! Spielerblock (`features.rs` Abschnitt 5), Skala wie die Punkte-Spalten
//! (`score / 100`). Werte in [-0,12, 0].
//!
//! Skalen-Umbau g2-b13 (`input_rescale.rs`): der Block bleibt hier IMMER
//! `/100`. Ein Netz mit Kennung `v1` rechnet ihn in seinem Graphen auf `/12`
//! um (Faktor 100/12); nur der native Pfad (`entity_infer.rs`) spiegelt das.
//!
//! | Flach-Breite | Inhalt |
//! |---|---|
//! | 888 + 2 = 890 | Basis + dieser Block |
//! | 936 + 2 = 938 | Basis + E4 + dieser Block |
//! | 918 + 2 = 920 | Basis + Chip-Gedaechtnis + dieser Block |
//! | 966 + 2 = 968 | Basis + E4 + Chip-Gedaechtnis + dieser Block |
//! | 1187/1235/1217/1265 + 2 | dasselbe mit Zwischenstufen-Block |
//!
//! Wie bei Ast C entscheidet die ENGINE an der Flach-Breite des Modells
//! ([`margin_booked_wanted`], `pending_stage::flat_blocks`), nicht an einem
//! Knopf. Der Knopf `MOSAIC_MARGIN_NOW_BOOKED` wirkt nur in Python
//! (`engine/py/margin_booked_features.py`). Jede bisherige Breite bekommt Wert
//! fuer Wert denselben Puffer wie vorher (Test
//! `features::tests::flat_blocks_without_chip_memory_or_margin_booked_are_unchanged`).
//! Der Margin-Kopf liest m_now an diesen Breiten mit Buchung
//! (`entity_infer.rs` `margin_now_from_flat`, Python
//! `Mosaic2DNet.margin_now_from_flat`).

use serde_json::Value;

use crate::board::{PlayerBoard, BROKEN_PENALTIES, FIRST_PLAYER_MARKER_PENALTY, MAX_BROKEN};
use crate::state::{GameState, Phase};

/// Breite des Blocks (Ego, Gegner).
pub const MARGIN_BOOKED_VALUES: usize = 2;
/// Skala der Werte im Flachvektor, dieselbe wie die Punkte-Spalten
/// (`features.rs` Spielerblock, `score / 100`; Python `config.FLAT_SCORE_SCALE`).
pub const MARGIN_BOOKED_SCALE: f32 = 100.0;

/// Die acht Flach-Breiten mit diesem Block (Tabelle im Modulkopf): jede
/// Bestandsbreite plus 2.
pub const MARGIN_BOOKED_WIDTHS: [usize; 8] = [
    crate::features::INPUT_SIZE + MARGIN_BOOKED_VALUES,
    crate::supply_demand::SUPPLY_DEMAND_INPUT_SIZE + MARGIN_BOOKED_VALUES,
    crate::chip_memory::CHIP_MEMORY_WIDTHS[0] + MARGIN_BOOKED_VALUES,
    crate::chip_memory::CHIP_MEMORY_WIDTHS[1] + MARGIN_BOOKED_VALUES,
    crate::pending_stage::PENDING_STAGE_ONLY_INPUT_SIZE + MARGIN_BOOKED_VALUES,
    crate::pending_stage::PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE + MARGIN_BOOKED_VALUES,
    crate::chip_memory::CHIP_MEMORY_WIDTHS[2] + MARGIN_BOOKED_VALUES,
    crate::chip_memory::CHIP_MEMORY_WIDTHS[3] + MARGIN_BOOKED_VALUES,
];

const _: () = assert!(MARGIN_BOOKED_VALUES == 2, "Layout im Modulkopf nachziehen");

/// Verlangt ein Modell mit dieser Flach-Breite den Block? Nur an den acht
/// exakten Breiten aus [`MARGIN_BOOKED_WIDTHS`] (kein `>=`).
pub fn margin_booked_wanted(flat_width: usize) -> bool {
    MARGIN_BOOKED_WIDTHS.contains(&flat_width)
}

/// Wie [`margin_booked_wanted`], fuer die MODELL-Breite: erkennt zusaetzlich die vier
/// Breiten der S4-Variante ohne Loeser-Werte (798, 846, 828, 876;
/// `features::solver_free_legacy_width`). Die Buchungsspalten sind in beiden Faellen die
/// letzten zwei Werte der Modellbreite. Aufrufer: Margin-Kopf (`entity_infer.rs`) und
/// Eingangs-Umrechnung (`input_rescale.rs`), die an der Modellbreite entscheiden.
pub fn margin_booked_wanted_for_model(flat_width: usize) -> bool {
    margin_booked_wanted(crate::features::solver_free_legacy_width(flat_width).unwrap_or(flat_width))
}

/// Echte Fliesen (ohne Bonuschip-Phantome) der heute unplatzierbaren Reihen,
/// genau die Menge, die `round_end::process_unplaceable_rows` auf die
/// Strafleiste legen wuerde.
fn unplaceable_real_tiles(p: &PlayerBoard) -> usize {
    crate::round_end::find_unplaceable_rows(p)
        .iter()
        .map(|&ri| {
            let line = &p.pattern_lines[ri];
            line.tiles.len().saturating_sub(line.phantom_count)
        })
        .sum()
}

/// Roher Abzug der naechsten Rundenabrechnung (<= 0, ohne Untergrenze):
/// belegte Strafleiste plus die Fliesen heute unplatzierbarer Reihen (zusammen
/// hoechstens `MAX_BROKEN` Plaetze) plus Startspielerstein. Phasenunabhaengig;
/// die Phasenregel steht in [`pending_settlement_deduction`].
pub fn pending_settlement_penalty(p: &PlayerBoard) -> i32 {
    let occupied = (p.broken_tiles.len() + unplaceable_real_tiles(p)).min(MAX_BROKEN);
    let floor: i32 = BROKEN_PENALTIES[..occupied].iter().sum();
    let marker = if p.holds_first_player_marker { FIRST_PLAYER_MARKER_PENALTY } else { 0 };
    floor + marker
}

/// Gebuchter Abzug (<= 0) von `player` in diesem Zustand: in Drafting und
/// Tiling der rohe `pending_settlement_penalty` OHNE Klemmung (Begruendung im
/// Modulkopf), sonst 0.
pub fn pending_settlement_deduction(state: &GameState, player: usize) -> i32 {
    match state.phase {
        Phase::Drafting | Phase::Tiling => {}
        _ => return 0,
    }
    let p = &state.players[player];
    pending_settlement_penalty(p)
}

/// Gebuchte Abzuege beider Spieler, nach Spielerindex.
pub fn pending_settlement_deductions(state: &GameState) -> [i32; 2] {
    [pending_settlement_deduction(state, 0), pending_settlement_deduction(state, 1)]
}

fn values_from_deductions(d: [i32; 2], current_player: usize) -> Vec<f32> {
    let ego = current_player;
    let opp = 1 - current_player;
    vec![d[ego] as f32 / MARGIN_BOOKED_SCALE, d[opp] as f32 / MARGIN_BOOKED_SCALE]
}

/// Der Block aus dem `GameState` (Suchpfad, `features::append_flat_blocks`).
pub fn margin_booked_values_direct(state: &GameState) -> Vec<f32> {
    values_from_deductions(pending_settlement_deductions(state), state.current_player)
}

/// Gebuchte Abzuege nach Spielerindex aus einem Record-Zustand
/// (`serialize::state_to_json`). Liest `phase` und `players[]` mit dem
/// Deserialisierer von `json_to_state` (`serialize::player_from_json`), also
/// dieselben Felder, aus denen die Suche einen Zustand wieder aufbaut.
pub fn pending_settlement_deductions_from_json(v: &Value) -> Result<[i32; 2], String> {
    let phase_str = v.get("phase").and_then(|x| x.as_str()).ok_or_else(|| "phase fehlt".to_string())?;
    let phase = crate::serialize::phase_from_str(phase_str)?;
    let players = v.get("players").and_then(|x| x.as_array()).ok_or_else(|| "players fehlt".to_string())?;
    if players.len() != 2 {
        return Err(format!("players: {} Eintraege, erwartet 2", players.len()));
    }
    let mut out = [0i32; 2];
    if !matches!(phase, Phase::Drafting | Phase::Tiling) {
        return Ok(out);
    }
    for (pi, pj) in players.iter().enumerate() {
        let p = crate::serialize::player_from_json(pj).map_err(|e| format!("players[{pi}]: {e}"))?;
        out[pi] = pending_settlement_penalty(&p);
    }
    Ok(out)
}

/// Der Block aus einem Record-Zustand, fuer den Python-Encoder
/// (`lib.rs` `margin_booked_values_from_json`). Ego wie der Spielerblock des
/// JSON-Pfads (`features.rs` `state_to_features`, Feld `current_player`).
pub fn margin_booked_values_from_json(v: &Value) -> Result<Vec<f32>, String> {
    let d = pending_settlement_deductions_from_json(v)?;
    let cp = v
        .get("current_player")
        .and_then(|x| x.as_u64())
        .ok_or_else(|| "current_player fehlt".to_string())? as usize;
    if cp > 1 {
        return Err(format!("current_player {cp} ausserhalb 0..1"));
    }
    Ok(values_from_deductions(d, cp))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{drafting_actions, Game, TilingMove};
    use crate::serialize::state_to_json;
    use crate::state::setup_new_game;
    use crate::tiling_solver::TilingStep;
    use rand::rngs::StdRng;
    use rand::seq::IndexedRandom;
    use rand::SeedableRng;

    /// Ganze Zufallspartie (Muster `chip_memory.rs` Tests): Drafting zufaellig,
    /// Tiling ueber den Heuristik-Loeser. Liefert die Zustandsfolge; Paar
    /// (i, i+1) ist ein Schritt.
    fn random_full_game_states(seed: u64) -> Vec<GameState> {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = Game { state: setup_new_game(["P1".into(), "P2".into()], 0, &mut rng) };
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        let mut out = vec![game.state.clone()];
        for _ in 0..4000 {
            match game.state.phase {
                Phase::Drafting => {
                    let actions = drafting_actions(&game.state);
                    let Some(a) = actions.choose(&mut rng).cloned() else { break };
                    game.apply_drafting(&a).expect("Aktion aus drafting_actions");
                }
                Phase::Tiling => {
                    let pi = game.state.current_player;
                    match crate::self_play::resolve_tiling_step(&game.state, pi, None) {
                        TilingStep::Place(ta) => {
                            game.apply_single_tiling(pi, &ta).expect("Loeser-Zug");
                        }
                        TilingStep::Chips { row, chips } => {
                            crate::round_end::apply_bonus_chips_with(&mut game.state.players[pi], row, &chips);
                        }
                        TilingStep::End => {
                            game.apply_tiling(&TilingMove::EndTiling { player: pi }, &mut rng).expect("EndTiling");
                        }
                    }
                }
                _ => break,
            }
            out.push(game.state.clone());
        }
        out
    }

    /// Schritt i -> i+1 ist die Rundenabrechnung (`execute_end_tiling`).
    fn is_settlement_step(before: &GameState, after: &GameState) -> bool {
        before.phase == Phase::Tiling
            && (after.round_number != before.round_number || matches!(after.phase, Phase::End | Phase::Final))
    }

    #[test]
    fn widths_and_layout() {
        assert_eq!(MARGIN_BOOKED_WIDTHS, [890, 938, 920, 968, 1189, 1237, 1219, 1267]);
        for w in [888usize, 936, 918, 966, 1187, 1235, 1217, 1265, 884, 889, 891, 919, 921] {
            assert!(!margin_booked_wanted(w), "Breite {w}");
        }
        // Keine Breite mit Buchung ist zugleich eine Chip-Breite oder eine
        // Bestandsbreite (sonst waere die Erkennung mehrdeutig).
        for w in MARGIN_BOOKED_WIDTHS {
            assert!(!crate::chip_memory::chip_memory_wanted(w), "Breite {w}");
            assert!(!crate::pending_stage::pending_stage_wanted(w), "Breite {w}");
        }
    }

    #[test]
    fn pending_penalty_and_deduction_units() {
        let mut p = PlayerBoard::new(0, "P");
        assert_eq!(pending_settlement_penalty(&p), 0);
        p.broken_tiles = vec![crate::tile::TileColor::NORMAL[0]; 2];
        assert_eq!(pending_settlement_penalty(&p), -3);
        p.holds_first_player_marker = true;
        assert_eq!(pending_settlement_penalty(&p), -5);
        p.broken_tiles = vec![crate::tile::TileColor::NORMAL[0]; 4];
        assert_eq!(pending_settlement_penalty(&p), -12);
        // --- frueher eigener Test `deduction_is_unclamped_and_respects_the_phase` ---
        {
            let mut rng = StdRng::seed_from_u64(7);
            let mut s = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
            s.phase = Phase::Drafting;
            s.players[0].broken_tiles = vec![crate::tile::TileColor::NORMAL[0]; 3];
            s.players[0].score = 10;
            assert_eq!(pending_settlement_deduction(&s, 0), -6);
            s.players[0].score = 4;
            assert_eq!(pending_settlement_deduction(&s, 0), -6, "ohne Klemmung: auch unter den angezeigten Stand");
            for ph in [Phase::StartPlacement, Phase::Scoring, Phase::End, Phase::Final] {
                s.phase = ph;
                assert_eq!(pending_settlement_deduction(&s, 0), 0, "{ph:?}: Abrechnung offen nur in Drafting/Tiling");
            }
            s.phase = Phase::Tiling;
            assert_eq!(pending_settlement_deduction(&s, 0), -6);
        }
    }

    /// Kern: unmittelbar vor der Abrechnung ist der gebuchte Abzug EXAKT die
    /// ungeklemmte Aenderung durch `execute_end_tiling`; der angezeigte Stand danach
    /// ist `max(S + d, 0)` (die Klemmung liegt im Rest, nicht in der Buchung).
    #[test]
    fn booked_penalty_matches_settlement_over_random_games() {
        let mut settlements = 0usize;
        let mut nonzero = 0usize;
        let mut clamped = 0usize;
        for seed in 0..20u64 {
            let states = random_full_game_states(5000 + seed);
            for w in states.windows(2) {
                let (before, after) = (&w[0], &w[1]);
                if !is_settlement_step(before, after) {
                    continue;
                }
                for pi in 0..2 {
                    let pb = &before.players[pi];
                    let pa = &after.players[pi];
                    let raw = pending_settlement_penalty(pb);
                    let d = pending_settlement_deduction(before, pi);
                    assert_eq!(
                        pa.score_unclamped - pb.score_unclamped,
                        raw,
                        "seed {seed}, Runde {}, Spieler {pi}: roher Abzug",
                        before.round_number
                    );
                    assert_eq!(d, raw, "seed {seed}, Runde {}, Spieler {pi}: Buchung = roher Abzug", before.round_number);
                    assert_eq!(pa.score, (pb.score + d).max(0), "seed {seed}, Runde {}, Spieler {pi}: Stand danach", before.round_number);
                    settlements += 1;
                    if raw != 0 {
                        nonzero += 1;
                    }
                    if pb.score + d < 0 {
                        clamped += 1;
                    }
                }
            }
        }
        assert!(settlements > 100, "zu wenige Abrechnungen: {settlements}");
        assert!(nonzero > 20, "zu wenige Abrechnungen mit Abzug: {nonzero}");
        let _ = clamped; // Zufallspartien klemmen selten; zaehlt die Faelle, in denen die Untergrenze greift.
        // --- frueher eigener Test `tiling_penalty_is_constant_until_settlement` ---
        // Im Tiling aendert sich der rohe Abzug bis zur Abrechnung nicht mehr
        // (keine neuen Strafleisten-Fliesen, keine neu unplatzierbaren Reihen,
        // Startspielerstein fest). Damit ist die Buchung im Tiling exakt.
        {
            let mut checked = 0usize;
            for seed in 0..20u64 {
                let states = random_full_game_states(6000 + seed);
                let mut pending: Vec<(usize, [i32; 2])> = Vec::new();
                for (i, w) in states.windows(2).enumerate() {
                    let (before, after) = (&w[0], &w[1]);
                    if before.phase == Phase::Tiling {
                        pending.push((i, [
                            pending_settlement_penalty(&before.players[0]),
                            pending_settlement_penalty(&before.players[1]),
                        ]));
                    }
                    if is_settlement_step(before, after) {
                        let actual = [
                            after.players[0].score_unclamped - before.players[0].score_unclamped,
                            after.players[1].score_unclamped - before.players[1].score_unclamped,
                        ];
                        for (j, raw) in pending.drain(..) {
                            assert_eq!(raw, actual, "seed {seed}, Zustand {j}, Runde {}", before.round_number);
                            checked += 1;
                        }
                    }
                }
            }
            assert!(checked > 500, "zu wenige Tiling-Zustaende: {checked}");
        }
        // --- frueher eigener Test `drafting_penalty_never_exceeds_settlement` ---
        // Im Drafting kann der Abzug bis zur Abrechnung nur WACHSEN: der gebuchte
        // Teil ist sicher, der Zuwachs kommt aus kuenftigen Zuegen (Rest).
        {
            let mut checked = 0usize;
            for seed in 0..20u64 {
                let states = random_full_game_states(7000 + seed);
                let mut pending: Vec<(usize, [i32; 2])> = Vec::new();
                for (i, w) in states.windows(2).enumerate() {
                    let (before, after) = (&w[0], &w[1]);
                    if before.phase == Phase::Drafting {
                        pending.push((i, [
                            pending_settlement_penalty(&before.players[0]),
                            pending_settlement_penalty(&before.players[1]),
                        ]));
                    }
                    if is_settlement_step(before, after) {
                        for (j, raw) in pending.drain(..) {
                            for pi in 0..2 {
                                let actual = after.players[pi].score_unclamped - before.players[pi].score_unclamped;
                                assert!(
                                    raw[pi] >= actual,
                                    "seed {seed}, Zustand {j}, Spieler {pi}: gebucht {} schaerfer als die Abrechnung {actual}",
                                    raw[pi]
                                );
                            }
                            checked += 1;
                        }
                    }
                }
            }
            assert!(checked > 500, "zu wenige Drafting-Zustaende: {checked}");
        }
    }

    #[test]
    fn json_path_matches_direct_path() {
        let mut checked = 0usize;
        let mut nonzero = 0usize;
        for seed in 0..6u64 {
            for s in random_full_game_states(8000 + seed) {
                let j = state_to_json(&s, true);
                let direct_d = pending_settlement_deductions(&s);
                assert_eq!(pending_settlement_deductions_from_json(&j).expect("Record-Pfad"), direct_d);
                let direct = margin_booked_values_direct(&s);
                assert_eq!(margin_booked_values_from_json(&j).expect("Record-Pfad"), direct);
                assert_eq!(direct.len(), MARGIN_BOOKED_VALUES);
                assert!(direct.iter().all(|x| (-0.12..=0.0).contains(x)), "Wertebereich [-0,12, 0]: {direct:?}");
                if direct_d != [0, 0] {
                    nonzero += 1;
                }
                checked += 1;
            }
        }
        assert!(checked > 500, "zu wenige Zustaende: {checked}");
        assert!(nonzero > 50, "zu wenige Zustaende mit offenem Abzug: {nonzero}");
    }

    #[test]
    fn values_are_ego_first() {
        let mut rng = StdRng::seed_from_u64(11);
        let mut s = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
        s.phase = Phase::Drafting;
        s.players[0].score = 20;
        s.players[1].score = 20;
        s.players[1].holds_first_player_marker = true;
        s.current_player = 0;
        assert_eq!(margin_booked_values_direct(&s), vec![0.0, -2.0 / 100.0]);
        s.current_player = 1;
        assert_eq!(margin_booked_values_direct(&s), vec![-2.0 / 100.0, 0.0]);
    }
}
