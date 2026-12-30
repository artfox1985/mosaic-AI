//! Knotenarten und Simulationszaehler je Knotenart (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

// ── Sims je Knotenart (PREREG_entity_search_generations.md par.4d, Arm R2) ──

/// Art eines Drafting-Entscheidungsknotens, bestimmt aus der Menge der legalen
/// Aktionsarten ([`node_kind_of`]). Dieselbe Einteilung wie die Zaehlung in
/// par.4d (Tabelle "Arm R2").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeKind {
    /// Alles, was keine der vier Teilstufen unten ist (Steine, Platte nehmen,
    /// Chips, gemischte Listen mit Stapel-Blick).
    Main,
    /// Nur `ChooseDomeRotation` (Stufe 2 der Kuppelwahl).
    Rotation,
    /// Nur `ChooseMoonTop` (Mondstapel-Reihenfolge).
    MoonOrder,
    /// Nur {`DrawStackPeek`, `StopDrawStack`} oder nur `ChooseDrawStackSlot`
    /// oder nur `ChooseReturnFirst` (Teilknoten des Stapelzugs).
    StackSub,
    /// Nur `ChooseDomeSlot` (Kuppelwahl aus der Auslage ohne andere Aktion).
    SlotOnly,
}

impl NodeKind {
    /// Alle Knotenarten in fester Reihenfolge (Index = [`Self::index`]).
    pub const ALL: [NodeKind; 5] =
        [NodeKind::Main, NodeKind::Rotation, NodeKind::MoonOrder, NodeKind::StackSub, NodeKind::SlotOnly];

    /// Schluessel im Spec-Feld `node_kind_net_sims` und in der Logzeile `[node_sims]`.
    pub fn name(self) -> &'static str {
        match self {
            NodeKind::Main => "main",
            NodeKind::Rotation => "rotation",
            NodeKind::MoonOrder => "moon_order",
            NodeKind::StackSub => "stack_sub",
            NodeKind::SlotOnly => "slot_only",
        }
    }

    /// Umkehrung von [`Self::name`].
    pub fn from_name(name: &str) -> Option<NodeKind> {
        NodeKind::ALL.into_iter().find(|k| k.name() == name)
    }

    /// Position in [`Self::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }
}

/// Knotenart einer legalen Aktionsliste (par.4d Arm R2). Die EINZIGE Stelle
/// dieser Zuordnung; Abgleich mit der Zaehlung der Prereg in par.10.20.
pub fn node_kind_of(actions: &[Action]) -> NodeKind {
    let all = |pred: fn(&Action) -> bool| !actions.is_empty() && actions.iter().all(pred);
    if all(|a| matches!(a, Action::ChooseDomeRotation(_))) {
        NodeKind::Rotation
    } else if all(|a| matches!(a, Action::ChooseMoonTop(_))) {
        NodeKind::MoonOrder
    } else if all(|a| matches!(a, Action::DrawStackPeek | Action::StopDrawStack))
        || all(|a| matches!(a, Action::ChooseDrawStackSlot(_)))
        || all(|a| matches!(a, Action::ChooseReturnFirst(_)))
    {
        NodeKind::StackSub
    } else if all(|a| matches!(a, Action::ChooseDomeSlot(_))) {
        NodeKind::SlotOnly
    } else {
        NodeKind::Main
    }
}

/// Sims je Knotenart, Wert von [`SearchConfig::node_kind_net_sims`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeKindSims {
    pub main: u32,
    pub rotation: u32,
    pub moon_order: u32,
    pub stack_sub: u32,
    pub slot_only: u32,
}

impl NodeKindSims {
    /// Sims der Knotenart `kind`.
    pub fn get(&self, kind: NodeKind) -> u32 {
        match kind {
            NodeKind::Main => self.main,
            NodeKind::Rotation => self.rotation,
            NodeKind::MoonOrder => self.moon_order,
            NodeKind::StackSub => self.stack_sub,
            NodeKind::SlotOnly => self.slot_only,
        }
    }

    pub(super) fn slot_mut(&mut self, kind: NodeKind) -> &mut u32 {
        match kind {
            NodeKind::Main => &mut self.main,
            NodeKind::Rotation => &mut self.rotation,
            NodeKind::MoonOrder => &mut self.moon_order,
            NodeKind::StackSub => &mut self.stack_sub,
            NodeKind::SlotOnly => &mut self.slot_only,
        }
    }
}

/// Beleg-Zaehler je Spieler, Runde (1-5) und Knotenart (par.4d Arm R2, Auftrag
/// "die Suche faehrt je Knotenart die gesetzten Sims"): Suchen, Summe des
/// uebergebenen Budgets, Summe der wirklich gelaufenen Simulationen
/// ([`search_simulations_executed`]). Gefuellt nur im Arena-Einstieg
/// (`self_play::net_arena_choose_action_with_tree`), ausgegeben als EINE
/// Logzeile `[node_sims]` je Partie und nur, wenn mindestens eine Seite
/// `node_kind_net_sims` setzt (sonst bleibt das Log bitgleich).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NodeSimsCell {
    pub searches: u64,
    pub budget: u64,
    pub executed: u64,
}

/// Zaehler einer Partie je Spieler: `configured` = die Seite setzt
/// `node_kind_net_sims`; `cells[runde - 1][knotenart]`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NodeSimsDiag {
    pub configured: bool,
    pub cells: [[NodeSimsCell; 5]; 5],
}

thread_local! {
    pub(super) static NODE_SIMS_DIAG: std::cell::Cell<[NodeSimsDiag; 2]> =
        std::cell::Cell::new([NodeSimsDiag::default(); 2]);
    /// Zahl der Wurzel-Simulationen (`visit_candidate!` im Gumbel-Rumpf) seit
    /// Thread-Start; nur gelesen, nie zurueckgesetzt, Differenzen um eine
    /// Suche herum ergeben deren Simulationen. Kein Einfluss auf die Suche.
    pub(super) static SEARCH_SIMULATIONS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Stand des thread-lokalen Simulationszaehlers (siehe `SEARCH_SIMULATIONS`).
pub fn search_simulations_executed() -> u64 {
    SEARCH_SIMULATIONS.with(|c| c.get())
}

/// Traegt eine Suche in den Beleg-Zaehler ein (siehe [`NodeSimsDiag`]).
pub(crate) fn note_node_sims(
    state: &GameState,
    actions: &[Action],
    search_config: &SearchConfig,
    budget: u32,
    executed: u64,
) {
    let player = state.current_player;
    let round = state.round_number as usize;
    if player >= 2 || !(1..=5).contains(&round) {
        return;
    }
    let kind = node_kind_of(actions);
    NODE_SIMS_DIAG.with(|c| {
        let mut d = c.get();
        // `early_stop` aendert die gelaufenen Sims: dann erscheint die Zeile auch ohne Knotenart-Sims.
        d[player].configured |= search_config.node_kind_net_sims.is_some() || search_config.early_stop.is_some();
        let cell = &mut d[player].cells[round - 1][kind.index()];
        cell.searches += 1;
        cell.budget += u64::from(budget);
        cell.executed += executed;
        c.set(d);
    });
}

/// Liest den Beleg-Zaehler aus und setzt ihn zurueck (Muster
/// [`take_tree_reuse_diag`]).
pub fn take_node_sims_diag() -> [NodeSimsDiag; 2] {
    NODE_SIMS_DIAG.with(|c| c.replace([NodeSimsDiag::default(); 2]))
}

/// Logzeile `[node_sims]` einer Partie, `None`, wenn keine Seite
/// `node_kind_net_sims` setzt. Je Spieler `p0` / `p1`, `cfg` = Feld gesetzt,
/// danach je belegter Zelle `r<runde>.<knotenart>=<suchen>:<budget>:<gelaufen>`.
pub fn format_node_sims_line(diag: &[NodeSimsDiag; 2]) -> Option<String> {
    if !diag.iter().any(|d| d.configured) {
        return None;
    }
    let side = |d: &NodeSimsDiag| {
        let mut parts = vec![if d.configured { "cfg".to_string() } else { "base".to_string() }];
        for (r, row) in d.cells.iter().enumerate() {
            for kind in NodeKind::ALL {
                let c = row[kind.index()];
                if c.searches > 0 {
                    parts.push(format!("r{}.{}={}:{}:{}", r + 1, kind.name(), c.searches, c.budget, c.executed));
                }
            }
        }
        parts.join(" ")
    };
    Some(format!("[node_sims] p0 {} | p1 {}", side(&diag[0]), side(&diag[1])))
}
