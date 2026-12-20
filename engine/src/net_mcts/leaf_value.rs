//! Blatt-Wert-Skalierung, Kalibrierung, Boden-Shaping und Value-Shrink (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

/// Obergrenze je Faktor von `leaf_value_round_scale` (Spec-Leser). Schutz
/// gegen Tippfehler, keine gemessene Groesse: ab 2 klemmt schon jeder Wert
/// ausserhalb [0,25, 0,75].
pub const LEAF_VALUE_ROUND_SCALE_MAX: f64 = 4.0;

/// Liest das Spec-Feld `leaf_value_round_scale`
/// ([`SearchConfig::leaf_value_round_scale`]): genau 5 endliche Zahlen in
/// (0, [`LEAF_VALUE_ROUND_SCALE_MAX`]]. Fehlt das Feld oder sind alle fuenf
/// genau 1,0, kommt `None` zurueck (Bestand, frueher Ausstieg im Blattpfad).
/// Alles andere ist ein harter Fehler beim Laden, kein stiller Default.
pub(crate) fn parse_leaf_value_round_scale(
    path: &str,
    field: Option<&Value>,
) -> Result<Option<[f64; 5]>, String> {
    let Some(v) = field else {
        return Ok(None);
    };
    let arr = v.as_array().ok_or_else(|| {
        format!("Spec-Datei {path}: 'leaf_value_round_scale' ist keine Liste (erwartet 5 Zahlen, Runde 1..5)")
    })?;
    if arr.len() != 5 {
        return Err(format!(
            "Spec-Datei {path}: 'leaf_value_round_scale' braucht genau 5 Zahlen (Runde 1..5), hat {}",
            arr.len()
        ));
    }
    let mut scale = [1.0f64; 5];
    for (i, item) in arr.iter().enumerate() {
        let x = item.as_f64().ok_or_else(|| {
            format!("Spec-Datei {path}: 'leaf_value_round_scale'[{i}] ist keine Zahl")
        })?;
        if !x.is_finite() || !(x > 0.0) || x > LEAF_VALUE_ROUND_SCALE_MAX {
            return Err(format!(
                "Spec-Datei {path}: 'leaf_value_round_scale'[{i}] muss endlich und in (0, {LEAF_VALUE_ROUND_SCALE_MAX}] sein, ist {x}"
            ));
        }
        scale[i] = x;
    }
    if scale.iter().all(|&x| x == 1.0) {
        return Ok(None);
    }
    Ok(Some(scale))
}

/// Blattwert-Skala je Runde ([`SearchConfig::leaf_value_round_scale`],
/// `PREREG_entity_value_metric_validation.md` par.7c). `value` = Netzwert
/// beider Perspektiven in [0, 1], `round_number` = Runde des bewerteten
/// Zustands (1..5; ausserhalb wird auf den Rand geklemmt, defensiv).
///
/// `None` (Bestand) gibt `value` UNVERAENDERT zurueck, ohne Rechnung: das ist
/// die Bitgleichheits-Zusage, nicht "mal 1,0". Sonst je Perspektive
/// `0,5 + s_r * (v - 0,5)`, auf [0, 1] geklemmt. Fuer `s_r > 0` streng monoton
/// in `v`, solange nicht geklemmt wird (bei `s_r <= 1` nie).
pub(crate) fn scale_leaf_value_for_round(
    value: [f64; 2],
    round_number: u32,
    scale: Option<[f64; 5]>,
) -> [f64; 2] {
    let Some(scale) = scale else {
        return value;
    };
    let s_r = scale[(round_number.clamp(1, 5) - 1) as usize];
    [
        (0.5 + s_r * (value[0] - 0.5)).clamp(0.0, 1.0),
        (0.5 + s_r * (value[1] - 0.5)).clamp(0.0, 1.0),
    ]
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
/// Größenordnung wie `VALUE_SCALE` in `neural_net.py` (dort 50.0) – macht die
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

/// Perspektiven-/OOD-Interventionstest (externer Hinweis, 2026-07-19): der
/// zweite Forward-Pass für `other_val` (künstlich geflipptes
/// `state.current_player`) bewertet einen Zustand, den das Netz im Training
/// NIE sieht – Trainingsdaten (`self_play.rs`) zeichnen Zustände IMMER nur
/// aus der Perspektive des TATSÄCHLICHEN Zugspielers auf, nie eine fremde
/// Ego-Sicht mitten in einem fremden Zug (inkl. pending-Phasen wie
/// Kuppelplatzierung). Dieser zweite Forward-Pass ist also potenziell
/// Out-of-Distribution und könnte inkohärente, nicht nullsummen-konsistente
/// Q-Backups in beide PUCT-Bäume einspeisen – eine Hypothese, die sowohl
/// "gesundes R², aber schadet der Suche" ALS AUCH "Value/Points/Blend
/// versagen alle identisch" erklären würde (gleiche Plumbing in allen drei
/// Fällen). `true` erzwingt stattdessen die günstige, garantiert
/// nullsummen-konsistente Näherung `other_val = 1 - mover_val` (EIN
/// Forward-Pass statt zwei, kein OOD-Risiko, halbiert nebenbei die
/// Inferenzkosten) – direkter, kostenloser Interventionstest.
///
/// GETESTET (2026-07-20, v9b_domeonly, 150 Sims, n=100, KEIN Early-Stop,
/// ISOLIERT ohne Floor-Shaping): 3:97 (3% Siege), Score 15.7 vs. 43.4,
/// Floor 21.3 vs. 11.1 – KEINE Verbesserung, eher schlechter als der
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
