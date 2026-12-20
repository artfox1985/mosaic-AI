//! Die SHAPING-Schicht: additive Terme auf den Blattwert (Langreihen-Initiierung und Floor-Shaping).
//!
//! Das Wertungsplatten-EGO-Shaping, der Ownership-Verbraucher (Blatt- und Tiling-Pol), die Partie-
//! Streuung und die Freischalt-Konstanten sind am 2026-12-20 zurueckgebaut (Rueckbauplan
//! `docs/test_review_2026-12-19/dead_arm_removal_plan.md`, Schritt 7): alle Preregs ENTSCHIEDEN
//! negativ oder UEBERHOLT, kein Setzer ausserhalb von `engine/src`. Die Formeln stehen in der Git-Historie.
//!
//! Herausgeloest aus `net_mcts.rs` am 2026-08-27 (Architektur-Schritt A).
//! Die Datei war 10.923 Zeilen und trug siebzehn durch Banner getrennte
//! Anliegen, fast jedes mit eigener Prereg. Das hier ist eins davon --
//! Langreihen-Initiierung, Wertungsplatten-Shaping, EGO-Shaping,
//! Ownership-Verbrauch, Freischaltung -- plus die Knopf-Zugriffe, die dazu
//! gehoeren.
//!
//! WARUM GERADE DIESE SCHICHT ZUERST: sie ist die, die mit jeder neuen
//! Vorregistrierung waechst. Der benannte Nutzniesser ist gemessen, nicht
//! erhofft: v2 aus dem Quellstand zu nehmen kostete am 2026-08-27 rund 2.900
//! Zeilen ueber fuenf Module, weil die Variante durchgefaedelt statt
//! gekapselt war. Ein Term, der hier liegt, ist eine Datei -- und seine
//! Verwerfung eine geloeschte Datei.
//!
//! REINE VERSCHIEBUNG: kein Term ist veraendert, keine Reihenfolge, kein
//! Default. Was vorher privat war, ist jetzt `pub(crate)` -- mehr nicht.

use crate::state::GameState;

// Aus dem Suchmodul: die Bausteine, auf denen die Shaping-Terme rechnen.
// Rust erlaubt die Gegenrichtung ausdruecklich (Module eines Crates duerfen
// sich gegenseitig benutzen) -- anders als bei der Python-Seite in Schritt C,
// wo ein Rueckimport einen echten Zyklus erzeugt haette.
use crate::net_mcts::{floor_penalties, FLOOR_SHAPING_SCALE};

// ── Langreihen-Initiierung (PREREG_long_row_payoff.md par.3/B1) ─────────────

/// Skala fuer das Langreihen-Initiierungs-Additiv. **NICHT von
/// `FLOOR_SHAPING_SCALE`/`VALUE_SCALE` uebernommen** -- siehe
/// `PREREG_floor_shaping_scale.md`: dort ist nachgerechnet, dass ein Nenner
/// 50 fuer einen Zaehler mit kleiner Spanne die `tanh` dekorativ macht (der
/// Term bleibt vollstaendig im linearen Zipfel).
///
/// Hier laeuft der Zaehler nur ueber `[-2, +2]` (Differenz der Zahl
/// begonnener langer Reihen). Nenner 10 legt das maximale `tanh`-Argument auf
/// `0,2` und damit den maximalen Blattwert-Shift bei `w = 0,3` auf `0,059` --
/// dieselbe Groessenordnung wie der Floor-Term, der EINZIGE Blattwert-Term
/// mit nachgewiesener Staerkewirkung (11,25 pp, McNemar p=0,0001). Mit
/// Nenner 50 waere der Shift `0,012` gewesen, also fuenfmal schwaecher.
/// Nutzer-Entscheid 2026-08-24.
pub(crate) const LONG_ROW_INIT_SHAPING_SCALE: f64 = 10.0;

/// Musterreihen-Indizes der langen Reihen. Zentral in `board.rs`, damit das
/// Such-Additiv hier und die Arena-Zaehler (`execution.rs`, `round_end.rs`)
/// nicht auseinanderlaufen koennen: sonst koennte der Mitschrieb eine andere
/// Reihenmenge zaehlen als der Knopf bewegt.
use crate::board::LONG_ROW_INDICES;

/// Zahl der BEGONNENEN langen Musterreihen (mindestens eine Fliese), `0..=2`.
/// **Stufenfunktion am Uebergang 0 -> 1, kein Fuellstands-Anteil** -- das ist
/// der ganze Punkt des Terms (par.2a: die Luecke sitzt im Beginnen, nicht im
/// Fortsetzen).
pub(crate) fn long_rows_started(player: &crate::board::PlayerBoard) -> f64 {
    LONG_ROW_INDICES
        .iter()
        .filter(|&&i| !player.pattern_lines[i].tiles.is_empty())
        .count() as f64
}

/// Ego-perspektivische Differenz begonnener langer Reihen, skaliert --
/// dieselbe Bauform wie `floor_shaping_delta_ego` bei `opp_bias = 1.0`
/// (Nullsummen-Additiv, kein systematischer Versatz auf der Blattwertskala).
pub(crate) fn long_row_init_delta(state: &GameState, ego: usize) -> f64 {
    let own = long_rows_started(&state.players[ego]);
    let opp = long_rows_started(&state.players[1 - ego]);
    (own - opp) / LONG_ROW_INIT_SHAPING_SCALE
}

/// Eskalationsstufe E2 (`evaluations/PREREG_aggression_style_measurement.md`,
/// `MOSAIC_FLOOR_SHAPING_OPP_BIAS`): verallgemeinert `floor_shaping_delta`
/// von der festen Spieler0-minus-Spieler1-Differenz auf eine EGO-
/// perspektivische, asymmetrisch gewichtete Fassung:
/// `delta_ego = (own - opp_bias * opp) / FLOOR_SHAPING_SCALE`, wobei `own`
/// die Floor-Strafsumme von `ego` und `opp` die des jeweils ANDEREN Spielers
/// ist. Vorzeichenkonvention wie beim Bestand: `own`/`mine` = weniger
/// negativ = besser fuer `ego` (die eigene Strafe soll klein sein), `opp`
/// wird mit `opp_bias` skaliert, BEVOR es abgezogen wird -- `opp_bias>1`
/// gewichtet eine hohe GEGNER-Strafe staerker als die eigene, `opp_bias=1`
/// ist exakt die alte, symmetrische Definition (own - opp, ungewichtet).
///
/// Bei `opp_bias == 1.0` liefert dies fuer `ego=0` bit-identisch denselben
/// Wert wie `floor_shaping_delta` (Multiplikation mit exakt `1.0` rundet
/// nie, siehe IEEE754) -- die Aufrufstellen verzweigen trotzdem explizit
/// auf den alten Ausdruck, um jeden Zweifel an Bit-Identitaet auszuschliessen
/// (kein Vertrauen auf `tanh`s exakte Ungeradheit ueber Systemgrenzen).
pub(crate) fn floor_shaping_delta_ego(state: &GameState, ego: usize, opp_bias: f64) -> f64 {
    let (mine, theirs) = floor_penalties(state);
    let (own, opp) = if ego == 0 { (mine, theirs) } else { (theirs, mine) };
    (own - opp_bias * opp) / FLOOR_SHAPING_SCALE
}

// Das Wertungsplatten-Shaping der Differenzform (Task #93, Compile-Toggle
// `plate_shaping`, A/B-Ergebnis p=0.7111 GEGEN Merge) ist am 2026-12-20
// zurueckgebaut (docs/test_review_2026-12-19/dead_arm_removal_plan.md, Schritt 1);
// die Formel steht in der Git-Historie.
