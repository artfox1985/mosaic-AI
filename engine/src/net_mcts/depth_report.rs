//! Mittlere Suchtiefe in ENTSCHEIDEN, nur Anzeige (`PREREG_bonus_chip_chance_node.md` par.5).
//!
//! `max_depth` zaehlt jede Baumkante, also auch die Kante vom Zufallsknoten zu seinem Ausgang. Damit saehe eine Suche mit
//! Zufallsknoten tiefer aus, ohne einen Zug weiter vorauszuschauen. Hier zaehlt ein Zufallsknoten nichts und sein Ausgang
//! den Zug, der zu ihm fuehrt. Gewichtet wird je Simulation: jede endet an genau einem Knoten, und dort enden so viele, wie
//! der Knoten mehr Besuche hat als seine Kinder zusammen.
//!
//! Liest den fertigen Baum, kein Netzaufruf, kein Zufall: die Suche bleibt unveraendert.

use super::*;

fn is_chance_node(kind: &DiceNodeKind) -> bool {
    matches!(kind, DiceNodeKind::Chance | DiceNodeKind::ChipRevealChance(_)) || is_stack_chance_kind(kind)
}

/// Entscheide zwischen Wurzel und Blatt, gemittelt ueber die Simulationen im Teilbaum unter `nid` (Wurzel = 0, ihr Kind
/// = 1); `None` ohne Simulation. `parent < child` gilt per Konstruktion, darum genuegt ein Durchlauf.
pub(super) fn mean_decision_depth(nodes: &[Node], nid: usize) -> Option<f64> {
    let mut depth = vec![0u32; nodes.len()];
    let mut inside = vec![false; nodes.len()];
    inside[nid] = true;
    let (mut sum, mut count) = (0.0f64, 0u64);
    for i in 0..nodes.len() {
        if let Some(p) = nodes[i].parent {
            depth[i] = depth[p] + u32::from(!is_chance_node(&nodes[i].dice));
            inside[i] |= inside[p];
        }
        if i == 0 || !inside[i] || is_chance_node(&nodes[i].dice) {
            continue;
        }
        let passed: u32 = nodes[i].children.iter().map(|&c| nodes[c].visits).sum();
        let ended = nodes[i].visits.saturating_sub(passed);
        sum += f64::from(ended) * f64::from(depth[i]);
        count += u64::from(ended);
    }
    (count > 0).then(|| sum / count as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wurzel -> A -> Zufallsknoten -> Ausgang B -> C, dazu ein Blatt D an der Wurzel. In A endet 1 von 5 Simulationen
    /// (Tiefe 1), in B 1 (Tiefe 2, der Zufallsknoten zaehlt nicht), in C 3 (Tiefe 3), in D 5 (Tiefe 1).
    #[test]
    fn chance_nodes_do_not_count_as_a_move() {
        let node = |visits: u32, parent: Option<usize>, children: Vec<usize>, dice: DiceNodeKind| {
            let mut n = super::super::tests::gumbel_test_node(0.5, visits, 0.0, 0);
            (n.parent, n.children, n.dice) = (parent, children, dice);
            n
        };
        let colors = vec![vec![crate::tile::TileColor::Rot]];
        let nodes = vec![
            node(10, None, vec![1, 5], DiceNodeKind::Decision),
            node(5, Some(0), vec![2], DiceNodeKind::Decision),
            node(4, Some(1), vec![3], DiceNodeKind::ChipRevealChance(vec![0])),
            node(4, Some(2), vec![4], DiceNodeKind::ChipRevealOutcome(colors)),
            node(3, Some(3), Vec::new(), DiceNodeKind::Decision),
            node(5, Some(0), Vec::new(), DiceNodeKind::Decision),
        ];
        assert_eq!(mean_decision_depth(&nodes, 0), Some((1.0 + 2.0 + 9.0 + 5.0) / 10.0));
        assert_eq!(mean_decision_depth(&nodes, 1), Some((1.0 + 2.0 + 9.0) / 5.0));
        assert_eq!(mean_decision_depth(&nodes[..1], 0), None);
    }
}
