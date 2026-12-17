//! Aufzeichnung der tatsächlich gespielten Aktion (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

thread_local! {
    /// Test-Override fuer [`record_played_action_enabled`], thread-lokal (Muster
    /// `net_mcts::ROOT_CHILD_Q_OVERRIDE`): ein Test darf den prozessweit
    /// gecachten Env-Wert nicht fuer parallel laufende Tests festlegen.
    static RECORD_PLAYED_ACTION_OVERRIDE: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// `MOSAIC_RECORD_PLAYED_ACTION=1` (`PREREG_entity_g2_generation_sims.md` par.4c,
/// Zugvergleich Tessa @100 gegen @400, `tools/probes/swarm_move_agreement.py`):
/// zwei additive Record-Felder am Drafting-Record der Spielschleife,
/// `played_action` (die tatsaechlich angewandte Aktion, env-dict des
/// Vor-Zustands) und `teacher_action` (die Aktion, die die Lehrer-Suche
/// gespielt haette; nur auf Records mit Lehrer-Ziel). Nur `=1` schaltet ein;
/// Default AUS, dann sind die Records byte-identisch zum Bestand. Weder Zug
/// noch Ziel noch RNG-Verbrauch haengen am Knopf (reines Mitschreiben).
pub(crate) fn record_played_action_enabled() -> bool {
    RECORD_PLAYED_ACTION_OVERRIDE.with(|c| c.get()).unwrap_or_else(record_played_action_enabled_env)
}

fn record_played_action_enabled_env() -> bool {
    static CELL: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CELL.get_or_init(|| {
        matches!(std::env::var("MOSAIC_RECORD_PLAYED_ACTION").ok().as_deref().map(str::trim), Some("1"))
    })
}

#[cfg(test)]
pub(crate) fn set_record_played_action_override_for_test(v: Option<bool>) {
    RECORD_PLAYED_ACTION_OVERRIDE.with(|c| c.set(v));
}

/// Record-Feld `played_action`: `Some(env-dict)` nur bei aktivem Knopf
/// ([`record_played_action_enabled`]), sonst `None` (Bestand ohne Feld, und
/// `action_to_env_dict` wird gar nicht erst aufgerufen).
pub(super) fn played_action_field(state: &GameState, a: &Action) -> Option<Value> {
    if record_played_action_enabled() {
        Some(action_to_env_dict(state, a))
    } else {
        None
    }
}
