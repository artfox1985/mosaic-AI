//! Spielzustand + Setup — Port von engine/setup.py.

use rand::seq::SliceRandom;
use rand::{Rng, RngExt};

use crate::board::PlayerBoard;
use crate::dome::{build_bonus_chip_pool, build_dome_tile_pool, BonusChip, DomeTile};
use crate::factory::{Factory, LargeFactory};
use crate::moves::{DomeDicePin, PendingDomeChoice, PendingMoonOrder, PendingReturnOrder};
use crate::supply::{Bag, Tower};
use crate::tile::TileColor;

// Spielkonstanten
pub const NUM_PLAYERS: usize = 2;
pub const NUM_ROUNDS: u32 = 5;
pub const NUM_SMALL_FACTORIES: usize = 4;
pub const TILES_PER_SMALL_FACTORY: usize = 4;
pub const TILES_PER_LARGE_FACTORY: usize = 5;
pub const DOME_TILES_EACH: usize = 9;

/// Ein zusammenhaengender Block am ENDE (unten) von `dome_tile_pool`, dessen
/// Herkunft bekannt ist: `len` Platten, die `returner` in EINEM Stapelzug
/// unter den Stapel zurueckgelegt hat.
///
/// Informationslage (Regel berichtigt 2026-11-30, `docs/engine_manual.md`
/// Abschnitt Kuppelstapel; `PREREG_entity_search_generations.md` par.10.4 F1,
/// Korrektur K8): der Rueckleger kennt Designs UND Reihenfolge seines Blocks
/// (er hat die Vorderseiten nach dem Aufhoeren gesehen und die Reihenfolge
/// gewaehlt). Der Gegner hat beim Ziehen nur die RUECKSEITEN gesehen: er kennt
/// Blockgrenze, Laenge und die Typ-Multimenge (Wild/Spezial), weder die
/// Designs noch die Reihenfolge. Genau daran haengt [`determinize_dome_pool`]:
/// eigener Block bleibt unangetastet; in fremden Bloecken werden die Designs
/// typtreu mit dem unbekannten Praefix (und unbekannten gezogenen Platten)
/// neu verteilt und die Typ-Reihenfolge gemischt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KnownPoolBlock {
    /// Zahl der Positionen, die dieser Block belegt (immer > 0).
    pub len: usize,
    /// Spieler, der diesen Block zurueckgelegt hat.
    pub returner: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    StartPlacement,
    Drafting,
    Tiling,
    Scoring,
    End,
    Final,
}

impl Phase {
    pub fn as_str(self) -> &'static str {
        match self {
            Phase::StartPlacement => "start_placement",
            Phase::Drafting => "drafting",
            Phase::Tiling => "tiling",
            Phase::Scoring => "scoring",
            Phase::End => "end",
            Phase::Final => "final",
        }
    }
}

/// Vollständiger Spielzustand.
#[derive(Debug, Clone)]
pub struct GameState {
    pub bag: Bag,
    pub tower: Tower,

    pub factories: Vec<Factory>,
    pub large_factory: LargeFactory,

    pub players: Vec<PlayerBoard>,

    pub dome_tile_pool: Vec<DomeTile>, // verdeckter Stapel (F)
    /// Wissensstand ueber das UNTERE Ende von `dome_tile_pool`: die Bloecke
    /// beschreiben, lueckenlos und in dieser Reihenfolge, das SUFFIX des Pools
    /// (aeltester Block zuerst, der zuletzt zurueckgelegte ganz unten am
    /// Vec-Ende). Der unbekannte Bereich ist das Praefix davor, seine Laenge
    /// ist `dome_tile_pool.len() - Summe(len)` (siehe
    /// [`GameState::dome_pool_unknown_prefix_len`]).
    ///
    /// Invariante: Summe der `len` <= `dome_tile_pool.len()`, jede `len` > 0,
    /// jeder `returner` < `players.len()` -- geprueft von
    /// [`dome_pool_knowledge_is_consistent`]. Leer heisst "alles unbekannt"
    /// und ist das Bestandsverhalten (Spielaufbau, Alt-JSONs).
    pub dome_pool_known_blocks: Vec<KnownPoolBlock>,
    pub dome_display: Vec<DomeTile>,   // 3 offen ausgelegte Kuppeln (G)
    pub bonus_chip_pool: Vec<BonusChip>,
    /// Aktion A (Stapel-Variante), laufender Zieh-Vorgang von `current_player`:
    /// bereits gezogene, aber noch nicht gewählte Platten (Rückseite zeigt
    /// beim Ziehen nur den Typ, siehe DomeTile::is_special_type). Leer, wenn
    /// gerade kein Stapel-Zug läuft. Reset bei `Action::DrawStack` (Wahl
    /// getroffen) und beim Rundenwechsel.
    pub pending_stack_draw: Vec<DomeTile>,
    /// K3 (`PREREG_entity_search_generations.md` par.3): parallel zu
    /// `pending_stack_draw`, `true` an Position i, wenn die i-te gezogene Platte
    /// aus dem EIGENEN Rueckgabeblock des Ziehenden kam (er hat ihre Reihenfolge
    /// selbst gewaehlt und kennt sie, `KnownPoolBlock`). Festgestellt in
    /// `game::execute_draw_stack_peek` VOR dem Ziehen (Vorbild
    /// `batch_env.rs::top_of_pool_returner`). Eine Platte aus einem FREMDEN
    /// Block gilt als unbekannt (konservativ, benannte Grenze wie in
    /// `batch_env.rs::hide_drawn_plate_identities`). Leer, wenn
    /// `pending_stack_draw` leer ist. Fehlt ein Eintrag (Alt-JSON), gilt
    /// "unbekannt" ([`GameState::drawn_plate_known`]).
    pub pending_stack_draw_known: Vec<bool>,
    /// K2: der Spieler am Zug hat in diesem Stapelzug aufgehoert
    /// (`Action::StopDrawStack`); die Vorderseiten sind offen, nur noch die
    /// Wahl ist legal. Nur bei gesetztem Tor `stack_stop_node` je erreicht.
    /// Zurueckgesetzt, sobald `pending_stack_draw` geleert wird.
    pub stack_draw_stopped: bool,

    /// Baustein B (zweistufiger Kuppel-Suchknoten): Stufe-1-Wahl (Kachel+Slot),
    /// die noch auf ihre Stufe-2-Rotation wartet. `None`, solange kein
    /// Kuppel-Zug im Gange ist. Reset bei `Action::ChooseDomeRotation`
    /// (Wahl abgeschlossen) und beim Rundenwechsel.
    pub pending_dome_choice: Option<PendingDomeChoice>,

    /// Weg A (`PREREG_moon_stack_order.md` par.12.2 Punkt 1): anhaengige
    /// Mondstapel-Reihenfolge nach einem Sonnenzug aus einer kleinen Fabrik.
    /// `None` = nichts anhaengig, und genau das ist der Bestand: das Feld
    /// wird NUR gesetzt, wenn [`GameState::extended_action_nodes`] fuer den
    /// ziehenden Spieler an ist (siehe `game::moon_order_node_applies`).
    /// Reset beim letzten `Action::ChooseMoonTop`.
    pub pending_moon_order: Option<PendingMoonOrder>,

    /// R3 (`PREREG_dome_return_order.md` par.12.1): anhaengige Wahl der
    /// Rueckgabe-Reihenfolge, eingehaengt zwischen `ChooseDrawStackSlot` und
    /// `ChooseDomeRotation`. Gleiches Tor wie `pending_moon_order`; Reset beim
    /// `Action::ChooseReturnFirst`.
    pub pending_return_order: Option<PendingReturnOrder>,

    /// Tor der beiden zusaetzlichen Entscheidungsknoten, JE SPIELER
    /// (`PREREG_moon_stack_order.md` par.12.6 Bauvorgabe 1, Regel
    /// `project_2d_encoder_must_be_additive`): `true` nur fuer eine Seite,
    /// deren Netz einen Policy-Kopf mit mindestens
    /// [`crate::net_mcts::NUM_ACTIONS`] Ausgaengen hat (414). Ein 406er-Netz
    /// und JEDE Heuristik-Seite stehen auf `false` -- dort ist
    /// `drafting_actions`/`apply_drafting` Zeile fuer Zeile der Bestand
    /// (kanonische Mondreihenfolge, Rueckgabe nach `return_order_mode`).
    ///
    /// JE SPIELER und nicht global, weil eine Arena ein 414er- gegen ein
    /// 406er-Netz stellen kann: der Knoten gehoert dem Spieler, der den Zug
    /// macht, und in der Suche der Gegenseite wird der Gegner so modelliert,
    /// wie er wirklich spielt.
    ///
    /// Gesetzt wird das Feld an GENAU EINER Stelle
    /// (`self_play::unified_game_loop`, aus `PlayerLoopConfig::tiling_net`);
    /// der GUI-/Referee-/Replay-Pfad setzt es nicht und bleibt damit
    /// bitidentisch.
    pub extended_action_nodes: [bool; NUM_PLAYERS],

    /// K2-Tor JE SPIELER (Anker-Variante A, `PREREG_entity_search_generations.md`
    /// par.3, Nutzer 2026-11-30): `true` = der Stapelzug dieses Spielers hat den
    /// eigenen Zug `Action::StopDrawStack`, vor dem Aufhoeren sind die
    /// Vorderseiten verdeckt (Determinisierung, Netzeingang, UI-Sicht). `false`
    /// = Zeile fuer Zeile der alte zusammengelegte Wahlzug (Aufhoeren und
    /// Waehlen in `ChooseDrawStackSlot`). Gesetzt wie `extended_action_nodes`
    /// fuer Netz-Seiten mit dem neuen Code (`self_play::unified_game_loop`,
    /// `py.rs`, `batch_env.rs`), im GUI zusaetzlich fuer den menschlichen
    /// Sitz (`py.rs::set_stack_stop_node`). Heuristik-Seiten und Sitze mit
    /// eingefrorenen Workern (`referee.rs`) bleiben `false`. Wie
    /// `extended_action_nodes` keine Spielregel, sondern Konfiguration:
    /// `state_to_json` schreibt es nicht, `state_to_json_exact` schon.
    pub stack_stop_node: [bool; NUM_PLAYERS],

    /// Klasse W des asymmetrischen Self-Plays (`PREREG_asymmetric_selfplay.md`
    /// par.2): Pin des laufenden erzwungenen Plattenzugs der Wuerfel-Seite.
    /// `None` ist der Bestand -- dann sind `drafting_actions` und
    /// `apply_drafting` Zeile fuer Zeile unveraendert. Wie
    /// `extended_action_nodes` KEIN Teil der Spielregeln, sondern der
    /// Erzeugungs-Konfiguration: `state_to_json` schreibt ihn nicht (Records
    /// und Netz-Eingabe unveraendert), `state_to_json_exact` nur, wenn er
    /// gesetzt ist.
    pub dome_dice_pin: Option<DomeDicePin>,

    pub scoring_tile_ids: Vec<usize>,

    pub round_number: u32,
    pub current_player: usize,
    pub first_player_next_round: usize,

    pub phase: Phase,
    pub log: Vec<String>,
    pub tiling_done: [bool; 2],
}

impl GameState {
    pub fn log_event(&mut self, msg: impl Into<String>) {
        self.log
            .push(format!("[R{}] {}", self.round_number, msg.into()));
    }

    pub fn active_player(&self) -> &PlayerBoard {
        &self.players[self.current_player]
    }
    pub fn switch_player(&mut self) {
        self.current_player = 1 - self.current_player;
    }

    pub fn all_factories_empty(&self) -> bool {
        self.factories.iter().all(|f| f.is_fully_empty()) && self.large_factory.is_empty()
    }

    /// Laenge des UNBEKANNTEN Praefix von `dome_tile_pool` (alles, was nicht
    /// von `dome_pool_known_blocks` abgedeckt ist). Saettigt bei 0, falls die
    /// Invariante verletzt waere -- der `debug_assert` in
    /// [`determinize_dome_pool`] macht den Bruch im Debug-Bau hoerbar, im
    /// Release-Bau bleibt das Verhalten definiert.
    pub fn dome_pool_unknown_prefix_len(&self) -> usize {
        let known: usize = self.dome_pool_known_blocks.iter().map(|b| b.len).sum();
        self.dome_tile_pool.len().saturating_sub(known)
    }

    /// Pflege VOR einem `dome_tile_pool.remove(0)` (Ziehen von oben).
    /// Ist das unbekannte Praefix leer, frisst die Ziehung die oberste
    /// Position des AELTESTEN bekannten Blocks; ein dadurch leerer Block
    /// faellt weg. Sonst schrumpft nur das Praefix, und nichts ist zu tun.
    pub fn note_dome_pool_draw_from_top(&mut self) {
        if self.dome_pool_unknown_prefix_len() > 0 {
            return;
        }
        if let Some(first) = self.dome_pool_known_blocks.first_mut() {
            first.len -= 1;
            if first.len == 0 {
                self.dome_pool_known_blocks.remove(0);
            }
        }
    }

    /// Pflege NACH einer Rueckgabe unter den Stapel: EIN Block je Rueckgabe,
    /// `len` = Zahl der zurueckgelegten Platten, `returner` = ziehender
    /// Spieler. Der Block landet am Vec-Ende, weil `push` die Platten ganz
    /// unter den Stapel legt (game.rs::execute_draw_from_stack).
    pub fn note_dome_pool_return(&mut self, len: usize, returner: usize) {
        if len == 0 {
            return;
        }
        self.dome_pool_known_blocks.push(KnownPoolBlock { len, returner });
    }

    /// Herkunft der i-ten gezogenen Platte: `true` = aus dem eigenen
    /// Rueckgabeblock des Ziehenden (K3). Fehlender Eintrag = unbekannt.
    pub fn drawn_plate_known(&self, i: usize) -> bool {
        self.pending_stack_draw_known.get(i).copied().unwrap_or(false)
    }

    /// K2/K3: sind die Vorderseiten der gezogenen Platten gerade verdeckt? Nur
    /// bei gesetztem Tor des Spielers am Zug, waehrend eines laufenden
    /// Stapelzugs und vor dem Aufhoeren. Bei Tor aus immer `false` (Bestand).
    pub fn stack_faces_hidden(&self) -> bool {
        !self.pending_stack_draw.is_empty()
            && self.stack_stop_node[self.current_player]
            && !self.stack_draw_stopped
            && self.pending_dome_choice.is_none()
            && self.pending_return_order.is_none()
    }

    /// `tile_id`s der gezogenen Platten, deren Vorderseite der Spieler am Zug
    /// gerade NICHT kennt (leer, solange [`GameState::stack_faces_hidden`]
    /// `false` ist). Bekannt sind nur Platten aus dem eigenen Rueckgabeblock.
    pub fn hidden_drawn_tile_ids(&self) -> Vec<usize> {
        if !self.stack_faces_hidden() {
            return Vec::new();
        }
        self.pending_stack_draw
            .iter()
            .enumerate()
            .filter(|(i, _)| !self.drawn_plate_known(*i))
            .map(|(_, t)| t.tile_id)
            .collect()
    }

    /// Bitmaske (Bit = `tile_id`) der gezogenen Platten, deren Vorderseite der
    /// Ziehende vor dem Aufhoeren kennt (K3). 0, solange die Vorderseiten
    /// nicht verdeckt sind -- nach dem Aufhoeren sind ohnehin alle offen.
    pub fn known_drawn_mask(&self) -> u32 {
        if !self.stack_faces_hidden() {
            return 0;
        }
        let mut m = 0u32;
        for (i, t) in self.pending_stack_draw.iter().enumerate() {
            if self.drawn_plate_known(i) && t.tile_id < 32 {
                m |= 1u32 << t.tile_id;
            }
        }
        m
    }

    /// Herkunft der OBERSTEN Platte von `dome_tile_pool` (Pflege wie
    /// [`GameState::note_dome_pool_draw_from_top`]): `None` = unbekanntes
    /// Praefix oder leerer Pool, sonst der `returner` des aeltesten bekannten
    /// Blocks. Spiegel von `batch_env.rs::top_of_pool_returner`.
    pub fn dome_pool_top_returner(&self) -> Option<usize> {
        if self.dome_tile_pool.is_empty() || self.dome_pool_unknown_prefix_len() > 0 {
            return None;
        }
        self.dome_pool_known_blocks.first().map(|b| b.returner)
    }

    /// Ende eines Stapelzugs: gezogene Platten, ihre Herkunft und das
    /// Aufhoeren-Flag zuruecksetzen (Wahl ausgefuehrt, Rundenwechsel).
    pub fn clear_stack_draw_meta(&mut self) {
        self.pending_stack_draw_known.clear();
        self.stack_draw_stopped = false;
    }

    /// Alles wieder unbekannt (Spielaufbau, Neuaufbau des Pools, volles
    /// Mischen ausserhalb der Determinisierung).
    pub fn forget_dome_pool_knowledge(&mut self) {
        self.dome_pool_known_blocks.clear();
    }
}

/// Prueffunktion zur Invariante von [`GameState::dome_pool_known_blocks`]:
/// jede Blocklaenge > 0, jeder `returner` ein gueltiger Spielerindex, Summe
/// der Laengen <= Poolgroesse. Gedacht fuer `debug_assert!` an den
/// Pflegestellen und fuer Tests.
pub fn dome_pool_knowledge_is_consistent(state: &GameState) -> bool {
    let n_players = state.players.len();
    let mut sum = 0usize;
    for b in &state.dome_pool_known_blocks {
        if b.len == 0 || b.returner >= n_players {
            return false;
        }
        sum += b.len;
    }
    sum <= state.dome_tile_pool.len()
}

/// Determinisierung des Kuppelstapels AUS SICHT EINES SPIELERS
/// (PREREG_dome_stack_information_sets.md par.7 Variante A). Ersetzt das
/// fruehere `state.dome_tile_pool.shuffle(rng)` an den Suchstellen:
///
/// * das unbekannte Praefix wird voll gemischt (dort weiss niemand etwas),
/// * jeder Block mit `returner == viewer` bleibt UNVERAENDERT -- der Spieler
///   hat diese Reihenfolge selbst gewaehlt und kennt sie (par.4),
/// * fremde Bloecke (K8, 2026-11-30): der Beobachter kennt je Block nur Lage,
///   Laenge und Typ-Multimenge (Rueckseiten). Die Designs aller fremden
///   Bloecke, des unbekannten Praefix und der fuer ihn verdeckten gezogenen
///   Platten bilden EINE unbekannte Menge, die typtreu neu verteilt wird; die
///   Typ-Reihenfolge innerhalb jedes fremden Blocks wird gemischt
///   ([`redistribute_unknown_designs`]). Bis K8 blieb hier die echte
///   Design-Menge des Blocks stehen (Begruendung "die Fronten lagen offen"),
///   ein Orakel der Suche.
///
/// `viewer == None` heisst "kein Spieler blickt hier" (Diagnose- und
/// Label-Rollouts, die einen Wert fuer BEIDE Spieler liefern, siehe
/// round_transition_deep.rs::simulate_one_round). Seit 2026-11-30 (Folge-
/// auftrag zu K8): JEDER Block gilt dann als fremd, seine Designs werden wie
/// im K8-Zweig typtreu mit dem unbekannten Praefix neu verteilt, Laenge und
/// Typ-Multimenge je Block bleiben. Begruendung: ein Block-Design kennt nur
/// sein Rueckleger, der andere Spieler nur die Rueckseiten. Fuer einen Wert,
/// der beide Seiten zugleich bewertet, ist darum KEINE Block-Designmenge
/// gemeinsames Wissen; die Schnittmenge beider Informationsmengen ist
/// "Lage, Laenge, Typen". Vorher wurde jeder Block nur in sich permutiert,
/// seine echte Design-Menge blieb stehen (ein mildes Orakel fuer beide
/// Seiten).
///
/// **RNG-Vertrag:** ist `dome_pool_known_blocks` leer (Bestandsfall), ist der
/// RNG-Verbrauch identisch zum alten `shuffle` -- dieselbe eine
/// `shuffle`-Anwendung auf denselben vollen Slice. Erst bekannte Bloecke
/// veraendern Verbrauch und Ergebnis; genau das ist der beabsichtigte
/// Korrektheits-Fix (par.8). Mit `viewer = Some(v)` und nur eigenen Bloecken
/// ist der K8-Zweig unbetreten; ohne verdeckte gezogene Platten sind
/// Verbrauch und Ergebnis dann Byte fuer Byte der Stand vor K8. Mit verdeckten
/// gezogenen Platten mischt der K2-Zweig seit 2026-11-30 den Rest ein zweites
/// Mal (Typfolge-Bias, [`redistribute_hidden_drawn_plates`]).
///
/// **Oberste Platte (P.10, 2026-09-13):** der Typ an Position 0 ist oeffentlich
/// (`dome_stack_top_type`) und wird nach dem Mischen wiederhergestellt
/// ([`restore_top_plate_type`]); die Reihenfolge ist damit nicht mehr
/// byte-identisch zum alten `shuffle`, wenn das Mischen eine Platte anderen
/// Typs nach oben gebracht hatte. Seit K9 (2026-12-01) kostet genau dieser
/// Fall RNG: die oberste Platte wird gleichverteilt unter dem Typ gezogen und
/// der Rest des Segments neu gemischt ([`condition_top_plate_type`]); passt der
/// Typ nach dem Mischen schon, bleibt der Verbrauch der alte. Der Diagnose-Rueckfall
/// `MOSAIC_DOME_POOL_KNOWLEDGE=0` (Vollmischung) bleibt davon ABSICHTLICH
/// unberuehrt, er reproduziert den PRE-Stand der Prereg.
/// `MOSAIC_DOME_POOL_KNOWLEDGE` -- Default AN (Variante A der Kuppelstapel-Prereg,
/// 2026-09-10). `=0` schaltet auf die alte Vollmischung zurueck; NUR fuer den
/// PRE/POST-Vergleich der Prereg gedacht, nicht fuer Erzeugung oder Arena.
pub fn dome_pool_knowledge_enabled() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        std::env::var("MOSAIC_DOME_POOL_KNOWLEDGE")
            .map(|v| v.is_empty() || v != "0")
            .unwrap_or(true)
    })
}

pub fn determinize_dome_pool<R: Rng + ?Sized>(
    state: &mut GameState,
    viewer: Option<usize>,
    rng: &mut R,
) {
    debug_assert!(
        dome_pool_knowledge_is_consistent(state),
        "determinize_dome_pool: dome_pool_known_blocks inkonsistent (Bloecke {:?}, Pool {})",
        state.dome_pool_known_blocks,
        state.dome_tile_pool.len()
    );
    if !dome_pool_knowledge_enabled() {
        // Diagnose-Rueckfall (MOSAIC_DOME_POOL_KNOWLEDGE=0): Vollmischung wie vor
        // Variante A, damit PRE- und POST-Lauf der Prereg (par.12/par.15a) auf
        // DEMSELBEN Wheel und denselben exakten Zustaenden verglichen werden
        // koennen. Die Bloecke bleiben erhalten, sie werden nur nicht beachtet.
        state.dome_tile_pool.shuffle(rng);
        return;
    }
    // P.10 (Sichtinventur 2026-09-13, PREREG_stack_top_feature.md par.15): die
    // Rueckseite der OBERSTEN Platte (Position 0, `dome_stack_top_type`) ist
    // fuer beide Spieler jederzeit sichtbar. Ihr Typ wird vor dem Mischen
    // festgehalten und danach wiederhergestellt -- sonst wuerfelt jede
    // Determinisierung ein oeffentliches Merkmal neu.
    let top_special_before = state.dome_tile_pool.first().map(|t| t.is_special_type());
    let prefix_len = state.dome_pool_unknown_prefix_len();
    // K2/K3 (`PREREG_entity_search_generations.md` par.2.2 Leck (b)): vor dem
    // Aufhoeren kennt der Ziehende von den gezogenen Platten nur die
    // Rueckseiten (Typ), ausser denen aus seinem eigenen Rueckgabeblock. Die
    // unbekannten gezogenen Platten gehoeren darum zur unbekannten Menge und
    // werden ZUSAMMEN mit dem unbekannten Praefix neu verteilt, je gezogener
    // Position typtreu. Ohne solche Platten (leerer `pending_stack_draw`, Tor
    // aus, nach dem Aufhoeren) ist der Zweig unbetreten und der RNG-Verbrauch
    // Byte fuer Byte der Bestand.
    let hidden_positions = hidden_drawn_positions(state, viewer);
    // K8 (`PREREG_entity_search_generations.md` par.10.4 F1): sobald es aus
    // Sicht des Blickenden einen FREMDEN Block gibt, laeuft die ganze
    // unbekannte Menge ueber einen eigenen Zweig. Ohne fremde Bloecke bleibt
    // alles darunter Byte fuer Byte der Bestand.
    // `viewer = None`: jeder Block ist fremd (siehe Doc-Kommentar).
    let has_unknown_block = match viewer {
        Some(v) => state.dome_pool_known_blocks.iter().any(|b| b.returner != v),
        None => !state.dome_pool_known_blocks.is_empty(),
    };
    if has_unknown_block {
        let first_block_end = state
            .dome_pool_known_blocks
            .first()
            .map(|b| (prefix_len + b.len).min(state.dome_tile_pool.len()))
            .unwrap_or(prefix_len);
        redistribute_unknown_designs(state, viewer, &hidden_positions, prefix_len, rng);
        restore_top_plate_type(state, top_special_before, prefix_len, first_block_end, rng);
        return;
    }
    if hidden_positions.is_empty() {
        state.dome_tile_pool[..prefix_len].shuffle(rng);
    } else {
        redistribute_hidden_drawn_plates(state, &hidden_positions, prefix_len, rng);
    }
    let mut start = prefix_len;
    let mut first_block_end = prefix_len;
    for i in 0..state.dome_pool_known_blocks.len() {
        let block = state.dome_pool_known_blocks[i];
        let end = (start + block.len).min(state.dome_tile_pool.len());
        if i == 0 {
            first_block_end = end;
        }
        if Some(block.returner) != viewer {
            state.dome_tile_pool[start..end].shuffle(rng);
        }
        start = end;
    }
    restore_top_plate_type(state, top_special_before, prefix_len, first_block_end, rng);
}

/// Positionen in `pending_stack_draw`, deren Vorderseite der Blickende vor dem
/// Aufhoeren NICHT kennt. Nur der Ziehende selbst (`viewer` = Spieler am Zug)
/// kennt die Platten aus seinem eigenen Rueckgabeblock; jeder andere Blick
/// (Gegner, `None`) kennt keine. Leer, solange die Vorderseiten nicht verdeckt
/// sind ([`GameState::stack_faces_hidden`]).
pub(crate) fn hidden_drawn_positions(state: &GameState, viewer: Option<usize>) -> Vec<usize> {
    if !state.stack_faces_hidden() {
        return Vec::new();
    }
    let drawer_views = viewer == Some(state.current_player);
    (0..state.pending_stack_draw.len())
        .filter(|&i| !(drawer_views && state.drawn_plate_known(i)))
        .collect()
}

/// Verteilt die unbekannten gezogenen Platten und das unbekannte Praefix neu:
/// die Vereinigung beider wird KANONISCH (nach `tile_id`) sortiert, dann
/// gemischt; jede verdeckte gezogene Position bekommt die erste Platte
/// GLEICHEN Typs aus der gemischten Folge (die Rueckseite ist oeffentlich),
/// der Rest wird ein ZWEITES Mal gemischt und bildet das neue Praefix
/// (seit 2026-11-30: die Entnahme "erste Platte des Typs" verzerrt die
/// Typfolge des Rests, Herleitung bei [`redistribute_unknown_designs`]). Die kanonische
/// Sortierung macht das Ergebnis unabhaengig davon, welche der Platten
/// gezogen war und welche im Praefix lag (Zwillingstest
/// `twin_states_differing_in_hidden_drawn_plate_determinize_alike`).
fn redistribute_hidden_drawn_plates<R: Rng + ?Sized>(
    state: &mut GameState,
    hidden_positions: &[usize],
    prefix_len: usize,
    rng: &mut R,
) {
    let mut combined: Vec<DomeTile> = state.dome_tile_pool.drain(..prefix_len).collect();
    for &i in hidden_positions {
        combined.push(state.pending_stack_draw[i].clone());
    }
    combined.sort_by_key(|t| t.tile_id);
    combined.shuffle(rng);
    for &i in hidden_positions {
        let want_special = state.pending_stack_draw[i].is_special_type();
        // Es gibt immer eine typgleiche Platte: die urspruengliche Platte
        // dieser Position liegt selbst in `combined`, und jede Position nimmt
        // genau eine Platte ihres Typs heraus.
        let pos = combined
            .iter()
            .position(|t| t.is_special_type() == want_special)
            .expect("typgleiche Platte muss in der verdeckten Menge liegen");
        state.pending_stack_draw[i] = combined.remove(pos);
    }
    debug_assert_eq!(combined.len(), prefix_len, "Praefixlaenge muss erhalten bleiben");
    combined.shuffle(rng);
    state.dome_tile_pool.splice(0..0, combined);
}

/// K8: verteilt aus Sicht von `viewer` ALLE ihm unbekannten Designs neu, wenn
/// es mindestens einen fremden Block gibt (`returner != viewer`; bei
/// `viewer = None` ist jeder Block fremd).
///
/// Unbekannte Menge U = Platten des unbekannten Praefix + Platten aller
/// fremden Bloecke + verdeckte gezogene Platten (`hidden_positions`). U wird
/// KANONISCH (nach `tile_id`) sortiert und dann gemischt; damit haengt das
/// Ergebnis nur von U als Menge und von den oeffentlichen Typen der Positionen
/// ab, nicht davon, welches Design wo lag (Zwillingstests in
/// `stack_stop_tests.rs`, Abschnitt K8). Danach, ohne Zuruecklegen:
///
/// 1. jede verdeckte gezogene Position nimmt die erste Platte ihres Typs aus U
///    (Rueckseite oeffentlich, wie in [`redistribute_hidden_drawn_plates`]);
/// 2. jeder fremde Block (von oben nach unten) nimmt so viele Spezial- und
///    Wildplatten aus U, wie er Rueckseiten hat (Laenge und Typ-Multimenge
///    sind oeffentlich), und wird dann gemischt (die Reihenfolge kennt nur
///    der Rueckleger);
/// 3. der Rest von U wird gemischt und ist das neue Praefix (Laenge und damit
///    Typ-Multimenge des Praefix bleiben). Das zweite Mischen ist noetig, weil
///    die Entnahme "erste Platte des Typs" die Typfolge des Rests verzerrt
///    (bei U = Permutation von {S, S, W} und Entnahme eines S liegt S im Rest
///    zu 1/3 vorn, nicht zu 1/2; Herleitung, nicht gemessen).
///
/// Eigene Bloecke und bekannte gezogene Platten bleiben unberuehrt. Den Typ
/// der obersten Platte stellt der Aufrufer danach wieder her.
fn redistribute_unknown_designs<R: Rng + ?Sized>(
    state: &mut GameState,
    viewer: Option<usize>,
    hidden_positions: &[usize],
    prefix_len: usize,
    rng: &mut R,
) {
    let pool_len = state.dome_tile_pool.len();
    let mut foreign_ranges: Vec<std::ops::Range<usize>> = Vec::new();
    let mut start = prefix_len.min(pool_len);
    for b in &state.dome_pool_known_blocks {
        let end = (start + b.len).min(pool_len);
        if Some(b.returner) != viewer {
            foreign_ranges.push(start..end);
        }
        start = end;
    }

    let mut unknown: Vec<DomeTile> = state.dome_tile_pool[..prefix_len.min(pool_len)].to_vec();
    for r in &foreign_ranges {
        unknown.extend(state.dome_tile_pool[r.clone()].iter().cloned());
    }
    for &i in hidden_positions {
        unknown.push(state.pending_stack_draw[i].clone());
    }
    unknown.sort_by_key(|t| t.tile_id);
    unknown.shuffle(rng);

    // Es gibt immer genug Platten jedes Typs: jede Position gibt ihre eigene
    // Platte in U ab und nimmt genau eine ihres Typs heraus.
    fn take_of_type(unknown: &mut Vec<DomeTile>, want_special: bool) -> DomeTile {
        let pos = unknown
            .iter()
            .position(|t| t.is_special_type() == want_special)
            .expect("typgleiche Platte muss in der unbekannten Menge liegen");
        unknown.remove(pos)
    }

    for &i in hidden_positions {
        let want_special = state.pending_stack_draw[i].is_special_type();
        state.pending_stack_draw[i] = take_of_type(&mut unknown, want_special);
    }

    for r in &foreign_ranges {
        let n_special = state.dome_tile_pool[r.clone()].iter().filter(|t| t.is_special_type()).count();
        let n_wild = r.len() - n_special;
        let mut block: Vec<DomeTile> = Vec::with_capacity(r.len());
        for _ in 0..n_special {
            block.push(take_of_type(&mut unknown, true));
        }
        for _ in 0..n_wild {
            block.push(take_of_type(&mut unknown, false));
        }
        block.shuffle(rng);
        for (k, t) in block.into_iter().enumerate() {
            state.dome_tile_pool[r.start + k] = t;
        }
    }

    debug_assert_eq!(unknown.len(), prefix_len.min(pool_len), "Praefixlaenge muss erhalten bleiben");
    unknown.shuffle(rng);
    state.dome_tile_pool.splice(0..prefix_len.min(pool_len), unknown);
}

/// Stellt nach einer Determinisierung den TYP der obersten Platte wieder her
/// (P.10). Gearbeitet wird nur im Segment, das Position 0 enthaelt
/// (unbekanntes Praefix, sonst der erste bekannte Block): so bleiben
/// Blockgrenzen und Typ-Multimengen der Bloecke unangetastet, und weil die
/// Determinisierung die Typ-Multimenge dieses Segments erhaelt (auch im
/// K8-Zweig), gibt es dort immer eine typgleiche Platte. Verteilung und
/// RNG-Vertrag: [`condition_top_plate_type`].
fn restore_top_plate_type<R: Rng + ?Sized>(
    state: &mut GameState,
    top_special_before: Option<bool>,
    prefix_len: usize,
    first_block_end: usize,
    rng: &mut R,
) {
    let Some(want_special) = top_special_before else {
        return;
    };
    let segment_end = if prefix_len > 0 { prefix_len } else { first_block_end };
    condition_top_plate_type(state, want_special, segment_end, rng);
}

/// K9 (`PREREG_entity_search_generations.md` par.3, Nachtrag Regel-Abgleich):
/// bedingt ein gleichverteilt gemischtes Segment `dome_tile_pool[..segment_end]`
/// auf den oeffentlichen Typ der obersten Platte.
///
/// Liegt oben schon eine Platte des gewuenschten Typs, bleibt alles stehen:
/// eine gleichverteilte Permutation, bedingt auf "oben Typ T", ist genau
/// gleichverteilt unter den Permutationen mit T oben. Sonst wird die oberste
/// Platte GLEICHVERTEILT unter den Platten des Typs im Segment gezogen, nach
/// oben getauscht, und der Rest des Segments (`1..segment_end`) wird neu
/// gemischt. Beide Zweige liefern dieselbe bedingte Verteilung, die Mischung
/// also auch. Vor K9 tauschte der Fehlzweig mit der ERSTEN typgleichen Platte
/// und mischte nicht neu; die vorher oberste Platte (Gegentyp) landete dadurch
/// zu oft auf Platz 2 (Test `k9_top_plate_conditioning_matches_conditional_uniform`).
///
/// **RNG-Vertrag:** passt der Typ schon, kein Verbrauch. Im Fehlzweig genau ein
/// `random_range` (Wahl der obersten Platte) und ein `shuffle` des Rests.
/// Gibt `false` zurueck, wenn das Segment leer ist oder keine Platte des Typs
/// enthaelt (dann bleibt alles stehen).
pub(crate) fn condition_top_plate_type<R: Rng + ?Sized>(
    state: &mut GameState,
    want_special: bool,
    segment_end: usize,
    rng: &mut R,
) -> bool {
    condition_top_plate_type_in(&mut state.dome_tile_pool, want_special, segment_end, rng)
}

/// [`condition_top_plate_type`] auf einer blossen Plattenfolge (fuer
/// `serialize::json_to_state`, das den Pool vor dem Zustand baut).
pub(crate) fn condition_top_plate_type_in<R: Rng + ?Sized>(
    pool: &mut [DomeTile],
    want_special: bool,
    segment_end: usize,
    rng: &mut R,
) -> bool {
    let end = segment_end.min(pool.len());
    if end == 0 {
        return false;
    }
    if pool[0].is_special_type() == want_special {
        return true;
    }
    let candidates: Vec<usize> = (0..end).filter(|&i| pool[i].is_special_type() == want_special).collect();
    if candidates.is_empty() {
        return false;
    }
    let idx = candidates[rng.random_range(0..candidates.len())];
    pool.swap(0, idx);
    pool[1..end].shuffle(rng);
    true
}

// ── Setup-Helfer ─────────────────────────────────────────────────────────────

fn draw_with_refill<R: Rng + ?Sized>(
    n: usize,
    bag: &mut Bag,
    tower: &mut Tower,
    rng: &mut R,
) -> Vec<TileColor> {
    let mut drawn = bag.draw(n);
    if drawn.len() < n && !tower.is_empty() {
        bag.refill_from_tower(tower, rng);
        drawn.extend(bag.draw(n - drawn.len()));
    }
    drawn
}

fn fill_large_factory<R: Rng + ?Sized>(
    large_factory: &mut LargeFactory,
    bag: &mut Bag,
    tower: &mut Tower,
    rng: &mut R,
) {
    // R3 (Regelbuch S.3/S.10). K10 (`PREREG_entity_search_generations.md`
    // par.3, Nachtrag Regel-Abgleich; Nutzer 2026-12-01 zu Q7): der
    // Einfarben-Rueckfall gilt NUR, wenn Beutel UND Turm zusammen keine zwei
    // Farben liefern koennen. Erst pruefen, dann ziehen:
    //  1. Farben in Beutel und Turm zusammen < 2 -> Rueckfall (wie bisher).
    //  2. Hat der Beutel allein nur eine Farbe und mindestens n Fliesen, wird
    //     der Turm vor dem ersten Zug in den Beutel gemischt. Sonst erreicht
    //     `draw_with_refill` den Turm nie (er zapft ihn nur an, wenn der
    //     Beutel allein nicht mehr n Fliesen hat) -- das war der Grund des
    //     Self-Play-Haengers vom 2026-07-22 (hang_dump_15024.txt), den die
    //     fruehere Vorpruefung mit einem Rueckfall statt mit dem Turm loeste.
    //  3. Danach liegen zwei Farben im Ziehbereich, und die Wiederholung
    //     endet mit Wahrscheinlichkeit 1. Vor K10 gab die Schleife nach 20
    //     Fehlversuchen auf (HERLEITUNG: bei 29 Rot + 1 Blau rund 2,6 Prozent
    //     je Fuellung, 0,833^20).
    let n = TILES_PER_LARGE_FACTORY;
    let distinct_upto_two = |tiles: &mut dyn Iterator<Item = TileColor>| -> usize {
        let mut seen: Vec<TileColor> = Vec::new();
        for t in tiles {
            if !seen.contains(&t) {
                seen.push(t);
                if seen.len() >= 2 {
                    break;
                }
            }
        }
        seen.len()
    };
    let colors_total = distinct_upto_two(&mut bag.tiles.iter().chain(tower.tiles.iter()).copied());
    if colors_total < 2 {
        large_factory.sun_tiles = draw_with_refill(n, bag, tower, rng);
        large_factory.monochrome_fallback = true;
        if large_factory.sun_tiles.is_empty() {
            // Gar keine Fliesen mehr im Spiel-Vorrat: der Marker wäre über
            // keinen Zug mehr nehmbar (weder Sonne noch Mond) und würde
            // `is_empty()` dauerhaft blockieren -- defensiv entfernen,
            // `first_player_next_round` bleibt beim bisherigen Halter.
            large_factory.has_first_player_marker = false;
        }
        return;
    }
    if bag.tiles.len() >= n && distinct_upto_two(&mut bag.tiles.iter().copied()) < 2 {
        bag.refill_from_tower(tower, rng);
    }
    // Sicherheitsdeckel, kein Regelersatz: er greift nachweislich nie, solange
    // zwei Farben im Ziehbereich liegen (HERLEITUNG: liegt mindestens eine
    // Fliese jeder von zwei Farben unter m <= 100 Fliesen, ist ein Zug von 5
    // mit Wahrscheinlichkeit >= 5/m >= 0,05 zweifarbig; 0,95^10000 < 1e-200).
    // Liegen insgesamt weniger als n Fliesen vor, liefert schon der erste Zug
    // alle, also beide Farben.
    const MAX_REDRAW_ATTEMPTS: u32 = 10_000;
    let mut attempts: u32 = 0;
    loop {
        let tiles = draw_with_refill(n, bag, tower, rng);
        // mindestens 2 verschiedene Farben?
        let mut distinct: Vec<_> = Vec::new();
        for &t in &tiles {
            if !distinct.contains(&t) {
                distinct.push(t);
            }
        }
        if distinct.len() >= 2 {
            large_factory.sun_tiles = tiles;
            return;
        }
        attempts += 1;
        if attempts >= MAX_REDRAW_ATTEMPTS {
            large_factory.sun_tiles = tiles;
            large_factory.monochrome_fallback = true;
            return;
        }
        // Alle gleiche Farbe → zurück in den Beutel, neu mischen.
        bag.tiles.extend(tiles);
        bag.tiles.shuffle(rng);
    }
}

/// Diagnose-Knopf fuer die Versorgungs-Deckenprobe, Default **aus**.
/// Siehe `evaluations/PREREG_placement_side.md` Abschnitt 10.
fn volle_versorgung() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        std::env::var("MOSAIC_VOLLE_VERSORGUNG")
            .map(|v| v.trim() == "1" || v.trim().eq_ignore_ascii_case("true"))
            .unwrap_or(false)
    })
}

fn fill_factories<R: Rng + ?Sized>(
    factories: &mut [Factory],
    large_factory: &mut LargeFactory,
    bag: &mut Bag,
    tower: &mut Tower,
    rng: &mut R,
    mut bonus_pool: Option<&mut Vec<BonusChip>>,
) {
    // Regelbuch-Audit O1 (Nutzer-Entscheid 2026-08-06): das Original
    // (Regelbuch S. 3 + S. 10) befuellt ZUERST die grosse Manufaktur, DANN
    // die kleinen -- vorher stand die grosse hier am Ende. Der Unterschied
    // wirkt nur bei Vorratsknappheit (Beutel+Turm < 21, in R4/R5 real
    // erreichbar, weil Kuppel-Fliesen den Kreislauf dauerhaft verlassen):
    // jetzt bekommt die grosse Fabrik garantiert ihre 5 Fliesen und die
    // kleinen laufen leer, nicht umgekehrt.
    // DECKENPROBE (Nutzer-Aufbau 2026-08-12: *"etwas in der art alle steine
    // verfuegbar, kein gegner. was macht das netz und der solver dann"*).
    // `MOSAIC_VOLLE_VERSORGUNG=1` befuellt die Fabriken deterministisch aus dem
    // vollen Farbkreis statt aus Beutel und Turm -- damit fehlt dem Netz NIE eine
    // Farbe, und der Gegner wird fuer die VERFUEGBARKEIT gegenstandslos (er zieht
    // weiter Steine, aber nichts erschoepft). Das ersetzt einen echten
    // Solo-Modus, der `NUM_PLAYERS` (Kompilierzeit-Konstante) antasten muesste.
    //
    // Eine kleine Fabrik traegt 4 Fliesen (`TILES_PER_SMALL_FACTORY`), es gibt
    // aber 5 Farben -- "alle verfuegbar" gilt also UEBER die Fabriken hinweg:
    // jede bekommt einen um ihren Index versetzten Ausschnitt des Farbkreises,
    // sodass in jeder Runde jede Farbe mehrfach vorkommt.
    //
    // KEIN Messpfad im Bestand: Default aus, dann laeuft der Originalcode
    // unveraendert. Dies ist ein DIAGNOSE-Knopf, kein Spielparameter -- eine
    // Partie damit ist nicht regelkonform und darf nie in ein Gating oder einen
    // Trainingskorpus geraten.
    if volle_versorgung() {
        let farben = crate::tile::TileColor::NORMAL;
        large_factory.sun_tiles = (0..TILES_PER_LARGE_FACTORY)
            .map(|i| farben[i % farben.len()])
            .collect();
        for (fi, factory) in factories.iter_mut().enumerate() {
            factory.sun_tiles = (0..TILES_PER_SMALL_FACTORY)
                .map(|i| farben[(fi + i) % farben.len()])
                .collect();
            factory.moon_stacks.clear();
            factory.bonus_chip_revealed = false;
            if let Some(pool) = bonus_pool.as_deref_mut() {
                factory.bonus_chip = pool.pop();
            }
        }
        return;
    }
    fill_large_factory(large_factory, bag, tower, rng);
    for factory in factories.iter_mut() {
        factory.sun_tiles.clear();
        factory.moon_stacks.clear();
        factory.bonus_chip_revealed = false;
        factory.sun_tiles = draw_with_refill(TILES_PER_SMALL_FACTORY, bag, tower, rng);
        if let Some(pool) = bonus_pool.as_deref_mut() {
            factory.bonus_chip = pool.pop();
        }
        // R4 (Regelbuch S.10): bleibt eine kleine Manufaktur bei der
        // Rundenvorbereitung ohne Fliesen (Beutel+Turm erschöpft), wird ihr
        // Bonusplättchen sofort aufgedeckt -- sonst würde
        // `reveal_chip_if_empty` nie feuern und die Fabrik gälte nie als
        // abgeräumt (Deadlock in check_drafting_complete).
        if factory.is_fully_empty() {
            factory.bonus_chip_revealed = true;
        }
    }
}

// ── Öffentliche Setup-Funktionen ─────────────────────────────────────────────

/// Erstellt einen vollständig initialisierten Spielzustand für eine neue Partie.
pub fn setup_new_game<R: Rng + ?Sized>(
    player_names: [String; NUM_PLAYERS],
    first_player: usize,
    rng: &mut R,
) -> GameState {
    let mut bag = Bag::full(rng);
    let mut tower = Tower::default();

    let mut players: Vec<PlayerBoard> = player_names
        .into_iter()
        .enumerate()
        .map(|(i, name)| PlayerBoard::new(i, name))
        .collect();

    // Fabriken + je 1 verdeckter Bonus-Chip aus dem gemischten Pool.
    let mut bonus_pool = build_bonus_chip_pool();
    bonus_pool.shuffle(rng);
    let mut factories: Vec<Factory> = (0..NUM_SMALL_FACTORIES)
        .map(|i| Factory::new(i + 1))
        .collect();
    for factory in factories.iter_mut() {
        factory.bonus_chip = bonus_pool.pop();
    }
    let mut large_factory = LargeFactory::default();
    // Chips bereits zugewiesen → fill ohne Pool (None), damit sie nicht überschrieben werden.
    fill_factories(&mut factories, &mut large_factory, &mut bag, &mut tower, rng, None);

    // Kuppelplatten mischen: 3 offen (G), Rest verdeckt (F).
    let mut all_dome = build_dome_tile_pool();
    all_dome.shuffle(rng);
    for p in players.iter_mut() {
        p.start_tile_pending = true;
    }
    let dome_display: Vec<DomeTile> = all_dome.drain(..3.min(all_dome.len())).collect();
    let dome_tile_pool = all_dome; // verbleibende 15

    let mut state = GameState {
        bag,
        tower,
        factories,
        large_factory,
        players,
        dome_tile_pool,
        // Spielaufbau: der Stapel ist frisch gemischt, niemand weiss etwas
        // ueber seine Reihenfolge.
        dome_pool_known_blocks: Vec::new(),
        dome_display,
        bonus_chip_pool: bonus_pool,
        pending_stack_draw: Vec::new(),
        pending_stack_draw_known: Vec::new(),
        stack_draw_stopped: false,
        pending_dome_choice: None,
        // Weg A / R3: zu Spielbeginn ist nichts anhaengig, und die beiden
        // Knoten sind fuer BEIDE Spieler aus -- eingeschaltet wird nur in
        // `self_play::unified_game_loop` je Seite mit 414er-Policy.
        pending_moon_order: None,
        pending_return_order: None,
        extended_action_nodes: [false; NUM_PLAYERS],
        // K2-Tor: zu Spielbeginn fuer beide aus (Bestand); eingeschaltet je
        // Seite wie `extended_action_nodes`.
        stack_stop_node: [false; NUM_PLAYERS],
        // Klasse W: gesetzt nur von `self_play::apply_forced_dome_move`.
        dome_dice_pin: None,
        scoring_tile_ids: Vec::new(),
        round_number: 1,
        current_player: first_player,
        first_player_next_round: first_player,
        phase: Phase::Drafting,
        log: Vec::new(),
        tiling_done: [false, false],
    };
    let starter = state.players[first_player].name.clone();
    state.log_event(format!("Spiel gestartet. {starter} beginnt."));
    state
}

/// Bereitet eine neue Runde vor (Fabriken neu befüllen, Marker/Tokens zurücksetzen).
pub fn setup_new_round<R: Rng + ?Sized>(state: &mut GameState, rng: &mut R) {
    state.round_number += 1;
    state.phase = Phase::Drafting;
    state.current_player = state.first_player_next_round;
    // Klasse W (Bauplan 4.1): ein Pin lebt nur innerhalb EINES Plattenzugs und
    // wird bei `ChooseDomeRotation` geloescht. Hier nur vorsorglich, damit er
    // unter keinen Umstaenden in eine neue Runde leckt. Bei `None` ein No-Op.
    state.dome_dice_pin = None;
    state.large_factory.reset_for_new_round();

    fill_factories(
        &mut state.factories,
        &mut state.large_factory,
        &mut state.bag,
        &mut state.tower,
        rng,
        Some(&mut state.bonus_chip_pool),
    );

    for p in state.players.iter_mut() {
        p.reset_dome_placements();
        p.holds_first_player_marker = false;
    }
    let starter = state.players[state.current_player].name.clone();
    let rn = state.round_number;
    state.log_event(format!("Runde {rn} beginnt. {starter} ist Startspieler."));
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn names() -> [String; 2] {
        ["Spieler 1".into(), "Spieler 2".into()]
    }

    #[test]
    fn fill_factories_scarcity_feeds_large_factory_first() {
        // Regelbuch-Audit O1 (Original S. 3/S. 10): bei Vorratsknappheit
        // bekommt die GROSSE Fabrik zuerst ihre 5 Fliesen, die kleinen
        // laufen leer -- nicht umgekehrt. Vorrat: nur 7 Fliesen, 2 Farben.
        let mut rng = StdRng::seed_from_u64(7);
        let mut bag = Bag { tiles: vec![TileColor::Blau; 4] };
        bag.tiles.extend(vec![TileColor::Rot; 3]);
        let mut tower = Tower { tiles: Vec::new() };
        let mut factories: Vec<Factory> = (0..4).map(Factory::new).collect();
        let mut large = LargeFactory::default();
        fill_factories(&mut factories, &mut large, &mut bag, &mut tower, &mut rng, None);
        assert_eq!(large.sun_tiles.len(), 5, "grosse Fabrik muss voll sein");
        let small_total: usize = factories.iter().map(|f| f.sun_tiles.len()).sum();
        assert_eq!(small_total, 2, "Rest (7-5=2) geht an die kleinen Fabriken");
    }

    #[test]
    fn setup_new_game_initial_counts() {
        let mut rng = StdRng::seed_from_u64(42);
        let s = setup_new_game(names(), 0, &mut rng);

        assert_eq!(s.factories.len(), 4);
        for f in &s.factories {
            assert_eq!(f.sun_tiles.len(), 4);
            assert!(f.bonus_chip.is_some());
        }
        assert_eq!(s.large_factory.sun_tiles.len(), 5);
        // große Fabrik: mind. 2 verschiedene Farben
        let mut distinct: Vec<_> = Vec::new();
        for &t in &s.large_factory.sun_tiles {
            if !distinct.contains(&t) {
                distinct.push(t);
            }
        }
        assert!(distinct.len() >= 2);

        assert_eq!(s.dome_display.len(), 3);
        assert_eq!(s.dome_tile_pool.len(), 15);
        assert_eq!(s.bonus_chip_pool.len(), 16); // 20 - 4 zugewiesen
        assert!(s.players.iter().all(|p| p.start_tile_pending));
        // Beutel: 65 - (4*4 + 5) = 44
        assert_eq!(s.bag.count(), 44);
        assert_eq!(s.current_player, 0);
        assert_eq!(s.round_number, 1);
    }

    #[test]
    fn new_round_refills_and_advances() {
        let mut rng = StdRng::seed_from_u64(7);
        let mut s = setup_new_game(names(), 0, &mut rng);
        s.first_player_next_round = 1;
        // Fabriken leeren, um echtes Neubefüllen zu sehen
        for f in s.factories.iter_mut() {
            f.sun_tiles.clear();
        }
        setup_new_round(&mut s, &mut rng);
        assert_eq!(s.round_number, 2);
        assert_eq!(s.current_player, 1);
        for f in &s.factories {
            assert_eq!(f.sun_tiles.len(), 4);
        }
        assert_eq!(s.large_factory.sun_tiles.len(), 5);
        assert!(s.large_factory.has_first_player_marker);
    }

    /// K10: schiefer Beutel (29 Rot + 1 Blau), leerer Turm. Vor K10 griff
    /// nach 20 einfarbigen Zuegen der Rueckfall (HERLEITUNG rund 2,6 Prozent je
    /// Fuellung, also bei 2.000 Seeds rund 50 Mal); jetzt nie. n = 2.000 Seeds.
    #[test]
    fn k10_skewed_bag_never_falls_back_to_monochrome() {
        for seed in 0u64..2_000 {
            let mut rng = StdRng::seed_from_u64(seed);
            let mut tiles = vec![TileColor::Rot; 29];
            tiles.push(TileColor::Blau);
            let mut bag = Bag { tiles };
            let mut tower = Tower::default();
            let mut lf = LargeFactory::default();
            fill_large_factory(&mut lf, &mut bag, &mut tower, &mut rng);
            assert!(!lf.monochrome_fallback, "seed {seed}: zwei Farben erreichbar, kein Rueckfall");
            assert_eq!(lf.sun_tiles.len(), 5);
            assert!(lf.sun_tiles.contains(&TileColor::Blau), "seed {seed}: Blau muss gezogen sein");
            assert_eq!(bag.tiles.len(), 25, "seed {seed}: Rest im Beutel");
        }

        // Zusammengelegt aus fill_large_factory_terminates_when_second_color_is_tower_only:
        // Regressionstest fuer den Nacht-Haenger (2026-07-22, hang_dump_15024.txt):
        // Beutel enthaelt >= TILES_PER_LARGE_FACTORY (5) Fliesen EINER Farbe,
        // die zweite Farbe existiert NUR im Turm. Frueher lief die
        // Redraw-Schleife endlos (der Turm wird nur angezapft, wenn der Beutel
        // allein < n Fliesen hat), danach griff der Einfarben-Rueckfall.
        // K10 (Nutzer 2026-12-01 zu Q7): der Turm zaehlt mit, zwei Farben
        // sind moeglich -> kein Rueckfall; der Turm wird vorher in den Beutel
        // gemischt, und die Funktion terminiert.
        for seed in 0u64..200 {
            let mut rng = StdRng::seed_from_u64(seed);
            let mut bag = Bag { tiles: vec![TileColor::Rot; 8] };
            let mut tower = Tower { tiles: vec![TileColor::Blau; 3] };
            let mut lf = LargeFactory::default();
            fill_large_factory(&mut lf, &mut bag, &mut tower, &mut rng);
            assert_eq!(lf.sun_tiles.len(), 5);
            assert!(!lf.monochrome_fallback, "seed {seed}: Turm-Farbe erreichbar, kein Rueckfall");
            assert!(lf.sun_tiles.contains(&TileColor::Rot) && lf.sun_tiles.contains(&TileColor::Blau), "seed {seed}");
            assert!(tower.tiles.is_empty(), "seed {seed}: Turm in den Beutel gemischt");
            assert_eq!(bag.tiles.len() + lf.sun_tiles.len(), 11, "seed {seed}: keine Fliese verloren");
        }
    }

    #[test]
    fn fill_large_factory_terminates_when_bag_underflows_and_tower_saves_diversity() {
        // Gegenprobe: Beutel hat WENIGER als n Fliesen -> der Refill-Pfad
        // zapft den Turm tatsächlich an, die zweite Farbe wird real gezogen,
        // kein Fallback nötig.
        let mut rng = StdRng::seed_from_u64(6);
        let mut bag = Bag { tiles: vec![TileColor::Rot; 2] };
        let mut tower = Tower { tiles: vec![TileColor::Blau; 6] };
        let mut lf = LargeFactory::default();
        fill_large_factory(&mut lf, &mut bag, &mut tower, &mut rng);
        assert_eq!(lf.sun_tiles.len(), 5);
        assert!(!lf.monochrome_fallback, "Turm-Refill macht 2 Farben real erreichbar -- kein Fallback nötig");
        let mut distinct: Vec<_> = Vec::new();
        for &t in &lf.sun_tiles {
            if !distinct.contains(&t) {
                distinct.push(t);
            }
        }
        assert!(distinct.len() >= 2);

        // Zusammengelegt aus fill_large_factory_monochrome_fallback_terminates:
        // R3 (Vollaudit 2026-07-21): liefern Beutel+Turm keine 2 Farben
        // mehr, wird die monochrome Befüllung akzeptiert (kein Endlos-Loop)
        // und `monochrome_fallback` gesetzt -- die Sonnen-Nahme vergibt
        // dann den Marker.
        let mut rng = StdRng::seed_from_u64(3);
        let mut bag = Bag { tiles: vec![TileColor::Rot; 6] };
        let mut tower = Tower::default();
        let mut lf = LargeFactory::default();
        fill_large_factory(&mut lf, &mut bag, &mut tower, &mut rng);
        assert_eq!(lf.sun_tiles.len(), 5);
        assert!(lf.sun_tiles.iter().all(|&t| t == TileColor::Rot));
        assert!(lf.monochrome_fallback);
        assert!(lf.has_first_player_marker);
        let (taken, rest, marker) = lf.take_from_sun(TileColor::Rot).unwrap();
        assert_eq!(taken.len(), 5);
        assert!(rest.is_empty());
        assert!(marker, "monochromer Fallback: Sonnen-Nahme vergibt den Marker");
        assert!(lf.is_empty());
    }

    #[test]
    fn fill_factories_reveals_chip_on_empty_factory() {
        // R4 (Vollaudit 2026-07-21): bleibt eine kleine Fabrik bei der
        // Rundenvorbereitung ohne Fliesen, wird ihr Chip sofort aufgedeckt.
        let mut rng = StdRng::seed_from_u64(4);
        let mut s = setup_new_game(names(), 0, &mut rng);
        // Beutel+Turm komplett leeren → Neubefüllung bleibt fliesenlos.
        s.bag.tiles.clear();
        s.tower.tiles.clear();
        setup_new_round(&mut s, &mut rng);
        for f in &s.factories {
            assert!(f.is_fully_empty());
            assert!(
                f.bonus_chip_revealed,
                "Chip einer leer gebliebenen Fabrik muss sofort aufgedeckt sein"
            );
        }
        // Große Fabrik: gar keine Fliesen mehr → Fallback greift, Marker
        // wird defensiv entfernt, damit is_empty() erreichbar bleibt.
        assert!(s.large_factory.monochrome_fallback);
        assert!(s.large_factory.is_empty());
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Kuppelstapel-Wissensstand (PREREG_dome_stack_information_sets.md par.7 A)
// ═══════════════════════════════════════════════════════════════════════════
#[cfg(test)]
mod dome_pool_knowledge_tests {
    use super::*;
    use rand::rngs::StdRng;
    #[allow(unused_imports)]
    use rand::RngExt as _;
    use rand::SeedableRng;

    fn names() -> [String; NUM_PLAYERS] {
        ["A".to_string(), "B".to_string()]
    }

    /// Zustand mit zwei bekannten Bloecken am unteren Ende: erst Spieler 0
    /// (2 Platten), dann Spieler 1 (3 Platten) -- der juengste ganz unten.
    fn state_with_blocks() -> GameState {
        let mut rng = StdRng::seed_from_u64(11);
        let mut s = setup_new_game(names(), 0, &mut rng);
        s.note_dome_pool_return(2, 0);
        s.note_dome_pool_return(3, 1);
        assert!(dome_pool_knowledge_is_consistent(&s));
        s
    }

    fn ids(state: &GameState) -> Vec<usize> {
        state.dome_tile_pool.iter().map(|t| t.tile_id).collect()
    }

    fn sorted(v: &[usize]) -> Vec<usize> {
        let mut v = v.to_vec();
        v.sort_unstable();
        v
    }

    #[test]
    fn empty_blocks_shuffle_the_whole_pool_like_before() {
        // RNG-Vertrag: ohne Bloecke ist `determinize_dome_pool` byte-identisch
        // zum fruehreren `dome_tile_pool.shuffle(rng)` -- gleiche Reihenfolge
        // UND gleicher RNG-Verbrauch (der Folge-`u64` muss uebereinstimmen).
        let mut rng = StdRng::seed_from_u64(5);
        let base = setup_new_game(names(), 0, &mut rng);

        let mut a = base.clone();
        let mut rng_a = StdRng::seed_from_u64(99);
        a.dome_tile_pool.shuffle(&mut rng_a);
        let after_a: u64 = rng_a.random();

        let mut b = base.clone();
        let mut rng_b = StdRng::seed_from_u64(99);
        determinize_dome_pool(&mut b, Some(0), &mut rng_b);
        let after_b: u64 = rng_b.random();

        assert_eq!(ids(&a), ids(&b), "ohne Bloecke muss die Reihenfolge identisch sein");
        assert_eq!(after_a, after_b, "ohne Bloecke muss der RNG-Verbrauch identisch sein");
    }

    #[test]
    fn determinization_keeps_the_public_type_of_the_top_plate() {
        // P.10: die Rueckseite der obersten Platte ist oeffentlich. Ueber viele
        // Seeds darf sich ihr Typ nie aendern, und das Praefix behaelt seine
        // Typ-Multimenge (seit K8 mischen sich seine Designs typtreu mit dem
        // fremden Block von Spieler 1; dieser Test blickt als Spieler 0).
        let base = state_with_blocks();
        let n = base.dome_tile_pool.len();
        let prefix_range = 0..n - 5;
        let top_before = base.dome_tile_pool[0].is_special_type();
        let prefix_types = |s: &GameState| {
            s.dome_tile_pool[prefix_range.clone()].iter().filter(|t| t.is_special_type()).count()
        };
        let prefix_before = prefix_types(&base);
        let mixed_prefix = base.dome_tile_pool[prefix_range.clone()]
            .iter()
            .any(|t| t.is_special_type() != top_before);
        assert!(mixed_prefix, "Testaufbau: das Praefix muss beide Typen enthalten");
        for seed in 0u64..200 {
            let mut s = base.clone();
            let mut rng = StdRng::seed_from_u64(seed);
            determinize_dome_pool(&mut s, Some(0), &mut rng);
            assert_eq!(
                s.dome_tile_pool[0].is_special_type(),
                top_before,
                "seed {seed}: Typ der obersten Platte muss erhalten bleiben"
            );
            assert_eq!(
                prefix_types(&s),
                prefix_before,
                "seed {seed}: das Praefix behaelt seine Typ-Multimenge"
            );
            assert!(dome_pool_knowledge_is_consistent(&s));
        }
    }

    /// K9 (`PREREG_entity_search_generations.md` par.3, Nachtrag Regel-Abgleich):
    /// nach der Determinisierung ist der Stapel gleichverteilt UNTER der Bedingung
    /// "oberste Platte hat den oeffentlichen Typ". Erwartung je Platz k = 1, 2
    /// (Herleitung, Austauschbarkeit): Typ T an Platz k mit (n_T - 1) / (n - 1),
    /// eine Platte d des Typs T mit (1 - 1/n_T) / (n - 1), eine Platte des
    /// Gegentyps mit 1 / (n - 1). Vor K9 (Tausch mit der ersten typgleichen
    /// Platte, ohne Neumischung) lag der Gegentyp auf Platz 2 deutlich zu oft.
    /// n = 20.000 Seeds, Band 5 Standardabweichungen der Binomialzaehlung je
    /// Zelle (Typ- und Design-Zellen, beide Plaetze).
    #[test]
    fn k9_top_plate_conditioning_matches_conditional_uniform() {
        const SEEDS: u64 = 20_000;
        let mut rng = StdRng::seed_from_u64(5);
        let base = setup_new_game(names(), 0, &mut rng);
        assert!(base.dome_pool_known_blocks.is_empty());
        let n = base.dome_tile_pool.len();
        let top_t = base.dome_tile_pool[0].is_special_type();
        let n_t = base.dome_tile_pool.iter().filter(|t| t.is_special_type() == top_t).count();
        assert!(n_t >= 2 && n_t < n, "Testaufbau: beide Typen, Typ oben mehrfach");
        let max_id = base.dome_tile_pool.iter().map(|t| t.tile_id).max().unwrap();
        let mut type_t_at = [0u64; 3];
        let mut design_at = vec![[0u64; 3]; max_id + 1];
        let mut is_t = vec![false; max_id + 1];
        for t in &base.dome_tile_pool {
            is_t[t.tile_id] = t.is_special_type() == top_t;
        }
        for seed in 0..SEEDS {
            let mut s = base.clone();
            determinize_dome_pool(&mut s, Some(0), &mut StdRng::seed_from_u64(seed));
            assert_eq!(s.dome_tile_pool[0].is_special_type(), top_t, "seed {seed}: oeffentlicher Typ oben");
            for k in 1..=2 {
                let t = &s.dome_tile_pool[k];
                if t.is_special_type() == top_t {
                    type_t_at[k] += 1;
                }
                design_at[t.tile_id][k] += 1;
            }
        }
        let band = |count: u64, p: f64, what: &str| {
            let exp = SEEDS as f64 * p;
            let sd = (SEEDS as f64 * p * (1.0 - p)).sqrt();
            assert!(
                (count as f64 - exp).abs() <= 5.0 * sd,
                "{what}: {count} beobachtet, erwartet {exp:.1} +- 5*{sd:.1}"
            );
        };
        let p_type = (n_t as f64 - 1.0) / (n as f64 - 1.0);
        for k in 1..=2 {
            band(type_t_at[k], p_type, &format!("Typ T an Platz {k}"));
            for t in &base.dome_tile_pool {
                let p = if is_t[t.tile_id] {
                    (1.0 - 1.0 / n_t as f64) / (n as f64 - 1.0)
                } else {
                    1.0 / (n as f64 - 1.0)
                };
                band(design_at[t.tile_id][k], p, &format!("Platte {} an Platz {k}", t.tile_id));
            }
        }
    }

    /// K9 im K8-Zweig (fremder Block, Blick Spieler 0): Typ an Platz 1 und 2
    /// des Praefix gegen die bedingte Gleichverteilung, n = 20.000 Seeds, Band
    /// 5 Standardabweichungen.
    #[test]
    fn k9_conditioning_holds_in_the_foreign_block_branch() {
        const SEEDS: u64 = 20_000;
        let base = state_with_blocks();
        let n = base.dome_tile_pool.len();
        let prefix = n - 5;
        let top_t = base.dome_tile_pool[0].is_special_type();
        let n_t = base.dome_tile_pool[..prefix].iter().filter(|t| t.is_special_type() == top_t).count();
        assert!(n_t >= 2 && n_t < prefix, "Testaufbau: beide Typen im Praefix");
        let mut type_t_at = [0u64; 3];
        for seed in 0..SEEDS {
            let mut s = base.clone();
            determinize_dome_pool(&mut s, Some(0), &mut StdRng::seed_from_u64(seed));
            for k in 1..=2 {
                if s.dome_tile_pool[k].is_special_type() == top_t {
                    type_t_at[k] += 1;
                }
            }
        }
        let p = (n_t as f64 - 1.0) / (prefix as f64 - 1.0);
        let exp = SEEDS as f64 * p;
        let sd = (SEEDS as f64 * p * (1.0 - p)).sqrt();
        for k in 1..=2 {
            assert!(
                (type_t_at[k] as f64 - exp).abs() <= 5.0 * sd,
                "Platz {k}: {} beobachtet, erwartet {exp:.1} +- 5*{sd:.1}",
                type_t_at[k]
            );
        }
    }

    #[test]
    fn own_block_survives_every_determinization() {
        let base = state_with_blocks();
        let n = base.dome_tile_pool.len();
        // Bloecke: [0]=2 (Spieler 0), [1]=3 (Spieler 1) am Ende.
        let own_range = n - 5..n - 3; // Block von Spieler 0
        let foreign_range = n - 3..n; // Block von Spieler 1
        let prefix_range = 0..n - 5;
        let own_before = ids(&base)[own_range.clone()].to_vec();
        let foreign_before = ids(&base)[foreign_range.clone()].to_vec();
        let prefix_before = ids(&base)[prefix_range.clone()].to_vec();

        let n_special = |s: &GameState, r: std::ops::Range<usize>| {
            s.dome_tile_pool[r].iter().filter(|t| t.is_special_type()).count()
        };
        let unknown_before = sorted(&[prefix_before.clone(), foreign_before.clone()].concat());

        let mut foreign_changed = 0usize;
        let mut foreign_designs_changed = 0usize;
        let mut prefix_changed = 0usize;
        for seed in 0u64..200 {
            let mut s = base.clone();
            let mut rng = StdRng::seed_from_u64(seed);
            determinize_dome_pool(&mut s, Some(0), &mut rng);
            let after = ids(&s);

            assert_eq!(
                &after[own_range.clone()],
                &own_before[..],
                "seed {seed}: eigener Block muss Zug fuer Zug unveraendert bleiben"
            );
            // K8: fremder Block behaelt nur Laenge und Typ-Multimenge; seine
            // Designs mischen sich typtreu mit dem Praefix.
            assert_eq!(
                n_special(&s, foreign_range.clone()),
                n_special(&base, foreign_range.clone()),
                "seed {seed}: Typ-Multimenge des fremden Blocks bleibt"
            );
            assert_eq!(
                n_special(&s, prefix_range.clone()),
                n_special(&base, prefix_range.clone()),
                "seed {seed}: Typ-Multimenge des Praefix bleibt"
            );
            assert_eq!(
                sorted(&[after[prefix_range.clone()].to_vec(), after[foreign_range.clone()].to_vec()].concat()),
                unknown_before,
                "seed {seed}: Praefix plus fremder Block bleiben als Multimenge erhalten"
            );
            assert_eq!(sorted(&after), sorted(&ids(&base)), "seed {seed}: Multimenge des Pools unveraendert");
            assert!(dome_pool_knowledge_is_consistent(&s));

            if after[foreign_range.clone()] != foreign_before[..] {
                foreign_changed += 1;
            }
            if sorted(&after[foreign_range.clone()]) != sorted(&foreign_before) {
                foreign_designs_changed += 1;
            }
            if after[prefix_range.clone()] != prefix_before[..] {
                prefix_changed += 1;
            }
        }
        assert!(foreign_changed > 20, "fremder Block sollte ueber 200 Seeds oft permutiert sein, war {foreign_changed}");
        assert!(
            foreign_designs_changed > 100,
            "K8: die Design-Menge des fremden Blocks sollte meist neu gezogen sein, war {foreign_designs_changed}"
        );
        assert!(prefix_changed > 150, "das Praefix sollte fast immer neu gemischt sein, war {prefix_changed}");
    }

    /// K8 Abnahme (c): ohne fremden Block (nur eigene Bloecke aus Sicht des
    /// Blickenden) und bei `viewer = None` sind Ergebnis UND RNG-Verbrauch der
    /// Stand vor K8. Referenz ist der alte Codepfad, hier nachgebildet:
    /// Praefix mischen, fremde Bloecke (nur bei `None`) in sich mischen, Typ
    /// der obersten Platte wiederherstellen.
    #[test]
    fn k8_without_foreign_blocks_is_byte_identical_to_the_old_path() {
        use rand::RngExt as _;
        let reference = |base: &GameState, viewer: Option<usize>, seed: u64| -> (Vec<usize>, u64) {
            let mut s = base.clone();
            let mut rng = StdRng::seed_from_u64(seed);
            let top = s.dome_tile_pool.first().map(|t| t.is_special_type());
            let p = s.dome_pool_unknown_prefix_len();
            s.dome_tile_pool[..p].shuffle(&mut rng);
            let mut start = p;
            let mut first_end = p;
            for (i, b) in s.dome_pool_known_blocks.clone().iter().enumerate() {
                let end = (start + b.len).min(s.dome_tile_pool.len());
                if i == 0 {
                    first_end = end;
                }
                if Some(b.returner) != viewer {
                    s.dome_tile_pool[start..end].shuffle(&mut rng);
                }
                start = end;
            }
            restore_top_plate_type(&mut s, top, p, first_end, &mut rng);
            (ids(&s), rng.random())
        };
        let mut rng = StdRng::seed_from_u64(11);
        let mut own_only = setup_new_game(names(), 0, &mut rng);
        own_only.note_dome_pool_return(2, 0);
        own_only.note_dome_pool_return(3, 0);
        // Ohne Bloecke ist auch `viewer = None` der Bestand; MIT Bloecken nicht
        // mehr (seit 2026-11-30 ist dort jeder Block fremd, eigener Test unten).
        let no_blocks = setup_new_game(names(), 0, &mut rng);
        let cases: [(&GameState, Option<usize>); 3] = [(&own_only, Some(0)), (&no_blocks, None), (&no_blocks, Some(1))];
        for (base, viewer) in cases {
            for seed in 0u64..100 {
                let mut s = base.clone();
                let mut r = StdRng::seed_from_u64(seed);
                determinize_dome_pool(&mut s, viewer, &mut r);
                let got = (ids(&s), r.random::<u64>());
                assert_eq!(got, reference(base, viewer, seed), "seed {seed}, viewer {viewer:?}: weicht vom Bestand ab");
            }
        }
    }

    /// `viewer = None` (Folgeauftrag zu K8, 2026-11-30): jeder Block gilt als
    /// fremd. Je Block bleiben Laenge und Typ-Multimenge, die Gesamt-Multimenge
    /// bleibt, die Designs der Bloecke werden neu gezogen; Zwillinge, die sich
    /// nur in den Designs eines Blocks unterscheiden, determinisieren gleich.
    #[test]
    fn viewer_none_redraws_designs_of_every_block() {
        let base = state_with_blocks();
        let n = base.dome_tile_pool.len();
        let blocks = [n - 5..n - 3, n - 3..n];
        let sp = |s: &GameState, r: std::ops::Range<usize>| s.dome_tile_pool[r].iter().filter(|t| t.is_special_type()).count();
        let mut redrawn = [0usize; 2];
        for seed in 0u64..200 {
            let mut s = base.clone();
            determinize_dome_pool(&mut s, None, &mut StdRng::seed_from_u64(seed));
            assert_eq!(sorted(&ids(&s)), sorted(&ids(&base)), "seed {seed}: Gesamt-Multimenge");
            assert_eq!(s.dome_pool_known_blocks, base.dome_pool_known_blocks);
            assert_eq!(s.dome_tile_pool[0].is_special_type(), base.dome_tile_pool[0].is_special_type(), "oberste");
            assert_eq!(sp(&s, 0..n - 5), sp(&base, 0..n - 5), "seed {seed}: Typen Praefix");
            for (k, r) in blocks.iter().enumerate() {
                assert_eq!(sp(&s, r.clone()), sp(&base, r.clone()), "seed {seed}: Typen Block {k}");
                if sorted(&ids(&s)[r.clone()]) != sorted(&ids(&base)[r.clone()]) {
                    redrawn[k] += 1;
                }
            }
        }
        for (k, c) in redrawn.iter().enumerate() {
            assert!(*c > 100, "Block {k}: Designs zu selten neu gezogen ({c}/200)");
        }
        // Zwilling: Block von Spieler 0 gegen eine typgleiche Praefixplatte.
        let j = n - 5;
        let want = base.dome_tile_pool[j].is_special_type();
        let k = (0..n - 5).find(|&k| base.dome_tile_pool[k].is_special_type() == want).expect("typgleiche Praefixplatte");
        let mut twin = base.clone();
        twin.dome_tile_pool.swap(j, k);
        for seed in 0u64..50 {
            let (mut a, mut b) = (base.clone(), twin.clone());
            determinize_dome_pool(&mut a, None, &mut StdRng::seed_from_u64(seed));
            determinize_dome_pool(&mut b, None, &mut StdRng::seed_from_u64(seed));
            assert_eq!(ids(&a), ids(&b), "seed {seed}: None sieht Block-Designs");
        }
    }

    /// (a) Typfolge-Bias im K2-Zweig behoben: nach Entnahme einer Spezial-
    /// platte fuer die verdeckte gezogene Position muss Position 0 des Rest-
    /// Praefix mit der Rate s/L spezial sein (s Spezialplatten im Rest, L
    /// Praefixlaenge). Ohne das zweite Mischen waere sie um den Faktor
    /// (s+1)/(L+1) kleiner (Herleitung: Rest-Position 0 ist spezial genau dann,
    /// wenn U[0] und U[1] beide spezial sind).
    #[test]
    fn k2_redistribution_has_no_type_order_bias() {
        let mut rng = StdRng::seed_from_u64(3);
        let mut base = setup_new_game(names(), 0, &mut rng);
        let i = base.dome_tile_pool.iter().position(|t| t.is_special_type()).expect("Spezialplatte im Stapel");
        let drawn = base.dome_tile_pool.remove(i);
        base.pending_stack_draw = vec![drawn];
        let l = base.dome_tile_pool.len();
        let s_rest = base.dome_tile_pool.iter().filter(|t| t.is_special_type()).count();
        assert!(s_rest >= 2 && s_rest + 2 <= l, "Testaufbau: s={s_rest}, L={l}");
        let trials = 20_000u64;
        let mut front_special = 0u64;
        for seed in 0..trials {
            let mut st = base.clone();
            redistribute_hidden_drawn_plates(&mut st, &[0], l, &mut StdRng::seed_from_u64(seed));
            assert!(st.pending_stack_draw[0].is_special_type());
            if st.dome_tile_pool[0].is_special_type() {
                front_special += 1;
            }
        }
        let p = front_special as f64 / trials as f64;
        let want = s_rest as f64 / l as f64;
        let biased = want * (s_rest as f64 + 1.0) / (l as f64 + 1.0);
        let sd = (want * (1.0 - want) / trials as f64).sqrt();
        assert!((p - want).abs() < 4.0 * sd, "Rate {p:.4}, erwartet {want:.4} (alt verzerrt {biased:.4}, sd {sd:.4})");
    }

    #[test]
    fn draw_from_top_eats_the_prefix_first_then_the_oldest_block() {
        let mut s = state_with_blocks();
        let prefix0 = s.dome_pool_unknown_prefix_len();
        assert!(prefix0 > 0);
        // Solange das Praefix traegt, bleiben die Bloecke unberuehrt.
        for _ in 0..prefix0 {
            s.note_dome_pool_draw_from_top();
            s.dome_tile_pool.remove(0);
        }
        assert_eq!(s.dome_pool_known_blocks.len(), 2);
        assert_eq!(s.dome_pool_unknown_prefix_len(), 0);
        // Jetzt frisst jede Ziehung den aeltesten Block.
        s.note_dome_pool_draw_from_top();
        s.dome_tile_pool.remove(0);
        assert_eq!(s.dome_pool_known_blocks[0].len, 1);
        s.note_dome_pool_draw_from_top();
        s.dome_tile_pool.remove(0);
        assert_eq!(s.dome_pool_known_blocks.len(), 1, "leerer Block faellt weg");
        assert_eq!(s.dome_pool_known_blocks[0].returner, 1);
        assert!(dome_pool_knowledge_is_consistent(&s));
    }

    #[test]
    fn consistency_check_rejects_broken_blocks() {
        let mut s = state_with_blocks();
        assert!(dome_pool_knowledge_is_consistent(&s));
        s.dome_pool_known_blocks.push(KnownPoolBlock { len: 99, returner: 0 });
        assert!(!dome_pool_knowledge_is_consistent(&s), "Summe > Poolgroesse muss auffallen");
        s.dome_pool_known_blocks.pop();
        s.dome_pool_known_blocks.push(KnownPoolBlock { len: 1, returner: 7 });
        assert!(!dome_pool_knowledge_is_consistent(&s), "unbekannter Spielerindex muss auffallen");
    }
}
