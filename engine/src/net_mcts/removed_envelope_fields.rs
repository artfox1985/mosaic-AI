//! Spec-Felder der entfernten Huelle (geometrische Einhuellende,
//! `PREREG_entity_g4_experiment_plan.md` par.12u). Bestehende Spec-Dateien
//! tragen sie weiter und werden nicht editiert: der Parser nimmt sie an,
//! solange die drei Gewichte fehlen oder 0 sind. Dann hatte die Huelle keine
//! Wirkung, und die uebrigen Felder sind mit jedem Wert wirkungslos.

use serde_json::{Map, Value};

/// Die drei Gewichte, die die Huelle eingeschaltet haben.
const REMOVED_ENVELOPE_WEIGHTS: [&str; 3] =
    ["envelope_search_c", "envelope_tiling_w", "envelope_tiling_value_w"];

/// Felder, die nur bei einem Gewicht ungleich 0 etwas bewirken konnten.
const REMOVED_ENVELOPE_SETTINGS: [&str; 7] = [
    "envelope_profile",
    "envelope_projection_mode",
    "envelope_flush_w",
    "envelope_hull_form",
    "special_row6_w",
    "dead_cell_w",
    "out_wild_w",
];

/// Gehoert `name` zu den entfernten Feldern (also kein unbekanntes Feld)?
pub(super) fn is_removed_envelope_field(name: &str) -> bool {
    REMOVED_ENVELOPE_WEIGHTS.contains(&name) || REMOVED_ENVELOPE_SETTINGS.contains(&name)
}

/// Harter Fehler, wenn eine Spec die Huelle einschalten wollte.
pub(super) fn check_removed_envelope_fields(path: &str, obj: &Map<String, Value>) -> Result<(), String> {
    for name in REMOVED_ENVELOPE_WEIGHTS {
        let Some(value) = obj.get(name) else { continue };
        if value.as_f64() != Some(0.0) {
            return Err(format!(
                "Spec-Datei {path}: '{name}' ist {value}, die Huelle ist aus der Engine entfernt \
                 (PREREG_entity_g4_experiment_plan.md par.12u). Erlaubt ist nur 0 oder ein \
                 fehlendes Feld; diese Spec braucht das Wheel ihres eingefrorenen Champions \
                 bzw. ein aelteres Wheel."
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net_mcts::SearchConfig;

    const REQUIRED: &str = r#""implicit_minimax_alpha": 0.0, "long_row_init_shaping_w": 0.0, "score_utility_c": 0.0, "score_utility_b": 20.0, "heuristik_variante": "hv1""#;

    /// Laedt eine Minimal-Spec mit den angehaengten Feldern ueber den echten Spec-Leser.
    fn load(tag: &str, extra: &str) -> Result<SearchConfig, String> {
        let path = std::env::temp_dir()
            .join(format!("mosaic_test_removed_envelope_{tag}_{}.json", std::process::id()));
        std::fs::write(&path, format!("{{{REQUIRED}{extra}}}")).unwrap();
        let result = SearchConfig::from_spec_file(path.to_str().unwrap());
        std::fs::remove_file(&path).ok();
        result
    }

    #[test]
    fn champion_spec_with_removed_fields_is_read() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../models/g4-b20s2_leafeu.spec.json");
        SearchConfig::from_spec_file(path).expect("die Champion-Spec muss laden");
    }

    #[test]
    fn spec_without_removed_fields_is_read() {
        load("absent", "").expect("alle zehn Felder sind optional");
    }

    #[test]
    fn each_nonzero_weight_is_rejected() {
        for name in REMOVED_ENVELOPE_WEIGHTS {
            let err = load("nonzero", &format!(r#", "{name}": 0.5"#)).expect_err(name);
            assert!(err.contains(name) && err.contains("0.5"), "Feld und Wert nennen: {err}");
            assert!(err.contains("par.12u") && err.contains("Wheel"), "Grund und Ausweg nennen: {err}");
        }
    }

    #[test]
    fn non_numeric_weight_is_rejected() {
        for name in REMOVED_ENVELOPE_WEIGHTS {
            let err = load("text", &format!(r#", "{name}": "aus""#)).expect_err(name);
            assert!(err.contains(name), "{err}");
        }
    }

    #[test]
    fn other_removed_fields_accept_any_value_at_zero_weights() {
        let mut extra = String::new();
        for name in REMOVED_ENVELOPE_WEIGHTS {
            extra.push_str(&format!(r#", "{name}": 0"#));
        }
        for name in REMOVED_ENVELOPE_SETTINGS {
            extra.push_str(&format!(r#", "{name}": "beliebig""#));
        }
        load("settings", &extra).expect("wirkungslose Felder mit beliebigem Wert");
    }

    #[test]
    fn unknown_field_is_still_rejected() {
        let err = load("unknown", r#", "envelope_new_w": 0.0"#).expect_err("unbekanntes Feld");
        assert!(err.contains("unbekanntes Feld 'envelope_new_w'"), "{err}");
    }
}
