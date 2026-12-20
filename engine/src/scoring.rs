//! Wertungsplatten (Endwertung) — Port von engine/scoring.py.
//!
//! 8 Wertungskriterien; zu Spielbeginn werden 3 (ohne sich ausschließende Paare)
//! gewählt und am Spielende nach der Tiling-Phase der 5. Runde gewertet.

use rand::seq::SliceRandom;
use rand::{Rng, RngExt};

use crate::board::PlayerBoard;
use crate::dome::{DomeSpace, SpaceType};
use crate::tile::TileColor;

// ── Wertungsplatten-Metadaten + Dispatch ────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScoringTile {
    pub id: usize,
    pub name: &'static str,
    pub description: &'static str,
    pub emoji: &'static str,
}

impl ScoringTile {
    /// Punkte dieser Wertungsplatte für das Spielerbrett.
    pub fn score(&self, player: &PlayerBoard) -> i32 {
        match self.id {
            0 => score_horizontal_rows(player),
            1 => score_vertical_rows(player),
            2 => score_diagonal_rows(player),
            3 => score_wild_fields(player),
            4 => score_outer_fields(player),
            5 => score_corner_tiles(player),
            6 => score_empty_special_fields(player),
            7 => score_colorful_rows(player),
            _ => 0,
        }
    }
}

/// Alle 8 Wertungsplatten (ID == Index).
pub const ALL_SCORING_TILES: [ScoringTile; 8] = [
    ScoringTile { id: 0, name: "Horizontale Reihen", description: "3 Pkt je vollständige horizontale Reihe (6 Fliesen)", emoji: "↔️" },
    ScoringTile { id: 1, name: "Vertikale Reihen", description: "7 Pkt je vollständige vertikale Reihe (6 Fliesen)", emoji: "↕️" },
    ScoringTile { id: 2, name: "Diagonale Reihen", description: "10 Pkt je vollständige Diagonale (max. 2×)", emoji: "↗️" },
    ScoringTile { id: 3, name: "Mehrfarbige Felder", description: "2 Pkt je Wildcard-Feld wenn ALLE belegt", emoji: "🌈" },
    ScoringTile { id: 4, name: "Äußere Felder", description: "1 Pkt je Fliese auf dem Rand der Kuppel", emoji: "⬜" },
    ScoringTile { id: 5, name: "Eckplatten", description: "3/8 Pkt je Eckkuppelplatte (obere/untere)", emoji: "🔲" },
    ScoringTile { id: 6, name: "Spezialfelder", description: "−3 Pkt je leeres Spezialfliesenfeld", emoji: "⭐" },
    ScoringTile { id: 7, name: "Farbenreiche Reihen", description: "4 Pkt je Reihe mit ≥5 verschiedenen Farben", emoji: "🎨" },
];

/// Wertungsplatte anhand der ID.
pub fn scoring_tile_by_id(id: usize) -> Option<&'static ScoringTile> {
    ALL_SCORING_TILES.iter().find(|t| t.id == id)
}

// ── Ausschluss-Paare ────────────────────────────────────────────────────────────

/// Sich gegenseitig ausschließende Wertungsplatten-Paare (höchstens eine je Paar).
pub const MUTUALLY_EXCLUSIVE_PAIRS: [(usize, usize); 4] = [
    (0, 7), // Horizontale Reihen ⟷ Farbenreiche Reihen
    (6, 3), // Spezialfelder      ⟷ Mehrfarbige Felder
    (4, 1), // Äußere Felder      ⟷ Vertikale Reihen
    (2, 5), // Diagonale Reihen   ⟷ Eckplatten
];

/// Partner-ID der ausschließenden Platte, falls vorhanden.
pub fn exclusion_partner(tile_id: usize) -> Option<usize> {
    for &(a, b) in &MUTUALLY_EXCLUSIVE_PAIRS {
        if tile_id == a {
            return Some(b);
        }
        if tile_id == b {
            return Some(a);
        }
    }
    None
}

/// True, wenn zwei IDs aus demselben Ausschluss-Paar gewählt wurden.
pub fn has_exclusion_conflict(tile_ids: &[usize]) -> bool {
    MUTUALLY_EXCLUSIVE_PAIRS
        .iter()
        .any(|&(a, b)| tile_ids.contains(&a) && tile_ids.contains(&b))
}

/// Wählt n Wertungsplatten zufällig, ohne zwei aus demselben Ausschluss-Paar.
/// Aus jedem Paar wird höchstens eine Seite in den Pool genommen.
pub fn sample_valid_scoring_ids<R: Rng + ?Sized>(n: usize, rng: &mut R) -> Vec<usize> {
    let mut pool: Vec<usize> = MUTUALLY_EXCLUSIVE_PAIRS
        .iter()
        .map(|&(a, b)| if rng.random_range(0..2) == 0 { a } else { b })
        .collect();

    // Platten ohne Paar ebenfalls aufnehmen (aktuell sind alle 8 gepaart).
    let paired: Vec<usize> = MUTUALLY_EXCLUSIVE_PAIRS
        .iter()
        .flat_map(|&(a, b)| [a, b])
        .collect();
    for t in ALL_SCORING_TILES.iter() {
        if !paired.contains(&t.id) {
            pool.push(t.id);
        }
    }

    pool.shuffle(rng);
    pool.truncate(n.min(pool.len()));
    pool
}

// ── Endwertung ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoringDetail {
    pub id: usize,
    pub name: &'static str,
    pub emoji: &'static str,
    pub description: &'static str,
    pub score: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EndScoring {
    pub details: Vec<ScoringDetail>,
    pub total: i32,
}

/// Endwertung eines Spielers für die gewählten Wertungsplatten.
pub fn calculate_end_scoring(player: &PlayerBoard, tile_ids: &[usize]) -> EndScoring {
    let mut result = EndScoring::default();
    for &tid in tile_ids {
        let tile = match scoring_tile_by_id(tid) {
            Some(t) => t,
            None => continue,
        };
        let pts = tile.score(player);
        result.details.push(ScoringDetail {
            id: tile.id,
            name: tile.name,
            emoji: tile.emoji,
            description: tile.description,
            score: pts,
        });
        result.total += pts;
    }
    result
}

/// Stetiger Ersatz für [`calculate_end_scoring`], gedacht für die MCTS-Blatt-
/// bewertung (NICHT für die echte Endwertung!): die "Alles-oder-nichts"-Platten
/// (0 Horizontale/1 Vertikale/2 Diagonale Reihen, 3 Mehrfarbige Felder,
/// 5 Eckplatten, 7 Farbenreiche Reihen) geben bei Teilfüllung einen quadratisch
/// skalierten Teil-Bonus statt hartem 0 — bei voller Füllung fällt die Formel
/// exakt auf den echten Punktwert von `calculate_end_scoring` zurück (ersetzt
/// diese Funktion also, statt sie zu ergänzen — keine Doppelzählung möglich).
/// Additive Platten (4 Äußere Felder, 6 Spezialfelder) bleiben unverändert
/// linear, die brauchen keinen Fortschritts-Ersatz. Der Exponent 2 bevorzugt
/// EINE fast fertige Linie/Ecke gegenüber vielen halbfertigen (verhindert
/// Verzetteln der Suche über zu viele Baustellen).
pub fn scoring_progress(player: &PlayerBoard, tile_ids: &[usize]) -> f64 {
    let sf = player_scoring_features(player);
    let mut total = 0.0;
    for &id in tile_ids {
        total += match id {
            0 => sf.row_fill.iter().map(|&f| (f as f64 / 6.0).powi(2)).sum::<f64>() * 3.0,
            1 => sf.col_fill.iter().map(|&f| (f as f64 / 6.0).powi(2)).sum::<f64>() * 7.0,
            2 => sf.diag_fill.iter().map(|&f| (f as f64 / 6.0).powi(2)).sum::<f64>() * 10.0,
            3 => (sf.wild_filled as f64 / sf.wild_total.max(1) as f64).powi(2)
                * 2.0
                * sf.wild_total as f64,
            4 => sf.border_fill as f64,
            5 => {
                (sf.corner_fill[0] as f64 / 4.0).powi(2) * 3.0
                    + (sf.corner_fill[1] as f64 / 4.0).powi(2) * 3.0
                    + (sf.corner_fill[2] as f64 / 4.0).powi(2) * 8.0
                    + (sf.corner_fill[3] as f64 / 4.0).powi(2) * 8.0
            }
            6 => -3.0 * sf.special_empty as f64,
            7 => sf.row_colors.iter().map(|&c| (c as f64 / 5.0).powi(2)).sum::<f64>() * 4.0,
            _ => 0.0,
        };
    }
    total
}

/// Parametrisierte Schwester von [`scoring_progress`] -- ABSICHTLICH eine
/// EIGENE Funktion, nicht `scoring_progress` selbst um einen `alpha`-
/// Parameter erweitert. `scoring_progress` haengt an `mcts.rs::player_total`,
/// dem Heuristik-Blattwert, der den Elo-Anker der gesamten Projekt-Historie
/// bildet -- jede Aenderung an dessen Zahlenwert (auch nur eine Verzweigung,
/// die bei `alpha=2.0` bitgleich dasselbe Ergebnis liefern SOLLTE) wuerde die
/// Elo-Historie entwerten, weil sie nicht mehr beweisbar an derselben Formel
/// haengt. Der Anker-Schutz entsteht hier daher durch KONSTRUKTION (zwei
/// getrennte Funktionen, `scoring_progress` unveraendert) statt durch eine
/// Bedingung innerhalb einer gemeinsamen Funktion -- und selbst wenn man eine
/// solche Bedingung wollte: `f.powi(2)` und `f.powf(2.0)` sind NICHT
/// garantiert bitgleich (verschiedene Implementierungen, siehe Rust-Doku zu
/// `powf`/`powi`), ein `if alpha == 2.0 { powi } else { powf }`-Zweig waere
/// also selbst schon eine (wenn auch winzige) Verhaltensaenderung gegenueber
/// dem Bestand.
///
/// Inhaltlich identische Struktur zu `scoring_progress`, aber `.powf(alpha)`
/// statt `.powi(2)` fuer die KONJUNKTIVEN Geometrien (0 Reihen, 1 Spalten,
/// 2 Diagonalen, 3 Mehrfarbige Felder, 5 Eckplatten, 7 Farbenreiche Reihen).
/// `alpha > 1` verstaerkt die Praemie fuer EINE fast vollstaendige Linie/Ecke
/// gegenueber vielen halbfertigen (Buendelung), `alpha = 1` macht die
/// Formel linear in der Fuellung (keine Buendelungs-Praemie mehr), siehe
/// Test `scoring_progress_alpha_rewards_bundling_when_alpha_above_one`.
///
/// Kriterium 4 (`border_fill`) und 6 (`-3 * special_empty`) bleiben LINEAR
/// (kein Exponent) -- das ist keine Wahl, sondern exakt: beide zahlen PRO
/// FELD, nicht pro vollstaendigem Satz, es gibt also gar keine "Teilerfuellung
/// eines Satzes", die ein Exponent ueberhaupt modulieren koennte.
/// MESSUNG 2026-08-11 zur Erreichbarkeit der Kriterien -- als DOKUMENTATION,
/// nicht als Einstellwert. Heuristik-Referenz (`plate_head_reference_run_heuristic`,
/// 400 Partien, `logs/kalibrierung_alle_kriterien.log`), also ein Spieler der die
/// Abschluesse ANSPIELT (der Champion-Korpus taugt nicht: dort misst die Rate sein
/// Defizit, nicht die Erreichbarkeit):
///
///   Kriterium        n     Rate   Ereignisse
///   Joker (3)      800   0,4300   344
///   Ecken (5)    3 200   0,2847   911
///   Reihen (0)   4 800   0,0552   265
///   Spalten (1)  4 800   0,0225   108
///   Farbreihen(7)4 800   0,0160    77
///   Diagonalen(2)1 600   0,0025     4   <- zu wenige Ereignisse fuer eine Aussage
///
/// **WARUM DARAUS KEIN alpha ABGELEITET WIRD**: gesucht waere `Mittel(x^alpha) =
/// Rate`. Eine ABGESCHLOSSENE Linie hat x = 1, und `1^alpha = 1` fuer jedes alpha
/// -- also ist `Mittel(x^alpha)` immer mindestens der Anteil der abgeschlossenen
/// Faelle, und das IST die Rate; jeder Teilfall kommt echt positiv dazu. Damit gilt
/// `Mittel(x^alpha) > Rate` fuer JEDES alpha, die Gleichung hat keine Loesung.
/// `(fill/kap)^alpha` kann fuer kein alpha eine kalibrierte Wahrscheinlichkeit sein.
///
/// Konsequenz (Nutzer-Entscheid 2026-08-11): **die Injektion ist der LENKER, der
/// Ownership-Kopf der SCHAETZER.** Ein Lenker darf verzerrt sein, das ist seine
/// Funktion. Die Zahlen oben sind die Vergleichsbasis, an der spaeter zu sehen ist,
/// ob der Kopf bessere Wahrscheinlichkeiten liefert als die Faustformel.
/// [`scoring_progress_alpha`] mit EINEM EXPONENTEN JE KRITERIUM (Nutzer-Vorgabe
/// 2026-08-11: *"das globale alpha macht für mich keinen sinn. wir wollen ja alpha
/// pro wertungsplatte seperat festlegen"*).
///
/// `alphas[c]` gilt fuer Kriterium `c`. `round_gain` hebt ALLE Exponenten ueber die
/// Runden linear an -- `alpha_c(r) = alphas[c] * (1 + round_gain * (r-1)/4)`, also
/// spaeter steiler. `round_gain = 0` (Default) = keine Rundenabhaengigkeit.
///
/// Die additiven Kriterien 4 (Randfelder) und 6 (Spezialfelder) tragen ohnehin
/// keinen Exponenten -- ihr Eintrag ist ohne Wirkung.
///
/// Bewusst als DUENNE Huelle ueber `scoring_progress_alpha`, je Kriterium einzeln
/// aufgerufen, damit die Formel nicht auseinanderlaufen kann. Preis:
/// `player_scoring_features` laeuft einmal je aktivem Kriterium (bei 3 Platten also
/// 3x) -- ein Gang ueber 36 Felder gegen einen Netz-Vorwaertslauf im selben Blatt.
pub fn scoring_progress_per_criterion(
    player: &PlayerBoard,
    tile_ids: &[usize],
    alphas: &[f64; 8],
    round_number: u32,
    round_gain: f64,
) -> f64 {
    let t = ((round_number.clamp(1, 5) - 1) as f64) / 4.0;
    tile_ids
        .iter()
        .map(|&id| {
            let a = alphas[id.min(7)] * (1.0 + round_gain * t);
            scoring_progress_alpha(player, &[id], a)
        })
        .sum()
}

pub fn scoring_progress_alpha(player: &PlayerBoard, tile_ids: &[usize], alpha: f64) -> f64 {
    let sf = player_scoring_features(player);
    let mut total = 0.0;
    for &id in tile_ids {
        total += match id {
            0 => sf.row_fill.iter().map(|&f| (f as f64 / 6.0).powf(alpha)).sum::<f64>() * 3.0,
            1 => sf.col_fill.iter().map(|&f| (f as f64 / 6.0).powf(alpha)).sum::<f64>() * 7.0,
            2 => sf.diag_fill.iter().map(|&f| (f as f64 / 6.0).powf(alpha)).sum::<f64>() * 10.0,
            3 => (sf.wild_filled as f64 / sf.wild_total.max(1) as f64).powf(alpha)
                * 2.0
                * sf.wild_total as f64,
            4 => sf.border_fill as f64,
            5 => {
                (sf.corner_fill[0] as f64 / 4.0).powf(alpha) * 3.0
                    + (sf.corner_fill[1] as f64 / 4.0).powf(alpha) * 3.0
                    + (sf.corner_fill[2] as f64 / 4.0).powf(alpha) * 8.0
                    + (sf.corner_fill[3] as f64 / 4.0).powf(alpha) * 8.0
            }
            // Kriterium 6 BEWUSST 0 hier -- es wird von `unlock_progress_beta`
            // gehalten (Nutzer-Spezifikation 2026-08-11: "wenn die
            // wertungsplatte aktiv ist -3 fuer nicht belegte felder ... fuer
            // belegte Spezialfliesen 1..6 in abhaengigkeit der Reihe.
            // Beruecksichtigung von gestuftem Freischaltterm").
            //
            // WARUM NICHT BEIDE: waeren `MOSAIC_WERTUNG_SHAPING_W` und
            // `MOSAIC_UNLOCK_SHAPING_W` gleichzeitig > 0, wuerde der
            // Spezialfeld-Abzug DOPPELT in den Blattwert eingehen -- einmal
            // hier und einmal dort. Der Fehler war eingebaut und ist beim
            // Beantworten der Nutzer-Frage "hast du das fuer alle
            // wertungsplatten beruecksichtigt" aufgefallen.
            //
            // Der ANKER `scoring_progress` (oben, Zeile ~178) behaelt seinen
            // Kriterium-6-Term unveraendert -- er ist eine andere Funktion mit
            // anderem Aufrufer (`mcts.rs:82`, Heuristik) und darf sich nicht
            // bewegen.
            6 => 0.0,
            7 => sf.row_colors.iter().map(|&c| (c as f64 / 5.0).powf(alpha)).sum::<f64>() * 4.0,
            _ => 0.0,
        };
    }
    total
}

/// Gestufter Freischalt-Fortschritt fuer den Kuppel-Bonus (Nutzer-Auftrag
/// 2026-08-10, Messlage `evaluations/watchlist_v20_interim_review.md` Abschnitt
/// 2: Mensch 10,3 Spezialpunkte/Partie gegen KI 1,3 -- ~62 % der gesamten
/// Endpunkte-Luecke). Verifiziert am Code (nicht angenommen), drei Fragen:
///
/// 1. Feldtyp: `SpaceType::Special` (`dome.rs`), eigenes Flag `placed_special`
///    -- getrennt von `SpaceType::Wild`.
/// 2. Freischaltbedingung: `DomeTile::try_unlock_special` -- exakt "alle 3
///    ANDEREN Spaces DESSELBEN Slots gefuellt" (`other_filled`-Check dort,
///    `i == sp_idx || s.is_filled()` fuer alle 4 Indizes). Kein Slot-
///    uebergreifender Bezug.
/// 3. Punktwert -- KORRIGIERT (erster Versuch war falsch, siehe unten):
///    ZWEI unabhaengige Punktquellen, nicht eine.
///
/// ## Zwei unabhaengige Punktquellen (Nutzer-Korrektur 2026-08-11)
///
/// Erster Versuch las `DomeTile::bonus_points` als Punktwert. Falsch: laut
/// Kommentar an derselben Stelle in `dome.rs` ist `bonus_points` NUR der
/// Special(&gt;0)-gegen-Wild(=0)-Diskriminator (`is_special_type`), kein
/// Punkt-Award -- fiel nicht auf, weil alle 9 Special-Platten `bonus_points=3`
/// tragen.
///
/// - **Kuppel-Bonus (GRUNDWERTUNG, live beim Legen des weissen Steins)**:
///   `round_end.rs::check_special_trigger` -- `pattern_row = slot_row*2 +
///   sp_idx/2`, `bonus = pattern_row + 1`, also **1..6 je Rasterreihe**
///   (`docs/engine_manual.md` Abschnitt 5: "bringt sofort Punkte entsprechend
///   der Reihe (1 bis 6)"). Zahlt IMMER, unabhaengig von `scoring_tile_ids`.
///   Das ist die Quelle fuer den `n_s`-Fortschrittsteil unten.
/// - **Wertungsplatte 6 (ENDWERTUNG, `scoring_progress`/`wertung_progress_
///   alpha`)**: FLACH `-3` je leerem Spezialfeld, KEIN Rasterreihen-Bezug
///   (`docs/engine_manual.md`, Platte Nr. 7 der 8 Wertungsplatten: "-3 Pkt.
///   je leer gebliebenem Spezialfeld") -- zahlt NUR, wenn `6` in `tile_ids`
///   liegt. Bleibt UNVERAENDERT flach, siehe Test
///   `unlock_progress_beta_criterion6_addend_is_row_independent`.
///
/// Nebenbefund (separat berichtet, hier NICHT behoben): `board.rs::
/// PlayerBoard::place_special_tile` gibt `dome.bonus_points` (=3) zurueck --
/// inkonsistent zum echten Live-Pfad oben. Hat aber KEINEN Aufrufer im
/// gesamten Crate (kein PyO3-Binding, kein interner Call) -- toter Code,
/// kein aktiver Regelfehler.
///
/// Formel, JE SLOT EINZELN gebucht (nicht ueber das Brett gepoolt -- ein
/// Slot mit 2 von 3 vorbereitenden Feldern ist bei `beta>1` mehr wert als
/// zwei Slots mit je 1, siehe Test `unlock_progress_beta_is_booked_per_slot_
/// not_pooled`): fuer jeden Slot mit einem Special-Space --
///   - `wert_s = (slot_row*2 + sp_idx/2) + 1` (1..6, die Rasterreihe, exakt
///     wie `check_special_trigger`).
///   - bereits gefuellt   -> volle Gutschrift `wert_s`.
///   - sonst              -> `wert_s * (n_s/3)^beta`, `n_s` = Zahl der
///     gefuellten NICHT-Special-Spaces dieses Slots (0..3).
/// UNGEGATET (kein `tile_ids`-Check fuer diesen Teil) -- der Kuppel-Bonus
/// zahlt beim Legen des weissen Steins IMMER, unabhaengig von den am
/// Spielstart gezogenen Wertungsplatten (das ist ein Spielzug-Bonus, keine
/// Wertungsplatte). Kriterium 6 (`-3 * special_empty`, dieselbe Definition
/// wie in `scoring_progress`/`scoring_progress_alpha`) kommt ZUSAETZLICH
/// dazu, aber NUR wenn `6` in `tile_ids` liegt -- das ist die tatsaechliche
/// Wertungsplatte und bleibt an ihre Auswahl gebunden, UND bleibt flach
/// (keine Rasterreihen-Gewichtung -- das ist eine andere Regel als der
/// Bonus-Anteil, siehe oben).
pub fn unlock_progress_beta(player: &PlayerBoard, tile_ids: &[usize], beta: f64) -> f64 {
    let mut total = 0.0;
    for sr in 0..3 {
        for sc in 0..3 {
            let Some(tile) = &player.dome_grid.dome_slots[sr][sc] else { continue };
            let Some(sp_idx) = tile.special_space_idx() else { continue };
            let rasterreihe = sr * 2 + sp_idx / 2; // 0..5, wie check_special_trigger
            let wert = (rasterreihe + 1) as f64; // 1..6
            if tile.spaces[sp_idx].is_filled() {
                total += wert;
            } else {
                let n_s = tile
                    .spaces
                    .iter()
                    .enumerate()
                    .filter(|&(i, sp)| i != sp_idx && sp.is_filled())
                    .count() as f64;
                total += wert * (n_s / 3.0).powf(beta);
            }
        }
    }
    if tile_ids.contains(&6) {
        let sf = player_scoring_features(player);
        total += -3.0 * sf.special_empty as f64;
    }
    total
}

// ── Erwartete Plattenpunkte aus dem Ownership-Kopf ──────────────────────────────
//
// `PREREG_ownership_consumer.md` §2, Verbraucher 1 (Drafting). Reine Formel,
// KEIN Netz-Aufruf und kein Env-Var-Zugriff -- die Wahrscheinlichkeiten kommen
// als fertiger `[f64; 36]` herein (der Verbraucher in `net_mcts.rs` rechnet die
// rohen Kopf-Logits per Sigmoid um und waehlt die Spielerhaelfte). Bewusst HIER
// statt in `net_mcts.rs`: es ist Wertungsgeometrie, sie gehoert neben die
// Wertung, und sie ist so mit einem KUENSTLICHEN Ownership-Vektor testbar,
// ohne ein ONNX-Modell zu laden.

/// Breite EINER Spielerhaelfte des Ownership-Kopfs: 3x3 Slots x 4 Spaces.
pub const OWNERSHIP_FIELDS: usize = 36;

/// Feldindex im Ownership-Vektor fuer (Slot-Zeile, Slot-Spalte, Space-Index).
///
/// ABGELESEN, NICHT HERGELEITET (`PREREG_ownership_consumer.md` §6): der
/// Label-Bauer `neural_net.py::_ownership_from_dome` (Zeile 882-897) laeuft
/// `for sr in 0..3 { for sc in 0..3 { for si in 0..4 { out.push(..) } } }`,
/// also **slot_row-major, dann slot_col, dann space_index** -- Index =
/// `sr*12 + sc*4 + si`. Der Docstring dort nennt genau diese Reihenfolge
/// ("Reihenfolge slot_row-major, dann space_index").
pub fn ownership_field_index(slot_row: usize, slot_col: usize, space_idx: usize) -> usize {
    slot_row * 12 + slot_col * 4 + space_idx
}

/// Feldindex im Ownership-Vektor fuer eine Position `(r, c)` des 6x6-Rasters.
///
/// Umkehrung der Rasterabbildung aus [`build_grid`] (Zeile 493:
/// `grid[sr*2 + si/2][sc*2 + si%2]`, identisch in
/// `neural_net.py::_dome_grids_from_dome`): `sr = r/2`, `sc = c/2`,
/// `si = (r%2)*2 + (c%2)`.
pub fn ownership_index_for_grid(r6: usize, c6: usize) -> usize {
    ownership_field_index(r6 / 2, c6 / 2, (r6 % 2) * 2 + (c6 % 2))
}

/// Anzahl der Konjunktions-Atome je Spieler im 140er-Ownership-Kopf.
/// ABGELESEN aus `config.py:117` (`CONJUNCTIONS_PER_PLAYER = 34`) und der
/// Index-Liste im Docstring von `neural_net.py::_conjunctions_from_dome` --
/// NICHT hergeleitet. Der Test `conjunction_atom_ranges_match_label_builder`
/// haelt die Zuordnung gegen die dortige Reihenfolge fest.
pub const CONJUNCTION_ATOMS: usize = 34;

/// Atom-Bereiche je Kriterium, in der Reihenfolge des Label-Bauers:
/// 0..6 Reihen (+3) · 6..12 Spalten (+7) · 12..14 Diagonalen (+10) ·
/// 14..18 Eckplatten (3/3/8/8) · 18 alle Jokerfelder · 19..25 farbenreiche
/// Reihen (+4) · 25..34 LAYOUT (`P(Slot traegt Jokerplatte)`, kein Kriterium).
pub const ATOMS_ROWS: (usize, usize)      = (0, 6);
pub const ATOMS_COLUMNS: (usize, usize)   = (6, 12);
pub const ATOMS_DIAGONALS: (usize, usize) = (12, 14);
pub const ATOMS_CORNERS: (usize, usize)   = (14, 18);
pub const ATOM_WILD_ALL: usize            = 18;
pub const ATOMS_COLORFUL: (usize, usize)  = (19, 25);
pub const ATOMS_LAYOUT: (usize, usize)    = (25, 34);

/// Eckplatten-Punktwerte in der Atom-Reihenfolge der Slots
/// (0,0) (0,2) (2,0) (2,2) -- identisch zu [`expected_plate_points`].
const CORNER_POINTS: [f64; 4] = [3.0, 3.0, 8.0, 8.0];

/// Wie [`expected_plate_points`], aber die KONJUNKTIVEN Kriterien kommen aus
/// den GELERNTEN Konjunktions-Ausgaengen statt aus dem Produkt der
/// Feld-Randwahrscheinlichkeiten (`PREREG_conjunction_terms.md` par.4.1).
///
/// WARUM (gemessen, nicht hergeleitet): das Produkt ueber sechs Faktoren < 1
/// kollabiert. In Tor C par.16.3 ist die Rangfolge der Plattenzuwaechse ueber
/// die Kriterien exakt die Rangfolge der Marginalwerte -- das Kriterium mit der
/// KURZEN Kette (Joker) bewegt sich, die mit sechs Feldern (Spalten,
/// Diagonalen) nicht. Der Kopf schaetzt die Konjunktionen direkt.
///
/// AUFTEILUNG, bewusst nicht "alles umstellen":
/// - **konjunktiv** (k0, k1, k2, k3, k5, k7) -> Atome. Nur hier kollabiert das
///   Produkt, nur hier bringt der Umzug etwas.
/// - **additiv** (k4 Randfelder, k6 Spezialfelder) -> weiter `p_own`. Dort ist
///   `SUM p * punkte` EXAKT; ein Umzug auf geschaetzte Konjunktionen waere eine
///   Verschlechterung.
///
/// Zwei Stellen sind mehr als Umsortieren:
/// - **k3** bekommt seinen zustandsabhaengigen Punktwert `2 * wild_total`
///   erstmals GESCHAETZT (`2 * SUM(Layout-Atome)`) statt aus den bereits
///   GELEGTEN Slots gezaehlt. Die alte Zaehlung unterschaetzt frueh im Spiel
///   systematisch. Geprueft: Wild-Slots und Wild-Felder stimmen 1:1 ueberein,
///   die Summe ist also der richtige Schaetzer (Prereg par.5b).
/// - **k7** wird ueberhaupt erst darstellbar -- aus Feldlabels ist "Reihe hat
///   >= 5 Farben" prinzipiell nicht ableitbar.
///
/// VORBEHALT, gemessen (Prereg par.5, par.5a): der Kopf RANGIERT gut
/// (AUC 0,83-0,91) und KALIBRIERT schlecht (Brier nur 8-14 % unter der
/// Grundrate, ueber 0,5 ueberschaetzt er). Diese Funktion benutzt die
/// Wahrscheinlichkeit als WERT und erbt das.
///
/// STAND 2026-08-17: die dafuer geplante nachgelagerte Platt-Korrektur je
/// Atomgruppe ist ZURUECKGESTELLT (nicht verworfen -- Wiedervorlage beim
/// ersten plattenbewussten Champion, Ausloeser in STATUS.md). Gemessen
/// (`tools/probes/conjunction_marginal_normal_play.py`, b19_best, 3000
/// Bretter) ist der Versatz des Kopf-Mittelwerts gegen die tatsaechliche Rate
/// im normalen Spiel klein: k1 0,35 Log-Odds, k0/k5/k3/k7 praktisch null. Die
/// Fehlkalibrierung sitzt im OBEREN Bereich, das ist eine Steigungsfrage
/// (B != 1), die ein Versatz nicht behebt. Dazu kommt: die Normalspiel-Rate
/// stammt von Netzen, die die Platten nicht beachten -- darauf zu kalibrieren
/// wuerde dem Projektziel entgegenarbeiten. Einzelheiten in STATUS.md.
pub fn expected_plate_points_conj(
    player: &PlayerBoard,
    p_own: &[f64; OWNERSHIP_FIELDS],
    p_conj: &[f64; CONJUNCTION_ATOMS],
    tile_ids: &[usize],
) -> [f64; 8] {
    let mut out = [0.0f64; 8];
    let summe = |(a, b): (usize, usize)| -> f64 { p_conj[a..b].iter().sum() };

    for &id in tile_ids {
        match id {
            0 => out[0] = summe(ATOMS_ROWS) * 3.0,
            1 => out[1] = summe(ATOMS_COLUMNS) * 7.0,
            2 => out[2] = summe(ATOMS_DIAGONALS) * 10.0,
            // Punktwert geschaetzt statt gezaehlt: 2 * E[wild_total].
            3 => out[3] = p_conj[ATOM_WILD_ALL] * 2.0 * summe(ATOMS_LAYOUT),
            // ADDITIV -- unveraendert aus den Feldlabels.
            4 | 6 => {
                let bestand = expected_plate_points(player, p_own, &[id]);
                out[id] = bestand[id];
            }
            5 => {
                let (a, _) = ATOMS_CORNERS;
                out[5] = (0..4).map(|i| p_conj[a + i] * CORNER_POINTS[i]).sum();
            }
            7 => out[7] = summe(ATOMS_COLORFUL) * 4.0,
            _ => {}
        }
    }
    out
}


/// Erwartete Plattenpunkte je Kriterium aus einer Ownership-Karte.
///
/// `E_k = SUM_{Geometrie g von k} punkte_k * PROD_{Feld f in g} p_own(f)` fuer
/// die KONJUNKTIVEN Kriterien, `SUM_f p*punkte` fuer die ADDITIVEN 4 und 6
/// (`PREREG_ownership_consumer.md` §2). Nur Kriterien aus `tile_ids` liefern
/// einen Wert, alle uebrigen Stellen bleiben 0,0 -- gleiche Gatung wie die
/// echte Endwertung ([`calculate_end_scoring`]): eine nicht gezogene
/// Wertungsplatte zahlt nicht.
///
/// Die Punktwerte sind DIESELBEN wie in den `score_*`-Funktionen unten
/// (3 / 7 / 10 / 2*wild_total / +1 / 3,3,8,8 / -3 / --). Nachweis, dass die
/// Formel bei `p == 1` exakt in die harte Endwertung faellt: Test
/// `expected_plate_points_at_p_one_matches_calculate_end_scoring`.
///
/// **Kriterium 7 (farbenreiche Reihen) bleibt 0** -- es kann laut
/// `neural_net.py:958` NICHT aus `ownership` kommen ("das Ziel dort ist
/// belegt/leer ohne Farbe"), siehe `PREREG_ownership_consumer.md` §6. Ein
/// Gewicht auf Stelle 7 ist damit wirkungslos, nicht falsch.
///
/// Kriterium 3 (Jokerfelder) und 6 (Spezialfelder) brauchen zusaetzlich das
/// BRETT, weil erst dort steht, WELCHE Felder Joker-/Spezialfelder sind
/// (`SpaceType`). Ein Slot, der noch gar nicht liegt, traegt fuer diese beiden
/// Kriterien nichts bei -- exakt die Konvention von [`score_wild_fields`]/
/// [`score_empty_special_fields`], die ebenfalls nur ueber die GELEGTEN
/// Kacheln laufen ([`collect_spaces`]).
pub fn expected_plate_points(
    player: &PlayerBoard,
    p_own: &[f64; OWNERSHIP_FIELDS],
    tile_ids: &[usize],
) -> [f64; 8] {
    let mut out = [0.0f64; 8];
    let p = |r: usize, c: usize| p_own[ownership_index_for_grid(r, c)];

    for &id in tile_ids {
        match id {
            // Horizontale Reihen: 6 Geometrien a 6 Felder, +3 je vollstaendige.
            0 => {
                out[0] = (0..6).map(|r| (0..6).map(|c| p(r, c)).product::<f64>()).sum::<f64>() * 3.0;
            }
            // Vertikale Reihen: +7.
            1 => {
                out[1] = (0..6).map(|c| (0..6).map(|r| p(r, c)).product::<f64>()).sum::<f64>() * 7.0;
            }
            // Diagonalen (i,i) und (i,5-i): +10 je.
            2 => {
                let d0: f64 = (0..6).map(|i| p(i, i)).product();
                let d1: f64 = (0..6).map(|i| p(i, 5 - i)).product();
                out[2] = (d0 + d1) * 10.0;
            }
            // Jokerfelder: ALLE Joker-Spaces belegt -> 2 * Anzahl Joker-Spaces.
            3 => {
                let mut prod = 1.0f64;
                let mut total = 0usize;
                for (sr, sc, si, sp) in dome_spaces(player) {
                    if sp.space_type == SpaceType::Wild {
                        total += 1;
                        prod *= p_own[ownership_field_index(sr, sc, si)];
                    }
                }
                out[3] = if total == 0 { 0.0 } else { prod * 2.0 * total as f64 };
            }
            // Randfelder: ADDITIV, +1 je belegtem Randfeld des 6x6-Rasters.
            4 => {
                let mut s = 0.0f64;
                for r in 0..6 {
                    for c in 0..6 {
                        if r == 0 || r == 5 || c == 0 || c == 5 {
                            s += p(r, c);
                        }
                    }
                }
                out[4] = s;
            }
            // Eckplatten: alle 4 Spaces des Eckslots -> 3/3/8/8.
            5 => {
                let mut s = 0.0f64;
                for (&(sr, sc), &pts) in
                    [(0usize, 0usize), (0, 2), (2, 0), (2, 2)].iter().zip([3.0f64, 3.0, 8.0, 8.0].iter())
                {
                    let prod: f64 = (0..4).map(|si| p_own[ownership_field_index(sr, sc, si)]).product();
                    s += prod * pts;
                }
                out[5] = s;
            }
            // Spezialfelder: ADDITIV und NEGATIV, -3 je LEER gebliebenem
            // Spezialfeld -> Erwartungswert -3 * SUM (1 - p).
            6 => {
                let mut s = 0.0f64;
                for (sr, sc, si, sp) in dome_spaces(player) {
                    if sp.space_type == SpaceType::Special {
                        s += 1.0 - p_own[ownership_field_index(sr, sc, si)];
                    }
                }
                out[6] = -3.0 * s;
            }
            // 7: nicht aus ownership ableitbar, siehe Funktionskommentar.
            _ => {}
        }
    }
    out
}

/// Marginaler Plattenwert JE FELD aus einer Ownership-Karte -- Verbraucher 2
/// (Tiling), `PREREG_ownership_consumer.md` §3:
///
/// ```text
/// wert(f) = SUM_k gew_k * ( [E_k mit p_own(f):=1] - E_k )
/// ```
///
/// "Was waere dieses Feld wert, wenn es am Spielende sicher belegt ist?" Fuer
/// die konjunktiven Kriterien faellt das automatisch auf
/// `punkte_k * PROD ueber die UEBRIGEN Felder der Geometrie` -- der Wert eines
/// Feldes steigt also, je voller seine Spalte/Diagonale/Ecke schon ist, und
/// faellt auf 0, sobald ein ANDERES Feld derselben Geometrie tot ist (`p ~ 0`).
/// Genau diese Zielwechsel-Logik ist der Zweck des Terms.
///
/// KEINE zweite Formel: der Wert wird als DIFFERENZ zweier
/// [`expected_plate_points`]-Auswertungen gebildet, nicht per Hand je
/// Kriterium abgeleitet. Eine handgeschriebene "PROD ueber die uebrigen
/// Felder"-Variante waere schneller, aber eine zweite Wahrheit, die von der
/// Drafting-Seite wegdriften kann -- und der Aufwand ist irrelevant: die
/// Funktion laeuft EINMAL je Tiling-Zug (37 Auswertungen a 36 Felder), waehrend
/// der Tiling-Stichentscheid daneben bis zu `MAX_TILING_LEAVES` NETZ-
/// Vorwaertspaesse kostet.
///
/// Alle Werte sind bei `gew_k >= 0` nicht-negativ: jedes `E_k` ist in jedem
/// `p_own(f)` monoton steigend (Produkte und Summen nicht-negativer Faktoren;
/// Kriterium 6 zaehlt `-3 * (1 - p)`, steigt mit `p` also ebenfalls).
///
/// `gew` teilt sich bewusst die Acht-Stellen-Semantik der uebrigen
/// Kriteriengewichte (Aufrufer: `tiling_solver::ownership_marginals` reicht
/// `MOSAIC_TILING_PLATTEN_GEW` durch). Stelle 7 ist wirkungslos, weil
/// [`expected_plate_points`] fuer Kriterium 7 immer 0 liefert.
pub fn marginal_plate_points(
    player: &PlayerBoard,
    p_own: &[f64; OWNERSHIP_FIELDS],
    tile_ids: &[usize],
    gew: &[f64; 8],
) -> [f64; OWNERSHIP_FIELDS] {
    let gewichtet = |e: &[f64; 8]| -> f64 {
        (0..8).filter(|&k| gew[k] != 0.0).map(|k| gew[k] * e[k]).sum()
    };
    let basis = gewichtet(&expected_plate_points(player, p_own, tile_ids));
    let mut out = [0.0f64; OWNERSHIP_FIELDS];
    for (f, slot) in out.iter_mut().enumerate() {
        let mut mit = *p_own;
        mit[f] = 1.0;
        *slot = gewichtet(&expected_plate_points(player, &mit, tile_ids)) - basis;
    }
    out
}

/// Alle Spaces der GELEGTEN Kuppelkacheln mit ihren Koordinaten
/// `(slot_row, slot_col, space_idx, space)` -- wie [`collect_spaces`], aber
/// mit Position (die [`expected_plate_points`] fuer den Feldindex braucht).
fn dome_spaces(player: &PlayerBoard) -> Vec<(usize, usize, usize, &DomeSpace)> {
    let mut out = Vec::new();
    for sr in 0..3 {
        for sc in 0..3 {
            if let Some(slot) = &player.dome_grid.dome_slots[sr][sc] {
                for (si, sp) in slot.spaces.iter().enumerate().take(4) {
                    out.push((sr, sc, si, sp));
                }
            }
        }
    }
    out
}

// ── Einzelne Wertungen ──────────────────────────────────────────────────────────

fn score_horizontal_rows(player: &PlayerBoard) -> i32 {
    let grid = build_grid(player);
    (0..6).filter(|&r| (0..6).all(|c| grid[r][c])).count() as i32 * 3
}

fn score_vertical_rows(player: &PlayerBoard) -> i32 {
    let grid = build_grid(player);
    (0..6).filter(|&c| (0..6).all(|r| grid[r][c])).count() as i32 * 7
}

fn score_diagonal_rows(player: &PlayerBoard) -> i32 {
    let grid = build_grid(player);
    let mut pts = 0;
    if (0..6).all(|i| grid[i][i]) {
        pts += 10;
    }
    if (0..6).all(|i| grid[i][5 - i]) {
        pts += 10;
    }
    pts
}

fn score_wild_fields(player: &PlayerBoard) -> i32 {
    let wild = collect_spaces(player, SpaceType::Wild);
    if wild.is_empty() {
        return 0;
    }
    if wild.iter().all(|sp| sp.is_filled()) {
        2 * wild.len() as i32
    } else {
        0
    }
}

fn score_outer_fields(player: &PlayerBoard) -> i32 {
    let grid = build_grid(player);
    let mut pts = 0;
    for r in 0..6 {
        for c in 0..6 {
            if (r == 0 || r == 5 || c == 0 || c == 5) && grid[r][c] {
                pts += 1;
            }
        }
    }
    pts
}

fn score_corner_tiles(player: &PlayerBoard) -> i32 {
    let mut pts = 0;
    let count_full = |sr: usize, sc: usize| -> bool {
        player.dome_grid.dome_slots[sr][sc]
            .as_ref()
            .map_or(false, |slot| slot.spaces.iter().filter(|sp| sp.is_filled()).count() == 4)
    };
    for &(sr, sc) in &[(0usize, 0usize), (0, 2)] {
        if count_full(sr, sc) {
            pts += 3;
        }
    }
    for &(sr, sc) in &[(2usize, 0usize), (2, 2)] {
        if count_full(sr, sc) {
            pts += 8;
        }
    }
    pts
}

fn score_empty_special_fields(player: &PlayerBoard) -> i32 {
    let special = collect_spaces(player, SpaceType::Special);
    let empty = special.iter().filter(|sp| !sp.is_filled()).count() as i32;
    -3 * empty
}

fn score_colorful_rows(player: &PlayerBoard) -> i32 {
    (0..6)
        .filter(|&r| row_unique_colors(player, r) >= 5)
        .count() as i32
        * 4
}

// ── Hilfsfunktionen ─────────────────────────────────────────────────────────────

/// 6×6-Bool-Raster aus der Kuppel (true = Fliese vorhanden).
fn build_grid(player: &PlayerBoard) -> [[bool; 6]; 6] {
    let mut grid = [[false; 6]; 6];
    for sr in 0..3 {
        for sc in 0..3 {
            if let Some(slot) = &player.dome_grid.dome_slots[sr][sc] {
                for (si, sp) in slot.spaces.iter().enumerate() {
                    if sp.is_filled() {
                        grid[sr * 2 + si / 2][sc * 2 + si % 2] = true;
                    }
                }
            }
        }
    }
    grid
}

/// Alle Spaces eines bestimmten Typs über alle gelegten Kacheln.
fn collect_spaces(player: &PlayerBoard, kind: SpaceType) -> Vec<&DomeSpace> {
    let mut spaces = Vec::new();
    for sr in 0..3 {
        for sc in 0..3 {
            if let Some(slot) = &player.dome_grid.dome_slots[sr][sc] {
                spaces.extend(slot.spaces.iter().filter(|sp| sp.space_type == kind));
            }
        }
    }
    spaces
}

/// Anzahl verschiedener Stein-Farben einer horizontalen 6×6-Reihe
/// (Spezialfliesen und Lücken zählen nicht).
fn row_unique_colors(player: &PlayerBoard, row6: usize) -> usize {
    let sr = row6 / 2;
    let si_row = row6 % 2;
    let mut seen: Vec<TileColor> = Vec::new();
    for sc in 0..3 {
        if let Some(slot) = &player.dome_grid.dome_slots[sr][sc] {
            for si_col in 0..2 {
                let sp = &slot.spaces[si_row * 2 + si_col];
                if sp.placed_special {
                    continue;
                }
                if let Some(col) = sp.placed_color {
                    if !seen.contains(&col) {
                        seen.push(col);
                    }
                }
            }
        }
    }
    seen.len()
}

// ── Berechnete Features fürs Netz ───────────────────────────────────────────────

/// Endwertungs- und Geometrie-Features eines Spielerbretts — damit das Netz lernt,
/// WIE (End-)Punkte entstehen, statt sie aus der flachen Brett-Kodierung raten zu
/// müssen. Wird über `serialize_player` ins State-Dict gespiegelt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScoringFeatures {
    /// Aktuelle Punkte je der 8 Wertungsplatten (ID == Index).
    pub tile_points: [i32; 8],
    /// Gefüllte Felder je horizontaler 6er-Reihe.
    pub row_fill: [u32; 6],
    /// Gefüllte Felder je vertikaler 6er-Spalte.
    pub col_fill: [u32; 6],
    /// Gefüllte Felder je Diagonale (Haupt-, Nebendiagonale).
    pub diag_fill: [u32; 2],
    /// Verschiedene platzierte Farben je horizontaler Reihe (→ farbenreiche Reihen).
    pub row_colors: [u32; 6],
    /// Gefüllte Felder auf dem 6×6-Rand.
    pub border_fill: u32,
    /// Gefüllte Felder je Eckplatte: (0,0),(0,2),(2,0),(2,2).
    pub corner_fill: [u32; 4],
    pub wild_filled: u32,
    pub wild_total: u32,
    pub special_empty: u32,
    pub special_total: u32,
}

/// Berechnet die [`ScoringFeatures`] eines Bretts (reuse der Wertungs-Helfer).
pub fn player_scoring_features(player: &PlayerBoard) -> ScoringFeatures {
    let grid = build_grid(player);

    let mut tile_points = [0i32; 8];
    for (i, slot) in tile_points.iter_mut().enumerate() {
        *slot = ALL_SCORING_TILES[i].score(player);
    }

    let mut row_fill = [0u32; 6];
    let mut col_fill = [0u32; 6];
    for r in 0..6 {
        for c in 0..6 {
            if grid[r][c] {
                row_fill[r] += 1;
                col_fill[c] += 1;
            }
        }
    }

    let mut diag_fill = [0u32; 2];
    for i in 0..6 {
        if grid[i][i] {
            diag_fill[0] += 1;
        }
        if grid[i][5 - i] {
            diag_fill[1] += 1;
        }
    }

    let mut row_colors = [0u32; 6];
    for (r, slot) in row_colors.iter_mut().enumerate() {
        *slot = row_unique_colors(player, r) as u32;
    }

    let mut border_fill = 0;
    for r in 0..6 {
        for c in 0..6 {
            if (r == 0 || r == 5 || c == 0 || c == 5) && grid[r][c] {
                border_fill += 1;
            }
        }
    }

    let mut corner_fill = [0u32; 4];
    for (k, &(sr, sc)) in [(0usize, 0usize), (0, 2), (2, 0), (2, 2)].iter().enumerate() {
        corner_fill[k] = player.dome_grid.dome_slots[sr][sc]
            .as_ref()
            .map_or(0, |slot| slot.spaces.iter().filter(|sp| sp.is_filled()).count() as u32);
    }

    let wild = collect_spaces(player, SpaceType::Wild);
    let wild_total = wild.len() as u32;
    let wild_filled = wild.iter().filter(|sp| sp.is_filled()).count() as u32;
    let special = collect_spaces(player, SpaceType::Special);
    let special_total = special.len() as u32;
    let special_empty = special.iter().filter(|sp| !sp.is_filled()).count() as u32;

    ScoringFeatures {
        tile_points,
        row_fill,
        col_fill,
        diag_fill,
        row_colors,
        border_fill,
        corner_fill,
        wild_filled,
        wild_total,
        special_empty,
        special_total,
    }
}

// ── Linien-Geometrie-Features (offensives Linien-Bauen) ─────────────────────────

/// Räumliche Linien-Information, damit das flache MLP offensives Cluster-/Linien-
/// Bauen lernen kann (statt zur Strafleiste zu degenerieren). Punkte entstehen aus
/// zusammenhängenden orthogonalen Läufen ([`crate::round_end::score_placed_tile`]);
/// diese Features machen genau diese Struktur explizit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineFeatures {
    /// Anzahl horizontaler maximaler Läufe der Länge 2,3,4,5,6.
    pub h_hist: [u32; 5],
    /// Anzahl vertikaler maximaler Läufe der Länge 2,3,4,5,6.
    pub v_hist: [u32; 5],
    /// Σ Lauflänge² über alle h+v-Läufe (Länge ≥ 2) — belohnt lange Linien.
    pub cluster_sq: u32,
    /// Je Reihe: maximaler Linien-Zuwachs, den ein füllbares Feld dort brächte
    /// (= `score_placed_tile`-Wert, wenn dort ein Stein läge).
    pub row_potential: [u32; 6],
    /// Je Spalte: dito.
    pub col_potential: [u32; 6],
}

fn bucket_run(run: u32, hist: &mut [u32; 5], cluster_sq: &mut u32) {
    if run >= 2 {
        hist[(run.min(6) - 2) as usize] += 1;
        *cluster_sq += run * run;
    }
}

/// Länge des zusammenhängenden gefüllten Laufs durch `(r,c)` in Richtung
/// `(dr,dc)` (beide Seiten), inkl. des hypothetisch gefüllten Felds selbst.
fn run_through(filled: &[[bool; 6]; 6], r: usize, c: usize, dr: i32, dc: i32) -> u32 {
    let mut n = 1u32;
    for &sign in &[1i32, -1] {
        let (mut rr, mut cc) = (r as i32 + sign * dr, c as i32 + sign * dc);
        while (0..6).contains(&rr) && (0..6).contains(&cc) && filled[rr as usize][cc as usize] {
            n += 1;
            rr += sign * dr;
            cc += sign * dc;
        }
    }
    n
}

/// Berechnet die [`LineFeatures`] eines Bretts.
pub fn player_line_features(player: &PlayerBoard) -> LineFeatures {
    // 6×6-Raster: gefüllt bzw. füllbar (Slot vorhanden, leer, nicht gesperrt).
    let mut filled = [[false; 6]; 6];
    let mut placeable = [[false; 6]; 6];
    for sr in 0..3 {
        for sc in 0..3 {
            if let Some(slot) = &player.dome_grid.dome_slots[sr][sc] {
                for (si, sp) in slot.spaces.iter().enumerate() {
                    let (r, c) = (sr * 2 + si / 2, sc * 2 + si % 2);
                    if sp.is_filled() {
                        filled[r][c] = true;
                    } else if !sp.is_locked {
                        placeable[r][c] = true;
                    }
                }
            }
        }
    }

    let mut h_hist = [0u32; 5];
    let mut v_hist = [0u32; 5];
    let mut cluster_sq = 0u32;
    for r in 0..6 {
        let mut run = 0u32;
        for c in 0..6 {
            if filled[r][c] {
                run += 1;
            } else {
                bucket_run(run, &mut h_hist, &mut cluster_sq);
                run = 0;
            }
        }
        bucket_run(run, &mut h_hist, &mut cluster_sq);
    }
    for c in 0..6 {
        let mut run = 0u32;
        for r in 0..6 {
            if filled[r][c] {
                run += 1;
            } else {
                bucket_run(run, &mut v_hist, &mut cluster_sq);
                run = 0;
            }
        }
        bucket_run(run, &mut v_hist, &mut cluster_sq);
    }

    let mut row_potential = [0u32; 6];
    let mut col_potential = [0u32; 6];
    for r in 0..6 {
        for c in 0..6 {
            if !placeable[r][c] {
                continue;
            }
            let h = run_through(&filled, r, c, 0, 1);
            let v = run_through(&filled, r, c, 1, 0);
            // Wie score_placed_tile: alleinstehend = 1, sonst Summe der Läufe > 1.
            let gain = if h <= 1 && v <= 1 {
                1
            } else {
                (if h > 1 { h } else { 0 }) + (if v > 1 { v } else { 0 })
            };
            row_potential[r] = row_potential[r].max(gain);
            col_potential[c] = col_potential[c].max(gain);
        }
    }

    LineFeatures { h_hist, v_hist, cluster_sq, row_potential, col_potential }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::DomeGrid;
    use crate::dome::{build_dome_tile_pool, DomeTile};
    use crate::tile::TileColor::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    /// Baut ein `DomeGrid` aus einem 6x6-Plan: `plan[r][c] = Some((typ, farbe,
    /// special_markiert))`, `None` = unberuehrt (leeres NORMAL-Feld). Nur
    /// beruehrte Slots bekommen eine Platte -- unberuehrte Slots bleiben
    /// `None`, was fuer die Wertung aequivalent zu "Slot vorhanden, aber leer"
    /// ist (`build_grid`/`collect_spaces` pruefen nur `is_filled()`/Typ, nie
    /// Slot-Anwesenheit direkt).
    fn grid_from_plan(plan: &[[Option<(SpaceType, Option<crate::tile::TileColor>, bool)>; 6]; 6]) -> DomeGrid {
        let mut grid = DomeGrid::default();
        for sr in 0..3 {
            for sc in 0..3 {
                let mut spaces = Vec::with_capacity(4);
                let mut touched = false;
                for si in 0..4 {
                    let (r, c) = (sr * 2 + si / 2, sc * 2 + si % 2);
                    let (space_type, color, special) = plan[r][c].unwrap_or((SpaceType::Normal, None, false));
                    if plan[r][c].is_some() {
                        touched = true;
                    }
                    spaces.push(DomeSpace {
                        space_type,
                        required_color: None,
                        placed_color: color,
                        placed_special: special,
                        is_locked: false,
                    });
                }
                if touched {
                    grid.place_dome_tile(DomeTile::new(sr * 3 + sc, spaces, 0), sr, sc).unwrap();
                }
            }
        }
        grid
    }

    fn player_with_grid(grid: DomeGrid) -> PlayerBoard {
        let mut p = PlayerBoard::new(0, "T");
        p.dome_grid = grid;
        p
    }

    /// Hilfsbrett: füllt das komplette 6×6-Raster mit Platten und allen Steinen.
    fn fully_filled_board() -> PlayerBoard {
        let mut p = PlayerBoard::new(0, "P");
        let pool = build_dome_tile_pool();
        for sr in 0..3 {
            for sc in 0..3 {
                let mut t: DomeTile = pool[sr * 3 + sc].clone();
                // Alle Spaces befüllen (Special direkt als Special markieren).
                for sp in t.spaces.iter_mut() {
                    match sp.space_type {
                        SpaceType::Special => {
                            sp.is_locked = false;
                            sp.placed_special = true;
                        }
                        SpaceType::Wild => sp.placed_color = Some(Rot),
                        SpaceType::Normal => sp.placed_color = sp.required_color,
                    }
                }
                p.dome_grid.place_dome_tile(t, sr, sc).unwrap();
            }
        }
        p
    }

    #[test]
    fn horizontal_and_vertical_full_board() {
        let p = fully_filled_board();
        // 6 volle horizontale Reihen × 3, 6 volle vertikale × 7.
        assert_eq!(score_horizontal_rows(&p), 18);
        assert_eq!(score_vertical_rows(&p), 42);
        // 2 Diagonalen × 10.
        assert_eq!(score_diagonal_rows(&p), 20);
    }

    #[test]
    fn empty_board_penalizes_specials() {
        let mut p = PlayerBoard::new(0, "P");
        // Eine Platte mit Special, nichts belegt → −3 für das leere Special.
        let tile = build_dome_tile_pool()[0].clone(); // enthält 1 Special
        p.dome_grid.place_dome_tile(tile, 0, 0).unwrap();
        assert_eq!(score_empty_special_fields(&p), -3);
    }

    #[test]
    fn corner_tiles_top_and_bottom() {
        let p = fully_filled_board();
        // 2 obere Ecken × 3 + 2 untere Ecken × 8 = 6 + 16 = 22.
        assert_eq!(score_corner_tiles(&p), 22);
    }

    #[test]
    fn scoring_features_match_tile_scores_full_board() {
        let p = fully_filled_board();
        let sf = player_scoring_features(&p);
        // tile_points müssen exakt den Einzelwertungen entsprechen.
        for i in 0..8 {
            assert_eq!(sf.tile_points[i], ALL_SCORING_TILES[i].score(&p), "tile {i}");
        }
        // Volles Brett: jede Reihe/Spalte/Diagonale komplett gefüllt.
        assert_eq!(sf.row_fill, [6; 6]);
        assert_eq!(sf.col_fill, [6; 6]);
        assert_eq!(sf.diag_fill, [6, 6]);
        assert_eq!(sf.border_fill, 20);
        assert_eq!(sf.corner_fill, [4, 4, 4, 4]);
        // Special-Felder sind alle belegt (placed_special) → keine leeren.
        assert_eq!(sf.special_empty, 0);
        assert!(sf.special_total >= 1);
    }

    #[test]
    fn line_features_full_board() {
        let p = fully_filled_board();
        let lf = player_line_features(&p);
        // Volles Brett: 6 horizontale + 6 vertikale Läufe der Länge 6.
        assert_eq!(lf.h_hist, [0, 0, 0, 0, 6]); // alle len 6
        assert_eq!(lf.v_hist, [0, 0, 0, 0, 6]);
        // Cluster: 12 Läufe × 6² = 432.
        assert_eq!(lf.cluster_sq, 12 * 36);
        // Kein füllbares Feld mehr → Potential 0.
        assert_eq!(lf.row_potential, [0; 6]);
        assert_eq!(lf.col_potential, [0; 6]);
    }

    #[test]
    fn line_features_empty_board() {
        let p = PlayerBoard::new(0, "P");
        let lf = player_line_features(&p);
        assert_eq!(lf.h_hist, [0; 5]);
        assert_eq!(lf.v_hist, [0; 5]);
        assert_eq!(lf.cluster_sq, 0);
        // Kein Slot gelegt → keine füllbaren Felder → Potential 0.
        assert_eq!(lf.row_potential, [0; 6]);
    }

    #[test]
    fn scoring_features_empty_board_is_zero() {
        let p = PlayerBoard::new(0, "P");
        let sf = player_scoring_features(&p);
        assert_eq!(sf.row_fill, [0; 6]);
        assert_eq!(sf.border_fill, 0);
        assert_eq!(sf.corner_fill, [0; 4]);
        // Kein Brett gelegt → keine Wertungspunkte (auch keine Special-Strafe).
        assert_eq!(sf.tile_points, [0; 8]);
    }

    #[test]
    fn end_scoring_sums_selected_tiles() {
        let p = fully_filled_board();
        let res = calculate_end_scoring(&p, &[0, 1, 2]);
        assert_eq!(res.details.len(), 3);
        assert_eq!(res.total, 18 + 42 + 20);
    }

    #[test]
    fn scoring_progress_matches_end_scoring_on_full_board() {
        // Bei voller Fuellung muss die stetige Fortschritts-Formel exakt auf
        // den echten (diskreten) Wertungsplatten-Punktwert zurueckfallen --
        // sonst waere sie keine gueltige Ersatzformel fuer die Suche.
        let p = fully_filled_board();
        for id in [0usize, 1, 2, 3, 4, 5, 6] {
            let exact = calculate_end_scoring(&p, &[id]).total as f64;
            let progress = scoring_progress(&p, &[id]);
            assert!(
                (exact - progress).abs() < 1e-9,
                "Platte {id}: exakt={exact} vs fortschritt={progress}"
            );
        }
    }

    #[test]
    fn scoring_progress_is_zero_on_empty_board() {
        let p = PlayerBoard::new(0, "P");
        assert_eq!(scoring_progress(&p, &[0, 1, 2, 3, 5, 7]), 0.0);
    }

    #[test]
    fn scoring_progress_gives_partial_credit_before_completion() {
        // Kuppelplatte (0,0) ist eine obere Eckplatte (3 Pkt bei voller
        // Fuellung aller 4 Spaces). Hier nur 2 von 4 Spaces gefuellt -- die
        // diskrete Wertung (`calculate_end_scoring`) sieht das noch als 0,
        // der Fortschritts-Term soll aber schon einen Teil-Bonus zwischen
        // 0 und dem vollen Wert liefern.
        let mut p = PlayerBoard::new(0, "P");
        let mut tile = build_dome_tile_pool()[0].clone();
        for sp in tile.spaces.iter_mut().take(2) {
            match sp.space_type {
                SpaceType::Special => sp.placed_special = true,
                SpaceType::Wild => sp.placed_color = Some(Rot),
                SpaceType::Normal => sp.placed_color = sp.required_color,
            }
        }
        p.dome_grid.place_dome_tile(tile, 0, 0).unwrap();

        let exact = calculate_end_scoring(&p, &[5]).total as f64;
        let progress = scoring_progress(&p, &[5]);
        assert_eq!(exact, 0.0, "Eckplatte noch nicht komplett -> diskret 0");
        assert!(progress > 0.0 && progress < 3.0, "Teil-Bonus erwartet, war {progress}");
        // (2/4)^2 * 3 = 0.75
        assert!((progress - 0.75).abs() < 1e-9, "war {progress}");
    }

    #[test]
    fn scoring_progress_alpha_matches_scoring_progress_at_alpha_two() {
        // Neutralitaets-Nachweis: `alpha=2.0` muss `scoring_progress` fuer
        // mehrere nichttriviale Bretter reproduzieren (Toleranz 1e-9, NICHT
        // Bit-Gleichheit -- `powf(2.0)` vs `powi(2)` duerfen im letzten Bit
        // abweichen, exakt deshalb ist `scoring_progress_alpha` eine eigene
        // Funktion statt eines Zweigs in `scoring_progress`).
        let boards = [fully_filled_board(), {
            // Teilgefuelltes Brett (wie im Teil-Bonus-Test oben), damit auch
            // die Nicht-0/Nicht-1-Zwischenwerte der konjunktiven Kriterien
            // geprueft werden, nicht nur die Randfaelle leer/voll.
            let mut p = PlayerBoard::new(0, "P");
            let mut tile = build_dome_tile_pool()[0].clone();
            for sp in tile.spaces.iter_mut().take(2) {
                match sp.space_type {
                    SpaceType::Special => sp.placed_special = true,
                    SpaceType::Wild => sp.placed_color = Some(Rot),
                    SpaceType::Normal => sp.placed_color = sp.required_color,
                }
            }
            p.dome_grid.place_dome_tile(tile, 0, 0).unwrap();
            p
        }];
        // KRITERIUM 6 IST AUSGENOMMEN, und zwar ABSICHTLICH (Nutzer-Spezifikation
        // 2026-08-11): den Spezialfeld-Abzug haelt `unlock_progress_beta`, nicht
        // `scoring_progress_alpha` -- sonst zaehlt er doppelt, wenn beide
        // Shaping-Knoepfe gesetzt sind. Der ANKER `scoring_progress` behaelt ihn.
        // Die Divergenz wird unten ausdruecklich GEPRUEFT statt stillschweigend
        // uebergangen.
        const OHNE_K6: [usize; 7] = [0, 1, 2, 3, 4, 5, 7];
        for p in &boards {
            for id in OHNE_K6 {
                let exact = scoring_progress(p, &[id]);
                let via_alpha = scoring_progress_alpha(p, &[id], 2.0);
                assert!(
                    (exact - via_alpha).abs() < 1e-9,
                    "Platte {id}: scoring_progress={exact} vs scoring_progress_alpha(alpha=2.0)={via_alpha}"
                );
            }
            // Und ueber alle Platten gemeinsam (deckt Summierungs-Reihenfolge ab).
            let exact_all = scoring_progress(p, &OHNE_K6);
            let via_alpha_all = scoring_progress_alpha(p, &OHNE_K6, 2.0);
            assert!((exact_all - via_alpha_all).abs() < 1e-9);

            // Die BEABSICHTIGTE Divergenz: die Schwester liefert fuer Kriterium 6
            // immer 0, der Anker liefert -3 je leerem Spezialfeld.
            assert_eq!(
                scoring_progress_alpha(p, &[6], 2.0),
                0.0,
                "Kriterium 6 muss in scoring_progress_alpha 0 sein (haelt unlock_progress_beta)"
            );
            let sf = player_scoring_features(p);
            assert!(
                (scoring_progress(p, &[6]) - (-3.0 * sf.special_empty as f64)).abs() < 1e-9,
                "Anker scoring_progress muss Kriterium 6 unveraendert behalten"
            );
        }
    }

    #[test]
    fn sampling_avoids_exclusion_conflicts() {
        let mut rng = StdRng::seed_from_u64(123);
        for _ in 0..200 {
            let ids = sample_valid_scoring_ids(3, &mut rng);
            assert_eq!(ids.len(), 3);
            assert!(!has_exclusion_conflict(&ids), "Konflikt in {ids:?}");
            // keine Duplikate
            let mut sorted = ids.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), ids.len());
        }
    }

    #[test]
    fn exclusion_partner_is_symmetric() {
        assert_eq!(exclusion_partner(0), Some(7));
        assert_eq!(exclusion_partner(7), Some(0));
        assert_eq!(exclusion_partner(5), Some(2));
    }

    // ── Ownership-Verbraucher Teil 1: Feldindex + E_k-Formel ────────────────
    // `PREREG_ownership_consumer.md` §2/§6. §6 verlangt ausdruecklich, die
    // Feld-Indexierung ABZULESEN statt herzuleiten -- diese Tests halten die
    // abgelesene Zuordnung fest, damit ein spaeterer Indexdreher auffliegt
    // (er waere sonst unsichtbar und wuerde als "Kopf taugt nichts"
    // fehlgedeutet).

    /// Die Reihenfolge aus `neural_net.py::_ownership_from_dome` (Zeile
    /// 882-897: `for sr { for sc { for si { push } } }`) ist genau
    /// `sr*12 + sc*4 + si`, und die 6x6-Rasterabbildung ist die von
    /// `build_grid` (`grid[sr*2 + si/2][sc*2 + si%2]`).
    #[test]
    fn ownership_index_matches_label_builder_order_and_grid_mapping() {
        let mut seen = Vec::new();
        for sr in 0..3 {
            for sc in 0..3 {
                for si in 0..4 {
                    let idx = ownership_field_index(sr, sc, si);
                    // (a) Push-Reihenfolge des Label-Bauers = 0,1,2,... ohne Luecke.
                    assert_eq!(idx, seen.len(), "Push-Reihenfolge weicht ab bei ({sr},{sc},{si})");
                    seen.push(idx);
                    // (b) dieselbe Zelle ueber die Rasterkoordinate erreicht
                    //     denselben Index.
                    let (r, c) = (sr * 2 + si / 2, sc * 2 + si % 2);
                    assert_eq!(
                        ownership_index_for_grid(r, c),
                        idx,
                        "Rasterabbildung ({r},{c}) trifft nicht ({sr},{sc},{si})"
                    );
                }
            }
        }
        assert_eq!(seen.len(), OWNERSHIP_FIELDS);
    }

    /// Die Formel ist nicht nur behauptet: bei `p == 1` auf einem VOLLEN
    /// Brett muss `E_k` exakt der harten Endwertung entsprechen -- Kriterium
    /// fuer Kriterium, inklusive der beiden brettabhaengigen (3 Joker,
    /// 6 Spezialfelder). Kriterium 7 ist ausgenommen (nicht aus ownership
    /// ableitbar, `neural_net.py:958`).
    #[test]
    fn expected_plate_points_at_p_one_matches_calculate_end_scoring() {
        let colors5 = [Blau, Gelb, Rot, Schwarz, Tuerkis];
        let mut plan: [[Option<(SpaceType, Option<crate::tile::TileColor>, bool)>; 6]; 6] =
            [[None; 6]; 6];
        for r in 0..6 {
            for c in 0..6 {
                plan[r][c] = Some((SpaceType::Normal, Some(colors5[(r + c) % 5]), false));
            }
        }
        // Drei Jokerfelder und zwei Spezialfelder, alle BELEGT -- damit die
        // brettabhaengigen Kriterien 3 und 6 nicht trivial 0 sind.
        for &(r, c) in &[(0usize, 0usize), (2, 2), (4, 4)] {
            plan[r][c] = Some((SpaceType::Wild, Some(Blau), false));
        }
        for &(r, c) in &[(1usize, 3usize), (5, 1)] {
            plan[r][c] = Some((SpaceType::Special, None, true));
        }
        let player = player_with_grid(grid_from_plan(&plan));

        let p_own = [1.0f64; OWNERSHIP_FIELDS];
        let all: Vec<usize> = (0..8).collect();
        let e = expected_plate_points(&player, &p_own, &all);
        for k in 0..7 {
            let hart = ALL_SCORING_TILES[k].score(&player) as f64;
            assert!(
                (e[k] - hart).abs() < 1e-9,
                "Kriterium {k}: E={} weicht von der harten Endwertung {hart} ab",
                e[k]
            );
        }
        // Sanity gegen einen leer-gruenen Test: die Wertung ist wirklich
        // besetzt (volles Brett = 18/42/20/6/20/22/0).
        assert!((e[0] - 18.0).abs() < 1e-9, "k0 {}", e[0]);
        assert!((e[1] - 42.0).abs() < 1e-9, "k1 {}", e[1]);
        assert!((e[2] - 20.0).abs() < 1e-9, "k2 {}", e[2]);
        assert!((e[3] - 6.0).abs() < 1e-9, "k3 {}", e[3]);
        assert!((e[4] - 20.0).abs() < 1e-9, "k4 {}", e[4]);
        assert!((e[5] - 22.0).abs() < 1e-9, "k5 {}", e[5]);
        assert_eq!(e[7], 0.0, "k7 ist aus ownership nicht ableitbar und muss 0 bleiben");
    }
}
