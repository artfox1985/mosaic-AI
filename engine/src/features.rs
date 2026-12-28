//! Port von `engine/py/neural_net.py::state_to_tensor` und `action_to_id` nach Rust
//! (für den Network-Modus / Phase B). Arbeitet auf dem `serialize::state_to_json`-
//! Value — 1:1-Abbild der Python-Dict-Logik, damit die Feature-Reihenfolge und
//! -Normalisierung EXAKT übereinstimmen (per Paritätstest gegen Python verifiziert).

use serde_json::Value;

use crate::dome::{DomeSpace, SpaceType};
use crate::feature_formula::FeatureFormula;
use crate::round_end::{can_complete_row_with_chips, row_has_open_matching_slot};
use crate::scoring::{player_line_features, player_scoring_features};
use crate::state::{GameState, Phase};
use crate::tile::TileColor;
use crate::tiling_solver::solve_round_final_score;

/// Feature-Vektor-Länge (= `config.INPUT_SIZE`). EINZIGE Quelle der Wahrheit
/// für die ONNX-Eingabegröße — bei jeder Feature-Änderung hier UND in
/// config.py aktualisieren (sonst `Net::load`-Shape-Mismatch beim Inferieren).
pub const INPUT_SIZE: usize = 888; // 884 + 4 geordnete eigene Designs (Abschnitt 18, R2/P.16, 2026-09-18)
// 714 + 8 Plattentyp-Sicht + 10 Strafleisten-Farben + 12 Phantom-Anteile = 744
// (Abschnitte 12-14, v24-b04, 2026-09-05); + 11 Abschnitt 15 = 755;
// + 39 Abschnitt 16 (Sicht-Anbau v29-b03) = 794;
// + 90 Abschnitt 17 (Tiling-Projektion, Variante C, v29-b07) = 884;
// + 4 Abschnitt 18 (geordnete eigene Designs, R2/P.16) = 888.

/// Per-Kriterium-Normalisierung der 8 Wertungsplatten-Punkte (= `SCORE_NORM`).
const SCORE_NORM: [f32; 8] = [18.0, 42.0, 20.0, 12.0, 20.0, 22.0, 12.0, 24.0];

/// Farb-String → COLOR_MAP-Index (blau=0 … türkis=4), sonst -1.
fn color_idx(s: Option<&str>) -> i64 {
    match s {
        Some("blau") => 0,
        Some("gelb") => 1,
        Some("rot") => 2,
        Some("schwarz") => 3,
        Some("türkis") => 4,
        _ => -1,
    }
}

/// COLOR_ID_MAP/DOME_COLOR_MAP: blau=1 … türkis=5, sonst 0.
fn color_id_1based(s: Option<&str>) -> f32 {
    match s {
        Some("blau") => 1.0,
        Some("gelb") => 2.0,
        Some("rot") => 3.0,
        Some("schwarz") => 4.0,
        Some("türkis") => 5.0,
        _ => 0.0,
    }
}

/// FILLED_ID_MAP: leer=0, blau=1 … türkis=5, special=6.
fn filled_id(s: Option<&str>) -> f32 {
    match s {
        Some("blau") => 1.0,
        Some("gelb") => 2.0,
        Some("rot") => 3.0,
        Some("schwarz") => 4.0,
        Some("türkis") => 5.0,
        Some("special") => 6.0,
        _ => 0.0,
    }
}

fn phase_id(s: &str) -> f32 {
    match s {
        "tiling" => 1.0,
        "end" => 2.0,
        "final" => 3.0,
        _ => 0.0, // drafting / start_placement
    }
}

/// Holt ein Zahlenarray `k` aus `obj`, auf Länge `n` (0-gepolstert).
fn arr_n(obj: Option<&Value>, k: &str, n: usize) -> Vec<f64> {
    let mut v: Vec<f64> = obj
        .and_then(|o| o.get(k))
        .and_then(|x| x.as_array())
        .map(|a| a.iter().map(|y| y.as_f64().unwrap_or(0.0)).collect())
        .unwrap_or_default();
    v.resize(n, 0.0);
    v
}

fn num(obj: &Value, k: &str) -> f64 {
    obj.get(k).and_then(|x| x.as_f64()).unwrap_or(0.0)
}

// ── Abschnitt 15: Kuppelstapel-Wissen (Variante B) ───────────────────────────
//
// PREREG_dome_stack_information_sets.md par.7 (B) und par.15f,
// PREREG_v28_window.md par.4/par.6 (Arm v28-b02). Variante A hat den
// Wissensstand in die SUCHE gebracht (`GameState::dome_pool_known_blocks`,
// state.rs); ohne Merkmal sieht der Value-/Policy-Kopf davon nichts. Diese
// elf Werte sind der additive Anhang, mit dem das NETZ dasselbe sieht wie die
// Suche -- sichtkonform aus Sicht des Spielers am Zug, exakt die Sichtregel
// von `serialize::dome_pool_view` (eigener Block mit Reihenfolge, fremder nur
// als Menge, Praefix nur als Laenge).
//
// NICHT noch einmal die oberste Stapelplatte: die steht seit v24-b04 im
// Vektor (Abschnitt 12).

/// Zahl der Positionen des obersten EIGENEN Blocks, deren Typ einzeln kodiert
/// wird (oben zuerst). Vier, weil eine Kuppelplatte vier Felder hat und ein
/// Ziehvorgang in dieser Groessenordnung liegt; groessere Bloecke tragen ihren
/// Rest weiter ueber die Zaehler.
const DOME_POOL_TOP_TYPES: usize = 4;

/// Laenge des Anhangs aus Abschnitt 15 (1 Praefix + 3 eigen + 4 Typen + 3 fremd).
pub const DOME_POOL_KNOWLEDGE_VALUES: usize = 1 + 3 + DOME_POOL_TOP_TYPES + 3;

/// Rohzaehlung des Kuppelstapel-Wissens, bevor normiert wird. Beide Encoder-
/// Pfade fuellen dieselbe Struktur (der JSON-Pfad aus dem Record-Feld
/// `dome_pool_view`, der Direktpfad aus dem `GameState`), und
/// [`push_dome_pool_knowledge`] ist die EINZIGE Stelle, die daraus
/// Vektorwerte macht -- so kann die Reihenfolge der elf Werte nicht zwischen
/// den Pfaden auseinanderlaufen.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct DomePoolKnowledge {
    unknown_prefix: usize,
    own_len: usize,
    own_special: usize,
    own_wild: usize,
    /// Typ je Position des OBERSTEN eigenen Blocks, oben zuerst:
    /// +1 Spezial, -1 Wild, 0 = Position existiert nicht.
    top_types: [f32; DOME_POOL_TOP_TYPES],
    foreign_len: usize,
    foreign_special: usize,
    foreign_wild: usize,
}

/// Haengt die elf Werte aus Abschnitt 15 an, in dieser Reihenfolge:
///
/// | Index (ab 744) | Bedeutung | Normierung |
/// | --- | --- | --- |
/// | 0 | Laenge des unbekannten Praefix | / 18 |
/// | 1 | Laenge aller EIGENEN Bloecke | / 18 |
/// | 2 | Spezial-Zaehler der eigenen Bloecke | / 9 |
/// | 3 | Wild-Zaehler der eigenen Bloecke | / 9 |
/// | 4..8 | Typ der obersten 4 Positionen des obersten eigenen Blocks | +1/-1/0 |
/// | 8 | Laenge aller FREMDEN Bloecke | / 18 |
/// | 9 | Spezial-Zaehler der fremden Bloecke | / 9 |
/// | 10 | Wild-Zaehler der fremden Bloecke | / 9 |
///
/// 18 = [`crate::dome::NUM_DOME_TILE_DESIGNS`] (der ganze Stapel), 9 =
/// [`crate::dome::NUM_SPECIAL_DOME_TILES`] (Spezial- wie Wild-Platten gibt es
/// je neun). Damit liegen alle Laengen- und Zaehlwerte in [0, 1] und die
/// Typwerte in {-1, 0, +1}.
fn push_dome_pool_knowledge(f: &mut Vec<f32>, k: &DomePoolKnowledge) {
    let len_norm = crate::dome::NUM_DOME_TILE_DESIGNS as f32;
    let count_norm = crate::dome::NUM_SPECIAL_DOME_TILES as f32;
    f.push(k.unknown_prefix as f32 / len_norm);
    f.push(k.own_len as f32 / len_norm);
    f.push(k.own_special as f32 / count_norm);
    f.push(k.own_wild as f32 / count_norm);
    for t in k.top_types {
        f.push(t);
    }
    f.push(k.foreign_len as f32 / len_norm);
    f.push(k.foreign_special as f32 / count_norm);
    f.push(k.foreign_wild as f32 / count_norm);
}

/// Wissensstand aus dem Record-/Frontend-Feld `dome_pool_view`
/// (`serialize.rs`). FEHLT das Feld, sind alle elf Werte 0 -- so lesen sich
/// Alt-Records (v25 bis v27) und alte Schnappschuesse, dieselbe Toleranz wie
/// bei `dome_wild_remaining_frac`/`col_f_max`. Bewusst KEIN Rueckfall auf
/// "alles unbekannt = Praefix gleich Stapellaenge": ein Alt-Record soll das
/// Merkmal ausgeschaltet sehen, nicht eine erfundene Sicht.
fn dome_pool_knowledge_from_json(v: &Value) -> DomePoolKnowledge {
    let mut k = DomePoolKnowledge::default();
    let view = match v.get("dome_pool_view") {
        Some(x) if x.is_object() => x,
        _ => return k,
    };
    k.unknown_prefix = view.get("unknown_prefix").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
    let blocks = match view.get("blocks").and_then(|x| x.as_array()) {
        Some(b) => b,
        None => return k,
    };
    let mut own_seen = false;
    for b in blocks {
        let len = b.get("len").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
        let special = b.get("special").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
        let wild = b.get("wild").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
        if b.get("own").and_then(|x| x.as_bool()).unwrap_or(false) {
            k.own_len += len;
            k.own_special += special;
            k.own_wild += wild;
            if !own_seen {
                own_seen = true;
                if let Some(types) = b.get("types").and_then(|x| x.as_array()) {
                    for (i, slot) in k.top_types.iter_mut().enumerate() {
                        *slot = match types.get(i).and_then(|t| t.as_str()) {
                            Some("special") => 1.0,
                            Some("wild") => -1.0,
                            _ => 0.0,
                        };
                    }
                }
            }
        } else {
            k.foreign_len += len;
            k.foreign_special += special;
            k.foreign_wild += wild;
        }
    }
    k
}

/// Wissensstand direkt aus dem `GameState` -- dieselbe Ableitung wie
/// `serialize::dome_pool_view` (inklusive der dortigen Saettigung an der
/// Poolgrenze), damit `state_to_features_direct` und der JSON-Pfad Wert fuer
/// Wert uebereinstimmen (bewacht von `direct_matches_json_path_*`).
fn dome_pool_knowledge_from_state(state: &GameState) -> DomePoolKnowledge {
    let mut k = DomePoolKnowledge::default();
    let pool_len = state.dome_tile_pool.len();
    let viewer = state.current_player;
    k.unknown_prefix = state.dome_pool_unknown_prefix_len();
    let mut start = k.unknown_prefix.min(pool_len);
    let mut own_seen = false;
    for b in &state.dome_pool_known_blocks {
        let end = (start + b.len).min(pool_len);
        let slice = &state.dome_tile_pool[start..end];
        let special = slice.iter().filter(|t| t.is_special_type()).count();
        let wild = slice.len() - special;
        if b.returner == viewer {
            k.own_len += b.len;
            k.own_special += special;
            k.own_wild += wild;
            if !own_seen {
                own_seen = true;
                for (i, slot) in k.top_types.iter_mut().enumerate() {
                    *slot = match slice.get(i) {
                        Some(t) if t.is_special_type() => 1.0,
                        Some(_) => -1.0,
                        None => 0.0,
                    };
                }
            }
        } else {
            k.foreign_len += b.len;
            k.foreign_special += special;
            k.foreign_wild += wild;
        }
        start = end;
    }
    k
}

// == Abschnitt 16: Sicht-Anbau (Sicht-Arm v29-b03) ===========================
//
// PREREG_stack_top_feature.md par.13/par.15 (Nachtrag 02:35) und
// PREREG_v29_window.md par.6c. Abschnitt 15 hat den Wissensstand am
// Kuppelstapel nachgetragen; diese 39 Werte schliessen die restlichen
// Sichtpunkte der Inventur (par.10). Kriterium des Arms ist
// SICHTGLEICHHEIT, nicht Elo (par.1) -- ein flaches Arena-Ergebnis ist
// ausdruecklich kein Grund, sie zurueckzunehmen.
//
// DRAUSSEN bleiben die 18 Design-Bits der eigenen Ziehserie (P.3): die
// Vorderseiten sind erst bekannt, wenn der Spieler AUFHOERT zu ziehen
// (par.16); sie waehrend der Serie zu zeigen waere Netz-sieht-MEHR. Deshalb
// INPUT_SIZE 794 und nicht 812.

/// Hoechstzahl einer Farbe im Turm (`tile.rs::TILES_PER_COLOR`).
const SIGHT_TOWER_COLOR_NORM: f32 = 13.0;
/// Obergrenze fuer den Bestand gehaltener Bonuschips eines Spielers:
/// [`crate::board::BONUS_CHIPS_PER_ROUND`] (2) mal fuenf Runden.
///
/// Das Record-Feld `unused_chip_count` zaehlt den BESTAND, nicht alle je
/// erhaltenen Chips: eingesetzte werden entfernt (`round_end.rs` Z.649).
/// Die Prereg par.15 hatte /4 angesetzt; die Zahl war unbelegt und ist am
/// 2026-09-13 korrigiert worden (Nutzer: "ich kann maximal 10 chips in 5
/// runden bekommen", bestaetigt an `board.rs` Z.240). Mit /4 waeren Werte
/// bis 2,5 moeglich gewesen und die [0, 1]-Konvention von Abschnitt 15
/// gebrochen; gemessen lag der hoechste Bestand bei 8 (n = 3.032
/// Spielerstaende, Grundmenge ein Stueck des v29-Korpus).
const SIGHT_BONUS_CHIP_NORM: f32 = (crate::board::BONUS_CHIPS_PER_ROUND * 5) as f32;
/// Zahl der Musterreihen; `tiled_max_row` laeuft -1..5, normiert (x + 1)/6.
const SIGHT_PATTERN_LINE_COUNT: f32 = 6.0;
/// Obergrenze fuer die Zahl eigener Bloecke im Kuppelstapel (Prereg: /6).
const SIGHT_OWN_BLOCK_COUNT_NORM: f32 = 6.0;
/// Die sechs Phasen in der Reihenfolge von `state.rs::Phase`.
const SIGHT_PHASE_ORDER: [&str; 6] = [
    "start_placement",
    "drafting",
    "tiling",
    "scoring",
    "end",
    "final",
];

/// Steht bei irgendeinem Spieler die Startsetzung noch aus?
///
/// Quelle ist `players[i].start_placed`, das `serialize.rs:283` als
/// `!start_tile_pending` schreibt. Fehlt das Feld (Alt-Snappschuesse vor dem
/// Bau), gilt die Startsetzung als erledigt -- so bleibt der Sichtpunkt fuer
/// Bestandskorpora unveraendert und die Aenderung ist dort bitidentisch.
fn start_placement_pending_json(v: &Value) -> bool {
    v.get("players")
        .and_then(|x| x.as_array())
        .map(|ps| {
            ps.iter().any(|p| {
                p.get("start_placed")
                    .and_then(|x| x.as_bool())
                    .map(|placed| !placed)
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false)
}

/// Laenge des Anhangs aus Abschnitt 16: P.3 (3) + P.7 (6) + P.9 (5) +
/// P.11 (2) + P.12 (18) + P.13 (2) + P.14 (2) + P.15 (1).
pub const SIGHT_VALUES: usize =
    3 + SIGHT_PHASE_ORDER.len() + 5 + 2 + crate::dome::NUM_DOME_TILE_DESIGNS + 2 + 2 + 1;

/// Rohstand der Sichtpunkte, bevor normiert wird. Wie bei Abschnitt 15
/// fuellen BEIDE Encoder-Pfade dieselbe Struktur, und
/// [`push_sight_values`] ist die einzige Stelle, die daraus Vektorwerte
/// macht -- so kann die Reihenfolge der 39 Werte nicht auseinanderlaufen.
/// Alles, was je Spieler gefuehrt wird, steht in ZUGREIHENFOLGE: Index 0 ist
/// der Spieler am Zug.
#[derive(Debug, Clone, PartialEq)]
struct SightValues {
    /// P.3: Zahl der in dieser Serie bereits gezogenen Platten, davon Wild,
    /// davon Spezial.
    drawn_len: usize,
    drawn_wild: usize,
    drawn_special: usize,
    /// P.7: Index in [`SIGHT_PHASE_ORDER`]; `None` = unbekannte Phase, dann
    /// bleiben alle sechs Bits 0.
    phase_index: Option<usize>,
    /// P.9: Zaehler je Normalfarbe im Turm.
    tower_colors: [usize; 5],
    /// P.11: gehaltene Bonuschips, Spieler am Zug zuerst.
    bonus_chips: [usize; 2],
    /// P.12: je Design (`tile_id` 0..17) wahr, wenn es in einem EIGENEN
    /// Block liegt. Nur die hat der Spieler am Zug beim Aufhoeren
    /// umgedreht; fremde Bloecke zeigen ihm nur die Rueckseite.
    known_designs: [bool; crate::dome::NUM_DOME_TILE_DESIGNS],
    /// P.13: Zahl der Platten VOR dem ersten eigenen Block (unbekannter
    /// Praefix mitgezaehlt) und Zahl eigener Bloecke.
    first_own_block_depth: usize,
    own_block_count: usize,
    /// P.14: `tiled_max_row` je Spieler, Spieler am Zug zuerst (-1..5).
    tiled_max_row: [i32; 2],
    /// P.15: ist der Spieler am Zug Startspieler der naechsten Runde?
    current_is_first_next: bool,
}

impl Default for SightValues {
    fn default() -> Self {
        SightValues {
            drawn_len: 0,
            drawn_wild: 0,
            drawn_special: 0,
            phase_index: None,
            tower_colors: [0; 5],
            bonus_chips: [0; 2],
            known_designs: [false; crate::dome::NUM_DOME_TILE_DESIGNS],
            first_own_block_depth: 0,
            own_block_count: 0,
            tiled_max_row: [-1; 2],
            current_is_first_next: false,
        }
    }
}

/// Haengt die 39 Werte aus Abschnitt 16 an, in dieser Reihenfolge:
///
/// | Index (ab 755) | Bedeutung | Normierung |
/// | --- | --- | --- |
/// | 0-2 | P.3 Ziehserie: Zahl gezogen, davon Wild, davon Spezial | / 18 |
/// | 3-8 | P.7 Phase als One-Hot ueber die sechs Phasen | 0/1 |
/// | 9-13 | P.9 Turm je Normalfarbe | / 13 |
/// | 14-15 | P.11 gehaltene Bonuschips, Spieler am Zug zuerst | / 10 |
/// | 16-33 | P.12 Design liegt in einem bekannten Block | 0/1 |
/// | 34 | P.13 Tiefe des ersten eigenen Blocks | / 18 |
/// | 35 | P.13 Zahl eigener Bloecke | / 6 |
/// | 36-37 | P.14 (tiled_max_row + 1), Spieler am Zug zuerst | / 6 |
/// | 38 | P.15 Spieler am Zug ist Startspieler der naechsten Runde | 0/1 |
fn push_sight_values(f: &mut Vec<f32>, s: &SightValues) {
    let len_norm = crate::dome::NUM_DOME_TILE_DESIGNS as f32;
    f.push(s.drawn_len as f32 / len_norm);
    f.push(s.drawn_wild as f32 / len_norm);
    f.push(s.drawn_special as f32 / len_norm);
    for i in 0..SIGHT_PHASE_ORDER.len() {
        f.push(if s.phase_index == Some(i) { 1.0 } else { 0.0 });
    }
    for c in s.tower_colors {
        f.push(c as f32 / SIGHT_TOWER_COLOR_NORM);
    }
    for c in s.bonus_chips {
        f.push(c as f32 / SIGHT_BONUS_CHIP_NORM);
    }
    for d in s.known_designs {
        f.push(if d { 1.0 } else { 0.0 });
    }
    f.push(s.first_own_block_depth as f32 / len_norm);
    f.push(s.own_block_count as f32 / SIGHT_OWN_BLOCK_COUNT_NORM);
    for r in s.tiled_max_row {
        f.push((r + 1) as f32 / SIGHT_PATTERN_LINE_COUNT);
    }
    f.push(if s.current_is_first_next { 1.0 } else { 0.0 });
}

/// Sichtstand aus dem Record (`state_to_json`). FEHLT ein Feld -- Alt-Records
/// vor v29 --, bleibt der zugehoerige Wert auf seinem Default, also
/// "Merkmal aus"; dieselbe Toleranz wie in Abschnitt 15, und bewusst kein
/// Rueckfall auf eine erfundene Sicht.
fn sight_values_from_json(v: &Value, formula: FeatureFormula) -> SightValues {
    let mut s = SightValues::default();

    // P.3 -- Ziehserie. `bonus > 0` ist der Spezial-Typ (`dome.rs`:
    // `is_special_type`), Wild ist der Rest.
    if let Some(draw) = v.get("pending_stack_draw").and_then(|x| x.as_array()) {
        s.drawn_len = draw.len();
        s.drawn_special = draw
            .iter()
            .filter(|t| t.get("bonus").and_then(|b| b.as_i64()).unwrap_or(0) > 0)
            .count();
        s.drawn_wild = s.drawn_len - s.drawn_special;
    }

    // P.7 -- Phase.
    //
    // KORREKTUR 2026-09-14 (Nutzer-Auftrag "kannst die phase korrigieren fuer die
    // startsetzung"): `phase` steht waehrend der Startsetzung auf "drafting", und
    // das ist KEIN Serialisierungsfehler -- `Phase::StartPlacement` wird im ganzen
    // Baum nie zugewiesen (geprueft: null Zuweisungen; Initialwert ist
    // `Phase::Drafting`, state.rs:542). Die Phase in der Spiellogik umzuschalten
    // waere ein Eingriff in 71 Vergleichsstellen quer durch elf Module, darunter
    // `mcts.rs` (Elo-Anker) und `round5.rs`; in `mcts.rs:431` heisst
    // `phase != Drafting` sogar TERMINAL.
    //
    // Deshalb wird die Startsetzung hier aus dem Zustand ABGELEITET statt aus dem
    // Phasenfeld: `serialize.rs:283` schreibt je Spieler `start_placed`, und solange
    // das bei irgendeinem Spieler `false` ist, steht eine Startsetzung aus. Damit
    // bekommt Index 0 des One-Hots endlich Gradienten -- bis hierher war er tot
    // (par.6d: Spaltennorm exakt 0), und das Netz konnte einen Startsetzungs-
    // Entscheid nicht von einem gewoehnlichen Draftingzug unterscheiden.
    // Die Spiellogik bleibt unberuehrt; der Anker faehrt netzlos und sieht den
    // Encoder gar nicht.
    if let Some(name) = v.get("phase").and_then(|x| x.as_str()) {
        s.phase_index = SIGHT_PHASE_ORDER.iter().position(|p| *p == name);
    }
    if start_placement_pending_json(v) {
        s.phase_index = SIGHT_PHASE_ORDER.iter().position(|p| *p == "start_placement");
    }

    // P.9 -- Turm je Farbe.
    if let Some(tc) = v.get("tower_colors").and_then(|x| x.as_array()) {
        for (i, slot) in s.tower_colors.iter_mut().enumerate() {
            *slot = tc.get(i).and_then(|x| x.as_u64()).unwrap_or(0) as usize;
        }
    }

    // P.11 und P.14 -- je Spieler, Spieler am Zug zuerst.
    let curr_pi = (v.get("current_player").and_then(|x| x.as_i64()).unwrap_or(0) as usize).min(1);
    if let Some(players) = v.get("players").and_then(|x| x.as_array()) {
        for (slot, pi) in [curr_pi, 1 - curr_pi].into_iter().enumerate() {
            let p = match players.get(pi) {
                Some(x) => x,
                None => continue,
            };
            s.bonus_chips[slot] =
                p.get("unused_chip_count").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
            s.tiled_max_row[slot] =
                p.get("tiled_max_row").and_then(|x| x.as_i64()).unwrap_or(-1) as i32;
        }
    }

    // Formel 2, B2: die Sperre `tiled_max_row` gilt nur im Tiling; davor traegt
    // sie den Wert der Vorrunde (Rauschen als Eingabe), dann -1 (Vektorwert 0).
    if formula.is_v2() && v.get("phase").and_then(|x| x.as_str()) != Some("tiling") {
        s.tiled_max_row = [-1; 2];
    }

    // P.12 und P.13 -- aus `dome_pool_view`. `designs` ist die SORTIERTE
    // Multimenge der `tile_id` und steht NUR am eigenen Block (serialize.rs):
    // die Vorderseite sieht allein, wer aufgehoert hat zu ziehen. Alt-Records
    // ohne das Feld lassen alle 18 Bits auf 0.
    if let Some(view) = v.get("dome_pool_view").filter(|x| x.is_object()) {
        let mut depth = view
            .get("unknown_prefix")
            .and_then(|x| x.as_u64())
            .unwrap_or(0) as usize;
        let mut own_seen = false;
        if let Some(blocks) = view.get("blocks").and_then(|x| x.as_array()) {
            for b in blocks {
                if b.get("own").and_then(|x| x.as_bool()).unwrap_or(false) {
                    if let Some(designs) = b.get("designs").and_then(|x| x.as_array()) {
                        for d in designs {
                            if let Some(i) = d.as_u64() {
                                if let Some(slot) = s.known_designs.get_mut(i as usize) {
                                    *slot = true;
                                }
                            }
                        }
                    }
                    s.own_block_count += 1;
                    if !own_seen {
                        own_seen = true;
                        s.first_own_block_depth = depth;
                    }
                }
                depth += b.get("len").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
            }
        }
    }

    // P.15 -- Startspieler der naechsten Runde.
    if let Some(fp) = v.get("first_player_next_round").and_then(|x| x.as_i64()) {
        s.current_is_first_next = fp as usize == curr_pi;
    }

    s
}

/// Sichtstand direkt aus dem `GameState` -- dieselbe Ableitung wie
/// `sight_values_from_json`, damit `state_to_features_direct` und der
/// JSON-Pfad Wert fuer Wert uebereinstimmen (bewacht von
/// `direct_matches_json_path_*`).
fn sight_values_from_state(state: &GameState, formula: FeatureFormula) -> SightValues {
    let mut s = SightValues::default();

    s.drawn_len = state.pending_stack_draw.len();
    s.drawn_special = state
        .pending_stack_draw
        .iter()
        .filter(|t| t.is_special_type())
        .count();
    s.drawn_wild = s.drawn_len - s.drawn_special;

    // P.7 -- Phase. Zwilling zur JSON-Seite oben, gleiche Ableitung: steht bei
    // irgendeinem Spieler die Startsetzung aus, ist der Sichtpunkt
    // "start_placement". `state.phase` ist dort "drafting" (Phase::StartPlacement
    // wird nie zugewiesen), siehe den Kommentar im JSON-Pfad.
    let phase_name = state.phase.as_str();
    s.phase_index = SIGHT_PHASE_ORDER.iter().position(|p| *p == phase_name);
    if state.players.iter().any(|p| p.start_tile_pending) {
        s.phase_index = SIGHT_PHASE_ORDER.iter().position(|p| *p == "start_placement");
    }

    // Spiegel von `serialize::color_counts` ueber `TileColor::NORMAL`.
    for t in &state.tower.tiles {
        if let Some(i) = crate::tile::TileColor::NORMAL.iter().position(|c| c == t) {
            s.tower_colors[i] += 1;
        }
    }

    let curr_pi = state.current_player.min(1);
    for (slot, pi) in [curr_pi, 1 - curr_pi].into_iter().enumerate() {
        if let Some(p) = state.players.get(pi) {
            s.bonus_chips[slot] = p.bonus_chips.len();
            s.tiled_max_row[slot] = p.tiled_max_row;
        }
    }
    // Formel 2, B2: Zwilling zur JSON-Seite.
    if formula.is_v2() && state.phase != Phase::Tiling {
        s.tiled_max_row = [-1; 2];
    }

    // P.12/P.13 mit derselben Saettigung an der Poolgrenze wie
    // `dome_pool_knowledge_from_state` und `serialize::dome_pool_view`.
    let pool_len = state.dome_tile_pool.len();
    let unknown_prefix = state.dome_pool_unknown_prefix_len();
    let mut start = unknown_prefix.min(pool_len);
    let mut depth = unknown_prefix;
    let mut own_seen = false;
    for b in &state.dome_pool_known_blocks {
        let end = (start + b.len).min(pool_len);
        if b.returner == state.current_player {
            // Nur der EIGENE Block ist aufgedeckt worden.
            for t in &state.dome_tile_pool[start..end] {
                if let Some(slot) = s.known_designs.get_mut(t.tile_id) {
                    *slot = true;
                }
            }
            s.own_block_count += 1;
            if !own_seen {
                own_seen = true;
                s.first_own_block_depth = depth;
            }
        }
        depth += b.len;
        start = end;
    }

    s.current_is_first_next = state.first_player_next_round == state.current_player;

    s
}

// == Abschnitt 17: Tiling-Projektion (Variante C, Arm v29-b07) ===============
//
// `PREREG_round_transition_search_sampling.md` par.18. Variante B hat die SUCHE
// das Tiling sehen lassen und ist negativ (par.17.9); Variante C gibt dem NETZ
// das projizierte Raster als Eingabe. 45 Werte je Spieler, in Zugreihenfolge
// (Spieler am Zug zuerst, wie die Abschnitte 5, 6, 13, 14 und 16):
//
//   36 Zellen "wird im Tiling DIESER Runde neu gefuellt" (0/1)
//    9 Slots  "wird in dieser Runde vollendet" (0/1)
//
// KEINE Skalare (Nutzer-Einwand 2026-09-17, par.18.1): die projizierten
// Rundenpunkte stehen als `estimated_score` schon im Spielerblock (Abschnitt 5),
// und ein Punkt-Skalar am Blattwert ist als K4 gemessen negativ
// (`PREREG_round_estimate_leaf_term.md` par.7c/7d).
//
// Wahrheitsquelle ist der BESTEHENDE Loeser
// (`tiling_solver::project_max_tiling`, dieselbe Rekursion wie
// `solve_max_tiling_points`) -- dieselbe Vorschau, die die Anzeige als
// `tiling_potenzial` zeigt. Sie gilt in jeder Phase; mitten im Drafting ist sie
// das Tiling der bis hier VOLLEN Musterreihen.

/// Laenge des Anhangs aus Abschnitt 17: je Spieler 36 Zellen plus 9 Slots.
pub const TILING_PROJECTION_VALUES: usize =
    2 * (crate::tiling_solver::PROJECTION_CELLS + crate::tiling_solver::PROJECTION_SLOTS);

// == S4-Eingangsvariante: Vektor OHNE Loeser-Werte ===========================
//
// `PREREG_entity_net_tiling.md` par.4i-f ("S4 DIREKT AUF S0"), Inventur in
// `docs/solver_inputs_inventory.md`. Die Variante ENTFERNT (statt zu nullen)
// zwei Gruppen von Werten, die aus dem Tiling-Loeser stammen:
//
//   * `estimated_score` im Spielerblock (Abschnitt 5, je Spieler Offset 1, 2 Werte),
//   * die Tiling-Projektion (Abschnitt 17, 90 Werte).
//
// Folge: der Vektor ist [`SOLVER_INPUT_VALUES`] = 92 Werte kuerzer, alles
// dahinter rutscht nach vorn (Reihenfolge der uebrigen Werte unveraendert).
// Wie E4, Chip-Gedaechtnis und Rundenabrechnung entscheidet die ENGINE an der
// Flach-Breite des geladenen Modells (`solver_free_legacy_width`), nicht an
// einem Knopf; der Knopf `MOSAIC_NO_SOLVER_INPUTS` gilt nur im Python-Encoder
// (Cache-Bau, Training, Sonden).

/// Zahl der entfernten Loeser-Werte: 2 x `estimated_score` + 90 Projektion.
pub const SOLVER_INPUT_VALUES: usize = 2 + TILING_PROJECTION_VALUES;
/// Basisbreite der Variante ohne Loeser-Werte.
pub const INPUT_SIZE_NO_SOLVER: usize = INPUT_SIZE - SOLVER_INPUT_VALUES;

/// Erster Index der 90 Werte der Tiling-Projektion (Abschnitt 17) im Bestandsvektor.
pub const SOLVER_PROJECTION_START: usize = 794;
/// Beginn des Spielerblocks (Punktestand, dann `estimated_score`) und seine Laenge.
const PLAYER_BLOCK_START: usize = 88;
const PLAYER_BLOCK_LEN: usize = 52;

/// Stellen der 92 Loeser-Werte im Vektor MIT ihnen, aufsteigend: `estimated_score` je Spieler
/// (Spielerblock ab 88, Offset 1, Block 52 lang), dann die 90 Werte der Tiling-Projektion ab 794.
/// EINZIGE Liste in Rust (Spiegel: `neural_net.SOLVER_INPUT_INDICES`); der native Pfad des
/// Tiling-Moduls (`entity_infer.rs`, Arm D3) und der Test der Variante lesen sie hier.
pub const SOLVER_INPUT_INDICES: [usize; SOLVER_INPUT_VALUES] = solver_input_indices();

const fn solver_input_indices() -> [usize; SOLVER_INPUT_VALUES] {
    let mut idx = [0usize; SOLVER_INPUT_VALUES];
    idx[0] = PLAYER_BLOCK_START + 1;
    idx[1] = PLAYER_BLOCK_START + PLAYER_BLOCK_LEN + 1;
    let mut i = 2;
    while i < SOLVER_INPUT_VALUES {
        idx[i] = SOLVER_PROJECTION_START + (i - 2);
        i += 1;
    }
    idx
}

/// Basisbreiten (vor Chip-Gedaechtnis und Rundenabrechnung), fuer die die
/// Variante gebaut ist: 888, E4 (936) und die zwei Breiten mit Zwischenstufen-Block
/// (`pending_stage.rs`, 1187/1235, g4). Die Block-Entscheidung laeuft an der
/// Bestandsbreite (`features_for_layout`), der Block steht im Puffer HINTER den
/// gestrichenen Loeser-Stellen (< 888), seine Lage verschiebt sich nur um 92.
const SOLVER_FREE_BASE_WIDTHS: [usize; 4] = [
    INPUT_SIZE,
    crate::supply_demand::SUPPLY_DEMAND_INPUT_SIZE,
    crate::pending_stage::PENDING_STAGE_ONLY_INPUT_SIZE,
    crate::pending_stage::PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE,
];

/// Ist `flat_width` die Flach-Breite eines Modells OHNE Loeser-Werte? Dann die
/// Breite desselben Layouts MIT Loeser-Werten (Bestandsbreite), an der die
/// uebrigen Block-Entscheidungen (`pending_stage::flat_blocks`) unveraendert
/// laufen. Erkannt wird nur an exakten Breiten (kein `>=`); jede Bestandsbreite
/// bleibt `None`, weil keine Bestandsbreite minus 92 eine andere Bestandsbreite
/// ist (Test `solver_free_widths_are_disjoint_from_legacy_widths`).
pub fn solver_free_legacy_width(flat_width: usize) -> Option<usize> {
    let legacy = flat_width.checked_add(SOLVER_INPUT_VALUES)?;
    let tail = [0usize, crate::chip_memory::CHIP_MEMORY_VALUES];
    let booked = [0usize, crate::margin_booked::MARGIN_BOOKED_VALUES];
    for base in SOLVER_FREE_BASE_WIDTHS {
        for t in tail {
            for b in booked {
                if legacy == base + t + b {
                    return Some(legacy);
                }
            }
        }
    }
    None
}

/// Zielbreite der Flach-Breite eines Modells nach Abzug der Loeser-Werte:
/// Gegenstueck zu [`solver_free_legacy_width`] fuer Werkzeuge, die die
/// Variante erzeugen.
pub fn solver_free_width_of(legacy_width: usize) -> usize {
    legacy_width.saturating_sub(SOLVER_INPUT_VALUES)
}

/// Haengt die 90 Werte aus Abschnitt 17 an: je Spieler in Zugreihenfolge erst
/// die 36 Zellen (Slot-Zeile, Slot-Spalte, Space-Index), dann die 9 Slots.
fn push_tiling_projection(f: &mut Vec<f32>, per_player: &[crate::tiling_solver::TilingProjection; 2]) {
    for proj in per_player {
        for cell in proj.newly_filled {
            f.push(if cell { 1.0 } else { 0.0 });
        }
        for slot in proj.newly_completed {
            f.push(if slot { 1.0 } else { 0.0 });
        }
    }
}

/// Projektion beider Spieler aus dem `GameState`, Spieler am Zug zuerst.
fn tiling_projection_from_state(state: &GameState) -> [crate::tiling_solver::TilingProjection; 2] {
    let curr = state.current_player.min(1);
    [
        crate::tiling_solver::project_max_tiling(state, curr),
        crate::tiling_solver::project_max_tiling(state, 1 - curr),
    ]
}

/// Projektion beider Spieler aus dem Record (`state_to_json`).
///
/// Der Loeser braucht einen `GameState`, und ein RECORD-FELD ist hier bewusst
/// NICHT der Weg: ein neues Feld wuerde erst eine Generation spaeter wirken
/// (Praezedenz P.12, `PREREG_stack_top_feature.md` par.17). Stattdessen dieselbe
/// Route, die der Planes-Export schon faehrt
/// (`lib.rs::state_planes_from_json`):
/// `json_to_state` mit festem Seed 0. Der RNG mischt dort ausschliesslich
/// verdeckte Bestaende (Beutel, Turm, Kuppelstapel, Chip-Vorrat) -- die
/// Projektion liest davon nichts, sie haengt allein an `state.players[..]`
/// (Herleitung im Kommentarblock ueber `tiling_solver::TilingKey`). Bewacht wird
/// das von `direct_matches_json_path_*`: beide Pfade muessen Wert fuer Wert
/// gleich sein.
///
/// Scheitert die Rekonstruktion (Alt-Schnappschuss ohne ein Pflichtfeld),
/// bleiben alle 90 Werte 0 -- dieselbe Toleranz wie in den Abschnitten 15/16,
/// also "Merkmal aus" statt einer erfundenen Projektion.
fn tiling_projection_from_json(v: &Value) -> [crate::tiling_solver::TilingProjection; 2] {
    use rand::rngs::StdRng;
    use rand::SeedableRng;
    let mut rng = StdRng::seed_from_u64(0);
    match crate::serialize::json_to_state(v, &mut rng) {
        Ok(state) => tiling_projection_from_state(&state),
        Err(_) => [crate::tiling_solver::TilingProjection::default(); 2],
    }
}

/// NUR die 90 Werte von Abschnitt 17, aus dem Record -- der Block, den der
/// Python-Zwilling aus dem Wheel holt (`lib.rs::tiling_projection_values_from_json`,
/// par.18.3 Punkt 4). Bitgleich zu dem, was `state_to_features` anhaengt: es ist
/// derselbe Aufruf.
pub fn tiling_projection_values_from_json(v: &Value) -> Vec<f32> {
    let mut f: Vec<f32> = Vec::with_capacity(TILING_PROJECTION_VALUES);
    push_tiling_projection(&mut f, &tiling_projection_from_json(v));
    f
}

// == Abschnitt 18: geordnete eigene Designs (R2 / Merkmal P.16) ==============
//
// `PREREG_dome_return_order.md` par.12.6 Bauvorgabe 2. Abschnitt 15 zeigt vom
// obersten EIGENEN Rueckgabeblock die TYPFOLGE der obersten vier Positionen
// (special/wild), Abschnitt 16 (P.12) die MENGE der eigenen Designs als 18
// Bits. Was beiden fehlt: WELCHES Design an welcher Position liegt. Genau dort
// ist die Value-Spannweite heute 0 (R1, par.12.4: 26,3 Prozent der Bloecke mit
// mindestens drei Platten sind typgleich).
//
// Vier Werte, dieselben vier Positionen wie die Typfolge
// ([`DOME_POOL_TOP_TYPES`]), damit beide Sichten dieselbe Tiefe haben.
// Quelle ist das Record-Feld `dome_pool_view.blocks[].designs_ordered`
// (`serialize.rs`), das nur am EIGENEN Block steht -- fremde Designs und erst
// recht deren Reihenfolge hat der Betrachter nie gesehen.

/// Laenge des Anhangs aus Abschnitt 18.
pub const ORDERED_DESIGN_VALUES: usize = DOME_POOL_TOP_TYPES;

/// Normierung der Design-Nummer: `tile_id / 17` (par.12.6 Bauvorgabe 2,
/// wortgleich). 17 = groesste `tile_id` bei
/// [`crate::dome::NUM_DOME_TILE_DESIGNS`] = 18 Designs, damit die Werte in
/// [0, 1] liegen.
///
/// BEWUSSTE MEHRDEUTIGKEIT, so registriert: Design 0 und "Position fehlt"
/// sind beide `0,0`. Die Prereg schreibt genau das vor; die Unterscheidung
/// liefert der NACHBAR-Abschnitt 15, dessen Typwert an derselben Position `0`
/// ist, wenn (und nur wenn) die Position fehlt.
const ORDERED_DESIGN_NORM: f32 = 17.0;

/// Haengt die vier Werte aus Abschnitt 18 an: Design-Nummer der Positionen
/// 0..3 des obersten eigenen Blocks, `0` wenn die Position fehlt oder das Feld
/// nicht da ist (Alt-Records lesen sich als "Merkmal aus").
fn push_ordered_designs(f: &mut Vec<f32>, ids: &[Option<usize>; ORDERED_DESIGN_VALUES]) {
    for slot in ids {
        f.push(match slot {
            Some(id) => *id as f32 / ORDERED_DESIGN_NORM,
            None => 0.0,
        });
    }
}

/// Aus dem Record-Feld `dome_pool_view.blocks[].designs_ordered`, oberster
/// EIGENER Block (dieselbe `own_seen`-Regel wie in
/// [`dome_pool_knowledge_from_json`]).
fn ordered_designs_from_json(v: &Value) -> [Option<usize>; ORDERED_DESIGN_VALUES] {
    let mut out = [None; ORDERED_DESIGN_VALUES];
    let Some(view) = v.get("dome_pool_view").filter(|x| x.is_object()) else { return out };
    let Some(blocks) = view.get("blocks").and_then(|x| x.as_array()) else { return out };
    for b in blocks {
        if !b.get("own").and_then(|x| x.as_bool()).unwrap_or(false) {
            continue;
        }
        if let Some(ids) = b.get("designs_ordered").and_then(|x| x.as_array()) {
            for (i, slot) in out.iter_mut().enumerate() {
                *slot = ids.get(i).and_then(|x| x.as_u64()).map(|x| x as usize);
            }
        }
        break; // nur der OBERSTE eigene Block
    }
    out
}

/// Dieselbe Ableitung direkt aus dem `GameState` -- Sichtregel und
/// Block-Zuschnitt wie in `serialize::dome_pool_view`, damit
/// `direct_matches_json_path_*` Wert fuer Wert gleich bleibt.
fn ordered_designs_from_state(state: &GameState) -> [Option<usize>; ORDERED_DESIGN_VALUES] {
    let mut out = [None; ORDERED_DESIGN_VALUES];
    let pool_len = state.dome_tile_pool.len();
    let viewer = state.current_player;
    let mut start = state.dome_pool_unknown_prefix_len().min(pool_len);
    for b in &state.dome_pool_known_blocks {
        let end = (start + b.len).min(pool_len);
        if b.returner == viewer {
            let slice = &state.dome_tile_pool[start..end];
            for (i, slot) in out.iter_mut().enumerate() {
                *slot = slice.get(i).map(|t| t.tile_id);
            }
            return out;
        }
        start = end;
    }
    out
}

/// Vollständiger Feature-Vektor aus dem State-Dict (`state_to_json`).
pub fn state_to_features(v: &Value) -> Vec<f32> {
    state_to_features_impl(v, true, FeatureFormula::V1)
}

/// Wie [`state_to_features`], mit waehlbarer Merkmalsformel (`feature_formula.rs`).
/// Unter Formel 2 rechnet der Flach-Abschnitt 11 aus dem ueber `json_to_state`
/// rekonstruierten Zustand statt `col_f_max` zu lesen.
pub fn state_to_features_with_formula(v: &Value, formula: FeatureFormula) -> Vec<f32> {
    state_to_features_impl(v, true, formula)
}

/// Wie [`state_to_features`], aber OHNE die Loeser-Werte (`SOLVER_INPUT_VALUES`,
/// 92 Stueck: `estimated_score` je Spieler und die Tiling-Projektion). Laenge
/// [`INPUT_SIZE_NO_SOLVER`]; kein Loeseraufruf. S4-Eingangsvariante,
/// `PREREG_entity_net_tiling.md` par.4i-f.
pub fn state_to_features_no_solver(v: &Value) -> Vec<f32> {
    state_to_features_impl(v, false, FeatureFormula::V1)
}

/// Wie [`state_to_features_no_solver`], mit waehlbarer Merkmalsformel.
pub fn state_to_features_no_solver_with_formula(v: &Value, formula: FeatureFormula) -> Vec<f32> {
    state_to_features_impl(v, false, formula)
}

/// Die sechs Werte von Abschnitt 11 unter Formel 2 aus dem Record: der Zustand
/// wird ueber `json_to_state` rekonstruiert (fester Seed 0; der RNG mischt nur
/// verdeckte Bestaende, die Zaehlung `still_reachable_colors` liest davon nichts).
/// Laesst sich der Zustand nicht rekonstruieren, ist das ein harter Fehler: ein
/// stiller Rueckfall auf `col_f_max` waere Formel 1 und mischte beide Formeln
/// unbemerkt in einen Formel-2-Datensatz.
fn column_fill_formula2_from_json(v: &Value) -> [f64; 6] {
    use rand::rngs::StdRng;
    use rand::SeedableRng;
    let mut rng = StdRng::seed_from_u64(0);
    let state = crate::serialize::json_to_state(v, &mut rng).unwrap_or_else(|e| {
        panic!("Formel 2: json_to_state scheitert ({e}); kein Rueckfall auf col_f_max (waere Formel 1)")
    });
    column_fill_formula2_from_state(&state)
}

/// Abschnitt 11 unter Formel 2 aus dem Zustand (B1).
fn column_fill_formula2_from_state(state: &GameState) -> [f64; 6] {
    let remaining = crate::color_supply::still_reachable_colors(state, state.current_player);
    crate::completability::achievable_column_fill(&state.players[state.current_player], &remaining)
}

fn state_to_features_impl(v: &Value, solver_inputs: bool, formula: FeatureFormula) -> Vec<f32> {
    let mut f: Vec<f32> = Vec::with_capacity(INPUT_SIZE);

    // 1. Globale Infos
    f.push((num(v, "round") / 6.0) as f32);
    let phase = v.get("phase").and_then(|x| x.as_str()).unwrap_or("drafting");
    f.push(phase_id(phase) / 3.0);
    // Beutel-Restbestand (max. 65 Fliesen zu Spielbeginn).
    f.push((num(v, "bag_count") / 65.0) as f32);
    // Beutel+Turm je Farbe (was insgesamt noch "im Umlauf" ist, bevor es
    // wieder auf ein Spielerbrett/Fabrik kommt) -- Nutzer-Anstoss: der Beutel
    // ist fuer die KI nicht direkt sichtbar, seine Zusammensetzung ist aber
    // deterministisch aus dem Rest rueckrechenbar (feste Gesamtzahl je Farbe
    // minus alles sichtbar Platzierte), direktes Auslesen liefert also
    // dieselbe Zahl, nur guenstiger. /13.0 = TILES_PER_COLOR (Bag+Turm einer
    // Farbe kann nie mehr als die Gesamtzahl je Farbe sein).
    let bag_colors = arr_n(Some(v), "bag_colors", 5);
    let tower_colors = arr_n(Some(v), "tower_colors", 5);
    for i in 0..5 {
        f.push(((bag_colors.get(i).copied().unwrap_or(0.0) + tower_colors.get(i).copied().unwrap_or(0.0)) / 13.0) as f32);
    }
    // Kuppelstapel-Maske (18, tile_id-Reihenfolge): 1, falls das Design noch
    // verdeckt im Stapel liegt -- welche Designs schon verbraucht/ausgelegt
    // sind, verraet dem Netz, was noch "lauert" (Nutzer-Anstoss, siehe
    // stage2_investigation.md).
    let dome_mask = arr_n(Some(v), "dome_pool_mask", 18);
    for i in 0..18 {
        f.push(dome_mask.get(i).copied().unwrap_or(0.0) as f32);
    }
    // Wild-Anteil der noch verdeckten Stapelplatten -- explizites Aggregat
    // ergaenzend zur rohen Maske oben, siehe `serialize::dome_wild_remaining_frac`
    // fuer die Begruendung. 0.5 als Fallback nur falls das Feld fehlt (alte
    // JSON-Snapshots ohne dieses Feld).
    f.push(
        v.get("dome_wild_remaining_frac")
            .and_then(|x| x.as_f64())
            .unwrap_or(0.5) as f32,
    );

    // 2. Wertungsplatten one-hot (8)
    let sids: Vec<i64> = v
        .get("scoring_tile_ids")
        .and_then(|x| x.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_i64()).collect())
        .unwrap_or_default();
    for i in 0..8 {
        f.push(if sids.contains(&i) { 1.0 } else { 0.0 });
    }

    // 3. Kleine Manufakturen: 5 Sun-Counts /5 + has_chip + chip_revealed
    let empty = Vec::new();
    let factories = v.get("factories").and_then(|x| x.as_array()).unwrap_or(&empty);
    for fac in factories {
        let mut counts = [0f32; 5];
        if let Some(sun) = fac.get("sun").and_then(|x| x.as_array()) {
            for c in sun {
                let id = color_idx(c.as_str());
                if (0..5).contains(&id) {
                    counts[id as usize] += 1.0;
                }
            }
        }
        for c in counts {
            f.push(c / 5.0);
        }
        f.push(if fac.get("bonus_chip").map_or(false, |x| !x.is_null()) { 1.0 } else { 0.0 });
        let revealed = fac.get("chip_revealed").and_then(|x| x.as_bool()).unwrap_or(false);
        f.push(if revealed { 1.0 } else { 0.0 });

        // Farben des Bonus-Chips (5-dim Maske) — NUR wenn aufgedeckt (sonst
        // versteckte Information, die kein Spieler kennt).
        let mut chip_mask = [0f32; 5];
        if revealed {
            if let Some(cols) = fac.get("bonus_chip").and_then(|x| x.get("colors")).and_then(|x| x.as_array()) {
                for c in cols {
                    let id = color_idx(c.as_str());
                    if (0..5).contains(&id) {
                        chip_mask[id as usize] = 1.0;
                    }
                }
            }
        }
        f.extend_from_slice(&chip_mask);
    }

    // 4. Große Manufaktur: 5 Sun-Counts /10
    let lf = v.get("large_factory").cloned().unwrap_or(Value::Null);
    let mut lf_sun = [0f32; 5];
    if let Some(sun) = lf.get("sun").and_then(|x| x.as_array()) {
        for c in sun {
            let id = color_idx(c.as_str());
            if (0..5).contains(&id) {
                lf_sun[id as usize] += 1.0;
            }
        }
    }
    for c in lf_sun {
        f.push(c / 10.0);
    }

    // Spieler (Ego-Perspektive)
    let players = v.get("players").and_then(|x| x.as_array()).unwrap_or(&empty);
    let curr_pi = v.get("current_player").and_then(|x| x.as_i64()).unwrap_or(0) as usize;
    let enemy_pi = 1 - curr_pi;
    if players.len() == 2 {
        let order = [(&players[curr_pi], curr_pi), (&players[enemy_pi], enemy_pi)];
        let chippable = v.get("chippable_tiling_rows").and_then(|x| x.as_array()).unwrap_or(&empty);

        // 5. Spielerblock (52 je Spieler)
        for (p, pi) in &order {
            f.push((num(p, "score") / 100.0) as f32);
            if solver_inputs {
                f.push((num(p, "estimated_score") / 100.0) as f32);
            }
            f.push(if p.get("marker").and_then(|x| x.as_bool()).unwrap_or(false) { 1.0 } else { 0.0 });

            if let Some(rows) = p.get("pattern_lines").and_then(|x| x.as_array()) {
                for row in rows {
                    let cap = row.get("capacity").and_then(|x| x.as_f64()).unwrap_or(1.0);
                    let cap = if cap < 1.0 { 1.0 } else { cap };
                    let n = row.get("tiles").and_then(|x| x.as_array()).map_or(0, |a| a.len()) as f64;
                    f.push((n / cap) as f32);
                    let cid = color_idx(row.get("color").and_then(|x| x.as_str()));
                    for i in 0..5i64 {
                        f.push(if i == cid { 1.0 } else { 0.0 });
                    }
                }
            }

            let floor_n = p.get("floor").and_then(|x| x.as_array()).map_or(0, |a| a.len()) as f32;
            f.push(floor_n / 4.0); // MAX_BROKEN=4 (nicht 7)
            f.push((num(p, "tokens_used") / 2.0) as f32);
            f.push((num(p, "chips_taken") / 2.0) as f32);

            let mut chip_cnt = [0f32; 5];
            if let Some(chips) = p.get("bonus_chips").and_then(|x| x.as_array()) {
                for chip in chips {
                    if let Some(cols) = chip.get("colors").and_then(|x| x.as_array()) {
                        for c in cols {
                            let id = color_idx(c.as_str());
                            if (0..5).contains(&id) {
                                chip_cnt[id as usize] += 1.0;
                            }
                        }
                    }
                }
            }
            for c in chip_cnt {
                f.push(c / 4.0);
            }

            // Chip-Abschließbarkeit Reihen 1..5
            for ri in 1..6i64 {
                let has = chippable.iter().any(|e| {
                    e.get("pi").and_then(|x| x.as_i64()) == Some(*pi as i64)
                        && e.get("ri").and_then(|x| x.as_i64()) == Some(ri)
                });
                f.push(if has { 1.0 } else { 0.0 });
            }
        }

        // 6. Kuppelzustand (9 Slots × 17, je Spieler)
        for (p, _) in &order {
            let dome = p.get("dome_grid").and_then(|x| x.as_array());
            for sr in 0..3 {
                for sc in 0..3 {
                    let slot = dome
                        .and_then(|d| d.get(sr))
                        .and_then(|r| r.as_array())
                        .and_then(|r| r.get(sc));
                    match slot {
                        Some(s) if !s.is_null() => {
                            f.push(1.0);
                            let spaces = s.get("spaces").and_then(|x| x.as_array());
                            for si in 0..4 {
                                let sp = spaces.and_then(|sp| sp.get(si));
                                let filled = sp.and_then(|x| x.get("filled")).and_then(|x| x.as_str());
                                f.push(filled_id(filled) / 6.0);
                                let req = sp.and_then(|x| x.get("color")).and_then(|x| x.as_str());
                                f.push(color_id_1based(req) / 5.0);
                                let typ = sp.and_then(|x| x.get("type")).and_then(|x| x.as_str()).unwrap_or("NORMAL");
                                f.push(match typ {
                                    "WILD" => 0.5,
                                    "SPECIAL" => 1.0,
                                    _ => 0.0,
                                });
                                let locked = sp.and_then(|x| x.get("locked")).and_then(|x| x.as_bool()).unwrap_or(false);
                                f.push(if locked { 1.0 } else { 0.0 });
                            }
                        }
                        _ => {
                            for _ in 0..17 {
                                f.push(0.0);
                            }
                        }
                    }
                }
            }
        }

        // 6b. Endwertungs-Features (37 je Spieler)
        for (p, _) in &order {
            let pts = p.get("scoring_tile_points");
            for i in 0..8 {
                let val = pts.and_then(|a| a.get(i)).and_then(|x| x.as_f64()).unwrap_or(0.0) as f32;
                f.push(val / SCORE_NORM[i]);
            }
            let geo = p.get("score_geo");
            for x in arr_n(geo, "row_fill", 6) {
                f.push((x / 6.0) as f32);
            }
            for x in arr_n(geo, "col_fill", 6) {
                f.push((x / 6.0) as f32);
            }
            for x in arr_n(geo, "diag_fill", 2) {
                f.push((x / 6.0) as f32);
            }
            for x in arr_n(geo, "row_colors", 6) {
                f.push((x / 5.0) as f32);
            }
            let g = |k: &str| geo.and_then(|o| o.get(k)).and_then(|x| x.as_f64()).unwrap_or(0.0);
            f.push((g("border_fill") / 20.0) as f32);
            for x in arr_n(geo, "corner_fill", 4) {
                f.push((x / 4.0) as f32);
            }
            f.push((g("wild_filled") / 8.0) as f32);
            f.push((g("wild_total") / 8.0) as f32);
            f.push((g("special_empty") / 8.0) as f32);
            f.push((g("special_total") / 8.0) as f32);
        }

        // 6c. Linien-Geometrie (23 je Spieler)
        for (p, _) in &order {
            let lg = p.get("line_geo");
            for x in arr_n(lg, "h_hist", 5) {
                f.push((x / 6.0) as f32);
            }
            for x in arr_n(lg, "v_hist", 5) {
                f.push((x / 6.0) as f32);
            }
            let cs = lg.and_then(|o| o.get("cluster_sq")).and_then(|x| x.as_f64()).unwrap_or(0.0);
            f.push((cs / 150.0) as f32);
            for x in arr_n(lg, "row_potential", 6) {
                f.push((x / 12.0) as f32);
            }
            for x in arr_n(lg, "col_potential", 6) {
                f.push((x / 12.0) as f32);
            }
        }
    }

    // 7. Mondseite kleine Fabriken (4 × 15)
    for fac in factories {
        let mut mf = [0f32; 15];
        if let Some(stacks) = fac.get("moon").and_then(|x| x.as_array()) {
            if let Some(stack) = stacks.first().and_then(|x| x.as_array()) {
                for (pos, stone) in stack.iter().rev().enumerate() {
                    if pos >= 3 {
                        break;
                    }
                    let id = color_idx(stone.as_str());
                    if id >= 0 {
                        mf[pos * 5 + id as usize] = 1.0;
                    }
                }
            }
        }
        for x in mf {
            f.push(x);
        }
    }

    // 8. GF Moon-Pool /10
    let mut pool = [0f32; 5];
    if let Some(m) = lf.get("moon").and_then(|x| x.as_array()) {
        for c in m {
            let id = color_idx(c.as_str());
            if id >= 0 {
                pool[id as usize] += 1.0;
            }
        }
    }
    for c in pool {
        f.push(c / 10.0);
    }

    // 9. Kuppel-Display (3 × 4 × 2)
    let display = v.get("dome_display").and_then(|x| x.as_array());
    for slot_idx in 0..3 {
        let plate = display.and_then(|d| d.get(slot_idx));
        let spaces = plate
            .and_then(|p| if p.is_null() { None } else { p.get("spaces") })
            .and_then(|x| x.as_array());
        for space_idx in 0..4 {
            match spaces.and_then(|s| s.get(space_idx)) {
                Some(space) => {
                    let filled = space.get("filled");
                    f.push(if filled.map_or(true, |x| x.is_null()) { 0.0 } else { 1.0 });
                    let req = space.get("color").and_then(|x| x.as_str());
                    f.push(color_id_1based(req) / 5.0);
                }
                None => {
                    f.push(0.0);
                    f.push(0.0);
                }
            }
        }
    }

    // 10. Kuppel-Stapel
    f.push((num(v, "dome_stack_count") / 20.0) as f32);

    // 11. Erreichbare Spaltenfuellung des ZIEHENDEN Spielers (6), ans Ende des
    // flachen Blocks (STATUS "(A) Zwei Erreichbarkeits-Eingabeebenen").
    // GELESEN, nicht gerechnet: die Formel steht einmal in
    // `plate_builder::achievable_column_fill` und wird in
    // `serialize::serialize_player` ausgewertet. 0.0 als Rueckfall nur fuer
    // alte Schnappschuesse ohne das Feld (gleiches Muster wie
    // `dome_wild_remaining_frac`).
    {
        let pi = num(v, "current_player") as usize;
        let f_max = v
            .get("players")
            .and_then(|ps| ps.get(pi))
            .and_then(|p| p.get("col_f_max"))
            .and_then(|x| x.as_array());
        // Formel 2 (B1): gerechnet aus dem Zustand, nicht aus `col_f_max` gelesen.
        let f2 = if formula.is_v2() { Some(column_fill_formula2_from_json(v)) } else { None };
        for c in 0..6usize {
            let x = match f2 {
                Some(vals) => vals[c],
                None => f_max
                    .and_then(|a| a.get(c))
                    .and_then(|x| x.as_f64())
                    .unwrap_or(0.0),
            };
            f.push((x / 6.0) as f32);
        }
    }

    // 12. Plattentyp-Sicht (PREREG_stack_top_feature.md par.6/par.10, v24-b04,
    // 2026-09-05): acht Werte ANS ENDE, Indizes 0..713 unveraendert.
    //   [top_is_special, top_is_wild]  -- Rueckseite der obersten Stapelplatte
    //                                     (`dome_stack_top_type`, offen sichtbar
    //                                     laut engine_manual.md:85); leerer
    //                                     Stapel oder altes JSON ohne Feld: 0/0.
    //   je Auslage-Slot [has_special, has_wild] -- der Typ des einen
    //                                     Nicht-Normal-Feldes der Platte; die
    //                                     Farbkodierung oben (Abschnitt 9) faellt
    //                                     fuer WILD und SPECIAL beide auf 0 und
    //                                     kann Design 2 und 8 nicht trennen
    //                                     (dome.rs). Leerer Slot: 0/0.
    // Altmodelle (714) sehen die Werte nie: `net.rs::build_inputs` kuerzt auf
    // die Modellbreite.
    {
        let top = v.get("dome_stack_top_type").and_then(|x| x.as_str());
        f.push(if top == Some("special") { 1.0 } else { 0.0 });
        f.push(if top == Some("wild") { 1.0 } else { 0.0 });
        let display = v.get("dome_display").and_then(|x| x.as_array());
        for slot_idx in 0..3 {
            let spaces = display
                .and_then(|d| d.get(slot_idx))
                .and_then(|p| if p.is_null() { None } else { p.get("spaces") })
                .and_then(|x| x.as_array());
            let (mut has_special, mut has_wild) = (0.0f32, 0.0f32);
            if let Some(spaces) = spaces {
                for sp in spaces {
                    match sp.get("type").and_then(|t| t.as_str()) {
                        Some("SPECIAL") => has_special = 1.0,
                        Some("WILD") => has_wild = 1.0,
                        _ => {}
                    }
                }
            }
            f.push(has_special);
            f.push(has_wild);
        }
    }

    // 13. Strafleisten-Farben (Nutzer 2026-09-05, PREREG_stack_top_feature.md
    // par.10): je Spieler in Zugreihenfolge (erst der Spieler am Zug, dann
    // der Gegner, wie Abschnitt 5) fuenf Farbzaehler der `floor`-Liste, /4
    // (MAX_BROKEN). Diese Fliesen wandern am Rundenende in den Turm und fehlen
    // bis dahin im Beutel+Turm-Zaehler (Abschnitt 1); mit den Farben kann das
    // Netz den Umlauf schliessen. Sichtbar fuer jeden am Tisch.
    // 14. Phantom-Anteil je Musterreihe (Nutzer 2026-09-05): `phantom_count /
    // capacity` fuer jede der sechs Reihen, je Spieler in Zugreihenfolge.
    // Abschnitt 5 zaehlt Phantome im Fuellgrad mit (fuer die Vollendung sind
    // sie echt), sie kehren am Rundenende aber NICHT in den Turm zurueck
    // (round_end.rs); ohne dieses Merkmal ueberschaetzt das Netz die Fliesen
    // auf den Brettern und den Ruecklauf. Die GUI zeigt Phantome weiss mit
    // farbigem Rand.
    {
        let curr_pi = v.get("current_player").and_then(|x| x.as_i64()).unwrap_or(0) as usize;
        let players = v.get("players").and_then(|x| x.as_array());
        let order = [curr_pi.min(1), 1 - curr_pi.min(1)];
        for pi in order {
            let mut counts = [0f32; 5];
            if let Some(floor) = players
                .and_then(|ps| ps.get(pi))
                .and_then(|p| p.get("floor"))
                .and_then(|x| x.as_array())
            {
                for t in floor {
                    let id = color_idx(t.as_str());
                    if id >= 0 {
                        counts[id as usize] += 1.0;
                    }
                }
            }
            for c in counts {
                f.push(c / 4.0);
            }
        }
        for pi in order {
            let rows = players
                .and_then(|ps| ps.get(pi))
                .and_then(|p| p.get("pattern_lines"))
                .and_then(|x| x.as_array());
            for r in 0..6 {
                let row = rows.and_then(|rs| rs.get(r));
                let cap = row.and_then(|x| x.get("capacity")).and_then(|x| x.as_f64()).unwrap_or(1.0).max(1.0);
                let ph = row.and_then(|x| x.get("phantom_count")).and_then(|x| x.as_f64()).unwrap_or(0.0);
                f.push((ph / cap) as f32);
            }
        }
    }

    // 15. Kuppelstapel-Wissen (Variante B) -- siehe `push_dome_pool_knowledge`
    // fuer die Belegung der elf Indizes. Quelle ist das Record-Feld
    // `dome_pool_view`; fehlt es (Alt-Records v25 bis v27), sind alle elf 0.
    push_dome_pool_knowledge(&mut f, &dome_pool_knowledge_from_json(v));

    // 16. Sicht-Anbau (Sicht-Arm v29-b03) -- siehe `push_sight_values` fuer
    // die Belegung der 39 Indizes. Quellen sind die Record-Felder
    // `pending_stack_draw`, `phase`, `tower_colors`, `unused_chip_count`,
    // `dome_pool_view`, `tiled_max_row` und `first_player_next_round`;
    // fehlt eines (Alt-Records vor v29), bleibt der zugehoerige Wert 0.
    push_sight_values(&mut f, &sight_values_from_json(v, formula));

    // 17. Tiling-Projektion (Variante C, Arm v29-b07) -- siehe
    // `push_tiling_projection` fuer die Belegung der 90 Indizes. Quelle ist der
    // Loeser auf dem ueber `json_to_state` rekonstruierten Zustand, nicht ein
    // Record-Feld (Begruendung an `tiling_projection_from_json`).
    if solver_inputs {
        push_tiling_projection(&mut f, &tiling_projection_from_json(v));
    }

    // 18. Geordnete eigene Designs (R2/P.16) -- siehe `push_ordered_designs`.
    // Quelle ist das Record-Feld `dome_pool_view.blocks[].designs_ordered`;
    // fehlt es (Alt-Records bis v29), sind alle vier 0.
    push_ordered_designs(&mut f, &ordered_designs_from_json(v));

    f
}

// ── Direkter Pfad (ohne JSON-Umweg) ──────────────────────────────────────────
//
// `state_to_features` oben geht über `serialize::state_to_json` (volle JSON-
// Serialisierung, u.a. mit String-Allokationen pro Farbe/Key) und liest die
// Werte dann per String-Vergleich wieder heraus -- gemessen ~34% der
// MCTS-Suchzeit (siehe examples/profile_clones.rs), obwohl JEDES gelesene
// Feld bereits als typisiertes Feld auf `GameState`/`PlayerBoard` verfügbar
// ist. `state_to_features_direct` liefert BYTE-IDENTISCHE Werte (siehe
// Paritätstest unten) direkt aus den Structs, ohne den JSON-Umweg -- NUR für
// den MCTS-Hot-Path (`net_mcts.rs::make_node`) gedacht. `state_to_json`
// bleibt für die echten JSON-API-Konsumenten (Python/JS-Frontend, `py.rs`,
// `self_play.rs`) unverändert bestehen.

/// TileColor → 0-basierter Index in `TileColor::NORMAL` (blau=0…türkis=4),
/// -1 sonst (z.B. `TileColor::Wild`) — Pendant zu `color_idx` oben.
fn color_idx_direct(c: TileColor) -> i64 {
    TileColor::NORMAL.iter().position(|&x| x == c).map(|i| i as i64).unwrap_or(-1)
}

/// COLOR_ID_MAP/DOME_COLOR_MAP: blau=1…türkis=5, sonst 0 — Pendant zu
/// `color_id_1based` oben.
fn color_id_1based_direct(c: Option<TileColor>) -> f32 {
    match c.map(color_idx_direct) {
        Some(i) if i >= 0 => (i + 1) as f32,
        _ => 0.0,
    }
}

/// FILLED_ID_MAP: leer=0, blau=1…türkis=5, special=6 — Pendant zu `filled_id`
/// oben, direkt auf einem `DomeSpace` statt einem JSON-"filled"-String.
fn filled_id_direct(sp: &DomeSpace) -> f32 {
    if sp.placed_special {
        6.0
    } else {
        color_id_1based_direct(sp.placed_color)
    }
}

fn phase_id_direct(p: Phase) -> f32 {
    match p {
        Phase::Tiling => 1.0,
        Phase::End => 2.0,
        Phase::Final => 3.0,
        _ => 0.0, // drafting / start_placement / scoring
    }
}

/// (Spieler-Index, Reihen-Index)-Paare, deren Musterreihe mit Bonusplättchen
/// komplettierbar ist — Pendant zu `serialize_chippable_tiling_rows`, aber
/// ohne JSON. NUR in der Tiling-Phase nicht-leer (identisch zum Original).
fn chippable_pairs_direct(state: &GameState) -> Vec<(usize, usize)> {
    if state.phase != Phase::Tiling {
        return Vec::new();
    }
    let mut result = Vec::new();
    for (pi, player) in state.players.iter().enumerate() {
        if player.bonus_chips.is_empty() {
            continue;
        }
        let tiled_max = player.tiled_max_row;
        for (ri, row) in player.pattern_lines.iter().enumerate() {
            if row.tiles.is_empty() || row.is_complete() {
                continue;
            }
            if (ri as i32) < tiled_max {
                continue;
            }
            if !can_complete_row_with_chips(player, ri) {
                continue;
            }
            let Some(color) = row.color else { continue };
            if row_has_open_matching_slot(player, ri, color) {
                result.push((pi, ri));
            }
        }
    }
    result
}

/// Erster Index der Kuppelstapel-Maske im Basisvektor
/// ([`state_to_features_direct`], Abschnitt 1): 3 globale Werte (Runde,
/// Phase, Beutelgroesse) + 5 Vorratswerte (Beutel+Turm je Farbe), dann
/// [`DOME_POOL_MASK_LEN`] Bits, Bit `tile_id` = 1, wenn diese Platte in
/// `dome_tile_pool` liegt. Bewacht von
/// `tests::dome_pool_mask_offset_matches_pool`.
pub const DOME_POOL_MASK_OFFSET: usize = 3 + 5;
/// Laenge der Kuppelstapel-Maske (alle 18 Designs).
pub const DOME_POOL_MASK_LEN: usize = crate::dome::NUM_DOME_TILE_DESIGNS;

/// Wie [`state_to_features`], aber direkt aus `GameState` gelesen -- kein
/// JSON-Zwischenschritt. Muss Feature-für-Feature IDENTISCH bleiben (siehe
/// `direct_matches_json_path_on_*`-Tests); jede Änderung hier braucht die
/// spiegelbildliche Änderung dort (und in `config.py`/`neural_net.py`).
pub fn state_to_features_direct(state: &GameState) -> Vec<f32> {
    state_to_features_direct_impl(state, true, FeatureFormula::V1)
}

/// Wie [`state_to_features_direct`], mit waehlbarer Merkmalsformel
/// (`feature_formula.rs`); `V1` ist bitgleich der Bestandsfunktion.
pub fn state_to_features_direct_with_formula(state: &GameState, formula: FeatureFormula) -> Vec<f32> {
    state_to_features_direct_impl(state, true, formula)
}

/// Wie [`state_to_features_direct`], aber OHNE die Loeser-Werte (siehe
/// [`state_to_features_no_solver`]); Laenge [`INPUT_SIZE_NO_SOLVER`].
pub fn state_to_features_direct_no_solver(state: &GameState) -> Vec<f32> {
    state_to_features_direct_impl(state, false, FeatureFormula::V1)
}

/// Wie [`state_to_features_direct_no_solver`], mit waehlbarer Merkmalsformel.
pub fn state_to_features_direct_no_solver_with_formula(state: &GameState, formula: FeatureFormula) -> Vec<f32> {
    state_to_features_direct_impl(state, false, formula)
}

fn state_to_features_direct_impl(state: &GameState, solver_inputs: bool, formula: FeatureFormula) -> Vec<f32> {
    let mut f: Vec<f32> = Vec::with_capacity(INPUT_SIZE);

    // 1. Globale Infos
    f.push(state.round_number as f32 / 6.0);
    f.push(phase_id_direct(state.phase) / 3.0);
    f.push(state.bag.count() as f32 / 65.0);
    // Beutel+Turm je Farbe -- siehe state_to_features (JSON-Pfad) fuer die
    // ausfuehrliche Begruendung. MUSS mit dort identisch bleiben (Paritaetstest).
    {
        let mut supply = [0f32; 5];
        for &c in state.bag.tiles.iter().chain(state.tower.tiles.iter()) {
            let id = color_idx_direct(c);
            if (0..5).contains(&id) {
                supply[id as usize] += 1.0;
            }
        }
        for x in supply {
            f.push(x / 13.0);
        }
    }
    // Kuppelstapel-Maske -- siehe state_to_features (JSON-Pfad).
    //
    // K2/K3 (`PREREG_entity_search_generations.md` par.2.2 Leck (c)): vor dem
    // Aufhoeren verriete die Maske per Differenz, WELCHE Designs verdeckt
    // gezogen wurden. Deren Bits stehen darum auf 1 (sie gehoeren fuer den
    // Ziehenden noch zur unbekannten Menge), ausser den Platten aus seinem
    // eigenen Rueckgabeblock (`GameState::hidden_drawn_tile_ids`). Bei Tor aus
    // und nach dem Aufhoeren ist die Liste leer (Bestand). Umgezogen aus
    // der frueheren PPO-Umgebung (`batch_env.rs`, entfernt 2026-11-30); der JSON-Pfad liest dieselbe
    // Maske aus `serialize.rs::dome_pool_mask`.
    {
        let mut mask = [0f32; 18];
        for t in &state.dome_tile_pool {
            if t.tile_id < mask.len() {
                mask[t.tile_id] = 1.0;
            }
        }
        for id in state.hidden_drawn_tile_ids() {
            if id < mask.len() {
                mask[id] = 1.0;
            }
        }
        for x in mask {
            f.push(x);
        }
    }
    // Wild-Anteil -- siehe state_to_features (JSON-Pfad). Hier direkt über
    // die echten DomeTile-Werte statt der Maske+ID-Lookup.
    {
        let total = state.dome_tile_pool.len() as f32;
        let wild = state.dome_tile_pool.iter().filter(|t| !t.is_special_type()).count() as f32;
        f.push(if total > 0.0 { wild / total } else { 0.5 });
    }

    // 2. Wertungsplatten one-hot (8)
    for i in 0..8usize {
        f.push(if state.scoring_tile_ids.contains(&i) { 1.0 } else { 0.0 });
    }

    // 3. Kleine Manufakturen: 5 Sun-Counts /5 + has_chip + chip_revealed + 5 Chip-Farben
    for fac in &state.factories {
        let mut counts = [0f32; 5];
        for &c in &fac.sun_tiles {
            let id = color_idx_direct(c);
            if (0..5).contains(&id) {
                counts[id as usize] += 1.0;
            }
        }
        for c in counts {
            f.push(c / 5.0);
        }
        f.push(if fac.bonus_chip.is_some() { 1.0 } else { 0.0 });
        f.push(if fac.bonus_chip_revealed { 1.0 } else { 0.0 });

        let mut chip_mask = [0f32; 5];
        if fac.bonus_chip_revealed {
            if let Some(chip) = &fac.bonus_chip {
                for &c in &chip.colors {
                    let id = color_idx_direct(c);
                    if (0..5).contains(&id) {
                        chip_mask[id as usize] = 1.0;
                    }
                }
            }
        }
        f.extend_from_slice(&chip_mask);
    }

    // 4. Große Manufaktur: 5 Sun-Counts /10
    let mut lf_sun = [0f32; 5];
    for &c in &state.large_factory.sun_tiles {
        let id = color_idx_direct(c);
        if (0..5).contains(&id) {
            lf_sun[id as usize] += 1.0;
        }
    }
    for c in lf_sun {
        f.push(c / 10.0);
    }

    // Spieler (Ego-Perspektive)
    let curr_pi = state.current_player;
    let enemy_pi = 1 - curr_pi;
    if state.players.len() == 2 {
        let order = [curr_pi, enemy_pi];
        let chippable = chippable_pairs_direct(state);

        // 5. Spielerblock (52 je Spieler)
        for &pi in &order {
            let p = &state.players[pi];
            f.push(p.score as f32 / 100.0);
            if solver_inputs {
                let estimated_score = solve_round_final_score(state, pi) - p.score;
                f.push(estimated_score as f32 / 100.0);
            }
            f.push(if p.holds_first_player_marker { 1.0 } else { 0.0 });

            for row in &p.pattern_lines {
                let cap = (row.capacity() as f64).max(1.0);
                f.push((row.tiles.len() as f64 / cap) as f32);
                let cid = row.color.map(color_idx_direct).unwrap_or(-1);
                for i in 0..5i64 {
                    f.push(if i == cid { 1.0 } else { 0.0 });
                }
            }

            f.push(p.broken_tiles.len() as f32 / 4.0); // MAX_BROKEN=4 (nicht 7)
            f.push(p.player_tokens_used as f32 / 2.0);
            f.push(p.bonus_chips_used_this_round as f32 / 2.0);

            let mut chip_cnt = [0f32; 5];
            for chip in &p.bonus_chips {
                for &c in &chip.colors {
                    let id = color_idx_direct(c);
                    if (0..5).contains(&id) {
                        chip_cnt[id as usize] += 1.0;
                    }
                }
            }
            for c in chip_cnt {
                f.push(c / 4.0);
            }

            // Chip-Abschließbarkeit Reihen 1..5
            for ri in 1usize..6 {
                f.push(if chippable.contains(&(pi, ri)) { 1.0 } else { 0.0 });
            }
        }

        // 6. Kuppelzustand (9 Slots × 17, je Spieler)
        for &pi in &order {
            let p = &state.players[pi];
            for sr in 0..3 {
                for sc in 0..3 {
                    match &p.dome_grid.dome_slots[sr][sc] {
                        Some(tile) => {
                            f.push(1.0);
                            for sp in &tile.spaces {
                                f.push(filled_id_direct(sp) / 6.0);
                                f.push(color_id_1based_direct(sp.required_color) / 5.0);
                                f.push(match sp.space_type {
                                    SpaceType::Wild => 0.5,
                                    SpaceType::Special => 1.0,
                                    SpaceType::Normal => 0.0,
                                });
                                f.push(if sp.is_locked { 1.0 } else { 0.0 });
                            }
                        }
                        None => {
                            for _ in 0..17 {
                                f.push(0.0);
                            }
                        }
                    }
                }
            }
        }

        // 6b. Endwertungs-Features (37 je Spieler)
        for &pi in &order {
            let sf = player_scoring_features(&state.players[pi]);
            for i in 0..8 {
                f.push(sf.tile_points[i] as f32 / SCORE_NORM[i]);
            }
            for x in sf.row_fill {
                f.push(x as f32 / 6.0);
            }
            for x in sf.col_fill {
                f.push(x as f32 / 6.0);
            }
            for x in sf.diag_fill {
                f.push(x as f32 / 6.0);
            }
            for x in sf.row_colors {
                f.push(x as f32 / 5.0);
            }
            f.push(sf.border_fill as f32 / 20.0);
            for x in sf.corner_fill {
                f.push(x as f32 / 4.0);
            }
            f.push(sf.wild_filled as f32 / 8.0);
            f.push(sf.wild_total as f32 / 8.0);
            f.push(sf.special_empty as f32 / 8.0);
            f.push(sf.special_total as f32 / 8.0);
        }

        // 6c. Linien-Geometrie (23 je Spieler)
        for &pi in &order {
            let lg = player_line_features(&state.players[pi]);
            for x in lg.h_hist {
                f.push(x as f32 / 6.0);
            }
            for x in lg.v_hist {
                f.push(x as f32 / 6.0);
            }
            f.push(lg.cluster_sq as f32 / 150.0);
            for x in lg.row_potential {
                f.push(x as f32 / 12.0);
            }
            for x in lg.col_potential {
                f.push(x as f32 / 12.0);
            }
        }
    }

    // 7. Mondseite kleine Fabriken (4 × 15)
    for fac in &state.factories {
        let mut mf = [0f32; 15];
        if let Some(stack) = fac.moon_stacks.first() {
            for (pos, &stone) in stack.iter().rev().enumerate() {
                if pos >= 3 {
                    break;
                }
                let id = color_idx_direct(stone);
                if id >= 0 {
                    mf[pos * 5 + id as usize] = 1.0;
                }
            }
        }
        for x in mf {
            f.push(x);
        }
    }

    // 8. GF Moon-Pool /10
    let mut pool = [0f32; 5];
    for &c in &state.large_factory.moon_pool {
        let id = color_idx_direct(c);
        if id >= 0 {
            pool[id as usize] += 1.0;
        }
    }
    for c in pool {
        f.push(c / 10.0);
    }

    // 9. Kuppel-Display (3 × 4 × 2)
    for slot_idx in 0..3 {
        match state.dome_display.get(slot_idx) {
            Some(plate) => {
                for space in &plate.spaces {
                    let filled = space.placed_color.is_some() || space.placed_special;
                    f.push(if filled { 1.0 } else { 0.0 });
                    f.push(color_id_1based_direct(space.required_color) / 5.0);
                }
            }
            None => {
                for _ in 0..4 {
                    f.push(0.0);
                    f.push(0.0);
                }
            }
        }
    }

    // 10. Kuppel-Stapel
    f.push(state.dome_tile_pool.len() as f32 / 20.0);

    // 11. Erreichbare Spaltenfuellung -- siehe JSON-Pfad. Hier direkt ueber
    // dieselbe Funktion, die auch der Serialisierer benutzt; die
    // `direct_matches_json_path_*`-Tests bewachen die Gleichheit.
    {
        let f_max = if formula.is_v2() {
            // Formel 2 (B1): noch erreichbare Farben statt verbrauchter.
            column_fill_formula2_from_state(state)
        } else {
            let remaining = crate::color_supply::remaining_colors(state);
            crate::completability::achievable_column_fill(&state.players[state.current_player], &remaining)
        };
        for c in 0..6usize {
            f.push((f_max[c] / 6.0) as f32);
        }
    }

    // 12. Plattentyp-Sicht -- siehe JSON-Pfad; dieselben acht Werte aus dem
    // Zustand selbst. `is_special_type()` ist die Quelle, aus der auch
    // `serialize.rs` das Feld `dome_stack_top_type` bildet; die Auslage-Typen
    // kommen aus `DomeSpace::space_type` (serialize_space schreibt daraus
    // `type`). Die `direct_matches_json_path_*`-Tests bewachen die Gleichheit.
    {
        let top = state.dome_tile_pool.first();
        f.push(if top.map_or(false, |t| t.is_special_type()) { 1.0 } else { 0.0 });
        f.push(if top.map_or(false, |t| !t.is_special_type()) { 1.0 } else { 0.0 });
        for slot_idx in 0..3 {
            let (mut has_special, mut has_wild) = (0.0f32, 0.0f32);
            if let Some(tile) = state.dome_display.get(slot_idx) {
                for sp in &tile.spaces {
                    match sp.space_type {
                        crate::dome::SpaceType::Special => has_special = 1.0,
                        crate::dome::SpaceType::Wild => has_wild = 1.0,
                        crate::dome::SpaceType::Normal => {}
                    }
                }
            }
            f.push(has_special);
            f.push(has_wild);
        }
    }

    // 13. Strafleisten-Farben (Nutzer 2026-09-05, PREREG_stack_top_feature.md
    // par.10): je Spieler in Zugreihenfolge (erst der Spieler am Zug, dann
    // der Gegner, wie Abschnitt 5) fuenf Farbzaehler der Strafleiste, /4
    // (MAX_BROKEN). Diese Fliesen wandern am Rundenende in den Turm und fehlen
    // bis dahin im Beutel+Turm-Zaehler (Abschnitt 1); mit den Farben kann das
    // Netz den Umlauf vollstaendig schliessen. Sichtbar fuer jeden am Tisch.
    {
        let cur = state.current_player;
        for pi in [cur, 1 - cur] {
            let mut counts = [0f32; 5];
            for t in &state.players[pi].broken_tiles {
                let id = color_idx_direct(*t);
                if id >= 0 {
                    counts[id as usize] += 1.0;
                }
            }
            for c in counts {
                f.push(c / 4.0);
            }
        }
        // 14. Phantom-Anteil je Musterreihe -- siehe JSON-Pfad.
        for pi in [cur, 1 - cur] {
            let rows = &state.players[pi].pattern_lines;
            for r in 0..6 {
                match rows.get(r) {
                    Some(row) => {
                        let cap = (row.capacity() as f64).max(1.0);
                        f.push((row.phantom_count as f64 / cap) as f32);
                    }
                    None => f.push(0.0),
                }
            }
        }
    }

    // 15. Kuppelstapel-Wissen (Variante B) -- siehe JSON-Pfad. Hier aus dem
    // Zustand selbst, mit derselben Sichtregel, aus der `serialize.rs` das
    // Feld `dome_pool_view` bildet; die `direct_matches_json_path_*`-Tests
    // bewachen die Gleichheit.
    push_dome_pool_knowledge(&mut f, &dome_pool_knowledge_from_state(state));

    // 16. Sicht-Anbau -- siehe JSON-Pfad. Hier aus dem Zustand selbst, mit
    // denselben Sichtregeln; die `direct_matches_json_path_*`-Tests bewachen
    // die Gleichheit.
    push_sight_values(&mut f, &sight_values_from_state(state, formula));

    // 17. Tiling-Projektion (Variante C) -- siehe JSON-Pfad. Hier direkt aus dem
    // Zustand; der JSON-Pfad rekonstruiert sich denselben Zustand erst.
    if solver_inputs {
        push_tiling_projection(&mut f, &tiling_projection_from_state(state));
    }

    // 18. Geordnete eigene Designs (R2/P.16) -- siehe JSON-Pfad. Hier direkt
    // aus dem Zustand, mit derselben Sichtregel.
    push_ordered_designs(&mut f, &ordered_designs_from_state(state));

    f
}

// ── 2D-Encoder: Planes-Direktpfad (Task #11 Phase 2) ─────────────────────────
//
// Rust-Zwilling von `neural_net.py::state_to_planes` -- MUSS Kanal für Kanal
// IDENTISCH sein (siehe Paritätstest `examples/planes_parity.rs`, Toleranz
// 0). Layout `[C,H,W] = [NUM_PLANES_CHANNELS,6,6]`, C-Major/NCHW-kontiguierlich
// (Kanal c, Zeile r, Spalte w liegt bei Index `c*36 + r*6 + w`) -- exakt die
// Form, in der PyTorch beim ONNX-Export linearisiert, und die
// `net.rs::InputLayout::Planes`/`PlanesPlusFlat` erwarten.
//
// Kanal-Aufteilung (archive/design_2d_encoder.md Abschnitt 3/4, 1:1 aus
// `neural_net.py::state_to_planes`/`_board_channels`/`_build_geometry_masks`
// übernommen):
//   0..16  : Belegung Ego-Brett   (state_to_planes::_board_channels(me))
//   16..32 : Belegung Gegner-Brett
//   32..38 : Zeilen-Rohmasken (6)      38..44 : Spalten-Rohmasken (6)
//   44..46 : Diagonal-Rohmasken (2)    46..47 : Rand-Rohmaske (1)
//   47..51 : Ecken-Rohmasken (4)
//   51..57 : Zeilen@Tile0-gegated (6)  57..63 : Zeilen@Tile7-gegated (6)
//   63..69 : Spalten@Tile1-gegated (6) 69..71 : Diagonalen@Tile2-gegated (2)
//   71..72 : Rand@Tile4-gegated (1)    72..76 : Ecken@Tile5-gegated (4)
//   76..77 : Erreichbarkeit je Zelle (1, ziehender Spieler)
//   77..78 : Spezialfeld-Ertrag (1, ziehender Spieler, Werte 0 und 1..6)
//   78..79 : Abstand zur Ausloesung (1, ziehender Spieler, Werte 0..3)
//
// ADDITIVITAETS-REGEL fuer diesen Block: neue Ebenen haengen IMMER hinten an.
// `net::split_planes_flat_batch_src` kuerzt den Planes-Block auf die
// MODELL-Breite und liest den Flat-Block ab der QUELL-Grenze
// (`NUM_PLANES_VALUES`) -- ein Altmodell sieht dadurch seine Ebenen Wert fuer
// Wert unveraendert, obwohl der Bauer breiter geworden ist.
pub const NUM_PLANES_CHANNELS: usize = 79;
pub(crate) const PLANES_H: usize = 6;
pub(crate) const PLANES_W: usize = 6;

/// Ebene "Erreichbarkeit je Zelle" (ziehender Spieler), 0/1.
pub const REACHABILITY_CHANNEL: usize = 76;

/// Ebene "ausstehender Spezialfeld-Ertrag" (ziehender Spieler),
/// `pattern_row + 1` = `r + 1` (1..6) auf einem noch UNGEFUELLTEN
/// SPECIAL-Feld, sonst 0. Beleg fuer die Punktformel:
/// `round_end.rs:361-362` (`pattern_row = slot_row * 2 + sp_idx / 2;
/// bonus = pattern_row + 1`) -- rein geometrisch, identisch zur
/// Rasterzeile `r` dieses Planes-Layouts.
pub const SPECIAL_YIELD_CHANNEL: usize = 77;

/// Ebene "Abstand zur Ausloesung" (ziehender Spieler): Zahl der noch
/// UNGEFUELLTEN Nicht-SPECIAL-Felder desselben Slots (0..3), geschrieben auf
/// dem ungefuellten SPECIAL-Feld, sonst 0. 0 heisst "freischaltbar bzw.
/// bereits freigeschaltet". Beleg fuer die Freischaltbedingung:
/// `dome.rs::try_unlock_special` (die anderen drei Felder muessen gefuellt
/// sein). WILD-Felder zaehlen als Nicht-SPECIAL-Nachbarn.
///
/// Der Ertrags-Kanal disambiguiert: Abstand 0 auf einem echten Spezialfeld
/// hat dort einen Ertrag > 0, eine Zelle ohne Spezialfeld hat 0 in BEIDEN.
pub const SPECIAL_UNLOCK_DISTANCE_CHANNEL: usize = 78;

/// Zahl der Werte im Planes-Block, den der Bauer LIEFERT.
///
/// Getrennt von dem, was ein Modell ERWARTET: `net::split_planes_flat_batch_src`
/// braucht die Quell-Grenze, um den Flat-Block richtig zu finden, waehrend der
/// Planes-Block auf die Modellbreite gekuerzt wird. Ohne diese Trennung
/// verschiebt sich der Flat-Block, sobald der Bauer eine Ebene mehr liefert
/// als ein Altmodell kennt -- Formen gueltig, Werte falsch.
pub const NUM_PLANES_VALUES: usize = NUM_PLANES_CHANNELS * PLANES_H * PLANES_W;

/// Slot-Koordinaten (sr, sc) der 4 Eckplatten -- Pendant zu
/// `neural_net.py::_CORNER_SLOTS` (siehe dort für die Punktwert-Asymmetrie-
/// Begründung, 4 einzelne Masken statt einer gemeinsamen).
const CORNER_SLOTS: [(usize, usize); 4] = [(0, 0), (0, 2), (2, 0), (2, 2)];

fn row_mask(mask_idx: usize, r: usize) -> bool {
    r == mask_idx
}
fn col_mask(mask_idx: usize, c: usize) -> bool {
    c == mask_idx
}
fn diag_mask(mask_idx: usize, r: usize, c: usize) -> bool {
    if mask_idx == 0 {
        r == c
    } else {
        c == 5 - r
    }
}
fn border_mask(r: usize, c: usize) -> bool {
    r == 0 || r == 5 || c == 0 || c == 5
}
fn corner_mask(mask_idx: usize, r: usize, c: usize) -> bool {
    let (sr, sc) = CORNER_SLOTS[mask_idx];
    (sr * 2..sr * 2 + 2).contains(&r) && (sc * 2..sc * 2 + 2).contains(&c)
}

/// Index in den flachen `[76,6,6]`-C-Major-Puffer.
fn planes_idx(c: usize, r: usize, w: usize) -> usize {
    c * PLANES_H * PLANES_W + r * PLANES_W + w
}

/// 16 Kanäle für EIN Spielerbrett (6x6) -- Rust-Zwilling von
/// `neural_net.py::_board_channels`. `out` muss bereits mit 0.0 vorbelegt
/// sein: fehlt ein Slot (midgame möglich), bleiben dessen 4 Zellen in ALLEN
/// 16 Kanälen 0 (identisch zum Python-`continue`-Zweig) -- schreibt in
/// `out[planes_idx(channel_offset + k, r, w)]` für die 16 Sub-Kanäle
/// `k=0..16` dieses Bretts.
fn write_board_channels_direct(out: &mut [f32], channel_offset: usize, grid: &crate::board::DomeGrid) {
    for sr in 0..3 {
        for sc in 0..3 {
            let Some(tile) = &grid.dome_slots[sr][sc] else { continue };
            for (si, sp) in tile.spaces.iter().enumerate() {
                let r = sr * 2 + si / 2;
                let w = sc * 2 + si % 2;
                out[planes_idx(channel_offset, r, w)] = 1.0; // Slot vorhanden
                if sp.placed_special {
                    out[planes_idx(channel_offset + 6, r, w)] = 1.0;
                } else if let Some(pc) = sp.placed_color {
                    let ci = color_idx_direct(pc);
                    if (0..5).contains(&ci) {
                        out[planes_idx(channel_offset + 1 + ci as usize, r, w)] = 1.0;
                    }
                }
                if let Some(rc) = sp.required_color {
                    let ci = color_idx_direct(rc);
                    if (0..5).contains(&ci) {
                        out[planes_idx(channel_offset + 7 + ci as usize, r, w)] = 1.0;
                    }
                }
                let type_idx = match sp.space_type {
                    SpaceType::Normal => 0,
                    SpaceType::Wild => 1,
                    SpaceType::Special => 2,
                };
                out[planes_idx(channel_offset + 12 + type_idx, r, w)] = 1.0;
                if sp.is_locked {
                    out[planes_idx(channel_offset + 15, r, w)] = 1.0;
                }
            }
        }
    }
}

/// "Gefuellt" EXAKT so, wie das JSON-Feld `filled` es meldet
/// (`serialize.rs::serialize_space`: `placed_color` zuerst, sonst
/// `placed_special`, sonst `null`) -- BEWUSST nicht `DomeSpace::is_filled`,
/// das fuer SPECIAL nur `placed_special` und sonst nur `placed_color`
/// ansieht. Die zwei Praedikate stimmen im realen Bestand ueberein, aber der
/// Python-Zwilling liest `filled`, und der Zwilling muss Zelle fuer Zelle
/// gleich sein -- nicht "gleich, solange keine Invariante kippt".
fn space_is_filled_like_json(sp: &DomeSpace) -> bool {
    sp.placed_color.is_some() || sp.placed_special
}

/// Kanaele [`SPECIAL_YIELD_CHANNEL`]/[`SPECIAL_UNLOCK_DISTANCE_CHANNEL`] fuer
/// EIN Spielerbrett -- Rust-Zwilling des gleichnamigen Blocks in
/// `neural_net.py::state_to_planes` (PREREG_special_tile_yield.md par.4a).
///
/// GERECHNET, nicht aus einem vorberechneten Feld gelesen (anders als
/// `col_f_max`/`cell_reachable_mask`): dadurch wirken die zwei Ebenen
/// rueckwirkend auf dem gesamten Bestandskorpus, dessen Schnappschuesse ein
/// neues serialisiertes Feld nicht enthalten wuerden.
/// Ablations-Schalter `MOSAIC_SPECIAL_PLANES_OFF` (PREREG_special_tile_yield.md
/// par.6 P1, Nutzer-Eintaktung fuer den v29-Arm b02).
///
/// `=1` laesst die Kanaele 77 und 78 auf Null, in BEIDEN Rust-Pfaden und im
/// Python-Zwilling. Default AUS = bit-identisches Bestandsverhalten.
///
/// WARUM ein Schalter und kein zweiter Merkmalsbauer: die Kanaele sind seit
/// v28-b02 im Eingang, ihr Beitrag aber nie isoliert gemessen. Die Ablation
/// beantwortet genau das -- derselbe Korpus, dasselbe Fenster, derselbe Seed,
/// nur diese zwei Kanaele aus.
///
/// GEMESSEN 2026-09-14 (PREREG_special_tile_yield.md par.10): die Kanaele
/// TRAGEN. Die Ablation v29-b02 verliert gegen v29-b03 in beiden Seeds
/// (Seed 2 signifikant) und belegt in beiden weniger Spezialfelder. Der
/// Schalter bleibt als Werkzeug, das Rezept faehrt ihn AUS.
///
/// **Teil des Cache-Schluessels** (`engine/py/file_cache_key.py`): sonst
/// lieferte ein Block aus einem frueheren Lauf stillschweigend die
/// eingeschalteten Kanaele, und der Arm haette denselben Eingang wie b01 --
/// genau die Fehlerklasse, die am 2026-09-09 2.680 tote Bloecke erzeugt hat.
pub(crate) fn special_planes_off() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        std::env::var("MOSAIC_SPECIAL_PLANES_OFF")
            .map(|v| !v.is_empty() && v != "0")
            .unwrap_or(false)
    })
}

fn write_special_tile_channels_direct(out: &mut [f32], grid: &crate::board::DomeGrid) {
    // Ablation: Kanaele bleiben auf Null (s. `special_planes_off`).
    if special_planes_off() {
        return;
    }
    for sr in 0..3 {
        for sc in 0..3 {
            let Some(tile) = &grid.dome_slots[sr][sc] else { continue };
            // Abstand zur Ausloesung: die noch offenen Nicht-SPECIAL-Felder
            // DESSELBEN Slots (WILD zaehlt mit, siehe Konstanten-Doku).
            let open_others = tile
                .spaces
                .iter()
                .filter(|s| s.space_type != SpaceType::Special && !space_is_filled_like_json(s))
                .count();
            for (si, sp) in tile.spaces.iter().enumerate() {
                if sp.space_type != SpaceType::Special || space_is_filled_like_json(sp) {
                    continue;
                }
                let r = sr * 2 + si / 2;
                let w = sc * 2 + si % 2;
                // Ertrag = pattern_row + 1 = r + 1 (round_end.rs:361-362).
                out[planes_idx(SPECIAL_YIELD_CHANNEL, r, w)] = (r + 1) as f32;
                out[planes_idx(SPECIAL_UNLOCK_DISTANCE_CHANNEL, r, w)] = open_others as f32;
            }
        }
    }
}

/// Wie [`state_to_features`]/[`state_to_features_direct`], aber der
/// 2D-Zweig: Rust-Zwilling von `neural_net.py::state_to_planes`, direkt aus
/// `GameState` (kein JSON-Umweg -- es gibt hier gar keinen JSON-Pfad, anders
/// als beim Flach-Vektor, da `state_to_planes` in Python bereits ohne
/// Rust-Äquivalent Phase-1-Skelett war). Ego-Perspektive: erst der Spieler
/// am Zug, dann der Gegner (dieselbe Konvention wie überall sonst). Bei
/// `state.players.len() != 2` (sollte nie vorkommen, siehe `state_to_planes`-
/// Python-Pendant) ein Nullvektor der korrekten Länge.
pub fn state_to_planes_direct(state: &GameState) -> Vec<f32> {
    state_to_planes_direct_with_formula(state, FeatureFormula::V1)
}

/// Wie [`state_to_planes_direct`], mit waehlbarer Merkmalsformel; unter Formel 2
/// rechnet Kanal 76 mit `still_reachable_colors` (B1).
pub fn state_to_planes_direct_with_formula(state: &GameState, formula: FeatureFormula) -> Vec<f32> {
    let mut out = vec![0.0f32; NUM_PLANES_CHANNELS * PLANES_H * PLANES_W];
    if state.players.len() != 2 {
        return out;
    }
    let curr_pi = state.current_player;
    let enemy_pi = 1 - curr_pi;
    write_board_channels_direct(&mut out, 0, &state.players[curr_pi].dome_grid);
    write_board_channels_direct(&mut out, 16, &state.players[enemy_pi].dome_grid);

    let gate = |tid: usize| -> bool { state.scoring_tile_ids.contains(&tid) };

    for r in 0..6usize {
        for w in 0..6usize {
            for m in 0..6usize {
                if row_mask(m, r) {
                    out[planes_idx(32 + m, r, w)] = 1.0;
                    if gate(0) {
                        out[planes_idx(51 + m, r, w)] = 1.0;
                    }
                    if gate(7) {
                        out[planes_idx(57 + m, r, w)] = 1.0;
                    }
                }
                if col_mask(m, w) {
                    out[planes_idx(38 + m, r, w)] = 1.0;
                    if gate(1) {
                        out[planes_idx(63 + m, r, w)] = 1.0;
                    }
                }
            }
            for m in 0..2usize {
                if diag_mask(m, r, w) {
                    out[planes_idx(44 + m, r, w)] = 1.0;
                    if gate(2) {
                        out[planes_idx(69 + m, r, w)] = 1.0;
                    }
                }
            }
            if border_mask(r, w) {
                out[planes_idx(46, r, w)] = 1.0;
                if gate(4) {
                    out[planes_idx(71, r, w)] = 1.0;
                }
            }
            for m in 0..4usize {
                if corner_mask(m, r, w) {
                    out[planes_idx(47 + m, r, w)] = 1.0;
                    if gate(5) {
                        out[planes_idx(72 + m, r, w)] = 1.0;
                    }
                }
            }
        }
    }

    // Kanal 76: Erreichbarkeit je Zelle fuer den ZIEHENDEN Spieler, ans Ende
    // des Blocks (STATUS "(A) Zwei Erreichbarkeits-Eingabeebenen"). Dieselbe
    // Funktion, die `serialize::serialize_player` fuer `cell_reachable_mask`
    // benutzt -- die Formel existiert einmal.
    //
    // SEMANTIK, bewusst uebernommen statt umgedeutet: `cell_is_completable`
    // liefert `true` auch fuer Zellen ohne Space (leerer Slot) und fuer
    // bereits gefuellte. Die Ebene sagt also "nicht ausgeschlossen", nicht
    // "noch offen und bedienbar" -- dieselbe Bedeutung wie im Heuristik-Layer.
    {
        let p = &state.players[state.current_player];
        let remaining = if formula.is_v2() {
            crate::color_supply::still_reachable_colors(state, state.current_player)
        } else {
            crate::color_supply::remaining_colors(state)
        };
        for r in 0..PLANES_H {
            for w in 0..PLANES_W {
                if crate::completability::cell_is_completable(p, r, w, &remaining) {
                    out[planes_idx(REACHABILITY_CHANNEL, r, w)] = 1.0;
                }
            }
        }
    }

    // Kanaele 77/78: Spezialfeld-Ertrag und Abstand zur Ausloesung, wieder NUR
    // fuer den ziehenden Spieler (gleiche Bauform wie die Erreichbarkeits-
    // Ebene, siehe `write_special_tile_channels_direct`).
    write_special_tile_channels_direct(&mut out, &state.players[curr_pi].dome_grid);
    out
}

/// Kombinierter Puffer für `net.rs::InputLayout::PlanesPlusFlat`-Eval:
/// Planes-Teil (`NUM_PLANES_CHANNELS*6*6` Werte) gefolgt vom Flat-Teil
/// (`INPUT_SIZE` Werte, byte-identisch zu `state_to_features_direct`)
/// -- exakt die Konvention, die `net.rs::Net::build_inputs` (`eval`/
/// `eval_pair`) für `PlanesPlusFlat`-Modelle erwartet.
pub fn state_to_features_2d_direct(state: &GameState) -> Vec<f32> {
    state_to_features_2d_direct_with_formula(state, FeatureFormula::V1)
}

/// Wie [`state_to_features_2d_direct`], mit waehlbarer Merkmalsformel.
pub fn state_to_features_2d_direct_with_formula(state: &GameState, formula: FeatureFormula) -> Vec<f32> {
    let mut out = state_to_planes_direct_with_formula(state, formula);
    out.extend(state_to_features_direct_with_formula(state, formula));
    out
}

/// Wie [`state_to_features_2d_direct`], Flachteil OHNE Loeser-Werte
/// ([`state_to_features_direct_no_solver`]); die Planes sind unveraendert (sie
/// lesen keinen Loeser, Inventur `docs/solver_inputs_inventory.md`).
pub fn state_to_features_2d_direct_no_solver(state: &GameState) -> Vec<f32> {
    state_to_features_2d_direct_no_solver_with_formula(state, FeatureFormula::V1)
}

/// Wie [`state_to_features_2d_direct_no_solver`], mit waehlbarer Merkmalsformel.
pub fn state_to_features_2d_direct_no_solver_with_formula(state: &GameState, formula: FeatureFormula) -> Vec<f32> {
    let mut out = state_to_planes_direct_with_formula(state, formula);
    out.extend(state_to_features_direct_no_solver_with_formula(state, formula));
    out
}

/// Layout-getriebene Feature-Erzeugung für die ONNX-Auswertung EINES
/// konkreten, bereits geladenen Netzes (Task #11 Phase 2, M3.5: Engine-
/// Verdrahtung). Zentraler Dispatch-Helfer statt verstreuter
/// match-Blöcke an jeder Aufrufstelle -- `net.layout()` (siehe `net.rs`)
/// entscheidet pro Netz, welcher Feature-Puffer gebaut wird:
///   - `InputLayout::Flat` -> `state_to_features_direct` (bestehender
///     708er-Vektor, UNVERÄNDERT -- Bestandsmodelle bleiben byte-identisch).
///   - `InputLayout::PlanesPlusFlat` -> `state_to_features_2d_direct`
///     (kombinierter Planes+Flat-Puffer, siehe `net.rs::Net::build_inputs`-
///     Konvention: Planes-Teil gefolgt vom Flat-Teil).
///
/// WICHTIG bei `eval_pair`/Mover-Vergleichen: der Dispatch läuft PRO NETZ,
/// nicht global -- zwei Netze im selben Vergleich (z.B. Arena/Gating
/// zwischen einem 2D- und einem flachen Modell) können unterschiedliche
/// Layouts haben, jede Seite ruft `features_for_net` mit IHREM eigenen
/// `Net` auf.
///
/// `InputLayout::Planes` (Ein-Input-Rang-4, Phase 1, nie trainiert) ist
/// bewusst NICHT unterstützt -- kein Aufrufer/Trainingspfad erzeugt solche
/// Modelle, ein Treffer hier wäre ein Bug im Aufrufer (falsches Modell
/// geladen), kein regulärer Laufzeitfall. Harter Panic statt stillem
/// Fallback, konsistent mit `detect_layout`s Fehlerphilosophie.
pub fn features_for_net(net: &crate::net::Net, state: &GameState) -> Vec<f32> {
    // Self-Play-Kostenprofil (profiling.rs, Kategorie FeatureBuild).
    crate::profiling::selfplay_profile::timed(crate::profiling::selfplay_profile::SelfplayCat::FeatureBuild, || {
        features_for_layout_formula(net.layout(), state, net.feature_formula())
    })
}

/// Wie [`features_for_net`], fuer den GEGNER-PASS der Suche: die Aufrufer
/// drehen `current_player` auf einer Kopie und fragen das Netz nach dem Blick
/// der anderen Seite. Der Zwischenstufen-Block (`pending_stage.rs`) gehoert dem
/// Entscheider (eigene Rueckgabe-Reihenfolge, eigene bekannte gezogene Platten)
/// und stuende sonst unveraendert im Vektor des Gegners; dieser Einstieg setzt
/// ihn auf 0 (`pending_stage::clear_block_for_other_view`). Fuer jede
/// Modell-Breite ohne den Block Wert fuer Wert gleich [`features_for_net`].
pub fn features_for_net_other_view(net: &crate::net::Net, flipped: &GameState) -> Vec<f32> {
    let mut f = features_for_net(net, flipped);
    let flat_width = match net.layout() {
        crate::net::InputLayout::Flat(n) => n,
        crate::net::InputLayout::PlanesPlusFlat { flat, .. } => flat,
        _ => return f,
    };
    crate::pending_stage::clear_block_for_other_view(&mut f, flat_width);
    f
}

/// Reine Dispatch-Logik hinter [`features_for_net`], von der ONNX-Datei
/// entkoppelt (nimmt ein bereits bekanntes `InputLayout` statt eines
/// geladenen `Net`) -- damit ohne ONNX-Fixture unit-testbar (siehe
/// `tests::features_for_layout_*` unten). `features_for_net` ist nur noch
/// ein dünner Wrapper, der `net.layout()` einsetzt.
///
/// E4 (`supply_demand.rs`, Trainings-Arm E4 aus `PREREG_v34_window.md` par.3):
/// verlangt das MODELL eine Flach-Breite von mindestens
/// `supply_demand::SUPPLY_DEMAND_INPUT_SIZE` (936), haengt der
/// Angebots-Bedarfs-Block (48 Werte) hinter den 888er-Basisvektor. Die
/// Entscheidung faellt an der Eingabeform des geladenen Netzes, nicht an einem
/// Knopf: jedes heutige Modell (888) bekommt Wert fuer Wert denselben Puffer
/// wie vorher, und der Block wird fuer es nicht einmal gerechnet.
///
/// Zwischenstufen-Block (`pending_stage.rs`, PREREG_ppo_entity_training.md
/// par.8a Punkt 1c): bei Flach-Breite 1187 bzw. 1235 haengt er hinter Basis
/// (bzw. Basis + E4). Im Suchpfad ohne die Stufen, die nur `BatchEnv` kennt
/// (`EnvStage::default()`): die Suche entscheidet die Startsetzung in EINEM
/// Schritt (`net_mcts.rs::search_start_placement`), und "aufhoeren zu ziehen"
/// ist dort keine eigene Stufe (Flag 151 und die gezogenen Platten bleiben 0),
/// ebenso die Chip-Einzelwahl (Flag 880 und Indizes 881-901 bleiben 0).
#[cfg(test)]
pub(crate) fn features_for_layout(layout: crate::net::InputLayout, state: &GameState) -> Vec<f32> {
    features_for_layout_with_chip_stage(layout, state, None)
}

/// Wie [`features_for_layout`], mit der Merkmalsformel des Netzes.
pub(crate) fn features_for_layout_formula(
    layout: crate::net::InputLayout,
    state: &GameState,
    formula: FeatureFormula,
) -> Vec<f32> {
    features_for_layout_with_chip_stage_formula(layout, state, None, formula)
}

/// Wie [`features_for_layout`], mit der offenen Chip-Stufe (S3,
/// `chip_stage.rs`): hat die Modell-Breite den Block `chip_stage::CHIP_STAGE_VALUES`
/// (bekannte Breite + 36), haengt er GANZ HINTEN, mit `stage` (gefuehrte Suche,
/// pro Teilschritt) bzw. nur mit der Hand (`None`). Jede andere Breite: Bestand,
/// Wert fuer Wert gleich, die Stufe wird nicht gelesen.
#[cfg(test)]
pub(crate) fn features_for_layout_with_chip_stage(
    layout: crate::net::InputLayout,
    state: &GameState,
    stage: Option<crate::chip_stage::ChipStageView<'_>>,
) -> Vec<f32> {
    features_for_layout_with_chip_stage_formula(layout, state, stage, FeatureFormula::V1)
}

/// Wie [`features_for_layout_with_chip_stage`], mit der Merkmalsformel des Netzes.
pub(crate) fn features_for_layout_with_chip_stage_formula(
    layout: crate::net::InputLayout,
    state: &GameState,
    stage: Option<crate::chip_stage::ChipStageView<'_>>,
    formula: FeatureFormula,
) -> Vec<f32> {
    let flat_width = match layout {
        crate::net::InputLayout::Flat(n) => n,
        crate::net::InputLayout::PlanesPlusFlat { flat, .. } => flat,
        other => panic!(
            "features_for_net: InputLayout {other:?} wird von keinem Aufrufer unterstützt \
             (Ein-Input-Planes ist ein nie trainiertes Phase-1-Skelett) -- falsches Modell geladen?"
        ),
    };
    // S4-Variante: ein Modell mit Bestandsbreite minus 92 bekommt den Vektor
    // OHNE Loeser-Werte (kein Loeseraufruf), die Block-Entscheidung laeuft an
    // der zugehoerigen Bestandsbreite. Jede andere Breite: Bestand, bitgleich.
    // S3: Breite mit Chip-Stufen-Block erst abziehen (ganz hinten), Rest wie bisher.
    let chip_stage_base = crate::chip_stage::chip_stage_base_width(flat_width);
    let model_width = chip_stage_base.unwrap_or(flat_width);
    let solver_free_legacy = solver_free_legacy_width(model_width);
    let block_width = solver_free_legacy.unwrap_or(model_width);
    let mut f = match (layout, solver_free_legacy.is_some()) {
        (crate::net::InputLayout::PlanesPlusFlat { .. }, false) => state_to_features_2d_direct_with_formula(state, formula),
        (crate::net::InputLayout::PlanesPlusFlat { .. }, true) => {
            state_to_features_2d_direct_no_solver_with_formula(state, formula)
        }
        (_, false) => state_to_features_direct_with_formula(state, formula),
        (_, true) => state_to_features_direct_no_solver_with_formula(state, formula),
    };
    // K2/K3: die Stapel-Stufe kommt seit dem Engine-Zug `StopDrawStack` aus dem
    // `GameState` (`EnvStage::from_state`), damit Suche und `BatchEnv` denselben
    // Eingang sehen. Bei Tor aus ist das `EnvStage::default()` (Bestand).
    append_flat_blocks(&mut f, block_width, state, crate::pending_stage::EnvStage::from_state(state));
    if chip_stage_base.is_some() {
        f.extend_from_slice(&crate::chip_stage::chip_stage_values(state, stage));
    }
    f
}

/// Haengt die Zusatzbloecke an, die eine Modell-Flachbreite verlangt
/// (`pending_stage::flat_blocks`): erst E4 (`supply_demand.rs`), dann den
/// Zwischenstufen-Block, dann das Chip-Gedaechtnis (`chip_memory.rs`), zuletzt
/// die offene Rundenabrechnung (`margin_booked.rs`). Gemeinsame Stelle fuer Suchpfad
/// ([`features_for_layout`], `EnvStage::default()`) und `BatchEnv` (dort mit
/// Startsetzungs- und Stapel-Stufe aus `GameSlot`).
pub fn append_flat_blocks(
    f: &mut Vec<f32>,
    flat_width: usize,
    state: &GameState,
    stage: crate::pending_stage::EnvStage,
) {
    let blocks = crate::pending_stage::flat_blocks(flat_width);
    if blocks.supply_demand {
        f.extend(crate::supply_demand::supply_demand_values_direct(state));
    }
    if blocks.pending_stage {
        f.extend(crate::pending_stage::pending_stage_values(state, stage));
    }
    // Ast C (`chip_memory.rs`, PREREG_entity_search_generations.md par.4m):
    // ganz hinten, nur an den vier Breiten mit Chip-Gedaechtnis.
    if blocks.chip_memory {
        f.extend(crate::chip_memory::chip_memory_values_direct(state));
    }
    // Offene Rundenabrechnung (`margin_booked.rs`, PREREG_entity_search_generations.md
    // par.6c): GANZ hinten, hinter dem Chip-Gedaechtnis, nur an den acht
    // Buchungs-Breiten.
    if blocks.margin_booked {
        f.extend(crate::margin_booked::margin_booked_values_direct(state));
    }
}

/// Obergrenze für die `pending_index`-ID-Dimension bei `dome_stack`
/// (Position der gewählten Platte in der deduplizierten
/// `pending_stack_draw`-Liste, siehe `self_play.rs::action_to_env_dict`) --
/// gedeckelt, damit die ID-Dimension klein/fest bleibt, statt mit der
/// (theoretisch unbeschränkten) Anzahl gleichzeitig gezogener Platten zu
/// wachsen. Ungeprüfter erster Wert -- gegen echte Spielverläufe absichern.
pub(crate) const MAX_PENDING_STACK_TILES: i64 = 4;

/// Sentinel-ID fuer einen Aktionstyp OHNE eigenen Zweig in [`action_to_id`]
/// (nur im Release-Pfad erreichbar, siehe [`unknown_action_type_id`]).
///
/// Bewusst NICHT 405: genau das war der Vorfall vom 2026-09-12. Der frueher
/// dort stehende Rueckfall `_ => 405` legte jeden unbekannten Typ auf die ID
/// von `dome_stack_peek` -- eine ECHTE Aktion, deren Policy-Ziel dadurch
/// stillschweigend fremde Masse bekam. 2 liegt in der ohnehin unbenutzten
/// Luecke 2..9 zwischen `end_tiling` (1) und dem `stone`-Bereich (ab 10):
/// keine Kollision mit einer echten Aktion, `NUM_ACTIONS` (414 seit Weg A/R3,
/// damals 406; Vertragshash) bleibt unberuehrt, weil die Luecke schon vorher
/// innerhalb des Bereichs lag.
pub const UNKNOWN_ACTION_ID: usize = 2;

/// Alle Aktionstypen, die die Engine im agent_env-Schema erzeugt -- also genau
/// die Menge, die [`action_to_id`] als Zweig kennen MUSS. Belegt und gegen die
/// Erzeugerstellen gehalten vom Test
/// `action_to_id_branches_cover_exactly_the_engine_action_types` (unten, mit
/// den Fundstellen als Kommentar).
///
/// NICHT enthalten ist das UI-/Log-Schema aus `serialize.rs::action_to_json`
/// (`dome_display`, `dome_stack`, `dome_rotation`): das geht an die
/// Oberflaeche, nie in `action_to_id` (geprueft 2026-09-12 an allen Aufrufern
/// -- self_play.rs:5906/5982, net_mcts.rs:6600, corpus_dataset.py:1125/1314/
/// 1326/1332; alle reichen `action_to_env_dict`- bzw. Record-Dicts herein).
pub const KNOWN_ACTION_TYPES: [&str; 14] = [
    "pass",
    "end_tiling",
    "stone",
    "tiling",
    "dome",
    "choose_dome_slot",
    "choose_draw_stack_slot",
    "choose_dome_rotation",
    "use_chips",
    "bonus_chip",
    "dome_stack_peek",
    // Weg A / R3, 2026-09-18: die zwei zusaetzlichen Entscheidungsknoten
    // (`PREREG_moon_stack_order.md` par.12.6, `PREREG_dome_return_order.md`
    // par.12.7). Sie erscheinen nur in Records von Seiten mit 414er-Policy;
    // ein 406er-Netz erzeugt sie nie (`GameState::extended_action_nodes`).
    "choose_moon_top",
    "choose_return_first",
    // K2, 2026-11-30 (`PREREG_entity_search_generations.md` par.3): "aufhoeren
    // zu ziehen", ID 414. Nur in Records von Seiten mit gesetztem
    // `GameState::stack_stop_node`.
    "dome_stack_stop",
];

/// Engine-Aktions-ID von `Action::StopDrawStack` (K2): die erste ID hinter dem
/// 414er-Raum, damit `NUM_ACTIONS` additiv auf 415 waechst
/// (`project_2d_encoder_must_be_additive`). Netze mit 414 Ausgaengen haben
/// dafuer keinen Eintrag; die Suche gibt ihnen ein virtuelles Logit
/// (`net_mcts::policy_logit_for_id`).
///
/// Die fruehere PPO-Umgebung `BatchEnv` fuehrte denselben Zug unter einer
/// phasenueberladenen ID 172; sie ist am 2026-11-30 mit der PPO-Linie entfernt.
pub const DOME_STACK_STOP_ACTION_ID: usize = 414;

/// Erste Zell-ID des Tilings (S1, `PREREG_entity_net_tiling.md` par.4i-b):
/// die 36 Zellen des 6x6-Kuppelrasters, hinter dem 415er-Raum ANGEHAENGT
/// (additive Regel), damit `NUM_ACTIONS` 415 -> 451 waechst.
pub const TILING_CELL_ACTION_ID_BASE: usize = 415;
/// Zahl der Zell-IDs (6x6).
pub const TILING_CELL_ACTION_COUNT: usize = 36;

/// Zell-ID einer Tiling-Platzierung: `415 + row6 * 6 + col6` mit
/// `row6 = slot_row * 2 + space_index / 2`, `col6 = slot_col * 2 + space_index % 2`
/// (dieselbe Zellabbildung wie `round_end::score_placed_tile`).
///
/// WARUM NEBEN [`action_to_id`] und nicht darin: die alte Tiling-ID
/// `274 + pattern_row*9 + slot_row*3 + slot_col` kennt `space_index` nicht
/// (die beiden Spaces einer Platte fallen zusammen) und steht in den Masken
/// aller Bestandskorpora; sie bleibt deshalb unveraendert. Die Zell-ID ist
/// eine ZWEITE Abbildung derselben Aktion, nur fuer die S1-Zellwahl
/// (`self_play::s1_choose_tiling_cell`) und das Policy-Ziel der Tiling-Records
/// (Python-Spiegel in `neural_net.py`).
///
/// Bijektiv auf den legalen Platzierungen: der Validator erzwingt
/// `slot_row = pattern_row / 2` und `space_index` aus `{2*(pattern_row%2),
/// 2*(pattern_row%2)+1}` (`round_end::validate_tiling_action`), damit ist
/// `row6 == pattern_row`, und (`slot_col`, `space_index % 2`) bestimmt die
/// Spalte. Werte ausserhalb des Rasters werden geklemmt (defensiv, eine
/// legale Aktion erreicht das nie).
pub fn tiling_cell_action_id(slot_row: usize, slot_col: usize, space_index: usize) -> usize {
    let row6 = (slot_row * 2 + space_index / 2).min(5);
    let col6 = (slot_col * 2 + space_index % 2).min(5);
    TILING_CELL_ACTION_ID_BASE + row6 * 6 + col6
}

/// Erste Chip-Arten-ID des Tilings (S3, `PREREG_entity_net_tiling.md` par.4i-h-7):
/// 15 IDs, eine je Chip-Art ([`bonus_chip_kind_from_sig`]), HINTER den 36
/// Zell-IDs ANGEHAENGT (additive Regel), `NUM_ACTIONS` 451 -> 467.
pub const CHIP_KIND_ACTION_ID_BASE: usize = 451;
/// Zahl der Chip-Arten-IDs ([`BONUS_CHIP_KINDS`]).
pub const CHIP_KIND_ACTION_COUNT: usize = BONUS_CHIP_KINDS;
/// "Abschluss" der Chip-Auswahl (S3): die gewaehlte Chip-Menge der offenen
/// Reihe wird eingesetzt. Noetig, weil eine gueltige Auswahl Praefix einer
/// groesseren gueltigen sein kann (`round_end::chips_complete`: bei 2 fehlenden
/// Feldern sind 4, 5 und 6 Chips je nach Farben gueltig).
pub const CHIP_CONFIRM_ACTION_ID: usize = CHIP_KIND_ACTION_ID_BASE + CHIP_KIND_ACTION_COUNT;

/// Aktions-ID der Chip-Art `kind` (0..15). `None` ausserhalb des Raums.
pub fn chip_kind_action_id(kind: usize) -> Option<usize> {
    (kind < CHIP_KIND_ACTION_COUNT).then_some(CHIP_KIND_ACTION_ID_BASE + kind)
}

/// Umkehrung von [`chip_kind_action_id`]: Chip-Art einer ID, sonst `None`
/// (auch fuer [`CHIP_CONFIRM_ACTION_ID`]).
pub fn chip_kind_of_action_id(id: usize) -> Option<usize> {
    (CHIP_KIND_ACTION_ID_BASE..CHIP_KIND_ACTION_ID_BASE + CHIP_KIND_ACTION_COUNT)
        .contains(&id)
        .then(|| id - CHIP_KIND_ACTION_ID_BASE)
}

/// Waechter gegen stille Aktions-ID-Kollisionen: ein Aktionstyp ohne Zweig in
/// [`action_to_id`] ist ein Defekt, kein Laufzeitfall.
///
/// WARUM zweigeteilt: der Defekt ist SYMMETRISCH (beide Seiten einer Arena
/// benutzen dieselbe Tabelle), also von keiner Messung sichtbar -- er muss
/// deshalb dort auffallen, wo er entsteht. Im Test-Build ist das ein harter
/// `panic!` mit dem Typnamen: ein neuer Aktionstyp ohne Zweig bricht die
/// Testsuite, statt monatelang unbemerkt zu laufen (Vorfall 2026-09-12:
/// `"dome"` fiel seit Wochen auf 405, unbemerkt nur deshalb, weil
/// `corpus_dataset.py` Start-Records mit Policy-Gewicht 0 fuehrt). Im
/// Release-Build waere ein Panic die falsche Antwort: `action_to_id` laeuft
/// im heissen Suchpfad und in der GUI-Partie: eine laufende Partie stirbt
/// nicht wegen eines Prior-Zuordnungsfehlers. Dort also `debug_assert!`
/// (schlaegt zu, sobald jemand mit `debug-assertions` baut) plus EINE
/// Warnung ueber einen `AtomicBool` -- einmalig, weil die Stelle pro Zug und
/// Aktion laeuft und eine Warnung je Aufruf das Log unlesbar machen wuerde.
#[cfg(test)]
fn unknown_action_type_id(t: &str) -> usize {
    panic!(
        "action_to_id: Aktionstyp {:?} hat keinen Zweig -- jeder von der Engine erzeugte Typ \
         braucht einen expliziten Zweig (siehe KNOWN_ACTION_TYPES). Ein stiller Rueckfall auf \
         eine fremde ID ist genau der Defekt vom 2026-09-12.",
        t
    );
}

#[cfg(not(test))]
fn unknown_action_type_id(t: &str) -> usize {
    use std::sync::atomic::{AtomicBool, Ordering};
    static WARNED: AtomicBool = AtomicBool::new(false);
    debug_assert!(
        false,
        "action_to_id: Aktionstyp {:?} hat keinen Zweig (siehe KNOWN_ACTION_TYPES)",
        t
    );
    if !WARNED.swap(true, Ordering::Relaxed) {
        eprintln!(
            "WARNUNG action_to_id: Aktionstyp {:?} hat keinen Zweig -- ID {} (Sentinel) statt \
             einer echten Aktions-ID. Prior/Maske/Policy-Ziel dieser Aktion sind damit wertlos; \
             diese Warnung erscheint nur EINMAL je Prozess.",
            t, UNKNOWN_ACTION_ID
        );
    }
    UNKNOWN_ACTION_ID
}

/// Port von `action_to_id` (für Masken/Prior-Zuordnung). Erwartet ein
/// env-Action-Dict (agent_env-Schema).
///
/// `choose_dome_slot`/`choose_draw_stack_slot` (Baustein B, ersetzt das
/// vorherige `dome`/`dome_stack`-Schema): Kachel/Pending-Index UND Slot
/// fliessen JEWEILS in eine eigene, nicht kollabierte ID ein (27 bzw. 36 IDs)
/// -- die Rotation ist seit Baustein B eine eigenständige Stufe-2-Such-
/// knotenentscheidung (`choose_dome_rotation`, 4 IDs, geteilt von beiden
/// Pfaden), keine Prior-Faktorisierung mehr nötig (ersetzt die frühere
/// `dome_slot_head`/`dome_rotation_head`-Multiplikation, siehe
/// net_mcts.rs::build_untried_actions).
///
/// JEDER von der Engine erzeugte Aktionstyp hat einen EXPLIZITEN Zweig
/// ([`KNOWN_ACTION_TYPES`]); der frühere stille Rückfall `_ => 405` ist seit
/// dem 2026-09-12 ein harter Fehler ([`unknown_action_type_id`]).
pub fn action_to_id(a: &Value) -> usize {
    let t = a.get("type").and_then(|x| x.as_str()).unwrap_or("");
    let geti = |k: &str| a.get(k).and_then(|x| x.as_i64()).unwrap_or(0);
    match t {
        "pass" => 0,
        "end_tiling" => 1,
        "stone" => {
            let c_id = color_idx(a.get("color").and_then(|x| x.as_str())).max(0);
            let r_id = geti("row") + 1;
            let f_idx = geti("factory_index");
            (10 + c_id * 48 + r_id * 6 + f_idx).min(273) as usize
        }
        "tiling" => (274 + geti("pattern_row") * 9 + geti("slot_row") * 3 + geti("slot_col")) as usize,
        // Startsetzung der Kuppelplatte (self_play.rs:1480/1533, Record-Feld
        // `is_start: true`) -- DIESELBE ID-Bildung wie `choose_dome_slot`, weil
        // es dieselbe Entscheidung ist (welche Auslage-Platte in welchen Slot);
        // nur die Record-Form heisst historisch anders. Die vier Rotationen
        // derselben (Platte, Slot) fallen dabei zusammen, ihre Masse addiert
        // sich (`t_policy[id] += prob` in corpus_dataset.py) -- gewollt, siehe
        // docs/architecture_reference.md, Abschnitt "Wo der Code Information
        // ABSICHTLICH vernichtet".
        //
        // WAS DAS TRAINING HEUTE DAMIT MACHT: `corpus_dataset.py` gibt
        // Start-Records Policy-Gewicht 0, solange sie kein `start_by_search`
        // tragen (Handregel-One-Hot, nichts zu lernen) -- die IDs hier sind
        // also vorerst nur fuer Maske/Prior und fuer den Suchpfad relevant,
        // der seine Kandidaten ohnehin schon als `choose_dome_slot` schreibt.
        // Genau dieses Gewicht 0 hat den Rueckfall auf 405 wochenlang
        // unsichtbar gemacht (Vorfall 2026-09-12).
        "dome" | "choose_dome_slot" => {
            (328 + geti("display_index") * 9 + geti("slot_row") * 3 + geti("slot_col")) as usize
        }
        "choose_draw_stack_slot" => {
            let p_idx = geti("pending_index").min(MAX_PENDING_STACK_TILES - 1);
            (355 + p_idx * 9 + geti("slot_row") * 3 + geti("slot_col")) as usize
        }
        "choose_dome_rotation" => (391 + (geti("rotation") / 90).clamp(0, 3)) as usize,
        "use_chips" => (395 + geti("pattern_row")) as usize,
        "bonus_chip" => (401 + geti("factory_index")) as usize,
        // Aktion A, Schritt 1 (verdeckt ziehen) -- parameterlos, eigene feste ID.
        "dome_stack_peek" => 405,
        // K2: "aufhoeren zu ziehen" (Engine-Zug `StopDrawStack`), parameterlos.
        "dome_stack_stop" => DOME_STACK_STOP_ACTION_ID,
        // Weg A (`PREREG_moon_stack_order.md` par.12.2 Punkt 3): fuenf IDs, eine
        // je Farbe, in der Reihenfolge von `TileColor::NORMAL`. EINE ID-Familie
        // fuer ALLE Stufen des Knotens (oben, dann Mitte) -- genau wie die vier
        // Rotations-IDs fuer beide Kuppelpfade. Unbekannte Farbe -> 0 wie im
        // `stone`-Zweig (`max(0)`), also blau; `Wild` kann hier nicht stehen,
        // der Knoten wird dafuer gar nicht geoeffnet
        // (`game::moon_order_has_real_choice`).
        "choose_moon_top" => (406 + color_idx(a.get("color").and_then(|x| x.as_str())).max(0)) as usize,
        // R3 (`PREREG_dome_return_order.md` par.12.1): drei IDs nach
        // ZIEH-POSITION der Platte, die zuerst wieder gezogen wird. Deckel 3 =
        // `self_play::RETURN_ORDER_MAX_PERMUTED`, derselbe wie bei Modus 1.
        "choose_return_first" => {
            (411 + geti("draw_index").clamp(0, crate::self_play::RETURN_ORDER_MAX_PERMUTED as i64 - 1))
                as usize
        }
        // Kein stiller Rueckfall mehr (frueher `_ => 405`, also auf die ID von
        // `dome_stack_peek`): unbekannter Typ = Defekt, siehe
        // `unknown_action_type_id`.
        other => unknown_action_type_id(other),
    }
}

/// Hoechstzahl gleichzeitig gezogener Stapelplatten, fuer die der Raum eine
/// eigene ID hat: alle 18 Kuppelplatten ([`crate::dome::NUM_DOME_TILE_DESIGNS`]).
/// Im Spiel sind es hoechstens 13 (Stapel nach den beiden Startsetzungen,
/// game.rs-Test `whole_stack_drawn_by_player_zero`; der Stapel waechst danach
/// nie, zurueck kommen nur die eigenen Restplatten, game.rs:353); 18 ist die
/// physische Schranke und braucht diese Herleitung nicht.
pub const DRAW_STACK_SLOT_MAX_TILES: usize = crate::dome::NUM_DOME_TILE_DESIGNS;

/// Zahl der Chip-Arten nach Farbsignatur: 5 Einzelfarben plus alle 10
/// Zweifarben-Paare ueber `TileColor::NORMAL`. Der Vorrat
/// (`dome::build_bonus_chip_pool`) nutzt davon 10 Arten (5 Einzelfarben, 5
/// Paare); der Raum deckt alle 15 ab, damit er nicht an der Abschrift haengt.
pub const BONUS_CHIP_KINDS: usize = 15;

/// Chip-Art (0..15) aus der Farb-Bitmaske eines Chips (`round_end::chip_sig`,
/// Bit = `TileColor as u8`): Einzelfarbe c -> Index von c in
/// `TileColor::NORMAL` (0..5); Paar (a, b) mit a < b -> 5 + Rang des Paares in
/// der lexikographischen Aufzaehlung (0,1), (0,2), ..., (3,4). `None` fuer
/// leere, dreifarbige oder Wild-Signaturen (kommen im Vorrat nicht vor).
/// Zwei Chips gleicher Art sind fuer die Regel austauschbar
/// (`round_end::chip_allocations` dedupliziert genauso).
pub fn bonus_chip_kind_from_sig(sig: u8) -> Option<usize> {
    let pos: Vec<usize> = TileColor::NORMAL
        .iter()
        .enumerate()
        .filter(|(_, c)| sig & (1u8 << (**c as u8)) != 0)
        .map(|(i, _)| i)
        .collect();
    let normal_mask: u8 = TileColor::NORMAL.iter().fold(0u8, |m, c| m | (1u8 << (*c as u8)));
    if sig & !normal_mask != 0 {
        return None;
    }
    match pos.as_slice() {
        [a] => Some(*a),
        [a, b] => {
            // Rang von (a, b) unter den Paaren a < b ueber 5 Farben.
            let before: usize = (0..*a).map(|i| 4 - i).sum();
            Some(5 + before + (b - a - 1))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{drafting_actions, Game};
    use crate::serialize::state_to_json;
    use crate::state::setup_new_game;
    use rand::rngs::StdRng;
    use rand::seq::IndexedRandom;

    /// [`DOME_POOL_MASK_OFFSET`] zeigt auf die Maske: ueber Zustaende mit
    /// verschieden vollem Stapel ist Bit `tile_id` genau fuer die Platten in
    /// `dome_tile_pool` gesetzt, und die Maske aendert sich beim Ziehen genau
    /// an der gezogenen Platte.
    #[test]
    fn dome_pool_mask_offset_matches_pool() {
        use rand::SeedableRng;
        let mut checked = 0;
        for seed in 0..5u64 {
            let mut rng = StdRng::seed_from_u64(seed);
            let ids = crate::scoring::sample_valid_scoring_ids(3, &mut rng);
            let mut g = Game::start(["A".to_string(), "B".to_string()], 0, ids, &mut rng);
            for pi in [1, 0] {
                let (t, r, c, rot) = crate::self_play::choose_start_placement(&g.state, pi).unwrap();
                crate::game::apply_start_placement(&mut g.state, pi, t, r, c, rot).unwrap();
            }
            for _ in 0..4 {
                let f = state_to_features_direct(&g.state);
                for id in 0..DOME_POOL_MASK_LEN {
                    let in_pool = g.state.dome_tile_pool.iter().any(|t| t.tile_id == id);
                    assert_eq!(f[DOME_POOL_MASK_OFFSET + id], if in_pool { 1.0 } else { 0.0 }, "Seed {seed} Platte {id}");
                }
                checked += 1;
                g.apply_drafting(&crate::moves::Action::DrawStackPeek).unwrap();
                let drawn = g.state.pending_stack_draw.last().unwrap().tile_id;
                let f2 = state_to_features_direct(&g.state);
                let diff: Vec<usize> = (0..INPUT_SIZE).filter(|&i| f[i] != f2[i]).collect();
                assert!(diff.contains(&(DOME_POOL_MASK_OFFSET + drawn)), "Seed {seed}: {diff:?}");
            }
        }
        assert_eq!(checked, 20);
    }
    use rand::SeedableRng;

    /// Vektorlaenge VOR dem Sicht-Arm v24-b04; die Abschnitte 12-14 haengen
    /// dahinter (PREREG_stack_top_feature.md par.10).
    const LEN_BEFORE_PLATE_TYPE_SIGHT: usize = 714;
    /// Vektorlaenge VOR Abschnitt 15 (Kuppelstapel-Wissen, Variante B,
    /// v28-b02); der Champion v27-b01 deklariert genau diese Breite.
    const LEN_BEFORE_DOME_POOL_KNOWLEDGE: usize = 744;
    /// Vektorlaenge VOR Abschnitt 16 (Sicht-Anbau, v29-b03); der
    /// Champion v28-b02 deklariert genau diese Breite und darf die 39
    /// neuen Werte nie sehen (`Net::build_inputs` kuerzt auf die vom
    /// MODELL deklarierte Laenge).
    const LEN_BEFORE_SIGHT_APPENDIX: usize = 755;
    /// Vektorlaenge VOR Abschnitt 17 (Tiling-Projektion, Variante C, v29-b07);
    /// die Champions v28-b02 (755) und die v29-Arme (794) duerfen die 90 neuen
    /// Werte nie sehen -- `Net::build_inputs` kuerzt auf die vom MODELL
    /// deklarierte Laenge.
    const LEN_BEFORE_TILING_PROJECTION: usize = 794;
    /// Vektorlaenge VOR Abschnitt 18 (geordnete eigene Designs, R2/P.16); die
    /// Champions v28-b02 (755) und die v29-Arme (794/884) duerfen die vier
    /// neuen Werte nie sehen.
    const LEN_BEFORE_ORDERED_DESIGNS: usize = 884;

    /// Spielt ab einem frischen Start bis zu `steps` zufällige, legale
    /// Drafting-Züge und sammelt den Zustand NACH jedem Zug (inkl. des
    /// Pseudo-Terminal-Zustands, sobald die Phase wechselt) -- damit die
    /// Paritätsprüfung eine realistische Mischung aus frühem/mittlerem
    /// Spielverlauf, teilbefüllten Musterreihen, aufgedeckten Bonusplättchen
    /// usw. abdeckt statt nur des leeren Startzustands.
    fn random_drafting_states(seed: u64, steps: usize) -> Vec<crate::state::GameState> {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut game = Game { state: setup_new_game(["P1".into(), "P2".into()], 0, &mut rng) };
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        let mut out = Vec::new();
        for _ in 0..steps {
            if game.state.phase != crate::state::Phase::Drafting {
                break;
            }
            let actions = drafting_actions(&game.state);
            if actions.is_empty() {
                break;
            }
            let action = actions.choose(&mut rng).unwrap().clone();
            if game.apply_drafting(&action).is_err() {
                break;
            }
            out.push(game.state.clone());
        }
        out
    }

    /// Kern-Paritätsbehauptung: `state_to_features_direct` muss für JEDEN
    /// gesammelten Zustand exakt (nicht nur ungefähr) dieselben Werte liefern
    /// wie der bestehende JSON-Pfad -- sonst würde der direkte Pfad die
    /// Netz-Eingabe stillschweigend verfälschen.
    fn assert_feature_parity(state: &crate::state::GameState, ctx: &str) {
        let via_json = state_to_features(&state_to_json(state, true));
        let direct = state_to_features_direct(state);
        assert_eq!(direct.len(), via_json.len(), "{ctx}: Laenge weicht ab");
        assert_eq!(direct.len(), INPUT_SIZE, "{ctx}: Laenge != INPUT_SIZE");
        for (i, (a, b)) in direct.iter().zip(via_json.iter()).enumerate() {
            assert_eq!(a, b, "{ctx}: Feature #{i} weicht ab (direct={a} json={b})");
        }
    }

    /// Sichtgleichheits-Test (PREREG_stack_top_feature.md par.6/par.10): die
    /// acht Plattentyp-Werte am Ende des Vektors tragen in JEDEM Zustand
    /// genau das, was die GUI im selben Zustand anzeigt (`dome_stack_top_type`
    /// und die `type`-Felder der Auslage-Platten aus `state_to_json`), und
    /// eine ausgelegte Platte hat genau EIN Nicht-Normal-Feld.
    #[test]
    fn plate_type_sight_matches_gui_json() {
        let base = LEN_BEFORE_PLATE_TYPE_SIGHT;
        let mut checked = 0usize;
        // 8 Seeds x 60 Schritte ergaben 224 Zustaende (Drafting endet frueher);
        // 12 Seeds decken die geforderten >= 300 ab.
        for seed in 0..12u64 {
            for (i, s) in random_drafting_states(seed, 60).into_iter().enumerate() {
                let ctx = format!("seed={seed} step={i}");
                let v = state_to_json(&s, true);
                let f = state_to_features_direct(&s);
                let top = v.get("dome_stack_top_type").and_then(|x| x.as_str());
                let (exp_special, exp_wild) = match top {
                    Some("special") => (1.0, 0.0),
                    Some("wild") => (0.0, 1.0),
                    None => (0.0, 0.0),
                    other => panic!("{ctx}: unerwarteter dome_stack_top_type {other:?}"),
                };
                assert_eq!(f[base], exp_special, "{ctx}: top_is_special");
                assert_eq!(f[base + 1], exp_wild, "{ctx}: top_is_wild");
                assert_eq!(s.dome_tile_pool.is_empty(), top.is_none(), "{ctx}: leerer Stapel <-> kein Typ");
                let display = v.get("dome_display").and_then(|x| x.as_array()).expect("dome_display");
                for slot in 0..3 {
                    let plate = display.get(slot).filter(|p| !p.is_null());
                    let (mut exp_s, mut exp_w) = (0.0f32, 0.0f32);
                    if let Some(p) = plate {
                        for sp in p.get("spaces").and_then(|x| x.as_array()).expect("spaces") {
                            match sp.get("type").and_then(|t| t.as_str()) {
                                Some("SPECIAL") => exp_s = 1.0,
                                Some("WILD") => exp_w = 1.0,
                                Some("NORMAL") => {}
                                other => panic!("{ctx}: unerwarteter Feldtyp {other:?}"),
                            }
                        }
                        assert_eq!(exp_s + exp_w, 1.0, "{ctx}: Platte in Slot {slot} hat nicht genau ein Nicht-Normal-Feld");
                    }
                    assert_eq!(f[base + 2 + 2 * slot], exp_s, "{ctx}: Slot {slot} has_special");
                    assert_eq!(f[base + 3 + 2 * slot], exp_w, "{ctx}: Slot {slot} has_wild");
                }
                // 13./14.: Strafleisten-Farben und Phantom-Anteile gegen das GUI-JSON,
                // in Zugreihenfolge (Spieler am Zug zuerst).
                let cur = v.get("current_player").and_then(|x| x.as_i64()).unwrap_or(0) as usize;
                let players = v.get("players").and_then(|x| x.as_array()).expect("players");
                for (k, pi) in [cur, 1 - cur].into_iter().enumerate() {
                    let floor = players[pi].get("floor").and_then(|x| x.as_array()).expect("floor");
                    let mut exp = [0f32; 5];
                    for t in floor {
                        let id = color_idx(t.as_str());
                        assert!(id >= 0, "{ctx}: Strafleisten-Fliese ohne Normalfarbe {t}");
                        exp[id as usize] += 1.0;
                    }
                    assert!(floor.len() <= 4, "{ctx}: Strafleiste ueber MAX_BROKEN");
                    for c in 0..5 {
                        assert_eq!(f[base + 8 + 5 * k + c], exp[c] / 4.0, "{ctx}: Strafleiste Spieler {pi} Farbe {c}");
                    }
                    let rows = players[pi].get("pattern_lines").and_then(|x| x.as_array()).expect("pattern_lines");
                    assert_eq!(rows.len(), 6, "{ctx}: sechs Musterreihen");
                    for r in 0..6 {
                        let cap = rows[r].get("capacity").and_then(|x| x.as_f64()).unwrap();
                        let ph = rows[r].get("phantom_count").and_then(|x| x.as_f64()).unwrap();
                        assert_eq!(f[base + 18 + 6 * k + r], (ph / cap) as f32, "{ctx}: Phantome Spieler {pi} Reihe {r}");
                    }
                }
                checked += 1;
            }
        }
        assert!(checked >= 300, "zu wenige Zustaende geprueft: {checked}");
    }

    /// Abschnitt 15 gegen eine DRITTE Rechnung: nicht gegen `dome_pool_view`
    /// (das ist der JSON-Pfad selbst) und nicht gegen
    /// `dome_pool_knowledge_from_state` (das ist der Direktpfad selbst),
    /// sondern gegen den Stapel und die Blockliste des Zustands, hier eigens
    /// nachgezaehlt. Aufbau wie in `serialize.rs::dome_pool_view_tests`: zwei
    /// Rueckgabebloecke, einmal aus Sicht jedes Spielers.
    #[test]
    fn dome_pool_knowledge_matches_stack_from_both_views() {
        let base = LEN_BEFORE_DOME_POOL_KNOWLEDGE;
        let mut rng = StdRng::seed_from_u64(4711);
        let mut state = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
        state.note_dome_pool_return(2, 0); // Block A: Spieler 0, 2 Platten
        state.note_dome_pool_return(3, 1); // Block B: Spieler 1, 3 Platten
        let prefix = state.dome_tile_pool.len() - 5;
        assert_eq!(state.dome_pool_unknown_prefix_len(), prefix);

        let spec = |from: usize, to: usize, st: &crate::state::GameState| -> (usize, usize) {
            let s = st.dome_tile_pool[from..to].iter().filter(|t| t.is_special_type()).count();
            (s, (to - from) - s)
        };
        let (a_special, a_wild) = spec(prefix, prefix + 2, &state);
        let (b_special, b_wild) = spec(prefix + 2, prefix + 5, &state);
        let type_val = |i: usize, st: &crate::state::GameState| -> f32 {
            if st.dome_tile_pool[i].is_special_type() { 1.0 } else { -1.0 }
        };

        for viewer in [0usize, 1usize] {
            state.current_player = viewer;
            let f = state_to_features_direct(&state);
            assert_eq!(f.len(), INPUT_SIZE);
            assert_feature_parity(&state, &format!("viewer={viewer}"));
            let n18 = crate::dome::NUM_DOME_TILE_DESIGNS as f32;
            let n9 = crate::dome::NUM_SPECIAL_DOME_TILES as f32;
            assert_eq!(f[base], prefix as f32 / n18, "viewer={viewer}: Praefixlaenge");
            // Sicht 0: Block A eigen (2 Platten), Block B fremd (3).
            // Sicht 1: genau umgekehrt.
            let (own_len, own_s, own_w, own_from) = if viewer == 0 {
                (2usize, a_special, a_wild, prefix)
            } else {
                (3usize, b_special, b_wild, prefix + 2)
            };
            let (fo_len, fo_s, fo_w) = if viewer == 0 {
                (3usize, b_special, b_wild)
            } else {
                (2usize, a_special, a_wild)
            };
            assert_eq!(f[base + 1], own_len as f32 / n18, "viewer={viewer}: eigene Laenge");
            assert_eq!(f[base + 2], own_s as f32 / n9, "viewer={viewer}: eigene Spezial");
            assert_eq!(f[base + 3], own_w as f32 / n9, "viewer={viewer}: eigene Wild");
            for i in 0..DOME_POOL_TOP_TYPES {
                let want = if i < own_len { type_val(own_from + i, &state) } else { 0.0 };
                assert_eq!(f[base + 4 + i], want, "viewer={viewer}: Typ Position {i}");
            }
            assert_eq!(f[base + 8], fo_len as f32 / n18, "viewer={viewer}: fremde Laenge");
            assert_eq!(f[base + 9], fo_s as f32 / n9, "viewer={viewer}: fremde Spezial");
            assert_eq!(f[base + 10], fo_w as f32 / n9, "viewer={viewer}: fremde Wild");
        }
    }

    /// Zahlenprobe des JSON-Pfades gegen HANDGERECHNETE Werte -- dieselbe
    /// gestellte Sicht, mit der der Python-Zwilling
    /// (`neural_net.py::state_to_tensor_python`) am 2026-09-11 geprueft
    /// wurde. Damit haengt die Uebereinstimmung der beiden Bauer nicht allein
    /// am Paritaets-Werkzeug (das ein gebautes Wheel braucht): die elf Zahlen
    /// stehen hier und dort als Literale.
    #[test]
    fn dome_pool_knowledge_json_path_matches_hand_computed_values() {
        let mut rng = StdRng::seed_from_u64(3);
        let state = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
        let mut v = state_to_json(&state, true);
        v.as_object_mut().unwrap().insert(
            "dome_pool_view".to_string(),
            serde_json::json!({
                "unknown_prefix": 4,
                "blocks": [
                    {"own": true, "len": 2, "special": 1, "wild": 1, "types": ["special", "wild"]},
                    {"own": false, "len": 3, "special": 1, "wild": 2, "types": null},
                ],
            }),
        );
        let f = state_to_features(&v);
        assert_eq!(f.len(), INPUT_SIZE);
        // Nur die elf Werte von Abschnitt 15; Abschnitt 16 haengt dahinter.
        let got: Vec<f32> =
            f[LEN_BEFORE_DOME_POOL_KNOWLEDGE..LEN_BEFORE_SIGHT_APPENDIX].to_vec();
        let want: Vec<f32> = vec![
            4.0 / 18.0, // unbekanntes Praefix
            2.0 / 18.0, // eigene Laenge
            1.0 / 9.0,  // eigene Spezial
            1.0 / 9.0,  // eigene Wild
            1.0,        // Typ Position 0: special
            -1.0,       // Typ Position 1: wild
            0.0,        // Position 2 existiert nicht
            0.0,        // Position 3 existiert nicht
            3.0 / 18.0, // fremde Laenge
            1.0 / 9.0,  // fremde Spezial
            2.0 / 9.0,  // fremde Wild
        ];
        assert_eq!(got, want, "Abschnitt 15, JSON-Pfad");

        // Zusammengelegt aus dome_pool_knowledge_is_zero_without_blocks_in_json_path:
        // Bestandsfall (frisches Spiel, Alt-Records): keine Bloecke, also elf
        // Nullen -- und zwar auch fuer das Praefix. Damit sieht ein Alt-Record
        // das Merkmal AUSGESCHALTET statt einer erfundenen Sicht; der Python-
        // Zwilling macht dasselbe, wenn `dome_pool_view` im Record fehlt.
        {
            let mut rng = StdRng::seed_from_u64(5);
            let state = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
            let mut v = state_to_json(&state, true);
            v.as_object_mut().unwrap().remove("dome_pool_view");
            let f = state_to_features(&v);
            assert_eq!(f.len(), INPUT_SIZE);
            // Nur der 15er-Bereich: Abschnitt 16 dahinter liest andere Felder,
            // die im selben Record sehr wohl gesetzt sind (Phase, Turm, Spieler).
            for (i, x) in f[LEN_BEFORE_DOME_POOL_KNOWLEDGE..LEN_BEFORE_SIGHT_APPENDIX]
                .iter()
                .enumerate()
            {
                assert_eq!(*x, 0.0, "Alt-Record ohne dome_pool_view: Wert {i} != 0");
            }
            // Mit Feld, aber ohne Bloecke: nur das Praefix traegt.
            let v2 = state_to_json(&state, true);
            let f2 = state_to_features(&v2);
            assert_eq!(
                f2[LEN_BEFORE_DOME_POOL_KNOWLEDGE],
                state.dome_tile_pool.len() as f32 / crate::dome::NUM_DOME_TILE_DESIGNS as f32
            );
            for x in &f2[LEN_BEFORE_DOME_POOL_KNOWLEDGE + 1..LEN_BEFORE_SIGHT_APPENDIX] {
                assert_eq!(*x, 0.0, "ohne Bloecke traegt nur das Praefix");
            }
        }
    }

    /// Sichtgleichheits-Test (PREREG_stack_top_feature.md par.6 Punkt 6a):
    /// JEDER der 39 neuen Werte stimmt mit dem zugehoerigen Record-Feld
    /// ueberein, ueber mindestens 300 Zustaende. Geprueft wird gegen
    /// `state_to_json` -- also gegen das, was der Spieler am Tisch und der
    /// Trainingskorpus sehen, nicht gegen eine zweite Rechnung im Encoder.
    /// P.7 muss die Startsetzung anzeigen, obwohl `state.phase` dort "drafting"
    /// sagt (Korrektur 2026-09-14). Der Test deckt BEIDE Encoder-Pfade ab -- den
    /// direkten aus dem Zustand und den aus dem Record-JSON -- und die Gegenprobe,
    /// dass nach erledigter Startsetzung wieder "drafting" steht.
    #[test]
    fn phase_shows_start_placement_while_a_start_tile_is_pending() {
        let idx_start = SIGHT_PHASE_ORDER.iter().position(|p| *p == "start_placement").unwrap();
        let idx_draft = SIGHT_PHASE_ORDER.iter().position(|p| *p == "drafting").unwrap();
        let base = LEN_BEFORE_SIGHT_APPENDIX + 3; // P.3 belegt die ersten drei Werte.

        // Aufbau wie im Helfer `random_drafting_states`, aber OHNE dessen Zeile,
        // die `start_tile_pending` abraeumt -- genau diese Lage ist der Prueffall.
        let mut rng = StdRng::seed_from_u64(4242);
        let mut game = Game { state: setup_new_game(["P1".into(), "P2".into()], 0, &mut rng) };
        // Vorbedingung: die Engine steht in Drafting, obwohl beide Spieler noch
        // setzen muessen -- genau die Lage, die den Sichtpunkt bisher verschluckt hat.
        assert_eq!(game.state.phase.as_str(), "drafting");
        assert!(game.state.players.iter().any(|p| p.start_tile_pending));

        let f = state_to_features_direct(&game.state);
        assert_eq!(f[base + idx_start], 1.0, "Zustandspfad: start_placement fehlt");
        assert_eq!(f[base + idx_draft], 0.0, "Zustandspfad: drafting darf nicht zusaetzlich stehen");

        let v = state_to_json(&game.state, true);
        let f_json = sight_values_from_json(&v, FeatureFormula::V1);
        assert_eq!(
            f_json.phase_index,
            Some(idx_start),
            "JSON-Pfad muss dasselbe liefern wie der Zustandspfad (Paritaet)"
        );

        // Gegenprobe: sind alle Startkacheln gelegt, steht wieder "drafting".
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        let f2 = state_to_features_direct(&game.state);
        assert_eq!(f2[base + idx_start], 0.0);
        assert_eq!(f2[base + idx_draft], 1.0);
    }

    #[test]
    fn sight_appendix_matches_record_fields() {
        let base = LEN_BEFORE_SIGHT_APPENDIX;
        let mut checked = 0usize;
        // 12 Seeds x 60 Schritte wie bei `plate_type_sight_matches_gui_json`;
        // Drafting endet frueher, 12 Seeds decken die geforderten >= 300 ab.
        for seed in 0..12u64 {
            for (i, s) in random_drafting_states(seed, 60).into_iter().enumerate() {
                let ctx = format!("seed={seed} step={i}");
                let v = state_to_json(&s, true);
                let f = state_to_features_direct(&s);
                let curr = v
                    .get("current_player")
                    .and_then(|x| x.as_i64())
                    .expect("current_player") as usize;

                // P.3 -- Ziehserie.
                let draw = v
                    .get("pending_stack_draw")
                    .and_then(|x| x.as_array())
                    .map(|a| a.as_slice())
                    .unwrap_or(&[]);
                let special = draw
                    .iter()
                    .filter(|t| t.get("bonus").and_then(|b| b.as_i64()).unwrap_or(0) > 0)
                    .count();
                assert_eq!(f[base], draw.len() as f32 / 18.0, "{ctx}: P.3 Laenge");
                assert_eq!(
                    f[base + 1],
                    (draw.len() - special) as f32 / 18.0,
                    "{ctx}: P.3 Wild"
                );
                assert_eq!(f[base + 2], special as f32 / 18.0, "{ctx}: P.3 Spezial");

                // P.7 -- genau ein Phasen-Bit, und zwar das der Record-Phase.
                let phase = v.get("phase").and_then(|x| x.as_str()).expect("phase");
                let hot: Vec<usize> = (0..6).filter(|k| f[base + 3 + k] == 1.0).collect();
                assert_eq!(hot.len(), 1, "{ctx}: P.7 nicht genau ein Bit: {hot:?}");
                assert_eq!(
                    SIGHT_PHASE_ORDER[hot[0]], phase,
                    "{ctx}: P.7 zeigt die falsche Phase"
                );

                // P.9 -- Turm je Farbe.
                let tower = v
                    .get("tower_colors")
                    .and_then(|x| x.as_array())
                    .expect("tower_colors");
                for k in 0..5 {
                    let want = tower[k].as_u64().expect("Turmzaehler") as f32 / 13.0;
                    assert_eq!(f[base + 9 + k], want, "{ctx}: P.9 Farbe {k}");
                }

                // P.11 und P.14 -- Spieler am Zug zuerst.
                let players = v.get("players").and_then(|x| x.as_array()).expect("players");
                for (slot, pi) in [curr, 1 - curr].into_iter().enumerate() {
                    let p = &players[pi];
                    let chips =
                        p.get("unused_chip_count").and_then(|x| x.as_u64()).expect("chips") as f32;
                    assert_eq!(f[base + 14 + slot], chips / 10.0, "{ctx}: P.11 Spieler {pi}");
                    let tmr = p
                        .get("tiled_max_row")
                        .and_then(|x| x.as_i64())
                        .expect("tiled_max_row") as f32;
                    assert_eq!(
                        f[base + 36 + slot],
                        (tmr + 1.0) / 6.0,
                        "{ctx}: P.14 Spieler {pi}"
                    );
                }

                // P.12 und P.13 -- aus `dome_pool_view`.
                let view = v.get("dome_pool_view").expect("dome_pool_view");
                let blocks = view
                    .get("blocks")
                    .and_then(|x| x.as_array())
                    .expect("blocks");
                let mut want_designs = [0.0f32; 18];
                let mut depth = view
                    .get("unknown_prefix")
                    .and_then(|x| x.as_u64())
                    .expect("unknown_prefix") as f32;
                let mut want_first_depth = 0.0f32;
                let mut want_own = 0.0f32;
                let mut own_seen = false;
                for b in blocks {
                    let own = b.get("own").and_then(|x| x.as_bool()).expect("own");
                    // Sichtregel: die Vorderseite kennt nur, wer aufgehoert hat
                    // zu ziehen -- ein FREMDER Block darf keine Designs tragen.
                    let designs = b.get("designs").expect("designs");
                    assert_eq!(
                        designs.is_null(),
                        !own,
                        "{ctx}: designs steht genau am eigenen Block"
                    );
                    if own {
                        for d in designs.as_array().expect("Design-Liste") {
                            want_designs[d.as_u64().expect("Design-Nummer") as usize] = 1.0;
                        }
                        want_own += 1.0;
                        if !own_seen {
                            own_seen = true;
                            want_first_depth = depth;
                        }
                    }
                    depth += b.get("len").and_then(|x| x.as_u64()).expect("len") as f32;
                }
                for k in 0..18 {
                    assert_eq!(f[base + 16 + k], want_designs[k], "{ctx}: P.12 Design {k}");
                }
                assert_eq!(f[base + 34], want_first_depth / 18.0, "{ctx}: P.13 Tiefe");
                assert_eq!(f[base + 35], want_own / 6.0, "{ctx}: P.13 Blockzahl");

                // P.15 -- Startspieler der naechsten Runde.
                let fp = v
                    .get("first_player_next_round")
                    .and_then(|x| x.as_i64())
                    .expect("first_player_next_round") as usize;
                assert_eq!(
                    f[base + 38],
                    if fp == curr { 1.0 } else { 0.0 },
                    "{ctx}: P.15"
                );

                checked += 1;
            }
        }
        assert!(checked >= 300, "nur {checked} Zustaende geprueft, >= 300 gefordert");
    }

    /// Additivitaets-Regel (2D-Encoder-Regel, docs/architecture_reference.md) und
    /// Regressionsschutz fuer Altmodelle: jeder spaeter angehaengte Abschnitt
    /// haengt HINTER den Altbreiten 714/744/755/794/884, hat genau seine
    /// deklarierte Laenge, liegt in seinem Wertebereich, und der Vorgaenger
    /// bleibt Wert fuer Wert an seinem Platz. Zusammengelegt aus
    /// plate_type_sight_is_appended_after_old_vector (Teil 1),
    /// dome_pool_knowledge_is_appended_after_744 (Teil 2),
    /// sight_appendix_is_appended_after_755, old_755_layout_keeps_the_old_vector,
    /// tiling_projection_is_appended_after_794 und
    /// ordered_designs_are_appended_after_884 (Teil 3, gemeinsame Zustandsschleife
    /// ueber die Seeds 0..6; die Altbreiten-Schleife des 755er-Tests lief ueber
    /// 0..6, die der anderen ueber 0..4).
    #[test]
    fn appended_sections_extend_the_old_vector_without_moving_it() {
        // Teil 1, Altbreite 714: `net.rs::build_inputs` liefert einem
        // 714er-Layout exakt die ersten 714 Werte -- die neuen acht haengen
        // dahinter und aendern keinen Index davor.
        {
            let states = random_drafting_states(11, 30);
            let s = states.last().expect("mind. ein Zustand");
            let f = state_to_features_direct(s);
            assert_eq!(f.len(), INPUT_SIZE);
            // Der Anhang der Abschnitte 12-14 ist genau 30 Werte lang und haengt
            // hinter den 714 Altwerten; alle 30 liegen in [0, 1]. Abschnitt 15
            // haengt seinerseits dahinter und wird eigens geprueft (dort sind
            // auch -1 zulaessig).
            let old_len = LEN_BEFORE_PLATE_TYPE_SIGHT;
            assert_eq!(
                LEN_BEFORE_DOME_POOL_KNOWLEDGE - old_len,
                30,
                "Anhang der Abschnitte 12-14 ist genau 30 Werte lang"
            );
            for x in &f[old_len..old_len + 8] {
                assert!(*x == 0.0 || *x == 1.0, "Plattentyp-Werte sind One-hot: {x}");
            }
            for x in &f[old_len..LEN_BEFORE_DOME_POOL_KNOWLEDGE] {
                assert!((0.0..=1.0).contains(x), "Anhangswert ausserhalb [0, 1]: {x}");
            }
        }

        // Teil 2, Altbreite 744: Abschnitt 15 haengt HINTER den 744 Werten, die
        // der Champion v27-b01 deklariert. Wertebereich: Laengen/Zaehler in
        // [0, 1], Typen in {-1, 0, +1}.
        {
            assert_eq!(
                LEN_BEFORE_SIGHT_APPENDIX - LEN_BEFORE_DOME_POOL_KNOWLEDGE,
                DOME_POOL_KNOWLEDGE_VALUES,
                "Abschnitt 15 ist genau {DOME_POOL_KNOWLEDGE_VALUES} Werte lang"
            );
            let mut rng = StdRng::seed_from_u64(4711);
            let mut state = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
            state.note_dome_pool_return(2, 0);
            state.note_dome_pool_return(3, 1);
            let f = state_to_features_direct(&state);
            let base = LEN_BEFORE_DOME_POOL_KNOWLEDGE;
            // Nur der 15er-Bereich; Abschnitt 16 dahinter hat eigene Grenzen (Teil 3).
            for (i, x) in f[base..LEN_BEFORE_SIGHT_APPENDIX].iter().enumerate() {
                if (4..4 + DOME_POOL_TOP_TYPES).contains(&i) {
                    assert!(
                        *x == -1.0 || *x == 0.0 || *x == 1.0,
                        "Typwert {i} ausserhalb {{-1, 0, +1}}: {x}"
                    );
                } else {
                    assert!((0.0..=1.0).contains(x), "Wert {i} ausserhalb [0, 1]: {x}");
                }
            }
        }

        // Teil 3, Altbreiten 755 / 794 / 884: Laengen der Abschnitte 16-18.
        assert_eq!(
            LEN_BEFORE_TILING_PROJECTION - LEN_BEFORE_SIGHT_APPENDIX,
            SIGHT_VALUES,
            "Abschnitt 16 ist genau {SIGHT_VALUES} Werte lang"
        );
        assert_eq!(SIGHT_VALUES, 39, "Zuschnitt laut Prereg par.15: 39 Werte");
        // Seit Abschnitt 18 (R2/P.16, 2026-09-18) folgen 4 Werte hinter der
        // Projektion: der 17er-Bereich endet bei LEN_BEFORE_ORDERED_DESIGNS.
        assert_eq!(
            LEN_BEFORE_ORDERED_DESIGNS - LEN_BEFORE_TILING_PROJECTION,
            TILING_PROJECTION_VALUES,
            "Abschnitt 17 ist genau {TILING_PROJECTION_VALUES} Werte lang"
        );
        assert_eq!(TILING_PROJECTION_VALUES, 90, "Zuschnitt laut Prereg par.18: 2 x (36 + 9)");
        assert_eq!(
            INPUT_SIZE - LEN_BEFORE_ORDERED_DESIGNS,
            ORDERED_DESIGN_VALUES,
            "Abschnitt 18 ist genau {ORDERED_DESIGN_VALUES} Werte lang"
        );
        assert_eq!(ORDERED_DESIGN_VALUES, 4, "Zuschnitt laut Prereg par.12.6: vier Werte");
        for seed in 0..6u64 {
            for (i, s) in random_drafting_states(seed, 40).into_iter().enumerate() {
                let ctx = format!("seed={seed} step={i}");
                let f = state_to_features_direct(&s);
                let via_json = state_to_features(&state_to_json(&s, true));
                assert_eq!(f.len(), INPUT_SIZE, "{ctx}: Laenge");
                // Altbreite 755: der Praefix beider Pfade ist Wert fuer Wert
                // gleich; eine Abweichung waere ein Eingriff in den Altbestand
                // (ein 755er-Modell bekommt exakt den alten Vektor, der
                // Inferenzpfad `Net::build_inputs` KUERZT, fuellt nie auf).
                for k in 0..LEN_BEFORE_SIGHT_APPENDIX {
                    assert_eq!(f[k], via_json[k], "{ctx}: Altwert #{k} weicht ab");
                }
                // Abschnitt 16: alles in [0, 1], ohne Ausnahme. Die Bonuschip-Werte
                // (P.11) normieren seit der Korrektur vom 2026-09-13 auf die
                // Regel-Obergrenze 10 (`board.rs::BONUS_CHIPS_PER_ROUND` mal fuenf
                // Runden). Nur der 16er-Bereich; Abschnitt 17 dahinter hat eigene Grenzen.
                for (j, x) in f[LEN_BEFORE_SIGHT_APPENDIX..LEN_BEFORE_TILING_PROJECTION].iter().enumerate() {
                    assert!(
                        (0.0..=1.0).contains(x),
                        "{ctx}: Abschnitt-16-Wert {j} ausserhalb [0, 1]: {x}"
                    );
                }
                // Abschnitt 17: nur Bits (Abschnitt 18 dahinter traegt normierte
                // Design-Nummern), und der 39er-Block von Abschnitt 16 steht Wert
                // fuer Wert weiter an den Indizes 755..794.
                for (j, x) in f[LEN_BEFORE_TILING_PROJECTION..LEN_BEFORE_ORDERED_DESIGNS]
                    .iter()
                    .enumerate()
                {
                    assert!(
                        *x == 0.0 || *x == 1.0,
                        "{ctx}: Abschnitt-17-Wert {j} ist weder 0 noch 1: {x}"
                    );
                }
                let mut sight = Vec::new();
                push_sight_values(&mut sight, &sight_values_from_state(&s, FeatureFormula::V1));
                assert_eq!(
                    &f[LEN_BEFORE_SIGHT_APPENDIX..LEN_BEFORE_TILING_PROJECTION],
                    sight.as_slice(),
                    "{ctx}: Abschnitt 16 ist verschoben"
                );
                // Abschnitt 18: vier Werte in [0, 1], der 90er-Block von
                // Abschnitt 17 bleibt Wert fuer Wert an seinem Platz.
                for (j, x) in f[LEN_BEFORE_ORDERED_DESIGNS..].iter().enumerate() {
                    assert!(
                        (0.0..=1.0).contains(x),
                        "{ctx}: Abschnitt-18-Wert {j} liegt ausserhalb [0,1]: {x}"
                    );
                }
                let mut proj = Vec::new();
                push_tiling_projection(&mut proj, &tiling_projection_from_state(&s));
                assert_eq!(
                    &f[LEN_BEFORE_TILING_PROJECTION..LEN_BEFORE_ORDERED_DESIGNS],
                    proj.as_slice(),
                    "{ctx}: Abschnitt 17 ist verschoben"
                );
            }
        }
    }

    /// Sichtgleichheit von Abschnitt 18 gegen die Wahrheitsquelle: die vier
    /// Werte sind die Design-Nummern der obersten vier Positionen des obersten
    /// EIGENEN Rueckgabeblocks, `/17`; `0`, wo die Position fehlt. Fremde
    /// Bloecke tragen `designs_ordered = null` und dürfen nie einfliessen
    /// (Netz-sieht-MEHR ausgeschlossen) -- geprueft in BEIDEN Encoder-Pfaden
    /// und am Record-Feld selbst.
    #[test]
    fn ordered_designs_only_read_the_own_block_in_both_paths() {
        let base = LEN_BEFORE_ORDERED_DESIGNS;
        let mut checked = 0usize;
        let mut saw_own_block = false;
        let mut saw_foreign_block = false;
        for seed in 0..12u64 {
            for (i, s) in random_drafting_states(seed, 60).into_iter().enumerate() {
                let ctx = format!("seed={seed} step={i}");
                let f = state_to_features_direct(&s);
                let v = state_to_json(&s, true);
                let via_json = state_to_features(&v);

                // Erwartung aus dem Zustand heraus (dritte Rechnung, nicht der
                // Encoder-Code): oberster Block mit `returner == current_player`.
                let pool_len = s.dome_tile_pool.len();
                let mut start = s.dome_pool_unknown_prefix_len().min(pool_len);
                let mut want = [0.0f32; ORDERED_DESIGN_VALUES];
                for b in &s.dome_pool_known_blocks {
                    let end = (start + b.len).min(pool_len);
                    if b.returner == s.current_player {
                        saw_own_block = true;
                        let slice = &s.dome_tile_pool[start..end];
                        for (k, slot) in want.iter_mut().enumerate() {
                            *slot = match slice.get(k) {
                                Some(t) => t.tile_id as f32 / 17.0,
                                None => 0.0,
                            };
                        }
                        break;
                    }
                    saw_foreign_block = true;
                    start = end;
                }

                for k in 0..ORDERED_DESIGN_VALUES {
                    assert_eq!(f[base + k], want[k], "{ctx}: Abschnitt-18-Wert {k} (Direktpfad)");
                    assert_eq!(via_json[base + k], want[k], "{ctx}: Abschnitt-18-Wert {k} (JSON-Pfad)");
                }

                // Das Record-Feld selbst: `designs_ordered` steht GENAU am
                // eigenen Block, fremde haben `null` -- und es ist dieselbe
                // Multimenge wie das sortierte `designs`.
                if let Some(blocks) =
                    v.get("dome_pool_view").and_then(|x| x.get("blocks")).and_then(|x| x.as_array())
                {
                    for b in blocks {
                        let own = b.get("own").and_then(|x| x.as_bool()).unwrap_or(false);
                        let ord = b.get("designs_ordered").expect("designs_ordered");
                        assert_eq!(
                            !own,
                            ord.is_null(),
                            "{ctx}: designs_ordered steht genau am eigenen Block"
                        );
                        if own {
                            let mut a: Vec<u64> = ord
                                .as_array()
                                .expect("Liste")
                                .iter()
                                .map(|x| x.as_u64().expect("Design-Nummer"))
                                .collect();
                            let mut bb: Vec<u64> = b
                                .get("designs")
                                .and_then(|x| x.as_array())
                                .expect("designs")
                                .iter()
                                .map(|x| x.as_u64().expect("Design-Nummer"))
                                .collect();
                            a.sort_unstable();
                            bb.sort_unstable();
                            assert_eq!(a, bb, "{ctx}: dieselbe Multimenge wie `designs`");
                        }
                    }
                }
                checked += 1;
            }
        }
        assert!(checked >= 300, "nur {checked} Zustaende geprueft, >= 300 gefordert");
        assert!(saw_own_block, "die Fixtur muss eigene Rueckgabebloecke erzeugen");
        // Fremde Bloecke sind in einer Zufallspartie haeufig, aber nicht
        // garantiert -- die `null`-Pruefung oben greift fuer jeden, der
        // auftritt. Der Zaehler bleibt als Diagnose stehen.
        let _ = saw_foreign_block;
    }

    /// Sichtgleichheit gegen die WAHRHEITSQUELLE: jeder der 90 Werte ist genau
    /// das, was `tiling_solver::project_max_tiling` fuer diesen Spieler sagt --
    /// und zwar in Zugreihenfolge (Spieler am Zug zuerst). Geprueft in BEIDEN
    /// Encoder-Pfaden ueber mindestens 300 Zustaende.
    #[test]
    fn tiling_projection_matches_the_solver_in_both_paths() {
        let base = LEN_BEFORE_TILING_PROJECTION;
        let cells = crate::tiling_solver::PROJECTION_CELLS;
        let slots = crate::tiling_solver::PROJECTION_SLOTS;
        let mut checked = 0usize;
        let mut saw_fill = false;
        for seed in 0..12u64 {
            for (i, s) in random_drafting_states(seed, 60).into_iter().enumerate() {
                let ctx = format!("seed={seed} step={i}");
                let f = state_to_features_direct(&s);
                let via_json = state_to_features(&state_to_json(&s, true));
                let curr = s.current_player.min(1);
                for (slot_of_vector, pi) in [curr, 1 - curr].into_iter().enumerate() {
                    let proj = crate::tiling_solver::project_max_tiling(&s, pi);
                    let off = base + slot_of_vector * (cells + slots);
                    for c in 0..cells {
                        let want = if proj.newly_filled[c] { 1.0 } else { 0.0 };
                        assert_eq!(f[off + c], want, "{ctx}: Zelle {c} von Spieler {pi}");
                        assert_eq!(via_json[off + c], want, "{ctx}: Zelle {c} (JSON-Pfad)");
                        if want == 1.0 {
                            saw_fill = true;
                        }
                    }
                    for sl in 0..slots {
                        let want = if proj.newly_completed[sl] { 1.0 } else { 0.0 };
                        assert_eq!(f[off + cells + sl], want, "{ctx}: Slot {sl} von Spieler {pi}");
                        assert_eq!(via_json[off + cells + sl], want, "{ctx}: Slot {sl} (JSON-Pfad)");
                    }
                }
                checked += 1;
            }
        }
        assert!(checked >= 300, "nur {checked} Zustaende geprueft, >= 300 gefordert");
        assert!(saw_fill, "kein einziger Zustand fuellt eine Zelle -- leer gruen");
    }

    /// Der EINZELN exportierte Block (den der Python-Zwilling aus dem Wheel
    /// holt) ist Wert fuer Wert der Schwanz des vollen Vektors -- sonst koennten
    /// Rust-Pfad und Zwilling auseinanderlaufen, ohne dass es auffaellt.
    #[test]
    fn projection_export_matches_the_vector_tail() {
        for seed in 0..4u64 {
            for (i, s) in random_drafting_states(seed, 30).into_iter().enumerate() {
                let v = state_to_json(&s, true);
                let full = state_to_features(&v);
                let block = tiling_projection_values_from_json(&v);
                assert_eq!(block.len(), TILING_PROJECTION_VALUES, "seed={seed} step={i}: Laenge");
                // Seit Abschnitt 18 (R2/P.16, 2026-09-18) haengen 4 Werte HINTER der
                // Projektion; verglichen wird darum der 17er-Bereich, nicht der Schwanz.
                assert_eq!(
                    &full[LEN_BEFORE_TILING_PROJECTION..LEN_BEFORE_ORDERED_DESIGNS],
                    block.as_slice(),
                    "seed={seed} step={i}: Export weicht vom Vektor ab"
                );
            }
        }
    }

    /// Tabelle ueber Zustandsfamilien, je Fall dieselbe Paritaetspruefung
    /// `assert_feature_parity` (zusammengelegt aus
    /// direct_matches_json_path_on_fresh_start,
    /// direct_matches_json_path_across_random_drafting_games und
    /// direct_matches_json_path_in_tiling_phase): frischer Start, Zufallspartien
    /// im Drafting, Tiling-Phase.
    #[test]
    fn direct_matches_json_path_across_random_drafting_games() {
        // Fall frischer Start.
        let mut rng = StdRng::seed_from_u64(0);
        let s = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
        assert_feature_parity(&s, "frischer Start");

        // Fall Zufallspartien im Drafting.
        for seed in 0..8u64 {
            for (i, s) in random_drafting_states(seed, 40).into_iter().enumerate() {
                assert_feature_parity(&s, &format!("seed={seed} step={i}"));
            }
        }

        // Fall Tiling-Phase. Wie mcts.rs::none_outside_drafting: Phase manuell
        // umschalten, um den phase_id/chippable_pairs-Zweig zu pruefen, ohne eine
        // volle Tiling-Sequenz nachzuspielen.
        let states = random_drafting_states(3, 20);
        let mut s = states.last().expect("mind. ein Zustand").clone();
        s.phase = crate::state::Phase::Tiling;
        assert_feature_parity(&s, "Tiling-Phase (manuell umgeschaltet)");
    }

    /// `action_to_id`-Rundtrip: verschiedene Aktions-TYP-Familien duerfen sich
    /// niemals ueberlappende ID-Bereiche teilen (waere ein stiller Policy-
    /// Leak), waehrend INNERHALB einer Familie bewusstes Kollabieren erlaubt
    /// ist (Sonnenzug-Farbreihenfolge -- siehe net_mcts.rs::build_untried_actions;
    /// Kuppelplatten-Slot/Rotation kollabieren seit Baustein B NICHT mehr,
    /// jede Kombination hat eine eigene ID). `NUM_ACTIONS` muss exakt
    /// `max_id + 1` sein, sonst wird entweder ein Teil des Policy-Kopfs nie
    /// trainiert (zu gross) oder eine echte ID faellt aus dem Head-Bereich
    /// (zu klein, harter Crash beim Training).
    #[test]
    fn action_to_id_ranges_stay_within_num_actions_and_dont_collide() {
        use serde_json::json;

        let mut ranges: Vec<(&str, usize, usize)> = Vec::new();
        let mut record = |label: &'static str, ids: Vec<usize>| {
            let lo = *ids.iter().min().expect("nichtleere ID-Liste");
            let hi = *ids.iter().max().expect("nichtleere ID-Liste");
            ranges.push((label, lo, hi));
        };

        record("pass", vec![action_to_id(&json!({"type": "pass"}))]);
        record("end_tiling", vec![action_to_id(&json!({"type": "end_tiling"}))]);

        let mut stone_ids = Vec::new();
        for color in ["blau", "gelb", "rot", "schwarz", "türkis"] {
            for row in -1..=5i64 {
                for f in 0..6 {
                    stone_ids.push(action_to_id(
                        &json!({"type": "stone", "color": color, "row": row, "factory_index": f}),
                    ));
                }
            }
        }
        record("stone", stone_ids);

        let mut tiling_ids = Vec::new();
        for pr in 0..6 {
            for sr in 0..3 {
                for sc in 0..3 {
                    tiling_ids.push(action_to_id(
                        &json!({"type": "tiling", "pattern_row": pr, "slot_row": sr, "slot_col": sc}),
                    ));
                }
            }
        }
        record("tiling", tiling_ids);

        // Baustein B: 3 Auslage-Platten x 3x3 Kuppelraster, Kachel+Slot ZUSAMMEN
        // (Rotation ist eine separate Stufe-2-Suchknotenentscheidung, siehe
        // game.rs::generate_dome_moves / Action::ChooseDomeRotation).
        //
        // ACHTUNG beim Erweitern: der Typ `"dome"` (Startsetzung) teilt sich
        // diesen Bereich ABSICHTLICH (gleiche Entscheidung, andere Record-Form,
        // siehe action_to_id) und darf hier NICHT als eigene Familie
        // aufgenommen werden -- er wuerde per Konstruktion "ueberlappen".
        let mut dome_slot_ids = Vec::new();
        for d in 0..3 {
            for sr in 0..3 {
                for sc in 0..3 {
                    dome_slot_ids.push(action_to_id(&json!({
                        "type": "choose_dome_slot", "display_index": d, "slot_row": sr, "slot_col": sc
                    })));
                }
            }
        }
        record("choose_dome_slot", dome_slot_ids);

        // pending_index grosszuegig ueber MAX_PENDING_STACK_TILES hinaus getestet
        // (muss gedeckelt werden, nicht crashen).
        let mut draw_stack_slot_ids = Vec::new();
        for p in 0..8 {
            for sr in 0..3 {
                for sc in 0..3 {
                    draw_stack_slot_ids.push(action_to_id(&json!({
                        "type": "choose_draw_stack_slot", "pending_index": p, "slot_row": sr, "slot_col": sc
                    })));
                }
            }
        }
        record("choose_draw_stack_slot", draw_stack_slot_ids);

        // Stufe 2: EINE gemeinsame Rotation-ID-Familie fuer beide Pfade.
        let mut dome_rotation_ids = Vec::new();
        for rot in [0, 90, 180, 270] {
            dome_rotation_ids.push(action_to_id(&json!({ "type": "choose_dome_rotation", "rotation": rot })));
        }
        record("choose_dome_rotation", dome_rotation_ids);

        let mut use_chips_ids = Vec::new();
        for pr in 0..6 {
            use_chips_ids.push(action_to_id(&json!({"type": "use_chips", "pattern_row": pr})));
        }
        record("use_chips", use_chips_ids);

        let mut bonus_chip_ids = Vec::new();
        for f in 0..4 {
            bonus_chip_ids.push(action_to_id(&json!({"type": "bonus_chip", "factory_index": f})));
        }
        record("bonus_chip", bonus_chip_ids);

        record("dome_stack_peek", vec![action_to_id(&json!({"type": "dome_stack_peek"}))]);

        // Weg A (`PREREG_moon_stack_order.md` par.12.2 Punkt 3): fuenf Farben,
        // EINE Familie fuer alle Stufen des Knotens.
        let mut moon_top_ids = Vec::new();
        for color in ["blau", "gelb", "rot", "schwarz", "türkis"] {
            moon_top_ids.push(action_to_id(&json!({"type": "choose_moon_top", "color": color})));
        }
        record("choose_moon_top", moon_top_ids);

        // R3 (`PREREG_dome_return_order.md` par.12.1): drei Zieh-Positionen,
        // `draw_index` grosszuegig ueber den Deckel hinaus getestet (muss
        // gedeckelt werden, nicht in die Nachbarfamilie laufen).
        let mut return_first_ids = Vec::new();
        for pos in 0..8 {
            return_first_ids
                .push(action_to_id(&json!({"type": "choose_return_first", "draw_index": pos})));
        }
        record("choose_return_first", return_first_ids);

        // K2 (2026-11-30): "aufhoeren zu ziehen", eine feste ID hinter 413.
        record("dome_stack_stop", vec![action_to_id(&json!({"type": "dome_stack_stop"}))]);

        // S1 (2026-12-03, `PREREG_entity_net_tiling.md` par.4i-b): 36 Zell-IDs,
        // ZWEITE Abbildung der Tiling-Platzierung (`tiling_cell_action_id`),
        // hinter 414 angehaengt. Ueber alle Slot-/Space-Kombinationen.
        let mut tiling_cell_ids = Vec::new();
        for sr in 0..3 {
            for sc in 0..3 {
                for si in 0..4 {
                    tiling_cell_ids.push(tiling_cell_action_id(sr, sc, si));
                }
            }
        }
        record("tiling_cell", tiling_cell_ids);

        // S3 (2026-12-17, `PREREG_entity_net_tiling.md` par.4i-h-7): 15 Chip-Arten-IDs
        // und die Abschluss-ID, hinter den Zell-IDs angehaengt.
        let mut chip_ids: Vec<usize> = (0..CHIP_KIND_ACTION_COUNT)
            .map(|k| chip_kind_action_id(k).expect("Chip-Art im Raum"))
            .collect();
        chip_ids.push(CHIP_CONFIRM_ACTION_ID);
        record("chip_policy", chip_ids);

        for i in 0..ranges.len() {
            for j in (i + 1)..ranges.len() {
                let (name_a, lo_a, hi_a) = ranges[i];
                let (name_b, lo_b, hi_b) = ranges[j];
                assert!(
                    hi_a < lo_b || hi_b < lo_a,
                    "ID-Bereiche ueberlappen: {name_a}=[{lo_a},{hi_a}] vs {name_b}=[{lo_b},{hi_b}]"
                );
            }
        }

        let global_max = ranges.iter().map(|&(_, _, hi)| hi).max().expect("mind. eine Familie");
        assert_eq!(
            crate::net_mcts::NUM_ACTIONS,
            global_max + 1,
            "NUM_ACTIONS ({}) sollte genau max_id+1 ({}) sein",
            crate::net_mcts::NUM_ACTIONS,
            global_max + 1
        );
    }

    /// S1 (`PREREG_entity_net_tiling.md` par.4i-b): die Zell-ID ist auf allen
    /// regelkonformen Platzierungen (`slot_row = pattern_row / 2`, `space_index`
    /// aus der passenden Teilreihe, `round_end::validate_tiling_action`)
    /// bijektiv auf 415..450, und ihre Zeile ist die Musterreihe.
    #[test]
    fn tiling_cell_action_id_is_bijective_on_rule_conform_placements() {
        use std::collections::BTreeSet;
        let mut seen = BTreeSet::new();
        for pr in 0..6usize {
            let sr = pr / 2;
            for sc in 0..3usize {
                for si in [(pr % 2) * 2, (pr % 2) * 2 + 1] {
                    let id = tiling_cell_action_id(sr, sc, si);
                    assert!(
                        (TILING_CELL_ACTION_ID_BASE..TILING_CELL_ACTION_ID_BASE + TILING_CELL_ACTION_COUNT)
                            .contains(&id),
                        "Zell-ID {id} ausserhalb 415..450"
                    );
                    assert_eq!((id - TILING_CELL_ACTION_ID_BASE) / 6, pr, "row6 == pattern_row");
                    assert!(seen.insert(id), "Zell-ID {id} doppelt (pr {pr}, sc {sc}, si {si})");
                }
            }
        }
        assert_eq!(seen.len(), TILING_CELL_ACTION_COUNT);
        // Hinter den Zell-IDs folgen seit S3 (par.4i-h-7) die Chip-IDs 451..466; der Raum endet
        // mit der Abschluss-ID.
        assert_eq!(TILING_CELL_ACTION_ID_BASE + TILING_CELL_ACTION_COUNT, CHIP_KIND_ACTION_ID_BASE);
        assert_eq!(CHIP_CONFIRM_ACTION_ID + 1, crate::net_mcts::NUM_ACTIONS);
        // Die alte Tiling-ID bleibt unveraendert (Masken der Bestandskorpora).
        let old = action_to_id(&serde_json::json!({
            "type": "tiling", "pattern_row": 3, "slot_row": 1, "slot_col": 2, "space_index": 3
        }));
        assert_eq!(old, 274 + 3 * 9 + 3 + 2);
    }

    /// Waechter gegen stille Aktions-ID-Kollisionen (Vorfall 2026-09-12:
    /// `"dome"` hatte keinen Zweig und fiel auf 405, die ID von
    /// `dome_stack_peek`): die Menge der Aktionstypen, die die Engine
    /// ERZEUGT, muss exakt die Menge der Zweige von `action_to_id` sein --
    /// kein erzeugter Typ ohne Zweig (stille Kollision) und kein Zweig ohne
    /// Erzeuger (toter Zweig, der beim naechsten Umbau falsch mitgezogen
    /// wird).
    ///
    /// ERZEUGERSTELLEN (gegriffen 2026-09-12 nach `"type"` in serialize.rs,
    /// self_play.rs, execution.rs, referee.rs, game.rs):
    ///
    /// - `self_play.rs:224-276` (`action_to_env_dict`): die sieben
    ///   `Action`-Varianten -- hier ueber echte Beispielaktionen abgedeckt,
    ///   die Vollstaendigkeit haengt an `variant_label` unten (Match ohne
    ///   `_`-Arm: eine neue Variante bricht die KOMPILIERUNG dieses Tests).
    /// - `self_play.rs:1674` / `1699` / `1705` (`tiling_env_actions`) und
    ///   `self_play.rs:2012` / `2020` / `2022` (gewaehlter Tiling-Schritt):
    ///   `tiling`, `use_chips`, `end_tiling` -- private Funktionen, deshalb
    ///   als Literale gefuehrt.
    /// - `self_play.rs:1480` / `1533` (`start_placement_step_with_random_p`):
    ///   `dome` mit `is_start: true`; der Suchpfad daneben
    ///   (`self_play.rs:1560`) schreibt `choose_dome_slot`.
    /// - NICHT hier: `serialize.rs:491-521` / `556-643` und `py.rs:227-340`
    ///   erzeugen das UI-/Log-Schema (`dome_display`, `dome_stack`,
    ///   `dome_rotation`, `dome_stack_choose`, `start_tile_pending`, `place`/
    ///   `chips`/`end`). Das geht an die Oberflaeche bzw. in den Log, nie in
    ///   `action_to_id` (alle Aufrufer reichen `action_to_env_dict`- oder
    ///   Record-Dicts herein). `py.rs:675` (`ai_start_tile_json`) schreibt
    ///   zwar `"type": "dome"`, aber als GUI-Antwort, nicht als Record.
    #[test]
    fn action_to_id_branches_cover_exactly_the_engine_action_types() {
        use crate::moves::{
            Action, DrawFromStackMove, Move, PlaceAction, PlaceDomeTileMove, TakeAction,
            TakeBonusChipMove, TakeSource,
        };
        use serde_json::json;
        use std::collections::BTreeSet;

        /// Kein `_`-Arm: eine neue `Action`-Variante bricht hier die
        /// Kompilierung, statt still ohne Beispielaktion zu bleiben.
        fn variant_label(a: &Action) -> &'static str {
            match a {
                Action::Stone(_) => "Stone",
                Action::ChooseDomeSlot(_) => "ChooseDomeSlot",
                Action::DrawStackPeek => "DrawStackPeek",
                Action::StopDrawStack => "StopDrawStack",
                Action::ChooseDrawStackSlot(_) => "ChooseDrawStackSlot",
                Action::ChooseDomeRotation(_) => "ChooseDomeRotation",
                Action::ChooseMoonTop(_) => "ChooseMoonTop",
                Action::ChooseReturnFirst(_) => "ChooseReturnFirst",
                Action::BonusChip(_) => "BonusChip",
                Action::Pass => "Pass",
            }
        }

        let mut rng = StdRng::seed_from_u64(12);
        let state = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);

        let samples = vec![
            Action::Stone(Move {
                take: TakeAction {
                    source: TakeSource::SmallFactorySun,
                    color: TileColor::Blau,
                    factory_id: None,
                    moon_order: Vec::new(),
                },
                place: PlaceAction { row_index: 0 },
            }),
            Action::ChooseDomeSlot(PlaceDomeTileMove {
                dome_tile_id: 0,
                slot_row: 1,
                slot_col: 2,
                rotation: 0,
            }),
            Action::DrawStackPeek,
            // K2 (2026-11-30).
            Action::StopDrawStack,
            Action::ChooseDrawStackSlot(DrawFromStackMove {
                chosen_id: 0,
                slot_row: 2,
                slot_col: 1,
                rotation: 0,
                return_order: Vec::new(),
            }),
            Action::ChooseDomeRotation(180),
            // Weg A / R3 (2026-09-18).
            Action::ChooseMoonTop(TileColor::Rot),
            Action::ChooseReturnFirst(1),
            Action::BonusChip(TakeBonusChipMove { factory_id: 1 }),
            Action::Pass,
        ];

        let labels: BTreeSet<&'static str> = samples.iter().map(variant_label).collect();
        assert_eq!(
            labels.len(),
            10,
            "jede Action-Variante braucht genau eine Beispielaktion (gefunden: {labels:?})"
        );

        let mut produced: BTreeSet<String> = BTreeSet::new();
        for a in &samples {
            let env = crate::self_play::action_to_env_dict(&state, a);
            let t = env
                .get("type")
                .and_then(|x| x.as_str())
                .expect("action_to_env_dict schreibt immer ein type-Feld")
                .to_string();
            produced.insert(t);
        }
        // Tiling-Records und Startsetzung (Fundstellen siehe Doc-Kommentar).
        for t in ["tiling", "use_chips", "end_tiling", "dome"] {
            produced.insert(t.to_string());
        }

        let known: BTreeSet<String> =
            KNOWN_ACTION_TYPES.iter().map(|s| (*s).to_string()).collect();
        assert_eq!(
            produced, known,
            "Erzeuger und action_to_id-Zweige sind auseinandergelaufen (links erzeugt, rechts \
             bekannt): ein erzeugter Typ ohne Zweig kollidiert still auf einer fremden ID, ein \
             Zweig ohne Erzeuger ist tot"
        );

        // Zweite Haelfte: jeder bekannte Typ liefert auch wirklich eine ID im
        // Kopfbereich und NICHT den Unbekannt-Sentinel (fiele ein Zweig einem
        // Tippfehler zum Opfer, stuende er zwar in der Liste, liefe aber in
        // den Rueckfall -- der im Test-Build panict, siehe unten).
        let sample_dict = |t: &str| -> Value {
            json!({
                "type": t,
                "color": "blau",
                "row": 0,
                "factory_index": 0,
                "pattern_row": 0,
                "display_index": 0,
                "pending_index": 0,
                "slot_row": 0,
                "slot_col": 0,
                "rotation": 0,
                "is_start": true,
                // Weg A / R3: Parameter der beiden neuen Familien.
                "draw_index": 0,
            })
        };
        for t in KNOWN_ACTION_TYPES {
            let id = action_to_id(&sample_dict(t));
            assert!(
                id < crate::net_mcts::NUM_ACTIONS,
                "{t}: ID {id} liegt ausserhalb des Policy-Kopfs"
            );
            assert_ne!(id, UNKNOWN_ACTION_ID, "{t}: faellt auf den Unbekannt-Sentinel");
        }

        // `dome` und `choose_dome_slot` sind dieselbe Entscheidung und MUESSEN
        // deshalb dieselbe ID liefern (der Vorfall vom 2026-09-12 war genau
        // die fehlende Gleichheit).
        for d in 0..3i64 {
            for r in 0..3i64 {
                for c in 0..3i64 {
                    let a = json!({
                        "type": "dome", "is_start": true,
                        "display_index": d, "slot_row": r, "slot_col": c, "rotation": 90,
                    });
                    let b = json!({
                        "type": "choose_dome_slot",
                        "display_index": d, "slot_row": r, "slot_col": c,
                    });
                    assert_eq!(action_to_id(&a), action_to_id(&b), "d={d} r={r} c={c}");
                }
            }
        }
    }

    /// Der Rueckfall ist im Test-Build ein harter Fehler -- das ist der
    /// eigentliche Waechter. (Im Release warnt er einmalig und liefert
    /// `UNKNOWN_ACTION_ID`, damit eine laufende Partie nicht stirbt; dieser
    /// Zweig ist per `#[cfg]` hier nicht erreichbar.)
    #[test]
    #[should_panic(expected = "hat keinen Zweig")]
    fn action_to_id_panics_on_unknown_action_type_in_test_build() {
        use serde_json::json;
        let _ = action_to_id(&json!({ "type": "voellig_unbekannter_typ" }));
    }

    // ── Task #11 Phase 2, M3.5: `features_for_layout`-Dispatch (ONNX-frei) ──
    //
    // `features_for_net` selbst braucht ein geladenes `Net` (also eine ONNX-
    // Datei) und ist deshalb nicht ohne Fixture testbar -- die eigentliche
    // Entscheidungslogik ist aber in `features_for_layout` ausgelagert, die
    // NUR ein `InputLayout` (keine ONNX-Datei) braucht. Reale Zustände via
    // `random_drafting_states` (bereits oben definiert), keine Fixture nötig.

    /// Dispatch-Tabelle (zusammengelegt aus
    /// features_for_layout_flat_matches_state_to_features_direct und
    /// features_for_layout_planes_plus_flat_matches_state_to_features_2d_direct):
    /// je Zustand liefert `features_for_layout` fuer Flat(INPUT_SIZE) exakt
    /// `state_to_features_direct` und fuer PlanesPlusFlat exakt
    /// `state_to_features_2d_direct`.
    #[test]
    fn features_for_layout_dispatch_matches_the_direct_builders() {
        let layout = crate::net::InputLayout::PlanesPlusFlat {
            c: NUM_PLANES_CHANNELS,
            h: 6,
            w: 6,
            flat: INPUT_SIZE,
        };
        for seed in 0..3u64 {
            for (i, s) in random_drafting_states(seed, 15).into_iter().enumerate() {
                let via_dispatch =
                    features_for_layout(crate::net::InputLayout::Flat(INPUT_SIZE), &s);
                let direct = state_to_features_direct(&s);
                assert_eq!(
                    via_dispatch, direct,
                    "seed={seed} step={i}: Flat-Dispatch weicht von state_to_features_direct ab"
                );

                let via_dispatch = features_for_layout(layout, &s);
                let direct = state_to_features_2d_direct(&s);
                assert_eq!(
                    via_dispatch.len(),
                    NUM_PLANES_CHANNELS * 6 * 6 + INPUT_SIZE,
                    "seed={seed} step={i}: falsche Puffer-Laenge"
                );
                assert_eq!(
                    via_dispatch, direct,
                    "seed={seed} step={i}: PlanesPlusFlat-Dispatch weicht von \
                     state_to_features_2d_direct ab"
                );
            }
        }
    }

    // ── E4: Angebots-Bedarfs-Block hinter dem Basisvektor (supply_demand.rs) ──
    //
    // Die Entscheidung faellt an der MODELL-Breite. Geprueft wird beides: ein
    // 888er-Modell sieht exakt den Bestandspuffer (der Test darueber
    // deckt Flat(INPUT_SIZE) und PlanesPlusFlat{flat: INPUT_SIZE} ab), ein
    // 936er-Modell sieht Bestandspuffer plus Block, und der Block ist Wert fuer
    // Wert der Export, den der Python-Zwilling aus dem Wheel holt.

    #[test]
    fn features_for_layout_appends_supply_demand_only_for_e4_width() {
        use crate::supply_demand::{
            supply_demand_values_direct, supply_demand_values_from_json, SUPPLY_DEMAND_INPUT_SIZE,
            SUPPLY_DEMAND_VALUES,
        };
        let e4_flat = crate::net::InputLayout::Flat(SUPPLY_DEMAND_INPUT_SIZE);
        let e4_2d = crate::net::InputLayout::PlanesPlusFlat {
            c: NUM_PLANES_CHANNELS,
            h: 6,
            w: 6,
            flat: SUPPLY_DEMAND_INPUT_SIZE,
        };
        // Altbreiten aus der Leiter: der Block darf fuer sie nie entstehen.
        let legacy_widths = [LEN_BEFORE_SIGHT_APPENDIX, LEN_BEFORE_ORDERED_DESIGNS, INPUT_SIZE];
        for seed in 0..3u64 {
            for (i, s) in random_drafting_states(seed, 20).into_iter().enumerate() {
                let ctx = format!("seed={seed} step={i}");
                let base = state_to_features_direct(&s);
                let block = supply_demand_values_direct(&s);
                assert_eq!(block.len(), SUPPLY_DEMAND_VALUES, "{ctx}: Blocklaenge");

                let flat = features_for_layout(e4_flat, &s);
                assert_eq!(flat.len(), SUPPLY_DEMAND_INPUT_SIZE, "{ctx}: Flat-E4-Laenge");
                assert_eq!(&flat[..INPUT_SIZE], base.as_slice(), "{ctx}: Basisvektor veraendert");
                assert_eq!(&flat[INPUT_SIZE..], block.as_slice(), "{ctx}: Block an falscher Stelle");

                let two_d = features_for_layout(e4_2d, &s);
                let planes = state_to_planes_direct(&s);
                assert_eq!(two_d.len(), NUM_PLANES_VALUES + SUPPLY_DEMAND_INPUT_SIZE, "{ctx}: 2D-E4-Laenge");
                assert_eq!(&two_d[..NUM_PLANES_VALUES], planes.as_slice(), "{ctx}: Planes veraendert");
                assert_eq!(
                    &two_d[NUM_PLANES_VALUES..NUM_PLANES_VALUES + INPUT_SIZE],
                    base.as_slice(),
                    "{ctx}: Flachteil vor dem Block veraendert"
                );
                assert_eq!(&two_d[NUM_PLANES_VALUES + INPUT_SIZE..], block.as_slice(), "{ctx}: 2D-Block");

                // Der Schnitt, den `net.rs::build_inputs` fuer ein 936er-2D-Modell macht.
                let (_, flat_part) = crate::net::split_planes_flat_batch_src(
                    &[two_d.as_slice()],
                    NUM_PLANES_VALUES,
                    NUM_PLANES_VALUES,
                    SUPPLY_DEMAND_INPUT_SIZE,
                );
                assert_eq!(&flat_part[INPUT_SIZE..], block.as_slice(), "{ctx}: Netz-Schnitt verfehlt den Block");

                // Trainingspfad: der Export, den der Python-Zwilling anhaengt.
                let via_json = supply_demand_values_from_json(&state_to_json(&s, true));
                assert_eq!(via_json, block, "{ctx}: Export weicht vom Suchpfad ab");

                for w in legacy_widths {
                    assert_eq!(
                        features_for_layout(crate::net::InputLayout::Flat(w), &s),
                        base,
                        "{ctx}: Altbreite {w} bekommt nicht mehr den Bestandspuffer"
                    );
                }
            }
        }
    }

    /// Ast C (`chip_memory.rs`, PREREG_entity_search_generations.md par.4m),
    /// "Knopf aus = bitgleich": jede bisherige Flach-Breite (888, 936, 1187,
    /// 1235, flach und 2D) bekommt Wert fuer Wert den Puffer, den der Bauer
    /// VOR Ast C gebaut hat (hier unabhaengig von `flat_blocks` aus den
    /// Einzelbloecken zusammengesetzt). Und jede Chip-Breite W + 30 bekommt
    /// genau den Puffer von W plus den Chip-Block ganz hinten.
    #[test]
    fn flat_blocks_without_chip_memory_or_margin_booked_are_unchanged() {
        use crate::chip_memory::{chip_memory_values_direct, CHIP_MEMORY_VALUES};
        use crate::pending_stage::{
            pending_stage_values, EnvStage, PENDING_STAGE_ONLY_INPUT_SIZE,
            PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE,
        };
        use crate::supply_demand::{supply_demand_values_direct, SUPPLY_DEMAND_INPUT_SIZE};
        // (Breite, E4, Zwischenstufen-Block) laut Breitentabelle in pending_stage.rs.
        let old_widths = [
            (INPUT_SIZE, false, false),
            (SUPPLY_DEMAND_INPUT_SIZE, true, false),
            (PENDING_STAGE_ONLY_INPUT_SIZE, false, true),
            (PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE, true, true),
        ];
        let mut checked = 0usize;
        for seed in 0..3u64 {
            for (i, s) in random_drafting_states(seed, 25).into_iter().enumerate() {
                let ctx = format!("seed={seed} step={i}");
                let chips = chip_memory_values_direct(&s);
                assert_eq!(chips.len(), CHIP_MEMORY_VALUES, "{ctx}: Chip-Blocklaenge");
                for (w, sd, ps) in old_widths {
                    let mut tail = Vec::new();
                    if sd {
                        tail.extend(supply_demand_values_direct(&s));
                    }
                    if ps {
                        tail.extend(pending_stage_values(&s, EnvStage::from_state(&s)));
                    }
                    let mut want_flat = state_to_features_direct(&s);
                    want_flat.extend(tail.iter().copied());
                    let mut want_2d = state_to_features_2d_direct(&s);
                    want_2d.extend(tail.iter().copied());
                    let flat = crate::net::InputLayout::Flat(w);
                    let two_d = crate::net::InputLayout::PlanesPlusFlat { c: NUM_PLANES_CHANNELS, h: 6, w: 6, flat: w };
                    let got_flat = features_for_layout(flat, &s);
                    let got_2d = features_for_layout(two_d, &s);
                    assert_eq!(got_flat, want_flat, "{ctx}: Breite {w} flach nicht mehr bitgleich");
                    assert_eq!(got_2d, want_2d, "{ctx}: Breite {w} 2D nicht mehr bitgleich");
                    assert_eq!(got_flat.len(), w, "{ctx}: Breite {w} flach");

                    // Chip-Breite: derselbe Puffer plus Chip-Block ganz hinten.
                    let wc = w + CHIP_MEMORY_VALUES;
                    let mut want_flat_c = want_flat.clone();
                    want_flat_c.extend(chips.iter().copied());
                    let mut want_2d_c = want_2d.clone();
                    want_2d_c.extend(chips.iter().copied());
                    let flat_c = crate::net::InputLayout::Flat(wc);
                    let two_d_c = crate::net::InputLayout::PlanesPlusFlat { c: NUM_PLANES_CHANNELS, h: 6, w: 6, flat: wc };
                    assert_eq!(features_for_layout(flat_c, &s), want_flat_c, "{ctx}: Chip-Breite {wc} flach");
                    assert_eq!(features_for_layout(two_d_c, &s), want_2d_c, "{ctx}: Chip-Breite {wc} 2D");
                    checked += 1;
                }
            }
        }
        assert!(checked > 100, "zu wenige Faelle: {checked}");

        // Zusammengelegt aus flat_blocks_without_margin_booked_are_unchanged.
        // Offene Rundenabrechnung (`margin_booked.rs`, par.6c), "ohne Block
        // bitgleich": jede Bestandsbreite (Basis, E4, Zwischenstufe, Chip-
        // Gedaechtnis, flach und 2D) bekommt denselben Puffer wie vor dem Einbau
        // (die Bestandsbreiten zaehlen hier dieselben Bloecke wie bisher; ihr
        // Inhalt ist durch den Teil oben festgenagelt), und jede Buchungs-Breite
        // W + 2 bekommt genau den Puffer von W plus die zwei Werte ganz hinten.
        {
            use crate::margin_booked::{margin_booked_values_direct, MARGIN_BOOKED_VALUES};
            let widths = [888usize, 936, 1187, 1235, 918, 966, 1217, 1265];
            let mut checked = 0usize;
            for seed in 0..3u64 {
                for (i, s) in random_drafting_states(seed, 25).into_iter().enumerate() {
                    let ctx = format!("seed={seed} step={i}");
                    let booked = margin_booked_values_direct(&s);
                    assert_eq!(booked.len(), MARGIN_BOOKED_VALUES, "{ctx}");
                    for w in widths {
                        let flat = crate::net::InputLayout::Flat(w);
                        let two_d = crate::net::InputLayout::PlanesPlusFlat { c: NUM_PLANES_CHANNELS, h: 6, w: 6, flat: w };
                        let base_flat = features_for_layout(flat, &s);
                        let base_2d = features_for_layout(two_d, &s);
                        assert_eq!(base_flat.len(), w, "{ctx}: Breite {w}");
                        let wb = w + MARGIN_BOOKED_VALUES;
                        let mut want_flat = base_flat.clone();
                        want_flat.extend(booked.iter().copied());
                        let mut want_2d = base_2d.clone();
                        want_2d.extend(booked.iter().copied());
                        let flat_b = crate::net::InputLayout::Flat(wb);
                        let two_d_b = crate::net::InputLayout::PlanesPlusFlat { c: NUM_PLANES_CHANNELS, h: 6, w: 6, flat: wb };
                        assert_eq!(features_for_layout(flat_b, &s), want_flat, "{ctx}: Buchungs-Breite {wb} flach");
                        assert_eq!(features_for_layout(two_d_b, &s), want_2d, "{ctx}: Buchungs-Breite {wb} 2D");
                        checked += 1;
                    }
                }
            }
            assert!(checked > 100, "zu wenige Faelle: {checked}");
        }
    }

    // ── Spezialfeld-Kanaele 77/78 (PREREG_special_tile_yield.md par.4a) ──
    //
    // Es gibt fuer die Planes KEINEN Rust-JSON-Pfad (siehe
    // `state_to_planes_direct`-Doku: der 2D-Zweig entstand direkt, ohne
    // JSON-Vorlaeufer). Die Rolle, die `state_to_features` fuer den
    // Flach-Vektor spielt, uebernimmt hier eine im TEST gebaute
    // JSON-Referenz: sie liest denselben `state_to_json`-Schnappschuss, den
    // auch `neural_net.py::state_to_planes` bekommt, und benutzt dieselben
    // Praedikate (`filled is None`, `type != "SPECIAL"`). Damit prueft der
    // Test genau die Naht, an der Rust und Python auseinanderlaufen koennten.

    fn json_space_is_special(sp: &Value) -> bool {
        sp.get("type").and_then(|x| x.as_str()) == Some("SPECIAL")
    }

    /// "Gefuellt" = das JSON-Feld `filled` ist NICHT null (fehlendes Feld
    /// zaehlt wie null) -- exakt das Praedikat des Python-Zwillings.
    fn json_space_is_filled(sp: &Value) -> bool {
        !sp.get("filled").map(|f| f.is_null()).unwrap_or(true)
    }

    /// Baut die zwei Kanaele (je 36 Werte, Zeile r Spalte w bei `r*6+w`)
    /// AUS DEM SERIALISIERTEN ZUSTAND nach.
    fn special_channels_from_json(v: &Value) -> (Vec<f32>, Vec<f32>) {
        let mut yields = vec![0.0f32; 36];
        let mut distances = vec![0.0f32; 36];
        let curr_pi = v.get("current_player").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
        let grid = v
            .get("players")
            .and_then(|x| x.as_array())
            .and_then(|ps| ps.get(curr_pi))
            .and_then(|p| p.get("dome_grid"))
            .and_then(|g| g.as_array());
        let Some(grid) = grid else { return (yields, distances) };
        for (sr, row) in grid.iter().enumerate().take(3) {
            let Some(row) = row.as_array() else { continue };
            for (sc, slot) in row.iter().enumerate().take(3) {
                let Some(spaces) = slot.get("spaces").and_then(|x| x.as_array()) else { continue };
                let open_others = spaces
                    .iter()
                    .filter(|sp| !json_space_is_special(sp) && !json_space_is_filled(sp))
                    .count();
                for (si, sp) in spaces.iter().enumerate().take(4) {
                    if !json_space_is_special(sp) || json_space_is_filled(sp) {
                        continue;
                    }
                    let r = sr * 2 + si / 2;
                    let w = sc * 2 + si % 2;
                    yields[r * 6 + w] = (r + 1) as f32;
                    distances[r * 6 + w] = open_others as f32;
                }
            }
        }
        (yields, distances)
    }

    /// Schneidet EINEN Kanal aus dem Planes-Puffer heraus.
    fn planes_channel(planes: &[f32], channel: usize) -> &[f32] {
        &planes[channel * 36..(channel + 1) * 36]
    }

    /// Vergleicht die zwei Kanaele des Direktpfads gegen die JSON-Referenz
    /// und meldet zurueck, ob der Zustand die Kanaele ueberhaupt BENUTZT
    /// (mindestens ein Wert != 0) -- der Aufrufer stellt damit sicher, dass
    /// der Test nicht leer-gruen besteht (Nutzer-Regel).
    fn assert_special_channel_parity(state: &crate::state::GameState, ctx: &str) -> bool {
        let planes = state_to_planes_direct(state);
        let (want_yield, want_dist) = special_channels_from_json(&state_to_json(state, true));
        let got_yield = planes_channel(&planes, SPECIAL_YIELD_CHANNEL);
        let got_dist = planes_channel(&planes, SPECIAL_UNLOCK_DISTANCE_CHANNEL);
        assert_eq!(got_yield, want_yield.as_slice(), "{ctx}: Ertrags-Kanal weicht vom JSON-Pfad ab");
        assert_eq!(got_dist, want_dist.as_slice(), "{ctx}: Abstands-Kanal weicht vom JSON-Pfad ab");
        want_yield.iter().any(|&x| x != 0.0)
    }

    #[test]
    fn special_tile_channels_match_json_path_across_random_drafting_games() {
        let mut with_signal = 0usize;
        for seed in 0..8u64 {
            for (i, s) in random_drafting_states(seed, 60).into_iter().enumerate() {
                if assert_special_channel_parity(&s, &format!("seed={seed} step={i}")) {
                    with_signal += 1;
                }
            }
        }
        assert!(
            with_signal > 0,
            "Kein einziger gesammelter Zustand hatte ein offenes Spezialfeld -- der Test \
             haette die neuen Kanaele nie beruehrt (leer gruen). Korpus verbreitern statt \
             die Zusicherung entfernen."
        );

        // Zusammengelegt aus special_tile_channels_match_json_path_in_tiling_phase.
        let states = random_drafting_states(3, 40);
        let mut s = states.last().expect("mind. ein Zustand").clone();
        s.phase = crate::state::Phase::Tiling;
        assert_special_channel_parity(&s, "Tiling-Phase (manuell umgeschaltet)");
    }

    /// Konstruiertes Brett mit allen drei Faellen aus par.4a auf einmal:
    /// offenes Spezialfeld in Rasterzeile 5 (Ertrag 6) mit 2 offenen
    /// Nachbarn (Abstand 2), bereits GEFUELLTES Spezialfeld (beide Kanaele 0,
    /// obwohl ein Nachbar noch offen ist) und ein Slot ganz OHNE Spezialfeld.
    /// Dazu ein offenes Spezialfeld auf dem GEGNERbrett, das nicht
    /// durchschlagen darf (die Kanaele gelten nur fuer den ziehenden Spieler).
    fn constructed_special_tile_state() -> crate::state::GameState {
        use crate::dome::DomeTile;
        let mut rng = StdRng::seed_from_u64(0);
        let mut s = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
        s.current_player = 0;
        for pi in 0..2 {
            for sr in 0..3 {
                for sc in 0..3 {
                    s.players[pi].dome_grid.dome_slots[sr][sc] = None;
                }
            }
        }

        // (A) Slot (2,0), SPECIAL auf Space-Index 2 -> r = 2*2 + 2/2 = 5,
        //     w = 0*2 + 2%2 = 0. Ertrag 6. Von den drei Nicht-SPECIAL-Feldern
        //     ist genau eines gefuellt -> Abstand 2.
        let mut open_special = vec![
            DomeSpace::normal(TileColor::Blau),
            DomeSpace::normal(TileColor::Gelb),
            DomeSpace::special(),
            DomeSpace::normal(TileColor::Rot),
        ];
        open_special[0].placed_color = Some(TileColor::Blau);
        s.players[0].dome_grid.dome_slots[2][0] = Some(DomeTile::new(1, open_special, 3));

        // (B) Slot (0,0), SPECIAL auf Index 0 (r=0, w=0) ist GEFUELLT --
        //     beide Kanaele muessen 0 bleiben, obwohl ein Nachbar offen ist
        //     (ein Fehler in der `filled`-Pruefung ergaebe hier Ertrag 1).
        let mut filled_special = vec![
            DomeSpace::special(),
            DomeSpace::normal(TileColor::Blau),
            DomeSpace::normal(TileColor::Gelb),
            DomeSpace::normal(TileColor::Rot),
        ];
        filled_special[0].is_locked = false;
        filled_special[0].placed_special = true;
        filled_special[1].placed_color = Some(TileColor::Blau);
        filled_special[2].placed_color = Some(TileColor::Gelb);
        s.players[0].dome_grid.dome_slots[0][0] = Some(DomeTile::new(2, filled_special, 3));

        // (C) Slot (0,2) ganz ohne SPECIAL (eine WILD-Platte) -> alles 0.
        //     WILD zaehlt als Nicht-SPECIAL, darf also nie einen Ertrag tragen.
        let no_special = vec![
            DomeSpace::normal(TileColor::Blau),
            DomeSpace::wild(),
            DomeSpace::normal(TileColor::Rot),
            DomeSpace::normal(TileColor::Schwarz),
        ];
        s.players[0].dome_grid.dome_slots[0][2] = Some(DomeTile::new(3, no_special, 0));

        // (D) Gegnerbrett: offenes SPECIAL auf Index 3 von Slot (2,2) ->
        //     Zelle (5,5). Darf in KEINEM der beiden Kanaele auftauchen.
        let enemy_special = vec![
            DomeSpace::normal(TileColor::Blau),
            DomeSpace::normal(TileColor::Gelb),
            DomeSpace::normal(TileColor::Rot),
            DomeSpace::special(),
        ];
        s.players[1].dome_grid.dome_slots[2][2] = Some(DomeTile::new(4, enemy_special, 3));
        s
    }

    #[test]
    fn special_tile_channels_on_constructed_board() {
        let s = constructed_special_tile_state();
        let planes = state_to_planes_direct(&s);
        let yields = planes_channel(&planes, SPECIAL_YIELD_CHANNEL);
        let distances = planes_channel(&planes, SPECIAL_UNLOCK_DISTANCE_CHANNEL);

        // (A): Rasterzeile 5, Spalte 0 -- Ertrag pattern_row+1 = 6, Abstand 2.
        assert_eq!(yields[5 * 6], 6.0, "offenes Spezialfeld in Zeile 5: Ertrag muss 6 sein");
        assert_eq!(distances[5 * 6], 2.0, "zwei offene Nicht-SPECIAL-Nachbarn -> Abstand 2");

        // (B)/(C)/(D) und alle uebrigen Zellen: 0 in BEIDEN Kanaelen.
        for idx in 0..36 {
            if idx == 5 * 6 {
                continue;
            }
            assert_eq!(yields[idx], 0.0, "Zelle {idx}: Ertrag muss 0 sein");
            assert_eq!(distances[idx], 0.0, "Zelle {idx}: Abstand muss 0 sein");
        }

        // Und derselbe Zustand ueber die JSON-Referenz -- Rust-Direktpfad und
        // der Weg, den der Python-Zwilling nimmt, muessen sich decken.
        assert_special_channel_parity(&s, "konstruiertes Brett");

        // Zusammengelegt aus special_tile_distance_zero_is_distinguishable_from_no_special_tile.
        // Gegenprobe zur Disambiguierung aus par.4a: Abstand 0 auf einem ECHTEN
        // Spezialfeld ist von "kein Spezialfeld" unterscheidbar, weil der
        // Ertrag dort > 0 ist. Ohne diese Eigenschaft waere der Abstands-Kanal
        // allein nicht lesbar.
        {
            use crate::dome::DomeTile;
            let mut s = constructed_special_tile_state();
            // Alle drei Nicht-SPECIAL-Felder von Slot (1,1) gefuellt, SPECIAL auf
            // Index 1 -> Zelle r = 1*2 + 0 = 2, w = 1*2 + 1 = 3. Abstand 0,
            // Ertrag 3.
            let mut unlockable = vec![
                DomeSpace::normal(TileColor::Blau),
                DomeSpace::special(),
                DomeSpace::normal(TileColor::Gelb),
                DomeSpace::normal(TileColor::Rot),
            ];
            unlockable[0].placed_color = Some(TileColor::Blau);
            unlockable[2].placed_color = Some(TileColor::Gelb);
            unlockable[3].placed_color = Some(TileColor::Rot);
            s.players[0].dome_grid.dome_slots[1][1] = Some(DomeTile::new(5, unlockable, 3));

            let planes = state_to_planes_direct(&s);
            let yields = planes_channel(&planes, SPECIAL_YIELD_CHANNEL);
            let distances = planes_channel(&planes, SPECIAL_UNLOCK_DISTANCE_CHANNEL);
            let cell = 2 * 6 + 3;
            assert_eq!(distances[cell], 0.0, "alle Nachbarn gefuellt -> Abstand 0");
            assert_eq!(yields[cell], 3.0, "Abstand 0 bleibt am Ertrag > 0 erkennbar");
            assert_special_channel_parity(&s, "freischaltbares Spezialfeld");
        }
    }

    #[test]
    fn features_for_layout_two_input_order_is_planes_then_flat() {
        // Konvention (net.rs::Net::build_inputs / export_onnx.py 2D-Zweig):
        // Planes-Teil ZUERST, Flat-Teil DANACH im selben Puffer.
        let mut rng = StdRng::seed_from_u64(0);
        let s = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
        let layout = crate::net::InputLayout::PlanesPlusFlat {
            c: NUM_PLANES_CHANNELS,
            h: 6,
            w: 6,
            flat: INPUT_SIZE,
        };
        let combined = features_for_layout(layout, &s);
        let planes_part = &combined[..NUM_PLANES_CHANNELS * 6 * 6];
        let flat_part = &combined[NUM_PLANES_CHANNELS * 6 * 6..];
        assert_eq!(planes_part, state_to_planes_direct(&s).as_slice());
        assert_eq!(flat_part, state_to_features_direct(&s).as_slice());
    }

    #[test]
    #[should_panic(expected = "wird von keinem Aufrufer unterstützt")]
    fn features_for_layout_bare_planes_panics() {
        // InputLayout::Planes (Ein-Input-Rang-4, Phase-1-Skelett) hat KEINEN
        // Konsumenten -- ein Treffer hier waere ein Bug im Aufrufer (falsches
        // Modell geladen), harter Panic statt stillem Fallback ist Absicht.
        let mut rng = StdRng::seed_from_u64(0);
        let s = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
        let layout = crate::net::InputLayout::Planes { c: NUM_PLANES_CHANNELS, h: 6, w: 6 };
        let _ = features_for_layout(layout, &s);
    }

    // ── A3 Feature-Golden-Hash (`docs/DESIGN_conventions_as_
    // checks.md`, Abschnitt "A3") ───────────────────────────────────────
    //
    // QUANTISIERT (~1e-6), NICHT bitgenau (`f32::to_bits`): ein rustc-/LLVM-
    // Wechsel oder ein anderes `target-cpu` kann die letzten Bits einer
    // Gleitkomma-Berechnung verschieben, OHNE dass sich die Semantik der
    // Features aendert -- exakt das Muster, an dem die bestehende JSON-
    // Paritaets-Probe schon einmal unbegruendet gebellt hat (sie hasht die
    // volle Antwort und brach an drei rein additiven Feldern, siehe Design-
    // Dokument). Ein bitgenauer Hash wuerde bei jedem Toolchain-Wechsel rot
    // werden und dadurch abgeschaltet/ignoriert -- Runden auf ~1e-6 vor dem
    // Hashen toleriert genau dieses Rauschen, waehrend eine ECHTE Aenderung
    // eines Feature-Werts (die Groessenordnungen ueber 1e-6 liegt) weiterhin
    // auffliegt. Ein Toolchain-Wechsel ist damit ein legitimes Neu-Basislegen
    // (Fixture neu erzeugen + `rustc --version` im Kopf aktualisieren), kein
    // Vertragsbruch.

    /// Skaliert auf ~1e-6 und rundet auf eine ganze Zahl -- vermeidet Float-
    /// Repraesentationsfallen im Hash-Eingabestrom (z.B. `-0.0` vs `0.0`,
    /// plattformabhaengige `to_string`-Rundung).
    fn quantize_for_hash(v: &[f32]) -> Vec<i64> {
        v.iter().map(|&x| (f64::from(x) * 1_000_000.0).round() as i64).collect()
    }

    /// Fester Zustands-Korpus fuer den A3-Golden-Hash -- WIEDERVERWENDET
    /// `random_drafting_states` (oben, s. dortige Doku) mit eigenen, hier
    /// fest deklarierten Seeds statt neuer Zustandserzeugung. Deckt frisches
    /// Drafting UND (je Seed der letzte gesammelte Schritt, Phase manuell
    /// umgeschaltet wie in `direct_matches_json_path_across_random_drafting_games`) die
    /// Tiling-Feature-Verzweigung ab.
    fn a3_golden_hash_corpus() -> Vec<(String, crate::state::GameState)> {
        let mut out = Vec::new();
        for seed in 0..5u64 {
            let states = random_drafting_states(seed, 25);
            for (i, s) in states.iter().enumerate() {
                out.push((format!("seed{seed}_step{i}"), s.clone()));
            }
            if let Some(last) = states.last() {
                let mut tiling = last.clone();
                tiling.phase = crate::state::Phase::Tiling;
                out.push((format!("seed{seed}_tiling"), tiling));
            }
        }
        out
    }

    /// `state_to_features_direct` UND `state_to_planes_direct` ZUSAMMEN in
    /// EINEN Hash (Auftrag: "je Zustand ... in einen Hash geben") -- ein
    /// gemeinsamer Hash deckt beide Pfade ab, ohne die Fixture-Zeilenzahl zu
    /// verdoppeln.
    fn hash_state_features(state: &crate::state::GameState) -> u64 {
        let flat = quantize_for_hash(&state_to_features_direct(state));
        let planes = quantize_for_hash(&state_to_planes_direct(state));
        let mut buf = String::new();
        for v in flat.iter().chain(planes.iter()) {
            buf.push_str(&v.to_string());
            buf.push(',');
        }
        crate::fnv1a_64(&buf)
    }

    /// Parst die Fixture-Datei: Kommentarzeilen (`#`) und Leerzeilen
    /// ignoriert, sonst je Zeile `<label>\t<hash_hex>`.
    fn parse_hash_fixture(text: &str) -> std::collections::HashMap<String, u64> {
        text.lines()
            .map(str::trim_end)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(|l| {
                let (label, hash_hex) = l
                    .split_once('\t')
                    .unwrap_or_else(|| panic!("Fixture-Zeile ohne Tab-Trenner: {l:?}"));
                let hash = u64::from_str_radix(hash_hex, 16)
                    .unwrap_or_else(|e| panic!("Fixture-Zeile {l:?}: ungueltiger Hash: {e}"));
                (label.to_string(), hash)
            })
            .collect()
    }

    /// **Pflicht-Golden-Test.** Bricht, wenn sich `state_to_features_direct`
    /// ODER `state_to_planes_direct` fuer irgendeinen Zustand des festen
    /// Korpus um mehr als ~1e-6 veraendert. Gegenprobe-Pflicht (Design-
    /// Dokument, Abschnitt "A3"): eine Feature-Zeile testweise aendern MUSS
    /// diesen Test rot machen -- ein Waechter, von dem niemand gesehen hat,
    /// dass er fehlschlagen kann, ist wertlos.
    /// Regenerator fuer die Fixture -- OPT-IN ueber
    /// `MOSAIC_UPDATE_FEATURE_FIXTURE=1`. Bis 2026-08-25 musste die Datei von
    /// Hand nachgezogen werden, was bei einer GEWOLLTEN Feature-Aenderung die
    /// Versuchung erzeugt, den Waechter stattdessen zu entschaerfen.
    /// Schreibt NUR bei gesetzter Variable; im Normalfall passiert nichts.
    fn maybe_update_fixture(pfad: &std::path::Path, zeilen: &[(String, u64)]) -> bool {
        if std::env::var("MOSAIC_UPDATE_FEATURE_FIXTURE").as_deref() != Ok("1") {
            return false;
        }
        let alt = std::fs::read_to_string(pfad).unwrap_or_default();
        let mut kopf: Vec<String> = alt
            .lines()
            .take_while(|z| z.starts_with('#'))
            .map(|z| z.to_string())
            .collect();
        for z in kopf.iter_mut() {
            if z.starts_with("# INPUT_SIZE=") {
                *z = format!("# INPUT_SIZE={INPUT_SIZE}");
            } else if z.starts_with("# NUM_PLANES_CHANNELS=") {
                *z = format!("# NUM_PLANES_CHANNELS={NUM_PLANES_CHANNELS}");
            }
        }
        let mut out = kopf.join("\n");
        out.push('\n');
        for (label, hash) in zeilen {
            out.push_str(&format!("{label}\t{hash:016x}\n"));
        }
        std::fs::write(pfad, out).expect("Fixture schreiben");
        true
    }

    #[test]
    fn feature_golden_hash_matches_fixture() {
        let fixture = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/feature_contract_v1.txt"
        ));
        let expected = parse_hash_fixture(fixture);
        let corpus = a3_golden_hash_corpus();
        let pfad = std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/feature_contract_v1.txt"
        ));
        let neu: Vec<(String, u64)> = corpus
            .iter()
            .map(|(l, st)| (l.clone(), hash_state_features(st)))
            .collect();
        if maybe_update_fixture(pfad, &neu) {
            eprintln!("Fixture neu geschrieben ({} Zeilen) -- Kopf-Begruendung von Hand ergaenzen.", neu.len());
            return;
        }
        assert_eq!(
            corpus.len(),
            expected.len(),
            "A3-Korpusgroesse ({}) != Fixture-Zeilenzahl ({}) -- Fixture regenerieren",
            corpus.len(),
            expected.len()
        );
        for (label, state) in &corpus {
            let got = hash_state_features(state);
            let want = *expected
                .get(label)
                .unwrap_or_else(|| panic!("A3-Fixture hat keine Zeile fuer '{label}'"));
            assert_eq!(
                got, want,
                "A3 Feature-Golden-Hash weicht ab bei {label} (got={got:016x} want={want:016x}): \
                 state_to_features_direct/state_to_planes_direct haben sich um mehr als ~1e-6 \
                 veraendert -- KEIN reiner Toolchain-Rauscheffekt (der waere durch die Rundung \
                 abgefangen). Bei einem gewollten Toolchain-Wechsel: Fixture neu erzeugen und \
                 `rustc --version` im Fixture-Kopf aktualisieren."
            );
        }
    }

    // == S4-Eingangsvariante ohne Loeser-Werte ================================

    /// Stellen der entfernten Werte im Bestandsvektor: `estimated_score` je
    /// Spieler (Spielerblock beginnt bei 88, Offset 1, Block 52 lang) und die
    /// 90 Werte der Tiling-Projektion ab 794.
    fn solver_value_indices() -> Vec<usize> {
        // Eine Liste (`SOLVER_INPUT_INDICES`); die Rechnung aus den Abschnittsgrenzen bleibt
        // als Gegenprobe der Konstanten.
        let mut idx = vec![89usize, 88 + 52 + 1];
        idx.extend(LEN_BEFORE_TILING_PROJECTION..LEN_BEFORE_ORDERED_DESIGNS);
        assert_eq!(idx, SOLVER_INPUT_INDICES.to_vec(), "Liste der Loeser-Stellen");
        idx
    }

    fn remove_solver_values(full: &[f32]) -> Vec<f32> {
        let idx = solver_value_indices();
        full.iter().enumerate().filter(|(i, _)| !idx.contains(i)).map(|(_, x)| *x).collect()
    }

    /// Breite, Reihenfolge und Inhalt: die Variante ist der Bestandsvektor
    /// minus genau die 92 Loeser-Werte, in beiden Pfaden, Wert fuer Wert gleich.
    #[test]
    fn solver_free_vector_is_legacy_minus_the_solver_values() {
        assert_eq!(SOLVER_INPUT_VALUES, 92);
        assert_eq!(INPUT_SIZE_NO_SOLVER, 796);
        let mut checked = 0;
        for seed in 0..4u64 {
            for (i, s) in random_drafting_states(seed, 40).into_iter().enumerate() {
                let ctx = format!("seed={seed} step={i}");
                let full = state_to_features_direct(&s);
                let free = state_to_features_direct_no_solver(&s);
                assert_eq!(free.len(), INPUT_SIZE_NO_SOLVER, "{ctx}: Laenge");
                assert_eq!(free, remove_solver_values(&full), "{ctx}: Rest weicht ab");
                // Die entfernten Stellen sind wirklich die Loeser-Werte.
                for (k, pi) in [s.current_player, 1 - s.current_player].into_iter().enumerate() {
                    let want = (solve_round_final_score(&s, pi) - s.players[pi].score) as f32 / 100.0;
                    assert_eq!(full[89 + 52 * k], want, "{ctx}: estimated_score Spieler {k}");
                    assert_eq!(full[88 + 52 * k], s.players[pi].score as f32 / 100.0, "{ctx}: Punktestand {k}");
                }
                let via_json = state_to_features_no_solver(&state_to_json(&s, true));
                assert_eq!(via_json, free, "{ctx}: JSON-Pfad weicht vom Direktpfad ab");
                checked += 1;
            }
        }
        assert!(checked > 50, "zu wenige Zustaende: {checked}");

        // Zusammengelegt aus features_for_layout_solver_free_widths_match_legacy_minus_solver_values.
        // Dispatch ueber die Modell-Breite: Variante plus alle Bloecke hinten
        // (E4, Chip-Gedaechtnis, Rundenabrechnung) = Bestandspuffer an derselben
        // Layout-Breite minus die 92 Werte; flach und 2D.
        {
            use crate::supply_demand::SUPPLY_DEMAND_INPUT_SIZE;
            for seed in 0..3u64 {
                for (i, s) in random_drafting_states(seed, 25).into_iter().enumerate() {
                    for base in [
                        INPUT_SIZE,
                        SUPPLY_DEMAND_INPUT_SIZE,
                        crate::pending_stage::PENDING_STAGE_ONLY_INPUT_SIZE,
                        crate::pending_stage::PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE,
                    ] {
                        for extra in [0usize, 30, 2, 32] {
                            let legacy_w = base + extra;
                            let free_w = solver_free_width_of(legacy_w);
                            let ctx = format!("seed={seed} step={i} legacy={legacy_w} free={free_w}");
                            let full = features_for_layout(crate::net::InputLayout::Flat(legacy_w), &s);
                            let free = features_for_layout(crate::net::InputLayout::Flat(free_w), &s);
                            assert_eq!(free.len(), free_w, "{ctx}: flache Laenge");
                            assert_eq!(free, remove_solver_values(&full), "{ctx}: flach");
                            let two_full = features_for_layout(
                                crate::net::InputLayout::PlanesPlusFlat { c: NUM_PLANES_CHANNELS, h: 6, w: 6, flat: legacy_w },
                                &s,
                            );
                            let two_free = features_for_layout(
                                crate::net::InputLayout::PlanesPlusFlat { c: NUM_PLANES_CHANNELS, h: 6, w: 6, flat: free_w },
                                &s,
                            );
                            assert_eq!(&two_free[..NUM_PLANES_VALUES], &two_full[..NUM_PLANES_VALUES], "{ctx}: Planes");
                            assert_eq!(
                                &two_free[NUM_PLANES_VALUES..],
                                remove_solver_values(&two_full[NUM_PLANES_VALUES..]).as_slice(),
                                "{ctx}: 2D-Flachteil"
                            );
                        }
                    }
                }
            }
        }
    }

    /// Die Variante ruft den Loeser nicht: der thread-lokale Zaehler der
    /// Loeser-Zwischenspeicher bleibt leer (Stats an, Cache aus, Zaehler 0).
    #[test]
    fn solver_free_build_makes_no_solver_call() {
        use crate::tiling_solver::{clear_tiling_caches_for_test, plain_stats_summary_for_test, set_cache_override_for_test, set_stats_override_for_test};
        set_stats_override_for_test(Some(true));
        set_cache_override_for_test(Some(true));
        clear_tiling_caches_for_test();
        let states = random_drafting_states(11, 20);
        let _ = state_to_features_direct(states.last().unwrap());
        let (calls_full, _, _) = plain_stats_summary_for_test();
        clear_tiling_caches_for_test();
        let _ = state_to_features_direct_no_solver(states.last().unwrap());
        let (calls_free, _, _) = plain_stats_summary_for_test();
        set_stats_override_for_test(None);
        set_cache_override_for_test(None);
        assert!(calls_full > 0, "Bestand ruft den Loeser nicht? {calls_full}");
        assert_eq!(calls_free, 0, "die Variante darf den Loeser nicht rufen");
    }

    /// Keine Bestandsbreite wird als Variante erkannt, jede Variantenbreite
    /// wird auf genau ihre Bestandsbreite abgebildet.
    #[test]
    fn solver_free_widths_are_disjoint_from_legacy_widths() {
        use crate::pending_stage::{PENDING_STAGE_ONLY_INPUT_SIZE, PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE};
        use crate::supply_demand::SUPPLY_DEMAND_INPUT_SIZE;
        let bases = [
            INPUT_SIZE,
            SUPPLY_DEMAND_INPUT_SIZE,
            PENDING_STAGE_ONLY_INPUT_SIZE,
            PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE,
        ];
        let mut legacy = vec![LEN_BEFORE_SIGHT_APPENDIX, LEN_BEFORE_ORDERED_DESIGNS];
        for b in bases {
            for t in [0, 30] {
                for m in [0, 2] {
                    legacy.push(b + t + m);
                }
            }
        }
        for &w in &legacy {
            assert_eq!(solver_free_legacy_width(w), None, "Bestandsbreite {w} darf keine Variante sein");
        }
        for b in bases {
            for t in [0, 30] {
                for m in [0, 2] {
                    let w = b + t + m;
                    let free = solver_free_width_of(w);
                    assert_eq!(solver_free_legacy_width(free), Some(w), "Variantenbreite {free}");
                    assert!(!legacy.contains(&free), "Variantenbreite {free} kollidiert mit einer Bestandsbreite");
                }
            }
        }
    }

}
