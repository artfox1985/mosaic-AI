//! Spec-Feld der entfernten Blatt-Variante B (`round_transition_leaf`,
//! `PREREG_round_transition_search_sampling.md` par.17.9, negativ). Bestehende
//! und eingefrorene Spec-Dateien tragen es weiter und werden nicht editiert:
//! der Parser nimmt es an, solange es 0 ist.

use serde_json::{Map, Value};

/// Name des entfernten Spec-Felds.
pub(super) const REMOVED_ROUND_TRANSITION_LEAF_FIELD: &str = "round_transition_leaf";

/// Harter Fehler, wenn eine Spec die Variante B einschalten wollte.
pub(super) fn check_removed_round_transition_leaf(path: &str, obj: &Map<String, Value>) -> Result<(), String> {
    let Some(value) = obj.get(REMOVED_ROUND_TRANSITION_LEAF_FIELD) else { return Ok(()) };
    if value.as_f64() != Some(0.0) {
        return Err(format!(
            "Spec-Datei {path}: '{REMOVED_ROUND_TRANSITION_LEAF_FIELD}' ist {value}, die Blatt-Variante B ist aus \
             der Engine entfernt (PREREG_round_transition_search_sampling.md par.17.9). Erlaubt ist nur 0 oder \
             ein fehlendes Feld; diese Spec braucht ein aelteres Wheel."
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(value: Value) -> Result<(), String> {
        let mut obj = Map::new();
        obj.insert(REMOVED_ROUND_TRANSITION_LEAF_FIELD.to_string(), value);
        check_removed_round_transition_leaf("spec.json", &obj)
    }

    #[test]
    fn zero_and_absent_are_accepted_everything_else_is_rejected() {
        check_removed_round_transition_leaf("spec.json", &Map::new()).expect("Feld ist optional");
        check(Value::from(0)).expect("0 bleibt ladbar");
        for value in [Value::from(1), Value::from("aus")] {
            let err = check(value).expect_err("nur 0 ist erlaubt");
            assert!(err.contains(REMOVED_ROUND_TRANSITION_LEAF_FIELD) && err.contains("par.17.9"), "{err}");
        }
    }
}
