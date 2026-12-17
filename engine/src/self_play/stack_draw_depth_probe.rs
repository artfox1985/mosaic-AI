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
    let mut empty = 0usize;
    for sr in 0..3 {
        for sc in 0..3 {
            if let Some(slot) = p.dome_grid.dome_slots[sr][sc].as_ref() {
                empty += slot
                    .spaces
                    .iter()
                    .filter(|sp| sp.space_type == SpaceType::Special && !sp.is_filled())
                    .count();
            }
        }
    }
    empty
}

/// Zieht EINEN Stapelzug durch und gibt die Zahl der Ziehungen zurueck.
pub(super) fn ziehtiefe(mut game: Game) -> (usize, usize, f64) {
    let vorher = game.state.players[0].score;
    let empty = {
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
    let depth = (vorher - game.state.players[0].score) as usize;
    (depth, empty, niveau)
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
        let empty = brett_vorbereiten(&mut g_mit, n_platten, n_gefuellt);
        let (t_mit, _, niveau) = ziehtiefe(g_mit);

        let mut g_ohne = ziehbereites_spiel(ohne.clone(), 42);
        brett_vorbereiten(&mut g_ohne, n_platten, n_gefuellt);
        let (t_ohne, _, _) = ziehtiefe(g_ohne);

        println!("{n_platten:<10}{empty:>10}{niveau:>12.2}{t_mit:>12}{t_ohne:>10}");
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
