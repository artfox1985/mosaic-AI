//! Seite ohne Suche: spielt im Drafting den Favoriten der Netz-Policy (Spec-Feld `prior_only_rounds`).
//!
//! Anlass: `PREREG_entity_g4_experiment_plan.md` par.11d Nr. 7 (3), die Frage "ist der Suchzug im Mittel besser als der
//! Zug des Netzes?". Ein winziges Budget misst das NICHT: `gumbel_top_m_for_budget` nimmt mindestens vier Kandidaten auf,
//! und mit einer Simulation entscheidet der Blattwert eines einzigen davon. `MOSAIC_GUMBEL_TOP_M` waere prozessweit und
//! traefe beide Seiten.
//!
//! Gebaut wird derselbe Wurzelknoten wie in `build_net_tree` (Determinisierung, dann [`make_node`]), gespielt wird die
//! Aktion mit dem hoechsten Prior aus [`root_prior_raw`]. Kein Suchlauf. Tiling und Startsetzung: das Tiling bleibt wie
//! in der Spec (es ist keine Suche), die Startsetzung gehoert zu Runde 1 und bekommt dort Budget 0, was in
//! `search_start_placement` den hoechsten Prior bedeutet (`start_placement_base_sims`).
//!
//! Wirkt nur im Arena-Pfad (`net_search_drafting_action`), nicht in Self-Play-Zielen und nicht im GUI-Bericht. Keine
//! Mischstelle ausser der Determinisierung der Suche selbst, also keine neue Informationsmenge.

use super::root_report::root_prior_raw;
use super::*;

/// Bestand: jede Runde wird gesucht.
pub const PRIOR_ONLY_ROUNDS_OFF: [bool; 5] = [false; 5];

/// Liest das Spec-Feld `prior_only_rounds` (nichtleere Liste ganzer Zahlen 1..5).
pub(crate) fn parse_prior_only_rounds(path: &str, v: Option<&Value>) -> Result<[bool; 5], String> {
    let Some(v) = v else { return Ok(PRIOR_ONLY_ROUNDS_OFF) };
    let bad = || format!("Spec-Datei {path}: 'prior_only_rounds' muss eine nichtleere Liste von Runden 1..5 sein, ist {v}");
    let list = v.as_array().filter(|a| !a.is_empty()).ok_or_else(bad)?;
    let mut on = PRIOR_ONLY_ROUNDS_OFF;
    for x in list {
        let r = x.as_u64().filter(|r| (1..=5).contains(r)).ok_or_else(bad)?;
        on[r as usize - 1] = true;
    }
    Ok(on)
}

/// Spielt diese Seite in `round_number` ohne Suche?
pub(crate) fn plays_prior_only(round_number: u32, cfg: &SearchConfig) -> bool {
    (1..=5).contains(&round_number) && cfg.prior_only_rounds[round_number as usize - 1]
}

/// Der Prior-Favorit, wenn diese Runde ohne Suche gespielt wird; sonst `None` ohne Netz- oder RNG-Zugriff.
pub(crate) fn prior_only_action<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    rng: &mut R,
    cfg: &SearchConfig,
) -> Option<Action> {
    if !plays_prior_only(state.round_number as u32, cfg) {
        return None;
    }
    let mut root_state = state.clone();
    root_state.log.clear();
    if DETERMINIZE_ROOT_HIDDEN_INFO {
        determinize_root_for(&mut root_state, None, rng);
    }
    let root_player = root_state.current_player;
    let root = make_node(net, None, root_state, None, None, 0.0, root_player, rng, cfg);
    root_prior_raw(std::slice::from_ref(&root))
        .into_iter()
        .fold(None, |best: Option<(Action, f64)>, (a, p)| match best {
            Some((_, bp)) if bp >= p => best,
            _ => Some((a, p)),
        })
        .map(|(a, _)| a)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    #[test]
    fn plays_the_highest_prior_only_in_listed_rounds() {
        let net = Net::load_auto(crate::net::test_champion_model_path().to_str().unwrap()).expect("Netz");
        let base = SearchConfig::from_env();
        let on = SearchConfig { prior_only_rounds: [true, false, false, false, false], ..base };
        let later = SearchConfig { prior_only_rounds: [false, true, true, true, true], ..base };
        for seed in 0..4u64 {
            let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
            let mut g = Game::start(["P1".into(), "P2".into()], 0, vec![0, 1, 2], &mut rng);
            for p in g.state.players.iter_mut() {
                p.start_tile_pending = false;
            }
            assert!(prior_only_action(&net, &g.state, &mut rng, &base).is_none());
            assert!(prior_only_action(&net, &g.state, &mut rng, &later).is_none());
            let exact = crate::serialize::state_to_json_exact(&g.state, false).to_string();
            let glance = net_glance_report(&net, &base, &exact, seed).expect("Einzelblick");
            let best = glance["actions"]
                .as_array()
                .unwrap()
                .iter()
                .map(|a| a["prior"].as_f64().unwrap())
                .fold(f64::MIN, f64::max);
            // ueber den echten Arena-Einstieg: Budget 400 darf nicht gesucht werden
            let before = search_simulations_executed();
            let act = net_search_drafting_action(&net, &g.state, 400, 1.5, false, &mut rng, &on).expect("Zug");
            assert_eq!(search_simulations_executed(), before, "es wurde gesucht");
            let played = glance["actions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|a| a["action"] == crate::serialize::action_to_dict(&act))
                .expect("Zug ist legal")["prior"]
                .as_f64()
                .unwrap();
            assert!((played - best).abs() < 1e-6, "Prior {played} statt {best}");
        }
    }

    #[test]
    fn start_placement_budget_is_zero_only_in_round_one_mode() {
        let base = SearchConfig::from_env();
        let on = SearchConfig { prior_only_rounds: [true, false, false, false, false], ..base };
        assert_eq!(start_placement_base_sims(400, &on), 0);
        assert!(start_placement_base_sims(400, &base) > 0);
    }
}
