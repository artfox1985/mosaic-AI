//! Zugausführung (Drafting) — Port von engine/execution.py.
//!
//! Setzt voraus, dass der Move bereits validiert wurde. Loggt jeden Zug
//! ausführlich (wie die Python-Engine) — der Spiel-Log wird zum Debuggen
//! gebraucht (Steinzüge, Mond-Stapel, Chip-Aufdeckungen, Marker, Strafleiste).

use crate::factory::Factory;
use crate::moves::{Move, TakeSource};
use crate::state::GameState;
use crate::tile::TileColor;

pub fn execute_move(state: &mut GameState, m: &Move) {
    execute_move_with_moon(state, m, None)
}

/// Weg A (`PREREG_moon_stack_order.md` par.12.2 Punkt 1): wie
/// [`execute_move`], aber die Reststeine eines Sonnenzugs aus einer KLEINEN
/// Fabrik wandern NICHT auf den Mondstapel -- sie landen in `defer_moon` und
/// warten dort auf die Reihenfolge-Entscheidung
/// (`Action::ChooseMoonTop`/[`finish_moon_placement`]).
///
/// Warum das so und nicht per Nachbearbeitung: `Factory::place_on_moon` legt
/// EINEN Stapel ab (factory.rs:62-67), und `reveal_chip_if_empty` (unten)
/// haengt an `is_fully_empty()` -- laege der Rest schon ab, waere die
/// Reihenfolge nicht mehr aenderbar; laege er NICHT ab und wuerde trotzdem
/// geprueft, deckte die Fabrik ihr Bonusplaettchen zu frueh auf. Beides
/// verhindert dieser Weg: bei aktivem `defer_moon` bleibt die Chip-Pruefung
/// ebenfalls aus und wird in `finish_moon_placement` nachgeholt.
///
/// Die Rueckgabe bleibt `()`; ob etwas zurueckgehalten wurde, sieht der
/// Aufrufer an `defer_moon`.
pub fn execute_move_with_moon(
    state: &mut GameState,
    m: &Move,
    defer_moon: Option<&mut Vec<TileColor>>,
) {
    if m.is_global_moon_take() {
        execute_moon_take(state, m.take.color, m.place.row_index);
        return;
    }

    let (taken, got_marker, pending) = execute_take_with_moon(state, m, defer_moon);
    if got_marker {
        apply_first_player_marker(state);
    }

    // Aktions-Log VOR dem Place — danach Füllstand in denselben Eintrag patchen,
    // damit etwaige Strafleisten-Warnungen aus execute_place danach erscheinen.
    let pi = state.current_player;
    let name = state.players[pi].name.clone();
    let dest = dest_label(m.place.row_index);
    let src = src_label(m);
    // FEHLERKORREKTUR 2026-08-18 (Nutzer-Befund): das Emoji war hier HART auf
    // Sonne gesetzt, obwohl `execute_take` auch Mond-Quellen behandelt
    // (`SmallFactoryMoon` mit gesetzter factory_id, `LargeFactoryMoon`). Nur
    // Aktion C (globaler Mond-Zug, factory_id = None) laeuft ueber
    // `execute_moon_take` und bekam 🌙.
    //
    // BEGRIFF, praezisiert nach Nutzer-Hinweis: eine "Mond-Entnahme aus EINER
    // Fabrik" gibt es als REGEL nicht. Der Mondbereich ist EIN Pool -- die
    // obersten Fliesen der Mondstapel ALLER kleinen Fabriken plus ALLE Fliesen
    // der Mondseite der grossen Fabrik (`engine_manual.md:100-102`), und Aktion
    // C nimmt daraus alles der gewaehlten Farbe. Die beiden Quellen hier sind
    // also TEIL-Entnahmen, die das Regelwerk nicht vorsieht. Sie werden nie
    // GENERIERT (`validation.rs` erzeugt nur die globale Form). Seit K11
    // (2026-12-01, `validation::partial_moon_take_error`) lehnt der Validator
    // sie ab, sobald sie weniger nehmen als Aktion C; zulaessig bleiben nur
    // Teilzuege, die sich mit Aktion C decken (Alt-Log unten).
    // Geprueft am Anlassfall `game_20260818_200516_seed585858` Runde 1: dort lag
    // auf keinem kleinen Stapel tuerkis oben (F2 schwarz, F3 blau, F4 blau), der
    // GF-Zug war also deckungsgleich mit Aktion C -- keine Regelverletzung.
    // WARUM ES NIE AUFFIEL: `validation.rs:214` erzeugt Mond-Zuege NUR als
    // Aktion C (`factory_id: None`); `LargeFactoryMoon` wird nie GENERIERT, vom
    // Validator (`validate_large_moon`) aber AKZEPTIERT. In Self-Play und Arena
    // spielt nur der Generator -- der Fall tritt also ausschliesslich in
    // MENSCHENPARTIEN ueber die API auf.
    // Folge im Bestand: in `game_20260818_200516_seed585858` steht Runde 1 Zeile
    // 21 (Mensch nimmt 4x tuerkis aus dem GF-Mondpool per LargeFactoryMoon) mit
    // Sonne, Runde 2 Zeile 80 (dieselbe Absicht als Aktion C) mit Mond. Der
    // Replay in `tools/analyze_game_log.py` leitete daraus den Aktionstyp ab,
    // fand LargeFactoryMoon nicht in der Generator-Liste und griff zur globalen
    // Mond-Entnahme -- also zu einer ANDEREN Aktion.
    let phase_emoji = match m.take.source {
        crate::moves::TakeSource::SmallFactoryMoon | crate::moves::TakeSource::LargeFactoryMoon => "🌙",
        _ => "☀️ ",
    };
    state.log_event(format!(
        "{phase_emoji} {name}: {}× {} von {} → {}",
        taken.len(),
        m.take.color.value(),
        src,
        dest
    ));
    let idx = state.log.len() - 1;

    let overflow = execute_place(state, &taken, m.place.row_index);

    if m.place.row_index >= 0 {
        let row = &state.players[pi].pattern_lines[m.place.row_index as usize];
        let fill = format!(" [{}/{}]", row.tiles.len(), row.capacity());
        state.log[idx].push_str(&fill);
        if overflow > 0 {
            state.log[idx].push_str(&format!(" (+{overflow} Strafleiste)"));
        }
    }

    for line in pending {
        state.log_event(line);
    }
}

/// Weg A, Abschluss: legt die (vom Knoten geordneten) Reststeine auf den
/// Mondstapel von `factory_id` und schreibt GENAU die Logzeilen, die
/// `execute_take_with_moon` ohne Zurueckhaltung geschrieben haette -- erst die
/// Mond-Stapel-Zeile, dann die Chip-Aufdeckung.
///
/// Damit bleibt der Log-Block eines Sonnenzugs Zeile fuer Zeile derselbe wie
/// im Bestand (Aktionszeile, Strafleisten-/Turm-Warnungen aus `execute_place`,
/// dann Mond-Stapel) -- Voraussetzung dafuer, dass `tools/analyze_game_log.py`
/// solche Partien weiter ohne Sonderweg nachspielt.
///
/// `ordered` ist bottom-up (Index 0 unten), wie `place_on_moon` es erwartet.
pub fn finish_moon_placement(state: &mut GameState, factory_id: usize, ordered: Vec<TileColor>) {
    let fidx = find_factory_idx(state, factory_id);
    if !ordered.is_empty() {
        state.factories[fidx].place_on_moon(ordered);
        let line = format!(
            "🌙 F{factory_id} Mond-Stapel: {}",
            format_moon_stacks(&state.factories[fidx])
        );
        state.log_event(line);
    }
    if reveal_chip_if_empty(state, fidx) {
        state.log_event(format!("🎴 F{factory_id}: Bonusplättchen aufgedeckt!"));
    }
}

fn find_factory_idx(state: &GameState, factory_id: usize) -> usize {
    state
        .factories
        .iter()
        .position(|f| f.factory_id == factory_id)
        .expect("Fabrik nicht gefunden")
}

/// Deckt das Bonusplättchen auf, falls die Fabrik jetzt komplett leer ist.
/// Gibt true zurück, wenn gerade aufgedeckt wurde.
fn reveal_chip_if_empty(state: &mut GameState, fidx: usize) -> bool {
    let f = &mut state.factories[fidx];
    if f.is_fully_empty() && f.bonus_chip.is_some() && !f.bonus_chip_revealed {
        f.bonus_chip_revealed = true;
        return true;
    }
    false
}

/// Formatiert alle Mondstapel einer Fabrik als lesbaren String ([unten → oben]).
fn format_moon_stacks(f: &Factory) -> String {
    if f.moon_stacks.is_empty() {
        return "leer".into();
    }
    let stacks: Vec<String> = f
        .moon_stacks
        .iter()
        .map(|stack| match stack.last() {
            None => "(?)".into(),
            Some(top) if stack.len() > 1 => {
                let rest: Vec<&str> = stack[..stack.len() - 1].iter().map(|c| c.value()).collect();
                format!("({}→{})", rest.join(", "), top.value())
            }
            Some(top) => format!("({})", top.value()),
        })
        .collect();
    stacks.join(" | ")
}

fn dest_label(row_index: i32) -> String {
    if row_index >= 0 {
        format!("Reihe {}", row_index + 1)
    } else {
        "Strafleiste".into()
    }
}

fn src_label(m: &Move) -> String {
    match m.take.factory_id {
        Some(id) => format!("F{id}"),
        None => "GF".into(),
    }
}

/// Führt den Take-Teil aus. Gibt (genommene Steine, Marker, ausstehende Logs)
/// zurück — die Logs (Mond-Stapel, Chip-Aufdeckung) werden nach dem Aktions-Log
/// geschrieben.
fn execute_take_with_moon(
    state: &mut GameState,
    m: &Move,
    defer_moon: Option<&mut Vec<TileColor>>,
) -> (Vec<TileColor>, bool, Vec<String>) {
    let mut pending: Vec<String> = Vec::new();
    match m.take.source {
        TakeSource::SmallFactorySun => {
            let fid = m.take.factory_id.expect("small sun braucht factory_id");
            let fidx = find_factory_idx(state, fid);
            let (taken, remaining) = state.factories[fidx]
                .take_from_sun(m.take.color)
                .expect("validierter Zug");
            if let Some(hold) = defer_moon {
                // Weg A: der Rest bleibt "in der Hand" -- keine Ablage, keine
                // Mond-Stapel-Zeile, KEINE Chip-Pruefung (die Fabrik ist noch
                // nicht fertig). Beides holt `finish_moon_placement` nach, in
                // derselben Reihenfolge wie hier.
                hold.extend(remaining);
                return (taken, false, pending);
            }
            if !remaining.is_empty() {
                state.factories[fidx].place_on_moon(m.take.moon_order.clone());
                pending.push(format!(
                    "🌙 F{fid} Mond-Stapel: {}",
                    format_moon_stacks(&state.factories[fidx])
                ));
            }
            if reveal_chip_if_empty(state, fidx) {
                pending.push(format!("🎴 F{fid}: Bonusplättchen aufgedeckt!"));
            }
            (taken, false, pending)
        }
        TakeSource::SmallFactoryMoon => {
            let fid = m.take.factory_id.expect("small moon braucht factory_id");
            let fidx = find_factory_idx(state, fid);
            let taken = state.factories[fidx]
                .take_from_moon(m.take.color)
                .expect("validierter Zug");
            pending.push(format!(
                "🌙 F{fid} Mond-Stapel nach Entnahme: {}",
                format_moon_stacks(&state.factories[fidx])
            ));
            if reveal_chip_if_empty(state, fidx) {
                pending.push(format!("🎴 F{fid}: Bonusplättchen aufgedeckt!"));
            }
            (taken, false, pending)
        }
        TakeSource::LargeFactorySun => {
            let (taken, remaining, marker) = state
                .large_factory
                .take_from_sun(m.take.color)
                .expect("validierter Zug");
            if !remaining.is_empty() {
                state.large_factory.add_to_moon(&remaining);
            }
            (taken, marker, pending)
        }
        TakeSource::LargeFactoryMoon => {
            let (taken, marker) = state
                .large_factory
                .take_from_moon(m.take.color)
                .expect("validierter Zug");
            (taken, marker, pending)
        }
    }
}

/// Aktion C: nimmt alle obersten Fliesen der Farbe vom Mondbereich ALLER
/// Manufakturen (klein + groß) gleichzeitig.
fn execute_moon_take(state: &mut GameState, color: TileColor, row_index: i32) {
    let mut taken: Vec<TileColor> = Vec::new();
    let mut sources: Vec<(String, usize)> = Vec::new();
    let mut pending: Vec<String> = Vec::new();

    let n_factories = state.factories.len();
    for fidx in 0..n_factories {
        if state.factories[fidx].moon_top_colors().contains(&color) {
            if let Ok(tiles) = state.factories[fidx].take_from_moon(color) {
                let c = tiles.len();
                taken.extend(tiles);
                if c > 0 {
                    sources.push((format!("F{}", state.factories[fidx].factory_id), c));
                }
            }
            pending.push(format!(
                "🌙 F{} Mond-Stapel: {}",
                state.factories[fidx].factory_id,
                format_moon_stacks(&state.factories[fidx])
            ));
            if reveal_chip_if_empty(state, fidx) {
                pending.push(format!(
                    "🎴 F{}: Bonusplättchen aufgedeckt!",
                    state.factories[fidx].factory_id
                ));
            }
        }
    }

    let mut got_marker = false;
    if state.large_factory.moon_colors().contains(&color) {
        if let Ok((tiles, marker)) = state.large_factory.take_from_moon(color) {
            let c = tiles.len();
            taken.extend(tiles);
            got_marker = marker;
            if c > 0 {
                sources.push(("GF".into(), c));
            }
            let pool = &state.large_factory.moon_pool;
            let pool_display = if pool.is_empty() {
                "leer".into()
            } else {
                format!("({})", pool.iter().map(|c| c.value()).collect::<Vec<_>>().join(", "))
            };
            pending.push(format!("🌙 GF Moon-Pool: {pool_display}"));
        }
    }

    assert!(!taken.is_empty(), "Aktion C ohne Mond-Fliesen (validiert?)");

    if got_marker {
        apply_first_player_marker(state);
    }

    let pi = state.current_player;
    let name = state.players[pi].name.clone();
    let dest = dest_label(row_index);
    let src_detail = sources.iter().map(|(_, c)| c.to_string()).collect::<Vec<_>>().join("+");
    let src_labels = sources.iter().map(|(l, _)| l.clone()).collect::<Vec<_>>().join(", ");
    state.log_event(format!(
        "🌙 {name}: {} ({src_detail})× {} von {src_labels} → {dest}",
        taken.len(),
        color.value()
    ));
    let idx = state.log.len() - 1;

    let overflow = execute_place(state, &taken, row_index);

    if row_index >= 0 {
        let row = &state.players[pi].pattern_lines[row_index as usize];
        state.log[idx].push_str(&format!(" [{}/{}]", row.tiles.len(), row.capacity()));
        if overflow > 0 {
            state.log[idx].push_str(&format!(" (+{overflow} Strafleiste)"));
        }
    }

    for line in pending {
        state.log_event(line);
    }
}

fn apply_first_player_marker(state: &mut GameState) {
    let pi = state.current_player;
    state.players[pi].holds_first_player_marker = true;
    state.first_player_next_round = pi;
    let (name, score) = {
        let p = &state.players[pi];
        (p.name.clone(), p.score)
    };
    state.log_event(format!(
        "❖ {name}: Startspielerstein genommen (−2 Pkt am Rundenende → aktuell {score} Pkt)"
    ));
}

/// Platziert `tiles` in Reihe `row_index` (oder direkt auf der Strafleiste bei
/// `-1`). Gibt die Anzahl der Fliesen zurück, die NICHT mehr in die Reihe
/// passten und automatisch auf die Strafleiste übergelaufen sind (0 beim
/// direkten Strafleisten-Zug, da dort schon alles dorthin geht) — Aufrufer
/// nutzen das, um den Überlauf direkt in die Aktions-Logzeile zu patchen
/// (zusätzlich zur separaten `⚠️`-Zeile aus `add_to_penalty`).
fn execute_place(state: &mut GameState, tiles: &[TileColor], row_index: i32) -> usize {
    let pi = state.current_player;
    if row_index == -1 {
        add_to_penalty(state, tiles);
        return 0;
    }
    // Beobachtungs-Zaehler (PREREG_long_row_payoff.md par.3/B1): Uebergang
    // LEER -> belegt einer LANGEN Musterreihe. VOR `add_tiles` gelesen, sonst
    // waere die Reihe schon belegt und der Uebergang unsichtbar. Reine
    // Statistik, keine Spiellogik.
    let row_usize = row_index as usize;
    let war_leer = state.players[pi].pattern_lines[row_usize].tiles.is_empty();
    let overflow = state.players[pi].pattern_lines[row_usize].add_tiles(tiles);
    if war_leer
        && crate::board::LONG_ROW_INDICES.contains(&row_usize)
        && !state.players[pi].pattern_lines[row_usize].tiles.is_empty()
    {
        state.players[pi].long_rows_started_total += 1;
    }
    let n_overflow = overflow.len();
    if !overflow.is_empty() {
        add_to_penalty(state, &overflow);
    }
    n_overflow
}

fn add_to_penalty(state: &mut GameState, tiles: &[TileColor]) {
    let pi = state.current_player;
    let before = state.players[pi].broken_tiles.len();
    let to_tower = state.players[pi].add_broken(tiles);
    let after = state.players[pi].broken_tiles.len();

    if after > before {
        let pen_vals = [-1, -2, -3, -4];
        let sum: i32 = (before..after).map(|i| pen_vals[i]).sum();
        let name = state.players[pi].name.clone();
        state.log_event(format!(
            "⚠️  {name}: {}× auf Strafleiste (Slots {}–{}, {sum} Pkt Strafe)",
            tiles.len(),
            before + 1,
            after
        ));
    }
    if !to_tower.is_empty() {
        let name = state.players[pi].name.clone();
        let n = to_tower.len();
        state.tower.add(&to_tower);
        state.log_event(format!("⚠️  {name}: {n} Stein(e) → Turm (Strafleiste voll)"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::moves::{Move, PlaceAction, TakeAction, TakeSource};
    use crate::state::setup_new_game;
    use crate::validation::{generate_valid_moves, validate_move};
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn names() -> [String; 2] {
        ["P1".into(), "P2".into()]
    }

    #[test]
    fn generated_moves_are_all_valid_and_nonempty() {
        let mut rng = StdRng::seed_from_u64(99);
        let s = setup_new_game(names(), 0, &mut rng);
        let moves = generate_valid_moves(&s);
        assert!(!moves.is_empty());
        for m in &moves {
            assert!(validate_move(&s, m).is_none(), "ungültiger Zug generiert: {m:?}");
        }
    }

    #[test]
    fn small_sun_take_fills_row_and_moon() {
        let mut rng = StdRng::seed_from_u64(5);
        let mut s = setup_new_game(names(), 0, &mut rng);
        let f = &s.factories[0];
        let color = f.sun_colors()[0];
        let remaining: Vec<TileColor> =
            f.sun_tiles.iter().copied().filter(|&t| t != color).collect();
        let n_color = f.sun_tiles.iter().filter(|&&t| t == color).count();
        let m = Move {
            take: TakeAction {
                source: TakeSource::SmallFactorySun,
                color,
                factory_id: Some(1),
                moon_order: remaining.clone(),
            },
            place: PlaceAction { row_index: 5 },
        };
        assert!(validate_move(&s, &m).is_none());
        let log_before = s.log.len();
        execute_move(&mut s, &m);

        assert!(s.factories[0].sun_is_empty());
        assert_eq!(s.factories[0].moon_is_empty(), remaining.is_empty());
        let row = &s.players[0].pattern_lines[5];
        assert_eq!(row.tiles.len(), n_color);
        assert_eq!(row.color, Some(color));
        // Aktions-Log wurde geschrieben (mind. 1 neuer Eintrag, mit Füllstand).
        assert!(s.log.len() > log_before);
        assert!(s.log.iter().any(|l| l.contains("☀️") && l.contains("F1")));
    }

    #[test]
    fn overflow_to_penalty_is_noted_in_the_same_log_line() {
        // Reihe 0 hat Kapazität 1 -- jede Fabrik mit >=2 Fliesen derselben Farbe
        // im Sonnenbereich erzwingt einen Überlauf auf die Strafleiste.
        let mut rng = StdRng::seed_from_u64(1);
        let mut s = setup_new_game(names(), 0, &mut rng);
        let (fidx, color, count) = s
            .factories
            .iter()
            .enumerate()
            .find_map(|(i, f)| {
                f.sun_colors().into_iter().find_map(|c| {
                    let n = f.sun_tiles.iter().filter(|&&t| t == c).count();
                    (n >= 2).then_some((i, c, n))
                })
            })
            .expect("Testfixtur braucht eine Fabrik mit >=2 gleichfarbigen Sonnensteinen");
        let f = &s.factories[fidx];
        let remaining: Vec<TileColor> = f.sun_tiles.iter().copied().filter(|&t| t != color).collect();
        let factory_id = f.factory_id;
        let m = Move {
            take: TakeAction {
                source: TakeSource::SmallFactorySun,
                color,
                factory_id: Some(factory_id),
                moon_order: remaining,
            },
            place: PlaceAction { row_index: 0 },
        };
        assert!(validate_move(&s, &m).is_none());
        let log_before = s.log.len();
        execute_move(&mut s, &m);

        let overflow = count - 1; // Reihe 0 hat Kapazität 1.
        let action_line = &s.log[log_before];
        assert!(
            action_line.contains(&format!("(+{overflow} Strafleiste)")),
            "Überlauf-Hinweis fehlt in der Aktionszeile: {action_line}"
        );
        // Separate ⚠️-Zeile bleibt zusätzlich bestehen (Rückwärtskompatibilität).
        assert!(s.log.iter().any(|l| l.contains("⚠️") && l.contains("Strafleiste")));
    }

    #[test]
    fn floor_placement_and_marker_from_large() {
        // R2 (Vollaudit 2026-07-21): die Sonnen-Nahme von der großen Fabrik
        // lässt den Marker liegen -- erst die erste MOND-Nahme vergibt ihn.
        let mut rng = StdRng::seed_from_u64(11);
        let mut s = setup_new_game(names(), 0, &mut rng);
        let color = s.large_factory.sun_colors()[0];
        let m = Move {
            take: TakeAction {
                source: TakeSource::LargeFactorySun,
                color,
                factory_id: None,
                moon_order: Vec::new(),
            },
            place: PlaceAction { row_index: -1 },
        };
        execute_move(&mut s, &m);
        assert!(
            !s.players[0].holds_first_player_marker,
            "Sonnen-Nahme darf den Marker nicht vergeben"
        );
        assert!(s.large_factory.has_first_player_marker);
        assert!(!s.players[0].broken_tiles.is_empty());
        assert!(s.large_factory.sun_is_empty());
        assert!(s.log.iter().any(|l| l.contains("Strafleiste")));

        // Erste Mond-Nahme (Restfliesen der Sonnen-Nahme liegen im Moon-Pool)
        // holt den Marker.
        s.switch_player();
        let moon_color = s.large_factory.moon_colors()[0];
        let m2 = Move {
            take: TakeAction {
                source: TakeSource::LargeFactoryMoon,
                color: moon_color,
                factory_id: None,
                moon_order: Vec::new(),
            },
            place: PlaceAction { row_index: -1 },
        };
        execute_move(&mut s, &m2);
        assert!(s.players[1].holds_first_player_marker);
        assert_eq!(s.first_player_next_round, 1);
        assert!(!s.large_factory.has_first_player_marker);
        assert!(s.log.iter().any(|l| l.contains("❖")));
    }
}
