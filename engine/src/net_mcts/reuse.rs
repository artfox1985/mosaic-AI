//! Baum-Wiederverwendung zwischen Zuegen (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

// ── Tree Reuse (PREREG_tree_reuse.md par.2, ENTWURF 2026-10-05) ─────────────
//
// STAND: ENTWURF, NICHT KOMPILIERT, NICHT GEMESSEN. Geschrieben waehrend einer
// exklusiven Erzeugung ohne Build; erst nach dem Kompilat und den Abnahmen unten
// darf der Knopf in eine Arena.
//
// Bauform: der Arena-Agent (`self_play::NetArenaAgent`) haelt je Seite und Partie
// ein `Option<RetainedTree>` = den GANZEN Baum seiner letzten Suche. Beim
// naechsten eigenen Entscheid sucht [`take_reuse_start`] darin einen Knoten, an
// dem diese Seite zieht und dessen Zustand zum echten Zustand passt
// ([`retained_world_matches`]); dessen Teilbaum wird die neue Wurzel. Kein Treffer
// (Gegnerzug nicht expandiert, Rundenwechsel, verdeckte Information anders
// aufgedeckt, Bauer-Vorzug mit anderem Zug, Mondstapel-Nachsuche mit anderer
// Reihenfolge) = frische Suche, exakt der Bestandsweg. Die Kanten werden also
// nicht einzeln (eigener Zug, dann Gegnerzug) abgelaufen, sondern ueber den
// ZUSTAND gesucht -- das deckt mehrstufige Zuege (Kuppelwahl in zwei Stufen,
// Stapel-Zug, Ein-Aktion-Kurzschluss ohne Suche) mit ab, ohne den Zugverlauf
// zwischen zwei Entscheiden kennen zu muessen.
//
// Welt: die Suche determinisiert ihre Wurzel EINMAL je Suche
// (`DETERMINIZE_ROOT_HIDDEN_INFO`). Ein uebernommener Teilbaum lebt in der Welt
// der Suche, die ihn gebaut hat; seine Statistiken sind nur in DIESER Welt
// gueltig. Darum zieht eine Reuse-Suche KEINE neue Welt, sondern sucht in der
// alten weiter -- zulaessig nur, solange die alte Welt mit allem vereinbar ist,
// was seitdem sichtbar wurde (Pruefung in `retained_world_matches`). Eintrag in
// `docs/architecture_reference.md`, Abschnitt "Wo der Code Information
// ABSICHTLICH vernichtet".
//
// Budget: `sims` zaehlt nur NEUE Simulationen (`budget_used` im Gumbel-Rumpf);
// uebernommene Besuche zaehlt [`TreeReuseDiag::retained_visits`] getrennt.
//
// ABNAHMEN (par.2, Pflicht vor jeder Arena; keine davon gelaufen):
//  1. Knopf aus BYTE-GLEICH: Lib-Suite gruen; Netz-Paritaets-Fixture und Golden
//     Probe unveraendert. Der Bestandsweg betritt keinen neuen Zweig:
//     `tree_reuse == false` -> `net_arena_choose_action` -> unveraenderter
//     `net_search_drafting_action`; im Gumbel-Rumpf sind `retained_root` und
//     `survivors_out` `None` (keine RNG-Ziehung mehr oder weniger, keine
//     Allokation: `Vec::new()` allokiert nicht).
//  2. Anker: `/mosaic-anchor-invariance`, Drift UND Konservierung (die Heuristik-
//     Bahn ist unberuehrt, die Pruefung ist trotzdem Pflicht je Wheel).
//  3. Determinismus: zwei Laeufe mit Knopf AN und gleichen Seeds byte-gleich
//     (gehaltener Baum lebt im Agenten der Partie, keine Prozess-Globale ausser
//     dem thread-lokalen Diagnosezaehler).
//  4. Gleichwertigkeit "an, kein Treffer": eine Suche ohne Treffer ist der
//     Bestandsweg; Test: Wurzelstatistik identisch zu `build_net_tree` bei
//     gleichem Seed.
//  5. Reuse-Invarianten (Unit-Tests zu schreiben): `extract_subtree` erhaelt
//     Besuche/Werte und Eltern-Kind-Konsistenz; `take_reuse_start` trifft den
//     Folgezustand nach (eigener Zug, Gegnerzug) und verwirft ihn, sobald eine
//     verdeckte Information anders aufgedeckt ist; nach einer Reuse-Suche gilt
//     Summe der neuen Wurzel-Besuche == `sims`.
//  6. Kostentor: s je Partie mit und ohne Knopf, 2 x 20 Paare; dazu Trefferquote
//     und Speicher aus `[tree_reuse]` im Partie-Log.

/// Zwischen zwei Entscheiden DERSELBEN Seite gehaltener Suchbaum (der ganze
/// Baum der letzten Suche, `nodes[0]` = deren Wurzel). Lebt im Arena-Agenten
/// einer Partie, nie prozessweit.
pub struct RetainedTree {
    pub(super) nodes: Vec<Node>,
}

impl RetainedTree {
    /// Knotenzahl, fuer Diagnose und Speicherabschaetzung.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
}

/// Diagnose der Teilbaum-Wiederverwendung JE SPIELER einer Partie: Suchen mit
/// Knopf an, davon mit Treffer, Summe der uebernommenen Wurzelbesuche, Summe
/// der neuen Simulationen (Budget). Thread-lokal, Muster `MOON_ORDER_DIAG`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TreeReuseDiag {
    pub searches: u64,
    pub reused: u64,
    pub retained_visits: u64,
    pub new_sims: u64,
    /// Fehltreffer nach Grund (`PREREG_tree_reuse.md` par.5.6 (b)); Summe der
    /// vier = `searches - reused`. Nur Zaehlung, kein Einfluss auf die Suche.
    pub miss_no_tree: u64,
    pub miss_no_node: u64,
    pub miss_world: u64,
    pub miss_visible: u64,
}

impl TreeReuseDiag {
    const ZERO: Self = Self {
        searches: 0,
        reused: 0,
        retained_visits: 0,
        new_sims: 0,
        miss_no_tree: 0,
        miss_no_node: 0,
        miss_world: 0,
        miss_visible: 0,
    };
}

/// Grund eines Fehltreffers von [`take_reuse_start`] (par.5.6 (b)).
/// `NoTree`: es wurde kein Baum gehalten (erste Suche der Seite, oder der
/// vorige Entscheid war ohne Reuse). `NoNode`: Baum gehalten, aber kein
/// Kandidatenknoten (gleiche Runde, Drafting, Suchender am Zug, Besuche > 0,
/// Entscheidungsknoten). `World`: mindestens ein Kandidat passt SICHTBAR, die
/// verdeckten Teile der damaligen Welt weichen aber ab (hier haette die
/// welt-tolerante Variante etwas zu holen). `Visible`: Kandidaten da, aber
/// keiner passt im Sichtbaren. Abgrenzung World/Visible ist eine Naeherung
/// (siehe [`classify_world_mismatch`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ReuseMiss {
    NoTree,
    NoNode,
    World,
    Visible,
}

thread_local! {
    static TREE_REUSE_DIAG: std::cell::Cell<[TreeReuseDiag; 2]> =
        const { std::cell::Cell::new([TreeReuseDiag::ZERO; 2]) };
}

/// Liest die Zaehler aus und setzt sie zurueck (Begruendung wie bei
/// [`take_moon_order_diag`]). Bei Knopf aus bleiben sie `ZERO`.
pub fn take_tree_reuse_diag() -> [TreeReuseDiag; 2] {
    TREE_REUSE_DIAG.with(|c| c.replace([TreeReuseDiag::ZERO; 2]))
}

/// DAgger-Lehrer (`self_play::teacher_drafting_label`): fuehrt `f` aus und
/// stellt danach die drei thread-lokalen Such-Diagnosezaehler
/// (`MOON_ORDER_DIAG`, `TREE_REUSE_DIAG`, `RT_LEAF_DIAG`) auf den Stand VOR `f`
/// zurueck. Die Zaehler landen am Partieende als Zeilen im Partie-Log
/// (`unified_game_loop`); eine zusaetzliche Suche, die nur ein Ziel liefert und
/// keinen Zug spielt, darf sie nicht bewegen, sonst unterschiede sich der
/// Zustand der Partie mit Lehrer von dem ohne.
pub(crate) fn with_search_diagnostics_isolated<T>(f: impl FnOnce() -> T) -> T {
    let moon = MOON_ORDER_DIAG.with(|c| c.get());
    let reuse = TREE_REUSE_DIAG.with(|c| c.get());
    let rt = RT_LEAF_DIAG.with(|c| c.get());
    let out = f();
    MOON_ORDER_DIAG.with(|c| c.set(moon));
    TREE_REUSE_DIAG.with(|c| c.set(reuse));
    RT_LEAF_DIAG.with(|c| c.set(rt));
    out
}

pub(super) fn note_tree_reuse(player: usize, retained_visits: Option<u32>, new_sims: u32, miss: Option<ReuseMiss>) {
    if player >= 2 {
        return;
    }
    TREE_REUSE_DIAG.with(|c| {
        let mut d = c.get();
        d[player].searches += 1;
        d[player].new_sims += u64::from(new_sims);
        if let Some(v) = retained_visits {
            d[player].reused += 1;
            d[player].retained_visits += u64::from(v);
        }
        match miss {
            Some(ReuseMiss::NoTree) => d[player].miss_no_tree += 1,
            Some(ReuseMiss::NoNode) => d[player].miss_no_node += 1,
            Some(ReuseMiss::World) => d[player].miss_world += 1,
            Some(ReuseMiss::Visible) => d[player].miss_visible += 1,
            None => {}
        }
        c.set(d);
    });
}

/// Passt der Zustand `world` eines gehaltenen Knotens zum ECHTEN Zustand `real`,
/// gesehen vom Suchenden `viewer`?
///
/// `world` traegt die verdeckte Information der damaligen Determinisierung,
/// `real` die echte. Verglichen wird deshalb so: (a) die Struktur der
/// verdeckten Bestaende muss gleich sein (Stapellaenge, Multimenge der Platten,
/// Wissensbloecke, eigene Rueckgabe-Bloecke positionsgleich, Typ der obersten
/// Platte; dieselben Fabriken mit verdecktem Chip und dieselbe Multimenge
/// verdeckter Chips); (b) danach werden die verdeckten Felder der Welt in eine
/// Kopie des echten Zustands eingesetzt und der Rest per
/// `serialize::state_to_json_exact` verglichen. Wurde seit der Suche etwas
/// aufgedeckt, das in der Welt anders lag (gezogene Platte, aufgedeckter Chip),
/// unterscheidet sich der oeffentliche Teil und der Knoten faellt raus.
///
/// Der Vergleich ist bewusst KONSERVATIV: verdeckte Information, die hier nicht
/// eingesetzt wird (etwa gezogene, fuer den Suchenden verdeckte Platten des
/// Gegners), fuehrt zu "kein Treffer" und damit zur frischen Suche, nie zu einem
/// falschen Treffer. UNGEPRUEFT: ob `state_to_json_exact` jedes Feld traegt, das
/// die Suche liest (ein nicht serialisiertes Feld koennte einen falschen Treffer
/// zulassen; Gegenmittel ist Abnahme 5).
pub(super) fn retained_world_matches(real: &GameState, world: &GameState, viewer: usize) -> bool {
    if real.factories.len() != world.factories.len()
        || real.dome_tile_pool.len() != world.dome_tile_pool.len()
        || real.dome_pool_known_blocks != world.dome_pool_known_blocks
    {
        return false;
    }
    let pool_ids = |s: &GameState| -> Vec<usize> {
        let mut v: Vec<usize> = s.dome_tile_pool.iter().map(|t| t.tile_id).collect();
        v.sort_unstable();
        v
    };
    if pool_ids(real) != pool_ids(world) {
        return false;
    }
    // Eigene Rueckgabe-Bloecke laesst die Determinisierung stehen
    // (`state::determinize_dome_pool`), also muessen sie positionsgleich sein.
    let mut start = real.dome_pool_unknown_prefix_len();
    for block in &real.dome_pool_known_blocks {
        let end = (start + block.len).min(real.dome_tile_pool.len());
        if block.returner == viewer && real.dome_tile_pool[start..end] != world.dome_tile_pool[start..end] {
            return false;
        }
        start = end;
    }
    let top_type = |s: &GameState| s.dome_tile_pool.first().map(|t| t.is_special_type());
    if top_type(real) != top_type(world) {
        return false;
    }
    let hidden_slots = |s: &GameState| -> Vec<usize> {
        s.factories
            .iter()
            .enumerate()
            .filter(|(_, f)| f.bonus_chip.is_some() && !f.bonus_chip_revealed)
            .map(|(i, _)| i)
            .collect()
    };
    let slots = hidden_slots(real);
    if slots != hidden_slots(world) {
        return false;
    }
    let hidden_chip_ids = |s: &GameState| -> Vec<usize> {
        let mut v: Vec<usize> = s.bonus_chip_pool.iter().map(|c| c.chip_id).collect();
        v.extend(slots.iter().filter_map(|&i| s.factories[i].bonus_chip.as_ref().map(|c| c.chip_id)));
        v.sort_unstable();
        v
    };
    if hidden_chip_ids(real) != hidden_chip_ids(world) {
        return false;
    }
    let mut grafted = real.clone();
    grafted.log.clear();
    grafted.dome_tile_pool = world.dome_tile_pool.clone();
    grafted.bonus_chip_pool = world.bonus_chip_pool.clone();
    for &i in &slots {
        grafted.factories[i].bonus_chip = world.factories[i].bonus_chip.clone();
    }
    crate::serialize::state_to_json_exact(&grafted, false) == crate::serialize::state_to_json_exact(world, false)
}

/// Nur Diagnose (par.5.6 (b)), NACH einem Fehlschlag von
/// [`retained_world_matches`]: passt der Knoten im SICHTBAREN und weicht nur das
/// Verdeckte ab (`true`, Grund "Welt"), oder weicht schon das Sichtbare ab
/// (`false`)? Naeherung: die verdeckten Felder der Welt (Stapel, Chip-Pool,
/// verdeckte Chips der echten verdeckten Plaetze) werden ohne Struktur-Pruefung
/// in eine Kopie des echten Zustands gesetzt; stimmt dann der Rest
/// (`state_to_json_exact`), gilt der Knoten als sichtbar passend. Ein Stapel,
/// aus dem sichtbar etwas gezogen wurde, landet dadurch unter "Welt" statt
/// "sichtbar" (UNGEPRUEFT, wie oft); Fabrikzahl und Wissensbloecke zaehlen als
/// sichtbar.
fn classify_world_mismatch(real: &GameState, world: &GameState) -> bool {
    if real.factories.len() != world.factories.len() || real.dome_pool_known_blocks != world.dome_pool_known_blocks {
        return false;
    }
    let mut grafted = real.clone();
    grafted.log.clear();
    grafted.dome_tile_pool = world.dome_tile_pool.clone();
    grafted.bonus_chip_pool = world.bonus_chip_pool.clone();
    for (i, f) in real.factories.iter().enumerate() {
        if f.bonus_chip.is_some() && !f.bonus_chip_revealed {
            grafted.factories[i].bonus_chip = world.factories[i].bonus_chip.clone();
        }
    }
    crate::serialize::state_to_json_exact(&grafted, false) == crate::serialize::state_to_json_exact(world, false)
}

/// Schneidet den Teilbaum unter `new_root` heraus und nummeriert ihn neu
/// (Breitensuche, `new_root` wird Index 0 ohne Eltern und ohne Kantenaktion).
/// Besuche, Werte, Prioren und `untried` bleiben unveraendert.
fn extract_subtree(nodes: Vec<Node>, new_root: usize) -> Vec<Node> {
    let mut slots: Vec<Option<Node>> = nodes.into_iter().map(Some).collect();
    let mut order: Vec<usize> = vec![new_root];
    let mut i = 0;
    while i < order.len() {
        if let Some(n) = slots[order[i]].as_ref() {
            order.extend(n.children.iter().copied());
        }
        i += 1;
    }
    let mut new_id = vec![usize::MAX; slots.len()];
    for (k, &old) in order.iter().enumerate() {
        new_id[old] = k;
    }
    let mut out = Vec::with_capacity(order.len());
    for &old in &order {
        let mut n = slots[old].take().expect("extract_subtree: Knoten zweimal im Teilbaum (kein Baum?)");
        n.parent = if old == new_root { None } else { n.parent.map(|p| new_id[p]) };
        for c in n.children.iter_mut() {
            *c = new_id[*c];
        }
        out.push(n);
    }
    out[0].action = None;
    out
}

/// Startbaum fuer die naechste Suche aus einem gehaltenen Baum, oder `None`
/// (frisch). Kandidaten sind alle Knoten ausser der alten Wurzel, an denen der
/// Suchende (`real.current_player`) in derselben Runde im Drafting zieht, mit
/// mindestens einem Besuch, ohne Zufallsknoten-Rolle; unter mehreren Treffern
/// gewinnt der meistbesuchte (Gleichstand: kleinerer Index). Verwaiste Knoten
/// frueherer Reuse-Suchen (nicht gezogene alte Wurzelkinder) sind zulaessig:
/// ihre Statistik gehoert zu ihrem Zustand in derselben Welt.
pub(super) fn take_reuse_start(tree: Option<RetainedTree>, real: &GameState) -> (Option<Vec<Node>>, Option<ReuseMiss>) {
    let Some(tree) = tree else {
        return (None, Some(ReuseMiss::NoTree));
    };
    let nodes = tree.nodes;
    let viewer = real.current_player;
    let mut best: Option<usize> = None;
    let mut candidates = 0usize;
    let mut world_miss = false;
    for nid in 1..nodes.len() {
        let n = &nodes[nid];
        if n.visits == 0 || n.terminal || n.dice != DiceNodeKind::Decision {
            continue;
        }
        let s = &n.state;
        if s.phase != Phase::Drafting || s.current_player != viewer || s.round_number != real.round_number {
            continue;
        }
        candidates += 1;
        if best.is_some_and(|b| nodes[b].visits >= n.visits) {
            continue;
        }
        if retained_world_matches(real, s, viewer) {
            best = Some(nid);
        } else if !world_miss && classify_world_mismatch(real, s) {
            world_miss = true;
        }
    }
    match best {
        Some(nid) => (Some(extract_subtree(nodes, nid)), None),
        None if candidates == 0 => (None, Some(ReuseMiss::NoNode)),
        None if world_miss => (None, Some(ReuseMiss::World)),
        None => (None, Some(ReuseMiss::Visible)),
    }
}

/// Finale Zugwahl einer Reuse-Suche: dieselbe Formel wie
/// [`gumbel_final_root_action`] (`ln(prior) + sigma(Q)`), aber ueber die
/// ausdruecklich uebergebenen Halving-Ueberlebenden statt ueber "Kinder mit
/// maximalen Besuchen" -- mit uebernommenen Besuchen sind das nicht mehr
/// dieselben Knoten.
pub(super) fn gumbel_final_root_action_among(nodes: &[Node], survivors: &[usize]) -> Option<usize> {
    let max_n = survivors.iter().map(|&c| nodes[c].visits).max()?;
    survivors.iter().copied().filter(|&c| nodes[c].visits > 0).max_by(|&a, &b| {
        let score = |cid: usize| -> f64 {
            let prior = (nodes[cid].prior as f64).max(1e-9);
            let q = nodes[cid].value / nodes[cid].visits as f64;
            prior.ln() + gumbel_sigma(q, max_n)
        };
        score(a).partial_cmp(&score(b)).unwrap_or(std::cmp::Ordering::Equal)
    })
}
