//! Oeffentlich zaehlbarer Farbvorrat (`remaining_colors`, `still_reachable_colors`, `color_index`), aus
//! `provocation.rs` ausgelagert (reine Verschiebung, 2026-12-20, `docs/test_review_2026-12-19/
//! dead_arm_removal_plan.md` Schritt 3): `features.rs`, `envelope.rs`, `serialize.rs`, `lib.rs` und die
//! Heuristik-Bauer lesen sie; sie bleiben, wenn `provocation.rs` zurueckgebaut wird.

use crate::state::GameState;
use crate::tile::TileColor;

// ── Runde 3: zaehlbare Versorgung (Nutzer-Auftrag 2026-08-13) ───────────────
//
// PREREG_provocation.md §11 letzter Satz: dominanter Blocker (74,1%) ist
// nicht mehr Farblogik, sondern die VERSORGUNG -- die fuer die Zielspalte
// geforderte Farbe war schlicht nirgends im Angebot. `remaining_colors`
// beantwortet die dafuer nötige Frage "wie viel von Farbe X ist ueberhaupt
// noch NICHT verbraucht", aus rein OEFFENTLICHER Information.

/// Anzahl normaler Farbsteine je Farbe, die JETZT weder auf einem der beiden
/// Spielerbretter verbaut noch in einer Fabrik/der Grossen Fabrik sichtbar
/// ausliegen -- also (noch ungezogen) im Beutel ODER (schon verworfen, wird
/// wieder eingemischt) im Ablageturm liegen. Rechnung: Gesamtvorrat
/// (`TILES_PER_COLOR`, Regelbuch-Konstante) minus jede sichtbar VERBAUTE oder
/// AUSLIEGENDE Kachel dieser Farbe.
///
/// BEWUSST NICHT `state.bag`/`state.tower` direkt gelesen -- das waere die
/// exakte Beutel-/Turm-ZUSAMMENSETZUNG, die kein menschlicher Spieler je
/// sieht (nur ihre Groesse, `supply.rs::Bag::count`/`Tower::count`, nicht die
/// Farbverteilung). Die Differenz aus oeffentlicher Information liefert
/// exakt dieselbe Zahl -- ein Mensch kaeme mit einer Strichliste ebenso
/// darauf: er zaehlt ab, was er auf beiden Brettern und in der Tischmitte
/// SIEHT, der Rest muss im Beutel oder Turm sein.
///
/// Gezaehlt (alles oeffentlich sichtbar, GameState-Felder):
///  - `state.factories[*].sun_tiles` + `.moon_stacks` (`factory.rs`),
///  - `state.large_factory.sun_tiles` + `.moon_pool` (`factory.rs`),
///  - je Spieler: `pattern_lines[*].tiles`, `broken_tiles` (Strafleiste),
///    `dome_grid.dome_slots[*][*]`s `spaces[*].placed_color` (`board.rs`,
///    `dome.rs`).
///
/// Ergebnis in der Reihenfolge von `TileColor::NORMAL`, siehe
/// [`color_index`]. `i64` statt `usize`: eine Inkonsistenz soll als
/// sichtbar NEGATIVE Zahl auffallen statt in einem Unsigned-Underflow zu
/// verschwinden (defensiv, kein Panic) -- Aufrufer clampen selbst auf 0.
pub(crate) fn remaining_colors(state: &GameState) -> [i64; 5] {
    let mut consumed = [0i64; 5];
    let mut count_one = |c: TileColor| {
        if let Some(i) = color_index(c) {
            consumed[i] += 1;
        }
    };
    for f in &state.factories {
        for &c in &f.sun_tiles {
            count_one(c);
        }
        for stack in &f.moon_stacks {
            for &c in stack {
                count_one(c);
            }
        }
    }
    for &c in &state.large_factory.sun_tiles {
        count_one(c);
    }
    for &c in &state.large_factory.moon_pool {
        count_one(c);
    }
    for p in &state.players {
        for line in &p.pattern_lines {
            for &c in &line.tiles {
                count_one(c);
            }
        }
        for &c in &p.broken_tiles {
            count_one(c);
        }
        for row in &p.dome_grid.dome_slots {
            for slot in row {
                if let Some(tile) = slot {
                    for space in &tile.spaces {
                        if let Some(c) = space.placed_color {
                            count_one(c);
                        }
                    }
                }
            }
        }
    }
    subtract_phantom_tiles(state, None, &mut consumed);
    std::array::from_fn(|i| crate::tile::TILES_PER_COLOR as i64 - consumed[i])
}

/// A2 (`PREREG_code_cleanup_closeout.md` par.3 Punkt 2, Review-Fund A2):
/// zieht die PHANTOM-Fliesen wieder aus einer Verbrauchs-/Verlustzaehlung ab.
///
/// `round_end.rs:651-654` (`apply_bonus_chips_with`) schiebt beim Einsatz von
/// Bonuschips `missing` Fliesen als ECHTE Eintraege in
/// `pattern_lines[row].tiles` und merkt sich die Zahl in `phantom_count`.
/// Diese Fliesen sind nie aus Beutel/Turm gezogen worden; wer sie mitzaehlt,
/// haelt den Restvorrat der Farbe zu NIEDRIG -- und zwar genau solange, bis
/// die Reihe getilt wird (`PatternLine::clear` setzt `phantom_count` auf 0).
/// `self_play.rs:6110-6116` (`count_color`) rechnet seit jeher so; die beiden
/// Zaehlungen hier taten es nicht.
///
/// Gerechnet wird `phantom_count.min(raw)` je Reihe, nur fuer die GEBUNDENE
/// Farbe der Reihe (`pl.color`) -- dieselbe Formel wie in `count_color`.
/// `only_player = Some(i)` beschraenkt auf einen Spieler (fuer
/// [`still_reachable_colors`], das nur die Gegnerreihen als verloren zaehlt),
/// `None` nimmt beide.
fn subtract_phantom_tiles(state: &GameState, only_player: Option<usize>, counts: &mut [i64; 5]) {
    for (pi, p) in state.players.iter().enumerate() {
        if only_player.is_some_and(|want| want != pi) {
            continue;
        }
        for line in &p.pattern_lines {
            let Some(bound) = line.color else { continue };
            let Some(i) = color_index(bound) else { continue };
            let raw = line.tiles.iter().filter(|&&c| c == bound).count();
            counts[i] -= line.phantom_count.min(raw) as i64;
        }
    }
}

/// Runde 4, Baustein 1 (Nutzer-Auftrag `PREREG_provocation.md` §14): fuer
/// [`crate::completability::column_is_completable`] ist [`remaining_colors`]
/// die FALSCHE Zahl -- die zaehlt Fabrik-/Mond-Kacheln als "verbaut", obwohl
/// sie JETZT noch nehmbar sind (sie misst "im Beutel/Turm versteckt", nicht
/// "noch erreichbar"). Eine tiefe Reihe (braucht bis zu 6 Kopien) erschien
/// dadurch systematisch unvollendbar, sobald ein Teil ihrer Farbe gerade in
/// den Fabriken lag statt im Beutel -- GEFUNDEN ueber die erste volle
/// Runde-4-Messung: 3-5 Zielwechsel je Partie, vertikale Punkte auf 0,70
/// statt 5,95 eingebrochen (schlechter als ohne Spaltenbauer).
///
/// "Noch erreichbar" = Gesamtvorrat (13) minus nur das, was TATSAECHLICH
/// nicht mehr zurueckkommt: beider Spieler Strafleiste und platzierte
/// Kuppelzellen, PLUS die Musterreihen-Fliesen des GEGNERS (der haelt sie
/// bereits, sie sind fuer uns weg). Die eigenen Musterreihen NICHT
/// abgezogen -- das eigene Material fuer eine ANDERE Zeile ist bei einem
/// spaeteren Rundenende potenziell wieder frei (siehe `ist_spalte_
/// vollendbar`s "transiente Falschbindung"-Kommentar), es zusaetzlich
/// abzuziehen waere erneut zu pessimistisch. Fabrik-/Mond-/Beutel-/Turm-
/// Kacheln bleiben unangetastet -- sie sind (irgendwann) erreichbar.
pub(crate) fn still_reachable_colors(state: &GameState, current_player: usize) -> [i64; 5] {
    let mut lost = [0i64; 5];
    let mut count_one = |c: TileColor| {
        if let Some(i) = color_index(c) {
            lost[i] += 1;
        }
    };
    for p in &state.players {
        for &c in &p.broken_tiles {
            count_one(c);
        }
        for row in &p.dome_grid.dome_slots {
            for slot in row {
                if let Some(tile) = slot {
                    for space in &tile.spaces {
                        if let Some(c) = space.placed_color {
                            count_one(c);
                        }
                    }
                }
            }
        }
    }
    let opponent = 1 - current_player;
    if let Some(p) = state.players.get(opponent) {
        for line in &p.pattern_lines {
            for &c in &line.tiles {
                count_one(c);
            }
        }
    }
    // A2: die Phantom-Fliesen der GEGNER-Reihen sind nie gezogen worden und
    // damit auch nicht "beim Gegner weg" -- siehe `subtract_phantom_tiles`.
    // Die eigenen Reihen zaehlen hier ohnehin nicht als verloren.
    subtract_phantom_tiles(state, Some(opponent), &mut lost);
    std::array::from_fn(|i| crate::tile::TILES_PER_COLOR as i64 - lost[i])
}

/// Index 0..=4 von `color` in `TileColor::NORMAL` -- `None` fuer `Wild`
/// (kein ziehbarer Stein, siehe `tile.rs`-Doku "kein ziehbarer Stein").
pub(crate) fn color_index(color: TileColor) -> Option<usize> {
    TileColor::NORMAL.iter().position(|&c| c == color)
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

    #[test]
    fn color_index_covers_all_five_normal_colors_and_rejects_wild() {
        let mut seen = std::collections::HashSet::new();
        for c in crate::tile::TileColor::NORMAL {
            let i = color_index(c).expect("jede Normalfarbe muss einen Index haben");
            assert!(i < 5);
            seen.insert(i);
        }
        assert_eq!(seen.len(), 5, "alle 5 Indizes muessen verschieden sein");
        assert_eq!(color_index(crate::tile::TileColor::Wild), None, "Wild ist kein ziehbarer Stein");
    }

    /// Task 1 (Runde 3): `remaining_colors` muss Gesamtvorrat minus JEDE
    /// sichtbare Fundstelle liefern -- Fabrik, Grosse Fabrik (Sonne+Mond),
    /// beide Spielerbretter (Musterreihen, Strafleiste, verbaute Kuppelzellen).
    /// NICHT gezaehlt: `state.bag`/`state.tower` selbst (die Differenz IST
    /// das Ergebnis).
    #[test]
    fn remaining_colors_counts_every_visible_occurrence() {
        let mut game = drafting_game(104);
        let pi = game.state.current_player;
        let gegner = 1 - pi;

        // Tischmitte deterministisch leeren -- `drafting_game` fuellt beim
        // Partiestart ALLE Fabriken/die Grosse Fabrik aus dem echten
        // (zufaelligen) Beutel; ohne dieses Leeren koennten dort zufaellig
        // WEITERE Rot-Kopien liegen und die exakte Zaehlung unten verwaessern.
        for f in game.state.factories.iter_mut() {
            f.sun_tiles.clear();
            f.moon_stacks.clear();
        }
        game.state.large_factory.sun_tiles.clear();
        game.state.large_factory.moon_pool.clear();

        // 2 Rot in Fabrik 0, 1 Rot im Mond der Grossen Fabrik.
        game.state.factories[0].sun_tiles = vec![Rot, Rot];
        game.state.large_factory.moon_pool = vec![Rot];
        // 1 Rot auf der Strafleiste des Gegners.
        game.state.players[gegner].broken_tiles = vec![Rot];
        // 1 Rot in einer Musterreihe des aktiven Spielers.
        game.state.players[pi].pattern_lines[2].color = Some(Rot);
        game.state.players[pi].pattern_lines[2].tiles.push(Rot);
        // 1 Rot als VERBAUTE (platzierte) Kuppelzelle beim Gegner.
        let tile = DomeTile::new(53, vec![DomeSpace::normal(Rot), DomeSpace::normal(Blau), DomeSpace::normal(Gelb), DomeSpace::normal(Schwarz)], 0);
        game.state.players[gegner].dome_grid.place_dome_tile(tile, 0, 0).expect("Slot frei");
        game.state.players[gegner].dome_grid.dome_slots[0][0].as_mut().unwrap().spaces[0].placed_color = Some(Rot);

        let verbleibend = remaining_colors(&game.state);
        let i = color_index(Rot).unwrap();
        // 2 (Fabrik) + 1 (Mond GF) + 1 (Strafleiste) + 1 (Musterreihe) + 1 (verbaut) = 6 sichtbare Rot.
        assert_eq!(
            verbleibend[i],
            crate::tile::TILES_PER_COLOR as i64 - 6,
            "muss 13 minus alle 6 sichtbaren Rot-Fundstellen sein: {verbleibend:?}"
        );
        // Blau wurde in diesem Test nirgends platziert und die Tischmitte ist
        // deterministisch leer -- muss exakt beim vollen Vorrat stehen.
        let bi = color_index(Blau).unwrap();
        assert_eq!(verbleibend[bi], crate::tile::TILES_PER_COLOR as i64);
    }

    /// Runde 4, Baustein 1: `still_reachable_colors` darf FABRIK-Kacheln
    /// NICHT abziehen (die sind jetzt noch nehmbar) -- anders als
    /// `remaining_colors` im Test oben. Abgezogen werden nur beider
    /// Spieler Strafleiste/verbaute Kuppelzellen UND die Musterreihen des
    /// GEGNERS (der haelt sie schon); die EIGENEN Musterreihen bleiben
    /// unangetastet.
    #[test]
    fn still_reachable_colors_does_not_count_factory_tiles_as_lost() {
        let mut game = drafting_game(105);
        let pi = game.state.current_player;
        let gegner = 1 - pi;

        for f in game.state.factories.iter_mut() {
            f.sun_tiles.clear();
            f.moon_stacks.clear();
        }
        game.state.large_factory.sun_tiles.clear();
        game.state.large_factory.moon_pool.clear();

        // 2 Rot in der Fabrik -- muss NICHT abgezogen werden (noch nehmbar).
        game.state.factories[0].sun_tiles = vec![Rot, Rot];
        // 1 Rot auf der Strafleiste des Gegners -- muss abgezogen werden.
        game.state.players[gegner].broken_tiles = vec![Rot];
        // 1 Rot in einer Musterreihe des AKTIVEN Spielers -- bleibt
        // erreichbar (eigenes Material, kann bei Rundenende wieder frei
        // werden), wird NICHT abgezogen.
        game.state.players[pi].pattern_lines[2].color = Some(Rot);
        game.state.players[pi].pattern_lines[2].tiles.push(Rot);
        // 1 Rot in einer Musterreihe des GEGNERS -- der haelt es schon,
        // muss abgezogen werden.
        game.state.players[gegner].pattern_lines[1].color = Some(Rot);
        game.state.players[gegner].pattern_lines[1].tiles.push(Rot);

        let erreichbar = still_reachable_colors(&game.state, pi);
        let i = color_index(Rot).unwrap();
        // 13 - 1 (Strafleiste Gegner) - 1 (Musterreihe Gegner) = 11.
        assert_eq!(
            erreichbar[i],
            crate::tile::TILES_PER_COLOR as i64 - 2,
            "Fabrik-Rot und die eigene Musterreihe duerfen nicht abgezogen werden: {erreichbar:?}"
        );
    }

    /// A2 (`PREREG_code_cleanup_closeout.md` par.3 Punkt 2): Phantom-Fliesen
    /// stehen als echte Eintraege in `pattern_lines[].tiles`
    /// (`round_end.rs:651-654`), sind aber nie gezogen worden. Der Restvorrat
    /// muss sie ueberspringen; ohne Markierung zaehlt dieselbe Fliese wieder.
    #[test]
    fn remaining_colors_ignores_phantom_tiles() {
        let mut game = drafting_game(109);
        let pi = game.state.current_player;
        let ci = color_index(Rot).expect("Rot ist eine Normalfarbe");
        let base = remaining_colors(&game.state);
        // Zwei ECHTE Rot in Musterreihe 3 (Index 2, Kapazitaet 3).
        {
            let line = &mut game.state.players[pi].pattern_lines[2];
            line.color = Some(Rot);
            line.tiles = vec![Rot, Rot];
        }
        let with_real = remaining_colors(&game.state);
        assert_eq!(
            with_real[ci],
            base[ci] - 2,
            "ohne Phantome bitidentisch zum Bestand: zwei echte Fliesen senken den Restvorrat um 2"
        );
        // Dritte Fliese als PHANTOM gebucht (Bonuschip-Weg).
        {
            let line = &mut game.state.players[pi].pattern_lines[2];
            line.tiles.push(Rot);
            line.phantom_count += 1;
        }
        let with_phantom = remaining_colors(&game.state);
        assert_eq!(
            with_phantom[ci], with_real[ci],
            "eine Phantom-Fliese darf den Restvorrat nicht senken"
        );
        // Gegenprobe: OHNE Abzug (Phantom-Markierung weg) waere derselbe
        // Zustand um 1 niedriger -- das ist exakt der behobene Fehler.
        game.state.players[pi].pattern_lines[2].phantom_count = 0;
        let without_deduction = remaining_colors(&game.state);
        assert_eq!(
            without_deduction[ci],
            with_phantom[ci] - 1,
            "der Abzug macht genau eine Fliese Unterschied"
        );
    }

    /// A2, zweite Zaehlstelle: `still_reachable_colors` zaehlt die
    /// GEGNER-Musterreihen als verloren -- Phantome des Gegners sind aber nie
    /// gezogen worden und duerfen die Erreichbarkeit nicht senken. Eigene
    /// Reihen zaehlen hier ohnehin nicht (siehe Funktions-Doku).
    #[test]
    fn still_reachable_colors_ignores_opponent_phantom_tiles() {
        let mut game = drafting_game(111);
        let me = game.state.current_player;
        let opponent = 1 - me;
        let ci = color_index(Blau).expect("Blau ist eine Normalfarbe");
        let base = still_reachable_colors(&game.state, me);
        {
            let line = &mut game.state.players[opponent].pattern_lines[3];
            line.color = Some(Blau);
            line.tiles = vec![Blau, Blau];
        }
        let with_real = still_reachable_colors(&game.state, me);
        assert_eq!(
            with_real[ci],
            base[ci] - 2,
            "ohne Phantome bitidentisch: zwei echte Gegner-Fliesen sind zwei verlorene"
        );
        {
            let line = &mut game.state.players[opponent].pattern_lines[3];
            line.tiles.push(Blau);
            line.phantom_count += 1;
        }
        assert_eq!(
            still_reachable_colors(&game.state, me)[ci],
            with_real[ci],
            "eine Phantom-Fliese des Gegners darf die Erreichbarkeit nicht senken"
        );
        // Eigene Phantome aendern hier nichts (eigene Reihen sind nicht verloren).
        let mut own = game.state.clone();
        {
            let line = &mut own.players[me].pattern_lines[3];
            line.color = Some(Blau);
            line.tiles = vec![Blau, Blau, Blau];
            line.phantom_count = 1;
        }
        assert_eq!(
            still_reachable_colors(&own, me)[ci],
            with_real[ci],
            "eigene Reihen zaehlen in dieser Groesse gar nicht"
        );
    }
}
