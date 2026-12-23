//! Netzurteil ohne Suche an einem gespeicherten exakten Zustand ("Einzelblick").
//!
//! Anlass: `PREREG_excursion_move_choice.md` par.4 Nr. 2 und `PREREG_foreign_position_baseline.md` par.5. Die
//! Sonden brauchen je Stellung die Siegwahrscheinlichkeit des Netzes, wie die Suche sie am Blatt liest
//! ([`Node::win_p_leaf`], bei Margin-Netzen `value_p`), und den Prior jeder legalen Aktion im
//! `serialize::action_to_dict`-Schema. Vorhanden war beides nicht: `net_heads_states_json_batch` liefert den Kopf
//! `value`, nicht `value_p`, und ein Wurzelbericht mit einer Simulation listet nicht alle Kinder und mischt den
//! Wert des besuchten Kinds in `root_win_p` (Rauchtest 2026-12-23).
//!
//! Gebaut wird genau der Wurzelknoten, den die Suche anlegt ([`make_node`] wie in `build_net_tree`), und
//! ausgelesen: `win_p_leaf` aus Sicht des Ziehenden und die Priors ueber [`root_prior_raw`] (gleiche Reihenfolge und
//! Sammelkanten-Aufteilung wie das Policy-Ziel). Kein Suchlauf, kein Wurzelrauschen (das setzt erst die Suche),
//! keine Aenderung am Spielpfad: rein additiv. Der Prior ist der, den die Suche an der Wurzel sieht, also nach
//! etwaigen Spec-Transformationen in `make_node`.

use super::*;

/// Einzelblick fuer einen exakten Drafting-Zustand (`PyGame.state_json_exact`-Schema).
/// Die Priors sind NICHT renormiert (wie [`root_prior_raw`]); Verbraucher normieren selbst.
pub(crate) fn net_glance_report(net: &Net, cfg: &SearchConfig, state_json: &str, seed: u64) -> Result<Value, String> {
    use rand::SeedableRng as _;
    let parsed: Value = serde_json::from_str(state_json).map_err(|e| format!("state_json: JSON-Parse-Fehler: {e}"))?;
    let state = crate::serialize::json_to_state_exact(&parsed)?;
    if state.phase != Phase::Drafting || state.players.iter().any(|p| p.start_tile_pending) {
        return Err("kein Drafting-Entscheid".to_string());
    }
    let mover = state.current_player;
    let actions = drafting_actions(&state);
    let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
    let node = make_node(net, None, state.clone(), None, None, 0.0, 1 - mover, &mut rng, cfg);
    let win_p = node.win_p_leaf[mover];
    let priors = root_prior_raw(std::slice::from_ref(&node));
    let mut missing = 0usize;
    let listed: Vec<Value> = actions
        .iter()
        .map(|a| {
            let p = priors.iter().find(|(b, _)| b == a).map(|(_, p)| *p);
            if p.is_none() {
                missing += 1;
            }
            json!({
                "action": crate::serialize::action_to_dict(a),
                "action_id": crate::self_play::action_to_id_direct(&state, a),
                "prior": p,
            })
        })
        .collect();
    Ok(json!({
        "round": state.round_number, "current_player": mover, "n_actions": actions.len(),
        "win_p": win_p, "n_prior_missing": missing, "n_prior_entries": priors.len(), "actions": listed,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    fn drafting_states(n: usize) -> Vec<GameState> {
        let mut out = Vec::new();
        for seed in 0..(n as u64 * 4) {
            if out.len() >= n {
                break;
            }
            let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
            let mut g = Game::start(["P1".into(), "P2".into()], 0, vec![0, 1, 2], &mut rng);
            for p in g.state.players.iter_mut() {
                p.start_tile_pending = false;
            }
            // ein paar Zuege weit spielen, damit nicht nur Startstellungen geprueft werden
            for _ in 0..(seed % 5) {
                let acts = drafting_actions(&g.state);
                if g.state.phase != Phase::Drafting || acts.len() < 2 {
                    break;
                }
                let a = acts[(seed as usize * 7) % acts.len()].clone();
                if crate::self_play::apply_chosen_action(&mut g, a).is_err() {
                    break;
                }
            }
            if g.state.phase == Phase::Drafting && drafting_actions(&g.state).len() >= 2 {
                out.push(g.state);
            }
        }
        out
    }

    fn exact_json(st: &GameState) -> String {
        crate::serialize::state_to_json_exact(st, false).to_string()
    }

    /// Jede legale Aktion hat einen Prior, die Priors summieren zu 1, und `win_p` ist der Blattwert, den
    /// `make_node` fuer den Ziehenden traegt.
    #[test]
    fn glance_lists_every_action_with_prior_and_leaf_win_p() {
        let net = Net::load_auto(crate::net::test_champion_model_path().to_str().unwrap()).expect("Netz");
        let cfg = SearchConfig::from_env();
        let states = drafting_states(6);
        assert!(states.len() >= 4, "zu wenige Stellungen: {}", states.len());
        for st in &states {
            let rep = net_glance_report(&net, &cfg, &exact_json(st), 7).expect("Bericht");
            let n = drafting_actions(st).len();
            assert_eq!(rep["n_actions"].as_u64().unwrap() as usize, n);
            assert_eq!(rep["actions"].as_array().unwrap().len(), n);
            assert_eq!(rep["n_prior_missing"].as_u64().unwrap(), 0, "Aktion ohne Prior");
            let sum: f64 = rep["actions"].as_array().unwrap().iter().map(|a| a["prior"].as_f64().unwrap()).sum();
            // Nicht renormiert (wie `root_prior_raw`, Verbraucher normieren selbst): die Summe liegt nahe, aber
            // nicht genau bei 1 (Testnetz 2026-12-23: 0,988).
            assert!(sum > 0.5 && sum <= 1.0 + 1e-3, "Priorsumme {sum}");
            let mut rng = rand::rngs::StdRng::seed_from_u64(7);
            let mover = st.current_player;
            let node = make_node(&net, None, st.clone(), None, None, 0.0, 1 - mover, &mut rng, &cfg);
            assert_eq!(rep["win_p"].as_f64().unwrap().to_bits(), node.win_p_leaf[mover].to_bits());
        }
    }

    #[test]
    fn glance_is_deterministic_and_rejects_non_drafting() {
        let net = Net::load_auto(crate::net::test_champion_model_path().to_str().unwrap()).expect("Netz");
        let cfg = SearchConfig::from_env();
        let st = &drafting_states(1)[0];
        let a = net_glance_report(&net, &cfg, &exact_json(st), 1).unwrap();
        let b = net_glance_report(&net, &cfg, &exact_json(st), 1).unwrap();
        assert_eq!(a, b);
        assert!(net_glance_report(&net, &cfg, "{", 1).is_err());
        let mut tiling = st.clone();
        tiling.phase = Phase::Tiling;
        assert!(net_glance_report(&net, &cfg, &exact_json(&tiling), 1).is_err());
    }
}
