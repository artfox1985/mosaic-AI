//! Zufallsknoten fuer Wuerfel und Stapel-Ziehen im Suchbaum (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

// ── Klasse W: Zufallsknoten "Platte legen" (PREREG_asymmetric_selfplay.md
// par.3b) ────────────────────────────────────────────────────────────────────
//
// An einem Knoten, an dem die Wuerfel-Seite zieht ([`dome_dice_chance_applies`]),
// stehen alle Plattenaktionen als EINE Kante unter ihrem Stellvertreter
// (`build_untried_actions_dice`, `Node::dice_members`). Die Kante fuehrt auf
// einen Zufallsknoten ([`DiceNodeKind::Chance`]): Zustand des Elternknotens,
// kein Netzaufruf. Jeder Durchgang wuerfelt mit dem Such-RNG des Durchgangs
// ueber `self_play::roll_dome_dice` auf DIESEM Zustand (der determinisierten
// Welt der Suche), fuehrt die Ziehungen aus und setzt den Pin
// (`self_play::apply_dice_roll`, dieselben Teilzuege wie der echte Zug, ohne
// Suche). Gleiche Wuerfe teilen sich einen Ausgangsknoten
// ([`DiceNodeKind::Outcome`]); unter ihm laeuft der normale Baum weiter (der
// Pin laesst nur die Plaetze der Wuerfel-Platte zu, dann die festgenagelte
// Rotation). Der Wert des Zufallsknotens ist `value / visits` ueber alle
// Durchgaenge, also der Besuchsmittelwert ueber die Ausgaenge.

/// Ist `act` an Knoten `nid` die Sammelkante? An einem zusammengefassten
/// Knoten steht genau EINE Plattenaktion in `untried`/`children` -- ihr
/// Stellvertreter.
pub(super) fn is_dice_chance_edge(nodes: &[Node], nid: usize, act: &Action) -> bool {
    nodes[nid].dice_members.is_some() && crate::self_play::is_dome_plate_action(act)
}

/// Haengt den Zufallsknoten der Sammelkante `act` (Prior `prior`) unter
/// `nid` an und gibt seinen Index zurueck. Kein Netzaufruf: Blattwert und
/// Koepfe sind die des Elternknotens (gleicher Zustand); sie werden nie als
/// Backprop-Quelle benutzt (jeder Durchgang endet an einem Ausgang oder
/// darunter), `im_value` ueberschreibt der erste Backprop.
pub(super) fn push_dice_chance_node(nodes: &mut Vec<Node>, nid: usize, act: Action, prior: f32) -> usize {
    crate::profiling::note_gamestate_clone();
    let p = &nodes[nid];
    let node = Node {
        parent: Some(nid),
        children: Vec::new(),
        untried: Vec::new(),
        action: Some(act),
        player_who_acted: p.state.current_player,
        visits: 0,
        value: 0.0,
        prior,
        state: p.state.clone(),
        terminal: false,
        leaf_value: p.leaf_value,
        n_actions: 0,
        points_forecast: p.points_forecast,
        opp_points_forecast: p.opp_points_forecast,
        raw_value: p.raw_value,
        // Kopie wie `raw_value`; Zufallsknoten sind keine Stichproben-Kandidaten.
        other_raw_value: p.other_raw_value,
        im_value: p.leaf_value,
        own_leaf_value: p.own_leaf_value,
        own_value_sum: 0.0,
        win_p_leaf: p.win_p_leaf,
        win_p_sum: 0.0,
        // Wie `win_p_leaf` die Momente des Elternknotens; nie Backprop-Quelle.
        margin_leaf: p.margin_leaf,
        margin_m1_sum: 0.0,
        margin_m2_sum: 0.0,
        margin_n: 0,
        halving_min_visits: 0,
        dice: DiceNodeKind::Chance,
        dice_members: None,
    };
    let cid = nodes.len();
    nodes.push(node);
    nodes[nid].children.push(cid);
    cid
}

/// par.3d: Exponent des Widening am Zufallsknoten. Bei N Durchgaengen hat der
/// Zufallsknoten hoechstens `ceil(N^e)` verschiedene Ausgaenge
/// ([`dice_outcome_limit`]). Mit e = 0 ist das GENAU EIN Ausgang: wer im Baum
/// "Platte legen" waehlt, bekommt einmal eine Platte samt Rotation zugewiesen
/// und waehlt darunter nur noch die Position (Nutzer 2026-10-03: *"so als wuerd
/// ich als spieler eine platte zugewiesen bekommen deren rotation fix ist. ich
/// kann dann nur noch die position waehlen"*). Gemessen tiefer als ohne
/// Wuerfel-Modell und als e = 0,5 (`PREREG_asymmetric_selfplay.md` par.3d).
/// Im Manifest ueber [`DOME_DICE_TREE_RULE`] und
/// `dome_dice_outcome_widening_exponent` gemeldet.
pub const DICE_OUTCOME_WIDENING_EXPONENT: f64 = 0.0;

/// Hoechstzahl verschiedener Ausgaenge bei `n` Durchgaengen (mindestens 1).
pub(crate) fn dice_outcome_limit(n: u32) -> usize {
    ((n.max(1) as f64).powf(DICE_OUTCOME_WIDENING_EXPONENT).ceil() as usize).max(1)
}

/// Welche der beiden par.3b1-Massnahmen im Baum wirken. Produktiv immer
/// beide; nur Tests (Messbericht `dice_tree_depth_report`, Vergleich mit dem
/// Stand von par.3b) schalten sie je Thread ab
/// ([`set_dice_tree_features_for_test`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct DiceTreeFeatures {
    /// Erzwungene Ein-Aktions-Schritte unter dem Pin direkt anwenden.
    pub(crate) forced_steps: bool,
    /// Progressive Widening am Zufallsknoten.
    pub(crate) widening: bool,
}

#[cfg(test)]
thread_local! {
    static DICE_TREE_FEATURES_OVERRIDE: std::cell::Cell<Option<DiceTreeFeatures>> =
        const { std::cell::Cell::new(None) };
}

/// Nur Tests: setzt (oder mit `None` loescht) die Massnahmen fuer DIESEN Thread.
#[cfg(test)]
pub(crate) fn set_dice_tree_features_for_test(f: Option<DiceTreeFeatures>) {
    DICE_TREE_FEATURES_OVERRIDE.with(|c| c.set(f));
}

pub(crate) fn dice_tree_features() -> DiceTreeFeatures {
    #[cfg(test)]
    if let Some(f) = DICE_TREE_FEATURES_OVERRIDE.with(|c| c.get()) {
        return f;
    }
    DiceTreeFeatures { forced_steps: true, widening: true }
}

/// Wendet eine Baumkante an: `apply_drafting`, dann in einer W-Partie
/// (`dome_dice_side` gesetzt) die erzwungenen Ein-Aktions-Schritte unter dem
/// Pin (`self_play::apply_forced_pin_steps`, par.3b1), damit ein W-Plattenzug im
/// Baum nur noch Zufall -> Platz belegt und der Netzaufruf erst am naechsten
/// echten Entscheid faellt. Ohne Wuerfel-Seite exakt `apply_drafting` (Bestand).
pub(super) fn apply_tree_action(g: &mut Game, act: &Action, search_config: &SearchConfig) -> bool {
    if g.apply_drafting(act).is_err() {
        return false;
    }
    if search_config.dome_dice_side.is_some() && dice_tree_features().forced_steps {
        return crate::self_play::apply_forced_pin_steps(g).is_ok();
    }
    true
}

/// Wahl am Zufallsknoten: ein vorhandener Ausgang oder ein neuer Wurf.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum DiceChoice {
    Existing(usize),
    New(crate::self_play::DiceRoll),
}

/// Kern von [`dice_chance_step`] ohne Netzaufruf. Mit Widening: hat der
/// Zufallsknoten schon [`dice_outcome_limit`] (N = Besuche + 1) Ausgaenge, wird
/// ein VORHANDENER Ausgang gewaehlt, proportional zu seinen bisherigen Besuchen
/// (gleichverteilt, solange keiner besucht ist). Sonst (und ohne Widening)
/// wird gewuerfelt; ein Wurf, den es schon gibt, fuehrt auf dessen Ausgang.
/// `None`, wenn der Wuerfel nichts liefert (beide Quellen leer).
pub(super) fn dice_chance_choice<R: Rng + ?Sized>(
    nodes: &[Node],
    cid: usize,
    rng: &mut R,
    widening: bool,
) -> Option<DiceChoice> {
    let children = &nodes[cid].children;
    if widening && !children.is_empty() && children.len() >= dice_outcome_limit(nodes[cid].visits + 1) {
        let total: u64 = children.iter().map(|&o| u64::from(nodes[o].visits)).sum();
        let pick = if total == 0 {
            children[rng.random_range(0..children.len())]
        } else {
            let mut r = rng.random_range(0..total);
            let mut chosen = children[children.len() - 1];
            for &o in children {
                let v = u64::from(nodes[o].visits);
                if r < v {
                    chosen = o;
                    break;
                }
                r -= v;
            }
            chosen
        };
        return Some(DiceChoice::Existing(pick));
    }
    let state = &nodes[cid].state;
    let player = state.current_player;
    // par.5d3 Punkt 2 (`prior_tempered`): dieselbe Quellenregel wie der echte
    // Wuerfel. Die Priors stehen schon im Elternknoten (Sammelkante,
    // `Node::dice_members`, vor dem Masse-Cutoff gesammelt), kein Netzaufruf.
    // Temperatur 0 (Default): `None`, gleichverteilt wie bisher.
    let temp = crate::self_play::dome_dice_prior_temp();
    let weights = if temp > 0.0 {
        nodes[cid]
            .parent
            .and_then(|pid| nodes[pid].dice_members.as_deref())
            .and_then(|members| crate::self_play::tempered_source_weights(state, members, temp))
    } else {
        None
    };
    let roll = crate::self_play::roll_dome_dice(
        state,
        state.extended_action_nodes[player],
        crate::self_play::return_order_random_p(),
        weights.as_deref(),
        rng,
    )?;
    match children.iter().find(|&&o| matches!(&nodes[o].dice, DiceNodeKind::Outcome(r) if *r == roll)) {
        Some(&oid) => Some(DiceChoice::Existing(oid)),
        None => Some(DiceChoice::New(roll)),
    }
}

/// EIN Durchgang durch den Zufallsknoten `cid`: Wahl ueber
/// [`dice_chance_choice`] (Widening, Such-RNG), bei neuem Wurf den Ausgang
/// anlegen (Ziehungen + Pin, erzwungene Schritte, dann EIN Netzaufruf ueber
/// `make_node`). Rueckgabe `(Ausgang, neu angelegt)`, `None`, wenn Wurf oder
/// Ausfuehrung scheitern (laut Bauplan bei offener Pflicht unerreichbar; der
/// Durchgang wird dann wie eine fehlgeschlagene Expansion ohne Backprop
/// verworfen).
pub(super) fn dice_chance_step<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    nodes: &mut Vec<Node>,
    cid: usize,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Option<(usize, bool)> {
    let features = dice_tree_features();
    let roll = match dice_chance_choice(nodes, cid, rng, features.widening)? {
        DiceChoice::Existing(oid) => return Some((oid, false)),
        DiceChoice::New(roll) => roll,
    };
    let player = nodes[cid].state.current_player;
    crate::profiling::note_gamestate_clone();
    let mut g = Game { state: nodes[cid].state.clone() };
    crate::self_play::apply_dice_roll(&mut g, &roll).ok()?;
    if features.forced_steps {
        crate::self_play::apply_forced_pin_steps(&mut g).ok()?;
    }
    let mut child_state = g.state;
    child_state.log.clear();
    let ply = child_ply(nodes, cid, player);
    let mut child = make_node_at(
        net_policy, net_value, child_state, Some(cid), Some(&nodes[cid].state), None, 0.0, player, rng, search_config,
        ply,
    );
    child.dice = DiceNodeKind::Outcome(roll);
    let oid = nodes.len();
    nodes.push(child);
    nodes[cid].children.push(oid);
    Some((oid, true))
}

// ── K6: Zufallsknoten am blinden Ziehen (PREREG_entity_search_generations.md
// par.4, Bauentwurf K6b) ──────────────────────────────────────────────────────
//
// Nur mit `SearchConfig::stack_chance` und nur im Gumbel-Pfad
// (`descend_and_backprop` und Wurzel-`visit_candidate!`; der PUCT-Legacy-Pfad
// legt keine solchen Knoten an). Die Wuerfel-Seite (Klasse W) hat an derselben
// Kante Vorrang ([`is_dice_chance_edge`] wird zuerst geprueft).
//
// (1) Ziehen: der TYP der gezogenen Platte ist beim Ziehen bekannt (oberste
//     Rueckseite oeffentlich). Zufaellig ist der Typ der NEUEN obersten Platte
//     (Spezial/Wild/leer), Gewichte aus den Typzaehlungen des Segments, aus dem
//     sie kommt ([`stack_draw_outcome_weights`]). Auswahl
//     deterministisch-proportional (Ausgang mit groesstem p*(N+1) - n), Wert
//     Summe p*Q ([`rebalance_stack_chance_value`]). Beim Anlegen eines
//     Ausgangs wird aus der Sicht des Ziehenden determinisiert, gezogen und
//     der neue oberste Typ per [`crate::state::condition_top_plate_type`]
//     hergestellt.
// (2) Aufhoeren: je Besuch eine frische Stichprobe der Vorderseiten aus der
//     Sicht des Ziehenden (`determinize_dome_pool(Some(mover))`, eigene Bloecke
//     und K3-bekannte Platten fest), Schluessel = sortierte `tile_id`s. Hoechstens
//     [`STACK_STOP_OUTCOME_CAP`] Ausgaenge; danach wird ein vorhandener Ausgang
//     GLEICHVERTEILT gewaehlt. Das ist dieselbe Verteilung wie "neu ziehen bis
//     zu einem vorhandenen Ausgang": unter der gleichverteilten
//     Determinisierung ist jede typtreue Belegung gleich wahrscheinlich, also
//     auch jede sortierte Belegung (HERLEITUNG: je sortierte Belegung gleich
//     viele Reihenfolgen). Keine Polya-Wiederwahl nach Besuchen. Wert: Summe
//     p*Q mit gleichem p, also das ungewichtete Mittel der Ausgangs-Q.

/// K6: Hoechstzahl der Ausgaenge am Aufhoeren-Zufallsknoten (Entwurf C = 8).
pub const STACK_STOP_OUTCOME_CAP: usize = 8;

pub(super) fn is_stack_chance_kind(kind: &DiceNodeKind) -> bool {
    matches!(kind, DiceNodeKind::StackDrawChance | DiceNodeKind::StackStopChance)
}

/// Ist `act` an Knoten `nid` eine K6-Zufallskante? Ziehen nur bei gesetztem
/// K2-Tor des Ziehenden (sonst sieht er die Vorderseite sofort), Aufhoeren nur,
/// wenn es aus seiner Sicht verdeckte gezogene Platten gibt.
pub(super) fn is_stack_chance_edge(nodes: &[Node], nid: usize, act: &Action, search_config: &SearchConfig) -> bool {
    if !search_config.stack_chance || is_dice_chance_edge(nodes, nid, act) {
        return false;
    }
    let state = &nodes[nid].state;
    let mover = state.current_player;
    match act {
        Action::DrawStackPeek => state.stack_stop_node[mover],
        Action::StopDrawStack => !crate::state::hidden_drawn_positions(state, Some(mover)).is_empty(),
        _ => false,
    }
}

/// Haengt den K6-Zufallsknoten der Kante `act` unter `nid` an (Bauform wie
/// [`push_dice_chance_node`], kein Netzaufruf).
pub(super) fn push_stack_chance_node(nodes: &mut Vec<Node>, nid: usize, act: Action, prior: f32) -> usize {
    let draw = act == Action::DrawStackPeek;
    let kind = if draw { DiceNodeKind::StackDrawChance } else { DiceNodeKind::StackStopChance };
    let root_player = nodes[0].state.current_player;
    let cid = push_dice_chance_node(nodes, nid, act, prior);
    nodes[cid].dice = kind;
    note_stack_chance(root_player, |d| if draw { d.draw_nodes += 1 } else { d.stop_nodes += 1 });
    cid
}

pub(super) fn top_of(state: &GameState) -> StackTop {
    match state.dome_tile_pool.first() {
        None => StackTop::Empty,
        Some(t) if t.is_special_type() => StackTop::Special,
        Some(_) => StackTop::Wild,
    }
}

/// Gewichte der Ausgaenge am Ziehen: Typ der Platte, die nach dem Ziehen der
/// obersten (alter Index 1) oben liegt. Kommt sie aus dem unbekannten Praefix
/// oder einem dem Ziehenden fremden Block, zaehlen die Typen dieses Segments
/// ohne die gezogene Platte (Typ-Multimengen der Segmente sind oeffentlich und
/// bleiben unter jeder Determinisierung erhalten); liegt sie in einem EIGENEN
/// Block, kennt der Ziehende sie (ein Ausgang, p = 1). Leerer Rest: `Empty`.
pub(super) fn stack_draw_outcome_weights(state: &GameState, mover: usize) -> Vec<(StackTop, f64)> {
    let pool = &state.dome_tile_pool;
    if pool.len() <= 1 {
        return vec![(StackTop::Empty, 1.0)];
    }
    let (start, end, known) = if !crate::state::dome_pool_knowledge_enabled() {
        (1, pool.len(), false)
    } else {
        let prefix = state.dome_pool_unknown_prefix_len().min(pool.len());
        if 1 < prefix {
            (1, prefix, false)
        } else {
            let mut seg = (1, pool.len(), false);
            let mut s = prefix;
            for b in &state.dome_pool_known_blocks {
                let e = (s + b.len).min(pool.len());
                if 1 < e {
                    seg = (s.max(1), e, b.returner == mover);
                    break;
                }
                s = e;
            }
            seg
        }
    };
    if known {
        let t = if pool[1].is_special_type() { StackTop::Special } else { StackTop::Wild };
        return vec![(t, 1.0)];
    }
    let n = (end - start) as f64;
    let n_special = pool[start..end].iter().filter(|t| t.is_special_type()).count() as f64;
    let mut out = Vec::with_capacity(2);
    if n_special > 0.0 {
        out.push((StackTop::Special, n_special / n));
    }
    if n - n_special > 0.0 {
        out.push((StackTop::Wild, (n - n_special) / n));
    }
    out
}

/// Gewicht je Kind (Reihenfolge `children`) fuer die Summe p*Q: am Ziehen die
/// Wahrscheinlichkeit des Ausgangstyps, am Aufhoeren 1 (gleich wahrscheinlich).
pub(super) fn stack_chance_child_weights(nodes: &[Node], nid: usize) -> Vec<f64> {
    let weights = if nodes[nid].dice == DiceNodeKind::StackDrawChance {
        stack_draw_outcome_weights(&nodes[nid].state, nodes[nid].state.current_player)
    } else {
        Vec::new()
    };
    nodes[nid]
        .children
        .iter()
        .map(|&c| match &nodes[c].dice {
            DiceNodeKind::StackDrawOutcome(t) => weights.iter().find(|(w, _)| w == t).map(|(_, p)| *p).unwrap_or(0.0),
            _ => 1.0,
        })
        .collect()
}

/// Setzt `value` des Stapel-Zufallsknotens auf `visits * Summe(p*Q) / Summe(p)`
/// ueber die besuchten Ausgaenge (Perspektive wie die Kinder: gleicher
/// `player_who_acted`). Ohne besuchten Ausgang bleibt der Besuchswert stehen.
pub(super) fn rebalance_stack_chance_value(nodes: &mut [Node], nid: usize) {
    let weights = stack_chance_child_weights(nodes, nid);
    let (mut wsum, mut qsum) = (0.0f64, 0.0f64);
    for (k, &c) in nodes[nid].children.iter().enumerate() {
        if nodes[c].visits > 0 && weights[k] > 0.0 {
            wsum += weights[k];
            qsum += weights[k] * nodes[c].value / nodes[c].visits as f64;
        }
    }
    if wsum > 0.0 {
        nodes[nid].value = nodes[nid].visits as f64 * qsum / wsum;
    }
}

/// Legt einen K6-Ausgang an (ein Netzaufruf) und gibt seinen Index zurueck.
#[allow(clippy::too_many_arguments)]
fn push_stack_outcome<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    nodes: &mut Vec<Node>,
    cid: usize,
    child_state: GameState,
    act: Action,
    kind: DiceNodeKind,
    rng: &mut R,
    search_config: &SearchConfig,
) -> usize {
    let mover = nodes[cid].state.current_player;
    let ply = child_ply(nodes, cid, mover);
    let mut child = make_node_at(
        net_policy, net_value, child_state, Some(cid), Some(&nodes[cid].state), Some(act), 0.0, mover, rng,
        search_config, ply,
    );
    child.dice = kind;
    let oid = nodes.len();
    nodes.push(child);
    nodes[cid].children.push(oid);
    oid
}

/// EIN Durchgang durch den K6-Zufallsknoten `cid` (Bauform wie
/// [`dice_chance_step`]): Rueckgabe `(Ausgang, neu angelegt)`, `None`, wenn das
/// Anwenden scheitert (bei einer legalen Kante nicht erwartet; der Durchgang
/// wird dann ohne Backprop verworfen).
pub(super) fn stack_chance_step<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    nodes: &mut Vec<Node>,
    cid: usize,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Option<(usize, bool)> {
    let mover = nodes[cid].state.current_player;
    let root_player = nodes[0].state.current_player;
    if nodes[cid].dice == DiceNodeKind::StackDrawChance {
        note_stack_chance(root_player, |d| d.draw_passes += 1);
        let weights = stack_draw_outcome_weights(&nodes[cid].state, mover);
        let n_next = nodes[cid].visits as f64 + 1.0;
        let child_of = |nodes: &[Node], t: StackTop| {
            nodes[cid].children.iter().copied().find(|&o| nodes[o].dice == DiceNodeKind::StackDrawOutcome(t))
        };
        let mut best: Option<(StackTop, f64)> = None;
        for &(t, p) in &weights {
            let n_t = child_of(nodes, t).map_or(0.0, |o| nodes[o].visits as f64);
            let score = p * n_next - n_t;
            if best.is_none_or(|(_, b)| score > b) {
                best = Some((t, score));
            }
        }
        let want = best?.0;
        if let Some(oid) = child_of(nodes, want) {
            return Some((oid, false));
        }
        crate::profiling::note_gamestate_clone();
        let mut g = Game { state: nodes[cid].state.clone() };
        crate::state::determinize_dome_pool(&mut g.state, Some(mover), rng);
        if !apply_tree_action(&mut g, &Action::DrawStackPeek, search_config) {
            return None;
        }
        if want != StackTop::Empty {
            let seg_end = if !crate::state::dome_pool_knowledge_enabled() {
                g.state.dome_tile_pool.len()
            } else {
                match g.state.dome_pool_unknown_prefix_len() {
                    0 => g.state.dome_pool_known_blocks.first().map_or(g.state.dome_tile_pool.len(), |b| b.len),
                    p => p,
                }
            };
            crate::state::condition_top_plate_type(&mut g.state, want == StackTop::Special, seg_end, rng);
        }
        // Schluessel aus dem tatsaechlichen Zustand (bei konsistenten Gewichten
        // gleich `want`); so kann kein Ausgang einen falschen Typ tragen.
        let got = top_of(&g.state);
        debug_assert_eq!(got, want, "K6: Typ der neuen obersten Platte nicht hergestellt");
        if got != want {
            if let Some(oid) = child_of(nodes, got) {
                return Some((oid, false));
            }
        }
        let mut child_state = g.state;
        child_state.log.clear();
        let oid = push_stack_outcome(
            net_policy,
            net_value,
            nodes,
            cid,
            child_state,
            Action::DrawStackPeek,
            DiceNodeKind::StackDrawOutcome(got),
            rng,
            search_config,
        );
        note_stack_chance(root_player, |d| d.draw_new += 1);
        return Some((oid, true));
    }
    // Aufhoeren.
    note_stack_chance(root_player, |d| d.stop_passes += 1);
    let n_children = nodes[cid].children.len();
    if n_children >= STACK_STOP_OUTCOME_CAP {
        note_stack_chance(root_player, |d| d.stop_cap += 1);
        let pick = nodes[cid].children[rng.random_range(0..n_children)];
        return Some((pick, false));
    }
    crate::profiling::note_gamestate_clone();
    let mut g = Game { state: nodes[cid].state.clone() };
    crate::state::determinize_dome_pool(&mut g.state, Some(mover), rng);
    if !apply_tree_action(&mut g, &Action::StopDrawStack, search_config) {
        return None;
    }
    let mut key: Vec<usize> = g.state.pending_stack_draw.iter().map(|t| t.tile_id).collect();
    key.sort_unstable();
    if let Some(oid) = nodes[cid]
        .children
        .iter()
        .copied()
        .find(|&o| matches!(&nodes[o].dice, DiceNodeKind::StackStopOutcome(k) if *k == key))
    {
        return Some((oid, false));
    }
    let mut child_state = g.state;
    child_state.log.clear();
    let oid = push_stack_outcome(
        net_policy,
        net_value,
        nodes,
        cid,
        child_state,
        Action::StopDrawStack,
        DiceNodeKind::StackStopOutcome(key),
        rng,
        search_config,
    );
    note_stack_chance(root_player, |d| d.stop_new += 1);
    Some((oid, true))
}

/// K6: Zaehler einer Partie je SUCHENDER Seite (Wurzelspieler), ausgegeben als
/// EINE Logzeile `[stack_chance]` je Partie, nur wenn eine Seite das Feld
/// setzt (sonst bleibt das Log bitgleich). Reine Zaehlung ohne Rueckwirkung.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StackChanceDiag {
    pub configured: bool,
    /// Angelegte Zufallsknoten am Ziehen / am Aufhoeren.
    pub draw_nodes: u64,
    pub stop_nodes: u64,
    /// Durchgaenge durch diese Knoten.
    pub draw_passes: u64,
    pub stop_passes: u64,
    /// Neu angelegte Ausgaenge.
    pub draw_new: u64,
    pub stop_new: u64,
    /// Durchgaenge am Aufhoeren mit voller Grenze (vorhandener Ausgang gewaehlt).
    pub stop_cap: u64,
}

thread_local! {
    static STACK_CHANCE_DIAG: std::cell::Cell<[StackChanceDiag; 2]> =
        std::cell::Cell::new([StackChanceDiag::default(); 2]);
}

pub(super) fn note_stack_chance(player: usize, f: impl FnOnce(&mut StackChanceDiag)) {
    if player >= 2 {
        return;
    }
    STACK_CHANCE_DIAG.with(|c| {
        let mut d = c.get();
        f(&mut d[player]);
        c.set(d);
    });
}

/// Liest die K6-Zaehler aus und setzt sie zurueck (Muster [`take_node_sims_diag`]).
pub fn take_stack_chance_diag() -> [StackChanceDiag; 2] {
    STACK_CHANCE_DIAG.with(|c| c.replace([StackChanceDiag::default(); 2]))
}

/// Logzeile `[stack_chance]` einer Partie, `None`, wenn keine Seite
/// `stack_chance` setzt. Je Spieler `cfg`/`base`, dann `dn` (Knoten Ziehen),
/// `dp` (Durchgaenge), `dnew` (neue Ausgaenge), `sn`/`sp`/`snew` dasselbe am
/// Aufhoeren, `scap` (Durchgaenge mit voller Grenze).
pub fn format_stack_chance_line(diag: &[StackChanceDiag; 2]) -> Option<String> {
    if !diag.iter().any(|d| d.configured) {
        return None;
    }
    let side = |d: &StackChanceDiag| {
        format!(
            "{} dn={} dp={} dnew={} sn={} sp={} snew={} scap={}",
            if d.configured { "cfg" } else { "base" },
            d.draw_nodes,
            d.draw_passes,
            d.draw_new,
            d.stop_nodes,
            d.stop_passes,
            d.stop_new,
            d.stop_cap
        )
    };
    Some(format!("[stack_chance] p0 {} | p1 {}", side(&diag[0]), side(&diag[1])))
}

/// Wie ein Wurzel-Eintrag in die nach aussen gegebenen Listen geht (par.3b
/// Punkt 4). Nur die Sammelkante wird aufgeteilt, jeder andere Eintrag bleibt
/// eine Zeile.
#[derive(Clone, Copy)]
pub(super) enum DiceSplit {
    /// Masse (Policy-Ziel): Anteil je ersetzter Aktion = Prior der Aktion /
    /// Summe der Plattenpriors; die Teile summieren zur Masse der Kante.
    ByPrior,
    /// Wert (completed-Q): jede ersetzte Aktion traegt den Wert der Kante.
    Copy,
    /// Prior: jede ersetzte Aktion traegt ihren eigenen Einzelprior.
    OwnPrior,
}

/// Schreibt den Wurzel-Eintrag `(act, value)` nach `out` -- als EINE Zeile,
/// oder, wenn `act` die Sammelkante eines zusammengefassten Knotens ist
/// (`members = Some`), aufgeteilt auf die ersetzten Plattenaktionen nach
/// `split`. Reihenfolge der Teile = `drafting_actions`-Reihenfolge.
pub(super) fn push_dice_split(
    out: &mut Vec<(Action, f64)>,
    members: Option<&[(Action, f32)]>,
    act: &Action,
    value: f64,
    split: DiceSplit,
) {
    match members {
        Some(m) if !m.is_empty() && crate::self_play::is_dome_plate_action(act) => {
            let total: f64 = m.iter().map(|(_, p)| *p as f64).sum();
            for (a, p) in m {
                let v = match split {
                    DiceSplit::ByPrior if total > 0.0 => value * (*p as f64) / total,
                    DiceSplit::ByPrior => value / m.len() as f64,
                    DiceSplit::Copy => value,
                    DiceSplit::OwnPrior => *p as f64,
                };
                out.push((a.clone(), v));
            }
        }
        _ => out.push((act.clone(), value)),
    }
}

/// Form eines Suchbaums fuer den Messbericht zu par.3b (nur Tests): Zahl der
/// Wurzelkanten (`children` + `untried`), Knotentiefe und Halbzugtiefe (Zahl
/// der Spielerwechsel auf dem Pfad, also vollendete Halbzuege) je Knoten,
/// jeweils Maximum und Mittel ueber ALLE Knoten, dazu die Zahl der
/// Zufallsknoten. Die Knotentiefe zaehlt Zufallsknoten und Ausgaenge als
/// eigene Ebenen mit; die Halbzugtiefe ist davon unabhaengig.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DiceTreeShape {
    pub(crate) root_edges: usize,
    pub(crate) nodes: usize,
    pub(crate) chance_nodes: usize,
    pub(crate) max_depth: u32,
    pub(crate) mean_depth: f64,
    pub(crate) max_ply: u32,
    pub(crate) mean_ply: f64,
}

/// Baut einen Gumbel-Baum wie die Self-Play-Suche (ohne Wurzelrauschen) und
/// misst seine Form ([`DiceTreeShape`]). Nur fuer Tests.
#[cfg(test)]
pub(crate) fn dice_tree_shape(net: &Net, state: &GameState, sims: u32, seed: u64, cfg: &SearchConfig) -> DiceTreeShape {
    use rand::SeedableRng;
    let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
    let nodes = build_gumbel_tree_inner(net, None, state, sims, false, &mut rng, None, false, cfg);
    let n = nodes.len();
    let mut depth = vec![0u32; n];
    let mut ply = vec![0u32; n];
    for i in 1..n {
        let p = nodes[i].parent.expect("Nicht-Wurzel hat Eltern");
        debug_assert!(p < i, "Eltern vor Kind angelegt");
        depth[i] = depth[p] + 1;
        ply[i] = ply[p] + u32::from(nodes[i].state.current_player != nodes[p].state.current_player);
    }
    DiceTreeShape {
        root_edges: nodes[0].children.len() + nodes[0].untried.len(),
        nodes: n,
        chance_nodes: nodes.iter().filter(|x| x.dice == DiceNodeKind::Chance).count(),
        max_depth: depth.iter().copied().max().unwrap_or(0),
        mean_depth: depth.iter().map(|&d| d as f64).sum::<f64>() / n as f64,
        max_ply: ply.iter().copied().max().unwrap_or(0),
        mean_ply: ply.iter().map(|&d| d as f64).sum::<f64>() / n as f64,
    }
}
