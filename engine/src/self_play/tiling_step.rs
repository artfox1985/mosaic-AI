//! Tiling-Schritt der Partie-Schleife und sein Aufzeichnungsfeld (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Tiling-Zug per exaktem DFS-Solver (one-hot Policy auf den optimalen Schritt).
/// `net`: siehe `resolve_tiling_step` -- `None` fuer alle Heuristik-Pfade
/// (byte-identisch zum Vor-Task-#20-Verhalten), `Some(&Net)` nur fuer die
/// echten Netz-Spielpfade (`play_net_self_play_game`).
pub(super) fn tiling_step<R: Rng + ?Sized>(
    game: &mut Game,
    net: Option<&Net>,
    rng: &mut R,
) -> Map<String, Value> {
    tiling_step_with(game, net, rng, &crate::envelope::EnvelopeTilingParams::OFF)
}

/// Wie [`tiling_step`], mit `W_TILE`/Profil der Seite (K3 (d)); der
/// Wrapper oben (0,0) bleibt fuer alle Heuristik-Pfade byte-identisch.
fn tiling_step_with<R: Rng + ?Sized>(
    game: &mut Game,
    net: Option<&Net>,
    rng: &mut R,
    envelope: &crate::envelope::EnvelopeTilingParams,
) -> Map<String, Value> {
    tiling_step_with_variant(
        game, net, rng, envelope, crate::mcts::HeuristicVariant::Hv1,
        crate::tiling_solver::NET_TILING_TIEBREAK_DEFAULT, false, false, 0, 0, false,
    )
}

/// Wie [`tiling_step_with`], mit ausdruecklicher Heuristik-Variante, dem
/// Stichentscheid-Knopf dieser Seite (par.16.10), S0 (par.4i,
/// `tiling_value_select`: Runde 1-4 mit Netz per
/// [`resolve_tiling_step_value_select`], dessen Zaehler hier verworfen werden)
/// und S1 (`PREREG_entity_net_tiling.md` par.4i-b, `tiling_policy`: Runde 1-4,
/// Netz mit Tor [`crate::net_mcts::net_supports_tiling_policy`], Zellwahl per
/// [`s1_choose_tiling_cell`] auf einem Platzierungsschritt) und S2
/// (`PREREG_entity_net_tiling.md` par.4i, `tiling_search_sims > 0`: Runde 1-4,
/// gleiches Tor, Zelle per Minisuche [`apply_s2_to_step`] mit Seed
/// `tiling_search_seed`, Vorrang vor S1; der Record traegt dann das
/// completed-Q-Ziel in `policy`, die gespielte Zelle als ERSTEN Eintrag).
#[allow(clippy::too_many_arguments)]
pub(super) fn tiling_step_with_variant<R: Rng + ?Sized>(
    game: &mut Game,
    net: Option<&Net>,
    rng: &mut R,
    envelope: &crate::envelope::EnvelopeTilingParams,
    variant: crate::mcts::HeuristicVariant,
    net_tiling_tiebreak: u32,
    tiling_value_select: bool,
    tiling_policy: bool,
    tiling_search_sims: u32,
    tiling_search_seed: u64,
    round5_tiling_enumeration: bool,
) -> Map<String, Value> {
    let pi = game.state.current_player;
    let state_json = state_to_json(&game.state, true);
    let exact_fields = state_exact_fields_json(&game.state);
    let valid_actions = tiling_env_actions(&game.state, pi);
    let s0_net = net.filter(|_| tiling_value_select && (1..=4).contains(&game.state.round_number));
    let (step, s0_diag) = match s0_net {
        Some(n) => {
            let (step, d) =
                resolve_tiling_step_value_select(&game.state, pi, n, envelope, variant, net_tiling_tiebreak, false);
            (step, Some(d))
        }
        None => (resolve_tiling_step_with_variant(&game.state, pi, net, envelope, variant, net_tiling_tiebreak), None),
    };
    // par.4i-c SR5: Runde 5, Feld der Seite gesetzt; ersetzt den Bestandsschritt.
    let (step, r5_diag) = if round5_tiling_enumeration && game.state.round_number >= 5 {
        let (step, d) = resolve_tiling_step_round5_enumeration(
            &game.state, pi, net, envelope, variant, net_tiling_tiebreak,
        );
        (step, Some(d))
    } else {
        (step, None)
    };
    // par.4i S2 (Vorrang) bzw. par.4i-b S1: nur die ZELLE eines
    // Platzierungsschritts kommt vom Netz.
    let (step, s1, s2) = match s2_tiling_net(net, tiling_search_sims, &game.state) {
        Some(n) => {
            let (step, d) = apply_s2_to_step(&game.state, pi, n, tiling_search_sims, tiling_search_seed, step);
            (step, None, d)
        }
        None => {
            let (step, s1) = match s1_tiling_net(net, tiling_policy, &game.state) {
                Some(n) => apply_s1_to_step(&game.state, pi, n, step),
                None => (step, None),
            };
            (step, s1, None)
        }
    };
    let tiling_choice = tiling_choice_field(&game.state.players[pi], &step, s0_diag.as_ref(), s1, s2.as_ref(), r5_diag.as_ref());

    let chosen_env: Value = match &step {
        TilingStep::Place(ta) => json!({
            "type": "tiling",
            "player": pi,
            "pattern_row": ta.pattern_row,
            "slot_row": ta.slot_row,
            "slot_col": ta.slot_col,
            "space_index": ta.space_index,
        }),
        TilingStep::Chips { row, .. } => {
            json!({ "type": "use_chips", "player": pi, "pattern_row": row })
        }
        TilingStep::End => json!({ "type": "end_tiling" }),
    };

    match &step {
        TilingStep::Place(ta) => {
            let _ = game.apply_single_tiling(pi, ta);
        }
        TilingStep::Chips { row, chips } => {
            apply_bonus_chips_with(&mut game.state.players[pi], *row, chips);
        }
        TilingStep::End => {
            let _ = game.apply_tiling(&TilingMove::EndTiling { player: pi }, rng);
        }
    }

    // par.4i S2: completed-Q-Ziel ueber die legalen Platzierungen, die
    // gespielte zuerst (`policy[0].action` bleibt damit der gespielte Schritt,
    // wie bei allen anderen Tiling-Records). Ohne S2 unveraendert One-hot.
    let policy = match &s2 {
        Some(d) => Value::Array(
            d.policy.iter().map(|(ta, p)| json!({ "action": tiling_place_env(pi, ta), "prob": p })).collect(),
        ),
        None => json!([{ "action": chosen_env, "prob": 1.0 }]),
    };
    let mut m = Map::new();
    m.insert("state".into(), state_json);
    m.insert(STATE_EXACT_FIELDS_KEY.into(), exact_fields);
    m.insert("policy".into(), policy);
    m.insert("valid_actions".into(), Value::Array(valid_actions));
    m.insert("moon_order_target".into(), Value::Null);
    m.insert("player".into(), json!(pi));
    m.insert("tiling_choice".into(), tiling_choice);
    m
}

/// Record-Feld `tiling_choice` eines Tiling-Schritts (`PREREG_entity_g2_window.md`
/// par.7, Lehrmaterial fuer Netz-Tiling S1-S3, `PREREG_entity_search_generations.md`
/// par.4i). Additiv; die Zielzelle eines `Place`-Schritts (`pattern_row`,
/// `slot_row`, `slot_col`, `space_index`) steht schon in `policy[0].action`
/// und wird hier nicht verdoppelt. Inhalt:
///
/// * `chooser`: `"s0"`, wenn der S0-Waehler (`tiling_value_select`, Runde 1-4,
///   Netzseite) den Schritt bestimmt hat, sonst `"solver"` (Bestand:
///   `resolve_tiling_step_with_variant`, auch der S0-Rueckfall bei leerer
///   Abschlussmenge). `"s1"` (Vorrang), wenn die S1-Zellwahl
///   (`tiling_policy`, `PREREG_entity_net_tiling.md` par.4i-b) die Zelle eines
///   Platzierungsschritts bestimmt hat; dazu `s1_changed` (andere Zelle als
///   S0/Bestand). Die `s0_*`-Zaehler bleiben dabei stehen, sie beschreiben den
///   vorgelagerten Schritt. `"s2"` (Vorrang vor allen), wenn die S2-Minisuche
///   (`tiling_search_sims`, `PREREG_entity_net_tiling.md` par.4i) die Zelle
///   bestimmt hat; dazu `s2_changed`, `s2_sims` und `s2_evals`. Das
///   completed-Q-Ziel steht dann in `policy` (nicht hier).
/// * `"sr5"`: Runde 5, die Seite hat `round5_tiling_enumeration` und die
///   Aufzaehlung war nicht leer (`PREREG_entity_net_tiling.md` par.4i-c); dazu
///   `sr5_completions`, `sr5_budget_exhausted`, `sr5_cap_hit`, `sr5_deviates`
///   (anderer erster Schritt als der Bestand). Die Runden 1-5 schliessen sich
///   mit S0/S1/S2 aus (die gelten nur in Runde 1-4).
/// * `s0_completions`, `s0_holds_usable_chips`, `s0_budget_exhausted`,
///   `s0_cap_hit`: nur bei S0 (Zaehler aus [`ValueSelectDecision`]).
/// * `chips`: nur bei Chip-Schritten, je verbrauchtem Chip `chip_id`, `sig`
///   (Farb-Bitmaske, `round_end::chip_sig`) und `kind` (0..15,
///   `features::bonus_chip_kind_from_sig`, `null` ausserhalb des Raums).
///
/// `player` ist der Spieler VOR dem Schritt (die Chip-Indizes zeigen in
/// seine Hand vor dem Verbrauch).
pub(super) fn tiling_choice_field(
    player: &crate::board::PlayerBoard,
    step: &TilingStep,
    s0: Option<&ValueSelectDecision>,
    s1: Option<S1CellDecision>,
    s2: Option<&S2CellDecision>,
    r5: Option<&Round5EnumerationDecision>,
) -> Value {
    let mut f = Map::new();
    let s0_decided = s0.is_some_and(|d| d.completions > 0);
    let r5_decided = r5.is_some_and(|d| d.completions > 0);
    // par.4i-b S1: hat das Netz die Zelle gewaehlt, ist der Schritt NICHT mehr
    // S0-Lehrmaterial (das Training nimmt nur `chooser == "s0"`).
    let chooser = if s2.is_some() {
        "s2"
    } else if s1.is_some() {
        "s1"
    } else if s0_decided {
        "s0"
    } else if s0.is_some_and(|d| d.empty_set_first_legal) {
        // S0-Seite, auch die erhoehte Aufzaehlung leer (par.4i-h-4): kein
        // Loeser, kein S0-Lehrmaterial.
        "s0_first_legal"
    } else if r5_decided {
        "sr5"
    } else {
        "solver"
    };
    f.insert("chooser".into(), json!(chooser));
    if let Some(d) = s1 {
        f.insert("s1_changed".into(), json!(d.changed));
    }
    if let Some(d) = s2 {
        f.insert("s2_changed".into(), json!(d.changed));
        f.insert("s2_sims".into(), json!(d.sims));
        f.insert("s2_evals".into(), json!(d.evals));
    }
    if let Some(d) = s0.filter(|_| s0_decided) {
        f.insert("s0_completions".into(), json!(d.completions));
        f.insert("s0_holds_usable_chips".into(), json!(d.holds_usable_chips));
        f.insert("s0_budget_exhausted".into(), json!(d.budget_exhausted));
        f.insert("s0_cap_hit".into(), json!(d.cap_hit));
    }
    if let Some(d) = r5.filter(|_| r5_decided) {
        f.insert("sr5_completions".into(), json!(d.completions));
        f.insert("sr5_budget_exhausted".into(), json!(d.budget_exhausted));
        f.insert("sr5_cap_hit".into(), json!(d.cap_hit));
        f.insert("sr5_deviates".into(), json!(d.deviates));
        f.insert("sr5_escalations".into(), json!(d.escalations));
    }
    if let TilingStep::Chips { chips, .. } = step {
        let list: Vec<Value> = chips
            .iter()
            .filter_map(|&i| player.bonus_chips.get(i))
            .map(|c| {
                let sig = crate::round_end::chip_sig(c);
                json!({
                    "chip_id": c.chip_id,
                    "sig": sig,
                    "kind": crate::features::bonus_chip_kind_from_sig(sig),
                })
            })
            .collect();
        f.insert("chips".into(), Value::Array(list));
    }
    Value::Object(f)
}

// ── Unified game loop (PREREG_unified_game_loop.md) ──────────────────────────
//
// EINE parametrisierte Schleife + Spieler-Abstraktion hinter den vier
// bisherigen Kopien (`play_one_game`, `play_net_game`, `play_net_vs_net_game`,
// `play_net_self_play_game`). Motivierende Fehlerklasse (Prereg §1): der
// Bauer-Vorzug war in zwei Kopien verdrahtet (einmal einseitig, einmal
// beidseitig) und im Produktionspfad zunaechst gar nicht -- Divergenz
// zwischen Kopien derselben Schleife ist die Grundeigenschaft von Kopien.
// Die oeffentlichen Einstiege bleiben duenne Wrapper (API-Kompatibilitaet zu
// py.rs/lib.rs und allen Tools). Abnahme: Golden-Records (Gate-B-Methodik)
// je Pfad bit-identisch -- jede Abweichung ist ein Refactor-Fehler, siehe
// Prereg §3 und das Abnahme-Protokoll dort.
