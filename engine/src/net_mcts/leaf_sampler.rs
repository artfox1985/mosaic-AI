//! Blatt-Stichprobe (Reservoir) fuer Diagnosen (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

// ── Blatt-Stichprobe der Suche (PREREG_entity_value_metric_validation.md
// par.7f, Stufe 2) ────────────────────────────────────────────────────────────
//
// Grundmenge: alle Knoten UNTERHALB der Wurzel, die die Suche mit dem Netz
// bewertet hat (Entscheidungsknoten und Ausgaenge von Zufallsknoten, auch
// Knoten mitten in einem Mehrschritt-Zug und Knoten, an denen das Drafting
// endet), ueber alle Drafting-Suchen EINER Partie gleichverteilt. Einheit: Knoten.
// Ausgeschlossen sind nur die Zufallsknoten selbst (`DiceNodeKind::Chance`,
// `StackDrawChance`, `StackStopChance`): sie haben keinen eigenen Netzaufruf,
// `push_dice_chance_node` kopiert `raw_value` des Elternknotens (sonst waere
// derselbe Netzwert doppelt in der Grundmenge), sowie Knoten ohne `raw_value`
// (fehlgeschlagener Netzaufruf).
//
// Ziehen: Reservoir-Stichprobe der Groesse k (Algorithmus R) mit EIGENEM
// Strom (der Aufrufer leitet den Seed aus dem Partie-Seed ab). Such- und
// Partie-Strom werden nicht beruehrt. Geklont wird ein Zustand nur, wenn das
// Reservoir den Kandidaten aufnimmt.
//
// Wirkort: NUR der Einzelbaum-Zweig von `net_root_stats_with_win_p` (k <= 1
// Welten), und NUR waehrend der Sampler "scharf" ist. Scharf schaltet ihn
// allein `self_play::NetSelfPlayAgent::decide` um die Suche des gespielten
// Zugs; Lehrer-, Abweichungs-, Wuerfel- und Startsetzungs-Suchen bleiben
// aussen vor. Wald (k > 1) und Runde-5-Loeser haben keinen einzelnen Baum:
// dort keine Stichprobe.
//
// Ohne installierten Sampler (Schalter `MOSAIC_LEAF_SAMPLE_K` 0, Default) ist
// der einzige Effekt ein Lesezugriff auf eine thread-lokale Zelle je Suche:
// kein Feld, keine Rechnung am Baum, kein Zufallsverbrauch.
//
// SICHT des Rohwerts (geprueft an `make_node`/`node_from_net_outputs`):
// `raw_value` ist `value.first()` des Mover-Passes, die Merkmale werden aus
// `state` mit `state.current_player` als Ego gebaut (Kommentar an
// `Node::raw_value`). Der Wert ist also aus Sicht des Spielers, der AM KNOTEN
// am Zug ist (`LeafSample::leaf_player`), nicht aus Sicht des Wurzelspielers
// und nicht aus Sicht von `player_who_acted`.

/// Ein gezogenes Suchblatt (par.7f Stufe 2), alles roh aus dem Baum gelesen.
#[derive(Clone, Debug)]
pub(crate) struct LeafSample {
    /// Zustand des Knotens, wie ihn das Netz bewertet hat (Welt der Suche,
    /// aus Sicht des Wurzelspielers determinisiert).
    pub(crate) state: GameState,
    pub(crate) leaf_round: u32,
    pub(crate) root_round: u32,
    /// Tiefe in Baumkanten (Wurzel = 0); Zufallsknoten und Teilstufen zaehlen
    /// je eine Kante.
    pub(crate) depth: u32,
    /// Art des Knotens im Zufallsknoten-Modell: "decision", "dice_outcome",
    /// "stack_draw_outcome", "stack_stop_outcome".
    pub(crate) tree_kind: &'static str,
    /// `Node::terminal`: das Drafting endet an diesem Knoten (Phase != Drafting).
    pub(crate) drafting_ended: bool,
    /// Roher Netzwert (tanh-Skala, `value.first()`), vor jeder Korrektur.
    pub(crate) raw_value: f32,
    /// `value_to_win_prob(raw_value)` = (raw + 1) / 2, beim E[u]-Export
    /// 0,5 + E[u]; vor Kalibrierung, Zustands-Korrekturen und
    /// `scale_leaf_value_for_round`.
    pub(crate) value_eu: f64,
    /// Blattwert nach allen Korrekturen, wie ihn die Rueckrechnung benutzt
    /// (`Node::leaf_value[leaf_player]`), nur zur Gegenprobe.
    pub(crate) leaf_value_shaped: f64,
    /// Zweiter Wert am Blatt aus Sicht des Spielers, der dort NICHT am Zug
    /// ist (`1 - leaf_player`), dieselbe Stufe wie `raw_value`. Quelle siehe
    /// `other_value_source`: bei "flipped_pass" `Node::other_raw_value` (der
    /// beim Bewerten gelesene geflippte Pass), bei "one_minus_mover" die
    /// Einpass-Naeherung der Suche (`-raw_value`, also `1 - value_eu`),
    /// bei "flipped_pass_missing" `None`.
    pub(crate) other_raw_value: Option<f32>,
    /// `value_to_win_prob(other_raw_value)`, dieselbe Umrechnung wie `value_eu`.
    pub(crate) other_value_eu: Option<f64>,
    /// "flipped_pass", "one_minus_mover" oder "flipped_pass_missing".
    pub(crate) other_value_source: &'static str,
    /// `state.current_player` am Knoten = Sicht von `raw_value`.
    pub(crate) leaf_player: usize,
    pub(crate) root_player: usize,
    pub(crate) visits: u32,
    /// Besuche der Wurzel dieser Suche.
    pub(crate) search_root_visits: u32,
    /// `move_number` der Partie (1-basierter Zaehler der Drafting-Entscheide
    /// beider Spieler, `unified_game_loop`).
    pub(crate) move_number: u64,
    /// 1-basierter Index der scharfen Suche in der Partie.
    pub(crate) search_index: u64,
}

/// Reservoir der Blatt-Stichprobe einer Partie (thread-lokal installiert).
pub(crate) struct LeafSampler {
    pub(super) k: usize,
    pub(super) rng: rand::rngs::StdRng,
    armed: bool,
    pub(super) move_number: u64,
    pub(super) searches: u64,
    candidates_seen: u64,
    reservoir: Vec<LeafSample>,
}

/// Ergebnis einer Partie: Reservoir plus die Zaehler fuer die Gewichte.
pub(crate) struct LeafSampleOutcome {
    pub(crate) samples: Vec<LeafSample>,
    /// Zahl aller Kandidaten der Partie (Grundmenge, Einheit Knoten).
    pub(crate) candidates_total: u64,
    /// Zahl der scharfen Einzelbaum-Suchen der Partie.
    pub(crate) searches_total: u64,
}

thread_local! {
    static LEAF_SAMPLER: std::cell::RefCell<Option<LeafSampler>> = const { std::cell::RefCell::new(None) };
}

/// Installiert auf DIESEM Faden ein Reservoir der Groesse `k` mit eigenem
/// Strom `seed`. `k == 0` installiert nichts.
pub(crate) fn leaf_sampler_install(k: usize, seed: u64) {
    if k == 0 {
        return;
    }
    use rand::SeedableRng as _;
    LEAF_SAMPLER.with(|c| {
        *c.borrow_mut() = Some(LeafSampler {
            k,
            rng: rand::rngs::StdRng::seed_from_u64(seed),
            armed: false,
            move_number: 0,
            searches: 0,
            candidates_seen: 0,
            reservoir: Vec::with_capacity(k),
        });
    });
}

/// Nimmt das Reservoir dieses Fadens heraus (danach ist keiner installiert).
pub(crate) fn leaf_sampler_take() -> Option<LeafSampleOutcome> {
    LEAF_SAMPLER.with(|c| c.borrow_mut().take()).map(|s| LeafSampleOutcome {
        samples: s.reservoir,
        candidates_total: s.candidates_seen,
        searches_total: s.searches,
    })
}

/// Schaltet den installierten Sampler fuer die naechste(n) Suche(n) scharf
/// (`move_number` geht in die Records). Ohne Sampler: nichts.
pub(crate) fn leaf_sampler_arm(move_number: u64) {
    LEAF_SAMPLER.with(|c| {
        if let Some(s) = c.borrow_mut().as_mut() {
            s.armed = true;
            s.move_number = move_number;
        }
    });
}

/// Gegenstueck zu [`leaf_sampler_arm`].
pub(crate) fn leaf_sampler_disarm() {
    LEAF_SAMPLER.with(|c| {
        if let Some(s) = c.borrow_mut().as_mut() {
            s.armed = false;
        }
    });
}

/// Algorithmus R, ein Schritt: `filled` = aktuelle Reservoirfuellung, `seen` =
/// Zahl der Kandidaten EINSCHLIESSLICH des aktuellen (1-basiert). Liefert den
/// Platz, auf den der Kandidat kommt (`filled` = anhaengen), oder `None`.
/// Zieht genau dann EINE Zufallszahl, wenn das Reservoir voll ist.
pub(super) fn reservoir_slot<R: Rng + ?Sized>(filled: usize, k: usize, seen: u64, rng: &mut R) -> Option<usize> {
    if filled < k {
        return Some(filled);
    }
    let j = rng.random_range(0..seen);
    if j < k as u64 {
        Some(j as usize)
    } else {
        None
    }
}

/// Kandidat der Grundmenge (siehe Abschnittskopf)?
pub(super) fn is_leaf_sample_candidate(node: &Node) -> bool {
    node.raw_value.is_some()
        && !matches!(
            node.dice,
            DiceNodeKind::Chance
                | DiceNodeKind::StackDrawChance
                | DiceNodeKind::StackStopChance
                | DiceNodeKind::ChipRevealChance(_)
        )
}

/// Tiefe von `idx` in Baumkanten (Wurzel 0).
fn node_depth(nodes: &[Node], idx: usize) -> u32 {
    let mut depth = 0u32;
    let mut cur = nodes[idx].parent;
    while let Some(p) = cur {
        depth += 1;
        cur = nodes[p].parent;
    }
    depth
}

fn tree_kind_name(kind: &DiceNodeKind) -> &'static str {
    match kind {
        DiceNodeKind::Decision => "decision",
        DiceNodeKind::Outcome(_) => "dice_outcome",
        DiceNodeKind::StackDrawOutcome(_) => "stack_draw_outcome",
        DiceNodeKind::StackStopOutcome(_) => "stack_stop_outcome",
        DiceNodeKind::Chance => "dice_chance",
        DiceNodeKind::StackDrawChance => "stack_draw_chance",
        DiceNodeKind::StackStopChance => "stack_stop_chance",
        DiceNodeKind::ChipRevealChance(_) => "chip_reveal_chance",
        DiceNodeKind::ChipRevealOutcome(_) => "chip_reveal_outcome",
    }
}

/// Zweiter Blattwert (Sicht des Spielers, der NICHT am Zug ist) und seine
/// Quelle, gelesen wie die Suche ihn gelesen hat: `single_pass_other_val` ist
/// der Knopf der suchenden Seite (`SearchConfig`, derselbe, mit dem der Baum
/// gebaut wurde).
fn leaf_other_value(node: &Node, raw: f32, single_pass_other_val: bool) -> (Option<f32>, &'static str) {
    match (single_pass_other_val, node.other_raw_value) {
        (false, Some(o)) => (Some(o), "flipped_pass"),
        (false, None) => (None, "flipped_pass_missing"),
        // Einpass: die Suche fuehrt `1 - mover`; auf der Rohstufe ist das `-raw`
        // (value_to_win_prob(-raw) = 1 - value_to_win_prob(raw)).
        (true, _) => (Some(-raw), "one_minus_mover"),
    }
}

/// Baut den Record-Kern eines Knotens (klont den Zustand). Nur fuer Kandidaten
/// mit `raw_value` aufrufen.
fn leaf_sample_of(
    nodes: &[Node],
    idx: usize,
    move_number: u64,
    search_index: u64,
    single_pass_other_val: bool,
) -> LeafSample {
    let node = &nodes[idx];
    let raw = node.raw_value.unwrap_or(0.0);
    let (other_raw_value, other_value_source) = leaf_other_value(node, raw, single_pass_other_val);
    let leaf_player = node.state.current_player;
    crate::profiling::note_gamestate_clone();
    LeafSample {
        state: node.state.clone(),
        leaf_round: node.state.round_number,
        root_round: nodes[0].state.round_number,
        depth: node_depth(nodes, idx),
        tree_kind: tree_kind_name(&node.dice),
        drafting_ended: node.terminal,
        raw_value: raw,
        value_eu: value_to_win_prob(&[raw]),
        leaf_value_shaped: node.leaf_value[leaf_player],
        other_raw_value,
        other_value_eu: other_raw_value.map(|o| value_to_win_prob(&[o])),
        other_value_source,
        leaf_player,
        root_player: nodes[0].state.current_player,
        visits: node.visits,
        search_root_visits: nodes[0].visits,
        move_number,
        search_index,
    }
}

impl LeafSampler {
    /// Bietet alle Kandidaten eines fertigen Baums dem Reservoir an, in
    /// Knotenreihenfolge (deterministisch je Suche). `single_pass_other_val`
    /// = Knopf der `SearchConfig`, mit der der Baum gebaut wurde (Quelle des
    /// zweiten Blattwerts, [`leaf_other_value`]); er beruehrt weder Auswahl
    /// noch Zufallsverbrauch.
    fn offer_tree(&mut self, nodes: &[Node], single_pass_other_val: bool) {
        if nodes.is_empty() {
            return;
        }
        self.searches += 1;
        let search_index = self.searches;
        for idx in 1..nodes.len() {
            if !is_leaf_sample_candidate(&nodes[idx]) {
                continue;
            }
            self.candidates_seen += 1;
            let filled = self.reservoir.len();
            if let Some(slot) = reservoir_slot(filled, self.k, self.candidates_seen, &mut self.rng) {
                let sample = leaf_sample_of(nodes, idx, self.move_number, search_index, single_pass_other_val);
                if slot == filled {
                    self.reservoir.push(sample);
                } else {
                    self.reservoir[slot] = sample;
                }
            }
        }
    }
}

/// Wirkstelle im Einzelbaum-Zweig: nur bei installiertem UND scharfem Sampler.
pub(super) fn leaf_sampler_offer_tree(nodes: &[Node], single_pass_other_val: bool) {
    LEAF_SAMPLER.with(|c| {
        if let Some(s) = c.borrow_mut().as_mut() {
            if s.armed {
                s.offer_tree(nodes, single_pass_other_val);
            }
        }
    });
}
