//! Konstanten, Umgebungs-Knoepfe und Prozess-Zaehler der Netz-Suche (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

/// Standard-PUCT-Konstante (= agents/mcts.py `_c_puct`).
pub const DEFAULT_C_PUCT: f64 = 1.5;
/// Dirichlet-Wurzel-Noise (AlphaZero-Standard).
pub const DIRICHLET_EPS: f64 = 0.25;
pub const DIRICHLET_ALPHA: f64 = 0.3;
/// Kumulative Policy-Masse, ab der das Widening stoppt: nur die (nach Prior
/// absteigend sortierten) Kandidaten bis zu dieser Schwelle werden je
/// überhaupt zu Kindknoten – der "Long Tail" niedrig priorisierter Züge wird
/// nie besucht (spart Simulationsschritte, ersetzt die alte, rein
/// besuchszahl-gesteuerte Progressive-Widening-Formel `MAX_ACTIONS +
/// WIDEN_FACTOR·√N`).
pub const POLICY_MASS_CUTOFF: f64 = 0.95;

/// Blattbewertung der Netz-Suche. Priors kommen IMMER vom Netz; nur das Blatt
/// unterscheidet sich:
///   - `Dfs`: exakter DFS-Solver (Stufe 1 – saubere, scharfe Visit-Targets,
///     aber strukturell auf Ein-Runden-Sicht begrenzt).
///   - `Net`: Netz-Value (Stufe 2 – Mehrrunden-Value-Ziel, jetzt ±1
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
/// (~0.03 in Runde 1, ~0.62 in Runde 5) – die Suche vertraut ihm aber an jedem
/// Blatt gleichermaßen. `points_head`/`points_forecast` (kontinuierliches
/// Punktestand-Ziel, siehe `neural_net.py::VALUE_SCALE`/`VALUE_OPP_EPSILON`)
/// generalisiert historisch durchgehend besser (R²≈0.33-0.44) als `value`.
/// KataGo blendet genau so einen Score-basierten Utility-Term MIT der
/// Sieg-Wahrscheinlichkeit in die tatsächliche, such-treibende Utility (nicht
/// nur als Trainings-Nebenverlust) – siehe
/// github.com/lightvector/KataGo/blob/master/docs/KataGoMethods.md. Gewicht
/// hier bewusst ohne Vorab-Tuning auf 0.5 (gleichgewichtete Mischung) gesetzt;
/// erster Test, mit echten Arena-Ergebnissen gegenkalibrieren (0.0 = alter
/// reiner Value-Leaf-Zustand, 1.0 = reiner Points-Leaf).
///
/// GETESTET (2026-07-19, v9b_domeonly, 150 Sims, SPRT): weder 0.5 (1:14,
/// Score 19.5 vs 49.7, Floor 27.0 vs 10.5) noch 1.0 (0:12, Score 14.2 vs
/// 55.0, Floor 25.4 vs 10.1) schließen die Lücke zum 0.0-Baseline (0:12,
/// Score 13.7-18.2 vs 44.4-46.8, Floor ~20-25) – Floor-Strafe bleibt bei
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
pub(super) static NET_EVAL_FAILURES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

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
pub(super) fn warn_missing_opp_head_once() {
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

pub(super) fn warn_missing_opp_head_for_denial_tiebreak_once() {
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
