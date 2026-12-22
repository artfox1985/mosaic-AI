//! Tiling-Blatt-Enumeration und Rundenuebergangs-Blatt (aus net_mcts.rs ausgelagert, reine Verschiebung).

use super::*;

// ── Variante B am Suchblatt: Kontext, Zaehler, Blattwert ─────────────────────

/// Setzt den Pro-Suche-Kontext der Variante B (par.4.2): Betrachter =
/// Wurzelspieler, Salz = GENAU EINE Zahl aus dem Suchstrom.
///
/// Bei ausgeschaltetem Knopf gibt sie `*cfg` unveraendert zurueck und zieht
/// KEINE Zufallszahl -- das ist die halbe Bitidentitaets-Zusage (die andere
/// Haelfte ist der unbetretene Zweig in [`make_node`]). Bei eingeschaltetem
/// Knopf verschiebt sich der Hauptstrom um genau EINEN Zug, dieselbe Bauform
/// wie bei [`moon_order_post_search`].
///
/// Warum das Salz NICHT je Blatt gezogen wird: sonst haengt die Fuellung daran,
/// wie viele Blaetter die Suche vorher besucht hat -- Pfadabhaengigkeit, und in
/// einem gepaarten A/B ziehen die Arme verschiedene Stichproben (par.4.2, die
/// Tabelle "Mit stellungsgebundenem Seed").
pub(super) fn with_round_transition_leaf_context<R: Rng + ?Sized>(
    cfg: &SearchConfig,
    root_player: usize,
    rng: &mut R,
) -> SearchConfig {
    if cfg.round_transition_leaf != ROUND_TRANSITION_LEAF_ON {
        return *cfg;
    }
    let salt: u64 = rng.random();
    SearchConfig {
        round_transition_leaf_ctx: Some(RoundTransitionLeafCtx { viewer: root_player, salt }),
        ..*cfg
    }
}

// ── ST: die Drafting-Suche legt das EIGENE Tiling im Blatt (par.4i-d) ────────
//
// Heute ist jeder Knoten, an dem das Drafting endet, Blatt mit EINEM Netzwert
// auf dem Zustand VOR dem Tiling. Mit `tiling_leaf_enumeration` bekommt er
// stattdessen das Maximum der Baumbewertung ueber alle Abschluesse des eigenen
// Tilings des Wurzelspielers (S0-Regel, `self_play::resolve_tiling_step_value_select`:
// alle Abschluesse, das Netz waehlt den besten).
//
// WESSEN Tiling: das des Wurzelspielers (`TilingLeafCtx::owner`), unabhaengig
// davon, wer am Knoten gerade `current_player` ist. Begruendung: die beiden
// Bretter sind getrennt (`round_end::execute_full_tiling` aendert nur
// `players[pi]` und das Log; `enumerate_tiling_completions` liest
// `current_player` nicht), die Reihenfolge der Tilings aendert das Ergebnis
// also nicht. Bewertet wird jeder Abschluss mit `current_player = owner`: das
// ist die Form, die S0 im Spiel dem Netz zeigt (Besitzer hat gelegt, vor
// `EndTiling`, Gegner noch ungelegt). Das Tiling des Gegners wird nicht
// aufgefaechert (par.4i-d).
//
// Perspektive: `leaf_value` ist je ABSOLUTEM Spieler; gewaehlt wird der
// Abschluss mit dem hoechsten `leaf_value[owner]`, uebernommen wird dessen
// ganzes Wertepaar (Gegnerwert aus demselben Abschluss, damit der Knoten in
// sich stimmig bleibt).
//
// Bewertung je Abschluss ueber `node_from_net_outputs` auf dem Endzustand, also
// durch DIESELBE Blattkette wie jeder andere Blatt (Mischung, Skala,
// Zustands-Korrekturen), nicht durch den Rohwert von
// `self_play::value_select_win_prob`. Grund: ein Rohwert neben Pipeline-Werten
// im selben Baum waere eine Skalen-Mischung. Wie oft das Argmax dadurch von
// S0s Rohwert-Argmax abweicht, zaehlt `argmax_differs`.

/// Zaehler von ST je Wurzelspieler und Runde 1-4, thread-lokal (Muster
/// [`StackChanceDiag`]); reine Zaehlung ohne Rueckwirkung.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TilingLeafRound {
    /// Drafting-Suchen dieser Seite mit Wurzel in dieser Runde.
    pub searches: u64,
    /// Sims dieser Suchen (Gumbel-Pfad: je Besuch eines Wurzelkandidaten).
    pub sims: u64,
    /// Sims, die an einem Tiling-Grenzknoten enden (neuer oder besuchter).
    pub arrivals: u64,
    /// Angelegte Grenzknoten (Runde 1-4, Phase Tiling), je einer = eine Aufzaehlung.
    pub nodes: u64,
    /// Summe der Abschluesse = zusaetzliche Netz-ZEILEN (je Zeile ein Mover-Pass,
    /// bei Zweipass-Suche dazu ein Gegner-Pass).
    pub completions: u64,
    /// Rueckfall auf den Bestandswert: leere Aufzaehlung.
    pub fallback_empty: u64,
    /// Rueckfall: Knotenbudget oder Abschluss-Deckel der Aufzaehlung gerissen.
    pub fallback_budget: u64,
    /// Rueckfall: Netzaufruf fehlgeschlagen.
    pub fallback_eval: u64,
    /// Knoten, deren Argmax der Baumbewertung nicht das Rohwert-Argmax (S0) ist.
    pub argmax_differs: u64,
    /// Mikrosekunden in Aufzaehlung bzw. Abschluss-Bewertung (Wanduhr der Seite).
    pub enum_us: u64,
    pub eval_us: u64,
    /// Nur Runde 5 (H2): Aufzaehlungen, die auch nach der Budget-Eskalation
    /// unvollstaendig blieben (die gefundene Menge wird trotzdem genutzt, wie SR5).
    pub truncated: u64,
    /// Nur Runde 5 (H2): Summe der Eskalationsstufen der Aufzaehlungen.
    pub escalations: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TilingLeafDiag {
    /// Diese Seite hat ST an (Wurzel einer Suche mit gesetztem Kontext gesehen).
    pub configured: bool,
    pub rounds: [TilingLeafRound; 4],
    /// H2: ST gilt auch in Runde 5 (`tiling_leaf_round5`); nur dann steht `r5:`
    /// in der Logzeile, sonst bleibt sie bitgleich zum Bestand.
    pub round5_on: bool,
    /// Zaehler Runde 5 (H2); bei `round5_on` false immer leer.
    pub round5: TilingLeafRound,
}

thread_local! {
    static TILING_LEAF_DIAG: std::cell::Cell<[TilingLeafDiag; 2]> =
        std::cell::Cell::new([TilingLeafDiag::default(); 2]);
}

/// Runde 5 wird hier gezaehlt, die AUFRUFER zaehlen sie nur bei
/// `tiling_leaf_round5` an (sonst bleibt der Zaehlerstand wie im Bestand).
fn note_tiling_leaf(owner: usize, round: u32, f: impl FnOnce(&mut TilingLeafRound)) {
    if owner >= 2 || !(1..=5).contains(&round) {
        return;
    }
    TILING_LEAF_DIAG.with(|c| {
        let mut d = c.get();
        if round == 5 {
            f(&mut d[owner].round5);
        } else {
            f(&mut d[owner].rounds[(round - 1) as usize]);
        }
        c.set(d);
    });
}

/// Zaehlt in Runde 5 nur bei gesetztem H2-Knopf, sonst Bestand.
fn round_counts(cfg: &SearchConfig, round: u32) -> bool {
    round != 5 || cfg.tiling_leaf_round5
}

/// Liest die ST-Zaehler aus und setzt sie zurueck (Muster [`take_stack_chance_diag`]).
pub fn take_tiling_leaf_diag() -> [TilingLeafDiag; 2] {
    TILING_LEAF_DIAG.with(|c| c.replace([TilingLeafDiag::default(); 2]))
}

/// Logzeile `[tiling_st]` einer Partie, `None`, wenn keine Seite ST an hat (das
/// Log bleibt dann bitgleich). Je Seite `p<i> st=0|1`; bei `st=1` dahinter je
/// Runde `r<n>:` mit elf Zahlen in dieser Reihenfolge: Suchen, Sims,
/// Ankuenfte an der Tiling-Grenze, Grenzknoten, Abschluesse (Summe), Rueckfaelle
/// leer, Rueckfaelle Budget, Rueckfaelle Netzfehler, Argmax-Abweichungen zu S0,
/// Aufzaehlung in ms, Abschluss-Bewertung in ms. Mit `tiling_leaf_round5` (H2)
/// folgt `r5:` mit denselben elf Zahlen plus zwei: nicht abgeschlossene
/// Aufzaehlungen, Eskalationsstufen (dort zaehlt "Abschluesse" die bewerteten
/// Zeilen, also einen je Grenzknoten).
pub fn format_tiling_leaf_line(diag: &[TilingLeafDiag; 2]) -> Option<String> {
    if !diag.iter().any(|d| d.configured) {
        return None;
    }
    let side = |p: usize| -> String {
        let d = &diag[p];
        if !d.configured {
            return format!("p{p} st=0");
        }
        let rounds: Vec<String> = d
            .rounds
            .iter()
            .enumerate()
            .map(|(i, r)| {
                format!(
                    "r{}:{},{},{},{},{},{},{},{},{},{},{}",
                    i + 1,
                    r.searches,
                    r.sims,
                    r.arrivals,
                    r.nodes,
                    r.completions,
                    r.fallback_empty,
                    r.fallback_budget,
                    r.fallback_eval,
                    r.argmax_differs,
                    r.enum_us / 1000,
                    r.eval_us / 1000
                )
            })
            .collect();
        let mut line = rounds.join(" ");
        if d.round5_on {
            let r = &d.round5;
            line.push_str(&format!(
                " r5:{},{},{},{},{},{},{},{},{},{},{},{},{}",
                r.searches, r.sims, r.arrivals, r.nodes, r.completions, r.fallback_empty, r.fallback_budget,
                r.fallback_eval, r.argmax_differs, r.enum_us / 1000, r.eval_us / 1000, r.truncated, r.escalations
            ));
        }
        format!("p{p} st=1 {line}")
    };
    Some(format!("[tiling_st] {} | {}", side(0), side(1)))
}

/// Setzt den Pro-Suche-Kontext von ST (Besitzer = Wurzelspieler) und zaehlt die
/// Suche. Bei ausgeschaltetem Knopf eine Identitaet ohne Zaehler und ohne RNG.
pub(super) fn with_tiling_leaf_context(cfg: &SearchConfig, root_player: usize, root_round: u32) -> SearchConfig {
    if !cfg.tiling_leaf_enumeration {
        return *cfg;
    }
    crate::tiling_dup_stats::begin_search();
    TILING_LEAF_DIAG.with(|c| {
        let mut d = c.get();
        if root_player < 2 {
            d[root_player].configured = true;
            if cfg.tiling_leaf_round5 {
                d[root_player].round5_on = true;
            }
        }
        c.set(d);
    });
    if round_counts(cfg, root_round) {
        note_tiling_leaf(root_player, root_round, |r| r.searches += 1);
    }
    SearchConfig { tiling_leaf_ctx: Some(TilingLeafCtx { owner: root_player }), ..*cfg }
}

/// Zaehlt einen Sim der Suche (Grundmenge der Ankunftsquote). Ohne Kontext nichts.
pub(super) fn note_tiling_leaf_sim(cfg: &SearchConfig, root: &GameState) {
    if let Some(ctx) = cfg.tiling_leaf_ctx {
        if round_counts(cfg, root.round_number) {
            note_tiling_leaf(ctx.owner, root.round_number, |r| r.sims += 1);
        }
    }
}

/// Zaehlt einen Sim, der an einem Tiling-Grenzknoten (terminal, Phase Tiling,
/// Runde 1-4) endet. Ohne Kontext nichts.
pub(super) fn note_tiling_leaf_arrival(cfg: &SearchConfig, leaf: &Node) {
    if let Some(ctx) = cfg.tiling_leaf_ctx {
        if leaf.terminal && leaf.state.phase == Phase::Tiling && round_counts(cfg, leaf.state.round_number) {
            note_tiling_leaf(ctx.owner, leaf.state.round_number, |r| r.arrivals += 1);
        }
    }
}

/// ST-Blatt (siehe Abschnittskopf): ersetzt die Werte des eben gebauten
/// Grenzknotens `node` durch die des besten eigenen Abschlusses. Ohne Kontext,
/// ausserhalb Runde 1-4 oder Phase Tiling, bei Variante B oder Hybrid-Paar
/// geschieht NICHTS (Bestand, bitgleich). `need_other_pass`: wie beim Knoten
/// selbst (E1), damit Abschluss und Bestand gleich viele Paesse sehen.
#[allow(clippy::too_many_arguments)]
pub(super) fn apply_tiling_leaf_enumeration<R: Rng + ?Sized>(
    node: &mut Node,
    net_policy: &Net,
    net_value: Option<&Net>,
    need_other_pass: bool,
    rng: &mut R,
    search_config: &SearchConfig,
) {
    let Some(ctx) = search_config.tiling_leaf_ctx else { return };
    if !search_config.tiling_leaf_enumeration || !node.terminal || node.state.phase != Phase::Tiling {
        return;
    }
    let round = node.state.round_number;
    if !((1..=4).contains(&round) || (round == 5 && search_config.tiling_leaf_round5))
        || ctx.owner >= 2
        || ACTIVE_LEAF != LeafEval::Net
        || ROUND_TRANSITION_SAMPLING
        || search_config.round_transition_leaf == ROUND_TRANSITION_LEAF_ON
        || net_value.is_some_and(|v| !std::ptr::eq(v, net_policy))
    {
        return;
    }
    let owner = ctx.owner;
    note_tiling_leaf(owner, round, |r| r.nodes += 1);
    crate::tiling_dup_stats::note_frontier(&node.state, owner);
    if round == 5 {
        apply_tiling_leaf_round5(node, net_policy, need_other_pass, rng, search_config, owner);
        return;
    }

    let t_enum = std::time::Instant::now();
    let mut base = node.state.clone();
    base.current_player = owner;
    let enumeration = crate::tiling_enumeration::enumerate_tiling_completions(&base, owner);
    let enum_us = t_enum.elapsed().as_micros() as u64;
    note_tiling_leaf(owner, round, |r| r.enum_us += enum_us);
    crate::tiling_dup_stats::note_completions(&enumeration.completions, owner, round);
    if enumeration.completions.is_empty() {
        note_tiling_leaf(owner, round, |r| r.fallback_empty += 1);
        return;
    }
    if enumeration.budget_exhausted || enumeration.cap_hit {
        note_tiling_leaf(owner, round, |r| r.fallback_budget += 1);
        return;
    }

    let t_eval = std::time::Instant::now();
    let leaf_cfg = SearchConfig { tiling_leaf_enumeration: false, tiling_leaf_ctx: None, ..*search_config };
    let total = enumeration.completions.len();
    let mut best: Option<Node> = None;
    let mut s0_best: Option<(usize, f32)> = None;
    let mut tree_best_idx = 0usize;
    let mut idx = 0usize;
    let states: Vec<GameState> = enumeration.completions.into_iter().map(|c| c.final_state).collect();
    let failed = eval_states_as_leaves(
        states, net_policy, need_other_pass, node, rng, &leaf_cfg,
        |cand| {
            // S0-Regel (Rohwert, erster Gleichstand) nur zum Zaehlen der Abweichung.
            if let Some(raw) = cand.raw_value {
                if s0_best.is_none_or(|(_, b)| raw > b) {
                    s0_best = Some((idx, raw));
                }
            }
            if best.as_ref().is_none_or(|b| cand.leaf_value[owner] > b.leaf_value[owner]) {
                tree_best_idx = idx;
                best = Some(cand);
            }
            idx += 1;
        },
    );
    let eval_us = t_eval.elapsed().as_micros() as u64;
    note_tiling_leaf(owner, round, |r| r.eval_us += eval_us);
    let Some(best) = best.filter(|_| !failed && idx == total) else {
        note_tiling_leaf(owner, round, |r| r.fallback_eval += 1);
        return;
    };
    note_tiling_leaf(owner, round, |r| {
        r.completions += total as u64;
        r.argmax_differs += u64::from(s0_best.is_some_and(|(i, _)| i != tree_best_idx));
    });
    copy_leaf_values(node, &best);
}

/// Uebernimmt die Blattwerte eines bewerteten Abschlusses in den Grenzknoten.
///
/// `leaf_value`/`own_leaf_value` sind je Spieler indiziert und gehen 1:1 ueber.
/// Die Ego-Felder (`points_forecast`/`opp_points_forecast`, `raw_value`/
/// `other_raw_value`) gelten dagegen fuer `state.current_player` des
/// bewerteten Zustands (`denial.rs`, Perspektiv-Logik). Der Abschluss wird mit
/// dem Eigner am Zug bewertet; zieht am Grenzknoten der Gegner, werden die
/// Paare getauscht (Audit-Befund 2026-12-19, PREREG_entity_net_tiling.md
/// par.4i-h-11). Fehlt der Gegenwert (`other_raw_value` None), bleibt der
/// Rohwert leer statt falsch.
fn copy_leaf_values(node: &mut Node, best: &Node) {
    node.leaf_value = best.leaf_value;
    node.own_leaf_value = best.own_leaf_value;
    node.im_value = best.leaf_value;
    node.win_p_leaf = best.win_p_leaf;
    node.margin_leaf = best.margin_leaf;
    if best.state.current_player == node.state.current_player {
        node.points_forecast = best.points_forecast;
        node.opp_points_forecast = best.opp_points_forecast;
        node.raw_value = best.raw_value;
        node.other_raw_value = best.other_raw_value;
    } else {
        node.points_forecast = best.opp_points_forecast;
        node.opp_points_forecast = best.points_forecast;
        node.raw_value = best.other_raw_value;
        node.other_raw_value = best.raw_value;
    }
}

/// Bewertet Endzustaende wie Blaetter (Netz-Batches, optional Gegner-Pass,
/// `node_from_net_outputs`) und reicht jeden Knoten in Reihenfolge an `visit`.
/// Gemeinsamer Kern von R1-R4 und H2. `true` = Netzfehler (gezaehlt), dann
/// sind nicht alle Zustaende bewertet.
#[allow(clippy::too_many_arguments)]
fn eval_states_as_leaves<R: Rng + ?Sized>(
    mut states: Vec<GameState>,
    net_policy: &Net,
    need_other_pass: bool,
    node: &Node,
    rng: &mut R,
    leaf_cfg: &SearchConfig,
    mut visit: impl FnMut(Node),
) -> bool {
    while !states.is_empty() {
        let rest = states.split_off(states.len().min(crate::net::EVAL_BATCH_MAX_N));
        let chunk = std::mem::replace(&mut states, rest);
        let feats: Vec<Vec<f32>> = chunk
            .iter()
            .map(|s| {
                crate::profiling::timed(crate::profiling::note_features_ns, || {
                    crate::features::features_for_net(net_policy, s)
                })
            })
            .collect();
        let feats_refs: Vec<&[f32]> = feats.iter().map(|v| v.as_slice()).collect();
        let n = chunk.len();
        let Ok(outputs) = crate::profiling::timed_net_eval(n, || net_policy.eval_batch_ex(&feats_refs)) else {
            note_net_eval_failure();
            return true;
        };
        let other_outputs: Vec<Option<(Vec<f32>, Vec<f32>, Vec<f32>)>> = if need_other_pass {
            note_other_pass();
            let other_feats: Vec<Vec<f32>> = chunk
                .iter()
                .map(|s| {
                    let mut flipped = s.clone();
                    flipped.current_player = 1 - s.current_player;
                    crate::features::features_for_net_other_view(net_policy, &flipped)
                })
                .collect();
            let other_refs: Vec<&[f32]> = other_feats.iter().map(|v| v.as_slice()).collect();
            let Ok(other) = crate::profiling::timed_net_eval(n, || net_policy.eval_batch_ex(&other_refs)) else {
                note_net_eval_failure();
                return true;
            };
            other.into_iter().map(|(_, o_value, _, o_points, o_opp_points, _)| Some((o_value, o_points, o_opp_points))).collect()
        } else {
            (0..n).map(|_| None).collect()
        };
        for ((state, (logits, value, moon, points, opp_points, ownership)), other_pass) in
            chunk.into_iter().zip(outputs).zip(other_outputs)
        {
            let cand = node_from_net_outputs(
                net_policy, None, state, node.parent, None, 0.0, node.player_who_acted, true,
                logits, value, moon, points, opp_points, ownership, other_pass, rng, leaf_cfg,
            );
            visit(cand);
        }
    }
    false
}

/// H2 (`tiling_leaf_round5`, par.4i-h-5): ST in Runde 5. Aufzaehlung adaptiv
/// wie SR5, Wahl nach dem hoechsten eigenen ENDSTAND
/// (`select_completion_by_final_score`), bewertet wird NUR dieser eine
/// Abschluss durch dieselbe Blattkette wie R1-R4. Ist die Menge auch nach der
/// Eskalation unvollstaendig, gilt die gefundene Menge (gezaehlt, wie SR5);
/// leer oder Netzfehler: Knoten bleibt Bestand (gezaehlt).
fn apply_tiling_leaf_round5<R: Rng + ?Sized>(
    node: &mut Node,
    net_policy: &Net,
    need_other_pass: bool,
    rng: &mut R,
    search_config: &SearchConfig,
    owner: usize,
) {
    let round = 5;
    let t_enum = std::time::Instant::now();
    let mut base = node.state.clone();
    base.current_player = owner;
    let (enumeration, escalations) = crate::self_play::enumerate_round5_adaptive(&base, owner);
    let enum_us = t_enum.elapsed().as_micros() as u64;
    note_tiling_leaf(owner, round, |r| {
        r.enum_us += enum_us;
        r.escalations += u64::from(escalations);
        r.truncated += u64::from(enumeration.budget_exhausted || enumeration.cap_hit);
    });
    let Some((best_idx, _)) =
        crate::tiling_enumeration::select_completion_by_final_score(&enumeration.completions, owner)
    else {
        note_tiling_leaf(owner, round, |r| r.fallback_empty += 1);
        return;
    };
    let t_eval = std::time::Instant::now();
    let leaf_cfg = SearchConfig { tiling_leaf_enumeration: false, tiling_leaf_round5: false, tiling_leaf_ctx: None, ..*search_config };
    let chosen = enumeration.completions.into_iter().nth(best_idx).map(|c| c.final_state);
    let mut best: Option<Node> = None;
    let failed = eval_states_as_leaves(
        chosen.into_iter().collect(), net_policy, need_other_pass, node, rng, &leaf_cfg,
        |cand| best = Some(cand),
    );
    let eval_us = t_eval.elapsed().as_micros() as u64;
    note_tiling_leaf(owner, round, |r| r.eval_us += eval_us);
    let Some(best) = best.filter(|_| !failed) else {
        note_tiling_leaf(owner, round, |r| r.fallback_eval += 1);
        return;
    };
    note_tiling_leaf(owner, round, |r| r.completions += 1);
    copy_leaf_values(node, &best);
}

// DIAGNOSE-ZAEHLER der Variante B (par.5 Schritt 1: "wie oft ein pseudo-
// terminales Blatt ueberhaupt erreicht wird -- ist der Anteil klein, ist auch
// der Effekt klein"). Drei Zahlen, thread-lokal, Muster `MOON_ORDER_DIAG`:
//   0 `leaves`    -- Blaetter, die der NETZ-Blattpfad bewertet hat
//   1 `pseudo`    -- davon pseudo-terminal (Phase nicht mehr Drafting)
//   2 `applied`   -- davon mit wirklich ausgefuehrtem Rundenuebergang
// Der Anteil aus par.5 ist `pseudo / leaves`, die Wirksamkeit `applied / pseudo`
// (die Differenz sind Runde-5-Blaetter und Abbrueche des Loesers).
//
// Kosten bei ausgeschaltetem Knopf: KEINE. Alle drei Zaehlungen liegen hinter
// dem Knopf-Vergleich in `round_transition_leaf_value`, der Zweig bleibt bei
// `round_transition_leaf == 0` unbetreten.
thread_local! {
    pub(super) static RT_LEAF_DIAG: std::cell::Cell<(u64, u64, u64)> = const { std::cell::Cell::new((0, 0, 0)) };
}

/// Liest die Zaehler aus und setzt sie zurueck: `(leaves, pseudo, applied)`.
/// Zuruecksetzen gehoert dazu, damit die Zahlen einer Partie gehoeren und nicht
/// dem Thread seit Prozessstart (`take_moon_order_diag`-Begruendung).
pub fn take_round_transition_leaf_diag() -> (u64, u64, u64) {
    RT_LEAF_DIAG.with(|c| c.replace((0, 0, 0)))
}

/// Blattwert der Variante B, oder `None` = Bestandspfad.
///
/// `None` kommt in vier Faellen: Knopf aus (erste Zeile, kein Zaehler, kein
/// Netzaufruf, bitidentisch), Blatt nicht pseudo-terminal, kein Pro-Suche-
/// Kontext, oder der Uebergang ist nicht ausfuehrbar (Runde 5, Phase nicht
/// Tiling, Loeser-Abbruch -- siehe `round_transition::round_transition_leaf_state`).
///
/// Der Netzaufruf ist DERSELBE wie im Bestandspfad des heutigen
/// `ROUND_TRANSITION_SAMPLING`-Zweigs ([`net_leaf_eval`] auf dem Value-Netz,
/// falls hybrid) -- EIN Aufruf, kein Mittel (par.9: "EINE gezogene
/// Neubefuellung und EIN Netzaufruf").
pub(super) fn round_transition_leaf_value(
    net_policy: &Net,
    net_value: Option<&Net>,
    state: &GameState,
    terminal: bool,
    search_config: &SearchConfig,
) -> Option<[f64; 2]> {
    if search_config.round_transition_leaf != ROUND_TRANSITION_LEAF_ON {
        return None;
    }
    RT_LEAF_DIAG.with(|c| {
        let (l, p, a) = c.get();
        c.set((l + 1, p + u64::from(terminal), a));
    });
    if !terminal {
        return None;
    }
    let ctx = search_config.round_transition_leaf_ctx?;
    let next =
        crate::round_transition::round_transition_leaf_state(state, ctx.viewer, ctx.salt)?;
    RT_LEAF_DIAG.with(|c| {
        let (l, p, a) = c.get();
        c.set((l, p, a + 1));
    });
    // E1: der Einpass-Knopf DIESER Seite, nicht der Env-Default -- dieses
    // Blatt gehoert zur Suche und muss konsumieren wie jedes andere.
    Some(net_leaf_eval_with(net_value.unwrap_or(net_policy), &next, search_config.single_pass_other_val))
}
