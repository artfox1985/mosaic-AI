//! Spalten-Provokation (Diagnose-Knopf `MOSAIC_PROVOKATION_SPALTE`) --
//! Beschneidung der Drafting-Aktionsmenge auf eine Ziel-Spalte, damit die
//! Suche ein Spiel plant, das gezielt auf eine geschlossene Wertungsplatten-
//! Spalte hinarbeitet. Siehe `evaluations/PREREG_provocation.md` §4 (der
//! Eingriff) fuer die volle Begruendung, warum das ueber eine
//! Aktionsmengen-Beschneidung geht und NICHT ueber einen neuen Bewerter
//! (fuenf Anlaeufe gescheitert: `PREREG_placement_side.md` §7-14,
//! `PREREG_scoring_plate_injection.md`).
//!
//! DIAGNOSE-KNOPF, KEIN SPIELPARAMETER (Muster: `MOSAIC_VOLLE_VERSORGUNG`,
//! `state.rs::volle_versorgung`). Default AUS -> [`prune_moves`] ist ein
//! No-Op, `validation::generate_valid_moves` bleibt byte-identisch zum
//! Bestand. Eine mit gesetztem Knopf gespielte Partie ist NICHT regelkonform
//! im Sinne eines freien Spiels (eine Seite plant mit einer verkleinerten
//! Aktionsmenge) -- sie darf DESHALB NIE in ein Gating geraten (waere keine
//! faire Staerkemessung, eine Seite haette von vornherein weniger Optionen).
//! In einen TRAININGSKORPUS darf sie dagegen: die Ownership-Ziele sind die
//! realisierten Endzustands-Feldlabels, und die sind bei JEDER Steuerung
//! (auch mit Beschneidung) korrekt -- es aendert sich nur die
//! Zustandsverteilung, aus der gelernt wird (gleiche Begruendung wie
//! `net_mcts::set_game_shaping_weight`/`MOSAIC_WERTUNG_STREUUNG_MAX`).

use crate::board::PlayerBoard;
use crate::dome::SpaceType;
use crate::moves::Move;
use crate::state::GameState;
use crate::tile::TileColor;
use crate::color_supply::{color_index, remaining_colors, still_reachable_colors};

/// Aufgeloester Beschneidungsmodus aus `MOSAIC_PROVOKATION_SPALTE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Modus {
    /// Env-Var fehlt/leer -- Beschneidung aus, Bestandsverhalten.
    Aus,
    /// Env-Var ist eine Ziffer 0..=5 -- feste Ziel-Spalte fuer den gesamten Prozess.
    Fest(usize),
    /// Env-Var ist `"auto"` -- Ziel-Spalte wird je Partie aus dem Partie-Seed
    /// abgeleitet, siehe [`set_target_column_seed`]/[`column_from_seed`]. Ohne
    /// einen per Aufruf gesetzten Seed ist dieser Modus wirkungslos (kein
    /// Rateweg) -- `target_column()` liefert dann `None`.
    Auto,
}

/// Liest `MOSAIC_PROVOKATION_SPALTE` einmalig (Prozess-Cache, gleiches Muster
/// wie `net_mcts::read_f64_env`/`state::volle_versorgung`). Ungueltiger Wert
/// (weder Ziffer 0..5 noch `"auto"`) -> einmalige Warnung + `Aus` (kein Panic,
/// Laufzeit-Konfiguration darf einen Prozess nie abstuerzen lassen).
fn mode_env() -> Modus {
    static CELL: std::sync::OnceLock<Modus> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_PROVOKATION_SPALTE") {
        Err(_) => Modus::Aus,
        Ok(raw) => {
            let v = raw.trim();
            if v.is_empty() {
                Modus::Aus
            } else if v.eq_ignore_ascii_case("auto") {
                Modus::Auto
            } else {
                match v.parse::<usize>() {
                    Ok(c) if c <= 5 => Modus::Fest(c),
                    _ => {
                        eprintln!(
                            "WARNUNG: MOSAIC_PROVOKATION_SPALTE={raw:?} ungueltig \
                             (erwartet eine Ziffer 0..5 oder \"auto\") -- Beschneidung bleibt AUS."
                        );
                        Modus::Aus
                    }
                }
            }
        }
    })
}

// Test-Override -- gleiches Muster wie `tiling_solver::STATS_OVERRIDE`/
// `CACHE_OVERRIDE` bzw. `net_mcts::ROOT_CHILD_Q_OVERRIDE`: verhindert, dass
// EIN Test per `std::env::set_var` + der obigen `OnceLock` den Modus fuer ALLE
// parallel laufenden `cargo test`-Threads festlegt. Nur unter `#[cfg(test)]`
// kompiliert.
#[cfg(test)]
thread_local! {
    static MODUS_OVERRIDE: std::cell::Cell<Option<Modus>> = const { std::cell::Cell::new(None) };
}

/// Setzt (oder loescht mit `None`) den Beschneidungsmodus fuer DIESEN Thread,
/// nur in Tests. Aufrufer MUSS am Testende mit `None` zuruecksetzen, sonst
/// leckt der Wert in den naechsten Test auf demselben Worker-Thread (`cargo
/// test` recycelt Threads).
#[cfg(test)]
pub(crate) fn set_mode_override_for_test(m: Option<Modus>) {
    MODUS_OVERRIDE.with(|c| c.set(m));
}

fn mode() -> Modus {
    #[cfg(test)]
    {
        if let Some(m) = MODUS_OVERRIDE.with(|c| c.get()) {
            return m;
        }
    }
    mode_env()
}

thread_local! {
    /// Pro-Partie aus dem Partie-Seed aufgeloeste Ziel-Spalte fuer den
    /// `Auto`-Modus, in DIESEM Thread. `None` = nicht gesetzt.
    static AUTO_SPALTE: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

/// Setzt (oder loescht mit `None`) die pro-Partie aufgeloeste Ziel-Spalte fuer
/// `MOSAIC_PROVOKATION_SPALTE=auto` in DIESEM Thread -- Muster identisch zu
/// `net_mcts::set_game_shaping_weight` (Self-Play spielt mehrere Partien
/// GLEICHZEITIG in Threads; ein prozessweiter Wert waere fuer alle Partien
/// gleich, die Streuung entstuende gar nicht). Wirkt NUR im Modus `Auto`; in
/// `Aus`/`Fest` ist der Aufruf folgenlos (aber harmlos).
///
/// STUFE-1/STUFE-2-HINWEIS: diese Funktion ist gebaut und getestet, aber
/// bewusst NIRGENDS aus einem Self-Play-Einstieg heraus aufgerufen --
/// `PREREG_provocation.md` §6 haelt Stufe 1 (diese Datei) ausdruecklich VOR
/// Stufe 2 (Verdrahtung ins Self-Play), bis Stufe 1 ihre Abnahmezahl hat.
///
/// Aufrufer MUSS am Partieende mit `None` zuruecksetzen, sonst leckt der Wert
/// in die naechste Partie desselben Threads.
// Bewusst unverdrahtete Stufe-2-API (PREREG_provocation §6: bleibt unbenutzt,
// bis Stufe 1 ihre Zahl hat) -- kein toter Rest, sondern vorbereiteter Baustein.
#[allow(dead_code)]
pub(crate) fn set_target_column_seed(seed: Option<u64>) {
    AUTO_SPALTE.with(|c| c.set(seed.map(column_from_seed)));
}

/// Deterministische Ableitung Ziel-Spalte 0..=5 aus dem Partie-Seed -- gleiche
/// SplitMix64-Mischung wie `net_mcts::game_weight_from_seed` (dort
/// kontinuierlich in `[0,max]`, hier ein Index; siehe dortige Begruendung,
/// warum die Mischung noetig ist: aufeinanderfolgende Partie-Seeds im
/// Self-Play unterscheiden sich oft nur in den unteren Bits).
#[allow(dead_code)]
fn column_from_seed(seed: u64) -> usize {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z % 6) as usize
}

/// Aktive Ziel-Spalte fuer die aktuelle Partie in DIESEM Thread, oder `None`
/// = Beschneidung aus (Bestandsverhalten -- Default).
fn target_column() -> Option<usize> {
    match mode() {
        Modus::Aus => None,
        Modus::Fest(c) => Some(c),
        Modus::Auto => AUTO_SPALTE.with(|c| c.get()),
    }
}

/// Geforderte Farbe der Zelle `(row_idx, spalte)` -- `None`, wenn dort kein
/// Slot liegt oder die Zelle Wild/Special ist (beide `required_color: None`,
/// `dome.rs::DomeSpace::{wild,special}`), also keine Farbforderung, die
/// beschneiden koennte. Rasterabbildung: `DomeGrid::get_space`/
/// `cell_to_dome_space` (board.rs:98, getestet board.rs:417-422) --
/// Musterreihe `row_idx` speist Rasterreihe `row_idx` 1:1 (geprueft
/// scoring.rs:416-422, deckungsgleich mit `round_end::
/// row_has_open_matching_slot`s `dome_row=r/2,space_row=r%2`).
pub(crate) fn required_color_for(player: &PlayerBoard, row_idx: usize, spalte: usize) -> Option<TileColor> {
    player.dome_grid.get_space(row_idx, spalte).and_then(|s| s.required_color)
}

/// Beschneidet `moves` (Stein-Zuege des aktiven Spielers, siehe
/// `validation::generate_valid_moves`) auf die aktive Ziel-Spalte, falls eine
/// gesetzt ist: eine Platzierung in Musterreihe `r` (0..=5) faellt raus, wenn
/// Zelle `(r, spalte)` eine andere Farbe fordert als `m.take.color`.
/// Bodenzuege (`row_index == -1`, Strafleiste) sind IMMER erlaubt und werden
/// nie geprueft (Nutzer-Vorgabe).
///
/// UNVERHANDELBARE BEDINGUNG (Nutzer-Vorgabe): bleibt nach der Beschneidung
/// nichts uebrig, gilt die UNBESCHNITTENE Menge -- expliziter Fallback hier,
/// nicht als Nebeneffekt. Daraus folgt die Invariante
/// `ergebnis.is_empty() == moves.is_empty()` FUER JEDEN Modus/Zustand --
/// `game::current_player_can_move` (game.rs:441) prueft `generate_valid_
/// moves` u.a. genau auf Leerheit (Teil der Rundenabschluss-Erkennung) und
/// verlaesst sich darauf, dass die Beschneidung diese Leerheit nie
/// veraendert.
pub(crate) fn prune_moves(state: &GameState, moves: Vec<Move>) -> Vec<Move> {
    let Some(spalte) = target_column() else {
        return moves; // Default aus -- byte-identisch zum Bestand.
    };
    let player = &state.players[state.current_player];
    let pruned: Vec<Move> = moves
        .iter()
        .filter(|m| match m.place.row_index {
            -1 => true, // Bodenzug: nie beschnitten (Nutzer-Vorgabe).
            r if (0..=5).contains(&r) => match required_color_for(player, r as usize, spalte) {
                Some(x) => x == m.take.color,
                None => true, // kein Slot / Wild / Special -- keine Forderung.
            },
            _ => true, // defensiv; ROW_INDICES (validation.rs) kennt nur -1..=5.
        })
        .cloned()
        .collect();
    // VERFEINERUNG (PREREG_provocation.md §7 Punkt 2, gemessen begruendet):
    // die erste Fassung liess Bodenzuege immer durch und band alles andere --
    // blieb nach der Beschneidung nur noch die Strafleiste als Ziel, galt die
    // Menge trotzdem als "nicht leer" und der Fallback griff nie. Ergebnis war
    // eine Strafleiste von bis zu 23 (gegen 9,35 im Bezug) bei unveraenderten
    // 3-4 Spaltenabschluessen: die Bindung erzwang unplatzierbare Fliesen,
    // statt die Spalte zu schliessen.
    //
    // Jetzt gilt: gebunden wird nur, solange nach der Beschneidung ein
    // NICHT-Bodenzug uebrig bleibt. Gibt es die geforderte Farbe gerade nicht
    // als echte Platzierung, laesst die Bindung fuer DIESE Entscheidung los
    // (volle Menge) und greift bei der naechsten wieder -- opportunistisches
    // Binden statt totalem Zwang, wie es menschliche Spieler tun.
    let hat_echten_zug = pruned.iter().any(|m| m.place.row_index != -1);
    if pruned.is_empty() || !hat_echten_zug {
        moves // Fallback: nie leer, und nie NUR Strafleiste.
    } else {
        pruned
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dome::{DomeSpace, DomeTile};
    use crate::moves::{PlaceAction, TakeAction, TakeSource};
    use crate::tile::TileColor::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn names() -> [String; 2] {
        ["P1".into(), "P2".into()]
    }

    /// Baut ein spielbares Drafting-`GameState` (Startkuppel-Pflicht schon
    /// erledigt), Muster aus `game.rs`-Tests (`apply_drafting_blocked_while_
    /// start_tile_pending` etc.).
    fn drafting_game(seed: u64) -> crate::game::Game {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = crate::game::Game::start(names(), 0, vec![0, 1, 2], &mut rng);
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        game
    }

    /// Testkachel mit 4 NORMAL-Spaces (keine Wild/Special -- fuer diesen Test
    /// irrelevant, `DomeTile::new` verlangt nur Laenge 4). Layout: [0][1] /
    /// [2][3].
    fn normal_tile(id: usize, colors: [TileColor; 4]) -> DomeTile {
        DomeTile::new(id, colors.into_iter().map(DomeSpace::normal).collect(), 0)
    }

    fn stone_move(color: TileColor, row_index: i32) -> Move {
        Move {
            take: TakeAction {
                source: TakeSource::SmallFactorySun,
                color,
                factory_id: Some(1),
                moon_order: Vec::new(),
            },
            place: PlaceAction { row_index },
        }
    }

    #[test]
    fn default_off_is_identity_even_for_conflicting_moves() {
        // Test 1 (Pflicht): ungesetzter Knopf -> Aktionsmenge unveraendert --
        // hier direkt an `prune_moves` gezeigt, mit Zuegen, die bei
        // AKTIVER Beschneidung durchaus rausfallen wuerden (Kontrastprobe:
        // Aus ist nicht "zufaellig kein Konflikt", sondern echtes No-Op).
        set_mode_override_for_test(Some(Modus::Aus));
        for seed in [1u64, 2, 3, 4, 5] {
            let mut game = drafting_game(seed);
            let tile = normal_tile(0, [Rot, Blau, Gelb, Schwarz]);
            game.state.players[game.state.current_player]
                .dome_grid
                .place_dome_tile(tile, 0, 0)
                .expect("Slot (0,0) ist frei");
            let raw = vec![stone_move(Blau, 0), stone_move(Rot, 0), stone_move(Gelb, -1)];
            let out = prune_moves(&game.state, raw.clone());
            assert_eq!(out, raw, "Seed {seed}: Modus::Aus darf die Menge nicht veraendern");
        }
        set_mode_override_for_test(None);
    }
}

// ── Vorzugszug: Praeferenz statt Verbot ─────────────────────────────────────
//
// Nutzer-Leiter nach dem gemessenen Ende der Beschneidung (24 Zellen, beide
// Spieler zerstoert, max 0,20 Spalten/Partie): *"kannst fast schon eine
// heuristik bauen dafuer."* Der Unterschied zu ALLEM Gemessenen: die
// Praeferenz erzwingt nie einen schlechten Zug. Existiert in der Stellung ein
// konstruktiver Spaltenzug -- geforderte Farbe nehmbar UND legal in die
// passende Musterreihe legbar --, wird er gespielt; sonst spielt der normale
// Spieler. Kein Verbot, keine Blattwert-Verschiebung.

/// Ziel-Spalte des Vorzugsmodus, `MOSAIC_VORZUG_SPALTE` = 0..5.
/// Default aus. BEWUSST getrennt vom Beschneidungs-Knopf -- die beiden Modi
/// sind Alternativen und sollen nicht versehentlich kombiniert laufen.
pub(crate) fn preference_column() -> Option<usize> {
    static CELL: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_VORZUG_SPALTE") {
        Ok(v) => match v.trim().parse::<usize>() {
            Ok(c) if c <= 5 => Some(c),
            _ => {
                eprintln!("MOSAIC_VORZUG_SPALTE={v:?} ignoriert -- erwartet 0..5");
                None
            }
        },
        Err(_) => None,
    })
}

/// Der Vorzugszug selbst, oder `None` wenn keiner existiert / Modus aus.
///
/// Aufrufstellen: VOR der Netz-Suche in `run_net_arena_match`,
/// `run_net_vs_net_arena`, `run_net_self_play` (self_play.rs). Nur Runden
/// 1..=4 -- in Runde 5 entscheidet dort `round5::choose_action` exakt, und
/// der Vorzug darf die exakte Endrunden-Wahl nicht verdraengen.
///
/// Auswahl unter mehreren Kandidaten, deterministisch (berichtigt 2026-09-19,
/// A13 -- der fruehere Text nannte ein Ueberlauf-Kriterium, das es nicht gibt,
/// und verschwieg das einzige echte Primaerkriterium):
///  1. knappste Farbe zuerst (kleinster Restvorrat `verbleibend`) -- was knapp
///     ist und JETZT angeboten wird, kommt vielleicht nie wieder,
///  2. dann die am weitesten gefuellte Musterreihe (naechste Lieferung
///     zuerst fertig),
///  3. dann kleinste Reihe (billig vor teuer), dann stabile Reihenfolge.
/// KEIN Ueberlauf-Kriterium: die erste Stelle des Sortiertupels ist die
/// Konstante `0usize` und ordnet nichts (Begruendung an der Fundstelle im
/// Rumpf: `TakeAction` traegt keine Stueckzahl).
///
/// Zwei Bedingungen je Kandidat, beide aus dem Brett ablesbar:
///  - Zelle `(r, spalte)` ist noch nicht gefuellt und nimmt die Farbe: ein
///    `Wild`-Feld immer, ein `Normal`-Feld nur bei `required_color ==
///    m.take.color`, ein `Special`-Feld nie (gelesen ueber `get_space`, NICHT
///    ueber `required_color_for`; berichtigt 2026-09-19).
///  - Die Platzierung ist ohnehin legal (`generate_valid_moves` liefert nur
///    legale Zuege; Farb-/Kapazitaetsregeln der Musterreihe stecken dort).
pub(crate) fn preference_move(state: &GameState) -> Option<crate::moves::Action> {
    let spalte = preference_column()?;
    preference_move_for_column(state, spalte)
}

/// Kern von [`preference_move`], mit EXPLIZITER Ziel-Spalte statt des Env-Knopfs
/// -- ausgelagert (2026-08-13, Spaltenbau-Auftrag), damit `column_build.rs` die
/// IDENTISCHE Praeferenzlogik mit einer je Entscheid dynamisch bestimmten
/// Spalte wiederverwenden kann, statt sie zu duplizieren (CLAUDE.md:
/// "vorhandene scripts/Funktionen wiederverwenden"). Reiner Parameter-
/// Extrakt, keine Verhaltensaenderung -- `preference_move` selbst bleibt
/// byte-identisch.
pub(crate) fn preference_move_for_column(state: &GameState, spalte: usize) -> Option<crate::moves::Action> {
    if state.phase != crate::state::Phase::Drafting || state.round_number > 4 {
        return None;
    }
    let player = &state.players[state.current_player];
    // Runde 3 (Nutzer-Auftrag 2026-08-13, PREREG_provocation.md §11/§12):
    // einmal je Entscheid berechnet, nicht je Kandidat -- `verbleibende_
    // farben` iteriert den ganzen sichtbaren Zustand (siehe Doku dort), das
    // in der Kandidatenschleife zu wiederholen waere O(n^2) ohne Nutzen.
    let verbleibend = remaining_colors(state);
    let moves = crate::validation::generate_valid_moves(state);
    let mut best: Option<(usize, i64, i32, i32, crate::moves::Move)> = None;
    for m in moves {
        let r = m.place.row_index;
        if !(0..=5).contains(&r) {
            continue;
        }
        let r = r as usize;
        // Task 7a (Spaltenbau Runde 2, Nutzer-Auftrag 2026-08-13): Wild-Zellen
        // aktiv bedienen -- `required_color_for` liefert fuer Wild `None`
        // (`dome.rs`, `required_color: None`), das alte `Some(x) if x ==
        // m.take.color`-Muster liess Wild-Zellen also NIE als Ziel gelten,
        // obwohl JEDE Farbe sie fuellen darf. Special bleibt ausgeschlossen
        // -- eine Special-Zelle nimmt gar keine Farbe per Stein-Zug entgegen,
        // sie fuellt sich erst automatisch, wenn ihre 3 Slot-Nachbarn
        // komplett sind (`round_end::check_special_trigger`).
        let Some(sp) = player.dome_grid.get_space(r, spalte) else {
            continue; // kein Slot an dieser Zelle -- kein Ziel.
        };
        if sp.is_filled() {
            continue; // Zelle schon gefuellt -> diese Lieferung baut die Spalte nicht.
        }
        let qualifiziert = match sp.space_type {
            SpaceType::Wild => true,
            SpaceType::Normal => sp.required_color == Some(m.take.color),
            SpaceType::Special => false,
        };
        if !qualifiziert {
            continue;
        }
        // KEIN Ueberlauf-Kriterium: `TakeAction` traegt keine Stueckzahl
        // (die haengt am Fabrikinhalt), und sie hier nachzuzaehlen hiesse
        // Quell-Logik zu duplizieren. Erste Messung ohne; zeigt die
        // Strafleiste einen Anstieg, ist das der naechste Verfeinerungspunkt.
        let zeile = &player.pattern_lines[r];
        let fuellung = zeile.tiles.len() as i32;
        // Task 3 (Runde 3, Nutzer-Auftrag 2026-08-13): unter mehreren
        // Kandidaten gewinnt jetzt die KNAPPSTE Farbe zuerst (PRIMAeR),
        // "vollste Reihe zuerst" bleibt nur noch der Tie-Break darunter --
        // was knapp ist und JETZT angeboten wird, kommt vielleicht nie
        // wieder (PREREG_provocation.md §11: 74,1% Blocker "Farbe nicht im
        // Angebot"). Kleinerer `knappheit`-Wert (wenig verbleibend) gewinnt,
        // weil `besser` auf Tupel-`<` sortiert.
        let knappheit = color_index(m.take.color)
            .map(|i| verbleibend[i])
            .unwrap_or(i64::MAX); // TakeAction liefert nie Wild (kein ziehbarer Stein, tile.rs); defensiv.
        let kandidat = (0usize, knappheit, -fuellung, r as i32, m);
        let besser = match &best {
            None => true,
            Some((u, k, f, rr, _)) => {
                (kandidat.0, kandidat.1, kandidat.2, kandidat.3) < (*u, *k, *f, *rr)
            }
        };
        if besser {
            best = Some(kandidat);
        }
    }
    best.map(|(_, _, _, _, m)| crate::moves::Action::Stone(m))
}

// ── Stoerungs-Baustein (Nutzer-Auftrag, PREREG_opponent_disruption.md) ──────
//
// Dieselbe oeffentliche Zaehlung, die oben die eigene Vollendbarkeit prueft,
// beantwortet auch: welche Farbe braucht der GEGNER? Musterreihen-Farbe ist
// Spielregel (`PatternLine::color`), Kuppelzellen-Forderung ist
// `required_color_for` -- beides oeffentlich sichtbar, keine Vorhersage.

fn disruption_active_env() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_OPPONENT_DISRUPTION") {
        Err(_) => false,
        Ok(raw) => {
            let v = raw.trim();
            !v.is_empty() && v != "0"
        }
    })
}

/// Liest `MOSAIC_OPPONENT_DISRUPTION` einmalig (Prozess-Cache, Muster
/// `column_build::active_env`/`is_active`). Jeder nicht-leere Wert ausser
/// `"0"` schaltet die Stoerung ein. Default (unset) = AUS, reiner
/// Diagnose-Knopf, NIE im Gating (siehe `PREREG_opponent_disruption.md` §3).
fn disruption_active() -> bool {
    disruption_active_env()
}

/// Wie sehr braucht der GEGNER (aus Sicht von `aktueller_spieler`) jede der
/// 5 Normalfarben JETZT -- Summe aus (a) offenen Plaetzen seiner bereits
/// begonnenen Musterreihen (`PatternLine::color`/`spaces_left`, Spielregel:
/// eine Reihe ist auf GENAU eine Farbe festgelegt, sobald sie eine Fliese
/// traegt) und (b) offenen Kuppelzellen mit determinierter Normalfarben-
/// Forderung (`required_color`, `None` fuer Wild/Special -- diese
/// Einschraenkung auf "Zellen, die ueberhaupt eine Farbe fordern koennen"
/// ist die (implizite) Rolle der aktiven Wertungskriterien hier: nur
/// Normal-Zellen tragen eine Farbforderung, unabhaengig davon, welche 3 der
/// 8 Platten gezogen sind -- siehe `PREREG_opponent_disruption.md` §2 fuer
/// die explizite Begruendung dieser Vereinfachung).
///
/// Rein oeffentliche Buchhaltung -- `aktueller_spieler` sieht exakt das, was
/// auch ein menschlicher Mitspieler am Gegnerbrett abliest.
///
/// Der Musterreihen-Anteil allein steht als [`opponent_demand_acute`] zur
/// Verfuegung (PREREG_opponent_disruption_v2.md §4.1: der Kuppelraster-Anteil
/// ist eine Langfrist-Forderung, die sich ueber eine Runde kaum aendert; das
/// Rangkriterium des Stoerungs-Bausteins v2 nutzt deshalb nur den akuten
/// Teil). Diese Funktion delegiert an ihn -- ihr eigenes Ergebnis bleibt
/// unveraendert (Bestandsschutz fuer `disruption_preference`, per Test gesichert).
pub(crate) fn opponent_demand(state: &GameState, aktueller_spieler: usize) -> [i64; 5] {
    let mut bedarf = opponent_demand_acute(state, aktueller_spieler);
    let gegner_idx = 1 - aktueller_spieler;
    let Some(gegner) = state.players.get(gegner_idx) else {
        return bedarf; // defensiv, sollte bei genau 2 Spielern nie vorkommen.
    };
    for r in 0..6 {
        for spalte in 0..6 {
            let Some(sp) = gegner.dome_grid.get_space(r, spalte) else { continue };
            if sp.is_filled() {
                continue; // schon geliefert -- kein Bedarf mehr.
            }
            if let Some(c) = sp.required_color {
                if let Some(i) = color_index(c) {
                    bedarf[i] += 1;
                }
            }
        }
    }
    bedarf
}

// ── Stoerungs-Baustein v2 (PREREG_opponent_disruption_v2.md) ────────────────
//
// Drei reine Lesefunktionen fuer den Zaehlmodus (§5.2) bzw. spaeter den
// Tie-Break selbst (§4.1). Keine davon veraendert Zustand, keine wird vom
// Bestandspfad aufgerufen -- der abgelehnte v1-Pfad (`disruption_preference`)
// bleibt unberuehrt.

/// AKUTER Gegner-Bedarf je Farbe: nur die offenen Plaetze seiner bereits
/// BEGONNENEN Musterreihen (`PatternLine::color`/`spaces_left`, board.rs:40).
/// Das ist der Teil von [`opponent_demand`], der sich innerhalb einer Runde
/// tatsaechlich bewegt -- eine begonnene Reihe verlangt JETZT Nachschub,
/// waehrend eine offene Kuppelzelle noch viele Runden Zeit hat.
pub(crate) fn opponent_demand_acute(state: &GameState, aktueller_spieler: usize) -> [i64; 5] {
    let mut bedarf = [0i64; 5];
    let Some(gegner) = state.players.get(1 - aktueller_spieler) else {
        return bedarf; // defensiv, sollte bei genau 2 Spielern nie vorkommen.
    };
    for line in &gegner.pattern_lines {
        let Some(c) = line.color else { continue }; // leere Reihe -- keine Farbe festgelegt.
        if let Some(i) = color_index(c) {
            bedarf[i] += line.spaces_left() as i64;
        }
    }
    bedarf
}

/// Wie viele Fliesen dieser Zug auf die EIGENE Strafleiste legt.
///
/// KORREKTUR gegenueber PREREG_opponent_disruption_v2.md §3 (dort stand "0
/// fuer Bodenzuege", festgestellt in §9.6): ein Bodenzug legt ALLE genommenen
/// Fliesen auf die Strafleiste -- `0` wuerde Bodenzuege faelschlich als
/// schadensfrei durchwinken. Reihenzug: Ueberlauf wie `mcts.rs:636-638`
/// (`execution::execute_place` -> `PatternLine::add_tiles`, board.rs:56-67).
pub(crate) fn floor_line_growth(state: &GameState, spieler: usize, m: &Move) -> usize {
    let n = crate::mcts::tiles_taken(state, &m.take);
    let r = m.place.row_index;
    if !(0..=5).contains(&r) {
        return n; // Bodenzug: alles geht auf die Strafleiste.
    }
    let zeile = &state.players[spieler].pattern_lines[r as usize];
    n.saturating_sub(zeile.spaces_left())
}

/// Bewertung EINES Zuges fuer den Stoerungs-Baustein v2:
/// `(stoerwirkung, floor_line_growth)`.
///
/// `stoerwirkung = min(genommene Fliesen, akuter Gegner-Bedarf dieser Farbe)`
/// -- eine Farbe wegzunehmen hilft nur bis zu der Menge, die der Gegner
/// ueberhaupt noch braucht (PREREG §4.1; Modellierungs-Entscheidung, vorab
/// fixiert). `bedarf_akut` wird vom Aufrufer EINMAL je Entscheidung berechnet
/// und hereingereicht, nicht je Kandidat neu (gleiche Begruendung wie bei
/// `remaining_colors` in `preference_move_for_column`).
pub(crate) fn disruption_score(state: &GameState, m: &Move, bedarf_akut: &[i64; 5]) -> (i64, usize) {
    let n = crate::mcts::tiles_taken(state, &m.take) as i64;
    let bedarf = color_index(m.take.color).map(|i| bedarf_akut[i]).unwrap_or(0);
    (n.min(bedarf), floor_line_growth(state, state.current_player, m))
}

/// Kern von [`preference_move_for_column`], aber OHNE dessen Spalten-/
/// `required_color_for`-Filter: die Stoerung zielt auf IRGENDeine eigene
/// Platzierung der Zielfarbe (die Farbe wird dem Gegner damit entzogen,
/// unabhaengig davon, wo sie bei mir landet) -- Portierung des Tie-Breaks
/// ("vollste eigene Reihe zuerst, kleinste Reihe als Rest-Tie-Break"),
/// gleiche Begruendung wie dort ("kein Ueberlauf-Kriterium, `TakeAction`
/// traegt keine Stueckzahl"). Bodenzuege (`row_index` ausserhalb `0..=5`)
/// werden bewusst NICHT beruecksichtigt -- Stoerung soll nicht auf Kosten
/// der eigenen Strafleiste gehen (Nutzer-Vorgabe: "bei ~gleichwertigen
/// eigenen Zuegen"; Schadensbegrenzung bleibt Prioritaet vor Stoerung).
pub(crate) fn preference_move_for_color(state: &GameState, farbe: TileColor) -> Option<crate::moves::Action> {
    if state.phase != crate::state::Phase::Drafting || state.round_number > 4 {
        return None;
    }
    let player = &state.players[state.current_player];
    let moves = crate::validation::generate_valid_moves(state);
    let mut best: Option<(i32, i32, Move)> = None;
    for m in moves {
        if m.take.color != farbe {
            continue;
        }
        let r = m.place.row_index;
        if !(0..=5).contains(&r) {
            continue;
        }
        let r = r as usize;
        let zeile = &player.pattern_lines[r];
        let fuellung = zeile.tiles.len() as i32;
        let kandidat = (-fuellung, r as i32, m);
        let besser = match &best {
            None => true,
            Some((f, rr, _)) => (kandidat.0, kandidat.1) < (*f, *rr),
        };
        if besser {
            best = Some(kandidat);
        }
    }
    best.map(|(_, _, m)| crate::moves::Action::Stone(m))
}

/// Der Stoerungs-Vorzug selbst -- Aufrufstelle: `plate_builder::drafting_
/// vorzug` (`.or_else`-Zweig NACH dem aktiven Bauer, siehe dortiger
/// Kommentar und `PREREG_opponent_disruption.md` §2). `None` bei
/// ausgeschaltetem Knopf (Bestandsschutz), ausserhalb Runde 1..4, oder wenn
/// kein Gegner-Bedarf/kein passender eigener Zug existiert.
///
/// Zielfarben-Wahl: unter den Farben mit `bedarf > 0` die mit dem
/// KLEINSTEN `still_reachable_colors`-Wert (knappste zuerst) -- Gleichstand
/// nach hoechstem `bedarf`, dann nach Farbindex (stabil, bewusst KEINE
/// Streuung: die Stoerung soll deterministisch aus der Buchhaltung folgen,
/// nicht gewuerfelt sein).
pub(crate) fn disruption_preference(state: &GameState) -> Option<crate::moves::Action> {
    if !disruption_active() {
        return None;
    }
    if state.phase != crate::state::Phase::Drafting || state.round_number > 4 {
        return None;
    }
    let bedarf = opponent_demand(state, state.current_player);
    let erreichbar = still_reachable_colors(state, state.current_player);
    let mut ziel: Option<(i64, i64, usize)> = None; // (erreichbar, -bedarf, farbindex)
    for i in 0..5 {
        if bedarf[i] <= 0 {
            continue;
        }
        let kandidat = (erreichbar[i], -bedarf[i], i);
        let besser = match ziel {
            None => true,
            Some(z) => kandidat < z,
        };
        if besser {
            ziel = Some(kandidat);
        }
    }
    let (_, _, farbindex) = ziel?;
    let farbe = TileColor::NORMAL[farbindex];
    preference_move_for_color(state, farbe)
}
