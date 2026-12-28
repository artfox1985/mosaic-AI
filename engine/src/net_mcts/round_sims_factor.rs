//! Mehrfache Suche in einzelnen Runden (Spec-Feld `round_sims_factor`, `PREREG_entity_early_round_depth.md`).
//!
//! Vier ganze Faktoren fuer Runde 1 bis 4. Sie multiplizieren die Basis-Sims des Draftings, NACHDEM Knotenart oder
//! Rundenwert gewaehlt sind; anders als `round_net_sims` vertraegt sich das Feld also mit `node_kind_net_sims`. Die
//! Startsetzung gehoert zu Runde 1 und bekommt deren Faktor. Runde 5, Tiling und der PCR-Billigzweig bleiben
//! unberuehrt. OHNE Env-Knopf: ein prozessweiter Wert gaelte fuer beide Seiten einer Arena.

use super::*;

/// Bestand: jede Runde sucht einfach.
pub const ROUND_SIMS_FACTOR_OFF: [u32; 4] = [1; 4];

/// Liest das Spec-Feld (Liste mit genau vier ganzen Zahlen 1..64); fehlt es, Bestand.
pub(crate) fn parse_round_sims_factor(path: &str, v: Option<&Value>) -> Result<[u32; 4], String> {
    let Some(v) = v else { return Ok(ROUND_SIMS_FACTOR_OFF) };
    let bad = || {
        format!("Spec-Datei {path}: 'round_sims_factor' muss eine Liste mit genau vier ganzen Zahlen 1..64 sein, ist {v}")
    };
    let list = v.as_array().filter(|a| a.len() == 4).ok_or_else(bad)?;
    let mut out = ROUND_SIMS_FACTOR_OFF;
    for (slot, x) in out.iter_mut().zip(list) {
        *slot = x.as_u64().filter(|f| (1..=64).contains(f)).ok_or_else(bad)? as u32;
    }
    Ok(out)
}

/// `base_sims` mal Faktor der Runde; ausserhalb von Runde 1 bis 4 unveraendert.
pub(crate) fn scale_sims_for_round(round_number: u32, base_sims: u32, cfg: &SearchConfig) -> u32 {
    match round_number {
        1..=4 => base_sims.saturating_mul(cfg.round_sims_factor[round_number as usize - 1]),
        _ => base_sims,
    }
}

/// Groesster Faktor der Seite, fuer die Haenger-Alarme.
pub(crate) fn max_round_sims_factor(cfg: &SearchConfig) -> u32 {
    cfg.round_sims_factor.into_iter().max().unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::round_transition::drive_to_round_start;

    const PER_KIND: NodeKindSims = NodeKindSims { main: 565, rotation: 64, moon_order: 96, stack_sub: 200, slot_only: 400 };

    /// Drafting-Stellung mit dieser Rundennummer. `drive_to_round_start` beginnt erst bei Runde 2; fuer Runde 1 genuegt
    /// deren Brett mit umgestellter Nummer, denn geprueft wird nur die Wahl des Budgets.
    fn drafting_state(round: u32) -> GameState {
        let mut state = drive_to_round_start(101, round.max(2));
        state.round_number = round;
        state
    }

    #[test]
    fn multiplies_node_kind_sims_only_in_the_listed_rounds() {
        let plain = SearchConfig { node_kind_net_sims: Some(PER_KIND), r5_net_solver: false, r5_net_sims: Some(400), ..SearchConfig::from_env() };
        let deep = SearchConfig { round_sims_factor: [4, 4, 1, 1], ..plain };
        assert_eq!(plain.round_sims_factor, ROUND_SIMS_FACTOR_OFF, "Default muss Bestand sein");
        for (round, factor) in [(1, 4), (2, 4), (3, 1), (4, 1), (5, 1)] {
            let st = drafting_state(round);
            let base = round_adjusted_base_sims(&st, 400, &plain);
            assert_eq!(round_adjusted_base_sims(&st, 400, &deep), base * factor, "Runde {round}");
        }
        let mut tiling = drive_to_round_start(101, 2);
        tiling.phase = Phase::Tiling;
        assert_eq!(round_adjusted_base_sims(&tiling, 400, &deep), 400);
        assert_eq!(start_placement_base_sims(400, &plain), 565);
        assert_eq!(start_placement_base_sims(400, &deep), 4 * 565);
        assert_eq!(max_spec_override_sims(&deep), 4 * 565);
        assert_eq!(max_spec_override_sims(&plain), 565);
    }

    #[test]
    fn multiplies_the_plain_base_when_no_node_kind_is_set() {
        let deep = SearchConfig { round_sims_factor: [4, 1, 1, 1], node_kind_net_sims: None, round_net_sims: None, ..SearchConfig::from_env() };
        assert_eq!(round_adjusted_base_sims(&drafting_state(1), 400, &deep), 1600);
        assert_eq!(start_placement_base_sims(400, &deep), 1600);
    }

    #[test]
    fn rejects_malformed_lists() {
        for bad in ["4", "[4,4]", "[4,4,1,0]", "[4,4,1,65]", "[4,4,1,1.5]", "[4,4,1,true]"] {
            let v: Value = serde_json::from_str(bad).unwrap();
            assert!(parse_round_sims_factor("x", Some(&v)).is_err(), "{bad}");
        }
        assert_eq!(parse_round_sims_factor("x", None), Ok(ROUND_SIMS_FACTOR_OFF));
        assert_eq!(parse_round_sims_factor("x", Some(&serde_json::json!([4, 4, 1, 1]))), Ok([4, 4, 1, 1]));
    }
}
