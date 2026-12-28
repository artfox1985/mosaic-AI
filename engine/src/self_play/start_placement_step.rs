//! Startplatzierungs-Schritt der Partie-Schleife und isolierte Suche (aus self_play.rs ausgelagert, reine Verschiebung).

use super::*;

/// Zustand eines Start-Records aus der Ego-Sicht des SETZENDEN Spielers `pi`
/// (Korrektur K1, `PREREG_entity_search_generations.md` par.3).
///
/// WARUM der Zustand und nicht nur `player`: das Training baut die Merkmale
/// aus `step["state"]` und liest dort `current_player` als Ego
/// (`engine/py/neural_net.py::state_to_tensor`, `state_to_planes`; ebenso
/// die Ownership-Reihenfolge in `corpus_dataset.py`), das Wertziel dagegen
/// aus `step["player"]`. Beide muessen denselben Spieler meinen; die
/// Invariante `player == state.current_player` gilt damit weiter fuer JEDEN
/// Record-Typ. Dieselbe Sicht nimmt die Suche fuer ihre Priors
/// (`net_mcts.rs::start_placement_ego_state`) und `BatchEnv` fuer seine
/// Beobachtung (`batch_env.rs::write_observation`).
///
/// `valid_moves` kommt aus dem ECHTEN Zustand: sie nennt den Spieler, der
/// tatsaechlich setzen muss (`serialize.rs::serialize_valid_moves` leitet die
/// Reihenfolge aus `current_player` ab und naennte in der Ego-Sicht den
/// Falschen). Der Record-Zustand ist eine Sicht, kein Spielstand: wer ihn per
/// `json_to_state` laedt und daraus weiterspielt, bekaeme die
/// Setzreihenfolge vertauscht. Setzt der Startspieler, ist der Zustand der
/// unveraenderte, Bestand byte-gleich.
/// Record-Schluessel der exakten Zusatzfelder (verdeckte Ordnungen,
/// angefangene Wahlen, ungefensterter Log usw.), additiv NEBEN `state`.
/// `state` vereinigt mit diesem Objekt ergibt das Eingabe-JSON von
/// `serialize::json_to_state_exact`, also z.B. von
/// `net_arena_choice_state_json`. Steht bewusst NICHT in `state`: der
/// Feature-Bau liest `state`, und verdeckte Ordnung darf ihn nie erreichen
/// (`serialize::state_to_json_exact`). Immer geschrieben, kein Schalter.
pub(crate) const STATE_EXACT_FIELDS_KEY: &str = "state_exact_fields";

/// Wert des Record-Felds [`STATE_EXACT_FIELDS_KEY`]: reines Lesen des
/// Zustands, kein RNG-Verbrauch.
///
/// OHNE `log_exact`: der volle Log machte 95,7 Prozent der Feld-Bytes aus,
/// und die Suche leert den Log ohnehin (`root_state.log.clear()` in
/// net_mcts.rs). Wer aus einem Record rekonstruiert, ergaenzt
/// `log_exact: []` selbst; der Log der Partie ist dann leer.
/// `serialize::json_to_state_exact` bleibt streng und verlangt den Schluessel.
pub(super) fn state_exact_fields_json(state: &GameState) -> Value {
    let mut fields = crate::serialize::state_exact_fields_to_json(state);
    fields.remove("log_exact");
    Value::Object(fields)
}

pub(super) fn start_record_state_json(state: &GameState, pi: usize) -> Value {
    if state.current_player == pi {
        return state_to_json(state, true);
    }
    let ego = crate::net_mcts::start_placement_ego_state(state, pi);
    let mut j = state_to_json(&ego, true);
    let true_moves = state_to_json(state, true)
        .get("valid_moves")
        .cloned()
        .unwrap_or(Value::Null);
    if let Some(obj) = j.as_object_mut() {
        obj.insert("valid_moves".into(), true_moves);
    }
    j
}

/// Startkuppel-Platzierung (nur Runde 1). Platziert per Farb-/Reihen-Heuristik
/// und nimmt einen one-hot-`dome`-Record auf. Nicht-Startspieler legt zuerst
/// (Engine erzwingt das). `player` = der SETZENDE Spieler, und der Zustand
/// im Record ist dessen Ego-Sicht ([`start_record_state_json`]; Korrektur K1,
/// `PREREG_entity_search_generations.md` par.3). Bis zum 2026-11-30 trug der
/// erste Start-Record `player` = `current_player` = Startspieler, obwohl der
/// Nicht-Starter legte.
///
/// EINZIGE Wirkstelle des Erzeugungsknopfs `MOSAIC_START_SLOT_RANDOM_P`
/// (par.9b): dieser Schritt laeuft NUR im aufzeichnenden Zweig der
/// vereinheitlichten Schleife (`unified_game_loop`, `recording`), also im
/// Self-Play. Die Arena-Pfade legen die Startkuppel ohne Record ueber
/// `choose_start_placement` bzw. (seit par.9c) ueber die Suche.
///
/// `start_search` (par.9c): `Some(..)` = diese Seite laesst ihre Startsetzung
/// SUCHEN statt sie per Handregel zu legen. `None` (Default, Knopf 0, und
/// jede Heuristik-Seite) = bitidentischer Bestand -- kein Netzaufruf, keine
/// Zufallszahl, derselbe Record wie zuvor.
#[cfg(test)]
pub(super) fn start_placement_step<R: Rng + ?Sized>(
    game: &mut Game,
    rng: &mut R,
    start_search: Option<StartSearchParams<'_>>,
) -> Option<Map<String, Value>> {
    start_placement_step_with_random_p(game, rng, start_slot_random_p(), start_search)
}

/// Rumpf von [`start_placement_step`] mit von aussen gereichter Streu-Dosis --
/// nur damit der Test beide Enden (`0.0` und `1.0`) ohne
/// `std::env::set_var` fahren kann; der Getter liest prozessweit per OnceLock.
pub(super) fn start_placement_step_with_random_p<R: Rng + ?Sized>(
    game: &mut Game,
    rng: &mut R,
    random_p: f64,
    start_search: Option<StartSearchParams<'_>>,
) -> Option<Map<String, Value>> {
    let first = game.state.current_player;
    let non_starter = 1 - first;
    let pi = if game.state.players[non_starter].start_tile_pending {
        non_starter
    } else if game.state.players[first].start_tile_pending {
        first
    } else {
        return None;
    };
    // K1 (`PREREG_entity_search_generations.md` par.3): der Record gehoert dem
    // SETZENDEN Spieler. Bis zum 2026-11-30 stand hier `current_player`
    // (= Startspieler), auch wenn der Nicht-Starter legte.
    let recorded_player = pi;

    if game.state.dome_display.is_empty() {
        return None;
    }
    let empties = game.state.players[pi].dome_grid.empty_slots();
    if empties.is_empty() {
        return None;
    }

    // Vollständige Aktionsmenge (agent_env: alle Display × Slots × 4 Rotationen).
    let mut valid_actions = Vec::new();
    for (d_idx, _tile) in game.state.dome_display.iter().enumerate() {
        for &(r, c) in &empties {
            for &rot in &[0u32, 90, 180, 270] {
                valid_actions.push(json!({
                    "type": "dome",
                    "display_index": d_idx,
                    "slot_row": r,
                    "slot_col": c,
                    "rotation": rot,
                    "is_start": true,
                }));
            }
        }
    }

    // Slotwahl (par.9b): der Diagnoseknopf MOSAIC_START_SLOT_P0/P1 hat
    // VORRANG -- ist er gesetzt, faellt keine Muenze und es wird keine
    // Zufallszahl gezogen (die Stufe-0-Sonde bleibt exakt reproduzierbar).
    // Sonst entscheidet die Streuung; bei p = 0 steigt sie VOR dem ersten
    // rng-Griff aus, der Zufallsstrom der Partie ist dann Zug fuer Zug der
    // alte (Bitidentitaet des Bestands).
    let forced_slot = forced_start_slot(pi);
    let randomized_slot = match forced_slot {
        Some(_) => None,
        None => sample_random_start_slot(random_p, &empties, rng),
    };
    // par.9c: die SUCHE entscheidet nur, wenn weder der Diagnoseknopf noch
    // die Streuung schon einen Slot festgelegt haben -- beide sind
    // Erzeugungs-/Messvorgaben und haben Vorrang (Auftrag 2026-09-12).
    // `search` ist `None` bei Knopf 0 UND auf jeder Heuristik-Seite: dann
    // laeuft der Block unten byte-gleich zum Bestand.
    //
    // Die Suche zieht aus ihrem EIGENEN Strom
    // (`search_start_placement_isolated`), nicht aus `rng`: der Partie-RNG
    // traegt nur Spielzustands-Ereignisse (PREREG_search_rng_split.md). Bei
    // Knopf 0 wird gar kein Strom erzeugt -- `rng` steht danach exakt dort,
    // wo er ohne die Suche stuende.
    let search = match (forced_slot, randomized_slot, start_search) {
        (None, None, Some(p)) => search_start_placement_isolated(&p, &game.state, pi),
        _ => None,
    };

    // Heuristik-Wahl (Farb-Häufigkeit + Eckbonus) – gemeinsamer Helfer.
    // Platte und Rotation kommen weiter aus der Handregel, nur eingeschraenkt
    // auf den gezogenen Slot; belegter Slot faellt dort auf den Bestand
    // zurueck (`choose_start_placement_with_slot`). Mit
    // `forced_slot.or(randomized_slot) == forced_start_slot(pi)` ist der
    // Aufruf byte-gleich zum frueheren `choose_start_placement`.
    let base = match &search {
        Some(s) => s.chosen_placement(),
        None => choose_start_placement_with_slot(&game.state, pi, forced_slot.or(randomized_slot))?,
    };
    // par.9a Punkt 1: der Diagnoseknopf MOSAIC_START_TILE_RANDOM_P0/P1 streut
    // PLATTE und ROTATION innerhalb des Slots, den die Handregel (bzw. der
    // Slotknopf oder die Streuung) festgelegt hat. In eine GESUCHTE Setzung
    // greift er nicht -- dort gibt es keine Handregel, deren Wert zu messen
    // waere. Ungesetzt wird der Zweig nicht betreten: kein Zug aus `rng`,
    // `base` bleibt Ausdruck fuer Ausdruck der Bestand.
    let randomized_tile = match &search {
        None if random_start_tile_enabled(pi) => sample_random_start_tile(
            &start_placement_kandidaten(&game.state, pi),
            (base.1, base.2),
            rng,
        ),
        _ => None,
    };
    let (tile_id, r, c, rot) = randomized_tile.unwrap_or(base);
    let d_idx = game
        .state
        .dome_display
        .iter()
        .position(|t| t.tile_id == tile_id)
        .unwrap_or(0);

    let state_json = start_record_state_json(&game.state, pi);
    // Die Ego-Sicht aendert nur `current_player`, und das steht in `state`,
    // nicht in den exakten Zusatzfeldern: sie kommen darum vom echten Zustand.
    let exact_fields = state_exact_fields_json(&game.state);
    let chosen_env = json!({
        "type": "dome",
        "display_index": d_idx,
        "slot_row": r,
        "slot_col": c,
        "rotation": rot,
        "is_start": true,
    });
    // par.9c: bei gesuchter Setzung ERSETZEN Besuchsverteilung und
    // Kandidatenmenge das One-Hot bzw. die `"type":"dome"`-Maske.
    //
    // WARUM eine ANDERE Aktionsform (`choose_dome_slot` statt `dome`), obwohl
    // der Record sonst gleich bleibt: `features.rs::action_to_id` (und der
    // Python-Spiegel `neural_net.py::action_to_id`) kennt `"dome"` NICHT und
    // faellt auf `405` -- alle bis zu 108 Startaktionen landeten auf EINER ID,
    // und zwar ausgerechnet auf der von `dome_stack_peek`. Als Policy-ZIEL mit
    // Gewicht 1 (siehe corpus_dataset.py) waere das aktiv schaedlich. Mit der
    // zweistufigen Kuppel-Kodierung, die der Kopf fuer Kuppelzuege im Drafting
    // ohnehin lernt, trennen die Slots (328..354); die vier Rotationen
    // derselben (Platte, Slot) fallen zusammen und ihre Besuchsmasse addiert
    // sich (`t_policy[id] += prob`) -- gewollt, das ist genau die Aufteilung
    // des Aktionsraums. Der Bestandspfad (Handregel/Streuung) behaelt
    // `"type":"dome"` unveraendert.
    let (policy_json, valid_json) = match search.as_ref() {
        None => (json!([{ "action": chosen_env, "prob": 1.0 }]), Value::Array(valid_actions)),
        Some(s) => start_search_label_json(s),
    };

    apply_start_placement(&mut game.state, pi, tile_id, r, c, rot).ok()?;

    let mut m = Map::new();
    m.insert("state".into(), state_json);
    m.insert(STATE_EXACT_FIELDS_KEY.into(), exact_fields);
    m.insert("policy".into(), policy_json);
    m.insert("valid_actions".into(), valid_json);
    m.insert("moon_order_target".into(), Value::Null);
    m.insert("player".into(), json!(recorded_player));
    // par.9b: eine GESTREUTE Setzung ist kein Policy-Ziel -- sonst lernt der
    // Kopf, die Zufallswahl zu imitieren. Die Value-Labels bleiben gueltig,
    // genau sie sind der Zweck der Streuung. Beide Felder sind ADDITIV: bei
    // p = 0 wird keines geschrieben, der Record ist byte-gleich zum Bestand.
    // `start_slot_randomized` steht zusaetzlich zum bereits von den
    // Drafting-Records bekannten `policy_target_valid`, damit eine Sonde die
    // gestreuten Setzungen zaehlen kann, ohne sie mit den anderen Quellen von
    // `policy_target_valid = false` (PCR, v2-Vorzug) zu verwechseln.
    if randomized_slot.is_some() {
        m.insert("policy_target_valid".into(), json!(false));
        m.insert("start_slot_randomized".into(), json!(true));
    }
    // Dieselbe Begruendung fuer die gestreute PLATTE/ROTATION (par.9a Punkt 1):
    // ein Policy-Ziel auf einer Zufallswahl ist schlechter als der heutige
    // Handregel-Klon. Eigener Schluessel neben `start_slot_randomized`, damit
    // eine Sonde die beiden Streuquellen nicht verwechselt. Bei ungesetztem
    // Knopf wird kein Feld geschrieben -- der Record bleibt byte-gleich.
    if randomized_tile.is_some() {
        m.insert("policy_target_valid".into(), json!(false));
        m.insert("start_tile_randomized".into(), json!(true));
    }
    // par.9c: der Record-Vertrag der GESUCHTEN Setzung. Beide Felder stehen
    // NUR bei Knopf 1 und gesuchter Setzung -- bei Knopf 0 ist der Record
    // byte-gleich zum Bestand. `start_by_search` ist der Schluessel, an dem
    // `corpus_dataset.py` das Policy-Gewicht 1 vergibt (alle uebrigen
    // Start-Records behalten Gewicht 0).
    if search.is_some() {
        m.insert("start_by_search".into(), json!(true));
        m.insert("policy_target_valid".into(), json!(true));
    }
    Some(m)
}

/// Policy-Ziel und Kandidatenmaske einer gesuchten Startsetzung (aus
/// `start_placement_step_with_random_p` herausgezogen, 2026-12-01; unveraendert).
pub(super) fn start_search_label_json(s: &crate::net_mcts::StartPlacementSearch) -> (Value, Value) {
    let start_action = |k: &crate::net_mcts::StartPlacementCandidate| -> Value {
        json!({
            "type": "choose_dome_slot",
            "display_index": k.display_index,
            "slot_row": k.slot_row,
            "slot_col": k.slot_col,
            "rotation": k.rotation,
            "tile_id": k.tile_id,
            "is_start": true,
        })
    };
    let total = s.total_visits();
    let policy: Vec<Value> = if total > 0 {
        s.candidates
            .iter()
            .filter(|k| k.visits > 0)
            .map(|k| json!({ "action": start_action(k), "prob": k.visits as f64 / total as f64 }))
            .collect()
    } else {
        // Kein Besuch zustande gekommen (Budget 0): One-Hot auf die
        // gewaehlte Setzung, dieselbe Konvention wie der
        // Ein-Aktion-Kurzschluss im Drafting.
        vec![json!({ "action": start_action(&s.candidates[s.chosen]), "prob": 1.0 })]
    };
    let valids: Vec<Value> = s.candidates.iter().map(start_action).collect();
    (Value::Array(policy), Value::Array(valids))
}

/// par.9c: alles, was die Startsetzungs-Suche EINER Seite braucht.
///
/// `None` an der Aufrufstelle heisst "diese Seite legt per Handregel" -- der
/// Bestand. Gesetzt wird es ausschliesslich fuer NETZ-Seiten mit
/// `search_config.start_by_search == 1`; Heuristik-Seiten (hv1/hv2, der
/// Elo-Anker) bekommen es NIE, sonst bewegte sich der Anker.
#[derive(Clone, Copy)]
pub(crate) struct StartSearchParams<'a> {
    pub net: &'a Net,
    /// Sim-Budget der Suche (wie beim Drafting die Basis; die Skalierung
    /// macht `net_effective_sims` in der Suche selbst).
    pub base_sims: u32,
    pub search_config: SearchConfig,
    /// Gumbel-Wurzel-Noise: `true` nur in der ERZEUGUNG (Self-Play), damit
    /// die Arena-Pfade bei festem Seed deterministisch bleiben.
    pub add_root_noise: bool,
    /// Partie-Seed, aus dem [`search_start_placement_isolated`] den EIGENEN
    /// Suchstrom ableitet (`derive_search_seed`, PREREG_search_rng_split.md).
    ///
    /// Er steht hier und nicht als Parameter von `start_placement_step`, weil
    /// sonst acht Aufrufstellen, die gar nicht suchen (`None`), einen Seed
    /// mitschleppen muessten, den sie nie benutzen. Der Wert MUSS der
    /// `game_seed` derselben Partie sein -- alle Aufrufer bauen ihn aus
    /// `GameLoopConfig::game_seed` bzw. dem `game_seed`-Parameter ihrer
    /// Partie-Funktion.
    pub game_seed: u64,
}

impl<'a> StartSearchParams<'a> {
    /// Baut die Parameter, WENN diese Seite ein Netz ist UND ihr Spec-/
    /// Env-Knopf auf 1 steht. Genau EINE Stelle, an der die Bedingung
    /// geschrieben steht -- die sechs Aufrufer lesen sie hier ab, statt sie
    /// jeweils neu zu formulieren.
    pub fn for_net(
        net: Option<&'a Net>,
        base_sims: u32,
        search_config: &SearchConfig,
        add_root_noise: bool,
        game_seed: u64,
    ) -> Option<Self> {
        if search_config.start_by_search != 1 {
            return None;
        }
        net.map(|net| StartSearchParams {
            net,
            base_sims,
            search_config: *search_config,
            add_root_noise,
            game_seed,
        })
    }
}

/// Startsetzungs-Suche auf einem EIGENEN, aus dem Partie-Seed abgeleiteten
/// Zufallsstrom -- der Partie-`rng` wird nicht angefasst.
///
/// WARUM (PREREG_search_rng_split.md, Vertrag im Doc-Kommentar von
/// [`unified_game_loop`]: `rng` traegt NUR Spielzustands-Ereignisse): die Suche
/// zieht reichlich (`net_mcts::determinize_hidden_information_for` plus jede
/// Simulation). Aus `rng` gezogen verschob sie jede spaetere bedingte Ziehung
/// der Partie -- Beutel-Nachfuellen aus dem Turm (`supply.rs::refill_from_tower`)
/// und den monochromen Redraw der grossen Fabrik. Die Partie war damit aus
/// ihrem EIGENEN Log nicht mehr nachspielbar
/// (`arena_columns_paired_gating_v28-b02_startsearch_vs_v28-b02_s48.json`:
/// 190 von 190 Partien divergent, die erste ab Runde 4 -- genau dort recycelt
/// der Turm zum ersten Mal), und eine gepaarte Arena war ab derselben Stelle
/// entpaart.
///
/// EINE Funktion fuer alle Pfade (Self-Play mit Record, Arena, Diagnose), damit
/// die Stromwahl nicht an drei Stellen getrennt geschrieben steht.
/// `start_step` folgt der Referee-Konvention (referee.rs): die beiden
/// Startsetzungen sind Schritt 0 und 1, der Nicht-Starter legt zuerst -- steht
/// die Setzung des Gegners noch aus, ist dies Schritt 0, sonst Schritt 1.
pub(crate) fn search_start_placement_isolated(
    params: &StartSearchParams<'_>,
    state: &GameState,
    pi: usize,
) -> Option<crate::net_mcts::StartPlacementSearch> {
    let start_step: u64 = if state.players[1 - pi].start_tile_pending { 0 } else { 1 };
    let mut start_rng = StdRng::seed_from_u64(crate::net_mcts::derive_search_seed(
        params.game_seed,
        crate::net_mcts::START_SEARCH_STREAM + start_step,
    ));
    crate::net_mcts::search_start_placement(
        params.net,
        state,
        pi,
        params.base_sims,
        params.add_root_noise,
        &mut start_rng,
        &params.search_config,
    )
}
