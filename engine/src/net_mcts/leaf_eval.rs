//! Blatt-Auswertung: Netz-Ausgaben zu Gewinnwahrscheinlichkeit, Batching und Priors (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

/// Netz-Value (Tanh, ±1) → Win-Prob [0,1] fuer die perspektivische Blattwert-
/// Skala von `leaf_value` (muss zu `crate::mcts::evaluate`s [0,1]-Skala passen,
/// damit PUCTs Q-Mittelung konsistent bleibt).
pub(super) fn value_to_win_prob(value: &[f32]) -> f64 {
    let v = value.first().copied().unwrap_or(0.0) as f64;
    (v + 1.0) / 2.0
}

/// P(Sieg) eines Netz-Blatts aus Sicht des am Blatt Ziehenden, Quelle des
/// zweiten Wurzelwerts `root_win_p` ([`Node::win_p_leaf`]).
///
/// Zwei Faelle, entschieden an der `value`-Zeile des Netzlesers:
///
/// * Netz MIT Zusatzausgang `value_p` (Margin-Kopf, Ast M V2,
///   `PREREG_entity_search_generations.md` par.4j; Zeile `[value, value_p]`,
///   `net::CoreOutputs::value_p`): `value_p` = P(Sieg) (V_P = P(x > 0) +
///   0,5 P(x = 0)), unabhaengig davon, ob der Export mit Blattwert P oder E[u]
///   gebaut ist. Beim E[u]-Export ist `value` = 2 (0,5 + E[u]) - 1 und KEINE
///   Siegwahrscheinlichkeit; bis 2026-12-02 trug `root_win_p` dort 0,5 + E[u].
/// * Jedes andere Netz (WDL-Kopf, Ausgang `value` = 2 P(Sieg) - 1; Zeile
///   `[value]`): `(value + 1) / 2` wie bisher, bitgleich.
///
/// In beiden Faellen OHNE die Zustands-Korrekturen und die Kalibrierung. Kein
/// Knopf: die Quelle haengt allein daran, ob das Netz `value_p` exportiert, und
/// jedes Bestandsnetz ohne diesen Ausgang (Anker, Tessa, g1) behaelt seinen Wert.
pub(super) fn leaf_win_prob(value: &[f32]) -> f64 {
    match crate::net::value_p_of(value) {
        Some(p) => p as f64,
        None => value_to_win_prob(value),
    }
}

/// Margin-Momente eines Netz-Blatts je Spieler (`Node::margin_leaf`): `m1[p]` =
/// E[x], `m2[p]` = E[x^2], x = Endmargin in Punkten aus Sicht von Spieler `p`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MarginMomentsLeaf {
    pub(crate) m1: [f64; 2],
    pub(crate) m2: [f64; 2],
}

/// (E[x], E[x^2]) einer `value`-Zeile aus Sicht des am Blatt Ziehenden, wenn das
/// Netz `value_m1`/`value_m2` exportiert (`net::value_moments_of`); sonst `None`.
/// Rohe Netzausgaenge, ohne jede Korrektur (wie [`leaf_win_prob`]).
pub(super) fn leaf_margin_moments(value: &[f32]) -> Option<(f64, f64)> {
    crate::net::value_moments_of(value).map(|(m1, m2)| (m1 as f64, m2 as f64))
}

/// Belegung von [`Node::margin_leaf`] an einem Netz-Blatt, gleiche Fallunterscheidung
/// wie `win_p_leaf` (`node_from_net_outputs`):
///
/// * `mover`: Momente des Mover-Passes; `None` (Netz ohne die Ausgaenge) -> kein
///   Beitrag.
/// * `other`: `Some(row)` = Momente des geflippten Passes (Gegner-Zeile); fehlen
///   sie dort, kein Beitrag (kein Mischen zweier Quellen). `None` = ohne
///   geflippten Pass (E1): Gegner aus der Mover-Zeile, E[x] mit negiertem
///   Vorzeichen, E[x^2] derselbe Wert (x des Gegners = -x des Ziehenden).
///
/// Das Ergebnis ist nach Spielerindex geordnet wie `win_p_leaf`.
pub(super) fn net_margin_leaf(
    mover: Option<(f64, f64)>,
    other: Option<Option<(f64, f64)>>,
    current_player: usize,
) -> Option<MarginMomentsLeaf> {
    let (mover_m1, mover_m2) = mover?;
    let (other_m1, other_m2) = match other {
        Some(row) => row?,
        None => (-mover_m1, mover_m2),
    };
    Some(if current_player == 0 {
        MarginMomentsLeaf { m1: [mover_m1, other_m1], m2: [mover_m2, other_m2] }
    } else {
        MarginMomentsLeaf { m1: [other_m1, mover_m1], m2: [other_m2, mover_m2] }
    })
}

/// Bucht den Beitrag eines Blatts in `node` (Backprop-Schritt): mit
/// `margin_leaf` die Momente aus Sicht von `node.player_who_acted` und ein
/// Zaehlerschritt, ohne nichts.
pub(super) fn add_margin_contribution(node: &mut Node, leaf: Option<MarginMomentsLeaf>) {
    if let Some(m) = leaf {
        node.margin_m1_sum += m.m1[node.player_who_acted];
        node.margin_m2_sum += m.m2[node.player_who_acted];
        node.margin_n += 1;
    }
}

/// Wurzelwerte (E[x], E[x^2]) aus Summen und Zaehler der Besuche mit Beitrag;
/// Zaehler 0 -> `None`.
pub(super) fn root_margin_moments(m1_sum: f64, m2_sum: f64, n: u64) -> Option<(f64, f64)> {
    (n > 0).then(|| (m1_sum / n as f64, m2_sum / n as f64))
}

/// KataGo-Stil geblendete Blattbewertung: mischt `value_head`s Sieg-Wahr-
/// scheinlichkeit mit `points_head`s Punktestand-Prognose. `points` nutzt
/// dieselbe Tanh→[0,1]-Skalierung wie `value` (andere Zielformel, gleiche
/// Skala) – bei fehlendem `points`-Kopf (z.B. ältere ONNX-Checkpoints ohne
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
pub(super) fn blended_leaf_win_prob(value: &[f32], points: &[f32], opp_points: &[f32]) -> f64 {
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
pub(super) fn blended_leaf_win_prob_with(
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

/// Verschraenkung (Weg V, `net_batcher.rs`): versucht `feats`s EINZELNE Zeile
/// ueber den fuer `net` registrierten Sammel-Faden auszuwerten (4-Tupel,
/// gleicher Vertrag wie `Net::eval`) statt ueber `Net::eval` direkt. `None`
/// faellt auf den bestehenden synchronen Pfad zurueck (kein registrierter
/// Sammel-Faden fuer dieses Netz -- Knopf aus ODER `ensure_batcher_for` nie
/// aufgerufen -- oder ein Fehler im Rundlauf). Braucht keinen
/// `points_utility_w()`-Wächter wie [`try_batched_pair_ex`] unten: `Net::eval`
/// kennt `opp_points` von vornherein nicht, der Vertrag ist also IMMER
/// deckungsgleich mit dem, was der Sammel-Faden liefert.
pub(super) fn try_batched_single_eval(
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
/// Zweite Haelfte von Review #11: der Waechter prueft `blend_w`, den Wert, mit
/// dem die Suche am Blatt mischt (`points_utility_w()`). Die SearchConfig-freien Aufrufer
/// ([`net_leaf_eval_with`]) mischen immer prozessweit und reichen genau
/// diesen Wert.
#[allow(clippy::type_complexity)]
pub(super) fn try_batched_pair_ex(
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
pub(super) fn batched_pair_allowed(blend_w: f64) -> bool {
    blend_w == 0.0
}

/// Zerlegt die Antwort des Sammel-Faden fuer EIN Mover-/Gegner-Paar in die
/// beiden 6-Tupel, ALLE Spalten unveraendert (Review #11). `None`, wenn nicht
/// genau zwei Zeilen kamen -- der Aufrufer faellt dann auf den synchronen Pfad
/// zurueck (defensiv; `Batcher::eval_rows` liefert bei `Ok` je Eingabezeile
/// genau eine Antwort, `net_batcher.rs::eval_rows`).
#[allow(clippy::type_complexity)]
pub(super) fn split_batched_pair(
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

/// par.12b Stufe 2, Arm S: nullsummen-konsistente Mittelung der zwei Paesse.
/// `mover` = Wert des Ziehenden aus dem Mover-Pass, `other` = Wert des
/// Nicht-Ziehenden aus dem geflippten Pass; Rueckgabe `(m, 1 - m)` mit
/// `m = (mover + 1 - other) / 2`.
pub(crate) fn symmetric_pair(mover: f64, other: f64) -> (f64, f64) {
    let m = 0.5 * (mover + (1.0 - other));
    (m, 1.0 - m)
}

/// Netz-Blattwert für `state`: unabhängige Pro-Spieler-Werte. Das Netz liefert
/// einen EGO-perspektivischen Wert (die Input-Features hängen von
/// `state.current_player` ab, siehe features.rs/state_to_tensor) – für den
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
pub(super) fn note_other_pass() {
    #[cfg(test)]
    OTHER_PASS_CALLS.with(|c| c.set(c.get() + 1));
}

#[cfg(test)]
pub(super) fn take_other_pass_calls() -> u64 {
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
/// Zwischenrunden-Zugwahl (`choose_drafting_action_pruned`) gedacht – dort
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
