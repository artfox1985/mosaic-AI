//! Tiling-Varianten: Statistik, Runde-5-Aufzählung, S1- und S2-Zellwahl (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Je Partie und Brett gesammelte Tiling-Zaehler, nur gefuehrt, wenn eine Seite
/// `tiling_value_select` setzt (dann eine Logzeile `[tiling_s0]` je Partie,
/// sonst bleibt das Log bitgleich). Index `[runde - 1]`, Runde 1-5.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct TilingRoundStats {
    /// Punktzuwachs aus Platzierungen (Score-Differenz je `Place`-Schritt,
    /// inklusive Spezialfeld-Bonus, ohne Strafleiste).
    pub points: i32,
    /// Zahl der Chip-Schritte und der dabei eingesetzten Chips.
    pub chip_steps: u32,
    pub chips_spent: u32,
    /// Chips in der Hand beim `EndTiling` dieses Spielers (-1 = nicht erreicht).
    pub chips_held: i32,
    /// S0-Entscheide dieser Runde (nur S0-Seite) und ihre Zaehler.
    pub s0_decisions: u32,
    pub s0_completions_sum: u64,
    pub s0_completions_max: u32,
    pub s0_budget_exhausted: u32,
    pub s0_cap_hit: u32,
    pub s0_deviates: u32,
    pub s0_deviates_outcome: u32,
    pub s0_holds_usable_chips: u32,
}

/// Logzeile `[tiling_s0]` einer Partie (Format: je Brett `p<i>` die Flagge
/// `s0=0|1`, dann je Runde `r<n>:pts,chip_steps,chips_spent,chips_held,
/// dec,comp_sum,comp_max,budget,cap,dev,dev_outcome,hold`).
pub(crate) fn format_tiling_s0_line(flags: [bool; 2], stats: &[[TilingRoundStats; 5]; 2]) -> String {
    let side = |p: usize| -> String {
        let rounds: Vec<String> = (0..5)
            .map(|r| {
                let s = &stats[p][r];
                format!(
                    "r{}:{},{},{},{},{},{},{},{},{},{},{},{}",
                    r + 1,
                    s.points,
                    s.chip_steps,
                    s.chips_spent,
                    s.chips_held,
                    s.s0_decisions,
                    s.s0_completions_sum,
                    s.s0_completions_max,
                    s.s0_budget_exhausted,
                    s.s0_cap_hit,
                    s.s0_deviates,
                    s.s0_deviates_outcome,
                    s.s0_holds_usable_chips
                )
            })
            .collect();
        format!("p{p} s0={} {}", u8::from(flags[p]), rounds.join(" "))
    };
    format!("[tiling_s0] {} | {}", side(0), side(1))
}

/// Zaehler EINES SR5-Entscheids (ein Tiling-Schritt der SR5-Seite in Runde 5).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Round5EnumerationDecision {
    /// Zahl der verschiedenen Abschluesse der Aufzaehlung; `0` = leere Menge,
    /// es hat der Bestand entschieden (kein SR5-Entscheid).
    pub completions: u32,
    pub budget_exhausted: bool,
    pub cap_hit: bool,
    /// Der Bestand (`resolve_tiling_step_with_variant` mit denselben
    /// Seiten-Knoepfen) haette einen anderen ersten Schritt gespielt.
    pub deviates: bool,
    /// Zahl der Budget-Stufen ueber dem Grundbudget, die dieser Entscheid
    /// gebraucht hat (0 = Grundbudget reichte; siehe
    /// [`enumerate_round5_adaptive`]). `budget_exhausted` und `cap_hit` gelten
    /// fuer die LETZTE Stufe: gesetzt heisst, auch der Notdeckel hat nicht
    /// gereicht und die Wahl ist nicht exakt.
    pub escalations: u8,
}

/// Faktor je Budget-Stufe der adaptiven SR5-Aufzaehlung (Knotenbudget und
/// Abschluss-Deckel werden je Stufe mit ihm multipliziert).
pub(crate) const ROUND5_ESCALATION_FACTOR: u32 = 10;
/// Hoechstzahl der Stufen ueber dem Grundbudget (Notdeckel: 100-faches
/// Grundbudget, 2.000.000 Knoten und 51.200 Abschluesse). Ein ZAEHLER, keine
/// Wanduhr: die Wahl haengt nicht an der Maschinenlast.
pub(crate) const ROUND5_MAX_ESCALATIONS: u8 = 2;

/// Adaptive Aufzaehlung (`PREREG_entity_net_tiling.md` par.4i-c, Nachtrag
/// 2026-12-16, Nutzer: *"dort wo er mehr brauchen würde dort mehr
/// reinstecken"*): erst mit dem Grundbudget; nur wenn Knotenbudget oder
/// Abschluss-Deckel reissen, neu mit dem `factor`-fachen Budget, hoechstens
/// `max_escalations` Mal. Liefert die Aufzaehlung der letzten Stufe und die
/// Zahl der gebrauchten Stufen. Die Neuaufzaehlung beginnt von vorn (die
/// DFS-Reihenfolge ist deterministisch, die groessere Menge enthaelt die
/// kleinere).
pub(crate) fn enumerate_completions_escalating(
    state: &GameState,
    pi: usize,
    base_nodes: u32,
    base_cap: usize,
    factor: u32,
    max_escalations: u8,
) -> (crate::tiling_enumeration::CompletionEnumeration, u8) {
    let (mut nodes, mut cap) = (base_nodes, base_cap);
    let mut e = crate::tiling_enumeration::enumerate_tiling_completions_with_budget(state, pi, nodes, cap);
    let mut stages = 0u8;
    while (e.budget_exhausted || e.cap_hit) && stages < max_escalations {
        nodes = nodes.saturating_mul(factor);
        cap = cap.saturating_mul(factor as usize);
        e = crate::tiling_enumeration::enumerate_tiling_completions_with_budget(state, pi, nodes, cap);
        stages += 1;
    }
    (e, stages)
}

/// SR5-Aufzaehlung mit den Konstanten der Linie (Grundbudget wie S0,
/// [`ROUND5_ESCALATION_FACTOR`], [`ROUND5_MAX_ESCALATIONS`]).
pub(crate) fn enumerate_round5_adaptive(
    state: &GameState,
    pi: usize,
) -> (crate::tiling_enumeration::CompletionEnumeration, u8) {
    enumerate_completions_escalating(
        state,
        pi,
        crate::tiling_enumeration::VALUE_SELECT_NODE_BUDGET,
        crate::tiling_enumeration::VALUE_SELECT_MAX_COMPLETIONS,
        ROUND5_ESCALATION_FACTOR,
        ROUND5_MAX_ESCALATIONS,
    )
}

/// SR5-Entscheid fuer den Tiling-Schritt von `pi` in Runde 5
/// (`PREREG_entity_net_tiling.md` par.4i-c): alle Abschluesse aufzaehlen
/// (adaptiv per [`enumerate_round5_adaptive`]), den mit dem hoechsten
/// eigenen ENDSTAND waehlen (`select_completion_by_final_score`, Gleichstand:
/// der zuerst gefundene), dessen ERSTEN Schritt spielen. KEIN Netz fuer die
/// Wahl; `net` und die Seiten-Knoepfe gehen nur in die Mitrechnung des
/// Bestands (`deviates`). Die Neuplanung je Schritt ist konsistent wie bei S0
/// (siehe [`resolve_tiling_step_value_select`]): der gewaehlte Abschluss bleibt
/// vom Folgezustand aus erreichbar und behaelt seinen Endstand.
///
/// Bei leerer Menge (nur unter Budgetbruch denkbar) spielt der Bestand und
/// `completions` bleibt `0`.
pub(crate) fn resolve_tiling_step_round5_enumeration(
    state: &GameState,
    pi: usize,
    net: Option<&Net>,
    envelope: &crate::envelope::EnvelopeTilingParams,
    variant: crate::mcts::HeuristicVariant,
    net_tiling_tiebreak: u32,
) -> (TilingStep, Round5EnumerationDecision) {
    let (enumeration, escalations) = enumerate_round5_adaptive(state, pi);
    let bestand = resolve_tiling_step_with_variant(state, pi, net, envelope, variant, net_tiling_tiebreak);
    let Some((best, _score)) =
        crate::tiling_enumeration::select_completion_by_final_score(&enumeration.completions, pi)
    else {
        return (
            bestand,
            Round5EnumerationDecision {
                budget_exhausted: enumeration.budget_exhausted,
                cap_hit: enumeration.cap_hit,
                escalations,
                ..Default::default()
            },
        );
    };
    let step = enumeration.completions[best].first_step.clone();
    let diag = Round5EnumerationDecision {
        completions: enumeration.completions.len() as u32,
        budget_exhausted: enumeration.budget_exhausted,
        cap_hit: enumeration.cap_hit,
        deviates: step != bestand,
        escalations,
    };
    (step, diag)
}

/// Je Partie und Brett gesammelte SR5-Zaehler (Runde 5), nur gefuehrt, wenn eine
/// Seite `round5_tiling_enumeration` setzt (Logzeile `[tiling_r5]`, sonst bleibt
/// das Log bitgleich).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Round5EnumerationStats {
    pub decisions: u32,
    pub completions_sum: u64,
    pub budget_exhausted: u32,
    pub cap_hit: u32,
    pub deviates: u32,
    /// Entscheide, die mindestens eine Budget-Stufe ueber dem Grundbudget brauchten.
    pub escalated: u32,
    /// Summe der gebrauchten Budget-Stufen.
    pub escalations_sum: u32,
}

/// Logzeile `[tiling_r5]` einer Partie (Arena-Pfad, nur wenn eine Seite SR5 hat):
/// je Brett `p<i>` die Flagge `r5=0|1`, dann `dec,comp_sum,budget,cap,dev,esc,esc_sum`
/// ueber alle Tiling-Schritte der Runde 5 dieser Seite (Entscheide, Summe der
/// Abschluesse, gerissene Knotenbudgets und Abschluss-Deckel der LETZTEN Stufe,
/// Schritte anders als der Bestand, Entscheide mit Budget-Stufe, Summe der Stufen). Getrennt von `[tiling_s0]`, damit dessen Format bleibt.
pub(crate) fn format_tiling_r5_line(flags: [bool; 2], stats: &[Round5EnumerationStats; 2]) -> String {
    let side = |p: usize| -> String {
        let s = &stats[p];
        format!(
            "p{p} r5={} {},{},{},{},{},{},{}",
            u8::from(flags[p]),
            s.decisions,
            s.completions_sum,
            s.budget_exhausted,
            s.cap_hit,
            s.deviates,
            s.escalated,
            s.escalations_sum
        )
    };
    format!("[tiling_r5] {} | {}", side(0), side(1))
}

/// Ergebnis einer S1-Zellwahl (`PREREG_entity_net_tiling.md` par.4i-b) an
/// einem Platzierungsschritt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct S1CellDecision {
    /// Das Netz hat eine andere Zelle gewaehlt als der vorgelagerte Waehler
    /// (S0 bzw. Bestand).
    pub changed: bool,
}

/// Netz fuer die S1-Zellwahl dieser Seite, oder `None` (Bestand): nur mit
/// gesetztem `tiling_policy`, in Runde 1-4 und bei einem Netz, das das Tor
/// [`crate::net_mcts::net_supports_tiling_policy`] passiert (Policy-Breite
/// >= 451). Ein schmaleres Netz spielt trotz gesetztem Feld bitgleich weiter.
pub(super) fn s1_tiling_net<'a>(net: Option<&'a Net>, tiling_policy: bool, state: &GameState) -> Option<&'a Net> {
    net.filter(|n| {
        tiling_policy
            && (1..=4).contains(&state.round_number)
            && crate::net_mcts::net_supports_tiling_policy(n)
    })
}

/// Index der legalen Platzierung mit dem hoechsten Policy-Logit ihrer Zell-ID
/// ([`crate::features::tiling_cell_action_id`]), oder `None`, wenn keine
/// Platzierung ein (endliches, nicht-NaN) Logit hat. Bei Gleichstand gewinnt
/// die ERSTE in der Reihenfolge von `legal` (deterministisch). Gewaehlt wird
/// ausschliesslich aus `legal`: eine illegale Zelle mit hoeherem Logit kann
/// nicht gewinnen, weil nur die IDs der legalen Platzierungen gelesen werden.
pub(crate) fn argmax_tiling_cell(legal: &[crate::round_end::TilingAction], logits: &[f32]) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (i, a) in legal.iter().enumerate() {
        let id = crate::features::tiling_cell_action_id(a.slot_row, a.slot_col, a.space_index);
        let x = match logits.get(id) {
            Some(&x) if !x.is_nan() => x,
            _ => continue,
        };
        let better = match best {
            None => true,
            Some((_, b)) => x > b,
        };
        if better {
            best = Some((i, x));
        }
    }
    best.map(|(i, _)| i)
}

/// S1-Zellwahl: ersetzt die Zelle eines bereits bestimmten
/// Platzierungsschritts durch das argmax der Netz-Policy ueber die legalen
/// Platzierungen dieses Schritts (ein Forward-Pass auf dem aktuellen Zustand,
/// Perspektive `current_player`). Die legalen Platzierungen liegen alle in
/// derselben Musterreihe (`round_end::validate_tiling_action`: obere
/// platzierbare Reihe zuerst), es geht also nur um Slot und Space.
///
/// Rueckfall auf `chosen` (Bestand) bei: `pi` ist nicht am Zug (Perspektive
/// des Netzeingangs waere falsch), Netzfehler, kein lesbares Logit. Bei genau
/// einer legalen Platzierung entfaellt der Forward-Pass.
/// Rueckgabe: (Zelle, anders als `chosen`).
pub(crate) fn s1_choose_tiling_cell(
    state: &GameState,
    pi: usize,
    net: &Net,
    chosen: crate::round_end::TilingAction,
) -> (crate::round_end::TilingAction, bool) {
    if state.current_player != pi {
        return (chosen, false);
    }
    let legal = generate_tiling_actions(state, pi);
    if legal.len() <= 1 {
        return (chosen, false);
    }
    let feats = crate::features::features_for_net(net, state);
    let logits = match net.eval(&feats) {
        Ok((logits, _, _, _)) => logits,
        Err(_) => return (chosen, false),
    };
    match argmax_tiling_cell(&legal, &logits) {
        Some(i) => (legal[i], legal[i] != chosen),
        None => (chosen, false),
    }
}

/// Wendet S1 auf einen Tiling-Schritt an: nur `Place` wird angefasst, Chip-
/// und Endschritte gehen unveraendert durch (Rueckgabe `None` = S1 hat nicht
/// entschieden).
pub(super) fn apply_s1_to_step(
    state: &GameState,
    pi: usize,
    net: &Net,
    step: TilingStep,
) -> (TilingStep, Option<S1CellDecision>) {
    match step {
        TilingStep::Place(ta) => {
            let (cell, changed) = s1_choose_tiling_cell(state, pi, net, ta);
            (TilingStep::Place(cell), Some(S1CellDecision { changed }))
        }
        other => (other, None),
    }
}

/// Logzeile `[tiling_s1]` einer Partie (Arena-Pfad, nur wenn eine Seite die
/// S1-Zellwahl wirklich hat): je Brett `p<i>` die Flagge `s1=0|1`, dann je
/// Runde 1-4 `r<n>:dec,changed` (S1-Entscheide an Platzierungsschritten und
/// davon die mit anderer Zelle als S0/Bestand). Getrennt von `[tiling_s0]`,
/// damit dessen Format (Leser `tools/probes/tiling_s0_from_arena.py`) bleibt.
pub(crate) fn format_tiling_s1_line(flags: [bool; 2], stats: &[[[u32; 2]; 4]; 2]) -> String {
    let side = |p: usize| -> String {
        let rounds: Vec<String> =
            (0..4).map(|r| format!("r{}:{},{}", r + 1, stats[p][r][0], stats[p][r][1])).collect();
        format!("p{p} s1={} {}", u8::from(flags[p]), rounds.join(" "))
    };
    format!("[tiling_s1] {} | {}", side(0), side(1))
}

/// Seed-Strom der S2-Minisuche im Tiling (`PREREG_entity_net_tiling.md` par.4i,
/// Muster `PREREG_search_rng_split.md`): `derive_search_seed(game_seed ^
/// DISTINGUISHER, steps)`. EIGENER Strom, damit das Gumbel-Rauschen der
/// Minisuche weder den Spiel-RNG (Kuppelziehungen) noch einen anderen
/// Suchstrom verschiebt; eine gepaarte Arena S2 gegen S1 bleibt damit bis zur
/// ersten abweichenden Zelle gepaart. Verschiedenheit von den anderen
/// Distinguishern prueft `s2_tiling_tests::tiling_search_distinguisher_is_unique`.
pub(super) const TILING_SEARCH_SEED_DISTINGUISHER: u64 = 0x711E_5EA2_C4E1_C0DE;

/// Seed der S2-Minisuche fuer den Tiling-Schritt mit Schleifenzaehler `steps`.
pub(crate) fn tiling_search_seed(game_seed: u64, steps: u32) -> u64 {
    crate::net_mcts::derive_search_seed(game_seed ^ TILING_SEARCH_SEED_DISTINGUISHER, u64::from(steps))
}

/// Ergebnis einer S2-Zellwahl (`PREREG_entity_net_tiling.md` par.4i, Arm g2-b23)
/// an einem Platzierungsschritt.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct S2CellDecision {
    /// Die Minisuche hat eine andere Zelle gewaehlt als der vorgelagerte
    /// Waehler (S0 bzw. Bestand).
    pub changed: bool,
    /// Sims-Stufe dieser Seite (`tiling_search_sims`).
    pub sims: u32,
    /// Netz-Vorwaertspaesse der Suche.
    pub evals: u32,
    /// completed-Q-Ziel ueber ALLE legalen Platzierungen dieses Schritts, die
    /// GESPIELTE zuerst, dann die uebrigen in der Reihenfolge von
    /// `generate_tiling_actions`. Summe 1.
    pub policy: Vec<(crate::round_end::TilingAction, f64)>,
}

/// Netz fuer die S2-Minisuche dieser Seite, oder `None`: nur mit
/// `tiling_search_sims > 0`, in Runde 1-4 und bei einem Netz, das das S1-Tor
/// [`crate::net_mcts::net_supports_tiling_policy`] passiert. Ist es `Some`, hat
/// S2 Vorrang vor S1 (`tiling_policy` wird dann nicht gelesen).
pub(super) fn s2_tiling_net<'a>(net: Option<&'a Net>, tiling_search_sims: u32, state: &GameState) -> Option<&'a Net> {
    net.filter(|n| {
        tiling_search_sims > 0
            && (1..=4).contains(&state.round_number)
            && crate::net_mcts::net_supports_tiling_policy(n)
    })
}

/// Wendet S2 auf einen Tiling-Schritt an: nur `Place` wird angefasst, die Zelle
/// kommt aus der Minisuche (`tiling_search::run_tiling_search`, Gumbel-Rauschen
/// aus einem eigenen RNG mit `seed`). Chip- und Endschritte gehen unveraendert
/// durch. Rueckfall auf den vorgelagerten Schritt OHNE S2-Entscheid (`None`),
/// wenn die Suche nichts liefert (`pi` nicht am Zug, Netzfehler).
pub(super) fn apply_s2_to_step(
    state: &GameState,
    pi: usize,
    net: &Net,
    sims: u32,
    seed: u64,
    step: TilingStep,
) -> (TilingStep, Option<S2CellDecision>) {
    let TilingStep::Place(upstream) = step else {
        return (step, None);
    };
    let mut rng = StdRng::seed_from_u64(seed);
    let Some(r) = crate::tiling_search::run_tiling_search(net, state, pi, sims, &mut rng) else {
        return (TilingStep::Place(upstream), None);
    };
    let cell = r.legal[r.chosen];
    let mut policy = Vec::with_capacity(r.legal.len());
    policy.push((cell, r.policy[r.chosen]));
    for (i, (&a, &p)) in r.legal.iter().zip(&r.policy).enumerate() {
        if i != r.chosen {
            policy.push((a, p));
        }
    }
    (TilingStep::Place(cell), Some(S2CellDecision { changed: cell != upstream, sims, evals: r.evals, policy }))
}

/// Env-Dict einer Platzierung (dieselben Schluessel wie `tiling_env_actions`
/// und `chosen_env` in [`tiling_step_with_variant`]).
pub(super) fn tiling_place_env(pi: usize, ta: &crate::round_end::TilingAction) -> Value {
    json!({
        "type": "tiling",
        "player": pi,
        "pattern_row": ta.pattern_row,
        "slot_row": ta.slot_row,
        "slot_col": ta.slot_col,
        "space_index": ta.space_index,
    })
}

/// Logzeile `[tiling_s2]` einer Partie (Arena-Pfad, nur wenn eine Seite S2
/// wirklich hat): je Brett `p<i>` die Sims-Stufe `s2=<sims>` (0 = aus), dann je
/// Runde 1-4 `r<n>:dec,changed,evals` (S2-Entscheide, davon andere Zelle als
/// S0/Bestand, Summe der Netz-Vorwaertspaesse). Getrennt von `[tiling_s0]` und
/// `[tiling_s1]`, damit deren Formate bleiben.
pub(crate) fn format_tiling_s2_line(sims: [u32; 2], stats: &[[[u32; 3]; 4]; 2]) -> String {
    let side = |p: usize| -> String {
        let rounds: Vec<String> = (0..4)
            .map(|r| format!("r{}:{},{},{}", r + 1, stats[p][r][0], stats[p][r][1], stats[p][r][2]))
            .collect();
        format!("p{p} s2={} {}", sims[p], rounds.join(" "))
    };
    format!("[tiling_s2] {} | {}", side(0), side(1))
}
