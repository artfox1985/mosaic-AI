//! Zellen-Kosten, Zellen-Wert und Vollendbarkeit (Rest des frueheren Spaltenbau-Spielers, Rueckbau-Schritt 5,
//! 2026-12-20, `docs/test_review_2026-12-19/dead_arm_removal_plan.md`). Der Spaltenbau-Spieler selbst
//! (`MOSAIC_SPALTENBAU` samt `_SICHERHEITSNETZ`, `_JACKPOT`, `_SPECIAL`, `_TRACE`) ist entfernt:
//! `PREREG_provocation.md` ist ENTSCHIEDEN (Abnahme 7,00 nie erreicht, Maximum 5,95), kein Setzer in Rezepten
//! oder Werkzeugen. Hier bleibt, was lebende Verbraucher brauchen:
//!
//!  - [`cell_is_completable`], [`column_is_completable`]: Planes-Kanal 76, Huelle, `plate_completability_json`;
//!  - [`cell_cost`], [`cell_cost_smart`], [`scarcity_surcharge`], [`special_cost`],
//!    [`special_neighbour_cells_always`], [`cell_value`]: Bewertung der generischen Plattenbauer
//!    (`plate_builder.rs`) und der Heuristik hv3 (`plate_builder_v3.rs`).
//!
//! Die frueheren Knopf-Zweige sind auf ihren AUS-Zweig festgeschrieben (= bisheriger Default, bitgleich):
//! [`special_cost`] rechnet die Alt-Formel `0,3 + 0,8 * n`, [`cell_value`] bewertet "Reihe fuehrt schon die
//! geforderte Farbe" mit 2,5.

use crate::board::PlayerBoard;
use crate::dome::{DomeSpace, SpaceType};
use crate::tile::TileColor;

/// Kosten EINER Zelle -- die per-Zeile-Formel aus [`column_cost`], aber
/// fuer ein beliebiges `(r, c)` statt nur `(r, spalte)`. §16 (Special-
/// Zellen-Baustein): dieselbe Funktion, die `column_cost` fuer die
/// Zielspalte selbst aufruft, wird jetzt AUCH auf die Slot-Nachbarn einer
/// offenen Special-Zelle angewandt (siehe [`special_cost`]) -- die
/// Nachbarn brauchen dieselbe Kostenrechnung wie jede andere Zelle,
/// unabhaengig davon, in welcher Spalte sie liegen.
pub(crate) fn cell_cost(player: &PlayerBoard, r: usize, c: usize, verbleibend: &[i64; 5]) -> f64 {
    match player.dome_grid.get_space(r, c) {
        None => 1.0,
        Some(sp) if sp.is_filled() => 0.0,
        Some(sp) => match sp.space_type {
            SpaceType::Wild => 0.2,
            SpaceType::Special => special_cost(player, r, c),
            SpaceType::Normal => {
                let need = sp.required_color;
                match (player.pattern_lines[r].color, need) {
                    (None, Some(x)) => 1.0 + scarcity_surcharge(verbleibend, x),
                    (None, None) => 1.0, // Normal hat laut dome.rs immer required_color=Some(..); defensiv.
                    (Some(c2), Some(x)) if c2 == x => 0.3,
                    _ => 2.0,
                }
            }
        },
    }
}

/// Geometrie: die 3 Slot-Nachbarn von `(r, c)` -- die anderen 3 Zellen im
/// selben 2x2-Dome-Slot (Slot `(r/2, c/2)`). Reine Geometrie, kein
/// Spielzustand -- siehe `slot_score`s Doku fuer die Herleitung.
fn slot_neighbours(r: usize, c: usize) -> [(usize, usize); 3] {
    let slot_row = r / 2;
    let slot_col = c / 2;
    let mut out = [(0usize, 0usize); 3];
    let mut i = 0usize;
    for dr in 0..2usize {
        for dc in 0..2usize {
            let rr = slot_row * 2 + dr;
            let cc = slot_col * 2 + dc;
            if rr == r && cc == c {
                continue; // die Zelle selbst ist kein eigener Nachbar.
            }
            out[i] = (rr, cc);
            i += 1;
        }
    }
    out
}

/// Versorgungs-Aufschlag fuer eine noch OFFENE Musterreihe, die `farbe`
/// fordert (Runde 3, Task 2). 0, solange nichts von `farbe` oeffentlich
/// verbraucht ist (`verbleibend == TILES_PER_COLOR`); steigt LINEAR bis
/// `ENGPASS_MAX`, wenn nichts mehr uebrig ist (`verbleibend <= 0`).
///
/// `ENGPASS_MAX = 2.5` ist so gewaehlt, dass eine RESTLOS aufgebrauchte
/// Farbe eine offene Zeile (Basis 1,0) teurer macht als eine an eine ANDERE
/// Farbe gebundene Zeile (2,0): 1,0 + 2,5 = 3,5 > 2,0 -- "auch wenn die Reihe
/// frei ist" (wortgleiche Nutzer-Vorgabe) gilt damit selbst im Extremfall.
const ENGPASS_MAX: f64 = 2.5;

pub(crate) fn scarcity_surcharge(verbleibend: &[i64; 5], farbe: TileColor) -> f64 {
    let Some(i) = crate::color_supply::color_index(farbe) else {
        return 0.0; // Wild ist keine ziehbare Farbe, kommt hier nie vor; defensiv.
    };
    let frac = (verbleibend[i].max(0) as f64 / crate::tile::TILES_PER_COLOR as f64).min(1.0);
    ENGPASS_MAX * (1.0 - frac)
}

/// Kosten einer noch unbefuellten Special-Zelle `(r, spalte)`: Alt-Formel
/// (Runde 1/2, §12) `0,3 + 0,8 * n`, `n` = Zahl der noch NICHT gefuellten der
/// 3 Slot-Nachbarn, ohne Ruecksicht auf DEREN Farbforderung. (Die Variante
/// "Summe der echten Nachbar-Kosten" ist [`cell_cost_smart`]; der Schalter
/// `MOSAIC_SPALTENBAU_SPECIAL`, der sie hier einschaltete, ist entfernt.)
///
/// Geometrie ([`slot_neighbours`]): Slot `(r/2, spalte/2)` deckt Rasterzeilen
/// `2*(r/2)`/`2*(r/2)+1` und -spalten `2*(spalte/2)`/`2*(spalte/2)+1` ab.
pub(crate) fn special_cost(player: &PlayerBoard, r: usize, spalte: usize) -> f64 {
    let mut offene_nachbarn = 0u32;
    for &(rr, cc) in &slot_neighbours(r, spalte) {
        let gefuellt = player.dome_grid.get_space(rr, cc).map_or(true, |s| s.is_filled());
        if !gefuellt {
            offene_nachbarn += 1;
        }
    }
    0.3 + 0.8 * offene_nachbarn as f64
}

/// §18 (Diagonalen-Baustein, Koordinator-Auftrag 2026-08-13): wie
/// [`special_cost`]s "smart"-Zweig (echte Nachbar-Kosten statt der ALT-
/// Schaetzung), aber OHNE den frueheren §16/§17-Schalter (entfernt) -- der
/// galt nur fuer den column_build-EIGENEN (Kriterium 1) Pfad, dessen
/// Uebernahme-Entscheidung in §17 final NEIN war. Andere Bauern
/// (`plate_builder.rs`) mit einer EIGENEN, unabhaengig gemessenen und
/// signifikant positiven Entscheidung (z.B. `Diagonalenbauer`, §18: +2,61
/// Plattenpunkte, t=2,79, p=0,011) rufen diese Funktion UNBEDINGT auf --
/// jeder Bauer hat seinen eigenen Uebernahme-Status, das globale
/// der (entfernte) `MOSAIC_SPALTENBAU_SPECIAL` war nur fuer den k1-Legacy-Pfad da.
pub(crate) fn cell_cost_smart(player: &PlayerBoard, r: usize, c: usize, verbleibend: &[i64; 5]) -> f64 {
    match player.dome_grid.get_space(r, c) {
        None => 1.0,
        Some(sp) if sp.is_filled() => 0.0,
        Some(sp) => match sp.space_type {
            SpaceType::Wild => 0.2,
            SpaceType::Special => slot_neighbours(r, c).iter().map(|&(rr, cc)| cell_cost_smart(player, rr, cc, verbleibend)).sum(),
            SpaceType::Normal => {
                let need = sp.required_color;
                match (player.pattern_lines[r].color, need) {
                    (None, Some(x)) => 1.0 + scarcity_surcharge(verbleibend, x),
                    (None, None) => 1.0,
                    (Some(c2), Some(x)) if c2 == x => 0.3,
                    _ => 2.0,
                }
            }
        },
    }
}

/// Wie [`special_neighbour_cells_for_list`], aber UNBEDINGT (kein
/// Schalter) -- siehe [`cell_cost_smart`]-Doku fuer die
/// Begruendung (jeder generische Bauer hat seinen eigenen, unabhaengigen
/// Uebernahme-Status).
pub(crate) fn special_neighbour_cells_always(player: &PlayerBoard, zellen: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut v = Vec::new();
    for &(r, c) in zellen {
        let Some(sp) = player.dome_grid.get_space(r, c) else { continue };
        if sp.is_filled() || sp.space_type != SpaceType::Special {
            continue;
        }
        v.extend_from_slice(&slot_neighbours(r, c));
    }
    v
}

/// Runde 4, Baustein 1: ist Spalte `spalte` fuer `player` unter der AKTUELLEN
/// oeffentlichen Versorgungslage `verbleibend` noch VOLLENDBAR? Prueft NUR
/// Normal-Zellen (Wild braucht keine Farbe; Special hat eine eigene, von der
/// Farbversorgung unabhaengige Trigger-Bedingung, siehe `special_cost`-Doku
/// -- eine Special-Zelle als "unvollendbar wegen Farbe" zu werten waere
/// sachlich falsch, sie kennt gar keine Farbforderung):
///
///  - Zeile bereits an eine ANDERE Farbe als die geforderte gebunden -> nicht
///    bedienbar (Nutzer-Vorgabe: "die Zielreihe noch bedienbar").
///  - sonst: noch benoetigte Kopien = `(r+1) - schon_in_der_Reihe`; wenn
///    `verbleibend` fuer diese Farbe kleiner ist, ist die Zeile NICHT mehr
///    beschaffbar (Nutzer-Vorgabe: "Reihe r braucht r+1 Kopien", nicht nur
///    `> 0`).
///
/// Eine Spalte ist vollendbar, wenn ALLE ihre offenen Normal-Zellen es sind.
/// Kein Slot an einer Zeile (`None`) blockt nicht (neutral, wie ueberall
/// sonst in diesem Modul) -- eine Spalte mit noch unbelegten Slots ist per
/// Definition nicht ausgeschlossen, nur weil dort noch keine Platte liegt.
pub(crate) fn column_is_completable(player: &PlayerBoard, spalte: usize, verbleibend: &[i64; 5]) -> bool {
    for r in 0..6usize {
        let Some(sp) = player.dome_grid.get_space(r, spalte) else { continue };
        if sp.is_filled() {
            continue;
        }
        match sp.space_type {
            SpaceType::Wild => continue,
            // Special-Zellen bleiben wie in §14 unberuecksichtigt (eigene,
            // farbunabhaengige Trigger-Bedingung); der frühere §16-Zweig
            // (Nachbarn pruefen) hing am entfernten Knopf `MOSAIC_SPALTENBAU_SPECIAL`.
            SpaceType::Special => continue,
            SpaceType::Normal => {
                let Some(need) = sp.required_color else { continue };
                let zeile = &player.pattern_lines[r];
                // WICHTIG (Fund aus der ersten vollen Runde-4-Messung: 5,25
                // Wechsel je Partie im Schnitt, vertikale Punkte brachen auf
                // 2,45 statt 5,95 ein): eine an eine ANDERE Farbe gebundene
                // Zeile ist NICHT permanent blockiert -- die Bindung ist
                // Runden-transient (sie loest sich, sobald die Reihe VOLL
                // ist und getilet wird, spaetestens beim naechsten
                // Rundenende via `round_end::process_unplaceable_rows` auf
                // die Strafleiste). Die eigene Teil-1-Aufspaltung (§14) zeigt
                // genau das empirisch: "falsch gebunden" macht 0 von 14
                // PERSISTENTEN Mauer-Blockern aus. Behandelt wie eine offene
                // Zeile (0 Fortschritt fuer `need`, volle r+1 Kopien noetig)
                // statt als Sofort-Blocker.
                let schon = if zeile.color == Some(need) { zeile.tiles.len() as i64 } else { 0 };
                let Some(i) = crate::color_supply::color_index(need) else { continue };
                let benoetigt = (r as i64 + 1) - schon;
                if verbleibend[i] < benoetigt {
                    return false;
                }
            }
        }
    }
    true
}

/// §16: dieselbe Vollendbarkeits-Pruefung wie [`column_is_completable`]s
/// Normal-Zweig, aber fuer eine EINZELNE Zelle `(r, c)` -- gebraucht fuer die
/// Slot-Nachbarn einer offenen Special-Zelle, die in einer ANDEREN Spalte
/// liegen koennen als die gerade gepruefte Zielspalte. Wild/Special selbst
/// gelten immer als vollendbar (Special-in-Special kommt laut Katalog nie
/// vor, ein zweiter Rekursionsschritt waere aber ohnehin terminierend).
pub(crate) fn cell_is_completable(player: &PlayerBoard, r: usize, c: usize, verbleibend: &[i64; 5]) -> bool {
    let Some(sp) = player.dome_grid.get_space(r, c) else { return true };
    if sp.is_filled() {
        return true;
    }
    match sp.space_type {
        SpaceType::Wild | SpaceType::Special => true,
        SpaceType::Normal => {
            let Some(need) = sp.required_color else { return true };
            let zeile = &player.pattern_lines[r];
            let schon = if zeile.color == Some(need) { zeile.tiles.len() as i64 } else { 0 };
            let Some(i) = crate::color_supply::color_index(need) else { return true };
            let benoetigt = (r as i64 + 1) - schon;
            verbleibend[i] >= benoetigt
        }
    }
}

/// Wie gut bedient `space` (bereits an Zeile `r` haengend gedacht) die
/// Ziel-Spalte, bevor die Platte ueberhaupt liegt? Wild ist immer gut (keine
/// Farbbindung noetig); Special neutral-gut (keine Farbbindung, aber auch
/// kein sofortiger Materialgewinn); eine Normal-Farbe ist am besten, wenn die
/// Musterreihe `r` schon GENAU diese Farbe fuehrt (2,5),
/// brauchbar, wenn die Reihe noch leer ist, und ungeeignet (0), wenn die
/// Reihe an eine andere Farbe gebunden ist.
pub(crate) fn cell_value(player: &PlayerBoard, r: usize, space: &DomeSpace) -> f64 {
    match space.space_type {
        SpaceType::Wild => 3.0,
        SpaceType::Special => 2.0,
        SpaceType::Normal => match (player.pattern_lines[r].color, space.required_color) {
            // §15-Entscheidung: der reine Runde-3-Wert 2,5 (der Jackpot-Wert 4,0 hing
            // am entfernten Knopf `MOSAIC_SPALTENBAU_JACKPOT`).
            (Some(c), Some(x)) if c == x => 2.5,
            (None, _) => 1.5,
            _ => 0.0,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dome::{DomeSpace, DomeTile};
    use crate::tile::TileColor::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn names() -> [String; 2] {
        ["P1".into(), "P2".into()]
    }

    fn drafting_game(seed: u64) -> crate::game::Game {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = crate::game::Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        game
    }

    fn normal_tile(id: usize, colors: [crate::tile::TileColor; 4]) -> DomeTile {
        DomeTile::new(id, colors.into_iter().map(DomeSpace::normal).collect(), 0)
    }

    // ── Runde 4, Baustein 1: Vollendbarkeits-Buchhaltung + Zielwechsel ──────

    #[test]
    fn column_is_completable_detects_exhausted_color_as_incompletable() {
        let mut game = drafting_game(80);
        let pi = game.state.current_player;
        // Slot (2,2): si=2 -> (Zeile5, Spalte4) = Rot.
        let tile = normal_tile(80, [Blau, Gelb, Rot, Schwarz]);
        game.state.players[pi].dome_grid.place_dome_tile(tile, 2, 2).expect("frei");
        let voll = [crate::tile::TILES_PER_COLOR as i64; 5];
        assert!(
            column_is_completable(&game.state.players[pi], 4, &voll),
            "bei reichlicher Versorgung muss Spalte 4 vollendbar sein"
        );

        let mut knapp = voll;
        let i = crate::color_supply::color_index(Rot).unwrap();
        knapp[i] = 5; // Zeile 5 braucht r+1=6 Kopien -- 5 reicht nicht mehr.
        assert!(
            !column_is_completable(&game.state.players[pi], 4, &knapp),
            "Rot reicht nicht fuer die 6 Kopien von Zeile 5 -- Spalte 4 muss unvollendbar sein"
        );
    }

    #[test]
    fn column_is_completable_stays_completable_on_transient_miscolor() {
        // Korrigiertes Verhalten nach dem 5,25-Wechsel/Partie-Fund der ersten
        // vollen Runde-4-Messung (siehe Kommentar in `ist_spalte_
        // vollendbar`): eine JETZT falsch gebundene Zeile ist NUR transient
        // blockiert (die Bindung loest sich spaetestens beim naechsten
        // Rundenende) -- bei voller Rot-Versorgung bleibt Spalte 0 trotz der
        // Blau-Bindung in Zeile 0 vollendbar.
        let mut game = drafting_game(81);
        let pi = game.state.current_player;
        let tile = normal_tile(81, [Rot, Blau, Gelb, Schwarz]); // si=0 -> (Zeile0,Spalte0)=Rot.
        game.state.players[pi].dome_grid.place_dome_tile(tile, 0, 0).expect("frei");
        game.state.players[pi].pattern_lines[0].color = Some(Blau);
        game.state.players[pi].pattern_lines[0].tiles.push(Blau);
        let voll = [crate::tile::TILES_PER_COLOR as i64; 5];
        assert!(
            column_is_completable(&game.state.players[pi], 0, &voll),
            "eine transient falsch gebundene Zeile darf die Spalte bei voller Versorgung nicht als unvollendbar werten"
        );
    }

    #[test]
    fn column_is_completable_default_ignores_special_like_par14() {
        let mut game = drafting_game(52);
        let pi = game.state.current_player;
        let tile = DomeTile::new(62, vec![DomeSpace::special(), DomeSpace::normal(Rot), DomeSpace::wild(), DomeSpace::wild()], 0);
        game.state.players[pi].dome_grid.place_dome_tile(tile, 0, 0).expect("frei");
        let mut leer_rot = [crate::tile::TILES_PER_COLOR as i64; 5];
        leer_rot[crate::color_supply::color_index(Rot).unwrap()] = 0;
        assert!(
            column_is_completable(&game.state.players[pi], 0, &leer_rot),
            "Default AUS: Special-Zeilen bleiben unberuecksichtigt, auch wenn ihr Nachbar Rot ausgeschoepft ist"
        );
    }
}
