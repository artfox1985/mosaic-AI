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
    start_placement_step_with_teacher(game, rng, random_p, start_search, None)
}

/// Policy-Ziel und Kandidatenmaske einer gesuchten Startsetzung (aus
/// `start_placement_step_with_teacher` herausgezogen, 2026-12-01, damit die
/// nachgelagerten Lehrer-Labels denselben Bau benutzen; unveraendert).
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
