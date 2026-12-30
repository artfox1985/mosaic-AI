//! Glueckskorrektur beim Aufdecken eines Bonusplaettchens (`PREREG_bonus_chip_luck_correction.md`).
//!
//! Die Wurzel raet EINE Verteilung der verdeckten Plaettchen (`determinize.rs`), und die Suche plant damit weiter. Ein
//! aufdeckender Zug wirkt darum gut oder schlecht, je nachdem, was geraten wurde. Mit
//! `SearchConfig::chip_luck_correction` bewertet das Netz an einem solchen Zug einmal jede Farbe, die dort noch liegen
//! kann, gewichtet nach ihrer Haeufigkeit im Verdeckten; die Differenz "Durchschnitt minus geratenes Plaettchen" geht
//! bei jedem Durchgang oberhalb des Zugs mit in den Wert ein.
//!
//! Anders als der Zufallsknoten (`chip_chance.rs`) bleibt es bei EINEM Teilbaum, die Suche verliert also keine Tiefe.
//! Grenze: die Folgezuege werden weiter mit dem geratenen Plaettchen geplant.
//!
//! Deckt ein Zug mehrere Plaettchen auf, wird je Fabrik einzeln korrigiert, die uebrigen bleiben geraten. Jede dieser
//! Korrekturen hat ueber die Verteilungen gemittelt den Wert 0, die Summe verschiebt also nichts.

use super::*;

/// Zuschlag je Spieler auf alles, was durch diesen Knoten nach oben laeuft.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ChipLuck {
    pub value: [f64; 2],
    pub win_p: [f64; 2],
}

/// Prueft das Zusammenspiel mit den anderen Spec-Feldern; `None` = in Ordnung.
pub(super) fn chip_luck_config_error(on: bool, chip_chance: bool, implicit_minimax_alpha: f64) -> Option<&'static str> {
    match on {
        true if chip_chance => Some("'chip_luck_correction' und 'chip_chance' schliessen einander aus"),
        true if implicit_minimax_alpha != 0.0 => Some("'chip_luck_correction' braucht 'implicit_minimax_alpha' 0"),
        _ => None,
    }
}

/// Fabriken, deren Plaettchen vor dem Zug verdeckt lag und danach offen liegt.
pub(super) fn newly_revealed(before: &GameState, after: &GameState) -> Vec<usize> {
    let hidden = before.factories.iter().map(|f| f.bonus_chip.is_some() && !f.bonus_chip_revealed);
    let open = after.factories.iter().map(|f| f.bonus_chip.is_some() && f.bonus_chip_revealed);
    hidden.zip(open).enumerate().filter(|(_, (h, o))| *h && *o).map(|(i, _)| i).collect()
}

/// Die ANDEREN moeglichen Farbsaetze in Fabrik `f`, je als Zustand mit Anzahl, dazu die Anzahl des geratenen.
fn alternatives(after: &GameState, f: usize) -> (Vec<(GameState, u32)>, u32) {
    let guessed = after.factories[f].bonus_chip.as_ref().map(|c| c.colors.clone()).unwrap_or_default();
    let mut same = 1;
    let mut others = Vec::new();
    for (colors, n) in hidden_chip_kinds(after, &[]) {
        if colors == guessed {
            same += n;
            continue;
        }
        crate::profiling::note_gamestate_clone();
        let mut state = after.clone();
        put_kind(&mut state, f, &colors, &[]);
        others.push((state, n));
    }
    (others, same)
}

/// Blattwerte `(Wert, P(Sieg))` der Zustaende, wie ein gewoehnliches Kind bewertet; `None` bei einem Netzfehler.
fn leaf_values(
    net_policy: &Net,
    net_value: Option<&Net>,
    states: Vec<GameState>,
    child: &Node,
    search_config: &SearchConfig,
    ply: u32,
) -> Option<Vec<([f64; 2], [f64; 2])>> {
    if child.terminal {
        // Ende des Draftings: das ST-Blatt gehoert dazu, darum der Weg des gewoehnlichen Knotens.
        let one = |s| make_node_at(net_policy, net_value, s, child.parent, None, 0.0, child.player_who_acted, search_config, ply);
        return Some(states.into_iter().map(one).map(|n| (n.leaf_value, n.win_p_leaf)).collect());
    }
    let need_other_pass = ACTIVE_LEAF == LeafEval::Net && !search_config.single_pass_at(ply);
    let mut out = Vec::with_capacity(states.len());
    let net = net_value.unwrap_or(net_policy);
    let failed =
        eval_states_as_leaves(states, net, need_other_pass, child, search_config, |n| out.push((n.leaf_value, n.win_p_leaf)));
    (!failed).then_some(out)
}

/// Setzt die Korrektur an einem eben gebauten Kind. Ohne Spec-Feld, ohne Aufdecken oder bei sicherer Farbe geschieht nichts.
pub(super) fn attach_chip_luck(
    net_policy: &Net,
    net_value: Option<&Net>,
    before: &GameState,
    child: &mut Node,
    search_config: &SearchConfig,
    ply: u32,
) {
    if !search_config.chip_luck_correction {
        return;
    }
    let mut luck = ChipLuck { value: [0.0; 2], win_p: [0.0; 2] };
    let mut corrected = false;
    for f in newly_revealed(before, &child.state) {
        let (others, same) = alternatives(&child.state, f);
        if others.is_empty() {
            continue;
        }
        let (states, counts): (Vec<GameState>, Vec<u32>) = others.into_iter().unzip();
        let total = f64::from(same + counts.iter().sum::<u32>());
        let Some(values) = leaf_values(net_policy, net_value, states, child, search_config, ply) else { return };
        for ((value, win_p), n) in values.into_iter().zip(counts) {
            let share = f64::from(n) / total;
            for p in 0..2 {
                luck.value[p] += share * (value[p] - child.leaf_value[p]);
                luck.win_p[p] += share * (win_p[p] - child.win_p_leaf[p]);
            }
        }
        corrected = true;
    }
    child.chip_luck = corrected.then_some(luck);
}

/// Wird ein Knoten zur Wurzel (Teilbaum-Wiederverwendung), liegt sein Plaettchen wirklich offen: die Korrektur entfaellt,
/// auch rueckwirkend aus den schon gezaehlten Durchgaengen.
pub(super) fn settle_chip_luck(node: &mut Node) {
    let Some(luck) = node.chip_luck.take() else { return };
    let (n, p) = (f64::from(node.visits), node.player_who_acted);
    node.value -= n * luck.value[p];
    node.own_value_sum -= n * luck.value[p];
    node.win_p_sum -= n * luck.win_p[p];
}
