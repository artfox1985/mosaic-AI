//! Wurzel-Statistiken und Diagnose-Berichte der Suche (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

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
    pub(super) fn to_json(&self) -> Value {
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
pub(super) fn compute_root_value_debug(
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

// ── Wurzelbericht der Arena-Suche (PREREG_entity_g3_experiment_plan.md par.12a) ──

/// Ein Wurzelkandidat im [`RootReport`].
pub(crate) struct RootReportChild {
    pub(crate) action: Action,
    pub(crate) visits: u32,
    /// `value / visits` aus Sicht des an der Wurzel ziehenden Spielers (0 bei unbesucht).
    pub(crate) q: f64,
    /// completed-Q wie im Policy-Ziel (besucht: eigenes Q, unbesucht: `v_mix`).
    pub(crate) completed_q: f64,
    pub(crate) prior: f64,
    /// `true`: Kandidat ist (noch) kein Wurzelkind, `visits` ist 0.
    pub(crate) untried: bool,
}

/// Ergebnis von [`net_search_root_report`].
pub(crate) struct RootReport {
    /// Die Aktion, die [`net_search_drafting_action`] fuer denselben RNG-Zustand waehlt.
    pub(crate) chosen: Option<Action>,
    pub(crate) children: Vec<RootReportChild>,
    pub(crate) root_q: f64,
    pub(crate) root_win_p: f64,
}

/// Dieselbe Suche wie [`net_search_drafting_action`] im Einwelten-Zweig (`k <= 1`):
/// `build_net_tree`, dann `select_final_root_child`, dann `moon_order_post_search`, in
/// DERSELBEN Reihenfolge des RNG-Verbrauchs; zusaetzlich wird der Wurzelbaum gelesen
/// (reines Auslesen, kein RNG). Der Runde-5-Loeser und die ISMCTS-Mehrfachwelt haben
/// keinen einzelnen Baum und sind ein harter Fehler. Aufrufer rechnen `sims` vorher
/// wie `self_play::net_arena_choose_action_with_tree` (Runden-/Knotenart-Sims,
/// `net_effective_sims`).
pub(crate) fn net_search_root_report<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Result<RootReport, String> {
    if state.phase != Phase::Drafting {
        return Err("net_search_root_report: kein Drafting-Zustand".to_string());
    }
    if r5_solver_takes_over(state, search_config) {
        return Err("net_search_root_report: Runde-5-Loeser aktiv (kein Baum)".to_string());
    }
    if num_determinizations() > 1 {
        return Err("net_search_root_report: Mehrfachwelt (ISMCTS) aktiv (kein Einzelbaum)".to_string());
    }
    let nodes = build_net_tree(net, None, state, sims, c_puct, false, rng, None, None, search_config);
    let best = select_final_root_child(&nodes);
    // Ast W (par.4b): dieselben Aufrufe in derselben Reihenfolge wie `net_search_drafting_action`,
    // damit `chosen` und die Wanduhr (Kostensonde fuer W2) die Arena-Suche abbilden. Die Kinder
    // unten bleiben die der Basiswelt. Ohne Feld die Identitaet ohne Zugriff.
    let chosen = match best {
        Some(b) => {
            let b = world_check_active(net, state, &nodes, b, sims, rng, search_config);
            let c = moon_order_post_search(net, None, state, nodes[b].action.clone(), c_puct, rng, search_config);
            world_check_shadow(net, state, &nodes, b, sims, rng, search_config);
            c
        }
        None => None,
    };
    let cq = completed_q_per_candidate(&nodes, 0);
    let mut children = Vec::with_capacity(cq.len());
    for (i, &cid) in nodes[0].children.iter().enumerate() {
        let n = &nodes[cid];
        let Some(a) = n.action.clone() else { continue };
        let q = if n.visits > 0 { n.value / n.visits as f64 } else { 0.0 };
        children.push(RootReportChild { action: a, visits: n.visits, q, completed_q: cq[i].1, prior: cq[i].0, untried: false });
    }
    let n_children = nodes[0].children.len();
    for (i, (act, prior)) in nodes[0].untried.iter().enumerate() {
        children.push(RootReportChild {
            action: act.clone(),
            visits: 0,
            q: 0.0,
            completed_q: cq[n_children + i].1,
            prior: f64::from(*prior),
            untried: true,
        });
    }
    let rv = f64::from(nodes[0].visits.max(1));
    Ok(RootReport { chosen, children, root_q: nodes[0].value / rv, root_win_p: nodes[0].win_p_sum / rv })
}

// ── par.12b Stufe 1 (PREREG_entity_g3_experiment_plan.md): Blattwerte ohne Suche ──────────────

/// Blattwert eines Zustands, GENAU wie ihn die Suche beim Anlegen eines Knotens liest: [`make_node`] selbst
/// (Netz, Blend, Rundenskala `leaf_value_round_scale`, Zustands-Korrekturen der Spec), nicht ein Nachbau.
/// `leaf_value` ist nach Spielerindex geordnet (`[Spieler 0, Spieler 1]`); `raw_value`/`other_raw_value` sind die
/// rohen `value`-Ausgaenge des Mover- und (nur bei zwei Paessen) des geflippten Passes.
fn leaf_node_readout(
    net: &Net,
    cfg: &SearchConfig,
    state: GameState,
    parent_state: Option<&GameState>,
    rng: &mut rand::rngs::StdRng,
) -> (Node, Value) {
    let cp = state.current_player;
    let node = make_node(net, None, state, None, parent_state, None, 0.0, 1 - cp, rng, cfg);
    let js = json!({
        "leaf_value": [node.leaf_value[0], node.leaf_value[1]],
        "raw_value": node.raw_value, "other_raw_value": node.other_raw_value,
    });
    (node, js)
}

/// Spielgroessen eines Zustands fuer M3, aus Sicht des am Zug stehenden (`current_player`).
fn leaf_state_features(state: &GameState) -> Value {
    let cp = state.current_player;
    let tiles_left: usize = state.factories.iter().map(|f| f.sun_tiles.len() + f.moon_stacks.iter().map(Vec::len).sum::<usize>()).sum::<usize>()
        + state.large_factory.sun_tiles.len()
        + state.large_factory.moon_pool.len();
    let side = |p: &crate::board::PlayerBoard| {
        json!({
            "score": p.score, "floor_tiles": p.broken_tiles.len(), "holds_marker": p.holds_first_player_marker,
            "lines_nonempty": p.pattern_lines.iter().filter(|l| !l.is_empty()).count(),
            "lines_complete": p.pattern_lines.iter().filter(|l| l.is_complete()).count(),
        })
    };
    let sub = if state.pending_dome_choice.is_some() {
        "dome_rotation"
    } else if !state.pending_stack_draw.is_empty() {
        "stack_draw"
    } else if state.pending_moon_order.is_some() {
        "moon_order"
    } else if state.pending_return_order.is_some() {
        "return_order"
    } else {
        "none"
    };
    json!({
        "cp": cp, "round": state.round_number, "phase": format!("{:?}", state.phase), "sub": sub,
        "marker_available": state.large_factory.has_first_player_marker, "tiles_left": tiles_left,
        "mover": side(&state.players[cp]), "other": side(&state.players[1 - cp]),
    })
}

/// par.12b Stufe 1: je Drafting-Wurzel der Blattwert der Wurzel und aller Kinder (Zustand nach jeder legalen
/// Aktion, wie `apply_tree_action` der Suche sie anlegt), je in BEIDEN Pass-Modi (`single_pass_other_val` 0 und 1)
/// bei sonst gleicher Spec. Kein Suchlauf, keine Besuche. Kinder mit Zwischenphase (Kuppelrotation, Stapelzug,
/// Mond-/Rueckgabe-Reihenfolge) behalten `current_player`; der Wert bleibt nach Spielerindex geordnet, der
/// Verbraucher liest die Seite des Wurzelziehenden. `chance_edge` markiert Kanten, die die Suche als Zufallsknoten
/// ohne eigenen Netzaufruf fuehrt (Stapel-Ziehen/-Aufhoeren, Sammelkante Platte).
pub(crate) fn leaf_children_report(net: &Net, base: &SearchConfig, state_json: &str, seed: u64) -> Result<Value, String> {
    let parsed: Value = serde_json::from_str(state_json).map_err(|e| format!("state_json: JSON-Parse-Fehler: {e}"))?;
    let state = crate::serialize::json_to_state_exact(&parsed)?;
    if state.phase != Phase::Drafting || state.players.iter().any(|p| p.start_tile_pending) {
        return Err("kein Drafting-Entscheid".to_string());
    }
    let mut cfg_two = *base;
    cfg_two.single_pass_other_val = false;
    let mut cfg_one = *base;
    cfg_one.single_pass_other_val = true;
    let actions = drafting_actions(&state);
    use rand::SeedableRng as _;
    let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
    let (root_two, root_two_js) = leaf_node_readout(net, &cfg_two, state.clone(), None, &mut rng);
    let (_root_one, root_one_js) = leaf_node_readout(net, &cfg_one, state.clone(), None, &mut rng);
    let mut kids = Vec::with_capacity(actions.len());
    for act in &actions {
        let chance = is_dice_chance_edge(std::slice::from_ref(&root_two), 0, act)
            || is_stack_chance_edge(std::slice::from_ref(&root_two), 0, act, &cfg_two);
        let mut g = Game { state: state.clone() };
        if !apply_tree_action(&mut g, act, &cfg_two) {
            kids.push(json!({"action_id": crate::self_play::action_to_id_direct(&state, act), "ok": false}));
            continue;
        }
        let mut child = g.state;
        child.log.clear();
        let feats = leaf_state_features(&child);
        let (_n2, two) = leaf_node_readout(net, &cfg_two, child.clone(), Some(&state), &mut rng);
        let (_n1, one) = leaf_node_readout(net, &cfg_one, child, Some(&state), &mut rng);
        kids.push(json!({
            "action_id": crate::self_play::action_to_id_direct(&state, act),
            "kind": format!("{:?}", act).split('(').next().unwrap_or("").to_string(),
            "chance_edge": chance, "ok": true, "two": two, "one": one, "feat": feats,
        }));
    }
    Ok(json!({
        "round": state.round_number, "mover": state.current_player, "n_actions": actions.len(),
        "two": root_two_js, "one": root_one_js, "feat": leaf_state_features(&state), "children": kids,
    }))
}

/// Wurzelkind-Statistik `(Action, Besuche, Q)` – für Self-Play-Policy-Targets.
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
/// die Self-Play-Aufzeichnung – EIN Baum-Aufbau statt zwei getrennte
/// (`build_net_tree` ist die teure Suche, hier nicht doppelt bezahlt).
/// Rückgabe: (rohe Stats für Zugwahl/Shortlisting, unverändert), (Aktion,
/// completed-Q-Wahrscheinlichkeit) je Kandidat für den Trainings-Policy-
/// Vektor – deckt `children ∪ untried` ab, d.h. ALLE Wurzelaktionen, nicht
/// nur die tatsächlich durchsuchten (unbesuchte bekommen `v_mix` statt
/// Null-Besuch, siehe `completed_q_per_candidate`). Die tatsächlich
/// GESPIELTE Aktion bleibt weiterhin besuchsbasiert (Sequential-Halving-
/// Ergebnis) – nur das aufgezeichnete Trainingsziel ändert sich, siehe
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
    // Duenner Wrapper: derselbe Rumpf, derselbe RNG-Verbrauch; der
    // sechste Wert (Eigenwert-Statistik der Wurzel) wird verworfen. Die
    // oeffentliche Signatur bleibt damit fuer engine/examples und benches gleich.
    let (stats, policy, root_q, root_child_q, root_prior, _own) = net_root_child_stats_policy_prior_and_own(
        net, state, sims, c_puct, add_root_noise, rng, search_config,
    );
    (stats, policy, root_q, root_child_q, root_prior)
}

/// Eigenwert-Statistik der Wurzel fuer den Stichentscheid Modus 2
/// (`self_play::survivor_best_q_index`). `children`: `(Aktion, Besuche, Q_own)`
/// je Wurzelkind in der Reihenfolge von `root_child_stats_from_nodes`,
/// `Q_own = own_value_sum / visits` (Siegwert aus Sicht des Wurzelspielers, 0
/// bei unbesuchten). `n_min`: kleinste Besuchszahl unter den Halving-
/// Ueberlebenden (`Node::halving_min_visits`).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RootOwnStats {
    pub(crate) children: Vec<(Action, u32, f64)>,
    pub(crate) n_min: u32,
}

/// Liest [`RootOwnStats`] aus einem fertigen Baum (reines Auslesen).
pub(super) fn root_own_stats(nodes: &[Node]) -> RootOwnStats {
    let children = nodes[0]
        .children
        .iter()
        .filter_map(|&cid| {
            let n = &nodes[cid];
            let q = if n.visits > 0 { n.own_value_sum / n.visits as f64 } else { 0.0 };
            n.action.clone().map(|a| (a, n.visits, q))
        })
        .collect();
    RootOwnStats { children, n_min: nodes[0].halving_min_visits }
}

/// Wie [`net_root_child_stats_policy_and_prior`], liefert ZUSAETZLICH als
/// sechstes Element die Eigenwert-Statistik der Wurzel ([`RootOwnStats`]) --
/// NUR bei `tau_tiebreak_q == `[`TAU_TIEBREAK_Q_SURVIVORS`] (par.5e1), und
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
    let (out, root_win_p, root_margin) =
        net_root_stats_with_win_p(net, state, sims, c_puct, add_root_noise, rng, search_config);
    LAST_ROOT_WIN_P.with(|c| c.set(root_win_p));
    LAST_ROOT_MARGIN.with(|c| c.set(root_margin));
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
    /// Form-Feld (`PREREG_entity_shared_base_towers.md` par.5d): (E[x], E[x^2])
    /// der Margin-Verteilung an der Wurzel der LETZTEN Suche ueber
    /// [`net_root_child_stats_policy_prior_and_own`], Mittel ueber die Besuche
    /// mit Beitrag (`Node::margin_n`). Gleiche Bauform und Lebensdauer wie
    /// [`LAST_ROOT_WIN_P`]; `None` ohne Beitrag (jedes Bestandsnetz,
    /// Runde-5-Loeser-Zweig).
    static LAST_ROOT_MARGIN: std::cell::Cell<Option<(f64, f64)>> = const { std::cell::Cell::new(None) };
}

/// Liest [`LAST_ROOT_WIN_P`] und setzt ihn zurueck.
pub(crate) fn take_last_root_win_p() -> Option<f64> {
    LAST_ROOT_WIN_P.with(|c| c.take())
}

/// Liest [`LAST_ROOT_MARGIN`] = (`root_margin_mean`, `root_margin_sq_mean`) und
/// setzt ihn zurueck. Abholung wie [`take_last_root_win_p`].
pub(crate) fn take_last_root_margin() -> Option<(f64, f64)> {
    LAST_ROOT_MARGIN.with(|c| c.take())
}

/// Rumpf von [`net_root_child_stats_policy_prior_and_own`], zusaetzlich mit dem
/// zweiten Wurzelwert `root_win_p`: Besuchsmittel von [`Node::win_p_leaf`] an
/// der Wurzel (Einzelbaum `win_p_sum / visits`, Wald Summe/Summe wie `root_q`).
/// Im Runde-5-Loeser-Zweig gibt es keinen Baum; dort ist `root_win_p` =
/// `root_q` (die tanh-Margin-Skala des Loesers, benannte Grenze; in der
/// Linien-Spec spielt das Netz Runde 5, `r5_net_solver` 0).
///
/// Drittes Element (par.5d): (E[x], E[x^2]) an der Wurzel, Summe / Zaehler der
/// Besuche mit Beitrag (Einzelbaum `margin_*_sum / margin_n`, Wald Summe/Summe);
/// `None` bei Zaehler 0 und im Runde-5-Loeser-Zweig (kein Netz-Blatt).
#[allow(clippy::type_complexity)]
pub(super) fn net_root_stats_with_win_p<R: Rng + ?Sized>(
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
    Option<(f64, f64)>,
) {
    if state.phase != Phase::Drafting {
        return ((Vec::new(), Vec::new(), None, Vec::new(), Vec::new(), None), None, None);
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
        // par.5d: kein Baum, kein Netz-Blatt -> keine Margin-Momente.
        return ((stats, policy, root_q, root_child_q, Vec::new(), None), root_q, None);
    }
    let k = num_determinizations();
    if k <= 1 {
        let nodes =
            build_net_tree(net, None, state, sims, c_puct, add_root_noise, rng, None, None, search_config);
        // Blatt-Stichprobe (par.7f Stufe 2): nur bei installiertem und scharfem
        // Sampler; liest den Baum, beruehrt `rng` nicht.
        leaf_sampler_offer_tree(&nodes, search_config.single_pass_other_val);
        let root_visits = nodes[0].visits.max(1) as f64;
        let root_q = Some(nodes[0].value / root_visits);
        let root_win_p = Some(nodes[0].win_p_sum / root_visits);
        let root_margin =
            root_margin_moments(nodes[0].margin_m1_sum, nodes[0].margin_m2_sum, u64::from(nodes[0].margin_n));
        // par.5e1: Modus 2 des tau-Stichentscheids braucht die Halving-
        // Ueberlebenden. Reines Auslesen.
        let own = (search_config.tau_tiebreak_q == TAU_TIEBREAK_Q_SURVIVORS).then(|| root_own_stats(&nodes));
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
            root_margin,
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
    // par.5d: Summe/Summe ueber den Wald wie `root_win_p`, aber durch den Zaehler
    // der Besuche mit Beitrag.
    let (m1_sum, m2_sum, margin_n) = forest.iter().fold((0.0f64, 0.0f64, 0u64), |(a, b, n), nodes| {
        (a + nodes[0].margin_m1_sum, b + nodes[0].margin_m2_sum, n + u64::from(nodes[0].margin_n))
    });
    let root_margin = root_margin_moments(m1_sum, m2_sum, margin_n);
    (
        (
            aggregate_root_child_stats(&forest),
            average_completed_q_policy(&forest),
            root_q,
            average_completed_q_raw(&forest),
            average_root_prior(&forest),
            // Im Wald keine Eigenwert-Statistik (siehe Funktionskommentar).
            None,
        ),
        root_win_p,
        root_margin,
    )
}

/// PREREG_targeted_branching.md par.7: Prior je Wurzelkandidat, GLEICHE
/// Traversierung und Reihenfolge wie [`root_completed_q_policy`] (erst
/// `children` mit ihrem `Node::prior`, dann `untried` mit dem dort
/// gespeicherten Prior) -- 1:1 per Index mit dem Policy-Ziel zippbar. Reines
/// Auslesen, kein Netz-/RNG-Zugriff.
pub(super) fn root_prior_raw(nodes: &[Node]) -> Vec<(Action, f64)> {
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
/// zugehörigen Aktionen der Wurzel – extrahiert aus
/// [`net_root_child_stats_and_policy`] für einen Unit-Test ohne echtes
/// Netz/Suche (siehe Testmodul, hand-gebauter `Node`-Vektor).
pub(super) fn root_completed_q_policy(nodes: &[Node]) -> Vec<(Action, f64)> {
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
pub(super) fn root_completed_q_raw(nodes: &[Node]) -> Vec<(Action, f64)> {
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
pub(super) fn average_completed_q_raw(forest: &[Vec<Node>]) -> Vec<(Action, f64)> {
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

/// Kopfzeilen für ein Netz-PUCT-Log aus State + Analyse (für den geloggten
/// KI-Zug) – Pendant zu `mcts::search_log_header`. Der eigentliche Sim-für-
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
