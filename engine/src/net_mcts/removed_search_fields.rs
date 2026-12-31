//! Ausgebaute Spec-Felder der Suche (`PREREG_net_search_design_review.md` par.4).
//! Bestehende und eingefrorene Spec-Dateien duerfen sie weiter tragen und werden nicht editiert.
//!
//! - `chip_policy_prior`: Haken fuer eine nie gebaute gefuehrte Tiling-Suche. Angenommen, solange
//!   der Wert 0 ist.
//! - `floor_shaping_w`: Strafleisten-Korrektur am Blattwert, ausgebaut 2026-12-30 (par.6). Nur 0 oder fehlend. ACHTUNG:
//!   auf aelteren Wheels gilt bei fehlendem Feld 0,3; Netze aus dieser Zeit gehoeren auf ihr eigenes Wheel.
//! - `implicit_minimax_alpha`, `long_row_init_shaping_w`, `score_utility_c`: Handbewertungen im Suchwert,
//!   ausgebaut 2026-12-30 (par.6). Angenommen, solange der Wert 0 ist. `score_utility_b` war nur die Breite
//!   dazu und wird mit jedem Wert ignoriert.
//! - `chip_chance`: Zufallsknoten beim Aufdecken eines Bonusplaettchens, ausgebaut 2026-12-31
//!   (`PREREG_bonus_chip_luck_correction.md` par.8). Nur 0 oder fehlend. `chip_chance_sims_factor` wirkte nur daneben und wird
//!   mit jedem Wert ignoriert.
//! - `root_noise`, `action_temp`, `tau_argmax_from_move`, `deviate_prob`, `deviate_candidates`:
//!   wurden gelesen, aber von keiner Suche benutzt. Jeder Wert wird angenommen und ignoriert.
//!   Die gleichnamigen Umgebungsvariablen und Self-Play-Optionen wirken unveraendert.

use serde_json::{Map, Value};

/// Felder, die mit einem Wert ungleich 0 die Zuege geaendert haben.
const REMOVED_WEIGHTS: [&str; 6] =
    ["chip_chance", "chip_policy_prior", "floor_shaping_w", "implicit_minimax_alpha", "long_row_init_shaping_w", "score_utility_c"];

/// Felder ohne Wirkung: nie gelesen, oder nur neben einem ausgebauten (`score_utility_b`, `chip_chance_sims_factor`).
const UNREAD_FIELDS: [&str; 7] =
    ["score_utility_b", "chip_chance_sims_factor", "root_noise", "action_temp", "tau_argmax_from_move", "deviate_prob", "deviate_candidates"];

/// Gehoert `name` zu den ausgebauten Feldern (also kein unbekanntes Feld)?
pub(super) fn is_removed_search_field(name: &str) -> bool {
    REMOVED_WEIGHTS.contains(&name) || UNREAD_FIELDS.contains(&name)
}

/// Harter Fehler, wenn eine Spec ein ausgebautes Gewicht einschalten wollte.
pub(super) fn check_removed_search_fields(path: &str, obj: &Map<String, Value>) -> Result<(), String> {
    for name in REMOVED_WEIGHTS {
        let Some(value) = obj.get(name) else { continue };
        if value.as_f64() != Some(0.0) {
            return Err(format!(
                "Spec-Datei {path}: '{name}' ist {value}, das Feld ist aus der Engine entfernt \
                 (PREREG_net_search_design_review.md par.4 und par.6). Erlaubt ist nur 0 oder ein \
                 fehlendes Feld; diese Spec braucht ein aelteres Wheel."
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(name: &str, value: Value) -> Result<(), String> {
        let mut obj = Map::new();
        obj.insert(name.to_string(), value);
        check_removed_search_fields("spec.json", &obj)
    }

    #[test]
    fn zero_and_absent_are_accepted_everything_else_is_rejected() {
        check_removed_search_fields("spec.json", &Map::new()).expect("Feld ist optional");
        for name in REMOVED_WEIGHTS {
            check(name, Value::from(0)).expect("0 bleibt ladbar");
            for value in [Value::from(0.25), Value::from("aus")] {
                let err = check(name, value).expect_err("nur 0 ist erlaubt");
                assert!(err.contains(name) && err.contains("par.6"), "{err}");
            }
        }
    }

    /// Die nie gelesenen Felder laden ueber den echten Spec-Leser mit jedem Wert.
    #[test]
    fn unread_fields_are_accepted_with_any_value() {
        let mut extra = String::new();
        for name in UNREAD_FIELDS {
            extra.push_str(&format!(r#", "{name}": "beliebig""#));
        }
        let spec = format!(
            r#"{{"heuristik_variante": "hv1"{extra}}}"#
        );
        let path = std::env::temp_dir().join(format!("mosaic_test_removed_search_{}.json", std::process::id()));
        std::fs::write(&path, spec).unwrap();
        let result = crate::net_mcts::SearchConfig::from_spec_file(path.to_str().unwrap());
        std::fs::remove_file(&path).ok();
        result.expect("nie gelesene Felder mit beliebigem Wert");
    }
}
