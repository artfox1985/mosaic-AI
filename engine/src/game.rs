//! Spielsteuerung (Orchestrierung) — Port von engine/game.py.
//!
//! Schritt 5: Tiling-Phase (Aktionen, Validierung, Ausführung, Scoring),
//! Rundenende-Strafen und Rundenwechsel. Die scoring-tile-Endwertung
//! (engine/scoring.py) folgt als eigenes Modul in Schritt 6.

use rand::Rng;

use crate::execution::{execute_move, execute_move_with_moon, finish_moon_placement};
use crate::moves::{
    Action, DomeDicePin, DomeDiceSource, DrawFromStackMove, Move, PendingDomeChoice, PendingMoonOrder,
    PendingReturnOrder, PlaceDomeTileMove, TakeBonusChipMove, TakeSource,
};
use crate::tile::TileColor;
use crate::round_end::{
    apply_bonus_chips_to_row, execute_full_tiling, generate_tiling_actions,
    process_unplaceable_rows, score_penalty, validate_tiling_action, TilingAction,
};
use crate::scoring::{calculate_end_scoring, EndScoring};
use crate::state::{setup_new_game, setup_new_round, GameState, Phase, NUM_PLAYERS, NUM_ROUNDS};
use crate::validation::{generate_valid_moves, validate_move, validate_moon_take};

/// Zug der Tiling-Phase — Port der dict-Move-Typen aus engine/game.py.apply().
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TilingMove {
    /// Einen Stein aus einer vollen Musterreihe auf die Kuppel legen.
    Place(TilingAction),
    /// Eine Reihe mit Bonusplättchen komplettieren (`use_chips`).
    UseChips { player: usize, pattern_row: usize },
    /// Tiling für einen Spieler beenden (`end_tiling`).
    EndTiling { player: usize },
}

// ── Dome-Zug ────────────────────────────────────────────────────────────────

pub fn validate_dome_move(state: &GameState, m: &PlaceDomeTileMove) -> Option<String> {
    let player = &state.players[state.current_player];
    if !player.can_place_dome_tile(state.round_number) {
        if state.round_number >= 5 {
            return Some("In Runde 5 werden keine Kuppeln mehr gelegt.".into());
        }
        if player.dome_tiles_placed_this_round >= 2 {
            return Some(format!("{} hat bereits 2 Kuppeln diese Runde gelegt.", player.name));
        }
        return Some("Das 3×3-Raster ist bereits voll.".into());
    }
    if player.has_unplaced_start_tile() {
        return Some("Die Startkuppel muss als erstes (in der Startphase) gelegt werden.".into());
    }
    let tile = match state.dome_display.iter().find(|t| t.tile_id == m.dome_tile_id) {
        Some(t) => t,
        None => return Some(format!("Kuppel {} liegt nicht in der offenen Ablage.", m.dome_tile_id)),
    };
    if m.slot_row > 2 || m.slot_col > 2 {
        return Some(format!("Ungültiger Slot ({},{}).", m.slot_row, m.slot_col));
    }
    if state.players[state.current_player].dome_grid.dome_slots[m.slot_row][m.slot_col].is_some() {
        return Some(format!("Slot ({},{}) ist bereits belegt.", m.slot_row, m.slot_col));
    }
    // Code-Review 2026-09-26 Befund 1: die Rotation wurde hier nie geprueft,
    // `execute_dome_move` scheiterte an ihr erst NACH der Entnahme aus der
    // Ablage (Platte weg, Wahl haengend). Erzeugte Kandidaten tragen nur
    // 0/90/180/270 (`dome_slot_rotation_candidates`) und bleiben unberuehrt;
    // abgewiesen wird nur, was ueber die API von aussen kommt.
    if let Err(e) = tile.check_rotation(m.rotation) {
        return Some(e);
    }
    None
}

/// Befund 1 (Code-Review 2026-09-26): alles, woran das Legen einer Kuppelplatte
/// NACH ihrer Entnahme (Ablage bzw. gezogene Platten) noch scheitern kann, wird
/// VORHER geprueft -- dieselben Bedingungen wie `DomeTile::apply_rotation`,
/// `DomeGrid::place_dome_tile`, `register_dome_placement` und
/// `use_player_token`, die danach ohne Fehler durchlaufen. Fuer jeden Zug, den
/// die Validatoren durchlassen, ist das ein No-Op; es schuetzt nur Aufrufer,
/// die `execute_*` ohne vorherige Validierung rufen.
fn check_dome_commit(
    state: &GameState,
    tile: &crate::dome::DomeTile,
    rotation: u32,
    slot_row: usize,
    slot_col: usize,
) -> Result<(), String> {
    tile.check_rotation(rotation)?;
    if slot_row > 2 || slot_col > 2 {
        return Err(format!("Ungültiger Slot ({slot_row},{slot_col})."));
    }
    let player = &state.players[state.current_player];
    if player.dome_grid.dome_slots[slot_row][slot_col].is_some() {
        return Err(format!("Slot ({slot_row},{slot_col}) ist bereits belegt."));
    }
    // `can_place_dome_tile` deckt Runde 5, das 2-Platten-Limit
    // (`register_dome_placement`) und das volle Raster ab,
    // `has_used_all_tokens` die Bedingungen von `use_player_token`.
    if !player.can_place_dome_tile(state.round_number) || player.has_used_all_tokens(state.round_number) {
        return Err(format!("{} kann in dieser Runde keine Kuppelplatte mehr legen.", player.name));
    }
    Ok(())
}

pub fn execute_dome_move(state: &mut GameState, m: &PlaceDomeTileMove) -> Result<(), String> {
    let idx = state
        .dome_display
        .iter()
        .position(|t| t.tile_id == m.dome_tile_id)
        .ok_or("Kuppel nicht im Display")?;
    // Befund 1: erst pruefen, dann entnehmen.
    check_dome_commit(&*state, &state.dome_display[idx], m.rotation, m.slot_row, m.slot_col)?;
    let mut tile = state.dome_display.remove(idx);
    tile.apply_rotation(m.rotation)?;
    let pi = state.current_player;
    state.players[pi]
        .dome_grid
        .place_dome_tile(tile, m.slot_row, m.slot_col)?;
    state.players[pi].register_dome_placement()?;
    state.players[pi].use_player_token(state.round_number)?;
    let (name, tokens) = {
        let p = &state.players[pi];
        (p.name.clone(), p.player_tokens_used)
    };
    state.log_event(format!(
        "{name}: Kachel {} → Slot ({},{}) rot={}° [Plättchen {tokens}/2]",
        m.dome_tile_id, m.slot_row, m.slot_col, m.rotation
    ));
    Ok(())
}

/// Rotationen, die für diese (Kachel, Slot)-Kombination tatsächlich legal
/// sind. Seit Befund 1 (Code-Review 2026-09-26) prüft `validate_dome_move`
/// die Rotation mit (`DomeTile::check_rotation`); für die vier Standardwinkel
/// auf einer frisch gezogenen, unbefüllten Kachel ist das nie ein Fehler --
/// daher aktuell immer alle 4, aber als echter Filter geschrieben statt
/// hartkodiert, falls künftige Regeln Rotation doch einschränken.
fn dome_slot_rotation_candidates(
    state: &GameState,
    dome_tile_id: usize,
    slot_row: usize,
    slot_col: usize,
) -> Vec<u32> {
    [0u32, 90, 180, 270]
        .into_iter()
        .filter(|&rotation| {
            let m = PlaceDomeTileMove { dome_tile_id, slot_row, slot_col, rotation };
            validate_dome_move(state, &m).is_none()
        })
        .collect()
}

/// Baustein B Stufe 1: eine Kachel aus dem offenen Display + Slot wählen.
/// Ein Kandidat je (Kachel, Slot)-Paar, das mindestens eine legale Rotation
/// hat (verhindert Sackgassen in Stufe 2) -- `rotation` im zurückgegebenen
/// Move ist Platzhalter (siehe `Action::ChooseDomeSlot`).
pub fn generate_dome_moves(state: &GameState) -> Vec<PlaceDomeTileMove> {
    let player = &state.players[state.current_player];
    if !player.can_place_dome_tile(state.round_number) || player.has_unplaced_start_tile() {
        return Vec::new();
    }
    let empty_slots = player.dome_grid.empty_slots();
    let mut moves = Vec::new();
    for tile in &state.dome_display {
        for &(sr, sc) in &empty_slots {
            if !dome_slot_rotation_candidates(state, tile.tile_id, sr, sc).is_empty() {
                moves.push(PlaceDomeTileMove {
                    dome_tile_id: tile.tile_id,
                    slot_row: sr,
                    slot_col: sc,
                    rotation: 0,
                });
            }
        }
    }
    moves
}

// ── Stapel-Zug (Aktion A) ─────────────────────────────────────────────────────
//
// Zwei Schritte, wie im Regelwerk: (1) `DrawStackPeek` -- eine weitere
// verdeckte Platte ziehen (−1 Pkt), Rückseite zeigt nur den TYP (Wild/
// Special, siehe DomeTile::is_special_type), nicht die Farbanordnung. Beendet
// den Zug NICHT, beliebig oft wiederholbar. (2) `DrawStack` -- aufhören,
// eine der bisher gezogenen Platten (state.pending_stack_draw) wählen und
// platzieren, Rest zurück unter den Stapel. Solange ein Zieh-Vorgang läuft
// (pending_stack_draw nicht leer), sind KEINE anderen Drafting-Aktionen
// erlaubt (siehe drafting_actions) -- Aktion A ist ein durchgängiger Zug.

/// Schritt 1: darf gerade (noch) verdeckt gezogen werden?
pub fn validate_draw_stack_peek(state: &GameState) -> Option<String> {
    let player = &state.players[state.current_player];
    if state.round_number >= 5 {
        return Some("In Runde 5 werden keine Kuppelplatten mehr gelegt.".into());
    }
    // Token-/Platz-Check nur vor dem ERSTEN Zug eines Vorgangs -- danach ist
    // der Vorgang schon "im Gange" und muss zu Ende geführt werden (Slots
    // können sich währenddessen nicht ändern, da keine andere Aktion erlaubt ist).
    if state.pending_stack_draw.is_empty() {
        if player.has_used_all_tokens(state.round_number) {
            return Some(format!("{} hat bereits beide Spielerplättchen genutzt.", player.name));
        }
        if !player.can_place_dome_tile(state.round_number) {
            return Some("Das 3×3-Raster ist bereits voll.".into());
        }
    }
    // Regelbuch: Weiterziehen darf beliebig oft wiederholt werden (je Ziehung
    // -1 Pkt, Score klemmt bei 0). Bei 0 Punkten ist Weiterziehen also WIRKLICH
    // gratis, bis der Stapel leer ist. Die frühere Hausregel "nur so viele
    // Ziehungen wie Punkte" wurde per Nutzer-Entscheidung (Vollaudit
    // 2026-07-21) entfernt. R6-Nachtrag (Paket 3, 2026-07-22): `execute_draw_
    // stack_peek` nutzt `apply_paid_cost` statt `apply_score` -- anders als
    // bei STRAFEN (Fund 7) bleibt `score_unclamped` bei diesem Kauf nie
    // negativ, die Gratis-Ziehung kostet auch im Trainingslabel wirklich 0.
    if state.dome_tile_pool.is_empty() {
        return Some("Kein Stapel mehr vorhanden.".into());
    }
    // K2: nach dem Aufhoeren wird nicht weitergezogen. Bei Tor aus ist das
    // Flag nie gesetzt (Bestand).
    if state.stack_draw_stopped {
        return Some("Bereits aufgehoert zu ziehen -- jetzt eine gezogene Platte waehlen.".into());
    }
    None
}

pub fn execute_draw_stack_peek(state: &mut GameState) -> Result<(), String> {
    if let Some(e) = validate_draw_stack_peek(state) {
        return Err(e);
    }
    let pi = state.current_player;
    // R6-Nachtrag (Paket 3, 2026-07-22): eine weitere Stapel-Ziehung ist ein
    // KAUF (−1 Pkt), keine Strafe -- bei 0 Punkten laut Regelbuch wirklich
    // gratis, siehe `apply_paid_cost`-Kommentar (Abgrenzung zu Fund 7).
    state.players[pi].apply_paid_cost(-1);
    // Wissensstand nachziehen, BEVOR die Platte weg ist (par.7 Variante A):
    // ist das unbekannte Praefix leer, frisst die Ziehung eine Position des
    // aeltesten bekannten Blocks.
    // K3: Herkunft VOR dem Ziehen feststellen (danach hat
    // `note_dome_pool_draw_from_top` den Block schon gekuerzt). Bekannt ist die
    // Platte nur, wenn sie aus dem EIGENEN Rueckgabeblock kommt.
    let known = state.dome_pool_top_returner() == Some(pi);
    if state.pending_stack_draw.is_empty() {
        state.clear_stack_draw_meta();
    }
    state.note_dome_pool_draw_from_top();
    let tile = state.dome_tile_pool.remove(0);
    let typ = if tile.is_special_type() { "Special" } else { "Wild" };
    // Parallelitaet herstellen, falls ein Aufrufer `pending_stack_draw` von
    // Hand gefuellt hat (Tests, Alt-JSON): fehlende Eintraege = unbekannt.
    state.pending_stack_draw_known.resize(state.pending_stack_draw.len(), false);
    state.pending_stack_draw.push(tile);
    state.pending_stack_draw_known.push(known);
    let (name, score, n) = {
        let p = &state.players[pi];
        (p.name.clone(), p.score, state.pending_stack_draw.len())
    };
    state.log_event(format!(
        "📦 {name}: {n}. Kachel vom Stapel gezogen (Rückseite: {typ}) −1 Pkt → {score} Gesamt"
    ));
    Ok(())
}

/// Schritt 2: eine der gezogenen Platten wählen und platzieren.
pub fn validate_draw_from_stack(state: &GameState, m: &DrawFromStackMove) -> Option<String> {
    if state.pending_stack_draw.is_empty() {
        return Some("Kein laufender Stapel-Zug -- zuerst ziehen.".into());
    }
    if !state.pending_stack_draw.iter().any(|t| t.tile_id == m.chosen_id) {
        return Some(format!("Kachel {} nicht unter den gezogenen.", m.chosen_id));
    }
    let player = &state.players[state.current_player];
    // BUGFIX (2026-08-02, Folgefund zum Live-Server-Haenger-Bugfix): fehlte
    // hier bisher, obwohl `validate_dome_move` (Ablage-Variante) exakt diesen
    // Check hat -- Asymmetrie zwischen beiden Kuppel-Erwerbswegen. Ohne
    // diesen Check bot `draw_stack_slot_rotation_candidates` (nutzt diese
    // Funktion als Filter) Rotationen an, die `execute_draw_from_stack`
    // spaeter GARANTIERT ablehnt (`register_dome_placement` prueft das
    // 2-Kacheln-Limit erst zur Ausfuehrungszeit) -- ein Kandidat, den
    // `drafting_actions()` als "legal" auswies, konnte also nie erfolgreich
    // angewendet werden. Reproduziert (Live-Log-Untersuchung): nach der nun
    // behobenen Zustandskorruption (`apply_drafting`s Pending-Guard) erbte
    // ein Spieler, der sein Limit bereits erreicht hatte, eine verwaiste
    // `pending_stack_draw`-Kachel -- die Rotationswahl schlug dadurch mit
    // "hat bereits 2 Kacheln diese Runde gelegt" fehl, obwohl sie als legaler
    // Kandidat angeboten worden war.
    if !player.can_place_dome_tile(state.round_number) {
        if state.round_number >= 5 {
            return Some("In Runde 5 werden keine Kuppeln mehr gelegt.".into());
        }
        if player.dome_tiles_placed_this_round >= 2 {
            return Some(format!("{} hat bereits 2 Kuppeln diese Runde gelegt.", player.name));
        }
        return Some("Das 3×3-Raster ist bereits voll.".into());
    }
    // A5 (PREREG_code_cleanup_closeout.md par.3 Punkt 4, Review-Fund A5):
    // Bereichspruefung VOR dem Indexzugriff. `validate_dome_move` (die andere
    // Kuppel-Erwerbsvariante) hat sie seit jeher (game.rs:51); hier fehlte
    // sie, und `slot_row`/`slot_col` kommen ueber py.rs direkt aus dem
    // HTTP-Rumpf (server.py). Ein Index >= 3 war damit ein Rust-PANIC, den
    // server.pys `except Exception` nicht faengt. Gleiche Meldung wie dort.
    if m.slot_row > 2 || m.slot_col > 2 {
        return Some(format!("Ungültiger Slot ({},{}).", m.slot_row, m.slot_col));
    }
    if player.dome_grid.dome_slots[m.slot_row][m.slot_col].is_some() {
        return Some(format!("Slot ({},{}) ist bereits belegt.", m.slot_row, m.slot_col));
    }
    // return_order muss exakt die tile_ids der NICHT gewählten gezogenen
    // Platten als Multiset treffen (wie moon_order bei Sonnenzügen).
    let mut expected: Vec<usize> = state
        .pending_stack_draw
        .iter()
        .filter(|t| t.tile_id != m.chosen_id)
        .map(|t| t.tile_id)
        .collect();
    let mut got = m.return_order.clone();
    expected.sort_unstable();
    got.sort_unstable();
    if got != expected {
        return Some("return_order stimmt nicht mit den übrigen gezogenen Platten überein.".into());
    }
    // Code-Review 2026-09-26 Befund 1: Rotation vor der Ausfuehrung pruefen --
    // `execute_draw_from_stack` hatte zu diesem Zeitpunkt den Ziehstapel schon
    // geleert und die Restplatten zurueckgelegt. Die gewaehlte Platte existiert
    // (oben geprueft).
    if let Some(tile) = state.pending_stack_draw.iter().find(|t| t.tile_id == m.chosen_id) {
        if let Err(e) = tile.check_rotation(m.rotation) {
            return Some(e);
        }
    }
    None
}

pub fn execute_draw_from_stack(state: &mut GameState, m: &DrawFromStackMove) -> Result<(), String> {
    let pi = state.current_player;
    // Befund 1 (Code-Review 2026-09-26): alles, woran der Zug nach dem Leeren
    // von `pending_stack_draw` noch scheitern kann, VORHER pruefen -- sonst
    // gingen gewaehlte Platte und Ziehstapel bei einem Fehler verloren.
    match state.pending_stack_draw.iter().find(|t| t.tile_id == m.chosen_id) {
        Some(tile) => check_dome_commit(&*state, tile, m.rotation, m.slot_row, m.slot_col)?,
        None => return Err("gewählte Kachel nicht gezogen".into()),
    }
    let drawn = std::mem::take(&mut state.pending_stack_draw);
    // K2/K3: Ende des Stapelzugs, Herkunft und Aufhoeren-Flag zuruecksetzen.
    state.clear_stack_draw_meta();
    let mut chosen = None;
    let mut rest: std::collections::HashMap<usize, crate::dome::DomeTile> = std::collections::HashMap::new();
    for t in drawn {
        if t.tile_id == m.chosen_id && chosen.is_none() {
            chosen = Some(t);
        } else {
            rest.insert(t.tile_id, t);
        }
    }
    // Rest in der vom Spieler gewählten Reihenfolge zurück unter den Stapel
    // (Regelwerk: "in beliebiger Reihenfolge zurücklegen", siehe DrawFromStackMove).
    //
    // Nutzer-Entscheid 2026-09-10 (loest die Praezisierung vom 2026-08-09 ab,
    // die dem Gegner die Rueckleg-Reihenfolge zeigte): "Die Reihenfolge der
    // zurueckgelegten Kuppelplatten ist nur fuer den Spieler sichtbar, der sie
    // auch erstellt." Die sichtbare Zeile nennt darum nur noch die ANZAHL --
    // keine IDs, keine Typen. Was der Gegner weiterhin sieht, bleibt
    // unveraendert: die aufgedeckten Fronten der gezogenen Platten und die
    // Platzierung (docs/engine_manual.md Abschnitt A).
    //
    // Maschinenlesbar bleibt die Reihenfolge erhalten, aber NUR in der
    // `#a`-Zeile (py.rs::push_action_id_line, Feld `return_order`): die
    // filtert die Anzeige heraus (serialize.rs::state_to_json), und der
    // Replayer liest sie (analyze_game_log.py::resolve_dome). Eine eigene
    // Maschinenzeile ist deshalb nicht noetig.
    let mut n_returned = 0usize;
    for id in &m.return_order {
        if let Some(t) = rest.remove(id) {
            n_returned += 1;
            state.dome_tile_pool.push(t);
        }
    }
    if n_returned > 0 {
        // Wissensstand (PREREG_dome_stack_information_sets.md par.7 Variante A):
        // EIN Block je Rueckgabe, ganz unten am Stapel. `pi` kennt seine
        // Reihenfolge, der Gegner nur die Menge -- siehe
        // state.rs::determinize_dome_pool.
        state.note_dome_pool_return(n_returned, pi);
        debug_assert!(
            crate::state::dome_pool_knowledge_is_consistent(state),
            "Rueckgabe hat den Kuppelstapel-Wissensstand zerrissen"
        );
        state.log_event(format!(
            "↩️ {n_returned} Kuppelplatte(n) zurueck unter den Stapel"
        ));
    }
    let mut chosen = chosen.ok_or("gewählte Kachel nicht gezogen")?;
    chosen.apply_rotation(m.rotation)?;
    state.players[pi]
        .dome_grid
        .place_dome_tile(chosen, m.slot_row, m.slot_col)?;
    state.players[pi].register_dome_placement()?;
    state.players[pi].use_player_token(state.round_number)?;
    let (name, tokens) = {
        let p = &state.players[pi];
        (p.name.clone(), p.player_tokens_used)
    };
    state.log_event(format!(
        "{name}: Kachel {} → Slot ({},{}) rot={}° [Plättchen {tokens}/2]",
        m.chosen_id, m.slot_row, m.slot_col, m.rotation
    ));
    Ok(())
}

// ── Bonus-Chip (Aktion D) ─────────────────────────────────────────────────────

pub fn validate_take_bonus_chip(state: &GameState, m: &TakeBonusChipMove) -> Option<String> {
    let player = &state.players[state.current_player];
    if !player.can_take_bonus_chip() {
        return Some(format!("{} hat bereits 2 Bonusplättchen diese Runde genommen.", player.name));
    }
    match state.factories.iter().find(|f| f.factory_id == m.factory_id) {
        None => Some(format!("Fabrik {} nicht gefunden.", m.factory_id)),
        Some(f) if !f.bonus_chip_revealed || f.bonus_chip.is_none() => {
            Some(format!("Kein aufgedecktes Bonusplättchen auf Fabrik {}.", m.factory_id))
        }
        Some(_) => None,
    }
}

pub fn execute_take_bonus_chip(state: &mut GameState, m: &TakeBonusChipMove) -> Result<(), String> {
    let fidx = state
        .factories
        .iter()
        .position(|f| f.factory_id == m.factory_id)
        .ok_or("Fabrik nicht gefunden")?;
    let chip = state.factories[fidx].bonus_chip.take().ok_or("kein Chip")?;
    state.factories[fidx].bonus_chip_revealed = false;
    let pi = state.current_player;
    state.players[pi].take_bonus_chip(chip)?;
    let (name, used) = {
        let p = &state.players[pi];
        (p.name.clone(), p.bonus_chips_used_this_round)
    };
    state.log_event(format!(
        "{name}: Bonusplättchen von Fabrik {} genommen [{used}/2 diese Runde]",
        m.factory_id
    ));
    Ok(())
}

/// Darf gerade eine weitere verdeckte Platte gezogen werden (Aktion A,
/// Schritt 1)? Reine Verfügbarkeits-Frage, `Action::DrawStackPeek` hat keine
/// Felder.
pub fn can_draw_stack_peek(state: &GameState) -> bool {
    validate_draw_stack_peek(state).is_none()
}

/// K2-Tor des Spielers am Zug (`GameState::stack_stop_node`).
pub fn stack_stop_node_applies(state: &GameState) -> bool {
    state.stack_stop_node[state.current_player]
}

/// Ist `Action::StopDrawStack` gerade legal? Tor an, laufender Stapelzug vor
/// dem Aufhoeren, keine spaetere Stufe offen, und nach dem Aufhoeren existiert
/// eine Wahl. Die letzte Bedingung wird OHNE Vorderseiten gerechnet: eine Wahl
/// (Platte, Slot) besteht genau dann, wenn der Spieler noch eine Kuppel legen
/// darf und ein Slot frei ist, denn Rotation 0 ist fuer jede Platte legal
/// (`dome.rs::check_rotation`) und `return_order` wird kanonisch gebildet
/// (`generate_draw_stack_moves`). Die Gleichheit mit "Wahlliste nicht leer"
/// bewacht ein `debug_assert` und der Test `stop_legality_matches_choice_list`.
pub fn can_stop_draw_stack(state: &GameState) -> bool {
    if !stack_stop_node_applies(state)
        || state.pending_stack_draw.is_empty()
        || state.stack_draw_stopped
        || state.pending_dome_choice.is_some()
        || state.pending_return_order.is_some()
    {
        return false;
    }
    let player = &state.players[state.current_player];
    let ok = player.can_place_dome_tile(state.round_number) && !player.dome_grid.empty_slots().is_empty();
    debug_assert_eq!(
        ok,
        !generate_draw_stack_moves(state).is_empty(),
        "Stop-Legalitaet weicht von der Wahlliste ab"
    );
    ok
}

/// Rotationen, die für diese (gewählte Stapel-Kachel, Slot)-Kombination
/// tatsächlich legal sind -- siehe `dome_slot_rotation_candidates`-Kommentar,
/// gleiche Begründung (aktuell immer alle 4, echter Filter für Zukunftssicherheit).
fn draw_stack_slot_rotation_candidates(
    state: &GameState,
    chosen_id: usize,
    slot_row: usize,
    slot_col: usize,
    return_order: &[usize],
) -> Vec<u32> {
    [0u32, 90, 180, 270]
        .into_iter()
        .filter(|&rotation| {
            let m = DrawFromStackMove {
                chosen_id,
                slot_row,
                slot_col,
                rotation,
                return_order: return_order.to_vec(),
            };
            validate_draw_from_stack(state, &m).is_none()
        })
        .collect()
}

/// Wahl-Züge (Aktion A, Schritt 2, Baustein B Stufe 1): je bereits gezogener
/// Kachel (in `pending_stack_draw`) × freiem Slot, gefiltert auf ≥1 legale
/// Rotation (verhindert Sackgassen in Stufe 2). Leer, solange kein
/// Zieh-Vorgang läuft. `chosen_id` fließt NICHT in die Policy-ID ein (wie
/// `moon_order` bei Sonnenzügen) -- `rotation` im zurückgegebenen Move ist
/// Platzhalter (siehe `Action::ChooseDrawStackSlot`).
pub fn generate_draw_stack_moves(state: &GameState) -> Vec<DrawFromStackMove> {
    if state.pending_stack_draw.is_empty() {
        return Vec::new();
    }
    let player = &state.players[state.current_player];
    let mut ids: Vec<usize> = state.pending_stack_draw.iter().map(|t| t.tile_id).collect();
    ids.sort_unstable();
    ids.dedup();
    let mut moves = Vec::new();
    for chosen_id in ids {
        // return_order wird -- wie moon_order bei Sonnenzuegen -- NICHT
        // kombinatorisch aufgefaechert (keine eigene Policy-Dimension,
        // s. DrawFromStackMove-Kommentar): ein Kandidat je (chosen_id, Slot),
        // Reihenfolge der uebrigen Platten kanonisch = die Ziehreihenfolge
        // aus `pending_stack_draw`.
        let return_order: Vec<usize> = state
            .pending_stack_draw
            .iter()
            .filter(|t| t.tile_id != chosen_id)
            .map(|t| t.tile_id)
            .collect();
        for (sr, sc) in player.dome_grid.empty_slots() {
            if !draw_stack_slot_rotation_candidates(state, chosen_id, sr, sc, &return_order).is_empty() {
                moves.push(DrawFromStackMove {
                    chosen_id,
                    slot_row: sr,
                    slot_col: sc,
                    rotation: 0,
                    return_order: return_order.clone(),
                });
            }
        }
    }
    moves
}

pub fn generate_bonus_chip_moves(state: &GameState) -> Vec<TakeBonusChipMove> {
    let player = &state.players[state.current_player];
    if !player.can_take_bonus_chip() {
        return Vec::new();
    }
    state
        .factories
        .iter()
        .filter(|f| f.bonus_chip_revealed && f.bonus_chip.is_some())
        .map(|f| TakeBonusChipMove { factory_id: f.factory_id })
        .collect()
}

// ── Drafting-Abschluss ────────────────────────────────────────────────────────

/// Kann der aktive Spieler (so wie state.current_player gesetzt ist) noch ziehen?
fn current_player_can_move(state: &GameState) -> bool {
    // Baustein B: eine offene Rotation-Wahl (Stufe 2) MUSS abgeschlossen
    // werden -- das zaehlt immer als "kann noch ziehen".
    if state.pending_dome_choice.is_some() {
        return true;
    }
    can_draw_stack_peek(state)
        || !generate_draw_stack_moves(state).is_empty()
        || !generate_valid_moves(state).is_empty()
        || !generate_dome_moves(state).is_empty()
        || !generate_bonus_chip_moves(state).is_empty()
}

/// Schreibt den kompletten Event-Log plus Diagnose-Kopf nach
/// `static/log/CRASH_dome_deadlock_<unix_ts>.log` und bricht den Prozess ab.
/// Wird nur aufgerufen, wenn die Invariante "beide Spieler nutzen pro Runde
/// (ausser Runde 5) exakt 2 Kuppel-Tokens" verletzt wird -- siehe
/// `check_drafting_complete`. Das darf laut Spielregel nie vorkommen; ein
/// stiller Rundenabschluss würde Trainingsdaten/Self-Play mit einem
/// regelwidrigen Zustand verseuchen, deshalb harter Abbruch statt Fallback.
fn panic_on_dome_deadlock(state: &GameState) -> ! {
    use std::time::{SystemTime, UNIX_EPOCH};
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let dir = std::path::Path::new("static/log");
    let _ = std::fs::create_dir_all(dir);
    let path = dir.join(format!("CRASH_dome_deadlock_{ts}.log"));

    let mut body = String::new();
    body.push_str("# MOSAIC CRASH DUMP: Kuppel-Deadlock (Invariante verletzt)\n");
    body.push_str(&format!(
        "# Runde {}: kein Spieler kann mehr handeln, obwohl nicht beide Spieler ihre \
         2 Kuppel-Tokens verbraucht haben (ausserhalb Runde 5 sollte das nie passieren).\n",
        state.round_number
    ));
    for (i, p) in state.players.iter().enumerate() {
        body.push_str(&format!(
            "# Spieler {i} ({}): tokens_used={}, dome_tiles_placed_this_round={}, freie Slots={}\n",
            p.name,
            p.player_tokens_used,
            p.dome_tiles_placed_this_round,
            p.dome_grid.empty_slots().len()
        ));
    }
    body.push_str(&format!(
        "# Display: {} Kacheln, Stapel: {} Kacheln\n",
        state.dome_display.len(),
        state.dome_tile_pool.len()
    ));
    body.push_str("# ============================================================\n");
    body.push_str(&state.log.join("\n"));
    body.push('\n');
    let _ = std::fs::write(&path, &body);

    panic!(
        "Kuppel-Deadlock in Runde {}: kein Spieler kann mehr ziehen, obwohl noch Kuppel-Tokens \
         offen sind (ausser Runde 5 darf das nie passieren). Log gespeichert unter: {}",
        state.round_number,
        path.display()
    );
}

/// Port von round_end.check_drafting_complete. Braucht &mut, um current_player
/// temporär für die Pro-Spieler-Prüfung zu setzen (danach wiederhergestellt).
pub fn check_drafting_complete(state: &mut GameState) -> bool {
    let chips_available = state
        .factories
        .iter()
        .any(|f| f.bonus_chip.is_some() && f.bonus_chip_revealed);
    if chips_available {
        return false;
    }
    let factories_empty = state
        .factories
        .iter()
        .all(|f| f.is_fully_empty() && (f.bonus_chip.is_none() || f.bonus_chip_revealed))
        && state.large_factory.is_empty();
    if !factories_empty {
        return false;
    }
    if state.round_number >= 5 {
        return true;
    }
    let tokens_done = state
        .players
        .iter()
        .all(|p| p.has_used_all_tokens(state.round_number));
    if tokens_done {
        return true;
    }
    // Kann noch irgendein Spieler etwas tun?
    let orig = state.current_player;
    let mut anyone = false;
    for pi in 0..NUM_PLAYERS {
        state.current_player = pi;
        if current_player_can_move(state) {
            anyone = true;
            break;
        }
    }
    state.current_player = orig;
    if !anyone {
        panic_on_dome_deadlock(state);
    }
    false
}

// ── Startkuppel-Platzierung ───────────────────────────────────────────────────

pub fn apply_start_placement(
    state: &mut GameState,
    player_idx: usize,
    tile_id: usize,
    row: usize,
    col: usize,
    rot: u32,
) -> Result<(), String> {
    // A5 (PREREG_code_cleanup_closeout.md par.3 Punkt 4): Bereichspruefung VOR
    // jedem Indexzugriff -- `player_idx`/`row`/`col` kommen ueber py.rs
    // (`apply_start_tile`) direkt aus dem HTTP-Rumpf (server.py). Bisher war
    // ein Wert ausserhalb des Bereichs ein Rust-PANIC statt eines Err, und
    // ein Panic im PyO3-Aufruf faengt server.pys `except Exception` nicht.
    if player_idx >= state.players.len() {
        return Err(format!("Ungültiger Spielerindex {player_idx}."));
    }
    if row > 2 || col > 2 {
        return Err(format!("Ungültiger Slot ({row},{col})."));
    }
    let first_player = state.current_player;
    let non_starter = 1 - first_player;
    if player_idx == first_player && state.players[non_starter].start_tile_pending {
        return Err("Nicht-Startspieler muss zuerst eine Kuppelplatte wählen.".into());
    }
    if !state.players[player_idx].start_tile_pending {
        return Err(format!("Spieler {player_idx} hat keine ausstehende Startkachel."));
    }
    if state.players[player_idx].dome_grid.dome_slots[row][col].is_some() {
        return Err(format!("Slot ({row},{col}) ist nicht frei."));
    }
    let idx = state
        .dome_display
        .iter()
        .position(|t| t.tile_id == tile_id)
        .ok_or_else(|| format!("Kachel {tile_id} nicht im Display."))?;
    // Code-Review 2026-09-26 Befund 1: Rotation pruefen, BEVOR die Platte das
    // Display verlaesst und die Luecke vom Stapel nachgezogen wird -- vorher
    // scheiterte `apply_rotation` erst danach (Platte weg, Stapel verkuerzt).
    // Slot-Bereich und -Belegung sind oben geprueft, `place_dome_tile` kann
    // danach nicht mehr scheitern.
    state.dome_display[idx].check_rotation(rot)?;
    let mut tile = state.dome_display.remove(idx);
    if !state.dome_tile_pool.is_empty() {
        // Nachziehen an dieselbe Display-Position, damit übrige Karten ihren Platz behalten.
        state.note_dome_pool_draw_from_top();
        let refill = state.dome_tile_pool.remove(0);
        state.dome_display.insert(idx, refill);
    }
    tile.apply_rotation(rot)?;
    state.players[player_idx]
        .dome_grid
        .place_dome_tile(tile, row, col)?;
    state.players[player_idx].start_tile_pending = false;
    let name = state.players[player_idx].name.clone();
    state.log_event(format!("{name}: Startkachel {tile_id} → ({row},{col}) rot={rot}°"));
    Ok(())
}

// ── Sieger ────────────────────────────────────────────────────────────────────

pub fn determine_winner(state: &GameState) -> usize {
    let s0 = state.players[0].score;
    let s1 = state.players[1].score;
    if s0 > s1 {
        0
    } else if s1 > s0 {
        1
    } else {
        // Gleichstand: es gewinnt, wer die Startspielerfliese hält. ACHTUNG:
        // `holds_first_player_marker` taugt hier NICHT -- `score_penalty`
        // (round_end.rs) löscht das Flag bei JEDER Rundenwertung (auch
        // Runde 5), es ist zum Zeitpunkt der Siegerermittlung also immer
        // false. `first_player_next_round` wird bei der Marker-Nahme gesetzt
        // (execution.rs::apply_first_player_marker) und überlebt die Wertung.
        state.first_player_next_round
    }
}

// ── Game-Loop ─────────────────────────────────────────────────────────────────

// ── Zusaetzliche Entscheidungsknoten (Weg A / R3) ─────────────────────────────
//
// `PREREG_moon_stack_order.md` par.12.2/12.6 (Mondstapel-Reihenfolge) und
// `PREREG_dome_return_order.md` par.12.1/12.7 (Rueckgabe-Reihenfolge). BEIDE
// haengen an demselben Tor: `state.extended_action_nodes[spieler]`. Steht es
// auf `false` -- Heuristik-Seite, 406er-Netz, GUI, Referee, Replay --, liefern
// die Funktionen hier `false` bzw. eine leere Kandidatenliste, und
// `drafting_actions`/`apply_drafting` laufen Zeile fuer Zeile den Bestand.

/// Farben in fester Reihenfolge (`TileColor::NORMAL`), die in `tiles`
/// vorkommen. Das ist die Kandidatenordnung des Mondknotens UND die Reihenfolge
/// der Aktions-IDs 406..410 (`features::action_to_id`, Zweig
/// `choose_moon_top`).
fn distinct_moon_colors(tiles: &[TileColor]) -> Vec<TileColor> {
    TileColor::NORMAL.iter().copied().filter(|c| tiles.contains(c)).collect()
}

/// `true`, wenn es an der Mondstapel-Reihenfolge ueberhaupt etwas zu waehlen
/// gibt: mindestens ZWEI verschiedene Farben unter den Reststeinen. Das ist
/// genau die Bedingung `unique_moon_orders(remaining).len() >= 2` aus par.12.2
/// Punkt 1 -- eine Multimenge mit nur einer Farbe hat exakt eine eindeutige
/// Permutation. Die Gleichheit beider Formulierungen belegt der Test
/// `moon_order_choice_predicate_matches_unique_moon_orders` (net_mcts.rs, dort
/// ist `unique_moon_orders` sichtbar).
///
/// `TileColor::Wild` kann auf keiner Fabrik liegen (der Beutel fuehrt nur die
/// fuenf Normalfarben, `supply.rs`), waere aber in den fuenf Aktions-IDs nicht
/// kodierbar -- ein solcher Rest schaltet den Knoten deshalb ab statt eine
/// nicht kodierbare Wahl anzubieten.
pub fn moon_order_has_real_choice(remaining: &[TileColor]) -> bool {
    if remaining.len() < 2 || remaining.iter().any(|c| !TileColor::NORMAL.contains(c)) {
        return false;
    }
    distinct_moon_colors(remaining).len() >= 2
}

/// Tor des Mondknotens fuer EINEN konkreten Stein-Zug. `remaining` sind die
/// Steine, die der Zug auf die Mondseite legen wuerde -- im Bestand traegt
/// `m.take.moon_order` sie in kanonischer Reihenfolge (`validation.rs::
/// generate_valid_moves` filtert `sun_tiles` in Fabrik-Reihenfolge).
pub fn moon_order_node_applies(state: &GameState, m: &Move) -> bool {
    state.extended_action_nodes[state.current_player]
        && m.take.source == TakeSource::SmallFactorySun
        && m.take.factory_id.is_some()
        && moon_order_has_real_choice(&m.take.moon_order)
}

/// Tor des Rueckgabeknotens. `rest_len` ist die Zahl der zurueckzulegenden
/// Platten; ab zwei gibt es eine Wahl. Gedeckelt wird erst bei den KANDIDATEN
/// ([`return_first_candidates`]).
pub fn return_order_node_applies(state: &GameState, rest_len: usize) -> bool {
    state.extended_action_nodes[state.current_player] && rest_len >= 2
}

/// Tor des Stapelzugs als FOLGE eigener Entscheide (Nutzer-Entscheid
/// 2026-09-18 "dann a", `PREREG_dome_return_order.md` par.12.9): spielt die
/// Seite am Zug mit den zusaetzlichen Knoten, wird der Stapelzug NICHT mehr in
/// einem Stueck von `self_play::resolve_and_apply_stack_draw_with` aufgeloest,
/// sondern Teilzug fuer Teilzug von der Spielschleife entschieden -- Peek,
/// `ChooseDrawStackSlot`, Rueckgabeknoten, `ChooseDomeRotation`, jeder mit
/// eigener Suche und eigener Besuchsverteilung als Lernziel.
///
/// Gelesen wird das Tor in `self_play::apply_chosen_action_with`, und zwar fuer
/// den Spieler, der den Peek macht (`current_player` wechselt innerhalb des
/// Stapelzugs nicht, erst `ChooseDomeRotation` ruft `switch_player`). Steht das
/// Tor aus -- Heuristik-Seite, 406er-Netz, GUI, Referee, Replay --, ist der
/// Ablauf byte-identisch zum Bestand.
pub fn stack_move_decided_by_loop(state: &GameState) -> bool {
    state.extended_action_nodes[state.current_player]
}

/// Kandidaten-Positionen des Rueckgabeknotens: `0..min(rest, RETURN_ORDER_MAX_
/// PERMUTED)`. Derselbe Deckel wie bei Modus 1 (`self_play::
/// RETURN_ORDER_MAX_PERMUTED`), damit Knoten und Rueckfall dieselbe Menge
/// beschreiben, und derselbe Deckel wie die drei Aktions-IDs 411..413.
pub fn return_first_candidates(pending: &PendingReturnOrder) -> Vec<usize> {
    let n = pending.rest_in_draw_order.len().min(crate::self_play::RETURN_ORDER_MAX_PERMUTED);
    (0..n).collect()
}

/// Kandidaten des Mondknotens im aktuellen Zwischenstand.
pub fn moon_top_candidates(pending: &PendingMoonOrder) -> Vec<TileColor> {
    distinct_moon_colors(&pending.remaining)
}

/// Die NICHT gewaehlten gezogenen Platten in ZIEHREIHENFOLGE -- der
/// Bezugsrahmen der Aktions-IDs 411..413. `chosen_id` wird genau EINMAL
/// entfernt (Multimengen-Disziplin wie in `validate_draw_from_stack`).
pub fn rest_in_draw_order(state: &GameState, chosen_id: usize) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::with_capacity(state.pending_stack_draw.len());
    let mut removed = false;
    for t in &state.pending_stack_draw {
        if !removed && t.tile_id == chosen_id {
            removed = true;
            continue;
        }
        out.push(t.tile_id);
    }
    out
}

/// Alle gültigen Drafting-Aktionen für den aktiven Spieler eines Zustands.
/// Leer → [Pass]. Single Source of Truth für Game-Loop und MCTS.
///
/// Klasse W (`PREREG_asymmetric_selfplay.md` par.2, Bauplan 4.1): ist ein
/// [`DomeDicePin`] fuer den Spieler am Zug gesetzt, wird die Liste auf die
/// Teilzuege des gewuerfelten Plattenzugs gefiltert
/// ([`filter_actions_by_dome_dice_pin`]). Ohne Pin (Bestand, jeder Pfad ausser
/// der W-Erzeugung) ist das genau die ungefilterte Liste, ohne weiteren Aufwand.
pub fn drafting_actions(state: &GameState) -> Vec<Action> {
    let actions = drafting_actions_unpinned(state);
    match &state.dome_dice_pin {
        Some(pin) if pin.player == state.current_player => {
            let filtered = filter_actions_by_dome_dice_pin(state, pin, &actions);
            if filtered.is_empty() {
                // Engine-Fehler (Pin passt nicht zum Zustand): laut im Debug-Bau,
                // im Release-Bau die ungefilterte Liste statt eines stillen Pass
                // (Bauplan 4.1).
                debug_assert!(false, "dome_dice_pin passt zu keiner legalen Aktion: {pin:?}");
                return actions;
            }
            filtered
        }
        _ => actions,
    }
}

/// Filter des Wuerfel-Pins (Bauplan 4.1). Dieselbe Rangfolge der offenen
/// Zustaende wie in [`drafting_actions_unpinned`]: Rueckgabeknoten, Rotation,
/// laufender Stapelzug, nichts offen. Leere Rueckgabe heisst "Pin passt nicht
/// zum Zustand" (der Aufrufer faellt dann auf die ungefilterte Liste zurueck).
fn filter_actions_by_dome_dice_pin(state: &GameState, pin: &DomeDicePin, actions: &[Action]) -> Vec<Action> {
    if state.pending_moon_order.is_some() {
        // Ein Mondknoten gehoert nie zu einem Plattenzug; der Pin wird erst nach
        // einer Plattenwahl der Suche gesetzt. Nichts filtern.
        return actions.to_vec();
    }
    if state.pending_return_order.is_some() {
        return match pin.return_first {
            Some(p) => actions
                .iter()
                .filter(|a| matches!(a, Action::ChooseReturnFirst(q) if *q == p))
                .cloned()
                .collect(),
            // Kein vorab gewuerfelter Kopf (Muenze nicht gefallen): der Knoten
            // bleibt frei, die Suche entscheidet (par.3a F4).
            None => actions.to_vec(),
        };
    }
    if state.pending_dome_choice.is_some() {
        return actions
            .iter()
            .filter(|a| matches!(a, Action::ChooseDomeRotation(r) if *r == pin.rotation))
            .cloned()
            .collect();
    }
    if !state.pending_stack_draw.is_empty() {
        let DomeDiceSource::Stack { chosen_id } = pin.source else {
            return Vec::new();
        };
        // KEIN `DrawStackPeek` (E13): die Tiefe hat der Wuerfel festgelegt.
        // K2 (Tor an, vor dem Aufhoeren): nur das Aufhoeren.
        if stack_stop_node_applies(state) && !state.stack_draw_stopped {
            return actions.iter().filter(|a| matches!(a, Action::StopDrawStack)).cloned().collect();
        }
        // Nur Plaetze, auf denen die gewuerfelte Rotation legal ist.
        return actions
            .iter()
            .filter_map(|a| match a {
                Action::ChooseDrawStackSlot(m) if m.chosen_id == chosen_id => {
                    let mut m = m.clone();
                    if let Some(order) = &pin.return_order {
                        m.return_order = order.clone();
                    }
                    draw_stack_slot_rotation_candidates(state, m.chosen_id, m.slot_row, m.slot_col, &m.return_order)
                        .contains(&pin.rotation)
                        .then_some(Action::ChooseDrawStackSlot(m))
                }
                _ => None,
            })
            .collect();
    }
    let DomeDiceSource::Display { tile_id } = pin.source else {
        return Vec::new();
    };
    actions
        .iter()
        .filter(|a| match a {
            Action::ChooseDomeSlot(m) if m.dome_tile_id == tile_id => {
                dome_slot_rotation_candidates(state, m.dome_tile_id, m.slot_row, m.slot_col).contains(&pin.rotation)
            }
            _ => false,
        })
        .cloned()
        .collect()
}

/// Die Drafting-Aktionen OHNE Wuerfel-Pin -- der Bestand von
/// [`drafting_actions`] vor Klasse W, Zeile fuer Zeile.
fn drafting_actions_unpinned(state: &GameState) -> Vec<Action> {
    let mut actions: Vec<Action> = Vec::new();

    // Weg A Stufe 2+ (`PREREG_moon_stack_order.md` par.12.2): eine
    // Mondstapel-Reihenfolge ist offen -- NICHTS anderes ist erlaubt, genau
    // wie bei der Kuppelrotation darunter. Der Zweig ist unerreichbar, solange
    // `extended_action_nodes` fuer den Spieler aus ist (dann wird das Feld nie
    // gesetzt).
    if let Some(pending) = &state.pending_moon_order {
        for c in moon_top_candidates(pending) {
            actions.push(Action::ChooseMoonTop(c));
        }
        if actions.is_empty() {
            actions.push(Action::Pass);
        }
        return actions;
    }

    // R3 (`PREREG_dome_return_order.md` par.12.1): die Rueckgabe-Reihenfolge
    // ist offen. Steht VOR dem `pending_stack_draw`-Zweig weiter unten, weil
    // beide Felder gleichzeitig gesetzt sind (dieselbe Rangfolge-Begruendung
    // wie bei `pending_dome_choice`).
    if let Some(pending) = &state.pending_return_order {
        for pos in return_first_candidates(pending) {
            actions.push(Action::ChooseReturnFirst(pos));
        }
        if actions.is_empty() {
            actions.push(Action::Pass);
        }
        return actions;
    }

    // Baustein B Stufe 2: eine Kuppel-Slot-Wahl ist bereits getroffen, nur
    // noch die Rotation fehlt -- NICHTS anderes ist erlaubt (gilt für BEIDE
    // Pfade gleich, geprüft VOR dem pending_stack_draw-Check, da bei der
    // Stapel-Variante beide Felder gleichzeitig gesetzt sein können).
    if let Some(choice) = &state.pending_dome_choice {
        let rotations = match choice {
            PendingDomeChoice::FromDisplay { dome_tile_id, slot_row, slot_col } => {
                dome_slot_rotation_candidates(state, *dome_tile_id, *slot_row, *slot_col)
            }
            PendingDomeChoice::FromDrawStack { chosen_id, slot_row, slot_col, return_order } => {
                draw_stack_slot_rotation_candidates(state, *chosen_id, *slot_row, *slot_col, return_order)
            }
        };
        for rot in rotations {
            actions.push(Action::ChooseDomeRotation(rot));
        }
        // Sollte laut Stufe-1-Sackgassen-Check nie leer sein -- Pass nur als
        // letzte Absicherung, kein regulärer Spielzustand.
        if actions.is_empty() {
            actions.push(Action::Pass);
        }
        return actions;
    }

    // Mitten in einem Stapel-Zug (Aktion A): NUR weiterziehen oder wählen
    // erlaubt, keine andere Aktion -- das Regelwerk behandelt Aktion A als
    // EINEN durchgängigen Zug, der nicht mit anderen Aktionen verschachtelt
    // werden darf.
    if !state.pending_stack_draw.is_empty() {
        // K2 (Tor an): vor dem Aufhoeren NUR weiterziehen oder aufhoeren --
        // keine Wahl, deren Liste die Vorderseiten auswertet; nach dem
        // Aufhoeren NUR die Wahl (die Peek-Pruefung lehnt dann ab). Bei Tor
        // aus ist der Zweig unten Zeile fuer Zeile der Bestand.
        if stack_stop_node_applies(state) && !state.stack_draw_stopped {
            if can_draw_stack_peek(state) {
                actions.push(Action::DrawStackPeek);
            }
            if can_stop_draw_stack(state) {
                actions.push(Action::StopDrawStack);
            }
            if actions.is_empty() {
                actions.push(Action::Pass);
            }
            return actions;
        }
        if can_draw_stack_peek(state) {
            actions.push(Action::DrawStackPeek);
        }
        for m in generate_draw_stack_moves(state) {
            actions.push(Action::ChooseDrawStackSlot(m));
        }
        if actions.is_empty() {
            actions.push(Action::Pass);
        }
        return actions;
    }
    for m in generate_valid_moves(state) {
        actions.push(Action::Stone(m));
    }
    for m in generate_dome_moves(state) {
        actions.push(Action::ChooseDomeSlot(m));
    }
    for m in generate_bonus_chip_moves(state) {
        actions.push(Action::BonusChip(m));
    }
    if can_draw_stack_peek(state) {
        actions.push(Action::DrawStackPeek);
    }
    if actions.is_empty() {
        actions.push(Action::Pass);
    }
    actions
}

pub struct Game {
    pub state: GameState,
}

impl Game {
    pub fn start<R: Rng + ?Sized>(
        player_names: [String; NUM_PLAYERS],
        first_player: usize,
        scoring_tile_ids: Vec<usize>,
        rng: &mut R,
    ) -> Self {
        let mut state = setup_new_game(player_names, first_player, rng);
        state.scoring_tile_ids = scoring_tile_ids;
        state.current_player = first_player;
        Game { state }
    }

    /// Ist die Partie zu Ende (Runde 5 samt Tiling abgeschlossen)?
    ///
    /// Code-Review 2026-09-26 Befund 6: frueher `round_number >= NUM_ROUNDS`,
    /// also schon ab BEGINN von Runde 5 wahr -- die `"done"`-Felder der
    /// KI-Schritte (py.rs) meldeten ganz Runde 5 als beendet. Jetzt die Phase:
    /// `End` (nach dem letzten Tiling) oder `Final` (nach der Endwertung).
    /// Self-Play, Arena und Referee pruefen ohnehin `Phase::End` und rufen
    /// diese Funktion nicht.
    pub fn is_over(&self) -> bool {
        matches!(self.state.phase, Phase::End | Phase::Final)
    }

    /// Ist die laufende Runde die letzte (Runde 5)? Das ist die alte
    /// `is_over`-Bedingung, und sie ist genau dort richtig, wo sie am
    /// RUNDENENDE gefragt wird (`execute_end_tiling`: nach Runde 5 folgt
    /// `Phase::End`, sonst `next_round`).
    fn is_final_round(&self) -> bool {
        self.state.round_number >= NUM_ROUNDS
    }

    /// Wendet einen Drafting-Zug an (Stein/Kuppel/Stapel/Chip/Pass), wechselt den
    /// Spieler und prüft den Phasenübergang. Tiling-Züge folgen in Schritt 5.
    pub fn apply_drafting(&mut self, action: &Action) -> Result<(), String> {
        if self.state.phase != Phase::Drafting {
            return Err(format!("Zug in Phase '{}' nicht erlaubt.", self.state.phase.as_str()));
        }
        // Defensive: solange die Startkuppel-Platzierung (vor Runde 1) noch
        // aussteht, ist KEINE Drafting-Aktion erlaubt -- der Harness ruft
        // korrekt erst apply_start_placement auf, aber direkte Aufrufer
        // (z.B. Suche/Server) sollen hier hart abprallen.
        if self.state.players.iter().any(|p| p.start_tile_pending) {
            return Err("Startkuppel-Platzierung noch ausstehend -- keine Drafting-Aktion erlaubt.".into());
        }
        // BUGFIX (2026-08-02, Live-Server-Haenger-Report): `drafting_actions`
        // (die "Single Source of Truth" fuer Suche/Server, siehe dortiger
        // Kommentar) schliesst bei offener Kuppel-Rotation
        // (`pending_dome_choice`) bzw. laufendem Stapel-Zug
        // (`pending_stack_draw` nicht leer) ALLE anderen Aktionen aus --
        // dieser Dispatcher hier hat das bisher NICHT durchgesetzt, weil
        // `validate_dome_move`/`validate_move`/`validate_moon_take`/
        // `validate_take_bonus_chip` diese beiden Felder gar nicht kennen.
        // Ergebnis (reproduziert, `static/log/game_20260802_123817_seed433494.log`):
        // ein `Action::ChooseDomeSlot` (Kachel aus der offenen Ablage) wurde
        // WAEHREND eines laufenden Stapel-Zugs angenommen -- der Server-Route
        // `/api/move/dome` ruft `apply_dome(...)` direkt auf, unabhaengig
        // davon, was der Spieler gerade eigentlich tun sollte. Das liess die
        // bereits gezogene Stapel-Kachel dauerhaft in `pending_stack_draw`
        // haengen (nie zurueckgelegt, nie platziert) -- der NAECHSTE Spieler
        // (hier: die KI) erbte diesen verwaisten Zustand und wurde durch
        // `drafting_actions` in einen fuer sie voellig untypischen
        // Stapel-Zug-Zweig gezwungen (normalerweise startet NUR ein Mensch
        // freiwillig einen Stapel-Zug). Die Suche selbst kam damit klar
        // (siehe Untersuchungsbericht) -- der eigentliche Fehler ist diese
        // Zustandskorruption, nicht die KI/das Netz. Zentraler Guard hier
        // (statt vier einzelne Validatoren zu patchen) haelt `apply_drafting`
        // konsistent mit `drafting_actions`s eigener Rangfolge/Erlaubnisliste
        // (`pending_dome_choice` zuerst, dann `pending_stack_draw`, `Pass`
        // nur als Sackgassen-Fallback wie dort).
        // Weg A / R3: dieselbe Rangfolge wie in `drafting_actions` -- offener
        // Mondknoten zuerst, dann der offene Rueckgabeknoten, dann die
        // Kuppelrotation, dann der laufende Stapelzug. Beide neuen Zweige sind
        // unerreichbar, solange die Felder `None` sind (Tor aus).
        // Klasse W (Bauplan 4.1, Projektregel "Aenderungen am Spielbrett
        // validieren"): unter einem Wuerfel-Pin fuer den Spieler am Zug ist NUR
        // erlaubt, was `drafting_actions` anbietet. Abgelehnt wird VOR jeder
        // Mutation, der Zustand bleibt unveraendert. Ohne Pin (Bestand) wird
        // dieser Zweig nicht betreten.
        if let Some(pin) = &self.state.dome_dice_pin {
            if pin.player == self.state.current_player && !drafting_actions(&self.state).contains(action) {
                return Err(format!(
                    "Aktion {action:?} liegt ausserhalb des Wuerfel-Pins {pin:?} (Klasse W)."
                ));
            }
        }
        if self.state.pending_moon_order.is_some() {
            if !matches!(action, Action::ChooseMoonTop(_) | Action::Pass) {
                return Err(
                    "Offene Mondstapel-Reihenfolge muss zuerst abgeschlossen werden (Weg A).".into(),
                );
            }
        } else if self.state.pending_return_order.is_some() {
            if !matches!(action, Action::ChooseReturnFirst(_) | Action::Pass) {
                return Err(
                    "Offene Rueckgabe-Reihenfolge muss zuerst abgeschlossen werden (R3).".into(),
                );
            }
        } else if self.state.pending_dome_choice.is_some() {
            if !matches!(action, Action::ChooseDomeRotation(_) | Action::Pass) {
                return Err(
                    "Offene Kuppel-Rotation muss zuerst abgeschlossen werden (Aktion A/B Stufe 2)."
                        .into(),
                );
            }
        } else if !self.state.pending_stack_draw.is_empty() {
            if !matches!(
                action,
                Action::DrawStackPeek | Action::StopDrawStack | Action::ChooseDrawStackSlot(_) | Action::Pass
            ) {
                return Err(
                    "Laufender Stapel-Zug (Aktion A) muss zuerst abgeschlossen werden (weiterziehen oder waehlen)."
                        .into(),
                );
            }
            // K2 (Tor an): vor dem Aufhoeren keine Wahl, nach dem Aufhoeren
            // kein Weiterziehen (das lehnt `validate_draw_stack_peek` ab).
            if stack_stop_node_applies(&self.state)
                && !self.state.stack_draw_stopped
                && matches!(action, Action::ChooseDrawStackSlot(_))
            {
                return Err("Erst aufhoeren zu ziehen (Vorderseiten noch verdeckt), dann waehlen.".into());
            }
        }
        if matches!(action, Action::StopDrawStack) && !can_stop_draw_stack(&self.state) {
            return Err("Aufhoeren ist hier nicht moeglich (kein laufender Stapelzug, Tor aus oder keine Wahl).".into());
        }
        match action {
            Action::Stone(m) => {
                let err = if m.is_global_moon_take() {
                    validate_moon_take(&self.state, m)
                } else {
                    validate_move(&self.state, m)
                };
                if let Some(e) = err {
                    return Err(e);
                }
                // Weg A (`PREREG_moon_stack_order.md` par.12.2 Punkt 1): bei
                // mindestens zwei eindeutigen Reihenfolgen legt der Zug die
                // Reststeine NICHT ab, sondern oeffnet den Knoten; der Zug ist
                // damit nicht beendet, KEIN `switch_player()`. Sonst
                // (Ein-Varianten-Fall, Tor aus, andere Quelle) genau der
                // Bestandspfad -- eine Zeile, ein Aufruf, bitidentisch.
                if moon_order_node_applies(&self.state, m) {
                    let fid = m.take.factory_id.expect("small sun braucht factory_id");
                    let mut held: Vec<TileColor> = Vec::new();
                    execute_move_with_moon(&mut self.state, m, Some(&mut held));
                    self.state.pending_moon_order = Some(PendingMoonOrder {
                        factory_id: fid,
                        remaining: held,
                        top_down: Vec::new(),
                    });
                } else {
                    execute_move(&mut self.state, m);
                    self.state.switch_player();
                }
            }
            Action::ChooseMoonTop(color) => {
                let mut pending = match self.state.pending_moon_order.take() {
                    Some(p) => p,
                    None => return Err("Keine offene Mondstapel-Reihenfolge.".into()),
                };
                // Farbe muss unter den noch nicht zugeordneten Steinen sein.
                let Some(pos) = pending.remaining.iter().position(|c| c == color) else {
                    // Zustand unveraendert zuruecklegen, damit ein
                    // fehlgeschlagener Versuch (Suche, API) nichts kaputt macht.
                    self.state.pending_moon_order = Some(pending);
                    return Err(format!(
                        "Farbe {} liegt nicht unter den Reststeinen.",
                        color.value()
                    ));
                };
                pending.remaining.remove(pos);
                pending.top_down.push(*color);
                if moon_order_has_real_choice(&pending.remaining) {
                    // Noch mindestens zwei Farben offen -> naechster Teilzug,
                    // derselbe Spieler bleibt am Zug.
                    self.state.pending_moon_order = Some(pending);
                } else {
                    // Der Rest ist bestimmt (alles dieselbe Farbe oder leer):
                    // ablegen, Zug beenden, Spieler wechseln.
                    finish_moon_placement(
                        &mut self.state,
                        pending.factory_id,
                        pending.resolved_bottom_up(),
                    );
                    self.state.switch_player();
                }
            }
            Action::ChooseReturnFirst(pos) => {
                let pending = match self.state.pending_return_order.take() {
                    Some(p) => p,
                    None => return Err("Keine offene Rueckgabe-Reihenfolge.".into()),
                };
                if !return_first_candidates(&pending).contains(pos) {
                    let n = return_first_candidates(&pending).len();
                    self.state.pending_return_order = Some(pending);
                    return Err(format!(
                        "Rueckgabe-Position {pos} liegt ausserhalb der {n} Kandidaten."
                    ));
                }
                // `return_order[0]` = die gewaehlte Platte, der Rest bleibt in
                // Ziehreihenfolge (par.12.1: entschieden wird allein der Kopf).
                let mut order: Vec<usize> = Vec::with_capacity(pending.rest_in_draw_order.len());
                order.push(pending.rest_in_draw_order[*pos]);
                for (i, id) in pending.rest_in_draw_order.iter().enumerate() {
                    if i != *pos {
                        order.push(*id);
                    }
                }
                self.state.pending_dome_choice = Some(PendingDomeChoice::FromDrawStack {
                    chosen_id: pending.chosen_id,
                    slot_row: pending.slot_row,
                    slot_col: pending.slot_col,
                    return_order: order,
                });
                // Beendet den Zug NICHT -- Stufe "Rotation" folgt.
            }
            Action::ChooseDomeSlot(m) => {
                if let Some(e) = validate_dome_move(&self.state, m) {
                    return Err(e);
                }
                self.state.pending_dome_choice = Some(PendingDomeChoice::FromDisplay {
                    dome_tile_id: m.dome_tile_id,
                    slot_row: m.slot_row,
                    slot_col: m.slot_col,
                });
                // Beendet den Zug NICHT -- Stufe 2 (Rotation) folgt direkt,
                // derselbe Spieler ist weiter am Zug.
            }
            Action::DrawStackPeek => {
                execute_draw_stack_peek(&mut self.state)?;
                // Beendet den Zug NICHT -- derselbe Spieler entscheidet als
                // naechstes erneut (weiterziehen oder waehlen).
            }
            Action::StopDrawStack => {
                // K2: Vorderseiten aufdecken (Flag), der Zug geht weiter mit
                // der Wahl. Legalitaet oben vor jeder Mutation geprueft.
                self.state.stack_draw_stopped = true;
                let name = self.state.players[self.state.current_player].name.clone();
                let n = self.state.pending_stack_draw.len();
                self.state.log_event(format!("{name}: hoert auf zu ziehen ({n} Platte(n) aufgedeckt)"));
            }
            Action::ChooseDrawStackSlot(m) => {
                if let Some(e) = validate_draw_from_stack(&self.state, m) {
                    return Err(e);
                }
                // R3 (`PREREG_dome_return_order.md` par.12.1): bei mindestens
                // zwei Restplatten kommt der Rueckgabeknoten ZWISCHEN diese
                // Stufe und die Rotation. Das eingereichte `m.return_order`
                // wird dann NICHT uebernommen -- der Knoten bestimmt den Kopf,
                // der Rest bleibt Ziehreihenfolge. Bei ausgeschaltetem Tor
                // genau der Bestandspfad.
                let rest = rest_in_draw_order(&self.state, m.chosen_id);
                if return_order_node_applies(&self.state, rest.len()) {
                    self.state.pending_return_order = Some(PendingReturnOrder {
                        chosen_id: m.chosen_id,
                        slot_row: m.slot_row,
                        slot_col: m.slot_col,
                        rest_in_draw_order: rest,
                    });
                } else {
                    self.state.pending_dome_choice = Some(PendingDomeChoice::FromDrawStack {
                        chosen_id: m.chosen_id,
                        slot_row: m.slot_row,
                        slot_col: m.slot_col,
                        return_order: m.return_order.clone(),
                    });
                }
                // Beendet den Zug NICHT -- Stufe 2 (Rotation) folgt direkt.
            }
            Action::ChooseDomeRotation(rot) => {
                let choice = match &self.state.pending_dome_choice {
                    Some(c) => c.clone(),
                    None => return Err("Keine offene Kuppel-Wahl fuer Rotation.".into()),
                };
                match choice {
                    PendingDomeChoice::FromDisplay { dome_tile_id, slot_row, slot_col } => {
                        let m = PlaceDomeTileMove { dome_tile_id, slot_row, slot_col, rotation: *rot };
                        if let Some(e) = validate_dome_move(&self.state, &m) {
                            return Err(e);
                        }
                        execute_dome_move(&mut self.state, &m)?;
                    }
                    PendingDomeChoice::FromDrawStack { chosen_id, slot_row, slot_col, return_order } => {
                        let m = DrawFromStackMove { chosen_id, slot_row, slot_col, rotation: *rot, return_order };
                        if let Some(e) = validate_draw_from_stack(&self.state, &m) {
                            return Err(e);
                        }
                        execute_draw_from_stack(&mut self.state, &m)?;
                    }
                }
                self.state.pending_dome_choice = None;
                // Klasse W: der Plattenzug ist abgeschlossen, der Pin erlischt
                // (Bauplan 4.1/E14). Bei `None` ein No-Op.
                self.state.dome_dice_pin = None;
                self.state.switch_player();
            }
            Action::BonusChip(m) => {
                if let Some(e) = validate_take_bonus_chip(&self.state, m) {
                    return Err(e);
                }
                execute_take_bonus_chip(&mut self.state, m)?;
                self.state.switch_player();
            }
            Action::Pass => {
                // Code-Review 2026-09-26 Befund 7: Pass nur, wenn er die EINZIGE
                // legale Aktion ist -- genau dann bietet `drafting_actions` ihn
                // an (auch als Sackgassen-Rueckfall der Pending-Zweige). Vorher
                // wurde er bedingungslos angenommen; Server und Referee prueften
                // selbst, direkte Aufrufer (py.rs `apply_pass`) nicht. Fuer jeden
                // Pass aus `drafting_actions` (Suche, Self-Play, Arena) aendert
                // sich nichts; die Neuberechnung laeuft nur im Pass-Zweig.
                let legal = drafting_actions(&self.state);
                if !(legal.len() == 1 && legal[0] == Action::Pass) {
                    return Err(format!(
                        "Passen ist nur erlaubt, wenn keine andere Aktion moeglich ist ({} legale Aktionen).",
                        legal.len()
                    ));
                }
                // Nutzer 2026-09-07 ("fuege in den logs das passen als eigenen schritt
                // ein"): der Pass steht als eigene Zeile im Log wie jede andere
                // Aktion. Der Replayer (tools/analyze_game_log.py, Kategorie PASS)
                // liest ihn; alte Logs ohne die Zeile rekonstruiert er weiter aus
                // dem Spielerwechsel. Die Suche (net_mcts/round5) laeuft auf Kopien
                // und liest das Log nie; Anker-Records tragen kein Log.
                let name = self.state.players[self.state.current_player].name.clone();
                self.state.log_event(format!("⏭️ {name}: passt"));
                self.state.switch_player();
            }
        }
        self.check_phase_transition();
        Ok(())
    }

    /// Alle gültigen Drafting-Aktionen des aktiven Spielers (ohne Stapel-Zug,
    /// dessen Auswahl agentenseitig erfolgt). Leer → [Pass].
    pub fn valid_drafting_actions(&self) -> Vec<Action> {
        drafting_actions(&self.state)
    }

    fn check_phase_transition(&mut self) {
        // Weg A: waehrend der offenen Mondstapel-Reihenfolge liegen die
        // Reststeine "in der Hand" -- die Fabrik sieht LEER aus, obwohl sie es
        // nicht ist. Ohne diesen Riegel koennte `check_drafting_complete` die
        // Phase beenden, waehrend ein Teilzug noch offen ist (der Fall tritt
        // ein, sobald diese Fabrik die letzte nicht leere Quelle war).
        // Bitidentisch, solange das Feld `None` ist.
        if self.state.pending_moon_order.is_some() {
            return;
        }
        if self.state.phase == Phase::Drafting && check_drafting_complete(&mut self.state) {
            self.state.phase = Phase::Tiling;
            self.state.tiling_done = [false, false];
            for p in self.state.players.iter_mut() {
                p.tiled_max_row = -1;
            }
            self.state.log_event("Tiling-Phase beginnt.");
            // Unplatzierbare Reihen → Strafleiste (für beide Spieler).
            for pi in 0..NUM_PLAYERS {
                let moved = {
                    let (players, tower) = (&mut self.state.players, &mut self.state.tower);
                    process_unplaceable_rows(&mut players[pi], tower)
                };
                for (row_idx, color, n) in moved {
                    let name = self.state.players[pi].name.clone();
                    self.state.log_event(format!(
                        "⚠️  {name}: Musterreihe {} ({}) nicht platzierbar → {n}× Strafleiste",
                        row_idx + 1,
                        color.value()
                    ));
                }
            }
        }
    }

    // ── Tiling-Phase ──────────────────────────────────────────────────────────

    /// Alle gültigen Tiling-Aktionen des Spielers (leer → Spieler kann `EndTiling`).
    pub fn valid_tiling_actions(&self, player_idx: usize) -> Vec<TilingAction> {
        generate_tiling_actions(&self.state, player_idx)
    }

    /// Führt eine einzelne, validierte Tiling-Aktion aus und gibt die Punkte zurück.
    pub fn apply_single_tiling(
        &mut self,
        player_idx: usize,
        action: &TilingAction,
    ) -> Result<i32, String> {
        if let Some(e) = validate_tiling_action(&self.state, player_idx, action) {
            return Err(e);
        }
        execute_full_tiling(&mut self.state, player_idx, action)
    }

    /// Wendet einen Tiling-Phasen-Zug an (Stein legen / Chips nutzen / beenden).
    /// `EndTiling` kann den Rundenwechsel auslösen und braucht daher den RNG.
    pub fn apply_tiling<R: Rng + ?Sized>(
        &mut self,
        mv: &TilingMove,
        rng: &mut R,
    ) -> Result<(), String> {
        if self.state.phase != Phase::Tiling {
            return Err(format!(
                "Tiling-Zug in Phase '{}' nicht erlaubt.",
                self.state.phase.as_str()
            ));
        }
        match mv {
            TilingMove::Place(action) => {
                let pi = self.state.current_player;
                self.apply_single_tiling(pi, action)?;
                Ok(())
            }
            TilingMove::UseChips { player, pattern_row } => {
                // Chips VOR dem Anwenden beschriften (danach sind sie aus der Hand):
                // `apply_bonus_chips_to_row` waehlt ueber `greedy_chip_alloc`, dieselbe
                // Funktion auf demselben Zustand liefert hier also genau die Auswahl,
                // die gleich verbraucht wird.
                let label = crate::round_end::greedy_chip_alloc(&self.state.players[*player], *pattern_row)
                    .map(|idx| crate::round_end::chips_label(&self.state.players[*player], &idx))
                    .unwrap_or_default();
                if !apply_bonus_chips_to_row(&mut self.state.players[*player], *pattern_row) {
                    return Err(format!("Reihe {} nicht mit Chips komplettierbar.", pattern_row + 1));
                }
                let name = self.state.players[*player].name.clone();
                self.state.log_event(format!(
                    "🎴 {name} komplettiert Reihe {} vollständig mit Bonus-Chips ({label})!",
                    pattern_row + 1
                ));
                Ok(())
            }
            TilingMove::EndTiling { player } => self.end_tiling(*player, rng),
        }
    }

    /// Beendet das Tiling für einen Spieler; wechselt zum anderen oder schließt
    /// die Phase ab (Strafen + Rundenwechsel/Spielende).
    fn end_tiling<R: Rng + ?Sized>(&mut self, player: usize, rng: &mut R) -> Result<(), String> {
        if !self.valid_tiling_actions(player).is_empty() {
            return Err(format!("Noch Tiling-Züge offen für Spieler {player}."));
        }
        self.state.tiling_done[player] = true;
        let other = 1 - player;
        if !self.state.tiling_done[other] {
            self.state.current_player = other;
            return Ok(());
        }
        self.state.tiling_done = [false, false];
        self.execute_end_tiling(rng);
        Ok(())
    }

    /// Rundenende-Abschluss: unplatzierbare Reihen, Strafen, dann Rundenwechsel
    /// oder Spielende. Port von engine/game.py `_execute_end_tiling`.
    fn execute_end_tiling<R: Rng + ?Sized>(&mut self, rng: &mut R) {
        for pi in 0..NUM_PLAYERS {
            let moved = {
                let (players, tower) = (&mut self.state.players, &mut self.state.tower);
                process_unplaceable_rows(&mut players[pi], tower)
            };
            for (row_idx, color, n) in moved {
                let name = self.state.players[pi].name.clone();
                self.state.log_event(format!(
                    "⚠️  {name}: Musterreihe {} ({}) nicht platzierbar → {n}× Strafleiste",
                    row_idx + 1,
                    color.value()
                ));
            }
        }

        for pi in 0..NUM_PLAYERS {
            let pen = score_penalty(&mut self.state.players[pi]);
            let broken = self.state.players[pi].clear_broken();
            self.state.tower.add(&broken);
            if pen < 0 {
                self.state.players[pi].apply_score(pen);
                let (name, score) = {
                    let p = &self.state.players[pi];
                    (p.name.clone(), p.score)
                };
                self.state.log_event(format!("{name}: Strafe {pen} Pkt → {score} Gesamt"));
            }
        }

        if self.is_final_round() {
            self.state.phase = Phase::End;
            self.state.log_event("Das Spiel ist beendet!");
        } else {
            self.next_round(rng);
        }
    }

    /// Bereitet die nächste Runde vor: Display auf 3 auffüllen, dann setup_new_round.
    fn next_round<R: Rng + ?Sized>(&mut self, rng: &mut R) {
        while self.state.dome_display.len() < 3 && !self.state.dome_tile_pool.is_empty() {
            self.state.note_dome_pool_draw_from_top();
            let t = self.state.dome_tile_pool.remove(0);
            self.state.dome_display.push(t);
        }
        setup_new_round(&mut self.state, rng);
        self.state.phase = Phase::Drafting;
    }

    // ── Endwertung ────────────────────────────────────────────────────────────

    /// Wendet die Wertungsplatten-Endwertung an (nach dem Spielende), schreibt
    /// die Punkte gut und setzt die Phase auf `Final`. Gibt die Detailergebnisse
    /// je Spieler zurück. Port von engine/game.py `_calculate_end_scoring`.
    pub fn apply_end_scoring(&mut self) -> Vec<EndScoring> {
        let ids = self.state.scoring_tile_ids.clone();
        let mut results = Vec::with_capacity(NUM_PLAYERS);
        for pi in 0..NUM_PLAYERS {
            let res = calculate_end_scoring(&self.state.players[pi], &ids);
            self.state.players[pi].apply_score(res.total);
            let (name, score) = {
                let p = &self.state.players[pi];
                (p.name.clone(), p.score)
            };
            self.state
                .log_event(format!("🏆 {name}: Endwertung {} Pkt → Gesamt: {score} Pkt", res.total));
            for d in &res.details {
                self.state
                    .log_event(format!("   {} {}: {} Pkt", d.emoji, d.name, d.score));
            }
            results.push(res);
        }
        self.state.phase = Phase::Final;
        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::moves::{Move, PlaceAction, TakeAction, TakeSource};
    use crate::tile::TileColor;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn names() -> [String; 2] {
        ["P1".into(), "P2".into()]
    }

    // ── Weg A: Mondstapel-Reihenfolge als eigener Entscheidungsknoten ─────────
    //
    // `PREREG_moon_stack_order.md` par.12.2/12.6. Die Tests decken ab: Bestand
    // bitidentisch ohne Tor, Ein-Varianten-Fall kanonisch, genau die erlaubten
    // Kandidaten, Spielerwechsel erst nach dem letzten Teilzug, Phasenriegel.

    /// Frische Partie ohne ausstehende Startkuppeln.
    fn started_game(seed: u64) -> Game {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        game
    }

    /// Sucht eine kleine Fabrik samt Farbe, deren Reststeine MINDESTENS ZWEI
    /// verschiedene Farben haben -- genau der Fall, in dem der Knoten greift.
    fn small_sun_with_two_distinct_rest(
        state: &GameState,
    ) -> Option<(usize, TileColor, Vec<TileColor>)> {
        for f in &state.factories {
            for c in f.sun_colors() {
                let rest: Vec<TileColor> = f.sun_tiles.iter().copied().filter(|&t| t != c).collect();
                if moon_order_has_real_choice(&rest) {
                    return Some((f.factory_id, c, rest));
                }
            }
        }
        None
    }

    fn stone_move(factory_id: usize, color: TileColor, rest: Vec<TileColor>, row: i32) -> Move {
        Move {
            take: TakeAction {
                source: TakeSource::SmallFactorySun,
                color,
                factory_id: Some(factory_id),
                moon_order: rest,
            },
            place: PlaceAction { row_index: row },
        }
    }

    fn moon_stack_of(state: &GameState, factory_id: usize) -> Vec<TileColor> {
        let f = state.factories.iter().find(|f| f.factory_id == factory_id).expect("Fabrik");
        assert_eq!(f.moon_stacks.len(), 1, "genau ein Stapel erwartet");
        f.moon_stacks[0].clone()
    }

    /// Tabelle der Faelle, in denen KEIN Entscheidungsknoten entsteht und der
    /// Zug den Bestandspfad geht (zusammengelegt aus
    /// moon_order_node_is_off_without_the_gate_and_the_move_stays_bitidentical,
    /// moon_order_node_stays_off_when_only_one_colour_remains und
    /// return_order_node_is_off_without_the_gate): Fall 1 Mond-Knoten ohne Tor,
    /// Fall 2 Mond-Knoten mit Tor aber nur einer Reihenfolge, Fall 3
    /// Rueckgabe-Knoten ohne Tor.
    #[test]
    fn order_nodes_stay_off_and_the_move_stays_bitidentical_without_gate_or_choice() {
        // Fall 1: Ohne `extended_action_nodes` -- Heuristik-Seite, 406er-Netz, GUI,
        // Replay -- laeuft genau der Bestand: Rest liegt sofort ab, Spieler
        // wechselt, kein anhaengiger Knoten.
        let mut game = started_game(7);
        let (fid, color, rest) =
            small_sun_with_two_distinct_rest(&game.state).expect("Fixtur braucht so eine Fabrik");
        assert!(!game.state.extended_action_nodes[0], "Default ist AUS");
        let before = game.state.current_player;
        game.apply_drafting(&Action::Stone(stone_move(fid, color, rest.clone(), -1))).unwrap();
        assert!(game.state.pending_moon_order.is_none(), "kein Knoten ohne Tor");
        assert_eq!(game.state.current_player, 1 - before, "Zug ist beendet");
        assert_eq!(moon_stack_of(&game.state, fid), rest, "kanonische Reihenfolge");

        // Fall 2: Tor AN, aber nur eine eindeutige Reihenfolge: ebenfalls Bestandspfad
        // (`unique_moon_orders([rot, rot]).len() == 1`).
        {
            let mut game = started_game(3);
            game.state.extended_action_nodes = [true, true];
            let fid = game.state.factories[0].factory_id;
            game.state.factories[0].sun_tiles = vec![TileColor::Blau, TileColor::Rot, TileColor::Rot];
            game.state.factories[0].moon_stacks.clear();
            let rest = vec![TileColor::Rot, TileColor::Rot];
            assert!(!moon_order_has_real_choice(&rest), "Fall 2");
            let before = game.state.current_player;
            game.apply_drafting(&Action::Stone(stone_move(fid, TileColor::Blau, rest.clone(), -1)))
                .unwrap();
            assert!(game.state.pending_moon_order.is_none(), "Fall 2");
            assert_eq!(game.state.current_player, 1 - before, "Fall 2");
            assert_eq!(moon_stack_of(&game.state, fid), rest, "Fall 2");
        }

        // Fall 3: Ohne Tor geht es wie im Bestand direkt zur Rotation, und das
        // eingereichte `return_order` wird uebernommen.
        {
            let mut game = started_game(12);
            assert!(!game.state.extended_action_nodes[0], "Fall 3");
            peek_n(&mut game, 3);
            let m = generate_draw_stack_moves(&game.state).into_iter().next().expect("Kandidat");
            let eingereicht = m.return_order.clone();
            game.apply_drafting(&Action::ChooseDrawStackSlot(m)).unwrap();
            assert!(game.state.pending_return_order.is_none(), "Fall 3: kein Knoten ohne Tor");
            match game.state.pending_dome_choice.clone().expect("direkt die Rotation") {
                PendingDomeChoice::FromDrawStack { return_order, .. } => {
                    assert_eq!(return_order, eingereicht, "Fall 3");
                }
                other => panic!("Fall 3: falsche Stufe: {other:?}"),
            }
        }
    }

    #[test]
    fn moon_order_node_offers_exactly_the_distinct_remaining_colours() {
        // Kandidaten = die VERSCHIEDENEN Farben der noch nicht zugeordneten
        // Reststeine, in `TileColor::NORMAL`-Reihenfolge (= Reihenfolge der IDs
        // 406..410). Nichts anderes ist erlaubt.
        let mut game = started_game(7);
        game.state.extended_action_nodes = [true, true];
        let (fid, color, rest) =
            small_sun_with_two_distinct_rest(&game.state).expect("Fixtur braucht so eine Fabrik");
        game.apply_drafting(&Action::Stone(stone_move(fid, color, rest.clone(), -1))).unwrap();
        let pending = game.state.pending_moon_order.clone().expect("Knoten offen");
        assert_eq!(pending.factory_id, fid);
        assert_eq!(pending.remaining, rest, "die Reststeine liegen 'in der Hand'");
        let f = game.state.factories.iter().find(|f| f.factory_id == fid).unwrap();
        assert!(f.moon_is_empty(), "noch nichts abgelegt");

        let want: Vec<Action> = TileColor::NORMAL
            .iter()
            .copied()
            .filter(|c| rest.contains(c))
            .map(Action::ChooseMoonTop)
            .collect();
        assert!(want.len() >= 2);
        assert_eq!(drafting_actions(&game.state), want);

        // Alles andere prallt ab.
        assert!(game.apply_drafting(&Action::DrawStackPeek).is_err());
        if let Some(c) = TileColor::NORMAL.iter().copied().find(|c| !rest.contains(c)) {
            assert!(game.apply_drafting(&Action::ChooseMoonTop(c)).is_err());
            assert!(
                game.state.pending_moon_order.is_some(),
                "ein Fehlschlag laesst den Knoten unveraendert stehen"
            );
        }
    }

    #[test]
    fn moon_order_node_switches_player_only_after_the_last_step() {
        // Der Spieler bleibt ueber ALLE Teilzuege am Zug und wechselt erst,
        // wenn der Rest bestimmt ist. Danach liegt der Stapel in genau der
        // gewaehlten Reihenfolge: zuerst gewaehlt = oben.
        let mut game = started_game(7);
        game.state.extended_action_nodes = [true, true];
        let mover = game.state.current_player;
        let (fid, color, rest) =
            small_sun_with_two_distinct_rest(&game.state).expect("Fixtur braucht so eine Fabrik");
        game.apply_drafting(&Action::Stone(stone_move(fid, color, rest.clone(), -1))).unwrap();

        let mut picked: Vec<TileColor> = Vec::new();
        let mut guard = 0;
        while game.state.pending_moon_order.is_some() {
            guard += 1;
            assert!(guard <= 4, "der Knoten muss nach wenigen Teilzuegen schliessen");
            assert_eq!(game.state.current_player, mover, "kein Wechsel mitten im Zug");
            let cands = moon_top_candidates(game.state.pending_moon_order.as_ref().unwrap());
            // Bewusst der LETZTE Kandidat, damit die gewaehlte Reihenfolge nicht
            // versehentlich die kanonische ist.
            let c = *cands.last().unwrap();
            picked.push(c);
            game.apply_drafting(&Action::ChooseMoonTop(c)).unwrap();
        }
        assert_eq!(game.state.current_player, 1 - mover, "Wechsel erst am Ende");

        let stack = moon_stack_of(&game.state, fid);
        assert_eq!(stack.len(), rest.len(), "dieselbe Multimenge, nur anders geordnet");
        // Index 0 = unten, letzter = oben (factory.rs:62-67).
        assert_eq!(*stack.last().unwrap(), picked[0], "zuerst gewaehlt liegt oben");
        let mut a: Vec<&str> = stack.iter().map(|c| c.value()).collect();
        let mut b: Vec<&str> = rest.iter().map(|c| c.value()).collect();
        a.sort_unstable();
        b.sort_unstable();
        assert_eq!(a, b);
    }

    #[test]
    fn moon_order_node_blocks_the_phase_transition_until_it_closes() {
        // Der Riegel in `check_phase_transition`: waehrend der Knoten offen ist,
        // SIEHT die Fabrik leer aus (der Rest liegt in der Hand). Ohne Riegel
        // koennte die Drafting-Phase mitten im Zug enden.
        let mut game = started_game(21);
        game.state.extended_action_nodes = [true, true];
        game.state.factories[0].sun_tiles = vec![TileColor::Blau, TileColor::Rot, TileColor::Gelb];
        game.state.factories[0].moon_stacks.clear();
        for f in game.state.factories.iter_mut().skip(1) {
            f.sun_tiles.clear();
            f.moon_stacks.clear();
        }
        game.state.large_factory.sun_tiles.clear();
        game.state.large_factory.moon_pool.clear();
        let fid = game.state.factories[0].factory_id;
        let rest = vec![TileColor::Rot, TileColor::Gelb];
        game.apply_drafting(&Action::Stone(stone_move(fid, TileColor::Blau, rest, -1))).unwrap();
        assert_eq!(
            game.state.phase,
            Phase::Drafting,
            "Phase bleibt, solange der Knoten offen ist"
        );
        assert!(game.state.pending_moon_order.is_some());
        game.apply_drafting(&Action::ChooseMoonTop(TileColor::Rot)).unwrap();
        assert!(game.state.pending_moon_order.is_none());
        // Der Rest liegt jetzt auf dem Mond -- die Runde ist NICHT vorbei.
        assert_eq!(game.state.phase, Phase::Drafting);
    }

    // ── R3: Rueckgabe-Reihenfolge als eigener Entscheidungsknoten ─────────────

    /// Zieht `n` Platten verdeckt (Score 0 -> gratis, siehe
    /// `stack_peek_at_zero_score_allows_unlimited_draws`).
    fn peek_n(game: &mut Game, n: usize) {
        game.state.players[game.state.current_player].score = 0;
        for _ in 0..n {
            game.apply_drafting(&Action::DrawStackPeek).expect("Peek muss gehen");
        }
    }

    #[test]
    fn return_order_node_offers_capped_draw_positions_and_orders_the_head() {
        // Kandidaten sind die ZIEH-Positionen (gedeckelt auf
        // RETURN_ORDER_MAX_PERMUTED), der Spieler bleibt am Zug, und
        // `return_order[0]` ist die gewaehlte Platte -- der Rest bleibt in
        // Ziehreihenfolge.
        let mut game = started_game(12);
        game.state.extended_action_nodes = [true, true];
        let mover = game.state.current_player;
        peek_n(&mut game, 4);
        let drawn: Vec<usize> = game.state.pending_stack_draw.iter().map(|t| t.tile_id).collect();
        assert_eq!(drawn.len(), 4);
        let m = generate_draw_stack_moves(&game.state)
            .into_iter()
            .next()
            .expect("mindestens ein Kandidat");
        let chosen = m.chosen_id;
        let rest = rest_in_draw_order(&game.state, chosen);
        assert_eq!(rest.len(), 3);
        game.apply_drafting(&Action::ChooseDrawStackSlot(m)).unwrap();

        let pending = game.state.pending_return_order.clone().expect("R3-Knoten offen");
        assert!(
            game.state.pending_dome_choice.is_none(),
            "die Rotation kommt erst NACH dem Knoten"
        );
        assert_eq!(pending.rest_in_draw_order, rest);
        assert_eq!(
            drafting_actions(&game.state),
            (0..crate::self_play::RETURN_ORDER_MAX_PERMUTED)
                .map(Action::ChooseReturnFirst)
                .collect::<Vec<_>>(),
            "drei Kandidaten, gedeckelt"
        );
        assert!(game.apply_drafting(&Action::ChooseDomeRotation(0)).is_err());
        assert!(game.apply_drafting(&Action::ChooseReturnFirst(99)).is_err());
        assert!(
            game.state.pending_return_order.is_some(),
            "ein Fehlschlag laesst den Knoten stehen"
        );

        game.apply_drafting(&Action::ChooseReturnFirst(1)).unwrap();
        assert_eq!(game.state.current_player, mover, "kein Wechsel mitten im Zug");
        match game.state.pending_dome_choice.clone().expect("jetzt die Rotation") {
            PendingDomeChoice::FromDrawStack { return_order, chosen_id, .. } => {
                assert_eq!(chosen_id, chosen);
                let mut want = vec![rest[1]];
                want.extend(rest.iter().enumerate().filter(|(i, _)| *i != 1).map(|(_, id)| *id));
                assert_eq!(return_order, want, "gewaehlte Platte zuerst, Rest in Ziehreihenfolge");
            }
            other => panic!("falsche Stufe: {other:?}"),
        }
    }

    #[test]
    fn action_id_round_trip_covers_the_eight_new_ids() {
        // Zug -> ID -> Zug fuer 406..413. Der ID-Weg ist
        // `self_play::action_to_id_direct`, derselbe, den die Suche nutzt; beide
        // neuen Zweige lesen `state` nicht.
        let game = started_game(5);
        for (i, c) in TileColor::NORMAL.iter().copied().enumerate() {
            let a = Action::ChooseMoonTop(c);
            let id = crate::self_play::action_to_id_direct(&game.state, &a);
            assert_eq!(id, 406 + i);
            assert_eq!(Action::ChooseMoonTop(TileColor::NORMAL[id - 406]), a);
        }
        for pos in 0..crate::self_play::RETURN_ORDER_MAX_PERMUTED {
            let a = Action::ChooseReturnFirst(pos);
            let id = crate::self_play::action_to_id_direct(&game.state, &a);
            assert_eq!(id, 411 + pos);
            assert_eq!(Action::ChooseReturnFirst(id - 411), a);
        }
        // Seit K2 (2026-11-30) ist 414 (`dome_stack_stop`) die letzte ID einer
        // Engine-Aktion; dahinter liegen seit S1 (2026-12-03) die 36 Zell-IDs
        // des Tilings (415..450, `features::tiling_cell_action_id`).
        let stop = crate::self_play::action_to_id_direct(&game.state, &Action::StopDrawStack);
        assert_eq!(stop, 414);
        assert_eq!(crate::features::TILING_CELL_ACTION_ID_BASE, 415);
        assert_eq!(crate::net_mcts::NUM_ACTIONS, 467);
    }

    #[test]
    fn stack_peek_at_zero_score_allows_unlimited_draws() {
        // Regelbuch-Variante (Vollaudit 2026-07-21): Weiterziehen darf
        // beliebig oft wiederholt werden, je Ziehung -1 Pkt, Score klemmt
        // bei 0 -- bei 0 Punkten also effektiv gratis, bis der Stapel leer
        // ist. R6-Nachtrag (Paket 3, 2026-07-22): "gratis" heisst jetzt
        // WIRKLICH kostenlos -- `apply_paid_cost` zieht nur den tatsaechlich
        // bezahlten Betrag ab (0, wenn score schon 0 ist), `score_unclamped`
        // bleibt bei diesen Gratis-Ziehungen daher KONSTANT (anders als bei
        // STRAFEN, Fund 7, deren ungeklemmte Zaehlung weiter ins Minus laeuft).
        let mut rng = StdRng::seed_from_u64(12);
        let mut game = Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        game.state.players[game.state.current_player].score = 0;
        let unclamped_before = game.state.players[0].score_unclamped;

        for i in 1..=4 {
            assert!(
                validate_draw_stack_peek(&game.state).is_none(),
                "{i}. Ziehung bei 0 Punkten muss erlaubt sein"
            );
            execute_draw_stack_peek(&mut game.state).expect("Ziehung");
            assert_eq!(game.state.players[0].score, 0, "Punkte duerfen nie unter 0 fallen");
            assert_eq!(
                game.state.players[0].score_unclamped, unclamped_before,
                "score_unclamped muss bei GRATIS-Ziehungen (score=0) konstant bleiben, kein realer Kosten-Betrag"
            );
        }
    }

    #[test]
    fn stack_peek_with_positive_score_pays_real_cost() {
        // Mini-Test (Paket 3): bei score>0 ist die Ziehung ein echter Kauf --
        // score UND score_unclamped sinken beide um genau 1 (voll bezahlt,
        // kein Gratis-Fall).
        let mut rng = StdRng::seed_from_u64(99);
        let mut game = Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        let pi = game.state.current_player;
        game.state.players[pi].score = 5;
        game.state.players[pi].score_unclamped = 5;

        execute_draw_stack_peek(&mut game.state).expect("Ziehung");
        assert_eq!(game.state.players[pi].score, 4, "voller Kaufpreis -1 bei ausreichendem Punktestand");
        assert_eq!(game.state.players[pi].score_unclamped, 4, "score_unclamped zieht denselben tatsaechlich bezahlten Betrag ab");
    }

    #[test]
    fn tie_break_uses_first_player_next_round() {
        // R1 (Vollaudit 2026-07-21): bei Gleichstand gewinnt, wer die
        // Startspielerfliese genommen hat. `holds_first_player_marker` ist
        // nach der Runde-5-Wertung immer false (score_penalty räumt es),
        // daher entscheidet `first_player_next_round`.
        let mut rng = StdRng::seed_from_u64(7);
        let mut game = Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        game.state.players[0].score = 30;
        game.state.players[1].score = 30;
        // score_penalty hat die Flags bereits geräumt (wie nach Runde 5).
        game.state.players[0].holds_first_player_marker = false;
        game.state.players[1].holds_first_player_marker = false;

        game.state.first_player_next_round = 0;
        assert_eq!(determine_winner(&game.state), 0);
        game.state.first_player_next_round = 1;
        assert_eq!(determine_winner(&game.state), 1);
    }

    /// Nutzer 2026-09-07: ein Pass schreibt GENAU eine eigene Log-Zeile mit dem
    /// Namen des Passenden, danach ist der andere Spieler dran.
    ///
    /// Angepasst mit Befund 7 (Code-Review 2026-09-26): frueher passte der Test
    /// in der Eroeffnung von Runde 1, wo Steinzuege legal sind -- das ging nur,
    /// weil Pass bedingungslos angenommen wurde. Jetzt baut er eine Stellung, in
    /// der Pass die einzige legale Aktion ist ([`pass_only_game`]).
    #[test]
    fn pass_writes_its_own_log_line() {
        let mut game = pass_only_game(9);
        assert_eq!(drafting_actions(&game.state), vec![Action::Pass], "Testvoraussetzung");
        let before = game.state.log.len();
        let who = game.state.players[0].name.clone();
        game.apply_drafting(&Action::Pass).expect("Pass ohne offene Teilzuege ist anwendbar");
        let new: Vec<&String> = game.state.log[before..].iter().collect();
        assert_eq!(new.len(), 1, "genau eine Zeile: {new:?}");
        assert_eq!(new[0], &format!("[R{}] ⏭️ {who}: passt", game.state.round_number));
        assert_eq!(game.state.current_player, 1);
    }

    // ── Code-Review 2026-09-26: illegale Eingaben aendern den Zustand nicht ──

    /// Vollstaendiger Zustandsabdruck fuer Vorher/Nachher-Vergleiche: das
    /// exakte JSON traegt auch Beutel-, Turm- und Stapelreihenfolge, die
    /// anhaengige Kuppelwahl und das ungefensterte Log.
    fn snapshot(state: &GameState) -> serde_json::Value {
        crate::serialize::state_to_json_exact(state, false)
    }

    /// Stellung, in der Spieler 0 am Zug ist und NUR passen kann: alle Quellen
    /// leer, beide Kuppelplaettchen verbraucht, kein Bonuschip aufgedeckt. Die
    /// Bonuschips liegen noch verdeckt auf den (leeren) Fabriken, darum endet
    /// das Drafting durch den Pass nicht (`check_drafting_complete`).
    fn pass_only_game(seed: u64) -> Game {
        let mut game = started_game(seed);
        game.state.current_player = 0;
        for f in game.state.factories.iter_mut() {
            f.sun_tiles.clear();
            f.moon_stacks.clear();
        }
        game.state.large_factory.sun_tiles.clear();
        game.state.large_factory.moon_pool.clear();
        let p = &mut game.state.players[0];
        p.dome_tiles_placed_this_round = 2;
        p.player_tokens_used = 2;
        game
    }

    /// Befund 7: Pass wird abgewiesen, solange eine andere Aktion legal ist,
    /// und der Zustand bleibt dabei unveraendert (kein Spielerwechsel, keine
    /// Logzeile).
    #[test]
    fn pass_is_rejected_while_other_actions_are_legal() {
        let mut game = started_game(9);
        let legal = drafting_actions(&game.state);
        assert!(legal.len() > 1 && !legal.contains(&Action::Pass), "Testvoraussetzung: Eroeffnung");
        let before = snapshot(&game.state);
        assert!(game.apply_drafting(&Action::Pass).is_err(), "Pass neben legalen Zuegen muss Err sein");
        assert_eq!(snapshot(&game.state), before, "abgewiesener Pass darf nichts veraendern");
    }

    /// Befund 1, Ablage-Pfad: eine unzulaessige Rotation wird in Stufe 2
    /// abgewiesen, BEVOR die Platte die Ablage verlaesst; die offene Wahl
    /// bleibt stehen und ist mit einer gueltigen Rotation weiter abschliessbar.
    #[test]
    fn dome_rotation_invalid_is_rejected_before_the_tile_leaves_the_display() {
        let mut game = started_game(5);
        let tid = game.state.dome_display[0].tile_id;
        game.apply_drafting(&Action::ChooseDomeSlot(PlaceDomeTileMove {
            dome_tile_id: tid,
            slot_row: 0,
            slot_col: 0,
            rotation: 0,
        }))
        .expect("Kachel+Slot-Wahl sollte gelingen");
        let before = snapshot(&game.state);
        for bad in [45u32, 1, 360, u32::MAX] {
            assert!(
                validate_dome_move(
                    &game.state,
                    &PlaceDomeTileMove { dome_tile_id: tid, slot_row: 0, slot_col: 0, rotation: bad }
                )
                .is_some(),
                "Validator muss Rotation {bad} ablehnen"
            );
            assert!(game.apply_drafting(&Action::ChooseDomeRotation(bad)).is_err(), "Rotation {bad}");
            assert_eq!(snapshot(&game.state), before, "Rotation {bad} darf nichts veraendern");
            // Auch der direkte Ausfuehrer entnimmt nichts mehr.
            let direct = PlaceDomeTileMove { dome_tile_id: tid, slot_row: 0, slot_col: 0, rotation: bad };
            assert!(execute_dome_move(&mut game.state, &direct).is_err());
            assert_eq!(snapshot(&game.state), before, "execute_dome_move({bad}) darf nichts veraendern");
        }
        // Gegenprobe: die Wahl ist weiter legal abschliessbar.
        game.apply_drafting(&Action::ChooseDomeRotation(90)).expect("gueltige Rotation");
        assert!(game.state.pending_dome_choice.is_none());
        assert!(game.state.players[0].dome_grid.dome_slots[0][0].is_some());
    }

    /// Befund 1, Stapel-Pfad: vorher leerte `execute_draw_from_stack` den
    /// Ziehstapel und legte den Rest zurueck, bevor die Rotation scheiterte.
    #[test]
    fn draw_stack_rotation_invalid_keeps_the_drawn_tiles() {
        let mut game = started_game(12);
        peek_n(&mut game, 3);
        let m = generate_draw_stack_moves(&game.state).into_iter().next().expect("Kandidat");
        game.apply_drafting(&Action::ChooseDrawStackSlot(m.clone())).expect("Wahl sollte gelingen");
        assert!(game.state.pending_dome_choice.is_some(), "Testvoraussetzung: Rotation steht aus");
        let before = snapshot(&game.state);
        for bad in [45u32, 91, u32::MAX] {
            let mv = DrawFromStackMove { rotation: bad, ..m.clone() };
            assert!(validate_draw_from_stack(&game.state, &mv).is_some(), "Validator: Rotation {bad}");
            assert!(game.apply_drafting(&Action::ChooseDomeRotation(bad)).is_err(), "Rotation {bad}");
            assert_eq!(snapshot(&game.state), before, "Rotation {bad} darf nichts veraendern");
            assert!(execute_draw_from_stack(&mut game.state, &mv).is_err());
            assert_eq!(snapshot(&game.state), before, "execute_draw_from_stack({bad}) darf nichts veraendern");
        }
        assert_eq!(game.state.pending_stack_draw.len(), 3, "gezogene Platten bleiben liegen");
        // Gegenprobe: legaler Abschluss.
        game.apply_drafting(&Action::ChooseDomeRotation(180)).expect("gueltige Rotation");
        assert!(game.state.pending_stack_draw.is_empty());
        assert!(game.state.pending_dome_choice.is_none());
    }

    /// Befund 1, Startsetzung: die Luecke im Display wurde vom Stapel
    /// nachgezogen, bevor die Rotation scheiterte.
    #[test]
    fn start_placement_invalid_rotation_leaves_display_and_stack_untouched() {
        let mut rng = StdRng::seed_from_u64(51);
        let mut game = Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        let tid = game.state.dome_display[0].tile_id;
        let before = snapshot(&game.state);
        for bad in [45u32, 1, u32::MAX] {
            assert!(apply_start_placement(&mut game.state, 1, tid, 0, 0, bad).is_err(), "Rotation {bad}");
            assert_eq!(snapshot(&game.state), before, "Rotation {bad} darf nichts veraendern");
        }
        apply_start_placement(&mut game.state, 1, tid, 0, 0, 270).expect("gueltige Startplatzierung");
    }

    /// Befund 6: `is_over` ist erst nach dem letzten Tiling wahr, nicht schon
    /// ab Beginn von Runde 5.
    #[test]
    fn is_over_follows_the_phase_not_the_round_number() {
        let mut game = started_game(3);
        assert!(!game.is_over());
        game.state.round_number = NUM_ROUNDS;
        for phase in [Phase::Drafting, Phase::Tiling] {
            game.state.phase = phase;
            assert!(!game.is_over(), "Runde 5 in Phase {phase:?} ist nicht vorbei");
        }
        for phase in [Phase::End, Phase::Final] {
            game.state.phase = phase;
            assert!(game.is_over(), "Phase {phase:?} ist das Spielende");
        }
    }

    /// Befund 6, Gegenstueck: der Rundenabschluss (`execute_end_tiling`) haengt
    /// weiter an der Rundenzahl -- nach Runde 4 folgt Runde 5, nach Runde 5
    /// `Phase::End`.
    #[test]
    fn end_tiling_still_ends_the_game_only_after_round_five() {
        for (round, want_phase, want_round) in
            [(NUM_ROUNDS - 1, Phase::Drafting, NUM_ROUNDS), (NUM_ROUNDS, Phase::End, NUM_ROUNDS)]
        {
            let mut rng = StdRng::seed_from_u64(77);
            let mut game = started_game(77);
            game.state.round_number = round;
            game.state.phase = Phase::Tiling;
            game.state.tiling_done = [false, false];
            for pi in 0..NUM_PLAYERS {
                assert!(game.valid_tiling_actions(pi).is_empty(), "Testvoraussetzung: nichts zu legen");
            }
            game.apply_tiling(&TilingMove::EndTiling { player: 0 }, &mut rng).expect("Spieler 0 beendet");
            game.apply_tiling(&TilingMove::EndTiling { player: 1 }, &mut rng).expect("Spieler 1 beendet");
            assert_eq!(game.state.phase, want_phase, "nach Runde {round}");
            assert_eq!(game.state.round_number, want_round, "nach Runde {round}");
            assert_eq!(game.is_over(), want_phase == Phase::End);
        }
    }

    /// Live-Server-Haenger-Bugfix (2026-08-02): der genau reproduzierte
    /// Fehler aus `static/log/game_20260802_123817_seed433494.log` --
    /// waehrend eines laufenden Stapel-Zugs (Aktion A, `pending_stack_draw`
    /// nicht leer) durfte bisher trotzdem eine Kachel aus der OFFENEN
    /// ABLAGE gewaehlt werden (`Action::ChooseDomeSlot`), weil
    /// `validate_dome_move` `pending_stack_draw` nicht kennt. Das liess die
    /// bereits gezogene Stapel-Kachel dauerhaft verwaist zurueck (nie
    /// platziert, nie zurueckgelegt) -- der naechste Spieler (im Live-Fall:
    /// die KI) erbte diesen Zustand und wurde in einen fuer sie untypischen
    /// Stapel-Zug-Zweig gezwungen. `drafting_actions` (die "Single Source of
    /// Truth") hat diese Aktion nie angeboten -- der Fehler war ausschliesslich
    /// in `apply_drafting`s fehlender Durchsetzung dieser Regel.
    /// Zusammengelegt aus apply_drafting_blocked_dome_display_pick_while_stack_draw_pending
    /// und apply_drafting_blocked_stone_and_bonus_chip_while_stack_draw_pending
    /// (gleicher Aufbau: Seed 5, ein Peek, dann Fremdaktionen).
    ///
    /// Teil 1, Live-Server-Haenger-Bugfix (2026-08-02): der genau reproduzierte
    /// Fehler aus `static/log/game_20260802_123817_seed433494.log` --
    /// waehrend eines laufenden Stapel-Zugs (Aktion A, `pending_stack_draw`
    /// nicht leer) durfte bisher trotzdem eine Kachel aus der OFFENEN
    /// ABLAGE gewaehlt werden (`Action::ChooseDomeSlot`), weil
    /// `validate_dome_move` `pending_stack_draw` nicht kennt. Das liess die
    /// bereits gezogene Stapel-Kachel dauerhaft verwaist zurueck (nie
    /// platziert, nie zurueckgelegt) -- der naechste Spieler (im Live-Fall:
    /// die KI) erbte diesen Zustand und wurde in einen fuer sie untypischen
    /// Stapel-Zug-Zweig gezwungen. `drafting_actions` (die "Single Source of
    /// Truth") hat diese Aktion nie angeboten -- der Fehler war ausschliesslich
    /// in `apply_drafting`s fehlender Durchsetzung dieser Regel.
    ///
    /// Teil 2, systemischer Teil desselben Bugfixes: NICHT nur `ChooseDomeSlot`,
    /// sondern JEDE andere Aktion (Stein nehmen, Bonuschip nehmen, ...) muss
    /// waehrend eines laufenden Stapel-Zugs abgelehnt werden -- der zentrale
    /// Guard in `apply_drafting` deckt alle Aktionstypen ab, nicht nur den im
    /// Live-Log konkret beobachteten Fall.
    #[test]
    fn apply_drafting_blocked_while_stack_draw_pending() {
        let mut rng = StdRng::seed_from_u64(5);
        let mut game = Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        game.apply_drafting(&Action::DrawStackPeek).expect("Ziehung sollte gelingen");
        assert!(!game.state.pending_stack_draw.is_empty(), "Testvoraussetzung: Ziehung liegt an");

        // Teil 1: Ablage-Kachel waehrend des Stapel-Zugs.
        let display_tile_id = game.state.dome_display[0].tile_id;
        let attempt = PlaceDomeTileMove { dome_tile_id: display_tile_id, slot_row: 0, slot_col: 0, rotation: 0 };
        let err = game.apply_drafting(&Action::ChooseDomeSlot(attempt));
        assert!(
            err.is_err(),
            "ChooseDomeSlot (Ablage-Kachel) waehrend eines laufenden Stapel-Zugs muss abgelehnt werden"
        );
        assert!(
            !game.state.pending_stack_draw.is_empty(),
            "pending_stack_draw darf durch den abgelehnten Versuch nicht veraendert werden (keine Verwaisung)"
        );
        assert!(
            game.state.pending_dome_choice.is_none(),
            "kein PendingDomeChoice darf durch den abgelehnten Versuch entstehen"
        );

        // Teil 2: Stein und Bonuschip.
        let stone_attempt = Action::Stone(Move {
            take: TakeAction {
                source: TakeSource::SmallFactorySun,
                color: TileColor::Rot,
                factory_id: Some(1),
                moon_order: Vec::new(),
            },
            place: PlaceAction { row_index: 0 },
        });
        assert!(
            game.apply_drafting(&stone_attempt).is_err(),
            "Stein-Zug waehrend eines laufenden Stapel-Zugs muss abgelehnt werden"
        );

        let chip_attempt = Action::BonusChip(TakeBonusChipMove { factory_id: 1 });
        assert!(
            game.apply_drafting(&chip_attempt).is_err(),
            "Bonuschip-Zug waehrend eines laufenden Stapel-Zugs muss abgelehnt werden"
        );

        // Die legitime Fortsetzung bleibt unveraendert erlaubt (Regressions-
        // Sicherung: der neue Guard darf den NORMALEN Stapel-Zug-Ablauf nicht
        // versehentlich mit blockieren).
        assert!(
            game.apply_drafting(&Action::DrawStackPeek).is_ok(),
            "weiterziehen muss waehrend eines laufenden Stapel-Zugs weiterhin erlaubt sein"
        );
    }

    /// Engine-Audit U2 (2026-08-07): ein Sun-Zug von kleiner Fabrik OHNE
    /// factory_id muss als Err abgelehnt werden -- vorher liess
    /// `validate_small_sun`s `factory_id?` ihn passieren und `execute_take`
    /// panickte (`expect("small sun braucht factory_id")`), was direkten
    /// API-Aufrufern (server.py) den Prozess riss.
    #[test]
    fn apply_drafting_rejects_small_sun_without_factory_id() {
        let mut rng = StdRng::seed_from_u64(5);
        let mut game = Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        let stone = Action::Stone(Move {
            take: TakeAction {
                source: TakeSource::SmallFactorySun,
                color: TileColor::Rot,
                factory_id: None,
                moon_order: Vec::new(),
            },
            place: PlaceAction { row_index: -1 },
        });
        assert!(
            game.apply_drafting(&stone).is_err(),
            "Sun-Zug ohne factory_id muss Err liefern (kein Panic)"
        );
    }

    /// Analoger Guard fuer die ANDERE Pending-Situation (offene Kuppel-
    /// Rotation, Stufe 2 nach Kachel/Slot-Wahl) -- dieselbe Fehlerklasse
    /// (`pending_dome_choice` wurde bisher ebenfalls von keinem Validator
    /// geprueft), hier fuer die Ablage-Variante (`FromDisplay`) getestet.
    /// Zusammengelegt aus apply_drafting_blocked_while_start_tile_pending
    /// (Teil 2 unten: ausstehende Startkuppel-Platzierung).
    #[test]
    fn apply_drafting_blocked_while_dome_rotation_or_start_tile_pending() {
        let mut rng = StdRng::seed_from_u64(5);
        let mut game = Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        let display_tile_id = game.state.dome_display[0].tile_id;
        game.apply_drafting(&Action::ChooseDomeSlot(PlaceDomeTileMove {
            dome_tile_id: display_tile_id,
            slot_row: 0,
            slot_col: 0,
            rotation: 0,
        }))
        .expect("Kachel+Slot-Wahl sollte gelingen");
        assert!(game.state.pending_dome_choice.is_some(), "Testvoraussetzung: Rotation steht aus");

        let chip_attempt = Action::BonusChip(TakeBonusChipMove { factory_id: 1 });
        assert!(
            game.apply_drafting(&chip_attempt).is_err(),
            "Bonuschip-Zug waehrend offener Kuppel-Rotation muss abgelehnt werden"
        );
        assert!(game.state.pending_dome_choice.is_some(), "PendingDomeChoice darf durch den abgelehnten Versuch nicht verschwinden");

        // Legitime Fortsetzung bleibt erlaubt.
        assert!(
            game.apply_drafting(&Action::ChooseDomeRotation(0)).is_ok(),
            "die Rotation selbst muss weiterhin angenommen werden"
        );

        // Teil 2, R5 (Vollaudit 2026-07-21): solange die Startkuppel-Platzierung
        // aussteht, darf apply_drafting KEINE Aktion durchlassen.
        let mut rng = StdRng::seed_from_u64(9);
        let mut game = Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        assert!(game.state.players.iter().any(|p| p.start_tile_pending));
        assert!(game.apply_drafting(&Action::Pass).is_err(), "Pass bei ausstehender Startkuppel");
    }

    #[test]
    fn draw_from_stack_returns_rest_in_chosen_order() {
        use crate::dome::build_dome_tile_pool;

        let mut rng = StdRng::seed_from_u64(5);
        let mut game = Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        let pool = build_dome_tile_pool();
        game.state.pending_stack_draw = vec![pool[0].clone(), pool[1].clone(), pool[2].clone()];
        game.state.dome_tile_pool.clear();

        let (sr, sc) = game.state.players[game.state.current_player]
            .dome_grid
            .empty_slots()[0];
        // Regelwerk-Zitat des Users: die zwei nicht gewaehlten Platten in
        // "beliebiger Reihenfolge" zurueck -- hier bewusst NICHT die
        // Ziehreihenfolge (waere [pool[1].tile_id, pool[2].tile_id]),
        // sondern umgekehrt.
        let mv = DrawFromStackMove {
            chosen_id: pool[0].tile_id,
            slot_row: sr,
            slot_col: sc,
            rotation: 0,
            return_order: vec![pool[2].tile_id, pool[1].tile_id],
        };
        assert!(validate_draw_from_stack(&game.state, &mv).is_none());
        execute_draw_from_stack(&mut game.state, &mv).expect("gueltiger Zug");

        assert_eq!(
            game.state.dome_tile_pool.iter().map(|t| t.tile_id).collect::<Vec<_>>(),
            vec![pool[2].tile_id, pool[1].tile_id],
            "Restplatten muessen exakt in der gewaehlten Reihenfolge unter dem Stapel liegen"
        );
    }

    /// Tabelle ungueltiger Eingaben (zusammengelegt aus
    /// draw_from_stack_rejects_incomplete_return_order,
    /// draw_from_stack_rejects_out_of_range_slot und
    /// start_placement_rejects_out_of_range_indices): jeder Fall muss ein
    /// Fehler sein, kein Panic.
    ///
    /// Fall 1: eine unvollstaendige `return_order` muss abgelehnt werden.
    /// Fall 2, A5 (`PREREG_code_cleanup_closeout.md` par.3 Punkt 4): ein Slot-Index
    /// ausserhalb 0..=2 muss ein FEHLER sein, kein Panic. Die Werte kommen
    /// ueber py.rs aus dem HTTP-Rumpf (`server.py` /api/move/dome_stack_choose);
    /// ein Panic im PyO3-Aufruf faengt dort kein `except Exception`.
    /// Fall 3, A5, zweite Stelle: `apply_start_placement` indexiert `players`,
    /// `dome_slots[row][col]` direkt mit den Werten aus `/api/move/start_tile`.
    /// Index 3 (und ein Spielerindex 2) muessen `Err` liefern, nicht panicken.
    #[test]
    fn invalid_stack_draw_and_start_placement_input_is_rejected_not_panicking() {
        use crate::dome::build_dome_tile_pool;

        // Fall 1: return_order fehlt eine der beiden Restplatten.
        {
            let mut rng = StdRng::seed_from_u64(6);
            let mut game = Game::start(names(), 0, vec![0, 1, 2], &mut rng);
            for p in game.state.players.iter_mut() {
                p.start_tile_pending = false;
            }
            let pool = build_dome_tile_pool();
            game.state.pending_stack_draw = vec![pool[0].clone(), pool[1].clone(), pool[2].clone()];
            game.state.dome_tile_pool.clear();

            let (sr, sc) = game.state.players[game.state.current_player]
                .dome_grid
                .empty_slots()[0];
            let mv = DrawFromStackMove {
                chosen_id: pool[0].tile_id,
                slot_row: sr,
                slot_col: sc,
                rotation: 0,
                return_order: vec![pool[1].tile_id],
            };
            assert!(validate_draw_from_stack(&game.state, &mv).is_some(), "Fall 1: unvollstaendige return_order");
        }

        // Fall 2: Slot ausserhalb des Rasters.
        let mut rng = StdRng::seed_from_u64(7);
        let mut game = Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        let pool = build_dome_tile_pool();
        game.state.pending_stack_draw = vec![pool[0].clone(), pool[1].clone()];
        game.state.dome_tile_pool.clear();

        for (sr, sc) in [(3usize, 0usize), (0, 3), (99, 99)] {
            let mv = DrawFromStackMove {
                chosen_id: pool[0].tile_id,
                slot_row: sr,
                slot_col: sc,
                rotation: 0,
                return_order: vec![pool[1].tile_id],
            };
            let msg = validate_draw_from_stack(&game.state, &mv)
                .unwrap_or_else(|| panic!("Slot ({sr},{sc}) muss abgelehnt werden"));
            assert!(msg.contains("Ungültiger Slot"), "{msg}");
        }
        // Gegenprobe: ein gueltiger Slot bleibt unveraendert erlaubt.
        let (sr, sc) = game.state.players[game.state.current_player]
            .dome_grid
            .empty_slots()[0];
        let ok = DrawFromStackMove {
            chosen_id: pool[0].tile_id,
            slot_row: sr,
            slot_col: sc,
            rotation: 0,
            return_order: vec![pool[1].tile_id],
        };
        assert!(validate_draw_from_stack(&game.state, &ok).is_none());

        // Fall 3: Start-Platzierung mit Index ausserhalb des Bereichs.
        let mut rng = StdRng::seed_from_u64(51);
        let mut game = Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        let tid = game.state.dome_display[0].tile_id;
        // Nicht-Startspieler (1) waere hier der legale Zug -- die
        // Bereichspruefung greift VORHER.
        for (pi, r, c) in [(1usize, 3usize, 0usize), (1, 0, 3), (2, 0, 0), (99, 99, 99)] {
            let err = apply_start_placement(&mut game.state, pi, tid, r, c, 0)
                .expect_err("Index ausserhalb des Bereichs muss Err liefern");
            assert!(
                err.contains("Ungültiger Slot") || err.contains("Ungültiger Spielerindex"),
                "{err}"
            );
        }
        // Gegenprobe: der legale Zug bleibt unveraendert moeglich.
        apply_start_placement(&mut game.state, 1, tid, 0, 0, 0).expect("gueltige Startplatzierung");
    }

    #[test]
    fn unplaceable_row_logs_row_and_color_at_tiling_start() {
        use crate::dome::build_dome_tile_pool;
        use crate::tile::TileColor::Rot;

        let mut rng = StdRng::seed_from_u64(9);
        let mut game = Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }

        // Musterreihe 0 (Kapazität 1) mit Rot voll, Dome-Reihe 0 komplett mit
        // Platten ohne offenen Rot-/Wild-Space belegt -- exakt das Fixture aus
        // round_end::tests::unplaceable_when_domerow_full_no_match.
        let p0 = &mut game.state.players[0];
        p0.pattern_lines[0].add_tiles(&[Rot]);
        let pool = build_dome_tile_pool();
        for sc in 0..3 {
            let mut t = pool[11].clone(); // [Tuerkis, Schwarz, Rot, Wild]
            t.tile_id = 200 + sc;
            p0.dome_grid.place_dome_tile(t, 0, sc).unwrap();
        }

        // Alles leeren, was check_drafting_complete() sonst noch als
        // "es gibt noch einen Zug" werten wuerde (Fabriken, Kuppel-Stapel,
        // Kuppel-Display, Startspieler-Marker auf der grossen Fabrik).
        for f in game.state.factories.iter_mut() {
            f.sun_tiles.clear();
            f.moon_stacks.clear();
            // Wie beim echten Leerwerden: Bonusplaettchen gilt als bereits
            // aufgedeckt/genommen, sonst haengt check_drafting_complete() an
            // "chips_available"/"factories_empty" fest.
            f.bonus_chip_revealed = true;
            f.bonus_chip = None;
        }
        game.state.large_factory.sun_tiles.clear();
        game.state.large_factory.moon_pool.clear();
        game.state.large_factory.has_first_player_marker = false;
        game.state.dome_tile_pool.clear();
        game.state.dome_display.clear();
        // Fixture simuliert "beide Spieler haben ihre 2 Kuppel-Tokens diese
        // Runde schon anderweitig verbraucht" -- sonst wuerde
        // check_drafting_complete() jetzt (korrekt) einen Kuppel-Deadlock
        // erkennen und abbrechen, statt die Runde zu beenden.
        for p in game.state.players.iter_mut() {
            p.player_tokens_used = 2;
            p.dome_tiles_placed_this_round = 2;
        }

        game.check_phase_transition();

        assert_eq!(game.state.phase, Phase::Tiling);
        assert!(
            game.state.log.iter().any(|l| l.contains("Musterreihe 1 (rot) nicht platzierbar")),
            "Log fehlt Reihe+Farbe-Hinweis: {:?}",
            game.state.log
        );
        assert!(game.state.players[0].pattern_lines[0].tiles.is_empty());
    }

    #[test]
    fn full_round_drafting_through_tiling_to_next_round() {
        let mut rng = StdRng::seed_from_u64(2024);
        let mut game = Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }

        // Drafting bis Tiling.
        let mut steps = 0;
        while game.state.phase == Phase::Drafting && steps < 500 {
            let actions = game.valid_drafting_actions();
            game.apply_drafting(&actions[0]).expect("valider Drafting-Zug");
            steps += 1;
        }
        assert_eq!(game.state.phase, Phase::Tiling);

        // Tiling: jeder Spieler legt alle möglichen Steine, dann EndTiling.
        let round_before = game.state.round_number;
        let mut tsteps = 0;
        while game.state.phase == Phase::Tiling && tsteps < 200 {
            let pi = game.state.current_player;
            let actions = game.valid_tiling_actions(pi);
            let mv = match actions.first() {
                Some(a) => TilingMove::Place(*a),
                None => TilingMove::EndTiling { player: pi },
            };
            game.apply_tiling(&mv, &mut rng).expect("valider Tiling-Zug");
            tsteps += 1;
        }
        assert!(tsteps < 200, "Tiling terminiert");
        // Runde 1 ist nicht das Spielende → neue Runde, Phase wieder Drafting.
        assert_eq!(game.state.phase, Phase::Drafting);
        assert_eq!(game.state.round_number, round_before + 1);
        // Tiling-Flags zurückgesetzt; volle Reihen abgeräumt.
        assert_eq!(game.state.tiling_done, [false, false]);
    }

    #[test]
    fn start_placement_order_and_effect() {
        let mut rng = StdRng::seed_from_u64(50);
        let mut game = Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        // first_player = 0 → Nicht-Startspieler (1) muss zuerst.
        let tid0 = game.state.dome_display[0].tile_id;
        // Startspieler zuerst → Fehler
        assert!(apply_start_placement(&mut game.state, 0, tid0, 0, 0, 0).is_err());
        // Nicht-Startspieler legt
        let tid = game.state.dome_display[0].tile_id;
        apply_start_placement(&mut game.state, 1, tid, 0, 0, 0).unwrap();
        assert!(!game.state.players[1].start_tile_pending);
        assert!(game.state.players[1].dome_grid.dome_slots[0][0].is_some());
        assert_eq!(game.state.dome_display.len(), 3); // nachgezogen
        // dann Startspieler
        let tid2 = game.state.dome_display[0].tile_id;
        apply_start_placement(&mut game.state, 0, tid2, 0, 0, 0).unwrap();
        assert!(!game.state.players[0].start_tile_pending);
    }

    /// Baustein B (zweistufiger Kuppel-Suchknoten): jeder Stufe-1-Kandidat
    /// (`generate_dome_moves`/`generate_draw_stack_moves`) MUSS mindestens
    /// eine legale Stufe-2-Rotation haben -- sonst würde Stufe 2 auf den
    /// Pass-Nothilfszweig zurückfallen und `pending_dome_choice` bliebe
    /// falsch hängen (siehe `drafting_actions`-Kommentar). Nicht optional:
    /// ohne diesen Test könnte eine künftige Regeländerung (z.B. eine
    /// rotationsabhängige Platzierungsregel) stillschweigend Sackgassen
    /// erzeugen.
    #[test]
    fn dome_slot_candidates_never_yield_a_dead_end_stage_two() {
        use rand::seq::IndexedRandom;

        let mut rng = StdRng::seed_from_u64(77);
        let mut game = Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        let mut checked_dome = 0;
        let mut checked_draw_stack = 0;
        let mut steps = 0;
        // Zufällig statt immer `actions[0]` waehlen -- sonst wuerde die
        // Auswahl (Stein-Zuege stehen zuerst in `drafting_actions`) einen
        // Stapel-Zug so gut wie nie tatsaechlich auslösen.
        while game.state.phase == Phase::Drafting && steps < 500 {
            for m in generate_dome_moves(&game.state) {
                assert!(
                    !dome_slot_rotation_candidates(&game.state, m.dome_tile_id, m.slot_row, m.slot_col)
                        .is_empty(),
                    "Kachel {} Slot ({},{}) hat keine legale Rotation",
                    m.dome_tile_id, m.slot_row, m.slot_col
                );
                checked_dome += 1;
            }
            for m in generate_draw_stack_moves(&game.state) {
                assert!(
                    !draw_stack_slot_rotation_candidates(
                        &game.state, m.chosen_id, m.slot_row, m.slot_col, &m.return_order
                    ).is_empty(),
                    "Kachel {} Slot ({},{}) hat keine legale Rotation",
                    m.chosen_id, m.slot_row, m.slot_col
                );
                checked_draw_stack += 1;
            }
            let actions = game.valid_drafting_actions();
            let action = actions.choose(&mut rng).unwrap().clone();
            game.apply_drafting(&action).expect("valider Zug");
            steps += 1;
        }
        assert!(checked_dome > 0, "Testvoraussetzung: mind. ein ChooseDomeSlot-Kandidat gesehen");
        assert!(checked_draw_stack > 0, "Testvoraussetzung: mind. ein ChooseDrawStackSlot-Kandidat gesehen");
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Kuppelstapel-Wissensstand ueber eine ganze Partie
// (PREREG_dome_stack_information_sets.md par.7 Variante A, 2026-09-10)
// ═══════════════════════════════════════════════════════════════════════════
#[cfg(test)]
mod dome_pool_knowledge_game_tests {
    use super::*;
    use crate::state::dome_pool_knowledge_is_consistent;
    use rand::rngs::StdRng;
    use rand::RngExt as _;
    use rand::SeedableRng;

    fn names() -> [String; NUM_PLAYERS] {
        ["P1".into(), "P2".into()]
    }

    /// (a) Ziehen und Rueckgabe halten die Invariante ueber ganze Partien:
    /// nach JEDER Aktion (Drafting wie Tiling wie Rundenwechsel) muss der
    /// Wissensstand konsistent sein UND die Blockstruktur muss zum Pool
    /// passen (Summe der Blocklaengen <= Poolgroesse). Zusaetzlich wird
    /// belegt, dass ueberhaupt Bloecke entstehen und wieder abgebaut werden --
    /// ein Test, der nur leere Bloecke sieht, prueft nichts.
    #[test]
    fn dome_pool_knowledge_stays_consistent_over_full_games() {
        let mut n_steps = 0usize;
        let mut n_blocks_created = 0usize;
        let mut max_known = 0usize;
        let mut saw_block_consumed = false;
        for seed in 1u64..=40 {
            let mut rng = StdRng::seed_from_u64(seed.wrapping_mul(97).wrapping_add(1));
            let first_player = (seed % 2) as usize;
            let mut game =
                Game::start(names(), first_player, crate::scoring::sample_valid_scoring_ids(3, &mut rng), &mut rng);
            for pi in [1 - first_player, first_player] {
                let (tile_id, r, c, rot) = crate::self_play::choose_start_placement(&game.state, pi).unwrap();
                crate::game::apply_start_placement(&mut game.state, pi, tile_id, r, c, rot).unwrap();
                assert!(dome_pool_knowledge_is_consistent(&game.state), "Startplatzierung seed={seed}");
            }
            let mut steps = 0u32;
            const MAX_STEPS: u32 = 4000;
            let mut prev_known: usize = 0;
            while game.state.round_number <= NUM_ROUNDS && steps < MAX_STEPS {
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
                n_steps += 1;
                assert!(
                    dome_pool_knowledge_is_consistent(&game.state),
                    "seed={seed} Schritt {steps}: Wissensstand inkonsistent (Bloecke {:?}, Pool {})",
                    game.state.dome_pool_known_blocks,
                    game.state.dome_tile_pool.len()
                );
                let known: usize = game.state.dome_pool_known_blocks.iter().map(|b| b.len).sum();
                if known > prev_known {
                    n_blocks_created += 1;
                }
                if known < prev_known {
                    saw_block_consumed = true;
                }
                max_known = max_known.max(known);
                prev_known = known;
            }
            assert!(steps < MAX_STEPS, "seed={seed}: MAX_STEPS erreicht");
        }
        assert!(n_steps > 500, "erwartet viele gepruefte Schritte, waren {n_steps}");
        assert!(n_blocks_created > 10, "erwartet, dass Rueckgabe-Bloecke entstehen, waren {n_blocks_created}");
        assert!(max_known > 0, "erwartet mindestens einen bekannten Block");
        assert!(
            saw_block_consumed,
            "erwartet, dass ein bekannter Block irgendwann von oben aufgebraucht wird (Rundenauffuellung/Ziehung)"
        );
    }

    /// Die Rueckgabe selbst: EIN Block je Rueckgabe, `len` = Zahl der
    /// zurueckgelegten Platten, `returner` = ziehender Spieler, und der Block
    /// beschreibt tatsaechlich das untere Ende des Pools.
    #[test]
    fn return_creates_one_block_with_the_returned_tiles_at_the_bottom() {
        let mut rng = StdRng::seed_from_u64(4);
        let mut game = Game::start(names(), 0, crate::scoring::sample_valid_scoring_ids(3, &mut rng), &mut rng);
        for pi in [1, 0] {
            let (tile_id, r, c, rot) = crate::self_play::choose_start_placement(&game.state, pi).unwrap();
            crate::game::apply_start_placement(&mut game.state, pi, tile_id, r, c, rot).unwrap();
        }
        let pi = game.state.current_player;
        // Drei Platten ziehen -> zwei gehen zurueck.
        for _ in 0..3 {
            crate::game::execute_draw_stack_peek(&mut game.state).unwrap();
        }
        assert!(game.state.dome_pool_known_blocks.is_empty(), "vor der Rueckgabe ist nichts bekannt");
        let drawn: Vec<usize> = game.state.pending_stack_draw.iter().map(|t| t.tile_id).collect();
        let mut free = None;
        'slots: for r in 0..3 {
            for c in 0..3 {
                if game.state.players[pi].dome_grid.dome_slots[r][c].is_none() {
                    free = Some((r, c));
                    break 'slots;
                }
            }
        }
        let free = free.expect("freier Kuppel-Slot");
        let m = DrawFromStackMove {
            chosen_id: drawn[0],
            slot_row: free.0,
            slot_col: free.1,
            rotation: 0,
            return_order: vec![drawn[2], drawn[1]], // bewusst NICHT die Ziehreihenfolge
        };
        crate::game::execute_draw_from_stack(&mut game.state, &m).unwrap();

        assert_eq!(game.state.dome_pool_known_blocks.len(), 1);
        assert_eq!(game.state.dome_pool_known_blocks[0].len, 2);
        assert_eq!(game.state.dome_pool_known_blocks[0].returner, pi);
        let n = game.state.dome_tile_pool.len();
        let bottom: Vec<usize> = game.state.dome_tile_pool[n - 2..].iter().map(|t| t.tile_id).collect();
        assert_eq!(bottom, vec![drawn[2], drawn[1]], "der Block liegt in der gewaehlten Reihenfolge unten");
        assert!(dome_pool_knowledge_is_consistent(&game.state));
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Klasse W: Wuerfel-Pin (PREREG_asymmetric_selfplay.md par.2, Bauplan 4.1,
// Tests 8.1 Nr. 1-5, 10, 11, 17a, 18)
// ═══════════════════════════════════════════════════════════════════════════
#[cfg(test)]
mod dome_dice_pin_tests {
    use super::*;
    use crate::moves::{DomeDicePin, DomeDiceSource};
    use crate::state::{dome_pool_knowledge_is_consistent, KnownPoolBlock};
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn names() -> [String; NUM_PLAYERS] {
        ["P1".into(), "P2".into()]
    }

    /// Frische Partie, Startkuppeln als gesetzt markiert (Raster leer, 9 Plaetze).
    fn started_game(seed: u64) -> Game {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        game
    }

    fn display_pin(game: &Game, tile_id: usize, rotation: u32) -> DomeDicePin {
        DomeDicePin {
            player: game.state.current_player,
            source: DomeDiceSource::Display { tile_id },
            rotation,
            return_first: None,
            return_order: None,
        }
    }

    fn peek_n(game: &mut Game, n: usize) {
        game.state.players[game.state.current_player].score = 0;
        for _ in 0..n {
            game.apply_drafting(&Action::DrawStackPeek).expect("Peek");
        }
    }

    fn snapshot(state: &GameState) -> serde_json::Value {
        crate::serialize::state_to_json_exact(state, false)
    }

    /// Test 1 (E13/4.1) und Test 2 (E13), zusammengelegt aus
    /// dome_dice_pin_display_offers_only_pinned_tile_slots und
    /// dome_dice_pin_stack_offers_only_chosen_tile_and_no_peek: der Pin filtert
    /// die Kandidaten. Fall 1 Auslage-Pin -> nur Plaetze der gewuerfelten Platte;
    /// Fall 2 Stapel-Pin -> nur die gewuerfelte gezogene Platte, kein Peek.
    #[test]
    fn dome_dice_pin_offers_only_pinned_tile_candidates() {
        // Fall 1: Auslage-Pin.
        let mut game = started_game(21);
        let tile_id = game.state.dome_display[1].tile_id;
        game.state.dome_dice_pin = Some(display_pin(&game, tile_id, 90));
        let actions = drafting_actions(&game.state);
        assert_eq!(actions.len(), 9, "leeres Raster: neun Plaetze, eine Platte");
        assert!(actions.iter().all(|a| matches!(a, Action::ChooseDomeSlot(m) if m.dome_tile_id == tile_id)));
        // Ohne Pin: drei Platten mal neun Plaetze plus Stein-/Chip-/Peek-Aktionen.
        game.state.dome_dice_pin = None;
        assert!(drafting_actions(&game.state).len() > 27);

        // Fall 2: Stapel-Pin.
        let mut game = started_game(22);
        peek_n(&mut game, 3);
        let chosen_id = game.state.pending_stack_draw[2].tile_id;
        assert!(drafting_actions(&game.state).contains(&Action::DrawStackPeek), "ohne Pin ist Weiterziehen legal");
        game.state.dome_dice_pin = Some(DomeDicePin {
            player: game.state.current_player,
            source: DomeDiceSource::Stack { chosen_id },
            rotation: 180,
            return_first: None,
            return_order: None,
        });
        let actions = drafting_actions(&game.state);
        assert_eq!(actions.len(), 9);
        assert!(!actions.contains(&Action::DrawStackPeek), "der Pin entfernt das Weiterziehen (E13)");
        assert!(actions.iter().all(|a| matches!(a, Action::ChooseDrawStackSlot(m) if m.chosen_id == chosen_id)));
    }

    /// Knotentor aus: der Pin traegt die volle Rueckgabe-Reihenfolge, und die
    /// Kandidaten tragen genau sie (die Suche bewertet, was tatsaechlich kommt).
    #[test]
    fn dome_dice_pin_stack_carries_pinned_return_order_without_the_gate() {
        let mut game = started_game(23);
        assert!(!game.state.extended_action_nodes[0]);
        peek_n(&mut game, 4);
        let ids: Vec<usize> = game.state.pending_stack_draw.iter().map(|t| t.tile_id).collect();
        let order = vec![ids[2], ids[0], ids[1]];
        game.state.dome_dice_pin = Some(DomeDicePin {
            player: game.state.current_player,
            source: DomeDiceSource::Stack { chosen_id: ids[3] },
            rotation: 0,
            return_first: None,
            return_order: Some(order.clone()),
        });
        let actions = drafting_actions(&game.state);
        assert!(!actions.is_empty());
        for a in &actions {
            match a {
                Action::ChooseDrawStackSlot(m) => assert_eq!(m.return_order, order),
                other => panic!("unerwartet: {other:?}"),
            }
        }
        game.apply_drafting(&actions[0]).expect("gepinnter Kandidat ist legal");
        game.apply_drafting(&Action::ChooseDomeRotation(0)).expect("Rotation");
        let n = game.state.dome_tile_pool.len();
        let bottom: Vec<usize> = game.state.dome_tile_pool[n - 3..].iter().map(|t| t.tile_id).collect();
        assert_eq!(bottom, order, "die gepinnte Reihenfolge liegt unten");
    }

    /// Test 3: Rotation festgenagelt; die Anwendung loescht den Pin und wechselt
    /// den Spieler.
    #[test]
    fn dome_dice_pin_rotation_offers_single_rotation_and_clears_on_apply() {
        let mut game = started_game(24);
        let mover = game.state.current_player;
        let tile_id = game.state.dome_display[0].tile_id;
        game.state.dome_dice_pin = Some(display_pin(&game, tile_id, 270));
        let slot = drafting_actions(&game.state)[4].clone();
        let Action::ChooseDomeSlot(m) = slot.clone() else { panic!("Slot erwartet") };
        game.apply_drafting(&slot).unwrap();
        assert_eq!(drafting_actions(&game.state), vec![Action::ChooseDomeRotation(270)]);
        assert!(game.apply_drafting(&Action::ChooseDomeRotation(0)).is_err(), "andere Rotation abgelehnt");
        game.apply_drafting(&Action::ChooseDomeRotation(270)).unwrap();
        assert!(game.state.dome_dice_pin.is_none(), "Pin erlischt mit dem Zug (E14)");
        assert_eq!(game.state.current_player, 1 - mover, "switch_player erst nach der Rotation");
        assert!(game.state.players[mover].dome_grid.dome_slots[m.slot_row][m.slot_col].is_some());
    }

    /// Test 4: vorab gewuerfelter Rueckgabekopf -> genau eine Position; ohne
    /// Kopf bleibt der Knoten frei.
    #[test]
    fn dome_dice_pin_return_first_offers_single_position() {
        let cases: [(Option<usize>, Vec<Action>); 2] = [
            (Some(2), vec![Action::ChooseReturnFirst(2)]),
            (None, (0..3).map(Action::ChooseReturnFirst).collect()),
        ];
        for (head, want) in cases {
            let mut game = started_game(25);
            game.state.extended_action_nodes = [true, true];
            peek_n(&mut game, 4);
            let chosen_id = game.state.pending_stack_draw[3].tile_id;
            game.state.dome_dice_pin = Some(DomeDicePin {
                player: game.state.current_player,
                source: DomeDiceSource::Stack { chosen_id },
                rotation: 90,
                return_first: head,
                return_order: None,
            });
            let slot = drafting_actions(&game.state)[0].clone();
            game.apply_drafting(&slot).unwrap();
            assert!(game.state.pending_return_order.is_some(), "Knoten offen (3 Restplatten)");
            assert_eq!(drafting_actions(&game.state), want);
            if head.is_some() {
                assert!(game.apply_drafting(&Action::ChooseReturnFirst(0)).is_err());
            }
            game.apply_drafting(&want[want.len() - 1]).unwrap();
            assert_eq!(drafting_actions(&game.state), vec![Action::ChooseDomeRotation(90)]);
        }
    }

    /// Test 5: alles ausserhalb des Pins wird abgelehnt, der Zustand bleibt
    /// byte-gleich.
    #[test]
    fn apply_drafting_rejects_actions_outside_the_pin_and_leaves_state_unchanged() {
        let mut game = started_game(26);
        let pinned = game.state.dome_display[0].tile_id;
        let other = game.state.dome_display[1].tile_id;
        let unpinned = drafting_actions_unpinned(&game.state);
        game.state.dome_dice_pin = Some(display_pin(&game, pinned, 0));
        let before = snapshot(&game.state);
        let mut rejected = 0;
        for a in &unpinned {
            if matches!(a, Action::ChooseDomeSlot(m) if m.dome_tile_id == pinned) {
                continue;
            }
            assert!(game.apply_drafting(a).is_err(), "muss abgelehnt werden: {a:?}");
            assert_eq!(snapshot(&game.state), before, "Zustand nach Ablehnung von {a:?} veraendert");
            rejected += 1;
        }
        assert!(unpinned.iter().any(|a| matches!(a, Action::ChooseDomeSlot(m) if m.dome_tile_id == other)));
        assert!(unpinned.contains(&Action::DrawStackPeek));
        assert!(rejected > 20, "Testaufbau: viele verbotene Aktionen geprueft, waren {rejected}");

        // Stapel-Pin: Weiterziehen und andere gezogene Platten sind verboten.
        let mut game = started_game(27);
        peek_n(&mut game, 2);
        let ids: Vec<usize> = game.state.pending_stack_draw.iter().map(|t| t.tile_id).collect();
        game.state.dome_dice_pin = Some(DomeDicePin {
            player: game.state.current_player,
            source: DomeDiceSource::Stack { chosen_id: ids[1] },
            rotation: 0,
            return_first: None,
            return_order: None,
        });
        let before = snapshot(&game.state);
        assert!(game.apply_drafting(&Action::DrawStackPeek).is_err());
        let wrong = generate_draw_stack_moves(&game.state).into_iter().find(|m| m.chosen_id == ids[0]).unwrap();
        assert!(game.apply_drafting(&Action::ChooseDrawStackSlot(wrong)).is_err());
        assert_eq!(snapshot(&game.state), before);
    }

    /// E14: ein Pin des ANDEREN Spielers filtert nichts, und der Rundenwechsel
    /// loescht jeden Pin.
    #[test]
    fn dome_dice_pin_of_the_other_player_is_inert_and_round_change_clears_it() {
        let mut game = started_game(28);
        let tile_id = game.state.dome_display[0].tile_id;
        let mut pin = display_pin(&game, tile_id, 0);
        pin.player = 1 - game.state.current_player;
        let unpinned = drafting_actions_unpinned(&game.state);
        game.state.dome_dice_pin = Some(pin);
        assert_eq!(drafting_actions(&game.state), unpinned);
        let mut rng = StdRng::seed_from_u64(1);
        crate::state::setup_new_round(&mut game.state, &mut rng);
        assert!(game.state.dome_dice_pin.is_none());
    }

    /// Test 17 (Teil a): ohne Pin ist `drafting_actions` exakt der Bestand,
    /// ueber viele Zustaende ganzer Zufallspartien.
    #[test]
    fn drafting_actions_without_pin_equal_the_unpinned_list() {
        use rand::seq::IndexedRandom;
        let mut checked = 0usize;
        for seed in 1u64..=8 {
            let mut rng = StdRng::seed_from_u64(seed);
            let first = (seed % 2) as usize;
            let mut game =
                Game::start(names(), first, crate::scoring::sample_valid_scoring_ids(3, &mut rng), &mut rng);
            for pi in [1 - first, first] {
                let (t, r, c, rot) = crate::self_play::choose_start_placement(&game.state, pi).unwrap();
                apply_start_placement(&mut game.state, pi, t, r, c, rot).unwrap();
            }
            for _ in 0..300 {
                if game.state.phase != Phase::Drafting {
                    break;
                }
                let a = drafting_actions(&game.state);
                assert_eq!(a, drafting_actions_unpinned(&game.state));
                checked += 1;
                let pick = a.choose(&mut rng).unwrap().clone();
                game.apply_drafting(&pick).unwrap();
            }
        }
        assert!(checked > 100, "Testaufbau: {checked} Zustaende");
    }

    /// Test 18 (E14): der Pin steht nie in `state_to_json` (Records, Netz-
    /// Eingabe); im exakten JSON nur, wenn gesetzt, und dort rundlaufend.
    #[test]
    fn pin_never_serialized_in_records() {
        let mut game = started_game(29);
        let exact = snapshot(&game.state);
        assert!(exact.get("dome_dice_pin_exact").is_none(), "ohne Pin kein neuer Schluessel");
        peek_n(&mut game, 1);
        let chosen_id = game.state.pending_stack_draw[0].tile_id;
        game.state.dome_dice_pin = Some(DomeDicePin {
            player: game.state.current_player,
            source: DomeDiceSource::Stack { chosen_id },
            rotation: 90,
            return_first: Some(1),
            return_order: Some(vec![3, 4]),
        });
        let with_pin = crate::serialize::state_to_json(&game.state, true);
        let exact = snapshot(&game.state);
        assert!(exact.get("dome_dice_pin_exact").is_some());
        let back = crate::serialize::json_to_state_exact(&exact).expect("rundlaufend");
        assert_eq!(back.dome_dice_pin, game.state.dome_dice_pin);
        game.state.dome_dice_pin = None;
        assert_eq!(with_pin, crate::serialize::state_to_json(&game.state, true), "Record-Zustand unabhaengig vom Pin");
        let back = crate::serialize::json_to_state_exact(&snapshot(&game.state)).expect("rundlaufend");
        assert!(back.dome_dice_pin.is_none());
    }

    /// Hilfsaufbau fuer Tests 10/11: Spieler 0 zieht den GANZEN Stapel (13 nach
    /// den Startsetzungen) und legt 12 Platten als einen Block zurueck -- das
    /// Beispiel des Nutzers (Bauplan 3.2), ohne Suche.
    fn whole_stack_drawn_by_player_zero(seed: u64) -> (Game, Vec<usize>) {
        // Startspieler 0 zieht nach den beiden Startsetzungen als Erster.
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = Game::start(names(), 0, crate::scoring::sample_valid_scoring_ids(3, &mut rng), &mut rng);
        for pi in [1, 0] {
            let (t, r, c, rot) = crate::self_play::choose_start_placement(&game.state, pi).unwrap();
            apply_start_placement(&mut game.state, pi, t, r, c, rot).unwrap();
        }
        assert_eq!(game.state.current_player, 0);
        assert_eq!(game.state.dome_tile_pool.len(), 13, "Stapel R1 = 13 (Bauplan Abschnitt 2)");
        for _ in 0..13 {
            game.apply_drafting(&Action::DrawStackPeek).unwrap();
        }
        let drawn: Vec<usize> = game.state.pending_stack_draw.iter().map(|t| t.tile_id).collect();
        let (r, c) = game.state.players[0].dome_grid.empty_slots()[0];
        let m = DrawFromStackMove {
            chosen_id: drawn[12],
            slot_row: r,
            slot_col: c,
            rotation: 0,
            return_order: drawn[..12].to_vec(),
        };
        game.apply_drafting(&Action::ChooseDrawStackSlot(m)).unwrap();
        game.apply_drafting(&Action::ChooseDomeRotation(0)).unwrap();
        assert_eq!(game.state.dome_pool_known_blocks, vec![KnownPoolBlock { len: 12, returner: 0 }]);
        assert_eq!(game.state.dome_pool_unknown_prefix_len(), 0);
        (game, drawn[..12].to_vec())
    }

    /// Test 10 (E2/E15): der Block der Wuerfel-Seite bleibt in IHRER
    /// Determinisierung stehen, die des Gegners permutiert ihn nur in sich.
    #[test]
    fn opponent_determinization_permutes_dice_block_in_itself() {
        let (game, returned) = whole_stack_drawn_by_player_zero(31);
        let mut moved = false;
        for s in 0u64..20 {
            let mut own = game.state.clone();
            crate::state::determinize_dome_pool(&mut own, Some(0), &mut StdRng::seed_from_u64(s));
            let own_ids: Vec<usize> = own.dome_tile_pool.iter().map(|t| t.tile_id).collect();
            assert_eq!(own_ids, returned, "eigener Block: Reihenfolge bekannt, unveraendert");
            let mut opp = game.state.clone();
            crate::state::determinize_dome_pool(&mut opp, Some(1), &mut StdRng::seed_from_u64(s));
            let mut a: Vec<usize> = opp.dome_tile_pool.iter().map(|t| t.tile_id).collect();
            if a != returned {
                moved = true;
            }
            assert_eq!(
                opp.dome_tile_pool[0].is_special_type(),
                game.state.dome_tile_pool[0].is_special_type(),
                "Typ der obersten Platte ist oeffentlich"
            );
            a.sort_unstable();
            let mut b = returned.clone();
            b.sort_unstable();
            assert_eq!(a, b, "Multimenge gleich");
        }
        assert!(moved, "der Gegner kennt die Reihenfolge nicht: mindestens eine Permutation weicht ab");
    }

    /// Test 11 (E5): die Rundenvorbereitung fuellt die Auslage mit den obersten
    /// drei Platten des Wuerfel-Blocks; der Block schrumpft von 12 auf 9.
    #[test]
    fn round_refill_takes_top_of_dice_block() {
        let (mut game, returned) = whole_stack_drawn_by_player_zero(32);
        game.state.dome_display.clear();
        let mut rng = StdRng::seed_from_u64(5);
        game.next_round(&mut rng);
        let shown: Vec<usize> = game.state.dome_display.iter().map(|t| t.tile_id).collect();
        assert_eq!(shown, returned[..3].to_vec());
        assert_eq!(game.state.dome_pool_known_blocks, vec![KnownPoolBlock { len: 9, returner: 0 }]);
        assert!(dome_pool_knowledge_is_consistent(&game.state));
    }
}
