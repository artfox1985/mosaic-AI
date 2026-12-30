//! Ausgebaute Spec-Felder der Suche (`PREREG_net_search_design_review.md` par.4).
//! Bestehende und eingefrorene Spec-Dateien duerfen sie weiter tragen und werden nicht editiert.
//!
//! - `chip_policy_prior`: Haken fuer eine nie gebaute gefuehrte Tiling-Suche. Angenommen, solange
//!   der Wert 0 ist.
//! - `root_noise`, `action_temp`, `tau_argmax_from_move`, `deviate_prob`, `deviate_candidates`:
//!   wurden gelesen, aber von keiner Suche benutzt. Jeder Wert wird angenommen und ignoriert.
//!   Die gleichnamigen Umgebungsvariablen und Self-Play-Optionen wirken unveraendert.

use serde_json::{Map, Value};

const REMOVED_CHIP_POLICY_FIELD: &str = "chip_policy_prior";

/// Felder, die nie einen Leser hatten.
const UNREAD_FIELDS: [&str; 5] =
    ["root_noise", "action_temp", "tau_argmax_from_move", "deviate_prob", "deviate_candidates"];

/// Gehoert `name` zu den ausgebauten Feldern (also kein unbekanntes Feld)?
pub(super) fn is_removed_search_field(name: &str) -> bool {
    name == REMOVED_CHIP_POLICY_FIELD || UNREAD_FIELDS.contains(&name)
}

/// Harter Fehler, wenn eine Spec den Chip-Prior einschalten wollte.
pub(super) fn check_removed_search_fields(path: &str, obj: &Map<String, Value>) -> Result<(), String> {
    let Some(value) = obj.get(REMOVED_CHIP_POLICY_FIELD) else { return Ok(()) };
    if value.as_f64() != Some(0.0) {
        return Err(format!(
            "Spec-Datei {path}: '{REMOVED_CHIP_POLICY_FIELD}' ist {value}, der Chip-Prior ist aus der \
             Engine entfernt (PREREG_net_search_design_review.md par.4). Erlaubt ist nur 0 oder ein \
             fehlendes Feld; diese Spec braucht ein aelteres Wheel."
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(value: Value) -> Result<(), String> {
        let mut obj = Map::new();
        obj.insert(REMOVED_CHIP_POLICY_FIELD.to_string(), value);
        check_removed_search_fields("spec.json", &obj)
    }

    #[test]
    fn zero_and_absent_are_accepted_everything_else_is_rejected() {
        check_removed_search_fields("spec.json", &Map::new()).expect("Feld ist optional");
        check(Value::from(0)).expect("0 bleibt ladbar");
        for value in [Value::from(1), Value::from("aus")] {
            let err = check(value).expect_err("nur 0 ist erlaubt");
            assert!(err.contains(REMOVED_CHIP_POLICY_FIELD) && err.contains("par.4"), "{err}");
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
            r#"{{"implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "heuristik_variante": "hv1"{extra}}}"#
        );
        let path = std::env::temp_dir().join(format!("mosaic_test_removed_search_{}.json", std::process::id()));
        std::fs::write(&path, spec).unwrap();
        let result = crate::net_mcts::SearchConfig::from_spec_file(path.to_str().unwrap());
        std::fs::remove_file(&path).ok();
        result.expect("nie gelesene Felder mit beliebigem Wert");
    }
}
