//! Spaltenbau-Spieler (Diagnose-/Korpus-Knopf `MOSAIC_SPALTENBAU`) --
//! Entscheidungsschicht UEBER dem Netzspieler, die gezielt EINE
//! Wertungsplatten-Spalte je Partie schliessen soll (Nutzer-Auftrag
//! 2026-08-13, siehe `evaluations/PREREG_provocation.md` §9 fuer die
//! Vorgeschichte: vier Mechanismen -- Injektion, Beschneidung, Vorzug-
//! Drafting, Vorzug-Drafting+Tiling -- enden alle bei 0,30 Spalten/Partie,
//! die 5/6-Mauer haelt in 9-13 von 20 Partien).
//!
//! Baut auf der EINZIGEN Linie, die dabei das Spiel intakt liess --
//! `provocation.rs`s "Vorzugszug: Praeferenz statt Verbot" -- und erweitert
//! sie um zwei Stellen, die dort noch NICHTS steuert:
//!
//!  1. [`preference_dome_choice`]: die Kuppelplatten-Wahl (welche Platte, welcher
//!     Slot, welche Rotation) bestimmt `required_color` der Zellen -- bisher
//!     nie gesteuert (§9 selbst listet nur Drafting- und Tiling-Mechanismen).
//!  2. [`target_column`]: die Ziel-Spalte wird JE ENTSCHEID frisch aus dem
//!     aktuellen Brettzustand bestimmt (vorhandene Platten, Wild-/Special-
//!     Zellen, schon gefuellte Zellen, blockierte Musterreihen) statt fest
//!     0..5 zu sein. RUNDE 4 (§14) fuegt EIN Sicherheitsnetz DARUeBER hinzu
//!     ([`column_is_completable`]): ist die naturgemaess billigste Spalte
//!     gerade unvollendbar (eine offene Zeile braucht mehr Kopien einer
//!     Farbe, als noch erreichbar sind), wird auf die beste VOLLENDBARE
//!     Alternative ausgewichen -- eine FRUEHERE Fassung hielt die Spalte
//!     stattdessen ueber mehrere Entscheidungen persistent fest ("Wechsel
//!     nur bei Unvollendbarkeit") und wurde nach VIER vollen 20-Seed-
//!     Messungen wieder verworfen: die Bindung nahm der Kosten-Formel
//!     genau die Reaktionsfaehigkeit, die schon in Runde 1-3 funktionierte
//!     (0,70-2,45 statt 5,95 vertikale Punkte, siehe §14).
//!
//! [`preference_move`] (Stein-Zuege) ist eine duenne Huelle um
//! `provocation::preference_move_for_column` mit der dynamischen Spalte statt
//! des Env-Knopfs `MOSAIC_VORZUG_SPALTE` -- IDENTISCHE Praeferenzlogik,
//! wiederverwendet statt dupliziert (CLAUDE.md-Vorgabe). Ebenso
//! [`preference_tiling_step`] fuer `tiling_solver::preference_tiling_step_for_column`.
//!
//! Bewusst NICHT gebaut: eine Beschneidung der Aktionsmenge ("Musterreihe
//! fuer die Ziel-Zelle freihalten"). §7/§9 haben genau das gemessen und
//! game-zerstoerend befunden (Endstand 6-15 statt 47,80, Strafleiste bis 23)
//! -- ausserdem wuerde eine echte Umsetzung `net_mcts.rs`s Suchbaumaufbau
//! aendern muessen (die Suche kennt keine externe Kandidatenliste), was der
//! Auftrag explizit ausschliesst ("Anker mcts.rs bleibt unberuehrt"). Siehe
//! Bericht fuer die Begruendung und die ersatzweise gelieferte
//! Blocker-Klassifikation MIT Farbabgleich.
//!
//! RUNDE 4 (PREREG_provocation.md §14) fuegt zwei weitere Bausteine hinzu:
//! [`column_is_completable`]/[`choose_best_completable_column`] (Vollendbar-
//! keits-Sicherheitsnetz mit Zielwechsel) und [`overpresence_preference`]
//! (Material-zuerst-Drafting, GEBAUT+GEMESSEN, aber NICHT verkettet -- brach
//! die Netz-Staerke auf 2/20 ein, siehe Kommentar in `preference_move`). Die
//! Kuppelwahl ([`cell_value`]) kann einen "Jackpot" (Zelle fordert exakt die
//! Farbe, die ihre Musterreihe schon fuehrt) dominant ueber Wild gewichten.
//!
//! §15 (Entkonfundierung, Koordinator-Auftrag 2026-08-13): Sicherheitsnetz
//! und Jackpot sind seither je ein EIGENER Diagnose-Knopf
//! (`MOSAIC_SPALTENBAU_SICHERHEITSNETZ`/`MOSAIC_SPALTENBAU_JACKPOT`,
//! [`safety_net_active`]/[`jackpot_active`]), **Default AUS** -- keiner der
//! vier 2x2-Arme (Sicherheitsnetz x Jackpot) uebertraf auf denselben 20
//! k1-Seeds die Runde-3-Abnahme (5,95), also bleibt die Runde-3-Konfiguration
//! per Vorab-Regel der aktive Stand. Beide Bausteine bleiben im Code (per
//! Opt-in `=1` einschaltbar), sind aber NICHT mehr Default-Verhalten.
//!
//! DEFAULT AUS -> jede Funktion hier ist ein No-Op; alle Aufrufstellen
//! bleiben `.or_else(...)`-verkettet, byte-identisch zum Bestand ohne den
//! Knopf (gleiches Muster wie `provocation.rs`/`MOSAIC_VORZUG_SPALTE`).

use crate::board::PlayerBoard;
use crate::dome::{rotation_indices, DomeSpace, DomeTile, SpaceType};
use crate::moves::{Action, PendingDomeChoice, PlaceDomeTileMove};
use crate::state::GameState;
use crate::tile::TileColor;
use crate::tiling_solver::TilingStep;

/// Liest `MOSAIC_SPALTENBAU` einmalig (Prozess-Cache, gleiches Muster wie
/// `provocation::mode_env`). Jeder nicht-leere Wert ausser `"0"` schaltet
/// den Spaltenbauer ein.
fn active_env() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_SPALTENBAU") {
        Err(_) => false,
        Ok(raw) => {
            let v = raw.trim();
            !v.is_empty() && v != "0"
        }
    })
}

// Test-Override -- gleiches Muster wie `provocation::MODUS_OVERRIDE`: ein
// `OnceLock` waere sonst prozessweit fuer ALLE parallelen `cargo test`-
// Threads fixiert, sobald der erste Test ihn liest.
#[cfg(test)]
thread_local! {
    static AKTIV_OVERRIDE: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
pub(crate) fn set_active_override_for_test(v: Option<bool>) {
    AKTIV_OVERRIDE.with(|c| c.set(v));
    // Runde 4: LETZTER_WECHSEL/LETZTER_JACKPOT sind Entscheidungs-Zustand
    // (kein Partie-Zustand mehr seit dem Verwurf der Zielspalten-Bindung,
    // siehe Moduldoku) -- `cargo test` teilt Worker-Threads zwischen Tests,
    // ein `thread_local!` ueberlebt das also. Ohne Reset hier koennte ein
    // Wechsel-/Jackpot-Vermerk eines VORIGEN Tests in den naechsten lecken.
    LETZTER_WECHSEL.with(|c| c.set(None));
    LETZTER_JACKPOT.with(|c| c.set(false));
}

pub(crate) fn is_active() -> bool {
    #[cfg(test)]
    {
        if let Some(v) = AKTIV_OVERRIDE.with(|c| c.get()) {
            return v;
        }
    }
    active_env()
}

// ── §15: Diagnose-Knoepfe zur Entkonfundierung von Baustein 1 (Sicherheits-
// netz) und Baustein 3a (Jackpot) -- Koordinator-Auftrag 2026-08-13, NICHT
// im Gating verwendet (Vorgabe: "Diagnose-Knoepfe sind erlaubt, nie in
// Gating"). POLARITAET NACH DER ENTKONFUNDIERUNGS-MESSUNG UMGEDREHT (§15,
// Vorab-Regel des Koordinators: "kein Arm > 5,95 -> Runde-3-Konfiguration
// bleibt der aktive Stand, Knoepfe default AUS"): unset -> BEIDE Bausteine
// AUS (reiner Runde-3-Stand, §11/§12), `=1` (oder jeder Wert ausser leer/`0`)
// schaltet den jeweiligen Baustein PER OPT-IN wieder ein -- fuer eine
// spaetere Fassung, die die 5,95-Schwelle tatsaechlich uebertrifft.

/// `MOSAIC_SPALTENBAU_SICHERHEITSNETZ=1` schaltet Baustein 1 (Vollendbarkeits-
/// Filter in [`target_column_for_player`]) EIN -- Default (unset) ist seit §15
/// AUS: die Zielspalte ist dann die reine Kostenwahl aus Runde 1-3, ohne jede
/// Vollendbarkeits-Pruefung (§15-Messung: 3,15 vs. 3,15 mit Filter -- kein
/// messbarer Unterschied auf den 20 k1-Seeds, siehe PREREG_provocation.md §15).
fn safety_net_env() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_SPALTENBAU_SICHERHEITSNETZ") {
        Err(_) => false,
        Ok(raw) => {
            let v = raw.trim();
            !v.is_empty() && v != "0"
        }
    })
}

/// `MOSAIC_SPALTENBAU_JACKPOT=1` schaltet Baustein 3a (die dominante
/// Jackpot-Gewichtung in [`cell_value`]) EIN -- Default (unset) ist seit §15
/// AUS: eine Zelle, deren Musterreihe schon die geforderte Farbe fuehrt,
/// bewertet dann mit dem Runde-3-Wert 2,5 statt [`JACKPOT_WERT`] (4,0)
/// (§15-Messung: +0,70 Plattenpunkte mit Jackpot, t=0,81, NICHT signifikant
/// bei n=20).
fn jackpot_env() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_SPALTENBAU_JACKPOT") {
        Err(_) => false,
        Ok(raw) => {
            let v = raw.trim();
            !v.is_empty() && v != "0"
        }
    })
}

fn safety_net_active() -> bool {
    safety_net_env()
}

fn jackpot_active() -> bool {
    jackpot_env()
}

/// §16 (Special-Zellen-Baustein, Koordinator-Auftrag 2026-08-13):
/// `MOSAIC_SPALTENBAU_SPECIAL=1` schaltet die geometrie-genaue
/// Special-Kosten/Vollendbarkeit/Vorzugs-Erweiterung ein -- Default (unset)
/// ist AUS, gleiches Muster wie [`safety_net_env`]/[`jackpot_env`]
/// (§15: neue Bausteine starten als Diagnose-Knopf, nie im Gating, bis eine
/// Messung sie freigibt).
fn special_env() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_SPALTENBAU_SPECIAL") {
        Err(_) => false,
        Ok(raw) => {
            let v = raw.trim();
            !v.is_empty() && v != "0"
        }
    })
}

fn special_active() -> bool {
    special_env()
}

// ── Hauptaufgabe 2: dynamische Zielspaltenwahl ──────────────────────────────

/// "Leichtigkeit" der Spalte `spalte` fuer `player`, als additive Kosten
/// (kleiner = leichter). Je Zeile 0..=5 der Spalte:
///  - kein Slot dort -- neutral (unbekannt, weder Fortschritt noch Blockade).
///  - Zelle schon gefuellt -- Fortschritt, kostet nichts mehr.
///  - Wild -- keine Farbbindung, billig.
///  - Special -- TEUER, GEMESSENE Umbepreisung (Task 7b, Nutzer-Auftrag
///    2026-08-13, Abnahmelauf `fd2d15e`): eine Special-Zelle fuellt sich erst
///    automatisch, wenn ihre 3 Slot-Nachbarzellen komplett sind
///    (`round_end::check_special_trigger`) -- 10 von 12 Blockern der letzten
///    Runde 2-Messung waren genau solche Zellen. Die Kosten SKALIEREN mit der
///    Zahl der noch offenen Nachbarn (0 offen -> 0,3, so billig wie eine
///    passende Normal-Zelle; 3 offen -> 2,7, teurer als eine falsch gebundene
///    Normal-Zelle) statt eines fixen Werts -- das bildet "braucht 3
///    Slot-Nachbarzellen" direkt ab, nicht nur "ist irgendwie schwieriger".
///  - Normal, ungefuellt: billig, wenn die Musterreihe leer ist (offen) oder
///    schon GENAU die geforderte Farbe fuehrt; teuer, wenn sie an eine ANDERE
///    Farbe gebunden ist (diese Runde fuer diese Zeile blockiert -- Nutzer-
///    Vorgabe "schon gefuellte Zellen"/"Farbforderungen" einbeziehen). Eine
///    OFFENE Zeile bekommt zusaetzlich den Versorgungs-Aufschlag
///    [`scarcity_surcharge`] (Runde 3, Task 2, Nutzer-Auftrag 2026-08-13):
///    je knapper die geforderte Farbe oeffentlich noch verfuegbar ist, desto
///    teurer -- "eine Zelle, deren Farbe fast aufgebraucht ist, ist teuer,
///    auch wenn die Reihe frei ist" (wortgleiche Vorgabe). Der falsch-
///    gebundene Fall (`c != x`) bekommt KEINEN Aufschlag -- die Zeile ist
///    ohnehin schon blockiert, unabhaengig von der Versorgungslage von `x`.
///
/// Additiv aus dem Brett UND (seit Runde 3) der oeffentlichen Versorgungslage
/// ablesbar (`dome_grid`/`pattern_lines` + `verbleibend`, vom Aufrufer EINMAL
/// je Entscheid vorberechnet, siehe [`crate::color_supply::remaining_colors`])
/// -- keine Suche, kein Blick in Beutel/Turm selbst -- daher weiterhin O(6) je
/// Spalte (die Special-Nachbarpruefung ist selbst O(1), feste 2x2-Slot-Geometrie).
pub(crate) fn column_cost(player: &PlayerBoard, spalte: usize, verbleibend: &[i64; 5]) -> f64 {
    (0..6usize).map(|r| cell_cost(player, r, spalte, verbleibend)).sum()
}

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
            SpaceType::Special => special_cost(player, r, c, verbleibend),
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

/// Kosten einer noch unbefuellten Special-Zelle `(r, spalte)`.
///
/// **§16-Default AUS** (`MOSAIC_SPALTENBAU_SPECIAL` unset): ALT-Formel
/// (Runde 1/2, §12) -- `0,3 + 0,8 * n`, `n` = Zahl der noch NICHT gefuellten
/// der 3 Slot-Nachbarn, ohne Ruecksicht auf DEREN Farbforderung.
///
/// **§16-EIN** (Koordinator-Auftrag 2026-08-13, "Slot-Nachbarzellen ... sind
/// der Weg zur Special-Zelle"): die Kosten sind die SUMME der echten
/// [`cell_cost`] ihrer 3 Slot-Nachbarn -- eine Special-Zelle ist billig,
/// wenn ihre Nachbarn billig sind (Wild, oder schon richtig gebunden), teuer,
/// wenn sie eine knappe/falsch gebundene Farbe brauchen. Bildet die
/// Nutzer-Taktik (`docs/domain_knowledge.md` §8: "erzwungene Spezialkuppeln
/// nach OBEN ... obere Slots haengen an billigen Musterreihen") OHNE eigene
/// Slot-Reihen-Sonderregel ab: obere Slots (Zeilen 0/1) haben Nachbarn mit
/// KLEINEM `r`, also kleiner `benoetigt`-Kopienzahl in [`cell_cost`]s
/// Normal-Zweig -- der Reihen-Tiefe-Effekt entsteht automatisch aus der
/// bestehenden Kostenformel, keine zusaetzliche Sonderregel noetig.
///
/// Geometrie ([`slot_neighbours`], wie `slot_score`): Slot `(r/2, spalte/2)`
/// deckt Rasterzeilen `2*(r/2)`/`2*(r/2)+1` und -spalten `2*(spalte/2)`/
/// `2*(spalte/2)+1` ab.
pub(crate) fn special_cost(player: &PlayerBoard, r: usize, spalte: usize, verbleibend: &[i64; 5]) -> f64 {
    if !special_active() {
        let mut offene_nachbarn = 0u32;
        for &(rr, cc) in &slot_neighbours(r, spalte) {
            let gefuellt = player.dome_grid.get_space(rr, cc).map_or(true, |s| s.is_filled());
            if !gefuellt {
                offene_nachbarn += 1;
            }
        }
        return 0.3 + 0.8 * offene_nachbarn as f64;
    }
    slot_neighbours(r, spalte).iter().map(|&(rr, cc)| cell_cost(player, rr, cc, verbleibend)).sum()
}

/// §18 (Diagonalen-Baustein, Koordinator-Auftrag 2026-08-13): wie
/// [`special_cost`]s "smart"-Zweig (echte Nachbar-Kosten statt der ALT-
/// Schaetzung), aber OHNE den §16/§17-Schalter [`special_active`] -- der
/// gilt nur fuer den column_build-EIGENEN (Kriterium 1) Pfad, dessen
/// Uebernahme-Entscheidung in §17 final NEIN war. Andere Bauern
/// (`plate_builder.rs`) mit einer EIGENEN, unabhaengig gemessenen und
/// signifikant positiven Entscheidung (z.B. `Diagonalenbauer`, §18: +2,61
/// Plattenpunkte, t=2,79, p=0,011) rufen diese Funktion UNBEDINGT auf --
/// jeder Bauer hat seinen eigenen Uebernahme-Status, das globale
/// `MOSAIC_SPALTENBAU_SPECIAL` bleibt reserviert fuer den k1-Legacy-Pfad.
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
/// `special_active`-Schalter) -- siehe [`cell_cost_smart`]-Doku fuer die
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

/// Toleranzband um das Kosten-Minimum, innerhalb dessen eine Spalte als
/// "nahe am Minimum" gilt (Task 7c). Kalibriert auf die Kosten-Skala oben:
/// deckt bis zu zwei Zeilen roher Geschmacksunterschiede ab (Wild 0,2 vs.
/// offene/passende Normal-Zelle 0,3, macht 0,1 je Zeile), schliesst aber
/// jede einzelne echte Blockade-Zeile aus (kleinster Blockade-Sprung: offene
/// Musterreihe 1,0 -> falsch gebundene Normal-Zelle 2,0, ein Sprung von 1,0).
const SPALTEN_TOLERANZ: f64 = 0.5;

/// Waehlt EINE Spalte aus den Kosten aller 6 Spalten: die guenstigste ODER --
/// bei gesetztem Partie-Seed (Task 7c, Nutzer-Auftrag 2026-08-13) -- eine
/// deterministisch GESTREUTE Wahl unter allen Spalten, deren Kosten
/// hoechstens `SPALTEN_TOLERANZ` ueber dem Minimum liegen. Ohne Seed
/// (Bestandsverhalten, auch in allen bisherigen Tests) gewinnt bei
/// Gleichstand/Naehe weiterhin die KLEINSTE Spaltennummer -- stabil,
/// deterministisch, `<` statt `<=` beim Minimum-Vergleich.
///
/// WARUM Streuung ueberhaupt noetig ist: ohne jede Platte sind alle 6 Spalten
/// exakt gleich teuer (6,0) -- ohne Streuung waere die Zielspalte damit fuer
/// JEDE Partie zu Beginn IMMER Spalte 0, und ein frueher Wechsel weg von
/// Spalte 0 braeuchte einen Kostenunterschied, der sich oft erst spaet
/// einstellt. Das Verteilungs-Gate (Nutzer-Ergaenzung) prueft genau das:
/// Ereignisse muessen auf allen sechs Spalten auftauchen, nicht nur auf 0.
fn choose_column(kosten: [f64; 6]) -> usize {
    let min_kosten = kosten.iter().cloned().fold(f64::INFINITY, f64::min);
    let kandidaten: Vec<usize> = (0..6usize).filter(|&c| kosten[c] - min_kosten <= SPALTEN_TOLERANZ).collect();
    if kandidaten.len() <= 1 {
        return kandidaten.first().copied().unwrap_or(0);
    }
    match PARTIE_SEED.with(|c| c.get()) {
        None => kandidaten[0],
        Some(seed) => kandidaten[index_from_seed(seed, kandidaten.len())],
    }
}

thread_local! {
    /// Partie-Seed fuer die Kosten-Streuung in [`choose_column`] (Task 7c).
    /// `None` = kein Seed gesetzt -- Bestandsverhalten (kleinste
    /// Spaltennummer bei Gleichstand/Naehe).
    static PARTIE_SEED: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };

    /// Runde 4, Baustein 1: letzte Substitution durch [`ziel_spalte_fuer_
    /// player`]s Vollendbarkeits-Sicherheitsnetz (natuerlicher Kandidat, neue
    /// Spalte), fuer den naechsten [`trace_line`]-Aufruf zum Ablesen/
    /// Loeschen (Nutzer-Vorgabe: "Der Wechsel muss im [SB]-Trace als eigenes
    /// Ereignis erscheinen"). KEIN Partie-Zustand (anders als eine fruehere
    /// Fassung, siehe Moduldoku) -- wird bei jedem `target_column_for_player`-
    /// Aufruf frisch bewertet, nur bei einer tatsaechlichen Substitution
    /// gesetzt.
    static LETZTER_WECHSEL: std::cell::Cell<Option<(usize, usize)>> = const { std::cell::Cell::new(None) };

    /// Runde 4, Baustein 3 (zweite Nutzer-Korrektur, "Material zuerst,
    /// Forderung danach"): true, wenn die letzte [`preference_dome_choice`]-
    /// Entscheidung eine Kachel/Rotation gewaehlt hat, die eine Zelle mit
    /// EXAKT der schon in ihrer Musterreihe liegenden Farbe versorgt (der
    /// "Jackpot" der Nutzer-Vorgabe). Wird bei jedem `preference_dome_choice`-
    /// Aufruf frisch gesetzt (kein Leck-Risiko wie bei `PARTIE_SEED`, weil
    /// es keinen Partie-Bezug hat, sondern nur den letzten Dome-Entscheid).
    static LETZTER_JACKPOT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Setzt (oder loescht mit `None`) den Partie-Seed fuer DIESEN Thread --
/// gleiches Muster wie `net_mcts::set_game_shaping_weight`/
/// `provocation::set_target_column_seed`. Aufrufer MUSS am Partieende (oder vor
/// der naechsten Partie desselben Threads) mit `None`/dem neuen Seed
/// ueberschreiben, sonst leckt der Wert in die naechste Partie.
pub(crate) fn set_game_seed(seed: Option<u64>) {
    PARTIE_SEED.with(|c| c.set(seed));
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
            SpaceType::Special => {
                // §16-Default AUS: Special-Zellen bleiben wie in §14
                // unberuecksichtigt (eigene, farbunabhaengige Trigger-
                // Bedingung). §16-EIN: eine offene Special-Zelle ist
                // vollendbar, wenn ihre 3 Slot-Nachbarn es sind -- SIE sind
                // die eigentliche Farbforderung, die Special-Zelle selbst
                // hat keine.
                if !special_active() {
                    continue;
                }
                for &(rr, cc) in &slot_neighbours(r, spalte) {
                    if !cell_is_completable(player, rr, cc, verbleibend) {
                        return false;
                    }
                }
            }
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

/// Runde 4, Baustein 1: die beste VOLLENDBARE Spalte, wenn die vom Kosten-
/// Kandidaten natuerlich gewaehlte Spalte unvollendbar ist. "Beste" heisst
/// zuerst meiste bereits gefuellte Zellen (Nutzer-Vorgabe: "vorhandene Zellen
/// hoch gewichten -- Umschwenken auf eine 4/6-Spalte schlaegt Neuanfang"),
/// dann die guenstigsten Kosten als Tie-Break. Ohne JEDE vollendbare Spalte
/// (spaetes Spiel, sehr seltener Grenzfall) faellt die Funktion auf die
/// gewohnte Kostenwahl zurueck -- ein Zwang zu einer nachweislich
/// unvollendbaren Spalte waere kein Fortschritt.
fn choose_best_completable_column(player: &PlayerBoard, verbleibend: &[i64; 5], kosten: &[f64; 6]) -> usize {
    let gefuellte_zellen = |c: usize| -> i32 {
        (0..6usize)
            .filter(|&r| player.dome_grid.get_space(r, c).map_or(false, |sp| sp.is_filled()))
            .count() as i32
    };
    let mut kandidaten: Vec<usize> = (0..6usize).filter(|&c| column_is_completable(player, c, verbleibend)).collect();
    if kandidaten.is_empty() {
        return choose_column(*kosten);
    }
    kandidaten.sort_by(|&a, &b| {
        gefuellte_zellen(b)
            .cmp(&gefuellte_zellen(a))
            .then(kosten[a].partial_cmp(&kosten[b]).unwrap())
    });
    kandidaten[0]
}

/// Zielspalte fuer Spieler `pi`: die gewohnte Kostenwahl aus [`choose_column`]
/// (frisch bei jedem Aufruf), mit einem Vollendbarkeits-Sicherheitsnetz
/// (Runde 4, Baustein 1) darueber -- ist der natuerliche Kandidat unvollendbar,
/// weicht die Funktion auf [`choose_best_completable_column`] aus und
/// vermerkt das in [`LETZTER_WECHSEL`] fuer den naechsten Trace-Aufruf.
fn target_column_for_player(state: &GameState, pi: usize) -> usize {
    let player = &state.players[pi];
    let verbleibend = crate::color_supply::remaining_colors(state);
    let kosten: [f64; 6] = std::array::from_fn(|c| column_cost(player, c, &verbleibend));
    // FRISCH bei jedem Aufruf, wie in Runde 1-3 -- KEIN gespeichertes
    // "bisheriges Ziel" mehr (fruehere Fassung dieser Funktion hielt eine
    // Spalte per `LETZTES_ZIEL`-Thread-Local fest und wechselte nur bei
    // Unvollendbarkeit; VIER volle 20-Seed-Messungen zeigten damit
    // durchgehend 0,70-2,45 statt Runde 3s 5,95 vertikale Punkte -- die
    // Stur-Bindung nahm der Kosten-Formel genau die Reaktionsfaehigkeit, die
    // Runde 3 bereits erfolgreich validiert hatte, ohne einen belegten
    // Gegenwert (Teil 1 der Blocker-Aufspaltung zeigt 0 von 14 Mauer-Zellen
    // in Kategorie "Farbe nie verfuegbar" -- das Problem, das die Bindung
    // loesen sollte, war empirisch gar nicht die dominante Ursache). Siehe
    // PREREG_provocation.md §14 fuer die volle Messreihe.
    let kandidat = choose_column(kosten);

    // §15-Entscheidung: Default (unset) ist AUS -- kein Arm der
    // Entkonfundierung uebertraf 5,95, also bleibt die Runde-3-Konfiguration
    // der aktive Stand (Vorab-Regel des Koordinators). `MOSAIC_SPALTENBAU_
    // SICHERHEITSNETZ=1` schaltet Baustein 1 gezielt wieder ein.
    if !safety_net_active() {
        return kandidat;
    }

    // Runde 4, Baustein 1 (weiterhin aktiv, aber als reiner SICHERHEITSNETZ-
    // Filter ueber der unveraenderten Kostenwahl, nicht als Ersatz dafuer):
    // ist die naturgemaess billigste Spalte gerade unvollendbar (Farbe fuer
    // eine offene Zeile objektiv erschoepft), wird auf die beste VOLLENDBARE
    // Alternative ausgewichen. `still_reachable_colors` (nicht `verbleibend`)
    // ist hier die richtige Zahl -- siehe dortige Doku.
    let erreichbar = crate::color_supply::still_reachable_colors(state, pi);
    if column_is_completable(player, kandidat, &erreichbar) {
        return kandidat;
    }
    let neu = choose_best_completable_column(player, &erreichbar, &kosten);
    if neu != kandidat {
        LETZTER_WECHSEL.with(|c| c.set(Some((kandidat, neu))));
    }
    neu
}

/// Deterministische Mischung Seed -> Index `0..n` -- identisches SplitMix64-
/// Muster wie `net_mcts::game_weight_from_seed`/`provocation::spalte_aus_
/// seed` (aufeinanderfolgende Partie-Seeds unterscheiden sich im Self-Play
/// oft nur in den unteren Bits, eine rohe Modulo-Bildung ergaebe eine Treppe
/// statt einer Streuung). `n == 0` kommt hier nie vor (Aufrufer filtert immer
/// mindestens den Minimum-Eintrag selbst ein), degradiert defensiv auf 0.
fn index_from_seed(seed: u64, n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z % n as u64) as usize
}

/// Ziel-Spalte fuer den AKTIVEN Spieler -- frisch aus `state` berechnet, KEIN
/// gespeicherter Zustand. Genau dadurch "erlaubt" die Funktion einen Wechsel,
/// wenn die bisherige Ziel-Spalte unbedienbar wird (Nutzer-Vorgabe): der
/// naechste Aufruf sieht den neuen Brettzustand und kann eine andere Spalte
/// liefern, ohne dass irgendwo ein Flag geloescht werden muesste (kein
/// Leck-Risiko wie bei `provocation::AUTO_SPALTE`/`set_target_column_seed`).
/// Auswahl unter den guenstigsten Kandidaten: siehe [`choose_column`].
pub(crate) fn target_column(state: &GameState) -> Option<usize> {
    if !is_active() {
        return None;
    }
    Some(target_column_for_player(state, state.current_player))
}

// ── Wiederverwendung: Stein-Zug- und Tiling-Praeferenz mit dynamischer Spalte ──

/// Stein-Zug-Praeferenz, IDENTISCHE Logik zu `provocation::preference_move`, aber
/// mit der je Entscheid dynamisch bestimmten Spalte statt `MOSAIC_VORZUG_SPALTE`.
/// [`overpresence_preference`] als zweite Vorzugsstufe wurde GEBAUT und GEMESSEN,
/// ist aber NICHT verkettet -- siehe der lange Kommentar im Funktionskoerper
/// fuer den gemessenen Grund (2/20 statt 15-16/20 Netz-Siege).
pub(crate) fn preference_move(state: &GameState) -> Option<Action> {
    let spalte = target_column(state)?;
    crate::provocation::preference_move_for_column(state, spalte)
        // §16 (Special-Zellen-Baustein): `preference_move_for_column` sieht nur
        // die Zielspalte selbst -- eine offene Special-Zelle braucht aber
        // ihre 3 Slot-Nachbarn, die oft in der NACHBAR-Spalte liegen. Zweite
        // Vorzugsstufe (Default AUS, siehe `special_active`): liefert `None`,
        // solange kein Nachbar offen ist -- KEIN zusaetzliches Risiko wie
        // `overpresence_preference` (siehe unten), weil sie nur bei einer
        // KONKRETEN, schon platzierten Special-Zelle ueberhaupt greift, nicht
        // bei jeder Fruehphasen-Entscheidung ohne Kandidat.
        .or_else(|| {
            let player = &state.players[state.current_player];
            let zellen = special_neighbour_cells(player, spalte);
            if zellen.is_empty() {
                None
            } else {
                crate::plate_builder::preference_move_for_cells(state, &zellen)
            }
        })
    // [`overpresence_preference`] BEWUSST NICHT verkettet: die erste volle
    // Runde-4-Messung mit dieser Stufe im Vorzugspfad brach von 15-16/20 auf
    // 2/20 Netz-Siege ein (McNemar p=0.0001, sofort mit einer 6-Seed-Sonde
    // ohne diese Stufe repliziert: 5/6 bleibt bei der gewohnten Grössenordnung
    // -- Isolation eindeutig). Grund vermutet: `preference_move_for_column`
    // greift nur, wenn eine ZIELSPALTEN-spezifische Zelle passt (schmal,
    // genau die Situationen aus §11/§12); `overpresence_preference` greift
    // JEDESMAL, wenn das nicht der Fall ist -- also auf einem GROSSEN Teil
    // aller Fruehphasen-Entscheidungen -- und ersetzt dort die Netz-Suche
    // durch eine Ein-Kriterium-Heuristik (nur Farbmenge + Zeilentiefe), die
    // Strafleiste/Gegner/andere Wertungsplatten komplett ignoriert. Exakt
    // das Muster aus §7 ("Beschneidung zu stark", Endstand-Kollaps) -- nur
    // ueber die Vorzugs- statt die Aktionsmengen-Seite. Bleibt als GETESTETE,
    // aber UNVERDRAHTETE Funktion stehen (siehe `overpresence_preference`-Tests)
    // fuer eine spaetere, enger gefasste Fassung (z.B. nur als zusaetzliches
    // Suchsignal statt als Suche-ersetzender Vorzug).
}

/// §16: Slot-Nachbarn ALLER noch offenen Special-Zellen der Zielspalte --
/// leere Liste, wenn Baustein AUS oder keine offene Special-Zelle vorliegt.
/// Geteilt zwischen [`preference_move`] (Drafting) und [`preference_tiling_step`]
/// (Tiling) -- beide reichen die Liste an die generische Zellen-Mechanik aus
/// `plate_builder.rs` durch (`preference_move_for_cells`/`tiling_vorzug_fuer_
/// zellen`), statt eine eigene Praeferenzlogik zu duplizieren.
fn special_neighbour_cells(player: &PlayerBoard, spalte: usize) -> Vec<(usize, usize)> {
    special_neighbour_cells_for_list(player, &cells_column_list(spalte))
}

/// §18 (Diagonalen-Baustein, Koordinator-Auftrag 2026-08-13): Generalisierung
/// von [`special_neighbour_cells`] auf eine BELIEBIGE Zielzellen-Liste, nicht
/// nur eine Spalte -- fuer `plate_builder.rs`s generische Kriterien
/// (Diagonalen, Ecken, Zeilen, ...), die keine `spalte: usize` haben,
/// sondern eine `&[(usize, usize)]`-Liste. Findet alle offenen Special-Zellen
/// INNERHALB der Liste und liefert ihre Slot-Nachbarn (koennen ausserhalb der
/// Liste liegen, z.B. in einer Nachbar-Spalte -- das ist der Punkt).
pub(crate) fn special_neighbour_cells_for_list(player: &PlayerBoard, zellen: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut v = Vec::new();
    if !special_active() {
        return v;
    }
    for &(r, c) in zellen {
        let Some(sp) = player.dome_grid.get_space(r, c) else { continue };
        if sp.is_filled() || sp.space_type != SpaceType::Special {
            continue;
        }
        v.extend_from_slice(&slot_neighbours(r, c));
    }
    v
}

fn cells_column_list(spalte: usize) -> [(usize, usize); 6] {
    std::array::from_fn(|r| (r, spalte))
}

/// Runde 4, Baustein 3 (zweite Nutzer-Korrektur 2026-08-13): "ich nehm
/// ueberpraesente farben aus der fabrik und platziere sie in den unteren
/// reihen. erst dann waehl ich die passende kuppel aus." -- eine ZWEITE
/// Vorzugsstufe, unabhaengig von einer bestimmten Zielspalte (die hat ja noch
/// keine Platte, kann also noch keine Farbforderung stellen): unter den JETZT
/// tatsaechlich nehmbaren Farben (`generate_valid_moves`) wird die
/// ueberpraesenteste gewaehlt (hoechster `remaining_colors`-Wert -- am
/// wenigsten verbraucht, nicht die im aktuellen Angebot haeufigste Kopie, das
/// waere ein reiner Momentaufnahme-Zufall) und in die TIEFSTE Musterreihe
/// gelegt, die diese Farbe laut Spielregeln gerade annehmen darf (`place.
/// row_index` aus einem bereits VALIDIERTEN Zug -- die Regel-Prüfung selbst
/// bleibt in `validation.rs`, hier wird nur unter den erlaubten Zuegen
/// gewaehlt). Tiefste Reihe zuerst, weil sie die meisten Kopien braucht (bis
/// zu 6) und die laengste Anlaufzeit hat -- Ueberfluss zaehlt dort am
/// meisten (wortgleiche Nutzer-Begruendung).
///
/// Bewusst KEINE Ziel-Zeilen-Pruefung wie `preference_move_for_column` -- diese
/// Stufe kennt noch keine feste Zielspalte, sie bindet nur Material, die
/// Kuppelwahl (Runde 4, Baustein 3, [`cell_value`]) entscheidet spaeter,
/// welche Zellen davon profitieren.
// Absichtlich NICHT in `preference_move` verkettet (siehe dortiger Kommentar) --
// bleibt fuer eine spaetere, enger gefasste Fassung UND die eigenen Tests
// stehen, produktiv also `dead_code` aus Compiler-Sicht.
#[allow(dead_code)]
pub(crate) fn overpresence_preference(state: &GameState) -> Option<Action> {
    if !is_active() {
        return None;
    }
    if state.phase != crate::state::Phase::Drafting || state.round_number > 4 {
        return None;
    }
    let verbleibend = crate::color_supply::remaining_colors(state);
    let moves = crate::validation::generate_valid_moves(state);

    // Feste Farbreihenfolge (`TileColor::NORMAL`) statt eines HashSets --
    // dessen Iterationsreihenfolge ist PRO INSTANZ zufaellig (Rust
    // `RandomState`), zwei Aufrufe fuer DENSELBEN Zustand koennten bei einem
    // Gleichstand in `verbleibend` sonst unterschiedliche Farben liefern.
    // Gefunden ueber `plate_builder::mosaic_spaltenbau_an_ist_verhaltens
    // identisch_zur_direkten_ansteuerung`, die genau das prueft.
    let mut bestes: Option<(i64, TileColor)> = None;
    for &farbe in TileColor::NORMAL.iter() {
        let im_angebot = moves.iter().any(|m| m.take.color == farbe && (0..=5).contains(&m.place.row_index));
        if !im_angebot {
            continue;
        }
        let Some(i) = crate::color_supply::color_index(farbe) else { continue };
        let wert = verbleibend[i];
        if bestes.map_or(true, |(bw, _)| wert > bw) {
            bestes = Some((wert, farbe));
        }
    }
    let ueberpraesent = bestes?.1;

    moves
        .into_iter()
        .filter(|m| m.take.color == ueberpraesent && (0..=5).contains(&m.place.row_index))
        .max_by_key(|m| m.place.row_index)
        .map(Action::Stone)
}

/// Tiling-Routing-Praeferenz, IDENTISCHE Logik zu
/// `tiling_solver::preference_tiling_step`, aber mit der dynamischen Spalte.
/// Aufrufstelle: `tiling_solver::best_first_step_exact_or_valued` (PRUEFT
/// diese Funktion ZUERST, dann erst den Env-Knopf-Pfad) -- ohne das wuerde
/// eine im Drafting korrekt gelieferte Farbe beim Tiling in eine andere
/// Rasterzelle wandern (der in `preference_tiling_step`s Doku genannte
/// 10-von-18-Blocker waere fuer den Spaltenbauer unadressiert).
pub(crate) fn preference_tiling_step(state: &GameState, pi: usize) -> Option<TilingStep> {
    if !is_active() {
        return None;
    }
    // `pi` bewusst NICHT durch `state.current_player` ersetzt, sondern direkt
    // an [`target_column_for_player`] durchgereicht (Runde 4: dieselbe
    // Vollendbarkeits-/Wechsel-Buchhaltung wie Drafting/Dome, sonst wuerde
    // Tiling eine ANDERE, veraltete Spalte ansteuern als der Rest der
    // Entscheidungen derselben Runde).
    let spalte = target_column_for_player(state, pi);
    crate::tiling_solver::preference_tiling_step_for_column(state, pi, spalte).or_else(|| {
        // §16: dieselbe Slot-Nachbar-Erweiterung wie in `preference_move` --
        // eine bereits gebundene Farbe muss beim Tiling auch tatsaechlich
        // in die Special-Nachbarzelle geroutet werden, nicht nur beim
        // Drafting genommen worden sein.
        let player = &state.players[pi];
        let zellen = special_neighbour_cells(player, spalte);
        if zellen.is_empty() {
            None
        } else {
            crate::plate_builder::tiling_preference_for_cells(state, pi, &zellen)
        }
    })
}

// ── Hauptaufgabe 1: Kuppelplatten-Wahl steuert required_color ──────────────

/// Runde 4, Baustein 3 (zweite Nutzer-Korrektur 2026-08-13): Score einer
/// Normal-Zelle, deren Musterreihe schon GENAU die geforderte Farbe fuehrt --
/// der "Jackpot" der Nutzer-Vorgabe ("Reihe traegt X UND Zelle wuerde X
/// fordern"). Bewusst UEBER Wild (3.0), weil die Kuppelwahl laut Vorgabe
/// "dominant" danach gewichten soll, ob bereits gesammeltes Material sofort
/// verwertbar wird -- Wild bleibt zwar immer brauchbar, bindet aber KEIN
/// bereits gebundenes Material frei, waehrend ein Jackpot-Treffer genau das
/// tut (die Reihe kann dadurch frueher zum Tiling). Exakter Literal-Wert
/// (keine Rechnung), damit `slot_score`/`preference_dome_choice` einen Jackpot per
/// Gleichheitsvergleich sicher erkennen koennen (siehe `LETZTER_JACKPOT`).
const JACKPOT_WERT: f64 = 4.0;

/// Wie gut bedient `space` (bereits an Zeile `r` haengend gedacht) die
/// Ziel-Spalte, bevor die Platte ueberhaupt liegt? Wild ist immer gut (keine
/// Farbbindung noetig); Special neutral-gut (keine Farbbindung, aber auch
/// kein sofortiger Materialgewinn); eine Normal-Farbe ist am besten, wenn die
/// Musterreihe `r` schon GENAU diese Farbe fuehrt ([`JACKPOT_WERT`], Runde 4),
/// brauchbar, wenn die Reihe noch leer ist, und ungeeignet (0), wenn die
/// Reihe an eine andere Farbe gebunden ist.
pub(crate) fn cell_value(player: &PlayerBoard, r: usize, space: &DomeSpace) -> f64 {
    match space.space_type {
        SpaceType::Wild => 3.0,
        SpaceType::Special => 2.0,
        SpaceType::Normal => match (player.pattern_lines[r].color, space.required_color) {
            // §15-Entscheidung: Default (unset) ist AUS -> 2,5, der reine
            // Runde-3-Wert. `MOSAIC_SPALTENBAU_JACKPOT=1` schaltet Baustein 3a
            // gezielt wieder ein (JACKPOT_WERT=4,0).
            (Some(c), Some(x)) if c == x => {
                if jackpot_active() {
                    JACKPOT_WERT
                } else {
                    2.5
                }
            }
            (None, _) => 1.5,
            _ => 0.0,
        },
    }
}

/// Score einer (Kachel, Slot, Rotation)-Kombination fuer die Ziel-Spalte:
/// Summe von [`cell_value`] ueber die GENAU 2 Zellen, die nach Rotation in
/// die Ziel-Spalte fallen. `None`, wenn der Slot die Ziel-Spalte gar nicht
/// beruehrt (`slot_col != spalte / 2`) -- dann hat die Wahl fuer dieses Ziel
/// keine Bedeutung, der Spaltenbauer soll sich da nicht einmischen.
///
/// Geometrie (`DomeGrid::cell_to_dome_space`, board.rs:98, `dome.rs::
/// rotation_indices`): Slot `(slot_row, slot_col)` deckt Rasterzeilen
/// `2*slot_row`/`2*slot_row+1` und -spalten `2*slot_col`/`2*slot_col+1` ab.
/// Ziel-Spalte `spalte` liegt im Slot am Spalten-Offset `cc = spalte % 2`;
/// die zugehoerigen PLATZIERTEN Space-Indizes sind `cc` (obere Rasterzeile)
/// und `2+cc` (untere). `apply_rotation`/`rotated_spaces` setzen
/// `neue_spaces[i] = alte_spaces[idx[i]]` -- also liest man hier
/// UNROTIERT aus `tile.spaces[idx[i]]`, dieselbe Formel rueckwaerts.
fn slot_score(
    player: &PlayerBoard,
    tile: &DomeTile,
    slot_row: usize,
    slot_col: usize,
    rotation: u32,
    spalte: usize,
) -> Option<f64> {
    if slot_col != spalte / 2 {
        return None;
    }
    let idx = rotation_indices(rotation)?;
    let cc = spalte % 2;
    let top_row = slot_row * 2;
    let bottom_row = slot_row * 2 + 1;
    let top_space = &tile.spaces[idx[cc]];
    let bottom_space = &tile.spaces[idx[cc + 2]];
    Some(cell_value(player, top_row, top_space) + cell_value(player, bottom_row, bottom_space))
}

/// Kuppelplatten-Praeferenz: steuert BEIDE Stufen des zweistufigen
/// Kuppel-Suchknotens (`moves.rs::PendingDomeChoice`/`Action::ChooseDomeSlot`/
/// `Action::ChooseDomeRotation`) auf die dynamische Ziel-Spalte, PRAEFERENZ
/// wie `provocation::preference_move` -- greift nur, wenn ein Kandidat echten
/// Nutzen zeigt (`score > 0`), sonst `None` und das Netz entscheidet frei.
///
/// Aufrufstelle: dieselben Drafting-Entscheidpunkte wie `preference_move`
/// (self_play.rs) -- `drafting_actions` liefert `ChooseDomeSlot`/
/// `ChooseDomeRotation` als Kandidaten in DERSELBEN Aktionsliste, es ist also
/// keine eigene Codestelle, sondern dieselbe `.or_else(...)`-Kette.
///
/// Stufe 2 (Rotation, `pending_dome_choice` gesetzt) zuerst geprueft, weil
/// dort die einzig noch offene Entscheidung eine Zahl (Rotation) ist und der
/// Fall haeufiger vorkommt, sobald Stufe 1 einmal gegriffen hat.
/// `FromDrawStack` (Stapel-Variante) bewusst NICHT abgedeckt -- seltener Pfad
/// (Aktion A), siehe Bericht.
pub(crate) fn preference_dome_choice(state: &GameState) -> Option<Action> {
    if !is_active() {
        return None;
    }
    let spalte = target_column(state)?;
    let player = &state.players[state.current_player];
    // Runde 4, Baustein 3: pro Aufruf frisch gesetzt (kein Partie-Zustand,
    // siehe `LETZTER_JACKPOT`-Doku) -- eine Entscheidung ohne Kandidat darf
    // keinen Jackpot aus einer FRUEHEREN Entscheidung weitertragen.
    LETZTER_JACKPOT.with(|c| c.set(false));

    if let Some(choice) = &state.pending_dome_choice {
        return match choice {
            PendingDomeChoice::FromDisplay { dome_tile_id, slot_row, slot_col } => {
                if *slot_col != spalte / 2 {
                    return None;
                }
                let tile = state.dome_display.iter().find(|t| t.tile_id == *dome_tile_id)?;
                let mut best: Option<(f64, u32)> = None;
                for rot in [0u32, 90, 180, 270] {
                    let m = PlaceDomeTileMove {
                        dome_tile_id: *dome_tile_id,
                        slot_row: *slot_row,
                        slot_col: *slot_col,
                        rotation: rot,
                    };
                    if crate::game::validate_dome_move(state, &m).is_some() {
                        continue;
                    }
                    if let Some(score) = slot_score(player, tile, *slot_row, *slot_col, rot, spalte) {
                        if best.map_or(true, |(bs, _)| score > bs) {
                            best = Some((score, rot));
                        }
                    }
                }
                let ergebnis = best.filter(|(s, _)| *s > 0.0).map(|(_, rot)| Action::ChooseDomeRotation(rot));
                if let Some((_, rot)) = best.filter(|(s, _)| *s > 0.0) {
                    if combination_has_jackpot(player, tile, *slot_row, *slot_col, rot, spalte) {
                        LETZTER_JACKPOT.with(|c| c.set(true));
                    }
                }
                ergebnis
            }
            PendingDomeChoice::FromDrawStack { .. } => None,
        };
    }

    if !state.pending_stack_draw.is_empty() {
        return None;
    }
    if !player.can_place_dome_tile(state.round_number) || player.has_unplaced_start_tile() {
        return None;
    }
    let target_slot_col = spalte / 2;
    let mut best: Option<(f64, usize, usize, u32)> = None; // (score, tile_id, slot_row, rotation)
    for tile in &state.dome_display {
        for &(sr, sc) in &player.dome_grid.empty_slots() {
            if sc != target_slot_col {
                continue;
            }
            let mut best_rot_score: Option<(f64, u32)> = None;
            for rot in [0u32, 90, 180, 270] {
                let m = PlaceDomeTileMove {
                    dome_tile_id: tile.tile_id,
                    slot_row: sr,
                    slot_col: sc,
                    rotation: rot,
                };
                if crate::game::validate_dome_move(state, &m).is_some() {
                    continue;
                }
                if let Some(score) = slot_score(player, tile, sr, sc, rot, spalte) {
                    if best_rot_score.map_or(true, |(b, _)| score > b) {
                        best_rot_score = Some((score, rot));
                    }
                }
            }
            if let Some((score, rot)) = best_rot_score {
                if best.as_ref().map_or(true, |(bs, _, _, _)| score > *bs) {
                    best = Some((score, tile.tile_id, sr, rot));
                }
            }
        }
    }
    let gewinner = best.filter(|(s, _, _, _)| *s > 0.0);
    if let Some((_, tid, sr, rot)) = gewinner {
        if let Some(tile) = state.dome_display.iter().find(|t| t.tile_id == tid) {
            if combination_has_jackpot(player, tile, sr, target_slot_col, rot, spalte) {
                LETZTER_JACKPOT.with(|c| c.set(true));
            }
        }
    }
    gewinner.map(|(_, tid, sr, _)| {
        Action::ChooseDomeSlot(PlaceDomeTileMove {
            dome_tile_id: tid,
            slot_row: sr,
            slot_col: target_slot_col,
            rotation: 0,
        })
    })
}

/// Runde 4, Baustein 3: hat die (Kachel, Slot, Rotation)-Kombination fuer
/// `spalte` eine JACKPOT-Zelle unter den zwei betroffenen Positionen
/// (`slot_score`s Geometrie, siehe dortige Doku)? Exakter Gleichheitsvergleich
/// mit [`JACKPOT_WERT`] ist hier sicher, weil `cell_value` diesen Wert als
/// LITERAL zurueckgibt (keine Rechnung, kein Rundungsrisiko).
fn combination_has_jackpot(player: &PlayerBoard, tile: &DomeTile, slot_row: usize, _slot_col: usize, rotation: u32, spalte: usize) -> bool {
    let Some(idx) = rotation_indices(rotation) else { return false };
    let cc = spalte % 2;
    let top_row = slot_row * 2;
    let bottom_row = slot_row * 2 + 1;
    cell_value(player, top_row, &tile.spaces[idx[cc]]) == JACKPOT_WERT
        || cell_value(player, bottom_row, &tile.spaces[idx[cc + 2]]) == JACKPOT_WERT
}

// ── Entscheidungs-Spur (Nutzer-Ergaenzung 2026-08-13, VOR der Runde-2- ──────
// Abnahme angefordert): "damit die Iteration sieht, WIE die Entscheidungen
// fallen, nicht nur die Aggregate". `MOSAIC_SPALTENBAU_TRACE=1` (Default
// AUS, Paritaet unberuehrt) schreibt je Entscheidung EINE zusaetzliche
// Logzeile mit Praefix `[SB]` ueber den bestehenden `log_event`-Strom --
// ADDITIV, keine bestehende Logzeile aendert sich (der pre-push-Hook und
// `analyze_game_log.py`s Regexes haengen am Wortlaut der ALTEN Zeilen, siehe
// dortige Muster). `log_event` selbst haengt bereits `[R{runde}] ` vor jede
// Zeile -- die Zeilen hier tragen deshalb nur noch das `[SB]`-Praefix.

/// Liest `MOSAIC_SPALTENBAU_TRACE` einmalig (Prozess-Cache, gleiches Muster
/// wie `active_env`).
fn trace_env() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| match std::env::var("MOSAIC_SPALTENBAU_TRACE") {
        Err(_) => false,
        Ok(raw) => {
            let v = raw.trim();
            !v.is_empty() && v != "0"
        }
    })
}

fn trace_is_active() -> bool {
    trace_env()
}

/// Alle Farben, die JETZT irgendwo nehmbar sind (Fabriken, grosse Fabrik,
/// Mond, Stapel) -- direkt aus `validation::generate_valid_moves` extrahiert
/// statt Quellen einzeln nachzubauen (CLAUDE.md: Bestehendes wiederverwenden).
/// Gruppiert nach Quelle fuer die Log-Lesbarkeit ("welche Farben in welchen
/// Quellen verfuegbar" -- Nutzer-Vorgabe).
fn offer_summary(state: &GameState) -> String {
    let mut nach_quelle: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> =
        std::collections::BTreeMap::new();
    for m in crate::validation::generate_valid_moves(state) {
        let quelle = match m.take.source {
            crate::moves::TakeSource::SmallFactorySun => {
                format!("F{}s", m.take.factory_id.unwrap_or(0))
            }
            crate::moves::TakeSource::SmallFactoryMoon => match m.take.factory_id {
                Some(id) => format!("F{id}m"),
                None => "Mond".to_string(),
            },
            crate::moves::TakeSource::LargeFactorySun => "GFs".to_string(),
            crate::moves::TakeSource::LargeFactoryMoon => "GFm".to_string(),
        };
        nach_quelle.entry(quelle).or_default().insert(format!("{:?}", m.take.color));
    }
    if nach_quelle.is_empty() {
        return "keine_zuege".to_string();
    }
    nach_quelle
        .into_iter()
        .map(|(q, farben)| format!("{q}:{}", farben.into_iter().collect::<Vec<_>>().join("+")))
        .collect::<Vec<_>>()
        .join(";")
}

/// Warum existierte KEIN Vorzugs-Kandidat fuer `spalte`? Erste Zeile in
/// `spalte` mit einem konkreten, benennbaren Blockade-Grund (Nutzer-Vorgabe:
/// "geforderte Farbe nicht im Angebot? Reihe blockiert mit anderer Farbe?
/// Zelle schon voll? Slot fehlt?"). Special-Zeilen werden uebersprungen (sie
/// nehmen nie eine Farbe entgegen, sind also kein Vorzugs-Blocker in diesem
/// Sinn); Wild-Zeilen nur, wenn ueberhaupt keine Farbe im Angebot ist (jede
/// Farbe qualifiziert dort, siehe `provocation::preference_move_for_column`).
fn no_preference_reason(state: &GameState, player: &PlayerBoard, spalte: usize) -> String {
    let angebot: std::collections::HashSet<TileColor> = crate::validation::generate_valid_moves(state)
        .into_iter()
        .map(|m| m.take.color)
        .collect();
    for r in 0..6usize {
        let Some(sp) = player.dome_grid.get_space(r, spalte) else {
            continue; // "Slot fehlt" -- kein benennbarer Blocker in DIESER Zeile.
        };
        if sp.is_filled() {
            continue; // "Zelle schon voll" -- ebenfalls kein aktueller Blocker.
        }
        match sp.space_type {
            SpaceType::Special => continue,
            SpaceType::Wild => {
                if angebot.is_empty() {
                    return format!("Zeile{r}:keine_farbe_im_angebot(Wild)");
                }
            }
            SpaceType::Normal => {
                let Some(need) = sp.required_color else { continue };
                if let Some(gebunden) = player.pattern_lines[r].color {
                    if gebunden != need {
                        return format!("Zeile{r}:reihe_gebunden_an_{gebunden:?}_statt_{need:?}");
                    }
                }
                if !angebot.contains(&need) {
                    return format!("Zeile{r}:farbe_{need:?}_nicht_im_angebot");
                }
            }
        }
    }
    "keine_offene_zeile_in_zielspalte".to_string()
}

/// Baut (bei aktivem Trace-Knopf UND aktivem Spaltenbau) eine `[SB]`-Logzeile
/// fuer EINE Entscheidung, sonst `None`. Rein lesend (`&GameState`) -- der
/// Aufrufer schreibt die Zeile per `state.log_event(..)` NACH der
/// Entscheidung (dort ist wieder `&mut GameState` verfuegbar).
///
/// `entscheidungstyp`: "Drafting" | "Dome" | "Tiling".
/// `vorzug_kandidat`: die vom AUFRUFER schon ermittelte Praeferenz-Aktion
/// (`column_build`/`provocation`, VOR dem Fallback auf die Netz-Suche) -- bei
/// `None` haelt diese Funktion selbst fest, WARUM keine existierte.
pub(crate) fn trace_line(
    state: &GameState,
    pi: usize,
    entscheidungstyp: &str,
    vorzug_kandidat: Option<&dyn std::fmt::Debug>,
    gespielte_aktion: &dyn std::fmt::Debug,
) -> Option<String> {
    if !trace_is_active() || !is_active() {
        return None;
    }
    let player = &state.players[pi];
    let verbleibend = crate::color_supply::remaining_colors(state);
    let kosten: [f64; 6] = std::array::from_fn(|c| column_cost(player, c, &verbleibend));
    // Runde 4: dieselbe Vollendbarkeits-/Wechsel-Buchhaltung wie die
    // eigentlichen Vorzugsfunktionen -- der Aufrufer hat sie fuer DIESE
    // Entscheidung bereits einmal durchlaufen (self_play.rs ruft den Vorzug
    // vor `trace_line` auf), ein zweiter Aufruf hier ist idempotent (siehe
    // `target_column_for_player`-Doku: kein erneuter Wechsel, wenn die Spalte
    // sich seit dem ersten Aufruf nicht veraendert hat) und stellt sicher,
    // dass die Trace-Zeile GENAU das Ziel zeigt, das der Vorzug tatsaechlich
    // verwendet hat -- nicht eine eigene, davon abweichende Neuberechnung.
    let ziel = target_column_for_player(state, pi);
    let wechsel = LETZTER_WECHSEL.with(|c| c.take());
    let jackpot = if entscheidungstyp == "Dome" { LETZTER_JACKPOT.with(|c| c.get()) } else { false };
    let mut sortiert: Vec<(usize, f64)> = (0..6usize).map(|c| (c, kosten[c])).collect();
    sortiert.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
    let top2 = sortiert
        .iter()
        .take(2)
        .map(|(c, k)| format!("{c}:{k:.2}"))
        .collect::<Vec<_>>()
        .join(",");

    let vorzug = match vorzug_kandidat {
        // "VorzugAktion" bewusst NICHT "Aktion" (Namenskollision mit dem
        // AEUSSEREN `Aktion=`-Feld der Zeile weiter unten, das die
        // tatsaechlich GESPIELTE Aktion trägt -- zwei Felder mit demselben
        // Namen waeren fuer `tools/column_build_trace.py`s Parser nicht mehr
        // eindeutig trennbar, weil beide Rust-Debug-Text mit Leerzeichen
        // enthalten koennen).
        Some(a) => format!("ja VorzugAktion={a:?}"),
        None => format!("nein Grund={}", no_preference_reason(state, player, ziel)),
    };

    let angebot_teil = if entscheidungstyp == "Drafting" {
        format!(" Angebot={}", offer_summary(state))
    } else {
        String::new()
    };
    // Runde 4: Zielwechsel und Kuppel-Jackpot als eigene, additive Felder --
    // beide bewusst NUR gesetzt, wenn sie diese Entscheidung betreffen (kein
    // "Wechsel=nein"/"Jackpot=nein"-Rauschen in jeder Zeile, das Parsen in
    // `tools/column_build_trace.py` bleibt einfach: Feld da -> Ereignis war da).
    let wechsel_teil = match wechsel {
        Some((alt, neu)) => format!(" Wechsel={alt}->{neu} Grund=unvollendbar"),
        None => String::new(),
    };
    let jackpot_teil = if jackpot { " Jackpot=ja".to_string() } else { String::new() };

    Some(format!(
        "[SB] Spieler={pi} Typ={entscheidungstyp} Ziel={ziel} Top2=[{top2}] \
         Vorzug={vorzug} Aktion={gespielte_aktion:?}{angebot_teil}{wechsel_teil}{jackpot_teil}"
    ))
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

    #[test]
    fn default_aus_liefert_ueberall_none() {
        set_active_override_for_test(Some(false));
        let game = drafting_game(1);
        assert_eq!(target_column(&game.state), None);
        assert_eq!(preference_move(&game.state), None);
        assert_eq!(preference_dome_choice(&game.state), None);
        assert!(preference_tiling_step(&game.state, 0).is_none());
        set_active_override_for_test(None);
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
