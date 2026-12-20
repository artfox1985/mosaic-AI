//! Optionaler Eingangsblock "pending stage" (`PREREG_ppo_entity_training.md`
//! par.8a Punkt 1c): macht die ERSTE Stufe einer zweistufigen Entscheidung im
//! Flachvektor sichtbar.
//!
//! # Warum
//!
//! Zweistufige Entscheidungen (Kuppel aus der Auslage: Platte+Slot, dann
//! Rotation; Stapelplatte: Wahl+Slot, Rueckgabe-Kopf, Rotation; Mondreihenfolge
//! Stein fuer Stein; Startsetzung in `BatchEnv`: Platte+Slot, dann Rotation)
//! bleiben zweistufig. Der Basisvektor (`features::state_to_features_direct`)
//! liest aber `pending_dome_choice`, `pending_moon_order` und
//! `pending_return_order` nicht (nur `pending_stack_draw`, features.rs:522),
//! und die Startsetzung von `BatchEnv` merkt sich ihre erste Stufe ausserhalb
//! des `GameState` (`batch_env.rs`, `GameSlot::pending_start`). Gemessen
//! (`tools/probes/hidden_stage_probe.py`,
//! `evaluations/artifacts/hidden_stage_probe_20261123.json`): der Netz-Prior
//! der Rotation ist ueber alle ersten Stufen bitgleich. Fuer die suchfreie
//! Entity-Linie wird die erste Stufe deshalb hier sichtbar gemacht.
//!
//! # Additivitaet
//!
//! KEIN Teil des 888er-Basisvertrags (`features::INPUT_SIZE`), keine neuen
//! Planes-Kanaele (`NUM_PLANES_CHANNELS` steht im Vertragshash). Der Block
//! haengt nur an, wenn das MODELL ihn per Flach-Breite verlangt, und zwar an
//! genau zwei Breiten ([`flat_blocks`]):
//!
//! | Flach-Breite | Inhalt |
//! |---|---|
//! | 888 | Basis (Bestand) |
//! | 936 | Basis + Angebots-Bedarfs-Block (E4, `supply_demand.rs`) |
//! | 888 + 902 = 1790 | Basis + dieser Block |
//! | 936 + 902 = 1838 | Basis + E4 + dieser Block |
//!
//! Bis 2026-11-23 war der Block 151 Werte breit (Breiten 1039/1087), danach
//! bis 2026-11-24 516 Werte (Breiten 1404/1452, Stufe "Stapelwahl nach
//! Aufhoeren", Indizes 151-515), danach bis 2026-11-24 880 Werte (Breiten
//! 1768/1816, bekannte gezogene Platten, Indizes 516-879). Mit der
//! Chip-Einzelwahl (Indizes 880-901) sind alle sechs frueheren Breiten KEINE
//! Block-Breiten mehr: ein Modell mit 1039, 1087, 1404, 1452, 1768 oder 1816
//! wird von `BatchEnv::new` als nicht lieferbar abgewiesen (laut statt still
//! falsch). Einziges betroffenes Netz war jeweils
//! `models/alphazero_entity-g1-pv.pth` (neu verbreitert; die 1768er Fassung
//! liegt als `models/alphazero_entity-g1-pv_w1768.pth`).
//!
//! Jedes Bestandsmodell (888, 936) bekommt Wert fuer Wert denselben Puffer wie
//! vorher; der Block wird fuer es nicht einmal gerechnet. Weil 1790 >= 936 ist,
//! nimmt `supply_demand::supply_demand_wanted` die Breite 1790 ausdruecklich
//! aus (sonst bekaeme ein Basis+Block-Modell den E4-Block an die Stelle dieses
//! Blocks).
//!
//! # Layout (feste Breite [`PENDING_STAGE_VALUES`] = 902)
//!
//! | Index | Inhalt |
//! |---|---|
//! | 0 | Flag: Startsetzung, Rotation offen (nur `BatchEnv`, `pending_start`) |
//! | 1 | Flag: Kuppel aus der Auslage, Rotation offen (`pending_dome_choice` FromDisplay) |
//! | 2 | Flag: Stapelplatte, Rotation offen (`pending_dome_choice` FromDrawStack) |
//! | 3 | Flag: Stapelplatte, Rueckgabe-Kopf offen (`pending_return_order`) |
//! | 4 | Flag: Mondreihenfolge offen (`pending_moon_order`) |
//! | 5-32 | gewaehlte Platte (Flags 0-3): Farbmuster der 4 Felder in Grundausrichtung (Reihenfolge von `DomeTile::spaces`: oben-links, oben-rechts, unten-links, unten-rechts), je Feld 7er-One-Hot: 5 Farben (`TileColor::NORMAL`), Wild, Spezial |
//! | 33-41 | gewaehlter Slot (Flags 0-3), 3x3-One-Hot, Index `slot_row * 3 + slot_col` |
//! | 42-125 | Restplatten (Flags 2/3): die ersten 3 Eintraege der Liste, je 28 Werte Farbmuster wie oben. Flag 3: `rest_in_draw_order` (Bezugsrahmen der IDs 411..413); Flag 2: die schon entschiedene `return_order` (Index 0 = gewaehlter Kopf) |
//! | 126 | Laenge dieser Liste / 18 (`dome::NUM_DOME_TILE_DESIGNS`) |
//! | 127-130 | Mond (Flag 4): Fabrik, One-Hot ueber `factory_id` 1..4 |
//! | 131-135 | Mond: noch nicht zugeordnete Reststeine je Farbe / 4 (`TILES_PER_SMALL_FACTORY`) |
//! | 136-150 | Mond: bereits gewaehlte Steine, oberster zuerst, bis 3 Positionen x 5-Farben-One-Hot |
//! | 151 | Flag: Stapelwahl nach Aufhoeren (nur `BatchEnv`, `GameSlot::stack_stopped`) |
//! | 152-515 | gezogene Stapelplatten (Flag 151): bis 13 Platten x 28 Werte Farbmuster wie oben, in der Reihenfolge von `pending_index` (nach `tile_id` sortiert, dedupliziert; `batch_env.rs::draw_stack_pending_index`), Position k = Platte mit `pending_index` k |
//! | 516-879 | BEKANNTE gezogene Stapelplatten VOR "stop" (nur `BatchEnv`, `GameSlot::known_drawn_mask`): bis 13 Platten x 28 Werte Farbmuster wie oben, NUR die bekannten, aufsteigend nach `tile_id` (Position k = k-t kleinste bekannte `tile_id`) |
//! | 880 | Flag: Chip-Zwischenstufe nach der Reihenwahl (nur `BatchEnv`, `GameSlot::pending_chips`) |
//! | 881-886 | Zielreihe der Chip-Stufe, One-Hot ueber die 6 Musterreihen |
//! | 887-901 | in der Chip-Stufe schon gewaehlte Chips, Zaehler je Chip-Art / 2 (`features::bonus_chip_kind_from_sig`, 15 Arten; der Vorrat hat jede Art hoechstens zweimal) |
//!
//! Ausserhalb einer offenen Zwischenstufe sind alle 902 Werte 0.
//!
//! # Chip-Zwischenstufe (Indizes 880-901)
//!
//! `BatchEnv` laesst die Policy die Chips einer Chip-Vollendung einzeln waehlen
//! (`batch_env.rs` Modulkopf, Abschnitt "Chip-Vollendung in Stufen"); die
//! Zielreihe und die bisherige Auswahl stehen nicht im `GameState` und werden
//! hier sichtbar gemacht. Die Resthand selbst steht im Basisvektor. Sicht:
//! nur die eigene Auswahl des Entscheiders. Im Suchpfad immer 0.
//!
//! # Stufe "Stapelwahl nach Aufhoeren" (Indizes 151-515)
//!
//! Die Engine legt "aufhoeren zu ziehen" und "Platte+Slot waehlen" in EINE
//! Aktion (`ChooseDrawStackSlot`). `BatchEnv` trennt sie in zwei Stufen: im
//! Zieh-Zustand sind nur `DrawStackPeek` und "stop"
//! (`features::DRAW_STACK_STOP_ACTION_ID`) legal, danach nur die
//! Stapel-Slot-IDs. Erst NACH "stop" sind die Vorderseiten aufgedeckt
//! (docs/engine_manual.md Abschnitt 4A: "When you stop drawing, the fronts are
//! turned up"); VORHER kennt der Spieler nur die Rueckseiten (Typ Wild/Spezial,
//! im Basisvektor als Zaehler, features.rs `sight_values_from_state`). Darum
//! schreibt der Block die Vorderseiten AUSSCHLIESSLICH bei gesetztem
//! `stack_choice_after_stop`; im Zieh-Zustand waeren sie ein Informationsleck
//! fuer die Entscheidung "weiterziehen". Dasselbe Leck sass im Basisvektor
//! (Kuppelstapel-Maske, `features::DOME_POOL_MASK_OFFSET`); `BatchEnv`
//! verdeckt es vor "stop" (`batch_env.rs::hide_drawn_plate_identities`), der
//! Suchpfad nicht.
//!
//! # Bekannte gezogene Platten vor "stop" (Indizes 516-879)
//!
//! Ausnahme von "vor stop nur Rueckseiten": zieht der Spieler eine Platte aus
//! seinem EIGENEN Rueckgabeblock (`GameState::dome_pool_known_blocks`, Block
//! mit `returner` = Ziehender, unbekanntes Praefix leer), kennt er sie genau,
//! denn er hat die Reihenfolge selbst gewaehlt. `BatchEnv` stellt das VOR dem
//! Ziehen fest (`batch_env.rs`, `GameSlot::apply_choice`) und reicht die Menge
//! als Bitmaske ueber `tile_id` herein ([`EnvStage::known_drawn_mask`]). Aus
//! einem FREMDEN Block kennt der Ziehende nur die Menge, nicht die Reihenfolge
//! (docs/engine_manual.md Abschnitt 4A, Rueckgabe-Reihenfolge verdeckt); diese
//! Platten bleiben verdeckt.
//!
//! Warum EIGENE Plaetze und nicht ein Bekannt-Flag an den 13 Plaetzen in
//! `pending_index`-Reihenfolge: `pending_index` ist der Rang unter ALLEN
//! gezogenen `tile_id`s. Stuende eine bekannte Platte an ihrem
//! `pending_index`-Platz, verriete der Platz, wie viele der UNBEKANNTEN
//! gezogenen Platten eine kleinere `tile_id` haben (Leck gegen genau den
//! Zwilling "zwei Zustaende, die sich nur in einer unbekannten gezogenen
//! Platte unterscheiden"). Die eigene Liste ordnet nur die bekannten Platten
//! untereinander (nach `tile_id`) und haengt damit von keiner unbekannten
//! ab. Und warum nicht die Plaetze 152-515 mitbenutzen: dort steht nach
//! "stop" die vollstaendige Liste in `pending_index`-Reihenfolge; dieselben
//! Gewichte saehen sonst je nach Flag 151 zwei verschiedene Bedeutungen.
//! Nach "stop" bleibt dieser Bereich 0 (dort stehen ohnehin alle
//! Vorderseiten in 152-515). Schranke 13 wie unten.
//!
//! Schranke 13 ([`STACK_DRAWN_MAX_PLATES`]): mehr Platten koennen nie
//! gleichzeitig gezogen sein. Der Stapel hat nach den beiden Startsetzungen 13
//! Platten (18 Designs - 3 Auslage - 2 gesetzt; game.rs-Test
//! `whole_stack_drawn_by_player_zero`, Assertion "Stapel R1 = 13"), und er
//! waechst danach nie ueber diesen Stand: zurueck kommen nur die eigenen
//! Restplatten eines Stapelzugs (game.rs `execute_draw_from_stack`, Schleife
//! ueber `return_order`), die Auslage wird erst beim Rundenwechsel aus dem
//! Stapel aufgefuellt (`Game::next_round`), und gesetzte Platten bleiben
//! liegen. `features::DRAW_STACK_SLOT_MAX_TILES` (18) ist die physische
//! Schranke des ID-Raums; der Block nimmt die engere Spielschranke, damit er
//! nicht 140 nie belegte Werte traegt. Wuerde sie je verletzt, schreibt der
//! Block die ersten 13 (kein Ueberlauf) und `debug_assert!` schlaegt an.
//!
//! Im SUCHPFAD (`features::features_for_layout`) gibt es diese Stufe nicht:
//! dort ist Flag 151 immer 0 und die Indizes 152-515 sind 0
//! ([`EnvStage::default`]). Die Suche entscheidet "weiterziehen oder waehlen"
//! ueber ihre Kind-Knoten, nicht ueber diesen Block.
//!
//! # Sicht (CLAUDE.md "Symmetrische Defekte", `docs/architecture_reference.md`)
//!
//! Keine Mischstelle, kein RNG. Der Block zeigt nur, was der ENTSCHEIDER selbst
//! gewaehlt hat oder offen sieht: die Auslage ist offen; die Vorderseiten der
//! gezogenen Stapelplatten sind aufgedeckt, sobald er aufhoert zu ziehen
//! (docs/engine_manual.md Abschnitt 4A: "When you stop drawing, the fronts are
//! turned up"), und alle Zwischenstufen nach `ChooseDrawStackSlot` liegen
//! danach; die Rueckgabe-Reihenfolge ist seine eigene Wahl (dem Gegner
//! verborgen, aber der Block steht im Ego-Vektor des Entscheiders); die
//! Mond-Reststeine lagen offen auf der Sonnenseite und sind jetzt in seiner
//! Hand. Der Block kennt seinen Entscheider nicht (die Pending-Felder tragen
//! keinen Spieler); er beschreibt die Stufe des Spielers
//! `state.current_player`, denn zwischen zwei Stufen faellt kein
//! `switch_player()`. Der Gegner-Pass der Suche dreht `current_player`
//! kuenstlich (`net_mcts.rs` "flipped") und bekaeme sonst dieselbe Stufe in
//! den Vektor des Gegners; er baut seine Merkmale darum ueber
//! `features::features_for_net_other_view`, das den Block auf 0 setzt
//! ([`clear_block_for_other_view`], seit 2026-12-20,
//! `PREREG_entity_input_sight_gaps.md` par.7b).

use crate::dome::{DomeTile, SpaceType, NUM_DOME_TILE_DESIGNS};
use crate::moves::PendingDomeChoice;
use crate::state::{GameState, TILES_PER_SMALL_FACTORY};
use crate::tile::TileColor;

/// Zahl der Stufen-Flags (Indizes 0-4).
pub const PENDING_STAGE_FLAGS: usize = 5;
/// Kategorien je Feld einer Platte: 5 Farben, Wild, Spezial.
pub const PLATE_CELL_CATEGORIES: usize = 7;
/// Werte je Plattenmuster (4 Felder x 7).
pub const PLATE_PATTERN_VALUES: usize = 4 * PLATE_CELL_CATEGORIES;
/// Slots des 3x3-Kuppelrasters.
pub const DOME_SLOT_VALUES: usize = 9;
/// Restplatten-Positionen im Block = Kandidaten des Rueckgabeknotens
/// (`self_play::RETURN_ORDER_MAX_PERMUTED`, game.rs `return_first_candidates`).
pub const REST_PLATE_POSITIONS: usize = 3;
/// Positionen der bereits gewaehlten Mondsteine (eine kleine Fabrik hat 4
/// Steine, mindestens einer geht in die Musterreihe).
pub const MOON_TOP_DOWN_POSITIONS: usize = TILES_PER_SMALL_FACTORY - 1;

pub const FLAG_START_ROTATION: usize = 0;
pub const FLAG_DOME_ROTATION_FROM_DISPLAY: usize = 1;
pub const FLAG_DOME_ROTATION_FROM_STACK: usize = 2;
pub const FLAG_RETURN_ORDER: usize = 3;
pub const FLAG_MOON_ORDER: usize = 4;

pub const PLATE_PATTERN_OFFSET: usize = PENDING_STAGE_FLAGS;
pub const PLATE_SLOT_OFFSET: usize = PLATE_PATTERN_OFFSET + PLATE_PATTERN_VALUES;
pub const REST_PLATES_OFFSET: usize = PLATE_SLOT_OFFSET + DOME_SLOT_VALUES;
pub const REST_COUNT_OFFSET: usize = REST_PLATES_OFFSET + REST_PLATE_POSITIONS * PLATE_PATTERN_VALUES;
pub const MOON_FACTORY_OFFSET: usize = REST_COUNT_OFFSET + 1;
pub const MOON_REMAINING_OFFSET: usize = MOON_FACTORY_OFFSET + crate::state::NUM_SMALL_FACTORIES;
pub const MOON_TOP_DOWN_OFFSET: usize = MOON_REMAINING_OFFSET + 5;
/// Flag "Stapelwahl nach Aufhoeren" (Index 151, nur `BatchEnv`).
pub const FLAG_STACK_CHOICE_AFTER_STOP: usize = MOON_TOP_DOWN_OFFSET + MOON_TOP_DOWN_POSITIONS * 5;
/// Hoechstzahl gleichzeitig gezogener Stapelplatten im Spiel (Herleitung im
/// Modulkopf, Abschnitt "Stufe Stapelwahl nach Aufhoeren").
pub const STACK_DRAWN_MAX_PLATES: usize = 13;
/// Erste Position der gezogenen Stapelplatten (Index 152).
pub const STACK_DRAWN_PLATES_OFFSET: usize = FLAG_STACK_CHOICE_AFTER_STOP + 1;

/// Erste Position der BEKANNTEN gezogenen Stapelplatten vor "stop" (Index 516).
pub const KNOWN_DRAWN_PLATES_OFFSET: usize = STACK_DRAWN_PLATES_OFFSET + STACK_DRAWN_MAX_PLATES * PLATE_PATTERN_VALUES;

/// Flag "Chip-Zwischenstufe" (Index 880, nur `BatchEnv`, `GameSlot::pending_chips`).
pub const FLAG_CHIP_SELECTION: usize = KNOWN_DRAWN_PLATES_OFFSET + STACK_DRAWN_MAX_PLATES * PLATE_PATTERN_VALUES;
/// Zielreihe der Chip-Zwischenstufe, One-Hot ueber 6 Musterreihen (Indizes 881-886).
pub const CHIP_TARGET_ROW_OFFSET: usize = FLAG_CHIP_SELECTION + 1;
/// Musterreihen eines Spielers.
pub const CHIP_TARGET_ROWS: usize = 6;
/// Gewaehlte Chips je Chip-Art (Indizes 887-901), Zaehler / [`CHIP_KIND_COUNT_SCALE`].
pub const CHIP_CHOSEN_OFFSET: usize = CHIP_TARGET_ROW_OFFSET + CHIP_TARGET_ROWS;
/// Normierung der Chip-Zaehler: der Vorrat hat jede Art hoechstens zweimal
/// (`dome::build_bonus_chip_pool`: 5 Einzelfarben und 5 Paare je zweimal).
pub const CHIP_KIND_COUNT_SCALE: f32 = 2.0;

/// Breite des Blocks (902).
pub const PENDING_STAGE_VALUES: usize = CHIP_CHOSEN_OFFSET + crate::features::BONUS_CHIP_KINDS;

/// Flach-Breite eines Modells mit Basis + diesem Block (888 + 902 = 1790).
pub const PENDING_STAGE_ONLY_INPUT_SIZE: usize = crate::features::INPUT_SIZE + PENDING_STAGE_VALUES;
/// Flach-Breite eines Modells mit Basis + E4 + diesem Block (936 + 902 = 1838).
pub const PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE: usize =
    crate::supply_demand::SUPPLY_DEMAND_INPUT_SIZE + PENDING_STAGE_VALUES;

const _: () = assert!(FLAG_STACK_CHOICE_AFTER_STOP == 151, "Layout im Modulkopf nachziehen");
const _: () = assert!(KNOWN_DRAWN_PLATES_OFFSET == 516, "Layout im Modulkopf nachziehen");
const _: () = assert!(FLAG_CHIP_SELECTION == 880, "Layout im Modulkopf nachziehen");
const _: () = assert!(PENDING_STAGE_VALUES == 902, "Layout im Modulkopf nachziehen");
const _: () = assert!(NUM_DOME_TILE_DESIGNS <= 32, "known_drawn_mask ist ein u32 ueber tile_id");

/// Startsetzung nach Stufe 1, wie `BatchEnv` sie haelt (nicht im `GameState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingStartChoice {
    pub tile_id: usize,
    pub slot_row: usize,
    pub slot_col: usize,
}

/// Chip-Zwischenstufe von `BatchEnv` nach der Reihenwahl (nicht im
/// `GameState`, `batch_env.rs` `GameSlot::pending_chips`): Zielreihe und die
/// bisher gewaehlten Chips als Zaehler je Chip-Art
/// (`features::bonus_chip_kind_from_sig`, 15 Arten).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingChipChoice {
    pub pattern_row: usize,
    pub chosen: [u8; crate::features::BONUS_CHIP_KINDS],
}

/// Zwischenstufen, die nur `BatchEnv` kennt (nicht im `GameState`). Der
/// Suchpfad gibt [`EnvStage::default`] (keine Stufe).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EnvStage {
    /// Startsetzung nach Stufe 1 (`GameSlot::pending_start`).
    pub start: Option<PendingStartChoice>,
    /// Stapelzug nach "stop": Vorderseiten aufgedeckt, nur noch Platte+Slot
    /// waehlbar (`GameSlot::stack_stopped`).
    pub stack_choice_after_stop: bool,
    /// Chip-Zwischenstufe nach der Reihenwahl (`GameSlot::pending_chips`,
    /// Indizes 880-901). Im Suchpfad immer `None`.
    pub chips: Option<PendingChipChoice>,
    /// Bitmaske ueber `tile_id` (Bit k = Platte k) der gezogenen Stapelplatten,
    /// deren Identitaet der Ziehende VOR "stop" kennt (aus seinem eigenen
    /// Rueckgabeblock gezogen; `GameSlot::known_drawn_mask`). Wird nur im
    /// Zieh-Zustand vor "stop" geschrieben (Indizes 516-879), sonst ignoriert.
    /// Im Suchpfad immer 0.
    pub known_drawn_mask: u32,
}

impl EnvStage {
    /// Stapel-Stufe aus dem `GameState` (K2/K3, seit dem Engine-Zug
    /// `Action::StopDrawStack`): bei gesetztem Tor des Spielers am Zug und
    /// laufendem Stapelzug ohne spaetere Stufe nach dem Aufhoeren
    /// `stack_choice_after_stop`, davor die bekannten gezogenen Platten
    /// (`GameState::known_drawn_mask`). Start- und Chip-Stufe kennt nur
    /// `BatchEnv`, sie bleiben hier leer. Bei Tor aus ist das Ergebnis
    /// [`EnvStage::default`] (Bestand des Suchpfads).
    pub fn from_state(state: &GameState) -> EnvStage {
        let in_draw = state.phase == crate::state::Phase::Drafting
            && !state.pending_stack_draw.is_empty()
            && state.pending_moon_order.is_none()
            && state.pending_return_order.is_none()
            && state.pending_dome_choice.is_none();
        if !in_draw || !state.stack_stop_node[state.current_player] {
            return EnvStage::default();
        }
        EnvStage {
            start: None,
            stack_choice_after_stop: state.stack_draw_stopped,
            chips: None,
            known_drawn_mask: state.known_drawn_mask(),
        }
    }
}

/// Welche Zusatzbloecke eine Flach-Breite verlangt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlatBlocks {
    pub supply_demand: bool,
    pub pending_stage: bool,
    /// Ast C, Chip-Gedaechtnis (`chip_memory.rs`, 30 Werte, hinter E4 und
    /// Zwischenstufen-Block).
    pub chip_memory: bool,
    /// Offene Rundenabrechnung (`margin_booked.rs`, 2 Werte, GANZ hinten,
    /// hinter dem Chip-Gedaechtnis).
    pub margin_booked: bool,
}

impl FlatBlocks {
    /// Laenge des Puffers, den der Bauer fuer diese Bloecke liefert.
    pub fn built_width(self) -> usize {
        crate::features::INPUT_SIZE
            + if self.supply_demand { crate::supply_demand::SUPPLY_DEMAND_VALUES } else { 0 }
            + if self.pending_stage { PENDING_STAGE_VALUES } else { 0 }
            + if self.chip_memory { crate::chip_memory::CHIP_MEMORY_VALUES } else { 0 }
            + if self.margin_booked { crate::margin_booked::MARGIN_BOOKED_VALUES } else { 0 }
    }
}

/// Verlangt ein Modell mit dieser Flach-Breite den Block? Nur an den zwei
/// exakten Breiten 1790 und 1838 (kein `>=`: ein angeschnittener Block waere
/// eine erfundene Sicht).
pub fn pending_stage_wanted(flat_width: usize) -> bool {
    flat_width == PENDING_STAGE_ONLY_INPUT_SIZE || flat_width == PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE
}

/// Zusatzbloecke einer Modell-Flachbreite (Reihenfolge im Puffer: Basis, E4,
/// dieser Block, Chip-Gedaechtnis, offene Rundenabrechnung).
///
/// Erkannt wird von HINTEN: erst die Rundenabrechnung (`margin_booked.rs`, 2
/// Werte an den acht Breiten `margin_booked::MARGIN_BOOKED_WIDTHS`), dann an der
/// Restbreite das Chip-Gedaechtnis, dann E4 und dieser Block. Ohne den ersten
/// Schritt hielte `supply_demand_wanted` (">= 936") etwa 938 fuer ein E4-Modell
/// und lieferte 936 statt 938 Werte. Fuer jede Breite ohne Buchung ist das
/// Ergebnis unveraendert.
///
/// Ast C (`chip_memory.rs`): an den vier Breiten mit Chip-Gedaechtnis wird
/// dessen Breite (30) erst abgezogen und die uebrigen Bloecke an der Restbreite
/// bestimmt. Ohne diesen Schritt hielte `supply_demand_wanted` (">= 936")
/// etwa 1820 (Basis + dieser Block + Chips) faelschlich fuer ein E4-Modell.
/// Fuer jede Breite ohne Chip-Gedaechtnis ist das Ergebnis unveraendert.
pub fn flat_blocks(flat_width: usize) -> FlatBlocks {
    let margin_booked = crate::margin_booked::margin_booked_wanted(flat_width);
    let without_booking =
        if margin_booked { flat_width - crate::margin_booked::MARGIN_BOOKED_VALUES } else { flat_width };
    let chip_memory = crate::chip_memory::chip_memory_wanted(without_booking);
    let rest = if chip_memory { without_booking - crate::chip_memory::CHIP_MEMORY_VALUES } else { without_booking };
    FlatBlocks {
        supply_demand: crate::supply_demand::supply_demand_wanted(rest),
        pending_stage: pending_stage_wanted(rest),
        chip_memory,
        margin_booked,
    }
}

fn cell_category(space_type: SpaceType, color: Option<TileColor>) -> Option<usize> {
    match space_type {
        SpaceType::Wild => Some(5),
        SpaceType::Special => Some(6),
        SpaceType::Normal => color.and_then(|c| TileColor::NORMAL.iter().position(|x| *x == c)),
    }
}

fn write_pattern(out: &mut [f32], offset: usize, tile: &DomeTile) {
    for (i, sp) in tile.spaces.iter().take(4).enumerate() {
        if let Some(k) = cell_category(sp.space_type, sp.required_color) {
            out[offset + i * PLATE_CELL_CATEGORIES + k] = 1.0;
        }
    }
}

fn write_slot(out: &mut [f32], slot_row: usize, slot_col: usize) {
    if slot_row < 3 && slot_col < 3 {
        out[PLATE_SLOT_OFFSET + slot_row * 3 + slot_col] = 1.0;
    }
}

/// Platte zu einer `tile_id` unter den offenen Platten des Entscheiders:
/// erst die gezogenen Stapelplatten, dann die Auslage.
fn visible_tile(state: &GameState, tile_id: usize) -> Option<&DomeTile> {
    state
        .pending_stack_draw
        .iter()
        .find(|t| t.tile_id == tile_id)
        .or_else(|| state.dome_display.iter().find(|t| t.tile_id == tile_id))
}

fn write_rest_plates(out: &mut [f32], state: &GameState, ids: &[usize]) {
    for (k, id) in ids.iter().take(REST_PLATE_POSITIONS).enumerate() {
        if let Some(t) = visible_tile(state, *id) {
            write_pattern(out, REST_PLATES_OFFSET + k * PLATE_PATTERN_VALUES, t);
        }
    }
    out[REST_COUNT_OFFSET] = ids.len() as f32 / NUM_DOME_TILE_DESIGNS as f32;
}

fn color_index(c: TileColor) -> Option<usize> {
    TileColor::NORMAL.iter().position(|x| *x == c)
}

/// Vorderseiten der gezogenen Stapelplatten, Position = `pending_index`
/// (nach `tile_id` sortiert, dedupliziert; dieselbe Rechnung wie
/// `batch_env.rs::draw_stack_pending_index` und
/// `game::generate_draw_stack_moves`).
fn write_drawn_plates(out: &mut [f32], state: &GameState) {
    let mut ids: Vec<usize> = state.pending_stack_draw.iter().map(|t| t.tile_id).collect();
    ids.sort_unstable();
    ids.dedup();
    debug_assert!(
        ids.len() <= STACK_DRAWN_MAX_PLATES,
        "{} gezogene Stapelplatten, Schranke {STACK_DRAWN_MAX_PLATES}",
        ids.len()
    );
    for (k, id) in ids.iter().take(STACK_DRAWN_MAX_PLATES).enumerate() {
        if let Some(t) = state.pending_stack_draw.iter().find(|t| t.tile_id == *id) {
            write_pattern(out, STACK_DRAWN_PLATES_OFFSET + k * PLATE_PATTERN_VALUES, t);
        }
    }
}

/// Bekannte gezogene Stapelplatten vor "stop" (Indizes 516-879): nur die
/// Platten aus `pending_stack_draw`, deren Bit in `known_mask` steht,
/// aufsteigend nach `tile_id`. Die Position haengt von keiner unbekannten
/// gezogenen Platte ab (Begruendung im Modulkopf).
fn write_known_drawn_plates(out: &mut [f32], state: &GameState, known_mask: u32) {
    let mut ids: Vec<usize> = state
        .pending_stack_draw
        .iter()
        .map(|t| t.tile_id)
        .filter(|&id| id < 32 && known_mask & (1u32 << id) != 0)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    debug_assert!(ids.len() <= STACK_DRAWN_MAX_PLATES, "{} bekannte gezogene Platten", ids.len());
    for (k, id) in ids.iter().take(STACK_DRAWN_MAX_PLATES).enumerate() {
        if let Some(t) = state.pending_stack_draw.iter().find(|t| t.tile_id == *id) {
            write_pattern(out, KNOWN_DRAWN_PLATES_OFFSET + k * PLATE_PATTERN_VALUES, t);
        }
    }
}

/// Der Block. Immer genau [`PENDING_STAGE_VALUES`] Werte. `stage.start` ist
/// die erste Stufe der `BatchEnv`-Startsetzung (`None` im Suchpfad, wo die
/// Startsetzung EIN Entscheid ist, `net_mcts.rs::search_start_placement`);
/// `stage.stack_choice_after_stop` die `BatchEnv`-Stufe nach "stop" im
/// Stapelzug (im Suchpfad immer `false`). Rangfolge wie
/// `game::drafting_actions_unpinned`: Mond vor Rueckgabe vor Rotation vor
/// laufendem Stapelzug (dort schliessen sich die Felder gegenseitig aus bzw.
/// die spaetere Stufe gilt). Die Stapel-Stufe wird nur geschrieben, wenn
/// wirklich ein Stapelzug ohne spaetere Stufe offen ist.
pub fn pending_stage_values(state: &GameState, stage: EnvStage) -> Vec<f32> {
    let mut out = vec![0.0f32; PENDING_STAGE_VALUES];
    if let Some(c) = stage.chips {
        // Chip-Zwischenstufe (nur Tiling-Phase; dort ist keine andere Stufe offen).
        out[FLAG_CHIP_SELECTION] = 1.0;
        if c.pattern_row < CHIP_TARGET_ROWS {
            out[CHIP_TARGET_ROW_OFFSET + c.pattern_row] = 1.0;
        }
        for (k, n) in c.chosen.iter().enumerate() {
            out[CHIP_CHOSEN_OFFSET + k] = *n as f32 / CHIP_KIND_COUNT_SCALE;
        }
        return out;
    }
    if let Some(s) = stage.start {
        out[FLAG_START_ROTATION] = 1.0;
        if let Some(t) = state.dome_display.iter().find(|t| t.tile_id == s.tile_id) {
            write_pattern(&mut out, PLATE_PATTERN_OFFSET, t);
        }
        write_slot(&mut out, s.slot_row, s.slot_col);
        return out;
    }
    if let Some(p) = &state.pending_moon_order {
        out[FLAG_MOON_ORDER] = 1.0;
        if (1..=crate::state::NUM_SMALL_FACTORIES).contains(&p.factory_id) {
            out[MOON_FACTORY_OFFSET + p.factory_id - 1] = 1.0;
        }
        for c in &p.remaining {
            if let Some(i) = color_index(*c) {
                out[MOON_REMAINING_OFFSET + i] += 1.0 / TILES_PER_SMALL_FACTORY as f32;
            }
        }
        for (k, c) in p.top_down.iter().take(MOON_TOP_DOWN_POSITIONS).enumerate() {
            if let Some(i) = color_index(*c) {
                out[MOON_TOP_DOWN_OFFSET + k * 5 + i] = 1.0;
            }
        }
        return out;
    }
    if let Some(p) = &state.pending_return_order {
        out[FLAG_RETURN_ORDER] = 1.0;
        if let Some(t) = visible_tile(state, p.chosen_id) {
            write_pattern(&mut out, PLATE_PATTERN_OFFSET, t);
        }
        write_slot(&mut out, p.slot_row, p.slot_col);
        write_rest_plates(&mut out, state, &p.rest_in_draw_order);
        return out;
    }
    match &state.pending_dome_choice {
        Some(PendingDomeChoice::FromDisplay { dome_tile_id, slot_row, slot_col }) => {
            out[FLAG_DOME_ROTATION_FROM_DISPLAY] = 1.0;
            if let Some(t) = state.dome_display.iter().find(|t| t.tile_id == *dome_tile_id) {
                write_pattern(&mut out, PLATE_PATTERN_OFFSET, t);
            }
            write_slot(&mut out, *slot_row, *slot_col);
        }
        Some(PendingDomeChoice::FromDrawStack { chosen_id, slot_row, slot_col, return_order }) => {
            out[FLAG_DOME_ROTATION_FROM_STACK] = 1.0;
            if let Some(t) = visible_tile(state, *chosen_id) {
                write_pattern(&mut out, PLATE_PATTERN_OFFSET, t);
            }
            write_slot(&mut out, *slot_row, *slot_col);
            write_rest_plates(&mut out, state, return_order);
        }
        None => {
            if stage.stack_choice_after_stop && !state.pending_stack_draw.is_empty() {
                out[FLAG_STACK_CHOICE_AFTER_STOP] = 1.0;
                write_drawn_plates(&mut out, state);
            } else if stage.known_drawn_mask != 0 && !state.pending_stack_draw.is_empty() {
                write_known_drawn_plates(&mut out, state, stage.known_drawn_mask);
            }
        }
    }
    out
}

/// Setzt den Block in einem fertig gebauten Merkmalsvektor (Flachteil am Ende,
/// `features::features_for_layout`) auf 0, fuer den Gegner-Pass der Suche
/// (`features::features_for_net_other_view`). Die Lage folgt derselben
/// Breiten-Zerlegung wie der Bau: hinter dem Block stehen nur Chip-Gedaechtnis,
/// offene Rundenabrechnung und (S3) der Chip-Stufen-Block. Ohne Block in der
/// Modell-Breite geschieht nichts.
pub fn clear_block_for_other_view(f: &mut [f32], flat_width: usize) {
    let chip_stage_base = crate::chip_stage::chip_stage_base_width(flat_width);
    let model_width = chip_stage_base.unwrap_or(flat_width);
    let block_width = crate::features::solver_free_legacy_width(model_width).unwrap_or(model_width);
    let blocks = flat_blocks(block_width);
    if !blocks.pending_stage {
        return;
    }
    let tail = if blocks.chip_memory { crate::chip_memory::CHIP_MEMORY_VALUES } else { 0 }
        + if blocks.margin_booked { crate::margin_booked::MARGIN_BOOKED_VALUES } else { 0 }
        + if chip_stage_base.is_some() { crate::chip_stage::CHIP_STAGE_VALUES } else { 0 };
    let Some(end) = f.len().checked_sub(tail) else { return };
    let Some(start) = end.checked_sub(PENDING_STAGE_VALUES) else { return };
    f[start..end].fill(0.0);
}

/// Record-Pfad des Blocks fuer den Python-Encoder (`lib.rs`
/// `pending_stage_values_from_json`, `engine/py/pending_stage_features.py`;
/// `PREREG_entity_input_sight_gaps.md` par.7a): dieselben 902 Werte, die der
/// Suchpfad einem Modell mit Block gibt (`features::append_flat_blocks` mit
/// [`EnvStage::from_state`]), aus einem Zustands-JSON von
/// `serialize::state_to_json`.
///
/// Drei Dinge stehen nicht (oder nicht direkt) im Zustand, den `json_to_state`
/// liefert, und werden hier nachgezogen:
/// * die schwebenden Wahlen: aus dem Record-Feld `pending_stage`
///   (`serialize::apply_record_pending_stage`);
/// * das K2-Tor des Spielers am Zug (`GameState::stack_stop_node`): es steht
///   nicht im JSON, folgt aber aus zwei Feldern, die NUR bei gesetztem Tor
///   geschrieben werden (`stack_draw_stopped`, `stack_faces_hidden`). Ohne
///   beide ist die Stapel-Stufe des Blocks ohnehin 0, mit Tor wie ohne;
/// * die Herkunft der gezogenen Platten liest `json_to_state` selbst
///   (`pending_stack_draw_known`).
///
/// Sicht: `json_to_state` wuerfelt die verdeckten Bestaende; der Block liest
/// davon nichts (nur Auslage, gezogene Platten, die schwebenden Wahlen), das
/// Ergebnis haengt darum nicht vom RNG ab. Ohne offene Stufe und ohne gezogene
/// Platten kommt der Nullblock ohne Zustandsbau zurueck (der haeufige Fall im
/// Cache-Bau). Die Stufen, die nur `BatchEnv` kennt (Startsetzung, Chip-
/// Einzelwahl), stehen in keinem Record und bleiben 0, wie im Suchpfad.
/// Bitgleichheit zum Suchpfad: Test `json_path_matches_search_path`.
pub fn pending_stage_values_from_json(v: &serde_json::Value) -> Result<Vec<f32>, String> {
    let stage_open = v.get("pending_stage").is_some_and(|x| !x.is_null());
    let drawn = v.get("pending_stack_draw").and_then(|x| x.as_array()).is_some_and(|a| !a.is_empty());
    if !stage_open && !drawn {
        return Ok(vec![0.0; PENDING_STAGE_VALUES]);
    }
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(0);
    let mut state = crate::serialize::json_to_state(v, &mut rng)?;
    crate::serialize::apply_record_pending_stage(&mut state, v)?;
    let faces_hidden = v.get("stack_faces_hidden").and_then(|x| x.as_bool()).unwrap_or(false);
    let cp = state.current_player;
    if cp >= state.stack_stop_node.len() {
        return Err(format!("current_player {cp} ausserhalb 0..1"));
    }
    state.stack_stop_node[cp] = state.stack_draw_stopped || faces_hidden;
    Ok(pending_stage_values(&state, EnvStage::from_state(&state)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_and_layout() {
        assert_eq!(PENDING_STAGE_VALUES, 902);
        assert_eq!(PENDING_STAGE_ONLY_INPUT_SIZE, 1790);
        assert_eq!(PENDING_STAGE_WITH_SUPPLY_DEMAND_INPUT_SIZE, 1838);
        assert_eq!(FLAG_CHIP_SELECTION, 880);
        assert_eq!(CHIP_TARGET_ROW_OFFSET, 881);
        assert_eq!(CHIP_CHOSEN_OFFSET, 887);
        assert_eq!(FLAG_STACK_CHOICE_AFTER_STOP, 151);
        assert_eq!(STACK_DRAWN_PLATES_OFFSET, 152);
        assert_eq!(KNOWN_DRAWN_PLATES_OFFSET, 516);
        assert_eq!(REST_PLATE_POSITIONS, crate::self_play::RETURN_ORDER_MAX_PERMUTED);
        let none = FlatBlocks { supply_demand: false, pending_stage: false, chip_memory: false, margin_booked: false };
        assert_eq!(flat_blocks(crate::features::INPUT_SIZE), none);
        assert_eq!(flat_blocks(884), none);
        assert_eq!(flat_blocks(936), FlatBlocks { supply_demand: true, pending_stage: false, chip_memory: false, margin_booked: false });
        assert_eq!(flat_blocks(1790), FlatBlocks { supply_demand: false, pending_stage: true, chip_memory: false, margin_booked: false });
        assert_eq!(flat_blocks(1838), FlatBlocks { supply_demand: true, pending_stage: true, chip_memory: false, margin_booked: false });
        for w in [888usize, 936, 1790, 1838] {
            assert_eq!(flat_blocks(w).built_width(), w);
        }
        // Ast C: die vier Breiten mit Chip-Gedaechtnis (chip_memory.rs).
        assert_eq!(flat_blocks(918), FlatBlocks { supply_demand: false, pending_stage: false, chip_memory: true, margin_booked: false });
        assert_eq!(flat_blocks(966), FlatBlocks { supply_demand: true, pending_stage: false, chip_memory: true, margin_booked: false });
        assert_eq!(flat_blocks(1820), FlatBlocks { supply_demand: false, pending_stage: true, chip_memory: true, margin_booked: false });
        assert_eq!(flat_blocks(1868), FlatBlocks { supply_demand: true, pending_stage: true, chip_memory: true, margin_booked: false });
        for w in [918usize, 966, 1820, 1868] {
            assert_eq!(flat_blocks(w).built_width(), w);
        }
        // Offene Rundenabrechnung (margin_booked.rs): jede der acht Breiten oben
        // plus 2 traegt dieselben Bloecke plus die Buchung ganz hinten.
        for w in [888usize, 936, 1790, 1838, 918, 966, 1820, 1868] {
            let base = flat_blocks(w);
            assert!(!base.margin_booked, "Breite {w}");
            let wb = w + crate::margin_booked::MARGIN_BOOKED_VALUES;
            assert_eq!(flat_blocks(wb), FlatBlocks { margin_booked: true, ..base }, "Breite {wb}");
            assert_eq!(flat_blocks(wb).built_width(), wb);
        }
        assert_eq!(flat_blocks(938), FlatBlocks { supply_demand: true, pending_stage: false, chip_memory: false, margin_booked: true });
        assert_eq!(flat_blocks(968), FlatBlocks { supply_demand: true, pending_stage: false, chip_memory: true, margin_booked: true });
        // Die alten Block-Breiten (151er-, 516er- und 880er-Block) sind keine
        // Block-Breiten mehr: der Bauer liefert fuer sie eine andere Laenge,
        // `BatchEnv::new` weist sie darum ab.
        for w in [1039usize, 1087, 1404, 1452, 1768, 1816] {
            assert!(!flat_blocks(w).pending_stage, "Breite {w}");
            assert_ne!(flat_blocks(w).built_width(), w, "Breite {w}");
        }
    }

    #[test]
    fn fresh_state_block_is_zero() {
        use rand::rngs::StdRng;
        use rand::SeedableRng;
        let mut rng = StdRng::seed_from_u64(5);
        let ids = crate::scoring::sample_valid_scoring_ids(3, &mut rng);
        let g = crate::game::Game::start(["A".to_string(), "B".to_string()], 0, ids, &mut rng);
        assert_eq!(pending_stage_values(&g.state, EnvStage::default()), vec![0.0; PENDING_STAGE_VALUES]);
        // Das Stapel-Merkmal ohne laufenden Stapelzug schreibt nichts.
        let st = EnvStage { start: None, stack_choice_after_stop: true, chips: None, known_drawn_mask: 0 };
        assert_eq!(pending_stage_values(&g.state, st), vec![0.0; PENDING_STAGE_VALUES]);
        let st = EnvStage { start: None, stack_choice_after_stop: false, chips: None, known_drawn_mask: u32::MAX };
        assert_eq!(pending_stage_values(&g.state, st), vec![0.0; PENDING_STAGE_VALUES]);
    }

    /// F3 (`PREREG_entity_search_generations.md` par.10, K5-Befunde): das
    /// additive Record-Feld `pending_stage` (`serialize::state_to_json`) traegt
    /// jede Zwischenstufe so, dass der Block aus dem Record
    /// (`json_to_state` + `serialize::apply_record_pending_stage`) Wert fuer
    /// Wert gleich dem aus dem lebenden Zustand ist. Gegenprobe: ohne das Feld
    /// (Alt-Record) ist der Block 0, die Stufe ginge verloren.
    #[test]
    fn pending_stage_record_field_reconstructs_block() {
        use crate::moves::{PendingDomeChoice, PendingMoonOrder, PendingReturnOrder};
        use rand::rngs::StdRng;
        use rand::SeedableRng;
        let mut rng = StdRng::seed_from_u64(11);
        let ids = crate::scoring::sample_valid_scoring_ids(3, &mut rng);
        let g = crate::game::Game::start(["A".to_string(), "B".to_string()], 0, ids, &mut rng);
        let base = g.state.clone();

        let mut display = base.clone();
        display.pending_dome_choice = Some(PendingDomeChoice::FromDisplay {
            dome_tile_id: base.dome_display[0].tile_id,
            slot_row: 0,
            slot_col: 1,
        });

        // Stapelzug nach dem Aufhoeren: drei gezogene Platten aus dem Stapel.
        let mut drawn = base.clone();
        let taken: Vec<_> = drawn.dome_tile_pool.drain(0..3).collect();
        let tid: Vec<usize> = taken.iter().map(|t| t.tile_id).collect();
        drawn.pending_stack_draw = taken;
        drawn.pending_stack_draw_known = vec![false; 3];
        drawn.stack_draw_stopped = true;
        let mut ret = drawn.clone();
        ret.pending_return_order = Some(PendingReturnOrder {
            chosen_id: tid[0],
            slot_row: 1,
            slot_col: 1,
            rest_in_draw_order: vec![tid[1], tid[2]],
        });
        let mut rot = drawn.clone();
        rot.pending_dome_choice = Some(PendingDomeChoice::FromDrawStack {
            chosen_id: tid[0],
            slot_row: 2,
            slot_col: 0,
            return_order: vec![tid[2], tid[1]],
        });

        let mut moon = base.clone();
        moon.pending_moon_order = Some(PendingMoonOrder {
            factory_id: 2,
            remaining: vec![TileColor::Blau, TileColor::Rot, TileColor::Rot],
            top_down: vec![TileColor::Gelb],
        });

        for (name, st, flag) in [
            ("display", &display, FLAG_DOME_ROTATION_FROM_DISPLAY),
            ("return", &ret, FLAG_RETURN_ORDER),
            ("rotation_stack", &rot, FLAG_DOME_ROTATION_FROM_STACK),
            ("moon", &moon, FLAG_MOON_ORDER),
        ] {
            let live = pending_stage_values(st, EnvStage::default());
            assert_eq!(live[flag], 1.0, "{name}: Testannahme Stufe offen");
            let json = crate::serialize::state_to_json(st, true);
            assert!(json.get("pending_stage").is_some(), "{name}: Feld fehlt");
            let mut rebuilt = crate::serialize::json_to_state(&json, &mut rng).expect("Rundtrip");
            assert_eq!(pending_stage_values(&rebuilt, EnvStage::default()), vec![0.0; PENDING_STAGE_VALUES],
                "{name}: ohne das Feld geht die Stufe verloren (Gegenprobe)");
            crate::serialize::apply_record_pending_stage(&mut rebuilt, &json).expect("Feld lesbar");
            assert_eq!(pending_stage_values(&rebuilt, EnvStage::default()), live, "{name}: Block aus dem Record");
        }
        // Ohne offene Stufe kein Feld (Bestand Byte fuer Byte).
        assert!(crate::serialize::state_to_json(&base, true).get("pending_stage").is_none());
    }

    /// Alle 18 Platten haben verschiedene Muster -- sonst waeren zwei erste
    /// Stufen mit verschiedenen Platten im Block ununterscheidbar.
    #[test]
    fn all_plate_patterns_distinct() {
        let pool = crate::dome::build_dome_tile_pool();
        let mut seen = std::collections::HashSet::new();
        for t in &pool {
            let mut v = vec![0.0f32; PENDING_STAGE_VALUES];
            write_pattern(&mut v, PLATE_PATTERN_OFFSET, t);
            let key: Vec<u8> = v.iter().map(|x| *x as u8).collect();
            assert_eq!(v.iter().filter(|x| **x == 1.0).count(), 4, "Platte {}", t.tile_id);
            assert!(seen.insert(key), "Platte {} hat ein doppeltes Muster", t.tile_id);
        }
        assert_eq!(seen.len(), NUM_DOME_TILE_DESIGNS);
    }

    /// Record-Pfad gegen Suchpfad ueber ganze Zufallspartien, mit K2-Tor und Zusatzknoten fuer
    /// beide Sitze (Stapelzug Teilzug fuer Teilzug, Rueckgabe- und Mondknoten) und ohne. Jede Stufe des
    /// Blocks, die der Suchpfad schreiben kann, muss dabei vorkommen, sonst
    /// prueft der Test sie nicht.
    #[test]
    fn json_path_matches_search_path() {
        use crate::game::{drafting_actions, Game, TilingMove};
        use crate::serialize::state_to_json;
        use crate::state::{setup_new_game, Phase};
        use crate::tiling_solver::TilingStep;
        use rand::rngs::StdRng;
        use rand::seq::IndexedRandom;
        use rand::SeedableRng;

        let mut checked = 0usize;
        let mut seen = [0usize; 7];
        for seed in 0..12u64 {
            let gate = seed % 3 != 0;
            let mut rng = StdRng::seed_from_u64(4100 + seed);
            let mut game = Game { state: setup_new_game(["P1".into(), "P2".into()], 0, &mut rng) };
            for p in game.state.players.iter_mut() {
                p.start_tile_pending = false;
            }
            game.state.stack_stop_node = [gate; crate::state::NUM_PLAYERS];
            game.state.extended_action_nodes = [gate; crate::state::NUM_PLAYERS];
            for _ in 0..6000 {
                let s = &game.state;
                let live = pending_stage_values(s, EnvStage::from_state(s));
                let via_json = pending_stage_values_from_json(&state_to_json(s, true)).expect("Record-Pfad");
                assert_eq!(live, via_json, "seed {seed}, Runde {}, Phase {:?}", s.round_number, s.phase);
                assert_eq!(live.len(), PENDING_STAGE_VALUES);
                checked += 1;
                for (k, flag) in [
                    FLAG_DOME_ROTATION_FROM_DISPLAY,
                    FLAG_DOME_ROTATION_FROM_STACK,
                    FLAG_RETURN_ORDER,
                    FLAG_MOON_ORDER,
                    FLAG_STACK_CHOICE_AFTER_STOP,
                ]
                .into_iter()
                .enumerate()
                {
                    if live[flag] == 1.0 {
                        seen[k] += 1;
                    }
                }
                if live[KNOWN_DRAWN_PLATES_OFFSET..FLAG_CHIP_SELECTION].iter().any(|x| *x != 0.0) {
                    seen[5] += 1;
                }
                if live.iter().all(|x| *x == 0.0) {
                    seen[6] += 1;
                }
                match game.state.phase {
                    Phase::Drafting => {
                        let actions = drafting_actions(&game.state);
                        let Some(a) = actions.choose(&mut rng).cloned() else { break };
                        game.apply_drafting(&a).expect("Aktion aus drafting_actions");
                    }
                    Phase::Tiling => {
                        let pi = game.state.current_player;
                        match crate::self_play::resolve_tiling_step(&game.state, pi, None) {
                            TilingStep::Place(ta) => {
                                game.apply_single_tiling(pi, &ta).expect("Loeser-Zug");
                            }
                            TilingStep::Chips { row, chips } => {
                                crate::round_end::apply_bonus_chips_with(&mut game.state.players[pi], row, &chips);
                            }
                            TilingStep::End => {
                                game.apply_tiling(&TilingMove::EndTiling { player: pi }, &mut rng).expect("EndTiling");
                            }
                        }
                    }
                    _ => break,
                }
            }
        }
        assert!(checked > 1500, "zu wenige Zustaende: {checked}");
        let names = [
            "Rotation Auslage",
            "Rotation Stapel",
            "Rueckgabe-Kopf",
            "Mondreihenfolge",
            "Stapelwahl nach Aufhoeren",
            "bekannte gezogene Platten",
            "Nullblock",
        ];
        for (n, name) in seen.iter().zip(names) {
            assert!(*n > 0, "Stufe '{name}' kam in keinem Zustand vor (gezaehlt {seen:?})");
        }
        // Gegner-Pass: an jeder Breite mit Block ist genau der Block 0 und der
        // Rest unveraendert; ohne Block aendert sich nichts.
        let mut open = None;
        let mut rng = StdRng::seed_from_u64(4100);
        let mut game = Game { state: setup_new_game(["P1".into(), "P2".into()], 0, &mut rng) };
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        for _ in 0..6000 {
            if game.state.phase != Phase::Drafting {
                break;
            }
            if pending_stage_values(&game.state, EnvStage::from_state(&game.state)).iter().any(|x| *x != 0.0) {
                open = Some(game.state.clone());
                break;
            }
            let actions = drafting_actions(&game.state);
            let Some(a) = actions.choose(&mut rng).cloned() else { break };
            game.apply_drafting(&a).expect("Aktion aus drafting_actions");
        }
        let open = open.expect("keine offene Stufe in der ersten Draftingphase");
        for w in [1790usize, 1838, 1820, 1868, 1792, 1840, 1822, 1870] {
            let full = crate::features::features_for_layout(crate::net::InputLayout::Flat(w), &open);
            assert_eq!(full.len(), w);
            let mut cleared = full.clone();
            clear_block_for_other_view(&mut cleared, w);
            let start = crate::features::INPUT_SIZE
                + if flat_blocks(w).supply_demand { crate::supply_demand::SUPPLY_DEMAND_VALUES } else { 0 };
            assert!(full[start..start + PENDING_STAGE_VALUES].iter().any(|x| *x != 0.0), "Breite {w}: Testannahme");
            assert!(cleared[start..start + PENDING_STAGE_VALUES].iter().all(|x| *x == 0.0), "Breite {w}");
            assert_eq!(cleared[..start], full[..start], "Breite {w}: davor");
            assert_eq!(cleared[start + PENDING_STAGE_VALUES..], full[start + PENDING_STAGE_VALUES..], "Breite {w}: dahinter");
        }
        for w in [888usize, 936, 918, 966, 890, 938, 920, 968, 796, 828, 924, 954] {
            let full = crate::features::features_for_layout(crate::net::InputLayout::Flat(w), &open);
            let mut cleared = full.clone();
            clear_block_for_other_view(&mut cleared, w);
            assert_eq!(cleared, full, "Breite {w} hat keinen Block");
        }
        // Unlesbares JSON mit offener Stufe: Fehler, kein stiller Nullblock.
        let bad = serde_json::json!({ "pending_stage": { "dome_choice": null }, "round": 1 });
        assert!(pending_stage_values_from_json(&bad).is_err());
    }
}
