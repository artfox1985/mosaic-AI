//! Suche der Startplatzierung (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

// ── Startsetzung der Kuppelplatte als SUCHENTSCHEID ──────────────────────────
//
// `PREREG_start_dome_choice.md` par.9c (Nutzer-Entscheid 2026-09-12): *"im
// arena spiel wuerd ich die entscheidung der einhuellenden bzw. der suche
// ueberlassen. aehnlich wie die kuppelplatten bereits heute selektiert und
// gelegt werden."*
//
// Bis dahin legte AUSNAHMSLOS jeder Spielpfad die Startkuppel per Handregel
// `self_play::choose_start_placement` (Farbzaehler der Sonnenfelder plus
// Eckbonus; Spezialfelder mit 0,0 bewertet, self_play.rs:1199) -- und das
// Policy-Ziel des Self-Play-Records war ein One-Hot auf genau diesen Griff.
// Mit `MOSAIC_START_BY_SEARCH=1` (bzw. Spec-Feld `start_by_search`) wird die
// Setzung zu dem, was jede andere Kuppelplatzierung schon ist: Wurzel =
// Zustand vor der Setzung, Kinder = die legalen Start-Aktionen, Prior aus dem
// Policy-Kopf, Blatt = Netzwert samt Einhuellenden-Verschiebung (K3/K4/
// Floor/Plate-Shaping -- alles, was `make_node` ohnehin rechnet).
//
// DREI Eigenschaften, die beim Aendern zu halten sind:
//
//  1. **Knopf 0 ist bitidentisch.** Kein Aufruf dieser Funktion, kein
//     Netz-Forward, keine Zufallszahl. Die Umschaltung liegt bei den
//     Aufrufern (`self_play.rs`, `referee.rs`, `py.rs`), nicht hier.
//  2. **Heuristik-Seiten sind ausgenommen**, auch bei Knopf 1: der Elo-Anker
//     ist eine Heuristik, und ein Anker, der sich bewegt, ist keiner
//     (CLAUDE.md, Anker-Invarianz).
//  3. **`NUM_ACTIONS` bleibt unberuehrt** (damals 406, seit Weg A/R3 414). Die
//     Startaktionen bekommen KEINE neuen
//     IDs; sie leihen sich die beiden Familien, die der Policy-Kopf fuer die
//     zweistufige Kuppelwahl im Drafting schon hat (Slot 328..354, Rotation
//     391..394). Damit bleibt auch der Vertragshash unveraendert.

/// Ein Kandidat der Startsetzungs-Suche (eine legale Startsetzung samt
/// Suchstatistik). `visits`/`q` sind nach der Suche gefuellt, `q` aus Sicht
/// des setzenden Spielers `pi`.
#[derive(Clone, Copy, Debug)]
pub struct StartPlacementCandidate {
    pub tile_id: usize,
    pub display_index: usize,
    pub slot_row: usize,
    pub slot_col: usize,
    pub rotation: u32,
    /// Prior aus dem Policy-Kopf (siehe [`start_placement_priors`]), ueber
    /// alle Kandidaten auf 1 normiert.
    pub prior: f32,
    /// Besuche dieses Wurzelkindes; `0` = nie expandiert (ausserhalb der
    /// Gumbel-Top-m-Auslese).
    pub visits: u32,
    /// Mittlerer Suchwert aus Sicht von `pi`; `0.0`, wenn nie besucht.
    pub q: f64,
}

/// Ergebnis von [`search_start_placement`]: alle legalen Kandidaten (in der
/// Reihenfolge von `self_play::start_placement_kandidaten`) plus der Index des
/// gewaehlten. Die Besuchsverteilung ueber `candidates` ist das Policy-Ziel
/// des Self-Play-Records (par.9c).
#[derive(Clone, Debug)]
pub struct StartPlacementSearch {
    pub candidates: Vec<StartPlacementCandidate>,
    pub chosen: usize,
}

impl StartPlacementSearch {
    /// Die gewaehlte Setzung als `(tile_id, slot_row, slot_col, rotation)` --
    /// dieselbe Tupelform, die `self_play::choose_start_placement` liefert,
    /// damit die Aufrufstellen austauschbar bleiben.
    pub fn chosen_placement(&self) -> (usize, usize, usize, u32) {
        let k = self.candidates[self.chosen];
        (k.tile_id, k.slot_row, k.slot_col, k.rotation)
    }

    /// Summe der Besuche ueber alle Kandidaten (Nenner des Policy-Ziels).
    pub fn total_visits(&self) -> u32 {
        self.candidates.iter().map(|k| k.visits).sum()
    }
}

/// Aktions-ID der SLOT-Haelfte einer Startsetzung im 406er-Raum -- dieselbe
/// Familie wie `choose_dome_slot` (`features.rs::action_to_id`: 328..354 =
/// 3 Auslageplaetze x 9 Slots).
///
/// WARUM NICHT der Record-Schluessel `"type": "dome"`: bis zum 2026-09-12 traf
/// `"dome"` in `features.rs::action_to_id` (und im Python-Spiegel
/// `engine/py/neural_net.py::action_to_id`) KEINEN Zweig und fiel auf den
/// Fallback `405` -- alle bis zu 108 Startkandidaten haetten dieselbe ID
/// bekommen, und `405` ist ausserdem die ID von `dome_stack_peek`. Seit dem
/// Waechter vom 2026-09-12 hat `"dome"` einen expliziten Zweig mit GENAU
/// dieser ID-Bildung; die zweistufige Kuppel-Kodierung bleibt trotzdem die
/// Form des Such-Records, weil der Policy-Kopf sie ohnehin kennt.
///
/// Der Paritaetstest gegen `action_to_id` steht im Testmodul
/// (`start_action_ids_match_action_to_id`).
pub(super) fn start_slot_action_id(display_index: usize, slot_row: usize, slot_col: usize) -> usize {
    328 + display_index * 9 + slot_row * 3 + slot_col
}

/// Aktions-ID der ROTATIONS-Haelfte einer Startsetzung (391..394, Familie
/// `choose_dome_rotation`) -- siehe [`start_slot_action_id`].
pub(super) fn start_rotation_action_id(rotation: u32) -> usize {
    391 + ((rotation / 90).min(3)) as usize
}

/// Priors der Startkandidaten aus EINEM Forward-Pass auf dem Wurzelzustand.
///
/// Faktorisiert wie im Drafting: maskierte Softmax getrennt ueber die beiden
/// ID-Familien (Slot, Rotation), Prior = Produkt, danach auf 1 normiert.
/// Dieselbe Bauform wie `build_untried_actions` (maskierte Softmax NUR ueber
/// die EINDEUTIGEN legalen IDs, exakt wie das Training mit maskiertem
/// log_softmax). Faellt der Netz-Aufruf durch, wird gleichverteilt -- die
/// Suche laeuft dann ohne Prior-Information weiter, statt auszusteigen.
///
/// PERSPEKTIVE (Korrektur K1, `PREREG_entity_search_generations.md` par.3):
/// die Merkmale kommen aus der Ego-Sicht des SETZENDEN Spielers `pi`
/// ([`start_placement_ego_state`]). Bei der ersten Setzung legt der
/// NICHT-Starter (`game.rs::apply_start_placement` erzwingt die Reihenfolge),
/// waehrend `state.current_player` noch der Startspieler ist; bis zum
/// 2026-11-30 las der Prior deshalb die Sicht des GEGNERS. Der Record dreht
/// im selben Zug mit (`self_play.rs::start_placement_step`: `player` = `pi`,
/// Zustand aus derselben Ego-Sicht), Prior und Ziel liegen weiter im SELBEN
/// Bezugsrahmen. Setzt der Startspieler (`pi == current_player`), ist die
/// Ego-Sicht der unveraenderte Zustand, Bestand byte-gleich. Der BLATTWERT
/// ist davon unberuehrt -- `leaf_value` ist je Spieler indiziert, die Suche
/// liest `leaf_value[pi]`.
pub(super) fn start_placement_priors(
    net: &Net,
    state: &GameState,
    pi: usize,
    candidates: &[StartPlacementCandidate],
) -> Vec<f32> {
    let ego = start_placement_ego_state(state, pi);
    start_placement_priors_from_ego(net, &ego, candidates)
}

/// Ego-Sicht des setzenden Spielers `pi` fuer jede Netz-Auswertung der
/// Startsetzung: `current_player = pi`, sonst unveraendert. Dieselbe Bauform
/// wie `batch_env.rs::write_observation` ("Startsetzung des
/// Nicht-Startspielers: Ego-Sicht des Setzenden"). Nur zum LESEN gedacht:
/// der Zustand ist eine Sicht, kein spielbarer Zustand (mit
/// `current_player = Nicht-Starter` drehte `apply_start_placement` die
/// Reihenfolge um). Bei `pi == current_player` keine Kopie.
pub(crate) fn start_placement_ego_state(state: &GameState, pi: usize) -> std::borrow::Cow<'_, GameState> {
    if state.current_player == pi {
        std::borrow::Cow::Borrowed(state)
    } else {
        let mut ego = state.clone();
        ego.current_player = pi;
        std::borrow::Cow::Owned(ego)
    }
}

/// Rumpf von [`start_placement_priors`] auf einem Zustand, der BEREITS die
/// Ego-Sicht des Setzenden ist.
pub(super) fn start_placement_priors_from_ego(
    net: &Net,
    state: &GameState,
    candidates: &[StartPlacementCandidate],
) -> Vec<f32> {
    let n = candidates.len();
    let uniform = vec![1.0f32 / (n.max(1) as f32); n];
    if n == 0 {
        return uniform;
    }
    let feats = crate::features::features_for_net(net, state);
    let logits = match net.eval_ex(&feats) {
        Ok((logits, _value, _moon, _points, _opp, _own)) => logits,
        Err(_) => {
            note_net_eval_failure(); // A1
            return uniform;
        }
    };

    let mut slot_ids: Vec<usize> = candidates
        .iter()
        .map(|k| start_slot_action_id(k.display_index, k.slot_row, k.slot_col))
        .collect();
    slot_ids.sort_unstable();
    slot_ids.dedup();
    let slot_logits: Vec<f32> =
        slot_ids.iter().map(|&id| logits.get(id).copied().unwrap_or(f32::NEG_INFINITY)).collect();
    let p_slot: HashMap<usize, f32> = slot_ids.into_iter().zip(softmax(&slot_logits)).collect();

    let mut rot_ids: Vec<usize> =
        candidates.iter().map(|k| start_rotation_action_id(k.rotation)).collect();
    rot_ids.sort_unstable();
    rot_ids.dedup();
    let rot_logits: Vec<f32> =
        rot_ids.iter().map(|&id| logits.get(id).copied().unwrap_or(f32::NEG_INFINITY)).collect();
    let p_rot: HashMap<usize, f32> = rot_ids.into_iter().zip(softmax(&rot_logits)).collect();

    let mut out: Vec<f32> = candidates
        .iter()
        .map(|k| {
            let s = *p_slot
                .get(&start_slot_action_id(k.display_index, k.slot_row, k.slot_col))
                .unwrap_or(&0.0);
            let r = *p_rot.get(&start_rotation_action_id(k.rotation)).unwrap_or(&0.0);
            s * r
        })
        .collect();
    let sum: f32 = out.iter().sum();
    if sum > 0.0 && sum.is_finite() {
        for v in out.iter_mut() {
            *v /= sum;
        }
        out
    } else {
        uniform
    }
}

/// Sucht die Startsetzung des Spielers `pi` (`PREREG_start_dome_choice.md`
/// par.9c). `None`, wenn `pi` gar keine Startsetzung aussteht oder es keinen
/// legalen Kandidaten gibt -- dann bleibt der Aufrufer beim Bestandspfad.
///
/// ABLAUF, Stueck fuer Stueck dieselbe Maschinerie wie an jeder anderen
/// Wurzel (`build_gumbel_tree_inner`), nur mit Startsetzungen statt
/// Drafting-Aktionen als Wurzelkindern:
///
///  1. Verdeckte Information wird EINMAL determinisiert, aus der Sicht von
///     `pi` (nicht `current_player`, siehe
///     [`determinize_hidden_information_for`]). Das ist keine Kosmetik:
///     `apply_start_placement` zieht die Luecke im Display vom Kuppelstapel
///     nach -- ohne Determinisierung saehe die Suche die echte, verdeckte
///     Nachziehplatte.
///  2. Kandidaten = `self_play::start_placement_kandidaten` (bis zu
///     3 Platten x 9 Slots x 4 Rotationen = 108), Prior aus EINEM
///     Forward-Pass ([`start_placement_priors`]).
///  3. Gumbel-Top-m + Sequential Halving wie im Drafting: nur
///     `gumbel_top_m_for_budget(sims)` (4..16) Kandidaten werden ueberhaupt
///     expandiert. KOSTEN damit: 1 Forward-Pass fuer die Priors plus `sims`
///     Simulationen -- also rund EIN Drafting-Zug je Partie und Seite, nicht
///     108 Netzaufrufe.
///  4. Ein Wurzelkind entsteht, indem die Setzung angewandt wird; steht dann
///     noch die Setzung des GEGNERS aus (`pi` ist der Nicht-Starter), loest
///     sie im Baum die HANDREGEL auf -- **benannte Modellannahme**: gemessen
///     wird "wie gut ist meine Setzung, wenn der Gegner wie die Handregel
///     legt", nicht "gegen die beste Gegensetzung". Danach ist der Zustand in
///     der Drafting-Phase und die Suche laeuft als GEWOEHNLICHE
///     Drafting-Suche weiter ([`descend_and_backprop`]).
///  5. Finale Wahl = meistbesuchtes Wurzelkind, Gleichstand per
///     `ln(prior) + sigma(Q)` -- dieselbe Regel wie
///     [`gumbel_final_root_action`].
///
/// K1 (`score_utility_root_margin`) bleibt in dieser Suche AUS: die Wurzel
/// ist kein `make_node`-Knoten und hat deshalb keinen eigenen
/// Punkte-Forecast, um den re-zentriert werden koennte. Vor dem ersten Zug
/// gibt es auch keine Marge, die man re-zentrieren wollte. Bewusst so, nicht
/// vergessen.
///
/// `add_root_noise` zieht die Gumbel-Werte (Self-Play-Exploration); die
/// Arena-Pfade rufen mit `false` und sind damit deterministisch bei festem
/// Seed.
pub fn search_start_placement<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    pi: usize,
    base_sims: u32,
    add_root_noise: bool,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Option<StartPlacementSearch> {
    if !state.players.get(pi).map(|p| p.start_tile_pending).unwrap_or(false) {
        return None;
    }
    let raw = crate::self_play::start_placement_kandidaten(state, pi);
    if raw.is_empty() {
        return None;
    }
    // par.4d (Ast R): die Startsetzung sucht mit dem Wert von Runde 1, wenn die
    // Seite `round_net_sims` setzt; sonst `base_sims` (Bestand).
    let base_sims = start_placement_base_sims(base_sims, search_config);

    let mut root_state = state.clone();
    root_state.log.clear();
    if DETERMINIZE_ROOT_HIDDEN_INFO {
        determinize_hidden_information_for(&mut root_state, pi, rng);
    }
    // Variante B (par.9): der Pro-Suche-Kontext gehoert AUCH hierher -- unter
    // einer Startsetzung laeuft die Suche als gewoehnliche Drafting-Suche weiter
    // (`descend_and_backprop`) und kann das Rundenende von Runde 1 erreichen.
    // Betrachter ist `pi`, nicht `current_player` (dieselbe Begruendung wie bei
    // `determinize_hidden_information_for` darueber). Bei Knopf 0 Identitaet
    // ohne RNG-Verbrauch.
    let leaf_config = with_round_transition_leaf_context(search_config, pi, rng);
    let search_config = &leaf_config;
    // par.4i-d ST: Besitzer = der setzende Spieler; bei Knopf aus Identitaet.
    let tiling_leaf_config = with_tiling_leaf_context(search_config, pi, root_state.round_number);
    let search_config = &tiling_leaf_config;

    let mut candidates: Vec<StartPlacementCandidate> = raw
        .iter()
        .map(|&(_score, tile_id, r, c, rot)| {
            let d = root_state
                .dome_display
                .iter()
                .position(|t| t.tile_id == tile_id)
                .unwrap_or(0);
            StartPlacementCandidate {
                tile_id,
                display_index: d,
                slot_row: r,
                slot_col: c,
                rotation: rot,
                prior: 0.0,
                visits: 0,
                q: 0.0,
            }
        })
        .collect();
    let priors = start_placement_priors(net, &root_state, pi, &candidates);
    for (k, p) in candidates.iter_mut().zip(priors.into_iter()) {
        k.prior = p;
    }

    let sims = net_effective_sims(base_sims, candidates.len());

    // Wurzelknoten VON HAND, nicht per `make_node`: der Wurzelzustand ist
    // keine Drafting-Stellung (`start_tile_pending`), `build_untried_actions`
    // haette dort nichts zu tun, und `make_node` wuerde ihn wegen
    // `phase != Drafting`-Logik ohnehin anders behandeln. `terminal: false`
    // und `untried: []` sind der Punkt: die Deszension geht IMMER ueber
    // `children`, nie ueber eine Expansion an der Wurzel.
    let mut nodes: Vec<Node> = vec![Node {
        parent: None,
        children: Vec::new(),
        untried: Vec::new(),
        action: None,
        player_who_acted: pi,
        visits: 0,
        value: 0.0,
        prior: 0.0,
        state: root_state.clone(),
        terminal: false,
        leaf_value: [0.5, 0.5],
        n_actions: candidates.len(),
        points_forecast: None,
        opp_points_forecast: None,
        raw_value: None,
        other_raw_value: None,
        im_value: [0.5, 0.5],
        // Wurzel von Hand, dieselben Startwerte wie `leaf_value`.
        own_leaf_value: [0.5, 0.5],
        own_value_sum: 0.0,
        win_p_leaf: [0.5, 0.5],
        win_p_sum: 0.0,
        // Kein Netzaufruf an dieser Wurzel: keine Margin-Momente.
        margin_leaf: None,
        margin_m1_sum: 0.0,
        margin_m2_sum: 0.0,
        margin_n: 0,
        halving_min_visits: 0,
        dice: DiceNodeKind::Decision,
        dice_members: None,
    }];
    let mut candidate_node: Vec<Option<usize>> = vec![None; candidates.len()];

    // Expandiert (falls noetig) und simuliert EINEN weiteren Besuch fuer
    // Kandidat `ci`. Muster `build_gumbel_tree_inner::visit_candidate!` --
    // Unterschied nur in der Anwendung (`apply_start_placement` statt
    // `apply_drafting`) und in der Aufloesung der zweiten Startsetzung.
    macro_rules! visit_start_candidate {
        ($ci:expr) => {{
            let ci = $ci;
            match candidate_node[ci] {
                Some(cid) => descend_and_backprop(net, None, &mut nodes, cid, rng, search_config),
                None => {
                    let k = candidates[ci];
                    crate::profiling::note_gamestate_clone();
                    let mut child_state = root_state.clone();
                    let applied = crate::game::apply_start_placement(
                        &mut child_state, pi, k.tile_id, k.slot_row, k.slot_col, k.rotation,
                    )
                    .is_ok();
                    if applied {
                        // par.9c Punkt 4: die zweite ausstehende Setzung
                        // (Gegner) loest die HANDREGEL auf -- benannte
                        // Modellannahme, siehe Funktionskommentar.
                        let opp = 1 - pi;
                        if child_state.players[opp].start_tile_pending {
                            if let Some((t, r, c, rot)) =
                                crate::self_play::choose_start_placement(&child_state, opp)
                            {
                                let _ = crate::game::apply_start_placement(
                                    &mut child_state, opp, t, r, c, rot,
                                );
                            }
                        }
                        child_state.log.clear();
                        let child = make_node(
                            net, None, child_state, Some(0), None, None, k.prior, pi, rng,
                            search_config,
                        );
                        let cid = nodes.len();
                        nodes.push(child);
                        nodes[0].children.push(cid);
                        candidate_node[ci] = Some(cid);
                        backprop_path(&mut nodes, cid);
                    }
                    // Fehlgeschlagene Anwendung: `candidate_node[ci]` bleibt
                    // `None`, der Kandidat faellt bei der naechsten Rangfolge
                    // mit Q=0 heraus (gleiche Behandlung wie im Drafting).
                }
            }
        }};
    }

    // Gumbel-Top-m an der Wurzel (§1 wie im Drafting): Score = g(a) +
    // ln(prior(a)). `g(a) = 0` ohne Wurzel-Noise (Arena/Referee/GUI) --
    // dann ist die Auslese rein der Prior.
    let m_prime = gumbel_top_m_for_budget(sims).min(candidates.len());
    let mut scored: Vec<(f64, f64, usize)> = candidates
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let g = if add_root_noise { sample_gumbel(rng) } else { 0.0 };
            (g + (k.prior as f64).max(1e-9).ln(), g, i)
        })
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let g_of: HashMap<usize, f64> =
        scored.iter().take(m_prime).map(|&(_, g, i)| (i, g)).collect();
    let mut current: Vec<usize> = scored.iter().take(m_prime).map(|&(_, _, i)| i).collect();
    if current.is_empty() {
        return None;
    }

    if current.len() <= 1 {
        let only = current[0];
        for _ in 0..sims {
            visit_start_candidate!(only);
        }
    } else {
        let num_phases = (current.len() as f64).log2().ceil().max(1.0) as u32;
        let mut remaining_phases = num_phases;
        let mut budget_used: u32 = 0;
        while current.len() > 1 && budget_used < sims {
            let remaining_slots = (remaining_phases as usize) * current.len();
            let extra = (((sims - budget_used) as usize / remaining_slots.max(1)).max(1)) as u32;
            for &ci in &current.clone() {
                for _ in 0..extra {
                    if budget_used >= sims {
                        break;
                    }
                    visit_start_candidate!(ci);
                    budget_used += 1;
                }
            }
            let max_n = current
                .iter()
                .filter_map(|&ci| candidate_node[ci].map(|cid| nodes[cid].visits))
                .max()
                .unwrap_or(0);
            current.sort_by(|&a, &b| {
                let score = |ci: usize| -> f64 {
                    let g = *g_of.get(&ci).unwrap_or(&0.0);
                    let prior = (candidates[ci].prior as f64).max(1e-9);
                    let q = match candidate_node[ci] {
                        Some(cid) if nodes[cid].visits > 0 => {
                            nodes[cid].value / nodes[cid].visits as f64
                        }
                        _ => 0.0,
                    };
                    g + prior.ln() + gumbel_sigma(q, max_n)
                };
                score(b).partial_cmp(&score(a)).unwrap_or(std::cmp::Ordering::Equal)
            });
            let keep = (current.len() / 2).max(2);
            current.truncate(keep);
            remaining_phases = remaining_phases.saturating_sub(1).max(1);
        }
        // Restbudget (Rundungsreste) auf die Verbliebenen verteilen.
        while budget_used < sims {
            for &ci in &current.clone() {
                if budget_used >= sims {
                    break;
                }
                visit_start_candidate!(ci);
                budget_used += 1;
            }
        }
    }

    for ci in 0..candidates.len() {
        if let Some(cid) = candidate_node[ci] {
            candidates[ci].visits = nodes[cid].visits;
            candidates[ci].q = if nodes[cid].visits > 0 {
                nodes[cid].value / nodes[cid].visits as f64
            } else {
                0.0
            };
        }
    }

    let max_n = candidates.iter().map(|k| k.visits).max().unwrap_or(0);
    let chosen = if max_n == 0 {
        // Budget 0 oder jede Expansion durchgefallen: hoechster Prior. Kein
        // stiller Ersatz durch die Handregel -- der Aufrufer bekommt eine
        // legale Setzung aus DIESER Kandidatenmenge.
        (0..candidates.len())
            .max_by(|&a, &b| {
                candidates[a]
                    .prior
                    .partial_cmp(&candidates[b].prior)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(0)
    } else {
        (0..candidates.len())
            .filter(|&i| candidates[i].visits == max_n)
            .max_by(|&a, &b| {
                let sc = |i: usize| -> f64 {
                    (candidates[i].prior as f64).max(1e-9).ln()
                        + gumbel_sigma(candidates[i].q, max_n)
                };
                sc(a).partial_cmp(&sc(b)).unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(0)
    };

    Some(StartPlacementSearch { candidates, chosen })
}
