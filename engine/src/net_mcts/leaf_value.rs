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
pub(super) fn value_shrink_weight(round_number: u32) -> f64 {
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
pub(super) fn apply_value_shrink(value: [f64; 2], round_number: u32) -> [f64; 2] {
    if !VALUE_SHRINK_ENABLED {
        return value;
    }
    let w = value_shrink_weight(round_number);
    [0.5 + w * (value[0] - 0.5), 0.5 + w * (value[1] - 0.5)]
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
