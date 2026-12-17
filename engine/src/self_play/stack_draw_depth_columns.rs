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

/// Fuellt bis zu `n` Zellen der Rasterspalte `column` bei Spieler 0 --
/// je Zelle mit der Farbe, die sie fordert (Wild nimmt die erste beste).
/// Rueckgabe: wie viele Zellen tatsaechlich gefuellt wurden.
fn fill_column(game: &mut Game, column: usize, n: usize) -> usize {
    let mut gefuellt = 0usize;
    for r in 0..6 {
        if gefuellt >= n {
            break;
        }
        let farbe = {
            let Some(sp) = game.state.players[0].dome_grid.get_space(r, column) else {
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
        if game.state.players[0].dome_grid.place_tile(r, column, farbe).is_ok() {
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
    let with_columns: Vec<usize> = vec![0, 1, 6];
    let without_columns: Vec<usize> = vec![0, 4, 6];
    println!(
        "
{:<14}{:>12}{:>12}{:>12}{:>12}{:>12}",
        "Spalte voll", "Spez. leer", "Niveau k1", "Tiefe k1", "Niveau k4", "Tiefe k4"
    );
    for n_spalte in [0usize, 2, 3, 4, 5, 6] {
        let mut g1 = ziehbereites_spiel(with_columns.clone(), 42);
        let empty1 = brett_gemischt(&mut g1, 6, 2);
        let voll1 = fill_column(&mut g1, 0, n_spalte);
        let (t1, _, niveau1) = ziehtiefe(g1);

        let mut g4 = ziehbereites_spiel(without_columns.clone(), 42);
        brett_gemischt(&mut g4, 6, 2);
        fill_column(&mut g4, 0, n_spalte);
        let (t4, _, niveau4) = ziehtiefe(g4);

        println!(
            "{voll1:<14}{empty1:>12}{niveau1:>12.2}{t1:>12}{niveau4:>12.2}{t4:>12}"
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
    let with_columns: Vec<usize> = vec![0, 1, 6];
    let without_columns: Vec<usize> = vec![0, 4, 6];
    for satz in [&with_columns, &without_columns] {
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
        let mut g1 = ziehbereites_spiel(with_columns.clone(), 42);
        brett_vorbereiten(&mut g1, n_platten, 0);
        let voll1 = fill_column(&mut g1, 0, n_spalte);
        let (t1, _, niveau1) = ziehtiefe(g1);

        let mut g4 = ziehbereites_spiel(without_columns.clone(), 42);
        brett_vorbereiten(&mut g4, n_platten, 0);
        fill_column(&mut g4, 0, n_spalte);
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
