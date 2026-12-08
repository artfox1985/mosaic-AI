//! Netz-Tiling Stufe S2 (`PREREG_entity_net_tiling.md` par.4i, Abnahme par.4i-a,
//! Arm g2-b23): Minisuche fuer die ZELLE eines Platzierungsschritts im Tiling.
//!
//! S2 entscheidet wie S1 nur, WELCHE Zelle. Ob platziert, Chips gesetzt oder
//! beendet wird, entscheidet weiter S0 (Runde 1-4) bzw. der Bestand; die
//! Einbindung in die Spielschleife steht in `self_play.rs`
//! (`apply_s2_to_step`).
//!
//! **Baum:** nur die eigenen Platzierungen des Spielers `pi` in dieser
//! Tiling-Phase. Ein Knoten ist ein Zustand mit `current_player == pi`, seine
//! Kinder sind die legalen Platzierungen (`round_end::generate_tiling_actions`),
//! angewandt mit `round_end::execute_full_tiling` (deterministisch: keine
//! Ziehung, kein Spielerwechsel, also KEIN Zufallsknoten und kein `shuffle`).
//! Ein Knoten ohne legale Platzierung ist ein Blatt; Chip- und Endschritte sind
//! nicht Teil des Baums (Chips sind S3).
//!
//! **Bewertung:** EIN Vorwaertspass je neu angelegtem Knoten liefert beides,
//! die Prior-Verteilung ueber die legalen Zell-IDs (Softmax der Logits auf
//! `features::tiling_cell_action_id`) und den Knotenwert P(Sieg) = (v + 1) / 2
//! aus Sicht von `pi`, dieselbe Groesse wie S0 (`self_play::value_select_win_prob`,
//! `value[0]`, ohne Kalibrierung und ohne Punkte-Blend).
//!
//! **Suche:** Gumbel-AlphaZero wie im Drafting (`net_mcts.rs`
//! `build_gumbel_tree_inner_for_body`): an der Wurzel Gumbel-Rauschen ueber ALLE
//! legalen Kinder (kein Top-m-Schnitt, par.4i "Gumbel ueber alle Kinder"),
//! Sequential Halving mit derselben Budgetregel, darunter die deterministische
//! Auswahl `argmax[pi'(a) - N(a)/(1 + sum N)]`. Finale Wahl unter den
//! Ueberlebenden (maximale Besuche) per `ln(prior) + sigma(Q)` ohne Rauschen,
//! wie `net_mcts::gumbel_final_root_action`. Policy-Ziel = completed-Q-Softmax
//! `softmax(ln(prior) + sigma(completedQ))` ueber die legalen Zellen der Wurzel,
//! wie `net_mcts::root_completed_q_policy`. Die Formelbausteine `sample_gumbel`,
//! `gumbel_sigma` und `softmax_f64` kommen aus `net_mcts.rs`; der Knotentyp ist
//! eigen, weil der Drafting-Knoten an `Action` und den Zufallsknoten haengt.

use rand::Rng;

use crate::net::Net;
use crate::net_mcts::{gumbel_sigma, sample_gumbel, softmax_f64};
use crate::round_end::{execute_full_tiling, generate_tiling_actions, TilingAction};
use crate::state::GameState;

/// Obergrenze des Spec-Felds `tiling_search_sims` (Schutz vor Tippfehlern; die
/// registrierten Arme sind 8 / 16 / 32, par.4i).
pub const TILING_SEARCH_MAX_SIMS: u32 = 4096;

/// Ergebnis einer S2-Minisuche an einem Platzierungsschritt.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TilingSearchResult {
    /// Legale Platzierungen der Wurzel, Reihenfolge von `generate_tiling_actions`.
    pub legal: Vec<TilingAction>,
    /// completed-Q-Ziel je Eintrag von `legal`, Summe 1.
    pub policy: Vec<f64>,
    /// Index der gespielten Platzierung in `legal`.
    pub chosen: usize,
    /// Netz-Vorwaertspaesse dieser Suche (0 bei genau einer legalen Zelle).
    pub evals: u32,
}

/// Knoten des Tiling-Baums. Kinder liegen PARALLEL zu `actions`
/// (`children[i]` gehoert zu `actions[i]`), damit die Reihenfolge der
/// Kandidaten nie von der Expansionsreihenfolge abhaengt.
struct SearchNode {
    state: GameState,
    actions: Vec<TilingAction>,
    priors: Vec<f64>,
    children: Vec<Option<usize>>,
    /// Eigener Netzwert des Knotens, P(Sieg) aus Sicht von `pi`.
    value: f64,
    visits: u32,
    value_sum: f64,
}

/// Ein Vorwaertspass: (Logits, P(Sieg) aus Sicht von `pi`). `None` bei
/// Netzfehler oder fehlendem Wertausgang.
fn evaluate(net: &Net, state: &GameState, pi: usize) -> Option<(Vec<f32>, f64)> {
    let feats = crate::features::features_for_net(net, state);
    let (logits, value, _moon, _points) = net.eval(&feats).ok()?;
    let v = *value.first()? as f64;
    let wp = (v + 1.0) / 2.0;
    Some((logits, if state.current_player == pi { wp } else { 1.0 - wp }))
}

/// Prior je legaler Platzierung: Softmax der Logits ihrer Zell-IDs. Nicht
/// lesbare oder nicht endliche Logits zaehlen als `-inf` (Prior 0); sind alle
/// so, gleichverteilt. Illegale Zellen gehen nie ein, weil nur die IDs von
/// `actions` gelesen werden.
pub(crate) fn legal_cell_priors(actions: &[TilingAction], logits: &[f32]) -> Vec<f64> {
    let raw: Vec<f64> = actions
        .iter()
        .map(|a| {
            let id = crate::features::tiling_cell_action_id(a.slot_row, a.slot_col, a.space_index);
            match logits.get(id) {
                Some(&x) if x.is_finite() => x as f64,
                _ => f64::NEG_INFINITY,
            }
        })
        .collect();
    if raw.iter().all(|x| !x.is_finite()) {
        return vec![1.0 / actions.len().max(1) as f64; actions.len()];
    }
    softmax_f64(&raw)
}

fn make_node(net: &Net, state: GameState, pi: usize) -> Option<SearchNode> {
    let actions = generate_tiling_actions(&state, pi);
    let (logits, value) = evaluate(net, &state, pi)?;
    let priors = if actions.is_empty() { Vec::new() } else { legal_cell_priors(&actions, &logits) };
    let children = vec![None; actions.len()];
    Some(SearchNode { state, actions, priors, children, value, visits: 0, value_sum: 0.0 })
}

fn child_q(nodes: &[SearchNode], c: usize) -> f64 {
    nodes[c].value_sum / nodes[c].visits as f64
}

/// `v_mix` wie `net_mcts::v_mix`: prior-gewichtetes Mittel der besuchten
/// Kinder, mit dem eigenen Knotenwert gemischt; ohne besuchtes Kind der
/// Knotenwert selbst.
fn v_mix(nodes: &[SearchNode], nid: usize) -> f64 {
    let node = &nodes[nid];
    let mut n_total = 0.0f64;
    let mut prior_sum = 0.0f64;
    let mut weighted_q_sum = 0.0f64;
    for (i, c) in node.children.iter().enumerate() {
        if let Some(c) = *c {
            if nodes[c].visits == 0 {
                continue;
            }
            n_total += nodes[c].visits as f64;
            let p = node.priors[i].max(1e-9);
            prior_sum += p;
            weighted_q_sum += p * child_q(nodes, c);
        }
    }
    if n_total <= 0.0 || prior_sum <= 0.0 {
        return node.value;
    }
    (node.value + n_total * (weighted_q_sum / prior_sum)) / (1.0 + n_total)
}

/// completed Q je Kandidat (Reihenfolge `actions`): besucht = eigenes Q,
/// unbesucht = `v_mix`.
fn completed_q(nodes: &[SearchNode], nid: usize) -> Vec<f64> {
    let vmix = v_mix(nodes, nid);
    nodes[nid]
        .children
        .iter()
        .map(|c| match *c {
            Some(c) if nodes[c].visits > 0 => child_q(nodes, c),
            _ => vmix,
        })
        .collect()
}

fn visits_of(nodes: &[SearchNode], nid: usize, i: usize) -> u32 {
    nodes[nid].children[i].map_or(0, |c| nodes[c].visits)
}

fn max_child_visits(nodes: &[SearchNode], nid: usize) -> u32 {
    (0..nodes[nid].actions.len()).map(|i| visits_of(nodes, nid, i)).max().unwrap_or(0)
}

/// `pi'(a) = softmax(ln(prior(a)) + sigma(completedQ(a)))` ueber alle legalen
/// Kandidaten von `nid` (wie `net_mcts::improved_policy`).
fn improved_policy(nodes: &[SearchNode], nid: usize) -> Vec<f64> {
    let max_n = max_child_visits(nodes, nid);
    let cq = completed_q(nodes, nid);
    let scores: Vec<f64> = nodes[nid]
        .priors
        .iter()
        .zip(&cq)
        .map(|(&p, &q)| p.max(1e-9).ln() + gumbel_sigma(q, max_n))
        .collect();
    softmax_f64(&scores)
}

/// Tiefe >= 1: `argmax[pi'(a) - N(a)/(1 + sum N)]` (wie
/// `net_mcts::gumbel_select_child` ohne Minimax-Beimischung); Gleichstand ->
/// erster Kandidat.
fn select_child(nodes: &[SearchNode], nid: usize) -> usize {
    let policy = improved_policy(nodes, nid);
    let sum_n: f64 = (0..policy.len()).map(|i| visits_of(nodes, nid, i) as f64).sum();
    let mut best = 0usize;
    let mut best_adv = f64::NEG_INFINITY;
    for (i, &p) in policy.iter().enumerate() {
        let adv = p - visits_of(nodes, nid, i) as f64 / (1.0 + sum_n);
        if adv > best_adv {
            best_adv = adv;
            best = i;
        }
    }
    best
}

/// Eine Simulation ueber das Wurzelkind `root_idx`: absteigen bis zu einem
/// neuen Knoten (anlegen und bewerten) oder einem Blatt ohne Platzierung
/// (gespeicherter Wert), dann den Wert entlang des Pfads aufaddieren. Alle
/// Knoten gehoeren demselben Spieler, also kein Perspektivwechsel.
/// Rueckgabe: Zahl der Vorwaertspaesse (0 oder 1), `None` bei Netzfehler.
fn simulate(nodes: &mut Vec<SearchNode>, net: &Net, pi: usize, root_idx: usize) -> Option<u32> {
    let mut path = vec![0usize];
    let mut parent = 0usize;
    let mut a = root_idx;
    let mut evals = 0u32;
    let leaf_value = loop {
        match nodes[parent].children[a] {
            None => {
                let mut next = nodes[parent].state.clone();
                let action = nodes[parent].actions[a];
                execute_full_tiling(&mut next, pi, &action).ok()?;
                let node = make_node(net, next, pi)?;
                evals += 1;
                let v = node.value;
                nodes.push(node);
                let id = nodes.len() - 1;
                nodes[parent].children[a] = Some(id);
                path.push(id);
                break v;
            }
            Some(c) => {
                path.push(c);
                if nodes[c].actions.is_empty() {
                    break nodes[c].value;
                }
                a = select_child(nodes, c);
                parent = c;
            }
        }
    };
    for &n in &path {
        nodes[n].visits += 1;
        nodes[n].value_sum += leaf_value;
    }
    Some(evals)
}

/// S2-Minisuche fuer den Platzierungsschritt von `pi` in `state`.
///
/// `None` (Aufrufer spielt den vorgelagerten Schritt): `pi` ist nicht am Zug,
/// keine legale Platzierung, `sims == 0` oder Netzfehler. Bei genau einer
/// legalen Platzierung kein Vorwaertspass und Ziel One-hot. `rng` liefert nur
/// das Gumbel-Rauschen der Wurzel (je Kandidat eine Ziehung in der Reihenfolge
/// von `legal`).
pub(crate) fn run_tiling_search<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    pi: usize,
    sims: u32,
    rng: &mut R,
) -> Option<TilingSearchResult> {
    if state.current_player != pi || sims == 0 {
        return None;
    }
    let legal = generate_tiling_actions(state, pi);
    match legal.len() {
        0 => return None,
        1 => return Some(TilingSearchResult { legal, policy: vec![1.0], chosen: 0, evals: 0 }),
        _ => {}
    }
    let root = make_node(net, state.clone(), pi)?;
    debug_assert_eq!(root.actions, legal, "Wurzel und Zugerzeuger muessen dieselbe Reihenfolge haben");
    let mut nodes = vec![root];
    let mut evals = 1u32;
    let n = legal.len();
    let gumbel: Vec<f64> = (0..n).map(|_| sample_gumbel(rng)).collect();

    // Sequential Halving ueber ALLE Kinder, Budgetregel wie im Drafting
    // (`net_mcts.rs`, Restbudget durch die VERBLEIBENDE Phasenzahl).
    let mut current: Vec<usize> = (0..n).collect();
    let num_phases = (n as f64).log2().ceil().max(1.0) as u32;
    let mut remaining_phases = num_phases;
    let mut used: u32 = 0;
    while current.len() > 1 && used < sims {
        let remaining_slots = (remaining_phases as usize) * current.len();
        let extra = (((sims - used) as usize / remaining_slots.max(1)).max(1)) as u32;
        for &ci in &current.clone() {
            for _ in 0..extra {
                if used >= sims {
                    break;
                }
                evals += simulate(&mut nodes, net, pi, ci)?;
                used += 1;
            }
        }
        let max_n = current.iter().map(|&ci| visits_of(&nodes, 0, ci)).max().unwrap_or(0);
        let score = |ci: usize| -> f64 {
            let q = match nodes[0].children[ci] {
                Some(c) if nodes[c].visits > 0 => child_q(&nodes, c),
                _ => 0.0,
            };
            gumbel[ci] + nodes[0].priors[ci].max(1e-9).ln() + gumbel_sigma(q, max_n)
        };
        // Stabil absteigend: bei Gleichstand bleibt die Reihenfolge von `legal`.
        current.sort_by(|&a, &b| score(b).partial_cmp(&score(a)).unwrap_or(std::cmp::Ordering::Equal));
        let keep = (current.len() / 2).max(2);
        current.truncate(keep);
        remaining_phases = remaining_phases.saturating_sub(1).max(1);
    }
    while used < sims {
        for &ci in &current.clone() {
            if used >= sims {
                break;
            }
            evals += simulate(&mut nodes, net, pi, ci)?;
            used += 1;
        }
    }

    // Finale Wahl: unter den Kindern mit maximalen Besuchen argmax
    // ln(prior) + sigma(Q), ohne Rauschen; Gleichstand -> erstes in `legal`.
    let max_n = max_child_visits(&nodes, 0);
    let mut chosen = 0usize;
    let mut best = f64::NEG_INFINITY;
    for ci in 0..n {
        if visits_of(&nodes, 0, ci) != max_n {
            continue;
        }
        let q = match nodes[0].children[ci] {
            Some(c) if nodes[c].visits > 0 => child_q(&nodes, c),
            _ => 0.0,
        };
        let s = nodes[0].priors[ci].max(1e-9).ln() + gumbel_sigma(q, max_n);
        if s > best {
            best = s;
            chosen = ci;
        }
    }
    let policy = improved_policy(&nodes, 0);
    Some(TilingSearchResult { legal, policy, chosen, evals })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(pattern_row: usize, slot_col: usize, space_index: usize) -> TilingAction {
        TilingAction { pattern_row, slot_row: pattern_row / 2, slot_col, space_index }
    }

    /// Prior nur ueber die legalen Zellen, normiert; eine illegale Zelle mit
    /// hohem Logit und die alte Tiling-ID gehen nicht ein; NaN zaehlt als 0;
    /// ohne lesbares Logit gleichverteilt.
    #[test]
    fn legal_cell_priors_read_only_legal_cells() {
        use crate::features::{tiling_cell_action_id, TILING_CELL_ACTION_ID_BASE};
        let legal = vec![place(2, 0, 0), place(2, 1, 1), place(2, 2, 0)];
        let mut logits = vec![0.0f32; crate::net_mcts::NUM_ACTIONS];
        logits[TILING_CELL_ACTION_ID_BASE + 2 * 6 + 5] = 100.0;
        logits[274 + 2 * 9 + 3] = 1000.0;
        logits[tiling_cell_action_id(1, 1, 1)] = 2.0_f32.ln();
        let p = legal_cell_priors(&legal, &logits);
        assert_eq!(p.len(), 3);
        assert!((p.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        assert!((p[1] - 0.5).abs() < 1e-9 && (p[0] - 0.25).abs() < 1e-9, "{p:?}");
        let mut nan = logits.clone();
        nan[tiling_cell_action_id(1, 0, 0)] = f32::NAN;
        let p = legal_cell_priors(&legal, &nan);
        assert_eq!(p[0], 0.0);
        assert!((p.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        let narrow = vec![1.0f32; TILING_CELL_ACTION_ID_BASE];
        assert_eq!(legal_cell_priors(&legal, &narrow), vec![1.0 / 3.0; 3]);
    }

    /// Spec-Leser: `tiling_search_sims` fehlt -> 0 (Bestand), 16 kommt an,
    /// Bruch, negativ, ueber der Grenze und Text sind harte Fehler; sonst
    /// bleibt die Konfiguration unveraendert.
    #[test]
    fn spec_tiling_search_sims_is_optional_and_validated() {
        use crate::net_mcts::SearchConfig;
        const SPEC_MIN_FIELDS: &str = r#""implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "envelope_search_c": 0.0, "envelope_tiling_w": 0.0, "envelope_profile": [1.0, 0.92, 0.67, 0.33, 0.0], "envelope_tiling_value_w": 0.0, "envelope_projection_mode": 0, "envelope_flush_w": 0.0, "envelope_hull_form": 1, "special_row6_w": 0.0, "heuristik_variante": "hv1""#;
        assert_eq!(SearchConfig::from_env().tiling_search_sims, 0, "kein Env-Knopf, Bestand aus");
        let dir = std::env::temp_dir();
        let write = |tag: &str, extra: &str| {
            let path = dir.join(format!("mosaic_test_spec_tsearch_{tag}_{}.json", std::process::id()));
            std::fs::write(&path, format!("{{{SPEC_MIN_FIELDS}{extra}}}")).unwrap();
            path
        };
        let p_missing = write("missing", "");
        let cfg = SearchConfig::from_spec_file(p_missing.to_str().unwrap()).expect("ohne Feld laedt");
        std::fs::remove_file(&p_missing).ok();
        assert_eq!(cfg.tiling_search_sims, 0);
        let p_on = write("on", r#", "tiling_search_sims": 16"#);
        let cfg_on = SearchConfig::from_spec_file(p_on.to_str().unwrap()).expect("16 ist gueltig");
        std::fs::remove_file(&p_on).ok();
        assert_eq!(cfg_on.tiling_search_sims, 16);
        assert!(!cfg_on.tiling_policy, "S2-Feld setzt S1 nicht mit");
        assert_eq!(SearchConfig { tiling_search_sims: 0, ..cfg_on }, cfg, "sonst unveraendert");
        for (tag, extra) in [
            ("halb", r#", "tiling_search_sims": 8.5"#),
            ("neg", r#", "tiling_search_sims": -8"#),
            ("gross", r#", "tiling_search_sims": 4097"#),
            ("text", r#", "tiling_search_sims": "x""#),
        ] {
            let p_bad = write(tag, extra);
            let msg = SearchConfig::from_spec_file(p_bad.to_str().unwrap()).expect_err("hart abweisen");
            std::fs::remove_file(&p_bad).ok();
            assert!(msg.contains("tiling_search_sims"), "Fehlermeldung nennt das Feld ({tag}): {msg}");
        }
    }
}
