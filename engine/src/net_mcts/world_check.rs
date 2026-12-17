//! Welten-Gegenprobe der Wurzelwahl (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

// ── Ast W (`PREREG_entity_search_knobs.md` par.4b): mehrere Welten nur bei knappen Zuegen ──

/// `world_check` 0: aus (Bestand).
pub const WORLD_CHECK_OFF: u8 = 0;
/// `world_check` 1: aktiv, Ausloesung unter der Schwelle `world_check_delta_q`.
pub const WORLD_CHECK_ON: u8 = 1;
/// `world_check` 2: Schattenlauf W0, Zusatzwelten bei jeder Suche, gespielt wird die Basiswelt.
pub const WORLD_CHECK_SHADOW: u8 = 2;
/// Zahl der Zusatzwelten k (registriert par.4b, Bauentwurf 2026-12-01).
pub const WORLD_CHECK_WORLDS_DEFAULT: u32 = 2;
/// Sims je Zusatzwelt als Bruchteil der Basissuche ("rund main/2", par.4b).
pub const WORLD_CHECK_SIMS_FRAC_DEFAULT: f64 = 0.5;

/// Ein geprueftes Wurzel-Paar (Beleg fuer die W0-Auswertung).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldCheckEntry {
    pub round: u8,
    pub kind: NodeKind,
    /// |Q(F1) - Q(F2)| der Basiswelt, Sicht des Ziehenden.
    pub delta_q: f64,
    /// Zusatzwelten gerechnet (Schatten: immer; aktiv: Delta q unter der Schwelle).
    pub fired: bool,
    /// Das Q-Mittel ueber die Welten zieht F2 vor (im Schatten: haette gekippt).
    pub flipped: bool,
    /// Gelaufene Simulationen aller Zusatzwelten dieser Suche.
    pub extra_sims: u64,
}

/// Beleg einer Partie je Spieler: `mode` = gesetztes `world_check` (0 = Seite ohne Feld).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WorldCheckDiag {
    pub mode: u8,
    pub entries: Vec<WorldCheckEntry>,
}

thread_local! {
    // Thread-lokal wie die uebrigen Partie-Zaehler (`NODE_SIMS_DIAG`); die Unschaerfe durch
    // rayon-Arbeitsklau (Stammdatei par.10.25, Messfehler im K6-Zaehler) gilt auch hier:
    // die W0-Kette laeuft deshalb mit `--board-calls sequential`.
    static WORLD_CHECK_DIAG: std::cell::RefCell<[WorldCheckDiag; 2]> =
        std::cell::RefCell::new([WorldCheckDiag::default(), WorldCheckDiag::default()]);
}

fn note_world_check(player: usize, mode: u8, entry: Option<WorldCheckEntry>) {
    if player >= 2 {
        return;
    }
    WORLD_CHECK_DIAG.with(|c| {
        let mut d = c.borrow_mut();
        d[player].mode = mode;
        if let Some(e) = entry {
            d[player].entries.push(e);
        }
    });
}

/// Liest den Ast-W-Beleg aus und setzt ihn zurueck (Muster [`take_node_sims_diag`]).
pub fn take_world_check_diag() -> [WorldCheckDiag; 2] {
    WORLD_CHECK_DIAG.with(|c| std::mem::take(&mut *c.borrow_mut()))
}

/// Logzeile `[world_check]` einer Partie, `None`, wenn keine Seite `world_check` setzt (Log
/// dann bitgleich). Je Spieler `mode=<0|1|2>`, Zaehler `n` (gepruefte Suchen), `fired`,
/// `flipped`, `xsims`, danach je Suche `r<runde>.<knotenart>:<delta_q>:<fired>:<flipped>`.
pub fn format_world_check_line(diag: &[WorldCheckDiag; 2]) -> Option<String> {
    if diag.iter().all(|d| d.mode == WORLD_CHECK_OFF) {
        return None;
    }
    let side = |d: &WorldCheckDiag| {
        let fired = d.entries.iter().filter(|e| e.fired).count();
        let flipped = d.entries.iter().filter(|e| e.flipped).count();
        let xsims: u64 = d.entries.iter().map(|e| e.extra_sims).sum();
        let mut parts = vec![format!("mode={} n={} fired={fired} flipped={flipped} xsims={xsims}", d.mode, d.entries.len())];
        for e in &d.entries {
            parts.push(format!(
                "r{}.{}:{:.5}:{}:{}",
                e.round,
                e.kind.name(),
                e.delta_q,
                u8::from(e.fired),
                u8::from(e.flipped)
            ));
        }
        parts.join(" ")
    };
    Some(format!("[world_check] p0 {} | p1 {}", side(&diag[0]), side(&diag[1])))
}

/// Q eines Wurzelkinds aus Sicht des an der Wurzel Ziehenden (wie [`RootReportChild::q`]).
fn world_check_q(n: &Node) -> f64 {
    if n.visits > 0 {
        n.value / n.visits as f64
    } else {
        0.0
    }
}

/// Finalist 2 der Basiswelt: unter den besuchten Wurzelkindern ausser `best` das mit den
/// meisten Besuchen, Gleichstand nach `ln(prior) + sigma(Q)` wie [`gumbel_final_root_action`].
fn world_check_runner_up(nodes: &[Node], best: usize) -> Option<usize> {
    let children = &nodes[0].children;
    let max_n = children.iter().map(|&c| nodes[c].visits).max().unwrap_or(0);
    let score = |cid: usize| -> f64 {
        let prior = (nodes[cid].prior as f64).max(1e-9);
        prior.ln() + gumbel_sigma(world_check_q(&nodes[cid]), max_n)
    };
    children.iter().copied().filter(|&c| c != best && nodes[c].visits > 0).max_by(|&a, &b| {
        nodes[a]
            .visits
            .cmp(&nodes[b].visits)
            .then(score(a).partial_cmp(&score(b)).unwrap_or(std::cmp::Ordering::Equal))
    })
}

/// Ast W: prueft die Wahl `best` der Basiswelt `nodes` (Gumbel-Baum von `state` mit `sims`)
/// und gibt das gespielte Wurzelkind zurueck. `world_check` 0 oder kein zweiter besuchter
/// Finalist: `best` ohne jeden Zugriff (kein RNG, kein Beleg). Sonst Delta q =
/// |Q(F1) - Q(F2)|; ausgeloest (Schatten immer, aktiv unter der Schwelle) sucht jede der k
/// Zusatzwelten mit frischer Wurzel-Determinisierung aus `rng` und auf die zwei Finalisten
/// beschraenkter Wurzel, Sims = round(sims * `world_check_sims_frac`), mindestens 2.
/// Entscheid: hoeheres Mittel der Q ueber Basiswelt und Zusatzwelten (gleich gewichtet; eine
/// Welt, in der ein Finalist unbesucht bleibt, zaehlt fuer ihn nicht); bei Gleichstand F1.
/// Im Schatten wird immer `best` gespielt. Aufgerufen wird nur ueber [`world_check_active`]
/// (vor der Mondstapel-Nachsuche) und [`world_check_shadow`] (danach).
#[allow(clippy::too_many_arguments)]
pub(super) fn world_check_select<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    nodes: &[Node],
    best: usize,
    sims: u32,
    rng: &mut R,
    search_config: &SearchConfig,
) -> usize {
    let mode = search_config.world_check;
    if mode == WORLD_CHECK_OFF || !USE_GUMBEL_SEARCH {
        return best;
    }
    let player = state.current_player;
    note_world_check(player, mode, None);
    let Some(second) = world_check_runner_up(nodes, best) else { return best };
    let (Some(a1), Some(a2)) = (nodes[best].action.clone(), nodes[second].action.clone()) else { return best };
    let q1 = world_check_q(&nodes[best]);
    let q2 = world_check_q(&nodes[second]);
    let delta_q = (q1 - q2).abs();
    let kind = node_kind_of(&drafting_actions(state));
    let round = state.round_number.min(255) as u8;
    let kind_on = search_config.world_check_node_kinds.is_none_or(|on| on[kind.index()]);
    let fired = mode == WORLD_CHECK_SHADOW
        || (kind_on && search_config.world_check_delta_q.is_some_and(|thr| delta_q < thr));
    if !fired {
        note_world_check(player, mode, Some(WorldCheckEntry { round, kind, delta_q, fired, flipped: false, extra_sims: 0 }));
        return best;
    }
    let finalists = [a1, a2];
    let extra = ((f64::from(sims) * search_config.world_check_sims_frac).round() as u32).max(2);
    let mut sum = [q1, q2];
    let mut count = [1u32, 1u32];
    let before = search_simulations_executed();
    for _ in 0..search_config.world_check_worlds {
        let tree = build_gumbel_tree_inner_for(
            net, None, state, extra, false, rng, None, BATCH_ROOT_EXPANSION, search_config, None, None, None,
            Some(&finalists),
        );
        for (i, a) in finalists.iter().enumerate() {
            if let Some(&c) = tree[0].children.iter().find(|&&c| tree[c].action.as_ref() == Some(a)) {
                if tree[c].visits > 0 {
                    sum[i] += world_check_q(&tree[c]);
                    count[i] += 1;
                }
            }
        }
    }
    let extra_sims = search_simulations_executed() - before;
    let flipped = sum[1] / f64::from(count[1]) > sum[0] / f64::from(count[0]);
    note_world_check(player, mode, Some(WorldCheckEntry { round, kind, delta_q, fired, flipped, extra_sims }));
    if mode == WORLD_CHECK_ON && flipped {
        second
    } else {
        best
    }
}

/// Ast W, Modus 1: der Entscheid zwischen den Finalisten; jeder andere Modus `best` ohne Zugriff.
#[allow(clippy::too_many_arguments)]
pub(super) fn world_check_active<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    nodes: &[Node],
    best: usize,
    sims: u32,
    rng: &mut R,
    search_config: &SearchConfig,
) -> usize {
    if search_config.world_check != WORLD_CHECK_ON {
        return best;
    }
    world_check_select(net, state, nodes, best, sims, rng, search_config)
}

/// Ast W, Modus 2 (Schattenlauf W0): rechnet die Zusatzwelten NACH dem fertigen Zug (nach der
/// Mondstapel-Nachsuche), nur fuer den Beleg. Weil der Such-RNG je Entscheid aus Partie-Seed
/// und Schrittzaehler neu entsteht (`GameLoopConfig::seed_from_steps`), ist der verbrauchte
/// Strom danach ungenutzt: die Partie ist Zug fuer Zug dieselbe wie ohne Feld. Jeder andere
/// Modus: ohne Zugriff.
#[allow(clippy::too_many_arguments)]
pub(super) fn world_check_shadow<R: Rng + ?Sized>(
    net: &Net,
    state: &GameState,
    nodes: &[Node],
    best: usize,
    sims: u32,
    rng: &mut R,
    search_config: &SearchConfig,
) {
    if search_config.world_check == WORLD_CHECK_SHADOW {
        let _ = world_check_select(net, state, nodes, best, sims, rng, search_config);
    }
}
