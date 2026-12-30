//! Zufallsknoten beim Aufdecken eines Bonusplaettchens (`PREREG_bonus_chip_chance_node.md`).
//!
//! Die Wurzel raet EINE Verteilung der verdeckten Plaettchen (`determinize.rs`). Ohne diesen Knoten plant die Suche nach
//! dem Leeren einer Fabrik fest mit dem geratenen Plaettchen. Mit `SearchConfig::chip_chance` fuehrt eine Kante, die
//! mindestens ein Plaettchen aufdeckt, auf einen Zufallsknoten: Zustand des Elternknotens, kein Netzaufruf. Jeder Besuch
//! zieht die Farben aus allen Plaettchen, die fuer beide Spieler noch verdeckt sind (Vorrat plus unaufgedeckte
//! Fabrik-Plaettchen); gleiche Farben teilen sich einen Ausgang, denn nur sie gehen in Wertung und Merkmale ein. Der Wert
//! ist der Besuchsmittelwert ueber die Ausgaenge, wie am Wuerfelknoten.
//!
//! Alle Listen sind nach Farben sortiert: der Baum haengt damit nicht davon ab, welche Verteilung die Wurzel geraten hat.
//! Eine Grenze fuer die Zahl der Ausgaenge gibt es absichtlich nicht, sie waere wieder falsche Gewissheit.
//! Nur im Gumbel-Pfad, wie `stack_chance`.

use super::*;
use crate::dome::BonusChip;
use crate::tile::TileColor;

/// Farben der aufgedeckten Plaettchen in Fabrik-Reihenfolge, Schluessel eines Ausgangs.
pub(super) type RevealedColors = Vec<Vec<TileColor>>;

pub(super) fn hidden_factories(state: &GameState) -> impl Iterator<Item = usize> + '_ {
    state.factories.iter().enumerate().filter(|(_, f)| f.bonus_chip.is_some() && !f.bonus_chip_revealed).map(|(i, _)| i)
}

/// Verdeckte Plaettchen je Farbsatz mit Anzahl, nach Farben sortiert; `skip` sind Fabriken, deren Plaettchen in dieser
/// Ziehung schon feststeht.
pub(super) fn hidden_chip_kinds(state: &GameState, skip: &[usize]) -> Vec<(Vec<TileColor>, u32)> {
    let in_factories = hidden_factories(state).filter(|i| !skip.contains(i)).filter_map(|i| state.factories[i].bonus_chip.as_ref());
    let mut kinds: Vec<(Vec<TileColor>, u32)> = Vec::new();
    for chip in state.bonus_chip_pool.iter().chain(in_factories) {
        match kinds.iter_mut().find(|(c, _)| *c == chip.colors) {
            Some((_, n)) => *n += 1,
            None => kinds.push((chip.colors.clone(), 1)),
        }
    }
    kinds.sort_by_key(|(c, _)| c.iter().map(|x| *x as u8).collect::<Vec<_>>());
    kinds
}

/// Liegt auf einer Fabrik ein verdecktes Plaettchen, dessen Farben nicht schon feststehen?
pub(super) fn chip_outcome_is_uncertain(state: &GameState) -> bool {
    hidden_factories(state).next().is_some() && hidden_chip_kinds(state, &[]).len() > 1
}

/// Kann `act` eine Fabrik mit verdecktem Plaettchen leeren? Ein Steinzug nimmt nur EINE Farbe, also muss alles, was dort
/// noch liegt, diese Farbe haben; andere Zuege nehmen keine Steine aus Fabriken. Notwendige Bedingung ohne Zustandskopie,
/// sie spart die Probe in [`chip_reveal_factories`] an fast jeder Kante.
pub(super) fn may_empty_hidden_factory(state: &GameState, act: &Action) -> bool {
    let Action::Stone(m) = act else { return false };
    hidden_factories(state).any(|i| {
        let f = &state.factories[i];
        f.sun_tiles.iter().chain(f.moon_stacks.iter().flatten()).all(|t| *t == m.take.color)
    })
}

/// Fabriken, deren Plaettchen `act` aufdeckt; leer, wenn die Kante kein Zufallsknoten ist (Feld aus, nichts aufgedeckt,
/// oder alle verdeckten Plaettchen farbgleich und der Ausgang damit sicher).
pub(super) fn chip_reveal_factories(state: &GameState, act: &Action, search_config: &SearchConfig) -> Vec<usize> {
    if !search_config.chip_chance || !may_empty_hidden_factory(state, act) || hidden_chip_kinds(state, &[]).len() < 2 {
        return Vec::new();
    }
    let mut g = Game { state: state.clone() };
    if !apply_tree_action(&mut g, act, search_config) {
        return Vec::new();
    }
    hidden_factories(state).filter(|&i| g.state.factories[i].bonus_chip_revealed).collect()
}

/// Haengt fuer eine aufdeckende Kante den Zufallsknoten unter `nid` an; `None` = gewoehnliche Kante.
pub(super) fn try_push_chip_chance_node(
    nodes: &mut Vec<Node>,
    nid: usize,
    act: &Action,
    prior: f32,
    search_config: &SearchConfig,
) -> Option<usize> {
    let revealed = chip_reveal_factories(&nodes[nid].state, act, search_config);
    if revealed.is_empty() {
        return None;
    }
    let cid = push_dice_chance_node(nodes, nid, act.clone(), prior);
    nodes[cid].dice = DiceNodeKind::ChipRevealChance(revealed);
    Some(cid)
}

/// Zieht einen Farbsatz. `visits` sind die bisherigen Besuche je Farbsatz: gezogen wird OHNE Zuruecklegen, bis jedes
/// verdeckte Plaettchen einmal dran war, dann von vorn. Jeder einzelne Besuch bleibt dabei unverzerrt, das Mittel streut
/// aber weniger als mit Zuruecklegen.
pub(super) fn draw_kind<R: Rng + ?Sized>(kinds: &[(Vec<TileColor>, u32)], visits: &[u32], rng: &mut R) -> usize {
    let total: u32 = kinds.iter().map(|(_, n)| n).sum();
    let round = visits.iter().sum::<u32>() / total.max(1) + 1;
    let left: Vec<u32> = kinds.iter().zip(visits).map(|((_, n), v)| (n * round).saturating_sub(*v)).collect();
    let mut r = rng.random_range(0..left.iter().sum::<u32>().max(1));
    for (k, &n) in left.iter().enumerate() {
        if r < n {
            return k;
        }
        r -= n;
    }
    kinds.len() - 1
}

/// Legt ein verdecktes Plaettchen mit `colors` in Fabrik `f`, durch Tausch: die Menge des Verdeckten bleibt gleich.
fn put_kind(state: &mut GameState, f: usize, colors: &[TileColor], skip: &[usize]) {
    let matches = |c: &Option<BonusChip>| c.as_ref().is_some_and(|c| c.colors == colors);
    if matches(&state.factories[f].bonus_chip) {
        return;
    }
    if let Some(i) = state.bonus_chip_pool.iter().position(|c| c.colors == colors) {
        if let Some(chip) = state.factories[f].bonus_chip.as_mut() {
            std::mem::swap(chip, &mut state.bonus_chip_pool[i]);
        }
        return;
    }
    let source = hidden_factories(state).find(|i| !skip.contains(i) && matches(&state.factories[*i].bonus_chip));
    if let Some(i) = source {
        let chip = state.factories[i].bonus_chip.take();
        state.factories[i].bonus_chip = std::mem::replace(&mut state.factories[f].bonus_chip, chip);
    }
}

/// EIN Durchgang durch den Zufallsknoten `cid`: `(Ausgang, neu angelegt)` wie [`stack_chance_step`].
pub(super) fn chip_chance_step<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    nodes: &mut Vec<Node>,
    cid: usize,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Option<(usize, bool)> {
    let DiceNodeKind::ChipRevealChance(revealed) = nodes[cid].dice.clone() else { return None };
    let act = nodes[cid].action.clone()?;
    let find = |nodes: &[Node], key: &RevealedColors| {
        nodes[cid].children.iter().copied().find(|&o| matches!(&nodes[o].dice, DiceNodeKind::ChipRevealOutcome(k) if k == key))
    };
    // Kopie erst, wenn sie gebraucht wird: fuehrt die Ziehung EINES Plaettchens auf einen vorhandenen Ausgang, entfaellt sie.
    let mut drawn: Option<Game> = None;
    let mut key: RevealedColors = Vec::with_capacity(revealed.len());
    for (k, &f) in revealed.iter().enumerate() {
        let kinds = hidden_chip_kinds(drawn.as_ref().map_or(&nodes[cid].state, |g| &g.state), &revealed[..k]);
        // Mehrere Plaettchen auf einmal: unabhaengige Ziehung je Besuch, die Besuche je Ausgang zaehlen Kombinationen.
        let visits: Vec<u32> = kinds
            .iter()
            .map(|(c, _)| if revealed.len() == 1 { find(nodes, &vec![c.clone()]).map_or(0, |o| nodes[o].visits) } else { 0 })
            .collect();
        let colors = kinds[draw_kind(&kinds, &visits, rng)].0.clone();
        key.push(colors.clone());
        if revealed.len() == 1 {
            if let Some(oid) = find(nodes, &key) {
                return Some((oid, false));
            }
        }
        let g = drawn.get_or_insert_with(|| {
            crate::profiling::note_gamestate_clone();
            Game { state: nodes[cid].state.clone() }
        });
        put_kind(&mut g.state, f, &colors, &revealed[..k]);
    }
    if let Some(oid) = find(nodes, &key) {
        return Some((oid, false));
    }
    let mut g = drawn?;
    if !apply_tree_action(&mut g, &act, search_config) {
        return None;
    }
    let mut child_state = g.state;
    child_state.log.clear();
    let kind = DiceNodeKind::ChipRevealOutcome(key);
    Some((push_stack_outcome(net_policy, net_value, nodes, cid, child_state, act, kind, search_config), true))
}
