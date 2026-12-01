//! AlphaZero-PUCT-Suche über die Drafting-Phase (Network-Modus, Phase B).
//!
//! Ähnliche Grundstruktur wie die Heuristik-MCTS (`crate::mcts`), aber
//! bewusst OHNE deren Force-Reply-Garantie/Nachlauf-Schließung (Tiefe 0/1
//! erzwang früher eine simulierte Gegner-Antwort vor weiterem Breitern,
//! plus ein Nachlauf-Pass für Fälle, die PUCT nie erneut besucht hätte) --
//! entfernt als unnötige Komplexität für den Netz-Pfad (Nutzer-Entscheidung).
//! `crate::mcts` behält beides (Stufe 1 bleibt unverändert). Sonst:
//!   - Selektion per **PUCT** mit Netz-Priors statt UCB1,
//!   - Blattbewertung = `ACTIVE_LEAF` (siehe unten) -- aktuell Stufe 2
//!     (Netz-Value, mit dem neuen ±1-Sieg/Niederlage-Ziel statt der alten
//!     verrauschten Punktestand-Regression), Stufe 1 (DFS-Solver) bleibt als
//!     abschaltbarer Pfad im Code, wird aber nicht mehr aktiv genutzt (siehe
//!     evaluations/stage2_investigation.md fuer die Historie: die
//!     Disagreement-Studie widerlegte Stufe 2 mit dem ALTEN Value-Ziel,
//!     Stufe 1 ist mit dem exakten DFS-Solver aber strukturell auf
//!     Ein-Runden-Sicht begrenzt -- "spielt man gegen Stufe 1, spielt man
//!     letztlich gegen die Heuristik". Stufe 2 mit einem sauber trainierten
//!     Value-Head ist der einzige Weg zu echter Mehrrunden-Strategie).
//!   - **Dirichlet-Wurzel-Noise** (Self-Play-Exploration).
//! Lazy Expansion nach Prior (höchster zuerst) + Progressive Widening.

use std::collections::HashMap;

// Die Shaping-Schicht liegt seit 2026-08-27 in `shaping.rs` (Schritt A).
use crate::shaping::{apply_ownership_shaping, apply_plate_shaping, apply_scoring_shaping,
                     floor_shaping_delta_ego, long_row_init_delta};
// Weiterhin unter dem alten Pfad erreichbar: `derive_search_seed` ist kein
// Shaping-Begriff, sondern Seed-Ableitung, und referee.rs/py.rs rufen sie
// ueber `net_mcts::`. Ein Re-Export kostet nichts und bricht keine Aufrufstelle.
pub(crate) use crate::shaping::{sigmoid, with_game_scatter_suspended};
pub use crate::shaping::{derive_search_seed, game_weight_from_seed, scoring_round_gain,
                         scoring_scatter_max, scoring_shaping_alphas,
                         set_game_shaping_weight, START_SEARCH_STREAM, START_TILE_STREAM};


use rand::seq::SliceRandom;
use rand::{Rng, RngExt};
use serde_json::{json, Value};

#[cfg(test)]
use crate::features::action_to_id;
use crate::game::{drafting_actions, Game};
use crate::mcts::{label_search_move, SearchMove};
use crate::moves::{Action, Move, TakeSource};
use crate::net::{softmax, Net};
use crate::self_play::action_to_env_dict;
use crate::state::{GameState, Phase};
use crate::tile::TileColor;

/// Aktionsraum-Größe (= `config.NUM_ACTIONS`). Baustein B: 328 (Stone+Tiling)
/// + 27 (choose_dome_slot) + 36 (choose_draw_stack_slot) + 4 (choose_dome_rotation)
/// + 6 (use_chips) + 4 (bonus_chip) + 1 (dome_stack_peek) = 406;
/// + 5 (choose_moon_top, Weg A) + 3 (choose_return_first, R3) = **414**
/// (2026-09-18, EIN Kontraktwechsel fuer beide Knoten --
/// `PREREG_moon_stack_order.md` par.12.6, `PREREG_dome_return_order.md`
/// par.12.7).
///
/// DIESE KONSTANTE IST NICHT DIE POLICY-BREITE EINES GELADENEN NETZES. Sie ist
/// die Breite des Aktionsraums, gegen den die Engine IDs bildet; welche Breite
/// ein Netz hat, sagt `Net::policy_width()` (aus dem ONNX gelesen). Ein
/// 406er-Netz bleibt spielbar: seine Policy hat fuer 406..413 keinen Eintrag
/// (`logits.get(id)` -> `None` -> `NEG_INFINITY`), und es bekommt die beiden
/// Knoten gar nicht erst (`GameState::extended_action_nodes`, gesetzt nur fuer
/// Seiten mit `policy_width() >= EXTENDED_NODES_MIN_POLICY_WIDTH`).
///
/// + 1 (dome_stack_stop, K2, `PREREG_entity_search_generations.md` par.3) =
/// **415** (2026-11-30). Ein 414er-Netz (Tessa) hat fuer 414 keinen Eintrag;
/// es bekommt dafuer ein virtuelles Logit ([`policy_logit_for_id`]).
pub(crate) const NUM_ACTIONS: usize = 415;

/// Mindest-Policy-Breite fuer die Zusatzknoten Weg A / R3 (IDs 406..413).
/// Seit K2 (2026-11-30) eine EIGENE Konstante: vorher hing das Tor an
/// `NUM_ACTIONS`, und der Sprung 414 -> 415 haette jedem 414er-Netz (Tessa)
/// still Mond- und Rueckgabeknoten genommen.
pub(crate) const EXTENDED_NODES_MIN_POLICY_WIDTH: usize = 414;
const _: () = assert!(EXTENDED_NODES_MIN_POLICY_WIDTH <= NUM_ACTIONS);
/// Tor der beiden zusaetzlichen Entscheidungsknoten (Weg A / R3), an EINER
/// Stelle: `true` genau dann, wenn das Netz einen Policy-Kopf mit mindestens
/// [`NUM_ACTIONS`] Ausgaengen hat. Ein Bestandsnetz (406) und ein Netz, dessen
/// Ausgangsform nicht lesbar war (`None`), bekommen die Knoten NICHT -- sie
/// spielen bitidentisch weiter (kanonische Mondreihenfolge, Rueckgabe nach
/// `return_order_mode`).
///
/// Die Schwelle ist `>=` und nicht `==`: ein spaeterer Kontraktwechsel haengt
/// weitere IDs HINTEN an (additive Regel), ein breiterer Kopf kann die 406..413
/// also weiter lesen.
pub(crate) fn net_supports_extended_action_nodes(net: &Net) -> bool {
    net.policy_width().is_some_and(|w| w >= EXTENDED_NODES_MIN_POLICY_WIDTH)
}

/// K2-Tor (`GameState::stack_stop_node`) fuer eine Netz-Seite mit dem neuen
/// Code (Anker-Variante A, `PREREG_entity_search_generations.md` par.3): an
/// genau dann, wenn die Seite auch die Zusatzknoten hat. Damit entscheidet die
/// Spielschleife den Stapelzug Teilzug fuer Teilzug
/// (`game::stack_move_decided_by_loop`), und "aufhoeren" bekommt eine eigene
/// Suche und einen eigenen Record. Ein 406er-Netz bleibt beim alten
/// zusammengelegten Wahlzug (es kennt auch die Zusatzknoten nicht).
pub(crate) fn net_supports_stack_stop_node(net: &Net) -> bool {
    net_supports_extended_action_nodes(net)
}

/// Logit einer Aktions-ID fuer die Prior-Bildung, mit dem K2-Rueckfall fuer
/// schmale Netze: hat das Netz fuer "aufhoeren" (414) keinen Ausgang, bekommt
/// es ein VIRTUELLES Logit = logsumexp ueber die eindeutigen Wahl-IDs, die nach
/// dem Aufhoeren legal waeren. Bei gleichen Logits ist dann P(aufhoeren) genau
/// die Summe, die das Netz im alten zusammengelegten Zug auf alle Wahlen
/// verteilt haette (Test `virtual_stop_logit_equals_old_choice_mass`). Die
/// Wahl-IDs haengen nur von Zahl der gezogenen Platten und freien Slots ab,
/// nicht von den Vorderseiten (`pending_index` ist ein Rang, Deckel 4).
/// Jede andere fehlende ID bleibt `NEG_INFINITY` wie bisher.
pub(crate) fn policy_logit_for_id(state: &GameState, logits: &[f32], id: usize) -> f32 {
    if let Some(&x) = logits.get(id) {
        return x;
    }
    if id == crate::features::DOME_STACK_STOP_ACTION_ID {
        return virtual_stop_logit(state, logits);
    }
    f32::NEG_INFINITY
}

/// Siehe [`policy_logit_for_id`]. Die Wahlliste kommt aus `drafting_actions`
/// auf einer Kopie mit gesetztem Aufhoeren-Flag, also aus genau der Liste, die
/// nach dem echten Zug legal ist.
fn virtual_stop_logit(state: &GameState, logits: &[f32]) -> f32 {
    let mut stopped = state.clone();
    stopped.stack_draw_stopped = true;
    let mut ids: Vec<usize> = drafting_actions(&stopped)
        .iter()
        .filter(|a| matches!(a, Action::ChooseDrawStackSlot(_)))
        .map(|a| crate::self_play::action_to_id_direct(&stopped, a))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    let xs: Vec<f32> = ids.iter().filter_map(|&id| logits.get(id).copied()).collect();
    let m = xs.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    if !m.is_finite() {
        return f32::NEG_INFINITY;
    }
    let s: f64 = xs.iter().map(|&x| ((x - m) as f64).exp()).sum();
    m + s.ln() as f32
}

/// Standard-PUCT-Konstante (= agents/mcts.py `_c_puct`).
pub const DEFAULT_C_PUCT: f64 = 1.5;
/// Dirichlet-Wurzel-Noise (AlphaZero-Standard).
pub const DIRICHLET_EPS: f64 = 0.25;
pub const DIRICHLET_ALPHA: f64 = 0.3;
/// Kumulative Policy-Masse, ab der das Widening stoppt: nur die (nach Prior
/// absteigend sortierten) Kandidaten bis zu dieser Schwelle werden je
/// überhaupt zu Kindknoten — der "Long Tail" niedrig priorisierter Züge wird
/// nie besucht (spart Simulationsschritte, ersetzt die alte, rein
/// besuchszahl-gesteuerte Progressive-Widening-Formel `MAX_ACTIONS +
/// WIDEN_FACTOR·√N`).
pub const POLICY_MASS_CUTOFF: f64 = 0.95;

/// Blattbewertung der Netz-Suche. Priors kommen IMMER vom Netz; nur das Blatt
/// unterscheidet sich:
///   - `Dfs`: exakter DFS-Solver (Stufe 1 — saubere, scharfe Visit-Targets,
///     aber strukturell auf Ein-Runden-Sicht begrenzt).
///   - `Net`: Netz-Value (Stufe 2 — Mehrrunden-Value-Ziel, jetzt ±1
///     Sieg/Niederlage statt der alten Punktestand-Regression).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LeafEval {
    Dfs,
    Net,
}

/// Aktiv genutzte Blattbewertung fuer Self-Play/Arena/Stufe 3 (siehe
/// Modul-Kommentar oben). Stufe 1 (`Dfs`) bleibt als Pfad im Code, wird aber
/// bewusst nicht mehr default-mäßig verwendet -- eine Zeile hier zurück auf
/// `Dfs` reaktiviert sie bei Bedarf wieder, ohne Funktionssignaturen
/// anzufassen.
pub const ACTIVE_LEAF: LeafEval = LeafEval::Net;

/// Rundenübergang per Chance-Node-Sampling bewerten (`round_transition.rs`)
/// statt eines einzelnen Netz-Blattwerts, nur wirksam bei `ACTIVE_LEAF=Net`.
/// Standardmäßig AUS -- siehe `round_transition.rs`-Modul-Kommentar (Phase 2
/// im Fahrplan, erst nach einer belegten Val-R²-Verbesserung über den
/// Trainingsziel-Pfad aktivieren, siehe `evaluations/STATUS.md`). Eine
/// Zeile hier auf `true` aktiviert die Live-Suche-Integration jederzeit
/// wieder, ohne Funktionssignaturen anzufassen (gleiches Muster wie
/// `ACTIVE_LEAF`).
pub const ROUND_TRANSITION_SAMPLING: bool = false;

/// KataGo-Stil geblendete Utility (siehe `project_v8d_value_head_root_cause`-
/// Memory / `evaluations/STATUS.md`): `value_head`s R² ist stark rundenabhängig
/// (~0.03 in Runde 1, ~0.62 in Runde 5) — die Suche vertraut ihm aber an jedem
/// Blatt gleichermaßen. `points_head`/`points_forecast` (kontinuierliches
/// Punktestand-Ziel, siehe `neural_net.py::VALUE_SCALE`/`VALUE_OPP_EPSILON`)
/// generalisiert historisch durchgehend besser (R²≈0.33-0.44) als `value`.
/// KataGo blendet genau so einen Score-basierten Utility-Term MIT der
/// Sieg-Wahrscheinlichkeit in die tatsächliche, such-treibende Utility (nicht
/// nur als Trainings-Nebenverlust) — siehe
/// github.com/lightvector/KataGo/blob/master/docs/KataGoMethods.md. Gewicht
/// hier bewusst ohne Vorab-Tuning auf 0.5 (gleichgewichtete Mischung) gesetzt;
/// erster Test, mit echten Arena-Ergebnissen gegenkalibrieren (0.0 = alter
/// reiner Value-Leaf-Zustand, 1.0 = reiner Points-Leaf).
///
/// GETESTET (2026-07-19, v9b_domeonly, 150 Sims, SPRT): weder 0.5 (1:14,
/// Score 19.5 vs 49.7, Floor 27.0 vs 10.5) noch 1.0 (0:12, Score 14.2 vs
/// 55.0, Floor 25.4 vs 10.1) schließen die Lücke zum 0.0-Baseline (0:12,
/// Score 13.7-18.2 vs 44.4-46.8, Floor ~20-25) — Floor-Strafe bleibt bei
/// ALLEN drei Werten im selben erhöhten Bereich, unabhängig von der
/// Blattwert-Formel. Auf 0.0 zurückgesetzt (= vorheriger, besser abgesicherter
/// Zustand); Code bleibt verfügbar für spätere Rekalibrierung, siehe
/// `project_v8d_value_head_root_cause`-Memory für die volle Diskussion.
pub const POINTS_UTILITY_WEIGHT: f64 = 0.0;

// ── Task #28 (`evaluations/PREREG_task28_aggression.md`): Score-/Denial-
// Utility -- LAUFZEIT-konfigurierbarer Nachfolger des toten `POINTS_UTILITY_
// WEIGHT`-Blends oben (die Konstante bleibt bewusst stehen, siehe deren
// GETESTET-Historie -- dieser neue Blend ERSETZT sie an der Blend-Stelle
// `blended_leaf_win_prob`, loescht sie aber nicht). Unterschied zum alten
// Blend: nicht nur EIGENE Punkte einmischen (das waere reine "Gier"), sondern
// per separatem `opp_points`-Kopf explizit GEGNER-Punkte abziehen ("Denial"),
// gewichtet mit `lambda_aggr`. Siehe PREREG Abschnitt "Minimal-invasiver
// Zuschnitt" Punkt 4 fuer die volle Herleitung.

/// **0 seit Schema 20 (Nutzer-Entscheid 2026-08-10).** GESCHICHTE: der
/// `points_head` war NICHT rein auf Eigenpunkte trainiert, sondern auf
/// `tanh(own/SCALE) - 0.1*tanh(opp/SCALE)`. Dieser Gegner-Anteil liess sich
/// nur ueber `opp_aware_points_utility` algebraisch herausrechnen
/// (`own_pts = pts_raw + VALUE_OPP_EPSILON*opp_raw`) -- und dieser Pfad liegt
/// hinter dem `w == 0.0`-Kurzschluss in `blended_leaf_win_prob_with`, war also
/// toter Code. Das Ziel ist jetzt rein own, der Term entfaellt.
///
/// Die Konstante bleibt auf 0.0 stehen, statt die Formel umzuschreiben: dann
/// degeneriert die Rueckgewinnung automatisch korrekt zu `own_pts = pts_raw`,
/// UND `engine_config_json` zeigt die Aenderung an (dieselbe Praxis wie
/// `POINTS_UTILITY_WEIGHT = 0.0` darueber). Ein Modell, das VOR Schema 20
/// trainiert wurde, traegt den Anteil weiter im Kopf -- fuer solche Modelle
/// waere 0.1 der richtige Wert, weshalb die Geschichte hier stehenbleibt.
pub(crate) const VALUE_OPP_EPSILON: f64 = 0.0;

/// Laufzeit-Zelle fuer `MOSAIC_POINTS_UTILITY_W` -- `OnceLock` initialisiert
/// EINMALIG aus der Env-Var (Prozessstart-Default, siehe `read_f64_env`),
/// der innere `AtomicU64` (f64-Bitmuster via `to_bits`/`from_bits`) ist
/// danach beliebig oft NEU setzbar -- GUI-Live-Regler (`set_aggression_
/// params`, PyO3-Bindung in `lib.rs`) schreibt hier hinein, OHNE dass die
/// Suche pro Knoten neu parst (`Ordering::Relaxed` reicht: kein weiterer
/// Zustand haengt kausal an diesem Wert, ein kurzzeitig "gemischter" Wert
/// zwischen zwei laufenden Suchen ist unkritisch, siehe `points_utility_w()`).
static POINTS_UTILITY_W: std::sync::OnceLock<std::sync::atomic::AtomicU64> =
    std::sync::OnceLock::new();

/// Laufzeit-Zelle fuer `MOSAIC_AGGR_LAMBDA`, gleiches Muster wie
/// `POINTS_UTILITY_W` oben (siehe `aggr_lambda()`).
static AGGR_LAMBDA: std::sync::OnceLock<std::sync::atomic::AtomicU64> = std::sync::OnceLock::new();

/// Interne Zellen-Getter (initialisieren aus der Env-Var beim ERSTEN Zugriff,
/// liefern danach immer dieselbe `AtomicU64`-Referenz) -- getrennt von den
/// oeffentlichen `points_utility_w()`/`aggr_lambda()`-Lese-Funktionen, damit
/// `set_aggression_params` dieselbe Zelle zum Schreiben greifen kann, ohne
/// den Bit-Umweg ueber eine zweite `OnceLock::get_or_init`-Doku zu noeten.
fn points_utility_w_cell() -> &'static std::sync::atomic::AtomicU64 {
    POINTS_UTILITY_W.get_or_init(|| {
        std::sync::atomic::AtomicU64::new(read_f64_env("MOSAIC_POINTS_UTILITY_W", 0.0).to_bits())
    })
}

fn aggr_lambda_cell() -> &'static std::sync::atomic::AtomicU64 {
    AGGR_LAMBDA.get_or_init(|| {
        std::sync::atomic::AtomicU64::new(read_f64_env("MOSAIC_AGGR_LAMBDA", 0.0).to_bits())
    })
}

/// Markiert, ob die "Modell hat keinen opp_points-Kopf, obwohl w>0"-Warnung
/// bereits einmal geloggt wurde (verhindert Log-Spam ueber tausende
/// PUCT-Blattauswertungen einer einzigen Suche).
static WARNED_NO_OPP_HEAD: std::sync::OnceLock<()> = std::sync::OnceLock::new();

// ── A1: Zaehler fuer Netz-Auswertungsfehler ─────────────────────────────────
//
// `PREREG_code_cleanup_closeout.md` par.3 Punkt 1 (Review 2026-09-11, Fund A1):
// JEDER `net.eval*`-Aufruf dieser Datei faengt seinen Fehler mit einem LEEREN
// Ergebnis ab. Aus einem leeren `value` macht `value_to_win_prob` 0,5 und aus
// leeren Logits eine Gleichverteilung -- ein aussetzendes ONNX-Backend
// degradierte die Suche also zu Zufall, ohne jede Spur im Artefakt. Das
// FALLBACK bleibt unveraendert (kein Abbruch, die Suche hat ein definiertes
// Verhalten); neu ist nur, dass es gezaehlt und beim ersten Mal gemeldet wird.

/// Prozessweiter Zaehler fehlgeschlagener Netz-Auswertungen. GRUNDMENGE: ein
/// fehlgeschlagener AUFRUF (nicht die Zeilen eines Batches) -- ein
/// `eval_batch_ex` ueber n Zeilen, das als Ganzes scheitert, zaehlt 1.
/// Leser: [`net_eval_failures`], Export `mosaic_rust.net_eval_failures()` und
/// Feld `net_eval_failures` in `engine_config_json` (lib.rs).
static NET_EVAL_FAILURES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Markiert, ob die A1-Warnung bereits geloggt wurde (Muster
/// [`WARNED_NO_OPP_HEAD`]: EINMAL je Prozess, kein Log-Spam ueber tausende
/// Blattauswertungen).
static WARNED_NET_EVAL_FAILURE: std::sync::OnceLock<()> = std::sync::OnceLock::new();

/// Zaehlt eine fehlgeschlagene Netz-Auswertung und warnt beim ERSTEN Fall
/// einmalig auf stderr. An jeder `unwrap_or_else`-Stelle eines
/// `net.eval*`-Aufrufs zu rufen -- und NUR dort (die Env-Var-Fallbacks der
/// Tests sind keine Netz-Auswertung).
pub(crate) fn note_net_eval_failure() {
    NET_EVAL_FAILURES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    WARNED_NET_EVAL_FAILURE.get_or_init(|| {
        eprintln!(
            "⚠️  Netz-Auswertung fehlgeschlagen -- die Suche arbeitet mit einem LEEREN \
             Ergebnis weiter (Blattwert 0,5, Priors gleichverteilt). Zaehler: \
             net_eval_failures (engine_config_json / mosaic_rust.net_eval_failures())."
        );
    });
}

/// Snapshot des A1-Zaehlers (Muster [`score_utility_stats`]).
pub fn net_eval_failures() -> u64 {
    NET_EVAL_FAILURES.load(std::sync::atomic::Ordering::Relaxed)
}

/// Setzt den A1-Zaehler zurueck -- vor einem zu messenden Lauf aufrufen
/// (Muster [`reset_score_utility_stats`]).
pub fn reset_net_eval_failures() {
    NET_EVAL_FAILURES.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// Liest eine `MOSAIC_*`-Env-Var einmalig als `f64` -- fehlend/leer -> Default
/// (kein Fehler), nicht parsbar -> Default + EINMALIGE Warnung auf stderr
/// (kein Panic; Laufzeit-Konfiguration darf einen Prozess nie abstuerzen
/// lassen). Selbes Muster wie die bestehenden Python-seitigen `MOSAIC_*`-Env-
/// Var-Leser (z.B. `config.py::MOSAIC_DATA_DIR`, `player_profiles.py::
/// MOSAIC_PROFILES_PATH`) -- hier auf Rusts `std::env::var` uebertragen.
/// K3-Profil `MOSAIC_ENVELOPE_PROFILE` als fuenf Kommazahlen (Runde 1..5,
/// z.B. `1,0.92,0.67,0.33,0`). Fehlend -> `ENVELOPE_PROFILE_DEFAULT`; nicht
/// parsbar oder nicht genau fuenf Werte -> Default plus einmalige stderr-
/// Warnung, kein Panic (Laufzeit-Konfiguration darf keinen Prozess stuerzen,
/// gleiche Disziplin wie `read_f64_env`).
pub(crate) fn read_envelope_profile_env() -> [f64; 5] {
    static WARNED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    let Ok(raw) = std::env::var("MOSAIC_ENVELOPE_PROFILE") else {
        return crate::envelope::ENVELOPE_PROFILE_DEFAULT;
    };
    let parsed: Vec<f64> = raw.split(',').filter_map(|s| s.trim().parse::<f64>().ok()).collect();
    if parsed.len() == 5 && raw.split(',').count() == 5 && parsed.iter().all(|v| v.is_finite()) {
        let mut out = [0.0; 5];
        out.copy_from_slice(&parsed);
        return out;
    }
    WARNED.get_or_init(|| {
        eprintln!(
            "⚠️  MOSAIC_ENVELOPE_PROFILE={raw:?} ignoriert -- erwartet genau 5 Kommazahlen \
             (Runde 1..5); Default {:?} gilt.",
            crate::envelope::ENVELOPE_PROFILE_DEFAULT
        );
    });
    crate::envelope::ENVELOPE_PROFILE_DEFAULT
}

/// K4-Skala `MOSAIC_ROUND_EST_B_PROFILE` als VIER Kommazahlen (Runde 1..4,
/// z.B. `3,8,10,12`) -- gleiches Muster wie [`read_envelope_profile_env`]:
/// fehlend -> [`ROUND_EST_B_PROFILE_DEFAULT`]; nicht parsbar, nicht genau
/// vier Werte oder ein Wert nicht > 0 -> Default plus einmalige
/// stderr-Warnung, kein Panic. Die Positivpruefung steht hier, weil jeder
/// Wert ein NENNER ist (`tanh(dE / B)`): 0 macht den Term zur
/// Vorzeichenfunktion, negativ dreht sein Vorzeichen um (dieselbe Ueberlegung
/// wie bei [`sanitized_score_utility_b`]).
pub(crate) fn read_round_est_b_profile_env() -> [f64; 4] {
    static WARNED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    let Ok(raw) = std::env::var("MOSAIC_ROUND_EST_B_PROFILE") else {
        return ROUND_EST_B_PROFILE_DEFAULT;
    };
    let parsed: Vec<f64> = raw.split(',').filter_map(|s| s.trim().parse::<f64>().ok()).collect();
    if parsed.len() == 4 && raw.split(',').count() == 4 && parsed.iter().all(|v| v.is_finite() && *v > 0.0) {
        let mut out = [0.0; 4];
        out.copy_from_slice(&parsed);
        return out;
    }
    WARNED.get_or_init(|| {
        eprintln!(
            "⚠️  MOSAIC_ROUND_EST_B_PROFILE={raw:?} ignoriert -- erwartet genau 4 Kommazahlen > 0 \
             (Runde 1..4); Default {ROUND_EST_B_PROFILE_DEFAULT:?} gilt."
        );
    });
    ROUND_EST_B_PROFILE_DEFAULT
}

/// K6-Exponent `MOSAIC_SPECIAL_UNLOCK_BETA` (`PREREG_special_tile_yield.md`
/// par.13.1). Fehlend, nicht parsbar, nicht endlich oder negativ ->
/// [`SPECIAL_UNLOCK_BETA_DEFAULT`] plus einmalige stderr-Warnung, kein Panic
/// (gleiche Disziplin wie [`read_round_est_b_profile_env`]). Die
/// Negativsperre steht hier, weil `beta` der Exponent in `(n_s/3)^beta` ist:
/// bei `n_s == 0` und negativem `beta` ist `0^beta = +inf` -- ein NaN/inf im
/// Blattwert statt eines kleinen Terms.
pub(crate) fn read_special_unlock_beta_env() -> f64 {
    static WARNED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    let Ok(raw) = std::env::var("MOSAIC_SPECIAL_UNLOCK_BETA") else {
        return SPECIAL_UNLOCK_BETA_DEFAULT;
    };
    match raw.trim().parse::<f64>() {
        Ok(v) if v.is_finite() && v >= 0.0 => v,
        _ => {
            WARNED.get_or_init(|| {
                eprintln!(
                    "⚠️  MOSAIC_SPECIAL_UNLOCK_BETA={raw:?} ignoriert -- erwartet eine endliche \
                     Zahl >= 0; Default {SPECIAL_UNLOCK_BETA_DEFAULT} gilt."
                );
            });
            SPECIAL_UNLOCK_BETA_DEFAULT
        }
    }
}

/// Groesster gueltiger Wert von [`SearchConfig::return_order_mode`]
/// (`PREREG_dome_return_order.md` par.4): 0 Bestand, 1 netzbewertet,
/// 2 Heuristik.
pub const RETURN_ORDER_MODE_MAX: u8 = 2;

/// `MOSAIC_RETURN_ORDER_MODE` als ganze Zahl 0..=[`RETURN_ORDER_MODE_MAX`].
/// Fehlend oder ungueltig -> 0 (Bestand) plus einmalige stderr-Warnung, kein
/// Panic (gleiche Disziplin wie [`read_f64_env`]). KEIN `OnceLock`: der Wert
/// ist ein Spec-Feld JE SEITE, und `SearchConfig::from_env` cacht bewusst
/// nichts (siehe dortige Doku) -- ein prozessweiter Cache waere genau der
/// Defekt aus `PREREG_agent_encapsulation.md` par.1.
/// `MOSAIC_START_BY_SEARCH` als 0/1 (`PREREG_start_dome_choice.md` par.9c).
///
/// `0` (Default, auch bei fehlender oder ungueltiger Variable) ist der
/// BESTAND und zwar im starken Sinn: kein Suchaufruf, kein Netz-Forward,
/// keine Zufallszahl -- die Startsetzung faellt wie bisher per Handregel
/// `self_play::choose_start_placement`. `1` laesst die NETZ-Seiten ihre
/// Startsetzung suchen ([`search_start_placement`]); Heuristik-Seiten (hv1,
/// hv2, der Elo-Anker) behalten die Handregel IMMER, sonst bewegte sich der
/// Anker.
///
/// KEIN `OnceLock` -- gleiche Begruendung wie bei
/// [`read_return_order_mode_env`]: der Wert ist ein Spec-Feld JE SEITE.
pub(crate) fn read_start_by_search_env() -> u8 {
    static WARNED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    let Ok(raw) = std::env::var("MOSAIC_START_BY_SEARCH") else {
        return 0;
    };
    if raw.trim().is_empty() {
        return 0;
    }
    match raw.trim().parse::<u8>() {
        Ok(v) if v <= 1 => v,
        _ => {
            WARNED.get_or_init(|| {
                eprintln!(
                    "⚠️  MOSAIC_START_BY_SEARCH={raw:?} ungueltig (0 Handregel, 1 Suche) -- \
                     Handregel (0) gilt."
                );
            });
            0
        }
    }
}

/// `MOSAIC_TREE_REUSE` als 0/1 (`PREREG_tree_reuse.md` par.2): Env-Default des
/// Seiten-Felds [`SearchConfig::tree_reuse`] fuer Seiten ohne Spec-Feld.
///
/// `0` (Default, auch bei fehlender oder ungueltiger Variable) ist der Bestand:
/// jede Suche baut ihren Baum frisch. KEIN `OnceLock`, gleiche Begruendung wie
/// bei [`read_start_by_search_env`]: der Wert ist ein Spec-Feld JE SEITE.
pub(crate) fn read_tree_reuse_env() -> bool {
    static WARNED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    let Ok(raw) = std::env::var("MOSAIC_TREE_REUSE") else {
        return false;
    };
    match raw.trim() {
        "" | "0" => false,
        "1" => true,
        _ => {
            WARNED.get_or_init(|| {
                eprintln!("WARNUNG: MOSAIC_TREE_REUSE={raw:?} ungueltig (0 aus, 1 an) -- aus (0) gilt.");
            });
            false
        }
    }
}

/// Default von [`SearchConfig::tree_reuse_round5`] (`PREREG_tree_reuse.md`
/// par.2/par.5.4, Nutzer-Entscheid 2026-10-06): `true` = Runde 5 wird bei
/// eingeschaltetem `tree_reuse` MITGENOMMEN. Bei `tree_reuse == false` ist der
/// Wert wirkungslos; der Bestand (Knopf aus) bleibt davon unberuehrt.
pub const TREE_REUSE_ROUND5_DEFAULT: bool = true;

/// `MOSAIC_TREE_REUSE_ROUND5` als 0/1 (`PREREG_tree_reuse.md` par.2/par.5.4):
/// Env-Default des Seiten-Felds [`SearchConfig::tree_reuse_round5`] fuer Seiten
/// ohne Spec-Feld.
///
/// `1` (Default, auch bei fehlender oder ungueltiger Variable,
/// [`TREE_REUSE_ROUND5_DEFAULT`]) = Runde 5 mitnehmen; `0` = der Ausschluss ueber
/// `round5::applies` aus dem ersten Entwurf. KEIN `OnceLock` fuer den Wert,
/// gleiche Begruendung wie bei [`read_tree_reuse_env`]: Spec-Feld JE SEITE.
pub(crate) fn read_tree_reuse_round5_env() -> bool {
    static WARNED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    let Ok(raw) = std::env::var("MOSAIC_TREE_REUSE_ROUND5") else {
        return TREE_REUSE_ROUND5_DEFAULT;
    };
    match raw.trim() {
        "" => TREE_REUSE_ROUND5_DEFAULT,
        "0" => false,
        "1" => true,
        _ => {
            WARNED.get_or_init(|| {
                eprintln!(
                    "WARNUNG: MOSAIC_TREE_REUSE_ROUND5={raw:?} ungueltig (0 ohne Runde 5, 1 mit) -- mit Runde 5 (1) gilt."
                );
            });
            TREE_REUSE_ROUND5_DEFAULT
        }
    }
}

/// Default von [`SearchConfig::moon_order_variants`]
/// (`PREREG_moon_stack_order.md` par.4): `1` = BESTAND, der Fan-out ueber die
/// Reihenfolge-Varianten bleibt an. `0` = nur die kanonische Restreihenfolge,
/// wie sie der Heuristik-Pfad nimmt (`validation.rs::generate_valid_moves`).
pub const MOON_ORDER_VARIANTS_DEFAULT: u8 = 1;

/// Dritter Wert von [`SearchConfig::moon_order_variants`]
/// (`PREREG_moon_stack_order.md` par.9, Stufe 3): KEIN Fan-out im Suchbaum
/// (die Zugauswahl sieht genau EINEN Kandidaten je Zugidee, exakt wie bei
/// `0`), und NACH der Zugwahl entscheidet [`moon_order_post_search`] ueber
/// die Reihenfolge -- ueber den FOLGEZUSTAND, in dem der GEGNER am Zug ist.
///
/// Warum getrennt von `1`: `moon_order` ist heute Teil der Zugaktion, der
/// Fan-out macht daraus bis zu sechs VERSCHIEDENE Zuege im selben
/// Kandidatenfeld (an der Wurzel rangt Gumbel bei @400 nur
/// `gumbel_top_m_for_budget(400)` = 16 davon). Sachlich ist der Stapelaufbau
/// aber ein FOLGESCHRITT der Zugwahl, kein Alternativzug (par.9).
pub const MOON_ORDER_VARIANTS_POST_SEARCH: u8 = 2;

/// Groesster gueltiger Wert von [`SearchConfig::moon_order_variants`].
pub const MOON_ORDER_VARIANTS_MAX: u8 = MOON_ORDER_VARIANTS_POST_SEARCH;

/// `MOSAIC_MOON_ORDER_VARIANTS` als 0/1/2 (`PREREG_moon_stack_order.md`
/// par.4 fuer 0/1, par.9 fuer 2).
///
/// `1` (Default, auch bei fehlender oder ungueltiger Variable) ist der
/// BESTAND und zwar im starken Sinn: `build_untried_actions` faechert einen
/// SmallFactorySun-Zug mit mindestens 2 Reststeinen weiter ueber ALLE
/// eindeutigen Permutationen auf (`unique_moon_orders`), Prior = P(Basis) x
/// P(Reihenfolge | Plackett-Luce). `0` legt je (Farbe, Reihe) genau EINEN
/// Kandidaten an, mit der kanonischen Restreihenfolge aus
/// `game::drafting_actions` -- derselben, die der Heuristik-Pfad spielt.
/// `2` faechert wie `0` NICHT auf und schiebt die Reihenfolge in die
/// Nachsuche ([`MOON_ORDER_VARIANTS_POST_SEARCH`]).
///
/// KEIN `OnceLock` -- gleiche Begruendung wie bei
/// [`read_return_order_mode_env`]: der Wert ist ein Spec-Feld JE SEITE.
pub(crate) fn read_moon_order_variants_env() -> u8 {
    static WARNED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    let Ok(raw) = std::env::var("MOSAIC_MOON_ORDER_VARIANTS") else {
        return MOON_ORDER_VARIANTS_DEFAULT;
    };
    if raw.trim().is_empty() {
        return MOON_ORDER_VARIANTS_DEFAULT;
    }
    match raw.trim().parse::<u8>() {
        Ok(v) if v <= MOON_ORDER_VARIANTS_MAX => v,
        _ => {
            WARNED.get_or_init(|| {
                eprintln!(
                    "⚠️  MOSAIC_MOON_ORDER_VARIANTS={raw:?} ungueltig (0 kanonisch, 1 Fan-out, \
                     2 Nachsuche) -- Fan-out (1) gilt."
                );
            });
            MOON_ORDER_VARIANTS_DEFAULT
        }
    }
}

/// Default von [`SearchConfig::moon_order_search_sims`], dem Budget der
/// Mondstapel-Nachsuche JE VARIANTE (`PREREG_moon_stack_order.md` par.9).
///
/// **Warum 256 und nicht weniger:** die Nachsuche soll den naechsten Halbzug
/// des GEGNERS bewerten, nicht nur das Blatt (par.9: "eine reine
/// Blattbewertung reicht dafuer NICHT"). Die Wurzelbreite eines Gumbel-Baums
/// ist `gumbel_top_m_for_budget(sims) = clamp(round(sims/16), 4,
/// GUMBEL_TOP_M)`; bei 256 ergibt das `round(16)` = 16 = [`GUMBEL_TOP_M`],
/// also GENAU die Breite, die auch die erste Suche im Betrieb bekommt
/// (`round(400/16)=25`, geklemmt auf 16). 256 ist der KLEINSTE Wert mit
/// dieser Eigenschaft. Darunter wird die Antwort des Gegners auf einem
/// engeren Kandidatenfeld bewertet als die Stellung, aus der sie kommt --
/// und genau die Antwort, um die es geht (der frisch oben liegende Stein
/// wird genommen oder eben nicht), ist eine unter vielen legalen.
///
/// Das Budget kommt OBENDRAUF, nicht aus dem Wurzelbudget (par.9,
/// Nutzer-Praezisierung: "eine normale suche machen mit 400 sims im ersten
/// schritt. dann eine nachgelagerte fuer die sonnenfelder"). Mehrkosten je
/// betroffenem Sonnenzug: `Varianten x sims`, Varianten aus
/// [`unique_moon_orders`] (hoechstens 3! = 6).
///
/// `0` schaltet die Nachsuche ab -- dann verhaelt sich `2` wie `0`
/// (kanonische Reihenfolge, kein Fan-out).
pub const MOON_ORDER_SEARCH_SIMS_DEFAULT: u32 = 256;

/// `MOSAIC_MOON_ORDER_SEARCH_SIMS` (`PREREG_moon_stack_order.md` par.9).
/// Nicht parsbar oder leer -> Default plus einmalige Warnung; kein Panik-Pfad
/// (gleiche Disziplin wie [`read_moon_order_variants_env`]). KEIN `OnceLock`,
/// aus demselben Grund: der Wert ist ein Spec-Feld JE SEITE.
/// Rundenfenster-Skalierung der Nachsuche (`PREREG_moon_stack_order.md` par.11,
/// Weg C3): `0` = aus (Bestand, bitidentisch), `1` = an.
///
/// **Was sie tut:** das Budget je Variante wird mit der RESTLAENGE der Runde
/// gewichtet statt fest zu bleiben -- frueh in der Runde, wo noch viel
/// passiert, rechnet die Nachsuche laenger; kurz vor dem Rundenende kuerzer.
/// Der Faktor ist `0,5 + r / KAPAZITAET` (siehe [`moon_order_scale_factor`]),
/// liegt also zwischen 0,5 und 1,5 und ist im Mittel rund 1 -- das A/B misst
/// damit die VERTEILUNG der Rechenzeit, nicht ihre Menge.
///
/// **Warum nicht der Rundenloeser als Bewerter** (die naheliegende Form von
/// "Rundensicht"): genau das ist in der Nacht zum 2026-09-15 an K4 gescheitert
/// (`PREREG_round_estimate_leaf_term.md` par.7c/7d) -- ein Term, der den
/// RUNDENSCORE an die Bewertung haengt, macht die Suche rundenscore-gierig und
/// verliert Spalten und Spezialfelder. Der Value-Kopf schaetzt den
/// PARTIEausgang, und das soll er behalten.
pub const MOON_ORDER_SEARCH_SCALE_DEFAULT: u32 = 0;

/// Steine, die zu Rundenbeginn im Spiel sind: 4 kleine Fabriken a 4 plus die
/// grosse Fabrik mit 5 (`state.rs` NUM_SMALL_FACTORIES / TILES_PER_*). Das ist
/// eine KONSTRUKTIONS-Groesse, kein gemessener Wert -- CLAUDE.md verbietet,
/// eine Konstante auf einer unvollstaendigen Messreihe zu verankern.
pub(crate) const MOON_ORDER_ROUND_CAPACITY: usize = crate::state::NUM_SMALL_FACTORIES
    * crate::state::TILES_PER_SMALL_FACTORY
    + crate::state::TILES_PER_LARGE_FACTORY;

/// Noch nehmbare Steine in allen Quellen -- das Mass fuer "wie lang ist die
/// Runde noch". Zaehlt Sonnen- UND Mondsteine, weil beide Zuege ermoeglichen.
pub(crate) fn moon_order_round_remaining(state: &GameState) -> usize {
    let klein: usize = state
        .factories
        .iter()
        .map(|f| f.sun_tiles.len() + f.moon_stacks.iter().map(|s| s.len()).sum::<usize>())
        .sum();
    klein + state.large_factory.sun_tiles.len() + state.large_factory.moon_pool.len()
}

/// Skalenfaktor `0,5 + r / KAPAZITAET`, geklammert auf `[0,5; 1,5]`.
///
/// Die Klammerung oben ist noetig, weil die grosse Fabrik ueber die Runde
/// Reste aufnimmt und `r` dadurch die Anfangskapazitaet ueberschreiten kann.
pub(crate) fn moon_order_scale_factor(state: &GameState) -> f64 {
    let r = moon_order_round_remaining(state) as f64;
    (0.5 + r / MOON_ORDER_ROUND_CAPACITY as f64).clamp(0.5, 1.5)
}

/// `MOSAIC_MOON_ORDER_SEARCH_SCALE` (par.11). Ungueltig -> Default plus
/// einmalige Warnung, gleiche Disziplin wie die Nachbarn.
pub(crate) fn read_moon_order_search_scale_env() -> u32 {
    static WARNED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    let Ok(raw) = std::env::var("MOSAIC_MOON_ORDER_SEARCH_SCALE") else {
        return MOON_ORDER_SEARCH_SCALE_DEFAULT;
    };
    if raw.trim().is_empty() {
        return MOON_ORDER_SEARCH_SCALE_DEFAULT;
    }
    match raw.trim().parse::<u32>() {
        Ok(v) if v <= 1 => v,
        _ => {
            WARNED.get_or_init(|| {
                eprintln!(
                    "⚠️  MOSAIC_MOON_ORDER_SEARCH_SCALE={raw:?} ungueltig (0 oder 1) --                      {MOON_ORDER_SEARCH_SCALE_DEFAULT} gilt."
                );
            });
            MOON_ORDER_SEARCH_SCALE_DEFAULT
        }
    }
}

// ── Stichentscheid der tau-Zugwahl (MOSAIC_TAU_TIEBREAK_Q) ──────────────────
//
// `PREREG_asymmetric_selfplay.md` par.5e/par.5e1 (Frage 3). Wirkt NUR im
// tau-Zweig der Self-Play-Zugwahl (`self_play::net_drafting_policy_with_own_gap`,
// der Zweig ab `MOSAIC_TAU_ARGMAX_FROM_MOVE` bzw. ab dem Ausflug-Override): dort
// entscheidet er, welche Aktion GESPIELT wird. Policy-Ziel (`completed_q_policy`),
// `root_q` und `root_child_q` bleiben unberuehrt (derselbe Grundsatz wie bei
// `MOSAIC_ACTION_TEMP`). Der Arena-Pfad (`net_search_drafting_action`, Zugwahl
// `select_final_root_child`) betritt den tau-Zweig nie; dort ist der Knopf
// wirkungslos.

/// `0` = Bestand: `argmax_index` der Besuche, Gleichstand = ERSTER Eintrag in
/// Kinderreihenfolge, ohne Q. Der Zweig der Modi 1/2 wird nicht betreten.
pub const TAU_TIEBREAK_Q_DEFAULT: u8 = 0;
/// Modus 1: argmax der Besuche, Gleichstand nach Q gebrochen -- dieselbe
/// Ordnung wie der `deterministic`-Zweig (`self_play::visits_then_q_index`).
pub const TAU_TIEBREAK_Q_VISITS_THEN_Q: u8 = 1;
/// Modus 2: unter den Halving-Ueberlebenden (`visits > 0 && visits >= n_min`,
/// [`RootOwnStats`]) das hoechste Q; ohne Ueberlebende Rueckfall auf Modus 1.
pub const TAU_TIEBREAK_Q_SURVIVORS: u8 = 2;

/// Gueltigkeitspruefung des Env-Textes: `0`, `1` oder `2` (getrimmt), leer =
/// Default. `None` = ungueltig. Reine Funktion, damit sie ohne Prozess-Umgebung
/// testbar ist.
pub(crate) fn sanitize_tau_tiebreak_q(raw: &str) -> Option<u8> {
    let t = raw.trim();
    if t.is_empty() {
        return Some(TAU_TIEBREAK_Q_DEFAULT);
    }
    t.parse::<u8>().ok().filter(|v| *v <= TAU_TIEBREAK_Q_SURVIVORS)
}

/// `MOSAIC_TAU_TIEBREAK_Q` (par.5e1). Ungueltig -> Default plus einmalige
/// Warnung, gleiche Disziplin wie [`read_moon_order_search_scale_env`]. Kein
/// OnceLock-Cache: `SearchConfig::from_env` liest je Agent-Konstruktion frisch.
pub(crate) fn read_tau_tiebreak_q_env() -> u8 {
    static WARNED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    let Ok(raw) = std::env::var("MOSAIC_TAU_TIEBREAK_Q") else {
        return TAU_TIEBREAK_Q_DEFAULT;
    };
    match sanitize_tau_tiebreak_q(&raw) {
        Some(v) => v,
        None => {
            WARNED.get_or_init(|| {
                eprintln!(
                    "WARNUNG: MOSAIC_TAU_TIEBREAK_Q={raw:?} ungueltig (0, 1 oder 2) -- \
                     {TAU_TIEBREAK_Q_DEFAULT} gilt."
                );
            });
            TAU_TIEBREAK_Q_DEFAULT
        }
    }
}

// ── Variante B: Rundenuebergang im Suchblatt (MOSAIC_ROUND_TRANSITION_LEAF) ──
//
// `PREREG_round_transition_search_sampling.md` par.9 (fuer v29 eingetaktet),
// Bauvorgaben par.4.2 und par.10. Der Knopf sitzt am pseudo-terminalen Blatt
// (siehe `make_node`); die Bausteine selbst stehen in `round_transition.rs`.

/// Default: `0` = Bestand, bitidentisch. Der Zweig wird nicht betreten, es wird
/// KEINE Zufallszahl gezogen und kein Loeser aufgerufen.
pub const ROUND_TRANSITION_LEAF_DEFAULT: u32 = 0;
/// Der EINE eingeschaltete Wert (par.9: Tiling im Blatt, EINE Neubefuellung,
/// EIN Netzaufruf). Bewusst eine benannte Konstante statt einer nackten `1`,
/// damit die Variante A (N Stichproben, par.7) spaeter eine eigene Nummer
/// bekommen kann, ohne diesen Vergleich umzuschreiben.
pub const ROUND_TRANSITION_LEAF_ON: u32 = 1;

/// `MOSAIC_ROUND_TRANSITION_LEAF` (par.9). Ungueltig -> Default plus einmalige
/// Warnung, gleiche Disziplin wie die Nachbarn.
pub(crate) fn read_round_transition_leaf_env() -> u32 {
    static WARNED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    let Ok(raw) = std::env::var("MOSAIC_ROUND_TRANSITION_LEAF") else {
        return ROUND_TRANSITION_LEAF_DEFAULT;
    };
    if raw.trim().is_empty() {
        return ROUND_TRANSITION_LEAF_DEFAULT;
    }
    match raw.trim().parse::<u32>() {
        Ok(v) if v <= ROUND_TRANSITION_LEAF_ON => v,
        _ => {
            WARNED.get_or_init(|| {
                eprintln!(
                    "⚠️  MOSAIC_ROUND_TRANSITION_LEAF={raw:?} ungueltig (0 oder 1) -- \
                     {ROUND_TRANSITION_LEAF_DEFAULT} gilt."
                );
            });
            ROUND_TRANSITION_LEAF_DEFAULT
        }
    }
}

/// `MOSAIC_NET_TILING_TIEBREAK` (`PREREG_round_transition_search_sampling.md`
/// par.16.10). Ungueltig -> Default plus einmalige Warnung, gleiche Disziplin
/// wie [`read_round_transition_leaf_env`] darueber.
///
/// ACHTUNG, umgekehrte Polung gegenueber `round_transition_leaf`: der BESTAND
/// dieses Knopfs ist der EINGESCHALTETE Zustand
/// ([`crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT`] = 1, bis 2026-09-17
/// die harte Konstante `NET_TILING_TIEBREAK_ENABLED = true`). `0` ist die
/// Verhaltensaenderung, nicht `1`.
pub(crate) fn read_net_tiling_tiebreak_env() -> u32 {
    use crate::tiling_solver::{NET_TILING_TIEBREAK_DEFAULT, NET_TILING_TIEBREAK_OFF};
    static WARNED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    let Ok(raw) = std::env::var("MOSAIC_NET_TILING_TIEBREAK") else {
        return NET_TILING_TIEBREAK_DEFAULT;
    };
    if raw.trim().is_empty() {
        return NET_TILING_TIEBREAK_DEFAULT;
    }
    match raw.trim().parse::<u32>() {
        Ok(v) if v == NET_TILING_TIEBREAK_OFF || v == NET_TILING_TIEBREAK_DEFAULT => v,
        _ => {
            WARNED.get_or_init(|| {
                eprintln!(
                    "⚠️  MOSAIC_NET_TILING_TIEBREAK={raw:?} ungueltig (0 oder 1) -- \
                     {NET_TILING_TIEBREAK_DEFAULT} gilt."
                );
            });
            NET_TILING_TIEBREAK_DEFAULT
        }
    }
}

/// Bestand des E1-Knopfs `single_pass_other_val` (`PREREG_evaluator_pretests.md`
/// par.5a): AUS, also zwei Vorwaertspaesse je Netz-Blatt (Mover plus geflippter
/// `current_player`). War bis 2026-09-26 die Kompilierzeit-Konstante
/// [`MIRROR_OTHER_VAL`] mit demselben Wert.
pub const SINGLE_PASS_OTHER_VAL_DEFAULT: bool = false;

/// `MOSAIC_SINGLE_PASS_OTHER_VAL` (E1, `PREREG_evaluator_pretests.md` par.5a):
/// `1` = EIN Vorwaertspass je Netz-Blatt, `other_val = 1 - mover_val`; `0` oder
/// ungesetzt = Bestand ([`SINGLE_PASS_OTHER_VAL_DEFAULT`]). Ungueltig -> Default
/// plus einmalige Warnung, gleiche Disziplin wie die Nachbarn.
///
/// OnceLock statt frischem Lesen: der Wert ist zugleich der Default der
/// SearchConfig-FREIEN Blattbewertung [`net_leaf_eval`] (TD-Bootstrap- und
/// Rueckgabe-Label-Pfade in `round_transition_deep.rs`/`self_play.rs`), und die
/// laeuft je Blatt -- dort darf die Umgebung nicht je Aufruf geparst werden.
/// Folge wie bei allen OnceLock-Knoepfen: Variable setzen, DANN lesen.
pub(crate) fn single_pass_other_val_env() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let Ok(raw) = std::env::var("MOSAIC_SINGLE_PASS_OTHER_VAL") else {
            return SINGLE_PASS_OTHER_VAL_DEFAULT;
        };
        match raw.trim() {
            "" => SINGLE_PASS_OTHER_VAL_DEFAULT,
            "0" => false,
            "1" => true,
            _ => {
                eprintln!(
                    "⚠️  MOSAIC_SINGLE_PASS_OTHER_VAL={raw:?} ungueltig (0 oder 1) -- \
                     {} gilt.",
                    u8::from(SINGLE_PASS_OTHER_VAL_DEFAULT)
                );
                SINGLE_PASS_OTHER_VAL_DEFAULT
            }
        }
    })
}

/// Code-Review 2026-10-02 Befund 22c: Warntext, wenn Suche (Spec-Feld
/// `single_pass_other_val` der Seite) und Label-Pfade (Umgebung, siehe
/// [`net_leaf_eval`]) verschiedene Einpass-Stellungen fahren. Nur Meldung,
/// kein Verhaltenswechsel.
pub(crate) fn single_pass_split_warning(search_value: bool, label_env_value: bool) -> Option<String> {
    (search_value != label_env_value).then(|| {
        format!(
            "⚠️  single_pass_other_val: Suche (Spec) = {}, Labels (MOSAIC_SINGLE_PASS_OTHER_VAL) = {} --              die TD-Bootstrap- und Rundenuebergangs-Labels laufen mit einer ANDEREN Blattbewertung              als die Suche. Beide gleich setzen, falls das nicht gewollt ist.",
            u8::from(search_value),
            u8::from(label_env_value)
        )
    })
}

pub(crate) fn read_moon_order_search_sims_env() -> u32 {
    static WARNED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    let Ok(raw) = std::env::var("MOSAIC_MOON_ORDER_SEARCH_SIMS") else {
        return MOON_ORDER_SEARCH_SIMS_DEFAULT;
    };
    if raw.trim().is_empty() {
        return MOON_ORDER_SEARCH_SIMS_DEFAULT;
    }
    match raw.trim().parse::<u32>() {
        Ok(v) => v,
        _ => {
            WARNED.get_or_init(|| {
                eprintln!(
                    "⚠️  MOSAIC_MOON_ORDER_SEARCH_SIMS={raw:?} ungueltig (ganze Zahl >= 0) -- \
                     {MOON_ORDER_SEARCH_SIMS_DEFAULT} gilt."
                );
            });
            MOON_ORDER_SEARCH_SIMS_DEFAULT
        }
    }
}

pub(crate) fn read_return_order_mode_env() -> u8 {
    static WARNED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    let Ok(raw) = std::env::var("MOSAIC_RETURN_ORDER_MODE") else {
        return 0;
    };
    match raw.trim().parse::<u8>() {
        Ok(v) if v <= RETURN_ORDER_MODE_MAX => v,
        _ => {
            WARNED.get_or_init(|| {
                eprintln!(
                    "⚠️  MOSAIC_RETURN_ORDER_MODE={raw:?} ungueltig (0 Bestand, 1 netzbewertet, \
                     2 Heuristik) -- Modus 0 gilt."
                );
            });
            0
        }
    }
}

pub(crate) fn read_f64_env(name: &str, default: f64) -> f64 {
    match std::env::var(name) {
        Ok(s) => match s.trim().parse::<f64>() {
            Ok(v) => v,
            Err(_) => {
                eprintln!("⚠️  {name}={s:?} nicht als Zahl lesbar -- verwende Default {default}");
                default
            }
        },
        Err(_) => default,
    }
}

/// A3 (`PREREG_code_cleanup_closeout.md` par.3 Punkt 3, Review-Fund A3):
/// `score_utility_b` ist der Nenner in `atan((x - x0) / b)` -- bei `b == 0`
/// wird der Term zur Vorzeichenfunktion und bei `x == x0` zu `NaN`, bei
/// `b < 0` kehrt er das Vorzeichen der Marge um. Der Spec-Weg lehnt solche
/// Werte HART ab (`from_spec_file`, eine Spec legt das Suchverhalten
/// vollstaendig fest); der Env-Weg darf einen Prozess nicht stuerzen und
/// faellt darum auf [`SCORE_UTILITY_B_DEFAULT`] zurueck -- mit EINMALIGER
/// Warnung, gleiche Disziplin wie [`read_f64_env`]/[`read_envelope_profile_env`].
/// Gueltige Werte (alles > 0 und endlich, Default 20) kommen unveraendert
/// zurueck: bitidentisch zum Bestand.
pub(crate) fn sanitized_score_utility_b(raw: f64) -> f64 {
    static WARNED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    if raw > 0.0 && raw.is_finite() {
        return raw;
    }
    WARNED.get_or_init(|| {
        eprintln!(
            "⚠️  MOSAIC_SCORE_UTILITY_B={raw} ist nicht > 0 (endlich) -- verwende Default \
             {SCORE_UTILITY_B_DEFAULT} (b = 0 macht den Utility-Term zur Vorzeichenfunktion)."
        );
    });
    SCORE_UTILITY_B_DEFAULT
}

thread_local! {
    /// Test-Override fuer [`root_child_q_logging_enabled`] -- thread-lokal,
    /// gleiches Muster wie `tiling_solver::STATS_OVERRIDE`/`CACHE_OVERRIDE`:
    /// verhindert, dass ein Test die Prozess-weite `OnceLock`-gecachte
    /// Env-Var fuer ALLE parallel laufenden `cargo test`-Threads festlegt
    /// (`std::env::set_var` + `OnceLock::get_or_init` racet sonst gegen
    /// andere Test-Threads, die den Wert evtl. schon gelesen/gecacht haben).
    static ROOT_CHILD_Q_OVERRIDE: std::cell::Cell<Option<bool>> = std::cell::Cell::new(None);
}

/// `MOSAIC_ROOT_CHILD_Q=0` schaltet das Task-#35-Wurzelkind-Q-Logging ab
/// (Default AN, siehe STATUS.md Task #35 "Ranking-Loss auf Geschwister-Q").
/// Begruendung fuer den Default: `root_completed_q_raw`/`average_completed_q_raw`
/// serialisieren nur Werte, die `completed_q_per_candidate` fuer die ohnehin
/// bestehende `policy`-Softmax-Zielverteilung SCHON berechnet -- kein
/// zusaetzlicher Suchaufwand (keine weiteren Sims, kein weiterer Netz-Eval),
/// nur ein zusaetzlicher `Vec`-Clone kleiner `f64`-Listen je Drafting-
/// Entscheid. Abgeschaltet: `self_play.rs` prueft dieses Flag VOR dem
/// `root_child_q`-JSON-Insert (nicht hier in der Suche selbst) -- das
/// Self-Play-JSON ist dann byte-identisch zum Vor-#35-Format.
pub(crate) fn root_child_q_logging_enabled() -> bool {
    ROOT_CHILD_Q_OVERRIDE.with(|c| c.get()).unwrap_or_else(root_child_q_logging_enabled_env)
}

fn root_child_q_logging_enabled_env() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    // Gleiches OnceLock-Cache-Muster wie `tiling_solver::cache_enabled_env`.
    *ENABLED.get_or_init(|| std::env::var("MOSAIC_ROOT_CHILD_Q").map(|v| v != "0").unwrap_or(true))
}

#[cfg(test)]
pub(crate) fn set_root_child_q_logging_override_for_test(v: Option<bool>) {
    ROOT_CHILD_Q_OVERRIDE.with(|c| c.set(v));
}

/// Laufzeit-Utility-Blend-Gewicht `w` (Task #28). INITIAL aus
/// `MOSAIC_POINTS_UTILITY_W` gelesen (Prozessstart-Default, gleiches Parsing
/// wie zuvor), danach per [`set_aggression_params`] jederzeit neu setzbar
/// (GUI-Live-Regler) -- `Ordering::Relaxed`-Load, KEIN Neu-Parsen pro
/// Suchknoten. Default `0.0` -> `blended_leaf_win_prob` nimmt den Early-Out
/// (byte-identisches Bestandsverhalten, kein zusaetzlicher Rechenpfad).
pub(crate) fn points_utility_w() -> f64 {
    f64::from_bits(points_utility_w_cell().load(std::sync::atomic::Ordering::Relaxed))
}

/// Laufzeit-Denial-Gewicht `lambda_aggr` (Task #28). INITIAL aus
/// `MOSAIC_AGGR_LAMBDA` gelesen, gleiches Zellen-/Cache-Muster wie
/// `points_utility_w`. Default `0.0` (kein Gegner-Punkte-Abzug).
pub(crate) fn aggr_lambda() -> f64 {
    f64::from_bits(aggr_lambda_cell().load(std::sync::atomic::Ordering::Relaxed))
}

/// GUI-Live-Regler (Task #28, `PREREG_task28_aggression.md` Punkt 4 "Engine
/// (additiv, laufzeit-konfigurierbar)"): setzt `w`/`lambda_aggr` ATOMAR neu
/// (naechste PUCT-Blattauswertung sieht sofort den neuen Wert, kein
/// Prozess-Neustart noetig) -- PyO3-Bindung `set_aggression_params` in
/// `lib.rs` ruft dies direkt auf. Defensiv geklemmt auf die im PREREG
/// gemessenen/als sicher belegten Wertebereiche: `w` in `[0,1]` (gemessener
/// Betriebspunkt `w=0.1`, `w=1.0` waere reiner Punkte-Utility ohne
/// Win-Anteil -- ausserhalb bleibt undefiniertes Terrain), `lambda_aggr` in
/// `[0,5]` (Sweep deckte `{0; 0.5; 1; 2}` ab, `5` laesst Luft nach oben ohne
/// eine voellig unvalidierte Groessenordnung zuzulassen). Nicht-endliche
/// Eingaben (NaN/Inf, z.B. durch einen kaputten GUI-Request) fallen auf
/// `0.0` zurueck -- `f64::clamp` selbst liesse NaN unveraendert durch (siehe
/// dessen Doku), das waere hier keine echte Klemme.
pub(crate) fn set_aggression_params(w: f64, lambda_aggr: f64) {
    let w = if w.is_finite() { w.clamp(0.0, 1.0) } else { 0.0 };
    let lambda_aggr = if lambda_aggr.is_finite() { lambda_aggr.clamp(0.0, 5.0) } else { 0.0 };
    points_utility_w_cell().store(w.to_bits(), std::sync::atomic::Ordering::Relaxed);
    aggr_lambda_cell().store(lambda_aggr.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

/// Gegenstueck zu [`set_aggression_params`] -- liest beide Laufzeit-Werte in
/// einem Aufruf (PyO3-Bindung `get_aggression_params` in `lib.rs`).
pub(crate) fn get_aggression_params() -> (f64, f64) {
    (points_utility_w(), aggr_lambda())
}

/// Einmalige Warnung, wenn `w>0` konfiguriert ist, das geladene Netz aber
/// keinen `opp_points`-Kopf hat -- Legacy-Modelle bleiben dadurch unbeeinflusst
/// (Additiv-Regel), der Nutzer soll aber sehen, dass die Konfiguration
/// wirkungslos ist.
fn warn_missing_opp_head_once() {
    WARNED_NO_OPP_HEAD.get_or_init(|| {
        eprintln!(
            "⚠️  MOSAIC_POINTS_UTILITY_W>0 gesetzt, aber das geladene Netz hat keinen \
             opp_points-Kopf -- verhaelt sich wie w=0 (Legacy-Pfad, siehe \
             PREREG_task28_aggression.md)."
        );
    });
}

/// `warn_missing_opp_head_once`-Pendant fuer den Denial-Tie-Break
/// (PREREG_denial_tiebreak.md): eigene `OnceLock`+Funktion statt der obigen
/// wiederverwendet, weil die Meldung den jeweils betroffenen Env-Knopf beim
/// Namen nennen soll (sonst verwechselbar mit dem Task-#28-Blend, der einen
/// eigenen, unabhaengigen Knopf hat).
static WARNED_NO_OPP_HEAD_DENIAL_TIEBREAK: std::sync::OnceLock<()> = std::sync::OnceLock::new();

fn warn_missing_opp_head_for_denial_tiebreak_once() {
    WARNED_NO_OPP_HEAD_DENIAL_TIEBREAK.get_or_init(|| {
        eprintln!(
            "⚠️  MOSAIC_DENIAL_TIEBREAK_EPS>0 gesetzt, aber das geladene Netz hat keinen \
             opp_points-Kopf -- Denial-Tie-Break bleibt inert (siehe \
             PREREG_denial_tiebreak.md)."
        );
    });
}

// ── Task #30 (`evaluations/STATUS.md` Abschnitt "Task #30"): monotone
// Skalen-Korrektur (Platt-artig) des Value-Kopf-Outputs als Laufzeit-Knopf.
// Motivation: Gumbels σ ist LINEAR in der completed-Q-Perturbation, die
// gemessene 6-9%-Wertstauchung (R5-Kalibrierung, Task #27) wird also 1:1 in
// eine zu schwache Perturbation durchgereicht -- eine monotone Logit-Skalen-
// Korrektur AENDERT DIE ORDNUNG PER DEFINITION NICHT, kann aber die Stauchung
// aufheben. Gleiches OnceLock-Env-Var-Cache-Muster wie Task #28
// (`POINTS_UTILITY_W`/`AGGR_LAMBDA` oben) -- siehe `read_f64_env`-Doku.

/// Laufzeit-Cache fuer `MOSAIC_VALUE_CAL_A` (einmalig gelesen, siehe
/// `value_cal_a()`). Default `0.0` (kein Logit-Shift).
static VALUE_CAL_A: std::sync::OnceLock<f64> = std::sync::OnceLock::new();

/// Laufzeit-Cache fuer `MOSAIC_VALUE_CAL_B` (einmalig gelesen, siehe
/// `value_cal_b()`). Default `1.0` (keine Logit-Streckung).
static VALUE_CAL_B: std::sync::OnceLock<f64> = std::sync::OnceLock::new();

/// Laufzeit-Logit-Shift `A` (Task #30), einmalig aus `MOSAIC_VALUE_CAL_A`
/// gelesen und gecacht (NICHT pro Suchknoten neu geparst). Default `0.0`.
pub(crate) fn value_cal_a() -> f64 {
    *VALUE_CAL_A.get_or_init(|| read_f64_env("MOSAIC_VALUE_CAL_A", 0.0))
}

/// Laufzeit-Logit-Streckung `B` (Task #30), gleiches Cache-Muster wie
/// `value_cal_a`. Default `1.0`.
pub(crate) fn value_cal_b() -> f64 {
    *VALUE_CAL_B.get_or_init(|| read_f64_env("MOSAIC_VALUE_CAL_B", 1.0))
}

// ── PREREG_implicit_minimax_backup.md par.1: Implicit-Minimax-Backup-Knopf
// (Baier/Winands). PREREG_agent_encapsulation.md par.3/par.4 (Welle 1, Pilot):
// dieser Knopf ist der ERSTE, der aus dem prozessglobalen OnceLock-Env-Cache
// in die pro-Seite instanziierte `SearchConfig` migriert wurde -- die
// Selektion (`gumbel_select_child`) liest ab jetzt AUSSCHLIESSLICH das
// Config-Feld, kein OnceLock mehr im Suchpfad.

/// Pro-Suche-Kontext der Variante B (`PREREG_round_transition_search_
/// sampling.md` par.4.2/par.8): der BETRACHTER, aus dessen Sicht der
/// Kuppelstapel am Rundenende-Blatt gemischt wird (Wurzelspieler der Suche),
/// und das SALZ, mit dem der stellungsgebundene Seed verknuepft wird.
///
/// Beides wird EINMAL je Suche an der Wurzel gesetzt und nicht je Blatt --
/// genau das ist die Zusage von par.4.2: die Fuellung haengt an der Stellung,
/// nicht daran, wie viele Blaetter die Suche vorher gesehen hat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoundTransitionLeafCtx {
    /// Wurzelspieler der Suche (`viewer` fuer `determinize_dome_pool`).
    pub viewer: usize,
    /// EINE Zahl aus dem abgeleiteten Such-Strom der Partie.
    pub salt: u64,
}

/// Konfiguration EINER Suchseite (Welle 1 der Agenten-Kapselung). Buendelt
/// Knopfwerte, die frueher prozessglobal galten, aber PRO SEITE
/// unterschiedlich gesetzt werden sollen -- angedockt an die bestehenden
/// Pro-Seite-Objekte (`self_play::NetArenaAgent`/`NetSelfPlayAgent`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SearchConfig {
    /// Mischgewicht `alpha` fuer die Selektions-Q-Beimischung des implizit-
    /// minimax-propagierten Werts (PREREG_implicit_minimax_backup.md par.1,
    /// `mix_q_with_implicit_minimax`). Default `0.0` (keine Beimischung).
    pub implicit_minimax_alpha: f64,
    /// Gewicht des Langreihen-INITIIERUNGS-Additivs am Blattwert
    /// (`PREREG_long_row_payoff.md` par.3/B1). Default `0.0` =
    /// byte-identisches Bestandsverhalten.
    ///
    /// Zielt ausdruecklich auf den ERSTEN Stein in Musterreihe 5/6, nicht
    /// auf Fortschritt darin: par.2a hat gemessen, dass das Netz beim
    /// FORTSETZEN nicht auffaellig schlechter ist als der Heuristik-Lehrer
    /// (Verhaeltnis 0,22 auf beiden Zustandsverteilungen), beim BEGINNEN
    /// dagegen um Faktor ~3 (Policy-Masse 11,5 % gegen 25,2 %, flach ueber
    /// R1-4). Deshalb Stufenfunktion 0->1, kein Rampenterm.
    pub long_row_init_shaping_w: f64,
    /// K1 (`PREREG_saturating_score_utility.md` par.14): Gewicht `c` der
    /// saettigenden, re-zentrierten Margen-Utility am Netz-Blattwert,
    /// `u = c * (2/pi) * atan((x - x0) / b)` mit `x` der Punktemarge des
    /// Blatts (Punkte- minus Gegnerpunkte-Kopf, Punkteeinheiten) und `x0`
    /// derselben Marge an der Wurzel. Default `0.0` = aus, byte-identisches
    /// Bestandsverhalten (der Block wird komplett uebersprungen).
    pub score_utility_c: f64,
    /// Breite `b` der Saettigung in Punkten (par.14.1: Referenzsetzung 20,
    /// Nutzer-Entscheid 2026-09-03). Nur wirksam bei `score_utility_c != 0`.
    pub score_utility_b: f64,
    /// Wurzelmarge `x0` in Punkten, ABSOLUT (Spieler 0 minus Spieler 1),
    /// beim Wurzelaufbau in `build_gumbel_tree`/`build_net_tree` aus dem
    /// Wurzel-Forecast gesetzt (`with_root_margin`) und ueber die Config an
    /// jedes Blatt gereicht -- bewusst KEIN prozessweiter Cache (Regel
    /// "prozessweite Knoepfe: kein Spiegelmatch"). `None` ausserhalb einer
    /// Suche, bei `c == 0` oder wenn das Netz keinen der beiden Koepfe hat;
    /// dann ist der Term aus.
    pub score_utility_root_margin: Option<f64>,
    /// K3 (e), `PREREG_geometric_envelope.md` par.8.2: `C_HULL`, Gewicht des
    /// Huellen-Potentials am Netz-Blattwert (`shift = C_HULL * tanh(w_e(r) *
    /// (H0 - H1))`, Nullsumme, geklammert). Default `0.0` = aus, byte-identisch.
    pub envelope_search_c: f64,
    /// K3 (d), par.8.3: `W_TILE`, Punkte je Zellenkosten-Einheit fuer den
    /// Huellen-Gewinn eines Tiling-Abschlusses in Runde 1-4. Default `0.0` =
    /// Bestandspfad (Netz-Stichentscheid unveraendert).
    pub envelope_tiling_w: f64,
    /// K3-Profil `w_e(Runde 1..5)` (par.8.5: aus der Verlaesslichkeit des
    /// Value-Kopfs je Traeger berechnet, Runde 5 immer 0). Default ist die
    /// gemessene b01-Kurve (`envelope::ENVELOPE_PROFILE_DEFAULT`).
    pub envelope_profile: [f64; 5],
    /// K3 (d), par.8.6 (Nutzer 2026-09-03): `W_VAL`, Punkte je vorhergesagtem
    /// Endpunkt fuer den Value-Anteil im Tiling-Score (Marge aus Punkte- und
    /// Gegnerpunkte-Kopf am Endzustand des Kandidaten, Gewicht `1 - w_e`).
    /// Default `0.0` = aus; bei `> 0` entfaellt der multiplikative
    /// Netz-Stichentscheid. Nur Runde 1-4.
    pub envelope_tiling_value_w: f64,
    /// Projektions-Modus des Such-Terms (e) (par.8.7/8.9): 0 Raster, 1
    /// Musterreihen (K3-P), 2 Erreichbarkeit, 3 Ownership. Seit der
    /// Promotion 2026-09-04 ein Spec-Feld (Pflicht), damit eine Spec das
    /// Suchverhalten VOLLSTAENDIG festlegt; Env-Default `MOSAIC_ENVELOPE_PROJECTED`.
    pub envelope_projection_mode: u8,
    /// K3-F (par.8.14, gebaut 2026-09-06): `w_flush`, Gewicht des
    /// Freiraeum-Bonus fuer gebundene Musterreihen, die die Huelle nicht
    /// mehr bedienen koennen (`envelope::row_can_serve_hull`). Nur in den
    /// Modi 1 und 4 wirksam; `0.0` = aus, bitidentisch. Spec-Pflichtfeld je
    /// Seite (`envelope_flush_w`), Env-Default `MOSAIC_ENVELOPE_FLUSH_W`.
    pub envelope_flush_w: f64,
    /// Huellenform des Such-Terms (e) (par.8.15 Teil B, gebaut 2026-09-06):
    /// 1 = Dreieck wie bisher (Default, bitidentisch), 2 = Dreieck plus die
    /// zweite Zelle der Rasterzeile 6 (LINKS (5,1), RECHTS (5,4); 22 Zellen,
    /// Gesamtkosten 62). Wirkt in ALLEN Projektions-Modi; Tiling-Zweig (d)
    /// und Huellen-Bauer bleiben auf dem Dreieck. Spec-Pflichtfeld je Seite
    /// (`envelope_hull_form`), Env-Default `MOSAIC_ENVELOPE_HULL_FORM`.
    pub envelope_hull_form: u8,
    /// K5 (`PREREG_special_tile_yield.md` par.9, gebaut 2026-09-07): `w_k5`,
    /// Gewicht der Regel "eine Spezialfliese in Reihe 6" in der
    /// K3-P-Projektion -- das noch unbelegte Spezialfeld auf einer
    /// Huellenzelle der Rasterzeile 6 zaehlt als kuenftig belegt, und die
    /// Normalzellen derselben Platte innerhalb der Huelle werden verstaerkt
    /// (`envelope::apply_row6_special_in`). Nur in den Modi 1 und 4
    /// wirksam; `0.0` = aus, bitidentisch. Spec-Pflichtfeld je Seite
    /// (`special_row6_w`), Env-Default `MOSAIC_SPECIAL_ROW6_W`.
    pub special_row6_w: f64,
    /// K3-D (`PREREG_geometric_envelope.md` par.8.9b Baustein 2 / par.12c,
    /// gebaut 2026-09-11): `dead_cell_w`, Gewicht des Abzugs je TOTER
    /// Huellenzelle -- eine Zelle der bestpassenden Huelle, die laut
    /// `column_build::cell_is_completable` nicht mehr erfuellbar ist, zaehlt
    /// `-dead_cell_w * (r + 1) / Gesamtkosten` (56 bzw. 62,
    /// `envelope::dead_hull_mass_in`). Wirkt in ALLEN Projektions-Modi;
    /// `0.0` = aus, bitidentisch. Spec-Feld je Seite (`dead_cell_w`,
    /// OPTIONAL mit Default 0), Env-Default `MOSAIC_DEAD_CELL_W`.
    pub dead_cell_w: f64,
    /// Jokerfeld-Regel (par.12c, gebaut 2026-09-11): `out_wild_w`, Anteil
    /// des Aussen-Abzugs, der fuer Zellen AUSSERHALB der Huelle ENTFAELLT,
    /// die zu einer bereits gelegten Kuppelplatte gehoeren
    /// (`envelope::outside_wild_mass_in`). `0.0` = voller Abzug wie bisher
    /// (bitidentisch), `1.0` = kein Abzug fuer solche Zellen. Wirkt in ALLEN
    /// Projektions-Modi. Spec-Feld je Seite (`out_wild_w`, OPTIONAL mit
    /// Default 0), Env-Default `MOSAIC_OUT_WILD_W`.
    pub out_wild_w: f64,
    /// K4 (`PREREG_round_estimate_leaf_term.md` par.3/par.6a, gebaut
    /// 2026-09-12): `C_est`, Gewicht des Rundenschaetzer-Terms am
    /// Netz-Blattwert (`shift = C_est * tanh((E(0) - E(1)) / B_est(Runde))`,
    /// Nullsumme, geklammert, Runde 5 null). `E` ist
    /// [`round_estimate_points`]. Default `0.0` = aus, bitidentisch (der
    /// Block wird komplett uebersprungen). Spec-Feld je Seite (`round_est_c`,
    /// OPTIONAL mit Default 0), Env-Default `MOSAIC_ROUND_EST_C`.
    pub round_est_c: f64,
    /// K4-Skala `B_est(Runde 1..4)` in Punkten (par.4 Variante (a)). Default
    /// [`ROUND_EST_B_PROFILE_DEFAULT`]. Nur wirksam bei `round_est_c != 0`;
    /// Spec-Feld je Seite (`round_est_b_profile`, OPTIONAL, vier Zahlen > 0),
    /// Env-Default `MOSAIC_ROUND_EST_B_PROFILE`.
    pub round_est_b_profile: [f64; 4],
    /// K6 (`PREREG_special_tile_yield.md` par.13/par.13.1, gebaut
    /// 2026-09-17): `w`, Gewicht des Spezial-Freischaltungs-Fortschritts am
    /// Netz-Blattwert
    /// (`shift = w * (U(0) - U(1)) / SPECIAL_UNLOCK_NORM`, Nullsumme,
    /// geklammert). `U` ist [`crate::scoring::unlock_progress_beta`] --
    /// reine Brettfunktion, kein Netzaufruf und kein Loeser. Default `0.0` =
    /// aus, bitidentisch (der Block wird komplett uebersprungen, es wird
    /// nicht einmal `U` gerechnet). Spec-Feld je Seite (`special_unlock_w`,
    /// OPTIONAL mit Default 0), Env-Default `MOSAIC_SPECIAL_UNLOCK_W`.
    pub special_unlock_w: f64,
    /// K6-Exponent `beta` des Teilkredits `wert_s * (n_s/3)^beta` in
    /// [`crate::scoring::unlock_progress_beta`] (par.13.1). Default
    /// [`SPECIAL_UNLOCK_BETA_DEFAULT`] = 2,0, der Buendelungs-Exponent der
    /// Progress-Familie. Nur wirksam bei `special_unlock_w != 0`; Spec-Feld
    /// je Seite (`special_unlock_beta`, OPTIONAL, >= 0), Env-Default
    /// `MOSAIC_SPECIAL_UNLOCK_BETA`.
    pub special_unlock_beta: f64,
    /// Rueckgabe-Reihenfolge der nicht gewaehlten Kuppelplatten
    /// (`PREREG_dome_return_order.md` par.4, gebaut 2026-09-12): `0` =
    /// Bestand (Ziehreihenfolge, bitidentisch, Default), `1` = netzbewertet
    /// (je Permutation ein Folgezustand, Value-Kopf aus Sicht des
    /// Ruecklegers), `2` = Heuristik "beste Platte nach oben" (ohne Netz).
    /// Wirkt am ENDE der Ziehserie (`self_play.rs::
    /// resolve_and_apply_stack_draw_with`) und im GUI-Default
    /// (`py.rs::apply_dome_stack_choose`), NICHT im Suchbaum
    /// (`game.rs::generate_draw_stack_moves` bleibt bei einem Kandidaten je
    /// (Platte, Slot)). Spec-Feld je Seite (`return_order_mode`, OPTIONAL mit
    /// Default 0), Env-Default `MOSAIC_RETURN_ORDER_MODE`.
    pub return_order_mode: u8,
    /// Startsetzung der Kuppelplatte per SUCHE statt per Handregel
    /// (`PREREG_start_dome_choice.md` par.9c, gebaut 2026-09-12): `0` =
    /// Bestand (`self_play::choose_start_placement`, bitidentisch, Default),
    /// `1` = [`search_start_placement`] -- Wurzel ist die Startsetzung des
    /// Spielers, Kinder sind die legalen Start-Aktionen, Blatt ist der
    /// gewoehnliche Netzwert samt Einhuellenden-Verschiebung.
    ///
    /// Gilt NUR, wo ein NETZ die Zuege macht. Heuristik-Seiten (hv1/hv2, der
    /// eingefrorene Elo-Anker) behalten die Handregel auch bei `1` -- ein
    /// Anker, der sich bewegt, ist keiner (CLAUDE.md, Anker-Invarianz).
    /// Spec-Feld je Seite (`start_by_search`, OPTIONAL mit Default 0),
    /// Env-Default `MOSAIC_START_BY_SEARCH`.
    pub start_by_search: u8,
    /// Fan-out ueber die Reihenfolge der Mondsteine nach einem Sonnenzug
    /// (`PREREG_moon_stack_order.md` par.4, gebaut 2026-09-14): `1` =
    /// Bestand (Default, bitidentisch) -- `build_untried_actions` legt bei
    /// einem SmallFactorySun-Zug mit mindestens 2 Reststeinen ALLE
    /// eindeutigen Permutationen als Kandidaten an
    /// ([`unique_moon_orders`]), Prior = P(Basis) x P(Reihenfolge |
    /// Plackett-Luce ueber die 5 Farb-Scores des Moon-Order-Kopfs). `0` =
    /// nur die kanonische Restreihenfolge, also genau ein Kandidat je
    /// (Farbe, Reihe), wie im Heuristik-Pfad
    /// (`validation.rs::generate_valid_moves`).
    ///
    /// Wirkt NUR in der Baum-Expansion der Netzsuche
    /// ([`node_from_net_outputs`]). Der Aktionsraum bleibt bei
    /// [`NUM_ACTIONS`] (par.6: die Aktions-ID kodiert die Reihenfolge
    /// ohnehin nicht), der Heuristik-Pfad bleibt unberuehrt (kein Fan-out
    /// fuer den Elo-Anker), und die TD-Bootstrap-Rollouts
    /// ([`drafting_action_priors`]) bleiben ebenfalls beim Bestand -- sie
    /// erzeugen Labels, keine Zuege (par.4 nennt als Wirkort die
    /// Expansion).
    ///
    /// `2` (`PREREG_moon_stack_order.md` par.9, Stufe 3, gebaut 2026-09-14)
    /// faechert NICHT auf -- die Kandidatenliste ist Zug fuer Zug die von
    /// `0` -- und laesst NACH der Zugwahl [`moon_order_post_search`] ueber
    /// die Reihenfolge entscheiden, mit
    /// [`SearchConfig::moon_order_search_sims`] Sims JE VARIANTE ueber den
    /// Folgezustand, in dem der GEGNER am Zug ist.
    ///
    /// Spec-Feld je Seite (`moon_order_variants`, OPTIONAL mit Default 1,
    /// damit alle eingefrorenen Specs weiter laden), Env-Default
    /// `MOSAIC_MOON_ORDER_VARIANTS`.
    pub moon_order_variants: u8,
    /// Sim-Budget der Mondstapel-Nachsuche JE VARIANTE
    /// (`PREREG_moon_stack_order.md` par.9). Wirkt AUSSCHLIESSLICH bei
    /// `moon_order_variants == `[`MOON_ORDER_VARIANTS_POST_SEARCH`]; bei `0`
    /// und `1` wird der Wert nie gelesen, der Zweig nie betreten. Begruendung
    /// des Defaults: [`MOON_ORDER_SEARCH_SIMS_DEFAULT`].
    ///
    /// Spec-Feld je Seite (`moon_order_search_sims`, OPTIONAL mit Default
    /// [`MOON_ORDER_SEARCH_SIMS_DEFAULT`]), Env-Default
    /// `MOSAIC_MOON_ORDER_SEARCH_SIMS`.
    pub moon_order_search_sims: u32,
    /// par.11 Weg C3: Budget der Nachsuche mit der Rundenrestlaenge gewichten
    /// (0 = aus/Bestand, 1 = an). Siehe [`moon_order_scale_factor`].
    pub moon_order_search_scale: u32,
    /// Stichentscheid der tau-Zugwahl im Self-Play (`PREREG_asymmetric_
    /// selfplay.md` par.5e1): [`TAU_TIEBREAK_Q_DEFAULT`] = Bestand,
    /// [`TAU_TIEBREAK_Q_VISITS_THEN_Q`], [`TAU_TIEBREAK_Q_SURVIVORS`]. Aendert
    /// nur die gespielte Aktion, nie das Policy-Ziel; die Suche selbst liest das
    /// Feld nicht. Einzige Nebenwirkung von Modus 2: die Wurzelstatistik
    /// [`RootOwnStats`] wird ausgelesen (reines Auslesen, kein RNG, kein Netz).
    ///
    /// Spec-Feld je Seite (`tau_tiebreak_q`, OPTIONAL; fehlt es, gilt der
    /// Env-Default `MOSAIC_TAU_TIEBREAK_Q`, ungesetzt [`TAU_TIEBREAK_Q_DEFAULT`]).
    /// Im Self-Play kann `self_play::tiebreak_side_configs` den Modus je Seite
    /// auf 0 setzen (`MOSAIC_TAU_TIEBREAK_SIDE`).
    pub tau_tiebreak_q: u8,
    /// Variante B des Rundenuebergangs (`PREREG_round_transition_search_
    /// sampling.md` par.9): `0` = aus, Bestand und bitidentisch;
    /// [`ROUND_TRANSITION_LEAF_ON`] = am pseudo-terminalen Blatt der Runden 1-4
    /// wird VOR der Netzbewertung das Tiling beider Seiten exakt aufgeloest und
    /// GENAU EINE Fabrik-Neubefuellung gezogen -- bewertet wird dann der Zustand
    /// NACH dem Uebergang.
    ///
    /// Spec-Feld je Seite (`round_transition_leaf`, OPTIONAL mit Default
    /// [`ROUND_TRANSITION_LEAF_DEFAULT`], damit jede eingefrorene Spec weiter
    /// laedt UND weiter dasselbe tut), Env-Default
    /// `MOSAIC_ROUND_TRANSITION_LEAF`.
    pub round_transition_leaf: u32,
    /// Pro-Suche-Kontext der Variante B, NICHT aus Spec oder Umgebung --
    /// gesetzt von [`with_round_transition_leaf_context`] an der Wurzel jeder
    /// Suche, gleiche Bauform wie [`SearchConfig::score_utility_root_margin`]
    /// (ein aus der Wurzel abgeleiteter Wert, der in der Kopie mitlaeuft).
    /// `None` heisst "kein Kontext" -- dann bleibt das Blatt beim Bestand, auch
    /// wenn der Knopf an ist (kein stiller Halbzustand: die drei Suchtreiber
    /// setzen ihn, siehe dortige Aufrufe).
    pub round_transition_leaf_ctx: Option<RoundTransitionLeafCtx>,
    /// Netz-Stichentscheid im TILING dieser Seite
    /// (`PREREG_round_transition_search_sampling.md` par.16.10, Nutzer
    /// 2026-09-17: "tiling stichentscheid als knopf bauen und im A/B messen"):
    /// [`crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT`] (= 1) ist der
    /// BESTAND, [`crate::tiling_solver::NET_TILING_TIEBREAK_OFF`] schaltet den
    /// Zweig an BEIDEN Lesestellen ab
    /// (`tiling_solver::best_first_step_exact_or_valued_envelope` und
    /// `best_first_step_envelope_valued`), dann entscheiden die exakten Punkte
    /// bzw. der bereinigte Huellen-Score.
    ///
    /// Umgekehrte Polung gegenueber den Nachbarn: `0` ist hier die
    /// Verhaltensaenderung. Spec-Feld je Seite (`net_tiling_tiebreak`,
    /// OPTIONAL mit Default 1, damit jede eingefrorene Spec weiter laedt UND
    /// weiter genau dasselbe tut), Env-Default `MOSAIC_NET_TILING_TIEBREAK`.
    ///
    /// Der Wert wird als PARAMETER bis in den Solver gereicht (ueber
    /// `PlayerLoopConfig`), nicht ueber einen prozessweiten Getter -- sonst
    /// waere das A/B "Champion mit gegen Champion ohne" im selben Prozess nicht
    /// fahrbar.
    pub net_tiling_tiebreak: u32,
    /// E1 (`PREREG_evaluator_pretests.md` par.5a/5b): Einpass-Konsum des
    /// Netz-Blattwerts DIESER SEITE. `false` = Bestand (bitidentisch): je
    /// Blatt zwei Vorwaertspaesse, der zweite auf geflipptem `current_player`,
    /// `other_val` aus ihm. `true` = EIN Vorwaertspass, `other_val = 1 -
    /// mover_val`, kein Batch-2-Aufruf und keine Perspektiven-Divergenz-
    /// Zaehlung (sie waere per Konstruktion 0).
    ///
    /// Wirkt an allen Blattstellen der Netzsuche (`make_node`,
    /// `batched_expand_root_candidates`, Variante-B-Blatt ueber
    /// [`net_leaf_eval_with`]). Die SearchConfig-freien Label-Pfade
    /// ([`net_leaf_eval`]) folgen dem Env-Knopf, nicht diesem Feld. Weichen
    /// beide ab, warnt `self_play::run_net_self_play` beim Start
    /// ([`single_pass_split_warning`], Code-Review 2026-10-02 Befund 22c);
    /// bewusst ohne Verhaltenswechsel.
    ///
    /// Spec-Feld je Seite (`single_pass_other_val`, OPTIONAL, 0 oder 1; fehlt
    /// es, gilt der Env-Default), Env-Default `MOSAIC_SINGLE_PASS_OTHER_VAL`.
    /// Ersetzt die Kompilierzeit-Konstante [`MIRROR_OTHER_VAL`].
    pub single_pass_other_val: bool,
    /// Runde-5-Schalter DIESER SEITE (`PREREG_r5_net_vs_solver.md` par.2):
    /// `true` = Bestand, der Netzpfad uebergibt die Drafting-Entscheidung in
    /// Runde 5 an den Expectiminimax-Loeser (`round5::choose_action`); `false`
    /// = das Netz sucht in Runde 5 wie in Runde 1-4 (Gumbel, Netz-Blattwert).
    ///
    /// Gelesen an den fuenf Netz-Sucheinstiegen ueber
    /// [`r5_solver_takes_over`]. NICHT betroffen: die Heuristik-Bahn
    /// (`mcts.rs`, Elo-Anker), der eingefrorene `round5_anchor.rs`, das
    /// Tiling in Runde 5 und die TD-Bootstrap-Labels 4->5
    /// (`round5::exact_round5_outcome`).
    ///
    /// Spec-Feld je Seite (`r5_net_solver`, OPTIONAL, 0 oder 1; fehlt es, gilt
    /// der Env-Default), Env-Default `MOSAIC_R5_NET_SOLVER`
    /// ([`crate::round5::net_solver_enabled`]). Umgekehrte Polung: `false` ist
    /// die Verhaltensaenderung.
    pub r5_net_solver: bool,
    /// Runde-5-Loeser DIESER SEITE mit iterativer Vertiefung
    /// (`PREREG_r5_net_vs_solver.md` par.5a, `round5::choose_action_iterative`).
    /// `false` = Bestand (`round5::choose_action`-Rechenweg). Wirkt nur, wenn
    /// [`Self::r5_net_solver`] an ist und Runde 5 laeuft
    /// ([`r5_solver_takes_over`]); gelesen ueber [`r5_solver_action`] und
    /// [`r5_solver_action_and_root_q`].
    ///
    /// Spec-Feld je Seite (`r5_solver_iterative`, OPTIONAL, 0 oder 1 als Zahl;
    /// fehlt es, gilt der Env-Default `MOSAIC_R5_SOLVER_ITERATIVE`,
    /// [`crate::round5::solver_iterative_env`]).
    pub r5_solver_iterative: bool,
    /// Knotenbudget des Runde-5-Loesers DIESER SEITE je Entscheidung
    /// (`PREREG_r5_net_vs_solver.md` par.5a). Gilt fuer beide Bauformen: im
    /// Bestandspfad nur fuer den Knotenzaehler (Not-Deckel bleibt
    /// `round5::TIME_BUDGET`), im iterativen Pfad zusaetzlich fuer den
    /// mitwachsenden Not-Deckel `round5::deadline_for_budget`.
    ///
    /// Spec-Feld je Seite (`r5_solver_node_budget`, OPTIONAL, ganze Zahl
    /// >= 1; fehlt es, gilt der Env-Default `MOSAIC_R5_NODE_BUDGET`, also
    /// [`crate::round5::node_budget`], ohne Variable `round5::NODE_BUDGET` =
    /// 200). Die Label-Pfade (`round5::exact_round5_outcome`) und die
    /// Heuristik-Bahn lesen weiter nur den Env-Wert.
    pub r5_solver_node_budget: u64,
    /// Sim-Zahl der NETZSUCHE DIESER SEITE nur in Runde 5
    /// (`PREREG_r5_net_vs_solver.md` par.5b, Stufen 2E/2E-b/2S). `None` =
    /// Bestand: Runde 5 laeuft mit den Sims der ganzen Partie. `Some(n)`
    /// ersetzt in Runde 5 die BASIS-Sims der Seite (vor `net_effective_sims`,
    /// also mit derselben Aktionszahl-Skalierung wie jede andere Entscheidung).
    ///
    /// Wirkt nur, wenn die Netzsuche Runde 5 tatsaechlich spielt, also bei
    /// `r5_net_solver == false`; bei `true` uebernimmt der Loeser und das Feld
    /// ist wirkungslos. Gelesen ueber [`r5_adjusted_base_sims`] an den beiden
    /// Agenten-Einstiegen (Arena `self_play::net_arena_choose_action`, auch
    /// vom Referee benutzt, und Self-Play `NetSelfPlayAgent::decide`).
    ///
    /// Spec-Feld je Seite (`r5_net_sims`, OPTIONAL, ganze Zahl 1..1000000).
    /// BEWUSST OHNE Env-Knopf: dieselbe Regel wie bei `sims` -- eine zweite,
    /// prozessweite Quelle gaelte fuer beide Seiten und machte das A/B
    /// "Netz @400 in Runde 5 gegen Netz @100" im selben Prozess unmoeglich.
    pub r5_net_sims: Option<u32>,
    /// Sim-Zahl der NETZSUCHE DIESER SEITE je Runde 1-4
    /// (`PREREG_entity_search_generations.md` par.4d, Ast R). `None` =
    /// Bestand: jede Runde laeuft mit den Basis-Sims der Seite. `Some([r1, r2,
    /// r3, r4])` ersetzt in Runde r (Drafting, `round_number` 1..=4) die
    /// BASIS-Sims (vor `net_effective_sims`, also mit derselben
    /// Aktionszahl-Skalierung wie jede andere Entscheidung); die
    /// Startsetzungs-Suche (`start_by_search`) bekommt den Wert von Runde 1.
    /// Runde 5 bleibt unberuehrt (dort gilt [`Self::r5_net_sims`] bzw. die
    /// Basis). Gelesen ueber [`round_adjusted_base_sims`] an denselben
    /// Einstiegen wie `r5_net_sims` und ueber [`start_placement_base_sims`] in
    /// [`search_start_placement`].
    ///
    /// Spec-Feld je Seite (`round_net_sims`, OPTIONAL, Liste mit genau vier
    /// ganzen Zahlen 1..1000000). BEWUSST OHNE Env-Knopf, Begruendung wie bei
    /// `r5_net_sims`.
    pub round_net_sims: Option<[u32; 4]>,
    /// Sim-Zahl der NETZSUCHE DIESER SEITE je KNOTENART in Runde 1-4
    /// (`PREREG_entity_search_generations.md` par.4d, Arm R2). `None` =
    /// Bestand. `Some(s)` ersetzt im Drafting der Runden 1-4 die BASIS-Sims
    /// durch `s.get(node_kind_of(legale Aktionen))` (Zuordnung in
    /// [`node_kind_of`]); die Startsetzungs-Suche bekommt `s.main`. Runde 5
    /// bleibt unberuehrt ([`Self::r5_net_sims`] bzw. die Basis).
    ///
    /// Vorrang vor [`Self::round_net_sims`]: der Spec-Leser lehnt eine Spec mit
    /// BEIDEN Feldern ab; ein in Code gebauter Wert mit beiden nimmt dieses Feld.
    /// Spec-Feld je Seite (`node_kind_net_sims`, OPTIONAL, Objekt mit genau den
    /// fuenf Schluesseln `main`, `rotation`, `moon_order`, `stack_sub`,
    /// `slot_only`, je ganze Zahl 1..1000000). OHNE Env-Knopf, Begruendung wie
    /// bei `r5_net_sims`.
    pub node_kind_net_sims: Option<NodeKindSims>,
    /// Netz-Tiling Stufe S0 DIESER SEITE (`PREREG_entity_search_generations.md`
    /// par.4i). `false` = Bestand. `true`: in Runde 1-4 waehlt die Netzseite den
    /// Tiling-Abschluss per Netzwert ueber ALLE Abschluesse einschliesslich
    /// "aufhoeren mit uebrigen Chips" (`tiling_solver::enumerate_tiling_completions`,
    /// Wahl in `self_play::resolve_tiling_step_value_select`); die Bestands-Zweige
    /// von `best_first_step_exact_or_valued_envelope` entscheiden dann nicht
    /// mehr. Runde 5 bleibt Bestand. Wirkt nur auf Pfaden der vereinheitlichten
    /// Spielschleife mit Netz (`PlayerLoopConfig::tiling_value_select`), NICHT
    /// in `py.rs::ai_tiling_step` und im Referee. Spec-Feld je Seite
    /// (`tiling_value_select`, OPTIONAL, 0 oder 1 als Zahl). OHNE Env-Knopf,
    /// Begruendung wie bei `r5_net_sims`.
    pub tiling_value_select: bool,
    /// Gewicht der Strafleisten-Korrektur im Netz-Blattwert DIESER SEITE
    /// (`PREREG_entity_search_generations.md` par.4f Arm H2, par.4j
    /// "Rest-Margin und Krueckenabbau"). Formel unveraendert
    /// (`w * tanh(floor_shaping_delta)` bzw. die E2-Form mit
    /// [`floor_shaping_opp_bias`]); nur das `w` kommt jetzt je Seite.
    ///
    /// Spec-Feld je Seite (`floor_shaping_w`, OPTIONAL, endliche Zahl >= 0).
    /// Fehlt es, gilt der Env-Wert [`floor_shaping_weight`]
    /// (`MOSAIC_FLOOR_SHAPING_W`, Default [`FLOOR_SHAPING_WEIGHT`]) -- derselbe
    /// OnceLock-Wert, den der Blattwert vorher direkt las, also bitgleich.
    /// `MOSAIC_FLOOR_SHAPING_OPP_BIAS` bleibt prozessweit (kein Spec-Feld).
    pub floor_shaping_w: f64,
    /// Teilbaum-Wiederverwendung DIESER SEITE zwischen ihren Zuegen
    /// (`PREREG_tree_reuse.md` par.2, ENTWURF 2026-10-05, ungebaut). `false` =
    /// Bestand: jede Suche baut ihren Baum frisch, und dieser Wert wird von
    /// keinem Suchpfad gelesen. `true` wirkt NUR im Arena-Agenten
    /// (`self_play::NetArenaAgent`, Einstieg [`net_search_drafting_action_reuse`]);
    /// Self-Play-Erzeugung, Referee/GUI und die Record-Einstiege lesen das Feld
    /// nicht (par.5 Punkt 1 offen).
    ///
    /// Spec-Feld je Seite (`tree_reuse`, OPTIONAL, 0 oder 1 als Zahl; fehlt es,
    /// gilt der Env-Default `MOSAIC_TREE_REUSE`, [`read_tree_reuse_env`]) --
    /// dasselbe Muster wie [`Self::r5_net_solver`].
    pub tree_reuse: bool,
    /// Teilbaum-Wiederverwendung auch in Runde 5 (`PREREG_tree_reuse.md` par.2,
    /// par.5.4 ENTSCHIEDEN 2026-10-06, ENTWURF, ungebaut). Wirkt NUR bei
    /// `tree_reuse == true`: `true` (Default) = Runde 5 wird mitgenommen, `false`
    /// = Runde 5 sucht frisch und haelt keinen Baum (Ausschluss ueber
    /// `round5::applies` in [`net_search_drafting_action_reuse`]). Der
    /// Runde-5-Loeser (`r5_solver_takes_over`) bleibt in beiden Faellen
    /// ausgeschlossen.
    ///
    /// Spec-Feld je Seite (`tree_reuse_round5`, OPTIONAL, 0 oder 1 als Zahl;
    /// fehlt es, gilt der Env-Default `MOSAIC_TREE_REUSE_ROUND5`,
    /// [`read_tree_reuse_round5_env`], ohne Variable 1).
    pub tree_reuse_round5: bool,
    /// Heuristik-Variante DIESER SEITE (`hv1` oder `hv3`), aus dem
    /// Spec-Pflichtfeld `heuristik_variante`.
    ///
    /// Gelesen wird sie ausschliesslich auf den HEURISTIK-Pfaden des Referees
    /// (`referee.rs::choose_heuristic_drafting_action_json`/
    /// `choose_tiling_step_json`/`choose_start_placement_json`) -- die
    /// Netz-Suche hat keine Heuristik-Bewertung. Das ist der ganze Punkt der
    /// Kapselung: am 2026-08-26 hat ein vom Aufrufer vergessenes
    /// `--heuristik-variante` einen falschen Befund erzeugt; ein Artefakt, das
    /// sich selbst beschreibt, kann so nicht mehr falsch gespielt werden.
    ///
    /// Default (`from_env`, `search_config_off`) ist `Hv1` -- der Elo-Anker.
    pub heuristic_variant: crate::mcts::HeuristicVariant,

    // -- Stilmittel der Schwierigkeitsstufen (Schritt 1b) -----------------
    //
    // PREREG_difficulty_levels.md par.4.2 und par.12c Bauplan Weg A: eine
    // Stufe ist eine Spec-Datei, die GUI und Arena GLEICH lesen. Dafuer
    // muessen die Stilmittel Felder der Spec werden statt Parameter des
    // Suchaufrufs und Env-Knoepfe der Self-Play-Schleife.
    //
    // ALLE sechs sind OPTIONAL mit bestandserhaltendem Default -- dieselbe
    // Begruendung wie bei `dead_cell_w`/`round_est_c` weiter oben: die
    // eingefrorenen Artefakt-Specs und die lebenden `models/*.spec.json`
    // tragen sie nicht, und mit dem Default beschreibt eine Spec ohne sie
    // bitgenau das Verhalten, das sie schon immer beschrieben hat.
    //
    // NOCH NICHT VERDRAHTET (Schritt 1c): die Felder werden gelesen, aber von
    // den Suchaufrufen noch nicht benutzt -- `root_noise` und `sims` sind dort
    // weiter Parameter, Temperatur und Weg C leben weiter in der
    // Self-Play-Schleife. Schritt 1b ist bewusst davon getrennt, weil er fuer
    // sich bestandserhaltend ist: die Netz-Paritaets-Fixture darf sich danach
    // NICHT aendern.
    /// Simulationszahl DIESER Stufe. `None` = nicht gesetzt, der Aufrufer
    /// entscheidet wie bisher. Bewusst `Option` statt einer 0 als Sentinel:
    /// null Simulationen ist kein sinnvoller Wert, und ein Sentinel verdeckte
    /// den Unterschied zwischen "nicht gesetzt" und "gesetzt".
    pub sims: Option<u32>,
    /// Wurzelrauschen DIESER Stufe. `None` = nicht gesetzt, der Aufrufer
    /// entscheidet (die GUI ruft heute `false`).
    pub root_noise: Option<bool>,
    /// Temperatur-MODUS der Zugwahl, kein Faktor: 0 = rohe Besuchszahlen
    /// (bitidentisch), 1 = Staffel wie im Heuristik-Pfad, 2 = glatte Form.
    /// Env-Default ueber [`action_temp_mode`]. Achtung: "argmax" ist NICHT
    /// der Wert 0 dieses Feldes, sondern das Feld darunter -- die beiden
    /// Regler sitzen an verschiedenen Stellen (par.12c).
    pub action_temp: u8,
    /// Ab diesem Halbzug argmax statt Besuchs-Sampling; 0 = aus.
    /// Env-Default ueber [`tau_argmax_from_move`].
    pub tau_argmax_from_move: u32,
    /// Weg C: Wahrscheinlichkeit je Partie, dass GENAU EIN Drafting-Zug von
    /// der Suche abweicht; 0.0 = aus, dann wird keine einzige Zusatz-
    /// Zufallszahl gezogen. Env-Default ueber `self_play::deviate_prob`.
    pub deviate_prob: f64,
    /// Weg C: wie viele legale Aktionen an der Abweichungsstelle gezogen
    /// werden. Default 6, nicht 0 -- wirkt nur bei `deviate_prob > 0`.
    /// Env-Default ueber `self_play::deviate_candidates`.
    pub deviate_candidates: u32,

    // -- Klasse S des asymmetrischen Self-Plays (Stoerer) -----------------
    //
    // `PREREG_asymmetric_selfplay.md` par.3/par.3a (FS1-FS4), Bauplan
    // `evaluations/asymmetric_selfplay_build_plan.md` 6.2. Alle drei Felder
    // `None` = Bestand: der Blattwert mischt wie bisher mit den
    // PROZESSWEITEN Werten `points_utility_w()`/`aggr_lambda()` fuer den am
    // Blatt Ziehenden, Zeile fuer Zeile. Gesetzt werden sie NUR von der
    // Self-Play-Erzeugung fuer die Suche der Stoerer-Seite
    // (`self_play::play_net_self_play_game_with_dice`); kein Spec-Feld, kein
    // eigener Env-Knopf (die Erzeugungsknoepfe heissen `MOSAIC_AGGR_SIDE*`).
    /// Mischgewicht `w` des Stoerers. Wirkt nur zusammen mit
    /// [`Self::aggr_player`]; `None` heisst dort `0` (kein Blend).
    pub aggr_w: Option<f64>,
    /// Gegnerpunkte-Abzug `lambda` des Stoerers (wirkt nur bei `w > 0`,
    /// FS2). `None` heisst bei gesetztem [`Self::aggr_player`] `0`.
    pub aggr_lambda: Option<f64>,
    /// Spielerindex des Stoerers. `Some(s)` schaltet den Seiten-Blend ein
    /// (FS1): NUR der Blattwert aus Sicht von `s` wird gemischt,
    /// `(1-w)*wr_s + w*clamp(pts_s - lambda*opp_s, -1, 1)` (auf [0,1]
    /// skaliert, [`opp_aware_points_utility`]), der des Gegners bleibt der
    /// reine Siegwert; der prozessweite Blend ist dann fuer DIESE Suche aus.
    /// Ein fester Index statt "Wurzelspieler der Suche", weil die
    /// Mondstapel-Nachsuche ihre Wurzel beim Gegner hat
    /// ([`moon_order_post_search`]) und trotzdem fuer den Stoerer sucht.
    pub aggr_player: Option<usize>,
    /// Klasse S, Konstruktion B (`PREREG_asymmetric_selfplay.md` par.5c):
    /// Budget `eps` an eigenem Siegwert, das der Stoerer fuers Stoeren opfern
    /// darf. `Some(eps)` ZUSAMMEN mit [`Self::aggr_player`] = Modus B
    /// ("lexikografischer Stoerer an der Wurzel"): am Blatt wird NICHT gemischt
    /// (die Erzeugung setzt `aggr_w = Some(0.0)`), zusaetzlich fuehrt jeder
    /// Knoten den Gegnerpunkte-Akkumulator (`Node::aggr_opp_pts_*`), und die
    /// Zugwahl waehlt unter den Halving-Ueberlebenden mit `Q_own >= Q_best - eps`
    /// den Zug mit den wenigsten prognostizierten Gegnerpunkten
    /// ([`RootOwnStats::disruptor_pick`]). `None` = Bestand. Gesetzt NUR von
    /// der Self-Play-Erzeugung (`self_play::aggr_search_config`).
    pub aggr_eps: Option<f64>,
    /// Klasse W, Zufallsknoten im Baum (`PREREG_asymmetric_selfplay.md`
    /// par.3b): Spielerindex der Wuerfel-Seite dieser Partie. `Some(d)`: an
    /// JEDEM Knoten (auch der Wurzel), an dem `d` zieht und
    /// `self_play::dome_dice_open_state` gilt, fallen alle Plattenaktionen zu
    /// EINER Kante "Platte legen" zusammen ([`build_untried_actions_dice`]),
    /// darunter ein Zufallsknoten, der je Besuch neu wuerfelt
    /// ([`dice_chance_step`]). `None` = Bestand, Zeile fuer Zeile. Gesetzt NUR
    /// von der Self-Play-Erzeugung (`self_play::side_search_configs`) fuer
    /// ALLE Suchen einer W-Partie; kein Spec-Feld, kein eigener Env-Knopf (der
    /// Erzeugungsknopf heisst `MOSAIC_DOME_DICE`).
    pub dome_dice_side: Option<usize>,
    /// Klasse W, Eroeffnungs-Wuerfel (`PREREG_asymmetric_selfplay.md` par.5d):
    /// letzte Runde der Wuerfelphase. Die Zusammenfassung zur Plattenkante gilt
    /// nur an Knoten mit `round_number <= Grenze` (Regel
    /// `self_play::in_dome_dice_phase`, ueber `dome_dice_open_state`); danach
    /// zieht die W-Seite auch im Baum normal. `None` = keine Grenze (Bestand,
    /// alle Plattenrunden). Gesetzt NUR von der Erzeugung
    /// (`self_play::side_search_configs`, Knopf `MOSAIC_DOME_DICE_LAST_ROUND`),
    /// zusammen mit [`Self::dome_dice_side`]; kein Spec-Feld.
    pub dome_dice_last_round: Option<u32>,
}

/// Wie der Blattwert einer Suche gemischt wird (Klasse S, FS1). Aus der
/// `SearchConfig` abgeleitet, damit `node_from_net_outputs` und der
/// Sammel-Faden-Waechter dieselbe Entscheidung lesen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum LeafBlend {
    /// Bestand: prozessweites `w`/`lambda` fuer den am Blatt Ziehenden.
    ProcessWide,
    /// Seiten-Blend: nur die Perspektive `player` wird mit `w`/`lambda`
    /// gemischt, die andere bleibt unvermischt.
    Aggressor { player: usize, w: f64, lambda: f64 },
}

impl SearchConfig {
    /// Klasse S: welcher Blattwert-Blend gilt fuer diese Suche? `None` in
    /// [`Self::aggr_player`] (Bestand) -> [`LeafBlend::ProcessWide`].
    pub(crate) fn leaf_blend(&self) -> LeafBlend {
        match self.aggr_player {
            None => LeafBlend::ProcessWide,
            Some(player) => LeafBlend::Aggressor {
                player,
                w: self.aggr_w.unwrap_or(0.0),
                lambda: self.aggr_lambda.unwrap_or(0.0),
            },
        }
    }

    /// Das `w`, mit dem DIESE Suche am Blatt tatsaechlich mischt -- der Wert,
    /// den der Sammel-Faden-Waechter ([`try_batched_pair_ex`], Review #11)
    /// pruefen muss. Bestand: der prozessweite Wert.
    pub(crate) fn effective_blend_w(&self) -> f64 {
        match self.leaf_blend() {
            LeafBlend::ProcessWide => points_utility_w(),
            LeafBlend::Aggressor { w, .. } => w,
        }
    }

    /// FS4 (`PREREG_asymmetric_selfplay.md` par.3a): Kopie OHNE den
    /// Stoerer-Blend -- fuer die Startsetzung per Suche, die dieselbe
    /// `SearchConfig` bekommt, aber unvermischt bleiben soll. Bei Bestand
    /// (`aggr_player == None`) eine Identitaet.
    pub(crate) fn without_aggr(&self) -> SearchConfig {
        SearchConfig { aggr_w: None, aggr_lambda: None, aggr_player: None, aggr_eps: None, ..*self }
    }

    /// Klasse S, Modus B (par.5c): `Some((Stoerer, eps))` genau dann, wenn
    /// [`Self::aggr_player`] UND [`Self::aggr_eps`] gesetzt sind; sonst `None`
    /// (Bestand oder Blend-Modus), dann rechnet niemand Gegnerpunkte.
    pub(crate) fn disruptor_eps(&self) -> Option<(usize, f64)> {
        Some((self.aggr_player?, self.aggr_eps?))
    }
    /// Liest den heutigen Env-Knopf `MOSAIC_IMPLICIT_MINIMAX_A` (dieselbe
    /// Parse-Regel wie der fruehere OnceLock-Getter: `read_f64_env`,
    /// Default `0.0`).
    ///
    /// WICHTIG -- Unterschied zum fruaheren `implicit_minimax_alpha()`-
    /// Getter: dessen OnceLock-Cache war VERHALTENSTEIL, nicht nur
    /// Performance-Optimierung -- einmal initialisiert, blieb der Wert fuer
    /// den Rest des PROZESSES fix, selbst wenn zwei Seiten (Netz-vs-Netz)
    /// unterschiedliche Werte haben sollten -- genau das war Anlass 2 in
    /// PREREG_agent_encapsulation.md par.1 (Knopf nicht Netz-gegen-Netz
    /// messbar). `from_env()` cacht dagegen NICHTS und liest bei JEDEM
    /// Aufruf frisch aus der Umgebung. Das ist unproblematisch, weil diese
    /// Funktion je Partie-Einstieg (Agent-Konstruktion) GENAU EINMAL
    /// aufgerufen wird, nicht pro Suchknoten -- ein `Default`-Trait-Impl,
    /// das intern `from_env()` aufriefe, waere dagegen FALSCH: es wuerde den
    /// Eindruck erwecken, `SearchConfig::default()` sei ein reiner,
    /// env-unabhaengiger Wert.
    pub fn from_env() -> Self {
        Self {
            implicit_minimax_alpha: read_f64_env("MOSAIC_IMPLICIT_MINIMAX_A", 0.0),
            long_row_init_shaping_w: read_f64_env("MOSAIC_LONG_ROW_INIT_W", 0.0),
            score_utility_c: read_f64_env("MOSAIC_SCORE_UTILITY_C", 0.0),
            // A3: nicht-positive/nicht-endliche Werte -> Default plus einmalige
            // Warnung (siehe `sanitized_score_utility_b`).
            score_utility_b: sanitized_score_utility_b(read_f64_env(
                "MOSAIC_SCORE_UTILITY_B",
                SCORE_UTILITY_B_DEFAULT,
            )),
            score_utility_root_margin: None,
            envelope_search_c: read_f64_env("MOSAIC_ENVELOPE_SEARCH_C", 0.0),
            envelope_tiling_w: read_f64_env("MOSAIC_ENVELOPE_TILING_W", 0.0),
            envelope_profile: read_envelope_profile_env(),
            envelope_tiling_value_w: read_f64_env("MOSAIC_ENVELOPE_TILING_VALUE_W", 0.0),
            envelope_projection_mode: crate::envelope::projection_mode(),
            envelope_flush_w: crate::envelope::flush_weight(),
            envelope_hull_form: crate::envelope::hull_form(),
            special_row6_w: crate::envelope::special_row6_weight(),
            dead_cell_w: crate::envelope::dead_cell_weight(),
            out_wild_w: crate::envelope::out_wild_weight(),
            round_est_c: read_f64_env("MOSAIC_ROUND_EST_C", 0.0),
            round_est_b_profile: read_round_est_b_profile_env(),
            special_unlock_w: read_f64_env("MOSAIC_SPECIAL_UNLOCK_W", 0.0),
            special_unlock_beta: read_special_unlock_beta_env(),
            return_order_mode: read_return_order_mode_env(),
            start_by_search: read_start_by_search_env(),
            moon_order_variants: read_moon_order_variants_env(),
            moon_order_search_sims: read_moon_order_search_sims_env(),
            moon_order_search_scale: read_moon_order_search_scale_env(),
            tau_tiebreak_q: read_tau_tiebreak_q_env(),
            round_transition_leaf: read_round_transition_leaf_env(),
            // Kein Env-Knopf und kein Spec-Feld: der Kontext entsteht erst an
            // der Wurzel einer Suche (`with_round_transition_leaf_context`).
            round_transition_leaf_ctx: None,
            net_tiling_tiebreak: read_net_tiling_tiebreak_env(),
            single_pass_other_val: single_pass_other_val_env(),
            r5_net_solver: crate::round5::net_solver_enabled(),
            r5_solver_iterative: crate::round5::solver_iterative_env(),
            r5_solver_node_budget: crate::round5::node_budget(),
            // KEIN Env-Knopf (par.5b): nur ueber das Spec-Feld, sonst Bestand.
            r5_net_sims: None,
            // KEIN Env-Knopf (par.4d): nur ueber das Spec-Feld, sonst Bestand.
            round_net_sims: None,
            // KEIN Env-Knopf (par.4d Arm R2): nur ueber das Spec-Feld.
            node_kind_net_sims: None,
            // KEIN Env-Knopf (par.4i S0): nur ueber das Spec-Feld.
            tiling_value_select: false,
            // par.4f Arm H2: Env-Wert wie bisher im Blattwert gelesen.
            floor_shaping_w: floor_shaping_weight(),
            tree_reuse: read_tree_reuse_env(),
            tree_reuse_round5: read_tree_reuse_round5_env(),
            // KEIN Env-Knopf: die Variante kommt aus der Spec oder gar nicht.
            // Ein prozessweiter Schalter waere fuer eine Partie hv1 GEGEN hv3
            // unbrauchbar -- er gaelte fuer beide Seiten oder fuer keine.
            heuristic_variant: crate::mcts::HeuristicVariant::Hv1,
            // Stilmittel (Schritt 1b): `sims` und `root_noise` haben keinen
            // Env-Knopf -- sie sind heute Parameter des Suchaufrufs und bleiben
            // hier `None`, so wie `heuristic_variant` hart auf `Hv1` steht. Die
            // vier anderen erben ihren heutigen Env-Default ueber die
            // bestehenden Getter, damit `from_env` weiter genau das
            // beschreibt, was der Prozess ohne Spec tut.
            sims: None,
            root_noise: None,
            action_temp: action_temp_mode(),
            tau_argmax_from_move: tau_argmax_from_move().unwrap_or(0) as u32,
            deviate_prob: crate::self_play::deviate_prob(),
            deviate_candidates: crate::self_play::deviate_candidates() as u32,
            // Klasse S: kein Env-Default hier -- nur die Erzeugung setzt die
            // Felder fuer die Stoerer-Seite (`self_play`), sonst Bestand.
            aggr_w: None,
            aggr_lambda: None,
            aggr_player: None,
            aggr_eps: None,

            // Klasse W (par.3b): ebenso nur von der Erzeugung gesetzt.
            dome_dice_side: None,
            dome_dice_last_round: None,
        }
    }

    /// Laedt eine Spec-Datei (`models/<name>.spec.json`,
    /// PREREG_agent_encapsulation.md par.6a Entscheid 2). Schema Welle 1:
    /// `{"implicit_minimax_alpha": <Zahl>}` -- GENAU dieses eine Feld, PFLICHT
    /// (kein Default-Fallback auf die Umgebung: eine Spec-Datei soll das
    /// Suchverhalten VOLLSTAENDIG und reproduzierbar festlegen). Unbekannte
    /// Felder sind ein HARTER FEHLER (kein stilles Ignorieren -- sonst
    /// maskiert ein Tippfehler eine ganze Messung).
    pub fn from_spec_file(path: &str) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("Spec-Datei {path} nicht lesbar: {e}"))?;
        let value: Value = serde_json::from_str(&text)
            .map_err(|e| format!("Spec-Datei {path}: ungueltiges JSON: {e}"))?;
        let obj = value
            .as_object()
            .ok_or_else(|| format!("Spec-Datei {path}: JSON-Wurzel muss ein Objekt sein"))?;
        const KNOWN_FIELDS: &[&str] = &[
            "implicit_minimax_alpha",
            "long_row_init_shaping_w",
            "score_utility_c",
            "score_utility_b",
            "envelope_search_c",
            "envelope_tiling_w",
            "envelope_profile",
            "envelope_tiling_value_w",
            "envelope_projection_mode",
            "envelope_flush_w",
            "envelope_hull_form",
            "special_row6_w",
            "dead_cell_w",
            "out_wild_w",
            "round_est_c",
            "round_est_b_profile",
            "special_unlock_w",
            "special_unlock_beta",
            "return_order_mode",
            "start_by_search",
            "moon_order_variants",
            "moon_order_search_sims",
            "moon_order_search_scale",
            // PREREG_asymmetric_selfplay.md par.5e1: Stichentscheid der tau-Zugwahl.
            "tau_tiebreak_q",
            "round_transition_leaf",
            "net_tiling_tiebreak",
            "single_pass_other_val",
            "r5_net_solver",
            "r5_solver_iterative",
            "r5_solver_node_budget",
            // PREREG_r5_net_vs_solver.md par.5b: Netz-Sims nur in Runde 5.
            "r5_net_sims",
            // PREREG_entity_search_generations.md par.4d: Netz-Sims je Runde 1-4.
            "round_net_sims",
            // PREREG_entity_search_generations.md par.4d Arm R2: Netz-Sims je Knotenart.
            "node_kind_net_sims",
            // PREREG_entity_search_generations.md par.4i S0: Tiling-Abschluss per Netzwert.
            "tiling_value_select",
            // PREREG_entity_search_generations.md par.4f Arm H2: Strafleisten-Gewicht je Seite.
            "floor_shaping_w",
            // PREREG_tree_reuse.md par.2: Teilbaum-Wiederverwendung je Seite.
            "tree_reuse",
            // PREREG_tree_reuse.md par.2/par.5.4: Runde 5 im Reuse mitnehmen (Default an).
            "tree_reuse_round5",
            "heuristik_variante",
            // Stilmittel der Stufen (Schritt 1b, par.4.2).
            "sims",
            "root_noise",
            "action_temp",
            "tau_argmax_from_move",
            "deviate_prob",
            "deviate_candidates",
        ];
        for key in obj.keys() {
            if !KNOWN_FIELDS.contains(&key.as_str()) {
                return Err(format!(
                    "Spec-Datei {path}: unbekanntes Feld '{key}' (bekannt: {KNOWN_FIELDS:?})"
                ));
            }
        }
        let get_required = |name: &str| -> Result<f64, String> {
            obj.get(name)
                .ok_or_else(|| format!("Spec-Datei {path}: Feld '{name}' fehlt"))?
                .as_f64()
                .ok_or_else(|| format!("Spec-Datei {path}: '{name}' ist keine Zahl"))
        };
        // Beide Felder PFLICHT (Welle-1-Regel beibehalten: eine Spec-Datei legt
        // das Suchverhalten VOLLSTAENDIG fest, kein stiller Default). Folge und
        // bewusst so gewollt: eine Spec aus der Welle-1-Aera (nur
        // `implicit_minimax_alpha`) wird von DIESEM Wheel hart abgelehnt. Das
        // ist die richtige Fehlermeldung -- ein eingefrorenes Artefakt gehoert
        // auf seinem EIGENEN, mitgelieferten Wheel gefahren
        // (`models/frozen_champions/<name>/mosaic_rust_*.whl`), nicht auf einem
        // neueren; ein stiller Default wuerde genau diesen Fehler maskieren und
        // die "beweisbar identisch"-Zusage aushebeln.
        let implicit_minimax_alpha = get_required("implicit_minimax_alpha")?;
        let long_row_init_shaping_w = get_required("long_row_init_shaping_w")?;
        // K1 (PREREG_saturating_score_utility.md par.14): dieselbe Pflicht-
        // Regel. Eine Spec aus der Zeit vor K1 wird damit abgelehnt -- das
        // ist gewollt (siehe oben: eingefrorene Artefakte laufen auf ihrem
        // mitgelieferten Wheel); die lebenden `models/*.spec.json` tragen die
        // beiden Felder seit dem K1-Bau.
        let score_utility_c = get_required("score_utility_c")?;
        let score_utility_b = get_required("score_utility_b")?;
        // A3 (PREREG_code_cleanup_closeout.md par.3 Punkt 3): Bereichspruefung
        // wie bei `envelope_flush_w`/`special_row6_w` darunter. `b` ist der
        // Nenner in `atan((x - x0) / b)`: 0 macht den Term zur
        // Vorzeichenfunktion (NaN bei x == x0), negativ dreht sein Vorzeichen.
        // `!(x > 0.0)` faengt auch NaN.
        if !(score_utility_b > 0.0) {
            return Err(format!(
                "Spec-Datei {path}: 'score_utility_b' muss > 0 sein, ist {score_utility_b}"
            ));
        }
        // K3 (PREREG_geometric_envelope.md par.8): dieselbe Pflicht-Regel;
        // das Profil als Feld mit GENAU fuenf Zahlen (Runde 1..5).
        let envelope_search_c = get_required("envelope_search_c")?;
        let envelope_tiling_w = get_required("envelope_tiling_w")?;
        let envelope_tiling_value_w = get_required("envelope_tiling_value_w")?;
        let envelope_projection_mode = {
            let v = get_required("envelope_projection_mode")?;
            let max = f64::from(crate::envelope::PROJECTION_MODE_MAX);
            if v.fract() != 0.0 || !(0.0..=max).contains(&v) {
                return Err(format!(
                    "Spec-Datei {path}: 'envelope_projection_mode' muss eine ganze Zahl 0..{max} sein \
                     (0 Raster, 1 K3-P, 2 K3-R, 3 K3-O, 4 K3-P2), ist {v}"
                ));
            }
            v as u8
        };
        // K3-F (par.8.14): dieselbe Pflicht-Regel wie die Felder darueber. Die
        // lebenden models/*.spec.json tragen das Feld seit dem K3-F-Bau; aeltere
        // Wheels lehnen es als unbekanntes Feld ab (gewollt, siehe oben).
        let envelope_flush_w = get_required("envelope_flush_w")?;
        if !(envelope_flush_w >= 0.0) {
            return Err(format!(
                "Spec-Datei {path}: 'envelope_flush_w' muss >= 0 sein, ist {envelope_flush_w}"
            ));
        }
        // K3 par.8.15 Teil B (Huellenform): dieselbe Pflicht-Regel; gueltig sind
        // 1 (Dreieck, Bestand) und 2 (plus zweite Zelle der Zeile 6).
        let envelope_hull_form = {
            let v = get_required("envelope_hull_form")?;
            let max = f64::from(crate::envelope::HULL_FORM_MAX);
            if v.fract() != 0.0 || !(1.0..=max).contains(&v) {
                return Err(format!(
                    "Spec-Datei {path}: 'envelope_hull_form' muss eine ganze Zahl 1..{max} sein \
                     (1 Dreieck, 2 Dreieck plus zweite Zelle der Zeile 6), ist {v}"
                ));
            }
            v as u8
        };
        // K5 (PREREG_special_tile_yield.md par.9): dieselbe Pflicht-Regel wie
        // die Felder darueber; negatives Gewicht waere sinnlos (die Regel
        // wuerde das Spezialfeld dann meiden).
        let special_row6_w = get_required("special_row6_w")?;
        if !(special_row6_w >= 0.0) {
            return Err(format!(
                "Spec-Datei {path}: 'special_row6_w' muss >= 0 sein, ist {special_row6_w}"
            ));
        }
        // K3-D und Jokerfeld-Regel (PREREG_geometric_envelope.md par.12c):
        // die beiden EINZIGEN Spec-Felder mit Default -- sie sind OPTIONAL,
        // wo alle Felder darueber PFLICHT sind. Der Grund ist nicht Bequem-
        // lichkeit, sondern die Richtung der Vertragsbindung: die Pflicht
        // sichert, dass eine Spec das Suchverhalten vollstaendig festlegt;
        // ein fehlendes Pflichtfeld ist deshalb ein harter Fehler, weil man
        // dem alten Artefakt sonst still ein neues Verhalten unterschoebe.
        // Genau das kann hier NICHT passieren: der Default ist 0, und bei 0
        // wird der Zweig in `envelope::search_shift_state` gar nicht
        // betreten -- die Spec ohne diese Felder beschreibt bitgenau das
        // Verhalten, das sie schon immer beschrieben hat. Die Alternative
        // (Pflicht) haette die eingefrorenen Artefakte
        // (`models/frozen_champions/*/spec.json`,
        // `models/frozen_heuristics/*/spec.json`) und die lebenden
        // `models/*.spec.json` auf DIESEM Wheel unlesbar gemacht, obwohl sie
        // inhaltlich vollstaendig sind. Wird einer der beiden Knoepfe je
        // Rezeptbestandteil, wandert er per `tools/spec_add_field.py` in die
        // lebenden Specs und kann dann auf Pflicht hochgestuft werden.
        let get_optional_non_negative = |name: &str, default: f64| -> Result<f64, String> {
            let Some(v) = obj.get(name) else { return Ok(default) };
            let v = v
                .as_f64()
                .ok_or_else(|| format!("Spec-Datei {path}: '{name}' ist keine Zahl"))?;
            if !(v >= 0.0) {
                return Err(format!("Spec-Datei {path}: '{name}' muss >= 0 sein, ist {v}"));
            }
            Ok(v)
        };
        let dead_cell_w = get_optional_non_negative("dead_cell_w", 0.0)?;
        let out_wild_w = get_optional_non_negative("out_wild_w", 0.0)?;
        // K4 (PREREG_round_estimate_leaf_term.md par.3/par.6a): dieselbe
        // OPTIONAL-Begruendung wie bei den beiden Zell-Knoepfen darueber, Wort
        // fuer Wort uebertragbar -- die eingefrorenen Artefakt-Specs
        // (`models/frozen_champions/*/spec.json`,
        // `models/frozen_heuristics/*/spec.json`) und die lebenden
        // `models/*.spec.json` tragen die Felder nicht, und bei
        // `round_est_c == 0` wird der Blatt-Zweig gar nicht betreten: die Spec
        // ohne sie beschreibt bitgenau das Verhalten, das sie schon immer
        // beschrieben hat. Wird der Knopf Rezeptbestandteil, wandert er per
        // `tools/spec_add_field.py` in die lebenden Specs und kann dann auf
        // Pflicht hochgestuft werden.
        let round_est_c = get_optional_non_negative("round_est_c", 0.0)?;
        let round_est_b_profile = match obj.get("round_est_b_profile") {
            None => ROUND_EST_B_PROFILE_DEFAULT,
            Some(v) => {
                let arr = v.as_array().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'round_est_b_profile' ist kein Feld")
                })?;
                if arr.len() != 4 {
                    return Err(format!(
                        "Spec-Datei {path}: 'round_est_b_profile' braucht genau 4 Zahlen \
                         (Runde 1..4), hat {}",
                        arr.len()
                    ));
                }
                let mut out = ROUND_EST_B_PROFILE_DEFAULT;
                for (i, item) in arr.iter().enumerate() {
                    let x = item.as_f64().ok_or_else(|| {
                        format!("Spec-Datei {path}: 'round_est_b_profile'[{i}] ist keine Zahl")
                    })?;
                    // Nenner: dieselbe Bereichspruefung wie bei
                    // `score_utility_b`; `!(x > 0.0)` faengt auch NaN.
                    if !(x > 0.0) {
                        return Err(format!(
                            "Spec-Datei {path}: 'round_est_b_profile'[{i}] muss > 0 sein, ist {x}"
                        ));
                    }
                    out[i] = x;
                }
                out
            }
        };
        // K6 (PREREG_special_tile_yield.md par.13.1): dieselbe
        // OPTIONAL-Begruendung wie bei K4 darueber, Wort fuer Wort
        // uebertragbar -- bei `special_unlock_w == 0` wird der Blatt-Zweig gar
        // nicht betreten, eine Spec ohne die Felder beschreibt also bitgenau
        // das Verhalten, das sie schon immer beschrieben hat. Der Helfer
        // weist negative UND nicht-numerische Werte ab; `beta` faellt ohne
        // Feld auf SPECIAL_UNLOCK_BETA_DEFAULT, `w` auf 0.
        let special_unlock_w = get_optional_non_negative("special_unlock_w", 0.0)?;
        let special_unlock_beta =
            get_optional_non_negative("special_unlock_beta", SPECIAL_UNLOCK_BETA_DEFAULT)?;
        // `PREREG_dome_return_order.md` par.4: dieselbe OPTIONAL-Begruendung
        // wie bei den Feldern darueber. Die eingefrorenen Artefakt-Specs
        // (`models/frozen_champions/*/spec.json`,
        // `models/frozen_heuristics/*/spec.json`) und die lebenden
        // `models/*.spec.json` tragen das Feld nicht, und bei
        // `return_order_mode == 0` ist die Rueckgabe die Ziehreihenfolge --
        // genau das Verhalten, das diese Specs schon immer beschrieben haben
        // (kein zusaetzlicher Netzaufruf, keine zusaetzliche Zufallszahl).
        // Wird der Knopf Rezeptbestandteil, wandert er per
        // `tools/spec_add_field.py` in die lebenden Specs und kann dann auf
        // Pflicht hochgestuft werden.
        let return_order_mode = match obj.get("return_order_mode") {
            None => 0u8,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'return_order_mode' ist keine Zahl")
                })?;
                let max = f64::from(RETURN_ORDER_MODE_MAX);
                if x.fract() != 0.0 || !(0.0..=max).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'return_order_mode' muss eine ganze Zahl 0..{max} sein \
                         (0 Ziehreihenfolge, 1 netzbewertet, 2 Heuristik), ist {x}"
                    ));
                }
                x as u8
            }
        };
        // `PREREG_start_dome_choice.md` par.9c: dieselbe OPTIONAL-Begruendung
        // wie bei `return_order_mode` darueber, Wort fuer Wort uebertragbar.
        // Die eingefrorenen Artefakt-Specs (`models/frozen_champions/*/
        // spec.json`, `models/frozen_heuristics/*/spec.json`) und die lebenden
        // `models/*.spec.json` tragen das Feld nicht, und bei
        // `start_by_search == 0` wird die Startsetzung wie seit jeher von
        // `self_play::choose_start_placement` gelegt -- kein Netzaufruf, keine
        // zusaetzliche Zufallszahl, genau das Verhalten, das diese Specs schon
        // immer beschrieben haben. MUSS deshalb auch nach par.9c weiter laden.
        let start_by_search = match obj.get("start_by_search") {
            None => 0u8,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'start_by_search' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=1.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'start_by_search' muss 0 oder 1 sein \
                         (0 Handregel, 1 Suche), ist {x}"
                    ));
                }
                x as u8
            }
        };
        // `PREREG_moon_stack_order.md` par.4: OPTIONAL, aber mit Default 1
        // statt 0 -- anders als bei den Knoepfen darueber ist hier der
        // BESTAND der eingeschaltete Zustand (der Fan-out laeuft seit
        // 2026-07-01 ohne Knopf). Ein fehlendes Feld muss deshalb `1`
        // ergeben, sonst wuerde jede eingefrorene Spec still auf ein anderes
        // Suchverhalten umschalten und jede Elo-Kante gegen ein Artefakt
        // waere tot.
        let moon_order_variants = match obj.get("moon_order_variants") {
            None => MOON_ORDER_VARIANTS_DEFAULT,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'moon_order_variants' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=(MOON_ORDER_VARIANTS_MAX as f64)).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'moon_order_variants' muss 0, 1 oder 2 sein \
                         (0 kanonisch, 1 Fan-out, 2 Nachsuche), ist {x}"
                    ));
                }
                x as u8
            }
        };
        // `PREREG_moon_stack_order.md` par.9: das Budget der Nachsuche JE
        // VARIANTE. OPTIONAL mit Default [`MOON_ORDER_SEARCH_SIMS_DEFAULT`] --
        // eine Spec ohne das Feld beschreibt weiter GENAU dasselbe Verhalten
        // wie vorher, weil der Wert nur bei `moon_order_variants == 2`
        // ueberhaupt gelesen wird und dieser Wert bis heute in keiner Spec
        // steht.
        let moon_order_search_sims = match obj.get("moon_order_search_sims") {
            None => MOON_ORDER_SEARCH_SIMS_DEFAULT,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'moon_order_search_sims' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=100_000.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'moon_order_search_sims' muss eine ganze Zahl \
                         zwischen 0 und 100000 sein (0 = Nachsuche aus), ist {x}"
                    ));
                }
                x as u32
            }
        };
        // par.11 Weg C3: OPTIONAL mit Default 0, damit jede eingefrorene Spec
        // weiter laedt UND weiter dasselbe tut.
        let moon_order_search_scale = match obj.get("moon_order_search_scale") {
            None => MOON_ORDER_SEARCH_SCALE_DEFAULT,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'moon_order_search_scale' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=1.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'moon_order_search_scale' muss 0 oder 1 sein, ist {x}"
                    ));
                }
                x as u32
            }
        };
        // par.5e1 (`PREREG_asymmetric_selfplay.md`): OPTIONAL. Fehlt das Feld, gilt
        // der ENV-DEFAULT (`MOSAIC_TAU_TIEBREAK_Q`, Muster `r5_net_solver` unten),
        // nicht eine feste Konstante: die Sonden-Klassen `policy-tb1/-tb2` setzen
        // den Modus ueber den Erzeugungs-Worker, waehrend die Spec der Erzeugung
        // fest bleibt -- eine Konstante liesse ihn dort still verpuffen, und die
        // `engine_config` (Env-Wert) behauptete einen Modus, der nie spielte. Bei
        // ungesetzter Variable ist das der Bestand 0, jede eingefrorene Spec tut
        // also weiter dasselbe. Ein Wert ausser 0/1/2 ist hier ein HARTER Fehler
        // (Spec-Disziplin wie bei `moon_order_search_scale`); die Warnung mit
        // Rueckfall gilt nur fuer die Umgebung (`read_tau_tiebreak_q_env`).
        let tau_tiebreak_q = match obj.get("tau_tiebreak_q") {
            None => read_tau_tiebreak_q_env(),
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'tau_tiebreak_q' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=f64::from(TAU_TIEBREAK_Q_SURVIVORS)).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'tau_tiebreak_q' muss 0, 1 oder 2 sein, ist {x}"
                    ));
                }
                x as u8
            }
        };
        // Variante B (`PREREG_round_transition_search_sampling.md` par.9):
        // OPTIONAL mit Default 0, damit jede eingefrorene Spec weiter laedt UND
        // weiter bitgenau dasselbe beschreibt, was sie schon immer beschrieben
        // hat (gleiche Begruendung wie bei `moon_order_search_scale` darueber).
        let round_transition_leaf = match obj.get("round_transition_leaf") {
            None => ROUND_TRANSITION_LEAF_DEFAULT,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'round_transition_leaf' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=1.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'round_transition_leaf' muss 0 oder 1 sein, ist {x}"
                    ));
                }
                x as u32
            }
        };
        // Netz-Stichentscheid im Tiling (par.16.10): OPTIONAL, aber mit dem
        // Default [`crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT`] = 1 --
        // hier ist der BESTAND der eingeschaltete Zustand, eine Spec ohne das
        // Feld beschreibt also weiter bitgenau das, was sie schon immer
        // beschrieben hat (gleiche Begruendung wie bei `moon_order_variants`,
        // dessen Bestand ebenfalls "an" ist).
        let net_tiling_tiebreak = match obj.get("net_tiling_tiebreak") {
            None => crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'net_tiling_tiebreak' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=1.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'net_tiling_tiebreak' muss 0 oder 1 sein, ist {x}"
                    ));
                }
                x as u32
            }
        };
        // E1 (`PREREG_evaluator_pretests.md` par.5a) und der Runde-5-Schalter
        // (`PREREG_r5_net_vs_solver.md` par.2): OPTIONAL, 0 oder 1 als ZAHL wie
        // die Nachbarn (`start_by_search`, `net_tiling_tiebreak`). Fehlt das
        // Feld, gilt der ENV-DEFAULT (Muster der Stilmittel unten), nicht eine
        // feste Konstante: der Runde-5-Knopf wirkte bis heute prozessweit auch
        // auf Seiten MIT Spec, und genau das bleibt fuer jede Spec ohne das Feld
        // so -- bitidentisch unter jeder Umgebung. Bei ungesetzter Variable ist
        // der Env-Default der Bestand.
        //
        // Bewusst KEIN JSON-Bool: `spec_env.py` uebersetzt Spec-Felder mit
        // `str(value)` in Env-Text, aus `false` wuerde "False" -- und der
        // Runde-5-Leser behandelt jeden Text ausser "0" als AN.
        let spec_flag = |name: &str, env_default: bool| -> Result<bool, String> {
            match obj.get(name) {
                None => Ok(env_default),
                Some(v) => {
                    let x = v.as_f64().ok_or_else(|| {
                        format!("Spec-Datei {path}: '{name}' ist keine Zahl (0 oder 1)")
                    })?;
                    if x == 0.0 {
                        Ok(false)
                    } else if x == 1.0 {
                        Ok(true)
                    } else {
                        Err(format!("Spec-Datei {path}: '{name}' muss 0 oder 1 sein, ist {x}"))
                    }
                }
            }
        };
        let single_pass_other_val = spec_flag("single_pass_other_val", single_pass_other_val_env())?;
        let r5_net_solver = spec_flag("r5_net_solver", crate::round5::net_solver_enabled())?;
        // Loeser-Bauform und -Budget je Seite (`PREREG_r5_net_vs_solver.md`
        // par.5a): OPTIONAL, fehlt das Feld, gilt der Env-Default -- dieselbe
        // Regel wie bei `r5_net_solver` darueber, eine Spec ohne die Felder
        // beschreibt also weiter bitgenau den Bestand.
        let r5_solver_iterative = spec_flag("r5_solver_iterative", crate::round5::solver_iterative_env())?;
        // PREREG_tree_reuse.md par.2: OPTIONAL, 0 oder 1, fehlt es, gilt der
        // Env-Default (ohne Variable `false` = Bestand). Jede vorhandene Spec
        // ohne das Feld beschreibt damit weiter bitgenau den Bestand.
        let tree_reuse = spec_flag("tree_reuse", read_tree_reuse_env())?;
        // PREREG_tree_reuse.md par.2/par.5.4: OPTIONAL, 0 oder 1, fehlt es, gilt
        // der Env-Default (ohne Variable `true` = Runde 5 mitnehmen). Wirkt nur
        // bei `tree_reuse` an; eine Spec ohne beide Felder bleibt der Bestand.
        let tree_reuse_round5 = spec_flag("tree_reuse_round5", read_tree_reuse_round5_env())?;
        let r5_solver_node_budget = match obj.get("r5_solver_node_budget") {
            None => crate::round5::node_budget(),
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'r5_solver_node_budget' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(1.0..=1_000_000_000.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'r5_solver_node_budget' muss eine ganze Zahl \
                         zwischen 1 und 1000000000 sein, ist {x}"
                    ));
                }
                x as u64
            }
        };
        let envelope_profile = {
            let arr = obj
                .get("envelope_profile")
                .ok_or_else(|| format!("Spec-Datei {path}: Feld 'envelope_profile' fehlt"))?
                .as_array()
                .ok_or_else(|| format!("Spec-Datei {path}: 'envelope_profile' ist kein Feld"))?;
            if arr.len() != 5 {
                return Err(format!(
                    "Spec-Datei {path}: 'envelope_profile' braucht genau 5 Zahlen (Runde 1..5), hat {}",
                    arr.len()
                ));
            }
            let mut out = [0.0f64; 5];
            for (i, v) in arr.iter().enumerate() {
                out[i] = v
                    .as_f64()
                    .ok_or_else(|| format!("Spec-Datei {path}: 'envelope_profile'[{i}] ist keine Zahl"))?;
            }
            out
        };
        // Das Feld ist PFLICHT: die Specs der eingefrorenen Artefakte tragen
        // es, und ein weggelassenes Pflichtfeld waere ein stiller
        // Vertragsbruch.
        //
        // Gueltig sind `hv1` (Elo-Anker) und -- seit dem hv3-Port 2026-09-12
        // -- `hv3`: das hv2-Rezept auf dem HEUTIGEN Motor, samt Phantom-Abzug
        // A2. `hv2` selbst bleibt ABGEWIESEN und wird NICHT still als hv1
        // gefahren: sonst laege genau der Fehler vor, gegen den die Kapselung
        // gebaut ist -- ein Agent, der etwas anderes spielt, als seine Spec
        // sagt. Das hv2-Artefakt bleibt auf seinem MITGELIEFERTEN Wheel
        // lauffaehig und ist damit weiter die einzige hv2-Quelle.
        //
        // UMBENENNUNG 2026-08-28: die Alt-Namen (`v1`, `v2huelle`) sind hier
        // bewusst KEIN Sonderfall -- die Specs der Artefakte tragen den neuen
        // Namen, und wo ein altes Wheel den Alt-Namen braucht, uebersetzt der
        // Treiber an der Prozessgrenze (tools/frozen_name_dialect.py). Eine
        // zweite Akzeptanz hier waere eine zweite Wahrheit.
        let variant_name = obj
            .get("heuristik_variante")
            .ok_or_else(|| format!("Spec-Datei {path}: Feld 'heuristik_variante' fehlt"))?
            .as_str()
            .ok_or_else(|| {
                format!("Spec-Datei {path}: 'heuristik_variante' ist keine Zeichenkette")
            })?;
        let Some(heuristic_variant) = crate::mcts::HeuristicVariant::from_name(variant_name) else {
            let hint = match variant_name {
                "v1" => " Das ist der Name VOR der Umbenennung am 2026-08-28; er heisst \
                         jetzt 'hv1'.",
                "v2huelle" => " Das ist der Name VOR der Umbenennung am 2026-08-28; er \
                               heisst jetzt 'hv2'.",
                "hv2" => " hv2 wurde am 2026-08-26 aus dem Quellstand entfernt \
                          (PREREG_heuristic_v2_long_rows.md par.19). Das Artefakt \
                          models/frozen_heuristics/hv2_generator laeuft weiter auf seinem \
                          mitgelieferten Wheel; auf dem HEUTIGEN Motor heisst dasselbe \
                          Rezept 'hv3' (mit Phantom-Abzug A2, also NICHT zuggleich).",
                _ => "",
            };
            return Err(format!(
                "Spec-Datei {path}: heuristik_variante '{variant_name}' ist in diesem Build \
                 nicht mehr spielbar -- erlaubt: 'hv1', 'hv3'.{hint}"
            ));
        };
        // Stilmittel der Stufen (Schritt 1b). Alle sechs OPTIONAL; fehlt
        // eines, gilt der Wert aus `from_env` -- also das Bestandsverhalten.
        let spec_u32 = |name: &str, lo: f64, hi: f64| -> Result<Option<u32>, String> {
            match obj.get(name) {
                None => Ok(None),
                Some(v) => {
                    let x = v
                        .as_f64()
                        .ok_or_else(|| format!("Spec-Datei {path}: '{name}' ist keine Zahl"))?;
                    if x.fract() != 0.0 || !(lo..=hi).contains(&x) {
                        return Err(format!(
                            "Spec-Datei {path}: '{name}' muss eine ganze Zahl                              zwischen {lo} und {hi} sein, ist {x}"
                        ));
                    }
                    Ok(Some(x as u32))
                }
            }
        };
        let sims = spec_u32("sims", 1.0, 1_000_000.0)?;
        // par.5b: OPTIONAL, fehlt es, bleibt Runde 5 bei den Sims der Partie
        // (`None`, Bestand). Gleiche Grenzen wie `sims`.
        let r5_net_sims = spec_u32("r5_net_sims", 1.0, 1_000_000.0)?;
        // par.4d (Ast R): OPTIONAL, fehlt es, laufen Runde 1-4 mit den Basis-Sims
        // (`None`, Bestand). Genau vier ganze Zahlen, je mit den Grenzen von `sims`.
        let round_net_sims: Option<[u32; 4]> = match obj.get("round_net_sims") {
            None => None,
            Some(v) => {
                let arr = v.as_array().filter(|a| a.len() == 4).ok_or_else(|| {
                    format!(
                        "Spec-Datei {path}: 'round_net_sims' muss eine Liste mit genau vier \
                         ganzen Zahlen sein (Runde 1-4), ist {v}"
                    )
                })?;
                let mut out = [0u32; 4];
                for (slot, x) in out.iter_mut().zip(arr) {
                    let f = x.as_f64().filter(|f| f.fract() == 0.0 && (1.0..=1_000_000.0).contains(f));
                    *slot = f.ok_or_else(|| {
                        format!(
                            "Spec-Datei {path}: 'round_net_sims' braucht ganze Zahlen zwischen 1 \
                             und 1000000, Eintrag {x}"
                        )
                    })? as u32;
                }
                Some(out)
            }
        };
        // par.4d Arm R2: OPTIONAL, fehlt es, `None` (Bestand). Objekt mit genau
        // den fuenf Knotenarten, je ganze Zahl mit den Grenzen von `sims`.
        let node_kind_net_sims: Option<NodeKindSims> = match obj.get("node_kind_net_sims") {
            None => None,
            Some(v) => {
                let map = v.as_object().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'node_kind_net_sims' muss ein Objekt sein, ist {v}")
                })?;
                if let Some(unknown) = map.keys().find(|k| NodeKind::from_name(k).is_none()) {
                    return Err(format!(
                        "Spec-Datei {path}: 'node_kind_net_sims' kennt den Schluessel '{unknown}' nicht \
                         (erlaubt: main, rotation, moon_order, stack_sub, slot_only)"
                    ));
                }
                let mut out = NodeKindSims { main: 0, rotation: 0, moon_order: 0, stack_sub: 0, slot_only: 0 };
                for kind in NodeKind::ALL {
                    let x = map.get(kind.name()).ok_or_else(|| {
                        format!("Spec-Datei {path}: 'node_kind_net_sims' fehlt der Schluessel '{}'", kind.name())
                    })?;
                    let f = x.as_f64().filter(|f| f.fract() == 0.0 && (1.0..=1_000_000.0).contains(f));
                    *out.slot_mut(kind) = f.ok_or_else(|| {
                        format!(
                            "Spec-Datei {path}: 'node_kind_net_sims' braucht ganze Zahlen zwischen 1 \
                             und 1000000, '{}' ist {x}",
                            kind.name()
                        )
                    })? as u32;
                }
                Some(out)
            }
        };
        if node_kind_net_sims.is_some() && round_net_sims.is_some() {
            return Err(format!(
                "Spec-Datei {path}: 'node_kind_net_sims' und 'round_net_sims' schliessen sich aus \
                 (beide ersetzen die Basis-Sims in Runde 1-4)"
            ));
        }
        // par.4i S0: OPTIONAL, 0 oder 1 als ZAHL (kein JSON-Bool, Begruendung
        // bei `spec_flag` oben); fehlt es, Bestand (`false`).
        let tiling_value_select = match obj.get("tiling_value_select") {
            None => false,
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'tiling_value_select' ist keine Zahl")
                })?;
                if x.fract() != 0.0 || !(0.0..=1.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'tiling_value_select' muss 0 oder 1 sein, ist {x}"
                    ));
                }
                x == 1.0
            }
        };
        // par.4f Arm H2: OPTIONAL, endliche Zahl >= 0; fehlt es, der Env-Wert
        // (`floor_shaping_weight`, bitgleich zum frueheren direkten Lesen).
        let floor_shaping_w = match obj.get("floor_shaping_w") {
            None => floor_shaping_weight(),
            Some(v) => {
                let x = v.as_f64().ok_or_else(|| {
                    format!("Spec-Datei {path}: 'floor_shaping_w' ist keine Zahl")
                })?;
                if !x.is_finite() || x < 0.0 {
                    return Err(format!(
                        "Spec-Datei {path}: 'floor_shaping_w' muss eine endliche Zahl >= 0 sein, ist {x}"
                    ));
                }
                x
            }
        };
        let root_noise = match obj.get("root_noise") {
            None => None,
            Some(v) => Some(
                v.as_bool()
                    .ok_or_else(|| format!("Spec-Datei {path}: 'root_noise' ist kein Bool"))?,
            ),
        };
        // Das Feld ist u8, der Helfer liefert u32 -- der Cast steht hier und
        // nicht im Helfer, damit der Helfer fuer alle Zahlenfelder gilt.
        let action_temp = spec_u32("action_temp", 0.0, 2.0)?
            .map(|v| v as u8)
            .unwrap_or_else(action_temp_mode);
        let tau_argmax_from_move = spec_u32("tau_argmax_from_move", 0.0, 1_000_000.0)?
            .unwrap_or_else(|| tau_argmax_from_move().unwrap_or(0) as u32);
        let deviate_prob = match obj.get("deviate_prob") {
            None => crate::self_play::deviate_prob(),
            Some(v) => {
                let x = v
                    .as_f64()
                    .ok_or_else(|| format!("Spec-Datei {path}: 'deviate_prob' ist keine Zahl"))?;
                if !(0.0..=1.0).contains(&x) {
                    return Err(format!(
                        "Spec-Datei {path}: 'deviate_prob' muss in [0, 1] liegen, ist {x}"
                    ));
                }
                x
            }
        };
        // Untergrenze 2 wie `self_play::sanitize_deviate_candidates`: unter zwei
        // Kandidaten gibt es nichts zu filtern, das waere keine Abweichungsregel.
        let deviate_candidates = spec_u32("deviate_candidates", 2.0, 1_000_000.0)?
            .unwrap_or_else(|| crate::self_play::deviate_candidates() as u32);
        // Code-Review 2026-10-02 Befund 22a: `r5_net_sims` wirkt nur, wenn die
        // NETZSUCHE Runde 5 spielt (`r5_adjusted_base_sims`); bei
        // `r5_net_solver` an uebernimmt der Loeser, und das Feld war bis dahin
        // STILL wirkungslos. Warnung statt Ablehnung, weil `r5_net_solver` auch
        // aus der Umgebung kommen kann (`MOSAIC_R5_NET_SOLVER`, Env-Default des
        // Felds): dieselbe Spec ist unter der einen Kette wirksam und unter der
        // anderen nicht, und ein Werkzeug, das die Spec nur liest, soll daran
        // nicht scheitern. Einmal je Pfad und Prozess.
        if let Some(msg) = r5_net_sims_ineffective_warning(path, r5_net_sims, r5_net_solver) {
            static WARNED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
            let mut warned = WARNED.lock().unwrap_or_else(|e| e.into_inner());
            if !warned.iter().any(|p| p == path) {
                warned.push(path.to_string());
                eprintln!("{msg}");
            }
        }

        Ok(Self {
            implicit_minimax_alpha,
            long_row_init_shaping_w,
            score_utility_c,
            score_utility_b,
            score_utility_root_margin: None,
            envelope_search_c,
            envelope_tiling_w,
            envelope_profile,
            envelope_tiling_value_w,
            envelope_projection_mode,
            envelope_flush_w,
            envelope_hull_form,
            special_row6_w,
            dead_cell_w,
            out_wild_w,
            round_est_c,
            round_est_b_profile,
            special_unlock_w,
            special_unlock_beta,
            return_order_mode,
            start_by_search,
            moon_order_variants,
            moon_order_search_sims,
            moon_order_search_scale,
            tau_tiebreak_q,
            round_transition_leaf,
            round_transition_leaf_ctx: None,
            net_tiling_tiebreak,
            single_pass_other_val,
            r5_net_solver,
            r5_solver_iterative,
            r5_solver_node_budget,
            r5_net_sims,
            round_net_sims,
            node_kind_net_sims,
            tiling_value_select,
            floor_shaping_w,
            tree_reuse,
            tree_reuse_round5,
            heuristic_variant,
            sims,
            root_noise,
            action_temp,
            tau_argmax_from_move,
            deviate_prob,
            deviate_candidates,
            // Klasse S: bewusst KEIN Spec-Feld (Bauplan 4.8: Env-Knoepfe der
            // Erzeugung, damit der Rezept-Waechter aussagekraeftig bleibt).
            aggr_w: None,
            aggr_lambda: None,
            aggr_player: None,
            aggr_eps: None,
            // Klasse W (par.3b, par.5d): ebenso kein Spec-Feld.
            dome_dice_side: None,
            dome_dice_last_round: None,
        })
    }
}

/// Clamp-Epsilon fuer die Logit-Transformation -- verhindert `ln(0/1)` bzw.
/// `ln(x/0)` (±∞) an den Raendern des `[0,1]`-Win-Prob-Bereichs.
const VALUE_CAL_EPS: f64 = 1e-6;

/// Reine Kalibrierungs-Formel (Task #30, kein Netz-/Env-Zugriff -- direkt
/// testbar, gleiches Trennungsmuster wie `blended_leaf_win_prob`/`_with`):
/// `p' = sigmoid(a + b*logit(p))`, `p` vorher auf `[EPS, 1-EPS]` geklemmt.
/// MONOTON in `p` fuer jedes `b>0` (Sigmoid und Logit sind beide streng
/// monoton steigend, `a + b*x` ist es fuer `b>0` auch) -- die Suchordnung
/// bleibt also per Konstruktion erhalten, siehe Eigenschafts-Test unten.
///
/// Early-Out bei `(a,b)==(0.0,1.0)` (Default): gibt `p` UNVERAENDERT zurueck,
/// kein Logit-/Sigmoid-Roundtrip -- byte-identisches Bestandsverhalten (kein
/// zusaetzlicher Rechenpfad, keine Rundungsdifferenz durch `ln`/`exp`).
pub(crate) fn calibrate_win_prob_with(p: f64, a: f64, b: f64) -> f64 {
    if a == 0.0 && b == 1.0 {
        return p;
    }
    let clamped = p.clamp(VALUE_CAL_EPS, 1.0 - VALUE_CAL_EPS);
    let logit = (clamped / (1.0 - clamped)).ln();
    let z = a + b * logit;
    1.0 / (1.0 + (-z).exp())
}

/// Laufzeit-Wrapper von [`calibrate_win_prob_with`], liest `A`/`B` aus dem
/// Prozess-weiten `OnceLock`-Cache (`value_cal_a()`/`value_cal_b()`) --
/// gleiches Trennungsmuster wie `blended_leaf_win_prob`/`_with`.
pub(crate) fn calibrate_win_prob(p: f64) -> f64 {
    calibrate_win_prob_with(p, value_cal_a(), value_cal_b())
}

/// Reine Blend-Formel (Task #28, PREREG Punkt 4, kein Netz-/Env-Zugriff --
/// direkt ohne ONNX-Fixture testbar). `pts_raw`/`opp_raw` sind die ROHEN
/// tanh-Outputs (Bereich [-1,1]) der Punkte-/Gegner-Punkte-Koepfe, VOR jeder
/// [0,1]-Skalierung.
///
/// 1. Algebraische Rueckgewinnung (siehe `VALUE_OPP_EPSILON`-Doku oben):
///    `own_pts = pts_raw + VALUE_OPP_EPSILON*opp_raw`.
/// 2. Denial-Abzug + Clamp auf den gueltigen Tanh-Bereich:
///    `combined = clamp(own_pts - lambda_aggr*opp_raw, -1, 1)`.
/// 3. Skalenkonvention identisch zu `value_to_win_prob`/der bestehenden
///    `pts = value_to_win_prob(points)`-Zeile in `blended_leaf_win_prob`
///    (Tanh[-1,1] -> [0,1] via `(v+1)/2`) -- der Punkte-Term muss auf
///    DIESELBE Skala wie `wr` (Win-Wahrscheinlichkeit, [0,1]) gebracht
///    werden, sonst wäre der `(1-w)*wr + w*u_pts`-Blend in
///    `blended_leaf_win_prob` dimensional inkonsistent.
pub(crate) fn opp_aware_points_utility(pts_raw: f64, opp_raw: f64, lambda_aggr: f64) -> f64 {
    let own_pts = pts_raw + VALUE_OPP_EPSILON * opp_raw;
    let combined = (own_pts - lambda_aggr * opp_raw).clamp(-1.0, 1.0);
    (combined + 1.0) * 0.5
}

/// Skala für die Floor-Straf-Korrektur (siehe `floor_shaping_delta`), gleiche
/// Größenordnung wie `VALUE_SCALE` in `neural_net.py` (dort 50.0) — macht die
/// Korrektur direkt vergleichbar mit dem own-minus-opp-Score-Margin, den
/// `value`/`points_forecast` schon als Trainingsziel verwenden.
pub(crate) const FLOOR_SHAPING_SCALE: f64 = 50.0;

/// Gewicht der Floor-Straf-Korrektur relativ zum Netz-Blattwert. Klein
/// gehalten (Nudge, kein Ersatz für den Value-Head).
///
/// DREIFACH RE-VALIDIERT, der Wert 0.3 ist bestätigt und bleibt:
///
/// 1. Erstvalidierung (2026-07-19/20, v9b_domeonly, 150 Sims, n=100, kein
///    Early-Stop): 11:89 Siege, Score 24.5 vs. 44.2, Floor 16.9 vs. 11.2 –
///    deutlich engerer Floor-Abstand als die Baseline (~20-27 vs. ~8-10).
/// 2. Floor-Sweep in der WDL-Ära (`PREREG_search_path_remeasurements.md`,
///    Status ENTSCHIEDEN, Messung 1): W=0,3 153/200 gegen W=0,15 144/200
///    (p=0,31) und gegen W=0,6 (p=0,36) – beides H0, der Wert dazwischen
///    ist gleichgültig.
/// 3. Task A (2026-08-09, Champion v21_2d_brierbest @400 gegen
///    Heuristik@150dyn, Seed 20260825): W=0,3 322/400 gegen W=0,0 277/400
///    (80,5 % gegen 69,3 %, -11,25 pp), gepaarter exakter McNemar
///    p=0,0001 (b=43/c=88); Block-Ebene 13 von 16 Blöcken, Block-SE 0,71,
///    t=3,94. Artefakt
///    `evaluations/paired_arena_env_paired_arena_env_floorw_taskA.json`.
///
/// STRUKTURBEFUND: Floor-Shaping ist ein SCHALTER, kein Regler – ob es an
/// ist, macht ~11 pp Siegquote; welchen Wert es zwischen 0,15 und 0,6
/// trägt, macht nichts. Ein Sweep an dieser Konstante ist damit
/// abgeschlossen; nur ein Abschalten waere eine echte Aenderung – und das
/// kostet belegt Staerke.
pub const FLOOR_SHAPING_WEIGHT: f64 = 0.3;

/// Laufzeit-Wert des Floor-Shaping-Gewichts: `MOSAIC_FLOOR_SHAPING_W`
/// ueberschreibt den Default `FLOOR_SHAPING_WEIGHT` (PREREG_suchpfad_
/// nachmessungen.md, Messung 1 -- Sweep 0,15/0,3/0,6 ohne Neubau).
/// Einmalig beim ersten Zugriff gelesen (OnceLock, #30-Muster); ohne
/// gesetzte Env-Var byte-identisches Bestandsverhalten.
pub fn floor_shaping_weight() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_f64_env("MOSAIC_FLOOR_SHAPING_W", FLOOR_SHAPING_WEIGHT))
}

/// Default der Gegner-Gewichtung fuer das Floor-Shaping (Eskalationsstufe
/// E2, `evaluations/PREREG_aggression_style_measurement.md`) -- `1.0` = der
/// GEGNER-Anteil (`opp`) fliesst genauso stark ein wie der EIGENE Anteil
/// (`own`), exakt das bisherige, arena-verifizierte Verhalten.
pub const FLOOR_SHAPING_OPP_BIAS: f64 = 1.0;

/// Laufzeit-Wert der Floor-Shaping-Gegner-Gewichtung: `MOSAIC_FLOOR_SHAPING_
/// OPP_BIAS` ueberschreibt `FLOOR_SHAPING_OPP_BIAS` (gleiches OnceLock-Muster
/// wie `floor_shaping_weight`). `bias>1` belohnt Zuege, die dem GEGNER
/// Floor-Strafen zuschieben, STAERKER als eigene Floor-Vermeidung (siehe
/// `floor_shaping_delta_ego`-Kommentar fuer die exakte Formel). Ohne
/// gesetzte Env-Var byte-identisches Bestandsverhalten (Default 1.0).
pub fn floor_shaping_opp_bias() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_f64_env("MOSAIC_FLOOR_SHAPING_OPP_BIAS", FLOOR_SHAPING_OPP_BIAS))
}

/// Task #78 (v12c): rundenabhängige Value-Shrinkage Richtung 0.5. Motivation:
/// der Value-Head ist in frühen Runden nachweislich kaum besser als der
/// Mittelwert (Runde-1-Noise-Floor-Deckel ≈0.007, siehe
/// `evaluations/STATUS.md` "Noise-Floor-Test"), wird an JEDEM PUCT-
/// Blattknoten aber gleich stark vertraut wie in Runde 5 (Deckel ≈0.44, klar
/// informativ). Shrinkage dämpft die Blattwert-AUSSCHLÄGE (nicht den
/// Mittelwert) proportional zur erwarteten Zuverlässigkeit je Runde, analog
/// zu einem James-Stein-artigen Schrumpfen des Schätzers Richtung des
/// uninformativen Priors 0.5.
///
/// GEPAARTER A/B-NACHWEIS GEFAHREN (2026-07-23, `tools/paired_arena_shrink_ab.py`,
/// v12b_lr_best@400 vs. v12_best@400, 100 seed-gepaarte Spiele je Arm, gleiche
/// Seeds in beiden Armen): Arm OFF 61:39, Arm ON 50:50 -- ON ist NICHT nur
/// unsignifikant, sondern tendenziell sogar schwächer (Diskordanz b=15 vs.
/// c=26, exakter McNemar p=0.117). Evidenzregel (siehe MEMORY.md/STATUS.md-
/// Präzedenzfälle: reine Performance-Hebel ohne Korrektheits-Charakter
/// brauchen einen signifikanten Beleg, bevor sie standardmäßig aktiv
/// geschaltet werden, siehe z.B. das ISMCTS-Mehrfach-Determinisierungs-
/// Verwerfungsmuster) verlangt p<0.05 UND Vorteil für ON -- keins von beiden
/// erfüllt. Bleibt daher AUS. Details: `evaluations/STATUS.md` Abschnitt
/// "v12c: Value-Shrinkage-Rekalibrierung + A/B (2026-07-23)".
pub const VALUE_SHRINK_ENABLED: bool = false;

/// Rekalibrierung (Task #78, 2026-07-23) `w_r` je Runde (Index 0 = Runde 1
/// ... Index 4 = Runde 5), angewendet als `v_shrunk = 0.5 + w_r·(v - 0.5)`.
/// Ersetzt die Phase-A-Platzhalterwerte (die auf dem separaten Noise-Floor-
/// Rückspiel-Test + geclampter v10/v9b-Modell-R²-Näherung beruhten, siehe
/// Git-Historie dieser Konstante).
///
/// Quelle der Zahlen: `tools/offline_diagnosis.py`-Lauf auf dem AMTIERENDEN
/// Champion `v12b_lr_best` (2026-07-23, `evaluations/STATUS.md` Abschnitt
/// "v12b: LR-Schedule + From-Scratch-Kontrolle"), echter Val-Split
/// (n=32.392 Val-Züge). Für v12b_lr existiert KEIN separater Noise-Floor-
/// Rückspiel-Test (die Drei-Runden-Probe wurde nur einmal, gegen ein
/// anderes Modell/Korpus, gefahren) -- deshalb wird hier direkt das
/// Modell-R² pro Runde als Verlässlichkeits-Näherung verwendet (derselbe
/// Näherungsschritt, den Phase A bereits für Runde 4/5 mangels Deckel-
/// Messwert brauchte, jetzt konsistent auf alle 5 Runden angewendet).
///
/// Herleitung, unverändert zur Phase-A-Formel: `w_r ∝ sqrt(max(0, R²_r))`,
/// normiert auf `w_5 = 1.0` (keine Dämpfung in der letzten Runde). Die
/// frischen R²-Werte sind bereits von sich aus streng monoton steigend
/// (R1 0.0368 < R2 0.1106 < R3 0.1717 < R4 0.2298 < R5 0.5145) -- anders als
/// in Phase A ist HIER kein `max(Deckel_r, Deckel_{r-1})`-Clamping nötig.
/// Werte (vor Normierung, `sqrt`):
///   R1 √0.0368=0.19183, R2 √0.1106=0.33257, R3 √0.1717=0.41437,
///   R4 √0.2298=0.47937, R5 √0.5145=0.71729.
/// Normiert durch R5: `[0.2674, 0.4636, 0.5777, 0.6683, 1.0000]`.
pub const VALUE_SHRINK_PER_ROUND: [f64; 5] = [0.2674, 0.4636, 0.5777, 0.6683, 1.0000];

/// Rundenzahl (1-basiert, wie `state.round_number`) → Schrumpfgewicht `w_r`
/// aus `VALUE_SHRINK_PER_ROUND`. Defensiv geklammert (Runde 0 oder >5 sollte
/// in der Praxis nie vorkommen, klemmt statt zu paniken).
fn value_shrink_weight(round_number: u32) -> f64 {
    let last = VALUE_SHRINK_PER_ROUND.len() - 1;
    let idx = (round_number.saturating_sub(1) as usize).min(last);
    VALUE_SHRINK_PER_ROUND[idx]
}

/// Wendet die rundenabhängige Value-Shrinkage (Task #78) auf BEIDE
/// Blattwert-Perspektiven `[Spieler0, Spieler1]` an. Muss NACH
/// `blended_leaf_win_prob`, aber VOR dem Floor-Shaping-Additiv aufgerufen
/// werden (siehe `make_node`/`net_leaf_eval`) -- das exakte Floor-Signal
/// (`floor_shaping_delta`) ist eine reine State-Funktion und soll NICHT
/// geschrumpft werden, nur der Netz-Rohwert. Bei `VALUE_SHRINK_ENABLED=false`
/// (Standard) exakte Identität -- byte-identisch zum Vor-Task-#78-Verhalten.
fn apply_value_shrink(value: [f64; 2], round_number: u32) -> [f64; 2] {
    if !VALUE_SHRINK_ENABLED {
        return value;
    }
    let w = value_shrink_weight(round_number);
    [0.5 + w * (value[0] - 0.5), 0.5 + w * (value[1] - 0.5)]
}

/// Perspektiven-/OOD-Interventionstest (externer Hinweis, 2026-07-19): der
/// zweite Forward-Pass für `other_val` (künstlich geflipptes
/// `state.current_player`) bewertet einen Zustand, den das Netz im Training
/// NIE sieht — Trainingsdaten (`self_play.rs`) zeichnen Zustände IMMER nur
/// aus der Perspektive des TATSÄCHLICHEN Zugspielers auf, nie eine fremde
/// Ego-Sicht mitten in einem fremden Zug (inkl. pending-Phasen wie
/// Kuppelplatzierung). Dieser zweite Forward-Pass ist also potenziell
/// Out-of-Distribution und könnte inkohärente, nicht nullsummen-konsistente
/// Q-Backups in beide PUCT-Bäume einspeisen — eine Hypothese, die sowohl
/// "gesundes R², aber schadet der Suche" ALS AUCH "Value/Points/Blend
/// versagen alle identisch" erklären würde (gleiche Plumbing in allen drei
/// Fällen). `true` erzwingt stattdessen die günstige, garantiert
/// nullsummen-konsistente Näherung `other_val = 1 - mover_val` (EIN
/// Forward-Pass statt zwei, kein OOD-Risiko, halbiert nebenbei die
/// Inferenzkosten) — direkter, kostenloser Interventionstest.
///
/// GETESTET (2026-07-20, v9b_domeonly, 150 Sims, n=100, KEIN Early-Stop,
/// ISOLIERT ohne Floor-Shaping): 3:97 (3% Siege), Score 15.7 vs. 43.4,
/// Floor 21.3 vs. 11.1 — KEINE Verbesserung, eher schlechter als der
/// 0.0-Baseline-Bereich und deutlich schwächer als Floor-Shaping (11%).
/// Die Perspektiven-/OOD-Hypothese ist damit als ALLEINIGE Erklärung
/// widerlegt (der zweite Forward-Pass ist zumindest nicht der dominante
/// Schadensfaktor) -- auf `false` zurückgesetzt (Original-Verhalten).
///
/// ABGELOEST 2026-09-26 (`PREREG_evaluator_pretests.md` par.5a, E1): die Suche
/// liest diese Konstante NICHT mehr. An ihre Stelle tritt das Seiten-Feld
/// [`SearchConfig::single_pass_other_val`] (Env-Default
/// `MOSAIC_SINGLE_PASS_OTHER_VAL`). Der Name bleibt nur als Alias des Defaults
/// stehen, weil `lib.rs::engine_config_json` ihn noch als Manifest-Feld
/// `mirror_other_val` exportiert; sobald dort
/// `SearchConfig::from_env().single_pass_other_val` steht, faellt er weg.
pub const MIRROR_OTHER_VAL: bool = SINGLE_PASS_OTHER_VAL_DEFAULT;

/// Kuppelstapel-Determinisierung im Suchbaum (Fund 6, externer Hinweis,
/// 2026-07-20) -- mischt `dome_tile_pool` bei jedem simulierten
/// `DrawStackPeek` neu (siehe Kommentar an der Aufrufstelle in
/// `build_net_tree`), statt die ECHTE, im realen Spiel verdeckte oberste
/// Platte zu lesen.
///
/// GETESTET (2026-07-20, v9b_domeonly + Struktur-Fixes + Floor-Shaping
/// W=0.3, 150 Sims, n=100, KEIN Early-Stop): 9:91 (9% Siege), Score 21.9
/// vs. 43.9, Floor 18.8 vs. 12.1 -- SCHLECHTER als ohne diesen Fix (17%
/// Siege). Theoretisch gut begründet (entfernt Orakel-Wissen), aber die
/// Neumischung erhöht offenbar eher die Varianz der Suche (jeder simulierte
/// Ast sieht eine andere Ziehung) als dass sie echte Verzerrung beseitigt --
/// bei nur 150 Sims/Zug zu teuer. Auf `false` zurückgesetzt (Original-
/// Verhalten); Code bleibt verfügbar.
pub const SHUFFLE_STACK_PEEK_IN_SEARCH: bool = false;

/// Buendelt die ERSTMALIGE Expansion ALLER Top-m-Kandidaten an der Gumbel-
/// Wurzel (Perf-Auftrag, 2026-08-02: die 1,46x-2D-Inferenzkosten druecken)
/// in EINEM `Net::eval_batch`-Aufruf statt `m_prime` einzelner
/// `make_node`-Netz-Evals -- siehe `batched_expand_root_candidates`.
/// Standardmaessig AUS (gleiches Muster wie `USE_GUMBEL_SEARCH`/
/// `MIRROR_OTHER_VAL` etc. -- neue, noch nicht arena-validierte
/// Sucheigenschaft), Arena-A/B folgt VOR einer Aktivierung.
///
/// Numerisch THEORETISCH nicht ganz kostenlos beim Umschalten: die
/// per-Kandidat-Blattwerte selbst sind batch-invariant (Toleranz 1e-5,
/// siehe `net::eval_batch_matches_n_single_evals` -- derselbe
/// Praezedenzfall wie `eval_pair`), und die WURZEL-Aggregate
/// (`nodes[0].value`/`.visits`) KOENNTEN in den letzten Bits abweichen,
/// weil Gleitkomma-Summation nicht assoziativ ist und die Kandidaten-
/// Expansionsreihenfolge sich relativ zu den anschliessenden Tiefen-
/// Besuchen verschiebt (batched: ALLE `m_prime` Kandidaten zuerst, dann
/// deren weitere Besuche; unbatcht: je Kandidat Erstbesuch + weitere
/// Besuche EINGESCHACHTELT, bevor der naechste Kandidat drankommt) --
/// GEMESSEN (2026-08-02, Paritaetstest
/// `batched_root_expansion_matches_sequential_within_tolerance`, gegen
/// `v19_2d_best` UND ein flaches Modell, sims=400/m_prime=16) war das
/// Ergebnis aber tatsaechlich BIT-IDENTISCH (nicht nur innerhalb Toleranz)
/// -- kein beobachtbarer Effekt in der Praxis, die Toleranz im Test bleibt
/// trotzdem als Sicherheitsmarge stehen (kein Anspruch auf Bit-Identitaet
/// ueber alle Hardware-/tract-Versionen hinweg).
/// RNG-Verbrauch bleibt in der Standardkonfiguration UNVERAENDERT (siehe
/// `batched_expand_root_candidates`-Doku): `SHUFFLE_STACK_PEEK_IN_SEARCH`
/// und `ROUND_TRANSITION_SAMPLING` (beide Default `false`) sind die
/// einzigen `rng`-Verbrauchsstellen zwischen Expansion und Tiefenbesuch --
/// bei `SHUFFLE_STACK_PEEK_IN_SEARCH=true` faellt die Aufrufstelle
/// zusaetzlich auf den unbatchten Pfad zurueck (siehe dort), um die
/// RNG-Reihenfolge nicht zu verschieben.
pub const BATCH_ROOT_EXPANSION: bool = false;

/// Wurzel-Determinisierung (Nutzer-Vorschlag, 2026-07-20 -- Ersatz für
/// `SHUFFLE_STACK_PEEK_IN_SEARCH`s In-Tree-Neumischung): statt bei JEDEM
/// simulierten Peek/Chip-Reveal neu zu mischen (nachweislich MEHR
/// Such-Varianz als Bias-Korrektur, siehe dortiger Kommentar -- und für den
/// Kuppelstapel-Fall ohnehin irrelevant, siehe Bindungs-Check: der
/// Value-Head sieht `pending_stack_draw` architektonisch nie), wird hier
/// EINMAL pro Zugsuche (`build_net_tree`s Wurzel-Erzeugung) eine plausible,
/// fixierte "Stichwelt" gezogen -- `dome_tile_pool` UND die noch
/// unaufgedeckten Bonuschips (`bonus_chip_pool` + noch nicht enthüllte
/// Fabrik-Chips) werden einmalig neu gemischt, danach läuft die GESAMTE
/// Suche deterministisch auf dieser einen Welt. Kein zusätzliches
/// In-Tree-Rauschen (jeder Knoten bleibt intern konsistent) -- nur der
/// klassische, weit mildere Determinisierungs-Fehler (die Suche vertraut
/// EINER plausiblen Stichprobe statt der echten, aber unbekannten Welt).
/// Anders als beim Kuppelstapel (bewiesen irrelevant) sieht der Value-Head
/// aufgedeckte Bonuschip-Werte tatsächlich als Feature (`features.rs`,
/// `bonus_chip_revealed`) -- hier könnte Orakel-Wissen also durchaus
/// greifen.
///
/// GETESTET (2026-07-20, v9b_domeonly + Struktur-Fixes + Floor-Shaping
/// W=0.3, 150 Sims, n=100, KEIN Early-Stop): 12:88 (12% Siege), Score 19.2
/// vs. 40.5, Floor 19.2 vs. 13.7 -- KEINE Verbesserung ggü. der Baseline
/// ohne Determinisierung (17%), tendenziell sogar leicht schlechter (wenn
/// auch deutlich milder als der In-Tree-Fix, der von 17%→9% stürzte). Da
/// der Kuppelstapel-Anteil bewiesen irrelevant ist, kann die Ursache nur im
/// Bonuschip-Anteil liegen oder schlicht Stichproben-Rauschen sein (n=100,
/// ~5 Prozentpunkte liegen im selben Band wie andere Wiederholungen dieser
/// Session) -- kein separater Bonuschip-Bindungs-Check bisher gefahren.
///
/// NUTZER-ENTSCHEIDUNG (2026-07-20): TROTZDEM aktiv gelassen. Anders als
/// der In-Tree-Fix (klarer, großer Rückschritt 17%→9%, dort zu Recht
/// verworfen) ist der Effekt hier klein und im Rauschband dieser Session --
/// es geht nicht nur um gemessenen Vorteil, sondern auch um KORREKTHEIT:
/// die Suche soll kein Wissen nutzen, das ein echter Spieler nicht hat.
/// Dies ist der Minimalfix für das Orakel-Wissen-Problem (Fund 6), bewusst
/// als Standardverhalten beibehalten, unabhängig vom (unklaren) Arena-Delta.
pub const DETERMINIZE_ROOT_HIDDEN_INFO: bool = true;

/// Determinisiert den Kuppelstapel (seit 2026-09-10 nur noch den fuer den
/// Wurzelspieler UNBEKANNTEN Teil, siehe `state::determinize_dome_pool`) und
/// mischt alle noch unaufgedeckten Bonuschip-Werte
/// (Fabrik-Chips mit `!bonus_chip_revealed` + `bonus_chip_pool`) einmalig
/// neu -- siehe `DETERMINIZE_ROOT_HIDDEN_INFO`-Kommentar. Bereits
/// AUFGEDECKTE Fabrik-Chips sind öffentliches Wissen und bleiben
/// unangetastet. Gleiches Muster wie `round_transition_deep::
/// simulate_one_round`s Kuppelstapel-Determinisierung, hier auf beide
/// verdeckten Informationsquellen erweitert und auf Wurzel-Ebene (einmal
/// pro Suche) statt pro Runde angewendet.
fn determinize_hidden_information<R: Rng + ?Sized>(state: &mut GameState, rng: &mut R) {
    // PREREG_dome_stack_information_sets.md par.7 Variante A (Korrektheits-Fix
    // 2026-09-10): NICHT mehr der ganze Stapel. Der Suchende ist
    // `state.current_player` -- beide Aufrufstellen lesen unmittelbar nach
    // diesem Aufruf `root_player = root_state.current_player`
    // (build_gumbel_tree_inner, build_net_tree). Sein eigener Rueckgabe-Block
    // bleibt darum stehen; fremde Bloecke seit K8 typtreu neu gezogen.
    let viewer = state.current_player;
    determinize_hidden_information_for(state, viewer, rng)
}

/// Rumpf von [`determinize_hidden_information`] mit EXPLIZITEM Betrachter.
///
/// Gebaut 2026-09-12 (`PREREG_start_dome_choice.md` par.9c): bei der
/// Startsetzung ist der Suchende NICHT zwingend `state.current_player` --
/// der Nicht-Starter legt zuerst (`game.rs::apply_start_placement`), waehrend
/// `current_player` schon der Startspieler ist. Wer hier `current_player`
/// nimmt, determinisiert aus der Sicht der FALSCHEN Seite. Die
/// Bestandsaufrufer gehen ueber den Wrapper darueber und sind damit
/// byte-identisch.
pub(crate) fn determinize_hidden_information_for<R: Rng + ?Sized>(
    state: &mut GameState,
    viewer: usize,
    rng: &mut R,
) {
    // Self-Play-Kostenprofil (profiling.rs, Kategorie Determinize).
    crate::profiling::selfplay_profile::timed(crate::profiling::selfplay_profile::SelfplayCat::Determinize, || {
        determinize_hidden_information_for_body(state, viewer, rng)
    })
}

fn determinize_hidden_information_for_body<R: Rng + ?Sized>(state: &mut GameState, viewer: usize, rng: &mut R) {
    crate::state::determinize_dome_pool(state, Some(viewer), rng);

    let orig_pool_len = state.bonus_chip_pool.len();
    let mut hidden_chips: Vec<crate::dome::BonusChip> = state.bonus_chip_pool.drain(..).collect();
    let unrevealed_idxs: Vec<usize> = state
        .factories
        .iter()
        .enumerate()
        .filter(|(_, f)| f.bonus_chip.is_some() && !f.bonus_chip_revealed)
        .map(|(i, _)| i)
        .collect();
    for &idx in &unrevealed_idxs {
        if let Some(chip) = state.factories[idx].bonus_chip.take() {
            hidden_chips.push(chip);
        }
    }
    hidden_chips.shuffle(rng);
    let remaining = hidden_chips.split_off(orig_pool_len.min(hidden_chips.len()));
    state.bonus_chip_pool = hidden_chips;
    for (idx, chip) in unrevealed_idxs.into_iter().zip(remaining.into_iter()) {
        state.factories[idx].bonus_chip = Some(chip);
    }
}

/// Klassisches ISMCTS (Task #65, 2026-07-22): `DETERMINIZE_ROOT_HIDDEN_INFO`
/// zieht bisher EINE Stichweltentscheidung pro Zugsuche -- die Suche
/// optimiert dann gegen genau diese eine mögliche Welt. Mit `> 1` werden
/// stattdessen `NUM_DETERMINIZATIONS` unabhängige Welten gezogen (je ein
/// eigener `build_net_tree`-Aufruf, das Sims-Budget gleichmäßig gesplittet,
/// Rest an die erste Welt, siehe `split_sims_across_worlds`), je Welt ein
/// eigener Baum gebaut, und die completed-Q-Politik an der Wurzel über die
/// Welten GEMITTELT (siehe `average_completed_q_policy`) -- Standard-ISMCTS-
/// Aggregation, statt sich auf eine einzelne Stichprobe zu verlassen.
///
/// `1` = EXAKT das bisherige Verhalten -- an allen drei Suche-Einstiegen
/// (`net_search_drafting_action`/`net_root_child_stats_and_policy`/
/// `net_search_with_tree`) bleibt der `<= 1`-Codepfad unverändert ein
/// einzelner `build_net_tree`-Aufruf + die alte Auswahl-/Extraktionslogik --
/// bewusst NICHT durch die neue Aggregations-Maschinerie geroutet, damit
/// `NUM_DETERMINIZATIONS=1` byte-identisch zum Alt-Verhalten bleibt (siehe
/// Testmodul).
///
/// **Befund zur Wurzel-Kandidatenliste (Aufgabenstellung fragte explizit
/// danach)**: `drafting_actions(state)` (game.rs) hängt an der Wurzel nur
/// von `state.factories` (Existenz/Farbe der Auslage-Fliesen, `bonus_chip.
/// is_some()` -- NICHT von dessen Identität/`bonus_chip_revealed`),
/// `state.dome_display`, `state.pending_dome_choice`/`pending_stack_draw`
/// (Struktur, nicht Inhalt) ab. `determinize_hidden_information` verändert
/// AUSSCHLIESSLICH die REIHENFOLGE von `dome_tile_pool` und die IDENTITÄT
/// (nicht Existenz) unaufgedeckter Bonus-Chips -- keines dieser Felder
/// beeinflusst, welche `Action`-Varianten legal sind. Die Wurzel-
/// Kandidatenliste (und mit ihr `build_untried_actions`s POLICY_MASS_CUTOFF-
/// Präfix, da die Netz-Priors auf denselben, für unaufgedeckte Information
/// maskierten Features beruhen) ist damit weltUNabhängig -- die Aggregation
/// per direktem Aktions-Schlüsselvergleich (`Action: PartialEq`) ist
/// folglich korrekt und braucht keinen Kandidatenlisten-Abgleich über
/// Indizes. Trotzdem defensiv robust implementiert (fehlende Aktion in
/// einer Welt wird einfach übersprungen, kein Panik), falls diese Invariante
/// künftig durch eine Regeländerung verletzt würde.
///
/// **Perspektiven-Divergenz-Logging/Diagnose-Pfade geprüft (kein n-faches
/// Zählen)**: `record_perspective_divergence` akkumuliert pro `make_node`-
/// Aufruf, also pro TATSÄCHLICH bewertetem Baumknoten -- bei N Welten gibt
/// es zwar N separate Bäume, aber JEDER Knoten in JEDEM Baum ist eine echte,
/// eigenständige Netz-Auswertung (kein Knoten wird mehrfach für dieselbe
/// Sim gezählt). Das Gesamt-Sims-Budget bleibt unverändert (nur gesplittet,
/// siehe `split_sims_across_worlds`) -- die Diagnose sammelt also über
/// denselben Gesamt-Simulationsaufwand wie zuvor, nur jetzt über mehrere
/// kleinere Bäume statt einem großen. Kein Fix nötig.
///
/// **GETESTET (2026-07-22, gepaarter A/B, `evaluations/paired_arena_ismcts.py`,
/// v10_best@NET_SIMS=400 vs. Heuristik@HEUR_SIMS=200, Blöcke à 25, kumulativer
/// exakter McNemar): n=3 verliert SIGNIFIKANT gegen n=1 -- Stopp nach 75
/// Paaren bei p=0.00088 (diskordant b=6 [n=3 gewinnt, n=1 nicht] vs. c=25
/// [umgekehrt]). Sieg-Anteil gegen Heuristik: n=3 19/75=25.3% (95%-KI
/// 16.9-36.2%), n=1 38/75=50.7% (95%-KI 39.6-61.7%) -- deutlich, nicht im
/// Rauschband. Wahrscheinlichste Erklärung: das 400er-Sims-Budget auf 3
/// Welten gesplittet (~133/Welt) unterbudgetiert `GUMBEL_TOP_M=16` +
/// Sequential Halving pro Welt stark genug, dass der Suchtiefen-/
/// Differenzierungsverlust den ISMCTS-Aggregationsgewinn (Robustheit gegen
/// EINE ungünstige Determinisierung) bei diesem Sims-Niveau klar überwiegt.
/// Reiner Performance-Hebel (kein Korrektheits-Fix, siehe
/// `DETERMINIZE_ROOT_HIDDEN_INFO`-Präzedenz für den Unterschied) -- hier
/// zählt der Nachweis, nicht die theoretische Eleganz (Floor-Shaping-
/// Präzedenz). Auf `1` zurückgesetzt (= Standard-Einzeldeterminisierung,
/// unverändert seit vor Task #65); der komplette Mehrwelten-/Aggregations-
/// Code bleibt als Toggle verfügbar (z.B. für einen künftigen Test bei
/// höherem Sims-Budget, wo der Unterbudgetierungs-Nachteil kleiner sein
/// könnte).
pub const NUM_DETERMINIZATIONS: usize = 1;

/// Laufzeit-Wert der ISMCTS-Mehrfach-Determinisierung `k`
/// (PREREG_ismcts_determinizations.md) via `MOSAIC_NUM_DETERMINIZATIONS` --
/// ueberschreibt die Konstante [`NUM_DETERMINIZATIONS`] oben (bleibt als
/// Default-Quelle stehen, siehe deren GETESTET-Absatz: `k=1` ist der
/// arena-belegte Standard). Einmalig gelesen (OnceLock, #30-Muster wie
/// `floor_shaping_weight`). ALLE Aufrufstellen, die frueher direkt die
/// Konstante lasen (die drei Sucheinstiege `net_search_drafting_action`/
/// `net_root_child_stats_and_policy`/`net_search_with_tree`, PLUS die
/// Hybrid-Variante `net_search_drafting_action_hybrid` und das Debug-JSON-
/// Feld `net_search_with_tree_from_forest`), lesen jetzt diesen Getter --
/// die `<= 1`-Kurzschluesse an jeder dieser Stellen bleiben ERHALTEN, damit
/// `k=1` weiterhin byte-identisch zum Alt-Verhalten ist (unveraendert
/// derselbe Einzelbaum-Codepfad, nur die Quelle des Vergleichswerts ist neu).
///
/// Werte `<1` (inkl. ungesetzt/nicht parsbar -- `read_f64_env`s Default-
/// Fallback IST die Konstante selbst, `1.0`) werden auf mindestens `1`
/// geklemmt: `k=0` haette eine leere Welten-Liste zur Folge
/// (`build_determinized_forest` erwartet `n>=1`, siehe dortige Doku).
/// Nachkommastellen werden gerundet (z.B. `2.6` -> `3`).
pub fn num_determinizations() -> usize {
    static CELL: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let raw = read_f64_env("MOSAIC_NUM_DETERMINIZATIONS", NUM_DETERMINIZATIONS as f64);
        (raw.round() as i64).max(1) as usize
    })
}

/// Teilt `sims` gleichmäßig auf `n` Welten auf (Rest an die ERSTE Welt).
/// `n` wird an den Aufrufstellen immer `NUM_DETERMINIZATIONS` sein.
fn split_sims_across_worlds(sims: u32, n: usize) -> Vec<u32> {
    let n = (n.max(1)) as u32;
    let base = sims / n;
    let rem = sims % n;
    (0..n).map(|i| if i == 0 { base + rem } else { base }).collect()
}

/// Baut `n` unabhängige Suchbäume ("Wald", ein Baum je Welt) -- `n` nimmt
/// alle Produktions-Aufrufstellen als `NUM_DETERMINIZATIONS` entgegen
/// (NUR für den `> 1`-Pfad gedacht, siehe Konstantenkommentar), als
/// Parameter statt hartkodierter Konstante gehalten, damit das Testmodul
/// direkt verschiedene `n` prüfen kann, ohne die Konstante selbst umbauen
/// zu müssen. `build_net_tree` zieht bei `DETERMINIZE_ROOT_HIDDEN_INFO=true`
/// selbst bei JEDEM Aufruf eine frische Determinisierung (RNG-Strom wird
/// zwischen den Welten einfach weitergereicht) -- kein separates Reseeding
/// nötig, um unterschiedliche Welten zu bekommen.
fn build_determinized_forest<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    n: usize,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Vec<Vec<Node>> {
    split_sims_across_worlds(sims, n)
        .into_iter()
        .map(|world_sims| {
            build_net_tree(
                net_policy, net_value, state, world_sims, c_puct, add_root_noise, rng, None, None, search_config,
            )
        })
        .collect()
}

/// Rohe `(Action, Besuche, Q)`-Statistik der Wurzelkinder EINES Baums --
/// extrahiert aus `net_root_child_stats`/`net_root_child_stats_and_policy`s
/// altem `NUM_DETERMINIZATIONS<=1`-Pfad, zusätzlich von
/// `aggregate_root_child_stats` (Mehrwelten-Summierung) je Welt genutzt.
fn root_child_stats_from_nodes(nodes: &[Node]) -> Vec<(Action, u32, f64)> {
    nodes[0]
        .children
        .iter()
        .filter_map(|&cid| {
            let node = &nodes[cid];
            let q = if node.visits > 0 { node.value / node.visits as f64 } else { 0.0 };
            node.action.clone().map(|a| (a, node.visits, q))
        })
        .collect()
}

/// Aggregiert `(Action, Besuche, Q)` über den Determinisierungs-Wald:
/// Besuche werden SUMMIERT (treibt `self_play::net_drafting_policy`s
/// besuchsbasierte Stichprobe unverändert weiter, jetzt über die
/// Welten-SUMME statt einer einzelnen Welt), `Q = Σ(Value)/Σ(Besuche)` über
/// alle Welten, in denen die Aktion tatsächlich zu einem Wurzelkind wurde
/// (kleineres Pro-Welt-Sims-Budget kann dazu führen, dass eine Aktion nicht
/// in JEDER Welt besucht wird -- trägt dann einfach 0 bei). Aktions-
/// Gleichheit als Schlüssel ist korrekt, siehe `NUM_DETERMINIZATIONS`-
/// Kommentar (weltunabhängige Wurzel-Kandidaten).
fn aggregate_root_child_stats(forest: &[Vec<Node>]) -> Vec<(Action, u32, f64)> {
    let mut acc: Vec<(Action, u32, f64)> = Vec::new(); // (action, visits_sum, value_sum)
    for nodes in forest {
        for &cid in &nodes[0].children {
            let node = &nodes[cid];
            let Some(a) = node.action.clone() else { continue };
            match acc.iter_mut().find(|(act, _, _)| *act == a) {
                Some(entry) => {
                    entry.1 += node.visits;
                    entry.2 += node.value;
                }
                None => acc.push((a, node.visits, node.value)),
            }
        }
    }
    acc.into_iter()
        .map(|(a, v, val_sum)| (a, v, if v > 0 { val_sum / v as f64 } else { 0.0 }))
        .collect()
}

/// Mittelt `root_completed_q_policy` (completed-Q-Softmax an der Wurzel, je
/// Welt über `improved_policy(nodes, 0)`) über den Determinisierungs-Wald,
/// Aktions-Schlüssel = die Aktion selbst (siehe `NUM_DETERMINIZATIONS`-
/// Kommentar: Wurzel-Kandidaten sind weltunabhängig, jede Aktion sollte
/// daher in JEDER Welt genau einmal auftauchen). Defensiv trotzdem robust
/// gegen eine in einzelnen Welten fehlende Aktion (Mittelwert nur über die
/// Welten, in denen sie auftaucht, plus Renormalisierung am Ende, falls die
/// Summe dadurch von 1.0 abweicht).
fn average_completed_q_policy(forest: &[Vec<Node>]) -> Vec<(Action, f64)> {
    let per_world: Vec<Vec<(Action, f64)>> =
        forest.iter().map(|nodes| root_completed_q_policy(nodes)).collect();
    let Some(reference) = per_world.first() else { return Vec::new() };
    let mut out: Vec<(Action, f64)> = Vec::with_capacity(reference.len());
    for (act, _) in reference {
        let mut sum = 0.0f64;
        let mut count = 0usize;
        for world in &per_world {
            if let Some(&(_, p)) = world.iter().find(|(a, _)| a == act) {
                sum += p;
                count += 1;
            }
        }
        out.push((act.clone(), if count > 0 { sum / count as f64 } else { 0.0 }));
    }
    let total: f64 = out.iter().map(|(_, p)| p).sum();
    if total > 0.0 {
        for entry in out.iter_mut() {
            entry.1 /= total;
        }
    }
    out
}

/// Exakte, JETZT SCHON feststehende Floor-Straf-Differenz (Spieler0 minus
/// Spieler1) dieser Runde, roh (unskaliert). KEINE Vorhersage — reine
/// State-Funktion (`PlayerBoard::broken_penalty`, board.rs), verfügbar ohne
/// jeden Netz-Forward-Pass. Motivation: `execute_place`/`add_to_penalty`
/// (execution.rs) legen Überlauf-Fliesen zu 100% deterministisch beim
/// Anwenden eines Zugs fest — die resultierende Strafe ist beim Expandieren
/// eines PUCT-Knotens (`apply_drafting` ist da schon gelaufen) bereits exakt
/// bekannt, lange bevor irgendeine Runde endet und offiziell verrechnet wird.
/// Der Value-Head bekommt die rohe Fliesenanzahl zwar als Input-Feature
/// (`features.rs`, `floor_n/4`), muss die NICHTLINEARE, eskalierende
/// Strafskala (`BROKEN_PENALTIES` = -1,-2,-3,-4) aber selbst lernen UND
/// korrekt gegen den unsicheren Rest der Partie abwägen — genau dort ist der
/// Value-Head laut Rundenabhängigkeits-Befund (siehe
/// `project_v8d_value_head_root_cause`-Memory) am schwächsten. Diese
/// Korrektur reicht die exakt bekannte Teilinformation direkt durch, statt
/// darauf zu vertrauen, dass das Netz sie selbst wiederentdeckt.
///
/// Zwei Quellen, BEIDE exakt/deterministisch, BEIDE nötig (Nutzer-Hinweis --
/// Boden entsteht nicht nur beim Drafting-Überlauf): `broken_penalty()`
/// zählt bereits MATERIALISIERTE Strafleisten-Fliesen (Drafting-Überlauf,
/// `execution.rs::add_to_penalty`); `round_end::projected_unplaceable_penalty`
/// preist zusätzlich die beim NÄCHSTEN Drafting→Tiling-Übergang fällige
/// Strafe für schon jetzt erkennbar unplatzierbare Reihen ein
/// (`round_end.rs::process_unplaceable_rows`) — komponiert korrekt mit dem
/// MAX_BROKEN-Deckel der ersten Quelle (siehe dortiger Kommentar: selbst der
/// exakte DFS-Solver preist das NICHT ein). Ohne diese zweite Quelle sieht
/// die Korrektur an einem Rundenende-Knoten oft noch 0 Boden, obwohl er beim
/// tatsächlichen Übergang unausweichlich feststeht.
fn floor_shaping_delta(state: &GameState) -> f64 {
    let (mine, theirs) = floor_penalties(state);
    (mine - theirs) / FLOOR_SHAPING_SCALE
}

/// Rohe (unskalierte) Floor-Strafsumme je Spieler -- Extraktion aus
/// `floor_shaping_delta`, damit `floor_shaping_delta_ego` (Eskalationsstufe
/// E2, Gegner-Bias) dieselben zwei Quellen ohne Doppelpflege wiederverwendet.
pub(crate) fn floor_penalties(state: &GameState) -> (f64, f64) {
    let mine = (state.players[0].broken_penalty()
        + crate::round_end::projected_unplaceable_penalty(&state.players[0])) as f64;
    let theirs = (state.players[1].broken_penalty()
        + crate::round_end::projected_unplaceable_penalty(&state.players[1])) as f64;
    (mine, theirs)
}

// ── K4: Rundenschaetzer am Blattwert (PREREG_round_estimate_leaf_term.md) ────

/// Skala `B_est(Runde 1..4)` in PUNKTEN, par.4 Variante (a) und par.6a:
/// `3 / 8 / 10 / 12`. Das sind die P90-Betraege von `E(0) - E(1)` je Runde
/// aus der Messung vom 2026-09-05 (`round_estimate_scale_probe.json`, 38.073
/// Draft-Zustaende R1-R4), die par.4 als Variante (a) und par.6a als
/// Koordinator-Vorschlag NAMENTLICH so nennt. Die Regel `B = P90 / 0,973`
/// derselben Tabelle ergaebe 3,1 / 8,2 / 10,3 / 12,3 -- die Variante (a)
/// nimmt bewusst die runden P90-Werte, der Unterschied liegt unter der
/// Aufloesung der Messung. Runde 5 steht NICHT im Profil: dort ist der Term
/// per Auflage 0 (par.3, wie beim K3-Profil), nicht "klein".
pub const ROUND_EST_B_PROFILE_DEFAULT: [f64; 4] = [3.0, 8.0, 10.0, 12.0];

/// K4 (par.3): Rundenschaetzer EINES Spielers in PUNKTEN --
/// `solve_round_final_score(state, pi) - score(pi) +
/// projected_unplaceable_penalty(pi)`.
///
/// VORZEICHEN wie in `mcts.rs::player_total` (mcts.rs:80-84, geprueft
/// 2026-09-12): `projected_unplaceable_penalty` liefert selbst einen
/// NEGATIVEN Wert (round_end.rs:121-129, Summe der `BROKEN_PENALTIES`), wird
/// also ADDIERT, nicht abgezogen. `scoring_progress` geht bewusst NICHT ein
/// (par.3: Wertungsplatten-Fortschritt ist Geometrie, nicht Rundenpunkte, und
/// ist ueber K3 / die Plattenkoepfe anders adressiert).
///
/// KOSTEN -- par.3 nennt es UNGEPRUEFT, hier am Code geprueft (2026-09-12):
/// der Aufruf ist KEIN zweiter Solverlauf. `solve_round_final_score` geht
/// ueber `cached_plain` (tiling_solver.rs:404-427) in eine THREAD-LOKALE
/// Memoisierung, die seit 2026-08-05 per Default AN ist
/// (`MOSAIC_TILING_CACHE`, tiling_solver.rs:379-387; Schluessel ist das
/// Spielerbrett, `tiling_key`). Der Feature-Bau desselben Blattzustands hat
/// diesen Schluessel unmittelbar davor auf DEMSELBEN Faden gefuellt, und zwar
/// fuer BEIDE Spieler (features.rs:859, Schleife ueber `[curr, enemy]`; im
/// 2D-Layout ueber `state_to_features_2d_direct`, das denselben Flachteil
/// baut). Es bleiben Schluesselbau plus HashMap-Treffer. Den FEATURE-Wert
/// wiederzuverwenden waere der teurere und schlechtere Weg: er steht als
/// `f32`, durch 100 geteilt, an einem layout-abhaengigen Index eines Puffers,
/// den `node_from_net_outputs` gar nicht uebergeben bekommt (und im
/// gebuendelten Wurzel-Pfad erst recht nicht), und er enthaelt die Busse
/// nicht. Bei `MOSAIC_TILING_CACHE=0` waeren es zwei echte Solverlaeufe je
/// Blatt -- nur dann greift das Kostentor par.5 Punkt 3.
pub(crate) fn round_estimate_points(state: &GameState, pi: usize) -> f64 {
    let p = &state.players[pi];
    f64::from(
        crate::tiling_solver::solve_round_final_score(state, pi) - p.score
            + crate::round_end::projected_unplaceable_penalty(p),
    )
}

/// K4, REINE Formel (par.3): `shift = c * tanh((e0 - e1) / B_est(runde))` aus
/// Sicht von Spieler 0, `0` bei `c == 0` und ab Runde 5. Der Aufrufer addiert
/// `shift` auf Spieler 0 und subtrahiert ihn von Spieler 1 (Nullsumme) und
/// klammert beide auf [0, 1] -- gleiche Bauform wie Floor-, Langreihen- und
/// K3-Term. Ohne Zustand und ohne Netz testbar.
pub(crate) fn round_estimate_shift_from(
    e0: f64,
    e1: f64,
    round: u32,
    c: f64,
    b_profile: &[f64; 4],
) -> f64 {
    if c == 0.0 || round >= 5 {
        return 0.0;
    }
    // Runde 0 wie Runde 1 (Muster `envelope::profile_weight`).
    let b = b_profile[(round.max(1) as usize - 1).min(3)];
    if !(b > 0.0) {
        // Kann ueber Spec und Env-Getter nicht ankommen (beide pruefen > 0);
        // defensiv, damit ein kuenftiger dritter Weg keinen NaN-Blattwert
        // erzeugt.
        return 0.0;
    }
    c * ((e0 - e1) / b).tanh()
}

/// K4 am Zustand: [`round_estimate_points`] fuer beide Spieler, dann
/// [`round_estimate_shift_from`]. Der Fruehausstieg steht VOR den beiden
/// Schaetzern, damit bei `c == 0` und in Runde 5 gar kein Solveraufruf
/// entsteht.
pub(crate) fn round_estimate_shift_state(
    state: &GameState,
    c: f64,
    b_profile: &[f64; 4],
) -> f64 {
    if c == 0.0 || state.round_number >= 5 {
        return 0.0;
    }
    round_estimate_shift_from(
        round_estimate_points(state, 0),
        round_estimate_points(state, 1),
        state.round_number,
        c,
        b_profile,
    )
}

// ── K6: Spezial-Freischaltungs-Fortschritt am Blattwert ─────────────────────
// (`PREREG_special_tile_yield.md` par.13/par.13.1, Nutzer-Auftrag 2026-09-17
// "lass es bauen und takte es ein".)

/// Norm des K6-Terms, par.13.1: **18**. KONSTRUKTIV hergeleitet, nicht
/// gemessen -- und das ist Absicht (Lehre aus K4 par.7c, wo die Dosis auf
/// einer Analogie stand). Die Rechnung: `rasterreihe = sr*2 + sp_idx/2`, je
/// Slot-Zeile `sr` also hoechstens Wert `sr*2 + 2`; drei Slots je Zeile geben
/// `3*(2 + 4 + 6) = 36` bei voller Belegung aller neun Slots mit einem
/// freigeschalteten Spezialfeld in der unteren Rasterreihe. Die HAELFTE davon,
/// 18, ist die Norm.
pub const SPECIAL_UNLOCK_NORM: f64 = 18.0;

/// Default-Exponent `beta` des K6-Teilkredits (par.13.1): `2.0`, derselbe
/// Buendelungs-Exponent wie in der Progress-Familie
/// (`shaping::UNLOCK_SHAPING_BETA`).
pub const SPECIAL_UNLOCK_BETA_DEFAULT: f64 = 2.0;

/// K6, REINE Formel (par.13.1): `shift = w * (u0 - u1) / SPECIAL_UNLOCK_NORM`
/// aus Sicht von Spieler 0, `0` bei `w == 0`. Der Aufrufer addiert `shift` auf
/// Spieler 0 und subtrahiert ihn von Spieler 1 (Nullsumme) und klammert beide
/// auf [0, 1] -- gleiche Bauform wie Floor-, Langreihen-, K3- und K4-Term.
/// Ohne Zustand und ohne Netz testbar.
///
/// KEINE Runden-Auflage (anders als K3 und K4, die in Runde 5 auf 0 gehen):
/// par.13.1 nennt keine, und ein unregistrierter Zusatz waere eine andere
/// Messung als die vorregistrierte.
pub(crate) fn special_unlock_shift_from(u0: f64, u1: f64, w: f64) -> f64 {
    if w == 0.0 {
        return 0.0;
    }
    w * (u0 - u1) / SPECIAL_UNLOCK_NORM
}

/// K6 am Zustand: [`crate::scoring::unlock_progress_beta`] fuer beide Spieler
/// mit den AKTIVEN Wertungsplatten des Zustands (`state.scoring_tile_ids` --
/// dieselbe Quelle wie der Diagnose-Export `lib.rs::scoring_shaping_e_json`),
/// dann [`special_unlock_shift_from`]. Der Fruehausstieg steht VOR den beiden
/// Fortschrittsrechnungen, damit bei `w == 0` gar nichts gerechnet wird.
pub(crate) fn special_unlock_shift_state(state: &GameState, w: f64, beta: f64) -> f64 {
    if w == 0.0 {
        return 0.0;
    }
    special_unlock_shift_from(
        crate::scoring::unlock_progress_beta(&state.players[0], &state.scoring_tile_ids, beta),
        crate::scoring::unlock_progress_beta(&state.players[1], &state.scoring_tile_ids, beta),
        w,
    )
}

// ── Perspektiven-/OOD-Audit (externer Hinweis, 2026-07-20) ──────────────────
//
// Der Perspektiven-Mirror-Fix (`MIRROR_OTHER_VAL`) wurde arena-getestet und
// hat die Suchstärke NICHT verbessert (siehe dortiger Kommentar) -- die
// Hypothese "zweiter Forward-Pass ist der dominante Schadensfaktor" ist damit
// als ALLEINIGE Erklärung widerlegt. Der zugrunde liegende Verdacht (mover_val
// + other_val nicht nullsummen-konsistent, da `other_val` einen im Training
// nie gesehenen Zustand auswertet) bleibt aber eine berechtigte, noch nicht
// endgültig ausgeschlossene Teilursache -- daher NICHT die Suche selbst
// ändern (das Ergebnis war negativ), sondern permanent als Audit/Sanity-Check
// mitloggen: `|v_mover + v_other - 1|` pro Runde, unconditional (kein
// Feature-Flag, immer aktiv, im Gegensatz zu `profiling.rs`s
// `clone_profiling`-gated Tooling) -- Nutzer-Auftrag, im Self-Play als
// zusätzliche Ausgabewerte sichtbar bleiben. Gleiches Muster wie
// `self_play.rs`s `STAGE3_DECISIONS`-Zähler (Mutex statt Atomics, da hier
// auch Summen/Mittelwerte gebraucht werden, nicht nur Zählungen).
static PERSPECTIVE_DIVERGENCE_STATS: std::sync::OnceLock<std::sync::Mutex<[(u64, f64); 6]>> =
    std::sync::OnceLock::new();

fn perspective_divergence_stats() -> &'static std::sync::Mutex<[(u64, f64); 6]> {
    PERSPECTIVE_DIVERGENCE_STATS.get_or_init(|| std::sync::Mutex::new([(0u64, 0.0f64); 6]))
}

/// `mover_val`/`other_val` sind VOR der Floor-Shaping-Korrektur genau die
/// beiden unabhängigen Netz-Forward-Pass-Ergebnisse -- exakt die Größen, die
/// laut Hinweis nicht nullsummen-konsistent sein könnten. `round` wird auf
/// 1..=5 gekappt (Index 0 bleibt ungenutzt).
fn record_perspective_divergence(round: u32, mover_val: f64, other_val: f64) {
    let idx = (round as usize).clamp(1, 5);
    let div = (mover_val + other_val - 1.0).abs();
    let mut g = perspective_divergence_stats().lock().unwrap();
    g[idx].0 += 1;
    g[idx].1 += div;
}

pub(crate) fn perspective_divergence_reset() {
    let mut g = perspective_divergence_stats().lock().unwrap();
    *g = [(0u64, 0.0f64); 6];
}

/// JSON `{"round_1": {"n": .., "mean_abs_divergence": ..}, ...}` -- ans
/// Self-Play-Ergebnis angehängt, analog `self_play.rs`s
/// `stage3_diagnostics`-Objekt.
pub(crate) fn perspective_divergence_snapshot() -> Value {
    let g = perspective_divergence_stats().lock().unwrap();
    let mut out = serde_json::Map::new();
    for round in 1..=5usize {
        let (n, sum) = g[round];
        let mean = if n > 0 { sum / n as f64 } else { 0.0 };
        out.insert(format!("round_{round}"), json!({ "n": n, "mean_abs_divergence": mean }));
    }
    Value::Object(out)
}

// ── Suche-getriebene Moon-Order-Wahl ─────────────────────────────────────────
//
// Die Aktions-ID (`action_to_id`) kodiert `moon_order` NICHT — Farbe/Reihe/
// Fabrik bestimmen die ID, alle Reihenfolge-Varianten eines SmallFactorySun-
// Zugs fallen also auf dieselbe ID. Statt NUM_ACTIONS aufzublähen (würde alle
// bestehenden Checkpoints invalidieren), bleibt der 482-dim Policy-Head auf
// Farbe+Reihe beschränkt; die Permutations-Priors kommen SEPARAT aus dem
// moon_order_head (Plackett-Luce über die rohen 5 Farb-Scores) und werden erst
// beim Expandieren eines SmallFactorySun-Knotens mit dem Basis-Prior
// multipliziert: P(Zug) = P(Basis) × P(Order | Plackett-Luce).

/// TileColor → Index in COLOR_MAP-Reihenfolge (blau=0…türkis=4), sonst None.
fn color_idx5(c: TileColor) -> Option<usize> {
    TileColor::NORMAL.iter().position(|&x| x == c)
}

/// Alle EINDEUTIGEN Permutationen einer Farb-Multimenge (Tiles derselben Farbe
/// sind ununterscheidbar — Duplikate durch wiederholte Farben werden dedupliziert).
fn unique_moon_orders(remaining: &[TileColor]) -> Vec<Vec<TileColor>> {
    fn permute(items: &mut Vec<TileColor>, k: usize, out: &mut Vec<Vec<TileColor>>) {
        if k == items.len() {
            out.push(items.clone());
            return;
        }
        for i in k..items.len() {
            items.swap(k, i);
            permute(items, k + 1, out);
            items.swap(k, i);
        }
    }
    if remaining.is_empty() {
        return vec![Vec::new()];
    }
    let mut items = remaining.to_vec();
    let mut out = Vec::new();
    permute(&mut items, 0, &mut out);
    out.sort_by(|a, b| {
        let av: Vec<&str> = a.iter().map(|c| c.value()).collect();
        let bv: Vec<&str> = b.iter().map(|c| c.value()).collect();
        av.cmp(&bv)
    });
    out.dedup();
    out
}

/// Plackett-Luce-Wahrscheinlichkeit einer konkreten Farbfolge unter den 5 rohen
/// Moon-Head-Scores (unnormalisiert, Reihenfolge wie `TileColor::NORMAL`):
/// sequenzieller Softmax über die jeweils noch verbleibenden Farben.
fn plackett_luce_prob(scores: &[f32; 5], seq: &[TileColor]) -> f64 {
    let mut counts = [0i32; 5];
    for &c in seq {
        if let Some(i) = color_idx5(c) {
            counts[i] += 1;
        }
    }
    let mut p = 1.0f64;
    for &c in seq {
        let Some(cid) = color_idx5(c) else { continue };
        let avail: Vec<usize> = (0..5).filter(|&i| counts[i] > 0).collect();
        if avail.len() > 1 {
            let max_s = avail.iter().map(|&i| scores[i]).fold(f32::NEG_INFINITY, f32::max);
            let exps: Vec<f64> = avail.iter().map(|&i| ((scores[i] - max_s) as f64).exp()).collect();
            let sum: f64 = exps.iter().sum::<f64>().max(1e-12);
            let pos = avail.iter().position(|&i| i == cid).unwrap();
            p *= exps[pos] / sum;
        } // avail.len() <= 1: einziger Rest-Kandidat -> P=1, kein Beitrag
        counts[cid] -= 1;
    }
    p
}

struct Node {
    parent: Option<usize>,
    children: Vec<usize>,
    /// Noch nicht expandierte (Aktion, Prior), absteigend nach Prior sortiert.
    untried: Vec<(Action, f32)>,
    action: Option<Action>,
    player_who_acted: usize,
    visits: u32,
    value: f64,
    /// Prior, den der Elternknoten dieser Aktion zugewiesen hat (für PUCT).
    prior: f32,
    state: GameState,
    terminal: bool,
    /// DFS-Solver-Blattwert am Knotenzustand (je Spieler) — Backprop-Blattwert.
    leaf_value: [f64; 2],
    /// Gesamtzahl legaler Züge VOR Moon-Order-Expansion (= Basis-Aktionen) —
    /// für die "Gültige Aktionen"-Anzeige (Server-Debug-UI), unabhängig davon,
    /// wie viele davon durchs Widening tatsächlich zu Kindern wurden.
    n_actions: usize,
    /// PREREG_denial_tiebreak.md (Task E3): roher `points_head`-Output dieses
    /// Knotens (ego-perspektivisch bzgl. `state.current_player`), `None` bei
    /// jedem Netz ohne Punkte-Kopf. War bislang ein reiner Zwischenwert in
    /// `node_from_net_outputs` (nur für `blended_leaf_win_prob` gebraucht,
    /// danach verworfen) -- hier zusätzlich GESPEICHERT, weil der Denial-
    /// Tie-Break denselben, ohnehin schon berechneten Wert für die Wurzel-
    /// kinder braucht (KEIN zusätzlicher Netz-Forward-Pass, siehe
    /// `apply_denial_tiebreak`-Kommentar für die Kostenrechnung).
    points_forecast: Option<f32>,
    /// Wie [`Node::points_forecast`], aber der optionale `opp_points_head`-
    /// Output (Task #28, `net.rs::has_opp_head`) -- ebenfalls ego-
    /// perspektivisch bzgl. `state.current_player` (Gegner-Punkte AUS SICHT
    /// des an DIESEM Knoten ziehenden Spielers, nicht zwingend der Wurzel-
    /// Gegner, siehe `opp_points_forecast_from_root_perspective`).
    opp_points_forecast: Option<f32>,
    /// PREREG_points_head_plates.md (Stufe 2): roher `value_head`-Tanh-
    /// Output dieses Knotens (ego-perspektivisch bzgl. `state.current_player`,
    /// VOR jeder Blend-/Shrink-/Floor-/Plate-Shaping-Korrektur) -- exakt
    /// derselbe Rohwert, der in `node_from_net_outputs` ohnehin für
    /// `blended_leaf_win_prob` berechnet wird, hier zusätzlich GESPEICHERT
    /// statt verworfen (kein zusätzlicher Netz-Forward-Pass), analog zu
    /// [`Node::points_forecast`]/[`Node::opp_points_forecast`] oben. `None`
    /// nur, wenn der Netz-Aufruf selbst keinen Value zurückgab (Fallback-Pfad
    /// bei Eval-Fehler).
    raw_value: Option<f32>,
    /// PREREG_implicit_minimax_backup.md par.1 (Baier/Winands Implicit
    /// Minimax Backups): implizit-minimax-propagierter Wert JE SPIELER
    /// (gleiche Indizierung wie `leaf_value`, NICHT dieselbe Perspektiv-
    /// Konvention wie `value`/`visits` -- siehe `update_im_value_backup`-
    /// Doku). Bei Knotenerzeugung = `leaf_value` (Blatt/Neuexpansion-Fall,
    /// "v_IM = Netz-Value des Knotens"), danach bei jedem Backprop per
    /// Minimax ueber die besuchten Kinder aktualisiert -- IMMER mitgefuehrt,
    /// unabhaengig vom `MOSAIC_IMPLICIT_MINIMAX_A`-Knopf (reine Arithmetik,
    /// kein Netz-/RNG-Zugriff). Erst die Selektion (`gumbel_select_child`)
    /// entscheidet per `alpha`, ob dieser Wert das Ergebnis ueberhaupt
    /// beeinflusst.
    im_value: [f64; 2],
    /// Klasse S (Bauplan 6.2 Punkt 4): Blattwert JE SPIELER ohne den
    /// Stoerer-Blend (sonst dieselbe Kette wie `leaf_value`). Bei
    /// [`LeafBlend::ProcessWide`] (Bestand) per Konstruktion `== leaf_value`.
    own_leaf_value: [f64; 2],
    /// Zweiter Akkumulator neben `value`: Summe von
    /// `own_leaf_value[player_who_acted]` ueber alle Besuche, im selben
    /// Backprop mitgefuehrt (kein Netzaufruf). `Q_own = own_value_sum/visits`
    /// ist der Wert des Zugs nach dem EIGENEN Siegwert, Grundlage von
    /// `own_q_gap` ([`root_own_stats`]). Reine Arithmetik, beeinflusst keine
    /// Zugwahl und kein Policy-Ziel.
    own_value_sum: f64,
    /// Zweiter Wurzelwert (`PREREG_entity_g2_window.md` par.7,
    /// `PREREG_entity_search_generations.md` par.4j): P(Sieg) des Blatts JE
    /// SPIELER ohne jede Zustands-Korrektur (Strafleiste, Huelle, K4, K6,
    /// Plattenterme) und ohne Kalibrierung, Quelle [`leaf_win_prob`]. Nur
    /// Buchhaltung: beeinflusst keine Zugwahl und kein Policy-Ziel.
    win_p_leaf: [f64; 2],
    /// Summe von `win_p_leaf[player_who_acted]` ueber alle Besuche, im selben
    /// Backprop wie `value` mitgefuehrt. An der Wurzel ist
    /// `win_p_sum / visits` das Feld `root_win_p` der Records.
    win_p_sum: f64,
    /// Klasse S, Modus B (`PREREG_asymmetric_selfplay.md` par.5c): prognostizierte
    /// END-Punkte des GEGNERS des Stoerers an diesem Knoten, in PUNKTEN, aus
    /// Sicht des Stoerers ([`disruptor_opp_points`]). `None` ausserhalb von
    /// Modus B und ueberall, wo es keinen Wert gibt (fehlender Kopf, Wurzel der
    /// Startsetzungs-Suche, Testknoten) -- bewusst KEIN Nullwert, der das Mittel
    /// verfaelschen wuerde.
    aggr_opp_pts_leaf: Option<f64>,
    /// Summe von `aggr_opp_pts_leaf` der Blaetter aller Besuche durch diesen
    /// Knoten, deren Blatt einen Wert hatte (Perspektive fest der Stoerer, NICHT
    /// `player_who_acted`). Mittel = `aggr_opp_pts_sum / aggr_opp_pts_n`.
    aggr_opp_pts_sum: f64,
    /// Zahl der belegten Besuche in `aggr_opp_pts_sum` (Besuche mit
    /// `aggr_opp_pts_leaf == None` zaehlen nicht mit).
    aggr_opp_pts_n: u32,
    /// FS3 (`PREREG_asymmetric_selfplay.md` par.3a): NUR an der Wurzel
    /// gesetzt -- die kleinste Besuchszahl unter den Kandidaten der LETZTEN
    /// Sequential-Halving-Stufe (die Ueberlebenden, `current` am Ende von
    /// [`build_gumbel_tree_inner_for`]); bei einem einzigen Kandidaten dessen
    /// Besuche. Regel [`AGGR_OWN_Q_GAP_N_MIN_RULE`]. 0 an allen anderen
    /// Knoten und im PUCT-Legacy-Pfad (dann zaehlt jedes besuchte Kind).
    halving_min_visits: u32,
    /// Klasse W, par.3b: Rolle im Zufallsknoten-Modell ([`DiceNodeKind`]).
    /// `Decision` an jedem Knoten, solange `SearchConfig::dome_dice_side`
    /// `None` ist (Bestand).
    dice: DiceNodeKind,
    /// Klasse W, par.3b: `Some` genau an einem Knoten, dessen Plattenaktionen
    /// zur Sammelkante "Platte legen" zusammengefasst sind -- die ersetzten
    /// Aktionen mit ihren EINZELNEN Priors (maskierte Softmax), in
    /// `drafting_actions`-Reihenfolge. Daraus teilt die Wurzel ihr Policy-Ziel
    /// auf ([`push_dice_split`]); die Sammelkante selbst steht in `untried`
    /// bzw. `children` unter ihrem Stellvertreter (der Plattenaktion mit dem
    /// hoechsten Prior). `None` im Bestand.
    dice_members: Option<Vec<(Action, f32)>>,
}

/// Klasse W, par.3b: Name der Baum-Regel fuer die W-Platten, im Lauf-Manifest
/// gemeldet (`lib.rs::engine_config_json`, Feld `dome_dice_tree_rule`).
/// Bedeutung: Sammelkante "Platte legen" mit Zufallsknoten; je Besuch wird
/// neu gewuerfelt, solange der Knoten weniger als `ceil(N^0.5)` Ausgaenge hat
/// (Progressive Widening, [`DICE_OUTCOME_WIDENING_EXPONENT`]), sonst ein
/// vorhandener Ausgang nach Besuchen wiederbesucht; gleiche Wuerfe teilen einen
/// Ausgang; erzwungene Ein-Aktions-Schritte unter dem Pin ohne eigenen Knoten
/// (par.3b1); Policy-Ziel nach Prior auf die Plattenaktions-IDs verteilt.
pub const DOME_DICE_TREE_RULE: &str = "chance_node_single_assigned_plate_forced_pin_steps_policy_split_by_prior";

/// Klasse W, Zufallsknoten im Suchbaum (`PREREG_asymmetric_selfplay.md`
/// par.3b). Interne Kanten-Art statt einer neuen oeffentlichen
/// `Action`-Variante: die Sammelkante lebt nur im Baum, nach aussen (Zugwahl,
/// Policy-Ziel, Records, `action_to_id`, Serialisierung) erscheinen weiter
/// nur echte Aktionen.
#[derive(Debug, Clone, PartialEq, Eq)]
enum DiceNodeKind {
    /// Gewoehnlicher Entscheidungsknoten (Bestand).
    Decision,
    /// Der Knoten hinter der Sammelkante "Platte legen": Zustand = Zustand des
    /// Elternknotens (noch nichts ausgefuehrt), KEIN Netzaufruf, keine
    /// `untried`. Seine Kinder sind die Ausgaenge des Wuerfels; jeder Besuch
    /// wuerfelt neu ([`dice_chance_step`]), sein Wert ist damit der
    /// Besuchsmittelwert ueber die Ausgaenge (Erwartungswert).
    Chance,
    /// Ein Ausgang des Wuerfels: Ziehungen ausgefuehrt, Pin gesetzt, die
    /// Wuerfel-Seite waehlt darunter nur noch den Platz. Schluessel ist der
    /// Wurf selbst (Quelle mit Platte bzw. Tiefe, Rotation, Rueckgabekopf bzw.
    /// -reihenfolge); gleiche Wuerfe teilen sich diesen Knoten.
    Outcome(crate::self_play::DiceRoll),
}

/// FS3: Name der N_min-Regel fuer `own_q_gap`, im Lauf-Manifest gemeldet
/// (`lib.rs::engine_config_json`, Feld `aggr_own_q_gap_n_min_rule`).
/// Bedeutung: N_min = kleinste Besuchszahl unter den Ueberlebenden der
/// letzten Halving-Stufe (= die Finalisten, unter denen die Gumbel-Zugwahl
/// faellt); `own_q_gap` vergleicht nur Wurzelkinder mit mindestens N_min
/// Besuchen.
pub const AGGR_OWN_Q_GAP_N_MIN_RULE: &str = "halving_survivors_min_visits";

impl crate::search_common::SearchNode for Node {
    fn parent(&self) -> Option<usize> { self.parent }
    fn children(&self) -> &[usize] { &self.children }
    fn terminal(&self) -> bool { self.terminal }
}

/// Baut die priorisierte Kandidatenliste (Kind-Aktionen + Priors) für einen
/// Nicht-Terminal-Knoten aus den rohen Netz-Logits + Moon-Head-Scores. Reine
/// Funktion (kein `Net`-Aufruf) — direkt mit synthetischen Logits testbar.
/// Gibt `(sortierte Kandidaten, Basis-Aktionszahl VOR Moon-Order-Expansion)`
/// zurück; letzteres bleibt für den DFS-Solver-Blattwert unverändert.
///
/// `moon_order_variants` (`PREREG_moon_stack_order.md` par.4): `1` = Bestand
/// (Fan-out, siehe unten), `0` = nur die kanonische Restreihenfolge, also
/// genau ein Kandidat je (Farbe, Reihe) wie im Heuristik-Pfad. Bei `1` ist
/// der Ablauf bitidentisch zum Zustand vor dem Knopf -- der Zweig unten wird
/// unveraendert betreten. `2` (par.9, Stufe 3) verhaelt sich HIER exakt wie
/// `0`: die Reihenfolge ist kein Alternativzug mehr, sondern ein
/// Folgeschritt, und wird nach der Zugwahl von [`moon_order_post_search`]
/// bestimmt.
fn build_untried_actions(
    state: &GameState,
    logits: &[f32],
    moon_scores: &[f32; 5],
    skip_cutoff: bool,
    moon_order_variants: u8,
) -> (Vec<(Action, f32)>, usize) {
    let (acts, n, _members) =
        build_untried_actions_dice(state, logits, moon_scores, skip_cutoff, moon_order_variants, None, None);
    (acts, n)
}

/// Test-Einstieg (K2-Abnahmen, `stack_stop_tests.rs`): Wurzel-Priors wie an
/// der Wurzel (`skip_cutoff`), Mond-Scores 0, Bestandsknopf.
#[cfg(test)]
pub(crate) fn untried_priors_for_test(state: &GameState, logits: &[f32]) -> Vec<(Action, f32)> {
    build_untried_actions(state, logits, &[0.0; 5], true, MOON_ORDER_VARIANTS_DEFAULT).0
}

/// Gilt an diesem Zustand die Zusammenfassung der Plattenaktionen zu EINER
/// Kante (Klasse W, `PREREG_asymmetric_selfplay.md` par.3b)? Die Wuerfel-Seite
/// zieht, Drafting, und `self_play::dome_dice_open_state` (Runde 1..4, kein
/// Teilzug offen, kein Pin) -- derselbe Zustandsteil wie beim Ausloeser der
/// echten Partie (`self_play::dome_dice_triggers`). par.5d: `last_round` ist
/// die Rundengrenze der Wuerfelphase (`SearchConfig::dome_dice_last_round`);
/// in spaeteren Runden zieht die W-Seite auch im Baum normal.
pub(crate) fn dome_dice_chance_applies(state: &GameState, dice_side: Option<usize>, last_round: Option<u32>) -> bool {
    dice_side == Some(state.current_player)
        && state.phase == Phase::Drafting
        && crate::self_play::dome_dice_open_state(state, last_round)
}

/// [`build_untried_actions`] mit Klasse W (par.3b): bei
/// [`dome_dice_chance_applies`] werden alle `ChooseDomeSlot`- und
/// `DrawStackPeek`-Kandidaten VOR Sortierung und Cutoff durch EINEN Eintrag
/// ersetzt -- Stellvertreter ist die Plattenaktion mit dem hoechsten Prior
/// (erste bei Gleichstand), Prior = Summe der ersetzten Priors nach der
/// maskierten Softmax (fuer Gumbel an der Wurzel ist `ln` davon genau der
/// logsumexp der ersetzten Logits minus derselben Normierung). Der dritte Wert
/// sind die ersetzten Aktionen mit ihren Einzelpriors (`Node::dice_members`),
/// `None` ohne Zusammenfassung. Bei `dice_side = None` ist der Ablauf
/// unveraendert der Bestand. `dice_last_round`: Rundengrenze der Wuerfelphase
/// (par.5d, `None` = keine).
fn build_untried_actions_dice(
    state: &GameState,
    logits: &[f32],
    moon_scores: &[f32; 5],
    skip_cutoff: bool,
    moon_order_variants: u8,
    dice_side: Option<usize>,
    dice_last_round: Option<u32>,
) -> (Vec<(Action, f32)>, usize, Option<Vec<(Action, f32)>>) {
    let base_actions = drafting_actions(state);
    let n = base_actions.len();
    // Direkter Action→ID-Match statt JSON-Umweg (Performance, externer
    // Hinweis Abschnitt D, 2026-07-20) -- heißester Aufruf in
    // `build_untried_actions` (pro legaler Aktion pro Knoten), siehe
    // `self_play::action_to_id_direct`-Kommentar für die Parität-Absicherung.
    let ids: Vec<usize> = base_actions.iter().map(|a| crate::self_play::action_to_id_direct(state, a)).collect();

    // WICHTIG: Maskierte Softmax NUR über die EINDEUTIGEN legalen Aktions-IDs —
    // exakt wie das Training (masked log_softmax). Mehrere Moon-Order-Varianten
    // derselben Basis-Aktion teilen sich eine ID; würden sie hier dupliziert
    // eingehen, bekäme diese ID fälschlich mehrfaches Gewicht. Seit Baustein B
    // (zweistufiger Kuppel-Suchknoten) ist das die EINZIGE verbleibende
    // ID-Kollabierung -- Kuppel-Slot/Rotation haben jetzt eigene, nicht
    // kollabierte IDs (siehe features.rs::action_to_id), brauchen also keine
    // separate Prior-Faktorisierung mehr.
    let mut unique_ids: Vec<usize> = ids.clone();
    unique_ids.sort_unstable();
    unique_ids.dedup();
    // K2: `policy_logit_for_id` gibt einem 414er-Netz fuer "aufhoeren" (414)
    // das virtuelle Logit; fuer jede andere ID ist es `logits.get(id)` wie bisher.
    let legal_logits: Vec<f32> = unique_ids
        .iter()
        .map(|&id| policy_logit_for_id(state, logits, id))
        .collect();
    let base_probs = softmax(&legal_logits);
    let p_base: HashMap<usize, f32> = unique_ids.into_iter().zip(base_probs).collect();

    // Kandidaten: SmallFactorySun mit ≥2 Restfliesen → alle eindeutigen Moon-
    // Order-Permutationen, Prior = P(Basis) × P(Order | Plackett-Luce). Alle
    // anderen Aktionen unverändert 1:1.
    //
    // `PREREG_moon_stack_order.md` par.4: bei `moon_order_variants == 0` wird
    // der Zweig gar nicht betreten -- jede Aktion faellt in den 1:1-Pfad
    // darunter und behaelt die KANONISCHE Restreihenfolge, die
    // `game::drafting_actions` schon mitbringt (`validation.rs::
    // generate_valid_moves` filtert `sun_tiles` in Fabrik-Reihenfolge). Genau
    // die eine Reihenfolge, die auch der Heuristik-Pfad spielt.
    //
    // par.9 (Stufe 3): `2` faellt in DENSELBEN 1:1-Pfad. Die Bedingung ist
    // deshalb bewusst `== MOON_ORDER_VARIANTS_DEFAULT` und nicht mehr
    // `!= 0` -- nur der Bestandswert `1` faechert auf. Damit ist die
    // Kandidatenzahl bei `2` Zug fuer Zug die von `0`, und der A/B "2 gegen
    // 0" misst die Reihenfolge ALLEIN, ohne Verdraengung im Wurzelfenster.
    let mut acts: Vec<(Action, f32)> = Vec::with_capacity(base_actions.len());
    for (act, id) in base_actions.into_iter().zip(ids.into_iter()) {
        let base_p = *p_base.get(&id).unwrap_or(&0.0);
        if let Action::Stone(m) = &act {
            // Weg A (`PREREG_moon_stack_order.md` par.12.6): spielt diese Seite
            // mit dem eigenen ENTSCHEIDUNGSKNOTEN, gibt es hier nichts
            // aufzufaechern -- alle Permutationen wuerden auf denselben
            // Folgezustand (offener Knoten) fuehren und nur Wurzelbreite
            // fressen. Die Reihenfolge entscheidet dann der Knoten. Bei
            // ausgeschaltetem Tor ist die Bedingung `true` und der Zweig exakt
            // der Bestand.
            if !crate::game::moon_order_node_applies(state, m)
                && moon_order_variants == MOON_ORDER_VARIANTS_DEFAULT
                && m.take.source == TakeSource::SmallFactorySun
                && m.take.moon_order.len() >= 2
            {
                let variants = unique_moon_orders(&m.take.moon_order);
                let pl: Vec<f64> =
                    variants.iter().map(|seq| plackett_luce_prob(moon_scores, seq)).collect();
                let pl_sum: f64 = pl.iter().sum::<f64>().max(1e-12);
                for (seq, p) in variants.into_iter().zip(pl.into_iter()) {
                    let mut mm = m.clone();
                    mm.take.moon_order = seq;
                    acts.push((Action::Stone(mm), base_p * (p / pl_sum) as f32));
                }
                continue;
            }
        }
        acts.push((act, base_p));
    }
    // Klasse W (par.3b): Sammelkante "Platte legen" an der Stelle der ersten
    // Plattenaktion. Nur bei gesetzter Wuerfel-Seite ueberhaupt geprueft.
    let dice_members: Option<Vec<(Action, f32)>> = if dome_dice_chance_applies(state, dice_side, dice_last_round) {
        let members: Vec<(Action, f32)> =
            acts.iter().filter(|(a, _)| crate::self_play::is_dome_plate_action(a)).cloned().collect();
        match acts.iter().position(|(a, _)| crate::self_play::is_dome_plate_action(a)) {
            None => None,
            Some(first_pos) => {
                let sum = members.iter().map(|(_, p)| *p as f64).sum::<f64>() as f32;
                let mut rep = &members[0];
                for m in &members[1..] {
                    if m.1 > rep.1 {
                        rep = m;
                    }
                }
                let rep_action = rep.0.clone();
                acts.retain(|(a, _)| !crate::self_play::is_dome_plate_action(a));
                acts.insert(first_pos.min(acts.len()), (rep_action, sum));
                Some(members)
            }
        }
    } else {
        None
    };
    acts.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    // Policy-Masse-Cutoff: nur den minimalen Präfix behalten, dessen kumulierte
    // Priors POLICY_MASS_CUTOFF erreichen — der Rest (Long Tail) wird verworfen,
    // BEVOR er je ein Kandidat für Widening werden kann. Mindestens 1 Aktion
    // bleibt immer erhalten (auch wenn ihr eigener Prior schon >= Cutoff ist).
    //
    // `skip_cutoff` (externer Bugfix-Hinweis, Fund 4, 2026-07-20): an der
    // WURZEL ausgesetzt (siehe `make_node`s `parent.is_none()`-Aufruf) --
    // Dirichlet-Root-Noise (`build_net_tree`) wird sonst erst NACH diesem
    // Cutoff auf den bereits verkleinerten Präfix gemischt, wodurch Aktionen
    // jenseits der 95%-Masse im Self-Play NIE exploriert werden können (kein
    // AlphaZero-Standardverhalten: Root-Noise soll JEDER legalen Aktion eine
    // Explorations-Chance geben). Nur an der Wurzel relevant -- der
    // Progressive-Widening-Cap (`MAX_ACTIONS + WIDEN_FACTOR·√N`, siehe
    // `build_net_tree`) verhindert weiterhin, dass der Long Tail tatsächlich
    // durchgehend expandiert wird, auch ohne den harten Cutoff hier.
    if skip_cutoff {
        return (acts, n, dice_members);
    }
    let mut cum = 0.0f64;
    let mut keep = acts.len();
    for (i, (_, p)) in acts.iter().enumerate() {
        cum += *p as f64;
        if cum >= POLICY_MASS_CUTOFF {
            keep = i + 1;
            break;
        }
    }
    acts.truncate(keep.max(1));
    (acts, n, dice_members)
}

/// Netz-Value (Tanh, ±1) → Win-Prob [0,1] fuer die perspektivische Blattwert-
/// Skala von `leaf_value` (muss zu `crate::mcts::evaluate`s [0,1]-Skala passen,
/// damit PUCTs Q-Mittelung konsistent bleibt).
fn value_to_win_prob(value: &[f32]) -> f64 {
    let v = value.first().copied().unwrap_or(0.0) as f64;
    (v + 1.0) / 2.0
}

/// P(Sieg) eines Netz-Blatts aus Sicht des am Blatt Ziehenden, Quelle des
/// zweiten Wurzelwerts `root_win_p` ([`Node::win_p_leaf`]).
///
/// Heute (WDL-Kopf, Ausgang `value` = 2 P(Sieg) - 1) ist das `(value + 1) / 2`,
/// also dieselbe Skala wie `root_q`, nur OHNE die Zustands-Korrekturen und die
/// Kalibrierung. UMSTELLPUNKT fuer Ast M V2 (`PREREG_entity_search_generations.md`
/// par.4j "Bauentwurf freigegeben"): dort ist `value` = 2 (0,5 + E[u]) - 1 und
/// KEINE Siegwahrscheinlichkeit; sobald der Netzleser den Zusatzausgang
/// `value_p` (= P(Sieg)) liefert, liest diese Funktion ihn statt `value`. Der
/// Baum muss dafuer nicht umgebaut werden (der Akkumulator `win_p_sum` steht).
fn leaf_win_prob(value: &[f32]) -> f64 {
    value_to_win_prob(value)
}

/// KataGo-Stil geblendete Blattbewertung: mischt `value_head`s Sieg-Wahr-
/// scheinlichkeit mit `points_head`s Punktestand-Prognose. `points` nutzt
/// dieselbe Tanh→[0,1]-Skalierung wie `value` (andere Zielformel, gleiche
/// Skala) — bei fehlendem `points`-Kopf (z.B. ältere ONNX-Checkpoints ohne
/// den Kopf) fällt dies auf reines `value` zurück, kein Panik/Skip nötig.
///
/// Task #28 (`evaluations/PREREG_task28_aggression.md`, "Minimal-invasiver
/// Zuschnitt" Punkt 4): `opp_points` ist der optionale Gegner-Punkte-Kopf
/// (leer bei jedem Netz ohne `opp_points`-ONNX-Output, siehe
/// `net.rs::eval_ex`/`has_opp_head`). Ablauf, drei Stufen:
///   1. `w = points_utility_w() == 0.0` (Default) -> Early-Out, exakt
///      dieselbe Formel wie VOR diesem Task (`POINTS_UTILITY_WEIGHT` bleibt
///      dabei unangetastet als eigener, stehen gelassener toter Pfad -- der
///      aktuell IMMER 0 beitraegt, `legacy_blended` ist also numerisch
///      identisch zu `wr`). Byte-identisches Bestandsverhalten, KEIN
///      zusaetzlicher Rechenpfad.
///   2. `w>0`, aber `opp_points` leer (Legacy-Modell ohne den Kopf) ->
///      verhaelt sich wie `w=0` (einmalige Warnung statt stillem Ignorieren).
///   3. `w>0` UND `opp_points` vorhanden -> `opp_aware_points_utility`
///      (own-minus-lambda_aggr*opp-Blend, siehe dortige Doku für die
///      Skalenkonvention).
///
/// Task #30: `value_to_win_prob(value)` (die reine Netz-Win-Prob `wr`) läuft
/// zusätzlich durch [`calibrate_win_prob`] -- VOR jeder weiteren Verwendung
/// inkl. dieses Blends, siehe dortige Doku. Der Punkte-Term (`pts`/
/// `opp_aware_points_utility`) bleibt bewusst UNKORRIGIERT (andere Skala/
/// Kopf, eigene Kalibrierung wäre ein separates Experiment).
fn blended_leaf_win_prob(value: &[f32], points: &[f32], opp_points: &[f32]) -> f64 {
    blended_leaf_win_prob_with(
        value, points, opp_points, points_utility_w(), aggr_lambda(), value_cal_a(), value_cal_b(),
    )
}

/// Reiner Entscheidungskern von [`blended_leaf_win_prob`], OHNE Env-Var-
/// Zugriff -- nimmt `w`/`lambda_aggr`/`cal_a`/`cal_b` als Parameter statt sie
/// aus dem Prozess-weiten `OnceLock`-Cache (`points_utility_w()`/
/// `aggr_lambda()`/`value_cal_a()`/`value_cal_b()`) zu lesen. Getrennt, damit
/// die VOLLSTAENDIGE Blend-Entscheidungslogik (Early-Out bei `w=0`,
/// Legacy-Fallback bei fehlendem opp-Kopf, echter Blend, Task-#30-Kalibrierung)
/// OHNE die "einmal pro Prozess gecacht"-Falle direkt testbar ist -- diese
/// Getter sind ABSICHTLICH nur einmal pro Prozess lesbar (siehe deren Doku),
/// ein Test, der den Cache nach dem ersten Aufruf per Env-Var umstellen will,
/// kaeme nie an sein Ziel. Gleiches Trennungsmuster wie `net.rs`s
/// `detect_layout`/`combine_layouts`.
fn blended_leaf_win_prob_with(
    value: &[f32],
    points: &[f32],
    opp_points: &[f32],
    w: f64,
    lambda_aggr: f64,
    cal_a: f64,
    cal_b: f64,
) -> f64 {
    // Task #30: Skalen-Korrektur auf `wr`, VOR jeder weiteren Verwendung --
    // `points`/`opp_points` bleiben unkorrigiert (siehe Funktionskommentar).
    let wr = calibrate_win_prob_with(value_to_win_prob(value), cal_a, cal_b);
    if points.is_empty() {
        return wr;
    }
    let pts = value_to_win_prob(points);
    // Alter (toter) KataGo-Blend -- `POINTS_UTILITY_WEIGHT` ist konstant 0.0
    // (siehe dortiger GETESTET-Kommentar), dieser Ausdruck ist also aktuell
    // IMMER numerisch `wr`. Bewusst weiter berechnet (nicht durch `wr`
    // ersetzt), damit die Konstante an dieser Stelle sichtbar referenziert
    // bleibt, falls sie je rekalibriert wird.
    let legacy_blended = (1.0 - POINTS_UTILITY_WEIGHT) * wr + POINTS_UTILITY_WEIGHT * pts;

    if w == 0.0 {
        return legacy_blended;
    }
    if opp_points.is_empty() {
        warn_missing_opp_head_once();
        return legacy_blended;
    }
    let pts_raw = points.first().copied().unwrap_or(0.0) as f64;
    let opp_raw = opp_points.first().copied().unwrap_or(0.0) as f64;
    let u_pts = opp_aware_points_utility(pts_raw, opp_raw, lambda_aggr);
    (1.0 - w) * wr + w * u_pts
}

/// Klasse S (FS1, Bauplan 6.2 Punkt 3): Blattwert AUS SICHT DES STOERERS.
/// `wr_s` ist sein unvermischter (kalibrierter) Siegwert, `pts_s`/`opp_s`
/// sind die Punkte-Koepfe in SEINER Ego-Sicht (tanh-Skala). Dieselben drei
/// Stufen wie [`blended_leaf_win_prob_with`]: `w == 0` -> `wr_s`; fehlt einer
/// der Koepfe -> `wr_s` (einmalige Warnung); sonst
/// `(1-w)*wr_s + w*opp_aware_points_utility(pts_s, opp_s, lambda)`. Reine
/// Funktion, ohne Env und Netz -- direkt testbar.
pub(crate) fn aggressor_blend(wr_s: f64, pts_s: Option<f64>, opp_s: Option<f64>, w: f64, lambda: f64) -> f64 {
    if w == 0.0 {
        return wr_s;
    }
    match (pts_s, opp_s) {
        (Some(p), Some(o)) => (1.0 - w) * wr_s + w * opp_aware_points_utility(p, o, lambda),
        _ => {
            warn_missing_opp_head_once();
            wr_s
        }
    }
}

static WARNED_NO_OPP_HEAD_DISRUPTOR: std::sync::OnceLock<()> = std::sync::OnceLock::new();

/// Einmalige Warnung (Muster [`warn_missing_opp_head_once`]) fuer Modus B der
/// Klasse S: das Netz liefert keinen Gegnerpunkte-Kopf aus Sicht des
/// Stoerers. Die Knoten tragen dann keinen Wert, `disruptor_pick` liefert
/// `None`, und die Zugwahl faellt auf den Bestand zurueck.
fn warn_missing_opp_head_disruptor_once() {
    WARNED_NO_OPP_HEAD_DISRUPTOR.get_or_init(|| {
        eprintln!(
            "⚠️  MOSAIC_AGGR_SIDE_EPS gesetzt (Klasse S, Modus B), aber das Netz liefert keinen \
             Gegnerpunkte-Kopf -- keine Gegnerpunkte im Baum, die Stoerer-Zugwahl faellt auf den \
             Bestand zurueck (PREREG_asymmetric_selfplay.md par.5c)."
        );
    });
}

/// Klasse S, Modus B (par.5c): ein Punkte-Kopfwert (tanh-Skala, Ziel
/// `tanh(total/50)`, engine/py/corpus_dataset.py:1546) zurueck in PUNKTE,
/// `50 * atanh(clamp(x, -0,995, 0,995))` -- dieselbe Ruecktransformation und
/// Klammerung wie [`score_margin_points`].
pub(crate) fn head_to_points(x: f64) -> f64 {
    SCORE_UTILITY_MARGIN_SCALE * x.clamp(-SCORE_UTILITY_M_MAX, SCORE_UTILITY_M_MAX).atanh()
}

/// Klasse S, Modus B (par.5c): Gegnerpunkte des Stoerers `disruptor` an einem
/// Knoten mit Zustand `state`. Ist die Partie zu Ende (`Phase::End`/`Final`),
/// der tatsaechliche Endstand des Gegners (`score_unclamped`, dieselbe Groesse
/// wie das Trainingsziel, corpus_dataset.py:1514); sonst der Kopfwert
/// `opp_head` (Gegner des Stoerers, tanh-Skala) in Punkten. Fehlt der Kopf:
/// einmalige Warnung und `None`. Reine Funktion bis auf die Warnung.
pub(crate) fn disruptor_opp_points(state: &GameState, disruptor: usize, opp_head: Option<f32>) -> Option<f64> {
    if matches!(state.phase, Phase::End | Phase::Final) {
        return Some(f64::from(state.players[1 - disruptor].score_unclamped));
    }
    match opp_head {
        Some(x) => Some(head_to_points(f64::from(x))),
        None => {
            warn_missing_opp_head_disruptor_once();
            None
        }
    }
}

// ── K1: saettigende, re-zentrierte Margen-Utility im Blattwert ─────────────
// PREREG_saturating_score_utility.md par.14 (registriert 2026-09-03, VOR dem
// Bau). Formel:
//     x  = 50*atanh(clamp(p_own)) - 50*atanh(clamp(p_opp))   (Punkte, ego)
//     x0 = dieselbe Rechnung an der Wurzel, einmal je Suche
//     u  = c * (2/pi) * atan((x - x0) / b)                    in [-c, +c]
//     U  = clamp(wr + u, 0, 1)                                (K1-A, Klammerung)
// `u` ist antisymmetrisch um `x0`: ein Blatt, das genau die Wurzelerwartung
// haelt, bekommt `u = 0` und damit exakt den heutigen Blattwert. Der Term
// wirkt NUR auf netzbewertete Blaetter (`node_from_net_outputs`); der
// Round-5-Anker (`round5_anchor.rs`) und `POINTS_UTILITY_WEIGHT`/Task-#28-`w`
// bleiben unberuehrt (Waechter 1 und 2, par.10).

/// Referenzsetzung `b = 20` Punkte (par.14.5 Punkt 2, Nutzer 2026-09-03).
pub const SCORE_UTILITY_B_DEFAULT: f64 = 20.0;
/// Punkte je tanh-Einheit der Punkte-Koepfe -- dieselbe Ruecktransformation
/// wie `tools/r5_value_calibration.py::points_to_pts` (`50 * atanh(p)`).
pub const SCORE_UTILITY_MARGIN_SCALE: f64 = 50.0;
/// Klammerung vor `atanh` (par.14.1): 0,995 entspricht |Marge| ~150 Punkten,
/// jenseits jedes Endstands; der Anteil geklammerter Blaetter wird gezaehlt.
pub const SCORE_UTILITY_M_MAX: f64 = 0.995;

static SCORE_UTILITY_LEAVES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static SCORE_UTILITY_MARGIN_CLAMPED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static SCORE_UTILITY_UNIT_CLAMPED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static WARNED_NO_HEADS_SCORE_UTILITY: std::sync::OnceLock<()> = std::sync::OnceLock::new();

/// Einmalige Warnung (Muster `warn_missing_opp_head_once`): `c != 0`
/// konfiguriert, aber das Netz hat keinen `points`- oder `opp_points`-Kopf
/// -- der Term ist dann aus (`u = 0`), kein stilles Ignorieren.
fn warn_missing_heads_score_utility_once() {
    WARNED_NO_HEADS_SCORE_UTILITY.get_or_init(|| {
        eprintln!(
            "⚠️  MOSAIC_SCORE_UTILITY_C != 0 gesetzt, aber das geladene Netz hat keinen \
             points- oder opp_points-Kopf -- Margen-Utility aus (u = 0, \
             PREREG_saturating_score_utility.md par.14.3)."
        );
    });
}

/// Punktemarge `x` eines Blatts aus Punkte- und Gegnerpunkte-Kopf (beide
/// tanh-Skala, EGO-perspektivisch wie die Koepfe selbst), in Punkten.
/// Rueckgabe `(x, geklammert)`; `None`, wenn einer der Koepfe fehlt.
pub(crate) fn score_margin_points(points: &[f32], opp_points: &[f32]) -> Option<(f64, bool)> {
    let p_own = *points.first()? as f64;
    let p_opp = *opp_points.first()? as f64;
    let clamped = p_own.abs() > SCORE_UTILITY_M_MAX || p_opp.abs() > SCORE_UTILITY_M_MAX;
    let own = SCORE_UTILITY_MARGIN_SCALE * p_own.clamp(-SCORE_UTILITY_M_MAX, SCORE_UTILITY_M_MAX).atanh();
    let opp = SCORE_UTILITY_MARGIN_SCALE * p_opp.clamp(-SCORE_UTILITY_M_MAX, SCORE_UTILITY_M_MAX).atanh();
    Some((own - opp, clamped))
}

/// Reiner Term `u = c * (2/pi) * atan((x - x0) / b)` -- ohne Zustand, ohne
/// Env, direkt testbar (`u(x0) = 0`, Antisymmetrie, Saettigung bei `|c|`).
pub(crate) fn score_utility_term(x: f64, x0: f64, c: f64, b: f64) -> f64 {
    c * std::f64::consts::FRAC_2_PI * ((x - x0) / b).atan()
}

/// Wendet K1 auf den Blattwert `[Spieler 0, Spieler 1]` an. `points`/
/// `opp_points` sind die Rohausgaben des MOVER-Passes (ego zu
/// `state.current_player`); die Marge wird auf die absolute Perspektive
/// (Spieler 0 minus Spieler 1) gedreht, damit sie mit `x0` (ebenfalls
/// absolut, siehe `with_root_margin`) vergleichbar ist. Nullsummen-Additiv
/// wie das Floor-Shaping, danach Klammerung auf [0, 1] (K1-A). Bei
/// fehlendem `x0` oder fehlenden Koepfen: unveraendert.
fn apply_score_utility(
    mut v: [f64; 2],
    state: &GameState,
    points: &[f32],
    opp_points: &[f32],
    cfg: &SearchConfig,
) -> [f64; 2] {
    let Some(x0) = cfg.score_utility_root_margin else {
        return v;
    };
    let Some((x_ego, margin_clamped)) = score_margin_points(points, opp_points) else {
        warn_missing_heads_score_utility_once();
        return v;
    };
    let x_abs = if state.current_player == 0 { x_ego } else { -x_ego };
    let u = score_utility_term(x_abs, x0, cfg.score_utility_c, cfg.score_utility_b);
    let raw0 = v[0] + u;
    let raw1 = v[1] - u;
    let unit_clamped = !(0.0..=1.0).contains(&raw0) || !(0.0..=1.0).contains(&raw1);
    SCORE_UTILITY_LEAVES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if margin_clamped {
        SCORE_UTILITY_MARGIN_CLAMPED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    if unit_clamped {
        SCORE_UTILITY_UNIT_CLAMPED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    v[0] = raw0.clamp(0.0, 1.0);
    v[1] = raw1.clamp(0.0, 1.0);
    v
}

/// Setzt `x0` fuer die laufende Suche aus dem Wurzel-Forecast
/// (`Node::points_forecast`/`opp_points_forecast`, ego zum Wurzelspieler,
/// hier auf absolut gedreht). Bei `c == 0` wird die Config UNVERAENDERT
/// kopiert (`x0` bleibt `None`): kein Rechenpfad, byte-identisch. Fehlt ein
/// Kopf, bleibt `x0` `None` und der Term ist fuer die ganze Suche aus (die
/// Warnung faellt dann am ersten Blatt).
fn with_root_margin(cfg: &SearchConfig, root: &Node) -> SearchConfig {
    if cfg.score_utility_c == 0.0 {
        return *cfg;
    }
    let margin = match (root.points_forecast, root.opp_points_forecast) {
        (Some(p), Some(o)) => score_margin_points(&[p], &[o])
            .map(|(x, _)| if root.state.current_player == 0 { x } else { -x }),
        _ => None,
    };
    SearchConfig { score_utility_root_margin: margin, ..*cfg }
}

// ── Variante B am Suchblatt: Kontext, Zaehler, Blattwert ─────────────────────

/// Setzt den Pro-Suche-Kontext der Variante B (par.4.2): Betrachter =
/// Wurzelspieler, Salz = GENAU EINE Zahl aus dem Suchstrom.
///
/// Bei ausgeschaltetem Knopf gibt sie `*cfg` unveraendert zurueck und zieht
/// KEINE Zufallszahl -- das ist die halbe Bitidentitaets-Zusage (die andere
/// Haelfte ist der unbetretene Zweig in [`make_node`]). Bei eingeschaltetem
/// Knopf verschiebt sich der Hauptstrom um genau EINEN Zug, dieselbe Bauform
/// wie bei [`moon_order_post_search`].
///
/// Warum das Salz NICHT je Blatt gezogen wird: sonst haengt die Fuellung daran,
/// wie viele Blaetter die Suche vorher besucht hat -- Pfadabhaengigkeit, und in
/// einem gepaarten A/B ziehen die Arme verschiedene Stichproben (par.4.2, die
/// Tabelle "Mit stellungsgebundenem Seed").
fn with_round_transition_leaf_context<R: Rng + ?Sized>(
    cfg: &SearchConfig,
    root_player: usize,
    rng: &mut R,
) -> SearchConfig {
    if cfg.round_transition_leaf != ROUND_TRANSITION_LEAF_ON {
        return *cfg;
    }
    let salt: u64 = rng.random();
    SearchConfig {
        round_transition_leaf_ctx: Some(RoundTransitionLeafCtx { viewer: root_player, salt }),
        ..*cfg
    }
}

// DIAGNOSE-ZAEHLER der Variante B (par.5 Schritt 1: "wie oft ein pseudo-
// terminales Blatt ueberhaupt erreicht wird -- ist der Anteil klein, ist auch
// der Effekt klein"). Drei Zahlen, thread-lokal, Muster `MOON_ORDER_DIAG`:
//   0 `leaves`    -- Blaetter, die der NETZ-Blattpfad bewertet hat
//   1 `pseudo`    -- davon pseudo-terminal (Phase nicht mehr Drafting)
//   2 `applied`   -- davon mit wirklich ausgefuehrtem Rundenuebergang
// Der Anteil aus par.5 ist `pseudo / leaves`, die Wirksamkeit `applied / pseudo`
// (die Differenz sind Runde-5-Blaetter und Abbrueche des Loesers).
//
// Kosten bei ausgeschaltetem Knopf: KEINE. Alle drei Zaehlungen liegen hinter
// dem Knopf-Vergleich in `round_transition_leaf_value`, der Zweig bleibt bei
// `round_transition_leaf == 0` unbetreten.
thread_local! {
    static RT_LEAF_DIAG: std::cell::Cell<(u64, u64, u64)> = const { std::cell::Cell::new((0, 0, 0)) };
}

/// Liest die Zaehler aus und setzt sie zurueck: `(leaves, pseudo, applied)`.
/// Zuruecksetzen gehoert dazu, damit die Zahlen einer Partie gehoeren und nicht
/// dem Thread seit Prozessstart (`take_moon_order_diag`-Begruendung).
pub fn take_round_transition_leaf_diag() -> (u64, u64, u64) {
    RT_LEAF_DIAG.with(|c| c.replace((0, 0, 0)))
}

/// Blattwert der Variante B, oder `None` = Bestandspfad.
///
/// `None` kommt in vier Faellen: Knopf aus (erste Zeile, kein Zaehler, kein
/// Netzaufruf, bitidentisch), Blatt nicht pseudo-terminal, kein Pro-Suche-
/// Kontext, oder der Uebergang ist nicht ausfuehrbar (Runde 5, Phase nicht
/// Tiling, Loeser-Abbruch -- siehe `round_transition::round_transition_leaf_state`).
///
/// Der Netzaufruf ist DERSELBE wie im Bestandspfad des heutigen
/// `ROUND_TRANSITION_SAMPLING`-Zweigs ([`net_leaf_eval`] auf dem Value-Netz,
/// falls hybrid) -- EIN Aufruf, kein Mittel (par.9: "EINE gezogene
/// Neubefuellung und EIN Netzaufruf").
fn round_transition_leaf_value(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: &GameState,
    terminal: bool,
    search_config: &SearchConfig,
) -> Option<[f64; 2]> {
    if search_config.round_transition_leaf != ROUND_TRANSITION_LEAF_ON {
        return None;
    }
    RT_LEAF_DIAG.with(|c| {
        let (l, p, a) = c.get();
        c.set((l + 1, p + u64::from(terminal), a));
    });
    if !terminal {
        return None;
    }
    let ctx = search_config.round_transition_leaf_ctx?;
    let next =
        crate::round_transition::round_transition_leaf_state(state, ctx.viewer, ctx.salt)?;
    RT_LEAF_DIAG.with(|c| {
        let (l, p, a) = c.get();
        c.set((l, p, a + 1));
    });
    // E1: der Einpass-Knopf DIESER Seite, nicht der Env-Default -- dieses
    // Blatt gehoert zur Suche und muss konsumieren wie jedes andere.
    Some(net_leaf_eval_with(net_value.unwrap_or(net_policy), &next, search_config.single_pass_other_val))
}

/// Snapshot `(blaetter, marge_geklammert, einheit_geklammert)` der K1-Zaehler
/// (par.14.1/14.2: "Anteil geklammerter Blaetter wird gezaehlt und
/// berichtet"). Muster `denial_tiebreak_stats`.
pub fn score_utility_stats() -> (u64, u64, u64) {
    (
        SCORE_UTILITY_LEAVES.load(std::sync::atomic::Ordering::Relaxed),
        SCORE_UTILITY_MARGIN_CLAMPED.load(std::sync::atomic::Ordering::Relaxed),
        SCORE_UTILITY_UNIT_CLAMPED.load(std::sync::atomic::Ordering::Relaxed),
    )
}

/// Setzt die drei K1-Zaehler zurueck (Muster `reset_denial_tiebreak_stats`).
pub fn reset_score_utility_stats() {
    SCORE_UTILITY_LEAVES.store(0, std::sync::atomic::Ordering::Relaxed);
    SCORE_UTILITY_MARGIN_CLAMPED.store(0, std::sync::atomic::Ordering::Relaxed);
    SCORE_UTILITY_UNIT_CLAMPED.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// Verschraenkung (Weg V, `net_batcher.rs`): versucht `feats`s EINZELNE Zeile
/// ueber den fuer `net` registrierten Sammel-Faden auszuwerten (4-Tupel,
/// gleicher Vertrag wie `Net::eval`) statt ueber `Net::eval` direkt. `None`
/// faellt auf den bestehenden synchronen Pfad zurueck (kein registrierter
/// Sammel-Faden fuer dieses Netz -- Knopf aus ODER `ensure_batcher_for` nie
/// aufgerufen -- oder ein Fehler im Rundlauf). Braucht keinen
/// `points_utility_w()`-Wächter wie [`try_batched_pair_ex`] unten: `Net::eval`
/// kennt `opp_points` von vornherein nicht, der Vertrag ist also IMMER
/// deckungsgleich mit dem, was der Sammel-Faden liefert.
fn try_batched_single_eval(
    net: &Net,
    feats: &[f32],
) -> Option<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>)> {
    let batcher = crate::net_batcher::lookup(net)?;
    let mut rows = batcher.eval_rows(&[feats]).ok()?;
    // Der Sammel-Faden liefert seit dem Ownership-Verbraucher Teil 1 sechs
    // Spalten; dieser Aufrufer (`drafting_action_priors`) braucht nur den
    // `Net::eval`-4-Tupel-Vertrag und verwirft die beiden Aux-Koepfe --
    // dort gibt es keinen Blattwert, in den ein Shift eingehen koennte.
    let (policy, value, moon, points, _opp, _own) = rows.remove(0);
    Some((policy, value, moon, points))
}

/// Verschraenkung (Weg V, `net_batcher.rs`): versucht `feats_a`/`feats_b`
/// (Mover-/geflippte Perspektive) ueber den fuer `net` registrierten
/// Sammel-Faden auszuwerten (zwei Zeilen desselben logischen Aufrufs, siehe
/// `Batcher::eval_rows`) statt ueber `Net::eval_pair_ex` direkt -- NUR
/// sicher, wenn der `opp_points`-Kopf ohnehin unbeobachtet bleibt
/// (`points_utility_w()==0.0`, Task #28 Default), weil der Sammel-Faden
/// intern `Net::eval_batch` aufruft (4-Tupel, KEIN `opp_points`). Liefert in
/// diesem Fall `opp_points`/`o_opp_points` als LEERE Vecs zurueck -- exakt
/// die etablierte "kein Kopf"-Konvention (`eval_ex`-Doku), mit der
/// `blended_leaf_win_prob` bei `w==0.0` ohnehin nie in Beruehrung kommt
/// (frueher Ausstieg VOR jedem `opp_points`-Zugriff, siehe dortiger Code).
/// `None` (Knopf aus, `w>0`, kein registrierter Sammel-Faden, oder ein
/// Fehler im Rundlauf) faellt auf den bestehenden synchronen Pfad zurueck --
/// der Aufrufer bleibt dadurch UNVERAENDERT lauffaehig, egal was hier passiert.
///
/// Ownership-Verbraucher Teil 1: der Sammel-Faden liefert seit der
/// Verdrahtung SECHS Spalten je Zeile, `ownership` kommt also auch ueber
/// diesen Pfad durch (frueher waere hier still ein leerer Kopf entstanden).
/// Der Misch-Waechter bleibt in der Absicht unangetastet (seit 2026-10-03 auf
/// das `w` der suchenden Seite umgestellt, siehe unten) -- siehe
/// `net_batcher.rs`-Modulkommentar "Was NICHT Teil dieser Datei ist".
///
/// Review-Befund #11 (`evaluations/review/code_review_2026-09-26_verification.md`,
/// 2026-10-01 behoben): bis dahin gab diese Funktion `opp_points` als LEERE
/// Vecs zurueck, obwohl der Sammel-Faden die Spalte fuellt
/// (`net_batcher.rs::collector_loop` ruft `eval_batch_ex`; der Test
/// `batcher_eval_rows_matches_direct_eval_batch` prueft sie gegen den
/// Direktaufruf). `make_node` liest daraus `opp_points_forecast` (K1-Marge,
/// Denial-Stichentscheid) -- unter Verschraenkung sah die Suche also still
/// "kein Kopf", ohne Verschraenkung den Kopf. Jetzt reicht
/// [`split_batched_pair`] alle sechs Spalten durch. Bei Knopf aus (Default)
/// wird diese Stelle nie erreicht (`lookup` liefert `None`): byte-identisch.
///
/// Zweite Haelfte von Review #11 (2026-10-03, Klasse S): der Waechter prueft
/// das `w` der SUCHENDEN SEITE (`blend_w`, aus
/// [`SearchConfig::effective_blend_w`]), nicht mehr allein das prozessweite.
/// Seit dem Seiten-Blend kann eine Suche mischen, obwohl der Prozesswert 0 ist
/// (Stoerer-Seite), und eine andere Suche im selben Prozess ungemischt bleiben.
/// Bestand (`aggr_player == None`): `blend_w == points_utility_w()`, derselbe
/// Waechter wie vorher. Die SearchConfig-freien Aufrufer
/// ([`net_leaf_eval_with`]) mischen immer prozessweit und reichen genau
/// diesen Wert.
#[allow(clippy::type_complexity)]
fn try_batched_pair_ex(
    net: &Net,
    feats_a: &[f32],
    feats_b: &[f32],
    blend_w: f64,
) -> Option<(
    (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>),
    (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>),
)> {
    if !batched_pair_allowed(blend_w) {
        return None;
    }
    let batcher = crate::net_batcher::lookup(net)?;
    let rows = batcher.eval_rows(&[feats_a, feats_b]).ok()?;
    split_batched_pair(rows)
}

/// Waechter von [`try_batched_pair_ex`] als reine Funktion: der Sammel-Faden
/// wird nur benutzt, wenn die suchende Seite am Blatt NICHT mischt
/// (`blend_w == 0`). Strenger als noetig (der Faden reicht `opp_points` seit
/// Review #11 durch), aber unveraendert in der Absicht: Task #28 unter
/// Verschraenkung ist nie gemessen (`net_batcher.rs`-Modulkommentar).
fn batched_pair_allowed(blend_w: f64) -> bool {
    blend_w == 0.0
}

/// Zerlegt die Antwort des Sammel-Faden fuer EIN Mover-/Gegner-Paar in die
/// beiden 6-Tupel, ALLE Spalten unveraendert (Review #11). `None`, wenn nicht
/// genau zwei Zeilen kamen -- der Aufrufer faellt dann auf den synchronen Pfad
/// zurueck (defensiv; `Batcher::eval_rows` liefert bei `Ok` je Eingabezeile
/// genau eine Antwort, `net_batcher.rs::eval_rows`).
#[allow(clippy::type_complexity)]
fn split_batched_pair(
    rows: Vec<(Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>)>,
) -> Option<(
    (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>),
    (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>),
)> {
    if rows.len() != 2 {
        return None;
    }
    let mut it = rows.into_iter();
    let a = it.next()?;
    let b = it.next()?;
    Some((a, b))
}

/// Netz-Blattwert für `state`: unabhängige Pro-Spieler-Werte. Das Netz liefert
/// einen EGO-perspektivischen Wert (die Input-Features hängen von
/// `state.current_player` ab, siehe features.rs/state_to_tensor) — für den
/// jeweils ANDEREN Spieler braucht es deshalb einen zweiten Forward-Pass mit
/// geflipptem `current_player`, nicht einfach `1-wert`. Extrahiert aus
/// `make_node` (dort weiterhin für den `terminal==false`-Pfad genutzt,
/// unverändert), zusätzlich von `round_transition`-Aufrufstellen (Sampling
/// über Runden-Neubefüllungen, siehe `round_transition.rs`) wiederverwendet,
/// da beide denselben Netz-Blattwert brauchen.
///
/// E1 (`PREREG_evaluator_pretests.md` par.5a): diese SearchConfig-freie Form
/// nimmt den Einpass-Knopf aus der Umgebung ([`single_pass_other_val_env`]).
/// Sie bedient die Label-Pfade (TD-Bootstrap, Rueckgabe-Bewertung); die Suche
/// selbst ruft [`net_leaf_eval_with`] mit dem Feld ihrer Seite.
pub(crate) fn net_leaf_eval(net: &Net, state: &GameState) -> [f64; 2] {
    net_leaf_eval_with(net, state, single_pass_other_val_env())
}

// Testzaehler fuer den geflippten zweiten Vorwaertspass (E1). Nur im
// Test-Bau vorhanden; im Produktionsbau ist `note_other_pass` leer und der
// Pfad unveraendert. Thread-lokal wie `MOON_ORDER_DIAG`, damit parallel
// laufende Tests sich nicht gegenseitig zaehlen.
#[cfg(test)]
thread_local! {
    static OTHER_PASS_CALLS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

#[inline(always)]
fn note_other_pass() {
    #[cfg(test)]
    OTHER_PASS_CALLS.with(|c| c.set(c.get() + 1));
}

#[cfg(test)]
fn take_other_pass_calls() -> u64 {
    OTHER_PASS_CALLS.with(|c| c.replace(0))
}

/// [`net_leaf_eval`] mit AUSDRUECKLICHEM E1-Knopf `single_pass`
/// (`SearchConfig::single_pass_other_val` der suchenden Seite). `false` ist
/// der Bestand, Zeile fuer Zeile.
pub(crate) fn net_leaf_eval_with(net: &Net, state: &GameState, single_pass: bool) -> [f64; 2] {
    let feats = crate::profiling::timed(crate::profiling::note_features_ns, || {
        crate::features::features_for_net(net, state)
    });
    // Paket 1 (Inferenz-Batching, 2026-07-22): bei `single_pass=false`
    // braucht dieser Aufruf ohnehin ZWEI Forward-Pässe (Mover-/geflippte
    // Perspektive) -- `Net::eval_pair` fasst sie zu einem Batch=2-Aufruf
    // zusammen statt zwei sequenzieller Batch=1-Aufrufe zu bezahlen (Parität
    // siehe `net.rs::eval_pair_matches_two_single_evals`). Bei `true` entfällt
    // der zweite Pass ohnehin (reines `eval`, unverändert).
    // Ownership-Verbraucher Teil 1: die Ownership-Karte des MOVER-Passes
    // deckt BEIDE Spieler ab (`[0:36]` ich, `[36:72]` Gegner, ego-
    // perspektivisch -- `neural_net.py:1825-1840`), der geflippte Pass wird
    // dafuer also nicht gebraucht.
    let (mover_val, other_val, own_map) = if single_pass {
        // Task #81: Batch=1 (ein einzelner Forward-Pass) -- fuer die Amdahl-
        // Aufteilung des geplanten GPU-Batchers (Task #82).
        // Task #28: `eval_ex` statt `eval` -- liest zusaetzlich den optionalen
        // `opp_points`-Kopf (leerer Vec bei jedem Netz ohne den Kopf, siehe
        // `net.rs::eval_ex`-Doku), sonst BYTE-IDENTISCH (gleiche Extraktion
        // der ersten vier Ausgaben).
        let (_logits, value, _moon, points, opp_points, ownership) =
            crate::profiling::timed_net_eval(1, || {
                net.eval_ex(&feats).unwrap_or_else(|_| {
                    note_net_eval_failure(); // A1
                    (vec![0.0; NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new())
                })
            });
        let mv = blended_leaf_win_prob(&value, &points, &opp_points);
        (mv, 1.0 - mv, ownership)
    } else {
        crate::profiling::note_gamestate_clone();
        note_other_pass();
        let mut flipped = state.clone();
        flipped.current_player = 1 - state.current_player;
        let other_feats = crate::features::features_for_net(net, &flipped);
        // Task #81: Batch=2 (`eval_pair` buendelt Mover+Gegner-Pass). Task #28:
        // `eval_pair_ex` (siehe Kommentar oben zu `eval_ex`). Weg V
        // (Verschraenkung, `net_batcher.rs`): `try_batched_pair_ex` versucht
        // ZUERST den registrierten Sammel-Faden -- `None` (Knopf aus ist der
        // Default) faellt byte-identisch auf den bisherigen synchronen
        // `eval_pair_ex`-Aufruf zurueck.
        let (
            (_logits, value, _moon, points, opp_points, ownership),
            (_o_logits, o_value, _o_moon, o_points, o_opp_points, _o_ownership),
        ) = match try_batched_pair_ex(net, &feats, &other_feats, points_utility_w()) {
            Some(pair) => pair,
            None => crate::profiling::timed_net_eval(2, || {
                net.eval_pair_ex(&feats, &other_feats).unwrap_or_else(|_| {
                    note_net_eval_failure(); // A1
                    (
                        (vec![0.0; NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()),
                        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()),
                    )
                })
            }),
        };
        (
            blended_leaf_win_prob(&value, &points, &opp_points),
            blended_leaf_win_prob(&o_value, &o_points, &o_opp_points),
            ownership,
        )
    };
    if !single_pass {
        record_perspective_divergence(state.round_number, mover_val, other_val);
    }
    let raw = if state.current_player == 0 { [mover_val, other_val] } else { [other_val, mover_val] };
    // Task #78 (v12c Shrinkage) -- NACH blended_leaf_win_prob; `net_leaf_eval`
    // kennt weder die Floor- noch die Plattenshaping-Korrektur (die leben nur
    // in `make_node`), also gibt es hier dazu keine "vor/nach"-Reihenfolge zu
    // wahren. Das Wertungsplatten-EGO-Shaping (siehe dortiger Modul-Kommentar)
    // ist bewusst HIER zusaetzlich verdrahtet (nicht nur in `make_node`) --
    // es ist eine reine State-Funktion ohne Baum-/Elternknoten-Bezug, gilt
    // also unveraendert fuer jeden `net_leaf_eval`-Aufrufer (Chance-Node-
    // Sampling in `round_transition_deep.rs`/`self_play.rs` eingeschlossen),
    // NACH der Shrinkage (analog zur Floor-/Platten-Reihenfolge in
    // `make_node`: Shrinkage daempft nur den rohen Netzwert, die danach
    // angewendeten State-Korrekturen bleiben ungedaempft). Freischalt-Shaping
    // (siehe dortiger Modul-Kommentar) NACH dem Wertungsplatten-EGO-Shaping,
    // gleiche Begruendung.
    // `apply_unlock_shaping` NICHT mehr hier: der Spezialfeld-Anteil steckt seit
    // 2026-08-11 IM `apply_scoring_shaping`-Term (ein Gewicht fuer alle acht
    // Kriterien). Ein zweiter Aufruf wuerde ihn doppelt zaehlen.
    //
    // Ownership-Verbraucher Teil 1 (`PREREG_ownership_consumer.md` §2) NACH
    // dem Heuristik-Pol: derselbe Rechen-Ort, dieselbe Shift-Form, aber der
    // ANDERE Pol (Netz-Prognose statt Ist-Fortschritt). Bei
    // `MOSAIC_OWNERSHIP_W` ungesetzt (Default 0,0) exakte Identitaet --
    // `apply_ownership_shaping` steigt VOR jeder Rechnung aus.
    apply_ownership_shaping(
        apply_scoring_shaping(apply_value_shrink(raw, state.round_number), state),
        state,
        &own_map,
    )
}

/// Netz-Policy-Priors für `state`: EIN Forward-Pass, wiederverwendet
/// `build_untried_actions`s bestehende Prior-Sortierung/POLICY_MASS_CUTOFF-
/// Kappung/Moon-Order-Expansion unverändert (dieselbe Logik, die `make_node`
/// für die PUCT-Baumexpansion nutzt). Für `round_transition_deep.rs`s
/// Zwischenrunden-Zugwahl (`choose_drafting_action_pruned`) gedacht — dort
/// wird `priors` als generische Closure erwartet (kein `&Net` direkt), damit
/// Tests eine synthetische Closure ohne ONNX-Fixture übergeben können; dies
/// ist der dünne Produktions-Wrapper dafür. Liefert eine leere Liste bei
/// `terminal`-Zuständen (kein Policy-Kopf-Bedarf außerhalb Drafting).
pub(crate) fn drafting_action_priors(net: &Net, state: &GameState) -> Vec<(Action, f32)> {
    drafting_action_priors_with(net, state, false)
}

/// Klasse W, Quellenregel `prior_tempered` (`PREREG_asymmetric_selfplay.md`
/// par.5d3 Punkt 2): die Priors der Plattenaktionen (`ChooseDomeSlot`,
/// `DrawStackPeek`) am Zustand, aus EINEM Forward-Pass, OHNE Masse-Cutoff
/// (wie die Sammelkante im Baum ihre `dice_members` vor dem Cutoff sammelt;
/// sonst bekaeme eine seltene Platte Gewicht 0). Nur von
/// `self_play::apply_forced_dome_move` bei Temperatur > 0 aufgerufen.
pub(crate) fn dome_plate_priors(net: &Net, state: &GameState) -> Vec<(Action, f32)> {
    drafting_action_priors_with(net, state, true)
        .into_iter()
        .filter(|(a, _)| crate::self_play::is_dome_plate_action(a))
        .collect()
}

/// Rumpf von [`drafting_action_priors`] mit `skip_cutoff` (Bestand: `false`).
fn drafting_action_priors_with(net: &Net, state: &GameState, skip_cutoff: bool) -> Vec<(Action, f32)> {
    if state.phase != Phase::Drafting {
        return Vec::new();
    }
    let feats = crate::profiling::timed(crate::profiling::note_features_ns, || {
        crate::features::features_for_net(net, state)
    });
    // Task #81: Batch=1. Weg V (Verschraenkung, `net_batcher.rs`):
    // `try_batched_single_eval` versucht ZUERST den registrierten
    // Sammel-Faden -- `None` (Knopf aus ist der Default) faellt
    // byte-identisch auf den bisherigen synchronen `eval`-Aufruf zurueck.
    let (logits, _value, moon, _points) = match try_batched_single_eval(net, &feats) {
        Some(row) => row,
        None => crate::profiling::timed_net_eval(1, || {
            net.eval(&feats).unwrap_or_else(|_| {
                note_net_eval_failure(); // A1
                (vec![0.0; NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new())
            })
        }),
    };
    let mut moon_scores = [0f32; 5];
    for (i, s) in moon.iter().take(5).enumerate() {
        moon_scores[i] = *s;
    }
    // `PREREG_moon_stack_order.md` par.4: BEWUSST der Default (Fan-out an),
    // kein Spec-Feld. Dieser Wrapper bedient die TD-Bootstrap-Rollouts
    // (`round_transition_deep::continue_through_round{2,3,4}`), die LABELS
    // erzeugen und keine Zuege; sie fuehren keine `SearchConfig` mit. par.4
    // nennt als Wirkort des Knopfs die Expansion des Suchbaums, und die
    // sitzt in `node_from_net_outputs`.
    build_untried_actions(state, &logits, &moon_scores, skip_cutoff, MOON_ORDER_VARIANTS_DEFAULT).0
}

/// Erzeugt einen Knoten: Netz-Forward → Child-Priors (untried) + Blattwert
/// (per `ACTIVE_LEAF`: DFS-Solver oder Netz-Value).
///
/// Task #88 (Hybrid-Suche, kausaler Kopf-Test): `net_value` erlaubt ein
/// ZWEITES Netz für Blattwerte (Value+Points), waehrend `net_policy` weiter
/// die Priors (Policy-Logits) UND die Moon-Order (`moon`, policy-artig)
/// liefert -- siehe Modul-weite Erklaerung bei `net_search_drafting_action_
/// hybrid`. `net_value = None` (alle bisherigen Aufrufstellen) heisst
/// "gleiches Netz fuer beides" -- intern per `std::ptr::eq`-Kurzschluss
/// GENAU der alte Einzel-Netz-Codepfad (ein `eval`/`eval_pair`-Aufruf liefert
/// Policy UND Value zusammen), damit dieser Fall BYTE-IDENTISCH zum
/// Vor-Task-#88-Verhalten bleibt (Paritätstest siehe Testmodul unten:
/// `hybrid_search_with_equal_nets_matches_plain_search`). Nur wenn
/// `net_value` auf ein ANDERES Netz zeigt, greift der separate Hybrid-Pfad
/// (ein Batch=1-Policy-Pass + ein eigener Value-Pass/-Paar).
fn make_node<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: GameState,
    parent: Option<usize>,
    parent_state: Option<&GameState>,
    action: Option<Action>,
    prior: f32,
    player_who_acted: usize,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Node {
    let terminal = state.phase != Phase::Drafting;
    // `points` fließt bei ACTIVE_LEAF=Net jetzt in `blended_leaf_win_prob` mit
    // ein (KataGo-Stil Score-Utility, siehe `POINTS_UTILITY_WEIGHT`-Kommentar).
    //
    // Paket 1 (Inferenz-Batching, 2026-07-22): bei ACTIVE_LEAF=Net UND
    // `search_config.single_pass_other_val=false` (E1-Knopf aus, Bestand)
    // braucht dieser Knoten ohnehin einen zweiten
    // Forward-Pass für `other_val` (geflippte Perspektive, siehe weiter unten)
    // -- `Net::eval_pair` fasst Mover- und Gegner-Pass zu EINEM Batch=2-
    // ONNX-Aufruf zusammen statt zwei sequenzieller Batch=1-Aufrufe (Parität
    // siehe `net.rs::eval_pair_matches_two_single_evals`). Policy-Logits/
    // Moon-Scores werden nur aus dem Mover-Pass gebraucht -- die geflippte
    // Perspektive dient ausschließlich `other_val`, siehe `other_pass` unten.
    //
    // Task #11 Phase 2 (M3.5): Feature-Erzeugung läuft PRO NETZ
    // (`crate::features::features_for_net`), nicht mehr global VOR der
    // Verzweigung -- im Hybrid-Pfad (`same_net=false`) können `net_policy`
    // und `net_value` unterschiedliche Layouts haben (z.B. ein 2D- und ein
    // flaches Modell im selben Vergleich), ein einzelner geteilter
    // Feature-Puffer wäre für mindestens eines der beiden Netze falsch.
    // E1 (`PREREG_evaluator_pretests.md` par.5a): der Knopf DIESER Seite
    // entscheidet, ob der geflippte Pass ueberhaupt laeuft. Bei `true` faellt
    // der Batch-2-Aufruf weg -- das ist der Kostengewinn des Knopfs.
    let need_other_pass = ACTIVE_LEAF == LeafEval::Net && !search_config.single_pass_other_val;
    let same_net = net_value.is_none_or(|v| std::ptr::eq(v, net_policy));
    // Task #28: `_ex`-Varianten statt `eval`/`eval_pair` -- lesen zusaetzlich
    // den optionalen `opp_points`-Kopf (leer bei jedem Netz ohne den Kopf),
    // sonst BYTE-IDENTISCH (gleiche Extraktion von logits/value/moon/points).
    // Ownership-Verbraucher Teil 1: `ownership` kommt IMMER aus dem
    // Mover-Pass (deckt beide Spielerhaelften ab, siehe `net_leaf_eval`).
    let (logits, value, moon, points, opp_points, ownership, other_pass) = if same_net {
        // Unveraendert gegenueber vor Task #88 (Paritaets-Codepfad).
        let net = net_policy;
        let feats = crate::profiling::timed(crate::profiling::note_features_ns, || {
            crate::features::features_for_net(net, &state)
        });
        if need_other_pass {
            crate::profiling::note_gamestate_clone();
            note_other_pass();
            let mut flipped = state.clone();
            flipped.current_player = 1 - state.current_player;
            let other_feats = crate::features::features_for_net(net, &flipped);
            // Task #81: Batch=2 (`eval_pair`). Weg V (Verschraenkung,
            // `net_batcher.rs`): `try_batched_pair_ex` versucht ZUERST den
            // registrierten Sammel-Faden -- `None` (Knopf aus ist der
            // Default) faellt byte-identisch auf den bisherigen synchronen
            // `eval_pair_ex`-Aufruf zurueck. Dies ist der DOMINANTE
            // Netz-Aufrufpfad (`same_net=true`, `need_other_pass=true` bei
            // `USE_GUMBEL_SEARCH=true`/`single_pass_other_val=false`, dem heutigen
            // Produktions-Stand) -- die eigentliche Ziel-Stelle der
            // Verschraenkung.
            let (
                (logits, value, moon, points, opp_points, ownership),
                (_o_logits, o_value, _o_moon, o_points, o_opp_points, _o_ownership),
            ) = match try_batched_pair_ex(net, &feats, &other_feats, search_config.effective_blend_w()) {
                Some(pair) => pair,
                None => crate::profiling::timed_net_eval(2, || {
                    net.eval_pair_ex(&feats, &other_feats).unwrap_or_else(|_| {
                        note_net_eval_failure(); // A1
                        (
                            (vec![0.0; NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()),
                            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()),
                        )
                    })
                }),
            };
            (logits, value, moon, points, opp_points, ownership, Some((o_value, o_points, o_opp_points)))
        } else {
            // Task #81: Batch=1.
            let (logits, value, moon, points, opp_points, ownership) =
                crate::profiling::timed_net_eval(1, || {
                    net.eval_ex(&feats).unwrap_or_else(|_| {
                        note_net_eval_failure(); // A1
                        (vec![0.0; NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new())
                    })
                });
            (logits, value, moon, points, opp_points, ownership, None)
        }
    } else {
        // Task #88 Hybrid-Pfad: Policy/Moon von `net_policy` (EIN Batch=1-
        // Pass, kein Gegner-Pass noetig -- Priors sind rein EGO-
        // perspektivisch), Value/Points von `net_value` (Mover+Gegner-Pass
        // wie im Nicht-Hybrid-Fall, siehe `net_leaf_eval`-Kommentar).
        // Task #11 Phase 2 (M3.5): jeweils EIGENER, netz-spezifischer
        // Feature-Puffer -- `net_policy` und `net_value` koennen
        // unterschiedliche Layouts haben.
        let net_value = net_value.expect("same_net=false impliziert Some(..)");
        let feats_policy = crate::profiling::timed(crate::profiling::note_features_ns, || {
            crate::features::features_for_net(net_policy, &state)
        });
        let (logits, _p_value, moon, _p_points) = crate::profiling::timed_net_eval(1, || {
            net_policy.eval(&feats_policy).unwrap_or_else(|_| {
                note_net_eval_failure(); // A1
                (vec![0.0; NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new())
            })
        });
        if need_other_pass {
            crate::profiling::note_gamestate_clone();
            note_other_pass();
            let mut flipped = state.clone();
            flipped.current_player = 1 - state.current_player;
            let feats_value = crate::features::features_for_net(net_value, &state);
            let other_feats_value = crate::features::features_for_net(net_value, &flipped);
            let (
                (_v_logits, value, _v_moon, points, opp_points, ownership),
                (_o_logits, o_value, _o_moon, o_points, o_opp_points, _o_ownership),
            ) = crate::profiling::timed_net_eval(2, || {
                net_value.eval_pair_ex(&feats_value, &other_feats_value).unwrap_or_else(|_| {
                    note_net_eval_failure(); // A1
                    (
                        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()),
                        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()),
                    )
                })
            });
            (logits, value, moon, points, opp_points, ownership, Some((o_value, o_points, o_opp_points)))
        } else {
            let feats_value = crate::features::features_for_net(net_value, &state);
            let (_v_logits, value, _v_moon, points, opp_points, ownership) = crate::profiling::timed_net_eval(1, || {
                net_value.eval_ex(&feats_value).unwrap_or_else(|_| {
                    note_net_eval_failure(); // A1
                    (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new())
                })
            });
            (logits, value, moon, points, opp_points, ownership, None)
        }
    };

    node_from_net_outputs(
        net_policy, net_value, state, parent, parent_state, action, prior, player_who_acted, terminal,
        logits, value, moon, points, opp_points, ownership, other_pass, rng, search_config,
    )
}

/// Baut einen [`Node`] aus BEREITS BERECHNETEN Netz-Rohausgaben
/// (`logits`/`value`/`moon`/`points`/`other_pass`) -- reine Extraktion aus
/// `make_node` (Perf-Auftrag, 2026-08-02: Gumbel-Wurzel-Kandidaten-
/// Buendelung), KEINE Verhaltensaenderung: `make_node` ruft dies direkt im
/// Anschluss an seinen eigenen (unveraendert EINZELNEN) Netz-Eval-Block auf.
/// Der Sinn der Trennung: fuer eine GEBUENDELTE Wurzel-Kandidaten-Expansion
/// (`batched_expand_root_candidates` unten) werden die Netz-Rohausgaben
/// FUER ALLE KANDIDATEN GEMEINSAM per `Net::eval_batch` berechnet (EIN
/// ONNX-Aufruf statt `m_prime` einzelner) -- die eigentliche Knoten-
/// Konstruktion (Blattwert-Blending, Value-Shrink, Floor-/Plate-Shaping,
/// `build_untried_actions`, ...) bleibt dabei UNVERAENDERT dieselbe Funktion
/// wie im unbatchten Pfad, angewandt auf JEDEN Kandidaten einzeln -- kein
/// Doppelpflege-Risiko zwischen zwei Kopien derselben Logik.
#[allow(clippy::too_many_arguments)]
fn node_from_net_outputs<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: GameState,
    parent: Option<usize>,
    parent_state: Option<&GameState>,
    action: Option<Action>,
    prior: f32,
    player_who_acted: usize,
    terminal: bool,
    logits: Vec<f32>,
    value: Vec<f32>,
    moon: Vec<f32>,
    points: Vec<f32>,
    // Task #28: optionaler Gegner-Punkte-Kopf, leer bei jedem Netz ohne
    // `opp_points`-Output -- `other_pass`s 3. Tupel-Element ist das
    // Gegenstueck aus der geflippten Perspektive.
    opp_points: Vec<f32>,
    // Ownership-Verbraucher Teil 1: rohe Kopf-LOGITS des Mover-Passes
    // (`[0:36]` ich, `[36:72]` Gegner; 140 breit bei Konjunktions-Netzen,
    // der Verbraucher liest nur die ersten 72). Leer bei jedem Netz ohne den
    // Kopf. Bewusst KEIN Gegenstueck in `other_pass` -- die Karte deckt
    // beide Spielerhaelften schon ab.
    ownership: Vec<f32>,
    other_pass: Option<(Vec<f32>, Vec<f32>, Vec<f32>)>,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Node {
    let mut moon_scores = [0f32; 5];
    for (i, s) in moon.iter().take(5).enumerate() {
        moon_scores[i] = *s;
    }
    // Cutoff ausgesetzt (siehe `build_untried_actions`-Kommentar zu
    // `skip_cutoff`, Fund 4) an der Wurzel (`parent.is_none()`, unabhängig
    // davon, ob Root-Noise gerade aktiv ist) -- UND (Paket 2, mctx-Treue
    // Tiefe-≥1-Auswahl, 2026-07-22) an JEDEM Knoten, wenn `USE_GUMBEL_SEARCH`
    // aktiv ist: die neue `gumbel_select_child`-Auswahlregel entscheidet
    // selbst über children ∪ untried, ohne einen vorab gekappten Long Tail zu
    // brauchen -- der PUCT-Legacy-Pfad (`USE_GUMBEL_SEARCH=false`) bleibt
    // unverändert nur an der Wurzel ausgesetzt (sein eigener Widening-Cap in
    // `build_net_tree` bremst dort weiterhin, wie bisher).
    let skip_cutoff = parent.is_none() || USE_GUMBEL_SEARCH;
    let (untried, n_actions, dice_members) = if terminal {
        (Vec::new(), 0, None)
    } else {
        build_untried_actions_dice(
            &state,
            &logits,
            &moon_scores,
            skip_cutoff,
            // `PREREG_moon_stack_order.md` par.4: der Wirkort des Knopfs.
            // Default 1 = Fan-out wie bisher, bitidentisch.
            search_config.moon_order_variants,
            // Klasse W (par.3b): `None` = Bestand, keine Zusammenfassung.
            search_config.dome_dice_side,
            // par.5d: Rundengrenze der Wuerfelphase, `None` = keine.
            search_config.dome_dice_last_round,
        )
    };

    // Blattwert: unabhängige Pro-Spieler-Werte. Das Netz liefert einen
    // EGO-perspektivischen Wert (die Input-Features hängen von
    // `state.current_player` ab, siehe features.rs/state_to_tensor) — für
    // den jeweils ANDEREN Spieler braucht es deshalb einen zweiten
    // Forward-Pass mit geflipptem `current_player`, nicht einfach `1-wert`.
    // Klasse S (FS1, Bauplan 6.2 Punkt 3/4): `ProcessWide` ist der Bestand,
    // Zeile fuer Zeile; nur `Aggressor` rechnet zusaetzlich den unvermischten
    // Zweitwert `own_leaf_value` fuer den zweiten Akkumulator.
    let leaf_blend = search_config.leaf_blend();
    // Klasse S, Modus B (par.5c): Gegnerpunkte-Kopf aus Sicht des Stoerers,
    // im `Aggressor`-Zweig unten belegt (dieselbe Quellenwahl wie `opp_s` des
    // Blends). Ausserhalb von Modus B wird er nie gelesen.
    let mut disruptor_opp_head: Option<f32> = None;
    let (leaf_value, own_leaf_value, win_p_leaf) = match ACTIVE_LEAF {
        LeafEval::Net => {
            // Zweiter Wurzelwert: P(Sieg) je Spieler aus den rohen Ausgaengen,
            // VOR jeder Korrektur (siehe `leaf_win_prob`). Gegner-Perspektive aus
            // dem geflippten Pass, ohne ihn (E1) 1 - Mover.
            let mover_p = leaf_win_prob(&value);
            let other_p = match (&other_pass, search_config.single_pass_other_val) {
                (Some((o_value, _, _)), false) => leaf_win_prob(o_value),
                _ => 1.0 - mover_p,
            };
            let net_win_p = if state.current_player == 0 { [mover_p, other_p] } else { [other_p, mover_p] };
            let (today_value, own_today_value): ([f64; 2], Option<[f64; 2]>) = match leaf_blend {
                LeafBlend::ProcessWide => {
                    let mover_val = blended_leaf_win_prob(&value, &points, &opp_points);
                    // E1: `other_pass` ist genau dann `None`, wenn der Aufrufer mit
                    // demselben `search_config` den geflippten Pass ausgelassen hat
                    // (`make_node`, `batched_expand_root_candidates`).
                    let other_val = if search_config.single_pass_other_val {
                        1.0 - mover_val
                    } else {
                        // `other_pass` wurde oben bereits per `eval_pair` MIT dem
                        // Mover-Pass zusammen berechnet (Paket 1) -- hier nur noch
                        // auslesen, kein zweiter Forward-Pass mehr nötig.
                        let (o_value, o_points, o_opp_points) =
                            other_pass.expect("need_other_pass deckt genau diesen Zweig ab");
                        blended_leaf_win_prob(&o_value, &o_points, &o_opp_points)
                    };
                    // Perspektiven-/OOD-Audit (siehe Modul-Kommentar oben) -- nur
                    // aussagekräftig, wenn `other_val` ein ECHTER zweiter Forward-Pass
                    // ist (bei `single_pass_other_val=true` wäre die Divergenz trivial 0,
                    // per Konstruktion, keine echte Information).
                    if !search_config.single_pass_other_val {
                        record_perspective_divergence(state.round_number, mover_val, other_val);
                    }
                    let today_value =
                        if state.current_player == 0 { [mover_val, other_val] } else { [other_val, mover_val] };
                    (today_value, None)
                }
                LeafBlend::Aggressor { player, w, lambda } => {
                    // Beide Perspektiven zuerst UNVERMISCHT (w = 0, Kalibrierung wie
                    // im Bestand) -- das ist der reine Siegwert, den die G-Seite und
                    // der zweite Akkumulator sehen.
                    let (cal_a, cal_b) = (value_cal_a(), value_cal_b());
                    let mover_own = blended_leaf_win_prob_with(&value, &points, &opp_points, 0.0, 0.0, cal_a, cal_b);
                    let (other_own, other_heads) = if search_config.single_pass_other_val {
                        (1.0 - mover_own, None)
                    } else {
                        let (o_value, o_points, o_opp_points) =
                            other_pass.expect("need_other_pass deckt genau diesen Zweig ab");
                        (
                            blended_leaf_win_prob_with(&o_value, &o_points, &o_opp_points, 0.0, 0.0, cal_a, cal_b),
                            Some((o_points.first().copied(), o_opp_points.first().copied())),
                        )
                    };
                    if !search_config.single_pass_other_val {
                        record_perspective_divergence(state.round_number, mover_own, other_own);
                    }
                    let own = if state.current_player == 0 { [mover_own, other_own] } else { [other_own, mover_own] };
                    // Die Koepfe AUS SICHT DES STOERERS: zieht er am Blatt selbst,
                    // die des Mover-Passes; sonst die des geflippten Passes, und
                    // ohne ihn (E1) die Ego-Koepfe des Ziehenden VERTAUSCHT
                    // (Bauplan 6.2 Punkt 3; `VALUE_OPP_EPSILON = 0`, die
                    // Rueckgewinnung in `opp_aware_points_utility` ist dann die
                    // Identitaet).
                    let (pts_s, opp_s) = if state.current_player == player {
                        (points.first().copied(), opp_points.first().copied())
                    } else if let Some(heads) = other_heads {
                        heads
                    } else {
                        (opp_points.first().copied(), points.first().copied())
                    };
                    // Modus B: `opp_s` IST der Gegnerpunkte-Kopf aus Sicht des
                    // Stoerers -- zieht er selbst, `opp_points` des Mover-Passes;
                    // sonst `opp_points` des geflippten Passes (dessen Ego ist der
                    // Stoerer); ohne geflippten Pass `points` des Ziehenden (der
                    // dann der Gegner des Stoerers ist).
                    disruptor_opp_head = opp_s;
                    let mut blended = own;
                    blended[player] =
                        aggressor_blend(own[player], pts_s.map(f64::from), opp_s.map(f64::from), w, lambda);
                    (blended, Some(own))
                }
            };

            // Klasse S: die Zustands-Korrekturen unten laufen fuer den
            // gemischten Wert und (nur im Seiten-Blend) ein zweites Mal fuer den
            // unvermischten. Als Closure, damit es EINE Kette bleibt; im Bestand
            // genau ein Aufruf, dieselben Schritte in derselben Reihenfolge.
            let shape_leaf = |mut today_value: [f64; 2]| -> [f64; 2] {
            // K1 (PREREG_saturating_score_utility.md par.14.3): re-zentrierte
            // Margen-Utility ADDITIV direkt hinter dem Rueckgabewert von
            // `blended_leaf_win_prob` (`U = clamp(wr + u, 0, 1)`), VOR
            // Shrinkage und den Zustands-Additiven. Bei `c == 0` (Default)
            // wird der Block KOMPLETT uebersprungen: byte-identisch.
            if search_config.score_utility_c != 0.0 {
                today_value = apply_score_utility(today_value, &state, &points, &opp_points, search_config);
            }

            // Task #78 (v12c Shrinkage) -- NACH blended_leaf_win_prob (oben),
            // aber VOR dem Floor-Shaping-Additiv (unten): das exakte
            // Floor-Signal ist eine reine State-Funktion und soll NICHT durch
            // die Netz-Unsicherheits-Schrumpfung gedämpft werden, nur der
            // rohe Netz-Blattwert selbst. Bei `VALUE_SHRINK_ENABLED=false`
            // (Standard) exakte Identität.
            today_value = apply_value_shrink(today_value, state.round_number);

            // Exakte Floor-Straf-Korrektur (siehe `floor_shaping_delta`-Kommentar) --
            // reine State-Funktion, kein Netz-Forward-Pass, direkt additiv auf
            // beide Perspektiven (Nullsummen-Charakter wie beim own-opp-Value-Ziel
            // bei `opp_bias=1.0`; siehe `floor_shaping_delta_ego`-Kommentar fuer
            // Eskalationsstufe E2 -- ab `opp_bias!=1.0` KEIN Nullsummen-Additiv
            // mehr, jeder Spieler bekommt seinen eigenen, asymmetrisch
            // gewichteten own-minus-bias*opp-Anteil).
            // par.4f Arm H2: das Gewicht kommt je Seite aus der Spec
            // (`SearchConfig::floor_shaping_w`, ohne Feld der Env-Wert).
            let opp_bias = floor_shaping_opp_bias();
            let (floor_shift0, floor_shift1) = if opp_bias == 1.0 {
                // Bestand, UNVERAENDERTER Rechenweg (kein zusaetzlicher
                // Rundungsschritt) -- `today_value[1] -= shift` ist bit-identisch
                // zu `today_value[1] += (-shift)` (IEEE754-Negation ist exakt).
                let shift = search_config.floor_shaping_w * floor_shaping_delta(&state).tanh();
                (shift, -shift)
            } else {
                // E2: pro Spieler eigener own-minus-opp_bias*opp-Anteil, siehe
                // `floor_shaping_delta_ego`.
                let w = search_config.floor_shaping_w;
                let d0 = floor_shaping_delta_ego(&state, 0, opp_bias);
                let d1 = floor_shaping_delta_ego(&state, 1, opp_bias);
                (w * d0.tanh(), w * d1.tanh())
            };
            today_value[0] = (today_value[0] + floor_shift0).clamp(0.0, 1.0);
            today_value[1] = (today_value[1] + floor_shift1).clamp(0.0, 1.0);

            // Langreihen-Initiierungs-Additiv (PREREG_long_row_payoff.md
            // par.3/B1) -- reine State-Funktion wie das Floor-Shaping, direkt
            // danach, gleiche Bauform. Bei `w == 0.0` (Default) wird der Block
            // KOMPLETT uebersprungen: keine zusaetzliche Rechnung, keine
            // Rundungsdifferenz, byte-identisches Bestandsverhalten.
            let lr_w = search_config.long_row_init_shaping_w;
            if lr_w != 0.0 {
                // Nullsummen wie beim Floor-Term bei `opp_bias == 1.0`:
                // `long_row_init_delta(state, 1) == -long_row_init_delta(state, 0)`
                // per Konstruktion, deshalb EIN `tanh` und Negation (IEEE754-
                // Negation ist exakt, kein zweiter Rundungsschritt).
                let shift = lr_w * long_row_init_delta(&state, 0).tanh();
                today_value[0] = (today_value[0] + shift).clamp(0.0, 1.0);
                today_value[1] = (today_value[1] - shift).clamp(0.0, 1.0);
            }

            // K3 (e), PREREG_geometric_envelope.md par.8.2: Huellen-Potential
            // `C_HULL * tanh(w_e(Runde) * (H(Brett 0) - H(Brett 1)))`, reine
            // Zustandsfunktion, Nullsumme, gleiche Bauform wie Floor- und
            // Langreihen-Term. Bei `C_HULL == 0` (Default) KOMPLETT
            // uebersprungen: byte-identisch. In Runde 5 ist `w_e = 0`
            // (Auflage par.4.1: der exakte Loeser bekommt nichts).
            let env_c = search_config.envelope_search_c;
            if env_c != 0.0 {
                // Projektions-Modus (par.8.7/8.9): 0 Raster, 1 Musterreihen,
                // 2 Erreichbarkeit, 3 Ownership-Kopf (`ownership` = rohe Logits
                // des Mover-Passes, ego = `state.current_player`).
                // Huellenform (par.8.15 Teil B): 1 = Dreieck (Bestand, bitidentisch),
                // 2 = plus zweite Zelle der Zeile 6. Ein ungueltiger Wert kann hier
                // nicht ankommen (Spec-Parser und Env-Getter pruefen), der Fallback
                // ist das Dreieck. K5 (special_tile_yield par.9): `special_row6_w`,
                // bei 0 wird der Zweig uebersprungen. Zell-Knoepfe par.12c
                // (`dead_cell_w` K3-D, `out_wild_w` Jokerfeld-Regel): sind
                // BEIDE 0, wird ihr Zweig in `search_shift_state` gar nicht
                // betreten -- bitidentisch.
                let hull_form = crate::envelope::HullForm::from_u8(search_config.envelope_hull_form)
                    .unwrap_or(crate::envelope::HullForm::Triangle);
                let shift = crate::envelope::search_shift_state(
                    &state, env_c, &search_config.envelope_profile, &ownership,
                    search_config.envelope_projection_mode,
                    search_config.envelope_flush_w,
                    search_config.special_row6_w,
                    hull_form,
                    search_config.dead_cell_w,
                    search_config.out_wild_w,
                );
                today_value[0] = (today_value[0] + shift).clamp(0.0, 1.0);
                today_value[1] = (today_value[1] - shift).clamp(0.0, 1.0);
            }

            // K4 (PREREG_round_estimate_leaf_term.md par.3, Skala par.4
            // Variante (a), eingetaktet par.6a): Rundenschaetzer-Differenz
            // `C_est * tanh((E(0) - E(1)) / B_est(Runde))`, reine
            // Zustandsfunktion, Nullsumme, geklammert -- DIESELBE Stelle im
            // Blatt-Pfad wie von par.3 verlangt, direkt hinter dem K3-Term.
            // Bei `C_est == 0` (Default) wird der Block KOMPLETT
            // uebersprungen: kein Solveraufruf, keine Rundung, bitidentisch
            // (gleiche Zusage wie bei `envelope_search_c == 0`). In Runde 5
            // ist der Term 0 (par.3: dort rechnet der exakte Loeser samt
            // Endwertung, dieselbe Auflage wie beim K3-Profil).
            let round_est_c = search_config.round_est_c;
            if round_est_c != 0.0 {
                let shift = round_estimate_shift_state(
                    &state,
                    round_est_c,
                    &search_config.round_est_b_profile,
                );
                today_value[0] = (today_value[0] + shift).clamp(0.0, 1.0);
                today_value[1] = (today_value[1] - shift).clamp(0.0, 1.0);
            }

            // K6 (PREREG_special_tile_yield.md par.13/par.13.1): Spezial-
            // Freischaltungs-Fortschritt `w * (U(0) - U(1)) / 18`, reine
            // Zustandsfunktion, Nullsumme, geklammert -- DIESELBE Stelle im
            // Blatt-Pfad wie K3 und K4, direkt hinter dem K4-Term. Bei
            // `w == 0` (Default) wird der Block KOMPLETT uebersprungen: keine
            // Fortschrittsrechnung, keine Rundung, bitidentisch (gleiche
            // Zusage wie bei `envelope_search_c == 0` und `round_est_c == 0`).
            // Kein Loeser und kein Netzaufruf -- `unlock_progress_beta` liest
            // nur das Brett.
            let special_unlock_w = search_config.special_unlock_w;
            if special_unlock_w != 0.0 {
                let shift = special_unlock_shift_state(
                    &state,
                    special_unlock_w,
                    search_config.special_unlock_beta,
                );
                today_value[0] = (today_value[0] + shift).clamp(0.0, 1.0);
                today_value[1] = (today_value[1] - shift).clamp(0.0, 1.0);
            }

            // Task #93: Wertungsplatten-Fortschritts-Additiv, NACH dem
            // Floor-Shaping-Additiv (koexistiert additiv, siehe
            // `apply_plate_shaping`-Kommentar). Bei `PLATE_SHAPING_ENABLED=false`
            // (Standard) exakte Identität -- der Block wird gar nicht ausgeführt.
            today_value = apply_plate_shaping(today_value, &state, parent_state);

            // Wertungsplatten-EGO-Shaping (Nutzer-Auftrag 2026-08-10, siehe
            // Modul-Kommentar bei `apply_scoring_shaping`) -- NACH dem
            // Task-#93-Plattenshaping (koexistieren additiv, unabhaengig
            // schaltbar). Bei `MOSAIC_WERTUNG_SHAPING_W` ungesetzt (Default
            // 0.0) exakte Identitaet -- der Fruehausstieg in
            // `apply_scoring_shaping_full` ueberspringt jede Rechnung.
            today_value = apply_scoring_shaping(today_value, &state);

            // Ownership-Verbraucher Teil 1 (`PREREG_ownership_consumer.md`
            // §2), NACH dem Heuristik-Pol -- gleiche Reihenfolge wie in
            // `net_leaf_eval`. Bei `MOSAIC_OWNERSHIP_W` ungesetzt (Default
            // 0,0) exakte Identitaet: `apply_ownership_shaping` steigt VOR
            // jeder Rechnung aus (kein Sigmoid, kein tanh, keine Rundung).
            today_value = apply_ownership_shaping(today_value, &state, &ownership);
            today_value
            };
            let today_value = shape_leaf(today_value);
            let own_today_value = own_today_value.map(shape_leaf);

            // KEIN separates Freischalt-Shaping mehr (2026-08-11): der
            // Spezialfeld-Anteil (Kriterium 6 samt ungegatetem ⭐-Bonus) steckt
            // seit der Zusammenfuehrung IM `apply_scoring_shaping`-Term, mit
            // `alphas[6]` als Exponent und demselben Gewicht. Ein zweiter
            // Aufruf wuerde ihn doppelt zaehlen -- genau die Falle, die vorher
            // schon bei Kriterium 6 in beiden Funktionen bestand.

            // Rundenübergang (Phase wechselt von Drafting weg) per Chance-Node-
            // Sampling statt Einzelwert bewerten -- siehe round_transition.rs
            // fuer die Begruendung (verrauschtes Trainingsziel/Blattwert, da die
            // Fabrik-Neubefuellung sonst nirgends als echter Zufallsknoten
            // repraesentiert ist). Standardmaessig AUS (siehe Konstante unten) --
            // erst nach einer Val-R²-Verbesserung im Trainingsziel-Pfad
            // (self_play.rs::play_net_self_play_game) aktivieren.
            // Variante B (PREREG_round_transition_search_sampling.md par.9,
            // Knopf `MOSAIC_ROUND_TRANSITION_LEAF`): GLEICHER Wirkort wie der
            // Bestandsschalter darunter, aber anderer Inhalt -- Tiling beider
            // Seiten im Blatt, GENAU EINE Neubefuellung (par.10: echter Beutel
            // mit dem Turm daneben) mit stellungsgebundenem Seed (par.4.2), dann
            // EIN Netzaufruf auf dem Zustand NACH dem Uebergang. Bei Knopf 0
            // gibt `round_transition_leaf_value` in der ersten Zeile `None`
            // zurueck: kein Loeser, kein Netzaufruf, kein Zaehler, kein RNG --
            // der Bestandspfad bleibt bitidentisch.
            //
            // Reihenfolge: Variante B ZUERST. Beide Schalter zugleich waere ein
            // konfundierter Arm (par.4.3 zur Mehr-Faktoren-Disziplin); der
            // Bestandsschalter ist ohnehin eine Kompilierzeit-Konstante mit
            // Default `false`.
            //
            // Klasse S: ersetzt einer der beiden Uebergangs-Zweige den Wert, gilt
            // er fuer BEIDE Akkumulatoren (dort wird nicht gemischt -- die
            // Bewerter rufen `net_leaf_eval_with` mit dem prozessweiten Blend;
            // Variante B ist im v35-Rezept aus, `ROUND_TRANSITION_SAMPLING` eine
            // Konstante `false`).
            if let Some(v) =
                round_transition_leaf_value(net_policy, net_value, &state, terminal, search_config)
            {
                // Rundenuebergangs-Blatt (Variante B, im Linien-Rezept aus): sein
                // Wert gilt auch als P(Sieg) (benannte Naeherung, enthaelt die
                // Korrekturen des Bewerters).
                (v, v, v)
            } else if terminal && ROUND_TRANSITION_SAMPLING {
                let v = match crate::round_transition::resolve_to_pre_chance(&state) {
                    Some(pre) => crate::round_transition::sample_round_transition_value(
                        &pre,
                        crate::round_transition::N_SAMPLES_SEARCH,
                        // Dead Code bei `ROUND_TRANSITION_SAMPLING=false` (Standard) --
                        // faellt fuer eine spaetere Aktivierung konsistent auf den
                        // Value-Net (falls Hybrid) statt Policy-Net zurueck.
                        |s, _rng| {
                            net_leaf_eval_with(
                                net_value.unwrap_or(net_policy),
                                s,
                                search_config.single_pass_other_val,
                            )
                        },
                        rng,
                        std::time::Instant::now() + crate::round_transition::TIME_BUDGET,
                    ),
                    None => today_value, // defensiv, sollte durch das `terminal`-Gating nie vorkommen
                };
                (v, v, v)
            } else {
                // Bestand: kein zweiter Wert, der Zweitakkumulator sieht denselben.
                (today_value, own_today_value.unwrap_or(today_value), net_win_p)
            }
        }
        LeafEval::Dfs => {
            let v = crate::profiling::timed(crate::profiling::note_dfs_eval_ns, || {
                crate::mcts::evaluate(&state, n_actions)
            });
            (v, v, v)
        }
    };
    // Klasse S, Modus B (par.5c): Gegnerpunkte dieses Knotens. Ersetzt ein
    // Rundenuebergangs-Zweig oben den Siegwert, bleiben die Koepfe die des
    // Zustands VOR dem Uebergang (dieselben, die der Bestand ablegt). Ausserhalb
    // von Modus B `None`: keine Rechnung, keine Warnung.
    let aggr_opp_pts_leaf = search_config
        .disruptor_eps()
        .and_then(|(disruptor, _)| disruptor_opp_points(&state, disruptor, disruptor_opp_head));

    Node {
        parent,
        children: Vec::new(),
        untried,
        action,
        player_who_acted,
        visits: 0,
        value: 0.0,
        prior,
        state,
        terminal,
        leaf_value,
        n_actions,
        // PREREG_denial_tiebreak.md: dieselben `points`/`opp_points`-Rohwerte,
        // die oben bereits fuer `blended_leaf_win_prob` berechnet wurden --
        // hier zusaetzlich abgelegt statt verworfen (kein Zusatz-Forward-Pass).
        points_forecast: points.first().copied(),
        opp_points_forecast: opp_points.first().copied(),
        // PREREG_points_head_plates.md (Stufe 2): `value` wurde oben bereits
        // für `blended_leaf_win_prob` gelesen (siehe `leaf_value`-Berechnung) --
        // hier zusätzlich abgelegt statt verworfen, exakt dasselbe Muster wie
        // `points_forecast`/`opp_points_forecast` (kein Zusatz-Forward-Pass).
        raw_value: value.first().copied(),
        // PREREG_implicit_minimax_backup.md par.1: Blatt/Neuexpansion-Fall
        // ("v_IM = Netz-Value des Knotens") -- exakt derselbe Wert wie
        // `leaf_value`, spaeter per Backprop von `update_im_value_backup`
        // ueberschrieben, sobald es besuchte Kinder gibt.
        im_value: leaf_value,
        // Klasse S: im Bestand `== leaf_value` (siehe oben).
        own_leaf_value,
        own_value_sum: 0.0,
        win_p_leaf,
        win_p_sum: 0.0,
        aggr_opp_pts_leaf,
        aggr_opp_pts_sum: 0.0,
        aggr_opp_pts_n: 0,
        halving_min_visits: 0,
        dice: DiceNodeKind::Decision,
        dice_members,
    }
}

// ── Gumbel AlphaZero (Danihelka/Guez/Schrittwieser/Silver, ICLR 2022) ───────
//
// Motivation (siehe evaluations/STATUS.md, "Struktureller Durchbruch"-
// Abschnitt): selbst nach den Widening-/Tiebreak-Fixes verteilt PUCT sein
// Sim-Budget bei ~150-195 Kandidaten in Runde 1 extrem duenn. Gumbel-Top-m +
// Sequential Halving konzentriert das Budget gezielt auf wenige Kandidaten
// statt "1 Besuch auf 150". Alle Formeln unten exakt aus der DeepMind-mctx-
// Referenzimplementierung (github.com/google-deepmind/mctx: seq_halving.py,
// qtransforms.py, action_selection.py, policies.py) uebernommen, NICHT nur
// aus der Paper-Prosa rekonstruiert -- siehe Plan-Dokument fuer die volle
// Herleitung/Quellenlage.

/// Gewicht der Q-Komponente relativ zum Log-Prior in Gumbel-Scores (§3 des
/// Plans): `σ(q) = (c_visit + max_N) · c_scale · q`. Paper-Werte (NICHT
/// mctx-Bibliotheks-Default 0.1 fuer c_scale) -- unsere Q sind schon
/// [0,1]-Win-Wahrscheinlichkeiten, keine zusaetzliche Min-Max-Rescale wie
/// bei mctx' unbeschraenkten Atari-Rewards noetig.
const GUMBEL_C_VISIT: f64 = 50.0;
/// GEMESSEN UND BESTAETIGT (2026-07-29, Task #18) -- bleibt 1.0.
///
/// `tools/gumbel_scale_calibration.py` hat ueber 216 frozen-set-Stellungen
/// (v18_best @ 400 Sims, letzte Sequential-Halving-Phase) erhoben, wie schwer
/// `sigma(q)` gegenueber `ln(prior)` wiegt -- beide ueber DIESELBE
/// Kandidatenmenge:
///   delta_q          Median 0,0073   delta_ln(prior)  Median 1,11
///   max_N            Median 96       Verhaeltnis      Median 1,23
///   je Runde: 1,01 / 1,08 / 1,56 / 1,44
/// q und Prior wiegen also praktisch gleich schwer; fuer exakte Gleichheit
/// waere c_scale = 0,81 noetig. Die Begruendung oben traegt damit.
///
/// GEGENPROBE (gepaarter Arena-A/B, v18_best@400 vs v17_best@400, 400 Spiele
/// je Arm, identischer Basis-Seed 31415926), c_scale 1,0 gegen 0,3:
///   Arm 1,0: Champion 210:190 | Score 39,13 vs 37,77 (Summe 76,90) | Floor 13,85/14,97
///   Arm 0,3: Champion 248:152 | Score 35,59 vs 31,32 (Summe 66,91) | Floor 15,61/17,32
///   McNemar p = 0,0057
///
/// Die Siegquote spricht fuer 0,3 -- **uebernommen wurde es trotzdem NICHT**.
/// Bei 0,3 spielen BEIDE Seiten massiv schlechter: zehn Punkte weniger in der
/// Summe (-13 %) und deutlich mehr Bodenstrafen auf beiden Brettern. Ein
/// kleineres c_scale verschiebt Gewicht von der SUCHE zum Policy-Prior; die
/// Suche traegt dann weniger bei. Dass v18 dabei oefter gewinnt, misst nur, dass
/// v17 unter der verschlechterten Suche staerker einbricht (v18 hat den besseren
/// Prior) -- also RELATIVE Robustheit, nicht Staerke.
///
/// LEHRE: bei einer engine-weiten Aenderung, die BEIDE Seiten trifft, ist die
/// Siegquote im Champion-gegen-Vorgaenger-Duell KEIN gueltiges Staerkemass. Der
/// absolute Ø-Score ist hier das entscheidende Signal gewesen.
/// Laufzeit-Zelle fuer `MOSAIC_GUMBEL_C_SCALE` (Nutzer-Auftrag 2026-09-01:
/// "dann mach daraus einen knopf. damit wir uns das in der arena ansehen
/// koennen"). Vorher eine Konstante `1.0`.
///
/// ANLASS, gemessen: `tools/gumbel_scale_calibration.py` auf
/// `v23-b01_brierbest` (PREREG_prior_blind_spot par.G3) findet
/// `delta_q_median` 0,017 zwischen Geschwisterzuegen, waehrend
/// `delta_lnprior_median` bei 0,875 liegt -- der sigma-Term uebertoent den
/// Prior um Faktor 2,81 bei 400 Sims und 2,14 bei 100. Fuer Gleichgewicht
/// waere `c_scale` rund 0,36. Weil `max_N` im Faktor steckt, WAECHST das
/// Uebergewicht mit der Suchtiefe -- die mechanische Erklaerung dafuer, dass
/// tiefere Suche weniger Spalten baut (der Prior traegt das Spaltenwissen).
///
/// EINSCHRAENKUNG, ausdruecklich: prozessglobal, also NICHT pro Seite
/// setzbar. Eine Netz-gegen-Netz-Arena mit verschiedenen c_scale je Seite
/// braucht die Migration in `SearchConfig` (Praezedenz:
/// `implicit_minimax_alpha`, PREREG_agent_encapsulation par.1). Bis dahin
/// wird der Knopf ARMWEISE gemessen: beide Seiten eines Arms teilen ihn,
/// verglichen werden Arme gegen einen gemeinsamen Gegner.
static GUMBEL_C_SCALE_CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();

/// Laufzeit-Wert von `c_scale`, einmalig aus `MOSAIC_GUMBEL_C_SCALE` gelesen
/// und gecacht. Default `1.0` = byte-identisches Bestandsverhalten.
pub(crate) fn gumbel_c_scale() -> f64 {
    *GUMBEL_C_SCALE_CELL.get_or_init(|| read_f64_env("MOSAIC_GUMBEL_C_SCALE", 1.0))
}

/// Anzahl der per Gumbel-Top-m an der Wurzel gezogenen Kandidaten (vor
/// Sequential Halving). Paper-/mctx-Standardwert, aus Go/Schach-Experimenten
/// mit aehnlichem/groesserem Verzweigungsfaktor -- fuer dieses Spiel noch
/// nicht eigens kalibriert (siehe Plan-Dokument, "Offene Risiken").
///
/// Dient seit Task #14 (PCR-Vorbereitung, 2026-08-02) als OBERE Grenze
/// (Ceiling) fuer `gumbel_top_m_for_budget` unten, nicht mehr als der fuer
/// JEDEN Suchaufruf feste Wert -- bleibt als eigene Konstante bestehen, weil
/// `lib.rs::engine_config_json` sie weiterhin als Referenz-/Ceiling-Wert ins
/// Lauf-Manifest schreibt (das tatsaechliche, budgetabhaengige M eines
/// einzelnen Suchaufrufs steht dort NICHT drin, nur die Obergrenze).
pub const GUMBEL_TOP_M: usize = 16;

/// Sim-budget-abhaengige Ober-Grenze fuer die Gumbel-Top-m-Kandidatenzahl
/// (Task #14, PCR-Vorbereitung, 2026-08-02): vorher war `GUMBEL_TOP_M` eine
/// reine Compile-Time-Konstante, gleich fuer JEDEN Suchaufruf, unabhaengig
/// vom tatsaechlichen Sim-Budget dieses Zugs. Mit Playout-Cap-Randomization
/// (KataGo-Vorbild, siehe `self_play.rs`) laufen im selben Prozess klassische
/// Voll-Suchen (400/600 Sims) UND sehr guenstige Cheap-Suchen (z.B. 150 Sims
/// oder weniger). Bei fixem M=16 wuerde eine Cheap-Suche mit z.B. 64 Sims
/// versuchen, 16 Kandidaten ueber `ceil(log2(16))=4` Sequential-Halving-Phasen
/// zu verteilen: 16*4=64 Sim-"Slots" (siehe `remaining_slots` unten) sind dann
/// schon aufgebraucht, nur um JEDEN Kandidaten EINMAL pro Phase zu besuchen --
/// keine Reserve mehr fuer die eigentliche Differenzierung (Sequential
/// Halving braucht MEHRERE Besuche pro Kandidat pro Phase, damit die
/// Q-Schaetzung, nach der die naechste Haelfte eliminiert wird, ueberhaupt
/// aussagekraeftig ist).
///
/// Formel: `m(budget) = clamp(round(budget / 16), 4, GUMBEL_TOP_M)`.
/// - Referenzteiler 16: bei den bisherigen Standard-Budgets ergibt
///   `round(400/16)=25` bzw. `round(600/16)=38`, beide werden vom oberen
///   Clamp auf `GUMBEL_TOP_M=16` gekappt -- IDENTISCHES Verhalten zur alten
///   fixen Konstante bei allen bisher produktiv genutzten Sim-Zahlen (400,
///   600). Regressionstest: `gumbel_top_m_for_budget_unchanged_at_400_and_600_sims`.
/// - Obere Grenze `GUMBEL_TOP_M`: der bisherige Paper-/mctx-Standardwert wird
///   durch die Skalierung nie ueberschritten -- keine unkalibrierte
///   Vergroesserung der Wurzelbreite ueber den bisher genutzten Bereich
///   hinaus.
/// - Untere Grenze 4: unter 4 Kandidaten verliert Sequential Halving an Sinn
///   (mit `ceil(log2(m))`-Phasen braucht selbst `m=2` schon eine
///   Halbierungs-Phase; bei `m=1` degeneriert die Suche zur reinen
///   Tiefensuche eines einzigen Zugs, siehe `candidates.len() <= 1`-Zweig
///   unten) -- 4 haelt auch bei sehr kleinen Cheap-Budgets eine minimale
///   Kandidaten-Diversitaet an der Wurzel.
/// - Dazwischen (z.B. Cheap-Suche mit 150 Sims -> `round(150/16)=9`):
///   proportional zum Budget, damit jeder Halbierungs-"Slot"
///   (`remaining_slots = remaining_phases * current.len()`, s.u.) im Schnitt
///   in einer aehnlichen Groessenordnung Sims pro Kandidat bleibt wie beim
///   bisherigen 400/600-Sims-Betrieb bei M=16.
pub fn gumbel_top_m_for_budget(sims: u32) -> usize {
    if let Some(m) = gumbel_top_m_override() {
        return m;
    }
    let raw = (sims as f64 / 16.0).round() as i64;
    raw.clamp(4, GUMBEL_TOP_M as i64) as usize
}

/// Fester Wurzelbreiten-Override via `MOSAIC_GUMBEL_TOP_M` (PREREG_
/// suchpfad_nachmessungen.md, Messung 2 -- m-Formel vs feste Breite bei
/// niedrigen Sims). `0`/nicht gesetzt/nicht parsbar = `None` = Formel
/// (Bestandsverhalten). Einmalig gelesen (OnceLock, #30-Muster); wirkt
/// auf JEDEN `gumbel_top_m_for_budget`-Aufruf, `m_prime = min(m, n_root)`
/// begrenzt weiterhin auf die legale Zugzahl.
fn gumbel_top_m_override() -> Option<usize> {
    static CELL: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let m = read_f64_env("MOSAIC_GUMBEL_TOP_M", 0.0);
        if m >= 1.0 { Some(m.round() as usize) } else { None }
    })
}

/// τ-Annealing-Schwelle fuer den SELF-PLAY-Zugwahl-Pfad via
/// `MOSAIC_TAU_ARGMAX_FROM_MOVE` (`evaluations/PREREG_search_path_remeasurements.md`,
/// Messung 3 -- "fruehe Zuege τ=1 (Sampling, Bestandsverhalten), ab einem
/// Schwellen-Zug argmax"). `0`/nicht gesetzt/nicht parsbar = `None` = AUS
/// (Bestandsverhalten: die GANZE Partie wird weiterhin proportional zur
/// Besuchsverteilung gesampelt, siehe `self_play::net_drafting_policy`).
/// Einmalig gelesen (OnceLock, #30-Muster). N>=1: ab dem N-ten Halbzug EINER
/// Partie (1-basiert, beide Spieler zusammen gezaehlt -- siehe
/// `self_play::play_net_self_play_game`s `move_number`-Zaehler) wird statt
/// gesampelt der argmax der bestehenden Besuchsverteilung gespielt
/// (Gleichstand: deterministisch der erste Eintrag, siehe
/// `self_play::argmax_index`). Vorab-Festlegung im PREREG: Schwelle 30 (grob
/// Runde 1+, siehe `evaluations/actions_per_round.md`: ~11 Zuege/Runde/
/// Spieler). Wirkt NUR im Self-Play-Pfad (`self_play::net_drafting_policy`,
/// einziger produktiver Aufrufer ist `run_net_self_play`/
/// `play_net_self_play_game`) -- der Arena-/GUI-Pfad
/// (`net_search_state_json`/`net_search_with_tree` in `lib.rs`) ruft weder
/// diese Funktion noch `net_drafting_policy` auf und bleibt unveraendert.
pub(crate) fn tau_argmax_from_move() -> Option<usize> {
    static CELL: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let n = read_f64_env("MOSAIC_TAU_ARGMAX_FROM_MOVE", 0.0);
        if n >= 1.0 { Some(n.round() as usize) } else { None }
    })
}

/// Gueltigkeitspruefung von `MOSAIC_ACTION_TEMP` -- `None` = ungueltig.
/// Eigene reine Funktion, damit die Pruefung isoliert testbar bleibt: der
/// Getter darunter cached prozessweit (OnceLock), zwei Werte im selben
/// Testprozess sind ueber ihn nicht pruefbar (gleiches Muster wie
/// `self_play::sanitize_deviate_prob`).
pub(crate) fn sanitize_action_temp(raw: f64) -> Option<u8> {
    if raw == 0.0 {
        Some(0)
    } else if raw == 1.0 {
        Some(1)
    } else if raw == 2.0 {
        Some(2)
    } else {
        None
    }
}

/// Aktionsabhaengige Temperatur der Self-Play-Zugwahl im NETZ-Pfad via
/// `MOSAIC_ACTION_TEMP` (`evaluations/PREREG_v25_window.md` par.14, Arme S2
/// und S5). `0`/nicht gesetzt/nicht parsbar = `false` = AUS
/// (Bestandsverhalten: `self_play::net_drafting_policy` sampelt weiter
/// proportional zu den ROHEN Besuchszahlen, also fest τ = 1). `1` = AN: die
/// Gewichte der Zugwahl werden zu `visits^(1/T(n))`, mit der Staffel aus
/// `self_play::action_temp_for` (`n` = Zahl der legalen Aktionen) -- genau
/// die Formel, die der HEURISTIK-Pfad seit dem Port von `self_play.py:172`
/// faehrt. Einmalig gelesen (OnceLock, #30-Muster), einmalige Warnung bei
/// ungueltigem Wert (`sanitize_action_temp` oben).
///
/// MODUS statt Skalierungsfaktor: `1` = die Staffel des Heuristik-Pfads
/// (`self_play::action_temp_for`), `2` = die glatte Form von 0,2 bis 0,8 ueber
/// die Aktionszahl (`self_play::action_temp_smooth`, par.14d, Nutzer-Vorgabe
/// 2026-09-07). Beide sind VORREGISTRIERTE Regime; ein freier Faktor waere
/// dagegen ein nicht vorregistrierter Freiheitsgrad, und gemessen werden soll
/// die Form selbst, nicht ihre Skalierung. `0` bleibt AUS und bitidentisch.
///
/// Wirkt NUR im Self-Play-Pfad (`self_play::net_drafting_policy`) und dort
/// NUR im Sampling-Zweig: `deterministic` und der τ-Zweig
/// (`tau_argmax_from_move`) spielen argmax und bleiben unberuehrt -- eine
/// streng monotone Transformation aendert keinen argmax. Der Arena-/GUI-Pfad
/// ruft `net_drafting_policy` gar nicht auf (siehe `tau_argmax_from_move`).
pub(crate) fn action_temp_mode() -> u8 {
    static CELL: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        let raw = read_f64_env("MOSAIC_ACTION_TEMP", 0.0);
        sanitize_action_temp(raw).unwrap_or_else(|| {
            eprintln!(
                "⚠️  MOSAIC_ACTION_TEMP={raw} ist weder 0 (aus), 1 (Staffel) noch 2 (glatt) -- bleibt AUS."
            );
            0
        })
    })
}

/// ε-Fenster des Denial-Tie-Breaks (PREREG_denial_tiebreak.md, Task E3) via
/// `MOSAIC_DENIAL_TIEBREAK_EPS` -- Default `0.0` = AUS = byte-identisches
/// Bestandsverhalten (`apply_denial_tiebreak`s Fruehausstieg liest diesen
/// Wert). Einmalig gelesen (OnceLock, #30-Muster, siehe `floor_shaping_
/// weight`/`gumbel_top_m_override` oben). ε liegt auf der completed-Q-Skala
/// ([0,1]-Gewinnwahrscheinlichkeit, siehe `completed_q_per_candidate`) --
/// KEINE separate Klemmung noetig, negative/absurd grosse Werte degenerieren
/// von selbst zu "nie ausserhalb des Fensters" bzw. "Fenster leer" in
/// `apply_denial_tiebreak_with`.
fn denial_tiebreak_eps() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_f64_env("MOSAIC_DENIAL_TIEBREAK_EPS", 0.0))
}

/// z-Schwelle des E3b-Unsicherheits-Fensters (PREREG_denial_tiebreak.md,
/// Abschnitt "E3b" -- Nachfolger von E3, siehe dortiges ERGEBNIS) via
/// `MOSAIC_DENIAL_UNCERT_Z` -- Default `0.0` = AUS = byte-identisches
/// Bestandsverhalten (`apply_denial_tiebreak_uncert_with`s Fruehausstieg
/// liest diesen Wert, gleiches Muster wie `denial_tiebreak_eps` oben).
/// Einmalig gelesen (OnceLock, #30-Muster). `z` skaliert den Zwei-Anteils-
/// Standardfehler in `denial_uncert_qualifies` -- KEINE separate Klemmung
/// noetig (negative Werte degenerieren von selbst zu "Fenster nie erfuellt
/// ausser bei exakter Q-Gleichheit").
fn denial_uncert_z() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_f64_env("MOSAIC_DENIAL_UNCERT_Z", 0.0))
}

/// Mindest-Besuchsanteil `f` des E3b-Besuchs-Gates (PREREG_denial_tiebreak.md,
/// Abschnitt "E3b") via `MOSAIC_DENIAL_MIN_VISIT_FRAC` -- Default `0,5`
/// (PREREG-Vorgabe). Nur wirksam, wenn `denial_uncert_z() > 0.0` (siehe
/// dortige Doku); gleiches OnceLock-Cache-Muster wie `denial_uncert_z`.
fn denial_min_visit_frac() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_f64_env("MOSAIC_DENIAL_MIN_VISIT_FRAC", 0.5))
}

/// Schaltet die Suche komplett auf Gumbel-AlphaZero um (Wurzel: Gumbel-Top-m
/// + Sequential Halving statt Dirichlet-Noise + PUCT; Tiefe≥1: neue
/// deterministische Auswahlregel statt `best_puct`; Policy-Ziel: completed-Q-
/// Softmax statt Besuchsanteil). Standardmaessig AUS, bis Phase 3 (Arena-
/// Validierung ohne Neu-Training) ein Ergebnis liefert -- gleiches Muster
/// wie `ACTIVE_LEAF`/`MIRROR_OTHER_VAL`.
pub const USE_GUMBEL_SEARCH: bool = true;

/// Schaltet die dynamic_sims-Entkopplung im Gumbel-Netzpfad frei (externer
/// Befund, 2026-07-20, siehe `net_effective_sims`). Standardmäßig AN
/// (Nutzer-Entscheidung, 2026-07-21) -- Arena-Ablation davor (n=100, Netz
/// fest auf 330 Sims vs. Heuristik unverändert bei 150) ergab 20:80 (20%),
/// innerhalb des Rauschbands der 22-26%-Bestmarke, kein klarer Effekt in
/// diesem einzelnen Test, aber auch keine Verschlechterung -- die
/// theoretische Begründung (Gumbel-Wurzelbreite ist fix, dynamic_sims'
/// Kopplung an die Aktionszahl hat dort keine Grundlage mehr) bleibt
/// unabhängig vom uneindeutigen Arena-Ergebnis gültig.
/// **WICHTIG für alle Aufrufstellen mit `base_sims`** (Server-Mensch-vs-KI,
/// `self_play.py --mode network`, Arena-Konstanten): `dynamic_sims` skalierte
/// einen Wert wie 150 bisher automatisch auf ~185-499 hoch (siehe
/// `evaluations/actions_per_round.md`) -- mit dieser Umstellung ist der
/// übergebene Wert jetzt die TATSÄCHLICHE Sims-Zahl, keine Basis mehr.
/// Bestehende `base_sims`-Werte ggf. entsprechend nach oben anpassen, um
/// dieselbe effektive Suchtiefe zu behalten (z.B. `arena.py`s bisheriges
/// `NET_SIMS=150` ⇒ vergleichbar wäre eher ~300-330 flach).
pub const DECOUPLE_NET_SIMS_FROM_ACTIONS: bool = true;

/// Sims-Skalierung für NETZGEFÜHRTE Suche (Gumbel oder PUCT-Legacy) --
/// externer Befund (2026-07-20): `mcts::dynamic_sims`s Kopplung an die
/// Aktionszahl war für die alte PUCT-Zwangs-Expansion begründet (mehr
/// Kandidaten -> mehr Sims nötig, sonst Breitensuche ohne Differenzierung).
/// Mit Gumbel-Top-m + Sequential Halving ist die Wurzelbreite FIX
/// (`GUMBEL_TOP_M`) -- 195 legale Aktionen kosten nicht mehr Suchaufwand
/// als 44, dieselben Sims werden unabhängig von der Aktionszahl sinnvoll
/// auf `GUMBEL_TOP_M` Kandidaten verteilt. Die Kopplung ist im Gumbel-Pfad
/// daher THEORETISCH eine Fehlallokation (Zusatzbudget an breiten Wurzeln,
/// wo es am wenigsten bringt; Einsparung an engen Stellungen, wo es am
/// meisten hilft) -- EMPIRISCH aber noch nicht bestätigt (siehe
/// `DECOUPLE_NET_SIMS_FROM_ACTIONS`-Kommentar), daher Toggle statt Standard.
/// Bei `USE_GUMBEL_SEARCH=true UND DECOUPLE_NET_SIMS_FROM_ACTIONS=true`:
/// `base_sims` unverändert zurückgeben. Sonst (inkl. PUCT-Legacy-Pfad, wo
/// `dynamic_sims` weiterhin seine ursprüngliche Begründung hat): normales
/// `dynamic_sims`-Verhalten. Betrifft NUR netzgeführte Suche -- die
/// Heuristik-MCTS (`mcts.rs`) behält `dynamic_sims` an ihren eigenen
/// Aufrufstellen unverändert (braucht die Skalierung weiterhin, da sie
/// klassisches PUCT+Widening ohne Gumbel nutzt).
pub fn net_effective_sims(base_sims: u32, num_actions: usize) -> u32 {
    if USE_GUMBEL_SEARCH && DECOUPLE_NET_SIMS_FROM_ACTIONS {
        base_sims
    } else {
        crate::mcts::dynamic_sims(base_sims, num_actions)
    }
}

/// Gumbel(0,1)-Ziehung: `-ln(-ln(U))`, `U ~ Uniform(0,1)` (offenes Intervall,
/// `U=0` waere `ln(0)=-inf`).
fn sample_gumbel<R: Rng + ?Sized>(rng: &mut R) -> f64 {
    let u: f64 = rng.random_range(f64::MIN_POSITIVE..1.0);
    -(-u.ln()).ln()
}

/// `σ(q) = (c_visit + max_N) · c_scale · q` -- siehe Modul-Kommentar.
fn gumbel_sigma(q: f64, max_n: u32) -> f64 {
    (GUMBEL_C_VISIT + max_n as f64) * gumbel_c_scale() * q
}

/// Eigener Netz-/DFS-Blattwert von `nid`, aus der Sicht des an DIESEM Knoten
/// ziehenden Spielers (`state.current_player`) -- NICHT `nodes[nid].value`
/// (das akkumuliert aus der Sicht des Spielers, der in `nid` HINEIN gezogen
/// ist, i.d.R. der GEGNER von `state.current_player`). Für `v_mix` brauchen
/// wir explizit die Perspektive des Spielers, dessen Kinder gerade bewertet
/// werden -- exakt dieselbe Perspektive, in der `nodes[cid].value/visits`
/// für Kinder von `nid` bereits akkumuliert (deren `player_who_acted` ist
/// der Zieher AN `nid`, siehe `make_node`-Aufruf beim Expandieren).
fn node_own_value(nodes: &[Node], nid: usize) -> f64 {
    nodes[nid].leaf_value[nodes[nid].state.current_player]
}

/// `v_mix` (§4 des Plans) -- PRIOR-gewichtet über besuchte Kinder von `nid`
/// (NICHT visit-gewichtet, ein leicht zu verwechselnder Punkt):
/// `v_mix = (v(nid) + N_total · Σ_besucht[π(a)·Q(a)] / Σ_besucht[π(a)]) / (1 + N_total)`.
/// Fällt bei `N_total=0` (noch kein Kind besucht) exakt auf `v(nid)` zurück.
fn v_mix(nodes: &[Node], nid: usize) -> f64 {
    let v_node = node_own_value(nodes, nid);
    let n_total: f64 = nodes[nid].children.iter().map(|&c| nodes[c].visits as f64).sum();
    if n_total <= 0.0 {
        return v_node;
    }
    let mut prior_sum = 0.0f64;
    let mut weighted_q_sum = 0.0f64;
    for &c in &nodes[nid].children {
        if nodes[c].visits == 0 {
            continue;
        }
        let p = (nodes[c].prior as f64).max(1e-9);
        let q = nodes[c].value / nodes[c].visits as f64;
        prior_sum += p;
        weighted_q_sum += p * q;
    }
    if prior_sum <= 0.0 {
        return v_node;
    }
    (v_node + n_total * (weighted_q_sum / prior_sum)) / (1.0 + n_total)
}

/// `(Prior, completed Q)` je Kandidat von `nid`, Reihenfolge: erst
/// `children` (besucht → eigenes Q), dann `untried` (unbesucht → `v_mix`,
/// derselbe Wert für alle unbesuchten Kandidaten desselben Knotens).
fn completed_q_per_candidate(nodes: &[Node], nid: usize) -> Vec<(f64, f64)> {
    let vmix = v_mix(nodes, nid);
    let mut out: Vec<(f64, f64)> =
        Vec::with_capacity(nodes[nid].children.len() + nodes[nid].untried.len());
    for &c in &nodes[nid].children {
        let prior = nodes[c].prior as f64;
        let q = if nodes[c].visits > 0 { nodes[c].value / nodes[c].visits as f64 } else { vmix };
        out.push((prior, q));
    }
    for (_, prior) in &nodes[nid].untried {
        out.push((*prior as f64, vmix));
    }
    out
}

// ── PREREG_implicit_minimax_backup.md par.1: Implicit-Minimax-Backups
// (Baier/Winands) -- additiver Backup-/Selektionspfad, siehe `Node::im_value`-
// Doku fuer die Perspektiv-Konvention.

/// Reine Mischformel `Q = (1-alpha)*Q_MC + alpha*v_IM` (PREREG par.1). Kein
/// Env-/Node-Zugriff -- direkt testbar, gleiches Trennungsmuster wie
/// `calibrate_win_prob_with`. Early-Out bei `alpha==0.0` (Default): gibt
/// `q_mc` UNVERAENDERT zurueck, byte-identisches Bestandsverhalten (keine
/// Rundungsdifferenz durch die Mischrechnung selbst).
pub(crate) fn mix_q_with_implicit_minimax(q_mc: f64, v_im: f64, alpha: f64) -> f64 {
    if alpha == 0.0 {
        return q_mc;
    }
    (1.0 - alpha) * q_mc + alpha * v_im
}

/// Backup-Kern (PREREG par.1): aktualisiert `nodes[nid].im_value` per
/// Minimax ueber die BESUCHTEN Kinder von `nid`, aus der Sicht des an `nid`
/// ziehenden Spielers (`nodes[nid].state.current_player`). Kinder von `nid`
/// teilen sich per Konstruktion GENAU diese Perspektive als ihr eigenes
/// `player_who_acted` (derselbe Grund, aus dem `completed_q_per_candidate`s
/// Kinder-Q-Werte ohne Vorzeichenwechsel vergleichbar sind) -- deshalb reicht
/// ein direkter Index `im_value[mover]` je Kind, KEINE Negation wie bei
/// alternierendem Negamax. Minimax = der Zieher waehlt das fuer sich selbst
/// beste besuchte Kind; DESSEN VOLLER `im_value`-Vektor (beide Spieler) wird
/// uebernommen -- nicht nur die eigene Komponente, denn die Wahl legt fest,
/// welcher Zweig ueberhaupt weitergespielt wird, und damit AUCH den Wert des
/// Gegners. Ohne besuchte Kinder (frischer Blattknoten): unveraendert, bleibt
/// der bei der Knotenerzeugung gesetzte `leaf_value`-Wert stehen ("Blatt/
/// Neuexpansion: v_IM = Netz-Value des Knotens", PREREG par.1). Reine
/// Arithmetik, kein Netz-/RNG-Zugriff -- wird daher IMMER mitgefuehrt,
/// unabhaengig vom `MOSAIC_IMPLICIT_MINIMAX_A`-Knopf (siehe `backprop_path`).
fn update_im_value_backup(nodes: &mut [Node], nid: usize) {
    // Klasse W (par.3b): am Zufallsknoten waehlt niemand -- dort ist der
    // implizite Wert der besuchsgewichtete Mittelwert der Ausgaenge
    // (Erwartungswert), nicht das Maximum.
    if nodes[nid].dice == DiceNodeKind::Chance {
        let (mut sum, mut n) = ([0.0f64; 2], 0.0f64);
        for &c in &nodes[nid].children {
            let w = nodes[c].visits as f64;
            if w > 0.0 {
                sum[0] += w * nodes[c].im_value[0];
                sum[1] += w * nodes[c].im_value[1];
                n += w;
            }
        }
        if n > 0.0 {
            nodes[nid].im_value = [sum[0] / n, sum[1] / n];
        }
        return;
    }
    let mover = nodes[nid].state.current_player;
    let mut best: Option<[f64; 2]> = None;
    let mut best_score = f64::NEG_INFINITY;
    for &c in &nodes[nid].children {
        if nodes[c].visits == 0 {
            continue;
        }
        let score = nodes[c].im_value[mover];
        if score > best_score {
            best_score = score;
            best = Some(nodes[c].im_value);
        }
    }
    if let Some(v) = best {
        nodes[nid].im_value = v;
    }
}

/// Gemeinsamer Backprop-Kern der drei (vormals duplizierten) Backprop-
/// Stellen in `build_gumbel_tree_inner` (`descend_and_backprop` + beide
/// `visit_candidate!`-Zweige): aktualisiert `visits`/`value` (Bestands-
/// verhalten, UNVERAENDERT -- byte-identische Rechenreihenfolge wie vorher)
/// UND -- additiv, PREREG_implicit_minimax_backup.md par.1 -- `im_value`
/// entlang desselben Pfads von `leaf_nid` bis zur Wurzel. `update_im_value_
/// backup` laeuft fuer JEDEN Knoten NACH dessen `visits`/`value`-Update, aber
/// noch INNERHALB derselben Schleifeniteration -- alle Geschwister-Kinder
/// weiter unten im Baum haben ihren `im_value` zu diesem Zeitpunkt bereits
/// aus fruaheren Besuchen (oder eben JETZT, auf demselben Pfad) korrekt
/// gesetzt.
fn backprop_path(nodes: &mut [Node], leaf_nid: usize) {
    let value = nodes[leaf_nid].leaf_value;
    // Klasse S (Bauplan 6.2 Punkt 4): zweiter Akkumulator mit dem
    // unvermischten Wert, gleiche Perspektive wie `value`. Im Bestand
    // `own_leaf_value == leaf_value`, also `own_value_sum == value`.
    let own = nodes[leaf_nid].own_leaf_value;
    // Klasse S, Modus B (par.5c): Gegnerpunkte des Blatts, Perspektive fest der
    // Stoerer (kein Index nach `player_who_acted`). Ausserhalb von Modus B
    // `None`: kein Knoten wird beruehrt.
    let opp_pts = nodes[leaf_nid].aggr_opp_pts_leaf;
    // Zweiter Wurzelwert: P(Sieg) des Blatts, gleiche Perspektive wie `value`.
    let win_p = nodes[leaf_nid].win_p_leaf;
    let mut cur = Some(leaf_nid);
    while let Some(i) = cur {
        nodes[i].visits += 1;
        nodes[i].value += value[nodes[i].player_who_acted];
        nodes[i].own_value_sum += own[nodes[i].player_who_acted];
        nodes[i].win_p_sum += win_p[nodes[i].player_who_acted];
        if let Some(x) = opp_pts {
            nodes[i].aggr_opp_pts_sum += x;
            nodes[i].aggr_opp_pts_n += 1;
        }
        update_im_value_backup(nodes, i);
        cur = nodes[i].parent;
    }
}

/// Wie [`completed_q_per_candidate`], aber die Q-Komponente besuchter Kinder
/// wird per `alpha` mit `im_value` gemischt (`mix_q_with_implicit_minimax`,
/// PREREG par.1). NUR fuer die Tiefe-≥1-Selektion (`gumbel_select_child`) --
/// bewusst NICHT als Ersatz fuer `completed_q_per_candidate` selbst, dessen
/// bestehende Aufrufstellen (`root_completed_q_policy`/`root_completed_q_raw`
/// -- die nach aussen gegebenen Policy-Targets -- sowie die Wurzel-Tie-
/// Break-Sonden) UNVERAENDERT bleiben (minimal-invasive Designentscheidung,
/// siehe Abnahmebericht: Mischung wirkt nur auf die interne Suchselektion,
/// nie auf trainingsrelevante Ausgaben). Unbesuchte Kandidaten bekommen wie
/// bisher `v_mix` OHNE Mischung -- kein `im_value` vorhanden, da noch nicht
/// expandiert. Bei `alpha==0.0` liefert `mix_q_with_implicit_minimax` fuer
/// jedes besuchte Kind exakt `q_mc` zurueck -- Ergebnis dann zahlengleich zu
/// `completed_q_per_candidate` (siehe Paritaetstest).
fn completed_q_per_candidate_mixed(nodes: &[Node], nid: usize, alpha: f64) -> Vec<(f64, f64)> {
    let vmix = v_mix(nodes, nid);
    let mover = nodes[nid].state.current_player;
    let mut out: Vec<(f64, f64)> =
        Vec::with_capacity(nodes[nid].children.len() + nodes[nid].untried.len());
    for &c in &nodes[nid].children {
        let prior = nodes[c].prior as f64;
        let q = if nodes[c].visits > 0 {
            let q_mc = nodes[c].value / nodes[c].visits as f64;
            mix_q_with_implicit_minimax(q_mc, nodes[c].im_value[mover], alpha)
        } else {
            vmix
        };
        out.push((prior, q));
    }
    for (_, prior) in &nodes[nid].untried {
        out.push((*prior as f64, vmix));
    }
    out
}

/// Softmax über `f64`-Scores (eigene Kopie statt `net::softmax`, das auf
/// `f32` arbeitet -- Gumbel-Score-Summen (Log-Prior + σ(Q)) profitieren von
/// der zusätzlichen Präzision).
fn softmax_f64(scores: &[f64]) -> Vec<f64> {
    let m = scores.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let exps: Vec<f64> = scores.iter().map(|&x| (x - m).exp()).collect();
    let sum: f64 = exps.iter().sum();
    if sum > 0.0 {
        exps.iter().map(|&e| e / sum).collect()
    } else {
        vec![1.0 / scores.len().max(1) as f64; scores.len()]
    }
}

/// `π'_node(a) = softmax(ln(prior(a)) + σ(completedQ(a)))` über
/// `children ∪ untried` von `nid`, gleiche Reihenfolge wie
/// `completed_q_per_candidate`. `max_N` (für σ) = größte Besuchszahl unter
/// `nid`s Kindern JETZT (wächst über die Suche).
fn improved_policy(nodes: &[Node], nid: usize) -> Vec<f64> {
    let max_n = nodes[nid].children.iter().map(|&c| nodes[c].visits).max().unwrap_or(0);
    let cq = completed_q_per_candidate(nodes, nid);
    let scores: Vec<f64> =
        cq.iter().map(|&(p, q)| p.max(1e-9).ln() + gumbel_sigma(q, max_n)).collect();
    softmax_f64(&scores)
}

/// Wie [`improved_policy`], aber ueber `completed_q_per_candidate_mixed`
/// (PREREG_implicit_minimax_backup.md par.1) statt der ungemischten
/// `completed_q_per_candidate` -- NUR fuer `gumbel_select_child` (Tiefe-≥1-
/// Selektion), siehe dortige Doku fuer die minimal-invasive Scope-
/// Entscheidung. Bei `alpha==0.0` zahlengleich zu `improved_policy` (die
/// Mischformel selbst ist dann ein Early-Out, siehe `mix_q_with_implicit_
/// minimax`).
fn improved_policy_mixed(nodes: &[Node], nid: usize, alpha: f64) -> Vec<f64> {
    let max_n = nodes[nid].children.iter().map(|&c| nodes[c].visits).max().unwrap_or(0);
    let cq = completed_q_per_candidate_mixed(nodes, nid, alpha);
    let scores: Vec<f64> =
        cq.iter().map(|&(p, q)| p.max(1e-9).ln() + gumbel_sigma(q, max_n)).collect();
    softmax_f64(&scores)
}

/// PUCT: bestes Kind = argmax Q + c·P·√N_parent/(1+N_child). Priors über die
/// Kinder normalisiert (wie agents/mcts.py `_best_child`).
fn best_puct(nodes: &[Node], nid: usize, c_puct: f64) -> usize {
    let sqrt_pv = (nodes[nid].visits.max(1) as f64).sqrt();
    let psum: f64 = nodes[nid]
        .children
        .iter()
        .map(|&c| nodes[c].prior as f64)
        .sum::<f64>()
        .max(1e-8);
    let mut best = nodes[nid].children[0];
    let mut best_score = f64::NEG_INFINITY;
    for &cid in &nodes[nid].children {
        let n = nodes[cid].visits as f64;
        let q = if n > 0.0 { nodes[cid].value / n } else { 0.0 };
        let p = nodes[cid].prior as f64 / psum;
        let score = q + c_puct * p * sqrt_pv / (1.0 + n);
        if score > best_score {
            best_score = score;
            best = cid;
        }
    }
    best
}

/// Meistbesuchtes Wurzelkind (Tiebreak: Mittelwert Q, dann Prior) — Pendant
/// zu `mcts::best_root_child`. Externer Bugfix-Hinweis (2026-07-20): ein
/// reines `max_by_key(|c| nodes[c].visits)` ist hier ein echter Bug --
/// Rusts `max_by_key`/`max_by` liefern bei Gleichstand das LETZTE Maximum,
/// Kinder werden aber in ABSTEIGENDER Prior-Reihenfolge expandiert (siehe
/// `build_net_tree`s `untried.remove(0)`), das letzte (gleichstehende) Kind
/// ist also das mit dem NIEDRIGSTEN Prior im behaltenen Set. Besuchsgleich-
/// stand ist in frühen, hochverzweigten Runden wegen der (jetzt engeren,
/// aber nicht eliminierten) Voll-Expansions-Neigung der Normalfall --
/// ohne Tiebreak würde dort systematisch der am schlechtesten bewertete
/// Kandidat gespielt.
fn best_root_child(nodes: &[Node], children: &[usize]) -> Option<usize> {
    children.iter().copied().max_by(|&a, &b| {
        let qa = if nodes[a].visits > 0 { nodes[a].value / nodes[a].visits as f64 } else { 0.0 };
        let qb = if nodes[b].visits > 0 { nodes[b].value / nodes[b].visits as f64 } else { 0.0 };
        nodes[a]
            .visits
            .cmp(&nodes[b].visits)
            .then(qa.partial_cmp(&qb).unwrap_or(std::cmp::Ordering::Equal))
            .then(nodes[a].prior.partial_cmp(&nodes[b].prior).unwrap_or(std::cmp::Ordering::Equal))
    })
}

/// Tiefe-≥1-Auswahl über `children ∪ untried` von `nid` (Gumbel-Pendant zu
/// `best_puct`, §6 des Plans, JETZT mctx-treu ohne PUCT-geerbte Forced-
/// Expansion/Widening-Cap-Sonderbehandlung -- Paket 2 des Speed-Bündels,
/// 2026-07-22): `argmax[π'_node(a) − N(a)/(1+ΣN)]` über ALLE Kandidaten,
/// unbesuchte (untried) zählen mit `N(a)=0`, exakt wie mctx' `action_selection.py`
/// (vorher: nur über `nodes[nid].children`, WELCHE Kandidaten überhaupt als
/// Kind entstehen durften, entschied ein separater Progressive-Widening-Cap
/// -- beides jetzt entfernt, siehe `descend_and_backprop`).
///
/// Rückgabe: Index INNERHALB des Kombi-Vektors (`completed_q_per_candidate`-
/// Reihenfolge: erst `children`, dann `untried`). `< children.len()` heißt
/// bestehendes Kind (`nodes[nid].children[idx]`), sonst unbesuchter Kandidat
/// bei Offset `idx - children.len()` in `nodes[nid].untried` -- der Aufrufer
/// entscheidet anhand dieses Index, ob deszendiert oder on-demand expandiert
/// wird.
///
/// PREREG_implicit_minimax_backup.md par.1: EINZIGE Stelle, an der die
/// Implicit-Minimax-Beimischung wirkt (`MOSAIC_IMPLICIT_MINIMAX_A` ueber
/// `search_config.implicit_minimax_alpha`, PREREG_agent_encapsulation.md
/// par.4 Punkt 4, Pilot-Migration) -- bei `alpha==0.0` (Default) exakt der
/// ungemischte `improved_policy`-Aufruf von vorher, kein zusaetzlicher
/// Rechenpfad (Byte-Identitaet).
fn gumbel_select_child(nodes: &[Node], nid: usize, search_config: &SearchConfig) -> usize {
    let alpha = search_config.implicit_minimax_alpha;
    let policy = if alpha == 0.0 {
        improved_policy(nodes, nid)
    } else {
        improved_policy_mixed(nodes, nid, alpha)
    };
    let n_children = nodes[nid].children.len();
    let sum_n: f64 = nodes[nid].children.iter().map(|&c| nodes[c].visits as f64).sum();
    let mut best = 0usize;
    let mut best_adv = f64::NEG_INFINITY;
    for (i, &p) in policy.iter().enumerate() {
        let n_a = if i < n_children { nodes[nodes[nid].children[i]].visits as f64 } else { 0.0 };
        let adv = p - n_a / (1.0 + sum_n);
        if adv > best_adv {
            best_adv = adv;
            best = i;
        }
    }
    best
}

/// Finale Wurzel-Zugwahl im Gumbel-Modus (§7 des Plans, `gumbel_scale=0` für
/// Arena/Produktion -- keine Ziehung): unter den Wurzelkindern mit
/// `N(a) == max_a N(a)` (den Sequential-Halving-Überlebenden), `argmax[
/// ln(prior(a)) + σ(completedQ(a))]`. Für besuchte Überlebende ist
/// `completedQ` immer das eigene Q (nie `v_mix`, siehe `completed_q`-
/// Kommentar), daher direkt `value/visits` statt der vollen
/// `completed_q_per_candidate`-Maschinerie.
fn gumbel_final_root_action(nodes: &[Node]) -> Option<usize> {
    let children = &nodes[0].children;
    if children.is_empty() {
        return None;
    }
    let max_n = children.iter().map(|&c| nodes[c].visits).max().unwrap_or(0);
    children
        .iter()
        .copied()
        .filter(|&c| nodes[c].visits == max_n)
        .max_by(|&a, &b| {
            let score = |cid: usize| -> f64 {
                let prior = (nodes[cid].prior as f64).max(1e-9);
                let q = if nodes[cid].visits > 0 { nodes[cid].value / nodes[cid].visits as f64 } else { 0.0 };
                prior.ln() + gumbel_sigma(q, max_n)
            };
            score(a).partial_cmp(&score(b)).unwrap_or(std::cmp::Ordering::Equal)
        })
}

// ── PREREG_denial_tiebreak.md (Task E3): Denial-Tie-Break an der Wurzel ────
//
// Unter allen Wurzelkindern, deren completed-Q im ε-Fenster um das der
// `gumbel_final_root_action`-Basisaktion liegt (quasi-gleichwertige Züge),
// spielt die Suche stattdessen den Zug mit der NIEDRIGSTEN prognostizierten
// Gegner-Punktzahl (aus Wurzelspieler-Sicht). ε=0.0 (Default) => sofortiger
// Return der Basisaktion, kein zusätzlicher Vergleich, kein Netz-/RNG-
// Verbrauch -- byte-identisches Bestandsverhalten (gleiches Additiv-Muster
// wie `MOSAIC_FLOOR_SHAPING_W`/`MOSAIC_TAU_ARGMAX_FROM_MOVE`).

static DENIAL_TIEBREAK_FIRED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static DENIAL_TIEBREAK_TOTAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Zaehlt eine Denial-Tie-Break-Auswertung -- nur erreicht, wenn `ε>0` UND
/// das Netz einen `opp_points`-Kopf hat (siehe `apply_denial_tiebreak_with`s
/// Fruehausstiege; bei `ε=0`/Legacy-Netz bleiben BEIDE Zaehler unveraendert,
/// keine "leere" Buchung). `fired`: true, wenn tatsaechlich eine ANDERE
/// Aktion als die Gumbel-Basisaktion gewaehlt wurde. Billiges Debug-
/// Instrument fuer die PREREG-Messgroesse "Anteil getauschter Zuege" -- zwei
/// `AtomicU64`, `Ordering::Relaxed` (keine kausale Abhaengigkeit anderer
/// Zustandsaenderungen an diesem Zaehler, gleiches Muster wie
/// `profiling.rs`s Zaehler-Paare).
fn note_denial_tiebreak(fired: bool) {
    DENIAL_TIEBREAK_TOTAL.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    if fired {
        DENIAL_TIEBREAK_FIRED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

/// Snapshot `(fired, total)` der Denial-Tie-Break-Zaehler -- fuer die
/// Stichproben-Auswertung "wie oft feuert der Tie-Break" aus
/// PREREG_denial_tiebreak.md.
pub fn denial_tiebreak_stats() -> (u64, u64) {
    (
        DENIAL_TIEBREAK_FIRED.load(std::sync::atomic::Ordering::Relaxed),
        DENIAL_TIEBREAK_TOTAL.load(std::sync::atomic::Ordering::Relaxed),
    )
}

/// Setzt beide Denial-Tie-Break-Zaehler zurueck (Test-/Mess-Helfer, gleiches
/// Muster wie `profiling::reset_all`).
pub fn reset_denial_tiebreak_stats() {
    DENIAL_TIEBREAK_FIRED.store(0, std::sync::atomic::Ordering::Relaxed);
    DENIAL_TIEBREAK_TOTAL.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// Perspektiv-Logik des Denial-Tie-Breaks (Implementierungsauftrag Punkt 2):
/// `Node::points_forecast`/`opp_points_forecast` sind IMMER ego-
/// perspektivisch bezüglich `nodes[cid].state.current_player` (siehe
/// `node_from_net_outputs`/Task #28), NICHT zwingend bezüglich des an der
/// WURZEL ziehenden Spielers `root_player` -- die meisten Aktionen wechseln
/// den Zieher (`GameState::switch_player`), manche mehrstufigen Aktionen
/// (z.B. `ChooseDrawStackSlot`, siehe `moves.rs`-Kommentar "über zwei
/// Spielerentscheidungen ... ohne switch_player()") NICHT. Zwei Fälle:
///   - Kind-Zieher == `root_player` (Zug wechselt NICHT): das Kind bewertet
///     mit seinem EIGENEN `points_forecast` weiterhin die Punkte von
///     `root_player` selbst -- der gesuchte GEGNER-Wert steckt in seinem
///     `opp_points_forecast`.
///   - Kind-Zieher == `1 - root_player` (Normalfall, Zug wechselt): das Kind
///     bewertet mit seinem EIGENEN `points_forecast` bereits die Punkte
///     SEINES Ziehers, also des WURZEL-GEGNERS -- direkt verwenden;
///     `opp_points_forecast` wäre hier fälschlich wieder `root_player`s
///     eigene Punkte.
/// `None`, wenn der jeweils benötigte Wert am Kind fehlt (sollte bei
/// vorhandenem `opp_points`-Kopf nicht vorkommen -- Aufrufer-Gating in
/// `apply_denial_tiebreak_with` prüft das netzweit an der Wurzel; hier
/// trotzdem defensiv `Option` statt `unwrap`).
fn opp_points_forecast_from_root_perspective(nodes: &[Node], root_player: usize, cid: usize) -> Option<f64> {
    let child = &nodes[cid];
    let raw = if child.state.current_player == root_player {
        child.opp_points_forecast
    } else {
        child.points_forecast
    };
    raw.map(|v| v as f64)
}

/// Reiner Entscheidungskern des Denial-Tie-Breaks, OHNE Env-Var-Zugriff --
/// nimmt `eps` als Parameter statt ihn aus dem Prozess-weiten `OnceLock`-
/// Cache (`denial_tiebreak_eps()`) zu lesen (gleiches Trennungsmuster wie
/// `blended_leaf_win_prob`/`_with`), damit Tests das Fenster ohne die
/// "einmal pro Prozess gecacht"-Falle direkt durchspielen können.
///
/// Kandidatenmenge: NUR `nodes[0].children` (dieselbe Population, über die
/// bereits `gumbel_final_root_action` entscheidet) -- bewusst NICHT
/// `nodes[0].untried`: unbesuchte Kandidaten haben nie einen eigenen
/// `make_node`-Aufruf gesehen (kein `points_forecast`/`opp_points_forecast`
/// vorhanden) und teilen sich ohnehin alle denselben `v_mix`-Platzhalter
/// statt einer echten completed-Q-Schätzung (siehe `completed_q_per_
/// candidate`) -- kein "quasi-gleichwertiger Zug" im Sinne der PREREG. Ein
/// Einbezug würde IMMER den im PREREG als Fallback erlaubten Zusatz-Batch-
/// Forward erzwingen; da `baseline` (`gumbel_final_root_action`) ohnehin nie
/// aus `untried` kommt, bleibt die Tie-Break-Population konsistent zur
/// Baseline-Auswahl. KOSTEN dieser Funktion: NULL zusätzliche Netz-Forward-
/// Pässe -- jedes Wurzelkind hat seinen `points_forecast`/`opp_points_
/// forecast` bereits bei seiner eigenen `make_node`-Expansion berechnet
/// bekommen (siehe `node_from_net_outputs`), hier nur zusätzlich gelesen
/// statt (wie vorher) nach der Blattwert-Blendung verworfen.
fn apply_denial_tiebreak_with(nodes: &[Node], baseline: usize, eps: f64) -> usize {
    if eps <= 0.0 {
        return baseline;
    }
    if nodes[0].opp_points_forecast.is_none() {
        warn_missing_opp_head_for_denial_tiebreak_once();
        return baseline;
    }
    let children = &nodes[0].children;
    if children.len() <= 1 {
        note_denial_tiebreak(false);
        return baseline;
    }
    let Some(baseline_pos) = children.iter().position(|&c| c == baseline) else {
        // Sollte nie vorkommen (`gumbel_final_root_action` waehlt IMMER aus
        // `nodes[0].children`) -- defensiv trotzdem unveraendert zurueck
        // statt zu paniken.
        return baseline;
    };
    let root_player = nodes[0].state.current_player;
    let cq = completed_q_per_candidate(nodes, 0);
    let best_q = cq[baseline_pos].1;
    let mut chosen_idx = baseline_pos;
    let mut chosen_opp = opp_points_forecast_from_root_perspective(nodes, root_player, baseline);
    for (i, &cid) in children.iter().enumerate() {
        if i == baseline_pos {
            continue;
        }
        if cq[i].1 < best_q - eps {
            continue; // ausserhalb des Aequivalenzfensters
        }
        let Some(opp) = opp_points_forecast_from_root_perspective(nodes, root_player, cid) else {
            continue;
        };
        if chosen_opp.is_none_or(|b| opp < b) {
            chosen_opp = Some(opp);
            chosen_idx = i;
        }
    }
    let chosen = children[chosen_idx];
    note_denial_tiebreak(chosen != baseline);
    chosen
}

// ── PREREG_denial_tiebreak.md, Abschnitt "E3b": Denial-Tie-Break mit
// UNSICHERHEITS-Fenster -- ersetzt E3s rohe ε-Q-Differenz (dort refutiert,
// siehe ERGEBNIS oben: der Suchsieger traegt Auswahl-Bias, Fenster-Nachbarn
// mit wenig Besuchen sind real oft schlechter als ε) durch ein besuchs-
// gewichtetes Aequivalenz-Kriterium. E3 (`MOSAIC_DENIAL_TIEBREAK_EPS`)
// bleibt UNVERAENDERT bestehen (Default AUS) -- E3b ist ein ZWEITER,
// alternativer Mechanismus an derselben Stelle, keine Ablösung im Code.

/// Reines E3b-Qualifikations-Kriterium (PREREG_denial_tiebreak.md, Abschnitt
/// "E3b"), OHNE Env-/Node-Zugriff -- direkt mit synthetischen Werten testbar
/// (gleiches Trennungsmuster wie `apply_denial_tiebreak_with`/`calibrate_
/// win_prob_with`). Kandidat `a` (`n_a` Besuche, completed-Q `q_a`) gilt als
/// gleichwertig zum Sieger `b` (`n_b`, `q_b`), wenn BEIDE Bedingungen halten:
///
/// 1. Besuchs-Gate: `n_a >= min_visit_frac * n_b` -- eliminiert die im
///    Sequential Halving frueh weggehalbierten Kandidaten (vergleichbare
///    Schaetzerqualitaet wie der Sieger).
/// 2. Unsicherheits-Fenster: `q_b - q_a <= z * SE`, mit dem Zwei-Anteils-
///    Standardfehler `SE = sqrt(Q_pool*(1-Q_pool)*(1/n_a+1/n_b))`,
///    `Q_pool = (q_a*n_a + q_b*n_b)/(n_a+n_b)` (defensiv auf `[0,1]`
///    geklemmt -- completed-Q ist eine Gewinnwahrscheinlichkeit und sollte
///    dort ohnehin liegen, der Clamp schuetzt nur vor Gleitkomma-
///    Ausreissern knapp ausserhalb der Grenzen).
///
/// Randfall `n_a<=0.0 || n_b<=0.0` (Division durch 0 in `1/n_a`/`1/n_b`
/// waere undefiniert) ODER `SE<=0.0` (Q_pool exakt auf `0`/`1` geklemmt --
/// bei gueltigen `[0,1]`-Q-Werten impliziert das ohnehin schon `q_a==q_b`,
/// der Test bleibt trotzdem als explizite Absicherung stehen): qualifiziert
/// dann NUR bei exakter Q-Gleichheit (PREREG: "behandle N=0/SE=0 sauber").
///
/// `z<=0.0` ist HIER bewusst NICHT gesondert behandelt (kein Early-Return) --
/// das AUS-Verhalten des Gesamt-Features lebt in `apply_denial_tiebreak_
/// uncert_with`s eigenem Fruehausstieg (byte-identisch + keine Zaehler-
/// Buchung), diese reine Funktion bleibt fuer JEDES `z` (auch `<=0`)
/// mathematisch wohldefiniert und direkt testbar.
pub(crate) fn denial_uncert_qualifies(n_a: f64, q_a: f64, n_b: f64, q_b: f64, z: f64, min_visit_frac: f64) -> bool {
    if n_a < min_visit_frac * n_b {
        return false;
    }
    if n_a <= 0.0 || n_b <= 0.0 {
        return q_a == q_b;
    }
    let q_pool = ((q_a * n_a + q_b * n_b) / (n_a + n_b)).clamp(0.0, 1.0);
    let se_sq = q_pool * (1.0 - q_pool) * (1.0 / n_a + 1.0 / n_b);
    if se_sq <= 0.0 {
        return q_a == q_b;
    }
    q_b - q_a <= z * se_sq.sqrt()
}

/// E3b-Variante von [`apply_denial_tiebreak_with`]: ersetzt dessen rohes
/// ε-Fenster durch `denial_uncert_qualifies` (Besuchs-Gate + Unsicherheits-
/// Fenster um die completed-Q-Differenz zum Sieger). Gleiches Trennungs-
/// muster: reiner Entscheidungskern, `z`/`min_visit_frac` als Parameter statt
/// aus den Env-Var-Caches gelesen. `z<=0.0` -> sofortiger Return der
/// Basisaktion, KEIN Vergleich, KEINE Zaehler-Buchung -- byte-identisches
/// Bestandsverhalten, exakt wie `apply_denial_tiebreak_with`s `eps<=0.0`-
/// Fruehausstieg. Kandidatenmenge/opp-Kopf-Gating/Perspektiven-Logik IDENTISCH
/// zu `apply_denial_tiebreak_with` (siehe dortige Kommentare fuer die
/// Begruendung, insbesondere warum NUR `nodes[0].children`, nicht `untried`,
/// betrachtet wird). Bucht DENSELBEN prozessweiten Debug-Zaehler
/// (`note_denial_tiebreak`/`denial_tiebreak_stats`) wie der E3-Pfad -- die
/// Feuerrate ist laut PREREG Stufe 1 das Entscheidungsinstrument fuer BEIDE
/// Mechanismen, und `apply_denial_tiebreak` stellt (Abbruch bei `eps>0 &&
/// z>0`) sicher, dass zu jedem Zeitpunkt hoechstens EINER der beiden Pfade
/// aktiv ist, ein gemeinsamer Zaehler also nie Ergebnisse zweier Mechanismen
/// vermischt.
fn apply_denial_tiebreak_uncert_with(nodes: &[Node], baseline: usize, z: f64, min_visit_frac: f64) -> usize {
    if z <= 0.0 {
        return baseline;
    }
    if nodes[0].opp_points_forecast.is_none() {
        warn_missing_opp_head_for_denial_tiebreak_once();
        return baseline;
    }
    let children = &nodes[0].children;
    if children.len() <= 1 {
        note_denial_tiebreak(false);
        return baseline;
    }
    let Some(baseline_pos) = children.iter().position(|&c| c == baseline) else {
        // Siehe `apply_denial_tiebreak_with`-Kommentar: sollte nie vorkommen,
        // defensiv trotzdem unveraendert zurueck statt zu paniken.
        return baseline;
    };
    let root_player = nodes[0].state.current_player;
    let cq = completed_q_per_candidate(nodes, 0);
    let n_b = nodes[baseline].visits as f64;
    let q_b = cq[baseline_pos].1;
    let mut chosen_idx = baseline_pos;
    let mut chosen_opp = opp_points_forecast_from_root_perspective(nodes, root_player, baseline);
    for (i, &cid) in children.iter().enumerate() {
        if i == baseline_pos {
            continue;
        }
        let n_a = nodes[cid].visits as f64;
        let q_a = cq[i].1;
        if !denial_uncert_qualifies(n_a, q_a, n_b, q_b, z, min_visit_frac) {
            continue; // ausserhalb des Aequivalenzfensters oder zu wenig Besuche
        }
        let Some(opp) = opp_points_forecast_from_root_perspective(nodes, root_player, cid) else {
            continue;
        };
        if chosen_opp.is_none_or(|b| opp < b) {
            chosen_opp = Some(opp);
            chosen_idx = i;
        }
    }
    let chosen = children[chosen_idx];
    note_denial_tiebreak(chosen != baseline);
    chosen
}

/// Reine Guard-Funktion des E3/E3b-Konfigurationskonflikts (siehe
/// `apply_denial_tiebreak`), OHNE Env-Zugriff -- direkt mit synthetischen
/// `eps`/`z`-Werten testbar (`#[should_panic]`), damit der Panic-Pfad
/// geprueft werden kann, OHNE die echten, prozessweit gecachten
/// `denial_tiebreak_eps()`/`denial_uncert_z()`-OnceLocks anzufassen (die
/// duerfen in `cargo test`s gemeinsamem Testprozess NIE auf einen
/// Nicht-Default-Wert gesetzt werden, sonst wuerden alle anderen, parallel
/// laufenden Denial-Tie-Break-Tests kontaminiert).
fn assert_denial_tiebreak_config_not_conflicting(eps: f64, z: f64) {
    if eps > 0.0 && z > 0.0 {
        panic!(
            "MOSAIC_DENIAL_TIEBREAK_EPS>0 ({eps}) UND MOSAIC_DENIAL_UNCERT_Z>0 ({z}) gleichzeitig \
             gesetzt -- zwei widerspruechliche Denial-Tie-Break-Aequivalenzdefinitionen (E3: rohes \
             Q-Fenster, refutiert; E3b: besuchsgewichtetes Unsicherheitsfenster, siehe \
             evaluations/PREREG_denial_tiebreak.md). Genau einen der beiden Env-Knoepfe setzen, \
             nicht beide."
        );
    }
}

/// Env-gelesener Wrapper von [`apply_denial_tiebreak_with`]/
/// [`apply_denial_tiebreak_uncert_with`] (produktiver Aufrufer:
/// `select_final_root_child`). Liest BEIDE Denial-Tie-Break-Env-Knoepfe (E3
/// `MOSAIC_DENIAL_TIEBREAK_EPS` und E3b `MOSAIC_DENIAL_UNCERT_Z`) und bricht
/// hart ab, wenn beide gleichzeitig `>0` sind (`assert_denial_tiebreak_
/// config_not_conflicting`) -- eine stille Praeferenz fuer einen der beiden
/// Mechanismen wuerde einen Nutzer glauben lassen, er teste E3, obwohl
/// tatsaechlich E3b greift (oder umgekehrt). Sonst: `z>0` -> E3b-Pfad
/// (`apply_denial_tiebreak_uncert_with`), sonst E3-Pfad
/// (`apply_denial_tiebreak_with`, inkl. dessen `eps<=0.0`-Fruehausstieg bei
/// beiden Default-Werten).
fn apply_denial_tiebreak(nodes: &[Node], baseline: usize) -> usize {
    let eps = denial_tiebreak_eps();
    let z = denial_uncert_z();
    assert_denial_tiebreak_config_not_conflicting(eps, z);
    if z > 0.0 {
        apply_denial_tiebreak_uncert_with(nodes, baseline, z, denial_min_visit_frac())
    } else {
        apply_denial_tiebreak_with(nodes, baseline, eps)
    }
}

/// Dispatcht die finale Wurzel-Zugwahl auf `gumbel_final_root_action`
/// (Gumbel-Modus) oder `best_root_child` (PUCT), je nach `USE_GUMBEL_SEARCH`.
/// Der Denial-Tie-Break (`apply_denial_tiebreak`) wirkt NUR im Gumbel-Zweig
/// (PREREG_denial_tiebreak.md: "Wirkt bei der finalen Wurzelzug-Wahl der
/// Netz-Suche (Gumbel-Pfad)") -- der PUCT-Legacy-Zweig bleibt unangetastet.
/// Gemeinsame Stelle für ALLE Aufrufer der finalen Zugwahl (Self-Play über
/// `net_search_drafting_action`/`net_root_child_stats_and_policy`, Arena über
/// `net_search_drafting_action[_hybrid]`, GUI/Debug über
/// `net_search_with_tree[_from_nodes]`) -- eine einzige Änderungsstelle wirkt
/// dadurch überall dort, wo die tatsächlich gespielte Aktion aus dem
/// Suchergebnis bestimmt wird, OHNE `root_q`/`root_child_q`/die aufgezeich-
/// neten Policy-Targets zu berühren (die werden weiterhin unabhängig davon in
/// `net_root_child_stats_and_policy` aus `nodes`/`forest` gebaut, siehe
/// dortige Kommentare) -- exakt dasselbe Trennungsmuster wie beim τ-
/// Annealing (Commit 4c5db0e): reine Zugwahl, kein Trainingsziel-Einfluss.
fn select_final_root_child(nodes: &[Node]) -> Option<usize> {
    if USE_GUMBEL_SEARCH {
        gumbel_final_root_action(nodes).map(|baseline| {
            // PREREG_opponent_disruption_v2.md §5.2: reiner ZAEHLMODUS, VOR
            // dem Tie-Break und ohne Einfluss auf dessen Eingaben oder auf
            // den Rueckgabewert -- die gespielte Aktion bleibt exakt
            // `apply_denial_tiebreak(...)`.
            color_denial_probe(nodes, baseline);
            apply_denial_tiebreak(nodes, baseline)
        })
    } else {
        best_root_child(nodes, &nodes[0].children)
    }
}

// ── PREREG_opponent_disruption_v2.md §5.2: Stoerfenster-Zaehlmodus ─────────
//
// Beantwortet OHNE Verhaltenseingriff die Vorfrage "wie oft tritt ueberhaupt
// ein Stoerfenster auf?": eine Wurzelentscheidung, in der ein nach dem
// E3b-Kriterium gleichwertiger Kandidat dem Gegner mehr von einer AKUT
// gebrauchten Farbe wegnimmt als der Suchsieger, ohne die eigene Strafleiste
// staerker zu fuellen. Der Zaehler laeuft, der Zug bleibt der Zug.
//
// Runde 5 erreicht diese Stelle im Bestand nie (`r5_solver_takes_over`
// kurzschliesst schon in `net_search_drafting_action`/
// `net_root_child_stats_and_policy`, dort kein Gumbel-Baum) -- PREREG §9.6
// Punkt 2, hier bewusst nicht noch einmal gegatet. AUSNAHME seit 2026-09-26:
// eine Seite mit `r5_net_solver = false` (`PREREG_r5_net_vs_solver.md`) sucht
// auch in Runde 5 mit dem Gumbel-Baum und zaehlt dann hier mit; der
// Zaehlmodus ist Default AUS.

static COLOR_DENIAL_PROBE_TOTAL: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static COLOR_DENIAL_PROBE_FENSTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static COLOR_DENIAL_PROBE_STOERBAR: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// `z`-Schwelle des Zaehlmodus, `MOSAIC_COLOR_DENIAL_PROBE_Z` -- Default
/// `0.0` = AUS = kein Zaehlen, keine Kosten. BEWUSST getrennt von
/// `MOSAIC_DENIAL_UNCERT_Z`: dieser Knopf darf den E3b-Tie-Break NICHT
/// aktivieren (der wuerde das Spielverhalten aendern und die
/// Byte-Identitaets-Zusicherung brechen).
fn color_denial_probe_z() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_f64_env("MOSAIC_COLOR_DENIAL_PROBE_Z", 0.0))
}

/// Mindest-Besuchsanteil des Zaehlmodus, `MOSAIC_COLOR_DENIAL_PROBE_MIN_VISIT_FRAC`
/// -- Default `0,5` wie beim E3b-Vorbild (`denial_min_visit_frac`).
fn color_denial_probe_min_visit_frac() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| read_f64_env("MOSAIC_COLOR_DENIAL_PROBE_MIN_VISIT_FRAC", 0.5))
}

/// Snapshot `(total, fenster, stoerbar)` des Zaehlmodus.
/// `total` = ausgewertete Wurzelentscheidungen (inkl. Ein-Kandidaten-Faelle,
/// gleicher Nenner-Zuschnitt wie `denial_tiebreak_stats`),
/// `fenster` = davon mit >=1 gleichwertigem Nicht-Sieger,
/// `stoerbar` = davon mit >=1 gleichwertigem Kandidaten, der mehr stoert und
/// nicht mehr Strafleiste kostet.
pub fn color_denial_probe_stats() -> (u64, u64, u64) {
    use std::sync::atomic::Ordering::Relaxed;
    (
        COLOR_DENIAL_PROBE_TOTAL.load(Relaxed),
        COLOR_DENIAL_PROBE_FENSTER.load(Relaxed),
        COLOR_DENIAL_PROBE_STOERBAR.load(Relaxed),
    )
}

/// Setzt alle drei Zaehler zurueck (Muster `reset_denial_tiebreak_stats`).
pub fn reset_color_denial_probe_stats() {
    use std::sync::atomic::Ordering::Relaxed;
    COLOR_DENIAL_PROBE_TOTAL.store(0, Relaxed);
    COLOR_DENIAL_PROBE_FENSTER.store(0, Relaxed);
    COLOR_DENIAL_PROBE_STOERBAR.store(0, Relaxed);
}

/// Reiner Zaehlkern OHNE Env-Zugriff (Trennungsmuster wie
/// `apply_denial_tiebreak_with`/`denial_uncert_qualifies`) -- direkt mit
/// synthetischen `Node`-Vektoren testbar.
///
/// KEINE Rueckgabe, KEINE Mutation an `nodes`, kein RNG-Zugriff, kein
/// Netz-Forward: alle Eingaben (Besuche, completed-Q, Wurzelzustand) liegen
/// nach dem Baumbau bereits vor. Kandidatenmenge ausschliesslich
/// `nodes[0].children` -- identisch zu E3/E3b (siehe
/// `apply_denial_tiebreak_with`-Kommentar, warum nicht `untried`).
fn color_denial_probe_with(nodes: &[Node], baseline: usize, z: f64, min_visit_frac: f64) {
    use std::sync::atomic::Ordering::Relaxed;
    if z <= 0.0 {
        return; // AUS: kein Zaehlen, keine Kosten.
    }
    COLOR_DENIAL_PROBE_TOTAL.fetch_add(1, Relaxed);
    let children = &nodes[0].children;
    if children.len() <= 1 {
        return;
    }
    let Some(baseline_pos) = children.iter().position(|&c| c == baseline) else {
        return; // defensiv, wie im Tie-Break: nie beobachtet, nie paniken.
    };
    let root = &nodes[0].state;
    let cq = completed_q_per_candidate(nodes, 0);
    let n_b = nodes[baseline].visits as f64;
    let q_b = cq[baseline_pos].1;
    let bedarf = crate::provocation::opponent_demand_acute(root, root.current_player);
    // Der Basiszug selbst: nur Stein-Zuege tragen eine Farbe/Stueckzahl. Eine
    // Nicht-Stein-Basis (Kuppelwahl o.ae.) bekommt (0,0) -- dann kann jeder
    // stoerende Stein-Kandidat sie schlagen, was sachlich richtig ist.
    let (stoer_b, floor_b) = match nodes[baseline].action.as_ref() {
        Some(Action::Stone(m)) => crate::provocation::disruption_score(root, m, &bedarf),
        _ => (0, 0),
    };
    let mut fenster = false;
    let mut stoerbar = false;
    for (i, &cid) in children.iter().enumerate() {
        if i == baseline_pos {
            continue;
        }
        if !denial_uncert_qualifies(nodes[cid].visits as f64, cq[i].1, n_b, q_b, z, min_visit_frac) {
            continue; // ausserhalb des Aequivalenzfensters oder zu wenig Besuche
        }
        fenster = true;
        let Some(Action::Stone(m)) = nodes[cid].action.as_ref() else { continue };
        let (stoer_a, floor_a) = crate::provocation::disruption_score(root, m, &bedarf);
        if stoer_a > stoer_b && floor_a <= floor_b {
            stoerbar = true;
            break; // eine qualifizierte Alternative genuegt fuer die Rate
        }
    }
    if fenster {
        COLOR_DENIAL_PROBE_FENSTER.fetch_add(1, Relaxed);
    }
    if stoerbar {
        COLOR_DENIAL_PROBE_STOERBAR.fetch_add(1, Relaxed);
    }
}

/// Env-gelesener Wrapper von [`color_denial_probe_with`] (produktiver
/// Aufrufer: `select_final_root_child`).
fn color_denial_probe(nodes: &[Node], baseline: usize) {
    let z = color_denial_probe_z();
    if z <= 0.0 {
        return; // Fruehausstieg VOR jedem weiteren Env-Lesen (Default-Kosten: ein f64-Vergleich).
    }
    color_denial_probe_with(nodes, baseline, z, color_denial_probe_min_visit_frac());
}

// ── Task #95: Debug-Trace (Value-Head-Einschätzung + granularer Gumbel-Trace) ──
//
// Beide unten definierten Strukturen fassen AUSSCHLIESSLICH bereits an anderer
// Stelle berechnete Zwischenwerte zusammen -- kein zusätzlicher Netz-Aufruf im
// Suchpfad selbst (`RootValueDebug` nutzt zwar EINEN eigenen `Net::eval`-aufruf,
// aber NUR wenn explizit angefordert, siehe `compute_root_value_debug`, und
// komplett losgelöst von `nodes`/RNG der eigentlichen Suche). Alle
// Trace-Sammelstellen in `build_gumbel_tree` sind reine Lesezugriffe auf
// bereits vorhandene lokale Werte (kein Effekt auf Auswahl/Backprop/RNG-Strom)
// -- siehe Paritätstest `gumbel_trace_collection_does_not_change_search`.

/// Root-Value-Debug-Breakdown (Anforderung 1, Task #95): rohe Value-/
/// Points-Kopf-Ausgaben + alle Blend-/Shaping-Zwischenschritte für die
/// ROOT-Position, aus Sicht des tatsächlich ziehenden Spielers (Ego). Nur
/// über `compute_root_value_debug` befüllt, ausschließlich vom Debug-Pfad
/// (`ai_debug_net_json`) angefordert.
#[derive(Clone, Debug)]
pub struct RootValueDebug {
    /// Roher `value_head`-Tanh-Output (Ego-Perspektive, VOR jeder Blend-/
    /// Shrink-/Floor-Korrektur).
    pub raw_value: f32,
    /// Roher `points_head`-Output, falls das Netz einen hat (ältere
    /// Checkpoints ohne Punktekopf → `None`).
    pub points_forecast: Option<f32>,
    /// Task #28: roher `opp_points_head`-Output, falls das Netz den neuen
    /// Gegner-Punkte-Kopf hat (`None` bei jedem Netz ohne den Kopf, siehe
    /// `net.rs::has_opp_head`).
    pub opp_points_forecast: Option<f32>,
    /// `value_to_win_prob(raw_value)` -- reine Sieg-Wahrscheinlichkeit ohne
    /// Points-Blend, OHNE Task-#30-Kalibrierung (roher Wert, siehe
    /// `win_prob_calibrated` fuer das Gegenstueck).
    pub win_prob: f64,
    /// Task #30: additives Feld, `calibrate_win_prob(win_prob)` -- der
    /// tatsaechlich in `blended_utility` (und damit in die Suche) einfließende
    /// Wert VOR dem Task-#28-Blend. Bei Default-Parametern (a=0,b=1) identisch
    /// zu `win_prob`.
    pub win_prob_calibrated: f64,
    /// `blended_leaf_win_prob` (KataGo-Blend, MIT Task-#30-Kalibrierung auf
    /// `wr`) NACH der Value-Shrinkage (Task #78, aktuell
    /// `VALUE_SHRINK_ENABLED=false` ⇒ Identität) -- exakt die Größe, die
    /// tatsächlich als Blattwert in die Suche einfließt, NUR noch ohne das
    /// Floor-Shaping-Additiv (separat ausgewiesen).
    pub blended_utility: f64,
    /// Floor-Shaping-Additiv (`FLOOR_SHAPING_WEIGHT · tanh(floor_shaping_delta)`),
    /// bereits auf Ego-Perspektive gedreht (positiv = Vorteil für den
    /// ziehenden Spieler). 0.0, wenn `FLOOR_SHAPING_WEIGHT=0` (Feature aus).
    pub floor_shift: f64,
    /// `(blended_utility + floor_shift)`, geklammert auf [0,1] -- identisch
    /// zum tatsächlichen `leaf_value[ego]` der Wurzel.
    pub final_value: f64,
}

impl RootValueDebug {
    fn to_json(&self) -> Value {
        json!({
            "raw_value": self.raw_value,
            "points_forecast": self.points_forecast,
            "opp_points_forecast": self.opp_points_forecast,
            "win_prob": self.win_prob,
            "win_prob_calibrated": self.win_prob_calibrated,
            "blended_utility": self.blended_utility,
            "floor_shift": self.floor_shift,
            "final_value": self.final_value,
        })
    }
}

/// Rechnet den Netz-Value-/Points-Blattwert für `state` (Ego-Perspektive,
/// EIN Batch=1-Forward-Pass) separat vom Suchpfad aus -- NUR für die
/// Debug-Anzeige (Anforderung 1). Liest/schreibt weder `nodes` noch den
/// RNG-Strom der Suche; `state` muss die bereits (falls
/// `DETERMINIZE_ROOT_HIDDEN_INFO`) determinisierte Wurzelposition sein
/// (`nodes[0].state`) -- KEINE zweite Determinisierung hier.
fn compute_root_value_debug(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: &GameState,
    floor_shaping_w: f64,
) -> RootValueDebug {
    let net = net_value.unwrap_or(net_policy);
    let feats = crate::features::features_for_net(net, state);
    // Task #28: `eval_ex` statt `eval` -- liest zusaetzlich den optionalen
    // `opp_points`-Kopf (leerer Vec bei jedem Netz ohne den Kopf).
    let (_logits, value, _moon, points, opp_points, _ownership) = net.eval_ex(&feats).unwrap_or_else(|_| {
        note_net_eval_failure(); // A1
        (vec![0.0; NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new())
    });
    let raw_value = value.first().copied().unwrap_or(0.0);
    let win_prob = value_to_win_prob(&value);
    // Task #30: additiv, roher UND korrigierter Wert nebeneinander (siehe
    // `RootValueDebug::win_prob_calibrated`-Doku).
    let win_prob_calibrated = calibrate_win_prob(win_prob);
    let blended_raw = blended_leaf_win_prob(&value, &points, &opp_points);
    let blended_utility = if VALUE_SHRINK_ENABLED {
        0.5 + value_shrink_weight(state.round_number) * (blended_raw - 0.5)
    } else {
        blended_raw
    };
    let points_forecast = points.first().copied();
    let opp_points_forecast = opp_points.first().copied();
    // `floor_shaping_delta` ist absolut Spieler0-minus-Spieler1 -- auf
    // Ego-Perspektive (der an der Wurzel ziehende Spieler) drehen. Bei
    // `opp_bias!=1.0` (Eskalationsstufe E2) darf das NICHT mehr per simplem
    // Vorzeichenwechsel geschehen (own/opp sind dann nicht mehr symmetrisch
    // vertauschbar) -- `floor_shaping_delta_ego` rechnet direkt aus Sicht von
    // `state.current_player`, `opp_bias=1.0` bleibt bit-identisch zum alten
    // Drehungs-Trick (siehe `floor_shaping_delta_ego`-Kommentar).
    let opp_bias = floor_shaping_opp_bias();
    let floor_shift = if opp_bias == 1.0 {
        let floor_raw = floor_shaping_w * floor_shaping_delta(state).tanh();
        if state.current_player == 0 { floor_raw } else { -floor_raw }
    } else {
        floor_shaping_w * floor_shaping_delta_ego(state, state.current_player, opp_bias).tanh()
    };
    let final_value = (blended_utility + floor_shift).clamp(0.0, 1.0);
    RootValueDebug {
        raw_value,
        points_forecast,
        opp_points_forecast,
        win_prob,
        win_prob_calibrated,
        blended_utility,
        floor_shift,
        final_value,
    }
}

/// Ein Wurzel-Kandidat in der Gumbel-Top-m-Auswahlphase (Anforderung 2b).
#[derive(Clone, Debug)]
pub struct GumbelTraceCandidate {
    pub description: String,
    pub prior: f64,
    pub ln_prior: f64,
    pub gumbel_g: f64,
    pub score: f64,
    pub selected_top_m: bool,
}

impl GumbelTraceCandidate {
    fn to_json(&self) -> Value {
        json!({
            "description": self.description,
            "prior": self.prior,
            "ln_prior": self.ln_prior,
            "gumbel_g": self.gumbel_g,
            "score": self.score,
            "selected_top_m": self.selected_top_m,
        })
    }
}

/// Ein Kandidat innerhalb EINER Sequential-Halving-Phase (Anforderung 2c).
#[derive(Clone, Debug)]
pub struct GumbelPhaseCandidate {
    pub description: String,
    pub visits: u32,
    pub q: f64,
    pub sigma_q: f64,
    pub score: f64,
    pub eliminated: bool,
    /// PREREG_points_head_plates.md (Stufe 2): Netz-Kopf-Ausgaben AM
    /// KINDZUSTAND dieses Kandidaten (`Node::raw_value`/`points_forecast`/
    /// `opp_points_forecast`) -- der Suchlauf hat diesen Knoten an dieser
    /// Stelle bereits mindestens einmal besucht/expandiert (Sequential-
    /// Halving-Invariante: jeder `current`-Kandidat bekommt vor der Rangfolge
    /// mind. 1 Sim), reiner Lesezugriff, kein Zusatz-Netz-Aufruf. `None` nur
    /// bei wiederholt fehlgeschlagener Expansion (`apply_drafting`-Fehler,
    /// siehe `visit_candidate!`-Kommentar) oder fehlendem Kopf am Netz.
    pub raw_value: Option<f32>,
    pub points_forecast: Option<f32>,
    pub opp_points_forecast: Option<f32>,
    /// PREREG_reachability_target.md par.6 ("Ordnung gegen das Praedikat
    /// selbst"): Nachfolgezustand nach Anwenden dieses Kandidatenzugs, als
    /// Frontend-JSON (`state_to_json`, `scoring_confirmed=false` -- in der
    /// Drafting-Phase ohne Wirkung). Rein additiv: kostet nur bei
    /// `collect_trace=true` einen weiteren `state_to_json`-Aufruf je
    /// Kandidat, Self-Play/Arena rufen weiterhin immer mit `trace=None`.
    /// `None` nur bei fehlgeschlagener Expansion (siehe `raw_value`-Kommentar).
    pub successor_state_json: Option<String>,
    /// Ziehender Spieler an diesem Kindzustand (`Node::player_who_acted`) --
    /// noetig, um ein Praedikat egoseitig auf dem Nachfolgezustand
    /// auszuwerten (der Zug kann die Spielerreihenfolge wechseln).
    pub mover: Option<usize>,
}

impl GumbelPhaseCandidate {
    fn to_json(&self) -> Value {
        json!({
            "description": self.description,
            "visits": self.visits,
            "q": self.q,
            "sigma_q": self.sigma_q,
            "score": self.score,
            "eliminated": self.eliminated,
            "raw_value": self.raw_value,
            "points_forecast": self.points_forecast,
            "opp_points_forecast": self.opp_points_forecast,
            "successor_state_json": self.successor_state_json,
            "mover": self.mover,
        })
    }
}

/// Eine Sequential-Halving-Phase (Anforderung 2c).
#[derive(Clone, Debug)]
pub struct GumbelPhase {
    pub phase: u32,
    pub sims_per_survivor: u32,
    pub candidates: Vec<GumbelPhaseCandidate>,
}

impl GumbelPhase {
    fn to_json(&self) -> Value {
        json!({
            "phase": self.phase,
            "sims_per_survivor": self.sims_per_survivor,
            "candidates": self.candidates.iter().map(|c| c.to_json()).collect::<Vec<_>>(),
        })
    }
}

/// Ein Finalist der letzten Max-Visit-Menge (Anforderung 2d).
#[derive(Clone, Debug)]
pub struct GumbelFinalist {
    pub description: String,
    pub visits: u32,
    pub ln_prior: f64,
    pub sigma_q: f64,
    pub score: f64,
    /// PREREG_points_head_plates.md (Stufe 2): wie
    /// `GumbelPhaseCandidate::raw_value`/`points_forecast`/
    /// `opp_points_forecast`, hier für den bereits expandierten
    /// Wurzelkind-Knoten (`nodes[cid]`) dieses Finalisten -- reiner
    /// Lesezugriff, kein Zusatz-Netz-Aufruf.
    pub raw_value: Option<f32>,
    pub points_forecast: Option<f32>,
    pub opp_points_forecast: Option<f32>,
}

impl GumbelFinalist {
    fn to_json(&self) -> Value {
        json!({
            "description": self.description,
            "visits": self.visits,
            "ln_prior": self.ln_prior,
            "sigma_q": self.sigma_q,
            "score": self.score,
            "raw_value": self.raw_value,
            "points_forecast": self.points_forecast,
            "opp_points_forecast": self.opp_points_forecast,
        })
    }
}

/// Granularer Gumbel-Such-Trace (Task #95, Anforderung 2) -- ersetzt den
/// bisherigen Platzhalter-Log-Eintrag „GUMBEL-SUCHE (kein granularer
/// Sim-Trace)" durch eine strukturierte Aufzeichnung von Top-m-Auswahl,
/// jeder Sequential-Halving-Phase und der finalen Wurzel-Zugwahl. Nur
/// befüllt, wenn `collect_trace=true` an `build_gumbel_tree`/`build_net_tree`
/// durchgereicht wird (siehe dortige Parameter) -- Self-Play/Arena rufen
/// IMMER mit `None`, byte-identisch zum Vor-Task-#95-Verhalten (Paritätstest
/// siehe Testmodul).
#[derive(Clone, Debug, Default)]
pub struct GumbelTrace {
    pub determinize_active: bool,
    pub root_value: Option<RootValueDebug>,
    pub top_m: Vec<GumbelTraceCandidate>,
    pub phases: Vec<GumbelPhase>,
    pub finalists: Vec<GumbelFinalist>,
}

impl GumbelTrace {
    pub fn to_json(&self) -> Value {
        json!({
            "determinize_active": self.determinize_active,
            "top_m_selection": self.top_m.iter().map(|c| c.to_json()).collect::<Vec<_>>(),
            "phases": self.phases.iter().map(|p| p.to_json()).collect::<Vec<_>>(),
            "final_selection": self.finalists.iter().map(|f| f.to_json()).collect::<Vec<_>>(),
        })
    }
}

/// Gumbel-AlphaZero-Baumaufbau (siehe Modul-Kommentar "Gumbel AlphaZero" für
/// die volle Herleitung) -- Ersatz für `build_net_tree`, wenn
/// `USE_GUMBEL_SEARCH=true`. Wurzel: Gumbel-Top-m + Sequential Halving statt
/// Dirichlet-Noise + PUCT über den vollen Kandidatensatz. Tiefe≥1 (Paket 2
/// des Speed-Bündels, 2026-07-22): `gumbel_select_child` über
/// `children ∪ untried` OHNE Progressive-Widening-Cap -- die mctx-Auswahlregel
/// selbst entscheidet, ob deszendiert oder ein neuer Kandidat expandiert wird
/// (vorher PUCT-Erbe: fester Widening-Cap erzwang Expansion, bevor überhaupt
/// zwischen Kindern gewählt wurde, siehe `descend_and_backprop`).
/// `add_root_noise = false` (Arena/Produktion) schaltet die Gumbel-Samples ab
/// (alle g(a) = 0.0): Top-m und Halving ranken dann rein nach
/// `ln(prior) + σ(Q̂)` -- deterministisch, äquivalent zu mctx
/// `gumbel_scale=0`. Self-Play ruft mit `true` und behält die echte
/// Gumbel-Exploration (G1, Vollaudit 2026-07-21).
///
/// `trace` (Task #95, Anforderung 2/3): NUR wenn `Some`, wird zusätzlich ein
/// granularer Trace (Top-m-Auswahl, jede Halving-Phase, finale Zugwahl)
/// gesammelt -- ausschließlich additive Lesezugriffe auf ohnehin berechnete
/// Werte, KEINE Änderung an Auswahl/Backprop/RNG-Verbrauch (siehe
/// Paritätstest).
/// Buendelt die ERSTMALIGE Expansion ALLER `candidates.len()` Top-m-
/// Kandidaten an der Gumbel-Wurzel in EINEM `Net::eval_batch`-Aufruf (Perf-
/// Auftrag, 2026-08-02, siehe `BATCH_ROOT_EXPANSION`-Doku) statt
/// `candidates.len()` einzelner `make_node`-Netz-Evals. NUR fuer den
/// `same_net`-Fall gedacht (Aufrufer prueft das) -- diese Funktion selbst
/// geht implizit davon aus, dass EIN Netz (`net_policy`) sowohl Policy- als
/// auch Value-Quelle ist (identisch zu `make_node`s `same_net=true`-Zweig).
///
/// Baut je erfolgreich expandiertem Kandidaten einen [`Node`] (ueber
/// `node_from_net_outputs`, DIESELBE Konstruktionslogik wie der unbatchte
/// Pfad -- kein Doppelpflege-Risiko), haengt ihn an `nodes[0].children` und
/// setzt `candidate_node[ci] = Some(cid)` -- ABSICHTLICH OHNE den
/// Erstbesuch-Backprop (`nodes[cid].visits` bleibt `0`, Frisch-Knoten-
/// Default): der Aufrufer (`build_gumbel_tree`s `visit_candidate!`-Makro)
/// erkennt `visits==0` und holt den Backprop beim naechsten reguraeren
/// Besuch nach -- dadurch bleibt die `budget_used`/`extra`-Buchhaltung der
/// Sequential-Halving-Phasenschleife UNVERAENDERT (jeder Kandidat zaehlt
/// weiterhin genau EINEN Sim fuer seinen Erstbesuch, exakt wie im unbatchten
/// Pfad -- nur WANN der Netz-Eval passiert, nicht WIE VIELE Sims er kostet,
/// aendert sich).
///
/// Fehlgeschlagene `apply_drafting`-Versuche werden wie im unbatchten Pfad
/// stillschweigend uebersprungen (`candidate_node[ci]` bleibt `None`).
///
/// RNG/Determinismus: siehe `BATCH_ROOT_EXPANSION`-Doku -- in der
/// Standardkonfiguration (`SHUFFLE_STACK_PEEK_IN_SEARCH=false`,
/// `ROUND_TRANSITION_SAMPLING=false`) verbraucht `node_from_net_outputs`
/// gar kein `rng`, die Aufrufreihenfolge ist daher irrelevant; der
/// `SHUFFLE_STACK_PEEK_IN_SEARCH=true`-Fall wird an der Aufrufstelle
/// zusaetzlich ausgeschlossen (fällt auf den unbatchten Pfad zurück).
fn batched_expand_root_candidates<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    root_state: &GameState,
    candidates: &[(Action, f32, f64)],
    nodes: &mut Vec<Node>,
    candidate_node: &mut [Option<usize>],
    rng: &mut R,
    search_config: &SearchConfig,
) {
    let mover = root_state.current_player;
    // E1: dieselbe Bedingung wie in `make_node` -- `node_from_net_outputs`
    // erwartet `other_pass` genau dann, wenn der Knopf aus ist.
    let need_other_pass = ACTIVE_LEAF == LeafEval::Net && !search_config.single_pass_other_val;

    struct Pending {
        ci: usize,
        action: Action,
        prior: f32,
        child_state: GameState,
        terminal: bool,
    }
    let mut pending: Vec<Pending> = Vec::with_capacity(candidates.len());
    for (ci, (act, prior, _g)) in candidates.iter().enumerate() {
        // Klasse W (par.3b): die Sammelkante ist kein anwendbarer Zug; sie
        // bleibt `None` und wird im unbatchten Zweig als Zufallsknoten angelegt.
        if is_dice_chance_edge(nodes, 0, act) {
            continue;
        }
        crate::profiling::note_gamestate_clone();
        let mut g = Game { state: root_state.clone() };
        // Kein `SHUFFLE_STACK_PEEK_IN_SEARCH`-Zweig hier -- die Aufrufstelle
        // schaltet den Batch-Pfad bei aktivem Toggle komplett ab (siehe
        // Funktionskommentar), diese Funktion wird dann nie erreicht.
        if apply_tree_action(&mut g, act, search_config) {
            let mut child_state = g.state;
            child_state.log.clear();
            let terminal = child_state.phase != Phase::Drafting;
            pending.push(Pending { ci, action: act.clone(), prior: *prior, child_state, terminal });
        }
    }
    if pending.is_empty() {
        return;
    }

    let feats: Vec<Vec<f32>> = pending
        .iter()
        .map(|p| {
            crate::profiling::timed(crate::profiling::note_features_ns, || {
                crate::features::features_for_net(net_policy, &p.child_state)
            })
        })
        .collect();
    let feats_refs: Vec<&[f32]> = feats.iter().map(|v| v.as_slice()).collect();
    let n = pending.len();
    // Task #28: `eval_batch_ex` statt `eval_batch` -- liest zusaetzlich den
    // optionalen `opp_points`-Kopf je Zeile (leer bei jedem Netz ohne den
    // Kopf), sonst BYTE-IDENTISCH.
    let outputs = crate::profiling::timed_net_eval(n, || net_policy.eval_batch_ex(&feats_refs)).unwrap_or_else(
        |_| {
            // A1: EIN fehlgeschlagener Aufruf zaehlt 1, nicht n (Grundmenge
            // ist der Aufruf, siehe `NET_EVAL_FAILURES`).
            note_net_eval_failure();
            (0..n)
                .map(|_| (vec![0.0; NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()))
                .collect()
        },
    );

    let other_outputs: Vec<Option<(Vec<f32>, Vec<f32>, Vec<f32>)>> = if need_other_pass {
        note_other_pass();
        let other_feats: Vec<Vec<f32>> = pending
            .iter()
            .map(|p| {
                let mut flipped = p.child_state.clone();
                flipped.current_player = 1 - p.child_state.current_player;
                crate::features::features_for_net(net_policy, &flipped)
            })
            .collect();
        let other_feats_refs: Vec<&[f32]> = other_feats.iter().map(|v| v.as_slice()).collect();
        let other_out = crate::profiling::timed_net_eval(n, || net_policy.eval_batch_ex(&other_feats_refs))
            .unwrap_or_else(|_| {
                note_net_eval_failure(); // A1 (ein Aufruf = 1, siehe oben)
                (0..n).map(|_| (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new())).collect()
            });
        other_out
            .into_iter()
            .map(|(_, o_value, _, o_points, o_opp_points, _o_own)| Some((o_value, o_points, o_opp_points)))
            .collect()
    } else {
        (0..n).map(|_| None).collect()
    };

    for (idx, p) in pending.into_iter().enumerate() {
        let (logits, value, moon, points, opp_points, ownership) = outputs[idx].clone();
        let other_pass = other_outputs[idx].clone();
        let child = node_from_net_outputs(
            net_policy, net_value, p.child_state, Some(0), Some(root_state), Some(p.action), p.prior, mover,
            p.terminal, logits, value, moon, points, opp_points, ownership, other_pass, rng,
            search_config,
        );
        let cid = nodes.len();
        nodes.push(child);
        nodes[0].children.push(cid);
        candidate_node[p.ci] = Some(cid);
        // BEWUSST kein Backprop hier -- siehe Funktionskommentar
        // (`visits==0` bleibt der Marker fuer "expandiert, aber Erstbesuch
        // noch nicht gezaehlt", nachgeholt vom `visit_candidate!`-Makro).
    }
}

/// Eine einzelne Tiefe-≥1-Deszension + Backprop, beginnend bei einem
/// bereits existierenden Knoten (typischerweise ein Wurzelkind). Paket 2
/// (2026-07-22): KEIN Progressive-Widening-Cap/Forced-Expansion mehr (PUCT-
/// Erbe, entfernt) -- `gumbel_select_child` wählt bei jedem Schritt über
/// `children ∪ untried`; fällt die Wahl auf einen unbesuchten Kandidaten,
/// wird GENAU DIESER on demand expandiert (statt immer `untried[0]`), sonst
/// wird zum gewählten bestehenden Kind weiter deszendiert. Der PUCT-Legacy-
/// Pfad (`build_net_tree`s eigene Sim-Schleife, `USE_GUMBEL_SEARCH=false`)
/// behält seinen eigenen Widening-Cap unverändert -- diese Funktion wird
/// von dort nie aufgerufen. Kein granularer Sim-Trace (siehe
/// `build_net_tree`-Dispatch-Kommentar).
///
/// Stand 2026-09-12 (`PREREG_start_dome_choice.md` par.9c) aus
/// `build_gumbel_tree_inner` HERAUSGEZOGEN -- reiner Ortswechsel, kein
/// Verhaltensunterschied (eine verschachtelte `fn` faengt in Rust ohnehin
/// nichts aus der Umgebung ein, alle Abhaengigkeiten standen schon in der
/// Signatur). Zweiter Aufrufer ist seither [`build_start_placement_tree`]:
/// unterhalb einer Startsetzung laeuft die Suche als GEWOEHNLICHE
/// Drafting-Suche weiter, und zwar durch DIESE Funktion -- keine zweite
/// Kopie der Deszensions-Logik.
fn descend_and_backprop<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    nodes: &mut Vec<Node>,
    start_nid: usize,
    rng: &mut R,
    search_config: &SearchConfig,
) {
    let mut nid = start_nid;
    let mut expansion_failed = false;
    loop {
        // Klasse W (par.3b): am Zufallsknoten wird gewuerfelt, nicht gewaehlt.
        // Neuer Ausgang = Expansion (ein Netzaufruf, dann Backprop), bekannter
        // Ausgang = weiter absteigen.
        if nodes[nid].dice == DiceNodeKind::Chance {
            match dice_chance_step(net_policy, net_value, nodes, nid, rng, search_config) {
                Some((oid, true)) => {
                    nid = oid;
                    break;
                }
                Some((oid, false)) => {
                    nid = oid;
                    continue;
                }
                None => {
                    expansion_failed = true;
                    break;
                }
            }
        }
        if nodes[nid].terminal {
            break;
        }
        if nodes[nid].children.is_empty() && nodes[nid].untried.is_empty() {
            break; // defensiv: sollte an einem Nicht-Terminal-Knoten nie vorkommen
        }
        let n_children = nodes[nid].children.len();
        let idx = gumbel_select_child(nodes, nid, search_config);
        if idx < n_children {
            nid = nodes[nid].children[idx];
            continue;
        }
        // Auswahl faellt auf einen unbesuchten Kandidaten -- GENAU DIESEN
        // on demand expandieren (kein Zwang mehr auf `untried[0]`).
        let untried_idx = idx - n_children;
        let (act, prior) = nodes[nid].untried.remove(untried_idx);
        // Klasse W (par.3b): die Sammelkante "Platte legen" bekommt einen
        // Zufallsknoten ohne Netzaufruf; der naechste Schleifendurchgang
        // wuerfelt dort sofort den ersten Ausgang.
        if is_dice_chance_edge(nodes, nid, &act) {
            nid = push_dice_chance_node(nodes, nid, act, prior);
            continue;
        }
        let mover = nodes[nid].state.current_player;
        crate::profiling::note_gamestate_clone();
        let mut g = Game { state: nodes[nid].state.clone() };
        if SHUFFLE_STACK_PEEK_IN_SEARCH && act == Action::DrawStackPeek {
            // par.7 Variante A: aus Sicht des ziehenden Spielers (`mover`).
            crate::state::determinize_dome_pool(&mut g.state, Some(mover), rng);
        }
        if apply_tree_action(&mut g, &act, search_config) {
            let mut child_state = g.state;
            child_state.log.clear();
            let child = make_node(
                net_policy, net_value, child_state, Some(nid), Some(&nodes[nid].state), Some(act), prior, mover, rng,
                search_config,
            );
            let cid = nodes.len();
            nodes.push(child);
            nodes[nid].children.push(cid);
            nid = cid;
        } else {
            expansion_failed = true;
        }
        break;
    }
    if expansion_failed {
        return;
    }
    backprop_path(nodes, nid);
}

// ── Klasse W: Zufallsknoten "Platte legen" (PREREG_asymmetric_selfplay.md
// par.3b) ────────────────────────────────────────────────────────────────────
//
// An einem Knoten, an dem die Wuerfel-Seite zieht ([`dome_dice_chance_applies`]),
// stehen alle Plattenaktionen als EINE Kante unter ihrem Stellvertreter
// (`build_untried_actions_dice`, `Node::dice_members`). Die Kante fuehrt auf
// einen Zufallsknoten ([`DiceNodeKind::Chance`]): Zustand des Elternknotens,
// kein Netzaufruf. Jeder Durchgang wuerfelt mit dem Such-RNG des Durchgangs
// ueber `self_play::roll_dome_dice` auf DIESEM Zustand (der determinisierten
// Welt der Suche), fuehrt die Ziehungen aus und setzt den Pin
// (`self_play::apply_dice_roll`, dieselben Teilzuege wie der echte Zug, ohne
// Suche). Gleiche Wuerfe teilen sich einen Ausgangsknoten
// ([`DiceNodeKind::Outcome`]); unter ihm laeuft der normale Baum weiter (der
// Pin laesst nur die Plaetze der Wuerfel-Platte zu, dann die festgenagelte
// Rotation). Der Wert des Zufallsknotens ist `value / visits` ueber alle
// Durchgaenge, also der Besuchsmittelwert ueber die Ausgaenge.

/// Ist `act` an Knoten `nid` die Sammelkante? An einem zusammengefassten
/// Knoten steht genau EINE Plattenaktion in `untried`/`children` -- ihr
/// Stellvertreter.
fn is_dice_chance_edge(nodes: &[Node], nid: usize, act: &Action) -> bool {
    nodes[nid].dice_members.is_some() && crate::self_play::is_dome_plate_action(act)
}

/// Haengt den Zufallsknoten der Sammelkante `act` (Prior `prior`) unter
/// `nid` an und gibt seinen Index zurueck. Kein Netzaufruf: Blattwert und
/// Koepfe sind die des Elternknotens (gleicher Zustand); sie werden nie als
/// Backprop-Quelle benutzt (jeder Durchgang endet an einem Ausgang oder
/// darunter), `im_value` ueberschreibt der erste Backprop.
fn push_dice_chance_node(nodes: &mut Vec<Node>, nid: usize, act: Action, prior: f32) -> usize {
    crate::profiling::note_gamestate_clone();
    let p = &nodes[nid];
    let node = Node {
        parent: Some(nid),
        children: Vec::new(),
        untried: Vec::new(),
        action: Some(act),
        player_who_acted: p.state.current_player,
        visits: 0,
        value: 0.0,
        prior,
        state: p.state.clone(),
        terminal: false,
        leaf_value: p.leaf_value,
        n_actions: 0,
        points_forecast: p.points_forecast,
        opp_points_forecast: p.opp_points_forecast,
        raw_value: p.raw_value,
        im_value: p.leaf_value,
        own_leaf_value: p.own_leaf_value,
        own_value_sum: 0.0,
        win_p_leaf: p.win_p_leaf,
        win_p_sum: 0.0,
        // Klasse S, Modus B: wie `own_leaf_value` die Gegnerpunkte des
        // Elternknotens (gleicher Zustand, gleiche Koepfe); nie Backprop-Quelle
        // (siehe Funktionskommentar), der Akkumulator fuellt sich ueber die
        // Ausgaenge darunter.
        aggr_opp_pts_leaf: p.aggr_opp_pts_leaf,
        aggr_opp_pts_sum: 0.0,
        aggr_opp_pts_n: 0,
        halving_min_visits: 0,
        dice: DiceNodeKind::Chance,
        dice_members: None,
    };
    let cid = nodes.len();
    nodes.push(node);
    nodes[nid].children.push(cid);
    cid
}

/// par.3d: Exponent des Widening am Zufallsknoten. Bei N Durchgaengen hat der
/// Zufallsknoten hoechstens `ceil(N^e)` verschiedene Ausgaenge
/// ([`dice_outcome_limit`]). Mit e = 0 ist das GENAU EIN Ausgang: wer im Baum
/// "Platte legen" waehlt, bekommt einmal eine Platte samt Rotation zugewiesen
/// und waehlt darunter nur noch die Position (Nutzer 2026-10-03: *"so als wuerd
/// ich als spieler eine platte zugewiesen bekommen deren rotation fix ist. ich
/// kann dann nur noch die position waehlen"*). Gemessen tiefer als ohne
/// Wuerfel-Modell und als e = 0,5 (`PREREG_asymmetric_selfplay.md` par.3d).
/// Im Manifest ueber [`DOME_DICE_TREE_RULE`] und
/// `dome_dice_outcome_widening_exponent` gemeldet.
pub const DICE_OUTCOME_WIDENING_EXPONENT: f64 = 0.0;

/// Hoechstzahl verschiedener Ausgaenge bei `n` Durchgaengen (mindestens 1).
pub(crate) fn dice_outcome_limit(n: u32) -> usize {
    ((n.max(1) as f64).powf(DICE_OUTCOME_WIDENING_EXPONENT).ceil() as usize).max(1)
}

/// Welche der beiden par.3b1-Massnahmen im Baum wirken. Produktiv immer
/// beide; nur Tests (Messbericht `dice_tree_depth_report`, Vergleich mit dem
/// Stand von par.3b) schalten sie je Thread ab
/// ([`set_dice_tree_features_for_test`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DiceTreeFeatures {
    /// Erzwungene Ein-Aktions-Schritte unter dem Pin direkt anwenden.
    pub(crate) forced_steps: bool,
    /// Progressive Widening am Zufallsknoten.
    pub(crate) widening: bool,
}

#[cfg(test)]
thread_local! {
    static DICE_TREE_FEATURES_OVERRIDE: std::cell::Cell<Option<DiceTreeFeatures>> =
        const { std::cell::Cell::new(None) };
}

/// Nur Tests: setzt (oder mit `None` loescht) die Massnahmen fuer DIESEN Thread.
#[cfg(test)]
pub(crate) fn set_dice_tree_features_for_test(f: Option<DiceTreeFeatures>) {
    DICE_TREE_FEATURES_OVERRIDE.with(|c| c.set(f));
}

pub(crate) fn dice_tree_features() -> DiceTreeFeatures {
    #[cfg(test)]
    if let Some(f) = DICE_TREE_FEATURES_OVERRIDE.with(|c| c.get()) {
        return f;
    }
    DiceTreeFeatures { forced_steps: true, widening: true }
}

/// Wendet eine Baumkante an: `apply_drafting`, dann in einer W-Partie
/// (`dome_dice_side` gesetzt) die erzwungenen Ein-Aktions-Schritte unter dem
/// Pin (`self_play::apply_forced_pin_steps`, par.3b1), damit ein W-Plattenzug im
/// Baum nur noch Zufall -> Platz belegt und der Netzaufruf erst am naechsten
/// echten Entscheid faellt. Ohne Wuerfel-Seite exakt `apply_drafting` (Bestand).
fn apply_tree_action(g: &mut Game, act: &Action, search_config: &SearchConfig) -> bool {
    if g.apply_drafting(act).is_err() {
        return false;
    }
    if search_config.dome_dice_side.is_some() && dice_tree_features().forced_steps {
        return crate::self_play::apply_forced_pin_steps(g).is_ok();
    }
    true
}

/// Wahl am Zufallsknoten: ein vorhandener Ausgang oder ein neuer Wurf.
#[derive(Debug, Clone, PartialEq, Eq)]
enum DiceChoice {
    Existing(usize),
    New(crate::self_play::DiceRoll),
}

/// Kern von [`dice_chance_step`] ohne Netzaufruf. Mit Widening: hat der
/// Zufallsknoten schon [`dice_outcome_limit`] (N = Besuche + 1) Ausgaenge, wird
/// ein VORHANDENER Ausgang gewaehlt, proportional zu seinen bisherigen Besuchen
/// (gleichverteilt, solange keiner besucht ist). Sonst (und ohne Widening)
/// wird gewuerfelt; ein Wurf, den es schon gibt, fuehrt auf dessen Ausgang.
/// `None`, wenn der Wuerfel nichts liefert (beide Quellen leer).
fn dice_chance_choice<R: Rng + ?Sized>(
    nodes: &[Node],
    cid: usize,
    rng: &mut R,
    widening: bool,
) -> Option<DiceChoice> {
    let children = &nodes[cid].children;
    if widening && !children.is_empty() && children.len() >= dice_outcome_limit(nodes[cid].visits + 1) {
        let total: u64 = children.iter().map(|&o| u64::from(nodes[o].visits)).sum();
        let pick = if total == 0 {
            children[rng.random_range(0..children.len())]
        } else {
            let mut r = rng.random_range(0..total);
            let mut chosen = children[children.len() - 1];
            for &o in children {
                let v = u64::from(nodes[o].visits);
                if r < v {
                    chosen = o;
                    break;
                }
                r -= v;
            }
            chosen
        };
        return Some(DiceChoice::Existing(pick));
    }
    let state = &nodes[cid].state;
    let player = state.current_player;
    // par.5d3 Punkt 2 (`prior_tempered`): dieselbe Quellenregel wie der echte
    // Wuerfel. Die Priors stehen schon im Elternknoten (Sammelkante,
    // `Node::dice_members`, vor dem Masse-Cutoff gesammelt), kein Netzaufruf.
    // Temperatur 0 (Default): `None`, gleichverteilt wie bisher.
    let temp = crate::self_play::dome_dice_prior_temp();
    let weights = if temp > 0.0 {
        nodes[cid]
            .parent
            .and_then(|pid| nodes[pid].dice_members.as_deref())
            .and_then(|members| crate::self_play::tempered_source_weights(state, members, temp))
    } else {
        None
    };
    let roll = crate::self_play::roll_dome_dice(
        state,
        state.extended_action_nodes[player],
        crate::self_play::return_order_random_p(),
        weights.as_deref(),
        rng,
    )?;
    match children.iter().find(|&&o| matches!(&nodes[o].dice, DiceNodeKind::Outcome(r) if *r == roll)) {
        Some(&oid) => Some(DiceChoice::Existing(oid)),
        None => Some(DiceChoice::New(roll)),
    }
}

/// EIN Durchgang durch den Zufallsknoten `cid`: Wahl ueber
/// [`dice_chance_choice`] (Widening, Such-RNG), bei neuem Wurf den Ausgang
/// anlegen (Ziehungen + Pin, erzwungene Schritte, dann EIN Netzaufruf ueber
/// `make_node`). Rueckgabe `(Ausgang, neu angelegt)`, `None`, wenn Wurf oder
/// Ausfuehrung scheitern (laut Bauplan bei offener Pflicht unerreichbar; der
/// Durchgang wird dann wie eine fehlgeschlagene Expansion ohne Backprop
/// verworfen).
fn dice_chance_step<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    nodes: &mut Vec<Node>,
    cid: usize,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Option<(usize, bool)> {
    let features = dice_tree_features();
    let roll = match dice_chance_choice(nodes, cid, rng, features.widening)? {
        DiceChoice::Existing(oid) => return Some((oid, false)),
        DiceChoice::New(roll) => roll,
    };
    let player = nodes[cid].state.current_player;
    crate::profiling::note_gamestate_clone();
    let mut g = Game { state: nodes[cid].state.clone() };
    crate::self_play::apply_dice_roll(&mut g, &roll).ok()?;
    if features.forced_steps {
        crate::self_play::apply_forced_pin_steps(&mut g).ok()?;
    }
    let mut child_state = g.state;
    child_state.log.clear();
    let mut child = make_node(
        net_policy, net_value, child_state, Some(cid), Some(&nodes[cid].state), None, 0.0, player, rng, search_config,
    );
    child.dice = DiceNodeKind::Outcome(roll);
    let oid = nodes.len();
    nodes.push(child);
    nodes[cid].children.push(oid);
    Some((oid, true))
}

/// Wie ein Wurzel-Eintrag in die nach aussen gegebenen Listen geht (par.3b
/// Punkt 4). Nur die Sammelkante wird aufgeteilt, jeder andere Eintrag bleibt
/// eine Zeile.
#[derive(Clone, Copy)]
enum DiceSplit {
    /// Masse (Policy-Ziel): Anteil je ersetzter Aktion = Prior der Aktion /
    /// Summe der Plattenpriors; die Teile summieren zur Masse der Kante.
    ByPrior,
    /// Wert (completed-Q): jede ersetzte Aktion traegt den Wert der Kante.
    Copy,
    /// Prior: jede ersetzte Aktion traegt ihren eigenen Einzelprior.
    OwnPrior,
}

/// Schreibt den Wurzel-Eintrag `(act, value)` nach `out` -- als EINE Zeile,
/// oder, wenn `act` die Sammelkante eines zusammengefassten Knotens ist
/// (`members = Some`), aufgeteilt auf die ersetzten Plattenaktionen nach
/// `split`. Reihenfolge der Teile = `drafting_actions`-Reihenfolge.
fn push_dice_split(
    out: &mut Vec<(Action, f64)>,
    members: Option<&[(Action, f32)]>,
    act: &Action,
    value: f64,
    split: DiceSplit,
) {
    match members {
        Some(m) if !m.is_empty() && crate::self_play::is_dome_plate_action(act) => {
            let total: f64 = m.iter().map(|(_, p)| *p as f64).sum();
            for (a, p) in m {
                let v = match split {
                    DiceSplit::ByPrior if total > 0.0 => value * (*p as f64) / total,
                    DiceSplit::ByPrior => value / m.len() as f64,
                    DiceSplit::Copy => value,
                    DiceSplit::OwnPrior => *p as f64,
                };
                out.push((a.clone(), v));
            }
        }
        _ => out.push((act.clone(), value)),
    }
}

/// Gumbel-Baum mit optionalem BETRACHTER der Wurzel-Determinisierung (siehe
/// [`determinize_root_for`]). `None` ist der Bestand. Hiess bis 2026-09-26
/// `build_gumbel_tree` (ohne Betrachter); einziger Aufrufer ist
/// [`build_net_tree_for`].
#[allow(clippy::too_many_arguments)]
fn build_gumbel_tree_for<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: &GameState,
    sims: u32,
    add_root_noise: bool,
    rng: &mut R,
    trace: Option<&mut GumbelTrace>,
    search_config: &SearchConfig,
    viewer: Option<usize>,
) -> Vec<Node> {
    build_gumbel_tree_inner_for(
        net_policy, net_value, state, sims, add_root_noise, rng, trace, BATCH_ROOT_EXPANSION, search_config, viewer,
        None, None,
    )
}

/// Wurzel-Determinisierung mit optionalem, AUSDRUECKLICHEM Betrachter.
///
/// `None` = Bestand: Betrachter ist `state.current_player`
/// ([`determinize_hidden_information`]), bitidentisch. `Some(pi)` braucht eine
/// Suche, deren Wurzel NICHT beim Suchenden liegt -- die Mondstapel-Nachsuche
/// ([`moon_order_post_search`]) bewertet den Folgezustand, in dem der GEGNER am
/// Zug ist, gesucht wird aber fuer den Spieler, der den Mondzug macht (Review-
/// Befund #8, `PREREG_moon_stack_order.md` par.13). Gleiche Bauform wie
/// [`search_start_placement`].
fn determinize_root_for<R: Rng + ?Sized>(state: &mut GameState, viewer: Option<usize>, rng: &mut R) {
    match viewer {
        None => determinize_hidden_information(state, rng),
        Some(pi) => determinize_hidden_information_for(state, pi, rng),
    }
}

/// Eigentliche Implementierung von [`build_gumbel_tree_for`], mit
/// `batch_root_expansion` als LAUFZEIT-Parameter statt der globalen
/// `BATCH_ROOT_EXPANSION`-Konstante (Perf-Auftrag, 2026-08-02) -- einziger
/// Zweck: der Paritaetstest
/// `batched_root_expansion_matches_sequential_within_tolerance` kann so
/// BEIDE Pfade (batched/unbatcht) mit IDENTISCHEM Seed direkt gegeneinander
/// vergleichen, ohne die Konstante zur Testlaufzeit umschalten zu muessen
/// (waere bei einem `const` ohnehin nicht moeglich). `build_gumbel_tree_for`
/// selbst bleibt die STABILE Aufrufstellen-Signatur -- reicht nur
/// `BATCH_ROOT_EXPANSION`s aktuellen (Default `false`) Wert durch.
/// `search_config` (PREREG_agent_encapsulation.md par.4 Punkt 4, Pilot-
/// Migration): einzige Konsument-Stelle ist `gumbel_select_child` ueber
/// `descend_and_backprop`, siehe dort.
///
/// Seit 2026-09-26 (Betrachter-Parameter, Review-Befund #8) nur noch die
/// betrachterlose Form fuer die Tests; der Produktionspfad geht ueber
/// [`build_gumbel_tree_inner_for`].
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn build_gumbel_tree_inner<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: &GameState,
    sims: u32,
    add_root_noise: bool,
    rng: &mut R,
    trace: Option<&mut GumbelTrace>,
    batch_root_expansion: bool,
    search_config: &SearchConfig,
) -> Vec<Node> {
    build_gumbel_tree_inner_for(
        net_policy, net_value, state, sims, add_root_noise, rng, trace, batch_root_expansion, search_config, None,
        None, None,
    )
}

/// Rumpf von [`build_gumbel_tree_inner`] mit optionalem Betrachter der
/// Wurzel-Determinisierung ([`determinize_root_for`]). Der Betrachter gilt
/// auch fuer den Kuppelstapel am Rundenende-Blatt der Variante B -- beide
/// modellieren dieselbe Informationsmenge, die des Suchenden.
///
/// `retained_root` (`PREREG_tree_reuse.md` par.2, ENTWURF): `None` ist der
/// Bestand, Zeile fuer Zeile. `Some(nodes)` ist ein wiederverwendeter Teilbaum
/// aus [`take_reuse_start`] mit `nodes[0]` als Wurzel: dann entfallen die
/// Wurzel-Determinisierung (die Suche laeuft in der Welt des gehaltenen Baums
/// weiter, siehe dort) und der Wurzel-`make_node`; die Gumbel-Ziehung, Top-m und
/// Sequential Halving laufen NEU ueber ALLE Wurzelkandidaten (Kinder plus
/// `untried`), uebernommene Kinder starten mit ihren Besuchen, Werten und
/// Prioren. `sims` zaehlt in beiden Faellen nur NEUE Simulationen
/// (`budget_used`). `survivors_out` erhaelt die Knoten-IDs der Halving-
/// Ueberlebenden (nur der Reuse-Einstieg fragt danach, siehe
/// [`gumbel_final_root_action_among`]).
#[allow(clippy::too_many_arguments)]
fn build_gumbel_tree_inner_for<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: &GameState,
    sims: u32,
    add_root_noise: bool,
    rng: &mut R,
    trace: Option<&mut GumbelTrace>,
    batch_root_expansion: bool,
    search_config: &SearchConfig,
    viewer: Option<usize>,
    retained_root: Option<Vec<Node>>,
    survivors_out: Option<&mut Vec<usize>>,
) -> Vec<Node> {
    // Self-Play-Kostenprofil (profiling.rs, Kategorie GumbelSearch): reine
    // Zeitmessung bei MOSAIC_PROFILE_SELFPLAY=1, sonst ein Durchreichen.
    crate::profiling::selfplay_profile::timed(crate::profiling::selfplay_profile::SelfplayCat::GumbelSearch, || {
        build_gumbel_tree_inner_for_body(
            net_policy, net_value, state, sims, add_root_noise, rng, trace, batch_root_expansion, search_config,
            viewer, retained_root, survivors_out,
        )
    })
}

#[allow(clippy::too_many_arguments)]
fn build_gumbel_tree_inner_for_body<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: &GameState,
    sims: u32,
    add_root_noise: bool,
    rng: &mut R,
    mut trace: Option<&mut GumbelTrace>,
    batch_root_expansion: bool,
    search_config: &SearchConfig,
    viewer: Option<usize>,
    retained_root: Option<Vec<Node>>,
    survivors_out: Option<&mut Vec<usize>>,
) -> Vec<Node> {
    let reused = retained_root.is_some();
    let mut root_state = state.clone();
    root_state.log.clear();
    // Tree Reuse: KEINE neue Welt ziehen -- die Statistiken des gehaltenen
    // Baums gehoeren zu SEINER Welt (`retained_world_matches`).
    if DETERMINIZE_ROOT_HIDDEN_INFO && !reused {
        determinize_root_for(&mut root_state, viewer, rng);
    }
    let root_player = root_state.current_player;
    // Variante B: Pro-Suche-Kontext (Betrachter + Salz) VOR dem ersten Knoten --
    // bei ausgeschaltetem Knopf eine Identitaet ohne RNG-Verbrauch.
    let leaf_config = with_round_transition_leaf_context(search_config, viewer.unwrap_or(root_player), rng);
    let search_config = &leaf_config;
    let mut nodes = match retained_root {
        None => {
            vec![make_node(net_policy, net_value, root_state, None, None, None, 0.0, root_player, rng, search_config)]
        }
        Some(retained) => retained,
    };
    // K1: `x0` einmal je Suche aus dem Wurzel-Forecast; alle weiteren Knoten
    // dieser Suche lesen die Kopie mit gesetzter Wurzelmarge.
    let root_config = with_root_margin(search_config, &nodes[0]);
    let search_config = &root_config;

    if let Some(t) = trace.as_deref_mut() {
        t.determinize_active = DETERMINIZE_ROOT_HIDDEN_INFO;
        t.root_value = Some(compute_root_value_debug(net_policy, net_value, &nodes[0].state, search_config.floor_shaping_w));
    }

    // Tree Reuse (`PREREG_tree_reuse.md` par.2): die Wurzel wird FRISCH
    // behandelt. Dazu wandern die uebernommenen Kinder als (Aktion, Prior)
    // zurueck in die Kandidatenliste, und `nodes[0].children` wird geleert; die
    // Kinder, die die neue Top-m-Ziehung trifft, haengt der Block nach der
    // Kandidatenbildung wieder ein (mit ihrem ganzen Teilbaum). Nicht gezogene
    // alte Kinder bleiben als verwaiste Knoten im Vektor (unerreichbar, kein
    // Backprop), ihre Aktion steht wie jeder nicht gezogene Kandidat mit N=0 in
    // `untried`. Im Bestand (`!reused`) leer und ohne Allokation.
    let mut retained_children: Vec<(Action, usize)> = Vec::new();
    if reused {
        let kids = std::mem::take(&mut nodes[0].children);
        for cid in kids {
            if let Some(act) = nodes[cid].action.clone() {
                // Prior zuerst lesen: `nodes[0]` wird gleich veraenderbar geliehen (E0502).
                let prior = nodes[cid].prior;
                nodes[0].untried.push((act.clone(), prior));
                retained_children.push((act, cid));
            }
        }
        // Stabil nach Prior absteigend, wie `build_untried_actions` sie liefert.
        nodes[0]
            .untried
            .sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    }

    let n_root = nodes[0].untried.len();
    if n_root == 0 {
        return nodes; // Wurzel terminal/keine legalen Züge -- nichts zu tun.
    }

    // Gumbel-Top-m an der Wurzel (§1 des Plans): je Kandidat einen Gumbel-
    // Wert ziehen, Score = g(a) + ln(prior(a)), Top m' behalten. `g(a)`
    // wird für die spätere Halbierungs-Rangfolge (§2) aufbewahrt (NICHT neu
    // gezogen).
    let m_prime = gumbel_top_m_for_budget(sims).min(n_root);
    let mut scored: Vec<(f64, f64, usize)> = nodes[0]
        .untried
        .iter()
        .enumerate()
        .map(|(i, &(_, p))| {
            // g(a) = 0 im deterministischen Modus (siehe Funktionskommentar).
            let g = if add_root_noise { sample_gumbel(rng) } else { 0.0 };
            (g + (p as f64).max(1e-9).ln(), g, i)
        })
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    // Anforderung 2b: ALLE legalen Wurzelkandidaten (nicht nur die Top-m) mit
    // prior/ln(prior)/Gumbel-g/Score + Top-16-Kennzeichnung -- muss VOR dem
    // Entfernen der gezogenen Einträge aus `nodes[0].untried` passieren
    // (`scored` referenziert deren Indizes).
    if let Some(t) = trace.as_deref_mut() {
        for (rank, &(score, g, idx)) in scored.iter().enumerate() {
            let (act, prior) = &nodes[0].untried[idx];
            let description = label_search_move(&SearchMove::Draft(act.clone()), Some(&nodes[0].state)).1;
            t.top_m.push(GumbelTraceCandidate {
                description,
                prior: *prior as f64,
                ln_prior: (*prior as f64).max(1e-9).ln(),
                gumbel_g: g,
                score,
                selected_top_m: rank < m_prime,
            });
        }
    }

    let mut chosen: Vec<(usize, f64)> = scored.iter().take(m_prime).map(|&(_, g, i)| (i, g)).collect();
    // Absteigend nach urspruenglichem Untried-Index entfernen, damit sich
    // die Indizes der VERBLEIBENDEN (nicht gezogenen) Einträge beim
    // Herausnehmen nicht verschieben.
    chosen.sort_by(|a, b| b.0.cmp(&a.0));
    let candidates: Vec<(Action, f32, f64)> = chosen
        .into_iter()
        .map(|(i, g)| {
            let (act, prior) = nodes[0].untried.remove(i);
            (act, prior, g)
        })
        .collect();
    // `nodes[0].untried` enthält jetzt nur noch die NICHT gezogenen
    // Kandidaten -- bleibt für `improved_policy`/das spätere Policy-Ziel
    // (§5, Phase 4) korrekt als "N(a)=0"-Menge erhalten.

    let mut candidate_node: Vec<Option<usize>> = vec![None; candidates.len()];
    // Tree Reuse: gezogene Kandidaten, zu denen ein uebernommenes Kind gehoert,
    // starten mit diesem Kind (Besuche, Werte, Teilbaum). `visit_candidate!`
    // steigt dort wegen `visits > 0` direkt per `descend_and_backprop` ab.
    if reused {
        for (ci, (act, _, _)) in candidates.iter().enumerate() {
            if let Some(&(_, cid)) = retained_children.iter().find(|(a, _)| a == act) {
                candidate_node[ci] = Some(cid);
                nodes[0].children.push(cid);
            }
        }
    }
    let mut current: Vec<usize> = (0..candidates.len()).collect();

    // Perf-Auftrag (2026-08-02): gebuendelte Erstexpansion ALLER Kandidaten
    // in EINEM Netz-Batch-Aufruf statt `candidates.len()` einzelner Evals,
    // siehe `BATCH_ROOT_EXPANSION`-Doku. NUR wenn (a) der Toggle aktiv ist,
    // (b) mehr als 1 Kandidat da ist (bei genau 1 gibt's nichts zu
    // buendeln, der `candidates.len()<=1`-Zweig unten bleibt unberuehrt),
    // (c) Policy- und Value-Netz IDENTISCH sind (Hybrid-Pfad, Task #88,
    // faellt weiterhin auf den unbatchten Pfad zurueck -- ausserhalb des
    // Scopes dieses Auftrags) und (d) `SHUFFLE_STACK_PEEK_IN_SEARCH` AUS
    // ist (sonst wuerde die geaenderte Kandidaten-Reihenfolge den
    // RNG-Verbrauch verschieben, siehe `BATCH_ROOT_EXPANSION`-Doku).
    let same_net_for_batching = net_value.is_none_or(|v| std::ptr::eq(v, net_policy));
    // Tree Reuse: kein gebuendelter Erstausbau, einige Kandidaten existieren
    // schon (`!reused` ist im Bestand immer wahr).
    if batch_root_expansion
        && candidates.len() > 1
        && same_net_for_batching
        && !SHUFFLE_STACK_PEEK_IN_SEARCH
        && !reused
    {
        let root_state = nodes[0].state.clone();
        batched_expand_root_candidates(
            net_policy, net_value, &root_state, &candidates, &mut nodes, &mut candidate_node, rng,
            search_config,
        );
    }

    // Expandiert (falls nötig) und simuliert EINEN weiteren Besuch für
    // Kandidat `ci` (Index in `candidates`/`candidate_node`).
    macro_rules! visit_candidate {
        ($ci:expr) => {{
            let ci = $ci;
            // par.4d Arm R2: Beleg-Zaehler, reine Zaehlung ohne Rueckwirkung.
            SEARCH_SIMULATIONS.with(|c| c.set(c.get() + 1));
            match candidate_node[ci] {
                // Klasse W (par.3b): ein Zufallsknoten wird IMMER ueber
                // `descend_and_backprop` besucht (er wuerfelt dort), auch mit
                // 0 Besuchen -- sein eigener Blattwert ist keine Backprop-Quelle.
                Some(cid) if nodes[cid].visits > 0 || nodes[cid].dice == DiceNodeKind::Chance => {
                    descend_and_backprop(net_policy, net_value, &mut nodes, cid, rng, search_config)
                }
                Some(cid) => {
                    // Perf-Auftrag (2026-08-02): per `batched_expand_root_candidates`
                    // bereits per Batch-Netz-Eval expandiert (Node existiert,
                    // `leaf_value` bereits berechnet), aber NOCH NICHT als
                    // Besuch gezaehlt (`visits==0`, Frisch-Knoten-Default) --
                    // hier NUR den Erstbesuch-Backprop nachholen, KEIN
                    // zweiter Netz-Eval (identische Backprop-Logik wie im
                    // `None`-Zweig unten, ohne die dortige vorangehende
                    // Netz-/Expansionsarbeit, die schon erledigt ist).
                    backprop_path(&mut nodes, cid);
                }
                None if is_dice_chance_edge(&nodes, 0, &candidates[ci].0) => {
                    // Klasse W (par.3b): Wurzelkandidat "Platte legen" ->
                    // Zufallsknoten, erster Durchgang wuerfelt sofort.
                    let (act, prior, _g) = candidates[ci].clone();
                    let cid = push_dice_chance_node(&mut nodes, 0, act, prior);
                    candidate_node[ci] = Some(cid);
                    descend_and_backprop(net_policy, net_value, &mut nodes, cid, rng, search_config);
                }
                None => {
                    let (act, prior, _g) = candidates[ci].clone();
                    let mover = nodes[0].state.current_player;
                    crate::profiling::note_gamestate_clone();
                    let mut g = Game { state: nodes[0].state.clone() };
                    if SHUFFLE_STACK_PEEK_IN_SEARCH && act == Action::DrawStackPeek {
                        // par.7 Variante A: aus Sicht des ziehenden Spielers.
                        crate::state::determinize_dome_pool(&mut g.state, Some(mover), rng);
                    }
                    if apply_tree_action(&mut g, &act, search_config) {
                        let mut child_state = g.state;
                        child_state.log.clear();
                        let child = make_node(
                            net_policy, net_value, child_state, Some(0), Some(&nodes[0].state), Some(act), prior, mover, rng,
                            search_config,
                        );
                        let cid = nodes.len();
                        nodes.push(child);
                        nodes[0].children.push(cid);
                        candidate_node[ci] = Some(cid);
                        backprop_path(&mut nodes, cid);
                    }
                    // Fehlgeschlagenes apply_drafting: `candidate_node[ci]`
                    // bleibt `None` -- der Kandidat faellt bei der naechsten
                    // Rangfolge automatisch raus (Q=0-Fallback unten trifft
                    // nie einen ECHTEN Kandidaten, da jeder in `current`
                    // vor der ersten Rangfolge mind. 1 Sim bekommen hat --
                    // ausser bei wiederholtem Fehlschlag, dann bleibt er
                    // einfach auf Q=0 stehen, kein Panik/Sonderfall noetig).
                }
            }
        }};
    }

    if candidates.len() <= 1 {
        for _ in 0..sims {
            visit_candidate!(0);
        }
    } else {
        let m_actual = candidates.len();
        let num_phases = (m_actual as f64).log2().ceil().max(1.0) as u32;
        // G2 (Vollaudit 2026-07-21): das Restbudget wird wie in mctx durch
        // die VERBLEIBENDE Phasenzahl geteilt (Laufvariable, pro Halbierung
        // dekrementiert) -- die frühere Division durch die feste Anfangs-
        // Phasenzahl unterbudgetierte die frühen Phasen und kippte den Rest
        // per Tail-Loop nur auf die Finalisten.
        let mut remaining_phases = num_phases;
        let mut budget_used: u32 = 0;
        let mut phase_num: u32 = 0;
        while current.len() > 1 && budget_used < sims {
            phase_num += 1;
            let remaining_slots = (remaining_phases as usize) * current.len();
            // Invariante "jeder in current bekommt mind. 1 Sim je Phase"
            // (extra >= 1) gilt nur für sims >= m -- bei kleinerem Budget
            // bricht `budget_used >= sims` die Phase vorzeitig ab und
            // unbesuchte Kandidaten bleiben auf dem Q=0-Fallback.
            let extra = (((sims - budget_used) as usize / remaining_slots.max(1)).max(1)) as u32;
            for &ci in &current.clone() {
                for _ in 0..extra {
                    if budget_used >= sims {
                        break;
                    }
                    visit_candidate!(ci);
                    budget_used += 1;
                }
            }
            // Rangfolge: g(a) + ln(prior(a)) + σ(Q̂(a)) -- Q̂ ist der
            // empirische Mittelwert des zugehörigen Wurzelkindes (inzwischen
            // mind. 1x besucht, siehe `extra = max(1, ...)` oben).
            let max_n = current
                .iter()
                .filter_map(|&ci| candidate_node[ci].map(|cid| nodes[cid].visits))
                .max()
                .unwrap_or(0);
            current.sort_by(|&a, &b| {
                let score = |ci: usize| -> f64 {
                    let (_, prior, g) = candidates[ci];
                    let q = match candidate_node[ci] {
                        Some(cid) if nodes[cid].visits > 0 => nodes[cid].value / nodes[cid].visits as f64,
                        _ => 0.0,
                    };
                    g + (prior as f64).max(1e-9).ln() + gumbel_sigma(q, max_n)
                };
                score(b).partial_cmp(&score(a)).unwrap_or(std::cmp::Ordering::Equal)
            });
            let keep = (current.len() / 2).max(2);

            // Anforderung 2c: Trace-Eintrag für DIESE Phase -- `current` ist
            // hier bereits absteigend nach Score sortiert (siehe `sort_by`
            // oben), `rank >= keep` markiert exakt die Kandidaten, die
            // gleich per `truncate` eliminiert werden. Reine Lesezugriffe auf
            // bereits vorhandene Werte, kein Effekt auf `current` selbst.
            if let Some(t) = trace.as_deref_mut() {
                let mut phase_candidates = Vec::with_capacity(current.len());
                for (rank, &ci) in current.iter().enumerate() {
                    let (act, prior, g) = &candidates[ci];
                    let (visits, q) = match candidate_node[ci] {
                        Some(cid) if nodes[cid].visits > 0 => {
                            (nodes[cid].visits, nodes[cid].value / nodes[cid].visits as f64)
                        }
                        Some(cid) => (nodes[cid].visits, 0.0),
                        None => (0, 0.0),
                    };
                    let sigma_q = gumbel_sigma(q, max_n);
                    let score = g + (*prior as f64).max(1e-9).ln() + sigma_q;
                    let description =
                        label_search_move(&SearchMove::Draft(act.clone()), Some(&nodes[0].state)).1;
                    // PREREG_points_head_plates.md (Stufe 2): Netz-Kopf-
                    // Ausgaben am bereits expandierten Kindzustand -- `None`
                    // nur bei wiederholt fehlgeschlagener Expansion (siehe
                    // `GumbelPhaseCandidate::raw_value`-Kommentar).
                    let (raw_value, points_forecast, opp_points_forecast, successor_state_json, mover) =
                        match candidate_node[ci] {
                            Some(cid) => (
                                nodes[cid].raw_value,
                                nodes[cid].points_forecast,
                                nodes[cid].opp_points_forecast,
                                Some(crate::serialize::state_to_json(&nodes[cid].state, false).to_string()),
                                Some(nodes[cid].player_who_acted),
                            ),
                            None => (None, None, None, None, None),
                        };
                    phase_candidates.push(GumbelPhaseCandidate {
                        description,
                        visits,
                        q,
                        sigma_q,
                        score,
                        eliminated: rank >= keep,
                        raw_value,
                        points_forecast,
                        opp_points_forecast,
                        successor_state_json,
                        mover,
                    });
                }
                t.phases.push(GumbelPhase { phase: phase_num, sims_per_survivor: extra, candidates: phase_candidates });
            }

            current.truncate(keep);
            remaining_phases = remaining_phases.saturating_sub(1).max(1);
        }
        // Restbudget (Rundungsreste) auf die verbliebenen Kandidaten verteilen.
        while budget_used < sims {
            for &ci in &current.clone() {
                if budget_used >= sims {
                    break;
                }
                visit_candidate!(ci);
                budget_used += 1;
            }
        }
    }

    // FS3 (`PREREG_asymmetric_selfplay.md` par.3a, Regel
    // `AGGR_OWN_Q_GAP_N_MIN_RULE`): `current` sind jetzt die Ueberlebenden der
    // LETZTEN Halving-Stufe (bei einem einzigen Kandidaten dieser eine). N_min
    // = ihre kleinste Besuchszahl (der Rest-Verteiler oben kann um 1
    // streuen). Reines Auslesen, kein Effekt auf Suche oder Zugwahl.
    nodes[0].halving_min_visits = current
        .iter()
        .filter_map(|&ci| candidate_node[ci].map(|cid| nodes[cid].visits))
        .min()
        .unwrap_or(0);
    // Tree Reuse: die Ueberlebenden als Knoten-IDs fuer die finale Zugwahl.
    // Mit uebernommenen Besuchen gilt "Ueberlebende = Kinder mit maximalen
    // Besuchen" nicht mehr (`gumbel_final_root_action` setzt das voraus).
    if let Some(out) = survivors_out {
        out.clear();
        out.extend(current.iter().filter_map(|&ci| candidate_node[ci]));
    }

    // Anforderung 2d: finale Zugwahl -- die Max-Visit-Menge (Sequential-
    // Halving-Überlebende) mit `ln(prior)+σ(Q)` je Finalist, exakt dieselbe
    // Menge/Formel wie `gumbel_final_root_action` (dort erneut, aber
    // unabhängig berechnet -- reiner Lesezugriff auf die fertigen `nodes`,
    // kein Effekt auf das Ergebnis).
    if let Some(t) = trace.as_deref_mut() {
        let children = &nodes[0].children;
        if !children.is_empty() {
            let max_n = children.iter().map(|&c| nodes[c].visits).max().unwrap_or(0);
            for &cid in children {
                if nodes[cid].visits != max_n {
                    continue;
                }
                let description = log_label(&nodes, cid);
                let ln_prior = (nodes[cid].prior as f64).max(1e-9).ln();
                let q = if nodes[cid].visits > 0 { nodes[cid].value / nodes[cid].visits as f64 } else { 0.0 };
                let sigma_q = gumbel_sigma(q, max_n);
                t.finalists.push(GumbelFinalist {
                    description,
                    visits: nodes[cid].visits,
                    ln_prior,
                    sigma_q,
                    score: ln_prior + sigma_q,
                    // PREREG_points_head_plates.md (Stufe 2): reiner
                    // Lesezugriff auf den bereits expandierten Knoten.
                    raw_value: nodes[cid].raw_value,
                    points_forecast: nodes[cid].points_forecast,
                    opp_points_forecast: nodes[cid].opp_points_forecast,
                });
            }
        }
    }

    nodes
}

/// Kurzlabel eines Knotens fürs Log (Aktionsbeschreibung bzw. „Wurzel"). Mit
/// Eltern-Zustand (VOR dem Zug) für Steinanzahl/Füllstand/Strafleisten-Hinweis.
fn log_label(nodes: &[Node], nid: usize) -> String {
    // Klasse W (par.3b): Zufallsknoten und Ausgaenge eigens benennen.
    match &nodes[nid].dice {
        DiceNodeKind::Chance => return "Platte legen (Wuerfel)".to_string(),
        DiceNodeKind::Outcome(r) => return format!("Wuerfel {:?} rot={}", r.source, r.rotation),
        DiceNodeKind::Decision => {}
    }
    match &nodes[nid].action {
        None => "Wurzel".to_string(),
        Some(a) => {
            let parent_state = nodes[nid].parent.map(|p| &nodes[p].state);
            label_search_move(&SearchMove::Draft(a.clone()), parent_state).1
        }
    }
}

/// Baut den PUCT-Suchbaum. `add_root_noise` aktiviert Dirichlet-Wurzel-Noise.
/// Mit `log = Some(..)` wird jede Simulation (Selection/Expansion/Eval/Backprop)
/// als Text protokolliert (für den Server-Debug-Log, analog `mcts::build_tree`).
/// Dispatcht komplett auf `build_gumbel_tree`, wenn `USE_GUMBEL_SEARCH` --
/// `log` wird in diesem Fall ignoriert (der textuelle Platzhalter-Eintrag
/// bleibt für Rückwärtskompatibilität, siehe `net_search_log_header`-
/// Konsumenten). `trace` (Task #95, Anforderung 2/3): NUR wenn `Some`, wird
/// zusätzlich der granulare Gumbel-Trace gesammelt (`build_gumbel_tree`) --
/// bei `USE_GUMBEL_SEARCH=false` (PUCT-Legacy-Pfad) bleibt `trace` ungenutzt,
/// PUCT hat keinen strukturierten Trace (nur den bestehenden Text-`log`).
/// ALLE Produktions-Aufrufstellen (Self-Play/Arena) übergeben `None` --
/// byte-identisch zum Vor-Task-#95-Verhalten. `search_config`
/// (PREREG_agent_encapsulation.md par.4 Punkt 4): nur im Gumbel-Pfad
/// wirksam (`gumbel_select_child`) -- der PUCT-Legacy-Pfad unten liest ihn
/// gar nicht, `best_puct` kennt keine Implicit-Minimax-Beimischung.
#[allow(clippy::too_many_arguments)]
fn build_net_tree<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    log: Option<&mut Vec<String>>,
    trace: Option<&mut GumbelTrace>,
    search_config: &SearchConfig,
) -> Vec<Node> {
    build_net_tree_for(net_policy, net_value, state, sims, c_puct, add_root_noise, rng, log, trace, search_config, None)
}

/// [`build_net_tree`] mit optionalem BETRACHTER der Wurzel-Determinisierung
/// ([`determinize_root_for`]). `None` ist der Bestand und wird von allen
/// Aufrufern ausser [`moon_order_post_search`] benutzt.
#[allow(clippy::too_many_arguments)]
fn build_net_tree_for<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    mut log: Option<&mut Vec<String>>,
    trace: Option<&mut GumbelTrace>,
    search_config: &SearchConfig,
    viewer: Option<usize>,
) -> Vec<Node> {
    if USE_GUMBEL_SEARCH {
        if let Some(l) = log.as_deref_mut() {
            l.push("  GUMBEL-SUCHE (kein granularer Text-Sim-Trace -- strukturierter Trace siehe `gumbel_trace`-Feld, falls angefordert)".to_string());
        }
        return build_gumbel_tree_for(
            net_policy, net_value, state, sims, add_root_noise, rng, trace, search_config, viewer,
        );
    }
    let names = [state.players[0].name.as_str(), state.players[1].name.as_str()];
    let mut root_state = state.clone();
    root_state.log.clear();
    if DETERMINIZE_ROOT_HIDDEN_INFO {
        determinize_root_for(&mut root_state, viewer, rng);
    }
    let root_player = root_state.current_player;
    // Variante B: siehe `build_gumbel_tree_inner_for` (Identitaet bei Knopf 0).
    let leaf_config = with_round_transition_leaf_context(search_config, viewer.unwrap_or(root_player), rng);
    let search_config = &leaf_config;
    let mut nodes =
        vec![make_node(net_policy, net_value, root_state, None, None, None, 0.0, root_player, rng, search_config)];
    // K1: siehe `build_gumbel_tree`.
    let root_config = with_root_margin(search_config, &nodes[0]);
    let search_config = &root_config;

    macro_rules! logln {
        ($($arg:tt)*) => { if let Some(l) = log.as_deref_mut() { l.push(format!($($arg)*)); } };
    }

    // Dirichlet-Noise auf die Wurzel-Priors mischen (Self-Play-Exploration).
    if add_root_noise && !nodes[0].untried.is_empty() {
        let noise = dirichlet(nodes[0].untried.len(), DIRICHLET_ALPHA, rng);
        for (i, entry) in nodes[0].untried.iter_mut().enumerate() {
            entry.1 = ((1.0 - DIRICHLET_EPS) * (entry.1 as f64) + DIRICHLET_EPS * noise[i]) as f32;
        }
        nodes[0]
            .untried
            .sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        logln!("  ROOT-NOISE gemischt (Dirichlet alpha={DIRICHLET_ALPHA}, eps={DIRICHLET_EPS})");
    }

    for sim in 0..sims {
        logln!("=== Sim {}/{} ===", sim + 1, sims);

        // Selection + (eine) Expansion.
        let mut nid = 0;
        // Fund 5 (externer Hinweis, 2026-07-20): ein fehlgeschlagenes
        // `apply_drafting` verwarf den Kandidaten still und liess `nid` auf
        // dem PARENT stehen -- die anschliessende Eval/Backprop-Sektion
        // backprop'te dann fälschlich noch einmal den Parent-eigenen,
        // bereits bekannten Blattwert (verzerrte Besuchszahlen ohne echten
        // Informationsgewinn). Fix: diese Sim sauber überspringen (kein
        // Eval/Backprop), statt den Parent nochmal zu zählen.
        let mut expansion_failed = false;
        loop {
            // Klasse W (par.3b), gleiche Regel wie in `descend_and_backprop`:
            // am Zufallsknoten wuerfeln statt waehlen.
            if nodes[nid].dice == DiceNodeKind::Chance {
                match dice_chance_step(net_policy, net_value, &mut nodes, nid, rng, search_config) {
                    Some((oid, true)) => {
                        nid = oid;
                        break;
                    }
                    Some((oid, false)) => {
                        nid = oid;
                        continue;
                    }
                    None => {
                        expansion_failed = true;
                        break;
                    }
                }
            }
            if nodes[nid].terminal {
                logln!("  SELECT #{nid} [{}] terminal", log_label(&nodes, nid));
                break;
            }
            // Progressive Widening ÜBER dem POLICY_MASS_CUTOFF-Präfix (externer
            // Bugfix-Hinweis, 2026-07-20): `untried` ist bereits beim Erzeugen des
            // Knotens auf den Cutoff-Präfix gekappt (siehe `build_untried_actions`,
            // schließt den Long Tail dauerhaft aus -- das bleibt), ABER ohne
            // zusätzliche Bremse hier würde ein Knoten mit dutzenden Kandidaten
            // (Runde 1, ~49% Top-1-Masse) seinen KOMPLETTEN Präfix erst voll
            // ausrollen (ein Kind pro Sim), bevor PUCT überhaupt einmal zwischen
            // ihnen differenzieren kann -- bei 150 Sims faktisch Breitensuche mit
            // Tiefe ~1-2 statt echter Suche. Derselbe `MAX_ACTIONS + WIDEN_FACTOR·
            // √N`-Wachstumscap wie `crate::mcts` (Heuristik-Suche) angewendet,
            // NUR auf den bereits gekappten Präfix -- der Long Tail bleibt
            // dauerhaft ausgeschlossen, aber selbst die guten Kandidaten kommen
            // erst nach und nach ins Spiel, sodass PUCT früh differenzieren kann.
            let widen_allowed = crate::mcts::MAX_ACTIONS
                + (crate::mcts::WIDEN_FACTOR * (nodes[nid].visits as f64).sqrt()) as usize;
            if !nodes[nid].untried.is_empty() && nodes[nid].children.len() < widen_allowed {
                let (act, prior) = nodes[nid].untried.remove(0); // höchster Prior zuerst
                if is_dice_chance_edge(&nodes, nid, &act) {
                    nid = push_dice_chance_node(&mut nodes, nid, act, prior);
                    continue;
                }
                let mover = nodes[nid].state.current_player;
                crate::profiling::note_gamestate_clone();
                let mut g = Game { state: nodes[nid].state.clone() };
                // Verdeckte-Information-Fix (externer Hinweis, Fund 6,
                // 2026-07-20): `execute_draw_stack_peek` (aufgerufen via
                // `apply_drafting` bei `DrawStackPeek`) liest sonst
                // `dome_tile_pool.remove(0)` -- die ECHTE, im realen Spiel
                // eigentlich verdeckte oberste Platte. Dieselbe
                // Determinisierung wie `round_transition_deep::
                // simulate_one_round` (mischt den Restpool einmalig beim
                // Runden-Eintritt): hier einmalig VOR jedem simulierten Peek,
                // da genau in diesem Moment eine neue verdeckte Information
                // aufgedeckt würde. `dome_tile_pool` enthält an dieser Stelle
                // ohnehin nur noch die ungezogenen Platten -- eine
                // Sonderbehandlung für bereits aufgedeckte ist nicht nötig.
                // BERICHTIGT 2026-09-10 (PREREG_dome_stack_information_sets.md
                // par.7 Variante A): "volles Mischen ist exakt richtig" war
                // falsch -- der zurueckgelegte Block des ziehenden Spielers
                // ist ihm bekannt, `determinize_dome_pool` laesst ihn stehen.
                if SHUFFLE_STACK_PEEK_IN_SEARCH && act == Action::DrawStackPeek {
                    // par.7 Variante A: aus Sicht des ziehenden Spielers.
                    crate::state::determinize_dome_pool(&mut g.state, Some(mover), rng);
                }
                if apply_tree_action(&mut g, &act, search_config) {
                    let mut child_state = g.state;
                    child_state.log.clear();
                    let terminal = child_state.phase != Phase::Drafting;
                    let child = make_node(
                        net_policy,
                        net_value,
                        child_state,
                        Some(nid),
                        Some(&nodes[nid].state),
                        Some(act.clone()),
                        prior,
                        mover,
                        rng,
                        search_config,
                    );
                    let cid = nodes.len();
                    nodes.push(child);
                    nodes[nid].children.push(cid);
                    logln!(
                        "  EXPAND #{nid} +[{}] → #{cid} (Zug: {}, prior={:.1}%{})",
                        label_search_move(&SearchMove::Draft(act), Some(&nodes[nid].state)).1,
                        names[mover],
                        prior * 100.0,
                        if terminal { ", terminal" } else { "" }
                    );
                    nid = cid;
                } else {
                    expansion_failed = true;
                }
                break;
            }
            if nodes[nid].children.is_empty() {
                break;
            }
            let cid = best_puct(&nodes, nid, c_puct);
            if log.is_some() {
                let sqrt_pv = (nodes[nid].visits.max(1) as f64).sqrt();
                let psum: f64 = nodes[nid]
                    .children
                    .iter()
                    .map(|&c| nodes[c].prior as f64)
                    .sum::<f64>()
                    .max(1e-8);
                let n = nodes[cid].visits as f64;
                let q = if n > 0.0 { nodes[cid].value / n } else { 0.0 };
                let p = nodes[cid].prior as f64 / psum;
                let u = c_puct * p * sqrt_pv / (1.0 + n);
                logln!(
                    "  SELECT #{nid} → #{cid} [{}] (Zug: {}) N={} P={:.3} Q={:.3} U={:.3} → {:.3}",
                    log_label(&nodes, cid), names[nodes[cid].player_who_acted],
                    nodes[cid].visits, p, q, u, q + u
                );
            }
            nid = cid;
        }

        if expansion_failed {
            logln!("  SKIP   Sim {} (apply_drafting fehlgeschlagen, kein Backprop)", sim + 1);
            continue;
        }

        // Eval: Blattwert wurde schon bei Knoten-Erzeugung berechnet (make_node).
        let value = nodes[nid].leaf_value;
        // Klasse S: Zweitakkumulator wie in `backprop_path`.
        let own = nodes[nid].own_leaf_value;
        // Klasse S, Modus B: Gegnerpunkte wie in `backprop_path`.
        let opp_pts = nodes[nid].aggr_opp_pts_leaf;
        let win_p = nodes[nid].win_p_leaf;
        logln!(
            "  EVAL   #{nid} ({}) win[{}]={:.3} win[{}]={:.3}",
            if ACTIVE_LEAF == LeafEval::Net { "Netz-Value" } else { "DFS-Solver" },
            names[0], value[0], names[1], value[1]
        );

        // Backprop (Netz-Blattwert, player_who_acted-Sicht).
        let mut bp = String::from("  BACKPROP");
        let mut cur = Some(nid);
        while let Some(i) = cur {
            nodes[i].visits += 1;
            let delta = value[nodes[i].player_who_acted];
            nodes[i].value += delta;
            nodes[i].own_value_sum += own[nodes[i].player_who_acted];
            nodes[i].win_p_sum += win_p[nodes[i].player_who_acted];
            if let Some(x) = opp_pts {
                nodes[i].aggr_opp_pts_sum += x;
                nodes[i].aggr_opp_pts_n += 1;
            }
            if log.is_some() {
                bp.push_str(&format!(" #{i}+={delta:.3}({})", names[nodes[i].player_who_acted]));
            }
            cur = nodes[i].parent;
        }
        logln!("{bp}");
    }

    nodes
}

// ── Mondstapel-Nachsuche (PREREG_moon_stack_order.md par.9, Stufe 3) ──────

/// Unterscheidungswert des Zufallsstroms der Mondstapel-Nachsuche
/// (`PREREG_search_rng_split.md`-Muster, gleiche Bauform wie
/// `self_play::EXCURSION_SEED_DISTINGUISHER` und
/// `self_play::RETURN_ORDER_SEED_DISTINGUISHER`).
///
/// EIGENER Wert, weder der eine noch der andere: alle drei ziehen mit
/// demselben Zaehler-Argument aus `derive_search_seed`, ein geteilter
/// Unterscheidungswert wuerde also identische Stroeme ergeben.
///
/// Er steht hier und nicht in `self_play.rs`, weil die Nachsuche ein
/// SUCH-Schritt ist (sie laeuft in jeder Netz-Arena, im Referee und in der
/// GUI, nicht nur im aufzeichnenden Self-Play).
pub(crate) const MOON_ORDER_SEARCH_SEED_DISTINGUISHER: u64 = 0x3D00_57AC_5EED_C0DE;

/// Die 5 rohen Moon-Order-Scores des Netzes fuer `state` -- derselbe
/// Extraktionsweg wie in [`drafting_action_priors`] und
/// [`node_from_net_outputs`] (Kopf `moon`, Reihenfolge `TileColor::NORMAL`).
/// Ein Forward-Pass; fehlt der Kopf, bleiben alle Scores `0.0` und
/// Plackett-Luce liefert eine Gleichverteilung ueber die Varianten.
fn net_moon_scores(net: &Net, state: &GameState) -> [f32; 5] {
    let feats = crate::profiling::timed(crate::profiling::note_features_ns, || {
        crate::features::features_for_net(net, state)
    });
    let (_logits, _value, moon, _points) = match try_batched_single_eval(net, &feats) {
        Some(row) => row,
        None => crate::profiling::timed_net_eval(1, || {
            net.eval(&feats).unwrap_or_else(|_| {
                note_net_eval_failure();
                (vec![0.0; NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new())
            })
        }),
    };
    let mut moon_scores = [0f32; 5];
    for (i, s) in moon.iter().take(5).enumerate() {
        moon_scores[i] = *s;
    }
    moon_scores
}

/// Reiner Kern der Nachsuche -- KEIN `Net`-Zugriff, keine Zufallszahl, direkt
/// testbar (gleiches Trennungsmuster wie `calibrate_win_prob_with` /
/// `apply_denial_tiebreak_with`).
///
/// Ablauf (`PREREG_moon_stack_order.md` par.9):
///   1. Kandidaten sind die EINDEUTIGEN Permutationen der Reststeine
///      ([`unique_moon_orders`], unveraendert -- hoechstens 3! = 6).
///   2. Der vorhandene `moon`-Kopf ordnet sie vor (Plackett-Luce wie im
///      Fan-out). Die Reihenfolge ist damit ABSTEIGEND nach Prior; sie
///      entscheidet, in welcher Reihenfolge bewertet wird, und sie
///      entscheidet bei Wertgleichheit (striktes `<` unten behaelt den
///      hoeheren Prior).
///   3. `evaluate(folgezustand, rang)` liefert den Wert des Folgezustands
///      AUS SICHT DES SPIELERS, DER DORT AM ZUG IST -- das ist der GEGNER.
///      Gewaehlt wird deshalb das MINIMUM. `None` heisst "nicht bewertbar"
///      (der Kandidat faellt aus, ohne die anderen zu beeinflussen).
///
/// Rueckgabe `None`: es gibt nichts zu entscheiden (weniger als zwei
/// eindeutige Reihenfolgen) oder kein Kandidat war bewertbar -- der Aufrufer
/// behaelt dann die kanonische Reihenfolge, die schon in `m` steht.
fn choose_moon_order_with<F>(
    state: &GameState,
    m: &Move,
    moon_scores: &[f32; 5],
    mut evaluate: F,
) -> Option<Vec<TileColor>>
where
    F: FnMut(&GameState, usize) -> Option<f64>,
{
    if m.take.source != TakeSource::SmallFactorySun || m.take.moon_order.len() < 2 {
        return None;
    }
    let variants = unique_moon_orders(&m.take.moon_order);
    if variants.len() < 2 {
        // Alle Reststeine derselben Farbe: eine einzige Reihenfolge, kein
        // Entscheid (par.3: der Ausnahmefall).
        return None;
    }
    // Vorordnung durch den Kopf. `sort_by` ist STABIL, und
    // `unique_moon_orders` liefert bereits eine feste Reihenfolge -- bei
    // gleichem Prior bleibt die Ordnung damit deterministisch.
    let mut ranked: Vec<(Vec<TileColor>, f64)> = variants
        .into_iter()
        .map(|seq| {
            let p = plackett_luce_prob(moon_scores, &seq);
            (seq, p)
        })
        .collect();
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

    let mut best: Option<(usize, f64)> = None;
    for (rank, (seq, _prior)) in ranked.iter().enumerate() {
        let mut candidate = m.clone();
        candidate.take.moon_order = seq.clone();
        crate::profiling::note_gamestate_clone();
        let mut g = Game { state: state.clone() };
        if g.apply_drafting(&Action::Stone(candidate)).is_err() {
            continue;
        }
        // Der Zug ist ausgefuehrt und `switch_player()` gelaufen
        // (`game.rs::apply_drafting`, Zweig `Action::Stone`) -- im
        // Folgezustand ist der GEGNER am Zug, genau der Halbzug, in dem sich
        // die Reihenfolge auswirkt (nur der OBERSTE Stein eines Mondstapels
        // ist ziehbar, `factory.rs:76`/`:96-97` `stack.last()`).
        let mut next = g.state;
        next.log.clear();
        if next.phase != Phase::Drafting {
            // Defensiv: nach einem Sonnenzug mit Rest >= 2 liegt der Rest auf
            // dem Mond, die Fabrik ist also nicht leer und die Runde nicht zu
            // Ende. Sollte es doch je so kommen, faellt der Kandidat aus,
            // statt eine Nicht-Drafting-Stellung in die Suche zu geben.
            continue;
        }
        let Some(opp_value) = evaluate(&next, rank) else { continue };
        if best.is_none_or(|(_, b)| opp_value < b) {
            best = Some((rank, opp_value));
        }
    }
    best.map(|(rank, _)| ranked[rank].0.clone())
}

/// Das TOR der Nachsuche als eigene, reine Funktion -- ohne `Net`, ohne
/// `rng`, direkt testbar (`PREREG_moon_stack_order.md` par.9, harte Auflage
/// "Bitidentitaet bei 0 und 1").
///
/// `true` genau dann, wenn ALLE vier Bedingungen gelten:
///   1. `moon_order_variants == `[`MOON_ORDER_VARIANTS_POST_SEARCH`],
///   2. `moon_order_search_sims > 0`,
///   3. die gewaehlte Aktion ist ein `SmallFactorySun`-Zug mit mindestens
///      zwei Reststeinen (dieselbe Bedingung wie der Fan-out in
///      [`build_untried_actions`]),
///   4. es gibt mindestens ZWEI eindeutige Reihenfolgen (bei drei gleichen
///      Resten gibt es nichts zu entscheiden, par.3).
///
/// Ist das Tor zu, ruehrt [`moon_order_post_search`] weder das Netz noch den
/// Zufallsstrom an.
pub(crate) fn moon_order_post_search_applies(
    search_config: &SearchConfig,
    action: Option<&Action>,
) -> bool {
    if search_config.moon_order_variants != MOON_ORDER_VARIANTS_POST_SEARCH
        || search_config.moon_order_search_sims == 0
    {
        return false;
    }
    let Some(Action::Stone(m)) = action else { return false };
    m.take.source == TakeSource::SmallFactorySun
        && m.take.moon_order.len() >= 2
        && unique_moon_orders(&m.take.moon_order).len() >= 2
}

// DIAGNOSE-ZAEHLER der Mondstapel-Nachsuche (PREREG_moon_stack_order.md par.9g,
// nachgetragen 2026-09-15). Zaehlt je Thread, wie oft die Nachsuche gelaufen ist
// und wie oft sie dabei eine ANDERE als die kanonische Reihenfolge gewaehlt hat.
//
// Warum ueberhaupt: ohne diese beiden Zahlen ist aus den Logs eines A/B nicht
// ablesbar, ob die Nachsuche ins Leere greift. Ein Nullbefund heisst dann
// entweder "sie waehlt fast immer dasselbe wie der Bestand" (dann ist der
// Horizont nicht der Hebel und Weg C aus par.10 faellt) oder "sie waehlt oft
// anders und es aendert den Ausgang nicht" (dann bleibt Weg C). Der Streu-Knopf
// der Rueckgabe hat seine `[return_order]`-Zeile seit dem Bau
// (self_play.rs:1188/1207); bei Stufe 3 wurde sie vergessen.
//
// Warum THREAD-LOKAL und nicht als Logzeile an Ort und Stelle: `state` ist hier
// nur unveraenderlich geliehen, `log_event` braucht `&mut`. Ein `println!` wuerde
// auf stdout landen statt im Spiel-Log und bei rund 24 Ereignissen je Partie die
// Laufausgabe fluten. Der Self-Play-Pfad liest die Zaehler am Partieende einmal
// aus (`take_moon_order_diag`) und schreibt EINE Zeile.
//
// Kosten bei ausgeschalteter Nachsuche: keine. Der Zaehler wird erst hinter dem
// Early-Out von `moon_order_post_search_applies` beruehrt, der Zweig bleibt bei
// `moon_order_variants != 2` unbetreten und damit bitidentisch.
thread_local! {
    static MOON_ORDER_DIAG: std::cell::Cell<(u64, u64)> = const { std::cell::Cell::new((0, 0)) };
}

/// Liest die Zaehler aus und setzt sie zurueck: `(applied, changed)`.
/// Zuruecksetzen gehoert dazu, damit die Zahl einer Partie gehoert und nicht dem
/// Thread seit Prozessstart -- der Worker spielt viele Partien hintereinander.
pub fn take_moon_order_diag() -> (u64, u64) {
    MOON_ORDER_DIAG.with(|c| c.replace((0, 0)))
}

/// Nachsuche ueber die Mondstapel-Reihenfolge, NACH der Zugwahl
/// (`PREREG_moon_stack_order.md` par.9, Stufe 3).
///
/// **Sie laeuft ausschliesslich bei `search_config.moon_order_variants ==`
/// [`MOON_ORDER_VARIANTS_POST_SEARCH`].** Bei `0` und `1` ist die erste Zeile
/// ein Early-Out: kein Netzaufruf, keine Zustandskopie, KEINE Zufallszahl aus
/// `rng` -- der Ablauf bleibt bitidentisch zum Bestand. Das gilt auch fuer
/// jeden Zug, der gar kein Sonnenzug aus einer kleinen Fabrik mit mindestens
/// zwei Reststeinen ist (zweiter Early-Out, vor der Seed-Ziehung).
///
/// Bewertet wird JE VARIANTE ein FOLGEZUSTAND, in dem der GEGNER am Zug ist,
/// mit [`build_net_tree`] -- der vorhandene Suchtreiber, kein zweiter.
/// Kennzahl ist [`v_mix`] an dessen Wurzel: der Wert aus Sicht des Spielers,
/// der dort am Zug ist (`node_own_value`-Doku), gemischt mit den Q-Werten der
/// bereits besuchten Kinder. Genau dieses Mischen ist der Zweck -- eine reine
/// Blattbewertung saehe nicht, was der Gegner mit dem obersten Stein macht
/// (par.9: "Eine reine Blattbewertung reicht dafuer NICHT").
///
/// **Determinismus:** aus `rng` wird GENAU EINE Zahl gezogen, und zwar nur,
/// wenn die Nachsuche wirklich laeuft. Aus ihr leitet
/// `derive_search_seed(base ^ `[`MOON_ORDER_SEARCH_SEED_DISTINGUISHER`]`,
/// rang)` je Variante einen eigenen Strom ab (Muster
/// `PREREG_search_rng_split.md`). Damit haengt der Zufall der Nachsuche nicht
/// davon ab, wie viele Zahlen sie selbst verbraucht, und der Hauptstrom
/// verschiebt sich um genau einen Zug. Kein globaler RNG.
#[allow(clippy::too_many_arguments)]
pub(crate) fn moon_order_post_search<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: &GameState,
    action: Option<Action>,
    c_puct: f64,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Option<Action> {
    if !moon_order_post_search_applies(search_config, action.as_ref()) {
        return action;
    }
    // Weg A hat Vorrang vor Stufe 3: spielt diese Seite mit dem
    // Entscheidungsknoten, ist die Reihenfolge in `action` ohnehin nur ein
    // Platzhalter (`apply_drafting` verwirft sie und oeffnet den Knoten) -- eine
    // Nachsuche darueber waere verworfenes Rechnen. Bei ausgeschaltetem Tor
    // (Bestand, `moon_order_variants == 2`) ist die Bedingung `false` und der
    // Zweig unveraendert.
    if let Some(Action::Stone(m)) = action.as_ref() {
        if crate::game::moon_order_node_applies(state, m) {
            return action;
        }
    }
    // par.11 Weg C3: bei `moon_order_search_scale == 1` wird das Budget mit der
    // Rundenrestlaenge gewichtet (Faktor 0,5 bis 1,5, im Mittel rund 1) --
    // frueh in der Runde laenger rechnen, kurz vor Schluss kuerzer. Bei 0 ist
    // es exakt der Bestandswert, kein Aufruf, bitidentisch.
    let sims = if search_config.moon_order_search_scale == 1 {
        ((search_config.moon_order_search_sims as f64 * moon_order_scale_factor(state)).round())
            .max(1.0) as u32
    } else {
        search_config.moon_order_search_sims
    };
    let m = match action.as_ref() {
        Some(Action::Stone(m)) => m.clone(),
        // Vom Tor bereits ausgeschlossen -- der Zweig ist unerreichbar und
        // steht nur, weil das Muster hier gebunden werden muss.
        _ => return action,
    };
    // Ab hier laeuft die Nachsuche wirklich -- erst JETZT kostet sie einen
    // Netzaufruf und genau eine Zahl aus dem Suchstrom.
    let moon_scores = net_moon_scores(net_policy, state);
    let base: u64 = rng.random();
    // Review-Befund #8 (`PREREG_moon_stack_order.md` par.13): `next` hat den
    // GEGNER am Zug, gesucht wird aber fuer den Spieler, der den Mondzug macht.
    // Bis 2026-09-26 determinisierte `build_net_tree` mit `viewer =
    // next.current_player` -- die Nachsuche kannte die Rueckgabe-Bloecke des
    // Gegners in echter Reihenfolge (Orakel) und mischte den eigenen. Jetzt
    // ist der Betrachter ausdruecklich der Ziehende, wie bei
    // `search_start_placement`. Der Pfad laeuft nur bei `moon_order_variants
    // == 2`; der Bestand (1) erreicht diese Zeile nie.
    let mover = state.current_player;
    let chosen = choose_moon_order_with(state, &m, &moon_scores, |next, rank| {
        use rand::SeedableRng as _;
        let mut sub = rand::rngs::StdRng::seed_from_u64(derive_search_seed(
            base ^ MOON_ORDER_SEARCH_SEED_DISTINGUISHER,
            rank as u64,
        ));
        let nodes = build_net_tree_for(
            net_policy, net_value, next, sims, c_puct, false, &mut sub, None, None, search_config, Some(mover),
        );
        Some(v_mix(&nodes, 0))
    });
    match chosen {
        Some(seq) => {
            // par.9g: Ausloesung und Abweichung zaehlen, bevor `seq` einzieht.
            // `m.take.moon_order` ist hier noch die KANONISCHE Reihenfolge --
            // die Nachsuche faechert nicht auf, sie entscheidet nachtraeglich.
            let changed = u64::from(m.take.moon_order != seq);
            MOON_ORDER_DIAG.with(|c| {
                let (a, ch) = c.get();
                c.set((a + 1, ch + changed));
            });
            let mut mm = m;
            mm.take.moon_order = seq;
            Some(Action::Stone(mm))
        }
        None => action,
    }
}

/// Das Runde-5-Tor der Netz-Sucheinstiege (`PREREG_r5_net_vs_solver.md`
/// par.2): `true` = der Expectiminimax-Loeser (`round5.rs`) entscheidet diesen
/// Drafting-Zug, `false` = die Netzsuche laeuft wie in Runde 1-4.
///
/// Bis 2026-09-26 stand hier an fuenf Stellen `round5::applies(state) &&
/// round5::net_solver_enabled()` -- ein prozessweiter OnceLock, der in einer
/// Arena auf beide Seiten wirkte. Jetzt liest jede Seite ihr eigenes Feld
/// [`SearchConfig::r5_net_solver`]; dessen Env-Default ist derselbe OnceLock,
/// eine Seite ohne Spec-Feld verhaelt sich also wie vorher.
pub(crate) fn r5_solver_takes_over(state: &GameState, search_config: &SearchConfig) -> bool {
    search_config.r5_net_solver && crate::round5::applies(state)
}

/// Warntext, wenn eine Spec `r5_net_sims` setzt, die Seite in Runde 5 aber
/// den Loeser nutzt (`r5_net_solver` an) -- dann ist das Feld wirkungslos
/// (Code-Review 2026-10-02 Befund 22a, siehe [`r5_adjusted_base_sims`]).
pub(crate) fn r5_net_sims_ineffective_warning(
    path: &str,
    r5_net_sims: Option<u32>,
    r5_net_solver: bool,
) -> Option<String> {
    match r5_net_sims {
        Some(n) if r5_net_solver => Some(format!(
            "⚠️  Spec-Datei {path}: 'r5_net_sims' = {n} ist WIRKUNGSLOS, weil r5_net_solver an ist              (Spec-Feld fehlt oder 1, bzw. MOSAIC_R5_NET_SOLVER) -- in Runde 5 entscheidet der              Loeser. Fuer Netzsuche in Runde 5 'r5_net_solver': 0 setzen."
        )),
        _ => None,
    }
}

/// Basis-Sims einer Netz-Entscheidung DIESER Seite
/// (`PREREG_r5_net_vs_solver.md` par.5b, Feld [`SearchConfig::r5_net_sims`]):
/// in Runde 5 (`round5::applies`), wenn die NETZSUCHE dort spielt
/// (`r5_net_solver == false`) und das Feld gesetzt ist, dessen Wert; sonst
/// `base_sims` unveraendert. Bei ungesetztem Feld (Default) ist das immer
/// `base_sims` -- kein weiterer Zustands- oder RNG-Zugriff, byte-identisch.
pub(crate) fn r5_adjusted_base_sims(state: &GameState, base_sims: u32, search_config: &SearchConfig) -> u32 {
    match search_config.r5_net_sims {
        Some(n) if !search_config.r5_net_solver && crate::round5::applies(state) => n,
        _ => base_sims,
    }
}

/// Basis-Sims einer Netz-Entscheidung DIESER Seite mit beiden Rundenfeldern
/// (`PREREG_entity_search_generations.md` par.4d, Feld
/// [`SearchConfig::round_net_sims`]): im Drafting der Runden 1-4 der Wert der
/// Runde, wenn das Feld gesetzt ist; sonst (Runde 5, andere Phase, Feld
/// ungesetzt) [`r5_adjusted_base_sims`] unveraendert. Bei ungesetztem Feld
/// also exakt der Bestand, ohne weiteren Zustands- oder RNG-Zugriff.
///
/// Arm R2 (par.4d, Feld [`SearchConfig::node_kind_net_sims`]): ist es gesetzt,
/// gilt im Drafting der Runden 1-4 statt des Rundenwerts der Wert der
/// Knotenart ([`node_kind_of`] ueber `drafting_actions(state)`, also dieselbe
/// Liste, die die Suche an der Wurzel sieht). Es hat Vorrang vor
/// `round_net_sims`; ungesetzt wird `drafting_actions` nicht aufgerufen.
pub(crate) fn round_adjusted_base_sims(state: &GameState, base_sims: u32, search_config: &SearchConfig) -> u32 {
    if state.phase == Phase::Drafting && (1..=4).contains(&state.round_number) {
        if let Some(per_kind) = search_config.node_kind_net_sims {
            return per_kind.get(node_kind_of(&drafting_actions(state)));
        }
        if let Some(per_round) = search_config.round_net_sims {
            return per_round[(state.round_number - 1) as usize];
        }
    }
    r5_adjusted_base_sims(state, base_sims, search_config)
}

/// Basis-Sims der Startsetzungs-Suche DIESER Seite (par.4d): `main` aus
/// [`SearchConfig::node_kind_net_sims`], sonst der Wert von Runde 1 aus
/// [`SearchConfig::round_net_sims`], sonst `base_sims` (Bestand).
pub(crate) fn start_placement_base_sims(base_sims: u32, search_config: &SearchConfig) -> u32 {
    if let Some(per_kind) = search_config.node_kind_net_sims {
        return per_kind.main;
    }
    search_config.round_net_sims.map_or(base_sims, |per_round| per_round[0])
}

/// Groesste Sim-Zahl, die die Spec-Felder DIESER Seite ueber die Basis hinaus
/// setzen koennen (`r5_net_sims`, `round_net_sims`, `node_kind_net_sims`); 0,
/// wenn keines gesetzt ist. Nur fuer Haenger-Alarme gedacht, nicht fuer die
/// Suche selbst.
pub(crate) fn max_spec_override_sims(search_config: &SearchConfig) -> u32 {
    let rounds = search_config.round_net_sims.map_or(0, |r| r.into_iter().max().unwrap_or(0));
    let kinds = search_config.node_kind_net_sims.map_or(0, |k| NodeKind::ALL.iter().map(|&n| k.get(n)).max().unwrap_or(0));
    search_config.r5_net_sims.unwrap_or(0).max(rounds).max(kinds)
}

// ── Sims je Knotenart (PREREG_entity_search_generations.md par.4d, Arm R2) ──

/// Art eines Drafting-Entscheidungsknotens, bestimmt aus der Menge der legalen
/// Aktionsarten ([`node_kind_of`]). Dieselbe Einteilung wie die Zaehlung in
/// par.4d (Tabelle "Arm R2").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeKind {
    /// Alles, was keine der vier Teilstufen unten ist (Steine, Platte nehmen,
    /// Chips, gemischte Listen mit Stapel-Blick).
    Main,
    /// Nur `ChooseDomeRotation` (Stufe 2 der Kuppelwahl).
    Rotation,
    /// Nur `ChooseMoonTop` (Mondstapel-Reihenfolge).
    MoonOrder,
    /// Nur {`DrawStackPeek`, `StopDrawStack`} oder nur `ChooseDrawStackSlot`
    /// oder nur `ChooseReturnFirst` (Teilknoten des Stapelzugs).
    StackSub,
    /// Nur `ChooseDomeSlot` (Kuppelwahl aus der Auslage ohne andere Aktion).
    SlotOnly,
}

impl NodeKind {
    /// Alle Knotenarten in fester Reihenfolge (Index = [`Self::index`]).
    pub const ALL: [NodeKind; 5] =
        [NodeKind::Main, NodeKind::Rotation, NodeKind::MoonOrder, NodeKind::StackSub, NodeKind::SlotOnly];

    /// Schluessel im Spec-Feld `node_kind_net_sims` und in der Logzeile `[node_sims]`.
    pub fn name(self) -> &'static str {
        match self {
            NodeKind::Main => "main",
            NodeKind::Rotation => "rotation",
            NodeKind::MoonOrder => "moon_order",
            NodeKind::StackSub => "stack_sub",
            NodeKind::SlotOnly => "slot_only",
        }
    }

    /// Umkehrung von [`Self::name`].
    pub fn from_name(name: &str) -> Option<NodeKind> {
        NodeKind::ALL.into_iter().find(|k| k.name() == name)
    }

    /// Position in [`Self::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }
}

/// Knotenart einer legalen Aktionsliste (par.4d Arm R2). Die EINZIGE Stelle
/// dieser Zuordnung; Abgleich mit der Zaehlung der Prereg in par.10.20.
pub fn node_kind_of(actions: &[Action]) -> NodeKind {
    let all = |pred: fn(&Action) -> bool| !actions.is_empty() && actions.iter().all(pred);
    if all(|a| matches!(a, Action::ChooseDomeRotation(_))) {
        NodeKind::Rotation
    } else if all(|a| matches!(a, Action::ChooseMoonTop(_))) {
        NodeKind::MoonOrder
    } else if all(|a| matches!(a, Action::DrawStackPeek | Action::StopDrawStack))
        || all(|a| matches!(a, Action::ChooseDrawStackSlot(_)))
        || all(|a| matches!(a, Action::ChooseReturnFirst(_)))
    {
        NodeKind::StackSub
    } else if all(|a| matches!(a, Action::ChooseDomeSlot(_))) {
        NodeKind::SlotOnly
    } else {
        NodeKind::Main
    }
}

/// Sims je Knotenart, Wert von [`SearchConfig::node_kind_net_sims`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeKindSims {
    pub main: u32,
    pub rotation: u32,
    pub moon_order: u32,
    pub stack_sub: u32,
    pub slot_only: u32,
}

impl NodeKindSims {
    /// Sims der Knotenart `kind`.
    pub fn get(&self, kind: NodeKind) -> u32 {
        match kind {
            NodeKind::Main => self.main,
            NodeKind::Rotation => self.rotation,
            NodeKind::MoonOrder => self.moon_order,
            NodeKind::StackSub => self.stack_sub,
            NodeKind::SlotOnly => self.slot_only,
        }
    }

    fn slot_mut(&mut self, kind: NodeKind) -> &mut u32 {
        match kind {
            NodeKind::Main => &mut self.main,
            NodeKind::Rotation => &mut self.rotation,
            NodeKind::MoonOrder => &mut self.moon_order,
            NodeKind::StackSub => &mut self.stack_sub,
            NodeKind::SlotOnly => &mut self.slot_only,
        }
    }
}

/// Beleg-Zaehler je Spieler, Runde (1-5) und Knotenart (par.4d Arm R2, Auftrag
/// "die Suche faehrt je Knotenart die gesetzten Sims"): Suchen, Summe des
/// uebergebenen Budgets, Summe der wirklich gelaufenen Simulationen
/// ([`search_simulations_executed`]). Gefuellt nur im Arena-Einstieg
/// (`self_play::net_arena_choose_action_with_tree`), ausgegeben als EINE
/// Logzeile `[node_sims]` je Partie und nur, wenn mindestens eine Seite
/// `node_kind_net_sims` setzt (sonst bleibt das Log bitgleich).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NodeSimsCell {
    pub searches: u64,
    pub budget: u64,
    pub executed: u64,
}

/// Zaehler einer Partie je Spieler: `configured` = die Seite setzt
/// `node_kind_net_sims`; `cells[runde - 1][knotenart]`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NodeSimsDiag {
    pub configured: bool,
    pub cells: [[NodeSimsCell; 5]; 5],
}

thread_local! {
    static NODE_SIMS_DIAG: std::cell::Cell<[NodeSimsDiag; 2]> =
        std::cell::Cell::new([NodeSimsDiag::default(); 2]);
    /// Zahl der Wurzel-Simulationen (`visit_candidate!` im Gumbel-Rumpf) seit
    /// Thread-Start; nur gelesen, nie zurueckgesetzt, Differenzen um eine
    /// Suche herum ergeben deren Simulationen. Kein Einfluss auf die Suche.
    static SEARCH_SIMULATIONS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Stand des thread-lokalen Simulationszaehlers (siehe `SEARCH_SIMULATIONS`).
pub fn search_simulations_executed() -> u64 {
    SEARCH_SIMULATIONS.with(|c| c.get())
}

/// Traegt eine Suche in den Beleg-Zaehler ein (siehe [`NodeSimsDiag`]).
pub(crate) fn note_node_sims(
    state: &GameState,
    actions: &[Action],
    search_config: &SearchConfig,
    budget: u32,
    executed: u64,
) {
    let player = state.current_player;
    let round = state.round_number as usize;
    if player >= 2 || !(1..=5).contains(&round) {
        return;
    }
    let kind = node_kind_of(actions);
    NODE_SIMS_DIAG.with(|c| {
        let mut d = c.get();
        d[player].configured |= search_config.node_kind_net_sims.is_some();
        let cell = &mut d[player].cells[round - 1][kind.index()];
        cell.searches += 1;
        cell.budget += u64::from(budget);
        cell.executed += executed;
        c.set(d);
    });
}

/// Liest den Beleg-Zaehler aus und setzt ihn zurueck (Muster
/// [`take_tree_reuse_diag`]).
pub fn take_node_sims_diag() -> [NodeSimsDiag; 2] {
    NODE_SIMS_DIAG.with(|c| c.replace([NodeSimsDiag::default(); 2]))
}

/// Logzeile `[node_sims]` einer Partie, `None`, wenn keine Seite
/// `node_kind_net_sims` setzt. Je Spieler `p0` / `p1`, `cfg` = Feld gesetzt,
/// danach je belegter Zelle `r<runde>.<knotenart>=<suchen>:<budget>:<gelaufen>`.
pub fn format_node_sims_line(diag: &[NodeSimsDiag; 2]) -> Option<String> {
    if !diag.iter().any(|d| d.configured) {
        return None;
    }
    let side = |d: &NodeSimsDiag| {
        let mut parts = vec![if d.configured { "cfg".to_string() } else { "base".to_string() }];
        for (r, row) in d.cells.iter().enumerate() {
            for kind in NodeKind::ALL {
                let c = row[kind.index()];
                if c.searches > 0 {
                    parts.push(format!("r{}.{}={}:{}:{}", r + 1, kind.name(), c.searches, c.budget, c.executed));
                }
            }
        }
        parts.join(" ")
    };
    Some(format!("[node_sims] p0 {} | p1 {}", side(&diag[0]), side(&diag[1])))
}

/// Der Loeser-Zug DIESER SEITE, sobald [`r5_solver_takes_over`] greift
/// (`PREREG_r5_net_vs_solver.md` par.5a): Bauform und Budget aus
/// [`SearchConfig::r5_solver_iterative`] / [`SearchConfig::r5_solver_node_budget`].
///
/// Bis 2026-09-26 stand an diesen Stellen `crate::round5::choose_action(state)`.
/// Mit den Default-Feldern (`false`, `round5::node_budget()`) ruft
/// `choose_action_for_side` denselben Kern mit denselben Argumenten
/// (`round5::choose_action_inner(state, chance_nodes_enabled(), node_budget())`),
/// also byte-identisch; kein zusaetzlicher Zustands- oder RNG-Zugriff.
fn r5_solver_action(state: &GameState, search_config: &SearchConfig) -> Option<Action> {
    crate::round5::choose_action_for_side(
        state,
        search_config.r5_solver_iterative,
        search_config.r5_solver_node_budget,
    )
}

/// Loeser-Zug plus Wurzel-Q (Gewinnwahrscheinlichkeit aus Sicht des
/// Ziehenden) fuer den Self-Play-Record-Einstieg
/// [`net_root_child_stats_policy_and_prior`].
///
/// Bestandspfad (`r5_solver_iterative == false`) wie bis 2026-09-26: ZUERST der
/// Zug ueber den Loeser, DANN der Wurzelwert aus einem zweiten Lauf
/// `choose_action_with_analysis` (Begruendung siehe dort am Aufrufer). Mit
/// Default-Budget dieselben Aufrufe in derselben Reihenfolge.
///
/// Iterativ: EIN Lauf liefert beides -- der Wurzelwert gehoert dann genau zum
/// gespielten Zug, und ein zweiter Lauf mit bis zu 2000 Knoten waere doppelte
/// Rechenzeit fuer eine Metadatenzahl.
fn r5_solver_action_and_root_q(state: &GameState, search_config: &SearchConfig) -> (Option<Action>, Option<f64>) {
    if search_config.r5_solver_iterative {
        let out = crate::round5::choose_action_iterative(state, search_config.r5_solver_node_budget);
        let root_q = out.as_ref().map(|o| crate::round5::margin_to_win_prob(o.value));
        return (out.map(|o| o.action), root_q);
    }
    let chosen = r5_solver_action(state, search_config);
    let root_q = crate::round5::choose_action_with_analysis_for_side(state, false, search_config.r5_solver_node_budget)
        .1
        .get("moves")
        .and_then(|m| m.as_array())
        .and_then(|moves| moves.iter().find(|mv| mv.get("chosen").and_then(Value::as_bool) == Some(true)))
        .and_then(|mv| mv.get("mcts_q"))
        .and_then(Value::as_f64);
    (chosen, root_q)
}

/// Beste Drafting-Aktion per Netz-PUCT (meistbesuchtes Wurzelkind). None außerhalb
/// der Drafting-Phase. `add_root_noise` nur im Self-Play aktivieren.
/// `search_config` (PREREG_agent_encapsulation.md par.3/par.4): pro-Seite-
/// Suchkonfiguration (Welle 1: nur `implicit_minimax_alpha`), vom Aufrufer
/// (typischerweise `self_play::NetArenaAgent`) durchgereicht.
pub fn net_search_drafting_action<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Option<Action> {
    if state.phase != Phase::Drafting {
        return None;
    }
    // Runde 5: exakte Alpha-Beta-Wahl statt Netz-PUCT -- die BLATTBEWERTUNG
    // dort ist exakt (optimales Tiling + Endwertung des erreichten Bretts),
    // was das Netz nur schaetzen kann. Dass das die bessere Wahl IST, war nie
    // gegatet: siehe `SearchConfig::r5_net_solver` fuer den Knopf je Seite und
    // `PREREG_r5_net_vs_solver.md` fuer die Gegenprobe.
    if r5_solver_takes_over(state, search_config) {
        return r5_solver_action(state, search_config);
    }
    // PREREG_ismcts_determinizations.md: Getter statt Konstante (siehe
    // `num_determinizations`-Doku) -- der `<= 1`-Kurzschluss bleibt exakt
    // erhalten, `k=1` (Default) ist weiterhin byte-identisch.
    let k = num_determinizations();
    if k <= 1 {
        let nodes = build_net_tree(net, None, state, sims, c_puct, add_root_noise, rng, None, None, search_config);
        let best = select_final_root_child(&nodes)?;
        // `PREREG_moon_stack_order.md` par.9: Early-Out bei jedem anderen
        // Wert als 2 -- unveraendert bitidentisch.
        return moon_order_post_search(
            net, None, state, nodes[best].action.clone(), c_puct, rng, search_config,
        );
    }
    // ISMCTS-Mehrfach-Determinisierung (Task #65): finale Zugwahl = argmax
    // der über die Welten GEMITTELTEN completed-Q-Politik (siehe
    // `average_completed_q_policy`-Kommentar), nicht mehr
    // `select_final_root_child` auf einem Einzelbaum -- letzteres hätte
    // keinen sinnvollen "einen" Baum mehr, über den es entscheiden könnte.
    let forest = build_determinized_forest(net, None, state, sims, c_puct, add_root_noise, k, rng, search_config);
    let chosen = average_completed_q_policy(&forest)
        .into_iter()
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(a, _)| a);
    moon_order_post_search(net, None, state, chosen, c_puct, rng, search_config)
}

// ── Tree Reuse (PREREG_tree_reuse.md par.2, ENTWURF 2026-10-05) ─────────────
//
// STAND: ENTWURF, NICHT KOMPILIERT, NICHT GEMESSEN. Geschrieben waehrend einer
// exklusiven Erzeugung ohne Build; erst nach dem Kompilat und den Abnahmen unten
// darf der Knopf in eine Arena.
//
// Bauform: der Arena-Agent (`self_play::NetArenaAgent`) haelt je Seite und Partie
// ein `Option<RetainedTree>` = den GANZEN Baum seiner letzten Suche. Beim
// naechsten eigenen Entscheid sucht [`take_reuse_start`] darin einen Knoten, an
// dem diese Seite zieht und dessen Zustand zum echten Zustand passt
// ([`retained_world_matches`]); dessen Teilbaum wird die neue Wurzel. Kein Treffer
// (Gegnerzug nicht expandiert, Rundenwechsel, verdeckte Information anders
// aufgedeckt, Bauer-Vorzug mit anderem Zug, Mondstapel-Nachsuche mit anderer
// Reihenfolge) = frische Suche, exakt der Bestandsweg. Die Kanten werden also
// nicht einzeln (eigener Zug, dann Gegnerzug) abgelaufen, sondern ueber den
// ZUSTAND gesucht -- das deckt mehrstufige Zuege (Kuppelwahl in zwei Stufen,
// Stapel-Zug, Ein-Aktion-Kurzschluss ohne Suche) mit ab, ohne den Zugverlauf
// zwischen zwei Entscheiden kennen zu muessen.
//
// Welt: die Suche determinisiert ihre Wurzel EINMAL je Suche
// (`DETERMINIZE_ROOT_HIDDEN_INFO`). Ein uebernommener Teilbaum lebt in der Welt
// der Suche, die ihn gebaut hat; seine Statistiken sind nur in DIESER Welt
// gueltig. Darum zieht eine Reuse-Suche KEINE neue Welt, sondern sucht in der
// alten weiter -- zulaessig nur, solange die alte Welt mit allem vereinbar ist,
// was seitdem sichtbar wurde (Pruefung in `retained_world_matches`). Eintrag in
// `docs/architecture_reference.md`, Abschnitt "Wo der Code Information
// ABSICHTLICH vernichtet".
//
// Budget: `sims` zaehlt nur NEUE Simulationen (`budget_used` im Gumbel-Rumpf);
// uebernommene Besuche zaehlt [`TreeReuseDiag::retained_visits`] getrennt.
//
// ABNAHMEN (par.2, Pflicht vor jeder Arena; keine davon gelaufen):
//  1. Knopf aus BYTE-GLEICH: Lib-Suite gruen; Netz-Paritaets-Fixture und Golden
//     Probe unveraendert. Der Bestandsweg betritt keinen neuen Zweig:
//     `tree_reuse == false` -> `net_arena_choose_action` -> unveraenderter
//     `net_search_drafting_action`; im Gumbel-Rumpf sind `retained_root` und
//     `survivors_out` `None` (keine RNG-Ziehung mehr oder weniger, keine
//     Allokation: `Vec::new()` allokiert nicht).
//  2. Anker: `/mosaic-anchor-invariance`, Drift UND Konservierung (die Heuristik-
//     Bahn ist unberuehrt, die Pruefung ist trotzdem Pflicht je Wheel).
//  3. Determinismus: zwei Laeufe mit Knopf AN und gleichen Seeds byte-gleich
//     (gehaltener Baum lebt im Agenten der Partie, keine Prozess-Globale ausser
//     dem thread-lokalen Diagnosezaehler).
//  4. Gleichwertigkeit "an, kein Treffer": eine Suche ohne Treffer ist der
//     Bestandsweg; Test: Wurzelstatistik identisch zu `build_net_tree` bei
//     gleichem Seed.
//  5. Reuse-Invarianten (Unit-Tests zu schreiben): `extract_subtree` erhaelt
//     Besuche/Werte und Eltern-Kind-Konsistenz; `take_reuse_start` trifft den
//     Folgezustand nach (eigener Zug, Gegnerzug) und verwirft ihn, sobald eine
//     verdeckte Information anders aufgedeckt ist; nach einer Reuse-Suche gilt
//     Summe der neuen Wurzel-Besuche == `sims`.
//  6. Kostentor: s je Partie mit und ohne Knopf, 2 x 20 Paare; dazu Trefferquote
//     und Speicher aus `[tree_reuse]` im Partie-Log.

/// Zwischen zwei Entscheiden DERSELBEN Seite gehaltener Suchbaum (der ganze
/// Baum der letzten Suche, `nodes[0]` = deren Wurzel). Lebt im Arena-Agenten
/// einer Partie, nie prozessweit.
pub struct RetainedTree {
    nodes: Vec<Node>,
}

impl RetainedTree {
    /// Knotenzahl, fuer Diagnose und Speicherabschaetzung.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
}

/// Diagnose der Teilbaum-Wiederverwendung JE SPIELER einer Partie: Suchen mit
/// Knopf an, davon mit Treffer, Summe der uebernommenen Wurzelbesuche, Summe
/// der neuen Simulationen (Budget). Thread-lokal, Muster `MOON_ORDER_DIAG`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TreeReuseDiag {
    pub searches: u64,
    pub reused: u64,
    pub retained_visits: u64,
    pub new_sims: u64,
}

impl TreeReuseDiag {
    const ZERO: Self = Self { searches: 0, reused: 0, retained_visits: 0, new_sims: 0 };
}

thread_local! {
    static TREE_REUSE_DIAG: std::cell::Cell<[TreeReuseDiag; 2]> =
        const { std::cell::Cell::new([TreeReuseDiag::ZERO; 2]) };
}

/// Liest die Zaehler aus und setzt sie zurueck (Begruendung wie bei
/// [`take_moon_order_diag`]). Bei Knopf aus bleiben sie `ZERO`.
pub fn take_tree_reuse_diag() -> [TreeReuseDiag; 2] {
    TREE_REUSE_DIAG.with(|c| c.replace([TreeReuseDiag::ZERO; 2]))
}

/// DAgger-Lehrer (`self_play::teacher_drafting_label`): fuehrt `f` aus und
/// stellt danach die drei thread-lokalen Such-Diagnosezaehler
/// (`MOON_ORDER_DIAG`, `TREE_REUSE_DIAG`, `RT_LEAF_DIAG`) auf den Stand VOR `f`
/// zurueck. Die Zaehler landen am Partieende als Zeilen im Partie-Log
/// (`unified_game_loop`); eine zusaetzliche Suche, die nur ein Ziel liefert und
/// keinen Zug spielt, darf sie nicht bewegen, sonst unterschiede sich der
/// Zustand der Partie mit Lehrer von dem ohne.
pub(crate) fn with_search_diagnostics_isolated<T>(f: impl FnOnce() -> T) -> T {
    let moon = MOON_ORDER_DIAG.with(|c| c.get());
    let reuse = TREE_REUSE_DIAG.with(|c| c.get());
    let rt = RT_LEAF_DIAG.with(|c| c.get());
    let out = f();
    MOON_ORDER_DIAG.with(|c| c.set(moon));
    TREE_REUSE_DIAG.with(|c| c.set(reuse));
    RT_LEAF_DIAG.with(|c| c.set(rt));
    out
}

fn note_tree_reuse(player: usize, retained_visits: Option<u32>, new_sims: u32) {
    if player >= 2 {
        return;
    }
    TREE_REUSE_DIAG.with(|c| {
        let mut d = c.get();
        d[player].searches += 1;
        d[player].new_sims += u64::from(new_sims);
        if let Some(v) = retained_visits {
            d[player].reused += 1;
            d[player].retained_visits += u64::from(v);
        }
        c.set(d);
    });
}

/// Passt der Zustand `world` eines gehaltenen Knotens zum ECHTEN Zustand `real`,
/// gesehen vom Suchenden `viewer`?
///
/// `world` traegt die verdeckte Information der damaligen Determinisierung,
/// `real` die echte. Verglichen wird deshalb so: (a) die Struktur der
/// verdeckten Bestaende muss gleich sein (Stapellaenge, Multimenge der Platten,
/// Wissensbloecke, eigene Rueckgabe-Bloecke positionsgleich, Typ der obersten
/// Platte; dieselben Fabriken mit verdecktem Chip und dieselbe Multimenge
/// verdeckter Chips); (b) danach werden die verdeckten Felder der Welt in eine
/// Kopie des echten Zustands eingesetzt und der Rest per
/// `serialize::state_to_json_exact` verglichen. Wurde seit der Suche etwas
/// aufgedeckt, das in der Welt anders lag (gezogene Platte, aufgedeckter Chip),
/// unterscheidet sich der oeffentliche Teil und der Knoten faellt raus.
///
/// Der Vergleich ist bewusst KONSERVATIV: verdeckte Information, die hier nicht
/// eingesetzt wird (etwa gezogene, fuer den Suchenden verdeckte Platten des
/// Gegners), fuehrt zu "kein Treffer" und damit zur frischen Suche, nie zu einem
/// falschen Treffer. UNGEPRUEFT: ob `state_to_json_exact` jedes Feld traegt, das
/// die Suche liest (ein nicht serialisiertes Feld koennte einen falschen Treffer
/// zulassen; Gegenmittel ist Abnahme 5).
fn retained_world_matches(real: &GameState, world: &GameState, viewer: usize) -> bool {
    if real.factories.len() != world.factories.len()
        || real.dome_tile_pool.len() != world.dome_tile_pool.len()
        || real.dome_pool_known_blocks != world.dome_pool_known_blocks
    {
        return false;
    }
    let pool_ids = |s: &GameState| -> Vec<usize> {
        let mut v: Vec<usize> = s.dome_tile_pool.iter().map(|t| t.tile_id).collect();
        v.sort_unstable();
        v
    };
    if pool_ids(real) != pool_ids(world) {
        return false;
    }
    // Eigene Rueckgabe-Bloecke laesst die Determinisierung stehen
    // (`state::determinize_dome_pool`), also muessen sie positionsgleich sein.
    let mut start = real.dome_pool_unknown_prefix_len();
    for block in &real.dome_pool_known_blocks {
        let end = (start + block.len).min(real.dome_tile_pool.len());
        if block.returner == viewer && real.dome_tile_pool[start..end] != world.dome_tile_pool[start..end] {
            return false;
        }
        start = end;
    }
    let top_type = |s: &GameState| s.dome_tile_pool.first().map(|t| t.is_special_type());
    if top_type(real) != top_type(world) {
        return false;
    }
    let hidden_slots = |s: &GameState| -> Vec<usize> {
        s.factories
            .iter()
            .enumerate()
            .filter(|(_, f)| f.bonus_chip.is_some() && !f.bonus_chip_revealed)
            .map(|(i, _)| i)
            .collect()
    };
    let slots = hidden_slots(real);
    if slots != hidden_slots(world) {
        return false;
    }
    let hidden_chip_ids = |s: &GameState| -> Vec<usize> {
        let mut v: Vec<usize> = s.bonus_chip_pool.iter().map(|c| c.chip_id).collect();
        v.extend(slots.iter().filter_map(|&i| s.factories[i].bonus_chip.as_ref().map(|c| c.chip_id)));
        v.sort_unstable();
        v
    };
    if hidden_chip_ids(real) != hidden_chip_ids(world) {
        return false;
    }
    let mut grafted = real.clone();
    grafted.log.clear();
    grafted.dome_tile_pool = world.dome_tile_pool.clone();
    grafted.bonus_chip_pool = world.bonus_chip_pool.clone();
    for &i in &slots {
        grafted.factories[i].bonus_chip = world.factories[i].bonus_chip.clone();
    }
    crate::serialize::state_to_json_exact(&grafted, false) == crate::serialize::state_to_json_exact(world, false)
}

/// Schneidet den Teilbaum unter `new_root` heraus und nummeriert ihn neu
/// (Breitensuche, `new_root` wird Index 0 ohne Eltern und ohne Kantenaktion).
/// Besuche, Werte, Prioren und `untried` bleiben unveraendert.
fn extract_subtree(nodes: Vec<Node>, new_root: usize) -> Vec<Node> {
    let mut slots: Vec<Option<Node>> = nodes.into_iter().map(Some).collect();
    let mut order: Vec<usize> = vec![new_root];
    let mut i = 0;
    while i < order.len() {
        if let Some(n) = slots[order[i]].as_ref() {
            order.extend(n.children.iter().copied());
        }
        i += 1;
    }
    let mut new_id = vec![usize::MAX; slots.len()];
    for (k, &old) in order.iter().enumerate() {
        new_id[old] = k;
    }
    let mut out = Vec::with_capacity(order.len());
    for &old in &order {
        let mut n = slots[old].take().expect("extract_subtree: Knoten zweimal im Teilbaum (kein Baum?)");
        n.parent = if old == new_root { None } else { n.parent.map(|p| new_id[p]) };
        for c in n.children.iter_mut() {
            *c = new_id[*c];
        }
        out.push(n);
    }
    out[0].action = None;
    out
}

/// Startbaum fuer die naechste Suche aus einem gehaltenen Baum, oder `None`
/// (frisch). Kandidaten sind alle Knoten ausser der alten Wurzel, an denen der
/// Suchende (`real.current_player`) in derselben Runde im Drafting zieht, mit
/// mindestens einem Besuch, ohne Zufallsknoten-Rolle; unter mehreren Treffern
/// gewinnt der meistbesuchte (Gleichstand: kleinerer Index). Verwaiste Knoten
/// frueherer Reuse-Suchen (nicht gezogene alte Wurzelkinder) sind zulaessig:
/// ihre Statistik gehoert zu ihrem Zustand in derselben Welt.
fn take_reuse_start(tree: RetainedTree, real: &GameState) -> Option<Vec<Node>> {
    let nodes = tree.nodes;
    let viewer = real.current_player;
    let mut best: Option<usize> = None;
    for nid in 1..nodes.len() {
        let n = &nodes[nid];
        if n.visits == 0 || n.terminal || n.dice != DiceNodeKind::Decision {
            continue;
        }
        let s = &n.state;
        if s.phase != Phase::Drafting || s.current_player != viewer || s.round_number != real.round_number {
            continue;
        }
        if best.is_some_and(|b| nodes[b].visits >= n.visits) {
            continue;
        }
        if retained_world_matches(real, s, viewer) {
            best = Some(nid);
        }
    }
    best.map(|nid| extract_subtree(nodes, nid))
}

/// Finale Zugwahl einer Reuse-Suche: dieselbe Formel wie
/// [`gumbel_final_root_action`] (`ln(prior) + sigma(Q)`), aber ueber die
/// ausdruecklich uebergebenen Halving-Ueberlebenden statt ueber "Kinder mit
/// maximalen Besuchen" -- mit uebernommenen Besuchen sind das nicht mehr
/// dieselben Knoten.
fn gumbel_final_root_action_among(nodes: &[Node], survivors: &[usize]) -> Option<usize> {
    let max_n = survivors.iter().map(|&c| nodes[c].visits).max()?;
    survivors.iter().copied().filter(|&c| nodes[c].visits > 0).max_by(|&a, &b| {
        let score = |cid: usize| -> f64 {
            let prior = (nodes[cid].prior as f64).max(1e-9);
            let q = nodes[cid].value / nodes[cid].visits as f64;
            prior.ln() + gumbel_sigma(q, max_n)
        };
        score(a).partial_cmp(&score(b)).unwrap_or(std::cmp::Ordering::Equal)
    })
}

/// Arena-Einstieg MIT Teilbaum-Wiederverwendung (`PREREG_tree_reuse.md`
/// par.2). `retained` ist der vom Agenten gehaltene Baum dieser Seite; er wird
/// hier verbraucht und durch den neuen Baum ersetzt.
///
/// Faellt auf [`net_search_drafting_action`] zurueck (und verwirft den
/// gehaltenen Baum), wenn der Knopf aus ist oder ein Fall vorliegt, fuer den der
/// Entwurf nicht gebaut ist: PUCT-Pfad, ISMCTS mit k > 1, Klasse-W-
/// Zufallsknoten, Runde 5 NUR bei `tree_reuse_round5 == false` (par.5.4,
/// Default an = Runde 5 mit Reuse; der Code zwingt den Ausschluss nicht, siehe
/// par.2a Punkt 7) und der Runde-5-Loeser. Wurzelrauschen gibt es hier nicht
/// (Arena: `add_root_noise = false`).
pub fn net_search_drafting_action_reuse<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    rng: &mut R,
    search_config: &SearchConfig,
    retained: &mut Option<RetainedTree>,
) -> Option<Action> {
    let plain = !search_config.tree_reuse
        || !USE_GUMBEL_SEARCH
        || num_determinizations() > 1
        || search_config.dome_dice_side.is_some()
        || state.phase != Phase::Drafting
        // par.5.4 (ENTSCHIEDEN 2026-10-06): Runde 5 nur bei `tree_reuse_round5`
        // aus ausgeschlossen; Default an = Runde 5 wird mitgenommen.
        || (!search_config.tree_reuse_round5 && crate::round5::applies(state))
        || r5_solver_takes_over(state, search_config);
    if plain {
        *retained = None;
        return net_search_drafting_action(net, state, sims, c_puct, false, rng, search_config);
    }
    let start = retained.take().and_then(|tree| take_reuse_start(tree, state));
    let retained_visits = start.as_ref().map(|n| n[0].visits);
    let mut survivors: Vec<usize> = Vec::new();
    // Gleicher Rumpf wie `build_net_tree` -> `build_gumbel_tree_for` (Betrachter
    // `None`, `BATCH_ROOT_EXPANSION`), nur mit Startbaum und Ueberlebenden.
    let nodes = build_gumbel_tree_inner_for(
        net,
        None,
        state,
        sims,
        false,
        rng,
        None,
        BATCH_ROOT_EXPANSION,
        search_config,
        None,
        start,
        Some(&mut survivors),
    );
    note_tree_reuse(state.current_player, retained_visits, sims);
    let best: Option<usize> = if retained_visits.is_some() {
        gumbel_final_root_action_among(&nodes, &survivors).map(|baseline| {
            color_denial_probe(&nodes, baseline);
            apply_denial_tiebreak(&nodes, baseline)
        })
    } else {
        // Kein Treffer: Zugwahl exakt wie im Bestand.
        select_final_root_child(&nodes)
    };
    let best = best?;
    let action = nodes[best].action.clone();
    *retained = Some(RetainedTree { nodes });
    moon_order_post_search(net, None, state, action, c_puct, rng, search_config)
}

/// Task #88 (Hybrid-Suche, kausaler Kopf-Test): wie [`net_search_drafting_action`],
/// aber Priors/Moon-Order kommen von `net_policy`, Blattwert (Value+Points)
/// von `net_value` -- zwei UNTERSCHIEDLICHE Netze, um zu isolieren, ob die
/// Arena-Stärke eines Kandidaten aus dem Policy- oder dem Value-Kopf kommt
/// (siehe `make_node`-Kommentar für die Verdrahtung). `net_policy`/`net_value`
/// DÜRFEN dieselbe Referenz sein -- dann ist das Ergebnis BYTE-IDENTISCH zu
/// `net_search_drafting_action(net_policy, ...)` (Paritätstest siehe
/// Testmodul: `hybrid_search_with_equal_nets_matches_plain_search`). Nur für
/// die diagnostische Arena gedacht (`self_play::run_net_vs_net_arena_hybrid`),
/// KEIN Self-Play-/Trainingspfad.
pub fn net_search_drafting_action_hybrid<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: &Net,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Option<Action> {
    if state.phase != Phase::Drafting {
        return None;
    }
    if r5_solver_takes_over(state, search_config) {
        return r5_solver_action(state, search_config);
    }
    let k = num_determinizations();
    if k <= 1 {
        let nodes = build_net_tree(
            net_policy, Some(net_value), state, sims, c_puct, add_root_noise, rng, None, None, search_config,
        );
        let best = select_final_root_child(&nodes)?;
        // par.9: die Nachsuche nutzt dieselbe Kopf-/Blatt-Trennung wie die
        // Hauptsuche -- Moon-Prior aus `net_policy`, Blattwert aus
        // `net_value`. Bei gleichen Netzen ist das derselbe Codepfad wie
        // oben (Paritaets-Zusage dieser Funktion).
        return moon_order_post_search(
            net_policy,
            Some(net_value),
            state,
            nodes[best].action.clone(),
            c_puct,
            rng,
            search_config,
        );
    }
    let forest = build_determinized_forest(
        net_policy,
        Some(net_value),
        state,
        sims,
        c_puct,
        add_root_noise,
        k,
        rng,
        search_config,
    );
    let chosen = average_completed_q_policy(&forest)
        .into_iter()
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(a, _)| a);
    moon_order_post_search(net_policy, Some(net_value), state, chosen, c_puct, rng, search_config)
}

/// Wurzelkind-Statistik `(Action, Besuche, Q)` — für Self-Play-Policy-Targets.
pub fn net_root_child_stats<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Vec<(Action, u32, f64)> {
    if state.phase != Phase::Drafting {
        return Vec::new();
    }
    // Runde 5: siehe net_search_drafting_action. Einzelner Eintrag mit
    // Gewicht 1.0 (statt leer) macht `net_drafting_policy`s Zufalls-
    // Fallback (bei leerer Stats-Liste) nicht faelschlich fuer die
    // Aktionswahl zustaendig.
    if r5_solver_takes_over(state, search_config) {
        return r5_solver_action(state, search_config)
            .into_iter()
            .map(|a| (a, 1, 1.0))
            .collect();
    }
    // Bewusst NICHT auf NUM_DETERMINIZATIONS umgestellt -- diese Funktion
    // dient nur der günstigen Stufe-3-Rollout-Kandidaten-Vorauswahl
    // (`self_play::alphabeta_choose_action`s Shortlisting), nicht einer der
    // drei in Task #65 benannten Haupt-Sucheinstiege (Arena/Self-Play-Ziel/
    // Debug-UI) -- bleibt unverändert Einzelwelt.
    let nodes = build_net_tree(net, None, state, sims, c_puct, add_root_noise, rng, None, None, search_config);
    root_child_stats_from_nodes(&nodes)
}

/// Wie [`net_root_child_stats`], liefert ZUSÄTZLICH Gumbels completed-Q-
/// Policy-Ziel (`improved_policy` an der Wurzel, §4 des Gumbel-Plans) für
/// die Self-Play-Aufzeichnung — EIN Baum-Aufbau statt zwei getrennte
/// (`build_net_tree` ist die teure Suche, hier nicht doppelt bezahlt).
/// Rückgabe: (rohe Stats für Zugwahl/Shortlisting, unverändert), (Aktion,
/// completed-Q-Wahrscheinlichkeit) je Kandidat für den Trainings-Policy-
/// Vektor — deckt `children ∪ untried` ab, d.h. ALLE Wurzelaktionen, nicht
/// nur die tatsächlich durchsuchten (unbesuchte bekommen `v_mix` statt
/// Null-Besuch, siehe `completed_q_per_candidate`). Die tatsächlich
/// GESPIELTE Aktion bleibt weiterhin besuchsbasiert (Sequential-Halving-
/// Ergebnis) — nur das aufgezeichnete Trainingsziel ändert sich, siehe
/// `self_play::net_drafting_policy`.
///
/// DRITTES Rückgabeelement (v19-Vorbereitung, Root-Q-Logging für das
/// geplante Misch-Value-Target-Experiment λ·z+(1−λ)·q_root, Recherche Fund 1):
/// der Wurzel-Q-Wert der Suche selbst, aus Sicht des ziehenden Spielers
/// (`state.current_player`), auf DERSELBEN [0,1]-Gewinnwahrscheinlichkeits-
/// Skala wie `mcts_q`/`win_pct` überall sonst (`value_to_win_prob`,
/// `crate::mcts::normalize_score`) -- also NICHT die [-1,1]-tanh-Skala des
/// späteren `z`-Labels; Python remapt beim Cache-Bau ohnehin `*2-1` (siehe
/// `round_transition_value`-Konvention, `corpus_dataset.py::MosaicDataset`),
/// `root_q` folgt exakt demselben Muster. `None` nur, wenn keine Bewertung
/// zustande kam (kein Kandidat/leere Suche).
///
/// VIERTES Rückgabeelement (Task #35, Ranking-Loss-Vorlauf, siehe
/// STATUS.md "Ranking-Loss auf Geschwister-Q"/Research-Report Idee 7.1):
/// `(Action, completed-Q)` je Wurzelkandidat, EXAKT dieselbe Reihenfolge
/// UND Länge wie das zweite Rückgabeelement (`completed_q_policy`) --
/// beide werden aus demselben Baum/Wald mit derselben `children ∪ untried`-
/// Traversierung gebaut (`root_completed_q_raw`/`root_completed_q_policy`
/// bzw. `average_completed_q_raw`/`average_completed_q_policy`), lassen sich
/// also 1:1 per Index zippen -- kein Aktions-Matching auf Python-Seite
/// nötig. Perspektive/Skala IDENTISCH zu `root_q` (drittes Element):
/// [0,1]-Gewinnwahrscheinlichkeit aus Sicht des an der WURZEL ziehenden
/// Spielers (`state.current_player`) -- besuchte Kandidaten tragen ihr
/// eigenes `value/visits`, unbesuchte `v_mix` (siehe
/// `completed_q_per_candidate`), NICHT die Softmax-transformierte
/// `policy`-Wahrscheinlichkeit. Leerer Vektor, wenn `completed_q_policy`
/// leer ist (keine Suche / Fallback, siehe `self_play::net_drafting_policy`).
pub fn net_root_child_stats_and_policy<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    search_config: &SearchConfig,
) -> (Vec<(Action, u32, f64)>, Vec<(Action, f64)>, Option<f64>, Vec<(Action, f64)>) {
    // Duenner Wrapper (PREREG_targeted_branching.md par.7): derselbe Rumpf,
    // derselbe RNG-Verbrauch; der fuenfte Wert (Wurzel-Priors) wird verworfen.
    let (stats, policy, root_q, root_child_q, _root_prior) =
        net_root_child_stats_policy_and_prior(net, state, sims, c_puct, add_root_noise, rng, search_config);
    (stats, policy, root_q, root_child_q)
}

/// Wie [`net_root_child_stats_and_policy`], liefert ZUSAETZLICH als fuenftes
/// Element den PRIOR je Wurzelkandidat (PREREG_targeted_branching.md par.7:
/// der Ausflug zweigt nach `KL(completed-Q-Ziel || Prior)` ab). EXAKT dieselbe
/// Reihenfolge und Laenge wie das zweite Element (`completed_q_policy`) --
/// beide laufen ueber `children ∪ untried` der Wurzel (siehe
/// [`root_prior_raw`]). Der Prior ist genau der Wert, den `improved_policy`
/// fuer das Policy-Ziel verwendet: die maskierte Softmax der Netz-Logits ueber
/// die eindeutigen legalen Aktions-IDs (`build_untried_actions`), bei
/// Mondstein-Varianten auf die Varianten aufgeteilt (Summe je ID = Softmax
/// der ID). Im Gumbel-Pfad (`USE_GUMBEL_SEARCH`) wird an der Wurzel KEIN
/// Dirichlet-Rauschen auf die Priors gemischt (das Gumbel-Rauschen geht nur
/// in die Top-m-Auswahl, `build_gumbel_tree_inner_for`), der Prior ist also
/// roh. Keine zweite Netzauswertung: die Werte liegen im Baum ohnehin vor.
/// Leerer Vektor im Runde-5-Loeser-Zweig (dort gibt es keinen Netz-Prior)
/// und bei leerer Suche.
#[allow(clippy::type_complexity)]
pub fn net_root_child_stats_policy_and_prior<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    search_config: &SearchConfig,
) -> (Vec<(Action, u32, f64)>, Vec<(Action, f64)>, Option<f64>, Vec<(Action, f64)>, Vec<(Action, f64)>) {
    // Duenner Wrapper (Klasse S): derselbe Rumpf, derselbe RNG-Verbrauch; der
    // sechste Wert (Eigenwert-Statistik der Wurzel) wird verworfen. Die
    // oeffentliche Signatur bleibt damit fuer engine/examples und benches gleich.
    let (stats, policy, root_q, root_child_q, root_prior, _own) = net_root_child_stats_policy_prior_and_own(
        net, state, sims, c_puct, add_root_noise, rng, search_config,
    );
    (stats, policy, root_q, root_child_q, root_prior)
}

/// Eigenwert-Statistik der Wurzel fuer `own_q_gap` (Klasse S, FS3, Bauplan
/// 6.2 Punkt 4). `children`: `(Aktion, Besuche, Q_own)` je Wurzelkind in der
/// Reihenfolge von `root_child_stats_from_nodes`, `Q_own = own_value_sum /
/// visits` (unvermischter Siegwert aus Sicht des Wurzelspielers, 0 bei
/// unbesuchten). Viertes Element (Klasse S, Modus B, par.5c): mittlere
/// prognostizierte Gegnerpunkte des Teilbaums, `aggr_opp_pts_sum /
/// aggr_opp_pts_n` (Punkte, Gegner des Stoerers); `None` ausserhalb von Modus B
/// und ohne belegten Besuch. `n_min`: Regel [`AGGR_OWN_Q_GAP_N_MIN_RULE`].
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RootOwnStats {
    pub(crate) children: Vec<(Action, u32, f64, Option<f64>)>,
    pub(crate) n_min: u32,
}

/// Ergebnis der lexikografischen Stoerer-Wahl an der Wurzel (Klasse S,
/// Modus B, `PREREG_asymmetric_selfplay.md` par.5c, Reparatur par.5c2).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DisruptorPick {
    /// Der gewaehlte Zug: unter den Kandidaten der mit den wenigsten
    /// prognostizierten Gegnerpunkten.
    pub(crate) action: Action,
    /// Der Zug, den die Bestands-Zugwahl gespielt haette (Bezugszug).
    pub(crate) base_action: Action,
    /// Gegnerpunkte(Bezugszug) minus Gegnerpunkte(gewaehlt), in Punkten, `>= 0`.
    pub(crate) opp_drop_pts: f64,
    /// `action != base_action`.
    pub(crate) switched: bool,
}

impl RootOwnStats {
    /// `own_q_gap = max_c Q_own(c) - Q_own(chosen)`, das Maximum NUR ueber
    /// Wurzelkinder mit mindestens `n_min` (und mindestens einem) Besuch
    /// (FS3). `None`, wenn `chosen` kein besuchtes Wurzelkind ist (dann gibt es
    /// keinen Eigenwert) oder kein Kind die Schwelle erreicht. Ist `chosen`
    /// selbst unter der Schwelle, kann der Wert negativ werden -- er wird NICHT
    /// geklemmt, damit die Verteilung in S4 ehrlich bleibt.
    pub(crate) fn own_q_gap(&self, chosen: &Action) -> Option<f64> {
        let q_chosen = self.children.iter().find(|(a, v, _, _)| a == chosen && *v > 0)?.2;
        let best = self
            .children
            .iter()
            .filter(|(_, v, _, _)| *v > 0 && *v >= self.n_min)
            .map(|(_, _, q, _)| *q)
            .fold(f64::NEG_INFINITY, f64::max);
        best.is_finite().then(|| best - q_chosen)
    }

    /// Klasse S, Modus B (par.5c, repariert par.5c2): lexikografische Wahl des
    /// Stoerers RELATIV ZUM BEZUGSZUG `base` -- dem Zug, den die Bestands-Zugwahl
    /// gespielt haette. Ueberlebende = Wurzelkinder mit `visits > 0` und `visits
    /// >= n_min` (dieselbe Menge wie bei [`Self::own_q_gap`]). Kandidaten =
    /// Ueberlebende mit `Q_own(base) - eps <= Q_own <= Q_own(base)` UND belegtem
    /// Gegnerpunkte-Mittel: der Stoerer weicht nur NACH UNTEN ab, nie zu einem
    /// eigen-besseren Zug. Die erste Fassung mass gegen das maximale `Q_own` und
    /// spielte dadurch Q-gierig statt stoerend (S4b, par.5c1). Gewaehlt wird das
    /// kleinste Mittel (Gleichstand: der Bezugszug, dann hoeheres `Q_own`, dann mehr
    /// Besuche, dann der fruehere). Bei `eps = 0` ist die Wahl der Bezugszug, ausser
    /// ein Ueberlebender mit exakt gleichem Q hat weniger Gegnerpunkte. `None`, wenn
    /// `base` kein Ueberlebender ist oder kein Gegnerpunkte-Mittel hat; der Aufrufer
    /// faellt dann auf die Bestands-Zugwahl zurueck.
    pub(crate) fn disruptor_pick(&self, eps: f64, base: &Action) -> Option<DisruptorPick> {
        type Child = (Action, u32, f64, Option<f64>);
        let survivors: Vec<&Child> =
            self.children.iter().filter(|(_, v, _, _)| *v > 0 && *v >= self.n_min).collect();
        let base_child = survivors.iter().copied().find(|c| c.0 == *base)?;
        let base_opp = base_child.3?;
        let (lo, hi) = (base_child.2 - eps, base_child.2);
        let chosen = survivors
            .iter()
            .copied()
            .filter(|c| c.2 >= lo && c.2 <= hi && c.3.is_some())
            .reduce(|b, c| {
                let (bo, co) = (b.3.unwrap_or(f64::INFINITY), c.3.unwrap_or(f64::INFINITY));
                let better = co < bo
                    || (co == bo
                        && b.0 != *base
                        && (c.0 == *base || c.2 > b.2 || (c.2 == b.2 && c.1 > b.1)));
                if better { c } else { b }
            })?;
        let chosen_opp = chosen.3?;
        Some(DisruptorPick {
            action: chosen.0.clone(),
            base_action: base.clone(),
            opp_drop_pts: base_opp - chosen_opp,
            switched: chosen.0 != *base,
        })
    }
}

/// Liest [`RootOwnStats`] aus einem fertigen Baum (reines Auslesen).
fn root_own_stats(nodes: &[Node]) -> RootOwnStats {
    let children = nodes[0]
        .children
        .iter()
        .filter_map(|&cid| {
            let n = &nodes[cid];
            let q = if n.visits > 0 { n.own_value_sum / n.visits as f64 } else { 0.0 };
            let opp = (n.aggr_opp_pts_n > 0).then(|| n.aggr_opp_pts_sum / f64::from(n.aggr_opp_pts_n));
            n.action.clone().map(|a| (a, n.visits, q, opp))
        })
        .collect();
    RootOwnStats { children, n_min: nodes[0].halving_min_visits }
}

/// Wie [`net_root_child_stats_policy_and_prior`], liefert ZUSAETZLICH als
/// sechstes Element die Eigenwert-Statistik der Wurzel ([`RootOwnStats`]) --
/// NUR bei gesetztem Seiten-Blend (`search_config.aggr_player`, Klasse S) oder
/// bei `tau_tiebreak_q == `[`TAU_TIEBREAK_Q_SURVIVORS`] (par.5e1), und
/// nur aus einer EINZELWELT-Suche (Bestand `NUM_DETERMINIZATIONS = 1`); im
/// Runde-5-Loeser-Zweig und im Mehrwelten-Wald `None` (kein einzelner Baum,
/// dessen Halving-Stufe die Schwelle definiert). Keine zusaetzliche Rechnung
/// im Bestand.
#[allow(clippy::type_complexity)]
pub(crate) fn net_root_child_stats_policy_prior_and_own<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    search_config: &SearchConfig,
) -> (
    Vec<(Action, u32, f64)>,
    Vec<(Action, f64)>,
    Option<f64>,
    Vec<(Action, f64)>,
    Vec<(Action, f64)>,
    Option<RootOwnStats>,
) {
    let (out, root_win_p) =
        net_root_stats_with_win_p(net, state, sims, c_puct, add_root_noise, rng, search_config);
    LAST_ROOT_WIN_P.with(|c| c.set(root_win_p));
    out
}

thread_local! {
    /// Zweiter Wurzelwert der LETZTEN Suche ueber
    /// [`net_root_child_stats_policy_prior_and_own`] auf diesem Faden
    /// (`PREREG_entity_g2_window.md` par.7). Thread-lokal statt als weiteres
    /// Tupel-Element, weil der Wert sonst durch vier Rueckgabe-Tupel der
    /// Self-Play-Schicht gereicht werden muesste; die Leser
    /// (`self_play::NetSelfPlayAgent::decide`, `self_play::teacher_drafting_label`)
    /// nehmen ihn mit [`take_last_root_win_p`] DIREKT nach ihrer Suche ab und
    /// setzen ihn vorher zurueck. Gesetzt am ENDE der Funktion, also nach jeder
    /// darin geschachtelten Suche.
    static LAST_ROOT_WIN_P: std::cell::Cell<Option<f64>> = const { std::cell::Cell::new(None) };
}

/// Liest [`LAST_ROOT_WIN_P`] und setzt ihn zurueck.
pub(crate) fn take_last_root_win_p() -> Option<f64> {
    LAST_ROOT_WIN_P.with(|c| c.take())
}

/// Rumpf von [`net_root_child_stats_policy_prior_and_own`], zusaetzlich mit dem
/// zweiten Wurzelwert `root_win_p`: Besuchsmittel von [`Node::win_p_leaf`] an
/// der Wurzel (Einzelbaum `win_p_sum / visits`, Wald Summe/Summe wie `root_q`).
/// Im Runde-5-Loeser-Zweig gibt es keinen Baum; dort ist `root_win_p` =
/// `root_q` (die tanh-Margin-Skala des Loesers, benannte Grenze; in der
/// Linien-Spec spielt das Netz Runde 5, `r5_net_solver` 0).
#[allow(clippy::type_complexity)]
fn net_root_stats_with_win_p<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    search_config: &SearchConfig,
) -> (
    (
        Vec<(Action, u32, f64)>,
        Vec<(Action, f64)>,
        Option<f64>,
        Vec<(Action, f64)>,
        Vec<(Action, f64)>,
        Option<RootOwnStats>,
    ),
    Option<f64>,
) {
    if state.phase != Phase::Drafting {
        return ((Vec::new(), Vec::new(), None, Vec::new(), Vec::new(), None), None);
    }
    if r5_solver_takes_over(state, search_config) {
        // Zug und Wurzel-Q in EINEM Helfer (par.5a), Bestandspfad mit derselben
        // Aufruffolge wie bisher: erst der Zug, dann die Analyse (Kommentar
        // unten zur Begruendung des zweiten Laufs).
        let (chosen, root_q) = r5_solver_action_and_root_q(state, search_config);
        let stats: Vec<(Action, u32, f64)> = chosen.into_iter().map(|a| (a, 1, 1.0)).collect();
        let n = stats.len().max(1);
        let policy: Vec<(Action, f64)> = stats.iter().map(|(a, _, _)| (a.clone(), 1.0 / n as f64)).collect();
        // Runde 5 hat KEINEN MCTS-Baum (Alpha-Beta statt Netz-Suche, siehe
        // oben) -- der exakte Minimax-Wurzelwert kommt separat aus
        // `round5::choose_action_with_analysis`, die BEREITS (round5.rs,
        // nicht hier neu erfunden) exakt dieselbe tanh-Margin-Normierung auf
        // die [0,1]-Gewinnwahrscheinlichkeits-Skala anwendet wie das MCTS-
        // `root_q` unten (`((val/VALUE_SCALE).tanh()+1.0)/2.0`, siehe dortiger
        // Kommentar zu `mcts_q`). BEWUSST NICHT `choose_action`s eigene Suche
        // wiederverwendet: `choose_action` bricht bei Budget-/Zeit-
        // Überschreitung früh ab und lässt spätere Kandidaten UNBEWERTET,
        // während `choose_action_with_analysis` stattdessen auf einen
        // billigen `leaf_value`-Ersatzwert zurückfällt -- ein gemeinsamer Aufruf
        // könnte dadurch eine ANDERE Aktion als Sieger markieren. Die
        // tatsächlich GESPIELTE Aktion bleibt ausschließlich `choose_action`s
        // Ergebnis (oben, unverändert); die Zusatzanalyse dient NUR der
        // Root-Q-Metadatenerzeugung. Kosten: ein zusätzlicher, aber sehr
        // billiger Alpha-Beta-Lauf (NODE_BUDGET=200, keine Netz-Evals) --
        // anders als beim MCTS-Pfad unten NICHT wortwörtlich kostenlos, aber
        // neben der dominanten Netz-Suchkoste vernachlässigbar.
        // SEIT 2026-09-27 steht diese Extraktion in `r5_solver_action_and_root_q`
        // (oben aufgerufen); bei `r5_solver_iterative` entfaellt der zweite Lauf.
        // Task #35: Runde 5 hat -- anders als der Gumbel-Baumpfad unten --
        // KEIN echtes Geschwister-Set in `stats`/`policy` (by design nur die
        // EINE alphabeta-optimale Aktion, siehe oben), also auch kein echtes
        // Ranking-Loss-Paar. Trotzdem parallel befüllt (gleiches Kriterium
        // wie `root_q`: additiv, überall vorhanden, wo auch `root_q`
        // vorhanden ist) -- hier ein 1-elementiger Vektor mit demselben Wert
        // wie `root_q`, statt eines fehlenden Felds. Echte Geschwisterpaare
        // für das Training kommen ausschließlich aus Runden 1-4.
        let root_child_q: Vec<(Action, f64)> =
            stats.iter().map(|(a, _, _)| (a.clone(), root_q.unwrap_or(0.5))).collect();
        // PREREG_targeted_branching.md par.7: kein Netz-Prior im Loeser-Zweig.
        return ((stats, policy, root_q, root_child_q, Vec::new(), None), root_q);
    }
    let k = num_determinizations();
    if k <= 1 {
        let nodes =
            build_net_tree(net, None, state, sims, c_puct, add_root_noise, rng, None, None, search_config);
        let root_visits = nodes[0].visits.max(1) as f64;
        let root_q = Some(nodes[0].value / root_visits);
        let root_win_p = Some(nodes[0].win_p_sum / root_visits);
        // par.5e1: Modus 2 des tau-Stichentscheids braucht die Halving-
        // Ueberlebenden auch OHNE Seiten-Blend. Reines Auslesen; die Aufrufer
        // geben `own_q_gap` und die Stoerer-Wahl weiter nur bei gesetztem
        // `aggr_player` heraus (`self_play::net_drafting_policy_with_own_gap`).
        let own = (search_config.aggr_player.is_some()
            || search_config.tau_tiebreak_q == TAU_TIEBREAK_Q_SURVIVORS)
            .then(|| root_own_stats(&nodes));
        return (
            (
                root_child_stats_from_nodes(&nodes),
                root_completed_q_policy(&nodes),
                root_q,
                root_completed_q_raw(&nodes),
                root_prior_raw(&nodes),
                own,
            ),
            root_win_p,
        );
    }
    // ISMCTS-Mehrfach-Determinisierung: Stats über die Welten-SUMME der
    // Besuche (treibt Self-Plays besuchsbasierte Sampling-Auswahl
    // unverändert weiter, jetzt über den Wald statt einer Welt), Policy-
    // Ziel = über die Welten gemittelte completed-Q-Politik. `root_q`
    // folgt demselben Summen-Muster wie `aggregate_root_child_stats`
    // (Σvalue/Σvisits über die Welten, NICHT das arithmetische Mittel der
    // Pro-Welt-Quotienten).
    let forest =
        build_determinized_forest(net, None, state, sims, c_puct, add_root_noise, k, rng, search_config);
    let (visits_sum, value_sum) = forest.iter().fold((0.0f64, 0.0f64), |(vs, vals), nodes| {
        (vs + nodes[0].visits as f64, vals + nodes[0].value)
    });
    let root_q = if visits_sum > 0.0 { Some(value_sum / visits_sum) } else { None };
    let win_p_sum: f64 = forest.iter().map(|nodes| nodes[0].win_p_sum).sum();
    let root_win_p = if visits_sum > 0.0 { Some(win_p_sum / visits_sum) } else { None };
    (
        (
            aggregate_root_child_stats(&forest),
            average_completed_q_policy(&forest),
            root_q,
            average_completed_q_raw(&forest),
            average_root_prior(&forest),
            // Klasse S: im Wald kein `own_q_gap` (siehe Funktionskommentar).
            None,
        ),
        root_win_p,
    )
}

/// PREREG_targeted_branching.md par.7: Prior je Wurzelkandidat, GLEICHE
/// Traversierung und Reihenfolge wie [`root_completed_q_policy`] (erst
/// `children` mit ihrem `Node::prior`, dann `untried` mit dem dort
/// gespeicherten Prior) -- 1:1 per Index mit dem Policy-Ziel zippbar. Reines
/// Auslesen, kein Netz-/RNG-Zugriff.
fn root_prior_raw(nodes: &[Node]) -> Vec<(Action, f64)> {
    // Klasse W (par.3b): die Sammelkante traegt hier die Einzelpriors der
    // ersetzten Plattenaktionen, gleiche Aufteilung wie das Policy-Ziel.
    let members = nodes[0].dice_members.as_deref();
    let mut out: Vec<(Action, f64)> =
        Vec::with_capacity(nodes[0].children.len() + nodes[0].untried.len());
    for &cid in &nodes[0].children {
        if let Some(a) = nodes[cid].action.as_ref() {
            push_dice_split(&mut out, members, a, nodes[cid].prior as f64, DiceSplit::OwnPrior);
        }
    }
    for (act, prior) in &nodes[0].untried {
        push_dice_split(&mut out, members, act, *prior as f64, DiceSplit::OwnPrior);
    }
    out
}

/// Wie [`average_completed_q_raw`], aber fuer [`root_prior_raw`]:
/// arithmetisches Mittel je Aktion ueber den Determinisierungs-Wald,
/// Schluessel und Reihenfolge der ersten Welt. Keine Renormierung hier (der
/// Verbraucher normiert je Aktions-ID, siehe `self_play::policy_kl_by_id`).
fn average_root_prior(forest: &[Vec<Node>]) -> Vec<(Action, f64)> {
    let per_world: Vec<Vec<(Action, f64)>> = forest.iter().map(|nodes| root_prior_raw(nodes)).collect();
    let Some(reference) = per_world.first() else { return Vec::new() };
    let mut out: Vec<(Action, f64)> = Vec::with_capacity(reference.len());
    for (act, _) in reference {
        let mut sum = 0.0f64;
        let mut count = 0usize;
        for world in &per_world {
            if let Some(&(_, p)) = world.iter().find(|(a, _)| a == act) {
                sum += p;
                count += 1;
            }
        }
        out.push((act.clone(), if count > 0 { sum / count as f64 } else { 0.0 }));
    }
    out
}

/// Zippt `improved_policy(nodes, 0)` (reine Zahlen, Reihenfolge
/// `children ∪ untried`, siehe `completed_q_per_candidate`) mit den
/// zugehörigen Aktionen der Wurzel — extrahiert aus
/// [`net_root_child_stats_and_policy`] für einen Unit-Test ohne echtes
/// Netz/Suche (siehe Testmodul, hand-gebauter `Node`-Vektor).
fn root_completed_q_policy(nodes: &[Node]) -> Vec<(Action, f64)> {
    let improved = improved_policy(nodes, 0);
    // Klasse W (par.3b Punkt 4): die Masse der Sammelkante "Platte legen" geht
    // NACH DEM PRIOR auf die einzelnen Plattenaktions-IDs (Anteil = Prior der
    // ID / Summe der Plattenpriors); die Teile summieren zur Masse der Kante.
    let members = nodes[0].dice_members.as_deref();
    let mut policy: Vec<(Action, f64)> = Vec::with_capacity(improved.len());
    for (i, &cid) in nodes[0].children.iter().enumerate() {
        if let Some(a) = nodes[cid].action.as_ref() {
            push_dice_split(&mut policy, members, a, improved[i], DiceSplit::ByPrior);
        }
    }
    let n_children = nodes[0].children.len();
    for (i, (act, _prior)) in nodes[0].untried.iter().enumerate() {
        push_dice_split(&mut policy, members, act, improved[n_children + i], DiceSplit::ByPrior);
    }
    policy
}

/// Task #35 (Ranking-Loss-Vorlauf, siehe STATUS.md): wie
/// [`root_completed_q_policy`], aber die ROHEN (nicht softmax-
/// transformierten) completed-Q-Werte je Wurzelkandidat --
/// `completed_q_per_candidate(nodes, 0)`s zweite Komponente, dieselbe
/// Groesse, die `improved_policy` intern fuer den Gumbel-Sigma-Score
/// verwendet (besuchtes Kind: eigenes `value/visits`; unbesucht: `v_mix`,
/// siehe dortige Kommentare), hier nur OHNE die anschliessende Softmax.
/// GLEICHE Traversierung/Reihenfolge wie `root_completed_q_policy`
/// (`children` zuerst, dann `untried`, exakt `completed_q_per_candidate`s
/// Reihenfolge) -- beide Funktionen laufen ueber denselben `nodes[0]`, die
/// Ergebnisse lassen sich daher 1:1 per Index zippen (`self_play.rs` baut
/// daraus das gleichnamige additive `root_child_q`-JSON-Feld, parallel zu
/// `policy`). Bewusst NICHT durch Wiederverwendung von `improved_policy`
/// implementiert -- die wuerde den rohen Wert VOR der Softmax gar nicht mehr
/// preisgeben.
fn root_completed_q_raw(nodes: &[Node]) -> Vec<(Action, f64)> {
    let cq = completed_q_per_candidate(nodes, 0);
    // Klasse W (par.3b Punkt 4): jede ersetzte Plattenaktion traegt das
    // completed-Q der Sammelkante (ein Wert, keine Masse), damit `root_child_q`
    // 1:1 zum aufgeteilten Policy-Ziel zippbar bleibt.
    let members = nodes[0].dice_members.as_deref();
    let mut out: Vec<(Action, f64)> = Vec::with_capacity(cq.len());
    for (i, &cid) in nodes[0].children.iter().enumerate() {
        if let Some(a) = nodes[cid].action.as_ref() {
            push_dice_split(&mut out, members, a, cq[i].1, DiceSplit::Copy);
        }
    }
    let n_children = nodes[0].children.len();
    for (i, (act, _prior)) in nodes[0].untried.iter().enumerate() {
        push_dice_split(&mut out, members, act, cq[n_children + i].1, DiceSplit::Copy);
    }
    out
}

/// Task #35: wie [`average_completed_q_policy`], aber fuer die ROHEN
/// completed-Q-Werte (`root_completed_q_raw` je Welt statt
/// `root_completed_q_policy`) -- arithmetisches Mittel ueber den
/// Determinisierungs-Wald, Aktions-Schluessel wie dort. KEINE Renormierung
/// am Ende: anders als die Softmax-Politik sind rohe Q-Werte keine
/// Wahrscheinlichkeiten, muessen nicht zu 1 summieren.
fn average_completed_q_raw(forest: &[Vec<Node>]) -> Vec<(Action, f64)> {
    let per_world: Vec<Vec<(Action, f64)>> =
        forest.iter().map(|nodes| root_completed_q_raw(nodes)).collect();
    let Some(reference) = per_world.first() else { return Vec::new() };
    let mut out: Vec<(Action, f64)> = Vec::with_capacity(reference.len());
    for (act, _) in reference {
        let mut sum = 0.0f64;
        let mut count = 0usize;
        for world in &per_world {
            if let Some(&(_, q)) = world.iter().find(|(a, _)| a == act) {
                sum += q;
                count += 1;
            }
        }
        out.push((act.clone(), if count > 0 { sum / count as f64 } else { 0.0 }));
    }
    out
}

/// Wie [`net_search_drafting_action`], liefert zusätzlich ein debug.html-kompatibles
/// Analyse-Dict je Wurzelkind: rohen Netz-Prior (`net_prob`/`net_prob_norm`, VOR jeder
/// Suche — das eigentliche Policy-Head-Signal) zusammen mit den PUCT-Such-Stats
/// (`mcts_visits`/`mcts_share`/`mcts_q`). Für den Server (Mensch-vs-Netz) und Debug-UI;
/// `add_root_noise` hier i.d.R. `false` (Dirichlet-Noise ist nur ein Self-Play-Kniff).
/// Mit `log = Some(..)` wird zusätzlich ein Sim-für-Sim-Trace protokolliert
/// (für den Server-Debug-Log-Button, analog zur Heuristik). `collect_trace`
/// (Task #95, Anforderung 1-3): NUR wenn `true`, werden zusätzlich der
/// ROOT-Value-Breakdown (`value_debug`-Feld) und der granulare Gumbel-Trace
/// (`gumbel_trace`-Feld) im Analyse-Dict befüllt -- kostet EINEN zusätzlichen
/// Netz-Forward-Pass (`compute_root_value_debug`) plus ein paar zusätzliche
/// `Vec`-Pushes während des Baumaufbaus, sonst KEINE Änderung an Auswahl/
/// Backprop/RNG-Verbrauch (Paritätstest siehe Testmodul). Alle
/// Produktions-Aufrufstellen (`ai_step_net_json`/`ai_drafting_net_step`)
/// übergeben `false` -- nur `ai_debug_net_json` (reiner Analyse-Endpunkt,
/// kein Zug wird angewendet) übergibt `true`.
/// Wie [`net_search_with_tree`], aber mit UEBERGEBENER Suchkonfiguration statt
/// `SearchConfig::from_env()`.
///
/// Angelegt 2026-09-13 fuer die Schwierigkeitsleiter
/// (`PREREG_difficulty_levels.md` par.12c Schritt 2, Weg A): eine Stufe ist
/// eine Spec-DATEI, und der GUI-Zugpfad muss sie lesen koennen, ohne dass
/// jemand prozessweite Umgebungsvariablen setzt. `py.rs` haelt die aktive
/// Konfiguration als Feld der Partie und reicht sie hier herein.
///
/// ADDITIV: [`net_search_with_tree`] bleibt und delegiert mit `from_env()`,
/// ist also bit-identisch zu vorher.
#[allow(clippy::too_many_arguments)]
pub fn net_search_with_tree_with_config<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    log: Option<&mut Vec<String>>,
    collect_trace: bool,
    search_config: SearchConfig,
) -> (Option<Action>, Value) {
    net_search_with_tree_inner(net, state, sims, c_puct, add_root_noise, rng, log, collect_trace, search_config)
}

pub fn net_search_with_tree<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    log: Option<&mut Vec<String>>,
    collect_trace: bool,
) -> (Option<Action>, Value) {
    // s. Doku der `_with_config`-Schwester oben: hier bleibt der Bestandsweg
    // ueber die Umgebung, damit jeder heutige Aufrufer bit-identisch bleibt.
    let cfg = SearchConfig::from_env();
    net_search_with_tree_inner(net, state, sims, c_puct, add_root_noise, rng, log, collect_trace, cfg)
}

#[allow(clippy::too_many_arguments)]
fn net_search_with_tree_inner<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    mut log: Option<&mut Vec<String>>,
    collect_trace: bool,
    search_config: SearchConfig,
) -> (Option<Action>, Value) {
    if state.phase != Phase::Drafting {
        return (None, Value::Null);
    }
    if r5_solver_takes_over(state, &search_config) {
        // par.5a: Bauform und Budget der Seite. Mit Default-Feldern derselbe
        // Rechenweg wie `round5::choose_action_with_analysis`.
        return crate::round5::choose_action_with_analysis_for_side(
            state,
            search_config.r5_solver_iterative,
            search_config.r5_solver_node_budget,
        );
    }
    // Debug-UI-/Mensch-vs-Netz-Einstieg (py.rs, kein Arena-/Self-Play-Pfad).
    //
    // Die Suchkonfiguration kommt seit 2026-09-13 als PARAMETER herein statt
    // hier aus der Umgebung gelesen zu werden (PREREG_difficulty_levels.md
    // par.12c Schritt 2). Der Bestands-Einstieg `net_search_with_tree` reicht
    // weiter `SearchConfig::from_env()` durch -- fuer ihn aendert sich nichts.
    // Neu ist nur, dass `py.rs` die Konfiguration der PARTIE hereingeben kann,
    // damit eine Schwierigkeitsstufe als Spec-Datei reisen kann (par.4.2) und
    // nicht als prozessweiter Env-Schalter, den `from_env` fuer die
    // Heuristik-Variante ausdruecklich ablehnt. Der frueher hier vermerkte
    // Vorbehalt ("AUSSERHALB des Wave-1-Scopes von
    // PREREG_agent_encapsulation.md, keine Pro-Seite-Spec vorgesehen") ist
    // damit eingeloest: dieser Pfad hat jetzt seine Pro-Partie-Spec.
    let k = num_determinizations();
    if k <= 1 {
        let mut trace = if collect_trace { Some(GumbelTrace::default()) } else { None };
        let nodes = build_net_tree(
            net, None, state, sims, c_puct, add_root_noise, rng, log, trace.as_mut(), &search_config,
        );
        let (action, analysis) = net_search_with_tree_from_nodes(state, sims, &nodes, trace.as_ref());
        // `PREREG_moon_stack_order.md` par.9: Early-Out bei jedem anderen
        // Wert als 2, also bitidentisch fuer GUI und Debug-Endpunkt im
        // Bestand. BEWUSSTE Einschraenkung bei 2: `analysis` beschreibt das
        // KANDIDATENFELD der ersten Suche, und dort steht die Reihenfolge
        // nicht mehr zur Wahl (kein Fan-out). Die Debug-Ansicht zeigt fuer
        // den gewaehlten Zug deshalb die kanonische Reihenfolge, waehrend
        // die zurueckgegebene AKTION die nachgesuchte traegt.
        let action =
            moon_order_post_search(net, None, state, action, c_puct, rng, &search_config);
        return (action, analysis);
    }
    // ISMCTS-Mehrfach-Determinisierung: kein granularer Sim-für-Sim-Trace je
    // Welt (würde N verschachtelte "=== Sim x/y ==="-Folgen ergeben, kaum
    // lesbar) -- ein einzelner Hinweis genügt, gleiches Muster wie
    // `build_net_tree`s Gumbel-Dispatch-Log. Strukturierter Gumbel-Trace
    // (`collect_trace`) ist im Mehrwelten-Pfad NICHT unterstützt (aktuell
    // ohnehin nur ueber `MOSAIC_NUM_DETERMINIZATIONS>1` erreichbar, Default
    // weiterhin `k=1`, siehe `num_determinizations`-Doku).
    if let Some(l) = log.as_deref_mut() {
        l.push(format!("  ISMCTS: {k} Determinisierungen (kein granularer Sim-Trace je Welt)"));
    }
    let forest =
        build_determinized_forest(net, None, state, sims, c_puct, add_root_noise, k, rng, &search_config);
    let (action, analysis) = net_search_with_tree_from_forest(state, sims, &forest);
    let action = moon_order_post_search(net, None, state, action, c_puct, rng, &search_config);
    (action, analysis)
}

/// `net_search_with_tree`s Debug-Analyse-Dict aus einem EINZELNEN Baum
/// (`NUM_DETERMINIZATIONS <= 1`-Pfad, unverändert gegenüber vor Task #65).
/// `trace` (Task #95): nur `Some`, wenn `collect_trace=true` angefordert --
/// befüllt zusätzlich `value_debug`/`gumbel_trace`/`value`/`win_pct`.
fn net_search_with_tree_from_nodes(
    state: &GameState,
    sims: u32,
    nodes: &[Node],
    trace: Option<&GumbelTrace>,
) -> (Option<Action>, Value) {
    let best = select_final_root_child(nodes);
    let total_visits: u32 = nodes[0].children.iter().map(|&c| nodes[c].visits).sum();
    let prior_sum: f64 = nodes[0]
        .children
        .iter()
        .map(|&c| nodes[c].prior as f64)
        .sum::<f64>()
        .max(1e-8);

    let mut child_ids = nodes[0].children.clone();
    child_ids.sort_by(|a, b| nodes[*b].visits.cmp(&nodes[*a].visits));

    let mut chosen_id: Option<usize> = None;
    let moves: Vec<Value> = child_ids
        .iter()
        .enumerate()
        .map(|(i, &cid)| {
            let node = &nodes[cid];
            let q = if node.visits > 0 { node.value / node.visits as f64 } else { 0.0 };
            let (typ, desc, cat, _mv) = match &node.action {
                Some(a) => label_search_move(&SearchMove::Draft(a.clone()), Some(state)),
                None => ("?", "?".to_string(), "pass", Value::Null),
            };
            // Task #89: `action_to_env_dict`-Schema (self_play.rs) -- NICHT
            // dasselbe wie `label_search_move`s `serialize::action_to_dict`
            // (unterschiedliche Feldnamen, z.B. `display_index` vs. `tile_id`)!
            // Nur `action_to_env_dict` passt zu `neural_net.py::action_to_id`
            // und damit zur festen NUM_ACTIONS-Indizierung eines Kandidaten-
            // Netzes (Oracle-Metriken, tools/oracle_metrics.py). Rein additiv,
            // bisherige Konsumenten (Debug-UI) ignorieren das neue Feld.
            let env_action = node.action.as_ref().map(|a| action_to_env_dict(state, a));
            let is_chosen = best == Some(cid);
            if is_chosen {
                chosen_id = Some(i);
            }
            // Task #97 (Lehrer-Modus-Feedback): `ChooseDomeSlot`/`ChooseDrawStackSlot`
            // tragen selbst KEINE Rotation (Platzhalter 0, siehe moves.rs) -- die
            // Rotationswahl ist ein separater `ChooseDomeRotation`-Zug, der als
            // KIND dieses Wurzelkandidaten im Suchbaum steht (game.rs::drafting_actions
            // liefert nach `ChooseDomeSlot`/`ChooseDrawStackSlot` via `pending_dome_choice`
            // ausschließlich `ChooseDomeRotation`-Kandidaten). Rein lesender Zugriff auf
            // bereits vorhandene Baumdaten (`node.children`) -- KEIN Effekt auf Suche/
            // Selektion/Backprop/RNG (nur diese Debug-JSON-Zusammenstellung betroffen).
            let best_rotation = node
                .children
                .iter()
                .filter_map(|&gc| match &nodes[gc].action {
                    Some(Action::ChooseDomeRotation(rot)) => Some((&nodes[gc], *rot)),
                    _ => None,
                })
                .max_by_key(|(gnode, _)| gnode.visits)
                .map(|(gnode, rot)| {
                    let gq = if gnode.visits > 0 { gnode.value / gnode.visits as f64 } else { 0.0 };
                    json!({ "rotation": rot, "visits": gnode.visits, "q": gq, "win_pct": gq * 100.0 })
                });
            json!({
                "action_id": i,
                "type": typ,
                "description": desc,
                "category": cat,
                "action": env_action,
                "net_prob": node.prior,
                "net_prob_norm": node.prior as f64 / prior_sum,
                "mcts_visits": node.visits,
                "mcts_share": if total_visits > 0 { node.visits as f64 / total_visits as f64 } else { 0.0 },
                "mcts_q": q,
                "mcts_win_pct": q * 100.0,
                // Task #95 (Anforderung 1): Netz-Blattwert DIESES Kindzustands,
                // aus Sicht des Spielers, der den Zug gemacht hat (dieselbe
                // Perspektive wie `mcts_q`/`node.value` -- siehe `node_own_value`-
                // Kommentar) -- bereits bei Expansion berechnet (`make_node`),
                // hier nur ausgelesen. Zeigt die Netz-ERSTEINSCHÄTZUNG dieses
                // Zugs, VOR jeder weiteren Suchvertiefung -- Divergenz zu
                // `mcts_q` zeigt, wo die Suche vom Netz abweicht.
                "net_leaf_value": node.leaf_value[node.player_who_acted],
                // PREREG_points_head_plates.md (Stufe 2): rohe Netz-Kopf-
                // Ausgaben AM KINDZUSTAND `node` (dieselbe Ego-Perspektive
                // wie `net_leaf_value` oben) -- `points_forecast`/
                // `opp_points_forecast` waren bereits als `Node`-Felder da
                // (Denial-Tiebreak, Task E3), `raw_value` ist additiv NEU
                // (siehe `Node::raw_value`-Kommentar). Reiner Lesezugriff,
                // kein Zusatz-Netz-Aufruf, `None` bei Netzen ohne den
                // jeweiligen Kopf.
                "net_raw_value": node.raw_value,
                "net_points_forecast": node.points_forecast,
                "net_opp_points_forecast": node.opp_points_forecast,
                "max_depth": subtree_depth(nodes, cid),
                "chosen": is_chosen,
                // Task #97: besuchsstärkste Rotationswahl (Kind-Knoten) für
                // choose_dome_slot/choose_draw_stack_slot -- `null`, falls die Suche
                // diesen Kandidaten nie bis zur Rotationsstufe vertieft hat (kleines
                // Sim-Budget) oder der Kandidat kein Kuppelzug ist.
                "best_rotation": best_rotation,
            })
        })
        .collect();

    let root_visits = nodes[0].visits.max(1) as f64;
    let root_q = nodes[0].value / root_visits;

    // Task #95 (Anforderung 1): Root-Value-Anzeige -- `value`/`win_pct` sind
    // bestehende, vom Frontend (`debug.html`) bereits konsumierte Top-Level-
    // Felder (bisher IMMER `Null` im Netz-Pfad, siehe Git-Historie); mit
    // `value_debug` befüllt (nur wenn `collect_trace=true`) zeigen sie jetzt
    // den tatsächlichen Netz-Rohwert/die Ego-Win-Wahrscheinlichkeit der
    // Wurzel. `gumbel_trace` (Anforderung 2) bleibt `Null`, wenn kein Trace
    // angefordert wurde ODER die Suche nicht im Gumbel-Modus lief (PUCT-
    // Legacy-Pfad sammelt keinen Trace, siehe `build_net_tree`-Kommentar).
    let (value_field, win_pct_field, value_debug_field) = match trace.and_then(|t| t.root_value.as_ref()) {
        Some(vd) => (json!(vd.raw_value), json!(vd.win_prob * 100.0), vd.to_json()),
        None => (Value::Null, Value::Null, Value::Null),
    };
    let gumbel_trace_field = match trace {
        Some(t) if !t.top_m.is_empty() || !t.finalists.is_empty() => t.to_json(),
        _ => Value::Null,
    };

    let analysis = json!({
        "current_player": nodes[0].player_who_acted,
        "ai_player": state.current_player,
        "value": value_field,
        "win_pct": win_pct_field,
        "value_debug": value_debug_field,
        "gumbel_trace": gumbel_trace_field,
        "has_net": true,
        "simulations": sims,
        // Gesamtzahl legaler Züge (unabhängig vom Widening) vs. tatsächlich
        // durchsuchte Wurzelkinder — Server-Debug-UI zeigt "considered/total".
        "num_actions": nodes[0].n_actions,
        "num_actions_considered": nodes[0].children.len(),
        "max_depth": subtree_depth(nodes, 0),
        "ai_action": chosen_id,
        "moves": moves,
        "tree": json!({
            "visits": nodes[0].visits,
            "win_pct": root_q * 100.0,
            "depth": subtree_depth(nodes, 0),
            "n_children": nodes[0].children.len(),
        }),
    });

    let chosen = best.and_then(|cid| nodes[cid].action.clone());
    (chosen, analysis)
}

/// `net_search_with_tree`s Debug-Analyse-Dict aus dem Determinisierungs-Wald
/// (`NUM_DETERMINIZATIONS > 1`). Baut dieselben Felder wie
/// `net_search_with_tree_from_nodes`, aber aus den über die Welten
/// AGGREGIERTEN Größen (`aggregate_root_child_stats`/
/// `average_completed_q_policy`, siehe dortige Kommentare) statt einem
/// Einzelbaum -- "gewählter Zug" folgt derselben Regel wie
/// `net_search_drafting_action` (argmax gemittelte completed-Q-Politik).
/// Strukturelle Felder ohne sinnvolles Mehrwelten-Äquivalent (rohe
/// Netz-Priors VOR jeder Suche, `n_actions`) kommen repräsentativ aus der
/// ERSTEN Welt -- laut Befund im `NUM_DETERMINIZATIONS`-Kommentar sind
/// Wurzel-Kandidaten UND deren Priors (maskierte Features) weltunabhängig,
/// eine einzelne Welt ist hier also keine Näherung, sondern exakt.
fn net_search_with_tree_from_forest(state: &GameState, sims: u32, forest: &[Vec<Node>]) -> (Option<Action>, Value) {
    let stats = aggregate_root_child_stats(forest); // (Action, Σ Besuche, Q)
    let policy = average_completed_q_policy(forest); // (Action, gemittelte completed-Q-Wahrscheinlichkeit)
    let chosen: Option<Action> = policy
        .iter()
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(a, _)| a.clone());

    let total_visits: u32 = stats.iter().map(|(_, v, _)| *v).sum();
    let nodes0: &[Node] = &forest[0];
    let prior_sum: f64 = nodes0[0].children.iter().map(|&c| nodes0[c].prior as f64).sum::<f64>()
        + nodes0[0].untried.iter().map(|(_, p)| *p as f64).sum::<f64>();
    let prior_sum = prior_sum.max(1e-8);
    let prior_of = |a: &Action| -> f32 {
        nodes0[0]
            .children
            .iter()
            .find(|&&c| nodes0[c].action.as_ref() == Some(a))
            .map(|&c| nodes0[c].prior)
            .or_else(|| nodes0[0].untried.iter().find(|(act, _)| act == a).map(|(_, p)| *p))
            .unwrap_or(0.0)
    };
    // Task #95: `net_leaf_value` repräsentativ aus der ERSTEN Welt (siehe
    // Modul-Kommentar oben zu `prior_of`) -- `None`, wenn die Aktion in Welt 0
    // nie zu einem Kind wurde (kleineres Pro-Welt-Sims-Budget, siehe
    // `aggregate_root_child_stats`-Kommentar).
    let leaf_value_of = |a: &Action| -> Option<f64> {
        nodes0[0]
            .children
            .iter()
            .find(|&&c| nodes0[c].action.as_ref() == Some(a))
            .map(|&c| nodes0[c].leaf_value[nodes0[c].player_who_acted])
    };
    // PREREG_points_head_plates.md (Stufe 2): wie `leaf_value_of` -- rohe
    // Netz-Kopf-Ausgaben repräsentativ aus Welt 0, nur zur Schema-Parität mit
    // `net_search_with_tree_from_nodes` ergänzt (siehe `best_rotation_of`-
    // Kommentar, derselbe praktisch-unerreicht-Vorbehalt).
    let raw_value_of = |a: &Action| -> Option<f32> {
        nodes0[0]
            .children
            .iter()
            .find(|&&c| nodes0[c].action.as_ref() == Some(a))
            .and_then(|&c| nodes0[c].raw_value)
    };
    let points_forecast_of = |a: &Action| -> Option<f32> {
        nodes0[0]
            .children
            .iter()
            .find(|&&c| nodes0[c].action.as_ref() == Some(a))
            .and_then(|&c| nodes0[c].points_forecast)
    };
    let opp_points_forecast_of = |a: &Action| -> Option<f32> {
        nodes0[0]
            .children
            .iter()
            .find(|&&c| nodes0[c].action.as_ref() == Some(a))
            .and_then(|&c| nodes0[c].opp_points_forecast)
    };
    // Task #97: wie `leaf_value_of` -- repräsentativ aus Welt 0, besuchsstärkste
    // `ChooseDomeRotation`-KIND unter dem Wurzelkandidaten `a` (siehe ausführlicher
    // Kommentar in `net_search_with_tree_from_nodes`). `None`, wenn `a` in Welt 0
    // nie zu einem Kind wurde ODER dieses Kind nie bis zur Rotationsstufe vertieft
    // wurde. Aktuell praktisch unerreicht (NUM_DETERMINIZATIONS == 1 -> dieser
    // Forest-Pfad wird vom Debug-Endpunkt nicht durchlaufen), nur zur Schema-Parität
    // mit `net_search_with_tree_from_nodes` ergänzt (siehe Modul-Kommentar oben).
    let best_rotation_of = |a: &Action| -> Value {
        nodes0[0]
            .children
            .iter()
            .find(|&&c| nodes0[c].action.as_ref() == Some(a))
            .and_then(|&c| {
                nodes0[c]
                    .children
                    .iter()
                    .filter_map(|&gc| match &nodes0[gc].action {
                        Some(Action::ChooseDomeRotation(rot)) => Some((&nodes0[gc], *rot)),
                        _ => None,
                    })
                    .max_by_key(|(gnode, _)| gnode.visits)
                    .map(|(gnode, rot)| {
                        let gq = if gnode.visits > 0 { gnode.value / gnode.visits as f64 } else { 0.0 };
                        json!({ "rotation": rot, "visits": gnode.visits, "q": gq, "win_pct": gq * 100.0 })
                    })
            })
            .unwrap_or(Value::Null)
    };

    let mut ordered = stats.clone();
    ordered.sort_by(|a, b| b.1.cmp(&a.1));

    let mut chosen_id: Option<usize> = None;
    let moves: Vec<Value> = ordered
        .iter()
        .enumerate()
        .map(|(i, (act, visits, q))| {
            let (typ, desc, cat, _mv) = label_search_move(&SearchMove::Draft(act.clone()), Some(state));
            let is_chosen = chosen.as_ref() == Some(act);
            if is_chosen {
                chosen_id = Some(i);
            }
            let prior = prior_of(act);
            json!({
                "action_id": i,
                "type": typ,
                "description": desc,
                "category": cat,
                "net_prob": prior,
                "net_prob_norm": prior as f64 / prior_sum,
                "mcts_visits": *visits,
                "mcts_share": if total_visits > 0 { *visits as f64 / total_visits as f64 } else { 0.0 },
                "mcts_q": *q,
                "mcts_win_pct": *q * 100.0,
                "net_leaf_value": leaf_value_of(act),
                "net_raw_value": raw_value_of(act),
                "net_points_forecast": points_forecast_of(act),
                "net_opp_points_forecast": opp_points_forecast_of(act),
                "max_depth": Value::Null,
                "chosen": is_chosen,
                "best_rotation": best_rotation_of(act),
            })
        })
        .collect();

    let (visits_sum, value_sum): (u32, f64) = stats
        .iter()
        .fold((0u32, 0.0f64), |(vs, vl), (_, v, q)| (vs + v, vl + q * (*v as f64)));
    let root_q = if visits_sum > 0 { value_sum / visits_sum as f64 } else { 0.0 };
    let max_depth = forest.iter().map(|nodes| subtree_depth(nodes, 0)).max().unwrap_or(0);

    let analysis = json!({
        "current_player": nodes0[0].player_who_acted,
        "ai_player": state.current_player,
        "value": Value::Null,
        "win_pct": Value::Null,
        // Task #95: ROOT-Value-Breakdown/Gumbel-Trace nur im Einzelbaum-Pfad
        // unterstützt (siehe `net_search_with_tree`-Kommentar) -- hier immer
        // `Null`, damit das Analyse-Dict-Schema in beiden Pfaden gleich bleibt.
        "value_debug": Value::Null,
        "gumbel_trace": Value::Null,
        "has_net": true,
        "simulations": sims,
        // PREREG_ismcts_determinizations.md: `forest.len()` statt der
        // Konstante/des Getters -- `build_determinized_forest` erzeugt IMMER
        // genau `forest.len()` Welten (siehe `split_sims_across_worlds`,
        // Laenge = `n.max(1)`), das ist hier die tatsaechlich verwendete
        // Welten-Anzahl, ohne einen weiteren (wenn auch gecachten) Env-Read.
        "determinizations": forest.len(),
        "num_actions": nodes0[0].n_actions,
        "num_actions_considered": stats.len(),
        "max_depth": max_depth,
        "ai_action": chosen_id,
        "moves": moves,
        "tree": json!({
            "visits": visits_sum,
            "win_pct": root_q * 100.0,
            "depth": max_depth,
            "n_children": stats.len(),
        }),
    });

    (chosen, analysis)
}

/// Tiefe des Teilbaums unter `nid` (0 = Blatt) — Pendant zu `mcts::subtree_depth`,
/// beide delegieren an `search_common::subtree_depth`.
fn subtree_depth(nodes: &[Node], nid: usize) -> u32 {
    crate::search_common::subtree_depth(nodes, nid)
}

/// Kopfzeilen für ein Netz-PUCT-Log aus State + Analyse (für den geloggten
/// KI-Zug) — Pendant zu `mcts::search_log_header`. Der eigentliche Sim-für-
/// Sim-Trace kommt separat aus `build_net_tree`s `log`-Parameter.
pub fn net_search_log_header(state: &GameState, analysis: &Value) -> String {
    let sims = analysis["simulations"].as_u64().unwrap_or(0);
    let na = analysis["num_actions"].as_u64().unwrap_or(0);
    let considered = analysis["num_actions_considered"].as_u64().unwrap_or(0);
    let chosen = analysis["moves"]
        .as_array()
        .and_then(|ms| ms.iter().find(|m| m["chosen"] == json!(true)))
        .and_then(|m| m["description"].as_str())
        .unwrap_or("?");
    format!(
        "Netz-PUCT-Debug-Log (KI-Zug)\nSimulationen={sims}  Aktionen={considered}/{na} durchsucht (Policy-Masse-Cutoff)  Wurzelspieler={}\nSpieler: P0={}  P1={}\nGewaehlter Zug: {chosen}\n{}\n",
        state.players[state.current_player].name,
        state.players[0].name,
        state.players[1].name,
        "=".repeat(60),
    )
}

// ── Dirichlet/Gamma-Sampling (ohne rand_distr) ──────────────────────────────────

fn std_normal<R: Rng + ?Sized>(rng: &mut R) -> f64 {
    let u1: f64 = rng.random_range(1e-12..1.0);
    let u2: f64 = rng.random_range(0.0..1.0);
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// Gamma(alpha, 1) per Marsaglia-Tsang (mit Boost für alpha < 1).
fn gamma<R: Rng + ?Sized>(alpha: f64, rng: &mut R) -> f64 {
    if alpha < 1.0 {
        let u: f64 = rng.random_range(1e-12..1.0);
        return gamma(alpha + 1.0, rng) * u.powf(1.0 / alpha);
    }
    let d = alpha - 1.0 / 3.0;
    let c = 1.0 / (9.0 * d).sqrt();
    loop {
        let x = std_normal(rng);
        let v = (1.0 + c * x).powi(3);
        if v <= 0.0 {
            continue;
        }
        let u: f64 = rng.random_range(0.0..1.0);
        if u < 1.0 - 0.0331 * x.powi(4) || u.ln() < 0.5 * x * x + d * (1.0 - v + v.ln()) {
            return d * v;
        }
    }
}

fn dirichlet<R: Rng + ?Sized>(n: usize, alpha: f64, rng: &mut R) -> Vec<f64> {
    let g: Vec<f64> = (0..n).map(|_| gamma(alpha, rng)).collect();
    let s: f64 = g.iter().sum::<f64>().max(1e-12);
    g.iter().map(|&x| x / s).collect()
}

// ── Startsetzung der Kuppelplatte als SUCHENTSCHEID ──────────────────────────
//
// `PREREG_start_dome_choice.md` par.9c (Nutzer-Entscheid 2026-09-12): *"im
// arena spiel wuerd ich die entscheidung der einhuellenden bzw. der suche
// ueberlassen. aehnlich wie die kuppelplatten bereits heute selektiert und
// gelegt werden."*
//
// Bis dahin legte AUSNAHMSLOS jeder Spielpfad die Startkuppel per Handregel
// `self_play::choose_start_placement` (Farbzaehler der Sonnenfelder plus
// Eckbonus; Spezialfelder mit 0,0 bewertet, self_play.rs:1199) -- und das
// Policy-Ziel des Self-Play-Records war ein One-Hot auf genau diesen Griff.
// Mit `MOSAIC_START_BY_SEARCH=1` (bzw. Spec-Feld `start_by_search`) wird die
// Setzung zu dem, was jede andere Kuppelplatzierung schon ist: Wurzel =
// Zustand vor der Setzung, Kinder = die legalen Start-Aktionen, Prior aus dem
// Policy-Kopf, Blatt = Netzwert samt Einhuellenden-Verschiebung (K3/K4/
// Floor/Plate-Shaping -- alles, was `make_node` ohnehin rechnet).
//
// DREI Eigenschaften, die beim Aendern zu halten sind:
//
//  1. **Knopf 0 ist bitidentisch.** Kein Aufruf dieser Funktion, kein
//     Netz-Forward, keine Zufallszahl. Die Umschaltung liegt bei den
//     Aufrufern (`self_play.rs`, `referee.rs`, `py.rs`), nicht hier.
//  2. **Heuristik-Seiten sind ausgenommen**, auch bei Knopf 1: der Elo-Anker
//     ist eine Heuristik, und ein Anker, der sich bewegt, ist keiner
//     (CLAUDE.md, Anker-Invarianz).
//  3. **`NUM_ACTIONS` bleibt unberuehrt** (damals 406, seit Weg A/R3 414). Die
//     Startaktionen bekommen KEINE neuen
//     IDs; sie leihen sich die beiden Familien, die der Policy-Kopf fuer die
//     zweistufige Kuppelwahl im Drafting schon hat (Slot 328..354, Rotation
//     391..394). Damit bleibt auch der Vertragshash unveraendert.

/// Ein Kandidat der Startsetzungs-Suche (eine legale Startsetzung samt
/// Suchstatistik). `visits`/`q` sind nach der Suche gefuellt, `q` aus Sicht
/// des setzenden Spielers `pi`.
#[derive(Clone, Copy, Debug)]
pub struct StartPlacementCandidate {
    pub tile_id: usize,
    pub display_index: usize,
    pub slot_row: usize,
    pub slot_col: usize,
    pub rotation: u32,
    /// Prior aus dem Policy-Kopf (siehe [`start_placement_priors`]), ueber
    /// alle Kandidaten auf 1 normiert.
    pub prior: f32,
    /// Besuche dieses Wurzelkindes; `0` = nie expandiert (ausserhalb der
    /// Gumbel-Top-m-Auslese).
    pub visits: u32,
    /// Mittlerer Suchwert aus Sicht von `pi`; `0.0`, wenn nie besucht.
    pub q: f64,
}

/// Ergebnis von [`search_start_placement`]: alle legalen Kandidaten (in der
/// Reihenfolge von `self_play::start_placement_kandidaten`) plus der Index des
/// gewaehlten. Die Besuchsverteilung ueber `candidates` ist das Policy-Ziel
/// des Self-Play-Records (par.9c).
#[derive(Clone, Debug)]
pub struct StartPlacementSearch {
    pub candidates: Vec<StartPlacementCandidate>,
    pub chosen: usize,
}

impl StartPlacementSearch {
    /// Die gewaehlte Setzung als `(tile_id, slot_row, slot_col, rotation)` --
    /// dieselbe Tupelform, die `self_play::choose_start_placement` liefert,
    /// damit die Aufrufstellen austauschbar bleiben.
    pub fn chosen_placement(&self) -> (usize, usize, usize, u32) {
        let k = self.candidates[self.chosen];
        (k.tile_id, k.slot_row, k.slot_col, k.rotation)
    }

    /// Summe der Besuche ueber alle Kandidaten (Nenner des Policy-Ziels).
    pub fn total_visits(&self) -> u32 {
        self.candidates.iter().map(|k| k.visits).sum()
    }
}

/// Aktions-ID der SLOT-Haelfte einer Startsetzung im 406er-Raum -- dieselbe
/// Familie wie `choose_dome_slot` (`features.rs::action_to_id`: 328..354 =
/// 3 Auslageplaetze x 9 Slots).
///
/// WARUM NICHT der Record-Schluessel `"type": "dome"`: bis zum 2026-09-12 traf
/// `"dome"` in `features.rs::action_to_id` (und im Python-Spiegel
/// `engine/py/neural_net.py::action_to_id`) KEINEN Zweig und fiel auf den
/// Fallback `405` -- alle bis zu 108 Startkandidaten haetten dieselbe ID
/// bekommen, und `405` ist ausserdem die ID von `dome_stack_peek`. Seit dem
/// Waechter vom 2026-09-12 hat `"dome"` einen expliziten Zweig mit GENAU
/// dieser ID-Bildung; die zweistufige Kuppel-Kodierung bleibt trotzdem die
/// Form des Such-Records, weil der Policy-Kopf sie ohnehin kennt.
///
/// Der Paritaetstest gegen `action_to_id` steht im Testmodul
/// (`start_action_ids_match_action_to_id`).
fn start_slot_action_id(display_index: usize, slot_row: usize, slot_col: usize) -> usize {
    328 + display_index * 9 + slot_row * 3 + slot_col
}

/// Aktions-ID der ROTATIONS-Haelfte einer Startsetzung (391..394, Familie
/// `choose_dome_rotation`) -- siehe [`start_slot_action_id`].
fn start_rotation_action_id(rotation: u32) -> usize {
    391 + ((rotation / 90).min(3)) as usize
}

/// Priors der Startkandidaten aus EINEM Forward-Pass auf dem Wurzelzustand.
///
/// Faktorisiert wie im Drafting: maskierte Softmax getrennt ueber die beiden
/// ID-Familien (Slot, Rotation), Prior = Produkt, danach auf 1 normiert.
/// Dieselbe Bauform wie `build_untried_actions` (maskierte Softmax NUR ueber
/// die EINDEUTIGEN legalen IDs, exakt wie das Training mit maskiertem
/// log_softmax). Faellt der Netz-Aufruf durch, wird gleichverteilt -- die
/// Suche laeuft dann ohne Prior-Information weiter, statt auszusteigen.
///
/// PERSPEKTIVE (Korrektur K1, `PREREG_entity_search_generations.md` par.3):
/// die Merkmale kommen aus der Ego-Sicht des SETZENDEN Spielers `pi`
/// ([`start_placement_ego_state`]). Bei der ersten Setzung legt der
/// NICHT-Starter (`game.rs::apply_start_placement` erzwingt die Reihenfolge),
/// waehrend `state.current_player` noch der Startspieler ist; bis zum
/// 2026-11-30 las der Prior deshalb die Sicht des GEGNERS. Der Record dreht
/// im selben Zug mit (`self_play.rs::start_placement_step`: `player` = `pi`,
/// Zustand aus derselben Ego-Sicht), Prior und Ziel liegen weiter im SELBEN
/// Bezugsrahmen. Setzt der Startspieler (`pi == current_player`), ist die
/// Ego-Sicht der unveraenderte Zustand, Bestand byte-gleich. Der BLATTWERT
/// ist davon unberuehrt -- `leaf_value` ist je Spieler indiziert, die Suche
/// liest `leaf_value[pi]`.
fn start_placement_priors(
    net: &Net,
    state: &GameState,
    pi: usize,
    candidates: &[StartPlacementCandidate],
) -> Vec<f32> {
    let ego = start_placement_ego_state(state, pi);
    start_placement_priors_from_ego(net, &ego, candidates)
}

/// Ego-Sicht des setzenden Spielers `pi` fuer jede Netz-Auswertung der
/// Startsetzung: `current_player = pi`, sonst unveraendert. Dieselbe Bauform
/// wie `batch_env.rs::write_observation` ("Startsetzung des
/// Nicht-Startspielers: Ego-Sicht des Setzenden"). Nur zum LESEN gedacht:
/// der Zustand ist eine Sicht, kein spielbarer Zustand (mit
/// `current_player = Nicht-Starter` drehte `apply_start_placement` die
/// Reihenfolge um). Bei `pi == current_player` keine Kopie.
pub(crate) fn start_placement_ego_state(state: &GameState, pi: usize) -> std::borrow::Cow<'_, GameState> {
    if state.current_player == pi {
        std::borrow::Cow::Borrowed(state)
    } else {
        let mut ego = state.clone();
        ego.current_player = pi;
        std::borrow::Cow::Owned(ego)
    }
}

/// Rumpf von [`start_placement_priors`] auf einem Zustand, der BEREITS die
/// Ego-Sicht des Setzenden ist.
fn start_placement_priors_from_ego(
    net: &Net,
    state: &GameState,
    candidates: &[StartPlacementCandidate],
) -> Vec<f32> {
    let n = candidates.len();
    let uniform = vec![1.0f32 / (n.max(1) as f32); n];
    if n == 0 {
        return uniform;
    }
    let feats = crate::features::features_for_net(net, state);
    let logits = match net.eval_ex(&feats) {
        Ok((logits, _value, _moon, _points, _opp, _own)) => logits,
        Err(_) => {
            note_net_eval_failure(); // A1
            return uniform;
        }
    };

    let mut slot_ids: Vec<usize> = candidates
        .iter()
        .map(|k| start_slot_action_id(k.display_index, k.slot_row, k.slot_col))
        .collect();
    slot_ids.sort_unstable();
    slot_ids.dedup();
    let slot_logits: Vec<f32> =
        slot_ids.iter().map(|&id| logits.get(id).copied().unwrap_or(f32::NEG_INFINITY)).collect();
    let p_slot: HashMap<usize, f32> = slot_ids.into_iter().zip(softmax(&slot_logits)).collect();

    let mut rot_ids: Vec<usize> =
        candidates.iter().map(|k| start_rotation_action_id(k.rotation)).collect();
    rot_ids.sort_unstable();
    rot_ids.dedup();
    let rot_logits: Vec<f32> =
        rot_ids.iter().map(|&id| logits.get(id).copied().unwrap_or(f32::NEG_INFINITY)).collect();
    let p_rot: HashMap<usize, f32> = rot_ids.into_iter().zip(softmax(&rot_logits)).collect();

    let mut out: Vec<f32> = candidates
        .iter()
        .map(|k| {
            let s = *p_slot
                .get(&start_slot_action_id(k.display_index, k.slot_row, k.slot_col))
                .unwrap_or(&0.0);
            let r = *p_rot.get(&start_rotation_action_id(k.rotation)).unwrap_or(&0.0);
            s * r
        })
        .collect();
    let sum: f32 = out.iter().sum();
    if sum > 0.0 && sum.is_finite() {
        for v in out.iter_mut() {
            *v /= sum;
        }
        out
    } else {
        uniform
    }
}

/// Sucht die Startsetzung des Spielers `pi` (`PREREG_start_dome_choice.md`
/// par.9c). `None`, wenn `pi` gar keine Startsetzung aussteht oder es keinen
/// legalen Kandidaten gibt -- dann bleibt der Aufrufer beim Bestandspfad.
///
/// ABLAUF, Stueck fuer Stueck dieselbe Maschinerie wie an jeder anderen
/// Wurzel (`build_gumbel_tree_inner`), nur mit Startsetzungen statt
/// Drafting-Aktionen als Wurzelkindern:
///
///  1. Verdeckte Information wird EINMAL determinisiert, aus der Sicht von
///     `pi` (nicht `current_player`, siehe
///     [`determinize_hidden_information_for`]). Das ist keine Kosmetik:
///     `apply_start_placement` zieht die Luecke im Display vom Kuppelstapel
///     nach -- ohne Determinisierung saehe die Suche die echte, verdeckte
///     Nachziehplatte.
///  2. Kandidaten = `self_play::start_placement_kandidaten` (bis zu
///     3 Platten x 9 Slots x 4 Rotationen = 108), Prior aus EINEM
///     Forward-Pass ([`start_placement_priors`]).
///  3. Gumbel-Top-m + Sequential Halving wie im Drafting: nur
///     `gumbel_top_m_for_budget(sims)` (4..16) Kandidaten werden ueberhaupt
///     expandiert. KOSTEN damit: 1 Forward-Pass fuer die Priors plus `sims`
///     Simulationen -- also rund EIN Drafting-Zug je Partie und Seite, nicht
///     108 Netzaufrufe.
///  4. Ein Wurzelkind entsteht, indem die Setzung angewandt wird; steht dann
///     noch die Setzung des GEGNERS aus (`pi` ist der Nicht-Starter), loest
///     sie im Baum die HANDREGEL auf -- **benannte Modellannahme**: gemessen
///     wird "wie gut ist meine Setzung, wenn der Gegner wie die Handregel
///     legt", nicht "gegen die beste Gegensetzung". Danach ist der Zustand in
///     der Drafting-Phase und die Suche laeuft als GEWOEHNLICHE
///     Drafting-Suche weiter ([`descend_and_backprop`]).
///  5. Finale Wahl = meistbesuchtes Wurzelkind, Gleichstand per
///     `ln(prior) + sigma(Q)` -- dieselbe Regel wie
///     [`gumbel_final_root_action`].
///
/// K1 (`score_utility_root_margin`) bleibt in dieser Suche AUS: die Wurzel
/// ist kein `make_node`-Knoten und hat deshalb keinen eigenen
/// Punkte-Forecast, um den re-zentriert werden koennte. Vor dem ersten Zug
/// gibt es auch keine Marge, die man re-zentrieren wollte. Bewusst so, nicht
/// vergessen.
///
/// `add_root_noise` zieht die Gumbel-Werte (Self-Play-Exploration); die
/// Arena-Pfade rufen mit `false` und sind damit deterministisch bei festem
/// Seed.
pub fn search_start_placement<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    pi: usize,
    base_sims: u32,
    add_root_noise: bool,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Option<StartPlacementSearch> {
    if !state.players.get(pi).map(|p| p.start_tile_pending).unwrap_or(false) {
        return None;
    }
    let raw = crate::self_play::start_placement_kandidaten(state, pi);
    if raw.is_empty() {
        return None;
    }
    // par.4d (Ast R): die Startsetzung sucht mit dem Wert von Runde 1, wenn die
    // Seite `round_net_sims` setzt; sonst `base_sims` (Bestand).
    let base_sims = start_placement_base_sims(base_sims, search_config);

    let mut root_state = state.clone();
    root_state.log.clear();
    if DETERMINIZE_ROOT_HIDDEN_INFO {
        determinize_hidden_information_for(&mut root_state, pi, rng);
    }
    // Variante B (par.9): der Pro-Suche-Kontext gehoert AUCH hierher -- unter
    // einer Startsetzung laeuft die Suche als gewoehnliche Drafting-Suche weiter
    // (`descend_and_backprop`) und kann das Rundenende von Runde 1 erreichen.
    // Betrachter ist `pi`, nicht `current_player` (dieselbe Begruendung wie bei
    // `determinize_hidden_information_for` darueber). Bei Knopf 0 Identitaet
    // ohne RNG-Verbrauch.
    // FS4 (`PREREG_asymmetric_selfplay.md` par.3a): die Startsetzung des
    // Stoerers bleibt UNVERMISCHT, obwohl sie dieselbe `SearchConfig` bekommt
    // -- die ausdrueckliche Ausnahme. Bestand: Identitaet (keine Felder
    // gesetzt), kein RNG-Zug.
    let start_config = search_config.without_aggr();
    let search_config = &start_config;
    let leaf_config = with_round_transition_leaf_context(search_config, pi, rng);
    let search_config = &leaf_config;

    let mut candidates: Vec<StartPlacementCandidate> = raw
        .iter()
        .map(|&(_score, tile_id, r, c, rot)| {
            let d = root_state
                .dome_display
                .iter()
                .position(|t| t.tile_id == tile_id)
                .unwrap_or(0);
            StartPlacementCandidate {
                tile_id,
                display_index: d,
                slot_row: r,
                slot_col: c,
                rotation: rot,
                prior: 0.0,
                visits: 0,
                q: 0.0,
            }
        })
        .collect();
    let priors = start_placement_priors(net, &root_state, pi, &candidates);
    for (k, p) in candidates.iter_mut().zip(priors.into_iter()) {
        k.prior = p;
    }

    let sims = net_effective_sims(base_sims, candidates.len());

    // Wurzelknoten VON HAND, nicht per `make_node`: der Wurzelzustand ist
    // keine Drafting-Stellung (`start_tile_pending`), `build_untried_actions`
    // haette dort nichts zu tun, und `make_node` wuerde ihn wegen
    // `phase != Drafting`-Logik ohnehin anders behandeln. `terminal: false`
    // und `untried: []` sind der Punkt: die Deszension geht IMMER ueber
    // `children`, nie ueber eine Expansion an der Wurzel.
    let mut nodes: Vec<Node> = vec![Node {
        parent: None,
        children: Vec::new(),
        untried: Vec::new(),
        action: None,
        player_who_acted: pi,
        visits: 0,
        value: 0.0,
        prior: 0.0,
        state: root_state.clone(),
        terminal: false,
        leaf_value: [0.5, 0.5],
        n_actions: candidates.len(),
        points_forecast: None,
        opp_points_forecast: None,
        raw_value: None,
        im_value: [0.5, 0.5],
        // Klasse S: Wurzel von Hand, dieselben Startwerte wie `leaf_value`.
        own_leaf_value: [0.5, 0.5],
        own_value_sum: 0.0,
        win_p_leaf: [0.5, 0.5],
        win_p_sum: 0.0,
        // Klasse S, Modus B: kein Netzaufruf an dieser Wurzel, also kein Wert
        // (`None` statt Null); die Startsetzungs-Suche laeuft ohnehin ohne
        // Stoerer-Felder (FS4, `SearchConfig::without_aggr`).
        aggr_opp_pts_leaf: None,
        aggr_opp_pts_sum: 0.0,
        aggr_opp_pts_n: 0,
        halving_min_visits: 0,
        dice: DiceNodeKind::Decision,
        dice_members: None,
    }];
    let mut candidate_node: Vec<Option<usize>> = vec![None; candidates.len()];

    // Expandiert (falls noetig) und simuliert EINEN weiteren Besuch fuer
    // Kandidat `ci`. Muster `build_gumbel_tree_inner::visit_candidate!` --
    // Unterschied nur in der Anwendung (`apply_start_placement` statt
    // `apply_drafting`) und in der Aufloesung der zweiten Startsetzung.
    macro_rules! visit_start_candidate {
        ($ci:expr) => {{
            let ci = $ci;
            match candidate_node[ci] {
                Some(cid) => descend_and_backprop(net, None, &mut nodes, cid, rng, search_config),
                None => {
                    let k = candidates[ci];
                    crate::profiling::note_gamestate_clone();
                    let mut child_state = root_state.clone();
                    let applied = crate::game::apply_start_placement(
                        &mut child_state, pi, k.tile_id, k.slot_row, k.slot_col, k.rotation,
                    )
                    .is_ok();
                    if applied {
                        // par.9c Punkt 4: die zweite ausstehende Setzung
                        // (Gegner) loest die HANDREGEL auf -- benannte
                        // Modellannahme, siehe Funktionskommentar.
                        let opp = 1 - pi;
                        if child_state.players[opp].start_tile_pending {
                            if let Some((t, r, c, rot)) =
                                crate::self_play::choose_start_placement(&child_state, opp)
                            {
                                let _ = crate::game::apply_start_placement(
                                    &mut child_state, opp, t, r, c, rot,
                                );
                            }
                        }
                        child_state.log.clear();
                        let child = make_node(
                            net, None, child_state, Some(0), None, None, k.prior, pi, rng,
                            search_config,
                        );
                        let cid = nodes.len();
                        nodes.push(child);
                        nodes[0].children.push(cid);
                        candidate_node[ci] = Some(cid);
                        backprop_path(&mut nodes, cid);
                    }
                    // Fehlgeschlagene Anwendung: `candidate_node[ci]` bleibt
                    // `None`, der Kandidat faellt bei der naechsten Rangfolge
                    // mit Q=0 heraus (gleiche Behandlung wie im Drafting).
                }
            }
        }};
    }

    // Gumbel-Top-m an der Wurzel (§1 wie im Drafting): Score = g(a) +
    // ln(prior(a)). `g(a) = 0` ohne Wurzel-Noise (Arena/Referee/GUI) --
    // dann ist die Auslese rein der Prior.
    let m_prime = gumbel_top_m_for_budget(sims).min(candidates.len());
    let mut scored: Vec<(f64, f64, usize)> = candidates
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let g = if add_root_noise { sample_gumbel(rng) } else { 0.0 };
            (g + (k.prior as f64).max(1e-9).ln(), g, i)
        })
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let g_of: HashMap<usize, f64> =
        scored.iter().take(m_prime).map(|&(_, g, i)| (i, g)).collect();
    let mut current: Vec<usize> = scored.iter().take(m_prime).map(|&(_, _, i)| i).collect();
    if current.is_empty() {
        return None;
    }

    if current.len() <= 1 {
        let only = current[0];
        for _ in 0..sims {
            visit_start_candidate!(only);
        }
    } else {
        let num_phases = (current.len() as f64).log2().ceil().max(1.0) as u32;
        let mut remaining_phases = num_phases;
        let mut budget_used: u32 = 0;
        while current.len() > 1 && budget_used < sims {
            let remaining_slots = (remaining_phases as usize) * current.len();
            let extra = (((sims - budget_used) as usize / remaining_slots.max(1)).max(1)) as u32;
            for &ci in &current.clone() {
                for _ in 0..extra {
                    if budget_used >= sims {
                        break;
                    }
                    visit_start_candidate!(ci);
                    budget_used += 1;
                }
            }
            let max_n = current
                .iter()
                .filter_map(|&ci| candidate_node[ci].map(|cid| nodes[cid].visits))
                .max()
                .unwrap_or(0);
            current.sort_by(|&a, &b| {
                let score = |ci: usize| -> f64 {
                    let g = *g_of.get(&ci).unwrap_or(&0.0);
                    let prior = (candidates[ci].prior as f64).max(1e-9);
                    let q = match candidate_node[ci] {
                        Some(cid) if nodes[cid].visits > 0 => {
                            nodes[cid].value / nodes[cid].visits as f64
                        }
                        _ => 0.0,
                    };
                    g + prior.ln() + gumbel_sigma(q, max_n)
                };
                score(b).partial_cmp(&score(a)).unwrap_or(std::cmp::Ordering::Equal)
            });
            let keep = (current.len() / 2).max(2);
            current.truncate(keep);
            remaining_phases = remaining_phases.saturating_sub(1).max(1);
        }
        // Restbudget (Rundungsreste) auf die Verbliebenen verteilen.
        while budget_used < sims {
            for &ci in &current.clone() {
                if budget_used >= sims {
                    break;
                }
                visit_start_candidate!(ci);
                budget_used += 1;
            }
        }
    }

    for ci in 0..candidates.len() {
        if let Some(cid) = candidate_node[ci] {
            candidates[ci].visits = nodes[cid].visits;
            candidates[ci].q = if nodes[cid].visits > 0 {
                nodes[cid].value / nodes[cid].visits as f64
            } else {
                0.0
            };
        }
    }

    let max_n = candidates.iter().map(|k| k.visits).max().unwrap_or(0);
    let chosen = if max_n == 0 {
        // Budget 0 oder jede Expansion durchgefallen: hoechster Prior. Kein
        // stiller Ersatz durch die Handregel -- der Aufrufer bekommt eine
        // legale Setzung aus DIESER Kandidatenmenge.
        (0..candidates.len())
            .max_by(|&a, &b| {
                candidates[a]
                    .prior
                    .partial_cmp(&candidates[b].prior)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(0)
    } else {
        (0..candidates.len())
            .filter(|&i| candidates[i].visits == max_n)
            .max_by(|&a, &b| {
                let sc = |i: usize| -> f64 {
                    (candidates[i].prior as f64).max(1e-9).ln()
                        + gumbel_sigma(candidates[i].q, max_n)
                };
                sc(a).partial_cmp(&sc(b)).unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(0)
    };

    Some(StartPlacementSearch { candidates, chosen })
}

#[cfg(test)]
mod tests {
    // Die Shaping-Terme liegen seit 2026-08-27 in `shaping.rs` (Schritt A);
    // ihre Tests sind hier geblieben und gehoeren bei Gelegenheit hinterher.
    use crate::shaping::*;
    use crate::scoring::scoring_progress;

    use super::*;
    use crate::state::setup_new_game;
    use rand::rngs::StdRng;
    use rand::seq::IndexedRandom;
    use rand::SeedableRng;

    fn names() -> [String; 2] {
        ["P1".into(), "P2".into()]
    }

    /// Review #11: die Paar-Zerlegung der Sammel-Faden-Antwort reicht ALLE
    /// sechs Spalten durch, insbesondere `opp_points` (Index 4), und lehnt eine
    /// Antwort mit falscher Zeilenzahl ab.
    #[test]
    fn split_batched_pair_keeps_opp_points_column() {
        let row = |k: f32| (vec![k], vec![k + 0.1], vec![k + 0.2], vec![k + 0.3], vec![k + 0.4], vec![k + 0.5]);
        let (a, b) = split_batched_pair(vec![row(1.0), row(2.0)]).expect("zwei Zeilen");
        assert_eq!(a, row(1.0));
        assert_eq!(b, row(2.0));
        assert_eq!(a.4, vec![1.4f32], "opp_points der Mover-Zeile darf nicht leer werden");
        assert_eq!(b.4, vec![2.4f32], "opp_points der Gegner-Zeile darf nicht leer werden");
        assert!(split_batched_pair(vec![row(1.0)]).is_none());
        assert!(split_batched_pair(vec![row(1.0), row(2.0), row(3.0)]).is_none());
    }

    /// Weg A (`PREREG_moon_stack_order.md` par.12.2 Punkt 1): das Tor des
    /// Mondknotens ist als "mindestens zwei VERSCHIEDENE Farben" gebaut
    /// (`game::moon_order_has_real_choice`), die Prereg schreibt aber
    /// `unique_moon_orders(remaining).len() >= 2`. Beide Formulierungen muessen
    /// FUER JEDE Multimenge dasselbe sagen -- sonst haette der Knoten ein
    /// anderes Tor als der Fan-out, den er ersetzt. Dieser Test ist der Beleg;
    /// er steht hier, weil `unique_moon_orders` nur hier sichtbar ist.
    #[test]
    fn moon_order_choice_predicate_matches_unique_moon_orders() {
        use TileColor::{Blau, Gelb, Rot, Schwarz, Tuerkis};
        let cases: Vec<Vec<TileColor>> = vec![
            vec![],
            vec![Blau],
            vec![Blau, Blau],
            vec![Blau, Rot],
            vec![Blau, Blau, Blau],
            vec![Blau, Blau, Rot],
            vec![Blau, Rot, Gelb],
            vec![Blau, Blau, Blau, Blau],
            vec![Blau, Blau, Rot, Rot],
            vec![Schwarz, Tuerkis, Tuerkis],
            vec![Rot, Gelb, Schwarz, Tuerkis],
        ];
        for rest in cases {
            let per_permutation = unique_moon_orders(&rest).len() >= 2;
            let per_colours = crate::game::moon_order_has_real_choice(&rest);
            assert_eq!(
                per_permutation, per_colours,
                "Tor weicht ab fuer {:?}: Permutationen={} Farben-Praedikat={}",
                rest.iter().map(|c| c.value()).collect::<Vec<_>>(),
                per_permutation,
                per_colours
            );
        }
        // Und die Gegenprobe zur Wild-Sperre: `Wild` ist in den fuenf
        // Aktions-IDs nicht kodierbar, also faellt das Praedikat auf `false`,
        // obwohl es zwei Permutationen gaebe.
        let mit_wild = vec![TileColor::Wild, Blau];
        assert!(unique_moon_orders(&mit_wild).len() >= 2);
        assert!(!crate::game::moon_order_has_real_choice(&mit_wild));
    }

    /// PREREG_search_rng_split.md §5-Vorlauf: `derive_search_seed` selbst muss
    /// (a) deterministisch sein (gleiche Eingaben -> gleicher Seed) und (b)
    /// unterschiedliche `move_index`-Werte auf unterschiedliche Seeds
    /// streuen (keine Treppe in den unteren Bits, siehe Funktionskommentar).
    #[test]
    fn derive_search_seed_is_deterministic_and_spreads_move_index() {
        assert_eq!(derive_search_seed(42, 0), derive_search_seed(42, 0));
        assert_eq!(derive_search_seed(42, 7), derive_search_seed(42, 7));
        let s0 = derive_search_seed(42, 0);
        let s1 = derive_search_seed(42, 1);
        let s2 = derive_search_seed(42, 2);
        assert_ne!(s0, s1);
        assert_ne!(s1, s2);
        assert_ne!(s0, s2);
        // Verschiedene game_seed bei gleichem move_index ebenfalls verschieden.
        assert_ne!(derive_search_seed(42, 3), derive_search_seed(43, 3));
    }

    /// TEIL E, NETZ-Haelfte (`PREREG_chance_nodes.md`): schlaegt der GELERNTE
    /// Blattwert den EXAKTEN in Runde 5? Dieselbe Skala wie die Loeser-Haelfte
    /// -- Uebereinstimmung mit einer tiefen Referenzsuche (20.000 Knoten), auf
    /// identischen Stellungen, weitergespielt mit der Orakel-Wahl.
    ///
    /// KEINE Arena: der Loeser sitzt in BEIDEN Bahnen, ein Wechsel hebt sonst
    /// beide Seiten und die Siegquote bleibt blind (Symmetrie-Fallstrick, im
    /// PREREG vermerkt).
    ///
    /// Der Netz-Zug wird ueber `build_net_tree` + `select_final_root_child`
    /// geholt -- genau der Rumpf, den `net_search_drafting_action` bei k=1
    /// (Default) ausfuehrt, also der Produktionspfad ohne den Runde-5-
    /// Ruecksprung. Ueber `MOSAIC_R5_NET_SOLVER` waere das nicht testbar
    /// (OnceLock, ein Wert je Prozess).
    #[test]
    #[ignore]
    fn teil_e_net_half_oracle_agreement_probe() {
        use crate::round_transition::drive_to_round_start;
        use rand::rngs::StdRng;
        use rand::SeedableRng;
        use std::time::{Duration, Instant};

        let path = crate::net::test_model_path("engine_test.onnx");
        let net = Net::load_auto(path.to_str().unwrap()).unwrap_or_else(|e| panic!(
            "{path:?} nicht ladbar ({e}) -- Sonden-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        ));
        const ORACLE: u64 = 20_000;
        const SIMS: u32 = 400;
        const C_PUCT: f64 = 1.5;

        let mut rng = StdRng::seed_from_u64(20260810);
        let mut total = 0usize;
        let mut solver_agree = 0usize;
        let mut net_agree = 0usize;
        let mut both_same = 0usize;
        for seed in [101u64, 202, 303, 404, 505, 606, 707, 808] {
            let mut state = drive_to_round_start(seed, 5);
            let mut guard = 0u32;
            while state.phase == Phase::Drafting && guard < 200 {
                guard += 1;
                let oracle = match crate::round5::choose_action_deadlined(
                    &state,
                    false,
                    ORACLE,
                    Instant::now() + Duration::from_secs(120),
                ) {
                    Some(a) => a,
                    None => break,
                };
                let solver = crate::round5::choose_action(&state);
                let nodes = build_net_tree(
                    &net, None, &state, SIMS, C_PUCT, false, &mut rng, None, None, &SearchConfig::from_env(),
                );
                let net_choice = select_final_root_child(&nodes).and_then(|b| nodes[b].action.clone());

                total += 1;
                if solver.as_ref() == Some(&oracle) {
                    solver_agree += 1;
                }
                if net_choice.as_ref() == Some(&oracle) {
                    net_agree += 1;
                }
                if solver.is_some() && solver == net_choice {
                    both_same += 1;
                }

                let mut g = Game { state };
                if g.apply_drafting(&oracle).is_err() {
                    break;
                }
                state = g.state;
            }
        }
        let pc = |x: usize| if total > 0 { 100.0 * x as f64 / total as f64 } else { 0.0 };
        println!("TEIL E NETZ-HAELFTE: Orakel = {ORACLE} Knoten, {total} Entscheidungen");
        println!("  Loeser@200  : {solver_agree}/{total} = {:.1}%", pc(solver_agree));
        println!("  Netz@{SIMS}   : {net_agree}/{total} = {:.1}%", pc(net_agree));
        println!("  beide gleich: {both_same}/{total} = {:.1}%", pc(both_same));
    }

    #[test]
    fn unique_moon_orders_dedups_repeated_colors() {
        // 3 verschiedene Farben -> alle 6 Permutationen eindeutig.
        let all_diff = [TileColor::Blau, TileColor::Gelb, TileColor::Rot];
        assert_eq!(unique_moon_orders(&all_diff).len(), 6);

        // 2x dieselbe Farbe + 1 andere -> nur 3 unterscheidbare Reihenfolgen
        // (die beiden Rot-Fliesen sind ununterscheidbar).
        let two_same = [TileColor::Rot, TileColor::Rot, TileColor::Blau];
        let orders = unique_moon_orders(&two_same);
        assert_eq!(orders.len(), 3);
        for o in &orders {
            let mut sorted = o.clone();
            sorted.sort_by_key(|c| c.value());
            let mut expected = two_same.to_vec();
            expected.sort_by_key(|c| c.value());
            assert_eq!(sorted, expected);
        }

        // Alle 3 gleich -> nur 1 mögliche Reihenfolge.
        let all_same = [TileColor::Schwarz, TileColor::Schwarz, TileColor::Schwarz];
        assert_eq!(unique_moon_orders(&all_same).len(), 1);

        // 1 Restfliese -> genau 1 Reihenfolge.
        assert_eq!(unique_moon_orders(&[TileColor::Tuerkis]).len(), 1);

        // 0 Restfliesen -> 1 leere Reihenfolge (kein Stapel nötig).
        assert_eq!(unique_moon_orders(&[]), vec![Vec::<TileColor>::new()]);
    }

    #[test]
    fn env_knoepfe_defaults_sind_bestandsverhalten() {
        // PREREG_search_path_remeasurements: ohne gesetzte Env-Vars muessen
        // beide Laufzeit-Knoepfe exakt die bisherigen Konstanten liefern
        // (Paritaets-Bedingung; die Env-Vars sind in der Testumgebung
        // nicht gesetzt, OnceLock cached den Default).
        assert_eq!(floor_shaping_weight(), FLOOR_SHAPING_WEIGHT);
        // E2 (PREREG_aggression_style_measurement.md, MOSAIC_FLOOR_SHAPING_OPP_BIAS):
        // ungesetzt -> 1.0 -> alle Aufrufstellen nehmen den `opp_bias==1.0`-
        // Zweig, byte-identisch zum Bestand vor E2.
        assert_eq!(floor_shaping_opp_bias(), FLOOR_SHAPING_OPP_BIAS);
        assert_eq!(gumbel_top_m_for_budget(150), 9);
        assert_eq!(gumbel_top_m_for_budget(400), GUMBEL_TOP_M);
        // τ-Annealing (Messung 3, MOSAIC_TAU_ARGMAX_FROM_MOVE): ungesetzt ->
        // None -> self_play::net_drafting_policy nimmt weiterhin IMMER den
        // weighted_index-Sampling-Zweig (kein argmax-Zweig erreichbar).
        assert_eq!(tau_argmax_from_move(), None);
        // Denial-Tie-Break (PREREG_denial_tiebreak.md, MOSAIC_DENIAL_TIEBREAK_EPS):
        // ungesetzt -> 0.0 -> `apply_denial_tiebreak_with`s Fruehausstieg greift
        // IMMER, `select_final_root_child` bleibt exakt `gumbel_final_root_action`.
        assert_eq!(denial_tiebreak_eps(), 0.0);
        // E3b (PREREG_denial_tiebreak.md, Abschnitt "E3b"): beide neuen Knoepfe
        // ungesetzt -> `MOSAIC_DENIAL_UNCERT_Z` liefert 0.0 (AUS, `apply_denial_
        // tiebreak_uncert_with`s Fruehausstieg greift IMMER), `MOSAIC_DENIAL_
        // MIN_VISIT_FRAC` liefert den PREREG-Default 0.5 (nur wirksam, wenn z>0).
        assert_eq!(denial_uncert_z(), 0.0);
        assert_eq!(denial_min_visit_frac(), 0.5);
        // ISMCTS-k (PREREG_ismcts_determinizations.md, MOSAIC_NUM_
        // DETERMINIZATIONS): ungesetzt -> liefert exakt die Konstante
        // `NUM_DETERMINIZATIONS` (heute 1) -- alle vier Sucheinstiege bleiben
        // im `<= 1`-Einzelbaum-Codepfad, byte-identisch zum Bestand.
        assert_eq!(num_determinizations(), NUM_DETERMINIZATIONS);
    }

    #[test]
    fn gumbel_top_m_for_budget_unchanged_at_400_and_600_sims() {
        // Task #14: bei den bisherigen Standard-Suchbudgets (Arena/Self-Play,
        // s. `DECOUPLE_NET_SIMS_FROM_ACTIONS`-Kommentar) MUSS die neue
        // budgetabhaengige Formel exakt dieselbe Wurzelbreite liefern wie die
        // alte fixe Konstante -- sonst waere die Aenderung nicht additiv.
        assert_eq!(gumbel_top_m_for_budget(400), GUMBEL_TOP_M);
        assert_eq!(gumbel_top_m_for_budget(600), GUMBEL_TOP_M);
        // Auch knapp unterhalb/oberhalb bleibt es beim Ceiling (16*16=256 ist
        // die kleinste Sim-Zahl, bei der round(sims/16) ueberhaupt >= 16
        // wird -- alles ab da wird gekappt).
        assert_eq!(gumbel_top_m_for_budget(256), GUMBEL_TOP_M);
        assert_eq!(gumbel_top_m_for_budget(1000), GUMBEL_TOP_M);

        // Untere Clamp-Grenze: sehr kleine (z.B. PCR-Cheap-)Budgets duerfen
        // nie unter 4 Kandidaten fallen.
        assert_eq!(gumbel_top_m_for_budget(1), 4);
        assert_eq!(gumbel_top_m_for_budget(32), 4);

        // Dazwischen: proportional zum Budget (Sequential-Halving-Argument
        // im Funktionskommentar), gerundet.
        assert_eq!(gumbel_top_m_for_budget(150), 9); // round(150/16) = 9.375 -> 9
        assert_eq!(gumbel_top_m_for_budget(64), 4); // round(64/16) = 4 (untere Grenze exakt getroffen)
        assert_eq!(gumbel_top_m_for_budget(128), 8); // round(128/16) = 8
    }

    #[test]
    fn plackett_luce_probs_sum_to_one_over_all_unique_orders() {
        let remaining = [TileColor::Blau, TileColor::Gelb, TileColor::Rot];
        let orders = unique_moon_orders(&remaining);
        // Beliebige, nicht-uniforme Scores.
        let scores = [2.0f32, -1.0, 0.5, 3.0, -2.0];
        let total: f64 = orders.iter().map(|o| plackett_luce_prob(&scores, o)).sum();
        assert!((total - 1.0).abs() < 1e-9, "Summe war {total}, erwartet 1.0");

        // Auch mit Farbwiederholung (3 Order statt 6) muss die Summe 1 bleiben.
        let remaining2 = [TileColor::Rot, TileColor::Rot, TileColor::Blau];
        let orders2 = unique_moon_orders(&remaining2);
        let total2: f64 = orders2.iter().map(|o| plackett_luce_prob(&scores, o)).sum();
        assert!((total2 - 1.0).abs() < 1e-9, "Summe war {total2}, erwartet 1.0");
    }

    #[test]
    fn plackett_luce_prefers_higher_scored_color_first() {
        // Score für Rot (Index 2) klar am höchsten -> P(Rot zuerst) muss die
        // größte Einzelwahrscheinlichkeit unter den Permutationen sein, die
        // mit Rot beginnen, gegenüber denen, die mit Blau beginnen.
        let scores = [0.0f32, 0.0, 5.0, 0.0, 0.0]; // Rot dominiert klar
        let p_rot_first = plackett_luce_prob(&scores, &[TileColor::Rot, TileColor::Blau]);
        let p_blau_first = plackett_luce_prob(&scores, &[TileColor::Blau, TileColor::Rot]);
        assert!(p_rot_first > p_blau_first, "{p_rot_first} sollte > {p_blau_first} sein");
        assert!(p_rot_first > 0.9, "bei Score-Differenz 5.0 sollte P(Rot zuerst) dominieren");
    }

    #[test]
    fn build_untried_actions_truncates_long_tail_for_peaked_policy() {
        // Genau EINE legale Aktions-ID stark bevorzugen -> praktisch die gesamte
        // Masse liegt auf ihr (+ ggf. ihren Moon-Order-Varianten), der Rest ist
        // Long Tail und sollte komplett verworfen werden.
        let mut rng = StdRng::seed_from_u64(11);
        let state = setup_new_game(names(), 0, &mut rng);
        let base_actions = drafting_actions(&state);
        assert!(base_actions.len() > 5, "Testvoraussetzung: früher Zustand mit vielen legalen Zügen");
        let spike_id = action_to_id(&action_to_env_dict(&state, &base_actions[0]));

        let mut logits = vec![-10.0f32; NUM_ACTIONS];
        logits[spike_id] = 10.0;
        let moon_scores = [0.0f32; 5];

        let (acts, n_base) = build_untried_actions(&state, &logits, &moon_scores, false, MOON_ORDER_VARIANTS_DEFAULT);
        assert!(!acts.is_empty());
        assert!(
            acts.len() < n_base,
            "Kappung sollte bei stark geneigter Verteilung deutlich weniger Kandidaten \
             behalten als Basis-Aktionen: {} Kandidaten vs. {} Basis-Aktionen",
            acts.len(),
            n_base
        );
        let total: f64 = acts.iter().map(|(_, p)| *p as f64).sum();
        assert!(total >= POLICY_MASS_CUTOFF && total <= 1.0 + 1e-4);
    }

    #[test]
    fn build_untried_actions_priors_reach_cutoff_and_expand_moon_orders() {
        let mut rng = StdRng::seed_from_u64(42);
        let state = setup_new_game(names(), 0, &mut rng);
        let logits = vec![0.1f32; NUM_ACTIONS];
        let moon_scores = [1.0f32, 0.5, -0.5, 2.0, 0.0];

        let (acts, n_base) = build_untried_actions(&state, &logits, &moon_scores, false, MOON_ORDER_VARIANTS_DEFAULT);
        assert!(!acts.is_empty());

        // Kandidaten sind auf den POLICY_MASS_CUTOFF-Präfix gekappt (Long Tail
        // verworfen) — die Summe muss also mindestens den Cutoff erreichen
        // (der Schritt, der ihn überschreitet, wird noch mitgenommen), aber
        // nie mehr als 1.0 (Moon-Order-Aufteilung erzeugt/verliert keine Masse).
        let total: f64 = acts.iter().map(|(_, p)| *p as f64).sum();
        assert!(
            total >= POLICY_MASS_CUTOFF && total <= 1.0 + 1e-4,
            "Summe der (gekappten) Priors war {total}, erwartet in [{POLICY_MASS_CUTOFF}, 1.0]"
        );

        // Mindestens eine SmallFactorySun-Basis-Aktion mit ≥2 Restfliesen sollte
        // beim Spielstart existieren (4 Fabriken × 4 Fliesen) -> Expansion
        // muss stattgefunden haben (mehr Kandidaten als Basis-Aktionen).
        let has_multi_order = state.factories.iter().any(|f| {
            f.sun_colors().iter().any(|&c| {
                f.sun_tiles.iter().filter(|&&t| t != c).count() >= 2
            })
        });
        if has_multi_order {
            assert!(
                acts.len() > n_base,
                "Erwartete Moon-Order-Expansion (mehr Kandidaten als Basis-Aktionen): {} vs {}",
                acts.len(),
                n_base
            );
        }

        // Für jede expandierte SmallFactorySun-Gruppe: die Prior-Summe der
        // Varianten muss der Basis-ID-Wahrscheinlichkeit entsprechen (Prüfung
        // über Gruppierung nach (color,row,factory), da die ID selbst nicht
        // direkt zugänglich ist -> stattdessen Gesamtsumme je Gruppe > 0).
        use std::collections::HashMap as Map;
        let mut groups: Map<(String, i32, Option<usize>), f64> = Map::new();
        for (act, p) in &acts {
            if let Action::Stone(m) = act {
                if m.take.source == TakeSource::SmallFactorySun {
                    let key = (m.take.color.value().to_string(), m.place.row_index, m.take.factory_id);
                    *groups.entry(key).or_insert(0.0) += *p as f64;
                }
            }
        }
        assert!(!groups.is_empty(), "keine SmallFactorySun-Gruppen gefunden");
        for (_, sum) in &groups {
            assert!(*sum > 0.0);
        }
    }

    /// Baut einen frischen Zustand OHNE offene Startplatten-Pflicht (sonst
    /// blockiert `validate_dome_move`/`has_unplaced_start_tile` jede
    /// `Action::ChooseDomeSlot`-Kandidatengenerierung -- siehe game.rs).
    fn state_with_dome_moves_available(seed: u64) -> GameState {
        let mut rng = StdRng::seed_from_u64(seed);
        let mut state = setup_new_game(names(), 0, &mut rng);
        for p in state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        state
    }

    #[test]
    fn build_untried_actions_dome_slot_candidates_get_independent_direct_priors() {
        // Baustein B: ChooseDomeSlot-Kandidaten (Kachel+Slot) haben seit der
        // Zerlegung in game.rs JEWEILS eine eigene, nicht kollabierte Policy-ID
        // (siehe features.rs::action_to_id) -- keine Faktorisierung mehr noetig.
        // Ein geboosteter Logit fuer GENAU EINE ID darf also NUR deren eigenen
        // Prior anheben, keine Geschwister-Kandidaten.
        let state = state_with_dome_moves_available(7);
        let base_actions = drafting_actions(&state);
        let dome_candidates: Vec<&Action> =
            base_actions.iter().filter(|a| matches!(a, Action::ChooseDomeSlot(_))).collect();
        assert!(dome_candidates.len() > 1, "Testvoraussetzung: mehrere ChooseDomeSlot-Kandidaten");

        let target_id = crate::self_play::action_to_id_direct(&state, dome_candidates[0]);
        let mut logits = vec![0.1f32; NUM_ACTIONS];
        logits[target_id] = 5.0;
        let moon_scores = [0f32; 5];

        let (acts, _n) = build_untried_actions(&state, &logits, &moon_scores, false, MOON_ORDER_VARIANTS_DEFAULT);

        let target_p = acts
            .iter()
            .find(|(a, _)| matches!(a, Action::ChooseDomeSlot(_)) && crate::self_play::action_to_id_direct(&state, a) == target_id)
            .map(|(_, p)| *p)
            .expect("geboostete ID sollte im Kandidatenergebnis auftauchen");
        for (a, p) in &acts {
            if matches!(a, Action::ChooseDomeSlot(_)) && crate::self_play::action_to_id_direct(&state, a) != target_id {
                assert!(
                    target_p > *p,
                    "geboosteter Kandidat sollte strikt hoeheren Prior haben als \
                     ungeboostete Geschwister: {target_p} vs {p}"
                );
            }
        }
    }

    #[test]
    fn build_untried_actions_draw_stack_candidates_carry_positive_mass() {
        // DrawStack-Kandidaten existieren nur waehrend eines laufenden
        // Stapel-Zugs (`pending_stack_draw` nichtleer) -- direkt konstruieren
        // statt durch echtes Ziehen zu spielen (kein bestehender Test-
        // Helfer dafuer, siehe game.rs::generate_draw_stack_moves-Doc).
        let mut state = state_with_dome_moves_available(3);
        let pending: Vec<_> = state.dome_tile_pool.iter().take(2).cloned().collect();
        assert!(pending.len() >= 2, "Testvoraussetzung: genug Platten im verdeckten Stapel");
        state.pending_stack_draw = pending;

        let base_actions = drafting_actions(&state);
        let draw_stack_count =
            base_actions.iter().filter(|a| matches!(a, Action::ChooseDrawStackSlot(_))).count();
        assert!(draw_stack_count > 1, "Testvoraussetzung: mehrere ChooseDrawStackSlot-Kandidaten");

        let logits = vec![0.1f32; NUM_ACTIONS];
        let moon_scores = [0f32; 5];
        let (acts, _n) = build_untried_actions(&state, &logits, &moon_scores, false, MOON_ORDER_VARIANTS_DEFAULT);

        let draw_stack_sum: f64 = acts
            .iter()
            .filter(|(a, _)| matches!(a, Action::ChooseDrawStackSlot(_)))
            .map(|(_, p)| *p as f64)
            .sum();
        assert!(draw_stack_sum > 0.0, "ChooseDrawStackSlot-Kandidaten sollten positive Prior-Masse tragen");
    }

    // ── Gumbel AlphaZero: Kern-Mathematik (Phase 1) ─────────────────────────

    fn gumbel_test_state(current_player: usize) -> GameState {
        let mut rng = StdRng::seed_from_u64(0);
        let mut s = setup_new_game(names(), 0, &mut rng);
        s.current_player = current_player;
        s
    }

    /// Minimaler Testknoten -- nur die für Gumbel-Mathematik relevanten
    /// Felder (`prior`/`visits`/`value`/`leaf_value`/`state.current_player`)
    /// sind aussagekräftig, der Rest ist Fuellwerk.
    fn gumbel_test_node(prior: f32, visits: u32, value: f64, current_player: usize) -> Node {
        Node {
            parent: None,
            children: Vec::new(),
            untried: Vec::new(),
            action: None,
            player_who_acted: 0,
            visits,
            value,
            prior,
            state: gumbel_test_state(current_player),
            terminal: false,
            leaf_value: [0.0, 0.0],
            n_actions: 0,
            points_forecast: None,
            opp_points_forecast: None,
            raw_value: None,
            // Default deckungsgleich mit `leaf_value` (Blatt-Fall) -- Tests,
            // die `im_value` explizit brauchen, setzen es nach dem Aufruf.
            im_value: [0.0, 0.0],
            own_leaf_value: [0.0, 0.0],
            own_value_sum: value,
            win_p_leaf: [0.0, 0.0],
            win_p_sum: value,
            aggr_opp_pts_leaf: None,
            aggr_opp_pts_sum: 0.0,
            aggr_opp_pts_n: 0,
            halving_min_visits: 0,
            dice: DiceNodeKind::Decision,
            dice_members: None,
        }
    }

    #[test]
    fn sample_gumbel_is_reproducible_with_fixed_seed() {
        let mut rng_a = StdRng::seed_from_u64(42);
        let mut rng_b = StdRng::seed_from_u64(42);
        let a: Vec<f64> = (0..20).map(|_| sample_gumbel(&mut rng_a)).collect();
        let b: Vec<f64> = (0..20).map(|_| sample_gumbel(&mut rng_b)).collect();
        assert_eq!(a, b, "gleicher Seed muss dieselbe Gumbel-Folge liefern");
        // Sanity: nicht alle Werte identisch (echte Ziehung, keine Konstante).
        assert!(a.iter().any(|&x| (x - a[0]).abs() > 1e-6));
    }

    #[test]
    fn gumbel_sigma_matches_formula_directly() {
        let q = 0.7;
        let max_n = 30u32;
        let expected = (GUMBEL_C_VISIT + max_n as f64) * gumbel_c_scale() * q;
        assert!((gumbel_sigma(q, max_n) - expected).abs() < 1e-12);
    }

    #[test]
    fn v_mix_falls_back_to_node_own_value_when_no_child_visited() {
        // Wurzel mit eigenem Blattwert 0.42 (Mover-Perspektive, current_player=0),
        // ein Kind, aber NIE besucht (visits=0) -- v_mix muss exakt auf den
        // eigenen Blattwert zurueckfallen (kein NaN, keine Division durch 0).
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
        root.leaf_value = [0.42, 0.58];
        let child = gumbel_test_node(0.5, 0, 0.0, 1);
        let nodes = vec![root, child];
        let mut nodes = nodes;
        nodes[0].children.push(1);
        assert!((v_mix(&nodes, 0) - 0.42).abs() < 1e-12);
    }

    #[test]
    fn v_mix_matches_hand_computed_example_with_two_visited_children() {
        // Wurzel: eigener Blattwert 0.5 (current_player=0). Zwei Kinder:
        // Kind A prior=0.6 visits=4 value_sum=2.4 (Q=0.6), Kind B prior=0.2
        // visits=2 value_sum=1.6 (Q=0.8). N_total = 4+2 = 6.
        // weighted_Q = (0.6*0.6 + 0.2*0.8) / (0.6+0.2) = (0.36+0.16)/0.8 = 0.65
        // v_mix = (0.5 + 6*0.65) / (1+6) = (0.5 + 3.9) / 7 = 0.62857142857...
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
        root.leaf_value = [0.5, 0.5];
        let child_a = gumbel_test_node(0.6, 4, 2.4, 1);
        let child_b = gumbel_test_node(0.2, 2, 1.6, 1);
        let mut nodes = vec![root, child_a, child_b];
        nodes[0].children.push(1);
        nodes[0].children.push(2);
        let expected = (0.5 + 6.0 * 0.65) / 7.0;
        assert!((v_mix(&nodes, 0) - expected).abs() < 1e-9, "v_mix={} expected={}", v_mix(&nodes, 0), expected);
    }

    #[test]
    fn completed_q_uses_own_q_for_visited_and_v_mix_for_unvisited() {
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
        root.leaf_value = [0.5, 0.5];
        let child_a = gumbel_test_node(0.6, 4, 2.4, 1); // Q=0.6, besucht
        let mut nodes = vec![root, child_a];
        nodes[0].children.push(1);
        nodes[0].untried.push((Action::Pass, 0.1));
        nodes[0].untried.push((Action::Pass, 0.05));
        let cq = completed_q_per_candidate(&nodes, 0);
        assert_eq!(cq.len(), 3, "1 Kind + 2 untried");
        assert!((cq[0].1 - 0.6).abs() < 1e-9, "besuchtes Kind behaelt eigenes Q");
        let vmix = v_mix(&nodes, 0);
        assert!((cq[1].1 - vmix).abs() < 1e-12, "unbesucht #1 bekommt v_mix");
        assert!((cq[2].1 - vmix).abs() < 1e-12, "unbesucht #2 bekommt v_mix");
        assert!((cq[1].1 - cq[2].1).abs() < 1e-12, "alle unbesuchten Kandidaten teilen denselben v_mix");
    }

    // ── PREREG_implicit_minimax_backup.md par.1: Implicit-Minimax-Backups ──

    #[test]
    fn mix_q_with_implicit_minimax_is_identity_at_alpha_zero() {
        // Abnahmekriterium: alpha=0.0 muss q_mc BYTE-IDENTISCH zurueckgeben
        // (exakter Vergleich, keine Epsilon-Toleranz).
        assert_eq!(mix_q_with_implicit_minimax(0.37, 0.91, 0.0), 0.37);
        assert_eq!(mix_q_with_implicit_minimax(0.0, 1.0, 0.0), 0.0);
    }

    #[test]
    fn mix_q_with_implicit_minimax_blends_at_nonzero_alpha() {
        // alpha=0.5: Q = 0.5*q_mc + 0.5*v_im -- Hand-Rechnung.
        let got = mix_q_with_implicit_minimax(0.2, 0.8, 0.5);
        assert!((got - 0.5).abs() < 1e-12, "got={got}, erwartet 0.5");
    }

    #[test]
    fn update_im_value_backup_picks_the_movers_best_visited_child_full_vector() {
        // Wurzel zieht Spieler 0 (mover). Zwei besuchte Kinder mit
        // unterschiedlichem im_value[0] -- die Wurzel muss den VOLLEN Vektor
        // des fuer Spieler 0 besseren Kindes uebernehmen (nicht nur die
        // eigene Komponente, siehe `update_im_value_backup`-Doku: der Zug
        // legt beide Spielerwerte fest, nicht nur den des Ziehers).
        let root = gumbel_test_node(0.0, 0, 0.0, 0);
        let mut child_a = gumbel_test_node(0.5, 1, 0.0, 1);
        child_a.im_value = [0.2, 0.8];
        let mut child_b = gumbel_test_node(0.5, 1, 0.0, 1);
        child_b.im_value = [0.9, 0.1];
        let mut nodes = vec![root, child_a, child_b];
        nodes[0].children.push(1);
        nodes[0].children.push(2);
        update_im_value_backup(&mut nodes, 0);
        assert_eq!(nodes[0].im_value, [0.9, 0.1], "Spieler 0 (Zieher an der Wurzel) waehlt Kind B (0.9 > 0.2)");
    }

    #[test]
    fn update_im_value_backup_ignores_unvisited_children() {
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
        root.im_value = [0.5, 0.5];
        let mut child_unvisited = gumbel_test_node(0.5, 0, 0.0, 1); // visits=0
        child_unvisited.im_value = [0.99, 0.01]; // waere fuer Spieler 0 die beste Wahl -- darf NICHT zaehlen
        let mut nodes = vec![root, child_unvisited];
        nodes[0].children.push(1);
        update_im_value_backup(&mut nodes, 0);
        assert_eq!(
            nodes[0].im_value,
            [0.5, 0.5],
            "unbesuchtes Kind darf den Minimax nicht beeinflussen -- Wurzelwert bleibt der Blattwert"
        );
    }

    #[test]
    fn backprop_path_updates_visits_value_and_im_value_together() {
        // End-zu-Ende-Test des additiven Backup-Kerns: EIN Aufruf muss
        // Bestandsverhalten (`visits`/`value`) UND die neue `im_value`-
        // Fortpflanzung entlang desselben Pfads leisten. Bestandskonvention
        // (unveraendert, siehe `backprop_path`): `value` ist der Blattwert
        // DES BESUCHTEN BLATTS (hier: `child`), NICHT der jeweils eigene
        // `leaf_value` jedes Vorfahrenknotens -- root.leaf_value bleibt daher
        // in dieser Rechnung ungenutzt (nur fuer root's EIGENE Knotenerzeugung
        // relevant, hier irrelevant, siehe Kommentar unten).
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0); // player_who_acted default 0
        root.leaf_value = [0.9, 0.1]; // bewusst ANDERS als child, um die Bestandskonvention zu belegen
        root.im_value = [0.9, 0.1];
        let mut child = gumbel_test_node(0.5, 0, 0.0, 1);
        child.player_who_acted = 0; // root's Mover hat diesen Zug gewaehlt
        child.leaf_value = [0.3, 0.7];
        child.im_value = [0.3, 0.7];
        let mut nodes = vec![root, child];
        nodes[0].children.push(1);
        nodes[1].parent = Some(0); // gumbel_test_node setzt parent immer auf None
        backprop_path(&mut nodes, 1);
        assert_eq!(nodes[1].visits, 1);
        assert!((nodes[1].value - 0.3).abs() < 1e-12, "Kind-Backprop: value[player_who_acted=0]=0.3");
        assert_eq!(nodes[1].im_value, [0.3, 0.7], "Blatt ohne eigene Kinder: im_value bleibt der Blattwert");
        assert_eq!(nodes[0].visits, 1);
        assert!(
            (nodes[0].value - 0.3).abs() < 1e-12,
            "Wurzel-Backprop verwendet DES BLATTS leaf_value[player_who_acted=0]=0.3, NICHT root.leaf_value"
        );
        assert_eq!(
            nodes[0].im_value,
            [0.3, 0.7],
            "Wurzel hat genau ein besuchtes Kind -- dessen im_value wird trivial uebernommen"
        );
    }

    #[test]
    fn completed_q_per_candidate_mixed_matches_plain_at_alpha_zero() {
        // Abnahmekriterium 4b (Byte-/Ergebnis-Identitaet bei alpha=0).
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
        root.leaf_value = [0.5, 0.5];
        let mut child_a = gumbel_test_node(0.6, 4, 2.4, 1); // Q_MC=0.6
        child_a.im_value = [0.99, 0.01]; // deutlich abweichend -- darf bei alpha=0 NICHT wirken
        let mut nodes = vec![root, child_a];
        nodes[0].children.push(1);
        nodes[0].untried.push((Action::Pass, 0.1));
        let plain = completed_q_per_candidate(&nodes, 0);
        let mixed = completed_q_per_candidate_mixed(&nodes, 0, 0.0);
        assert_eq!(plain, mixed, "alpha=0.0 muss byte-identisch zur ungemischten Funktion sein");
    }

    #[test]
    fn completed_q_per_candidate_mixed_differs_from_plain_at_nonzero_alpha() {
        // Abnahmekriterium 4a (Wirkungsnachweis): bei alpha=0.5 UND
        // im_value != Q_MC muss sich die gemischte Selektions-Q sichtbar vom
        // reinen Q_MC unterscheiden.
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0); // Wurzel-Mover = Spieler 0
        root.leaf_value = [0.5, 0.5];
        let mut child_a = gumbel_test_node(0.6, 4, 2.4, 1); // Q_MC=0.6
        child_a.im_value = [0.9, 0.1]; // Perspektive Spieler 0 (Wurzel-Mover): 0.9
        let mut nodes = vec![root, child_a];
        nodes[0].children.push(1);
        let plain = completed_q_per_candidate(&nodes, 0);
        let mixed = completed_q_per_candidate_mixed(&nodes, 0, 0.5);
        assert!((plain[0].1 - 0.6).abs() < 1e-12);
        let expected_mixed = 0.5 * 0.6 + 0.5 * 0.9;
        assert!((mixed[0].1 - expected_mixed).abs() < 1e-12, "mixed={} expected={}", mixed[0].1, expected_mixed);
        assert!((mixed[0].1 - plain[0].1).abs() > 1e-9, "Mischung muss die Selektions-Q sichtbar veraendern");
    }

    // ── PREREG_denial_tiebreak.md (Task E3): Perspektiv-Logik ───────────────

    #[test]
    fn opp_points_forecast_uses_own_opp_head_when_child_mover_equals_root_player() {
        // Zug wechselt NICHT (Kind-Zieher == root_player, z.B. ein
        // Mehrschritt-Zug ohne switch_player()): das Kind bewertet mit
        // `points_forecast` weiterhin root_player's EIGENE Punkte -- der
        // Gegner-Wert steckt im Kind-eigenen `opp_points_forecast`.
        let root_player = 0;
        let mut root = gumbel_test_node(0.0, 0, 0.0, root_player);
        root.opp_points_forecast = Some(0.0); // nur fuer den Kopf-Praesenz-Check relevant
        let mut child = gumbel_test_node(0.5, 1, 0.5, root_player); // Kind-Zieher == root_player
        child.points_forecast = Some(0.9); // waere root_player's EIGENE Punkte -- NICHT verwenden
        child.opp_points_forecast = Some(0.3); // root_player's GEGNER -- das gesuchte Ergebnis
        let nodes = vec![root, child];
        let got = opp_points_forecast_from_root_perspective(&nodes, root_player, 1).expect("Wert vorhanden");
        assert!((got - 0.3).abs() < 1e-6, "got={got}, erwartet 0.3 (opp_points_forecast des Kindes)");
    }

    #[test]
    fn opp_points_forecast_uses_own_points_head_when_child_mover_is_the_opponent() {
        // Normalfall: Zug wechselt (Kind-Zieher == 1-root_player). Das Kind
        // bewertet mit seinem EIGENEN `points_forecast` bereits die Punkte
        // SEINES Ziehers, also des Wurzel-GEGNERS -- direkt verwenden.
        let root_player = 0;
        let mut root = gumbel_test_node(0.0, 0, 0.0, root_player);
        root.opp_points_forecast = Some(0.0);
        let mut child = gumbel_test_node(0.5, 1, 0.5, 1 - root_player); // Kind-Zieher == Gegner
        child.points_forecast = Some(0.4); // Gegners EIGENE Punkte -- das gesuchte Ergebnis
        child.opp_points_forecast = Some(0.9); // waere hier faelschlich root_player's EIGENE Punkte
        let nodes = vec![root, child];
        let got = opp_points_forecast_from_root_perspective(&nodes, root_player, 1).expect("Wert vorhanden");
        assert!((got - 0.4).abs() < 1e-6, "got={got}, erwartet 0.4 (points_forecast des Kindes)");
    }

    #[test]
    fn opp_points_forecast_is_none_when_the_needed_head_is_missing_on_the_child() {
        // Zug wechselt (braucht `points_forecast`), aber genau der fehlt am
        // Kind -- KEIN Rueckfall auf `opp_points_forecast` (der waere hier
        // die FALSCHE Perspektive), stattdessen `None`.
        let root_player = 0;
        let root = gumbel_test_node(0.0, 0, 0.0, root_player);
        let mut child = gumbel_test_node(0.5, 1, 0.5, 1 - root_player);
        child.points_forecast = None;
        child.opp_points_forecast = Some(0.7);
        let nodes = vec![root, child];
        assert_eq!(opp_points_forecast_from_root_perspective(&nodes, root_player, 1), None);
    }

    // ── PREREG_denial_tiebreak.md (Task E3): Tie-Break-Kern ─────────────────
    //
    // Alle Kern-Tests bauen dieselbe Zwei-Kind-Wurzel (Normalfall: Kinder
    // wechseln den Zieher, siehe `opp_points_forecast_uses_own_points_head_
    // when_child_mover_is_the_opponent` oben) und variieren nur `eps`/die
    // Kandidaten-Werte -- `apply_denial_tiebreak_with` ist der reine,
    // env-freie Entscheidungskern (siehe dessen Doku), direkt testbar.
    //
    // Gemeinsamer Zaehler-Zugriff (`note_denial_tiebreak`/`denial_tiebreak_
    // stats`) ist prozessweit -- ein Mutex serialisiert wenigstens diese
    // Testgruppe untereinander, gleiches Kompromiss-Muster wie
    // `AGGRESSION_TEST_LOCK` weiter unten.
    static DENIAL_TIEBREAK_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// Baut Wurzel (current_player=0, opp-Kopf vorhanden) + zwei Kinder
    /// (current_player=1, Normalfall) mit fest verdrahteten `(Q, points_
    /// forecast)`-Paaren -- `nodes[1]`/`nodes[2]` sind Kandidat A/B.
    fn denial_tiebreak_test_nodes(q_a: f64, opp_a: f32, q_b: f64, opp_b: f32) -> Vec<Node> {
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
        root.opp_points_forecast = Some(0.0); // Kopf-Praesenz-Check
        root.children = vec![1, 2];
        let mut child_a = gumbel_test_node(0.5, 10, q_a * 10.0, 1);
        child_a.points_forecast = Some(opp_a);
        let mut child_b = gumbel_test_node(0.5, 10, q_b * 10.0, 1);
        child_b.points_forecast = Some(opp_b);
        vec![root, child_a, child_b]
    }

    #[test]
    fn denial_tiebreak_eps_zero_returns_baseline_unchanged_byte_identical() {
        let _guard = DENIAL_TIEBREAK_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_denial_tiebreak_stats();
        // B waere bei jedem eps>0 der Gewinner (gleiches Q, viel niedrigere
        // Gegner-Punkte) -- bei eps=0.0 MUSS trotzdem exakt `baseline`
        // zurueckkommen (Bestandsverhalten, kein Vergleich stattgefunden).
        let nodes = denial_tiebreak_test_nodes(0.6, 0.5, 0.6, 0.1);
        assert_eq!(apply_denial_tiebreak_with(&nodes, 1, 0.0), 1);
        assert_eq!(denial_tiebreak_stats(), (0, 0), "eps=0.0 darf die Zaehler nicht anfassen");
        reset_denial_tiebreak_stats();
    }

    #[test]
    fn denial_tiebreak_swaps_to_lower_opp_points_inside_the_window() {
        let _guard = DENIAL_TIEBREAK_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_denial_tiebreak_stats();
        // A: Q=0.60 (Basis), Gegner-Punkte 0.5. B: Q=0.58 (innerhalb eps=0.05
        // um 0.60), Gegner-Punkte 0.1 (niedriger) -- B muss gewinnen.
        let nodes = denial_tiebreak_test_nodes(0.6, 0.5, 0.58, 0.1);
        assert_eq!(apply_denial_tiebreak_with(&nodes, 1, 0.05), 2);
        assert_eq!(denial_tiebreak_stats(), (1, 1), "ein Feuern von einer Gesamtauswertung");
        reset_denial_tiebreak_stats();
    }

    #[test]
    fn denial_tiebreak_ignores_candidates_outside_the_window() {
        let _guard = DENIAL_TIEBREAK_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_denial_tiebreak_stats();
        // Wie oben, aber B liegt mit Q=0.50 ausserhalb des eps=0.05-Fensters
        // um 0.60 -- trotz niedrigerer Gegner-Punkte bleibt die Basis A.
        let nodes = denial_tiebreak_test_nodes(0.6, 0.5, 0.50, 0.1);
        assert_eq!(apply_denial_tiebreak_with(&nodes, 1, 0.05), 1);
        assert_eq!(denial_tiebreak_stats(), (0, 1), "kein Feuern, aber EINE Gesamtauswertung");
        reset_denial_tiebreak_stats();
    }

    #[test]
    fn denial_tiebreak_single_child_returns_baseline_unchanged() {
        let _guard = DENIAL_TIEBREAK_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_denial_tiebreak_stats();
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
        root.opp_points_forecast = Some(0.0);
        root.children = vec![1];
        let mut only_child = gumbel_test_node(0.5, 10, 6.0, 1);
        only_child.points_forecast = Some(0.9);
        let nodes = vec![root, only_child];
        assert_eq!(apply_denial_tiebreak_with(&nodes, 1, 0.5), 1, "einziger Kandidat bleibt Basis");
        assert_eq!(denial_tiebreak_stats(), (0, 1));
        reset_denial_tiebreak_stats();
    }

    #[test]
    fn denial_tiebreak_missing_opp_head_is_inert_and_does_not_touch_counters() {
        let _guard = DENIAL_TIEBREAK_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_denial_tiebreak_stats();
        let mut nodes = denial_tiebreak_test_nodes(0.6, 0.5, 0.58, 0.1);
        nodes[0].opp_points_forecast = None; // Legacy-Netz ohne opp_points-Kopf
        assert_eq!(apply_denial_tiebreak_with(&nodes, 1, 0.05), 1, "inert -> Basis unveraendert");
        assert_eq!(denial_tiebreak_stats(), (0, 0), "kein Kopf -> gar keine Auswertung gezaehlt");
        reset_denial_tiebreak_stats();
    }

    // ── PREREG_denial_tiebreak.md, Abschnitt "E3b": reines Qualifikations-
    // kriterium (`denial_uncert_qualifies`) -- Tests (a)-(e) aus dem
    // Implementierungsauftrag, direkt auf der reinen Funktion (kein Node-
    // Fixture noetig, kein Env-/Zaehler-Zugriff).

    #[test]
    fn denial_uncert_qualifies_rejects_candidate_with_too_few_visits() {
        // (a) Besuchs-Gate greift VOR dem Unsicherheits-Fenster: n_a=40 <
        // 0.5*100=50 -- disqualifiziert, OBWOHL q_a==q_b (das Fenster selbst
        // waere trivial erfuellt).
        assert!(!denial_uncert_qualifies(40.0, 0.6, 100.0, 0.6, 1.0, 0.5));
    }

    #[test]
    fn denial_uncert_qualifies_accepts_candidate_inside_the_se_window() {
        // (b) n_a=n_b=100 (Besuchs-Gate erfuellt), q_a=0.55, q_b=0.6, z=1.0:
        // Q_pool=(0.55+0.6)/2=0.575, SE=sqrt(0.575*0.425*(1/100+1/100))
        // =sqrt(0.0048875)=0.069911..., q_b-q_a=0.05 <= 1.0*SE -- qualifiziert.
        assert!(denial_uncert_qualifies(100.0, 0.55, 100.0, 0.6, 1.0, 0.5));
    }

    #[test]
    fn denial_uncert_qualifies_rejects_candidate_outside_the_se_window() {
        // (c) Gleiche Besuchszahlen wie (b), aber q_a=0.4 (deutlich
        // schlechter): Q_pool=0.5, SE=sqrt(0.5*0.5*0.02)=0.070711...,
        // q_b-q_a=0.2 liegt klar ausserhalb -- nicht qualifiziert.
        assert!(!denial_uncert_qualifies(100.0, 0.4, 100.0, 0.6, 1.0, 0.5));
    }

    #[test]
    fn denial_uncert_qualifies_with_z_zero_only_the_winner_itself_qualifies() {
        // (d) z=0.0 kollabiert das Fenster auf `q_b-q_a<=0`: ein schwaecherer
        // Kandidat (q_a<q_b) qualifiziert NIE, nur der Sieger im Vergleich mit
        // sich selbst (q_a==q_b) -- "aus", exakt wie bei E3s eps=0.
        assert!(!denial_uncert_qualifies(100.0, 0.55, 100.0, 0.6, 0.0, 0.5));
        assert!(denial_uncert_qualifies(100.0, 0.6, 100.0, 0.6, 0.0, 0.5));
    }

    #[test]
    fn denial_uncert_qualifies_handles_zero_visits_and_zero_se_edge_cases() {
        // (e) N=0: `1/n_a`/`1/n_b` waere undefiniert -- Randfall-Regel greift
        // (nur EXAKTE Q-Gleichheit qualifiziert). `min_visit_frac=0.0`, damit
        // das Besuchs-Gate selbst hier nicht schon vorher blockiert (n_a=0 >=
        // 0.0*n_b ist immer wahr).
        assert!(
            !denial_uncert_qualifies(0.0, 0.5, 100.0, 0.6, 1.0, 0.0),
            "n_a=0, Q ungleich -> nicht qualifiziert"
        );
        assert!(
            denial_uncert_qualifies(0.0, 0.6, 100.0, 0.6, 1.0, 0.0),
            "n_a=0, Q gleich -> qualifiziert"
        );
        assert!(
            denial_uncert_qualifies(100.0, 0.5, 0.0, 0.5, 1.0, 0.0),
            "n_b=0, Q gleich -> qualifiziert"
        );
        // SE=0 auch ueber den Q_pool-Rand erreichbar (n_a=n_b=100, beide Q=1.0
        // -> Q_pool exakt 1.0 -> SE=0), NICHT ueber N=0 -- andere Ursache,
        // gleiche Randfall-Regel.
        assert!(
            denial_uncert_qualifies(100.0, 1.0, 100.0, 1.0, 1.0, 0.5),
            "Q_pool=1.0 => SE=0, aber Q gleich -> qualifiziert"
        );
    }

    // ── PREREG_denial_tiebreak.md, Abschnitt "E3b": Konfigurations-Konflikt
    // (E3 UND E3b gleichzeitig aktiv) -- reine Guard-Funktion, bewusst OHNE
    // die echten `denial_tiebreak_eps()`/`denial_uncert_z()`-OnceLocks
    // anzufassen (siehe deren Doku-Warnung vor Test-Kontamination).

    #[test]
    #[should_panic(expected = "MOSAIC_DENIAL_TIEBREAK_EPS")]
    fn denial_tiebreak_config_panics_when_both_mechanisms_are_set() {
        assert_denial_tiebreak_config_not_conflicting(0.01, 1.0);
    }

    #[test]
    fn denial_tiebreak_config_allows_either_mechanism_alone_or_neither() {
        assert_denial_tiebreak_config_not_conflicting(0.0, 0.0); // beide aus
        assert_denial_tiebreak_config_not_conflicting(0.01, 0.0); // nur E3
        assert_denial_tiebreak_config_not_conflicting(0.0, 1.0); // nur E3b
        // Kein Panic bis hierher = Testerfolg.
    }

    // ── PREREG_denial_tiebreak.md, Abschnitt "E3b": `apply_denial_tiebreak_
    // uncert_with` End-zu-End auf echten `Node`-Fixtures (Verdrahtung von
    // Besuchs-Gate + SE-Fenster + Perspektiven-Logik + Debug-Zaehler) --
    // gleiches Lock-/Reset-Muster wie die E3-Kern-Tests oben.

    /// Wie `denial_tiebreak_test_nodes`, aber mit KONFIGURIERBAREN
    /// Besuchszahlen je Kandidat (E3b braucht das Besuchs-Gate, E3 nicht --
    /// dort waren die Besuche daher auf einen festen Wert verdrahtet).
    fn denial_tiebreak_uncert_test_nodes(
        q_a: f64,
        n_a: u32,
        opp_a: f32,
        q_b: f64,
        n_b: u32,
        opp_b: f32,
    ) -> Vec<Node> {
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
        root.opp_points_forecast = Some(0.0); // Kopf-Praesenz-Check
        root.children = vec![1, 2];
        let mut child_a = gumbel_test_node(0.5, n_a, q_a * n_a as f64, 1);
        child_a.points_forecast = Some(opp_a);
        let mut child_b = gumbel_test_node(0.5, n_b, q_b * n_b as f64, 1);
        child_b.points_forecast = Some(opp_b);
        vec![root, child_a, child_b]
    }

    #[test]
    fn denial_tiebreak_uncert_z_zero_returns_baseline_unchanged_byte_identical() {
        let _guard = DENIAL_TIEBREAK_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_denial_tiebreak_stats();
        // B waere bei jedem z>0 (weites Fenster, gleiche Besuche) der Gewinner
        // (gleiches Q, viel niedrigere Gegner-Punkte) -- bei z=0.0 MUSS
        // trotzdem exakt `baseline` zurueckkommen, keine Zaehler-Buchung.
        let nodes = denial_tiebreak_uncert_test_nodes(0.6, 100, 0.5, 0.6, 100, 0.1);
        assert_eq!(apply_denial_tiebreak_uncert_with(&nodes, 1, 0.0, 0.5), 1);
        assert_eq!(denial_tiebreak_stats(), (0, 0), "z=0.0 darf die Zaehler nicht anfassen");
        reset_denial_tiebreak_stats();
    }

    #[test]
    fn denial_tiebreak_uncert_swaps_to_lower_opp_points_inside_the_se_window() {
        let _guard = DENIAL_TIEBREAK_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_denial_tiebreak_stats();
        // A (Basis): Q=0.6, N=100, Gegner-Punkte 0.5. B: Q=0.55 (innerhalb des
        // z=1.0-SE-Fensters, siehe `denial_uncert_qualifies_accepts_candidate_
        // inside_the_se_window`), N=100 (Besuchs-Gate erfuellt), Gegner-Punkte
        // 0.1 -- B muss gewinnen.
        let nodes = denial_tiebreak_uncert_test_nodes(0.6, 100, 0.5, 0.55, 100, 0.1);
        assert_eq!(apply_denial_tiebreak_uncert_with(&nodes, 1, 1.0, 0.5), 2);
        assert_eq!(denial_tiebreak_stats(), (1, 1), "ein Feuern von einer Gesamtauswertung");
        reset_denial_tiebreak_stats();
    }

    #[test]
    fn denial_tiebreak_uncert_visit_gate_excludes_low_visit_candidate() {
        let _guard = DENIAL_TIEBREAK_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_denial_tiebreak_stats();
        // B haette (gleiches Q wie A, niedrigere Gegner-Punkte) OHNE
        // Besuchs-Gate gewonnen -- aber N(B)=40 < 0.5*N(A)=50, das Gate
        // blockiert VOR dem SE-Fenster (siehe `denial_uncert_qualifies_
        // rejects_candidate_with_too_few_visits`).
        let nodes = denial_tiebreak_uncert_test_nodes(0.6, 100, 0.5, 0.6, 40, 0.1);
        assert_eq!(apply_denial_tiebreak_uncert_with(&nodes, 1, 1.0, 0.5), 1);
        assert_eq!(denial_tiebreak_stats(), (0, 1), "kein Feuern, aber EINE Gesamtauswertung");
        reset_denial_tiebreak_stats();
    }

    #[test]
    fn denial_tiebreak_uncert_missing_opp_head_is_inert_and_does_not_touch_counters() {
        let _guard = DENIAL_TIEBREAK_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_denial_tiebreak_stats();
        let mut nodes = denial_tiebreak_uncert_test_nodes(0.6, 100, 0.5, 0.55, 100, 0.1);
        nodes[0].opp_points_forecast = None; // Legacy-Netz ohne opp_points-Kopf
        assert_eq!(apply_denial_tiebreak_uncert_with(&nodes, 1, 1.0, 0.5), 1, "inert -> Basis unveraendert");
        assert_eq!(denial_tiebreak_stats(), (0, 0), "kein Kopf -> gar keine Auswertung gezaehlt");
        reset_denial_tiebreak_stats();
    }

    // ── PREREG_opponent_disruption_v2.md §5.2: Stoerfenster-Zaehlmodus ──────
    //
    // Aufbau aller drei Tests: Wurzel mit Spieler 0 am Zug, der GEGNER
    // (Spieler 1) hat eine begonnene Rot-Reihe mit 2 offenen Plaetzen
    // (akuter Bedarf Rot = 2, Blau = 0). Fabrik 1 bietet 2x Rot und 1x Blau.
    // Basiszug nimmt Blau (stoert nicht), Kandidat nimmt Rot (stoert).

    static COLOR_DENIAL_PROBE_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn probe_stone(state: &GameState, color: crate::tile::TileColor, row: i32) -> Action {
        Action::Stone(crate::moves::Move {
            take: crate::moves::TakeAction {
                source: TakeSource::SmallFactorySun,
                color,
                factory_id: Some(state.factories[0].factory_id),
                moon_order: Vec::new(),
            },
            place: crate::moves::PlaceAction { row_index: row },
        })
    }

    /// Wurzel + zwei Kinder mit identischem Q/Besuch (Fenster qualifiziert
    /// sicher), Basiszug `nodes[1]` = Blau, Kandidat `nodes[2]` = Rot in
    /// Reihe `kandidat_row`.
    fn probe_test_nodes(kandidat_row: i32) -> Vec<Node> {
        use crate::tile::TileColor::{Blau, Rot};
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
        root.state.factories[0].sun_tiles = vec![Rot, Rot, Blau];
        // Gegner (Spieler 1): begonnene Rot-Reihe der Kapazitaet 3 -> 2 offen.
        root.state.players[1].pattern_lines[2].color = Some(Rot);
        root.state.players[1].pattern_lines[2].tiles = vec![Rot];
        let basis_action = probe_stone(&root.state, Blau, 5);
        let kandidat_action = probe_stone(&root.state, Rot, kandidat_row);
        root.children = vec![1, 2];
        let mut basis = gumbel_test_node(0.5, 10, 6.0, 1); // Q = 0.6
        basis.action = Some(basis_action);
        let mut kandidat = gumbel_test_node(0.5, 10, 6.0, 1); // Q = 0.6, gleichwertig
        kandidat.action = Some(kandidat_action);
        vec![root, basis, kandidat]
    }

    #[test]
    fn color_denial_probe_z_zero_counts_nothing() {
        let _guard = COLOR_DENIAL_PROBE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_color_denial_probe_stats();
        let nodes = probe_test_nodes(5);
        color_denial_probe_with(&nodes, 1, 0.0, 0.5);
        assert_eq!(color_denial_probe_stats(), (0, 0, 0), "z=0 darf keinen Zaehler anfassen");
        reset_color_denial_probe_stats();
    }

    #[test]
    fn color_denial_probe_counts_windows_and_disruptability() {
        let _guard = COLOR_DENIAL_PROBE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_color_denial_probe_stats();
        // Kandidat legt 2x Rot in Reihe 6 (Kapazitaet 6, leer) -> kein
        // Ueberlauf, Stoerwirkung min(2, Bedarf 2) = 2 > Basis 0.
        let nodes = probe_test_nodes(5);
        color_denial_probe_with(&nodes, 1, 1.0, 0.5);
        assert_eq!(color_denial_probe_stats(), (1, 1, 1), "Fenster offen UND stoerbar");
        reset_color_denial_probe_stats();
    }

    #[test]
    fn color_denial_probe_rejects_disruption_move_that_fills_the_floor_line() {
        let _guard = COLOR_DENIAL_PROBE_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        reset_color_denial_probe_stats();
        // GEGENPROBE zum Test darueber -- einzige Aenderung: Zielreihe 1
        // (Kapazitaet 1) statt 6. Dieselben 2 Rot-Fliesen erzeugen jetzt 1
        // Ueberlauf gegen 0 des Basiszugs; der Ueberlauf-Filter (PREREG §3,
        // korrigiert in §9.6) muss den Kandidaten verwerfen. Das Fenster
        // bleibt offen -- nur `stoerbar` faellt weg.
        let nodes = probe_test_nodes(0);
        color_denial_probe_with(&nodes, 1, 1.0, 0.5);
        assert_eq!(
            color_denial_probe_stats(),
            (1, 1, 0),
            "Ueberlauf-Kandidat darf NICHT als stoerbar zaehlen"
        );
        reset_color_denial_probe_stats();
    }

    #[test]
    fn improved_policy_sums_to_one_and_matches_hand_example() {
        // Wurzel mit einem besuchten Kind (prior=0.5, Q=0.6, visits=3) und
        // zwei unbesuchten Kandidaten (prior=0.3, prior=0.2). max_N=3.
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
        root.leaf_value = [0.4, 0.6];
        let child = gumbel_test_node(0.5, 3, 1.8, 1); // Q = 1.8/3 = 0.6
        let mut nodes = vec![root, child];
        nodes[0].children.push(1);
        nodes[0].untried.push((Action::Pass, 0.3));
        nodes[0].untried.push((Action::Pass, 0.2));

        let policy = improved_policy(&nodes, 0);
        assert_eq!(policy.len(), 3);
        let total: f64 = policy.iter().sum();
        assert!((total - 1.0).abs() < 1e-9, "Policy muss zu 1.0 summieren, ist {total}");

        // Von Hand nachrechnen: max_N=3, vmix = (0.4 + 3*0.6)/(1+3) = 2.2/4 = 0.55
        let vmix_expected = (0.4 + 3.0 * 0.6) / 4.0;
        let score_child = 0.5f64.ln() + gumbel_sigma(0.6, 3);
        let score_u1 = 0.3f64.ln() + gumbel_sigma(vmix_expected, 3);
        let score_u2 = 0.2f64.ln() + gumbel_sigma(vmix_expected, 3);
        let expected = softmax_f64(&[score_child, score_u1, score_u2]);
        for (a, b) in policy.iter().zip(expected.iter()) {
            assert!((a - b).abs() < 1e-6, "policy={policy:?} expected={expected:?}");
        }
    }

    #[test]
    fn gumbel_select_child_can_pick_a_strongly_preferred_unvisited_candidate_over_existing_children() {
        // Paket 2 (mctx-treue Tiefe-≥1-Auswahl, 2026-07-22): anders als die
        // alte Auswahl (nur ueber `nodes[nid].children`, ein separater
        // Widening-Cap entschied, WANN neue Kandidaten ueberhaupt entstehen
        // duerfen) muss die Auswahl jetzt auch einen bislang UNBESUCHTEN
        // Kandidaten (hoher Prior, N=0) waehlen koennen, selbst wenn ein Kind
        // schon 200 Besuche hat -- `N(a)/(1+ΣN)` bestraft den vielbesuchten
        // Kandidaten irgendwann so stark, dass ein hochpriorisierter, nie
        // besuchter Kandidat gewinnt.
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
        root.leaf_value = [0.5, 0.5];
        let child = gumbel_test_node(0.3, 200, 100.0, 1); // Q = 100/200 = 0.5, stark besucht
        let mut nodes = vec![root, child];
        nodes[0].children.push(1);
        nodes[0].untried.push((Action::Pass, 0.65)); // deutlich hoeherer Prior, N=0

        let idx = gumbel_select_child(&nodes, 0, &SearchConfig::from_env());
        assert_eq!(
            idx, 1,
            "Kombi-Index 1 (= der einzige untried-Kandidat, nach 1 Kind) haette gewaehlt werden muessen, war {idx}"
        );
    }

    /// PREREG_agent_encapsulation.md par.4 Punkt 4 (Pilot-Migration): der
    /// KRONZEUGE-Test, der mit dem alten prozessweiten OnceLock unmoeglich
    /// war (siehe Kommentar an `read_f64_env_implicit_minimax_a_default_and_
    /// parsing` oben) -- ZWEI `SearchConfig`-Werte mit unterschiedlichem
    /// `implicit_minimax_alpha` liefern im SELBEN Prozess, auf DEMSELBEN
    /// Knotensatz, unterschiedliche `gumbel_select_child`-Ergebnisse. Baut
    /// eine Situation, in der die Implicit-Minimax-Beimischung tatsaechlich
    /// etwas aendert: ein besuchtes Kind mit hohem `value/visits`, aber
    /// niedrigem `im_value` (die Minimax-Rueckpropagation "weiss" bereits,
    /// dass der Zweig fuer den Zieher schlecht endet) -- bei `alpha=0` zaehlt
    /// nur `value/visits`, bei hohem `alpha` dominiert `im_value`.
    #[test]
    fn search_config_with_different_alpha_in_same_process_yields_different_selection() {
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
        root.leaf_value = [0.5, 0.5];
        // Kind A: hoher MC-Q (0.9), aber niedriger im_value (0.1) -- Minimax
        // hat den Zweig schon als schlecht erkannt.
        let mut child_a = gumbel_test_node(0.5, 10, 9.0, 1); // Q = 9/10 = 0.9
        child_a.im_value = [0.1, 0.9];
        // Kind B: niedriger MC-Q (0.5), aber hoher im_value (0.9).
        let mut child_b = gumbel_test_node(0.5, 10, 5.0, 1); // Q = 5/10 = 0.5
        child_b.im_value = [0.9, 0.1];
        let mut nodes = vec![root, child_a, child_b];
        nodes[0].children.push(1);
        nodes[0].children.push(2);

        let cfg_off = SearchConfig { implicit_minimax_alpha: 0.0, ..search_config_off() };
        let cfg_on = SearchConfig { implicit_minimax_alpha: 1.0, ..search_config_off() };
        let idx_off = gumbel_select_child(&nodes, 0, &cfg_off);
        let idx_on = gumbel_select_child(&nodes, 0, &cfg_on);
        assert_ne!(
            idx_off, idx_on,
            "zwei SearchConfig-Werte im selben Prozess muessen unterschiedliche Selektion ergeben \
             (idx_off={idx_off} idx_on={idx_on}) -- genau das war mit dem alten OnceLock nicht pruefbar"
        );
    }

    // `SearchConfig::from_env()` liest den ECHTEN Produktions-Env-Namen
    // (`MOSAIC_IMPLICIT_MINIMAX_A`, anders als `read_f64_env_*`-Tests, die
    // bewusst synthetische Namen nutzen) UND cacht NICHTS mehr (siehe
    // `SearchConfig::from_env`-Doku) -- ein Mutex serialisiert die beiden
    // folgenden Tests untereinander, gleiches Kompromiss-Muster wie
    // `DENIAL_TIEBREAK_TEST_LOCK`/`AGGRESSION_TEST_LOCK`.
    static SEARCH_CONFIG_ENV_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// Alle Knoepfe aus, env-unabhaengig (Bestandsverhalten) -- fuer Tests,
    /// die eine Config brauchen, ohne die Umgebung zu lesen.
    fn search_config_off() -> SearchConfig {
        SearchConfig {
            implicit_minimax_alpha: 0.0,
            long_row_init_shaping_w: 0.0,
            score_utility_c: 0.0,
            score_utility_b: SCORE_UTILITY_B_DEFAULT,
            score_utility_root_margin: None,
            envelope_search_c: 0.0,
            envelope_tiling_w: 0.0,
            envelope_profile: crate::envelope::ENVELOPE_PROFILE_DEFAULT,
            envelope_tiling_value_w: 0.0,
            envelope_projection_mode: 0,
            envelope_flush_w: 0.0,
            envelope_hull_form: 1,
            special_row6_w: 0.0,
            dead_cell_w: 0.0,
            out_wild_w: 0.0,
            round_est_c: 0.0,
            round_est_b_profile: ROUND_EST_B_PROFILE_DEFAULT,
            special_unlock_w: 0.0,
            special_unlock_beta: SPECIAL_UNLOCK_BETA_DEFAULT,
            return_order_mode: 0,
            start_by_search: 0,
            // AUSNAHME von "nichts ist an": der BESTAND dieses Knopfs IST
            // der eingeschaltete Zustand (PREREG_moon_stack_order.md par.4,
            // Fan-out seit 2026-07-01 ohne Knopf). `0` waere hier eine
            // Verhaltensaenderung, kein Nullpunkt.
            moon_order_variants: MOON_ORDER_VARIANTS_DEFAULT,
            // Wird bei `moon_order_variants != 2` nie gelesen; der Default
            // steht hier trotzdem, damit der Helfer die Umgebung nicht
            // braucht.
            moon_order_search_sims: MOON_ORDER_SEARCH_SIMS_DEFAULT,
            moon_order_search_scale: MOON_ORDER_SEARCH_SCALE_DEFAULT,
            tau_tiebreak_q: TAU_TIEBREAK_Q_DEFAULT,
            round_transition_leaf: ROUND_TRANSITION_LEAF_DEFAULT,
            round_transition_leaf_ctx: None,
            // ZWEITE AUSNAHME von "nichts ist an" (wie `moon_order_variants`
            // darueber): der BESTAND dieses Knopfs IST der eingeschaltete
            // Zustand (par.16.10, bis 2026-09-17 die Konstante
            // `NET_TILING_TIEBREAK_ENABLED = true`). `0` waere hier eine
            // Verhaltensaenderung, kein Nullpunkt.
            net_tiling_tiebreak: crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT,
            // E1 aus = zwei Vorwaertspaesse, Bestand.
            single_pass_other_val: SINGLE_PASS_OTHER_VAL_DEFAULT,
            // DRITTE AUSNAHME von "nichts ist an": der Bestand des
            // Runde-5-Schalters ist der Loeser (an), `false` waere hier eine
            // Verhaltensaenderung.
            r5_net_solver: crate::round5::NET_SOLVER_DEFAULT,
            // Loeser-Bauform und -Budget (par.5a): Bestand, als Konstanten
            // statt Env-Getter, aus demselben Grund wie die Stilmittel unten.
            r5_solver_iterative: crate::round5::SOLVER_ITERATIVE_DEFAULT,
            r5_solver_node_budget: crate::round5::NODE_BUDGET,
            // par.5b: Bestand = Sims der Partie auch in Runde 5.
            r5_net_sims: None,
            round_net_sims: None,
            node_kind_net_sims: None,
            tiling_value_select: false,
            floor_shaping_w: FLOOR_SHAPING_WEIGHT,
            // PREREG_tree_reuse.md: Bestand = kein Halten des Baums.
            tree_reuse: false,
            // Default (an) als Konstante statt Env-Getter, gleiche Begruendung
            // wie bei den Stilmitteln unten; bei `tree_reuse: false` darueber
            // wirkungslos, die Konfiguration bleibt also "nichts ist an".
            tree_reuse_round5: TREE_REUSE_ROUND5_DEFAULT,
            heuristic_variant: crate::mcts::HeuristicVariant::Hv1,
            // Stilmittel (Schritt 1b) ebenfalls AUS. Bewusst LITERALE statt
            // der Env-Getter: dieser Helfer beschreibt eine Konfiguration, in
            // der nichts an ist, und darf nicht von der Umgebung abhaengen.
            sims: None,
            root_noise: None,
            action_temp: 0,
            tau_argmax_from_move: 0,
            deviate_prob: 0.0,
            deviate_candidates: 6,
            // Klasse S: Bestand (kein Seiten-Blend).
            aggr_w: None,
            aggr_lambda: None,
            aggr_player: None,
            aggr_eps: None,
            // Klasse W: Bestand (kein Zufallsknoten).
            dome_dice_side: None,
            dome_dice_last_round: None,
        }
    }

    // ── Langreihen-Initiierungs-Additiv (PREREG_long_row_payoff.md par.3/B1) ──

    /// `long_rows_started` ist eine STUFENFUNKTION: ein Stein zaehlt genauso
    /// wie eine fast volle Reihe. Genau das unterscheidet den Term vom
    /// urspruenglich entworfenen Fortschritts-Term -- par.2a hat gemessen,
    /// dass die Luecke im BEGINNEN sitzt, nicht im Fuellen.
    #[test]
    fn long_rows_started_is_a_step_function_not_a_ramp() {
        use crate::tile::TileColor;
        let mut p = crate::board::PlayerBoard::new(0, "P");
        assert_eq!(long_rows_started(&p), 0.0, "leeres Brett: keine begonnene lange Reihe");

        // EIN Stein in Musterreihe 5 (Index 4).
        p.pattern_lines[4].tiles.push(TileColor::Rot);
        assert_eq!(long_rows_started(&p), 1.0);

        // Dieselbe Reihe fast voll -> UNVERAENDERT 1.0 (kein Rampenanteil).
        for _ in 0..3 {
            p.pattern_lines[4].tiles.push(TileColor::Rot);
        }
        assert_eq!(
            long_rows_started(&p), 1.0,
            "Fuellstand darf den Term NICHT bewegen -- sonst waere es der              verworfene Fortschritts-Term"
        );

        // Zweite lange Reihe (Index 5) begonnen -> 2.0.
        p.pattern_lines[5].tiles.push(TileColor::Blau);
        assert_eq!(long_rows_started(&p), 2.0);

        // Kurze Reihen zaehlen NICHT mit.
        p.pattern_lines[0].tiles.push(TileColor::Gelb);
        p.pattern_lines[2].tiles.push(TileColor::Gelb);
        assert_eq!(long_rows_started(&p), 2.0, "nur Musterreihe 5/6 zaehlen");
    }

    /// Der Term ist NULLSUMMEN: `delta(ego=1) == -delta(ego=0)`. Darauf
    /// stuetzt sich die Anwendungsstelle, die nur EIN `tanh` rechnet und das
    /// Ergebnis negiert (IEEE754-Negation ist exakt).
    #[test]
    fn long_row_init_delta_is_zero_sum_between_egos() {
        use crate::tile::TileColor;
        let mut state = crate::game::Game::start(
            ["A".into(), "B".into()], 0, vec![0, 1, 2], &mut rand::rngs::StdRng::seed_from_u64(7),
        ).state;
        state.players[0].pattern_lines[4].tiles.push(TileColor::Rot);
        state.players[0].pattern_lines[5].tiles.push(TileColor::Rot);
        let d0 = long_row_init_delta(&state, 0);
        let d1 = long_row_init_delta(&state, 1);
        assert_eq!(d0, 2.0 / LONG_ROW_INIT_SHAPING_SCALE);
        assert_eq!(d1, -d0, "Nullsummen-Eigenschaft haelt");
    }

    /// Die Skala ist bewusst 10 und NICHT 50: der maximale Blattwert-Shift
    /// soll dem Floor-Term entsprechen (PREREG_floor_shaping_scale.md par.2).
    /// Bricht dieser Test, wurde die Konstante geaendert, ohne die
    /// Begruendung nachzuziehen.
    #[test]
    fn long_row_init_scale_matches_floor_term_shift_magnitude() {
        let max_arg = 2.0 / LONG_ROW_INIT_SHAPING_SCALE;
        let shift = 0.3 * max_arg.tanh();
        let floor_max_shift = 0.3 * (10.0f64 / FLOOR_SHAPING_SCALE).tanh();
        assert!(
            (shift - floor_max_shift).abs() < 1e-9,
            "max. Shift {shift} soll dem Floor-Term {floor_max_shift} entsprechen"
        );
    }

    /// Abnahme (a): Default-Pfad -- `MOSAIC_IMPLICIT_MINIMAX_A` ungesetzt
    /// ergibt `alpha=0.0`.
    #[test]
    fn search_config_from_env_defaults_to_zero_alpha() {
        let _guard = SEARCH_CONFIG_ENV_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        std::env::remove_var("MOSAIC_IMPLICIT_MINIMAX_A");
        let cfg = SearchConfig::from_env();
        assert_eq!(cfg.implicit_minimax_alpha, 0.0);
    }

    /// `from_env()` liest wirklich frisch (kein Cache) -- gesetzter Knopf
    /// wirkt sofort, im selben Prozess.
    #[test]
    fn search_config_from_env_reads_set_value() {
        let _guard = SEARCH_CONFIG_ENV_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let name = "MOSAIC_IMPLICIT_MINIMAX_A";
        let prev = std::env::var(name).ok();
        std::env::set_var(name, "0.3");
        let cfg = SearchConfig::from_env();
        assert_eq!(cfg.implicit_minimax_alpha, 0.3);
        match prev {
            Some(v) => std::env::set_var(name, v),
            None => std::env::remove_var(name),
        }
    }

    /// Eine Spec, die eine NICHT MEHR SPIELBARE Variante verlangt, muss hart
    /// scheitern. Das ist dieselbe Zusage wie vorher, nur unter neuer Lage:
    /// bis zum 2026-08-26 hiess sie "die Spec muss ANKOMMEN" (Anlass: ein
    /// Erzeugerlauf, dessen Aufruf `hv2` nicht mitnahm, worauf der Default
    /// `hv1` still einsprang und ein falscher Befund entstand). Seit B4a gibt
    /// es den zweiten Zweig nicht mehr -- ein stilles Durchwinken als `hv1`
    /// waere GENAU derselbe Fehler, nur an einer neuen Stelle.
    ///
    /// Das Artefakt selbst bleibt lauffaehig: es bringt sein eigenes Wheel
    /// mit (`models/frozen_heuristics/hv2_generator/`).
    #[test]
    fn search_config_from_spec_file_rejects_hv2_variant() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_hv2_{}.json", std::process::id()));
        std::fs::write(&path, r#"{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv2"}"#).unwrap();
        let result = SearchConfig::from_spec_file(path.to_str().unwrap());
        assert!(result.is_err(), "eine hv2-Spec darf in diesem Build NICHT still als hv1 laufen");
        let msg = result.unwrap_err();
        assert!(msg.contains("nicht mehr spielbar"), "Fehlermeldung muss den Grund nennen: {msg}");
        assert!(msg.contains("mitgelieferten Wheel"), "Fehlermeldung muss den Ausweg nennen: {msg}");
        assert!(msg.contains("hv3"), "Fehlermeldung muss auf den heutigen Nachbau zeigen: {msg}");
        std::fs::remove_file(&path).ok();
    }

    /// Gegenprobe zur Abweisung oben: `hv3` -- das hv2-Rezept auf dem
    /// HEUTIGEN Motor (`heuristic_v3.rs`/`plate_builder_v3.rs`, mit
    /// Phantom-Abzug A2) -- wird angenommen UND landet als solche in der
    /// Config. Ein stilles Durchwinken als `hv1` waere hier derselbe Fehler
    /// wie 2026-08-26, nur mit umgekehrtem Vorzeichen.
    #[test]
    fn search_config_from_spec_file_accepts_hv3() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_hv3_{}.json", std::process::id()));
        std::fs::write(&path, r#"{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv3"}"#).unwrap();
        let result = SearchConfig::from_spec_file(path.to_str().unwrap());
        std::fs::remove_file(&path).ok();
        let cfg = result.expect("hv3 muss angenommen werden");
        assert_eq!(cfg.heuristic_variant, crate::mcts::HeuristicVariant::Hv3);
        assert!(cfg.heuristic_variant.is_hv3());
    }

    // ── Variante B des Rundenuebergangs (PREREG_round_transition_search_
    // sampling.md par.9/par.10, Knopf MOSAIC_ROUND_TRANSITION_LEAF) ───────────

    /// Spec-Minimalrumpf der Tests unten: genau die PFLICHTFELDER. Alles
    /// Optionale fehlt absichtlich -- so prueft jeder Test mit, dass eine Spec
    /// ohne das neue Feld weiter laedt.
    const SPEC_MIN_FIELDS: &str = r#""implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv1""#;

    /// Eine Spec OHNE `round_transition_leaf` laedt weiter und beschreibt den
    /// Bestand (Default 0) -- die Zusage, an der die eingefrorenen Artefakte
    /// haengen. Mit dem Feld kommt der Wert an; ein anderer Wert als 0/1 ist ein
    /// harter Fehler (kein stilles Durchwinken, gleiche Disziplin wie bei
    /// `envelope_hull_form`).
    #[test]
    fn search_config_spec_round_transition_leaf_is_optional_and_validated() {
        let dir = std::env::temp_dir();
        let write = |tag: &str, extra: &str| {
            let path = dir.join(format!("mosaic_test_spec_rtleaf_{tag}_{}.json", std::process::id()));
            std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
            path
        };
        let p_missing = write("missing", "");
        let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap())
            .expect("eine Spec ohne das Feld muss weiter laden");
        std::fs::remove_file(&p_missing).ok();
        assert_eq!(cfg.round_transition_leaf, ROUND_TRANSITION_LEAF_DEFAULT);
        assert_eq!(cfg.round_transition_leaf, 0, "der Default IST der Bestand");
        assert!(cfg.round_transition_leaf_ctx.is_none(), "der Kontext kommt nie aus der Spec");

        let p_on = write("on", r#", "round_transition_leaf": 1"#);
        let cfg_on = SearchConfig::from_spec_file(p_on.to_str().unwrap()).expect("1 ist gueltig");
        std::fs::remove_file(&p_on).ok();
        assert_eq!(cfg_on.round_transition_leaf, ROUND_TRANSITION_LEAF_ON);

        let p_bad = write("bad", r#", "round_transition_leaf": 2"#);
        let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap())
            .expect_err("2 muss hart abgewiesen werden");
        std::fs::remove_file(&p_bad).ok();
        assert!(msg.contains("round_transition_leaf"), "Fehlermeldung nennt das Feld: {msg}");
    }

    /// par.5e1 (`PREREG_asymmetric_selfplay.md`): eine Spec OHNE
    /// `tau_tiebreak_q` laedt weiter und nimmt den Env-Default, im Testprozess
    /// (ohne `MOSAIC_TAU_TIEBREAK_Q`) also den Bestand 0; 1 und 2 kommen an;
    /// 3, 1.5 und Text sind harte Fehler.
    #[test]
    fn search_config_spec_tau_tiebreak_q_is_optional_and_validated() {
        let dir = std::env::temp_dir();
        let write = |tag: &str, extra: &str| {
            let path = dir.join(format!("mosaic_test_spec_tautb_{tag}_{}.json", std::process::id()));
            std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
            path
        };
        let p_missing = write("missing", "");
        let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap())
            .expect("eine Spec ohne das Feld muss weiter laden");
        std::fs::remove_file(&p_missing).ok();
        assert_eq!(cfg.tau_tiebreak_q, TAU_TIEBREAK_Q_DEFAULT);
        assert_eq!(cfg.tau_tiebreak_q, 0, "der Default IST der Bestand");
        for (tag, v) in [("one", TAU_TIEBREAK_Q_VISITS_THEN_Q), ("two", TAU_TIEBREAK_Q_SURVIVORS)] {
            let p = write(tag, &format!(r#", "tau_tiebreak_q": {v}"#));
            let c = SearchConfig::from_spec_file(p.to_str().unwrap()).expect("1 und 2 sind gueltig");
            std::fs::remove_file(&p).ok();
            assert_eq!(c.tau_tiebreak_q, v);
        }
        for (tag, extra) in [
            ("three", r#", "tau_tiebreak_q": 3"#),
            ("frac", r#", "tau_tiebreak_q": 1.5"#),
            ("text", r#", "tau_tiebreak_q": "x""#),
        ] {
            let p = write(tag, extra);
            let msg = SearchConfig::from_spec_file(p.to_str().unwrap()).expect_err("muss hart abgewiesen werden");
            std::fs::remove_file(&p).ok();
            assert!(msg.contains("tau_tiebreak_q"), "Fehlermeldung nennt das Feld: {msg}");
        }
    }

    /// Env-Text des Knopfs: 0/1/2 (auch mit Leerraum), leer = Default, alles
    /// andere ungueltig (der Leser faellt dann mit Warnung auf 0 zurueck).
    #[test]
    fn tau_tiebreak_q_env_text_is_sanitized() {
        assert_eq!(sanitize_tau_tiebreak_q(""), Some(0));
        assert_eq!(sanitize_tau_tiebreak_q(" 0 "), Some(0));
        assert_eq!(sanitize_tau_tiebreak_q("1"), Some(1));
        assert_eq!(sanitize_tau_tiebreak_q("2"), Some(2));
        assert_eq!(sanitize_tau_tiebreak_q("3"), None);
        assert_eq!(sanitize_tau_tiebreak_q("-1"), None);
        assert_eq!(sanitize_tau_tiebreak_q("1.0"), None);
        assert_eq!(sanitize_tau_tiebreak_q("ja"), None);
    }

    /// Tor (c) des Knopf-Auftrags zu `net_tiling_tiebreak`
    /// (`PREREG_round_transition_search_sampling.md` par.16.10/16.11): eine Spec
    /// OHNE das Feld laedt weiter und beschreibt den BESTAND -- und der ist hier
    /// die `1`, nicht die `0` (umgekehrte Polung gegenueber den Nachbarn, bis
    /// 2026-09-17 war es die harte Konstante `NET_TILING_TIEBREAK_ENABLED =
    /// true`). `0` kommt an, `2` und `"x"` sind harte Fehler.
    #[test]
    fn search_config_spec_net_tiling_tiebreak_is_optional_and_validated() {
        use crate::tiling_solver::{NET_TILING_TIEBREAK_DEFAULT, NET_TILING_TIEBREAK_OFF};
        let dir = std::env::temp_dir();
        let write = |tag: &str, extra: &str| {
            let path = dir.join(format!("mosaic_test_spec_tiebreak_{tag}_{}.json", std::process::id()));
            std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
            path
        };
        let p_missing = write("missing", "");
        let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap())
            .expect("eine Spec ohne das Feld muss weiter laden");
        std::fs::remove_file(&p_missing).ok();
        assert_eq!(cfg.net_tiling_tiebreak, NET_TILING_TIEBREAK_DEFAULT);
        assert_eq!(cfg.net_tiling_tiebreak, 1, "der Default IST der Bestand (Zweig AN)");

        let p_off = write("off", r#", "net_tiling_tiebreak": 0"#);
        let cfg_off = SearchConfig::from_spec_file(p_off.to_str().unwrap()).expect("0 ist gueltig");
        std::fs::remove_file(&p_off).ok();
        assert_eq!(cfg_off.net_tiling_tiebreak, NET_TILING_TIEBREAK_OFF);

        for (tag, extra) in [
            ("zwei", r#", "net_tiling_tiebreak": 2"#),
            ("text", r#", "net_tiling_tiebreak": "x""#),
        ] {
            let p_bad = write(tag, extra);
            let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap())
                .expect_err("ungueltiger Wert muss hart abgewiesen werden");
            std::fs::remove_file(&p_bad).ok();
            assert!(
                msg.contains("net_tiling_tiebreak"),
                "Fehlermeldung nennt das Feld ({tag}): {msg}"
            );
        }
    }

    /// par.4f Arm H2 (`PREREG_entity_search_generations.md`): `floor_shaping_w`
    /// ist optional; fehlt es, gilt der Env-Wert (`floor_shaping_weight`, ohne
    /// gesetzte Variable `FLOOR_SHAPING_WEIGHT`), bitgleich zu `from_env`.
    /// `0` und `0.6` kommen an, negative Werte und Text sind harte Fehler.
    #[test]
    fn search_config_spec_floor_shaping_w_is_optional_and_validated() {
        assert_eq!(SearchConfig::from_env().floor_shaping_w.to_bits(), floor_shaping_weight().to_bits());
        let dir = std::env::temp_dir();
        let write = |tag: &str, extra: &str| {
            let path = dir.join(format!("mosaic_test_spec_fsw_{tag}_{}.json", std::process::id()));
            std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
            path
        };
        let p_missing = write("missing", "");
        let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap()).expect("ohne Feld laedt");
        std::fs::remove_file(&p_missing).ok();
        assert_eq!(cfg.floor_shaping_w.to_bits(), floor_shaping_weight().to_bits(), "ohne Feld Env-Wert");
        for (tag, extra, want) in [
            ("null", r#", "floor_shaping_w": 0"#, 0.0),
            ("hoch", r#", "floor_shaping_w": 0.6"#, 0.6),
        ] {
            let p = write(tag, extra);
            let c = SearchConfig::from_spec_file(p.to_str().unwrap()).expect("gueltiger Wert");
            std::fs::remove_file(&p).ok();
            assert_eq!(c.floor_shaping_w, want, "{tag}");
        }
        for (tag, extra) in [
            ("neg", r#", "floor_shaping_w": -0.1"#),
            ("text", r#", "floor_shaping_w": "x""#),
        ] {
            let p_bad = write(tag, extra);
            let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap())
                .expect_err("ungueltiger Wert muss hart abgewiesen werden");
            std::fs::remove_file(&p_bad).ok();
            assert!(msg.contains("floor_shaping_w"), "Fehlermeldung nennt das Feld ({tag}): {msg}");
        }
    }

    /// par.4i S0 (`PREREG_entity_search_generations.md`): `tiling_value_select`
    /// ist optional, fehlt es, gilt der Bestand (`false`, wie `from_env` und
    /// `default`); `1` kommt an, `2`, `0.5` und `"x"` sind harte Fehler.
    #[test]
    fn search_config_spec_tiling_value_select_is_optional_and_validated() {
        assert!(!SearchConfig::from_env().tiling_value_select, "kein Env-Knopf, Bestand aus");
        let dir = std::env::temp_dir();
        let write = |tag: &str, extra: &str| {
            let path = dir.join(format!("mosaic_test_spec_tvs_{tag}_{}.json", std::process::id()));
            std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
            path
        };
        let p_missing = write("missing", "");
        let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap()).expect("ohne Feld laedt");
        std::fs::remove_file(&p_missing).ok();
        assert!(!cfg.tiling_value_select, "ohne Feld Bestand");
        let p_on = write("on", r#", "tiling_value_select": 1"#);
        let cfg_on = SearchConfig::from_spec_file(p_on.to_str().unwrap()).expect("1 ist gueltig");
        std::fs::remove_file(&p_on).ok();
        assert!(cfg_on.tiling_value_select);
        let p_off = write("off", r#", "tiling_value_select": 0"#);
        let cfg_off = SearchConfig::from_spec_file(p_off.to_str().unwrap()).expect("0 ist gueltig");
        std::fs::remove_file(&p_off).ok();
        assert!(!cfg_off.tiling_value_select);
        for (tag, extra) in [
            ("zwei", r#", "tiling_value_select": 2"#),
            ("halb", r#", "tiling_value_select": 0.5"#),
            ("text", r#", "tiling_value_select": "x""#),
        ] {
            let p_bad = write(tag, extra);
            let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap()).expect_err("hart abweisen");
            std::fs::remove_file(&p_bad).ok();
            assert!(msg.contains("tiling_value_select"), "Fehlermeldung nennt das Feld ({tag}): {msg}");
        }
    }

    // ── E1 Einpass-Konsum (PREREG_evaluator_pretests.md par.5a) und
    // Runde-5-Schalter je Seite (PREREG_r5_net_vs_solver.md par.2) ──────────

    /// Die Bestandswerte beider Knoepfe: E1 aus (zwei Paesse, wie die
    /// abgeloeste Konstante), Runde-5-Loeser an. `search_config_off` traegt
    /// genau diese Werte -- sonst waeren alle Paritaetstests, die ihn benutzen,
    /// still auf einen anderen Pfad gewandert.
    #[test]
    fn single_pass_and_r5_defaults_are_the_stock_behaviour() {
        assert!(!SINGLE_PASS_OTHER_VAL_DEFAULT);
        assert_eq!(MIRROR_OTHER_VAL, SINGLE_PASS_OTHER_VAL_DEFAULT, "Alias darf nicht driften");
        assert!(crate::round5::NET_SOLVER_DEFAULT);
        let off = search_config_off();
        assert!(!off.single_pass_other_val);
        assert!(off.r5_net_solver);
    }

    /// Beide Spec-Felder sind OPTIONAL. Fehlen sie, gilt der Env-Default (hier:
    /// die Getter, die auch `from_env` liest); 0 und 1 kommen an; 2, Text und
    /// JSON-Bool sind harte Fehler (JSON-Bool, weil `spec_env.py` daraus
    /// "True"/"False" machen wuerde, siehe Kommentar in `from_spec_file`).
    #[test]
    fn search_config_spec_single_pass_and_r5_fields_are_optional_and_validated() {
        let dir = std::env::temp_dir();
        let write = |tag: &str, extra: &str| {
            let path = dir.join(format!("mosaic_test_spec_e1r5_{tag}_{}.json", std::process::id()));
            std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
            path
        };
        let p_missing = write("missing", "");
        let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap())
            .expect("eine Spec ohne die Felder muss weiter laden");
        std::fs::remove_file(&p_missing).ok();
        assert_eq!(cfg.single_pass_other_val, single_pass_other_val_env());
        assert_eq!(cfg.r5_net_solver, crate::round5::net_solver_enabled());

        let p_set = write("set", r#", "single_pass_other_val": 1, "r5_net_solver": 0"#);
        let cfg_set = SearchConfig::from_spec_file(p_set.to_str().unwrap()).expect("1 und 0 sind gueltig");
        std::fs::remove_file(&p_set).ok();
        assert!(cfg_set.single_pass_other_val);
        assert!(!cfg_set.r5_net_solver);

        let p_rev = write("rev", r#", "single_pass_other_val": 0, "r5_net_solver": 1"#);
        let cfg_rev = SearchConfig::from_spec_file(p_rev.to_str().unwrap()).expect("0 und 1 sind gueltig");
        std::fs::remove_file(&p_rev).ok();
        assert!(!cfg_rev.single_pass_other_val);
        assert!(cfg_rev.r5_net_solver);

        for field in ["single_pass_other_val", "r5_net_solver"] {
            for (tag, value) in [("zwei", "2"), ("text", r#""x""#), ("bool", "true")] {
                let p_bad = write(&format!("{field}_{tag}"), &format!(r#", "{field}": {value}"#));
                let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap())
                    .expect_err("ungueltiger Wert muss hart abgewiesen werden");
                std::fs::remove_file(&p_bad).ok();
                assert!(msg.contains(field), "Fehlermeldung nennt das Feld ({field}/{tag}): {msg}");
            }
        }
    }

    /// `PREREG_r5_net_vs_solver.md` par.5a: Bauform und Budget des
    /// Runde-5-Loesers je Seite. Beide OPTIONAL; fehlen sie, gelten die
    /// Env-Defaults (also bei ungesetzter Umgebung der Bestand: aus, 200).
    /// Gesetzt kommen sie an; ungueltige Werte sind harte Fehler.
    #[test]
    fn search_config_spec_r5_solver_fields_are_optional_and_validated() {
        assert!(!search_config_off().r5_solver_iterative);
        assert_eq!(search_config_off().r5_solver_node_budget, crate::round5::NODE_BUDGET);
        let dir = std::env::temp_dir();
        let write = |tag: &str, extra: &str| {
            let path = dir.join(format!("mosaic_test_spec_r5it_{tag}_{}.json", std::process::id()));
            std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
            path
        };
        let p_missing = write("missing", "");
        let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap())
            .expect("eine Spec ohne die Felder muss weiter laden");
        std::fs::remove_file(&p_missing).ok();
        assert_eq!(cfg.r5_solver_iterative, crate::round5::solver_iterative_env());
        assert_eq!(cfg.r5_solver_node_budget, crate::round5::node_budget());

        let p_set = write("set", r#", "r5_solver_iterative": 1, "r5_solver_node_budget": 2000"#);
        let cfg_set = SearchConfig::from_spec_file(p_set.to_str().unwrap()).expect("gueltige Werte");
        std::fs::remove_file(&p_set).ok();
        assert!(cfg_set.r5_solver_iterative);
        assert_eq!(cfg_set.r5_solver_node_budget, 2000);

        let bad = [
            ("r5_solver_iterative", "2"),
            ("r5_solver_iterative", "true"),
            ("r5_solver_node_budget", "0"),
            ("r5_solver_node_budget", "1.5"),
            ("r5_solver_node_budget", r#""2000""#),
        ];
        for (k, (field, value)) in bad.iter().enumerate() {
            let p_bad = write(&format!("bad{k}"), &format!(r#", "{field}": {value}"#));
            let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap())
                .expect_err("ungueltiger Wert muss hart abgewiesen werden");
            std::fs::remove_file(&p_bad).ok();
            assert!(msg.contains(field), "Fehlermeldung nennt das Feld ({field}={value}): {msg}");
        }
    }

    #[test]
    fn single_pass_split_warns_only_on_mismatch() {
        // Code-Review 2026-10-02 Befund 22c.
        assert!(single_pass_split_warning(true, true).is_none());
        assert!(single_pass_split_warning(false, false).is_none());
        assert!(single_pass_split_warning(true, false).is_some());
        assert!(single_pass_split_warning(false, true).is_some());
    }

    #[test]
    fn r5_net_sims_with_solver_on_warns_but_loads() {
        // Code-Review 2026-10-02 Befund 22a: Warntext nur, wenn das Feld
        // gesetzt UND der Loeser an ist; geladen wird die Spec trotzdem.
        assert!(r5_net_sims_ineffective_warning("x", Some(400), true).is_some());
        assert!(r5_net_sims_ineffective_warning("x", Some(400), false).is_none());
        assert!(r5_net_sims_ineffective_warning("x", None, true).is_none());
        let path = std::env::temp_dir()
            .join(format!("mosaic_test_spec_r5sims_solver_on_{}.json", std::process::id()));
        std::fs::write(&path, format!(r#"{{{SPEC_MIN_FIELDS}, "r5_net_solver": 1, "r5_net_sims": 400}}"#))
            .unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("Spec laedt weiter");
        std::fs::remove_file(&path).ok();
        assert!(cfg.r5_net_solver);
        assert_eq!(cfg.r5_net_sims, Some(400));
    }

    /// `PREREG_r5_net_vs_solver.md` par.5b: `r5_net_sims` ist OPTIONAL (fehlt
    /// es, bleibt es `None` = Bestand, unabhaengig von der Umgebung, weil es
    /// keinen Env-Knopf hat), gesetzt kommt es an, ungueltige Werte sind harte
    /// Fehler.
    #[test]
    fn search_config_spec_r5_net_sims_is_optional_and_validated() {
        let dir = std::env::temp_dir();
        let write = |tag: &str, extra: &str| {
            let path = dir.join(format!("mosaic_test_spec_r5sims_{tag}_{}.json", std::process::id()));
            std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
            path
        };
        let p_missing = write("missing", "");
        let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap())
            .expect("eine Spec ohne das Feld muss weiter laden");
        std::fs::remove_file(&p_missing).ok();
        assert_eq!(cfg.r5_net_sims, None);
        assert_eq!(SearchConfig::from_env().r5_net_sims, None, "kein Env-Knopf");

        let p_set = write("set", r#", "r5_net_solver": 0, "r5_net_sims": 400"#);
        let cfg_set = SearchConfig::from_spec_file(p_set.to_str().unwrap()).expect("gueltiger Wert");
        std::fs::remove_file(&p_set).ok();
        assert_eq!(cfg_set.r5_net_sims, Some(400));

        for (k, value) in ["0", "1.5", r#""400""#, "true"].iter().enumerate() {
            let p_bad = write(&format!("bad{k}"), &format!(r#", "r5_net_sims": {value}"#));
            let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap())
                .expect_err("ungueltiger Wert muss hart abgewiesen werden");
            std::fs::remove_file(&p_bad).ok();
            assert!(msg.contains("r5_net_sims"), "Fehlermeldung nennt das Feld ({value}): {msg}");
        }
    }

    /// E1: bei `single_pass_other_val = true` laeuft an KEINER Blattstelle ein
    /// geflippter zweiter Pass (`net_leaf_eval_with`, `make_node`, gebuendelte
    /// Wurzel-Expansion), und der Blattwert ist per Konstruktion eine
    /// Nullsumme `v0 + v1 == 1`. Bei `false` (Bestand) laeuft er je Blatt.
    /// Der Mover-Wert ist in beiden Modi derselbe Pass (Toleranz wie
    /// `eval_pair` gegen zwei Einzelaufrufe, 1e-5).
    #[test]
    fn single_pass_leaf_skips_the_flipped_pass_and_is_zero_sum() {
        let net = load_test_net();
        let mut rng = StdRng::seed_from_u64(20260926);
        let off = search_config_off();
        let on = SearchConfig { single_pass_other_val: true, ..search_config_off() };
        let mut checked = 0usize;
        for gi in 0..8u64 {
            let Some(state) = random_drafting_state(gi, 12, &mut rng) else { continue };
            let cp = state.current_player;

            take_other_pass_calls();
            let v_on = net_leaf_eval_with(&net, &state, true);
            assert_eq!(take_other_pass_calls(), 0, "Spiel {gi}: Einpass darf keinen zweiten Pass rechnen");
            assert!((v_on[0] + v_on[1] - 1.0).abs() < 1e-12, "Spiel {gi}: v0 + v1 != 1: {v_on:?}");

            let v_off = net_leaf_eval_with(&net, &state, false);
            assert_eq!(take_other_pass_calls(), 1, "Spiel {gi}: Bestand rechnet genau einen geflippten Pass");
            assert!(
                (v_on[cp] - v_off[cp]).abs() < 1e-5,
                "Spiel {gi}: Mover-Wert muss in beiden Modi derselbe sein: {v_on:?} gegen {v_off:?}"
            );

            let mut r_on = StdRng::seed_from_u64(gi);
            let _ = make_node(&net, None, state.clone(), None, None, None, 0.0, cp, &mut r_on, &on);
            assert_eq!(take_other_pass_calls(), 0, "Spiel {gi}: make_node mit Knopf an ohne zweiten Pass");
            let mut r_off = StdRng::seed_from_u64(gi);
            let _ = make_node(&net, None, state.clone(), None, None, None, 0.0, cp, &mut r_off, &off);
            assert_eq!(take_other_pass_calls(), 1, "Spiel {gi}: make_node im Bestand mit genau einem");

            // Ganzer Baum inkl. gebuendelter Wurzel-Expansion.
            let mut t_on = StdRng::seed_from_u64(100 + gi);
            let nodes = build_gumbel_tree_inner(&net, None, &state, 32, false, &mut t_on, None, true, &on);
            assert!(nodes.len() > 1, "Spiel {gi}: Testaufbau, der Baum muss expandieren");
            assert_eq!(take_other_pass_calls(), 0, "Spiel {gi}: Suche mit Knopf an ohne zweiten Pass");
            let mut t_off = StdRng::seed_from_u64(100 + gi);
            let _ = build_gumbel_tree_inner(&net, None, &state, 32, false, &mut t_off, None, true, &off);
            assert!(take_other_pass_calls() > 0, "Spiel {gi}: Suche im Bestand rechnet zweite Paesse");
            checked += 1;
        }
        assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
    }

    /// Review-Befund #8 (`PREREG_moon_stack_order.md` par.13): die
    /// Mondstapel-Nachsuche sucht auf einem Zustand, in dem der GEGNER am Zug
    /// ist, aber FUER den Ziehenden. Mit ausdruecklichem Betrachter bleibt
    /// dessen eigener Rueckgabe-Block in echter Reihenfolge, der fremde wird in
    /// sich gemischt; der Alt-Pfad (`None` = `current_player`) tat genau das
    /// Umgekehrte. Beide Rollen (Ziehender 0 und 1), also auch der gespiegelte
    /// Zustand.
    #[test]
    fn moon_post_search_determinizes_for_the_mover_not_for_the_player_to_move() {
        for mover in 0..2usize {
            let mut rng = StdRng::seed_from_u64(11 + mover as u64);
            let mut base = setup_new_game(names(), 0, &mut rng);
            base.note_dome_pool_return(3, mover);
            base.note_dome_pool_return(3, 1 - mover);
            assert!(crate::state::dome_pool_knowledge_is_consistent(&base));
            // `next` in `moon_order_post_search`: der Gegner ist am Zug.
            base.current_player = 1 - mover;
            let n = base.dome_tile_pool.len();
            let own = n - 6..n - 3;
            let foreign = n - 3..n;
            let ids = |s: &GameState| s.dome_tile_pool.iter().map(|t| t.tile_id).collect::<Vec<_>>();
            let own_before = ids(&base)[own.clone()].to_vec();
            let foreign_before = ids(&base)[foreign.clone()].to_vec();

            let (mut foreign_mixed_new, mut own_mixed_old) = (0usize, 0usize);
            for seed in 0u64..200 {
                let mut s = base.clone();
                let mut r = StdRng::seed_from_u64(seed);
                determinize_root_for(&mut s, Some(mover), &mut r);
                let after = ids(&s);
                assert_eq!(
                    &after[own.clone()],
                    &own_before[..],
                    "Ziehender {mover}, seed {seed}: eigener Block muss in echter Reihenfolge bleiben"
                );
                if after[foreign.clone()] != foreign_before[..] {
                    foreign_mixed_new += 1;
                }

                let mut t = base.clone();
                let mut r = StdRng::seed_from_u64(seed);
                determinize_root_for(&mut t, None, &mut r);
                let after_old = ids(&t);
                assert_eq!(
                    &after_old[foreign.clone()],
                    &foreign_before[..],
                    "Ziehender {mover}, seed {seed}: der Alt-Pfad sieht den Gegnerblock als Orakel"
                );
                if after_old[own.clone()] != own_before[..] {
                    own_mixed_old += 1;
                }
            }
            assert!(foreign_mixed_new > 0, "Ziehender {mover}: der fremde Block muss gemischt werden");
            assert!(own_mixed_old > 0, "Ziehender {mover}: Kontrolle, der Alt-Pfad mischte den eigenen");
        }
    }

    /// Bitidentitaet des Bestands: `determinize_root_for(None)` ist Zug fuer
    /// Zug `determinize_hidden_information` -- gleicher Zustand UND gleicher
    /// RNG-Verbrauch. Daran haengt, dass jede Suche ausser der
    /// Mondstapel-Nachsuche unveraendert bleibt.
    #[test]
    fn determinize_root_for_none_is_the_stock_determinization() {
        let mut rng = StdRng::seed_from_u64(5);
        let mut base = setup_new_game(names(), 0, &mut rng);
        base.note_dome_pool_return(2, 0);
        base.note_dome_pool_return(3, 1);
        for cp in 0..2usize {
            base.current_player = cp;
            for seed in 0u64..20 {
                let mut a = base.clone();
                let mut ra = StdRng::seed_from_u64(seed);
                determinize_hidden_information(&mut a, &mut ra);
                let next_a: u64 = ra.random();
                let mut b = base.clone();
                let mut rb = StdRng::seed_from_u64(seed);
                determinize_root_for(&mut b, None, &mut rb);
                let next_b: u64 = rb.random();
                assert_eq!(format!("{a:?}"), format!("{b:?}"), "cp {cp}, seed {seed}: Zustand");
                assert_eq!(next_a, next_b, "cp {cp}, seed {seed}: RNG-Verbrauch");
                // `Some(current_player)` ist derselbe Betrachter.
                let mut c = base.clone();
                let mut rc = StdRng::seed_from_u64(seed);
                determinize_root_for(&mut c, Some(cp), &mut rc);
                assert_eq!(format!("{a:?}"), format!("{c:?}"), "cp {cp}, seed {seed}: Some(cp) == None");
            }
        }
    }

    /// `PREREG_r5_net_vs_solver.md` par.2: das Runde-5-Tor haengt am Feld der
    /// Seite. Feld an (Bestand) -> der Loeser uebernimmt in Runde 5; Feld aus
    /// -> das Tor ist zu, `round5::applies` allein reicht nicht mehr. In
    /// Runde 1-4 ist das Tor in beiden Stellungen zu.
    #[test]
    fn r5_switch_gates_the_solver_per_side() {
        use crate::round_transition::drive_to_round_start;
        let r5 = drive_to_round_start(101, 5);
        assert!(crate::round5::applies(&r5), "Testaufbau: Runde-5-Drafting");
        let on = search_config_off();
        let off = SearchConfig { r5_net_solver: false, ..search_config_off() };
        assert!(r5_solver_takes_over(&r5, &on));
        assert!(!r5_solver_takes_over(&r5, &off));
        let r4 = drive_to_round_start(101, 4);
        assert!(!crate::round5::applies(&r4));
        assert!(!r5_solver_takes_over(&r4, &on));
        assert!(!r5_solver_takes_over(&r4, &off));
    }

    /// `PREREG_r5_net_vs_solver.md` par.5b: `r5_net_sims` ersetzt die
    /// Basis-Sims NUR in Runde 5 UND nur, wenn die Netzsuche dort spielt
    /// (`r5_net_solver == false`). Ungesetzt ist es in jeder Lage `base_sims`
    /// (Bestand), ebenso in Runde 1-4 und bei eingeschaltetem Loeser.
    #[test]
    fn r5_net_sims_applies_only_in_round5_with_net_search() {
        use crate::round_transition::drive_to_round_start;
        let r5 = drive_to_round_start(101, 5);
        let r4 = drive_to_round_start(101, 4);
        assert!(crate::round5::applies(&r5) && !crate::round5::applies(&r4), "Testaufbau");

        let default = search_config_off();
        assert_eq!(default.r5_net_sims, None, "Default muss ungesetzt sein");
        for st in [&r5, &r4] {
            assert_eq!(r5_adjusted_base_sims(st, 100, &default), 100);
        }
        let net_r5 = SearchConfig { r5_net_solver: false, r5_net_sims: Some(400), ..search_config_off() };
        assert_eq!(r5_adjusted_base_sims(&r5, 100, &net_r5), 400, "Runde 5, Netzsuche: Feld greift");
        assert_eq!(r5_adjusted_base_sims(&r4, 100, &net_r5), 100, "Runde 4: Feld wirkungslos");
        let solver_r5 = SearchConfig { r5_net_solver: true, r5_net_sims: Some(400), ..search_config_off() };
        assert_eq!(r5_adjusted_base_sims(&r5, 100, &solver_r5), 100, "Loeser an: Feld wirkungslos");
    }

    /// `PREREG_entity_search_generations.md` par.4d (Ast R): `round_net_sims`
    /// ersetzt die Basis-Sims im Drafting der Runden 1-4 durch den Wert der
    /// Runde; ungesetzt ist es in jeder Runde exakt der Bestand
    /// (`r5_adjusted_base_sims`). Runde 5 bleibt beim Bestand bzw. bei
    /// `r5_net_sims`; die Startsetzung bekommt den Wert von Runde 1.
    #[test]
    fn round_net_sims_replaces_base_only_in_rounds_1_to_4() {
        use crate::round_transition::drive_to_round_start;
        // Runde 1: frischer Partiezustand (drive_to_round_start beginnt erst am
        // Ende von Runde 1), Startsetzung als erledigt markiert.
        let r1 = {
            use rand::SeedableRng;
            let mut rng = rand::rngs::StdRng::seed_from_u64(101);
            let mut s = crate::state::setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
            for p in s.players.iter_mut() {
                p.start_tile_pending = false;
            }
            s
        };
        let mut states: Vec<GameState> = vec![r1];
        states.extend((2..=5).map(|r| drive_to_round_start(101, r)));
        for (i, st) in states.iter().enumerate() {
            assert_eq!(st.round_number as usize, i + 1, "Testaufbau");
            assert_eq!(st.phase, Phase::Drafting, "Testaufbau");
        }
        let default = search_config_off();
        assert_eq!(default.round_net_sims, None, "Default muss ungesetzt sein");
        assert_eq!(SearchConfig::from_env().round_net_sims, None, "kein Env-Knopf");
        for st in &states {
            assert_eq!(round_adjusted_base_sims(st, 400, &default), r5_adjusted_base_sims(st, 400, &default));
            assert_eq!(round_adjusted_base_sims(st, 400, &default), 400);
        }
        assert_eq!(start_placement_base_sims(400, &default), 400);
        assert_eq!(max_spec_override_sims(&default), 0);

        let set = SearchConfig { round_net_sims: Some([50, 150, 700, 701]), ..search_config_off() };
        for (st, want) in states.iter().zip([50, 150, 700, 701, 400]) {
            assert_eq!(round_adjusted_base_sims(st, 400, &set), want, "Runde {}", st.round_number);
        }
        assert_eq!(start_placement_base_sims(400, &set), 50, "Startsetzung = Runde 1");
        assert_eq!(max_spec_override_sims(&set), 701);
        // Runde 5 mit Netzsuche und eigenem r5-Feld: das r5-Feld gilt weiter.
        let both = SearchConfig { r5_net_solver: false, r5_net_sims: Some(900), ..set };
        assert_eq!(round_adjusted_base_sims(&states[4], 400, &both), 900);
        assert_eq!(round_adjusted_base_sims(&states[2], 400, &both), 700);
        assert_eq!(max_spec_override_sims(&both), 900);
        // Ausserhalb des Draftings (Tiling) greift das Feld nicht.
        let mut tiling = states[1].clone();
        tiling.phase = Phase::Tiling;
        assert_eq!(round_adjusted_base_sims(&tiling, 400, &set), 400);
    }

    /// par.4d Arm R2: die Zuordnung je Knotenart, eine Liste je Art plus die
    /// Grenzfaelle (gemischte Listen sind Hauptentscheid).
    #[test]
    fn node_kind_of_classifies_each_kind() {
        let slot = |id: usize| Action::ChooseDomeSlot(crate::moves::PlaceDomeTileMove {
            dome_tile_id: id, slot_row: 0, slot_col: 1, rotation: 0,
        });
        let stack_slot = |id: usize| Action::ChooseDrawStackSlot(crate::moves::DrawFromStackMove {
            chosen_id: id, slot_row: 1, slot_col: 1, rotation: 0, return_order: vec![],
        });
        let cases: Vec<(Vec<Action>, NodeKind)> = vec![
            (vec![Action::ChooseDomeRotation(0), Action::ChooseDomeRotation(90)], NodeKind::Rotation),
            (vec![Action::ChooseMoonTop(TileColor::Rot), Action::ChooseMoonTop(TileColor::Blau)], NodeKind::MoonOrder),
            (vec![Action::DrawStackPeek, Action::StopDrawStack], NodeKind::StackSub),
            (vec![stack_slot(3), stack_slot(4)], NodeKind::StackSub),
            (vec![Action::ChooseReturnFirst(0), Action::ChooseReturnFirst(1)], NodeKind::StackSub),
            (vec![slot(1), slot(2)], NodeKind::SlotOnly),
            // Gemischt: Platte aus der Auslage ODER Stapel-Blick = Hauptentscheid.
            (vec![slot(1), Action::DrawStackPeek], NodeKind::Main),
            // Tor aus: weiterziehen ODER waehlen = Hauptentscheid (nicht in der
            // Teilknoten-Definition von par.4d).
            (vec![Action::DrawStackPeek, stack_slot(3)], NodeKind::Main),
            (vec![Action::Pass], NodeKind::Main),
            (vec![], NodeKind::Main),
        ];
        for (actions, want) in cases {
            assert_eq!(node_kind_of(&actions), want, "{actions:?}");
        }
        for kind in NodeKind::ALL {
            assert_eq!(NodeKind::from_name(kind.name()), Some(kind));
            assert_eq!(NodeKind::ALL[kind.index()], kind);
        }
        assert_eq!(NodeKind::from_name("rotations"), None);
    }

    /// par.4d Arm R2: `node_kind_net_sims` ersetzt in Runde 1-4 die Basis durch
    /// den Wert der Knotenart der legalen Liste (an echten Zustaenden einer
    /// Zufallspartie, die alle Teilstufen betritt), hat Vorrang vor
    /// `round_net_sims`, laesst Runde 5 und Tiling unberuehrt; die Startsetzung
    /// bekommt `main`. Ungesetzt: Bestand.
    #[test]
    fn node_kind_net_sims_replaces_base_per_node_kind_in_rounds_1_to_4() {
        use crate::round_transition::drive_to_round_start;
        let per_kind = NodeKindSims { main: 565, rotation: 64, moon_order: 96, stack_sub: 200, slot_only: 401 };
        let set = SearchConfig { node_kind_net_sims: Some(per_kind), ..search_config_off() };
        let both = SearchConfig { round_net_sims: Some([50, 150, 700, 700]), ..set };
        let default = search_config_off();
        assert_eq!(default.node_kind_net_sims, None, "Default muss ungesetzt sein");
        assert_eq!(SearchConfig::from_env().node_kind_net_sims, None, "kein Env-Knopf");
        assert_eq!(start_placement_base_sims(400, &set), 565, "Startsetzung = main");
        assert_eq!(start_placement_base_sims(400, &both), 565, "Vorrang vor round_net_sims");
        assert_eq!(max_spec_override_sims(&set), 565);

        let mut seen = [0usize; 5];
        for seed in 0..12u64 {
            let mut rng = rand::rngs::StdRng::seed_from_u64(900 + seed);
            let mut st = crate::state::setup_new_game(["P1".into(), "P2".into()], 0, &mut rng);
            for p in st.players.iter_mut() {
                p.start_tile_pending = false;
            }
            st.extended_action_nodes = [true; 2];
            st.stack_stop_node = [true; 2];
            let mut g = Game { state: st };
            let mut steps = 0;
            while g.state.phase == Phase::Drafting && steps < 400 {
                steps += 1;
                let actions = drafting_actions(&g.state);
                let kind = node_kind_of(&actions);
                seen[kind.index()] += 1;
                assert_eq!(round_adjusted_base_sims(&g.state, 400, &set), per_kind.get(kind), "{actions:?}");
                assert_eq!(round_adjusted_base_sims(&g.state, 400, &both), per_kind.get(kind));
                assert_eq!(round_adjusted_base_sims(&g.state, 400, &default), 400);
                // Platten- und Stapelzuege bevorzugen, damit die Teilstufen vorkommen.
                let plate: Vec<&Action> = actions.iter().filter(|a| !matches!(a, Action::Stone(_))).collect();
                let pick = if !plate.is_empty() && rng.random_range(0..10) < 7 {
                    plate[rng.random_range(0..plate.len())].clone()
                } else {
                    actions[rng.random_range(0..actions.len())].clone()
                };
                g.apply_drafting(&pick).expect("legale Aktion");
            }
        }
        for kind in [NodeKind::Main, NodeKind::Rotation, NodeKind::MoonOrder, NodeKind::StackSub] {
            assert!(seen[kind.index()] > 0, "Testaufbau: Knotenart {} nie erreicht ({seen:?})", kind.name());
        }

        // Runde 5 und Tiling: Feld wirkungslos.
        let r5 = drive_to_round_start(101, 5);
        assert_eq!(round_adjusted_base_sims(&r5, 400, &set), 400);
        let mut tiling = drive_to_round_start(101, 2);
        tiling.phase = Phase::Tiling;
        assert_eq!(round_adjusted_base_sims(&tiling, 400, &set), 400);
    }

    /// par.4d Arm R2: die Logzeile erscheint nur, wenn eine Seite das Feld
    /// setzt, und nennt je belegter Zelle Suchen, Budget und gelaufene Sims.
    #[test]
    fn node_sims_diag_line_only_when_configured() {
        let _ = take_node_sims_diag();
        let mut d = [NodeSimsDiag::default(); 2];
        d[1].cells[0][NodeKind::Rotation.index()] = NodeSimsCell { searches: 2, budget: 128, executed: 128 };
        assert_eq!(format_node_sims_line(&d), None, "ohne gesetztes Feld keine Zeile");
        d[0].configured = true;
        d[0].cells[3][NodeKind::Main.index()] = NodeSimsCell { searches: 1, budget: 565, executed: 565 };
        assert_eq!(
            format_node_sims_line(&d).as_deref(),
            Some("[node_sims] p0 cfg r4.main=1:565:565 | p1 base r1.rotation=2:128:128")
        );
    }

    /// par.4d Arm R2: `node_kind_net_sims` ist OPTIONAL, verlangt genau die
    /// fuenf Schluessel mit ganzen Zahlen 1..1000000 und schliesst
    /// `round_net_sims` aus.
    #[test]
    fn search_config_spec_node_kind_net_sims_is_optional_and_validated() {
        let dir = std::env::temp_dir();
        let write = |tag: &str, extra: &str| {
            let path = dir.join(format!("mosaic_test_spec_nodesims_{tag}_{}.json", std::process::id()));
            std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
            path
        };
        let p_missing = write("missing", "");
        let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap()).expect("ohne Feld laedt");
        std::fs::remove_file(&p_missing).ok();
        assert_eq!(cfg.node_kind_net_sims, None);

        let ok = r#"{"main": 565, "rotation": 64, "moon_order": 96, "stack_sub": 200, "slot_only": 400}"#;
        let p_set = write("set", &format!(r#", "node_kind_net_sims": {ok}"#));
        let cfg_set = SearchConfig::from_spec_file(p_set.to_str().unwrap()).expect("gueltiger Wert");
        std::fs::remove_file(&p_set).ok();
        assert_eq!(
            cfg_set.node_kind_net_sims,
            Some(NodeKindSims { main: 565, rotation: 64, moon_order: 96, stack_sub: 200, slot_only: 400 })
        );

        let bad = [
            format!(r#", "node_kind_net_sims": 400"#),
            format!(r#", "node_kind_net_sims": {{"main": 565, "rotation": 64, "moon_order": 96, "stack_sub": 200}}"#),
            format!(r#", "node_kind_net_sims": {{"main": 565, "rotation": 64, "moon_order": 96, "stack_sub": 200, "slot_only": 400, "x": 1}}"#),
            format!(r#", "node_kind_net_sims": {{"main": 0, "rotation": 64, "moon_order": 96, "stack_sub": 200, "slot_only": 400}}"#),
            format!(r#", "node_kind_net_sims": {{"main": 1.5, "rotation": 64, "moon_order": 96, "stack_sub": 200, "slot_only": 400}}"#),
            format!(r#", "node_kind_net_sims": {ok}, "round_net_sims": [50, 150, 700, 700]"#),
        ];
        for (k, extra) in bad.iter().enumerate() {
            let p_bad = write(&format!("bad{k}"), extra);
            let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap())
                .expect_err("ungueltiger Wert muss hart abgewiesen werden");
            std::fs::remove_file(&p_bad).ok();
            assert!(msg.contains("node_kind_net_sims"), "Fehlermeldung nennt das Feld ({extra}): {msg}");
        }
    }

    /// par.4d: `round_net_sims` ist OPTIONAL (fehlt es, `None` = Bestand),
    /// gesetzt kommt es an, alles ausser genau vier ganzen Zahlen in
    /// 1..1000000 ist ein harter Fehler.
    #[test]
    fn search_config_spec_round_net_sims_is_optional_and_validated() {
        let dir = std::env::temp_dir();
        let write = |tag: &str, extra: &str| {
            let path = dir.join(format!("mosaic_test_spec_roundsims_{tag}_{}.json", std::process::id()));
            std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
            path
        };
        let p_missing = write("missing", "");
        let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap())
            .expect("eine Spec ohne das Feld muss weiter laden");
        std::fs::remove_file(&p_missing).ok();
        assert_eq!(cfg.round_net_sims, None);

        let p_set = write("set", r#", "round_net_sims": [50, 150, 700, 700]"#);
        let cfg_set = SearchConfig::from_spec_file(p_set.to_str().unwrap()).expect("gueltiger Wert");
        std::fs::remove_file(&p_set).ok();
        assert_eq!(cfg_set.round_net_sims, Some([50, 150, 700, 700]));

        for (k, value) in ["400", "[50, 150, 700]", "[50, 150, 700, 700, 1]", "[0, 1, 1, 1]", "[1.5, 1, 1, 1]", r#"["50", 1, 1, 1]"#]
            .iter()
            .enumerate()
        {
            let p_bad = write(&format!("bad{k}"), &format!(r#", "round_net_sims": {value}"#));
            let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap())
                .expect_err("ungueltiger Wert muss hart abgewiesen werden");
            std::fs::remove_file(&p_bad).ok();
            assert!(msg.contains("round_net_sims"), "Fehlermeldung nennt das Feld ({value}): {msg}");
        }
    }

    /// Dasselbe am echten Einstieg: mit Feld aus liefert
    /// `net_root_child_stats_and_policy` in Runde 5 eine Netzsuche (Politik
    /// ueber alle Wurzelkandidaten, Wurzel-Q aus dem Baum), mit Feld an den
    /// Loeser-Eintrag (genau eine Aktion).
    #[test]
    fn r5_switch_off_searches_round5_with_the_net() {
        use crate::round_transition::drive_to_round_start;
        let net = load_test_net();
        let state = drive_to_round_start(202, 5);
        assert!(crate::round5::applies(&state), "Testaufbau: Runde-5-Drafting");
        assert!(drafting_actions(&state).len() >= 2, "Testaufbau: mindestens zwei legale Zuege");

        let off = SearchConfig { r5_net_solver: false, ..search_config_off() };
        let mut r_off = StdRng::seed_from_u64(7);
        let (stats_off, policy_off, root_q_off, _) =
            net_root_child_stats_and_policy(&net, &state, 32, 1.5, false, &mut r_off, &off);
        assert!(policy_off.len() >= 2, "Feld aus: Politik ueber die Wurzelkandidaten, nicht One-Hot");
        assert!(!stats_off.is_empty());
        assert!(root_q_off.is_some());

        let on = search_config_off();
        let mut r_on = StdRng::seed_from_u64(7);
        let (stats_on, policy_on, _, _) =
            net_root_child_stats_and_policy(&net, &state, 32, 1.5, false, &mut r_on, &on);
        assert!(stats_on.len() <= 1, "Feld an: Loeser-Eintrag");
        assert_eq!(stats_on.len(), policy_on.len());
    }

    /// Tor (a) des Bauauftrags: **Knopf 0 laesst alles bitidentisch.** Drei
    /// Teilzusagen, die zusammen die Bitidentitaet ausmachen:
    ///  1. der Kontext-Setzer ist eine Identitaet und zieht KEINE Zufallszahl
    ///     (der Suchstrom verschiebt sich nicht),
    ///  2. ein gesetzter Kontext aendert bei Knopf 0 den Blattwert NICHT
    ///     (der Zweig in `make_node` bleibt unbetreten),
    ///  3. die Diagnose-Zaehler bleiben auf 0 (keine Kosten, keine Spur).
    #[test]
    fn round_transition_leaf_off_is_bit_identical_and_draws_no_rng() {
        let off = search_config_off();
        assert_eq!(off.round_transition_leaf, ROUND_TRANSITION_LEAF_DEFAULT);

        let mut rng_a = StdRng::seed_from_u64(4711);
        let mut rng_b = StdRng::seed_from_u64(4711);
        let same = with_round_transition_leaf_context(&off, 1, &mut rng_a);
        assert_eq!(same, off, "bei Knopf 0 ist der Kontext-Setzer eine Identitaet");
        let (a, b): (u64, u64) = (rng_a.random(), rng_b.random());
        assert_eq!(a, b, "bei Knopf 0 darf keine Zahl aus dem Suchstrom gezogen werden");

        let net = load_test_net();
        let leaf = crate::round_transition::drive_to_first_round_end(11);
        assert_eq!(leaf.phase, Phase::Tiling, "Voraussetzung: pseudo-terminales Blatt");
        let _ = take_round_transition_leaf_diag();

        let mut r1 = StdRng::seed_from_u64(9);
        let plain = make_node(&net, None, leaf.clone(), None, None, None, 0.0, 0, &mut r1, &off);
        let with_ctx = SearchConfig {
            round_transition_leaf_ctx: Some(RoundTransitionLeafCtx { viewer: 0, salt: 12345 }),
            ..off
        };
        let mut r2 = StdRng::seed_from_u64(9);
        let ignored = make_node(&net, None, leaf.clone(), None, None, None, 0.0, 0, &mut r2, &with_ctx);
        assert_eq!(
            plain.leaf_value, ignored.leaf_value,
            "bei Knopf 0 darf ein gesetzter Kontext den Blattwert nicht beruehren"
        );
        assert_eq!(
            take_round_transition_leaf_diag(),
            (0, 0, 0),
            "bei Knopf 0 wird nicht einmal gezaehlt"
        );
    }

    /// Tor (b): bei Knopf 1 bewertet das Blatt den Zustand der NAECHSTEN Runde.
    /// Geprueft wird die Verdrahtung EXAKT (nicht "irgendwie anders"): der
    /// Blattwert ist `net_leaf_eval` auf genau dem Zustand, den
    /// `round_transition::round_transition_leaf_state` liefert -- und der traegt
    /// Rundenzaehler +1 und gefuellte Fabriken.
    #[test]
    fn round_transition_leaf_on_evaluates_the_next_round_state() {
        let net = load_test_net();
        let leaf = crate::round_transition::drive_to_first_round_end(11);
        let ctx = RoundTransitionLeafCtx { viewer: 0, salt: 0xABCD_EF01 };
        let cfg = SearchConfig {
            round_transition_leaf: ROUND_TRANSITION_LEAF_ON,
            round_transition_leaf_ctx: Some(ctx),
            ..search_config_off()
        };
        let next = crate::round_transition::round_transition_leaf_state(&leaf, ctx.viewer, ctx.salt)
            .expect("ein Runde-1-Blatt muss aufloesbar sein");
        assert_eq!(next.round_number, leaf.round_number + 1, "Rundenzaehler +1");
        assert_eq!(next.phase, Phase::Drafting, "nach dem Uebergang wird wieder gedraftet");
        assert!(
            next.factories.iter().any(|f| !f.sun_tiles.is_empty()),
            "die Fabriken muessen neu befuellt sein"
        );

        let _ = take_round_transition_leaf_diag();
        let mut rng = StdRng::seed_from_u64(9);
        let node = make_node(&net, None, leaf.clone(), None, None, None, 0.0, 0, &mut rng, &cfg);
        assert_eq!(
            node.leaf_value,
            net_leaf_eval(&net, &next),
            "der Blattwert MUSS der Netzwert des Zustands nach dem Uebergang sein"
        );
        assert_eq!(
            take_round_transition_leaf_diag(),
            (1, 1, 1),
            "ein Blatt, pseudo-terminal, Uebergang ausgefuehrt"
        );
    }

    /// Der Kontext-Setzer zieht bei Knopf 1 GENAU EINE Zahl (par.4.2: der
    /// Hauptstrom verschiebt sich um einen Zug, nicht um "je Blatt eine"), und
    /// der Betrachter ist der uebergebene Wurzelspieler.
    #[test]
    fn round_transition_leaf_context_draws_exactly_one_number() {
        let on = SearchConfig {
            round_transition_leaf: ROUND_TRANSITION_LEAF_ON,
            ..search_config_off()
        };
        let mut rng_a = StdRng::seed_from_u64(2024);
        let mut rng_b = StdRng::seed_from_u64(2024);
        let cfg = with_round_transition_leaf_context(&on, 1, &mut rng_a);
        let expected_salt: u64 = rng_b.random();
        let ctx = cfg.round_transition_leaf_ctx.expect("bei Knopf 1 muss ein Kontext stehen");
        assert_eq!(ctx.salt, expected_salt, "das Salz ist die ERSTE Zahl des Stroms");
        assert_eq!(ctx.viewer, 1, "Betrachter ist der Wurzelspieler");
        let (a, b): (u64, u64) = (rng_a.random(), rng_b.random());
        assert_eq!(a, b, "genau eine Zahl gezogen, nicht mehr");
    }

    /// UMBENENNUNG 2026-08-28: die ALTEN Namen (`v1`, `v2huelle`) sind hier
    /// ebenfalls harte Fehler -- der Live-Parser kennt nur noch `hv1`. Wo ein
    /// altes Artefakt-Wheel den Alt-Namen braucht, uebersetzt der Treiber an
    /// der Prozessgrenze (`tools/frozen_name_dialect.py`), NICHT dieser
    /// Parser: zwei Namen an derselben Stelle waeren zwei Wahrheiten.
    ///
    /// Die Fehlermeldung muss den neuen Namen NENNEN. Ein blosses "unbekannt"
    /// waere fuer genau den Aufrufer nutzlos, der die Umbenennung nicht
    /// mitbekommen hat.
    #[test]
    fn search_config_from_spec_file_rejects_pre_rename_names() {
        for (old, new) in [("v1", "hv1"), ("v2huelle", "hv2")] {
            let dir = std::env::temp_dir();
            let path = dir.join(format!("mosaic_test_spec_old_{old}_{}.json", std::process::id()));
            std::fs::write(
                &path,
                format!(
                    r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "{old}"}}"#
                ),
            )
            .unwrap();
            let result = SearchConfig::from_spec_file(path.to_str().unwrap());
            std::fs::remove_file(&path).ok();
            let msg = result.expect_err("Alt-Name muss abgewiesen werden");
            assert!(msg.contains("2026-08-28"), "Meldung muss die Umbenennung nennen: {msg}");
            assert!(msg.contains(new), "Meldung muss den neuen Namen nennen: {msg}");
        }
    }

    /// Der GUELTIGE Name wird angenommen -- ohne diese Gegenprobe belegen die
    /// Abweisungs-Tests oben nur, dass alles scheitert.
    #[test]
    fn search_config_from_spec_file_accepts_hv1() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_hv1_{}.json", std::process::id()));
        std::fs::write(&path, r#"{"implicit_minimax_alpha": 0.25, "long_row_init_shaping_w": 0.3, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv1"}"#).unwrap();
        let result = SearchConfig::from_spec_file(path.to_str().unwrap());
        std::fs::remove_file(&path).ok();
        let cfg = result.expect("hv1 muss angenommen werden");
        assert_eq!(cfg.heuristic_variant, crate::mcts::HeuristicVariant::Hv1);
        assert_eq!(cfg.implicit_minimax_alpha, 0.25);
        assert_eq!(cfg.long_row_init_shaping_w, 0.3);
        assert_eq!(cfg.score_utility_c, 0.0);
        assert_eq!(cfg.score_utility_b, 20.0);
        assert_eq!(cfg.score_utility_root_margin, None, "x0 kommt nie aus einer Spec");
        assert_eq!(cfg.envelope_search_c, 0.0);
        assert_eq!(cfg.envelope_tiling_w, 0.0);
        assert_eq!(cfg.envelope_profile, crate::envelope::ENVELOPE_PROFILE_DEFAULT);
        assert_eq!(cfg.envelope_tiling_value_w, 0.0);
        assert_eq!(cfg.envelope_projection_mode, 0);
    }

    /// Promotion 2026-09-04: der Projektions-Modus ist Spec-Feld; ein Wert
    /// jenseits von `PROJECTION_MODE_MAX` wird abgelehnt (seit K3-P2, 2026-09-05,
    /// ist 4 gueltig -- geprueft wird `MAX + 1`), und 4 wird angenommen.
    #[test]
    fn search_config_from_spec_file_rejects_projection_mode_out_of_range() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_projmode_{}.json", std::process::id()));
        let too_big = crate::envelope::PROJECTION_MODE_MAX + 1;
        std::fs::write(&path, format!(r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": {too_big}, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv1"}}"#)).unwrap();
        let result = SearchConfig::from_spec_file(path.to_str().unwrap());
        std::fs::remove_file(&path).ok();
        assert!(result.expect_err("Modus jenseits MAX muss scheitern").contains("envelope_projection_mode"));
        // K3-P2: Modus 4 ist gueltig und landet unveraendert in der Config.
        std::fs::write(&path, r#"{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 4, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv1"}"#).unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("Modus 4 (K3-P2) ist gueltig");
        std::fs::remove_file(&path).ok();
        assert_eq!(cfg.envelope_projection_mode, 4);
    }

    /// K3 par.8.15 Teil B: `envelope_hull_form` ist Pflichtfeld und nur 1
    /// (Dreieck) oder 2 (plus zweite Zelle der Zeile 6) gueltig.
    #[test]
    fn search_config_from_spec_file_validates_envelope_hull_form() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_hullform_{}.json", std::process::id()));
        let spec = |form: &str| {
            format!(
                r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0{form}, "special_row6_w": 0.0, "heuristik_variante": "hv1"}}"#
            )
        };
        // Fehlt ganz -> Pflichtfeld-Fehler.
        std::fs::write(&path, spec("")).unwrap();
        let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect_err("Spec ohne envelope_hull_form muss scheitern");
        assert!(msg.contains("envelope_hull_form"), "{msg}");
        // 0 und MAX + 1 sind ungueltig.
        for bad in [0u8, crate::envelope::HULL_FORM_MAX + 1] {
            std::fs::write(&path, spec(format!(", \"envelope_hull_form\": {bad}").as_str())).unwrap();
            let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
                .expect_err("Form ausserhalb 1..2 muss scheitern");
            assert!(msg.contains("envelope_hull_form"), "{msg}");
        }
        // 1 und 2 kommen unveraendert an.
        for good in [1u8, 2u8] {
            std::fs::write(&path, spec(format!(", \"envelope_hull_form\": {good}").as_str())).unwrap();
            let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("1 und 2 sind gueltig");
            assert_eq!(cfg.envelope_hull_form, good);
        }
        std::fs::remove_file(&path).ok();
    }

    /// A3 (`PREREG_code_cleanup_closeout.md` par.3 Punkt 3): `score_utility_b`
    /// ist Pflichtfeld UND muss `> 0` sein -- `b = 0` macht den Utility-Term
    /// zur Vorzeichenfunktion (NaN bei `x == x0`), `b < 0` dreht sein
    /// Vorzeichen. Aufbau wie
    /// `search_config_from_spec_file_validates_envelope_hull_form`.
    #[test]
    fn search_config_from_spec_file_validates_score_utility_b() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_scoreb_{}.json", std::process::id()));
        let spec = |b: &str| {
            format!(
                r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": {b}, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv1"}}"#
            )
        };
        for bad in ["0.0", "-1.0"] {
            std::fs::write(&path, spec(bad)).unwrap();
            let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
                .expect_err("score_utility_b <= 0 muss scheitern");
            assert!(msg.contains("score_utility_b"), "{msg}");
        }
        // Der Default-Wert der lebenden Specs kommt unveraendert an.
        std::fs::write(&path, spec("20.0")).unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("20 ist gueltig");
        assert_eq!(cfg.score_utility_b, SCORE_UTILITY_B_DEFAULT);
        std::fs::remove_file(&path).ok();
    }

    /// A3, Env-Haelfte: der Env-Weg darf keinen Prozess stuerzen und faellt
    /// auf den Default zurueck. Geprueft wird die REINE Funktion (kein
    /// `std::env::set_var`, das gegen parallel laufende Tests racet).
    #[test]
    fn sanitized_score_utility_b_falls_back_on_non_positive() {
        assert_eq!(sanitized_score_utility_b(20.0), 20.0);
        assert_eq!(sanitized_score_utility_b(0.5), 0.5);
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(
                sanitized_score_utility_b(bad),
                SCORE_UTILITY_B_DEFAULT,
                "{bad} muss auf den Default zurueckfallen"
            );
        }
    }

    /// A1 (`PREREG_code_cleanup_closeout.md` par.3 Punkt 1): der Zaehler der
    /// Netz-Auswertungsfehler laesst sich zuruecksetzen und zaehlt jeden
    /// gemeldeten Fehlschlag. Ein Netz-Mock existiert in diesem Testmodul
    /// nicht (die Netz-Tests laden echte ONNX-Artefakte, siehe
    /// `MOSAIC_FROZEN_STATES_JSON`-Tests), darum wird die Meldefunktion
    /// direkt gerufen -- genau das tun die elf `unwrap_or_else`-Stellen.
    /// Geprueft wird die DIFFERENZ, nicht der Absolutwert: der Zaehler ist
    /// prozessweit und `cargo test` laeuft mehrfaedig.
    #[test]
    fn net_eval_failure_counter_counts_and_resets() {
        reset_net_eval_failures();
        let before = net_eval_failures();
        note_net_eval_failure();
        note_net_eval_failure();
        let after = net_eval_failures();
        assert!(
            after >= before + 2,
            "zwei gemeldete Fehlschlaege muessen den Zaehler um mindestens 2 heben ({before} -> {after})"
        );
    }

    /// K5 par.9: `special_row6_w` ist Pflichtfeld, muss `>= 0` sein und
    /// kommt unveraendert an.
    #[test]
    fn search_config_from_spec_file_validates_special_row6_w() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_row6_{}.json", std::process::id()));
        let spec = |row6: &str| {
            format!(
                r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0, "envelope_hull_form": 2{row6}, "heuristik_variante": "hv1"}}"#
            )
        };
        std::fs::write(&path, spec("")).unwrap();
        let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect_err("Spec ohne special_row6_w muss scheitern");
        assert!(msg.contains("special_row6_w"), "{msg}");
        std::fs::write(&path, spec(", \"special_row6_w\": -0.5")).unwrap();
        let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect_err("negatives Gewicht muss scheitern");
        assert!(msg.contains("special_row6_w"), "{msg}");
        std::fs::write(&path, spec(", \"special_row6_w\": 0.5")).unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("0,5 ist gueltig");
        assert_eq!(cfg.special_row6_w, 0.5);
        std::fs::remove_file(&path).ok();
    }

    /// par.12c: `dead_cell_w` und `out_wild_w` sind die beiden OPTIONALEN
    /// Spec-Felder -- fehlen sie, laedt die Spec mit Default 0 (so tragen die
    /// eingefrorenen Artefakte und die lebenden `models/*.spec.json` sie
    /// nicht, und der Such-Term ueberspringt ihren Zweig). Stehen sie drin,
    /// kommen sie unveraendert an; negativ ist ein Fehler.
    #[test]
    fn search_config_from_spec_file_takes_cell_knobs_as_optional_fields() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_cellknobs_{}.json", std::process::id()));
        let spec = |extra: &str| {
            format!(
                r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0{extra}, "heuristik_variante": "hv1"}}"#
            )
        };
        // Beide Felder fehlen: laedt, beide 0 (Bestandsverhalten).
        std::fs::write(&path, spec("")).unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect("Spec ohne die beiden Zell-Knoepfe muss weiter laden");
        assert_eq!((cfg.dead_cell_w, cfg.out_wild_w), (0.0, 0.0));
        // Beide gesetzt: kommen unveraendert an.
        std::fs::write(&path, spec(", \"dead_cell_w\": 1.0, \"out_wild_w\": 0.5")).unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("gueltige Werte");
        assert_eq!((cfg.dead_cell_w, cfg.out_wild_w), (1.0, 0.5));
        // Negativ ist ein Fehler, je Feld.
        for bad in ["dead_cell_w", "out_wild_w"] {
            std::fs::write(&path, spec(format!(", \"{bad}\": -0.25").as_str())).unwrap();
            let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
                .expect_err("negatives Gewicht muss scheitern");
            assert!(msg.contains(bad), "{msg}");
        }
        std::fs::remove_file(&path).ok();
    }

    /// K4 (`PREREG_round_estimate_leaf_term.md` par.3/par.6a): `round_est_c`
    /// und `round_est_b_profile` sind OPTIONALE Spec-Felder -- fehlen sie,
    /// laedt die Spec mit C = 0 und dem gemessenen Default-Profil (so tragen
    /// die eingefrorenen Artefakte und die lebenden `models/*.spec.json` sie
    /// nicht, und der Blatt-Term ueberspringt seinen Zweig). Stehen sie drin,
    /// kommen sie unveraendert an; negatives C und ein Nenner <= 0 sind
    /// Fehler, eine falsche Profillaenge auch.
    #[test]
    fn search_config_from_spec_file_takes_round_estimate_knobs_as_optional_fields() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_roundest_{}.json", std::process::id()));
        let spec = |extra: &str| {
            format!(
                r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0{extra}, "heuristik_variante": "hv1"}}"#
            )
        };
        // Beide Felder fehlen: laedt, C = 0 und gemessenes Default-Profil.
        std::fs::write(&path, spec("")).unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect("Spec ohne die K4-Felder muss weiter laden");
        assert_eq!(cfg.round_est_c, 0.0);
        assert_eq!(cfg.round_est_b_profile, ROUND_EST_B_PROFILE_DEFAULT);
        // Beide gesetzt: kommen unveraendert an.
        std::fs::write(
            &path,
            spec(", \"round_est_c\": 0.5, \"round_est_b_profile\": [4.0, 9.0, 11.0, 13.0]"),
        )
        .unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("gueltige Werte");
        assert_eq!(cfg.round_est_c, 0.5);
        assert_eq!(cfg.round_est_b_profile, [4.0, 9.0, 11.0, 13.0]);
        // Negatives C ist ein Fehler.
        std::fs::write(&path, spec(", \"round_est_c\": -0.25")).unwrap();
        let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect_err("negatives C muss scheitern");
        assert!(msg.contains("round_est_c"), "{msg}");
        // Nenner 0 und negativer Nenner sind Fehler (tanh-Nenner).
        for bad in ["[3.0, 8.0, 0.0, 12.0]", "[3.0, -8.0, 10.0, 12.0]"] {
            std::fs::write(&path, spec(&format!(", \"round_est_b_profile\": {bad}"))).unwrap();
            let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
                .expect_err("Nenner <= 0 muss scheitern");
            assert!(msg.contains("round_est_b_profile"), "{msg}");
        }
        // Falsche Laenge ist ein Fehler (genau vier Zahlen, Runde 1..4).
        std::fs::write(&path, spec(", \"round_est_b_profile\": [3.0, 8.0, 10.0]")).unwrap();
        let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect_err("drei Zahlen muessen scheitern");
        assert!(msg.contains("genau 4 Zahlen"), "{msg}");
        std::fs::remove_file(&path).ok();
    }

    /// `PREREG_moon_stack_order.md` par.4: `moon_order_variants` ist ein
    /// OPTIONALES Spec-Feld -- mit dem Unterschied zu allen Nachbarn, dass
    /// der Default `1` ist und nicht `0`. Die Zusage, die dieser Test haelt:
    /// die EINGEFRORENEN Artefakt-Specs tragen das Feld nicht und muessen
    /// weiter laden UND weiter den Fan-out fahren -- ein fehlendes Feld, das
    /// auf `0` fiele, wuerde jede Elo-Kante gegen ein Artefakt still auf ein
    /// anderes Suchverhalten umstellen. Erlaubt sind nur 0 und 1.
    #[test]
    fn search_config_from_spec_file_takes_moon_order_variants_as_optional_field() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_moonorder_{}.json", std::process::id()));
        let spec = |extra: &str| {
            format!(
                r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0{extra}, "heuristik_variante": "hv1"}}"#
            )
        };
        std::fs::write(&path, spec("")).unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect("Spec ohne moon_order_variants muss weiter laden");
        assert_eq!(
            cfg.moon_order_variants, MOON_ORDER_VARIANTS_DEFAULT,
            "fehlendes Feld muss den BESTAND (Fan-out an) ergeben, nicht 0"
        );
        assert_eq!(MOON_ORDER_VARIANTS_DEFAULT, 1);
        // par.9: `2` (Nachsuche statt Fan-out) ist seit 2026-09-14 gueltig.
        for want in [0u8, 1, 2] {
            std::fs::write(&path, spec(&format!(", \"moon_order_variants\": {want}"))).unwrap();
            let cfg =
                SearchConfig::from_spec_file(path.to_str().unwrap()).expect("gueltiger Wert");
            assert_eq!(cfg.moon_order_variants, want);
        }
        for bad in ["3", "-1", "0.5"] {
            std::fs::write(&path, spec(&format!(", \"moon_order_variants\": {bad}"))).unwrap();
            let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
                .expect_err("ungueltiger Wert muss scheitern");
            assert!(msg.contains("moon_order_variants"), "{msg}");
        }
        std::fs::remove_file(&path).ok();
    }

    /// `PREREG_moon_stack_order.md` par.4, Env-Haelfte: ungesetzt und
    /// ungueltig ergeben beide den BESTAND (`1`), gesetzte `0`/`1` kommen an.
    /// Kein Panik-Pfad -- gleiche Disziplin wie [`read_f64_env`]. Der Lock
    /// haelt den Zugriff auf die echte Variable gegen parallele Tests.
    #[test]
    fn read_moon_order_variants_env_defaults_to_fan_out_and_rejects_invalid() {
        let _guard = SEARCH_CONFIG_ENV_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let name = "MOSAIC_MOON_ORDER_VARIANTS";
        let prev = std::env::var(name).ok();
        std::env::remove_var(name);
        assert_eq!(read_moon_order_variants_env(), MOON_ORDER_VARIANTS_DEFAULT);
        // par.9: `2` (Nachsuche statt Fan-out) ist seit 2026-09-14 gueltig.
        for want in [0u8, 1, 2] {
            std::env::set_var(name, want.to_string());
            assert_eq!(read_moon_order_variants_env(), want);
        }
        for bad in ["3", "255", "-1", "1.5", "nein", "", "   "] {
            std::env::set_var(name, bad);
            assert_eq!(
                read_moon_order_variants_env(),
                MOON_ORDER_VARIANTS_DEFAULT,
                "{bad:?} muss auf den Bestand zurueckfallen, ohne zu paniken"
            );
        }
        match prev {
            Some(v) => std::env::set_var(name, v),
            None => std::env::remove_var(name),
        }
    }

    /// `PREREG_moon_stack_order.md` par.4: bei `moon_order_variants == 0`
    /// entsteht je Basis-Aktion GENAU EIN Kandidat, und die Kandidatenliste
    /// ist Aktion fuer Aktion die von `game::drafting_actions` -- also die
    /// kanonische Restreihenfolge, die auch der Heuristik-Pfad spielt
    /// (`validation.rs::generate_valid_moves`). `skip_cutoff = true`, damit
    /// der POLICY_MASS_CUTOFF die Liste nicht zusaetzlich kappt und der Test
    /// wirklich ueber die Fan-out-Frage entscheidet.
    #[test]
    fn build_untried_actions_moon_order_variants_off_yields_canonical_order_only() {
        let mut rng = StdRng::seed_from_u64(42);
        let state = setup_new_game(names(), 0, &mut rng);
        let logits = vec![0.1f32; NUM_ACTIONS];
        let moon_scores = [1.0f32, 0.5, -0.5, 2.0, 0.0];

        let (acts_off, n_base) = build_untried_actions(&state, &logits, &moon_scores, true, 0);
        assert_eq!(
            acts_off.len(),
            n_base,
            "bei variants=0 darf kein einziger Zug aufgefaechert werden"
        );
        let canonical = crate::game::drafting_actions(&state);
        assert_eq!(canonical.len(), n_base);
        for a in &canonical {
            assert!(
                acts_off.iter().any(|(x, _)| x == a),
                "kanonische Aktion fehlt in der Kandidatenliste: {a:?}"
            );
        }

        // Gegenprobe auf demselben Zustand: der BESTAND faechert auf. Ohne
        // diesen Teil koennte der Test auch gruen sein, weil es gar nichts
        // aufzufaechern gibt.
        let (acts_on, n_base_on) =
            build_untried_actions(&state, &logits, &moon_scores, true, MOON_ORDER_VARIANTS_DEFAULT);
        assert_eq!(n_base_on, n_base);
        // Gleiche Vorbedingung wie in
        // `build_untried_actions_priors_reach_cutoff_and_expand_moon_orders`:
        // es muss ueberhaupt etwas zum Auffaechern geben.
        let has_multi_order = state.factories.iter().any(|f| {
            f.sun_colors().iter().any(|&c| f.sun_tiles.iter().filter(|&&t| t != c).count() >= 2)
        });
        if has_multi_order {
            assert!(
                acts_on.len() > acts_off.len(),
                "Bestand (variants=1) muss mehr Kandidaten liefern als variants=0: {} vs {}",
                acts_on.len(),
                acts_off.len()
            );
        }
    }

    /// `PREREG_moon_stack_order.md` par.4, Default-Zusage: der ungesetzte
    /// Knopf und der ausdrueckliche Wert `1` liefern DIESELBE Kandidatenliste
    /// samt Priors -- und diese Liste behaelt die volle Basis-Masse (die
    /// Aufteilung ueber die Permutationen erzeugt und verliert nichts).
    #[test]
    fn build_untried_actions_moon_order_variants_default_is_the_fan_out_bestand() {
        let mut rng = StdRng::seed_from_u64(7);
        let state = setup_new_game(names(), 0, &mut rng);
        let logits: Vec<f32> = (0..NUM_ACTIONS).map(|i| (i % 13) as f32 * 0.07).collect();
        let moon_scores = [0.3f32, -1.2, 0.8, 0.0, 1.9];

        let (acts_default, n_default) =
            build_untried_actions(&state, &logits, &moon_scores, true, MOON_ORDER_VARIANTS_DEFAULT);
        let (acts_one, n_one) = build_untried_actions(&state, &logits, &moon_scores, true, 1);
        assert_eq!(n_default, n_one);
        assert_eq!(acts_default.len(), acts_one.len());
        for ((a, pa), (b, pb)) in acts_default.iter().zip(acts_one.iter()) {
            assert_eq!(a, b);
            assert_eq!(pa.to_bits(), pb.to_bits(), "Priors muessen bitgleich sein");
        }

        // Masse-Erhaltung gegen den ausgeschalteten Fan-out: dieselbe
        // Gesamtmasse, nur anders verteilt.
        let (acts_off, _) = build_untried_actions(&state, &logits, &moon_scores, true, 0);
        let sum_on: f64 = acts_default.iter().map(|(_, p)| *p as f64).sum();
        let sum_off: f64 = acts_off.iter().map(|(_, p)| *p as f64).sum();
        assert!(
            (sum_on - sum_off).abs() < 1e-4,
            "Prior-Gesamtmasse muss gleich bleiben: an {sum_on}, aus {sum_off}"
        );
    }

    // ── Stufe 3: Nachsuche statt Fan-out (PREREG_moon_stack_order.md par.9) ──

    /// Ein `SmallFactorySun`-Zug aus der Kandidatenliste von `state`, bei dem
    /// es ueberhaupt etwas zu entscheiden gibt (mindestens ZWEI eindeutige
    /// Reihenfolgen der Reststeine). `None`, wenn der Aufbau keinen hergibt.
    fn some_multi_order_sun_move(state: &GameState) -> Option<Move> {
        crate::game::drafting_actions(state).into_iter().find_map(|a| match a {
            Action::Stone(m)
                if m.take.source == TakeSource::SmallFactorySun
                    && unique_moon_orders(&m.take.moon_order).len() >= 2 =>
            {
                Some(m)
            }
            _ => None,
        })
    }

    /// Ein Startaufbau, der GARANTIERT einen mehrdeutigen Sonnenzug enthaelt
    /// -- sonst waeren die Stufe-3-Tests still leer (die Fabrikbefuellung ist
    /// zufaellig; bei einem einzigen festen Seed haengt es am Wuerfel, ob es
    /// ueberhaupt etwas zu entscheiden gibt).
    fn state_with_multi_order_sun_move(first_seed: u64) -> (GameState, Move) {
        for offset in 0..64u64 {
            let mut rng = StdRng::seed_from_u64(first_seed + offset);
            let mut state = setup_new_game(names(), 0, &mut rng);
            // `setup_new_game` laesst beide Startkuppeln offen
            // (`state.rs:519`), und `game.rs::apply_drafting` prallt daran
            // hart ab. Die Handregel aufloesen, sonst ist jeder
            // Kandidaten-Folgezustand ein `Err` -- gleicher Handgriff wie in
            // [`search_start_placement`] fuer die zweite Setzung.
            // ZWEI Durchlaeufe, und das ist kein Schoenheitsfehler: die
            // Startsetzung hat eine Reihenfolgeregel -- der Nicht-Startspieler
            // legt zuerst (`game.rs:586-589`, sonst `Err`). Ein einzelner
            // Durchlauf von Spieler 0 aufwaerts scheitert deshalb still, sobald
            // Spieler 0 der Startspieler ist; `start_tile_pending` bleibt
            // stehen, der Seed wird verworfen, und nach 64 Versuchen sieht es
            // aus wie ein Befund ueber das Spiel statt wie ein Bug im Helfer.
            for _ in 0..2 {
                for pi in 0..state.players.len() {
                    if state.players[pi].start_tile_pending {
                        if let Some((t, r, c, rot)) =
                            crate::self_play::choose_start_placement(&state, pi)
                        {
                            let _ = crate::game::apply_start_placement(&mut state, pi, t, r, c, rot);
                        }
                    }
                }
            }
            if state.players.iter().any(|p| p.start_tile_pending) {
                continue;
            }
            if let Some(m) = some_multi_order_sun_move(&state) {
                return (state, m);
            }
        }
        panic!("64 Startaufbauten ohne mehrdeutigen Sonnenzug -- das waere ein Befund, kein Zufall");
    }

    /// par.9, Kern der Bauform: bei `moon_order_variants == 2` faechert die
    /// ZUGAUSWAHL nicht auf -- die Kandidatenliste ist Aktion fuer Aktion und
    /// Prior fuer Prior GENAU die von `0`. Nur so misst der spaetere A/B
    /// "2 gegen 0" die Reihenfolge allein, ohne Verdraengung im
    /// Wurzelfenster.
    #[test]
    fn build_untried_actions_moon_order_post_search_does_not_fan_out() {
        let (state, _m) = state_with_multi_order_sun_move(11);
        let logits: Vec<f32> = (0..NUM_ACTIONS).map(|i| (i % 17) as f32 * 0.05).collect();
        let moon_scores = [0.9f32, -0.4, 1.7, 0.2, -1.1];

        let (acts_zero, n_zero) = build_untried_actions(&state, &logits, &moon_scores, true, 0);
        let (acts_two, n_two) = build_untried_actions(
            &state,
            &logits,
            &moon_scores,
            true,
            MOON_ORDER_VARIANTS_POST_SEARCH,
        );
        assert_eq!(n_two, n_zero);
        assert_eq!(
            acts_two.len(),
            acts_zero.len(),
            "Wert 2 darf genau so wenig auffaechern wie Wert 0"
        );
        for ((a, pa), (b, pb)) in acts_two.iter().zip(acts_zero.iter()) {
            assert_eq!(a, b);
            assert_eq!(pa.to_bits(), pb.to_bits(), "Priors muessen bitgleich sein");
        }

        // Gegenprobe, damit der Test nicht gruen ist, weil es nichts
        // aufzufaechern gibt: der Bestand (1) liefert auf DEMSELBEN Zustand
        // mehr Kandidaten.
        let (acts_one, _) =
            build_untried_actions(&state, &logits, &moon_scores, true, MOON_ORDER_VARIANTS_DEFAULT);
        assert!(
            acts_one.len() > acts_zero.len(),
            "Bestand (1) muss auffaechern: {} gegen {}",
            acts_one.len(),
            acts_zero.len()
        );
    }

    /// par.9, Auflage "Bitidentitaet bei 0 und 1": das Tor der Nachsuche ist
    /// AUSSCHLIESSLICH bei Wert 2 offen. Es ist eine eigene reine Funktion,
    /// damit genau diese Zusage ohne Netz pruefbar ist -- ist es zu, zieht
    /// [`moon_order_post_search`] weder eine Zufallszahl noch ruft es das
    /// Netz.
    #[test]
    fn moon_order_post_search_gate_opens_only_for_value_two() {
        let (_state, m) = state_with_multi_order_sun_move(23);
        let act = Action::Stone(m.clone());

        for v in [0u8, MOON_ORDER_VARIANTS_DEFAULT] {
            let cfg = SearchConfig { moon_order_variants: v, ..search_config_off() };
            assert!(
                !moon_order_post_search_applies(&cfg, Some(&act)),
                "Wert {v} darf die Nachsuche nicht betreten"
            );
        }
        let cfg2 = SearchConfig {
            moon_order_variants: MOON_ORDER_VARIANTS_POST_SEARCH,
            ..search_config_off()
        };
        assert!(moon_order_post_search_applies(&cfg2, Some(&act)));

        // Budget 0 schaltet sie ab, auch bei Wert 2.
        let cfg2_off = SearchConfig { moon_order_search_sims: 0, ..cfg2 };
        assert!(!moon_order_post_search_applies(&cfg2_off, Some(&act)));

        // Keine Aktion und ein Zug ohne Reihenfolge-Entscheid bleiben aussen
        // vor -- dieselbe Bedingung wie der Fan-out.
        assert!(!moon_order_post_search_applies(&cfg2, None));
        let mut single = m;
        single.take.moon_order.truncate(1);
        assert!(!moon_order_post_search_applies(&cfg2, Some(&Action::Stone(single))));
    }

    /// par.11 Weg C3: der Skalenfaktor faellt mit der Restlaenge der Runde und
    /// ist an beiden Raendern geklammert.
    ///
    /// Getestet wird die reine Rechnung, nicht die Suche: `0,5 + r/21` auf
    /// `[0,5; 1,5]`. Die obere Klammer ist keine Kosmetik -- die grosse Fabrik
    /// nimmt ueber die Runde Reste auf, `r` kann die Anfangskapazitaet also
    /// ueberschreiten.
    #[test]
    fn moon_order_scale_factor_falls_with_the_round_and_is_clamped() {
        let f = |r: usize| (0.5 + r as f64 / MOON_ORDER_ROUND_CAPACITY as f64).clamp(0.5, 1.5);
        assert_eq!(MOON_ORDER_ROUND_CAPACITY, 21, "4 x 4 + 5 laut state.rs");
        // Rundenbeginn: volle Kapazitaet -> Faktor 1,5 (Obergrenze exakt erreicht).
        assert!((f(21) - 1.5).abs() < 1e-12);
        // Rundenende: nichts mehr da -> Untergrenze.
        assert!((f(0) - 0.5).abs() < 1e-12);
        // Monoton fallend ueber die Runde.
        let mut vorher = f(21);
        for r in (0..21).rev() {
            let jetzt = f(r);
            assert!(jetzt <= vorher, "Faktor muss mit r fallen: r={r}");
            vorher = jetzt;
        }
        // Ueber der Kapazitaet (Reste in der grossen Fabrik) bleibt es bei 1,5.
        assert!((f(40) - 1.5).abs() < 1e-12);
        // Mittelwert ueber die Runde liegt nahe 1 -- das ist die Zusage, dass
        // der A/B die VERTEILUNG misst und nicht die MENGE der Rechenzeit.
        let mittel: f64 = (0..=21).map(f).sum::<f64>() / 22.0;
        assert!((mittel - 1.0).abs() < 0.03, "Mittelwert {mittel} zu weit von 1");
    }

    /// par.9g: der Diagnose-Zaehler wird beim Auslesen ZURUECKGESETZT.
    ///
    /// Das ist die tragende Eigenschaft, nicht das Zaehlen selbst: der Zaehler
    /// ist thread-lokal und ein Worker spielt viele Partien hintereinander.
    /// Ohne Reset wuerde die Zeile einer Partie die Ausloesungen aller frueheren
    /// mitzaehlen, und die Kennzahl "changed je Partie" waere um den Faktor der
    /// bereits gespielten Partien zu gross -- ein stiller Messfehler genau der
    /// Art, die `unified_game_loop` mit dem Verwerfen am Partieanfang zusaetzlich
    /// absichert.
    #[test]
    fn moon_order_diagnostics_reset_on_read() {
        // Startwert kann von anderen Tests desselben Threads stammen: erst leeren.
        let _ = take_moon_order_diag();
        assert_eq!(take_moon_order_diag(), (0, 0), "nach dem Leeren muss (0,0) stehen");

        MOON_ORDER_DIAG.with(|c| c.set((7, 3)));
        assert_eq!(take_moon_order_diag(), (7, 3), "der gesetzte Stand kommt zurueck");
        assert_eq!(take_moon_order_diag(), (0, 0), "und ist danach verbraucht");
    }

    /// par.9, Kern der Nachsuche: sie waehlt TATSAECHLICH eine Reihenfolge,
    /// und zwar die mit dem KLEINSTEN Wert des Folgezustands (der Wert gilt
    /// aus Sicht des Gegners, der dort am Zug ist). Der Bewerter ist hier
    /// eingesetzt statt gelernt -- er bevorzugt die Reihenfolge, deren
    /// OBERSTER Stein (letztes Element, `factory.rs::place_on_moon`
    /// "letzter = oben") eine bestimmte Farbe hat.
    #[test]
    fn choose_moon_order_with_picks_the_order_the_evaluator_prefers() {
        let (state, m) = state_with_multi_order_sun_move(5);
        let variants = unique_moon_orders(&m.take.moon_order);
        assert!(variants.len() >= 2);
        // Gleichverteilter Prior: die Wahl haengt dann NUR am Bewerter.
        let flat = [0f32; 5];

        // Jede der vorhandenen Ziel-Oberflaechen muss erreichbar sein.
        let mut tops: Vec<TileColor> = Vec::new();
        for seq in &variants {
            let top = *seq.last().expect("Variante ist nie leer");
            if !tops.contains(&top) {
                tops.push(top);
            }
        }
        assert!(tops.len() >= 2, "die Varianten muessen verschiedene Oberste haben");

        for want_top in tops {
            let chosen = choose_moon_order_with(&state, &m, &flat, |next, _rank| {
                // Der Folgezustand traegt den frisch gelegten Stapel in der
                // Fabrik des Zugs -- liegt `want_top` oben, ist der Wert
                // niedrig (= gut fuer uns, schlecht fuer den Gegner).
                let fid = m.take.factory_id.expect("kleiner Sonnenzug hat eine factory_id");
                let f = next
                    .factories
                    .iter()
                    .find(|f| f.factory_id == fid)
                    .expect("Fabrik muss im Folgezustand existieren");
                let top = f.moon_stacks.last().and_then(|s| s.last()).copied();
                Some(if top == Some(want_top) { 0.1 } else { 0.9 })
            })
            .expect("bei zwei eindeutigen Reihenfolgen muss eine gewaehlt werden");
            assert_eq!(
                chosen.last().copied(),
                Some(want_top),
                "die Nachsuche muss die vom Bewerter bevorzugte Reihenfolge nehmen"
            );
            // Multimengen-Treue: es wird nur UMGEORDNET, nichts ersetzt.
            let mut a: Vec<&str> = chosen.iter().map(|c| c.value()).collect();
            let mut b: Vec<&str> = m.take.moon_order.iter().map(|c| c.value()).collect();
            a.sort_unstable();
            b.sort_unstable();
            assert_eq!(a, b);
        }

        // Bei Wertgleichheit entscheidet der Prior: gewaehlt wird die
        // Variante, die die Vorordnung nach vorn stellt (stabile Sortierung,
        // striktes `<` beim Vergleich).
        let want_on_tie = {
            // Dieselbe stabile Absteigend-Sortierung wie in
            // `choose_moon_order_with`; bei Gleichstand bleibt die
            // Ausgangsreihenfolge von `unique_moon_orders` erhalten.
            let mut v = variants.clone();
            v.sort_by(|a, b| {
                plackett_luce_prob(&flat, b)
                    .partial_cmp(&plackett_luce_prob(&flat, a))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            v[0].clone()
        };
        let tie = choose_moon_order_with(&state, &m, &flat, |_next, _rank| Some(0.5))
            .expect("auch bei Gleichstand muss eine Reihenfolge herauskommen");
        assert_eq!(tie, want_on_tie);

        // Nicht bewertbar (alle `None`) -> keine Wahl, der Aufrufer behaelt
        // die kanonische Reihenfolge.
        assert!(choose_moon_order_with(&state, &m, &flat, |_next, _rank| None).is_none());
    }

    /// par.9: das Budget-Feld `moon_order_search_sims` ist OPTIONAL. Eine
    /// eingefrorene Spec ohne das Feld muss weiter laden und denselben
    /// Default tragen; `0` (Nachsuche aus) ist gueltig, Bruchzahlen und
    /// negative Werte sind es nicht.
    #[test]
    fn search_config_from_spec_file_takes_moon_order_search_sims_as_optional_field() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_moonsims_{}.json", std::process::id()));
        let spec = |extra: &str| {
            format!(
                r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0{extra}, "heuristik_variante": "hv1"}}"#
            )
        };
        std::fs::write(&path, spec("")).unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect("Spec ohne moon_order_search_sims muss weiter laden");
        assert_eq!(cfg.moon_order_search_sims, MOON_ORDER_SEARCH_SIMS_DEFAULT);
        assert_eq!(MOON_ORDER_SEARCH_SIMS_DEFAULT, 256);
        for want in [0u32, 1, 64, 256, 1000] {
            std::fs::write(&path, spec(&format!(", \"moon_order_search_sims\": {want}"))).unwrap();
            let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("gueltiges Budget");
            assert_eq!(cfg.moon_order_search_sims, want);
        }
        for bad in ["-1", "0.5", "1000000"] {
            std::fs::write(&path, spec(&format!(", \"moon_order_search_sims\": {bad}"))).unwrap();
            let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
                .expect_err("ungueltiges Budget muss scheitern");
            assert!(msg.contains("moon_order_search_sims"), "{msg}");
        }
        std::fs::remove_file(&path).ok();
    }

    /// par.9, Env-Haelfte des Budgets: ungesetzt, leer und ungueltig ergeben
    /// alle den Default, gueltige Zahlen kommen an. Kein Panik-Pfad.
    #[test]
    fn read_moon_order_search_sims_env_defaults_and_rejects_invalid() {
        let _guard = SEARCH_CONFIG_ENV_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let name = "MOSAIC_MOON_ORDER_SEARCH_SIMS";
        let prev = std::env::var(name).ok();
        std::env::remove_var(name);
        assert_eq!(read_moon_order_search_sims_env(), MOON_ORDER_SEARCH_SIMS_DEFAULT);
        for want in [0u32, 32, 256, 4096] {
            std::env::set_var(name, want.to_string());
            assert_eq!(read_moon_order_search_sims_env(), want);
        }
        for bad in ["-1", "1.5", "nein", "", "   "] {
            std::env::set_var(name, bad);
            assert_eq!(
                read_moon_order_search_sims_env(),
                MOON_ORDER_SEARCH_SIMS_DEFAULT,
                "{bad:?} muss auf den Default zurueckfallen, ohne zu paniken"
            );
        }
        match prev {
            Some(v) => std::env::set_var(name, v),
            None => std::env::remove_var(name),
        }
    }

    /// `PREREG_dome_return_order.md` par.4: `return_order_mode` ist ein
    /// OPTIONALES Spec-Feld -- fehlt es, laedt die Spec mit Modus 0
    /// (Ziehreihenfolge, bitidentisch zum Bestand). Steht es drin, kommt es
    /// unveraendert an; alles ausserhalb 0..2 und jede gebrochene Zahl ist
    /// ein Fehler.
    #[test]
    fn search_config_from_spec_file_takes_return_order_mode_as_optional_field() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_returnorder_{}.json", std::process::id()));
        let spec = |extra: &str| {
            format!(
                r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0{extra}, "heuristik_variante": "hv1"}}"#
            )
        };
        std::fs::write(&path, spec("")).unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect("Spec ohne return_order_mode muss weiter laden");
        assert_eq!(cfg.return_order_mode, 0);
        for want in [0u8, 1, 2] {
            std::fs::write(&path, spec(&format!(", \"return_order_mode\": {want}"))).unwrap();
            let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("gueltiger Modus");
            assert_eq!(cfg.return_order_mode, want);
        }
        for bad in ["3", "-1", "1.5"] {
            std::fs::write(&path, spec(&format!(", \"return_order_mode\": {bad}"))).unwrap();
            let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
                .expect_err("ungueltiger Modus muss scheitern");
            assert!(msg.contains("return_order_mode"), "{msg}");
        }
        std::fs::remove_file(&path).ok();
    }

    /// `PREREG_start_dome_choice.md` par.9c: `start_by_search` ist ein
    /// OPTIONALES Spec-Feld. Die Zusage, die dieser Test haelt: die
    /// EINGEFRORENEN Artefakt-Specs tragen es nicht und muessen weiter
    /// laden -- sonst waere jede Elo-Kante gegen ein Artefakt tot. Erlaubt
    /// sind nur 0 und 1.
    #[test]
    fn search_config_from_spec_file_takes_start_by_search_as_optional_field() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_startsearch_{}.json", std::process::id()));
        let spec = |extra: &str| {
            format!(
                r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0{extra}, "heuristik_variante": "hv1"}}"#
            )
        };
        std::fs::write(&path, spec("")).unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect("Spec ohne start_by_search muss weiter laden");
        assert_eq!(cfg.start_by_search, 0, "fehlendes Feld = Handregel");
        for want in [0u8, 1] {
            std::fs::write(&path, spec(&format!(", \"start_by_search\": {want}"))).unwrap();
            let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("gueltiger Wert");
            assert_eq!(cfg.start_by_search, want);
        }
        for bad in ["2", "-1", "0.5"] {
            std::fs::write(&path, spec(&format!(", \"start_by_search\": {bad}"))).unwrap();
            let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
                .expect_err("ungueltiger Wert muss scheitern");
            assert!(msg.contains("start_by_search"), "{msg}");
        }
        std::fs::remove_file(&path).ok();
    }

    /// Default-AUS: ungesetzt liefert der Knopf 0 (Handregel). Zusammen mit
    /// `StartSearchParams::for_net` (self_play.rs) steht damit fest, dass
    /// ohne gesetzten Knopf KEIN Suchpfad erreichbar ist.
    #[test]
    fn start_by_search_is_off_by_default() {
        assert_eq!(read_start_by_search_env(), 0);
    }

    /// Die beiden ID-Helfer der Startsetzung muessen EXAKT das liefern, was
    /// `features::action_to_id` fuer dieselbe Aktion liefert -- sonst
    /// zoegen Prior und Trainingsziel an verschiedenen Stellen des
    /// 406er-Vektors. Gleiches Absicherungsmuster wie
    /// `action_to_id_direct_matches_json_path_across_random_games`.
    ///
    /// Die zweite Haelfte des Tests war der BEFUND, der die
    /// `choose_dome_slot`-Form noetig machte: der Record-Schluessel
    /// `"type": "dome"` fiel in `action_to_id` auf den Fallback 405, fuer
    /// JEDEN Slot und JEDE Rotation gleich. Seit dem Waechter vom 2026-09-12
    /// (features.rs: expliziter Zweig je Aktionstyp, harter Fehler statt
    /// Rueckfall) bildet `"dome"` auf dieselben IDs ab wie
    /// `choose_dome_slot`; der Test haelt jetzt diese Gleichheit fest.
    #[test]
    fn start_action_ids_match_action_to_id() {
        for d in 0..3usize {
            for r in 0..3usize {
                for c in 0..3usize {
                    let via_json = action_to_id(&json!({
                        "type": "choose_dome_slot",
                        "display_index": d, "slot_row": r, "slot_col": c,
                    }));
                    assert_eq!(via_json, start_slot_action_id(d, r, c), "d={d} r={r} c={c}");
                    assert!((328..=354).contains(&via_json));
                }
            }
        }
        for (i, rot) in [0u32, 90, 180, 270].iter().enumerate() {
            let via_json = action_to_id(&json!({"type": "choose_dome_rotation", "rotation": rot}));
            assert_eq!(via_json, start_rotation_action_id(*rot), "rot={rot}");
            assert_eq!(via_json, 391 + i);
        }
        // Historie (2026-09-12): `"dome"` hatte in `action_to_id` KEINEN Zweig
        // und fiel auf den Rueckfall 405 -- alle 27 Slot-Varianten auf EINER
        // ID, und zwar auf der von `dome_stack_peek`. Seit dem Waechter in
        // features.rs hat `"dome"` einen expliziten Zweig mit DERSELBEN
        // ID-Bildung wie `choose_dome_slot`; der Test haelt jetzt genau diese
        // Gleichheit fest (die `choose_dome_slot`-Form des Such-Records bleibt
        // richtig, sie ist nur nicht mehr die einzige, die trennt).
        let mut separated = std::collections::BTreeSet::new();
        for d in 0..3usize {
            for r in 0..3usize {
                for c in 0..3usize {
                    let id = action_to_id(&json!({
                        "type": "dome", "is_start": true,
                        "display_index": d, "slot_row": r, "slot_col": c, "rotation": 90,
                    }));
                    assert_eq!(id, start_slot_action_id(d, r, c), "dome d={d} r={r} c={c}");
                    separated.insert(id);
                }
            }
        }
        assert_eq!(
            separated.len(),
            27,
            "der Record-Schluessel 'dome' muss jeden (Platte, Slot) trennen -- 405 fuer alle war \
             der Defekt vom 2026-09-12"
        );
    }

    /// K4 par.3, reine Formel (Muster
    /// `envelope::search_shift_is_zero_when_off_or_in_round_five_and_bounded_by_c`):
    /// `C = 0` ergibt exakt 0, Runde 5 ergibt exakt 0, gleiche Schaetzer
    /// ergeben exakt 0, der Betrag bleibt unter `C`, und der Seitentausch
    /// dreht genau das Vorzeichen (Nullsumme per Konstruktion).
    #[test]
    fn round_estimate_shift_is_zero_when_off_or_in_round_five_and_bounded_by_c() {
        let p = ROUND_EST_B_PROFILE_DEFAULT;
        assert_eq!(round_estimate_shift_from(9.0, -3.0, 2, 0.0, &p), 0.0, "C = 0");
        assert_eq!(round_estimate_shift_from(9.0, -3.0, 5, 1.0, &p), 0.0, "Runde 5");
        assert_eq!(round_estimate_shift_from(9.0, -3.0, 6, 1.0, &p), 0.0, "jenseits Runde 5");
        assert_eq!(round_estimate_shift_from(4.0, 4.0, 3, 1.0, &p), 0.0, "E-Differenz 0");
        let s = round_estimate_shift_from(9.0, -3.0, 3, 0.2, &p);
        assert!(s > 0.0 && s < 0.2, "{s}");
        let mirrored = round_estimate_shift_from(-3.0, 9.0, 3, 0.2, &p);
        assert!((s + mirrored).abs() < 1e-12, "Antisymmetrie beim Seitentausch");
        // Die Skala ist RUNDENABHAENGIG (par.4: P90 waechst um Faktor 4 ueber
        // R1-R4) -- dieselbe Punktedifferenz wirkt frueh staerker als spaet.
        let r1 = round_estimate_shift_from(3.0, 0.0, 1, 1.0, &p);
        let r4 = round_estimate_shift_from(3.0, 0.0, 4, 1.0, &p);
        assert!(r1 > r4, "r1={r1} r4={r4}");
        assert_eq!(
            round_estimate_shift_from(3.0, 0.0, 0, 1.0, &p),
            r1,
            "Runde 0 wird wie Runde 1 gelesen"
        );
        // Exakte Formel je Runde, gegen die vier Werte aus par.4 Variante (a).
        for (round, b) in [(1u32, 3.0), (2, 8.0), (3, 10.0), (4, 12.0)] {
            let want = 0.5 * (6.0f64 / b).tanh();
            let got = round_estimate_shift_from(6.0, 0.0, round, 0.5, &p);
            assert!((got - want).abs() < 1e-12, "Runde {round}: {got} statt {want}");
        }
    }

    /// K4 am ZUSTAND: der Schaetzer je Seite ist genau der Rundenanteil aus
    /// `mcts.rs::player_total` OHNE `scoring_progress` (par.3), mit dem
    /// Vorzeichen, das `projected_unplaceable_penalty` selbst traegt; bei
    /// `C = 0` liefert der Zustands-Einstieg exakt 0 (kein Rechenpfad).
    #[test]
    fn round_estimate_points_matches_player_total_parts_and_is_off_at_c_zero() {
        let mut rng = StdRng::seed_from_u64(20260912);
        let mut checked = 0;
        for gi in 0..8u64 {
            let Some(state) = random_drafting_state(gi, 15, &mut rng) else { continue };
            assert_eq!(
                round_estimate_shift_state(&state, 0.0, &ROUND_EST_B_PROFILE_DEFAULT),
                0.0,
                "Spiel {gi}: C = 0 muss exakt 0 ergeben"
            );
            for pi in 0..2usize {
                let p = &state.players[pi];
                let want = f64::from(
                    crate::tiling_solver::solve_round_final_score(&state, pi) - p.score
                        + crate::round_end::projected_unplaceable_penalty(p),
                );
                assert!(
                    (round_estimate_points(&state, pi) - want).abs() < 1e-12,
                    "Spiel {gi}, Seite {pi}: Schaetzer weicht von der par.3-Formel ab"
                );
            }
            // Der Zustands-Einstieg verrechnet genau diese beiden Werte, in
            // dieser Reihenfolge, mit der Runde aus dem Zustand.
            let want = round_estimate_shift_from(
                round_estimate_points(&state, 0),
                round_estimate_points(&state, 1),
                state.round_number,
                0.3,
                &ROUND_EST_B_PROFILE_DEFAULT,
            );
            let got = round_estimate_shift_state(&state, 0.3, &ROUND_EST_B_PROFILE_DEFAULT);
            assert!((got - want).abs() < 1e-12, "Spiel {gi}: {got} statt {want}");
            checked += 1;
        }
        assert!(checked > 0, "kein Drafting-Zustand erzeugt -- Test darf nicht leer gruen sein");
    }

    /// K6 par.13.1, REINE Formel (Muster
    /// `round_estimate_shift_is_zero_when_off_or_in_round_five_and_bounded_by_c`):
    /// `w = 0` ergibt exakt 0 (Bau-Tor par.13.2 Punkt 1, Bitidentitaet bei 0),
    /// gleicher Fortschritt ergibt exakt 0, der Seitentausch dreht genau das
    /// Vorzeichen (NULLSUMME per Konstruktion, par.13.1), und die Norm ist
    /// exakt 18.
    #[test]
    fn special_unlock_shift_is_zero_when_off_and_is_antisymmetric() {
        // (a) Aus heisst aus -- auch bei maximaler Fortschrittsdifferenz.
        assert_eq!(special_unlock_shift_from(36.0, 0.0, 0.0), 0.0, "w = 0");
        assert_eq!(special_unlock_shift_from(0.0, 36.0, 0.0), 0.0, "w = 0, andere Seite");
        // Gleicher Fortschritt: nichts zu verschieben.
        assert_eq!(special_unlock_shift_from(7.5, 7.5, 0.5), 0.0, "U-Differenz 0");
        // (c) Nullsumme: shift(ich) = -shift(gegner).
        let s = special_unlock_shift_from(12.0, 3.0, 0.5);
        let mirrored = special_unlock_shift_from(3.0, 12.0, 0.5);
        assert!(s > 0.0, "{s}");
        assert!((s + mirrored).abs() < 1e-12, "Antisymmetrie beim Seitentausch: {s} / {mirrored}");
        // Exakte Formel und Norm 18 (par.13.1): w * (u0 - u1) / 18.
        assert_eq!(SPECIAL_UNLOCK_NORM, 18.0);
        assert!((special_unlock_shift_from(18.0, 0.0, 1.0) - 1.0).abs() < 1e-12);
        for (u0, u1, w) in [(12.0, 3.0, 0.5), (2.0, 9.0, 0.25), (36.0, 0.0, 1.0)] {
            let want = w * (u0 - u1) / 18.0;
            let got = special_unlock_shift_from(u0, u1, w);
            assert!((got - want).abs() < 1e-12, "({u0}, {u1}, {w}): {got} statt {want}");
        }
    }

    /// K6 am ZUSTAND: der Fortschritt je Seite ist genau
    /// `scoring::unlock_progress_beta` mit den AKTIVEN Wertungsplatten des
    /// Zustands, und bei `w = 0` liefert der Zustands-Einstieg exakt 0 -- kein
    /// Rechenpfad, kein Brettdurchlauf (Bau-Tor par.13.2 Punkt 1).
    #[test]
    fn special_unlock_shift_state_uses_board_progress_and_is_off_at_w_zero() {
        let mut rng = StdRng::seed_from_u64(20260917);
        let mut checked = 0;
        for gi in 0..8u64 {
            let Some(state) = random_drafting_state(gi, 15, &mut rng) else { continue };
            assert_eq!(
                special_unlock_shift_state(&state, 0.0, SPECIAL_UNLOCK_BETA_DEFAULT),
                0.0,
                "Spiel {gi}: w = 0 muss exakt 0 ergeben"
            );
            let want = special_unlock_shift_from(
                crate::scoring::unlock_progress_beta(
                    &state.players[0], &state.scoring_tile_ids, SPECIAL_UNLOCK_BETA_DEFAULT,
                ),
                crate::scoring::unlock_progress_beta(
                    &state.players[1], &state.scoring_tile_ids, SPECIAL_UNLOCK_BETA_DEFAULT,
                ),
                0.5,
            );
            let got = special_unlock_shift_state(&state, 0.5, SPECIAL_UNLOCK_BETA_DEFAULT);
            assert!((got - want).abs() < 1e-12, "Spiel {gi}: {got} statt {want}");
            // Nullsumme am Zustand: die Gegenseite bekommt exakt das Negative
            // (der Blattpfad rechnet `today_value[1] - shift`).
            let spiegel = special_unlock_shift_from(
                crate::scoring::unlock_progress_beta(
                    &state.players[1], &state.scoring_tile_ids, SPECIAL_UNLOCK_BETA_DEFAULT,
                ),
                crate::scoring::unlock_progress_beta(
                    &state.players[0], &state.scoring_tile_ids, SPECIAL_UNLOCK_BETA_DEFAULT,
                ),
                0.5,
            );
            assert!((got + spiegel).abs() < 1e-12, "Spiel {gi}: Nullsumme verletzt");
            checked += 1;
        }
        assert!(checked > 0, "kein Drafting-Zustand erzeugt -- Test darf nicht leer gruen sein");
        // Und der Knopf ist in der Nullkonfiguration aus (Default-Zusage).
        assert_eq!(search_config_off().special_unlock_w, 0.0);
        assert_eq!(search_config_off().special_unlock_beta, SPECIAL_UNLOCK_BETA_DEFAULT);
    }

    /// K6 (`PREREG_special_tile_yield.md` par.13.1): `special_unlock_w` und
    /// `special_unlock_beta` sind OPTIONALE Spec-Felder -- fehlen sie, laedt
    /// die Spec mit `w = 0` (Zweig unbetreten) und `beta = 2,0`. Stehen sie
    /// drin, kommen sie unveraendert an; negative und nicht-numerische Werte
    /// sind Fehler (Bau-Tor par.13.2 Punkt 1, Testauflage (d)).
    #[test]
    fn search_config_from_spec_file_takes_special_unlock_knobs_as_optional_fields() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_k6_{}.json", std::process::id()));
        let spec = |extra: &str| {
            format!(
                r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 1.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 1, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0{extra}, "heuristik_variante": "hv1"}}"#
            )
        };
        // Beide Felder fehlen: laedt, w = 0 und beta = Default.
        std::fs::write(&path, spec("")).unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap())
            .expect("Spec ohne die K6-Felder muss weiter laden");
        assert_eq!(cfg.special_unlock_w, 0.0);
        assert_eq!(cfg.special_unlock_beta, SPECIAL_UNLOCK_BETA_DEFAULT);
        // Beide gesetzt: kommen unveraendert an.
        std::fs::write(&path, spec(", \"special_unlock_w\": 0.5, \"special_unlock_beta\": 1.5")).unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("gueltige Werte");
        assert_eq!(cfg.special_unlock_w, 0.5);
        assert_eq!(cfg.special_unlock_beta, 1.5);
        // Nur `w` gesetzt: `beta` faellt auf den Default zurueck.
        std::fs::write(&path, spec(", \"special_unlock_w\": 0.25")).unwrap();
        let cfg = SearchConfig::from_spec_file(path.to_str().unwrap()).expect("nur w gesetzt");
        assert_eq!(cfg.special_unlock_w, 0.25);
        assert_eq!(cfg.special_unlock_beta, SPECIAL_UNLOCK_BETA_DEFAULT);
        // Negative Werte sind Fehler (beide Felder).
        for bad in [", \"special_unlock_w\": -0.25", ", \"special_unlock_beta\": -1.0"] {
            std::fs::write(&path, spec(bad)).unwrap();
            let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
                .expect_err("negativer Wert muss scheitern");
            assert!(msg.contains("special_unlock"), "{msg}");
            assert!(msg.contains(">= 0"), "{msg}");
        }
        // Nicht-numerische Werte sind Fehler.
        for bad in [", \"special_unlock_w\": \"0.5\"", ", \"special_unlock_beta\": null"] {
            std::fs::write(&path, spec(bad)).unwrap();
            let msg = SearchConfig::from_spec_file(path.to_str().unwrap())
                .expect_err("nicht-numerischer Wert muss scheitern");
            assert!(msg.contains("ist keine Zahl"), "{msg}");
        }
        std::fs::remove_file(&path).ok();
    }

    /// K3: das Profil muss genau fuenf Zahlen haben.
    #[test]
    fn search_config_from_spec_file_rejects_short_envelope_profile() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_k3profile_{}.json", std::process::id()));
        std::fs::write(&path, r#"{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.5], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv1"}"#).unwrap();
        let result = SearchConfig::from_spec_file(path.to_str().unwrap());
        std::fs::remove_file(&path).ok();
        let msg = result.expect_err("Profil mit 2 Zahlen muss scheitern");
        assert!(msg.contains("genau 5 Zahlen"), "{msg}");
    }

    /// K3-Knoepfe aus der Umgebung: Defaults (aus, aus, b01-Profil) und ein
    /// gesetztes Profil.
    #[test]
    fn search_config_from_env_envelope_defaults_and_profile() {
        let _guard = SEARCH_CONFIG_ENV_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        for n in ["MOSAIC_ENVELOPE_SEARCH_C", "MOSAIC_ENVELOPE_TILING_W", "MOSAIC_ENVELOPE_PROFILE"] {
            std::env::remove_var(n);
        }
        let cfg = SearchConfig::from_env();
        assert_eq!(cfg.envelope_search_c, 0.0);
        assert_eq!(cfg.envelope_tiling_w, 0.0);
        assert_eq!(cfg.envelope_profile, crate::envelope::ENVELOPE_PROFILE_DEFAULT);
        std::env::set_var("MOSAIC_ENVELOPE_PROFILE", "1, 0.75, 0.5, 0.25, 0");
        assert_eq!(SearchConfig::from_env().envelope_profile, [1.0, 0.75, 0.5, 0.25, 0.0]);
        std::env::set_var("MOSAIC_ENVELOPE_PROFILE", "1,0.5");
        assert_eq!(read_envelope_profile_env(), crate::envelope::ENVELOPE_PROFILE_DEFAULT, "zu kurz -> Default");
        std::env::remove_var("MOSAIC_ENVELOPE_PROFILE");
    }

    /// K1: eine Spec OHNE die beiden Score-Utility-Felder wird abgelehnt
    /// (Pflichtfeld-Regel, gleiche Zusage wie fuer `long_row_init_shaping_w`).
    #[test]
    fn search_config_from_spec_file_requires_score_utility_fields() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_k1missing_{}.json", std::process::id()));
        std::fs::write(&path, r#"{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "heuristik_variante": "hv1"}"#).unwrap();
        let result = SearchConfig::from_spec_file(path.to_str().unwrap());
        std::fs::remove_file(&path).ok();
        let msg = result.expect_err("Spec ohne score_utility_c muss scheitern");
        assert!(msg.contains("score_utility_c"), "Meldung muss das fehlende Feld nennen: {msg}");
    }

    /// K1-Knoepfe aus der Umgebung: Defaults `c = 0` (aus) und `b = 20`.
    #[test]
    fn search_config_from_env_score_utility_defaults() {
        let _guard = SEARCH_CONFIG_ENV_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        std::env::remove_var("MOSAIC_SCORE_UTILITY_C");
        std::env::remove_var("MOSAIC_SCORE_UTILITY_B");
        let cfg = SearchConfig::from_env();
        assert_eq!(cfg.score_utility_c, 0.0);
        assert_eq!(cfg.score_utility_b, SCORE_UTILITY_B_DEFAULT);
        assert_eq!(cfg.score_utility_root_margin, None);
    }

    /// K1-Knoepfe aus der Umgebung: gesetzte Werte kommen an (kein Cache).
    #[test]
    fn search_config_from_env_score_utility_reads_set_values() {
        let _guard = SEARCH_CONFIG_ENV_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let prev_c = std::env::var("MOSAIC_SCORE_UTILITY_C").ok();
        let prev_b = std::env::var("MOSAIC_SCORE_UTILITY_B").ok();
        std::env::set_var("MOSAIC_SCORE_UTILITY_C", "0.2");
        std::env::set_var("MOSAIC_SCORE_UTILITY_B", "10");
        let cfg = SearchConfig::from_env();
        assert_eq!(cfg.score_utility_c, 0.2);
        assert_eq!(cfg.score_utility_b, 10.0);
        for (name, prev) in [("MOSAIC_SCORE_UTILITY_C", prev_c), ("MOSAIC_SCORE_UTILITY_B", prev_b)] {
            match prev {
                Some(v) => std::env::set_var(name, v),
                None => std::env::remove_var(name),
            }
        }
    }

    /// K1 par.14.3, Paritaets-Gate Teil 1: `u(x0) = 0` (ein Blatt, das genau
    /// die Wurzelerwartung haelt, behaelt exakt den heutigen Blattwert) und
    /// Antisymmetrie um `x0`.
    #[test]
    fn score_utility_term_is_zero_at_root_margin_and_antisymmetric() {
        for x0 in [-30.0, 0.0, 12.5] {
            assert_eq!(score_utility_term(x0, x0, 0.2, 20.0), 0.0);
            for d in [0.5, 7.0, 30.0, 400.0] {
                let plus = score_utility_term(x0 + d, x0, 0.2, 20.0);
                let minus = score_utility_term(x0 - d, x0, 0.2, 20.0);
                assert!((plus + minus).abs() < 1e-12, "u({x0}+{d}) + u({x0}-{d}) = {}", plus + minus);
                assert!(plus > 0.0 && plus <= 0.2, "u in (0, c]: {plus}");
            }
        }
    }

    /// par.14.1, Zahlenbeispiel: +7 Punkte (eine Spalte) bei b = 20 und
    /// c = 0,2 ergeben 0,043; +30 Punkte "0,127" -- exakt sind es 0,1251
    /// (0,2 * 2/pi * atan(1,5)); die Prereg-Zahl ist gerundet, deshalb
    /// Toleranz 0,002. Nie mehr als 0,2.
    #[test]
    fn score_utility_term_matches_prereg_examples() {
        let u7 = score_utility_term(7.0, 0.0, 0.2, 20.0);
        let u30 = score_utility_term(30.0, 0.0, 0.2, 20.0);
        let u_inf = score_utility_term(1.0e9, 0.0, 0.2, 20.0);
        assert!((u7 - 0.043).abs() < 0.001, "u(+7) = {u7}");
        assert!((u30 - 0.1251).abs() < 0.0005, "u(+30) = {u30}");
        assert!((u_inf - 0.2).abs() < 1e-6 && u_inf <= 0.2, "Saettigung bei c: {u_inf}");
    }

    /// Margen-Ruecktransformation: `50 * atanh(p)` je Kopf, Differenz in
    /// Punkten; Klammerung bei |p| > 0,995 wird gemeldet; fehlender Kopf
    /// ergibt `None`.
    #[test]
    fn score_margin_points_matches_points_to_pts_and_flags_clamp() {
        let (x, clamped) = score_margin_points(&[0.2], &[-0.1]).unwrap();
        let expect = 50.0 * (0.2f32 as f64).atanh() - 50.0 * (-0.1f32 as f64).atanh();
        assert!((x - expect).abs() < 1e-12, "{x} vs {expect}");
        assert!(!clamped);
        let (_, clamped) = score_margin_points(&[0.999], &[0.0]).unwrap();
        assert!(clamped, "|p| > m_max muss als geklammert zaehlen");
        assert_eq!(score_margin_points(&[0.2], &[]), None);
        assert_eq!(score_margin_points(&[], &[0.2]), None);
    }

    /// Paritaets-Gate Teil 2: `with_root_margin` bei `c == 0` ist die
    /// unveraenderte Kopie (`x0` bleibt `None`); bei `c != 0` wird `x0` aus
    /// dem Wurzel-Forecast gesetzt und auf Spieler-0-Perspektive gedreht.
    #[test]
    fn with_root_margin_is_identity_when_c_is_zero_and_flips_for_player_one() {
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
        root.points_forecast = Some(0.2);
        root.opp_points_forecast = Some(-0.1);
        let off = search_config_off();
        assert_eq!(with_root_margin(&off, &root), off);
        let on = SearchConfig { score_utility_c: 0.2, ..off };
        let (x_ego, _) = score_margin_points(&[0.2], &[-0.1]).unwrap();
        root.state.current_player = 0;
        assert_eq!(with_root_margin(&on, &root).score_utility_root_margin, Some(x_ego));
        root.state.current_player = 1;
        assert_eq!(with_root_margin(&on, &root).score_utility_root_margin, Some(-x_ego));
        root.opp_points_forecast = None;
        assert_eq!(with_root_margin(&on, &root).score_utility_root_margin, None, "ohne Kopf kein x0");
    }

    /// `apply_score_utility`: Nullsummen-Additiv, Perspektivdrehung fuer
    /// Spieler 1, Klammerung auf [0, 1] mit Zaehlung; ohne `x0` unveraendert.
    #[test]
    fn apply_score_utility_is_zero_sum_perspective_aware_and_clamped() {
        let mut state = gumbel_test_node(0.0, 0, 0.0, 0).state;
        let cfg_no_x0 = SearchConfig { score_utility_c: 0.2, ..search_config_off() };
        assert_eq!(apply_score_utility([0.4, 0.6], &state, &[0.5], &[0.0], &cfg_no_x0), [0.4, 0.6]);
        let cfg = SearchConfig { score_utility_root_margin: Some(0.0), ..cfg_no_x0 };
        let (x, _) = score_margin_points(&[0.5], &[0.0]).unwrap();
        let u = score_utility_term(x, 0.0, 0.2, 20.0);
        assert!(u > 0.0);
        state.current_player = 0;
        let v0 = apply_score_utility([0.4, 0.6], &state, &[0.5], &[0.0], &cfg);
        assert!((v0[0] - (0.4 + u)).abs() < 1e-12 && (v0[1] - (0.6 - u)).abs() < 1e-12, "{v0:?}");
        state.current_player = 1;
        let v1 = apply_score_utility([0.4, 0.6], &state, &[0.5], &[0.0], &cfg);
        assert!((v1[0] - (0.4 - u)).abs() < 1e-12 && (v1[1] - (0.6 + u)).abs() < 1e-12, "{v1:?}");
        state.current_player = 0;
        let before = score_utility_stats();
        let vc = apply_score_utility([0.95, 0.05], &state, &[0.5], &[0.0], &cfg);
        assert_eq!(vc, [1.0, 0.0], "Klammerung auf [0, 1]");
        let after = score_utility_stats();
        assert_eq!(after.0 - before.0, 1);
        assert_eq!(after.2 - before.2, 1, "Einheits-Klammerung muss gezaehlt werden");
    }

    /// Ein unbekannter Variantenname ist ein harter Fehler, kein Rueckfall
    /// auf `hv1`. Ein stiller Rueckfall saehe wie der gewollte Lauf aus und
    /// waere der Bestandslauf -- genau der Messfehler vom 2026-08-26.
    #[test]
    fn search_config_from_spec_file_rejects_unknown_variant() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_badvariant_{}.json", std::process::id()));
        std::fs::write(&path, r#"{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv2_tippfehler"}"#).unwrap();
        let result = SearchConfig::from_spec_file(path.to_str().unwrap());
        assert!(result.is_err(), "unbekannte Variante muss abgewiesen werden");
        assert!(result.unwrap_err().contains("nicht mehr spielbar"));
        std::fs::remove_file(&path).ok();
    }

    /// Ein FEHLENDES Pflichtfeld ist ebenfalls ein Fehler -- eine Spec legt
    /// das Verhalten VOLLSTAENDIG fest (Welle-1-Regel).
    #[test]
    fn search_config_from_spec_file_requires_variant_field() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_novariant_{}.json", std::process::id()));
        std::fs::write(&path, r#"{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0}"#).unwrap();
        let result = SearchConfig::from_spec_file(path.to_str().unwrap());
        assert!(result.is_err(), "fehlende heuristik_variante muss abgewiesen werden");
        std::fs::remove_file(&path).ok();
    }

    /// Abnahme (c): unbekanntes Feld ist ein harter Fehler (kein stilles
    /// Ignorieren -- sonst maskiert ein Tippfehler eine ganze Messung).
    #[test]
    fn search_config_from_spec_file_rejects_unknown_field() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!("mosaic_test_spec_unknown_field_{}.json", std::process::id()));
        std::fs::write(&path, r#"{"implicit_minimax_alpha": 0.2, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "tpyo_feld": 1.0}"#).unwrap();
        let result = SearchConfig::from_spec_file(path.to_str().unwrap());
        assert!(result.is_err(), "unbekanntes Feld muss einen Fehler ergeben, nicht still ignoriert werden");
        std::fs::remove_file(&path).ok();
    }

    /// Abnahme (c): fehlende Datei ist ein Fehler.
    #[test]
    fn search_config_from_spec_file_rejects_missing_file() {
        let result = SearchConfig::from_spec_file("does_not_exist_mosaic_spec_probe.json");
        assert!(result.is_err(), "fehlende Spec-Datei muss einen Fehler ergeben");
    }

    #[test]
    fn root_completed_q_policy_pairs_each_action_with_its_own_probability() {
        // Wurzel mit einem besuchten Kind (Action::Pass) und zwei unbesuchten
        // Kandidaten (Action::DrawStackPeek, Action::ChooseDomeRotation(1)) --
        // prueft, dass `root_completed_q_policy` dieselben Zahlen wie
        // `improved_policy` liefert UND korrekt der jeweils richtigen Aktion
        // zuordnet (children zuerst, dann untried, wie `completed_q_per_candidate`).
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
        root.leaf_value = [0.4, 0.6];
        let mut child = gumbel_test_node(0.5, 3, 1.8, 1); // Q = 0.6
        child.action = Some(Action::Pass);
        let mut nodes = vec![root, child];
        nodes[0].children.push(1);
        nodes[0].untried.push((Action::DrawStackPeek, 0.3));
        nodes[0].untried.push((Action::ChooseDomeRotation(1), 0.2));

        let numeric = improved_policy(&nodes, 0);
        let paired = root_completed_q_policy(&nodes);
        assert_eq!(paired.len(), 3);

        let total: f64 = paired.iter().map(|(_, p)| p).sum();
        assert!((total - 1.0).abs() < 1e-9, "Policy muss zu 1.0 summieren, ist {total}");

        assert_eq!(paired[0].0, Action::Pass);
        assert!((paired[0].1 - numeric[0]).abs() < 1e-12);
        assert_eq!(paired[1].0, Action::DrawStackPeek);
        assert!((paired[1].1 - numeric[1]).abs() < 1e-12);
        assert_eq!(paired[2].0, Action::ChooseDomeRotation(1));
        assert!((paired[2].1 - numeric[2]).abs() < 1e-12);
    }

    #[test]
    fn root_completed_q_raw_reports_own_q_for_visited_and_vmix_for_unvisited_in_policy_order() {
        // Task #35 (Ranking-Loss-Vorlauf): gleicher Baum wie im
        // `root_completed_q_policy`-Test oben, aber diesmal wird die ROHE
        // completed-Q gegen die Handrechnung geprueft (nicht die Softmax-
        // Politik) -- UND dass die Aktions-Reihenfolge exakt der von
        // `root_completed_q_policy` entspricht (Voraussetzung dafuer, dass
        // sich `policy`- und `root_child_q`-JSON-Felder in self_play.rs rein
        // positionsbasiert zippen lassen).
        let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
        root.leaf_value = [0.4, 0.6];
        let mut child = gumbel_test_node(0.5, 3, 1.8, 1); // Q = 1.8/3 = 0.6, besucht
        child.action = Some(Action::Pass);
        let mut nodes = vec![root, child];
        nodes[0].children.push(1);
        nodes[0].untried.push((Action::DrawStackPeek, 0.3));
        nodes[0].untried.push((Action::ChooseDomeRotation(1), 0.2));

        let raw = root_completed_q_raw(&nodes);
        let policy = root_completed_q_policy(&nodes);
        assert_eq!(raw.len(), 3);
        assert_eq!(raw.len(), policy.len());
        for i in 0..raw.len() {
            assert_eq!(raw[i].0, policy[i].0, "Aktions-Reihenfolge muss zu root_completed_q_policy passen");
        }

        // Von Hand: besuchtes Kind traegt sein eigenes Q, unbesuchte Kandidaten
        // TEILEN sich denselben v_mix = (v(root) + N_total*mean_visited_q)/(1+N_total)
        // = (0.4 + 3*0.6)/4 = 0.55 (siehe `v_mix`-Kommentar).
        let vmix_expected = (0.4 + 3.0 * 0.6) / 4.0;
        assert_eq!(raw[0].0, Action::Pass);
        assert!((raw[0].1 - 0.6).abs() < 1e-12, "besuchtes Kind sollte eigenes Q=0.6 tragen, war {}", raw[0].1);
        assert_eq!(raw[1].0, Action::DrawStackPeek);
        assert!((raw[1].1 - vmix_expected).abs() < 1e-12);
        assert_eq!(raw[2].0, Action::ChooseDomeRotation(1));
        assert!((raw[2].1 - vmix_expected).abs() < 1e-12);
        // Q-Werte sind KEINE Wahrscheinlichkeiten -- keine Summe-zu-1-Erwartung
        // (anders als `root_completed_q_policy`).
    }

    // ── ISMCTS-Mehrfach-Determinisierung (Task #65) ─────────────────────────

    #[test]
    fn average_completed_q_policy_averages_matching_actions_across_worlds() {
        // Zwei synthetische "Welten" mit identischem Kandidatensatz (Pass
        // besucht, DrawStackPeek/ChooseDomeRotation(1) unbesucht), aber
        // unterschiedlichen Besuchs-/Wertstatistiken -- prueft, dass
        // `average_completed_q_policy` exakt das arithmetische Mittel der
        // Pro-Welt-`root_completed_q_policy`-Ausgaben liefert (Aktions-
        // Schluessel, siehe `NUM_DETERMINIZATIONS`-Kommentar).
        fn make_world(child_visits: u32, child_value: f64, root_leaf: [f64; 2]) -> Vec<Node> {
            let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
            root.leaf_value = root_leaf;
            let mut child = gumbel_test_node(0.5, child_visits, child_value, 1);
            child.action = Some(Action::Pass);
            let mut nodes = vec![root, child];
            nodes[0].children.push(1);
            nodes[0].untried.push((Action::DrawStackPeek, 0.3));
            nodes[0].untried.push((Action::ChooseDomeRotation(1), 0.2));
            nodes
        }

        let world1 = make_world(3, 1.8, [0.4, 0.6]); // Q_pass = 0.6
        let world2 = make_world(5, 2.0, [0.5, 0.5]); // Q_pass = 0.4
        let p1 = root_completed_q_policy(&world1);
        let p2 = root_completed_q_policy(&world2);
        let forest = vec![world1, world2];

        let averaged = average_completed_q_policy(&forest);
        assert_eq!(averaged.len(), 3);
        let total: f64 = averaged.iter().map(|(_, p)| p).sum();
        assert!((total - 1.0).abs() < 1e-9, "gemittelte Politik muss zu 1.0 summieren, ist {total}");

        for i in 0..3 {
            assert_eq!(averaged[i].0, p1[i].0, "Aktions-Reihenfolge sollte der ersten Welt folgen");
            assert_eq!(averaged[i].0, p2[i].0, "beide Welten sollten denselben Kandidatensatz haben");
            let expected = (p1[i].1 + p2[i].1) / 2.0;
            assert!(
                (averaged[i].1 - expected).abs() < 1e-9,
                "Aktion {:?}: gemittelt={} erwartet={}",
                averaged[i].0,
                averaged[i].1,
                expected
            );
        }
    }

    #[test]
    fn average_completed_q_raw_averages_raw_q_without_renormalizing_to_one() {
        // Task #35: gleiche zwei Welten wie im
        // `average_completed_q_policy`-Mittelungstest oben, diesmal auf der
        // ROHEN completed-Q -- prueft (a) arithmetisches Mittel je Aktion,
        // (b) KEINE Renormierung (Summe muss NICHT 1 sein, anders als bei der
        // Softmax-Politik), (c) Aktions-Reihenfolge identisch zu
        // `average_completed_q_policy` (Voraussetzung fuer positionsbasiertes
        // Zippen von `policy`/`root_child_q` im Self-Play-JSON).
        fn make_world(child_visits: u32, child_value: f64, root_leaf: [f64; 2]) -> Vec<Node> {
            let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
            root.leaf_value = root_leaf;
            let mut child = gumbel_test_node(0.5, child_visits, child_value, 1);
            child.action = Some(Action::Pass);
            let mut nodes = vec![root, child];
            nodes[0].children.push(1);
            nodes[0].untried.push((Action::DrawStackPeek, 0.3));
            nodes[0].untried.push((Action::ChooseDomeRotation(1), 0.2));
            nodes
        }

        let world1 = make_world(3, 1.8, [0.4, 0.6]); // Q_pass = 0.6
        let world2 = make_world(5, 2.0, [0.5, 0.5]); // Q_pass = 0.4
        let r1 = root_completed_q_raw(&world1);
        let r2 = root_completed_q_raw(&world2);
        let forest = vec![world1, world2];

        let averaged_raw = average_completed_q_raw(&forest);
        let averaged_policy = average_completed_q_policy(&forest);
        assert_eq!(averaged_raw.len(), 3);
        assert_eq!(averaged_raw.len(), averaged_policy.len());

        for i in 0..3 {
            assert_eq!(averaged_raw[i].0, r1[i].0);
            assert_eq!(averaged_raw[i].0, r2[i].0);
            assert_eq!(
                averaged_raw[i].0, averaged_policy[i].0,
                "root_child_q und policy muessen dieselbe Aktions-Reihenfolge haben (Index-Zip in self_play.rs)"
            );
            let expected = (r1[i].1 + r2[i].1) / 2.0;
            assert!(
                (averaged_raw[i].1 - expected).abs() < 1e-9,
                "Aktion {:?}: gemittelt={} erwartet={}",
                averaged_raw[i].0,
                averaged_raw[i].1,
                expected
            );
        }
        // Von Hand: v_mix1 = (0.4+3*0.6)/4 = 0.55, v_mix2 = (0.5+5*0.4)/6 = 0.41666...
        // gemittelte Summe = 0.5 (Pass) + 2*0.483333.. (die zwei unbesuchten,
        // teilen sich je Welt denselben v_mix) = 1.46666.. -- explizit WEIT
        // weg von 1.0, zum Nachweis, dass hier (anders als bei der
        // Softmax-Politik) keine Renormierung stattfindet.
        let vmix1 = (0.4 + 3.0 * 0.6) / 4.0;
        let vmix2 = (0.5 + 5.0 * 0.4) / 6.0;
        let expected_sum = (0.6 + 0.4) / 2.0 + 2.0 * ((vmix1 + vmix2) / 2.0);
        let sum: f64 = averaged_raw.iter().map(|(_, q)| q).sum();
        let sum_policy: f64 = averaged_policy.iter().map(|(_, p)| p).sum();
        assert!((sum_policy - 1.0).abs() < 1e-9, "Kontrollwert: Softmax-Politik MUSS zu 1 summieren");
        assert!((sum - expected_sum).abs() < 1e-9, "Summe={sum} erwartet={expected_sum}");
        assert!((sum - 1.0).abs() > 0.1, "rohe completed-Q darf (anders als die Politik) nicht auf 1.0 renormiert sein, Summe={sum}");
    }

    #[test]
    fn aggregate_root_child_stats_sums_visits_and_weighted_averages_q_across_worlds() {
        // Zwei Welten, beide besuchen Action::Pass als Wurzelkind mit
        // unterschiedlichen Besuchs-/Wertsummen -- Erwartung: Besuche werden
        // SUMMIERT (treibt Self-Plays besuchsbasierte Stichprobe ueber die
        // Welten-SUMME), Q = Sigma(Value)/Sigma(Besuche) -- NICHT das
        // einfache arithmetische Mittel der Pro-Welt-Q-Werte.
        fn make_world(child_visits: u32, child_value: f64) -> Vec<Node> {
            let mut root = gumbel_test_node(0.0, 0, 0.0, 0);
            root.leaf_value = [0.5, 0.5];
            let mut child = gumbel_test_node(0.5, child_visits, child_value, 1);
            child.action = Some(Action::Pass);
            let mut nodes = vec![root, child];
            nodes[0].children.push(1);
            nodes
        }
        let world1 = make_world(3, 1.8); // Q=0.6
        let world2 = make_world(5, 2.0); // Q=0.4
        let forest = vec![world1, world2];

        let stats = aggregate_root_child_stats(&forest);
        assert_eq!(stats.len(), 1);
        let (act, visits, q) = &stats[0];
        assert_eq!(*act, Action::Pass);
        assert_eq!(*visits, 8, "Besuche muessen SUMMIERT werden (3+5)");
        let expected_q = (1.8 + 2.0) / 8.0;
        assert!(
            (q - expected_q).abs() < 1e-9,
            "Q={q} erwartet={expected_q} (gewichteter Mittelwert, nicht einfacher Mittelwert der Pro-Welt-Qs)"
        );
    }

    #[test]
    fn split_sims_across_worlds_puts_remainder_on_first_world() {
        assert_eq!(split_sims_across_worlds(150, 3), vec![50, 50, 50]);
        assert_eq!(split_sims_across_worlds(151, 3), vec![51, 50, 50]);
        assert_eq!(split_sims_across_worlds(8, 1), vec![8]);
        assert_eq!(split_sims_across_worlds(7, 5), vec![3, 1, 1, 1, 1]);
    }

    /// Laedt das aktuelle Produktions-Modell fuer die beiden folgenden
    /// Perspektiven-/Vorzeichen-Tests (`evaluations/value head tests.txt`,
    /// Punkt 2, "klassische Vorzeichen-Unit-Tests"). Ueberspringt sich
    /// selbst (statt zu failen), falls die Datei lokal fehlt -- `models/`
    /// ist per `.gitignore` nicht Teil des Checkouts, ein frischer Klon
    /// haette also sonst einen harten Testfehler ohne jeden eigenen Fehler.
    /// Teil-2-Sonde zu `evaluations/PREREG_gpu_offloading.md`: **wie viele
    /// Blaetter je Sekunde kann die CPU erzeugen, wenn die Inferenz nichts
    /// mehr kostet?** Diese Zahl setzt den erreichbaren Batch (Little:
    /// Batch = Erzeugungsrate x GPU-Latenz) und war bisher ungemessen --
    /// ohne sie waere die Batchgroesse beim Bau geraten.
    ///
    /// KEIN Eingriff in die Suche. Statt eines Null-Evaluators im Suchpfad
    /// werden zwei getrennt messbare Groessen verrechnet:
    ///   Baumzeit = Gesamtzeit einer Suche - (Zahl der Evals x Zeit je Eval)
    /// Der Umbau eines Suchpfads fuer eine MESSUNG waere das schlechtere
    /// Werkzeug: er koennte still etwas anderes messen als das Original.
    ///
    /// VORBEHALT, der ins Protokoll gehoert: laeuft parallel eine Arena, sind
    /// beide Absolutwerte durch Kernkonkurrenz nach unten verzerrt. Das
    /// VERHAELTNIS Baum/Inferenz ist robuster, weil beide Seiten gleich
    /// betroffen sind. Vor dem Bau auf leerer Maschine wiederholen.
    #[test]
    #[ignore]
    fn teil2_leaf_generation_rate_probe() {
        use std::time::Instant;
        // Eigener Lader: `load_test_net()` zeigt auf `v10_best`, das es nicht
        // mehr gibt (NUM_ACTIONS-Wechsel hat Alt-Checkpoints entwertet). Hier
        // wird der aktuelle Champion gebraucht, weil die Messung seine
        // Eval-Kosten betrifft.
        let path = crate::net::test_model_path("engine_test.onnx");
        let net = Net::load_auto(path.to_str().unwrap()).unwrap_or_else(|e| panic!(
            "{path:?} nicht ladbar ({e}) -- Sonden-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        ));
        let mut seed_rng = StdRng::seed_from_u64(7);
        let state = random_drafting_state(7, 12, &mut seed_rng)
            .expect("kein Drafting-Zustand erzeugbar -- Sonden-Aufbau defekt, nicht still ueberspringen");

        // (1) Zeit je Eval, einzeln und als Paar (der Suchpfad nutzt beides).
        // Dispatch PRO NETZ -- der Champion ist 2D und braucht den
        // kombinierten Planes+Flat-Puffer, nicht den 708er-Flachvektor.
        let feats = crate::features::features_for_net(&net, &state);
        for _ in 0..20 {
            let _ = net.eval(&feats);
        }
        let reps = 200;
        let t0 = Instant::now();
        for _ in 0..reps {
            let _ = net.eval(&feats);
        }
        let per_eval_single = t0.elapsed().as_secs_f64() / reps as f64;

        let t0 = Instant::now();
        for _ in 0..reps {
            let _ = net.eval_pair(&feats, &feats);
        }
        let per_eval_pair = t0.elapsed().as_secs_f64() / (2 * reps) as f64;

        // (2) Gesamtzeit einer vollen Suche und ihre Eval-Zahl.
        let sims = 400u32;
        let mut rng = StdRng::seed_from_u64(4242);
        let t0 = Instant::now();
        let nodes = build_net_tree(
            &net, None, &state, sims, 1.5, false, &mut rng, None, None, &SearchConfig::from_env(),
        );
        let total = t0.elapsed().as_secs_f64();
        let n_nodes = nodes.len() as f64;

        let infer = n_nodes * per_eval_single;
        let tree = (total - infer).max(1e-9);
        let leaves_per_s_now = n_nodes / total;
        let leaves_per_s_free = n_nodes / tree;

        println!("TEIL 2 -- Blatt-Erzeugungsrate");
        println!("  Zeit je Eval: einzeln {:.3} ms, im Paar {:.3} ms",
                 per_eval_single * 1e3, per_eval_pair * 1e3);
        println!("  Suche {sims} Sims: {n_nodes:.0} Knoten in {:.3} s", total);
        println!("  davon Inferenz {:.3} s ({:.0} %), Baumarbeit {:.3} s ({:.0} %)",
                 infer, 100.0 * infer / total, tree, 100.0 * tree / total);
        println!("  Blaetter/s HEUTE (1 Thread):            {leaves_per_s_now:>9.0}");
        println!("  Blaetter/s bei KOSTENLOSER Inferenz:    {leaves_per_s_free:>9.0}");
        for threads in [11usize, 12] {
            let demand = leaves_per_s_free * threads as f64;
            println!("  -> {threads} Threads: Nachfrage {demand:>9.0} Evals/s");
        }
        // Little: erreichbarer Batch = Erzeugungsrate x GPU-Latenz.
        // GPU-Latenz bei Batch B = B / Evals_pro_s(B); gemessene Kennlinie:
        // Batch 128 -> 41.959/s (3,05 ms), 512 -> 162.635/s (3,15 ms).
        for (b, rate) in [(128.0, 41_959.0), (512.0, 162_635.0)] {
            let latency = b / rate;
            let inflight = leaves_per_s_free * 11.0 * latency;
            println!("  -> bei Batch {b:.0} (Latenz {:.2} ms): {inflight:.0} Blaetter gleichzeitig unterwegs",
                     latency * 1e3);
        }
    }

    /// Bis 2026-08-15 zeigte dieser Lader auf `alphazero_v10_best.onnx`, das es
    /// seit dem NUM_ACTIONS-Wechsel nicht mehr gibt, und gab bei Abwesenheit
    /// still `None` -- alle neun abhaengigen Tests liefen seither LEER-GRUEN,
    /// ohne je zu pruefen (Architektur-Fahrplan Punkt 2, Inventar 2026-08-15).
    /// Jetzt: amtierender Champion + harter Fehler statt Skip (Nutzer-Regel:
    /// nie leer gruen; Praezedenz `self_play.rs::load_test_net_for_gating`).
    fn load_test_net() -> Net {
        let path = crate::net::test_model_path("engine_test.onnx");
        Net::load_auto(path.to_str().unwrap()).unwrap_or_else(|e| panic!(
            "{path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        ))
    }

    /// K7 (`PREREG_entity_search_generations.md` par.6): ein mit `export_onnx`
    /// erzeugtes kleines Netz OHNE Mondkopf (auch ohne ownership/endgame;
    /// Erzeuger `tools/build_nomoon_test_onnx.py`) laedt, wertet aus und sucht
    /// ohne Panik. Der Mond-Leser faellt auf Nullen zurueck, Plackett-Luce
    /// verteilt die Mondreihenfolgen damit gleichmaessig.
    #[test]
    fn k7_net_without_moon_loads_and_searches() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/net_k7_nomoon.onnx");
        let net = Net::load_auto(path.to_str().unwrap())
            .unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e}) -- Fixture fehlt, nie leer gruen"));
        assert!(!net.has_moon_head(), "Fixture darf keinen moon-Ausgang haben");
        assert!(!net.has_own_head());
        assert!(net.has_opp_head());
        assert_eq!(net.policy_width(), Some(NUM_ACTIONS));

        let mut rng = StdRng::seed_from_u64(2026_11_30);
        let state = (0..20u64)
            .find_map(|t| random_drafting_state(t, 3, &mut rng))
            .expect("Drafting-Stellung");
        let feats = crate::features::features_for_net(&net, &state);
        let (policy, value, moon, points) = net.eval(&feats).expect("eval");
        assert_eq!(policy.len(), NUM_ACTIONS);
        assert_eq!(value.len(), 1);
        assert!(moon.is_empty(), "ohne Mondkopf ist der Mond-Vektor leer");
        assert_eq!(points.len(), 1, "points per Name gelesen, nicht der Ausgang auf Index 2");
        let refs: Vec<&[f32]> = vec![feats.as_slice(); 3];
        let rows = net.eval_batch_ex(&refs).expect("eval_batch_ex");
        assert_eq!(rows.len(), 3);
        for r in &rows {
            assert!(r.2.is_empty() && r.5.is_empty());
            assert_eq!((r.3.len(), r.4.len()), (1, 1));
        }

        assert_eq!(net_moon_scores(&net, &state), [0.0f32; 5]);
        let seq = [TileColor::Rot, TileColor::Blau, TileColor::Gelb];
        let perm = [TileColor::Gelb, TileColor::Rot, TileColor::Blau];
        assert_eq!(plackett_luce_prob(&[0.0; 5], &seq), plackett_luce_prob(&[0.0; 5], &perm));

        let priors = drafting_action_priors(&net, &state);
        assert!(!priors.is_empty());
        let total: f32 = priors.iter().map(|(_, p)| *p).sum();
        // Summe <= 1, nicht == 1: der Prior-Cutoff in `build_untried_actions`
        // laesst Masse kleiner Kandidaten weg (gemessen hier 0,95).
        assert!(priors.iter().all(|(_, p)| p.is_finite() && *p >= 0.0) && total > 0.0 && total <= 1.0 + 1e-3,
                "Summe {total}");
        let action = net_search_drafting_action(&net, &state, 16, 1.5, false, &mut rng,
                                                &SearchConfig::from_env());
        assert!(action.is_some(), "Suchschritt ohne Mondkopf liefert einen Zug");
    }

    /// Eigene Entity-Inferenz (`entity_infer.rs`, 2026-11-30) gegen tract auf
    /// dem getrackten Entity-Fixture: Drafting-Stellungen aus Zufallspartien,
    /// Einzel- und Batch-Pfad. Toleranz 1e-4 absolut (Fixture klein, d=8).
    #[test]
    fn entity_native_matches_tract_on_fixture_states() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/net_k7_nomoon.onnx");
        let net = Net::load_auto_forcing_native(path.to_str().unwrap())
            .unwrap_or_else(|e| panic!("{path:?}: native Inferenz nicht ladbar ({e}) -- nie leer gruen"));
        assert!(net.native_active());
        let mut rng = StdRng::seed_from_u64(2026_11_30_1);
        let mut feats_all: Vec<Vec<f32>> = Vec::new();
        for t in 0..400u64 {
            if feats_all.len() >= 120 {
                break;
            }
            if let Some(st) = random_drafting_state(t, (t % 25) as u32, &mut rng) {
                feats_all.push(crate::features::features_for_net(&net, &st));
            }
        }
        assert!(feats_all.len() >= 60, "zu wenige Stellungen: {}", feats_all.len());
        let mut worst = 0.0f32;
        for f in &feats_all {
            let got = net.eval_ex(f).expect("nativ");
            let want = net.eval_batch_ex_tract(&[f.as_slice()]).expect("tract").remove(0);
            worst = worst.max(crate::net::max_abs_diff_rows(&[want], &[got]));
        }
        let refs: Vec<&[f32]> = feats_all.iter().take(7).map(|v| v.as_slice()).collect();
        let got_b = net.eval_batch_ex(&refs).expect("nativ batch");
        let want_b = net.eval_batch_ex_tract(&refs).expect("tract batch");
        worst = worst.max(crate::net::max_abs_diff_rows(&want_b, &got_b));
        let ((pa, va, _, _), (pb, vb, _, _)) = net.eval_pair(&feats_all[0], &feats_all[1]).expect("pair");
        let (p0, v0, _, _) = net.eval(&feats_all[0]).expect("eval");
        let (p1, v1, _, _) = net.eval(&feats_all[1]).expect("eval");
        assert!(pa.iter().zip(&p0).chain(pb.iter().zip(&p1)).all(|(a, b)| (a - b).abs() < 1e-5));
        assert!((va[0] - v0[0]).abs() < 1e-6 && (vb[0] - v1[0]).abs() < 1e-6);
        assert!(worst < 1e-4, "max. Abweichung nativ/tract {worst} auf {} Stellungen", feats_all.len());
    }

    /// Ein Suchschritt laeuft mit der eigenen Entity-Inferenz.
    #[test]
    fn entity_native_search_step_runs() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/net_k7_nomoon.onnx");
        let net = Net::load_auto_forcing_native(path.to_str().unwrap())
            .unwrap_or_else(|e| panic!("{path:?}: native Inferenz nicht ladbar ({e}) -- nie leer gruen"));
        let mut rng = StdRng::seed_from_u64(77);
        let state = (0..20u64).find_map(|t| random_drafting_state(t, 4, &mut rng)).expect("Drafting-Stellung");
        let action = net_search_drafting_action(&net, &state, 32, 1.5, false, &mut rng, &SearchConfig::from_env());
        assert!(action.is_some(), "Suchschritt mit nativer Inferenz liefert einen Zug");
    }

    /// Spielt ein paar zufaellige Drafting-Zuege aus `Game::start` heraus
    /// (kein Tiling -- reicht fuer die Value-Head-Perspektiventests unten,
    /// die nur reale, unterschiedliche Drafting-Stellungen brauchen).
    /// Gibt `None`, falls die Drafting-Phase vor Ablauf der Schritte endet.
    fn random_drafting_state<R: Rng + ?Sized>(seed_tag: u64, steps: u32, rng: &mut R) -> Option<GameState> {
        let ids = crate::scoring::sample_valid_scoring_ids(3, rng);
        let mut game = Game::start(
            [format!("A{seed_tag}"), format!("B{seed_tag}")],
            (seed_tag % 2) as usize,
            ids,
            rng,
        );
        // Startkuppel-Platzierung überspringen -- seit dem R5-Gate
        // (Vollaudit 2026-07-21) lehnt apply_drafting sonst alles ab.
        for p in game.state.players.iter_mut() {
            p.start_tile_pending = false;
        }
        for _ in 0..steps {
            if game.state.phase != Phase::Drafting {
                return None;
            }
            let actions = drafting_actions(&game.state);
            if actions.is_empty() {
                return None;
            }
            let a = actions.choose(rng).unwrap().clone();
            let _ = game.apply_drafting(&a);
        }
        (game.state.phase == Phase::Drafting).then_some(game.state)
    }

    /// Laedt das Modell fuer den `BATCH_ROOT_EXPANSION`-Paritaetstest unten
    /// -- `load_test_net()` (oben) haengt an `alphazero_v10_best.onnx`, das
    /// im aktuellen Modell-Bestand nicht mehr vorhanden ist (gleicher Befund
    /// wie bei den Task-#14-PCR-Tests in `self_play.rs`/den `eval_batch`-
    /// Tests in `net.rs`). Bewusst der AMTIERENDE Champion (nicht ein flaches
    /// Modell) -- das ist der eigentliche Zielpunkt dieses Perf-Auftrags (die
    /// 1,46x-2D-Inferenzkosten druecken), der Paritaetstest soll also genau
    /// die Champion-Architektur (`PlanesPlusFlat`-Layout, ZWEI ONNX-Graph-
    /// Inputs) abdecken, nicht nur den einfacheren flachen Pfad.
    ///
    /// Aufloesung ueber `models/champion.txt` statt hartem Namen
    /// (Nutzer-Randbedingung 2026-08-28: "es gibt immer nur einen Champion,
    /// Alt-Champions koennen rausrotieren") -- hier stand bis dahin
    /// `alphazero_v19_2d_best.onnx`, also ein Alt-Champion zweier
    /// Generationen zurueck. Der Test prueft MECHANIK (batched vs.
    /// sequenzielle Wurzelexpansion desselben Netzes gegen sich selbst);
    /// welches Netz das ist, ist fuer die Zusicherung unerheblich, solange
    /// es die 2D-Architektur traegt.
    fn load_batching_test_net() -> Net {
        let path = crate::net::test_champion_model_path();
        Net::load_auto(path.to_str().unwrap()).unwrap_or_else(|e| panic!(
            "{path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        ))
    }

    /// Perf-Auftrag (2026-08-02) -- Kernabsicherung fuer `BATCH_ROOT_EXPANSION`:
    /// `build_gumbel_tree_inner` mit `batch_root_expansion=true` muss bei
    /// IDENTISCHEM Seed (a) dieselbe Gesamt-Besuchszahl an der Wurzel
    /// liefern (Sim-Buchhaltung unveraendert, siehe
    /// `batched_expand_root_candidates`-Doku), (b) pro Wurzelkind dieselbe
    /// Besuchszahl (Kontrollfluss/RNG bis zur Kandidatenauswahl ist in
    /// beiden Pfaden identischer Code, siehe Kommentar an der Aufrufstelle)
    /// und (c) dieselben Q-Werte wie der unbatchte Pfad liefern.
    ///
    /// GEMESSENES ERGEBNIS (2026-08-02, gegen `v19_2d_best` UND zusaetzlich
    /// gegen ein flaches Modell `v18_best` von Hand geprueft, sims=400,
    /// m_prime=16): root_q UND alle 16 Wurzelkind-Q-Werte sind
    /// BIT-IDENTISCH (`f64::to_bits()`-Vergleich, nicht nur "innerhalb
    /// Toleranz") zwischen batched und unbatcht -- kein messbarer
    /// Gleitkomma-Summationsreihenfolge-Effekt in der Praxis, obwohl
    /// theoretisch moeglich (siehe `BATCH_ROOT_EXPANSION`-Doku). Die
    /// Toleranz unten (1e-4) bleibt trotzdem als Sicherheitsmarge stehen
    /// (kein Anspruch auf Bit-Identitaet ueber alle Hardware-/tract-
    /// Versionen hinweg, gleiches Vorsichtsprinzip wie
    /// `net::eval_pair_matches_two_single_evals`s 1e-5) -- der eigentliche
    /// Befund (bit-identisch HEUTE) gehoert in den Auftragsbericht, nicht in
    /// eine ueberscharfe Assertion, die auf einer anderen Maschine flackern
    /// koennte.
    #[test]
    fn batched_root_expansion_matches_sequential_within_tolerance() {
        let net = load_batching_test_net();
        let mut state_rng = StdRng::seed_from_u64(2026_08_02);
        let Some(state) = random_drafting_state(1, 0, &mut state_rng) else {
            panic!("random_drafting_state(steps=0) sollte immer den frischen Runde-1-Zustand liefern");
        };

        let sims = 400u32; // Produktions-Standard -- ergibt m_prime=GUMBEL_TOP_M=16, deckt den vollen eval_batch-Bereich ab.
        let mut rng_unbatched = StdRng::seed_from_u64(555_555);
        let nodes_unbatched = build_gumbel_tree_inner(
            &net, None, &state, sims, false, &mut rng_unbatched, None, false, &SearchConfig::from_env(),
        );
        let mut rng_batched = StdRng::seed_from_u64(555_555);
        let nodes_batched = build_gumbel_tree_inner(
            &net, None, &state, sims, false, &mut rng_batched, None, true, &SearchConfig::from_env(),
        );

        assert_eq!(
            nodes_unbatched[0].visits, nodes_batched[0].visits,
            "Gesamtbesuchszahl an der Wurzel muss identisch sein (gleiche Sim-Buchhaltung)"
        );
        let root_q_u = nodes_unbatched[0].value / (nodes_unbatched[0].visits.max(1) as f64);
        let root_q_b = nodes_batched[0].value / (nodes_batched[0].visits.max(1) as f64);
        assert!(
            (root_q_u - root_q_b).abs() < 1e-4,
            "root_q weicht zu stark ab: unbatcht={root_q_u} batched={root_q_b}"
        );

        let stats_u = root_child_stats_from_nodes(&nodes_unbatched);
        let stats_b = root_child_stats_from_nodes(&nodes_batched);
        assert_eq!(stats_u.len(), stats_b.len(), "gleiche Anzahl besuchter Wurzelkinder erwartet");
        // Nach der Aktion selbst abgeglichen (nicht nach Position): die
        // Kandidaten-EXPANSIONSREIHENFOLGE ist identisch (siehe oben), aber
        // `nodes[0].children`s finale Reihenfolge unterscheidet sich
        // zwischen "alle Kandidaten zuerst" (batched) und "je Kandidat
        // interleaved mit seinen Tiefenbesuchen" (unbatcht).
        let map_b: std::collections::HashMap<String, (u32, f64)> =
            stats_b.iter().map(|(a, v, q)| (format!("{a:?}"), (*v, *q))).collect();
        let mut total_visits_u = 0u32;
        let mut total_visits_b_matched = 0u32;
        for (a, v_u, q_u) in &stats_u {
            total_visits_u += v_u;
            let key = format!("{a:?}");
            let (v_b, q_b) = *map_b.get(&key).unwrap_or(&(0, 0.0));
            assert_eq!(*v_u, v_b, "Besuchszahl fuer Aktion {key} weicht ab");
            total_visits_b_matched += v_b;
            if *v_u > 0 {
                assert!(
                    (q_u - q_b).abs() < 1e-4,
                    "Q fuer Aktion {key} weicht zu stark ab: unbatcht={q_u} batched={q_b}"
                );
            }
        }
        assert_eq!(total_visits_u, total_visits_b_matched, "Summe der Kind-Besuche muss uebereinstimmen");
    }

    /// Interleavte Latenz-Nachmessung `BATCH_ROOT_EXPANSION` an/aus (Perf-
    /// Auftrag 2026-08-02, Deliverable 4), direkt ueber
    /// `build_gumbel_tree_inner` (umgeht die Compile-Zeit-Konstante, siehe
    /// deren Doku) statt zweier getrennter Prozesslaeufe mit manuellem
    /// Konstanten-Umschalten -- INTERLEAVED innerhalb DESSELBEN Prozesses
    /// haelt Lastschwankungen (auf dieser Maschine liefen beim ersten Lauf
    /// parallel die PCR-A/B-Kampagnen) beiderseits gleich, macht das
    /// VERHAELTNIS robust (gleiches Messdesign-Prinzip wie
    /// `examples/latency_2d_vs_flat.rs`). Gemessenes Ergebnis (2026-08-02,
    /// `v19_2d_best`, sims=400, n=60, unter erheblicher Fremdlast durch die
    /// PCR-Kampagnen -- absolute Zeiten dadurch stark aufgeblaeht, ~750ms
    /// statt der ~2-4ms einer unbelasteten Maschine, aber das VERHAELTNIS
    /// bleibt aussagekraeftig): `ratio(on/off) ≈ 1.01` -- KEIN messbarer
    /// Geschwindigkeitsgewinn (siehe Auftragsbericht fuer die Einordnung:
    /// die gebuendelten `m_prime<=16` Erstexpansionen sind nur ein kleiner
    /// Bruchteil der insgesamt `sims` Netz-Aufrufe pro Zug).
    /// `#[ignore]`: kein Teil des normalen `cargo test`-Laufs (reine
    /// Zeitmessung, kein Korrektheits-Test -- der ist
    /// `batched_root_expansion_matches_sequential_within_tolerance` oben),
    /// manuell via `cargo test --release batch_root_expansion_latency_bench
    /// -- --ignored --nocapture` startbar, z.B. fuer eine Nachmessung ohne
    /// Fremdlast.
    #[test]
    #[ignore]
    fn batch_root_expansion_latency_bench() {
        let net = load_batching_test_net();
        let mut state_rng = StdRng::seed_from_u64(2026_08_02);
        let Some(state) = random_drafting_state(1, 0, &mut state_rng) else {
            panic!("random_drafting_state(steps=0) sollte immer den frischen Runde-1-Zustand liefern");
        };
        let sims = 400u32;
        const WARMUP: usize = 5;
        const RUNS: usize = 60;

        for i in 0..WARMUP {
            let mut rng = StdRng::seed_from_u64(i as u64);
            let _ = build_gumbel_tree_inner(
                &net, None, &state, sims, false, &mut rng, None, false, &SearchConfig::from_env(),
            );
            let _ = build_gumbel_tree_inner(
                &net, None, &state, sims, false, &mut rng, None, true, &SearchConfig::from_env(),
            );
        }

        let mut times_off = Vec::with_capacity(RUNS);
        let mut times_on = Vec::with_capacity(RUNS);
        for i in 0..RUNS {
            let mut rng_off = StdRng::seed_from_u64(1000 + i as u64);
            let t = std::time::Instant::now();
            let _ = build_gumbel_tree_inner(
                &net, None, &state, sims, false, &mut rng_off, None, false, &SearchConfig::from_env(),
            );
            times_off.push(t.elapsed().as_secs_f64() * 1000.0);

            let mut rng_on = StdRng::seed_from_u64(1000 + i as u64);
            let t = std::time::Instant::now();
            let _ = build_gumbel_tree_inner(
                &net, None, &state, sims, false, &mut rng_on, None, true, &SearchConfig::from_env(),
            );
            times_on.push(t.elapsed().as_secs_f64() * 1000.0);
        }
        let median = |v: &mut Vec<f64>| -> f64 {
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            v[v.len() / 2]
        };
        let m_off = median(&mut times_off.clone());
        let m_on = median(&mut times_on.clone());
        eprintln!(
            "BATCH_ROOT_EXPANSION off med={m_off:.3}ms  on med={m_on:.3}ms  ratio(on/off)={:.3}  n={RUNS} sims={sims}",
            m_on / m_off
        );
    }

    #[test]
    fn build_determinized_forest_with_n_equals_1_matches_single_tree_stats_and_policy() {
        // (a) NUM_DETERMINIZATIONS<=1 ist byte-identisch zum Alt-Verhalten --
        // die drei Produktions-Einstiege routen bei <=1 zwar NICHT durch die
        // Forest-/Aggregations-Maschinerie (siehe deren Code, bewusst
        // unveraendert), aber selbst WENN man `build_determinized_forest`
        // mit n=1 aufruft, muss das aggregierte Ergebnis exakt dem direkten
        // `build_net_tree`-Aufruf mit identischem RNG-Seed entsprechen --
        // Sicherheitsnetz, falls ein zukuenftiges Refactoring den
        // <=1-Sonderfall an den Aufrufstellen versehentlich entfernt.
        let net = load_test_net();
        let mut rng_state = StdRng::seed_from_u64(777);
        let state = random_drafting_state(1, 10, &mut rng_state).expect("Testzustand sollte auswertbar sein");

        let mut rng_a = StdRng::seed_from_u64(999);
        let nodes = build_net_tree(
            &net, None, &state, 8, DEFAULT_C_PUCT, false, &mut rng_a, None, None, &SearchConfig::from_env(),
        );
        let direct_stats = root_child_stats_from_nodes(&nodes);
        let direct_policy = root_completed_q_policy(&nodes);

        let mut rng_b = StdRng::seed_from_u64(999);
        let forest = build_determinized_forest(
            &net, None, &state, 8, DEFAULT_C_PUCT, false, 1, &mut rng_b, &SearchConfig::from_env(),
        );
        assert_eq!(forest.len(), 1, "n=1 sollte genau einen Baum liefern");
        let forest_stats = aggregate_root_child_stats(&forest);
        let forest_policy = average_completed_q_policy(&forest);

        assert_eq!(direct_stats.len(), forest_stats.len());
        for ((a1, v1, q1), (a2, v2, q2)) in direct_stats.iter().zip(forest_stats.iter()) {
            assert_eq!(a1, a2, "Aktionsreihenfolge muss uebereinstimmen");
            assert_eq!(v1, v2, "Besuche muessen bei n=1 identisch sein");
            assert!((q1 - q2).abs() < 1e-12, "Q muss bei n=1 identisch sein: {q1} vs {q2}");
        }
        assert_eq!(direct_policy.len(), forest_policy.len());
        for ((a1, p1), (a2, p2)) in direct_policy.iter().zip(forest_policy.iter()) {
            assert_eq!(a1, a2, "Aktionsreihenfolge muss uebereinstimmen");
            assert!((p1 - p2).abs() < 1e-9, "completed-Q-Politik muss bei n=1 identisch sein: {p1} vs {p2}");
        }
    }

    #[test]
    fn build_determinized_forest_draws_three_different_determinizations_at_n_equals_3() {
        // (b) Kernanforderung Task #65: bei n=3 muessen drei GENUIN
        // unterschiedliche Determinisierungen gezogen werden (nicht dieselbe
        // Welt dreimal) -- `dome_tile_pool`-Reihenfolge NACH der Wurzel-
        // Determinisierung ist der direkteste Zeuge dafuer (siehe
        // `determinize_hidden_information`, `DETERMINIZE_ROOT_HIDDEN_INFO`
        // ist Standard `true`). Gleicher RNG-Strom (ein einziges `rng`,
        // wie `build_determinized_forest` es an `build_net_tree` weiterreicht)
        // muss trotzdem drei verschiedene Ziehungen liefern.
        let net = load_test_net();
        let mut rng = StdRng::seed_from_u64(2468);
        let state = random_drafting_state(2, 10, &mut rng).expect("Testzustand sollte auswertbar sein");
        assert!(
            state.dome_tile_pool.len() >= 3,
            "Testvoraussetzung: genug Platten im verdeckten Stapel fuer eine aussagekraeftige Mischung"
        );

        let forest = build_determinized_forest(
            &net, None, &state, 6, DEFAULT_C_PUCT, false, 3, &mut rng, &SearchConfig::from_env(),
        );
        assert_eq!(forest.len(), 3);
        let pools: Vec<Vec<usize>> = forest
            .iter()
            .map(|nodes| nodes[0].state.dome_tile_pool.iter().map(|t| t.tile_id).collect())
            .collect();
        assert_ne!(pools[0], pools[1], "Welt 1 und 2 sollten unterschiedliche dome_tile_pool-Reihenfolgen ziehen");
        assert_ne!(pools[1], pools[2], "Welt 2 und 3 sollten unterschiedliche dome_tile_pool-Reihenfolgen ziehen");
        assert_ne!(pools[0], pools[2], "Welt 1 und 3 sollten unterschiedliche dome_tile_pool-Reihenfolgen ziehen");
    }

    #[test]
    fn hybrid_search_with_equal_nets_matches_plain_search() {
        // Task #88 (Hybrid-Suche, kausaler Kopf-Test) -- WICHTIGSTER Korrekt-
        // heitstest fuer den neuen Hybrid-Codepfad: `net_policy` UND `net_value`
        // als DIESELBE Referenz muss den `same_net`-Kurzschluss in `make_node`
        // greifen lassen (siehe dortiger Kommentar) -- das Ergebnis muss dann
        // BYTE-IDENTISCH zur normalen (Nicht-Hybrid) Suche sein, sonst haette
        // jede kuenftige 2x2-Messung keinen sauberen A=B-Referenzpunkt. Prueft
        // volle Wurzel-Statistik (Besuche, Q), completed-Q-Politik UND die
        // finale Zugwahl, ueber mehrere zufaellige Stellungen und Sims-Budgets.
        let net = load_test_net();
        let mut setup_rng = StdRng::seed_from_u64(4242);
        let mut checked = 0;
        for gi in 0..6u64 {
            let Some(state) = random_drafting_state(gi, 12, &mut setup_rng) else { continue };
            for &sims in &[8u32, 24] {
                let mut rng_plain = StdRng::seed_from_u64(1000 + gi);
                let nodes_plain = build_net_tree(
                    &net, None, &state, sims, DEFAULT_C_PUCT, false, &mut rng_plain, None, None,
                    &SearchConfig::from_env(),
                );
                let stats_plain = root_child_stats_from_nodes(&nodes_plain);
                let policy_plain = root_completed_q_policy(&nodes_plain);
                let action_plain =
                    select_final_root_child(&nodes_plain).and_then(|i| nodes_plain[i].action.clone());

                let mut rng_hybrid = StdRng::seed_from_u64(1000 + gi);
                let nodes_hybrid = build_net_tree(
                    &net,
                    Some(&net),
                    &state,
                    sims,
                    DEFAULT_C_PUCT,
                    false,
                    &mut rng_hybrid,
                    None,
                    None,
                    &SearchConfig::from_env(),
                );
                let stats_hybrid = root_child_stats_from_nodes(&nodes_hybrid);
                let policy_hybrid = root_completed_q_policy(&nodes_hybrid);
                let action_hybrid =
                    select_final_root_child(&nodes_hybrid).and_then(|i| nodes_hybrid[i].action.clone());

                assert_eq!(
                    nodes_plain.len(),
                    nodes_hybrid.len(),
                    "Spiel {gi} sims={sims}: Baumgroesse weicht ab"
                );
                assert_eq!(stats_plain.len(), stats_hybrid.len());
                for ((a1, v1, q1), (a2, v2, q2)) in stats_plain.iter().zip(stats_hybrid.iter()) {
                    assert_eq!(a1, a2, "Spiel {gi} sims={sims}: Aktionsreihenfolge weicht ab");
                    assert_eq!(v1, v2, "Spiel {gi} sims={sims}: Besuche weichen ab (A={a1:?})");
                    assert_eq!(
                        q1, q2,
                        "Spiel {gi} sims={sims}: Q nicht byte-identisch (A={a1:?}): {q1} vs {q2}"
                    );
                }
                assert_eq!(policy_plain.len(), policy_hybrid.len());
                for ((a1, p1), (a2, p2)) in policy_plain.iter().zip(policy_hybrid.iter()) {
                    assert_eq!(a1, a2, "Spiel {gi} sims={sims}: Policy-Aktionsreihenfolge weicht ab");
                    assert_eq!(
                        p1, p2,
                        "Spiel {gi} sims={sims}: completed-Q-Politik nicht byte-identisch (A={a1:?}): {p1} vs {p2}"
                    );
                }
                assert_eq!(action_plain, action_hybrid, "Spiel {gi} sims={sims}: finale Zugwahl weicht ab");
                checked += 1;
            }
        }
        assert!(checked >= 6, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
    }

    #[test]
    fn gumbel_trace_collection_does_not_change_search() {
        // Task #95 (Anforderung 3) -- WICHTIGSTER Korrektheitstest fuer den
        // neuen Debug-Trace: `collect_trace=true` (also `trace=Some(..)` an
        // `build_gumbel_tree`) darf die eigentliche Suche NICHT veraendern --
        // gleicher RNG-Seed muss exakt denselben Baum (Groesse, Besuche, Q je
        // Knoten) UND dieselbe finale Zugwahl liefern wie `trace=None`.
        // Gleiches Muster wie `hybrid_search_with_equal_nets_matches_plain_search`
        // (A=B-Referenzpunkt fuer einen additiven Codepfad).
        let net = load_test_net();
        let mut setup_rng = StdRng::seed_from_u64(9595);
        let mut checked = 0;
        for gi in 0..6u64 {
            let Some(state) = random_drafting_state(gi, 12, &mut setup_rng) else { continue };
            for &sims in &[8u32, 24] {
                let mut rng_plain = StdRng::seed_from_u64(2000 + gi);
                let nodes_plain = build_net_tree(
                    &net, None, &state, sims, DEFAULT_C_PUCT, false, &mut rng_plain, None, None,
                    &SearchConfig::from_env(),
                );

                let mut rng_traced = StdRng::seed_from_u64(2000 + gi);
                let mut trace = GumbelTrace::default();
                let nodes_traced = build_net_tree(
                    &net,
                    None,
                    &state,
                    sims,
                    DEFAULT_C_PUCT,
                    false,
                    &mut rng_traced,
                    None,
                    Some(&mut trace),
                    &SearchConfig::from_env(),
                );

                assert_eq!(
                    nodes_plain.len(),
                    nodes_traced.len(),
                    "Spiel {gi} sims={sims}: Baumgroesse weicht ab, obwohl nur Trace-Sammlung aktiviert wurde"
                );
                for (np, nt) in nodes_plain.iter().zip(nodes_traced.iter()) {
                    assert_eq!(np.visits, nt.visits, "Spiel {gi} sims={sims}: Besuchszahl weicht ab");
                    assert_eq!(np.value, nt.value, "Spiel {gi} sims={sims}: akkumulierter Wert weicht ab");
                    assert_eq!(np.action, nt.action, "Spiel {gi} sims={sims}: Knoten-Aktion weicht ab");
                    assert_eq!(np.prior, nt.prior, "Spiel {gi} sims={sims}: Prior weicht ab");
                }
                let action_plain =
                    select_final_root_child(&nodes_plain).and_then(|i| nodes_plain[i].action.clone());
                let action_traced =
                    select_final_root_child(&nodes_traced).and_then(|i| nodes_traced[i].action.clone());
                assert_eq!(action_plain, action_traced, "Spiel {gi} sims={sims}: finale Zugwahl weicht ab");

                // Trace selbst muss sinnvoll befuellt sein (sonst waere der
                // Paritaetstest trivial, weil gar kein Trace-Code lief).
                assert!(!trace.top_m.is_empty(), "Spiel {gi} sims={sims}: Top-m-Trace ist leer");
                assert!(!trace.finalists.is_empty(), "Spiel {gi} sims={sims}: Finalisten-Trace ist leer");
                assert!(trace.root_value.is_some(), "Spiel {gi} sims={sims}: Root-Value-Debug fehlt");

                checked += 1;
            }
        }
        assert!(checked >= 6, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
    }

    #[test]
    fn net_leaf_eval_is_invariant_to_which_player_is_flagged_current() {
        // Kernbehauptung des Kollegen-Verdachts (Perspektivfehler): flippt man
        // NUR `current_player` an einem ansonsten identischen Zustand, MUSS
        // `net_leaf_eval` (das intern ohnehin beide Perspektiven per zwei
        // Forward-Pässen auswertet und fest auf [Spieler0, Spieler1] einsortiert)
        // exakt dasselbe Ergebnis liefern -- unabhaengig davon, wer gerade
        // "current_player" ist. Ein Perspektiv-/Plumbing-Bug wuerde diese
        // Invariante brechen.
        let net = load_test_net();
        let mut rng = StdRng::seed_from_u64(2026);
        let mut checked = 0;
        for gi in 0..10u64 {
            let Some(state) = random_drafting_state(gi, 15, &mut rng) else { continue };
            let mut flipped = state.clone();
            flipped.current_player = 1 - flipped.current_player;
            let a = net_leaf_eval(&net, &state);
            let b = net_leaf_eval(&net, &flipped);
            assert!(
                (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9,
                "Spiel {gi}: net_leaf_eval haengt faelschlich von state.current_player ab -- a={a:?} b={b:?}"
            );
            checked += 1;
        }
        assert!(checked >= 5, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
    }

    #[test]
    #[ignore = "Schwelle stammt aus der v10-Aera; seit dem Fixture-Wechsel auf den v21-Champion (2026-08-15) erst neu kalibrieren -- lief zuvor still leer-gruen, weil v10_best fehlte"]
    fn net_leaf_eval_sign_mostly_agrees_with_exact_dfs_ground_truth() {
        // "Terminalnahe Zustaende mit bekanntem Sieger" (Kollegen-Vorschlag)
        // verallgemeinert: `mcts::evaluate` ist an JEDEM Drafting-Zustand ein
        // exaktes Ground-Truth-Urteil (Rundenscore + Wertungsplatten-
        // Fortschritt, dieselbe Grundlage wie das Runde-5-Alpha-Beta). Prueft
        // NICHT Genauigkeit (die ist bekanntermassen schwach, siehe Runde-1-R²
        // in STATUS.md) -- nur, ob das Netz MEHRHEITLICH auf der richtigen
        // Seite der 50%-Linie liegt. Ein echter Perspektivfehler wuerde die
        // Uebereinstimmungsrate weit unter 50% druecken (systematische
        // Umkehrung), reines Value-Rauschen bleibt darueber.
        let net = load_test_net();
        let mut rng = StdRng::seed_from_u64(4242);
        let (mut agree, mut total) = (0usize, 0usize);
        for gi in 0..40u64 {
            let Some(state) = random_drafting_state(gi, 25, &mut rng) else { continue };
            let net_vals = net_leaf_eval(&net, &state);
            let dfs_vals = crate::mcts::evaluate(&state, 0);
            // Nur werten, wenn beide Seiten ueberhaupt eine Praeferenz zeigen --
            // bei einem Gleichstand ist "Vorzeichen" nicht definiert.
            if (net_vals[0] - net_vals[1]).abs() < 1e-6 || (dfs_vals[0] - dfs_vals[1]).abs() < 1e-6 {
                continue;
            }
            total += 1;
            if (net_vals[0] > net_vals[1]) == (dfs_vals[0] > dfs_vals[1]) {
                agree += 1;
            }
        }
        assert!(total >= 10, "zu wenige auswertbare Stichproben ({total}) -- Testaufbau pruefen");
        let rate = agree as f64 / total as f64;
        eprintln!("  ℹ️  Vorzeichen-Uebereinstimmung Netz vs. DFS: {:.1}% ({agree}/{total})", rate * 100.0);
        assert!(
            rate > 0.5,
            "Vorzeichen-Uebereinstimmung Netz vs. exaktem DFS nur {:.0}% ({agree}/{total}) -- \
             das ist nicht besser als Zufall und deutet auf einen Perspektivfehler hin, nicht nur \
             auf gewöhnliches Value-Rauschen",
            rate * 100.0
        );
    }

    // ── Task #78 (v12c Value-Shrinkage, Platzhalter-Kalibrierung) ───────────

    #[test]
    fn value_shrink_per_round_table_is_monotone_and_normalized() {
        assert_eq!(VALUE_SHRINK_PER_ROUND.len(), 5);
        for w in VALUE_SHRINK_PER_ROUND.iter() {
            assert!(*w > 0.0 && *w <= 1.0, "Gewicht ausserhalb (0,1]: {w}");
        }
        for pair in VALUE_SHRINK_PER_ROUND.windows(2) {
            assert!(
                pair[1] >= pair[0] - 1e-12,
                "Tabelle muss monoton nicht-fallend sein: {:?}",
                VALUE_SHRINK_PER_ROUND
            );
        }
        assert!(
            (VALUE_SHRINK_PER_ROUND[4] - 1.0).abs() < 1e-9,
            "Runde 5 muss auf 1.0 normiert sein (keine Daempfung in der letzten Runde)"
        );
        assert!(
            VALUE_SHRINK_PER_ROUND[0] < VALUE_SHRINK_PER_ROUND[4],
            "Runde 1 muss strikt kleiner sein als Runde 5"
        );
    }

    #[test]
    fn value_shrink_weight_maps_round_number_and_clamps_out_of_range() {
        assert_eq!(value_shrink_weight(1), VALUE_SHRINK_PER_ROUND[0]);
        assert_eq!(value_shrink_weight(2), VALUE_SHRINK_PER_ROUND[1]);
        assert_eq!(value_shrink_weight(5), VALUE_SHRINK_PER_ROUND[4]);
        // Verteidigung: Runde 0 oder >5 sollte in der Praxis nie vorkommen,
        // klemmt aber statt zu paniken.
        assert_eq!(value_shrink_weight(0), VALUE_SHRINK_PER_ROUND[0]);
        assert_eq!(value_shrink_weight(99), VALUE_SHRINK_PER_ROUND[4]);
    }

    #[test]
    fn apply_value_shrink_matches_current_toggle_state() {
        // Task #78, robust gegen den A/B-Toggle-Flip (2026-07-23): dieser Test
        // muss bei `VALUE_SHRINK_ENABLED=false` UND `=true` gruen bleiben --
        // waehrend des Phase-B-Nachweislaufs wird die Konstante temporaer auf
        // `true` gesetzt (`cargo test --release` muss dabei gruen bleiben,
        // siehe `evaluations/STATUS.md` "v12c"-Abschnitt), danach je nach
        // Ergebnis wieder zurueckgesetzt. Bei AUS: reine Identitaet (byte-
        // identisch zum Vor-Task-#78-Verhalten). Bei AN: Runde 5 bleibt
        // Identitaet (w_5=1.0 per Normierung), fruehere Runden werden
        // sichtbar Richtung 0.5 gezogen.
        let v = [0.9, 0.05];
        if VALUE_SHRINK_ENABLED {
            assert_ne!(apply_value_shrink(v, 1), v, "bei AN muss Runde 1 sichtbar geschrumpft werden");
            let r5 = apply_value_shrink(v, 5);
            assert!(
                (r5[0] - v[0]).abs() < 1e-9 && (r5[1] - v[1]).abs() < 1e-9,
                "Runde 5 bleibt (bis auf Gleitkomma-Rauschen) Identitaet (w_5=1.0): {r5:?} vs {v:?}"
            );
        } else {
            assert_eq!(apply_value_shrink(v, 1), v);
            assert_eq!(apply_value_shrink(v, 5), v);
            assert_eq!(apply_value_shrink([0.0, 1.0], 3), [0.0, 1.0]);
        }
    }

    #[test]
    fn round1_weight_pulls_harder_toward_half_than_round5_weight() {
        // Direkter Formel-Test (unabhaengig vom ENABLED-Toggle): mit Runde-1-
        // Gewicht muss der geschrumpfte Wert naeher an 0.5 liegen als mit
        // Runde-5-Gewicht, fuer denselben Rohwert.
        let w1 = value_shrink_weight(1);
        let w5 = value_shrink_weight(5);
        for v in [0.9, 0.1, 0.99, 0.55] {
            let shrunk1 = 0.5 + w1 * (v - 0.5);
            let shrunk5 = 0.5 + w5 * (v - 0.5);
            assert!(
                (shrunk1 - 0.5).abs() < (shrunk5 - 0.5).abs(),
                "v={v}: Runde 1 (w={w1}, ->{shrunk1}) sollte staerker Richtung 0.5 \
                 gezogen werden als Runde 5 (w={w5}, ->{shrunk5})"
            );
        }
    }

    #[test]
    fn floor_shaping_additive_is_unaffected_by_shrink_when_applied_after_it() {
        // Konstruierter Vergleich (Task #78): reproduziert exakt die
        // Reihenfolge aus `make_node` -- `apply_value_shrink` (echte
        // Produktionsfunktion) laeuft VOR dem Floor-Additiv. Das reine
        // Floor-Signal (hier durch einen repraesentativen `floor_shift`-Wert
        // ersetzt, wie ihn `floor_shaping_delta(&state).tanh() *
        // FLOOR_SHAPING_WEIGHT` liefern wuerde) darf durch den Shrink-Schritt
        // NICHT gedaempft werden, weil es danach unveraendert additiv
        // aufaddiert wird -- Kontrast zur (falschen) umgekehrten Reihenfolge.
        let base = [0.5f64, 0.5f64]; // neutraler Netz-Rohwert vor Floor-Korrektur
        let floor_shift = 0.12;
        let round1_w = value_shrink_weight(1); // staerkster Schrumpf-Fall, Worst-Case

        // Richtige Reihenfolge (wie in make_node): erst schrumpfen (hier
        // manuell mit dem Runde-1-Gewicht erzwungen, unabhaengig vom
        // ENABLED-Toggle, um die Formel selbst zu pruefen), dann Floor addieren.
        let shrunk_base = [0.5 + round1_w * (base[0] - 0.5), 0.5 + round1_w * (base[1] - 0.5)];
        let correct_order = [
            (shrunk_base[0] + floor_shift).clamp(0.0, 1.0),
            (shrunk_base[1] - floor_shift).clamp(0.0, 1.0),
        ];
        assert!(
            (correct_order[0] - shrunk_base[0] - floor_shift).abs() < 1e-9,
            "Floor-Beitrag muss exakt +floor_shift bleiben, unabhaengig vom Schrumpfgewicht"
        );
        assert!(
            (correct_order[1] - shrunk_base[1] + floor_shift).abs() < 1e-9,
            "Floor-Beitrag muss exakt -floor_shift bleiben, unabhaengig vom Schrumpfgewicht"
        );

        // Kontrast: die (falsche) umgekehrte Reihenfolge -- erst Floor
        // addieren, DANACH schrumpfen -- wuerde das exakte Floor-Signal
        // sichtbar daempfen. Zeigt, warum die gewaehlte Reihenfolge wichtig ist.
        let wrong_order_p0 = 0.5 + round1_w * ((base[0] + floor_shift).clamp(0.0, 1.0) - 0.5);
        let wrong_order_contribution = wrong_order_p0 - (0.5 + round1_w * (base[0] - 0.5));
        assert!(
            wrong_order_contribution.abs() < floor_shift - 1e-9,
            "Erwartete Daempfung bei falscher Reihenfolge (Floor vor Shrink) nicht beobachtet -- \
             Testannahme pruefen"
        );
    }

    // ── Floor-Shaping-Opp-Bias (Eskalationsstufe E2, PREREG_aggression_
    // stilmessung.md) ────────────────────────────────────────────────────────

    #[test]
    fn floor_shaping_delta_ego_bias_one_matches_legacy_delta() {
        // `opp_bias=1.0` muss fuer ego=0 exakt (bit-identisch) den alten,
        // symmetrischen `floor_shaping_delta`-Wert liefern -- die Formel
        // own-1.0*opp reduziert sich exakt auf own-opp (Multiplikation mit
        // 1.0 rundet nie).
        let mut rng = StdRng::seed_from_u64(2026);
        let mut checked = 0;
        for gi in 0..8u64 {
            let Some(state) = random_drafting_state(gi, 12, &mut rng) else { continue };
            let legacy = floor_shaping_delta(&state);
            assert_eq!(
                floor_shaping_delta_ego(&state, 0, 1.0),
                legacy,
                "Spiel {gi}: ego=0, opp_bias=1.0 muss bit-identisch zu floor_shaping_delta sein"
            );
            // ego=1 bei bias=1.0 muss exakt der gespiegelte (own/opp vertauschte)
            // Wert sein -- own=theirs, opp=mine, also theirs-mine = -(mine-theirs).
            assert_eq!(
                floor_shaping_delta_ego(&state, 1, 1.0),
                -legacy,
                "Spiel {gi}: ego=1, opp_bias=1.0 muss exakt -floor_shaping_delta sein"
            );
            checked += 1;
        }
        assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
    }

    #[test]
    fn floor_shaping_delta_ego_bias_two_doubles_opp_term() {
        // `opp_bias=2.0`: der GEGNER-Anteil geht doppelt gewichtet ein, der
        // EIGENE Anteil bleibt unveraendert -- direkter Formel-Nachweis
        // gegen die rohen Strafsummen (`floor_penalties` ueber die
        // oeffentlich sichtbare Board-Query, hier via `broken_penalty`/
        // `projected_unplaceable_penalty` nachgebaut, analog
        // `floor_shaping_delta`-Definition).
        let mut rng = StdRng::seed_from_u64(2027);
        let mut checked = 0;
        for gi in 0..8u64 {
            let Some(state) = random_drafting_state(gi, 15, &mut rng) else { continue };
            let mine = (state.players[0].broken_penalty()
                + crate::round_end::projected_unplaceable_penalty(&state.players[0])) as f64;
            let theirs = (state.players[1].broken_penalty()
                + crate::round_end::projected_unplaceable_penalty(&state.players[1])) as f64;
            let expected_ego0 = (mine - 2.0 * theirs) / FLOOR_SHAPING_SCALE;
            let expected_ego1 = (theirs - 2.0 * mine) / FLOOR_SHAPING_SCALE;
            assert!(
                (floor_shaping_delta_ego(&state, 0, 2.0) - expected_ego0).abs() < 1e-12,
                "Spiel {gi}: ego=0, opp_bias=2.0 -- own-2*opp erwartet"
            );
            assert!(
                (floor_shaping_delta_ego(&state, 1, 2.0) - expected_ego1).abs() < 1e-12,
                "Spiel {gi}: ego=1, opp_bias=2.0 -- own-2*opp (vertauscht) erwartet"
            );
            checked += 1;
        }
        assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
    }

    #[test]
    fn floor_shaping_opp_bias_default_is_env_knob_pattern() {
        // Gleiches Muster wie `floor_shaping_weight` -- ohne gesetzte Env-Var
        // liefert der Laufzeit-Knopf exakt die Compile-Konstante.
        assert_eq!(floor_shaping_opp_bias(), FLOOR_SHAPING_OPP_BIAS);
        assert_eq!(FLOOR_SHAPING_OPP_BIAS, 1.0);
    }

    // ── Wertungsplatten-Shaping (Task #93) ──────────────────────────────────

    #[test]
    fn plate_shaping_delta_matches_scoring_progress_difference() {
        // Direkter Formel-Test: `plate_shaping_delta` muss exakt der (skalierten)
        // Differenz der stetigen Wertungsplatten-Fortschritts-Heuristik
        // entsprechen, die `mcts.rs::player_total` schon lange fuer die
        // DFS-Blattbewertung nutzt -- keine eigene Neuimplementierung, reine
        // Wiederverwendung.
        let mut rng = StdRng::seed_from_u64(93);
        let mut checked = 0;
        for gi in 0..8u64 {
            let Some(state) = random_drafting_state(gi, 14, &mut rng) else { continue };
            let expected = (scoring_progress(&state.players[0], &state.scoring_tile_ids)
                - scoring_progress(&state.players[1], &state.scoring_tile_ids))
                / PLATE_SHAPING_SCALE;
            assert!(
                (plate_shaping_delta(&state) - expected).abs() < 1e-12,
                "Spiel {gi}: plate_shaping_delta weicht von der erwarteten Formel ab"
            );
            checked += 1;
        }
        assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
    }

    #[test]
    fn plate_shaping_disabled_is_exact_identity() {
        // Kern-Paritätstest (Task #93): bei `PLATE_SHAPING_ENABLED=false`
        // (Standard) muss `apply_plate_shaping` die Eingabe UNVERÄNDERT
        // zurückgeben -- der Additiv-Block wird komplett übersprungen (siehe
        // Funktionskommentar), nicht nur numerisch neutralisiert. Geprüft über
        // mehrere reale Stellungen (unterschiedliche Plattenfortschritte) UND
        // synthetische Extremwerte, damit auch ein grosses `plate_shaping_delta`
        // bei ENABLED=false garantiert folgenlos bleibt.
        let mut rng = StdRng::seed_from_u64(931);
        let mut checked = 0;
        for gi in 0..8u64 {
            let Some(state) = random_drafting_state(gi, 16, &mut rng) else { continue };
            for v in [[0.5f64, 0.5f64], [0.9, 0.2], [0.0, 1.0], [1.0, 0.0]] {
                let out = apply_plate_shaping(v, &state, None);
                if PLATE_SHAPING_ENABLED {
                    // Falls der Toggle (Mess-Wheel-Arm) aktiv ist, muss das
                    // Ergebnis weiterhin ein gueltiges [0,1]-Paar bleiben.
                    assert!(out[0].is_finite() && (0.0..=1.0).contains(&out[0]));
                    assert!(out[1].is_finite() && (0.0..=1.0).contains(&out[1]));
                } else {
                    assert_eq!(
                        out, v,
                        "Spiel {gi}: PLATE_SHAPING_ENABLED=false muss byte-identisch zur \
                         Eingabe bleiben (v={v:?})"
                    );
                }
            }
            checked += 1;
        }
        assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
    }

    #[test]
    fn plate_shaping_marginal_isolates_parent_baseline() {
        // Marginal-Delta-Fix (Task #8, 2026-07-27): `plate_shaping_marginal`
        // muss GENAU `plate_shaping_delta(state) - plate_shaping_delta(parent)`
        // sein -- unabhaengig davon, wie GROSS die gemeinsame Baseline ist
        // (das war der Kern des Fixes: die alte Version wandte tanh auf den
        // ABSOLUTEN Wert an, wo eine grosse gemeinsame Baseline die kleine
        // Geschwister-Differenz via tanh'(baseline)->0 daempfte). Kein
        // Elternknoten (Wurzel) -> exakt 0.0.
        let mut rng = StdRng::seed_from_u64(834);
        let mut checked = 0;
        for gi in 0..8u64 {
            let Some(parent) = random_drafting_state(gi, 10, &mut rng) else { continue };
            let Some(child) = random_drafting_state(gi + 100, 11, &mut rng) else { continue };
            let expected = plate_shaping_delta(&child) - plate_shaping_delta(&parent);
            assert!(
                (plate_shaping_marginal(&child, Some(&parent)) - expected).abs() < 1e-12,
                "Spiel {gi}: marginal weicht von delta(child)-delta(parent) ab"
            );
            assert_eq!(
                plate_shaping_marginal(&child, None),
                0.0,
                "Spiel {gi}: ohne Elternknoten (Wurzel) muss marginal exakt 0 sein"
            );
            checked += 1;
        }
        assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
    }

    #[test]
    #[cfg(not(feature = "plate_shaping"))]
    fn plate_shaping_disabled_search_matches_pre_task93_tree() {
        // End-zu-Ende-Parität auf Baum-Ebene: solange `PLATE_SHAPING_ENABLED`
        // (Standard) `false` ist, muss `build_net_tree` exakt dieselben
        // Wurzel-Statistiken/Politik/Zugwahl liefern wie vor Task #93 -- da
        // `apply_plate_shaping` bei ENABLED=false reine Identität ist (siehe
        // `plate_shaping_disabled_is_exact_identity`), reicht hier der
        // Determinismus-Nachweis: zwei Läufe mit identischem Seed müssen
        // uebereinstimmen. Im Mess-Wheel-Arm (`--features plate_shaping`) ist
        // dieser Test KEIN Paritätsnachweis und wird per `#[cfg]` gar nicht
        // erst gebaut (2026-09-06, Nutzer: "#[cfg] statt if" -- der fruehere
        // Laufzeit-Skip war ein Dauer-Fehlalarm der Konventions-Regel 5).
        let net = load_test_net();
        let mut setup_rng = StdRng::seed_from_u64(9300);
        let mut checked = 0;
        for gi in 0..4u64 {
            let Some(state) = random_drafting_state(gi, 12, &mut setup_rng) else { continue };
            let mut rng_a = StdRng::seed_from_u64(2000 + gi);
            let nodes_a = build_net_tree(
                &net, None, &state, 16, DEFAULT_C_PUCT, false, &mut rng_a, None, None, &SearchConfig::from_env(),
            );
            let stats_a = root_child_stats_from_nodes(&nodes_a);
            let policy_a = root_completed_q_policy(&nodes_a);

            let mut rng_b = StdRng::seed_from_u64(2000 + gi);
            let nodes_b = build_net_tree(
                &net, None, &state, 16, DEFAULT_C_PUCT, false, &mut rng_b, None, None, &SearchConfig::from_env(),
            );
            let stats_b = root_child_stats_from_nodes(&nodes_b);
            let policy_b = root_completed_q_policy(&nodes_b);

            assert_eq!(stats_a, stats_b, "Spiel {gi}: Wurzel-Statistiken nicht deterministisch/identisch");
            assert_eq!(policy_a, policy_b, "Spiel {gi}: completed-Q-Politik nicht deterministisch/identisch");
            checked += 1;
        }
        assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
    }

    // ═══════════════════════════════════════════════════════════════════
    // Wertungsplatten-EGO-Shaping (Nutzer-Auftrag 2026-08-10, siehe
    // Modul-Kommentar bei `apply_scoring_shaping` oben) -- eigener Block,
    // getrennt vom Task-#93-Plattenshaping-Block oben (andere Formel/
    // Perspektive/Verdrahtung, siehe dortiger Unterschieds-Kommentar).
    // ═══════════════════════════════════════════════════════════════════

    #[test]
    fn scoring_shaping_defaults_reproduce_existing_behavior() {
        // Grundvoraussetzung fuer JEDEN Neutralitaets-Nachweis unten: die
        // Compile-Konstanten UND die (in dieser Test-Umgebung ungesetzten)
        // Env-Var-Getter muessen exakt den "Additiv aus"-Zustand liefern.
        assert_eq!(WERTUNG_SHAPING_WEIGHT, 0.0);
        assert_eq!(WERTUNG_SHAPING_ALPHA, 2.0);
        assert_eq!(
            scoring_shaping_weight(),
            0.0,
            "Test-Voraussetzung: MOSAIC_WERTUNG_SHAPING_W darf hier nicht gesetzt sein"
        );
        assert_eq!(
            scoring_shaping_alphas(),
            [2.0; 8],
            "Test-Voraussetzung: MOSAIC_WERTUNG_ALPHA darf hier nicht gesetzt sein"
        );
        // Runden-Verstaerkung ist standardmaessig AUS -- sonst waere der
        // Blattwert rundenabhaengig, ohne dass jemand einen Knopf gedreht hat.
        assert_eq!(
            scoring_round_gain(),
            0.0,
            "Test-Voraussetzung: MOSAIC_WERTUNG_ROUND_GAIN darf hier nicht gesetzt sein"
        );
    }

    #[test]
    fn apply_scoring_shaping_with_zero_weight_is_exact_identity() {
        // Kern-Neutralitaetsnachweis auf reiner Formel-Ebene (Ersatz fuer die
        // Python-Paritaetsprobe, die hier nicht laufen darf -- sie prueft das
        // INSTALLIERTE Wheel, Installieren ist waehrend des laufenden
        // Cache-Neubaus/Trainings gesperrt): bei `w=0.0` MUSS `value`
        // unveraendert zurueckkommen -- kein `scoring_progress_alpha`-Aufruf,
        // kein `tanh`, keine Rundung. Ueber mehrere reale Stellungen UND
        // synthetische Extremwerte, gleiches Muster wie
        // `plate_shaping_disabled_is_exact_identity`.
        let mut rng = StdRng::seed_from_u64(8110);
        let mut checked = 0;
        for gi in 0..8u64 {
            let Some(state) = random_drafting_state(gi, 16, &mut rng) else { continue };
            for v in [[0.5f64, 0.5f64], [0.9, 0.2], [0.0, 1.0], [1.0, 0.0]] {
                let out = apply_scoring_shaping_full(v, &state, &[0.0; 8], &[2.0; 8], 0.0, 0.0, 0.0, false);
                assert_eq!(out, v, "Spiel {gi}: w=0.0 muss byte-identisch zur Eingabe bleiben (v={v:?})");
                // Auch bei einem exotischen `alpha` darf `w=0.0` NICHTS
                // veraendern -- der Fruehausstieg greift VOR jedem
                // `alpha`-Gebrauch.
                let out2 = apply_scoring_shaping_full(v, &state, &[0.0; 8], &[7.0; 8], 0.0, 0.0, 0.0, false);
                assert_eq!(out2, v);
            }
            checked += 1;
        }
        assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
    }

    #[test]
    fn scoring_shaping_disabled_by_default_is_exact_identity() {
        // Gleicher Nachweis wie oben, aber ueber den tatsaechlichen
        // Env-Var-lesenden Wrapper `apply_scoring_shaping` (genau die
        // Funktion, die `net_leaf_eval`/`make_node` aufrufen) -- in dieser
        // Test-Umgebung ist `MOSAIC_WERTUNG_SHAPING_W` ungesetzt, also muss
        // dies exakt dem Default-Pfad entsprechen.
        let mut rng = StdRng::seed_from_u64(8111);
        let mut checked = 0;
        for gi in 0..8u64 {
            let Some(state) = random_drafting_state(gi, 16, &mut rng) else { continue };
            for v in [[0.5f64, 0.5f64], [0.9, 0.2], [0.0, 1.0], [1.0, 0.0]] {
                assert_eq!(apply_scoring_shaping(v, &state), v);
            }
            checked += 1;
        }
        assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
    }

    #[test]
    fn net_leaf_eval_matches_pre_scoring_shaping_path_when_weight_is_zero() {
        // Staerkster verfuegbarer Neutralitaets-Nachweis: rekonstruiert den
        // `net_leaf_eval`-Rechenweg exakt bis VOR den neuen
        // `apply_scoring_shaping`-Aufruf (Mover-/Gegner-Forward-Pass +
        // `blended_leaf_win_prob` + `apply_value_shrink`, alles unveraendert)
        // und vergleicht bit-genau gegen den TATSAECHLICHEN
        // `net_leaf_eval`-Output. Gleiches Muster wie der Alt-Pfad-Nachweis
        // aus Task #28 fuer den `blended_leaf_win_prob`-Blend (dessen
        // netzgebundene Haelfte ist am 2026-09-20 entfallen, weil ihr Modell
        // nicht mehr im Baum liegt; PREREG_code_cleanup_closeout par.8g).
        let net = load_test_net();
        assert_eq!(
            scoring_shaping_weight(),
            0.0,
            "Test-Voraussetzung: MOSAIC_WERTUNG_SHAPING_W darf hier nicht gesetzt sein"
        );

        let mut rng = StdRng::seed_from_u64(8100);
        let mut checked = 0;
        for gi in 0..10u64 {
            let Some(state) = random_drafting_state(gi, 14, &mut rng) else { continue };
            let actual = net_leaf_eval(&net, &state);

            // Alt-Pfad (Stand VOR diesem Additiv): identische Vorstufe, aber
            // OHNE den anschliessenden `apply_scoring_shaping`-Aufruf.
            let feats = crate::features::features_for_net(&net, &state);
            let mut flipped = state.clone();
            flipped.current_player = 1 - state.current_player;
            let other_feats = crate::features::features_for_net(&net, &flipped);
            let (
                (_l, value, _m, points, opp_points, _own),
                (_ol, o_value, _om, o_points, o_opp_points, _o_own),
            ) = net.eval_pair_ex(&feats, &other_feats).expect("eval_pair_ex (Alt-Pfad)");
            let mover_val = blended_leaf_win_prob(&value, &points, &opp_points);
            let other_val = blended_leaf_win_prob(&o_value, &o_points, &o_opp_points);
            let raw = if state.current_player == 0 { [mover_val, other_val] } else { [other_val, mover_val] };
            let expected = apply_value_shrink(raw, state.round_number);

            assert_eq!(actual, expected, "Spiel {gi}: net_leaf_eval weicht bei w=0 vom Alt-Pfad ab");
            checked += 1;
        }
        assert!(checked >= 6, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
    }

    #[test]
    fn apply_scoring_shaping_with_is_per_player_absolute_not_ego_only() {
        // Nutzer-Korrektur 2026-08-11: "ego-only" (nur der ziehende Spieler
        // bekommt einen Zuschlag) war eine FALSCHE Lesart der urspruenglichen
        // Vorgabe -- beide Spieler bekommen unabhaengig je einen Zuschlag aus
        // ihrem EIGENEN Brett (`state.players[i]`), sonst wuerde die Suche
        // annehmen, der GEGNER ignoriere die Wertungsplatten (dieselbe
        // Self-Play-Blindheit wie ausserhalb der Suche). Beweist drei
        // Eigenschaften in einem Test:
        //   1. die EXAKTE Formel je Spieler-Index `i`:
        //      `clamp(value[i] + w * tanh(scoring_progress_alpha(players[i],
        //      scoring_tile_ids, alpha) / WERTUNG_SHAPING_SCALE), 0, 1)`.
        //   2. Index 0 haengt AUSSCHLIESSLICH von `players[0]` ab -- ein
        //      Tausch von `players[1]` (Gegnerbrett) darf Index 0 NICHT
        //      veraendern (kein Cross-Term zwischen den Spielern).
        //   3. UMKEHRUNG (das war die vom Nutzer explizit verlangte
        //      Ergaenzung): derselbe Tausch MUSS Index 1 veraendern, sofern
        //      sich `scoring_progress_alpha` fuer `players[1]` tatsaechlich
        //      unterscheidet -- der Gegner-Fortschritt fliesst also SEHR
        //      wohl in den Blattwert ein, nur eben ausschliesslich ueber
        //      SEINEN EIGENEN Index, nicht in Index 0.
        let w = 0.4;
        let alpha = 1.5;
        let mut rng = StdRng::seed_from_u64(5551);
        let mut checked = 0;
        let mut index1_changed = 0;
        for gi in 0..8u64 {
            let Some(state_a) = random_drafting_state(gi, 12, &mut rng) else { continue };
            let Some(state_b) = random_drafting_state(gi + 500, 13, &mut rng) else { continue };
            let mut hybrid = state_a.clone();
            hybrid.players[1] = state_b.players[1].clone();

            for s in [&state_a, &hybrid] {
                let v = [0.5, 0.5];
                let out = apply_scoring_shaping_full(v, s, &[w; 8], &[alpha; 8], 0.0, 0.0, 0.0, false);
                for i in 0..2 {
                    // Seit der Zusammenfuehrung (2026-08-11) traegt der Term ALLE
                    // acht Kriterien: die gegateten sieben plus den
                    // Spezialfeld-Anteil mit `alphas[6]` als Exponent. Die
                    // Erwartung muss beides spiegeln, sonst prueft der Test eine
                    // Formel, die es nicht mehr gibt.
                    let alphas = [alpha; 8];
                    let pts = crate::scoring::scoring_progress_per_criterion(
                        &s.players[i], &s.scoring_tile_ids, &alphas, s.round_number, 0.0,
                    ) + crate::scoring::unlock_progress_beta(
                        &s.players[i], &s.scoring_tile_ids, alpha,
                    );
                    let expected = (v[i] + w * (pts / WERTUNG_SHAPING_SCALE).tanh()).clamp(0.0, 1.0);
                    assert!(
                        (out[i] - expected).abs() < 1e-12,
                        "Spiel {gi}: Index {i} weicht von der Formel ab (out={out:?})"
                    );
                }
            }

            let out_a = apply_scoring_shaping_full([0.5, 0.5], &state_a, &[w; 8], &[alpha; 8], 0.0, 0.0, 0.0, false);
            let out_hybrid = apply_scoring_shaping_full([0.5, 0.5], &hybrid, &[w; 8], &[alpha; 8], 0.0, 0.0, 0.0, false);
            // (2) Index 0 unveraendert -- `players[0]` ist zwischen `state_a`
            // und `hybrid` identisch geblieben.
            assert_eq!(
                out_a[0], out_hybrid[0],
                "Spiel {gi}: Index 0 haengt faelschlich vom GEGNERBRETT ab"
            );
            // (3) Index 1 reagiert -- nur zaehlen/pruefen, wenn die beiden
            // Bretter tatsaechlich unterschiedlichen Fortschritt haben
            // (sonst waere eine Gleichheit kein Gegenbeweis, nur Zufall).
            let ges = |st: &GameState| {
                let a = [alpha; 8];
                crate::scoring::scoring_progress_per_criterion(
                    &st.players[1], &st.scoring_tile_ids, &a, st.round_number, 0.0)
                + crate::scoring::unlock_progress_beta(&st.players[1], &st.scoring_tile_ids, alpha)
            };
            let pts_a1 = ges(&state_a);
            let pts_b1 = ges(&hybrid);
            if (pts_a1 - pts_b1).abs() > 1e-9 {
                assert_ne!(
                    out_a[1], out_hybrid[1],
                    "Spiel {gi}: Index 1 MUSS auf den Brett-Tausch reagieren (per-Spieler-absolut, nicht ego-only)"
                );
                index1_changed += 1;
            }
            checked += 1;
        }
        assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");

        // Teil 3 DETERMINISTISCH, nicht aus Zufallsstellungen (Aenderung
        // 2026-08-11): seit Kriterium 6 aus `scoring_progress_alpha` heraus ist
        // (es haelt `unlock_progress_beta`, sonst Doppelzaehlung), liefert die
        // Funktion auf FRUEHEN Drafting-Stellungen fuer beide Seiten 0 -- alle
        // konjunktiven Kriterien brauchen Kuppelfuellung, und die gibt es dort
        // noch nicht. Der Zufallsaufbau konnte die Eigenschaft damit nicht mehr
        // belegen (`index1_changed` blieb 0, der Waechter des Tests hat das
        // korrekt gemeldet statt still durchzulaufen). Statt den Waechter
        // aufzuweichen: dieselbe Aussage deterministisch, Muster wie im
        // Nachbartest `..._both_sides_gain_no_antisymmetry`.
        let mut rng2 = StdRng::seed_from_u64(70012);
        let mut det = setup_new_game(names(), 0, &mut rng2);
        det.scoring_tile_ids = vec![4]; // linear, positiv fuer jedes n>0
        det.players[0] = board_with_border_fill(3);
        det.players[1] = board_with_border_fill(2);
        let mut det_swapped = det.clone();
        det_swapped.players[1] = board_with_border_fill(5); // NUR Gegnerbrett anders

        let o1 = apply_scoring_shaping_full([0.5, 0.5], &det, &[w; 8], &[alpha; 8], 0.0, 0.0, 0.0, false);
        let o2 = apply_scoring_shaping_full([0.5, 0.5], &det_swapped, &[w; 8], &[alpha; 8], 0.0, 0.0, 0.0, false);
        assert_eq!(o1[0], o2[0], "Index 0 darf nicht vom Gegnerbrett abhaengen");
        assert_ne!(
            o1[1], o2[1],
            "Index 1 MUSS auf den Gegnerbrett-Tausch reagieren (per-Spieler-absolut, nicht ego-only)"
        );
        assert!(o2[1] > o1[1], "mehr Gegnerfortschritt muss Index 1 ERHOEHEN, nicht senken");
        let _ = index1_changed;
    }

    #[test]
    fn apply_scoring_shaping_with_both_sides_gain_no_antisymmetry() {
        // Waechter gegen eine Rueckkehr zur `apply_plate_shaping`-Form
        // (`[+shift, -shift]`): wenn BEIDE Spieler Wertungsplatten-
        // Fortschritt haben, muessen BEIDE Indizes STEIGEN (nicht einer rauf,
        // der andere runter) -- die Zuschlaege sind unabhaengig und typisch
        // beide positiv, nicht komplementaer. Deterministischer Aufbau (statt
        // zufaellig gesuchter Stellungen, die haeufig nur auf EINER Seite
        // Fortschritt haben) ueber `board_with_border_fill` -- Kriterium 4
        // ist linear, aber positiv fuer JEDES `n>0`, das reicht hier.
        let mut rng = StdRng::seed_from_u64(70011);
        let mut state = setup_new_game(names(), 0, &mut rng);
        state.players[0] = board_with_border_fill(3);
        state.players[1] = board_with_border_fill(2);
        state.scoring_tile_ids = vec![4];

        let p0 = crate::scoring::scoring_progress_alpha(&state.players[0], &state.scoring_tile_ids, 2.0);
        let p1 = crate::scoring::scoring_progress_alpha(&state.players[1], &state.scoring_tile_ids, 2.0);
        assert!(p0 > 0.0 && p1 > 0.0, "Testaufbau: beide Seiten brauchen echten Fortschritt (p0={p0}, p1={p1})");

        let out = apply_scoring_shaping_full([0.5, 0.5], &state, &[0.5; 8], &[2.0; 8], 0.0, 0.0, 0.0, false);
        assert!(out[0] > 0.5, "Index 0 sollte steigen (p0={p0}), war {}", out[0]);
        assert!(out[1] > 0.5, "Index 1 sollte steigen (p1={p1}), war {}", out[1]);
    }

    /// Baut ein `PlayerBoard` mit EXAKT `n` gefuellten Zellen in der 6x6-
    /// Zeile 0 (`n` in 0..=6) -- Zeile 0 ist zur Gaenze Rand (`r==0`), also
    /// liefert Kriterium 4 (`border_fill`, LINEAR/kein Exponent in
    /// `scoring_progress_alpha`) fuer dieses Brett exakt `n` zurueck. Nutzt
    /// bis zu 3 Slots (`sr=0`, `sc=0..2`, je 2 Zellen ueber `si` in
    /// `{0,1}` -- siehe `build_grid`s Index-Mapping).
    fn board_with_border_fill(n: usize) -> crate::board::PlayerBoard {
        let mut p = crate::board::PlayerBoard::new(0, "P");
        let pool = crate::dome::build_dome_tile_pool();
        let mut remaining = n;
        for sc in 0..3usize {
            if remaining == 0 {
                break;
            }
            let mut t = pool[sc].clone();
            for (si, sp) in t.spaces.iter_mut().enumerate() {
                if si / 2 != 0 || remaining == 0 {
                    continue;
                }
                match sp.space_type {
                    crate::dome::SpaceType::Special => {
                        sp.is_locked = false;
                        sp.placed_special = true;
                    }
                    crate::dome::SpaceType::Wild => sp.placed_color = Some(TileColor::Rot),
                    crate::dome::SpaceType::Normal => sp.placed_color = sp.required_color,
                }
                remaining -= 1;
            }
            p.dome_grid.place_dome_tile(t, 0, sc).unwrap();
        }
        assert_eq!(remaining, 0, "Testaufbau: nicht genug Platz fuer n={n} (max. 6)");
        p
    }

    #[test]
    fn apply_scoring_shaping_with_rejects_difference_form_same_margin_different_level() {
        // Waechter gegen die AUSDRUECKLICH VERBOTENE `mine-minus-theirs`-Form
        // (stehende Nutzer-Anforderung: "ohne Differenzrechnung ... sonst ist
        // 55 vs. 50 schlechter als 30 vs. 15"). Kriterium 4 (`border_fill`)
        // ist LINEAR -- ideal, um einen EXAKTEN Vorsprung zu konstruieren:
        // Paar "low" hat Vorsprung 1-0=1, Paar "high" hat Vorsprung 5-4=1 --
        // GLEICHER Vorsprung, aber unterschiedliches Niveau. Eine
        // `mine-minus-theirs`-Formel waere fuer beide Paare IDENTISCH (der
        // Vorsprung ist ja gleich); die tatsaechliche (absolute, je Spieler
        // unabhaengige) Formel muss UNTERSCHIEDLICHE Werte liefern.
        let mut rng = StdRng::seed_from_u64(70012);
        let mut low = setup_new_game(names(), 0, &mut rng);
        low.players[0] = board_with_border_fill(1);
        low.players[1] = board_with_border_fill(0);
        low.scoring_tile_ids = vec![4];

        let mut high = setup_new_game(names(), 0, &mut rng);
        high.players[0] = board_with_border_fill(5);
        high.players[1] = board_with_border_fill(4);
        high.scoring_tile_ids = vec![4];

        // Vorbedingung: gleicher Vorsprung in beiden Paaren.
        let margin_low = crate::scoring::scoring_progress_alpha(&low.players[0], &low.scoring_tile_ids, 2.0)
            - crate::scoring::scoring_progress_alpha(&low.players[1], &low.scoring_tile_ids, 2.0);
        let margin_high = crate::scoring::scoring_progress_alpha(&high.players[0], &high.scoring_tile_ids, 2.0)
            - crate::scoring::scoring_progress_alpha(&high.players[1], &high.scoring_tile_ids, 2.0);
        assert!(
            (margin_low - margin_high).abs() < 1e-9,
            "Testaufbau: Vorsprung sollte in beiden Faellen 1 sein (low={margin_low}, high={margin_high})"
        );

        let out_low = apply_scoring_shaping_full([0.5, 0.5], &low, &[0.5; 8], &[2.0; 8], 0.0, 0.0, 0.0, false);
        let out_high = apply_scoring_shaping_full([0.5, 0.5], &high, &[0.5; 8], &[2.0; 8], 0.0, 0.0, 0.0, false);
        assert!(
            (out_low[0] - out_high[0]).abs() > 1e-6,
            "gleicher Vorsprung, unterschiedliches Niveau MUSS unterschiedliche Werte liefern \
             (Differenzform-Verdacht): low={out_low:?} high={out_high:?}"
        );
    }

    #[test]
    fn apply_scoring_shaping_with_clamps_extreme_shifts_to_unit_interval() {
        // `tanh` allein haelt den Shift schon in `(-w, w)`, aber bei grossem
        // `w` (> 0.5) kann `value[i] + shift` trotzdem ausserhalb `[0,1]`
        // rutschen -- muss wie die bestehende Floor-/Platten-Additiv-Logik
        // geklemmt werden.
        let mut rng = StdRng::seed_from_u64(8112);
        let Some(state) = random_drafting_state(0, 16, &mut rng) else {
            panic!("Testaufbau: random_drafting_state lieferte keinen Zustand");
        };
        let out_hi = apply_scoring_shaping_full([0.95, 0.05], &state, &[5.0; 8], &[2.0; 8], 0.0, 0.0, 0.0, false);
        let out_lo = apply_scoring_shaping_full([0.05, 0.95], &state, &[5.0; 8], &[2.0; 8], 0.0, 0.0, 0.0, false);
        for v in out_hi.iter().chain(out_lo.iter()) {
            assert!((0.0..=1.0).contains(v), "Shift muss auf [0,1] geklemmt sein, war {v}");
        }
    }

    // ── Baustein 3: MOSAIC_WERTUNG_SCALE_PROFILE (PREREG_shaping_scale_per_round.md) ──

    /// Default (Env-Var ungesetzt) muss aus sein.
    #[test]
    fn scoring_scale_profile_active_defaults_to_off() {
        assert!(
            !scoring_scale_profile_active(),
            "MOSAIC_WERTUNG_SCALE_PROFILE muss bei ungesetzter Env-Var aus sein (Bestandsverhalten)"
        );
    }

    /// (a) `scoring_scale_for_round` reproduziert bei inaktivem Profil in
    /// JEDER Runde exakt die alte feste Konstante -- unabhaengig von der
    /// Runde. Alte Konstante hier bewusst als Literal nachgebaut, nicht aus
    /// `WERTUNG_SHAPING_SCALE` gelesen (REGEL 0: der Test darf eine falsche
    /// Aenderung an der Konstante nicht mitfeiern).
    #[test]
    fn scoring_scale_for_round_is_always_the_old_constant_with_inactive_profile() {
        const ALTE_KONSTANTE: f64 = 50.0;
        for r in 1..=5u32 {
            assert_eq!(
                scoring_scale_for_round(r, false),
                ALTE_KONSTANTE,
                "Runde {r}: inaktives Profil muss immer den flachen Nenner 50 liefern"
            );
        }
        // Auch ausserhalb 1..5 (Clamp-Pfad) bei inaktivem Profil unveraendert.
        assert_eq!(scoring_scale_for_round(0, false), ALTE_KONSTANTE);
        assert_eq!(scoring_scale_for_round(9, false), ALTE_KONSTANTE);
    }

    /// (b) Aktives Profil liefert je Runde `50 * profil_r` aus par.4 und
    /// weicht damit von der flachen Konstante ab (ausser evtl. bei
    /// Rundungszufall, hier durch die konkreten par.4-Werte ausgeschlossen).
    #[test]
    fn scoring_scale_for_round_follows_par4_with_active_profile() {
        let erwartet = [4.15, 8.6, 16.35, 25.75, 41.25];
        for (idx, &e) in erwartet.iter().enumerate() {
            let r = (idx + 1) as u32;
            let got = scoring_scale_for_round(r, true);
            assert!(
                (got - e).abs() < 1e-9,
                "Runde {r}: erwartet SCALE_r={e} (par.4), war {got}"
            );
            assert_ne!(got, WERTUNG_SHAPING_SCALE, "Runde {r}: aktives Profil darf nicht auf dem flachen Nenner liegen");
        }
    }

    /// Clamp-Pfad bei aktivem Profil: Runde 0/9 muessen auf Runde 1/5 fallen
    /// (gleiche Klemmung wie die bestehende `t`-Berechnung im Wertungs-Pfad).
    #[test]
    fn scoring_scale_for_round_clamps_outside_1_to_5() {
        assert_eq!(scoring_scale_for_round(0, true), scoring_scale_for_round(1, true));
        assert_eq!(scoring_scale_for_round(9, true), scoring_scale_for_round(5, true));
    }

    /// (a) FORMEL-BELEG: `apply_scoring_shaping_full` mit `scale_profile_active
    /// = false` reproduziert bitgleich die ALTE Formel `tanh(pts/50)` -- exakt
    /// derselbe Aufbau wie der bestehende Formel-Beleg-Test oben, nur mit der
    /// ausdruecklichen Behauptung "Default aendert nichts".
    #[test]
    fn apply_scoring_shaping_full_with_inactive_profile_reproduces_old_formula_bit_exactly() {
        const ALTE_KONSTANTE: f64 = 50.0;
        let mut rng = StdRng::seed_from_u64(20260819200);
        let Some(state) = random_drafting_state(11, 16, &mut rng) else {
            panic!("Testaufbau: random_drafting_state lieferte keinen Zustand");
        };
        let w = 0.4;
        let alpha = 1.5;
        let v = [0.5, 0.5];
        let out = apply_scoring_shaping_full(v, &state, &[w; 8], &[alpha; 8], 0.0, 0.0, 0.0, false);
        for i in 0..2 {
            let alphas = [alpha; 8];
            let pts = crate::scoring::scoring_progress_per_criterion(
                &state.players[i], &state.scoring_tile_ids, &alphas, state.round_number, 0.0,
            ) + crate::scoring::unlock_progress_beta(
                &state.players[i], &state.scoring_tile_ids, alpha,
            );
            let expected = (v[i] + w * (pts / ALTE_KONSTANTE).tanh()).clamp(0.0, 1.0);
            assert!(
                (out[i] - expected).abs() < 1e-12,
                "Index {i}: inaktives Profil muss bitgleich tanh(pts/50) liefern (out={out:?})"
            );
        }
    }

    /// (b) Aktives Profil AENDERT das Ergebnis gegenueber inaktivem Profil,
    /// wenn ein Wertungsplatten-Gewicht > 0 gesetzt ist. DETERMINISTISCHER
    /// Aufbau statt Zufallsstellung (gleiches Muster wie Teil 3 des
    /// Geschwister-Tests oben, `board_with_border_fill` + Kriterium 4 --
    /// linear, garantiert positiv fuer JEDES `n>0`, unabhaengig von der
    /// Runde -- eine Zufallsstellung koennte zufaellig 0 Fortschritt haben
    /// und den Test scheinlos gruen machen).
    #[test]
    fn apply_scoring_shaping_full_with_active_profile_changes_the_result() {
        let mut rng = StdRng::seed_from_u64(70099);
        let mut state = setup_new_game(names(), 0, &mut rng);
        state.round_number = 3;
        state.scoring_tile_ids = vec![4]; // linear, positiv fuer jedes n>0
        state.players[0] = board_with_border_fill(3);
        state.players[1] = board_with_border_fill(2);
        let w = 0.4;
        let alpha = 1.5;
        let v = [0.5, 0.5];
        let out_aus = apply_scoring_shaping_full(v, &state, &[w; 8], &[alpha; 8], 0.0, 0.0, 0.0, false);
        let out_an = apply_scoring_shaping_full(v, &state, &[w; 8], &[alpha; 8], 0.0, 0.0, 0.0, true);
        assert_ne!(
            out_aus, out_an,
            "aktives Profil muss das Ergebnis gegenueber dem flachen Default veraendern (Runde 3, w={w})"
        );
    }

    /// par.6a-Praezisierung, geprueft: der Strafleisten-Term (`floor_w`) und
    /// der Tiling-Term (`tiling_w`) bleiben auf dem FLACHEN Nenner, auch wenn
    /// das Profil aktiv ist -- alle Wertungsplatten-Gewichte hier auf 0, NUR
    /// `floor_w`/`tiling_w` gesetzt, damit der Test ausschliesslich deren
    /// Pfad trifft. ZWEI Belege: (1) profil AN/AUS darf den Output nicht
    /// unterscheiden, (2) der Output bei aktivem Profil muss trotzdem exakt
    /// der FLACHEN Formel entsprechen -- (2) bleibt auch dann aussagekraeftig,
    /// wenn `projected_unplaceable_penalty`/`tiling_potenzial` fuer diese
    /// konkrete Zufallsstellung 0 sein sollten (Praezedenz: `PREREG_shaping_
    /// scale_per_round.md` par.6a Fund 2 -- beide sind in Self-Play-Stichproben
    /// oft 0), weil die Formel unabhaengig vom Wert geprueft wird.
    #[test]
    fn apply_scoring_shaping_full_floor_and_tiling_term_stay_on_flat_denominator_with_active_profile() {
        const ALTE_KONSTANTE: f64 = 50.0;
        let mut rng = StdRng::seed_from_u64(20260819202);
        let Some(mut state) = random_drafting_state(15, 16, &mut rng) else {
            panic!("Testaufbau: random_drafting_state lieferte keinen Zustand");
        };
        state.round_number = 3;
        let v = [0.5, 0.5];
        let floor_w = 0.3;
        let tiling_w = 0.2;
        let out_aus = apply_scoring_shaping_full(v, &state, &[0.0; 8], &[2.0; 8], 0.0, floor_w, tiling_w, false);
        let out_an = apply_scoring_shaping_full(v, &state, &[0.0; 8], &[2.0; 8], 0.0, floor_w, tiling_w, true);
        assert_eq!(
            out_aus, out_an,
            "Strafleisten-/Tiling-Term duerfen sich NICHT aendern, wenn nur das Profil umgeschaltet wird \
             (par.6a: beide bleiben auf dem flachen Nenner)"
        );
        for i in 0..2 {
            let floor_pts = crate::round_end::projected_unplaceable_penalty(&state.players[i]) as f64;
            let tiling_pts = tiling_potenzial(&state, i);
            let expected = (v[i]
                + floor_w * (floor_pts / ALTE_KONSTANTE).tanh()
                + tiling_w * (tiling_pts / ALTE_KONSTANTE).tanh())
            .clamp(0.0, 1.0);
            assert!(
                (out_an[i] - expected).abs() < 1e-12,
                "Index {i}: Strafleisten-/Tiling-Term bei AKTIVEM Profil muessen trotzdem exakt der \
                 flachen Formel tanh(x/50) folgen (out_an={out_an:?})"
            );
        }
    }

    // ═══════════════════════════════════════════════════════════════════
    // Freischalt-Shaping (Nutzer-Auftrag 2026-08-10, `watchlist_v20_
    // zwischenlese.md` Abschnitt 2) -- eigener Block, gleiches Muster wie
    // das Wertungsplatten-EGO-Shaping oben, aber eigener Knopf/eigene Formel
    // (`unlock_progress_beta`, siehe dortiger Modul-Kommentar).
    // ═══════════════════════════════════════════════════════════════════

    #[test]
    fn alte_unlock_knoepfe_sind_zurueckgebaut() {
        // Seit der Zusammenfuehrung 2026-08-11 gibt es NUR NOCH ein Gewicht
        // (`MOSAIC_WERTUNG_SHAPING_W`) und alpha[6] als Spezialfeld-Exponent.
        // Die alten Getter sind entfernt -- ein still wirkungsloser Regler ist
        // gefaehrlicher als ein fehlender, weil jemand ihn setzt, ein H0 liest
        // und auf den Term schliesst. Wer die alten Variablen setzt, bekommt
        // jetzt eine Meldung auf stderr (siehe `scoring_shaping_alphas`).
        //
        // Die Compile-Konstanten bleiben als Dokumentation der Default-Werte.
        assert_eq!(UNLOCK_SHAPING_WEIGHT, 0.0);
        assert_eq!(UNLOCK_SHAPING_BETA, 2.0);
        // Und der zusammengefuehrte Term ist bei Default-Gewicht inert:
        let mut rng = StdRng::seed_from_u64(4711);
        let state = setup_new_game(names(), 0, &mut rng);
        let v = [0.42, 0.58];
        assert_eq!(apply_scoring_shaping(v, &state), v,
                   "bei MOSAIC_WERTUNG_SHAPING_W=0 muss der Blattwert unveraendert bleiben");
    }

    #[test]
    fn merged_shaping_is_exact_identity_by_default() {
        let mut rng = StdRng::seed_from_u64(9111);
        let mut checked = 0;
        for gi in 0..8u64 {
            let Some(state) = random_drafting_state(gi, 16, &mut rng) else { continue };
            for v in [[0.5f64, 0.5f64], [0.9, 0.2], [0.0, 1.0], [1.0, 0.0]] {
                // Nach der Zusammenfuehrung 2026-08-11 gibt es keinen eigenen
                // Unlock-Aufruf mehr -- geprueft wird der EINE Term, der jetzt
                // alle acht Kriterien traegt.
                assert_eq!(apply_scoring_shaping(v, &state), v);
            }
            checked += 1;
        }
        assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
    }

    /// Punkt 5 (Verdrahtung der Partie-Streuung, verschoben nach
    /// `run_net_self_play`): `set_game_shaping_weight`/`partie_gewicht_
    /// aus_seed` haengen an KEINEM env-var-OnceLock (anders als
    /// `scoring_scatter_max()` selbst) -- hier direkt pruefbar, ohne die
    /// uebliche Cache-nach-erstem-Zugriff-Falle.
    #[test]
    fn set_game_shaping_weight_overrides_default_but_only_on_the_setting_thread() {
        // (1) Gesetzt auf DIESEM Thread veraendert apply_scoring_shaping die
        // sonst bei Default (alle acht Gewichte 0) unveraenderte Blattbewertung.
        let mut rng = StdRng::seed_from_u64(55001);
        let mut changed = 0;
        let mut checked = 0;
        for gi in 0..8u64 {
            let Some(state) = random_drafting_state(gi, 16, &mut rng) else { continue };
            if state.scoring_tile_ids.is_empty() {
                continue;
            }
            let v = [0.5, 0.5];
            set_game_shaping_weight(None);
            let baseline = apply_scoring_shaping(v, &state);
            set_game_shaping_weight(Some(0.7));
            let overridden = apply_scoring_shaping(v, &state);
            set_game_shaping_weight(None); // aufraeumen, sonst leckt's in Folgetests auf diesem Thread
            if overridden != baseline {
                changed += 1;
            }
            checked += 1;
        }
        assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
        assert!(changed >= 1, "GAME_WEIGHT-Override veraenderte in keinem Fall die Blattbewertung");

        // (2) Thread-Lokalitaet: gesetzt auf einem ANDEREN (Watchdog-artigen)
        // Thread bleibt der AUFRUFENDE Thread unberuehrt -- exakt die
        // Voraussetzung, unter der `run_net_self_play` die Streuung INNERHALB
        // der `run_with_watchdog`-Closure setzen muss (self_play.rs, dortiger
        // Kommentar), nicht in der aeusseren Rayon-Closure: ein Setzen auf dem
        // falschen Thread waere unbemerkt wirkungslos.
        let mut rng2 = StdRng::seed_from_u64(55002);
        let Some(state2) = random_drafting_state(0, 16, &mut rng2) else {
            panic!("Testaufbau: random_drafting_state lieferte keinen Zustand");
        };
        set_game_shaping_weight(None);
        let before = apply_scoring_shaping([0.5, 0.5], &state2);
        std::thread::spawn(|| {
            set_game_shaping_weight(Some(0.9));
        })
        .join()
        .unwrap();
        let after = apply_scoring_shaping([0.5, 0.5], &state2);
        assert_eq!(
            before, after,
            "GAME_WEIGHT eines FREMDEN Threads darf den aufrufenden Thread nicht beeinflussen"
        );
    }

    #[test]
    fn net_leaf_eval_matches_pre_unlock_shaping_path_when_weight_is_zero() {
        // Gleiches Muster wie `net_leaf_eval_matches_pre_wertung_shaping_
        // path_when_weight_is_zero`: rekonstruiert `net_leaf_eval` bis
        // EINSCHLIESSLICH des (bei Default ebenfalls inerten) Wertungsplatten-
        // EGO-Shaping, aber OHNE den neuen `apply_unlock_shaping`-Aufruf, und
        // vergleicht bit-genau gegen den tatsaechlichen Output.
        let net = load_test_net();

        let mut rng = StdRng::seed_from_u64(9100);
        let mut checked = 0;
        for gi in 0..10u64 {
            let Some(state) = random_drafting_state(gi, 14, &mut rng) else { continue };
            let actual = net_leaf_eval(&net, &state);

            let feats = crate::features::features_for_net(&net, &state);
            let mut flipped = state.clone();
            flipped.current_player = 1 - state.current_player;
            let other_feats = crate::features::features_for_net(&net, &flipped);
            let (
                (_l, value, _m, points, opp_points, _own),
                (_ol, o_value, _om, o_points, o_opp_points, _o_own),
            ) = net.eval_pair_ex(&feats, &other_feats).expect("eval_pair_ex (Alt-Pfad)");
            let mover_val = blended_leaf_win_prob(&value, &points, &opp_points);
            let other_val = blended_leaf_win_prob(&o_value, &o_points, &o_opp_points);
            let raw = if state.current_player == 0 { [mover_val, other_val] } else { [other_val, mover_val] };
            let expected = apply_scoring_shaping(apply_value_shrink(raw, state.round_number), &state);

            assert_eq!(actual, expected, "Spiel {gi}: net_leaf_eval weicht bei w=0 vom Alt-Pfad ab");
            checked += 1;
        }
        assert!(checked >= 6, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
    }

    // ═══════════════════════════════════════════════════════════════════
    // Task #28 (`evaluations/PREREG_task28_aggression.md`): Score-/Denial-
    // Utility -- Engine-Seite (Utility-Blend, Laufzeit-Parameter, ONNX-
    // Vertrag-Erkennung).
    // ═══════════════════════════════════════════════════════════════════

    // ── Byte-Identitaet bei w=0 (Default) gegen den Alt-Pfad ──

    /// Gleicher Nachweis auf `blended_leaf_win_prob`-Ebene direkt (ohne
    /// Netz/State) -- egal was in `points`/`opp_points` steht, bei `w=0`
    /// muss IMMER `value_to_win_prob(value)` herauskommen (Early-Out, kein
    /// zusaetzlicher Rechenpfad).
    #[test]
    fn blended_leaf_win_prob_with_w_zero_ignores_points_and_opp_entirely() {
        let value = vec![0.3f32];
        let wr = value_to_win_prob(&value);
        assert_eq!(blended_leaf_win_prob_with(&value, &[], &[], 0.0, 0.0, 0.0, 1.0), wr);
        assert_eq!(blended_leaf_win_prob_with(&value, &[0.9], &[], 0.0, 0.0, 0.0, 1.0), wr);
        assert_eq!(blended_leaf_win_prob_with(&value, &[0.9], &[-0.7], 0.0, 5.0, 0.0, 1.0), wr);
        assert_eq!(blended_leaf_win_prob_with(&value, &[0.9], &[-0.7], 0.0, 0.0, 0.0, 1.0), wr);
    }

    /// `w>0`, aber `opp_points` leer (Legacy-Modell ohne den Kopf) -> muss
    /// sich wie `w=0` verhalten (Additiv-Regel, PREREG Punkt 4), NICHT wie
    /// der `w>0`-Blend mit `opp_raw=0`.
    #[test]
    fn blended_leaf_win_prob_with_missing_opp_head_falls_back_to_legacy() {
        let value = vec![0.3f32];
        let points = vec![0.6f32];
        let wr = value_to_win_prob(&value);
        let via_missing_opp = blended_leaf_win_prob_with(&value, &points, &[], 0.5, 1.0, 0.0, 1.0);
        assert_eq!(via_missing_opp, wr, "fehlender opp-Kopf muss exakt den w=0-Legacy-Pfad liefern");
    }

    // ── Reine Blend-Formel (`opp_aware_points_utility`, kein Netz/ONNX) ──

    #[test]
    fn opp_aware_points_utility_clamps_to_valid_tanh_range() {
        // Extreme Eingaben (own+eps*opp weit ausserhalb [-1,1]) muessen auf
        // den gueltigen Tanh-Bereich geklammert werden, BEVOR auf [0,1]
        // reskaliert wird -- sonst koennte `u` selbst ausserhalb [0,1] liegen.
        let u_hi = opp_aware_points_utility(10.0, 10.0, 0.0);
        let u_lo = opp_aware_points_utility(-10.0, -10.0, 0.0);
        assert_eq!(u_hi, 1.0);
        assert_eq!(u_lo, 0.0);
    }

    #[test]
    fn opp_aware_points_utility_zero_inputs_yield_midpoint() {
        assert_eq!(opp_aware_points_utility(0.0, 0.0, 0.0), 0.5);
        assert_eq!(opp_aware_points_utility(0.0, 0.0, 2.0), 0.5);
    }

    #[test]
    fn opp_aware_points_utility_higher_lambda_lowers_utility_for_positive_opp() {
        // Kernanspruch der PREREG ("Denial"): bei POSITIVEM `opp_raw`
        // (Gegner steht gut) muss ein hoeheres `lambda_aggr` die Utility
        // SENKEN (staerkerer Abzug) -- Wirkrichtung des Denial-Hebels.
        let pts_raw = 0.2;
        let opp_raw = 0.5;
        let u_low_lambda = opp_aware_points_utility(pts_raw, opp_raw, 0.0);
        let u_mid_lambda = opp_aware_points_utility(pts_raw, opp_raw, 1.0);
        let u_high_lambda = opp_aware_points_utility(pts_raw, opp_raw, 2.0);
        assert!(u_low_lambda > u_mid_lambda, "u(lambda=0) sollte > u(lambda=1) sein");
        assert!(u_mid_lambda > u_high_lambda, "u(lambda=1) sollte > u(lambda=2) sein");
    }

    #[test]
    fn opp_aware_points_utility_negative_opp_with_lambda_raises_utility() {
        // Symmetrisch: NEGATIVER `opp_raw` (Gegner steht schlecht) + Denial-
        // Abzug (`-lambda_aggr*opp_raw`) muss die Utility ANHEBEN.
        let u_no_lambda = opp_aware_points_utility(0.0, -0.5, 0.0);
        let u_with_lambda = opp_aware_points_utility(0.0, -0.5, 1.0);
        assert!(u_with_lambda > u_no_lambda);
    }

    #[test]
    fn opp_aware_points_utility_matches_hand_calculation() {
        // Schema 20 (VALUE_OPP_EPSILON = 0, Nutzer-Entscheid 2026-08-10):
        // own_pts = 0.4 + 0.0*0.2 = 0.4; combined = 0.4 - 0.5*0.2 = 0.30;
        // u = (0.30+1)*0.5 = 0.65.
        // VORHER (eps=0.1): own_pts 0.42 -> combined 0.32 -> u 0.66. Die
        // Differenz IST die entfernte Verunreinigung -- der Test haelt sie
        // sichtbar, statt sie stillschweigend nachzuziehen.
        let u = opp_aware_points_utility(0.4, 0.2, 0.5);
        assert!((u - 0.65).abs() < 1e-12, "u={u}, erwartet 0.65");
    }

    /// End-zu-Ende der VOLLEN `w>0`+opp-vorhanden-Blend-Formel ueber
    /// `blended_leaf_win_prob_with` (nicht nur den `opp_aware_points_utility`-
    /// Kern) -- deckt zusaetzlich den `(1-w)*wr + w*u_pts`-Aussenblend ab.
    #[test]
    fn blended_leaf_win_prob_with_full_blend_matches_hand_calculation() {
        // wr = value_to_win_prob([0.0]) = 0.5. points=[0.4], opp=[0.2],
        // lambda_aggr=0.5 -> u_pts=0.65 (siehe Test oben, Schema 20). w=0.5 ->
        // 0.5*0.5 + 0.5*0.65 = 0.575. (Vor Schema 20: 0.58.)
        let value = vec![0.0f32];
        let points = vec![0.4f32];
        let opp_points = vec![0.2f32];
        let u = blended_leaf_win_prob_with(&value, &points, &opp_points, 0.5, 0.5, 0.0, 1.0);
        // Toleranz 1e-6 statt 1e-12 -- `value`/`points` sind `f32`-Vektoren
        // (wie reale ONNX-Outputs), die Konvertierung nach `f64` fuer die
        // Blend-Arithmetik ist nicht bit-exakt zur reinen `f64`-Handrechnung.
        assert!((u - 0.575).abs() < 1e-6, "u={u}, erwartet 0.575");
    }

    // ── Env-Var-Parsing (`read_f64_env`) -- eindeutige, synthetische
    // Var-Namen je Test (NICHT die echten `MOSAIC_POINTS_UTILITY_W`/
    // `MOSAIC_AGGR_LAMBDA`, um den Prozess-weiten `OnceLock`-Cache anderer
    // Tests nicht zu beeinflussen UND um Races zwischen parallel laufenden
    // Tests auf demselben Env-Var-Namen auszuschliessen). ──

    #[test]
    fn read_f64_env_missing_var_yields_default() {
        let name = "MOSAIC_TEST_ENV_MISSING_28A";
        std::env::remove_var(name);
        assert_eq!(read_f64_env(name, 0.0), 0.0);
        assert_eq!(read_f64_env(name, 3.5), 3.5);
    }

    #[test]
    fn read_f64_env_valid_value_is_parsed() {
        let name = "MOSAIC_TEST_ENV_VALID_28B";
        std::env::set_var(name, "1.25");
        assert_eq!(read_f64_env(name, 0.0), 1.25);
        std::env::remove_var(name);
    }

    #[test]
    fn read_f64_env_negative_and_whitespace_values_are_parsed() {
        let name = "MOSAIC_TEST_ENV_NEG_28C";
        std::env::set_var(name, "  -2.0  ");
        assert_eq!(read_f64_env(name, 0.0), -2.0);
        std::env::remove_var(name);
    }

    #[test]
    fn read_f64_env_invalid_value_falls_back_to_default_no_panic() {
        let name = "MOSAIC_TEST_ENV_INVALID_28D";
        std::env::set_var(name, "not_a_number");
        // Darf nicht paniken -- Default zurueck, das Testende erreicht zu
        // haben ist bereits Teil des Nachweises.
        assert_eq!(read_f64_env(name, 0.7), 0.7);
        std::env::remove_var(name);
    }

    #[test]
    fn read_f64_env_empty_value_falls_back_to_default_no_panic() {
        let name = "MOSAIC_TEST_ENV_EMPTY_28E";
        std::env::set_var(name, "");
        assert_eq!(read_f64_env(name, 1.1), 1.1);
        std::env::remove_var(name);
    }

    /// Die gecachten Laufzeit-Getter selbst muessen (in dieser Test-Umgebung,
    /// in der die ECHTEN `MOSAIC_*`-Namen nie gesetzt werden) auf ihren
    /// dokumentierten Default `0.0` zurueckfallen.
    #[test]
    fn points_utility_w_and_aggr_lambda_default_to_zero() {
        assert_eq!(points_utility_w(), 0.0);
        assert_eq!(aggr_lambda(), 0.0);
    }

    // ── `set_aggression_params`/`get_aggression_params` (Task #28 GUI-Regler)
    // -- ANDERS als die reine Env-Var-Lese-Tests oben (`read_f64_env_*`,
    // eindeutige SYNTHETISCHE Var-Namen je Test) schreiben diese Tests auf
    // die ECHTEN Prozess-weiten `points_utility_w`/`aggr_lambda`-Zellen --
    // das ist der ganze Punkt des Atomic-Umbaus (Live-Regler). Das ist mit
    // `cargo test`s Standard-Parallelitaet (mehrere Tests im selben
    // Prozess/mehreren Threads) NICHT frei von Interferenz: ein anderer,
    // parallel laufender Test, der `points_utility_w()`/`aggr_lambda()`
    // liest (z.B. `points_utility_w_and_aggr_lambda_default_to_zero` oben),
    // kann waehrend des Test-Fensters hier einen zwischenzeitlich gesetzten
    // Nicht-Default-Wert sehen. `AGGRESSION_TEST_LOCK` serialisiert
    // wenigstens die Tests IN DIESER GRUPPE untereinander, UND jeder Test
    // stellt den Default (0.0, 0.0) am Ende wieder her (best effort) -- ein
    // vollstaendiger Ausschluss gegenueber ALLEN anderen Tests im Binary
    // waere nur mit globaler Serialisierung (`--test-threads=1`) oder einem
    // Mutex um wirklich jeden Lesezugriff moeglich; beides wuerde ueber
    // dieses additive Feature hinausgehen. Falls dieser Test-Block spaeter
    // sporadisch fehlschlaegt (Flakiness durch echte Parallelitaet), ist das
    // der bekannte Kompromiss, kein neuer Bug.
    static AGGRESSION_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn set_aggression_params_round_trips_valid_values() {
        let _guard = AGGRESSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_aggression_params(0.1, 2.0);
        assert_eq!(get_aggression_params(), (0.1, 2.0));
        assert_eq!(points_utility_w(), 0.1);
        assert_eq!(aggr_lambda(), 2.0);
        set_aggression_params(0.0, 0.0);
    }

    #[test]
    fn set_aggression_params_clamps_w_to_zero_one() {
        let _guard = AGGRESSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_aggression_params(-3.5, 0.0);
        assert_eq!(get_aggression_params(), (0.0, 0.0), "w<0 muss auf 0.0 geklemmt werden");
        set_aggression_params(7.0, 0.0);
        assert_eq!(get_aggression_params(), (1.0, 0.0), "w>1 muss auf 1.0 geklemmt werden");
        set_aggression_params(0.0, 0.0);
    }

    #[test]
    fn set_aggression_params_clamps_lambda_aggr_to_zero_five() {
        let _guard = AGGRESSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_aggression_params(0.0, -1.0);
        assert_eq!(get_aggression_params(), (0.0, 0.0), "lambda_aggr<0 muss auf 0.0 geklemmt werden");
        set_aggression_params(0.0, 42.0);
        assert_eq!(get_aggression_params(), (0.0, 5.0), "lambda_aggr>5 muss auf 5.0 geklemmt werden");
        set_aggression_params(0.0, 0.0);
    }

    #[test]
    fn set_aggression_params_non_finite_inputs_fall_back_to_zero() {
        let _guard = AGGRESSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        // NaN wuerde `f64::clamp` unveraendert durchlassen (siehe dessen
        // Doku) -- `set_aggression_params` muss das explizit abfangen, sonst
        // koennte ein kaputter GUI-Request die Suche mit NaN vergiften.
        set_aggression_params(f64::NAN, f64::INFINITY);
        assert_eq!(get_aggression_params(), (0.0, 0.0));
        set_aggression_params(f64::NEG_INFINITY, f64::NAN);
        assert_eq!(get_aggression_params(), (0.0, 0.0));
    }

    #[test]
    fn set_aggression_params_boundary_values_are_kept_unclamped() {
        let _guard = AGGRESSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        // Randwerte selbst (0.0/1.0 fuer w, 0.0/5.0 fuer lambda_aggr) sind
        // gueltig und duerfen NICHT durch die Klemme veraendert werden.
        set_aggression_params(1.0, 5.0);
        assert_eq!(get_aggression_params(), (1.0, 5.0));
        set_aggression_params(0.0, 0.0);
        assert_eq!(get_aggression_params(), (0.0, 0.0));
    }

    // ── Task #30: monotone Value-Skalen-Korrektur (`calibrate_win_prob_with`) ──

    /// Die gecachten Laufzeit-Getter muessen (in dieser Test-Umgebung, in der
    /// `MOSAIC_VALUE_CAL_A`/`MOSAIC_VALUE_CAL_B` nie gesetzt werden) auf ihre
    /// dokumentierten Defaults `0.0`/`1.0` zurueckfallen (Identitaet).
    #[test]
    fn value_cal_a_and_b_default_to_identity() {
        assert_eq!(value_cal_a(), 0.0);
        assert_eq!(value_cal_b(), 1.0);
    }

    /// (a,b)=(0,1) muss fuer JEDES `p` in `(0,1)` exakte Identitaet liefern
    /// (Early-Out, kein Logit-/Sigmoid-Roundtrip -- byte-identisch, nicht nur
    /// "numerisch nah dran").
    #[test]
    fn calibrate_win_prob_with_identity_at_default_params() {
        for p in [0.0001, 0.05, 0.3, 0.5, 0.5000001, 0.7, 0.9999] {
            assert_eq!(
                calibrate_win_prob_with(p, 0.0, 1.0),
                p,
                "p={p}: (a,b)=(0,1) muss EXAKTE Identitaet sein (Early-Out)"
            );
        }
    }

    /// Randfaelle `p=0.0`/`p=1.0` muessen ebenfalls exakt (nicht nur
    /// naeherungsweise) durchgereicht werden -- der Early-Out greift VOR dem
    /// Clamp, ein Clamp-dann-Sigmoid-Pfad wuerde hier `EPS`/`1-EPS` statt
    /// `0.0`/`1.0` liefern.
    #[test]
    fn calibrate_win_prob_with_identity_at_exact_boundaries() {
        assert_eq!(calibrate_win_prob_with(0.0, 0.0, 1.0), 0.0);
        assert_eq!(calibrate_win_prob_with(1.0, 0.0, 1.0), 1.0);
    }

    /// `B>1` muss die Kalibrierung um `p=0.5` "strecken" (schärfer machen):
    /// fuer `p>0.5` ist `p' > p` (Logit>0 wird verstaerkt).
    #[test]
    fn calibrate_win_prob_with_b_greater_than_one_stretches_above_half() {
        let p = 0.6;
        let p_stretched = calibrate_win_prob_with(p, 0.0, 2.0);
        assert!(p_stretched > p, "b=2.0 sollte p=0.6 anheben, war {p_stretched}");
    }

    /// Symmetrisches Gegenstueck unterhalb 0.5: `B>1` senkt `p<0.5` weiter ab.
    #[test]
    fn calibrate_win_prob_with_b_greater_than_one_stretches_below_half() {
        let p = 0.4;
        let p_stretched = calibrate_win_prob_with(p, 0.0, 2.0);
        assert!(p_stretched < p, "b=2.0 sollte p=0.4 senken, war {p_stretched}");
    }

    /// `B<1` (Stauchung Richtung 0.5) ist das Gegenteil: `p=0.6` -> naeher an
    /// 0.5 heran, nicht davon weg.
    #[test]
    fn calibrate_win_prob_with_b_less_than_one_shrinks_toward_half() {
        let p = 0.6;
        let p_shrunk = calibrate_win_prob_with(p, 0.0, 0.5);
        assert!(p_shrunk < p && p_shrunk > 0.5, "b=0.5 sollte p=0.6 Richtung 0.5 stauchen, war {p_shrunk}");
    }

    /// `A` verschiebt den Logit additiv -- bei `b=1.0` muss `A>0` JEDES `p`
    /// anheben (positiver Shift), unabhaengig vom Ausgangswert.
    #[test]
    fn calibrate_win_prob_with_positive_a_shifts_up() {
        for p in [0.1, 0.3, 0.5, 0.7, 0.9] {
            let shifted = calibrate_win_prob_with(p, 1.0, 1.0);
            assert!(shifted > p, "p={p}: a=1.0 sollte anheben, war {shifted}");
        }
    }

    /// Symmetrisches Gegenstueck: `A<0` senkt JEDES `p`.
    #[test]
    fn calibrate_win_prob_with_negative_a_shifts_down() {
        for p in [0.1, 0.3, 0.5, 0.7, 0.9] {
            let shifted = calibrate_win_prob_with(p, -1.0, 1.0);
            assert!(shifted < p, "p={p}: a=-1.0 sollte senken, war {shifted}");
        }
    }

    /// Kern-Eigenschaft (PREREG-Anspruch: "aendert die Ordnung per Definition
    /// NICHT"): fuer `b>0` ist `calibrate_win_prob_with` STRENG MONOTON in `p`
    /// -- Stichproben-Property-Test ueber zufaellig gezogene `(p1,p2,a,b)`-
    /// Quadrupel (deterministischer Seed, reproduzierbar).
    #[test]
    fn calibrate_win_prob_with_preserves_order_for_random_pairs_and_params() {
        let mut rng = StdRng::seed_from_u64(30001);
        let mut checked = 0;
        for _ in 0..500 {
            let p1: f64 = rng.random_range(1e-4..(1.0 - 1e-4));
            let p2: f64 = rng.random_range(1e-4..(1.0 - 1e-4));
            if (p1 - p2).abs() < 1e-9 {
                continue; // gleiche Werte sind kein Ordnungs-Test
            }
            let a: f64 = rng.random_range(-3.0..3.0);
            let b: f64 = rng.random_range(0.05..5.0); // b>0 -- Voraussetzung fuer Monotonie
            let c1 = calibrate_win_prob_with(p1, a, b);
            let c2 = calibrate_win_prob_with(p2, a, b);
            let same_order = (p1 < p2) == (c1 < c2);
            assert!(
                same_order,
                "Ordnung verletzt: p1={p1} p2={p2} a={a} b={b} -> c1={c1} c2={c2}"
            );
            checked += 1;
        }
        assert!(checked >= 400, "zu wenige gueltige Stichproben ({checked}) -- Testaufbau pruefen");
    }

    /// Env-Var-Parsing fuer die beiden neuen Namen -- reine `read_f64_env`-
    /// Weiterverwendung (die generische Parsing-Logik ist bereits oben
    /// getestet), hier nur der Vertrag "richtiger Default-Wert je Var".
    #[test]
    fn read_f64_env_value_cal_a_default_and_parsing() {
        let name = "MOSAIC_TEST_ENV_CAL_A_30A";
        std::env::remove_var(name);
        assert_eq!(read_f64_env(name, 0.0), 0.0);
        std::env::set_var(name, "0.75");
        assert_eq!(read_f64_env(name, 0.0), 0.75);
        std::env::remove_var(name);
    }

    #[test]
    fn read_f64_env_value_cal_b_default_and_parsing() {
        let name = "MOSAIC_TEST_ENV_CAL_B_30B";
        std::env::remove_var(name);
        assert_eq!(read_f64_env(name, 1.0), 1.0);
        std::env::set_var(name, "1.5");
        assert_eq!(read_f64_env(name, 1.0), 1.5);
        std::env::remove_var(name);
    }

    #[test]
    fn read_f64_env_value_cal_invalid_falls_back_to_documented_default() {
        let name_a = "MOSAIC_TEST_ENV_CAL_A_INVALID_30C";
        std::env::set_var(name_a, "nope");
        assert_eq!(read_f64_env(name_a, 0.0), 0.0);
        std::env::remove_var(name_a);

        let name_b = "MOSAIC_TEST_ENV_CAL_B_INVALID_30D";
        std::env::set_var(name_b, "nope");
        assert_eq!(read_f64_env(name_b, 1.0), 1.0);
        std::env::remove_var(name_b);
    }

    /// PREREG_implicit_minimax_backup.md par.1: gleiches Muster wie die
    /// `read_f64_env_value_cal_*`-Tests oben -- reiner `read_f64_env`-
    /// Vertragstest mit synthetischem Namen. HISTORISCHE ANMERKUNG: frueher
    /// stand hier ein Hinweis, dass die prozessweit gecachte OnceLock-
    /// Variante nicht mit wechselnden Werten im selben Testprozess pruefbar
    /// war -- genau DAS war Anlass 2 fuer die Migration nach `SearchConfig`
    /// (PREREG_agent_encapsulation.md par.1/par.4 Punkt 4). Der Kronzeuge
    /// dafuer ist jetzt
    /// `search_config_with_different_alpha_in_same_process_yields_different_selection`
    /// oben (zwei `SearchConfig`-Werte, ein Prozess, unterschiedliche
    /// Selektion). Die reinen Mischformeln selbst bleiben zusaetzlich ueber
    /// `mix_q_with_implicit_minimax`/`completed_q_per_candidate_mixed`
    /// getestet (etabliertes Trennungsmuster von `calibrate_win_prob_with`).
    #[test]
    fn read_f64_env_implicit_minimax_a_default_and_parsing() {
        let name = "MOSAIC_TEST_ENV_IMPLICIT_MINIMAX_A_1";
        std::env::remove_var(name);
        assert_eq!(read_f64_env(name, 0.0), 0.0);
        std::env::set_var(name, "0.2");
        assert_eq!(read_f64_env(name, 0.0), 0.2);
        std::env::remove_var(name);
    }

    // ── Task #30 x Task #28 Interaktion: Korrektur wirkt auf `wr`, NICHT auf
    // `pts`/`opp` ──

    /// Bei `w=0` (Task #28 Blend aus) muss `blended_leaf_win_prob_with` mit
    /// aktiver Kalibrierung (`a,b != 0,1`) exakt `calibrate_win_prob_with(
    /// value_to_win_prob(value), a, b)` liefern -- die Kalibrierung greift
    /// unabhaengig vom Task-#28-Blend-Status.
    #[test]
    fn blended_leaf_win_prob_with_applies_calibration_to_wr_when_w_is_zero() {
        let value = vec![0.3f32];
        let expected = calibrate_win_prob_with(value_to_win_prob(&value), 0.5, 2.0);
        let actual = blended_leaf_win_prob_with(&value, &[], &[], 0.0, 0.0, 0.5, 2.0);
        assert_eq!(actual, expected);
    }

    /// Voller `w>0`+opp-vorhanden-Blend MIT aktiver Kalibrierung: die
    /// Korrektur darf NUR in `wr` einfliessen, `pts`/`u_pts` (also
    /// `opp_aware_points_utility`, das `points`/`opp_points` konsumiert)
    /// bleiben unangetastet -- Nachweis per Handrechnung.
    #[test]
    fn blended_leaf_win_prob_with_calibration_affects_only_wr_not_points_or_opp() {
        let value = vec![0.0f32]; // value_to_win_prob -> 0.5
        let points = vec![0.4f32];
        let opp_points = vec![0.2f32];
        let a = 0.5;
        let b = 1.5;
        // Erwartung: wr_calibrated statt rohem wr=0.5, u_pts unveraendert
        // (0.66, siehe `opp_aware_points_utility_matches_hand_calculation`).
        let wr_calibrated = calibrate_win_prob_with(0.5, a, b);
        let u_pts = opp_aware_points_utility(0.4, 0.2, 0.5);
        let w = 0.5;
        let expected = (1.0 - w) * wr_calibrated + w * u_pts;
        let actual = blended_leaf_win_prob_with(&value, &points, &opp_points, w, 0.5, a, b);
        // Toleranz 1e-6 statt 1e-9 -- `value`/`points`/`opp_points` sind
        // `f32`-Vektoren (wie reale ONNX-Outputs), die Konvertierung nach
        // `f64` fuer die Blend-/Kalibrierungs-Arithmetik ist nicht bit-exakt
        // zur reinen `f64`-Handrechnung (gleiche Begruendung wie beim
        // bestehenden `blended_leaf_win_prob_with_full_blend_matches_hand_
        // calculation`-Test).
        assert!(
            (actual - expected).abs() < 1e-6,
            "actual={actual} expected={expected} (wr_calibrated={wr_calibrated}, u_pts={u_pts})"
        );
        // Gegenprobe: wenn die Korrektur faelschlich AUCH auf u_pts wirken
        // wuerde, kaeme ein anderer Wert heraus -- schliesst das explizit aus.
        let wrong_if_points_were_calibrated =
            (1.0 - w) * wr_calibrated + w * calibrate_win_prob_with(u_pts, a, b);
        assert!(
            (actual - wrong_if_points_were_calibrated).abs() > 1e-6,
            "u_pts darf NICHT kalibriert werden -- actual={actual} sollte von \
             wrong_if_points_were_calibrated={wrong_if_points_were_calibrated} abweichen"
        );
    }

    /// Reiner Formel-Nachweis, dass Default-Kalibrierung (0,1) den bereits
    /// bestehenden `w>0`-Hand-Rechnungs-Test (`blended_leaf_win_prob_with_
    /// full_blend_matches_hand_calculation`) unveraendert reproduziert --
    /// zusaetzliche Absicherung, dass die neuen Parameter am Ende der
    /// Signatur additiv sind (keine Verschiebung bestehender Positional-
    /// Argumente).
    #[test]
    fn blended_leaf_win_prob_with_default_calibration_matches_pre_task30_result() {
        let value = vec![0.0f32];
        let points = vec![0.4f32];
        let opp_points = vec![0.2f32];
        let u = blended_leaf_win_prob_with(&value, &points, &opp_points, 0.5, 0.5, 0.0, 1.0);
        // Schema 20: 0.575 statt 0.58 -- die Aenderung liegt im Epsilon, NICHT
        // in der Task-#30-Kalibrierung, die dieser Test absichert (A=0/B=1
        // bleibt die Identitaet).
        assert!((u - 0.575).abs() < 1e-6, "u={u}, erwartet 0.575 (Kalibrierung A=0/B=1 = Identitaet)");
    }

    // ── Backend-Entscheidungsgleichheits-Helfer (`evaluations/
    // PREREG_gpu_inference_path.md`): urspruenglich fuer die Weg-A-
    // Wirkungsmessung tract<->torch gebaut (Weg A ist 2026-08-15 entfernt,
    // gemessen verworfen -- PREREG §9); weiterverwendet von den Weg-B-
    // (`ort_cuda_*`) und Weg-V-Tests (`interleaved_*`) unten.

    /// Reproduziert `build_gumbel_tree_inner`s Score-/Sortier-Schritt (siehe
    /// dortige Zeilen ~3644-3676: `score(a) = g(a) + ln(prior(a))`, `g(a) ~
    /// Gumbel(0,1)`, absteigend sortiert, Top-`m_prime` behalten) OHNE den
    /// Rest der Baumsuche -- reicht fuer die reine "welche Aktionen landen
    /// in der Top-m-Menge"-Frage. `acts` MUSS bereits in der von
    /// `build_untried_actions` gelieferten Reihenfolge sein (nach Prior
    /// absteigend) -- die Ziehreihenfolge des Gumbel-Rauschens haengt
    /// GENAU DAVON ab (Treue zum Original, siehe Funktionskommentar dort).
    fn gumbel_topm_set<R: Rng + ?Sized>(acts: &[(Action, f32)], m_prime: usize, rng: &mut R) -> Vec<Action> {
        let mut scored: Vec<(f64, usize)> = acts
            .iter()
            .enumerate()
            .map(|(i, &(_, p))| {
                let g = sample_gumbel(rng);
                (g + (p as f64).max(1e-9).ln(), i)
            })
            .collect();
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        scored.into_iter().take(m_prime).map(|(_, i)| acts[i].0.clone()).collect()
    }

    /// Policy-Logits, maskiert auf die EINDEUTIGEN legalen Aktions-IDs (exakt
    /// dieselbe Maskierung wie `build_untried_actions`s `unique_ids`, siehe
    /// dortiger Kommentar) -- fuer die REINE, rauschfreie Argmax-Frage
    /// (Metrik 1). Gibt die (id, logit)-Paare absteigend nach Logit sortiert
    /// zurueck.
    fn legal_logits_sorted(state: &GameState, logits: &[f32]) -> Vec<(usize, f32)> {
        let base_actions = drafting_actions(state);
        let mut ids: Vec<usize> =
            base_actions.iter().map(|a| crate::self_play::action_to_id_direct(state, a)).collect();
        ids.sort_unstable();
        ids.dedup();
        let mut pairs: Vec<(usize, f32)> =
            ids.iter().map(|&id| (id, logits.get(id).copied().unwrap_or(f32::NEG_INFINITY))).collect();
        pairs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        pairs
    }

    // ── Weg B (`evaluations/PREREG_gpu_inference_path.md` §11), Nutzer-Auftrag
    // "fang an" 2026-08-12, Schritt 2 -- ausdruecklich verlangt, weil leicht
    // uebersehen: die 0-von-1148 der (2026-08-15 entfernten) Weg-A-Messung
    // (tract<->torch) und die unten folgende (synchron<->verschraenkt, beide
    // tract) decken KEIN weiteres Backend ab. ORT-CUDA ist ein EIGENER
    // Inferenz-Mechanismus (eigener Graph-Optimierer, eigene CUDA-Kernels)
    // und braucht seinen EIGENEN Nachweis. Wiederverwendet dieselben Helfer
    // (`legal_logits_sorted`, `gumbel_topm_set`) wie oben.

    /// Entscheidungsgleichheit tract<->ORT-CUDA: Argmax + Gumbel-Top-m auf
    /// denselben 1148 Zustaenden wie die fruehere Weg-A-Wirkungsmessung,
    /// das eingefrorene Champion-Modell (`test_champion_model_path`; bis 2026-09-06
    /// hart `alphazero_v20_2d_opp_brierbest.onnx`, ausrotiert), ZUSAETZLICH
    /// die maximale Rohwert-Abweichung je Kopf.
    ///
    /// KEIN Urteil hier -- nur Zahlen. Weicht die Entscheidung ab: BERICHTEN,
    /// NICHT die Toleranz anpassen (Auftragstext) -- bei ORT ist eine
    /// Abweichung plausibler als bei torch (anderer Graph-Optimierer als
    /// tract UND als PyTorch), also keine Erwartung von exakt 0 vorwegnehmen,
    /// nur ehrlich zaehlen.
    ///
    /// `#[cfg(feature = "ort_cuda_probe")]` + `#[ignore]`: braucht die
    /// optionale `ort`-Abhaengigkeit UND die ORT-CUDA-Provider-/Torch-CUDA-12-
    /// Laufzeit-DLLs neben dem Testbinary (Handkopie, siehe
    /// `evaluations/PREREG_gpu_inference_path.md` §11) -- kein regulaerer
    /// `cargo test`-Lauf erfuellt das automatisch, deshalb zusaetzlich
    /// `#[ignore]` obwohl das Feature schon gate-haelt (das Feature gate haelt
    /// nur das KOMPILIEREN ab, nicht die Laufzeit-DLL-Verfuegbarkeit).
    /// Aufruf: `cargo test --release --lib --features ort_cuda_probe -- --ignored net_mcts::tests::ort_cuda_matches_tract_gumbel_root_selection --nocapture`
    #[cfg(feature = "ort_cuda_probe")]
    #[test]
    #[ignore]
    fn ort_cuda_matches_tract_gumbel_root_selection() {
        use crate::net::Net;

        let states_path = std::env::var("MOSAIC_FROZEN_STATES_JSON").unwrap_or_else(|_| panic!(
            "MOSAIC_FROZEN_STATES_JSON nicht gesetzt -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        ));
        let raw = std::fs::read_to_string(&states_path).unwrap_or_else(|e| panic!(
            "{states_path} nicht lesbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        ));
        let records: Vec<Value> = serde_json::from_str(&raw).expect("JSON-Array erwartet");
        assert!(!records.is_empty(), "leere Zustandsliste -- Export fehlgeschlagen?");

        let onnx_path = crate::net::test_champion_model_path();
        let net = Net::load_auto(onnx_path.to_str().unwrap()).unwrap_or_else(|e| panic!(
            "{onnx_path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        ));

        let m_for_400_sims = gumbel_top_m_for_budget(400);
        println!("gumbel_top_m_for_budget(400) = {m_for_400_sims}");

        let mut n_total = 0usize;
        let mut n_argmax_mismatch = 0usize;
        let mut n_topm_mismatch = 0usize;
        let mut argmax_mismatch_gaps: Vec<(usize, f32, f32)> = Vec::new();
        let mut max_abs = [0f32; 4]; // policy, value, moon, points -- gleiche Reihenfolge wie net.rs::eval_batch

        let chunk_size = crate::net::EVAL_BATCH_MAX_N;
        for chunk in records.chunks(chunk_size) {
            let mut states: Vec<GameState> = Vec::with_capacity(chunk.len());
            let mut record_indices: Vec<usize> = Vec::with_capacity(chunk.len());
            for entry in chunk {
                let record_index = entry["record_index"].as_u64().unwrap() as usize;
                let mut rng = StdRng::seed_from_u64(record_index as u64);
                match crate::serialize::json_to_state(&entry["state"], &mut rng) {
                    Ok(s) => {
                        states.push(s);
                        record_indices.push(record_index);
                    }
                    Err(e) => eprintln!("  ⚠️  record #{record_index}: json_to_state fehlgeschlagen ({e}) -- ausgelassen."),
                }
            }
            if states.is_empty() {
                continue;
            }
            let feats: Vec<Vec<f32>> = states.iter().map(|s| crate::features::features_for_net(&net, s)).collect();
            let refs: Vec<&[f32]> = feats.iter().map(|v| v.as_slice()).collect();

            let tract_out = net.eval_batch(&refs).expect("tract eval_batch");
            let ort_out = crate::net_ort::eval_batch_via_ort_cuda(&net, &refs)
                .expect("ORT-CUDA-Rundlauf (CUDA-Session muss aufbaubar sein -- siehe PREREG §11 fuer die DLL-Handkopie)");
            assert_eq!(tract_out.len(), states.len());
            assert_eq!(ort_out.len(), states.len());

            for i in 0..states.len() {
                let state = &states[i];
                let record_index = record_indices[i];
                let (policy_t, value_t, moon_t, points_t) = &tract_out[i];
                let (policy_o, value_o, moon_o, points_o) = &ort_out[i];

                // ── Max. Rohwert-Abweichung je Kopf ──
                for (idx, (a, b)) in [(policy_t, policy_o), (value_t, value_o), (moon_t, moon_o), (points_t, points_o)]
                    .iter()
                    .enumerate()
                {
                    for (x, y) in a.iter().zip(b.iter()) {
                        let d = (x - y).abs();
                        if d > max_abs[idx] {
                            max_abs[idx] = d;
                        }
                    }
                }

                // ── Metrik 1: Argmax (rauschfrei) ──
                let sorted_t = legal_logits_sorted(state, policy_t);
                let sorted_o = legal_logits_sorted(state, policy_o);
                assert_eq!(sorted_t.len(), sorted_o.len(), "record #{record_index}: unterschiedliche Legal-ID-Menge?!");
                assert!(!sorted_t.is_empty(), "record #{record_index}: keine legalen Aktionen an einer Drafting-Wurzel?!");
                n_total += 1;
                if sorted_t[0].0 != sorted_o[0].0 {
                    n_argmax_mismatch += 1;
                    let gap_t = if sorted_t.len() > 1 { sorted_t[0].1 - sorted_t[1].1 } else { f32::INFINITY };
                    let gap_o = if sorted_o.len() > 1 { sorted_o[0].1 - sorted_o[1].1 } else { f32::INFINITY };
                    argmax_mismatch_gaps.push((record_index, gap_t, gap_o));
                }

                // ── Metrik 2: Gumbel-Top-m-Menge ──
                let mut moon_arr_t = [0f32; 5];
                for (j, s) in moon_t.iter().take(5).enumerate() {
                    moon_arr_t[j] = *s;
                }
                let mut moon_arr_o = [0f32; 5];
                for (j, s) in moon_o.iter().take(5).enumerate() {
                    moon_arr_o[j] = *s;
                }
                let (acts_t, _) = build_untried_actions(state, policy_t, &moon_arr_t, true, MOON_ORDER_VARIANTS_DEFAULT);
                let (acts_o, _) = build_untried_actions(state, policy_o, &moon_arr_o, true, MOON_ORDER_VARIANTS_DEFAULT);
                assert_eq!(
                    acts_t.len(),
                    acts_o.len(),
                    "record #{record_index}: unterschiedliche Kandidatenzahl nach Moon-Expansion?!"
                );
                let n_root = acts_t.len();
                let m_prime = m_for_400_sims.min(n_root);

                let seed = 900_000_000u64 + record_index as u64;
                let mut rng_t = StdRng::seed_from_u64(seed);
                let mut rng_o = StdRng::seed_from_u64(seed);
                let set_t = gumbel_topm_set(&acts_t, m_prime, &mut rng_t);
                let set_o = gumbel_topm_set(&acts_o, m_prime, &mut rng_o);
                let sets_match = set_t.len() == set_o.len() && set_t.iter().all(|a| set_o.contains(a));
                if !sets_match {
                    n_topm_mismatch += 1;
                }
            }
        }

        let argmax_rate = n_argmax_mismatch as f64 / n_total as f64;
        let topm_rate = n_topm_mismatch as f64 / n_total as f64;
        println!("\n=== Entscheidungsgleichheit tract<->ORT-CUDA (Weg B) ===");
        println!("Stellungen verarbeitet: {n_total}");
        println!("Argmax-Abweichung:      {n_argmax_mismatch}/{n_total} ({:.4}%)", argmax_rate * 100.0);
        println!("Top-{m_for_400_sims}-Mengen-Abweichung: {n_topm_mismatch}/{n_total} ({:.4}%)", topm_rate * 100.0);
        if argmax_mismatch_gaps.is_empty() {
            println!("Keine Argmax-Abweichungen -- keine Logit-Abstaende zu berichten.");
        } else {
            println!("Logit-Abstaende (Platz1-Platz2) in den Argmax-Abweichungsfaellen (tract | ORT-CUDA):");
            for (idx, gap_t, gap_o) in &argmax_mismatch_gaps {
                println!("  record #{idx}: tract={gap_t:.6}  ort_cuda={gap_o:.6}");
            }
        }
        println!("\nMax. Rohwert-Abweichung je Kopf (tract vs. ORT-CUDA):");
        for (name, m) in ["policy", "value", "moon", "points"].iter().zip(max_abs.iter()) {
            println!("  {name}: {m:.8}");
        }
    }

    /// Wie [`gumbel_topm_set`], aber gibt die VOLLSTAENDIGE (nicht auf
    /// `m_prime` gekuerzte) nach Score absteigend sortierte Liste zurueck --
    /// gleiche RNG-Verbrauchsreihenfolge (dieselbe `.enumerate()`-Iteration
    /// ueber `acts`), also fuer denselben Seed bit-identisch zu den ersten
    /// `m_prime` Eintraegen, die `gumbel_topm_set` liefern wuerde. Gebraucht
    /// fuer die Rang-/Abstands-Diagnose unten (PREREG §14, Nutzer-Auftrag
    /// 2026-08-12): `gumbel_topm_set` selbst gibt nur die MENGE zurueck, keine
    /// Raenge/Scores.
    /// PREREG §15 (Nutzer-Auftrag 2026-08-12, Zuordnungs-Hypothese): Rueckgabe
    /// jetzt `(score, g, idx)` statt `(score, idx)` -- EXAKT dasselbe Tupel-
    /// Layout wie das echte Produktions-`scored` in
    /// `build_gumbel_tree_inner` (net_mcts.rs:3719 `Vec<(f64, f64, usize)>`),
    /// damit sich `g` (der rohe Gumbel-Zug) UND `ln(prior)` (aus `score - g`
    /// rekonstruierbar) je Kandidat einzeln berichten lassen -- fuer die
    /// Frage "bekommen zwei tauschende Kandidaten unterschiedliche
    /// Zufallszahlen" reicht die reine Score-Summe nicht.
    // Diagnose-Helfer der Rangfolge-Messkette (PREREG_gpu_inference_path §15/§16);
    // nur von #[ignore]-/Feature-Tests gerufen, im Normallauf bewusst ungenutzt.
    #[allow(dead_code)]
    fn gumbel_scored_sorted<R: Rng + ?Sized>(acts: &[(Action, f32)], rng: &mut R) -> Vec<(f64, f64, usize)> {
        let mut scored: Vec<(f64, f64, usize)> = acts
            .iter()
            .enumerate()
            .map(|(i, &(_, p))| {
                let g = sample_gumbel(rng);
                (g + (p as f64).max(1e-9).ln(), g, i)
            })
            .collect();
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        scored
    }

    /// PREREG §14 (Nutzer-Auftrag 2026-08-12): NUR der eine abweichende
    /// Zustand aus §13 (1/1148 bei ausgeschaltetem TF32) -- welcher, an
    /// welcher Rangstelle die Mengen auseinandergehen, der Score-Abstand am
    /// Schnitt in BEIDEN Backends, und zum Vergleich dieselbe Abstandsgroesse
    /// ueber die 1147 NICHT abweichenden Zustaende (Median, 10%-Quantil).
    /// KEINE Deutung hier -- nur die vier angeforderten Zahlen, `println!`.
    ///
    /// `#[cfg(feature = "ort_cuda_probe")]` + `#[ignore]`: gleiche
    /// Voraussetzungen wie `ort_cuda_matches_tract_gumbel_root_selection`
    /// (`ort`-Feature, ORT-CUDA-Provider-/Torch-CUDA-12-DLLs neben dem
    /// Testbinary, `MOSAIC_FROZEN_STATES_JSON`).
    /// Aufruf: `cargo test --release --lib --features ort_cuda_probe -- --ignored net_mcts::tests::ort_cuda_single_deviation_gap_diagnostic --nocapture`
    #[cfg(feature = "ort_cuda_probe")]
    #[test]
    #[ignore]
    fn ort_cuda_single_deviation_gap_diagnostic() {
        use crate::net::Net;

        let states_path = std::env::var("MOSAIC_FROZEN_STATES_JSON").unwrap_or_else(|_| panic!(
            "MOSAIC_FROZEN_STATES_JSON nicht gesetzt -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        ));
        let raw = std::fs::read_to_string(&states_path).unwrap_or_else(|e| panic!(
            "{states_path} nicht lesbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        ));
        let records: Vec<Value> = serde_json::from_str(&raw).expect("JSON-Array erwartet");
        assert!(!records.is_empty());

        let onnx_path = crate::net::test_champion_model_path();
        let net = Net::load_auto(onnx_path.to_str().unwrap()).unwrap_or_else(|e| panic!(
            "{onnx_path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        ));

        let m_for_400_sims = gumbel_top_m_for_budget(400);

        // Je Zustand mit echtem Schnitt (0 < m_prime < n_root): der
        // Rang-m_prime/m_prime+1-Score-Abstand in TRACTS eigener Rangfolge
        // (Referenzgroesse fuer die Populationsverteilung, Punkt 4) UND ob
        // die Top-m_prime-MENGE zwischen den Backends abweicht.
        struct Rec {
            record_index: usize,
            round: u32,
            n_root: usize,
            m_prime: usize,
            gap_tract: f64,
            gap_ort: f64,
            deviates: bool,
        }
        let mut recs: Vec<Rec> = Vec::new();
        let mut n_no_real_cutoff = 0usize;

        let chunk_size = crate::net::EVAL_BATCH_MAX_N;
        for chunk in records.chunks(chunk_size) {
            let mut states: Vec<GameState> = Vec::with_capacity(chunk.len());
            let mut record_indices: Vec<usize> = Vec::with_capacity(chunk.len());
            for entry in chunk {
                let record_index = entry["record_index"].as_u64().unwrap() as usize;
                let mut rng = StdRng::seed_from_u64(record_index as u64);
                match crate::serialize::json_to_state(&entry["state"], &mut rng) {
                    Ok(s) => {
                        states.push(s);
                        record_indices.push(record_index);
                    }
                    Err(e) => eprintln!("  ⚠️  record #{record_index}: json_to_state fehlgeschlagen ({e}) -- ausgelassen."),
                }
            }
            if states.is_empty() {
                continue;
            }
            let feats: Vec<Vec<f32>> = states.iter().map(|s| crate::features::features_for_net(&net, s)).collect();
            let refs: Vec<&[f32]> = feats.iter().map(|v| v.as_slice()).collect();

            let tract_out = net.eval_batch(&refs).expect("tract eval_batch");
            let ort_out = crate::net_ort::eval_batch_via_ort_cuda(&net, &refs)
                .expect("ORT-CUDA-Rundlauf (CUDA-Session muss aufbaubar sein)");

            for i in 0..states.len() {
                let state = &states[i];
                let record_index = record_indices[i];
                let (policy_t, _v_t, moon_t, _pt_t) = &tract_out[i];
                let (policy_o, _v_o, moon_o, _pt_o) = &ort_out[i];

                let mut moon_arr_t = [0f32; 5];
                for (j, s) in moon_t.iter().take(5).enumerate() {
                    moon_arr_t[j] = *s;
                }
                let mut moon_arr_o = [0f32; 5];
                for (j, s) in moon_o.iter().take(5).enumerate() {
                    moon_arr_o[j] = *s;
                }
                let (acts_t, _) = build_untried_actions(state, policy_t, &moon_arr_t, true, MOON_ORDER_VARIANTS_DEFAULT);
                let (acts_o, _) = build_untried_actions(state, policy_o, &moon_arr_o, true, MOON_ORDER_VARIANTS_DEFAULT);
                assert_eq!(acts_t.len(), acts_o.len(), "record #{record_index}: unterschiedliche Kandidatenzahl nach Moon-Expansion?!");
                let n_root = acts_t.len();
                let m_prime = m_for_400_sims.min(n_root);
                if m_prime == 0 || m_prime >= n_root {
                    // Kein echter Schnitt moeglich (alle Kandidaten passen
                    // sowieso hinein) -- keine "16./17. Stelle" zu berichten,
                    // ausgelassen fuer die Abstandsmessung.
                    n_no_real_cutoff += 1;
                    continue;
                }

                let seed = 900_000_000u64 + record_index as u64;
                let mut rng_t = StdRng::seed_from_u64(seed);
                let mut rng_o = StdRng::seed_from_u64(seed);
                let sorted_t = gumbel_scored_sorted(&acts_t, &mut rng_t);
                let sorted_o = gumbel_scored_sorted(&acts_o, &mut rng_o);

                let top_t: Vec<Action> = sorted_t[..m_prime].iter().map(|&(_, _, idx)| acts_t[idx].0.clone()).collect();
                let top_o: Vec<Action> = sorted_o[..m_prime].iter().map(|&(_, _, idx)| acts_o[idx].0.clone()).collect();
                let deviates = !(top_t.len() == top_o.len() && top_t.iter().all(|a| top_o.contains(a)));

                let gap_tract = sorted_t[m_prime - 1].0 - sorted_t[m_prime].0;
                let gap_ort = sorted_o[m_prime - 1].0 - sorted_o[m_prime].0;

                if deviates {
                    // ── Punkt 1+2: welcher Zustand, an welcher Rangstelle ──
                    let extra_t: Vec<&Action> = top_t.iter().filter(|a| !top_o.contains(a)).collect();
                    let extra_o: Vec<&Action> = top_o.iter().filter(|a| !top_t.contains(a)).collect();
                    println!("\n=== EINZIGER ABWEICHENDER ZUSTAND ===");
                    println!("record_index: {record_index}");
                    println!("Runde: {}", state.round_number);
                    println!("Kandidaten nach Moon-Expansion (n_root): {n_root}");
                    println!("m_prime (Schnitt bei 400 Sims): {m_prime}");
                    // PREREG §15 (Zuordnungs-Hypothese, Nutzer-Auftrag
                    // 2026-08-12): fuer JEDE tauschende Aktion zusaetzlich (a)
                    // ihre POSITION in `acts_t`/`acts_o` (= der `.enumerate()`-
                    // Index, an dem `net_mcts.rs:3722-3726` den Gumbel-Zug
                    // zieht) und (b) den ROHEN gezogenen Gumbel-Wert `g` (nicht
                    // nur die Score-Summe) -- direkte Antwort auf "gleiche
                    // Aufzaehlungsreihenfolge? gleiche Zufallszahl?".
                    let pos_in = |acts: &[(Action, f32)], target: &Action| -> Option<usize> {
                        acts.iter().position(|(a, _)| a == target)
                    };
                    let rank_score_g = |sorted: &[(f64, f64, usize)], acts: &[(Action, f32)], target: &Action| -> Option<(usize, f64, f64)> {
                        sorted
                            .iter()
                            .position(|&(_, _, idx)| &acts[idx].0 == target)
                            .map(|p| (p + 1, sorted[p].0, sorted[p].1))
                    };
                    println!("Nur in tracts Top-{m_prime} (faellt bei ORT heraus):");
                    for a in &extra_t {
                        let idx_t = pos_in(&acts_t, a);
                        let idx_o = pos_in(&acts_o, a);
                        let (rank_t, score_t, g_t) = rank_score_g(&sorted_t, &acts_t, a).unwrap();
                        let (rank_o, score_o, g_o) = rank_score_g(&sorted_o, &acts_o, a).unwrap();
                        println!("  {a:?}");
                        println!("    Position in acts_t (0-idx): {idx_t:?}   Position in acts_o (0-idx): {idx_o:?}");
                        println!("    tract:    Rang={rank_t} Score={score_t:.6} g={g_t:.6} ln(prior)={:.6}", score_t - g_t);
                        println!("    ORT-CUDA: Rang={rank_o} Score={score_o:.6} g={g_o:.6} ln(prior)={:.6}", score_o - g_o);
                    }
                    println!("Nur in ORT-CUDAs Top-{m_prime} (kommt neu herein):");
                    for a in &extra_o {
                        let idx_t = pos_in(&acts_t, a);
                        let idx_o = pos_in(&acts_o, a);
                        let (rank_t, score_t, g_t) = rank_score_g(&sorted_t, &acts_t, a).unwrap();
                        let (rank_o, score_o, g_o) = rank_score_g(&sorted_o, &acts_o, a).unwrap();
                        println!("  {a:?}");
                        println!("    Position in acts_t (0-idx): {idx_t:?}   Position in acts_o (0-idx): {idx_o:?}");
                        println!("    tract:    Rang={rank_t} Score={score_t:.6} g={g_t:.6} ln(prior)={:.6}", score_t - g_t);
                        println!("    ORT-CUDA: Rang={rank_o} Score={score_o:.6} g={g_o:.6} ln(prior)={:.6}", score_o - g_o);
                    }
                    // ── Punkt 3 (urspruenglicher Auftrag): die gumbel-
                    // perturbierten SCORES der beiden konkurrierenden
                    // Kandidaten an der Schnittstelle (Rang m_prime und
                    // m_prime+1), in BEIDEN Backends, plus deren Abstand. ──
                    println!(
                        "tract:    Rang{m_prime}-Score={:.6}  Rang{}-Score={:.6}  Abstand={:.6}",
                        sorted_t[m_prime - 1].0,
                        m_prime + 1,
                        sorted_t[m_prime].0,
                        gap_tract
                    );
                    println!(
                        "ORT-CUDA: Rang{m_prime}-Score={:.6}  Rang{}-Score={:.6}  Abstand={:.6}",
                        sorted_o[m_prime - 1].0,
                        m_prime + 1,
                        sorted_o[m_prime].0,
                        gap_ort
                    );
                }

                recs.push(Rec { record_index, round: state.round_number, n_root, m_prime, gap_tract, gap_ort, deviates });
            }
        }

        let n_total = recs.len();
        let n_deviating = recs.iter().filter(|r| r.deviates).count();
        println!("\n=== ZUSAMMENFASSUNG ===");
        println!("Zustaende mit echtem Schnitt (0 < m_prime < n_root): {n_total} (ausgelassen ohne echten Schnitt: {n_no_real_cutoff})");
        println!("davon abweichend: {n_deviating}");

        // ── Punkt 4: Verteilung des Rang-m_prime/m_prime+1-Abstands ueber
        // die NICHT abweichenden Zustaende (tracts eigene Rangfolge als
        // durchgehende Referenzgroesse) -- Median und 10%-Quantil. ──
        let mut gaps_non_deviating: Vec<f64> = recs.iter().filter(|r| !r.deviates).map(|r| r.gap_tract).collect();
        gaps_non_deviating.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let quantile = |sorted: &[f64], q: f64| -> f64 {
            if sorted.is_empty() {
                return f64::NAN;
            }
            let pos = q * (sorted.len() - 1) as f64;
            let lo = pos.floor() as usize;
            let hi = pos.ceil() as usize;
            if lo == hi {
                sorted[lo]
            } else {
                sorted[lo] + (sorted[hi] - sorted[lo]) * (pos - lo as f64)
            }
        };
        let median_non_dev = quantile(&gaps_non_deviating, 0.5);
        let p10_non_dev = quantile(&gaps_non_deviating, 0.1);
        println!(
            "Rang-Schnitt-Abstand (tract) ueber {} NICHT abweichende Zustaende: Median={:.6}  10%-Quantil={:.6}",
            gaps_non_deviating.len(),
            median_non_dev,
            p10_non_dev
        );

        for r in recs.iter().filter(|r| r.deviates) {
            println!(
                "\nAbweichender Zustand record#{}: Runde={} n_root={} m_prime={} gap_tract={:.6} gap_ort={:.6}",
                r.record_index, r.round, r.n_root, r.m_prime, r.gap_tract, r.gap_ort
            );
        }
    }

    /// PREREG §16 (Nutzer-Auftrag 2026-08-12): Verteilungsvergleich statt
    /// Punktvergleich, MIT SELBSTKONTROLLE. §15 zeigte: Punktgleichheit ist
    /// fuer keinen Backend-Wechsel erreichbar (die Gumbel-Zuordnung haengt an
    /// der prior-abhaengigen Aufzaehlungsreihenfolge, eine Stoerung ab ~1e-6
    /// kann benachbarte Kandidaten tauschen). Gumbel-Top-m ist aber ohnehin
    /// eine STOCHASTISCHE Auswahl -- die Frage ist, ob ein Backend-Wechsel
    /// wie ein Seed-Wechsel wirkt (Menge aus derselben Verteilung) oder wie
    /// etwas anderes.
    ///
    /// ## Stichprobe (Auswahl OHNE Rosinen) -- GEAENDERT nach Pilotlauf
    ///
    /// Nur Zustaende mit einem ECHTEN Schnitt (`m_prime < n_root`, wie in §14
    /// definiert) tragen ueberhaupt stochastische Information (bei
    /// `m_prime >= n_root` ist die Top-m-Menge IMMER die volle
    /// Kandidatenmenge, unabhaengig vom Seed) -- ein STRUKTURELLER, nicht
    /// ergebnisabhaengiger Filter (455 von 1148 in dieser Sitzung GEPRUEFT).
    ///
    /// URSPRUENGLICHER Plan: eine Zufallsstichprobe von `N_STATES=60` aus
    /// diesen 455 (fester Seed `SAMPLE_SEED`, `rand::seq::index::sample` ohne
    /// Zuruecklegen) -- am unteren Rand des im Auftrag genannten Rahmens
    /// (50-100). Ein Pilotlauf damit ergab bei ALLEN DREI Vergleichen EXAKT
    /// dieselbe Zahl (0,2100 max / 0,0117 Mittel, `n=7571`) -- kein
    /// Messfehler: bei einer Basisrate von 1/455 (~0,22%, §14) liegt der
    /// Erwartungswert an Treffern bei `N=60` bei nur ~0,13, die Stichprobe
    /// verfehlt das seltene Vertauschungs-Ereignis mit sehr hoher
    /// Wahrscheinlichkeit komplett -- und dann sind alle Kandidatenlisten-
    /// Reihenfolgen ueber alle Arme hinweg identisch (§15), Vergleich 1/2
    /// werden numerisch zur Selbstkontrolle.
    ///
    /// DESHALB (eigene Entscheidung, nicht vorgegeben): die VOLLE Menge der
    /// 455 Real-Schnitt-Zustaende verwendet, KEINE Stichprobe mehr --
    /// deterministisch, keine Stichproben-Glücksfrage, und mit `K=200`/
    /// Zustand immer noch schnell (Pilotlauf bei `N=60`: 3,7s).
    ///
    /// ## K und die Seed-Aufteilung
    ///
    /// `K=200` (wie im Auftrag vorgeschlagen), aber ALLE DREI Vergleiche
    /// nutzen dieselbe Aufloesung: `K/2=100` DISJUNKTE Seeds je Seite (Seeds
    /// 0..99 vs. 100..199 je Zustand) -- nicht `K` gegen `K`. Begruendung:
    /// die Selbstkontrolle (Vergleich 3) braucht zwei disjunkte Stichproben
    /// AUS DERSELBEN Verteilung, um die reine Stichproben-Rauschgrenze BEI
    /// GEGEBENER Seitengroesse zu bestimmen -- fuer einen fairen Vergleich
    /// ("dieselbe Aufloesung", Auftragstext) muessen die Vergleiche 1/2
    /// GENAU DIESELBE Seitengroesse (100) und denselben Aufbau (disjunkte
    /// Seed-Haelften) verwenden, sonst waere die Rauschgrenze fuer eine
    /// andere Aufloesung gemessen als die Vergleiche selbst. Seite A ist in
    /// ALLEN DREI Vergleichen dieselbe Berechnung (tract/synchron, Seeds
    /// 0..99) -- Seite B unterscheidet sich: ORT-CUDA (Vgl. 1), verschraenkt
    /// (Vgl. 2), tract/synchron erneut mit den ANDEREN 100 Seeds (Vgl. 3,
    /// Selbstkontrolle).
    ///
    /// ## Die drei Vergleiche (je Zustand, je Kandidat: Haeufigkeit ueber die
    /// jeweilige 100er-Seed-Haelfte, dann `|Differenz|`, ueber ALLE
    /// Zustand-Kandidat-Paare der Stichprobe zu Max/Mittel aggregiert)
    ///
    /// 1. tract (Seeds 0..99) gegen ORT-CUDA (Seeds 100..199).
    /// 2. synchron/tract (Seeds 0..99) gegen verschraenkt/tract via
    ///    `net_batcher.rs` (Seeds 100..199).
    /// 3. SELBSTKONTROLLE: tract (Seeds 0..99) gegen tract (Seeds 100..199)
    ///    -- DIESELBE Policy-Ausgabe, nur disjunkte Seeds. Reine
    ///    Stichproben-Rauschgrenze, ohne jede Backend-/Pfad-Differenz.
    ///
    /// KEINE Deutung hier, ob innerhalb/ausserhalb der Selbstkontrolle
    /// akzeptabel ist -- nur die drei Masse und die Grenze selbst, `println!`.
    ///
    /// `#[cfg(feature = "ort_cuda_probe")]` + `#[ignore]`: gleiche
    /// Voraussetzungen wie die anderen ORT-CUDA-Tests (Feature, DLLs neben
    /// dem Testbinary, `MOSAIC_FROZEN_STATES_JSON`).
    /// Aufruf: `cargo test --release --lib --features ort_cuda_probe -- --ignored net_mcts::tests::ort_cuda_topm_distribution_vs_selfcontrol --nocapture`
    #[cfg(feature = "ort_cuda_probe")]
    #[test]
    #[ignore]
    fn ort_cuda_topm_distribution_vs_selfcontrol() {
        use crate::net::Net;
        use std::collections::VecDeque;
        use std::sync::{Arc, Mutex};

        let states_path = std::env::var("MOSAIC_FROZEN_STATES_JSON").unwrap_or_else(|_| panic!(
            "MOSAIC_FROZEN_STATES_JSON nicht gesetzt -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        ));
        let raw = std::fs::read_to_string(&states_path).unwrap_or_else(|e| panic!(
            "{states_path} nicht lesbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        ));
        let records: Vec<Value> = serde_json::from_str(&raw).expect("JSON-Array erwartet");
        assert!(!records.is_empty());

        let onnx_path = crate::net::test_champion_model_path();
        let net = Arc::new(Net::load_auto(onnx_path.to_str().unwrap()).unwrap_or_else(|e| panic!(
            "{onnx_path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        )));

        // EIGENE ENTSCHEIDUNG, NACHTRAEGLICH GEAENDERT (siehe Bericht): ein
        // Pilotlauf mit `N_STATES=60` (Zufallsstichprobe, Seed `SAMPLE_SEED`)
        // ergab bei allen drei Vergleichen EXAKT dieselbe Zahl (0,2100 max /
        // 0,0117 Mittel) -- kein Messfehler, sondern die erwartete Folge der
        // in §14 gemessenen Basisrate: NUR 1 von 455 Zustaenden zeigt je
        // ueberhaupt eine Rang-Vertauschung (~0,22%), der Erwartungswert bei
        // N=60 liegt bei ~0,13 Treffern -- eine Stichprobe verfehlt das
        // seltene Ereignis mit sehr hoher Wahrscheinlichkeit komplett, und
        // dann sind Vergleich 1/2 numerisch nichts anderes als die
        // Selbstkontrolle (dieselben Aktionslisten-Reihenfolgen in allen
        // Armen, siehe §15). Deshalb HIER die VOLLE Menge der 455
        // Real-Schnitt-Zustaende verwendet, NICHT eine Stichprobe daraus --
        // deterministisch, keine Stichproben-Glücksfrage mehr, und mit
        // K=200/Zustand immer noch schnell (Pilotlauf: 3,7s bei N=60, siehe
        // Bericht). `N_STATES=60` bleibt unten als Konstante zur
        // Nachvollziehbarkeit des Pilotlaufs stehen, wird aber NICHT mehr
        // fuer die Stichprobenziehung verwendet (`eligible.len()` bestimmt
        // jetzt die tatsaechliche Menge).
        #[allow(dead_code)]
        const N_STATES_PILOT: usize = 60; // Pilotlauf-Dokumentation, siehe Kommentar oben.
        const K_HALF: usize = 100; // 100 gegen 100 = K=200 gesamt, siehe Funktionskommentar.

        let m_for_400_sims = gumbel_top_m_for_budget(400);

        // ── Schritt 1: tract-Screening ueber ALLE Zustaende -- n_root/m_prime
        // sind backend-unabhaengig (haengen nur am Zustand, siehe §14/§15),
        // ein Backend reicht zur Bestimmung, welche Zustaende einen echten
        // Schnitt haben. ──
        let mut all_states: Vec<GameState> = Vec::with_capacity(records.len());
        let mut all_record_indices: Vec<usize> = Vec::with_capacity(records.len());
        for entry in &records {
            let record_index = entry["record_index"].as_u64().unwrap() as usize;
            let mut rng = StdRng::seed_from_u64(record_index as u64);
            match crate::serialize::json_to_state(&entry["state"], &mut rng) {
                Ok(s) => {
                    all_states.push(s);
                    all_record_indices.push(record_index);
                }
                Err(e) => eprintln!("  ⚠️  record #{record_index}: json_to_state fehlgeschlagen ({e}) -- ausgelassen."),
            }
        }
        let all_feats: Vec<Vec<f32>> =
            all_states.iter().map(|s| crate::features::features_for_net(&net, s)).collect();

        let mut eligible: Vec<usize> = Vec::new();
        let chunk_size = crate::net::EVAL_BATCH_MAX_N;
        let mut offset = 0usize;
        for chunk in all_feats.chunks(chunk_size) {
            let refs: Vec<&[f32]> = chunk.iter().map(|v| v.as_slice()).collect();
            let out = net.eval_batch(&refs).expect("tract-Screening eval_batch");
            for (j, (policy, _v, moon, _pt)) in out.iter().enumerate() {
                let i = offset + j;
                let state = &all_states[i];
                let mut moon_arr = [0f32; 5];
                for (k, s) in moon.iter().take(5).enumerate() {
                    moon_arr[k] = *s;
                }
                let (acts, _) = build_untried_actions(state, policy, &moon_arr, true, MOON_ORDER_VARIANTS_DEFAULT);
                let n_root = acts.len();
                let m_prime = m_for_400_sims.min(n_root);
                if m_prime < n_root {
                    eligible.push(i);
                }
            }
            offset += chunk.len();
        }
        println!("Zustaende mit echtem Schnitt (Screening): {}/{}", eligible.len(), all_states.len());
        assert!(
            !eligible.is_empty(),
            "keine Zustaende mit echtem Schnitt gefunden -- Stichproben-Aufbau defekt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        );

        // ── Schritt 2: VOLLE eligible Menge (siehe Entscheidung oben, statt
        // einer Zufalls-Teilmenge) -- `sample_all_idx` ist die GESAMTE
        // `eligible`-Menge, sortiert nach Original-Index. ──
        let mut sample_all_idx: Vec<usize> = eligible.clone();
        sample_all_idx.sort_unstable();

        let states: Vec<GameState> = sample_all_idx.iter().map(|&i| all_states[i].clone()).collect();
        let record_indices: Vec<usize> = sample_all_idx.iter().map(|&i| all_record_indices[i]).collect();
        let feats: Vec<Vec<f32>> = sample_all_idx.iter().map(|&i| all_feats[i].clone()).collect();
        println!(
            "Volle Real-Schnitt-Menge (keine Stichprobe mehr, siehe Entscheidung): {} Zustaende (erste 5 record_indices: {:?})",
            states.len(),
            &record_indices[..5.min(record_indices.len())]
        );

        // ── Schritt 3: die vier Arme, NUR fuer die Stichprobe. ──
        // Arm "tract"/"synchron" (Batch=1 je Zustand -- dieselbe Berechnung
        // dient als Seite A in ALLEN DREI Vergleichen, siehe Funktions-
        // Kommentar).
        let mut tract_policy: Vec<Vec<f32>> = Vec::with_capacity(states.len());
        let mut tract_moon: Vec<Vec<f32>> = Vec::with_capacity(states.len());
        for f in &feats {
            let (p, _v, m, _pt) = net.eval_batch(&[f.as_slice()]).expect("eval_batch(1)").remove(0);
            tract_policy.push(p);
            tract_moon.push(m);
        }

        // Arm "ORT-CUDA".
        let refs: Vec<&[f32]> = feats.iter().map(|v| v.as_slice()).collect();
        let ort_out = crate::net_ort::eval_batch_via_ort_cuda(&net, &refs)
            .expect("ORT-CUDA-Rundlauf (CUDA-Session muss aufbaubar sein)");

        // Arm "verschraenkt" (Sammel-Faden, N_THREADS gleichzeitige Aufrufer)
        // -- exakt dasselbe Muster wie
        // `interleaved_matches_synchronous_gumbel_root_selection`.
        std::env::set_var("MOSAIC_INTERLEAVE_ENABLED", "1");
        std::env::set_var("MOSAIC_INTERLEAVE_BATCH_MAX", crate::net::EVAL_BATCH_MAX_N.to_string());
        std::env::set_var("MOSAIC_INTERLEAVE_FILL_TIMEOUT_US", "200");
        crate::net_batcher::ensure_batcher_for(&net);
        let batcher = crate::net_batcher::lookup(&net).expect("Sammel-Faden sollte registriert sein");

        const N_THREADS: usize = 32;
        let idx_queue: Arc<Mutex<VecDeque<usize>>> = Arc::new(Mutex::new((0..states.len()).collect()));
        let inter_results: Arc<Mutex<Vec<Option<(Vec<f32>, Vec<f32>)>>>> =
            Arc::new(Mutex::new(vec![None; states.len()]));
        let feats_arc = Arc::new(feats.clone());
        let mut handles = Vec::new();
        for _ in 0..N_THREADS {
            let idx_queue = Arc::clone(&idx_queue);
            let inter_results = Arc::clone(&inter_results);
            let batcher = Arc::clone(&batcher);
            let feats_arc = Arc::clone(&feats_arc);
            handles.push(std::thread::spawn(move || loop {
                let idx = idx_queue.lock().unwrap().pop_front();
                let Some(idx) = idx else { break };
                let row = batcher.eval_rows(&[feats_arc[idx].as_slice()]).expect("eval_rows");
                let (p, _v, m, _pt, _opp, _own) = row.into_iter().next().unwrap();
                inter_results.lock().unwrap()[idx] = Some((p, m));
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        let inter_results = Arc::try_unwrap(inter_results).unwrap().into_inner().unwrap();
        println!(
            "Sammel-Faden: {} Batches, {} Zeilen, mittlerer Batch = {:.2}",
            batcher.stats.batches.load(std::sync::atomic::Ordering::Relaxed),
            batcher.stats.rows.load(std::sync::atomic::Ordering::Relaxed),
            batcher.stats.mean_batch()
        );

        // ── Schritt 4: je Zustand die Kandidatenlisten je Arm + m_prime,
        // dann je Vergleich die Haeufigkeitsdifferenz ueber die Stichprobe. ──
        struct DiffAgg {
            max: f64,
            sum: f64,
            n: usize,
        }
        impl DiffAgg {
            fn new() -> Self {
                DiffAgg { max: 0.0, sum: 0.0, n: 0 }
            }
            fn push(&mut self, d: f64) {
                if d > self.max {
                    self.max = d;
                }
                self.sum += d;
                self.n += 1;
            }
            fn mean(&self) -> f64 {
                if self.n == 0 {
                    f64::NAN
                } else {
                    self.sum / self.n as f64
                }
            }
        }

        /// Haeufigkeit je Aktion (in `canon`-Reihenfolge) ueber die Seeds in
        /// `seed_range` (relativ zu `base_seed`, absolute Seeds =
        /// `base_seed + s`).
        fn freqs_over_seeds(
            acts: &[(Action, f32)],
            m_prime: usize,
            canon: &[Action],
            base_seed: u64,
            seed_range: std::ops::Range<u64>,
        ) -> Vec<f64> {
            let k = seed_range.end - seed_range.start;
            let mut counts = vec![0u32; canon.len()];
            for s in seed_range {
                let mut rng = StdRng::seed_from_u64(base_seed + s);
                let set = gumbel_topm_set(acts, m_prime, &mut rng);
                for a in &set {
                    if let Some(pos) = canon.iter().position(|c| c == a) {
                        counts[pos] += 1;
                    }
                }
            }
            counts.into_iter().map(|c| c as f64 / k as f64).collect()
        }

        let mut agg_tract_vs_ort = DiffAgg::new();
        let mut agg_sync_vs_inter = DiffAgg::new();
        let mut agg_selfcontrol = DiffAgg::new();
        // Zusatz-Transparenz: ueber wie viele der Zustaende unterscheidet
        // sich die Kandidatenlisten-REIHENFOLGE (die eigentliche Ursache
        // laut §15) zwischen den Armen UEBERHAUPT, in DIESER Batch-
        // Zusammensetzung (455 Zustaende in EINEM ORT-Aufruf, ~30er-Batches
        // beim Sammel-Faden)? Beantwortet, ob das Aggregat unten
        // "Reihenfolge nie verschieden" widerspiegelt oder "Reihenfolge oft
        // verschieden, aber die Frequenz-Differenz trotzdem klein".
        let mut n_states_order_diff_ort = 0usize;
        let mut n_states_order_diff_inter = 0usize;

        for i in 0..states.len() {
            let state = &states[i];
            let record_index = record_indices[i];

            let mut moon_arr_tract = [0f32; 5];
            for (j, s) in tract_moon[i].iter().take(5).enumerate() {
                moon_arr_tract[j] = *s;
            }
            let (o_policy, _o_v, o_moon, _o_pt) = &ort_out[i];
            let mut moon_arr_ort = [0f32; 5];
            for (j, s) in o_moon.iter().take(5).enumerate() {
                moon_arr_ort[j] = *s;
            }
            let (inter_policy, inter_moon) = inter_results[i].clone().expect("jede Zeile beantwortet");
            let mut moon_arr_inter = [0f32; 5];
            for (j, s) in inter_moon.iter().take(5).enumerate() {
                moon_arr_inter[j] = *s;
            }

            let (acts_tract, _) = build_untried_actions(state, &tract_policy[i], &moon_arr_tract, true, MOON_ORDER_VARIANTS_DEFAULT);
            let (acts_ort, _) = build_untried_actions(state, o_policy, &moon_arr_ort, true, MOON_ORDER_VARIANTS_DEFAULT);
            let (acts_inter, _) = build_untried_actions(state, &inter_policy, &moon_arr_inter, true, MOON_ORDER_VARIANTS_DEFAULT);
            let n_root = acts_tract.len();
            assert_eq!(acts_ort.len(), n_root, "record #{record_index}: ORT-Kandidatenzahl weicht ab?!");
            assert_eq!(acts_inter.len(), n_root, "record #{record_index}: verschraenkte Kandidatenzahl weicht ab?!");
            let m_prime = m_for_400_sims.min(n_root);
            assert!(
                m_prime < n_root,
                "record #{record_index}: Screening sagte echten Schnitt zu, jetzt keiner mehr -- Bug"
            );

            let order_diff_ort: usize = (0..n_root).filter(|&k| acts_tract[k].0 != acts_ort[k].0).count();
            let order_diff_inter: usize = (0..n_root).filter(|&k| acts_tract[k].0 != acts_inter[k].0).count();
            if order_diff_ort > 0 {
                n_states_order_diff_ort += 1;
            }
            if order_diff_inter > 0 {
                n_states_order_diff_inter += 1;
            }
            if record_index == 320 {
                println!(
                    "record#320 (bekannt aus §14/§15): n_root={n_root} order_diff(tract,ort)={order_diff_ort} order_diff(tract,inter)={order_diff_inter} -- in DIESER Batch-Zusammensetzung"
                );
            }
            let canon: Vec<Action> = acts_tract.iter().map(|(a, _)| a.clone()).collect();
            let base_seed = 900_000_000u64 + record_index as u64 * 1_000_000u64;

            let f_tract_a = freqs_over_seeds(&acts_tract, m_prime, &canon, base_seed, 0..K_HALF as u64);
            let f_tract_b =
                freqs_over_seeds(&acts_tract, m_prime, &canon, base_seed, K_HALF as u64..2 * K_HALF as u64);
            let f_ort_b = freqs_over_seeds(&acts_ort, m_prime, &canon, base_seed, K_HALF as u64..2 * K_HALF as u64);
            let f_inter_b =
                freqs_over_seeds(&acts_inter, m_prime, &canon, base_seed, K_HALF as u64..2 * K_HALF as u64);

            for j in 0..canon.len() {
                agg_tract_vs_ort.push((f_tract_a[j] - f_ort_b[j]).abs());
                agg_sync_vs_inter.push((f_tract_a[j] - f_inter_b[j]).abs());
                agg_selfcontrol.push((f_tract_a[j] - f_tract_b[j]).abs());
            }

            // Zusatz-Transparenz (nicht im Auftrag verlangt, aber ohne sie
            // waere der einzige BEKANNTE Einzelfall aus §14/§15 im Aggregat
            // unsichtbar): den EINEN bekannten Vertauschungs-Zustand
            // `record_index=320` NAMENTLICH mit seinen eigenen Werten
            // ausweisen, statt ihn im Pool aus 50000+ Paaren verschwinden zu
            // lassen. KEINE Deutung -- nur die Zahlen fuer genau diese zwei
            // Aktionen.
            if record_index == 320 {
                println!("\n--- Zusatz (nicht aggregiert): bekannter Zustand record_index=320 einzeln ---");
                for j in 0..canon.len() {
                    let d_ort = (f_tract_a[j] - f_ort_b[j]).abs();
                    let d_inter = (f_tract_a[j] - f_inter_b[j]).abs();
                    let d_self = (f_tract_a[j] - f_tract_b[j]).abs();
                    if d_ort > 0.01 || d_inter > 0.01 || d_self > 0.01 {
                        println!(
                            "  {:?}: f_tract_a={:.4} f_tract_b={:.4} f_ort_b={:.4} f_inter_b={:.4}  |diff tract/ort|={:.4} |diff sync/inter|={:.4} |diff selfcontrol|={:.4}",
                            canon[j], f_tract_a[j], f_tract_b[j], f_ort_b[j], f_inter_b[j], d_ort, d_inter, d_self
                        );
                    }
                }
            }
        }

        println!(
            "\nKandidatenlisten-REIHENFOLGE unterschiedlich (tract vs. ORT): {n_states_order_diff_ort}/{} Zustaende",
            states.len()
        );
        println!(
            "Kandidatenlisten-REIHENFOLGE unterschiedlich (tract vs. verschraenkt): {n_states_order_diff_inter}/{} Zustaende",
            states.len()
        );
        println!(
            "\n=== VERTEILUNGSVERGLEICH (N={} Zustaende, K/2={K_HALF} Seeds je Seite) ===",
            states.len()
        );
        println!("{:<38} {:>10} {:>12} {:>8}", "Vergleich", "max|diff|", "mittel|diff|", "n Paare");
        println!(
            "{:<38} {:>10.4} {:>12.4} {:>8}",
            "tract vs. ORT-CUDA", agg_tract_vs_ort.max, agg_tract_vs_ort.mean(), agg_tract_vs_ort.n
        );
        println!(
            "{:<38} {:>10.4} {:>12.4} {:>8}",
            "synchron vs. verschraenkt (tract)", agg_sync_vs_inter.max, agg_sync_vs_inter.mean(), agg_sync_vs_inter.n
        );
        println!(
            "{:<38} {:>10.4} {:>12.4} {:>8}",
            "SELBSTKONTROLLE (tract vs. tract)", agg_selfcontrol.max, agg_selfcontrol.mean(), agg_selfcontrol.n
        );
        println!(
            "\ntract-vs-ORT max innerhalb Selbstkontrolle-max? {} ({:.4} vs. {:.4})",
            agg_tract_vs_ort.max <= agg_selfcontrol.max,
            agg_tract_vs_ort.max,
            agg_selfcontrol.max
        );
        println!(
            "synchron-vs-verschraenkt max innerhalb Selbstkontrolle-max? {} ({:.4} vs. {:.4})",
            agg_sync_vs_inter.max <= agg_selfcontrol.max,
            agg_sync_vs_inter.max,
            agg_selfcontrol.max
        );
        println!(
            "tract-vs-ORT Mittel innerhalb Selbstkontrolle-Mittel? {} ({:.4} vs. {:.4})",
            agg_tract_vs_ort.mean() <= agg_selfcontrol.mean(),
            agg_tract_vs_ort.mean(),
            agg_selfcontrol.mean()
        );
        println!(
            "synchron-vs-verschraenkt Mittel innerhalb Selbstkontrolle-Mittel? {} ({:.4} vs. {:.4})",
            agg_sync_vs_inter.mean() <= agg_selfcontrol.mean(),
            agg_sync_vs_inter.mean(),
            agg_selfcontrol.mean()
        );
    }

    // ── Weg V (Verschraenkung, `net_batcher.rs`), Nutzer-Auftrag 2026-08-12
    // "dann leg los" -- ABNAHME Punkte 2+3. Wiederverwendet die Helfer
    // `legal_logits_sorted`/`gumbel_topm_set` von oben statt sie neu zu bauen.

    /// ABNAHME Punkt 2: ENTSCHEIDUNGSGLEICHHEIT synchron<->verschraenkt, mit
    /// derselben Messkette wie `ort_cuda_matches_tract_gumbel_root_selection`
    /// (Argmax + Gumbel-Top-m auf denselben 1148 Zustaenden), aber "synchron"
    /// (EIN `Net::eval_batch(&[feats])`-Aufruf je Zustand, heutiges Verhalten)
    /// gegen "verschraenkt" (derselbe `eval_batch`-Vertrag, aber ueber den
    /// registrierten Sammel-Faden UND mit `N_THREADS` GLEICHZEITIGEN
    /// Aufrufern, die ihre Zeilen tatsaechlich miteinander mischen koennen).
    /// Gleiches Backend (tract) auf beiden Seiten -- der einzige Unterschied
    /// ist die Batch-KOMPOSITION, nicht die Inferenz-Maschinerie (KEIN
    /// Cross-Framework-Vorbehalt noetig, nur der schon existierende "tract
    /// ist ueber verschiedene Batch-Plaene nicht bitgleich"-Praezedenzfall,
    /// `net.rs:840`).
    ///
    /// Berichtet nebenbei den TATSAECHLICH erreichten mittleren Batch
    /// (`Batcher::stats`) -- ABNAHME Punkt 3s zweite Haelfte, hier OHNE
    /// synthetische Baumarbeit zwischen zwei Anfragen (`N_THREADS` Faeden
    /// senden so schnell wie moeglich hintereinander) -- das ist also der
    /// MECHANISCH ERREICHBARE Batch bei Sattelung, NICHT die realistische
    /// Zahl unter echter Baumarbeit (die liefert
    /// `interleaved_throughput_vs_synchronous` unten).
    ///
    /// `#[ignore]`: braucht das lokale ONNX UND die exportierte JSON-Datei.
    /// KEIN Python/Torch noetig (reiner tract-Vergleich).
    #[test]
    #[ignore]
    fn interleaved_matches_synchronous_gumbel_root_selection() {
        use crate::net::Net;
        use std::collections::VecDeque;
        use std::sync::{Arc, Mutex};

        let states_path = std::env::var("MOSAIC_FROZEN_STATES_JSON").unwrap_or_else(|_| panic!(
            "MOSAIC_FROZEN_STATES_JSON nicht gesetzt -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        ));
        let raw = std::fs::read_to_string(&states_path).unwrap_or_else(|e| panic!(
            "{states_path} nicht lesbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        ));
        let records: Vec<Value> = serde_json::from_str(&raw).expect("JSON-Array erwartet");
        assert!(!records.is_empty());

        let onnx_path = crate::net::test_champion_model_path();
        let net = Arc::new(Net::load_auto(onnx_path.to_str().unwrap()).unwrap_or_else(|e| panic!(
            "{onnx_path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        )));

        let mut states: Vec<GameState> = Vec::with_capacity(records.len());
        let mut record_indices: Vec<usize> = Vec::with_capacity(records.len());
        for entry in &records {
            let record_index = entry["record_index"].as_u64().unwrap() as usize;
            let mut rng = StdRng::seed_from_u64(record_index as u64);
            match crate::serialize::json_to_state(&entry["state"], &mut rng) {
                Ok(s) => {
                    states.push(s);
                    record_indices.push(record_index);
                }
                Err(e) => eprintln!("  ⚠️  record #{record_index}: json_to_state fehlgeschlagen ({e}) -- ausgelassen."),
            }
        }
        let feats: Vec<Vec<f32>> = states.iter().map(|s| crate::features::features_for_net(&net, s)).collect();

        // ── ARM 1: synchron (heutiges Verhalten, Batch=1 je Zustand) ──
        let mut sync_policy: Vec<Vec<f32>> = Vec::with_capacity(states.len());
        let mut sync_moon: Vec<Vec<f32>> = Vec::with_capacity(states.len());
        for f in &feats {
            let (p, _v, m, _pt) = net.eval_batch(&[f.as_slice()]).expect("eval_batch(1)").remove(0);
            sync_policy.push(p);
            sync_moon.push(m);
        }

        // ── ARM 2: verschraenkt (Sammel-Faden, N_THREADS gleichzeitige Aufrufer) ──
        std::env::set_var("MOSAIC_INTERLEAVE_ENABLED", "1");
        std::env::set_var("MOSAIC_INTERLEAVE_BATCH_MAX", crate::net::EVAL_BATCH_MAX_N.to_string());
        std::env::set_var("MOSAIC_INTERLEAVE_FILL_TIMEOUT_US", "200");
        crate::net_batcher::ensure_batcher_for(&net);
        let batcher = crate::net_batcher::lookup(&net).expect("Sammel-Faden sollte registriert sein");

        const N_THREADS: usize = 32;
        let idx_queue: Arc<Mutex<VecDeque<usize>>> = Arc::new(Mutex::new((0..states.len()).collect()));
        let inter_results: Arc<Mutex<Vec<Option<(Vec<f32>, Vec<f32>)>>>> =
            Arc::new(Mutex::new(vec![None; states.len()]));
        let feats_arc = Arc::new(feats);

        let mut handles = Vec::new();
        for _ in 0..N_THREADS {
            let idx_queue = Arc::clone(&idx_queue);
            let inter_results = Arc::clone(&inter_results);
            let batcher = Arc::clone(&batcher);
            let feats_arc = Arc::clone(&feats_arc);
            handles.push(std::thread::spawn(move || loop {
                let idx = idx_queue.lock().unwrap().pop_front();
                let Some(idx) = idx else { break };
                let row = batcher.eval_rows(&[feats_arc[idx].as_slice()]).expect("eval_rows");
                let (p, _v, m, _pt, _opp, _own) = row.into_iter().next().unwrap();
                inter_results.lock().unwrap()[idx] = Some((p, m));
            }));
        }
        for h in handles {
            h.join().unwrap();
        }
        let inter_results = Arc::try_unwrap(inter_results).unwrap().into_inner().unwrap();

        println!(
            "Sammel-Faden (Saettigung, keine Baumarbeit zwischen Anfragen): {} Batches, {} Zeilen, mittlerer Batch = {:.2}",
            batcher.stats.batches.load(std::sync::atomic::Ordering::Relaxed),
            batcher.stats.rows.load(std::sync::atomic::Ordering::Relaxed),
            batcher.stats.mean_batch()
        );

        // ── Vergleich: Argmax + Gumbel-Top-m, wie im Policy-Tor-Test ──
        let m_for_400_sims = gumbel_top_m_for_budget(400);
        let mut n_total = 0usize;
        let mut n_argmax_mismatch = 0usize;
        let mut n_topm_mismatch = 0usize;

        for i in 0..states.len() {
            let state = &states[i];
            let (inter_policy, inter_moon) = inter_results[i].clone().expect("jede Zeile sollte beantwortet sein");

            let sorted_sync = legal_logits_sorted(state, &sync_policy[i]);
            let sorted_inter = legal_logits_sorted(state, &inter_policy);
            assert_eq!(sorted_sync.len(), sorted_inter.len(), "record #{}: unterschiedliche Legal-ID-Menge?!", record_indices[i]);
            if sorted_sync.is_empty() {
                continue;
            }
            n_total += 1;
            if sorted_sync[0].0 != sorted_inter[0].0 {
                n_argmax_mismatch += 1;
            }

            let mut moon_arr_sync = [0f32; 5];
            for (j, s) in sync_moon[i].iter().take(5).enumerate() {
                moon_arr_sync[j] = *s;
            }
            let mut moon_arr_inter = [0f32; 5];
            for (j, s) in inter_moon.iter().take(5).enumerate() {
                moon_arr_inter[j] = *s;
            }
            let (acts_sync, _) = build_untried_actions(state, &sync_policy[i], &moon_arr_sync, true, MOON_ORDER_VARIANTS_DEFAULT);
            let (acts_inter, _) = build_untried_actions(state, &inter_policy, &moon_arr_inter, true, MOON_ORDER_VARIANTS_DEFAULT);
            assert_eq!(acts_sync.len(), acts_inter.len(), "record #{}: unterschiedliche Kandidatenzahl?!", record_indices[i]);
            let n_root = acts_sync.len();
            let m_prime = m_for_400_sims.min(n_root);

            let seed = 900_000_000u64 + record_indices[i] as u64;
            let mut rng_a = StdRng::seed_from_u64(seed);
            let mut rng_b = StdRng::seed_from_u64(seed);
            let set_sync = gumbel_topm_set(&acts_sync, m_prime, &mut rng_a);
            let set_inter = gumbel_topm_set(&acts_inter, m_prime, &mut rng_b);
            let matches = set_sync.len() == set_inter.len() && set_sync.iter().all(|a| set_inter.contains(a));
            if !matches {
                n_topm_mismatch += 1;
            }
        }

        println!("\n=== Entscheidungsgleichheit synchron<->verschraenkt (Weg V) ===");
        println!("Stellungen verarbeitet: {n_total}");
        println!(
            "Argmax-Abweichung:      {n_argmax_mismatch}/{n_total} ({:.4}%)",
            n_argmax_mismatch as f64 / n_total as f64 * 100.0
        );
        println!(
            "Top-{m_for_400_sims}-Mengen-Abweichung: {n_topm_mismatch}/{n_total} ({:.4}%)",
            n_topm_mismatch as f64 / n_total as f64 * 100.0
        );
    }

    /// Realistische "Baumarbeit" zwischen zwei Blattanfragen EINES Fadens --
    /// HERGELEITET (NICHT frisch gemessen fuer dieses Modell/diese Maschine),
    /// aus `evaluations/selfplay_time_profile.json`: Netz-Anteil 61,96% der
    /// Gesamtzeit (4845457676500ns) ueber 1.314.962 Netz-Aufrufe ->
    /// `(1-0.6196)*4845457676500/1314962 ≈ 1.401.723ns ≈ 1,40ms` "Rest" je
    /// Netz-Aufruf (Tiling+Bootstrap+R5+Rest-Kategorien zusammen). Diese
    /// Herleitung selbst ist in dieser Sitzung NICHT nachgemessen worden
    /// (andere Maschine/anderes Modell als hier) -- als Naeherung markiert.
    const SYNTHETIC_TREE_WORK: std::time::Duration = std::time::Duration::from_micros(1402);

    /// Busy-Spin (bewusst KEIN `thread::sleep`) fuer ungefaehr `dur`: reale
    /// Baumarbeit (Tiling-Solver, Board-Updates) ist CPU-gebunden und
    /// konkurriert dadurch mit ANDEREN Faeden um Kerne -- ein `sleep` wuerde
    /// den Kern freigeben und damit die Kernkonkurrenz-Dynamik verfaelschen,
    /// die genau hier nachgebildet werden soll. Kalibrierung ist grob
    /// (Wall-Clock-Polling), fuer den Zweck (Duty-Verhaeltnis nachbilden,
    /// nicht Zyklen zaehlen) ausreichend.
    fn busy_spin(dur: std::time::Duration) {
        let t0 = std::time::Instant::now();
        let mut x: u64 = 0xDEAD_BEEF;
        while t0.elapsed() < dur {
            x = x.wrapping_add(1).wrapping_mul(2654435761);
        }
        std::hint::black_box(x);
    }

    /// ABNAHME Punkt 3: Evals/s verschraenkt gegen synchron, bei einer
    /// realistischen Fadenzahl -- UND der tatsaechlich erreichte mittlere
    /// Batch UNTER ECHTER (synthetischer, aber kalibrierter) Baumarbeit
    /// zwischen den Anfragen (`SYNTHETIC_TREE_WORK`) -- das ist die Zahl, die
    /// `interleave_concurrency_probe.rs` offenlassen musste (dortige Faeden
    /// taten zwischen zwei Anfragen NICHTS, Bestfall fuer die Fuellung).
    ///
    /// ZWEI Arme, gleiche Zustaende/Merkmale, gleiche Fadenzahl (der fruehere
    /// Arm 3, verschraenkt + Torch/CUDA-IPC, ist mit Weg A am 2026-08-15
    /// entfernt worden -- gemessen verworfen, PREREG §9):
    /// 1. **Synchron** (heutiges Verhalten): `Net::eval_batch(&[feats])`
    ///    direkt, kein Sammel-Faden.
    /// 2. **Verschraenkt, tract**: derselbe Aufruf ueber den Sammel-Faden --
    ///    isoliert die Wirkung der Buendel-MECHANIK allein.
    ///
    /// `#[ignore]`: braucht das lokale ONNX-Modell.
    #[test]
    #[ignore]
    fn interleaved_throughput_vs_synchronous() {
        use crate::net::Net;
        use std::sync::Arc;
        use std::time::Instant;

        let onnx_path = crate::net::test_champion_model_path();
        let net = Arc::new(Net::load_auto(onnx_path.to_str().unwrap()).unwrap_or_else(|e| panic!(
            "{onnx_path:?} nicht ladbar ({e}) -- Test-Voraussetzung fehlt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        )));

        // Ein paar echte Drafting-Zustaende (kein frozen-Set noetig hier --
        // reiner Durchsatz-/Batch-Test, keine Entscheidungs-Analyse).
        let mut rng = StdRng::seed_from_u64(20260812);
        let mut pool: Vec<Vec<f32>> = Vec::new();
        for tag in 0..64u64 {
            if let Some(s) = random_drafting_state(tag, 5 + (tag % 7) as u32, &mut rng) {
                pool.push(crate::features::features_for_net(&net, &s));
            }
        }
        assert!(
            !pool.is_empty(),
            "keine Drafting-Zustaende erzeugbar -- Test-Aufbau defekt, der Test darf nicht leer-gruen bestehen (Nutzer-Regel: nie leer gruen)."
        );
        let pool = Arc::new(pool);

        const N_THREADS: usize = 11; // heutige Selfplay-Konvention (siehe Bericht).
        const ITERS_PER_THREAD: usize = 60;

        // ── Arm 1: synchron ──
        let t0 = Instant::now();
        let handles: Vec<_> = (0..N_THREADS)
            .map(|tid| {
                let net = Arc::clone(&net);
                let pool = Arc::clone(&pool);
                std::thread::spawn(move || {
                    for it in 0..ITERS_PER_THREAD {
                        let f = &pool[(tid * 7 + it) % pool.len()];
                        let _ = net.eval_batch(&[f.as_slice()]).expect("eval_batch(1)");
                        busy_spin(SYNTHETIC_TREE_WORK);
                    }
                })
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
        let sync_elapsed = t0.elapsed();
        let total_evals = (N_THREADS * ITERS_PER_THREAD) as f64;
        let sync_rate = total_evals / sync_elapsed.as_secs_f64();

        // ── Arm 2: verschraenkt, tract ──
        std::env::set_var("MOSAIC_INTERLEAVE_ENABLED", "1");
        std::env::set_var("MOSAIC_INTERLEAVE_BATCH_MAX", crate::net::EVAL_BATCH_MAX_N.to_string());
        std::env::set_var("MOSAIC_INTERLEAVE_FILL_TIMEOUT_US", "200");
        crate::net_batcher::ensure_batcher_for(&net);
        let batcher = crate::net_batcher::lookup(&net).expect("Sammel-Faden sollte registriert sein");
        let batches_before = batcher.stats.batches.load(std::sync::atomic::Ordering::Relaxed);
        let rows_before = batcher.stats.rows.load(std::sync::atomic::Ordering::Relaxed);

        let t1 = Instant::now();
        let handles: Vec<_> = (0..N_THREADS)
            .map(|tid| {
                let batcher = Arc::clone(&batcher);
                let pool = Arc::clone(&pool);
                std::thread::spawn(move || {
                    for it in 0..ITERS_PER_THREAD {
                        let f = &pool[(tid * 7 + it) % pool.len()];
                        let _ = batcher.eval_rows(&[f.as_slice()]).expect("eval_rows");
                        busy_spin(SYNTHETIC_TREE_WORK);
                    }
                })
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
        let inter_tract_elapsed = t1.elapsed();
        let inter_tract_rate = total_evals / inter_tract_elapsed.as_secs_f64();
        let batches_delta = batcher.stats.batches.load(std::sync::atomic::Ordering::Relaxed) - batches_before;
        let rows_delta = batcher.stats.rows.load(std::sync::atomic::Ordering::Relaxed) - rows_before;
        let mean_batch_tract = if batches_delta > 0 { rows_delta as f64 / batches_delta as f64 } else { 0.0 };

        println!("\n=== Durchsatz verschraenkt<->synchron (Weg V), N={N_THREADS} Faeden, {ITERS_PER_THREAD} Iters/Faden ===");
        println!("Synchron            : {sync_rate:.1} Evals/s ({sync_elapsed:?})");
        println!(
            "Verschraenkt (tract) : {inter_tract_rate:.1} Evals/s ({inter_tract_elapsed:?}), mittlerer Batch = {mean_batch_tract:.2} ({batches_delta} Batches, {rows_delta} Zeilen)"
        );
    }

    // ═══════════════════════════════════════════════════════════════════
    // Ownership-Verbraucher Teil 1 (`evaluations/PREREG_ownership_consumer.md`
    // §2/§6) -- Tor B (Bestandsschutz) und der Formel-Beleg.
    // ═══════════════════════════════════════════════════════════════════

    /// Synthetische Ownership-LOGITS: `-20` ueberall (sigmoid ~ 2e-9),
    /// `+20` (sigmoid ~ 1) auf den Feldern von Spalte `spalte` in der
    /// EGO-Haelfte `[0:36]`. `-20` als Grundwert statt 0: bei p=0,5 wuerde
    /// jede der uebrigen fuenf Spalten ueber `0,5^6 * 7` einen Untergrund von
    /// zusammen ~0,55 Punkten erzeugen und den Formel-Beleg verwaessern.
    fn synth_ownership_column(breite: usize, spalte: usize) -> Vec<f32> {
        let mut v = vec![-20.0f32; breite];
        for r in 0..6 {
            v[crate::scoring::ownership_index_for_grid(r, spalte)] = 20.0;
        }
        v
    }

    /// TOR B, Teil 1: bei ungesetztem `MOSAIC_OWNERSHIP_W` (Default 0,0) ist
    /// der Verbraucher tot -- `apply_ownership_shaping` gibt den Blattwert
    /// BIT-GENAU unveraendert zurueck, egal was der Kopf sagt und egal, ob er
    /// 72 oder 140 breit ist. Muster von
    /// `merged_shaping_is_exact_identity_by_default`.
    #[test]
    fn ownership_shaping_is_exact_identity_by_default() {
        assert_eq!(
            ownership_weight(),
            0.0,
            "Test-Voraussetzung: MOSAIC_OWNERSHIP_W darf hier nicht gesetzt sein"
        );
        let mut rng = StdRng::seed_from_u64(20260816);
        let mut checked = 0;
        for gi in 0..8u64 {
            let Some(state) = random_drafting_state(gi, 16, &mut rng) else { continue };
            for breite in [0usize, 71, 72, 140] {
                let own = if breite == 0 { Vec::new() } else { synth_ownership_column(breite, 2) };
                for v in [[0.5f64, 0.5f64], [0.9, 0.2], [0.0, 1.0], [1.0, 0.0]] {
                    assert_eq!(
                        apply_ownership_shaping(v, &state, &own),
                        v,
                        "Spiel {gi}, Kopfbreite {breite}: w_own=0 muss exakte Identitaet sein"
                    );
                }
            }
            checked += 1;
        }
        assert!(checked >= 4, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
    }

    /// TOR B, Teil 2 (Paritaetsprobe): `net_leaf_eval` liefert bei Default
    /// denselben Wert wie der Pfad OHNE den neuen `apply_ownership_shaping`-
    /// Aufruf -- bit-genau, gegen einen von Hand nachgebauten Alt-Pfad.
    /// Gleiches Muster wie
    /// `net_leaf_eval_matches_pre_unlock_shaping_path_when_weight_is_zero`.
    #[test]
    fn net_leaf_eval_matches_pre_ownership_shaping_path_when_weight_is_zero() {
        assert_eq!(ownership_weight(), 0.0, "Test-Voraussetzung: MOSAIC_OWNERSHIP_W ungesetzt");
        let net = load_test_net();
        assert!(net.has_own_head(), "Test-Voraussetzung: der Champion traegt einen ownership-Output");

        let mut rng = StdRng::seed_from_u64(20260817);
        let mut checked = 0;
        for gi in 0..10u64 {
            let Some(state) = random_drafting_state(gi, 14, &mut rng) else { continue };
            let actual = net_leaf_eval(&net, &state);

            let feats = crate::features::features_for_net(&net, &state);
            let mut flipped = state.clone();
            flipped.current_player = 1 - state.current_player;
            let other_feats = crate::features::features_for_net(&net, &flipped);
            let (
                (_l, value, _m, points, opp_points, own),
                (_ol, o_value, _om, o_points, o_opp_points, _o_own),
            ) = net.eval_pair_ex(&feats, &other_feats).expect("eval_pair_ex (Alt-Pfad)");
            // Der Kopf IST da und wird auch gelesen -- der Test darf nicht
            // deshalb gruen sein, weil gar nichts durchkommt.
            assert_eq!(
                own.len(),
                2 * crate::scoring::OWNERSHIP_FIELDS,
                "Spiel {gi}: ownership kommt nicht (in erwarteter Breite) durch die Inferenzkette"
            );
            let mover_val = blended_leaf_win_prob(&value, &points, &opp_points);
            let other_val = blended_leaf_win_prob(&o_value, &o_points, &o_opp_points);
            let raw = if state.current_player == 0 { [mover_val, other_val] } else { [other_val, mover_val] };
            let expected = apply_scoring_shaping(apply_value_shrink(raw, state.round_number), &state);

            assert_eq!(actual, expected, "Spiel {gi}: net_leaf_eval weicht bei w_own=0 vom Alt-Pfad ab");
            checked += 1;
        }
        assert!(checked >= 6, "zu wenige auswertbare Stichproben ({checked}) -- Testaufbau pruefen");
    }

    /// Robuste Kopf-Erkennung (Auftragspunkt 2): ein FEHLENDER oder zu
    /// SCHMALER Kopf darf bei `w_own > 0` nicht panisch werden, sondern
    /// verhaelt sich wie Gewicht 0 -- der 72er-Kopf des amtierenden Champions
    /// UND der 140er der Sweep-Checkpoints muessen dagegen BEIDE steuern
    /// koennen (identisch, weil nur die ersten 72 Werte gelesen werden).
    #[test]
    fn ownership_shaping_tolerates_missing_and_too_narrow_head() {
        let mut rng = StdRng::seed_from_u64(20260818);
        let Some(mut state) = random_drafting_state(3, 16, &mut rng) else {
            panic!("Testaufbau: random_drafting_state lieferte keinen Zustand");
        };
        state.scoring_tile_ids = vec![1];
        let v = [0.5f64, 0.5f64];
        let gew = [1.0f64; 8];
        let scale = [WERTUNG_SHAPING_SCALE; 8];

        for zu_schmal in [Vec::new(), vec![0.0f32; 35], vec![0.0f32; 71]] {
            assert_eq!(
                apply_ownership_shaping_full(v, &state, &zu_schmal, 0.5, &gew, false, &scale),
                v,
                "Kopfbreite {} muss sich wie w_own=0 verhalten (kein Panic, kein Teil-Shift)",
                zu_schmal.len()
            );
        }

        let out72 = apply_ownership_shaping_full(v, &state, &synth_ownership_column(72, 2), 0.5, &gew, false, &scale);
        let out140 = apply_ownership_shaping_full(v, &state, &synth_ownership_column(140, 2), 0.5, &gew, false, &scale);
        assert_ne!(out72, v, "ein brauchbarer 72er-Kopf muss den Blattwert bewegen");
        assert_eq!(out72, out140, "72er- und 140er-Kopf muessen denselben Shift liefern (nur [0:72] wird gelesen)");
    }

    /// FORMEL-BELEG (Auftrag: "sonst ist die Formel nur behauptet"): mit
    /// einem KUENSTLICHEN Ownership-Vektor -- eine Spalte sicher, alles
    /// andere sicher leer -- und nur Kriterium 1 gezogen muss der Shift exakt
    /// `w_own * gew_1 * tanh(7 / 50)` sein, und er darf NUR bei dem Spieler
    /// landen, dem die Ego-Haelfte `[0:36]` gehoert.
    #[test]
    fn ownership_shaping_returns_exactly_the_prereg_formula_and_the_right_half() {
        let mut rng = StdRng::seed_from_u64(20260819);
        let Some(mut state) = random_drafting_state(5, 16, &mut rng) else {
            panic!("Testaufbau: random_drafting_state lieferte keinen Zustand");
        };
        // Nur die Vertikale gezogen -- sonst rechnete der Untergrund anderer
        // Kriterien mit und der Beleg waere nicht mehr exakt.
        state.scoring_tile_ids = vec![1];

        let w_own = 0.4f64;
        let gew = [1.0f64; 8];
        let scale = [WERTUNG_SHAPING_SCALE; 8];
        let own = synth_ownership_column(72, 2);
        let v = [0.5f64, 0.5f64];
        let out = apply_ownership_shaping_full(v, &state, &own, w_own, &gew, false, &scale);

        let erwartet_shift = w_own * (7.0f64 / WERTUNG_SHAPING_SCALE).tanh();
        let ego = state.current_player;
        let gegner = 1 - ego;
        assert!(
            (out[ego] - (v[ego] + erwartet_shift)).abs() < 1e-6,
            "Ego-Shift weicht von w_own*tanh(7/50)={erwartet_shift} ab: out={out:?}"
        );
        // Die Gegner-Haelfte `[36:72]` steht auf -20 (sicher leer) -> E_1 = 0
        // -> tanh(0) = 0 -> kein Shift.
        assert!(
            (out[gegner] - v[gegner]).abs() < 1e-9,
            "Gegner-Haelfte war leer, darf keinen Shift bekommen: out={out:?}"
        );

        // Gegenprobe der Perspektive: dieselbe Spalte in die GEGNER-Haelfte
        // gelegt muss den Shift auf den anderen Spieler drehen.
        let mut own_gegner = vec![-20.0f32; 72];
        for r in 0..6 {
            own_gegner[crate::scoring::OWNERSHIP_FIELDS + crate::scoring::ownership_index_for_grid(r, 2)] = 20.0;
        }
        let out2 = apply_ownership_shaping_full(v, &state, &own_gegner, w_own, &gew, false, &scale);
        assert!(
            (out2[gegner] - (v[gegner] + erwartet_shift)).abs() < 1e-6,
            "Gegner-Shift weicht ab: out2={out2:?}"
        );
        assert!((out2[ego] - v[ego]).abs() < 1e-9, "Ego darf jetzt keinen Shift bekommen: out2={out2:?}");

        // Kriteriengewicht 0 schaltet das Kriterium vollstaendig ab.
        let mut gew_aus = [1.0f64; 8];
        gew_aus[1] = 0.0;
        assert_eq!(
            apply_ownership_shaping_full(v, &state, &own, w_own, &gew_aus, false, &scale),
            v,
            "gew_1=0 muss Kriterium 1 vollstaendig abschalten"
        );
    }

    /// Die beiden neuen Knoepfe stehen bei ungesetzter Umgebung auf ihren
    /// dokumentierten Defaults -- `w_own=0` (aus) und `gew` alle 1,0 (der
    /// Hauptschalter ist `w_own`, nicht die Kriteriengewichte).
    #[test]
    fn ownership_knobs_default_to_off_weight_and_unit_criteria() {
        assert_eq!(ownership_weight(), 0.0);
        assert_eq!(ownership_weights(), [1.0; 8]);
    }

    // ── Baustein 2: MOSAIC_OWNERSHIP_SCALE (PREREG_reachability_target.md par.6) ──

    /// (a) Default: `ownership_scale()` liefert je Kriterium die alte feste
    /// Konstante `WERTUNG_SHAPING_SCALE` (50.0) -- byte-identisches
    /// Bestandsverhalten, ungesetzte Env-Var.
    #[test]
    fn ownership_scale_defaults_to_scoring_shaping_scale_per_criterion() {
        assert_eq!(ownership_scale(), [WERTUNG_SHAPING_SCALE; 8]);
    }

    /// (a) Formel-Beleg mit dem Default-Nenner reproduziert exakt dieselbe
    /// alte Formel `tanh(E/50)` wie vor Baustein 2 (alte Konstante hier
    /// explizit nachgebaut, nicht aus `ownership_scale()` gelesen -- sonst
    /// waere der Test gegen sich selbst blind fuer eine falsche Aenderung an
    /// der Konstante).
    #[test]
    fn ownership_shaping_full_with_default_denominator_reproduces_old_formula_bit_exactly() {
        const ALTE_KONSTANTE: f64 = 50.0;
        let mut rng = StdRng::seed_from_u64(20260819100);
        let Some(mut state) = random_drafting_state(7, 16, &mut rng) else {
            panic!("Testaufbau: random_drafting_state lieferte keinen Zustand");
        };
        state.scoring_tile_ids = vec![1];
        let w_own = 0.4f64;
        let gew = [1.0f64; 8];
        let own = synth_ownership_column(72, 2);
        let v = [0.5f64, 0.5f64];

        let scale_default = [ALTE_KONSTANTE; 8];
        let out = apply_ownership_shaping_full(v, &state, &own, w_own, &gew, false, &scale_default);
        // Die alte Formel wird ueber DIESELBE Pipeline nachgebaut (sigmoid ->
        // expected_plate_points -> tanh(e/50) mit der expliziten alten
        // Konstante, NICHT ueber ownership_scale()). Ein analytisches E=7,0
        // taugt hier nicht als Erwartung: der synthetische Kopf liefert
        // sigmoid(+-20) = 1 - 2e-9 je Zelle, das Sechser-Produkt drueckt E um
        // ~9e-8 unter 7,0 -- der erste Wurf dieses Tests scheiterte daran mit
        // einer Abweichung von 3e-9 bei Toleranz 1e-12.
        let ego = state.current_player;
        let mut p_own = [0.0f64; crate::scoring::OWNERSHIP_FIELDS];
        for (f, slot) in p_own.iter_mut().enumerate() {
            // Ego-Haelfte liegt bei [0:36], und `ego == current_player`.
            *slot = sigmoid(own[f] as f64);
        }
        let e = crate::scoring::expected_plate_points(&state.players[ego], &p_own, &state.scoring_tile_ids);
        let erwartet_shift: f64 =
            w_own * (0..8).map(|k| gew[k] * (e[k] / ALTE_KONSTANTE).tanh()).sum::<f64>();
        assert!(
            (out[ego] - (v[ego] + erwartet_shift)).abs() < 1e-15,
            "Default-Nenner muss bitgleich die alte Formel tanh(E/50) reproduzieren: out={out:?}, erwartet={}",
            v[ego] + erwartet_shift
        );
    }

    /// (b) Ein gesetzter (nicht-uniformer) Nenner je Kriterium AENDERT das
    /// Ergebnis gegenueber dem flachen Default -- direkt an der reinen
    /// Funktion geprueft (kein Env-Var/OnceLock-Umweg, siehe Testkommentar
    /// oben bei `apply_scoring_shaping_full`).
    #[test]
    fn ownership_scale_je_kriterium_aendert_den_shift_gegenueber_flachem_default() {
        let mut rng = StdRng::seed_from_u64(20260819101);
        let Some(mut state) = random_drafting_state(9, 16, &mut rng) else {
            panic!("Testaufbau: random_drafting_state lieferte keinen Zustand");
        };
        state.scoring_tile_ids = vec![1];
        let w_own = 0.4f64;
        let gew = [1.0f64; 8];
        let own = synth_ownership_column(72, 2);
        let v = [0.5f64, 0.5f64];

        let scale_flat = [WERTUNG_SHAPING_SCALE; 8];
        let mut scale_k1_eng = [WERTUNG_SHAPING_SCALE; 8];
        scale_k1_eng[1] = 1.0; // par.6: gemessener Nenner fuer k1 ~1 statt 50

        let out_flat = apply_ownership_shaping_full(v, &state, &own, w_own, &gew, false, &scale_flat);
        let out_eng = apply_ownership_shaping_full(v, &state, &own, w_own, &gew, false, &scale_k1_eng);
        assert_ne!(
            out_flat, out_eng,
            "ein engerer Nenner fuer Kriterium 1 muss den Shift gegenueber dem flachen Default veraendern"
        );
    }


    // ═══════════════════════════════════════════════════════════════════════
    // Klasse S: Seiten-Blend, Zweitakkumulator, own_q_gap, Review #11
    // (PREREG_asymmetric_selfplay.md par.3/par.3a, Bauplan 6.2, Tests 8.2)
    // ═══════════════════════════════════════════════════════════════════════

    fn champion_net_for_aggr() -> Net {
        let path = crate::net::test_champion_model_path();
        Net::load_auto(path.to_str().unwrap())
            .unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e}) -- nie leer gruen (Nutzer-Regel)"))
    }

    fn aggr_cfg(base: SearchConfig, player: usize, w: f64, lambda: f64) -> SearchConfig {
        SearchConfig { aggr_w: Some(w), aggr_lambda: Some(lambda), aggr_player: Some(player), ..base }
    }

    /// Reine Formel: w = 0 -> wr; fehlender Kopf -> wr; sonst Blend wie
    /// `blended_leaf_win_prob_with` mit den Koepfen des Stoerers.
    #[test]
    fn aggressor_blend_matches_hand_calculation() {
        assert_eq!(aggressor_blend(0.6, Some(0.4), Some(0.2), 0.0, 2.0), 0.6);
        assert_eq!(aggressor_blend(0.6, None, Some(0.2), 0.1, 2.0), 0.6);
        assert_eq!(aggressor_blend(0.6, Some(0.4), None, 0.1, 2.0), 0.6);
        // u = (clamp(0.4 - 1.0*0.2, -1, 1) + 1) / 2 = 0.6; 0.9*0.6 + 0.1*0.6 = 0.6.
        let v = aggressor_blend(0.6, Some(0.4), Some(0.2), 0.1, 1.0);
        assert!((v - 0.6).abs() < 1e-12, "{v}");
        // u = (clamp(0.4 - 2*0.5) + 1)/2 = 0.2; 0.5*0.8 + 0.5*0.2 = 0.5.
        let v = aggressor_blend(0.8, Some(0.4), Some(0.5), 0.5, 2.0);
        assert!((v - 0.5).abs() < 1e-12, "{v}");
        // Dieselbe Zahl wie der Bestandsblend, wenn der Stoerer am Blatt zieht.
        let b = blended_leaf_win_prob_with(&[0.6], &[0.4], &[0.5], 0.5, 2.0, 0.0, 1.0);
        let a = aggressor_blend(value_to_win_prob(&[0.6]), Some(f64::from(0.4f32)), Some(f64::from(0.5f32)), 0.5, 2.0);
        assert!((a - b).abs() < 1e-12, "{a} gegen {b}");
    }

    /// Test 8.2 Nr. 1 (Teil Suche): alle drei Felder `None` ist der Bestand
    /// (`LeafBlend::ProcessWide`, `effective_blend_w` = prozessweit,
    /// `without_aggr` eine Identitaet), und ein Seiten-Blend mit w = 0 baut
    /// zahlengleich denselben Baum wie der Bestand (gleiche Besuche, gleiche
    /// Werte, gleiche Policy).
    #[test]
    fn aggr_none_is_byte_identical() {
        // Liest den prozessweiten Blend (Bestandsseite): gegen die
        // `set_aggression_params`-Tests serialisieren.
        let _guard = AGGRESSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let off = search_config_off();
        assert_eq!(off.leaf_blend(), LeafBlend::ProcessWide);
        assert_eq!(off.effective_blend_w(), points_utility_w());
        assert_eq!(off.without_aggr(), off);
        assert_eq!(SearchConfig::from_env().leaf_blend(), LeafBlend::ProcessWide);
        let net = champion_net_for_aggr();
        let mut rng = StdRng::seed_from_u64(20261003);
        let mut checked = 0usize;
        for gi in 0..6u64 {
            let Some(state) = random_drafting_state(gi, 10, &mut rng) else { continue };
            for single_pass in [false, true] {
                let base = SearchConfig { single_pass_other_val: single_pass, ..search_config_off() };
                let zero = aggr_cfg(base, state.current_player, 0.0, 2.0);
                let mut r1 = StdRng::seed_from_u64(7 + gi);
                let a = build_gumbel_tree_inner(&net, None, &state, 32, false, &mut r1, None, true, &base);
                let mut r2 = StdRng::seed_from_u64(7 + gi);
                let b = build_gumbel_tree_inner(&net, None, &state, 32, false, &mut r2, None, true, &zero);
                assert_eq!(a.len(), b.len(), "Spiel {gi}: Baumgroesse");
                for (x, y) in a.iter().zip(b.iter()) {
                    assert_eq!(x.visits, y.visits);
                    assert_eq!(x.value.to_bits(), y.value.to_bits(), "Spiel {gi}: value");
                    assert_eq!(x.leaf_value, y.leaf_value);
                    assert_eq!(x.action, y.action);
                }
                assert_eq!(root_completed_q_policy(&a), root_completed_q_policy(&b));
            }
            checked += 1;
        }
        assert!(checked >= 3, "zu wenige Stichproben ({checked})");
    }

    /// Test 8.2 Nr. 2 (FS1): nur die Perspektive des Stoerers wird gemischt --
    /// mit dem Stoerer am Blatt UND mit G am Blatt, mit und ohne geflippten
    /// Pass. Die G-Komponente ist exakt der unvermischte Wert.
    #[test]
    fn aggr_blend_applies_to_aggressor_perspective_only() {
        // Liest den prozessweiten Blend (Bestandsseite): gegen die
        // `set_aggression_params`-Tests serialisieren.
        let _guard = AGGRESSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let net = champion_net_for_aggr();
        assert!(net.has_opp_head(), "Champion ohne opp_points-Kopf -- Testvoraussetzung");
        let mut rng = StdRng::seed_from_u64(31337);
        let (mut differs, mut checked) = (0usize, 0usize);
        for gi in 0..8u64 {
            let Some(state) = random_drafting_state(gi, 8, &mut rng) else { continue };
            for single_pass in [false, true] {
                let base = SearchConfig { single_pass_other_val: single_pass, ..search_config_off() };
                for aggressor in [state.current_player, 1 - state.current_player] {
                    let cfg = aggr_cfg(base, aggressor, 0.5, 2.0);
                    let mut r = StdRng::seed_from_u64(gi);
                    let node = make_node(&net, None, state.clone(), None, None, None, 0.0, 1 - state.current_player, &mut r, &cfg);
                    let g = 1 - aggressor;
                    assert_eq!(
                        node.leaf_value[g].to_bits(),
                        node.own_leaf_value[g].to_bits(),
                        "Spiel {gi}: G-Perspektive muss unvermischt bleiben"
                    );
                    // Der unvermischte Wert ist der Bestandswert (w = 0 prozessweit).
                    let mut r0 = StdRng::seed_from_u64(gi);
                    let plain = make_node(&net, None, state.clone(), None, None, None, 0.0, 1 - state.current_player, &mut r0, &base);
                    assert_eq!(node.own_leaf_value, plain.leaf_value, "Spiel {gi}: own == Bestand");
                    if node.leaf_value[aggressor] != node.own_leaf_value[aggressor] {
                        differs += 1;
                    }
                    checked += 1;
                }
            }
        }
        assert!(checked >= 12, "zu wenige Stichproben ({checked})");
        assert!(differs * 2 >= checked, "der Blend muss die Stoerer-Perspektive meist verschieben: {differs}/{checked}");
    }

    /// Test 8.2 Nr. 3: ohne Seiten-Blend ist der Zweitakkumulator an JEDEM
    /// Knoten bitgleich zu `value`; mit Blend weicht er an der Wurzel ab.
    #[test]
    fn own_accumulator_equals_value_when_blend_off() {
        let net = champion_net_for_aggr();
        let mut rng = StdRng::seed_from_u64(4242);
        let mut found_diff = false;
        let mut checked = 0usize;
        for gi in 0..6u64 {
            let Some(state) = random_drafting_state(gi, 6, &mut rng) else { continue };
            let base = search_config_off();
            let mut r = StdRng::seed_from_u64(gi);
            let nodes = build_gumbel_tree_inner(&net, None, &state, 48, false, &mut r, None, true, &base);
            for n in &nodes {
                assert_eq!(n.own_value_sum.to_bits(), n.value.to_bits(), "Spiel {gi}: Bestand own != value");
            }
            assert!(nodes[0].halving_min_visits > 0, "Spiel {gi}: N_min an der Wurzel gesetzt");
            let on = aggr_cfg(base, state.current_player, 0.5, 2.0);
            let mut r = StdRng::seed_from_u64(gi);
            let nodes = build_gumbel_tree_inner(&net, None, &state, 48, false, &mut r, None, true, &on);
            if nodes[0].children.iter().any(|&c| nodes[c].own_value_sum != nodes[c].value) {
                found_diff = true;
            }
            checked += 1;
        }
        assert!(checked >= 3);
        assert!(found_diff, "mit Blend muss der Zweitakkumulator irgendwo vom gemischten Wert abweichen");
    }

    /// FS3: N_min ist die kleinste Besuchszahl der Ueberlebenden der letzten
    /// Halving-Stufe; diese Kinder tragen die meisten Besuche, kein anderes
    /// Kind liegt darueber. `own_q_gap` des besten Finalisten ist 0, der
    /// Abstand ist nie negativ fuer einen Finalisten, und ein unbesuchter oder
    /// fremder Zug gibt `None`.
    #[test]
    fn own_q_gap_uses_halving_survivors_only() {
        let a = |i: usize| Action::BonusChip(crate::moves::TakeBonusChipMove { factory_id: i });
        let stats = RootOwnStats {
            children: vec![(a(0), 27, 0.40, None), (a(1), 26, 0.55, None), (a(2), 11, 0.90, None), (a(3), 0, 0.0, None)],
            n_min: 26,
        };
        assert_eq!(stats.own_q_gap(&a(1)), Some(0.0));
        assert!((stats.own_q_gap(&a(0)).unwrap() - 0.15).abs() < 1e-12, "Kind 2 (11 Besuche) zaehlt nicht");
        // Unter der Schwelle gewaehlt: Abstand zum besten Finalisten, hier negativ.
        assert!((stats.own_q_gap(&a(2)).unwrap() + 0.35).abs() < 1e-12);
        assert_eq!(stats.own_q_gap(&a(3)), None, "unbesucht: kein Eigenwert");
        assert_eq!(stats.own_q_gap(&a(9)), None, "kein Wurzelkind");

        let net = champion_net_for_aggr();
        let mut rng = StdRng::seed_from_u64(99);
        let mut checked = 0usize;
        for gi in 0..6u64 {
            let Some(state) = random_drafting_state(gi, 6, &mut rng) else { continue };
            let cfg = aggr_cfg(search_config_off(), state.current_player, 0.1, 1.0);
            let mut r = StdRng::seed_from_u64(gi);
            let nodes = build_gumbel_tree_inner(&net, None, &state, 64, false, &mut r, None, true, &cfg);
            let own = root_own_stats(&nodes);
            let max_n = own.children.iter().map(|c| c.1).max().unwrap_or(0);
            assert!(own.n_min > 0 && own.n_min <= max_n, "Spiel {gi}: n_min {} max {max_n}", own.n_min);
            assert!(max_n - own.n_min <= 1, "Spiel {gi}: Finalisten streuen hoechstens um 1");
            let finalists: Vec<&(Action, u32, f64, Option<f64>)> = own.children.iter().filter(|c| c.1 >= own.n_min).collect();
            assert!(!finalists.is_empty());
            for f in &finalists {
                assert!(own.own_q_gap(&f.0).unwrap() >= 0.0, "Spiel {gi}: Finalist mit negativem Abstand");
            }
            checked += 1;
        }
        assert!(checked >= 3);
    }

    /// Test 8.2 Nr. 4 (Review #11): die Paar-Zerlegung behaelt `opp_points`,
    /// und der Sammel-Faden-Waechter liest das `w` der SUCHENDEN Seite: im
    /// Bestand den Prozesswert, beim Stoerer sein eigenes `w`; bei `w != 0`
    /// gibt `try_batched_pair_ex` vor jedem Registry-Zugriff `None`.
    #[test]
    fn batched_pair_keeps_opp_points() {
        // Liest den prozessweiten Blend (Bestandsseite): gegen die
        // `set_aggression_params`-Tests serialisieren.
        let _guard = AGGRESSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let row = |k: f32| (vec![k], vec![k + 0.1], vec![k + 0.2], vec![k + 0.3], vec![k + 0.4], vec![k + 0.5]);
        let (a, b) = split_batched_pair(vec![row(1.0), row(2.0)]).expect("zwei Zeilen");
        assert_eq!((a.4.clone(), b.4.clone()), (vec![1.4f32], vec![2.4f32]));
        assert!(batched_pair_allowed(0.0));
        assert!(!batched_pair_allowed(0.1));
        let base = search_config_off();
        assert_eq!(base.effective_blend_w(), points_utility_w(), "Bestand: prozessweit");
        let s = aggr_cfg(base, 0, 0.1, 1.0);
        assert_eq!(s.effective_blend_w(), 0.1, "Stoerer: sein eigenes w");
        assert_eq!(aggr_cfg(base, 1, 0.0, 1.0).effective_blend_w(), 0.0);
        let net = champion_net_for_aggr();
        let f = vec![0.0f32; 4];
        assert!(try_batched_pair_ex(&net, &f, &f, 0.1).is_none(), "w der Seite != 0 -> synchroner Pfad");
    }

    /// FS4: die Startsetzung per Suche streift den Seiten-Blend ab -- mit
    /// gesetzten Feldern dasselbe Ergebnis wie ohne.
    #[test]
    fn start_placement_search_ignores_aggr_blend() {
        let net = champion_net_for_aggr();
        let mut rng = StdRng::seed_from_u64(5);
        let ids = crate::scoring::sample_valid_scoring_ids(3, &mut rng);
        let game = Game::start(["A".into(), "B".into()], 0, ids, &mut rng);
        let pi = game.state.current_player;
        let base = search_config_off();
        let on = aggr_cfg(base, pi, 0.5, 2.0);
        let mut r1 = StdRng::seed_from_u64(1);
        let x = search_start_placement(&net, &game.state, pi, 32, false, &mut r1, &base).expect("Startsuche");
        let mut r2 = StdRng::seed_from_u64(1);
        let y = search_start_placement(&net, &game.state, pi, 32, false, &mut r2, &on).expect("Startsuche");
        assert_eq!(format!("{x:?}"), format!("{y:?}"));
    }

    /// K1 (`PREREG_entity_search_generations.md` par.3): die Priors der
    /// Startsetzung kommen aus der Sicht des SETZENDEN Spielers. Erste Setzung
    /// (Nicht-Starter legt, `current_player` = Starter): Merkmale und Priors
    /// gleich denen eines Zustands mit `current_player = Setzender`, und die
    /// Merkmale sind NICHT die des unveraenderten Zustands (sonst waere der
    /// Test leer gruen). Zweite Setzung (Starter legt): Ego-Sicht = Zustand.
    #[test]
    fn start_placement_priors_use_the_placing_players_view() {
        let net = champion_net_for_aggr();
        let mut rng = StdRng::seed_from_u64(11);
        let ids = crate::scoring::sample_valid_scoring_ids(3, &mut rng);
        let mut game = Game::start(["A".into(), "B".into()], 0, ids, &mut rng);
        let starter = game.state.current_player;
        let non_starter = 1 - starter;
        assert!(game.state.players[non_starter].start_tile_pending, "Testvoraussetzung");

        let to_candidates = |state: &GameState, pi: usize| -> Vec<StartPlacementCandidate> {
            crate::self_play::start_placement_kandidaten(state, pi)
                .iter()
                .map(|&(_s, tile_id, r, c, rot)| StartPlacementCandidate {
                    tile_id,
                    display_index: state.dome_display.iter().position(|t| t.tile_id == tile_id).unwrap_or(0),
                    slot_row: r,
                    slot_col: c,
                    rotation: rot,
                    prior: 0.0,
                    visits: 0,
                    q: 0.0,
                })
                .collect()
        };

        // Erste Setzung: der Nicht-Starter.
        let mut by_hand = game.state.clone();
        by_hand.current_player = non_starter;
        let ego = start_placement_ego_state(&game.state, non_starter);
        assert_eq!(ego.current_player, non_starter);
        let f_ego = crate::features::features_for_net(&net, &ego);
        assert_eq!(f_ego, crate::features::features_for_net(&net, &by_hand), "Ego-Sicht = Zustand mit current_player = Setzender");
        assert_ne!(
            f_ego,
            crate::features::features_for_net(&net, &game.state),
            "die Sicht des Setzenden muss sich von der des Starters unterscheiden"
        );
        let cands = to_candidates(&game.state, non_starter);
        assert!(!cands.is_empty(), "Testvoraussetzung: Kandidaten vorhanden");
        assert_eq!(
            start_placement_priors(&net, &game.state, non_starter, &cands),
            start_placement_priors_from_ego(&net, &by_hand, &cands),
            "Priors des Nicht-Starters aus dessen Sicht"
        );

        // Zweite Setzung: der Starter; Ego-Sicht ist der Zustand selbst.
        let (t, r, c, rot) = crate::self_play::choose_start_placement(&game.state, non_starter).expect("Setzung");
        crate::game::apply_start_placement(&mut game.state, non_starter, t, r, c, rot).expect("Setzung greift");
        assert!(matches!(start_placement_ego_state(&game.state, starter), std::borrow::Cow::Borrowed(_)));
        let cands = to_candidates(&game.state, starter);
        assert_eq!(
            start_placement_priors(&net, &game.state, starter, &cands),
            start_placement_priors_from_ego(&net, &game.state, &cands),
            "Priors des Starters: Bestand"
        );
    }

    // ── Klasse S, Modus B: lexikografischer Stoerer an der Wurzel (par.5c) ──

    /// So setzt `self_play::aggr_search_config` Modus B: kein Blend, `eps`.
    fn disruptor_cfg(base: SearchConfig, player: usize, eps: f64) -> SearchConfig {
        SearchConfig { aggr_w: Some(0.0), aggr_lambda: Some(0.0), aggr_player: Some(player), aggr_eps: Some(eps), ..base }
    }

    /// `disruptor_pick` an Hand-Statistik (par.5c2): Bezugszug ist der Zug der
    /// Bestands-Wahl; Kandidaten nur mit `Q(base) - eps <= Q <= Q(base)`, also nie
    /// ein eigen-besserer Zug; Kinder unter N_min zaehlen nie; Gleichstaende
    /// bevorzugen den Bezugszug; fehlende Gegnerpunkte-Mittel.
    #[test]
    fn disruptor_pick_on_hand_statistics() {
        let a = |i: usize| Action::BonusChip(crate::moves::TakeBonusChipMove { factory_id: i });
        let stats = RootOwnStats {
            children: vec![
                (a(0), 27, 0.55, Some(40.0)),
                (a(1), 26, 0.54, Some(30.0)),
                (a(2), 26, 0.50, Some(20.0)),
                (a(3), 11, 0.40, Some(5.0)), // unter N_min: nie Kandidat
                (a(4), 0, 0.0, None),
            ],
            n_min: 26,
        };
        // Bezugszug a(0): eps 0 -> keine Abweichung; 0,02 -> a(1); 1 -> a(2).
        let p = stats.disruptor_pick(0.0, &a(0)).expect("eps 0");
        assert_eq!((p.action.clone(), p.base_action.clone(), p.switched), (a(0), a(0), false));
        assert_eq!(p.opp_drop_pts, 0.0);
        let p = stats.disruptor_pick(0.02, &a(0)).expect("eps 0,02");
        assert_eq!((p.action.clone(), p.switched), (a(1), true));
        assert!((p.opp_drop_pts - 10.0).abs() < 1e-12);
        let p = stats.disruptor_pick(1.0, &a(0)).expect("eps 1");
        assert_eq!((p.action.clone(), p.switched), (a(2), true), "a(3) liegt unter N_min");
        assert!((p.opp_drop_pts - 20.0).abs() < 1e-12);
        // Bezugszug a(2) (eigen-schlechtester): KEIN Aufstieg zu a(0)/a(1), auch
        // nicht bei grossem eps -- das war die Konfundierung der ersten Fassung.
        for eps in [0.0, 0.05, 1.0] {
            let p = stats.disruptor_pick(eps, &a(2)).unwrap();
            assert_eq!((p.action.clone(), p.switched, p.opp_drop_pts), (a(2), false, 0.0), "eps {eps}");
        }
        // Bezugszug a(1), eps 1: nur a(1) und a(2) sind Kandidaten -> a(2).
        let p = stats.disruptor_pick(1.0, &a(1)).unwrap();
        assert_eq!((p.action.clone(), p.base_action.clone()), (a(2), a(1)));
        // Eigenwert des gewaehlten Zugs liegt per Konstruktion in [Q(base) - eps, Q(base)].
        for (base, eps) in [(a(0), 0.0), (a(0), 0.01), (a(0), 0.05), (a(1), 0.02), (a(0), 1.0)] {
            let p = stats.disruptor_pick(eps, &base).unwrap();
            let q = |x: &Action| stats.children.iter().find(|c| c.0 == *x).unwrap().2;
            assert!(q(&p.action) <= q(&base) && q(&p.action) >= q(&base) - eps - 1e-12);
            assert!(p.opp_drop_pts >= 0.0);
        }

        // Gleichstand der Gegnerpunkte: der Bezugszug bleibt.
        let tie = RootOwnStats { children: vec![(a(0), 30, 0.50, Some(10.0)), (a(1), 30, 0.50, Some(10.0))], n_min: 30 };
        assert_eq!(tie.disruptor_pick(0.1, &a(1)).unwrap().action, a(1));
        assert_eq!(tie.disruptor_pick(0.1, &a(0)).unwrap().action, a(0));
        // Gleiches Q, weniger Gegnerpunkte: Wechsel schon bei eps 0.
        let tie = RootOwnStats { children: vec![(a(0), 30, 0.50, Some(10.0)), (a(1), 30, 0.50, Some(8.0))], n_min: 30 };
        assert_eq!(tie.disruptor_pick(0.0, &a(0)).unwrap().action, a(1));
        // Gleiche Gegnerpunkte unter Nicht-Bezugszuegen: hoeheres Q, dann mehr Besuche.
        let tie = RootOwnStats {
            children: vec![(a(0), 31, 0.60, Some(10.0)), (a(1), 30, 0.52, Some(9.0)), (a(2), 32, 0.50, Some(9.0))],
            n_min: 30,
        };
        assert_eq!(tie.disruptor_pick(0.2, &a(0)).unwrap().action, a(1));
        let tie = RootOwnStats {
            children: vec![(a(0), 31, 0.60, Some(10.0)), (a(1), 30, 0.50, Some(9.0)), (a(2), 32, 0.50, Some(9.0))],
            n_min: 30,
        };
        assert_eq!(tie.disruptor_pick(0.2, &a(0)).unwrap().action, a(2));

        // Fehlende Gegnerpunkte: ein Kandidat ohne Mittel faellt heraus; hat der
        // Bezugszug keins oder ist er kein Ueberlebender, gibt es keine Wahl.
        let miss = RootOwnStats { children: vec![(a(0), 30, 0.50, Some(20.0)), (a(1), 30, 0.49, None)], n_min: 30 };
        let p = miss.disruptor_pick(0.1, &a(0)).unwrap();
        assert_eq!((p.action.clone(), p.switched), (a(0), false));
        let miss = RootOwnStats { children: vec![(a(0), 30, 0.50, None), (a(1), 30, 0.49, Some(1.0))], n_min: 30 };
        assert_eq!(miss.disruptor_pick(0.1, &a(0)), None);
        assert_eq!(stats.disruptor_pick(0.1, &a(3)), None, "Bezugszug unter N_min");
        let none = RootOwnStats { children: vec![(a(0), 0, 0.0, None)], n_min: 0 };
        assert_eq!(none.disruptor_pick(0.1, &a(0)), None, "kein besuchtes Kind");
    }

    /// Ruecktransformation und Endstand: `head_to_points(tanh(x/50)) == x`,
    /// Klammerung bei 0,995; am Partieende zaehlt der echte Endstand des
    /// Gegners; ohne Kopf `None`.
    #[test]
    fn disruptor_opp_points_scale_and_terminal() {
        for x in [-20.0f64, 0.0, 37.0, 48.0, 90.0] {
            assert!((head_to_points((x / 50.0).tanh()) - x).abs() < 1e-9, "{x}");
        }
        assert_eq!(head_to_points(1.0), head_to_points(0.995));
        let mut s = gumbel_test_state(0);
        assert_eq!(s.phase, Phase::Drafting);
        assert_eq!(disruptor_opp_points(&s, 0, None), None, "ohne Kopf kein Wert");
        let h = (30.0f64 / 50.0).tanh() as f32;
        assert!((disruptor_opp_points(&s, 0, Some(h)).unwrap() - 30.0).abs() < 1e-4);
        s.phase = Phase::End;
        s.players[1].score_unclamped = 37;
        s.players[0].score_unclamped = 11;
        assert_eq!(disruptor_opp_points(&s, 0, Some(h)), Some(37.0), "Endstand des Gegners, nicht der Kopf");
        assert_eq!(disruptor_opp_points(&s, 1, None), Some(11.0));
    }

    /// Modus B an der `SearchConfig`: `disruptor_eps` nur mit beiden Feldern,
    /// `without_aggr` streift `aggr_eps` mit ab.
    #[test]
    fn disruptor_config_fields() {
        let base = search_config_off();
        assert_eq!(base.disruptor_eps(), None);
        assert_eq!(aggr_cfg(base, 1, 0.1, 1.0).disruptor_eps(), None, "Blend-Modus ist nicht Modus B");
        let b = disruptor_cfg(base, 1, 0.02);
        assert_eq!(b.disruptor_eps(), Some((1, 0.02)));
        assert_eq!(b.without_aggr(), base);
        assert_eq!(SearchConfig { aggr_eps: Some(0.02), ..base }.disruptor_eps(), None, "eps ohne Stoerer");
    }

    /// Modus B im Baum (Champion-Netz): dieselben Besuche und Werte wie die
    /// Bestandssuche (kein Blend), der Gegnerpunkte-Akkumulator ist an jedem
    /// Knoten bei jedem Besuch belegt; im Bestand bleibt er leer. Das Blatt
    /// traegt den Kopf aus Sicht des Stoerers: zieht er, `opp_points` seines
    /// Passes; zieht G, mit geflipptem Pass dessen `opp_points` (Ego Stoerer),
    /// ohne ihn `points` des Ziehenden.
    #[test]
    fn disruptor_accumulator_in_tree() {
        let _guard = AGGRESSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let net = champion_net_for_aggr();
        assert!(net.has_opp_head(), "Champion ohne opp_points-Kopf -- Testvoraussetzung");
        let mut rng = StdRng::seed_from_u64(55);
        let mut checked = 0usize;
        for gi in 0..6u64 {
            let Some(state) = random_drafting_state(gi, 8, &mut rng) else { continue };
            for single_pass in [false, true] {
                let base = SearchConfig { single_pass_other_val: single_pass, ..search_config_off() };
                for s in [state.current_player, 1 - state.current_player] {
                    let mut r1 = StdRng::seed_from_u64(9 + gi);
                    let a = build_gumbel_tree_inner(&net, None, &state, 32, false, &mut r1, None, true, &base);
                    let mut r2 = StdRng::seed_from_u64(9 + gi);
                    let b = build_gumbel_tree_inner(&net, None, &state, 32, false, &mut r2, None, true, &disruptor_cfg(base, s, 0.02));
                    assert_eq!(a.len(), b.len(), "Spiel {gi}: Baumgroesse");
                    for (x, y) in a.iter().zip(b.iter()) {
                        assert_eq!(x.visits, y.visits);
                        assert_eq!(x.value.to_bits(), y.value.to_bits(), "Spiel {gi}: Modus B mischt nicht");
                        assert_eq!(x.action, y.action);
                        assert_eq!((x.aggr_opp_pts_leaf, x.aggr_opp_pts_n), (None, 0), "Bestand ohne Gegnerpunkte");
                        assert!(y.aggr_opp_pts_leaf.is_some(), "Spiel {gi}: Modus-B-Knoten ohne Wert");
                        assert_eq!(y.aggr_opp_pts_n, y.visits, "Spiel {gi}: jeder Besuch belegt");
                    }
                    let own = root_own_stats(&b);
                    assert!(own.children.iter().all(|c| (c.1 > 0) == c.3.is_some()), "Mittel genau bei besuchten Kindern");
                    // Blattquelle an der Wurzel selbst.
                    let root = &b[0];
                    let want = if state.current_player == s {
                        root.opp_points_forecast
                    } else if single_pass {
                        root.points_forecast
                    } else {
                        let mut flipped = state.clone();
                        flipped.current_player = s;
                        let mut r = StdRng::seed_from_u64(1);
                        make_node(&net, None, flipped, None, None, None, 0.0, 1 - s, &mut r, &base).opp_points_forecast
                    };
                    let got = root.aggr_opp_pts_leaf.unwrap();
                    let want = head_to_points(f64::from(want.expect("Kopf vorhanden")));
                    assert!((got - want).abs() < 1e-2, "Spiel {gi} s {s} single {single_pass}: {got} gegen {want}");
                    checked += 1;
                }
            }
        }
        assert!(checked >= 12, "zu wenige Stichproben ({checked})");
    }

    /// Modus B an der Wurzel (Champion-Netz, par.5c2): Bezugszug ist der
    /// Ueberlebende mit den meisten Besuchen (wie die argmax-Zugwahl). Mit eps = 0
    /// bleibt das eigene Q gleich dem des Bezugszugs; mit eps = 1 ist die Wahl unter
    /// den Ueberlebenden mit Q <= Q(base) die mit den wenigsten Gegnerpunkten.
    #[test]
    fn disruptor_pick_on_champion_trees() {
        let net = champion_net_for_aggr();
        let mut rng = StdRng::seed_from_u64(77);
        let (mut checked, mut switched_at_one) = (0usize, 0usize);
        for gi in 0..8u64 {
            let Some(state) = random_drafting_state(gi, 6, &mut rng) else { continue };
            let s = state.current_player;
            let mut r = StdRng::seed_from_u64(gi);
            let nodes = build_gumbel_tree_inner(&net, None, &state, 64, false, &mut r, None, true, &disruptor_cfg(search_config_off(), s, 0.0));
            let own = root_own_stats(&nodes);
            let surv: Vec<&(Action, u32, f64, Option<f64>)> =
                own.children.iter().filter(|c| c.1 > 0 && c.1 >= own.n_min).collect();
            let base = surv.iter().max_by_key(|c| c.1).unwrap();
            let p0 = own.disruptor_pick(0.0, &base.0).expect("eps 0");
            let c0 = surv.iter().find(|c| c.0 == p0.action).unwrap();
            assert_eq!(c0.2, base.2, "Spiel {gi}: eps 0 haelt das eigene Q des Bezugszugs");
            let p1 = own.disruptor_pick(1.0, &base.0).expect("eps 1");
            let min_opp = surv.iter().filter(|c| c.2 <= base.2).filter_map(|c| c.3).fold(f64::INFINITY, f64::min);
            let c1 = surv.iter().find(|c| c.0 == p1.action).unwrap();
            assert_eq!(c1.3.unwrap(), min_opp, "Spiel {gi}: eps 1 waehlt die wenigsten Gegnerpunkte");
            assert!(c1.2 <= base.2, "Spiel {gi}: nie eigen-besser als der Bezugszug");
            assert!(p1.opp_drop_pts >= 0.0);
            switched_at_one += usize::from(p1.switched);
            checked += 1;
        }
        assert!(checked >= 4, "zu wenige Stichproben ({checked})");
        eprintln!("[disruptor] eps 1: Wechsel in {switched_at_one} von {checked} Wurzeln");
    }
}

/// Form eines Suchbaums fuer den Messbericht zu par.3b (nur Tests): Zahl der
/// Wurzelkanten (`children` + `untried`), Knotentiefe und Halbzugtiefe (Zahl
/// der Spielerwechsel auf dem Pfad, also vollendete Halbzuege) je Knoten,
/// jeweils Maximum und Mittel ueber ALLE Knoten, dazu die Zahl der
/// Zufallsknoten. Die Knotentiefe zaehlt Zufallsknoten und Ausgaenge als
/// eigene Ebenen mit; die Halbzugtiefe ist davon unabhaengig.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DiceTreeShape {
    pub(crate) root_edges: usize,
    pub(crate) nodes: usize,
    pub(crate) chance_nodes: usize,
    pub(crate) max_depth: u32,
    pub(crate) mean_depth: f64,
    pub(crate) max_ply: u32,
    pub(crate) mean_ply: f64,
}

/// Baut einen Gumbel-Baum wie die Self-Play-Suche (ohne Wurzelrauschen) und
/// misst seine Form ([`DiceTreeShape`]). Nur fuer Tests.
#[cfg(test)]
pub(crate) fn dice_tree_shape(net: &Net, state: &GameState, sims: u32, seed: u64, cfg: &SearchConfig) -> DiceTreeShape {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
    let nodes = build_gumbel_tree_inner(net, None, state, sims, false, &mut rng, None, false, cfg);
    let n = nodes.len();
    let mut depth = vec![0u32; n];
    let mut ply = vec![0u32; n];
    for i in 1..n {
        let p = nodes[i].parent.expect("Nicht-Wurzel hat Eltern");
        debug_assert!(p < i, "Eltern vor Kind angelegt");
        depth[i] = depth[p] + 1;
        ply[i] = ply[p] + u32::from(nodes[i].state.current_player != nodes[p].state.current_player);
    }
    DiceTreeShape {
        root_edges: nodes[0].children.len() + nodes[0].untried.len(),
        nodes: n,
        chance_nodes: nodes.iter().filter(|x| x.dice == DiceNodeKind::Chance).count(),
        max_depth: depth.iter().copied().max().unwrap_or(0),
        mean_depth: depth.iter().map(|&d| d as f64).sum::<f64>() / n as f64,
        max_ply: ply.iter().copied().max().unwrap_or(0),
        mean_ply: ply.iter().map(|&d| d as f64).sum::<f64>() / n as f64,
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Klasse W: Zufallsknoten "Platte legen" im Suchbaum
// (PREREG_asymmetric_selfplay.md par.3b)
// ═══════════════════════════════════════════════════════════════════════════
#[cfg(test)]
mod dome_dice_chance_tests {
    use super::*;
    use crate::self_play::{is_dome_plate_action, DiceRollSource};
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn champion() -> Net {
        let path = crate::net::test_champion_model_path();
        Net::load_auto(path.to_str().unwrap())
            .unwrap_or_else(|e| panic!("{path:?} nicht ladbar ({e}) -- nie leer gruen (Nutzer-Regel)"))
    }

    /// Runde 1 nach beiden Startsetzungen, Startspieler 0 am Zug.
    fn w_state(seed: u64, net: Option<&Net>) -> GameState {
        let mut rng = StdRng::seed_from_u64(seed);
        let ids = crate::scoring::sample_valid_scoring_ids(3, &mut rng);
        let mut game = Game::start(["W".into(), "G".into()], 0, ids, &mut rng);
        for pi in [1, 0] {
            let (t, r, c, rot) = crate::self_play::choose_start_placement(&game.state, pi).unwrap();
            crate::game::apply_start_placement(&mut game.state, pi, t, r, c, rot).unwrap();
        }
        let ext = net.is_some_and(net_supports_extended_action_nodes);
        game.state.extended_action_nodes = [ext, ext];
        game.state.log.clear();
        assert_eq!(game.state.phase, Phase::Drafting);
        assert_eq!(game.state.round_number, 1);
        game.state
    }

    fn cfg(side: Option<usize>) -> SearchConfig {
        SearchConfig { dome_dice_side: side, ..SearchConfig::from_env() }
    }

    fn synthetic_logits(seed: u64) -> Vec<f32> {
        let mut r = StdRng::seed_from_u64(seed);
        (0..NUM_ACTIONS).map(|_| r.random_range(-2.0f32..2.0)).collect()
    }

    fn sorted_debug<T: std::fmt::Debug>(v: impl Iterator<Item = T>) -> Vec<String> {
        let mut out: Vec<String> = v.map(|e| format!("{e:?}")).collect();
        out.sort();
        out
    }

    fn lse(xs: &[f64]) -> f64 {
        let m = xs.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        m + xs.iter().map(|x| (x - m).exp()).sum::<f64>().ln()
    }

    /// Test (a), Teil 1 (reine Funktion): am W-Knoten genau EINE Plattenkante
    /// plus die unveraenderten Steinzuege; Prior = Summe der Einzelpriors, ihr
    /// Logarithmus = logsumexp der ersetzten Logits minus Normierung;
    /// Stellvertreter = hoechster Einzelprior. G-Seite, gesetzter Pin, offener
    /// Teilzug und `None` bleiben Bestand.
    #[test]
    fn collapse_replaces_plate_actions_by_one_edge_with_summed_prior() {
        let st = w_state(11, None);
        let w = st.current_player;
        let logits = synthetic_logits(5);
        let moon = [0f32; 5];
        let run = |s: &GameState, side: Option<usize>| {
            build_untried_actions_dice(s, &logits, &moon, true, MOON_ORDER_VARIANTS_DEFAULT, side, None)
        };
        let (plain, n_plain, m_plain) = run(&st, None);
        assert!(m_plain.is_none());
        let plate_plain: Vec<(Action, f32)> =
            plain.iter().filter(|(a, _)| is_dome_plate_action(a)).cloned().collect();
        assert!(plate_plain.len() > 3, "Runde 1: Auslage x Plaetze plus Stapel, waren {}", plate_plain.len());
        let (dice, n_dice, members) = run(&st, Some(w));
        assert_eq!(n_plain, n_dice, "Basis-Aktionszahl unveraendert");
        let members = members.expect("W-Knoten fasst zusammen");
        let plate_dice: Vec<&(Action, f32)> = dice.iter().filter(|(a, _)| is_dome_plate_action(a)).collect();
        assert_eq!(plate_dice.len(), 1, "genau eine Plattenkante");
        assert_eq!(dice.len(), plain.len() - plate_plain.len() + 1);
        let sum: f64 = plate_plain.iter().map(|(_, p)| *p as f64).sum();
        assert!((plate_dice[0].1 as f64 - sum).abs() < 1e-6, "Prior {} gegen Summe {sum}", plate_dice[0].1);
        assert_eq!(
            sorted_debug(plain.iter().filter(|(a, _)| !is_dome_plate_action(a))),
            sorted_debug(dice.iter().filter(|(a, _)| !is_dome_plate_action(a))),
            "Steinzuege unveraendert"
        );
        assert_eq!(sorted_debug(members.iter()), sorted_debug(plate_plain.iter()), "ersetzte Aktionen mit Einzelpriors");
        let best = plate_plain.iter().map(|(_, p)| *p).fold(f32::MIN, f32::max);
        assert_eq!(
            members.iter().find(|(a, _)| *a == plate_dice[0].0).unwrap().1,
            best,
            "Stellvertreter = hoechster Prior"
        );
        // Gumbel an der Wurzel: ln(Prior) = logsumexp(ersetzte Logits) - logsumexp(alle legalen IDs).
        let mut all_ids: Vec<usize> =
            drafting_actions(&st).iter().map(|a| crate::self_play::action_to_id_direct(&st, a)).collect();
        all_ids.sort_unstable();
        all_ids.dedup();
        let plate_logits: Vec<f64> = plate_plain
            .iter()
            .map(|(a, _)| logits[crate::self_play::action_to_id_direct(&st, a)] as f64)
            .collect();
        let all_logits: Vec<f64> = all_ids.iter().map(|&i| logits[i] as f64).collect();
        let expect = lse(&plate_logits) - lse(&all_logits);
        assert!(((plate_dice[0].1 as f64).ln() - expect).abs() < 1e-4, "Logit = logsumexp der ersetzten Logits");

        // Bestand an allen Nicht-W-Knoten.
        let mut pinned = st.clone();
        pinned.dome_dice_pin = Some(crate::moves::DomeDicePin {
            player: w,
            source: crate::moves::DomeDiceSource::Display { tile_id: st.dome_display[0].tile_id },
            rotation: 0,
            return_first: None,
            return_order: None,
        });
        let mut g = Game { state: st.clone() };
        g.apply_drafting(&Action::DrawStackPeek).unwrap();
        let peeking = g.state;
        for (label, s, side) in [
            ("G-Seite", st.clone(), Some(1 - w)),
            ("Pin gesetzt", pinned, Some(w)),
            ("Stapelzug offen", peeking, Some(w)),
        ] {
            let (x, _, m) = run(&s, side);
            let (y, _, _) = run(&s, None);
            assert!(m.is_none(), "{label}: keine Zusammenfassung");
            assert_eq!(format!("{x:?}"), format!("{y:?}"), "{label}: Kandidaten wie im Bestand");
        }
    }

    /// Test (a), Teil 2 (echtes Netz): die Wurzel einer W-Suche hat genau eine
    /// Plattenkante; die Wurzel der G-Seite ist unveraendert, und in ihrem Baum
    /// fasst jeder W-Knoten zusammen (die G-Suche kennt die Regel auch).
    #[test]
    fn w_root_has_one_plate_edge_and_g_root_is_unchanged() {
        let net = champion();
        let st = w_state(12, Some(&net));
        let w = st.current_player;
        let mut rng = StdRng::seed_from_u64(1);
        let nodes = build_gumbel_tree_inner(&net, None, &st, 64, false, &mut rng, None, false, &cfg(Some(w)));
        let root_actions: Vec<Action> = nodes[0]
            .children
            .iter()
            .filter_map(|&c| nodes[c].action.clone())
            .chain(nodes[0].untried.iter().map(|(a, _)| a.clone()))
            .collect();
        assert_eq!(root_actions.iter().filter(|a| is_dome_plate_action(a)).count(), 1);
        let members = nodes[0].dice_members.as_ref().expect("Wurzel fasst zusammen");
        assert!(members.len() > 3);
        for &c in &nodes[0].children {
            if nodes[c].action.as_ref().is_some_and(is_dome_plate_action) {
                assert_eq!(nodes[c].dice, DiceNodeKind::Chance);
                let sum: f64 = members.iter().map(|(_, p)| *p as f64).sum();
                assert!((nodes[c].prior as f64 - sum).abs() < 1e-6);
            }
        }

        // G am Zug (gleiche Stellung, anderer Spieler): Wurzelkandidaten wie im Bestand.
        let mut st_g = st.clone();
        st_g.current_player = 1 - w;
        let mk = |c: &SearchConfig| {
            let mut r = StdRng::seed_from_u64(2);
            make_node(&net, None, st_g.clone(), None, None, None, 0.0, 1 - w, &mut r, c)
        };
        let (on, off) = (mk(&cfg(Some(w))), mk(&cfg(None)));
        assert!(on.dice_members.is_none());
        assert_eq!(format!("{:?}", on.untried), format!("{:?}", off.untried), "G-Wurzel unveraendert");

        // Im G-Baum: jeder offene W-Knoten fasst zusammen, Zufallsknoten entstehen.
        let mut rng = StdRng::seed_from_u64(3);
        let g_nodes = build_gumbel_tree_inner(&net, None, &st_g, 400, false, &mut rng, None, false, &cfg(Some(w)));
        let mut w_open = 0usize;
        for n in &g_nodes {
            if n.dice == DiceNodeKind::Decision && !n.terminal && dome_dice_chance_applies(&n.state, Some(w), None) {
                let plates = n
                    .children
                    .iter()
                    .filter_map(|&c| g_nodes[c].action.as_ref())
                    .chain(n.untried.iter().map(|(a, _)| a))
                    .filter(|a| is_dome_plate_action(a))
                    .count();
                if n.dice_members.is_some() {
                    w_open += 1;
                    assert!(plates <= 1, "W-Knoten mit {plates} Plattenkanten");
                } else {
                    assert_eq!(plates, 0, "W-Knoten ohne Zusammenfassung, aber mit Platten");
                }
            }
        }
        let chance = g_nodes.iter().filter(|n| n.dice == DiceNodeKind::Chance).count();
        assert!(w_open > 0, "der G-Baum erreicht W-Knoten");
        assert!(chance > 0, "der G-Baum legt Zufallsknoten an ({w_open} offene W-Knoten)");
    }

    /// par.5d (Eroeffnungs-Wuerfel), reine Funktion: die Zusammenfassung zur
    /// Plattenkante gilt nur bis zur Rundengrenze. Runde 1 mit Grenze 1: wie
    /// ohne Grenze. Runde 2 mit Grenze 1: Kandidaten exakt wie im Bestand
    /// (`dice_side = None`). Runde 2 mit Grenze 2 bzw. 4: wieder zusammengefasst.
    #[test]
    fn collapse_respects_dice_last_round() {
        let st1 = w_state(11, None);
        let w = st1.current_player;
        let logits = synthetic_logits(5);
        let moon = [0f32; 5];
        let run = |s: &GameState, side: Option<usize>, last: Option<u32>| {
            build_untried_actions_dice(s, &logits, &moon, true, MOON_ORDER_VARIANTS_DEFAULT, side, last)
        };
        let (a, _, ma) = run(&st1, Some(w), Some(1));
        let (b, _, mb) = run(&st1, Some(w), None);
        assert!(ma.is_some(), "Runde 1 liegt in der Wuerfelphase (Grenze 1)");
        assert_eq!(format!("{a:?}|{ma:?}"), format!("{b:?}|{mb:?}"), "Grenze 1 in Runde 1 wie ohne Grenze");

        let mut st2 = st1.clone();
        st2.round_number = 2;
        let (x, _, mx) = run(&st2, Some(w), Some(1));
        let (y, _, _) = run(&st2, None, None);
        assert!(mx.is_none(), "Runde 2 nach Grenze 1: keine Plattenkante");
        assert_eq!(format!("{x:?}"), format!("{y:?}"), "Runde 2 nach Grenze 1: Kandidaten wie im Bestand");
        assert!(x.iter().filter(|(a, _)| is_dome_plate_action(a)).count() > 1, "alle Plattenaktionen einzeln");
        for last in [Some(2), Some(4), None] {
            let (_, _, m) = run(&st2, Some(w), last);
            assert!(m.is_some(), "Runde 2 mit Grenze {last:?}: zusammengefasst");
        }
        assert!(!dome_dice_chance_applies(&st2, Some(w), Some(1)));
        assert!(dome_dice_chance_applies(&st2, Some(w), Some(2)));
    }

    /// par.5d, echtes Netz: eine W-Suche in Runde 2 mit Grenze 1 legt KEINEN
    /// Zufallsknoten und keine Plattenkante an und ist Knoten fuer Knoten der
    /// Baum ohne Wuerfel-Modell (gleicher Such-Seed); mit Grenze 2 fasst die
    /// Wurzel wieder zusammen (Positivkontrolle).
    #[test]
    fn w_tree_after_last_round_has_no_chance_nodes() {
        let net = champion();
        let mut st = w_state(12, Some(&net));
        st.round_number = 2;
        let w = st.current_player;
        let tree = |c: &SearchConfig| {
            let mut rng = StdRng::seed_from_u64(1);
            build_gumbel_tree_inner(&net, None, &st, 64, false, &mut rng, None, false, c)
        };
        let shape = |nodes: &[Node]| -> Vec<String> {
            nodes.iter().map(|n| format!("{:?}|{:?}|{}|{:?}", n.parent, n.action, n.visits, n.dice)).collect()
        };
        let limited = SearchConfig { dome_dice_last_round: Some(1), ..cfg(Some(w)) };
        let nodes = tree(&limited);
        assert!(nodes.iter().all(|n| n.dice == DiceNodeKind::Decision), "kein Zufallsknoten nach der Wuerfelphase");
        assert!(nodes.iter().all(|n| n.dice_members.is_none()), "keine Plattenkante nach der Wuerfelphase");
        let root_plates = nodes[0]
            .children
            .iter()
            .filter_map(|&c| nodes[c].action.clone())
            .chain(nodes[0].untried.iter().map(|(a, _)| a.clone()))
            .filter(is_dome_plate_action)
            .count();
        assert!(root_plates > 1, "W-Wurzel in Runde 2: Plattenaktionen einzeln, waren {root_plates}");
        assert_eq!(shape(&nodes), shape(&tree(&cfg(None))), "Baum wie ohne Wuerfel-Modell");

        let open = SearchConfig { dome_dice_last_round: Some(2), ..cfg(Some(w)) };
        let nodes = tree(&open);
        assert!(nodes[0].dice_members.is_some(), "Grenze 2: Runde 2 liegt in der Wuerfelphase");
    }

    /// Test (b), OHNE Widening (par.3b-Stand, je Thread abgeschaltet): der
    /// Zufallsknoten wuerfelt je Besuch neu und passt in der Verteilung zu
    /// `roll_dome_dice` (Runde 1, Rueckgabe-Streuung aus: Quelle gleichverteilt
    /// ueber Auslageplaetze und oberste Stapelplatte, Rotation 1/4); gleiche
    /// Wuerfe teilen sich einen Ausgang, jeder Ausgang traegt den Pin seines
    /// Wurfs.
    #[test]
    fn chance_node_rolls_per_visit_and_shares_equal_outcomes() {
        assert_eq!(crate::self_play::return_order_random_p(), 0.0, "Test laeuft ohne Rueckgabe-Streuung");
        set_dice_tree_features_for_test(Some(DiceTreeFeatures { forced_steps: true, widening: false }));
        let net = champion();
        let st = w_state(13, Some(&net));
        let w = st.current_player;
        let c = cfg(Some(w));
        let mut rng = StdRng::seed_from_u64(4);
        let mut nodes = vec![make_node(&net, None, st.clone(), None, None, None, 0.0, w, &mut rng, &c)];
        let pos = nodes[0].untried.iter().position(|(a, _)| is_dome_plate_action(a)).unwrap();
        let (act, prior) = nodes[0].untried.remove(pos);
        let cid = push_dice_chance_node(&mut nodes, 0, act, prior);
        let (display_n, pool_n) = (st.dome_display.len(), st.dome_tile_pool.len());
        let n_draws = 6400usize;
        let mut per_outcome: HashMap<usize, usize> = HashMap::new();
        for _ in 0..n_draws {
            let (oid, _) = dice_chance_step(&net, None, &mut nodes, cid, &mut rng, &c).expect("Wurf");
            *per_outcome.entry(oid).or_default() += 1;
        }
        // Gleiche Wuerfe teilen Kinder: jeder Ausgang hat einen eigenen Wurf.
        let keys: Vec<String> = nodes[cid]
            .children
            .iter()
            .map(|&o| match &nodes[o].dice {
                DiceNodeKind::Outcome(r) => format!("{r:?}"),
                other => panic!("Kind des Zufallsknotens ist {other:?}"),
            })
            .collect();
        let distinct: std::collections::HashSet<&String> = keys.iter().collect();
        assert_eq!(distinct.len(), keys.len(), "kein Wurf doppelt angelegt");
        assert!(pool_n > 0 && display_n > 0);
        let all = 4 * (display_n + 1);
        assert!(keys.len() <= all && keys.len() + 4 >= all, "fast alle {all} Ausgaenge gesehen: {}", keys.len());
        // Randverteilungen gegen die Regeln des Wuerfels.
        let mut display = 0usize;
        let mut by_tile: HashMap<usize, usize> = HashMap::new();
        let mut by_rot = [0usize; 4];
        for &o in &nodes[cid].children {
            let DiceNodeKind::Outcome(r) = &nodes[o].dice else { unreachable!() };
            let k = per_outcome.get(&o).copied().unwrap_or(0);
            by_rot[(r.rotation / 90) as usize] += k;
            match r.source {
                DiceRollSource::Display { tile_id } => {
                    display += k;
                    *by_tile.entry(tile_id).or_default() += k;
                }
                DiceRollSource::Stack { depth, depth_max } => {
                    assert_eq!((depth, depth_max), (1, 1), "Stapel heisst oberste Platte");
                }
            }
            // Ausgang = Zustand nach dem Wurf: Pin gesetzt, W weiter am Zug.
            let pin = nodes[o].state.dome_dice_pin.as_ref().expect("Pin am Ausgang");
            assert_eq!((pin.player, pin.rotation), (w, r.rotation));
            assert_eq!(nodes[o].state.current_player, w);
            assert_eq!(nodes[o].player_who_acted, w);
        }
        // Jede Option (Auslageplatz oder Stapel) 1/(Auslage + 1).
        let e = n_draws as f64 / (display_n + 1) as f64;
        for (t, k) in &by_tile {
            assert!((0.85..1.15).contains(&(*k as f64 / e)), "Platte {t}: {k} gegen {e:.0}");
        }
        let stack = n_draws - display;
        assert!((0.85..1.15).contains(&(stack as f64 / e)), "Stapel: {stack} gegen {e:.0}");
        for (i, k) in by_rot.iter().enumerate() {
            assert!((0.9..1.1).contains(&(*k as f64 / (n_draws as f64 / 4.0))), "Rotation {}: {k}", i * 90);
        }
        set_dice_tree_features_for_test(None);
    }

    /// par.3b1, Widening: die ERSTEN Ausgaenge eines Zufallsknotens (frischer
    /// Knoten, Widening an) sind reine Wuerfe und folgen den Wuerfelregeln.
    #[test]
    fn first_outcomes_under_widening_follow_the_dice_rules() {
        assert_eq!(crate::self_play::return_order_random_p(), 0.0);
        let st = w_state(17, None);
        let w = st.current_player;
        let mut rng = StdRng::seed_from_u64(8);
        let root = Node { dice_members: Some(Vec::new()), ..gumbel_like_node(st.clone(), w) };
        let mut nodes = vec![root];
        let act = drafting_actions(&st).into_iter().find(|a| is_dome_plate_action(a)).unwrap();
        let cid = push_dice_chance_node(&mut nodes, 0, act, 1.0);
        let display_n = st.dome_display.len();
        assert!(display_n > 0 && !st.dome_tile_pool.is_empty());
        let n = 6400usize;
        let (mut display, mut by_rot) = (0usize, [0usize; 4]);
        for _ in 0..n {
            match dice_chance_choice(&nodes, cid, &mut rng, true).expect("Wurf") {
                DiceChoice::New(r) => {
                    by_rot[(r.rotation / 90) as usize] += 1;
                    match r.source {
                        DiceRollSource::Display { .. } => display += 1,
                        DiceRollSource::Stack { depth, depth_max } => assert_eq!((depth, depth_max), (1, 1)),
                    }
                }
                DiceChoice::Existing(_) => panic!("frischer Zufallsknoten hat keinen Ausgang"),
            }
        }
        let want = display_n as f64 / (display_n + 1) as f64;
        let got = display as f64 / n as f64;
        assert!((got - want).abs() < 0.04, "Quelle Auslage {got:.3} gegen {want:.3}");
        for k in by_rot {
            assert!((0.9..1.1).contains(&(k as f64 / (n as f64 / 4.0))));
        }
    }

    /// par.3b1, Widening: hoechstens `ceil(sqrt(N))` Ausgaenge nach N
    /// Durchgaengen, zu jedem Zeitpunkt; Wiederbesuch proportional zu den
    /// bisherigen Besuchen.
    #[test]
    fn assigned_plate_has_exactly_one_outcome() {
        // par.3d: e = 0 -> genau ein Ausgang, egal wie viele Durchgaenge.
        for n in [0u32, 1, 2, 4, 5, 150] {
            assert_eq!(dice_outcome_limit(n), 1, "n = {n}");
        }
        let net = champion();
        let st = w_state(18, Some(&net));
        let w = st.current_player;
        let c = cfg(Some(w));
        let mut rng = StdRng::seed_from_u64(9);
        let mut nodes = vec![make_node(&net, None, st, None, None, None, 0.0, w, &mut rng, &c)];
        let pos = nodes[0].untried.iter().position(|(a, _)| is_dome_plate_action(a)).unwrap();
        let (act, prior) = nodes[0].untried.remove(pos);
        let cid = push_dice_chance_node(&mut nodes, 0, act, prior);
        for _ in 0..200 {
            descend_and_backprop(&net, None, &mut nodes, cid, &mut rng, &c);
            assert_eq!(nodes[cid].children.len(), 1, "zugewiesene Platte: ein Ausgang");
        }
        let only = nodes[cid].children[0];
        assert_eq!(nodes[only].visits, nodes[cid].visits, "alle Durchgaenge auf dem einen Ausgang");
        // Wiederbesuch: mit einem vorhandenen Ausgang wird nie neu gewuerfelt.
        for _ in 0..200 {
            match dice_chance_choice(&nodes, cid, &mut rng, true).unwrap() {
                DiceChoice::Existing(o) => assert_eq!(o, only),
                DiceChoice::New(_) => panic!("Grenze 1 erreicht, kein neuer Wurf"),
            }
        }
    }

    /// par.3b1, erzwungene Schritte: im W-Baum gibt es keinen Knoten mehr, an
    /// dem die W-Seite unter ihrem Pin genau EINE Aktion hat (Rotation,
    /// gewuerfelter Rueckgabekopf, einziger Platz) -- diese Schritte laufen ohne
    /// Knoten und ohne Netzaufruf. Ohne die Massnahme gibt es solche Knoten.
    #[test]
    fn forced_pin_steps_leave_no_single_action_nodes_in_the_tree() {
        let net = champion();
        let st = w_state(19, Some(&net));
        let w = st.current_player;
        let forced_single = |nodes: &[Node]| {
            nodes
                .iter()
                .filter(|n| {
                    !n.terminal
                        && n.state.dome_dice_pin.as_ref().is_some_and(|p| p.player == n.state.current_player)
                        && drafting_actions(&n.state).len() == 1
                })
                .count()
        };
        let mut rng = StdRng::seed_from_u64(10);
        let on = build_gumbel_tree_inner(&net, None, &st, 200, false, &mut rng, None, false, &cfg(Some(w)));
        assert_eq!(forced_single(&on), 0);
        assert!(on.iter().any(|n| matches!(n.dice, DiceNodeKind::Outcome(_))), "Ausgaenge vorhanden");
        set_dice_tree_features_for_test(Some(DiceTreeFeatures { forced_steps: false, widening: true }));
        let mut rng = StdRng::seed_from_u64(10);
        let off = build_gumbel_tree_inner(&net, None, &st, 200, false, &mut rng, None, false, &cfg(Some(w)));
        set_dice_tree_features_for_test(None);
        assert!(forced_single(&off) > 0, "ohne die Massnahme belegen Rotationsknoten eigene Knoten");
    }

    /// Minimaler Wurzelknoten ohne Netz (fuer reine Auswahltests).
    fn gumbel_like_node(state: GameState, player: usize) -> Node {
        Node {
            parent: None,
            children: Vec::new(),
            untried: Vec::new(),
            action: None,
            player_who_acted: player,
            visits: 0,
            value: 0.0,
            prior: 0.0,
            state,
            terminal: false,
            leaf_value: [0.5, 0.5],
            n_actions: 0,
            points_forecast: None,
            opp_points_forecast: None,
            raw_value: None,
            im_value: [0.5, 0.5],
            own_leaf_value: [0.5, 0.5],
            own_value_sum: 0.0,
            win_p_leaf: [0.5, 0.5],
            win_p_sum: 0.0,
            aggr_opp_pts_leaf: None,
            aggr_opp_pts_sum: 0.0,
            aggr_opp_pts_n: 0,
            halving_min_visits: 0,
            dice: DiceNodeKind::Decision,
            dice_members: None,
        }
    }

    /// Test (b), Wert: ueber echte Durchgaenge (`descend_and_backprop` ab dem
    /// Zufallsknoten) ist sein Wert der Besuchsmittelwert seiner Ausgaenge, und
    /// sein impliziter Minimax-Wert der besuchsgewichtete Mittelwert.
    #[test]
    fn chance_node_value_is_the_visit_mean_over_outcomes() {
        let net = champion();
        let st = w_state(14, Some(&net));
        let w = st.current_player;
        let c = cfg(Some(w));
        let mut rng = StdRng::seed_from_u64(5);
        let mut nodes = vec![make_node(&net, None, st, None, None, None, 0.0, w, &mut rng, &c)];
        let pos = nodes[0].untried.iter().position(|(a, _)| is_dome_plate_action(a)).unwrap();
        let (act, prior) = nodes[0].untried.remove(pos);
        let cid = push_dice_chance_node(&mut nodes, 0, act, prior);
        for _ in 0..150 {
            descend_and_backprop(&net, None, &mut nodes, cid, &mut rng, &c);
        }
        let ch = &nodes[cid];
        assert_eq!(ch.player_who_acted, w);
        let n_sum: u32 = ch.children.iter().map(|&o| nodes[o].visits).sum();
        let v_sum: f64 = ch.children.iter().map(|&o| nodes[o].value).sum();
        assert_eq!(ch.visits, n_sum, "jeder Durchgang endet an genau einem Ausgang");
        assert!(ch.visits >= 140, "fast alle Durchgaenge gezaehlt: {}", ch.visits);
        assert!((ch.value - v_sum).abs() < 1e-9, "Wert = Summe der Ausgangswerte");
        assert!(
            ch.children.len() <= dice_outcome_limit(ch.visits) && !ch.children.is_empty(),
            "Ausgaenge unter der Grenze: {} bei {} Besuchen",
            ch.children.len(),
            ch.visits
        );
        let mut im = [0.0f64; 2];
        for &o in &ch.children {
            for (p, slot) in im.iter_mut().enumerate() {
                *slot += nodes[o].visits as f64 * nodes[o].im_value[p];
            }
        }
        for p in 0..2 {
            assert!((ch.im_value[p] - im[p] / n_sum as f64).abs() < 1e-9, "im_value = Erwartungswert");
        }
        // Der Wurzel kommt jeder Durchgang ueber den Zufallsknoten zugute.
        assert_eq!(nodes[0].visits, ch.visits);
    }

    /// Test (d): Policy-Ziel der Wurzel. Die Masse der Sammelkante geht nach
    /// dem Prior auf die einzelnen Plattenaktions-IDs und summiert zu ihr;
    /// completed-Q traegt je ID den Wert der Kante, der Prior je ID den
    /// Einzelprior. Die drei Listen bleiben 1:1 zippbar, das Ziel summiert zu 1.
    #[test]
    fn root_policy_target_splits_plate_mass_by_prior() {
        let net = champion();
        let st = w_state(15, Some(&net));
        let w = st.current_player;
        let mut rng = StdRng::seed_from_u64(6);
        let nodes = build_gumbel_tree_inner(&net, None, &st, 64, false, &mut rng, None, false, &cfg(Some(w)));
        let members = nodes[0].dice_members.clone().expect("Wurzel fasst zusammen");
        let policy = root_completed_q_policy(&nodes);
        let prior = root_prior_raw(&nodes);
        let cq = root_completed_q_raw(&nodes);
        assert_eq!(policy.len(), prior.len());
        assert_eq!(policy.len(), cq.len());
        for i in 0..policy.len() {
            assert_eq!(policy[i].0, prior[i].0);
            assert_eq!(policy[i].0, cq[i].0);
        }
        let n_entries = nodes[0].children.len() + nodes[0].untried.len();
        assert_eq!(policy.len(), n_entries - 1 + members.len());
        assert!((policy.iter().map(|(_, p)| p).sum::<f64>() - 1.0).abs() < 1e-9);
        // Index der Kante in `children` + `untried`.
        let edge_idx = nodes[0]
            .children
            .iter()
            .map(|&c| nodes[c].action.clone().unwrap())
            .chain(nodes[0].untried.iter().map(|(a, _)| a.clone()))
            .position(|a| is_dome_plate_action(&a))
            .unwrap();
        let mass = improved_policy(&nodes, 0)[edge_idx];
        let edge_q = completed_q_per_candidate(&nodes, 0)[edge_idx].1;
        let total_prior: f64 = members.iter().map(|(_, p)| *p as f64).sum();
        let plate: Vec<usize> = (0..policy.len()).filter(|&i| is_dome_plate_action(&policy[i].0)).collect();
        assert_eq!(sorted_debug(plate.iter().map(|&i| &policy[i].0)), sorted_debug(members.iter().map(|(a, _)| a)));
        let split_sum: f64 = plate.iter().map(|&i| policy[i].1).sum();
        assert!((split_sum - mass).abs() < 1e-12, "Teile {split_sum} summieren zur Masse {mass}");
        for &i in &plate {
            let own = members.iter().find(|(a, _)| *a == policy[i].0).unwrap().1 as f64;
            assert!((policy[i].1 - mass * own / total_prior).abs() < 1e-12, "Anteil nach Prior");
            assert_eq!(prior[i].1, own, "Einzelprior");
            assert_eq!(cq[i].1, edge_q, "completed-Q der Kante");
        }
        // Die Zugwahl-Statistik behaelt EINE Zeile fuer die Kante.
        let stats = root_child_stats_from_nodes(&nodes);
        assert!(stats.iter().filter(|(a, _, _)| is_dome_plate_action(a)).count() <= 1);
    }

    /// `push_dice_split` als reine Funktion, mit Nicht-Platte und ohne Mitglieder.
    #[test]
    fn push_dice_split_by_prior_copy_and_own_prior() {
        let st = w_state(16, None);
        let plates: Vec<Action> = drafting_actions(&st).into_iter().filter(is_dome_plate_action).take(3).collect();
        let stone = drafting_actions(&st).into_iter().find(|a| !is_dome_plate_action(a)).unwrap();
        let members: Vec<(Action, f32)> = plates.iter().cloned().zip([0.1f32, 0.3, 0.6]).collect();
        let mut out = Vec::new();
        push_dice_split(&mut out, Some(&members), &plates[1], 0.5, DiceSplit::ByPrior);
        let got: Vec<f64> = out.iter().map(|(_, v)| *v).collect();
        for (g, want) in got.iter().zip([0.05, 0.15, 0.3]) {
            assert!((g - want).abs() < 1e-6, "{got:?}");
        }
        out.clear();
        push_dice_split(&mut out, Some(&members), &plates[0], 0.7, DiceSplit::Copy);
        assert!(out.len() == 3 && out.iter().all(|(_, v)| *v == 0.7));
        out.clear();
        push_dice_split(&mut out, Some(&members), &plates[0], 1.0, DiceSplit::OwnPrior);
        assert_eq!(out.iter().map(|(_, v)| *v as f32).collect::<Vec<_>>(), vec![0.1f32, 0.3, 0.6]);
        out.clear();
        push_dice_split(&mut out, Some(&members), &stone, 0.2, DiceSplit::ByPrior);
        push_dice_split(&mut out, None, &plates[0], 0.4, DiceSplit::ByPrior);
        assert_eq!(out, vec![(stone, 0.2), (plates[0].clone(), 0.4)], "nur die Sammelkante wird aufgeteilt");
    }
}
