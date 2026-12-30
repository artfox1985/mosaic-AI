//! Aufhoeren am Kuppelstapel: die Zahl der ausprobierten Ziehungen waechst mit den Besuchen (`PREREG_stack_outcome_growth.md`).
//!
//! Ersetzt die feste Grenze [`STACK_STOP_OUTCOME_CAP`] in [`stack_chance_step`]:
//! - Der erste Besuch deckt nichts auf. Er zaehlt den Netzwert der Stellung, in der die gezogenen Platten noch verdeckt sind (den der
//!   Zufallsknoten vom Elternknoten traegt), und braucht keinen Netzaufruf.
//! - Danach gilt EINE Regel: jede ausprobierte Ziehung soll so viele Besuche bekommen, wie es Ziehungen gibt. Bei `k` Ziehungen sind das
//!   `k * k` Besuche; erst wenn sie erreicht sind, kommt die naechste dazu. Breite und Tiefe wachsen so gleich schnell, ohne eigene Zahl.
//! - Zwischen den vorhandenen Ziehungen geht der Besuch an die am wenigsten besuchte: sie sind gleich wahrscheinlich.
//!
//! Der Wert des Knotens bleibt das Mittel der Ziehungen ([`rebalance_stack_chance_value`]); sobald es eine gibt, ersetzt es die erste Schaetzung.

use super::*;

/// Vorab-Pruefung der Spec: das Feld aendert nur den Zufallsknoten, ohne ihn haette es keine Wirkung.
pub(super) fn stack_outcome_growth_config_error(growth: bool, stack_chance: bool) -> Option<String> {
    (growth && !stack_chance).then(|| "'stack_outcome_growth' 1 braucht 'stack_chance' 1".to_string())
}

/// Was der naechste Besuch am Aufhoeren-Zufallsknoten tut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StopVisit {
    /// Beim Netzwert der verdeckten Stellung bleiben.
    Hidden,
    /// Eine frische Ziehung aufdecken.
    Draw,
    /// Diese vorhandene Ziehung (Knotenindex) weiter vertiefen.
    Deepen(usize),
}

pub(super) fn next_stop_visit(nodes: &[Node], cid: usize) -> StopVisit {
    let node = &nodes[cid];
    if node.visits == 0 {
        return StopVisit::Hidden;
    }
    let k = node.children.len() as u64;
    if k * k < node.visits as u64 {
        return StopVisit::Draw;
    }
    let least = node.children.iter().copied().min_by_key(|&c| nodes[c].visits);
    least.map_or(StopVisit::Draw, StopVisit::Deepen)
}
