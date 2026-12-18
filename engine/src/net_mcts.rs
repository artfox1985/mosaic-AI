//! AlphaZero-PUCT-Suche über die Drafting-Phase (Network-Modus, Phase B).
//!
//! Ähnliche Grundstruktur wie die Heuristik-MCTS (`crate::mcts`), aber
//! bewusst OHNE deren Force-Reply-Garantie/Nachlauf-Schließung (Tiefe 0/1
//! erzwang früher eine simulierte Gegner-Antwort vor weiterem Breitern,
//! plus ein Nachlauf-Pass für Fälle, die PUCT nie erneut besucht hätte) --
//! entfernt als unnötige Komplexität für den Netz-Pfad (Nutzer-Entscheidung).
//! `crate::mcts` behält beides (Stufe 1 bleibt unverändert). Sonst:
//!   - Selektion per **PUCT** mit Netz-Priors statt UCB1,
//!   - Blattbewertung = `ACTIVE_LEAF` (siehe unten) -- aktuell Stufe 2
//!     (Netz-Value, mit dem neuen ±1-Sieg/Niederlage-Ziel statt der alten
//!     verrauschten Punktestand-Regression), Stufe 1 (DFS-Solver) bleibt als
//!     abschaltbarer Pfad im Code, wird aber nicht mehr aktiv genutzt (siehe
//!     evaluations/stage2_investigation.md fuer die Historie: die
//!     Disagreement-Studie widerlegte Stufe 2 mit dem ALTEN Value-Ziel,
//!     Stufe 1 ist mit dem exakten DFS-Solver aber strukturell auf
//!     Ein-Runden-Sicht begrenzt -- "spielt man gegen Stufe 1, spielt man
//!     letztlich gegen die Heuristik". Stufe 2 mit einem sauber trainierten
//!     Value-Head ist der einzige Weg zu echter Mehrrunden-Strategie).
//!   - **Dirichlet-Wurzel-Noise** (Self-Play-Exploration).
//! Lazy Expansion nach Prior (höchster zuerst) + Progressive Widening.

use std::collections::HashMap;

// Die Shaping-Schicht liegt seit 2026-08-27 in `shaping.rs` (Schritt A).
use crate::shaping::{apply_ownership_shaping, apply_plate_shaping, apply_scoring_shaping,
                     floor_shaping_delta_ego, long_row_init_delta};
// Weiterhin unter dem alten Pfad erreichbar: `derive_search_seed` ist kein
// Shaping-Begriff, sondern Seed-Ableitung, und referee.rs/py.rs rufen sie
// ueber `net_mcts::`. Ein Re-Export kostet nichts und bricht keine Aufrufstelle.
pub(crate) use crate::shaping::{sigmoid, with_game_scatter_suspended};
pub use crate::shaping::{derive_search_seed, game_weight_from_seed, scoring_round_gain,
                         scoring_scatter_max, scoring_shaping_alphas,
                         set_game_shaping_weight, START_SEARCH_STREAM, START_TILE_STREAM};


use rand::seq::SliceRandom;
use rand::{Rng, RngExt};
use serde_json::{json, Value};

#[cfg(test)]
use crate::features::action_to_id;
use crate::game::{drafting_actions, Game};
use crate::mcts::{label_search_move, SearchMove};
use crate::moves::{Action, Move, TakeSource};
use crate::net::{softmax, Net};
use crate::self_play::action_to_env_dict;
use crate::state::{GameState, Phase};
use crate::tile::TileColor;

mod chance;
mod denial;
mod determinize;
mod gumbel;
mod knobs;
mod leaf_eval;
mod leaf_sampler;
mod leaf_value;
mod moon_order;
mod node;
mod node_sims_diag;
mod reuse;
mod root_report;
mod round_estimates;
mod score_utility;
mod search_config;
mod sim_budget;
mod start_placement;
mod tiling_leaf;
mod world_check;

pub use chance::*;
pub use denial::*;
pub use determinize::*;
pub use gumbel::*;
pub use knobs::*;
pub(crate) use leaf_eval::*;
pub(crate) use leaf_sampler::*;
pub use leaf_value::*;
pub use moon_order::*;
pub use node::*;
pub use node_sims_diag::*;
pub use reuse::*;
pub use root_report::*;
pub use round_estimates::*;
pub use score_utility::*;
pub use search_config::*;
pub(crate) use sim_budget::*;
pub use start_placement::*;
pub use tiling_leaf::*;
pub use world_check::*;

/// Aktionsraum-Größe (= `config.NUM_ACTIONS`). Baustein B: 328 (Stone+Tiling)
/// + 27 (choose_dome_slot) + 36 (choose_draw_stack_slot) + 4 (choose_dome_rotation)
/// + 6 (use_chips) + 4 (bonus_chip) + 1 (dome_stack_peek) = 406;
/// + 5 (choose_moon_top, Weg A) + 3 (choose_return_first, R3) = **414**
/// (2026-09-18, EIN Kontraktwechsel fuer beide Knoten --
/// `PREREG_moon_stack_order.md` par.12.6, `PREREG_dome_return_order.md`
/// par.12.7).
///
/// DIESE KONSTANTE IST NICHT DIE POLICY-BREITE EINES GELADENEN NETZES. Sie ist
/// die Breite des Aktionsraums, gegen den die Engine IDs bildet; welche Breite
/// ein Netz hat, sagt `Net::policy_width()` (aus dem ONNX gelesen). Ein
/// 406er-Netz bleibt spielbar: seine Policy hat fuer 406..413 keinen Eintrag
/// (`logits.get(id)` -> `None` -> `NEG_INFINITY`), und es bekommt die beiden
/// Knoten gar nicht erst (`GameState::extended_action_nodes`, gesetzt nur fuer
/// Seiten mit `policy_width() >= EXTENDED_NODES_MIN_POLICY_WIDTH`).
///
/// + 1 (dome_stack_stop, K2, `PREREG_entity_search_generations.md` par.3) =
/// **415** (2026-11-30). Ein 414er-Netz (Tessa) hat fuer 414 keinen Eintrag;
/// es bekommt dafuer ein virtuelles Logit ([`policy_logit_for_id`]).
///
/// + 36 Zell-IDs des Tilings (S1, `PREREG_entity_net_tiling.md` par.4i-b,
/// [`crate::features::tiling_cell_action_id`]) = **451** (2026-12-03). Ein
/// 415er-Netz hat fuer 415..450 keinen Eintrag und bekommt die Zellwahl nicht
/// ([`net_supports_tiling_policy`]); die Suche fragt diese IDs nie ab (Tiling
/// ist kein Suchknoten), also aendert sich fuer 415er-Netze nichts.
///
/// + 15 Chip-Arten-IDs und 1 Abschluss-ID des Tilings (S3, par.4i-h-7,
/// `features::chip_kind_action_id`, `CHIP_CONFIRM_ACTION_ID`) = **467**
/// (2026-12-17). Ein 451er-Netz hat fuer 451..466 keinen Eintrag und bekommt
/// den Chip-Prior nicht ([`net_supports_chip_policy`]).
pub(crate) const NUM_ACTIONS: usize = 467;

/// Mindest-Policy-Breite fuer die Zusatzknoten Weg A / R3 (IDs 406..413).
/// Seit K2 (2026-11-30) eine EIGENE Konstante: vorher hing das Tor an
/// `NUM_ACTIONS`, und der Sprung 414 -> 415 haette jedem 414er-Netz (Tessa)
/// still Mond- und Rueckgabeknoten genommen.
pub(crate) const EXTENDED_NODES_MIN_POLICY_WIDTH: usize = 414;
const _: () = assert!(EXTENDED_NODES_MIN_POLICY_WIDTH <= NUM_ACTIONS);
/// Tor der beiden zusaetzlichen Entscheidungsknoten (Weg A / R3), an EINER
/// Stelle: `true` genau dann, wenn das Netz einen Policy-Kopf mit mindestens
/// [`NUM_ACTIONS`] Ausgaengen hat. Ein Bestandsnetz (406) und ein Netz, dessen
/// Ausgangsform nicht lesbar war (`None`), bekommen die Knoten NICHT -- sie
/// spielen bitidentisch weiter (kanonische Mondreihenfolge, Rueckgabe nach
/// `return_order_mode`).
///
/// Die Schwelle ist `>=` und nicht `==`: ein spaeterer Kontraktwechsel haengt
/// weitere IDs HINTEN an (additive Regel), ein breiterer Kopf kann die 406..413
/// also weiter lesen.
pub(crate) fn net_supports_extended_action_nodes(net: &Net) -> bool {
    net.policy_width().is_some_and(|w| w >= EXTENDED_NODES_MIN_POLICY_WIDTH)
}

/// K2-Tor (`GameState::stack_stop_node`) fuer eine Netz-Seite mit dem neuen
/// Code (Anker-Variante A, `PREREG_entity_search_generations.md` par.3): an
/// genau dann, wenn die Seite auch die Zusatzknoten hat. Damit entscheidet die
/// Spielschleife den Stapelzug Teilzug fuer Teilzug
/// (`game::stack_move_decided_by_loop`), und "aufhoeren" bekommt eine eigene
/// Suche und einen eigenen Record. Ein 406er-Netz bleibt beim alten
/// zusammengelegten Wahlzug (es kennt auch die Zusatzknoten nicht).
pub(crate) fn net_supports_stack_stop_node(net: &Net) -> bool {
    net_supports_extended_action_nodes(net)
}

/// Mindest-Policy-Breite fuer die Zellwahl im Tiling (S1,
/// `PREREG_entity_net_tiling.md` par.4i-b): die 36 Zell-IDs 415..450
/// ([`crate::features::TILING_CELL_ACTION_ID_BASE`]). Eigene Konstante nach
/// dem Muster von [`EXTENDED_NODES_MIN_POLICY_WIDTH`], damit ein spaeteres
/// Anhaengen (S3-Chip-IDs) das Tor nicht still verschiebt.
pub(crate) const TILING_POLICY_MIN_POLICY_WIDTH: usize =
    crate::features::TILING_CELL_ACTION_ID_BASE + crate::features::TILING_CELL_ACTION_COUNT;
const _: () = assert!(TILING_POLICY_MIN_POLICY_WIDTH <= NUM_ACTIONS);
const _: () = assert!(TILING_POLICY_MIN_POLICY_WIDTH == 451);

/// Tor der S1-Zellwahl an EINER Stelle: `true` genau dann, wenn das Netz
/// einen Policy-Kopf mit mindestens [`TILING_POLICY_MIN_POLICY_WIDTH`]
/// Ausgaengen hat. Ein 415er-Netz (oder eines mit unlesbarer Ausgangsform)
/// bekommt die Zellwahl nicht, auch wenn die Spec `tiling_policy` setzt: es
/// hat fuer 415..450 keine Logits und spielt den Bestand bitgleich weiter.
pub(crate) fn net_supports_tiling_policy(net: &Net) -> bool {
    net.policy_width().is_some_and(|w| w >= TILING_POLICY_MIN_POLICY_WIDTH)
}

/// Mindest-Policy-Breite fuer die Chip-Entscheide im Tiling (S3,
/// `PREREG_entity_net_tiling.md` par.4i-h-7): die 15 Chip-Arten-IDs und die
/// Abschluss-ID 451..466 ([`crate::features::CHIP_CONFIRM_ACTION_ID`]). Eigene
/// Konstante nach dem Muster von [`TILING_POLICY_MIN_POLICY_WIDTH`].
pub(crate) const CHIP_POLICY_MIN_POLICY_WIDTH: usize = crate::features::CHIP_CONFIRM_ACTION_ID + 1;
const _: () = assert!(CHIP_POLICY_MIN_POLICY_WIDTH == NUM_ACTIONS);
const _: () = assert!(CHIP_POLICY_MIN_POLICY_WIDTH == 467);

/// Tor des Chip-Priors an EINER Stelle: `true` genau dann, wenn das Netz einen
/// Policy-Kopf mit mindestens [`CHIP_POLICY_MIN_POLICY_WIDTH`] Ausgaengen hat.
/// Ein 451er-Netz (S1), 415er-Netz, Tessa (414) oder ein Netz mit unlesbarer
/// Ausgangsform bekommt den Chip-Prior nicht, auch wenn die Spec
/// `chip_policy_prior` setzt: es hat fuer 451..466 keine Logits.
pub(crate) fn net_supports_chip_policy(net: &Net) -> bool {
    net.policy_width().is_some_and(|w| w >= CHIP_POLICY_MIN_POLICY_WIDTH)
}

/// Logit einer Aktions-ID fuer die Prior-Bildung, mit dem K2-Rueckfall fuer
/// schmale Netze: hat das Netz fuer "aufhoeren" (414) keinen Ausgang, bekommt
/// es ein VIRTUELLES Logit = logsumexp ueber die eindeutigen Wahl-IDs, die nach
/// dem Aufhoeren legal waeren. Bei gleichen Logits ist dann P(aufhoeren) genau
/// die Summe, die das Netz im alten zusammengelegten Zug auf alle Wahlen
/// verteilt haette (Test `virtual_stop_logit_equals_old_choice_mass`). Die
/// Wahl-IDs haengen nur von Zahl der gezogenen Platten und freien Slots ab,
/// nicht von den Vorderseiten (`pending_index` ist ein Rang, Deckel 4).
/// Jede andere fehlende ID bleibt `NEG_INFINITY` wie bisher.
pub(crate) fn policy_logit_for_id(state: &GameState, logits: &[f32], id: usize) -> f32 {
    if let Some(&x) = logits.get(id) {
        return x;
    }
    if id == crate::features::DOME_STACK_STOP_ACTION_ID {
        return virtual_stop_logit(state, logits);
    }
    f32::NEG_INFINITY
}

/// Siehe [`policy_logit_for_id`]. Die Wahlliste kommt aus `drafting_actions`
/// auf einer Kopie mit gesetztem Aufhoeren-Flag, also aus genau der Liste, die
/// nach dem echten Zug legal ist.
fn virtual_stop_logit(state: &GameState, logits: &[f32]) -> f32 {
    let mut stopped = state.clone();
    stopped.stack_draw_stopped = true;
    let mut ids: Vec<usize> = drafting_actions(&stopped)
        .iter()
        .filter(|a| matches!(a, Action::ChooseDrawStackSlot(_)))
        .map(|a| crate::self_play::action_to_id_direct(&stopped, a))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    let xs: Vec<f32> = ids.iter().filter_map(|&id| logits.get(id).copied()).collect();
    let m = xs.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    if !m.is_finite() {
        return f32::NEG_INFINITY;
    }
    let s: f64 = xs.iter().map(|&x| ((x - m) as f64).exp()).sum();
    m + s.ln() as f32
}

/// Gumbel-AlphaZero-Baumaufbau (siehe Modul-Kommentar "Gumbel AlphaZero" für
/// die volle Herleitung) -- Ersatz für `build_net_tree`, wenn
/// `USE_GUMBEL_SEARCH=true`. Wurzel: Gumbel-Top-m + Sequential Halving statt
/// Dirichlet-Noise + PUCT über den vollen Kandidatensatz. Tiefe≥1 (Paket 2
/// des Speed-Bündels, 2026-07-22): `gumbel_select_child` über
/// `children ∪ untried` OHNE Progressive-Widening-Cap -- die mctx-Auswahlregel
/// selbst entscheidet, ob deszendiert oder ein neuer Kandidat expandiert wird
/// (vorher PUCT-Erbe: fester Widening-Cap erzwang Expansion, bevor überhaupt
/// zwischen Kindern gewählt wurde, siehe `descend_and_backprop`).
/// `add_root_noise = false` (Arena/Produktion) schaltet die Gumbel-Samples ab
/// (alle g(a) = 0.0): Top-m und Halving ranken dann rein nach
/// `ln(prior) + σ(Q̂)` -- deterministisch, äquivalent zu mctx
/// `gumbel_scale=0`. Self-Play ruft mit `true` und behält die echte
/// Gumbel-Exploration (G1, Vollaudit 2026-07-21).
///
/// `trace` (Task #95, Anforderung 2/3): NUR wenn `Some`, wird zusätzlich ein
/// granularer Trace (Top-m-Auswahl, jede Halving-Phase, finale Zugwahl)
/// gesammelt -- ausschließlich additive Lesezugriffe auf ohnehin berechnete
/// Werte, KEINE Änderung an Auswahl/Backprop/RNG-Verbrauch (siehe
/// Paritätstest).
/// Buendelt die ERSTMALIGE Expansion ALLER `candidates.len()` Top-m-
/// Kandidaten an der Gumbel-Wurzel in EINEM `Net::eval_batch`-Aufruf (Perf-
/// Auftrag, 2026-08-02, siehe `BATCH_ROOT_EXPANSION`-Doku) statt
/// `candidates.len()` einzelner `make_node`-Netz-Evals. NUR fuer den
/// `same_net`-Fall gedacht (Aufrufer prueft das) -- diese Funktion selbst
/// geht implizit davon aus, dass EIN Netz (`net_policy`) sowohl Policy- als
/// auch Value-Quelle ist (identisch zu `make_node`s `same_net=true`-Zweig).
///
/// Baut je erfolgreich expandiertem Kandidaten einen [`Node`] (ueber
/// `node_from_net_outputs`, DIESELBE Konstruktionslogik wie der unbatchte
/// Pfad -- kein Doppelpflege-Risiko), haengt ihn an `nodes[0].children` und
/// setzt `candidate_node[ci] = Some(cid)` -- ABSICHTLICH OHNE den
/// Erstbesuch-Backprop (`nodes[cid].visits` bleibt `0`, Frisch-Knoten-
/// Default): der Aufrufer (`build_gumbel_tree`s `visit_candidate!`-Makro)
/// erkennt `visits==0` und holt den Backprop beim naechsten reguraeren
/// Besuch nach -- dadurch bleibt die `budget_used`/`extra`-Buchhaltung der
/// Sequential-Halving-Phasenschleife UNVERAENDERT (jeder Kandidat zaehlt
/// weiterhin genau EINEN Sim fuer seinen Erstbesuch, exakt wie im unbatchten
/// Pfad -- nur WANN der Netz-Eval passiert, nicht WIE VIELE Sims er kostet,
/// aendert sich).
///
/// Fehlgeschlagene `apply_drafting`-Versuche werden wie im unbatchten Pfad
/// stillschweigend uebersprungen (`candidate_node[ci]` bleibt `None`).
///
/// RNG/Determinismus: siehe `BATCH_ROOT_EXPANSION`-Doku -- in der
/// Standardkonfiguration (`SHUFFLE_STACK_PEEK_IN_SEARCH=false`,
/// `ROUND_TRANSITION_SAMPLING=false`) verbraucht `node_from_net_outputs`
/// gar kein `rng`, die Aufrufreihenfolge ist daher irrelevant; der
/// `SHUFFLE_STACK_PEEK_IN_SEARCH=true`-Fall wird an der Aufrufstelle
/// zusaetzlich ausgeschlossen (fällt auf den unbatchten Pfad zurück).
fn batched_expand_root_candidates<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    root_state: &GameState,
    candidates: &[(Action, f32, f64)],
    nodes: &mut Vec<Node>,
    candidate_node: &mut [Option<usize>],
    rng: &mut R,
    search_config: &SearchConfig,
) {
    let mover = root_state.current_player;
    // E1: dieselbe Bedingung wie in `make_node` -- `node_from_net_outputs`
    // erwartet `other_pass` genau dann, wenn der Knopf aus ist.
    // Wurzelkinder haben Tiefe 1 (`two_pass_max_depth`).
    let need_other_pass = ACTIVE_LEAF == LeafEval::Net && !search_config.single_pass_at(1);

    struct Pending {
        ci: usize,
        action: Action,
        prior: f32,
        child_state: GameState,
        terminal: bool,
    }
    let mut pending: Vec<Pending> = Vec::with_capacity(candidates.len());
    for (ci, (act, prior, _g)) in candidates.iter().enumerate() {
        // Klasse W (par.3b): die Sammelkante ist kein anwendbarer Zug; sie
        // bleibt `None` und wird im unbatchten Zweig als Zufallsknoten angelegt.
        if is_dice_chance_edge(nodes, 0, act) || is_stack_chance_edge(nodes, 0, act, search_config) {
            continue;
        }
        crate::profiling::note_gamestate_clone();
        let mut g = Game { state: root_state.clone() };
        // Kein `SHUFFLE_STACK_PEEK_IN_SEARCH`-Zweig hier -- die Aufrufstelle
        // schaltet den Batch-Pfad bei aktivem Toggle komplett ab (siehe
        // Funktionskommentar), diese Funktion wird dann nie erreicht.
        if apply_tree_action(&mut g, act, search_config) {
            let mut child_state = g.state;
            child_state.log.clear();
            let terminal = child_state.phase != Phase::Drafting;
            pending.push(Pending { ci, action: act.clone(), prior: *prior, child_state, terminal });
        }
    }
    if pending.is_empty() {
        return;
    }

    let feats: Vec<Vec<f32>> = pending
        .iter()
        .map(|p| {
            crate::profiling::timed(crate::profiling::note_features_ns, || {
                crate::features::features_for_net(net_policy, &p.child_state)
            })
        })
        .collect();
    let feats_refs: Vec<&[f32]> = feats.iter().map(|v| v.as_slice()).collect();
    let n = pending.len();
    // Task #28: `eval_batch_ex` statt `eval_batch` -- liest zusaetzlich den
    // optionalen `opp_points`-Kopf je Zeile (leer bei jedem Netz ohne den
    // Kopf), sonst BYTE-IDENTISCH.
    let outputs = crate::profiling::timed_net_eval(n, || net_policy.eval_batch_ex(&feats_refs)).unwrap_or_else(
        |_| {
            // A1: EIN fehlgeschlagener Aufruf zaehlt 1, nicht n (Grundmenge
            // ist der Aufruf, siehe `NET_EVAL_FAILURES`).
            note_net_eval_failure();
            (0..n)
                .map(|_| (vec![0.0; NUM_ACTIONS], Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()))
                .collect()
        },
    );

    let other_outputs: Vec<Option<(Vec<f32>, Vec<f32>, Vec<f32>)>> = if need_other_pass {
        note_other_pass();
        let other_feats: Vec<Vec<f32>> = pending
            .iter()
            .map(|p| {
                let mut flipped = p.child_state.clone();
                flipped.current_player = 1 - p.child_state.current_player;
                crate::features::features_for_net(net_policy, &flipped)
            })
            .collect();
        let other_feats_refs: Vec<&[f32]> = other_feats.iter().map(|v| v.as_slice()).collect();
        let other_out = crate::profiling::timed_net_eval(n, || net_policy.eval_batch_ex(&other_feats_refs))
            .unwrap_or_else(|_| {
                note_net_eval_failure(); // A1 (ein Aufruf = 1, siehe oben)
                (0..n).map(|_| (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new())).collect()
            });
        other_out
            .into_iter()
            .map(|(_, o_value, _, o_points, o_opp_points, _o_own)| Some((o_value, o_points, o_opp_points)))
            .collect()
    } else {
        (0..n).map(|_| None).collect()
    };

    for (idx, p) in pending.into_iter().enumerate() {
        let (logits, value, moon, points, opp_points, ownership) = outputs[idx].clone();
        let other_pass = other_outputs[idx].clone();
        let mut child = node_from_net_outputs(
            net_policy, net_value, p.child_state, Some(0), Some(root_state), Some(p.action), p.prior, mover,
            p.terminal, logits, value, moon, points, opp_points, ownership, other_pass, rng,
            search_config,
        );
        // par.4i-d ST: ohne Kontext (Bestand) kehrt der Aufruf sofort zurueck.
        apply_tiling_leaf_enumeration(
            &mut child, net_policy, net_value, need_other_pass, Some(root_state), rng, search_config,
        );
        let cid = nodes.len();
        nodes.push(child);
        nodes[0].children.push(cid);
        candidate_node[p.ci] = Some(cid);
        // BEWUSST kein Backprop hier -- siehe Funktionskommentar
        // (`visits==0` bleibt der Marker fuer "expandiert, aber Erstbesuch
        // noch nicht gezaehlt", nachgeholt vom `visit_candidate!`-Makro).
    }
}

/// Eine einzelne Tiefe-≥1-Deszension + Backprop, beginnend bei einem
/// bereits existierenden Knoten (typischerweise ein Wurzelkind). Paket 2
/// (2026-07-22): KEIN Progressive-Widening-Cap/Forced-Expansion mehr (PUCT-
/// Erbe, entfernt) -- `gumbel_select_child` wählt bei jedem Schritt über
/// `children ∪ untried`; fällt die Wahl auf einen unbesuchten Kandidaten,
/// wird GENAU DIESER on demand expandiert (statt immer `untried[0]`), sonst
/// wird zum gewählten bestehenden Kind weiter deszendiert. Der PUCT-Legacy-
/// Pfad (`build_net_tree`s eigene Sim-Schleife, `USE_GUMBEL_SEARCH=false`)
/// behält seinen eigenen Widening-Cap unverändert -- diese Funktion wird
/// von dort nie aufgerufen. Kein granularer Sim-Trace (siehe
/// `build_net_tree`-Dispatch-Kommentar).
///
/// Stand 2026-09-12 (`PREREG_start_dome_choice.md` par.9c) aus
/// `build_gumbel_tree_inner` HERAUSGEZOGEN -- reiner Ortswechsel, kein
/// Verhaltensunterschied (eine verschachtelte `fn` faengt in Rust ohnehin
/// nichts aus der Umgebung ein, alle Abhaengigkeiten standen schon in der
/// Signatur). Zweiter Aufrufer ist seither [`build_start_placement_tree`]:
/// unterhalb einer Startsetzung laeuft die Suche als GEWOEHNLICHE
/// Drafting-Suche weiter, und zwar durch DIESE Funktion -- keine zweite
/// Kopie der Deszensions-Logik.
fn descend_and_backprop<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    nodes: &mut Vec<Node>,
    start_nid: usize,
    rng: &mut R,
    search_config: &SearchConfig,
) {
    let mut nid = start_nid;
    let mut expansion_failed = false;
    loop {
        // Klasse W (par.3b): am Zufallsknoten wird gewuerfelt, nicht gewaehlt.
        // Neuer Ausgang = Expansion (ein Netzaufruf, dann Backprop), bekannter
        // Ausgang = weiter absteigen.
        if nodes[nid].dice == DiceNodeKind::Chance {
            match dice_chance_step(net_policy, net_value, nodes, nid, rng, search_config) {
                Some((oid, true)) => {
                    nid = oid;
                    break;
                }
                Some((oid, false)) => {
                    nid = oid;
                    continue;
                }
                None => {
                    expansion_failed = true;
                    break;
                }
            }
        }
        // K6 (par.4 K6b): am Stapel-Zufallsknoten zieht der Zufall den Ausgang.
        if is_stack_chance_kind(&nodes[nid].dice) {
            match stack_chance_step(net_policy, net_value, nodes, nid, rng, search_config) {
                Some((oid, true)) => {
                    nid = oid;
                    break;
                }
                Some((oid, false)) => {
                    nid = oid;
                    continue;
                }
                None => {
                    expansion_failed = true;
                    break;
                }
            }
        }
        if nodes[nid].terminal {
            break;
        }
        if nodes[nid].children.is_empty() && nodes[nid].untried.is_empty() {
            break; // defensiv: sollte an einem Nicht-Terminal-Knoten nie vorkommen
        }
        let n_children = nodes[nid].children.len();
        let idx = gumbel_select_child(nodes, nid, search_config);
        if idx < n_children {
            nid = nodes[nid].children[idx];
            continue;
        }
        // Auswahl faellt auf einen unbesuchten Kandidaten -- GENAU DIESEN
        // on demand expandieren (kein Zwang mehr auf `untried[0]`).
        let untried_idx = idx - n_children;
        let (act, prior) = nodes[nid].untried.remove(untried_idx);
        // Klasse W (par.3b): die Sammelkante "Platte legen" bekommt einen
        // Zufallsknoten ohne Netzaufruf; der naechste Schleifendurchgang
        // wuerfelt dort sofort den ersten Ausgang.
        if is_dice_chance_edge(nodes, nid, &act) {
            nid = push_dice_chance_node(nodes, nid, act, prior);
            continue;
        }
        // K6: `DrawStackPeek`/`StopDrawStack` bekommen einen Zufallsknoten.
        if is_stack_chance_edge(nodes, nid, &act, search_config) {
            nid = push_stack_chance_node(nodes, nid, act, prior);
            continue;
        }
        let mover = nodes[nid].state.current_player;
        crate::profiling::note_gamestate_clone();
        let mut g = Game { state: nodes[nid].state.clone() };
        if SHUFFLE_STACK_PEEK_IN_SEARCH && act == Action::DrawStackPeek {
            // par.7 Variante A: aus Sicht des ziehenden Spielers (`mover`).
            crate::state::determinize_dome_pool(&mut g.state, Some(mover), rng);
        }
        if apply_tree_action(&mut g, &act, search_config) {
            let mut child_state = g.state;
            child_state.log.clear();
            let ply = child_ply(nodes, nid, mover);
            let child = make_node_at(
                net_policy, net_value, child_state, Some(nid), Some(&nodes[nid].state), Some(act), prior, mover, rng,
                search_config, ply,
            );
            let cid = nodes.len();
            nodes.push(child);
            nodes[nid].children.push(cid);
            nid = cid;
        } else {
            expansion_failed = true;
        }
        break;
    }
    if expansion_failed {
        return;
    }
    note_tiling_leaf_arrival(search_config, &nodes[nid]);
    backprop_path(nodes, nid);
}

/// Gumbel-Baum mit optionalem BETRACHTER der Wurzel-Determinisierung (siehe
/// [`determinize_root_for`]). `None` ist der Bestand. Hiess bis 2026-09-26
/// `build_gumbel_tree` (ohne Betrachter); einziger Aufrufer ist
/// [`build_net_tree_for`].
#[allow(clippy::too_many_arguments)]
fn build_gumbel_tree_for<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: &GameState,
    sims: u32,
    add_root_noise: bool,
    rng: &mut R,
    trace: Option<&mut GumbelTrace>,
    search_config: &SearchConfig,
    viewer: Option<usize>,
) -> Vec<Node> {
    build_gumbel_tree_inner_for(
        net_policy, net_value, state, sims, add_root_noise, rng, trace, BATCH_ROOT_EXPANSION, search_config, viewer,
        None, None, None,
    )
}

/// Wurzel-Determinisierung mit optionalem, AUSDRUECKLICHEM Betrachter.
///
/// `None` = Bestand: Betrachter ist `state.current_player`
/// ([`determinize_hidden_information`]), bitidentisch. `Some(pi)` braucht eine
/// Suche, deren Wurzel NICHT beim Suchenden liegt -- die Mondstapel-Nachsuche
/// ([`moon_order_post_search`]) bewertet den Folgezustand, in dem der GEGNER am
/// Zug ist, gesucht wird aber fuer den Spieler, der den Mondzug macht (Review-
/// Befund #8, `PREREG_moon_stack_order.md` par.13). Gleiche Bauform wie
/// [`search_start_placement`].
fn determinize_root_for<R: Rng + ?Sized>(state: &mut GameState, viewer: Option<usize>, rng: &mut R) {
    match viewer {
        None => determinize_hidden_information(state, rng),
        Some(pi) => determinize_hidden_information_for(state, pi, rng),
    }
}

/// Eigentliche Implementierung von [`build_gumbel_tree_for`], mit
/// `batch_root_expansion` als LAUFZEIT-Parameter statt der globalen
/// `BATCH_ROOT_EXPANSION`-Konstante (Perf-Auftrag, 2026-08-02) -- einziger
/// Zweck: der Paritaetstest
/// `batched_root_expansion_matches_sequential_within_tolerance` kann so
/// BEIDE Pfade (batched/unbatcht) mit IDENTISCHEM Seed direkt gegeneinander
/// vergleichen, ohne die Konstante zur Testlaufzeit umschalten zu muessen
/// (waere bei einem `const` ohnehin nicht moeglich). `build_gumbel_tree_for`
/// selbst bleibt die STABILE Aufrufstellen-Signatur -- reicht nur
/// `BATCH_ROOT_EXPANSION`s aktuellen (Default `false`) Wert durch.
/// `search_config` (PREREG_agent_encapsulation.md par.4 Punkt 4, Pilot-
/// Migration): einzige Konsument-Stelle ist `gumbel_select_child` ueber
/// `descend_and_backprop`, siehe dort.
///
/// Seit 2026-09-26 (Betrachter-Parameter, Review-Befund #8) nur noch die
/// betrachterlose Form fuer die Tests; der Produktionspfad geht ueber
/// [`build_gumbel_tree_inner_for`].
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn build_gumbel_tree_inner<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: &GameState,
    sims: u32,
    add_root_noise: bool,
    rng: &mut R,
    trace: Option<&mut GumbelTrace>,
    batch_root_expansion: bool,
    search_config: &SearchConfig,
) -> Vec<Node> {
    build_gumbel_tree_inner_for(
        net_policy, net_value, state, sims, add_root_noise, rng, trace, batch_root_expansion, search_config, None,
        None, None, None,
    )
}

/// Rumpf von [`build_gumbel_tree_inner`] mit optionalem Betrachter der
/// Wurzel-Determinisierung ([`determinize_root_for`]). Der Betrachter gilt
/// auch fuer den Kuppelstapel am Rundenende-Blatt der Variante B -- beide
/// modellieren dieselbe Informationsmenge, die des Suchenden.
///
/// `retained_root` (`PREREG_tree_reuse.md` par.2, ENTWURF): `None` ist der
/// Bestand, Zeile fuer Zeile. `Some(nodes)` ist ein wiederverwendeter Teilbaum
/// aus [`take_reuse_start`] mit `nodes[0]` als Wurzel: dann entfallen die
/// Wurzel-Determinisierung (die Suche laeuft in der Welt des gehaltenen Baums
/// weiter, siehe dort) und der Wurzel-`make_node`; die Gumbel-Ziehung, Top-m und
/// Sequential Halving laufen NEU ueber ALLE Wurzelkandidaten (Kinder plus
/// `untried`), uebernommene Kinder starten mit ihren Besuchen, Werten und
/// Prioren. `sims` zaehlt in beiden Faellen nur NEUE Simulationen
/// (`budget_used`). `survivors_out` erhaelt die Knoten-IDs der Halving-
/// Ueberlebenden (nur der Reuse-Einstieg fragt danach, siehe
/// [`gumbel_final_root_action_among`]).
#[allow(clippy::too_many_arguments)]
fn build_gumbel_tree_inner_for<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: &GameState,
    sims: u32,
    add_root_noise: bool,
    rng: &mut R,
    trace: Option<&mut GumbelTrace>,
    batch_root_expansion: bool,
    search_config: &SearchConfig,
    viewer: Option<usize>,
    retained_root: Option<Vec<Node>>,
    survivors_out: Option<&mut Vec<usize>>,
    root_filter: Option<&[Action]>,
) -> Vec<Node> {
    // Self-Play-Kostenprofil (profiling.rs, Kategorie GumbelSearch): reine
    // Zeitmessung bei MOSAIC_PROFILE_SELFPLAY=1, sonst ein Durchreichen.
    crate::profiling::selfplay_profile::timed(crate::profiling::selfplay_profile::SelfplayCat::GumbelSearch, || {
        build_gumbel_tree_inner_for_body(
            net_policy, net_value, state, sims, add_root_noise, rng, trace, batch_root_expansion, search_config,
            viewer, retained_root, survivors_out, root_filter,
        )
    })
}

#[allow(clippy::too_many_arguments)]
fn build_gumbel_tree_inner_for_body<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: &GameState,
    sims: u32,
    add_root_noise: bool,
    rng: &mut R,
    mut trace: Option<&mut GumbelTrace>,
    batch_root_expansion: bool,
    search_config: &SearchConfig,
    viewer: Option<usize>,
    retained_root: Option<Vec<Node>>,
    survivors_out: Option<&mut Vec<usize>>,
    root_filter: Option<&[Action]>,
) -> Vec<Node> {
    let reused = retained_root.is_some();
    let mut root_state = state.clone();
    root_state.log.clear();
    // Tree Reuse: KEINE neue Welt ziehen -- die Statistiken des gehaltenen
    // Baums gehoeren zu SEINER Welt (`retained_world_matches`).
    if DETERMINIZE_ROOT_HIDDEN_INFO && !reused {
        determinize_root_for(&mut root_state, viewer, rng);
    }
    let root_player = root_state.current_player;
    // Variante B: Pro-Suche-Kontext (Betrachter + Salz) VOR dem ersten Knoten --
    // bei ausgeschaltetem Knopf eine Identitaet ohne RNG-Verbrauch.
    let leaf_config = with_round_transition_leaf_context(search_config, viewer.unwrap_or(root_player), rng);
    let search_config = &leaf_config;
    // par.4i-d ST: Besitzer = Wurzelspieler (nicht `viewer`); bei Knopf aus Identitaet.
    let tiling_leaf_config = with_tiling_leaf_context(search_config, root_player, root_state.round_number);
    let search_config = &tiling_leaf_config;
    let mut nodes = match retained_root {
        None => {
            vec![make_node(net_policy, net_value, root_state, None, None, None, 0.0, root_player, rng, search_config)]
        }
        Some(retained) => retained,
    };
    // K1: `x0` einmal je Suche aus dem Wurzel-Forecast; alle weiteren Knoten
    // dieser Suche lesen die Kopie mit gesetzter Wurzelmarge.
    let root_config = with_root_margin(search_config, &nodes[0]);
    let search_config = &root_config;
    // K6: Seite fuer die Logzeile `[stack_chance]` markieren (reine Zaehlung).
    if search_config.stack_chance {
        note_stack_chance(root_player, |d| d.configured = true);
    }

    if let Some(t) = trace.as_deref_mut() {
        t.determinize_active = DETERMINIZE_ROOT_HIDDEN_INFO;
        t.root_value = Some(compute_root_value_debug(net_policy, net_value, &nodes[0].state, search_config.floor_shaping_w));
    }

    // Tree Reuse (`PREREG_tree_reuse.md` par.2): die Wurzel wird FRISCH
    // behandelt. Dazu wandern die uebernommenen Kinder als (Aktion, Prior)
    // zurueck in die Kandidatenliste, und `nodes[0].children` wird geleert; die
    // Kinder, die die neue Top-m-Ziehung trifft, haengt der Block nach der
    // Kandidatenbildung wieder ein (mit ihrem ganzen Teilbaum). Nicht gezogene
    // alte Kinder bleiben als verwaiste Knoten im Vektor (unerreichbar, kein
    // Backprop), ihre Aktion steht wie jeder nicht gezogene Kandidat mit N=0 in
    // `untried`. Im Bestand (`!reused`) leer und ohne Allokation.
    // Ast W (par.4b): Zusatzwelten suchen nur die zwei Finalisten. `None` (alle uebrigen
    // Aufrufer) laesst die Kandidatenliste unberuehrt, ohne Zugriff.
    if let Some(keep) = root_filter {
        nodes[0].untried.retain(|(a, _)| keep.contains(a));
    }
    let mut retained_children: Vec<(Action, usize)> = Vec::new();
    if reused {
        let kids = std::mem::take(&mut nodes[0].children);
        for cid in kids {
            if let Some(act) = nodes[cid].action.clone() {
                // Prior zuerst lesen: `nodes[0]` wird gleich veraenderbar geliehen (E0502).
                let prior = nodes[cid].prior;
                nodes[0].untried.push((act.clone(), prior));
                retained_children.push((act, cid));
            }
        }
        // Stabil nach Prior absteigend, wie `build_untried_actions` sie liefert.
        nodes[0]
            .untried
            .sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    }

    let n_root = nodes[0].untried.len();
    if n_root == 0 {
        return nodes; // Wurzel terminal/keine legalen Züge -- nichts zu tun.
    }

    // Gumbel-Top-m an der Wurzel (§1 des Plans): je Kandidat einen Gumbel-
    // Wert ziehen, Score = g(a) + ln(prior(a)), Top m' behalten. `g(a)`
    // wird für die spätere Halbierungs-Rangfolge (§2) aufbewahrt (NICHT neu
    // gezogen).
    let m_prime = gumbel_top_m_for_budget(sims).min(n_root);
    let mut scored: Vec<(f64, f64, usize)> = nodes[0]
        .untried
        .iter()
        .enumerate()
        .map(|(i, &(_, p))| {
            // g(a) = 0 im deterministischen Modus (siehe Funktionskommentar).
            let g = if add_root_noise { sample_gumbel(rng) } else { 0.0 };
            (g + (p as f64).max(1e-9).ln(), g, i)
        })
        .collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    // Anforderung 2b: ALLE legalen Wurzelkandidaten (nicht nur die Top-m) mit
    // prior/ln(prior)/Gumbel-g/Score + Top-16-Kennzeichnung -- muss VOR dem
    // Entfernen der gezogenen Einträge aus `nodes[0].untried` passieren
    // (`scored` referenziert deren Indizes).
    if let Some(t) = trace.as_deref_mut() {
        for (rank, &(score, g, idx)) in scored.iter().enumerate() {
            let (act, prior) = &nodes[0].untried[idx];
            let description = label_search_move(&SearchMove::Draft(act.clone()), Some(&nodes[0].state)).1;
            t.top_m.push(GumbelTraceCandidate {
                description,
                prior: *prior as f64,
                ln_prior: (*prior as f64).max(1e-9).ln(),
                gumbel_g: g,
                score,
                selected_top_m: rank < m_prime,
            });
        }
    }

    let mut chosen: Vec<(usize, f64)> = scored.iter().take(m_prime).map(|&(_, g, i)| (i, g)).collect();
    // Absteigend nach urspruenglichem Untried-Index entfernen, damit sich
    // die Indizes der VERBLEIBENDEN (nicht gezogenen) Einträge beim
    // Herausnehmen nicht verschieben.
    chosen.sort_by(|a, b| b.0.cmp(&a.0));
    let candidates: Vec<(Action, f32, f64)> = chosen
        .into_iter()
        .map(|(i, g)| {
            let (act, prior) = nodes[0].untried.remove(i);
            (act, prior, g)
        })
        .collect();
    // `nodes[0].untried` enthält jetzt nur noch die NICHT gezogenen
    // Kandidaten -- bleibt für `improved_policy`/das spätere Policy-Ziel
    // (§5, Phase 4) korrekt als "N(a)=0"-Menge erhalten.

    let mut candidate_node: Vec<Option<usize>> = vec![None; candidates.len()];
    // Tree Reuse: gezogene Kandidaten, zu denen ein uebernommenes Kind gehoert,
    // starten mit diesem Kind (Besuche, Werte, Teilbaum). `visit_candidate!`
    // steigt dort wegen `visits > 0` direkt per `descend_and_backprop` ab.
    if reused {
        for (ci, (act, _, _)) in candidates.iter().enumerate() {
            if let Some(&(_, cid)) = retained_children.iter().find(|(a, _)| a == act) {
                candidate_node[ci] = Some(cid);
                nodes[0].children.push(cid);
            }
        }
    }
    let mut current: Vec<usize> = (0..candidates.len()).collect();

    // Perf-Auftrag (2026-08-02): gebuendelte Erstexpansion ALLER Kandidaten
    // in EINEM Netz-Batch-Aufruf statt `candidates.len()` einzelner Evals,
    // siehe `BATCH_ROOT_EXPANSION`-Doku. NUR wenn (a) der Toggle aktiv ist,
    // (b) mehr als 1 Kandidat da ist (bei genau 1 gibt's nichts zu
    // buendeln, der `candidates.len()<=1`-Zweig unten bleibt unberuehrt),
    // (c) Policy- und Value-Netz IDENTISCH sind (Hybrid-Pfad, Task #88,
    // faellt weiterhin auf den unbatchten Pfad zurueck -- ausserhalb des
    // Scopes dieses Auftrags) und (d) `SHUFFLE_STACK_PEEK_IN_SEARCH` AUS
    // ist (sonst wuerde die geaenderte Kandidaten-Reihenfolge den
    // RNG-Verbrauch verschieben, siehe `BATCH_ROOT_EXPANSION`-Doku).
    let same_net_for_batching = net_value.is_none_or(|v| std::ptr::eq(v, net_policy));
    // Tree Reuse: kein gebuendelter Erstausbau, einige Kandidaten existieren
    // schon (`!reused` ist im Bestand immer wahr).
    if batch_root_expansion
        && candidates.len() > 1
        && same_net_for_batching
        && !SHUFFLE_STACK_PEEK_IN_SEARCH
        && !reused
    {
        let root_state = nodes[0].state.clone();
        batched_expand_root_candidates(
            net_policy, net_value, &root_state, &candidates, &mut nodes, &mut candidate_node, rng,
            search_config,
        );
    }

    // Expandiert (falls nötig) und simuliert EINEN weiteren Besuch für
    // Kandidat `ci` (Index in `candidates`/`candidate_node`).
    macro_rules! visit_candidate {
        ($ci:expr) => {{
            let ci = $ci;
            // par.4d Arm R2: Beleg-Zaehler, reine Zaehlung ohne Rueckwirkung.
            SEARCH_SIMULATIONS.with(|c| c.set(c.get() + 1));
            note_tiling_leaf_sim(search_config, &nodes[0].state);
            match candidate_node[ci] {
                // Klasse W (par.3b): ein Zufallsknoten wird IMMER ueber
                // `descend_and_backprop` besucht (er wuerfelt dort), auch mit
                // 0 Besuchen -- sein eigener Blattwert ist keine Backprop-Quelle.
                Some(cid)
                    if nodes[cid].visits > 0
                        || nodes[cid].dice == DiceNodeKind::Chance
                        || is_stack_chance_kind(&nodes[cid].dice) =>
                {
                    descend_and_backprop(net_policy, net_value, &mut nodes, cid, rng, search_config)
                }
                Some(cid) => {
                    // Perf-Auftrag (2026-08-02): per `batched_expand_root_candidates`
                    // bereits per Batch-Netz-Eval expandiert (Node existiert,
                    // `leaf_value` bereits berechnet), aber NOCH NICHT als
                    // Besuch gezaehlt (`visits==0`, Frisch-Knoten-Default) --
                    // hier NUR den Erstbesuch-Backprop nachholen, KEIN
                    // zweiter Netz-Eval (identische Backprop-Logik wie im
                    // `None`-Zweig unten, ohne die dortige vorangehende
                    // Netz-/Expansionsarbeit, die schon erledigt ist).
                    note_tiling_leaf_arrival(search_config, &nodes[cid]);
                    backprop_path(&mut nodes, cid);
                }
                None if is_stack_chance_edge(&nodes, 0, &candidates[ci].0, search_config) => {
                    // K6: Wurzelkandidat Ziehen/Aufhoeren -> Stapel-Zufallsknoten.
                    let (act, prior, _g) = candidates[ci].clone();
                    let cid = push_stack_chance_node(&mut nodes, 0, act, prior);
                    candidate_node[ci] = Some(cid);
                    descend_and_backprop(net_policy, net_value, &mut nodes, cid, rng, search_config);
                }
                None if is_dice_chance_edge(&nodes, 0, &candidates[ci].0) => {
                    // Klasse W (par.3b): Wurzelkandidat "Platte legen" ->
                    // Zufallsknoten, erster Durchgang wuerfelt sofort.
                    let (act, prior, _g) = candidates[ci].clone();
                    let cid = push_dice_chance_node(&mut nodes, 0, act, prior);
                    candidate_node[ci] = Some(cid);
                    descend_and_backprop(net_policy, net_value, &mut nodes, cid, rng, search_config);
                }
                None => {
                    let (act, prior, _g) = candidates[ci].clone();
                    let mover = nodes[0].state.current_player;
                    crate::profiling::note_gamestate_clone();
                    let mut g = Game { state: nodes[0].state.clone() };
                    if SHUFFLE_STACK_PEEK_IN_SEARCH && act == Action::DrawStackPeek {
                        // par.7 Variante A: aus Sicht des ziehenden Spielers.
                        crate::state::determinize_dome_pool(&mut g.state, Some(mover), rng);
                    }
                    if apply_tree_action(&mut g, &act, search_config) {
                        let mut child_state = g.state;
                        child_state.log.clear();
                        let child = make_node(
                            net_policy, net_value, child_state, Some(0), Some(&nodes[0].state), Some(act), prior, mover, rng,
                            search_config,
                        );
                        let cid = nodes.len();
                        nodes.push(child);
                        nodes[0].children.push(cid);
                        candidate_node[ci] = Some(cid);
                        note_tiling_leaf_arrival(search_config, &nodes[cid]);
                        backprop_path(&mut nodes, cid);
                    }
                    // Fehlgeschlagenes apply_drafting: `candidate_node[ci]`
                    // bleibt `None` -- der Kandidat faellt bei der naechsten
                    // Rangfolge automatisch raus (Q=0-Fallback unten trifft
                    // nie einen ECHTEN Kandidaten, da jeder in `current`
                    // vor der ersten Rangfolge mind. 1 Sim bekommen hat --
                    // ausser bei wiederholtem Fehlschlag, dann bleibt er
                    // einfach auf Q=0 stehen, kein Panik/Sonderfall noetig).
                }
            }
        }};
    }

    if candidates.len() <= 1 {
        for _ in 0..sims {
            visit_candidate!(0);
        }
    } else {
        let m_actual = candidates.len();
        let num_phases = (m_actual as f64).log2().ceil().max(1.0) as u32;
        // G2 (Vollaudit 2026-07-21): das Restbudget wird wie in mctx durch
        // die VERBLEIBENDE Phasenzahl geteilt (Laufvariable, pro Halbierung
        // dekrementiert) -- die frühere Division durch die feste Anfangs-
        // Phasenzahl unterbudgetierte die frühen Phasen und kippte den Rest
        // per Tail-Loop nur auf die Finalisten.
        let mut remaining_phases = num_phases;
        let mut budget_used: u32 = 0;
        let mut phase_num: u32 = 0;
        while current.len() > 1 && budget_used < sims {
            phase_num += 1;
            let remaining_slots = (remaining_phases as usize) * current.len();
            // Invariante "jeder in current bekommt mind. 1 Sim je Phase"
            // (extra >= 1) gilt nur für sims >= m -- bei kleinerem Budget
            // bricht `budget_used >= sims` die Phase vorzeitig ab und
            // unbesuchte Kandidaten bleiben auf dem Q=0-Fallback.
            let extra = (((sims - budget_used) as usize / remaining_slots.max(1)).max(1)) as u32;
            for &ci in &current.clone() {
                for _ in 0..extra {
                    if budget_used >= sims {
                        break;
                    }
                    visit_candidate!(ci);
                    budget_used += 1;
                }
            }
            // Rangfolge: g(a) + ln(prior(a)) + σ(Q̂(a)) -- Q̂ ist der
            // empirische Mittelwert des zugehörigen Wurzelkindes (inzwischen
            // mind. 1x besucht, siehe `extra = max(1, ...)` oben).
            let max_n = current
                .iter()
                .filter_map(|&ci| candidate_node[ci].map(|cid| nodes[cid].visits))
                .max()
                .unwrap_or(0);
            current.sort_by(|&a, &b| {
                let score = |ci: usize| -> f64 {
                    let (_, prior, g) = candidates[ci];
                    let q = match candidate_node[ci] {
                        Some(cid) if nodes[cid].visits > 0 => nodes[cid].value / nodes[cid].visits as f64,
                        _ => 0.0,
                    };
                    g + (prior as f64).max(1e-9).ln() + gumbel_sigma(q, max_n)
                };
                score(b).partial_cmp(&score(a)).unwrap_or(std::cmp::Ordering::Equal)
            });
            let keep = (current.len() / 2).max(2);

            // Anforderung 2c: Trace-Eintrag für DIESE Phase -- `current` ist
            // hier bereits absteigend nach Score sortiert (siehe `sort_by`
            // oben), `rank >= keep` markiert exakt die Kandidaten, die
            // gleich per `truncate` eliminiert werden. Reine Lesezugriffe auf
            // bereits vorhandene Werte, kein Effekt auf `current` selbst.
            if let Some(t) = trace.as_deref_mut() {
                let mut phase_candidates = Vec::with_capacity(current.len());
                for (rank, &ci) in current.iter().enumerate() {
                    let (act, prior, g) = &candidates[ci];
                    let (visits, q) = match candidate_node[ci] {
                        Some(cid) if nodes[cid].visits > 0 => {
                            (nodes[cid].visits, nodes[cid].value / nodes[cid].visits as f64)
                        }
                        Some(cid) => (nodes[cid].visits, 0.0),
                        None => (0, 0.0),
                    };
                    let sigma_q = gumbel_sigma(q, max_n);
                    let score = g + (*prior as f64).max(1e-9).ln() + sigma_q;
                    let description =
                        label_search_move(&SearchMove::Draft(act.clone()), Some(&nodes[0].state)).1;
                    // PREREG_points_head_plates.md (Stufe 2): Netz-Kopf-
                    // Ausgaben am bereits expandierten Kindzustand -- `None`
                    // nur bei wiederholt fehlgeschlagener Expansion (siehe
                    // `GumbelPhaseCandidate::raw_value`-Kommentar).
                    let (raw_value, points_forecast, opp_points_forecast, successor_state_json, mover) =
                        match candidate_node[ci] {
                            Some(cid) => (
                                nodes[cid].raw_value,
                                nodes[cid].points_forecast,
                                nodes[cid].opp_points_forecast,
                                Some(crate::serialize::state_to_json(&nodes[cid].state, false).to_string()),
                                Some(nodes[cid].player_who_acted),
                            ),
                            None => (None, None, None, None, None),
                        };
                    phase_candidates.push(GumbelPhaseCandidate {
                        description,
                        visits,
                        q,
                        sigma_q,
                        score,
                        eliminated: rank >= keep,
                        raw_value,
                        points_forecast,
                        opp_points_forecast,
                        successor_state_json,
                        mover,
                    });
                }
                t.phases.push(GumbelPhase { phase: phase_num, sims_per_survivor: extra, candidates: phase_candidates });
            }

            current.truncate(keep);
            remaining_phases = remaining_phases.saturating_sub(1).max(1);
        }
        // Restbudget (Rundungsreste) auf die verbliebenen Kandidaten verteilen.
        while budget_used < sims {
            for &ci in &current.clone() {
                if budget_used >= sims {
                    break;
                }
                visit_candidate!(ci);
                budget_used += 1;
            }
        }
    }

    // FS3 (`PREREG_asymmetric_selfplay.md` par.3a): `current` sind jetzt die Ueberlebenden der
    // LETZTEN Halving-Stufe (bei einem einzigen Kandidaten dieser eine). N_min
    // = ihre kleinste Besuchszahl (der Rest-Verteiler oben kann um 1
    // streuen). Reines Auslesen, kein Effekt auf Suche oder Zugwahl.
    nodes[0].halving_min_visits = current
        .iter()
        .filter_map(|&ci| candidate_node[ci].map(|cid| nodes[cid].visits))
        .min()
        .unwrap_or(0);
    // Tree Reuse: die Ueberlebenden als Knoten-IDs fuer die finale Zugwahl.
    // Mit uebernommenen Besuchen gilt "Ueberlebende = Kinder mit maximalen
    // Besuchen" nicht mehr (`gumbel_final_root_action` setzt das voraus).
    if let Some(out) = survivors_out {
        out.clear();
        out.extend(current.iter().filter_map(|&ci| candidate_node[ci]));
    }

    // Anforderung 2d: finale Zugwahl -- die Max-Visit-Menge (Sequential-
    // Halving-Überlebende) mit `ln(prior)+σ(Q)` je Finalist, exakt dieselbe
    // Menge/Formel wie `gumbel_final_root_action` (dort erneut, aber
    // unabhängig berechnet -- reiner Lesezugriff auf die fertigen `nodes`,
    // kein Effekt auf das Ergebnis).
    if let Some(t) = trace.as_deref_mut() {
        let children = &nodes[0].children;
        if !children.is_empty() {
            let max_n = children.iter().map(|&c| nodes[c].visits).max().unwrap_or(0);
            for &cid in children {
                if nodes[cid].visits != max_n {
                    continue;
                }
                let description = log_label(&nodes, cid);
                let ln_prior = (nodes[cid].prior as f64).max(1e-9).ln();
                let q = if nodes[cid].visits > 0 { nodes[cid].value / nodes[cid].visits as f64 } else { 0.0 };
                let sigma_q = gumbel_sigma(q, max_n);
                t.finalists.push(GumbelFinalist {
                    description,
                    visits: nodes[cid].visits,
                    ln_prior,
                    sigma_q,
                    score: ln_prior + sigma_q,
                    // PREREG_points_head_plates.md (Stufe 2): reiner
                    // Lesezugriff auf den bereits expandierten Knoten.
                    raw_value: nodes[cid].raw_value,
                    points_forecast: nodes[cid].points_forecast,
                    opp_points_forecast: nodes[cid].opp_points_forecast,
                });
            }
        }
    }

    nodes
}

/// Kurzlabel eines Knotens fürs Log (Aktionsbeschreibung bzw. „Wurzel"). Mit
/// Eltern-Zustand (VOR dem Zug) für Steinanzahl/Füllstand/Strafleisten-Hinweis.
fn log_label(nodes: &[Node], nid: usize) -> String {
    // Klasse W (par.3b): Zufallsknoten und Ausgaenge eigens benennen.
    match &nodes[nid].dice {
        DiceNodeKind::Chance => return "Platte legen (Wuerfel)".to_string(),
        DiceNodeKind::Outcome(r) => return format!("Wuerfel {:?} rot={}", r.source, r.rotation),
        DiceNodeKind::StackDrawChance => return "Stapel ziehen (Zufall)".to_string(),
        DiceNodeKind::StackStopChance => return "Aufhoeren (Zufall)".to_string(),
        DiceNodeKind::StackDrawOutcome(t) => return format!("Stapel oben {t:?}"),
        DiceNodeKind::StackStopOutcome(ids) => return format!("Vorderseiten {ids:?}"),
        DiceNodeKind::Decision => {}
    }
    match &nodes[nid].action {
        None => "Wurzel".to_string(),
        Some(a) => {
            let parent_state = nodes[nid].parent.map(|p| &nodes[p].state);
            label_search_move(&SearchMove::Draft(a.clone()), parent_state).1
        }
    }
}

/// Baut den PUCT-Suchbaum. `add_root_noise` aktiviert Dirichlet-Wurzel-Noise.
/// Mit `log = Some(..)` wird jede Simulation (Selection/Expansion/Eval/Backprop)
/// als Text protokolliert (für den Server-Debug-Log, analog `mcts::build_tree`).
/// Dispatcht komplett auf `build_gumbel_tree`, wenn `USE_GUMBEL_SEARCH` --
/// `log` wird in diesem Fall ignoriert (der textuelle Platzhalter-Eintrag
/// bleibt für Rückwärtskompatibilität, siehe `net_search_log_header`-
/// Konsumenten). `trace` (Task #95, Anforderung 2/3): NUR wenn `Some`, wird
/// zusätzlich der granulare Gumbel-Trace gesammelt (`build_gumbel_tree`) --
/// bei `USE_GUMBEL_SEARCH=false` (PUCT-Legacy-Pfad) bleibt `trace` ungenutzt,
/// PUCT hat keinen strukturierten Trace (nur den bestehenden Text-`log`).
/// ALLE Produktions-Aufrufstellen (Self-Play/Arena) übergeben `None` --
/// byte-identisch zum Vor-Task-#95-Verhalten. `search_config`
/// (PREREG_agent_encapsulation.md par.4 Punkt 4): nur im Gumbel-Pfad
/// wirksam (`gumbel_select_child`) -- der PUCT-Legacy-Pfad unten liest ihn
/// gar nicht, `best_puct` kennt keine Implicit-Minimax-Beimischung.
#[allow(clippy::too_many_arguments)]
fn build_net_tree<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    log: Option<&mut Vec<String>>,
    trace: Option<&mut GumbelTrace>,
    search_config: &SearchConfig,
) -> Vec<Node> {
    build_net_tree_for(net_policy, net_value, state, sims, c_puct, add_root_noise, rng, log, trace, search_config, None)
}

/// [`build_net_tree`] mit optionalem BETRACHTER der Wurzel-Determinisierung
/// ([`determinize_root_for`]). `None` ist der Bestand und wird von allen
/// Aufrufern ausser [`moon_order_post_search`] benutzt.
#[allow(clippy::too_many_arguments)]
fn build_net_tree_for<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    mut log: Option<&mut Vec<String>>,
    trace: Option<&mut GumbelTrace>,
    search_config: &SearchConfig,
    viewer: Option<usize>,
) -> Vec<Node> {
    if USE_GUMBEL_SEARCH {
        if let Some(l) = log.as_deref_mut() {
            l.push("  GUMBEL-SUCHE (kein granularer Text-Sim-Trace -- strukturierter Trace siehe `gumbel_trace`-Feld, falls angefordert)".to_string());
        }
        return build_gumbel_tree_for(
            net_policy, net_value, state, sims, add_root_noise, rng, trace, search_config, viewer,
        );
    }
    let names = [state.players[0].name.as_str(), state.players[1].name.as_str()];
    let mut root_state = state.clone();
    root_state.log.clear();
    if DETERMINIZE_ROOT_HIDDEN_INFO {
        determinize_root_for(&mut root_state, viewer, rng);
    }
    let root_player = root_state.current_player;
    // Variante B: siehe `build_gumbel_tree_inner_for` (Identitaet bei Knopf 0).
    let leaf_config = with_round_transition_leaf_context(search_config, viewer.unwrap_or(root_player), rng);
    let search_config = &leaf_config;
    // par.4i-d ST: Besitzer = Wurzelspieler (nicht `viewer`); bei Knopf aus Identitaet.
    let tiling_leaf_config = with_tiling_leaf_context(search_config, root_player, root_state.round_number);
    let search_config = &tiling_leaf_config;
    let mut nodes =
        vec![make_node(net_policy, net_value, root_state, None, None, None, 0.0, root_player, rng, search_config)];
    // K1: siehe `build_gumbel_tree`.
    let root_config = with_root_margin(search_config, &nodes[0]);
    let search_config = &root_config;

    macro_rules! logln {
        ($($arg:tt)*) => { if let Some(l) = log.as_deref_mut() { l.push(format!($($arg)*)); } };
    }

    // Dirichlet-Noise auf die Wurzel-Priors mischen (Self-Play-Exploration).
    if add_root_noise && !nodes[0].untried.is_empty() {
        let noise = dirichlet(nodes[0].untried.len(), DIRICHLET_ALPHA, rng);
        for (i, entry) in nodes[0].untried.iter_mut().enumerate() {
            entry.1 = ((1.0 - DIRICHLET_EPS) * (entry.1 as f64) + DIRICHLET_EPS * noise[i]) as f32;
        }
        nodes[0]
            .untried
            .sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        logln!("  ROOT-NOISE gemischt (Dirichlet alpha={DIRICHLET_ALPHA}, eps={DIRICHLET_EPS})");
    }

    for sim in 0..sims {
        logln!("=== Sim {}/{} ===", sim + 1, sims);

        // Selection + (eine) Expansion.
        let mut nid = 0;
        // Fund 5 (externer Hinweis, 2026-07-20): ein fehlgeschlagenes
        // `apply_drafting` verwarf den Kandidaten still und liess `nid` auf
        // dem PARENT stehen -- die anschliessende Eval/Backprop-Sektion
        // backprop'te dann fälschlich noch einmal den Parent-eigenen,
        // bereits bekannten Blattwert (verzerrte Besuchszahlen ohne echten
        // Informationsgewinn). Fix: diese Sim sauber überspringen (kein
        // Eval/Backprop), statt den Parent nochmal zu zählen.
        let mut expansion_failed = false;
        loop {
            // Klasse W (par.3b), gleiche Regel wie in `descend_and_backprop`:
            // am Zufallsknoten wuerfeln statt waehlen.
            if nodes[nid].dice == DiceNodeKind::Chance {
                match dice_chance_step(net_policy, net_value, &mut nodes, nid, rng, search_config) {
                    Some((oid, true)) => {
                        nid = oid;
                        break;
                    }
                    Some((oid, false)) => {
                        nid = oid;
                        continue;
                    }
                    None => {
                        expansion_failed = true;
                        break;
                    }
                }
            }
            if nodes[nid].terminal {
                logln!("  SELECT #{nid} [{}] terminal", log_label(&nodes, nid));
                break;
            }
            // Progressive Widening ÜBER dem POLICY_MASS_CUTOFF-Präfix (externer
            // Bugfix-Hinweis, 2026-07-20): `untried` ist bereits beim Erzeugen des
            // Knotens auf den Cutoff-Präfix gekappt (siehe `build_untried_actions`,
            // schließt den Long Tail dauerhaft aus -- das bleibt), ABER ohne
            // zusätzliche Bremse hier würde ein Knoten mit dutzenden Kandidaten
            // (Runde 1, ~49% Top-1-Masse) seinen KOMPLETTEN Präfix erst voll
            // ausrollen (ein Kind pro Sim), bevor PUCT überhaupt einmal zwischen
            // ihnen differenzieren kann -- bei 150 Sims faktisch Breitensuche mit
            // Tiefe ~1-2 statt echter Suche. Derselbe `MAX_ACTIONS + WIDEN_FACTOR·
            // √N`-Wachstumscap wie `crate::mcts` (Heuristik-Suche) angewendet,
            // NUR auf den bereits gekappten Präfix -- der Long Tail bleibt
            // dauerhaft ausgeschlossen, aber selbst die guten Kandidaten kommen
            // erst nach und nach ins Spiel, sodass PUCT früh differenzieren kann.
            let widen_allowed = crate::mcts::MAX_ACTIONS
                + (crate::mcts::WIDEN_FACTOR * (nodes[nid].visits as f64).sqrt()) as usize;
            if !nodes[nid].untried.is_empty() && nodes[nid].children.len() < widen_allowed {
                let (act, prior) = nodes[nid].untried.remove(0); // höchster Prior zuerst
                if is_dice_chance_edge(&nodes, nid, &act) {
                    nid = push_dice_chance_node(&mut nodes, nid, act, prior);
                    continue;
                }
                let mover = nodes[nid].state.current_player;
                crate::profiling::note_gamestate_clone();
                let mut g = Game { state: nodes[nid].state.clone() };
                // Verdeckte-Information-Fix (externer Hinweis, Fund 6,
                // 2026-07-20): `execute_draw_stack_peek` (aufgerufen via
                // `apply_drafting` bei `DrawStackPeek`) liest sonst
                // `dome_tile_pool.remove(0)` -- die ECHTE, im realen Spiel
                // eigentlich verdeckte oberste Platte. Dieselbe
                // Determinisierung wie `round_transition_deep::
                // simulate_one_round` (mischt den Restpool einmalig beim
                // Runden-Eintritt): hier einmalig VOR jedem simulierten Peek,
                // da genau in diesem Moment eine neue verdeckte Information
                // aufgedeckt würde. `dome_tile_pool` enthält an dieser Stelle
                // ohnehin nur noch die ungezogenen Platten -- eine
                // Sonderbehandlung für bereits aufgedeckte ist nicht nötig.
                // BERICHTIGT 2026-09-10 (PREREG_dome_stack_information_sets.md
                // par.7 Variante A): "volles Mischen ist exakt richtig" war
                // falsch -- der zurueckgelegte Block des ziehenden Spielers
                // ist ihm bekannt, `determinize_dome_pool` laesst ihn stehen.
                if SHUFFLE_STACK_PEEK_IN_SEARCH && act == Action::DrawStackPeek {
                    // par.7 Variante A: aus Sicht des ziehenden Spielers.
                    crate::state::determinize_dome_pool(&mut g.state, Some(mover), rng);
                }
                if apply_tree_action(&mut g, &act, search_config) {
                    let mut child_state = g.state;
                    child_state.log.clear();
                    let terminal = child_state.phase != Phase::Drafting;
                    let ply = child_ply(&nodes, nid, mover);
                    let child = make_node_at(
                        net_policy,
                        net_value,
                        child_state,
                        Some(nid),
                        Some(&nodes[nid].state),
                        Some(act.clone()),
                        prior,
                        mover,
                        rng,
                        search_config,
                        ply,
                    );
                    let cid = nodes.len();
                    nodes.push(child);
                    nodes[nid].children.push(cid);
                    logln!(
                        "  EXPAND #{nid} +[{}] → #{cid} (Zug: {}, prior={:.1}%{})",
                        label_search_move(&SearchMove::Draft(act), Some(&nodes[nid].state)).1,
                        names[mover],
                        prior * 100.0,
                        if terminal { ", terminal" } else { "" }
                    );
                    nid = cid;
                } else {
                    expansion_failed = true;
                }
                break;
            }
            if nodes[nid].children.is_empty() {
                break;
            }
            let cid = best_puct(&nodes, nid, c_puct);
            if log.is_some() {
                let sqrt_pv = (nodes[nid].visits.max(1) as f64).sqrt();
                let psum: f64 = nodes[nid]
                    .children
                    .iter()
                    .map(|&c| nodes[c].prior as f64)
                    .sum::<f64>()
                    .max(1e-8);
                let n = nodes[cid].visits as f64;
                let q = if n > 0.0 { nodes[cid].value / n } else { 0.0 };
                let p = nodes[cid].prior as f64 / psum;
                let u = c_puct * p * sqrt_pv / (1.0 + n);
                logln!(
                    "  SELECT #{nid} → #{cid} [{}] (Zug: {}) N={} P={:.3} Q={:.3} U={:.3} → {:.3}",
                    log_label(&nodes, cid), names[nodes[cid].player_who_acted],
                    nodes[cid].visits, p, q, u, q + u
                );
            }
            nid = cid;
        }

        if expansion_failed {
            logln!("  SKIP   Sim {} (apply_drafting fehlgeschlagen, kein Backprop)", sim + 1);
            continue;
        }

        // Eval: Blattwert wurde schon bei Knoten-Erzeugung berechnet (make_node).
        let value = nodes[nid].leaf_value;
        // Zweitakkumulator wie in `backprop_path`.
        let own = nodes[nid].own_leaf_value;
        let win_p = nodes[nid].win_p_leaf;
        let margin = nodes[nid].margin_leaf;
        logln!(
            "  EVAL   #{nid} ({}) win[{}]={:.3} win[{}]={:.3}",
            if ACTIVE_LEAF == LeafEval::Net { "Netz-Value" } else { "DFS-Solver" },
            names[0], value[0], names[1], value[1]
        );

        // Backprop (Netz-Blattwert, player_who_acted-Sicht).
        let mut bp = String::from("  BACKPROP");
        let mut cur = Some(nid);
        while let Some(i) = cur {
            nodes[i].visits += 1;
            let delta = value[nodes[i].player_who_acted];
            nodes[i].value += delta;
            nodes[i].own_value_sum += own[nodes[i].player_who_acted];
            nodes[i].win_p_sum += win_p[nodes[i].player_who_acted];
            add_margin_contribution(&mut nodes[i], margin);
            if log.is_some() {
                bp.push_str(&format!(" #{i}+={delta:.3}({})", names[nodes[i].player_who_acted]));
            }
            cur = nodes[i].parent;
        }
        logln!("{bp}");
    }

    nodes
}

/// Beste Drafting-Aktion per Netz-PUCT (meistbesuchtes Wurzelkind). None außerhalb
/// der Drafting-Phase. `add_root_noise` nur im Self-Play aktivieren.
/// `search_config` (PREREG_agent_encapsulation.md par.3/par.4): pro-Seite-
/// Suchkonfiguration (Welle 1: nur `implicit_minimax_alpha`), vom Aufrufer
/// (typischerweise `self_play::NetArenaAgent`) durchgereicht.
pub fn net_search_drafting_action<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Option<Action> {
    if state.phase != Phase::Drafting {
        return None;
    }
    // Runde 5: exakte Alpha-Beta-Wahl statt Netz-PUCT -- die BLATTBEWERTUNG
    // dort ist exakt (optimales Tiling + Endwertung des erreichten Bretts),
    // was das Netz nur schaetzen kann. Dass das die bessere Wahl IST, war nie
    // gegatet: siehe `SearchConfig::r5_net_solver` fuer den Knopf je Seite und
    // `PREREG_r5_net_vs_solver.md` fuer die Gegenprobe.
    if r5_solver_takes_over(state, search_config) {
        return r5_solver_action(state, search_config);
    }
    // PREREG_ismcts_determinizations.md: Getter statt Konstante (siehe
    // `num_determinizations`-Doku) -- der `<= 1`-Kurzschluss bleibt exakt
    // erhalten, `k=1` (Default) ist weiterhin byte-identisch.
    let k = num_determinizations();
    if k <= 1 {
        let nodes = build_net_tree(net, None, state, sims, c_puct, add_root_noise, rng, None, None, search_config);
        let best = select_final_root_child(&nodes)?;
        // Ast W (par.4b): aktiv VOR der Mondstapel-Nachsuche (sie laeuft auf dem gewaehlten
        // Finalisten), Schatten DANACH (der Zug ist dann fertig, siehe `world_check_shadow`).
        // Bei `world_check` 0 (Bestand) beide Aufrufe die Identitaet ohne Zugriff.
        let best = world_check_active(net, state, &nodes, best, sims, rng, search_config);
        // `PREREG_moon_stack_order.md` par.9: Early-Out bei jedem anderen
        // Wert als 2 -- unveraendert bitidentisch.
        let chosen = moon_order_post_search(
            net, None, state, nodes[best].action.clone(), c_puct, rng, search_config,
        );
        world_check_shadow(net, state, &nodes, best, sims, rng, search_config);
        return chosen;
    }
    // ISMCTS-Mehrfach-Determinisierung (Task #65): finale Zugwahl = argmax
    // der über die Welten GEMITTELTEN completed-Q-Politik (siehe
    // `average_completed_q_policy`-Kommentar), nicht mehr
    // `select_final_root_child` auf einem Einzelbaum -- letzteres hätte
    // keinen sinnvollen "einen" Baum mehr, über den es entscheiden könnte.
    let forest = build_determinized_forest(net, None, state, sims, c_puct, add_root_noise, k, rng, search_config);
    let chosen = average_completed_q_policy(&forest)
        .into_iter()
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(a, _)| a);
    moon_order_post_search(net, None, state, chosen, c_puct, rng, search_config)
}

/// Arena-Einstieg MIT Teilbaum-Wiederverwendung (`PREREG_tree_reuse.md`
/// par.2). `retained` ist der vom Agenten gehaltene Baum dieser Seite; er wird
/// hier verbraucht und durch den neuen Baum ersetzt.
///
/// Faellt auf [`net_search_drafting_action`] zurueck (und verwirft den
/// gehaltenen Baum), wenn der Knopf aus ist oder ein Fall vorliegt, fuer den der
/// Entwurf nicht gebaut ist: PUCT-Pfad, ISMCTS mit k > 1, Klasse-W-
/// Zufallsknoten, Runde 5 NUR bei `tree_reuse_round5 == false` (par.5.4,
/// Default an = Runde 5 mit Reuse; der Code zwingt den Ausschluss nicht, siehe
/// par.2a Punkt 7) und der Runde-5-Loeser. Wurzelrauschen gibt es hier nicht
/// (Arena: `add_root_noise = false`).
pub fn net_search_drafting_action_reuse<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    rng: &mut R,
    search_config: &SearchConfig,
    retained: &mut Option<RetainedTree>,
) -> Option<Action> {
    let plain = !search_config.tree_reuse
        || !USE_GUMBEL_SEARCH
        || num_determinizations() > 1
        || search_config.dome_dice_side.is_some()
        || state.phase != Phase::Drafting
        // par.5.4 (ENTSCHIEDEN 2026-10-06): Runde 5 nur bei `tree_reuse_round5`
        // aus ausgeschlossen; Default an = Runde 5 wird mitgenommen.
        || (!search_config.tree_reuse_round5 && crate::round5::applies(state))
        || r5_solver_takes_over(state, search_config);
    if plain {
        *retained = None;
        return net_search_drafting_action(net, state, sims, c_puct, false, rng, search_config);
    }
    let (start, reuse_miss) = take_reuse_start(retained.take(), state);
    let retained_visits = start.as_ref().map(|n| n[0].visits);
    let mut survivors: Vec<usize> = Vec::new();
    // Gleicher Rumpf wie `build_net_tree` -> `build_gumbel_tree_for` (Betrachter
    // `None`, `BATCH_ROOT_EXPANSION`), nur mit Startbaum und Ueberlebenden.
    let nodes = build_gumbel_tree_inner_for(
        net,
        None,
        state,
        sims,
        false,
        rng,
        None,
        BATCH_ROOT_EXPANSION,
        search_config,
        None,
        start,
        Some(&mut survivors),
        None,
    );
    note_tree_reuse(state.current_player, retained_visits, sims, reuse_miss);
    let best: Option<usize> = if retained_visits.is_some() {
        gumbel_final_root_action_among(&nodes, &survivors).map(|baseline| {
            color_denial_probe(&nodes, baseline);
            apply_denial_tiebreak(&nodes, baseline)
        })
    } else {
        // Kein Treffer: Zugwahl exakt wie im Bestand.
        select_final_root_child(&nodes)
    };
    let best = best?;
    // Ast W (par.4b): auch mit Reuse-Baum, Reihenfolge wie in `net_search_drafting_action`;
    // bei `world_check` 0 die Identitaet ohne Zugriff.
    let best = world_check_active(net, state, &nodes, best, sims, rng, search_config);
    let action = nodes[best].action.clone();
    let chosen = moon_order_post_search(net, None, state, action, c_puct, rng, search_config);
    world_check_shadow(net, state, &nodes, best, sims, rng, search_config);
    *retained = Some(RetainedTree { nodes });
    chosen
}

/// Task #88 (Hybrid-Suche, kausaler Kopf-Test): wie [`net_search_drafting_action`],
/// aber Priors/Moon-Order kommen von `net_policy`, Blattwert (Value+Points)
/// von `net_value` -- zwei UNTERSCHIEDLICHE Netze, um zu isolieren, ob die
/// Arena-Stärke eines Kandidaten aus dem Policy- oder dem Value-Kopf kommt
/// (siehe `make_node`-Kommentar für die Verdrahtung). `net_policy`/`net_value`
/// DÜRFEN dieselbe Referenz sein -- dann ist das Ergebnis BYTE-IDENTISCH zu
/// `net_search_drafting_action(net_policy, ...)` (Paritätstest siehe
/// Testmodul: `hybrid_search_with_equal_nets_matches_plain_search`). Nur für
/// die diagnostische Arena gedacht (`self_play::run_net_vs_net_arena_hybrid`),
/// KEIN Self-Play-/Trainingspfad.
pub fn net_search_drafting_action_hybrid<R: Rng + ?Sized>(
    net_policy: &Net,
    net_value: &Net,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    search_config: &SearchConfig,
) -> Option<Action> {
    if state.phase != Phase::Drafting {
        return None;
    }
    if r5_solver_takes_over(state, search_config) {
        return r5_solver_action(state, search_config);
    }
    let k = num_determinizations();
    if k <= 1 {
        let nodes = build_net_tree(
            net_policy, Some(net_value), state, sims, c_puct, add_root_noise, rng, None, None, search_config,
        );
        let best = select_final_root_child(&nodes)?;
        // par.9: die Nachsuche nutzt dieselbe Kopf-/Blatt-Trennung wie die
        // Hauptsuche -- Moon-Prior aus `net_policy`, Blattwert aus
        // `net_value`. Bei gleichen Netzen ist das derselbe Codepfad wie
        // oben (Paritaets-Zusage dieser Funktion).
        return moon_order_post_search(
            net_policy,
            Some(net_value),
            state,
            nodes[best].action.clone(),
            c_puct,
            rng,
            search_config,
        );
    }
    let forest = build_determinized_forest(
        net_policy,
        Some(net_value),
        state,
        sims,
        c_puct,
        add_root_noise,
        k,
        rng,
        search_config,
    );
    let chosen = average_completed_q_policy(&forest)
        .into_iter()
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(a, _)| a);
    moon_order_post_search(net_policy, Some(net_value), state, chosen, c_puct, rng, search_config)
}

/// Wie [`net_search_drafting_action`], liefert zusätzlich ein debug.html-kompatibles
/// Analyse-Dict je Wurzelkind: rohen Netz-Prior (`net_prob`/`net_prob_norm`, VOR jeder
/// Suche – das eigentliche Policy-Head-Signal) zusammen mit den PUCT-Such-Stats
/// (`mcts_visits`/`mcts_share`/`mcts_q`). Für den Server (Mensch-vs-Netz) und Debug-UI;
/// `add_root_noise` hier i.d.R. `false` (Dirichlet-Noise ist nur ein Self-Play-Kniff).
/// Mit `log = Some(..)` wird zusätzlich ein Sim-für-Sim-Trace protokolliert
/// (für den Server-Debug-Log-Button, analog zur Heuristik). `collect_trace`
/// (Task #95, Anforderung 1-3): NUR wenn `true`, werden zusätzlich der
/// ROOT-Value-Breakdown (`value_debug`-Feld) und der granulare Gumbel-Trace
/// (`gumbel_trace`-Feld) im Analyse-Dict befüllt -- kostet EINEN zusätzlichen
/// Netz-Forward-Pass (`compute_root_value_debug`) plus ein paar zusätzliche
/// `Vec`-Pushes während des Baumaufbaus, sonst KEINE Änderung an Auswahl/
/// Backprop/RNG-Verbrauch (Paritätstest siehe Testmodul). Alle
/// Produktions-Aufrufstellen (`ai_step_net_json`/`ai_drafting_net_step`)
/// übergeben `false` -- nur `ai_debug_net_json` (reiner Analyse-Endpunkt,
/// kein Zug wird angewendet) übergibt `true`.
/// Wie [`net_search_with_tree`], aber mit UEBERGEBENER Suchkonfiguration statt
/// `SearchConfig::from_env()`.
///
/// Angelegt 2026-09-13 fuer die Schwierigkeitsleiter
/// (`PREREG_difficulty_levels.md` par.12c Schritt 2, Weg A): eine Stufe ist
/// eine Spec-DATEI, und der GUI-Zugpfad muss sie lesen koennen, ohne dass
/// jemand prozessweite Umgebungsvariablen setzt. `py.rs` haelt die aktive
/// Konfiguration als Feld der Partie und reicht sie hier herein.
///
/// ADDITIV: [`net_search_with_tree`] bleibt und delegiert mit `from_env()`,
/// ist also bit-identisch zu vorher.
#[allow(clippy::too_many_arguments)]
pub fn net_search_with_tree_with_config<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    log: Option<&mut Vec<String>>,
    collect_trace: bool,
    search_config: SearchConfig,
) -> (Option<Action>, Value) {
    net_search_with_tree_inner(net, state, sims, c_puct, add_root_noise, rng, log, collect_trace, search_config)
}

pub fn net_search_with_tree<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    log: Option<&mut Vec<String>>,
    collect_trace: bool,
) -> (Option<Action>, Value) {
    // s. Doku der `_with_config`-Schwester oben: hier bleibt der Bestandsweg
    // ueber die Umgebung, damit jeder heutige Aufrufer bit-identisch bleibt.
    let cfg = SearchConfig::from_env();
    net_search_with_tree_inner(net, state, sims, c_puct, add_root_noise, rng, log, collect_trace, cfg)
}

#[allow(clippy::too_many_arguments)]
fn net_search_with_tree_inner<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    sims: u32,
    c_puct: f64,
    add_root_noise: bool,
    rng: &mut R,
    mut log: Option<&mut Vec<String>>,
    collect_trace: bool,
    search_config: SearchConfig,
) -> (Option<Action>, Value) {
    if state.phase != Phase::Drafting {
        return (None, Value::Null);
    }
    if r5_solver_takes_over(state, &search_config) {
        // par.5a: Bauform und Budget der Seite. Mit Default-Feldern derselbe
        // Rechenweg wie `round5::choose_action_with_analysis`.
        return crate::round5::choose_action_with_analysis_for_side(
            state,
            search_config.r5_solver_iterative,
            search_config.r5_solver_node_budget,
        );
    }
    // Debug-UI-/Mensch-vs-Netz-Einstieg (py.rs, kein Arena-/Self-Play-Pfad).
    //
    // Die Suchkonfiguration kommt seit 2026-09-13 als PARAMETER herein statt
    // hier aus der Umgebung gelesen zu werden (PREREG_difficulty_levels.md
    // par.12c Schritt 2). Der Bestands-Einstieg `net_search_with_tree` reicht
    // weiter `SearchConfig::from_env()` durch -- fuer ihn aendert sich nichts.
    // Neu ist nur, dass `py.rs` die Konfiguration der PARTIE hereingeben kann,
    // damit eine Schwierigkeitsstufe als Spec-Datei reisen kann (par.4.2) und
    // nicht als prozessweiter Env-Schalter, den `from_env` fuer die
    // Heuristik-Variante ausdruecklich ablehnt. Der frueher hier vermerkte
    // Vorbehalt ("AUSSERHALB des Wave-1-Scopes von
    // PREREG_agent_encapsulation.md, keine Pro-Seite-Spec vorgesehen") ist
    // damit eingeloest: dieser Pfad hat jetzt seine Pro-Partie-Spec.
    let k = num_determinizations();
    if k <= 1 {
        let mut trace = if collect_trace { Some(GumbelTrace::default()) } else { None };
        let nodes = build_net_tree(
            net, None, state, sims, c_puct, add_root_noise, rng, log, trace.as_mut(), &search_config,
        );
        let (action, analysis) = net_search_with_tree_from_nodes(state, sims, &nodes, trace.as_ref());
        // `PREREG_moon_stack_order.md` par.9: Early-Out bei jedem anderen
        // Wert als 2, also bitidentisch fuer GUI und Debug-Endpunkt im
        // Bestand. BEWUSSTE Einschraenkung bei 2: `analysis` beschreibt das
        // KANDIDATENFELD der ersten Suche, und dort steht die Reihenfolge
        // nicht mehr zur Wahl (kein Fan-out). Die Debug-Ansicht zeigt fuer
        // den gewaehlten Zug deshalb die kanonische Reihenfolge, waehrend
        // die zurueckgegebene AKTION die nachgesuchte traegt.
        let action =
            moon_order_post_search(net, None, state, action, c_puct, rng, &search_config);
        return (action, analysis);
    }
    // ISMCTS-Mehrfach-Determinisierung: kein granularer Sim-für-Sim-Trace je
    // Welt (würde N verschachtelte "=== Sim x/y ==="-Folgen ergeben, kaum
    // lesbar) -- ein einzelner Hinweis genügt, gleiches Muster wie
    // `build_net_tree`s Gumbel-Dispatch-Log. Strukturierter Gumbel-Trace
    // (`collect_trace`) ist im Mehrwelten-Pfad NICHT unterstützt (aktuell
    // ohnehin nur ueber `MOSAIC_NUM_DETERMINIZATIONS>1` erreichbar, Default
    // weiterhin `k=1`, siehe `num_determinizations`-Doku).
    if let Some(l) = log.as_deref_mut() {
        l.push(format!("  ISMCTS: {k} Determinisierungen (kein granularer Sim-Trace je Welt)"));
    }
    let forest =
        build_determinized_forest(net, None, state, sims, c_puct, add_root_noise, k, rng, &search_config);
    let (action, analysis) = net_search_with_tree_from_forest(state, sims, &forest);
    let action = moon_order_post_search(net, None, state, action, c_puct, rng, &search_config);
    (action, analysis)
}

/// `net_search_with_tree`s Debug-Analyse-Dict aus einem EINZELNEN Baum
/// (`NUM_DETERMINIZATIONS <= 1`-Pfad, unverändert gegenüber vor Task #65).
/// `trace` (Task #95): nur `Some`, wenn `collect_trace=true` angefordert --
/// befüllt zusätzlich `value_debug`/`gumbel_trace`/`value`/`win_pct`.
fn net_search_with_tree_from_nodes(
    state: &GameState,
    sims: u32,
    nodes: &[Node],
    trace: Option<&GumbelTrace>,
) -> (Option<Action>, Value) {
    let best = select_final_root_child(nodes);
    let total_visits: u32 = nodes[0].children.iter().map(|&c| nodes[c].visits).sum();
    let prior_sum: f64 = nodes[0]
        .children
        .iter()
        .map(|&c| nodes[c].prior as f64)
        .sum::<f64>()
        .max(1e-8);

    let mut child_ids = nodes[0].children.clone();
    child_ids.sort_by(|a, b| nodes[*b].visits.cmp(&nodes[*a].visits));

    let mut chosen_id: Option<usize> = None;
    let moves: Vec<Value> = child_ids
        .iter()
        .enumerate()
        .map(|(i, &cid)| {
            let node = &nodes[cid];
            let q = if node.visits > 0 { node.value / node.visits as f64 } else { 0.0 };
            let (typ, desc, cat, _mv) = match &node.action {
                Some(a) => label_search_move(&SearchMove::Draft(a.clone()), Some(state)),
                None => ("?", "?".to_string(), "pass", Value::Null),
            };
            // Task #89: `action_to_env_dict`-Schema (self_play.rs) -- NICHT
            // dasselbe wie `label_search_move`s `serialize::action_to_dict`
            // (unterschiedliche Feldnamen, z.B. `display_index` vs. `tile_id`)!
            // Nur `action_to_env_dict` passt zu `neural_net.py::action_to_id`
            // und damit zur festen NUM_ACTIONS-Indizierung eines Kandidaten-
            // Netzes (Oracle-Metriken, tools/oracle_metrics.py). Rein additiv,
            // bisherige Konsumenten (Debug-UI) ignorieren das neue Feld.
            let env_action = node.action.as_ref().map(|a| action_to_env_dict(state, a));
            let is_chosen = best == Some(cid);
            if is_chosen {
                chosen_id = Some(i);
            }
            // Task #97 (Lehrer-Modus-Feedback): `ChooseDomeSlot`/`ChooseDrawStackSlot`
            // tragen selbst KEINE Rotation (Platzhalter 0, siehe moves.rs) -- die
            // Rotationswahl ist ein separater `ChooseDomeRotation`-Zug, der als
            // KIND dieses Wurzelkandidaten im Suchbaum steht (game.rs::drafting_actions
            // liefert nach `ChooseDomeSlot`/`ChooseDrawStackSlot` via `pending_dome_choice`
            // ausschließlich `ChooseDomeRotation`-Kandidaten). Rein lesender Zugriff auf
            // bereits vorhandene Baumdaten (`node.children`) -- KEIN Effekt auf Suche/
            // Selektion/Backprop/RNG (nur diese Debug-JSON-Zusammenstellung betroffen).
            let best_rotation = node
                .children
                .iter()
                .filter_map(|&gc| match &nodes[gc].action {
                    Some(Action::ChooseDomeRotation(rot)) => Some((&nodes[gc], *rot)),
                    _ => None,
                })
                .max_by_key(|(gnode, _)| gnode.visits)
                .map(|(gnode, rot)| {
                    let gq = if gnode.visits > 0 { gnode.value / gnode.visits as f64 } else { 0.0 };
                    json!({ "rotation": rot, "visits": gnode.visits, "q": gq, "win_pct": gq * 100.0 })
                });
            json!({
                "action_id": i,
                "type": typ,
                "description": desc,
                "category": cat,
                "action": env_action,
                "net_prob": node.prior,
                "net_prob_norm": node.prior as f64 / prior_sum,
                "mcts_visits": node.visits,
                "mcts_share": if total_visits > 0 { node.visits as f64 / total_visits as f64 } else { 0.0 },
                "mcts_q": q,
                "mcts_win_pct": q * 100.0,
                // Task #95 (Anforderung 1): Netz-Blattwert DIESES Kindzustands,
                // aus Sicht des Spielers, der den Zug gemacht hat (dieselbe
                // Perspektive wie `mcts_q`/`node.value` -- siehe `node_own_value`-
                // Kommentar) -- bereits bei Expansion berechnet (`make_node`),
                // hier nur ausgelesen. Zeigt die Netz-ERSTEINSCHÄTZUNG dieses
                // Zugs, VOR jeder weiteren Suchvertiefung -- Divergenz zu
                // `mcts_q` zeigt, wo die Suche vom Netz abweicht.
                "net_leaf_value": node.leaf_value[node.player_who_acted],
                // PREREG_points_head_plates.md (Stufe 2): rohe Netz-Kopf-
                // Ausgaben AM KINDZUSTAND `node` (dieselbe Ego-Perspektive
                // wie `net_leaf_value` oben) -- `points_forecast`/
                // `opp_points_forecast` waren bereits als `Node`-Felder da
                // (Denial-Tiebreak, Task E3), `raw_value` ist additiv NEU
                // (siehe `Node::raw_value`-Kommentar). Reiner Lesezugriff,
                // kein Zusatz-Netz-Aufruf, `None` bei Netzen ohne den
                // jeweiligen Kopf.
                "net_raw_value": node.raw_value,
                "net_points_forecast": node.points_forecast,
                "net_opp_points_forecast": node.opp_points_forecast,
                "max_depth": subtree_depth(nodes, cid),
                "chosen": is_chosen,
                // Task #97: besuchsstärkste Rotationswahl (Kind-Knoten) für
                // choose_dome_slot/choose_draw_stack_slot -- `null`, falls die Suche
                // diesen Kandidaten nie bis zur Rotationsstufe vertieft hat (kleines
                // Sim-Budget) oder der Kandidat kein Kuppelzug ist.
                "best_rotation": best_rotation,
            })
        })
        .collect();

    let root_visits = nodes[0].visits.max(1) as f64;
    let root_q = nodes[0].value / root_visits;

    // Task #95 (Anforderung 1): Root-Value-Anzeige -- `value`/`win_pct` sind
    // bestehende, vom Frontend (`debug.html`) bereits konsumierte Top-Level-
    // Felder (bisher IMMER `Null` im Netz-Pfad, siehe Git-Historie); mit
    // `value_debug` befüllt (nur wenn `collect_trace=true`) zeigen sie jetzt
    // den tatsächlichen Netz-Rohwert/die Ego-Win-Wahrscheinlichkeit der
    // Wurzel. `gumbel_trace` (Anforderung 2) bleibt `Null`, wenn kein Trace
    // angefordert wurde ODER die Suche nicht im Gumbel-Modus lief (PUCT-
    // Legacy-Pfad sammelt keinen Trace, siehe `build_net_tree`-Kommentar).
    let (value_field, win_pct_field, value_debug_field) = match trace.and_then(|t| t.root_value.as_ref()) {
        Some(vd) => (json!(vd.raw_value), json!(vd.win_prob * 100.0), vd.to_json()),
        None => (Value::Null, Value::Null, Value::Null),
    };
    let gumbel_trace_field = match trace {
        Some(t) if !t.top_m.is_empty() || !t.finalists.is_empty() => t.to_json(),
        _ => Value::Null,
    };

    let analysis = json!({
        "current_player": nodes[0].player_who_acted,
        "ai_player": state.current_player,
        "value": value_field,
        "win_pct": win_pct_field,
        "value_debug": value_debug_field,
        "gumbel_trace": gumbel_trace_field,
        "has_net": true,
        "simulations": sims,
        // Gesamtzahl legaler Züge (unabhängig vom Widening) vs. tatsächlich
        // durchsuchte Wurzelkinder – Server-Debug-UI zeigt "considered/total".
        "num_actions": nodes[0].n_actions,
        "num_actions_considered": nodes[0].children.len(),
        "max_depth": subtree_depth(nodes, 0),
        "ai_action": chosen_id,
        "moves": moves,
        "tree": json!({
            "visits": nodes[0].visits,
            "win_pct": root_q * 100.0,
            "depth": subtree_depth(nodes, 0),
            "n_children": nodes[0].children.len(),
        }),
    });

    let chosen = best.and_then(|cid| nodes[cid].action.clone());
    (chosen, analysis)
}

/// `net_search_with_tree`s Debug-Analyse-Dict aus dem Determinisierungs-Wald
/// (`NUM_DETERMINIZATIONS > 1`). Baut dieselben Felder wie
/// `net_search_with_tree_from_nodes`, aber aus den über die Welten
/// AGGREGIERTEN Größen (`aggregate_root_child_stats`/
/// `average_completed_q_policy`, siehe dortige Kommentare) statt einem
/// Einzelbaum -- "gewählter Zug" folgt derselben Regel wie
/// `net_search_drafting_action` (argmax gemittelte completed-Q-Politik).
/// Strukturelle Felder ohne sinnvolles Mehrwelten-Äquivalent (rohe
/// Netz-Priors VOR jeder Suche, `n_actions`) kommen repräsentativ aus der
/// ERSTEN Welt -- laut Befund im `NUM_DETERMINIZATIONS`-Kommentar sind
/// Wurzel-Kandidaten UND deren Priors (maskierte Features) weltunabhängig,
/// eine einzelne Welt ist hier also keine Näherung, sondern exakt.
fn net_search_with_tree_from_forest(state: &GameState, sims: u32, forest: &[Vec<Node>]) -> (Option<Action>, Value) {
    let stats = aggregate_root_child_stats(forest); // (Action, Σ Besuche, Q)
    let policy = average_completed_q_policy(forest); // (Action, gemittelte completed-Q-Wahrscheinlichkeit)
    let chosen: Option<Action> = policy
        .iter()
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(a, _)| a.clone());

    let total_visits: u32 = stats.iter().map(|(_, v, _)| *v).sum();
    let nodes0: &[Node] = &forest[0];
    let prior_sum: f64 = nodes0[0].children.iter().map(|&c| nodes0[c].prior as f64).sum::<f64>()
        + nodes0[0].untried.iter().map(|(_, p)| *p as f64).sum::<f64>();
    let prior_sum = prior_sum.max(1e-8);
    let prior_of = |a: &Action| -> f32 {
        nodes0[0]
            .children
            .iter()
            .find(|&&c| nodes0[c].action.as_ref() == Some(a))
            .map(|&c| nodes0[c].prior)
            .or_else(|| nodes0[0].untried.iter().find(|(act, _)| act == a).map(|(_, p)| *p))
            .unwrap_or(0.0)
    };
    // Task #95: `net_leaf_value` repräsentativ aus der ERSTEN Welt (siehe
    // Modul-Kommentar oben zu `prior_of`) -- `None`, wenn die Aktion in Welt 0
    // nie zu einem Kind wurde (kleineres Pro-Welt-Sims-Budget, siehe
    // `aggregate_root_child_stats`-Kommentar).
    let leaf_value_of = |a: &Action| -> Option<f64> {
        nodes0[0]
            .children
            .iter()
            .find(|&&c| nodes0[c].action.as_ref() == Some(a))
            .map(|&c| nodes0[c].leaf_value[nodes0[c].player_who_acted])
    };
    // PREREG_points_head_plates.md (Stufe 2): wie `leaf_value_of` -- rohe
    // Netz-Kopf-Ausgaben repräsentativ aus Welt 0, nur zur Schema-Parität mit
    // `net_search_with_tree_from_nodes` ergänzt (siehe `best_rotation_of`-
    // Kommentar, derselbe praktisch-unerreicht-Vorbehalt).
    let raw_value_of = |a: &Action| -> Option<f32> {
        nodes0[0]
            .children
            .iter()
            .find(|&&c| nodes0[c].action.as_ref() == Some(a))
            .and_then(|&c| nodes0[c].raw_value)
    };
    let points_forecast_of = |a: &Action| -> Option<f32> {
        nodes0[0]
            .children
            .iter()
            .find(|&&c| nodes0[c].action.as_ref() == Some(a))
            .and_then(|&c| nodes0[c].points_forecast)
    };
    let opp_points_forecast_of = |a: &Action| -> Option<f32> {
        nodes0[0]
            .children
            .iter()
            .find(|&&c| nodes0[c].action.as_ref() == Some(a))
            .and_then(|&c| nodes0[c].opp_points_forecast)
    };
    // Task #97: wie `leaf_value_of` -- repräsentativ aus Welt 0, besuchsstärkste
    // `ChooseDomeRotation`-KIND unter dem Wurzelkandidaten `a` (siehe ausführlicher
    // Kommentar in `net_search_with_tree_from_nodes`). `None`, wenn `a` in Welt 0
    // nie zu einem Kind wurde ODER dieses Kind nie bis zur Rotationsstufe vertieft
    // wurde. Aktuell praktisch unerreicht (NUM_DETERMINIZATIONS == 1 -> dieser
    // Forest-Pfad wird vom Debug-Endpunkt nicht durchlaufen), nur zur Schema-Parität
    // mit `net_search_with_tree_from_nodes` ergänzt (siehe Modul-Kommentar oben).
    let best_rotation_of = |a: &Action| -> Value {
        nodes0[0]
            .children
            .iter()
            .find(|&&c| nodes0[c].action.as_ref() == Some(a))
            .and_then(|&c| {
                nodes0[c]
                    .children
                    .iter()
                    .filter_map(|&gc| match &nodes0[gc].action {
                        Some(Action::ChooseDomeRotation(rot)) => Some((&nodes0[gc], *rot)),
                        _ => None,
                    })
                    .max_by_key(|(gnode, _)| gnode.visits)
                    .map(|(gnode, rot)| {
                        let gq = if gnode.visits > 0 { gnode.value / gnode.visits as f64 } else { 0.0 };
                        json!({ "rotation": rot, "visits": gnode.visits, "q": gq, "win_pct": gq * 100.0 })
                    })
            })
            .unwrap_or(Value::Null)
    };

    let mut ordered = stats.clone();
    ordered.sort_by(|a, b| b.1.cmp(&a.1));

    let mut chosen_id: Option<usize> = None;
    let moves: Vec<Value> = ordered
        .iter()
        .enumerate()
        .map(|(i, (act, visits, q))| {
            let (typ, desc, cat, _mv) = label_search_move(&SearchMove::Draft(act.clone()), Some(state));
            let is_chosen = chosen.as_ref() == Some(act);
            if is_chosen {
                chosen_id = Some(i);
            }
            let prior = prior_of(act);
            json!({
                "action_id": i,
                "type": typ,
                "description": desc,
                "category": cat,
                "net_prob": prior,
                "net_prob_norm": prior as f64 / prior_sum,
                "mcts_visits": *visits,
                "mcts_share": if total_visits > 0 { *visits as f64 / total_visits as f64 } else { 0.0 },
                "mcts_q": *q,
                "mcts_win_pct": *q * 100.0,
                "net_leaf_value": leaf_value_of(act),
                "net_raw_value": raw_value_of(act),
                "net_points_forecast": points_forecast_of(act),
                "net_opp_points_forecast": opp_points_forecast_of(act),
                "max_depth": Value::Null,
                "chosen": is_chosen,
                "best_rotation": best_rotation_of(act),
            })
        })
        .collect();

    let (visits_sum, value_sum): (u32, f64) = stats
        .iter()
        .fold((0u32, 0.0f64), |(vs, vl), (_, v, q)| (vs + v, vl + q * (*v as f64)));
    let root_q = if visits_sum > 0 { value_sum / visits_sum as f64 } else { 0.0 };
    let max_depth = forest.iter().map(|nodes| subtree_depth(nodes, 0)).max().unwrap_or(0);

    let analysis = json!({
        "current_player": nodes0[0].player_who_acted,
        "ai_player": state.current_player,
        "value": Value::Null,
        "win_pct": Value::Null,
        // Task #95: ROOT-Value-Breakdown/Gumbel-Trace nur im Einzelbaum-Pfad
        // unterstützt (siehe `net_search_with_tree`-Kommentar) -- hier immer
        // `Null`, damit das Analyse-Dict-Schema in beiden Pfaden gleich bleibt.
        "value_debug": Value::Null,
        "gumbel_trace": Value::Null,
        "has_net": true,
        "simulations": sims,
        // PREREG_ismcts_determinizations.md: `forest.len()` statt der
        // Konstante/des Getters -- `build_determinized_forest` erzeugt IMMER
        // genau `forest.len()` Welten (siehe `split_sims_across_worlds`,
        // Laenge = `n.max(1)`), das ist hier die tatsaechlich verwendete
        // Welten-Anzahl, ohne einen weiteren (wenn auch gecachten) Env-Read.
        "determinizations": forest.len(),
        "num_actions": nodes0[0].n_actions,
        "num_actions_considered": stats.len(),
        "max_depth": max_depth,
        "ai_action": chosen_id,
        "moves": moves,
        "tree": json!({
            "visits": visits_sum,
            "win_pct": root_q * 100.0,
            "depth": max_depth,
            "n_children": stats.len(),
        }),
    });

    (chosen, analysis)
}

/// Tiefe des Teilbaums unter `nid` (0 = Blatt) – Pendant zu `mcts::subtree_depth`,
/// beide delegieren an `search_common::subtree_depth`.
fn subtree_depth(nodes: &[Node], nid: usize) -> u32 {
    crate::search_common::subtree_depth(nodes, nid)
}

// ── Dirichlet/Gamma-Sampling (ohne rand_distr) ──────────────────────────────────

fn std_normal<R: Rng + ?Sized>(rng: &mut R) -> f64 {
    let u1: f64 = rng.random_range(1e-12..1.0);
    let u2: f64 = rng.random_range(0.0..1.0);
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// Gamma(alpha, 1) per Marsaglia-Tsang (mit Boost für alpha < 1).
fn gamma<R: Rng + ?Sized>(alpha: f64, rng: &mut R) -> f64 {
    if alpha < 1.0 {
        let u: f64 = rng.random_range(1e-12..1.0);
        return gamma(alpha + 1.0, rng) * u.powf(1.0 / alpha);
    }
    let d = alpha - 1.0 / 3.0;
    let c = 1.0 / (9.0 * d).sqrt();
    loop {
        let x = std_normal(rng);
        let v = (1.0 + c * x).powi(3);
        if v <= 0.0 {
            continue;
        }
        let u: f64 = rng.random_range(0.0..1.0);
        if u < 1.0 - 0.0331 * x.powi(4) || u.ln() < 0.5 * x * x + d * (1.0 - v + v.ln()) {
            return d * v;
        }
    }
}

fn dirichlet<R: Rng + ?Sized>(n: usize, alpha: f64, rng: &mut R) -> Vec<f64> {
    let g: Vec<f64> = (0..n).map(|_| gamma(alpha, rng)).collect();
    let s: f64 = g.iter().sum::<f64>().max(1e-12);
    g.iter().map(|&x| x / s).collect()
}

#[cfg(test)]
mod tests;

// ═══════════════════════════════════════════════════════════════════════════
// Klasse W: Zufallsknoten "Platte legen" im Suchbaum
// (PREREG_asymmetric_selfplay.md par.3b)
// ═══════════════════════════════════════════════════════════════════════════
#[cfg(test)]
mod dome_dice_chance_tests;

// ═══════════════════════════════════════════════════════════════════════════
// K6: Zufallsknoten am blinden Ziehen (PREREG_entity_search_generations.md
// par.4, Bauentwurf K6b)
// ═══════════════════════════════════════════════════════════════════════════
#[cfg(test)]
mod stack_chance_tests;
