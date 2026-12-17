//! Boden-Strafen, Rundenschaetzung, Spezialfeld-Freischaltung und Perspektiv-Divergenz (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

/// Exakte, JETZT SCHON feststehende Floor-Straf-Differenz (Spieler0 minus
/// Spieler1) dieser Runde, roh (unskaliert). KEINE Vorhersage – reine
/// State-Funktion (`PlayerBoard::broken_penalty`, board.rs), verfügbar ohne
/// jeden Netz-Forward-Pass. Motivation: `execute_place`/`add_to_penalty`
/// (execution.rs) legen Überlauf-Fliesen zu 100% deterministisch beim
/// Anwenden eines Zugs fest – die resultierende Strafe ist beim Expandieren
/// eines PUCT-Knotens (`apply_drafting` ist da schon gelaufen) bereits exakt
/// bekannt, lange bevor irgendeine Runde endet und offiziell verrechnet wird.
/// Der Value-Head bekommt die rohe Fliesenanzahl zwar als Input-Feature
/// (`features.rs`, `floor_n/4`), muss die NICHTLINEARE, eskalierende
/// Strafskala (`BROKEN_PENALTIES` = -1,-2,-3,-4) aber selbst lernen UND
/// korrekt gegen den unsicheren Rest der Partie abwägen – genau dort ist der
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
/// (`round_end.rs::process_unplaceable_rows`) – komponiert korrekt mit dem
/// MAX_BROKEN-Deckel der ersten Quelle (siehe dortiger Kommentar: selbst der
/// exakte DFS-Solver preist das NICHT ein). Ohne diese zweite Quelle sieht
/// die Korrektur an einem Rundenende-Knoten oft noch 0 Boden, obwohl er beim
/// tatsächlichen Übergang unausweichlich feststeht.
pub(super) fn floor_shaping_delta(state: &GameState) -> f64 {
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
pub(super) fn record_perspective_divergence(round: u32, mover_val: f64, other_val: f64) {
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
