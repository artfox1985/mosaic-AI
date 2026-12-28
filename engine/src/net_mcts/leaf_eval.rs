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
    let (mover_val, other_val) = if single_pass {
        // Task #81: Batch=1 (ein einzelner Forward-Pass) -- fuer die Amdahl-
        // Aufteilung des geplanten GPU-Batchers (Task #82).
        // Task #28: `eval_ex` statt `eval` -- liest zusaetzlich den optionalen
        // `opp_points`-Kopf (leerer Vec bei jedem Netz ohne den Kopf, siehe
        // `net.rs::eval_ex`-Doku), sonst BYTE-IDENTISCH (gleiche Extraktion
        // der ersten vier Ausgaben).
        let (_logits, value, _moon, points, opp_points, _ownership) =
            crate::profiling::timed_net_eval(1, || {
                net.eval_ex(&feats).unwrap_or_else(|_| {
                    note_net_eval_failure(); // A1
                    (vec![0.0; NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new())
                })
            });
        let mv = blended_leaf_win_prob(&value, &points, &opp_points);
        (mv, 1.0 - mv)
    } else {
        crate::profiling::note_gamestate_clone();
        note_other_pass();
        let mut flipped = state.clone();
        flipped.current_player = 1 - state.current_player;
        let other_feats = crate::features::features_for_net_other_view(net, &flipped);
        // Task #81: Batch=2 (`eval_pair` buendelt Mover+Gegner-Pass). Task #28:
        // `eval_pair_ex` (siehe Kommentar oben zu `eval_ex`).
        let (
            (_logits, value, _moon, points, opp_points, _ownership),
            (_o_logits, o_value, _o_moon, o_points, o_opp_points, _o_ownership),
        ) = crate::profiling::timed_net_eval(2, || {
            net.eval_pair_ex(&feats, &other_feats).unwrap_or_else(|_| {
                note_net_eval_failure(); // A1
                (
                    (vec![0.0; NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()),
                    (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()),
                )
            })
        });
        (
            blended_leaf_win_prob(&value, &points, &opp_points),
            blended_leaf_win_prob(&o_value, &o_points, &o_opp_points),
        )
    };
    if !single_pass {
        record_perspective_divergence(state.round_number, mover_val, other_val);
    }
    let raw = if state.current_player == 0 { [mover_val, other_val] } else { [other_val, mover_val] };
    raw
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
    // Task #81: Batch=1.
    let (logits, _value, moon, _points) = crate::profiling::timed_net_eval(1, || {
        net.eval(&feats).unwrap_or_else(|_| {
            note_net_eval_failure(); // A1
            (vec![0.0; NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new())
        })
    });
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
    build_untried_actions(state, &logits, &moon_scores, skip_cutoff).0
}
