//! Vollendbarkeit von Zellen und Spalten (Rest des frueheren Spaltenbau-Spielers, Rueckbau-Schritte 5 und 6c,
//! 2026-12-20, `docs/test_review_2026-12-19/dead_arm_removal_plan.md`). Der Spaltenbau-Spieler selbst, die
//! Zellen-Kosten- und Zellen-Wert-Funktionen und die generischen Plattenbauer sind entfernt (`PREREG_provocation.md`
//! ist ENTSCHIEDEN, kein Setzer in Rezepten oder Werkzeugen). Hier bleibt, was lebende Verbraucher brauchen:
//!
//!  - [`cell_is_completable`], [`column_is_completable`]: Planes-Kanal 76, Huelle, `plate_completability_json`;
//!  - [`achievable_column_fill`]: erreichbarer Endfuellstand je Rasterspalte (Zustands-JSON, Features).
//!
//! Frueher `column_build.rs`, umbenannt 2026-12-21 (Rueckbau-Schritt 12).

use crate::board::PlayerBoard;
use crate::dome::SpaceType;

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

/// par.15: **Erreichbarkeit als MASS statt als TOR.**
///
/// Je Rasterspalte der noch erreichbare Endfuellstand: aktueller Fuellstand
/// plus die leeren Zellen, die nach der Restversorgung noch bedienbar sind
/// ([`cell_is_completable`], dieselbe Relaxation wie in par.12 -- nur gezaehlt
/// statt als Ja/Nein gelesen). Sichtbar fuer `serialize::serialize_player`
/// (Erreichbarkeits-Felder im Zustands-JSON) -- die Formel soll genau einmal
/// existieren. (Frueher in `plate_builder.rs`, mit dem Rueckbau des
/// Plattenbauers hierher gezogen.)
pub(crate) fn achievable_column_fill(player: &PlayerBoard, remaining: &[i64; 5]) -> [f64; 6] {
    let mut out = [0.0f64; 6];
    for (c, slot) in out.iter_mut().enumerate() {
        let mut n = 0u32;
        for r in 0..6 {
            let belegt = player.dome_grid.get_space(r, c).is_some_and(|sp| sp.is_filled());
            if belegt || cell_is_completable(player, r, c, remaining) {
                n += 1;
            }
        }
        *slot = n.min(6) as f64;
    }
    out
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
