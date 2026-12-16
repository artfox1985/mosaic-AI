//! Punkte-Nutzen und Margin-Terme im Blatt (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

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
pub(super) fn apply_score_utility(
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
pub(super) fn with_root_margin(cfg: &SearchConfig, root: &Node) -> SearchConfig {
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
