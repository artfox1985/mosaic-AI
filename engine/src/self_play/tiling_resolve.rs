//! Auflösung des Tiling-Schritts: Marginale, Wert-Auswahl, Rundenwertung (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Legale Tiling-Aktionen im agent_env-Schema (für `valid_actions` = Trainings-
/// maske): ALLE platzierbaren Steine (jede pending Reihe) + optionale `use_chips`
/// + `end_tiling`. WICHTIG: NICHT auf die oberste Reihe filtern – der DFS-Solver
/// darf jede pending Reihe wählen (Engine erlaubt freie Reihenfolge, bis eine
/// spätere gelegt wird). Ein Top-Reihen-Filter ließe eine vom Solver gewählte
/// Aktion einer anderen Reihe außerhalb der Maske liegen → Policy-Leak →
/// explodierender Policy-Loss im Training.
pub(super) fn tiling_env_actions(state: &GameState, pi: usize) -> Vec<Value> {
    let mut actions = Vec::new();
    let tiling_actions = generate_tiling_actions(state, pi);
    let has_placements = !tiling_actions.is_empty();

    for a in &tiling_actions {
        actions.push(json!({
            "type": "tiling",
            "player": pi,
            "pattern_row": a.pattern_row,
            "slot_row": a.slot_row,
            "slot_col": a.slot_col,
            "space_index": a.space_index,
        }));
    }

    // Chip-Komplettierung: der DFS-Solver kann Chips auch bei noch offenen
    // Platzierungen wählen – daher stets als legale Aktion mitführen (Maske).
    let player = &state.players[pi];
    let tiled_max = player.tiled_max_row;
    for (ri, row) in player.pattern_lines.iter().enumerate() {
        if row.is_complete() || (ri as i32) < tiled_max {
            continue;
        }
        if !can_complete_row_with_chips(player, ri) {
            continue;
        }
        let color = match row.color {
            Some(c) => c,
            None => continue,
        };
        if row_has_open_matching_slot(player, ri, color) {
            actions.push(json!({ "type": "use_chips", "player": pi, "pattern_row": ri }));
        }
    }

    // end_tiling nur, wenn keine zwingende Platzierung offen ist (Engine-Regel).
    if !has_placements {
        actions.push(json!({ "type": "end_tiling" }));
    }
    actions
}

/// Task #20: Netz-Blattwert eines Tiling-ABSCHLUSSES (`TilingOutcome::final_state`)
/// aus Sicht von `pi`, als reine Gewinnwahrscheinlichkeit `(v+1)/2` -- KEIN
/// `points`-Blending wie `net_mcts::blended_leaf_win_prob` (die Messung in
/// `tiling_candidate_spread.json`, auf der `net_tiling_tiebreak`
/// beruht, hat exakt diese Formel benutzt, siehe `tools/tiling_candidate_spread.py`).
///
/// PERSPEKTIVE, verifiziert statt angenommen: `top_k_tilings`/`apply_step`
/// (tiling_solver.rs) klonen den Zustand ohne `current_player` je anzufassen
/// -- `final_state.current_player` bleibt also der `current_player` des
/// UEBERGEBENEN Tiling-Zustands. JEDER Aufrufer von `resolve_tiling_step`
/// (self_play.rs, py.rs) liest `pi` selbst wiederum aus
/// `game.state.current_player` (kein einziger Aufruf mit externem `pi`,
/// siehe alle `resolve_tiling_step(&game.state, pi)`-Stellen) -- `pi` und
/// `final_state.current_player` sind damit strukturell IMMER gleich, ein
/// Spiegeln (`1.0 - wp`) waere hier nie noetig. `debug_assert_eq!` unten haelt
/// diese Annahme wach, `if`-Zweig bleibt als defensive Absicherung, falls ein
/// kuenftiger Aufrufer diese Invariante bricht.
///
/// `pub(crate)`, weil `py.rs::ai_tiling_step` (der echte Netz-Tiling-Zug im
/// Python-Bindungspfad, `PyGame` mit `self.net`) dieselbe Formel braucht --
/// eine zweite, driftende Implementierung waere hier riskanter als eine
/// Modulgrenze zu ueberschreiten.
/// par.8.6: vorhergesagte ENDMARGE (Punkte, ego zu `pi`) am Endzustand eines
/// Tiling-Kandidaten aus Punkte- und Gegnerpunkte-Kopf,
/// `50 * atanh(p_own) - 50 * atanh(p_opp)` (`net_mcts::score_margin_points`,
/// dieselbe Ruecktransformation wie K1). `None` bei einem Netz ohne einen
/// der beiden Koepfe -- dann zaehlt der Term 0 (`adjusted_tiling_score_with_value`).
/// Perspektive: `final_state.current_player == pi` strukturell (siehe
/// `net_tiling_tiebreak_value`), die Koepfe sind also `pi`s eigene.
pub(crate) fn net_tiling_margin_value(net: &Net, final_state: &GameState, pi: usize) -> Option<f64> {
    debug_assert_eq!(final_state.current_player, pi);
    let feats = crate::features::features_for_net(net, final_state);
    let (_logits, _value, _moon, points, opp_points, _own) = net.eval_ex(&feats).ok()?;
    crate::net_mcts::score_margin_points(&points, &opp_points).map(|(m, _)| m)
}

pub(crate) fn net_tiling_tiebreak_value(net: &Net, final_state: &GameState, pi: usize) -> f64 {
    debug_assert_eq!(
        final_state.current_player, pi,
        "final_state.current_player sollte strukturell immer pi sein, siehe Doku"
    );
    let feats = crate::features::features_for_net(net, final_state);
    let (_logits, value, _moon, points) = net
        .eval(&feats)
        .unwrap_or_else(|_| (Vec::new(), vec![0.0], Vec::new(), Vec::new()));
    let v = value.first().copied().unwrap_or(0.0) as f64;
    let wp = (v + 1.0) / 2.0;

    // PUNKTE-KOPF im Tiling-Stichentscheid (Nutzer 2026-08-12: *"der point head
    // sollte hier eigentlich nochmal helfen"*). Default 0,0 = Bestandsverhalten.
    //
    // Vorher wurde `points` hier destrukturiert und WEGGEWORFEN (`_points`) --
    // der Kopf lag an dieser Stelle bereits vor und blieb ungenutzt.
    //
    // WARUM ER HIER PASST, anders als in der Drafting-Blattbewertung: dort ist
    // die Frage "wer gewinnt", und der WDL-Value-Kopf ist deren DIREKTES Ziel --
    // eine Margen-Vorhersage ist dort nur ein Stellvertreter, und gemessen war
    // sie staerkeneutral (372 von 400 Partien anders, Siegquote gleich). Hier
    // lautet die Frage "welche Platzierung bringt mehr ENDPUNKTE", und genau das
    // prognostiziert `points_forecast` (`neural_net.py:525`:
    // `tanh(eigen/SCALE) - EPSILON*tanh(gegner/SCALE)`, also der Endpunktestand).
    // Der Kopf ist zur Frage passend statt Stellvertreter.
    //
    // Skala: `points` ist wie `value` ein tanh-Ausgang in [-1,1], also dieselbe
    // `(x+1)/2`-Abbildung und damit dimensional mischbar.
    let w = tiling_punkte_weight();
    let raw = if w != 0.0 {
        match points.first().copied() {
            Some(p) => {
                let pp = (p as f64 + 1.0) / 2.0;
                (1.0 - w) * wp + w * pp
            }
            // Alt-Checkpoint ohne Punkte-Kopf: stillschweigend auf reines
            // `value` zurueckfallen waere ein blinder Fleck, deshalb einmalig
            // laut. Gleiches Muster wie `warn_missing_opp_head_once` in
            // `net_mcts.rs`.
            None => {
                warn_missing_points_head_once();
                wp
            }
        }
    } else {
        wp
    };
    if final_state.current_player == pi { raw } else { 1.0 - raw }
}

/// Gewicht des Punkte-Kopfes im Tiling-Stichentscheid. Default **0,0** = aus,
/// dann ist der Ausdruck exakt der Bestand (reines `value`).
///
/// Bewusst ein BLEND und kein Ersatz: der Value-Kopf traegt nachgewiesen die
/// Staerke (2x2-Zuordnung, 57,5 % gegen 49,2 %), er soll also nicht verdraengt
/// werden. Gesucht ist der Anteil, mit dem die Punkte-Vorhersage die WAHL
/// zwischen Platzierungen verschiebt, ohne die Bewertung zu ersetzen.
pub(crate) fn tiling_punkte_weight() -> f64 {
    static CELL: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| crate::net_mcts::read_f64_env("MOSAIC_TILING_PUNKTE_W", 0.0))
}

fn warn_missing_points_head_once() {
    static EINMAL: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    EINMAL.get_or_init(|| {
        eprintln!(
            "WARNUNG: MOSAIC_TILING_PUNKTE_W ist gesetzt, aber dieses Modell hat              keinen points-Kopf -- der Tiling-Stichentscheid laeuft auf reinem              value weiter (Bestandsverhalten)."
        );
    });
}

/// Optimaler Tiling-Schritt. Standardpfad: reiner exakter DFS-Solver
/// (`best_first_step_exact`). Während des Tilings werden keine neuen
/// Kuppelplatten gelegt (Regel) -- eine volle Musterreihe ohne bereits
/// belegten passenden Slot bleibt liegen (ggf. später per Strafleiste
/// abgerechnet, siehe `process_unplaceable_rows`), statt am Tiling-Ende
/// künstlich eine neue Platte zu installieren. Gemeinsam genutzt von
/// Self-Play und Arena.
///
/// `net: None` (Heuristik-Spieler / kein Netz geladen) -> exakt das alte
/// Verhalten, `best_first_step_exact_or_valued` faellt sofort darauf zurück.
/// `net: Some(..)` -> Task #20-Stichentscheid IN RUNDEN 2-4 hinter
/// `net_tiling_tiebreak` (siehe dort), sonst ebenfalls unveraendert
/// -- die vollständige Anwendungsbedingung (Toggle + Rundenfenster) lebt
/// zentral in `best_first_step_exact_or_valued`, damit sie nicht an jeder
/// Aufrufstelle erneut dupliziert wird.
/// Ownership-Verbraucher Teil 2 (`PREREG_ownership_consumer.md` §3): die
/// WURZEL-Ownership-Karte des Tiling-Zustands, bereits zu den 36 marginalen
/// Feldwerten verrechnet, oder `None` = Pol aus.
///
/// WOHER DIE WURZELKARTE KOMMT -- geprueft, nicht angenommen. Der Vertrag
/// sagt "liegt nach der Suche vor"; am Code stimmt das NICHT: `net_leaf_eval`
/// (net_mcts.rs) liest die Karte zwar bei jeder Blattauswertung, verbraucht
/// sie aber sofort in `apply_ownership_shaping` und legt sie nirgends ab; es
/// gibt keinen Kanal, der ein Suchergebnis in die Tiling-Phase traegt (die
/// Suche laeuft ohnehin auf DRAFTING-Zustaenden, die Wurzel hier ist ein
/// Tiling-Zustand). Der einzige Netz-Zugang im Tiling-Pfad ist das
/// `net: Option<&Net>` dieses Moduls (self_play.rs) bzw. `self.net`
/// (py.rs::ai_tiling_step).
///
/// Also EIN zusaetzlicher Vorwaertspass je Tiling-Zug, und zwar auf dem
/// WURZEL-Zustand. Die harte Kostenbedingung des Vertrags ("kein Netz-Aufruf
/// je Kandidat") bleibt damit eingehalten -- und die Groessenordnung stimmt:
/// derselbe Zug bezahlt im Bestand bereits bis zu `MAX_TILING_LEAVES` (400)
/// Vorwaertspaesse, sobald der Evaluator aktiv ist (`net_tiling_tiebreak_value`
/// je Kandidat). Bei ausgeschaltetem Knopf faellt auch dieser eine Pass weg.
///
/// Zwei Bremsen VOR dem Netz-Aufruf, beide reine Kostengates:
///   1. `ownership_tiling_weight() == 0` (Default) -> `None`, kein Pass.
///   2. Runde ausserhalb des Plattenzweig-Fensters -> der Solver wuerde die
///      Karte gar nicht lesen. Das Fenster kommt aus
///      `tiling_solver::plate_branch_applies`, damit hier keine zweite,
///      still verstimmbare Kopie von `1..=4` entsteht.
pub(crate) fn ownership_tiling_marginals(
    net: &Net,
    state: &GameState,
    pi: usize,
) -> Option<[f64; crate::scoring::OWNERSHIP_FIELDS]> {
    if crate::tiling_solver::ownership_tiling_weight() == 0.0
        || !crate::tiling_solver::plate_branch_applies(state.round_number)
    {
        return None;
    }
    let feats = crate::features::features_for_net(net, state);
    let (_logits, _value, _moon, _points, _opp, ownership) = net.eval_ex(&feats).ok()?;
    let need = 2 * crate::scoring::OWNERSHIP_FIELDS;
    if ownership.len() < need {
        warn_unusable_ownership_head_once(ownership.len());
        return None;
    }
    // PERSPEKTIVE wie am Blatt (`net_mcts::apply_ownership_shaping_full`):
    // `[0:36]` gehoert `state.current_player`, `[36:72]` dem anderen. `pi` ist
    // hier strukturell `state.current_player` (siehe `net_tiling_tiebreak_value`s
    // Perspektiv-Nachweis), der Zweig bleibt trotzdem defensiv stehen.
    let base = if pi == state.current_player { 0 } else { crate::scoring::OWNERSHIP_FIELDS };
    let mut p_own = [0.0f64; crate::scoring::OWNERSHIP_FIELDS];
    for (f, slot) in p_own.iter_mut().enumerate() {
        *slot = crate::net_mcts::sigmoid(ownership[base + f] as f64);
    }
    Some(crate::tiling_solver::ownership_marginals(
        &state.players[pi],
        &p_own,
        &state.scoring_tile_ids,
    ))
}

/// Laut scheitern statt still nichts tun -- gleiches Muster wie
/// `warn_missing_points_head_once` oben und
/// `net_mcts::warn_ownership_head_unusable_once` am Blatt. Eigene Meldung,
/// weil hier ein ANDERER Knopf gesetzt ist: wer nur den Tiling-Pol angeschaltet
/// hat, soll nicht nach `MOSAIC_OWNERSHIP_W` suchen muessen.
fn warn_unusable_ownership_head_once(len: usize) {
    static EINMAL: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    EINMAL.get_or_init(|| {
        eprintln!(
            "⚠️  MOSAIC_OWNERSHIP_TILING_W ist gesetzt, aber der Ownership-Kopf des geladenen \
             Netzes ist unbrauchbar (Laenge {len}, gebraucht werden mindestens {min} Werte \
             = 2 x 36 Felder). Der Tiling-Ownership-Pol verhaelt sich wie w=0. Diese Meldung \
             erscheint nur einmal je Prozess.",
            min = 2 * crate::scoring::OWNERSHIP_FIELDS
        );
    });
}

pub(crate) fn resolve_tiling_step(state: &GameState, pi: usize, net: Option<&Net>) -> TilingStep {
    resolve_tiling_step_with(state, pi, net, &crate::envelope::EnvelopeTilingParams::OFF)
}

/// Wie [`resolve_tiling_step`], mit ausdruecklichem Knopf `net_tiling_tiebreak`
/// (par.16.10). Der Wrapper oben reicht den Default durch, ist also
/// bitidentisch zum Bestand.
pub(crate) fn resolve_tiling_step_tiebreak(
    state: &GameState,
    pi: usize,
    net: Option<&Net>,
    net_tiling_tiebreak: u32,
) -> TilingStep {
    resolve_tiling_step_with_variant(
        state, pi, net, &crate::envelope::EnvelopeTilingParams::OFF,
        crate::mcts::HeuristicVariant::Hv1, net_tiling_tiebreak,
    )
}

/// Wie [`resolve_tiling_step`], zusaetzlich mit `W_TILE` und Profil der
/// Seite (K3 (d), par.8.3). `envelope_tiling_w == 0.0` ist byte-identisch
/// zum Bestand; die Heuristik-Pfade rufen den Wrapper oben.
pub(crate) fn resolve_tiling_step_with(
    state: &GameState,
    pi: usize,
    net: Option<&Net>,
    envelope: &crate::envelope::EnvelopeTilingParams,
) -> TilingStep {
    resolve_tiling_step_with_variant(
        state, pi, net, envelope, crate::mcts::HeuristicVariant::Hv1,
        crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT,
    )
}

/// Wie [`resolve_tiling_step_with`], mit ausdruecklicher Heuristik-Variante.
///
/// `hv3` routet die Platzierung ZUERST in die Zielzellen der Dreiecks-Huelle
/// (`plate_builder_v3::tiling_preference`) und faellt sonst auf den
/// Bestandspfad durch.
///
/// **Das ist die Haelfte, die ein Bewertungsterm nicht erreichen kann.**
/// `best_first_step_inner` waehlt nach reinen Sofortpunkten
/// (`tiling_solver.rs:49-56`, dort ausdruecklich als Befund vermerkt) und
/// wuerfe jede Draft-seitige Absicht wieder weg. `PREREG_provocation.md` nennt
/// denselben Punkt als Kernbefund: "der Engpass ist die PLATZIERBARKEIT, nicht
/// die Plattenbewertung".
///
/// **Der Anker bleibt unberuehrt:** `Hv1` laeuft Zeile fuer Zeile wie zuvor,
/// und der Vorzug haengt an der VARIANTE statt an
/// `MOSAIC_SPALTENBAU`/`MOSAIC_PLATTENBAU`. Beide Knoepfe sind prozessweit und
/// damit fuer eine Partie hv1 GEGEN hv3 unbrauchbar -- sie gaelten fuer beide
/// Seiten oder fuer keine.
pub(crate) fn resolve_tiling_step_with_variant(
    state: &GameState,
    pi: usize,
    net: Option<&Net>,
    envelope: &crate::envelope::EnvelopeTilingParams,
    variant: crate::mcts::HeuristicVariant,
    net_tiling_tiebreak: u32,
) -> TilingStep {
    if variant.is_hv3() {
        if let Some(step) = crate::plate_builder_v3::tiling_preference(state, pi) {
            return step;
        }
    }
    match net {
        Some(n) => {
            // Ownership-Pol Teil 2: EINMAL je Zug, VOR der Kandidatenschleife.
            let own = ownership_tiling_marginals(n, state, pi);
            let evaluator = |final_state: &GameState| net_tiling_tiebreak_value(n, final_state, pi);
            let margin_evaluator =
                |final_state: &GameState| net_tiling_margin_value(n, final_state, pi);
            best_first_step_exact_or_valued_envelope(
                state, pi, Some(&evaluator), own.as_ref(), envelope, Some(&margin_evaluator),
                net_tiling_tiebreak,
            )
        }
        // Ohne Netz gibt es keine Ownership-Karte -- der Pol ist auf allen
        // Heuristik-Pfaden strukturell aus, nicht nur per Knopf.
        None => best_first_step_exact_or_valued(state, pi, None),
    }
}

// ── Netz-Tiling S0 (PREREG_entity_search_generations.md par.4i) ──────────────

/// Netzwert eines Tiling-Abschlusses fuer S0: Siegwahrscheinlichkeit
/// `(value + 1) / 2` aus Sicht von `pi`. `value` ist der Ausgang namens
/// `value` (K7-Namensleser `CoreOutputs` in `net.rs`); beim WDL-Kopf ist er
/// `2 * softmax(value_wdl_logits)[1] - 1` (`neural_net.py` `Mosaic2DNet.forward`,
/// nativ `entity_infer.rs` `ValueKind`), also ist `(v + 1) / 2` = P(Sieg).
/// Bewusst OHNE den Punkte-Kopf-Blend von [`net_tiling_tiebreak_value`]
/// (`MOSAIC_TILING_PUNKTE_W`): S0 soll den Wertkopf allein pruefen.
///
/// Margin-Kopf (Ast M, Stufe M2, `PREREG_entity_value_target.md` par.4k (6) und
/// "Pflichtpunkte fuer M2"): dort ist `value` = 2 V - 1 mit V nach dem im Netz
/// eingebackenen Blattwert (`margin_leaf_mode`: P(x > 0) oder 0,5 + E[u]), bei A1 aus
/// dem Block der Runde (R1..R4) bzw. dem Hauptausgang (R5); `(v + 1) / 2` ist dann
/// genau V, KEINE Umrechnung in P(Sieg). Das ist dieselbe Groesse, die das Suchblatt
/// liest (`net_mcts.rs` `value_to_win_prob`, vor Kalibrierung und Blend), in tract
/// (der Graph waehlt Block und Blattwert) wie nativ (`entity_infer.rs`
/// `margin_forward`). Test: `entity_infer::tests::s0_reads_the_round_block_of_the_leaf`.
///
/// WELCHER ZUSTAND bewertet wird: das Brett NACH dem eigenen Abschluss, noch in
/// der Tiling-Phase, `current_player == pi`, VOR `EndTiling` (also vor der
/// Abrechnung unplatzierbarer Reihen und der Strafleiste) und, falls `pi`
/// zuerst legt, vor dem Tiling des Gegners. Derselbe Zustand, den der
/// Bestands-Stichentscheid bewertet (`TilingOutcome::final_state`). Warum das
/// fair ist: alle Kandidaten eines Entscheids teilen den Gegner-Teil des
/// Zustands (das Tiling des Gegners haengt nicht vom eigenen Abschluss ab,
/// beide Bretter sind getrennt), verglichen werden also nur Unterschiede des
/// eigenen Abschlusses. Die Abrechnung nach `EndTiling` ist deterministisch und
/// aus dem Brett ablesbar; ihren Preis muss der Wertkopf tragen (das ist Teil
/// dessen, was S0 pruefen soll).
///
/// BEWUSST `value[0]` und NICHT der Margin-Zusatzausgang `value_p` (seit
/// 2026-12-02 als zweiter Wert der `value`-Zeile gelesen, `net::value_p_of`):
/// S0 waehlt mit dem SUCHWERT, beim E[u]-Export also 0,5 + E[u]; nur der zweite
/// Wurzelwert `root_win_p` (`net_mcts::leaf_win_prob`) liest P(Sieg).
pub(crate) fn value_select_win_prob(net: &Net, final_state: &GameState, pi: usize) -> f64 {
    let feats = crate::features::features_for_net(net, final_state);
    let v = match net.eval(&feats) {
        Ok((_logits, value, _moon, _points)) => value.first().copied().unwrap_or(0.0) as f64,
        Err(_) => 0.0,
    };
    let wp = (v + 1.0) / 2.0;
    if final_state.current_player == pi { wp } else { 1.0 - wp }
}

/// Leere S0-Menge (nur unter Budgetbruch denkbar): erst neu aufzaehlen mit dem
/// erhoehten Budget der SR5-Stufen ([`enumerate_completions_escalating`],
/// [`ROUND5_ESCALATION_FACTOR`], [`ROUND5_MAX_ESCALATIONS`]) und dort per Wert
/// waehlen; bleibt auch das leer, den ersten regelgerechten Schritt
/// ([`first_legal_tiling_step`]). Kein Loeser.
pub(super) fn s0_empty_set_step(
    state: &GameState,
    pi: usize,
    evaluator: &dyn Fn(&GameState) -> f64,
    diag: &mut ValueSelectDecision,
) -> TilingStep {
    let (e, _stages) = enumerate_completions_escalating(
        state,
        pi,
        crate::tiling_enumeration::VALUE_SELECT_NODE_BUDGET,
        crate::tiling_enumeration::VALUE_SELECT_MAX_COMPLETIONS,
        ROUND5_ESCALATION_FACTOR,
        ROUND5_MAX_ESCALATIONS,
    );
    if let Some((best, _)) = crate::tiling_enumeration::select_completion_by_value(&e.completions, evaluator) {
        diag.completions = e.completions.len() as u32;
        diag.budget_exhausted = e.budget_exhausted;
        diag.cap_hit = e.cap_hit;
        diag.empty_set_escalated = true;
        diag.holds_usable_chips = holds_usable_chips(&e.completions[best].final_state.players[pi]);
        return e.completions[best].first_step.clone();
    }
    diag.empty_set_first_legal = true;
    first_legal_tiling_step(state, pi)
}

/// Erster regelgerechter Tiling-Schritt von `pi`: die erste Platzierung aus
/// `round_end::generate_tiling_actions`, sonst `End` (ohne offene Platzierung
/// ist Aufhoeren legal, auch mit uebrigen Chips; `tiling_enumeration`,
/// Kopf von `enumerate_tiling_completions`).
pub(super) fn first_legal_tiling_step(state: &GameState, pi: usize) -> TilingStep {
    crate::round_end::generate_tiling_actions(state, pi)
        .into_iter()
        .next()
        .map(TilingStep::Place)
        .unwrap_or(TilingStep::End)
}

/// Zaehler EINES S0-Entscheids (ein Tiling-Schritt der S0-Seite).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ValueSelectDecision {
    /// Zahl der verschiedenen Abschluesse (= Netz-Vorwaertspaesse).
    pub completions: u32,
    pub budget_exhausted: bool,
    pub cap_hit: bool,
    /// Der Bestand (`resolve_tiling_step_with_variant` mit denselben
    /// Seiten-Knoepfen) haette einen anderen ersten Schritt gespielt.
    pub deviates: bool,
    /// ... und S0s gewaehlter Abschluss ist vom Bestandsschritt aus NICHT mehr
    /// erreichbar (echte Abweichung im Ergebnis, nicht nur in der Reihenfolge).
    pub deviates_outcome: bool,
    /// Der gewaehlte Abschluss behaelt mindestens einen Chip, obwohl noch eine
    /// Reihe per Chips komplettierbar und platzierbar waere.
    pub holds_usable_chips: bool,
    /// Die Grundaufzaehlung war leer, erst die erhoehte Stufe fand Abschluesse
    /// ([`s0_empty_set_step`]).
    pub empty_set_escalated: bool,
    /// Auch die erhoehte Stufe war leer: gespielt wurde der erste regelgerechte
    /// Schritt ([`first_legal_tiling_step`]); `completions` bleibt 0.
    pub empty_set_first_legal: bool,
}

/// Der gewaehlte Abschluss behaelt mindestens einen Chip, obwohl noch eine Reihe
/// per Chips komplettierbar und platzierbar waere (Zaehler `holds_usable_chips`).
pub(crate) fn holds_usable_chips(chosen_player: &crate::board::PlayerBoard) -> bool {
    !chosen_player.bonus_chips.is_empty()
        && (0..chosen_player.pattern_lines.len()).any(|ri| {
            let row = &chosen_player.pattern_lines[ri];
            !row.tiles.is_empty()
                && !row.is_complete()
                && (ri as i32) >= chosen_player.tiled_max_row
                && crate::round_end::can_complete_row_with_chips(chosen_player, ri)
                && row.color.is_some_and(|c| crate::round_end::row_has_open_matching_slot(chosen_player, ri, c))
        })
}

/// S0-Entscheid fuer den Tiling-Schritt von `pi` (Runde 1-4, Netzseite):
/// alle Abschluesse aufzaehlen (`tiling_enumeration::enumerate_tiling_completions`),
/// je Abschluss EIN Vorwaertspass ([`value_select_win_prob`]), Wahl des
/// hoechsten Werts, gespielt wird dessen ERSTER Schritt.
///
/// Warum nur der erste Schritt und nicht der ganze Abschluss: die Spielschleife
/// fragt je Tiling-Schritt neu an und haelt zwischen den Schritten keinen
/// Zustand. Die Neuplanung ist konsistent: der gewaehlte Abschluss ist vom
/// Folgezustand aus weiter erreichbar und bekommt denselben Wert (gleiches
/// Brett, gleiche Merkmale), das Maximum ueber die Teilmenge kann ihn also nur
/// bei Gleichstand (erster gefundener gewinnt) oder unter Budgetbruch
/// verlieren. Preis: die Aufzaehlung laeuft je Schritt erneut.
///
/// Ersetzt fuer Runde 1-4 ALLE Zweige von
/// `tiling_solver::best_first_step_exact_or_valued_envelope` (Spaltenbau- und
/// Vorzugs-Routing, Plattengewicht, Huelle, Netz-Stichentscheid). Der Bestand
/// wird nur zum Zaehlen der Abweichung mitgerechnet (`deviates`).
pub(crate) fn resolve_tiling_step_value_select(
    state: &GameState,
    pi: usize,
    net: &Net,
    envelope: &crate::envelope::EnvelopeTilingParams,
    variant: crate::mcts::HeuristicVariant,
    net_tiling_tiebreak: u32,
    compare_stock: bool,
) -> (TilingStep, ValueSelectDecision) {
    let enumeration = crate::tiling_enumeration::enumerate_tiling_completions(state, pi);
    let mut diag = ValueSelectDecision {
        completions: enumeration.completions.len() as u32,
        budget_exhausted: enumeration.budget_exhausted,
        cap_hit: enumeration.cap_hit,
        ..Default::default()
    };
    // Bestand (Loeser) nur noch mit `compare_stock` (Arena), zum Zaehlen der
    // Abweichung; er entscheidet nie. Den frueheren Rueckfall auf den Loeser bei
    // leerer Menge gibt es nicht mehr (`PREREG_entity_net_tiling.md` par.4i-h-4,
    // Nutzer 2026-12-16: *"dann streich den notnagel gleich raus"*; gezaehlt:
    // 0 Einspruenge in 46.258 S0-Schritten), an seiner Stelle steht
    // [`s0_empty_set_step`].
    let stock = || resolve_tiling_step_with_variant(state, pi, Some(net), envelope, variant, net_tiling_tiebreak);
    let evaluator = |s: &GameState| value_select_win_prob(net, s, pi);
    let Some((best, _value)) =
        crate::tiling_enumeration::select_completion_by_value(&enumeration.completions, &evaluator)
    else {
        return (s0_empty_set_step(state, pi, &evaluator, &mut diag), diag);
    };
    if !compare_stock {
        let chosen = &enumeration.completions[best];
        diag.holds_usable_chips = holds_usable_chips(&chosen.final_state.players[pi]);
        return (chosen.first_step.clone(), diag);
    }
    let bestand = stock();
    let chosen = &enumeration.completions[best];
    let step = chosen.first_step.clone();
    diag.holds_usable_chips = holds_usable_chips(&chosen.final_state.players[pi]);
    if step != bestand {
        diag.deviates = true;
        let chosen_key = crate::tiling_enumeration::completion_key(&chosen.final_state, pi);
        let reachable = match &bestand {
            TilingStep::End => crate::tiling_enumeration::completion_key(state, pi) == chosen_key,
            other => {
                let mut next = state.clone();
                let ok = match other {
                    TilingStep::Place(ta) => crate::round_end::execute_full_tiling(&mut next, pi, ta).is_ok(),
                    TilingStep::Chips { row, chips } => apply_bonus_chips_with(&mut next.players[pi], *row, chips),
                    TilingStep::End => unreachable!(),
                };
                ok && crate::tiling_enumeration::enumerate_tiling_completions(&next, pi)
                    .completions
                    .iter()
                    .any(|c| crate::tiling_enumeration::completion_key(&c.final_state, pi) == chosen_key)
            }
        };
        diag.deviates_outcome = !reachable;
    }
    (step, diag)
}
