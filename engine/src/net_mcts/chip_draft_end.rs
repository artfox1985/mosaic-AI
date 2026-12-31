//! Unbekannte Bonusplaettchen am Ende des Draftings (`PREREG_bonus_chip_luck_correction.md` par.6).
//!
//! Waehrend des Draftings rechnet das Netz mit Wahrscheinlichkeiten (`chip_probability.rs`), an dessen Ende ebenso, solange
//! dort nur das Netz bewertet. Rechnet die Suche das Legen selbst durch (`draft_end_needs_colors`), braucht sie echte
//! Farben, und dann gilt dieses Modul. Mit `SearchConfig::chip_probabilities` bewertet darum JEDER Besuch einer
//! Endstellung eine andere Verteilung: die unbekannten Plaettchen ruecken je Besuch einen Platz weiter. Nach so vielen
//! Besuchen, wie Plaettchen unbekannt sind, lag jedes genau einmal an jedem Platz, danach wiederholt sich die Reihe ohne
//! neue Netzaufrufe. Der Mittelwert der Besuche ist damit der Durchschnitt ueber die Verteilungen.
//!
//! Die erste Verteilung haengt an der Knotennummer, nicht an der geratenen Welt; sonst teilten alle nur einmal besuchten
//! Endstellungen eines Baums denselben Irrtum.

use super::*;

/// Farben je Hand, ohne Reihenfolge: alles, was an einer Verteilung fuer die Endstellung zaehlt.
type Hands = [Vec<u8>; 2];

/// Blattwerte EINER Verteilung an einer Endstellung.
#[derive(Debug, Clone)]
pub(super) struct ChipDraw {
    hands: Hands,
    leaf_value: [f64; 2],
    own_leaf_value: [f64; 2],
    win_p_leaf: [f64; 2],
    margin_leaf: Option<MarginMomentsLeaf>,
}

impl ChipDraw {
    fn of(node: &Node) -> Self {
        ChipDraw {
            hands: hands(&node.state),
            leaf_value: node.leaf_value,
            own_leaf_value: node.own_leaf_value,
            win_p_leaf: node.win_p_leaf,
            margin_leaf: node.margin_leaf,
        }
    }

    fn write_to(&self, node: &mut Node) {
        node.leaf_value = self.leaf_value;
        node.own_leaf_value = self.own_leaf_value;
        node.win_p_leaf = self.win_p_leaf;
        node.margin_leaf = self.margin_leaf;
    }
}

fn hands(state: &GameState) -> Hands {
    [0, 1].map(|p| {
        let mut sigs: Vec<u8> = state.players[p].bonus_chips.iter().map(crate::round_end::chip_sig).collect();
        sigs.sort_unstable();
        sigs
    })
}

/// Plaetze der unbekannten Plaettchen, wenn `state` eine Endstellung ist, in der die Suche Farben geraten hat.
fn guessed_places(state: &GameState, cfg: &SearchConfig) -> Option<Vec<ChipPlace>> {
    if cfg.unknown_chip_ids == 0 || state.phase == Phase::Drafting || !draft_end_needs_colors(cfg) {
        return None;
    }
    let (places, n_open) = unknown_places(state, cfg.unknown_chip_ids);
    (n_open > 0).then_some(places)
}

/// Verteilung, mit der ein neuer Knoten `nid` beginnt; jede andere Stellung bleibt, wie sie ist.
pub(super) fn first_chip_draw(state: GameState, cfg: &SearchConfig, nid: usize) -> GameState {
    match guessed_places(&state, cfg) {
        Some(places) => rotated(&state, &places, nid % places.len()),
        None => state,
    }
}

/// Setzt an einer schon besuchten Endstellung die Blattwerte der naechsten Verteilung, vor dem Backprop des Besuchs.
pub(super) fn next_chip_draw(net_policy: &Net, net_value: Option<&Net>, node: &mut Node, cfg: &SearchConfig, ply: u32) {
    if node.visits == 0 {
        return;
    }
    let Some(places) = guessed_places(&node.state, cfg) else { return };
    if node.chip_draws.is_empty() {
        node.chip_draws.push(ChipDraw::of(node));
    }
    let shift = node.visits as usize % places.len();
    if shift >= node.chip_draws.len() {
        let state = rotated(&node.state, &places, shift);
        let key = hands(&state);
        let draw = match node.chip_draws.iter().find(|d| d.hands == key) {
            Some(same) => same.clone(),
            None => ChipDraw::of(&make_node_at(net_policy, net_value, state, node.parent, None, 0.0, node.player_who_acted, cfg, ply)),
        };
        node.chip_draws.push(draw);
    }
    let draw = node.chip_draws[shift].clone();
    draw.write_to(node);
}
