//! Laengere Suche, solange Bonusplaettchen verdeckt auf den Fabriken liegen (Spec-Feld `chip_chance_sims_factor`,
//! `PREREG_bonus_chip_chance_node.md` par.5).
//!
//! Versuchsarm: der Zufallsknoten (`chip_chance.rs`) verteilt dieselbe Suche auf mehrere Ausgaenge und schaut darum
//! kuerzer voraus. Fuenf ganze Faktoren, Runde 1 bis 5, gleichen die Tiefe aus. Sie gelten nur, wenn ein Zufallsknoten
//! ueberhaupt entstehen kann; sonst suchte die Seite dort tiefer als ihr Gegner. OHNE Env-Knopf, wie `round_sims_factor`.

use super::*;

pub const CHIP_CHANCE_SIMS_FACTOR_OFF: [u32; 5] = [1; 5];

/// Liest das Spec-Feld (genau fuenf ganze Zahlen 1..64, nur mit `chip_chance` 1); fehlt es, Bestand.
pub(crate) fn parse_chip_chance_sims_factor(path: &str, v: Option<&Value>, chip_chance: bool) -> Result<[u32; 5], String> {
    let Some(v) = v else { return Ok(CHIP_CHANCE_SIMS_FACTOR_OFF) };
    if !chip_chance {
        return Err(format!("Spec-Datei {path}: 'chip_chance_sims_factor' braucht 'chip_chance' 1"));
    }
    let bad = || {
        format!("Spec-Datei {path}: 'chip_chance_sims_factor' muss eine Liste mit genau fuenf ganzen Zahlen 1..64 sein, ist {v}")
    };
    let list = v.as_array().filter(|a| a.len() == 5).ok_or_else(bad)?;
    let mut out = CHIP_CHANCE_SIMS_FACTOR_OFF;
    for (slot, x) in out.iter_mut().zip(list) {
        *slot = x.as_u64().filter(|f| (1..=64).contains(f)).ok_or_else(bad)? as u32;
    }
    Ok(out)
}

/// `base_sims` mal Faktor der Runde, falls im Drafting ein verdecktes Plaettchen auf einer Fabrik liegt, dessen Farbe
/// nicht schon feststeht.
pub(crate) fn scale_sims_for_hidden_chips(state: &GameState, base_sims: u32, cfg: &SearchConfig) -> u32 {
    let factor = match state.round_number {
        1..=5 => cfg.chip_chance_sims_factor[state.round_number as usize - 1],
        _ => 1,
    };
    if factor == 1 || state.phase != Phase::Drafting || !chip_outcome_is_uncertain(state) {
        return base_sims;
    }
    base_sims.saturating_mul(factor)
}

/// Groesster Faktor der Seite, fuer die Haenger-Alarme.
pub(crate) fn max_chip_chance_sims_factor(cfg: &SearchConfig) -> u32 {
    cfg.chip_chance_sims_factor.into_iter().max().unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::round_transition::drive_to_round_start;

    #[test]
    fn scales_only_while_a_hidden_chip_lies_on_a_factory() {
        let plain = SearchConfig { chip_chance: true, r5_net_solver: false, r5_net_sims: Some(400), ..SearchConfig::from_env() };
        let long = SearchConfig { chip_chance_sims_factor: [2, 3, 4, 5, 6], ..plain };
        for round in 2..=5u32 {
            let mut st = drive_to_round_start(101, round);
            let base = round_adjusted_base_sims(&st, 400, &plain);
            assert_eq!(round_adjusted_base_sims(&st, 400, &long), base * (round + 1), "Runde {round}");
            st.factories.iter_mut().for_each(|f| f.bonus_chip_revealed = true);
            assert_eq!(round_adjusted_base_sims(&st, 400, &long), base, "Runde {round}, alles offen");
        }
        let mut tiling = drive_to_round_start(101, 2);
        tiling.phase = Phase::Tiling;
        assert_eq!(round_adjusted_base_sims(&tiling, 400, &long), 400);
        assert_eq!(start_placement_base_sims(400, &long), 2 * start_placement_base_sims(400, &plain));
        assert_eq!(max_spec_override_sims(&long), 6 * 400);
    }

    #[test]
    fn rejects_malformed_lists_and_use_without_the_node() {
        for bad in ["4", "[1,1,1,1]", "[1,1,1,1,0]", "[1,1,1,1,65]", "[1,1,1,1,1.5]"] {
            let v: Value = serde_json::from_str(bad).unwrap();
            assert!(parse_chip_chance_sims_factor("x", Some(&v), true).is_err(), "{bad}");
        }
        let good = serde_json::json!([1, 2, 3, 4, 5]);
        assert_eq!(parse_chip_chance_sims_factor("x", Some(&good), true), Ok([1, 2, 3, 4, 5]));
        assert!(parse_chip_chance_sims_factor("x", Some(&good), false).is_err());
        assert_eq!(parse_chip_chance_sims_factor("x", None, false), Ok(CHIP_CHANCE_SIMS_FACTOR_OFF));
    }
}
