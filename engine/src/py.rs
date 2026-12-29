//! PyO3-Bindings: exportiert eine spielbare Engine-Instanz `PyGame` nach Python.
//!
//! Ziel: server.py kann eine komplette Partie direkt auf der Rust-Engine fahren.
//! `state_json()` liefert exakt das Frontend-JSON (Port von engine/serializer.py),
//! die `apply_*`-Methoden spiegeln die server.py-Routen, und die `ai_*`-Methoden
//! treiben die MCTS-KI (Drafting + Tiling + Startkachel, inkl. Debug-Baum).

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use rand::rngs::StdRng;
use rand::SeedableRng;
use serde_json::{json, Value};

use crate::game::{apply_start_placement, drafting_actions, Game, TilingMove};
use crate::mcts::{dynamic_sims, search_log_header, search_move_json, search_with_tree, SearchMove};
use crate::moves::{Action, DrawFromStackMove, Move, PlaceAction, PlaceDomeTileMove, TakeAction, TakeBonusChipMove, TakeSource};
use crate::net::Net;
use crate::net_mcts;
use crate::round_end::{apply_bonus_chips_to_row, apply_bonus_chips_with, find_unplaceable_rows, TilingAction};
#[cfg(test)]
use crate::round_end::generate_tiling_actions;
use crate::scoring::{has_exclusion_conflict, sample_valid_scoring_ids, ALL_SCORING_TILES};
use crate::serialize::{state_to_json, tiling_action_to_dict};
use crate::tiling_solver::{
    best_first_step_exact_or_valued, best_first_step_exact_or_valued_with_tiebreak, solve_round_final_score,
    TilingStep,
};
use crate::state::{GameState, Phase};
use crate::tile::TileColor;

/// Debug-Baum-Export: nur die Wurzel (debug.html zeigt keine Kind-Dropdowns mehr).
const AI_TREE_DEPTH: u32 = 0;
const AI_TREE_TOPK: usize = 8;
/// Standard-UCT-Konstante der KI (= mcts::DEFAULT_C).
const AI_C: f64 = 0.3;

fn parse_color(s: &str) -> PyResult<TileColor> {
    TileColor::from_value(s).ok_or_else(|| PyValueError::new_err(format!("Unbekannte Farbe: {s}")))
}

fn parse_source(s: &str) -> PyResult<TakeSource> {
    match s {
        "SMALL_FACTORY_SUN" => Ok(TakeSource::SmallFactorySun),
        "SMALL_FACTORY_MOON" => Ok(TakeSource::SmallFactoryMoon),
        "LARGE_FACTORY_SUN" => Ok(TakeSource::LargeFactorySun),
        "LARGE_FACTORY_MOON" => Ok(TakeSource::LargeFactoryMoon),
        _ => Err(PyValueError::new_err(format!("Unbekannte Quelle: {s}"))),
    }
}

fn map_err<T>(r: Result<T, String>) -> PyResult<T> {
    r.map_err(PyValueError::new_err)
}

/// Code-Review 2026-09-26 Befund 3: eine Wertungsplatten-Auswahl ist genau
/// drei VERSCHIEDENE Katalog-IDs (`scoring.rs` `ALL_SCORING_TILES`, IDs
/// 0..=7) ohne Ausschluss-Paar (`engine_manual.md` Abschnitt 6: "Exactly 3
/// of the 8 possible plates", "at most one plate per pair"). Vorher wurden
/// nur Laenge und Ausschluss geprueft: `[1,1,1]` wertete dreifach
/// (`calculate_end_scoring` iteriert ungefiltert), unbekannte IDs wurden still
/// uebersprungen.
fn check_scoring_ids(ids: &[usize]) -> Result<(), String> {
    if ids.len() != 3 {
        return Err("Genau 3 Wertungsplatten wählen.".into());
    }
    if let Some(bad) = ids.iter().find(|&&id| id >= ALL_SCORING_TILES.len()) {
        return Err(format!(
            "Unbekannte Wertungsplatte {bad} (gueltig: 0..{}).",
            ALL_SCORING_TILES.len() - 1
        ));
    }
    if ids[0] == ids[1] || ids[0] == ids[2] || ids[1] == ids[2] {
        return Err("Wertungsplatten muessen paarweise verschieden sein.".into());
    }
    if has_exclusion_conflict(ids) {
        return Err("Zwei sich ausschließende Wertungsplatten gewählt.".into());
    }
    Ok(())
}

/// Code-Review 2026-09-26 Befund 4: `first_player` indiziert in
/// `state::setup_new_game` direkt `players[first_player]`; ein Wert >= 2 war
/// ein Panic im Konstruktor, den `except Exception` in server.py nicht faengt.
fn check_first_player(first_player: usize) -> Result<(), String> {
    if first_player >= crate::state::NUM_PLAYERS {
        return Err(format!(
            "Ungueltiger Startspieler {first_player} (gueltig: 0..{}).",
            crate::state::NUM_PLAYERS - 1
        ));
    }
    Ok(())
}

/// Befund 1 an der Bindung: `apply_dome`/`apply_dome_stack_choose` sind nach
/// aussen EIN Zug, intern zwei `apply_drafting`-Schritte (Slot, dann
/// Rotation). Eine unzulaessige Rotation muss VOR dem ersten Schritt
/// scheitern, sonst bliebe die Slot-Wahl (`pending_dome_choice`) haengen.
fn check_rotation_value(rotation: u32) -> Result<(), String> {
    if crate::dome::rotation_indices(rotation).is_none() {
        return Err(format!("Ungültige Rotation: {rotation}. Erlaubt: 0, 90, 180, 270."));
    }
    Ok(())
}

#[pyclass]
pub struct PyGame {
    game: Game,
    rng: StdRng,
    seed: u64,
    scoring_confirmed: bool,
    /// Geladenes Netz für den Netz-KI-Modus (Server "Gegen KI spielen" mit
    /// Modell-Version statt "heuristic"). `None` = Heuristik-Modus (Standard).
    net: Option<Net>,
    /// Pfad des zuletzt geladenen Netzes — verhindert Neu-Laden bei jedem Zug.
    net_path: Option<String>,
    /// PREREG_search_rng_split.md: fortlaufender Zaehler ECHTER KI-Such-
    /// Entscheide (`ai_drafting_step`/`ai_drafting_net_step`), NICHT der
    /// reinen Debug-Endpunkte (`debug_rng` oben ist dafuer schon vom
    /// Partie-RNG entkoppelt, siehe dortiger Kommentar). Zusammen mit
    /// `seed` baut jeder echte Such-Zug daraus einen EIGENEN RNG
    /// (`net_mcts::derive_search_seed`) statt `self.rng` zu verbrauchen --
    /// `self.rng` verschiebt sich dann nur noch durch echte
    /// Zustands-Ereignisse (`PyGame::new`, `end_tiling`/`ai_tiling_step`s
    /// `EndTiling`), unabhaengig von `simulations`.
    move_seq: u64,
    /// Aktive Suchkonfiguration dieser Partie (`PREREG_difficulty_levels.md`
    /// par.12c, Weg A -- Nutzer-Entscheid 2026-09-13 "Plane den groesseren
    /// Umbau ein").
    ///
    /// WARUM ALS FELD und nicht per Env: eine Schwierigkeitsstufe ist nach
    /// par.4.2 eine SPEC-DATEI, die GUI und Arena gleich lesen. Der Weg ueber
    /// die Umgebung scheidet fuer die Heuristik-Variante ausdruecklich aus
    /// (`net_mcts.rs` `from_env`: "KEIN Env-Knopf: die Variante kommt aus der
    /// Spec oder gar nicht"). Die uebrigen Knoepfe kommen heute ueber die
    /// Umgebung, weil `server.py::_apply_champion_spec_env` sie dorthin
    /// schreibt; dieses Feld loest das ab, ohne es zu brechen.
    ///
    /// BESTANDSVERHALTEN: initialisiert mit `SearchConfig::from_env()`, also
    /// exakt dem, was die GUI-Suchpfade bisher selbst gelesen haben. Solange
    /// niemand `load_search_spec` ruft, ist jeder Zug bit-identisch zu vorher
    /// -- das ist die Bedingung, unter der die Netz-Paritaets-Fixture sich
    /// NICHT aendern darf.
    search_config: net_mcts::SearchConfig,
}

#[pymethods]
impl PyGame {
    /// Startet eine neue Partie. `scoring_ids` optional (sonst zufällig konfliktfrei).
    #[new]
    #[pyo3(signature = (names, first_player=0, seed=None, scoring_ids=None))]
    fn new(
        names: (String, String),
        first_player: usize,
        seed: Option<u64>,
        scoring_ids: Option<Vec<usize>>,
    ) -> PyResult<Self> {
        // Befund 4 (Code-Review 2026-09-26): Eingaben pruefen, BEVOR Seed/RNG
        // angefasst werden -- fuer gueltige Eingaben laeuft danach exakt der
        // Bestandspfad (gleicher RNG-Verbrauch).
        map_err(check_first_player(first_player))?;
        if let Some(ids) = &scoring_ids {
            map_err(check_scoring_ids(ids))?;
        }
        let seed = seed.unwrap_or_else(rand::random);
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = scoring_ids.unwrap_or_else(|| sample_valid_scoring_ids(3, &mut rng));
        let game = Game::start([names.0, names.1], first_player, ids, &mut rng);
        Ok(PyGame {
            game, rng, seed, scoring_confirmed: false,
            net: None, net_path: None, move_seq: 0,
            // s. Feld-Kommentar: from_env ist genau das Bestandsverhalten.
            search_config: net_mcts::SearchConfig::from_env(),
        })
    }

    /// Lädt ein ONNX-Netz für den Netz-KI-Modus (einmalig pro Modellpfad — wird
    /// bei gleichem Pfad übersprungen). Server ruft dies bei `/api/new_game`,
    /// wenn ein Modell (statt "heuristic") gewählt wurde.
    fn load_net(&mut self, model_path: String) -> PyResult<()> {
        if self.net_path.as_deref() == Some(model_path.as_str()) {
            return Ok(()); // schon geladen
        }
        // Task #11 Phase 2 (M3.5): `load_auto` statt `load(path, INPUT_SIZE)`
        // -- der Server-Modellwähler (`/api/new_game`) muss auch 2D-Modelle
        // laden können, ohne fest den flachen 708er-Input zu erzwingen.
        // Byte-identisch für Bestandsmodelle (Rang 2 -> InputLayout::Flat).
        let net = Net::load_auto(&model_path)
            .map_err(|e| PyValueError::new_err(format!("Netz konnte nicht geladen werden: {e}")))?;
        self.net = Some(net);
        self.net_path = Some(model_path);
        Ok(())
    }

    /// Laedt die Suchkonfiguration dieser Partie aus einer Spec-Datei
    /// (`PREREG_difficulty_levels.md` par.12c Schritt 1, Weg A).
    ///
    /// Der Server ruft das beim Stufenwechsel mit `models/levels/<stufe>.spec.json`.
    /// Danach lesen die GUI-Zugpfade die Knoepfe AUS DIESEM FELD statt aus der
    /// Umgebung -- damit traegt eine Stufe alles, was sie ausmacht, in EINER
    /// Datei, die auch die Arena lesen kann (`paired_gating.py --spec-a/--spec-b`).
    ///
    /// Der entscheidende Gewinn gegenueber dem Env-Weg ist die
    /// HEURISTIK-VARIANTE: sie hat bewusst keinen Env-Knopf (`net_mcts.rs`
    /// `from_env`: "die Variante kommt aus der Spec oder gar nicht"), und ohne
    /// diesen Einstieg konnte die GUI ueberhaupt keine andere als `hv1` spielen
    /// -- seit dem Rueckbau von hv3 (2026-12-20) ist `hv1` ohnehin die einzige.
    ///
    /// Ohne Aufruf bleibt das Feld auf `from_env()`, also Bestandsverhalten.
    fn load_search_spec(&mut self, spec_path: String) -> PyResult<()> {
        let cfg = net_mcts::SearchConfig::from_spec_file(&spec_path)
            .map_err(|e| PyValueError::new_err(format!("Spec konnte nicht geladen werden: {e}")))?;
        self.search_config = cfg;
        Ok(())
    }

    /// Was die Suche gerade benutzt -- fuer den Log-Kopf der Partie und fuer
    /// `/api/ai/config`. Ohne diese Ausgabe waere eine Mensch-Partie keiner
    /// Stufe zuzuordnen (`PREREG_difficulty_levels.md` par.4.2, und par.2.4:
    /// die 33 Alt-Partien waren nur auswertbar, weil ALLE bei 400 liefen).
    fn search_config_json(&self) -> String {
        let c = &self.search_config;
        json!({
            "heuristik_variante": c.heuristic_variant.name(),
            "start_by_search": c.start_by_search,
            // Stilmittel der Stufen (Schritt 1b). Sie stehen hier, BEVOR sie
            // verdrahtet sind (Schritt 1c), weil genau das der Zweck dieser
            // Ausgabe ist: der Log-Kopf soll sagen, was die Suche benutzt.
            // `sims` und `root_noise` sind `null`, solange der Aufrufer sie
            // setzt und nicht die Spec.
            "sims": c.sims,
            "root_noise": c.root_noise,
            "action_temp": c.action_temp,
            "tau_argmax_from_move": c.tau_argmax_from_move,
            "deviate_prob": c.deviate_prob,
            "deviate_candidates": c.deviate_candidates,
        })
        .to_string()
    }

    /// Roher Netz-Forward-Pass für einen beliebigen Feature-Vektor (Länge
    /// muss `INPUT_SIZE` treffen) -- KEIN Spielzustand-Bezug, nur fürs
    /// Rust-Paritätstesten gegen `export_onnx.py`s `.onnx.ref.txt`
    /// (deterministischer Zufalls-Input+Referenz-Output je Modell-Export).
    /// Gibt `(policy, value, moon, points)` zurück.
    // ── Zustand ───────────────────────────────────────────────────────────────

    /// Vollständiges Frontend-JSON (als String; Python: json.loads).
    fn state_json(&self) -> String {
        state_to_json(&self.game.state, self.scoring_confirmed).to_string()
    }

    /// K4 (`PREREG_entity_search_generations.md` par.3): ANZEIGE-Sicht des
    /// Spielers am Zug (`serialize::state_to_view_json`). Vor dem Aufhoeren
    /// stehen unbekannte gezogene Platten nur mit Typ darin, und `valid_moves`
    /// hat keine Wahlzuege. Fuer die Antworten an das Frontend; intern liest der
    /// Server weiter `state_json`.
    ///
    /// `viewer` (par.10.7): Sitz, aus dessen Sicht angezeigt wird. Ohne Angabe
    /// der Spieler am Zug (rueckwaertskompatibel). Ungueltiger Sitz ist ein
    /// Fehler, kein stiller Rueckfall.
    #[pyo3(signature = (viewer=None))]
    fn state_view_json(&self, viewer: Option<usize>) -> PyResult<String> {
        let v = viewer.unwrap_or(self.game.state.current_player);
        if v >= self.game.state.players.len() {
            return Err(pyo3::exceptions::PyValueError::new_err(format!("viewer {v} ist kein Sitz")));
        }
        Ok(crate::serialize::state_to_view_json(&self.game.state, self.scoring_confirmed, v).to_string())
    }

    /// K2-Tor eines Sitzes setzen (`GameState::stack_stop_node`). Der Server
    /// schaltet es fuer den menschlichen Sitz ein, damit "aufhoeren" ein eigener
    /// Schritt ist und die Vorderseiten erst danach erscheinen. Die Netz-KI setzt
    /// ihr Tor selbst (`ai_drafting_net_step`), die Heuristik-KI bleibt aus.
    fn set_stack_stop_node(&mut self, player: usize, on: bool) -> PyResult<()> {
        if player >= self.game.state.stack_stop_node.len() {
            return Err(PyValueError::new_err(format!("Spieler {player} ungueltig")));
        }
        if !self.game.state.pending_stack_draw.is_empty() && self.game.state.current_player == player {
            return Err(PyValueError::new_err("Tor nicht mitten im eigenen Stapelzug umschalten"));
        }
        self.game.state.stack_stop_node[player] = on;
        Ok(())
    }

    /// EXAKTES Zustands-JSON (`serialize::state_to_json_exact`): traegt die
    /// verdeckten Reihenfolgen und seit 2026-09-10 `dome_pool_known_blocks_exact`.
    /// Gebaut fuer den POST-Lauf der Kuppelstapel-Prereg (par.12): das Orakel
    /// in `tools/analyze_game_log.py` rekonstruierte den Zustand bisher aus dem
    /// Frontend-JSON, also aus der Pool-MASKE mit Neumischung -- die
    /// Wissensbloecke konnten dort per Konstruktion nie ankommen, PRE und POST
    /// waren byte-gleich. Nur fuer Analysewerkzeuge, nicht fuer die Anzeige.
    fn state_json_exact(&self) -> String {
        crate::serialize::state_to_json_exact(&self.game.state, self.scoring_confirmed).to_string()
    }

    /// Glueckskorrektur nach dem AIVAT-Muster (`PREREG_entity_search_generations.md`
    /// par.10.19, Werkzeug `tools/arena_luck_correction.py`): eine Partie aus
    /// einem EXAKTEN Zustands-JSON (`state_json_exact`) wiederherstellen, um an
    /// einem Zufallsereignis alternative Ausgaenge zu ziehen. `seed` seedet den
    /// Partie-RNG der neuen Instanz (verbraucht nur von `end_tiling`, also der
    /// Turm-Nachfuellung im Rundenuebergang).
    ///
    /// ADDITIV und rein analytisch: kein Spielpfad ruft das, kein Knopf, kein
    /// RNG-Strom einer bestehenden Instanz wird beruehrt. Ein Frontend-JSON ohne
    /// die exakten Felder wird abgelehnt (dort fehlen die verdeckten
    /// Reihenfolgen, die Wiederherstellung waere eine Neumischung).
    #[staticmethod]
    #[pyo3(signature = (state_json, seed))]
    fn from_state_json_exact(state_json: String, seed: u64) -> PyResult<PyGame> {
        let parsed: Value = serde_json::from_str(&state_json)
            .map_err(|e| PyValueError::new_err(format!("state_json: JSON-Parse-Fehler: {e}")))?;
        if parsed.get("dome_pool_order_exact").is_none() {
            return Err(PyValueError::new_err(
                "state_json traegt keine exakten Felder (erwartet: PyGame.state_json_exact)",
            ));
        }
        let state = crate::serialize::json_to_state_exact(&parsed).map_err(PyValueError::new_err)?;
        let scoring_confirmed = parsed.get("scoring_confirmed").and_then(|v| v.as_bool()).unwrap_or(true);
        Ok(PyGame {
            game: Game { state },
            rng: StdRng::seed_from_u64(seed),
            seed,
            scoring_confirmed,
            net: None,
            net_path: None,
            move_seq: 0,
            search_config: net_mcts::SearchConfig::from_env(),
        })
    }

    /// AIVAT-Stichprobe (par.10.19): mischt die Reihenfolgen, die zum Zeitpunkt
    /// des Aufrufs KEINER der beiden Spieler kennt, neu -- als Ausgangspunkt
    /// fuer EINEN alternativen Ausgang des naechsten Zufallsereignisses.
    ///
    /// - `bag`: Beutel und verdeckter Bonuschip-Pool (dieselbe Mischung wie
    ///   `round_transition::advance_one_chance`). Die Zusammensetzung bleibt.
    /// - `dome_prefix`: das UNBEKANNTE Praefix des Kuppelstapels
    ///   (`dome_pool_unknown_prefix_len`), bedingt auf den Typ der obersten
    ///   Platte (Rueckseite sichtbar). Verwerfungsstichprobe ueber gleichverteilte
    ///   Permutationen, also exakt die bedingte Gleichverteilung. Die
    ///   Rueckgabebloecke darunter (dome_pool_known_blocks) bleiben, wie sie sind.
    ///
    /// Rueckgabe: Laenge des unbekannten Praefix VOR dem Mischen (bei < 2 gibt es
    /// am Stapel nichts zu mischen). Rein additiv, kein Spielpfad ruft das.
    #[pyo3(signature = (seed, bag=true, dome_prefix=true))]
    fn resample_hidden(&mut self, seed: u64, bag: bool, dome_prefix: bool) -> PyResult<usize> {
        use rand::seq::SliceRandom;
        let mut rng = StdRng::seed_from_u64(seed);
        let s = &mut self.game.state;
        if bag {
            s.bag.tiles.shuffle(&mut rng);
            s.bonus_chip_pool.shuffle(&mut rng);
        }
        let prefix = s.dome_pool_unknown_prefix_len();
        if dome_prefix && prefix >= 2 {
            let want_special = s.dome_tile_pool[0].is_special_type();
            const MAX_TRIES: u32 = 100_000;
            let mut ok = false;
            for _ in 0..MAX_TRIES {
                s.dome_tile_pool[..prefix].shuffle(&mut rng);
                if s.dome_tile_pool[0].is_special_type() == want_special {
                    ok = true;
                    break;
                }
            }
            if !ok {
                return Err(PyValueError::new_err(format!(
                    "resample_hidden: nach {MAX_TRIES} Versuchen keine Mischung mit passendem Typ oben"
                )));
            }
        }
        Ok(prefix)
    }

    /// NN-Feature-Vektor (Länge = `features::INPUT_SIZE`; Port von
    /// `state_to_tensor`) — für die Phase-B-Paritätsprüfung gegen Python.
    fn features(&self) -> Vec<f32> {
        crate::features::state_to_features(&state_to_json(&self.game.state, self.scoring_confirmed))
    }

    fn phase(&self) -> &'static str {
        self.game.state.phase.as_str()
    }
    fn current_player(&self) -> usize {
        self.game.state.current_player
    }
    fn round_number(&self) -> u32 {
        self.game.state.round_number
    }
    fn is_over(&self) -> bool {
        self.game.is_over()
    }
    fn seed(&self) -> u64 {
        self.seed
    }
    fn scores(&self) -> (i32, i32) {
        (self.game.state.players[0].score, self.game.state.players[1].score)
    }
    fn both_start_placed(&self) -> bool {
        self.game.state.players.iter().all(|p| !p.start_tile_pending)
    }
    /// Anzahl noch platzierbarer Tiling-Aktionen für einen Spieler (Guard für end_tiling).
    ///
    /// Nachtrag Code-Review 2026-09-26 (Panic-Suche): ein Spielerindex >= 2
    /// indizierte `players` in `generate_tiling_actions` (Panic); jetzt ein
    /// `ValueError`. Fuer gueltige Indizes unveraendert eine ganze Zahl.
    fn pending_tiling_count(&self, player: usize) -> PyResult<usize> {
        if player >= self.game.state.players.len() {
            return Err(PyValueError::new_err(format!("Ungueltiger Spielerindex {player}.")));
        }
        Ok(self.game.valid_tiling_actions(player).len())
    }
    /// Neue Log-Einträge ab Index `from` (für die Logdatei).
    fn log_since(&self, from: usize) -> Vec<String> {
        let log = &self.game.state.log;
        if from >= log.len() {
            Vec::new()
        } else {
            log[from..].to_vec()
        }
    }
    fn log_len(&self) -> usize {
        self.game.state.log.len()
    }

    // ── Drafting-Züge ─────────────────────────────────────────────────────────

    #[pyo3(signature = (source, color, row, factory_id=None, moon_order=None))]
    fn apply_stone(
        &mut self,
        source: &str,
        color: &str,
        row: i32,
        factory_id: Option<usize>,
        moon_order: Option<Vec<String>>,
    ) -> PyResult<()> {
        let src = parse_source(source)?;
        let col = parse_color(color)?;
        let order: Vec<TileColor> = match moon_order {
            Some(v) => v.iter().map(|s| parse_color(s)).collect::<PyResult<_>>()?,
            None => Vec::new(),
        };
        let m = Move {
            take: TakeAction { source: src, color: col, factory_id, moon_order: order },
            place: PlaceAction { row_index: row },
        };
        let ui = json!({
            "type": "stone",
            "source": source,
            "color": color,
            "row": row,
            "factory_id": factory_id,
            "moon_order": m.take.moon_order.iter().map(|c| c.value()).collect::<Vec<_>>(),
        });
        map_err(self.log_and_apply(&Action::Stone(m), ui))
    }

    /// Bleibt nach aussen ein ATOMARER Zug (Tile+Slot+Rotation in einem Aufruf,
    /// wie server.py es erwartet) -- intern seit Baustein B zwei aufeinander-
    /// folgende `apply_drafting`-Aufrufe (Stufe 1: Slot waehlen, Stufe 2:
    /// Rotation), da die KI-Suche (net_mcts.rs/mcts.rs) diese Zerlegung fuer
    /// den kleineren Verzweigungsfaktor braucht.
    #[pyo3(signature = (tile_id, slot_row, slot_col, rotation=0))]
    fn apply_dome(&mut self, tile_id: usize, slot_row: usize, slot_col: usize, rotation: u32) -> PyResult<()> {
        map_err(check_rotation_value(rotation))?;
        let m = PlaceDomeTileMove { dome_tile_id: tile_id, slot_row, slot_col, rotation: 0 };
        // EINE `#a`-Zeile fuer den nach aussen atomaren Zug (Slot + Rotation).
        // `id` deckt die Slot-Stufe ab, `id_rotation` die zweite -- die ID
        // allein kann die Rotation nicht tragen (eigene Stufe im Action Space,
        // siehe features.rs::action_to_id/choose_dome_rotation).
        let ui = json!({
            "type": "dome_display",
            "id_rotation": crate::self_play::action_to_id_direct(
                &self.game.state, &Action::ChooseDomeRotation(rotation)),
            "tile_id": tile_id,
            "slot_row": slot_row,
            "slot_col": slot_col,
            "rotation": rotation,
        });
        map_err(self.log_and_apply(&Action::ChooseDomeSlot(m), ui))?;
        map_err(self.game.apply_drafting(&Action::ChooseDomeRotation(rotation)))
    }

    /// Aktion A, Schritt 1: eine weitere verdeckte Kuppelplatte ziehen (−1
    /// Pkt). Gibt den Typ zurück (Rückseite: "special"/"wild"), NICHT die
    /// Vorderseite -- der Zug endet nicht, `apply_dome_stack_choose` oder ein
    /// weiterer `apply_dome_stack_peek` folgt.
    fn apply_dome_stack_peek(&mut self) -> PyResult<String> {
        map_err(self.log_and_apply(&Action::DrawStackPeek, json!({ "type": "dome_stack_peek" })))?;
        let last = self.game.state.pending_stack_draw.last().ok_or_else(|| {
            PyValueError::new_err("Keine Kachel gezogen (interner Fehler).")
        })?;
        Ok(if last.is_special_type() { "special".into() } else { "wild".into() })
    }

    /// K2/K4: aufhoeren zu ziehen (`Action::StopDrawStack`). Danach sind die
    /// Vorderseiten offen, es folgt `apply_dome_stack_choose`. Nur bei gesetztem
    /// Tor des Spielers am Zug (`set_stack_stop_node`).
    fn apply_dome_stack_stop(&mut self) -> PyResult<()> {
        map_err(self.log_and_apply(&Action::StopDrawStack, json!({ "type": "dome_stack_stop" })))
    }

    /// `return_order`: Reihenfolge, in der die NICHT gewählten gezogenen
    /// Platten zurück unter den Stapel gelegt werden (Regelwerk: "in
    /// beliebiger Reihenfolge") -- tile_ids, erstes Element zuerst
    /// zurückgelegt. `None`/weggelassen wählt die Reihenfolge wie die KI, nach
    /// `MOSAIC_RETURN_ORDER_MODE` (`PREREG_dome_return_order.md` par.4):
    /// Modus 0 (Default) ist die Ziehreihenfolge und damit bit-identisch zum
    /// Bestand, Modus 1 netzbewertet (nur mit geladenem Netz, sonst Rückfall
    /// auf die Ziehreihenfolge), Modus 2 die Handregel. Bei ≤1 übriger Platte
    /// ohnehin die einzig mögliche Reihenfolge, das Frontend fragt den
    /// Menschen nur bei 2+ übrigen.
    ///
    /// Die GUI-Sitzung liest den Knopf aus der UMGEBUNG (kein Spec-Pfad hier),
    /// wie jeder andere Env-Knopf des Spielbetriebs -- gleiche Begründung wie
    /// bei `ai_tiling_step` (siehe dortigen Kommentar).
    #[pyo3(signature = (chosen_id, slot_row, slot_col, rotation=0, return_order=None))]
    fn apply_dome_stack_choose(
        &mut self,
        chosen_id: usize,
        slot_row: usize,
        slot_col: usize,
        rotation: u32,
        return_order: Option<Vec<usize>>,
    ) -> PyResult<()> {
        map_err(check_rotation_value(rotation))?;
        // K2/K4: hat der Spieler (Tor an) noch nicht aufgehoert, hoert diese
        // Route fuer ihn auf ("aufhoeren und waehlen" in einem Aufruf, wie die
        // Route immer hiess). Wer erst aufdecken will, ruft vorher
        // `apply_dome_stack_stop`. Bei Tor aus No-Op.
        if crate::game::can_stop_draw_stack(&self.game.state) {
            // Erst auf einem Klon pruefen: eine abgelehnte Wahl darf das Ziehen nicht beenden.
            let mut trial = Game { state: self.game.state.clone() };
            map_err(trial.apply_drafting(&Action::StopDrawStack))?;
            let order = return_order.clone().unwrap_or_else(|| {
                trial.state.pending_stack_draw.iter().map(|t| t.tile_id).filter(|&id| id != chosen_id).collect()
            });
            let choice = DrawFromStackMove { chosen_id, slot_row, slot_col, rotation: 0, return_order: order };
            map_err(trial.apply_drafting(&Action::ChooseDrawStackSlot(choice)))?;
            map_err(self.log_and_apply(&Action::StopDrawStack, json!({ "type": "dome_stack_stop" })))?;
        }
        let return_order = match return_order {
            Some(o) => o,
            None => {
                let mode = crate::net_mcts::SearchConfig::from_env().return_order_mode;
                crate::self_play::choose_return_order(
                    &self.game.state,
                    chosen_id,
                    slot_row,
                    slot_col,
                    rotation,
                    mode,
                    self.net.as_ref(),
                )
            }
        };
        // Bleibt nach aussen atomar -- siehe `apply_dome`-Kommentar.
        let m = DrawFromStackMove { chosen_id, slot_row, slot_col, rotation: 0, return_order };
        let ui = json!({
            "type": "dome_stack_choose",
            "id_rotation": crate::self_play::action_to_id_direct(
                &self.game.state, &Action::ChooseDomeRotation(rotation)),
            "chosen_id": chosen_id,
            "slot_row": slot_row,
            "slot_col": slot_col,
            "rotation": rotation,
            "return_order": m.return_order.clone(),
        });
        map_err(self.log_and_apply(&Action::ChooseDrawStackSlot(m), ui))?;
        map_err(self.game.apply_drafting(&Action::ChooseDomeRotation(rotation)))
    }

    fn apply_bonus_chip(&mut self, factory_id: usize) -> PyResult<()> {
        map_err(self.log_and_apply(
            &Action::BonusChip(TakeBonusChipMove { factory_id }),
            json!({ "type": "bonus_chip", "factory_id": factory_id }),
        ))
    }

    fn apply_pass(&mut self) -> PyResult<()> {
        // Seit 2026-09-07 (Nutzer: Pass als eigener Schritt im Log) wie jede
        // andere Aktion: `#a`-Zeile (ID 0, `action_to_id`) plus die Textzeile
        // aus game.rs. Die Luecke 1 aus PREREG_action_id_logging.md S2 ist
        // damit geschlossen; der Replayer liest die Kategorie PASS.
        map_err(self.log_and_apply(&Action::Pass, json!({ "type": "pass" })))
    }

    #[pyo3(signature = (player, tile_id, slot_row, slot_col, rotation=0))]
    fn apply_start_tile(&mut self, player: usize, tile_id: usize, slot_row: usize, slot_col: usize, rotation: u32) -> PyResult<()> {
        map_err(apply_start_placement(&mut self.game.state, player, tile_id, slot_row, slot_col, rotation))
    }

    // ── Tiling-Phase ──────────────────────────────────────────────────────────

    fn apply_tiling(
        &mut self,
        player: usize,
        pattern_row: usize,
        slot_row: usize,
        slot_col: usize,
        space_index: usize,
    ) -> PyResult<i32> {
        if self.game.state.phase != Phase::Tiling {
            return Err(PyValueError::new_err("Nicht in der Tiling-Phase."));
        }
        let action = TilingAction { pattern_row, slot_row, slot_col, space_index };
        map_err(self.game.apply_single_tiling(player, &action))
    }

    /// A5 (PREREG_code_cleanup_closeout.md par.3): Spieler- und Reihenindex aus
    /// dem HTTP-Pfad VOR jedem Indexzugriff pruefen -- ein Panic im pyo3-Aufruf
    /// faengt `except Exception` in server.py nicht.
    fn check_player_row(&self, player: usize, pattern_row: usize) -> PyResult<()> {
        if player >= self.game.state.players.len() {
            return Err(PyValueError::new_err(format!("Ungueltiger Spielerindex {player}.")));
        }
        if pattern_row >= self.game.state.players[player].pattern_lines.len() {
            return Err(PyValueError::new_err(format!("Ungueltige Musterreihe {pattern_row}.")));
        }
        Ok(())
    }

    /// Reihe in der Tiling-Phase mit Bonusplättchen komplettieren.
    fn apply_tiling_chips(&mut self, player: usize, pattern_row: usize) -> PyResult<()> {
        self.check_player_row(player, pattern_row)?;
        // Beschriftung VOR dem Anwenden (Nutzer 2026-09-07): greedy waehlt hier,
        // dieselbe Funktion auf demselben Zustand nennt die Auswahl.
        let label = crate::round_end::greedy_chip_alloc(&self.game.state.players[player], pattern_row)
            .map(|idx| crate::round_end::chips_label(&self.game.state.players[player], &idx))
            .unwrap_or_default();
        if !apply_bonus_chips_to_row(&mut self.game.state.players[player], pattern_row) {
            return Err(PyValueError::new_err(format!(
                "Reihe {} nicht mit Chips komplettierbar.",
                pattern_row + 1
            )));
        }
        let name = self.game.state.players[player].name.clone();
        self.game.state.log_event(format!(
            "🎴 {name} komplettiert Reihe {} mit Bonus-Chips ({label})!",
            pattern_row + 1
        ));
        Ok(())
    }

    /// Wie `apply_tiling_chips`, aber mit EXPLIZIT vorgegebener Chip-Auswahl
    /// (Indizes in `players[player].bonus_chips`).
    ///
    /// Warum es das braucht (Vorfall 2026-08-29, `docs/pitfalls.md`): die KI
    /// waehlt ihre Allokation exakt (`ai_tiling_step` unten, Solver-Schritt
    /// `TilingStep::Chips` -> `apply_bonus_chips_with`), `apply_tiling_chips`
    /// dagegen waehlt GREEDY (`round_end.rs::greedy_chip_indices`: ohne zwei
    /// farbgleiche die ersten drei der Hand). Die 🎴-Logzeile nannte die
    /// verbrauchten Chips nicht, `tools/analyze_game_log.py` musste geloggte
    /// KI-Vollendungen deshalb greedy nachspielen -- und verbrannte dabei
    /// Chips, die die echte KI behalten hatte, bis Runden spaeter eine real
    /// gespielte Vollendung unmoeglich wurde.
    ///
    /// Verhalten: dieselbe Regelpruefung wie beide Bestandspfade
    /// (`round_end::chips_complete` via `apply_bonus_chips_with`) PLUS die
    /// Top-down-Sperre, die sonst nur `apply_bonus_chips_to_row` durchsetzt
    /// (Engine-Audit U1, `round_end.rs:464`) -- diese Bindung ist damit nie
    /// permissiver als der Menschen-Pfad, sie darf nur waehlen. Logtext
    /// zeichengleich zu `apply_tiling_chips`, damit die Zeilen-Gegenprobe des
    /// Replayers beide Pfade gleich sieht.
    fn apply_tiling_chips_with(
        &mut self,
        player: usize,
        pattern_row: usize,
        chips: Vec<usize>,
    ) -> PyResult<()> {
        self.check_player_row(player, pattern_row)?;
        if (pattern_row as i32) < self.game.state.players[player].tiled_max_row {
            return Err(PyValueError::new_err(format!(
                "Reihe {} ist top-down gesperrt.",
                pattern_row + 1
            )));
        }
        let label = crate::round_end::chips_label(&self.game.state.players[player], &chips);
        if !apply_bonus_chips_with(&mut self.game.state.players[player], pattern_row, &chips) {
            return Err(PyValueError::new_err(format!(
                "Reihe {} nicht mit dieser Chip-Auswahl komplettierbar.",
                pattern_row + 1
            )));
        }
        let name = self.game.state.players[player].name.clone();
        self.game.state.log_event(format!(
            "🎴 {name} komplettiert Reihe {} mit Bonus-Chips ({label})!",
            pattern_row + 1
        ));
        Ok(())
    }

    /// Alle Chip-Auswahlen, die Reihe `pattern_row` komplettieren koennten --
    /// als JSON-Liste von Index-Listen (`round_end::chip_allocations`,
    /// dedupliziert nach Farb-Signatur). Damit bleibt die REGEL in der Engine:
    /// Aufrufer (der Replayer) waehlt nur aus, statt `chips_complete`
    /// nachzubauen. Die Top-down-Sperre wird hier mitgefiltert, damit die
    /// Kandidatenliste nie etwas anbietet, das `apply_tiling_chips_with`
    /// anschliessend ablehnt.
    fn chip_allocations_json(&self, player: usize, pattern_row: usize) -> String {
        if self.check_player_row(player, pattern_row).is_err() {
            return "[]".to_string();
        }
        let p = &self.game.state.players[player];
        if (pattern_row as i32) < p.tiled_max_row {
            return "[]".to_string();
        }
        let allocs = crate::round_end::chip_allocations(p, pattern_row);
        serde_json::to_string(&allocs).unwrap_or_else(|_| "[]".to_string())
    }

    /// Unplatzierbare Fliesen einer Reihe auf die Strafleiste schieben.
    ///
    /// Code-Review 2026-09-26 Befund 2: vorher ohne jede Pruefung -- Spieler-
    /// und Reihenindex waren Index-Panics, jede nicht leere Reihe (auch eine
    /// platzierbare) liess sich in jeder Phase abraeumen, und Phantom-Fliesen
    /// aus einer Chip-Vollendung landeten als echte Fliesen auf der
    /// Strafleiste. Das Handbuch kennt keine freie "Reihe auf die
    /// Strafleiste"-Aktion: platzierbare Reihen MUESSEN gelegt werden,
    /// unplatzierbare fallen (`engine_manual.md` Phase 2, "Rows that cannot be
    /// placed"). Erlaubt ist darum nur, in der Tiling-Phase eine Reihe des
    /// noch nicht fertigen Spielers vorzuziehen, die `find_unplaceable_rows`
    /// ohnehin am Rundenende abraeumen wuerde.
    ///
    /// "Am Zug" heisst im Tiling: `tiling_done[player]` ist noch falsch. Beide
    /// Seiten tilen unabhaengig voneinander, und `apply_tiling` prueft
    /// `current_player` ebenfalls nicht (die GUI laesst den Menschen tilen,
    /// waehrend `current_player` die KI sein kann, server.py `end_tiling`).
    ///
    /// Die Abraeumung selbst spiegelt `round_end::process_unplaceable_rows`
    /// (round_end.rs:88-111) fuer EINE Reihe: nur echte Fliesen gehen auf
    /// Strafleiste/Turm, der Phantom-Zaehler wird zurueckgesetzt, der
    /// Beobachtungszaehler fuer lange Reihen mitgezaehlt.
    fn move_row_to_floor(&mut self, player: usize, pattern_row: usize) -> PyResult<()> {
        self.check_player_row(player, pattern_row)?;
        if self.game.state.phase != Phase::Tiling {
            return Err(PyValueError::new_err("Nicht in der Tiling-Phase."));
        }
        if self.game.state.tiling_done[player] {
            return Err(PyValueError::new_err(format!(
                "Spieler {player} hat das Tiling bereits beendet."
            )));
        }
        if self.game.state.players[player].pattern_lines[pattern_row].tiles.is_empty() {
            return Err(PyValueError::new_err("Reihe ist leer"));
        }
        if !find_unplaceable_rows(&self.game.state.players[player]).contains(&pattern_row) {
            return Err(PyValueError::new_err(format!(
                "Reihe {} ist nicht unplatzierbar und muss gelegt werden bzw. bleibt liegen.",
                pattern_row + 1
            )));
        }
        let p = &mut self.game.state.players[player];
        let line = &mut p.pattern_lines[pattern_row];
        // `find_unplaceable_rows` liefert nur Reihen mit Farbe und Fliesen.
        let color = match line.color {
            Some(c) => c,
            None => return Err(PyValueError::new_err("Reihe hat keine Farbe.")),
        };
        let tiles: Vec<_> = std::mem::take(&mut line.tiles);
        let phantom = line.phantom_count;
        line.color = None;
        line.phantom_count = 0;
        let real_n = tiles.len().saturating_sub(phantom);
        let overflow = p.add_broken(&vec![color; real_n]);
        if crate::board::LONG_ROW_INDICES.contains(&pattern_row) {
            p.long_rows_cleared_unplaceable_total += 1;
        }
        self.game.state.tower.add(&overflow);
        let name = self.game.state.players[player].name.clone();
        self.game
            .state
            .log_event(format!("{name}: {real_n} unplatzierbare Fliesen → Strafleiste"));
        Ok(())
    }

    /// Beendet das Tiling für einen Spieler (löst ggf. Runden-/Spielende aus).
    fn end_tiling(&mut self, player: usize) -> PyResult<()> {
        // Nachtrag Code-Review 2026-09-26 (Panic-Suche): `Game::end_tiling`
        // indiziert `tiling_done[player]` und rechnet `1 - player` -- ein
        // Index >= 2 war ein Panic statt eines Fehlers.
        if player >= self.game.state.players.len() {
            return Err(PyValueError::new_err(format!("Ungueltiger Spielerindex {player}.")));
        }
        let mv = TilingMove::EndTiling { player };
        map_err(self.game.apply_tiling(&mv, &mut self.rng))
    }

    /// Unplatzierbare Reihen beider Spieler (für /api/tiling/unplaceable).
    fn unplaceable_json(&self) -> String {
        let mut out = Vec::new();
        for (pi, player) in self.game.state.players.iter().enumerate() {
            for ri in find_unplaceable_rows(player) {
                let row = &player.pattern_lines[ri];
                out.push(json!({
                    "player": pi,
                    "pattern_row": ri,
                    "color": row.color.map(|c| c.value()),
                    "count": row.tiles.len(),
                }));
            }
        }
        Value::Array(out).to_string()
    }

    // ── Wertungsplatten / Endwertung ──────────────────────────────────────────

    /// Befund 3 (Code-Review 2026-09-26): IDs pruefen ([`check_scoring_ids`])
    /// und nur VOR Spielbeginn zulassen. Die Wertungsplatten sind Teil des
    /// Spielaufbaus (`engine_manual.md` Abschnitt 6); "vor Spielbeginn" heisst
    /// hier: Runde 1 und mindestens eine Startkuppel noch offen -- vorher
    /// laesst `apply_drafting` keinen Zug zu. Das ist genau das Fenster, in
    /// dem die GUI die Auswahl anbietet (`static/js/app.js` `canEditScoring`:
    /// nicht bestaetigt und nicht alle `start_placed`).
    fn select_scoring(&mut self, ids: Vec<usize>) -> PyResult<()> {
        map_err(check_scoring_ids(&ids))?;
        let s = &self.game.state;
        if s.round_number != 1 || s.phase != Phase::Drafting || !s.players.iter().any(|p| p.start_tile_pending) {
            return Err(PyValueError::new_err(
                "Wertungsplatten koennen nur vor Spielbeginn (vor den Startkuppeln) gewaehlt werden.",
            ));
        }
        self.game.state.scoring_tile_ids = ids.clone();
        self.scoring_confirmed = true;
        self.game.state.log_event(format!("Wertungsplatten gewählt: {ids:?}"));
        Ok(())
    }

    /// Endwertung anwenden; gibt JSON {"end_scoring": {pi: {...}}} zurück.
    fn end_scoring_json(&mut self) -> PyResult<String> {
        if self.game.state.phase != Phase::End {
            return Err(PyValueError::new_err("Spiel noch nicht beendet."));
        }
        let results = self.game.apply_end_scoring();
        let mut per_player = serde_json::Map::new();
        for (pi, res) in results.iter().enumerate() {
            let mut entry = serde_json::Map::new();
            for d in &res.details {
                entry.insert(
                    d.id.to_string(),
                    json!({ "name": d.name, "emoji": d.emoji, "desc": d.description, "score": d.score }),
                );
            }
            entry.insert("total".to_string(), json!(res.total));
            per_player.insert(pi.to_string(), Value::Object(entry));
        }
        Ok(json!({ "end_scoring": Value::Object(per_player) }).to_string())
    }

    // ── KI (MCTS) ─────────────────────────────────────────────────────────────

    /// Führt EINEN KI-Zug für den aktuellen Spieler aus und gibt
    /// `{applied, phase, action, done, debug}` als JSON zurück. Drafting → MCTS
    /// (mit Debug-Baum); Tiling → exakter DFS-Solver (schlankes Debug, kein Baum).
    /// Server ruft dies nur, wenn die KI am Zug ist.
    #[pyo3(signature = (simulations=300, log=false))]
    fn ai_step_json(&mut self, simulations: u32, log: bool) -> PyResult<String> {
        match self.game.state.phase {
            Phase::Tiling => self.ai_tiling_step(),
            Phase::Drafting => self.ai_drafting_step(simulations, log),
            other => Ok(json!({
                "applied": false,
                "phase": other.as_str(),
                "reason": "keine KI-Aktion (terminale Phase?)",
            })
            .to_string()),
        }
    }

    /// Wie `ai_step_json`, aber mit dem geladenen Netz (`load_net` zuvor
    /// aufrufen) statt der Heuristik. Tiling bleibt der exakte DFS-Solver
    /// (netzunabhängig, wie im Self-Play/Arena). Blattbewertung ist immer der
    /// exakte DFS-Solver (kein Value-Head mehr). Fehler, falls kein Netz
    /// geladen ist.
    #[pyo3(signature = (simulations=200, c_puct=1.5, log=false))]
    fn ai_step_net_json(&mut self, simulations: u32, c_puct: f64, log: bool) -> PyResult<String> {
        match self.game.state.phase {
            Phase::Tiling => self.ai_tiling_step(),
            Phase::Drafting => self.ai_drafting_net_step(simulations, c_puct, log),
            other => Ok(json!({
                "applied": false,
                "phase": other.as_str(),
                "reason": "keine KI-Aktion (terminale Phase?)",
            })
            .to_string()),
        }
    }

    /// Wie `ai_debug_json`, aber mit dem geladenen Netz: Analyse-Dict mit
    /// echten Netz-Priors (`net_prob`/`net_prob_norm`) UND PUCT-Such-Stats
    /// je Wurzelkind, ohne einen Zug auszuführen. Task #95: `collect_trace=true`
    /// -- der EINZIGE Aufrufer, der den ROOT-Value-Breakdown (`value_debug`)
    /// UND den granularen Gumbel-Trace (`gumbel_trace`) anfordert (reiner
    /// Analyse-Endpunkt für `/api/ai/debug`, kein Zug wird angewendet, kein
    /// Self-Play-/Arena-Performance-Pfad betroffen).
    #[pyo3(signature = (simulations=200, c_puct=1.5))]
    fn ai_debug_net_json(&self, simulations: u32, c_puct: f64) -> PyResult<String> {
        let net = self.net.as_ref().ok_or_else(|| {
            PyValueError::new_err("Kein Netz geladen — load_net() zuvor aufrufen.")
        })?;
        let sims = net_mcts::net_effective_sims(simulations, drafting_actions(&self.game.state).len());
        let mut rng = self.debug_rng();
        // Wie der echte Zug (`ai_drafting_net_step`): Konfiguration der PARTIE. Ohne geladene
        // Spec ist das `from_env()`, also exakt `net_search_with_tree` (bitgleich); mit
        // Champion-Spec zeigen Hinweis und Analyse die Suche, die der Champion wirklich spielt.
        let (_chosen, analysis) = net_mcts::net_search_with_tree_with_config(
            net, &self.game.state, sims, c_puct, false, &mut rng, None, true, self.search_config,
        );
        Ok(analysis.to_string())
    }

    /// Analysiert die aktuelle Stellung per MCTS OHNE Zug auszuführen
    /// (für /api/ai/debug). Gibt das debug.html-Analyse-Dict zurück.
    #[pyo3(signature = (simulations=300))]
    fn ai_debug_json(&self, simulations: u32) -> String {
        let n = drafting_actions(&self.game.state).len();
        let sims = dynamic_sims(simulations, n);
        let mut rng = self.debug_rng();
        let view = self.heuristic_view(&mut rng);
        let (_chosen, analysis) = search_with_tree(
            &view,
            sims,
            AI_C,
            &mut rng,
            AI_TREE_DEPTH,
            AI_TREE_TOPK,
            None,
        );
        analysis.to_string()
    }

    /// Platziert die Startkachel der KI per einfacher Farb-Häufigkeits-Heuristik
    /// (gemeinsamer Helfer mit Self-Play/Arena, siehe `self_play::choose_start_placement`).
    /// Gibt das gewählte Move-Dict zurück.
    ///
    /// `PREREG_start_dome_choice.md` par.9c: laeuft die Partie im NETZ-Modus
    /// (`load_net` gerufen) UND steht `MOSAIC_START_BY_SEARCH` (bzw. das
    /// Spec-Feld, das `server.py` in den Knopf uebersetzt) auf 1, SUCHT die
    /// KI ihre Startsetzung. Heuristik-Modus und Knopf 0 legen wie bisher per
    /// Handregel -- dort wird `SearchConfig::from_env` zwar gelesen, aber
    /// kein Netz angefasst und keine Zufallszahl gezogen.
    #[pyo3(signature = (player, simulations=300))]
    fn ai_start_tile_json(&mut self, player: usize, simulations: u32) -> PyResult<String> {
        // Nachtrag Code-Review 2026-09-26 (Panic-Suche): `player` kommt im
        // Server aus `_ai_player`, beim Log-Replay ungeprueft aus dem Log-Kopf;
        // die Startplatzierungs-Wahl indiziert damit `players`.
        if player >= self.game.state.players.len() {
            return Err(PyValueError::new_err(format!("Ungueltiger Spielerindex {player}.")));
        }
        let cfg = net_mcts::SearchConfig::from_env();
        let searched = match (cfg.start_by_search, self.net.as_ref()) {
            (1, Some(net)) => {
                // Eigener, aus (seed, move_seq) abgeleiteter Such-RNG --
                // dieselbe Trennung wie bei `ai_drafting_net_step`, damit
                // `self.rng` sich nur durch echte Zustandsereignisse bewegt.
                self.move_seq += 1;
                let mut rng =
                    StdRng::seed_from_u64(net_mcts::derive_search_seed(self.seed, self.move_seq));
                net_mcts::search_start_placement(
                    net, &self.game.state, player, simulations, false, &mut rng, &cfg,
                )
                .map(|s| s.chosen_placement())
            }
            _ => None,
        };
        let (tile_id, r, c, rot) = match searched {
            Some(p) => p,
            None => crate::self_play::choose_start_placement(&self.game.state, player)
                .ok_or_else(|| PyValueError::new_err("Keine Startkachel platzierbar."))?,
        };
        map_err(apply_start_placement(&mut self.game.state, player, tile_id, r, c, rot))?;
        Ok(json!({
            "type": "dome",
            "tile_id": tile_id,
            "slot_row": r,
            "slot_col": c,
            "rotation": rot,
            "is_start": true,
            "description": format!("Startkachel #{tile_id} → ({r},{c}) {rot}°"),
        })
        .to_string())
    }
}

// Interne KI-Schritt-Helfer (kein PyO3-Export).
impl PyGame {
    /// PREREG_action_id_logging.md, Stueck S2: schreibt EINE maschinenlesbare
    /// Zeile je angewandter Drafting-Aktion in den Log-Strom -- die
    /// Aktions-ID aus DEMSELBEN Raum, gegen den der Policy-Kopf trainiert
    /// (`features::action_to_id`, `NUM_ACTIONS` = 414 seit Weg A/R3, damals 406), plus die kanonischen
    /// Felder als Rueckfallebene, falls sich der Raum spaeter verschiebt.
    ///
    /// ```text
    /// #a {"id":137,"p":0,"a":{"type":"stone", ...}}
    /// ```
    ///
    /// DREI Eigenschaften, die beim Aendern zu halten sind:
    ///
    ///  1. **Nur der gespeicherte Strom.** Die Zeile geht in `state.log` und
    ///     damit ueber `log_since` in die Datei -- die UI-Ansicht filtert sie
    ///     wieder heraus (`serialize.rs::state_to_json`, Nutzer-Vorgabe
    ///     2026-08-18: "am log der in index.html angezeigt wird brauchst
    ///     nichts ändern").
    ///  2. **VOR dem Anwenden.** `action_to_id_direct` liest Fabrik- und
    ///     Ablage-POSITIONEN, die der Zug selbst verschiebt; und `p` ist der
    ///     Spieler am Zug, nicht der danach.
    ///  3. **Eigenes Praefix, kein bestehender Logtext geaendert.** Die drei
    ///     Leser am Logtext (`analyze_game_log.py`, `plate_points_from_arena.py`,
    ///     `tools/hooks/pre-push`) bleiben unberuehrt -- geprueft am
    ///     2026-08-18 per Injektion in eine echte Partie (par.4-Sperre).
    ///
    /// Kein `log_event`: das wuerde das "[Rn] "-Praefix voranstellen und die
    /// Zeile damit in die Textklassifikation der Leser ziehen.
    fn push_action_id_line(&mut self, id: usize, ui: Value) {
        let p = self.game.state.current_player;
        self.game
            .state
            .log
            .push(format!("#a {}", json!({ "id": id, "p": p, "a": ui })));
    }

    /// `push_action_id_line` + `apply_drafting`, atomar: schlaegt das Anwenden
    /// fehl, verschwindet auch die Zeile wieder (sonst behauptete das Log eine
    /// Aktion, die nie stattgefunden hat).
    fn log_and_apply(&mut self, a: &Action, ui: Value) -> Result<(), String> {
        let id = crate::self_play::action_to_id_direct(&self.game.state, a);
        let mark = self.game.state.log.len();
        self.push_action_id_line(id, ui);
        match self.game.apply_drafting(a) {
            Ok(()) => Ok(()),
            Err(e) => {
                // Nur die EIGENE Zeile zuruecknehmen. Zwischen `mark` und dem
                // Fehler kann bei mehrstufigen Zuegen (Kuppel: Slot, dann
                // Rotation) schon echter Logtext stehen -- ein `truncate(mark)`
                // wuerde den mit loeschen.
                if self.game.state.log.get(mark).is_some_and(|l| l.starts_with("#a ")) {
                    self.game.state.log.remove(mark);
                }
                Err(e)
            }
        }
    }
}

// Interne KI-Schritt-Helfer (kein PyO3-Export).
impl PyGame {
    /// Separate RNG für reine Debug-/Analyse-Endpunkte (`ai_debug_*`): Die
    /// Suche braucht Zufall, darf aber den Spiel-RNG NICHT fortschreiten
    /// lassen — sonst verschiebt ein KI-Debugger-Aufruf während der Partie
    /// unsichtbar den RNG-Zustand, und das Spiel ist ab der nächsten
    /// Beutel-Neumischung (`Bag::refill_from_tower`) nicht mehr aus dem
    /// Spiel-Log reproduzierbar (bricht die Replay-Validierung in
    /// tools/analyze_game_log.py). `StdRng` ist bewusst nicht klonbar,
    /// daher eine frische, vom Partie-Seed abgeleitete Instanz pro Aufruf
    /// (deterministisch: gleiche Stellung → gleiche Analyse).
    fn debug_rng(&self) -> StdRng {
        StdRng::seed_from_u64(self.seed ^ 0xDEB0_6DEB_06DE_B06D)
    }
    /// Stellung fuer die Heuristik-Suche der GUI, Verdecktes neu gezogen: `mcts::build_tree` mischt selbst nicht und saehe
    /// sonst die echten Stapelplatten und Bonusplaettchen (Review 2026-12-28, M6). Dieselbe Funktion wie an der Wurzel der
    /// Netzsuche. NUR hier: die Heuristik der Arenen und der eingefrorene Anker bleiben, wie sie gemessen sind.
    fn heuristic_view(&self, rng: &mut StdRng) -> GameState {
        let mut view = self.game.state.clone();
        let viewer = view.current_player;
        net_mcts::determinize_hidden_information_for(&mut view, viewer, rng);
        view
    }
    /// Drafting-Zug per MCTS (mit Debug-Baum). `log=true` schneidet den exakten
    /// Such-Trace mit und hängt ihn als `log_text` an.
    fn ai_drafting_step(&mut self, simulations: u32, log: bool) -> PyResult<String> {
        let actions = drafting_actions(&self.game.state);
        if actions.is_empty() {
            return Ok(json!({
                "applied": false,
                "phase": self.game.state.phase.as_str(),
                "reason": "keine Drafting-Aktion",
            })
            .to_string());
        }

        let mut lines: Vec<String> = Vec::new();
        let mv: SearchMove;
        let analysis: Value;
        if actions.len() == 1 {
            // Nur eine legale Aktion → direkt wählen, keine Simulationen
            // (eine erzwungene Wahl muss nicht durchgerechnet werden).
            mv = SearchMove::Draft(actions.into_iter().next().unwrap());
            let mj = search_move_json(&mv, Some(&self.game.state)); // { type, description, category, move }
            if log {
                lines.push("Nur eine legale Drafting-Aktion — direkt gewaehlt (0 Simulationen).".to_string());
            }
            analysis = json!({
                "simulations": 0,
                "num_actions": 1,
                "max_depth": 0,
                "single_action": true,
                "moves": [ {
                    "description": mj["description"],
                    "category": mj["category"],
                    "action_id": mj["type"],
                    "mcts_share": 1.0,
                    "mcts_visits": 0,
                    "mcts_win_pct": null,
                    "max_depth": 0,
                    "chosen": true,
                } ],
            });
        } else {
            let sims = dynamic_sims(simulations, actions.len());
            let logger = if log { Some(&mut lines) } else { None };
            // PREREG_search_rng_split.md: eigener, aus (seed, move_seq)
            // abgeleiteter RNG statt `self.rng` -- siehe Feld-Kommentar an
            // `PyGame::move_seq`. `self.rng` bleibt dadurch nur noch durch
            // echte Zustands-Ereignisse belegt, unabhaengig von `simulations`.
            self.move_seq += 1;
            let mut search_rng = StdRng::seed_from_u64(net_mcts::derive_search_seed(self.seed, self.move_seq));
            // PREREG_difficulty_levels.md par.12c Schritt 2: die Variante kommt
            // aus der Suchkonfiguration DIESER Partie, nicht mehr hart als Hv1.
            // Ohne geladene Stufen-Spec steht dort `from_env()`, und das ist
            // Hv1 -- Bestandsverhalten also bit-identisch (`net_mcts.rs`
            // `from_env` setzt die Variante bewusst fest, s. dortiger
            // Kommentar).
            let view = self.heuristic_view(&mut search_rng);
            let (chosen, a) = crate::mcts::search_with_tree_variant(
                &view,
                sims,
                AI_C,
                &mut search_rng,
                AI_TREE_DEPTH,
                AI_TREE_TOPK,
                logger,
                self.search_config.heuristic_variant,
            );
            match chosen {
                Some(m) => {
                    mv = m;
                    analysis = a;
                }
                None => {
                    return Ok(json!({
                        "applied": false,
                        "phase": self.game.state.phase.as_str(),
                        "reason": "keine Drafting-Aktion",
                    })
                    .to_string());
                }
            }
        }
        // Log-Text VOR dem Anwenden bauen (Kopf nutzt den Pre-Move-Zustand).
        let log_text = if log {
            let mut t = search_log_header(&self.game.state, &analysis);
            for l in &lines {
                t.push_str(l);
                t.push('\n');
            }
            Some(t)
        } else {
            None
        };

        // Heuristik (Stufe 1) braucht die sequenzielle Stapel-Zieh-Aufloesung
        // nicht (Nutzer-Vorgabe) -- einfach die gewaehlte Aktion einmalig
        // anwenden. Bei DrawStackPeek endet der Zug nicht; ein Folgeaufruf
        // dieser Methode (naechster KI-Zug) entscheidet dann ganz normal
        // ueber weiterziehen/waehlen, wie der Rest der Heuristik-Suche auch.
        let action_json = search_move_json(&mv, Some(&self.game.state));
        let SearchMove::Draft(a) = &mv;
        // PREREG_action_id_logging.md S2: die KI-Aktion traegt ihre ID genauso
        // wie die menschliche -- sonst waere nur die halbe Partie exakt
        // replaybar. `action_to_env_dict` liefert die kanonischen Felder, die
        // `action_to_id` konsumiert (Rueckfallebene, par.5).
        // Seit 2026-09-07 auch fuer `Pass` (eigene Text- und `#a`-Zeile, wie
        // im Mensch-Pfad `apply_pass`); die fruehere Ausnahme ist weg.
        let mark_len = self.game.state.log.len();
        let id = crate::self_play::action_to_id_direct(&self.game.state, a);
        let ui = crate::self_play::action_to_env_dict(&self.game.state, a);
        self.push_action_id_line(id, ui);
        if let Err(e) = self.game.apply_drafting(a) {
            if self.game.state.log.get(mark_len).is_some_and(|l| l.starts_with("#a ")) {
                self.game.state.log.remove(mark_len);
            }
            return Err(PyValueError::new_err(e));
        }

        let mut obj = serde_json::Map::new();
        obj.insert("applied".into(), json!(true));
        obj.insert("phase".into(), json!(self.game.state.phase.as_str()));
        obj.insert("action".into(), action_json);
        obj.insert("done".into(), json!(self.game.is_over()));
        obj.insert("debug".into(), analysis);
        if let Some(t) = log_text {
            obj.insert("log_text".into(), json!(t));
        }
        Ok(Value::Object(obj).to_string())
    }

    /// Drafting-Zug per Netz-PUCT (mit Priors+Such-Stats-Analyse). Erfordert
    /// zuvor `load_net()`. `log=true` hängt einen vollen Sim-für-Sim-Trace an
    /// (Selection/Expansion/Eval/Backprop je Simulation, analog zur Heuristik).
    /// Task #95: `collect_trace=true` -- anders als die Massen-Aufrufstellen
    /// (Self-Play/Arena laufen NIE über `net_search_with_tree`, sondern über
    /// `net_search_drafting_action`/`net_root_child_stats_and_policy`, siehe dortige
    /// Kommentare) ist dies ein EINZELNER Zug pro menschlichem Klick im
    /// Server (Mensch-vs-KI) -- der zusätzliche Root-Value-Forward-Pass fällt
    /// hier nicht ins Gewicht, macht die Debug-Historie (`/api/ai/debug_history`,
    /// `debug.html`) aber erst nutzbar (sonst wäre `value_debug`/`gumbel_trace`
    /// dort permanent `null`).
    fn ai_drafting_net_step(&mut self, simulations: u32, c_puct: f64, log: bool) -> PyResult<String> {
        let net = self.net.as_ref().ok_or_else(|| {
            PyValueError::new_err("Kein Netz geladen — load_net() zuvor aufrufen.")
        })?;
        // `PREREG_dome_return_order.md` par.14 (Nutzer 2026-09-25: "die gui muss
        // spielen wie gemessen"): dasselbe Tor wie in der Spielschleife
        // (`self_play.rs:3820`), aus derselben Pruefung. Ohne diese Zeile stand
        // `extended_action_nodes` hier immer auf `false` (`state.rs:577`), und die
        // GUI-KI spielte an DREI Stellen einen anderen Agenten als den gemessenen:
        // Mondstapel-Reihenfolge kanonisch statt gesucht (406-410), Stapelzug in
        // einem Stueck aufgeloest statt Teilzug fuer Teilzug, Rueckgabe per
        // `return_order_mode` statt als eigener Suchknoten (411-413).
        //
        // Gesetzt wird es fuer den Spieler AM ZUG, also die KI -- diese Methode ruft
        // `server.py` nur fuer `_ai_player` (`/api/ai/move`). Die Seite des Menschen
        // bleibt aus: sie hat kein Netz, und ihr Stapelzug laeuft weiter ueber
        // `apply_dome_stack_choose`. Je Schritt neu gesetzt statt einmal beim Laden,
        // weil eine neue Partie oder ein geladener Spielstand das Feld zuruecksetzt
        // (`serialize.rs:1274`).
        //
        // Der Stapelzug wird damit zu mehreren `/api/ai/move`-Aufrufen; das Frontend
        // ruft nach, solange die KI am Zug ist (`app.js` triggerAIMove), und
        // `current_player` wechselt erst mit der Rotation (`game.rs:705`).
        let pi = self.game.state.current_player;
        self.game.state.extended_action_nodes[pi] =
            net_mcts::net_supports_extended_action_nodes(net);
        // K2-Tor: dieselbe Seitenregel wie die Spielschleife (self_play.rs,
        // `unified_game_loop`). Die Netz-KI hoert damit als eigener Teilzug auf.
        self.game.state.stack_stop_node[pi] = net_mcts::net_supports_stack_stop_node(net);
        let actions = drafting_actions(&self.game.state);
        if actions.is_empty() {
            return Ok(json!({
                "applied": false,
                "phase": self.game.state.phase.as_str(),
                "reason": "keine Drafting-Aktion",
            })
            .to_string());
        }

        let sims = net_mcts::net_effective_sims(simulations, actions.len());
        let mut lines: Vec<String> = Vec::new();
        let logger = if log { Some(&mut lines) } else { None };
        // PREREG_search_rng_split.md: siehe `ai_drafting_step`-Kommentar --
        // eigener RNG statt `self.rng`.
        self.move_seq += 1;
        let mut search_rng = StdRng::seed_from_u64(net_mcts::derive_search_seed(self.seed, self.move_seq));
        let (chosen, analysis) =
            // PREREG_difficulty_levels.md par.12c Schritt 2: Konfiguration der
            // PARTIE statt `from_env` im Rumpf. Ohne geladene Stufen-Spec steht
            // dort genau `from_env()`, der Zug ist also bit-identisch zu vorher
            // -- Bedingung dafuer, dass die Netz-Paritaets-Fixture sich nicht
            // bewegt.
            net_mcts::net_search_with_tree_with_config(
                net, &self.game.state, sims, c_puct, false, &mut search_rng, logger, true,
                self.search_config,
            );
        let a = match chosen {
            Some(a) => a,
            None => {
                return Ok(json!({
                    "applied": false,
                    "phase": self.game.state.phase.as_str(),
                    "reason": "keine Drafting-Aktion",
                })
                .to_string());
            }
        };

        // Log-Text VOR dem Anwenden bauen (Kopf nutzt den Pre-Move-Zustand).
        let log_text = if log {
            let mut t = net_mcts::net_search_log_header(&self.game.state, &analysis);
            for l in &lines {
                t.push_str(l);
                t.push('\n');
            }
            Some(t)
        } else {
            None
        };

        // Stufe 2 (Netz): DrawStackPeek wird ueber apply_chosen_action komplett
        // aufgeloest (mehrere echte Zuege bis Wahl+Platzierung) -- die
        // zurueckgegebene Aktion ist die tatsaechlich final ausgefuehrte
        // (bei DrawStackPeek also das konkrete DrawStack, nicht der Peek).
        // `a` stammt aus `drafting_actions()`, kann bei zweistufigen Zuegen
        // (Kuppel/Stapel-Rotation) aber trotzdem an Stufe 2 scheitern (siehe
        // `apply_chosen_action`-Kommentar) -- NICHT verschlucken: sonst
        // meldet der Server `applied: true` fuer einen nie angewendeten Zug
        // und Engine-/Server-Zustand laufen auseinander.
        // PREREG_action_id_logging.md S2, mit EINER bewussten Luecke: startet
        // die Netz-KI einen Stapel-Zug (`DrawStackPeek`), loest
        // `apply_chosen_action` intern eine ganze FOLGE von Aktionen auf
        // (mehrfach weiterziehen, dann waehlen, dann rotieren, siehe
        // self_play.rs::resolve_and_apply_stack_draw). Die Zwischen-Zustaende
        // sind hier nicht greifbar, und die Funktion liegt im Self-Play-
        // Heisspfad -- sie bekommt deshalb KEINEN Logging-Haken (par.6: "keine
        // Aenderung an Suche, Wertung oder Self-Play"). Fuer diesen Fall bleibt
        // es beim Textweg, den der Replay ohnehin beherrscht (STACK_PEEK/
        // DOME_PLACE); S3 faellt dort automatisch darauf zurueck.
        if !matches!(a, Action::DrawStackPeek | Action::Pass) {
            let id = crate::self_play::action_to_id_direct(&self.game.state, &a);
            let ui = crate::self_play::action_to_env_dict(&self.game.state, &a);
            self.push_action_id_line(id, ui);
        }
        let mark = self.game.state.log.len();
        // `PREREG_dome_return_order.md` par.4: bei einem Stapelzug waehlt die
        // Aufloesung die Rueckgabe-Reihenfolge nach `MOSAIC_RETURN_ORDER_MODE`
        // -- Modus 0 (Default) ist byte-identisch zum Bestand. Knopf aus der
        // Umgebung, kein Spec-Pfad (wie `ai_tiling_step`).
        let return_order_mode = crate::net_mcts::SearchConfig::from_env().return_order_mode;
        let resolved = match crate::self_play::apply_chosen_action_with(
            &mut self.game,
            a,
            self.net.as_ref(),
            return_order_mode,
            // par.11: die ERZEUGUNGS-Streuung der Rueckgabe-Reihenfolge wirkt
            // nur im aufzeichnenden Self-Play, nie in der GUI.
            None,
        ) {
            Ok(resolved) => resolved,
            Err(e) => {
                // Angekuendigte, aber nie angewandte Aktion wieder entfernen --
                // dieselbe Regel wie in `log_and_apply`. `mark` zeigt hinter die
                // `#a`-Zeile, deshalb `mark - 1`.
                if mark > 0
                    && self.game.state.log.get(mark - 1).is_some_and(|l| l.starts_with("#a "))
                {
                    self.game.state.log.remove(mark - 1);
                }
                return Ok(json!({
                    "applied": false,
                    "phase": self.game.state.phase.as_str(),
                    "reason": format!("apply_chosen_action fehlgeschlagen: {e}"),
                })
                .to_string());
            }
        };
        let action_json = search_move_json(&SearchMove::Draft(resolved), Some(&self.game.state));

        let mut obj = serde_json::Map::new();
        obj.insert("applied".into(), json!(true));
        obj.insert("phase".into(), json!(self.game.state.phase.as_str()));
        obj.insert("action".into(), action_json);
        obj.insert("done".into(), json!(self.game.is_over()));
        obj.insert("debug".into(), analysis);
        if let Some(t) = log_text {
            obj.insert("log_text".into(), json!(t));
        }
        Ok(Value::Object(obj).to_string())
    }

    /// Tiling-Zug per exaktem DFS-Solver. Wendet den optimalen nächsten Schritt
    /// an; liefert ein schlankes Debug-Dict (kein MCTS-Baum).
    fn ai_tiling_step(&mut self) -> PyResult<String> {
        let pi = self.game.state.current_player;
        let optimal = solve_round_final_score(&self.game.state, pi);
        // Exakte Chip-Allokationssuche für den ECHTEN Zug (einmal pro Schritt).
        // Waehrend des Tilings werden keine neuen Kuppelplatten gelegt (Regel) --
        // liefert der Solver `End`, ist die Tiling-Phase fuer diesen Spieler
        // wirklich zu Ende (offene volle Reihen ohne Slot bleiben liegen).
        //
        // Task #20: ist ein Netz geladen (`self.net`), wird derselbe
        // Stichentscheid wie im Rust-Self-Play-Pfad angewendet (siehe
        // `self_play.rs::resolve_tiling_step`/`net_tiling_tiebreak_value`) --
        // hinter `net_tiling_tiebreak` + Rundenfenster 2-4, sonst
        // exakt `best_first_step_exact`. Ohne geladenes Netz (`self.net ==
        // None`, Heuristik-Debug-Sitzung) unveraendert.
        let step = match self.net.as_ref() {
            Some(net) => {
                let evaluator =
                    |final_state: &GameState| crate::self_play::net_tiling_tiebreak_value(net, final_state, pi);
                // GUI-Sitzung liest den Knopf aus der Umgebung (kein
                // Spec-Pfad hier), wie jeder andere Env-Knopf des Spielbetriebs.
                let sc = crate::net_mcts::SearchConfig::from_env();
                // S0 (`tiling_value_select`, Spec-Feld OHNE Env-Knopf): nur wenn die
                // Partie eine Spec geladen hat (`load_search_spec`). Ohne Spec ist
                // das Feld aus (`from_env`), der Zweig also nie betreten und der
                // 2D-Pfad bitgleich.
                if crate::self_play::s0_applies(&self.search_config, Some(net), &self.game.state) {
                    crate::self_play::resolve_tiling_step_s0(&self.game.state, pi, net, &self.search_config)
                } else if crate::self_play::round5_enumeration_applies(&self.search_config, &self.game.state) {
                    // SR5 (Spec-Feld, Runde 5): derselbe Schritt wie in der Arena.
                    crate::self_play::resolve_tiling_step_round5_enumeration(
                        &self.game.state, pi, Some(net),
                        self.search_config.heuristic_variant, sc.net_tiling_tiebreak,
                    )
                    .0
                } else {
                best_first_step_exact_or_valued_with_tiebreak(
                    &self.game.state, pi, Some(&evaluator),
                    // par.16.10: die GUI-Sitzung liest auch diesen Knopf aus
                    // der Umgebung (kein Spec-Pfad hier), Default 1 = Bestand.
                    sc.net_tiling_tiebreak,
                )
                }
            }
            None => best_first_step_exact_or_valued(&self.game.state, pi, None),
        };

        let (typ, desc, cat, mv): (&str, String, &str, Value) = match step {
            TilingStep::Place(ta) => {
                map_err(self.game.apply_single_tiling(pi, &ta))?;
                (
                    "tiling",
                    format!("Tiling R{} → Slot({},{}) Sp{}", ta.pattern_row + 1, ta.slot_row, ta.slot_col, ta.space_index),
                    "tiling",
                    tiling_action_to_dict(&ta),
                )
            }
            TilingStep::Chips { row, chips } => {
                // Exakt die vom Solver gewählte Plättchen-Allokation anwenden.
                let label = crate::round_end::chips_label(&self.game.state.players[pi], &chips);
                if !apply_bonus_chips_with(&mut self.game.state.players[pi], row, &chips) {
                    return Err(PyValueError::new_err("KI: Chip-Komplettierung fehlgeschlagen."));
                }
                // Logging-Luecke geschlossen (2026-08-07, Watchlist-Messartefakt):
                // der Menschen-Pfad `apply_tiling_chips` (oben, ~Zeile 298) loggt
                // die Reihen-Komplettierung per Bonuschip, dieser KI-Pfad (Solver-
                // Schritt `TilingStep::Chips`) tat es bisher NICHT -- identischer
                // Wortlaut wie dort, damit `analyze_game_log.py`s 🎴-Regex beide
                // Akteure gleich erfasst.
                let name = self.game.state.players[pi].name.clone();
                self.game.state.log_event(format!(
                    "🎴 {name} komplettiert Reihe {} mit Bonus-Chips ({label})!",
                    row + 1
                ));
                ("use_chips", format!("Chips R{}", row + 1), "chip", json!({ "type": "use_chips", "pattern_row": row }))
            }
            TilingStep::End => {
                map_err(self.game.apply_tiling(&TilingMove::EndTiling { player: pi }, &mut self.rng))?;
                ("end_tiling", "Tiling beenden".to_string(), "pass", json!({ "type": "end_tiling" }))
            }
        };

        // Schlankes, debug.html-kompatibles Debug-Dict (kein Baum).
        let debug = json!({
            "current_player": pi,
            "ai_player": pi,
            "value": Value::Null,
            "win_pct": Value::Null,
            "has_net": false,
            "simulations": 0,
            "num_actions": 1,
            "max_depth": 0,
            "ai_action": 0,
            "solver": "dfs",
            "dfs_optimal_score": optimal,
            "moves": [json!({
                "action_id": 0,
                "type": typ,
                "description": desc.clone(),
                "category": cat,
                "net_prob": Value::Null,
                "net_prob_norm": Value::Null,
                "mcts_visits": 0,
                "mcts_share": 1.0,
                "mcts_q": Value::Null,
                "mcts_win_pct": Value::Null,
                "max_depth": 0,
                "shaping": optimal as f64,
                "chosen": true,
            })],
            "tree": Value::Null,
        });

        Ok(json!({
            "applied": true,
            "phase": self.game.state.phase.as_str(),
            "action": json!({ "type": typ, "description": desc, "category": cat, "move": mv }),
            "done": self.game.is_over(),
            "debug": debug,
        })
        .to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::setup_new_game;
    use crate::tile::TileColor::Rot;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    /// M6: die Heuristik der GUI sieht eine geratene Welt. Zwei Partien, die sich nur im Verdeckten unterscheiden, geben ihr
    /// denselben Kuppelstapel; die Menge der verdeckten Plaettchen bleibt, ihre Verteilung nicht.
    #[test]
    fn heuristic_view_hides_what_the_player_cannot_know() {
        let hidden = |s: &GameState| -> Vec<usize> {
            let in_factories = s.factories.iter().filter(|f| !f.bonus_chip_revealed).filter_map(|f| f.bonus_chip.as_ref());
            s.bonus_chip_pool.iter().chain(in_factories).map(|c| c.chip_id).collect()
        };
        let (mut twins, mut chips_moved) = (0, 0);
        for seed in 0..40u64 {
            let Some((a, b)) = crate::stack_stop_tests::unknown_twins(seed) else { continue };
            let views: Vec<GameState> = [a, b]
                .into_iter()
                .map(|g| {
                    let mut game = test_game("a", "b", seed);
                    game.game = g;
                    let view = game.heuristic_view(&mut StdRng::seed_from_u64(seed));
                    let (mut before, mut after) = (hidden(&game.game.state), hidden(&view));
                    chips_moved += usize::from(before != after);
                    before.sort_unstable();
                    after.sort_unstable();
                    assert_eq!(before, after, "seed {seed}: Menge der verdeckten Plaettchen");
                    view
                })
                .collect();
            let ids = |s: &GameState| s.dome_tile_pool.iter().map(|t| t.tile_id).collect::<Vec<_>>();
            assert_eq!(ids(&views[0]), ids(&views[1]), "seed {seed}: echter Stapel scheint durch");
            twins += 1;
        }
        assert!(twins >= 4 && chips_moved > 0, "{twins} Zwillinge, {chips_moved} mit neuen Plaettchen");
    }

    /// `PyGame::new` gibt seit Befund 4 ein `PyResult` zurueck. Kein `unwrap`/
    /// `expect` auf dem `PyErr` (dessen Debug-Ausgabe braucht den Interpreter,
    /// s. `explicit_chip_allocation_survives_where_greedy_starves`).
    fn test_game(a: &str, b: &str, seed: u64) -> PyGame {
        match PyGame::new((a.into(), b.into()), 0, Some(seed), None) {
            Ok(g) => g,
            Err(_) => panic!("PyGame::new mit gueltigen Eingaben muss gelingen"),
        }
    }

    /// Vollstaendiger Zustandsabdruck (exaktes JSON) plus die Bindungsfelder.
    fn snapshot(pg: &PyGame) -> (String, bool) {
        (
            crate::serialize::state_to_json_exact(&pg.game.state, pg.scoring_confirmed).to_string(),
            pg.scoring_confirmed,
        )
    }

    /// Partie direkt nach beiden Startkuppeln (Drafting, Runde 1).
    fn game_after_start_tiles(seed: u64) -> PyGame {
        let mut pg = test_game("P1", "P2", seed);
        for p in [1usize, 0] {
            assert!(pg.ai_start_tile_json(p, 300).is_ok(), "Startkuppel {p}");
        }
        assert!(pg.game.state.players.iter().all(|p| !p.start_tile_pending));
        pg
    }

    // ── Code-Review 2026-09-26: Bindungen weisen illegale Eingaben ab ────────

    /// Befund 4: Startspieler ausserhalb 0/1 ist ein Fehler, kein Panic; 0 und
    /// 1 gehen weiter.
    #[test]
    fn new_rejects_first_player_out_of_range() {
        for fp in [2usize, 3, 99, usize::MAX] {
            assert!(PyGame::new(("A".into(), "B".into()), fp, Some(1), None).is_err(), "first_player={fp}");
        }
        for fp in [0usize, 1] {
            let pg = PyGame::new(("A".into(), "B".into()), fp, Some(1), None);
            assert!(pg.is_ok(), "first_player={fp} muss gehen");
            if let Ok(pg) = pg {
                assert_eq!(pg.game.state.current_player, fp);
            }
        }
    }

    /// Befund 3: Duplikate, IDs ausserhalb des Katalogs, Ausschluss-Paare und
    /// falsche Anzahl werden abgewiesen -- ohne Zustandsaenderung.
    #[test]
    fn select_scoring_rejects_bad_ids_and_leaves_state_untouched() {
        let mut pg = test_game("P1", "P2", 7);
        let before = snapshot(&pg);
        for ids in [
            vec![1usize, 1, 1],
            vec![1, 2, 1],
            vec![8, 9, 10],
            vec![0, 1, 8],
            vec![0, 7, 1], // Ausschluss-Paar (0, 7)
            vec![0, 1],
            vec![0, 1, 2, 3],
        ] {
            assert!(pg.select_scoring(ids.clone()).is_err(), "{ids:?} muss abgewiesen werden");
            assert_eq!(snapshot(&pg), before, "{ids:?} darf nichts veraendern");
        }
        // Gegenprobe: gueltige Auswahl vor Spielbeginn.
        assert!(pg.select_scoring(vec![0, 1, 2]).is_ok());
        assert_eq!(pg.game.state.scoring_tile_ids, vec![0, 1, 2]);
        assert!(pg.scoring_confirmed);
    }

    /// Befund 3, Zeitpunkt: nach beiden Startkuppeln ist die Auswahl gesperrt
    /// (wie in der GUI, `canEditScoring`).
    #[test]
    fn select_scoring_is_rejected_after_the_game_has_started() {
        let mut pg = game_after_start_tiles(7);
        let before = snapshot(&pg);
        assert!(pg.select_scoring(vec![0, 1, 2]).is_err());
        assert_eq!(snapshot(&pg), before);
    }

    /// Befund 1 an der Bindung: `apply_dome` mit unzulaessiger Rotation laesst
    /// weder eine haengende Slot-Wahl noch eine `#a`-Zeile zurueck.
    #[test]
    fn apply_dome_invalid_rotation_leaves_state_untouched() {
        let mut pg = game_after_start_tiles(11);
        let pi = pg.game.state.current_player;
        let tid = pg.game.state.dome_display[0].tile_id;
        let (sr, sc) = pg.game.state.players[pi].dome_grid.empty_slots()[0];
        let before = snapshot(&pg);
        for bad in [45u32, 1, u32::MAX] {
            assert!(pg.apply_dome(tid, sr, sc, bad).is_err(), "Rotation {bad}");
            assert_eq!(snapshot(&pg), before, "Rotation {bad} darf nichts veraendern");
        }
        assert!(pg.apply_dome(tid, sr, sc, 90).is_ok(), "gueltige Rotation geht weiter");
    }

    /// Befund 1, Stapel-Variante der Bindung.
    #[test]
    fn apply_dome_stack_choose_invalid_rotation_leaves_state_untouched() {
        let mut pg = game_after_start_tiles(11);
        let pi = pg.game.state.current_player;
        pg.game.state.players[pi].score = 0; // Ziehen gratis, s. game.rs-Tests
        assert!(pg.apply_dome_stack_peek().is_ok());
        assert!(pg.apply_dome_stack_peek().is_ok());
        let drawn: Vec<usize> = pg.game.state.pending_stack_draw.iter().map(|t| t.tile_id).collect();
        let (sr, sc) = pg.game.state.players[pi].dome_grid.empty_slots()[0];
        let before = snapshot(&pg);
        for bad in [45u32, 271] {
            assert!(
                pg.apply_dome_stack_choose(drawn[0], sr, sc, bad, Some(vec![drawn[1]])).is_err(),
                "Rotation {bad}"
            );
            assert_eq!(snapshot(&pg), before, "Rotation {bad} darf nichts veraendern");
        }
        assert!(pg.apply_dome_stack_choose(drawn[0], sr, sc, 0, Some(vec![drawn[1]])).is_ok());
        assert!(pg.game.state.pending_stack_draw.is_empty());
    }

    /// Review 2026-12-28 Nr. 12: eine abgelehnte Wahl beendet das Ziehen nicht (Stopp-Tor an).
    #[test]
    fn rejected_stack_choice_does_not_stop_the_draw() {
        let mut pg = game_after_start_tiles(11);
        let pi = pg.game.state.current_player;
        pg.game.state.players[pi].score = 0;
        pg.game.state.stack_stop_node = [true; crate::state::NUM_PLAYERS];
        assert!(pg.apply_dome_stack_peek().is_ok());
        assert!(pg.apply_dome_stack_peek().is_ok());
        assert!(crate::game::can_stop_draw_stack(&pg.game.state), "Voraussetzung: Tor offen");
        let drawn: Vec<usize> = pg.game.state.pending_stack_draw.iter().map(|t| t.tile_id).collect();
        let taken = pg.game.state.players[pi].dome_grid.occupied_slots()[0];
        let before = snapshot(&pg);
        assert!(pg.apply_dome_stack_choose(drawn[0], taken.0, taken.1, 0, Some(vec![drawn[1]])).is_err());
        assert_eq!(snapshot(&pg), before);
        let (sr, sc) = pg.game.state.players[pi].dome_grid.empty_slots()[0];
        assert!(pg.apply_dome_stack_choose(drawn[0], sr, sc, 0, Some(vec![drawn[1]])).is_ok());
    }

    /// Befund 2: Index ausserhalb, falsche Phase, platzierbare/leere Reihe und
    /// ein Spieler, der sein Tiling beendet hat, werden abgewiesen -- ohne
    /// Zustandsaenderung.
    #[test]
    fn move_row_to_floor_rejects_illegal_calls_and_leaves_state_untouched() {
        let mut pg = test_game("P1", "P2", 7);
        for p in pg.game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        pg.game.state.players[0].pattern_lines[1].add_tiles(&[Rot]);
        // Drafting-Phase: nicht erlaubt.
        let before = snapshot(&pg);
        assert!(pg.move_row_to_floor(0, 1).is_err(), "Drafting");
        assert_eq!(snapshot(&pg), before);

        pg.game.state.phase = Phase::Tiling;
        let before = snapshot(&pg);
        for (player, row) in [(2usize, 0usize), (99, 0), (0, 6), (0, 99)] {
            assert!(pg.move_row_to_floor(player, row).is_err(), "Index ({player},{row})");
            assert_eq!(snapshot(&pg), before, "Index ({player},{row}) darf nichts veraendern");
        }
        // Leere Reihe.
        assert!(pg.move_row_to_floor(0, 0).is_err(), "leere Reihe");
        assert_eq!(snapshot(&pg), before);
        // Reihe 2 hat Fliesen, aber die Kuppel-Reihe hat noch freie Slots:
        // nicht unplatzierbar, bleibt liegen.
        assert!(find_unplaceable_rows(&pg.game.state.players[0]).is_empty(), "Testvoraussetzung");
        assert!(pg.move_row_to_floor(0, 1).is_err(), "platzierbare Reihe");
        assert_eq!(snapshot(&pg), before);
    }

    /// Befund 2, legaler Fall: eine unplatzierbare Reihe mit Phantom-Fliesen
    /// (Chip-Vollendung) schiebt nur die ECHTEN Fliesen auf die Strafleiste --
    /// wie `round_end::process_unplaceable_rows`.
    #[test]
    fn move_row_to_floor_moves_only_real_tiles_of_an_unplaceable_row() {
        use crate::dome::build_dome_tile_pool;

        let mut pg = test_game("P1", "P2", 9);
        pg.game.state.phase = Phase::Tiling;
        // Fixtur nach game.rs `unplaceable_row_logs_row_and_color_at_tiling_start`
        // (pool[11] = [Tuerkis, Schwarz, Rot, Wild]), um 180 Grad gedreht: die
        // UNTERE Haelfte (Spaces 2/3, Musterreihe 2) traegt dann Schwarz und
        // Tuerkis, also keinen offenen Rot-/Wild-Space. Die Vorbedingung wird
        // unten per `find_unplaceable_rows` geprueft, nicht angenommen.
        let pool = build_dome_tile_pool();
        {
            let p = &mut pg.game.state.players[0];
            p.start_tile_pending = false;
            for sc in 0..3 {
                let mut t = pool[11].clone();
                t.tile_id = 200 + sc;
                t.apply_rotation(180).unwrap();
                p.dome_grid.place_dome_tile(t, 0, sc).unwrap();
            }
            // Reihe 2 (idx 1, cap 2): eine echte, eine Phantom-Fliese.
            p.pattern_lines[1].add_tiles(&[Rot, Rot]);
            p.pattern_lines[1].phantom_count = 1;
            p.broken_tiles.clear();
        }
        pg.game.state.players[1].start_tile_pending = false;
        assert_eq!(find_unplaceable_rows(&pg.game.state.players[0]), vec![1], "Testvoraussetzung");
        let tower_before = pg.game.state.tower.count();

        // Wer sein Tiling beendet hat, raeumt nichts mehr ab.
        pg.game.state.tiling_done[0] = true;
        let before = snapshot(&pg);
        assert!(pg.move_row_to_floor(0, 1).is_err(), "Tiling bereits beendet");
        assert_eq!(snapshot(&pg), before);
        pg.game.state.tiling_done[0] = false;

        assert!(pg.move_row_to_floor(0, 1).is_ok());
        let p = &pg.game.state.players[0];
        assert!(p.pattern_lines[1].tiles.is_empty());
        assert_eq!(p.pattern_lines[1].color, None);
        assert_eq!(p.pattern_lines[1].phantom_count, 0, "Phantom-Zaehler zurueckgesetzt");
        assert_eq!(p.broken_tiles, vec![Rot], "nur die EINE echte Fliese auf der Strafleiste");
        assert_eq!(pg.game.state.tower.count(), tower_before, "kein Ueberlauf");

        // Ein zweiter Aufruf trifft eine leere Reihe.
        assert!(pg.move_row_to_floor(0, 1).is_err());
    }

    /// Befund 6 an der Bindung: `is_over` (und damit die `"done"`-Felder) ist
    /// in Runde 5 falsch und erst nach dem letzten Tiling wahr.
    #[test]
    fn is_over_binding_is_false_during_round_five() {
        let mut pg = test_game("P1", "P2", 5);
        pg.game.state.round_number = crate::state::NUM_ROUNDS;
        assert!(!pg.is_over(), "Runde 5 Drafting");
        pg.game.state.phase = Phase::Tiling;
        assert!(!pg.is_over(), "Runde 5 Tiling");
        pg.game.state.phase = Phase::End;
        assert!(pg.is_over(), "Spielende");
    }

    /// Während des Tilings werden keine neuen Kuppelplatten gelegt (Regel): eine
    /// volle Pattern-Reihe ohne bereits belegten passenden Slot bleibt liegen --
    /// weder der Solver noch `generate_tiling_actions` bieten dafür eine Aktion
    /// an. Das ist kein Deadlock (die Reihe wartet auf eine künftige
    /// Drafting-Platzierung oder landet irgendwann auf der Strafleiste), kein
    /// künstliches Nachziehen einer neuen Platte mehr nötig.
    #[test]
    fn no_tiling_action_for_row_without_templated_slot() {
        let mut rng = StdRng::seed_from_u64(99);
        let mut s = setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
        for p in s.players.iter_mut() {
            p.start_tile_pending = false;
        }
        // Reihe 0 (cap 1) voll mit Rot, Kuppel-Grid leer → keine Aktion möglich.
        s.players[0].pattern_lines[0].add_tiles(&[Rot]);

        assert!(matches!(crate::tiling_solver::best_first_step_exact(&s, 0), TilingStep::End));
        assert!(generate_tiling_actions(&s, 0).is_empty());
    }

    /// Debug-/Analyse-Endpunkte dürfen den Spiel-RNG nicht fortschreiten
    /// lassen: zwei identisch geseedete Partien müssen mit und ohne
    /// zwischengeschaltete `ai_debug_*`-Aufrufe identisch verlaufen —
    /// insbesondere über eine Beutel-Neumischung (`Bag::refill_from_tower`,
    /// mischt mit dem Spiel-RNG) hinweg. Sonst ist die Partie nicht mehr aus
    /// dem Spiel-Log reproduzierbar (Replay-Validierung, analyze_game_log.py).
    #[test]
    fn debug_endpoints_leave_game_rng_untouched() {
        let mk = || test_game("A", "B", 465392);
        let mut plain = mk();
        let mut probed = mk();

        // Startkacheln: Nicht-Starter zuerst (Regel, siehe game.rs).
        for p in [1usize, 0] {
            // `simulations` ist seit par.9c ein Pflichtparameter der
            // Rust-Signatur (fuer Python per `#[pyo3(signature=..)]` optional);
            // ohne Netz und mit Knopf 0 wird er hier nie gelesen.
            plain.ai_start_tile_json(p, 300).unwrap();
            probed.ai_start_tile_json(p, 300).unwrap();
        }
        assert_eq!(plain.state_json(), probed.state_json());

        let mut refill_seen = false;
        let mut prev_tower = probed.game.state.tower.count();
        // Befund 6 (Code-Review 2026-09-26): `is_over` ist erst nach dem
        // letzten Tiling wahr -- die Schleife spielt jetzt auch Runde 5, darum
        // mehr Schritte als die frueheren 600 (die bis zum Beginn von Runde 5
        // reichten). Der Deckel ist eine Sicherung, kein Messwert.
        for _ in 0..1500 {
            if plain.game.is_over() {
                break;
            }
            // Nur in `probed`: Debug-Aufrufe zwischenschalten — wie ein
            // Nutzer, der während der Partie den KI-Debugger öffnet.
            let _ = probed.ai_debug_json(20);

            let r1 = plain.ai_step_json(20, false).unwrap();
            let r2 = probed.ai_step_json(20, false).unwrap();
            assert_eq!(r1, r2, "KI-Zug weicht nach Debug-Aufrufen ab");
            assert_eq!(
                plain.state_json(),
                probed.state_json(),
                "Zustand weicht nach Debug-Aufrufen ab"
            );

            // Turm schrumpft nur durch `refill_from_tower` → Neumischung erkannt.
            let tower_now = probed.game.state.tower.count();
            if tower_now < prev_tower {
                refill_seen = true;
            }
            prev_tower = tower_now;
        }
        assert!(plain.game.is_over(), "Partie nicht zu Ende gespielt (Schrittlimit)");
        assert!(refill_seen, "keine Beutel-Neumischung im Testspiel — Seed anpassen");
    }

    /// Watchlist-Messartefakt (2026-08-07, evaluations/watchlist_v20_interim_review.md):
    /// der KI-Pfad `ai_tiling_step` (Solver-Schritt `TilingStep::Chips`) loggte
    /// Reihen-Komplettierungen per Bonuschip bisher NICHT, obwohl der Menschen-Pfad
    /// `apply_tiling_chips` (oben) das immer tat -- Log-Analysen unterschaetzten
    /// dadurch die KI-Chip-Nutzung. Kontentions-Aufbau identisch zu
    /// `tiling_solver::tests::greedy_chip_alloc_tradeoff_and_distinct_allocations`: erzwingt
    /// deterministisch `TilingStep::Chips` als exakt ersten Solver-Schritt.
    #[test]
    fn ai_tiling_step_logs_chip_completion() {
        use crate::dome::{build_dome_tile_pool, BonusChip};
        use crate::tile::TileColor::{Blau, Rot};

        let mut pg = test_game("P1", "P2", 7);
        pg.game.state.phase = Phase::Tiling;
        for p in pg.game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        // Slot (1,0) = pool[2] [Tuerkis, Rot, Blau, Wild]:
        //   si1 = Rot @ 6x6 (2,1) -> Reihe 3 (idx 2, 1 fehlt).
        //   si2 = Blau @ 6x6 (3,0) -> Reihe 4 (idx 3, 1 fehlt).
        let tile = build_dome_tile_pool()[2].clone();
        pg.game.state.players[0].dome_grid.place_dome_tile(tile, 1, 0).unwrap();
        pg.game.state.players[0].pattern_lines[2].add_tiles(&[Rot, Rot]); // cap 3
        pg.game.state.players[0].pattern_lines[3].add_tiles(&[Blau, Blau, Blau]); // cap 4
        pg.game.state.players[0].bonus_chips = vec![
            BonusChip { chip_id: 0, colors: vec![Blau, Rot] },
            BonusChip { chip_id: 1, colors: vec![Blau, Rot] },
            BonusChip { chip_id: 2, colors: vec![Blau] },
            BonusChip { chip_id: 3, colors: vec![Rot] },
        ];
        pg.game.state.current_player = 0;

        let before = pg.game.state.log.len();
        pg.ai_tiling_step().expect("KI-Tiling-Schritt sollte gelingen");
        let new_lines = &pg.game.state.log[before..];
        assert!(
            new_lines.iter().any(|l| l.contains('🎴') && l.contains("komplettiert Reihe")),
            "KI-Chip-Komplettierung sollte geloggt werden, neue Log-Zeilen: {new_lines:?}"
        );
    }

    /// Der Fall, an dem `tools/analyze_game_log.py` am 2026-08-29 zerbrach
    /// (Vorfall in `docs/pitfalls.md`): greedy waehlt die ERSTEN drei Chips
    /// der Hand (`round_end::greedy_chip_indices`) und verbrennt dabei einen,
    /// den die echte KI behalten hatte. Hier nachgestellt in klein: eine
    /// Reihe, die greedy so bezahlt, dass die ZWEITE Reihe danach nicht mehr
    /// zahlbar ist -- waehrend die explizite Auswahl beide schafft.
    #[test]
    fn explicit_chip_allocation_survives_where_greedy_starves() {
        use crate::dome::BonusChip;
        use crate::tile::TileColor::{Blau, Gelb, Rot, Tuerkis};

        // Hand: 1x blau-Traeger, 2x gelb-Traeger, Rest farbfremd.
        let hand = || {
            vec![
                BonusChip { chip_id: 0, colors: vec![Gelb] },      // gelb-Traeger, steht VORNE
                BonusChip { chip_id: 1, colors: vec![Tuerkis] },
                BonusChip { chip_id: 2, colors: vec![Rot] },
                BonusChip { chip_id: 3, colors: vec![Blau] },      // einziger blau-Traeger
                BonusChip { chip_id: 4, colors: vec![Gelb] },      // zweiter gelb-Traeger
            ]
        };
        // Reihe 2 (idx 1, cap 2): blau, 1 fehlt. Reihe 3 (idx 2, cap 3): gelb, 1 fehlt.
        let setup = |pg: &mut PyGame| {
            pg.game.state.phase = Phase::Tiling;
            let p = &mut pg.game.state.players[0];
            p.start_tile_pending = false;
            p.pattern_lines[1].add_tiles(&[Blau]);
            p.pattern_lines[2].add_tiles(&[Gelb, Gelb]);
            p.bonus_chips = hand();
        };

        // A) Greedy-Pfad: Reihe 2 hat nur EINEN blau-Traeger, zahlt also drei
        //    beliebige -- und nimmt die ersten drei (0,1,2), darunter einen
        //    gelb-Traeger. Danach bleiben 3+4, nur noch EIN gelb-Traeger:
        //    Reihe 3 braucht drei beliebige, es sind aber nur zwei da.
        let mut greedy = test_game("P1", "P2", 7);
        setup(&mut greedy);
        // Kein `expect` auf einem `PyErr`: dessen Debug-Ausgabe braucht den
        // Interpreter, den der Rust-Test nicht haelt -- ein Fehlschlag wuerde
        // sonst als STATUS_STACK_BUFFER_OVERRUN statt als Testmeldung enden.
        assert!(greedy.apply_tiling_chips(0, 1).is_ok(), "Reihe 2 ist greedy zahlbar");
        assert_eq!(
            greedy.game.state.players[0].bonus_chips.len(),
            2,
            "greedy sollte drei beliebige Chips verbraucht haben"
        );
        assert!(
            greedy.apply_tiling_chips(0, 2).is_err(),
            "Reihe 3 muss nach dem greedy-Verbrauch unbezahlbar sein -- sonst trifft der Test den Vorfall nicht"
        );

        // B) Explizite Auswahl: Reihe 2 mit 1,2,3 bezahlen (die gelb-Traeger
        //    schonen), dann traegt Reihe 3 ihre zwei farbgleichen 0,4.
        let mut exact = test_game("P1", "P2", 7);
        setup(&mut exact);
        let cands: Vec<Vec<usize>> =
            serde_json::from_str(&exact.chip_allocations_json(0, 1)).expect("Kandidaten-JSON");
        assert!(
            cands.iter().any(|c| c.len() == 3),
            "Kandidatenliste sollte die Drei-beliebig-Zahlungen enthalten: {cands:?}"
        );
        assert!(
            exact.apply_tiling_chips_with(0, 1, vec![1, 2, 3]).is_ok(),
            "explizite Auswahl fuer Reihe 2"
        );
        // ACHTUNG, gilt auch fuer jeden Aufrufer: `apply_bonus_chips_with`
        // entfernt die Chips aus dem Vec, die Indizes verschieben sich also.
        // Aus der Resthand [gelb(war 0), gelb(war 4)] sind das jetzt 0 und 1 --
        // Kandidatenlisten muessen unmittelbar vor der Anwendung geholt werden.
        assert!(
            exact.apply_tiling_chips_with(0, 2, vec![0, 1]).is_ok(),
            "zwei gelb-Traeger fuer Reihe 3"
        );
        assert!(
            exact.game.state.players[0].bonus_chips.is_empty(),
            "beide Reihen bezahlt, Hand leer: {:?}",
            exact.game.state.players[0].bonus_chips
        );
        assert_eq!(
            exact.game.state.log.iter().filter(|l| l.contains('🎴')).count(),
            2,
            "beide Vollendungen muessen mit dem Bestands-Wortlaut geloggt sein"
        );
    }

    /// Die neue Bindung darf nie permissiver sein als der Menschen-Pfad:
    /// Top-down-Sperre (Engine-Audit U1) und Regelpruefung gelten weiter.
    #[test]
    fn explicit_chip_allocation_rejects_locked_row_and_bad_selection() {
        use crate::dome::BonusChip;
        use crate::tile::TileColor::{Blau, Rot};

        let mut pg = test_game("P1", "P2", 7);
        pg.game.state.phase = Phase::Tiling;
        {
            let p = &mut pg.game.state.players[0];
            p.start_tile_pending = false;
            p.pattern_lines[1].add_tiles(&[Blau]);
            p.bonus_chips = vec![
                BonusChip { chip_id: 0, colors: vec![Blau] },
                BonusChip { chip_id: 1, colors: vec![Blau] },
                BonusChip { chip_id: 2, colors: vec![Rot] },
            ];
        }
        // Zu wenige Chips fuer die Regel (1 Chip zahlt keine Zelle).
        assert!(pg.apply_tiling_chips_with(0, 1, vec![0]).is_err(), "eine Zelle kostet mindestens zwei Chips");
        // Top-down gesperrt: bereits eine spaetere Reihe getilt.
        pg.game.state.players[0].tiled_max_row = 3;
        assert!(pg.apply_tiling_chips_with(0, 1, vec![0, 1]).is_err(), "gesperrte Reihe darf nicht zahlbar sein");
        assert_eq!(pg.chip_allocations_json(0, 1), "[]", "und sie darf keine Kandidaten anbieten");
    }

    // ── par.10.19 (AIVAT): Wiederherstellung und Neumischung ────────────────

    /// `from_state_json_exact(state_json_exact())` stellt die Partie Byte fuer
    /// Byte wieder her (exaktes JSON gleich), mitten in Runde 1.
    #[test]
    fn from_state_json_exact_restores_the_exact_state() {
        let pg = game_after_start_tiles(31);
        let (before, _) = snapshot(&pg);
        let restored = match PyGame::from_state_json_exact(before.clone(), 5) {
            Ok(g) => g,
            Err(e) => panic!("Wiederherstellung muss gelingen: {e}"),
        };
        assert_eq!(snapshot(&restored).0, before);
        // Frontend-JSON ohne exakte Felder wird abgelehnt.
        assert!(PyGame::from_state_json_exact(pg.state_json(), 5).is_err());
    }

    /// `resample_hidden` laesst die Zusammensetzungen und den Typ der obersten
    /// Platte stehen, aendert nur Reihenfolgen, und ist bei gleichem Seed
    /// reproduzierbar.
    #[test]
    fn resample_hidden_keeps_multisets_and_top_type() {
        let pg = game_after_start_tiles(32);
        let (base, _) = snapshot(&pg);
        let sorted_bag = |g: &PyGame| {
            let mut v: Vec<&str> = g.game.state.bag.tiles.iter().map(|c| c.value()).collect();
            v.sort();
            v
        };
        let sorted_pool = |g: &PyGame| {
            let mut v: Vec<usize> = g.game.state.dome_tile_pool.iter().map(|t| t.tile_id).collect();
            v.sort();
            v
        };
        let mut changed = false;
        for seed in 0..8u64 {
            let mut a = match PyGame::from_state_json_exact(base.clone(), 1) {
                Ok(g) => g,
                Err(e) => panic!("{e}"),
            };
            let prefix = a.game.state.dome_pool_unknown_prefix_len();
            let got = match a.resample_hidden(seed, true, true) {
                Ok(n) => n,
                Err(e) => panic!("{e}"),
            };
            assert_eq!(got, prefix);
            assert_eq!(sorted_bag(&a), sorted_bag(&pg));
            assert_eq!(sorted_pool(&a), sorted_pool(&pg));
            assert_eq!(
                a.game.state.dome_tile_pool[0].is_special_type(),
                pg.game.state.dome_tile_pool[0].is_special_type(),
                "Typ der obersten Platte bleibt"
            );
            let mut b = match PyGame::from_state_json_exact(base.clone(), 1) {
                Ok(g) => g,
                Err(e) => panic!("{e}"),
            };
            assert!(b.resample_hidden(seed, true, true).is_ok());
            assert_eq!(snapshot(&a).0, snapshot(&b).0, "gleicher Seed, gleiche Mischung");
            changed |= snapshot(&a).0 != base;
        }
        assert!(changed, "mindestens eine Mischung aendert eine Reihenfolge");
    }
}
